//! Sight and hearing (ENEMIES A4). Sight: a view cone with a fast central focus, and a detection meter per enemy that
//! fills by how much of the body shows (head, chest, hips: a third each), how near, how it moves, whether it fires, and
//! where in the cone it is; nothing is known at once and nothing behind the agent is seen. Hearing: a sound within its
//! radius (times the agent's `hearing_mult`) is heard, at a spot off by a share of the distance.
//!
//! Cost (AI_TECH 4): the cone and range are vector maths; rays (up to three per body) only for bodies inside both; sight
//! runs at `update_hz` while someone is in the cone and `idle_hz` otherwise, integrating over the time between looks.

use super::memory::{Memory, MemorySpec};
use super::{Body, CHEST, Gait, HEAD, HIPS, Noise};
use crate::rng::SplitMix;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `bots.ron` `sight`: the numbers every skill shares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SightSpec {
    /// Full detection speed within this (m) ...
    pub near_m: f32,
    /// ... falling linearly to `far_mult` of it here and beyond (m).
    pub far_m: f32,
    pub far_mult: f32,
    /// Sight reaches the gun's engagement range plus this (m); nothing further is seen.
    pub max_margin_m: f32,
    /// Detection speed at the cone's edge (the focus is 1).
    pub edge_mult: f32,
    /// Detection speed by how the body moves.
    pub sprint_mult: f32,
    pub moving_mult: f32,
    pub still_mult: f32,
    pub crouch_still_mult: f32,
    /// In a dark interior.
    pub dark_mult: f32,
    /// A muzzle firing in view within this fills the meter at once (m).
    pub firing_m: f32,
    /// The meter drains this fast out of sight (per s).
    pub drain_per_s: f32,
    /// A known contact whose meter drains below this is a memory, no longer a live target.
    pub lose_at: f32,
    /// A half-filled meter at least this makes the agent look that way.
    pub suspect_at: f32,
    /// Being hit fills the shooter's meter by this.
    pub hit_fill: f32,
    /// Looks per second with someone in the cone, and without.
    pub update_hz: f32,
    pub idle_hz: f32,
}

/// `bots.ron` `hearing`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HearingSpec {
    /// A heard spot is off by up to this share of the distance ...
    pub error_frac: f32,
    /// ... times `loud_error_mult` for a sound that carries at least `loud_m`.
    pub loud_m: f32,
    pub loud_error_mult: f32,
    /// A gun without its own `noise_m` in weapons.ron carries this far (m).
    pub gun_default_m: f32,
    /// A hit taken places the shooter within this many degrees of its true direction (the damage indicator).
    pub hit_error_deg: f32,
}

/// One skill level's senses (`bots.ron` `skills.*.senses`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillSenses {
    /// The view cone, and its fast centre (full degrees).
    pub fov_deg: f32,
    pub focus_deg: f32,
    /// The meter's speed (per s) for a whole body walking in the focus within `near_m`.
    pub detect_rate: f32,
    /// Hearing radii times this.
    pub hearing_mult: f32,
}

/// Everything one look needs.
#[derive(Debug, Clone, Copy)]
pub struct SenseCfg<'a> {
    pub sight: &'a SightSpec,
    pub hearing: &'a HearingSpec,
    pub memory: &'a MemorySpec,
    pub skill: &'a SkillSenses,
    /// How far it sees at all (m): its gun's range plus `max_margin_m`.
    pub max_m: f32,
}

/// Where it looks from and along.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eyes {
    pub at: Vec3,
    /// Unit view direction.
    pub dir: Vec3,
}

/// Detection speed for a point at `p` by where it is in the cone: 0 outside, 1 in the focus, falling to `edge_mult`
/// at the edge.
pub fn cone_mult(sight: &SightSpec, skill: &SkillSenses, eyes: Eyes, p: Vec3) -> f32 {
    let d = p - eyes.at;
    let len = d.length();
    if len < 1e-3 {
        return 1.0;
    }
    let off = eyes.dir.angle_between(d / len).to_degrees();
    let (half, focus) = (skill.fov_deg * 0.5, (skill.focus_deg * 0.5).min(skill.fov_deg * 0.5));
    if off > half {
        0.0
    } else if off <= focus {
        1.0
    } else {
        let t = (off - focus) / (half - focus).max(1e-3);
        1.0 + (sight.edge_mult - 1.0) * t
    }
}

