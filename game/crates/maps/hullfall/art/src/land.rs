//! HULLFALL's bigger ground ([`vetf_map_hullfall::land`]) with the ship lying in it. Until its places are built it hangs
//! over the old map for capture's `ship: land`; in [`vetf_map_hullfall::new_ground`]'s map it is the ground itself.

use super::*;
use crate::ground::{N, build_from, noise, strip};
use bevy::math::Vec2;
use vetf_map_hullfall::land::{self as sim_land, Busy, GORGE, GORGE_Z, Ground, RIVER_HW, ROAD_HW, WATER_Z, land};
use vetf_map_hullfall::layout::{polyline_dist, river_dist};
use vetf_map_hullfall::parts::Part;

/// How high over the old map it hangs (m).
pub const HIGH: f32 = 6000.0;

/// Every region's field at a point, in [`ground::PAINTS`]'s order: negative inside.
fn fields(p: Vec2, h: f32, slope: f32) -> [f32; N] {
    let l = land();
    let mut f = [1.0f32; N];
    let (n1, n2) = (noise(p, 9.0, 0.3), noise(p, 31.0, 1.1));
    let (d, _) = river_dist(&l.river, p);
    f[1] = 44.0 - slope;
    f[2] = (d - GORGE.1).max(h - (GORGE_Z + 0.4));
    if let Some(c) = l.places.iter().find(|p| p.name == "THE LISTENER") {
        let r = p.distance(c.at);
        f[4] = r - (22.0 + 2.0 * n1);
        f[5] = r - (33.0 + 3.0 * n1);
        f[6] = r - (40.0 + 5.0 * n2 + 2.0 * n1);
    }
    if let Some((past, wall)) = Ground::scar_at(p) {
        let (s, _) = sim_land::st(p);
        let q = wall + 0.06 * (n1 - 0.5);
        let ember = (150.0 - s + 9.0 * n1).max(s - 322.0 + 9.0 * n1);
        f[8] = past.max(ember).max(q - 0.05);
        f[9] = past.max(585.0 - s + 8.0 * n1).max(s - 745.0 + 8.0 * n1).max(q);
        f[10] = (past + 0.3).max(0.84 - q);
        f[11] = past + 0.3;
        let heat = 1.0 - 0.8 * sim_land::smooth(330.0, 700.0, s);
        f[12] = past - heat * (1.5 + 50.0 * (noise(p, 27.0, 5.3) - 0.42).max(0.0));
    }
    f[13] = 0.45 - sim_land::burnt(p) - 0.2 * (n1 - 0.5);
    f[16] = l.roads.iter().map(|r| polyline_dist(r, p)).fold(f32::INFINITY, f32::min) - ROAD_HW - 0.35 * (n1 - 0.5);
    // the yards of the bigger places
    for c in l.places.iter().filter(|c| c.kind == Busy::Middle) {
        f[17] = f[17].min(p.distance(c.at) - c.r * (0.55 + 0.25 * n2));
    }
    f[19] = noise(p, 46.0, 1.9) - 0.52;
    f[20] = -1.0;
    f
}

/// The land's meshes: the ground, the water and the hills beyond. What grows on it is [`woods`]'s.
fn meshes() -> Vec<(String, ArtMesh)> {
    let f = sim_land::field();
    let mut out: Vec<(String, ArtMesh)> =
        build_from(f, &fields).into_iter().map(|c| (format!("Land {} {}", c.i, c.j), c.mesh)).collect();
    let mut water = ArtMesh::default();
    strip(&mut water, &land().river, RIVER_HW + 0.6, WATER_Z);
    out.push(("Land water".into(), water));
    let mut hills = ArtMesh::default();
    far::round(&mut hills, land().area, &sim_land::ground);
    out.push(("Land far".into(), hills));
    out
}

/// The land's root.
#[derive(Component)]
struct LandArt;

/// The map on this ground: the land, the ship and the sky, as the level is entered.
pub(super) fn enter(world: &mut World) {
    if world.get_resource::<CurrentLevel>().is_none_or(|l| l.name != vetf_map_hullfall::new_ground::MAP_ID) {
        return;
    }
    show_at(world, 0.0);
    let sky_data = HarbourArtData::load().sky;
    let root = world.query_filtered::<Entity, With<LandArt>>().single(world).expect("the land was just put there");
    world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
        world.resource_scope(|world, mut skies: Mut<Assets<sky::SkyMaterial>>| {
            sky::spawn(&mut world.commands(), &mut meshes, &mut skies, &sky_data, root);
        });
    });
    world.flush();
}

/// The land over the old map, for capture's `ship: land`.
pub fn show(world: &mut World) {
    show_at(world, HIGH);
}

/// Spawns the land with the ship in it, `up` over the old map's zero.
fn show_at(world: &mut World, up: f32) {
    if world.query::<&LandArt>().iter(world).next().is_some() {
        return;
    }
    let cel = HarbourArtData::load().cel.uniform();
    let made = meshes();
    info!(
        "hullfall land: {} triangles in {} groups, {} trees",
        made.iter().map(|m| m.1.triangles()).sum::<usize>(),
        made.len(),
        sim_land::trees().len()
    );
    let root = world
        .spawn((
            Name::new("HULLFALL land"),
            LandArt,
            Transform::from_translation(Vec3::Y * up),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    for (name, group) in made {
        for (paint, mesh) in group.into_meshes() {
            let mat = mats
                .entry(paint)
                .or_insert_with(|| world.resource_mut::<Assets<CelMaterial>>().add(material(paint, cel)))
                .clone();
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            world.spawn((
                Name::new(format!("{name} {paint:?}")),
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                NotShadowCaster,
                Transform::default(),
                ChildOf(root),
            ));
        }
    }
    woods::spawn(world, root, up);
    spots::spawn(world, root);
    for part in Part::ALL {
        let mut f = sim_land::frame(part);
        f.o.z += up;
        parts::show_at(world, part, &f);
    }
}
