//! The drop-pod launch (LAYOUT.md section 6): there is no loading screen; the launch is the loading screen.
//!
//! Leaving the ship for a match (hosting, joining, the range) starts the shot: from inside the pod, looking down at
//! the target body (the hosted map's, `maps.ron`; the big planet while a join does not know its map yet), which grows
//! as the pod falls; then cloud layers stream past. It plays at least `hub.ron` `drop_pod.min_s`. While the map is
//! still loading (the match not up yet, or its scenes still coming in), it keeps falling through clouds with a small
//! progress mark; once both are done the view fades to the spawn. A failed join cuts straight back to the ship.
//!
//! It draws on its own layer with its own camera into an image shown over everything, so the connecting screen, the
//! match's first frames, the HUD and the lobby stay hidden under it. Scripted runs (`--screenshot`, `--demo-ui`,
//! `--exit-after`) skip it.

use super::data::{HubData, linear};
use super::maps::MapRegistry;
use super::sky::{SkyBlend, SkyKind, SkyMaterial, SkyMeshes, SkyUniform, body_uniform, radius_for};
use crate::AppState;
use crate::config::Cli;
use crate::net::{HostSettings, Role, Session};
use crate::ui_kit::*;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureDimension, TextureFormat, TextureUsages};
use bevy::ui::widget::ViewportNode;
use bevy::ui::{ColorStop, InterpolationColorSpace, RadialGradient, RadialGradientShape, UiPosition};

/// The pod's render layer.
pub const POD_LAYER: usize = 28;
/// The pod's picture sits over every screen (the name prompt is 200, popovers 130).
const POD_Z: i32 = 900;
/// The target body is this far below the pod (it grows by its angular size instead of coming closer).
const BODY_DISTANCE: f32 = 500.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnExit(AppState::MainMenu), start_pod)
        .add_systems(Update, (follow_match_map, run_pod).chain().run_if(resource_exists::<Pod>));
}

/// The shot in flight.
#[derive(Resource, Debug)]
pub struct Pod {
    pub t: f32,
    /// The body below (a `maps.ron` body id) and whether the match's map has set it.
    body: String,
    body_known: bool,
    /// When the fade to the match started.
    leaving: Option<f32>,
    root: Entity,
    overlay: Entity,
    planet: Entity,
    decks: Vec<(Entity, Handle<SkyMaterial>)>,
}

#[derive(Component)]
struct PodFade;

#[derive(Component)]
struct PodProgress;

#[derive(Component)]
struct PodProgressFill;

#[derive(Component)]
struct PodProgressText;

/// What the shot does this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PodFrame {
    /// The body's angular size (degrees).
    pub diameter_deg: f32,
    /// Black over the picture (fade in and out), 0..1.
    pub black: f32,
    /// Show the progress mark.
    pub progress: bool,
    /// The shot is over: the match shows.
    pub done: bool,
}

/// The shot at `t` seconds: `ready` is the map being in, `leaving` when the fade out began.
pub fn pod_frame(spec: &super::data::PodSpec, t: f32, ready: bool, leaving: Option<f32>) -> PodFrame {
    let fall = (t / spec.clouds_at_s.max(0.1)).clamp(0.0, 1.0);
    // Fast at first, easing into the clouds; past them it keeps growing a little while it loops.
    let k = 1.0 - (1.0 - fall).powi(2);
    let late = ((t - spec.clouds_at_s) / 20.0).clamp(0.0, 1.0) * 0.12;
    let diameter_deg = (spec.start_diameter_deg + (spec.end_diameter_deg - spec.start_diameter_deg) * (k + late))
        .min(spec.end_diameter_deg + 12.0);
    let fade_in = if spec.fade_in_s > 0.0 { 1.0 - (t / spec.fade_in_s).clamp(0.0, 1.0) } else { 0.0 };
    let fade_out = leaving.map_or(0.0, |l| ((t - l) / spec.fade_out_s.max(1e-3)).clamp(0.0, 1.0));
    PodFrame {
        diameter_deg,
        black: fade_in.max(fade_out),
        progress: !ready && t >= spec.progress_after_s && leaving.is_none(),
        done: leaving.is_some_and(|l| t - l >= spec.fade_out_s - 1e-4),
    }
}

/// The shot may end: the map is in (or the shot gave up waiting) and it has played its minimum.
pub fn pod_may_leave(spec: &super::data::PodSpec, t: f32, ready: bool) -> bool {
    t >= spec.min_s && (ready || t >= spec.give_up_s)
}

