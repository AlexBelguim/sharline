//! The ship scene: spawned when the ship shows (the menu, or a match's lobby: [`super::ShipView`]), gone when it
//! goes. It is drawn on its own layer ([`super::SHIP_LAYER`]): in a lobby the match's map is loaded at the same
//! place, and the match's camera sleeps while the ship's draws (and the UI).
//!
//! - The interior is the art's `maps/ship/ship_interior.glb` (`art.rs`: with its sockets and collision) when it is
//!   there; otherwise the greybox (`ship_greybox.ron`) is drawn: flat-coloured boxes of LAYOUT.md's rooms.
//! - Light: the big white sun (the only shadow-casting directional light, 2 cascades over about 40 m), the orange
//!   companion (unshadowed), the room lights (the glb's 24, tuned by `tune_glb_lights`, or the greybox's), and the
//!   camera's ambient.
//! - Two cameras: the sky camera (sky layer only, drawn first, turning with the view) and the ship camera over it.
//!   The menus' 2D camera sleeps while the ship is up (the ship camera draws the UI).

use super::art::{SHIP_GLB, ShipSource, Tuned, named};
use super::data::{HubData, linear, sky_dir, srgb};
use super::greybox::{Greybox, ShipSockets, box_to_bevy, to_bevy};
use super::sky::{SKY_LAYER, SkyMaterial, SkyMeshes, spawn_sky};
use super::{SHIP_LAYER, ShipEdge, ShipEdges, ShipGreybox, ShipScene, ship_shown};
use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::prelude::*;
use std::collections::HashMap;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (despawn_ship, spawn_ship).chain().in_set(ShipEdges).in_set(ShipSpawned)).add_systems(
        Update,
        (sleep_other_cameras, tune_glb_lights).after(ShipEdges).in_set(super::HubSet::Scene).run_if(ship_shown),
    );
}

/// The ship's spawning and despawning (the other edge systems come after).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShipSpawned;

/// The ship goes: everything of its showing, and the menu's and the match's cameras wake.
fn despawn_ship(
    mut edges: MessageReader<ShipEdge>,
    scene: Query<Entity, With<ShipScene>>,
    mut cams: Query<&mut Camera, Or<(With<crate::render::MenuCamera>, With<crate::render::ViewCamera>)>>,
    mut commands: Commands,
) {
    if !edges.read().any(|e| matches!(e, ShipEdge::Hidden { .. })) {
        return;
    }
    for e in &scene {
        commands.entity(e).try_despawn();
    }
    for mut c in &mut cams {
        c.is_active = true;
    }
}

/// The menus' 2D camera and the match's camera sleep while the ship's draws (it is the UI camera then: the highest
/// order on the window).
fn sleep_other_cameras(
    mut cams: Query<&mut Camera, Or<(With<crate::render::MenuCamera>, With<crate::render::ViewCamera>)>>,
) {
    for mut c in &mut cams {
        if c.is_active {
            c.is_active = false;
        }
    }
}

/// The ship's root (everything of the scene is under it, and goes when the menu closes).
#[derive(Component)]
pub struct ShipRoot;

/// The art's interior scene.
#[derive(Component)]
struct ShipGlb;

/// The camera the ship is seen through (first person, the stations' framings, the boot view).
#[derive(Component)]
pub struct ShipCamera;

/// The sky's camera: only the sky layer, drawn first, turned like the ship camera.
#[derive(Component)]
pub struct SkyCamera;

