//! REARVIEW's passive (frames.ron `RearView`): a camera at the head facing back, shown as a small rear-view mirror at
//! the top centre of the HUD, like a car's.
//!
//! Fair by construction: the back camera sits at the eye itself (the same point the view camera uses, which the
//! simulation keeps clear of walls, with the same near plane), draws the same world on the same render layers with the
//! view camera's fog, sky, ambient light and grading, so it sees exactly what the eye would see turned round: no
//! wallhack. Its picture is small and redrawn a few times a second (`hz`), nothing past `far_m` is drawn (the fog
//! closes in before it), and the camera is switched off whenever the mirror is hidden: while aiming down sights,
//! dead, under a screen, or with Settings > HUD > REAR-VIEW MIRROR off (or its key, N by default). A frame without the
//! passive has no camera at all. Additive: nothing in `hud.rs` changes.
//!
//! Cheap (playtest 2026-10-12, "too many fps"): no shadow cascades for its camera unless `shadows` (Bevy builds the
//! sun's cascades for every active camera; [`drop_mirror_cascades`] empties the mirror's, so its view samples no
//! shadow map and renders no shadow pass), no MSAA, no debanding, a texture LOD bias (`mip_bias`), a 256 x 86 picture
//! at 12 Hz. Without shadows a body in the shade behind you is lit in the mirror; the occlusion stays the eye's.

use crate::AppState;
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::render::{VIEW_NEAR, ViewCamera};
use crate::screens::Screens;
use crate::settings::{Action, Settings};
use crate::ui_kit as kit;
use bevy::camera::Exposure;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{Cascades, SimulationLightSystems, Skybox};
use bevy::prelude::*;
use bevy::render::camera::MipBias;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::{ColorGrading, Msaa};
use bevy::transform::TransformSystems;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerLoadout, PlayerWeapon, Vitals};
use vetf_sim::frame::{MirrorView, RearViewSpec};

pub struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (toggle_key, keep_mirror).chain().run_if(in_state(AppState::InGame)))
            .add_systems(
                PostUpdate,
                (
                    drive_mirror.before(TransformSystems::Propagate),
                    drop_mirror_cascades
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                )
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), drop_mirror);
    }
}

/// The REAR-VIEW MIRROR key (N by default; Settings > Controls): the same switch as Settings > HUD, saved with the
/// settings. Not while a screen covers the match or the game is paused.
fn toggle_key(
    mut devices: BindDevices,
    mut settings: ResMut<Settings>,
    screens: Res<Screens>,
    control: Res<LocalControl>,
) {
    if !screens.is_empty() || control.paused {
        return;
    }
    if settings.keybinds.just_pressed(Action::RearView, &devices.read()) {
        settings.hud.rear_view = !settings.hud.rear_view;
        info!("rear-view mirror {}", if settings.hud.rear_view { "on" } else { "off" });
    }
}

/// No shadow cascades for the mirror's camera (unless its `shadows`): Bevy builds the sun's cascades for every
/// active camera; an empty list for the mirror means no shadow pass is rendered for it and its view samples no shadow
/// map (`get_cascade_index` finds no cascade: lit).
fn drop_mirror_cascades(mirror: Option<Res<Mirror>>, mut lights: Query<&mut Cascades>) {
    let Some(m) = mirror.filter(|m| !m.spec.shadows) else { return };
    for mut c in &mut lights {
        if c.cascades.get(&m.camera).is_some_and(|v| !v.is_empty()) {
            c.cascades.insert(m.camera, Vec::new());
        }
    }
}

/// The mirror while the local player's frame has it: its camera, its picture and the HUD inset.
#[derive(Resource)]
struct Mirror {
    spec: RearViewSpec,
    camera: Entity,
    inset: Entity,
    /// Seconds since the picture was last drawn.
    since_s: f32,
    /// Shown last frame (a mirror that just appeared draws at once).
    shown: bool,
}

/// The back-facing camera.
#[derive(Component)]
pub struct MirrorCamera;

/// The HUD inset's root (full width, top centre) and its framed box.
#[derive(Component)]
struct MirrorInset;
#[derive(Component)]
struct MirrorBox;

/// Create the mirror when the local player's frame has it (and the setting is on); remove it when not.
fn keep_mirror(
    mut commands: Commands,
    data: Res<Data>,
    settings: Res<Settings>,
    mirror: Option<Res<Mirror>>,
    mut images: ResMut<Assets<Image>>,
    me: Query<&PlayerLoadout, With<Controlled>>,
) {
    let want =
        me.iter().next().and_then(|lo| lo.0.frame(&data).rear_view().copied()).filter(|_| settings.hud.rear_view);
    match (want, mirror.as_deref()) {
        (Some(spec), Some(m)) if m.spec == spec => {}
        (None, None) => {}
        (want, have) => {
            if let Some(m) = have {
                commands.entity(m.camera).try_despawn();
                commands.entity(m.inset).try_despawn();
                commands.remove_resource::<Mirror>();
            }
            if let Some(spec) = want {
                let m = spawn_mirror(&mut commands, &mut images, spec);
                commands.insert_resource(m);
            }
        }
    }
}

