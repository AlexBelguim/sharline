//! Legs, in every mode (AI_TECH step 1.5; ENEMIES A: "move like a person"). A person in a gunfight mostly holds an angle:
//! stands or crouches and shoots, and at range stops to shoot. In a close duel they strafe in short bursts, commit to a
//! direction and change it at uneven moments, not on a beat. Hurt, they break for cover, wait, and peek back out where
//! they came from. After a kill they leave the spot. [`Footwork`] does that, with the numbers per BOT SKILL
//! (`bots.ron` `skills.*.footwork`) and the shared ones in `bots.ron` `legs`.
//!
//! Before each step a local probe checks the way: a box sweep for walls, a ray down for the ground, so a bot never
//! walks into a wall or off a ledge; a blocked strafe turns round, a blocked walk ends.

use super::between;
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `bots.ron` `legs`: what every skill shares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegsSpec {
    /// The distance it keeps from its target (m); a gun with a shorter range keeps `keep_gun_frac` of that range.
    pub keep_m: f32,
    pub keep_gun_frac: f32,
    /// Closer than `close_frac` of the keep it backs off, further than `far_frac` it closes in (walking straight).
    pub close_frac: f32,
    pub far_frac: f32,
    /// How far ahead it probes the way (m), the step it may climb (m), and the drop it refuses (m).
    pub probe_m: f32,
    pub step_up_m: f32,
    pub max_drop_m: f32,
    /// Where it looks for cover: this many directions round it, at these two distances (m).
    pub cover_dirs: u32,
    pub cover_m: (f32, f32),
    /// A walk to cover, a peek or a new spot gives up after this long (s), or within `arrive_m` of the spot.
    pub walk_timeout_s: f32,
    pub arrive_m: f32,
}

/// `bots.ron` `skills.*.footwork`: how one BOT SKILL moves in a fight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FootworkSpec {
    /// Within this distance (m) a fight is a duel, where strafe bursts happen at `burst_chance`; beyond it, at
    /// `far_burst_chance`.
    pub duel_m: f32,
    /// When a hold ends: the chance the next is a burst (a burst is always followed by a hold).
    pub burst_chance: f32,
    pub far_burst_chance: f32,
    /// A burst's length (s), rolled.
    pub burst_s: (f32, f32),
    /// Inside a burst: after this long (s, rolled, skewed short) it may change direction, at `flip_chance`; else it
    /// keeps going and rolls again. So changes come at uneven moments.
    pub flip_s: (f32, f32),
    pub flip_chance: f32,
    /// A hold: standing (or crouched) still, aiming (s, rolled).
    pub hold_s: (f32, f32),
    /// Beyond `duel_m`, the chance a hold is crouched.
    pub crouch_hold_chance: f32,
    /// Shooting at a target further than this (m) it stops: a burst ends and holds stay still.
    pub stop_to_shoot_m: f32,
    /// Hurt on its health: the chance it breaks for cover (when there is any near), and how long it stays there (s)
    /// before it peeks back out.
    pub hurt_cover_chance: f32,
    pub cover_s: (f32, f32),
    /// Its target dropped: the chance it moves to a new spot this far away (m).
    pub kill_move_chance: f32,
    pub reposition_m: (f32, f32),
}

fn finite_pos(all: &[f32]) -> bool {
    all.iter().all(|x| x.is_finite() && *x >= 0.0)
}

fn range_ok((lo, hi): (f32, f32)) -> bool {
    lo >= 0.0 && lo <= hi
}

impl LegsSpec {
    pub fn validate(&self) -> Result<(), String> {
        let all = [
            self.keep_m,
            self.keep_gun_frac,
            self.close_frac,
            self.far_frac,
            self.probe_m,
            self.step_up_m,
            self.max_drop_m,
            self.cover_m.0,
            self.cover_m.1,
            self.walk_timeout_s,
            self.arrive_m,
        ];
        if !finite_pos(&all) || !range_ok(self.cover_m) {
            return Err("legs: every number finite and 0 or more, cover_m min <= max".into());
        }
        if self.close_frac >= self.far_frac || self.probe_m <= 0.0 || self.arrive_m <= 0.0 {
            return Err("legs: close_frac < far_frac, probe_m and arrive_m above 0".into());
        }
        Ok(())
    }

    /// The distance kept with a gun that engages no further than `engage_m`.
    pub fn keep_for(&self, engage_m: f32) -> f32 {
        self.keep_m.min(engage_m * self.keep_gun_frac).max(2.0)
    }
}

