//! The scene items of a placements document that are neither geometry nor gameplay rules (docs/dev/MAP_DATA.md):
//! **lights** (point and spot lamps the game draws), **markers** (quest, interaction and note spots), **zones**
//! (boxes that mean something: an interior, a fog pocket, a no-build area, an audio room) and **machines** (references
//! to the scripted moving machinery a map's Rust code drives, so the viewer and the check can name them).
//!
//! Engine-free: the game draws the lights and the viewer draws the rest; the check reads them all. None of them
//! collides, so none changes the gameplay geometry.
use super::{all_mode, array3, option_array3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}
fn yes() -> bool {
    true
}
fn is_true(v: &bool) -> bool {
    *v
}
fn is_all(v: &String) -> bool {
    v == "all"
}
fn white() -> [f64; 3] {
    [1.0, 0.92, 0.8]
}
fn default_range() -> f64 {
    8.0
}
fn default_intensity() -> f64 {
    60_000.0
}
fn default_angle() -> f64 {
    50.0
}

/// What kind of lamp a [`LightSpec`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum LightKind {
    /// Shines every way from its position.
    #[default]
    Point,
    /// A cone along its yaw and pitch.
    Spot,
}

impl TryFrom<String> for LightKind {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "point" => Ok(Self::Point),
            "spot" => Ok(Self::Spot),
            other => Err(format!("light kind {other:?}: \"point\" or \"spot\"")),
        }
    }
}

impl From<LightKind> for String {
    fn from(k: LightKind) -> String {
        match k {
            LightKind::Point => "point".into(),
            LightKind::Spot => "spot".into(),
        }
    }
}

/// A lamp (design frame: x east, y north, z up, metres).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightSpec {
    pub id: String,
    #[serde(default)]
    pub kind: LightKind,
    #[serde(deserialize_with = "array3")]
    pub position: [f64; 3],
    /// Linear RGB, 0..1 (warm white by default). `color_hex: "#ffd9a0"` instead, if you prefer.
    #[serde(default = "white")]
    pub color: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_hex: Option<String>,
    /// Luminous power in lumens for a point light, the same for a spot (Bevy's units). A 60 W bulb is about 800 lm;
    /// the cel maps' lamps sit between 20 000 and 200 000 because their exposure is low.
    #[serde(default = "default_intensity")]
    pub intensity: f64,
    /// How far it reaches (metres): past this it adds nothing.
    #[serde(default = "default_range")]
    pub range_m: f64,
    /// Spot: where it points, as every placement's yaw (0 east, 90 north: counter-clockwise seen from above) and its
    /// pitch (up from level; negative looks down).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw_deg: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pitch_deg: f64,
    /// Spot: the cone's full angle in degrees.
    #[serde(default = "default_angle")]
    pub angle_deg: f64,
    /// Casts shadows (costly: keep it to a few lamps per room).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shadows: bool,
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub enabled: bool,
}

impl LightSpec {
    /// The colour as linear RGB: `color_hex` (sRGB `#rrggbb`) when given and valid, else `color`.
    pub fn rgb(&self) -> [f64; 3] {
        self.color_hex.as_deref().and_then(hex_to_linear).unwrap_or(self.color)
    }
    /// What is wrong with it, if anything.
    pub fn problem(&self) -> Option<String> {
        if !self.position.iter().all(|v| v.is_finite()) {
            return Some("its position is not a number".into());
        }
        if !(self.intensity.is_finite() && self.intensity >= 0.0) {
            return Some("intensity must be 0 or more".into());
        }
        if !(self.range_m.is_finite() && self.range_m > 0.0 && self.range_m <= 500.0) {
            return Some("range_m must be between 0 and 500".into());
        }
        if self.kind == LightKind::Spot && !(self.angle_deg > 0.0 && self.angle_deg < 179.0) {
            return Some("a spot's angle_deg must be between 0 and 179".into());
        }
        if let Some(h) = &self.color_hex
            && hex_to_linear(h).is_none()
        {
            return Some(format!("color_hex {h:?} is not #rrggbb"));
        }
        None
    }
}