fn spawn_mirror(commands: &mut Commands, images: &mut Assets<Image>, spec: RearViewSpec) -> Mirror {
    let image =
        images.add(Image::new_target_texture(spec.width_px, spec.height_px, TextureFormat::Bgra8UnormSrgb, None));
    let camera = commands
        .spawn((
            Name::new("rear-view mirror camera"),
            MirrorCamera,
            Camera3d::default(),
            // Before the window's cameras; off until the mirror shows (`drive_mirror`).
            Camera { order: -5, is_active: false, ..default() },
            RenderTarget::Image(image.clone().into()),
            Projection::Perspective(PerspectiveProjection {
                fov: spec.vfov_deg().to_radians(),
                near: VIEW_NEAR,
                far: spec.far_m,
                ..default()
            }),
            // Cheap: no MSAA, no debanding, a texture LOD bias.
            Msaa::Off,
            DebandDither::Disabled,
            MipBias(spec.mip_bias),
            Transform::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let inset = commands
        .spawn((
            Name::new("rear-view mirror"),
            MirrorInset,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(spec.top_px),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .with_children(|r| {
            r.spawn((
                MirrorBox,
                Node {
                    width: px(spec.inset_w),
                    height: px(spec.inset_h),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(10)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(kit::STROKE_HI),
                BackgroundColor(kit::BG0),
                Pickable::IGNORE,
            ))
            .with_child((
                ImageNode { flip_x: spec.mirror, ..ImageNode::new(image) },
                Node { width: percent(100), height: percent(100), ..default() },
                Pickable::IGNORE,
            ));
        })
        .id();
    Mirror { spec, camera, inset, since_s: 0.0, shown: false }
}

fn drop_mirror(mut commands: Commands) {
    commands.remove_resource::<Mirror>();
}

/// What decides whether the mirror shows this frame, from the local player's state.
pub fn mirror_view(
    setting_on: bool,
    vitals: Option<&Vitals>,
    weapon: Option<&PlayerWeapon>,
    covered: bool,
) -> MirrorView {
    MirrorView {
        setting_on,
        alive: vitals.is_some_and(|v| !v.health.dead),
        ads: weapon.map_or(0.0, |w| w.0.ads),
        covered,
    }
}

/// The mirror's fog: the view camera's, closing in by `far_m` so nothing pops out at the cut (it only ever hides
/// more than the eye sees).
pub fn mirror_fog(view: Option<&DistanceFog>, far_m: f32) -> DistanceFog {
    let (start, end) = (far_m * 0.7, far_m);
    let Some(base) = view.cloned() else {
        return DistanceFog { falloff: FogFalloff::Linear { start, end }, ..default() };
    };
    let falloff = match base.falloff {
        FogFalloff::Linear { start: s, end: e } => FogFalloff::Linear { start: s.min(start), end: e.min(end) },
        _ => FogFalloff::Linear { start, end },
    };
    DistanceFog { falloff, ..base }
}

/// Each frame: show or hide the inset, and when shown place the camera at the eye facing back and let it draw at its
/// rate (with the view camera's fog, sky, ambient light and grading). Hidden, the camera stays off.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn drive_mirror(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    control: Res<LocalControl>,
    mirror: Option<ResMut<Mirror>>,
    me: Query<(&Vitals, Option<&PlayerWeapon>), With<Controlled>>,
    view: Query<
        (
            &Transform,
            Option<&DistanceFog>,
            Option<&ColorGrading>,
            Option<&Skybox>,
            Option<&AmbientLight>,
            (Option<&Tonemapping>, Option<&Exposure>, Option<&Camera>),
        ),
        (With<ViewCamera>, Without<MirrorCamera>),
    >,
    mut cameras: Query<(&mut Camera, &mut Transform), (With<MirrorCamera>, Without<ViewCamera>)>,
    mut insets: Query<(&mut Visibility, &mut Node), (With<MirrorInset>, Without<MirrorBox>)>,
    mut boxes: Query<&mut Node, (With<MirrorBox>, Without<MirrorInset>)>,
) {
    let Some(mut m) = mirror else { return };
    let (vitals, weapon) = me.iter().next().map_or((None, None), |(v, w)| (Some(v), w));
    let covered = !screens.is_empty() || control.paused;
    let shown = m.spec.shown(mirror_view(settings.hud.rear_view, vitals, weapon, covered));
    let hud = &settings.hud;
    // HUD SCALE and SAFE AREA MARGIN, as the rest of the HUD.
    let scale = (hud.scale / 100.0).max(0.1);
    if let Ok((mut vis, mut node)) = insets.get_mut(m.inset) {
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let top = px(hud.safe_area.max(0.0) + m.spec.top_px * scale);
        if node.top != top {
            node.top = top;
        }
    }
    for mut node in &mut boxes {
        let (w, h) = (px(m.spec.inset_w * scale), px(m.spec.inset_h * scale));
        if (node.width, node.height) != (w, h) {
            (node.width, node.height) = (w, h);
        }
    }
    let Ok((mut camera, mut transform)) = cameras.get_mut(m.camera) else { return };
    let Some((eye, fog, grading, sky, ambient, (tonemapping, exposure, view_camera))) =
        view.iter().next().filter(|_| shown)
    else {
        camera.is_active = false;
        m.shown = false;
        return;
    };
    m.since_s += time.delta_secs();
    let due = !m.shown || m.since_s >= m.spec.interval_s();
    m.shown = true;
    camera.is_active = due;
    if !due {
        return;
    }
    m.since_s = 0.0;
    // At the eye, facing straight back (level): what is behind, as the eye would see it turned round.
    let back = -vetf_sim::input::view_dir(control.yaw, 0.0);
    *transform = Transform::from_translation(eye.translation).looking_to(back, Vec3::Y);
    let mut c = commands.entity(m.camera);
    c.insert(mirror_fog(fog, m.spec.far_m));
    match grading {
        Some(g) => c.insert(g.clone()),
        None => c.remove::<ColorGrading>(),
    };
    match sky {
        Some(s) => c.insert(s.clone()),
        None => c.remove::<Skybox>(),
    };
    match ambient {
        Some(a) => c.insert(a.clone()),
        None => c.remove::<AmbientLight>(),
    };
    // the map's LIGHTING STYLE (lighting.rs): its tonemapper, exposure and background
    if let Some(t) = tonemapping {
        c.insert(*t);
    }
    if let Some(e) = exposure {
        c.insert(*e);
    }
    if let Some(v) = view_camera {
        camera.clear_color = v.clear_color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;
    use vetf_sim::combat::{HaloState, Health};
    use vetf_sim::player::{Loadout, Wounds};
    use vetf_sim::weapon::WeaponState;

    fn vitals(d: &GameData, dead: bool) -> Vitals {
        let l = Loadout::default_for(d, vetf_sim::data::Mode::Tdm);
        let mut health = Health::new(d.armor.zone_hp);
        health.dead = dead;
        Vitals {
            health,
            halo: HaloState::full(&l.halo),
            wounds: Wounds::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        }
    }

    /// The inset hides while aiming down sights (the user's rule), when dead, under a screen and with the setting off;
    /// it shows at the hip.
    #[test]
    fn the_rear_view_inset_hides_while_aiming() {
        let d = GameData::embedded();
        let spec = *d.frame("rearview").rear_view().unwrap();
        let l = Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
        let mut ws = WeaponState::new(&d, &l.weapon);
        let alive = vitals(&d, false);
        let hip = PlayerWeapon(ws.clone());
        assert!(spec.shown(mirror_view(true, Some(&alive), Some(&hip), false)), "at the hip");
        ws.ads = 1.0;
        let aimed = PlayerWeapon(ws.clone());
        assert!(!spec.shown(mirror_view(true, Some(&alive), Some(&aimed), false)), "aimed down sights");
        ws.ads = 0.5;
        assert!(!spec.shown(mirror_view(true, Some(&alive), Some(&PlayerWeapon(ws)), false)), "raising the gun");
        assert!(!spec.shown(mirror_view(false, Some(&alive), Some(&hip), false)), "Settings: off");
        assert!(!spec.shown(mirror_view(true, Some(&vitals(&d, true)), Some(&hip), false)), "dead");
        assert!(!spec.shown(mirror_view(true, Some(&alive), Some(&hip), true)), "under a screen");
        assert!(!spec.shown(mirror_view(true, None, None, false)), "no player yet");
    }

    /// The mirror never sees further than the eye: the view camera's fog, closing in by its far plane.
    #[test]
    fn the_mirror_fog_never_sees_further_than_the_eye() {
        let linear = |start, end| DistanceFog { falloff: FogFalloff::Linear { start, end }, ..default() };
        let far = |f: &DistanceFog| match f.falloff {
            FogFalloff::Linear { start, end } => (start, end),
            _ => (f32::NAN, f32::NAN),
        };
        assert_eq!(far(&mirror_fog(Some(&linear(80.0, 420.0)), 60.0)), (42.0, 60.0), "closes in by the far plane");
        assert_eq!(far(&mirror_fog(Some(&linear(10.0, 30.0)), 60.0)), (10.0, 30.0), "a thicker fog stays");
        assert_eq!(far(&mirror_fog(None, 60.0)), (42.0, 60.0));
        let color = Color::srgb(0.2, 0.3, 0.4);
        assert_eq!(mirror_fog(Some(&DistanceFog { color, ..linear(80.0, 420.0) }), 60.0).color, color);
    }
}
