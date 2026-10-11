//! Interior light: a covered space (the ShowhomeFull basement parking) gets a dimmer ambient light and its own fog
//! while the view camera is inside it (`game/assets/data/interiors.ron`, DESIGN_DELTAS 42).
//!
//! The outdoor sky light is one `GlobalAmbientLight`. It lights every surface alike, covered or not, and nothing
//! occludes it yet (no baked AO, lightmaps or probes). So a basement looked as bright and flat as the lawn, and the
//! outdoor haze hung in it. While the camera is inside an interior volume, it gets its own [`AmbientLight`]: a camera
//! component that overrides the global light for that view, at a fraction of the outdoor light. Its fog also moves
//! out and darkens. Near the volume's openings it blends back to the outdoor light over a few metres, and every
//! change eases in over a fraction of a second.
//!
//! The light follows the camera, not the surfaces. Looking out of the basement, the lawn outside gets the same reduced
//! ambient (plus its full sun), which reads like eyes adjusted to the dark. The sun is left alone: a directional
//! light has no per-view intensity, and the deck's shadow keeps it out once the shadow cascades reach the whole
//! garage (`interiors.ron` `sun_shadows`, applied in `video.rs`).
//!
//! **Composition with other lighting writers.** This runs in `PostUpdate` ([`InteriorSystems`]), after every
//! `Update` system. It never writes `GlobalAmbientLight`; it reads it every frame and scales it, so a system that
//! rewrites the global light (a time of day, a map's lighting data) still drives the interior. The camera's
//! `DistanceFog` is shared: whatever fog another system last wrote there is taken as the outdoor fog (it is noticed by
//! its change tick), and the interior look goes on top of it until the camera leaves. A writer should therefore
//! compute the fog from its own data, never from the camera's current fog (which may hold the interior look).

use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use crate::showhome_v3::CurrentV3Preview;
use bevy::ecs::change_detection::Tick;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use serde::Deserialize;
use std::collections::BTreeMap;

pub struct InteriorPlugin;

impl Plugin for InteriorPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<InteriorData>() {
            app.insert_resource(InteriorData::load());
        }
        app.init_resource::<ActiveInteriors>().add_systems(
            PostUpdate,
            (select_interiors, light_interiors).chain().in_set(InteriorSystems).after(TransformSystems::Propagate),
        );
    }
}

/// The interior light's systems (`PostUpdate`, after transform propagation). Another writer of the camera's fog
/// or the global ambient that runs in `PostUpdate` goes `.before(InteriorSystems)`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InteriorSystems;

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/interiors.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct InteriorData {
    /// The ease's time constant in seconds (0: changes show at once).
    pub fade_s: f32,
    /// The sun's shadow cascades on a map that `maps` does not list, or that lists none.
    pub sun_shadows: SunShadows,
    /// By map id (see [`map_key`]).
    pub maps: BTreeMap<String, MapLighting>,
}

/// One map's entry.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapLighting {
    #[serde(default)]
    pub sun_shadows: Option<SunShadows>,
    #[serde(default)]
    pub volumes: Vec<InteriorVolume>,
}

/// The sun's shadow cascades, per SHADOWS level (LOW, MEDIUM, HIGH).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SunShadows {
    /// Where the cascades end, in metres from the camera. Past it, everything is sunlit.
    pub max_distance_m: [f32; 3],
    /// Where the first cascade ends (ignored with a single cascade).
    pub first_cascade_far_m: [f32; 3],
}

/// A covered space: a box in the map's design frame (x east, y north, z up, metres), less its openings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct InteriorVolume {
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The distance over which the outdoor light comes back toward an opening.
    pub blend_m: f32,
    /// The same, in from the box's own faces. Use 0 where walls and slabs bound the box, which the camera cannot cross.
    #[serde(default)]
    pub edge_blend_m: f32,
    #[serde(default)]
    pub openings: Vec<Opening>,
    /// Inside, the ambient light is this fraction of the outdoor ambient.
    pub ambient: f32,
    /// The ambient light's colour inside (sRGB). None keeps the outdoor colour.
    #[serde(default)]
    pub ambient_srgb: Option<[f32; 3]>,
    /// The linear fog's start and end inside, in metres. Neither ever comes closer than outdoors.
    pub fog_start_m: f32,
    pub fog_end_m: f32,
    /// The fog colour's brightness inside, as a factor.
    pub fog_brightness: f32,
}

