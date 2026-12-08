//! A machine's mind (ENEMIES B1, the generic state machine; B3 and B4, each kind's states and attacks; AI_TECH 2):
//!
//! ```text
//!   IDLE ──noise or a glimpse──▶ SUSPICIOUS ──meter full──▶ ENGAGED ◀──seen again── SEARCHING
//!     ▲                              │ nothing found              │ target lost ─────────▶ │
//!     └──────────────────────────────┴───────────── search_s runs out ─────────────────────┘
//!   any ──EMP──▶ STUNNED ──▶ back (ENGAGED comes back SEARCHING);  any ──body at 0──▶ DESTROYED
//! ```
//!
//! Every attack has a wind-up ([`Act`]): the HOUND's pod rises and clacks before a burst and it crouches before a
//! lunge; a SKITTER crouches before its leap and blinks faster before it discharges. Broken parts change it: blind
//! (it hears only and fires at noises with a wide spread), limping (no lunge), dragging (it only fires), no gun (it
//! lunges only), the battery's overload (it bursts after a fuse). The brain decides; the host carries out its
//! [`Order`]s (traces the shots, hurts the players) and moves it ([`super::mover`]).

use super::body::{self, Hp, MachinePose, PartHit};
use super::mover::{Leap, Motion};
use super::senses::{Frame, Perception, detect_s};
use super::{Kind, KindSpec, MachinesFile, PartEffect, local};
use crate::rng::SplitMix;
use crate::zone::Zone;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// The generic state (the sensor light shows it: teal idle, amber suspicious or searching, red engaged, a white
/// flicker stunned).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Mind {
    #[default]
    Idle,
    Suspicious,
    Engaged,
    Searching,
    Stunned,
    Destroyed,
}

/// What its body is doing: an attack's phases (every one with its tell), and the short states a hit puts it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Act {
    #[default]
    None,
    /// The pod rises on its ring and clacks twice.
    BurstWindup,
    Burst,
    /// A crouch: front feet scrape and the bar flares (HOUND), or a SKITTER gathers for its leap.
    MeleeWindup,
    /// The lunge or the leap itself.
    Melee,
    Recover,
    /// A SKITTER holds on to a frame; its lamp blinks faster until it discharges.
    Latched,
    /// The battery is overloading: sparks and a whine, then it bursts.
    Overload,
    /// A SKITTER on its back.
    Flipped,
}

/// A SKITTER on a frame: who, on what zone, and where on them (world offset from their feet).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Latch {
    pub victim: u64,
    pub zone: Zone,
    pub offset: Vec3,
}

/// What the host must carry out for a machine this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    /// One pod round from `from` along `dir` (unit): the host traces it against the level and the frames.
    Fire { from: Vec3, dir: Vec3, damage: f32 },
    /// A lunge or a discharge lands on `victim`.
    Strike { victim: u64, damage: f32, zone: Zone, slow_s: f32, regen_pause_s: f32 },
    /// The battery's overload bursts: it hurts frames and machines around it.
    Burst { at: Vec3, radius: f32, damage: f32 },
    /// The Caretaker net: tell machines near `at` about the frame there.
    Call { target: Option<u64>, at: Vec3 },
    /// Its body reached 0: a wreck with its drops.
    Destroyed,
    /// A SKITTER spent itself discharging: it pops, nothing to salvage.
    Spent,
}

