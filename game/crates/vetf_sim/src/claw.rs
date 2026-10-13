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
//! SCRAP CLAW is melee only (DIRECTION_LOG 34: no guns; its primary fire swipes too) and spends **energy**
//! ([`ClawAbilities`], [`ClawState::step_abilities`]): a pool that refills on its own, quickly, after a short pause
//! since it was last spent, and pays for
//! - **the speed burst**, while the frame's ability key is held: faster, draining the pool (Genji-like);
//! - **the claw guard**, while the aim button is held: the claw raised in front as a shield. Bullets from the front
//!   that meet it are blocked (the host decides, on the rewound pose: [`crate::hitbox::guard_blocks`]), each blocked
//!   bullet costs a chunk of energy ([`ClawState::block`]); it drains while up, slows the robot and stops the swipe,
//!   and once it drops it rests a moment before it can rise again.
//!
//! Both stop when the pool is empty, and need a fresh press to start again. A frame's `abilities: None` switches them
//! off (a later mode may give the claw a tankier body instead).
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

/// The claw passive (`frames.ron` `Claw((swipe: ..., pry_speed_mult: ..., abilities: ...))`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClawSpec {
    pub swipe: SwipeSpec,
    /// A locked loot crate's search (its pry) takes its time divided by this ([`crate::frame::search_time_s`]).
    pub pry_speed_mult: f32,
    /// The energy, the speed burst and the guard (DIRECTION_LOG 34); None switches them off.
    #[serde(default)]
    pub abilities: Option<ClawAbilities>,
}

/// SCRAP CLAW's energy and what it pays for (DIRECTION_LOG 34).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClawAbilities {
    pub energy: EnergySpec,
    pub burst: BurstSpec,
    pub guard: GuardSpec,
}

/// The energy pool: "like mana, but fast".
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EnergySpec {
    /// The full pool (points).
    pub max: f32,
    /// After the last spend, this long before it refills (s).
    pub refill_delay_s: f32,
    /// Then empty to full in this long (s).
    pub refill_full_s: f32,
}

/// The speed burst, while the frame's ability key is held.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BurstSpec {
    /// Ground speed times this while it runs.
    pub speed_mult: f32,
    /// Energy per second while it runs (`max / drain_per_s` is the longest burst from a full pool).
    pub drain_per_s: f32,
    /// It starts only with at least this much energy.
    pub min_start: f32,
}

/// The claw guard, while the aim button is held.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GuardSpec {
    /// Energy per second while it is up.
    pub drain_per_s: f32,
    /// Energy per bullet it blocks.
    pub per_block: f32,
    /// It blocks bullets from within this many degrees either side of the robot's facing (the front arc).
    pub front_arc_deg: f32,
    /// Ground speed times this while it is up.
    pub move_mult: f32,
    /// Once it drops, this long before it can rise again (s; also the claw's way back down).
    pub cooldown_s: f32,
    /// It rises only with at least this much energy.
    pub min_start: f32,
    /// The claw takes this long to come up (s; the presentation's, and it blocks from the start).
    pub raise_s: f32,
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
        if let Some(a) = &self.abilities {
            a.validate()?;
        }
        Ok(())
    }
}

