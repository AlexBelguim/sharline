//! The hauler *Long Patience* as a designed ship (DIRECTION_LOG 76, design/maps/colony_wreck/SHIP.md): an art-only
//! mock of the whole ship before the fall and of its pieces as they will lie, for the user to approve before the
//! hulls' collision and insides are refitted to it. Nothing here is collision, and nothing here is shown in a raid:
//! the mock appears only in capture mode's `ship` state (`whole`, `pieces`).
//!
//! The ship is a skin lofted over cross-sections ([`rings`]): X runs from the nozzles' exit plane (0) to the nose
//! (540), y to starboard (the scar's south-east side as the pieces lie), z up from the holds' tank top. The sections
//! are sized so the skin wraps the insides that are built: the Tail's 44 x 32 m box, the holds' 30 m boxes, the Bow's
//! 32 x 20 m box.

use super::dress::{bake, h3, plate};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use vetf_map_hullfall::geom::Frame;
use vetf_map_hullfall::hulls::{AFT_S, FORE_S, Section, TAIL_S};
use vetf_map_hullfall::layout::{scar, scar_at, scar_floor};

/// One cross-section: the keel's half width and height, the half beam with the chine's and the shoulder's heights,
/// the top's half width and height.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub x: f32,
    pub kh: f32,
    pub zk: f32,
    pub bh: f32,
    pub zc: f32,
    pub zs: f32,
    pub th: f32,
    pub zt: f32,
}

const fn ring(x: f32, kh: f32, zk: f32, bh: f32, zc: f32, zs: f32, th: f32, zt: f32) -> Ring {
    Ring { x, kh, zk, bh, zc, zs, th, zt }
}

/// Where the ship's parts start and end along X (SHIP.md 3).
pub const NOZZLES: (f32, f32) = (0.0, 20.0);
pub const ENGINE: (f32, f32) = (20.0, 95.0);
pub const WAIST: (f32, f32) = (112.0, 165.0);
pub const HOLD_AFT: (f32, f32) = (185.0, 270.0);
pub const COUPLING: (f32, f32) = (270.0, 284.0);
pub const HOLD_FORE: (f32, f32) = (284.0, 369.0);
pub const NECK: (f32, f32) = (386.0, 422.0);
pub const FOREBODY: (f32, f32) = (432.0, 522.0);
pub const NOSE: f32 = 540.0;

/// The ship's cross-sections from stern to nose.
pub const RINGS: [Ring; 22] = [
    // the boat-tail round the bells, then the engine block
    ring(14.0, 10.0, -6.0, 23.0, -1.0, 23.0, 12.0, 29.5),
    ring(20.0, 12.0, -8.0, 25.5, -3.0, 26.5, 15.0, 33.5),
    ring(95.0, 12.0, -8.0, 25.5, -3.0, 26.5, 15.0, 33.5),
    // its fore shoulder, down to the waist's spine trunk (the tanks hang outside it)
    ring(112.0, 5.0, -5.0, 9.0, -1.0, 11.0, 5.0, 15.0),
    ring(165.0, 5.0, -5.0, 9.0, -1.0, 11.0, 5.0, 15.0),
    // Hold Aft: the widest and tallest of the midbody
    ring(185.0, 9.0, -4.5, 19.5, 0.5, 14.0, 11.5, 20.5),
    ring(270.0, 9.0, -4.5, 19.5, 0.5, 14.0, 11.5, 20.5),
    // the coupling ring between the holds, a little proud
    ring(270.5, 10.0, -5.0, 21.0, 0.5, 14.5, 12.5, 21.5),
    ring(283.5, 10.0, -5.0, 21.0, 0.5, 14.5, 12.5, 21.5),
    // Hold Fore: the same beam, the deck line three metres lower
    ring(284.0, 9.0, -4.5, 19.5, 0.5, 11.5, 11.5, 17.5),
    ring(369.0, 9.0, -4.5, 19.5, 0.5, 11.5, 11.5, 17.5),
    // the neck
    ring(386.0, 4.0, -4.0, 8.0, -1.0, 8.0, 4.5, 11.0),
    ring(422.0, 4.0, -4.0, 8.0, -1.0, 8.0, 4.5, 11.0),
    // the forebody, with the crew decks and the bridge
    ring(432.0, 9.0, -5.5, 19.5, -2.2, 14.5, 11.5, 20.5),
    ring(500.0, 9.0, -5.5, 19.5, -2.2, 14.5, 11.5, 20.5),
    ring(512.0, 8.0, -5.0, 17.4, -1.6, 14.5, 10.6, 20.5),
    // the bridge's brow: from here the top falls away as the windscreen and the prow
    ring(522.0, 6.5, -3.4, 14.5, -0.6, 14.2, 9.0, 20.5),
    ring(527.0, 5.6, -2.2, 12.4, 0.3, 12.4, 7.4, 17.3),
    ring(532.0, 4.6, -1.0, 10.0, 1.2, 10.4, 5.8, 14.0),
    ring(536.0, 3.6, 0.0, 7.6, 2.0, 8.4, 4.4, 11.4),
    ring(539.0, 2.6, 1.0, 5.2, 2.8, 7.0, 3.0, 9.4),
    ring(540.0, 1.6, 2.2, 3.2, 3.4, 6.2, 1.8, 8.2),
];

/// The cross-section at `x` (between two rings: a straight run).
pub fn ring_at(x: f32) -> Ring {
    let r = &RINGS;
    if x <= r[0].x {
        return Ring { x, ..r[0] };
    }
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        if x <= b.x {
            let k = (x - a.x) / (b.x - a.x).max(1e-4);
            let l = |p: f32, q: f32| p + (q - p) * k;
            return ring(
                x,
                l(a.kh, b.kh),
                l(a.zk, b.zk),
                l(a.bh, b.bh),
                l(a.zc, b.zc),
                l(a.zs, b.zs),
                l(a.th, b.th),
                l(a.zt, b.zt),
            );
        }
    }
    Ring { x, ..r[r.len() - 1] }
}

