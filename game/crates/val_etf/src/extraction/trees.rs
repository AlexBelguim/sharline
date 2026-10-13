//! The extraction map's trees and shrubs, from the reusable tree kit (`trees/tree_kit.glb`, built by
//! `assets/maps/extraction/src/build_tree_kit.py`).
//!
//! Every variant has up to five meshes: LOD0 bark (trunk and limbs), LOD0 leaves (leaf cards built the way the
//! foliage system builds a hedge's shell), LOD1 bark (fewer limbs), LOD1 leaves (fewer, bigger cards on the same
//! crown, their colours, normals and sway baked from the LOD0 cards around them) and IMP (three crossed impostor
//! quads showing LOD0's albedo and bent normals). All the leaves and the impostors are drawn with one foliage material
//! (the hedge material's light wrap, translucency and wind on the trees' own per-species leaf sheet,
//! `tree_leaves.png`; the impostors with their captures and back faces culled), so the three LODs of a tree match
//! in silhouette, colour, value and light and a switch reads as a change of detail, not of tree. Each plant spawns
//! one entity per mesh it can ever show, all sharing the kit's meshes and materials, so Bevy draws each (mesh,
//! material) pair as one instanced batch; `VisibilityRange` switches between them by distance with a short dithered
//! crossfade. Plants in the backdrop past the map's bounds skip the LODs no player can get near enough to see.

use super::{CurrentExtraction, MipJobs};
use crate::AppState;
use crate::foliage::FoliageMaterial;
use crate::settings::{Settings, TextureStyle};
use crate::texture_style::{LookData, player_style};
use crate::view_distance::{Fade, ViewDistanceData};
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use vetf_sim::maps::extraction::ExtractionMap;

/// The trees' leaf sheet (its vibrant copy is what TEXTURE STYLE shows under VIBRANT).
const LEAVES: &str = "maps/extraction/textures/tree_leaves.png";

#[derive(Resource, Default)]
pub(crate) struct TreeKit {
    gltf: Option<Handle<Gltf>>,
    /// The loaded kit is the vibrant one (`tree_kit_vibrant.glb`): rounder clumped crowns on the same trees.
    vibrant: bool,
    /// The player's style the kit was last chosen for.
    style: Option<TextureStyle>,
    /// The other kit, loading after a style change (the trees on show stay until it is in).
    next: Option<(bool, Handle<Gltf>)>,
    atlas: Option<Handle<Image>>,
    impostors: Option<Handle<Image>>,
    /// The impostors' captured normals (tangent space of each quad).
    impostor_normals: Option<Handle<Image>>,
    /// The trees' own leaf cards (one set per species; the hedge sheet stays for hedges) and their normals.
    leaves: Option<Handle<Image>>,
    leaves_normal: Option<Handle<Image>>,
    map: Option<Arc<ExtractionMap>>,
    spawned: bool,
    /// The spawned trees' materials (dropped from the mip jobs when the kit is swapped).
    bark: Option<Handle<StandardMaterial>>,
    leaf_materials: Vec<Handle<FoliageMaterial>>,
}

/// Every entity of a spawned plant (so a style change can swap the kit).
#[derive(Component, Clone, Copy)]
pub(crate) struct TreePart;

/// The vibrant kit next to the original: `trees/tree_kit.glb` -> `trees/tree_kit_vibrant.glb`.
pub(crate) fn vibrant_kit(kit: &str) -> String {
    match kit.strip_suffix(".glb") {
        Some(stem) => format!("{stem}_vibrant.glb"),
        None => format!("{kit}_vibrant"),
    }
}

/// Whether the trees are the vibrant kit: exactly when the player's TEXTURE STYLE shows the vibrant leaf sheet
/// (VIBRANT, the extraction family Vibrant in look.ron, the copy deployed) and the vibrant kit is deployed, so the
/// crowns always match the sheet and impostors they are drawn with. ORIGINAL shows the original trees.
pub(crate) fn wants_vibrant(
    look: &LookData,
    style: TextureStyle,
    exists: &mut impl FnMut(&str) -> bool,
    tree_kit: &str,
) -> bool {
    look.styled(LEAVES, style, &mut *exists).is_some_and(|p| p != LEAVES)
        && exists(&format!("maps/extraction/{}", vibrant_kit(tree_kit)))
}