/// Each cloud layer's height (below the pod, negative) and opacity at `t`: layers rise past the pod and wrap.
pub fn deck_state(spec: &super::data::PodSpec, i: usize, t: f32) -> (f32, f32) {
    let n = spec.cloud_layers.max(1) as f32;
    let span = n * spec.cloud_spacing_m;
    let since = t - spec.clouds_at_s;
    if since < 0.0 {
        return (-span, 0.0);
    }
    let base = -(i as f32 + 1.0) * spec.cloud_spacing_m;
    let y = (base + since * spec.fall_mps).rem_euclid(span) - span;
    // Fade in at the bottom, out as it reaches the pod.
    let bottom = ((y + span) / spec.cloud_spacing_m).clamp(0.0, 1.0);
    let top = (-y / (spec.cloud_spacing_m * 0.6)).clamp(0.0, 1.0);
    let warm = (since / 0.4).clamp(0.0, 1.0);
    (y, bottom * top * warm)
}

#[allow(clippy::too_many_arguments)]
fn start_pod(
    mut commands: Commands,
    cli: Res<Cli>,
    hub: Res<HubData>,
    maps: Res<MapRegistry>,
    host: Res<HostSettings>,
    session: Res<Session>,
    fonts: Res<UiFonts>,
    sky_meshes: Option<Res<SkyMeshes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    existing: Option<Res<Pod>>,
) {
    if cli.automated() || existing.is_some() || session.role == Role::Offline {
        return;
    }
    let spec = &hub.drop_pod;
    // The hosted map's body; a join learns its map from the match (follow_match_map).
    let hosting = session.role == Role::Host;
    let body = if hosting { maps.map(&host.map).map(|m| m.body.clone()) } else { None };
    let body_known = body.is_some();
    let body = body.unwrap_or_else(|| "planet".into());
    let m = sky_meshes.map(|m| m.clone()).unwrap_or_else(|| SkyMeshes::new(&mut meshes));
    let layer = RenderLayers::layer(POD_LAYER);
    let mut image =
        Image::new_uninit(default(), TextureDimension::D2, TextureFormat::Bgra8UnormSrgb, RenderAssetUsages::all());
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image = images.add(image);
    let root = commands.spawn((Name::new("Drop pod"), Transform::default(), Visibility::default())).id();
    // Looking straight down through the pod's floor window, the view a little turned.
    let camera = commands
        .spawn((
            Name::new("drop pod camera"),
            Camera3d::default(),
            Camera { order: -20, clear_color: ClearColorConfig::Custom(Color::srgb(0.01, 0.012, 0.03)), ..default() },
            RenderTarget::Image(image.into()),
            Projection::from(PerspectiveProjection { fov: 70f32.to_radians(), near: 0.3, far: 3000.0, ..default() }),
            Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(0.35)),
            layer.clone(),
            ChildOf(root),
        ))
        .id();
    // The stars and suns around, the body below.
    let mut sky = hub.clone();
    sky.sky.bodies.clear();
    super::sky::spawn_sky(&mut commands, &m, &mut materials, &sky, &layer, root);
    let look = hub.sky.bodies.iter().find(|b| b.body == body).or(hub.sky.bodies.first());
    let planet_mat = materials.add(SkyMaterial {
        u: look.map_or_else(SkyUniform::default, |b| body_uniform(&b.look, b.spin_deg_s * 6.0, &hub.sky.suns)),
        blend: SkyBlend::Opaque,
    });
    let r = radius_for(BODY_DISTANCE, spec.start_diameter_deg);
    let planet = commands
        .spawn((
            Mesh3d(m.sphere.clone()),
            MeshMaterial3d(planet_mat),
            Transform::from_translation(Vec3::NEG_Y * BODY_DISTANCE).with_scale(Vec3::splat(r)),
            NotShadowCaster,
            NotShadowReceiver,
            layer.clone(),
            ChildOf(root),
        ))
        .id();
    let cloud = look.map_or(0xFFFFFF, |b| if b.look.cloud_cover > 0.0 { b.look.cloud } else { 0xF2EEE8 });
    let mut decks = Vec::new();
    for i in 0..spec.cloud_layers {
        let u = SkyUniform {
            kind: Vec4::new(SkyKind::CloudDeck as u8 as f32, 0.0, i as f32 * 3.7 + 1.0, 0.0),
            deep: linear(0xB8C4D4).extend(1.0),
            cloud: linear(cloud).extend(0.0),
            extra: Vec4::new(0.0, 0.05 + 0.02 * i as f32, 0.0, 0.0),
            ..default()
        };
        let mat = materials.add(SkyMaterial { u, blend: SkyBlend::Blend });
        let side = 30.0 * spec.cloud_spacing_m * spec.cloud_layers as f32;
        let e = commands
            .spawn((
                Mesh3d(m.card.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, -1000.0, 0.0)
                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(side, side, 1.0)),
                NotShadowCaster,
                NotShadowReceiver,
                layer.clone(),
                ChildOf(root),
            ))
            .id();
        decks.push((e, mat));
    }
    // The picture over everything, a round window's shade at its edge, the fade and the progress mark.
    let shade = RadialGradient::new(
        UiPosition::CENTER,
        RadialGradientShape::FarthestCorner,
        vec![
            ColorStop::new(Color::NONE, percent(52)),
            ColorStop::new(black(0.55), percent(78)),
            ColorStop::new(black(0.96), percent(100)),
        ],
    )
    .in_color_space(InterpolationColorSpace::Srgba);
    let full =
        || Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let overlay = commands
        .spawn((
            Name::new("drop pod view"),
            GlobalZIndex(POD_Z),
            full(),
            BackgroundColor(Color::BLACK),
            ViewportNode::new(camera),
            Interaction::None,
            bevy::ui::FocusPolicy::Block,
        ))
        .with_children(|o| {
            o.spawn((full(), BackgroundGradient::from(shade), Pickable::IGNORE));
            o.spawn((
                PodProgress,
                Visibility::Hidden,
                Pickable::IGNORE,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8),
                    ..abs(Some(0.0), Some(0.0), None, Some(64.0))
                },
            ))
            .with_children(|p| {
                p.spawn((PodProgressText, fonts.text("Landing".to_string(), Face::Display, 600, 14.0, TEXT_MID, 0.16)));
                p.spawn((Node { width: px(160), height: px(2), ..default() }, BackgroundColor(white(0.15))))
                    .with_children(|b| {
                        b.spawn((
                            PodProgressFill,
                            Node { width: percent(0), height: percent(100), ..default() },
                            BackgroundColor(TEXT_HI),
                        ));
                    });
            });
            o.spawn((PodFade, full(), BackgroundColor(Color::BLACK), Pickable::IGNORE));
        })
        .id();
    commands.insert_resource(Pod { t: 0.0, body, body_known, leaving: None, root, overlay, planet, decks });
}