/// `#rrggbb` (sRGB) as linear RGB.
pub fn hex_to_linear(hex: &str) -> Option<[f64; 3]> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(|v| srgb_to_linear(v as f64 / 255.0));
    Some([c(0)?, c(2)?, c(4)?])
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// A sector file's header: `sector: (name: "Warehouse", about: "The hall and what is in it")`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectorInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
}

/// A spot of meaning: a quest step, something to interact with, a note for the next agent, a camera hint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marker {
    pub id: String,
    /// `quest`, `interact`, `note`, `cover`, `sightline`... free text; the viewer colours the known ones.
    pub kind: String,
    #[serde(deserialize_with = "array3")]
    pub position: [f64; 3],
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw_deg: f64,
    /// How near counts as there (metres).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub radius_m: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The marker must be reachable on foot from a spawn (the check walks there).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reachable: bool,
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
}

fn one() -> f64 {
    1.0
}
fn is_one(v: &f64) -> bool {
    *v == 1.0
}

/// A box that means something: `interior` (no sun, the interior light), `fog`, `audio`, `no_build`, `kill`, `water`...
/// The kind is free text; the systems that read a kind document their settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: String,
    pub kind: String,
    /// The box's corners (design frame), before `yaw_deg` turns it about its middle.
    #[serde(deserialize_with = "array3")]
    pub min: [f64; 3],
    #[serde(deserialize_with = "array3")]
    pub max: [f64; 3],
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw_deg: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Free settings for the system that reads this kind (`{ "fog_density": 0.04 }`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, crate::kit::Value>,
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
}

impl Zone {
    pub fn centre(&self) -> [f64; 3] {
        std::array::from_fn(|i| (self.min[i] + self.max[i]) * 0.5)
    }
    pub fn size(&self) -> [f64; 3] {
        std::array::from_fn(|i| (self.max[i] - self.min[i]).abs())
    }
}

/// A reference to moving machinery a map's Rust code drives (a crane, a lift, a ship's ramp): the mover's id as the
/// map's `kit_mover_pose` knows it. Data cannot script motion; it can name it, so the viewer lists it and the check
/// sweeps it against the static geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MachineRef {
    pub id: String,
    /// The map's mover id.
    pub mover: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Where to look at it from (the viewer's teleport); design frame.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array3")]
    pub position: Option<[f64; 3]>,
}

/// A placement's facing as a design-frame direction: `yaw_deg` counter-clockwise from east, `pitch_deg` up from
/// level.
pub fn facing(yaw_deg: f64, pitch_deg: f64) -> [f64; 3] {
    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    let (sp, cp) = pitch_deg.to_radians().sin_cos();
    [cy * cp, sy * cp, sp]
}

/// Turn a design-frame point about the vertical by `yaw_deg` (counter-clockwise seen from above) and move it by
/// `by`: how a prefab places its items.
pub fn place_point(p: [f64; 3], yaw_deg: f64, by: [f64; 3]) -> [f64; 3] {
    let (s, c) = yaw_deg.to_radians().sin_cos();
    [by[0] + p[0] * c - p[1] * s, by[1] + p[0] * s + p[1] * c, by[2] + p[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colours_are_linear() {
        let [r, g, b] = hex_to_linear("#ffffff").unwrap();
        assert!((r - 1.0).abs() < 1e-9 && (g - 1.0).abs() < 1e-9 && (b - 1.0).abs() < 1e-9);
        let [r, ..] = hex_to_linear("808080").unwrap();
        assert!((r - 0.2158605).abs() < 1e-4, "{r}");
        assert!(hex_to_linear("#fff").is_none() && hex_to_linear("#gggggg").is_none());
    }

    #[test]
    fn a_turned_point_turns_counter_clockwise() {
        let p = place_point([1.0, 0.0, 2.0], 90.0, [10.0, 20.0, 1.0]);
        assert!((p[0] - 10.0).abs() < 1e-9 && (p[1] - 21.0).abs() < 1e-9 && (p[2] - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_light_with_a_bad_range_says_so() {
        let mut l: LightSpec = ron::from_str("(id: \"l\", position: (0, 0, 3))").unwrap();
        assert!(l.problem().is_none());
        l.range_m = 0.0;
        assert!(l.problem().unwrap().contains("range_m"));
    }
}
