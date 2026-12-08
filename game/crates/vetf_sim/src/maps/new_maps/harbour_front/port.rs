//! HARBOUR FRONT's working port (LAYOUT.md "The working harbour", DIRECTION_LOG 49, 54): trucks drive fixed routes
//! through the play space, stop at the port gate, under a yard gantry in the block and under both quay cranes, and the
//! cranes lift boxes on and off them. Everything is a pure function of the match's tick ([`brushes_at`]): the host
//! and every client pose the same collision without sending anything, and rollback re-poses it at every replayed tick.
//! Trucks, boxes, spreaders and the gantries are solid: players stand on them and take cover behind them. A mover
//! that runs into a player pushes them (`movement`'s mover push) and never hurts them.
//!
//! The loop is worked out once ([`port`]):
//! 1. Each trip's drive along its legs (speeds, easing, slowing for corners, stops, reversing) is stepped once at a
//!    fixed rate, giving where its lead axle is at every moment since it set off ([`Trip`]).
//! 2. The master loop: port-run trips set off every `spacing_s`, the depot run's trips at their offsets. Each trip
//!    drives in a truck slot (a fixed set of brushes); a slot with no truck on the map is parked out of the world.
//! 3. A crane's visits are the times a truck stands under it. At each visit the crane either loads its own box onto
//!    the empty truck or takes the loaded truck's box: its box and the trucks' boxes alternate, and the starting states
//!    are picked so the whole loop comes round exactly ([`Plan`]). Each crane's motions are then scheduled round its
//!    visits ([`CraneLoop`]): it is over the truck, spreader up, when the truck stops, and up again before it leaves.

use super::data::{CranePace, LegDef, PortData, StopKind, TruckPace};
use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

/// A truck's shape. It matches the art's tractor and trailer (`val_etf` `harbour::traffic`), whose test checks the
/// meshes stay inside these boxes.
pub mod truck {
    /// The kingpin (the trailer's pivot on the fifth wheel) ahead of the trailer's middle.
    pub const KINGPIN: f32 = 5.0;
    pub const TRAILER_HALF: f32 = 6.25;
    /// The tractor's front axle ahead of the kingpin and the trailer's back axle behind it: what steers each part.
    pub const FRONT_AXLE: f32 = 5.0;
    pub const BACK_AXLE: f32 = 8.85;
    /// Front axle to back axle, along the route.
    pub const BODY: f32 = FRONT_AXLE + BACK_AXLE;
    /// The cab's collision along the tractor, from the kingpin (from the trailer's front to the bumper), and its height.
    pub const CAB: (f32, f32) = (1.25, 5.95);
    pub const CAB_H: f32 = 4.05;
    pub const HALF_W: f32 = 1.25;
    /// The trailer's deck (a box stands on its twistlocks this high).
    pub const DECK: f32 = 1.44;
}

/// A container: 40 ft long, wide and high.
pub const BOX_L: f32 = 12.19;
pub const BOX_W: f32 = 2.44;
pub const BOX_H: f32 = 2.6;
/// Where a parked (unused) brush waits: far under the map, out of every trace's way.
const PARKED_Z: f32 = -200.0;

// ---------------------------------------------------------------------------------------------- routes

/// A route for a truck's lead axle: points about every half metre, and which of them lie in a corner.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pts: Vec<Vec2>,
    cum: Vec<f32>,
    turn: Vec<bool>,
}

impl Path {
    fn of(raw: Vec<(Vec2, bool)>) -> Path {
        // resample every half metre so the speed profile has a sample that often; drop repeats
        let mut pts: Vec<Vec2> = Vec::new();
        let mut turn = Vec::new();
        for w in raw.windows(2) {
            let ((a, ta), (b, tb)) = (w[0], w[1]);
            let n = (a.distance(b) / 0.5).ceil().max(1.0) as usize;
            for k in 0..n {
                let p = a.lerp(b, k as f32 / n as f32);
                if pts.last().is_none_or(|q| q.distance(p) > 1e-4) {
                    pts.push(p);
                    turn.push(ta && tb);
                }
            }
        }
        if let Some(&(last, t)) = raw.last()
            && pts.last().is_none_or(|q| q.distance(last) > 1e-4)
        {
            pts.push(last);
            turn.push(t);
        }
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum.last().copied().unwrap_or(0.0) + w[0].distance(w[1]));
        }
        Path { pts, cum, turn }
    }

    /// Through `corners` in order, each inner corner rounded (a quadratic curve from `r` before it to `r` after it).
    pub fn rounded(corners: &[Vec2], r: f32) -> Path {
        let n = corners.len();
        let mut raw = vec![(corners[0], false)];
        for i in 1..n.saturating_sub(1) {
            let (prev, c, next) = (corners[i - 1], corners[i], corners[i + 1]);
            let (a, b) = ((c - prev).normalize_or_zero(), (next - c).normalize_or_zero());
            if a.perp_dot(b).abs() < 1e-3 && a.dot(b) > 0.0 {
                raw.push((c, false));
                continue;
            }
            let rr = r.min(c.distance(prev) / 2.0).min(c.distance(next) / 2.0);
            let (p0, p1) = (c - a * rr, c + b * rr);
            for k in 0..=12 {
                let t = k as f32 / 12.0;
                raw.push((p0 * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + p1 * t * t, true));
            }
        }
        if n > 1 {
            raw.push((corners[n - 1], false));
        }
        Path::of(raw)
    }

    /// `prefix` (already a route of points), then on through `corners` (rounded).
    fn joined(prefix: Vec<Vec2>, corners: &[Vec2], r: f32) -> Path {
        let mut all: Vec<Vec2> = vec![*prefix.last().expect("a body")];
        all.extend_from_slice(corners);
        let tail = Path::rounded(&all, r);
        let mut raw: Vec<(Vec2, bool)> = prefix.iter().map(|p| (*p, false)).collect();
        raw.extend(tail.pts.iter().zip(&tail.turn).skip(1).map(|(p, t)| (*p, *t)));
        Path::of(raw)
    }

    pub fn len(&self) -> f32 {
        self.cum.last().copied().unwrap_or(0.0)
    }

    /// The point `u` metres along; before the start and past the end it runs on straight.
    pub fn point(&self, u: f32) -> Vec2 {
        let n = self.pts.len();
        if n < 2 {
            return self.pts.first().copied().unwrap_or(Vec2::ZERO);
        }
        if u <= 0.0 {
            let d = (self.pts[1] - self.pts[0]).normalize_or_zero();
            return self.pts[0] + d * u;
        }
        let len = self.len();
        if u >= len {
            let d = (self.pts[n - 1] - self.pts[n - 2]).normalize_or_zero();
            return self.pts[n - 1] + d * (u - len);
        }
        let i = self.cum.partition_point(|c| *c <= u).clamp(1, n - 1);
        let seg = (self.cum[i] - self.cum[i - 1]).max(1e-6);
        self.pts[i - 1].lerp(self.pts[i], (u - self.cum[i - 1]) / seg)
    }

    /// The points from `u1` back to `u0`, about every half metre.
    fn back(&self, u0: f32, u1: f32) -> Vec<Vec2> {
        let n = ((u1 - u0) / 0.5).ceil().max(1.0) as usize;
        (0..=n).map(|k| self.point(u1 - (u1 - u0) * k as f32 / n as f32)).collect()
    }

    /// The points, for drawing the route.
    pub fn points(&self) -> &[Vec2] {
        &self.pts
    }
}