/// The points round each section the skin is lofted through.
pub const GIRTH: usize = 24;

/// A section's outline, (y, z) from the keel's starboard edge up the starboard side, over the top and down to port:
/// keel, a rounded bilge, the side, a rounded shoulder, the top. Twelve corners, each edge cut in two.
pub fn outline(r: &Ring) -> [Vec2; GIRTH] {
    let turn = |a: Vec2, b: Vec2, out: Vec2| (a + b) * 0.5 + out * 0.11 * (b - a).length();
    let (k, c, s, t) = (Vec2::new(r.kh, r.zk), Vec2::new(r.bh, r.zc), Vec2::new(r.bh, r.zs), Vec2::new(r.th, r.zt));
    let bilge = turn(k, c, Vec2::new(0.6, -0.8));
    let shoulder = turn(s, t, Vec2::new(0.6, 0.8));
    let m = |p: Vec2| Vec2::new(-p.x, p.y);
    let corners = [k, bilge, c, s, shoulder, t, m(t), m(shoulder), m(s), m(c), m(bilge), m(k)];
    std::array::from_fn(|i| {
        let (a, b) = (corners[i / 2], corners[(i / 2 + 1) % 12]);
        if i % 2 == 0 { a } else { (a + b) * 0.5 }
    })
}

/// A torn end: the skin is ripped back up to `depth` metres, raggedly, its edge plates peeled outward, and the bare
/// frames stand on beyond it.
#[derive(Debug, Clone, Copy)]
pub struct Tear {
    pub depth: f32,
    pub salt: u32,
}

/// A dent: the skin pushed in by `depth` round girth point `g` at `x` (a buckle where the piece struck or folded).
#[derive(Debug, Clone, Copy)]
pub struct Dent {
    pub x: f32,
    pub g: f32,
    pub len: f32,
    pub girth: f32,
    pub depth: f32,
}

/// How a run of skin is drawn.
#[derive(Debug, Clone, Default)]
pub struct Skin {
    /// The run's torn ends (aft, fore).
    pub torn: (Option<Tear>, Option<Tear>),
    pub dents: Vec<Dent>,
    /// 0 clean (the ship before the fall), 1 a wreck: soot, scorch and rust by the tears.
    pub wear: f32,
    /// Subtracted from X: a piece is drawn with x from its own aft end.
    pub x_off: f32,
    /// Runs of X where the top is open (a hold's hatch with its leaves gone): no top plating there, the dark of the
    /// hold below, a beam across at each seam.
    pub open_top: Vec<(f32, f32)>,
}

fn paint_of(edge: usize, wear: f32, burn: f32, x: f32, salt: u32) -> Paint {
    let base = match edge {
        0 | 1 | 9 | 10 | 11 => Paint::HullBlue,
        5 => Paint::HullSeam,
        _ => Paint::CabWhite,
    };
    let k = wear * (burn + (h3(x * 0.37, edge as f32 * 3.1, salt) - 0.5) * 0.7);
    if k > 0.8 {
        Paint::HullScorch
    } else if k > 0.42 {
        Paint::HullSoot
    } else {
        base
    }
}

