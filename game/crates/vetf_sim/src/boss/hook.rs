//! The hook a boss throws on a wire: his arm swings back (the tell), the hook flies straight, and the first frame it
//! meets is dragged toward him and set down slowed. Cover stops it, and a slide goes under it.

use super::clear;
use crate::movement::collision::CollisionWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HookSpec {
    pub windup_s: f32,
    pub lock_s: f32,
    pub range_m: f32,
    pub min_m: f32,
    pub speed_mps: f32,
    pub radius_m: f32,
    pub muzzle_up_m: f32,
    pub damage: f32,
    pub pull_m: f32,
    pub pull_mps: f32,
    pub lift_mps: f32,
    pub stop_m: f32,
    pub slow_s: f32,
    pub reel_mps: f32,
    pub every_s: f32,
    pub finish_mps: f32,
    pub finish_wait_s: f32,
}

impl HookSpec {
    pub(super) fn validate(&self) -> Result<(), String> {
        let all = [self.range_m, self.speed_mps, self.radius_m, self.pull_mps, self.reel_mps, self.finish_mps];
        if all.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("hook: ranges and speeds above 0".into());
        }
        // Fair attacks (design/systems/AI_REWORK.md section 8): a tell a player can answer.
        if self.windup_s < 0.4 || self.lock_s < 0.0 || self.lock_s > self.windup_s {
            return Err("hook: a wind-up of at least 0.4 s, lock_s within it".into());
        }
        if self.min_m < 0.0 || self.min_m >= self.range_m || self.pull_m < 0.0 || self.stop_m < 0.0 {
            return Err("hook: min_m under range_m, pull_m and stop_m not negative".into());
        }
        Ok(())
    }
}

/// A frame as the hook sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prey {
    pub id: u64,
    pub feet: Vec3,
    pub height: f32,
    pub radius: f32,
    /// Sliding: it goes under the hook.
    pub sliding: bool,
}

impl Prey {
    pub fn chest(&self) -> Vec3 {
        self.feet + Vec3::Y * (self.height * 0.65)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Phase {
    #[default]
    Ready,
    /// The arm swings back, `t` seconds in, aimed along `dir`.
    Windup { t: f32, target: u64, dir: Vec3 },
    /// Flying from `from` along `dir`, `dist` metres out.
    Fly { from: Vec3, dir: Vec3, dist: f32 },
    /// Dragging `victim` until they are `to_m` from him (or `left_s` runs out).
    Drag { victim: u64, to_m: f32, left_s: f32 },
    /// The wire reels in from `from`, `left` metres still out.
    Reel { from: Vec3, dir: Vec3, left: f32 },
}

/// A boss's hook.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hook {
    pub phase: Phase,
    /// Seconds until the next throw.
    pub wait_s: f32,
    /// A quest's order: drag this player all the way in and end their run.
    pub finish: Option<u64>,
    /// How long the order has waited for a clear line.
    pub finish_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    WindupStarted { target: u64 },
    Thrown,
    /// It bites: the damage lands and the drag starts.
    Caught { victim: u64 },
    /// Every tick of a drag: the victim's velocity.
    Pull { victim: u64, vel: Vec3 },
    /// Set down, slowed.
    Dropped { victim: u64 },
    /// The finishing hook brought them in: their run is over.
    Finished { victim: u64 },
    /// Stopped by cover, or out of wire.
    Missed,
}

/// How far along `from` + `dir` a ball of `radius` first touches the upright body `p`, within `max`.
pub fn meets(from: Vec3, dir: Vec3, max: f32, radius: f32, p: &Prey) -> Option<f32> {
    let r = radius + p.radius;
    let rel = from - p.feet;
    let (dx, dz) = (dir.x, dir.z);
    let a = dx * dx + dz * dz;
    let c = rel.x * rel.x + rel.z * rel.z - r * r;
    let at = if c <= 0.0 {
        0.0
    } else {
        if a < 1e-8 {
            return None;
        }
        let b = rel.x * dx + rel.z * dz;
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        (-b - disc.sqrt()) / a
    };
    if !(0.0..=max).contains(&at) {
        return None;
    }
    let y = from.y + dir.y * at - p.feet.y;
    (y >= -radius && y <= p.height + radius).then_some(at)
}

impl Hook {
    pub fn busy(&self) -> bool {
        self.phase != Phase::Ready
    }

