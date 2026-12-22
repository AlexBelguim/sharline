//! The player frames' flat look (DIRECTION_LOG 52): the robot frame bodies (R6, C3, SC2; [`FrameLookData::models`])
//! in a few flat palette colours on the cel bands of the ink-and-cel maps, slightly more saturated than the calmer maps
//! and never black (item 46). No new models. Rain (STANDARD's body, and every frame's fallback) is a placeholder kept
//! as she is (items 20 and 24): she always shows her baked textures.
//!
//! - **The colours** are textures on the bodies' own UVs: `characters/<model>/<model>_flat.png` for the body (both
//!   LODs) and `<model>_arms_flat.png` for the first-person arms, one flat colour per surface. They are made offline
//!   by `tools/frames_flat/make_flat.py` from the baked textures and a palette per frame (`palettes.json`), and
//!   previewed in `art/mocks/frames_flat/`. The GLBs are untouched, so the rigs, the armor fits and the old look stay.
//! - **The switch** is TEXTURE STYLE (Settings > VIDEO, [`FrameLookData::flat_styles`]): VIBRANT and FLAT show the
//!   frames flat, ORIGINAL shows their baked textures with plain lighting, as before.
//! - **Bodies** (other players): each player's own body material (`friend_foe::BodyMaterial`, which `rain::rain_ready`
//!   fills from the GLB) gets the flat texture in place of the baked maps (no normal, metal or occlusion map), and the
//!   cel uniform the shader bands its light with (`ally_rim.wgsl`); the GLB's material is kept to go back.
//! - **First-person arms**: their glTF material is swapped for a body material with the arms' flat texture, and back.
//! - A flat texture shows once it has loaded and has its mips (built here, off the main thread); until then, and for
//!   a model without one, the baked look stays.
//!
//! The numbers are `game/assets/data/frame_look.ron` (visual only).

use super::fp_arms::FpArms;
use super::friend_foe::{AllyRim, BodyLook, BodyMaterial, RimUniform};
use super::rain::{RainBody, RainRig};
use crate::harbour::{CelUniform, HarbourArtData};
use crate::settings::{Settings, TextureStyle};
use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureDataOrder, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use serde::Deserialize;
use std::collections::HashMap;

const EMBEDDED: &str = include_str!("../../../../assets/data/frame_look.ron");

pub struct FrameLookPlugin;

impl Plugin for FrameLookPlugin {
    fn build(&self, app: &mut App) {
        let data = FrameLookData::load();
        let cel = data.cel(&HarbourArtData::load().cel.uniform());
        app.insert_resource(FrameLook { data, cel })
            .init_resource::<FlatTextures>()
            .add_systems(Update, (prepare_flat_textures, dress_bodies, dress_fp_arms).chain());
    }
}

/// `game/assets/data/frame_look.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FrameLookData {
    /// The body models that have a flat look; any other always shows its baked textures.
    pub models: Vec<String>,
    /// The robot bodies built to the uplink pod's standard (DIRECTION_LOG 79: smooth shells, a painted glossy
    /// finish): they have no flat look and always show their baked textures.
    #[serde(default)]
    pub painted: Vec<String>,
    /// The TEXTURE STYLE settings that show the frames flat (the others show the baked textures).
    pub flat_styles: Vec<TextureStyle>,
    pub roughness: f32,
    pub reflectance: f32,
    /// The glow in the flat look, times the model's own.
    pub glow: f32,
    /// The cel bands' strength (0 = plain lighting) and shadow lift, over the maps' own bands.
    pub band_strength: f32,
    pub shadow_lift: f32,
}