/// Lofts the skin from `x0` to `x1` (ship X) into `m`.
pub fn skin(m: &mut ArtMesh, x0: f32, x1: f32, s: &Skin) {
    // the stations: the ends (pulled in behind a tear), every ring between, and a seam every 8.5 m
    let (a, b) = (x0 + s.torn.0.map_or(0.0, |t| t.depth), x1 - s.torn.1.map_or(0.0, |t| t.depth));
    let mut xs: Vec<f32> = vec![a, b];
    xs.extend(RINGS.iter().map(|r| r.x).filter(|&x| x > a + 0.2 && x < b - 0.2));
    let mut x = (a / 8.5).ceil() * 8.5;
    while x < b - 0.2 {
        if xs.iter().all(|&q| (q - x).abs() > 1.0) {
            xs.push(x);
        }
        x += 8.5;
    }
    xs.sort_by(|p, q| p.total_cmp(q));
    let point = |x: f32, g: usize| -> Vec3 {
        let r = ring_at(x);
        let o = outline(&r);
        let mid = Vec2::new(0.0, (r.zk + r.zt) * 0.5);
        let mut p = o[g];
        for d in &s.dents {
            let dg = ((g as f32 - d.g + 0.5 * GIRTH as f32).rem_euclid(GIRTH as f32) - 0.5 * GIRTH as f32) / d.girth;
            let k = (1.0 - ((x - d.x) / d.len).powi(2) - dg * dg).max(0.0);
            p -= (p - mid).normalize_or_zero() * d.depth * k;
        }
        Vec3::new(x - s.x_off, p.x, p.y)
    };
    let mut rows: Vec<(f32, Vec<Vec3>)> = xs.iter().map(|&x| (x, (0..GIRTH).map(|g| point(x, g)).collect())).collect();
    // the ragged rows beyond a tear: each girth point reaches a different way out, some plates peeled outward
    let ragged = |x_edge: f32, dir: f32, t: Tear| -> (f32, Vec<Vec3>) {
        let r = ring_at(x_edge);
        let mid = Vec3::new(0.0, 0.0, (r.zk + r.zt) * 0.5);
        let pts = (0..GIRTH)
            .map(|g| {
                let tongue = h3((g / 3) as f32, 1.7, t.salt) * 0.55 + h3(g as f32, 4.1, t.salt) * 0.45;
                let p = point(x_edge, g) + Vec3::X * dir * t.depth * tongue;
                let out = (p - mid - Vec3::X * (p.x - mid.x)).normalize_or_zero();
                let peel = (h3(g as f32, 9.3, t.salt) - 0.55).max(0.0) * 5.0;
                p + out * peel + Vec3::X * dir * -peel * 0.5
            })
            .collect();
        (x_edge + dir * 0.01, pts)
    };
    if let Some(t) = s.torn.0 {
        rows.insert(0, ragged(a, -1.0, t));
    }
    if let Some(t) = s.torn.1 {
        rows.push(ragged(b, 1.0, t));
    }
    for w in rows.windows(2) {
        let ((xa, ra), (xb, rb)) = (&w[0], &w[1]);
        let xm = (xa + xb) * 0.5;
        let r = ring_at(xm);
        let mid = Vec3::new(xm - s.x_off, 0.0, (r.zk + r.zt) * 0.5);
        // how burnt: by the torn ends
        let near = |end: f32, t: Option<Tear>| t.map_or(0.0, |t| (1.0 - (xm - end).abs() / (t.depth + 14.0)).max(0.0));
        let burn = near(x0, s.torn.0).max(near(x1, s.torn.1)) * 1.3;
        for g in 0..GIRTH {
            let h = (g + 1) % GIRTH;
            if g / 2 == 5 && s.open_top.iter().any(|&(p, q)| xm > p && xm < q) {
                if g == 10 {
                    let well = [ra[10], ra[12], rb[12], rb[10]].map(|p| p - Vec3::Z * 7.0);
                    m.poly(Paint::HullScorch, &well, Vec3::Z);
                    for (a, b) in [(ra[10], rb[10]), (ra[12], rb[12])] {
                        m.poly(Paint::Deck, &[a, b, b - Vec3::Z * 7.0, a - Vec3::Z * 7.0], Vec3::Y * -a.y.signum());
                    }
                    m.bar(Paint::Steel, ra[10] - Vec3::Z * 0.5, ra[12] - Vec3::Z * 0.5, 0.9);
                }
                continue;
            }
            let paint = paint_of(g / 2, s.wear, burn, xm + g as f32, 7);
            for tri in [[ra[g], ra[h], rb[h]], [ra[g], rb[h], rb[g]]] {
                // the face's own normal, outward
                let out = (tri[0] + tri[1] + tri[2]) / 3.0 - mid;
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                m.poly(paint, &tri, if n.dot(Vec3::new(0.0, out.y, out.z)) < 0.0 { -n } else { n });
            }
        }
        // the hauler's orange band along both sides, and a seam at the station
        let band = |x: f32, k: f32, side: f32| {
            let r = ring_at(x);
            Vec3::new(x - s.x_off, side * (r.bh + 0.06), r.zc + (r.zs - r.zc) * k)
        };
        if s.wear * burn < 0.5 && (r.zs - r.zc) > 6.0 && s.dents.iter().all(|d| (d.x - xm).abs() > d.len) {
            for side in [-1.0, 1.0] {
                let q = [band(*xa, 0.62, side), band(*xb, 0.62, side), band(*xb, 0.76, side), band(*xa, 0.76, side)];
                m.poly(Paint::Funnel, &q, Vec3::Y * side);
            }
        }
    }
    // the frames standing bare beyond each tear, and the stringers running out to them
    for (end, dir, t) in [(x0, 1.0, s.torn.0), (x1, -1.0, s.torn.1)] {
        let Some(t) = t else { continue };
        let hoops = (t.depth / 4.25).floor() as usize + 1;
        for k in 0..hoops {
            let x = end + dir * (0.6 + 4.25 * k as f32);
            let r = ring_at(x);
            let o = outline(&r);
            let mid = Vec2::new(0.0, (r.zk + r.zt) * 0.5);
            for g in (0..GIRTH).step_by(2) {
                // some of a hoop's bays are gone
                if h3(g as f32, k as f32 * 5.0, t.salt + 3) < 0.22 * (hoops - k) as f32 {
                    continue;
                }
                let p = |g: usize| {
                    let q = mid + (o[g % GIRTH] - mid) * 0.965;
                    Vec3::new(x - s.x_off, q.x, q.y)
                };
                m.bar(if k == 0 { Paint::HullRust } else { Paint::Steel }, p(g), p(g + 2), 0.55);
            }
        }
        for g in (1..GIRTH).step_by(3) {
            let reach = t.depth * (0.35 + 0.65 * h3(g as f32, 2.2, t.salt + 5));
            let (xa, xb) = (end + dir * (t.depth + 1.0), end + dir * (t.depth - reach));
            let at = |x: f32, droop: f32| {
                let r = ring_at(x);
                let mid = Vec2::new(0.0, (r.zk + r.zt) * 0.5);
                let q = mid + (outline(&r)[g] - mid) * 0.95;
                Vec3::new(x - s.x_off, q.x, q.y - droop)
            };
            m.bar(Paint::Steel, at(xa, 0.0), at(xb, reach * 0.12 * h3(g as f32, 6.0, t.salt)), 0.35);
        }
        // the first whole bulkhead inside, in the dark
        let x = end + dir * (t.depth + 2.0);
        let r = ring_at(x);
        let mid = Vec2::new(0.0, (r.zk + r.zt) * 0.5);
        let pts: Vec<Vec3> = outline(&r)
            .iter()
            .map(|p| {
                let q = mid + (*p - mid) * 0.97;
                Vec3::new(x - s.x_off, q.x, q.y)
            })
            .collect();
        let c = pts.iter().copied().sum::<Vec3>() / GIRTH as f32;
        for g in 0..GIRTH {
            m.poly(Paint::HullScorch, &[c, pts[g], pts[(g + 1) % GIRTH]], Vec3::X * -dir);
        }
    }
}

