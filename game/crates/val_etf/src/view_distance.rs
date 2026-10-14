//! View distance (`assets/data/view_distance.ron`): how LOD switches fade and how LOD follows a scope's zoom. Each
//! map's distance fog is its lighting's (`lighting.ron`, `lighting.rs`).
//!
//! - **Crossfades.** Every LOD switch fades with a dither over a band either side of it ([`Fade::at`]): a few
//!   metres near the camera, a share of the distance further out, so no LOD pops in.
//! - **LOD by screen size.** Aimed through an optic the view narrows and far things fill the screen, so LOD and
//!   visibility follow the zoom: every `VisibilityRange` is its base range times the zoom
//!   (tan(hip FOV / 2) / tan(FOV / 2)). A tree 400 m away through a 12x scope draws with the LOD it has at 33 m.
//!   The ranges are rewritten only when the zoom has moved past a step from the applied one ([`ZoomTracker`]),
//!   not every frame of the ADS blend: while the lens is on its way to a known zoom, part-way there, so the LODs
//!   change inside the zoom-in (or zoom-out) and never pop on the settled scope image; else once it settled.
//!   Players and loot carry no `VisibilityRange`: they are never distance-culled.
//! - **Fog.** Per map and LIGHTING STYLE in `lighting.ron` (`lighting.rs`). Fog is by distance, so a scope sees the
//!   same fog as the naked eye.

use crate::AppState;
use crate::client::LocalControl;
use crate::render::{SmoothedAds, ViewCamera, camera_fov};
use crate::settings::Settings;
use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use serde::Deserialize;
use std::ops::Range;
use vetf_net::{PlayerLoadout, PlayerWeapon};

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
    /// On the way to a known zoom, re-scale once the lens has gone this share of the way (in log zoom).
    pub lead: f32,
}

#[derive(Resource, Debug, Clone, Deserialize, PartialEq)]
pub struct ViewDistanceData {
    pub fade: Fade,
    pub zoom: ZoomLod,
    /// How placed catalog props draw on the big maps (DIRECTION_LOG 40); maps not listed draw every prop in full.
    #[serde(default)]
    pub props: PropDraw,
}

/// One band of [`PropDraw`]: props whose largest side is at most `max_size_m` show to `end_m`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct PropBand {
    pub max_size_m: f32,
    pub end_m: f32,
}

/// Placed catalog props on the big open maps: shown to a range by their size, their LOD1 past `lod1_from_m` (when
/// the catalog has one and the prop has at least `lod1_min_tris` triangles), a shadow only from `shadow_min_m` up.
/// Loot containers keep no range (loot is never distance-culled).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct PropDraw {
    pub maps: Vec<String>,
    pub bands: Vec<PropBand>,
    pub lod1_from_m: f32,
    pub lod1_min_tris: u32,
    pub shadow_min_m: f32,
}

/// How one placed prop draws: its LOD0 to `lod0_to`, its LOD1 (if any) from there to `end`, a shadow or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropPlan {
    pub lod0_to: f32,
    pub lod1: bool,
    pub end: f32,
    pub shadow: bool,
}

