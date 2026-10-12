//! SCRAP CLAW's crane claw (DIRECTION_LOG 30; the frame is `frames.ron` `scrap_claw`, its passive `Claw`). The claw
//! is the robot's left arm, a separate arm from the gun's, so it works with a gun drawn:
//!
//! - **The swipe** on the Melee key: a short hydraulic wind-up (the hiss), then the arm sweeps across the view and
//!   lands once, `hit_s` after the press, on the nearest enemy hitbox within `reach_m` of the eye anywhere across
//!   `arc_deg` ([`swipe_target`]); then a cooldown. Only the claw frame swipes: on other frames the key does nothing.
//!   The swipe's state is [`ClawState`], kept in [`crate::items::ItemState::claw`] (the hands' state), so the owner
//!   predicts it and everyone sees it replicated: [`ClawState::since_s`] is the presentation's clock.
//! - **The hit** is the host's, lag-compensated like a hitscan claim ([`crate::hitbox::validate_claim`]): the victims
//!   are rewound to where the attacker saw them ([`rewound_targets`]: the attacker's tick less their interpolation
//!   delay, at most `max_rewind_s` back). Its damage goes through the zone's halo arc first and then health, like a
//!   blast's (`grenade::blast_hit`).
//! - **Prying crates** faster: [`crate::frame::search_time_s`] (the container search will call it).
//!
//! Every number is `frames.ron`'s.

use crate::GameData;
use crate::hitbox::{Pose, PoseHistory};
use crate::input::view_dir;
use crate::level::Level;
use crate::weapon::secs_to_ticks;
use crate::zone::{Zone, ZoneTable};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// The claw passive (`frames.ron` `Claw((swipe: ..., pry_speed_mult: ...))`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClawSpec {
    pub swipe: SwipeSpec,
    /// A locked loot crate's search (its pry) takes its time divided by this ([`crate::frame::search_time_s`]).
    pub pry_speed_mult: f32,
}

/// The claw swipe's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SwipeSpec {
    /// The hydraulic wind-up after the press (the hiss; the claw draws back), s.
    pub windup_s: f32,
    /// Then the sweep across the view, s. The swipe takes `windup_s + swipe_s` in all.
    pub swipe_s: f32,
    /// When it lands, from the press (s; within the sweep).
    pub hit_s: f32,
    /// After a swipe is over, this long before the next can start (s).
    pub cooldown_s: f32,
    /// How far it reaches from the eye (m).
    pub reach_m: f32,
    /// How wide it sweeps, centred on the view (degrees, edge to edge).
    pub arc_deg: f32,
    /// Damage by the zone it lands on, through that zone's halo arc first and then health.
    pub damage: ZoneTable<f32>,
}

/// The swipe's rays are at most this far apart across its arc (degrees): about 17 cm at 2 m, under a head's width.
pub const RAY_STEP_DEG: f32 = 5.0;

impl SwipeSpec {
    /// The whole swipe (wind-up and sweep), in ticks (at least one).
    pub fn total_ticks(&self, tick_hz: u32) -> u16 {
        secs_to_ticks(self.windup_s + self.swipe_s, tick_hz).max(1)
    }

    /// The tick it lands on, counted from the press's tick (0).
    pub fn hit_tick(&self, tick_hz: u32) -> u16 {
        secs_to_ticks(self.hit_s, tick_hz).min(self.total_ticks(tick_hz))
    }

    /// Every number finite; the swipe takes some time, lands within its sweep, reaches 0-5 m across 0-180 degrees,
    /// and does no negative damage.
    pub fn validate(&self) -> Result<(), String> {
        let d = self.damage;
        let n = [self.windup_s, self.swipe_s, self.hit_s, self.cooldown_s, self.reach_m, self.arc_deg];
        if n.iter().chain([d.head, d.torso, d.arms, d.legs].iter()).any(|x| !x.is_finite() || *x < 0.0) {
            return Err("claw swipe: every number finite and 0 or more".into());
        }
        let lands = (self.windup_s..=self.windup_s + self.swipe_s).contains(&self.hit_s);
        if self.swipe_s <= 0.0 || !lands || self.reach_m <= 0.0 || self.reach_m > 5.0 || self.arc_deg > 180.0 {
            return Err("claw swipe: swipe_s above 0, hit_s within the sweep (windup_s .. windup_s + swipe_s), \
                        reach_m within (0, 5], arc_deg within 0-180"
                .into());
        }
        Ok(())
    }
}