/// A join learns where it lands from the match: the target body follows the map (once, early in the shot).
fn follow_match_map(
    mut pod: ResMut<Pod>,
    matches: Query<&vetf_net::MatchState>,
    maps: Res<MapRegistry>,
    hub: Res<HubData>,
    planets: Query<&MeshMaterial3d<SkyMaterial>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    if pod.body_known || pod.t > 1.2 {
        return;
    }
    let Some(m) = matches.iter().next() else { return };
    pod.body_known = true;
    let Some(body) = maps.map(&m.map).map(|m| m.body.clone()) else { return };
    if body == pod.body {
        return;
    }
    if let (Some(b), Ok(handle)) = (hub.sky.bodies.iter().find(|b| b.body == body), planets.get(pod.planet))
        && let Some(mut mat) = materials.get_mut(&handle.0)
    {
        mat.u = body_uniform(&b.look, b.spin_deg_s * 6.0, &hub.sky.suns);
    }
    pod.body = body;
}

/// The map is in: the match is up and every scene it loads has arrived. Returns (ready, progress 0..1).
fn map_loaded(
    state: &AppState,
    server: &AssetServer,
    scenes: &Query<&WorldAssetRoot>,
    session: &Session,
) -> (bool, f32) {
    if *state != AppState::InGame {
        // Connecting: the handshake and the level; a third of the bar at most.
        let p = if session.role == Role::Host { 0.25 } else { 0.1 };
        return (false, p);
    }
    let mut total = 0usize;
    let mut done = 0usize;
    for s in scenes {
        total += 1;
        if server.is_loaded_with_dependencies(&s.0) || server.load_state(&s.0).is_failed() {
            done += 1;
        }
    }
    let p = if total == 0 { 1.0 } else { done as f32 / total as f32 };
    (done == total, 0.3 + 0.7 * p)
}