impl ClawAbilities {
    /// Every number finite and 0 or more; a pool above 0 that refills; a burst that speeds up and a guard that slows
    /// down (neither stops nor doubles), each starting within the pool; a front arc within 0-90 degrees.
    pub fn validate(&self) -> Result<(), String> {
        let (e, b, g) = (&self.energy, &self.burst, &self.guard);
        let n = [
            e.max,
            e.refill_delay_s,
            e.refill_full_s,
            b.speed_mult,
            b.drain_per_s,
            b.min_start,
            g.drain_per_s,
            g.per_block,
            g.front_arc_deg,
            g.move_mult,
            g.cooldown_s,
            g.min_start,
            g.raise_s,
        ];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("claw abilities: every number finite and 0 or more".into());
        }
        if e.max <= 0.0 || e.refill_full_s <= 0.0 {
            return Err("claw energy: max and refill_full_s above 0".into());
        }
        if !(1.0..=2.0).contains(&b.speed_mult) || b.drain_per_s <= 0.0 || b.min_start > e.max {
            return Err("claw burst: speed_mult within 1-2, drain_per_s above 0, min_start within the pool".into());
        }
        if !(0.2..=1.0).contains(&g.move_mult) || g.front_arc_deg > 90.0 || g.min_start > e.max {
            return Err(
                "claw guard: move_mult within 0.2-1, front_arc_deg within 0-90, min_start within the pool".into()
            );
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------- the swipe

/// A player's claw: the swipe in progress and the cooldown, the energy, the burst and the guard (deterministic: the
/// owner predicts it, the host runs it, everyone sees it replicated in [`crate::items::ItemState::claw`]).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ClawState {
    /// Ticks since the swipe in progress started (0 on the tick of the press); `None` between swipes.
    pub swipe: Option<u16>,
    /// Ticks left before another swipe can start (it counts down once a swipe is over).
    pub cooldown: u16,
    /// Swipes started this life (wrapping): a change is a new swipe (the presentation's and the sound's cue).
    pub count: u16,
    /// Energy spent from the full pool (0: full, the spawn's state); [`ClawState::energy`] is what is left.
    #[serde(default)]
    pub spent: f32,
    /// Ticks before the pool starts refilling (set at each spend).
    #[serde(default)]
    pub refill_wait: u16,
    /// Ticks since the speed burst started; `None` while it is off.
    #[serde(default)]
    pub burst: Option<u16>,
    /// Ticks since the guard rose; `None` while it is down.
    #[serde(default)]
    pub guard: Option<u16>,
    /// Ticks left before the guard can rise again (it counts down once it drops).
    #[serde(default)]
    pub guard_rest: u16,
    /// Bullets the guard blocked this life (wrapping): the presentation's cue.
    #[serde(default)]
    pub blocks: u16,
    /// The burst (bit 0) and the guard (bit 1) ran the pool empty: they wait for their key to be let go.
    #[serde(default)]
    pub spent_out: u8,
}

/// What the energy did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbilityEvents {
    /// The speed burst started (its hiss and the steam puff).
    pub burst_started: bool,
    /// The guard rose / dropped.
    pub guard_raised: bool,
    pub guard_dropped: bool,
}