/// Where a truck is: its trailer's middle and heading, its tractor's kingpin and heading (radians from +x toward +y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TruckPose {
    pub trailer: (Vec2, f32),
    pub tractor: (Vec2, f32),
}

impl TruckPose {
    /// Its parts' boxes (design frame): the trailer (ground to deck) and the cab, each a middle, a heading, half its
    /// length and half its width.
    pub fn parts(&self) -> [(Vec2, f32, f32, f32); 2] {
        use truck::*;
        let (pin, yaw) = self.tractor;
        let d = Vec2::new(yaw.cos(), yaw.sin());
        let cab_mid = pin + d * (CAB.0 + CAB.1) / 2.0;
        [(self.trailer.0, self.trailer.1, TRAILER_HALF, HALF_W), (cab_mid, yaw, (CAB.1 - CAB.0) / 2.0, HALF_W)]
    }
}

/// The truck whose lead axle is `u` along `path`: its front axle on a forward leg, its trailer's back axle when it
/// reverses. The other axles trail behind it on the route, so the trailer cuts the corners inside the tractor.
fn chain(path: &Path, reverse: bool, u: f32) -> TruckPose {
    use truck::*;
    let (front, pin, back) = if reverse {
        (path.point(u - BODY), path.point(u - BACK_AXLE), path.point(u))
    } else {
        (path.point(u), path.point(u - FRONT_AXLE), path.point(u - BODY))
    };
    let tr = (pin - back).normalize_or(Vec2::X);
    let tc = (front - pin).normalize_or(tr);
    TruckPose { trailer: (pin - tr * KINGPIN, tr.y.atan2(tr.x)), tractor: (pin, tc.y.atan2(tc.x)) }
}

// ---------------------------------------------------------------------------------------------- trips

/// One leg of a trip: a route driven forward or in reverse, its stops (lead axle's place, seconds, what), and how long
/// the truck stands at the leg's end.
#[derive(Debug, Clone, PartialEq)]
pub struct Leg {
    pub path: Path,
    pub reverse: bool,
    pub stops: Vec<(f32, f32, StopKind)>,
    pub end_s: f32,
}

/// One stop of a trip: seconds since the trip set off (from, to), what for, where the trailer's middle stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub from: f32,
    pub to: f32,
    pub what: StopKind,
    pub at: Vec2,
}

/// One trip, driven: its legs and where its lead axle is at every step.
#[derive(Debug, Clone, PartialEq)]
pub struct Trip {
    pub legs: Vec<Leg>,
    samples: Vec<(u8, f32)>,
    hz: f32,
    pub stops: Vec<Stop>,
    /// The times it starts to move off after standing (for the horn and beacon), and the spans it reverses.
    pub move_offs: Vec<f32>,
    pub reversing: Vec<(f32, f32)>,
}

impl Trip {
    pub fn duration(&self) -> f32 {
        (self.samples.len().max(1) - 1) as f32 / self.hz
    }

    /// Where it is `t` seconds after it set off (held at its ends).
    pub fn pose(&self, t: f32) -> TruckPose {
        let f = (t * self.hz).clamp(0.0, (self.samples.len() - 1) as f32);
        let i = f.floor() as usize;
        let (leg, u0) = self.samples[i];
        let u = match self.samples.get(i + 1) {
            Some(&(l1, u1)) if l1 == leg => u0 + (u1 - u0) * (f - i as f32),
            _ => u0,
        };
        let l = &self.legs[leg as usize];
        chain(&l.path, l.reverse, u)
    }

    /// The leg it is on and its lead axle's place there, `t` seconds after it set off.
    pub fn lead(&self, t: f32) -> (usize, f32) {
        let i = ((t * self.hz).round() as usize).min(self.samples.len() - 1);
        (self.samples[i].0 as usize, self.samples[i].1)
    }
}

