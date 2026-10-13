//! Interior light: a covered space (a basement, a shop, a house, a plant building) is lit by its own lamps, not by
//! the sun (`game/assets/data/interiors.ron`; DESIGN_DELTAS 48, DIRECTION_LOG 31).
//!
//! The outdoor sky light is one `GlobalAmbientLight`. It lights every surface alike, covered or not, and nothing
//! occludes it yet (no baked AO, lightmaps or probes). So a basement looked as bright and flat as the lawn, and the
//! outdoor haze hung in it. While the camera is inside an interior volume, it gets its own [`AmbientLight`]: a camera
//! component that overrides the global light for that view, at a fraction of the outdoor light. Its fog also moves
//! out and darkens. Near the volume's openings it blends back to the outdoor light over a few metres, and every
//! change eases in over a fraction of a second.
//!
//! **The sun.** Two things keep direct sun out of a volume:
//! - **Sun occluders** (per surface, exact): unless a volume says `occlude_sun: false` (a house with windows), it
//!   gets a shadow-only shell: a slab under its top face and a wall inside each side face, each `sun_occluders`
//!   thick, with its openings cut out ([`InteriorVolume::occluder_boxes`]). They are boxes on
//!   [`SUN_OCCLUDER_LAYER`]: no camera draws that layer, and the level's sun ([`level_sun`]) is on it, so they
//!   only cast shadows. The art's own deck or ceiling can be a one-sided plane, or a flat surface the kit stops
//!   from casting (the ShowhomeFull deck: DIRECTION_LOG 31), and the sun came straight through it; the shell
//!   closes every such gap whatever the art does. Through an opening (a ramp, a light well, a shop front) the
//!   daylight still falls in, near it.
//! - **The sun's brightness follows the camera** (a guarantee, like the ambient): deep inside a volume the sun is
//!   `sun` times its outdoor illuminance ([`LevelSun`]), blended back near the openings. Looking out of a basement,
//!   the daylight outside reads dimmer, like eyes adjusted to the dark; it is never brighter than outdoors.
//!
//! The light follows the camera, not the surfaces: looking out of the basement, the lawn outside gets the same reduced
//! ambient and sun. The sun's shadow cascades still have to reach the whole space (`interiors.ron` `sun_shadows`,
//! applied in `video.rs`): past them everything is sunlit, occluders or not.
//!
//! **Composition with other lighting writers.** This runs in `PostUpdate` ([`InteriorSystems`]), after every
//! `Update` system. It never writes `GlobalAmbientLight`; it reads it every frame and scales it, so a system that
//! rewrites the global light (a time of day, a map's lighting data) still drives the interior. A volume's `ambient`
//! fraction is of [`InteriorReference`] when the map's lighting sets one (`lighting.rs`: a LIGHTING STYLE with darker
//! outdoor shadows keeps the interiors as tuned), else of the outdoor light; never brighter than outdoors. The camera's
//! `DistanceFog` is shared: whatever fog another system last wrote there is taken as the outdoor fog (it is noticed by
//! its change tick), and the interior look goes on top of it until the camera leaves. A writer should therefore
//! compute the fog from its own data, never from the camera's current fog (which may hold the interior look). The
//! sun's `illuminance` is written here every frame from [`LevelSun::outdoor_lux`]: a system that changes the sun's
//! brightness writes that field, not the light.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use crate::showhome_v3::CurrentV3Preview;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::change_detection::Tick;
use bevy::light::NotShadowReceiver;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub struct InteriorPlugin;

impl Plugin for InteriorPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<InteriorData>() {
            app.insert_resource(InteriorData::load());
        }
        app.init_resource::<ActiveInteriors>().add_systems(
            PostUpdate,
            (select_interiors, place_sun_occluders.run_if(in_state(AppState::InGame)), light_interiors)
                .chain()
                .in_set(InteriorSystems)
                .after(TransformSystems::Propagate),
        );
    }
}

/// The interior light's systems (`PostUpdate`, after transform propagation). Another writer of the camera's fog
/// or the global ambient that runs in `PostUpdate` goes `.before(InteriorSystems)`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InteriorSystems;

/// The render layer of the sun occluders: no camera draws it, and only the level's sun ([`level_sun`]) sees it, so
/// what is on it casts the sun's shadow and is never seen (0 is the world's layer; 7, 26, 27 and 28 are taken).
pub const SUN_OCCLUDER_LAYER: usize = 29;

/// The level's sun and its outdoor brightness. While the view camera is inside an interior volume, the light's
/// `illuminance` is this scaled by the volume's `sun`; outdoors it is this. A system that changes the sun's
/// brightness (a time of day) writes this field.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LevelSun {
    pub outdoor_lux: f32,
}

/// What a level's sun is spawned with besides its light: its outdoor brightness (the light's own) and the render
/// layers that let it see the sun occluders (the world's layer 0 and [`SUN_OCCLUDER_LAYER`]; a light lights a view
/// whose layers it shares, so it still lights every camera on layer 0).
pub fn level_sun(light: &DirectionalLight) -> (LevelSun, RenderLayers) {
    (LevelSun { outdoor_lux: light.illuminance }, RenderLayers::from_layers(&[0, SUN_OCCLUDER_LAYER]))
}

/// A shadow-only box that keeps the sun out of an interior volume ([`InteriorVolume::occluder_boxes`]).
#[derive(Component, Debug)]
pub struct SunOccluder;

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/interiors.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct InteriorData {
    /// The ease's time constant in seconds (0: changes show at once).
    pub fade_s: f32,
    /// The shadow-only shell round a volume that keeps the sun out.
    pub sun_occluders: SunOccluders,
    /// The sun's shadow cascades on a map that `maps` does not list, or that lists none.
    pub sun_shadows: SunShadows,
    /// By map id (see [`map_key`]).
    pub maps: BTreeMap<String, MapLighting>,
}

/// The shadow-only shell of a volume ([`InteriorVolume::occluder_boxes`]).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SunOccluders {
    /// Each slab's and wall's thickness. A closed box this thick casts a clean shadow at every SHADOWS level.
    pub thickness_m: f32,
    /// How far inside the volume's faces the shell starts, so a floor or facade that lies on a face is never in
    /// its own occluder's shadow (shadow acne).
    pub inset_m: f32,
}