/// A flared tube (an engine bell, a docking collar): open, its outside in `out` and its inside in `inside`.
fn tube(m: &mut ArtMesh, out: Paint, inside: Paint, c0: Vec3, r0: f32, c1: Vec3, r1: f32, sides: usize) {
    let axis = (c1 - c0).normalize_or(Vec3::X);
    let a = if axis.cross(Vec3::Z).length() < 1e-3 { Vec3::X } else { axis.cross(Vec3::Z).normalize() };
    let b = axis.cross(a);
    let at = |c: Vec3, r: f32, i: usize| {
        let th = TAU * i as f32 / sides as f32;
        c + (a * th.cos() + b * th.sin()) * r
    };
    for i in 0..sides {
        let q = [at(c0, r0, i), at(c0, r0, i + 1), at(c1, r1, i + 1), at(c1, r1, i)];
        let n = (q[0] + q[2]) * 0.5 - (c0 + c1) * 0.5;
        let n = n - axis * n.dot(axis);
        m.poly(out, &q, n);
        let inner: Vec<Vec3> = q.iter().map(|p| *p - n.normalize_or_zero() * 0.25).collect();
        m.poly(inside, &inner, -n);
    }
}

/// A ball of `r` round `c`, or the part of it above `cut` (-1: all of it; 0: a dome) along `up`: a tank.
fn ball(m: &mut ArtMesh, paint: Paint, inside: Paint, c: Vec3, r: f32, up: Vec3, cut: f32) {
    let up = up.normalize_or(Vec3::Z);
    let a =
        if up.cross(Vec3::X).length() < 0.1 { up.cross(Vec3::Y).normalize() } else { up.cross(Vec3::X).normalize() };
    let b = up.cross(a);
    let (rings, sides) = (7, 14);
    let lat0 = cut.clamp(-1.0, 1.0).asin();
    let at = |j: usize, i: usize| {
        let lat = lat0 + (0.5 * PI - lat0) * j as f32 / rings as f32;
        let th = TAU * i as f32 / sides as f32;
        c + (a * th.cos() + b * th.sin()) * r * lat.cos() + up * r * lat.sin()
    };
    for j in 0..rings {
        for i in 0..sides {
            let q = [at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)];
            let n = (q[0] + q[1] + q[2] + q[3]) * 0.25 - c;
            m.poly(paint, &q, n);
            if cut > -1.0 {
                let inner: Vec<Vec3> = q.iter().map(|p| c + (*p - c) * 0.96).collect();
                m.poly(inside, &inner, -n);
            }
        }
    }
}

/// A fin: a flat plate through `pts`, `thick` thick, a darker edge strip along its leading edge.
fn fin(m: &mut ArtMesh, pts: &[Vec3], thick: f32) {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or(Vec3::Y);
    plate(m, Paint::CabWhite, pts, n, -thick * 0.5, thick * 0.5);
    let lead = [pts[1], pts[2], pts[2] + (pts[3] - pts[2]) * 0.12, pts[1] + (pts[0] - pts[1]) * 0.12];
    plate(m, Paint::Funnel, &lead, n, -thick * 0.56, thick * 0.56);
}

/// The three engine bells at the stern.
fn bells(m: &mut ArtMesh, x_off: f32) {
    for y in [-14.0, 0.0, 14.0] {
        let c = |x: f32| Vec3::new(x - x_off, y, 3.5);
        tube(m, Paint::SteelDark, Paint::Soot, c(21.0), 3.0, c(0.0), 6.2, 16);
        tube(m, Paint::Steel, Paint::Soot, c(0.6), 6.35, c(0.0), 6.5, 16);
        // the throat's plug, deep inside
        let pts: Vec<Vec3> = (0..12)
            .map(|i| c(15.0) + Vec3::new(0.0, (TAU * i as f32 / 12.0).cos(), (TAU * i as f32 / 12.0).sin()) * 4.0)
            .collect();
        m.poly(Paint::HullScorch, &pts, -Vec3::X);
    }
}

/// The engine block's drive fins: the tall dorsal fin and the two side vanes. `snapped`: the dorsal fin's top is gone
/// and the starboard vane is crushed under the block (as the Tail lies).
fn engine_fins(m: &mut ArtMesh, x_off: f32, snapped: bool) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    if snapped {
        // the stump: the top third went at the first touch
        fin(m, &[p(30.0, 0.0, 33.2), p(74.0, 0.0, 33.2), p(64.0, 0.0, 42.5), p(31.0, 0.0, 39.0)], 1.6);
    } else {
        fin(m, &[p(30.0, 0.0, 33.2), p(74.0, 0.0, 33.2), p(52.0, 0.0, 55.0), p(26.0, 0.0, 55.0)], 1.6);
    }
    for side in [-1.0f32, 1.0] {
        if snapped && side > 0.0 {
            // the low side's vane: folded up against the flank
            fin(m, &[p(34.0, 25.6, 14.0), p(70.0, 25.6, 14.0), p(60.0, 28.0, 22.0), p(38.0, 27.4, 20.0)], 1.2);
            continue;
        }
        let y = |d: f32| side * (25.5 + d);
        fin(m, &[p(34.0, y(0.0), 14.0), p(72.0, y(0.0), 14.0), p(46.0, y(14.0), 10.5), p(30.0, y(14.0), 10.5)], 1.2);
    }
}

/// The forebody's two drive fins (canards). `port_gone`: the port one sheared off (it is the fin in the north-west
/// woods).
fn fore_fins(m: &mut ArtMesh, x_off: f32, port_gone: bool) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for side in [-1.0f32, 1.0] {
        let y = |d: f32| side * (19.5 + d);
        if port_gone && side < 0.0 {
            // the stub of its root
            fin(m, &[p(452.0, y(0.0), 9.0), p(470.0, y(0.0), 9.0), p(466.0, y(1.6), 8.7), p(455.0, y(1.0), 8.8)], 1.0);
            continue;
        }
        fin(m, &[p(452.0, y(0.0), 9.0), p(470.0, y(0.0), 9.0), p(459.0, y(10.0), 7.4), p(449.0, y(10.0), 7.4)], 1.0);
    }
}