/// The lead axle's place on `leg` where the trailer's middle stands at `at` (the first time, from `from` on).
fn find_stop(path: &Path, reverse: bool, from: f32, at: Vec2) -> f32 {
    let dist = |u: f32| chain(path, reverse, u).trailer.0.distance(at);
    let len = path.len();
    let mut best = (f32::MAX, from);
    let mut u = from;
    while u <= len {
        let d = dist(u);
        if d < best.0 {
            best = (d, u);
        } else if best.0 < 1.0 && d > best.0 + 0.5 {
            break;
        }
        u += 0.1;
    }
    let (mut lo, mut hi) = (best.1 - 0.1, best.1 + 0.1);
    for _ in 0..40 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if dist(a) < dist(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    (lo + hi) / 2.0
}

/// A truck driven forward along `route` (its lead axle's corners, rounded to `pace.corner_m`), standing at each stop
/// (where the trailer's middle stands, for how long, what for) in order: for other maps' trucks (Harbour Yard's lane).
pub fn drive_route(route: &[Vec2], stops: &[(Vec2, f32, StopKind)], pace: &TruckPace) -> Trip {
    let path = Path::rounded(route, pace.corner_m);
    let mut at_stops = Vec::new();
    let mut from = truck::BODY;
    for &(at, secs, what) in stops {
        let u = find_stop(&path, false, from, at);
        at_stops.push((u, secs, what));
        from = u + 1.0;
    }
    drive(vec![Leg { path, reverse: false, stops: at_stops, end_s: 0.0 }], pace)
}

/// Steps a trip's drive once: up to speed over `ease_s`, slower through corners and in reverse, braking to stand at
/// each stop and at each leg's end, standing there, and on.
fn drive(legs: Vec<Leg>, pace: &TruckPace) -> Trip {
    let hz = pace.sim_hz.max(10.0);
    let dt = 1.0 / hz;
    let accel = pace.cruise_mps / pace.ease_s.max(0.1);
    const CREEP: f32 = 0.25;
    let mut samples: Vec<(u8, f32)> = Vec::new();
    let mut stops = Vec::new();
    let mut move_offs = Vec::new();
    let mut reversing = Vec::new();
    let n_legs = legs.len();
    for (li, leg) in legs.iter().enumerate() {
        let path = &leg.path;
        let len = path.len();
        let last = li + 1 == n_legs;
        let vmax = if leg.reverse { pace.reverse_mps } else { pace.cruise_mps };
        let mut cap: Vec<f32> = path.turn.iter().map(|&t| if t { pace.turn_mps.min(vmax) } else { vmax }).collect();
        // where it stands: its stops, then the leg's end (a trip's last leg drives on off the map)
        let mut targets: Vec<(f32, f32, Option<StopKind>)> =
            leg.stops.iter().map(|&(u, s, k)| (u, s, Some(k))).collect();
        if !last || leg.end_s > 0.0 {
            targets.push((len, leg.end_s, None));
        }
        targets.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(u, _, _) in &targets {
            let i = path.cum.partition_point(|c| *c < u).min(cap.len() - 1);
            cap[i] = 0.0;
        }
        // braking: no sample allows more than stopping in time for what comes after it
        for i in (0..cap.len().saturating_sub(1)).rev() {
            let ds = path.cum[i + 1] - path.cum[i];
            cap[i] = cap[i].min((cap[i + 1] * cap[i + 1] + 2.0 * accel * ds).sqrt());
        }
        let cap_at = |u: f32| {
            let i = path.cum.partition_point(|c| *c <= u).clamp(1, cap.len().max(2) - 1);
            let seg = (path.cum[i] - path.cum[i - 1]).max(1e-6);
            let k = ((u - path.cum[i - 1]) / seg).clamp(0.0, 1.0);
            cap[i - 1] + (cap[i] - cap[i - 1]) * k
        };
        let mut u = truck::BODY;
        let mut v = 0.0f32;
        let mut next = 0;
        if leg.reverse {
            reversing.push((samples.len() as f32 * dt, 0.0));
        }
        loop {
            samples.push((li as u8, u));
            if let Some(&(tu, secs, kind)) = targets.get(next)
                && u >= tu - 1e-3
            {
                u = tu;
                v = 0.0;
                if let Some(last) = samples.last_mut() {
                    last.1 = u;
                }
                let t0 = (samples.len() - 1) as f32 * dt;
                let steps = (secs * hz).round() as usize;
                for _ in 0..steps {
                    samples.push((li as u8, u));
                }
                if let Some(what) = kind {
                    stops.push(Stop {
                        from: t0,
                        to: t0 + steps as f32 * dt,
                        what,
                        at: chain(path, leg.reverse, u).trailer.0,
                    });
                }
                next += 1;
                if tu >= len - 1e-3 {
                    break;
                }
                move_offs.push((samples.len() - 1) as f32 * dt);
                continue;
            }
            if u >= len + truck::BODY && last {
                break;
            }
            let target = targets.get(next).map(|t| t.0);
            let mut want = cap_at(u);
            if let Some(tu) = target {
                want = want.min((2.0 * accel * (tu - u).max(0.0)).sqrt());
            }
            v = if want > v { (v + accel * dt).min(want) } else { (v - accel * 1.5 * dt).max(want) };
            let mut step = v.max(CREEP) * dt;
            if let Some(tu) = target {
                step = step.min(tu - u);
            }
            u += step;
        }
        if leg.reverse
            && let Some(r) = reversing.last_mut()
        {
            r.1 = (samples.len() - 1) as f32 * dt;
        }
        if li + 1 < n_legs {
            move_offs.push((samples.len() - 1) as f32 * dt);
        }
    }
    Trip { legs, samples, hz, stops, move_offs, reversing }
}

/// The legs after the first start where the truck stands: the route runs back along its body from the old lead axle
/// to the new one, then on through the leg's corners.
fn legs_from(
    defs: &[LegDef],
    pace: &TruckPace,
    stops_of: impl Fn(usize, &Path, bool) -> Vec<(f32, f32, StopKind)>,
) -> Vec<Leg> {
    let mut legs: Vec<Leg> = Vec::new();
    for (i, d) in defs.iter().enumerate() {
        let corners: Vec<Vec2> = d.route.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
        let path = match legs.last() {
            None => Path::rounded(&corners, pace.corner_m),
            Some(prev) => {
                let end = prev.path.len();
                Path::joined(prev.path.back(end - truck::BODY, end), &corners, pace.corner_m)
            }
        };
        let stops = stops_of(i, &path, d.reverse);
        legs.push(Leg { path, reverse: d.reverse, stops, end_s: d.end_s });
    }
    legs
}

// ---------------------------------------------------------------------------------------------- the cranes

/// Which crane: a yard gantry in the block, or a quay crane's spreader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Crane {
    Gantry(usize),
    Sts(usize),
}

impl Crane {
    pub const ALL: [Crane; 4] = [Crane::Gantry(0), Crane::Gantry(1), Crane::Sts(0), Crane::Sts(1)];

    fn index(self) -> usize {
        match self {
            Crane::Gantry(i) => i,
            Crane::Sts(i) => 2 + i,
        }
    }

    fn of_stop(what: StopKind, gantry: usize) -> Option<Crane> {
        match what {
            StopKind::Gantry => Some(Crane::Gantry(gantry)),
            StopKind::StsWest => Some(Crane::Sts(0)),
            StopKind::StsEast => Some(Crane::Sts(1)),
            _ => None,
        }
    }
}

/// Where a crane works, on its three axes: the whole crane along its rails (`drive`: a gantry's y; a quay crane has
/// none), the trolley across (a gantry's x, a quay crane's y) and the spreader's underside (`hoist`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    pub rest_drive: f32,
    pub job_drive: f32,
    /// The trolley over the truck's lane and over the crane's own box.
    pub lane: f32,
    pub spot: f32,
    /// The spreader's underside on a truck's box and on the crane's own box.
    pub truck_top: f32,
    pub spot_top: f32,
}

/// One step of a crane's loop: its three axes eased from the first value to the second; the box hanging on the
/// spreader (its colour) and the box standing on the crane's own spot, if any.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CraneLeg {
    pub secs: f32,
    pub drive: (f32, f32),
    pub trolley: (f32, f32),
    pub hoist: (f32, f32),
    pub carry: Option<u8>,
    pub spot: Option<u8>,
}

/// Where a crane is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CranePose {
    pub drive: f32,
    pub trolley: f32,
    pub hoist: f32,
    pub carry: Option<u8>,
    pub spot: Option<u8>,
}

/// One crane's loop: its legs from `origin` (master seconds) round the whole period.
#[derive(Debug, Clone, PartialEq)]
pub struct CraneLoop {
    pub crane: Crane,
    pub site: Site,
    pub origin: f32,
    pub legs: Vec<CraneLeg>,
    starts: Vec<f32>,
    /// When it latches onto or lets go of each truck's box (the placed trip, master seconds within the loop): the
    /// box changes hands then.
    pub latches: Vec<(usize, f32)>,
    /// Anything that did not fit (a visit it could not get ready for in time): the tests read it.
    pub problems: Vec<String>,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pace(p: (f32, f32), d: f32) -> f32 {
    if d.abs() < 1e-4 { 0.0 } else { p.0 + d.abs() / p.1.max(0.01) }
}

/// What a crane does at one visit: the truck stands under it from `from` to `to` (master seconds); it loads its box
/// onto the truck (`load`) or takes the truck's; the box is of `colour`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Visit {
    from: f32,
    to: f32,
    load: bool,
    colour: u8,
    /// The placed trip.
    trip: usize,
}

