//! A map's environment acting on players and bullets: water, currents, steam, a frame's seal (DIRECTION_LOG 58: deep
//! water shorts a frame; DIRECTION_LOG 60: LANTERN REEF's deep water slows and, once the seal runs out, hurts).
//!
//! A map that has an environment answers three questions through its [`EnvHooks`] (`crate::maps::env_hooks`, by map
//! id; a map without hooks is neutral everywhere):
//!
//! - [`EnvHooks::at`]: for a player's feet (Bevy frame) at a raid moment, a [`MapEnv`]: a [`MoveEffect`] (speed and
//!   gravity multipliers, a terminal sink speed, no jetpack / slide / sprint, fall damage on or off, a push such as a
//!   current or a steam jet), damage over time (shield first, or health only), and whether the spot drains the frame's
//!   seal ([`MapEnv::exposed`]).
//! - [`EnvHooks::seal`]: the map's seal rules ([`SealSpec`]): how long a frame's seal holds while exposed, how fast it
//!   refills out of exposure, and what the short does to health once it is spent.
//! - [`EnvHooks::water_along`]: the water along a bullet's ray ([`WaterRay`]): its spans and the map's bullet rules
//!   ([`BulletWater`]); `crate::penetration::PenetrationFile::trace` takes the loss and the stop off every shot.
//!
//! Where it is applied, identically on the host and in client prediction: `Level::pose_raid` stamps the raid moment and
//! the map's hooks on the collision world each tick; `crate::player::step` reads [`MapEnv`] at the feet, folds its
//! [`MoveEffect`] into the controller's `MoveModifiers`, advances the seal (`MoveState::seal_spent_s`, predicted and
//! replicated with the move) and reports the tick's damage as [`HazardHurt`] (`PlayerEvents::hazard`), which the host
//! applies with [`apply_hurt`]. Every number is the map's data (its RON); nothing here is tuned.

use crate::combat::{HaloSpec, HaloState, Health, HpOutcome};
use crate::data::SpillToTorso;
use crate::raid_clock::RaidTime;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What the environment does to a player's movement this tick. [`MoveEffect::NONE`] changes nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveEffect {
    /// Multiplies every ground speed.
    pub speed_mult: f32,
    /// Multiplies gravity in the air (and against the jetpack): below 1, floaty jumps.
    pub gravity_mult: f32,
    /// The fastest a player sinks (m/s), if the environment caps it below the movement data's terminal speed.
    pub terminal_mps: Option<f32>,
    pub no_jetpack: bool,
    pub no_slide: bool,
    pub no_sprint: bool,
    /// Landings hurt as usual. Off (under water): no fall damage, and a fall through it does not count.
    pub fall_damage: bool,
    /// A push (m/s, Bevy frame) moving the player with it on top of their own movement: a current, a steam jet. On the
    /// ground only its level part moves them; in the air all of it.
    pub push: Vec3,
}

impl MoveEffect {
    pub const NONE: MoveEffect = MoveEffect {
        speed_mult: 1.0,
        gravity_mult: 1.0,
        terminal_mps: None,
        no_jetpack: false,
        no_slide: false,
        no_sprint: false,
        fall_damage: true,
        push: Vec3::ZERO,
    };
}

impl Default for MoveEffect {
    fn default() -> Self {
        Self::NONE
    }
}

/// A frame's seal against the environment (DIRECTION_LOG 60): it holds `seal_s` seconds of exposure (deep water);
/// once spent, the short does `hp_per_s` to health (never the shield). Out of exposure it refills from empty in
/// `recover_s`. A map's data (LANTERN REEF: `water.deep`'s `deep_seal_s`, `deep_seal_recover_s`,
/// `deep_shorts_hp_per_s`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SealSpec {
    pub seal_s: f32,
    pub recover_s: f32,
    pub hp_per_s: f32,
}

