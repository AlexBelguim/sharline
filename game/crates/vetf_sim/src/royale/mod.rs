//! BATTLE ROYALE (DIRECTION_LOG 40; `design/systems/BATTLE_ROYALE.md`): a solo test mode for Landfall Valley. Last robot
//! standing wins and nobody respawns. Players pick a landing spot, drop in a pod with their frame and a pistol, find
//! the rest, and a circle closes in six phases with heavy damage outside it.
//!
//! The engine-free rules, shared by the host and the clients and tested here:
//! - [`RoyaleFile`]: `game/assets/data/battle_royale.ron`, every number of the mode;
//! - [`circle`]: the circle's phases, where each next circle goes, and the damage outside;
//! - [`landing`]: where a pod may land (open ground), spreading pods that picked nearly the same spot, and the pod's
//!   fall;
//! - [`standings`]: placements and the last-alive win;
//! - [`nav`] and [`bot`]: a coarse walkable grid of the open map, and where the bots go on it;
//! - [`loot`]: where the loot boxes and ground spots stand on the map (the boxes themselves are `loot_boxes.ron`'s).

pub mod bot;
pub mod circle;
pub mod extenders;
pub mod landing;
pub mod loot;
pub mod nav;
pub mod standings;

#[cfg(test)]
mod map_tests;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::path::Path;

pub use circle::{Circle, CircleNow, CirclePlan, CircleStage};

/// The host's CIRCLE SPEED lobby setting: every wait and shrink of the circle scaled (`battle_royale.ron`
/// `circle.speeds`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CircleSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl CircleSpeed {
    pub const ALL: [CircleSpeed; 3] = [CircleSpeed::Slow, CircleSpeed::Normal, CircleSpeed::Fast];
}

/// `battle_royale.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoyaleFile {
    /// Seconds to pick a landing spot.
    pub pick_s: f32,
    pub drop: DropSpec,
    pub landing: LandingRules,
    pub circle: CircleSpec,
    pub start: StartKit,
    pub lobby: LobbySpec,
    /// The end board's seconds before everyone goes back to the lobby.
    pub end_s: f32,
    /// How the bots roam (`bot`, `nav`).
    pub bots: bot::BotsSpec,
    /// Where the loot is (`loot`).
    pub loot: loot::LootPlan,
    /// Magazines or loose rounds (DESIGN_DELTAS 98). Omitted: magazines, as in extraction.
    #[serde(default)]
    pub ammo: RoyaleAmmo,
    /// Where the MAG EXTENDERS lie (design/systems/BR_MAG_UPGRADE.md; `extenders`). Omitted: none.
    #[serde(default)]
    pub extenders: extenders::ExtenderDrops,
}

/// Ammo in the battle royale (DESIGN_DELTAS 98; the user: "in the battle royal lets just skip magazines").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoyaleAmmo {
    /// No magazines: each gun holds its own magazine (its default one's capacity), rounds are loose in the inventory and
    /// a reload takes them from there. Loot rolled in the match never holds a magazine.
    pub loose_rounds: bool,
    /// With loose rounds, a looted gun's own magazine holds this share of its capacity (min, max; rolled per gun).
    pub looted_gun_fill: (f32, f32),
}

impl Default for RoyaleAmmo {
    fn default() -> Self {
        Self { loose_rounds: false, looted_gun_fill: (0.3, 0.6) }
    }
}

/// The drop pod's fall (see [`landing::PodFall`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DropSpec {
    pub fall_s: f32,
    pub start_height_m: f32,
    /// How far across the ground from its landing spot the pod starts.
    pub slant_m: f32,
    /// The compass bearing the pods come in from (0 north, 90 east).
    pub from_deg: f32,
    /// The retro thrusters brake the pod over this last stretch.
    pub brake_height_m: f32,
    /// How fast it hits the ground.
    pub impact_speed_mps: f32,
    /// From the impact until the frame steps out and plays.
    pub step_out_s: f32,
    /// Where the frame steps out: this far in front of the pod.
    pub step_out_m: f32,
}

impl DropSpec {
    /// From the launch to the frame stepping out.
    pub fn total_s(&self) -> f32 {
        self.fall_s + self.step_out_s
    }
}

/// Where a pod may land (see [`landing`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LandingRules {
    pub max_slope_deg: f32,
    pub pod_radius_m: f32,
    pub pod_height_m: f32,
    pub min_spacing_m: f32,
    pub search_step_m: f32,
    pub search_radius_m: f32,
    pub edge_margin_m: f32,
    pub open_sky_m: f32,
}