/// One machine, as the host runs it.
#[derive(Debug, Clone)]
pub struct Machine {
    pub id: u64,
    pub kind: Kind,
    pub pose: MachinePose,
    /// Its velocity (the mover's).
    pub vel: Vec3,
    pub airborne: bool,
    pub hp: Hp,
    /// One bit per part (the kind's `parts` order): broken.
    pub broken: u16,
    pub mind: Mind,
    pub act: Act,
    /// Seconds in the current act, and in the current mind.
    pub act_t: f32,
    pub state_t: f32,
    /// The detection meter, 0..1.
    pub meter: f32,
    pub target: Option<u64>,
    /// Where it is looking or going: the last noise, the last place it saw its target.
    pub interest: Option<Vec3>,
    /// Seconds since it last saw its target, and since it last heard anything.
    pub unseen_t: f32,
    pub heard_t: f32,
    pub stun_t: f32,
    /// The mind it goes back to after a stun.
    pub resume: Mind,
    pub burst_cd: f32,
    pub melee_cd: f32,
    /// The dash cycle: running, and seconds into this run or pause.
    pub dash_run: bool,
    pub dash_t: f32,
    /// Which way round it circles (+1 or -1).
    pub strafe: f32,
    pub home: Vec3,
    pub goal: Option<Vec3>,
    /// Its place in its group (a HOUND pack's third flanks).
    pub pack: u8,
    pub group: u32,
    pub latch: Option<Latch>,
    /// A lunge's or a leap's start and end (feet).
    pub lunge_from: Vec3,
    pub lunge_to: Vec3,
    pub rounds: u8,
    /// This attack landed already.
    pub struck: bool,
    /// Where its head looks (horizontal, unit).
    pub look: Vec3,
    pub rng: SplitMix,
    /// Seconds it has been trying to move and not getting anywhere (the mover's).
    pub stuck_t: f32,
    /// The side it is going round a wall on (+1 left, -1 right, 0: none), and how long it keeps to it.
    pub detour: f32,
    pub detour_t: f32,
    /// What it wants to do with its body this tick (for the mover).
    pub motion: Motion,
    /// Seconds since it last called the net.
    pub called_t: f32,
    /// Its grudges: who hurt it and how much lately (`machines.ron` `threat`).
    pub grudges: Vec<(u64, f32, Vec3)>,
    /// Another of its pack is winding up or lunging, or just did (the host sets it each tick): it keeps circling.
    pub pack_busy: bool,
    /// Seconds left of the stop at the end of a patrol leg.
    pub pause_t: f32,
}

impl Machine {
    pub fn new(id: u64, kind: Kind, spec: &KindSpec, pos: Vec3, yaw: f32, seed: u64) -> Self {
        let pose = MachinePose::new(pos, yaw);
        let mut rng = SplitMix::from_parts(&[id, seed]);
        let strafe = if rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
        Self {
            id,
            kind,
            pose,
            vel: Vec3::ZERO,
            airborne: false,
            hp: Hp::full(spec),
            broken: 0,
            mind: Mind::Idle,
            act: Act::None,
            act_t: 0.0,
            state_t: 0.0,
            meter: 0.0,
            target: None,
            interest: None,
            unseen_t: 0.0,
            heard_t: 99.0,
            stun_t: 0.0,
            resume: Mind::Idle,
            burst_cd: 0.0,
            melee_cd: 0.0,
            dash_run: true,
            dash_t: 0.0,
            strafe,
            home: pos,
            goal: None,
            pack: 0,
            group: 0,
            latch: None,
            lunge_from: pos,
            lunge_to: pos,
            rounds: 0,
            struck: false,
            look: pose.forward(),
            rng,
            stuck_t: 0.0,
            detour: 0.0,
            detour_t: 0.0,
            motion: Motion::default(),
            called_t: 99.0,
            grudges: Vec::new(),
            pack_busy: false,
            pause_t: 0.0,
        }
    }

    pub fn alive(&self) -> bool {
        self.mind != Mind::Destroyed
    }

    fn set_mind(&mut self, m: Mind) {
        if self.mind != m {
            self.mind = m;
            self.state_t = 0.0;
        }
    }

    fn set_act(&mut self, a: Act) {
        self.act = a;
        self.act_t = 0.0;
    }

    /// Its body's middle in the world.
    pub fn centre(&self, spec: &KindSpec) -> Vec3 {
        self.pose.at(local(spec.body.at))
    }

    fn engage(&mut self, target: Option<u64>, at: Option<Vec3>, orders: &mut Vec<Order>, file: &MachinesFile) {
        let was = self.mind;
        if was != Mind::Engaged {
            // Packmates circle opposite ways, so their target is between them.
            self.strafe = if self.pack % 2 == 0 { 1.0 } else { -1.0 };
        }
        self.meter = 1.0;
        self.unseen_t = 0.0;
        if target.is_some() {
            self.target = target;
        }
        if at.is_some() {
            self.interest = at;
        }
        self.set_mind(Mind::Engaged);
        if was != Mind::Engaged && self.called_t > file.net.delay_s * 2.0 {
            self.called_t = 0.0;
            orders.push(Order::Call { target: self.target, at: self.interest.unwrap_or(self.pose.pos) });
        }
    }

