//! The yard crane's big hook, swung across the ground. It is drawn back on its wire (the tell), then sweeps there and
//! back like a pendulum while its shadow runs ahead of it. Where it is depends only on the run and the time, so the
//! host and every client agree from one small record ([`SwingRun`]).
//!
//! The wire hangs from one of a crane's beams, which can be driving along its rails: whoever poses it gives the beam's
//! ends at that moment ([`Beam`]).

use super::clear;
use super::hook::{Prey, meets};
use crate::movement::collision::CollisionWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwingSpec {
    pub tell_s: f32,
    pub pass_s: f32,
    pub passes: u8,
    pub angle_deg: f32,
    pub clear_m: f32,
    pub radius_m: f32,
    pub shadow_lead_s: f32,
    pub damage: f32,
    pub knock_mps: f32,
    pub lift_mps: f32,
    pub aim_m: f32,
    pub reach_m: f32,
    pub every_s: f32,
    pub first_s: f32,
}

impl SwingSpec {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.tell_s < 0.8 || self.pass_s <= 0.2 || self.passes == 0 {
            return Err("swing: a tell of at least 0.8 s, and at least one pass".into());
        }
        if !(5.0..=80.0).contains(&self.angle_deg) || self.radius_m <= 0.0 || self.clear_m < 0.0 {
            return Err("swing: angle_deg 5 to 80, a radius, and clear of the ground".into());
        }
        if self.shadow_lead_s <= 0.0 || self.shadow_lead_s > self.tell_s {
            return Err("swing: the shadow runs ahead, by no more than the tell".into());
        }
        Ok(())
    }

    /// The whole swing, from the draw back to rest.
    pub fn total_s(&self) -> f32 {
        self.tell_s + self.pass_s * self.passes as f32
    }

    /// The wire's angle from hanging straight down (radians, + along the swing's direction) `t` seconds in.
    pub fn angle(&self, t: f32) -> f32 {
        let a = self.angle_deg.to_radians();
        if t <= self.tell_s {
            let k = (t / self.tell_s).clamp(0.0, 1.0);
            return -a * k * k * (3.0 - 2.0 * k);
        }
        let u = ((t - self.tell_s) / self.pass_s).min(self.passes as f32);
        -a * (PI * u).cos()
    }

    /// Which pass it is on at `t` (none while it is drawn back, or over).
    pub fn pass(&self, t: f32) -> Option<u8> {
        (t >= self.tell_s && t < self.total_s()).then(|| ((t - self.tell_s) / self.pass_s) as u8)
    }

    /// The hook at `t`, hung from `pivot` over ground at `ground_y`, swinging along `dir` (flat, unit).
    pub fn hook_at(&self, pivot: Vec3, ground_y: f32, dir: Vec3, t: f32) -> Vec3 {
        let len = (pivot.y - ground_y - self.clear_m - self.radius_m).max(1.0);
        let a = self.angle(t);
        pivot + dir * (len * a.sin()) - Vec3::Y * (len * a.cos())
    }

    /// Where the shadow is on the ground at `t` and how dark (0..1): the hook's place `shadow_lead_s` from then.
    pub fn shadow_at(&self, pivot: Vec3, ground_y: f32, dir: Vec3, t: f32) -> (Vec3, f32) {
        let h = self.hook_at(pivot, ground_y, dir, (t + self.shadow_lead_s).min(self.total_s()));
        let fade_in = (t / 0.4).clamp(0.0, 1.0);
        let fade_out = ((self.total_s() - t) / 0.3).clamp(0.0, 1.0);
        (Vec3::new(h.x, ground_y, h.z), fade_in * fade_out)
    }
}

/// A beam a wire can hang from (its underside's ends, Bevy frame), and which it is: the crane and the beam's place in
/// that crane's list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    pub crane: u8,
    pub beam: u8,
    pub a: Vec3,
    pub b: Vec3,
}

