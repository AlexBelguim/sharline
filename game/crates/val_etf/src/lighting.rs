//! Map lighting from data (`assets/data/lighting.ron`, DIRECTION_LOG 32): per map and per LIGHTING STYLE (Settings >
//! Video, [`LightingStyle`]), the sun, the sky light (ambient), the distance fog, the sky and the view's grade, with a
//! default for a map without its own entry. ORIGINAL is the look every map had before the lighting pass; VIBRANT the
//! concept art's (a strong warm sun, deeper cool shadows that never go black, a clear blue sky, a light blue fog far
//! out, a little more colour). BRIGHT (DIRECTION_LOG 46, a style test) is a lighter day with light, coloured shadows,
//! for the maps that have one in the data; a map without shows its VIBRANT.
//!
//! [`apply_lighting`] puts the current map's lighting in the player's style on, every frame, writing only what differs,
//! so switching the style shows at once and an unchanged look costs nothing:
//! - the level's sun ([`LevelSun`]: its outdoor brightness, which the interior light dims inside, its colour, shadows
//!   and direction);
//! - `GlobalAmbientLight`, and the sky light the interior volumes' fractions are taken of ([`InteriorReference`]);
//! - the view camera's fog (only when the wanted fog changes: the interior light puts its own on top, see
//!   `render/interior.rs`), sky box brightness, tonemapper, exposure, post saturation and clear colour.
//!
//! The sky box's image is the Showhome kit's (`showhome_kit::attach_sky`, which asks [`sky_image`]); the bloom factor
//! is the video settings' (`video.rs`). The level's sun and the view camera are spawned with this data too
//! ([`sun_light`], [`sun_transform`], [`view_fog`]). Nothing here adds a render pass: tonemapping and post saturation
//! are part of the passes the view already runs, and the shadow settings are unchanged.

use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use crate::render::interior::{InteriorReference, LevelSun};
use crate::settings::{LightingStyle, Settings};
use bevy::camera::{ClearColorConfig, Exposure};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::Skybox;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use serde::Deserialize;
use std::collections::BTreeMap;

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

const EMBEDDED: &str = include_str!("../../../assets/data/lighting.ron");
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

/// The player's LIGHTING STYLE (VIBRANT without settings).
pub fn player_style(settings: Option<&Settings>) -> LightingStyle {
    settings.map_or(LightingStyle::Vibrant, |s| s.video.lighting_style)
}

/// The sun's transform: shining from `azimuth_deg` (clockwise from north, design +Y = Bevy -Z) and `elevation_deg`.
pub fn sun_transform(azimuth_deg: f32, elevation_deg: f32) -> Transform {
    let (a, e) = (azimuth_deg.to_radians(), elevation_deg.to_radians());
    let toward_sun = Vec3::new(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos());
    Transform::default().looking_to(-toward_sun, Vec3::Y)
}

/// The sun's light. On the authored maps (Showhome v3, Wervik: `look_dev`) the VETF_V3_SHADOW_* look-dev overrides
/// win when set.
pub fn sun_light(spec: &SunSpec, look_dev: bool) -> DirectionalLight {
    let light = DirectionalLight {
        color: Color::linear_rgb(spec.color.0, spec.color.1, spec.color.2),
        illuminance: spec.illuminance,
        shadow_maps_enabled: spec.shadows,
        shadow_depth_bias: spec.shadow_depth_bias.unwrap_or(DirectionalLight::DEFAULT_SHADOW_DEPTH_BIAS),
        shadow_normal_bias: spec.shadow_normal_bias.unwrap_or(DirectionalLight::DEFAULT_SHADOW_NORMAL_BIAS),
        ..default()
    };
    if look_dev { crate::showhome_v3::preview_sun(light) } else { light }
}

/// Whether a map takes the Showhome v3 look-dev sun overrides.
fn look_dev(name: &str) -> bool {
    crate::showhome_v3::is_v3(name) || crate::showhome_v3::is_wervik(name)
}

/// The current map's sun in the player's style, to spawn the level's sun with: its light and its place.
pub fn map_sun(lighting: &Lighting, map: &str, settings: Option<&Settings>) -> (DirectionalLight, Transform) {
    let m = lighting.get(map, player_style(settings));
    (sun_light(&m.sun, look_dev(map)), sun_transform(m.sun.azimuth_deg, m.sun.elevation_deg))
}