    /// An EMP's stun (`s` seconds): it empties its meter and stops its attacks (a latched SKITTER drops off). A
    /// battery that is already overloading goes on.
    pub fn stun(&mut self, s: f32) {
        if !self.alive() || self.act == Act::Overload || s <= 0.0 {
            return;
        }
        if self.mind != Mind::Stunned {
            self.resume = match self.mind {
                Mind::Engaged | Mind::Searching => Mind::Searching,
                Mind::Suspicious => Mind::Suspicious,
                _ => Mind::Idle,
            };
        }
        self.stun_t = self.stun_t.max(s);
        self.meter = 0.0;
        self.latch = None;
        self.set_act(Act::None);
        self.pose.crouch = 0.0;
        self.set_mind(Mind::Stunned);
    }

    /// The Caretaker net: another machine saw a frame at `at`. An idle or suspicious machine comes looking (amber).
    pub fn hear_call(&mut self, target: Option<u64>, at: Vec3) {
        if matches!(self.mind, Mind::Idle | Mind::Suspicious) {
            self.target = target.or(self.target);
            self.interest = Some(at);
            self.meter = self.meter.max(0.6);
            self.set_mind(Mind::Searching);
        }
    }

    /// A hit it took (`from`: who and where, when a frame did it): breaks change it, and it turns on whoever hurt it.
    pub fn on_hit(&mut self, file: &MachinesFile, h: PartHit, from: Option<(u64, Vec3)>) -> Vec<Order> {
        let spec = file.kind(self.kind);
        let mut orders = Vec::new();
        if !self.alive() {
            return orders;
        }
        if h.destroyed {
            self.destroy();
            orders.push(Order::Destroyed);
            return orders;
        }
        if let Some(p) = h.broke.and_then(|i| spec.parts.get(i)) {
            match p.effect {
                PartEffect::Overload if spec.overload.is_some() => {
                    self.latch = None;
                    self.set_act(Act::Overload);
                    self.stun_t = 0.0;
                    if self.mind == Mind::Stunned {
                        self.set_mind(self.resume);
                    }
                }
                PartEffect::Leg | PartEffect::Gun
                    if matches!(self.act, Act::MeleeWindup | Act::BurstWindup | Act::Burst) =>
                {
                    // a wind-up it can no longer finish
                    self.set_act(Act::None);
                }
                _ => {}
            }
        }
        if h.flipped && spec.flip_s > 0.0 && self.act != Act::Overload {
            self.latch = None;
            self.set_act(Act::Flipped);
        }
        if let Some((who, at)) = from {
            match self.grudges.iter_mut().find(|g| g.0 == who) {
                Some(g) => (g.1, g.2) = (g.1 + file.threat.hit, at),
                None => self.grudges.push((who, file.threat.hit, at)),
            }
        }
        if self.mind != Mind::Stunned
            && let Some((who, at)) = from
        {
            if self.mind != Mind::Engaged || self.target.is_none() {
                self.engage(Some(who), Some(at), &mut orders, file);
            } else if self.target != Some(who) && self.act == Act::None {
                // A three-way fight: it turns on whoever is clearly the larger threat (never in the middle of an
                // attack, whose tell was for someone else).
                let of = |id: Option<u64>| self.grudges.iter().find(|g| Some(g.0) == id).map_or(0.0, |g| g.1);
                if of(Some(who)) >= of(self.target) * file.threat.switch_margin + file.threat.hit {
                    self.target = Some(who);
                    self.interest = Some(at);
                    self.unseen_t = 0.0;
                }
            }
        }
        orders
    }

    pub fn destroy(&mut self) {
        self.set_mind(Mind::Destroyed);
        self.set_act(Act::None);
        self.latch = None;
        self.target = None;
        self.motion = Motion::default();
        self.vel = Vec3::ZERO;
        self.pose.crouch = 0.0;
    }

