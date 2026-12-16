//! The lamps of a map's data (`lights: [..]` in its dressing, its prefabs or the builder's layer;
//! `vetf_sim::build_mode::scene::LightSpec`): point and spot lights in the scene, for play, capture and the viewer
//! alike. When the layer changes (a live reload), only the lamps whose data changed are replaced.
use crate::AppState;
use crate::build_layer::MapLayer;
use crate::capture::view::design_to_bevy;
use crate::config::CurrentLevel;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_sim::build_mode::scene::{LightKind, LightSpec};

/// A lamp from the map's data, by its id.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct DataLight(pub String);

/// The lamps on screen: id to (the spec it was built from, its entity).
#[derive(Resource, Default)]
struct Spawned {
    level: String,
    lights: HashMap<String, (LightSpec, Entity)>,
}

pub struct LayerLightsPlugin;

impl Plugin for LayerLightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Spawned>()
            .add_systems(OnEnter(AppState::InGame), |mut s: ResMut<Spawned>| *s = Spawned::default())
            .add_systems(Update, sync.run_if(in_state(AppState::InGame)));
    }
}

/// Every enabled lamp of the layer's documents (the dressing, then the builder's file), for the match `mode`.
pub fn lamps(layer: &MapLayer, mode: Option<&str>) -> Vec<LightSpec> {
    [layer.base.as_ref(), layer.doc.as_ref()]
        .into_iter()
        .flatten()
        .flat_map(|d| d.lights.iter())
        .filter(|l| l.enabled && (l.mode == "all" || mode.is_none_or(|m| m == l.mode)))
        .cloned()
        .collect()
}

/// The light's components (Bevy frame).
pub fn bundle(l: &LightSpec) -> (Transform, Option<PointLight>, Option<SpotLight>) {
    let c = l.rgb();
    let color = Color::linear_rgb(c[0] as f32, c[1] as f32, c[2] as f32);
    let at = design_to_bevy(Vec3::new(l.position[0] as f32, l.position[1] as f32, l.position[2] as f32));
    match l.kind {
        LightKind::Point => (
            Transform::from_translation(at),
            Some(PointLight {
                color,
                intensity: l.intensity as f32,
                range: l.range_m as f32,
                shadow_maps_enabled: l.shadows,
                ..default()
            }),
            None,
        ),
        LightKind::Spot => {
            let f = vetf_sim::build_mode::scene::facing(l.yaw_deg, l.pitch_deg);
            let dir = design_to_bevy(Vec3::new(f[0] as f32, f[1] as f32, f[2] as f32));
            let t = Transform::from_translation(at).looking_to(dir, if dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y });
            let half = (l.angle_deg as f32 * 0.5).to_radians();
            (
                t,
                None,
                Some(SpotLight {
                    color,
                    intensity: l.intensity as f32,
                    range: l.range_m as f32,
                    outer_angle: half,
                    inner_angle: half * 0.8,
                    shadow_maps_enabled: l.shadows,
                    ..default()
                }),
            )
        }
    }
}

fn sync(
    mut commands: Commands,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<MapLayer>>,
    mut spawned: ResMut<Spawned>,
) {
    let (Some(level), Some(layer)) = (level, layer) else { return };
    if layer.level != level.0.name {
        return;
    }
    if !layer.is_changed() && spawned.level == level.0.name {
        return;
    }
    spawned.level = level.0.name.clone();
    let want: HashMap<String, LightSpec> = lamps(&layer, None).into_iter().map(|l| (l.id.clone(), l)).collect();
    // gone or changed
    let stale: Vec<String> =
        spawned.lights.iter().filter(|(id, (spec, _))| want.get(*id) != Some(spec)).map(|(id, _)| id.clone()).collect();
    for id in stale {
        if let Some((_, e)) = spawned.lights.remove(&id) {
            commands.entity(e).try_despawn();
        }
    }
    for (id, spec) in want {
        if spawned.lights.contains_key(&id) {
            continue;
        }
        let (t, point, spot) = bundle(&spec);
        let mut e = commands.spawn((
            Name::new(format!("Data light {id}")),
            DataLight(id.clone()),
            t,
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(p) = point {
            e.insert(p);
        }
        if let Some(s) = spot {
            e.insert(s);
        }
        spawned.lights.insert(id, (spec, e.id()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_points_where_its_yaw_and_pitch_say() {
        let l: LightSpec = ron::from_str(
            r#"(id: "s", kind: "spot", position: (0, 0, 5), yaw_deg: 90, pitch_deg: -90, angle_deg: 60, intensity: 1000)"#,
        )
        .unwrap();
        let (t, point, spot) = bundle(&l);
        assert!(point.is_none() && spot.is_some());
        // straight down: Bevy -Y
        assert!(t.forward().as_vec3().distance(Vec3::NEG_Y) < 1e-3, "{:?}", t.forward());
        assert!((t.translation - Vec3::new(0.0, 5.0, 0.0)).length() < 1e-6);
        // yaw 0 is design east (Bevy +X); 90 is north (Bevy -Z)
        let at = |yaw: f64| {
            let l: LightSpec =
                ron::from_str(&format!("(id: \"e\", kind: \"spot\", position: (0, 0, 2), yaw_deg: {yaw})")).unwrap();
            bundle(&l).0.forward().as_vec3()
        };
        assert!(at(0.0).distance(Vec3::X) < 1e-3, "{}", at(0.0));
        assert!(at(90.0).distance(Vec3::NEG_Z) < 1e-3, "{}", at(90.0));
    }
}