/// The bridge: the windscreen band under the brow, the brow's house and the mast.
fn bridge(m: &mut ArtMesh, x_off: f32, wrecked: bool) {
    // glass along the falling top and its shoulders
    for (xa, xb) in [(522.6, 525.4), (525.8, 528.6)] {
        for g in [8usize, 9, 10, 11, 12, 13, 14] {
            if wrecked && h3(g as f32, xa, 77) < 0.35 {
                continue;
            }
            let at = |x: f32, g: usize| {
                let r = ring_at(x);
                let o = outline(&r);
                let mid = Vec2::new(0.0, (r.zk + r.zt) * 0.5);
                let q = o[g] + (o[g] - mid).normalize_or_zero() * 0.07;
                Vec3::new(x - x_off, q.x, q.y + 0.05)
            };
            let (a, b) = (g, g + 1);
            let k = |p: Vec3, q: Vec3| p + (q - p) * 0.08;
            let q =
                [k(at(xa, a), at(xa, b)), k(at(xa, b), at(xa, a)), k(at(xb, b), at(xb, a)), k(at(xb, a), at(xb, b))];
            let n = (q[1] - q[0]).cross(q[3] - q[0]);
            m.poly(Paint::Glass, &q, if n.z < 0.0 { -n } else { n });
        }
    }
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    m.cuboid(Paint::CabWhite, p(497.0, -7.5, 20.5), p(521.0, 7.5, 22.8));
    m.cuboid(Paint::Glass, p(514.0, -7.56, 21.2), p(520.0, 7.56, 22.2));
    m.cuboid(Paint::HullSeam, p(499.0, -3.0, 22.8), p(508.0, 3.0, 24.0));
    if !wrecked {
        m.bar(Paint::Steel, p(503.0, 0.0, 24.0), p(503.0, 0.0, 34.0), 0.5);
        m.bar(Paint::Steel, p(503.0, -3.5, 30.0), p(503.0, 3.5, 30.0), 0.3);
        tube(m, Paint::CabWhite, Paint::HullSeam, p(500.0, 4.0, 24.0), 0.6, p(499.0, 4.6, 26.4), 2.4, 12);
    }
}

/// A docking collar from `c` out along `dir`.
fn collar(m: &mut ArtMesh, c: Vec3, dir: Vec3, r: f32, len: f32) {
    tube(m, Paint::HullSeam, Paint::HullScorch, c, r, c + dir * len, r, 14);
    tube(m, Paint::Funnel, Paint::HullScorch, c + dir * (len - 0.7), r + 0.25, c + dir * len, r + 0.25, 14);
}

/// A hold's dorsal hatch: its coamings, and its doors (five leaves; `left` says which are still there).
fn hatch(m: &mut ArtMesh, x_off: f32, (xa, xb): (f32, f32), zt: f32, left: [bool; 5]) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for side in [-1.0f32, 1.0] {
        m.cuboid(Paint::Steel, p(xa + 2.0, side * 9.4 - 0.4, zt), p(xb - 2.0, side * 9.4 + 0.4, zt + 0.9));
    }
    let leaf = (xb - xa - 6.0) / 5.0;
    for (i, &there) in left.iter().enumerate() {
        if !there {
            continue;
        }
        let x = xa + 3.0 + leaf * i as f32;
        m.cuboid(
            if i % 2 == 0 { Paint::Deck } else { Paint::HullSeam },
            p(x + 0.3, -9.0, zt + 0.3),
            p(x + leaf - 0.3, 9.0, zt + 0.8),
        );
    }
}

/// A lift pod: a nacelle `len` long round `c` along `axis`, with its orange band and its intake's dark mouth.
fn lift_pod(m: &mut ArtMesh, c: Vec3, axis: Vec3, wear: bool) {
    let a = axis.normalize_or(Vec3::X);
    let body = if wear { Paint::HullSoot } else { Paint::CabWhite };
    m.frustum(Paint::HullBlue, c - a * 19.0, c - a * 11.0, 2.2, 4.6, 14);
    m.frustum(body, c - a * 11.0, c + a * 9.0, 4.6, 4.6, 14);
    m.frustum(Paint::Funnel, c - a * 2.0, c + a * 1.0, 4.72, 4.72, 14);
    m.frustum(body, c + a * 9.0, c + a * 17.0, 4.6, 3.4, 14);
    m.frustum(Paint::HullScorch, c + a * 17.0, c + a * 17.05, 3.0, 3.0, 14);
}

/// The outrigger from the coupling ring out to a lift pod, on `side`; `lift` bends it up (degrees).
fn outrigger(m: &mut ArtMesh, x_off: f32, side: f32, lift: f32, pod: bool, wear: bool) {
    let root = Vec3::new(277.0 - x_off, side * 20.6, 8.0);
    let (sn, cs) = lift.to_radians().sin_cos();
    let out = Vec3::new(0.0, side * cs, sn);
    let tip = root + out * 21.0;
    for dx in [-4.0, 4.0] {
        m.bar(Paint::HullSeam, root + Vec3::X * dx, tip + Vec3::X * dx * 0.6, 2.0);
    }
    m.bar(Paint::Steel, root + Vec3::X * 4.0, tip - Vec3::X * 2.4, 0.8);
    m.bar(Paint::Steel, root - Vec3::X * 4.0, tip + Vec3::X * 2.4, 0.8);
    if pod {
        lift_pod(m, tip + out * 4.0, Vec3::X, wear);
    }
}

