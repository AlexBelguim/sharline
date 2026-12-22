//! OPALINE's art in the ink-and-cel kit (design/maps/cruise_liner/MAP.md), built like Harbour Yard's: the map is
//! code-built (`vetf_map_opaline`) and every collision brush carries a role that [`kit`] models in
//! exactly its box. Round the ship [`far`] builds the sea, the reef, the atoll and the gas giant.
//!
//! **The list.** The collision ship stays level (BUILD_NOTES.md says why), so the art tilts the *world* instead: the
//! sea and everything beyond hang under one entity that [`world_tilt`] turns about the ship's long axis by the list
//! and lifts by the tide, every frame, from the same raid clock and power log the sim uses. Seen from on board the
//! horizon leans and the sea climbs the starboard side, which is what a listing ship looks like from her deck.
//!
//! The movers (lift cars, the stage lift, the flats, the props that slide at each lurch) are drawn from the sim's own
//! mover brushes ([`movers::parts`]): each is modelled once at rest and every frame mapped onto where its brush is now.
//! The ship's lamps dim to emergency light when the switch leaves HOTEL.
//!
//! The ship is split into `CHUNK` m squares (one mesh per paint per square), so the view culls what it cannot see.

// The game's modules under the paths this map's art was written with (it was `val_etf::new_maps::opaline`; the kit
// and these types are `vetf_art`'s now, which the game re-exports where they were).
#[allow(unused_imports)]
use vetf_art::{capture, config, harbour, lighting, render};

pub mod far;
pub mod kit;

use vetf_art::AppState;
use crate::config::CurrentLevel;
use crate::harbour::mesh::{ArtMesh, design_box, to_bevy};
use crate::harbour::sky::SkyMaterial;
use crate::harbour::water::WaterMaterial;
use crate::harbour::{CelMaterial, CelUniform, HarbourArtData, Paint, material};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};
use vetf_map_opaline::data::{Lights, OpalineData};
use vetf_map_opaline::layout::{self, OpalineArt, Zone};
use vetf_map_opaline::movers::{self, Part, Pose};
use vetf_map_opaline::ship::{self, PowerLog};
use vetf_sim::movement::collision::Brush;

pub use vetf_map_opaline::MAP_ID;

/// The ship's chunks' size (m).
pub const CHUNK: f32 = 48.0;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
        app.init_resource::<ListOverride>()
            .add_systems(OnEnter(AppState::InGame), spawn)
            .add_systems(Update, animate.run_if(in_state(AppState::InGame)));
        // capture mode (design/systems/CAPTURE_MODE.md): the power switch's position and a list to show
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[
                StateKey {
                    key: "power",
                    values: &["hotel", "pumps", "beam"],
                    about: "the ECR switch's position all raid",
                },
                StateKey { key: "list_deg", values: &[], about: "the list to show (degrees), over the raid clock's" },
            ],
            apply: |world: &mut World, state: &MapState| {
                use vetf_map_opaline::data::PowerMode;
                let mode = match state.get("power") {
                    Some("pumps") => PowerMode::Pumps,
                    Some("beam") => PowerMode::Beam,
                    _ => PowerMode::Hotel,
                };
                if ship::power_log().mode_at(state.secs()) != mode || !ship::power_log().changes.is_empty() {
                    ship::set_power_log(PowerLog::new(mode));
                }
                let want = ListOverride(state.get("list_deg").and_then(|v| v.parse::<f32>().ok()));
                if *world.resource::<ListOverride>() != want {
                    world.insert_resource(want);
                }
            },
        });
    }
}

/// A list to show instead of the raid clock's (capture mode's `list_deg` state).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ListOverride(pub Option<f32>);

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

// ---------------------------------------------------------------------------------------------- the list

