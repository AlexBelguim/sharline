//! The small parts that bring a kit vehicle up to the harbour props' standard (`harbour::kit::forklift`,
//! `harbour::props`): chamfered shells, a cab with its glass frames, mirrors, wipers, lamps and steps, crawler
//! tracks with their wheels and grousers, grilles, hazard bands, lamps, exhausts. One flat paint a part; trim
//! stands a hair proud of its body, never in its plane. A vehicle's front is +s.

use super::paints::*;
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
pub(super) use crate::harbour::props::{beacon, tyre};

/// How far trim stands proud of its body.
pub(super) const PROUD: f32 = 0.012;
/// A cab roof's thickness (the truck's, which its collision uses).
pub(super) const ROOF: f32 = vetf_sim::kit::solids::truck_m::ROOF;

/// A box whose top is shorter along s: raked by `back` at its -s end and by `front` at its +s end.
pub(super) fn raked(
    m: &mut ArtMesh,
    l: &Local,
    paint: Paint,
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
    back: f32,
    front: f32,
) {
    m.hexa(
        paint,
        [
            l.p(lo.0, lo.1, lo.2),
            l.p(hi.0, lo.1, lo.2),
            l.p(hi.0, hi.1, lo.2),
            l.p(lo.0, hi.1, lo.2),
            l.p(lo.0 + back, lo.1, hi.2),
            l.p(hi.0 - front, lo.1, hi.2),
            l.p(hi.0 - front, hi.1, hi.2),
            l.p(lo.0 + back, hi.1, hi.2),
        ],
    );
}

/// A box with its four top edges chamfered by `c`.
pub(super) fn chamfer(m: &mut ArtMesh, l: &Local, paint: Paint, lo: (f32, f32, f32), hi: (f32, f32, f32), c: f32) {
    let z = hi.2 - c;
    l.cuboid(m, paint, lo.0, lo.1, lo.2, hi.0, hi.1, z);
    let e = 0.002;
    m.hexa(
        paint,
        [
            l.p(lo.0 + e, lo.1 + e, z - 0.004),
            l.p(hi.0 - e, lo.1 + e, z - 0.004),
            l.p(hi.0 - e, hi.1 - e, z - 0.004),
            l.p(lo.0 + e, hi.1 - e, z - 0.004),
            l.p(lo.0 + c, lo.1 + c, hi.2),
            l.p(hi.0 - c, lo.1 + c, hi.2),
            l.p(hi.0 - c, hi.1 - c, hi.2),
            l.p(lo.0 + c, hi.1 - c, hi.2),
        ],
    );
}

/// A plate on a face across the piece at `s`, the face looking along `sg` (+1 or -1), standing `proud` of it.
#[allow(clippy::too_many_arguments)]
pub(super) fn plate_s(
    m: &mut ArtMesh,
    l: &Local,
    paint: Paint,
    s: f32,
    sg: f32,
    t: (f32, f32),
    z: (f32, f32),
    proud: f32,
) {
    let (a, b) = (s - sg * 0.006, s + sg * proud);
    l.cuboid(m, paint, a.min(b), t.0, z.0, a.max(b), t.1, z.1);
}

/// A plate on a side face at `t`, the face looking along `sg`, standing `proud` of it.
#[allow(clippy::too_many_arguments)]
pub(super) fn plate_t(
    m: &mut ArtMesh,
    l: &Local,
    paint: Paint,
    t: f32,
    sg: f32,
    s: (f32, f32),
    z: (f32, f32),
    proud: f32,
) {
    let (a, b) = (t - sg * 0.006, t + sg * proud);
    l.cuboid(m, paint, s.0, a.min(b), z.0, s.1, a.max(b), z.1);
}

/// A hazard band of `n` yellow and dark blocks on a face across the piece.
#[allow(clippy::too_many_arguments)]
pub(super) fn hazard_s(m: &mut ArtMesh, l: &Local, s: f32, sg: f32, t: (f32, f32), z: (f32, f32), n: u32) {
    for k in 0..n {
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        let at = |i: u32| t.0 + (t.1 - t.0) * i as f32 / n as f32;
        plate_s(m, l, paint, s, sg, (at(k), at(k + 1)), z, PROUD);
    }
}