    /// One tick of thinking: senses into the meter and the mind, then what the body does ([`Machine::motion`]) and the
    /// orders for the host. `frames` are every frame it may hunt (for a lunge's contact and a latch's hold).
    pub fn think(&mut self, file: &MachinesFile, p: &Perception, frames: &[Frame], dt: f32) -> Vec<Order> {
        let spec = file.kind(self.kind);
        let mut orders = Vec::new();
        self.motion = Motion { dt, ..Motion::default() };
        if !self.alive() {
            return orders;
        }
        self.state_t += dt;
        self.act_t += dt;
        self.burst_cd -= dt;
        self.melee_cd -= dt;
        self.heard_t += dt;
        self.called_t += dt;
        let fade = file.threat.decay_per_s * dt;
        self.grudges.retain_mut(|g| {
            g.1 -= fade;
            g.1 > 0.0
        });

        // The battery's fuse runs whatever else happens.
        if self.act == Act::Overload
            && let Some(o) = spec.overload
        {
            self.motion = Motion::still(self.look);
            if self.act_t >= o.fuse_s {
                orders.push(Order::Burst { at: self.centre(spec), radius: o.radius_m, damage: o.damage });
                self.destroy();
                orders.push(Order::Destroyed);
            }
            return orders;
        }
        if self.mind == Mind::Stunned {
            self.stun_t -= dt;
            self.motion = Motion::still(self.look);
            if self.stun_t <= 0.0 {
                self.stun_t = 0.0;
                let back = self.resume;
                self.set_mind(back);
            }
            return orders;
        }
        if self.act == Act::Flipped {
            self.motion = Motion::still(self.look);
            if self.act_t >= spec.flip_s {
                self.set_act(Act::None);
            }
            return orders;
        }
        if self.act == Act::Latched {
            return self.hold_on(spec, frames, orders);
        }

        self.sense(file, spec, p, &mut orders);
        let blind = body::is_broken(spec, self.broken, PartEffect::Blind);
        let seen_now = p.seen.is_some_and(|(f, _)| Some(f.id) == self.target)
            || (blind && self.mind == Mind::Engaged && self.heard_t < 2.0);
        match self.mind {
            Mind::Engaged => match self.kind {
                Kind::Hound => self.hound_attack(spec, p, frames, seen_now, blind, &mut orders, dt),
                Kind::Skitter => self.skitter_rush(spec, p, frames, seen_now, dt),
            },
            Mind::Idle => self.idle(spec, dt),
            Mind::Suspicious => {
                let at = self.interest.unwrap_or(self.pose.pos);
                if self.state_t < 0.6 {
                    self.motion = Motion::face(at);
                } else {
                    self.go(at, spec.moves.walk_mps * self.leg_mult(spec), Some(at), 1.2);
                }
            }
            Mind::Searching => self.search(spec),
            Mind::Stunned | Mind::Destroyed => {}
        }
        // the crouch follows the wind-up
        let want = if self.act == Act::MeleeWindup { 1.0 } else { 0.0 };
        let k = (dt / 0.12).min(1.0);
        self.pose.crouch += (want - self.pose.crouch) * k;
        // the head turns toward what it faces, else sweeps
        let face = self.motion.face.map(|f| Vec3::new(f.x - self.pose.pos.x, 0.0, f.z - self.pose.pos.z));
        let sweep = if self.mind == Mind::Idle {
            Quat::from_rotation_y((self.state_t * 0.9).sin() * 0.6) * self.pose.forward()
        } else {
            self.pose.forward()
        };
        let want = face.filter(|f| f.length_squared() > 1e-4).map_or(sweep, |f| f.normalize());
        self.look = self.look.lerp(want, (dt * 8.0).min(1.0)).normalize_or(self.pose.forward());
        orders
    }

    fn leg_mult(&self, spec: &KindSpec) -> f32 {
        match body::legs_broken(spec, self.broken) {
            0 => 1.0,
            1 => spec.limp_mult,
            _ => spec.drag_mult,
        }
    }

