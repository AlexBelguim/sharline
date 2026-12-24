//! HULLFALL's art in the ink-and-cel kit (design/maps/colony_wreck/MAP.md 14).
//!
//! The map is code-built (`vetf_map_hullfall`) and every solid carries a role, so the kit ([`kit`])
//! draws each solid in exactly its shape: what you see is what you stand on. The ground ([`ground`]) is drawn from the
//! height field the collision uses, in 100 m chunks; the static solids are chunked the same way, so far ones are
//! culled. The Bow is one moving entity drawn in its own frame: each frame it is put where the collision's posed Bow
//! is ([`vetf_map_hullfall::bow::frame_of`]), so the art never needs the tick; its jammed doors and its
//! crew pad's light follow the same brushes. Beyond the bounds, [`far`] closes the view with pine hills.
//!
//! The paints are Harbour Yard's ([`Paint`]); MAP.md 14.2's colours wait for the coordinator (BUILD_NOTES.md).

// The game's modules under the paths this map's art was written with (it was `val_etf::new_maps::hullfall`; the kit
// and these types are `vetf_art`'s now, which the game re-exports where they were).
#[allow(unused_imports)]
use vetf_art::{capture, config, harbour, lighting, render};

pub mod derrick;
pub mod dress;
pub mod far;
pub mod forest;
pub mod ground;
pub mod hull;
pub mod kit;
pub mod land;
pub mod listener;
pub mod parts;
pub mod power;
pub mod ship;
pub mod sites;
pub mod smoke;
pub mod spots;
pub mod woods;

use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
use crate::config::CurrentLevel;
use crate::harbour::kit::merge;
use crate::harbour::mesh::{ArtMesh, to_bevy};
use crate::harbour::{CelMaterial, HarbourArtData, Paint, material, sky};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};
use vetf_art::AppState;
use vetf_map_hullfall::geom::Frame;
use vetf_map_hullfall::kit::Role;
use vetf_map_hullfall::parts::Part;
use vetf_map_hullfall::{self as sim, bow};

pub use vetf_map_hullfall::MAP_ID;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        // the cel, water and sky materials and the sky's follow system come with Harbour Yard's plugin
        app.add_systems(OnEnter(AppState::InGame), (spawn_hullfall, land::enter))
            .init_resource::<smoke::Skins>()
            .init_resource::<power::Forced>()
            .add_systems(
                Update,
                (power::find_tubes, power::burn, power::horn).chain().run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                (follow_bow, deadman_cable, (smoke::build, smoke::animate).chain(), woods::grow, spots::set_down)
                    .run_if(in_state(AppState::InGame)),
            );
        // capture mode (design/systems/CAPTURE_MODE.md): the Bow follows the job's tick by itself; `settle` shows it
        // at rest after that many settles whatever the tick
        app.add_capture_states(MapStates {
            map: vetf_map_hullfall::new_ground::MAP_ID,
            keys: &[StateKey {
                key: "power",
                values: &["raid", "off", "on"],
                about: "the ship's own lamps: as the raid's levers say, all dark, or all burning",
            }],
            apply: power::capture_power,
        });
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[
                StateKey {
                    key: "settle",
                    values: &["0", "1", "2", "3"],
                    about: "the Bow at rest after this many settles (its doors and crew pad with it)",
                },
                StateKey {
                    key: "ship",
                    values: &["wreck", "whole", "pieces", "hub", "cryo", "cockpit", "tail", "land"],
                    about: "the ship's mock (SHIP.md): the wreck as built, the whole ship in the sky over the map,                             the shaped pieces as they will lie in place of the built hulls, or a part of the new ship (parts.rs) over the map",
                },
            ],
            apply: capture_states,
        });
    }
}

/// The ship's mock (`ship.rs`): shown only in capture's `ship` state.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ShipMock {
    Whole,
    Pieces,
}

/// The built hull sections' art (the Tail and the holds), which the pieces' mock stands in for.
#[derive(Component)]
pub struct BuiltHull;