/// A hazard band along a side face.
#[allow(clippy::too_many_arguments)]
pub(super) fn hazard_t(m: &mut ArtMesh, l: &Local, t: f32, sg: f32, s: (f32, f32), z: (f32, f32), n: u32) {
    for k in 0..n {
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        let at = |i: u32| s.0 + (s.1 - s.0) * i as f32 / n as f32;
        plate_t(m, l, paint, t, sg, (at(k), at(k + 1)), z, PROUD);
    }
}

/// A grille of `n` level slats on a face across the piece.
#[allow(clippy::too_many_arguments)]
pub(super) fn grille_s(m: &mut ArtMesh, l: &Local, s: f32, sg: f32, t: (f32, f32), z: (f32, f32), n: u32) {
    let step = (z.1 - z.0) / n as f32;
    for k in 0..n {
        let z0 = z.0 + step * k as f32;
        plate_s(m, l, STEEL_DARK, s, sg, t, (z0, z0 + step * 0.55), PROUD);
    }
}

/// A grille of `n` upright slats on a side face.
#[allow(clippy::too_many_arguments)]
pub(super) fn grille_t(m: &mut ArtMesh, l: &Local, t: f32, sg: f32, s: (f32, f32), z: (f32, f32), n: u32) {
    let step = (s.1 - s.0) / n as f32;
    for k in 0..n {
        let s0 = s.0 + step * k as f32;
        plate_t(m, l, STEEL_DARK, t, sg, (s0, s0 + step * 0.55), z, PROUD);
    }
}

/// Lamps `w` wide on a face across the piece, one at each of `ts`.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamps_s(m: &mut ArtMesh, l: &Local, paint: Paint, s: f32, sg: f32, ts: &[f32], w: f32, z: (f32, f32)) {
    for &t in ts {
        plate_s(m, l, paint, s, sg, (t - w / 2.0, t + w / 2.0), z, 0.03);
    }
}

/// An upright exhaust at `(s, t)`: a silencer on a stub, a pipe up to `z1`.
pub(super) fn exhaust(m: &mut ArtMesh, l: &Local, s: f32, t: f32, z0: f32, z1: f32) {
    let mid = z0 + (z1 - z0) * 0.55;
    m.prism(STEEL, l.p(s, t, z0 - 0.02), l.p(s, t, mid), 0.085, 8);
    m.prism(STEEL_DARK, l.p(s, t, mid - 0.01), l.p(s, t, z1), 0.045, 6);
}

/// A pin across the piece at `(s, z)`: the end of a boom's joint.
pub(super) fn pin(m: &mut ArtMesh, l: &Local, s: f32, z: f32, t: (f32, f32), r: f32) {
    l.drum(m, GALV, s, z, t.0, t.1, r, 8);
}

/// A hydraulic ram from `a` to `b`: a dark barrel for the first part, a bright rod for the rest.
pub(super) fn ram(m: &mut ArtMesh, l: &Local, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
    let mid = (a.0 + (b.0 - a.0) * 0.55, a.1 + (b.1 - a.1) * 0.55, a.2 + (b.2 - a.2) * 0.55);
    l.bar(m, STEEL_DARK, a, mid, w);
    l.bar(m, STEEL, mid, b, w * 0.55);
}

/// A cab: where it stands, its floor, its windows' sill and its top.
pub(super) struct Cab {
    pub s: (f32, f32),
    pub t: (f32, f32),
    pub z0: f32,
    pub sill: f32,
    pub top: f32,
    /// How far the windscreen's top leans back.
    pub rake: f32,
    /// A side pillar about every this far.
    pub pitch: f32,
    /// A door on each side: its seams, a handle, a grab rail, a step under it.
    pub door: bool,
    /// Mirrors, wipers and two work lamps under the roof's front edge.
    pub gear: bool,
    pub beacon: bool,
}

