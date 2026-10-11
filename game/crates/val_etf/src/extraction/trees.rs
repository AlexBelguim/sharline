//! The extraction map's trees and shrubs, from the reusable tree kit (`trees/tree_kit.glb`, built by
//! `assets/maps/extraction/src/build_tree_kit.py`).
//!
//! Every variant has four meshes: LOD0 bark (trunk, limbs, clump cores), LOD0 leaves (leaf cards built the way the
//! foliage system builds a hedge's shell, UV'd into its hedge-card sheet), LOD1 (fewer, bigger cards, one atlas) and
//! IMP (three crossed impostor quads). Near trees draw their leaves with the foliage system's own hedge material, so
//! they share the hedges' atlas, light wrap, translucency and wind. Each plant spawns one entity per mesh it can ever
//! show, all sharing the kit's meshes and materials, so Bevy draws each (mesh, material) pair as one instanced batch;
//! `VisibilityRange` switches between them by distance. Plants in the backdrop past the map's bounds skip the LODs no
//! player can get near enough to see.

use super::{CurrentExtraction, MipJobs};
use crate::AppState;
use crate::foliage::FoliageMaterial;
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::sync::Arc;
use vetf_sim::maps::extraction::ExtractionMap;

#[derive(Resource, Default)]
pub(crate) struct TreeKit {
    gltf: Option<Handle<Gltf>>,
    atlas: Option<Handle<Image>>,
    impostors: Option<Handle<Image>>,
    map: Option<Arc<ExtractionMap>>,
    spawned: bool,
}

impl TreeKit {
    /// Starts loading the kit for `map`; [`spawn_trees`] spawns the plants once it is in.
    pub(crate) fn request(&mut self, server: &AssetServer, mips: &mut MipJobs, map: Arc<ExtractionMap>) {
        self.gltf = Some(server.load(format!("maps/extraction/{}", map.manifest.tree_kit)));
        let atlas = super::load_image(server, "maps/extraction/textures/tree_atlas.png", true);
        let impostors = super::load_image(server, "maps/extraction/textures/tree_impostors.png", true);
        mips.want(&atlas, Some(0.5));
        mips.want(&impostors, Some(0.5));
        self.atlas = Some(atlas);
        self.impostors = Some(impostors);
        self.map = Some(map);
        self.spawned = false;
    }
}