/// The crane's state while its loop is built.
#[derive(Debug, Clone, Copy)]
struct Now {
    t: f32,
    drive: f32,
    trolley: f32,
    hoist: f32,
    carry: Option<u8>,
    spot: Option<u8>,
}

struct Builder<'a> {
    pace: &'a CranePace,
    site: Site,
    legs: Vec<CraneLeg>,
    now: Now,
}

impl Builder<'_> {
    fn push(&mut self, secs: f32, drive: f32, trolley: f32, hoist: f32) {
        if secs <= 1e-5 {
            return;
        }
        let n = self.now;
        self.legs.push(CraneLeg {
            secs,
            drive: (n.drive, drive),
            trolley: (n.trolley, trolley),
            hoist: (n.hoist, hoist),
            carry: n.carry,
            spot: n.spot,
        });
        self.now = Now { t: n.t + secs, drive, trolley, hoist, ..n };
    }

    fn drive_to(&mut self, d: f32) {
        let n = self.now;
        self.push(pace(self.pace.drive, d - n.drive), d, n.trolley, n.hoist);
    }
    fn trolley_to(&mut self, x: f32) {
        let n = self.now;
        self.push(pace(self.pace.trolley, x - n.trolley), n.drive, x, n.hoist);
    }
    fn hoist_to(&mut self, z: f32) {
        let n = self.now;
        self.push(pace(self.pace.hoist, z - n.hoist), n.drive, n.trolley, z);
    }
    fn latch(&mut self) {
        let n = self.now;
        self.push(self.pace.latch_s, n.drive, n.trolley, n.hoist);
    }
    fn idle(&mut self, secs: f32) {
        let n = self.now;
        self.push(secs, n.drive, n.trolley, n.hoist);
    }

    /// How long from the current state to standing ready over the lane, high (with the box if `load`).
    fn ready_secs(&self, load: bool, from_drive: f32) -> f32 {
        let (p, s, n) = (self.pace, self.site, self.now);
        let high = p.high_m;
        let mut t = pace(p.hoist, high - n.hoist);
        let mut trolley = n.trolley;
        if load && n.carry.is_none() {
            t += pace(p.drive, s.job_drive - from_drive) + pace(p.trolley, s.spot - trolley);
            t += 2.0 * pace(p.hoist, high - s.spot_top) + p.latch_s;
            trolley = s.spot;
            t += pace(p.trolley, s.lane - trolley);
        } else {
            t += pace(p.drive, s.job_drive - from_drive).max(pace(p.trolley, s.lane - trolley));
        }
        t
    }

    fn get_ready(&mut self, load: bool) {
        let (s, high) = (self.site, self.pace.high_m);
        self.hoist_to(high);
        if load && self.now.carry.is_none() {
            self.drive_to(s.job_drive);
            self.trolley_to(s.spot);
            self.hoist_to(s.spot_top);
            self.latch();
            let n = &mut self.now;
            n.carry = n.spot.take();
            self.hoist_to(high);
            self.trolley_to(s.lane);
        } else {
            // drive and run the trolley over at once
            let n = self.now;
            let secs = pace(self.pace.drive, s.job_drive - n.drive).max(pace(self.pace.trolley, s.lane - n.trolley));
            self.push(secs, s.job_drive, s.lane, n.hoist);
        }
    }
}

impl CraneLoop {
    /// The loop of a crane at `site` working `visits` (in the loop's order, each `from` inside one loop of `period`).
    fn build(crane: Crane, cp: &CranePace, site: Site, mut visits: Vec<Visit>, period: f32) -> CraneLoop {
        visits.sort_by(|a, b| a.from.total_cmp(&b.from));
        let high = cp.high_m;
        let truck_part = 2.0 * pace(cp.hoist, high - site.truck_top) + cp.latch_s;
        // the trip between the lane and the crane's own spot and back, with a box set down or picked up there
        let to_spot = pace(cp.drive, site.job_drive - site.rest_drive)
            + pace(cp.trolley, site.spot - site.lane)
            + 2.0 * pace(cp.hoist, high - site.spot_top)
            + cp.latch_s
            + pace(cp.trolley, site.lane - site.spot);
        // the origin: in the middle of the widest gap where the crane idles over the lane with nothing hung, between
        // one visit's work (an unload ends when the box is on the spot) and the next one's (a load starts at the spot)
        let n = visits.len();
        let mut origin = 0.0;
        let mut widest = f32::MIN;
        for i in 0..n {
            let v = visits[i];
            let end = v.from + cp.margin_s + truck_part + if v.load { 0.0 } else { to_spot };
            let w = visits[(i + 1) % n];
            let next = w.from + if i + 1 == n { period } else { 0.0 } - if w.load { to_spot } else { 0.0 };
            let gap = next - end;
            if gap > widest {
                widest = gap;
                origin = end + gap / 2.0;
            }
        }
        // the visits from the origin on
        let mut order: Vec<Visit> = visits
            .iter()
            .map(|v| {
                let mut v = *v;
                while v.from < origin {
                    v.from += period;
                    v.to += period;
                }
                v
            })
            .collect();
        order.sort_by(|a, b| a.from.total_cmp(&b.from));
        // the crane's own box at the origin: whatever the first visit expects
        let first_spot = order.first().and_then(|v| v.load.then_some(v.colour));
        let mut b = Builder {
            pace: cp,
            site,
            legs: Vec::new(),
            now: Now {
                t: origin,
                drive: site.rest_drive,
                trolley: site.lane,
                hoist: high,
                carry: None,
                spot: first_spot,
            },
        };
        let mut problems = Vec::new();
        let mut latches = Vec::new();
        for v in &order {
            let ready = v.from + cp.margin_s;
            let need = b.ready_secs(v.load, b.now.drive);
            let spare = ready - need - b.now.t;
            // late by less than the margin: still down after the truck has stopped (the latch test checks it)
            if spare < -0.5 * cp.margin_s {
                problems.push(format!("{crane:?}: {:.2} s late for the truck at {:.1}", -spare, v.from));
            }
            // a long wait: back to its rest spot first
            let to_rest = pace(cp.drive, site.rest_drive - b.now.drive);
            let back = b.ready_secs(v.load, site.rest_drive);
            if spare > cp.rest_after_s
                && ready - b.now.t - to_rest - back > 1.0
                && (site.rest_drive - b.now.drive).abs() > 1e-3
            {
                b.hoist_to(high);
                b.drive_to(site.rest_drive);
            }
            let need = b.ready_secs(v.load, b.now.drive);
            b.idle(ready - need - b.now.t);
            b.get_ready(v.load);
            // over the truck: down, latch or let go, up
            b.hoist_to(site.truck_top);
            b.latch();
            latches.push((v.trip, b.now.t.rem_euclid(period)));
            if v.load {
                b.now.carry = None;
            } else {
                b.now.carry = Some(v.colour);
            }
            b.hoist_to(high);
            let up = b.now.t;
            if up > v.to - cp.margin_s + 1e-3 {
                problems.push(format!(
                    "{crane:?}: still over the truck {:.1} s after it should leave at {:.1}",
                    up - v.to,
                    v.to
                ));
            }
            if !v.load {
                // set the truck's box down on its own spot
                b.trolley_to(site.spot);
                b.hoist_to(site.spot_top);
                b.latch();
                let n = &mut b.now;
                n.spot = n.carry.take();
                b.hoist_to(high);
            }
        }
        // home, and wait for the loop to come round
        if (site.rest_drive - b.now.drive).abs() > 1e-3 || (site.lane - b.now.trolley).abs() > 1e-3 {
            let n = b.now;
            let secs = pace(cp.drive, site.rest_drive - n.drive).max(pace(cp.trolley, site.lane - n.trolley));
            b.push(secs, site.rest_drive, site.lane, n.hoist);
        }
        let left = origin + period - b.now.t;
        if left < -1e-3 {
            problems.push(format!("{crane:?}: the loop runs {:.1} s over", -left));
        }
        b.idle(left);
        if b.now.spot != first_spot {
            problems.push(format!("{crane:?}: its box does not come round ({:?} to {:?})", first_spot, b.now.spot));
        }
        let legs = b.legs;
        let mut starts = Vec::with_capacity(legs.len());
        let mut t = 0.0;
        for l in &legs {
            starts.push(t);
            t += l.secs;
        }
        CraneLoop { crane, site, origin, legs, starts, latches, problems }
    }

