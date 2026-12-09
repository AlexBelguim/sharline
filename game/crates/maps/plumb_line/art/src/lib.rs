//! SKYFOOT's art in the ink-and-cel kit (design/maps/tether_base/MAP.md 14), built like Harbour Yard's: the map is
//! code-built (`vetf_map_plumb_line`) and every collision brush carries a role that [`kit`] models in
//! exactly its box. Around the site [`far`] builds the plateau, the escarpment, the reservoir and the mesas; [`line`]
//! draws the Line rising into the sky and the climber's moving parts, posed from the match tick like their collision.
//!
//! The site is split into `CHUNK` m squares (one mesh per paint per square), so the view culls what it cannot see.

// The game's modules under the paths this map's art was written with (it was `val_etf::new_maps::plumb_line`; the kit
// and these types are `vetf_art`'s now, which the game re-exports where they were).
#[allow(unused_imports)]
use vetf_art::terrain as ground;
use vetf_art::{capture, config, harbour, lighting, render};

pub mod base;
pub mod desert;
pub mod far;
pub mod halls;
pub mod incline;
pub mod kit;
pub mod line;
pub mod relief;
pub mod ribbon;
pub mod town;

use crate::config::CurrentLevel;
use crate::harbour::mesh::ArtMesh;
use crate::harbour::sky::{SkyData, SkyMaterial};
use crate::harbour::water::WaterMaterial;
use crate::harbour::{CelMaterial, CelUniform, HarbourArtData, Paint, material};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use vetf_art::AppState;

pub use vetf_map_plumb_line::MAP_ID;

/// The site's chunks' size (m).
pub const CHUNK: f32 = 100.0;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn)
            .add_systems(Update, line::animate.run_if(in_state(AppState::InGame)));
    }
}

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

// ---------------------------------------------------------------------------------------------- data

/// `assets/data/new_maps/plumb_line.ron` `art` (the rest of the file is the sim's).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ArtData {
    pub sky: SkyData,
    pub line: line::LineArt,
}

#[derive(Deserialize)]
struct File {
    art: ArtData,
}

const RON: &str = include_str!("../../../../../assets/data/new_maps/plumb_line.ron");