/// How the level world (sea, reef, sky's ground, islands) sits in the level ship's frame for a tide and a list: turned
/// about the ship's long axis (design x through `tide.pivot_y` at sea level) so that the starboard (south, −y) side
/// of the sea rises, and lifted by the tide. Bevy frame. Matches `ship::sea_z_at` exactly on the sea's plane.
pub fn world_tilt(tide: f32, list_deg: f32) -> Transform {
    let pivot = OpalineData::get().tide.pivot_y;
    // design +y toward +z is Bevy −z toward +y: a positive turn about Bevy x; the south side rises, so −list
    let rotation = Quat::from_rotation_x(-list_deg.to_radians());
    let p0 = to_bevy(Vec3::new(0.0, pivot, 0.0));
    let p1 = to_bevy(Vec3::new(0.0, pivot, tide));
    Transform { translation: p1 - rotation * p0, rotation, scale: Vec3::ONE }
}

// ---------------------------------------------------------------------------------------------- building

/// The finished art: the ship by chunk, the sea, what lies beyond, and the movers at rest.
pub struct OpalineMeshes {
    pub chunks: BTreeMap<(i32, i32), ArtMesh>,
    pub sea: ArtMesh,
    pub far: ArtMesh,
    pub movers: Vec<MoverMesh>,
}

/// One mover brush's model: `k` is its index in [`movers::parts`]; `rest` its box (Bevy frame) when modelled.
pub struct MoverMesh {
    pub k: usize,
    pub part: Part,
    pub rest: (Vec3, Vec3),
    pub mesh: ArtMesh,
}

impl OpalineMeshes {
    /// The whole ship in one mesh (the tests and the preview).
    pub fn ship(&self) -> ArtMesh {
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

/// The movers' rest pose: the start of the raid with every lift door shut (so each door has its full size).
pub fn rest_pose() -> Pose {
    let mut p = movers::pose(0.0, &PowerLog::default());
    for l in &mut p.lifts {
        l.1 = 1.0;
    }
    p
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> OpalineMeshes {
    let (_, art) = vetf_map_opaline::opaline_art();
    build_from(&art)
}

pub fn build_from(art: &OpalineArt) -> OpalineMeshes {
    let look = kit::Lookup::new(art);
    let mut chunks: BTreeMap<(i32, i32), ArtMesh> = BTreeMap::new();
    for p in &art.pieces {
        let (a, b) = design_box(p.min, p.max);
        let c = (a + b) * 0.5;
        kit::piece(chunks.entry(chunk_of(c.x, c.y)).or_default(), &look, p);
    }
    for o in &art.openings {
        let (a, b) = design_box(o.min, o.max);
        let c = (a + b) * 0.5;
        kit::opening(chunks.entry(chunk_of(c.x, c.y)).or_default(), o);
    }
    // ceiling lights down the corridors: a lit panel every 5 m
    for r in art.rooms.iter().filter(|r| r.zone == Zone::Corridor) {
        let (a, b) = design_box(r.min, r.max);
        let s = b - a;
        let along_x = s.x >= s.y;
        let len = s.x.max(s.y);
        let n = (len / 5.0).floor().max(1.0) as usize;
        let c = (a + b) * 0.5;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let p = if along_x { Vec3::new(a.x + s.x * t, c.y, b.z) } else { Vec3::new(c.x, a.y + s.y * t, b.z) };
            let (hx, hy) = if along_x { (0.4, 0.15) } else { (0.15, 0.4) };
            chunks.entry(chunk_of(p.x, p.y)).or_default().cuboid(
                Paint::Lamp,
                Vec3::new(p.x - hx, p.y - hy, b.z - 0.05),
                Vec3::new(p.x + hx, p.y + hy, b.z - 0.01),
            );
        }
    }
    let (px, py) = layout::PAD_C;
    kit::helipad_marks(chunks.entry(chunk_of(px, py)).or_default());
    let mut sea = ArtMesh::default();
    far::sea(&mut sea);
    let mut beyond = ArtMesh::default();
    far::build(&mut beyond);
    let movers = movers::parts(&rest_pose())
        .into_iter()
        .enumerate()
        .filter(|(_, (part, _))| *part != Part::Sea)
        .map(|(k, (part, b))| {
            let (a, c) = design_box(b.min, b.max);
            let mut mesh = ArtMesh::default();
            mover_mesh(&mut mesh, part, a, c);
            MoverMesh { k, part, rest: (b.min, b.max), mesh }
        })
        .collect();
    OpalineMeshes { chunks, sea, far: beyond, movers }
}

/// A mover modelled in its box (design frame).
fn mover_mesh(m: &mut ArtMesh, part: Part, a: Vec3, b: Vec3) {
    match part {
        Part::LiftFloor(_) => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.04));
            m.cuboid(Paint::Brass, Vec3::new(a.x, a.y, b.z - 0.04), b);
        }
        Part::LiftRoof(_) => m.cuboid(Paint::Brass, a, b),
        Part::LiftGlass(_) | Part::LiftDoor(_) => m.cuboid(Paint::GlassClear, a, b),
        Part::StageLift => {
            m.cuboid(Paint::WoodDark, a, Vec3::new(b.x, b.y, b.z - 0.06));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.06), b);
        }
        Part::Flat(i) => {
            // painted scenery: a sky, a sea, a reef and a sunset, back to back on a timber frame
            let face = [Paint::SignTeal, Paint::HullBlue, Paint::RoofTeal, Paint::SignCoral][i % 4];
            m.cuboid(face, a, b);
        }
        Part::Prop(i) => prop(m, i, a, b),
        Part::Sea => {}
    }
}

