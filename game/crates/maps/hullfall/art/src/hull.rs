//! The wreck's hull sections dressed (MAP.md 5.1-5.6 and 14): the Tail, Hold Aft, Hold Fore and the Bow. Each solid is
//! still drawn in exactly its shape; the dressing lies on its faces or just inside its openings.
//!
//! - **Plating** ([`panels`]): each face of the hull plating is laid with plates a few centimetres proud, in courses
//!   (staggered like real plating), the seams between them showing the plate's own darker steel. Outside, the lower
//!   course is the hull slate, then hull white with the hauler's orange band and its registry; plates go to soot and
//!   scorch toward the impact end of the scar, round the broken ends and round every breach.
//! - **Openings** ([`holes`]): the gaps between a wall's pieces are found again from the pieces themselves. A breach
//!   gets torn plate teeth (some bent outward), hanging cables and the frames' broken stubs; a door gets a frame with
//!   hazard jambs and a red beacon; a window a frame, mullions and glass.
//! - **Inside**: frames (ribs) every 3 m, pipe runs and cable trays, red emergency strips at foot height, wall lamps,
//!   locker banks; deck plating seams, hazard edges where a deck ends over a drop, joists under the galleries; cargo
//!   pods as containers or lashed crates; engine casings, pipe banks and cell racks; open steel stairs.

use super::dress::{Face, bake, box_of, cable, h3, plate, same_frame, text};
use crate::harbour::Paint;
use crate::harbour::kit::{Detail, Local, container};
use crate::harbour::mesh::{ArtMesh, hash01, to_design};
use bevy::math::Vec3;
use std::collections::BTreeMap;
use vetf_map_hullfall::bow;
use vetf_map_hullfall::geom::{Frame, Rise, Shape};
use vetf_map_hullfall::hulls::{AFT_S, FORE_S, Section, TAIL_S};
use vetf_map_hullfall::kit::{Piece, Role};

/// The plating's courses: plates `PU` long and `PV` high, seams `SEAM` wide, `PROUD` off the face.
pub const PU: f32 = 3.0;
pub const PV: f32 = 2.4;
pub const SEAM: f32 = 0.1;
pub const PROUD: f32 = 0.037;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Tail,
    Hold,
    Bow,
}

/// One hull section, in its own frame: x along it from its aft end, y across (south-east +), z up.
#[derive(Debug, Clone)]
pub struct Sec {
    /// The registry painted on its flanks.
    pub mark: &'static str,
    pub kind: Kind,
    pub frame: Frame,
    pub len: f32,
    pub half_w: f32,
    /// The walls' foot and top.
    pub z_lo: f32,
    pub z_hi: f32,
    /// The scar's s at x = 0 (the scorch grows toward the scar's first touch).
    pub s0: f32,
    /// The decks' tops (red strips, lamps and pipes are hung from each).
    pub floors: Vec<f32>,
    /// Which ends broke away (aft, fore): they are scorched and torn.
    pub broken: (bool, bool),
}

impl Sec {
    fn of(s: &Section, kind: Kind, mark: &'static str, rim: f32, floors: &[f32], broken: (bool, bool)) -> Sec {
        Sec {
            mark,
            kind,
            frame: s.frame(),
            len: s.len,
            half_w: s.half_w,
            z_lo: 0.0,
            z_hi: rim,
            s0: s.s0,
            floors: floors.to_vec(),
            broken,
        }
    }

    fn centre(&self) -> Vec3 {
        Vec3::new(self.len * 0.5, 0.0, (self.z_lo + self.z_hi) * 0.5)
    }

    /// How burnt the plating is at local point `p` (0 clean .. about 1.5), before the noise.
    fn burn(&self, p: Vec3) -> f32 {
        let impact = (1.0 - (self.s0 + p.x) / 640.0).clamp(0.0, 1.0);
        let aft = if self.broken.0 { (-p.x / 12.0).exp() } else { 0.0 };
        let fore = if self.broken.1 { (-(self.len - p.x) / 12.0).exp() } else { 0.0 };
        let low = 1.0 - ((p.z - self.z_lo) / (self.z_hi - self.z_lo)).clamp(0.0, 1.0);
        0.6 * impact + 0.55 * aft.max(fore) + 0.25 * low
    }
}

/// The three static sections.
pub fn sections() -> [Sec; 3] {
    [
        Sec::of(&TAIL_S, Kind::Tail, "HV-07", TAIL_S.top, &[0.0, 7.0, 14.0, 21.0], (false, true)),
        Sec::of(&AFT_S, Kind::Hold, "H2", AFT_S.top + 0.1, &[0.0, 6.0, 11.0, 17.0], (true, true)),
        Sec::of(&FORE_S, Kind::Hold, "H3", FORE_S.top + 0.1, &[0.0, 6.0, 10.0, 14.0], (true, true)),
    ]
}

/// The Bow, in its own frame.
pub fn bow_sec() -> Sec {
    Sec {
        mark: "HV-07",
        kind: Kind::Bow,
        frame: Frame::WORLD,
        len: bow::LEN,
        half_w: bow::HALF_W,
        z_lo: bow::KEEL_WALK,
        z_hi: bow::HEIGHT,
        s0: 559.0,
        floors: vec![bow::KEEL_WALK, bow::CREW_DECK, bow::BRIDGE_DECK],
        broken: (true, false),
    }
}

/// Which section a piece belongs to (by its frame).
pub fn section_of<'a>(secs: &'a [Sec], p: &Piece) -> Option<&'a Sec> {
    secs.iter().find(|s| same_frame(&s.frame, &p.frame))
}

/// A plate's paint: slate low on the outside, hull white above, soot and scorch where it burnt. `cell` is the plate's
/// place in its course (steady across the pieces of a wall), `near` how close it is to a breach (0..1).
fn tone(sec: &Sec, f: &Face, outer: bool, p: Vec3, cell: (i32, i32), near: f32) -> Paint {
    let slate = f.k != 2 && p.z < sec.z_lo + PV - 0.05;
    let base = if slate { Paint::HullBlue } else { Paint::CabWhite };
    let n = h3(cell.0 as f32 * 1.7 + f.k as f32 * 31.0, cell.1 as f32 * 2.3 + f.sign * 7.0 + p.y * 0.01, 41);
    let mut k = sec.burn(p) + 0.5 * near + (n - 0.5) * 0.6;
    if !outer {
        k -= 0.3;
    }
    if k > 1.05 {
        Paint::HullScorch
    } else if k > 0.78 {
        Paint::HullSoot
    } else {
        base
    }
}

/// The segments of `a0..a1` cut at a grid of `pitch` from `origin`: (start, end, its cell, start on a grid line, end
/// on a grid line).
fn courses(a0: f32, a1: f32, origin: f32, pitch: f32) -> Vec<(f32, f32, i32, bool, bool)> {
    let mut out = Vec::new();
    if a1 - a0 < 1e-3 {
        return out;
    }
    let n0 = ((a0 - origin) / pitch).floor() as i32;
    let n1 = ((a1 - origin) / pitch).ceil() as i32;
    for n in n0..n1 {
        let (c0, c1) = (origin + n as f32 * pitch, origin + (n + 1) as f32 * pitch);
        let (s, e) = (c0.max(a0), c1.min(a1));
        if e - s > 0.02 {
            out.push((s, e, n, c0 >= a0 - 1e-4, c1 <= a1 + 1e-4));
        }
    }
    out
}