/// The distance from a design point to the playable rect (0 inside).
fn outside(rect: [f32; 4], x: f32, y: f32) -> f32 {
    let dx = (rect[0] - x).max(x - rect[2]).max(0.0);
    let dy = (rect[1] - y).max(y - rect[3]).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// The visibility ranges of a plant's LOD0, LOD1 and impostor: LOD switches at `e0` and `e1` metres. LOD0 to LOD1
/// is abrupt (the foliage material's leaves do not dither); LOD1 to the impostor crossfades over `fade` either side.
pub(crate) fn ranges(e0: f32, e1: f32, fade: f32) -> [VisibilityRange; 3] {
    [
        VisibilityRange { start_margin: 0.0..0.0, end_margin: e0..e0, use_aabb: false },
        VisibilityRange { start_margin: e0..e0, end_margin: (e1 - fade)..(e1 + fade), use_aabb: false },
        VisibilityRange { start_margin: (e1 - fade)..(e1 + fade), end_margin: 1.0e7..1.0e7, use_aabb: false },
    ]
}

type PlantBundle = (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform, VisibilityRange, DespawnOnExit<AppState>);
type LeafBundle = (Mesh3d, MeshMaterial3d<FoliageMaterial>, Transform, VisibilityRange, DespawnOnExit<AppState>);

/// One variant's meshes: LOD0 bark (and cores), LOD0 leaves (none on a bare snag), LOD1, impostor.
struct VariantMeshes {
    bark: Handle<Mesh>,
    leaves: Option<Handle<Mesh>>,
    lod1: Handle<Mesh>,
    imp: Handle<Mesh>,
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
    mut mips: ResMut<MipJobs>,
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
        let leaves = if v.leaves_tris > 0 { mesh(format!("{}_LEAVES", v.id)) } else { None };
        match (mesh(format!("{}_LOD0", v.id)), mesh(format!("{}_LOD1", v.id)), mesh(format!("{}_IMP", v.id))) {
            (Some(bark), Some(lod1), Some(imp)) if v.leaves_tris == 0 || leaves.is_some() => {
                kits.push(VariantMeshes { bark, leaves, lod1, imp })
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
    let lod1 = materials.add(StandardMaterial {
        base_color_texture: kit.atlas.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        ..default()
    });
    let impostor = materials.add(StandardMaterial {
        base_color_texture: kit.impostors.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        ..default()
    });
    mips.materials.extend([bark.clone(), lod1.clone(), impostor.clone()]);
    let leaves = foliage.hedge.clone();
    let lod = &map.species.lod;
    let bounds = map.manifest.play_bounds_design;
    let mut near: Vec<PlantBundle> = Vec::with_capacity(map.plants.len() * 2);
    let mut leaf: Vec<LeafBundle> = Vec::with_capacity(map.plants.len());
    let mut far: Vec<(PlantBundle, NotShadowCaster)> = Vec::with_capacity(map.plants.len());
    let mut tris = [0u64; 3];
    for p in &map.plants {
        let v = &map.species.variants[p.variant as usize];
        // big trees switch a little later, small ones earlier
        let k = p.scale.clamp(0.7, 1.4);
        let (e0, e1) =
            if v.shrub { (lod.shrub_lod0_end_m, lod.shrub_lod1_end_m) } else { (lod.lod0_end_m, lod.lod1_end_m) };
        let (e0, e1) = (e0 * k, e1 * k);
        let [r0, r1, r2] = ranges(e0, e1, lod.fade_m);
        let at = Transform::from_xyz(p.pos[0], p.pos[2], -p.pos[1])
            .with_rotation(Quat::from_rotation_y(p.yaw_deg.to_radians()))
            .with_scale(Vec3::splat(p.scale));
        let away = outside(bounds, p.pos[0], p.pos[1]);
        let m = &kits[p.variant as usize];
        if away < e0 {
            near.push((
                Mesh3d(m.bark.clone()),
                MeshMaterial3d(bark.clone()),
                at,
                r0.clone(),
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(l) = &m.leaves {
                leaf.push((Mesh3d(l.clone()), MeshMaterial3d(leaves.clone()), at, r0, DespawnOnExit(AppState::InGame)));
            }
            tris[0] += v.lod0_tris as u64;
        }
        if away < e1 + lod.fade_m {
            near.push((Mesh3d(m.lod1.clone()), MeshMaterial3d(lod1.clone()), at, r1, DespawnOnExit(AppState::InGame)));
            tris[1] += v.lod1_tris as u64;
        }
        far.push((
            (Mesh3d(m.imp.clone()), MeshMaterial3d(impostor.clone()), at, r2, DespawnOnExit(AppState::InGame)),
            NotShadowCaster,
        ));
        tris[2] += v.imp_tris as u64;
    }
    info!(
        "Extraction trees: {} plants as {} bark/LOD1 + {} foliage-material leaf + {} impostor entities (triangles if \
         every LOD were shown: {:?})",
        map.plants.len(),
        near.len(),
        leaf.len(),
        far.len(),
        tris
    );
    commands.spawn_batch(near);
    commands.spawn_batch(leaf);
    commands.spawn_batch(far);
    kit.spawned = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three ranges hand over at the same distances, so a plant is never missing or doubled outside a fade.
    #[test]
    fn lod_ranges_hand_over() {
        let [a, b, c] = ranges(50.0, 150.0, 8.0);
        assert_eq!(a.end_margin, b.start_margin);
        assert_eq!(a.end_margin, 50.0..50.0, "abrupt: the foliage leaves do not dither");
        assert_eq!(b.end_margin, c.start_margin);
        assert_eq!(a.start_margin, 0.0..0.0);
        assert!(c.end_margin.start > 10_000.0);
        assert_eq!(outside([0.0, 0.0, 1300.0, 1100.0], 650.0, 500.0), 0.0);
        assert!((outside([0.0, 0.0, 1300.0, 1100.0], -30.0, 1140.0) - 50.0).abs() < 1e-4);
    }
}