/// The sliding props: the grand piano, the sun loungers, the drinks cart.
fn prop(m: &mut ArtMesh, i: usize, a: Vec3, b: Vec3) {
    let id = OpalineData::get().sliding_props.get(i).map(|p| p.id.as_str()).unwrap_or("");
    let c = (a + b) * 0.5;
    match id {
        "piano" => {
            m.cuboid(Paint::Mahogany, Vec3::new(a.x, a.y, a.z + 0.55), b);
            for (x, y) in [(a.x + 0.15, a.y + 0.15), (b.x - 0.25, a.y + 0.15), (c.x, b.y - 0.25)] {
                m.cuboid(Paint::WoodDark, Vec3::new(x, y, a.z), Vec3::new(x + 0.1, y + 0.1, a.z + 0.55));
            }
            m.cuboid(
                Paint::LineWhite,
                Vec3::new(a.x + 0.1, a.y - 0.02, b.z - 0.32),
                Vec3::new(b.x - 0.1, a.y, b.z - 0.22),
            );
        }
        "drinks_cart" => {
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, a.z + 0.15));
            m.cuboid(Paint::Brass, Vec3::new(a.x, a.y, b.z - 0.08), b);
            m.cuboid(
                Paint::Steel,
                Vec3::new(a.x + 0.05, a.y + 0.05, a.z + 0.15),
                Vec3::new(b.x - 0.05, b.y - 0.05, b.z - 0.08),
            );
        }
        _ => {
            // a row of loungers: teak frames, white cushions
            let n = ((b.y - a.y) / 0.7).floor().max(1.0) as usize;
            let w = (b.y - a.y) / n as f32;
            for k in 0..n {
                let (y0, y1) = (a.y + w * k as f32 + 0.05, a.y + w * (k + 1) as f32 - 0.05);
                m.cuboid(Paint::Wood, Vec3::new(a.x, y0, a.z), Vec3::new(b.x, y1, a.z + 0.3));
                m.cuboid(
                    Paint::Wrap,
                    Vec3::new(a.x + 0.05, y0 + 0.03, a.z + 0.3),
                    Vec3::new(b.x - 0.55, y1 - 0.03, a.z + 0.42),
                );
                m.cuboid(
                    Paint::Wrap,
                    Vec3::new(b.x - 0.55, y0 + 0.03, a.z + 0.3),
                    Vec3::new(b.x - 0.05, y1 - 0.03, b.z),
                );
            }
        }
    }
}

/// Maps a mover's rest box onto its box now: the scale and offset (Bevy frame) that carry one onto the other.
pub fn mover_transform(rest: (Vec3, Vec3), now: &Brush) -> Transform {
    let size0 = (rest.1 - rest.0).max(Vec3::splat(1e-4));
    let scale = (now.max - now.min).max(Vec3::splat(1e-4)) / size0;
    Transform { translation: now.min - rest.0 * scale, rotation: Quat::IDENTITY, scale }
}

