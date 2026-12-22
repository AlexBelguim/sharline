//! The minimap (top left of the HUD) and the full map on the Map key (M by default). User: "would like a minimap in
//! the HUD, can be stylized".
//!
//! - **The picture** is the map's own top-down image, generated from its collision, terrain and layout data
//!   (`vetf_sim::minimap`, `cargo run -p vetf_sim --example make_minimaps --release`), cached as
//!   `assets/maps/<map>/minimap.png` with its bounds file. A map without one (a map added since) gets a plainer
//!   picture drawn from its collision when the match starts ([`vetf_sim::minimap::source::fallback`]).
//! - **The minimap** is player-centred, turning with the view (ROTATE, the default) or north up (Settings > HUD &
//!   ACCESSIBILITY), at the mode's zoom (`minimap.ron`). The shader (`assets/shaders/minimap.wgsl`) lays the image
//!   out with the same [`WidgetFrame`] the markers use, cuts it to a rounded square and fades it into the panel.
//! - **Markers**: your arrow and view cone; teammates as arrows in the ally colour (names when close, always on the
//!   full map); the extracts (extraction rules); the spawn areas (team deathmatch); a free-for-all bounty; and a
//!   mode's objectives ([`MinimapObjectives`], none yet). **Enemies never show**, except as a short red ping when
//!   one fires an unsuppressed gun within the mode's ping radius (`rules.ron` `minimap`; a suppressor hides it).
//!   Markers beyond the minimap's edge ride its rim (extracts, pings, teammates).
//! - **The full map** (a toggle): the same picture north up and large, the same markers, place names, a legend
//!   and, with extracts, how each one opens and how far it is.
//! - **The EMP hook**: [`HudScramble`]. While it is on, the picture tears and fills with static, the markers jump
//!   and then vanish. The throwables' EMP (or anything else) calls [`HudScramble::hit`].

mod markers;
mod view;

use crate::AppState;
use crate::config::CurrentLevel;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDataOrder, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use std::sync::Arc;
use vetf_sim::minimap::{MinimapBounds, MinimapData, Pings};

// The objectives hook: a mode with objectives or zones fills `MinimapObjectives` with `Objective`s.
#[allow(unused_imports)]
pub use markers::{MinimapObjectives, Objective};
/// The match as the markers see it this frame (your place and heading, objectives, extracts): the HUD's compass,
/// tracker and pins read it too (`hud_pieces`), after [`MinimapSystems`].
pub(crate) use view::Snap;

/// The minimap's per-frame chain (it builds [`Snap`]).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct MinimapSystems;

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<MapMaterial>::default())
            .insert_resource(MinimapLook(Arc::new(load_look())))
            .init_resource::<HudScramble>()
            .init_resource::<MinimapObjectives>()
            .init_resource::<MapState>()
            .init_resource::<view::Snap>()
            .add_systems(Startup, view::load_icons)
            .add_systems(OnEnter(AppState::InGame), (reset, view::spawn_full_map))
            .add_systems(
                Update,
                (
                    load_map,
                    finish_mips,
                    view::attach_widget,
                    view::toggle_full_map,
                    view::track_pings,
                    tick_scramble,
                    view::demo,
                    view::update_views,
                )
                    .chain()
                    .in_set(MinimapSystems)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

/// The minimap put up and drawn once, for the pictures (`hud::sheet`).
pub(crate) fn draw_once(world: &mut World) {
    let mut chain = Schedule::default();
    chain.add_systems((load_map, view::spawn_full_map, view::attach_widget, view::update_views).chain());
    chain.run(world);
}

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/minimap.ron` (sizes, zoom, colours, the image style).
#[derive(Resource, Clone, Deref)]
pub struct MinimapLook(pub Arc<MinimapData>);

/// From the data folder (tuned without a rebuild), else the built-in copy.
fn load_look() -> MinimapData {
    let path = crate::config::assets_root().join("data").join("minimap.ron");
    match std::fs::read_to_string(&path).map(|t| MinimapData::parse(&t)) {
        Ok(Ok(d)) => d,
        Ok(Err(e)) => {
            error!("{} is invalid ({e}); using the built-in copy", path.display());
            MinimapData::embedded()
        }
        Err(_) => MinimapData::embedded(),
    }
}

// ---------------------------------------------------------------------------------------------- the scramble hook

/// The HUD scrambled, by an EMP or anything else: its strength (0..1) and the seconds left. The minimap reads it
/// (the picture tears and fills with static, the markers jump and above `minimap.ron` `scramble.hide_above` vanish);
/// other HUD parts can read it too. Set it with [`HudScramble::hit`]; it runs down by itself.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct HudScramble {
    pub strength: f32,
    pub left_s: f32,
}

impl HudScramble {
    /// Scramble the HUD at `strength` for `secs`. A hit while one runs keeps the stronger and the longer of the two.
    pub fn hit(&mut self, strength: f32, secs: f32) {
        self.strength = self.strength.max(strength).clamp(0.0, 1.0);
        self.left_s = self.left_s.max(secs);
    }

    /// The strength now: easing off over the last `fade_s` seconds, 0 once over.
    pub fn level(&self, fade_s: f32) -> f32 {
        if self.left_s <= 0.0 {
            return 0.0;
        }
        self.strength * if fade_s > 0.0 { (self.left_s / fade_s).min(1.0) } else { 1.0 }
    }

    pub fn tick(&mut self, dt: f32) {
        self.left_s -= dt;
        if self.left_s <= 0.0 {
            *self = HudScramble::default();
        }
    }
}

fn tick_scramble(time: Res<Time>, mut scramble: ResMut<HudScramble>) {
    if scramble.left_s > 0.0 {
        scramble.tick(time.delta_secs());
    }
}

// ---------------------------------------------------------------------------------------------- the material

/// The shader's uniform (see `minimap.wgsl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct MapUniform {
    pub centre: Vec4,
    pub axes: Vec4,
    pub shape: Vec4,
    pub fx: Vec4,
    pub outside: Vec4,
    pub border: Vec4,
    /// The battle royale's circle now and next (image uv centre, radius along u and v) and whether each shows
    /// (`royale::map::zone_uniforms`).
    pub zone_now: Vec4,
    pub zone_next: Vec4,
    pub zone_fx: Vec4,
}

/// A map widget's material: the uniform and the map image.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct MapMaterial {
    #[uniform(0)]
    pub u: MapUniform,
    #[texture(1)]
    #[sampler(2)]
    pub map: Handle<Image>,
}