fn srgb(c: (f32, f32, f32)) -> Color {
    Color::srgb(c.0, c.1, c.2)
}

/// The view's distance fog for a style's fog.
pub fn fog(spec: &FogSpec) -> DistanceFog {
    let c = srgb(spec.color).to_linear() * spec.intensity;
    DistanceFog {
        color: Color::LinearRgba(LinearRgba { alpha: 1.0, ..c }),
        falloff: FogFalloff::Linear { start: spec.start_m, end: spec.end_m },
        ..default()
    }
}

/// The view camera's fog for the current map in the player's style (the camera is spawned with it).
pub fn view_fog(lighting: &Lighting, map: &str, settings: Option<&Settings>) -> DistanceFog {
    fog(&lighting.get(map, player_style(settings)).fog)
}

/// The sky box image a map shows in the player's style: the style's own, else `own` (the map's).
pub fn sky_image<'a>(lighting: &'a Lighting, map: &str, settings: Option<&Settings>, own: &'a str) -> &'a str {
    lighting.get(map, player_style(settings)).sky.image.as_deref().unwrap_or(own)
}

/// What the lighting last put on a view camera's fog: it writes the fog again only when this changes, so the interior
/// light's look on top of it stays.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct LitFog(FogSpec);

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        let lighting = Lighting::load();
        let ambient = &lighting.default.vibrant.ambient;
        app.insert_resource(GlobalAmbientLight {
            color: srgb(ambient.color),
            brightness: ambient.brightness,
            ..default()
        })
        .insert_resource(lighting)
        .init_resource::<InteriorReference>()
        .add_systems(Update, (apply_lighting, apply_fill_lights));
    }
}

/// A fill light of the current map's lighting: which one of its `fill` list.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FillLight(pub usize);

/// A fill's light: no shadow maps and no contact shadows.
pub fn fill_light(spec: &FillSpec) -> DirectionalLight {
    DirectionalLight {
        color: Color::linear_rgb(spec.color.0, spec.color.1, spec.color.2),
        illuminance: spec.illuminance,
        shadow_maps_enabled: false,
        contact_shadows_enabled: false,
        ..default()
    }
}