/// One map's entry.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapLighting {
    #[serde(default)]
    pub sun_shadows: Option<SunShadows>,
    /// Other maps whose volumes this map has too, in the same design frame (the extraction map's Showhome slot is
    /// ShowhomeFull, whose core is Showhome v3's). Their `sun_shadows` are not taken.
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub volumes: Vec<InteriorVolume>,
    /// Volumes made from the rooms a map's layout report lists ([`LayoutRooms`]).
    #[serde(default)]
    pub layout_rooms: Option<LayoutRooms>,
}

/// The sun's shadow cascades, per SHADOWS level (LOW, MEDIUM, HIGH).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SunShadows {
    /// Where the cascades end, in metres from the camera. Past it, everything is sunlit.
    pub max_distance_m: [f32; 3],
    /// Where the first cascade ends (ignored with a single cascade).
    pub first_cascade_far_m: [f32; 3],
}

/// A covered space: a box in the map's design frame (x east, y north, z up, metres), less its openings. With a
/// `frame`, the box and its openings are in that frame instead (turned about the vertical; z stays the map's).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct InteriorVolume {
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    #[serde(default)]
    pub frame: Option<VolumeFrame>,
    /// The distance over which the outdoor light comes back toward an opening.
    pub blend_m: f32,
    /// The same, in from the box's four side faces (never the floor or the top). Use 0 where walls bound the box,
    /// which the camera cannot cross; a house with doors and windows all round can blend in from every side.
    #[serde(default)]
    pub edge_blend_m: f32,
    #[serde(default)]
    pub openings: Vec<Opening>,
    /// Inside, the ambient light is this fraction of the outdoor ambient.
    pub ambient: f32,
    /// The ambient light's colour inside (sRGB). None keeps the outdoor colour.
    #[serde(default)]
    pub ambient_srgb: Option<[f32; 3]>,
    /// Inside, the sun is this fraction of its outdoor illuminance (1 leaves it alone).
    #[serde(default = "full")]
    pub sun: f32,
    /// Whether a shadow-only shell keeps the sun out ([`InteriorVolume::occluder_boxes`]). Off for a space whose
    /// windows should let the sun in (its own walls and roof then cast the shadow).
    #[serde(default = "yes")]
    pub occlude_sun: bool,
    /// The linear fog's start and end inside, in metres. Neither ever comes closer than outdoors.
    pub fog_start_m: f32,
    pub fog_end_m: f32,
    /// The fog colour's brightness inside, as a factor.
    pub fog_brightness: f32,
}

fn full() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

/// A volume's own frame: its origin in the design frame, and its x axis turned `yaw_deg` from east toward north.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct VolumeFrame {
    pub origin: [f32; 2],
    pub yaw_deg: f32,
}

/// Where a volume is open to the outdoors: a box in the same frame. Inside it the light is outdoor light, and the
/// sun occluders leave it open.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Opening {
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The blend distance from this opening, if not the volume's `blend_m`.
    #[serde(default)]
    pub blend_m: Option<f32>,
}

/// One volume per room in a map's layout report (WERVIK TOWN's open shops): its `shops` list, each with `id`, `room`
/// (four corners in the design frame, the first edge the shop front) and `base` (the floor). The room's box is in
/// its own frame along the front; the front is its opening.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LayoutRooms {
    /// The report, under the assets folder.
    pub layout: String,
    /// The box from the floor up.
    pub height_m: f32,
    /// The opening along the front: this far out and in from the front line, and up to this height over the floor.
    pub front_depth_m: f32,
    pub front_top_m: f32,
    pub blend_m: f32,
    pub ambient: f32,
    #[serde(default)]
    pub ambient_srgb: Option<[f32; 3]>,
    pub sun: f32,
    pub occlude_sun: bool,
    pub fog_start_m: f32,
    pub fog_end_m: f32,
    pub fog_brightness: f32,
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

    /// Every interior volume of a map, by its level name: its own, its layout's rooms, then those of the maps it
    /// includes (each map once).
    pub fn volumes(&self, level: &str) -> Vec<InteriorVolume> {
        let mut out = Vec::new();
        self.collect(&map_key(level), &mut BTreeSet::new(), &mut out);
        out
    }

    fn collect(&self, key: &str, seen: &mut BTreeSet<String>, out: &mut Vec<InteriorVolume>) {
        if !seen.insert(key.to_owned()) {
            return;
        }
        let Some(map) = self.maps.get(key) else { return };
        out.extend(map.volumes.iter().cloned());
        if let Some(rooms) = &map.layout_rooms {
            out.extend(rooms.volumes());
        }
        for other in &map.include {
            self.collect(&map_key(other), seen, out);
        }
    }
}

/// The key a map's level name goes by in `interiors.ron`: the canonical id for a Showhome v3 or Wervik map (whichever
/// of its names was picked), else the name in lower case.
pub fn map_key(level: &str) -> String {
    vetf_sim::maps::showhome_v3::canonical_id(level)
        .or_else(|| vetf_sim::maps::wervik::by_name(level).map(|m| m.id))
        .map_or_else(|| level.trim().to_ascii_lowercase(), str::to_owned)
}

impl LayoutRooms {
    /// The volumes, read from the report (none, with a warning, if it is missing or has no rooms).
    pub fn volumes(&self) -> Vec<InteriorVolume> {
        let path = crate::config::assets_root().join(&self.layout);
        let report = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string()));
        let report = match report {
            Ok(r) => r,
            Err(e) => {
                warn!("interior rooms: {} unreadable ({e})", path.display());
                return Vec::new();
            }
        };
        let rooms = report["shops"].as_array().map(Vec::as_slice).unwrap_or_default();
        rooms.iter().filter_map(|r| self.room(r)).collect()
    }

    fn room(&self, r: &serde_json::Value) -> Option<InteriorVolume> {
        let corners: Vec<Vec2> = r["room"]
            .as_array()?
            .iter()
            .filter_map(|p| Some(Vec2::new(p[0].as_f64()? as f32, p[1].as_f64()? as f32)))
            .collect();
        let base = r["base"].as_f64()? as f32;
        let (a, b) = (*corners.first()?, *corners.get(1)?);
        let u = (b - a).try_normalize()?;
        let v = u.perp();
        let local: Vec<Vec2> = corners.iter().map(|&p| Vec2::new((p - a).dot(u), (p - a).dot(v))).collect();
        let lo = local.iter().copied().reduce(Vec2::min)?;
        let hi = local.iter().copied().reduce(Vec2::max)?;
        let (d, top) = (self.front_depth_m, base + self.front_top_m);
        Some(InteriorVolume {
            name: format!("shop {}", r["id"].as_str().unwrap_or("?")),
            min: [lo.x, lo.y, base],
            max: [hi.x, hi.y, base + self.height_m],
            frame: Some(VolumeFrame { origin: a.to_array(), yaw_deg: u.y.atan2(u.x).to_degrees() }),
            blend_m: self.blend_m,
            edge_blend_m: 0.0,
            // the front line is the frame's x axis (y 0)
            openings: vec![Opening {
                name: "shop front".into(),
                min: [lo.x - 0.3, -d, base - 0.5],
                max: [hi.x + 0.3, d, top],
                blend_m: None,
            }],
            ambient: self.ambient,
            ambient_srgb: self.ambient_srgb,
            sun: self.sun,
            occlude_sun: self.occlude_sun,
            fog_start_m: self.fog_start_m,
            fog_end_m: self.fog_end_m,
            fog_brightness: self.fog_brightness,
        })
    }
}