    /// The meter and the mind from what it noticed.
    fn sense(&mut self, file: &MachinesFile, spec: &KindSpec, p: &Perception, orders: &mut Vec<Order>) {
        let dt_meter = |d: f32| 1.0 / detect_s(spec, d);
        if let Some(f) = p.touched {
            if self.mind != Mind::Engaged {
                self.engage(Some(f.id), Some(f.feet), orders, file);
            }
        }
        match p.seen {
            Some((f, d)) => {
                if matches!(self.mind, Mind::Searching) || (self.mind == Mind::Engaged && self.target.is_none()) {
                    self.engage(Some(f.id), Some(f.feet), orders, file);
                } else if self.mind == Mind::Engaged {
                    // Someone much closer than its target (and no grudge against the target says otherwise): the
                    // nearer threat, when it is not in the middle of an attack.
                    let target_d = self.interest.map_or(f32::MAX, |at| at.distance(self.pose.pos));
                    let grudge = self.grudges.iter().find(|g| Some(g.0) == self.target).map_or(0.0, |g| g.1);
                    let nearer = self.act == Act::None
                        && self.target != Some(f.id)
                        && d < target_d * file.threat.closer_frac
                        && grudge <= 0.0;
                    if self.target == Some(f.id) {
                        self.unseen_t = 0.0;
                        self.interest = Some(f.feet);
                    } else if nearer || self.unseen_t > spec.senses.lose_s * 0.5 {
                        // its target is gone: the one it sees now will do
                        self.target = Some(f.id);
                        self.interest = Some(f.feet);
                        self.unseen_t = 0.0;
                    }
                } else {
                    self.meter = (self.meter + dt_meter(d) * self.last_dt()).min(1.0);
                    self.interest = Some(f.feet);
                    if self.mind == Mind::Idle {
                        self.set_mind(Mind::Suspicious);
                    }
                    if self.meter >= 1.0 {
                        self.engage(Some(f.id), Some(f.feet), orders, file);
                    }
                }
            }
            None => {
                if self.mind != Mind::Engaged {
                    self.meter = (self.meter - file.meter.decay_per_s * self.last_dt()).max(0.0);
                }
            }
        }
        if self.mind == Mind::Engaged && !p.seen.is_some_and(|(f, _)| Some(f.id) == self.target) {
            self.unseen_t += self.last_dt();
        }
        if let Some((at, from)) = p.heard {
            self.heard_t = 0.0;
            let blind = body::is_broken(spec, self.broken, PartEffect::Blind);
            match self.mind {
                Mind::Idle | Mind::Suspicious => {
                    self.meter = (self.meter + file.meter.noise_bump).min(if blind { 1.0 } else { 0.99 });
                    self.interest = Some(at);
                    if blind && self.meter >= 1.0 {
                        self.engage(Some(from), Some(at), orders, file);
                    } else {
                        self.set_mind(Mind::Suspicious);
                    }
                }
                Mind::Searching => {
                    self.interest = Some(at);
                    if blind {
                        self.engage(Some(from), Some(at), orders, file);
                    }
                }
                Mind::Engaged if blind => {
                    self.interest = Some(at);
                    self.target = Some(from);
                    self.unseen_t = 0.0;
                }
                _ => {}
            }
        }
        // the mind's own clocks
        match self.mind {
            Mind::Suspicious if self.state_t > spec.sniff_s && self.meter <= 0.0 => {
                self.set_mind(Mind::Idle);
                self.goal = None;
            }
            Mind::Engaged if self.unseen_t > spec.senses.lose_s && self.act == Act::None => {
                self.set_mind(Mind::Searching);
                self.goal = None;
            }
            Mind::Searching if self.state_t > spec.search_s => {
                self.set_mind(Mind::Idle);
                self.meter = 0.0;
                self.target = None;
                self.goal = Some(self.home);
            }
            _ => {}
        }
    }

    /// The tick length the last `think` ran with (kept in the motion, so `sense` needs no extra argument).
    fn last_dt(&self) -> f32 {
        self.motion.dt
    }

    fn go(&mut self, to: Vec3, speed: f32, face: Option<Vec3>, arrive_m: f32) {
        let d = Vec3::new(to.x - self.pose.pos.x, 0.0, to.z - self.pose.pos.z);
        let dt = self.motion.dt;
        if d.length() <= arrive_m {
            self.motion = Motion { face, dt, ..Motion::default() };
        } else {
            self.motion = Motion { dir: d.normalize(), speed, face, dt, ..Motion::default() };
        }
    }

    fn idle(&mut self, spec: &KindSpec, dt: f32) {
        if spec.patrol_m <= 0.0 {
            // a SKITTER waits where it is (its vent), going back to it after a chase
            let home = self.home;
            self.go(home, spec.moves.walk_mps, None, 0.6);
            return;
        }
        let reached = self.goal.is_none_or(|g| g.distance(self.pose.pos) < 1.2);
        // At the end of a leg it stands a while, its head sweeping, then walks the next.
        if reached && self.goal.is_some() && self.pause_t <= 0.0 {
            let (lo, hi) = spec.patrol_pause_s;
            self.pause_t = lo + (hi - lo) * self.rng.next_f32();
            self.goal = None;
        }
        if self.pause_t > 0.0 {
            self.pause_t -= dt;
            self.motion = Motion { dt: self.motion.dt, ..Motion::default() };
            if self.pause_t > 0.0 {
                return;
            }
        }
        if reached || self.stuck_t > 1.5 || self.state_t > 14.0 {
            let a = self.rng.next_f32() * std::f32::consts::TAU;
            let r = spec.patrol_m * (0.35 + 0.65 * self.rng.next_f32());
            self.goal = Some(self.home + Vec3::new(a.cos() * r, 0.0, a.sin() * r));
            self.state_t = 0.0;
            self.stuck_t = 0.0;
        }
        let g = self.goal.unwrap_or(self.home);
        self.go(g, spec.moves.walk_mps * self.leg_mult(spec), None, 1.0);
    }

