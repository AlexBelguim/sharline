//! View distance (`assets/data/view_distance.ron`): how LOD switches fade, how LOD follows a scope's zoom, and each
//! map's distance fog.
//!
//! - **Crossfades.** Every LOD switch fades with a dither over a band either side of it ([`Fade::at`]): a few
//!   metres near the camera, a share of the distance further out, so no LOD pops in.
//! - **LOD by screen size.** Aimed through an optic the view narrows and far things fill the screen, so LOD and
//!   visibility follow the zoom: every `VisibilityRange` is its base range times the zoom
//!   (tan(hip FOV / 2) / tan(FOV / 2)). A tree 400 m away through a 12x scope draws with the LOD it has at 33 m.
//!   The ranges are rewritten only when the zoom has moved past a step from the applied one and settled
//!   ([`ZoomTracker`]), not every frame of the ADS blend. Players and loot carry no `VisibilityRange`: they are
//!   never distance-culled.
//! - **Fog.** Per map (`maps`), applied by the map's own view setup (`extraction::view_settings`). Fog is by
//!   distance, so a scope sees the same fog as the naked eye.

use crate::AppState;
use crate::render::{ViewCamera, camera_fov};
use crate::settings::Settings;
use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::ops::Range;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Fade {
    /// Half-width of the fade band near the camera (metres).
    pub min_m: f32,
    /// Half-width as a share of the switch distance, when that is more.
    pub share: f32,
}

impl Fade {
    /// The fade band's half-width at a switch `d` metres out.
    pub fn at(&self, d: f32) -> f32 {
        (d * self.share).max(self.min_m)
    }

    /// A range shown from `start` to `end` metres (`end` infinite: never hidden by distance), crossfading over
    /// the band at each switch (none at 0).
    pub fn range(&self, start: f32, end: f32) -> VisibilityRange {
        let band = |d: f32| {
            let h = self.at(d).min(d * 0.5);
            (d - h)..(d + h)
        };
        VisibilityRange {
            start_margin: if start <= 0.0 { 0.0..0.0 } else { band(start) },
            end_margin: if end.is_finite() { band(end) } else { FAR..FAR },
            use_aabb: false,
        }
    }
}