impl TreeKit {
    /// Starts a match on `map`: [`restyle_trees`] loads the kit the player's style wants, [`spawn_trees`] spawns
    /// the plants once it is in.
    pub(crate) fn request(&mut self, server: &AssetServer, mips: &mut MipJobs, map: Arc<ExtractionMap>) {
        self.gltf = None;
        self.next = None;
        self.style = None;
        self.bark = None;
        self.leaf_materials.clear();
        let atlas = super::load_image(server, "maps/extraction/textures/tree_atlas.png", true);
        let impostors = super::load_image(server, "maps/extraction/textures/tree_impostors.png", true);
        let impostor_normals = super::load_image(server, "maps/extraction/textures/tree_impostors_normal.png", false);
        let leaves = super::load_image(server, LEAVES, true);
        let leaves_normal = super::load_image(server, "maps/extraction/textures/tree_leaves_normal.png", false);
        mips.want(&atlas, Some(0.5));
        mips.want(&impostors, Some(0.5));
        mips.want(&impostor_normals, None);
        mips.want(&leaves, Some(0.5));
        mips.want(&leaves_normal, None);
        self.atlas = Some(atlas);
        self.impostors = Some(impostors);
        self.impostor_normals = Some(impostor_normals);
        self.leaves = Some(leaves);
        self.leaves_normal = Some(leaves_normal);
        self.map = Some(map);
        self.spawned = false;
    }
}

/// The kit the player's style wants: loaded on entering the map, and again when TEXTURE STYLE changes (the trees on
/// show stay until the other kit is in, then every plant is respawned from it in one frame).
#[allow(clippy::too_many_arguments)]
pub(crate) fn restyle_trees(
    mut commands: Commands,
    mut kit: ResMut<TreeKit>,
    look: Option<Res<LookData>>,
    settings: Option<Res<Settings>>,
    server: Res<AssetServer>,
    parts: Query<Entity, With<TreePart>>,
    mut mips: ResMut<MipJobs>,
    mut exists: Local<HashMap<String, bool>>,
) {
    let Some(map) = kit.map.clone() else { return };
    let style = player_style(settings.as_deref());
    if kit.style != Some(style) {
        kit.style = Some(style);
        let mut file =
            |p: &str| *exists.entry(p.to_owned()).or_insert_with(|| crate::config::assets_root().join(p).is_file());
        let want = look.as_deref().is_some_and(|look| wants_vibrant(look, style, &mut file, &map.manifest.tree_kit));
        let path = |vibrant: bool| {
            let kit = &map.manifest.tree_kit;
            format!("maps/extraction/{}", if vibrant { vibrant_kit(kit) } else { kit.clone() })
        };
        if kit.gltf.is_none() {
            kit.gltf = Some(server.load(path(want)));
            kit.vibrant = want;
        } else if want == kit.vibrant {
            kit.next = None; // switched back before the other kit came in
        } else if kit.next.as_ref().is_none_or(|n| n.0 != want) {
            kit.next = Some((want, server.load(path(want))));
        }
    }
    let Some((want, handle)) = kit.next.clone() else { return };
    if server.load_state(&handle).is_failed() {
        warn!("the {} tree kit could not load; keeping the trees on show", if want { "vibrant" } else { "original" });
        kit.next = None;
        return;
    }
    if !server.is_loaded_with_dependencies(&handle) {
        return;
    }
    for e in &parts {
        commands.entity(e).despawn();
    }
    if let Some(bark) = kit.bark.take() {
        mips.materials.retain(|m| m.id() != bark.id());
    }
    let old = std::mem::take(&mut kit.leaf_materials);
    mips.foliage.retain(|m| !old.iter().any(|o| o.id() == m.id()));
    kit.gltf = Some(handle);
    kit.vibrant = want;
    kit.next = None;
    kit.spawned = false;
    info!(
        "Extraction trees: TEXTURE STYLE {style:?}, swapping to the {} kit",
        if want { "vibrant" } else { "original" }
    );
}

