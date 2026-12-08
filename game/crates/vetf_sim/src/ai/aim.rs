//! The human aim model (ENEMIES A5): a hand on a mouse, not a turret.
//!
//! 1. **Reaction**: once a target is known the view waits `reaction_s` (rolled, plus time for how far off-centre it is,
//!    plus `busy_s` when switching from another fight).
//! 2. **Flick**: the view accelerates and brakes toward the aim point (`max_turn_deg_s`, `turn_accel_deg_s2`) and lands
//!    off it by up to `flick_error_frac` of the angle travelled.
//! 3. **Settle**: that error closes over `settle_s`; the first shot may go during the settle (after `confirm_s`).
//! 4. **Tracking**: the view follows where the target was `perception_lag_s` ago, led by `lead_frac` of its velocity,
//!    plus a smooth wander that grows with the target's speed across the view and with the agent's own movement; an
//!    A-D strafe makes it overshoot.
//! 5. **Recoil**: it counters `recoil_comp` of each kick after `recoil_comp_lag_s`; the rest climbs and resets after.
//! 6. **Flinch**: a hit kicks the view and makes the wander larger for `flinch_s`.
//!
//! Angles are radians inside, degrees in the data. Pairs are (yaw, pitch) as a `Vec2`.

use super::{aim_angles, between, gauss, view_gap, wrap};
use crate::input::MAX_PITCH;
use crate::rng::SplitMix;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, TAU};

/// One skill level's aim (`bots.ron` `skills.*.aim`). Units: seconds, degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AimSpec {
    pub reaction_s: f32,
    pub reaction_spread_s: f32,
    pub off_angle_s_per_45: f32,
    pub busy_s: f32,
    pub max_turn_deg_s: f32,
    pub turn_accel_deg_s2: f32,
    pub flick_error_frac: f32,
    pub settle_s: f32,
    pub confirm_s: f32,
    pub perception_lag_s: f32,
    pub lead_frac: f32,
    pub track_noise_deg: f32,
    pub noise_per_rad_s: f32,
    pub self_move_noise_deg: f32,
    /// How slowly the wander drifts (its time constant).
    pub noise_tau_s: f32,
    pub recoil_comp: f32,
    pub recoil_comp_lag_s: f32,
    /// After a burst the uncountered climb fades with this time constant.
    pub recoil_reset_s: f32,
    /// How far up from the chest toward the head it aims (0 chest, 1 head), before distance and motion. Below 0 it aims
    /// down toward the hips by that share (-1 hips): a loose hand leaves room for the climb its recoil brings.
    pub head_bias: f32,
    pub flinch_deg: f32,
    pub flinch_s: f32,
    pub flinch_noise_mult: f32,
    /// A hit on the shield kicks this share of a hit on health.
    pub shield_flinch_frac: f32,
    /// It may keep firing at a target that went behind cover its bullets pierce for this long, at the last seen point.
    pub wallbang_s: f32,
}

impl AimSpec {
    pub fn validate(&self) -> Result<(), String> {
        let all = [
            self.reaction_s,
            self.reaction_spread_s,
            self.off_angle_s_per_45,
            self.busy_s,
            self.max_turn_deg_s,
            self.turn_accel_deg_s2,
            self.flick_error_frac,
            self.settle_s,
            self.confirm_s,
            self.perception_lag_s,
            self.lead_frac,
            self.track_noise_deg,
            self.noise_per_rad_s,
            self.self_move_noise_deg,
            self.noise_tau_s,
            self.recoil_comp,
            self.recoil_comp_lag_s,
            self.recoil_reset_s,
            self.head_bias.abs(),
            self.flinch_deg,
            self.flinch_s,
            self.flinch_noise_mult,
            self.shield_flinch_frac,
            self.wallbang_s,
        ];
        if all.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("aim: every number finite and 0 or more".into());
        }
        if self.max_turn_deg_s <= 0.0 || self.turn_accel_deg_s2 <= 0.0 || self.noise_tau_s <= 0.0 {
            return Err("aim: max_turn_deg_s, turn_accel_deg_s2 and noise_tau_s above 0".into());
        }
        if self.recoil_comp > 1.0 || self.head_bias.abs() > 1.0 || self.perception_lag_s > 0.5 {
            return Err("aim: recoil_comp at most 1, head_bias -1 to 1, perception_lag_s at most 0.5".into());
        }
        Ok(())
    }
}