/// The whole ship before the fall, in ship coordinates.
pub fn whole() -> ArtMesh {
    let mut m = ArtMesh::default();
    skin(&mut m, RINGS[0].x, NOSE, &Skin::default());
    let p = Vec3::new;
    // the stern's transom, round the bells, and the nose's cap
    for (x, dir) in [(RINGS[0].x, -1.0), (NOSE, 1.0)] {
        let r = ring_at(x);
        let pts: Vec<Vec3> = outline(&r).iter().map(|q| p(x, q.x, q.y)).collect();
        let c = pts.iter().copied().sum::<Vec3>() / GIRTH as f32;
        for g in 0..GIRTH {
            m.poly(
                if dir < 0.0 { Paint::SteelDark } else { Paint::HullBlue },
                &[c, pts[g], pts[(g + 1) % GIRTH]],
                Vec3::X * dir,
            );
        }
    }
    bells(&mut m, 0.0);
    engine_fins(&mut m, 0.0, false);
    fore_fins(&mut m, 0.0, false);
    bridge(&mut m, 0.0, false);
    // the keel, from the engine block to the forebody
    m.cuboid(Paint::HullBlue, p(60.0, -2.4, -9.2), p(470.0, 2.4, -4.0));
    // the waist: three pairs of tanks outside the spine trunk, in a cage of longerons
    waist(&mut m, 0.0, WAIST.0, WAIST.1, [true; 6]);
    // the holds' hatches, the gantry crane on its rails over them, the side cargo doors
    hatch(&mut m, 0.0, HOLD_AFT, 20.5, [true; 5]);
    hatch(&mut m, 0.0, HOLD_FORE, 17.5, [true; 5]);
    for side in [-1.0f32, 1.0] {
        m.cuboid(Paint::CraneYellow, p(214.0, side * 17.0 - 1.0, 14.0), p(218.0, side * 17.0 + 1.0, 28.0));
        for (xa, xb) in [(215.0, 222.0), (231.0, 238.0), (299.0, 304.0), (324.0, 329.0)] {
            let y = side * 19.56;
            m.poly(Paint::HullSeam, &[p(xa, y, 1.5), p(xb, y, 1.5), p(xb, y, 6.0), p(xa, y, 6.0)], Vec3::Y * side);
        }
    }
    m.cuboid(Paint::CraneYellow, p(214.0, -18.0, 26.0), p(218.0, 18.0, 28.4));
    m.cuboid(Paint::CraneYellow, p(218.0, -0.8, 26.4), p(258.0, 0.8, 27.8));
    // docking collars: port and starboard on the coupling ring and on the neck, one on the forebody's back
    for side in [-1.0f32, 1.0] {
        collar(&mut m, p(277.0, side * 20.6, 8.0), Vec3::Y * side, 3.6, 3.6);
        collar(&mut m, p(404.0, side * 7.8, 4.0), Vec3::Y * side, 2.6, 3.0);
        // the lifeboats in their bays along the neck
        for x in [390.0, 396.5, 411.0, 417.5] {
            m.cuboid(Paint::Funnel, p(x, side * 8.0 - 0.1, 1.2), p(x + 5.0, side * 10.4, 5.4));
        }
    }
    collar(&mut m, p(478.0, 0.0, 20.3), Vec3::Z, 3.2, 2.4);
    // the two lift pods on their outriggers at the coupling ring
    for side in [-1.0f32, 1.0] {
        outrigger(&mut m, 0.0, side, 0.0, true, false);
    }
    m
}

/// The waist's tanks and their cage between `xa` and `xb`; `there` says which of the six tanks (three a side) are
/// still in it.
fn waist(m: &mut ArtMesh, x_off: f32, xa: f32, xb: f32, there: [bool; 6]) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for (i, x) in [122.0f32, 138.5, 155.0].into_iter().enumerate() {
        for (j, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            if there[i * 2 + j] && x > xa && x < xb {
                ball(m, Paint::CabWhite, Paint::HullScorch, p(x, side * 15.4, 5.0), 6.4, Vec3::Z, -1.0);
                m.cuboid(Paint::Funnel, p(x - 0.5, side * 9.0, 4.4), p(x + 0.5, side * 10.2, 5.6));
            }
        }
    }
    for (y, z) in [(-21.0, -2.0), (21.0, -2.0), (-21.0, 12.0), (21.0, 12.0)] {
        m.bar(Paint::Steel, p(xa.max(100.0), y, z), p(xb.min(180.0), y, z), 0.7);
    }
    let mut x = 113.5;
    while x < xb.min(170.0) {
        if x > xa {
            for side in [-1.0f32, 1.0] {
                m.bar(Paint::Steel, p(x, side * 21.0, -2.0), p(x, side * 21.0, 12.0), 0.5);
                m.bar(Paint::Steel, p(x, side * 21.0, 12.0), p(x, side * 5.0, 14.6), 0.5);
                m.bar(Paint::Steel, p(x, side * 21.0, -2.0), p(x, side * 5.0, -4.6), 0.5);
            }
        }
        x += 16.5;
    }
}

/// A hull section's frame turned `yaw` degrees about its own middle (counter-clockwise seen from above) and pitched
/// `pitch` (its fore end down), with the roll it has.
pub fn lying(sec: &Section, yaw: f32, pitch: f32) -> Frame {
    scar()
        .at(Vec3::new(sec.s0 + sec.len * 0.5, sec.t_c, sec.z0))
        .turned(yaw)
        .pitched(pitch)
        .rolled(sec.roll)
        .at(Vec3::new(-sec.len * 0.5, 0.0, 0.0))
}

/// How each section is turned off the scar's line as it will lie (SHIP.md 5): (the Tail, Hold Aft, Hold Fore), yaw
/// and pitch in degrees. The Bow keeps its line: its pivot on the rim is the Settle's.
pub const ATTITUDES: [(f32, f32); 3] = [(-8.0, 0.0), (4.0, 0.0), (-6.0, 2.5)];

