//! Map lighting data (`assets/data/lighting.ron`, DIRECTION_LOG 32): per map and per LIGHTING STYLE, the sun, the sky
//! light (ambient), the distance fog, the sky and the view's grade, with a default for a map without its own entry.
//! The game (`val_etf`'s `lighting.rs`) puts it on; the maps' art reads the fog of the player's style from it
//! ([`player_style`], with the [`StyleChoice`] the game keeps in step with the settings).

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Map lighting (DIRECTION_LOG 32): the concept art's warm sun, deeper cool shadows, clear blue sky, light fog and
/// a little more colour, or every map's look from before the lighting pass (`game/assets/data/lighting.ron`).
/// BRIGHT (DIRECTION_LOG 46, a style test): a lighter, more colourful day with light, coloured shadows, on the
/// maps that have one; the others stay VIBRANT. (Settings > Video's LIGHTING STYLE.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LightingStyle {
    Vibrant,
    Original,
    Bright,
}

impl LightingStyle {
    pub const ALL: &'static [LightingStyle] = &[LightingStyle::Vibrant, LightingStyle::Original, LightingStyle::Bright];
    /// Segment copy, exactly as the mockup writes it.
    pub const LABELS: &'static [&'static str] = &["VIBRANT", "ORIGINAL", "BRIGHT"];
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(0)
    }
    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(Self::ALL.len() - 1)]
    }
    pub fn label(self) -> &'static str {
        Self::LABELS[self.index()]
    }
}

impl Default for LightingStyle {
    fn default() -> Self {
        Self::ALL[0]
    }
}

/// The player's LIGHTING STYLE as the game's settings have it (the game keeps it in step; absent: no settings).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleChoice(pub LightingStyle);

