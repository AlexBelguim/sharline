//! Per-map performance profiles (`assets/data/map_perf.ron`, DESIGN_DELTAS 84; DIRECTION_LOG 33).
//!
//! A map id listed in `map_perf.ron` is drawn with its profile; any other map (Showhome v3 itself included) gets
//! [`DEFAULT`]: no merge, its lights as exported, and the settled scans (pure waste removal, on for every map since
//! DESIGN_DELTAS 95). Showhome v3 (optimized), `showhome_v3_opt`, is the first profile: the same map
//! (`vetf_sim::maps::showhome_v3::canonical_id` gives it the core's content, collision and spawns) with:
//!
//! - **Merged static meshes** ([`MergeSettings`]). The frame is CPU-bound (`render/executor.rs`): every mesh entity
//!   costs the main world's visibility checks and the render world's binning and batching, per view and per shadow
//!   cascade, and the core had about 7 200 of them (5 900 from 400 placed props). Once the kit and the props have
//!   spawned and settled, their static opaque meshes are baked into one mesh per material, part, shadow setting and
//!   vertex layout in each cell of the map ([`merge`]), off the main thread; identical materials from different prop
//!   files become one first. The same triangles with the same materials, shadows and colours, in about a fifth of the
//!   entities. Doors, see-through surfaces, the foliage's hedge boxes and lawns, and anything hidden keep their own.
//! - **No kit lamp lights** (`drop_kit_lights`): the houses' glTF point lights sit at the scene origin, about 720 m
//!   from the houses with a 7 m range.
//! - **Settled scans** (`settled_scans`, on unless a profile turns it off): the kit's per-frame systems
//!   (`showhome_kit`, `build_decals`) skip the meshes, materials and decals they have already handled instead of
//!   looking at every one every frame.
//!
//! - **GPU culling only** (`gpu_culling`, off unless a profile turns it on): the kit's static meshes skip Bevy's CPU
//!   frustum test ([`NoCpuCulling`]). Bevy culls every mesh on the GPU anyway (its GPU preprocessing, on by default
//!   where compute shaders run), so the CPU's per-mesh test for every view and shadow cascade, and the render world's
//!   per-frame visible lists for them, are then left out: the same meshes are drawn. Off on every map: measured in
//!   the renderer (DESIGN_DELTAS 99) it made Landfall Valley's render thread and GPU slower (every such mesh then goes
//!   to every shadow cascade, to be culled there); `VETF_GPU_CULLING=on` tries it.
//!
//! A merge can be prepared and left off (`enabled: false`). Landfall Valley and Old Haven merge since DESIGN_DELTAS
//! 99. `VETF_MAP_MERGE=on` (or `off`) switches every prepared merge on (or off) for a run, to compare;
//! `VETF_SETTLED_SCANS=off` (or `on`) does the same for the settled scans of every map.
//!
//! [`census`] counts what a map spawns (meshes, triangles, shadow casters, lights, materials, textures, alpha,
//! parallax, foliage); the tests compare the two Showhome v3 entries with it.

pub mod merge;
#[cfg(test)]
mod tests;

use crate::AppState;
use crate::config::CurrentLevel;
use crate::foliage::FoliageMaterial;
use crate::foliage::grass::GrassMaterial;
use crate::showhome_ground::{GroundBlendInstalled, ShowhomeGroundMaterial};
use crate::showhome_kit::{ImportedNormalStrength, KitSceneReady, ShowhomeKitMesh, ShowhomeKitPart};
use bevy::asset::AssetId;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoCpuCulling, NoFrustumCulling, RenderLayers, VisibilityRange};
use bevy::ecs::query::QueryData;
use bevy::gltf::{GltfMaterialExtras, GltfMaterialName, GltfMeshName};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::Affine3A;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use merge::MergedMesh;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

pub struct MapPerfPlugin;