impl ArtData {
    pub fn embedded() -> Self {
        ron::from_str::<File>(RON).expect("assets/data/new_maps/plumb_line.ron is valid").art
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("new_maps").join("plumb_line.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str::<File>(&t)) {
            Ok(Ok(f)) => f.art,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }
}

// ---------------------------------------------------------------------------------------------- building

/// The finished art: the site by chunk, the Line (near and far), the surroundings.
pub struct PlumbMeshes {
    pub chunks: BTreeMap<(i32, i32), ArtMesh>,
    pub line_near: ArtMesh,
    pub line_far: ArtMesh,
    pub far: ArtMesh,
    /// The mesas on the skyline (drawn without fog: `far::skyline`).
    pub skyline: ArtMesh,
}

impl PlumbMeshes {
    /// The whole site in one mesh (the tests and the preview).
    pub fn site(&self) -> ArtMesh {
        let mut all = ArtMesh::default();
        for c in self.chunks.values() {
            all.append(c);
        }
        all
    }
}

/// The chunk a design point lies in.
pub fn chunk_of(x: f32, y: f32) -> (i32, i32) {
    ((x / CHUNK).floor() as i32, (y / CHUNK).floor() as i32)
}

/// Moves every triangle of `m` into the chunk its middle lies in.
fn split_into_chunks(chunks: &mut BTreeMap<(i32, i32), ArtMesh>, m: ArtMesh) {
    use crate::harbour::mesh::to_design;
    for (paint, part) in m.parts {
        for t in part.indices.chunks(3) {
            let p = [t[0], t[1], t[2]].map(|i| Vec3::from_array(part.positions[i as usize]));
            let c = to_design((p[0] + p[1] + p[2]) / 3.0);
            let dst = chunks.entry(chunk_of(c.x, c.y)).or_default().parts.entry(paint).or_default();
            let base = dst.positions.len() as u32;
            // (a blend skirt's weights go with its corners; a part without any keeps none)
            if !part.weights.is_empty() {
                dst.weights.resize(base as usize, 1.0);
            }
            for (k, &i) in t.iter().enumerate() {
                dst.positions.push(part.positions[i as usize]);
                dst.normals.push(part.normals[i as usize]);
                dst.indices.push(base + k as u32);
                if !part.weights.is_empty() {
                    dst.weights.push(part.weight(i as usize));
                }
            }
        }
    }
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art(data: &ArtData) -> PlumbMeshes {
    use crate::harbour::mesh::design_box;
    use vetf_map_plumb_line::layout::LOWER_Z;
    let (_, art) = vetf_map_plumb_line::build_art();
    let mut chunks: BTreeMap<(i32, i32), ArtMesh> = BTreeMap::new();
    // the story's set pieces: Ribbon 4 fallen across Spindle with the memorial, the Rim's two lifts' tracks
    let mut sets = ArtMesh::default();
    ribbon::draw(&mut sets, &art);
    incline::draw(&mut sets, vetf_map_plumb_line::data::PlumbData::embedded());
    split_into_chunks(&mut chunks, sets);
    for p in &art.pieces {
        let (a, b) = design_box(p.min, p.max);
        let c = (a + b) * 0.5;
        kit::piece(chunks.entry(chunk_of(c.x, c.y)).or_default(), p);
    }
    for o in &art.openings {
        let (a, b) = design_box(o.min, o.max);
        let c = (a + b) * 0.5;
        kit::opening(chunks.entry(chunk_of(c.x, c.y)).or_default(), o);
    }
    for o in &art.octagons {
        kit::octagon(chunks.entry(chunk_of(o.x, o.y)).or_default(), o);
    }
    // the fill pass's pieces (buildings' walls, floors and stairs, furniture, cover: `plumb_line.ron` `fill`)
    for p in &art.fill {
        kit::fill_piece(chunks.entry(chunk_of(p.position[0] as f32, p.position[1] as f32)).or_default(), p);
    }
    // the open desert's paint (drifts and gravel pans), on the bare ochre slabs only
    let earth_rects: Vec<(f32, f32, f32, f32)> = art
        .pieces
        .iter()
        .filter(|p| {
            p.role == vetf_map_plumb_line::layout::Role::Ground && p.look == vetf_sim::movement::collision::Look::Ground
        })
        .map(|p| {
            let (a, b) = design_box(p.min, p.max);
            (a.x, a.y, b.x, b.y)
        })
        .collect();
    let earth = |x: f32, y: f32| earth_rects.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1);
    let mut desert = ArtMesh::default();
    desert::dress(&mut desert, &earth);
    split_into_chunks(&mut chunks, desert);
    // the ground's relief (the open zones, the Camp Wash), where the height field is the ground
    let mut ground = ArtMesh::default();
    relief::draw(&mut ground);
    split_into_chunks(&mut chunks, ground);
    // the enterable buildings' outsides dressed (frames, sills, canopies, awnings, trims), each in its own chunk
    let buildings = town::fill_buildings(&art.fill);
    for b in &buildings {
        let c = (b.lo + b.hi) * 0.5;
        let m = chunks.entry(chunk_of(c.x, c.y)).or_default();
        if halls::is_hall(&b.id) {
            let mut hall = ArtMesh::default();
            halls::dress_hall(&mut hall, b);
            split_into_chunks(&mut chunks, hall);
        } else {
            town::dress_building(m, b);
        }
    }
    // Spindle's streets round every block, massing or enterable, in the chunk of the block they run round
    let mut blocks: Vec<(f32, f32, f32, f32)> = art
        .pieces
        .iter()
        .filter(|p| {
            matches!(p.role, vetf_map_plumb_line::layout::Role::Block(vetf_map_plumb_line::layout::Style::Spindle(_)))
        })
        .map(|p| {
            let (a, b) = design_box(p.min, p.max);
            (a.x, a.y, b.x, b.y)
        })
        .collect();
    blocks.extend(buildings.iter().filter(|b| b.id.starts_with("sp_")).map(|b| (b.lo.x, b.lo.y, b.hi.x, b.hi.y)));
    let blocks = terraces(blocks);
    let solids: Vec<(Vec3, Vec3)> = art.fill.iter().filter(|p| p.collides).filter_map(town::piece_box).collect();
    let clear = |x0: f32, y0: f32, x1: f32, y1: f32| {
        !solids
            .iter()
            .any(|(a, b)| a.x < x1 && b.x > x0 && a.y < y1 && b.y > y0 && b.z > LOWER_Z + 0.05 && a.z < LOWER_Z + 3.0)
    };
    let mut streets = ArtMesh::default();
    town::streets(&mut streets, &blocks, &clear);
    split_into_chunks(&mut chunks, streets);
    // the tether base's lattice, cables, lamps and paving
    let mut base = ArtMesh::default();
    base::dress(&mut base);
    split_into_chunks(&mut chunks, base);
    let (cx, cy) = vetf_map_plumb_line::layout::CRADLE;
    kit::markings(chunks.entry(chunk_of(cx, cy)).or_default());
    let (near, far_line) = line::ribbon(&data.line);
    let mut far = ArtMesh::default();
    far::build(&mut far);
    let mut skyline = ArtMesh::default();
    far::skyline(&mut skyline);
    PlumbMeshes { chunks, line_near: near, line_far: far_line, far, skyline }
}

/// Spindle's blocks with each terrace (lots joined across their side streets, `layout::spindle_blocks`) as one
/// block, so the streets' kerbs and doors go round the terrace and not into its joins; sorted.
fn terraces(mut blocks: Vec<(f32, f32, f32, f32)>) -> Vec<(f32, f32, f32, f32)> {
    let touch = |p: &(f32, f32, f32, f32), q: &(f32, f32, f32, f32)| {
        ((p.2 - q.0).abs() < 0.01 || (q.2 - p.0).abs() < 0.01) && p.1 < q.3 && q.1 < p.3
    };
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for i in 0..blocks.len() {
            for j in i + 1..blocks.len() {
                if touch(&blocks[i], &blocks[j]) {
                    let (p, q) = (blocks[i], blocks.remove(j));
                    blocks[i] = (p.0.min(q.0), p.1.min(q.1), p.2.max(q.2), p.3.max(q.3));
                    merged = true;
                    break 'outer;
                }
            }
        }
    }
    blocks.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
    blocks
}