/// The player's LIGHTING STYLE (VIBRANT without settings).
pub fn player_style(choice: Option<&StyleChoice>) -> LightingStyle {
    choice.map_or(LightingStyle::Vibrant, |c| c.0)
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SunSpec {
    /// Linear RGB.
    pub color: (f32, f32, f32),
    pub illuminance: f32,
    /// Clockwise from north (design +Y).
    pub azimuth_deg: f32,
    pub elevation_deg: f32,
    pub shadows: bool,
    #[serde(default)]
    pub shadow_depth_bias: Option<f32>,
    #[serde(default)]
    pub shadow_normal_bias: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AmbientSpec {
    /// sRGB.
    pub color: (f32, f32, f32),
    pub brightness: f32,
    /// The sky light the interior volumes' `ambient` fractions are taken of (`interiors.ron`).
    pub interior_brightness: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FogSpec {
    /// sRGB, times `intensity` in linear.
    pub color: (f32, f32, f32),
    pub intensity: f32,
    pub start_m: f32,
    pub end_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkySpec {
    /// The sky box's brightness (cd/m2).
    pub brightness: f32,
    /// The sky box image this style shows (an asset path); none: the map's own.
    #[serde(default)]
    pub image: Option<String>,
    /// sRGB: the view's background where no sky box is drawn.
    pub clear_color: (f32, f32, f32),
}

/// Bevy's tonemappers, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tonemapper {
    None,
    Reinhard,
    ReinhardLuminance,
    AcesFitted,
    AgX,
    SomewhatBoringDisplayTransform,
    TonyMcMapface,
    BlenderFilmic,
    KhronosPbrNeutral,
}

impl Tonemapper {
    pub fn bevy(self) -> Tonemapping {
        match self {
            Tonemapper::None => Tonemapping::None,
            Tonemapper::Reinhard => Tonemapping::Reinhard,
            Tonemapper::ReinhardLuminance => Tonemapping::ReinhardLuminance,
            Tonemapper::AcesFitted => Tonemapping::AcesFitted,
            Tonemapper::AgX => Tonemapping::AgX,
            Tonemapper::SomewhatBoringDisplayTransform => Tonemapping::SomewhatBoringDisplayTransform,
            Tonemapper::TonyMcMapface => Tonemapping::TonyMcMapface,
            Tonemapper::BlenderFilmic => Tonemapping::BlenderFilmic,
            Tonemapper::KhronosPbrNeutral => Tonemapping::KhronosPbrNeutral,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GradeSpec {
    pub tonemapping: Tonemapper,
    pub exposure_ev100: f32,
    /// After tonemapping (1: none).
    pub post_saturation: f32,
    /// A factor on the BLOOM setting's intensity.
    pub bloom: f32,
}

/// A fill light (DIRECTION_LOG 47): a weak directional light without shadows. The sky light is the same on every
/// face, and indoors it is all there is, so with flat colours every wall of a room was one shade and its corners
/// could not be read. Fills from other sides than the sun give faces that point different ways different shades,
/// indoors too (they cast no shadows, so walls and roofs do not stop them).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FillSpec {
    /// Linear RGB.
    pub color: (f32, f32, f32),
    pub illuminance: f32,
    /// Where it shines from: clockwise from north (design +Y), and above the horizon.
    pub azimuth_deg: f32,
    pub elevation_deg: f32,
}

/// One map's look in one style.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapLighting {
    pub sun: SunSpec,
    pub ambient: AmbientSpec,
    pub fog: FogSpec,
    pub sky: SkySpec,
    pub grade: GradeSpec,
    /// Shadowless fill lights (none in ORIGINAL and VIBRANT).
    #[serde(default)]
    pub fill: Vec<FillSpec>,
}

/// One map's look in each style.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapStyles {
    pub original: MapLighting,
    pub vibrant: MapLighting,
    /// BRIGHT (DIRECTION_LOG 46, a style test): a map without one shows its VIBRANT.
    #[serde(default)]
    pub bright: Option<MapLighting>,
}

impl MapStyles {
    pub fn style(&self, style: LightingStyle) -> &MapLighting {
        match style {
            LightingStyle::Vibrant => &self.vibrant,
            LightingStyle::Original => &self.original,
            LightingStyle::Bright => self.bright.as_ref().unwrap_or(&self.vibrant),
        }
    }
}

#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct Lighting {
    pub default: MapStyles,
    #[serde(default)]
    pub maps: BTreeMap<String, MapStyles>,
}

/// The built-in copy of `lighting.ron`.
pub const EMBEDDED: &str = include_str!("../../../assets/data/lighting.ron");
pub const FILE: &str = "data/lighting.ron";

impl Lighting {
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let all = std::iter::once(("default", &l.default)).chain(l.maps.iter().map(|(k, v)| (k.as_str(), v)));
        for (name, styles) in all {
            let named = [("original", Some(&styles.original)), ("vibrant", Some(&styles.vibrant))];
            let named = named.into_iter().chain([("bright", styles.bright.as_ref())]);
            for (style, m) in named.filter_map(|(n, m)| Some((n, m?))) {
                let (s, g) = (&m.sun, &m.grade);
                let finite = [
                    s.illuminance,
                    m.ambient.brightness,
                    m.ambient.interior_brightness,
                    m.fog.intensity,
                    m.sky.brightness,
                    g.exposure_ev100,
                    g.post_saturation,
                    g.bloom,
                ];
                let biases = [s.shadow_depth_bias, s.shadow_normal_bias];
                if !finite.iter().chain(biases.iter().flatten()).all(|v| v.is_finite() && *v >= 0.0)
                    || !(m.fog.start_m >= 0.0 && m.fog.end_m > m.fog.start_m)
                    || !(-90.0..=90.0).contains(&s.elevation_deg)
                {
                    return Err(format!("lighting.ron: {name} ({style}) has an invalid value"));
                }
                if m.fill.iter().any(|f| {
                    !(f.illuminance.is_finite() && f.illuminance >= 0.0) || !(-90.0..=90.0).contains(&f.elevation_deg)
                }) {
                    return Err(format!("lighting.ron: {name} ({style}) has an invalid fill light"));
                }
            }
        }
        Ok(l)
    }

    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/lighting.ron is valid")
    }

    /// The file on disk, or the built-in copy if it is missing or broken (with a warning).
    pub fn load() -> Self {
        match std::fs::read_to_string(crate::config::assets_root().join(FILE)) {
            Ok(text) => Self::parse(&text).unwrap_or_else(|e| {
                warn!("{e}; using the built-in lighting");
                Self::embedded()
            }),
            Err(_) => Self::embedded(),
        }
    }

    /// A map's lighting in both styles: its own entry (by map id: Showhome v3's and Wervik's other names find
    /// theirs), else the default.
    pub fn for_map(&self, name: &str) -> &MapStyles {
        self.maps.get(&crate::render::interior::map_key(name)).unwrap_or(&self.default)
    }

    /// A map's lighting in a style.
    pub fn get(&self, name: &str, style: LightingStyle) -> &MapLighting {
        self.for_map(name).style(style)
    }
}