impl PropDraw {
    /// The plan for a prop of `size` (its catalog box, metres) and `triangles` on `map`, or `None` where props draw in
    /// full (a map not listed, a loot container).
    pub fn plan(&self, map: &str, size: [f32; 3], triangles: u32, has_lod1: bool, lootable: bool) -> Option<PropPlan> {
        if lootable || !self.maps.iter().any(|m| m.eq_ignore_ascii_case(map.trim())) {
            return None;
        }
        let largest = size.into_iter().fold(0.0f32, f32::max);
        let end = self.bands.iter().find(|b| largest <= b.max_size_m).map_or(f32::INFINITY, |b| b.end_m);
        let lod1 = has_lod1 && triangles >= self.lod1_min_tris && self.lod1_from_m < end;
        Some(PropPlan {
            lod0_to: if lod1 { self.lod1_from_m } else { end },
            lod1,
            end,
            shadow: largest >= self.shadow_min_m,
        })
    }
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
    /// This frame's zoom (`zoom`) and the zoom the lens is heading for (`heading`: where the ADS blend or a
    /// variable scope's ease stops; `zoom` itself when unknown). Returns the zoom to apply when the ranges should
    /// change.
    ///
    /// On the way to a heading a step or more from the applied zoom, the ranges jump to the heading once the lens
    /// has gone `lead` of the way (in log zoom): mid-zoom, while everything on screen grows or shrinks, so no LOD
    /// flips on the still image once the scope settles. (They used to wait for the settle, and every tree between
    /// the hip and the scope's switch distances popped to its finer LOD as the view came to rest.) A heading the
    /// lens is not moving toward never fires. Otherwise the ranges follow the zoom once it has settled past a
    /// step, or has kept moving for `max_wait_frames`.
    pub fn update(&mut self, zoom: f32, heading: f32, cfg: &ZoomLod) -> Option<f32> {
        let max = cfg.max.max(1.0);
        let zoom = zoom.clamp(1.0, max);
        let heading = heading.clamp(1.0, max);
        let change = (zoom / self.last - 1.0).abs();
        self.last = zoom;
        // back at (nearly) the hip: exactly the base ranges
        let snap = |z: f32| if z < cfg.step { 1.0 } else { z };
        // On the way to the heading (the lens moved this frame and is not there yet): switch part-way, else wait
        // (never for an in-between zoom: that would switch twice). A lens stopped short falls through.
        if change > 1.0e-5 && (zoom / heading).ln().abs() > cfg.settle {
            self.waited = 0;
            let span = (heading / self.applied).ln();
            if span.abs() >= cfg.step.ln() && (zoom / self.applied).ln() / span >= cfg.lead {
                self.applied = snap(heading);
                return Some(self.applied);
            }
            return None;
        }
        let off = (zoom / self.applied).max(self.applied / zoom);
        if off < cfg.step {
            self.waited = 0;
            return None;
        }
        if change > cfg.settle && self.waited < cfg.max_wait_frames {
            self.waited += 1;
            return None;
        }
        self.waited = 0;
        self.applied = snap(zoom);
        Some(self.applied)
    }
}