/// An end margin that never hides anything.
pub const FAR: f32 = 1.0e7;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct ZoomLod {
    /// Re-scale the ranges only when the zoom has moved past this factor from the applied one.
    pub step: f32,
    /// ...and has settled: changed less than this share in the last frame,
    pub settle: f32,
    /// ...or has kept moving for this many frames.
    pub max_wait_frames: u32,
    /// The largest zoom the ranges follow.
    pub max: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct MapFog {
    pub srgb: (f32, f32, f32),
    pub start_m: f32,
    pub end_m: f32,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct MapView {
    #[serde(default)]
    pub fog: Option<MapFog>,
}

#[derive(Resource, Debug, Clone, Deserialize, PartialEq)]
pub struct ViewDistanceData {
    pub fade: Fade,
    pub zoom: ZoomLod,
    #[serde(default)]
    pub maps: HashMap<String, MapView>,
}

const EMBEDDED: &str = include_str!("../../../assets/data/view_distance.ron");

pub fn embedded() -> ViewDistanceData {
    ron::from_str(EMBEDDED).expect("game/assets/data/view_distance.ron is valid")
}

/// view_distance.ron from the data folder (tunable without a rebuild), else the built-in copy.
pub fn load_data() -> ViewDistanceData {
    let path = crate::config::assets_root().join("data").join("view_distance.ron");
    match std::fs::read_to_string(&path).map(|t| ron::from_str::<ViewDistanceData>(&t)) {
        Ok(Ok(d)) => d,
        Ok(Err(e)) => {
            error!("{} is invalid ({e}); using the built-in copy", path.display());
            embedded()
        }
        Err(_) => embedded(),
    }
}

/// The magnification of a view with vertical FOV `fov` against the hip FOV `hip` (radians): how much bigger a
/// far object is on screen.
pub fn lens_zoom(hip: f32, fov: f32) -> f32 {
    let t = (fov.clamp(1.0e-3, 3.1) * 0.5).tan();
    ((hip.clamp(1.0e-3, 3.1) * 0.5).tan() / t).max(1.0)
}

fn scale_margin(m: &Range<f32>, zoom: f32) -> Range<f32> {
    if m.start >= FAR { m.clone() } else { (m.start * zoom)..(m.end * zoom) }
}

/// `base` as seen through a lens of `zoom`: every switch `zoom` times further out.
pub fn scaled(base: &VisibilityRange, zoom: f32) -> VisibilityRange {
    VisibilityRange {
        start_margin: scale_margin(&base.start_margin, zoom),
        end_margin: scale_margin(&base.end_margin, zoom),
        use_aabb: base.use_aabb,
    }
}

/// An entity's range at zoom 1 (the hip), kept so the zoomed range is always derived from it.
#[derive(Component, Clone)]
pub struct BaseRange(pub VisibilityRange);

/// Decides when the ranges follow the zoom.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct ZoomTracker {
    /// The zoom the ranges were last scaled to.
    pub applied: f32,
    last: f32,
    waited: u32,
}

impl Default for ZoomTracker {
    fn default() -> Self {
        Self { applied: 1.0, last: 1.0, waited: 0 }
    }
}

impl ZoomTracker {
    /// This frame's zoom; returns the zoom to apply when the ranges should change.
    pub fn update(&mut self, zoom: f32, cfg: &ZoomLod) -> Option<f32> {
        let zoom = zoom.clamp(1.0, cfg.max.max(1.0));
        let moving = (zoom / self.last - 1.0).abs() > cfg.settle;
        self.last = zoom;
        let off = (zoom / self.applied).max(self.applied / zoom);
        if off < cfg.step {
            self.waited = 0;
            return None;
        }
        if moving && self.waited < cfg.max_wait_frames {
            self.waited += 1;
            return None;
        }
        self.waited = 0;
        // back at (nearly) the hip: exactly the base ranges
        self.applied = if zoom < cfg.step { 1.0 } else { zoom };
        Some(self.applied)
    }
}

pub struct ViewDistancePlugin;

impl Plugin for ViewDistancePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load_data()).init_resource::<ZoomTracker>().add_systems(
            PostUpdate,
            (remember_base_ranges, follow_zoom)
                .chain()
                .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility)
                .run_if(in_state(AppState::InGame)),
        );
        app.add_systems(OnEnter(AppState::InGame), |mut t: ResMut<ZoomTracker>| *t = ZoomTracker::default());
    }
}

/// New ranged entities: remember their base range, and scale it to the zoom in use.
fn remember_base_ranges(
    mut commands: Commands,
    tracker: Res<ZoomTracker>,
    mut added: Query<(Entity, &mut VisibilityRange), (Added<VisibilityRange>, Without<BaseRange>)>,
) {
    for (entity, mut range) in &mut added {
        commands.entity(entity).insert(BaseRange(range.clone()));
        if tracker.applied != 1.0 {
            *range = scaled(&range, tracker.applied);
        }
    }
}

