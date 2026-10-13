//! Frozen, read-only current-kit snapshot for a Showhome v3 TDM session.
use bevy::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use vetf_sim::maps::showhome_v3::{CorePreview, FULL_MAP_ID};

#[derive(Resource, Clone)]
pub struct CurrentV3Preview(pub Arc<CorePreview>, pub BTreeMap<String, BTreeMap<String, f32>>);

impl CurrentV3Preview {
    pub fn from_snapshot(snapshot: CorePreview) -> Result<Self, String> {
        let scales = normal_scales(&snapshot)?;
        Ok(Self(Arc::new(snapshot), scales))
    }
}

fn normal_scales(preview: &CorePreview) -> Result<BTreeMap<String, BTreeMap<String, f32>>, String> {
    let mut paths = preview.kit_scenes.iter().cloned().collect::<BTreeSet<_>>();
    for instance in &preview.placements.instances {
        if instance.mode == "all" || instance.mode == preview.asset_mode {
            paths.insert(preview.catalog.get(&instance.prop_id).map_err(|e| e.to_string())?.glb.clone());
        }
    }
    let mut result = BTreeMap::new();
    for path in paths {
        result.insert(path.clone(), normal_scales_for_path(&path)?);
    }
    Ok(result)
}

pub(crate) fn normal_scales_for_path(path: &str) -> Result<BTreeMap<String, f32>, String> {
    let bytes = std::fs::read(crate::config::assets_root().join(path)).map_err(|e| e.to_string())?;
    let json = vetf_sim::build_mode::collision::glb_json(&bytes).map_err(|e| e.to_string())?;
    let mut result = BTreeMap::new();
    for material in json["materials"].as_array().into_iter().flatten() {
        if let (Some(name), Some(scale)) = (material["name"].as_str(), material["normalTexture"]["scale"].as_f64())
            && scale.is_finite()
            && scale >= 0.
            && scale != 1.
        {
            result.insert(name.into(), scale as f32);
        }
    }
    Ok(result)
}

pub fn is_v3(name: &str) -> bool {
    vetf_sim::maps::showhome_v3::canonical_id(name).is_some()
}
/// The Wervik maps (WERVIK (TEST), WERVIK TOWN): loaded and drawn like an authored v3 map ([`CurrentV3Preview`]),
/// each from its own folder.
pub fn is_wervik(name: &str) -> bool {
    vetf_sim::maps::wervik::is_wervik(name)
}
/// The fjord range (DIRECTION_LOG 35, 36): a code-built level drawn with its own art kit ([`CurrentV3Preview`] from
/// `vetf_sim::maps::fjord_range::preview`).
pub fn is_fjord(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case(vetf_sim::maps::fjord_range::MAP_ID)
}
/// A map's name as players see it in the game (the lobby, the Esc menu, the scoreboard, the minimap, friends and
/// history), from its id or level name. The ids stay as they were (`extraction`, `showhome`, `wervik_town`); the
/// names are DIRECTION_LOG 38's: LANDFALL VALLEY, MODEL ROW, OLD HAVEN.
pub fn map_title(name: &str) -> &str {
    let name = name.trim();
    if crate::extraction::is_extraction(name) {
        vetf_sim::maps::extraction::TITLE
    } else if let Some(m) = vetf_sim::maps::wervik::by_name(name) {
        m.title
    } else if vetf_sim::maps::showhome_v3::canonical_id(name) == Some(FULL_MAP_ID) {
        "ShowhomeFull"
    } else if vetf_sim::maps::showhome_v3::is_optimized(name) {
        "Showhome v3 Core (optimized)"
    } else if is_v3(name) {
        "Showhome v3 Core"
    } else if name.eq_ignore_ascii_case("showhome") {
        "Model Row"
    } else if name.eq_ignore_ascii_case(vetf_sim::maps::fjord_range::MAP_ID) {
        "Fjord range"
    } else if name.eq_ignore_ascii_case("range") {
        "Gun range"
    } else {
        name
    }
}