/// The zoom the view lens is heading for: the optic's zoom `optic` (a variable scope's scrolled zoom) at the ADS
/// blend's heading (`ads_heading`: 1 while the gun comes up, 0 while it goes down), against the hip FOV `hip`
/// (radians), for the player's mouse settings.
pub fn lens_heading(mouse: &crate::settings::MouseSettings, hip: f32, optic: f32, ads_heading: f32) -> f32 {
    lens_zoom(hip, camera_fov(mouse, optic, ads_heading).to_radians())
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

/// Rescales every range when the view camera's zoom has moved (with hysteresis), part-way through a zoom whose end
/// is known (our player's ADS blend toward the optic in hand, or a variable scope easing to its scrolled zoom).
fn follow_zoom(
    data: Res<ViewDistanceData>,
    settings: Res<Settings>,
    lens: (Option<Res<LocalControl>>, Option<Res<SmoothedAds>>),
    me: Query<(&PlayerLoadout, Option<&PlayerWeapon>), With<Controlled>>,
    mut tracker: ResMut<ZoomTracker>,
    cameras: Query<&Projection, With<ViewCamera>>,
    mut ranged: Query<(&BaseRange, &mut VisibilityRange)>,
) {
    let Some(Projection::Perspective(p)) = cameras.iter().next() else { return };
    let hip = camera_fov(&settings.mouse, 1.0, 0.0).to_radians();
    let now = lens_zoom(hip, p.fov);
    let heading = match (lens.0.as_deref(), lens.1.as_deref(), me.iter().next()) {
        (Some(control), Some(ads), Some((loadout, weapon))) => {
            let held = weapon.map_or(&loadout.0.weapon, |w| loadout.0.held(&w.0));
            lens_heading(&settings.mouse, hip, control.scope.heading_of(held), ads.heading())
        }
        _ => now,
    };
    let Some(zoom) = tracker.update(now, heading, &data.zoom) else { return };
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

    /// A frame with no known heading (a zoom with no end in sight).
    fn follow(t: &mut ZoomTracker, zoom: f32, c: &ZoomLod) -> Option<f32> {
        t.update(zoom, zoom, c)
    }

    #[test]
    fn the_data_file_parses() {
        let d = embedded();
        assert!(d.zoom.step > 1.0 && d.zoom.max >= 12.0);
        // The extraction map's fog moved to lighting.ron; fight ranges stay clear in every style.
        let lighting = crate::lighting::Lighting::embedded();
        for style in [crate::settings::LightingStyle::Original, crate::settings::LightingStyle::Vibrant] {
            let fog = &lighting.get("extraction", style).fog;
            assert!(fog.start_m >= 150.0 && fog.end_m > fog.start_m, "{fog:?}");
        }
    }

    /// Landfall Valley's placed props (DIRECTION_LOG 40): small clutter goes first, cars swap to their LOD1 and
    /// show far down the highway, big pieces always show; loot is never culled; other maps draw props in full.
    #[test]
    fn props_draw_by_size_on_the_big_map_only() {
        let d = embedded().props;
        let car = d.plan("extraction", [2.1, 4.6, 1.6], 12_000, true, false).expect("a car on Landfall Valley");
        assert!(car.lod1 && car.lod0_to < car.end && car.end >= 300.0 && car.shadow, "{car:?}");
        let lorry = d.plan("extraction", [2.7, 10.5, 3.2], 15_000, true, false).unwrap();
        assert!(lorry.end > car.end, "a lorry shows farther than a car: {lorry:?}");
        let bin = d.plan("extraction", [0.4, 0.5, 0.97], 708, true, false).unwrap();
        assert!(!bin.lod1 && bin.end <= 200.0 && !bin.shadow, "small, no LOD swap, no shadow: {bin:?}");
        let gantry = d.plan("extraction", [37.2, 2.0, 8.6], 4920, true, false).unwrap();
        assert!(gantry.end.is_infinite() && gantry.shadow, "a gantry always shows: {gantry:?}");
        assert!(d.plan("extraction", [0.5, 0.5, 0.5], 400, true, true).is_none(), "loot is never culled");
        assert!(d.plan("showhome_v3", [2.1, 4.6, 1.6], 12_000, true, false).is_none(), "other maps unchanged");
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
        assert_eq!(follow(&mut t, 1.0, &c), None, "at the hip nothing changes");
        assert_eq!(follow(&mut t, 1.05, &c), None, "small changes stay below the step");
        // the ADS blend: zoom climbs every frame, then holds at 12
        let mut applied = Vec::new();
        for k in 1..=12 {
            if let Some(z) = follow(&mut t, 1.0 + 11.0 * k as f32 / 12.0, &c) {
                applied.push(z);
            }
        }
        for _ in 0..3 {
            if let Some(z) = follow(&mut t, 12.0, &c) {
                applied.push(z);
            }
        }
        assert_eq!(applied, vec![12.0], "one rescale, once the zoom settled");
        assert_eq!(follow(&mut t, 12.5, &c), None, "within the step: kept");
        // back to the hip
        let mut back = None;
        for _ in 0..3 {
            back = follow(&mut t, 1.0, &c).or(back);
        }
        assert_eq!(back, Some(1.0));
        assert_eq!(t.applied, 1.0);
    }

    /// The user saw the trees flip their LOD as the scope view came to rest. With the zoom's end known (the ADS
    /// heading), the ranges jump to the scope's zoom part-way through the zoom-in, while the image still grows, and
    /// nothing changes once it has settled; on the way back out they return to the hip before the view gets there.
    /// The same for a fast ADS at 60 fps and a slow one at 240 fps.
    #[test]
    fn a_scope_switches_the_lod_mid_zoom_and_never_on_the_settled_view() {
        let c = cfg();
        for frames in [8u32, 30, 120] {
            let mut t = ZoomTracker::default();
            let mut zoom_in = Vec::new();
            for k in 1..=frames {
                let z = 1.0 + 11.0 * k as f32 / frames as f32;
                if let Some(a) = t.update(z, 12.0, &c) {
                    zoom_in.push((a, z));
                }
            }
            assert_eq!(zoom_in.len(), 1, "{frames} frames: one rescale, {zoom_in:?}");
            assert_eq!(zoom_in[0].0, 12.0);
            assert!(zoom_in[0].1 < 6.0, "mid-zoom ({}x), while the image still grows", zoom_in[0].1);
            for _ in 0..30 {
                assert_eq!(t.update(12.0, 12.0, &c), None, "the settled scope view never switches");
            }
            let mut zoom_out = Vec::new();
            for k in 1..=frames {
                let z = 12.0 - 11.0 * k as f32 / frames as f32;
                if let Some(a) = t.update(z, 1.0, &c) {
                    zoom_out.push((a, z));
                }
            }
            assert_eq!(zoom_out.len(), 1, "{frames} frames: {zoom_out:?}");
            assert_eq!(zoom_out[0].0, 1.0);
            assert!(zoom_out[0].1 > 1.5, "before the view is back at the hip ({}x)", zoom_out[0].1);
            for _ in 0..30 {
                assert_eq!(t.update(1.0, 1.0, &c), None);
            }
        }
    }

    /// A variable scope scrolled from 4x to 12x eases there (`scope_zoom::ease_zoom`): one rescale, mid-ease.
    #[test]
    fn a_variable_scope_switches_mid_ease() {
        let c = cfg();
        let mut t = ZoomTracker::default();
        for _ in 0..3 {
            t.update(4.0, 4.0, &c);
        }
        assert_eq!(t.applied, 4.0, "aimed at 4x and settled");
        let mut live = 4.0f32;
        let mut got = Vec::new();
        for _ in 0..240 {
            live = crate::scope_zoom::ease_zoom(live, 12.0, 12.0, 1.0 / 120.0);
            if let Some(a) = t.update(live, 12.0, &c) {
                got.push((a, live));
            }
        }
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, 12.0);
        assert!(got[0].1 < 9.0, "mid-ease ({}x)", got[0].1);
    }

    /// A heading the lens stops short of (a view the ADS does not set, such as the death cam) never holds the
    /// ranges back: once the zoom has stopped they follow it as before.
    #[test]
    fn a_lens_stopped_short_of_its_heading_is_followed_once_settled() {
        let c = cfg();
        let mut t = ZoomTracker::default();
        let mut got = Vec::new();
        for _ in 0..4 {
            got.extend(t.update(3.0, 12.0, &c));
        }
        assert_eq!(got, vec![3.0]);
    }

    /// The ADS blend's heading and the lens it leads to.
    #[test]
    fn the_lens_heading_follows_the_ads_direction() {
        let mut ads = SmoothedAds::default();
        assert_eq!(ads.heading(), 0.0, "at the hip");
        ads.record(0.125);
        assert_eq!(ads.heading(), 1.0, "the gun coming up");
        ads.record(1.0);
        ads.record(1.0);
        assert_eq!(ads.heading(), 1.0, "aimed");
        ads.record(0.875);
        assert_eq!(ads.heading(), 0.0, "the gun going down");
        let mouse = Settings::default().mouse;
        let hip = camera_fov(&mouse, 1.0, 0.0).to_radians();
        assert!((lens_heading(&mouse, hip, 12.0, 1.0) - 12.0).abs() < 0.05);
        assert!((lens_heading(&mouse, hip, 12.0, 0.0) - 1.0).abs() < 1e-4);
        assert!((lens_heading(&mouse, hip, 1.0, 1.0) - 1.0).abs() < 1e-4, "an iron sight does not zoom");
    }

    #[test]
    fn a_zoom_that_keeps_moving_is_followed_after_a_while() {
        let c = cfg();
        let mut t = ZoomTracker::default();
        let mut got = None;
        for k in 0..(c.max_wait_frames + 2) {
            got = follow(&mut t, 3.0 + k as f32 * 0.2, &c).or(got);
        }
        assert!(got.is_some(), "a slow wheel zoom still updates the LOD");
        assert!(follow(&mut t, 100.0, &c).is_none() || t.applied <= c.max, "capped at the max zoom");
    }
}