impl SealSpec {
    /// How full the seal is (1 full, 0 spent) after `spent_s` seconds of it were used.
    pub fn fraction(&self, spent_s: f32) -> f32 {
        if self.seal_s <= 0.0 {
            if spent_s > 0.0 { 0.0 } else { 1.0 }
        } else {
            (1.0 - spent_s / self.seal_s).clamp(0.0, 1.0)
        }
    }
}

/// What a map's environment does to a player at one spot and moment ([`EnvHooks::at`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MapEnv {
    pub movement: MoveEffect,
    /// Damage a second the shield takes first (its torso arc), the rest to health: steam, a surge, water over the head.
    pub shield_first_hp_s: f32,
    /// Damage a second straight to health, past the shield.
    pub health_only_hp_s: f32,
    /// The spot drains the frame's seal (deep water); see [`SealSpec`].
    pub exposed: bool,
}

impl MapEnv {
    pub const NONE: MapEnv =
        MapEnv { movement: MoveEffect::NONE, shield_first_hp_s: 0.0, health_only_hp_s: 0.0, exposed: false };
}

/// What the environment did to a player this tick (`crate::player::PlayerEvents::hazard`); the host applies it
/// ([`apply_hurt`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HazardHurt {
    /// Damage the shield takes first.
    pub shield_first: f32,
    /// Damage to health only (the seal's short and the like).
    pub health_only: f32,
}

impl HazardHurt {
    pub fn any(&self) -> bool {
        self.shield_first > 0.0 || self.health_only > 0.0
    }
}

/// One tick of the environment on a player: their seal (`spent_s`, seconds of it used; 0 = full) drains while
/// `env.exposed` and refills otherwise (`seal`: the map's rules; none: the seal is always full), and the tick's damage:
/// the spot's damage over time plus the short once the seal is spent (only the part of the tick past the seal).
pub fn tick(env: &MapEnv, seal: Option<&SealSpec>, spent_s: &mut f32, dt: f32) -> HazardHurt {
    let mut hurt = HazardHurt { shield_first: env.shield_first_hp_s * dt, health_only: env.health_only_hp_s * dt };
    match seal {
        Some(s) if env.exposed => {
            let before = *spent_s;
            let after = before + dt;
            let over = (after - s.seal_s.max(before)).clamp(0.0, dt);
            hurt.health_only += s.hp_per_s * over;
            *spent_s = after.min(s.seal_s.max(0.0));
        }
        Some(s) => {
            let rate = if s.recover_s > 0.0 { s.seal_s / s.recover_s } else { f32::INFINITY };
            *spent_s = (*spent_s - rate * dt).max(0.0);
        }
        None => *spent_s = 0.0,
    }
    hurt
}

/// The host applies a tick's environmental damage: the shield-first part to the torso arc while it holds (as the
/// battle royale's circle does), the rest and the health-only part to torso health (limbs untouched). Any shield taken
/// delays its regen. The outcome says whether it killed.
pub fn apply_hurt(
    hurt: HazardHurt,
    spec: &HaloSpec,
    halo: &mut HaloState,
    health: &mut Health,
    spill: &SpillToTorso,
) -> HpOutcome {
    let mut to_health = hurt.health_only.max(0.0);
    let shield_part = hurt.shield_first.max(0.0);
    let soaked = halo.shield.torso.clamp(0.0, shield_part);
    if soaked > 0.0 {
        halo.shield.torso -= soaked;
        let broke = halo.shield.torso <= 0.0;
        if broke {
            halo.shield.torso = 0.0;
        }
        halo.on_damaged(spec, broke);
    }
    to_health += shield_part - soaked;
    health.apply(Zone::Torso, to_health, spill)
}

/// A map's rules for bullets in its water (LANTERN REEF: `water.bullet_loss_per_m`, `water.bullet_stop_m`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BulletWater {
    /// The share of a bullet's damage lost per metre of water it flies through.
    pub loss_per_m: f32,
    /// It stops after this many metres of water.
    pub stop_m: f32,
}