impl UiMaterial for MapMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/minimap.wgsl".into()
    }
}

// ---------------------------------------------------------------------------------------------- the map image

/// The current map's picture and the minimap's running state.
#[derive(Resource, Default)]
pub(crate) struct MapState {
    /// The level the picture is for.
    pub map: Option<String>,
    pub bounds: Option<MinimapBounds>,
    pub image: Handle<Image>,
    /// Drawn in game (no cached image).
    pub fallback: bool,
    /// The mip chain being built for the image (once, after it loads).
    mips: Option<Task<Option<(Vec<u8>, u32)>>>,
    mipped: bool,
    pub pings: Pings,
    pub full_open: bool,
    /// Seconds since the match started (the shader's clock).
    pub clock: f32,
}

fn reset(mut state: ResMut<MapState>, mut scramble: ResMut<HudScramble>) {
    state.pings.clear();
    state.full_open = false;
    *scramble = HudScramble::default();
}

/// Where a map's picture comes from.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Source {
    /// The cached image (asset path) and its bounds.
    Cached(String, MinimapBounds),
    /// None cached (or it is unreadable): draw one from the level.
    Fallback(String),
}

/// The cached picture of `map_id` under `assets_root`, if its bounds file reads and its image is there.
pub(crate) fn source_for(assets_root: &std::path::Path, map_id: &str) -> Source {
    let (ron, png) = vetf_sim::minimap::paths_for(map_id);
    if !assets_root.join(&png).is_file() {
        return Source::Fallback(format!("no {}", png.display()));
    }
    match MinimapBounds::load(&assets_root.join(&ron)) {
        Ok(b) => Source::Cached(png.to_string_lossy().replace('\\', "/"), b),
        Err(e) => Source::Fallback(e.to_string()),
    }
}

/// When the level changes: its cached picture, or one drawn from its collision.
fn load_map(
    level: Option<Res<CurrentLevel>>,
    look: Res<MinimapLook>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<MapState>,
) {
    let Some(level) = level else { return };
    if state.map.as_deref() == Some(level.name.as_str()) {
        return;
    }
    state.map = Some(level.name.clone());
    state.mips = None;
    state.mipped = false;
    match source_for(crate::config::assets_root(), &level.name) {
        Source::Cached(path, bounds) => {
            info!("minimap: {path} ({} x {} px, {:.2} px/m)", bounds.size[0], bounds.size[1], bounds.px_per_m());
            state.image = server.load(path);
            state.bounds = Some(bounds);
            state.fallback = false;
        }
        Source::Fallback(why) => {
            let g = vetf_sim::minimap::source::fallback(&level, &look.style, 1024);
            warn!(
                "minimap: {} has no cached picture ({why}); drawn from its collision ({} x {} px). Run: {}",
                level.name,
                g.bounds.size[0],
                g.bounds.size[1],
                "cd game && cargo run -p vetf_sim --example make_minimaps --release"
            );
            let size = Extent3d { width: g.picture.width, height: g.picture.height, depth_or_array_layers: 1 };
            let image = Image::new(
                size,
                TextureDimension::D2,
                g.picture.rgba,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            state.image = images.add(image);
            state.bounds = Some(g.bounds);
            state.fallback = true;
        }
    }
}

/// Once the picture is in, give it a mip chain (on a background task), so the full map and a zoomed-out minimap do
/// not shimmer, and clamp it at its edges.
fn finish_mips(mut state: ResMut<MapState>, mut images: ResMut<Assets<Image>>) {
    if state.mipped {
        return;
    }
    if let Some(task) = state.mips.as_mut() {
        let Some(out) = check_ready(task) else { return };
        state.mips = None;
        state.mipped = true;
        let handle = state.image.clone();
        if let Some(mut image) = images.get_mut(&handle) {
            if let Some((data, levels)) = out {
                image.data = Some(data);
                image.data_order = TextureDataOrder::LayerMajor;
                image.texture_descriptor.mip_level_count = levels;
            }
            image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        }
        return;
    }
    let Some(image) = images.get(&state.image) else { return };
    let format = image.texture_descriptor.format;
    let Some(base) = image.data.as_ref().filter(|_| {
        matches!(format, TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm)
            && image.texture_descriptor.mip_level_count == 1
    }) else {
        state.mipped = true;
        return;
    };
    let (base, w, h, srgb) =
        (base.clone(), image.width() as usize, image.height() as usize, format == TextureFormat::Rgba8UnormSrgb);
    state.mips = Some(
        AsyncComputeTaskPool::get().spawn(async move { crate::showhome_kit::rgba_layer_mips(base, w, h, 1, srgb) }),
    );
}

#[cfg(test)]
mod tests;