/// Detection speed by distance: 1 within `near_m`, `far_mult` at `far_m` and beyond, 0 past `max_m`.
pub fn range_mult(sight: &SightSpec, dist: f32, max_m: f32) -> f32 {
    if dist > max_m {
        0.0
    } else if dist <= sight.near_m {
        1.0
    } else {
        let t = ((dist - sight.near_m) / (sight.far_m - sight.near_m).max(1e-3)).min(1.0);
        1.0 + (sight.far_mult - 1.0) * t
    }
}

/// Detection speed by gait.
pub fn gait_mult(sight: &SightSpec, gait: Gait) -> f32 {
    match gait {
        Gait::Sprint => sight.sprint_mult,
        Gait::Moving => sight.moving_mult,
        Gait::Still => sight.still_mult,
        Gait::CrouchStill => sight.crouch_still_mult,
    }
}

/// How fast the meter fills (per s) for `body` at `dist` with the points in `mask` visible, at `cone` in the view cone.
pub fn detect_rate(cfg: &SenseCfg, body: &Body, dist: f32, mask: u8, cone: f32) -> f32 {
    let shown = mask.count_ones() as f32 / 3.0;
    let dark = if body.dark { cfg.sight.dark_mult } else { 1.0 };
    cfg.skill.detect_rate
        * shown
        * range_mult(cfg.sight, dist, cfg.max_m)
        * gait_mult(cfg.sight, body.gait)
        * cone
        * dark
}

/// Which of `body`'s points `sight(eye, point)` reaches (a line of sight with no smoke in the way).
pub fn visible_points(eye: Vec3, body: &Body, sight: &mut dyn FnMut(Vec3, Vec3) -> bool) -> u8 {
    let mut mask = 0;
    for (bit, p) in [(CHEST, body.chest), (HEAD, body.head), (HIPS, body.hips)] {
        if sight(eye, p) {
            mask |= bit;
        }
    }
    mask
}

/// Whether an ear at `ear` hears `noise` (radius times `mult`), and where it places it: off by up to `error_frac` of
/// the distance (less for loud sounds), across the ground.
pub fn hear(h: &HearingSpec, mult: f32, ear: Vec3, noise: &Noise, rng: &mut SplitMix) -> Option<(Vec3, f32)> {
    let r = noise.radius_m * mult;
    let d = ear.distance(noise.at);
    if r <= 0.0 || d > r {
        return None;
    }
    let frac = if noise.radius_m >= h.loud_m { h.error_frac * h.loud_error_mult } else { h.error_frac };
    let err = d * frac;
    let a = rng.next_f32() * std::f32::consts::TAU;
    let off = err * rng.next_f32().sqrt();
    Some((noise.at + Vec3::new(a.cos(), 0.0, a.sin()) * off, err))
}

/// One agent's senses and memory.
#[derive(Debug, Clone)]
pub struct Perception {
    pub memory: Memory,
    /// Seconds until the next look, and the time gathered since the last one.
    wait_s: f32,
    since_s: f32,
    rng: SplitMix,
    /// Sight rays cast so far (for the cost budget).
    pub rays: u64,
}

impl Perception {
    /// Seeded; the first look is offset by `phase` (0 to 1) of a look's period, so agents spread their looks over ticks.
    pub fn new(seed: u64, phase: f32) -> Self {
        Self {
            memory: Memory::default(),
            wait_s: phase.clamp(0.0, 1.0) * 0.1,
            since_s: 0.0,
            rng: SplitMix::from_parts(&[seed, 0x5345_4e53_4553]),
            rays: 0,
        }
    }

    /// One tick of `dt`: on its beat, a look at the `enemies` and a listen to the `noises` (from enemies), with
    /// `sight(a, b)` telling whether a ray reaches (walls and smoke). The memory then forgets what is old.
    pub fn tick(
        &mut self,
        cfg: &SenseCfg,
        eyes: Eyes,
        enemies: &[Body],
        noises: &[Noise],
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
        now: f32,
        dt: f32,
    ) {
        self.since_s += dt;
        self.wait_s -= dt;
        if self.wait_s > 0.0 {
            return;
        }
        let elapsed = std::mem::take(&mut self.since_s);
        let busy = self.look(cfg, eyes, enemies, sight, now, elapsed);
        self.listen(cfg, eyes.at, noises, now);
        self.memory.forget(cfg.memory, now);
        let hz = if busy { cfg.sight.update_hz } else { cfg.sight.idle_hz };
        self.wait_s += 1.0 / hz.max(0.1);
        if self.wait_s <= 0.0 {
            self.wait_s = 1.0 / hz.max(0.1);
        }
    }