/// Plates over face `f` (its whole extent), in courses from `v_origin`.
fn panels(w: &mut ArtMesh, sec: &Sec, f: &Face, breaches: &[Rect]) {
    let (pu, pv) = if f.k == 2 { (PU, PU) } else { (PU, PV) };
    let v_origin = if f.k == 2 { -sec.half_w } else { sec.z_lo };
    let half = SEAM * 0.5;
    // the plates on a wall's top stand a little lower than the walls' (no frame or rib top shares their plane)
    let proud = if f.k == 2 { PROUD * 0.8 } else { PROUD };
    // the tone's side by where the face looks (not by which wall it belongs to: two pieces sharing a face agree)
    let outer = (f.plane - sec.centre()[f.k]) * f.sign > 0.5;
    for (va, vb, row, ga, gb) in courses(f.v0, f.v1, v_origin, pv) {
        let stagger = if row.rem_euclid(2) == 1 { pu * 0.5 } else { 0.0 };
        let (va, vb) = (if ga { va + half } else { va }, if gb { vb - half } else { vb });
        for (ua, ub, col, ha, hb) in courses(f.u0, f.u1, stagger, pu) {
            let (ua2, ub2) = (if ha { ua + half } else { ua }, if hb { ub - half } else { ub });
            if ub2 - ua2 < 0.02 || vb - va < 0.02 {
                continue;
            }
            // the plate's own middle (not the clipped piece's), so a plate split by a piece's edge is one paint
            let (uc, vc) = (stagger + (col as f32 + 0.5) * pu, v_origin + (row as f32 + 0.5) * pv);
            let near = breaches.iter().map(|r| r.near(uc, vc)).fold(0.0, f32::max);
            let paint = tone(sec, f, outer, f.p(uc, vc, 0.0), (col, row), near);
            f.plate(w, paint, ua2, va, ub2, vb, proud);
        }
    }
}

/// A rectangle in a wall's (u, v).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub u0: f32,
    pub u1: f32,
    pub v0: f32,
    pub v1: f32,
}

impl Rect {
    pub fn w(&self) -> f32 {
        self.u1 - self.u0
    }
    pub fn h(&self) -> f32 {
        self.v1 - self.v0
    }
    fn contains(&self, u: f32, v: f32) -> bool {
        u > self.u0 && u < self.u1 && v > self.v0 && v < self.v1
    }
    /// 1 at the rectangle, falling to 0 three metres out.
    fn near(&self, u: f32, v: f32) -> f32 {
        let du = (self.u0 - u).max(u - self.u1).max(0.0);
        let dv = (self.v0 - v).max(v - self.v1).max(0.0);
        (1.0 - (du * du + dv * dv).sqrt() / 3.0).clamp(0.0, 1.0)
    }
}

