//! What a machine notices (ENEMIES B1 senses): a sight cone with a range, hearing with a per-kind multiplier, and a
//! touch radius. The world query is behind [`Senses`] so the bot upgrade's senses and memory (AI_TECH 4: the
//! perception budget, LOD tiers, the smoke check) can take its place without touching the brain.

use super::body::MachinePose;
use super::{KindSpec, MachinesFile};
use glam::Vec3;

/// The world as a machine's senses need it.
pub trait Senses {
    /// Nothing blocks sight from `eye` to `at` (walls, smoke).
    fn clear_line(&self, eye: Vec3, at: Vec3) -> bool;
}

/// A frame a machine may notice (a player), as the host has it this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub id: u64,
    pub feet: Vec3,
    /// The middle of its body (what a machine aims at).
    pub centre: Vec3,
}

/// A noise this tick: where, how far it carries (m, before the hearer's multiplier), and who made it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    pub at: Vec3,
    pub reach_m: f32,
    pub from: u64,
}

/// What one machine noticed this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Perception {
    /// The frame it sees best (its current target when it still sees it, else the nearest), and how far.
    pub seen: Option<(Frame, f32)>,
    /// The nearest noise it heard (where, who made it).
    pub heard: Option<(Vec3, u64)>,
    /// A frame close enough to feel, seen or not.
    pub touched: Option<Frame>,
}

/// The machine's eye in the world.
pub fn eye(spec: &KindSpec, pose: &MachinePose) -> Vec3 {
    pose.pos + Vec3::Y * spec.senses.eye_h
}

/// Whether `at` lies in the sight cone of a machine looking along `look` (horizontal half-angle `cone_deg / 2`).
pub fn in_cone(eye: Vec3, look: Vec3, at: Vec3, cone_deg: f32) -> bool {
    let to = Vec3::new(at.x - eye.x, 0.0, at.z - eye.z);
    let look = Vec3::new(look.x, 0.0, look.z);
    if to.length_squared() < 1e-6 || look.length_squared() < 1e-6 {
        return true;
    }
    to.normalize().dot(look.normalize()) >= (cone_deg.to_radians() * 0.5).cos()
}

/// Seconds the meter takes to fill on a frame seen at `dist`: the kind's time at 20 m, scaled with distance (a frame
/// at 5 m is noticed four times as fast), never under a fifth of it.
pub fn detect_s(spec: &KindSpec, dist: f32) -> f32 {
    spec.senses.detect_s_at_20m * (dist / 20.0).max(0.2)
}

/// What a machine at `pose` looking along `look` notices among `frames` and `noises`. A blind machine (its sensor
/// head broken) sees nothing; `prefer` is its current target, kept while it is still seen.
#[allow(clippy::too_many_arguments)]
pub fn perceive(
    file: &MachinesFile,
    spec: &KindSpec,
    pose: &MachinePose,
    look: Vec3,
    blind: bool,
    prefer: Option<u64>,
    frames: &[Frame],
    noises: &[Noise],
    world: &impl Senses,
) -> Perception {
    let e = eye(spec, pose);
    let mut out = Perception::default();
    if !blind {
        let mut best: Option<(Frame, f32, bool)> = None;
        for f in frames {
            let d = e.distance(f.centre);
            if d > spec.senses.range_m || !in_cone(e, look, f.centre, spec.senses.cone_deg) {
                continue;
            }
            if !world.clear_line(e, f.centre) {
                continue;
            }
            let pref = prefer == Some(f.id);
            let better = match best {
                None => true,
                Some((_, bd, bp)) => (pref && !bp) || (pref == bp && d < bd),
            };
            if better {
                best = Some((*f, d, pref));
            }
        }
        out.seen = best.map(|(f, d, _)| (f, d));
    }
    let mut heard: Option<(Vec3, u64, f32)> = None;
    for n in noises {
        let d = n.at.distance(pose.pos);
        if d <= n.reach_m * spec.senses.hearing && heard.is_none_or(|h| d < h.2) {
            heard = Some((n.at, n.from, d));
        }
    }
    out.heard = heard.map(|(at, from, _)| (at, from));
    out.touched = frames
        .iter()
        .filter(|f| f.feet.distance(pose.pos) <= file.noise.touch_m)
        .min_by(|a, b| a.feet.distance(pose.pos).total_cmp(&b.feet.distance(pose.pos)))
        .copied();
    out
}

/// Seeing through nothing: every line is clear (tests, and the open range).
pub struct OpenAir;

impl Senses for OpenAir {
    fn clear_line(&self, _eye: Vec3, _at: Vec3) -> bool {
        true
    }
}

/// Sight through the collision world (what stops bullets stops sight).
pub struct WorldSight<'a>(pub &'a crate::movement::collision::CollisionWorld);

impl Senses for WorldSight<'_> {
    fn clear_line(&self, eye: Vec3, at: Vec3) -> bool {
        self.0.line_of_sight(eye, at)
    }
}