    /// Sight over `elapsed` seconds: each enemy's meter fills or drains. True when anyone was in the cone.
    pub fn look(
        &mut self,
        cfg: &SenseCfg,
        eyes: Eyes,
        enemies: &[Body],
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
        now: f32,
        elapsed: f32,
    ) -> bool {
        let mut busy = false;
        for c in self.memory.iter_mut() {
            c.visible = false;
        }
        for b in enemies {
            let dist = eyes.at.distance(b.chest);
            let cone = if dist <= cfg.max_m { cone_mult(cfg.sight, cfg.skill, eyes, b.chest) } else { 0.0 };
            if cone <= 0.0 {
                continue;
            }
            busy = true;
            self.rays += 3;
            let mask = visible_points(eyes.at, b, sight);
            if mask == 0 {
                continue;
            }
            let rate = detect_rate(cfg, b, dist, mask, cone);
            self.memory.saw(b.id, b.points(), mask, b.vel, now);
            let c = self.memory.entry(b.id);
            c.meter = if b.firing && dist <= cfg.sight.firing_m { 1.0 } else { (c.meter + rate * elapsed).min(1.0) };
            if c.meter >= 1.0 {
                c.known = true;
            }
        }
        for c in self.memory.iter_mut().filter(|c| !c.visible) {
            c.meter = (c.meter - cfg.sight.drain_per_s * elapsed).max(0.0);
            if c.known && c.meter < cfg.sight.lose_at {
                c.known = false;
            }
        }
        busy
    }

    /// Hearing: each noise within its radius (times `hearing_mult`) places its maker, roughly.
    pub fn listen(&mut self, cfg: &SenseCfg, ear: Vec3, noises: &[Noise], now: f32) {
        for n in noises {
            if let Some((at, err)) = hear(cfg.hearing, cfg.skill.hearing_mult, ear, n, &mut self.rng) {
                self.memory.heard(n.from, at, err, now);
            }
        }
    }

    /// A hit taken: the shooter's rough direction (as a player's damage indicator gives it) and a fuller meter. `from`:
    /// the shooter's id and position, when the host knows them.
    pub fn on_hit(&mut self, cfg: &SenseCfg, ear: Vec3, from: Option<(u64, Vec3)>, now: f32) {
        let Some((id, at)) = from else { return };
        let to = at - ear;
        let dist = to.length();
        let spread = cfg.hearing.hit_error_deg.to_radians() * self.rng.next_signed();
        let (s, c) = spread.sin_cos();
        let rough = Vec3::new(to.x * c - to.z * s, to.y, to.x * s + to.z * c);
        let err = dist * cfg.hearing.hit_error_deg.to_radians();
        self.memory.heard(id, ear + rough, err, now);
        let m = self.memory.entry(id);
        m.meter = (m.meter + cfg.sight.hit_fill).min(1.0);
        if m.meter >= 1.0 && m.visible {
            m.known = true;
        }
    }

    /// An EMP stun: every meter empties and nothing is known.
    pub fn blind(&mut self) {
        for c in self.memory.iter_mut() {
            c.meter = 0.0;
            c.known = false;
            c.visible = false;
        }
    }

    /// A per-tick check of the one body it fights (one to three rays): its point to aim at, or none when out of sight
    /// now. `prefer` names the point to try first ([`HEAD`], [`CHEST`] or [`HIPS`]). Updates the contact.
    pub fn track(
        &mut self,
        eye: Vec3,
        body: &Body,
        prefer: u8,
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
        now: f32,
    ) -> Option<u8> {
        let order = match prefer {
            HEAD => [HEAD, CHEST, HIPS],
            HIPS => [HIPS, CHEST, HEAD],
            _ => [CHEST, HEAD, HIPS],
        };
        let point = |bit: u8| match bit {
            HEAD => body.head,
            HIPS => body.hips,
            _ => body.chest,
        };
        let mut seen = None;
        for bit in order {
            self.rays += 1;
            if sight(eye, point(bit)) {
                seen = Some(bit);
                break;
            }
        }
        let c = self.memory.entry(body.id);
        match seen {
            Some(bit) => {
                let mask = c.mask | bit;
                self.memory.saw(body.id, body.points(), mask, body.vel, now);
            }
            None => c.visible = false,
        }
        seen
    }
}