impl FootworkSpec {
    pub fn validate(&self) -> Result<(), String> {
        let all = [
            self.duel_m,
            self.burst_chance,
            self.far_burst_chance,
            self.flip_chance,
            self.crouch_hold_chance,
            self.stop_to_shoot_m,
            self.hurt_cover_chance,
            self.kill_move_chance,
        ];
        let ranges = [self.burst_s, self.flip_s, self.hold_s, self.cover_s, self.reposition_m];
        if !finite_pos(&all) || !ranges.iter().all(|r| r.0.is_finite() && r.1.is_finite() && range_ok(*r)) {
            return Err("footwork: every number finite and 0 or more, each (min, max) with min <= max".into());
        }
        let chances = [
            self.burst_chance,
            self.far_burst_chance,
            self.flip_chance,
            self.crouch_hold_chance,
            self.hurt_cover_chance,
            self.kill_move_chance,
        ];
        if chances.iter().any(|c| *c > 1.0) || self.burst_s.0 <= 0.0 || self.flip_s.0 <= 0.0 || self.hold_s.0 <= 0.0 {
            return Err("footwork: chances at most 1; burst_s, flip_s and hold_s above 0".into());
        }
        Ok(())
    }
}

/// This tick's legs: the way to walk (across, unit, or zero) and whether to crouch.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LegsOut {
    pub dir: Vec3,
    pub crouch: bool,
}

/// What the legs are doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Move {
    /// Still (or crouched), aiming; a new choice after `left_s`.
    Hold { left_s: f32, crouch: bool },
    /// Strafing to `side` (+1 right of the line to the target, -1 left); it may change side in `flip_in_s`.
    Burst { left_s: f32, side: f32, flip_in_s: f32 },
    /// Walking to cover at `to`, then waiting `wait_s` there, crouched; then a peek back to `back`.
    Cover { to: Vec3, back: Vec3, wait_s: f32, left_s: f32 },
    /// Stepping back out toward `to` (where it broke for cover) until it is shooting again or there.
    Peek { to: Vec3, left_s: f32 },
    /// Leaving the spot after a kill, to `to`.
    Relocate { to: Vec3, left_s: f32 },
}

/// One agent's footwork.
#[derive(Debug, Clone)]
pub struct Footwork {
    pub mode: Move,
    /// The last strafe side, so a new burst may carry on the same way.
    pub side: f32,
    rng: SplitMix,
}

impl Footwork {
    pub fn new(seed: u64) -> Self {
        let mut rng = SplitMix::from_parts(&[seed, 0x5354_5241_4645]);
        let side = if rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
        Self { mode: Move::Hold { left_s: 0.0, crouch: false }, side, rng }
    }

    /// Walking somewhere of its own (cover, a peek, a new spot): the host lets the legs move even out of a fight.
    pub fn walking(&self) -> bool {
        matches!(self.mode, Move::Cover { .. } | Move::Peek { .. } | Move::Relocate { .. })
    }

    /// Hurt on its health by a threat at `threat`: maybe break for cover (the nearest reachable spot the threat cannot
    /// see), at the skill's `hurt_cover_chance`. Already in cover or on the way: nothing changes.
    pub fn on_hurt(
        &mut self,
        l: &LegsSpec,
        f: &FootworkSpec,
        world: &CollisionWorld,
        feet: Vec3,
        half: Vec3,
        threat: Vec3,
    ) {
        if matches!(self.mode, Move::Cover { .. }) || self.rng.next_f32() >= f.hurt_cover_chance {
            return;
        }
        if let Some(to) = find_cover(l, world, feet, half, threat, &mut self.rng) {
            let wait_s = between(&mut self.rng, f.cover_s);
            self.mode = Move::Cover { to, back: feet, wait_s, left_s: l.walk_timeout_s };
        }
    }

    /// Its target dropped: maybe leave the spot, at the skill's `kill_move_chance`.
    pub fn on_kill(&mut self, l: &LegsSpec, f: &FootworkSpec, world: &CollisionWorld, feet: Vec3, half: Vec3) {
        if self.walking() || self.rng.next_f32() >= f.kill_move_chance {
            return;
        }
        let r = between(&mut self.rng, f.reposition_m);
        let a0 = self.rng.next_f32() * std::f32::consts::TAU;
        for k in 0..l.cover_dirs.max(1) {
            let a = a0 + k as f32 * std::f32::consts::TAU / l.cover_dirs.max(1) as f32;
            let to = feet + Vec3::new(a.cos(), 0.0, a.sin()) * r;
            if reachable(l, world, feet, half, to) {
                self.mode = Move::Relocate { to, left_s: l.walk_timeout_s };
                return;
            }
        }
    }

