//! Trucks that drive fixed routes on a schedule (moved out of HARBOUR FRONT's `port.rs`, which re-exports all of it,
//! so Harbour Yard's truck lane (`harbour_yard::trucks`) and HARBOUR FRONT's port share it without one map's crate
//! depending on the other): a truck's shape ([`truck`]), its route ([`Path`]), its trips driven once at a fixed rate
//! ([`Trip`], [`drive_route`], [`drive`]), and the moving pieces' boxes ([`Shape`]).

use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TruckPace {
    pub cruise_mps: f32,
    pub turn_mps: f32,
    pub reverse_mps: f32,
    pub ease_s: f32,
    pub corner_m: f32,
    pub warn_s: f32,
    pub sim_hz: f32,
}

/// What a truck stops for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum StopKind {
    Gate,
    Gantry,
    StsWest,
    StsEast,
    Dock,
    /// Under Harbour Yard's crane, in its truck lane (`harbour_yard::trucks`).
    YardCrane,
}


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

/// Where a parked (unused) brush waits: far under the map, out of every trace's way.
pub const PARKED_Z: f32 = -200.0;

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
    pub fn joined(prefix: Vec<Vec2>, corners: &[Vec2], r: f32) -> Path {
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
    pub fn back(&self, u0: f32, u1: f32) -> Vec<Vec2> {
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
pub fn chain(path: &Path, reverse: bool, u: f32) -> TruckPose {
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
    pub samples: Vec<(u8, f32)>,
    pub hz: f32,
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
pub fn find_stop(path: &Path, reverse: bool, from: f32, at: Vec2) -> f32 {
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
pub fn drive(legs: Vec<Leg>, pace: &TruckPace) -> Trip {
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