/// Where the hand is in a fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// No target.
    Idle,
    /// A target is known; the hand has not moved yet.
    React { left_s: f32 },
    /// The fast move toward it.
    Flick,
    /// Closing the flick's miss.
    Settle { t: f32 },
    /// On target, following it.
    Track { t: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sample {
    t: f32,
    p: Vec3,
    v: Vec3,
}

/// This tick's aim: how far the view is from where it means to aim, and whether it may fire.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AimOut {
    /// Radians between the view and its aim point (what it believes is on target).
    pub gap: f32,
    /// Settled enough to shoot (after the flick and `confirm_s`).
    pub ready: bool,
    /// Seconds on target (tracking), for slow guns that wait to be steady.
    pub steady_s: f32,
}

/// The aim state of one agent.
#[derive(Debug, Clone)]
pub struct Aim {
    pub yaw: f32,
    pub pitch: f32,
    /// The view's turning speed (rad/s, yaw and pitch).
    pub omega: Vec2,
    pub phase: Phase,
    pub target: Option<u64>,
    residual: Vec2,
    noise: Vec2,
    climb: Vec2,
    pending: Vec<(f32, Vec2)>,
    since_shot: f32,
    flinch_left: f32,
    confirm_left: f32,
    hist: VecDeque<Sample>,
    rng: SplitMix,
}

impl Aim {
    pub fn new(yaw: f32, pitch: f32, seed: u64) -> Self {
        Self {
            yaw,
            pitch,
            omega: Vec2::ZERO,
            phase: Phase::Idle,
            target: None,
            residual: Vec2::ZERO,
            noise: Vec2::ZERO,
            climb: Vec2::ZERO,
            pending: Vec::new(),
            since_shot: 10.0,
            flinch_left: 0.0,
            confirm_left: 0.0,
            hist: VecDeque::with_capacity(64),
            rng: SplitMix::from_parts(&[seed, 0x4149_4d5f_4d4f_444c]),
        }
    }

    pub fn view(&self) -> (f32, f32) {
        (self.yaw, self.pitch)
    }

    /// The reaction time for a target `off` radians off the view (`busy`: it was on someone else).
    pub fn roll_reaction(&mut self, spec: &AimSpec, off: f32, busy: bool) -> f32 {
        let jitter = spec.reaction_spread_s * gauss(&mut self.rng).clamp(-2.0, 2.0);
        let base = (spec.reaction_s + jitter).max(spec.reaction_s * 0.4);
        base + spec.off_angle_s_per_45 * (off / FRAC_PI_4) + if busy { spec.busy_s } else { 0.0 }
    }

    /// A new target `id` at `point`: the reaction starts (none when `reacquire`: it saw it a moment ago).
    pub fn engage(&mut self, spec: &AimSpec, id: u64, eye: Vec3, point: Vec3, reacquire: bool) {
        let busy = self.target.is_some_and(|t| t != id);
        let off = view_gap(self.view(), aim_angles(eye, point));
        let react = if reacquire { 0.0 } else { self.roll_reaction(spec, off, busy) };
        self.target = Some(id);
        self.hist.clear();
        self.residual = Vec2::ZERO;
        self.phase = Phase::React { left_s: react };
    }

    /// No target any more.
    pub fn disengage(&mut self) {
        self.target = None;
        self.phase = Phase::Idle;
        self.hist.clear();
        self.residual = Vec2::ZERO;
    }

    /// What it perceives of its target now: the point it aims at and its velocity.
    pub fn observe(&mut self, now: f32, p: Vec3, v: Vec3) {
        self.hist.push_back(Sample { t: now, p, v });
        while self.hist.len() > 2 && self.hist[1].t < now - 1.0 {
            self.hist.pop_front();
        }
        while self.hist.len() > 256 {
            self.hist.pop_front();
        }
    }

    /// The point the hand goes for: where the target was `perception_lag_s` ago, led by `lead_frac` of its velocity
    /// over that lag; and that velocity.
    pub fn perceived(&self, spec: &AimSpec, now: f32) -> Option<(Vec3, Vec3)> {
        let t = now - spec.perception_lag_s;
        let s = self.hist.iter().rev().find(|s| s.t <= t + 1e-4).or(self.hist.front())?;
        Some((s.p + s.v * (spec.perception_lag_s * spec.lead_frac), s.v))
    }