impl Plugin for MapPerfPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MapPerfData::load())
            .init_resource::<KitMerge>()
            .add_systems(OnExit(AppState::InGame), |mut merge: ResMut<KitMerge>| *merge = KitMerge::default())
            .add_systems(Update, (drop_kit_lights, merge_kit, gpu_cull_kit).run_if(in_state(AppState::InGame)));
    }
}

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/map_perf.ron`: the maps that have a profile.
#[derive(Resource, Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapPerfData {
    #[serde(default)]
    pub maps: BTreeMap<String, MapPerf>,
    /// What a map without a profile gets: [`DEFAULT`] (unless `VETF_SETTLED_SCANS` changes it for a run).
    #[serde(skip, default = "default_profile")]
    pub fallback: MapPerf,
}

fn default_profile() -> MapPerf {
    DEFAULT
}

/// One map's profile. A switch it leaves out takes [`DEFAULT`]'s value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MapPerf {
    /// Merge the static kit and prop meshes per material and cell ([`merge`]).
    pub merge: Option<MergeSettings>,
    /// Leave out the kit scenes' glTF point and spot lights.
    pub drop_kit_lights: bool,
    /// The kit's per-frame systems skip what they have already handled.
    pub settled_scans: bool,
    /// The kit's static meshes are culled on the GPU only (no CPU frustum test).
    pub gpu_culling: bool,
}

impl Default for MapPerf {
    fn default() -> Self {
        DEFAULT
    }
}

impl MapPerf {
    /// The merge this map runs: its settings, unless it has none or they are switched off.
    pub fn merges(&self) -> Option<&MergeSettings> {
        self.merge.as_ref().filter(|m| m.enabled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MergeSettings {
    /// The merge cells' size (m, x/z): each merged mesh holds one cell's meshes of one material.
    pub cell_m: f32,
    /// Frames without a new kit mesh or material before the merge starts.
    pub settle_frames: u32,
    /// After this long (s, from the map's start) the merge starts with what has loaded.
    pub timeout_s: f32,
    /// A merge prepared but switched off (`false`) is not run.
    #[serde(default = "on")]
    pub enabled: bool,
}

fn on() -> bool {
    true
}

/// The profile of a map without one: no merge, its kit lights as exported, and the settled scans.
pub const DEFAULT: MapPerf = MapPerf { merge: None, drop_kit_lights: false, settled_scans: true, gpu_culling: false };

const EMBEDDED: &str = include_str!("../../../assets/data/map_perf.ron");

impl MapPerfData {
    /// The copy compiled into the binary.
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("game/assets/data/map_perf.ron is valid")
    }

    /// The data folder's copy (tunable without a rebuild), else the built-in one; `VETF_MAP_MERGE` applied.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("map_perf.ron");
        let mut data = match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        };
        data.force_merges(std::env::var("VETF_MAP_MERGE").ok().as_deref());
        data.force_settled_scans(std::env::var("VETF_SETTLED_SCANS").ok().as_deref());
        data.force_gpu_culling(std::env::var("VETF_GPU_CULLING").ok().as_deref());
        data
    }

    /// `VETF_GPU_CULLING=on` culls every map's kit on the GPU only, `off` on the CPU too (to compare); else as the data
    /// says.
    pub fn force_gpu_culling(&mut self, env: Option<&str>) {
        let Some(on) = switch(env) else { return };
        self.fallback.gpu_culling = on;
        for p in self.maps.values_mut() {
            p.gpu_culling = on;
        }
        info!(
            "VETF_GPU_CULLING: the kit culled {} on every map",
            if on { "on the GPU only" } else { "on the CPU too" }
        );
    }

    /// `VETF_SETTLED_SCANS=off` turns the settled scans off on every map, `on` on every map (to compare); else as the
    /// data says.
    pub fn force_settled_scans(&mut self, env: Option<&str>) {
        let Some(on) = switch(env) else { return };
        self.fallback.settled_scans = on;
        for p in self.maps.values_mut() {
            p.settled_scans = on;
        }
        info!("VETF_SETTLED_SCANS: the settled scans {} on every map", if on { "on" } else { "off" });
    }

    /// `VETF_MAP_MERGE=on` switches every prepared merge on, `off` every one off (to compare); else as the data says.
    pub fn force_merges(&mut self, env: Option<&str>) {
        let Some(on) = switch(env) else { return };
        for merge in self.maps.values_mut().filter_map(|m| m.merge.as_mut()) {
            merge.enabled = on;
        }
        info!("VETF_MAP_MERGE: every prepared kit merge switched {}", if on { "on" } else { "off" });
    }

    /// A map's profile by its id (the level name), [`DEFAULT`] for a map without one.
    pub fn for_map(&self, map: &str) -> &MapPerf {
        let map = map.trim();
        self.maps.iter().find(|(k, _)| k.eq_ignore_ascii_case(map)).map_or(&self.fallback, |(_, v)| v)
    }
}

/// An on/off environment switch: `on`, `1`, `true` / `off`, `0`, `false`; anything else is no switch.
fn switch(env: Option<&str>) -> Option<bool> {
    match env.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("on" | "1" | "true") => Some(true),
        Some("off" | "0" | "false") => Some(false),
        _ => None,
    }
}

/// The current level's profile ([`DEFAULT`] without data or a level).
pub fn profile<'a>(data: Option<&'a MapPerfData>, level: Option<&CurrentLevel>) -> &'a MapPerf {
    match (data, level) {
        (Some(d), Some(l)) => d.for_map(&l.name),
        _ => &DEFAULT,
    }
}

// ---------------------------------------------------------------------------------------------- lights

/// `drop_kit_lights`: a glTF light that arrives under a kit scene root is despawned.
fn drop_kit_lights(
    mut commands: Commands,
    data: Option<Res<MapPerfData>>,
    level: Option<Res<CurrentLevel>>,
    lights: Query<Entity, Or<(Added<PointLight>, Added<SpotLight>)>>,
    parents: Query<&ChildOf>,
    roots: Query<(), With<ShowhomeKitPart>>,
) {
    if lights.is_empty() || !profile(data.as_deref(), level.as_deref()).drop_kit_lights {
        return;
    }
    for light in &lights {
        if parents.iter_ancestors(light).any(|a| roots.contains(a)) {
            commands.entity(light).despawn();
        }
    }
}

// ---------------------------------------------------------------------------------------------- GPU culling

/// `gpu_culling`: a kit mesh that arrives is culled on the GPU only. Left as they are: meshes with a visibility range
/// (their LOD fades are decided on the CPU), with no frustum culling at all, or already marked.
fn gpu_cull_kit(
    mut commands: Commands,
    data: Option<Res<MapPerfData>>,
    level: Option<Res<CurrentLevel>>,
    added: Query<
        Entity,
        (Added<ShowhomeKitMesh>, Without<VisibilityRange>, Without<NoFrustumCulling>, Without<NoCpuCulling>),
    >,
) {
    if added.is_empty() || !profile(data.as_deref(), level.as_deref()).gpu_culling {
        return;
    }
    for entity in &added {
        commands.entity(entity).try_insert(NoCpuCulling);
    }
}

// ---------------------------------------------------------------------------------------------- merge

/// A mesh the merge made (its name says its part and material, and how many kit meshes went into it).
#[derive(Component, Debug, Clone, Copy)]
pub struct MergedKitMesh;

/// Where the merge is for the current level.
#[derive(Resource, Default)]
pub struct KitMerge {
    /// The level the state is for.
    level: Option<String>,
    state: MergeState,
}

#[derive(Default)]
enum MergeState {
    /// No merge on this map, or none started yet.
    #[default]
    Off,
    /// Waiting for the kit to settle: quiet frames so far, and when the wait began (real seconds).
    Waiting {
        quiet: u32,
        since: f64,
    },
    Building(Box<Building>),
    Done(MergeReport),
}

/// A merge being built off the main thread, what it will replace, and the plan's report.
struct Building {
    groups: Vec<GroupMeta>,
    task: Task<Vec<Option<Mesh>>>,
    report: MergeReport,
}

/// What the merge did (logged, and read by the tests).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MergeReport {
    /// Kit meshes merged, into this many meshes.
    pub members: usize,
    pub merged: usize,
    /// Kit meshes left as they are, by why.
    pub kept: BTreeMap<&'static str, usize>,
    /// Standard materials the merged meshes used, before and after equal ones became one.
    pub materials_before: usize,
    pub materials_after: usize,
    /// The merge started on its timeout, before everything had settled.
    pub timed_out: bool,
}

impl KitMerge {
    /// The finished merge's report, if it is done.
    pub fn report(&self) -> Option<&MergeReport> {
        match &self.state {
            MergeState::Done(r) => Some(r),
            _ => None,
        }
    }
}

/// A kit mesh, as the merge sees it.
#[derive(QueryData)]
pub struct KitMember {
    entity: Entity,
    part: &'static ShowhomeKitMesh,
    mesh: &'static Mesh3d,
    transform: &'static GlobalTransform,
    aabb: Option<&'static Aabb>,
    standard: Option<&'static MeshMaterial3d<StandardMaterial>>,
    ground: Option<&'static MeshMaterial3d<ShowhomeGroundMaterial>>,
    material_name: Option<&'static GltfMaterialName>,
    extras: Option<&'static GltfMaterialExtras>,
    strength: Option<&'static ImportedNormalStrength>,
    no_cast: Has<NotShadowCaster>,
    no_receive: Has<NotShadowReceiver>,
    visibility: &'static Visibility,
    inherited: &'static InheritedVisibility,
    special: (Has<VisibilityRange>, Has<RenderLayers>, Has<NoFrustumCulling>, Has<MergedKitMesh>),
    ground_installed: Has<GroundBlendInstalled>,
}

/// Whether the kit has settled enough to merge: every kit scene has spawned, every mesh and material has loaded,
/// the ground's blend materials are in and the glTF normal strengths applied.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Settle {
    pub roots: usize,
    pub ready_roots: usize,
    pub meshes: usize,
    pub loading: usize,
    pub ground_pending: usize,
    pub strength_pending: usize,
}

impl Settle {
    pub fn ready(&self) -> bool {
        self.roots > 0
            && self.ready_roots == self.roots
            && self.meshes > 0
            && self.loading == 0
            && self.ground_pending == 0
            && self.strength_pending == 0
    }
}

/// A ground mesh still drawn with its glTF material, waiting for the ground blend to replace it.
fn ground_blend_pending(m: &KitMemberItem) -> bool {
    m.standard.is_some()
        && !m.ground_installed
        && (m.material_name.is_some_and(|n| crate::showhome_ground::is_ground_blend(&n.0))
            || m.extras.is_some_and(|e| e.value.contains("showhome_ground_blend")))
}

/// [`Settle`] now.
pub fn settle(
    roots: &Query<Has<KitSceneReady>, With<ShowhomeKitPart>>,
    members: &Query<KitMember>,
    meshes: &Assets<Mesh>,
    standards: &Assets<StandardMaterial>,
    grounds: &Assets<ShowhomeGroundMaterial>,
    strengths: Option<&crate::showhome_kit::NormalStrengthState>,
) -> Settle {
    let mut s = Settle { roots: roots.iter().count(), ready_roots: roots.iter().filter(|r| *r).count(), ..default() };
    for m in members {
        if m.special.3 {
            continue;
        }
        s.meshes += 1;
        let material = match (m.standard, m.ground) {
            (Some(h), _) => standards.get(&h.0).map(|_| ()),
            (_, Some(h)) => grounds.get(&h.0).map(|_| ()),
            _ => Some(()),
        };
        if meshes.get(&m.mesh.0).is_none() || material.is_none() {
            s.loading += 1;
        }
        if ground_blend_pending(&m) {
            s.ground_pending += 1;
        }
        if m.strength.is_some()
            && let Some(h) = m.standard
            && standards.get(&h.0).is_some_and(|mat| mat.normal_map_texture.is_some())
            && !strengths.is_some_and(|st| st.is_processed(h.0.id()))
        {
            s.strength_pending += 1;
        }
    }
    s
}

/// The test-side view of [`settle`] (a one-off system).
#[cfg(test)]
pub fn settle_system(
    roots: Query<Has<KitSceneReady>, With<ShowhomeKitPart>>,
    members: Query<KitMember>,
    meshes: Res<Assets<Mesh>>,
    standards: Res<Assets<StandardMaterial>>,
    grounds: Res<Assets<ShowhomeGroundMaterial>>,
    strengths: Option<Res<crate::showhome_kit::NormalStrengthState>>,
) -> Settle {
    settle(&roots, &members, &meshes, &standards, &grounds, strengths.as_deref())
}

/// Why a kit mesh stays as it is, or `None` when it can be merged.
fn keep_reason(
    m: &KitMemberItem,
    meshes: &Assets<Mesh>,
    standards: &Assets<StandardMaterial>,
    hedge: Option<&Handle<StandardMaterial>>,
    door_leaf: &dyn Fn(Entity) -> bool,
) -> Option<&'static str> {
    let (range, layers, no_cull, merged) = m.special;
    if merged {
        return Some("already merged");
    }
    if range || layers || no_cull {
        return Some("LOD range, render layers or no culling");
    }
    if *m.visibility == Visibility::Hidden || !m.inherited.get() {
        return Some("hidden");
    }
    let Some(mesh) = meshes.get(&m.mesh.0) else { return Some("still loading") };
    if merge::layout(mesh).is_none() {
        return Some("vertex layout");
    }
    if m.material_name.is_some_and(|n| crate::foliage::grass::is_lawn(&n.0)) {
        return Some("lawn (the grass reads it)");
    }
    match (m.standard, m.ground) {
        (Some(h), _) => {
            if hedge.is_some_and(|hedge| *hedge == h.0) {
                return Some("hedge box (the foliage hides it)");
            }
            let Some(material) = standards.get(&h.0) else { return Some("still loading") };
            if material.alpha_mode != AlphaMode::Opaque {
                return Some("see-through (sorted one by one)");
            }
            if ground_blend_pending(m) {
                return Some("ground blend not installed");
            }
        }
        (None, Some(_)) => {}
        (None, None) => return Some("another material type"),
    }
    if door_leaf(m.entity) {
        return Some("door (it swings or rolls)");
    }
    None
}

/// What a merged mesh is drawn with.
#[derive(Clone)]
enum MergedMaterial {
    Standard(Handle<StandardMaterial>),
    Ground(Handle<ShowhomeGroundMaterial>),
}

/// One merged mesh to be: its material and the components its members shared, its place, and its members.
struct GroupMeta {
    material: MergedMaterial,
    part: ShowhomeKitPart,
    no_cast: bool,
    no_receive: bool,
    name: Option<String>,
    extras: Option<String>,
    strength: Option<f32>,
    origin: Vec3,
    members: Vec<(Entity, AssetId<Mesh>, Affine3A)>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum MaterialKey {
    Standard(AssetId<StandardMaterial>),
    Ground(AssetId<ShowhomeGroundMaterial>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct GroupKey {
    material: MaterialKey,
    part: ShowhomeKitPart,
    no_cast: bool,
    no_receive: bool,
    layout: merge::Layout,
    cell: (i32, i32),
}

/// Two standard materials are the same when their every value is (textures by handle), with the same glTF name,
/// extras and normal strength (the systems that read those per mesh then treat both alike).
fn material_fingerprint(
    m: &StandardMaterial,
    name: Option<&str>,
    extras: Option<&str>,
    strength: Option<f32>,
) -> String {
    format!("{m:?}|{name:?}|{extras:?}|{:?}", strength.map(f32::to_bits))
}

#[allow(clippy::too_many_arguments)]
fn merge_kit(
    mut commands: Commands,
    data: Option<Res<MapPerfData>>,
    level: Option<Res<CurrentLevel>>,
    time: Res<Time<Real>>,
    mut merge: ResMut<KitMerge>,
    roots: Query<Has<KitSceneReady>, With<ShowhomeKitPart>>,
    members: Query<KitMember>,
    arrivals: Query<
        (),
        (
            With<ShowhomeKitMesh>,
            Or<(
                Added<ShowhomeKitMesh>,
                Changed<MeshMaterial3d<StandardMaterial>>,
                Added<MeshMaterial3d<ShowhomeGroundMaterial>>,
            )>,
        ),
    >,
    tree: (Query<&ChildOf>, Query<(), Or<(With<crate::interact::DoorLeaf>, With<crate::interact::RollupLeaf>)>>),
    assets: (
        ResMut<Assets<Mesh>>,
        Res<Assets<StandardMaterial>>,
        Res<Assets<ShowhomeGroundMaterial>>,
        Option<Res<crate::showhome_kit::NormalStrengthState>>,
        Option<Res<crate::map_materials::ShowhomeMaterials>>,
    ),
) {
    let Some(level) = level else { return };
    let settings = profile(data.as_deref(), Some(&level)).merges().copied();
    if merge.level.as_deref() != Some(level.name.as_str()) {
        merge.level = Some(level.name.clone());
        merge.state = match settings {
            Some(_) => MergeState::Waiting { quiet: 0, since: time.elapsed_secs_f64() },
            None => MergeState::Off,
        };
    }
    let Some(settings) = settings else { return };
    let (mut meshes, standards, grounds, strengths, library) = assets;
    let next = match &mut merge.state {
        MergeState::Off | MergeState::Done(_) => None,
        MergeState::Waiting { quiet, since } => {
            *quiet = if arrivals.is_empty() { *quiet + 1 } else { 0 };
            let timed_out = time.elapsed_secs_f64() - *since >= settings.timeout_s as f64;
            if *quiet < settings.settle_frames && !timed_out {
                return;
            }
            let s = settle(&roots, &members, &meshes, &standards, &grounds, strengths.as_deref());
            if !s.ready() && !timed_out {
                return;
            }
            if !s.ready() {
                warn!(
                    "map_perf: the kit had not settled after {} s ({s:?}); merging what has loaded",
                    settings.timeout_s
                );
            }
            let hedge = library.as_ref().and_then(|l| l.get(vetf_sim::movement::collision::Look::Hedge));
            let (parents, leaves) = &tree;
            let door_leaf = |e: Entity| parents.iter_ancestors(e).any(|a| leaves.contains(a));
            let (groups, mut report) = plan(&members, &meshes, &standards, hedge.as_ref(), &door_leaf, settings.cell_m);
            report.timed_out = !s.ready();
            // The members' meshes, once each, for the task (the kit's are shared by every instance of a prop).
            let mut sources: HashMap<AssetId<Mesh>, Arc<Mesh>> = HashMap::new();
            for g in &groups {
                for (_, id, _) in &g.members {
                    if !sources.contains_key(id)
                        && let Some(mesh) = meshes.get(*id)
                    {
                        sources.insert(*id, Arc::new(mesh.clone()));
                    }
                }
            }
            let inputs: Vec<(Vec3, Vec<(Arc<Mesh>, Affine3A)>)> = groups
                .iter()
                .map(|g| {
                    let list = g.members.iter().filter_map(|(_, id, a)| Some((sources.get(id)?.clone(), *a))).collect();
                    (g.origin, list)
                })
                .collect();
            let task = AsyncComputeTaskPool::get().spawn(async move { build(inputs) });
            info!(
                "map_perf: merging {} kit meshes into {} on {} ({} kept as they are)",
                report.members,
                report.merged,
                level.name,
                report.kept.values().sum::<usize>()
            );
            Some(MergeState::Building(Box::new(Building { groups, task, report })))
        }
        MergeState::Building(building) => {
            let Some(out) = check_ready(&mut building.task) else { return };
            let mut report = std::mem::take(&mut building.report);
            let groups = std::mem::take(&mut building.groups);
            let (mut merged, mut members_merged) = (0, 0);
            for (g, mesh) in groups.into_iter().zip(out) {
                let Some(mesh) = mesh else {
                    *report.kept.entry("merge failed").or_default() += g.members.len();
                    continue;
                };
                // Every member must still be the mesh it was (the level may have gone meanwhile).
                if g.members.iter().any(|(e, id, _)| members.get(*e).map_or(true, |m| m.mesh.0.id() != *id)) {
                    *report.kept.entry("changed while merging").or_default() += g.members.len();
                    continue;
                }
                let n = g.members.len();
                let mut e = commands.spawn((
                    Name::new(format!("Merged kit {:?} {} ({n})", g.part, g.name.as_deref().unwrap_or("-"))),
                    MergedKitMesh,
                    ShowhomeKitMesh(g.part),
                    Mesh3d(meshes.add(mesh)),
                    GltfMeshName(format!("MERGED_{n}")),
                    Transform::from_translation(g.origin),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                match g.material {
                    MergedMaterial::Standard(h) => e.insert(MeshMaterial3d(h)),
                    MergedMaterial::Ground(h) => e.insert((MeshMaterial3d(h), GroundBlendInstalled)),
                };
                if let Some(name) = g.name {
                    e.insert(GltfMaterialName(name));
                }
                if let Some(value) = g.extras {
                    e.insert(GltfMaterialExtras { value });
                }
                if let Some(s) = g.strength {
                    e.insert(ImportedNormalStrength(s));
                }
                if g.no_cast {
                    e.insert(NotShadowCaster);
                }
                if g.no_receive {
                    e.insert(NotShadowReceiver);
                }
                for (member, _, _) in g.members {
                    commands.entity(member).despawn();
                }
                merged += 1;
                members_merged += n;
            }
            report.merged = merged;
            report.members = members_merged;
            info!(
                "map_perf: {} kit meshes merged into {merged} on {}; kept as they are: {:?}; standard materials {} -> {}",
                members_merged, level.name, report.kept, report.materials_before, report.materials_after
            );
            Some(MergeState::Done(report))
        }
    };
    if let Some(next) = next {
        merge.state = next;
    }
}

/// Plan the merge: which kit meshes go into which merged mesh. Equal standard materials become one first. A group
/// of one is left as it is (nothing to gain).
fn plan(
    members: &Query<KitMember>,
    meshes: &Assets<Mesh>,
    standards: &Assets<StandardMaterial>,
    hedge: Option<&Handle<StandardMaterial>>,
    door_leaf: &dyn Fn(Entity) -> bool,
    cell_m: f32,
) -> (Vec<GroupMeta>, MergeReport) {
    let mut report = MergeReport::default();
    let mut eligible = Vec::new();
    for m in members {
        match keep_reason(&m, meshes, standards, hedge, door_leaf) {
            Some(why) => *report.kept.entry(why).or_default() += 1,
            None => eligible.push(m),
        }
    }
    // Equal standard materials: the first of each fingerprint stands for the rest.
    let mut canonical: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>> = HashMap::new();
    let mut by_print: HashMap<String, Handle<StandardMaterial>> = HashMap::new();
    for m in &eligible {
        let Some(h) = m.standard else { continue };
        if canonical.contains_key(&h.0.id()) {
            continue;
        }
        let Some(material) = standards.get(&h.0) else { continue };
        let print = material_fingerprint(
            material,
            m.material_name.map(|n| n.0.as_str()),
            m.extras.map(|e| e.value.as_str()),
            m.strength.map(|s| s.0),
        );
        let same = by_print.entry(print).or_insert_with(|| h.0.clone()).clone();
        canonical.insert(h.0.id(), same);
    }
    report.materials_before = canonical.len();
    report.materials_after = by_print.len();
    let mut groups: HashMap<GroupKey, GroupMeta> = HashMap::new();
    for m in eligible {
        let Some(mesh) = meshes.get(&m.mesh.0) else { continue };
        let Some(layout) = merge::layout(mesh) else { continue };
        let (material, key) = match (m.standard, m.ground) {
            (Some(h), _) => {
                let h = canonical.get(&h.0.id()).cloned().unwrap_or_else(|| h.0.clone());
                (MergedMaterial::Standard(h.clone()), MaterialKey::Standard(h.id()))
            }
            (None, Some(h)) => (MergedMaterial::Ground(h.0.clone()), MaterialKey::Ground(h.0.id())),
            (None, None) => continue,
        };
        let affine = m.transform.affine();
        let centre = m.aabb.map_or(affine.translation.into(), |a| affine.transform_point3a(a.center).into());
        let cell = merge::cell_of(centre, cell_m);
        let key =
            GroupKey { material: key, part: m.part.0, no_cast: m.no_cast, no_receive: m.no_receive, layout, cell };
        groups
            .entry(key)
            .or_insert_with(|| GroupMeta {
                material,
                part: m.part.0,
                no_cast: m.no_cast,
                no_receive: m.no_receive,
                name: m.material_name.map(|n| n.0.clone()),
                extras: m.extras.map(|e| e.value.clone()),
                strength: m.strength.map(|s| s.0),
                origin: merge::cell_centre(cell, cell_m),
                members: Vec::new(),
            })
            .members
            .push((m.entity, m.mesh.0.id(), affine));
    }
    let mut out: Vec<GroupMeta> = Vec::new();
    for g in groups.into_values() {
        if g.members.len() < 2 {
            *report.kept.entry("alone in its cell and material").or_default() += g.members.len();
        } else {
            report.members += g.members.len();
            report.merged += 1;
            out.push(g);
        }
    }
    (out, report)
}

/// Build the merged meshes (on the async pool). A group whose members do not all bake gives `None`.
fn build(inputs: Vec<(Vec3, Vec<(Arc<Mesh>, Affine3A)>)>) -> Vec<Option<Mesh>> {
    inputs
        .into_iter()
        .map(|(origin, list)| {
            let first = list.first()?;
            let mut merged = MergedMesh::new(&first.0, origin)?;
            for (mesh, affine) in &list {
                if !merged.push(mesh, affine) {
                    return None;
                }
            }
            Some(merged.finish())
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------- census

/// What a map spawns, for comparing two entries of one map: drawn mesh entities (not hidden), their triangles and
/// shadow casters, lights, materials, textures, alpha, parallax and foliage.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Census {
    pub entities: usize,
    /// Every entity with a mesh, and those drawn (not hidden).
    pub mesh_entities: usize,
    pub drawn_meshes: usize,
    /// Distinct meshes the drawn entities use.
    pub unique_meshes: usize,
    pub triangles: u64,
    /// Drawn meshes that cast the sun's shadow, and their triangles.
    pub shadow_casters: usize,
    pub shadow_caster_triangles: u64,
    /// Point, spot and directional lights, and those with shadow maps.
    pub lights: usize,
    pub shadow_lights: usize,
    /// Distinct materials the drawn meshes use, by kind (standard, ground, grass, foliage, decal, other).
    pub materials: BTreeMap<&'static str, usize>,
    /// Standard materials in use that equal another in use (every value but the handle).
    pub standard_duplicates: usize,
    /// Distinct images those materials sample, their estimated GPU memory (RGBA8-class texels plus a mip chain,
    /// MiB), and the largest (texels on a side).
    pub textures: usize,
    pub texture_mib: f64,
    pub largest_texture: u32,
    /// Drawn meshes alpha-blended (sorted, drawn back to front) and alpha-masked (discard: no early depth test).
    pub alpha_blend: usize,
    pub alpha_mask: usize,
    /// Drawn meshes with parallax (relief mapping), and their triangles.
    pub parallax_meshes: usize,
    pub parallax_triangles: u64,
    /// Ground blend meshes (their relief follows the preset).
    pub ground_meshes: usize,
    /// Hedge leaf shells (alpha-masked cards), their cards; lawn chunks, the layers a view ray steps through and the
    /// lawn's triangles; tuft meshes and their triangles.
    pub hedge_shells: usize,
    pub hedge_cards: u64,
    pub lawn_chunks: usize,
    pub lawn_layers: u32,
    pub lawn_triangles: u64,
    pub tuft_meshes: usize,
    pub tuft_triangles: u64,
    /// Map decals.
    pub decals: usize,
}

impl Census {
    /// Every count as (name, value), in one order, for tables and comparisons.
    pub fn rows(&self) -> Vec<(String, f64)> {
        let mut rows = vec![
            ("entities".to_string(), self.entities as f64),
            ("mesh entities".into(), self.mesh_entities as f64),
            ("drawn meshes".into(), self.drawn_meshes as f64),
            ("unique meshes".into(), self.unique_meshes as f64),
            ("triangles".into(), self.triangles as f64),
            ("shadow casters".into(), self.shadow_casters as f64),
            ("shadow caster triangles".into(), self.shadow_caster_triangles as f64),
            ("lights".into(), self.lights as f64),
            ("lights with shadow maps".into(), self.shadow_lights as f64),
        ];
        for (k, v) in &self.materials {
            rows.push((format!("{k} materials"), *v as f64));
        }
        rows.extend([
            ("standard materials equal to another".to_string(), self.standard_duplicates as f64),
            ("textures".into(), self.textures as f64),
            ("texture memory (MiB)".into(), self.texture_mib),
            ("largest texture (px)".into(), self.largest_texture as f64),
            ("alpha-blended meshes".into(), self.alpha_blend as f64),
            ("alpha-masked meshes".into(), self.alpha_mask as f64),
            ("parallax meshes".into(), self.parallax_meshes as f64),
            ("parallax triangles".into(), self.parallax_triangles as f64),
            ("ground blend meshes".into(), self.ground_meshes as f64),
            ("hedge shells".into(), self.hedge_shells as f64),
            ("hedge cards".into(), self.hedge_cards as f64),
            ("lawn chunks".into(), self.lawn_chunks as f64),
            ("lawn layers".into(), self.lawn_layers as f64),
            ("lawn triangles".into(), self.lawn_triangles as f64),
            ("tuft meshes".into(), self.tuft_meshes as f64),
            ("tuft triangles".into(), self.tuft_triangles as f64),
            ("decals".into(), self.decals as f64),
        ]);
        rows
    }
}

/// The census (and the merge's report, on a map that merges) as a JSON object, for the perf probe's line
/// (`perf_probe.rs`, `VETF_PERF=1`).
pub fn census_json(world: &mut World) -> String {
    let rows: Vec<String> = census(world)
        .rows()
        .into_iter()
        .map(|(k, v)| if v.fract() == 0.0 { format!("\"{k}\":{v:.0}") } else { format!("\"{k}\":{v:.1}") })
        .collect();
    let merge = world.get_resource::<KitMerge>().and_then(|m| m.report()).map_or_else(String::new, |r| {
        format!(
            ",\"merge\":{{\"members\":{},\"merged\":{},\"kept\":{},\"materials\":[{},{}],\"timed_out\":{}}}",
            r.members,
            r.merged,
            r.kept.values().sum::<usize>(),
            r.materials_before,
            r.materials_after,
            r.timed_out
        )
    });
    format!("{{{}{merge}}}", rows.join(","))
}

fn mesh_triangles(meshes: &Assets<Mesh>, mesh: &Mesh3d) -> u64 {
    meshes
        .get(&mesh.0)
        .and_then(|m| match m.try_indices_option().ok()? {
            Some(i) => Some(i.len() as u64 / 3),
            None => Some(m.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?.len() as u64 / 3),
        })
        .unwrap_or(0)
}

/// Estimated GPU memory of an image (MiB): its texels at its format's size, with a mip chain (4/3).
fn image_mib(image: &Image) -> f64 {
    let d = &image.texture_descriptor;
    let texel = d.format.block_copy_size(None).unwrap_or(4) as f64;
    let texels = d.size.width as f64 * d.size.height as f64 * d.size.depth_or_array_layers as f64;
    texels * texel * 4.0 / 3.0 / (1024.0 * 1024.0)
}

/// Count what the world spawns now ([`Census`]).
pub fn census(world: &mut World) -> Census {
    let mut c = Census { entities: world.entities().count_spawned() as usize, ..default() };
    let mut q = world.query::<(
        &Mesh3d,
        Option<&InheritedVisibility>,
        Option<&Visibility>,
        Has<NotShadowCaster>,
        (
            Option<&MeshMaterial3d<StandardMaterial>>,
            Option<&MeshMaterial3d<ShowhomeGroundMaterial>>,
            Option<&MeshMaterial3d<GrassMaterial>>,
            Option<&MeshMaterial3d<FoliageMaterial>>,
            Option<&MeshMaterial3d<crate::build_decals::MapDecalMaterial>>,
        ),
    )>();
    let meshes = world.resource::<Assets<Mesh>>();
    let standards = world.resource::<Assets<StandardMaterial>>();
    let grounds = world.resource::<Assets<ShowhomeGroundMaterial>>();
    let grasses = world.resource::<Assets<GrassMaterial>>();
    let foliages = world.resource::<Assets<FoliageMaterial>>();
    let images = world.resource::<Assets<Image>>();
    let mut unique = HashSet::new();
    let mut used_standard = HashSet::new();
    let (mut used_ground, mut used_grass, mut used_foliage, mut used_decal) =
        (HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new());
    let mut other = 0;
    let mut textures: HashSet<AssetId<Image>> = HashSet::new();
    for (mesh, inherited, visibility, no_cast, (standard, ground, grass, foliage, decal)) in q.iter(world) {
        c.mesh_entities += 1;
        let hidden = visibility == Some(&Visibility::Hidden) || inherited.is_some_and(|v| !v.get());
        if hidden {
            continue;
        }
        c.drawn_meshes += 1;
        unique.insert(mesh.0.id());
        let tris = mesh_triangles(meshes, mesh);
        c.triangles += tris;
        // Grass never casts (its material opts out of shadows); everything else unless told not to.
        if !no_cast && grass.is_none() {
            c.shadow_casters += 1;
            c.shadow_caster_triangles += tris;
        }
        let base = if let Some(h) = standard {
            used_standard.insert(h.0.id());
            standards.get(&h.0)
        } else if let Some(h) = ground {
            used_ground.insert(h.0.id());
            c.ground_meshes += 1;
            if let Some(g) = grounds.get(&h.0) {
                textures.extend([g.extension.albedo.id(), g.extension.normal.id(), g.extension.orm.id()]);
                textures.insert(g.extension.height.id());
            }
            grounds.get(&h.0).map(|g| &g.base)
        } else if let Some(h) = grass {
            used_grass.insert(h.0.id());
            if let Some(g) = grasses.get(&h.0) {
                if matches!(g.base.alpha_mode, AlphaMode::Mask(_)) {
                    c.lawn_chunks += 1;
                    c.lawn_layers = c.lawn_layers.max(g.extension.params.march.x as u32);
                    c.lawn_triangles += tris;
                } else {
                    c.tuft_meshes += 1;
                    c.tuft_triangles += tris;
                }
                textures.extend([g.extension.albedo.id(), g.extension.normal.id(), g.extension.orm.id()]);
            }
            grasses.get(&h.0).map(|g| &g.base)
        } else if let Some(h) = foliage {
            used_foliage.insert(h.0.id());
            c.hedge_shells += 1;
            c.hedge_cards += tris / 2;
            foliages.get(&h.0).map(|f| &f.base)
        } else if let Some(h) = decal {
            used_decal.insert(h.0.id());
            None
        } else {
            other += 1;
            None
        };
        let Some(m) = base else { continue };
        match m.alpha_mode {
            AlphaMode::Opaque => {}
            AlphaMode::Mask(_) => c.alpha_mask += 1,
            _ => c.alpha_blend += 1,
        }
        if m.depth_map.is_some() && m.parallax_depth_scale > 0.0 && m.max_parallax_layer_count >= 1.0 {
            c.parallax_meshes += 1;
            c.parallax_triangles += tris;
        }
        for t in [
            &m.base_color_texture,
            &m.normal_map_texture,
            &m.metallic_roughness_texture,
            &m.occlusion_texture,
            &m.emissive_texture,
            &m.depth_map,
        ]
        .into_iter()
        .flatten()
        {
            textures.insert(t.id());
        }
    }
    c.unique_meshes = unique.len();
    c.materials = BTreeMap::from([
        ("standard", used_standard.len()),
        ("ground", used_ground.len()),
        ("grass", used_grass.len()),
        ("foliage", used_foliage.len()),
        ("decal", used_decal.len()),
    ]);
    let mut prints = HashSet::new();
    for id in &used_standard {
        if let Some(m) = standards.get(*id) {
            prints.insert(format!("{m:?}"));
        }
    }
    c.standard_duplicates = used_standard.len() - prints.len();
    for id in &textures {
        if let Some(image) = images.get(*id) {
            c.textures += 1;
            c.texture_mib += image_mib(image);
            c.largest_texture = c.largest_texture.max(image.width().max(image.height()));
        }
    }
    *c.materials.entry("other").or_default() += other;
    let mut decals = world.query_filtered::<(), With<crate::build_decals::DecalId>>();
    c.decals = decals.iter(world).count();
    let mut points = world.query::<&PointLight>();
    let mut spots = world.query::<&SpotLight>();
    let mut suns = world.query::<&DirectionalLight>();
    for l in points.iter(world) {
        c.lights += 1;
        c.shadow_lights += l.shadow_maps_enabled as usize;
    }
    for l in spots.iter(world) {
        c.lights += 1;
        c.shadow_lights += l.shadow_maps_enabled as usize;
    }
    for l in suns.iter(world) {
        c.lights += 1;
        c.shadow_lights += l.shadow_maps_enabled as usize;
    }
    c
}

/// The kit as drawn, by (part, shadow, material name, material values): triangles, their area and the sum of
/// their centres (world space). Two entries of one map draw the same kit when these agree, however the meshes are
/// split. Material values are compared by what they show (colours, factors, image paths), not by handle.
#[cfg(test)]
pub fn kit_checksum(world: &mut World) -> BTreeMap<String, (u64, f64, [f64; 3])> {
    let mut q = world.query_filtered::<(
        &Mesh3d,
        &GlobalTransform,
        &ShowhomeKitMesh,
        Has<NotShadowCaster>,
        Option<&GltfMaterialName>,
        Option<&MeshMaterial3d<StandardMaterial>>,
        Option<&MeshMaterial3d<ShowhomeGroundMaterial>>,
        &InheritedVisibility,
        &Visibility,
    ), ()>();
    let meshes = world.resource::<Assets<Mesh>>();
    let standards = world.resource::<Assets<StandardMaterial>>();
    let grounds = world.resource::<Assets<ShowhomeGroundMaterial>>();
    let path = |h: &Option<Handle<Image>>| match h {
        None => "-".to_string(),
        Some(h) => h.path().map_or_else(|| "private".into(), |p| p.to_string()),
    };
    let look = |m: &StandardMaterial| {
        format!(
            "{:?} {:?} {} {} {} {:?} {} {:?} {:?} {} {} {} {} {} {} {} {}",
            m.base_color,
            m.emissive,
            m.perceptual_roughness,
            m.metallic,
            m.reflectance,
            m.alpha_mode,
            m.unlit,
            m.cull_mode,
            m.uv_transform,
            m.double_sided,
            path(&m.base_color_texture),
            path(&m.normal_map_texture),
            path(&m.metallic_roughness_texture),
            path(&m.occlusion_texture),
            path(&m.emissive_texture),
            m.depth_map.is_some(),
            m.parallax_depth_scale,
        )
    };
    let mut out: BTreeMap<String, (u64, f64, [f64; 3])> = BTreeMap::new();
    for (mesh, transform, part, no_cast, name, standard, ground, inherited, visibility) in q.iter(world) {
        if *visibility == Visibility::Hidden || !inherited.get() {
            continue;
        }
        let values = match (standard, ground) {
            (Some(h), _) => standards.get(&h.0).map_or("?".into(), look),
            (_, Some(h)) => {
                grounds.get(&h.0).map_or("?".into(), |g| format!("{} {:?}", look(&g.base), g.extension.params))
            }
            _ => "none".into(),
        };
        let key = format!("{:?} cast={} {} | {values}", part.0, !no_cast, name.map_or("", |n| n.0.as_str()));
        let Some(m) = meshes.get(&mesh.0) else { continue };
        let Ok(p) = m.try_attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
        let Some(p) = p.as_float3() else { continue };
        let affine = transform.affine();
        let world_p: Vec<bevy::math::DVec3> =
            p.iter().map(|v| affine.transform_point3(Vec3::from_array(*v)).as_dvec3()).collect();
        let idx: Vec<usize> = match m.try_indices_option() {
            Ok(Some(i)) => i.iter().collect(),
            _ => (0..world_p.len()).collect(),
        };
        let e = out.entry(key).or_insert((0, 0.0, [0.0; 3]));
        for t in idx.as_chunks::<3>().0 {
            let (a, b, c) = (world_p[t[0]], world_p[t[1]], world_p[t[2]]);
            e.0 += 1;
            e.1 += 0.5 * (b - a).cross(c - a).length();
            let centre = (a + b + c) / 3.0;
            e.2[0] += centre.x;
            e.2[1] += centre.y;
            e.2[2] += centre.z;
        }
    }
    out
}
