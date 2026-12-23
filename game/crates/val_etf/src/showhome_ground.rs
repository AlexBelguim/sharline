//! Painted Showhome ground: imported COLOR_0 is four independent blend masks.
//! The four arrays retain sRGB albedo, linear normal/ORM and exact PNG16 heights.
//! Only named ground materials are replaced; props keep their ordinary vertex colour.
//! The base layer's relief follows the parallax quality preset (`surface_depth.ron`): off on LOW, at most the
//! preset's layers elsewhere, and only as many steps as it moves pixels on screen (see the shader).

use crate::AppState;
use crate::config::CurrentLevel;
use crate::map_materials::{DepthQuality, GroundRelief, SurfaceDepthData, SurfaceDepthLevel};
use crate::texture_style::LookData;
use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::gltf::{GltfMaterialExtras, GltfMaterialName};
use bevy::image::{ImageAddressMode, ImageArrayLayout, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType, TextureFormat};
use bevy::shader::ShaderRef;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

pub type ShowhomeGroundMaterial = ExtendedMaterial<StandardMaterial, GroundExtension>;

pub struct ShowhomeGroundPlugin;

impl Plugin for ShowhomeGroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ShowhomeGroundMaterial>::default())
            .init_resource::<GroundMaterialCache>()
            // Loaded for the first Showhome match and kept (not at start-up: the menus and the Range held about
            // 1 GiB of RAM and 512 MiB of VRAM for them, map-kit review K3).
            .add_systems(OnEnter(AppState::InGame), load_ground_arrays)
            .add_systems(
                Update,
                (
                    apply_ground_depth,
                    (restyle_ground_arrays, install_ground_materials).chain().run_if(in_state(AppState::InGame)),
                )
                    .chain()
                    .after(crate::video::apply_surface_depth),
            );
    }
}

#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
pub struct GroundParams {
    /// Base, R, G, B array layer indices.
    pub indices: UVec4,
    /// A, macro, unused, unused array layer indices.
    pub extra_indices: UVec4,
    /// Physical repeats for base, R, G, B.
    pub repeats: Vec4,
    /// Height ranges in metres for base, R, G, B.
    pub heights: Vec4,
    /// A repeat, A height range, macro repeat, macro strength.
    pub extra: Vec4,
    pub tint: Vec4,
    /// Relief on, layer limit, normal repeat correction, design-origin X offset.
    pub parallax: Vec4,
    /// Relief steps per pixel, minimum pixel shift, reserved, negative design-origin Y offset.
    pub relief: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct GroundExtension {
    #[uniform(100)]
    pub params: GroundParams,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub albedo: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    pub normal: Handle<Image>,
    #[texture(104, dimension = "2d_array")]
    pub orm: Handle<Image>,
    // Native R16Uint avoids optional float16-filter support and preserves all PNG16 values.
    #[texture(105, dimension = "2d_array", sample_type = "u_int")]
    pub height: Handle<Image>,
}

impl MaterialExtension for GroundExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/showhome_ground.wgsl".into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }

    fn alpha_mode() -> Option<AlphaMode> {
        Some(AlphaMode::Opaque)
    }
}

#[derive(Deserialize)]
struct ArrayManifest {
    colour_rows: u32,
    height_rows: u32,
    macro_layer: u32,
    materials: HashMap<String, ArrayLayer>,
}

#[derive(Deserialize)]
struct ArrayLayer {
    index: u32,
    repeat_m: f32,
    height_range_m: f32,
}

/// The packed ground-array sets: their folder under `game/assets` and their manifest (compiled in). Showhome's
/// (`assets/maps/showhome/_src/pack_ground_arrays.py`) serves Showhome, v3 and the extraction map; the Wervik town
/// kit's (its road families plus the overlay layers every surface blends, `assets/maps/wervik/deploy.py`) serves
/// WERVIK (TEST). Only the current map's set is loaded.
const ARRAY_SETS: [(&str, &str); 2] = [
    ("maps/showhome/ground_arrays", include_str!("../../../assets/maps/showhome/ground_arrays/arrays.json")),
    ("maps/wervik/ground_arrays", include_str!("../../../assets/maps/wervik/ground_arrays/arrays.json")),
];
const SHOWHOME_ARRAYS: usize = 0;
const WERVIK_ARRAYS: usize = 1;

