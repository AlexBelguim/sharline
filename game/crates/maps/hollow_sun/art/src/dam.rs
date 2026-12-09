//! The dam in the ink-and-cel kit (MAP.md 12, "the arch dam kit"): its faces laid in pours (lift lines every 2.5 m,
//! contraction joints every 15 m, a few pours a shade warmer), rust-and-lime streaks under the crest's drain spouts,
//! the reservoir's wet band on everything the water touches; the crest road with its lines, the gantry's rails and
//! the stop-log slots, lamp posts on the parapets; the spillway on the west wing (training walls down the face, radial
//! gates at the top); the six vent stacks and the lamp board on the middle face; the intake towers' trash racks and
//! ladders. Everything stands on the dam's own pieces: the faces are what you collide with, the trim a few
//! centimetres proud (the spillway's walls and gates stand on the face, which nobody can stand on).

use super::dress::{Frame, bar_tiled};
use super::kit::faces;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::prelude::*;
use vetf_map_hollow_sun::geo::Prism;
use vetf_map_hollow_sun::places::{CREST_W, CREST_Z, DAM_CREST, FACE_SLOPE};
use vetf_map_hollow_sun::terrain;

/// The pours: lift lines every this much (from the dam's foot at -8), contraction joints every this much along it.
const COURSE: f32 = 2.5;
const COLUMN: f32 = 15.0;
const FOOT: f32 = -8.0;
/// The reservoir's level, and the wet band's top over it.
const WATER: f32 = terrain::RESERVOIR_WATER;
const WET: f32 = WATER + 1.3;

/// A convex polygon cut to the part where `f` lies in [lo, hi] (`f` linear over the polygon's plane).
pub fn clip(pts: &[Vec3], f: impl Fn(Vec3) -> f32, lo: f32, hi: f32) -> Vec<Vec3> {
    let mut poly = pts.to_vec();
    for (lim, keep_above) in [(lo, true), (hi, false)] {
        if !lim.is_finite() || poly.len() < 3 {
            continue;
        }
        let inside = |p: Vec3| if keep_above { f(p) >= lim } else { f(p) <= lim };
        let mut out = Vec::new();
        for k in 0..poly.len() {
            let (s, e) = (poly[k], poly[(k + 1) % poly.len()]);
            let cut = || {
                let (fs, fe) = (f(s), f(e));
                s + (e - s) * ((lim - fs) / (fe - fs))
            };
            match (inside(s), inside(e)) {
                (true, true) => out.push(e),
                (true, false) => out.push(cut()),
                (false, true) => {
                    out.push(cut());
                    out.push(e);
                }
                _ => {}
            }
        }
        poly = out;
    }
    // no repeated corners
    let mut tidy: Vec<Vec3> = Vec::new();
    for p in poly {
        if tidy.last().is_none_or(|q: &Vec3| q.distance(p) > 1e-4) {
            tidy.push(p);
        }
    }
    while tidy.len() > 2 && tidy[0].distance(*tidy.last().unwrap()) < 1e-4 {
        tidy.pop();
    }
    tidy
}

fn area(pts: &[Vec3]) -> f32 {
    let mut n = Vec3::ZERO;
    for i in 1..pts.len().saturating_sub(1) {
        n += (pts[i] - pts[0]).cross(pts[i + 1] - pts[0]);
    }
    n.length() / 2.0
}

/// The downstream direction of the crest segment nearest `p` (plan).
fn down_at(p: Vec2) -> Vec2 {
    let mut best = (f32::MAX, Vec2::NEG_Y);
    for w in DAM_CREST.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let d = p.distance(a + ab * t);
        if d < best.0 {
            let dir = ab.normalize();
            best = (d, Vec2::new(dir.y, -dir.x));
        }
    }
    best.1
}

