//! RIMEWELL's scripted movers (STORY_LAYOUT 6.1; DIRECTION_LOG 70): the Pier Lift and the Slump Hoist.
//!
//! Both run only on FULL station power. A lift's cycle is counted from the moment the power reaches FULL: open at
//! the end it stands at, travel, open at the other end, travel back. After a throw to OFF it finishes the leg it is
//! on and stays there; with power again it goes on from that end. So a lift's pose is a pure function of the raid's
//! tick and the breaker's log ([`set_power_log`]): the host and the clients agree without replication of the car.
//!
//! The cars are kit pieces (`lift_platform`) carrying the lift's id as their `mover`: the kit gives them no
//! collision, [`brushes_at`] does, and [`kit_pose`] tells the game where to draw them. Every number is
//! `rimewell.ron` `lifts`.

use super::data::{Breaker, Data, LiftData, LiftDoor, LiftStart, PowerData, TrainData};
use super::power::{PowerLog, Throw};
use crate::maps::Rect;
use crate::maps::registry::KitMoverPose;
use crate::movement::collision::{Brush, BrushKind, Look};
use crate::penetration::Phys;
use crate::raid_clock::RaidTime;
use glam::{Quat, Vec2, Vec3};
use std::sync::RwLock;

/// Where a gate that is open waits (far under the map), so every piece is always in the list in the same order.
const STOW: f32 = -400.0;
/// How thick a rail, a gate or a cage's mesh is (m).
const THIN: f32 = 0.1;

/// The breaker's log the lifts follow (`scripted_at` has only the tick). The raid's gate mirrors the switch log
/// into it every time it is asked ([`super::raid_plan`]); a new raid starts from the default.
static POWER: RwLock<Option<PowerLog>> = RwLock::new(None);

/// Replace the log the lifts follow.
pub fn set_power_log(log: PowerLog) {
    if let Ok(mut p) = POWER.write()
        && p.as_ref() != Some(&log)
    {
        *p = Some(log);
    }
}

/// The log the lifts follow now.
pub fn power_log() -> PowerLog {
    POWER.read().ok().and_then(|p| p.clone()).unwrap_or_default()
}

/// Which end a car is at or bound for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Bottom,
    Top,
}

impl End {
    fn other(self) -> End {
        match self {
            End::Bottom => End::Top,
            End::Top => End::Bottom,
        }
    }
}

/// A lift at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftPose {
    /// The deck's top (design z).
    pub z: f32,
    /// Standing at this end with its gate open (`None`: travelling, or standing with no power to open by).
    pub open_at: Option<End>,
    /// Standing at this end (open or not).
    pub at: Option<End>,
    /// The horn or the bell sounds and the amber beacon turns: it leaves within `horn_lead_s`.
    pub horn: bool,
    /// It has power (the call post's lamp).
    pub powered: bool,
}

/// The spans of the raid (seconds) the grid is at FULL, up to `t`: from each throw to FULL plus the spin-up (or from
/// the raid's start, if it starts on FULL) to the next throw to OFF (`None`: still on).
fn full_spans(log: &PowerLog, hz: f32, d: &PowerData, t: f32) -> Vec<(f32, Option<f32>)> {
    let mut spans: Vec<(f32, Option<f32>)> = Vec::new();
    if d.start == Breaker::Full {
        spans.push((0.0, None));
    }
    for &Throw { tick, to } in &log.throws {
        let at = tick as f32 / hz.max(1.0);
        if at > t {
            break;
        }
        match to {
            Breaker::Off => {
                if let Some(last) = spans.last_mut()
                    && last.1.is_none()
                {
                    last.1 = Some(at);
                }
            }
            Breaker::Full => {
                if spans.last().is_none_or(|s| s.1.is_some()) {
                    spans.push((at + d.spin_up_s, None));
                }
            }
        }
    }
    // a span cut off before the grid had spun up never ran
    spans.retain(|&(a, b)| b.is_none_or(|b| b > a) && a <= t);
    spans
}