/// Where the whole ship's mock hangs: 2.5 km over the map, its nose east, so a shot of it has only sky and fog behind.
pub fn whole_ship_frame() -> Frame {
    Frame { o: Vec3::new(260.0, 400.0, 2500.0), u: Vec3::X, v: Vec3::Y, w: Vec3::Z }
}

fn capture_states(world: &mut World, state: &MapState) {
    capture_settle(world, state);
    let ship = state.get("ship").unwrap_or("wreck");
    match ship {
        "hub" => [Part::Hub, Part::Storage, Part::SkinHub].into_iter().for_each(|p| parts::show(world, p)),
        "cockpit" => {
            [Part::Cockpit, Part::SkinNose, Part::Crew, Part::SkinCrew].into_iter().for_each(|p| parts::show(world, p))
        }
        "tail" => [Part::Tail, Part::SkinTail].into_iter().for_each(|p| parts::show(world, p)),
        "land" => land::show(world),
        "cryo" => Part::CRYO.into_iter().chain([Part::SkinCryo]).for_each(|p| parts::show(world, p)),
        _ => {}
    }
    let show = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    let mut q = world.query::<(&mut Visibility, &ShipMock)>();
    for (mut v, mock) in q.iter_mut(world) {
        *v = show(matches!((ship, *mock), ("whole", ShipMock::Whole) | ("pieces", ShipMock::Pieces)));
    }
    let mut q = world.query_filtered::<&mut Visibility, Or<(With<BuiltHull>, With<BowArt>)>>();
    for mut v in q.iter_mut(world) {
        *v = show(ship != "pieces");
    }
}

/// Capture's `settle` state: puts the Bow's art at rest at that stage (over what [`follow_bow`] read from the
/// collision).
fn capture_settle(world: &mut World, state: &MapState) {
    let Some(stage) = state.get("settle").and_then(|s| s.parse::<u32>().ok()) else { return };
    let f = bow::frame(bow::stage_pose(stage));
    let mut q = world.query_filtered::<&mut Transform, With<BowArt>>();
    for mut t in q.iter_mut(world) {
        *t = frame_transform(&f);
    }
    let jammed = !bow::jammed_shut(stage).is_empty();
    let mut q = world.query_filtered::<&mut Visibility, (With<BowDoors>, Without<BowPad>)>();
    for mut v in q.iter_mut(world) {
        *v = if jammed { Visibility::Inherited } else { Visibility::Hidden };
    }
    let live = bow::pad_works(stage);
    let mut q = world.query::<(&mut Visibility, &BowPad)>();
    for (mut v, pad) in q.iter_mut(world) {
        *v = if pad.0 == live { Visibility::Inherited } else { Visibility::Hidden };
    }
}

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes): the old ground or the new.
pub fn draws_own_art(name: &str) -> bool {
    is_old(name) || name == sim::new_ground::MAP_ID
}

/// The map on its first ground: what is only there (the Bow, the cable, the smoke) asks this.
fn is_old(name: &str) -> bool {
    name == MAP_ID
}

/// The static art's chunk size (m), the ground's too.
pub const CHUNK_M: f32 = 100.0;

/// The hull sections' groups in [`HullMeshes::site`]: `(HULL_GROUP + section, 0)`.
pub const HULL_GROUP: i32 = 100;

/// The finished art.
pub struct HullMeshes {
    pub ground: Vec<ground::Chunk>,
    /// The static solids and the forest per 100 m chunk (i, j).
    pub site: BTreeMap<(i32, i32), ArtMesh>,
    /// The river's water.
    pub water: ArtMesh,
    /// The Bow in its own frame: its body, its door leaves, its crew pad lit and dead.
    pub bow: ArtMesh,
    pub bow_doors: ArtMesh,
    pub pad_live: ArtMesh,
    pub pad_dead: ArtMesh,
    pub far: ArtMesh,
}