/// Draws one of the dam's pieces (or an intake tower's shaft) in pours, streaks and its wet band.
pub fn piece(m: &mut ArtMesh, p: &Prism) {
    let (lo, _) = p.bounds();
    let tower = (lo.z - terrain::RESERVOIR_BED).abs() < 0.05;
    for (pts, n) in faces(p) {
        if n.z > 0.98 {
            let z = pts[0].z;
            let paint = if (z - CREST_Z).abs() < 0.05 && !tower { Paint::Asphalt } else { Paint::Render };
            m.poly(paint, &pts, n);
            continue;
        }
        if n.z < -0.98 {
            m.poly(Paint::Render, &pts, n);
            continue;
        }
        face(m, &pts, n, tower);
    }
}

/// A side face (upright or the sloped downstream face) cut into its pours.
fn face(m: &mut ArtMesh, pts: &[Vec3], n: Vec3, tower: bool) {
    let h = Vec2::new(-n.y, n.x).normalize_or(Vec2::X);
    let s_of = |q: Vec3| q.truncate().dot(h);
    let (smin, smax) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(s_of(*q)), b.max(s_of(*q))));
    let (zmin, zmax) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.z), b.max(q.z)));
    let mid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
    let downstream = !tower && n.truncate().dot(down_at(mid.truncate())) > 0.3;
    let wet = tower || (n.truncate().dot(down_at(mid.truncate())) < -0.3);
    // the height cuts: the lift lines, and the wet band's edges on a wet face
    let mut zs: Vec<f32> = Vec::new();
    let mut z = FOOT + ((zmin - FOOT) / COURSE).floor() * COURSE;
    while z < zmax {
        zs.push(z);
        z += COURSE;
    }
    if wet {
        zs.extend([WATER, WET]);
    }
    zs.push(zmax + 1.0);
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    // the columns, each cut in three strips: the middle one takes the streak under the drain spout
    let j0 = (smin / COLUMN).floor() as i32;
    let j1 = (smax / COLUMN).ceil() as i32;
    for j in j0..j1 {
        let (c0, c1) = (j as f32 * COLUMN, (j + 1) as f32 * COLUMN);
        let cm = (c0 + c1) / 2.0;
        let col = clip(pts, s_of, c0, c1);
        if col.len() < 3 {
            continue;
        }
        let streak_len = 6.0 + 10.0 * hash01(j as f32, h.x.round(), 13);
        for (k, (a, b)) in [(c0, cm - 0.8), (cm - 0.8, cm + 0.8), (cm + 0.8, c1)].into_iter().enumerate() {
            let strip = clip(&col, s_of, a, b);
            if strip.len() < 3 {
                continue;
            }
            for w in zs.windows(2) {
                let cell = clip(&strip, |q| q.z, w[0], w[1]);
                if cell.len() < 3 || area(&cell) < 1e-4 {
                    continue;
                }
                let zc = (w[0] + w[1]) / 2.0;
                let course = ((w[0] - FOOT) / COURSE).floor() as i32;
                let paint = if wet && zc < WATER {
                    Paint::Concrete
                } else if wet && zc < WET {
                    Paint::Plinth
                } else if downstream && k == 1 && zc > CREST_Z - streak_len {
                    Paint::Concrete
                } else if hash01(j as f32 + 0.5, course as f32, 29) < 0.14 {
                    Paint::HouseCream
                } else {
                    Paint::Render
                };
                m.poly(paint, &cell, n);
            }
        }
    }
    // the joints: a thin line on each lift and each contraction joint, a hair proud of the face
    let lift = n * 0.006;
    let mut z = FOOT + ((zmin - FOOT) / COURSE).ceil() * COURSE;
    while z < zmax - 0.1 {
        let line = clip(pts, |q| q.z, z - 0.05, z + 0.05);
        if line.len() >= 3 {
            joint_strip(m, &line, n, lift, s_of);
        }
        z += COURSE;
    }
    for j in j0 + 1..j1 {
        let c = j as f32 * COLUMN;
        let line = clip(pts, s_of, c - 0.07, c + 0.07);
        if line.len() >= 3 {
            let moved: Vec<Vec3> = line.iter().map(|q| *q + lift).collect();
            // (cut along its height into pieces of at most 8 m, so its depth bias stays small)
            let (lo, hi) = moved.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.z), b.max(q.z)));
            let k = ((hi - lo) / 8.0).ceil().max(1.0) as usize;
            for i in 0..k {
                let piece = clip(
                    &moved,
                    |q| q.z,
                    lo + (hi - lo) * i as f32 / k as f32,
                    lo + (hi - lo) * (i + 1) as f32 / k as f32,
                );
                if piece.len() >= 3 {
                    m.poly(Paint::Joint, &piece, n);
                }
            }
        }
    }
}