fn array_set(set: usize) -> &'static ArrayManifest {
    static MANIFESTS: OnceLock<Vec<ArrayManifest>> = OnceLock::new();
    &MANIFESTS.get_or_init(|| {
        ARRAY_SETS
            .iter()
            .map(|(dir, text)| {
                serde_json::from_str(text)
                    .unwrap_or_else(|e| panic!("{dir}/arrays.json must match pack_ground_arrays.py: {e}"))
            })
            .collect()
    })[set]
}

/// The array set a map's ground draws from.
fn array_set_for(map: &str) -> usize {
    if crate::showhome_v3::is_wervik(map) { WERVIK_ARRAYS } else { SHOWHOME_ARRAYS }
}

#[derive(Resource)]
struct GroundArrays {
    /// Which of [`ARRAY_SETS`].
    set: usize,
    albedo: Handle<Image>,
    normal: Handle<Image>,
    orm: Handle<Image>,
    height: Handle<Image>,
    /// The other albedo array (the texture style switched), loading; the ground materials take it once it is in.
    next_albedo: Option<Handle<Image>>,
    ready: bool,
    failed: bool,
}

#[derive(Resource, Default)]
pub(crate) struct GroundMaterialCache(HashMap<AssetId<StandardMaterial>, Handle<ShowhomeGroundMaterial>>);

impl GroundMaterialCache {
    /// Another map: its ground makes its own materials (each copies its source, so holds that map's textures).
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

#[derive(Component)]
pub struct GroundBlendInstalled;

/// `map_perf` settled scans: which primitives the ground blend still has to look at. The check parses each one's
/// glTF extras (JSON), and every kit mesh but the ground's was parsed again every frame: about 2 ms of a Showhome v3
/// frame, 16.7 ms of a Landfall Valley one (DESIGN_DELTAS 95). Settled, every primitive is looked at once when the
/// arrays are ready, then only a primitive that is new or got another material, and the ground ones still waiting for
/// their material to load (not on a map that merges its kit: see below). No marker component on the others: that would
/// move most kit meshes to another archetype, and change the order other systems meet them in.
///
/// A map that merges its kit still looks at every primitive every frame (see `install_ground_materials`), so there the
/// answer is remembered instead (DESIGN_DELTAS 99): a primitive that is no ground surface is parsed once, and again
/// only when its name or extras change. Nothing is done for such a primitive either way, so the frame is the same.
#[derive(Default)]
struct GroundScan {
    /// Every primitive was looked at since the arrays were ready (on this level).
    swept: bool,
    /// Ground primitives whose standard material has not loaded yet.
    waiting: Vec<Entity>,
    /// Primitives found to be no ground surface (their name and extras as they were then).
    rejected: bevy::ecs::entity::EntityHashSet,
}

impl GroundScan {
    /// Whether a primitive is a ground surface (a blend contract in its extras, or a known name); a "no" is
    /// remembered until [`GroundScan::forget`].
    fn is_ground(&mut self, entity: Entity, name: &str, extras: Option<&GltfMaterialExtras>) -> bool {
        if self.rejected.contains(&entity) {
            return false;
        }
        let ground = contract(extras).is_some() || fallback(name).is_some();
        if !ground {
            self.rejected.insert(entity);
        }
        ground
    }

    /// A primitive's name or extras changed: look at it again.
    fn forget(&mut self, entity: Entity) {
        self.rejected.remove(&entity);
    }
}

/// Load one packed array: `rows` layers stacked vertically, repeating, sRGB for colour; heights are R16Uint and live
/// in the render world only.
fn load_array(server: &AssetServer, path: String, srgb: bool, rows: u32, height: bool) -> Handle<Image> {
    server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = srgb;
            s.array_layout = Some(ImageArrayLayout::RowCount { rows });
            s.asset_usage = if height {
                RenderAssetUsages::RENDER_WORLD
            } else {
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD
            };
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
            if height {
                s.texture_format = Some(TextureFormat::R16Uint);
            }
        })
        .load(path)
}