impl FrameLookData {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("game/assets/data/frame_look.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data/frame_look.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// Whether the frames show flat with this TEXTURE STYLE.
    pub fn flat(&self, style: TextureStyle) -> bool {
        self.flat_styles.contains(&style)
    }

    /// Whether `model` shows flat with this TEXTURE STYLE.
    pub fn flat_model(&self, style: TextureStyle, model: &str) -> bool {
        self.flat(style) && self.models.iter().any(|m| m == model)
    }

    /// The bodies' cel bands: the maps' (`maps`), banded this strongly, with this shadow lift and no darkening toward
    /// the ground (a body's feet are always near it).
    pub fn cel(&self, maps: &CelUniform) -> CelUniform {
        let mut u = *maps;
        u.bands.z = self.band_strength.clamp(0.0, 1.0);
        u.bands.w = self.shadow_lift.clamp(0.0, 1.0);
        u.ground.x = 0.0;
        u
    }

    /// A model's baked material in the flat look: `image` for its colour, no normal, metal or occlusion map, flat
    /// paint, and its own glow (times [`Self::glow`]).
    pub fn flat_material(&self, baked: &StandardMaterial, image: Handle<Image>) -> StandardMaterial {
        let e = baked.emissive;
        StandardMaterial {
            base_color_texture: Some(image),
            normal_map_texture: None,
            metallic_roughness_texture: None,
            occlusion_texture: None,
            metallic: 0.0,
            perceptual_roughness: self.roughness.clamp(0.089, 1.0),
            reflectance: self.reflectance.clamp(0.0, 1.0),
            // the alpha says how exposure applies to the glow (Bevy's convention): kept
            emissive: LinearRgba::new(e.red * self.glow, e.green * self.glow, e.blue * self.glow, e.alpha),
            ..baked.clone()
        }
    }
}

/// The data and the bodies' cel uniform (made once).
#[derive(Resource, Debug, Clone)]
pub struct FrameLook {
    pub data: FrameLookData,
    pub cel: CelUniform,
}

/// Which part of a model a flat texture colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Body,
    Arms,
}

/// A model's flat texture: `characters/<model>/<model>_flat.png` or `<model>_arms_flat.png`.
pub fn flat_path(model: &str, part: Part) -> String {
    match part {
        Part::Body => format!("characters/{model}/{model}_flat.png"),
        Part::Arms => format!("characters/{model}/{model}_arms_flat.png"),
    }
}

enum Flat {
    /// No such file: the model keeps its baked look.
    Missing,
    Loading(Handle<Image>),
    Mipping(Handle<Image>, Task<Option<(Vec<u8>, u32)>>),
    Ready(Handle<Image>),
}

/// The flat textures asked for so far, by asset path.
#[derive(Resource, Default)]
pub struct FlatTextures(HashMap<String, Flat>);

impl FlatTextures {
    /// The texture at `path` once it has loaded with its mips; the first ask starts loading it (if the file exists).
    fn get(&mut self, server: &AssetServer, path: &str) -> Option<Handle<Image>> {
        let entry = self.0.entry(path.to_string()).or_insert_with(|| {
            if crate::config::assets_root().join(path).exists() {
                Flat::Loading(server.load(path.to_string()))
            } else {
                warn!("{path} is missing: that frame keeps its baked look");
                Flat::Missing
            }
        });
        match entry {
            Flat::Ready(h) => Some(h.clone()),
            _ => None,
        }
    }
}

/// Loaded flat textures get their mip chains (box-filtered off the main thread, so distant bodies do not shimmer).
fn prepare_flat_textures(mut flat: ResMut<FlatTextures>, mut images: ResMut<Assets<Image>>) {
    for entry in flat.0.values_mut() {
        match entry {
            Flat::Loading(h) => {
                let Some(image) = images.get(&*h) else { continue };
                let format = image.texture_descriptor.format;
                let srgb = format == TextureFormat::Rgba8UnormSrgb;
                let base = image.data.clone().filter(|_| {
                    (srgb || format == TextureFormat::Rgba8Unorm) && image.texture_descriptor.mip_level_count == 1
                });
                let (w, h2) = (image.width() as usize, image.height() as usize);
                *entry = match base {
                    Some(base) => {
                        let task = AsyncComputeTaskPool::get()
                            .spawn(async move { crate::showhome_kit::rgba_layer_mips(base, w, h2, 1, srgb) });
                        Flat::Mipping(h.clone(), task)
                    }
                    // already has mips, or a format this cannot filter: shown as it is
                    None => Flat::Ready(h.clone()),
                };
            }
            Flat::Mipping(h, task) => {
                let Some(out) = check_ready(task) else { continue };
                if let Some((data, levels)) = out
                    && let Some(mut image) = images.get_mut(&*h)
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
                }
                *entry = Flat::Ready(h.clone());
            }
            Flat::Missing | Flat::Ready(_) => {}
        }
    }
}

/// On a body: the material its GLB gave (to go back to) and the flat texture it shows (`None`: the baked look).
#[derive(Component, Debug, Clone)]
pub struct FrameSkin {
    baked: StandardMaterial,
    shown: Option<AssetId<Image>>,
}

/// The TEXTURE STYLE the player picked (VIBRANT without settings).
fn style(settings: Option<&Settings>) -> TextureStyle {
    crate::texture_style::player_style(settings)
}

