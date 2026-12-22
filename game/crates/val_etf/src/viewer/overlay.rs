//! The viewer's overlays: the text panel (status, camera, stats, selection, the layer's errors, help), the gizmo
//! overlays (collision, markers, lights, zones, the walk grid, lines of sight), the wireframe switch and the sun.
use super::Viewer;
use crate::build_layer::{KeepInCapture, MapLayer};
use crate::capture::view::design_to_bevy;
use crate::config::CurrentLevel;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::pbr::wireframe::WireframeConfig;
use bevy::prelude::*;
use std::sync::{Arc, Mutex};
use vetf_sim::ai::nav::WalkGrid;
use vetf_sim::movement::collision::BrushKind;

/// The panel's text.
#[derive(Component)]
pub struct Panel;

pub fn spawn_panel(mut commands: Commands, viewer: Res<Viewer>) {
    // a scripted picture run (--shot, --capture-all) shows the map alone
    let scripted = viewer.args.shot.is_some() || viewer.args.capture_all;
    commands
        .spawn((
            Name::new("Viewer panel"),
            if scripted { Visibility::Hidden } else { Visibility::Inherited },
            KeepInCapture,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.0),
                top: Val::Px(10.0),
                padding: UiRect::all(Val::Px(8.0)),
                max_width: Val::Px(760.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.72)),
            GlobalZIndex(100),
        ))
        .with_children(|p| {
            p.spawn((
                Panel,
                Text::new("viewer"),
                TextFont { font_size: FontSize::Px(14.0), ..default() },
                TextColor(Color::WHITE),
            ));
        });
}

/// What the stats line shows (counted twice a second).
#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub next: f64,
    pub entities: u32,
    pub meshes: u32,
    pub visible_meshes: u32,
    pub triangles: u64,
    pub lights: u32,
    pub materials: u32,
}

/// Count what is drawn (`F11`).
pub fn update_stats(world: &mut World) {
    let now = world.resource::<Time<Real>>().elapsed_secs_f64();
    if now < world.resource::<Viewer>().stats.next || !world.resource::<Viewer>().overlays.stats {
        return;
    }
    let entities = world.entities().len();
    let mut q = world.query::<(&Mesh3d, Option<&ViewVisibility>)>();
    let handles: Vec<(AssetId<Mesh>, bool)> =
        q.iter(world).map(|(m, v)| (m.0.id(), v.is_none_or(|v| v.get()))).collect();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut tris = 0u64;
    let mut visible = 0u32;
    for (id, vis) in &handles {
        if !*vis {
            continue;
        }
        visible += 1;
        if let Some(m) = meshes.get(*id) {
            tris += match m.indices() {
                Some(i) => i.len() as u64 / 3,
                None => m.count_vertices() as u64 / 3,
            };
        }
    }
    let mut lq = world.query_filtered::<(), Or<(With<PointLight>, With<SpotLight>, With<DirectionalLight>)>>();
    let lights = lq.iter(world).count() as u32;
    let materials = world.resource::<Assets<StandardMaterial>>().len() as u32
        + world.get_resource::<Assets<vetf_art::harbour::CelMaterial>>().map_or(0, |m| m.len() as u32);
    let mut v = world.resource_mut::<Viewer>();
    v.stats = Stats {
        next: now + 0.5,
        entities,
        meshes: handles.len() as u32,
        visible_meshes: visible,
        triangles: tris,
        lights,
        materials,
    };
}

const HELP: &str = "WASD move  Space/Ctrl up/down  RMB look  wheel speed  Shift fast  V walk/fly\n\
1-9 / Tab cameras, sectors, markers  LMB inspect  Esc clear  Ctrl+C copy  Ctrl+B bookmark\n\
F2 collision  F3 markers  F4 wireframe  F5 reload  F10 walk grid  F11 stats  K sight lines\n\
L lighting style  , . turn sun  - = sun height  F12 shot  Shift+F12 before  Ctrl+F12 after+compare  F1 help";