/// Lift `l` at `t` seconds into the raid, the breaker's log being `log` (kept at `hz` ticks a second).
pub fn lift_at(l: &LiftData, t: f32, log: &PowerLog, hz: f32, power: &PowerData) -> LiftPose {
    let travel = ((l.top_z - l.bottom_z) / l.speed_mps.max(0.01)).max(0.01);
    let z_of = |e: End| if e == End::Bottom { l.bottom_z } else { l.top_z };
    let mut end = match l.starts {
        LiftStart::Bottom => End::Bottom,
        LiftStart::Top => End::Top,
    };
    // the moment the car last came to rest at `end` with no power (a leg finished after the power went)
    let mut rest_from = 0.0f32;
    let leg = |from: End, u: f32| z_of(from) + (z_of(from.other()) - z_of(from)) * (u / travel).clamp(0.0, 1.0);
    for (a, b) in full_spans(log, hz, power, t) {
        // the cycle's clock starts when the power is FULL and the car has come to rest
        let a = a.max(rest_from);
        if t < a {
            break;
        }
        let stop = b.unwrap_or(f32::INFINITY);
        if stop <= a {
            continue;
        }
        let period = l.open_s + travel;
        let at = t.min(stop);
        let legs = ((at - a) / period).floor();
        let u = (at - a) - legs * period;
        let from = if legs as i64 % 2 == 0 { end } else { end.other() };
        if t < stop {
            return if u < l.open_s {
                LiftPose {
                    z: z_of(from),
                    open_at: Some(from),
                    at: Some(from),
                    horn: u >= l.open_s - l.horn_lead_s,
                    powered: true,
                }
            } else {
                LiftPose { z: leg(from, u - l.open_s), open_at: None, at: None, horn: false, powered: true }
            };
        }
        // the power went at `stop`: standing, it stays; travelling, it finishes the leg
        if u < l.open_s {
            end = from;
            rest_from = stop;
        } else {
            let done = stop + (period - u);
            if t < done {
                return LiftPose {
                    z: leg(from, t - stop + u - l.open_s),
                    open_at: None,
                    at: None,
                    horn: false,
                    powered: false,
                };
            }
            end = from.other();
            rest_from = done;
        }
    }
    // no power: it stands where it stopped, its gate as it was left (open: nothing shuts it)
    LiftPose { z: z_of(end), open_at: Some(end), at: Some(end), horn: false, powered: false }
}

/// A lift's static measures in the design frame.
fn deck_rect(l: &LiftData) -> Rect {
    Rect::new(
        l.at.0 - l.size_m.0 / 2.0,
        l.at.1 - l.size_m.1 / 2.0,
        l.at.0 + l.size_m.0 / 2.0,
        l.at.1 + l.size_m.1 / 2.0,
    )
}

fn cuboid(r: Rect, z0: f32, z1: f32, kind: BrushKind, look: Look, phys: &str) -> Brush {
    let (min, max) = r.bevy_box(z0, z1);
    Brush::cuboid(min, max, kind).with_look(look).with_phys(Phys::from_id(phys).expect("a material of penetration.ron"))
}

/// One lift's pieces at `pose`, always the same number in the same order: the deck, its fixed sides (rails or a
/// cage's mesh and roof), the load, then the gates (the car's own, the top landing's, the bottom landing's; an open
/// gate is stowed under the map).
pub fn lift_brushes(l: &LiftData, pose: &LiftPose) -> Vec<Brush> {
    let r = deck_rect(l);
    let z = pose.z;
    let mut out = vec![cuboid(r, z - l.deck_m, z, BrushKind::Solid, Look::Metal, "metal_heavy")];
    let gate = |shut: bool, rect: Rect, z0: f32, h: f32| {
        let z0 = if shut { z0 } else { STOW };
        cuboid(rect, z0, z0 + h, BrushKind::PlayerClip, Look::Metal, "sheet_metal")
    };
    let at_top = pose.open_at == Some(End::Top);
    let at_bottom = pose.open_at == Some(End::Bottom);
    match l.door {
        // a freight deck in a bay along y: guards down its long sides, a gate at each end
        LiftDoor::Ends => {
            for x in [r.x0, r.x1 - THIN] {
                out.push(cuboid(
                    Rect::new(x, r.y0 + 0.3, x + THIN, r.y1 - 0.3),
                    z,
                    z + l.rail_m,
                    BrushKind::Solid,
                    Look::Metal,
                    "sheet_metal",
                ));
            }
            for &(x0, y0, x1, y1, h) in &l.load {
                out.push(cuboid(
                    Rect::new(l.at.0 + x0, l.at.1 + y0, l.at.0 + x1, l.at.1 + y1),
                    z,
                    z + h,
                    BrushKind::Solid,
                    Look::Metal,
                    "metal_heavy",
                ));
            }
            // the car's own gate at its sea end: shut unless it stands open on the ice
            out.push(gate(!at_bottom, Rect::new(r.x0, r.y1 - THIN, r.x1, r.y1), z, l.rail_m));
            // the apron's gate over the shaft: shut unless the car stands open at the top
            out.push(gate(!at_top, Rect::new(r.x0, r.y0 - THIN, r.x1, r.y0), l.top_z, l.rail_m));
            // the ice's gate under the car: shut unless the car stands at the bottom
            out.push(gate(
                pose.at != Some(End::Bottom),
                Rect::new(r.x0, r.y1, r.x1, r.y1 + THIN),
                l.bottom_z,
                l.rail_m + 1.2,
            ));
        }
        // a cage: mesh on three sides and a roof, its door on the west
        LiftDoor::West => {
            let h = l.roof_m;
            for rect in [
                Rect::new(r.x0, r.y0, r.x1, r.y0 + THIN),
                Rect::new(r.x0, r.y1 - THIN, r.x1, r.y1),
                Rect::new(r.x1 - THIN, r.y0 + THIN, r.x1, r.y1 - THIN),
            ] {
                out.push(cuboid(rect, z, z + h, BrushKind::PlayerClip, Look::Metal, "sheet_metal"));
            }
            out.push(cuboid(r, z + h, z + h + 0.08, BrushKind::Solid, Look::Metal, "sheet_metal"));
            for &(x0, y0, x1, y1, lh) in &l.load {
                out.push(cuboid(
                    Rect::new(l.at.0 + x0, l.at.1 + y0, l.at.0 + x1, l.at.1 + y1),
                    z,
                    z + lh,
                    BrushKind::Solid,
                    Look::Metal,
                    "metal_heavy",
                ));
            }
            let door = Rect::new(r.x0, r.y0 + THIN, r.x0 + THIN, r.y1 - THIN);
            // the cage's door: shut while it travels
            out.push(gate(pose.open_at.is_none(), door, z, h));
            // the landing's gate: shut unless the cage stands at the top
            let landing = Rect::new(r.x0 - THIN, r.y0, r.x0, r.y1);
            out.push(gate(pose.at != Some(End::Top), landing, l.top_z, l.rail_m.min(1.2)));
            // the gate at the foot: shut unless the cage stands at the bottom
            out.push(gate(pose.at != Some(End::Bottom), landing, l.bottom_z, h));
        }
    }
    out
}

