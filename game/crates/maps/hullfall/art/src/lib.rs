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

pub mod far;
pub mod ground;
pub mod kit;
pub mod listener;

use vetf_art::AppState;
use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
use crate::config::CurrentLevel;
use crate::harbour::mesh::{ArtMesh, to_bevy};
use crate::harbour::{CelMaterial, HarbourArtData, Paint, material, sky};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};
use vetf_map_hullfall::geom::Frame;
use vetf_map_hullfall::kit::Role;
use vetf_map_hullfall::{self as sim, bow};

pub use vetf_map_hullfall::MAP_ID;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        // the cel, water and sky materials and the sky's follow system come with Harbour Yard's plugin
        app.add_systems(OnEnter(AppState::InGame), spawn_hullfall)
            .add_systems(Update, follow_bow.run_if(in_state(AppState::InGame)));
        // capture mode (design/systems/CAPTURE_MODE.md): the Bow follows the job's tick by itself; `settle` shows it
        // at rest after that many settles whatever the tick
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[StateKey {
                key: "settle",
                values: &["0", "1", "2", "3"],
                about: "the Bow at rest after this many settles (its doors and crew pad with it)",
            }],
            apply: capture_settle,
        });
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

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

/// The static art's chunk size (m), the ground's too.
pub const CHUNK_M: f32 = 100.0;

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

/// A pine's crown: two stacked cones round the trunk, sized by its seed.
pub fn crown(m: &mut ArtMesh, at: Vec3, seed: f32) {
    let k = 0.85 + 0.3 * seed;
    // a few centimetres up or down by place, so two crowns that overlap never share a plane
    let at = at + Vec3::Z * 0.06 * ((at.x * 0.37 + at.y * 0.71).fract() - 0.5);
    let paint = if seed > 0.55 { Paint::LeafDark } else { Paint::Leaf };
    m.frustum(paint, at + Vec3::Z * 3.0 * k, at + Vec3::Z * 8.6 * k, 2.7 * k, 1.1 * k, 7);
    m.frustum(paint, at + Vec3::Z * 7.2 * k, at + Vec3::Z * 13.0 * k, 2.0 * k, 0.05, 7);
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> HullMeshes {
    let mut site: BTreeMap<(i32, i32), ArtMesh> = BTreeMap::new();
    for p in sim::static_pieces() {
        if kit::paint(p.role).is_none() {
            continue;
        }
        let faces = kit::faces(&p.frame, &p.shape);
        let n = faces.iter().map(|f| f.0.len()).sum::<usize>().max(1) as f32;
        let mid = faces.iter().flat_map(|f| f.0.iter()).copied().sum::<Vec3>() / n;
        let m = site.entry(chunk_of(mid)).or_default();
        kit::solid(m, p);
        kit::details(m, p);
    }
    for t in sim::trees() {
        if !t.burnt {
            crown(site.entry(chunk_of(t.at)).or_default(), t.at, t.seed);
        }
    }
    let c = sim::layout::crater();
    listener::art(site.entry(chunk_of(c.extend(0.0))).or_default());
    let mut water = ArtMesh::default();
    ground::water(&mut water);
    // the Bow, in its own frame
    let (mut body, mut pad_live, mut pad_dead) = (ArtMesh::default(), ArtMesh::default(), ArtMesh::default());
    for p in bow::pieces() {
        if p.role == Role::Pad {
            kit::draw(&mut pad_live, Paint::SignTeal, &p.frame, &p.shape);
            kit::draw(&mut pad_dead, Paint::SteelDark, &p.frame, &p.shape);
        } else {
            kit::solid(&mut body, p);
            kit::details(&mut body, p);
        }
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
    if !draws_own_art(&level.name) {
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
    if !draws_own_art(&level.name) {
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
        add(&mut commands, root, format!("Site {i} {j}"), m, true);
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
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
}

#[cfg(test)]
mod tests;