/// The pieces as they will lie, in the design frame. The four big ones are drawn round the insides that are built
/// (the same frames, turned by [`ATTITUDES`]); the thrown ones are new.
pub fn pieces() -> ArtMesh {
    let mut out = ArtMesh::default();
    let wreck = |torn: (Option<Tear>, Option<Tear>), dents: Vec<Dent>, x_off: f32| Skin {
        torn,
        dents,
        wear: 1.0,
        x_off,
        open_top: vec![(207.0, 240.0), (255.0, 268.0), (286.0, 302.0), (319.0, 367.0)],
    };
    let tear = |depth: f32, salt: u32| Some(Tear { depth, salt });

    // the Tail: the engine block, whole at the stern, its fore shoulder torn off the waist
    let mut m = ArtMesh::default();
    let off = ENGINE.0;
    skin(
        &mut m,
        RINGS[0].x,
        109.0,
        &wreck(
            (None, tear(11.0, 11)),
            vec![
                Dent { x: 62.0, g: 3.0, len: 22.0, girth: 3.5, depth: 2.6 },
                Dent { x: 30.0, g: 20.0, len: 14.0, girth: 2.5, depth: 1.5 },
            ],
            off,
        ),
    );
    bells(&mut m, off);
    engine_fins(&mut m, off, true);
    // the waist's cage, torn off four bays in: two longerons reach on, bent
    m.bar(Paint::Steel, Vec3::new(98.0 - off, -21.0, 12.0), Vec3::new(121.0 - off, -23.5, 7.0), 0.7);
    m.bar(Paint::Steel, Vec3::new(98.0 - off, 21.0, -2.0), Vec3::new(114.0 - off, 25.0, -4.5), 0.7);
    bake(&mut out, m, &lying(&TAIL_S, ATTITUDES[0].0, ATTITUDES[0].1));

    // Hold Aft: torn off the waist behind, the coupling ring still on its fore end, three hatch leaves gone
    let mut m = ArtMesh::default();
    let off = HOLD_AFT.0;
    skin(
        &mut m,
        172.0,
        277.0,
        &wreck(
            (tear(10.0, 21), tear(3.0, 22)),
            vec![Dent { x: 232.0, g: 4.0, len: 20.0, girth: 3.0, depth: 2.2 }],
            off,
        ),
    );
    hatch(&mut m, off, HOLD_AFT, 20.5, [true, false, false, true, false]);
    // the port outrigger still on the ring, wrenched up, its lift pod hanging on; the starboard one is gone
    outrigger(&mut m, off + 3.0, -1.0, 24.0, true, true);
    bake(&mut out, m, &lying(&AFT_S, ATTITUDES[1].0, ATTITUDES[1].1));

    // thrown: the starboard lift pod, on the south-east berm beside the Spine Gap, nose in the earth
    let mut m = ArtMesh::default();
    lift_pod(&mut m, Vec3::ZERO, Vec3::X, true);
    bake(&mut out, m, &scar().at(Vec3::new(372.0, 46.0, 2.6)).turned(-68.0).pitched(16.0));

    // Hold Fore: rolled hard onto its side, its back end at the ring broken square, its fore end torn open on the
    // Furrow, the low flank stove in
    let mut m = ArtMesh::default();
    let off = HOLD_FORE.0;
    skin(
        &mut m,
        HOLD_FORE.0,
        381.0,
        &wreck(
            (tear(2.0, 31), tear(11.5, 32)),
            vec![
                Dent { x: 318.0, g: 2.5, len: 30.0, girth: 3.0, depth: 3.2 },
                Dent { x: 350.0, g: 12.0, len: 16.0, girth: 3.0, depth: 1.6 },
            ],
            off,
        ),
    );
    hatch(&mut m, off, HOLD_FORE, 17.5, [false, true, false, false, false]);
    bake(&mut out, m, &lying(&FORE_S, ATTITUDES[2].0, ATTITUDES[2].1));

    // the Bow: the forebody and the prow, torn off the neck behind, nose-down on the rim; its port drive fin gone
    let mut m = ArtMesh::default();
    skin(
        &mut m,
        424.0,
        NOSE,
        &wreck((tear(9.0, 41), None), vec![Dent { x: 531.0, g: 22.0, len: 9.0, girth: 4.0, depth: 1.8 }], FOREBODY.0),
    );
    let r = ring_at(NOSE);
    let pts: Vec<Vec3> = outline(&r).iter().map(|q| Vec3::new(NOSE - FOREBODY.0, q.x, q.y)).collect();
    let c = pts.iter().copied().sum::<Vec3>() / GIRTH as f32;
    for g in 0..GIRTH {
        m.poly(Paint::HullBlue, &[c, pts[g], pts[(g + 1) % GIRTH]], Vec3::X);
    }
    fore_fins(&mut m, FOREBODY.0, true);
    bridge(&mut m, FOREBODY.0, true);
    collar(&mut m, Vec3::new(478.0 - FOREBODY.0, 0.0, 20.3), Vec3::Z, 3.2, 2.4);
    // (the Bow's own frame has its c from the bottom plate: the tank top is 3 m up)
    let bow = vetf_map_hullfall::bow::frame(vetf_map_hullfall::bow::stage_pose(0)).at(Vec3::new(0.0, 0.0, 3.0));
    bake(&mut out, m, &bow);

    // thrown: the neck, both ends torn, lying across the Furrow on its side and half buried
    let mut m = ArtMesh::default();
    skin(
        &mut m,
        387.0,
        421.0,
        &wreck(
            (tear(7.0, 51), tear(5.0, 52)),
            vec![Dent { x: 404.0, g: 16.0, len: 9.0, girth: 5.0, depth: 2.4 }],
            404.0,
        ),
    );
    collar(&mut m, Vec3::new(0.0, -7.8, 4.0), -Vec3::Y, 2.6, 3.0);
    m.cuboid(Paint::Funnel, Vec3::new(7.0, -10.4, 1.2), Vec3::new(12.0, -7.9, 5.4));
    let neck = scar_at(482.0).at(Vec3::new(0.0, 6.0, scar_floor(482.0) - 1.6)).turned(-37.0).pitched(7.0).rolled(34.0);
    bake(&mut out, m, &neck);

    // thrown: three of the waist's tanks in the Ember Field (one whole on its side, one burst open, one a dome
    // half in the ground) and a length of the cage
    let ember = |s: f32, t: f32, dz: f32| scar_at(s).at(Vec3::new(0.0, t, scar_floor(s) + dz));
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::HullSoot, Paint::HullScorch, Vec3::new(0.0, 0.0, 0.0), 6.4, Vec3::new(0.3, 0.2, 1.0), -1.0);
    bake(&mut out, m, &ember(141.0, 15.0, 3.6));
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::HullSoot, Paint::HullScorch, Vec3::ZERO, 6.4, Vec3::new(-0.8, 0.5, 0.45), -0.25);
    bake(&mut out, m, &ember(186.0, -12.0, 2.2));
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::CabWhite, Paint::HullScorch, Vec3::ZERO, 6.4, Vec3::new(0.2, -0.3, 1.0), 0.15);
    bake(&mut out, m, &ember(224.0, 11.0, -1.4));
    let mut m = ArtMesh::default();
    for (y, z) in [(-7.0, 0.3), (7.0, 0.3), (-7.0, 9.0)] {
        m.bar(Paint::Steel, Vec3::new(-15.0, y, z), Vec3::new(15.0, y * 1.1, z * 0.8), 0.7);
    }
    for x in [-14.0, -5.0, 4.0, 13.0] {
        m.bar(Paint::Steel, Vec3::new(x, -7.0, 0.3), Vec3::new(x, 7.0, 0.3), 0.5);
        m.bar(Paint::Steel, Vec3::new(x, -7.0, 0.3), Vec3::new(x + 2.0, -7.0, 9.0), 0.5);
    }
    bake(&mut out, m, &ember(164.0, 3.0, 0.2).turned(64.0).rolled(-12.0));

    // thrown: the coupling ring's upper arc, standing over the Spine Gap where the holds parted
    let mut m = ArtMesh::default();
    let r = ring_at(277.0);
    let o = outline(&r);
    for g in 3..17 {
        let at = |g: usize| Vec3::new(0.0, o[g].x, o[g].y);
        m.bar(Paint::HullSeam, at(g), at(g + 1), 1.6);
        m.bar(Paint::Steel, at(g) + Vec3::X * 2.2, at(g + 1) + Vec3::X * 2.2, 0.8);
    }
    let gap = lying(&AFT_S, 0.0, 0.0).at(Vec3::new(AFT_S.len + 7.0, 1.0, 0.0)).rolled(5.0);
    bake(&mut out, m, &gap);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_map_hullfall::bow;

    /// Whether the (y, z) point lies inside the section at `x`.
    fn holds(x: f32, y: f32, z: f32) -> bool {
        let o = outline(&ring_at(x));
        let p = Vec2::new(y, z);
        (0..GIRTH).all(|g| {
            let (a, b) = (o[g], o[(g + 1) % GIRTH]);
            (b - a).perp_dot(p - a) >= -0.02
        })
    }

    /// The skin wraps the insides that are built: every corner of the Tail's, the holds' and the Bow's boxes lies
    /// inside the section there (the Bow's bridge corners excepted: the prow's taper trims them in the refit, SHIP.md 6).
    #[test]
    fn the_skin_wraps_the_built_insides() {
        let boxes = [
            ("the Tail", ENGINE, TAIL_S.half_w, -TAIL_S.depth, TAIL_S.top),
            ("Hold Aft", HOLD_AFT, AFT_S.half_w, -AFT_S.depth, AFT_S.top + 0.1),
            ("Hold Fore", HOLD_FORE, FORE_S.half_w, -FORE_S.depth, FORE_S.top + 0.1),
            ("the Bow", (FOREBODY.0, FOREBODY.0 + 68.0), bow::HALF_W, -3.0, bow::HEIGHT - 3.0),
        ];
        for (name, (x0, x1), hw, lo, hi) in boxes {
            for x in [x0 + 0.5, (x0 + x1) * 0.5, x1 - 0.5] {
                for (y, z) in [(hw, lo), (hw, hi), (-hw, lo), (-hw, hi)] {
                    assert!(holds(x, y, z), "{name}: ({y}, {z}) at X {x} is outside the skin");
                }
            }
        }
        assert_eq!(ENGINE.1 - ENGINE.0, TAIL_S.len);
        assert_eq!(HOLD_AFT.1 - HOLD_AFT.0, AFT_S.len);
        assert_eq!(HOLD_FORE.1 - HOLD_FORE.0, FORE_S.len);
        assert_eq!(FOREBODY.1 - FOREBODY.0, bow::LEN);
    }

    /// The ship has a shape: a tapering bow, a neck, a wide midbody, a waist and the biggest block at the stern.
    #[test]
    fn the_ship_is_not_a_bar() {
        let beam = |x: f32| ring_at(x).bh * 2.0;
        let depth = |x: f32| ring_at(x).zt - ring_at(x).zk;
        assert!(beam(539.5) < 12.0 && beam(527.0) < beam(500.0) - 10.0, "the bow tapers");
        assert!(beam(404.0) < 0.5 * beam(330.0), "the neck");
        assert!(beam(140.0) < 0.5 * beam(230.0), "the waist");
        assert!(beam(60.0) > beam(230.0) + 10.0 && depth(60.0) > depth(230.0) + 12.0, "the engine block");
        assert!(depth(230.0) > depth(330.0) + 2.5, "the deck line steps down forward");
        // budgets: the mock is small
        assert!(whole().triangles() < 40_000, "{}", whole().triangles());
        assert!(pieces().triangles() < 60_000, "{}", pieces().triangles());
    }

    /// Writes the whole ship and the pieces as OBJ for a look in Blender (`SHIP_PREVIEW=<folder>`).
    #[test]
    #[ignore = "SHIP_PREVIEW=<folder> cargo test -p vetf_map_hullfall_art export_ship_preview -- --ignored"]
    fn export_ship_preview() {
        let dir = std::path::PathBuf::from(std::env::var("SHIP_PREVIEW").expect("SHIP_PREVIEW=<folder>"));
        crate::preview::write_obj(&dir, "ship_whole", &whole());
        crate::preview::write_obj(&dir, "ship_pieces", &pieces());
    }
}
