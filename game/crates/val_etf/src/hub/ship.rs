//! The ship scene: spawned when the menu opens (`AppState::MainMenu`), gone when a match starts.
//!
//! - The interior is the art's `maps/ship/ship_interior.glb` when it exists (and is not an unfetched LFS pointer);
//!   its named nodes replace the greybox's sockets once it is in the world. Otherwise the greybox
//!   (`ship_greybox.ron`) is drawn: flat-coloured boxes of LAYOUT.md's rooms. The greybox is the collision either
//!   way.
//! - Light: the big white sun (the only shadow-casting light, 2 cascades over about 40 m), the orange companion
//!   (unshadowed), the greybox's warm unshadowed room lights (unless the glb brings its own), and the camera's
//!   ambient.
//! - Two cameras: the sky camera (sky layer only, drawn first, turning with the view) and the ship camera over it.
//!   The menus' 2D camera sleeps while the ship is up (the ship camera draws the UI).

use super::data::{HubData, linear, sky_dir, srgb};
use super::greybox::{Greybox, ShipSockets, Socket, box_to_bevy, is_socket_name, to_bevy};
use super::sky::{SKY_LAYER, SkyMaterial, SkyMeshes, spawn_sky};
use super::{HubSet, ShipGreybox};
use crate::AppState;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::prelude::*;
use std::collections::HashMap;

pub const SHIP_GLB: &str = "maps/ship/ship_interior.glb";

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::MainMenu), spawn_ship)
        .add_systems(OnExit(AppState::MainMenu), wake_menu_camera)
        .add_systems(
            Update,
            (sleep_menu_camera, read_glb_sockets).in_set(HubSet::Scene).run_if(in_state(AppState::MainMenu)),
        );
}

/// The ship's root (everything of the scene is under it, and goes when the menu closes).
#[derive(Component)]
pub struct ShipRoot;

/// The art's interior scene, while it is loading its sockets.
#[derive(Component)]
struct ShipGlb {
    read: bool,
}

/// The camera the ship is seen through (first person, the stations' framings, the boot view).
#[derive(Component)]
pub struct ShipCamera;

/// The sky's camera: only the sky layer, drawn first, turned like the ship camera.
#[derive(Component)]
pub struct SkyCamera;

/// The greybox's room lights (dropped when the glb brings lights of its own).
#[derive(Component)]
struct GreyboxLight;

fn spawn_ship(
    mut commands: Commands,
    hub: Res<HubData>,
    greybox: Res<ShipGreybox>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sky_materials: ResMut<Assets<SkyMaterial>>,
    mut sockets: ResMut<ShipSockets>,
) {
    let g = &greybox.0;
    // Start from the greybox's sockets each visit; the glb's replace them once it is in.
    *sockets = g.sockets();
    let root = commands
        .spawn((
            Name::new("Ship"),
            ShipRoot,
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::MainMenu),
        ))
        .id();
    let glb_path = crate::config::assets_root().join(SHIP_GLB);
    let has_glb = glb_path.is_file() && crate::render::rain::model_file(&glb_path).is_ok();
    if has_glb {
        info!("ship: drawing {SHIP_GLB} (the greybox stays the collision)");
        commands.spawn((
            Name::new("ship interior"),
            ShipGlb { read: false },
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(SHIP_GLB))),
            Transform::default(),
            Visibility::default(),
            ChildOf(root),
        ));
    } else {
        spawn_greybox(&mut commands, g, &mut meshes, &mut materials, root);
    }
    for l in &g.lights {
        commands.spawn((
            GreyboxLight,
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
    let sky_root = commands
        .spawn((Name::new("Sky"), Transform::default(), Visibility::default(), DespawnOnExit(AppState::MainMenu)))
        .id();
    let layer = RenderLayers::layer(SKY_LAYER);
    spawn_sky(&mut commands, &sky_meshes, &mut sky_materials, &hub, &layer, sky_root);
    commands.insert_resource(sky_meshes);
    let fov = hub.camera.fov_deg.to_radians();
    let boot = sockets.get("BOOT_CAM").map_or(Transform::from_xyz(0.0, 1.2, -2.0), |s| s.transform());
    commands.spawn((
        Name::new("sky camera"),
        SkyCamera,
        Camera3d::default(),
        Camera { order: -1, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        Projection::from(PerspectiveProjection { fov, near: 0.5, far: 4000.0, ..default() }),
        Transform::from_rotation(boot.rotation),
        layer,
        DespawnOnExit(AppState::MainMenu),
    ));
    let ambient = &hub.ambient;
    commands.spawn((
        Name::new("ship camera"),
        ShipCamera,
        Camera3d::default(),
        // Over the sky camera's picture: no clear.
        Camera { order: 0, clear_color: ClearColorConfig::None, ..default() },
        Projection::from(PerspectiveProjection { fov, near: hub.camera.near_m, ..default() }),
        AmbientLight { color: srgb(ambient.color), brightness: ambient.brightness, affects_lightmapped_meshes: false },
        boot,
        DespawnOnExit(AppState::MainMenu),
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

/// The menus' 2D camera sleeps while the ship camera draws (it is the UI camera then).
fn sleep_menu_camera(mut cams: Query<&mut Camera, With<crate::render::MenuCamera>>) {
    for mut c in &mut cams {
        if c.is_active {
            c.is_active = false;
        }
    }
}

/// Leaving the ship (connecting, the match): the 2D camera draws the UI again.
fn wake_menu_camera(mut cams: Query<&mut Camera, With<crate::render::MenuCamera>>) {
    for mut c in &mut cams {
        c.is_active = true;
    }
}

/// Once the glb's scene is in the world (its transforms propagated), its named nodes replace the greybox's sockets;
/// if it brings lights of its own, the greybox's room lights go.
fn read_glb_sockets(
    mut glbs: Query<(Entity, &mut ShipGlb)>,
    tree: Query<&Children>,
    nodes: Query<(&Name, &GlobalTransform)>,
    lights: Query<(), Or<(With<PointLight>, With<SpotLight>)>>,
    greybox_lights: Query<Entity, With<GreyboxLight>>,
    mut sockets: ResMut<ShipSockets>,
    mut commands: Commands,
) {
    for (root, mut glb) in &mut glbs {
        if glb.read {
            continue;
        }
        let mut found = Vec::new();
        let mut any = false;
        let mut own_lights = false;
        for e in tree.iter_descendants(root) {
            any = true;
            own_lights |= lights.contains(e);
            if let Ok((name, t)) = nodes.get(e)
                && is_socket_name(name.as_str())
            {
                found.push((name.as_str().to_string(), Socket::from_world(t)));
            }
        }
        // Not in yet, or not propagated yet (every world transform still at the origin).
        if !any || found.iter().all(|(_, s)| s.pos == Vec3::ZERO) && !found.is_empty() {
            continue;
        }
        glb.read = true;
        let n = sockets.apply_glb(found);
        info!("ship: {n} sockets from {SHIP_GLB}");
        if own_lights {
            for l in &greybox_lights {
                commands.entity(l).despawn();
            }
        }
    }
}