/// A horizontal joint line on a face, cut along the face into pieces of at most 8 m.
fn joint_strip(m: &mut ArtMesh, line: &[Vec3], n: Vec3, lift: Vec3, s_of: impl Fn(Vec3) -> f32) {
    let (lo, hi) = line.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(s_of(*q)), b.max(s_of(*q))));
    let k = ((hi - lo) / 8.0).ceil().max(1.0) as usize;
    for i in 0..k {
        let piece = clip(line, &s_of, lo + (hi - lo) * i as f32 / k as f32, lo + (hi - lo) * (i + 1) as f32 / k as f32);
        if piece.len() >= 3 {
            let moved: Vec<Vec3> = piece.iter().map(|q| *q + lift).collect();
            m.poly(Paint::Joint, &moved, n);
        }
    }
}

/// The downstream face of crest segment `i`: a point `s` along the crest from its west end, `d` down the face
/// (plan), `o` out from it.
struct Face {
    e0: Vec2,
    dir: Vec2,
    down: Vec2,
    n: Vec3,
    len: f32,
}

impl Face {
    fn of(i: usize) -> Face {
        let (a, b) = (DAM_CREST[i], DAM_CREST[i + 1]);
        let dir = (b - a).normalize();
        let down = Vec2::new(dir.y, -dir.x);
        let n = Vec3::new(down.x * FACE_SLOPE, down.y * FACE_SLOPE, 1.0).normalize();
        Face { e0: a + down * CREST_W / 2.0, dir, down, n, len: a.distance(b) }
    }

    fn z(&self, d: f32) -> f32 {
        CREST_Z - FACE_SLOPE * d
    }

    fn p(&self, s: f32, d: f32, o: f32) -> Vec3 {
        (self.e0 + self.dir * s + self.down * d).extend(self.z(d)) + self.n * o
    }

    /// A box lying on the face: s0..s1 along, d0..d1 down, from `o0` to `o1` out of it.
    fn slab(&self, m: &mut ArtMesh, paint: Paint, s: (f32, f32), d: (f32, f32), o: (f32, f32)) {
        let c = |s: f32, d: f32, o: f32| self.p(s, d, o);
        m.hexa(
            paint,
            [
                c(s.0, d.0, o.0),
                c(s.1, d.0, o.0),
                c(s.1, d.1, o.0),
                c(s.0, d.1, o.0),
                c(s.0, d.0, o.1),
                c(s.1, d.0, o.1),
                c(s.1, d.1, o.1),
                c(s.0, d.1, o.1),
            ],
        );
    }

    /// A box standing upright on the face, from `up.0` to `up.1` over it (a foot below 0 sinks into it).
    fn upright(&self, m: &mut ArtMesh, paint: Paint, s: (f32, f32), d: (f32, f32), up: (f32, f32)) {
        let c = |s: f32, d: f32, u: f32| (self.e0 + self.dir * s + self.down * d).extend(self.z(d) + u);
        m.hexa(
            paint,
            [
                c(s.0, d.0, up.0),
                c(s.1, d.0, up.0),
                c(s.1, d.1, up.0),
                c(s.0, d.1, up.0),
                c(s.0, d.0, up.1),
                c(s.1, d.0, up.1),
                c(s.1, d.1, up.1),
                c(s.0, d.1, up.1),
            ],
        );
    }
}