    /// One tick. `target`: where it believes its target is, in a fight (`None` out of one); `shooting`: it is aiming to
    /// fire at it. `None`: the legs have nothing to do (out of a fight and not walking anywhere).
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        l: &LegsSpec,
        f: &FootworkSpec,
        world: &CollisionWorld,
        feet: Vec3,
        half: Vec3,
        target: Option<Vec3>,
        keep_m: f32,
        shooting: bool,
        dt: f32,
    ) -> Option<LegsOut> {
        // Walks of its own first: cover, a peek, a new spot.
        match self.mode {
            Move::Cover { to, back, wait_s, left_s } => {
                let left_s = left_s - dt;
                if let Some(dir) = self.walk_to(l, world, feet, half, to, left_s) {
                    self.mode = Move::Cover { to, back, wait_s, left_s };
                    return Some(LegsOut { dir, crouch: false });
                }
                // There (or stuck): wait crouched, then peek.
                let wait_s = wait_s - dt;
                self.mode = if wait_s > 0.0 {
                    Move::Cover { to: feet, back, wait_s, left_s: 0.0 }
                } else {
                    Move::Peek { to: back, left_s: l.walk_timeout_s }
                };
                return Some(LegsOut { dir: Vec3::ZERO, crouch: wait_s > 0.0 });
            }
            Move::Peek { to, left_s } => {
                let left_s = left_s - dt;
                // Out far enough to shoot again: hold and shoot.
                if !shooting && let Some(dir) = self.walk_to(l, world, feet, half, to, left_s) {
                    self.mode = Move::Peek { to, left_s };
                    return Some(LegsOut { dir, crouch: false });
                }
                self.mode = Move::Hold { left_s: between(&mut self.rng, f.hold_s), crouch: false };
            }
            Move::Relocate { to, left_s } => {
                let left_s = left_s - dt;
                if let Some(dir) = self.walk_to(l, world, feet, half, to, left_s) {
                    self.mode = Move::Relocate { to, left_s };
                    return Some(LegsOut { dir, crouch: false });
                }
                self.mode = Move::Hold { left_s: 0.0, crouch: false };
            }
            Move::Hold { .. } | Move::Burst { .. } => {}
        }
        let target = target?;
        let to = Vec3::new(target.x - feet.x, 0.0, target.z - feet.z);
        let dist = to.length();
        let fwd = to.normalize_or_zero();
        let stop = shooting && dist > f.stop_to_shoot_m;
        // A choice when the hold or burst runs out; a burst also ends when it is time to stop and shoot.
        let over = match &mut self.mode {
            Move::Hold { left_s, .. } => {
                *left_s -= dt;
                *left_s <= 0.0
            }
            Move::Burst { left_s, .. } => {
                *left_s -= dt;
                *left_s <= 0.0 || stop
            }
            _ => true,
        };
        if over {
            // After a burst it always holds a moment: a person stops to shoot between moves.
            let after_burst = matches!(self.mode, Move::Burst { .. });
            let chance = if stop || after_burst {
                0.0
            } else if dist <= f.duel_m {
                f.burst_chance
            } else {
                f.far_burst_chance
            };
            self.mode = if self.rng.next_f32() < chance {
                // Half the time it carries on the way it last went: a person commits.
                if self.rng.next_f32() < 0.5 {
                    self.side = -self.side;
                }
                Move::Burst { left_s: between(&mut self.rng, f.burst_s), side: self.side, flip_in_s: self.flip_in(f) }
            } else {
                let crouch = dist > f.duel_m && self.rng.next_f32() < f.crouch_hold_chance;
                Move::Hold { left_s: between(&mut self.rng, f.hold_s), crouch }
            };
        }
        // Too close or too far: a burst drifts along the line too.
        let closer = if dist > keep_m * l.far_frac {
            1.0
        } else if dist < keep_m * l.close_frac {
            -1.0
        } else {
            0.0
        };
        let line = fwd * closer;
        let line_ok = |d: Vec3| d != Vec3::ZERO && clear(l, world, feet, half, d);
        match self.mode {
            Move::Hold { crouch, .. } => {
                // Holding an angle while it shoots: feet still. Out of shooting it keeps its distance.
                let dir = if !shooting && line_ok(line) { line } else { Vec3::ZERO };
                Some(LegsOut { dir, crouch: crouch && dir == Vec3::ZERO })
            }
            Move::Burst { left_s, mut side, mut flip_in_s } => {
                flip_in_s -= dt;
                if flip_in_s <= 0.0 {
                    if self.rng.next_f32() < f.flip_chance {
                        side = -side;
                    }
                    flip_in_s = self.flip_in(f);
                }
                let across = |s: f32| (Vec3::new(-fwd.z, 0.0, fwd.x) * s + line).normalize_or_zero();
                let mut dir = across(side);
                if !line_ok(dir) {
                    side = -side;
                    dir = across(side);
                    if !line_ok(dir) {
                        dir = if line_ok(line) { line } else { Vec3::ZERO };
                    }
                }
                self.side = side;
                self.mode = Move::Burst { left_s, side, flip_in_s };
                Some(LegsOut { dir, crouch: false })
            }
            _ => Some(LegsOut::default()),
        }
    }

    /// Time to the next chance of a side change: skewed short (most are quick, a few long), so no beat shows.
    fn flip_in(&mut self, f: &FootworkSpec) -> f32 {
        let u = self.rng.next_f32();
        f.flip_s.0 + (f.flip_s.1 - f.flip_s.0) * u * u
    }

    /// The way toward `to` while it is still away, there is time left and the way is clear.
    fn walk_to(
        &self,
        l: &LegsSpec,
        world: &CollisionWorld,
        feet: Vec3,
        half: Vec3,
        to: Vec3,
        left_s: f32,
    ) -> Option<Vec3> {
        let d = Vec3::new(to.x - feet.x, 0.0, to.z - feet.z);
        if left_s <= 0.0 || d.length() <= l.arrive_m {
            return None;
        }
        let dir = d.normalize();
        clear(l, world, feet, half, dir).then_some(dir)
    }
}