// ---------------------------------------------------------------------------------------------- spawning

fn mat(
    mats: &mut HashMap<(Paint, bool), Handle<CelMaterial>>,
    materials: &mut Assets<CelMaterial>,
    paint: Paint,
    fogless: bool,
    cel: CelUniform,
) -> Handle<CelMaterial> {
    mats.entry((paint, fogless))
        .or_insert_with(|| {
            let mut m = material(paint, cel);
            if fogless {
                m.base.fog_enabled = false;
            }
            materials.add(m)
        })
        .clone()
}

fn spawn(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    (mut water_materials, mut sky_materials): (ResMut<Assets<WaterMaterial>>, ResMut<Assets<SkyMaterial>>),
) {
    if !draws_own_art(&level.name) {
        return;
    }
    let data = ArtData::load();
    let harbour = HarbourArtData::load();
    let cel = harbour.cel.uniform();
    let art = build_art(&data);
    info!(
        "plumb line art: {} triangles in {} chunks, {} beyond",
        art.chunks.values().map(ArtMesh::triangles).sum::<usize>(),
        art.chunks.len(),
        art.far.triangles()
    );
    let root = commands
        .spawn((Name::new("Skyfoot art"), Transform::default(), Visibility::default(), DespawnOnExit(AppState::InGame)))
        .id();
    let mut mats: HashMap<(Paint, bool), Handle<CelMaterial>> = HashMap::new();
    let water = water_materials.add(crate::harbour::water::material(&harbour.water, cel));
    // (mesh, casts shadows, ignores the fog)
    let mut groups: Vec<(String, ArtMesh, bool, bool)> =
        art.chunks.into_iter().map(|((x, y), m)| (format!("chunk {x},{y}"), m, true, false)).collect();
    groups.push(("the Line".into(), art.line_near, true, true));
    groups.push(("the Line, high".into(), art.line_far, false, true));
    groups.push(("beyond".into(), art.far, false, false));
    groups.push(("the skyline".into(), art.skyline, false, true));
    for (name, group, shadows, fogless) in groups {
        for (paint, mesh) in group.into_meshes() {
            let mesh = meshes.add(mesh);
            if paint == Paint::Water {
                commands.spawn((
                    Name::new(format!("{name}: water")),
                    Mesh3d(mesh),
                    MeshMaterial3d(water.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    ChildOf(root),
                ));
                continue;
            }
            let m = mat(&mut mats, &mut materials, paint, fogless, cel);
            let mut e = commands.spawn((
                Name::new(format!("{name}: {paint:?}")),
                Mesh3d(mesh),
                MeshMaterial3d(m),
                Transform::default(),
                ChildOf(root),
            ));
            if !shadows
                || matches!(paint, Paint::GlassClear | Paint::GlassGlint)
                || paint.emissive() != LinearRgba::BLACK
            {
                e.insert(NotShadowCaster);
            }
        }
    }
    // the climber's moving parts, each one entity per paint under a mover
    let d = vetf_map_plumb_line::data::PlumbData::embedded();
    let mut movers: Vec<(line::Mover, ArtMesh)> = vec![(line::Mover::Car, line::car_mesh(d))];
    for i in 0..4u8 {
        movers.push((line::Mover::Gate(i), line::gate_mesh(i)));
        movers.push((line::Mover::Sledge, line::sledge_mesh(i)));
    }
    movers.push((line::Mover::Incline, incline::car_mesh(d)));
    for (mover, mesh) in movers {
        let parent = commands
            .spawn((Name::new(format!("{mover:?}")), mover, Transform::default(), Visibility::default(), ChildOf(root)))
            .id();
        for (paint, m) in mesh.into_meshes() {
            let h = mat(&mut mats, &mut materials, paint, false, cel);
            commands.spawn((
                Name::new(format!("{paint:?}")),
                Mesh3d(meshes.add(m)),
                MeshMaterial3d(h),
                Transform::default(),
                ChildOf(parent),
            ));
        }
    }
    // each furnished building's key light, one a storey (`plumb_line.ron` `fill.lights`): no shadows
    for l in &d.fill.lights {
        let (r, g, b) = l.colour;
        commands.spawn((
            Name::new("room light"),
            PointLight {
                color: Color::linear_rgb(r, g, b),
                intensity: l.lux * 9.0 * 4.0 * std::f32::consts::PI,
                range: l.range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(crate::harbour::mesh::to_bevy(Vec3::new(l.at.0, l.at.1, l.at.2))),
            ChildOf(root),
        ));
    }
    crate::harbour::sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_map_plumb_line::climber::{self, Part, State, SwitchLog};
    use vetf_map_plumb_line::data::PlumbData;

    #[test]
    fn the_art_data_parses() {
        let d = ArtData::embedded();
        assert!(d.line.top_m > d.line.bands_to_m && d.line.band_m > 1.0 && d.line.lamp_every_m > d.line.band_m);
        assert!(d.line.top_m < crate::harbour::sky::RADIUS, "the Line ends inside the sky dome");
    }

    /// Every fill piece draws inside its own box (a prop fitted to it; trim may stand a few centimetres proud).
    #[test]
    fn every_fill_piece_is_drawn_in_its_box() {
        let (_, art) = vetf_map_plumb_line::build_art();
        assert!(art.fill.len() > 1000);
        let mut props = 0;
        for p in &art.fill {
            let mut m = ArtMesh::default();
            kit::fill_piece(&mut m, p);
            let Some((lo, hi)) = m.bounds() else { panic!("{} draws nothing", p.id) };
            props += kit::fill_prop(p).is_some() as usize;
            let [x, y, z] = p.position.map(|v| v as f32);
            let [dx, dy, dz] = p.dimensions_m.map(|v| v as f32);
            // (a prop's trim, mirrors and lamps may stand a little proud of its catalog box)
            let slack = if kit::fill_prop(p).is_some() { 0.5 } else { 0.06 };
            let r = (dx * dx + dy * dy).sqrt() / 2.0 + slack;
            assert!(
                lo.x >= x - r
                    && hi.x <= x + r
                    && lo.y >= y - r
                    && hi.y <= y + r
                    // (a rock sinks below the ground)
                    && (lo.z >= z - slack || p.id.ends_with("_rock"))
                    && hi.z <= z + dz + slack,
                "{}: drawn {lo}..{hi}",
                p.id
            );
        }
        // (the route cover and the desert's props went with the story layout: STORY_LAYOUT.md 11)
        assert!(props > 20, "{props} props");
    }

    #[test]
    fn it_only_draws_plumb_line() {
        assert!(draws_own_art("plumb_line"));
        assert!(!draws_own_art("harbour_yard"));
    }

    /// No two paints fight for the same pixels: the site (all its chunks together: they share one depth buffer), the
    /// Line through it, the land beyond, and the climber's parts at rest.
    #[test]
    fn no_faces_flicker() {
        let art = build_art(&ArtData::embedded());
        let mut all = art.site();
        all.append(&art.line_near);
        all.append(&art.far);
        all.append(&art.skyline);
        // (a blend skirt lies on its ground's own triangles by design: the shader's depth bias draws it over them)
        for part in all.parts.values_mut() {
            *part = std::mem::take(part).split_skirts().0;
        }
        let mut bad = all.fighting_faces(40);
        let d = PlumbData::embedded();
        let mut movers = line::car_mesh(d);
        for i in 0..4 {
            movers.append(&line::gate_mesh(i));
            movers.append(&line::sledge_mesh(i));
        }
        bad.extend(movers.fighting_faces(20));
        assert!(bad.is_empty(), "{} fights: {:#?}", bad.len(), bad);
    }

    #[test]
    fn every_chunk_holds_its_triangle_budget() {
        let art = build_art(&ArtData::embedded());
        let budget = 150_000;
        for (k, c) in &art.chunks {
            assert!(c.triangles() < budget, "chunk {k:?}: {} triangles", c.triangles());
        }
        let total: usize = art.chunks.values().map(ArtMesh::triangles).sum();
        assert!(total < 2_000_000, "{total} triangles in the site");
        assert!(art.far.triangles() + art.skyline.triangles() < 400_000, "{} beyond", art.far.triangles());
        assert!(art.chunks.len() >= 20, "{} chunks", art.chunks.len());
    }

    #[test]
    fn every_drawn_piece_is_drawn_in_its_box() {
        // the kit stays inside each solid piece's box (trim may stand a few centimetres proud)
        use crate::harbour::mesh::design_box;
        use vetf_map_plumb_line::layout::Role;
        let (_, art) = vetf_map_plumb_line::build_art();
        for p in &art.pieces {
            if matches!(p.role, Role::InOctagon | Role::Water | Role::Ribbon | Role::Cliff | Role::TrackBed) {
                continue;
            }
            let mut m = ArtMesh::default();
            kit::piece(&mut m, p);
            let Some((lo, hi)) = m.bounds() else { panic!("{:?} at {:?} draws nothing", p.role, p.min) };
            let (a, b) = design_box(p.min, p.max);
            let slack = match p.role {
                Role::Thing(_) => 1.0,
                Role::RimWall | Role::Stair | Role::Block(_) => 1.1,
                _ => 0.06,
            };
            assert!(
                lo.cmpge(a - Vec3::splat(slack)).all() && hi.cmple(b + Vec3::splat(slack)).all(),
                "{:?}: drawn {lo}..{hi}, its box {a}..{b}",
                p.role
            );
        }
    }

    /// The art's movers sit where the sim's collision is: the gates slid open, the sledges run north, the car lifted.
    #[test]
    fn the_movers_follow_their_collision() {
        let d = PlumbData::embedded();
        let t = climber::nominal_departure(d, 0);
        for s in [-150.0, -60.0, -3.0, 10.0, 30.0] {
            let st = State::at(d, t + s, &SwitchLog::default());
            let pieces = climber::pieces(d, &st);
            for i in 0..4u8 {
                let now = pieces.iter().find(|p| p.part == Part::Gate(i)).unwrap();
                let rest = climber::gate_pieces(0.0).into_iter().find(|p| p.part == Part::Gate(i)).unwrap();
                let off = crate::harbour::mesh::to_design(line::Mover::Gate(i).offset(d, &st));
                let (r, n) = (rest.design_box().0, now.design_box().0);
                assert!((r.x + off.x - n.x).abs() < 1e-3 && (r.y + off.y - n.y).abs() < 1e-3, "gate {i} at T{s:+}");
            }
            let sl = pieces.iter().find(|p| p.part == Part::Sledge(0)).unwrap();
            let rest = climber::sledge_pieces(0.0).remove(0);
            let off = crate::harbour::mesh::to_design(line::Mover::Sledge.offset(d, &st));
            assert!((rest.design_box().0.y + off.y - sl.design_box().0.y).abs() < 1e-3);
            if st.collides {
                let floor = pieces.iter().find(|p| p.part == Part::CarFloor).unwrap();
                let off = crate::harbour::mesh::to_design(line::Mover::Car.offset(d, &st));
                assert!((off.z - floor.z1).abs() < 1e-3, "the car's deck at T{s:+}");
            }
        }
        assert!(line::car_mesh(d).triangles() > 200);
        // the Shift Incline's car rides where its deck's collision is, all round its 54 s cycle
        for k in 0..54 {
            let st = State::at(d, t + k as f64, &SwitchLog::default());
            let deck = climber::pieces(d, &st).into_iter().find(|p| p.part == Part::InclineDeck).unwrap();
            let rest = vetf_map_plumb_line::incline::pieces(&d.incline, 0.0).remove(0);
            let off = crate::harbour::mesh::to_design(line::Mover::Incline.offset(d, &st));
            let (r, n) = (rest.design_box(), deck.design_box());
            assert!((r.0.y + off.y - n.0.y).abs() < 1e-3 && (r.1.z + off.z - n.1.z).abs() < 1e-3, "at {k} s");
        }
        assert!(incline::car_mesh(d).triangles() > 50);
    }

    /// Writes the built art for the browser preview (`plumb.bin` and `plumb.json` in the folder `PLUMB_PREVIEW`
    /// names), in Harbour's preview format; the climber posed at `PLUMB_T` seconds (default 590: docked, gates open).
    #[test]
    #[ignore = "PLUMB_PREVIEW=<folder> cargo test -p val_etf export_plumb_preview -- --ignored"]
    fn export_plumb_preview() {
        let dir = std::path::PathBuf::from(std::env::var("PLUMB_PREVIEW").expect("PLUMB_PREVIEW=<folder>"));
        let art = build_art(&ArtData::embedded());
        let t: f64 = std::env::var("PLUMB_T").ok().and_then(|v| v.parse().ok()).unwrap_or(590.0);
        let d = PlumbData::embedded();
        let st = State::at(d, t, &SwitchLog::default());
        let mut moving = ArtMesh::default();
        let mut movers = vec![(line::Mover::Car, line::car_mesh(d))];
        for i in 0..4u8 {
            movers.push((line::Mover::Gate(i), line::gate_mesh(i)));
            movers.push((line::Mover::Sledge, line::sledge_mesh(i)));
        }
        for (mv, mut m) in movers {
            let off = mv.offset(d, &st);
            for p in m.parts.values_mut() {
                for v in &mut p.positions {
                    v[0] += off.x;
                    v[1] += off.y;
                    v[2] += off.z;
                }
            }
            moving.append(&m);
        }
        let site = art.site();
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        // (far: no shadows, line: no fog, as in the game)
        let groups = [
            (false, false, site),
            (false, true, art.line_near),
            (true, true, art.line_far),
            (true, false, art.far),
            (true, true, art.skyline),
            (false, false, moving),
        ];
        for (far, line, group) in groups {
            for (paint, p) in group.parts {
                let (vo, vn) = (bin.len(), p.positions.len());
                bin.extend(p.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let no = bin.len();
                bin.extend(p.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let io = bin.len();
                bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
                let e = paint.emissive();
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(),
                    "emissive": e.red > 0.0, "far": far, "line": line, "pos": vo, "nrm": no, "idx": io, "verts": vn,
                    "count": p.indices.len(),
                }));
            }
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("plumb.bin"), bin).unwrap();
        std::fs::write(dir.join("plumb.json"), index.to_string()).unwrap();
    }

    /// SKYFOOT's floor tests stand its containers on the floor with the sizes it keeps (the sim cannot see this
    /// catalogue): they are this catalogue's (`harbour::containers`).
    #[test]
    fn skyfoot_container_sizes_match_the_catalogue() {
        for (id, size) in vetf_map_plumb_line::features::CONTAINER_SIZES {
            let c = crate::harbour::containers::by_id(id).unwrap_or_else(|| panic!("{id} is in the catalogue"));
            assert_eq!(c.size, size, "{id}");
        }
    }
}
