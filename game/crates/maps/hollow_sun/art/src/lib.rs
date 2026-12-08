//! HOLLOW SUN's art in the ink-and-cel kit (design/maps/canyon_reactor/MAP.md, section 12).
//!
//! Code-built from the same layout as the collision (`vetf_map_hollow_sun`):
//! - [`rock`]: the ground in strata (beds of flat colour through every wall, the depth tone, varnish and talus), the
//!   land beyond the bounds, the river and the reservoir;
//! - [`kit`]: every built piece drawn exactly as its prism, painted by its role;
//! - the movers (doors, gates, the gantry, the tram cabins, the lift's cage) drawn once and moved every frame to
//!   where the sim's pure pose puts them at the match's tick.

// The game's modules under the paths this map's art was written with (it was `val_etf::new_maps::hollow_sun`; the kit
// and these types are `vetf_art`'s now, which the game re-exports where they were).
#[allow(unused_imports)]
use vetf_art::{capture, config, harbour, lighting, render};

pub mod dam;
pub mod dress;
pub mod fill;
pub mod halls;
pub mod kit;
pub mod rock;

use vetf_art::AppState;
use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
use crate::config::CurrentLevel;
use crate::harbour::mesh::ArtMesh;
use crate::harbour::{CelMaterial, HarbourArtData, Paint, material, sky, water};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rock::ColMesh;
use std::collections::HashMap;
use vetf_map_hollow_sun::{layout, movers};

pub use vetf_map_hollow_sun::MAP_ID;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_art)
            .add_systems(Update, animate_movers.run_if(in_state(AppState::InGame)));
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[StateKey {
                key: "vent",
                values: &["quiet", "warning", "venting", "flood", "dry", "refill"],
                about: "the vent clock's phase around the first vent: the doors, the grille and the gantry's gates where it has them",
            }],
            apply: capture_vent,
        });
    }
}

/// The time into the raid (seconds) a capture shows for a vent phase: around the first vent.
pub fn vent_phase_secs(phase: &str) -> Option<f32> {
    let v = &vetf_map_hollow_sun::data::HollowSunData::get().vent;
    let at = v.first_at_s;
    Some(match phase {
        "quiet" => at - v.warning_s - 60.0,
        "warning" => at - 30.0,
        "venting" => at + 10.0,
        "flood" => at + 40.0,
        "dry" => at + 80.0,
        "refill" => at + 110.0,
        _ => return None,
    })
}

/// Capture: the movers at the vent phase's time (over `animate_movers`, which follows the tick).
fn capture_vent(world: &mut World, state: &MapState) {
    let Some(t) = state.get("vent").and_then(vent_phase_secs) else { return };
    let all = movers::movers();
    let mut parts = world.query::<(&HollowMover, &mut Transform)>();
    for (m, mut tf) in parts.iter_mut(world) {
        let Some(mover) = all.get(m.0) else { continue };
        let want = rock::to_bevy((mover.offset)(t));
        if tf.translation != want {
            tf.translation = want;
        }
    }
}

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