#[allow(clippy::too_many_arguments)]
fn load_ground_arrays(
    mut commands: Commands,
    server: Res<AssetServer>,
    level: Res<CurrentLevel>,
    loaded: Option<Res<GroundArrays>>,
    mut cache: ResMut<GroundMaterialCache>,
    look: Res<LookData>,
    settings: Option<Res<crate::settings::Settings>>,
    mut exists: Local<HashMap<String, bool>>,
) {
    let set = array_set_for(&level.name);
    // The fjord range's kit has no blended ground: it never needs the arrays.
    if loaded.is_some_and(|l| l.set == set)
        || !crate::showhome_kit::is_showhome(&level)
        || crate::showhome_v3::is_fjord(&level.name)
    {
        return;
    }
    // Another map's set (if any) goes: its images, and the ground materials made with them.
    cache.0.clear();
    let (dir, _) = ARRAY_SETS[set];
    let info = array_set(set);
    // the albedo in the player's texture style (look.ron: Wervik's has a vibrant copy)
    let albedo = format!("{dir}/albedo_array.png");
    let style = crate::texture_style::player_style(settings.as_deref());
    let albedo = crate::texture_style::styled_path(&look, style, &mut exists, &albedo).unwrap_or(albedo);
    let load = |name: &str, srgb: bool, rows: u32, height: bool| {
        load_array(&server, format!("{dir}/{name}_array.png"), srgb, rows, height)
    };
    commands.insert_resource(GroundArrays {
        set,
        albedo: load_array(&server, albedo, true, info.colour_rows, false),
        normal: load("normal", false, info.colour_rows, false),
        orm: load("orm", false, info.colour_rows, false),
        height: load("height", false, info.height_rows, true),
        next_albedo: None,
        ready: false,
        failed: false,
    });
}

/// The texture style for the ground arrays' albedo (`texture_style`): when the player switches it, the other albedo
/// array loads, and once it is in, every ground material made with the old one takes it (no frame without ground).
#[allow(clippy::too_many_arguments)]
fn restyle_ground_arrays(
    look: Res<LookData>,
    settings: Option<Res<crate::settings::Settings>>,
    server: Res<AssetServer>,
    arrays: Option<ResMut<GroundArrays>>,
    mut materials: ResMut<Assets<ShowhomeGroundMaterial>>,
    mut kit_mips: Option<ResMut<crate::showhome_kit::KitMipState>>,
    mut exists: Local<HashMap<String, bool>>,
) {
    let Some(mut arrays) = arrays else { return };
    let style = crate::texture_style::player_style(settings.as_deref());
    let path = |h: &Handle<Image>| h.path().map(|p| crate::texture_style::normalize(&p.path().to_string_lossy()));
    let Some(current) = path(&arrays.albedo) else { return };
    match crate::texture_style::styled_path(&look, style, &mut exists, &current) {
        Some(want) if want != current => {
            if arrays.next_albedo.as_ref().and_then(path).as_deref() != Some(want.as_str()) {
                let rows = array_set(arrays.set).colour_rows;
                arrays.next_albedo = Some(load_array(&server, want, true, rows, false));
            }
        }
        _ => arrays.next_albedo = None,
    }
    let Some(next) = arrays.next_albedo.clone() else { return };
    if server.load_state(next.id()).is_failed() {
        warn!("texture style: the ground albedo {:?} could not load; keeping the current one", next.path());
        arrays.next_albedo = None;
        return;
    }
    if !server.is_loaded_with_dependencies(next.id()) {
        return;
    }
    let old = arrays.albedo.id();
    let users: Vec<_> = materials.iter().filter(|(_, m)| m.extension.albedo.id() == old).map(|(id, _)| id).collect();
    for id in users {
        if let Some(mut m) = materials.get_mut(id) {
            m.extension.albedo = next.clone();
        }
    }
    arrays.albedo = next;
    arrays.next_albedo = None;
    if let Some(kit) = kit_mips.as_deref_mut() {
        kit.rescan();
    }
}