    /// Where it is at master time `t` (any value: the loop repeats).
    pub fn pose(&self, t: f32, period: f32) -> CranePose {
        let tau = (t - self.origin).rem_euclid(period);
        let i = self.starts.partition_point(|s| *s <= tau).saturating_sub(1).min(self.legs.len().saturating_sub(1));
        let Some(l) = self.legs.get(i) else {
            return CranePose {
                drive: self.site.rest_drive,
                trolley: self.site.lane,
                hoist: 0.0,
                carry: None,
                spot: None,
            };
        };
        let k = ease((tau - self.starts[i]) / l.secs.max(1e-6));
        let lerp = |a: (f32, f32)| a.0 + (a.1 - a.0) * k;
        CranePose { drive: lerp(l.drive), trolley: lerp(l.trolley), hoist: lerp(l.hoist), carry: l.carry, spot: l.spot }
    }
}

// ---------------------------------------------------------------------------------------------- the master loop

/// One trip placed in the loop: which driven trip it is, when it sets off (master seconds), its truck slot, the cab's
/// colour, and the box on its trailer: from the start (`None`: empty), changing at each crane visit (seconds since it
/// set off).
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub trip: usize,
    pub start: f32,
    pub slot: usize,
    pub colour: u8,
    pub boxes: Vec<(f32, Option<u8>)>,
    /// For a port-run trip: which gantry serves it.
    pub gantry: Option<usize>,
}

impl Placed {
    /// The box on the trailer `tau` seconds after it set off.
    pub fn load(&self, tau: f32) -> Option<u8> {
        self.boxes.iter().take_while(|(t, _)| *t <= tau).last().and_then(|b| b.1)
    }
}

/// The whole port.
#[derive(Debug, Clone, PartialEq)]
pub struct Port {
    pub data: PortData,
    pub period: f32,
    /// The driven trips: the port run via each gantry, then the depot run.
    pub trips: Vec<Trip>,
    pub placed: Vec<Placed>,
    pub slots: usize,
    pub cranes: Vec<CraneLoop>,
    /// Crane visits that found both the crane and the truck full, or both empty (the tests want none).
    pub plan_bad: usize,
}

/// Where everything is at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct PortPose {
    /// Each truck slot: the truck there (its placed trip, pose and load), if one is on the map.
    pub trucks: Vec<Option<(usize, TruckPose, Option<u8>)>>,
    /// In [`Crane::ALL`]'s order.
    pub cranes: [CranePose; 4],
}

/// The box colour a trip brings in, if it comes in loaded.
fn entry_colour(j: usize) -> u8 {
    ((j * 3 + 1) % 8) as u8
}