    fn search(&mut self, spec: &KindSpec) {
        let mult = self.leg_mult(spec);
        if self.kind == Kind::Skitter {
            // circles where it lost them for a while, then goes back to its vent
            if self.state_t < spec.search_s * 0.5 {
                let at = self.interest.unwrap_or(self.home);
                let a = self.state_t * 3.0;
                let to = at + Vec3::new(a.cos(), 0.0, a.sin()) * 1.5;
                self.go(to, spec.moves.walk_mps * 1.5, None, 0.3);
            } else {
                let home = self.home;
                self.go(home, spec.moves.run_mps * 0.6, None, 0.6);
            }
            return;
        }
        let Some(at) = self.interest else {
            let home = self.home;
            self.go(home, spec.moves.walk_mps * mult, None, 1.0);
            return;
        };
        // the HUNT: two go to the last known position, the third paths round it (the flank slot)
        let mut to = at;
        if self.pack % 3 == 2 {
            let from = Vec3::new(at.x - self.home.x, 0.0, at.z - self.home.z).normalize_or(Vec3::X);
            to = at + Vec3::new(-from.z, 0.0, from.x) * 7.0;
            if self.pose.pos.distance(to) < 1.5 {
                self.pack = 0;
            }
        }
        if self.pose.pos.distance(at) < 1.5 || self.stuck_t > 2.0 {
            // nothing there: sniff around it
            let a = self.state_t * 0.8 + self.id as f32;
            self.go(at + Vec3::new(a.cos(), 0.0, a.sin()) * 4.0, spec.moves.walk_mps * mult, None, 0.5);
        } else {
            self.go(to, spec.moves.run_mps * 0.8 * mult, Some(at), 0.8);
        }
    }

    /// The target's frame (else a stand-in at the last place it knew).
    fn target_frame(&self, frames: &[Frame]) -> Option<Frame> {
        self.target.and_then(|t| frames.iter().find(|f| f.id == t)).copied()
    }

    #[allow(clippy::too_many_arguments)]
    fn hound_attack(
        &mut self,
        spec: &KindSpec,
        _p: &Perception,
        frames: &[Frame],
        seen_now: bool,
        blind: bool,
        orders: &mut Vec<Order>,
        dt: f32,
    ) {
        let m = spec.melee;
        let aim_frame = self.target_frame(frames);
        let (feet, centre) = match (aim_frame, blind) {
            (Some(f), false) => (f.feet, f.centre),
            _ => {
                let at = self.interest.unwrap_or(self.pose.pos);
                (at, at + Vec3::Y * 0.9)
            }
        };
        let flat = Vec3::new(feet.x - self.pose.pos.x, 0.0, feet.z - self.pose.pos.z);
        let d = flat.length();
        let legs = body::legs_broken(spec, self.broken);
        let gun = spec.ranged.filter(|_| !body::is_broken(spec, self.broken, PartEffect::Gun));
        let mult = self.leg_mult(spec);
        match self.act {
            Act::None => {
                let facing = self.pose.forward().dot(flat.normalize_or(self.pose.forward())) > 0.9;
                if legs == 0 && self.melee_cd <= 0.0 && seen_now && !blind && d <= m.trigger_m && !self.pack_busy {
                    self.set_act(Act::MeleeWindup);
                    self.motion = Motion::face(feet);
                    return;
                }
                if let Some(g) = gun
                    && self.burst_cd <= 0.0
                    && d <= g.range_m
                    && seen_now
                    && facing
                {
                    self.set_act(Act::BurstWindup);
                    self.burst_cd = g.every_s;
                    self.motion = Motion::face(centre);
                    return;
                }
                self.circle(spec, feet, d, gun.is_some(), legs, mult, dt);
            }
            Act::BurstWindup => {
                self.motion = Motion::face(centre);
                if self.act_t >= gun.map_or(0.0, |g| g.windup_s) {
                    self.set_act(Act::Burst);
                    self.rounds = 0;
                }
            }
            Act::Burst => {
                self.motion = Motion::face(centre);
                let Some(g) = gun else {
                    self.set_act(Act::None);
                    return;
                };
                while self.rounds < g.rounds && self.act_t >= self.rounds as f32 * g.interval_s {
                    let from = self.pose.at(local(g.muzzle));
                    let spread = if blind { g.blind_spread_deg } else { g.spread_deg };
                    let dir = jitter((centre - from).normalize_or(self.pose.forward()), spread, &mut self.rng);
                    orders.push(Order::Fire { from, dir, damage: g.damage });
                    self.rounds += 1;
                }
                if self.rounds >= g.rounds {
                    self.set_act(Act::None);
                }
            }
            Act::MeleeWindup => {
                self.motion = Motion::face(feet);
                if self.act_t >= m.windup_s {
                    let reach = d.min(m.reach_m);
                    self.lunge_to = self.pose.pos + flat.normalize_or(self.pose.forward()) * reach;
                    self.struck = false;
                    self.set_act(Act::Melee);
                }
            }
            Act::Melee => {
                let to = self.lunge_to;
                let speed = m.reach_m / m.time_s.max(0.05);
                self.go(to, speed, Some(to), 0.15);
                self.motion.lunge = true;
                if !self.struck
                    && let Some(f) = aim_frame
                    && f.centre.distance(self.centre(spec)) <= m.hit_m
                {
                    self.struck = true;
                    orders.push(Order::Strike {
                        victim: f.id,
                        damage: m.damage,
                        zone: m.zone,
                        slow_s: m.slow_s,
                        regen_pause_s: m.regen_pause_s,
                    });
                }
                if self.act_t >= m.time_s {
                    self.set_act(Act::Recover);
                }
            }
            Act::Recover => {
                self.motion = Motion::face(feet);
                if self.act_t >= m.recover_s {
                    self.melee_cd = m.every_s;
                    self.set_act(Act::None);
                }
            }
            Act::Latched | Act::Overload | Act::Flipped => {}
        }
    }