/// Contract fallback for older GLBs. Fresh kit exports include this in material extras.
/// Whether the named kit material is drawn by the ground blend (its vertex colours are layer masks).
pub(crate) fn is_ground_blend(name: &str) -> bool {
    fallback(name).is_some()
}

fn fallback(name: &str) -> Option<(&'static str, f32, &'static str)> {
    let canonical = name
        .rsplit_once('.')
        .filter(|(_, suffix)| suffix.chars().all(|c| c.is_ascii_digit()))
        .map_or(name, |(base, _)| base);
    Some(match canonical {
        "M_GND_Asphalt" | "M_GND_Ext_Asphalt" => ("asphalt", 4., "hard"),
        "M_GND_AsphaltOld" => ("asphalt_cracked", 4., "hard"),
        "M_GND_Paving" | "M_GND_PavingSage" | "M_GND_PavingClay" => ("paving_slabs", 2.4, "hard"),
        "M_GND_Grass" | "M_GND_Ext_Grass" => ("grass_lawn", 2., "lawn"),
        "M_GND_Ext_Paving" => ("paving_slabs", 2.4, "hard"),
        "M_GND_Ext_Soil" => ("worksite_packed_dirt", 6., "earth"),
        "M_GND_Ext_Tracks" | "M_GND_Ext_TrackedEarth" => ("worksite_mud_tracks", 6., "earth"),
        "M_GND_Ext_Gravel" => ("gravel", 1., "hard"),
        "M_GND_Ext_HaulGravel" => ("gravel", 1., "earth"),
        "M_GND_GrassFar" => ("grass_lawn", 5., "lawn"),
        "M_GND_Soil" => ("garden_soil", 1., "earth"),
        "M_GND_SoilFar" => ("garden_soil", 3., "earth"),
        "M_GND_Gravel" => ("gravel", 1., "earth"),
        "M_GND_Sand" => ("construction_sand", 6., "earth"),
        "M_GND_Concrete" => ("concrete_smooth", 2., "hard"),
        "M_GND_Kerb" => ("kerb_concrete", 2., "hard"),
        "M_GND_Edging" => ("edging_strip", 2., "hard"),
        "M_GND_SteelEdging" => ("metal_scaffold_tube", 1., "hard"),
        "M_GND_Mulch" => ("bark_mulch", 1., "earth"),
        "M_GND_PaintSage" | "M_GND_PaintClay" => ("fibercement_panel", 2.4, "hard"),
        _ => return None,
    })
}

#[derive(Deserialize)]
struct GroundContract {
    base_texture: String,
    base_repeat_m: f32,
    surface_class: String,
    /// The base layer's tint, linear: it can exceed 1, which glTF's baseColorFactor cannot carry (M_GND_SoilFar).
    #[serde(default)]
    base_tint_linear: Option<[f32; 3]>,
}

/// The base layer's tint: the contract's when it has one, else the glTF material's colour (map-kit review K8).
fn ground_tint(contract: Option<&GroundContract>, standard: Color) -> Color {
    contract.and_then(|c| c.base_tint_linear).map_or(standard, |[r, g, b]| Color::linear_rgb(r, g, b))
}

fn contract(extras: Option<&GltfMaterialExtras>) -> Option<GroundContract> {
    let root: serde_json::Value = serde_json::from_str(&extras?.value).ok()?;
    let value = root.get("showhome_ground_blend")?;
    if let Some(text) = value.as_str() {
        serde_json::from_str(text).ok()
    } else {
        serde_json::from_value(value.clone()).ok()
    }
}

/// The relief's switch and step count for a preset (LOW: off), and its screen-space steps (`surface_depth.ron`).
fn depth_params(q: DepthQuality, relief: GroundRelief) -> (f32, f32, Vec4) {
    let on = if q.on() { 1.0 } else { 0.0 };
    (on, q.layers.max(1.0), Vec4::new(relief.steps_per_px.max(0.0), relief.min_px.max(0.0), 0.0, 0.0))
}