/// The dam's dressing over its pieces: the crest road, the parapets' lamps and drain spouts, the spillway, the vent
/// stacks and the lamp board, the intake towers' racks and ladders.
pub fn dressing(m: &mut ArtMesh) {
    crest(m);
    spillway(m);
    stacks_and_board(m);
    towers(m);
}

fn crest(m: &mut ArtMesh) {
    let half = CREST_W / 2.0;
    let z = CREST_Z;
    for (i, w) in DAM_CREST.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let dir = (b - a).normalize();
        let len = a.distance(b);
        let f = Frame::new(a + Vec2::new(dir.y, -dir.x) * half, dir, len, CREST_W);
        // t = 0 is the downstream edge, t = 10 the upstream; the parapets fill 0..0.5 and 9.5..10
        let (s0, s1) = (if i == 0 { 0.0 } else { 3.0 }, if i == 2 { len } else { len - 3.0 });
        // edge lines and the centre's dashes
        for t in [1.0, CREST_W - 1.12] {
            f.mark(m, Paint::LineYellow, s0, t, s1, t + 0.12, z);
        }
        let mut s = s0 + 1.0;
        while s + 3.0 < s1 {
            f.mark(m, Paint::LineWhite, s, CREST_W / 2.0 - 0.07, s + 3.0, CREST_W / 2.0 + 0.07, z);
            s += 6.0;
        }
        // kerbs at the parapets' feet
        for (t0, t1) in [(0.5, 0.75), (CREST_W - 0.75, CREST_W - 0.5)] {
            f.mark(m, Paint::QuayCap, 0.0, t0, len, t1, z);
        }
        // lamp posts on the downstream parapet, drain spouts under its edge (one per joint column's middle)
        let n = (len / 18.0).floor().max(1.0) as usize;
        for k in 0..n {
            let s = len * (k as f32 + 0.5) / n as f32;
            lamp_post(m, &f, s, 0.25, z + 1.1, 1.0);
        }
        // the spouts: a short steel channel out of the face just under the crest's edge, in the middle of each pour
        // column (its streak runs down from it, `face`)
        let face = Face::of(i);
        let base = face.e0.dot(face.dir);
        let mut j = (base / COLUMN).floor() as i32;
        loop {
            let s = (j as f32 + 0.5) * COLUMN - base;
            j += 1;
            if s > len - 1.0 {
                break;
            }
            if s > 1.0 {
                face.slab(m, Paint::SteelDark, (s - 0.2, s + 0.2), (0.25, 0.55), (-0.1, 0.45));
            }
        }
    }
    // the middle segment carries the gantry: its rails under the legs, the gates' slots and rack spots
    let data = vetf_map_hollow_sun::data::HollowSunData::get();
    let g = &data.gantry;
    let (a, b) = (DAM_CREST[1], DAM_CREST[2]);
    let y = a.y;
    for ry in [y - 4.0, y + 4.0] {
        m.mark(Paint::Rail, a.x + 1.0, ry - 0.12, b.x - 1.0, ry + 0.12, z);
        // the rail's clips every 3 m (under the rail, showing either side; clear of the next segments' kerbs)
        let mut x = a.x + 3.0;
        while x < b.x - 2.5 {
            m.mark(Paint::SteelDark, x - 0.06, ry - 0.22, x + 0.06, ry + 0.22, z);
            x += 3.0;
        }
    }
    for &x in g.slot_x.iter() {
        // the slot's steel cover in its hazard-striped frame
        m.outline(Paint::Hazard, x - 4.3, y - 0.8, x + 4.3, y + 0.8, 0.22, z);
        m.mark(Paint::SteelDark, x - 4.08, y - 0.58, x + 4.08, y + 0.58, z);
    }
    for &x in g.rack_x.iter() {
        m.outline(Paint::LineWhite, x - 4.4, y - 1.0, x + 4.4, y + 1.0, 0.12, z);
    }
}