/// The gaps among a wall's pieces (their rectangles in the wall's (u, v)): the uncovered cells of the grid their
/// edges make, joined into rectangles. A gap open to the top of a standing wall is sky, not a hole; slivers under a
/// metre are where two walls meet.
pub(crate) fn gaps(rects: &[Rect], vertical: bool) -> Vec<Rect> {
    let mut us: Vec<f32> = rects.iter().flat_map(|r| [r.u0, r.u1]).collect();
    let mut vs: Vec<f32> = rects.iter().flat_map(|r| [r.v0, r.v1]).collect();
    for x in [&mut us, &mut vs] {
        x.sort_by(f32::total_cmp);
        x.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    }
    let (nu, nv) = (us.len().saturating_sub(1), vs.len().saturating_sub(1));
    if nu == 0 || nv == 0 {
        return vec![];
    }
    let open: Vec<bool> = (0..nu * nv)
        .map(|c| {
            let (i, j) = (c % nu, c / nu);
            let (u, v) = ((us[i] + us[i + 1]) * 0.5, (vs[j] + vs[j + 1]) * 0.5);
            !rects.iter().any(|r| r.contains(u, v))
        })
        .collect();
    let mut seen = vec![false; nu * nv];
    let mut out = Vec::new();
    for start in 0..nu * nv {
        if !open[start] || seen[start] {
            continue;
        }
        let (mut i0, mut i1, mut j0, mut j1) = (usize::MAX, 0, usize::MAX, 0);
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(c) = stack.pop() {
            let (i, j) = (c % nu, c / nu);
            (i0, i1, j0, j1) = (i0.min(i), i1.max(i), j0.min(j), j1.max(j));
            let mut next = Vec::new();
            if i > 0 {
                next.push(c - 1);
            }
            if i + 1 < nu {
                next.push(c + 1);
            }
            if j > 0 {
                next.push(c - nu);
            }
            if j + 1 < nv {
                next.push(c + nu);
            }
            for n in next {
                if open[n] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        if vertical && j1 + 1 == nv {
            continue;
        }
        let r = Rect { u0: us[i0], u1: us[i1 + 1], v0: vs[j0], v1: vs[j1 + 1] };
        if r.w() < 1.0 || r.h() < 1.0 {
            continue;
        }
        out.push(r);
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opening {
    Door,
    Window,
    Breach,
    /// A stair's or ladder's hole in a roof: an edge stripe only.
    Small,
}

/// What an opening is: on a wall, a door if it starts at a deck and is narrow, a window if it starts above one and
/// is low; a breach otherwise. In a roof, a breach if it is big.
fn opening_kind(sec: &Sec, r: &Rect, vertical: bool) -> Opening {
    if !vertical {
        return if r.w().min(r.h()) >= 5.0 { Opening::Breach } else { Opening::Small };
    }
    let at_floor = sec.floors.iter().any(|f| (r.v0 - f).abs() < 0.35) || (r.v0 - sec.z_lo).abs() < 0.35;
    if at_floor && r.w() <= 4.6 && r.h() <= 6.0 {
        Opening::Door
    } else if !at_floor && r.h() <= 3.6 {
        Opening::Window
    } else {
        Opening::Breach
    }
}

/// How a wall is dressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Hull,
    Bulkhead,
}

/// One wall: pieces of one role in one section, thin along the same axis at the same place.
struct Wall<'a> {
    style: Style,
    k: usize,
    /// The plate's faces along k (low, high).
    t: (f32, f32),
    pieces: Vec<(&'a Piece, Vec3, Vec3)>,
}

impl Wall<'_> {
    fn face(&self, sign: f32, r: &Rect) -> Face {
        let (u, v) = match self.k {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let plane = if sign > 0.0 { self.t.1 } else { self.t.0 };
        Face { k: self.k, sign, plane, u, v, u0: r.u0, u1: r.u1, v0: r.v0, v1: r.v1 }
    }

    fn rect(&self, lo: Vec3, hi: Vec3) -> Rect {
        let f = Face::of(lo, hi, self.k, 1.0);
        Rect { u0: f.u0, u1: f.u1, v0: f.v0, v1: f.v1 }
    }

    /// Which way is out of the hull (+1 or -1 along k), or 0 for an inner wall.
    fn out(&self, sec: &Sec) -> f32 {
        if self.style == Style::Bulkhead {
            return 0.0;
        }
        let c = (self.t.0 + self.t.1) * 0.5 - sec.centre()[self.k];
        if c.abs() < 0.5 { 0.0 } else { c.signum() }
    }
}

/// The thin axis of a box (its plating's normal), if it has one.
pub(crate) fn thin_axis(lo: Vec3, hi: Vec3) -> Option<usize> {
    let s = hi - lo;
    let k = s.min_position();
    let others = [s[(k + 1) % 3], s[(k + 2) % 3]];
    (s[k] <= 0.75 && others.iter().all(|&o| o > 1.5)).then_some(k)
}

/// Dresses a section: every piece of it drawn and dressed. Returns the art in pieces, each with a point to file it
/// under (design frame), the art itself in the design frame.
pub fn section(sec: &Sec, pieces: &[&Piece]) -> Vec<(Vec3, ArtMesh)> {
    let mut out = Vec::new();
    // the walls: Hull and Bulkhead boxes grouped by their thin axis and place
    let mut walls: BTreeMap<(u8, usize, i32, i32), Wall> = BTreeMap::new();
    for p in pieces {
        let Some((lo, hi)) = box_of(&p.shape) else { continue };
        let style = match p.role {
            Role::Hull => Style::Hull,
            Role::Bulkhead => Style::Bulkhead,
            _ => continue,
        };
        let Some(k) = thin_axis(lo, hi) else { continue };
        let key = (style as u8, k, (lo[k] * 100.0).round() as i32, (hi[k] * 100.0).round() as i32);
        walls
            .entry(key)
            .or_insert_with(|| Wall { style, k, t: (lo[k], hi[k]), pieces: vec![] })
            .pieces
            .push((p, lo, hi));
    }
    let mut walled = std::collections::HashSet::new();
    for wall in walls.values() {
        let mut w = ArtMesh::default();
        let rects: Vec<Rect> = wall.pieces.iter().map(|(_, lo, hi)| wall.rect(*lo, *hi)).collect();
        let vertical = wall.k != 2;
        let holes = gaps(&rects, vertical);
        let breaches: Vec<Rect> =
            holes.iter().copied().filter(|r| opening_kind(sec, r, vertical) == Opening::Breach).collect();
        let out_sign = wall.out(sec);
        for ((p, lo, hi), r) in wall.pieces.iter().zip(&rects) {
            walled.insert(*p as *const Piece);
            let base = if wall.style == Style::Hull { Paint::HullSeam } else { Paint::HullBlue };
            w.cuboid(base, *lo, *hi);
            for sign in [-1.0, 1.0] {
                let f = wall.face(sign, r);
                match wall.style {
                    Style::Hull => {
                        let outer = out_sign != 0.0 && sign == out_sign;
                        panels(&mut w, sec, &f, &breaches);
                        if outer {
                            outside(&mut w, sec, &f);
                        } else {
                            inside(&mut w, sec, &f, &holes);
                        }
                    }
                    Style::Bulkhead => bulkhead(&mut w, sec, &f),
                }
            }
        }
        for h in &holes {
            opening(&mut w, sec, wall, h, opening_kind(sec, h, vertical));
        }
        let (lo, hi) = wall
            .pieces
            .iter()
            .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), (_, lo, hi)| (a.min(*lo), b.max(*hi)));
        let mut m = ArtMesh::default();
        bake(&mut m, w, &sec.frame);
        out.push((sec.frame.p((lo + hi) * 0.5), m));
    }
    // everything else, piece by piece
    let boxes: Vec<(Vec3, Vec3)> = pieces.iter().map(|p| p.shape.bounds()).collect();
    for p in pieces {
        if walled.contains(&(*p as *const Piece)) {
            continue;
        }
        let mut w = ArtMesh::default();
        piece(&mut w, sec, p, &boxes);
        let (lo, hi) = p.shape.bounds();
        let mut m = ArtMesh::default();
        bake(&mut m, w, &sec.frame);
        out.push((sec.frame.p((lo + hi) * 0.5), m));
    }
    out
}

/// The outside of a hull wall or roof: the orange band, the registry, portholes.
fn outside(w: &mut ArtMesh, sec: &Sec, f: &Face) {
    if f.k == 2 {
        return;
    }
    let side = f.k == 1;
    let h = sec.z_hi - sec.z_lo;
    // the hauler's orange band, a third of the way down from the top, with a slate pin stripe under it
    let zb = sec.z_lo + h * 0.62;
    if h > 8.0 {
        let (a, b) = (zb.max(f.v0), (zb + 1.2).min(f.v1));
        if b > a {
            f.bx(w, Paint::Funnel, f.u0 + 0.03, a, f.u1 - 0.03, b, 0.02, 0.08);
        }
        let (a, b) = ((zb - 0.5).max(f.v0), (zb - 0.3).min(f.v1));
        if b > a {
            f.bx(w, Paint::HullBlue, f.u0 + 0.05, a, f.u1 - 0.05, b, 0.02, 0.07);
        }
    }
    // the registry above the band, near the aft end of each flank (and on the Bow's nose)
    let right = (-f.n()).cross(Vec3::Z);
    let dir = if right.dot(f.du()) >= 0.0 { 1.0 } else { -1.0 };
    let px = if sec.kind == Kind::Hold { 0.7 } else { 0.55 };
    let tw = (sec.mark.chars().count() as f32 * 4.0 - 1.0) * px;
    if side && h > 8.0 {
        let start = if dir > 0.0 { 8.0 } else { 8.0 + tw };
        text(w, Paint::HullBlue, f, sec.mark, start, zb + 1.8, px, dir, 0.02, 0.07);
    } else if !side && sec.kind == Kind::Bow && f.sign > 0.0 {
        text(w, Paint::HullBlue, f, sec.mark, -dir * tw * 0.5, 8.6, 0.5, dir, 0.02, 0.07);
    }
    // portholes: a row over each deck of the Tail and the Bow, one under the rim of a hold
    let rows: Vec<f32> = match sec.kind {
        Kind::Hold => vec![sec.z_hi - 2.2],
        _ => sec.floors.iter().map(|z| z + 2.4).filter(|z| *z > sec.z_lo + 2.0).collect(),
    };
    let pitch = if sec.kind == Kind::Hold { 6.0 } else { 3.0 };
    for v in rows {
        if (v - (zb + 0.6)).abs() < 1.6 {
            continue;
        }
        let n0 = (f.u0 / pitch).ceil() as i32;
        let n1 = (f.u1 / pitch).floor() as i32;
        for n in n0..=n1 {
            let u = n as f32 * pitch + pitch * 0.5;
            if !f.covers(u, v, 0.8) {
                continue;
            }
            if sec.kind == Kind::Hold {
                // a square cargo vent
                f.bx(w, Paint::SteelDark, u - 0.5, v - 0.35, u + 0.5, v + 0.35, 0.02, 0.1);
                for k in 0..3 {
                    let vv = v - 0.22 + k as f32 * 0.22;
                    f.bx(w, Paint::Steel, u - 0.42, vv - 0.04, u + 0.42, vv + 0.04, 0.1, 0.13);
                }
            } else {
                f.disc(w, Paint::SteelDark, u, v, 0.45, 0.02, 0.1, 10);
                f.disc(w, Paint::Glass, u, v, 0.31, 0.02, 0.13, 10);
            }
        }
    }
    // a crew hatch on the Tail's and the Bow's flanks at their lowest deck
    if side && sec.kind != Kind::Hold {
        for u in [18.0, sec.len - 22.0] {
            let v = sec.z_lo + 0.3;
            if !f.covers(u, v + 1.2, 1.0) || f.v0 > v - 0.2 {
                continue;
            }
            f.bx(w, Paint::SteelDark, u - 0.8, v, u + 0.8, v + 2.4, 0.02, 0.09);
            f.bx(w, Paint::HullBlue, u - 0.65, v + 0.1, u + 0.65, v + 2.25, 0.09, 0.12);
            f.bx(w, Paint::Steel, u + 0.35, v + 1.0, u + 0.5, v + 1.3, 0.12, 0.2);
            for k in 0..4 {
                let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
                let a = u - 0.8 + k as f32 * 0.4;
                f.bx(w, paint, a, v + 2.4, a + 0.4, v + 2.62, 0.02, 0.09);
            }
        }
    }
}

/// The inside of a hull wall or roof: frames, pipes, trays, red strips, lamps and lockers.
fn inside(w: &mut ArtMesh, sec: &Sec, f: &Face, holes: &[Rect]) {
    // the frames: a web and a flange every 3 m
    let n0 = ((f.u0 - 1.5) / PU).ceil() as i32;
    let n1 = ((f.u1 - 1.5) / PU).floor() as i32;
    for n in n0..=n1 {
        let u = 1.5 + n as f32 * PU;
        if u - 0.2 < f.u0 || u + 0.2 > f.u1 {
            continue;
        }
        // (stopped short of the wall's ends, so their ends don't lie in the wall's cap)
        f.bx(w, Paint::Steel, u - 0.12, f.v0 + 0.031, u + 0.12, f.v1 - 0.031, 0.0, 0.24);
        f.bx(w, Paint::SteelDark, u - 0.22, f.v0 + 0.047, u + 0.22, f.v1 - 0.047, 0.24, 0.3);
    }
    if f.k == 2 {
        // a ceiling: a lamp between every third pair of frames
        let n0 = (f.u0 / 9.0).ceil() as i32;
        let n1 = (f.u1 / 9.0).floor() as i32;
        for n in n0..=n1 {
            for y in [-6.0, 6.0] {
                let u = n as f32 * 9.0;
                if f.covers(u, y, 1.0) {
                    f.bx(w, Paint::SteelDark, u - 0.8, y - 0.25, u + 0.8, y + 0.25, 0.0, 0.32);
                    f.bx(w, Paint::Lamp, u - 0.7, y - 0.17, u + 0.7, y + 0.17, 0.32, 0.36);
                }
            }
        }
        return;
    }
    let walls_long = f.k == 1;
    for &fl in &sec.floors {
        // the red strip at foot height
        let v = fl + 0.3;
        if v > f.v0 + 0.05 && v + 0.12 < f.v1 {
            f.bx(w, Paint::EmergencyRed, f.u0 + 0.043, v, f.u1 - 0.043, v + 0.12, 0.0, 0.074);
        }
        // two pipes and a cable tray along the long walls, brackets on the frames
        let (pa, pb, tray) = (fl + 3.5, fl + 3.85, fl + 3.0);
        if walls_long && pb + 0.2 < f.v1 && tray - 0.1 > f.v0 {
            let (u0, u1) = (f.u0 + 0.02, f.u1 - 0.02);
            w.prism(Paint::Steel, f.p(u0, pa, 0.5), f.p(u1, pa, 0.5), 0.13, 8);
            w.prism(Paint::SignTeal, f.p(u0, pb, 0.42), f.p(u1, pb, 0.42), 0.09, 8);
            f.bx(w, Paint::SteelDark, u0, tray - 0.05, u1, tray + 0.03, 0.3, 0.75);
            f.bx(w, Paint::SteelDark, u0, tray + 0.03, u1, tray + 0.12, 0.72, 0.75);
            for n in n0..=n1 {
                let u = 1.5 + n as f32 * PU;
                if u - 0.1 > f.u0 && u + 0.1 < f.u1 {
                    f.bx(w, Paint::SteelDark, u - 0.06, tray - 0.05, u + 0.06, pb + 0.12, 0.3, 0.66);
                }
            }
        }
        // wall lamps between the frames
        let lv = fl + 2.6;
        if lv + 0.4 < f.v1 && lv > f.v0 {
            let m0 = (f.u0 / 9.0).ceil() as i32;
            let m1 = (f.u1 / 9.0).floor() as i32;
            for m in m0..=m1 {
                let u = m as f32 * 9.0;
                if !f.covers(u, lv, 0.6) || holes.iter().any(|h| h.near(u, lv) > 0.6) {
                    continue;
                }
                f.bx(w, Paint::SteelDark, u - 0.45, lv - 0.12, u + 0.45, lv + 0.22, 0.0, 0.3);
                f.bx(w, Paint::Lamp, u - 0.38, lv - 0.06, u + 0.38, lv + 0.04, 0.3, 0.33);
            }
        }
    }
    // locker banks on the holds' and the Tail's lowest deck
    if walls_long && sec.kind != Kind::Bow {
        for u in [22.0, 50.0, 64.0] {
            let v = sec.floors[0];
            if !f.covers(u + 1.8, v + 1.0, 0.0) || f.u1 < u + 3.6 || f.u0 > u || f.v0 > v + 0.05 {
                continue;
            }
            for i in 0..6 {
                let a = u + i as f32 * 0.6;
                f.bx(w, Paint::HullBlue, a + 0.02, v, a + 0.58, v + 2.0, 0.3, 0.72);
                for k in 0..3 {
                    let vv = v + 1.55 + k as f32 * 0.1;
                    f.bx(w, Paint::SteelDark, a + 0.15, vv, a + 0.45, vv + 0.04, 0.72, 0.74);
                }
                f.bx(w, Paint::Steel, a + 0.46, v + 0.9, a + 0.52, v + 1.2, 0.72, 0.78);
            }
            f.bx(w, Paint::SteelDark, u, v + 2.0, u + 3.6, v + 2.1, 0.28, 0.76);
        }
    }
}

/// A bulkhead's face: stiffeners, the red strip.
fn bulkhead(w: &mut ArtMesh, sec: &Sec, f: &Face) {
    let n0 = (f.u0 / 1.5).ceil() as i32;
    let n1 = (f.u1 / 1.5).floor() as i32;
    for n in n0..=n1 {
        let u = n as f32 * 1.5;
        if u - 0.1 > f.u0 && u + 0.1 < f.u1 {
            f.bx(w, Paint::SteelDark, u - 0.05, f.v0, u + 0.05, f.v1, 0.0, 0.08);
        }
    }
    for &fl in &sec.floors {
        let v = fl + 0.3;
        if v > f.v0 + 0.05 && v + 0.12 < f.v1 {
            f.bx(w, Paint::EmergencyRed, f.u0 + 0.043, v, f.u1 - 0.043, v + 0.12, 0.0, 0.093);
        }
    }
}

/// An opening's dressing.
fn opening(w: &mut ArtMesh, sec: &Sec, wall: &Wall, r: &Rect, kind: Opening) {
    let mid = Face { plane: (wall.t.0 + wall.t.1) * 0.5, ..wall.face(1.0, r) };
    let half = (wall.t.1 - wall.t.0) * 0.5;
    let salt = (r.u0 * 13.0 + r.v0 * 7.0 + wall.k as f32) as u32;
    match kind {
        Opening::Door => {
            for sign in [-1.0, 1.0] {
                let f = wall.face(sign, r);
                let e = 0.22;
                f.bx(w, Paint::SteelDark, r.u0 - e, r.v0, r.u0, r.v1 + e, 0.02, 0.12);
                f.bx(w, Paint::SteelDark, r.u1, r.v0, r.u1 + e, r.v1 + e, 0.02, 0.12);
                f.bx(w, Paint::SteelDark, r.u0, r.v1, r.u1, r.v1 + e, 0.02, 0.12);
                // hazard jambs
                let n = ((r.h() / 0.36).floor() as i32).max(1);
                for i in 0..n {
                    let paint = if i % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
                    let v = r.v0 + i as f32 * 0.36;
                    for (a, b) in [(r.u0 - e + 0.04, r.u0 - 0.04), (r.u1 + 0.04, r.u1 + e - 0.04)] {
                        f.bx(w, paint, a, v, b, (v + 0.36).min(r.v1), 0.12, 0.14);
                    }
                }
                // a red beacon over it
                let (uc, vb) = ((r.u0 + r.u1) * 0.5, r.v1 + e + 0.25);
                if vb + 0.3 < f.v1.max(sec.z_hi) {
                    f.disc(w, Paint::SteelDark, uc, vb, 0.2, 0.02, 0.14, 8);
                    w.frustum(Paint::EmergencyRed, f.p(uc, vb, 0.14), f.p(uc, vb, 0.36), 0.16, 0.06, 8);
                }
            }
        }
        Opening::Window => {
            for sign in [-1.0, 1.0] {
                let f = wall.face(sign, r);
                let e = 0.16;
                f.bx(w, Paint::WindowFrame, r.u0 - e, r.v0 - e, r.u0, r.v1 + e, 0.02, 0.1);
                f.bx(w, Paint::WindowFrame, r.u1, r.v0 - e, r.u1 + e, r.v1 + e, 0.02, 0.1);
                f.bx(w, Paint::WindowFrame, r.u0, r.v1, r.u1, r.v1 + e, 0.02, 0.1);
                f.bx(w, Paint::Steel, r.u0 - e, r.v0 - e - 0.1, r.u1 + e, r.v0, 0.02, 0.2);
            }
            // mullions and a pane of glass between each pair
            let n = (r.w() / 1.5).round().max(1.0) as i32;
            let step = r.w() / n as f32;
            for i in 1..n {
                let u = r.u0 + i as f32 * step;
                mid.bx(w, Paint::WindowFrame, u - 0.05, r.v0, u + 0.05, r.v1, -half * 0.6, half * 0.6);
            }
            for i in 0..n {
                let (a, b) = (r.u0 + i as f32 * step + 0.05, r.u0 + (i + 1) as f32 * step - 0.05);
                mid.bx(w, Paint::GlassClear, a, r.v0, b, r.v1, -0.01, 0.01);
            }
        }
        Opening::Breach => breach(w, sec, wall, r, &mid, half, salt),
        Opening::Small => {
            let f = wall.face(1.0, r);
            let e = 0.15;
            for (a, b, c, d) in [
                (r.u0 - e, r.v0 - e, r.u1 + e, r.v0),
                (r.u0 - e, r.v1, r.u1 + e, r.v1 + e),
                (r.u0 - e, r.v0, r.u0, r.v1),
                (r.u1, r.v0, r.u1 + e, r.v1),
            ] {
                f.bx(w, Paint::LineYellow, a, b, c, d, PROUD, PROUD + 0.01);
            }
        }
    }
}

/// A breach: torn teeth round it (a few bent out of the wall), cables hanging from its top edge, the frames' broken
/// stubs. Nothing hangs where a player walks through (teeth and cables stop 2.3 m over a walkable sill).
fn breach(w: &mut ArtMesh, sec: &Sec, wall: &Wall, r: &Rect, mid: &Face, half: f32, salt: u32) {
    let vertical = wall.k != 2;
    let sill = vertical && (sec.floors.iter().any(|f| (r.v0 - f).abs() < 0.35) || (r.v0 - sec.z_lo).abs() < 0.35);
    // the lowest a tooth's tip may reach
    let clear = if sill { r.v0 + 2.3 } else { r.v0 };
    let out = wall.out(sec);
    let out = if out == 0.0 { 1.0 } else { out };
    // (a few millimetres over a round share of the wall: a tooth's faces never lie where a thinner wall's do)
    let thick = (half * 0.35).max(0.05) + 0.0043;
    let paint_at = |u: f32, v: f32, i: u32| -> Paint {
        let n = h3(u * 0.7, v * 1.3, salt + i);
        if n < 0.45 {
            Paint::HullScorch
        } else if n < 0.8 {
            Paint::HullSoot
        } else {
            Paint::HullSeam
        }
    };
    // each edge: (start, end, fixed coordinate, inward direction, along u?)
    let mut edges: Vec<(f32, f32, f32, f32, bool)> = vec![(r.u0, r.u1, r.v1, -1.0, true)];
    if !sill || !vertical {
        edges.push((r.u0, r.u1, r.v0, 1.0, true));
    }
    edges.push((r.v0, r.v1, r.u0, 1.0, false));
    edges.push((r.v0, r.v1, r.u1, -1.0, false));
    let mut i = 0u32;
    for (e, (a0, a1, fixed, inward, along_u)) in edges.into_iter().enumerate() {
        let mut a = a0;
        while a < a1 - 0.3 {
            i += 1;
            let bw = 0.5 + 0.9 * h3(a, fixed, salt + 3 * i);
            let b = (a + bw).min(a1);
            let mut len = 0.35 + 1.1 * h3(a, fixed + 1.0, salt + 5 * i);
            let cap = if along_u { r.h() * 0.3 } else { r.w() * 0.2 };
            len = len.min(cap);
            let tip_a = a + (b - a) * (0.25 + 0.5 * h3(fixed, a, salt + 7 * i));
            let (pa, pb, pt) = if along_u {
                ((a, fixed), (b, fixed), (tip_a, fixed + inward * len))
            } else {
                ((fixed, a), (fixed, b), (fixed + inward * len, tip_a))
            };
            // no tooth over a walkway
            let low = pa.1.min(pb.1).min(pt.1);
            if vertical && low < clear && len > 0.0 {
                a = b;
                continue;
            }
            let bend = if h3(a, fixed, salt + 11 * i) < 0.35 { out * len * 0.7 } else { 0.0 };
            let pts = [mid.p(pa.0, pa.1, 0.0), mid.p(pb.0, pb.1, 0.0), mid.p(pt.0, pt.1, bend)];
            let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
            if n.length_squared() > 0.5 {
                // each tooth a little thicker or thinner than its neighbours, so overlapping ones never share a face
                // (and by its edge: the teeth of two edges overlap at the corner)
                let th = thick * (1.0 + 0.06 * (i % 5) as f32 + 0.017 * e as f32);
                plate(w, paint_at(a, fixed, i), &pts, n, -th, th);
            }
            a = b;
        }
    }
    if !vertical {
        return;
    }
    // cables from the top edge: some hang loose, some sag across
    let n = ((r.w() / 4.0).round() as i32).clamp(1, 5);
    for c in 0..n {
        let u = r.u0 + r.w() * (c as f32 + 0.3 + 0.4 * h3(c as f32, r.u0, salt + 21)) / n as f32;
        let top = mid.p(u, r.v1, -half * 0.3);
        let paint = [Paint::Rubber, Paint::HullBlue, Paint::Funnel][(c as usize + salt as usize) % 3];
        if c % 2 == 0 {
            let drop = (1.2 + 2.0 * h3(u, r.v1, salt + 23)).min(r.v1 - clear - 0.2);
            if drop > 0.4 {
                let end = mid.p(u + 0.6 * (h3(u, 1.0, salt) - 0.5), r.v1 - drop, -half * 0.3 + 0.4 * out);
                cable(w, paint, top, end, -0.15, 0.07, 4);
            }
        } else {
            let u2 = (u + 2.0 + 2.0 * h3(u, 2.0, salt)).min(r.u1 - 0.3);
            let droop = (0.8 + 1.4 * h3(u, 3.0, salt)).min(r.v1 - clear - 0.3);
            if droop > 0.3 && u2 > u + 0.5 {
                cable(w, paint, top, mid.p(u2, r.v1, -half * 0.3), droop, 0.06, 6);
            }
        }
    }
    // the frames' stubs, broken off where the plating tore
    if sec.kind != Kind::Bow || wall.k == 1 {
        let inner = Face { plane: if out > 0.0 { wall.t.0 } else { wall.t.1 }, sign: -out, ..*mid };
        let n0 = ((r.u0 - 1.5) / PU).ceil() as i32;
        let n1 = ((r.u1 - 1.5) / PU).floor() as i32;
        for k in n0..=n1 {
            let u = 1.5 + k as f32 * PU;
            if u - 0.25 < r.u0 || u + 0.25 > r.u1 {
                continue;
            }
            let len = (0.5 + 1.3 * h3(u, r.v1, salt + 31)).min(r.v1 - clear - 0.1);
            if len > 0.2 {
                inner.bx(w, Paint::Steel, u - 0.12, r.v1 - len, u + 0.12, r.v1 - 0.031, 0.0, 0.24);
                inner.bx(w, Paint::SteelDark, u - 0.22, r.v1 - len * 0.8, u + 0.22, r.v1 - 0.047, 0.24, 0.3);
            }
        }
    }
}

/// Every other piece of a section: decks, catwalks, frames over the spine, pods, machinery, stairs, bells.
fn piece(w: &mut ArtMesh, sec: &Sec, p: &Piece, boxes: &[(Vec3, Vec3)]) {
    match (p.role, p.shape) {
        (Role::Stair, Shape::Slab { lo, hi, rise, thick }) => stair(w, lo, hi, rise, thick),
        (Role::Deck | Role::Catwalk, Shape::Box { lo, hi }) => deck(w, sec, p.role, lo, hi, boxes),
        (Role::Rib, Shape::Box { lo, hi }) => {
            w.cuboid(Paint::Steel, Vec3::new(lo.x, lo.y, hi.z - 0.14), hi);
            w.cuboid(Paint::Steel, lo, Vec3::new(hi.x, hi.y, lo.z + 0.14));
            let c = (lo.x + hi.x) * 0.5;
            w.cuboid(Paint::SteelDark, Vec3::new(c - 0.1, lo.y, lo.z + 0.14), Vec3::new(c + 0.1, hi.y, hi.z - 0.14));
        }
        (Role::Pod, Shape::Box { lo, hi }) => pod(w, lo, hi),
        (Role::Machinery, Shape::Box { lo, hi }) => machine(w, sec, lo, hi),
        (Role::Bell, Shape::Box { lo, hi }) => bell(w, lo, hi),
        (Role::Pad, _) => {}
        _ => {
            if let (Role::Hull, Shape::Box { lo, hi }) = (p.role, p.shape) {
                // a hull piece too small to plate: a centimetre in from its box, so where it overlaps a plated wall
                // beside it no two faces share a plane
                w.cuboid(Paint::CabWhite, lo + Vec3::splat(0.01), hi - Vec3::splat(0.01));
            } else if let Some(paint) = super::kit::paint(p.role) {
                super::kit::draw(w, paint, &Frame::WORLD, &p.shape);
            }
        }
    }
}

/// An open steel stair in its slab (the harbour's), or the slab itself where it is too short to step.
fn stair(w: &mut ArtMesh, lo: Vec3, hi: Vec3, rise: Rise, thick: f32) {
    let r = match rise {
        Rise::PosX => Vec3::X,
        Rise::NegX => Vec3::NEG_X,
        Rise::PosY => Vec3::Y,
        Rise::NegY => Vec3::NEG_Y,
    };
    let mut m = ArtMesh::default();
    crate::harbour::kit::stair(&mut m, Vec3::new(lo.x, lo.y, lo.z + thick), hi, Some(r));
    weather(&mut m);
    w.append(&m);
}

/// A crash site's steelwork is not a harbour's: what the kit paints safety yellow (a stair's stringers, nosings and
/// rails) is rust and dark steel here, with the yellow left only in worn patches (DIRECTION_LOG 73).
fn weather(m: &mut ArtMesh) {
    let Some(yellow) = m.parts.remove(&Paint::CraneYellow) else { return };
    for t in yellow.indices.chunks(3) {
        let c: Vec<Vec3> = t.iter().map(|&i| to_design(Vec3::from_array(yellow.positions[i as usize]))).collect();
        let n = to_design(Vec3::from_array(yellow.normals[t[0] as usize]));
        let mid = (c[0] + c[1] + c[2]) / 3.0;
        // (by where the face is, in patches a metre or so across: the paint wore off in places, not face by face)
        let cell = (mid / 1.3).floor();
        let h = hash01(cell.x + 17.0 * cell.z, cell.y, 331);
        let paint = if h < 0.13 {
            Paint::CraneYellow
        } else if h < 0.55 {
            Paint::HullRust
        } else {
            Paint::SteelDark
        };
        m.poly(paint, &c, n);
    }
}

/// A deck or catwalk: the slab, plating seams on top, a hazard stripe and an edge channel where it ends over a drop,
/// joists under it when it is up in the air.
fn deck(w: &mut ArtMesh, sec: &Sec, role: Role, lo: Vec3, hi: Vec3, boxes: &[(Vec3, Vec3)]) {
    let body = if role == Role::Catwalk { Paint::Steel } else { Paint::Deck };
    w.cuboid(body, lo, hi);
    let top = Face::of(lo, hi, 2, 1.0);
    // seams on a 3 m grid (6 m across a catwalk's length)
    let pitch_x = if role == Role::Catwalk { 1.0 } else { 3.0 };
    let n0 = (lo.x / pitch_x).ceil() as i32;
    let n1 = (hi.x / pitch_x).floor() as i32;
    for n in n0..=n1 {
        let x = n as f32 * pitch_x;
        if x - 0.05 > lo.x && x + 0.05 < hi.x {
            top.bx(w, Paint::SteelDark, x - 0.025, lo.y, x + 0.025, hi.y, 0.0, 0.006);
        }
    }
    if role == Role::Deck {
        let m0 = (lo.y / 3.0).ceil() as i32;
        let m1 = (hi.y / 3.0).floor() as i32;
        for m in m0..=m1 {
            let y = m as f32 * 3.0 + 1.5;
            if y - 0.05 > lo.y && y + 0.05 < hi.y {
                top.bx(w, Paint::SteelDark, lo.x, y - 0.025, hi.x, y + 0.025, 0.0, 0.004);
            }
        }
    }
    // the open edges: sampled every metre just past the edge, under the top
    let z = hi.z - 0.05;
    let covered = |x: f32, y: f32| {
        boxes.iter().any(|(a, b)| {
            !(*a == lo && *b == hi)
                && x > a.x - 0.02
                && x < b.x + 0.02
                && y > a.y - 0.02
                && y < b.y + 0.02
                && z > a.z - 0.02
                && z < b.z + 0.3
        })
    };
    let e = 0.12;
    for (along_x, fixed, out) in [(true, lo.y, -1.0), (true, hi.y, 1.0), (false, lo.x, -1.0), (false, hi.x, 1.0)] {
        let (a0, a1) = if along_x { (lo.x, hi.x) } else { (lo.y, hi.y) };
        let n = ((a1 - a0) / 1.0).ceil().max(1.0) as usize;
        let mut run: Option<f32> = None;
        for i in 0..=n {
            let a = a0 + (a1 - a0) * (i as f32 + 0.5) / n as f32;
            let open = i < n && {
                let (x, y) = if along_x { (a, fixed + out * 0.1) } else { (fixed + out * 0.1, a) };
                !covered(x, y)
            };
            match (open, run) {
                (true, None) => run = Some(a0 + (a1 - a0) * i as f32 / n as f32),
                (false, Some(s)) => {
                    let end = a0 + (a1 - a0) * i as f32 / n as f32;
                    let (inner, outer) = (fixed - out * (e + 0.06), fixed - out * 0.06);
                    let (b0, b1) = (inner.min(outer), inner.max(outer));
                    if along_x {
                        top.bx(w, Paint::LineYellow, s, b0, end, b1, 0.0, 0.01);
                        let (c0, c1) = if out > 0.0 { (fixed, fixed + 0.04) } else { (fixed - 0.04, fixed) };
                        w.cuboid(Paint::SteelDark, Vec3::new(s, c0, lo.z - 0.05), Vec3::new(end, c1, hi.z + 0.08));
                    } else {
                        top.bx(w, Paint::LineYellow, b0, s, b1, end, 0.0, 0.01);
                        let (c0, c1) = if out > 0.0 { (fixed, fixed + 0.04) } else { (fixed - 0.04, fixed) };
                        w.cuboid(Paint::SteelDark, Vec3::new(c0, s, lo.z - 0.05), Vec3::new(c1, end, hi.z + 0.08));
                    }
                    run = None;
                }
                _ => {}
            }
        }
    }
    // joists under a deck up in the air (not the tank top or a deck on the ground)
    if lo.z > sec.z_lo + 1.0 {
        let along_x = hi.x - lo.x >= hi.y - lo.y;
        let (a0, a1) = if along_x { (lo.x, hi.x) } else { (lo.y, hi.y) };
        let pitch = 2.0;
        let n0 = (a0 / pitch).ceil() as i32;
        let n1 = (a1 / pitch).floor() as i32;
        for n in n0..=n1 {
            let a = n as f32 * pitch;
            if a - 0.08 < a0 || a + 0.08 > a1 {
                continue;
            }
            if along_x {
                w.cuboid(Paint::SteelDark, Vec3::new(a - 0.07, lo.y, lo.z - 0.24), Vec3::new(a + 0.07, hi.y, lo.z));
            } else {
                w.cuboid(Paint::SteelDark, Vec3::new(lo.x, a - 0.07, lo.z - 0.24), Vec3::new(hi.x, a + 0.07, lo.z));
            }
        }
    }
}

/// A cargo pod: a colony container, or crates lashed on a skid.
pub fn pod(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let r = h3(lo.x + hi.y, lo.y + hi.x, 61);
    let along_x = hi.x - lo.x >= hi.y - lo.y;
    if r < 0.35 {
        lashed_crates(w, lo, hi, along_x, r);
        return;
    }
    let colours = [3u8, 4, 7, 0, 2];
    let colour = colours[(r * 97.0) as usize % colours.len()];
    let mut l = Local::of(lo, hi, Some(along_x));
    l.flip = r > 0.7;
    container(w, &l, hi.z - lo.z, colour, Detail::Full);
}

/// Crates and drums lashed on a steel skid, filling the box.
pub fn lashed_crates(w: &mut ArtMesh, lo: Vec3, hi: Vec3, along_x: bool, r: f32) {
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, hi.z - lo.z);
    l.cuboid(w, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.22);
    // the end rails (clear of the loads, which start 6 cm in)
    l.cuboid(w, Paint::Funnel, 0.0, 0.0, 0.22, 0.05, wid, 0.3);
    l.cuboid(w, Paint::Funnel, len - 0.05, 0.0, 0.22, len, wid, 0.3);
    let n = (len / 1.9).round().max(1.0) as usize;
    let step = len / n as f32;
    for i in 0..n {
        let (s0, s1) = (i as f32 * step + 0.06, (i + 1) as f32 * step - 0.06);
        let top = h * (0.72 + 0.28 * h3(s0 + lo.x, r, 63));
        if h3(s0, lo.y, 67) < 0.25 {
            // a pallet of drums
            l.cuboid(w, Paint::Wood, s0, 0.1, 0.22, s1, wid - 0.1, 0.36);
            for (a, b) in [(0.3, 0.3), (0.3, 0.7), (0.7, 0.3), (0.7, 0.7)] {
                let c = l.p(s0 + (s1 - s0) * a, wid * b, 0.36);
                w.prism(Paint::Door, c, c + Vec3::Z * (top - 0.4).min(1.0), 0.28, 10);
            }
        } else {
            crate_box(w, &l, s0, 0.08, 0.22, s1, wid - 0.08, top);
        }
        // the strap over it
        let sm = (s0 + s1) * 0.5;
        l.cuboid(w, Paint::CraneYellow, sm - 0.05, 0.02, 0.22, sm + 0.05, 0.06, top + 0.02);
        l.cuboid(w, Paint::CraneYellow, sm - 0.05, wid - 0.06, 0.22, sm + 0.05, wid - 0.02, top + 0.02);
        l.cuboid(w, Paint::CraneYellow, sm - 0.05, 0.02, top, sm + 0.05, wid - 0.02, top + 0.03);
    }
}