impl Port {
    pub fn build(data: PortData) -> Port {
        let pace = data.trucks;
        let pr = &data.port_run;
        let route: Vec<Vec2> = pr.route.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
        // the port run, once via each gantry
        let mut trips = Vec::new();
        for g in 0..2 {
            let path = Path::rounded(&route, pace.corner_m);
            let mut stops = Vec::new();
            let mut from = truck::BODY;
            for s in &pr.stops {
                let at = if s.what == StopKind::Gantry {
                    Vec2::new(s.at.0, data.gantry_sites[g].job_y)
                } else {
                    Vec2::new(s.at.0, s.at.1)
                };
                let u = find_stop(&path, false, from, at);
                stops.push((u, s.secs, s.what));
                from = u + 1.0;
            }
            trips.push(drive(vec![Leg { path, reverse: false, stops, end_s: 0.0 }], &pace));
        }
        let dr = &data.depot_run;
        let depot_legs = legs_from(&dr.legs, &pace, |i, _, _| {
            let _ = i;
            Vec::new()
        });
        let mut depot = drive(depot_legs, &pace);
        // the dock: the reverse leg's stand at its end
        let dock = depot.legs.iter().position(|l| l.reverse);
        if let Some(li) = dock {
            // find when it stands at the end of that leg
            let end = depot.legs[li].path.len();
            let mut from = None;
            let mut to = 0.0;
            for (k, s) in depot.samples.iter().enumerate() {
                if s.0 as usize == li && (s.1 - end).abs() < 1e-3 {
                    let t = k as f32 / depot.hz;
                    from.get_or_insert(t);
                    to = t;
                }
            }
            if let Some(from) = from {
                let at = chain(&depot.legs[li].path, true, end).trailer.0;
                depot.stops.push(Stop { from, to, what: StopKind::Dock, at });
            }
        }
        trips.push(depot);

        let period = pr.trips as f32 * pr.spacing_s;
        // slots: the fewest that keep each trip in its own, the trips taking them in turn
        let port_dur = trips[0].duration().max(trips[1].duration());
        let k_port =
            (1..=pr.trips).find(|k| pr.trips % k == 0 && *k as f32 * pr.spacing_s > port_dur + 1.0).unwrap_or(pr.trips);
        let depot_gap = if dr.trips > 0 { period / dr.trips as f32 } else { period };
        let k_depot = if dr.trips == 0 {
            0
        } else {
            (1..=dr.trips)
                .find(|k| dr.trips % k == 0 && *k as f32 * depot_gap > trips[2].duration() + 1.0)
                .unwrap_or(dr.trips)
        };
        let mut placed = Vec::new();
        for j in 0..pr.trips {
            let g = pr.gantry_of_trip.get(j).copied().unwrap_or(j % 2).min(1);
            let start = (pr.offset_s + j as f32 * pr.spacing_s).rem_euclid(period);
            placed.push(Placed {
                trip: g,
                start,
                slot: j % k_port,
                colour: (j % 8) as u8,
                boxes: Vec::new(),
                gantry: Some(g),
            });
        }
        // a depot truck comes in loaded and is unloaded at the dock
        let unloaded =
            trips[2].stops.iter().find(|s| s.what == StopKind::Dock).map_or(f32::MAX, |s| (s.from + s.to) / 2.0);
        for j in 0..dr.trips {
            let start = (dr.offset_s + j as f32 * depot_gap).rem_euclid(period);
            let boxes = vec![(0.0, Some(entry_colour(100 + j))), (unloaded, None)];
            placed.push(Placed {
                trip: 2,
                start,
                slot: k_port + j % k_depot.max(1),
                colour: ((j + 5) % 8) as u8,
                boxes,
                gantry: None,
            });
        }
        let slots = k_port + k_depot;

        // the cranes' visits
        let mut visits: Vec<(f32, f32, Crane, usize)> = Vec::new();
        for (j, p) in placed.iter().enumerate() {
            let Some(g) = p.gantry else { continue };
            for s in &trips[p.trip].stops {
                if let Some(c) = Crane::of_stop(s.what, g) {
                    visits.push((p.start + s.from, p.start + s.to, c, j));
                }
            }
        }
        let plan = Plan::find(&visits, placed.len(), period);
        let cranes: Vec<CraneLoop> = Crane::ALL
            .iter()
            .map(|&c| {
                let (pace, site) = match c {
                    Crane::Gantry(i) => {
                        let s = data.gantry_sites[i];
                        (
                            &data.gantry,
                            Site {
                                rest_drive: s.rest_y,
                                job_drive: s.job_y,
                                lane: s.lane_x,
                                spot: s.buffer_x,
                                truck_top: truck::DECK + BOX_H,
                                spot_top: s.buffer_z + BOX_H,
                            },
                        )
                    }
                    Crane::Sts(i) => {
                        let s = data.sts_sites[i];
                        (
                            &data.sts,
                            Site {
                                rest_drive: 0.0,
                                job_drive: 0.0,
                                lane: s.lane_y,
                                spot: s.cell_y,
                                truck_top: truck::DECK + BOX_H,
                                spot_top: s.cell_z + BOX_H,
                            },
                        )
                    }
                };
                let vs: Vec<Visit> = plan.visits.iter().filter(|v| v.0 == c).map(|v| v.1).collect();
                CraneLoop::build(c, pace, site, vs, period)
            })
            .collect();
        // each port truck's box: the one it comes in with, changing hands when a crane latches on or lets go
        let loads: std::collections::HashMap<(usize, Crane), bool> =
            plan.visits.iter().map(|(c, v)| ((v.trip, *c), v.load)).collect();
        let colours: std::collections::HashMap<(usize, Crane), u8> =
            plan.visits.iter().map(|(c, v)| ((v.trip, *c), v.colour)).collect();
        for (j, p) in placed.iter_mut().enumerate() {
            if p.gantry.is_none() {
                continue;
            }
            let mut changes: Vec<(f32, Option<u8>)> = Vec::new();
            for cl in &cranes {
                for &(trip, t) in &cl.latches {
                    if trip == j {
                        let load = loads.get(&(j, cl.crane)).copied().unwrap_or(false);
                        let colour = colours.get(&(j, cl.crane)).copied();
                        changes.push(((t - p.start).rem_euclid(period), if load { colour } else { None }));
                    }
                }
            }
            changes.sort_by(|a, b| a.0.total_cmp(&b.0));
            p.boxes = std::iter::once((0.0, plan.entry[j])).chain(changes).collect();
        }
        Port { data, period, trips, placed, slots, cranes, plan_bad: plan.bad }
    }

    /// The placed trip in `slot` at master time `t`, and how long since it set off, if one is on the map.
    pub fn in_slot(&self, slot: usize, t: f32) -> Option<(usize, f32)> {
        self.placed.iter().enumerate().find_map(|(i, p)| {
            if p.slot != slot {
                return None;
            }
            let tau = (t - p.start).rem_euclid(self.period);
            (tau <= self.trips[p.trip].duration()).then_some((i, tau))
        })
    }

    pub fn pose(&self, t: f32) -> PortPose {
        let trucks = (0..self.slots)
            .map(|s| {
                self.in_slot(s, t).map(|(i, tau)| {
                    let p = &self.placed[i];
                    (i, self.trips[p.trip].pose(tau), p.load(tau))
                })
            })
            .collect();
        let cranes = [0, 1, 2, 3].map(|i| self.cranes[i].pose(t, self.period));
        PortPose { trucks, cranes }
    }

    /// Master seconds at `tick` (plus `frac` of a tick) at `hz` ticks a second: taken modulo a whole number of ticks
    /// first, so it stays exact however long the session runs.
    pub fn secs(&self, tick: u32, frac: f32, hz: f32) -> f32 {
        let hz = hz.max(1.0);
        let period_ticks = ((self.period * hz).round() as u32).max(1);
        ((tick % period_ticks) as f32 + frac) / hz
    }

    /// How many brushes [`Port::brushes`] gives.
    pub fn brush_count(&self) -> usize {
        self.slots * TRUCK_PIECES + 2 * GANTRY_PIECES + 2 * STS_PIECES
    }
}

/// The plan of who has a box when: each crane's starting box and every trip's, chosen so every visit finds one of
/// the two full and the other empty, and the loop comes round.
struct Plan {
    /// (crane, the visit within one loop)
    visits: Vec<(Crane, Visit)>,
    /// Per placed trip: the box it comes in with.
    entry: Vec<Option<u8>>,
    /// Visits in the steady loop that found both full or both empty (none when the plan works).
    bad: usize,
}

