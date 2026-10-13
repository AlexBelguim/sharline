//! The extraction map in the game (`vetf_sim::maps::extraction` holds its data and collision).
//!
//! On entering a match on this map:
//! - the terrain is built from the simulation's own height field ([`terrain`]): 64 m chunks, four LODs each, one
//!   sub-mesh per land-cover material, shown by distance with `VisibilityRange` crossfades;
//! - the static kit (`kit/static.glb`: roads, crossings, greyboxes, water, fences; merged per 128 m chunk and
//!   material) is spawned as one scene;
//! - the trees and shrubs ([`trees`]) are spawned from the tree kit as shared meshes (Bevy batches identical meshes
//!   and materials into instanced draws), each with LOD0, LOD1 and an impostor on visibility ranges;
//! - the view camera's far plane opens up to the map's size, the fog comes from `view_distance.ron`, and the sun
//!   follows the map's manifest.
//!
//! Every texture this map uses gets a mip chain (alpha-coverage preserving for the leaf cards and impostors) on a
//! background task, so distant ground and foliage do not shimmer.

mod terrain;
mod trees;

use crate::AppState;
use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, Skybox};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureDataOrder, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, ComputeTaskPool, Task, futures::check_ready};
use bevy::world_serialization::WorldInstanceReady;
use std::collections::HashSet;
use std::sync::Arc;
use vetf_sim::level::Level;
use vetf_sim::maps::extraction::ExtractionMap;

/// The loaded extraction map, present while it is the current level.
#[derive(Resource, Clone)]
pub struct CurrentExtraction(pub Arc<ExtractionMap>);

pub fn is_extraction(name: &str) -> bool {
    vetf_sim::maps::extraction::is_extraction(name)
}

/// Loads the map's level (host and clients alike) and keeps the map for drawing.
pub fn load(commands: &mut Commands) -> Result<Level, String> {
    let map = vetf_sim::maps::extraction::load(crate::config::assets_root()).map_err(|e| e.to_string())?;
    let (files, trees) = map.brush_counts;
    info!(
        "Extraction map: {} x {} m terrain, {} file brushes + {} tree brushes, {} plants, {} spawns",
        (map.terrain_header.nx - 1) as f32 * map.terrain_header.cell_m,
        (map.terrain_header.ny - 1) as f32 * map.terrain_header.cell_m,
        files,
        trees,
        map.plants.len(),
        map.level.spawns.len()
    );
    let level = map.level.clone();
    // Showhome v3 in its slot: the kit, props, foliage and grass systems draw it from this preview, in the world
    // frame (its origin is 0 here).
    match &map.showhome {
        Some(snapshot) => {
            commands.insert_resource(crate::showhome_v3::CurrentV3Preview::from_snapshot(snapshot.clone())?);
        }
        None => commands.remove_resource::<crate::showhome_v3::CurrentV3Preview>(),
    }
    commands.insert_resource(CurrentExtraction(Arc::new(map)));
    Ok(level)
}

pub struct ExtractionPlugin;

impl Plugin for ExtractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MipJobs>()
            .init_resource::<trees::TreeKit>()
            .add_systems(OnEnter(AppState::InGame), spawn_world)
            .add_systems(
                Update,
                ((trees::restyle_trees, trees::spawn_trees).chain(), view_settings, finish_mips, hide_v3_backdrop)
                    .run_if(in_state(AppState::InGame))
                    .run_if(on_map),
            );
    }
}

fn on_map(level: Option<Res<CurrentLevel>>, map: Option<Res<CurrentExtraction>>) -> bool {
    map.is_some() && level.is_some_and(|l| is_extraction(&l.name))
}

/// Marks the static kit's root, so its materials' textures get mips once its scene is ready.
#[derive(Component)]
struct StaticKit;