/// The finished art: the site's pieces by paint, the rock (ground chunks and rock pieces, vertex coloured), the land
/// beyond, the water, and each mover's mesh at rest.
pub struct HollowMeshes {
    pub site: ArtMesh,
    pub rock: Vec<ColMesh>,
    pub far: ColMesh,
    pub water: ArtMesh,
    pub movers: Vec<ArtMesh>,
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> HollowMeshes {
    let (_, pieces) = layout::build_art();
    let mut site = ArtMesh::default();
    let mut rock_pieces = ColMesh::default();
    // the dam's own pieces in pours (`dam`), the fill's and the haul trucks as what they are (`fill`), the rest
    // dressed by role
    let mut skip: Vec<bool> = pieces.iter().map(|p| p.role == layout::Role::Dam && p.paint.is_none()).collect();
    for (p, _) in pieces.iter().zip(&skip).filter(|(_, s)| **s) {
        dam::piece(&mut site, &p.prism);
    }
    dam::dressing(&mut site);
    halls::dressing(&mut site);
    let (mut plants, mut boulders) = (ColMesh::default(), ColMesh::default());
    fill::draw(&pieces, &mut skip, &mut fill::FillOut { m: &mut site, plants: &mut plants, rocks: &mut boulders });
    fill::haul_trucks(&pieces, &mut skip, &mut site);
    kit::draw_with(&pieces, &skip, &mut site, &mut rock_pieces);
    let mut rock: Vec<ColMesh> = rock::ground_chunks().into_iter().map(|(_, m)| m).collect();
    rock.push(rock_pieces);
    rock.push(plants);
    rock.push(boulders);
    let mut water = ArtMesh::default();
    for poly in rock::water_polys() {
        water.poly(Paint::Water, &poly, Vec3::Z);
    }
    let movers = movers::movers()
        .iter()
        .map(|m| {
            let mut a = ArtMesh::default();
            let mut r = ColMesh::default();
            kit::draw(&m.parts, &mut a, &mut r);
            a
        })
        .collect();
    HollowMeshes { site, rock, far: rock::far_ground(), water, movers }
}

/// A mover's mesh: which mover it is.
#[derive(Component)]
pub struct HollowMover(pub usize);

fn spawn_art(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    (mut water_materials, mut sky_materials): (ResMut<Assets<water::WaterMaterial>>, ResMut<Assets<sky::SkyMaterial>>),
) {
    if level.name != MAP_ID {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let art = build_art();
    info!(
        "hollow sun art: {} triangles built, {} of rock, {} beyond",
        art.site.triangles(),
        art.rock.iter().map(ColMesh::triangles).sum::<usize>(),
        art.far.triangles()
    );
    let root = commands
        .spawn((
            Name::new("Hollow Sun art"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    // the rock: vertex colours on a white cel material
    let white = materials.add(rock_material(cel));
    for (i, m) in art.rock.into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("Rock {i}")),
            Mesh3d(meshes.add(m.into_mesh())),
            MeshMaterial3d(white.clone()),
            Transform::default(),
            ChildOf(root),
        ));
    }
    commands.spawn((
        Name::new("Beyond"),
        Mesh3d(meshes.add(art.far.into_mesh())),
        MeshMaterial3d(white.clone()),
        Transform::default(),
        NotShadowCaster,
        ChildOf(root),
    ));
    let sea = water_materials.add(water::material(&data.water, cel));
    for (_, mesh) in art.water.into_meshes() {
        commands.spawn((
            Name::new("Water"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(sea.clone()),
            Transform::default(),
            NotShadowCaster,
            ChildOf(root),
        ));
    }
    for (paint, mesh) in art.site.into_meshes() {
        let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
        commands.spawn((
            Name::new(format!("{paint:?}")),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(m),
            Transform::default(),
            ChildOf(root),
        ));
    }
    for (i, art) in art.movers.into_iter().enumerate() {
        let mover = commands
            .spawn((
                Name::new(movers::movers()[i].name),
                HollowMover(i),
                Transform::default(),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        for (paint, mesh) in art.into_meshes() {
            let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), Transform::default(), ChildOf(mover)));
        }
    }
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
    // the lamps in the halls under the rock (hollow_sun.ron `art.hall_lamps`)
    for set in &vetf_map_hollow_sun::data::HollowSunData::get().art.hall_lamps {
        let (r, g, b) = set.color;
        for &(x, y, z) in &set.spots {
            commands.spawn((
                Name::new(set.name.clone()),
                PointLight {
                    color: Color::linear_rgb(r, g, b),
                    intensity: set.lumens(),
                    range: set.range_m,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(rock::to_bevy(Vec3::new(x, y, z))),
                ChildOf(root),
            ));
        }
    }
}

/// The rock's material: white, so the vertex colours are the colours.
fn rock_material(cel: crate::harbour::CelUniform) -> CelMaterial {
    let mut m = material(Paint::Render, cel);
    m.base.base_color = Color::WHITE;
    m
}

/// Moves every mover to where the sim poses it now (the match's tick, between fixed ticks by the overstep).
fn animate_movers(
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    mut parts: Query<(&HollowMover, &mut Transform)>,
) {
    let Some(timeline) = timeline else { return };
    if parts.is_empty() {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let t = (timeline.tick().0 as f32 + fixed.overstep_fraction()) / hz;
    let all = movers::movers();
    for (m, mut tf) in &mut parts {
        let Some(mover) = all.get(m.0) else { continue };
        let want = rock::to_bevy((mover.offset)(t));
        if tf.translation != want {
            tf.translation = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rock's triangles per 200 m chunk stay in budget, and the whole map's too.
    #[test]
    fn triangle_budget() {
        let art = build_art();
        println!(
            "site {}, rock chunks {:?}, beyond {}",
            art.site.triangles(),
            art.rock.iter().map(ColMesh::triangles).collect::<Vec<_>>(),
            art.far.triangles()
        );
        for (i, c) in art.rock.iter().enumerate() {
            assert!(c.triangles() < 120_000, "rock chunk {i}: {} triangles", c.triangles());
        }
        let total = art.rock.iter().map(ColMesh::triangles).sum::<usize>() + art.site.triangles() + art.far.triangles();
        assert!(total < 1_600_000, "{total} triangles");
        assert!(art.far.triangles() < 250_000, "beyond: {}", art.far.triangles());
    }

    /// No two paints fight for the same pixels in the built pieces, or in a mover against them.
    #[test]
    fn no_faces_flicker() {
        let art = build_art();
        let bad = art.site.fighting_faces(50);
        assert!(bad.is_empty(), "{} fighting faces: {:#?}", bad.len(), bad);
    }

    /// No stray slivers: no triangle of zero area, and none long and hair-thin (over 10 m long and under 1 cm across),
    /// in the built pieces, the movers, the rock or the land beyond.
    #[test]
    fn no_slivers() {
        fn check(what: &str, pos: &[[f32; 3]], idx: &[u32], bad: &mut Vec<String>) {
            for t in idx.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(pos[t[k] as usize]));
                let long = (b - a).length().max((c - b).length()).max((a - c).length());
                let area = (b - a).cross(c - a).length() / 2.0;
                if area < 1e-7 || (long > 10.0 && 2.0 * area / long < 0.01) {
                    if bad.len() < 20 {
                        bad.push(format!("{what}: {:?} (design)", [a, b, c].map(crate::harbour::mesh::to_design)));
                    }
                    if bad.len() == 20 {
                        bad.push("...".into());
                    }
                }
            }
        }
        let art = build_art();
        let mut bad = Vec::new();
        for (name, mesh) in std::iter::once(("site", &art.site)).chain(art.movers.iter().map(|m| ("mover", m))) {
            for (paint, p) in &mesh.parts {
                check(&format!("{name} {paint:?}"), &p.positions, &p.indices, &mut bad);
            }
        }
        for (i, r) in art.rock.iter().chain(std::iter::once(&art.far)).enumerate() {
            check(&format!("rock {i}"), &r.positions, &r.indices, &mut bad);
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// The canyon's rims are a smooth line in the art: walking along each rim's lip 1.5 m back from the edge, the
    /// drawn ground's height changes by under half a metre from one sample to the next (about a metre apart) wherever
    /// the true ground there is level mesa (the 2 m grid's fixed split had notched the lip every quad: saw teeth).
    #[test]
    fn the_rims_are_smooth() {
        use vetf_map_hollow_sun::geo::{along, gorge_point};
        use vetf_map_hollow_sun::terrain::{self, RIM_E, RIM_W};
        for (side, rims, sign) in [("west", &RIM_W, -1.0f32), ("east", &RIM_E, 1.0)] {
            let mut prev: Option<(Vec2, f32, f32)> = None;
            let (mut pairs, mut bad) = (0, Vec::new());
            let mut u = 0.0;
            while u <= 13.0 {
                let (p, _) = gorge_point(u, sign * (along(rims, u) + 1.5));
                u += 0.002;
                let inside = p.x > 8.0 && p.y > 8.0 && p.x < terrain::SIZE.0 - 8.0 && p.y < terrain::SIZE.1 - 8.0;
                let truth = terrain::height(p);
                // level mesa for a metre round (not a cut's sheer side, a side canyon's head or a butte's foot: a
                // height field draws those as a slope across its cell however fine), and no hole in the cells round
                let level = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                    .iter()
                    .all(|&(dx, dy)| (terrain::height(p + Vec2::new(dx, dy)) - truth).abs() < 0.3);
                let (ci, cj) = ((p.x / terrain::CELL) as usize, (p.y / terrain::CELL) as usize);
                let holed =
                    inside && (cj - 2..=cj + 2).any(|j| (ci - 2..=ci + 2).any(|i| terrain::ground().quad_holed(i, j)));
                if !inside || !level || holed || (truth - terrain::mesa(p, sign > 0.0)).abs() > 0.05 {
                    prev = None;
                    continue;
                }
                let art = rock::art_height(p.x, p.y);
                if let Some((q, t, a)) = prev
                    && q.distance(p) <= 1.5
                    && (t - truth).abs() < 0.3
                {
                    pairs += 1;
                    if (a - art).abs() >= 0.5 && bad.len() < 20 {
                        bad.push(format!("{side} rim at {p:?}: {a:.2} then {art:.2} (true {t:.2}, {truth:.2})"));
                    }
                }
                prev = Some((p, truth, art));
            }
            assert!(pairs > 300, "{side}: only {pairs} sample pairs on the rim");
            assert!(bad.is_empty(), "{side}: {} jumps over 0.5 m: {bad:#?}", bad.len());
        }
    }

    /// Every bed boundary cuts the walls: a cliff face spanning the gorge's height is drawn in many colours.
    #[test]
    fn the_walls_are_layered() {
        let mut m = ColMesh::default();
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 92.0),
            Vec3::new(0.0, 0.0, 92.0),
        ];
        rock::strata_face(&mut m, &face, Vec3::NEG_Y);
        let colours: std::collections::HashSet<[u32; 3]> =
            m.colors.iter().map(|c| [(c[0] * 1000.0) as u32, (c[1] * 1000.0) as u32, (c[2] * 1000.0) as u32]).collect();
        assert!(colours.len() >= 10, "{} colours", colours.len());
        // cooler and darker toward the floor
        assert!(rock::depth_tone(2.0)[0] < rock::depth_tone(80.0)[0]);
    }

    /// Writes the art for the headless preview (`$HOLLOW_SUN_PREVIEW`): `hollow.bin` + `hollow.json` (as Harbour's,
    /// plus a colour buffer for the rock). Movers at `$HOLLOW_SUN_T` seconds (default 200).
    #[test]
    #[ignore]
    fn export_hollow_preview() {
        let dir = std::path::PathBuf::from(std::env::var("HOLLOW_SUN_PREVIEW").expect("HOLLOW_SUN_PREVIEW=<folder>"));
        let t: f32 = std::env::var("HOLLOW_SUN_T").ok().and_then(|v| v.parse().ok()).unwrap_or(200.0);
        let art = build_art();
        let counts: Vec<String> = art.rock.iter().map(|r| r.triangles().to_string()).collect();
        std::fs::write(
            dir.join("triangles.txt"),
            format!(
                "rock chunks: {}\nsite: {}\nbeyond: {}\n",
                counts.join(" "),
                art.site.triangles(),
                art.far.triangles()
            ),
        )
        .unwrap();
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        let f32s = |bin: &mut Vec<u8>, v: &[[f32; 3]]| bin.extend(v.iter().flatten().flat_map(|f| f.to_le_bytes()));
        let mut moving = ArtMesh::default();
        for (i, m) in art.movers.iter().enumerate() {
            let off = rock::to_bevy((movers::movers()[i].offset)(t));
            let mut m = m.clone();
            for p in m.parts.values_mut() {
                for v in &mut p.positions {
                    *v = (Vec3::from_array(*v) + off).to_array();
                }
            }
            moving.append(&m);
        }
        for (far, group) in [(false, art.site), (false, moving), (true, art.water)] {
            for (paint, p) in group.parts {
                let (vo, vn) = (bin.len(), p.positions.len());
                f32s(&mut bin, &p.positions);
                let no = bin.len();
                f32s(&mut bin, &p.normals);
                let io = bin.len();
                bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(), "emissive": false,
                    "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn, "count": p.indices.len(),
                }));
            }
        }
        let mut rocks = art.rock;
        rocks.push(art.far);
        for (i, r) in rocks.into_iter().enumerate() {
            let (vo, vn) = (bin.len(), r.positions.len());
            f32s(&mut bin, &r.positions);
            let no = bin.len();
            f32s(&mut bin, &r.normals);
            let co = bin.len();
            bin.extend(r.colors.iter().flat_map(|c| [c[0], c[1], c[2]]).flat_map(|f| f.to_le_bytes()));
            let io = bin.len();
            bin.extend(r.indices.iter().flat_map(|i| i.to_le_bytes()));
            parts.push(serde_json::json!({
                "paint": format!("Rock{i}"), "rgb": [255, 255, 255], "rough": 0.9, "emissive": false, "far": false,
                "pos": vo, "nrm": no, "col": co, "idx": io, "verts": vn, "count": r.indices.len(),
            }));
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("hollow.bin"), bin).unwrap();
        std::fs::write(dir.join("hollow.json"), index.to_string()).unwrap();
    }
}