/// Every body (once `rain_ready` has rigged and dressed it) shows the look the TEXTURE STYLE wants.
fn dress_bodies(
    mut commands: Commands,
    look: Res<FrameLook>,
    settings: Option<Res<Settings>>,
    server: Res<AssetServer>,
    mut flat: ResMut<FlatTextures>,
    bodies: Query<(Entity, &RainBody, &ChildOf, Option<&FrameSkin>), With<RainRig>>,
    looks: Query<&BodyLook>,
    mut mats: ResMut<Assets<BodyMaterial>>,
) {
    let style = style(settings.as_deref());
    for (body, worn, child_of, skin) in &bodies {
        let Ok(player) = looks.get(child_of.parent()) else { continue };
        let flat_model = look.data.flat_model(style, &worn.model);
        let image = if flat_model { flat.get(&server, &flat_path(&worn.model, Part::Body)) } else { None };
        let want = image.as_ref().map(Handle::id);
        if skin.is_some_and(|s| s.shown == want) {
            continue;
        }
        // the first time: the material holds the GLB's own (`rain_ready` put it there)
        let Some(baked) = skin.map(|s| s.baked.clone()).or_else(|| mats.get(&player.body).map(|m| m.base.clone()))
        else {
            continue;
        };
        let Some(mut m) = mats.get_mut(&player.body) else { continue };
        match image {
            Some(image) => {
                m.base = look.data.flat_material(&baked, image);
                m.extension.cel = look.cel;
            }
            None => {
                m.base = baked.clone();
                m.extension.cel = CelUniform::default();
            }
        }
        commands.entity(body).insert(FrameSkin { baked, shown: want });
    }
}

/// On a first-person arms mesh: its glTF material, its flat material once made, and what it shows.
#[derive(Component, Debug, Clone)]
pub struct ArmsSkin {
    baked: Handle<StandardMaterial>,
    flat: Option<Handle<BodyMaterial>>,
    shown: Option<AssetId<Image>>,
}

/// Our first-person arms show the look the TEXTURE STYLE wants (their skinned meshes only: not the gun in the hand,
/// nor the armor's plates).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn dress_fp_arms(
    mut commands: Commands,
    look: Res<FrameLook>,
    settings: Option<Res<Settings>>,
    server: Res<AssetServer>,
    mut flat: ResMut<FlatTextures>,
    arms: Query<(Entity, &FpArms)>,
    tree: Query<&Children>,
    meshes: Query<(Option<&MeshMaterial3d<StandardMaterial>>, Option<&ArmsSkin>), With<SkinnedMesh>>,
    standard: Res<Assets<StandardMaterial>>,
    mut bodies: ResMut<Assets<BodyMaterial>>,
) {
    let style = style(settings.as_deref());
    for (root, a) in &arms {
        let flat_model = look.data.flat_model(style, &a.model);
        let image = if flat_model { flat.get(&server, &flat_path(&a.model, Part::Arms)) } else { None };
        let want = image.as_ref().map(Handle::id);
        for e in tree.iter_descendants(root) {
            let Ok((worn, skin)) = meshes.get(e) else { continue };
            let shown = skin.and_then(|s| s.shown);
            if shown == want {
                continue;
            }
            let Some(baked) = skin.map(|s| s.baked.clone()).or_else(|| worn.map(|m| m.0.clone())) else { continue };
            match image.clone() {
                Some(image) => {
                    let Some(src) = standard.get(&baked) else { continue };
                    let made = ExtendedMaterial {
                        base: look.data.flat_material(src, image),
                        extension: AllyRim { rim: RimUniform::own_arms(), cel: look.cel },
                    };
                    let handle = match skin.and_then(|s| s.flat.clone()) {
                        Some(h) => {
                            if let Some(mut m) = bodies.get_mut(&h) {
                                *m = made;
                            }
                            h
                        }
                        None => bodies.add(made),
                    };
                    commands
                        .entity(e)
                        .remove::<MeshMaterial3d<StandardMaterial>>()
                        .insert((MeshMaterial3d(handle.clone()), ArmsSkin { baked, flat: Some(handle), shown: want }));
                }
                None => {
                    commands.entity(e).remove::<MeshMaterial3d<BodyMaterial>>().insert((
                        MeshMaterial3d(baked.clone()),
                        ArmsSkin { baked, flat: skin.and_then(|s| s.flat.clone()), shown: None },
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