/// Whether a step of `probe_m` along `dir` (across, unit) from `feet` is free: no wall in a box sweep (the box raised by
/// the step it may climb) and ground under the far end within `max_drop_m`.
pub fn clear(l: &LegsSpec, world: &CollisionWorld, feet: Vec3, half: Vec3, dir: Vec3) -> bool {
    let h = Vec3::new(half.x, (half.y - l.step_up_m * 0.5).max(0.1), half.z);
    let c = feet + Vec3::Y * (l.step_up_m + h.y + 0.02);
    let end = c + dir * l.probe_m;
    if world.trace_box(c, end, h).hit() {
        return false;
    }
    let ahead = feet + dir * (l.probe_m + half.x) + Vec3::Y * l.step_up_m;
    world.raycast(ahead, Vec3::NEG_Y, l.step_up_m + l.max_drop_m).is_some()
}

/// Whether it can walk straight from `feet` to `to`: no wall on the way, ground there.
fn reachable(l: &LegsSpec, world: &CollisionWorld, feet: Vec3, half: Vec3, to: Vec3) -> bool {
    let h = Vec3::new(half.x, (half.y - l.step_up_m * 0.5).max(0.1), half.z);
    let lift = Vec3::Y * (l.step_up_m + h.y + 0.02);
    !world.trace_box(feet + lift, to + lift, h).hit()
        && world.raycast(to + Vec3::Y * l.step_up_m, Vec3::NEG_Y, l.step_up_m + l.max_drop_m).is_some()
}

/// The nearest spot round `feet` it can walk to where `threat` cannot see its chest (`legs.cover_dirs` directions at
/// `legs.cover_m`), if any.
pub fn find_cover(
    l: &LegsSpec,
    world: &CollisionWorld,
    feet: Vec3,
    half: Vec3,
    threat: Vec3,
    rng: &mut SplitMix,
) -> Option<Vec3> {
    let n = l.cover_dirs.max(1);
    let a0 = rng.next_f32() * std::f32::consts::TAU;
    let mut best: Option<(f32, Vec3)> = None;
    for r in [l.cover_m.0, l.cover_m.1] {
        for k in 0..n {
            let a = a0 + k as f32 * std::f32::consts::TAU / n as f32;
            let to = feet + Vec3::new(a.cos(), 0.0, a.sin()) * r;
            let chest = to + Vec3::Y * (half.y * 1.3);
            if world.line_of_sight(threat, chest) || !reachable(l, world, feet, half, to) {
                continue;
            }
            if best.is_none_or(|(d, _)| r < d) {
                best = Some((r, to));
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|(_, p)| p)
}