// ---------------------------------------------------------------------------------------------- maths

/// A Bevy world point in a map's design frame (x east, y north, z up). This inverts
/// `vetf_sim::build_mode::collision::design_to_bevy`, where Bevy = (x, z, -y) about the design origin.
pub fn bevy_to_design(p: Vec3, origin: [f64; 3]) -> Vec3 {
    Vec3::new((p.x as f64 + origin[0]) as f32, (origin[1] - p.z as f64) as f32, (p.y as f64 + origin[2]) as f32)
}

/// A design-frame point in Bevy's world frame (`design_to_bevy`).
pub fn design_to_bevy(p: Vec3, origin: [f64; 3]) -> Vec3 {
    Vec3::new((p.x as f64 - origin[0]) as f32, (p.z as f64 - origin[2]) as f32, (origin[1] - p.y as f64) as f32)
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

/// `b` less `cut`: up to six boxes that do not overlap, which together cover what of `b` lies outside `cut`.
pub fn subtract_box(b: (Vec3, Vec3), cut: (Vec3, Vec3)) -> Vec<(Vec3, Vec3)> {
    let (mut lo, mut hi) = b;
    if cut.0.cmpge(hi).any() || cut.1.cmple(lo).any() {
        return vec![b];
    }
    let mut out = Vec::new();
    for axis in 0..3 {
        if lo[axis] < cut.0[axis] {
            let mut piece_hi = hi;
            piece_hi[axis] = cut.0[axis];
            out.push((lo, piece_hi));
            lo[axis] = cut.0[axis];
        }
        if hi[axis] > cut.1[axis] {
            let mut piece_lo = lo;
            piece_lo[axis] = cut.1[axis];
            out.push((piece_lo, hi));
            hi[axis] = cut.1[axis];
        }
    }
    out
}

impl VolumeFrame {
    fn axes(&self) -> (Vec2, Vec2) {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        (Vec2::new(c, s), Vec2::new(-s, c))
    }
}

impl InteriorVolume {
    /// A design-frame point in the volume's own frame.
    pub fn to_local(&self, p: Vec3) -> Vec3 {
        let Some(f) = self.frame else { return p };
        let (u, v) = f.axes();
        let d = p.truncate() - Vec2::from(f.origin);
        Vec3::new(d.dot(u), d.dot(v), p.z)
    }

    /// A point in the volume's own frame, in the design frame.
    pub fn to_design(&self, p: Vec3) -> Vec3 {
        let Some(f) = self.frame else { return p };
        let (u, v) = f.axes();
        (Vec2::from(f.origin) + u * p.x + v * p.y).extend(p.z)
    }

    /// The yaw of the volume's frame in radians (0 without one).
    pub fn yaw(&self) -> f32 {
        self.frame.map_or(0.0, |f| f.yaw_deg.to_radians())
    }

    /// How much of the interior light applies at a design-frame point. It is 0 outside the box or in an opening,
    /// and rises to 1 at `blend_m` from the nearest opening (and at `edge_blend_m` in from the box's side faces).
    pub fn weight_at(&self, p: Vec3) -> f32 {
        let p = self.to_local(p);
        let (min, max) = (Vec3::from(self.min), Vec3::from(self.max));
        if !in_box(p, min, max) {
            return 0.0;
        }
        let mut w = 1.0f32;
        if self.edge_blend_m > 0.0 {
            let d = (p - min).min(max - p);
            w = w.min(ramp(d.x.min(d.y), self.edge_blend_m));
        }
        for o in &self.openings {
            let d = box_distance(p, Vec3::from(o.min), Vec3::from(o.max));
            w = w.min(ramp(d, o.blend_m.unwrap_or(self.blend_m)));
        }
        w
    }

    /// The shadow-only shell that keeps the sun out, as boxes in the volume's own frame: a slab under the top face
    /// and a wall inside each of the four side faces, `thickness_m` thick and `inset_m` in from the faces, less the
    /// openings. None when `occlude_sun` is off. Every sun ray into the box crosses the shell (the sun never shines
    /// from below) unless it comes in through an opening.
    pub fn occluder_boxes(&self, o: &SunOccluders) -> Vec<(Vec3, Vec3)> {
        if !self.occlude_sun {
            return Vec::new();
        }
        let (min, max) = (Vec3::from(self.min), Vec3::from(self.max));
        let inset = o.inset_m.max(0.0);
        let lo = Vec3::new(min.x + inset, min.y + inset, min.z);
        let hi = Vec3::new(max.x - inset, max.y - inset, max.z - inset);
        if (hi - lo).min_element() <= 0.0 {
            return Vec::new();
        }
        let t = Vec3::splat(o.thickness_m.max(0.01)).min((hi - lo) * 0.5);
        let panels = [
            (Vec3::new(lo.x, lo.y, hi.z - t.z), hi),
            (lo, Vec3::new(lo.x + t.x, hi.y, hi.z)),
            (Vec3::new(hi.x - t.x, lo.y, lo.z), hi),
            (lo, Vec3::new(hi.x, lo.y + t.y, hi.z)),
            (Vec3::new(lo.x, hi.y - t.y, lo.z), hi),
        ];
        let mut out = Vec::new();
        for panel in panels {
            let mut pieces = vec![panel];
            for cut in &self.openings {
                let cut = (Vec3::from(cut.min), Vec3::from(cut.max));
                pieces = pieces.into_iter().flat_map(|b| subtract_box(b, cut)).collect();
            }
            out.extend(pieces.into_iter().filter(|(a, b)| (*b - *a).min_element() > 0.005));
        }
        out
    }

    /// Where an occluder box (in the volume's frame) goes in Bevy's world: a unit cube scaled to it.
    pub fn occluder_transform(&self, b: (Vec3, Vec3), origin: [f64; 3]) -> Transform {
        let (centre, size) = ((b.0 + b.1) * 0.5, b.1 - b.0);
        Transform::from_translation(design_to_bevy(self.to_design(centre), origin))
            .with_rotation(Quat::from_rotation_y(self.yaw()))
            .with_scale(Vec3::new(size.x, size.z, size.y))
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

/// The sky light (cd/m²) a covered space's `ambient` fraction is taken of, when the map's lighting says
/// (`lighting.rs`): a lighting style with darker outdoor shadows (a lower outdoor ambient) leaves the interiors lit
/// as they were tuned. None: the outdoor ambient itself.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct InteriorReference {
    pub ambient_brightness: Option<f32>,
}

/// The camera's ambient light at interior weight `w` (0 outdoors, 1 deep inside): the outdoor (global) light,
/// going toward the volume's fraction of the `reference` sky light (never brighter than outdoors) and tinted toward
/// its colour.
pub fn interior_ambient(outdoor: &GlobalAmbientLight, reference: f32, v: &InteriorVolume, w: f32) -> AmbientLight {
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
    let inside = (reference * v.ambient.max(0.0)).min(outdoor.brightness);
    AmbientLight {
        color,
        brightness: lerp(outdoor.brightness, inside, w),
        affects_lightmapped_meshes: outdoor.affects_lightmapped_meshes,
    }
}

/// The sun's illuminance at interior weight `w`: the outdoor illuminance, scaled toward the volume's `sun`.
pub fn interior_sun(outdoor_lux: f32, v: &InteriorVolume, w: f32) -> f32 {
    outdoor_lux * lerp(1.0, v.sun.clamp(0.0, 1.0), w.clamp(0.0, 1.0))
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

/// The current map's volumes, from `interiors.ron` and the map's design origin (Showhome v3 and Wervik maps carry
/// one).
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
    let volumes = data.volumes(&key);
    if !volumes.is_empty() {
        let shut = volumes.iter().filter(|v| v.occlude_sun).count();
        info!("interior light on {key}: {} volumes, {shut} of them shut to the sun", volumes.len());
    }
    *active = ActiveInteriors { map: key, origin, volumes };
}

/// Spawns the current map's sun occluders ([`InteriorVolume::occluder_boxes`]), and again whenever the map changes
/// or they are gone (they go with the match).
fn place_sun_occluders(
    mut commands: Commands,
    data: Res<InteriorData>,
    active: Res<ActiveInteriors>,
    existing: Query<Entity, With<SunOccluder>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut placed: Local<Option<(String, [f64; 3], usize)>>,
) {
    let count = existing.iter().count();
    if placed.as_ref().is_some_and(|(map, origin, n)| *map == active.map && *origin == active.origin && *n == count) {
        return;
    }
    for e in &existing {
        commands.entity(e).despawn();
    }
    let boxes: Vec<(&InteriorVolume, (Vec3, Vec3))> = active
        .volumes
        .iter()
        .flat_map(|v| v.occluder_boxes(&data.sun_occluders).into_iter().map(move |b| (v, b)))
        .collect();
    *placed = Some((active.map.clone(), active.origin, boxes.len()));
    if boxes.is_empty() {
        return;
    }
    let mesh = meshes.add(Cuboid::from_size(Vec3::ONE));
    // never drawn by a camera: only its depth in the sun's shadow maps counts
    let material = materials.add(StandardMaterial { base_color: Color::BLACK, unlit: true, ..default() });
    for (v, b) in &boxes {
        let transform = v.occluder_transform(*b, active.origin);
        commands.spawn((
            Name::new(format!("sun occluder: {}", v.name)),
            SunOccluder,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            transform,
            GlobalTransform::from(transform),
            RenderLayers::layer(SUN_OCCLUDER_LAYER),
            NotShadowReceiver,
            DespawnOnExit(AppState::InGame),
        ));
    }
    info!("sun occluders on {}: {} boxes", active.map, boxes.len());
}

/// Puts the interior look on the view camera while it is inside a volume, and takes it off outside; dims the
/// level's sun to match.
#[allow(clippy::type_complexity)]
fn light_interiors(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<InteriorData>,
    active: Res<ActiveInteriors>,
    global: Option<Res<GlobalAmbientLight>>,
    reference: Option<Res<InteriorReference>>,
    mut cameras: Query<
        (Entity, &GlobalTransform, Option<&mut InteriorView>, Option<&mut DistanceFog>, Option<&mut AmbientLight>),
        With<ViewCamera>,
    >,
    mut suns: Query<(&LevelSun, &mut DirectionalLight)>,
) {
    let outdoor = global.as_deref().cloned().unwrap_or_default();
    let reference = reference.and_then(|r| r.ambient_brightness).unwrap_or(outdoor.brightness);
    let dt = time.delta_secs();
    let mut sun_inside: Option<(usize, f32)> = None;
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
        sun_inside = sun_inside.or(best);

        match (best, ambient) {
            (Some((i, w)), Some(mut light)) => {
                *light = interior_ambient(&outdoor, reference, &active.volumes[i], w);
                view.owns_ambient = true;
            }
            (Some((i, w)), None) => {
                commands.entity(entity).insert(interior_ambient(&outdoor, reference, &active.volumes[i], w));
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
    // The sun is one light for every view: the (first) view camera's volume decides.
    for (sun, mut light) in &mut suns {
        let lux = match sun_inside {
            Some((i, w)) => interior_sun(sun.outdoor_lux, &active.volumes[i], w),
            None => sun.outdoor_lux,
        };
        if (light.illuminance - lux).abs() > 1e-3 {
            light.illuminance = lux;
        }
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
        assert_eq!(v.name, "basement parking");
        assert_eq!((v.min, v.max), ([339.0, 744.0, -3.48], [451.0, 896.0, 0.0]));
        assert!((0.1..=0.15).contains(&v.ambient), "about 0.1-0.15 of the outdoor ambient");
        assert!((2.0..=3.0).contains(&v.blend_m));
        assert!(v.fog_start_m >= 200.0 && v.fog_end_m > v.fog_start_m && v.fog_brightness < 1.0);
        let names: Vec<_> = v.openings.iter().map(|o| o.name.as_str()).collect();
        assert!(names.iter().any(|n| n.contains("foundation")) && names.iter().any(|n| n.contains("ramp")));
        // Every name of the map finds it; a map without interiors has none.
        for name in ["showhome_full", "showhomefull", " ShowhomeFull "] {
            assert_eq!(data.map(name).map(|m| m.volumes[0].name.as_str()), Some("basement parking"), "{name}");
        }
        assert!(data.map("range").is_none() && data.volumes("range").is_empty());
        // Every volume is a sane box with its look in range.
        for map in data.maps.keys() {
            for v in data.volumes(map) {
                assert!((0..3).all(|k| v.min[k] < v.max[k]), "{map}: {} is a box", v.name);
                assert!((0.0..=1.0).contains(&v.ambient) && (0.0..=1.0).contains(&v.sun), "{map}: {}", v.name);
                assert!(v.blend_m > 0.0 && v.fog_end_m > v.fog_start_m, "{map}: {}", v.name);
                for o in &v.openings {
                    assert!((0..3).all(|k| o.min[k] < o.max[k]), "{map}: {} / {}", v.name, o.name);
                }
            }
        }
    }

    /// The Showhome maps share one design frame: the core's houses are in ShowhomeFull too, and the extraction map
    /// (ShowhomeFull in its Showhome slot) has the basement, the houses and its own spaces. Each map comes in once.
    #[test]
    fn interior_maps_include_the_maps_they_hold() {
        let data = InteriorData::embedded();
        let names = |level: &str| data.volumes(level).into_iter().map(|v| v.name).collect::<Vec<_>>();
        let (core, full, extraction) = (names("showhome_v3"), names("ShowhomeFull"), names("extraction"));
        assert!(!core.is_empty() && core.iter().all(|n| full.contains(n)), "the core's houses are in the full map");
        assert!(full.iter().all(|n| extraction.contains(n)), "the full map's volumes are in the extraction map");
        assert!(extraction.iter().any(|n| n.starts_with("self-storage")), "and its own");
        let unique: BTreeSet<_> = extraction.iter().collect();
        assert_eq!(unique.len(), extraction.len(), "no volume twice");
        // An include loop ends.
        let mut looped = data.clone();
        looped.maps.get_mut("showhome_v3").unwrap().include.push("extraction".into());
        assert_eq!(looped.volumes("extraction").len(), extraction.len());
        // The test map answers to its alias too.
        assert_eq!(map_key("wervik_test"), "wervik");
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
        // An edge blend, where asked for, fades in from the side faces (the nearest one: here the west wall), never
        // from the floor or the top.
        let soft = InteriorVolume { edge_blend_m: 1.0, openings: vec![], ..v.clone() };
        assert_eq!(soft.weight_at(Vec3::new(339.5, 770.0, -1.6)), 0.5);
        assert_eq!(soft.weight_at(Vec3::new(384.0, 770.0, -1.6)), 1.0);
        assert_eq!(soft.weight_at(Vec3::new(384.0, 770.0, -3.3)), 1.0, "crouched on the floor");
    }

    /// A volume in its own frame (turned 30° from east toward north): inside and outside go by that frame.
    #[test]
    fn interior_volume_frames_turn_the_box() {
        let v = InteriorVolume {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 4.0, 3.0],
            frame: Some(VolumeFrame { origin: [100.0, 200.0], yaw_deg: 30.0 }),
            openings: vec![],
            edge_blend_m: 0.0,
            ..basement()
        };
        let (s, c) = 30f32.to_radians().sin_cos();
        let at = |x: f32, y: f32| Vec3::new(100.0 + c * x - s * y, 200.0 + s * x + c * y, 1.5);
        assert_eq!(v.weight_at(at(9.0, 3.0)), 1.0);
        assert_eq!(v.weight_at(at(9.0, -0.5)), 0.0);
        assert_eq!(v.weight_at(Vec3::new(109.0, 203.0, 1.5)), 0.0, "inside the unturned box only");
        let p = Vec3::new(3.0, 2.0, 1.0);
        assert!(v.to_local(v.to_design(p)).abs_diff_eq(p, 1e-4));
        // An occluder box lands where the frame puts it, turned with it.
        let t = v.occluder_transform((Vec3::new(0.0, 0.0, 0.0), Vec3::new(10.0, 4.0, 3.0)), [100.0, 200.0, 0.0]);
        // the cube's local z is the frame's -y (Bevy's z is south): its +z face is the box's y-min side
        let corner = t.transform_point(Vec3::new(0.5, -0.5, 0.5));
        let want = design_to_bevy(at(10.0, 0.0).with_z(0.0), [100.0, 200.0, 0.0]);
        assert!(corner.abs_diff_eq(want, 1e-3), "{corner} {want}");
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
            let bevy = Vec3::from_array(bevy.map(|v| v as f32));
            let back = bevy_to_design(bevy, origin);
            assert!(back.abs_diff_eq(Vec3::from_array(p.map(|v| v as f32)), 1e-4), "{p:?} -> {back}");
            assert!(design_to_bevy(back, origin).abs_diff_eq(bevy, 1e-4));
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
        let light = interior_ambient(&outdoor, 900.0, &v, 0.0);
        assert_eq!((light.brightness, light.color.to_linear()), (900.0, outdoor.color.to_linear()));
        let light = interior_ambient(&outdoor, 900.0, &v, 1.0);
        assert!((light.brightness - 900.0 * v.ambient).abs() < 1e-3);
        let [r, g, b] = v.ambient_srgb.unwrap();
        let (got, want) = (light.color.to_linear(), Color::srgb(r, g, b).to_linear());
        assert!((got.red - want.red).abs() < 1e-5 && (got.blue - want.blue).abs() < 1e-5);
        assert!((interior_ambient(&outdoor, 900.0, &v, 0.5).brightness - 900.0 * (1.0 + v.ambient) * 0.5).abs() < 1e-3);
        // A lighting style with a darker outdoor sky light (lighting.rs) keeps the interior as tuned against its
        // reference, and a space is never lit brighter than outdoors.
        let dim = GlobalAmbientLight { brightness: 460.0, ..outdoor.clone() };
        assert_eq!(interior_ambient(&dim, 900.0, &v, 0.0).brightness, 460.0);
        assert!((interior_ambient(&dim, 900.0, &v, 1.0).brightness - 900.0 * v.ambient).abs() < 1e-3);
        let bright = InteriorVolume { ambient: 0.9, ..v.clone() };
        assert_eq!(interior_ambient(&dim, 900.0, &bright, 1.0).brightness, 460.0);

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

    /// DIRECTION_LOG 31: the basement is not lit by the sun. Deep inside, the sun is a small fraction of its outdoor
    /// light; at an opening and outdoors it is all there.
    #[test]
    fn the_basement_dims_direct_sun() {
        let v = basement();
        assert!(v.occlude_sun, "the basement is shut to the sun");
        assert!(v.sun <= 0.3, "much less sun inside: {}", v.sun);
        let lux = 9000.0;
        assert!((interior_sun(lux, &v, 1.0) - lux * v.sun).abs() < 1e-2);
        assert_eq!(interior_sun(lux, &v, 0.0), lux, "outdoors: the full sun");
        let lane = Vec3::new(384.0, 770.0, -1.6);
        assert!(interior_sun(lux, &v, v.weight_at(lane)) <= lux * 0.3, "the central lane");
        // At the foundation's edge and out on the deck, the full sun.
        for p in [Vec3::new(397.0, 860.0, -1.6), Vec3::new(384.0, 770.0, 1.6), Vec3::new(330.0, 770.0, 1.6)] {
            assert_eq!(interior_sun(lux, &v, v.weight_at(p)), lux, "{p}");
        }
        // Half way in from an opening, half way between.
        let half = interior_sun(lux, &v, v.weight_at(Vec3::new(397.0 - v.blend_m * 0.5, 860.0, -1.6)));
        assert!((half - lux * (1.0 + v.sun) * 0.5).abs() < 1.0);
    }

    #[test]
    fn subtracting_a_box_leaves_the_rest_without_overlap() {
        let b = (Vec3::ZERO, Vec3::new(10.0, 4.0, 1.0));
        assert_eq!(subtract_box(b, (Vec3::splat(20.0), Vec3::splat(30.0))), vec![b], "apart: untouched");
        assert!(subtract_box(b, (Vec3::splat(-1.0), Vec3::splat(11.0))).is_empty(), "covered: gone");
        let hole = (Vec3::new(2.0, 1.0, -1.0), Vec3::new(4.0, 3.0, 2.0));
        let pieces = subtract_box(b, hole);
        let volume = |b: &(Vec3, Vec3)| (b.1 - b.0).x * (b.1 - b.0).y * (b.1 - b.0).z;
        assert!((pieces.iter().map(volume).sum::<f32>() - (40.0 - 4.0)).abs() < 1e-4);
        for p in [Vec3::new(1.0, 2.0, 0.5), Vec3::new(3.0, 0.5, 0.5), Vec3::new(9.0, 3.5, 0.5)] {
            assert_eq!(pieces.iter().filter(|(lo, hi)| in_box(p, *lo, *hi)).count(), 1, "{p} in one piece");
        }
        assert!(pieces.iter().all(|(lo, hi)| !in_box(Vec3::new(3.0, 2.0, 0.5), *lo, *hi)), "the hole is open");
    }

    /// Where a ray from `p` along `dir` first meets a box, if it does.
    fn ray_box(p: Vec3, dir: Vec3, (lo, hi): (Vec3, Vec3)) -> Option<f32> {
        let inv = dir.recip();
        let (a, b) = ((lo - p) * inv, (hi - p) * inv);
        let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
        (far >= near.max(0.0)).then_some(near.max(0.0))
    }

    /// ShowhomeFull's sun in each LIGHTING STYLE (`lighting.ron`): its direction (toward it) in the design frame.
    fn suns() -> Vec<(crate::settings::LightingStyle, Vec3)> {
        let lighting = crate::lighting::Lighting::embedded();
        [crate::settings::LightingStyle::Original, crate::settings::LightingStyle::Vibrant]
            .into_iter()
            .map(|style| {
                let s = &lighting.get("showhome_full", style).sun;
                let back = crate::lighting::sun_transform(s.azimuth_deg, s.elevation_deg).back().as_vec3();
                (style, bevy_to_design(back, [0.0; 3]))
            })
            .collect()
    }

    /// The sun occluders: every point under the deck sees the sun only through an occluder, and the open foundation,
    /// the ramp and the deck above stay in the sun.
    #[test]
    fn points_under_the_deck_are_shut_to_the_sun() {
        let data = InteriorData::embedded();
        let v = basement();
        let boxes = v.occluder_boxes(&data.sun_occluders);
        assert!(!boxes.is_empty());
        for (style, sun) in suns() {
            assert!(sun.z > 0.5, "{style:?}: the sun is up: {sun}");
            let blocked = |p: Vec3| boxes.iter().any(|b| ray_box(p, sun, *b).is_some());
            let mut checked = 0;
            for x in (341..450).step_by(3) {
                for y in (746..895).step_by(3) {
                    for z in [-3.15, -1.6, -0.4] {
                        let p = Vec3::new(x as f32, y as f32, z);
                        if v.weight_at(p) < 1.0 {
                            continue; // in or near an opening: daylight may fall in there
                        }
                        assert!(blocked(p), "{style:?}: {p} under the deck sees the sun");
                        checked += 1;
                    }
                }
            }
            assert!(checked > 4000, "{checked} points");
            // In the open foundation and on the ramp the sun comes in; on the deck and the lawn the sun is clear.
            assert!(!blocked(Vec3::new(410.0, 865.0, -3.1)), "{style:?}: the foundation's floor");
            assert!(!blocked(Vec3::new(447.0, 860.0, -1.0)), "{style:?}: the ramp");
            for p in [Vec3::new(384.0, 770.0, 0.02), Vec3::new(384.0, 820.0, 1.6), Vec3::new(330.0, 770.0, 0.0)] {
                assert!(!blocked(p), "{style:?}: {p} outdoors is in the sun");
            }
        }
        // The shell stays inside the volume's box, below the deck's top: it never shades the deck or a facade.
        for (lo, hi) in &boxes {
            assert!(lo.cmpge(Vec3::from(v.min)).all() && hi.cmple(Vec3::from(v.max)).all(), "{lo} {hi}");
            assert!(hi.z <= v.max[2] - data.sun_occluders.inset_m + 1e-4);
        }
        // A volume with windows has no shell.
        let open = InteriorVolume { occlude_sun: false, ..v.clone() };
        assert!(open.occluder_boxes(&data.sun_occluders).is_empty());
    }

    /// The same with the map's own collision: from a point under the deck, the way to the sun meets the deck slab,
    /// a building's ground floor slab or a wall.
    #[test]
    fn the_basement_is_under_solid_ground_toward_the_sun() {
        let root = crate::config::assets_root();
        let preview =
            vetf_sim::maps::showhome_v3::load_with_placements(root, "showhome_full", None).expect("ShowhomeFull loads");
        let world = &preview.level.world;
        let origin = preview.origin;
        let v = basement();
        let to_bevy = |p: Vec3| design_to_bevy(p, origin);
        // 30 m toward the sun: past any deck, under the map's ceiling clip (40 m)
        let reach = 30.0;
        for (style, sun) in suns() {
            let (mut shut, mut checked) = (0, 0);
            for x in (343..448).step_by(7) {
                for y in (748..893).step_by(7) {
                    let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, -1.6);
                    if v.weight_at(p) < 1.0 || world.solid_at(to_bevy(p)) {
                        continue;
                    }
                    checked += 1;
                    let t = world.trace_solid(to_bevy(p), to_bevy(p + sun * reach), Vec3::ZERO);
                    if t.hit() {
                        shut += 1;
                    }
                }
            }
            assert!(checked > 200, "{checked} points");
            assert_eq!(shut, checked, "{style:?}: every point under the deck has the deck between it and the sun");
            // The open foundation's floor sees the sky.
            let pit = Vec3::new(410.0, 865.0, -1.6);
            let t = world.trace_solid(to_bevy(pit), to_bevy(pit + sun * reach), Vec3::ZERO);
            assert!(!t.hit(), "{style:?}: {:?}", bevy_to_design(t.end, origin));
        }
    }

    /// The camera in the app: the interior look goes on inside, and comes off outside. Another system's fog becomes
    /// the outdoor fog, the global ambient light is never written, and an ambient light we did not add is never removed.
    /// The level's sun dims inside and comes back outside.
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
        let light = DirectionalLight { illuminance: 9000.0, ..default() };
        let sun = app.world_mut().spawn((light, level_sun(&light))).id();
        let start = |app: &App| match app.world().get::<DistanceFog>(cam).unwrap().falloff {
            FogFalloff::Linear { start, .. } => start,
            _ => unreachable!(),
        };
        let lux = |app: &App| app.world().get::<DirectionalLight>(sun).unwrap().illuminance;
        app.update(); // adds the state
        app.update();
        let light = app.world().get::<AmbientLight>(cam).expect("an ambient light inside");
        assert!((light.brightness - 900.0 * basement().ambient).abs() < 1e-3);
        assert_eq!(start(&app), basement().fog_start_m);
        assert_eq!(app.world().resource::<GlobalAmbientLight>().brightness, 900.0, "the global light is untouched");
        assert!((lux(&app) - 9000.0 * basement().sun).abs() < 1e-2, "the sun dims inside");
        assert_eq!(app.world().get::<LevelSun>(sun).unwrap().outdoor_lux, 9000.0, "its outdoor light is kept");
        // Another system rewrites the fog (a lighting writer, the sky): it is the new outdoor fog, with the
        // interior on top.
        app.world_mut().get_mut::<DistanceFog>(cam).unwrap().falloff = FogFalloff::Linear { start: 300.0, end: 800.0 };
        app.update();
        assert_eq!(start(&app), 300.0, "never closer than outdoors");
        // Out on the deck: the outdoor light, the (new) outdoor fog and the full sun come back.
        *app.world_mut().get_mut::<GlobalTransform>(cam).unwrap() = Transform::from_xyz(54.0, 1.6, -150.0).into();
        app.update();
        app.update();
        assert!(app.world().get::<AmbientLight>(cam).is_none(), "the global light takes over");
        assert_eq!(start(&app), 300.0);
        assert_eq!(lux(&app), 9000.0, "the full sun outdoors");
        // An ambient light someone else put on the camera stays.
        app.world_mut().entity_mut(cam).insert(AmbientLight { brightness: 5.0, ..default() });
        app.update();
        assert_eq!(app.world().get::<AmbientLight>(cam).map(|l| l.brightness), Some(5.0));
    }

    /// The occluders come with the map, sit on their own layer (the sun sees it, no camera does), and go and come
    /// back with the match.
    #[test]
    fn sun_occluders_follow_the_map() {
        use bevy::state::app::StatesPlugin;
        let data = InteriorData::embedded();
        let want = basement().occluder_boxes(&data.sun_occluders).len();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_state(AppState::InGame)
            .insert_resource(data)
            .insert_resource(ActiveInteriors {
                map: "showhome_full".into(),
                origin: [330.0, 620.0, 0.0],
                volumes: vec![basement()],
            })
            .add_systems(Update, place_sun_occluders.run_if(in_state(AppState::InGame)));
        let count = |app: &mut App| {
            let mut q = app.world_mut().query_filtered::<&RenderLayers, With<SunOccluder>>();
            let layers: Vec<RenderLayers> = q.iter(app.world()).cloned().collect();
            assert!(layers.iter().all(|l| *l == RenderLayers::layer(SUN_OCCLUDER_LAYER)));
            layers.len()
        };
        app.update();
        assert_eq!(count(&mut app), want);
        app.update();
        assert_eq!(count(&mut app), want, "placed once");
        // The deck slab is over the central lane, just under the deck's top.
        let mut q = app.world_mut().query_filtered::<&GlobalTransform, With<SunOccluder>>();
        let over_lane = q.iter(app.world()).any(|t| {
            let (scale, _, at) = t.to_scale_rotation_translation();
            let lane = design_to_bevy(Vec3::new(384.0, 770.0, -0.2), [330.0, 620.0, 0.0]);
            (lane - at).abs().cmple(scale * 0.5).all()
        });
        assert!(over_lane, "a slab over the lane");
        // The level's sun sees the layer; the world's cameras (layer 0) do not.
        let (_, layers) = level_sun(&DirectionalLight::default());
        assert!(
            layers.intersects(&RenderLayers::layer(SUN_OCCLUDER_LAYER)) && layers.intersects(&RenderLayers::default())
        );
        assert!(!RenderLayers::default().intersects(&RenderLayers::layer(SUN_OCCLUDER_LAYER)));
        // A map without volumes clears them.
        app.world_mut().resource_mut::<ActiveInteriors>().volumes.clear();
        app.world_mut().resource_mut::<ActiveInteriors>().map = "range".into();
        app.update();
        assert_eq!(count(&mut app), 0);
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
            assert!(v.sun < 1.0, "{}: the sun dims inside", v.name);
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

    /// The floor (design z) under a design point: the lowest walkable surface a small box swept down from it meets,
    /// at the point and a metre to each side (so a pipe, a plinth or a table there does not count as the floor).
    fn floor_under(world: &vetf_sim::movement::collision::CollisionWorld, origin: [f64; 3], p: Vec3) -> Option<f32> {
        [Vec3::ZERO, Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y]
            .into_iter()
            .filter_map(|d| {
                let start = design_to_bevy(p + d, origin);
                let t = world.trace_box(start, start - Vec3::Y * 5.0, Vec3::new(0.05, 0.0, 0.05));
                (t.hit() && t.walkable).then(|| bevy_to_design(t.end, origin).z)
            })
            .reduce(f32::min)
    }

    /// Each picked volume stands on the map's floor, a standing eye in its middle is all interior light, and 2.5 m
    /// out from the middle of each side face (at that eye's height) is out of it (a neighbour may begin there).
    fn volumes_sit_in_the_map(
        volumes: &[InteriorVolume],
        world: &vetf_sim::movement::collision::CollisionWorld,
        origin: [f64; 3],
        pick: impl Fn(&InteriorVolume) -> bool,
    ) -> usize {
        let eye = 1.6;
        let mut n = 0;
        for v in volumes.iter().filter(|v| pick(v)) {
            let (lo, hi) = (Vec3::from(v.min), Vec3::from(v.max));
            let mid = (lo + hi) * 0.5;
            let floor = floor_under(world, origin, v.to_design(mid.with_z(lo.z + 1.0)))
                .unwrap_or_else(|| panic!("{}: a floor under its middle", v.name));
            assert!((floor - lo.z).abs() < 0.12, "{}: its floor at {} is the map's {floor}", v.name, lo.z);
            assert!(hi.z > floor + eye + 0.4, "{}: a standing eye is inside", v.name);
            let middle = v.to_design(mid.with_z(floor + eye));
            assert_eq!(v.weight_at(middle), 1.0, "{}: its middle", v.name);
            for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let half = (hi - lo).truncate() * 0.5;
                let out = mid.truncate() + d * (half + Vec2::splat(2.5));
                let p = v.to_design(out.extend(floor + eye));
                assert_eq!(v.weight_at(p), 0.0, "{}: outside at {p}", v.name);
            }
            n += 1;
        }
        n
    }

    /// The water treatment plant's buildings and the container park's covered spaces are interiors on the map's
    /// floors; the wet well is dark and shut to the sun.
    #[test]
    fn the_water_plant_and_container_park_are_interiors() {
        let data = InteriorData::embedded();
        let volumes = data.volumes("extraction");
        let map = vetf_sim::maps::extraction::load(crate::config::assets_root()).expect("the extraction map loads");
        let n = volumes_sit_in_the_map(&volumes, &map.level.world, [0.0; 3], |v| v.name.starts_with("water plant"));
        assert_eq!(n, 9, "the control building, the pump house's hall and wet well, and six more");
        let well = volumes.iter().find(|v| v.name.ends_with("wet well")).unwrap();
        assert!(well.occlude_sun && (0.1..=0.15).contains(&well.ambient) && well.sun <= 0.3);
        // The container park's covered bays, its underpass and the e-waste shed too.
        let n = volumes_sit_in_the_map(&volumes, &map.level.world, [0.0; 3], |v| v.name.starts_with("container park"));
        assert_eq!(n, 7);
    }

    /// ShowhomeFull's homes and apartment block, and the core's homes and garages, are interiors on their floors.
    #[test]
    fn the_showhome_houses_are_interiors() {
        let data = InteriorData::embedded();
        let volumes = data.volumes("showhome_full");
        let root = crate::config::assets_root();
        let preview =
            vetf_sim::maps::showhome_v3::load_with_placements(root, "showhome_full", None).expect("ShowhomeFull loads");
        let n = volumes_sit_in_the_map(&volumes, &preview.level.world, preview.origin, |v| {
            v.name.starts_with("home") || v.name.starts_with("extension home") || v.name.starts_with("garage")
        });
        assert_eq!(n, 9, "four core homes, two garages, three extension homes");
        // The block's ground floor is its floor too (its middle is a corridor or a flat).
        let block = volumes.iter().find(|v| v.name == "apartment block").unwrap();
        let floor = floor_under(&preview.level.world, preview.origin, Vec3::new(358.0, 777.0, 1.0));
        assert!(floor.is_some_and(|z| (z - block.min[2]).abs() < 0.12), "{floor:?}");
    }

    /// WERVIK TOWN: the church's tower, nave, transept and choir stand on its floor, and every open shop is a room
    /// from the layout report: its middle all interior light, the street in front of it outdoors.
    #[test]
    fn the_wervik_town_church_and_shops_are_interiors() {
        let data = InteriorData::embedded();
        let volumes = data.volumes("WERVIK_TOWN");
        let root = crate::config::assets_root();
        let town = vetf_sim::maps::wervik::by_name("wervik_town").unwrap().load(root).expect("WERVIK TOWN loads");
        let world = &town.level.world;
        let church = |v: &InteriorVolume| v.name.starts_with("church") && v.name != "church tower";
        assert_eq!(volumes_sit_in_the_map(&volumes, world, town.origin, church), 3);
        let tower = volumes.iter().find(|v| v.name == "church tower").unwrap();
        let floor = floor_under(world, town.origin, tower.to_design(Vec3::new(4.0, 0.0, tower.min[2] + 1.0)));
        assert!(floor.is_some_and(|z| (z - tower.min[2]).abs() < 0.12), "under the arch: {floor:?}");
        let layout: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("maps/wervik_town/layout.json")).unwrap()).unwrap();
        let shops = layout["shops"].as_array().unwrap();
        let rooms: Vec<_> = volumes.iter().filter(|v| v.name.starts_with("shop ")).collect();
        assert_eq!(rooms.len(), shops.len());
        for (v, s) in rooms.iter().zip(shops) {
            let corners: Vec<Vec2> = s["room"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| Vec2::new(p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32))
                .collect();
            let base = s["base"].as_f64().unwrap() as f32;
            let centre = corners.iter().sum::<Vec2>() / 4.0;
            let front = (corners[0] + corners[1]) * 0.5;
            let back = (corners[2] + corners[3]) * 0.5 + (front - centre).normalize();
            assert_eq!(v.weight_at(back.extend(base + 1.6)), 1.0, "{}: a metre in from its back wall", v.name);
            assert!(v.weight_at(centre.extend(base + 1.6)) > 0.5, "{}: its middle", v.name);
            let street = front + (front - centre).normalize() * 2.0;
            assert_eq!(v.weight_at(street.extend(base + 1.6)), 0.0, "{}: the street", v.name);
            assert!(v.weight_at(front.extend(base + 1.6)) == 0.0, "{}: the shop front is open", v.name);
            assert!(!v.occluder_boxes(&data.sun_occluders).is_empty());
        }
    }
}