/// A lamp post standing on `z` at (s, t) of `f`, its arm reaching toward +t (`side` = 1) or -t.
fn lamp_post(m: &mut ArtMesh, f: &Frame, s: f32, t: f32, z: f32, side: f32) {
    let top = z + 5.5;
    f.obox(m, Paint::SteelDark, s - 0.16, t - 0.16, z, s + 0.16, t + 0.16, z + 0.12);
    m.prism(Paint::Steel, f.p(s, t, z + 0.12), f.p(s, t, top), 0.07, 6);
    f.bar(m, Paint::Steel, (s, t, top - 0.05), (s, t + side * 1.3, top + 0.15), 0.08);
    let tt = t + side * 1.3;
    f.obox(m, Paint::SteelDark, s - 0.22, tt - 0.4, top + 0.05, s + 0.22, tt + 0.4, top + 0.25);
    f.obox(m, Paint::Lamp, s - 0.16, tt - 0.32, top, s + 0.16, tt + 0.32, top + 0.05);
}

/// The spillway on the west wing: three bays between four piers, a radial gate at the top of each, the piers running
/// on down the face as training walls.
fn spillway(m: &mut ArtMesh) {
    let face = Face::of(0);
    let run = (CREST_Z - FOOT) / FACE_SLOPE - 1.0;
    let piers = [face.len * 0.22, face.len * 0.42, face.len * 0.62, face.len * 0.82];
    for &s in &piers {
        // the pier's head at the top, then the training wall down the face
        face.upright(m, Paint::Render, (s - 0.6, s + 0.6), (0.05, 4.0), (-0.3, 3.2));
        face.upright(m, Paint::QuayCap, (s - 0.66, s + 0.66), (0.0, 4.05), (3.2, 3.35));
        face.upright(m, Paint::Concrete, (s - 0.45, s + 0.45), (4.0, run), (-0.3, 1.3));
        // the gates' trunnion on each side of the pier
        for side in [-1.0f32, 1.0] {
            let p = face.p(s + side * 0.62, 3.2, 1.8);
            m.prism(Paint::SteelDark, p, p + face.dir.extend(0.0) * side * 0.25, 0.28, 8);
        }
    }
    for w in piers.windows(2) {
        let (a, b) = (w[0] + 0.6, w[1] - 0.6);
        // the gate's skin: a curve of three plates from the crest edge out over the face, ribs and arms behind it
        let arc = [(0.25, 0.4, 2.6), (0.45, 0.9, 2.4), (0.9, 1.6, 1.9)];
        for &(d0, d1, up) in &arc {
            let c = |s: f32, d: f32, u: f32| (face.e0 + face.dir * s + face.down * d).extend(face.z(d) + u);
            // (weathered steel, not a door's blue: the gates read as hardware on the dam, not a wall)
            m.hexa(
                Paint::Steel,
                [
                    c(a, d0, 0.1),
                    c(b, d0, 0.1),
                    c(b, d1, 0.1),
                    c(a, d1, 0.1),
                    c(a, d0, up),
                    c(b, d0, up),
                    c(b, d1, up - 0.4),
                    c(a, d1, up - 0.4),
                ],
            );
        }
        for k in 1..4 {
            let s = a + (b - a) * k as f32 / 4.0;
            face.upright(m, Paint::SteelDark, (s - 0.06, s + 0.06), (1.6, 1.75), (-0.3, 1.6));
        }
        for s in [a + 0.3, b - 0.3] {
            bar_tiled(m, Paint::SteelDark, face.p(s, 1.2, 1.6), face.p(s, 3.2, 1.8), 0.18);
        }
        // the chute's floor between the walls: smoother, a shade darker, over the face's joints
        let mut d = 4.2;
        while d < run {
            let d1 = (d + 5.0).min(run);
            let q = [face.p(a, d, 0.02), face.p(b, d, 0.02), face.p(b, d1, 0.02), face.p(a, d1, 0.02)];
            m.poly(Paint::QuayCap, &q, face.n);
            d = d1;
        }
    }
}