/// The distance from a design point to the playable rect (0 inside).
fn outside(rect: [f32; 4], x: f32, y: f32) -> f32 {
    let dx = (rect[0] - x).max(x - rect[2]).max(0.0);
    let dy = (rect[1] - y).max(y - rect[3]).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// The visibility ranges of a plant's LOD0, LOD1 and impostor: LOD switches at `e0` and `e1` metres, each a
/// dithered crossfade (the foliage material's leaves dither too). `first` is the first LOD the plant has (a plant in
/// the backdrop skips the near ones): it starts at 0, so through a scope (which scales every range) the plant is
/// never missing.
pub(crate) fn ranges(e0: f32, e1: f32, fade: &Fade, first: usize) -> [VisibilityRange; 3] {
    let start = |lod: usize, d: f32| if lod <= first { 0.0 } else { d };
    [fade.range(0.0, e0), fade.range(start(1, e0), e1), fade.range(start(2, e1), f32::INFINITY)]
}

/// One of the meshes a plant spawns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Bark0,
    Leaves0,
    Bark1,
    Leaves1,
    Impostor,
}

/// The meshes a plant spawns, by the first LOD it has (`first`: 0 in and near the play area, 1 or 2 in the backdrop,
/// see [`ranges`]) and whether its variant has leaves: every LOD from `first` on, LOD1 always with its own leaves
/// (the kit split them off LOD1's bark into `<id>_LOD1_LEAVES`), and the impostor.
fn plant_parts(first: usize, leafy: bool) -> impl Iterator<Item = Part> {
    [
        (first == 0, Part::Bark0),
        (first == 0 && leafy, Part::Leaves0),
        (first <= 1, Part::Bark1),
        (first <= 1 && leafy, Part::Leaves1),
        (true, Part::Impostor),
    ]
    .into_iter()
    .filter_map(|(on, part)| on.then_some(part))
}

type PlantBundle =
    (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform, VisibilityRange, (DespawnOnExit<AppState>, TreePart));
type LeafBundle =
    (Mesh3d, MeshMaterial3d<FoliageMaterial>, Transform, VisibilityRange, (DespawnOnExit<AppState>, TreePart));

/// One variant's meshes: LOD0 bark and leaves, LOD1 bark and leaves (no leaves on a bare snag), impostor.
struct VariantMeshes {
    bark: Handle<Mesh>,
    leaves: Option<Handle<Mesh>>,
    lod1: Handle<Mesh>,
    lod1_leaves: Option<Handle<Mesh>>,
    imp: Handle<Mesh>,
}