#[allow(clippy::too_many_arguments)]
fn run_pod(
    mut commands: Commands,
    time: Res<Time>,
    hub: Res<HubData>,
    state: Res<State<AppState>>,
    server: Res<AssetServer>,
    session: Res<Session>,
    scenes: Query<&WorldAssetRoot>,
    mut pod: ResMut<Pod>,
    mut transforms: Query<&mut Transform>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    mut fades: Query<&mut BackgroundColor, With<PodFade>>,
    mut marks: Query<&mut Visibility, With<PodProgress>>,
    mut fills: Query<&mut Node, With<PodProgressFill>>,
    mut texts: Query<&mut Text, With<PodProgressText>>,
) {
    let spec = &hub.drop_pod;
    pod.t += time.delta_secs();
    let t = pod.t;
    // A failed join (or a host error) is back in the ship: the shot ends at once.
    if *state.get() == AppState::MainMenu {
        commands.entity(pod.root).despawn();
        commands.entity(pod.overlay).despawn();
        commands.remove_resource::<Pod>();
        return;
    }
    let (ready, progress) = map_loaded(state.get(), &server, &scenes, &session);
    if pod.leaving.is_none() && pod_may_leave(spec, t, ready) {
        pod.leaving = Some(t);
    }
    let f = pod_frame(spec, t, ready, pod.leaving);
    if f.done {
        commands.entity(pod.root).despawn();
        commands.entity(pod.overlay).despawn();
        commands.remove_resource::<Pod>();
        return;
    }
    if let Ok(mut tr) = transforms.get_mut(pod.planet) {
        tr.scale = Vec3::splat(radius_for(BODY_DISTANCE, f.diameter_deg.min(170.0)));
    }
    for (i, (e, mat)) in pod.decks.iter().enumerate() {
        let (y, alpha) = deck_state(spec, i, t);
        if let Ok(mut tr) = transforms.get_mut(*e) {
            tr.translation.y = y;
        }
        if let Some(mut m) = materials.get_mut(mat) {
            m.u.extra.x = alpha;
        }
    }
    for mut bg in &mut fades {
        bg.0 = Color::BLACK.with_alpha(f.black);
    }
    for mut v in &mut marks {
        let want = if f.progress { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if f.progress {
        for mut n in &mut fills {
            n.width = percent(progress * 100.0);
        }
        let label = session.status.clone().unwrap_or_else(|| "Landing".into()).to_uppercase();
        for mut tx in &mut texts {
            if tx.0 != label {
                tx.0.clone_from(&label);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At least `min_s` (3-4 s), however fast the map is in; longer while it loads, never a separate screen.
    #[test]
    fn the_pod_plays_its_minimum_then_waits_for_the_map() {
        let spec = HubData::embedded().drop_pod;
        assert!(!pod_may_leave(&spec, spec.min_s - 0.1, true), "never shorter than the shot");
        assert!(pod_may_leave(&spec, spec.min_s, true));
        assert!(!pod_may_leave(&spec, spec.min_s + 5.0, false), "still loading: keep falling");
        assert!(pod_may_leave(&spec, spec.give_up_s, false), "it stops waiting at last");
        let start = pod_frame(&spec, 0.0, false, None);
        assert_eq!(start.black, 1.0, "from black");
        assert!(!start.progress);
        let loop_ = pod_frame(&spec, spec.progress_after_s + 1.0, false, None);
        assert!(loop_.progress && loop_.black == 0.0, "the progress mark while it waits");
        assert!(loop_.diameter_deg > start.diameter_deg);
        let leaving = pod_frame(&spec, spec.min_s + spec.fade_out_s * 0.5, true, Some(spec.min_s));
        assert!(!leaving.progress && leaving.black > 0.4 && !leaving.done);
        assert!(pod_frame(&spec, spec.min_s + spec.fade_out_s, true, Some(spec.min_s)).done);
    }

    /// The cloud layers rise past the pod and come round again, and are hidden before the clouds.
    #[test]
    fn cloud_layers_loop() {
        let spec = HubData::embedded().drop_pod;
        assert_eq!(deck_state(&spec, 0, 0.0).1, 0.0, "no clouds before clouds_at_s");
        let span = spec.cloud_layers as f32 * spec.cloud_spacing_m;
        for i in 0..spec.cloud_layers as usize {
            for k in 0..200 {
                let t = spec.clouds_at_s + k as f32 * 0.05;
                let (y, a) = deck_state(&spec, i, t);
                assert!((-span..=0.0).contains(&y), "below the pod: {y}");
                assert!((0.0..=1.0).contains(&a));
            }
        }
        let t = spec.clouds_at_s + 1.0;
        let (y0, _) = deck_state(&spec, 0, t);
        let (y1, _) = deck_state(&spec, 0, t + 0.01);
        assert!(y1 > y0 || y1 < y0 - span * 0.5, "rising (or wrapped)");
    }
}