/// A cab: a lower body with a belt line, glass set in a hair behind its pillars, a raked windscreen, a chamfered
/// roof that overhangs it, and the gear its settings ask for.
pub(super) fn cab(m: &mut ArtMesh, l: &Local, body: Paint, c: &Cab) {
    let ((s0, s1), (t0, t1)) = (c.s, c.t);
    let roof = c.top - ROOF;
    let tc = (t0 + t1) / 2.0;
    let sr = s1 - c.rake;
    l.cuboid(m, body, s0, t0, c.z0, s1, t1, c.sill);
    l.cuboid(m, STEEL_DARK, s0 - 0.008, t0 - 0.008, c.sill - 0.09, s1 + 0.008, t1 + 0.008, c.sill - 0.04);
    raked(m, l, WINDOW, (s0 + 0.03, t0 + 0.03, c.sill - 0.02), (s1 - 0.03, t1 - 0.03, roof + 0.02), 0.0, c.rake);
    // the pillars: the back corners, the raked front ones, one about every `pitch` along the sides
    for t in [t0 + 0.006, t1 - 0.096] {
        l.cuboid(m, body, s0 + 0.006, t, c.sill - 0.03, s0 + 0.096, t + 0.09, roof + 0.03);
    }
    for t in [t0 + 0.05, t1 - 0.05] {
        l.bar(m, body, (s1 - 0.05, t, c.sill - 0.03), (sr - 0.05, t, roof + 0.03), 0.085);
    }
    let n = ((sr - s0) / c.pitch).round().max(1.0) as u32;
    for k in 1..n {
        let s = s0 + (sr - s0) * k as f32 / n as f32;
        for t in [t0 + 0.006, t1 - 0.086] {
            l.cuboid(m, body, s - 0.04, t, c.sill - 0.03, s + 0.04, t + 0.08, roof + 0.03);
        }
    }
    chamfer(m, l, body, (s0 - 0.03, t0 - 0.03, roof), (sr + 0.1, t1 + 0.03, c.top), 0.07);
    for (t, sg) in [(t0, -1.0f32), (t1, 1.0)] {
        if c.door {
            let d1 = s1 - 0.14 - c.rake * 0.2;
            let d0 = (d1 - 0.85).max(s0 + 0.12);
            for s in [d0, d1] {
                plate_t(m, l, STEEL_DARK, t, sg, (s - 0.012, s + 0.012), (c.z0 + 0.06, c.sill - 0.11), 0.006);
            }
            plate_t(m, l, STEEL, t, sg, (d0 + 0.08, d0 + 0.24), (c.sill - 0.25, c.sill - 0.2), 0.03);
            l.bar(m, GALV, (d0 - 0.07, t + sg * 0.045, c.z0 + 0.25), (d0 - 0.07, t + sg * 0.045, c.sill + 0.3), 0.03);
            if c.z0 > 0.55 {
                let (a, b) = (t + sg * 0.004, t + sg * 0.16);
                l.cuboid(m, STEEL_DARK, d0 + 0.05, a.min(b), c.z0 - 0.34, d1 - 0.05, a.max(b), c.z0 - 0.3);
            }
        }
        if c.gear {
            // a mirror on an arm
            let (s, z) = (s1 - c.rake * 0.35 - 0.14, c.sill + 0.3);
            l.bar(m, STEEL_DARK, (s, t, z), (s + 0.1, t + sg * 0.24, z + 0.05), 0.03);
            let tm = t + sg * 0.26;
            l.cuboid(m, STEEL_DARK, s + 0.08, tm - 0.09, z - 0.1, s + 0.12, tm + 0.09, z + 0.22);
        }
    }
    if c.gear {
        // two wipers on the screen, two work lamps under the roof's front edge
        let high = (roof - c.sill) * 0.45;
        let screen = |z: f32| s1 - 0.01 - c.rake * (z - c.sill) / (roof - c.sill).max(0.1);
        let w = t1 - t0;
        for t in [tc - w * 0.28, tc + w * 0.1] {
            let (a, b) = (c.sill + 0.04, c.sill + high);
            l.bar(m, STEEL_DARK, (screen(a), t, a), (screen(b), t + w * 0.12, b), 0.022);
        }
        lamps_s(m, l, LAMP, sr + 0.1, 1.0, &[t0 + 0.2, t1 - 0.2], 0.22, (roof + 0.04, roof + 0.15));
    }
    if c.beacon {
        beacon(m, l.p(s0 + 0.3, tc, c.top - 0.005));
    }
}