fn chunk_of(p: Vec3) -> (i32, i32) {
    ((p.x / CHUNK_M).floor().clamp(0.0, 9.0) as i32, (p.y / CHUNK_M).floor().clamp(0.0, 7.0) as i32)
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> HullMeshes {
    let mut site: BTreeMap<(i32, i32), ArtMesh> = BTreeMap::new();
    let pieces = sim::static_pieces();
    // the hull sections' pieces are dressed together ([`hull`]), each filed by its own middle
    let secs = hull::sections();
    let mut in_sec: Vec<Vec<&sim::kit::Piece>> = vec![Vec::new(); secs.len()];
    // the forest's trunks are drawn by [`forest`]
    let mut others: Vec<&sim::kit::Piece> = Vec::new();
    for p in pieces.iter() {
        if kit::paint(p.role).is_none() || matches!(p.role, Role::Trunk | Role::BurntTrunk) {
            continue;
        }
        if let Some(i) = secs.iter().position(|s| dress::same_frame(&s.frame, &p.frame)) {
            in_sec[i].push(p);
            continue;
        }
        others.push(p);
    }
    // each hull section is a group of its own (so capture's `ship` state can hide the built hulls)
    for (i, (s, ps)) in secs.iter().zip(&in_sec).enumerate() {
        for (_, m) in hull::section(s, ps) {
            merge(site.entry((HULL_GROUP + i as i32, 0)).or_default(), m);
        }
    }
    let mut file = |at: Vec3, m: ArtMesh| merge(site.entry(chunk_of(at)).or_default(), m);
    for (f, ps) in sites::by_frame(&others) {
        for (at, m) in sites::place(&f, &ps) {
            file(at, m);
        }
    }
    let trees = sim::trees();
    for t in trees.iter() {
        let mut m = ArtMesh::default();
        if t.burnt {
            forest::snag(&mut m, t);
        } else {
            forest::tree(&mut m, t);
        }
        file(t.at, m);
    }
    for (at, m) in forest::undergrowth(&trees)
        .into_iter()
        .chain(forest::scar_debris())
        .chain(forest::furrows())
        .chain(forest::crater_shards())
        .chain(forest::cut_stumps())
    {
        file(at, m);
    }
    file(sim::hulls::derrick_at().extend(0.0), derrick::art());
    let c = sim::layout::crater();
    listener::art(site.entry(chunk_of(c.extend(0.0))).or_default());
    let mut water = ArtMesh::default();
    ground::water(&mut water);
    // the Bow, in its own frame
    let (mut body, mut pad_live, mut pad_dead) = (ArtMesh::default(), ArtMesh::default(), ArtMesh::default());
    let bow_pieces = bow::pieces();
    let bs = hull::bow_sec();
    let mut dressed = Vec::new();
    for p in bow_pieces.iter() {
        if p.role == Role::Pad {
            kit::draw(&mut pad_live, Paint::SignTeal, &p.frame, &p.shape);
            kit::draw(&mut pad_dead, Paint::SteelDark, &p.frame, &p.shape);
        } else if kit::paint(p.role).is_some() && dress::same_frame(&bs.frame, &p.frame) {
            dressed.push(p);
        } else {
            kit::solid(&mut body, p);
            kit::details(&mut body, p);
        }
    }
    for (_, m) in hull::section(&bs, &dressed) {
        merge(&mut body, m);
    }
    let mut bow_doors = ArtMesh::default();
    for (name, _, _) in bow::BULKHEADS {
        if let Some(leaf) = bow::door_leaf(name) {
            kit::solid(&mut bow_doors, &leaf);
        }
    }
    let mut far_mesh = ArtMesh::default();
    far::build(&mut far_mesh);
    HullMeshes { ground: ground::build(), site, water, bow: body, bow_doors, pad_live, pad_dead, far: far_mesh }
}

/// The Bow's art root (its transform follows the collision).
#[derive(Component)]
pub struct BowArt;
/// The Bow's jammed door leaves (shown once the doors jam).
#[derive(Component)]
pub struct BowDoors;
/// The crew pad lit (`true`) or dead.
#[derive(Component)]
pub struct BowPad(pub bool);

/// One span of the deadman's cable (its index from the winch).
#[derive(Component)]
pub struct CableSpan(pub usize);

/// The cable's spans.
const CABLE_SPANS: usize = 48;
/// How the cable sings in the settle's warning (STORY_LAYOUT 7, small place 20): how far it shivers (m) and how fast
/// (Hz), the most at mid-span.
const CABLE_SING: (f32, f32) = (0.07, 7.0);

/// `pts` as `n + 1` points evenly along it.
fn resample(pts: &[Vec3], n: usize) -> Vec<Vec3> {
    let lens: Vec<f32> = pts.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f32 = lens.iter().sum();
    (0..=n)
        .map(|k| {
            let mut at = total * k as f32 / n as f32;
            for (i, l) in lens.iter().enumerate() {
                if at <= *l || i + 1 == lens.len() {
                    return pts[i].lerp(pts[i + 1], (at / l.max(1e-6)).min(1.0));
                }
                at -= l;
            }
            pts[pts.len() - 1]
        })
        .collect()
}

/// The deadman's cable, from the tractor's winch to the Bow's stern wherever the Bow lies; in the 20 s warning before
/// each settle it sings: it shivers across its line, the most at mid-span. (The sound waits for the game's map audio.)
fn deadman_cable(level: Option<Res<CurrentLevel>>, mut spans: Query<(&mut Transform, &CableSpan)>) {
    let Some(level) = level else { return };
    if !is_old(&level.name) {
        return;
    }
    let Some(f) = bow::frame_of(&level.world.scripted()) else { return };
    let pts = resample(&sim::places::deadman_cable(&f), CABLE_SPANS);
    let raid = level.world.raid_time();
    let t = raid.seconds();
    let warn = sim::data::HullfallData::get().settle.warn_s;
    let sing = bow::settle_at(t).warning.map_or(0.0, |left| CABLE_SING.0 * (1.0 - left / warn).clamp(0.3, 1.0));
    let across = (pts[CABLE_SPANS] - pts[0]).truncate().perp().normalize_or_zero().extend(0.0);
    let at = |k: usize| {
        let mid = (std::f32::consts::PI * k as f32 / CABLE_SPANS as f32).sin();
        pts[k] + across * sing * mid * (std::f32::consts::TAU * CABLE_SING.1 * t).sin()
    };
    for (mut tf, span) in &mut spans {
        let (a, b) = (to_bevy(at(span.0)), to_bevy(at(span.0 + 1)));
        let d = b - a;
        *tf = Transform {
            translation: a,
            rotation: Quat::from_rotation_arc(Vec3::X, d.normalize_or_zero()),
            scale: Vec3::new(d.length().max(1e-3), 1.0, 1.0),
        };
    }
}

/// The transform that puts a mesh built in frame-local coordinates (as if they were design coordinates) where frame
/// `f` is.
pub fn frame_transform(f: &Frame) -> Transform {
    let (u, v, w) = (to_bevy(f.u), to_bevy(f.v), to_bevy(f.w));
    // the mesh's local (x, y, z) went to Bevy (x, z, -y): undo that, then map local x, y, z to u, v, w
    let m = Mat3::from_cols(u, w, -v);
    Transform { translation: to_bevy(f.o), rotation: Quat::from_mat3(&m), scale: Vec3::ONE }
}

#[allow(clippy::type_complexity)]
fn follow_bow(
    level: Option<Res<CurrentLevel>>,
    mut root: Query<&mut Transform, With<BowArt>>,
    mut doors: Query<&mut Visibility, (With<BowDoors>, Without<BowPad>)>,
    mut pads: Query<(&mut Visibility, &BowPad), Without<BowDoors>>,
) {
    let Some(level) = level else { return };
    if !is_old(&level.name) {
        return;
    }
    let brushes = level.world.scripted();
    let Some(f) = bow::frame_of(&brushes) else { return };
    for mut t in &mut root {
        *t = frame_transform(&f);
    }
    let jammed = bow::doors_jammed(&brushes);
    for mut v in &mut doors {
        *v = if jammed { Visibility::Inherited } else { Visibility::Hidden };
    }
    let live = bow::pad_works(bow::stage_of(&f));
    for (mut v, pad) in &mut pads {
        *v = if pad.0 == live { Visibility::Inherited } else { Visibility::Hidden };
    }
}

fn spawn_hullfall(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    mut sky_materials: ResMut<Assets<sky::SkyMaterial>>,
) {
    if !is_old(&level.name) {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let art = build_art();
    info!(
        "hullfall art: {} triangles of ground in {} chunks, {} in {} site chunks, {} in the Bow",
        art.ground.iter().map(|c| c.mesh.triangles()).sum::<usize>(),
        art.ground.len(),
        art.site.values().map(|m| m.triangles()).sum::<usize>(),
        art.site.len(),
        art.bow.triangles()
    );
    let root = commands
        .spawn((
            Name::new("HULLFALL art"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    // one entity per paint of a group, under `parent`; returns them
    let mut add =
        |commands: &mut Commands, parent: Entity, name: String, group: ArtMesh, shadows: bool| -> Vec<Entity> {
            let mut out = Vec::new();
            for (paint, mesh) in group.into_meshes() {
                let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
                let mut e = commands.spawn((
                    Name::new(format!("{name} {paint:?}")),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(m),
                    Transform::default(),
                    ChildOf(parent),
                ));
                if !shadows || paint == Paint::Water || paint.emissive() != LinearRgba::BLACK {
                    e.insert(NotShadowCaster);
                }
                out.push(e.id());
            }
            out
        };
    for c in art.ground {
        add(&mut commands, root, format!("Ground {} {}", c.i, c.j), c.mesh, false);
    }
    for ((i, j), m) in art.site {
        let built = commands
            .spawn((Name::new(format!("Site {i} {j}")), Transform::default(), Visibility::default(), ChildOf(root)))
            .id();
        if i >= HULL_GROUP {
            commands.entity(built).insert(BuiltHull);
        }
        add(&mut commands, built, format!("Site {i} {j}"), m, true);
    }
    // the ship's mock, hidden outside capture's `ship` state
    for (mock, frame, mesh) in
        [(ShipMock::Whole, whole_ship_frame(), ship::whole()), (ShipMock::Pieces, Frame::WORLD, ship::pieces())]
    {
        let e = commands
            .spawn((Name::new("Ship mock"), mock, frame_transform(&frame), Visibility::Hidden, ChildOf(root)))
            .id();
        add(&mut commands, e, "Ship mock".into(), mesh, true);
    }
    add(&mut commands, root, "Water".into(), art.water, false);
    add(&mut commands, root, "Far".into(), art.far, false);
    // the Bow: posed at the start until the collision says otherwise
    let start = bow::frame(bow::stage_pose(0));
    let b = commands
        .spawn((Name::new("The Bow"), BowArt, frame_transform(&start), Visibility::default(), ChildOf(root)))
        .id();
    add(&mut commands, b, "Bow".into(), art.bow, true);
    let d =
        commands.spawn((Name::new("Bow doors"), BowDoors, Transform::default(), Visibility::Hidden, ChildOf(b))).id();
    add(&mut commands, d, "Bow doors".into(), art.bow_doors, true);
    for (live, mesh) in [(true, art.pad_live), (false, art.pad_dead)] {
        let vis = if live { Visibility::Inherited } else { Visibility::Hidden };
        let p = commands
            .spawn((
                Name::new(format!("Crew pad {}", if live { "lit" } else { "dead" })),
                BowPad(live),
                Transform::default(),
                vis,
                ChildOf(b),
            ))
            .id();
        add(&mut commands, p, "Crew pad".into(), mesh, true);
    }
    // the deadman's cable: unit spans laid along it each frame (`deadman_cable`)
    let mut unit = ArtMesh::default();
    unit.bar(Paint::SteelDark, Vec3::ZERO, Vec3::X, 0.05);
    let cable = materials.add(material(Paint::SteelDark, cel));
    for (_, mesh) in unit.into_meshes() {
        let mesh = meshes.add(mesh);
        for k in 0..CABLE_SPANS {
            commands.spawn((
                Name::new(format!("Deadman cable {k}")),
                CableSpan(k),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(cable.clone()),
                Transform::default(),
                NotShadowCaster,
                ChildOf(root),
            ));
        }
    }
    smoke::spawn(&mut commands, &mut meshes, &mut materials, cel, root);
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
}

#[cfg(test)]
mod preview;
#[cfg(test)]
mod tests;