/// A wooden crate with battens round its edges and middle.
pub fn crate_box(w: &mut ArtMesh, l: &Local, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32) {
    let e = 0.08;
    l.cuboid(w, Paint::Wood, s0 + 0.03, t0 + 0.03, z0, s1 - 0.03, t1 - 0.03, z1 - 0.02);
    for (sa, sb) in [(s0, s0 + e), (s1 - e, s1)] {
        for (ta, tb) in [(t0, t0 + e), (t1 - e, t1)] {
            l.cuboid(w, Paint::WoodDark, sa, ta, z0, sb, tb, z1);
        }
    }
    for (za, zb) in [(z1 - e, z1), ((z0 + z1) / 2.0 - e / 2.0, (z0 + z1) / 2.0 + e / 2.0)] {
        for (ta, tb) in [(t0, t0 + e), (t1 - e, t1)] {
            l.cuboid(w, Paint::WoodDark, s0 + e, ta, za, s1 - e, tb, zb);
        }
        for (sa, sb) in [(s0, s0 + e), (s1 - e, s1)] {
            l.cuboid(w, Paint::WoodDark, sa, t0 + e, za, sb, t1 - e, zb);
        }
    }
}

/// A machine in its box: a plinth, a casing with seams and grilles, pipes and a lit panel. What it is follows its
/// size: a long low bank of pipes, a tall cabinet, an engine casing.
pub fn machine(w: &mut ArtMesh, sec: &Sec, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    if sec.kind == Kind::Bow && lo.z >= bow::BRIDGE_DECK - 0.1 {
        console(w, lo, hi);
        return;
    }
    // the Bow's solid upper decks and lower machinery: big blocks seen from inside; dress their faces only
    if s.x.max(s.y) > 14.0 && s.z > 3.0 {
        block(w, sec, lo, hi);
        return;
    }
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    let r = h3(lo.x, lo.y + lo.z, 71);
    if h < 1.6 && len > 3.0 * wid {
        // a pipe bank: pipes along it on saddles
        l.cuboid(w, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.12);
        let n = ((wid / 0.5).floor() as usize).max(1);
        for i in 0..n {
            let t = wid * (i as f32 + 0.5) / n as f32;
            let rr = (wid / n as f32 * 0.42).min(h * 0.4);
            let paint = [Paint::Steel, Paint::SignTeal, Paint::Funnel][i % 3];
            w.prism(paint, l.p(0.05, t, h - rr - 0.05), l.p(len - 0.05, t, h - rr - 0.05), rr, 8);
        }
        let m = (len / 2.0).floor().max(1.0) as usize;
        for i in 0..=m {
            let s0 = (len * i as f32 / m as f32).clamp(0.0, len - 0.15);
            l.cuboid(w, Paint::SteelDark, s0, 0.0, 0.12, s0 + 0.15, wid, h * 0.55);
        }
        return;
    }
    // the plinth and the casing
    l.cuboid(w, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.2);
    let body = if r < 0.4 {
        Paint::Steel
    } else if r < 0.75 {
        Paint::HullBlue
    } else {
        Paint::Olive
    };
    l.cuboid(w, body, 0.06, 0.06, 0.2, len - 0.06, wid - 0.06, h - 0.08);
    l.cuboid(w, Paint::SteelDark, 0.0, 0.0, h - 0.12, len, wid, h);
    // hazard band round the foot
    let n = ((len / 0.5) as usize).max(1);
    for i in 0..n {
        if i % 2 == 0 {
            let s0 = len * i as f32 / n as f32;
            let s1 = len * (i + 1) as f32 / n as f32;
            l.cuboid(w, Paint::LineYellow, s0, -0.01, 0.2, s1, 0.0, 0.42);
            l.cuboid(w, Paint::LineYellow, s0, wid, 0.2, s1, wid + 0.01, 0.42);
        }
    }
    // panel seams and grilles down both long sides
    let m = ((len / 1.4).floor() as usize).max(1);
    for i in 0..m {
        let s0 = len * i as f32 / m as f32;
        let s1 = len * (i + 1) as f32 / m as f32;
        for (t0, t1) in [(0.0, 0.06), (wid - 0.06, wid)] {
            l.cuboid(w, Paint::SteelDark, s0, t0 - 0.02, 0.2, s0 + 0.05, t1 + 0.02, h - 0.12);
            if i % 2 == 1 && h > 1.4 {
                for k in 0..4 {
                    let z = h * 0.45 + k as f32 * 0.14;
                    l.cuboid(w, Paint::SteelDark, s0 + 0.25, t0 - 0.03, z, s1 - 0.25, t1 + 0.03, z + 0.05);
                }
            }
        }
    }
    // a control panel with lit buttons on one end, pipes over the top
    if h > 1.2 {
        let z = (h * 0.55).min(1.4);
        l.cuboid(w, Paint::SteelDark, -0.05, wid * 0.25, z, 0.06, wid * 0.75, z + 0.5);
        for k in 0..3 {
            let t = wid * (0.33 + 0.17 * k as f32);
            let paint = [Paint::Lamp, Paint::CoreGlow, Paint::EmergencyRed][k];
            l.cuboid(w, paint, -0.074, t - 0.05, z + 0.3, -0.05, t + 0.05, z + 0.38);
        }
        l.cuboid(w, Paint::Glass, -0.068, wid * 0.3, z + 0.06, -0.05, wid * 0.7, z + 0.24);
    }
    if len > 2.5 {
        for t in [wid * 0.3, wid * 0.7] {
            w.prism(Paint::Steel, l.p(0.3, t, h + 0.14), l.p(len - 0.3, t, h + 0.14), 0.12, 8);
            for s in [0.5, len - 0.5] {
                l.cuboid(w, Paint::SteelDark, s - 0.06, t - 0.1, h, s + 0.06, t + 0.1, h + 0.14);
            }
        }
    }
}