fn params(
    info: &ArrayManifest,
    texture: &str,
    repeat: f32,
    class: &str,
    tint: Color,
    depth: (f32, f32, Vec4),
) -> Option<GroundParams> {
    let moss = if class == "earth" { "worksite_mud_tracks" } else { "grass_verge_weeds" };
    let spill = if class == "hard" { "construction_sand" } else { "worksite_mud_tracks" };
    let names = [texture, "worn_dirt", "gravel", moss, spill];
    let layers: Vec<_> = names.iter().map(|n| info.materials.get(*n)).collect::<Option<_>>()?;
    let tint = tint.to_linear();
    Some(GroundParams {
        indices: UVec4::new(layers[0].index, layers[1].index, layers[2].index, layers[3].index),
        extra_indices: UVec4::new(layers[4].index, info.macro_layer, 0, 0),
        repeats: Vec4::new(repeat, layers[1].repeat_m, layers[2].repeat_m, layers[3].repeat_m),
        heights: Vec4::new(
            layers[0].height_range_m,
            layers[1].height_range_m,
            layers[2].height_range_m,
            layers[3].height_range_m,
        ),
        extra: Vec4::new(layers[4].repeat_m, layers[4].height_range_m, 32., 0.12),
        tint: Vec4::new(tint.red, tint.green, tint.blue, 1.),
        // Physical base height / repeat drives restrained relief.
        parallax: Vec4::new(depth.0, depth.1, layers[0].repeat_m / repeat, 0.),
        relief: depth.2,
    })
}

/// Keep every ground material's relief at the preset's (`SurfaceDepthLevel`): materials made before a preset
/// change are updated, new ones are made with it (`install_ground_materials`).
fn apply_ground_depth(
    level: Res<SurfaceDepthLevel>,
    data: Res<SurfaceDepthData>,
    mut materials: ResMut<Assets<ShowhomeGroundMaterial>>,
) {
    if !level.is_changed() && !data.is_changed() {
        return;
    }
    let (on, layers, relief) = depth_params(data.quality.of(level.0), data.ground);
    for (_, m) in materials.iter_mut() {
        let p = &mut m.extension.params;
        let relief = Vec4::new(relief.x, relief.y, p.relief.z, p.relief.w);
        if p.parallax.x != on || p.parallax.y != layers || p.relief != relief {
            (p.parallax.x, p.parallax.y, p.relief) = (on, layers, relief);
        }
    }
}