impl Plan {
    /// `visits`: (from, to, crane, placed trip), master seconds (`from` may run past the loop's end).
    fn find(visits: &[(f32, f32, Crane, usize)], n_placed: usize, period: f32) -> Plan {
        // The visits over a few loops in time order: a trip's box is the one it comes in with (decided at its first
        // visit: full if that crane is empty), flipped at each visit; each crane's flips at each of its visits. The
        // last loop is the steady state, and the starting boxes are tried until it works out.
        const LOOPS: usize = 4;
        let mut evs: Vec<(f32, usize, usize)> = Vec::new();
        for (vi, v) in visits.iter().enumerate() {
            for k in 0..LOOPS {
                evs.push((v.0 + k as f32 * period, vi, k));
            }
        }
        evs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<Plan> = None;
        for combo in 0..16u32 {
            let mut crane: [Option<u8>; 4] = [0, 1, 2, 3].map(|i| (combo >> i & 1 == 1).then_some((10 + i) as u8 % 8));
            // trip instance (trip, loop) -> its box now, and the one it came in with
            let mut truck: std::collections::HashMap<(usize, usize), Option<u8>> = Default::default();
            let mut entry = vec![None; n_placed];
            let mut bad = 0;
            let mut out: Vec<(Crane, Visit)> = Vec::new();
            for &(_, vi, k) in &evs {
                let (from, to, c, j) = visits[vi];
                let ci = c.index();
                let full = crane[ci];
                let have = *truck.entry((j, k)).or_insert_with(|| {
                    let e = if full.is_some() { None } else { Some(entry_colour(j)) };
                    if k == LOOPS - 1 {
                        entry[j] = e;
                    }
                    e
                });
                if have.is_some() == full.is_some() {
                    if k == LOOPS - 1 {
                        bad += 1;
                    }
                    continue;
                }
                crane[ci] = have;
                truck.insert((j, k), full);
                if k == LOOPS - 1 {
                    let f = from.rem_euclid(period);
                    let visit = Visit {
                        from: f,
                        to: f + (to - from),
                        load: full.is_some(),
                        colour: full.or(have).unwrap_or(0),
                        trip: j,
                    };
                    out.push((c, visit));
                }
            }
            let plan = Plan { visits: out, entry, bad };
            if bad == 0 {
                return plan;
            }
            if best.as_ref().is_none_or(|b| bad < b.bad) {
                best = Some(plan);
            }
        }
        best.unwrap_or(Plan { visits: Vec::new(), entry: vec![None; n_placed], bad: 0 })
    }
}

/// The port, worked out once from the embedded data.
pub fn port() -> &'static Port {
    static PORT: OnceLock<Port> = OnceLock::new();
    PORT.get_or_init(|| Port::build(PortData::embedded()))
}

// ---------------------------------------------------------------------------------------------- collision

/// Brushes per truck slot (trailer, cab, box), per gantry and per quay crane.
pub const TRUCK_PIECES: usize = 3;
pub const GANTRY_PIECES: usize = 17;
pub const STS_PIECES: usize = 3;

/// The block gantries' shape: their rails' legs (x), half their depth along the rails, leg size, the beams' heights.
pub mod gantry {
    pub const LEGS_X: [f32; 2] = [111.4, 141.4];
    pub const LEG: f32 = 1.2;
    pub const HALF_DEPTH: f32 = 5.0;
    pub const BEAMS: (f32, f32) = (13.0, 14.0);
    /// The bogie under each leg, half its length along the rail, its height.
    pub const BOGIE: (f32, f32) = (1.5, 0.9);
    /// The trolley's half width (x), the cab's x span from the trolley's middle and its height under the beams.
    pub const TROLLEY_HALF: f32 = 1.3;
    pub const CAB_X: (f32, f32) = (1.4, 3.4);
    pub const CAB_Y: (f32, f32) = (-3.6, -1.6);
    pub const CAB_Z: (f32, f32) = (11.0, 12.8);
    pub const SPREADER_H: f32 = 0.35;
}

/// What a moving piece is (for the art and the look).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortRole {
    Trailer,
    Cab,
    TruckBox,
    GantryLeg,
    GantryBogie,
    GantryBeam,
    GantryTrolley,
    GantryCab,
    Spreader,
    HungBox,
    SpotBox,
}

/// A design-frame box `(x0, y0, z0)..(x1, y1, z1)`, or an oriented one (middle, heading, half length, half width).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Aabb(Vec3, Vec3),
    Oriented { mid: Vec2, yaw: f32, half_len: f32, half_wid: f32, z0: f32, z1: f32 },
    Parked,
}

fn bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

impl Shape {
    /// Its collision (Bevy frame); a parked piece lies far under the world.
    pub fn brush(&self, look: Look) -> Brush {
        match *self {
            Shape::Aabb(a, b) => {
                Brush::cuboid(bevy(Vec3::new(a.x, b.y, a.z)), bevy(Vec3::new(b.x, a.y, b.z)), BrushKind::Solid)
                    .with_look(look)
            }
            Shape::Parked => {
                Brush::cuboid(Vec3::new(0.0, PARKED_Z, 0.0), Vec3::new(1.0, PARKED_Z + 1.0, 1.0), BrushKind::Solid)
                    .with_look(look)
            }
            Shape::Oriented { mid, yaw, half_len, half_wid, z0, z1 } => {
                let d = Vec2::new(yaw.cos(), yaw.sin());
                let n = d.perp();
                let corners = [
                    mid + d * half_len + n * half_wid,
                    mid + d * half_len - n * half_wid,
                    mid - d * half_len + n * half_wid,
                    mid - d * half_len - n * half_wid,
                ];
                let lo = corners.iter().fold(Vec2::splat(f32::MAX), |a, c| a.min(*c));
                let hi = corners.iter().fold(Vec2::splat(f32::MIN), |a, c| a.max(*c));
                let mut b =
                    Brush::cuboid(bevy(Vec3::new(lo.x, hi.y, z0)), bevy(Vec3::new(hi.x, lo.y, z1)), BrushKind::Solid)
                        .with_look(look);
                // the sides, turned (the box's own faces; the axis-aligned ones stay as bevels)
                let m = bevy(Vec3::new(mid.x, mid.y, 0.0));
                for (dir, off) in [(d, half_len), (-d, half_len), (n, half_wid), (-n, half_wid)] {
                    let normal = Vec3::new(dir.x, 0.0, -dir.y);
                    if normal.x.abs() > 0.9999 || normal.z.abs() > 0.9999 {
                        continue;
                    }
                    b.planes.push(Plane { normal, dist: normal.dot(m) + off });
                }
                b
            }
        }
    }

    /// Its middle (design frame), for how far it moved.
    pub fn mid(&self) -> Option<Vec3> {
        match *self {
            Shape::Aabb(a, b) => Some((a + b) / 2.0),
            Shape::Oriented { mid, z0, z1, .. } => Some(Vec3::new(mid.x, mid.y, (z0 + z1) / 2.0)),
            Shape::Parked => None,
        }
    }
}

fn aabb(x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32) -> Shape {
    Shape::Aabb(Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1))
}