/// Where the ship's lamps hang: over the big public rooms, under their ceilings.
pub fn lamp_spots(art: &OpalineArt) -> Vec<Vec3> {
    let mut v = vec![];
    for r in &art.rooms {
        if !matches!(
            r.zone,
            Zone::Lobby
                | Zone::Theatre
                | Zone::Casino
                | Zone::Dining
                | Zone::Ecr
                | Zone::Bridge
                | Zone::Gallery
                | Zone::Arcade
                | Zone::Corridor
        ) {
            continue;
        }
        let (a, b) = design_box(r.min, r.max);
        let s = b - a;
        // the cabin deck's corridors (long and narrow: one lamp per 20 m); the big rooms, one per 16 m
        let corridor = r.zone == Zone::Corridor;
        if corridor && ((a.z - layout::Z_L5).abs() > 0.1 || s.x.max(s.y) < 20.0) {
            continue;
        }
        if !corridor && s.x * s.y < 60.0 {
            continue;
        }
        let n = ((s.x.max(s.y)) / if corridor { 20.0 } else { 16.0 }).ceil().max(1.0) as usize;
        for k in 0..n {
            let f = (k as f32 + 0.5) / n as f32;
            let p = if s.x >= s.y {
                Vec3::new(a.x + s.x * f, (a.y + b.y) / 2.0, b.z - 0.6)
            } else {
                Vec3::new((a.x + b.x) / 2.0, a.y + s.y * f, b.z - 0.6)
            };
            v.push(p);
        }
    }
    v.truncate(40);
    v
}

// ---------------------------------------------------------------------------------------------- spawning

/// The world that leans against the ship (the sea and everything beyond).
#[derive(Component)]
pub struct Tilted;

/// A mover brush's model: its index in [`movers::parts`] and its rest box.
#[derive(Component)]
pub struct MoverArt {
    pub k: usize,
    pub rest: (Vec3, Vec3),
}

/// One of the ship's lamps, at its full brightness.
#[derive(Component)]
pub struct ShipLamp {
    pub lumens: f32,
}