fn install_ground_materials(
    mut commands: Commands,
    server: Res<AssetServer>,
    level: Res<SurfaceDepthLevel>,
    depth: Res<SurfaceDepthData>,
    arrays: Option<ResMut<GroundArrays>>,
    standards: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<ShowhomeGroundMaterial>>,
    mut cache: ResMut<GroundMaterialCache>,
    preview: Option<Res<crate::showhome_v3::CurrentV3Preview>>,
    primitives: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>, &GltfMaterialName, Option<&GltfMaterialExtras>),
        Without<GroundBlendInstalled>,
    >,
    fresh: Query<
        Entity,
        (
            Without<GroundBlendInstalled>,
            With<GltfMaterialName>,
            Or<(Added<GltfMaterialName>, Changed<MeshMaterial3d<StandardMaterial>>)>,
        ),
    >,
    (perf, current, mut scan, renamed): (
        Option<Res<crate::map_perf::MapPerfData>>,
        Option<Res<CurrentLevel>>,
        Local<GroundScan>,
        Query<Entity, Or<(Changed<GltfMaterialName>, Changed<GltfMaterialExtras>)>>,
    ),
) {
    if current.as_ref().is_none_or(|c| c.is_changed()) {
        *scan = GroundScan::default();
    }
    let Some(mut arrays) = arrays else { return };
    if arrays.failed {
        return;
    }
    if !arrays.ready {
        let handles = [&arrays.albedo, &arrays.normal, &arrays.orm, &arrays.height];
        if handles.iter().any(|h| server.load_state(h.id()).is_failed()) {
            arrays.failed = true;
            error!("Showhome ground arrays failed to load; run pack_ground_arrays.py and deploy ground_arrays");
            return;
        }
        if !handles.iter().all(|h| server.is_loaded_with_dependencies(h.id())) {
            return;
        }
        arrays.ready = true;
        info!(
            "Ground arrays {} ready: {} surfaces, native16-bit height masks",
            ARRAY_SETS[arrays.set].0,
            array_set(arrays.set).colour_rows
        );
    }
    // Not on a map that merges its kit (Showhome v3 (opt), the fjord range): there, without the old per-frame scan,
    // some merged props of Showhome v3 (opt) kept their original images and colours in VIBRANT in the headless test.
    // The cause is not found yet (DESIGN_DELTAS 95); those maps scan as before.
    let profile = crate::map_perf::profile(perf.as_deref(), current.as_deref());
    let settled = profile.settled_scans && profile.merges().is_none();
    for entity in &renamed {
        scan.forget(entity);
    }
    // Settled: once all, then the new ones and those still waiting (the old way: all, every frame; what is no ground
    // surface is remembered, so only the ground primitives still without their material are parsed again).
    let look_at: Vec<Entity> = if !settled || !scan.swept {
        scan.swept = settled;
        scan.waiting.clear();
        primitives.iter().filter(|p| scan.is_ground(p.0, &p.2.0, p.3)).map(|p| p.0).collect()
    } else {
        let mut v = std::mem::take(&mut scan.waiting);
        v.extend(fresh.iter());
        v.sort_unstable();
        v.dedup();
        v
    };
    for (entity, source, name, extras) in primitives.iter_many(&look_at) {
        let contract = contract(extras);
        if contract.is_none() && fallback(&name.0).is_none() {
            continue;
        }
        let Some(standard) = standards.get(&source.0) else {
            if settled {
                scan.waiting.push(entity);
            }
            continue;
        };
        let handle = if let Some(handle) = cache.0.get(&source.0.id()) {
            handle.clone()
        } else {
            let (texture, repeat, class) = if let Some(c) = contract.as_ref() {
                (c.base_texture.as_str(), c.base_repeat_m, c.surface_class.as_str())
            } else {
                fallback(&name.0).expect("validated fallback")
            };
            let depth = depth_params(depth.quality.of(level.0), depth.ground);
            let tint = ground_tint(contract.as_ref(), standard.base_color);
            let Some(mut params) = params(array_set(arrays.set), texture, repeat, class, tint, depth) else {
                error!("Showhome ground surface {texture} is missing from the packed arrays");
                continue;
            };
            // UV and blend noise stay in the authored design frame after moving the v3 kit to local origin.
            if let Some(preview) = preview.as_ref() {
                params.parallax.w = preview.0.origin[0] as f32;
                params.relief.w = -preview.0.origin[1] as f32;
            }
            let mut base = standard.clone();
            base.alpha_mode = AlphaMode::Opaque;
            base.base_color = Color::WHITE;
            base.base_color_texture = None;
            base.normal_map_texture = None;
            base.metallic_roughness_texture = None;
            base.occlusion_texture = None;
            // The exact PNG16 array provides the physical parallax in this shader.
            base.depth_map = None;
            let handle = materials.add(ExtendedMaterial {
                base,
                extension: GroundExtension {
                    params,
                    albedo: arrays.albedo.clone(),
                    normal: arrays.normal.clone(),
                    orm: arrays.orm.clone(),
                    height: arrays.height.clone(),
                },
            });
            cache.0.insert(source.0.id(), handle.clone());
            handle
        };
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((MeshMaterial3d(handle), GroundBlendInstalled));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Preset;

    #[test]
    fn contract_layer_order_and_physical_ranges() {
        let depth = depth_params(SurfaceDepthData::embedded().quality.high, SurfaceDepthData::embedded().ground);
        let info = array_set(SHOWHOME_ARRAYS);
        let p = params(info, "paving_slabs", 2.4, "hard", Color::WHITE, depth).unwrap();
        assert_eq!(p.indices.y, info.materials["worn_dirt"].index);
        assert_eq!(p.indices.z, info.materials["gravel"].index);
        assert_eq!(p.indices.w, info.materials["grass_verge_weeds"].index);
        assert_eq!(p.extra_indices.x, info.materials["construction_sand"].index);
        assert_eq!(p.extra_indices.y, info.macro_layer);
        assert!((p.heights.x - 0.010).abs() < 1e-6);
        let lawn = params(info, "grass_lawn", 2., "lawn", Color::WHITE, depth).unwrap();
        assert_eq!(lawn.extra_indices.x, info.materials["worksite_mud_tracks"].index);
    }

    /// The relief follows the preset: off on LOW (finding: LOW never reached the ground), the preset's layers as
    /// the most steps elsewhere, and the screen-space steps from the data.
    #[test]
    fn the_relief_follows_the_depth_preset() {
        let d = SurfaceDepthData::embedded();
        let at = |p: Preset| {
            let depth = depth_params(d.quality.of(p), d.ground);
            params(array_set(SHOWHOME_ARRAYS), "paving_slabs", 2.4, "hard", Color::WHITE, depth).unwrap()
        };
        assert_eq!(at(Preset::Low).parallax.x, 0.0, "LOW: no relief");
        for p in [Preset::Medium, Preset::High, Preset::Ultra] {
            let g = at(p);
            assert_eq!(g.parallax.x, 1.0, "{p:?}");
            assert_eq!(g.parallax.y, d.quality.of(p).layers, "{p:?}: the preset's layers");
            assert_eq!((g.relief.x, g.relief.y), (d.ground.steps_per_px, d.ground.min_px));
        }
        assert!(at(Preset::Medium).parallax.y < at(Preset::Ultra).parallax.y);
    }

    /// The scan remembers a primitive that is no ground surface (by its extras, or without any) until its name or
    /// extras change; a ground surface (a contract, or a known name) is never remembered as none.
    #[test]
    fn the_scan_remembers_what_is_no_ground() {
        let ground = GltfMaterialExtras {
            value: r#"{"showhome_ground_blend": "{\"base_texture\":\"garden_soil\",\"base_repeat_m\":3.0,\"surface_class\":\"earth\"}"}"#.into(),
        };
        let other = GltfMaterialExtras { value: r#"{"height_source": "brick_height.png"}"#.into() };
        let mut world = World::new();
        let (a, b, c) = (world.spawn_empty().id(), world.spawn_empty().id(), world.spawn_empty().id());
        let mut scan = GroundScan::default();
        assert!(scan.is_ground(a, "M_Anything", Some(&ground)));
        assert!(!scan.is_ground(b, "M_V3_Steel", Some(&other)));
        assert!(!scan.is_ground(c, "M_V3_Steel", None));
        assert!(!scan.rejected.contains(&a) && scan.rejected.contains(&b) && scan.rejected.contains(&c));
        // remembered: the same answer without looking again, even if it were handed a contract
        assert!(!scan.is_ground(b, "M_V3_Steel", Some(&ground)));
        // its extras changed: looked at again
        scan.forget(b);
        assert!(scan.is_ground(b, "M_V3_Steel", Some(&ground)));
        assert!(scan.is_ground(a, "M_Anything", Some(&ground)), "a ground surface is asked every time");
        // a known ground name needs no contract
        let d = world.spawn_empty().id();
        assert!(scan.is_ground(d, "M_GND_Asphalt.001", None) && !scan.rejected.contains(&d));
    }

    /// The contract's tint wins over the glTF colour, which cannot exceed 1 (the far soil's is 1.15, 1.1, 1.05).
    #[test]
    fn the_contract_tint_can_brighten() {
        let extras = GltfMaterialExtras {
            value: r#"{"showhome_ground_blend": "{\"base_texture\":\"garden_soil\",\"base_repeat_m\":3.0,\"surface_class\":\"earth\",\"base_tint_linear\":[1.15,1.1,1.05]}"}"#.into(),
        };
        let c = contract(Some(&extras)).expect("a contract");
        let tint = ground_tint(Some(&c), Color::WHITE).to_linear();
        assert_eq!((tint.red, tint.green, tint.blue), (1.15, 1.1, 1.05));
        let p = params(
            array_set(SHOWHOME_ARRAYS),
            &c.base_texture,
            c.base_repeat_m,
            &c.surface_class,
            Color::from(tint),
            depth_params(SurfaceDepthData::embedded().quality.high, SurfaceDepthData::embedded().ground),
        )
        .unwrap();
        assert!((p.tint.x - 1.15).abs() < 1e-6, "{:?}", p.tint);
        // without one, the material's colour
        let plain = GroundContract { base_tint_linear: None, ..c };
        assert_eq!(ground_tint(Some(&plain), Color::srgb(0.5, 0.5, 0.5)), Color::srgb(0.5, 0.5, 0.5));
        assert_eq!(ground_tint(None, Color::WHITE), Color::WHITE);
    }

    #[test]
    fn only_ground_primitives_are_eligible() {
        assert!(fallback("M_GND_Paving.001").is_some());
        assert!(fallback("M_Printed").is_none());
        assert!(fallback("M_GND_WallPrinted").is_none());
        assert!(fallback("M_GND_LineYellow").is_none());
    }

    /// WERVIK (TEST) draws its ground from its own packed set: every Wervik road family (not the decal atlas) plus
    /// the overlay layers the shader blends over any base, and every ground-blend material in the deployed
    /// ground.glb resolves in it. Other maps keep Showhome's set.
    #[test]
    fn the_wervik_ground_arrays_hold_the_road_families_and_the_overlays() {
        assert_eq!(array_set_for("wervik"), WERVIK_ARRAYS);
        assert_eq!(array_set_for("wervik_test"), WERVIK_ARRAYS);
        assert_eq!(array_set_for("showhome_v3"), SHOWHOME_ARRAYS);
        let info = array_set(WERVIK_ARRAYS);
        let kit: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/maps/wervik/textures/manifest.json")).unwrap();
        let roads = kit["materials"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, e)| e["group"] == "roads" && !e["alpha"].as_bool().unwrap_or(false))
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>();
        assert_eq!(roads.len(), 13);
        for n in &roads {
            assert!(info.materials.contains_key(n), "{n} is packed");
        }
        assert!(!info.materials.contains_key("wv_road_markings"));
        assert_eq!(info.macro_layer, info.colour_rows);
        assert_eq!(info.height_rows, info.colour_rows + 1);
        let depth = depth_params(SurfaceDepthData::embedded().quality.high, SurfaceDepthData::embedded().ground);
        let p = params(info, "wv_setts_rows", 2.4, "hard", Color::WHITE, depth).unwrap();
        assert_eq!(p.indices.x, info.materials["wv_setts_rows"].index);
        assert_eq!(p.indices.y, info.materials["worn_dirt"].index);
        assert!((p.heights.x - 0.030).abs() < 1e-6);
        for class in ["hard", "lawn", "earth"] {
            assert!(params(info, "wv_asphalt_worn", 6., class, Color::WHITE, depth).is_some(), "{class}");
        }
        let root = crate::config::assets_root();
        let bytes = std::fs::read(root.join("maps/wervik/ground.glb")).unwrap();
        let json = vetf_sim::build_mode::collision::glb_json(&bytes).unwrap();
        let mut blended = 0;
        for m in json["materials"].as_array().unwrap() {
            let Some(text) = m["extras"]["showhome_ground_blend"].as_str() else { continue };
            let c: GroundContract = serde_json::from_str(text).unwrap();
            assert!(params(info, &c.base_texture, c.base_repeat_m, &c.surface_class, Color::WHITE, depth).is_some());
            assert!(m["pbrMetallicRoughness"].get("baseColorTexture").is_none(), "drawn from the arrays only");
            blended += 1;
        }
        assert!(blended >= 10, "{blended} ground-blend materials");
        for kind in ["albedo", "normal", "orm", "height"] {
            assert!(root.join(format!("{}/{kind}_array.png", ARRAY_SETS[WERVIK_ARRAYS].0)).is_file());
        }
    }
}