/// The impostors' material: the leaves' own foliage material (so a far tree takes the light, wrap, translucency and
/// sheen the near one does) on the impostor atlas and its captured normals (LOD0's bent normals: the old impostors'
/// flat, mostly-up normals lit every far crown alike and caught the sky at grazing angles), back faces culled (each
/// quad is double-faced: its back face shows the capture mirrored).
fn impostor_material(
    leaves: &FoliageMaterial,
    albedo: Option<Handle<Image>>,
    normals: Option<Handle<Image>>,
) -> FoliageMaterial {
    let mut m = leaves.clone();
    m.base.base_color = Color::WHITE;
    m.base.base_color_texture = albedo;
    m.base.normal_map_texture = normals;
    m.base.cull_mode = Some(bevy::render::render_resource::Face::Back);
    m.base.double_sided = false;
    m
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_trees(
    mut commands: Commands,
    mut kit: ResMut<TreeKit>,
    current: Res<CurrentExtraction>,
    gltfs: Res<Assets<Gltf>>,
    gltf_meshes: Res<Assets<GltfMesh>>,
    foliage: Option<Res<crate::foliage::FoliageAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut foliage_materials: ResMut<Assets<FoliageMaterial>>,
    mut mips: ResMut<MipJobs>,
    view: Res<ViewDistanceData>,
) {
    if kit.spawned {
        return;
    }
    let (Some(handle), Some(map), Some(foliage)) = (&kit.gltf, &kit.map, foliage) else { return };
    if !Arc::ptr_eq(map, &current.0) {
        return;
    }
    let Some(gltf) = gltfs.get(handle) else { return };
    let mesh = |name: String| -> Option<Handle<Mesh>> {
        let m = gltf.named_meshes.get(name.as_str())?;
        gltf_meshes.get(m)?.primitives.first().map(|p| p.mesh.clone())
    };
    let mut kits: Vec<VariantMeshes> = Vec::with_capacity(map.species.variants.len());
    for v in &map.species.variants {
        let leafy = v.leaves_tris > 0;
        let leaves = if leafy { mesh(format!("{}_LEAVES", v.id)) } else { None };
        let lod1_leaves = if leafy { mesh(format!("{}_LOD1_LEAVES", v.id)) } else { None };
        match (mesh(format!("{}_LOD0", v.id)), mesh(format!("{}_LOD1", v.id)), mesh(format!("{}_IMP", v.id))) {
            (Some(bark), Some(lod1), Some(imp)) if !leafy || (leaves.is_some() && lod1_leaves.is_some()) => {
                kits.push(VariantMeshes { bark, leaves, lod1, lod1_leaves, imp })
            }
            _ => {
                if gltf.named_meshes.contains_key(format!("{}_LOD0", v.id).as_str()) {
                    return; // still loading
                }
                warn!("Tree kit has no meshes for {}; the extraction map's trees are skipped", v.id);
                kit.spawned = true;
                return;
            }
        }
    }
    let bark = materials.add(StandardMaterial {
        base_color_texture: kit.atlas.clone(),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        ..default()
    });
    mips.materials.push(bark.clone());
    // The leaves of LOD0 and LOD1: the foliage system's hedge material (light wrap, translucency, wind) on the
    // trees' own per-species leaf sheet, painted in final colours. (LOD1 once had its own plain material on a copy
    // of the sheet, no wind and dark cores: the switch showed as another tree.)
    let Some(mut leaf_material) = foliage_materials.get(&foliage.hedge).cloned() else { return };
    leaf_material.base.base_color = Color::WHITE;
    leaf_material.base.base_color_texture = kit.leaves.clone();
    leaf_material.base.normal_map_texture = kit.leaves_normal.clone();
    let impostor =
        foliage_materials.add(impostor_material(&leaf_material, kit.impostors.clone(), kit.impostor_normals.clone()));
    let leaves = foliage_materials.add(leaf_material);
    mips.foliage.extend([leaves.clone(), impostor.clone()]);
    let lod = &map.species.lod;
    let bounds = map.manifest.play_bounds_design;
    let mut near: Vec<PlantBundle> = Vec::with_capacity(map.plants.len() * 2);
    let mut leaf: Vec<LeafBundle> = Vec::with_capacity(map.plants.len() * 2);
    let mut far: Vec<(LeafBundle, NotShadowCaster)> = Vec::with_capacity(map.plants.len());
    let mut tris = [0u64; 3];
    for p in &map.plants {
        let v = &map.species.variants[p.variant as usize];
        // big trees switch a little later, small ones earlier
        let k = p.scale.clamp(0.7, 1.4);
        let (e0, e1) =
            if v.shrub { (lod.shrub_lod0_end_m, lod.shrub_lod1_end_m) } else { (lod.lod0_end_m, lod.lod1_end_m) };
        let (e0, e1) = (e0 * k, e1 * k);
        let away = outside(bounds, p.pos[0], p.pos[1]);
        let first = if away < e0 {
            0
        } else if away < e1 + view.fade.at(e1) {
            1
        } else {
            2
        };
        let [r0, r1, r2] = ranges(e0, e1, &view.fade, first);
        let at = Transform::from_xyz(p.pos[0], p.pos[2], -p.pos[1])
            .with_rotation(Quat::from_rotation_y(p.yaw_deg.to_radians()))
            .with_scale(Vec3::splat(p.scale));
        let m = &kits[p.variant as usize];
        let leafy = m.leaves.is_some() && m.lod1_leaves.is_some();
        let gone = || (DespawnOnExit(AppState::InGame), TreePart);
        for part in plant_parts(first, leafy) {
            match (part, &m.leaves, &m.lod1_leaves) {
                (Part::Bark0, ..) => {
                    near.push((Mesh3d(m.bark.clone()), MeshMaterial3d(bark.clone()), at, r0.clone(), gone()))
                }
                (Part::Leaves0, Some(l), _) => {
                    leaf.push((Mesh3d(l.clone()), MeshMaterial3d(leaves.clone()), at, r0.clone(), gone()))
                }
                (Part::Bark1, ..) => {
                    near.push((Mesh3d(m.lod1.clone()), MeshMaterial3d(bark.clone()), at, r1.clone(), gone()))
                }
                (Part::Leaves1, _, Some(l)) => {
                    leaf.push((Mesh3d(l.clone()), MeshMaterial3d(leaves.clone()), at, r1.clone(), gone()))
                }
                (Part::Impostor, ..) => far.push((
                    (Mesh3d(m.imp.clone()), MeshMaterial3d(impostor.clone()), at, r2.clone(), gone()),
                    NotShadowCaster,
                )),
                _ => {}
            }
        }
        tris[0] += if first == 0 { v.lod0_tris as u64 } else { 0 };
        tris[1] += if first <= 1 { v.lod1_tris as u64 } else { 0 };
        tris[2] += v.imp_tris as u64;
    }
    info!(
        "Extraction trees: {} plants as {} bark + {} leaf + {} impostor entities (triangles if every LOD were \
         shown: {:?})",
        map.plants.len(),
        near.len(),
        leaf.len(),
        far.len(),
        tris
    );
    commands.spawn_batch(near);
    commands.spawn_batch(leaf);
    commands.spawn_batch(far);
    kit.bark = Some(bark);
    kit.leaf_materials = vec![leaves, impostor];
    kit.spawned = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three ranges hand over at the same distances, so a plant is never missing or doubled outside a fade.
    #[test]
    fn lod_ranges_hand_over() {
        let fade = Fade { min_m: 4.0, share: 0.07 };
        let [a, b, c] = ranges(40.0, 140.0, &fade, 0);
        assert_eq!(a.end_margin, b.start_margin);
        assert_eq!(a.end_margin, 36.0..44.0, "a dithered crossfade");
        assert_eq!(b.end_margin, c.start_margin);
        assert_eq!(a.start_margin, 0.0..0.0);
        assert!(c.end_margin.start > 10_000.0);
        // a backdrop plant without LOD0 shows its LOD1 from 0 m, one without LOD1 its impostor
        assert_eq!(ranges(40.0, 140.0, &fade, 1)[1].start_margin, 0.0..0.0);
        assert_eq!(ranges(40.0, 140.0, &fade, 2)[2].start_margin, 0.0..0.0);
        assert_eq!(outside([0.0, 0.0, 1300.0, 1100.0], 650.0, 500.0), 0.0);
        assert!((outside([0.0, 0.0, 1300.0, 1100.0], -30.0, 1140.0) - 50.0).abs() < 1e-4);
    }

    /// Every plant draws its LOD1 with its leaves and ends in the impostor, backdrop plants included (renders of the
    /// split kit showed bare LOD1 trees: the game must never).
    #[test]
    fn every_plant_draws_lod1_with_its_leaves_and_the_impostor() {
        use Part::*;
        let parts = |first, leafy| plant_parts(first, leafy).collect::<Vec<_>>();
        assert_eq!(parts(0, true), [Bark0, Leaves0, Bark1, Leaves1, Impostor], "in the play area");
        assert_eq!(parts(1, true), [Bark1, Leaves1, Impostor], "a backdrop plant past the bounds");
        assert_eq!(parts(2, true), [Impostor], "far out in the backdrop");
        assert_eq!(parts(0, false), [Bark0, Bark1, Impostor], "a bare snag");
    }

    /// A kit GLB's JSON chunk, `None` when the file is a Git LFS pointer (not fetched).
    fn kit_json(file: &str) -> Option<serde_json::Value> {
        use std::io::Read;
        let mut f = std::fs::File::open(crate::config::assets_root().join("maps/extraction/trees").join(file)).unwrap();
        let mut head = [0u8; 20];
        f.read_exact(&mut head).unwrap();
        if &head[..4] != b"glTF" {
            eprintln!("{file} is not fetched (a Git LFS pointer): skipped");
            return None;
        }
        let len = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        let mut json = vec![0u8; len];
        f.read_exact(&mut json).unwrap();
        Some(serde_json::from_slice(&json).unwrap())
    }

    /// Both exported kits (the original and the TEXTURE STYLE's vibrant one) have every mesh the spawner asks for:
    /// per variant `_LOD0`, `_LOD1` and `_IMP`, and `_LEAVES` and `_LOD1_LEAVES` when it has leaves (else the
    /// spawner waits for them forever).
    #[test]
    fn the_tree_kit_has_every_mesh_the_spawner_asks_for() {
        let dir = crate::config::assets_root().join("maps/extraction/trees");
        let species: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("species.json")).unwrap()).unwrap();
        for file in ["tree_kit.glb", "tree_kit_vibrant.glb"] {
            let Some(gltf) = kit_json(file) else { continue };
            let meshes: Vec<&str> =
                gltf["meshes"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
            for v in species["variants"].as_array().unwrap() {
                let id = v["id"].as_str().unwrap();
                let leafy = v["leaves_tris"].as_u64().unwrap() > 0;
                assert_eq!(v["lod1_leaves_tris"].as_u64().unwrap() > 0, leafy, "{id}: LOD1 has leaves iff LOD0 has");
                let leaves: &[&str] = if leafy { &["_LEAVES", "_LOD1_LEAVES"] } else { &[] };
                for suffix in ["_LOD0", "_LOD1", "_IMP"].iter().chain(leaves) {
                    assert!(meshes.contains(&format!("{id}{suffix}").as_str()), "{id}{suffix} is missing from {file}");
                }
            }
        }
    }

    /// The vibrant kit grows the same trees: every variant's bark (LOD0 and LOD1) has the original's vertices and
    /// bounds, so the collision the game builds from species.json (the original kit's) fits both looks. Only the
    /// leaves and impostors differ.
    #[test]
    fn the_vibrant_kit_keeps_the_original_bark() {
        let (Some(a), Some(b)) = (kit_json("tree_kit.glb"), kit_json("tree_kit_vibrant.glb")) else { return };
        let position = |g: &serde_json::Value, name: &str| -> Option<serde_json::Value> {
            let mesh = g["meshes"].as_array()?.iter().find(|m| m["name"] == name)?;
            let acc = mesh["primitives"][0]["attributes"]["POSITION"].as_u64()? as usize;
            let a = &g["accessors"][acc];
            Some(serde_json::json!([a["count"], a["min"], a["max"]]))
        };
        let mut checked = 0;
        for m in a["meshes"].as_array().unwrap() {
            let name = m["name"].as_str().unwrap();
            if name.ends_with("_LOD0") || (name.ends_with("_LOD1") && !name.ends_with("_LOD1_LEAVES")) {
                assert_eq!(position(&a, name), position(&b, name), "{name}: the same bark in both kits");
                checked += 1;
            }
        }
        assert!(checked >= 28, "every variant's bark compared ({checked})");
    }

    /// A kit's mesh `name` (first primitive): its positions (glTF axes, the kit's nodes sit at the origin).
    fn kit_positions(file: &str, name: &str) -> Option<Vec<[f32; 3]>> {
        let bytes = std::fs::read(crate::config::assets_root().join("maps/extraction/trees").join(file)).ok()?;
        if &bytes[..4] != b"glTF" {
            return None;
        }
        let u32_at = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as usize;
        let json_len = u32_at(12);
        let g: serde_json::Value = serde_json::from_slice(&bytes[20..20 + json_len]).ok()?;
        let bin = &bytes[20 + json_len + 8..];
        let mesh = g["meshes"].as_array()?.iter().find(|m| m["name"] == name)?;
        let acc = &g["accessors"][mesh["primitives"][0]["attributes"]["POSITION"].as_u64()? as usize];
        let view = &g["bufferViews"][acc["bufferView"].as_u64()? as usize];
        let start =
            view["byteOffset"].as_u64().unwrap_or(0) as usize + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
        let stride = view["byteStride"].as_u64().unwrap_or(12) as usize;
        let f = |o: usize| f32::from_le_bytes(bin[o..o + 4].try_into().unwrap());
        Some(
            (0..acc["count"].as_u64()? as usize)
                .map(|i| [f(start + i * stride), f(start + i * stride + 4), f(start + i * stride + 8)])
                .collect(),
        )
    }

    /// The trunk collision the game builds (species.json `collision.trunk`: [z0, z1, r, x, y] pieces in the design
    /// frame, Z up) fits the bark both kits draw: at chest height (1.3 m) the bark's ring is no wider than the
    /// piece's radius and at least 70 % of it (the piece takes the widest bark along it). So a shot or a step
    /// stops at the bark the player sees, with the stocky trunks too.
    #[test]
    fn the_trunk_collision_fits_the_bark_at_chest_height() {
        let dir = crate::config::assets_root().join("maps/extraction/trees");
        let species: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("species.json")).unwrap()).unwrap();
        for file in ["tree_kit.glb", "tree_kit_vibrant.glb"] {
            let mut checked = 0;
            for v in species["variants"].as_array().unwrap() {
                let id = v["id"].as_str().unwrap();
                let pieces = v["collision"]["trunk"].as_array().unwrap();
                let Some(p) = pieces.iter().find(|p| p[0].as_f64().unwrap() <= 1.3 && 1.3 < p[1].as_f64().unwrap())
                else {
                    continue; // a shrub: no trunk piece
                };
                let [r, cx, cy] = [2, 3, 4].map(|k| p[k].as_f64().unwrap() as f32);
                let Some(bark) = kit_positions(file, &format!("{id}_LOD0")) else {
                    eprintln!("{file} is not fetched (a Git LFS pointer): skipped");
                    return;
                };
                // glTF (x, y up, z) is design (x, z, -y)
                let mut ring: Vec<f32> = bark
                    .iter()
                    .filter(|q| (1.2..1.4).contains(&q[1]))
                    .map(|q| (q[0] - cx).hypot(-q[2] - cy))
                    .filter(|d| *d < r * 1.6)
                    .collect();
                assert!(!ring.is_empty(), "{file} {id}: bark at chest height");
                ring.sort_by(f32::total_cmp);
                let bark_r = ring[ring.len() / 2];
                assert!(
                    bark_r <= r * 1.02 && bark_r >= r * 0.7,
                    "{file} {id}: bark {bark_r:.3} m vs collision {r:.3} m"
                );
                checked += 1;
            }
            assert!(checked >= 10, "{file}: every tree's trunk checked ({checked})");
        }
    }

    /// The trees follow TEXTURE STYLE exactly as their leaf sheet does: VIBRANT (with the extraction family set to
    /// Vibrant and the copies deployed) takes the vibrant kit, ORIGINAL the original; a family set to Original, a
    /// missing vibrant sheet or a missing vibrant kit keeps the original trees.
    #[test]
    fn the_trees_follow_the_texture_style() {
        assert_eq!(vibrant_kit("trees/tree_kit.glb"), "trees/tree_kit_vibrant.glb");
        let look = LookData::embedded();
        let kit = "trees/tree_kit.glb";
        let mut all = |_: &str| true;
        assert!(wants_vibrant(&look, TextureStyle::Vibrant, &mut all, kit));
        assert!(!wants_vibrant(&look, TextureStyle::Original, &mut all, kit));
        let mut no_kit = |p: &str| !p.ends_with("_vibrant.glb");
        assert!(!wants_vibrant(&look, TextureStyle::Vibrant, &mut no_kit, kit));
        let mut no_sheet = |p: &str| !p.ends_with("textures_vibrant/tree_leaves.png");
        assert!(!wants_vibrant(&look, TextureStyle::Vibrant, &mut no_sheet, kit));
        let mut original = look.clone();
        for f in &mut original.families {
            if f.name == "extraction" {
                f.texture_style = TextureStyle::Original;
            }
        }
        assert!(!wants_vibrant(&original, TextureStyle::Vibrant, &mut all, kit));
        // the deployed files: the vibrant sheet and kit are there
        let mut real = |p: &str| crate::config::assets_root().join(p).is_file();
        assert!(wants_vibrant(&look, TextureStyle::Vibrant, &mut real, kit), "the vibrant trees are deployed");
    }

    /// With the LODs matched, the crossfades are short (the user saw the old wide ones as a "weird animation"
    /// between the quality levels): at the kit's switch distances (45 m and 150 m; 34 and 100 m for shrubs) a
    /// dithered band of at most +-2 m and +-4.5 m, the handover still seamless.
    #[test]
    fn the_tree_switches_fade_over_a_short_band() {
        let fade = crate::view_distance::embedded().fade;
        let map: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(crate::config::assets_root().join("maps/extraction/trees/species.json")).unwrap(),
        )
        .unwrap();
        let lod = &map["lod"];
        let m = |k: &str| lod[k].as_f64().unwrap() as f32;
        let (e0, e1) = (m("lod0_end_m"), m("lod1_end_m"));
        assert!(e0 >= 45.0 && e1 >= 150.0, "pushed out a little: {e0} / {e1}");
        assert!(m("shrub_lod0_end_m") < e0 && m("shrub_lod1_end_m") < e1);
        let [a, b, c] = ranges(e0, e1, &fade, 0);
        assert_eq!(a.end_margin, b.start_margin);
        assert_eq!(b.end_margin, c.start_margin);
        let half = |r: &std::ops::Range<f32>| (r.end - r.start) * 0.5;
        assert!((half(&a.end_margin) - 2.0).abs() < 1e-4, "{:?}", a.end_margin);
        assert!((half(&b.end_margin) - 4.5).abs() < 1e-3, "{:?}", b.end_margin);
        // a near switch never gets a band thinner than the minimum
        assert_eq!(half(&fade.range(0.0, 20.0).end_margin), 2.0);
    }
}