#[allow(clippy::too_many_arguments)]
fn spawn_ship(
    mut edges: MessageReader<ShipEdge>,
    mut commands: Commands,
    hub: Res<HubData>,
    greybox: Res<ShipGreybox>,
    source: Res<ShipSource>,
    sockets: Res<ShipSockets>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sky_materials: ResMut<Assets<SkyMaterial>>,
) {
    if !edges.read().any(|e| matches!(e, ShipEdge::Shown { .. })) {
        return;
    }
    let g = &greybox.0;
    let ship_layer = RenderLayers::layer(SHIP_LAYER);
    let root = commands
        .spawn((
            Name::new("Ship"),
            ShipRoot,
            ShipScene,
            Transform::default(),
            Visibility::default(),
            Propagate(ship_layer.clone()),
        ))
        .id();
    if source.glb {
        commands.spawn((
            Name::new("ship interior"),
            ShipGlb,
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(SHIP_GLB))),
            Transform::default(),
            Visibility::default(),
            ChildOf(root),
        ));
    } else {
        warn!("ship: the art's ship is not there; drawing the greybox");
        spawn_greybox(&mut commands, g, &mut meshes, &mut materials, root);
    }
    for l in g.lights.iter().filter(|_| !source.glb) {
        commands.spawn((
            PointLight {
                color: srgb(l.color),
                intensity: l.lumens,
                range: l.range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(l.at.0, l.at.1, l.at.2)),
            ChildOf(root),
        ));
    }
    for sun in &hub.sky.suns {
        let toward = sky_dir(sun.dir);
        let mut light = commands.spawn((
            DirectionalLight {
                color: srgb(sun.color),
                illuminance: sun.illuminance,
                shadow_maps_enabled: sun.shadows,
                ..default()
            },
            Transform::default().looking_to(-toward, Vec3::Y),
            ChildOf(root),
        ));
        if sun.shadows {
            light.insert(
                CascadeShadowConfigBuilder {
                    num_cascades: sun.cascades.max(1),
                    maximum_distance: sun.shadow_distance_m.max(1.0),
                    first_cascade_far_bound: (sun.shadow_distance_m * 0.25).max(1.0),
                    ..default()
                }
                .build(),
            );
        }
    }
    // The sky: its own root (at the origin of the sky layer) and camera.
    let sky_meshes = SkyMeshes::new(&mut meshes);
    let sky_root = commands.spawn((Name::new("Sky"), ShipScene, Transform::default(), Visibility::default())).id();
    let layer = RenderLayers::layer(SKY_LAYER);
    spawn_sky(&mut commands, &sky_meshes, &mut sky_materials, &hub, &layer, sky_root);
    commands.insert_resource(sky_meshes);
    let fov = hub.camera.fov_deg.to_radians();
    let boot = sockets.get("BOOT_CAM").map_or(Transform::from_xyz(0.0, 1.2, -2.0), |s| s.transform());
    commands.spawn((
        Name::new("sky camera"),
        SkyCamera,
        Camera3d::default(),
        // Above the match's camera (0) and the menus' (0), which sleep while the ship shows.
        Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        Projection::from(PerspectiveProjection { fov, near: 0.5, far: 4000.0, ..default() }),
        Transform::from_rotation(boot.rotation),
        layer,
        ShipScene,
    ));
    let ambient = &hub.ambient;
    commands.spawn((
        Name::new("ship camera"),
        ShipCamera,
        Camera3d::default(),
        // Over the sky camera's picture: no clear. The highest order on the window: the UI draws here.
        Camera { order: 2, clear_color: ClearColorConfig::None, ..default() },
        Projection::from(PerspectiveProjection { fov, near: hub.camera.near_m, ..default() }),
        AmbientLight { color: srgb(ambient.color), brightness: ambient.brightness, affects_lightmapped_meshes: false },
        boot,
        ship_layer,
        ShipScene,
    ));
}