/// The six vent stacks on the middle face (vent.rs `STEAM_STACKS`) and the lamp board over them.
/// Where a steam stack on the dam face sits on the face (along it, down it), or `None` for the two in the turbine yard.
fn on_face(face: &Face, (x, y, z): (f32, f32, f32)) -> Option<(f32, f32)> {
    let c = Vec2::new(x, y);
    let s = (c - face.e0).dot(face.dir);
    let d = (CREST_Z - z) / FACE_SLOPE;
    let off = ((c - face.e0).dot(face.down) - d).abs() > 2.0 || d < 0.0 || s < 0.0 || s > face.len;
    (!off).then_some((s, d))
}

/// Where each steam stack's jet leaves (design, in `STEAM_STACKS`' order): the nozzle's mouth on the dam face, or the
/// sim's foot for the two in the turbine yard.
pub fn steam_mouths() -> Vec<Vec3> {
    use vetf_map_hollow_sun::vent::STEAM_STACKS;
    let face = Face::of(1);
    STEAM_STACKS
        .iter()
        .map(|&st| match on_face(&face, st) {
            Some((s, d)) => face.p(s, d, 0.35) + face.n * 1.45 + Vec3::Z * 1.8,
            None => Vec3::new(st.0, st.1, st.2 + 1.8),
        })
        .collect()
}

/// The lamp board's three lamps (red, amber, green): each lamp's face centre and the way it faces.
pub fn board_lamps() -> [(Vec3, Vec3); 3] {
    let face = Face::of(1);
    let (s, d) = (face.len / 2.0, 5.0);
    [0, 1, 2].map(|k| (face.p(s, d - 1.6 + k as f32 * 1.6, 0.3) + face.n * 0.12, face.n))
}

fn stacks_and_board(m: &mut ArtMesh) {
    use vetf_map_hollow_sun::vent::STEAM_STACKS;
    let face = Face::of(1);
    for &st in STEAM_STACKS.iter() {
        // the two in the turbine yard: a vent pipe out of the ground with a banded cowl
        let Some((s, d)) = on_face(&face, st) else {
            let c = Vec2::new(st.0, st.1);
            let g = vetf_map_hollow_sun::terrain::height(c).min(st.2) - 0.5;
            m.prism(Paint::SteelDark, c.extend(g), c.extend(st.2 + 0.9), 0.75, 12);
            m.prism(Paint::Hazard, c.extend(st.2 + 0.9), c.extend(st.2 + 1.15), 0.82, 12);
            m.frustum(Paint::Steel, c.extend(st.2 + 1.15), c.extend(st.2 + 1.8), 0.82, 0.62, 12);
            continue;
        };
        // a collar on the face, the outlet's elbow, and the nozzle pointing up the face
        face.slab(m, Paint::SteelDark, (s - 1.4, s + 1.4), (d - 1.4, d + 1.4), (-0.1, 0.35));
        let foot = face.p(s, d, 0.35);
        let out = foot + face.n * 1.2;
        m.prism(Paint::Steel, foot, out, 0.85, 12);
        m.prism(Paint::Hazard, out, out + face.n * 0.25, 0.92, 12);
        m.frustum(Paint::SteelDark, out + face.n * 0.25, out + face.n * 0.25 + Vec3::Z * 1.6, 0.9, 0.7, 12);
        m.prism(Paint::LineYellow, out + face.n * 0.25 + Vec3::Z * 1.6, out + face.n * 0.25 + Vec3::Z * 1.8, 0.74, 12);
    }
    // the lamp board: a dark panel with its three lamps, red over amber over green, and its hood
    let s = face.len / 2.0;
    let d = 5.0;
    face.slab(m, Paint::SteelDark, (s - 3.0, s + 3.0), (d - 2.6, d + 2.6), (0.0, 0.3));
    face.slab(m, Paint::LineYellow, (s - 3.1, s + 3.1), (d - 2.75, d - 2.6), (0.0, 0.32));
    for (k, paint) in [Paint::TailRed, Paint::ForkliftBody, Paint::Grass].into_iter().enumerate() {
        let dk = d - 1.6 + k as f32 * 1.6;
        let p = face.p(s, dk, 0.3);
        m.prism(paint, p, p + face.n * 0.12, 0.62, 12);
        m.prism(Paint::SteelDark, p, p + face.n * 0.08, 0.72, 12);
    }
}

