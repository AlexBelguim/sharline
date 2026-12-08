//! Harbour Yard's sea (`assets/shaders/harbour_water.wgsl`, numbers in `assets/data/harbour_art.ron` `water`): the
//! cel material's lighting on a see-through surface that reads the depth behind it. It turns shallow over anything
//! close below (the quay's foot, the hulls, the islands' shoals), draws a foam line where it meets them, and carries
//! drifting ripple lines on the view's clock (nothing updates on the CPU). It is alpha blended, so it is not in the
//! depth prepass: the depth it reads is what lies under it. That depth exists when the view has a depth prepass
//! (Settings > VIDEO > STYLIZED OUTLINES asks for one); without it the sea is deep water with ripples.

use super::CelUniform;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use serde::Deserialize;

pub const SHADER: &str = "shaders/harbour_water.wgsl";

pub type WaterMaterial = ExtendedMaterial<StandardMaterial, Water>;

/// `harbour_art.ron` `water` (colours sRGB 0-255).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct WaterData {
    pub deep: (u8, u8, u8),
    pub shallow: (u8, u8, u8),
    pub shallow_m: f32,
    pub clear: f32,
    pub opaque: f32,
    pub foam: (u8, u8, u8),
    pub foam_m: f32,
    pub ripple: (u8, u8, u8),
    pub ripple_m: f32,
    pub ripple_speed: f32,
    pub ripple_width: f32,
}

/// An sRGB colour as linear RGB.
pub fn linear(c: (u8, u8, u8)) -> Vec3 {
    let l = Color::srgb_u8(c.0, c.1, c.2).to_linear();
    Vec3::new(l.red, l.green, l.blue)
}

/// The shader's `Water` uniform (see harbour_water.wgsl).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct WaterUniform {
    /// rgb deep (linear), w: opacity where deep.
    pub deep: Vec4,
    /// rgb shallow, w: the depth over which shallow turns deep (m).
    pub shallow: Vec4,
    /// rgb foam, w: the foam band (m of depth).
    pub foam: Vec4,
    /// rgb ripple lines, w: their size (m).
    pub ripple: Vec4,
    /// x: drift speed, y: opacity at the edge, z: line width (share of the spacing), w: unused.
    pub motion: Vec4,
    /// The cel material's bands and tints, so the sea is lit like everything else.
    pub cel: CelUniform,
}

impl WaterData {
    pub fn uniform(&self, cel: CelUniform) -> WaterUniform {
        WaterUniform {
            deep: linear(self.deep).extend(self.opaque.clamp(0.0, 1.0)),
            shallow: linear(self.shallow).extend(self.shallow_m.max(0.05)),
            foam: linear(self.foam).extend(self.foam_m.max(0.0)),
            ripple: linear(self.ripple).extend(self.ripple_m.max(0.1)),
            motion: Vec4::new(
                self.ripple_speed.max(0.0),
                self.clear.clamp(0.0, 1.0),
                self.ripple_width.clamp(0.0, 0.45),
                0.0,
            ),
            cel,
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Water {
    #[uniform(100)]
    pub water: WaterUniform,
}

impl MaterialExtension for Water {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

pub fn material(data: &WaterData, cel: CelUniform) -> WaterMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::linear_rgb(0.03, 0.2, 0.3),
            perceptual_roughness: 0.22,
            reflectance: 0.4,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: Water { water: data.uniform(cel) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::HarbourArtData;

    #[test]
    fn the_water_data_makes_a_sane_uniform() {
        let data = HarbourArtData::embedded();
        let u = data.water.uniform(data.cel.uniform());
        // deep water is darker than the shallows, the foam is the lightest, and it is opaque where deep
        let lum = |v: Vec4| v.x * 0.2126 + v.y * 0.7152 + v.z * 0.0722;
        assert!(lum(u.deep) < lum(u.shallow) && lum(u.shallow) < lum(u.foam), "{u:?}");
        assert!(u.deep.w > 0.95 && u.motion.y < u.deep.w);
        assert!(u.foam.w > 0.1 && u.foam.w < u.shallow.w);
    }

    #[test]
    fn the_water_shader_is_where_the_material_looks() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let src = std::fs::read_to_string(&path).expect("harbour_water.wgsl exists");
        assert!(src.contains("@binding(100) var<uniform> water: Water"));
        assert!(src.contains("prepass_depth") && src.contains("#ifdef DEPTH_PREPASS"));
    }
}