impl ClawSpec {
    pub fn validate(&self) -> Result<(), String> {
        self.swipe.validate()?;
        if !(self.pry_speed_mult.is_finite() && self.pry_speed_mult > 0.0 && self.pry_speed_mult <= 5.0) {
            return Err("claw: pry_speed_mult within (0, 5]".into());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------- the swipe

/// A player's claw: the swipe in progress and the cooldown (deterministic: the owner predicts it, the host runs it,
/// everyone sees it replicated in [`crate::items::ItemState::claw`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ClawState {
    /// Ticks since the swipe in progress started (0 on the tick of the press); `None` between swipes.
    pub swipe: Option<u16>,
    /// Ticks left before another swipe can start (it counts down once a swipe is over).
    pub cooldown: u16,
    /// Swipes started this life (wrapping): a change is a new swipe (the presentation's and the sound's cue).
    pub count: u16,
}

/// What the claw did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClawEvents {
    /// A swipe started (the wind-up and its hydraulic hiss).
    pub started: bool,
    /// The swipe lands this tick: the host looks for what it meets ([`swipe_target`]).
    pub swiped: bool,
}

impl ClawState {
    /// One tick. `press`: the Melee key this tick; `can_start`: the claw is free to swipe (not mantling, no item in
    /// use). A swipe plays out (nothing cancels it), then the cooldown runs; a press meanwhile does nothing.
    pub fn step(&mut self, spec: &SwipeSpec, press: bool, can_start: bool, tick_hz: u32) -> ClawEvents {
        let mut ev = ClawEvents::default();
        if let Some(t) = self.swipe {
            let t = t.saturating_add(1);
            ev.swiped = t == spec.hit_tick(tick_hz);
            if t >= spec.total_ticks(tick_hz) {
                self.swipe = None;
                self.cooldown = secs_to_ticks(spec.cooldown_s, tick_hz);
            } else {
                self.swipe = Some(t);
            }
            return ev;
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return ev;
        }
        if press && can_start {
            self.swipe = Some(0);
            self.count = self.count.wrapping_add(1);
            ev.started = true;
            ev.swiped = spec.hit_tick(tick_hz) == 0;
        }
        ev
    }

    /// Seconds since the swipe in progress started (`None` between swipes): what the claw's animation follows
    /// (the wind-up until `windup_s`, the sweep until `windup_s + swipe_s`).
    pub fn since_s(&self, tick_hz: u32) -> Option<f32> {
        self.swipe.map(|t| t as f32 / tick_hz.max(1) as f32)
    }

    /// No swipe running and the cooldown over: the next press swipes.
    pub fn ready(&self) -> bool {
        self.swipe.is_none() && self.cooldown == 0
    }
}

// ---------------------------------------------------------------------------------------------- the hit

/// The swipe's rays: from the eye, fanned across `arc_deg` around the view's yaw at the view's pitch, at most
/// [`RAY_STEP_DEG`] apart (one ray, on the view, for an arc of 0).
pub fn swipe_rays(spec: &SwipeSpec, yaw: f32, pitch: f32) -> Vec<Vec3> {
    let arc = spec.arc_deg.clamp(0.0, 180.0);
    let n = (arc / RAY_STEP_DEG).ceil() as usize + 1;
    (0..n)
        .map(|i| {
            let off = if n == 1 { 0.0 } else { -arc * 0.5 + arc * i as f32 / (n - 1) as f32 };
            view_dir(yaw + off.to_radians(), pitch)
        })
        .collect()
}

/// Where a swipe lands ([`swipe_target`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwipeHit {
    pub victim: u64,
    pub zone: Zone,
    /// From the eye (m).
    pub dist: f32,
    /// Where on the body (the hit marker's spot).
    pub point: Vec3,
}

/// What a swipe from `eye` along the view (`yaw`, `pitch`) meets: the nearest hitbox of `targets` (each a player and
/// their pose) within `reach_m` of the eye on any of [`swipe_rays`], not behind a wall.
pub fn swipe_target(
    data: &GameData,
    level: &Level,
    spec: &SwipeSpec,
    (eye, yaw, pitch): (Vec3, f32, f32),
    targets: &[(u64, Pose)],
) -> Option<SwipeHit> {
    swipe_rays(spec, yaw, pitch)
        .into_iter()
        .filter_map(|dir| {
            let reach = level.world.raycast(eye, dir, spec.reach_m).map_or(spec.reach_m, |(d, _)| d);
            targets
                .iter()
                .filter_map(|(id, pose)| {
                    let (zone, dist) = crate::hitbox::raycast(data, pose, eye, dir, reach)?;
                    Some(SwipeHit { victim: *id, zone, dist, point: eye + dir * dist })
                })
                .min_by(|a, b| a.dist.total_cmp(&b.dist))
        })
        .min_by(|a, b| a.dist.total_cmp(&b.dist))
}

/// The tick an attacker saw the others at: the host's `tick` less the attacker's interpolation delay (`delay_ticks`,
/// fractional; 0 for the host's own player and the bots, who see everyone where they are), at most `max_rewind_s`
/// back (as a shot claim's rewind, `combat.ron` `shot_validation`).
pub fn view_tick(data: &GameData, tick: u32, delay_ticks: f32) -> f32 {
    let max = data.combat.shot_validation.max_rewind_s * data.net.tick_hz as f32;
    let delay = if delay_ticks.is_finite() { delay_ticks.clamp(0.0, max) } else { 0.0 };
    tick as f32 - delay
}

/// The swipe's lag compensation: each victim's pose at `view` (from their pose history, interpolated between ticks),
/// so the swipe meets them where the attacker saw them, as a hitscan claim does. A victim without history is left out.
pub fn rewound_targets(victims: &[(u64, &PoseHistory)], view: f32) -> Vec<(u64, Pose)> {
    victims.iter().filter_map(|(id, h)| h.sample(view).map(|p| (*id, p))).collect()
}

#[cfg(test)]
#[path = "claw_tests.rs"]
mod tests;