fn secs(raid: &RaidTime) -> f32 {
    raid.tick as f32 / raid.hz.max(1.0)
}

// ---------------------------------------------------------------------------------------------- the train

/// The snowcat train (STORY_LAYOUT 8.1, 11.2): a snowcat and four sledges on the haul loop, on the raid clock alone
/// (the Caretakers run it whatever the breakers say). It waits at each stop, then drives on at its one speed.
///
/// Its collision is a row of small upright boxes under each car, each on the loop where that part of the car is, so
/// a car bends round a corner with the road and no box ever has to turn. A box that runs into a player pushes them
/// out of its way (the engine's rule for every scripted mover); a player on a sledge's load rides it.
pub mod train {
    use super::*;

    /// The loop's corners and the length of the loop up to each (the last entry: the whole loop).
    fn lengths(t: &TrainData) -> Vec<f32> {
        let n = t.haul_loop.len();
        let mut out = vec![0.0];
        for i in 0..n {
            let (a, b) = (Vec2::from(t.haul_loop[i]), Vec2::from(t.haul_loop[(i + 1) % n]));
            out.push(out[i] + a.distance(b));
        }
        out
    }

    pub fn loop_m(t: &TrainData) -> f32 {
        *lengths(t).last().unwrap_or(&0.0)
    }

    /// The point of the loop `s` metres round it (any `s`: it wraps), and the way the loop runs there.
    pub fn on_loop(t: &TrainData, s: f32) -> (Vec2, Vec2) {
        let len = lengths(t);
        let n = t.haul_loop.len();
        let s = s.rem_euclid(len[n].max(1e-3));
        let i = (0..n).rfind(|i| len[*i] <= s).unwrap_or(0);
        let (a, b) = (Vec2::from(t.haul_loop[i]), Vec2::from(t.haul_loop[(i + 1) % n]));
        let dir = (b - a).normalize_or_zero();
        (a + dir * (s - len[i]), dir)
    }