/// The intake towers: a trash rack over the upstream face above the water, a ladder on the east face, a lamp.
fn towers(m: &mut ArtMesh) {
    for x in [525.0, 565.0] {
        let (y0, y1) = (757.0, 769.0);
        // the rack's frame and bars, 0.35 m off the north face, from under the water to near the top
        let (za, zb) = (WATER - 3.0, CREST_Z - 1.2);
        let off = y1 + 0.05;
        for xx in [x - 5.0, x + 5.0] {
            m.cuboid(Paint::SteelDark, Vec3::new(xx - 0.15, off, za), Vec3::new(xx + 0.15, off + 0.4, zb));
        }
        for z in [za + 0.5, (za + zb) / 2.0, zb - 0.2] {
            m.cuboid(
                Paint::SteelDark,
                Vec3::new(x - 5.0, off + 0.05, z - 0.12),
                Vec3::new(x + 5.0, off + 0.35, z + 0.12),
            );
        }
        let mut xx = x - 4.6;
        while xx < x + 4.7 {
            m.cuboid(Paint::Steel, Vec3::new(xx - 0.04, off + 0.15, za), Vec3::new(xx + 0.04, off + 0.25, zb - 0.1));
            xx += 0.4;
        }
        // a ladder up the east face from the water to the top
        let lx = x + 6.0;
        for yy in [762.4, 763.4] {
            m.cuboid(
                Paint::CraneYellow,
                Vec3::new(lx, yy - 0.04, WATER - 1.0),
                Vec3::new(lx + 0.18, yy + 0.04, CREST_Z + 0.9),
            );
        }
        let mut z = WATER - 0.7;
        while z < CREST_Z + 0.6 {
            m.cuboid(Paint::CraneYellow, Vec3::new(lx + 0.06, 762.4, z), Vec3::new(lx + 0.12, 763.4, z + 0.05));
            z += 0.3;
        }
        // a name band round the top of the shaft
        for (a, b) in [
            (Vec3::new(x - 6.04, y0 - 0.04, CREST_Z - 1.0), Vec3::new(x + 6.04, y0, CREST_Z - 0.6)),
            (Vec3::new(x - 6.04, y1, CREST_Z - 1.0), Vec3::new(x + 6.04, y1 + 0.04, CREST_Z - 0.6)),
        ] {
            m.cuboid(Paint::SignTeal, a, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipping_keeps_the_part_between() {
        let sq =
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 4.0), Vec3::new(0.0, 0.0, 4.0)];
        let band = clip(&sq, |q| q.z, 1.0, 3.0);
        assert!((area(&band) - 8.0).abs() < 1e-4);
        assert!(clip(&sq, |q| q.z, 5.0, 6.0).len() < 3);
    }

    #[test]
    fn the_dam_face_is_laid_in_pours() {
        let mut m = ArtMesh::default();
        let face = [
            Vec3::new(500.0, 737.0, 20.0),
            Vec3::new(590.0, 737.0, 20.0),
            Vec3::new(590.0, 737.0, 60.0),
            Vec3::new(500.0, 737.0, 60.0),
        ];
        super::face(&mut m, &face, Vec3::NEG_Y, false);
        // several paints (the pours, the streaks, the joints) and many cells
        assert!(m.parts.len() >= 3, "{:?}", m.parts.keys().collect::<Vec<_>>());
        assert!(m.triangles() > 100);
    }
}
