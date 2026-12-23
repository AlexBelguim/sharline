//! The HUD's newer pieces (ink and cel, IMPLEMENTATION_PLAN 4, mockup `design/ui/ink_cel/png/02_hud.png`):
//!
//! - **you** (`body.rs`): what you carry, the shield and your health, bottom left;
//! - **the compass** (`compass.rs`): a heading tape at the top centre with the objectives and extracts on it;
//! - **the objective tracker** (`tracker.rs`): the mode's steps, or its objectives with their distance, top right;
//! - **the countdown slab** (`countdown.rs`): a mode's countdown (the extraction's uplink), top centre;
//! - **world pins** (`pins.rs`): the objectives and extracts marked where they are, with their distance;
//! - **the seal bar** (`seal.rs`, DIRECTION_LOG 60): your frame's seal while the map's environment drains it (LANTERN
//!   REEF's deep water), a bar with no number, shown only while it is not full.
//!
//! Every number is in `game/assets/data/hud.ron`. They read the minimap's snapshot of the match ([`Snap`]: your place
//! and heading, the mode's objectives, the extraction map's extracts), so they show nothing an enemy-free minimap
//! would not: **no enemy is ever marked**. Nothing here shows ammo (no exact counters, DIRECTION_LOG 18) or a shield.
//!
//! A mode that has steps or a countdown fills [`HudTracker`] or [`HudCountdown`]; nothing fills them yet, so the
//! tracker falls back to the objectives (FRONTLINE's posts) and the countdown stays hidden.

pub(crate) mod body;
mod compass;
mod countdown;
mod pins;
mod seal;
pub(crate) mod style;
mod tracker;

use crate::AppState;
use crate::minimap::{MinimapSystems, Snap};
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[allow(unused_imports)]
pub use countdown::{Countdown, HudCountdown};
#[allow(unused_imports)]
pub use tracker::{HudTracker, Step, StepState};

const EMBEDDED: &str = include_str!("../../../../assets/data/hud.ron");

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct CompassData {
    pub enabled: bool,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub px_per_deg: f32,
    pub tick_every_deg: f32,
    pub major_every_deg: f32,
    pub marker_size: f32,
    pub distance_from_m: f32,
    /// The share of the tape that fades out at each end.
    pub fade_share: f32,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct TrackerData {
    pub enabled: bool,
    pub top: f32,
    pub width: f32,
    pub max_rows: usize,
    pub title: String,
}

/// You, bottom left.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct BodyData {
    pub left: f32,
    pub bottom: f32,
    pub tube_width: f32,
    pub tube_height: f32,
    /// A spare shield's tube, and the room between two.
    pub spare_tube: (f32, f32),
    pub spare_gap: f32,
    /// The level flows to a new one in about this long.
    pub flow_s: f32,
    /// The liquids, one a grade.
    pub fluids: [style::Fluid; 4],
    pub bar_height: f32,
    /// Head, body, arms, legs.
    pub bar_widths: [f32; 4],
    /// Below this share a region turns orange.
    pub low_share: f32,
    /// Recent damage stays visible this long, then drains (points per second).
    pub trail_hold_s: f32,
    pub trail_drain: f32,
}

/// A kill feed line's height (px): the tracker starts under the lines the player asked for.
pub(crate) const FEED_ROW_PX: f32 = 32.0;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct CountdownData {
    pub enabled: bool,
    pub top: f32,
    pub width: f32,
    pub warn_below_s: f32,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PinsData {
    pub enabled: bool,
    pub objectives: bool,
    pub extracts: bool,
    pub min_m: f32,
    pub max_m: f32,
    pub size: f32,
    pub lift_m: f32,
    pub edge_px: f32,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct SealData {
    pub enabled: bool,
    pub top: f32,
    pub width: f32,
    pub bar_height: f32,
    pub label: String,
}

/// `game/assets/data/hud.ron`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct HudData {
    pub body: BodyData,
    pub compass: CompassData,
    pub tracker: TrackerData,
    pub countdown: CountdownData,
    pub pins: PinsData,
    pub seal: SealData,
}

impl HudData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: HudData = ron::from_str(text).map_err(|e| e.to_string())?;
        let c = &d.compass;
        let bad = c.px_per_deg <= 0.0
            || c.tick_every_deg <= 0.0
            || c.major_every_deg < c.tick_every_deg
            || c.width <= 0.0
            || d.pins.max_m <= d.pins.min_m
            || d.tracker.max_rows == 0
            || d.seal.width <= 0.0
            || d.seal.bar_height <= 0.0;
        if bad {
            return Err(
                "hud.ron: compass sizes and steps must be positive, pins max_m above min_m, max_rows > 0".into()
            );
        }
        Ok(d)
    }
}

/// The data: the file on disk (tuned without a rebuild), else the built-in copy.
pub fn hud_data() -> &'static HudData {
    static DATA: OnceLock<HudData> = OnceLock::new();
    DATA.get_or_init(|| {
        let path = crate::config::assets_root().join("data").join("hud.ron");
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| HudData::parse(&t)) {
            Ok(d) => d,
            Err(e) => {
                warn!("hud.ron: {e}; using the built-in copy");
                HudData::parse(EMBEDDED).expect("the built-in hud.ron is valid")
            }
        }
    })
}