/// Rescales every range when the view camera's zoom has moved (with hysteresis).
fn follow_zoom(
    data: Res<ViewDistanceData>,
    settings: Res<Settings>,
    mut tracker: ResMut<ZoomTracker>,
    cameras: Query<&Projection, With<ViewCamera>>,
    mut ranged: Query<(&BaseRange, &mut VisibilityRange)>,
) {
    let Some(Projection::Perspective(p)) = cameras.iter().next() else { return };
    let hip = camera_fov(&settings.mouse, 1.0, 0.0).to_radians();
    let Some(zoom) = tracker.update(lens_zoom(hip, p.fov), &data.zoom) else { return };
    for (base, mut range) in &mut ranged {
        *range = scaled(&base.0, zoom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> ZoomLod {
        embedded().zoom
    }

    #[test]
    fn the_data_file_parses_and_has_the_extraction_fog() {
        let d = embedded();
        let fog = d.maps["extraction"].fog.expect("extraction fog");
        // fight ranges stay clear
        assert!(fog.start_m >= 150.0 && fog.end_m > fog.start_m, "{fog:?}");
        assert!(d.zoom.step > 1.0 && d.zoom.max >= 12.0);
    }

    #[test]
    fn fades_widen_with_distance() {
        let f = Fade { min_m: 4.0, share: 0.07 };
        assert_eq!(f.at(20.0), 4.0);
        assert!((f.at(140.0) - 9.8).abs() < 1e-4);
        let r = f.range(40.0, 140.0);
        assert_eq!(r.start_margin, 36.0..44.0);
        assert!((r.end_margin.start - 130.2).abs() < 1e-3 && (r.end_margin.end - 149.8).abs() < 1e-3);
        let first = f.range(0.0, 40.0);
        assert_eq!(first.start_margin, 0.0..0.0);
        let last = f.range(140.0, f32::INFINITY);
        assert_eq!(last.end_margin, FAR..FAR, "the last LOD is never hidden by distance");
        // a band never reaches past zero
        assert!(f.range(6.0, 50.0).start_margin.start >= 0.0);
    }

    #[test]
    fn a_12x_scope_draws_a_400_m_tree_as_at_33_m() {
        let hip = 70f32.to_radians();
        let fov = 2.0 * ((hip * 0.5).tan() / 12.0).atan();
        let zoom = lens_zoom(hip, fov);
        assert!((zoom - 12.0).abs() < 1e-3, "{zoom}");
        // a tree's LOD0 ends at 40 m: at 12x that is 480 m, so at 400 m it is still LOD0, as at 33 m by eye
        let lod0 = Fade { min_m: 4.0, share: 0.07 }.range(0.0, 40.0);
        let z = scaled(&lod0, zoom);
        assert!(z.end_margin.start > 400.0, "{:?}", z.end_margin);
        assert!((400.0 / zoom - 33.3).abs() < 0.1);
        // the never-hidden end stays never-hidden
        let imp = Fade { min_m: 4.0, share: 0.07 }.range(140.0, f32::INFINITY);
        assert_eq!(scaled(&imp, zoom).end_margin, FAR..FAR);
        assert!(scaled(&imp, 1.0) == imp);
        assert_eq!(lens_zoom(hip, hip), 1.0);
    }

    #[test]
    fn the_ranges_follow_a_settled_zoom_with_hysteresis() {
        let c = cfg();
        let mut t = ZoomTracker::default();
        assert_eq!(t.update(1.0, &c), None, "at the hip nothing changes");
        assert_eq!(t.update(1.05, &c), None, "small changes stay below the step");
        // the ADS blend: zoom climbs every frame, then holds at 12
        let mut applied = Vec::new();
        for k in 1..=12 {
            if let Some(z) = t.update(1.0 + 11.0 * k as f32 / 12.0, &c) {
                applied.push(z);
            }
        }
        for _ in 0..3 {
            if let Some(z) = t.update(12.0, &c) {
                applied.push(z);
            }
        }
        assert_eq!(applied, vec![12.0], "one rescale, once the zoom settled");
        assert_eq!(t.update(12.5, &c), None, "within the step: kept");
        // back to the hip
        let mut back = None;
        for _ in 0..3 {
            back = t.update(1.0, &c).or(back);
        }
        assert_eq!(back, Some(1.0));
        assert_eq!(t.applied, 1.0);
    }

    #[test]
    fn a_zoom_that_keeps_moving_is_followed_after_a_while() {
        let c = cfg();
        let mut t = ZoomTracker::default();
        let mut got = None;
        for k in 0..(c.max_wait_frames + 2) {
            got = t.update(3.0 + k as f32 * 0.2, &c).or(got);
        }
        assert!(got.is_some(), "a slow wheel zoom still updates the LOD");
        assert!(t.update(100.0, &c).is_none() || t.applied <= c.max, "capped at the max zoom");
    }
}