const OUT_BURST: u8 = 1;
const OUT_GUARD: u8 = 2;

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

    /// Energy left (`max` when full).
    pub fn energy(&self, spec: &EnergySpec) -> f32 {
        (spec.max - self.spent).clamp(0.0, spec.max)
    }

    /// The energy left as a share of the pool (the HUD's bar).
    pub fn energy_frac(&self, spec: &EnergySpec) -> f32 {
        self.energy(spec) / spec.max.max(1e-6)
    }

    fn spend(&mut self, spec: &EnergySpec, amount: f32, tick_hz: u32) {
        self.spent = (self.spent + amount.max(0.0)).min(spec.max);
        self.refill_wait = secs_to_ticks(spec.refill_delay_s, tick_hz);
    }

    /// One tick of the energy (before the movement, which the burst and the guard change). `burst_held`: the frame's
    /// ability key; `guard_held`: the aim button; `free`: the claw may do something (not mantling, no item in use, no
    /// throw in hand). The guard rises with the button held, once rested, with `min_start` energy and no swipe running;
    /// it drops when let go, when the hands get busy or the pool runs out, then rests `cooldown_s`. The burst runs with
    /// its key held and the guard down, from `min_start` energy, until let go or the pool runs out. Running a pool out
    /// needs the key let go before it starts again. The pool refills `refill_delay_s` after the last spend.
    pub fn step_abilities(
        &mut self,
        spec: &ClawAbilities,
        burst_held: bool,
        guard_held: bool,
        free: bool,
        tick_hz: u32,
    ) -> AbilityEvents {
        let mut ev = AbilityEvents::default();
        let dt = 1.0 / tick_hz.max(1) as f32;
        let (e, b, g) = (&spec.energy, &spec.burst, &spec.guard);
        if !burst_held {
            self.spent_out &= !OUT_BURST;
        }
        if !guard_held {
            self.spent_out &= !OUT_GUARD;
        }
        let empty = |s: &Self| s.energy(e) <= 1e-4;
        let mut spending = false;
        // The guard.
        if let Some(t) = self.guard {
            if !guard_held || !free || empty(self) {
                if empty(self) {
                    self.spent_out |= OUT_GUARD;
                }
                self.guard = None;
                self.guard_rest = secs_to_ticks(g.cooldown_s, tick_hz);
                ev.guard_dropped = true;
            } else {
                self.guard = Some(t.saturating_add(1));
                self.spend(e, g.drain_per_s * dt, tick_hz);
                spending = true;
            }
        } else if self.guard_rest > 0 {
            self.guard_rest -= 1;
        } else if guard_held
            && free
            && self.swipe.is_none()
            && self.spent_out & OUT_GUARD == 0
            && self.energy(e) >= g.min_start.max(1e-3)
        {
            self.guard = Some(0);
            self.spend(e, g.drain_per_s * dt, tick_hz);
            spending = true;
            ev.guard_raised = true;
        }
        // The burst (not behind a raised guard).
        if let Some(t) = self.burst {
            if !burst_held || self.guard.is_some() || empty(self) {
                if empty(self) {
                    self.spent_out |= OUT_BURST;
                }
                self.burst = None;
            } else {
                self.burst = Some(t.saturating_add(1));
                self.spend(e, b.drain_per_s * dt, tick_hz);
                spending = true;
            }
        } else if burst_held
            && self.guard.is_none()
            && self.spent_out & OUT_BURST == 0
            && self.energy(e) >= b.min_start.max(1e-3)
        {
            self.burst = Some(0);
            self.spend(e, b.drain_per_s * dt, tick_hz);
            spending = true;
            ev.burst_started = true;
        }
        // The refill, after the pause.
        if !spending {
            if self.refill_wait > 0 {
                self.refill_wait -= 1;
            } else {
                self.spent = (self.spent - e.max / e.refill_full_s.max(1e-3) * dt).max(0.0);
            }
        }
        ev
    }

    /// The host: the raised guard blocked a bullet; it costs `per_block` energy (and restarts the refill's pause).
    /// The guard drops on the next tick if that ran the pool out.
    pub fn block(&mut self, spec: &ClawAbilities, tick_hz: u32) {
        self.spend(&spec.energy, spec.guard.per_block, tick_hz);
        self.blocks = self.blocks.wrapping_add(1);
    }

    /// Ground speed times this from the burst and the guard (1 with neither).
    pub fn speed_mult(&self, spec: &ClawAbilities) -> f32 {
        let mut m = 1.0;
        if self.burst.is_some() {
            m *= spec.burst.speed_mult;
        }
        if self.guard.is_some() {
            m *= spec.guard.move_mult;
        }
        m
    }

    /// How far up the guard is (0..1): rising over `raise_s` once raised, falling back over the rest once dropped.
    /// What the presentation poses the claw by.
    pub fn guard_up(&self, spec: &GuardSpec, tick_hz: u32) -> f32 {
        let hz = tick_hz.max(1) as f32;
        match self.guard {
            Some(t) => ((t as f32 + 1.0) / (spec.raise_s * hz).max(1.0)).min(1.0),
            None => {
                let rest = (spec.cooldown_s * hz).max(1.0);
                (self.guard_rest as f32 / rest).clamp(0.0, 1.0)
            }
        }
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