/// Map-local look-development overrides of the authored maps' sun (`base`, from `lighting.ron`): VETF_V3_SHADOW_MAPS
/// (off), VETF_V3_SHADOW_DEPTH_BIAS and VETF_V3_SHADOW_NORMAL_BIAS. They leave saved video settings and other maps
/// untouched; one that is unset or invalid keeps the base's value.
pub fn preview_sun(base: DirectionalLight) -> DirectionalLight {
    sun_options(
        base,
        std::env::var("VETF_V3_SHADOW_MAPS").ok().as_deref(),
        std::env::var("VETF_V3_SHADOW_DEPTH_BIAS").ok().as_deref(),
        std::env::var("VETF_V3_SHADOW_NORMAL_BIAS").ok().as_deref(),
    )
}

fn sun_options(
    base: DirectionalLight,
    maps: Option<&str>,
    depth: Option<&str>,
    normal: Option<&str>,
) -> DirectionalLight {
    let number = |value: Option<&str>, fallback: f32, limit: f32| {
        value
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v >= 0. && *v <= limit)
            .unwrap_or(fallback)
    };
    let off = maps.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "false" | "0"));
    DirectionalLight {
        shadow_maps_enabled: base.shadow_maps_enabled && !off,
        shadow_depth_bias: number(depth, base.shadow_depth_bias, 0.5),
        shadow_normal_bias: number(normal, base.shadow_normal_bias, 10.),
        ..base
    }
}

pub fn load(name: &str, commands: &mut Commands) -> Result<vetf_sim::level::Level, String> {
    if crate::extraction::is_extraction(name) {
        // The extraction map loads Showhome v3 into its Showhome slot and inserts the preview itself.
        return crate::extraction::load(commands);
    }
    commands.remove_resource::<crate::extraction::CurrentExtraction>();
    if is_v3(name) || is_wervik(name) || is_fjord(name) {
        let root = crate::config::assets_root();
        let preview = Arc::new(
            if let Some(m) = vetf_sim::maps::wervik::by_name(name) {
                m.load(root)
            } else if is_fjord(name) {
                vetf_sim::maps::fjord_range::preview(root)
            } else {
                vetf_sim::maps::showhome_v3::load_with_placements(root, name, None)
            }
            .map_err(|e| e.to_string())?,
        );
        info!(
            "Authored map {name}: {} instances, {} convex volumes, {} distributed safe spawns; read {}",
            preview.placements.instances.len(),
            preview.volumes.len(),
            preview.level.spawns.len(),
            preview.placements_source.display()
        );
        let level = preview.level.clone();
        let scales = normal_scales(&preview)?;
        commands.insert_resource(CurrentV3Preview(preview, scales));
        Ok(level)
    } else {
        commands.remove_resource::<CurrentV3Preview>();
        Ok(crate::config::level_by_name(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v3_normal_strengths_read_actual_glb_spec_without_extension() {
        let preview = vetf_sim::maps::showhome_v3::load(crate::config::assets_root()).unwrap();
        let scales = normal_scales(&preview).unwrap();
        assert_eq!(scales["maps/showhome_v3/houses.glb"]["M_SH_PrintedConcrete"], 0.25);
        assert!(scales.keys().all(|p| !p.contains("extension/")));
    }
    #[test]
    fn v3_shadow_diagnostics_keep_defaults_and_reject_invalid_biases() {
        let base = DirectionalLight { illuminance: 10500., shadow_maps_enabled: true, ..default() };
        let light = sun_options(base, None, None, None);
        assert!(light.shadow_maps_enabled);
        assert_eq!(light.illuminance, 10500., "the map's own sun (lighting.ron)");
        assert_eq!(light.shadow_depth_bias, DirectionalLight::DEFAULT_SHADOW_DEPTH_BIAS);
        assert_eq!(light.shadow_normal_bias, DirectionalLight::DEFAULT_SHADOW_NORMAL_BIAS);
        let off = sun_options(base, Some("off"), Some("0.08"), Some("0"));
        assert!(!off.shadow_maps_enabled);
        assert_eq!((off.shadow_depth_bias, off.shadow_normal_bias), (0.08, 0.));
        assert_eq!(sun_options(base, None, Some("NaN"), Some("-1")).shadow_normal_bias, light.shadow_normal_bias);
    }
}