    /// The HOUND's dance: circling in the band in dashes, closing in when it has no gun.
    #[allow(clippy::too_many_arguments)]
    fn circle(&mut self, spec: &KindSpec, feet: Vec3, d: f32, gun: bool, legs: u32, mult: f32, dt: f32) {
        let (lo, hi) = if gun { spec.circle_m } else { (0.0, spec.melee.trigger_m * 0.8) };
        let to = Vec3::new(feet.x - self.pose.pos.x, 0.0, feet.z - self.pose.pos.z).normalize_or(Vec3::Z);
        if legs >= 2 {
            // dragging itself: it closes in slowly and fires
            if d > hi {
                self.motion = Motion { dir: to, speed: spec.moves.run_mps * mult, face: Some(feet), ..self.motion };
            } else {
                self.motion = Motion::face(feet);
            }
            return;
        }
        self.dash_t += dt;
        let (run_s, pause_s) = spec.dash_s;
        if self.dash_run && self.dash_t >= run_s {
            self.dash_run = false;
            self.dash_t = 0.0;
        } else if !self.dash_run && self.dash_t >= pause_s {
            self.dash_run = true;
            self.dash_t = 0.0;
            if self.rng.next_f32() < 0.3 || self.stuck_t > 0.5 {
                self.strafe = -self.strafe;
            }
        }
        let side = Vec3::new(-to.z, 0.0, to.x) * self.strafe;
        let dir = if d > hi {
            (to * 0.85 + side * 0.35).normalize()
        } else if d < lo {
            (-to * 0.8 + side * 0.6).normalize()
        } else {
            side
        };
        let speed = if self.dash_run || d > hi * 1.3 { spec.moves.run_mps * mult } else { 0.0 };
        self.motion = Motion { dir, speed, face: Some(feet), ..self.motion };
    }

