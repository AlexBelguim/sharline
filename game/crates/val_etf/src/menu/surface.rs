//! The console on the ship's in-world screens (the user: no flat overlay, "like the cockpit would" bring up the menu).
//!
//! On the art's ship the console's UI tree renders through its own camera into a texture, and that texture is a quad
//! on the station's `SCREEN_*` rectangle (`hub::screens`): PLAY on the pilot console, FRIENDS on comms, HISTORY on
//! the log, LOADOUT on the locker door, SETTINGS by the bunk. The ship camera reads the screen (`hub::player`), and the
//! mouse works through a ray from the camera onto the screen: [`screen_pointer`] does for the texture what Bevy's UI
//! focus does for the window (it only knows window cursors), so the console's buttons, toggles, fields and lists work
//! as they do on the window. The texture follows the screen's shape (`ScreenRect::logical_size`) and the window's UI
//! scale.
//!
//! With the greybox (no screens) the console draws over the view in its wooden frame, as before.

use crate::AppState;
use crate::hub::data::HubData;
use crate::hub::route::ConsoleState;
use crate::hub::screens::{ScreenRect, ShipScreens};
use crate::hub::ship::ShipCamera;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat, TextureUsages};
use bevy::ui::{ComputedUiTargetCamera, FocusPolicy, OverrideClip, RelativeCursorPosition, UiStack};
use bevy::window::PrimaryWindow;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnExit(AppState::MainMenu), |mut commands: Commands| commands.remove_resource::<ConsoleSurface>())
        .add_systems(
            PreUpdate,
            screen_pointer
                .after(bevy::ui::UiSystems::Focus)
                .run_if(resource_exists::<ConsoleSurface>)
                .run_if(in_state(AppState::MainMenu)),
        )
        .add_systems(
            PostUpdate,
            place_surface
                .before(bevy::transform::TransformSystems::Propagate)
                .run_if(resource_exists::<ConsoleSurface>)
                .run_if(in_state(AppState::MainMenu)),
        );
}

/// The console's texture, its camera and its quad (only on the art's ship).
#[derive(Resource, Debug)]
pub(crate) struct ConsoleSurface {
    pub camera: Entity,
    pub image: Handle<Image>,
    pub quad: Entity,
    /// The texture's size (pixels) and the screen it is on now.
    pub size: UVec2,
    pub screen: Option<String>,
    scale: f32,
}

/// The texture's pixels and its target's scale factor for a screen at the window's UI scale: the layout size times
/// the UI scale (within 1 and `max_scale`), and the factor that makes the UI lay out at the layout size.
pub fn texture_for(rect: &ScreenRect, ui_scale: f32, max_scale: f32) -> (UVec2, f32) {
    let s = ui_scale.clamp(1.0, max_scale.max(1.0));
    let px = (rect.logical_size() * s).round().as_uvec2().max(UVec2::ONE);
    (px, s / ui_scale.max(1e-3))
}

/// The console's camera, texture and quad. The texture starts at 16 x 9 pixels; [`place_surface`] sizes it for the
/// screen it is shown on.
pub(super) fn spawn_surface(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> ConsoleSurface {
    let mut image = Image::new_target_texture(16, 9, TextureFormat::Bgra8UnormSrgb, None);
    image.asset_usage = RenderAssetUsages::all();
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image = images.add(image);
    let camera = commands
        .spawn((
            Name::new("console camera"),
            Camera2d,
            // Before the ship camera, which shows the texture this frame; idle while the console is closed.
            Camera {
                order: -30,
                is_active: false,
                clear_color: ClearColorConfig::Custom(super::console::SCREEN),
                ..default()
            },
            RenderTarget::Image(ImageRenderTarget { handle: image.clone(), scale_factor: 1.0 }),
            DespawnOnExit(AppState::MainMenu),
        ))
        .id();
    let material =
        materials.add(StandardMaterial { base_color_texture: Some(image.clone()), unlit: true, ..default() });
    let quad = commands
        .spawn((
            Name::new("console screen"),
            Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            // The ship's layer: only the ship's camera sees it.
            bevy::camera::visibility::RenderLayers::layer(crate::hub::SHIP_LAYER),
            DespawnOnExit(AppState::MainMenu),
        ))
        .id();
    ConsoleSurface { camera, image, quad, size: UVec2::new(16, 9), screen: None, scale: 1.0 }
}

/// The screen the console is on: the one of the station it is framed at, else its tab's own.
pub fn surface_screen<'a>(screens: &'a ShipScreens, hub: &HubData, console: &ConsoleState) -> Option<&'a ScreenRect> {
    let by_station = console.station.and_then(|s| hub.stations.get(s)).and_then(|s| s.tab);
    by_station
        .and_then(|t| screens.for_tab(t))
        .or_else(|| screens.for_tab(console.tab))
        .or_else(|| screens.for_tab(crate::hub::route::ConsoleTab::Play))
}