/// One phase of the circle: wait, then shrink to `radius_m`; `damage_per_s` outside while it runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhaseSpec {
    pub wait_s: f32,
    pub shrink_s: f32,
    pub radius_m: f32,
    pub damage_per_s: f32,
}

/// A CIRCLE SPEED's label and time factor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedSpec {
    pub speed: CircleSpeed,
    pub label: String,
    pub time_mult: f32,
}

/// The start circle fitted to the lobby (DIRECTION_LOG 47: "make it so the battle royal is actualy fun and playble"):
/// a few robots on the whole map hardly meet. See [`circle::fitted_start`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FitSpec {
    /// The start circle's radius is this times the square root of the robots in the match (each robot gets the
    /// same ground whatever the lobby), no less than `min_radius_m` and no more than the whole map.
    pub per_robot_radius_m: f32,
    pub min_radius_m: f32,
    /// The first phases whose circle is not clearly smaller than the start (their radius at least this share of
    /// it) are left out: the match starts at the first phase that shrinks it for real.
    pub skip_within: f32,
    /// Loot is laid inside the start circle and this far past it.
    pub loot_margin_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CircleSpec {
    pub start_margin_m: f32,
    /// None: the start circle is always the whole map.
    #[serde(default)]
    pub fit: Option<FitSpec>,
    pub phases: Vec<PhaseSpec>,
    /// The damage skips the halo (it goes straight to the torso's health).
    pub bypass_halo: bool,
    /// The damage comes in pulses this far apart.
    pub tick_s: f32,
    pub speeds: Vec<SpeedSpec>,
}

impl CircleSpec {
    /// A speed's time factor (1 for one the file leaves out).
    pub fn time_mult(&self, speed: CircleSpeed) -> f32 {
        self.speeds.iter().find(|s| s.speed == speed).map_or(1.0, |s| s.time_mult)
    }

    /// A speed's label ("NORMAL").
    pub fn label(&self, speed: CircleSpeed) -> String {
        self.speeds
            .iter()
            .find(|s| s.speed == speed)
            .map_or_else(|| format!("{speed:?}").to_uppercase(), |s| s.label.clone())
    }

    /// Seconds from the landing to a closed last circle at `speed`.
    pub fn total_s(&self, speed: CircleSpeed) -> f32 {
        self.phases.iter().map(|p| p.wait_s + p.shrink_s).sum::<f32>() * self.time_mult(speed)
    }
}