    fn skitter_rush(&mut self, spec: &KindSpec, _p: &Perception, frames: &[Frame], seen_now: bool, dt: f32) {
        let m = spec.melee;
        let Some(f) = self.target_frame(frames) else {
            let at = self.interest.unwrap_or(self.home);
            self.go(at, spec.moves.run_mps, None, 0.5);
            return;
        };
        let flat = Vec3::new(f.feet.x - self.pose.pos.x, 0.0, f.feet.z - self.pose.pos.z);
        let d = flat.length();
        match self.act {
            Act::None => {
                if seen_now && d <= m.trigger_m {
                    self.set_act(Act::MeleeWindup);
                    self.motion = Motion::face(f.feet);
                    return;
                }
                // bursts of running, zig-zagging at it
                self.dash_t += dt;
                let (run_s, pause_s) = spec.dash_s;
                if self.dash_run && self.dash_t >= run_s {
                    self.dash_run = false;
                    self.dash_t = 0.0;
                } else if !self.dash_run && self.dash_t >= pause_s {
                    self.dash_run = true;
                    self.dash_t = 0.0;
                    self.strafe = -self.strafe;
                }
                let to = flat.normalize_or(Vec3::Z);
                let side = Vec3::new(-to.z, 0.0, to.x) * self.strafe;
                let zig = if d > 4.0 { 0.55 } else { 0.0 };
                let dir = (to + side * zig).normalize();
                let speed = if self.dash_run { spec.moves.run_mps } else { 0.0 };
                self.motion = Motion { dir, speed, face: Some(f.feet), ..self.motion };
            }
            Act::MeleeWindup => {
                self.motion = Motion::face(f.feet);
                if self.act_t >= m.windup_s {
                    let from = self.pose.pos;
                    let reach = (f.centre - from).length().min(m.reach_m);
                    let to = from + (f.centre - from).normalize_or(Vec3::Y) * reach - Vec3::Y * spec.body.at.1;
                    self.lunge_from = from;
                    self.lunge_to = to;
                    self.set_act(Act::Melee);
                    self.motion.leap = Some(Leap { from, to, time_s: m.time_s, apex: m.leap_h });
                }
            }
            Act::Melee => {
                self.motion.leap =
                    Some(Leap { from: self.lunge_from, to: self.lunge_to, time_s: m.time_s, apex: m.leap_h });
                if self.act_t >= m.time_s {
                    if f.centre.distance(self.centre(spec)) <= m.hit_m + 0.4 {
                        let offset = (self.pose.pos - f.feet).clamp_length_max(0.45);
                        self.latch =
                            Some(Latch { victim: f.id, zone: m.zone, offset: Vec3::new(offset.x, 0.85, offset.z) });
                        self.set_act(Act::Latched);
                    } else {
                        self.set_act(Act::Recover);
                    }
                }
            }
            Act::Recover => {
                self.motion = Motion::face(f.feet);
                if self.act_t >= 0.4 {
                    self.set_act(Act::None);
                }
            }
            _ => {}
        }
    }

    /// A latched SKITTER rides its frame until its tell runs out, then discharges and is spent. It falls off when the
    /// frame is gone (dead, or out of the game).
    fn hold_on(&mut self, spec: &KindSpec, frames: &[Frame], mut orders: Vec<Order>) -> Vec<Order> {
        let Some(l) = self.latch else {
            self.set_act(Act::None);
            return orders;
        };
        let Some(f) = frames.iter().find(|f| f.id == l.victim) else {
            self.latch = None;
            self.set_act(Act::Recover);
            return orders;
        };
        self.motion =
            Motion { pin: Some(f.feet + l.offset), face: Some(f.centre), dt: self.motion.dt, ..Motion::default() };
        if self.act_t >= spec.melee.recover_s {
            let m = spec.melee;
            orders.push(Order::Strike {
                victim: l.victim,
                damage: m.damage,
                zone: l.zone,
                slow_s: m.slow_s,
                regen_pause_s: m.regen_pause_s,
            });
            self.destroy();
            orders.push(Order::Spent);
        }
        orders
    }

    /// What clients need to show it (its replicated status): the mind, the act and when it began, its broken parts
    /// and who it holds.
    pub fn status(&self, act_tick: u32) -> Status {
        Status { mind: self.mind, act: self.act, act_tick, broken: self.broken, latch: self.latch.map(|l| l.victim) }
    }
}

/// A machine as clients see it, changed only when its mind, act or parts change.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Status {
    pub mind: Mind,
    pub act: Act,
    /// The host tick its act began (every client plays the same tell at the same moment).
    pub act_tick: u32,
    pub broken: u16,
    /// The frame a SKITTER holds.
    pub latch: Option<u64>,
}

/// `dir` turned off by up to `spread_deg` (uniform in a cone, from the machine's own seed).
pub fn jitter(dir: Vec3, spread_deg: f32, rng: &mut SplitMix) -> Vec3 {
    let a = spread_deg.to_radians() * rng.next_f32().sqrt();
    let spin = rng.next_f32() * std::f32::consts::TAU;
    let side = if dir.cross(Vec3::Y).length_squared() < 1e-6 { Vec3::X } else { dir.cross(Vec3::Y).normalize() };
    let up = side.cross(dir).normalize();
    (dir * a.cos() + (side * spin.cos() + up * spin.sin()) * a.sin()).normalize()
}