#[allow(clippy::too_many_arguments)]
fn spawn_world(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    map: Option<Res<CurrentExtraction>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut mips: ResMut<MipJobs>,
    mut kit: ResMut<trees::TreeKit>,
    view: Res<crate::view_distance::ViewDistanceData>,
) {
    let Some(map) = map.filter(|_| is_extraction(&level.name)) else { return };
    let map = map.0.clone();
    let m = &map.manifest;
    // a fresh match: forget the last one's materials and jobs (images that kept their mips are skipped again)
    *mips = MipJobs::default();
    // sun
    let (az, el) = (m.sun.azimuth_deg.to_radians(), m.sun.elevation_deg.to_radians());
    let toward_sun = Vec3::new(az.sin() * el.cos(), el.sin(), -az.cos() * el.cos());
    let sun = DirectionalLight {
        color: Color::linear_rgb(m.sun.linear_rgb[0], m.sun.linear_rgb[1], m.sun.linear_rgb[2]),
        illuminance: m.sun.illuminance,
        shadow_maps_enabled: true,
        ..default()
    };
    commands.spawn((
        Name::new("Extraction sun"),
        // dims in a covered space and sees the sun occluders (render/interior.rs)
        crate::render::interior::level_sun(&sun),
        sun,
        Transform::default().looking_to(-toward_sun, Vec3::Y),
        DespawnOnExit(AppState::InGame),
    ));
    // the static kit
    for path in &m.kit_scenes {
        commands
            .spawn((
                Name::new(format!("Extraction kit {path}")),
                StaticKit,
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(format!("maps/extraction/{path}")))),
                Transform::IDENTITY,
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .observe(collect_kit_textures);
    }
    // terrain
    let started = std::time::Instant::now();
    let header = &map.terrain_header;
    let slots = terrain::slots(header);
    let table = terrain::CoverTable::new(header, &slots);
    let under_kit = [header.showhome_flat];
    let src = terrain::Source {
        hf: &map.terrain,
        cover: &map.cover,
        header,
        slots: &slots,
        table: &table,
        under_kit: &under_kit,
    };
    let mut slot_materials = Vec::with_capacity(slots.len());
    for slot in &slots {
        let family = &header.families[slot.family];
        let color = load_image(&server, &format!("maps/extraction/textures/{}.png", family.texture), true);
        let normal = load_image(&server, &format!("maps/extraction/textures/{}_normal.png", family.texture), false);
        mips.want(&color, None);
        mips.want(&normal, None);
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(color),
            normal_map_texture: Some(normal),
            perceptual_roughness: family.roughness,
            reflectance: 0.25,
            ..default()
        });
        mips.materials.push(material.clone());
        slot_materials.push(material);
    }
    let (cx, cy) = src.chunks();
    let jobs: Vec<(usize, usize, usize)> =
        (0..cy).flat_map(|j| (0..cx).flat_map(move |i| (0..terrain::LOD_STEP.len()).map(move |l| (i, j, l)))).collect();
    let built: Vec<terrain::ChunkLod> = ComputeTaskPool::get()
        .scope(|scope| {
            for chunk in jobs.chunks(16) {
                let src = &src;
                scope.spawn(async move { chunk.iter().map(|&(i, j, l)| src.build(i, j, l)).collect::<Vec<_>>() });
            }
        })
        .into_iter()
        .flatten()
        .collect();
    let (mut entities, mut tris) = (0usize, [0usize; 4]);
    for c in built {
        let start = if c.lod == 0 { 0.0 } else { terrain::LOD_END[c.lod - 1] };
        let range = view.fade.range(start, terrain::LOD_END[c.lod]);
        for (slot, part) in c.parts {
            tris[c.lod] += part.triangles();
            let mut e = commands.spawn((
                Mesh3d(meshes.add(part.into_mesh())),
                MeshMaterial3d(slot_materials[slot].clone()),
                Transform::from_translation(c.centre),
                range.clone(),
                DespawnOnExit(AppState::InGame),
            ));
            if c.lod >= 2 {
                e.insert(NotShadowCaster);
            }
            entities += 1;
        }
    }
    info!(
        "Extraction terrain: {entities} chunk meshes, triangles per LOD {tris:?} (one LOD per chunk is drawn), built in {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    // trees: spawned once the tree kit is loaded
    kit.request(&server, &mut mips, map.clone());
}

fn load_image(server: &AssetServer, path: &str, srgb: bool) -> Handle<Image> {
    server.load_builder().with_settings(move |s: &mut ImageLoaderSettings| s.is_srgb = srgb).load(path.to_owned())
}

/// Showhome v3 carries far-field backdrop ground for its standalone maps: the extension's `EXT_FarField_*` tiles at
/// z 0, and the core's soil pad round its hedges (`SH3_FarField_soil`, estate V2). Here the terrain is the ground,
/// and those would cover the river valley, the ditches and the estate's plots.
fn hide_v3_backdrop(mut commands: Commands, added: Query<(Entity, &Name), Added<Name>>) {
    for (entity, name) in &added {
        if name.as_str().starts_with("EXT_FarField") || name.as_str().starts_with("SH3_FarField") {
            commands.entity(entity).insert(Visibility::Hidden);
        }
    }
}

/// Collects the static kit's material textures for mips once its scene has spawned.
fn collect_kit_textures(
    ready: On<WorldInstanceReady>,
    tree: Query<&Children>,
    used: Query<&MeshMaterial3d<StandardMaterial>>,
    materials: Res<Assets<StandardMaterial>>,
    mut mips: ResMut<MipJobs>,
) {
    let mut seen = HashSet::new();
    for entity in tree.iter_descendants(ready.entity) {
        let Ok(handle) = used.get(entity) else { continue };
        if !seen.insert(handle.0.id()) {
            continue;
        }
        let Some(material) = materials.get(&handle.0) else { continue };
        for image in [&material.base_color_texture, &material.normal_map_texture].into_iter().flatten() {
            mips.want(image, None);
        }
        mips.materials.push(handle.0.clone());
    }
}