/// A big solid block seen from inside (the Bow's upper decks and lower machinery): its faces plated, a ceiling with
/// lamps under it, pipes and red strips along its sides.
fn block(w: &mut ArtMesh, sec: &Sec, lo: Vec3, hi: Vec3) {
    w.cuboid(Paint::HullSeam, lo, hi);
    for (k, sign) in [(0usize, -1.0), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0)] {
        if k == 2 && lo.z < sec.z_lo + 1.0 {
            continue;
        }
        let f = Face::of(lo, hi, k, sign);
        panels(w, sec, &f, &[]);
        if k == 2 {
            inside(w, sec, &f, &[]);
        } else if f.v1 - f.v0 > 1.2 {
            // red strip at its foot and a pipe along it
            f.bx(w, Paint::EmergencyRed, f.u0 + 0.043, f.v0 + 0.25, f.u1 - 0.043, f.v0 + 0.37, 0.0, 0.074);
            if f.v1 - f.v0 > 3.0 {
                let v = f.v1 - 0.5;
                w.prism(Paint::Steel, f.p(f.u0 + 0.02, v, 0.3), f.p(f.u1 - 0.02, v, 0.3), 0.12, 8);
            }
        }
    }
}

/// An engine bell's plate: dark steel, heat rings on its faces, scorched inside.
fn bell(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    w.cuboid(Paint::SteelDark, lo, hi);
    let Some(k) = (0..3).find(|&k| hi[k] - lo[k] <= 1.01) else { return };
    for sign in [-1.0, 1.0] {
        let f = Face::of(lo, hi, k, sign);
        // rings across its length (u is x on the sides and the top)
        let n0 = (f.u0 / 2.5).ceil() as i32;
        let n1 = (f.u1 / 2.5).floor() as i32;
        for n in n0..=n1 {
            let u = n as f32 * 2.5;
            if u - 0.2 > f.u0 && u + 0.2 < f.u1 {
                f.bx(w, Paint::Steel, u - 0.18, f.v0, u + 0.18, f.v1, 0.0, 0.08);
            }
        }
        // the end at the mouth glows with heat-scorch
        let mouth = f.u0;
        f.bx(w, Paint::HullScorch, mouth, f.v0, mouth + 3.0, f.v1, 0.0, 0.03);
    }
}