/// What every frame drops with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartKit {
    /// The pistol of a loadout that picked none (a `weapons.ron` sidearm).
    pub sidearm: String,
    /// Magazines of standard rounds for it.
    pub start_mags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbySpec {
    pub default_bots: u8,
    pub max_bots: u8,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/battle_royale.ron");

impl RoyaleFile {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/battle_royale.ron is valid")
    }

    /// Parse and check `battle_royale.ron`'s text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: RoyaleFile = ron::from_str(text).map_err(|e| format!("battle_royale.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    /// `battle_royale.ron` from a data folder (tuned without a rebuild), else the built-in copy (and why).
    pub fn load(data_dir: &Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(data_dir.join("battle_royale.ron")).map(|t| Self::parse(&t)) {
            Ok(Ok(f)) => (f, None),
            Ok(Err(e)) => (Self::embedded(), Some(e)),
            Err(_) => (Self::embedded(), None),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        let bad = |m: &str| Err(format!("battle_royale.ron: {m}"));
        let pos = |x: f32| x.is_finite() && x > 0.0;
        let non_neg = |x: f32| x.is_finite() && x >= 0.0;
        let d = &self.drop;
        if !(pos(self.pick_s) && pos(d.fall_s) && pos(d.start_height_m) && non_neg(d.slant_m) && non_neg(d.step_out_s))
        {
            return bad("pick_s, the drop's fall_s and start_height_m above 0; slant_m and step_out_s 0 or more");
        }
        if !(pos(d.brake_height_m) && d.brake_height_m < d.start_height_m && non_neg(d.impact_speed_mps)) {
            return bad("drop: brake_height_m above 0 and under start_height_m, impact_speed_mps 0 or more");
        }
        if landing::PodFall::new(d).is_none() {
            return bad(
                "drop: the pod cannot fall that far that fast in fall_s (raise fall_s or lower the impact speed)",
            );
        }
        if !(non_neg(d.step_out_m) && d.from_deg.is_finite()) {
            return bad("drop: step_out_m 0 or more, from_deg finite");
        }
        let l = &self.landing;
        let slope_ok = l.max_slope_deg.is_finite() && l.max_slope_deg > 0.0 && l.max_slope_deg < 60.0;
        if !(slope_ok
            && pos(l.pod_radius_m)
            && pos(l.pod_height_m)
            && non_neg(l.min_spacing_m)
            && pos(l.search_step_m)
            && l.search_radius_m >= l.search_step_m
            && non_neg(l.edge_margin_m)
            && pos(l.open_sky_m))
        {
            return bad("landing: a slope in (0, 60) degrees, a pod size, spacing, search step <= radius, margins");
        }
        let c = &self.circle;
        if c.phases.is_empty() || c.phases.len() > 16 {
            return bad("circle: 1 to 16 phases");
        }
        if !non_neg(c.start_margin_m) || !pos(c.tick_s) {
            return bad("circle: start_margin_m 0 or more, tick_s above 0");
        }
        if let Some(f) = c.fit
            && !(pos(f.per_robot_radius_m)
                && pos(f.min_radius_m)
                && f.skip_within.is_finite()
                && f.skip_within > 0.0
                && f.skip_within <= 1.0
                && non_neg(f.loot_margin_m))
        {
            return bad("circle.fit: radii above 0, skip_within in (0, 1], loot_margin_m 0 or more");
        }
        for (i, p) in c.phases.iter().enumerate() {
            if !(non_neg(p.wait_s) && pos(p.shrink_s) && non_neg(p.radius_m) && non_neg(p.damage_per_s)) {
                return bad("circle: every phase needs wait_s >= 0, shrink_s > 0, radius_m >= 0, damage_per_s >= 0");
            }
            if i > 0 && p.radius_m > c.phases[i - 1].radius_m {
                return bad("circle: each phase's circle is no bigger than the one before");
            }
            if i > 0 && p.damage_per_s < c.phases[i - 1].damage_per_s {
                return bad("circle: the damage outside never drops from one phase to the next");
            }
        }
        for s in CircleSpeed::ALL {
            if !c.speeds.iter().any(|x| x.speed == s) {
                return bad("circle: speeds needs Slow, Normal and Fast");
            }
        }
        if c.speeds.iter().any(|s| !pos(s.time_mult) || s.label.trim().is_empty()) {
            return bad("circle: every speed needs a label and a time_mult above 0");
        }
        if self.start.sidearm.trim().is_empty() || self.start.start_mags == 0 {
            return bad("start: a sidearm and at least one magazine");
        }
        let (lo, hi) = self.ammo.looted_gun_fill;
        if !(lo.is_finite() && hi.is_finite() && (0.0..=1.0).contains(&lo) && (lo..=1.0).contains(&hi)) {
            return bad("ammo: looted_gun_fill is (min, max), shares of a magazine within 0-1, min <= max");
        }
        if self.lobby.default_bots > self.lobby.max_bots {
            return bad("lobby: default_bots within max_bots");
        }
        if !pos(self.end_s) {
            return bad("end_s above 0");
        }
        self.bots.validate()?;
        self.extenders.validate().map_err(|e| format!("battle_royale.ron: {e}"))?;
        self.loot.validate()
    }

    /// Cross-checks against the game's data: the start pistol is a sidearm players can carry.
    pub fn validate_with(&self, data: &crate::GameData) -> Result<(), String> {
        match data.weapon(&self.start.sidearm) {
            Some(w) if w.is_sidearm() && !w.hidden => {}
            _ => {
                return Err(format!(
                    "battle_royale.ron: start.sidearm {} is no sidearm players can carry",
                    self.start.sidearm
                ));
            }
        }
        for f in &self.bots.finds {
            if let Some((id, _)) = f.heals.iter().find(|(id, _)| data.items.index(id).is_none()) {
                return Err(format!("battle_royale.ron: bots.finds names {id}, no healing item"));
            }
            if f.halo_tier as usize > data.rules.deathmatch_loadout.armor.len() {
                return Err(format!("battle_royale.ron: bots.finds halo_tier {} is past the armor tiers", f.halo_tier));
            }
        }
        self.extenders.validate_with(data)
    }
}