/// The water along a ray ([`EnvHooks::water_along`]): the spans (distances along the ray, sorted, not overlapping)
/// and the map's rules for bullets in it.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterRay {
    pub spans: Vec<(f32, f32)>,
    pub rules: BulletWater,
}

impl WaterRay {
    /// Where a bullet flying `end` metres along the ray stops in the water, if it does, and the share of its damage the
    /// water up to where it ends leaves it.
    pub fn effect(&self, end: f32) -> (Option<f32>, f32) {
        let mut wet = 0.0;
        for &(a, b) in &self.spans {
            if a >= end {
                break;
            }
            let b = b.min(end);
            let len = (b - a).max(0.0);
            if wet + len >= self.rules.stop_m {
                let stop = a + (self.rules.stop_m - wet).max(0.0);
                return (Some(stop), self.left(self.rules.stop_m));
            }
            wet += len;
        }
        (None, self.left(wet))
    }

    /// The damage left after `metres` of water.
    fn left(&self, metres: f32) -> f32 {
        (1.0 - self.rules.loss_per_m * metres).clamp(0.0, 1.0)
    }
}

/// Water spans along a ray from a point test, sampled every `step` metres from `origin` along `dir` (unit) up to `len`
/// (a map with a water-line query builds its [`EnvHooks::water_along`] on this). Stops sampling once `stop_m` of water
/// is found (nothing flies further).
pub fn sample_water(
    origin: Vec3,
    dir: Vec3,
    len: f32,
    step: f32,
    stop_m: f32,
    wet: impl Fn(Vec3) -> bool,
) -> Vec<(f32, f32)> {
    let step = step.max(0.05);
    let mut spans: Vec<(f32, f32)> = Vec::new();
    let (mut open, mut total) = (None::<f32>, 0.0);
    let mut d = 0.0;
    while d <= len {
        let here = wet(origin + dir * d);
        match (here, open) {
            (true, None) => open = Some(d),
            (false, Some(a)) => {
                spans.push((a, d));
                total += d - a;
                open = None;
            }
            _ => {}
        }
        if let Some(a) = open
            && total + (d - a) > stop_m
        {
            break;
        }
        d += step;
    }
    if let Some(a) = open {
        spans.push((a, d.min(len).max(a)));
    }
    spans
}

/// The hooks a map has (`crate::maps::env_hooks`, by map id). All `None`: a neutral map. Not
/// comparable: function pointers have no meaningful equality.
#[derive(Debug, Clone, Copy, Default)]
pub struct EnvHooks {
    /// The environment at a player's feet (Bevy frame) at a raid moment.
    pub at: Option<fn(Vec3, &RaidTime) -> MapEnv>,
    /// The map's seal rules, if exposure means anything on it.
    pub seal: Option<SealSpec>,
    /// The water along a bullet's ray: `(origin, dir (unit), length, raid moment)`; `None` when the ray stays dry.
    pub water_along: Option<fn(Vec3, Vec3, f32, &RaidTime) -> Option<WaterRay>>,
}

impl EnvHooks {
    /// The environment at `feet` (neutral without a hook).
    pub fn env_at(&self, feet: Vec3, raid: &RaidTime) -> MapEnv {
        self.at.map_or(MapEnv::NONE, |f| f(feet, raid))
    }

    /// The water along a ray (none without a hook).
    pub fn water(&self, origin: Vec3, dir: Vec3, len: f32, raid: &RaidTime) -> Option<WaterRay> {
        self.water_along.and_then(|f| f(origin, dir, len, raid))
    }
}

/// What the collision world carries between `Level::pose_raid` and the simulation: the raid moment and the map's hooks.
#[derive(Debug, Clone, Copy, Default)]
pub struct EnvStamp {
    pub raid: RaidTime,
    pub hooks: EnvHooks,
}

#[cfg(test)]
#[path = "map_env_tests.rs"]
mod tests;