/// The greybox drawn: floors, ceilings, walls (porthole holes cut, glass left out), furniture and floor markers.
fn spawn_greybox(
    commands: &mut Commands,
    g: &Greybox,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    root: Entity,
) {
    let mut cache: HashMap<(u32, u32), Handle<StandardMaterial>> = HashMap::new();
    let mut mat = |color: u32, glow: f32, materials: &mut Assets<StandardMaterial>| {
        cache
            .entry((color, glow.to_bits()))
            .or_insert_with(|| {
                let e = linear(color) * glow * g.glow_nits;
                materials.add(StandardMaterial {
                    base_color: srgb(color),
                    perceptual_roughness: 0.85,
                    emissive: LinearRgba::rgb(e.x, e.y, e.z),
                    ..default()
                })
            })
            .clone()
    };
    let mut cube =
        |min: (f32, f32, f32), max: (f32, f32, f32), m: Handle<StandardMaterial>, commands: &mut Commands| {
            let (a, b) = box_to_bevy(min, max);
            let size = b - a;
            if size.min_element() <= 1e-4 {
                return;
            }
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(m),
                Transform::from_translation((a + b) * 0.5),
                ChildOf(root),
            ));
        };
    for r in &g.rooms {
        let (x0, y0, x1, y1) = r.rect;
        cube((x0, y0, -0.1), (x1, y1, 0.0), mat(r.floor, 0.0, materials), commands);
        if !r.open_roof {
            cube((x0, y0, r.height), (x1, y1, r.height + 0.1), mat(r.wall, 0.0, materials), commands);
        }
    }
    for roof in &g.roofs {
        let (x0, y0, x1, y1) = roof.rect;
        cube((x0, y0, roof.z), (x1, y1, roof.z + 0.1), mat(roof.color, 0.0, materials), commands);
    }
    // A wall takes the colour of the first room it belongs to.
    let wall_color = |at: (f32, f32)| {
        g.rooms
            .iter()
            .find(|r| {
                let (x0, y0, x1, y1) = r.rect;
                at.0 >= x0 - 0.01 && at.0 <= x1 + 0.01 && at.1 >= y0 - 0.01 && at.1 <= y1 + 0.01
            })
            .map_or(0xE6D8BC, |r| r.wall)
    };
    for w in g.walls() {
        let mid = (w.from + w.to) * 0.5;
        let at = match w.axis {
            super::greybox::Axis::X => (w.at, mid),
            super::greybox::Axis::Y => (mid, w.at),
        };
        let m = mat(wall_color(at), 0.0, materials);
        for (min, max) in g.drawn_parts(&w) {
            cube(min, max, m.clone(), commands);
        }
    }
    for s in &g.solids {
        cube(s.min, s.max, mat(s.color, s.glow, materials), commands);
    }
    for d in &g.discs {
        let m = mat(d.color, 0.0, materials);
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(d.radius, 0.012))),
            MeshMaterial3d(m),
            Transform::from_translation(to_bevy(d.at.0, d.at.1, 0.006)),
            NotShadowCaster,
            ChildOf(root),
        ));
    }
}

/// The glb's lights as they spawn: scaled to Bevy's exposure (`hub.ron` `ship.glb_light_scale`), shadows on for the
/// two `sockets.json` marks, and the reserved bays' lights off while their doors are shut (`ship.dark_lights`).
#[allow(clippy::type_complexity)]
fn tune_glb_lights(
    hub: Res<HubData>,
    source: Res<ShipSource>,
    glbs: Query<(), With<ShipGlb>>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    mut points: Query<(Entity, &mut PointLight), Without<Tuned>>,
    mut spots: Query<(Entity, &mut SpotLight), Without<Tuned>>,
    mut commands: Commands,
) {
    if glbs.is_empty() {
        return;
    }
    let scale = hub.ship.glb_light_scale;
    let in_ship = |e: Entity| parents.iter_ancestors(e).any(|a| glbs.contains(a));
    let node = |e: Entity| parents.get(e).ok().and_then(|p| names.get(p.parent()).ok());
    for (e, mut l) in &mut points {
        if !in_ship(e) {
            continue;
        }
        commands.entity(e).insert(Tuned);
        if named(names.get(e).ok(), node(e), &hub.ship.dark_lights) {
            commands.entity(e).remove::<PointLight>();
            continue;
        }
        l.intensity *= scale;
        l.shadow_maps_enabled = named(names.get(e).ok(), node(e), &source.shadowed);
    }
    for (e, mut l) in &mut spots {
        if !in_ship(e) {
            continue;
        }
        commands.entity(e).insert(Tuned);
        if named(names.get(e).ok(), node(e), &hub.ship.dark_lights) {
            commands.entity(e).remove::<SpotLight>();
            continue;
        }
        l.intensity *= scale;
        l.shadow_maps_enabled = named(names.get(e).ok(), node(e), &source.shadowed);
    }
}