/// The view camera's far plane and fog for a 1.5 km map, once per camera after the Showhome kit's sky (which
/// brings Showhome's own 420 m fog) is on it, or after a few seconds without one. The fog is then the outdoor fog
/// the interior light reads.
fn view_settings(
    map: Res<CurrentExtraction>,
    view: Res<crate::view_distance::ViewDistanceData>,
    mut cameras: Query<(Entity, &mut Projection, Option<&mut DistanceFog>, Has<Skybox>), With<ViewCamera>>,
    mut done: Local<Option<Entity>>,
    mut waited: Local<u32>,
) {
    let m = &map.0.manifest;
    for (entity, mut projection, fog, sky) in &mut cameras {
        if *done == Some(entity) {
            continue;
        }
        *waited += 1;
        if !sky && *waited < 600 {
            continue;
        }
        if let Projection::Perspective(p) = &mut *projection {
            p.far = m.camera_far_m;
        }
        // the map's fog (view_distance.ron): by distance, so the same through a scope
        if let (Some(mut fog), Some(f)) = (fog, view.maps.get(&m.map_id).and_then(|v| v.fog)) {
            fog.color = Color::srgb(f.srgb.0, f.srgb.1, f.srgb.2);
            fog.falloff = FogFalloff::Linear { start: f.start_m, end: f.end_m };
        }
        *done = Some(entity);
    }
}

// ---------------------------------------------------------------------------------------------- mips

/// Images waiting for a mip chain, chains being built, and the materials to refresh when one lands.
#[derive(Resource, Default)]
pub(crate) struct MipJobs {
    wanted: Vec<(Handle<Image>, Option<f32>)>,
    running: Vec<(Handle<Image>, Task<Option<(Vec<u8>, u32)>>)>,
    done: HashSet<AssetId<Image>>,
    pub(crate) materials: Vec<Handle<StandardMaterial>>,
    /// Foliage materials (the tree leaves) to refresh when a chain lands.
    pub(crate) foliage: Vec<Handle<crate::foliage::FoliageMaterial>>,
}

impl MipJobs {
    /// Queue an image for mips; `alpha_cutoff` keeps alpha-tested coverage at that cutoff in every level.
    pub(crate) fn want(&mut self, image: &Handle<Image>, alpha_cutoff: Option<f32>) {
        if !self.done.contains(&image.id()) && !self.wanted.iter().any(|(h, _)| h.id() == image.id()) {
            self.wanted.push((image.clone(), alpha_cutoff));
        }
    }
}

const MIP_JOBS_AT_ONCE: usize = 3;

fn finish_mips(
    mut jobs: ResMut<MipJobs>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut foliage: ResMut<Assets<crate::foliage::FoliageMaterial>>,
) {
    let MipJobs { wanted, running, done, materials: users, foliage: leaf_users } = &mut *jobs;
    let mut landed = false;
    running.retain_mut(|(handle, task)| {
        let Some(out) = check_ready(task) else { return true };
        done.insert(handle.id());
        if let Some((data, levels)) = out
            && let Some(mut image) = images.get_mut(&*handle)
        {
            image.data = Some(data);
            image.data_order = TextureDataOrder::LayerMajor;
            image.texture_descriptor.mip_level_count = levels;
            image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: 8,
                ..ImageSamplerDescriptor::linear()
            });
            image.asset_usage = RenderAssetUsages::RENDER_WORLD;
            landed = true;
        }
        false
    });
    if landed {
        // bind groups made with the single-level view are rebuilt
        for m in users.iter() {
            let _ = materials.get_mut(m);
        }
        for m in leaf_users.iter() {
            let _ = foliage.get_mut(m);
        }
    }
    let mut k = 0;
    while k < wanted.len() && running.len() < MIP_JOBS_AT_ONCE {
        let (handle, cutoff) = wanted[k].clone();
        let Some(image) = images.get(&handle) else {
            k += 1;
            continue;
        };
        wanted.swap_remove(k);
        let format = image.texture_descriptor.format;
        let Some(base) = image.data.as_ref().filter(|_| {
            matches!(format, TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm)
                && image.texture_descriptor.mip_level_count == 1
        }) else {
            done.insert(handle.id());
            continue;
        };
        let (base, w, h, srgb) =
            (base.clone(), image.width() as usize, image.height() as usize, format == TextureFormat::Rgba8UnormSrgb);
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let (mut data, levels) = crate::showhome_kit::rgba_layer_mips(base, w, h, 1, srgb)?;
            if let Some(cutoff) = cutoff {
                crate::foliage::keep_alpha_coverage(&mut data, w, h, levels, cutoff);
            }
            Some((data, levels))
        });
        running.push((handle, task));
    }
}