pub fn panel_text(
    viewer: Res<Viewer>,
    time: Res<Time<Real>>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<MapLayer>>,
    diagnostics: Option<Res<DiagnosticsStore>>,
    settings: Option<Res<crate::settings::Settings>>,
    mut text: Query<&mut Text, With<Panel>>,
) {
    let Ok(mut text) = text.single_mut() else { return };
    let v = &*viewer;
    let now = time.elapsed_secs_f64();
    let mut lines = Vec::new();
    let (eye, bearing, pitch) = v.cam.design();
    lines.push(format!(
        "{}  {}  ({:.1}, {:.1}, {:.1})  bearing {:.0}  pitch {:.0}  speed {:.1} m/s  {}",
        v.args.map,
        level.as_ref().map_or("loading", |l| l.0.name.as_str()),
        eye.x,
        eye.y,
        eye.z,
        bearing,
        pitch,
        v.cam.speed,
        if v.cam.walk { "WALK" } else { "FLY" }
    ));
    if let Some((line, until)) = &v.status
        && now < *until
    {
        lines.push(format!("> {line}"));
    }
    if v.overlays.stats {
        let fps = diagnostics
            .as_ref()
            .and_then(|d| d.get(&FrameTimeDiagnosticsPlugin::FPS))
            .and_then(|f| f.smoothed())
            .unwrap_or(0.0);
        let s = &v.stats;
        lines.push(format!(
            "{fps:.0} fps  entities {}  meshes {} ({} visible ~ draws before batching)  triangles {:.2} M  lights {}  materials {}",
            s.entities,
            s.meshes,
            s.visible_meshes,
            s.triangles as f64 / 1e6,
            s.lights,
            s.materials
        ));
        if let Some(l) = &level {
            let kit = layer.as_ref().map_or(0, |l| l.kit.len());
            lines.push(format!(
                "collision brushes {}  spawns {}  kit pieces {}  lighting {:?}",
                l.0.world.brushes.len(),
                l.0.spawns.len(),
                kit,
                settings.as_ref().map(|s| s.video.lighting_style)
            ));
        }
    }
    if let Some(l) = &layer {
        for w in l.warnings().iter().take(6) {
            lines.push(format!("! {w}"));
        }
    }
    if let Some(s) = &v.selection {
        lines.extend(s.lines());
    }
    if v.overlays.nav {
        lines.push(match &v.nav.grid {
            Some((_, g)) => format!("walk grid: {} cells (from the spawns)", g.len()),
            None => "walk grid: building...".into(),
        });
    }
    if v.overlays.help {
        lines.push(HELP.to_string());
    }
    let joined = lines.join("\n");
    if text.0 != joined {
        text.0 = joined;
    }
}

/// F4: every mesh as a wireframe too.
pub fn toggle_wireframe(viewer: Res<Viewer>, mut config: ResMut<WireframeConfig>) {
    if config.global != viewer.overlays.wireframe {
        config.global = viewer.overlays.wireframe;
    }
}

/// `,` `.` `-` `=`: the level's sun turned and raised over where the map puts it (the map's own lighting systems
/// keep its colour and brightness).
pub fn sun(
    viewer: Res<Viewer>,
    mut suns: Query<&mut Transform, (With<DirectionalLight>, With<vetf_art::render::interior::LevelSun>)>,
    mut base: Local<Option<(Quat, f32, f32)>>,
) {
    let (yaw, lift) = (viewer.sun_yaw, viewer.sun_lift);
    for mut t in &mut suns {
        let (q0, y0, l0) = *base.get_or_insert((t.rotation, 0.0, 0.0));
        if (y0, l0) == (yaw, lift) && (yaw, lift) == (0.0, 0.0) {
            // untouched: follow whatever the map does
            *base = Some((t.rotation, 0.0, 0.0));
            continue;
        }
        let want = Quat::from_rotation_y(yaw.to_radians()) * q0 * Quat::from_rotation_x(-lift.to_radians());
        if t.rotation != want {
            t.rotation = want;
        }
        *base = Some((q0, yaw, lift));
    }
}

/// The level's walk grid, built from its spawns on a thread (the bots' builder and `bots.ron`'s numbers).
#[derive(Default)]
pub struct NavCache {
    /// The brush count it was built for, and the grid.
    pub grid: Option<(usize, Arc<WalkGrid>)>,
    pub building: Option<(usize, Arc<Mutex<Option<WalkGrid>>>)>,
}

impl std::fmt::Debug for NavCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NavCache({:?})", self.grid.as_ref().map(|g| g.1.len()))
    }
}

fn nav_update(v: &mut Viewer, level: &vetf_sim::level::Level, spec: vetf_sim::ai::nav::NavSpec) {
    let key = level.world.brushes.len();
    if let Some((k, slot)) = &v.nav.building {
        if let Some(g) = slot.lock().ok().and_then(|mut s| s.take()) {
            v.nav.grid = Some((*k, Arc::new(g)));
            v.nav.building = None;
        }
        return;
    }
    if v.nav.grid.as_ref().is_some_and(|(k, _)| *k == key) {
        return;
    }
    let slot = Arc::new(Mutex::new(None));
    v.nav.building = Some((key, slot.clone()));
    let level = level.clone();
    let _ = std::thread::Builder::new().name("viewer walk grid".into()).spawn(move || {
        let seeds: Vec<Vec3> = level.spawns.iter().map(|s| s.pos).collect();
        let grid = WalkGrid::build(&level.world, &seeds, &spec, level.kill_y);
        if let Ok(mut s) = slot.lock() {
            *s = Some(grid);
        }
    });
}

