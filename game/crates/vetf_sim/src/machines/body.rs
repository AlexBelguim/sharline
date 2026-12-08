//! A machine's body and parts (ENEMIES B1): per-part HP and plating, weak points, what breaks, and the hit boxes, rigid
//! to the body and a function of its replicated pose only, so the host and every client agree on them (AI_TECH 5,
//! hitboxes). The host keeps a short pose history per machine to check shot claims as it does for players.

use super::{KindSpec, PartEffect, local, local_half};
use crate::data::{AmmoSpec, WeaponSpec};
use crate::hitbox::{Rewind, ZoneBox};
use crate::zone::Zone;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Where a machine is, as its boxes need it: its feet (the ground under its middle), its heading (radians about +Y,
/// 0 facing -Z like a player's yaw), and how far into a crouch it is (0..1, a lunge's wind-up lowers its body).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct MachinePose {
    pub pos: Vec3,
    pub yaw: f32,
    pub crouch: f32,
}

impl MachinePose {
    pub fn new(pos: Vec3, yaw: f32) -> Self {
        Self { pos, yaw, crouch: 0.0 }
    }

    pub fn rot(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    /// A point of the machine's frame in the world.
    pub fn at(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot() * p
    }

    /// Its forward direction (horizontal).
    pub fn forward(&self) -> Vec3 {
        self.rot() * Vec3::NEG_Z
    }
}

/// One hit box: the part it belongs to (`None`: the body) and its box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartBox {
    pub part: Option<usize>,
    pub zone: Zone,
    pub b: ZoneBox,
}

/// Every box of a machine of `spec` at `pose`, without the parts in `broken` (they came off). The body and what sits
/// on it drop with the crouch; the legs stay where they are.
pub fn boxes(spec: &KindSpec, pose: &MachinePose, broken: u16) -> Vec<PartBox> {
    let drop = Vec3::Y * pose.crouch.clamp(0.0, 1.0) * spec.anim.crouch_m;
    let make = |at: (f32, f32, f32), half: (f32, f32, f32), zone: Zone, low: bool| ZoneBox {
        zone,
        center: pose.at(local(at) - if low { Vec3::ZERO } else { drop }),
        half: local_half(half),
        yaw: pose.yaw,
        guard: false,
    };
    let mut out =
        vec![PartBox { part: None, zone: Zone::Torso, b: make(spec.body.at, spec.body.half, Zone::Torso, false) }];
    for (i, p) in spec.parts.iter().enumerate() {
        if broken & (1 << i) != 0 {
            continue;
        }
        let low = matches!(p.effect, PartEffect::Leg | PartEffect::Flip);
        out.push(PartBox { part: Some(i), zone: p.zone, b: make(p.at, p.half, p.zone, low) });
    }
    out
}