/// Where a volume is open to the outdoors: a box in the same frame. Inside it the light is outdoor light.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Opening {
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The blend distance from this opening, if not the volume's `blend_m`.
    #[serde(default)]
    pub blend_m: Option<f32>,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/interiors.ron");

impl InteriorData {
    /// The copy compiled into the binary.
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("game/assets/data/interiors.ron is valid")
    }

    /// The data folder's copy (tunable without a rebuild), else the built-in one.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("interiors.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// A map's entry, by its level name.
    pub fn map(&self, level: &str) -> Option<&MapLighting> {
        self.maps.get(&map_key(level))
    }

    /// The sun's shadow cascades on a map, by its level name.
    pub fn sun_shadows(&self, level: &str) -> SunShadows {
        self.map(level).and_then(|m| m.sun_shadows).unwrap_or(self.sun_shadows)
    }
}

/// The key a map's level name goes by in `interiors.ron`: the canonical id for a Showhome v3 map (whichever of its
/// names was picked), else the name in lower case.
pub fn map_key(level: &str) -> String {
    vetf_sim::maps::showhome_v3::canonical_id(level).map_or_else(|| level.trim().to_ascii_lowercase(), str::to_owned)
}

// ---------------------------------------------------------------------------------------------- maths

/// A Bevy world point in a map's design frame (x east, y north, z up). This inverts
/// `vetf_sim::build_mode::collision::design_to_bevy`, where Bevy = (x, z, -y) about the design origin.
pub fn bevy_to_design(p: Vec3, origin: [f64; 3]) -> Vec3 {
    Vec3::new((p.x as f64 + origin[0]) as f32, (origin[1] - p.z as f64) as f32, (p.y as f64 + origin[2]) as f32)
}

/// 3t² - 2t³ on 0..1, clamped.
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a point is from a box (0 on or in it).
pub fn box_distance(p: Vec3, min: Vec3, max: Vec3) -> f32 {
    (min - p).max(p - max).max(Vec3::ZERO).length()
}

fn in_box(p: Vec3, min: Vec3, max: Vec3) -> bool {
    p.cmpge(min).all() && p.cmple(max).all()
}

/// 0 at distance 0, 1 from `over` on, smooth in between. A zero `over` is a hard edge.
fn ramp(distance: f32, over: f32) -> f32 {
    if over > 0.0 {
        smoothstep(distance / over)
    } else if distance > 0.0 {
        1.0
    } else {
        0.0
    }
}

impl InteriorVolume {
    /// How much of the interior light applies at a design-frame point. It is 0 outside the box or in an opening,
    /// and rises to 1 at `blend_m` from the nearest opening (and at `edge_blend_m` in from the box's faces).
    pub fn weight_at(&self, p: Vec3) -> f32 {
        let (min, max) = (Vec3::from(self.min), Vec3::from(self.max));
        if !in_box(p, min, max) {
            return 0.0;
        }
        let mut w = 1.0f32;
        if self.edge_blend_m > 0.0 {
            w = w.min(ramp((p - min).min(max - p).min_element(), self.edge_blend_m));
        }
        for o in &self.openings {
            let d = box_distance(p, Vec3::from(o.min), Vec3::from(o.max));
            w = w.min(ramp(d, o.blend_m.unwrap_or(self.blend_m)));
        }
        w
    }
}