/// The bridge's consoles under its windows: a sloped desk of screens and lit keys on a dark cabinet.
fn console(w: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    let along_x = s.x >= s.y;
    let l = Local::of(lo, hi, Some(along_x));
    let (len, wid, h) = (l.len, l.wid, s.z);
    l.cuboid(w, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, h - 0.2);
    l.cuboid(w, Paint::Steel, 0.0, 0.0, h - 0.2, len, wid, h);
    let n = (len / 1.6).floor().max(1.0) as usize;
    for i in 0..n {
        let s0 = len * i as f32 / n as f32 + 0.15;
        let s1 = len * (i + 1) as f32 / n as f32 - 0.15;
        l.cuboid(w, Paint::Glass, s0, wid * 0.15, h, s1, wid * 0.55, h + 0.03);
        l.cuboid(w, Paint::CoreGlow, s0 + 0.1, wid * 0.2, h + 0.03, s1 - 0.1, wid * 0.5, h + 0.04);
        for k in 0..3 {
            let t = s0 + (s1 - s0) * (0.2 + 0.3 * k as f32);
            let paint = [Paint::Lamp, Paint::RelayTeal, Paint::EmergencyRed][(i + k) % 3];
            l.cuboid(w, paint, t - 0.06, wid * 0.68, h, t + 0.06, wid * 0.8, h + 0.05);
        }
    }
}
