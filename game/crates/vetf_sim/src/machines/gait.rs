//! Procedural legs for clients (AI_TECH 5, "machines on clients"): a gait clock per machine with a phase per leg (a
//! HOUND trots in diagonal pairs, a SKITTER scuttles in alternating tripods), each foot planted on the ground until its
//! swing, then lifted in an arc to a target ahead of its hip by half a stride in the direction of travel, found by a
//! ray down onto the collision; two-bone IK places the knee; the body bobs and tilts from where its feet stand.
//! Cosmetic only: the host never runs it, and the hit boxes do not follow it.

use super::body::MachinePose;
use super::{AnimSpec, Knee, LegSpec, local};
use glam::Vec3;

/// One foot: where it is, and its swing (from, to) while lifted.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Foot {
    pub at: Vec3,
    pub from: Vec3,
    pub to: Vec3,
    pub swing: bool,
}

/// A machine's legs on one client.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gait {
    pub phase: f32,
    pub feet: Vec<Foot>,
}

/// A leg's hip in the world (the body raised or lowered by `lift`).
pub fn hip(pose: &MachinePose, leg: &LegSpec, lift: f32) -> Vec3 {
    pose.at(local(leg.hip) + Vec3::Y * lift)
}

/// Where a leg's foot rests on flat ground under its hip (a SKITTER's legs splay out).
pub fn rest(pose: &MachinePose, anim: &AnimSpec, leg: &LegSpec) -> Vec3 {
    let mut p = local(leg.hip);
    if leg.knee == Knee::Out {
        let out = Vec3::new(p.x, 0.0, p.z).normalize_or(Vec3::X);
        p += out * anim.thigh_m * 0.8;
    }
    p.y = 0.0;
    pose.at(p)
}

/// Fraction of `x` in 0..1.
fn frac(x: f32) -> f32 {
    x - x.floor()
}

impl Gait {
    /// Feet at rest under `pose`.
    pub fn new(pose: &MachinePose, anim: &AnimSpec, ground: &impl Fn(Vec3) -> f32) -> Self {
        let feet = anim
            .legs
            .iter()
            .map(|l| {
                let mut at = rest(pose, anim, l);
                at.y = ground(at);
                Foot { at, from: at, to: at, swing: false }
            })
            .collect();
        Self { phase: 0.0, feet }
    }

    /// Advances the legs by `dt` for a machine at `pose` moving at `vel`; `ground` gives the floor's height under a
    /// point. A machine standing still finishes the steps that leave feet far from rest, then stands.
    pub fn step(&mut self, anim: &AnimSpec, pose: &MachinePose, vel: Vec3, dt: f32, ground: &impl Fn(Vec3) -> f32) {
        if self.feet.len() != anim.legs.len() {
            *self = Self::new(pose, anim, ground);
        }
        let flat = Vec3::new(vel.x, 0.0, vel.z);
        let speed = flat.length();
        let off_rest =
            anim.legs.iter().zip(&self.feet).any(|(l, f)| {
                Vec3::new(f.at.x, 0.0, f.at.z).distance(flat_of(rest(pose, anim, l))) > anim.stride_m * 0.3
            });
        let cycles = speed * anim.steps_per_m + if off_rest || self.feet.iter().any(|f| f.swing) { 1.6 } else { 0.0 };
        self.phase = frac(self.phase + cycles * dt);
        let swing_share = 1.0 - anim.duty;
        let ahead = if speed > 0.05 { flat / speed * anim.stride_m * 0.5 } else { Vec3::ZERO };
        for (l, f) in anim.legs.iter().zip(self.feet.iter_mut()) {
            let lp = frac(self.phase + l.phase);
            let mut target = rest(pose, anim, l) + ahead;
            target.y = ground(target);
            let swinging = lp < swing_share && (speed > 0.05 || off_rest || f.swing);
            if swinging {
                if !f.swing {
                    f.from = f.at;
                    f.swing = true;
                }
                f.to = target;
                let k = (lp / swing_share).clamp(0.0, 1.0);
                let e = k * k * (3.0 - 2.0 * k);
                f.at = f.from.lerp(f.to, e) + Vec3::Y * anim.lift_m * (std::f32::consts::PI * k).sin();
            } else {
                if f.swing {
                    f.at = f.to;
                    f.swing = false;
                }
                // a foot left far behind (a teleport, a lunge) comes back
                if flat_of(f.at).distance(flat_of(target)) > anim.stride_m * 2.5 {
                    f.at = target;
                }
            }
        }
    }

    /// How much higher than its standing height the body rides (its feet's average height against the ground under
    /// it, plus a bob with the steps), and its pitch from the front feet against the hind (radians, nose up).
    pub fn body_lift(&self, anim: &AnimSpec, pose: &MachinePose, moving: bool) -> (f32, f32) {
        if self.feet.is_empty() {
            return (0.0, 0.0);
        }
        let avg = self.feet.iter().map(|f| f.at.y).sum::<f32>() / self.feet.len() as f32;
        let bob = if moving { (self.phase * std::f32::consts::TAU * 2.0).sin() * anim.bob_m } else { 0.0 };
        let (mut front, mut back, mut nf, mut nb) = (0.0, 0.0, 0, 0);
        for (l, f) in anim.legs.iter().zip(&self.feet) {
            if l.hip.2 > 0.05 {
                front += f.at.y;
                nf += 1;
            } else if l.hip.2 < -0.05 {
                back += f.at.y;
                nb += 1;
            }
        }
        let span = anim.legs.iter().map(|l| l.hip.2).fold(0.0f32, f32::max) * 2.0;
        let pitch =
            if nf > 0 && nb > 0 && span > 0.05 { ((front / nf as f32 - back / nb as f32) / span).atan() } else { 0.0 };
        ((avg - pose.pos.y).clamp(-0.3, 0.3) + bob, pitch.clamp(-0.5, 0.5))
    }
}

fn flat_of(p: Vec3) -> Vec3 {
    Vec3::new(p.x, 0.0, p.z)
}

/// Two-bone IK: the knee for a leg from `hip` to `foot` with a thigh of `l1` and a shin of `l2`, bent toward `bend`
/// (a direction). A foot out of reach is pulled in along the line; returns (knee, the foot it reaches).
pub fn two_bone(hip: Vec3, foot: Vec3, l1: f32, l2: f32, bend: Vec3) -> (Vec3, Vec3) {
    let d = foot - hip;
    let len = d.length().clamp(1e-3, (l1 + l2) * 0.999).max((l1 - l2).abs() + 1e-3);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let reached = hip + dir * len;
    let a = (l1 * l1 + len * len - l2 * l2) / (2.0 * len);
    let h = (l1 * l1 - a * a).max(0.0).sqrt();
    let side = bend - dir * bend.dot(dir);
    let side = if side.length_squared() < 1e-6 { dir.any_orthonormal_vector() } else { side.normalize() };
    (hip + dir * a + side * h, reached)
}

/// The way a leg's knee bends, in the world, for a machine at `pose`.
pub fn bend(pose: &MachinePose, leg: &LegSpec) -> Vec3 {
    match leg.knee {
        Knee::Forward => pose.forward(),
        Knee::Back => -pose.forward(),
        Knee::Out => {
            let side = pose.rot() * Vec3::new(leg.hip.0, 0.0, 0.0).normalize_or(Vec3::X);
            (side + Vec3::Y * 0.8).normalize()
        }
    }
}