/// Keeps the fill lights as the current map's lighting in the player's style lists them, while a level's sun is up
/// (none in the menus): spawns the missing ones, updates the others, removes the rest.
pub fn apply_fill_lights(
    mut commands: Commands,
    lighting: Res<Lighting>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    suns: Query<(), With<LevelSun>>,
    mut fills: Query<(Entity, &FillLight, &mut DirectionalLight, &mut Transform), Without<LevelSun>>,
) {
    let name = level.as_ref().map_or("", |l| l.name.as_str());
    let want: &[FillSpec] =
        if suns.is_empty() { &[] } else { &lighting.get(name, player_style(settings.as_deref())).fill };
    let mut have = vec![false; want.len()];
    for (entity, fill, mut light, mut t) in &mut fills {
        match want.get(fill.0) {
            Some(spec) if !have[fill.0] => {
                have[fill.0] = true;
                let wanted = fill_light(spec);
                if light.color != wanted.color || light.illuminance != wanted.illuminance {
                    light.color = wanted.color;
                    light.illuminance = wanted.illuminance;
                }
                let place = sun_transform(spec.azimuth_deg, spec.elevation_deg);
                if t.rotation != place.rotation {
                    t.rotation = place.rotation;
                }
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    for (i, spec) in want.iter().enumerate() {
        if !have[i] {
            commands.spawn((FillLight(i), fill_light(spec), sun_transform(spec.azimuth_deg, spec.elevation_deg)));
        }
    }
}

/// Puts the current map's lighting in the player's style on the sun, the ambient and the view camera, changing only
/// what differs.
pub fn apply_lighting(
    mut commands: Commands,
    lighting: Res<Lighting>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut reference: ResMut<InteriorReference>,
    mut suns: Query<(&mut LevelSun, &mut DirectionalLight, &mut Transform)>,
    mut cameras: Query<
        (
            Entity,
            &mut Camera,
            Option<&LitFog>,
            Option<&mut Skybox>,
            Option<&Tonemapping>,
            Option<&Exposure>,
            Option<&mut ColorGrading>,
        ),
        With<ViewCamera>,
    >,
) {
    let name = level.as_ref().map_or("", |l| l.name.as_str());
    let m = lighting.get(name, player_style(settings.as_deref()));

    let want = srgb(m.ambient.color);
    if ambient.color != want || ambient.brightness != m.ambient.brightness {
        ambient.color = want;
        ambient.brightness = m.ambient.brightness;
    }
    if reference.ambient_brightness != Some(m.ambient.interior_brightness) {
        reference.ambient_brightness = Some(m.ambient.interior_brightness);
    }

    let light = sun_light(&m.sun, look_dev(name));
    let place = sun_transform(m.sun.azimuth_deg, m.sun.elevation_deg);
    for (mut level_sun, mut sun, mut t) in &mut suns {
        if level_sun.outdoor_lux != light.illuminance {
            level_sun.outdoor_lux = light.illuminance;
        }
        if sun.color != light.color
            || sun.shadow_maps_enabled != light.shadow_maps_enabled
            || sun.shadow_depth_bias != light.shadow_depth_bias
            || sun.shadow_normal_bias != light.shadow_normal_bias
        {
            sun.color = light.color;
            sun.shadow_maps_enabled = light.shadow_maps_enabled;
            sun.shadow_depth_bias = light.shadow_depth_bias;
            sun.shadow_normal_bias = light.shadow_normal_bias;
        }
        if t.rotation != place.rotation {
            t.rotation = place.rotation;
        }
    }

    let tonemapping = m.grade.tonemapping.bevy();
    let clear = ClearColorConfig::Custom(srgb(m.sky.clear_color));
    for (entity, mut camera, lit, sky, tm, exposure, grading) in &mut cameras {
        let mut c = commands.entity(entity);
        if lit.is_none_or(|f| f.0 != m.fog) {
            c.insert((fog(&m.fog), LitFog(m.fog.clone())));
        }
        if let Some(mut sky) = sky
            && sky.brightness != m.sky.brightness
        {
            sky.brightness = m.sky.brightness;
        }
        if tm != Some(&tonemapping) {
            c.insert(tonemapping);
        }
        if exposure.is_none_or(|e| e.ev100 != m.grade.exposure_ev100) {
            c.insert(Exposure { ev100: m.grade.exposure_ev100 });
        }
        if let Some(mut g) = grading
            && g.global.post_saturation != m.grade.post_saturation
        {
            g.global.post_saturation = m.grade.post_saturation;
        }
        let same = matches!((camera.clear_color, clear),
            (ClearColorConfig::Custom(a), ClearColorConfig::Custom(b)) if a == b);
        if !same {
            camera.clear_color = clear;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    const MAPS: [&str; 7] =
        ["range", "showhome", "showhome_v3", "showhome_full", "extraction", "wervik", "wervik_town"];

    /// Two lights shine the same way (to 1e-5 per axis), up the same way.
    fn same_way(a: &Transform, b: &Transform) -> bool {
        a.forward().as_vec3().abs_diff_eq(b.forward().as_vec3(), 1e-5)
            && a.up().as_vec3().abs_diff_eq(b.up().as_vec3(), 1e-5)
    }

    #[test]
    fn the_file_parses_and_every_map_has_both_styles() {
        let l = Lighting::embedded();
        assert_eq!(Lighting::load(), l, "the data folder's copy is the built-in one");
        for map in MAPS {
            assert!(l.maps.contains_key(map), "{map} has its own entry");
        }
        // Other names of a map find its entry; a map without one falls back to the default, in both styles.
        assert_eq!(l.for_map("ShowhomeFull"), &l.maps["showhome_full"]);
        assert_eq!(l.for_map("showhome_v3_core"), &l.maps["showhome_v3"]);
        assert_eq!(l.for_map("wervik_test"), &l.maps["wervik"]);
        assert_eq!(l.for_map(" Range "), &l.maps["range"]);
        for style in [LightingStyle::Vibrant, LightingStyle::Original] {
            assert_eq!(l.get("no_such_map", style), l.default.style(style));
            assert_eq!(l.get("", style), l.default.style(style));
        }
        // Every VIBRANT sky image exists.
        for (name, styles) in l.maps.iter().map(|(k, v)| (k.as_str(), v)).chain([("default", &l.default)]) {
            for m in [&styles.original, &styles.vibrant] {
                if let Some(image) = &m.sky.image {
                    assert!(crate::config::assets_root().join(image).is_file(), "{name}: {image}");
                }
            }
        }
    }

    /// BRIGHT (DIRECTION_LOG 46): the Showhome maps and the default have one, lighter than their VIBRANT (more sky
    /// light, so lighter shadows; at least the sun) with its sky image deployed; a map without one shows its VIBRANT.
    #[test]
    fn bright_is_lighter_and_falls_back_to_vibrant() {
        let l = Lighting::embedded();
        let with = [
            ("default", &l.default),
            ("showhome_v3", &l.maps["showhome_v3"]),
            ("showhome_full", &l.maps["showhome_full"]),
        ];
        for (name, styles) in with {
            let b = styles.bright.as_ref().unwrap_or_else(|| panic!("{name} has a BRIGHT"));
            assert_eq!(styles.style(LightingStyle::Bright), b);
            assert!(b.ambient.brightness > styles.vibrant.ambient.brightness, "{name}: lighter shadows");
            assert!(b.sun.illuminance >= styles.vibrant.sun.illuminance, "{name}");
            assert!(b.ambient.interior_brightness >= styles.vibrant.ambient.interior_brightness, "{name}");
            assert!(b.grade.post_saturation >= styles.vibrant.grade.post_saturation, "{name}");
            assert_eq!(b.grade.exposure_ev100, styles.vibrant.grade.exposure_ev100, "{name}: the effects' exposure");
            let image = b.sky.image.as_ref().unwrap_or_else(|| panic!("{name}: a sky image"));
            assert!(crate::config::assets_root().join(image).is_file(), "{name}: {image}");
        }
        assert_eq!(l.get("showhome_v3_opt", LightingStyle::Bright), l.maps["showhome_v3"].bright.as_ref().unwrap());
        assert_eq!(l.get("no_such_map", LightingStyle::Bright), l.default.bright.as_ref().unwrap());
        // the night range has none: BRIGHT leaves it as VIBRANT
        let fjord = &l.maps["fjord_range"];
        assert!(fjord.bright.is_none());
        assert_eq!(fjord.style(LightingStyle::Bright), &fjord.vibrant);
        // a broken BRIGHT is refused like the others
        let text = EMBEDDED.replacen(
            "fog: (color: (0.72, 0.86, 1.0), intensity: 1.6, start_m: 220.0",
            "fog: (color: (0.72, 0.86, 1.0), intensity: 1.6, start_m: 2200.0",
            1,
        );
        assert_ne!(text, EMBEDDED);
        assert!(Lighting::parse(&text).is_err(), "a fog that ends before it starts");
        let mut s = crate::settings::embedded().defaults.clone();
        s.video.lighting_style = LightingStyle::Bright;
        assert_eq!(player_style(Some(&s)), LightingStyle::Bright);
    }

    /// BRIGHT has fill lights from other sides than the sun (so a room's walls differ in shade), far weaker than the
    /// sun and without shadows; VIBRANT and ORIGINAL have none, so they look as before.
    #[test]
    fn bright_has_fill_lights_and_the_others_none() {
        let l = Lighting::embedded();
        for (name, styles) in l.maps.iter().map(|(k, v)| (k.as_str(), v)).chain([("default", &l.default)]) {
            assert!(styles.original.fill.is_empty() && styles.vibrant.fill.is_empty(), "{name}");
            let Some(b) = &styles.bright else { continue };
            assert!(b.fill.len() >= 2, "{name}: fills from two sides");
            let sun = sun_transform(b.sun.azimuth_deg, b.sun.elevation_deg).forward().as_vec3();
            let ways: Vec<Vec3> =
                b.fill.iter().map(|f| sun_transform(f.azimuth_deg, f.elevation_deg).forward().as_vec3()).collect();
            for (f, way) in b.fill.iter().zip(&ways) {
                assert!(f.illuminance > 0.0 && f.illuminance <= b.sun.illuminance * 0.15, "{name}: a fill, not a sun");
                assert!(way.dot(sun) < 0.5, "{name}: from another side than the sun");
                let light = fill_light(f);
                assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
            }
            assert!(ways[0].dot(ways[1]) < 0.7, "{name}: the two fills come from different sides");
        }
        let broken = EMBEDDED.replacen(
            "illuminance: 700.0, azimuth_deg: 330.0, elevation_deg: 30.0",
            "illuminance: 700.0, azimuth_deg: 330.0, elevation_deg: 130.0",
            1,
        );
        assert_ne!(broken, EMBEDDED);
        assert!(Lighting::parse(&broken).is_err());
    }

    /// The fill lights follow the lighting: none without a level's sun, the style's while one is up, gone again with
    /// a style that has none.
    #[test]
    fn fill_lights_follow_the_style() {
        let mut app = App::new();
        let mut settings = crate::settings::embedded().defaults.clone();
        settings.video.lighting_style = LightingStyle::Bright;
        app.insert_resource(Lighting::embedded()).insert_resource(settings).add_systems(Update, apply_fill_lights);
        let count = |app: &mut App| app.world_mut().query::<&FillLight>().iter(app.world()).count();
        app.update();
        assert_eq!(count(&mut app), 0, "no level, no fills");
        let light = DirectionalLight::default();
        let sun = app.world_mut().spawn((crate::render::interior::level_sun(&light), light)).id();
        app.update();
        app.update();
        let want = Lighting::embedded().default.bright.unwrap().fill.len();
        assert_eq!(count(&mut app), want);
        app.update();
        assert_eq!(count(&mut app), want, "not spawned twice");
        app.world_mut().resource_mut::<Settings>().video.lighting_style = LightingStyle::Vibrant;
        app.update();
        app.update();
        assert_eq!(count(&mut app), 0, "VIBRANT has none");
        app.world_mut().resource_mut::<Settings>().video.lighting_style = LightingStyle::Bright;
        app.update();
        app.update();
        assert_eq!(count(&mut app), want);
        app.world_mut().despawn(sun);
        app.update();
        app.update();
        assert_eq!(count(&mut app), 0, "the level is gone");
    }

    /// Harbour Yard (the ink-and-cel map) has its own entry: the default's look in every style, value for value,
    /// except a larger shadow depth bias than Bevy's (its cel material snaps the sun's shadow at the filter's middle,
    /// so a surface shading itself by a little would show as crisp stripes), and the sun takes it.
    #[test]
    fn harbour_yard_has_the_default_look_with_more_shadow_bias() {
        let l = Lighting::embedded();
        let h = &l.maps[crate::harbour::MAP_ID];
        assert_eq!(l.for_map(crate::harbour::MAP_ID), h);
        assert!(h.bright.is_some(), "its own BRIGHT, so BRIGHT does not fall back to Bevy's bias");
        for style in [LightingStyle::Original, LightingStyle::Vibrant, LightingStyle::Bright] {
            let (m, d) = (h.style(style), l.default.style(style));
            let bias = m.sun.shadow_depth_bias.expect("its own depth bias");
            assert!(
                bias > DirectionalLight::DEFAULT_SHADOW_DEPTH_BIAS && bias <= 0.1,
                "{style:?}: more than Bevy's, never a hand's width"
            );
            assert_eq!(m.sun.shadow_normal_bias, None, "{style:?}: Bevy's normal bias");
            let sun = SunSpec { shadow_depth_bias: d.sun.shadow_depth_bias, ..m.sun.clone() };
            assert_eq!(MapLighting { sun, ..m.clone() }, *d, "{style:?}: otherwise the default's look");
            let light = sun_light(&m.sun, look_dev(crate::harbour::MAP_ID));
            assert_eq!(light.shadow_depth_bias, bias);
            assert_eq!(light.shadow_normal_bias, DirectionalLight::DEFAULT_SHADOW_NORMAL_BIAS);
        }
        // a negative bias is refused
        let text = EMBEDDED.replacen("shadow_depth_bias: Some(0.05)", "shadow_depth_bias: Some(-0.05)", 1);
        assert_ne!(text, EMBEDDED);
        assert!(Lighting::parse(&text).is_err());
    }

    #[test]
    fn broken_values_are_refused() {
        let bad = EMBEDDED.replacen("end_m: 420.0", "end_m: 10.0", 1);
        assert!(Lighting::parse(&bad).is_err());
        let bad = EMBEDDED.replacen("intensity: 1.6", "intensity: -1.0", 1);
        assert!(Lighting::parse(&bad).is_err());
        assert!(Lighting::parse("(").is_err());
    }

    /// ORIGINAL is every map's look from before the lighting pass, value for value: the suns render.rs, showhome_v3.rs
    /// and the extraction manifest spawned, the ambient and clear colour render.rs set, the fog render.rs,
    /// showhome_kit.rs and view_distance.ron put on the camera, the sky box brightness, Bevy's default tonemapper and
    /// exposure, no grade.
    #[test]
    fn original_is_the_old_look() {
        let l = Lighting::embedded();
        let warm = (1.0, 0.84, 0.66);
        let old_showhome_sun = {
            let (a, e) = (188.0_f32.to_radians(), 54.0_f32.to_radians());
            Transform::default().looking_to(-Vec3::new(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()), Vec3::Y)
        };
        let old_range_sun = Transform::from_xyz(30.0, 60.0, 20.0).looking_at(Vec3::new(36.0, 0.0, -24.0), Vec3::Y);
        for map in MAPS.into_iter().chain(["no_such_map"]) {
            let m = l.get(map, LightingStyle::Original);
            let s = &m.sun;
            let place = sun_transform(s.azimuth_deg, s.elevation_deg);
            assert!(s.shadows && s.shadow_depth_bias.is_none() && s.shadow_normal_bias.is_none(), "{map}");
            match map {
                "range" => {
                    assert_eq!((s.color, s.illuminance), ((1.0, 1.0, 1.0), 9000.0));
                    assert!(same_way(&place, &old_range_sun), "{map}");
                }
                "extraction" => {
                    let manifest: serde_json::Value = serde_json::from_slice(
                        &std::fs::read(crate::config::assets_root().join("maps/extraction/map_manifest.json")).unwrap(),
                    )
                    .unwrap();
                    let sun = &manifest["sun"];
                    let f = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
                    let rgb = &sun["linear_rgb"];
                    assert_eq!(s.color, (f(&rgb[0]), f(&rgb[1]), f(&rgb[2])), "the manifest's sun");
                    assert_eq!(
                        (s.illuminance, s.azimuth_deg, s.elevation_deg),
                        (f(&sun["illuminance"]), f(&sun["azimuth_deg"]), f(&sun["elevation_deg"]))
                    );
                }
                _ => {
                    assert_eq!((s.color, s.illuminance), (warm, 9000.0), "{map}");
                    assert!(same_way(&place, &old_showhome_sun), "{map}");
                }
            }
            assert_eq!(
                m.ambient,
                AmbientSpec { color: (0.9, 0.92, 1.0), brightness: 900.0, interior_brightness: 900.0 }
            );
            let (fog_color, fog_range) = match map {
                "extraction" => ((0.7, 0.78, 0.86), (200.0, 1400.0)),
                "wervik_town" => ((0.66, 0.76, 0.86), (220.0, 900.0)),
                _ => ((0.66, 0.76, 0.86), (80.0, 420.0)),
            };
            assert_eq!(
                m.fog,
                FogSpec { color: fog_color, intensity: 1.0, start_m: fog_range.0, end_m: fog_range.1 },
                "{map}"
            );
            assert_eq!(m.sky, SkySpec { brightness: 650.0, image: None, clear_color: (0.62, 0.74, 0.86) }, "{map}");
            assert_eq!(
                m.grade,
                GradeSpec {
                    tonemapping: Tonemapper::TonyMcMapface,
                    exposure_ev100: 9.7,
                    post_saturation: 1.0,
                    bloom: 1.0
                }
            );
            // ...which is what Bevy's camera has without them.
            assert_eq!(m.grade.tonemapping.bevy(), Tonemapping::default());
            assert_eq!(m.grade.exposure_ev100, Exposure::default().ev100);
            assert_eq!(m.grade.post_saturation, ColorGrading::default().global.post_saturation);
            // the camera's fog is that colour
            let shown = fog(&m.fog).color.to_srgba();
            let (r, g, b) = fog_color;
            assert!(
                (shown.red - r).abs() < 1e-4 && (shown.green - g).abs() < 1e-4 && (shown.blue - b).abs() < 1e-4,
                "{map}: {shown:?}"
            );
        }
    }

    /// VIBRANT, per DIRECTION_LOG 32: a stronger, warmer sun, deeper (lower) sky light whose interiors keep their
    /// tuned light, a fog further out, lighter and bluer, a clear sky, more colour; never darker in the exposure (the
    /// halos and smoke are lit for it). The gun range stays near neutral.
    #[test]
    fn vibrant_is_the_concept_direction() {
        let l = Lighting::embedded();
        let lum = |c: (f32, f32, f32)| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
        for map in MAPS.into_iter().chain(["no_such_map"]) {
            let (o, v) = (l.get(map, LightingStyle::Original), l.get(map, LightingStyle::Vibrant));
            assert!(v.sun.illuminance >= o.sun.illuminance, "{map}: a stronger sun");
            assert!(v.ambient.brightness < o.ambient.brightness, "{map}: deeper shadows");
            assert!(v.ambient.brightness >= 0.4 * o.ambient.brightness, "{map}: never black");
            assert_eq!(v.ambient.interior_brightness, o.ambient.interior_brightness, "{map}: interiors as tuned");
            assert!(v.fog.start_m > o.fog.start_m && v.fog.end_m >= o.fog.end_m, "{map}: fog further out");
            let blue = |f: &FogSpec| f.color.2 - f.color.0;
            assert!(blue(&v.fog) > blue(&o.fog), "{map}: a bluer fog");
            // more colour, except on the extraction map, whose vibrant textures already carry it
            assert!(v.grade.post_saturation > 1.0 || map == "extraction", "{map}: more colour");
            assert!((1.0..=1.25).contains(&v.grade.post_saturation), "{map}: never less colour, never neon");
            assert_eq!(v.grade.exposure_ev100, o.grade.exposure_ev100, "{map}");
            if map == "range" {
                assert!(v.grade.post_saturation <= 1.1 && v.sun.color.2 >= 0.85, "the range stays near neutral");
                assert!(v.sky.image.is_none(), "no sky box on the range");
            } else {
                assert!(v.sun.color.2 < o.sun.color.2 || v.sun.illuminance > o.sun.illuminance, "{map}: warmer");
                assert!(v.sky.image.is_some(), "{map}: the clear blue sky");
                assert!(lum(v.fog.color) * v.fog.intensity > lum(o.fog.color), "{map}: a lighter fog");
            }
        }
    }

    /// The fjord range is deep polar night (DIRECTION_LOG 36): in both styles far darker than any daylight map, its
    /// own painted night sky, the exposure every map keeps (the halos are lit for it), the fog far enough out that the
    /// 500 m line keeps its contrast; VIBRANT (the chosen look) darker than ORIGINAL's plainer night.
    #[test]
    fn the_fjord_range_is_deep_polar_night() {
        let l = Lighting::embedded();
        let day = l.get("showhome_v3", LightingStyle::Vibrant);
        let (o, v) = (l.get("fjord_range", LightingStyle::Original), l.get("fjord_range", LightingStyle::Vibrant));
        for m in [o, v] {
            assert!(m.sun.illuminance < day.sun.illuminance / 5.0 && m.sun.shadows);
            assert!(m.ambient.brightness < day.ambient.brightness / 2.0);
            assert_eq!(m.ambient.interior_brightness, 900.0, "interiors as tuned");
            assert_eq!(m.grade.exposure_ev100, day.grade.exposure_ev100);
            let sky = m.sky.image.as_deref().expect("its own night sky");
            assert!(sky.starts_with("maps/fjord_range/") && crate::config::assets_root().join(sky).is_file());
            assert!(m.fog.start_m >= 300.0 && m.fog.end_m >= 2000.0, "the tunnel's 500 m line stays clear");
        }
        assert!(v.sun.illuminance < o.sun.illuminance && v.ambient.brightness < o.ambient.brightness, "deeper");
        assert!(v.grade.post_saturation > 1.0 && v.grade.bloom > 1.0, "the holograms glow");
    }

    #[test]
    fn the_sun_points_where_its_angles_say() {
        // Straight up: the light shines down; from the south at 30 degrees: it shines north (Bevy -Z) and down.
        let up = sun_transform(0.0, 90.0);
        assert!(up.forward().as_vec3().abs_diff_eq(Vec3::NEG_Y, 1e-5));
        let south = sun_transform(180.0, 30.0).forward().as_vec3();
        assert!(south.z < -0.8 && south.y < -0.45 && south.x.abs() < 1e-5, "{south}");
    }

    /// LIGHTING STYLE: VIBRANT by default, saved with the settings and read back; an older file without it takes the
    /// default.
    #[test]
    fn the_style_setting_saves_and_loads() {
        assert_eq!(Settings::default().video.lighting_style, LightingStyle::Vibrant);
        assert_eq!(player_style(None), LightingStyle::Vibrant);
        let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("vetf_lighting_{}", std::process::id()));
        // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
        unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
        let mut s = Settings::default();
        s.video.lighting_style = LightingStyle::Original;
        crate::user_config::save(crate::settings::FILE, &s).unwrap();
        let back: Settings = crate::user_config::load_or_default(crate::settings::FILE);
        assert_eq!(back.video.lighting_style, LightingStyle::Original);
        assert_eq!(player_style(Some(&back)), LightingStyle::Original);
        assert_eq!(back, s);
        std::fs::write(dir.join(crate::settings::FILE), "(video: (vsync: true))").unwrap();
        let old: Settings = crate::user_config::load_or_default(crate::settings::FILE);
        assert_eq!(old.video.lighting_style, LightingStyle::Vibrant);
        let _ = std::fs::remove_dir_all(&dir);
        unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
    }

    /// In the app: the style shows at once on the sun, the ambient and the view camera, and only the fog the lighting
    /// wrote is ever rewritten (the interior light's look on top of it stays until the wanted fog changes).
    #[test]
    fn switching_the_style_applies_live() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Lighting::embedded())
            .insert_resource(GlobalAmbientLight::default())
            .init_resource::<InteriorReference>()
            .insert_resource(CurrentLevel(std::sync::Arc::new(vetf_sim::maps::by_name("range").unwrap())))
            .insert_resource(Settings::default())
            .add_systems(Update, apply_lighting);
        let light = DirectionalLight::default();
        let sun = app.world_mut().spawn((crate::render::interior::level_sun(&light), light, Transform::default())).id();
        let cam = app.world_mut().spawn((ViewCamera, Camera::default(), ColorGrading::default())).id();
        app.update();
        app.update();
        let l = Lighting::embedded();
        let check = |app: &App, style: LightingStyle| {
            let m = l.get("range", style);
            let w = app.world();
            assert_eq!(w.resource::<GlobalAmbientLight>().brightness, m.ambient.brightness);
            assert_eq!(w.resource::<InteriorReference>().ambient_brightness, Some(m.ambient.interior_brightness));
            assert_eq!(w.get::<LevelSun>(sun).unwrap().outdoor_lux, m.sun.illuminance);
            let c = m.sun.color;
            assert_eq!(w.get::<DirectionalLight>(sun).unwrap().color, Color::linear_rgb(c.0, c.1, c.2));
            let falloff = &w.get::<DistanceFog>(cam).unwrap().falloff;
            assert!(
                matches!(*falloff, FogFalloff::Linear { start, end } if start == m.fog.start_m && end == m.fog.end_m),
                "{style:?}: {falloff:?}"
            );
            assert_eq!(w.get::<ColorGrading>(cam).unwrap().global.post_saturation, m.grade.post_saturation);
            assert_eq!(w.get::<Exposure>(cam).unwrap().ev100, m.grade.exposure_ev100);
            assert_eq!(*w.get::<Tonemapping>(cam).unwrap(), m.grade.tonemapping.bevy());
        };
        check(&app, LightingStyle::Vibrant);
        // the interior light's look on the fog stays while the wanted fog is the same
        app.world_mut().get_mut::<DistanceFog>(cam).unwrap().falloff = FogFalloff::Linear { start: 500.0, end: 900.0 };
        app.update();
        let kept = &app.world().get::<DistanceFog>(cam).unwrap().falloff;
        assert!(matches!(*kept, FogFalloff::Linear { start, .. } if start == 500.0), "{kept:?}");
        app.world_mut().resource_mut::<Settings>().video.lighting_style = LightingStyle::Original;
        app.update();
        app.update();
        check(&app, LightingStyle::Original);
    }
}