fn mat(
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    materials: &mut Assets<CelMaterial>,
    paint: Paint,
    cel: CelUniform,
) -> Handle<CelMaterial> {
    mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone()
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
    let harbour = HarbourArtData::load();
    let cel = harbour.cel.uniform();
    let (_, plan) = vetf_map_opaline::opaline_art();
    let art = build_from(&plan);
    info!(
        "opaline art: {} triangles in {} chunks, {} in the movers, {} beyond",
        art.chunks.values().map(ArtMesh::triangles).sum::<usize>(),
        art.chunks.len(),
        art.movers.iter().map(|m| m.mesh.triangles()).sum::<usize>(),
        art.far.triangles()
    );
    let root = commands
        .spawn((Name::new("Opaline art"), Transform::default(), Visibility::default(), DespawnOnExit(AppState::InGame)))
        .id();
    let tilted = commands
        .spawn((
            Name::new("The world (leans by the list)"),
            Tilted,
            world_tilt(0.0, 0.0),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let water = water_materials.add(crate::harbour::water::material(&harbour.water, cel));
    // (name, mesh, parent, casts shadows)
    let mut groups: Vec<(String, ArtMesh, Entity, bool)> =
        art.chunks.into_iter().map(|((x, y), m)| (format!("chunk {x},{y}"), m, root, true)).collect();
    groups.push(("the sea".into(), art.sea, tilted, false));
    groups.push(("beyond".into(), art.far, tilted, false));
    for (name, group, parent, shadows) in groups {
        for (paint, mesh) in group.into_meshes() {
            let mesh = meshes.add(mesh);
            if paint == Paint::Water {
                commands.spawn((
                    Name::new(format!("{name}: water")),
                    Mesh3d(mesh),
                    MeshMaterial3d(water.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    ChildOf(parent),
                ));
                continue;
            }
            let m = mat(&mut mats, &mut materials, paint, cel);
            let mut e = commands.spawn((
                Name::new(format!("{name}: {paint:?}")),
                Mesh3d(mesh),
                MeshMaterial3d(m),
                Transform::default(),
                ChildOf(parent),
            ));
            if !shadows
                || matches!(paint, Paint::GlassClear | Paint::GlassGlint)
                || paint.emissive() != LinearRgba::BLACK
            {
                e.insert(NotShadowCaster);
            }
        }
    }
    for mv in art.movers {
        let parent = commands
            .spawn((
                Name::new(format!("{:?}", mv.part)),
                MoverArt { k: mv.k, rest: mv.rest },
                Transform::default(),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        for (paint, m) in mv.mesh.into_meshes() {
            let h = mat(&mut mats, &mut materials, paint, cel);
            let mut e = commands.spawn((
                Name::new(format!("{paint:?}")),
                Mesh3d(meshes.add(m)),
                MeshMaterial3d(h),
                Transform::default(),
                ChildOf(parent),
            ));
            if matches!(paint, Paint::GlassClear) {
                e.insert(NotShadowCaster);
            }
        }
    }
    // the ship's lamps (the shed lamps' light, hung at a cabin ceiling's height)
    let lamps = crate::harbour::ShedLamps { at_m: 3.0, ..harbour.shed_lamps };
    let (r, g, b) = lamps.color;
    for at in lamp_spots(&plan) {
        commands.spawn((
            Name::new("Ship lamp"),
            ShipLamp { lumens: lamps.lumens() },
            PointLight {
                color: Color::linear_rgb(r, g, b),
                intensity: lamps.lumens(),
                range: 14.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(at)),
            ChildOf(root),
        ));
    }
    crate::harbour::sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &harbour.sky, root);
}

/// Poses the world's lean, the movers and the lamps from the match tick and the power log (as the sim does).
fn animate(
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    mut tilt: Query<&mut Transform, (With<Tilted>, Without<MoverArt>)>,
    mut parts: Query<(&MoverArt, &mut Transform), Without<Tilted>>,
    mut lamps: Query<(&ShipLamp, &mut PointLight)>,
    list_override: Res<ListOverride>,
) {
    let Some(timeline) = timeline else { return };
    if parts.is_empty() && tilt.is_empty() {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let t = ship::raid_secs(timeline.tick().0, hz) + fixed.overstep_fraction() / hz;
    let log = ship::power_log();
    let pose = movers::pose(t, &log);
    for mut tf in &mut tilt {
        let want = world_tilt(pose.tide, list_override.0.unwrap_or(pose.list_deg));
        if *tf != want {
            *tf = want;
        }
    }
    let now = movers::parts(&pose);
    for (m, mut tf) in &mut parts {
        if let Some((_, b)) = now.get(m.k) {
            let want = mover_transform(m.rest, b);
            if *tf != want {
                *tf = want;
            }
        }
    }
    let emergency = OpalineData::get().effects(log.mode_at(t)).lights == Lights::Emergency;
    for (l, mut light) in &mut lamps {
        let (want, colour) =
            if emergency { (l.lumens * 0.15, Color::linear_rgb(1.0, 0.25, 0.15)) } else { (l.lumens, light.color) };
        if light.intensity != want {
            light.intensity = want;
            light.color = colour;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_map_opaline::layout::Role;

    #[test]
    fn it_only_draws_opaline() {
        assert!(draws_own_art("opaline"));
        assert!(!draws_own_art("harbour_yard"));
    }

    /// The world leans the right way: with the ship listing to starboard the sea on her starboard (south) side is
    /// higher, and the art's sea lies exactly where the sim's swim floor puts it (a swim depth under it).
    #[test]
    fn the_world_leans_to_starboard_like_the_sims_sea() {
        let d = OpalineData::get();
        for (tide, list) in [(0.0, 0.0), (0.4, 3.0), (1.0, 8.5)] {
            let tf = world_tilt(tide, list);
            for y in [layout::Y_S - 10.0, layout::Y_S, 60.0, layout::Y_N, layout::Y_N + 10.0] {
                // a point of the level sea, carried into the ship's frame
                let p = crate::harbour::mesh::to_design(tf.transform_point(to_bevy(Vec3::new(150.0, y, 0.0))));
                // the sim's sea at the same ship-frame y
                let want = ship::sea_z_at(tide, list, p.y);
                assert!((p.z - want).abs() < 1e-3, "tide {tide} list {list} y {y}: art {} sim {want}", p.z);
                let swim = movers::swim_z(tide, list, p.y);
                assert!((p.z - swim - d.sea.swim_depth_m).abs() < 1e-3);
            }
            if list > 0.0 {
                let south = crate::harbour::mesh::to_design(tf.transform_point(to_bevy(Vec3::new(150.0, 30.0, 0.0))));
                let north = crate::harbour::mesh::to_design(tf.transform_point(to_bevy(Vec3::new(150.0, 90.0, 0.0))));
                assert!(south.z > north.z, "the starboard sea is the higher");
            }
        }
    }

    /// No two paints fight for the same pixels: the ship (all its chunks together), the world beyond, the movers at
    /// rest.
    #[test]
    fn no_faces_flicker() {
        let art = build_art();
        let mut all = art.ship();
        all.append(&art.sea);
        let mut bad = all.fighting_faces(40);
        bad.extend(art.far.fighting_faces(20));
        let mut movers = ArtMesh::default();
        for m in &art.movers {
            movers.append(&m.mesh);
        }
        bad.extend(movers.fighting_faces(20));
        assert!(bad.is_empty(), "{} fights: {:#?}", bad.len(), bad);
    }

    #[test]
    fn every_chunk_holds_its_triangle_budget() {
        let art = build_art();
        for (k, c) in &art.chunks {
            assert!(c.triangles() < 150_000, "chunk {k:?}: {} triangles", c.triangles());
        }
        let total: usize = art.chunks.values().map(ArtMesh::triangles).sum();
        assert!(total < 1_500_000, "{total} triangles in the ship");
        assert!(art.far.triangles() + art.sea.triangles() < 200_000, "{} beyond", art.far.triangles());
        assert!(art.chunks.len() >= 6, "{} chunks", art.chunks.len());
        let movers: usize = art.movers.iter().map(|m| m.mesh.triangles()).sum();
        assert!(movers < 20_000, "{movers} in the movers");
    }

    /// The kit stays inside each piece's box (trim may stand a few centimetres proud), so what you see is what you
    /// stand on.
    #[test]
    fn every_drawn_piece_is_drawn_in_its_box() {
        let (_, art) = vetf_map_opaline::opaline_art();
        let look = kit::Lookup::new(&art);
        for p in &art.pieces {
            let mut m = ArtMesh::default();
            kit::piece(&mut m, &look, p);
            let Some((lo, hi)) = m.bounds() else {
                // a structural box wholly buried in others draws nothing, which is right
                assert!(
                    matches!(p.role, Role::Mass | Role::Slab | Role::TowerWall | Role::Landing | Role::Circle),
                    "{:?} at {:?} draws nothing",
                    p.role,
                    p.min
                );
                continue;
            };
            let (a, b) = design_box(p.min, p.max);
            let slack = match p.role {
                Role::Bollard | Role::Windlass => 0.6,
                // the pool's water stands above its basin (the basin is the hole's floor)
                Role::PoolBasin => 1.2,
                Role::SlideTower
                | Role::Mast
                | Role::Proscenium
                | Role::Shelf
                | Role::GlassWall
                | Role::DomeRoof
                | Role::Genset
                | Role::PadLocker
                | Role::Switchboard
                | Role::Console
                | Role::Fill
                | Role::VaultDoor => 0.08,
                _ => 0.03,
            };
            assert!(
                lo.cmpge(a - Vec3::splat(slack)).all() && hi.cmple(b + Vec3::splat(slack)).all(),
                "{:?}: drawn {lo}..{hi}, its box {a}..{b}",
                p.role
            );
        }
    }

    /// Every mover's model maps onto its brush wherever the brush goes (the lift doors shrink as they open).
    #[test]
    fn the_movers_follow_their_collision() {
        let art = build_art();
        let log = PowerLog::default();
        for t in [0.0, 13.0, 47.5, 300.0, 911.0, 1500.0] {
            let now = movers::parts(&movers::pose(t, &log));
            for m in &art.movers {
                let b = &now[m.k].1;
                assert_eq!(now[m.k].0, m.part, "the parts keep their order");
                let tf = mover_transform(m.rest, b);
                let (lo, hi) = (tf.transform_point(m.rest.0), tf.transform_point(m.rest.1));
                assert!(lo.distance(b.min) < 1e-3 && hi.distance(b.max) < 1e-3, "{:?} at {t}s", m.part);
            }
        }
        assert!(
            art.movers.iter().any(|m| matches!(m.part, Part::Prop(_)))
                && art.movers.iter().any(|m| m.part == Part::StageLift)
        );
    }

    /// Every container `loot.ron` can put at a spot fits there: its whole footprint (turned to the spot's yaw) stands
    /// clear of the collision, on its floor. (After RIMEWELL's `every_container_fits_its_spot`.)
    #[test]
    fn every_container_fits_its_spot() {
        use crate::harbour::containers;
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets/maps/opaline/loot.ron"),
        )
        .unwrap();
        let file = vetf_sim::build_mode::Placements::from_ron(&text).expect("loot.ron");
        let level = vetf_map_opaline::build().unwrap();
        let mut bad = Vec::new();
        for s in &file.loot_spots {
            let [x, y, z] = s.position.map(|v| v as f32);
            let yaw = s.yaw_deg.unwrap_or(0.0) as f32;
            for id in s.choices.keys().filter(|k| k.as_str() != "none") {
                let Some(c) = containers::by_id(id) else {
                    bad.push(format!("{}: no container {id}", s.id));
                    continue;
                };
                let (len, wid, h) = c.size;
                let turned = (yaw / 90.0).round() as i32 % 2 != 0;
                let (hx, hy) = if turned { (wid / 2.0, len / 2.0) } else { (len / 2.0, wid / 2.0) };
                let centre = Vec3::new(x, z + h / 2.0 + 0.04, -y);
                let half = Vec3::new(hx - 0.03, h / 2.0 - 0.03, hy - 0.03);
                if !level.world.box_free(centre, half) {
                    bad.push(format!("{} ({id}, {len:.1} x {wid:.1} x {h:.1} at yaw {yaw}) does not fit", s.id));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_lamps_hang_in_rooms() {
        let (_, art) = vetf_map_opaline::opaline_art();
        let spots = lamp_spots(&art);
        assert!(spots.len() >= 8, "{} lamps", spots.len());
        let look = kit::Lookup::new(&art);
        for p in spots {
            assert!(look.zone(p).is_some() && !look.buried(p), "a lamp at {p} hangs in no room");
        }
    }

    /// Writes the built art for the browser preview (`opaline.bin` and `opaline.json` in the folder `OPALINE_PREVIEW`
    /// names), in Harbour's preview format; the movers and the world's lean at `OPALINE_T` raid seconds (default 600).
    #[test]
    #[ignore = "OPALINE_PREVIEW=<folder> cargo test -p val_etf export_opaline_preview -- --ignored"]
    fn export_opaline_preview() {
        let dir = std::path::PathBuf::from(std::env::var("OPALINE_PREVIEW").expect("OPALINE_PREVIEW=<folder>"));
        let art = build_art();
        let t: f32 = std::env::var("OPALINE_T").ok().and_then(|v| v.parse().ok()).unwrap_or(600.0);
        let pose = movers::pose(t, &PowerLog::default());
        let now = movers::parts(&pose);
        let place = |m: &ArtMesh, tf: Transform| {
            let mut m = ArtMesh { parts: m.parts.clone(), ..default() };
            for p in m.parts.values_mut() {
                for v in &mut p.positions {
                    *v = tf.transform_point(Vec3::from_array(*v)).to_array();
                }
                for n in &mut p.normals {
                    *n = (tf.rotation * Vec3::from_array(*n)).to_array();
                }
            }
            m
        };
        let mut moving = ArtMesh::default();
        for m in &art.movers {
            moving.append(&place(&m.mesh, mover_transform(m.rest, &now[m.k].1)));
        }
        let lean = world_tilt(pose.tide, pose.list_deg);
        let ship = art.ship();
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        for (far, group) in
            [(false, ship), (false, moving), (true, place(&art.sea, lean)), (true, place(&art.far, lean))]
        {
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
                    "emissive": e.red > 0.0, "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn,
                    "count": p.indices.len(),
                }));
            }
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("opaline.bin"), bin).unwrap();
        std::fs::write(dir.join("opaline.json"), index.to_string()).unwrap();
    }
}