    /// Each stop as (metres round the loop, seconds waited), in the loop's order.
    fn stops(t: &TrainData) -> Vec<(f32, f32)> {
        let len = lengths(t);
        let mut out: Vec<(f32, f32)> = t
            .stops
            .iter()
            .filter_map(|(at, wait)| {
                let i = t.haul_loop.iter().position(|p| Vec2::from(*p).distance(Vec2::from(*at)) < 0.5)?;
                Some((len[i], *wait))
            })
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// One round: the driving and the waiting (s).
    pub fn round_s(t: &TrainData) -> f32 {
        loop_m(t) / t.speed_mps.max(0.1) + stops(t).iter().map(|s| s.1).sum::<f32>()
    }

    /// How far round the loop the train's nose is `secs` into the raid, and whether it is waiting at a stop. It
    /// starts the raid at the loop's first point.
    pub fn nose_at(t: &TrainData, secs: f32) -> (f32, bool) {
        let mut left = secs.max(0.0).rem_euclid(round_s(t).max(1e-3));
        let mut s = 0.0;
        for (at, wait) in stops(t) {
            let drive = (at - s) / t.speed_mps.max(0.1);
            if left < drive {
                return (s + left * t.speed_mps, false);
            }
            left -= drive;
            s = at;
            if left < wait {
                return (s, true);
            }
            left -= wait;
        }
        (s + left * t.speed_mps, false)
    }

    /// How far behind the nose each car's front is.
    fn fronts(t: &TrainData) -> Vec<f32> {
        let mut at = 0.0;
        t.cars
            .iter()
            .map(|c| {
                let f = at;
                at += c.0 + t.gap_m;
                f
            })
            .collect()
    }

    /// Car `k`'s middle on the ground (design x, y, z) and its heading (design radians), the nose `nose` m round.
    pub fn car_pose(t: &TrainData, k: usize, nose: f32) -> (Vec3, f32) {
        let (front, len) = (fronts(t)[k], t.cars[k].0);
        let (a, _) = on_loop(t, nose - front);
        let (b, _) = on_loop(t, nose - front - len);
        let mid = (a + b) * 0.5;
        let h = (a - b).to_angle();
        (mid.extend(super::super::ground::height(mid.x, mid.y)), h)
    }

    /// Where car `k`'s kit piece is placed in the dressing (the siding): the same, in a straight row.
    pub fn placed(t: &TrainData, k: usize) -> (Vec3, f32) {
        let yaw = t.siding_yaw_deg.to_radians();
        let mid = Vec2::from(t.siding) - Vec2::from_angle(yaw) * (fronts(t)[k] + t.cars[k].0 * 0.5);
        (mid.extend(super::super::ground::height(mid.x, mid.y)), yaw)
    }

    /// The train's boxes, the nose `nose` m round the loop: always the same number in the same order.
    pub fn brushes(t: &TrainData, nose: f32) -> Vec<Brush> {
        let mut out = Vec::new();
        for (k, &(len, wide, high)) in t.cars.iter().enumerate() {
            let n = (len / t.box_m.max(0.5)).ceil().max(1.0) as usize;
            let step = len / n as f32;
            let half = wide * 0.5;
            for i in 0..n {
                let (c, _) = on_loop(t, nose - fronts(t)[k] - step * (i as f32 + 0.5));
                let z = super::super::ground::height(c.x, c.y);
                let r = Rect::new(c.x - half, c.y - half, c.x + half, c.y + half);
                out.push(cuboid(r, z + 0.05, z + high, BrushKind::Solid, Look::Metal, "metal_heavy"));
            }
        }
        out
    }

    /// The kit piece of car `k` (`mover: "rw_train_<k>"`): from where it was placed to where the car is.
    pub fn kit_pose(t: &TrainData, k: usize, nose: f32) -> KitMoverPose {
        let ((p0, h0), (p1, h1)) = (placed(t, k), car_pose(t, k, nose));
        let d = p1 - p0;
        KitMoverPose { offset: Vec3::new(d.x, d.z, -d.y), turn: Quat::from_rotation_y(h1 - h0) }
    }
}

/// Every mover's brushes at `tick` (Bevy frame): the lifts' pieces, then the train's.
pub fn brushes_at(raid: &RaidTime) -> Vec<Brush> {
    let d = Data::shared();
    let log = power_log();
    let t = secs(raid);
    let mut out: Vec<Brush> = d
        .lifts
        .iter()
        .flat_map(|l| lift_brushes(l, &lift_at(l, t, &log, super::raid_plan::POWER_HZ, &d.power)))
        .collect();
    out.extend(train::brushes(&d.train, train::nose_at(&d.train, t).0));
    out
}

/// The movers at `raid` and how far each piece moved since the tick before (`maps::scripted_at`).
pub fn scripted_at(raid: &RaidTime) -> Option<(Vec<Brush>, Vec<Vec3>)> {
    let now = brushes_at(raid);
    let before = brushes_at(&RaidTime { tick: raid.tick.saturating_sub(1), ..*raid });
    let moved = now
        .iter()
        .zip(&before)
        .map(|(a, b)| {
            let d = a.min - b.min;
            // a gate going to or from its stow did not carry anyone
            if d.y.abs() > 50.0 { Vec3::ZERO } else { d }
        })
        .collect();
    Some((now, moved))
}

/// Where the kit car with `mover` id is drawn at `raid`, from where it was placed (at its lift's bottom).
pub fn kit_pose(mover: &str, raid: &RaidTime) -> Option<KitMoverPose> {
    let d = Data::shared();
    if let Some(k) = mover.strip_prefix("rw_train_").and_then(|k| k.parse::<usize>().ok()) {
        let t = &d.train;
        return (k < t.cars.len()).then(|| train::kit_pose(t, k, train::nose_at(t, secs(raid)).0));
    }
    let l = d.lifts.iter().find(|l| l.id == mover)?;
    let pose = lift_at(l, secs(raid), &power_log(), super::raid_plan::POWER_HZ, &d.power);
    Some(KitMoverPose::moved(Vec3::Y * (pose.z - l.bottom_z)))
}