/// One frame of the ease from `current` toward `target`: exponential, with the time constant `fade_s` (0 or less:
/// straight there). It lands exactly on the target once within 0.001, so a settled view stops changing.
pub fn ease(current: f32, target: f32, dt: f32, fade_s: f32) -> f32 {
    if fade_s <= 0.0 || !current.is_finite() {
        return target;
    }
    let next = current + (target - current) * (1.0 - (-dt.max(0.0) / fade_s).exp());
    if (next - target).abs() < 1e-3 { target } else { next }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The camera's ambient light at interior weight `w` (0 outdoors, 1 deep inside): the outdoor (global) light,
/// scaled toward the volume's fraction and tinted toward its colour.
pub fn interior_ambient(outdoor: &GlobalAmbientLight, v: &InteriorVolume, w: f32) -> AmbientLight {
    let w = w.clamp(0.0, 1.0);
    let color = match v.ambient_srgb {
        Some([r, g, b]) => {
            let (a, b) = (outdoor.color.to_linear(), Color::srgb(r, g, b).to_linear());
            Color::LinearRgba(LinearRgba::new(
                lerp(a.red, b.red, w),
                lerp(a.green, b.green, w),
                lerp(a.blue, b.blue, w),
                a.alpha,
            ))
        }
        None => outdoor.color,
    };
    AmbientLight {
        color,
        brightness: outdoor.brightness * lerp(1.0, v.ambient.max(0.0), w),
        affects_lightmapped_meshes: outdoor.affects_lightmapped_meshes,
    }
}

/// The camera's fog at interior weight `w`: the outdoor fog, with a linear fog's start and end moved out toward
/// the volume's (never closer than outdoors) and the colour dimmed toward its brightness.
pub fn interior_fog(outdoor: &DistanceFog, v: &InteriorVolume, w: f32) -> DistanceFog {
    let w = w.clamp(0.0, 1.0);
    let mut fog = outdoor.clone();
    if let FogFalloff::Linear { start, end } = &mut fog.falloff {
        let (to_start, to_end) = (v.fog_start_m.max(*start), v.fog_end_m.max(*end));
        (*start, *end) = (lerp(*start, to_start, w), lerp(*end, to_end.max(to_start + 1.0), w));
    }
    let dim = lerp(1.0, v.fog_brightness.max(0.0), w);
    let c = outdoor.color.to_linear();
    fog.color = Color::LinearRgba(LinearRgba::new(c.red * dim, c.green * dim, c.blue * dim, c.alpha));
    fog
}

// ---------------------------------------------------------------------------------------------- systems

/// The current map's interior volumes and its design origin.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ActiveInteriors {
    pub map: String,
    pub origin: [f64; 3],
    pub volumes: Vec<InteriorVolume>,
}

/// The view camera's interior state.
#[derive(Component, Debug, Default)]
pub struct InteriorView {
    /// The map these weights are for.
    map: String,
    /// Each volume's eased weight, or empty until the first frame on a map (which starts at the target).
    weights: Vec<f32>,
    /// Whether this camera's `AmbientLight` is ours (so only ours is ever removed).
    owns_ambient: bool,
    /// The outdoor fog: the camera's fog as some other system last wrote it.
    fog_base: Option<DistanceFog>,
    /// The fog's change tick as we last left it (our write, or the outdoor fog we took).
    fog_seen: Option<Tick>,
    /// The (volume, weight) the fog was last computed for (`None`: outdoors).
    fog_applied: Option<Option<(usize, f32)>>,
}

/// The current map's volumes, from `interiors.ron` and the map's design origin (Showhome v3 maps carry one).
fn select_interiors(
    level: Option<Res<CurrentLevel>>,
    preview: Option<Res<CurrentV3Preview>>,
    data: Res<InteriorData>,
    mut active: ResMut<ActiveInteriors>,
) {
    let Some(level) = level else { return };
    let key = map_key(&level.name);
    let origin = preview.map_or([0.0; 3], |p| p.0.origin);
    if active.map == key && active.origin == origin {
        return;
    }
    let volumes = data.map(&key).map(|m| m.volumes.clone()).unwrap_or_default();
    for v in &volumes {
        info!("interior light on {key}: '{}' ({} openings, ambient x{})", v.name, v.openings.len(), v.ambient);
    }
    *active = ActiveInteriors { map: key, origin, volumes };
}

