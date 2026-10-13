//! Map lighting from data (`assets/data/lighting.ron`): the sun, the sky ambient, the distance fog and the sky
//! box's brightness, per map with a default. Applied every frame to the map's sun ([`MapSun`]), the ambient
//! resource and the view camera's fog and sky, writing only what differs, so a changed [`Lighting`] (the builder's
//! live reload re-reads the file, `build_live.rs`) shows at once and an unchanged one costs nothing.

use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use bevy::light::Skybox;
use bevy::prelude::*;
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
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FogSpec {
    /// sRGB.
    pub color: (f32, f32, f32),
    pub start_m: f32,
    pub end_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapLighting {
    pub sun: SunSpec,
    pub ambient: AmbientSpec,
    pub fog: FogSpec,
    pub sky_brightness: f32,
}

#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct Lighting {
    pub default: MapLighting,
    #[serde(default)]
    pub maps: BTreeMap<String, MapLighting>,
}

const EMBEDDED: &str = include_str!("../../../assets/data/lighting.ron");
pub const FILE: &str = "data/lighting.ron";

/// The sun on a map, marked so the lighting can find it.
#[derive(Component)]
pub struct MapSun;

impl Lighting {
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (name, m) in std::iter::once(("default", &l.default)).chain(l.maps.iter().map(|(k, v)| (k.as_str(), v))) {
            let s = &m.sun;
            if !(s.illuminance >= 0.0 && m.ambient.brightness >= 0.0 && m.sky_brightness >= 0.0)
                || !(m.fog.start_m >= 0.0 && m.fog.end_m > m.fog.start_m)
                || !(-90.0..=90.0).contains(&s.elevation_deg)
            {
                return Err(format!("lighting.ron: {name} has an invalid value"));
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

    /// The lighting of a map: its own entry (Showhome v3's variants share `showhome_v3`), else the default.
    pub fn for_map(&self, name: &str) -> &MapLighting {
        let key = vetf_sim::maps::showhome_v3::canonical_id(name).unwrap_or(name).to_ascii_lowercase();
        self.maps.get(&key).or_else(|| self.maps.get(name)).unwrap_or(&self.default)
    }
}

/// The sun's transform: shining from `azimuth_deg` (clockwise from north, design +Y = Bevy -Z) and `elevation_deg`.
pub fn sun_transform(azimuth_deg: f32, elevation_deg: f32) -> Transform {
    let (a, e) = (azimuth_deg.to_radians(), elevation_deg.to_radians());
    let toward_sun = Vec3::new(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos());
    Transform::default().looking_to(-toward_sun, Vec3::Y)
}

/// The sun's light; on Showhome v3 the VETF_V3_SHADOW_* look-dev overrides still win when set.
pub fn sun_light(spec: &SunSpec, v3: bool) -> DirectionalLight {
    let mut light = DirectionalLight {
        color: Color::linear_rgb(spec.color.0, spec.color.1, spec.color.2),
        illuminance: spec.illuminance,
        shadow_maps_enabled: spec.shadows,
        shadow_depth_bias: spec.shadow_depth_bias.unwrap_or(DirectionalLight::DEFAULT_SHADOW_DEPTH_BIAS),
        shadow_normal_bias: spec.shadow_normal_bias.unwrap_or(DirectionalLight::DEFAULT_SHADOW_NORMAL_BIAS),
        ..default()
    };
    if v3 {
        let env = crate::showhome_v3::preview_sun();
        if std::env::var("VETF_V3_SHADOW_MAPS").is_ok() {
            light.shadow_maps_enabled = env.shadow_maps_enabled;
        }
        if std::env::var("VETF_V3_SHADOW_DEPTH_BIAS").is_ok() {
            light.shadow_depth_bias = env.shadow_depth_bias;
        }
        if std::env::var("VETF_V3_SHADOW_NORMAL_BIAS").is_ok() {
            light.shadow_normal_bias = env.shadow_normal_bias;
        }
    }
    light
}

fn srgb(c: (f32, f32, f32)) -> Color {
    Color::srgb(c.0, c.1, c.2)
}

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        let lighting = Lighting::load();
        let ambient = &lighting.default.ambient;
        app.insert_resource(GlobalAmbientLight {
            color: srgb(ambient.color),
            brightness: ambient.brightness,
            ..default()
        })
        .insert_resource(lighting)
        .add_systems(Update, apply_lighting);
    }
}