/// One crawler track along `s0..s1` across `t0..t1`, standing `h` high, its outer face away from `mid`: the belt
/// round a sprocket at the back and an idler at the front, road wheels on a frame, grousers along its top.
#[allow(clippy::too_many_arguments)]
pub(super) fn track(m: &mut ArtMesh, l: &Local, s0: f32, s1: f32, t0: f32, t1: f32, h: f32, mid: f32) {
    let r = h / 2.0;
    let sg = if (t0 + t1) / 2.0 < mid { -1.0 } else { 1.0 };
    let face = if sg < 0.0 { t0 } else { t1 };
    l.cuboid(m, TYRE, s0 + r, t0, 0.012, s1 - r, t1, h);
    for s in [s0 + r, s1 - r] {
        l.drum(m, TYRE, s, r + 0.004, t0 + 0.004, t1 - 0.004, r - 0.014, 10);
    }
    let disc = |m: &mut ArtMesh, paint: Paint, s: f32, z: f32, rad: f32, proud: f32| {
        let (a, b) = (face - sg * (0.05 - proud * 0.6), face + sg * proud);
        l.drum(m, paint, s, z, a.min(b), a.max(b), rad, 8);
    };
    plate_t(m, l, STEEL_DARK, face, sg, (s0 + r * 0.9, s1 - r * 0.9), (h * 0.3, h * 0.6), 0.018);
    let run = s1 - s0 - 2.0 * r;
    let n = (run / 0.62).round().clamp(3.0, 6.0) as u32;
    for k in 0..n {
        disc(m, STEEL, s0 + r + run * (k as f32 + 0.5) / n as f32, h * 0.23, h * 0.17, 0.04);
    }
    disc(m, STEEL_DARK, s0 + r, r, r * 0.74, 0.03);
    disc(m, STEEL, s0 + r, r, r * 0.3, 0.05);
    disc(m, STEEL, s1 - r, r, r * 0.62, 0.03);
    disc(m, STEEL_DARK, s1 - r, r, r * 0.2, 0.05);
    let g = (run / 0.42).round().max(2.0) as u32;
    for k in 0..=g {
        let s = s0 + r + run * k as f32 / g as f32;
        l.cuboid(m, STEEL_DARK, s - 0.05, t0 - 0.015, h - 0.01, s + 0.05, t1 + 0.015, h + 0.03);
    }
}

/// How high a drift stands at (u, v), 0..1 each, as a share of its top: the wind blows along v, the crest lies near
/// `vc` and wanders along u, the windward side rises gently, the lee is cut steep and tails off (the steeper the
/// higher `lee`); it swells and thins along u and dies away at both ends.
pub(super) fn drift_height(u: f32, v: f32, vc: f32, lee: f32, phase: f32) -> f32 {
    let along = (u * std::f32::consts::PI).sin().max(0.0).powf(0.55) * (0.8 + 0.2 * (u * 9.0 + phase).sin());
    let crest = (vc + 0.07 * (u * 5.0 + phase * 1.7).sin()).clamp(0.1, 0.9);
    let across = if v < crest {
        let x = v / crest;
        x * x * (3.0 - 2.0 * x)
    } else {
        (1.0 - (v - crest) / (1.0 - crest)).max(0.0).powf(lee)
    };
    along * across
}

/// A wind-shaped sand surface over `s.0..s.1` by `t.0..t.1`, `height(u, v)` high (u along s, v along t, 0..1 each;
/// the wind blows along t): facets, the lee and steep ones in shade, a little unevenness, and ripples across the
/// wind.
pub(super) fn sand_surface(
    m: &mut ArtMesh,
    l: &Local,
    seed: u32,
    s: (f32, f32),
    t: (f32, f32),
    n: (usize, usize),
    height: &dyn Fn(f32, f32) -> f32,
) {
    let (nx, ny) = n;
    let (o, up) = (l.p(0.0, 0.0, 0.0), l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0));
    let lee = l.p(0.0, 1.0, 0.0) - o;
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
        let z = height(u, v);
        // ripples: every other row stands a little proud, so the rows between them are ridges across the wind;
        // they wander a row now and then, and die out where the sand is thin
        let wander = if hash01((i / 3) as f32, 0.0, seed ^ 77) > 0.6 { 1 } else { 0 };
        let ripple = if (j + wander) % 2 == 0 { 0.045 } else { -0.02 };
        let rough = 0.05 * (hash01(i as f32 * 1.3, j as f32 * 0.7, seed) - 0.5);
        let lift = if z > 0.05 { (ripple + rough) * (z * 6.0).min(1.0) } else { 0.0 };
        l.p(s.0 + (s.1 - s.0) * u, t.0 + (t.1 - t.0) * v, z + lift - 0.03)
    };
    for i in 0..nx {
        for j in 0..ny {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            for tri in [[a, b, c], [a, c, d]] {
                let mut nrm = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                if nrm.dot(up) < 0.0 {
                    nrm = -nrm;
                }
                // a face turned away from the wind, or a steep one, lies in shade
                m.poly(if nrm.dot(lee) > 0.02 || nrm.dot(up) < 0.8 { SAND_SHADE } else { SAND }, &tri, nrm);
            }
        }
    }
}