    /// One tick. `feet` are the boss's, `target` whom he is after, `prey` everyone it can hit.
    pub fn step(
        &mut self,
        s: &HookSpec,
        world: &CollisionWorld,
        feet: Vec3,
        target: Option<u64>,
        prey: &[Prey],
        dt: f32,
    ) -> Vec<Event> {
        let mut out = Vec::new();
        let muzzle = feet + Vec3::Y * s.muzzle_up_m;
        let find = |id: u64| prey.iter().find(|p| p.id == id);
        let finishing = self.finish;
        match self.phase {
            Phase::Ready => {
                self.wait_s = (self.wait_s - dt).max(0.0);
                if let Some(p) = finishing.and_then(find) {
                    self.finish_s += dt;
                    if clear(world, muzzle, p.chest(), s.radius_m * 0.5) || self.finish_s >= s.finish_wait_s {
                        self.phase = Phase::Windup { t: 0.0, target: p.id, dir: aim(muzzle, p) };
                        out.push(Event::WindupStarted { target: p.id });
                    }
                } else if self.wait_s <= 0.0
                    && let Some(p) = target.and_then(find)
                {
                    let d = muzzle.distance(p.chest());
                    if (s.min_m..=s.range_m).contains(&d) && clear(world, muzzle, p.chest(), s.radius_m) {
                        self.phase = Phase::Windup { t: 0.0, target: p.id, dir: aim(muzzle, p) };
                        out.push(Event::WindupStarted { target: p.id });
                    }
                }
            }
            Phase::Windup { t, target, dir } => {
                let t = t + dt;
                let dir = match find(target) {
                    Some(p) if t < s.windup_s - s.lock_s => aim(muzzle, p),
                    _ => dir,
                };
                self.phase = if t >= s.windup_s {
                    out.push(Event::Thrown);
                    Phase::Fly { from: muzzle, dir, dist: 0.0 }
                } else {
                    Phase::Windup { t, target, dir }
                };
            }
            Phase::Fly { from, dir, dist } => {
                // The finishing hook homes in and stops for nothing.
                if let Some(p) = finishing.and_then(find) {
                    let to = p.chest() - from;
                    let next = dist + s.speed_mps * dt;
                    if next >= to.length() {
                        out.push(Event::Caught { victim: p.id });
                        self.phase = Phase::Drag { victim: p.id, to_m: s.stop_m, left_s: s.finish_wait_s };
                    } else {
                        self.phase = Phase::Fly { from, dir: to.normalize_or(dir), dist: next };
                    }
                    return out;
                }
                let step = (s.speed_mps * dt).min(s.range_m - dist).max(0.0);
                let at = from + dir * dist;
                let wall = world.trace_box(at, at + dir * step, Vec3::splat(s.radius_m * 0.5));
                let free = if wall.start_solid {
                    0.0
                } else if wall.hit() {
                    at.distance(wall.end)
                } else {
                    step
                };
                let hit = prey
                    .iter()
                    .filter(|p| !p.sliding)
                    .filter_map(|p| meets(at, dir, free, s.radius_m, p).map(|d| (d, p)))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, p)) = hit {
                    out.push(Event::Caught { victim: p.id });
                    let d = flat(p.feet - feet).length();
                    let to_m = (d - s.pull_m).max(s.stop_m);
                    let left_s = s.pull_m / s.pull_mps + 0.35;
                    self.phase = Phase::Drag { victim: p.id, to_m, left_s };
                } else if free < step - 1e-4 || dist + step >= s.range_m - 1e-3 {
                    out.push(Event::Missed);
                    self.phase = Phase::Reel { from, dir, left: dist + free };
                } else {
                    self.phase = Phase::Fly { from, dir, dist: dist + step };
                }
            }
            Phase::Drag { victim, to_m, left_s } => {
                let left_s = left_s - dt;
                let Some(p) = find(victim) else {
                    // Dead or gone: nothing on the hook.
                    self.reel(muzzle, muzzle - Vec3::Y * 0.1);
                    self.wait_s = s.every_s;
                    return out;
                };
                let to = feet - p.feet;
                let near = to.length() <= to_m + s.finish_mps.max(s.pull_mps) * dt;
                if finishing == Some(victim) {
                    // (in his reach, or stuck on something on the way)
                    if near || left_s <= 0.0 {
                        out.push(Event::Finished { victim });
                        self.finish = None;
                        self.finish_s = 0.0;
                        self.reel(muzzle, p.chest());
                    } else {
                        out.push(Event::Pull { victim, vel: to.normalize_or_zero() * s.finish_mps });
                        self.phase = Phase::Drag { victim, to_m, left_s };
                    }
                } else if flat(to).length() <= to_m + s.pull_mps * dt * 0.5 || left_s <= 0.0 {
                    out.push(Event::Dropped { victim });
                    self.reel(muzzle, p.chest());
                } else {
                    out.push(Event::Pull { victim, vel: flat(to).normalize_or_zero() * s.pull_mps + Vec3::Y * s.lift_mps });
                    self.phase = Phase::Drag { victim, to_m, left_s };
                }
            }
            Phase::Reel { from, dir, left } => {
                let left = left - s.reel_mps * dt;
                self.phase = if left <= 0.0 {
                    self.wait_s = s.every_s;
                    Phase::Ready
                } else {
                    Phase::Reel { from, dir, left }
                };
            }
        }
        out
    }

    fn reel(&mut self, muzzle: Vec3, end: Vec3) {
        let v = end - muzzle;
        self.phase = Phase::Reel { from: muzzle, dir: v.normalize_or(Vec3::NEG_Y), left: v.length() };
    }
}

fn aim(muzzle: Vec3, p: &Prey) -> Vec3 {
    (p.chest() - muzzle).normalize_or(Vec3::NEG_Z)
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}
