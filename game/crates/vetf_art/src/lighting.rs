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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmbientSpec {
    /// sRGB.
    pub color: (f32, f32, f32),
    pub brightness: f32,
    /// The sky light the interior volumes' `ambient` fractions are taken of (`interiors.ron`).
    pub interior_brightness: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FogSpec {
    /// sRGB, times `intensity` in linear.
    pub color: (f32, f32, f32),
    pub intensity: f32,
    pub start_m: f32,
    pub end_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FillSpec {
    /// Linear RGB.
    pub color: (f32, f32, f32),
    pub illuminance: f32,
    /// Where it shines from: clockwise from north (design +Y), and above the horizon.
    pub azimuth_deg: f32,
    pub elevation_deg: f32,
}

/// One map's look in one style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lighting {
    pub default: MapStyles,
    #[serde(default)]
    pub maps: BTreeMap<String, MapStyles>,
}

/// The built-in copy of `lighting.ron`.
pub const EMBEDDED: &str = include_str!("../../../assets/data/lighting.ron");
pub const FILE: &str = "data/lighting.ron";
/// A map's own lighting file, in its folder (`assets/maps/<map>/lighting.ron`).
pub const MAP_FILE: &str = "lighting.ron";

/// `over`'s fields written into `into`, objects merged key by key.
fn merge_json(into: &mut serde_json::Value, over: &serde_json::Value) {
    match (into, over) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            for (k, v) in b {
                merge_json(a.entry(k.clone()).or_insert(serde_json::Value::Null), v);
            }
        }
        (slot, v) => *slot = v.clone(),
    }
}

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

    /// The file on disk, or the built-in copy if it is missing or broken (with a warning), with every map's own
    /// lighting file over it ([`Self::apply_map_files`]).
    pub fn load() -> Self {
        let root = crate::config::assets_root();
        let mut l = match std::fs::read_to_string(root.join(FILE)) {
            Ok(text) => Self::parse(&text).unwrap_or_else(|e| {
                warn!("{e}; using the built-in lighting");
                Self::embedded()
            }),
            Err(_) => Self::embedded(),
        };
        for e in l.apply_map_files(root) {
            warn!("{e}; that map keeps the shared lighting");
        }
        l
    }

    /// Every map's own lighting file (`assets/maps/<map>/lighting.ron`, docs/dev/MATERIALS.md) put over the shared
    /// entries, so one map's agent tunes its light without touching the shared `lighting.ron`. A file is a partial
    /// override: `base` names the entry it starts from (the map's own shared entry, else `default`), and each style
    /// lists only what it changes:
    ///
    /// ```ron
    /// (base: "default", vibrant: (sun: (elevation_deg: 30.0), grade: (exposure_ev100: 10.2, tonemapping: "AgX")))
    /// ```
    ///
    /// A `bright` override with no `bright` in its base starts from the base's `vibrant`. A file that does not load
    /// or gives a value out of range is skipped, and named in the returned errors.
    pub fn apply_map_files(&mut self, assets_root: &std::path::Path) -> Vec<String> {
        let mut errors = Vec::new();
        let Ok(dirs) = std::fs::read_dir(assets_root.join("maps")) else { return errors };
        let mut dirs: Vec<_> = dirs.flatten().map(|d| d.path()).filter(|p| p.join(MAP_FILE).is_file()).collect();
        dirs.sort();
        for dir in dirs {
            let file = dir.join(MAP_FILE);
            let map = dir.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            match std::fs::read_to_string(&file)
                .map_err(|e| e.to_string())
                .and_then(|text| self.map_override(&map, &text))
            {
                Ok(styles) => {
                    self.maps.insert(map, styles);
                }
                Err(e) => errors.push(format!("{}: {e}", file.display())),
            }
        }
        errors
    }

    /// A map's styles: its override file's text over its base.
    pub fn map_override(&self, map: &str, text: &str) -> Result<MapStyles, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct MapFile {
            #[serde(default)]
            base: Option<String>,
            #[serde(default)]
            original: Option<ron::Value>,
            #[serde(default)]
            vibrant: Option<ron::Value>,
            #[serde(default)]
            bright: Option<ron::Value>,
        }
        let f: MapFile = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| e.to_string())?;
        let base = match &f.base {
            Some(b) if b == "default" => &self.default,
            Some(b) => self.maps.get(b).ok_or_else(|| format!("base {b:?} is not a map in lighting.ron"))?,
            None => self.maps.get(map).unwrap_or(&self.default),
        };
        let mut v = serde_json::to_value(base).map_err(|e| e.to_string())?;
        if v.get("bright").is_none_or(|b| b.is_null()) && f.bright.is_some() {
            v["bright"] = v["vibrant"].clone();
        }
        for (style, over) in [("original", f.original), ("vibrant", f.vibrant), ("bright", f.bright)] {
            if let Some(over) = over {
                let over = serde_json::to_value(over).map_err(|e| e.to_string())?;
                merge_json(&mut v[style], &over);
            }
        }
        let styles: MapStyles = serde_json::from_value(v).map_err(|e| e.to_string())?;
        // the same ranges as the shared file
        let probe = Lighting { default: styles.clone(), maps: BTreeMap::new() };
        let text = ron::to_string(&probe).map_err(|e| e.to_string())?;
        Self::parse(&text).map_err(|e| e.replace("lighting.ron: default", map))?;
        Ok(styles)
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

#[cfg(test)]
mod map_file_tests {
    use super::*;

    #[test]
    fn a_map_file_overrides_only_what_it_names() {
        let l = Lighting::embedded();
        let styles = l
            .map_override(
                "dev_yard",
                r#"(base: "default", vibrant: (sun: (elevation_deg: 30.0), grade: (exposure_ev100: 10.5, tonemapping: "AgX")))"#,
            )
            .unwrap();
        assert_eq!(styles.vibrant.sun.elevation_deg, 30.0);
        assert_eq!(styles.vibrant.grade.exposure_ev100, 10.5);
        assert_eq!(styles.vibrant.grade.tonemapping, Tonemapper::AgX);
        assert_eq!(styles.vibrant.sun.illuminance, l.default.vibrant.sun.illuminance, "the rest is the base's");
        assert_eq!(styles.original, l.default.original);
    }

    #[test]
    fn a_bad_value_or_base_is_refused() {
        let l = Lighting::embedded();
        assert!(l.map_override("x", "(vibrant: (sun: (elevation_deg: 120.0)))").is_err());
        assert!(l.map_override("x", r#"(base: "nowhere")"#).is_err());
        assert!(l.map_override("x", "(colour: 1)").is_err());
        // a bright override with no bright in its base starts from vibrant
        let s = l.map_override("x", "(bright: (fog: (start_m: 10.0, end_m: 20.0)))").unwrap();
        assert_eq!(s.bright.as_ref().unwrap().fog.end_m, 20.0);
    }
}