/// The quad on the screen, the texture sized for it, the camera drawing only while the console is open.
#[allow(clippy::too_many_arguments)]
fn place_surface(
    mut surface: ResMut<ConsoleSurface>,
    console: Res<ConsoleState>,
    screens: Res<ShipScreens>,
    hub: Res<HubData>,
    ui_scale: Res<UiScale>,
    mut images: ResMut<Assets<Image>>,
    mut cameras: Query<(&mut Camera, &mut RenderTarget)>,
    mut quads: Query<(&mut Transform, &mut Visibility)>,
) {
    let rect = surface_screen(&screens, &hub, &console).filter(|_| console.open);
    if let Ok((mut cam, _)) = cameras.get_mut(surface.camera)
        && cam.is_active != rect.is_some()
    {
        cam.is_active = rect.is_some();
    }
    let Ok((mut t, mut vis)) = quads.get_mut(surface.quad) else { return };
    let Some(rect) = rect else {
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
        return;
    };
    // A few millimetres off the screen's face, so it never fights the screen's own mesh.
    let want = rect.quad_transform(0.004);
    if *t != want {
        *t = want;
    }
    if *vis != Visibility::Visible {
        *vis = Visibility::Visible;
    }
    let (size, scale) = texture_for(rect, ui_scale.0, hub.console.screen_max_scale);
    if surface.size != size {
        if let Some(mut image) = images.get_mut(&surface.image) {
            image.resize(Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 });
        }
        surface.size = size;
    }
    if surface.scale != scale
        && let Ok((_, mut target)) = cameras.get_mut(surface.camera)
    {
        *target = RenderTarget::Image(ImageRenderTarget { handle: surface.image.clone(), scale_factor: scale });
        surface.scale = scale;
    }
    if surface.screen.as_deref() != Some(rect.name.as_str()) {
        surface.screen = Some(rect.name.clone());
    }
}

/// The window's pointer on the console's texture (physical pixels), if it is over the screen the console is on.
pub fn pointer_on_screen(
    rect: &ScreenRect,
    camera: &Camera,
    camera_transform: &GlobalTransform,
    cursor: Vec2,
    texture: UVec2,
) -> Option<Vec2> {
    let ray = camera.viewport_to_world(camera_transform, cursor).ok()?;
    let uv = rect.hit(ray.origin, *ray.direction)?;
    Some(uv * texture.as_vec2())
}

/// The console's nodes under a texture point, topmost first, as Bevy's UI focus finds them on the window (visible,
/// inside the node and its clipping ancestors, stopping at the first that blocks).
#[derive(bevy::ecs::query::QueryData)]
#[query_data(mutable)]
pub(crate) struct PointerNode {
    entity: Entity,
    node: &'static ComputedNode,
    transform: &'static UiGlobalTransform,
    interaction: Option<&'static mut Interaction>,
    relative: Option<&'static mut RelativeCursorPosition>,
    focus_policy: Option<&'static FocusPolicy>,
    visibility: Option<&'static InheritedVisibility>,
    target: &'static ComputedUiTargetCamera,
}