/// One swing, as the host sends it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SwingRun {
    pub crane: u8,
    pub beam: u8,
    /// Where on the beam the wire hangs (0 to 1 from its first end).
    pub along: f32,
    /// The way it swings first (radians about +Y; 0 along +X).
    pub heading: f32,
    pub ground_y: f32,
    pub start_tick: u32,
}

impl SwingRun {
    pub fn dir(&self) -> Vec3 {
        Vec3::new(self.heading.cos(), 0.0, -self.heading.sin())
    }

    /// Where its wire hangs now.
    pub fn pivot(&self, beams: &[Beam]) -> Option<Vec3> {
        beams.iter().find(|b| b.crane == self.crane && b.beam == self.beam).map(|b| b.a.lerp(b.b, self.along))
    }
}

/// The swing that best sweeps through `target` (feet): over every beam within reach, hung every 2 m, along the beam and
/// across it, the one whose way is clear and passes nearest. None: no crane can reach them.
pub fn plan(s: &SwingSpec, world: &CollisionWorld, beams: &[Beam], from: Vec3, target: Vec3, tick: u32) -> Option<SwingRun> {
    let mut best: Vec<(f32, SwingRun, Vec3)> = Vec::new();
    for b in beams {
        let along = Vec3::new(b.b.x - b.a.x, 0.0, b.b.z - b.a.z);
        let len = along.length();
        if len < 1.0 || b.a.y - target.y < 4.0 {
            continue;
        }
        let dir = along / len;
        let n = (len / 2.0).ceil() as u32;
        for i in 1..n {
            let k = i as f32 / n as f32;
            let pivot = b.a.lerp(b.b, k);
            if (pivot - from).length() > s.reach_m {
                continue;
            }
            let reach = (pivot.y - target.y) * s.angle_deg.to_radians().sin();
            for d in [dir, -dir, dir.cross(Vec3::Y), -dir.cross(Vec3::Y)] {
                let rel = Vec3::new(target.x - pivot.x, 0.0, target.z - pivot.z);
                let (on, off) = (rel.dot(d), rel.cross(d).length());
                // Low enough there to touch them: within the middle of the arc.
                if off > s.aim_m || on.abs() > reach * 0.45 {
                    continue;
                }
                let heading = (-d.z).atan2(d.x);
                let run =
                    SwingRun { crane: b.crane, beam: b.beam, along: k, heading, ground_y: target.y, start_tick: tick };
                best.push((off + on.abs() * 0.1, run, pivot));
            }
        }
    }
    best.sort_by(|a, b| a.0.total_cmp(&b.0));
    best.into_iter().take(12).find(|(_, run, pivot)| way_clear(s, world, *pivot, run)).map(|(_, r, _)| r)
}

/// Whether one pass sweeps through nothing solid (the hook a little slimmer than it hits).
fn way_clear(s: &SwingSpec, world: &CollisionWorld, pivot: Vec3, run: &SwingRun) -> bool {
    const STEPS: u32 = 14;
    let at = |i: u32| {
        s.hook_at(pivot, run.ground_y, run.dir(), s.tell_s + s.pass_s * i as f32 / STEPS as f32)
    };
    (0..STEPS).all(|i| clear(world, at(i), at(i + 1), s.radius_m * 0.7))
}

/// Everyone the hook touches between `t0` and `t1`, with the way it was going.
pub fn hits(s: &SwingSpec, pivot: Vec3, run: &SwingRun, t0: f32, t1: f32, prey: &[Prey]) -> Vec<(u64, Vec3)> {
    if s.pass(t1).is_none() {
        return Vec::new();
    }
    let a = s.hook_at(pivot, run.ground_y, run.dir(), t0.max(s.tell_s));
    let b = s.hook_at(pivot, run.ground_y, run.dir(), t1);
    let v = b - a;
    let (len, dir) = (v.length(), v.normalize_or(run.dir()));
    prey.iter()
        .filter(|p| meets(a, dir, len, s.radius_m, p).is_some())
        .map(|p| (p.id, Vec3::new(dir.x, 0.0, dir.z).normalize_or(run.dir())))
        .collect()
}