/// Puts the interior look on the view camera while it is inside a volume, and takes it off outside.
#[allow(clippy::type_complexity)]
fn light_interiors(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<InteriorData>,
    active: Res<ActiveInteriors>,
    global: Option<Res<GlobalAmbientLight>>,
    mut cameras: Query<
        (Entity, &GlobalTransform, Option<&mut InteriorView>, Option<&mut DistanceFog>, Option<&mut AmbientLight>),
        With<ViewCamera>,
    >,
) {
    let outdoor = global.as_deref().cloned().unwrap_or_default();
    let dt = time.delta_secs();
    for (entity, transform, view, fog, ambient) in &mut cameras {
        let Some(mut view) = view else {
            commands.entity(entity).insert(InteriorView::default());
            continue;
        };
        let view = &mut *view;
        let p = bevy_to_design(transform.translation(), active.origin);
        let fresh = view.map != active.map || view.weights.len() != active.volumes.len();
        if fresh {
            view.map.clone_from(&active.map);
            view.weights = vec![0.0; active.volumes.len()];
        }
        for (w, v) in view.weights.iter_mut().zip(&active.volumes) {
            let target = v.weight_at(p);
            *w = if fresh { target } else { ease(*w, target, dt, data.fade_s) };
        }
        let best =
            view.weights.iter().copied().enumerate().filter(|(_, w)| *w > 0.0).max_by(|a, b| a.1.total_cmp(&b.1));

        match (best, ambient) {
            (Some((i, w)), Some(mut light)) => {
                *light = interior_ambient(&outdoor, &active.volumes[i], w);
                view.owns_ambient = true;
            }
            (Some((i, w)), None) => {
                commands.entity(entity).insert(interior_ambient(&outdoor, &active.volumes[i], w));
                view.owns_ambient = true;
            }
            (None, Some(_)) if view.owns_ambient => {
                commands.entity(entity).remove::<AmbientLight>();
                view.owns_ambient = false;
            }
            (None, _) => {}
        }

        let Some(mut fog) = fog else { continue };
        if view.fog_seen != Some(fog.last_changed()) || view.fog_base.is_none() {
            // Someone else wrote it: that is the outdoor fog now.
            view.fog_base = Some((*fog).clone());
            view.fog_seen = Some(fog.last_changed());
            view.fog_applied = Some(None);
        }
        if view.fog_applied == Some(best) {
            continue;
        }
        let Some(base) = view.fog_base.as_ref() else { continue };
        *fog = match best {
            Some((i, w)) => interior_fog(base, &active.volumes[i], w),
            None => base.clone(),
        };
        view.fog_seen = Some(fog.last_changed());
        view.fog_applied = Some(best);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basement() -> InteriorVolume {
        let data = InteriorData::embedded();
        data.map("ShowhomeFull").expect("ShowhomeFull is listed").volumes[0].clone()
    }

    #[test]
    fn interior_data_loads_with_the_basement_from_the_report() {
        let data = InteriorData::embedded();
        assert_eq!(InteriorData::load(), data, "the data folder's copy is the built-in one");
        assert!(data.fade_s > 0.0 && data.fade_s < 1.0);
        let v = basement();
        assert_eq!((v.min, v.max), ([339.0, 744.0, -3.48], [451.0, 896.0, 0.0]));
        assert!((0.1..=0.15).contains(&v.ambient), "about 0.1-0.15 of the outdoor ambient");
        assert!((2.0..=3.0).contains(&v.blend_m));
        assert!(v.fog_start_m >= 200.0 && v.fog_end_m > v.fog_start_m && v.fog_brightness < 1.0);
        let names: Vec<_> = v.openings.iter().map(|o| o.name.as_str()).collect();
        assert!(names.iter().any(|n| n.contains("foundation")) && names.iter().any(|n| n.contains("ramp")));
        // Every name of the map finds it; a map without interiors has none.
        for name in ["showhome_full", "showhomefull", " ShowhomeFull "] {
            assert_eq!(data.map(name).map(|m| m.volumes.len()), Some(1), "{name}");
        }
        assert!(data.map("showhome_v3").is_some_and(|m| m.volumes.is_empty()));
        assert!(data.map("range").is_none());
    }

    #[test]
    fn interior_volume_is_inside_only_within_its_box() {
        let v = basement();
        // The central lane, 20 m in, at standing eye height above the -3.20 floor.
        assert_eq!(v.weight_at(Vec3::new(384.0, 770.0, -1.6)), 1.0);
        // On the deck above, beside it, and below the floor slab.
        assert_eq!(v.weight_at(Vec3::new(384.0, 770.0, 1.6)), 0.0);
        assert_eq!(v.weight_at(Vec3::new(330.0, 770.0, -1.6)), 0.0);
        assert_eq!(v.weight_at(Vec3::new(384.0, 770.0, -3.6)), 0.0);
        // The faces are walls: no blend in from them.
        assert_eq!(v.weight_at(Vec3::new(339.4, 770.0, -1.6)), 1.0);
        // An edge blend, where asked for, fades in from the faces (the nearest one: here the west wall).
        let soft = InteriorVolume { edge_blend_m: 1.0, openings: vec![], ..v.clone() };
        assert_eq!(soft.weight_at(Vec3::new(339.5, 770.0, -1.6)), 0.5);
        assert_eq!(soft.weight_at(Vec3::new(384.0, 770.0, -1.6)), 1.0);
    }

    #[test]
    fn interior_openings_carve_out_and_blend_back() {
        let v = basement();
        // In the open foundation and on the ramp: outdoor light.
        assert_eq!(v.weight_at(Vec3::new(410.0, 860.0, -1.6)), 0.0);
        assert_eq!(v.weight_at(Vec3::new(447.0, 860.0, -1.0)), 0.0);
        // Walking west out of the foundation under the deck: it eases in over blend_m, smoothly.
        let at = |x: f32| v.weight_at(Vec3::new(x, 860.0, -1.6));
        assert_eq!(at(397.0), 0.0, "the opening's edge");
        assert!((at(397.0 - v.blend_m * 0.5) - 0.5).abs() < 1e-4, "half way in, half the interior light");
        assert_eq!(at(397.0 - v.blend_m), 1.0);
        let mut last = 0.0;
        for i in 0..=50 {
            let w = at(397.0 - v.blend_m * i as f32 / 50.0);
            assert!(w >= last, "rises monotonically");
            last = w;
        }
        // Coming north off the ramp's bottom landing into the garage: the same blend.
        assert_eq!(v.weight_at(Vec3::new(447.0, 873.0, -1.6)), 0.0);
        assert!((v.weight_at(Vec3::new(447.0, 873.0 + v.blend_m * 0.5, -1.6)) - 0.5).abs() < 1e-4);
        // Near two openings, the nearer one decides.
        let two = InteriorVolume {
            openings: vec![
                Opening { name: "a".into(), min: [0.0; 3], max: [1.0; 3], blend_m: None },
                Opening { name: "b".into(), min: [5.0, 0.0, 0.0], max: [6.0, 1.0, 1.0], blend_m: None },
            ],
            min: [-10.0; 3],
            max: [10.0; 3],
            blend_m: 2.5,
            ..v.clone()
        };
        let p = Vec3::new(4.0, 0.5, 0.5);
        assert_eq!(two.weight_at(p), smoothstep(1.0 / 2.5), "1 m from b, 3 m from a");
        // An opening's own blend distance overrides the volume's; zero is a hard edge.
        let mut hard = v.clone();
        hard.openings[0].blend_m = Some(0.0);
        assert_eq!(hard.weight_at(Vec3::new(396.9, 860.0, -1.6)), 1.0);
        assert_eq!(hard.weight_at(Vec3::new(397.0, 860.0, -1.6)), 0.0);
        assert_eq!(box_distance(Vec3::new(3.0, 4.0, 0.5), Vec3::ZERO, Vec3::ONE), 13.0f32.sqrt());
        assert_eq!(box_distance(Vec3::splat(0.5), Vec3::ZERO, Vec3::ONE), 0.0);
    }

    #[test]
    fn interior_design_frame_inverts_the_maps_design_to_bevy() {
        let origin = [330.0, 620.0, 0.0];
        for p in [[339.0, 744.0, -3.48], [451.0, 896.0, 0.0], [410.5, 860.25, -1.6]] {
            let bevy = vetf_sim::build_mode::collision::design_to_bevy(p, origin);
            let back = bevy_to_design(Vec3::from_array(bevy.map(|v| v as f32)), origin);
            assert!(back.abs_diff_eq(Vec3::from_array(p.map(|v| v as f32)), 1e-4), "{p:?} -> {back}");
        }
    }

    #[test]
    fn interior_ease_settles_on_the_target() {
        assert_eq!(ease(0.0, 1.0, 0.016, 0.0), 1.0, "no fade: at once");
        let mut w = 0.0;
        let mut t = 0.0;
        while w < 1.0 && t < 5.0 {
            w = ease(w, 1.0, 1.0 / 60.0, 0.35);
            t += 1.0 / 60.0;
        }
        assert_eq!(w, 1.0, "lands exactly");
        assert!((2.0..3.0).contains(&t), "about 7 time constants to within 0.001: {t}");
        assert!((ease(0.0, 1.0, 0.35, 0.35) - (1.0 - (-1.0f32).exp())).abs() < 1e-6, "63 % after one time constant");
        assert_eq!(ease(f32::NAN, 0.5, 0.016, 0.35), 0.5);
    }

    #[test]
    fn interior_ambient_and_fog_blend_with_the_weight() {
        let v = basement();
        let outdoor = GlobalAmbientLight { color: Color::srgb(0.9, 0.92, 1.0), brightness: 900.0, ..default() };
        let light = interior_ambient(&outdoor, &v, 0.0);
        assert_eq!((light.brightness, light.color.to_linear()), (900.0, outdoor.color.to_linear()));
        let light = interior_ambient(&outdoor, &v, 1.0);
        assert!((light.brightness - 900.0 * v.ambient).abs() < 1e-3);
        let [r, g, b] = v.ambient_srgb.unwrap();
        let (got, want) = (light.color.to_linear(), Color::srgb(r, g, b).to_linear());
        assert!((got.red - want.red).abs() < 1e-5 && (got.blue - want.blue).abs() < 1e-5);
        assert!((interior_ambient(&outdoor, &v, 0.5).brightness - 900.0 * (1.0 + v.ambient) * 0.5).abs() < 1e-3);

        let fog = DistanceFog {
            color: Color::srgb(0.66, 0.76, 0.86),
            falloff: FogFalloff::Linear { start: 80.0, end: 420.0 },
            ..default()
        };
        let linear = |f: &DistanceFog| match f.falloff {
            FogFalloff::Linear { start, end } => (start, end),
            _ => panic!("still linear"),
        };
        assert_eq!(linear(&interior_fog(&fog, &v, 0.0)), (80.0, 420.0));
        assert_eq!(linear(&interior_fog(&fog, &v, 1.0)), (v.fog_start_m, v.fog_end_m));
        let inside = interior_fog(&fog, &v, 1.0).color.to_linear();
        assert!((inside.red - fog.color.to_linear().red * v.fog_brightness).abs() < 1e-5);
        // An outdoor fog already further out than the interior's is never brought closer.
        let far = DistanceFog { falloff: FogFalloff::Linear { start: 500.0, end: 900.0 }, ..fog.clone() };
        assert_eq!(linear(&interior_fog(&far, &v, 1.0)), (500.0, 900.0));
    }

    /// The camera in the app: the interior look goes on inside, and comes off outside. Another system's fog becomes
    /// the outdoor fog, the global ambient light is never written, and an ambient light we did not add is never removed.
    #[test]
    fn interior_light_follows_the_view_camera() {
        let mut data = InteriorData::embedded();
        data.fade_s = 0.0;
        let mut app = App::new();
        app.insert_resource(data)
            .init_resource::<Time>()
            .insert_resource(GlobalAmbientLight { brightness: 900.0, ..default() })
            .insert_resource(ActiveInteriors {
                map: "showhome_full".into(),
                origin: [330.0, 620.0, 0.0],
                volumes: vec![basement()],
            })
            .add_systems(Update, (select_interiors, light_interiors).chain());
        let outdoor_fog = || DistanceFog { falloff: FogFalloff::Linear { start: 80.0, end: 420.0 }, ..default() };
        // Bevy (x - 330, z, 620 - y): design (384, 770, -1.6) is in the central lane.
        let lane = Transform::from_xyz(54.0, -1.6, -150.0);
        let cam = app.world_mut().spawn((ViewCamera, GlobalTransform::from(lane), outdoor_fog())).id();
        let start = |app: &App| match app.world().get::<DistanceFog>(cam).unwrap().falloff {
            FogFalloff::Linear { start, .. } => start,
            _ => unreachable!(),
        };
        app.update(); // adds the state
        app.update();
        let light = app.world().get::<AmbientLight>(cam).expect("an ambient light inside");
        assert!((light.brightness - 900.0 * basement().ambient).abs() < 1e-3);
        assert_eq!(start(&app), basement().fog_start_m);
        assert_eq!(app.world().resource::<GlobalAmbientLight>().brightness, 900.0, "the global light is untouched");
        // Another system rewrites the fog (a lighting writer, the sky): it is the new outdoor fog, with the
        // interior on top.
        app.world_mut().get_mut::<DistanceFog>(cam).unwrap().falloff = FogFalloff::Linear { start: 300.0, end: 800.0 };
        app.update();
        assert_eq!(start(&app), 300.0, "never closer than outdoors");
        // Out on the deck: the outdoor light and the (new) outdoor fog come back.
        *app.world_mut().get_mut::<GlobalTransform>(cam).unwrap() = Transform::from_xyz(54.0, 1.6, -150.0).into();
        app.update();
        app.update();
        assert!(app.world().get::<AmbientLight>(cam).is_none(), "the global light takes over");
        assert_eq!(start(&app), 300.0);
        // An ambient light someone else put on the camera stays.
        app.world_mut().entity_mut(cam).insert(AmbientLight { brightness: 5.0, ..default() });
        app.update();
        assert_eq!(app.world().get::<AmbientLight>(cam).map(|l| l.brightness), Some(5.0));
    }

    /// WERVIK (TEST)'s two open shops are interiors: each shop's ground floor (the map's layout report) is inside its
    /// volume, its back half is all interior light, and the street in front of it is outdoors.
    #[test]
    fn the_wervik_shops_are_interiors() {
        let data = InteriorData::embedded();
        let volumes = &data.map("WERVIK").expect("wervik is listed").volumes;
        let path = crate::config::assets_root().join("maps/wervik/layout.json");
        let layout: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let shops = layout["shops"].as_array().unwrap();
        assert_eq!(volumes.len(), shops.len());
        for (v, shop) in volumes.iter().zip(shops) {
            let r: Vec<f32> = shop["interior"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
            for k in 0..3 {
                assert!(v.min[k] <= r[k] + 0.06 && v.max[k] >= r[k + 3] - 0.06, "{}: axis {k}", v.name);
            }
            let back = Vec3::new(r[0] + 1.0, r[4] - 1.0, 1.7);
            assert_eq!(v.weight_at(back), 1.0, "{}: the back of the shop", v.name);
            assert_eq!(v.weight_at(Vec3::new(back.x, r[1] - 1.5, 1.7)), 0.0, "{}: the street", v.name);
        }
    }

    // --- storage (self-storage, phase B: DESIGN_DELTAS 76) ---
    /// The self-storage block's two floors and goods-in hall and the office are interiors: each box's floor is the
    /// floor the map has there, a standing eye in its middle is all interior light, and the walkway, the loading bay,
    /// an aisle and the yard outside are outdoors.
    #[test]
    fn the_storage_block_and_office_are_interiors() {
        let data = InteriorData::embedded();
        let volumes = &data.map("extraction").expect("extraction is listed").volumes;
        let map = vetf_sim::maps::extraction::load(crate::config::assets_root()).expect("the extraction map loads");
        let floor = |x: f32, y: f32, from: f32| {
            let half = Vec3::new(0.1, 0.0, 0.1);
            let t = map.level.world.trace_box(Vec3::new(x, from, -y), Vec3::new(x, from - 4.0, -y), half);
            assert!(t.hit() && t.walkable, "a floor under ({x}, {y})");
            t.end.y
        };
        let eye = 1.6;
        for (name, x, y, from) in [
            ("ground floor", 1198.0, 830.0, 6.0),
            ("goods-in hall", 1198.0, 811.0, 6.5),
            ("upper floor", 1198.0, 830.0, 9.5),
            ("office", 1130.0, 770.0, 5.5),
        ] {
            let v = volumes.iter().find(|v| v.name.ends_with(name)).unwrap_or_else(|| panic!("{name} is listed"));
            let z = floor(x, y, from);
            assert!((v.min[2] - z).abs() < 0.1, "{}: its floor at {} is the map's {z}", v.name, v.min[2]);
            assert!(v.max[2] > z + eye + 0.5, "{}: a standing eye is inside", v.name);
            assert_eq!(v.weight_at(Vec3::new(x, y, z + eye)), 1.0, "{}: its middle", v.name);
        }
        for (what, p) in [
            ("the walkway", Vec3::new(1188.1, 830.0, 7.1 + eye)),
            ("the loading bay", Vec3::new(1197.0, 800.0, 4.7 + eye)),
            ("an aisle", Vec3::new(1143.0, 830.0, 3.5 + eye)),
            ("the yard by the office", Vec3::new(1140.0, 768.0, 3.5 + eye)),
        ] {
            assert!(volumes.iter().all(|v| v.weight_at(p) == 0.0), "{what} is outdoors");
        }
    }
    // --- end storage ---
}