/// Bevy's UI focus sets every node of a texture-drawn UI to no interaction (it only knows window cursors); after it,
/// this sets the console's from the pointer on its screen: hovered, or pressed on the frame of a left click (one frame,
/// so a held button is one press), and the cursor's place for lists that scroll under it.
#[allow(clippy::too_many_arguments)]
fn screen_pointer(
    surface: Res<ConsoleSurface>,
    console: Res<ConsoleState>,
    screens: Res<ShipScreens>,
    hub: Res<HubData>,
    open_screens: Res<crate::screens::Screens>,
    cli: Res<crate::config::Cli>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<ShipCamera>>,
    ui_stack: Res<UiStack>,
    mut nodes: Query<PointerNode>,
    clipping: Query<(&ComputedNode, &UiGlobalTransform, &Node)>,
    child_of: Query<&ChildOf, Without<OverrideClip>>,
) {
    if !console.open || !open_screens.is_empty() || cli.ignores_desktop_input() {
        return;
    }
    let Some(rect) = surface_screen(&screens, &hub, &console) else { return };
    let point = windows.single().ok().and_then(|w| w.cursor_position()).and_then(|cursor| {
        let (camera, transform) = cameras.single().ok()?;
        pointer_on_screen(rect, camera, transform, cursor, surface.size)
    });
    let mut hovered = Vec::new();
    for range in ui_stack.partition.iter().rev() {
        let slice = &ui_stack.uinodes[range.clone()];
        let Some(first) = slice.first() else { continue };
        if nodes.get(*first).ok().and_then(|n| n.target.get()) != Some(surface.camera) {
            continue;
        }
        for entity in slice.iter().rev().copied() {
            let Ok(n) = nodes.get_mut(entity) else { continue };
            if !n.visibility.is_some_and(|v| v.get()) {
                continue;
            }
            let inside = point.is_some_and(|p| {
                n.node.contains_point(*n.transform, p)
                    && bevy::ui::clip_check_recursive(p, entity, &clipping, &child_of)
            });
            let normalized = point.and_then(|p| n.node.normalize_point(*n.transform, p));
            if let Some(mut r) = n.relative {
                r.set_if_neq(RelativeCursorPosition { cursor_over: inside, normalized });
            }
            if inside {
                hovered.push(entity);
            }
        }
    }
    let clicked = mouse.just_pressed(MouseButton::Left);
    for entity in hovered {
        let Ok(n) = nodes.get_mut(entity) else { continue };
        if let Some(mut i) = n.interaction {
            i.set_if_neq(if clicked { Interaction::Pressed } else { Interaction::Hovered });
        }
        if n.focus_policy.is_none_or(|p| *p == FocusPolicy::Block) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::route::ConsoleTab;

    fn rect(size: Vec2) -> ScreenRect {
        ScreenRect {
            name: "SCREEN_test".into(),
            tab: Some(ConsoleTab::Play),
            centre: Vec3::ZERO,
            right: Vec3::X,
            up: Vec3::Y,
            normal: Vec3::Z,
            size,
        }
    }

    /// The texture is the layout size times the UI scale (within 1 and the cap), and its target's factor lays the UI
    /// out at the layout size whatever the window's scale.
    #[test]
    fn the_texture_follows_the_screen_and_the_ui_scale() {
        let r = rect(Vec2::new(0.96, 0.54));
        assert_eq!(texture_for(&r, 1.0, 1.5), (UVec2::new(1840, 1035), 1.0));
        let (px, f) = texture_for(&r, 2.0, 1.5);
        assert_eq!(px, UVec2::new(2760, 1553));
        assert!((f * 2.0 - 1.5).abs() < 1e-5, "UI scale times the factor is the texture's scale");
        let (px, f) = texture_for(&r, 0.75, 1.5);
        assert_eq!(px, UVec2::new(1840, 1035), "never below the layout size");
        assert!((f * 0.75 - 1.0).abs() < 1e-5);
    }

    /// A ray through the screen's middle lands in the texture's middle; the screen's top-left is the texture's origin.
    #[test]
    fn the_pointer_lands_on_the_texture() {
        let r = rect(Vec2::new(1.0, 0.5));
        let camera = Camera::default();
        let size = UVec2::new(1000, 500);
        // Without a computed viewport the camera cannot unproject: no pointer (and no panic).
        assert_eq!(pointer_on_screen(&r, &camera, &GlobalTransform::IDENTITY, Vec2::ZERO, size), None);
        let uv = r.hit(Vec3::new(-0.25, 0.125, 2.0), Vec3::NEG_Z).unwrap();
        assert!((uv * size.as_vec2()).abs_diff_eq(Vec2::new(250.0, 125.0), 1e-3));
    }

    #[test]
    fn the_console_sits_on_its_stations_screen() {
        let hub = HubData::embedded();
        let mut screens = ShipScreens::default();
        for (name, tab) in [("SCREEN_pilot", ConsoleTab::Play), ("SCREEN_comms", ConsoleTab::Friends)] {
            screens.0.push(ScreenRect { name: name.into(), tab: Some(tab), ..rect(Vec2::ONE) });
        }
        let mut c = ConsoleState::default();
        c.open_at(ConsoleTab::Quit, hub.station("comms"));
        assert_eq!(surface_screen(&screens, &hub, &c).unwrap().name, "SCREEN_comms", "QUIT stays on comms");
        c.open_at(ConsoleTab::Friends, None);
        assert_eq!(surface_screen(&screens, &hub, &c).unwrap().name, "SCREEN_comms", "the tab's own");
        c.open_at(ConsoleTab::History, None);
        assert_eq!(surface_screen(&screens, &hub, &c).unwrap().name, "SCREEN_pilot", "no log screen: the pilot's");
    }
}