/// A whole-metre distance as the HUD writes it ("38 m", "1.2 km").
pub fn metres(d: f32) -> String {
    if d >= 1000.0 { format!("{:.1} km", d / 1000.0) } else { format!("{} m", d.round() as i64) }
}

/// The distance along the ground (height left out), as the minimap measures.
pub fn ground_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(b.x - a.x, b.z - a.z).length()
}

pub struct HudPiecesPlugin;

impl Plugin for HudPiecesPlugin {
    fn build(&self, app: &mut App) {
        let _ = hud_data();
        style::plugin(app);
        app.init_resource::<HudTracker>().init_resource::<HudCountdown>().add_systems(
            Update,
            (
                body::attach,
                compass::attach,
                tracker::attach,
                countdown::attach,
                pins::attach,
                seal::attach,
                body::update,
                compass::update,
                tracker::update,
                countdown::update,
                pins::update,
                seal::update,
            )
                .chain()
                .after(MinimapSystems)
                .run_if(in_state(AppState::InGame)),
        );
        app.add_systems(OnExit(AppState::InGame), |mut t: ResMut<HudTracker>, mut c: ResMut<HudCountdown>| {
            *t = HudTracker::default();
            *c = HudCountdown::default();
        });
    }
}

/// Every piece put up and drawn once, for the pictures (`hud::sheet`).
pub(crate) fn draw_once(world: &mut World) {
    let mut chain = Schedule::default();
    chain.add_systems(
        (
            (body::attach, compass::attach, tracker::attach, countdown::attach),
            (body::update, compass::update, tracker::update, countdown::update),
        )
            .chain(),
    );
    chain.run(world);
}

/// The snapshot's parts the pieces use: you (place and heading) and the marks.
pub(crate) struct Marks {
    pub pos: Vec3,
    /// Radians, the minimap's convention (0 looks north, −Z; it grows turning left).
    pub yaw: f32,
    pub list: Vec<Mark>,
}

/// One place to point at.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Mark {
    pub key: String,
    pub label: String,
    pub at: Vec3,
    pub color: Color,
    pub extract: bool,
}

/// What the pieces may mark this frame: the mode's objectives and the extraction map's extracts (open ones in the
/// extract colour, shut ones dimmed). Never another player.
pub(crate) fn marks(snap: &Snap) -> Option<Marks> {
    let data = snap.data.as_ref()?;
    let me = data.me.as_ref()?;
    let mut list = Vec::new();
    for (i, o) in data.objectives.iter().enumerate() {
        list.push(Mark { key: format!("o{i}"), label: o.label.clone(), at: o.at, color: o.color, extract: false });
    }
    for (i, e) in data.extracts.iter().enumerate() {
        let color = if e.open { crate::ui_kit::ALLY } else { crate::ui_kit::ON_INK_LOW };
        list.push(Mark { key: format!("x{i}"), label: e.name.to_uppercase(), at: e.at, color, extract: true });
    }
    Some(Marks { pos: me.pos, yaw: me.yaw, list })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file parses, the disk copy is the built-in one, and nonsense is refused.
    #[test]
    fn hud_data_parses_and_refuses_nonsense() {
        let d = HudData::parse(EMBEDDED).unwrap();
        assert!(d.compass.enabled && d.compass.px_per_deg > 0.0);
        let disk = std::fs::read_to_string(crate::config::assets_root().join("data").join("hud.ron")).unwrap();
        assert_eq!(HudData::parse(&disk).unwrap(), d);
        let broken = EMBEDDED.replace("px_per_deg: 6.0", "px_per_deg: 0.0");
        assert!(HudData::parse(&broken).is_err());
        let broken = EMBEDDED.replace("max_m: 600.0", "max_m: 1.0");
        assert!(HudData::parse(&broken).is_err());
    }

    /// The pieces' systems have no clashing queries (Bevy checks them when they first run) and do nothing without a
    /// match or a HUD.
    #[test]
    fn the_systems_run_without_clashes() {
        let mut app = App::new();
        app.init_resource::<Snap>()
            .init_resource::<HudTracker>()
            .init_resource::<HudCountdown>()
            .init_resource::<crate::screens::Screens>()
            .init_resource::<UiScale>()
            .init_resource::<Time>();
        app.add_systems(
            Update,
            (
                body::attach,
                compass::attach,
                tracker::attach,
                countdown::attach,
                pins::attach,
                seal::attach,
                body::update,
                compass::update,
                tracker::update,
                countdown::update,
                pins::update,
                seal::update,
            )
                .chain(),
        );
        app.update();
        app.update();
    }

    #[test]
    fn distances_read_in_metres_then_kilometres() {
        assert_eq!(metres(38.4), "38 m");
        assert_eq!(metres(999.4), "999 m");
        assert_eq!(metres(1234.0), "1.2 km");
        assert_eq!(ground_distance(Vec3::ZERO, Vec3::new(3.0, 50.0, 4.0)), 5.0, "height left out");
    }
}