/// Every moving piece at `pose`: what it is, its shape and its look. Always [`Port::brush_count`] of them, in the same
/// order: each truck slot (trailer, cab, box), each gantry, each quay crane.
pub fn pieces(port: &Port, pose: &PortPose) -> Vec<(PortRole, Shape, Look)> {
    let mut v = Vec::with_capacity(port.brush_count());
    for t in &pose.trucks {
        match t {
            Some((_, tp, load)) => {
                let [(tm, ty, tl, tw), (cm, cy, cl, cw)] = tp.parts();
                v.push((
                    PortRole::Trailer,
                    Shape::Oriented { mid: tm, yaw: ty, half_len: tl, half_wid: tw, z0: 0.0, z1: truck::DECK },
                    Look::Vehicle,
                ));
                v.push((
                    PortRole::Cab,
                    Shape::Oriented { mid: cm, yaw: cy, half_len: cl, half_wid: cw, z0: 0.0, z1: truck::CAB_H },
                    Look::Vehicle,
                ));
                let b = match load {
                    Some(_) => Shape::Oriented {
                        mid: tm,
                        yaw: ty,
                        half_len: BOX_L / 2.0,
                        half_wid: BOX_W / 2.0,
                        z0: truck::DECK,
                        z1: truck::DECK + BOX_H,
                    },
                    None => Shape::Parked,
                };
                v.push((PortRole::TruckBox, b, Look::ContainerBlue));
            }
            None => {
                v.push((PortRole::Trailer, Shape::Parked, Look::Vehicle));
                v.push((PortRole::Cab, Shape::Parked, Look::Vehicle));
                v.push((PortRole::TruckBox, Shape::Parked, Look::ContainerBlue));
            }
        }
    }
    for g in 0..2 {
        let c = pose.cranes[g];
        let gy = c.drive;
        let site = port.cranes[g].site;
        use gantry::*;
        let (h, l) = (HALF_DEPTH, LEG);
        for x in LEGS_X {
            for y in [gy - h, gy + h - l] {
                v.push((PortRole::GantryLeg, aabb(x, y, 0.0, x + l, y + l, BEAMS.0), Look::Accent));
            }
        }
        for x in LEGS_X {
            for y in [gy - h + l / 2.0, gy + h - l / 2.0] {
                v.push((PortRole::GantryBogie, aabb(x, y - BOGIE.0, 0.0, x + l, y + BOGIE.0, BOGIE.1), Look::Accent));
            }
        }
        let (x0, x1) = (LEGS_X[0], LEGS_X[1] + l);
        for (y0, y1) in [(gy - h, gy - h + l), (gy + h - l, gy + h)] {
            v.push((PortRole::GantryBeam, aabb(x0, y0, BEAMS.0, x1, y1, BEAMS.1), Look::Accent));
        }
        for x in LEGS_X {
            v.push((PortRole::GantryBeam, aabb(x, gy - h + l, BEAMS.0, x + l, gy + h - l, BEAMS.1), Look::Accent));
        }
        let tx = c.trolley;
        v.push((
            PortRole::GantryTrolley,
            aabb(tx - TROLLEY_HALF, gy - h + l, BEAMS.0, tx + TROLLEY_HALF, gy + h - l, BEAMS.1),
            Look::Accent,
        ));
        v.push((
            PortRole::GantryCab,
            aabb(tx + CAB_X.0, gy + CAB_Y.0, CAB_Z.0, tx + CAB_X.1, gy + CAB_Y.1, CAB_Z.1),
            Look::Metal,
        ));
        let half = BOX_L / 2.0;
        v.push((
            PortRole::Spreader,
            aabb(tx - 1.25, gy - half - 0.05, c.hoist, tx + 1.25, gy + half + 0.05, c.hoist + SPREADER_H),
            Look::Accent,
        ));
        let hung = match c.carry {
            Some(_) => aabb(tx - BOX_W / 2.0, gy - half, c.hoist - BOX_H, tx + BOX_W / 2.0, gy + half, c.hoist),
            None => Shape::Parked,
        };
        v.push((PortRole::HungBox, hung, Look::ContainerTeal));
        let spot = match c.spot {
            Some(_) => {
                let (bx, by, bz) = (site.spot, site.job_drive, site.spot_top - BOX_H);
                aabb(bx - BOX_W / 2.0, by - half, bz, bx + BOX_W / 2.0, by + half, bz + BOX_H)
            }
            None => Shape::Parked,
        };
        v.push((PortRole::SpotBox, spot, Look::ContainerOrange));
    }
    for s in 0..2 {
        let c = pose.cranes[2 + s];
        let site = port.cranes[2 + s].site;
        let cx = port.data.sts_sites[s].cx;
        let ty = c.trolley;
        let half = BOX_L / 2.0;
        v.push((
            PortRole::Spreader,
            aabb(cx - half - 0.05, ty - 1.25, c.hoist, cx + half + 0.05, ty + 1.25, c.hoist + gantry::SPREADER_H),
            Look::Accent,
        ));
        let hung = match c.carry {
            Some(_) => aabb(cx - half, ty - BOX_W / 2.0, c.hoist - BOX_H, cx + half, ty + BOX_W / 2.0, c.hoist),
            None => Shape::Parked,
        };
        v.push((PortRole::HungBox, hung, Look::ContainerTeal));
        let spot = match c.spot {
            Some(_) => {
                let z = site.spot_top - BOX_H;
                aabb(cx - half, site.spot - BOX_W / 2.0, z, cx + half, site.spot + BOX_W / 2.0, z + BOX_H)
            }
            None => Shape::Parked,
        };
        v.push((PortRole::SpotBox, spot, Look::ContainerRed));
    }
    v
}

/// The moving pieces' collision at master time `t` (Bevy frame).
pub fn brushes(port: &Port, t: f32) -> Vec<Brush> {
    pieces(port, &port.pose(t)).into_iter().map(|(_, s, look)| s.brush(look)).collect()
}

/// The moving pieces' collision at `tick`, and how far each moved since the tick before (Bevy frame): what a player
/// standing on one rides with, and what pushes one in its way. A piece that appears or goes (a box set down, a truck
/// coming onto the map) moved nothing.
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let port = port();
    let now = pieces(port, &port.pose(port.secs(tick, 0.0, hz)));
    // the tick before, inside the loop (at tick 0 that is the loop's last tick, not u32::MAX's place in it)
    let period_ticks = ((port.period * hz.max(1.0)).round() as u32).max(1);
    let prev = (tick % period_ticks + period_ticks - 1) % period_ticks;
    let before = pieces(port, &port.pose(port.secs(prev, 0.0, hz)));
    let moved = now
        .iter()
        .zip(&before)
        .map(|(a, b)| match (a.1.mid(), b.1.mid()) {
            (Some(p), Some(q)) if p.distance(q) < 1.0 => bevy(p - q),
            _ => Vec3::ZERO,
        })
        .collect();
    (now.into_iter().map(|(_, s, look)| s.brush(look)).collect(), moved)
}