    /// One tick: the phases move on, the view turns toward the aim point (lifted by `lift` radians of pitch: a lobbed
    /// grenade's arc), the wander drifts. `moving`: the agent itself is moving.
    pub fn step(&mut self, spec: &AimSpec, eye: Vec3, now: f32, dt: f32, moving: bool, lift: f32) -> AimOut {
        self.flinch_left = (self.flinch_left - dt).max(0.0);
        self.since_shot += dt;
        for p in &mut self.pending {
            p.0 -= dt;
        }
        self.pending.retain(|p| p.0 > 0.0);
        if self.since_shot > 0.12 {
            self.climb *= (-dt / spec.recoil_reset_s.max(1e-3)).exp();
        }
        let Some((p, v)) = self.perceived(spec, now) else {
            self.omega = Vec2::ZERO;
            return AimOut::default();
        };
        let (by, bp) = aim_angles(eye, p);
        let base = Vec2::new(by, (bp + lift).clamp(-MAX_PITCH, MAX_PITCH));

        // The wander: a smooth random drift (Ornstein-Uhlenbeck), larger for a target crossing the view fast, for its
        // own movement, and while flinching.
        let to = p - eye;
        let dist = to.length().max(1.0);
        let across = (v - v.dot(to / dist) * (to / dist)).length() / dist;
        let mut amp = spec.track_noise_deg + spec.noise_per_rad_s * across;
        if moving {
            amp += spec.self_move_noise_deg;
        }
        if self.flinch_left > 0.0 {
            amp *= spec.flinch_noise_mult;
        }
        let k = (dt / spec.noise_tau_s).min(1.0);
        let kick = amp.to_radians() * (2.0 * k).sqrt();
        self.noise += -self.noise * k + Vec2::new(gauss(&mut self.rng), gauss(&mut self.rng)) * kick;

        let mut out = AimOut::default();
        match self.phase {
            Phase::Idle => return out,
            Phase::React { left_s } => {
                self.omega = Vec2::ZERO;
                let left = left_s - dt;
                if left > 0.0 {
                    self.phase = Phase::React { left_s: left };
                    return out;
                }
                self.start_flick(spec, base);
            }
            Phase::Flick => {}
            Phase::Settle { t } => {
                let t = t + dt;
                self.residual *= (-dt * 3.0 / spec.settle_s.max(1e-3)).exp();
                self.phase = if t >= spec.settle_s {
                    self.residual = Vec2::ZERO;
                    Phase::Track { t: 0.0 }
                } else {
                    Phase::Settle { t }
                };
            }
            Phase::Track { t } => self.phase = Phase::Track { t: t + dt },
        }
        let recoil = self.climb + self.pending.iter().map(|p| p.1).sum::<Vec2>();
        let goal = base + self.residual + self.noise + recoil;
        self.turn(spec, goal, dt);
        let gap = view_gap(self.view(), (goal.x.rem_euclid(TAU), goal.y.clamp(-MAX_PITCH, MAX_PITCH)));
        if self.phase == Phase::Flick && gap <= 0.6f32.to_radians().max(self.residual.length() * 0.15) {
            self.phase = Phase::Settle { t: 0.0 };
            self.confirm_left = spec.confirm_s;
        }
        if matches!(self.phase, Phase::Settle { .. } | Phase::Track { .. }) {
            self.confirm_left -= dt;
        }
        out.gap = gap;
        out.ready = matches!(self.phase, Phase::Settle { .. } | Phase::Track { .. }) && self.confirm_left <= 0.0;
        out.steady_s = if let Phase::Track { t } = self.phase { t } else { 0.0 };
        out
    }

    /// The flick's miss: up to `flick_error_frac` of the angle to travel, mostly along the move (short or long), a
    /// little across it.
    fn start_flick(&mut self, spec: &AimSpec, goal: Vec2) {
        let d = Vec2::new(wrap(goal.x - self.yaw), goal.y - self.pitch);
        let travel = d.length();
        let along = d.normalize_or(Vec2::X);
        let across = along.perp();
        let mag = spec.flick_error_frac * travel * (0.35 + 0.65 * self.rng.next_f32());
        let sign = if self.rng.next_f32() < 0.55 { 1.0 } else { -1.0 };
        self.residual = along * mag * sign + across * mag * 0.4 * self.rng.next_signed();
        self.phase = Phase::Flick;
    }