/// Puts the current map's lighting on the sun, the ambient and the view camera, changing only what differs.
fn apply_lighting(
    lighting: Res<Lighting>,
    level: Option<Res<CurrentLevel>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut suns: Query<(&mut DirectionalLight, &mut Transform), With<MapSun>>,
    mut fogs: Query<&mut DistanceFog, With<ViewCamera>>,
    mut skies: Query<&mut Skybox, With<ViewCamera>>,
) {
    let name = level.as_ref().map_or("", |l| l.name.as_str());
    let m = lighting.for_map(name);
    let want = srgb(m.ambient.color);
    if ambient.color != want || ambient.brightness != m.ambient.brightness {
        ambient.color = want;
        ambient.brightness = m.ambient.brightness;
    }
    let v3 = crate::showhome_v3::is_v3(name);
    let light = sun_light(&m.sun, v3);
    let place = sun_transform(m.sun.azimuth_deg, m.sun.elevation_deg);
    for (mut sun, mut t) in &mut suns {
        if sun.color != light.color
            || sun.illuminance != light.illuminance
            || sun.shadow_maps_enabled != light.shadow_maps_enabled
            || sun.shadow_depth_bias != light.shadow_depth_bias
            || sun.shadow_normal_bias != light.shadow_normal_bias
        {
            sun.color = light.color;
            sun.illuminance = light.illuminance;
            sun.shadow_maps_enabled = light.shadow_maps_enabled;
            sun.shadow_depth_bias = light.shadow_depth_bias;
            sun.shadow_normal_bias = light.shadow_normal_bias;
        }
        if t.rotation.angle_between(place.rotation) > 1e-4 {
            t.rotation = place.rotation;
        }
    }
    let falloff = FogFalloff::Linear { start: m.fog.start_m, end: m.fog.end_m };
    let fog_color = srgb(m.fog.color);
    for mut fog in &mut fogs {
        let same = fog.color == fog_color
            && matches!(fog.falloff, FogFalloff::Linear { start, end } if start == m.fog.start_m && end == m.fog.end_m);
        if !same {
            fog.color = fog_color;
            fog.falloff = falloff;
        }
    }
    for mut sky in &mut skies {
        if sky.brightness != m.sky_brightness {
            sky.brightness = m.sky_brightness;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_parses_and_keeps_the_old_look() {
        let l = Lighting::embedded();
        let d = &l.default;
        assert_eq!(d.sun.color, (1.0, 0.84, 0.66));
        assert_eq!((d.sun.illuminance, d.sun.azimuth_deg, d.sun.elevation_deg), (9000.0, 188.0, 54.0));
        assert_eq!((d.fog.start_m, d.fog.end_m, d.sky_brightness), (80.0, 420.0, 650.0));
        assert_eq!(d.ambient.brightness, 900.0);
        // Showhome and its v3 variants use the default; the range has its own white sun.
        assert_eq!(l.for_map("showhome_v3"), d);
        assert_eq!(l.for_map("showhome"), d);
        assert_eq!(l.for_map("range").sun.color, (1.0, 1.0, 1.0));
        // The default sun is where the old hard-coded one was.
        let old = crate::showhome_kit::sun_transform();
        assert!(sun_transform(188.0, 54.0).rotation.angle_between(old.rotation) < 1e-4);
    }

    #[test]
    fn broken_values_are_refused() {
        let bad = EMBEDDED.replacen("end_m: 420.0", "end_m: 10.0", 1);
        assert!(Lighting::parse(&bad).is_err());
        assert!(Lighting::parse("(").is_err());
    }
}