/// The first box a ray from `origin` along `dir` (unit) meets within `max`: the part, its zone and how far.
pub fn raycast(
    spec: &KindSpec,
    pose: &MachinePose,
    broken: u16,
    origin: Vec3,
    dir: Vec3,
    max: f32,
) -> Option<(Option<usize>, Zone, f32)> {
    boxes(spec, pose, broken)
        .into_iter()
        .filter_map(|b| b.b.ray(origin, dir).filter(|t| *t <= max).map(|t| (b.part, b.zone, t)))
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// Which box a point the host accepted on `zone` lies in (several parts share a zone: four legs): the one with that
/// zone that holds it (inflated by `inflate`), the nearest to its centre in its own proportions.
pub fn part_at(
    spec: &KindSpec,
    pose: &MachinePose,
    broken: u16,
    zone: Zone,
    point: Vec3,
    inflate: f32,
) -> Option<Option<usize>> {
    boxes(spec, pose, broken)
        .into_iter()
        .filter(|b| b.zone == zone && b.b.contains(point, inflate))
        .map(|b| {
            let l = Quat::from_rotation_y(-b.b.yaw) * (point - b.b.center);
            let n = l / (b.b.half + Vec3::splat(inflate)).max(Vec3::splat(1e-3));
            (b.part, n.length())
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

// ---------------------------------------------------------------------------------------------- damage

/// HP left on the body and on each part (the host's; never on the wire: players read a machine from its broken parts
/// and its behaviour, AI_TECH 6).
#[derive(Debug, Clone, PartialEq)]
pub struct Hp {
    pub body: f32,
    pub parts: Vec<f32>,
}

impl Hp {
    pub fn full(spec: &KindSpec) -> Self {
        Self { body: spec.body.hp, parts: spec.parts.iter().map(|p| p.hp).collect() }
    }
}

/// What one hit did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PartHit {
    /// Damage dealt where it landed (after plating and the weak point's multiplier).
    pub dealt: f32,
    /// What reached the body.
    pub to_body: f32,
    /// The part it broke.
    pub broke: Option<usize>,
    pub destroyed: bool,
    /// A SKITTER's legs were hit: it flips.
    pub flipped: bool,
}

/// A hit of `raw` damage on `part` (`None`: the body), its plating scaled by `pen` (a round's multiplier against a
/// plating tier: [`AmmoSpec::pen_for_tier`]). A part's damage takes its `mult` and passes `core_share` of it to the
/// body; a part at 0 breaks (its bit in `broken`). A flip part (a SKITTER's legs) never breaks: the whole hit reaches
/// the shell and it flips. The body at 0 destroys the machine.
pub fn hit(
    spec: &KindSpec,
    core_share: f32,
    hp: &mut Hp,
    broken: &mut u16,
    part: Option<usize>,
    raw: f32,
    pen: impl Fn(u8) -> f32,
) -> PartHit {
    let mut out = PartHit::default();
    if hp.body <= 0.0 || raw <= 0.0 {
        return out;
    }
    match part.and_then(|i| spec.parts.get(i).map(|p| (i, p))) {
        None => {
            let d = raw * pen(spec.body.plating);
            hp.body -= d;
            out.dealt = d;
            out.to_body = d;
        }
        Some((i, p)) => {
            let d = raw * p.mult * pen(p.plating);
            out.dealt = d;
            if p.effect == PartEffect::Flip {
                hp.body -= d;
                out.to_body = d;
            } else {
                let already = *broken & (1 << i) != 0;
                if !already {
                    hp.parts[i] -= d;
                    if hp.parts[i] <= 0.0 {
                        hp.parts[i] = 0.0;
                        *broken |= 1 << i;
                        out.broke = Some(i);
                    }
                }
                let to_body = d * core_share;
                hp.body -= to_body;
                out.to_body = to_body;
            }
        }
    }
    out.destroyed = hp.body <= 0.0;
    if out.destroyed {
        hp.body = 0.0;
    }
    out.flipped = !out.destroyed && part.and_then(|i| spec.parts.get(i)).is_some_and(|p| p.effect == PartEffect::Flip);
    out
}

/// A blast of `damage` at `at` reaching `radius`: the body takes it falling off with distance (plating does not stop
/// a blast), and the nearest unbroken part within a metre of the blast takes it too (frags break weak points).
#[allow(clippy::too_many_arguments)]
pub fn blast(
    spec: &KindSpec,
    core_share: f32,
    hp: &mut Hp,
    broken: &mut u16,
    pose: &MachinePose,
    at: Vec3,
    radius: f32,
    damage: f32,
) -> PartHit {
    let centre = pose.at(local(spec.body.at));
    let d = centre.distance(at);
    if d >= radius || radius <= 0.0 {
        return PartHit::default();
    }
    let amount = damage * (1.0 - d / radius);
    let near = boxes(spec, pose, *broken)
        .into_iter()
        .filter(|b| b.part.is_some() && b.b.center.distance(at) < 1.0 + b.b.half.max_element())
        .min_by(|a, b| a.b.center.distance(at).total_cmp(&b.b.center.distance(at)))
        .and_then(|b| b.part);
    let mut out = match near {
        Some(p) => hit(spec, core_share, hp, broken, Some(p), amount, |_| 1.0),
        None => PartHit::default(),
    };
    if !out.destroyed {
        let body = hit(spec, core_share, hp, broken, None, amount, |_| 1.0);
        out.dealt += body.dealt;
        out.to_body += body.to_body;
        out.destroyed = body.destroyed;
        out.flipped = false;
    }
    out
}

/// A bullet's damage at `range_m` before plating: the gun's falloff (stretched by the round's range), the round's
/// damage multiplier and what walls on the way left of it. No zone multiplier: a machine's parts have their own.
pub fn bullet_raw(weapon: &WeaponSpec, ammo: &AmmoSpec, range_m: f32, wall_mult: f32) -> f32 {
    crate::combat::falloff(weapon, range_m / ammo.range_mult.max(1e-3)) * ammo.damage_mult * wall_mult
}

/// How many legs are broken.
pub fn legs_broken(spec: &KindSpec, broken: u16) -> u32 {
    spec.parts.iter().enumerate().filter(|(i, p)| p.effect == PartEffect::Leg && broken & (1 << i) != 0).count() as u32
}

/// Whether the part with `effect` is broken (false when the kind has none).
pub fn is_broken(spec: &KindSpec, broken: u16, effect: PartEffect) -> bool {
    spec.parts.iter().enumerate().any(|(i, p)| p.effect == effect && broken & (1 << i) != 0)
}

// ---------------------------------------------------------------------------------------------- the host's history

/// The host's recent poses of one machine, per tick, to rewind for shot claims.
#[derive(Debug, Clone, Default)]
pub struct MachineHistory {
    pub entries: VecDeque<(u32, MachinePose)>,
}

impl MachineHistory {
    pub fn push(&mut self, tick: u32, pose: MachinePose, keep_ticks: u32) {
        if self.entries.back().is_some_and(|(t, _)| *t == tick) {
            self.entries.pop_back();
        }
        self.entries.push_back((tick, pose));
        while self.entries.front().is_some_and(|(t, _)| t + keep_ticks < tick) {
            self.entries.pop_front();
        }
    }

    /// The pose at a fractional tick, between the two around it (clamped to the oldest and newest).
    pub fn sample(&self, tick: f32) -> Option<MachinePose> {
        let first = self.entries.front()?;
        if tick <= first.0 as f32 {
            return Some(first.1);
        }
        for w in self.entries.iter().zip(self.entries.iter().skip(1)) {
            let ((ta, a), (tb, b)) = (*w.0, *w.1);
            if tick <= tb as f32 {
                let k = ((tick - ta as f32) / (tb - ta).max(1) as f32).clamp(0.0, 1.0);
                return Some(lerp_pose(a, b, k));
            }
        }
        self.entries.back().map(|e| e.1)
    }
}

/// Between two poses (the heading the short way round).
pub fn lerp_pose(a: MachinePose, b: MachinePose, k: f32) -> MachinePose {
    use std::f32::consts::{PI, TAU};
    let dy = (b.yaw - a.yaw + PI).rem_euclid(TAU) - PI;
    MachinePose { pos: a.pos.lerp(b.pos, k), yaw: a.yaw + dy * k, crouch: a.crouch + (b.crouch - a.crouch) * k }
}

/// A machine as a shot claim's victim: its history, its kind and its broken parts.
pub struct MachineAt<'a> {
    pub spec: &'a KindSpec,
    pub history: &'a MachineHistory,
    pub broken: u16,
}

impl Rewind for MachineAt<'_> {
    fn boxes_at(&self, _data: &crate::GameData, tick: f32) -> Option<Vec<ZoneBox>> {
        let pose = self.history.sample(tick)?;
        Some(boxes(self.spec, &pose, self.broken).into_iter().map(|b| b.b).collect())
    }

    fn speed_at(&self, tick: f32, tick_hz: u32) -> f32 {
        match (self.history.sample(tick - 1.0), self.history.sample(tick + 1.0)) {
            (Some(a), Some(b)) => a.pos.distance(b.pos) * tick_hz as f32 / 2.0,
            _ => 0.0,
        }
    }
}