/// The gizmo overlays.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut viewer: ResMut<Viewer>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<MapLayer>>,
    tuning: Option<Res<crate::bots::Tuning>>,
    mut gizmos: Gizmos,
) {
    let Some(level) = level else { return };
    let eye = viewer.cam.pos;
    let near = |p: Vec3, r: f32| p.distance_squared(eye) < r * r;
    let o = viewer.overlays;
    if o.collision {
        for b in &level.0.world.brushes {
            let c = (b.min + b.max) * 0.5;
            if !near(c, 90.0) {
                continue;
            }
            let colour = match b.kind {
                BrushKind::PlayerClip => Color::srgb(1.0, 0.2, 0.9),
                _ if b.ramp.is_some() => Color::srgb(1.0, 0.8, 0.2),
                _ => Color::srgb(0.3, 1.0, 0.5),
            };
            gizmos.cube(Transform::from_translation(c).with_scale((b.max - b.min).max(Vec3::splat(0.01))), colour);
        }
    }
    let p3 = |p: [f64; 3]| design_to_bevy(Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32));
    if o.markers {
        for s in &level.0.spawns {
            let fwd = Quat::from_rotation_y(s.yaw) * Vec3::NEG_Z;
            let colour = match s.team {
                Some(vetf_sim::level::Team::A) => Color::srgb(0.3, 0.6, 1.0),
                Some(vetf_sim::level::Team::B) => Color::srgb(1.0, 0.4, 0.3),
                Some(vetf_sim::level::Team::C) => Color::srgb(1.0, 0.8, 0.2),
                None => Color::WHITE,
            };
            gizmos.arrow(s.pos + Vec3::Y * 0.1, s.pos + Vec3::Y * 0.1 + fwd * 1.5, colour);
            gizmos.line(s.pos, s.pos + Vec3::Y * 1.8, colour);
        }
        if let Some(l) = &layer {
            for d in [l.base.as_ref(), l.doc.as_ref()].into_iter().flatten() {
                for x in &d.extracts {
                    let at = p3(x.position);
                    let iso = Isometry3d::new(at + Vec3::Y * 0.05, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
                    gizmos.circle(iso, x.radius_m as f32, Color::srgb(0.2, 1.0, 0.3));
                    gizmos.line(at, at + Vec3::Y * 4.0, Color::srgb(0.2, 1.0, 0.3));
                }
                for m in &d.markers {
                    let at = p3(m.position);
                    let colour = match m.kind.as_str() {
                        "quest" => Color::srgb(1.0, 0.85, 0.1),
                        "interact" => Color::srgb(0.2, 0.9, 1.0),
                        "sightline" => Color::srgb(1.0, 0.5, 0.1),
                        _ => Color::srgb(0.8, 0.8, 0.8),
                    };
                    gizmos.sphere(Isometry3d::from_translation(at), m.radius_m.max(0.2) as f32 * 0.5, colour);
                    gizmos.line(at, at + Vec3::Y * 1.2, colour);
                }
                for l in &d.lights {
                    let at = p3(l.position);
                    let c = l.rgb();
                    let colour = Color::linear_rgb(c[0] as f32, c[1] as f32, c[2] as f32);
                    gizmos.sphere(Isometry3d::from_translation(at), 0.2, colour);
                    if near(at, 40.0) {
                        let iso = Isometry3d::new(at, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
                        gizmos.circle(iso, l.range_m as f32, colour.with_alpha(0.35));
                    }
                }
                for z in &d.zones {
                    let (c, s) = (z.centre(), z.size());
                    let centre = p3(c);
                    let size = Vec3::new(s[0] as f32, s[2] as f32, s[1] as f32);
                    let rot = Quat::from_rotation_y((z.yaw_deg as f32).to_radians());
                    let colour = match z.kind.as_str() {
                        "interior" => Color::srgb(0.4, 0.5, 1.0),
                        "no_build" => Color::srgb(1.0, 0.3, 0.3),
                        _ => Color::srgb(0.7, 0.7, 0.3),
                    };
                    gizmos.cube(Transform::from_translation(centre).with_rotation(rot).with_scale(size), colour);
                }
            }
        }
    }
    if o.sight {
        let world = &level.0.world;
        let mut targets: Vec<Vec3> = level.0.spawns.iter().map(|s| s.pos + Vec3::Y * 1.5).collect();
        if let Some(l) = &layer {
            for d in [l.base.as_ref(), l.doc.as_ref()].into_iter().flatten() {
                targets.extend(d.markers.iter().map(|m| p3(m.position) + Vec3::Y * 0.3));
            }
        }
        for t in targets.into_iter().filter(|t| near(*t, 150.0)) {
            let seen = world.line_of_sight(eye, t);
            gizmos.line(
                eye + Vec3::Y * -0.2,
                t,
                if seen { Color::srgb(0.2, 1.0, 0.2) } else { Color::srgb(1.0, 0.2, 0.2) },
            );
        }
    }
    if o.nav {
        if let Some(t) = &tuning {
            nav_update(&mut viewer, &level.0, t.0.nav);
        }
        if let Some((_, g)) = &viewer.nav.grid {
            let half = g.cell * 0.4;
            for c in 0..g.len() as u32 {
                let p = g.point(c);
                if !near(p, 35.0) {
                    continue;
                }
                let colour = if g.edge(c) { Color::srgb(1.0, 0.6, 0.1) } else { Color::srgb(0.2, 0.8, 1.0) };
                let p = p + Vec3::Y * 0.04;
                gizmos.line(p - Vec3::X * half, p + Vec3::X * half, colour);
                gizmos.line(p - Vec3::Z * half, p + Vec3::Z * half, colour);
            }
        }
    }
}