    /// Turn toward `goal` with a speed that accelerates and brakes, never faster than `max_turn_deg_s`.
    fn turn(&mut self, spec: &AimSpec, goal: Vec2, dt: f32) {
        let g = Vec2::new(wrap(goal.x - self.yaw), goal.y - self.pitch);
        let dist = g.length();
        let (max, accel) = (spec.max_turn_deg_s.to_radians(), spec.turn_accel_deg_s2.to_radians());
        if dist < 1e-6 {
            self.omega = Vec2::ZERO;
            return;
        }
        let want = (2.0 * accel * dist).sqrt().min(max);
        let v_des = g / dist * want;
        self.omega += (v_des - self.omega).clamp_length_max(accel * dt);
        self.omega = self.omega.clamp_length_max(max);
        let step = self.omega * dt;
        if step.length() >= dist && step.dot(g) > 0.0 {
            // Arrived: the hand stops here rather than sailing past.
            self.yaw = (self.yaw + g.x).rem_euclid(TAU);
            self.pitch = (self.pitch + g.y).clamp(-MAX_PITCH, MAX_PITCH);
            self.omega = Vec2::ZERO;
        } else {
            self.yaw = (self.yaw + step.x).rem_euclid(TAU);
            self.pitch = (self.pitch + step.y).clamp(-MAX_PITCH, MAX_PITCH);
        }
    }

    /// Out of a fight: turn toward (`yaw`, `pitch`) at a steady `step` radians this tick.
    pub fn turn_to(&mut self, yaw: f32, pitch: f32, step: f32) {
        self.omega = Vec2::ZERO;
        let (dy, dp) = (wrap(yaw - self.yaw), pitch - self.pitch);
        let gap = (dy * dy + dp * dp).sqrt();
        let k = if gap <= step || gap <= 0.0 { 1.0 } else { step / gap };
        self.yaw = (self.yaw + dy * k).rem_euclid(TAU);
        self.pitch = (self.pitch + dp * k).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// A shot's kick (degrees, pitch up +, yaw right +) moves the view as it moves a player's; the hand counters
    /// `recoil_comp` of it after `recoil_comp_lag_s`, the rest climbs.
    pub fn on_shot(&mut self, spec: &AimSpec, kick_pitch_deg: f32, kick_yaw_deg: f32) {
        let k = Vec2::new(-kick_yaw_deg.to_radians(), kick_pitch_deg.to_radians());
        self.yaw = (self.yaw + k.x).rem_euclid(TAU);
        self.pitch = (self.pitch + k.y).clamp(-MAX_PITCH, MAX_PITCH);
        self.climb += k * (1.0 - spec.recoil_comp);
        self.pending.push((spec.recoil_comp_lag_s.max(1e-3), k * spec.recoil_comp));
        self.since_shot = 0.0;
    }

    /// A hit taken: the view kicks (mostly up), and the wander grows for `flinch_s`. `health`: it hurt (not only the
    /// shield).
    pub fn flinch(&mut self, spec: &AimSpec, health: bool) {
        let size = spec.flinch_deg.to_radians() * if health { 1.0 } else { spec.shield_flinch_frac };
        let dir = Vec2::new(self.rng.next_signed() * 0.6, 0.4 + 0.6 * self.rng.next_f32()).normalize_or(Vec2::Y);
        self.yaw = (self.yaw + dir.x * size).rem_euclid(TAU);
        self.pitch = (self.pitch + dir.y * size).clamp(-MAX_PITCH, MAX_PITCH);
        self.flinch_left = spec.flinch_s;
    }

    /// The uncountered recoil climb so far (radians).
    pub fn climb(&self) -> Vec2 {
        self.climb
    }

    /// Flinching now.
    pub fn flinching(&self) -> bool {
        self.flinch_left > 0.0
    }

    /// A random draw from the agent's own stream (for the wrapper's rolls: bursts, glances).
    pub fn roll(&mut self, range: (f32, f32)) -> f32 {
        between(&mut self.rng, range)
    }
}
