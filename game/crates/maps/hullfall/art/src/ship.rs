//! The hauler *Long Patience* as a designed ship (DIRECTION_LOG 76, design/maps/colony_wreck/SHIP.md): an art-only
//! mock of the whole ship before the fall and of its pieces as they will lie, for the user to approve before the
//! hulls' collision and insides are refitted to it. Nothing here is collision, and nothing here is shown in a raid:
//! the mock appears only in capture mode's `ship` state (`whole`, `pieces`).
//!
//! The ship is a skin lofted over cross-sections ([`RINGS`]): X runs from the nozzles' exit plane (0) to the nose
//! (480), y to starboard (the scar's south-east side as the pieces lie), z up from the holds' tank top. The sections
//! are sized so the skin wraps the insides that are built: the Tail's 44 x 32 m box, the holds' 30 m boxes, the Bow's
//! 32 x 20 m box. Round 2 (the user: "bulkier, more shaped"): the midbody is the fattest part, with a deep keel
//! that runs the ship's length in one curve; every section has a rounded bilge and shoulder and sides that lean in;
//! the sections change along each part; ribs, strakes and hard points stand on the sides.

use super::dress::{bake, h3, plate};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use vetf_map_hullfall::geom::Frame;
use vetf_map_hullfall::hulls::{AFT_S, FORE_S, Section, TAIL_S};
use vetf_map_hullfall::layout::{scar, scar_at, scar_floor};

/// One cross-section: the keel's half width and height, the half beam and height at the chine and at the shoulder
/// (a shoulder narrower than the chine is tumblehome), the top's half width and height.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub x: f32,
    pub kh: f32,
    pub zk: f32,
    pub bc: f32,
    pub zc: f32,
    pub bs: f32,
    pub zs: f32,
    pub th: f32,
    pub zt: f32,
}

#[allow(clippy::too_many_arguments)]
const fn ring(x: f32, kh: f32, zk: f32, bc: f32, zc: f32, bs: f32, zs: f32, th: f32, zt: f32) -> Ring {
    Ring { x, kh, zk, bc, zc, bs, zs, th, zt }
}

impl Ring {
    /// The widest half beam.
    pub fn half_beam(&self) -> f32 {
        self.bc.max(self.bs)
    }
    /// The point on the side a share `k` of the way from the chine up to the shoulder: (y, z).
    pub fn side(&self, k: f32) -> Vec2 {
        Vec2::new(self.bc + (self.bs - self.bc) * k, self.zc + (self.zs - self.zc) * k)
    }
    /// The half beam of the side at height `z`.
    pub fn side_at(&self, z: f32) -> f32 {
        self.side(((z - self.zc) / (self.zs - self.zc).max(0.1)).clamp(0.0, 1.0)).x
    }
}

/// Where the ship's parts start and end along X (SHIP.md 3).
pub const NOZZLES: (f32, f32) = (0.0, 20.0);
pub const ENGINE: (f32, f32) = (20.0, 95.0);
pub const WAIST: (f32, f32) = (108.0, 136.0);
pub const HOLD_AFT: (f32, f32) = (150.0, 235.0);
pub const COUPLING: (f32, f32) = (235.0, 249.0);
pub const HOLD_FORE: (f32, f32) = (249.0, 334.0);
pub const NECK: (f32, f32) = (346.0, 362.0);
pub const FOREBODY: (f32, f32) = (372.0, 462.0);
pub const NOSE: f32 = 480.0;

/// The ship's cross-sections from stern to nose. Between two of them the section eases from one to the other
/// ([`ring_at`]), so a shoulder is a fairing and not a cone.
pub const RINGS: [Ring; 26] = [
    // the boat-tail drawn in hard round the bells, then the engine block: a barrel, widest and tallest a third of
    // the way along, its flanks leaning in
    ring(8.0, 11.0, -4.0, 20.0, 1.0, 18.0, 22.0, 9.0, 26.0),
    ring(20.0, 14.0, -9.0, 25.5, 0.5, 22.6, 28.4, 13.0, 31.0),
    ring(52.0, 14.5, -9.5, 26.5, 1.0, 23.2, 28.8, 13.5, 32.5),
    ring(95.0, 13.0, -9.5, 25.0, 0.5, 22.6, 28.4, 12.0, 31.5),
    // the waist: a deep backbone under a dorsal housing that falls from the block's back to the holds' deck (the
    // tanks hang outside it), so from the side the hull does not break
    ring(108.0, 6.0, -10.5, 12.0, -3.0, 10.5, 15.0, 6.0, 29.0),
    ring(136.0, 6.0, -11.5, 12.0, -3.0, 10.5, 15.0, 6.0, 24.0),
    // Hold Aft: the midbody swells to the coupling ring, the widest and deepest-keeled place of the ship
    ring(150.0, 8.0, -12.5, 25.0, 0.5, 22.5, 14.5, 11.5, 22.5),
    ring(195.0, 8.5, -14.0, 29.0, 1.0, 25.5, 14.5, 11.5, 22.5),
    ring(235.0, 9.0, -15.0, 30.0, 1.0, 26.5, 14.5, 11.5, 22.5),
    // the coupling ring between the holds, proud of them
    ring(235.5, 10.0, -15.5, 31.5, 1.0, 28.0, 15.0, 12.5, 23.5),
    ring(248.5, 10.0, -15.5, 31.5, 1.0, 28.0, 15.0, 12.5, 23.5),
    // Hold Fore: the same swell run out forward, the deck line three metres lower
    ring(249.0, 9.0, -15.0, 30.0, 1.0, 26.5, 12.0, 11.5, 19.5),
    ring(290.0, 8.5, -14.0, 28.5, 1.0, 25.0, 12.0, 11.5, 19.5),
    ring(334.0, 8.0, -11.5, 24.0, 0.5, 21.5, 12.0, 11.5, 19.5),
    // the neck: short and stout
    ring(346.0, 6.0, -9.5, 14.0, -2.0, 12.5, 11.0, 6.5, 18.0),
    ring(362.0, 6.0, -9.0, 14.0, -2.0, 12.5, 11.0, 6.5, 18.0),
    // the forebody, with the crew decks and the bridge: full for its first half, then drawn in to the brow
    ring(372.0, 9.0, -8.0, 21.0, -1.0, 19.0, 14.5, 11.0, 20.5),
    ring(425.0, 9.0, -7.5, 21.0, -1.0, 19.0, 14.5, 11.0, 20.5),
    ring(440.0, 8.6, -7.0, 20.0, -0.8, 18.2, 14.5, 10.8, 20.5),
    ring(452.0, 8.0, -5.8, 17.6, -0.4, 16.0, 14.5, 10.2, 20.5),
    // the bridge's brow: from here the top falls away as the windscreen and the prow
    ring(462.0, 6.5, -3.6, 14.5, 0.2, 13.4, 14.2, 9.0, 20.5),
    ring(467.0, 5.6, -2.2, 12.4, 0.8, 11.6, 12.4, 7.4, 17.3),
    ring(472.0, 4.6, -1.0, 10.0, 1.4, 9.4, 10.4, 5.8, 14.0),
    ring(476.0, 3.6, 0.0, 7.6, 2.0, 7.2, 8.4, 4.4, 11.4),
    ring(479.0, 2.6, 1.0, 5.2, 2.8, 5.0, 7.0, 3.0, 9.4),
    ring(480.0, 1.6, 2.2, 3.2, 3.4, 3.1, 6.2, 1.8, 8.2),
];

/// The cross-section at `x`: eased between the two rings either side of it (level at each ring, steepest half way).
pub fn ring_at(x: f32) -> Ring {
    let r = &RINGS;
    if x <= r[0].x {
        return Ring { x, ..r[0] };
    }
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        if x <= b.x {
            let k = (x - a.x) / (b.x - a.x).max(1e-4);
            // (the prow's rings are close together and already a curve: straight runs there)
            let k = if a.x >= FOREBODY.1 { k } else { k * k * (3.0 - 2.0 * k) };
            let l = |p: f32, q: f32| p + (q - p) * k;
            return ring(
                x,
                l(a.kh, b.kh),
                l(a.zk, b.zk),
                l(a.bc, b.bc),
                l(a.zc, b.zc),
                l(a.bs, b.bs),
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
/// How round the bilge and the shoulder are: 0 a straight chamfer, 1 a curve that reaches for the square corner.
const BILGE: f32 = 0.6;
const SHOULDER: f32 = 0.55;

/// A section's outline, (y, z) from the keel's starboard edge up the starboard side, over the top and down to port:
/// the keel (0), the bilge's curve (1-3), the chine (4), the side (5), the shoulder (6), its curve (7-9), the top's
/// edge (10), the top's middle (11), and the same down the port side (12-22), the keel's middle (23).
pub fn outline(r: &Ring) -> [Vec2; GIRTH] {
    let (k, c, s, t) = (Vec2::new(r.kh, r.zk), Vec2::new(r.bc, r.zc), Vec2::new(r.bs, r.zs), Vec2::new(r.th, r.zt));
    let arc = |a: Vec2, b: Vec2, corner: Vec2, round: f32, u: f32| {
        let ctrl = (a + b) * 0.5 + (corner - (a + b) * 0.5) * round;
        a * (1.0 - u) * (1.0 - u) + ctrl * 2.0 * u * (1.0 - u) + b * u * u
    };
    let bilge = |u: f32| arc(k, c, Vec2::new(c.x, k.y), BILGE, u);
    let shoulder = |u: f32| arc(s, t, Vec2::new(s.x, t.y), SHOULDER, u);
    let half = [
        k,
        bilge(0.25),
        bilge(0.5),
        bilge(0.75),
        c,
        (c + s) * 0.5,
        s,
        shoulder(0.25),
        shoulder(0.5),
        shoulder(0.75),
        t,
    ];
    std::array::from_fn(|i| match i {
        0..=10 => half[i],
        11 => Vec2::new(0.0, r.zt),
        12..=22 => Vec2::new(-half[22 - i].x, half[22 - i].y),
        _ => Vec2::new(0.0, r.zk),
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
    /// The girth point the piece slid and lies on, and how far round from it the paint is scraped to bare metal
    /// and rust (girth points).
    pub scrape: Option<(f32, f32)>,
}

fn paint_of(g: usize, s: &Skin, burn: f32, x: f32) -> Paint {
    let edge = g / 2;
    let base = match edge {
        0 | 1 | 9 | 10 | 11 => Paint::HullBlue,
        5 => Paint::HullSeam,
        _ => Paint::CabWhite,
    };
    if s.wear <= 0.0 {
        return base;
    }
    let n = |salt: u32| h3(x * 0.37, g as f32 * 3.1, salt);
    // burnt black by the torn ends: in whole patches (a quarter of the girth round, 17 m along), not plate by plate,
    // which read as a checkerboard
    let fx = x / 17.0;
    let ux = fx.fract() * fx.fract() * (3.0 - 2.0 * fx.fract());
    let patch = |i: f32| h3(i, (g / 6) as f32, 7);
    let k = s.wear * (burn + (patch(fx.floor()) * (1.0 - ux) + patch(fx.floor() + 1.0) * ux - 0.5) * 0.5);
    // soot hangs down from the top in tongues (it rose from the fires and the wind laid it along the hull): how many
    // steps of the girth below the top's middle it reaches here, each side its own
    let height = if g <= 11 { g } else { 23 - g } as f32;
    let side = if g <= 11 { 0.0 } else { 1.0 };
    let f = x / 34.0;
    let u = f.fract() * f.fract() * (3.0 - 2.0 * f.fract());
    let tongue = h3(f.floor(), side, 7) * (1.0 - u) + h3(f.floor() + 1.0, side, 7) * u;
    // (no noise plate by plate: the soot's lower edge steps along the tongues, it does not chequer)
    let reach = s.wear * (11.0 * burn * burn + 7.0 * tongue * tongue * tongue);
    let sooted = 11.0 - height < reach;
    if k > 0.8 {
        return Paint::HullScorch;
    }
    // scraped where it slid: bare metal and rust, most at the middle of the scrape
    if let Some((low, wide)) = s.scrape {
        let round = GIRTH as f32;
        let dg = ((g as f32 + 0.5 - low + 0.5 * round).rem_euclid(round) - 0.5 * round).abs() / wide;
        let scraped = (1.0 - dg) + (n(13) - 0.5) * 0.9;
        if dg < 1.0 && scraped > 0.62 {
            return Paint::HullRust;
        }
        if dg < 1.0 && scraped > 0.3 {
            return Paint::Steel;
        }
    }
    if sooted {
        Paint::HullSoot
    } else if base == Paint::CabWhite && h3(x * 0.37, g as f32 * 3.1, 17) < 0.07 {
        // a plate here and there dulled to primer
        Paint::HullSeam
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
        let near = |end: f32, t: Option<Tear>| t.map_or(0.0, |t| (1.0 - (xm - end).abs() / (t.depth + 20.0)).max(0.0));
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
            let paint = paint_of(g, s, burn, xm);
            for tri in [[ra[g], ra[h], rb[h]], [ra[g], rb[h], rb[g]]] {
                // the face's own normal, outward
                let out = (tri[0] + tri[1] + tri[2]) / 3.0 - mid;
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                m.poly(paint, &tri, if n.dot(Vec3::new(0.0, out.y, out.z)) < 0.0 { -n } else { n });
            }
        }
        // the hauler's orange band along both sides (it stays on a wreck but where the fire took it, with a
        // length scraped off here and there: every piece keeps enough of it to be the ship's)
        let band = |x: f32, k: f32, side: f32| {
            let p = ring_at(x).side(k);
            Vec3::new(x - s.x_off, side * (p.x + 0.07), p.y)
        };
        if s.wear * burn < 0.8 && (r.zs - r.zc) > 6.0 {
            for side in [-1.0, 1.0] {
                // (the band runs along girth 5 on the +y side and 18 on the other: gone where a dent stove it in)
                let at = if side > 0.0 { 5.0 } else { 18.0 };
                let stove = s.dents.iter().any(|d| (d.x - xm).abs() <= d.len && (d.g - at).abs() < d.girth);
                if stove || s.wear > 0.0 && h3(xm, side, 61) < 0.1 {
                    continue;
                }
                let q = [band(*xa, 0.6, side), band(*xb, 0.6, side), band(*xb, 0.76, side), band(*xa, 0.76, side)];
                let n = (q[1] - q[0]).cross(q[3] - q[0]);
                m.poly(Paint::Funnel, &q, if n.y * side < 0.0 { -n } else { n });
            }
        }
    }
    // the trim on the sides: a rib at every station, a rubbing strake along the chine and a lighter one along the
    // shoulder, a hard point on the shoulder every third station (on a wreck, some of it torn off)
    let (first, last) = (s.torn.0.is_some() as usize, rows.len() - s.torn.1.is_some() as usize);
    for i in first..last {
        let (x, row) = (&rows[i].0, &rows[i].1);
        let r = ring_at(*x);
        if r.zs - r.zc < 6.0 {
            continue;
        }
        let gone = |salt: u32| s.wear > 0.0 && h3(*x, salt as f32, 67) < 0.18;
        for (salt, (c, mid, sh, up)) in [(4usize, 5usize, 6usize, 8usize), (18, 17, 16, 14)].into_iter().enumerate() {
            if !gone(salt as u32) {
                m.bar(Paint::HullSeam, row[c], row[mid], 0.5);
                m.bar(Paint::HullSeam, row[mid], row[sh], 0.5);
                m.bar(Paint::HullSeam, row[sh], row[up], 0.4);
            }
            if i % 3 == 1 && !gone(salt as u32 + 2) {
                let p = row[sh];
                m.cuboid(Paint::SteelDark, p - Vec3::new(0.9, 0.7, 0.6), p + Vec3::new(0.9, 0.7, 0.6));
            }
            if i + 1 < last {
                let next = &rows[i + 1].1;
                if !gone(salt as u32 + 4) {
                    m.bar(Paint::Steel, row[c], next[c], 0.6);
                }
                if !gone(salt as u32 + 6) {
                    m.bar(Paint::HullSeam, row[sh], next[sh], 0.45);
                }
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
        // the decks' edges and a pair of webs across it, so the open end reads as a ship cut through
        let out = Vec3::X * -dir * 0.6;
        for k in [0.3f32, 0.52, 0.74] {
            let z = r.zk + (r.zt - r.zk) * k;
            let hw = 0.9
                * if z < r.zc { r.kh + (r.bc - r.kh) * ((z - r.zk) / (r.zc - r.zk).max(0.1)) } else { r.side_at(z) };
            m.bar(Paint::Deck, Vec3::new(x - s.x_off, -hw, z) + out, Vec3::new(x - s.x_off, hw, z) + out, 0.7);
        }
        for y in [-0.35f32, 0.35] {
            let y = y * r.bs;
            m.bar(
                Paint::Steel,
                Vec3::new(x - s.x_off, y, r.zk + 1.0) + out,
                Vec3::new(x - s.x_off, y, r.zt - 1.5) + out,
                0.6,
            );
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

/// The three engine bells at the stern: 16 m across the lip, a stiffening hoop round each.
fn bells(m: &mut ArtMesh, x_off: f32) {
    for y in [-16.0, 0.0, 16.0] {
        let c = |x: f32| Vec3::new(x - x_off, y, 4.0);
        tube(m, Paint::SteelDark, Paint::Soot, c(24.0), 3.6, c(0.0), 8.0, 18);
        tube(m, Paint::Steel, Paint::Soot, c(0.8), 8.15, c(0.0), 8.3, 18);
        tube(m, Paint::Steel, Paint::Soot, c(7.2), 6.2, c(6.2), 6.5, 18);
        // the throat's plug, deep inside
        let pts: Vec<Vec3> = (0..12)
            .map(|i| c(17.0) + Vec3::new(0.0, (TAU * i as f32 / 12.0).cos(), (TAU * i as f32 / 12.0).sin()) * 5.2)
            .collect();
        m.poly(Paint::HullScorch, &pts, -Vec3::X);
    }
}

/// The engine block's dorsal drive fin. `snapped`: its top is gone (the Shear's antenna blade).
fn engine_fin(m: &mut ArtMesh, x_off: f32, snapped: bool) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    if snapped {
        // the stump: the top third went at the first touch
        fin(m, &[p(30.0, 0.0, 30.6), p(74.0, 0.0, 30.6), p(64.0, 0.0, 42.0), p(31.0, 0.0, 38.5)], 1.6);
    } else {
        fin(m, &[p(30.0, 0.0, 30.6), p(74.0, 0.0, 30.6), p(52.0, 0.0, 55.0), p(26.0, 0.0, 55.0)], 1.6);
    }
}

/// One radiator: a dark panel standing out and up from the block's shoulder between `xa` and `xb` on `side`, its
/// tubes across it, a strut under it. `hang` (degrees) lets it droop from its root (bent in the fall).
fn radiator(m: &mut ArtMesh, x_off: f32, (xa, xb): (f32, f32), side: f32, hang: f32) {
    let root = |x: f32| {
        let r = ring_at(x);
        Vec3::new(x - x_off, side * (r.side_at(r.zs - 7.0) - 0.4), r.zs - 7.0)
    };
    let (sn, cs) = (20.0 - hang).to_radians().sin_cos();
    let out = Vec3::new(0.0, side * cs, sn);
    let reach = 23.0;
    let (a, b) = (root(xa), root(xb));
    let (c, d) = (b + out * reach - Vec3::X * 5.0, a + out * reach + Vec3::X * 2.0);
    let n = (b - a).cross(d - a).normalize_or(Vec3::Z);
    let n = if n.z < 0.0 { -n } else { n };
    plate(m, Paint::HullBlue, &[a, b, c, d], n, -0.35, 0.35);
    // the header along its outer edge in the hauler's orange, the tubes across it
    m.bar(Paint::Funnel, d, c, 0.9);
    for k in 1..6 {
        let u = k as f32 / 6.0;
        m.bar(Paint::HullSeam, a + (b - a) * u + n * 0.4, d + (c - d) * u + n * 0.4, 0.35);
    }
    for x in [xa + 4.0, xb - 4.0] {
        let r = ring_at(x);
        let foot = Vec3::new(x - x_off, side * r.side_at(r.zs - 17.0), r.zs - 17.0);
        m.bar(Paint::Steel, foot, root(x) + out * reach * 0.55, 0.6);
    }
}

/// The intakes on the block's fore shoulders: two scoops, their dark mouths forward.
fn intakes(m: &mut ArtMesh, x_off: f32) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for side in [-1.0f32, 1.0] {
        let (y0, y1) = (side * 8.5, side * 18.5);
        m.cuboid(Paint::CabWhite, p(78.0, y0.min(y1), 28.5), p(95.0, y0.max(y1), 35.0));
        m.cuboid(Paint::Funnel, p(94.4, y0.min(y1) - 0.15, 28.4), p(95.4, y0.max(y1) + 0.15, 35.15));
        let q = [p(95.45, y0, 29.2), p(95.45, y1, 29.2), p(95.45, y1, 34.4), p(95.45, y0, 34.4)];
        m.poly(Paint::HullScorch, &q, Vec3::X);
        // the fairing behind it, down to the block's back
        let tail =
            [p(78.0, y0, 35.0), p(78.0, y1, 35.0), p(62.0, y1 - side * 2.0, 31.6), p(62.0, y0 + side * 2.0, 31.6)];
        plate(m, Paint::CabWhite, &tail, Vec3::Z, -3.0, 0.0);
    }
}

/// The forebody's two drive fins (canards). `port_gone`: the port one sheared off (it is the fin in the north-west
/// woods).
fn fore_fins(m: &mut ArtMesh, x_off: f32, port_gone: bool) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for side in [-1.0f32, 1.0] {
        let y = |d: f32| side * (19.6 + d);
        if port_gone && side < 0.0 {
            // the stub of its root
            fin(m, &[p(392.0, y(0.0), 9.0), p(410.0, y(0.0), 9.0), p(406.0, y(1.6), 8.7), p(395.0, y(1.0), 8.8)], 1.0);
            continue;
        }
        fin(m, &[p(392.0, y(0.0), 9.0), p(410.0, y(0.0), 9.0), p(399.0, y(10.0), 7.4), p(389.0, y(10.0), 7.4)], 1.0);
    }
}

/// The bridge: the windscreen band under the brow, the brow's house and the mast.
fn bridge(m: &mut ArtMesh, x_off: f32, wrecked: bool) {
    // glass along the falling top and its shoulders
    for (xa, xb) in [(462.6, 465.4), (465.8, 468.6)] {
        for g in [7usize, 8, 9, 10, 11, 12, 13, 14] {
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
    m.cuboid(Paint::CabWhite, p(437.0, -7.5, 20.5), p(461.0, 7.5, 22.8));
    m.cuboid(Paint::Glass, p(454.0, -7.56, 21.2), p(460.0, 7.56, 22.2));
    m.cuboid(Paint::HullSeam, p(439.0, -3.0, 22.8), p(448.0, 3.0, 24.0));
    if !wrecked {
        m.bar(Paint::Steel, p(443.0, 0.0, 24.0), p(443.0, 0.0, 34.0), 0.5);
        m.bar(Paint::Steel, p(443.0, -3.5, 30.0), p(443.0, 3.5, 30.0), 0.3);
        tube(m, Paint::CabWhite, Paint::HullSeam, p(440.0, 4.0, 24.0), 0.6, p(439.0, 4.6, 26.4), 2.4, 12);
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

/// A side cargo door on a hold's flank between `xa` and `xb`: a grey leaf in a dark frame, proud of the skin.
fn cargo_door(m: &mut ArtMesh, x_off: f32, (xa, xb): (f32, f32), side: f32) {
    let at = |x: f32, z: f32, proud: f32| {
        let r = ring_at(x);
        Vec3::new(x - x_off, side * (r.side_at(z) + proud), z)
    };
    let q = |x0: f32, x1: f32, z0: f32, z1: f32, proud: f32| {
        [at(x0, z0, proud), at(x1, z0, proud), at(x1, z1, proud), at(x0, z1, proud)]
    };
    let out = Vec3::Y * side;
    m.poly(Paint::SteelDark, &q(xa - 0.5, xb + 0.5, 1.6, 8.6, 0.09), out);
    m.poly(Paint::HullSeam, &q(xa, xb, 2.1, 8.1, 0.14), out);
    m.bar(Paint::Steel, at(xa - 0.5, 8.9, 0.3), at(xb + 0.5, 8.9, 0.3), 0.5);
}

/// The side cargo doors of both holds.
const CARGO_DOORS: [(f32, f32); 4] = [(176.0, 184.0), (200.0, 208.0), (262.0, 270.0), (296.0, 304.0)];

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

/// The middle of the coupling ring along X.
const RING_X: f32 = (COUPLING.0 + COUPLING.1) * 0.5;

/// The outrigger from the coupling ring out to a lift pod, on `side`; `lift` bends it up (degrees).
fn outrigger(m: &mut ArtMesh, x_off: f32, side: f32, lift: f32, pod: bool, wear: bool) {
    let root = Vec3::new(RING_X - x_off, side * 29.4, 8.0);
    let (sn, cs) = lift.to_radians().sin_cos();
    let out = Vec3::new(0.0, side * cs, sn);
    let tip = root + out * 15.0;
    for dx in [-4.0, 4.0] {
        m.bar(Paint::HullSeam, root + Vec3::X * dx, tip + Vec3::X * dx * 0.6, 2.0);
    }
    m.bar(Paint::Steel, root + Vec3::X * 4.0, tip - Vec3::X * 2.4, 0.8);
    m.bar(Paint::Steel, root - Vec3::X * 4.0, tip + Vec3::X * 2.4, 0.8);
    if pod {
        lift_pod(m, tip + out * 4.0, Vec3::X, wear);
    }
}

/// A flat cap over the section at `x`, facing along `dir` (-1 aft, 1 fore).
fn cap(m: &mut ArtMesh, x_off: f32, x: f32, dir: f32, paint: Paint) {
    let r = ring_at(x);
    let pts: Vec<Vec3> = outline(&r).iter().map(|q| Vec3::new(x - x_off, q.x, q.y)).collect();
    let c = pts.iter().copied().sum::<Vec3>() / GIRTH as f32;
    for g in 0..GIRTH {
        m.poly(paint, &[c, pts[g], pts[(g + 1) % GIRTH]], Vec3::X * dir);
    }
}

/// The whole ship before the fall, in ship coordinates.
pub fn whole() -> ArtMesh {
    let mut m = ArtMesh::default();
    skin(&mut m, RINGS[0].x, NOSE, &Skin::default());
    let p = Vec3::new;
    // the stern's transom, round the bells, and the nose's cap
    cap(&mut m, 0.0, RINGS[0].x, -1.0, Paint::SteelDark);
    cap(&mut m, 0.0, NOSE, 1.0, Paint::HullBlue);
    bells(&mut m, 0.0);
    engine_fin(&mut m, 0.0, false);
    for side in [-1.0f32, 1.0] {
        radiator(&mut m, 0.0, (26.0, 54.0), side, 0.0);
        radiator(&mut m, 0.0, (58.0, 90.0), side, 0.0);
    }
    intakes(&mut m, 0.0);
    fore_fins(&mut m, 0.0, false);
    bridge(&mut m, 0.0, false);
    // the waist: two pairs of tanks outside the backbone, in a cage of longerons
    waist(&mut m, 0.0, 96.0, 148.0, [true; 4]);
    // the holds' hatches, the gantry crane on its rails over them, the side cargo doors
    hatch(&mut m, 0.0, HOLD_AFT, 22.5, [true; 5]);
    hatch(&mut m, 0.0, HOLD_FORE, 19.5, [true; 5]);
    for side in [-1.0f32, 1.0] {
        m.cuboid(Paint::CraneYellow, p(179.0, side * 12.6 - 1.0, 21.6), p(183.0, side * 12.6 + 1.0, 30.0));
        for door in CARGO_DOORS {
            cargo_door(&mut m, 0.0, door, side);
        }
    }
    m.cuboid(Paint::CraneYellow, p(179.0, -13.6, 28.0), p(183.0, 13.6, 30.4));
    m.cuboid(Paint::CraneYellow, p(183.0, -0.8, 28.4), p(223.0, 0.8, 29.8));
    // docking collars: port and starboard on the coupling ring and on the neck, one on the forebody's back
    for side in [-1.0f32, 1.0] {
        collar(&mut m, p(RING_X, side * 29.4, 8.0), Vec3::Y * side, 3.6, 3.6);
        collar(&mut m, p(354.2, side * 13.2, 4.0), Vec3::Y * side, 2.0, 3.0);
        // the lifeboats in their bays along the neck
        for x in [347.0, 356.6] {
            m.cuboid(Paint::Funnel, p(x, side * 13.2 - 0.1, 1.2), p(x + 5.0, side * 15.8, 5.4));
        }
    }
    collar(&mut m, p(418.0, 0.0, 20.3), Vec3::Z, 3.2, 2.4);
    // the two lift pods on their outriggers at the coupling ring
    for side in [-1.0f32, 1.0] {
        outrigger(&mut m, 0.0, side, 0.0, true, false);
    }
    m
}

/// The waist's tanks and their cage between `xa` and `xb`; `there` says which of the four tanks (two a side) are
/// still in it.
fn waist(m: &mut ArtMesh, x_off: f32, xa: f32, xb: f32, there: [bool; 4]) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x - x_off, y, z);
    for (i, x) in [115.0f32, 129.0].into_iter().enumerate() {
        for (j, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            if there[i * 2 + j] && x > xa && x < xb {
                ball(m, Paint::CabWhite, Paint::HullScorch, p(x, side * 19.2, 4.0), 6.4, Vec3::Z, -1.0);
                m.frustum(Paint::Funnel, p(x - 0.5, side * 19.2, 4.0), p(x + 0.5, side * 19.2, 4.0), 6.5, 6.5, 14);
                m.bar(Paint::Steel, p(x, side * 11.0, 4.0), p(x, side * 13.4, 4.0), 1.4);
            }
        }
    }
    for (y, z) in [(-26.5, -3.5), (26.5, -3.5), (-26.5, 11.5), (26.5, 11.5)] {
        m.bar(Paint::Steel, p(xa, y, z), p(xb, y, z), 0.8);
    }
    for x in [108.0f32, 122.0, 136.0] {
        if x > xa && x < xb {
            let r = ring_at(x);
            for side in [-1.0f32, 1.0] {
                m.bar(Paint::Steel, p(x, side * 26.5, -3.5), p(x, side * 26.5, 11.5), 0.6);
                m.bar(Paint::Steel, p(x, side * 26.5, 11.5), p(x, side * r.bs, r.zs + 1.0), 0.6);
                m.bar(Paint::Steel, p(x, side * 26.5, -3.5), p(x, side * r.kh, r.zk + 0.5), 0.6);
            }
        }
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

/// Where each piece of the wreck lies: its name (the Blender file's node, `wreck_glb.rs`) and its frame. The four big
/// ones have the frames of the insides that are built, turned by [`ATTITUDES`]; the thrown ones are new. Both the
/// code-built mock ([`pieces`]) and the Blender mesh are laid by these.
pub fn piece_frames() -> Vec<(&'static str, Frame)> {
    let ember = |s: f32, t: f32, dz: f32| scar_at(s).at(Vec3::new(0.0, t, scar_floor(s) + dz));
    vec![
        ("tail", lying(&TAIL_S, ATTITUDES[0].0, ATTITUDES[0].1)),
        ("hold_aft", lying(&AFT_S, ATTITUDES[1].0, ATTITUDES[1].1)),
        ("hold_fore", lying(&FORE_S, ATTITUDES[2].0, ATTITUDES[2].1)),
        // (the Bow's own frame has its c from the bottom plate: the tank top is 3 m up)
        ("bow", vetf_map_hullfall::bow::frame(vetf_map_hullfall::bow::stage_pose(0)).at(Vec3::new(0.0, 0.0, 3.0))),
        (
            "neck",
            scar_at(482.0).at(Vec3::new(0.0, 6.0, scar_floor(482.0) - 1.6)).turned(-37.0).pitched(7.0).rolled(34.0),
        ),
        ("lift_pod", scar().at(Vec3::new(372.0, 46.0, 2.6)).turned(-68.0).pitched(16.0)),
        ("tank_whole", ember(141.0, 15.0, 3.6)),
        ("tank_burst", ember(186.0, -12.0, 2.2)),
        ("tank_dome", ember(224.0, 11.0, -1.4)),
        ("cage", ember(164.0, 3.0, 0.2).turned(64.0).rolled(-12.0)),
        ("ring_arc", lying(&AFT_S, 0.0, 0.0).at(Vec3::new(AFT_S.len + 7.0, 1.0, 0.0)).rolled(5.0)),
    ]
}

/// The pieces as they will lie, in the design frame. The four big ones are drawn round the insides that are built
/// (the same frames, turned by [`ATTITUDES`]); the thrown ones are new.
pub fn pieces() -> ArtMesh {
    let mut out = ArtMesh::default();
    let frames = piece_frames();
    let at = |name: &str| frames.iter().find(|f| f.0 == name).expect("a piece's frame").1;
    let wreck = |torn: (Option<Tear>, Option<Tear>), dents: Vec<Dent>, x_off: f32, scrape: (f32, f32)| Skin {
        torn,
        dents,
        wear: 1.0,
        x_off,
        open_top: vec![(172.0, 205.0), (220.0, 233.0), (251.0, 267.0), (284.0, 332.0)],
        scrape: Some(scrape),
    };
    let tear = |depth: f32, salt: u32| Some(Tear { depth, salt });

    // the Tail: the engine block, whole at the stern, its fore shoulder torn off the waist. It slid on its keel and
    // its starboard bilge; the starboard radiators are crushed under it, one port radiator hangs bent
    let mut m = ArtMesh::default();
    let off = ENGINE.0;
    skin(
        &mut m,
        RINGS[0].x,
        106.0,
        &wreck(
            (None, tear(10.0, 11)),
            vec![
                Dent { x: 62.0, g: 3.0, len: 22.0, girth: 3.5, depth: 2.6 },
                Dent { x: 30.0, g: 20.0, len: 14.0, girth: 2.5, depth: 1.5 },
            ],
            off,
            (1.0, 4.5),
        ),
    );
    cap(&mut m, off, RINGS[0].x, -1.0, Paint::SteelDark);
    bells(&mut m, off);
    engine_fin(&mut m, off, true);
    radiator(&mut m, off, (26.0, 54.0), -1.0, 0.0);
    radiator(&mut m, off, (58.0, 90.0), -1.0, 38.0);
    radiator(&mut m, off, (26.0, 54.0), 1.0, 96.0);
    intakes(&mut m, off);
    // the waist's cage, torn off: two longerons reach on, bent
    m.bar(Paint::Steel, Vec3::new(98.0 - off, -25.0, 11.5), Vec3::new(119.0 - off, -28.5, 7.0), 0.8);
    m.bar(Paint::Steel, Vec3::new(98.0 - off, 25.0, -3.5), Vec3::new(113.0 - off, 29.0, -6.0), 0.8);
    bake(&mut out, m, &at("tail"));

    // Hold Aft: torn off the waist behind, the coupling ring still on its fore end, three hatch leaves gone
    let mut m = ArtMesh::default();
    let off = HOLD_AFT.0;
    skin(
        &mut m,
        139.0,
        RING_X,
        &wreck(
            (tear(10.0, 21), tear(3.0, 22)),
            vec![Dent { x: 197.0, g: 4.0, len: 20.0, girth: 3.0, depth: 2.2 }],
            off,
            (1.5, 4.0),
        ),
    );
    hatch(&mut m, off, HOLD_AFT, 22.5, [true, false, false, true, false]);
    for (i, door) in CARGO_DOORS[..2].iter().enumerate() {
        cargo_door(&mut m, off, *door, if i == 0 { -1.0 } else { 1.0 });
    }
    cargo_door(&mut m, off, CARGO_DOORS[1], -1.0);
    // the port outrigger still on the ring, wrenched up, its lift pod hanging on; the starboard one is gone
    outrigger(&mut m, off + 3.0, -1.0, 24.0, true, true);
    collar(&mut m, Vec3::new(RING_X - 3.0 - off, -29.4, 8.0), -Vec3::Y, 3.6, 3.6);
    bake(&mut out, m, &at("hold_aft"));

    // thrown: the starboard lift pod, on the south-east berm beside the Spine Gap, nose in the earth
    let mut m = ArtMesh::default();
    lift_pod(&mut m, Vec3::ZERO, Vec3::X, true);
    bake(&mut out, m, &at("lift_pod"));

    // Hold Fore: rolled hard onto its side, its back end at the ring broken square, its fore end torn open on the
    // Furrow, the low flank stove in
    let mut m = ArtMesh::default();
    let off = HOLD_FORE.0;
    skin(
        &mut m,
        HOLD_FORE.0,
        346.0,
        &wreck(
            (tear(2.0, 31), tear(11.5, 32)),
            vec![
                Dent { x: 283.0, g: 2.5, len: 30.0, girth: 3.0, depth: 3.2 },
                Dent { x: 315.0, g: 12.0, len: 16.0, girth: 3.0, depth: 1.6 },
            ],
            off,
            (2.5, 5.0),
        ),
    );
    hatch(&mut m, off, HOLD_FORE, 19.5, [false, true, false, false, false]);
    cargo_door(&mut m, off, CARGO_DOORS[2], -1.0);
    cargo_door(&mut m, off, CARGO_DOORS[3], -1.0);
    bake(&mut out, m, &at("hold_fore"));

    // the Bow: the forebody and the prow, torn off the neck behind, nose-down on the rim; its port drive fin gone
    let mut m = ArtMesh::default();
    skin(
        &mut m,
        364.0,
        NOSE,
        &wreck(
            (tear(9.0, 41), None),
            vec![Dent { x: 471.0, g: 22.0, len: 9.0, girth: 4.0, depth: 1.8 }],
            FOREBODY.0,
            (23.5, 4.0),
        ),
    );
    cap(&mut m, FOREBODY.0, NOSE, 1.0, Paint::HullBlue);
    fore_fins(&mut m, FOREBODY.0, true);
    bridge(&mut m, FOREBODY.0, true);
    collar(&mut m, Vec3::new(418.0 - FOREBODY.0, 0.0, 20.3), Vec3::Z, 3.2, 2.4);
    bake(&mut out, m, &at("bow"));

    // thrown: the neck, both ends torn, lying across the Furrow on its side and half buried
    let mut m = ArtMesh::default();
    let off = (NECK.0 + NECK.1) * 0.5;
    skin(
        &mut m,
        337.0,
        370.0,
        &wreck(
            (tear(7.0, 51), tear(6.0, 52)),
            vec![Dent { x: 354.0, g: 16.0, len: 7.0, girth: 5.0, depth: 2.0 }],
            off,
            (3.0, 5.0),
        ),
    );
    collar(&mut m, Vec3::new(0.2, -13.2, 4.0), -Vec3::Y, 2.0, 3.0);
    m.cuboid(Paint::Funnel, Vec3::new(2.6, -15.8, 1.2), Vec3::new(7.6, -13.1, 5.4));
    bake(&mut out, m, &at("neck"));

    // thrown: three of the waist's tanks in the Ember Field (one whole on its side, one burst open, one a dome
    // half in the ground) and a length of the cage
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::HullSoot, Paint::HullScorch, Vec3::new(0.0, 0.0, 0.0), 6.4, Vec3::new(0.3, 0.2, 1.0), -1.0);
    m.frustum(Paint::Funnel, Vec3::new(-0.6, 0.0, 0.0), Vec3::new(0.6, 0.0, 0.0), 6.5, 6.5, 14);
    bake(&mut out, m, &at("tank_whole"));
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::HullSoot, Paint::HullScorch, Vec3::ZERO, 6.4, Vec3::new(-0.8, 0.5, 0.45), -0.25);
    bake(&mut out, m, &at("tank_burst"));
    let mut m = ArtMesh::default();
    ball(&mut m, Paint::CabWhite, Paint::HullScorch, Vec3::ZERO, 6.4, Vec3::new(0.2, -0.3, 1.0), 0.15);
    bake(&mut out, m, &at("tank_dome"));
    let mut m = ArtMesh::default();
    for (y, z) in [(-7.0, 0.3), (7.0, 0.3), (-7.0, 9.0)] {
        m.bar(Paint::Steel, Vec3::new(-15.0, y, z), Vec3::new(15.0, y * 1.1, z * 0.8), 0.7);
    }
    for x in [-14.0, -5.0, 4.0, 13.0] {
        m.bar(Paint::Steel, Vec3::new(x, -7.0, 0.3), Vec3::new(x, 7.0, 0.3), 0.5);
        m.bar(Paint::Steel, Vec3::new(x, -7.0, 0.3), Vec3::new(x + 2.0, -7.0, 9.0), 0.5);
    }
    bake(&mut out, m, &at("cage"));

    // thrown: the coupling ring's upper arc, standing over the Spine Gap where the holds parted
    let mut m = ArtMesh::default();
    let r = ring_at(RING_X);
    let o = outline(&r);
    for g in 5..18 {
        let at = |g: usize| Vec3::new(0.0, o[g].x, o[g].y);
        m.bar(Paint::HullSeam, at(g), at(g + 1), 1.6);
        m.bar(Paint::Steel, at(g) + Vec3::X * 2.2, at(g + 1) + Vec3::X * 2.2, 0.8);
        m.bar(Paint::Funnel, at(g) - Vec3::X * 1.1, at(g + 1) - Vec3::X * 1.1, 0.5);
    }
    bake(&mut out, m, &at("ring_arc"));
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
            for x in [x0 + 0.5, x0 + (x1 - x0) * 0.25, (x0 + x1) * 0.5, x0 + (x1 - x0) * 0.75, x1 - 0.5] {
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

    /// Every section is a convex outline (the skin's faces and the wrap test rely on it).
    #[test]
    fn every_section_is_convex() {
        let mut x = RINGS[0].x;
        while x <= NOSE {
            let o = outline(&ring_at(x));
            for g in 0..GIRTH {
                let (a, b, c) = (o[g], o[(g + 1) % GIRTH], o[(g + 2) % GIRTH]);
                assert!((b - a).perp_dot(c - b) >= -1e-3, "X {x}: the outline turns in at girth point {}", g + 1);
            }
            x += 1.0;
        }
    }

    /// The ship has a shape, and it is one hull: the midbody is its fattest part and has the deepest keel, the
    /// engine block the tallest; the waist and the neck are narrow from above but deep from the side, so the keel
    /// runs the whole length; the bow tapers; no part is a prism (its section changes along it).
    #[test]
    fn the_ship_is_one_shaped_hull() {
        let beam = |x: f32| ring_at(x).half_beam() * 2.0;
        let depth = |x: f32| ring_at(x).zt - ring_at(x).zk;
        let ring_x = (COUPLING.0 + COUPLING.1) * 0.5;
        assert!(beam(479.5) < 12.0 && beam(467.0) < beam(400.0) - 10.0, "the bow tapers");
        assert!(beam(354.0) < 0.6 * beam(290.0), "the neck");
        assert!(beam(122.0) < 0.5 * beam(200.0), "the waist");
        assert!(beam(ring_x) > beam(52.0) + 4.0, "the midbody is the widest: {} {}", beam(ring_x), beam(52.0));
        assert!(ring_at(52.0).zt > ring_at(200.0).zt + 6.0, "the engine block is the tallest");
        assert!(ring_at(ring_x).zk < ring_at(52.0).zk - 4.0, "the midbody has the deepest keel");
        assert!(depth(200.0) > 0.85 * depth(52.0), "the midbody is nearly as deep as the block");
        assert!(depth(200.0) > depth(300.0) + 2.5, "the deck line steps down forward");
        // one keel: nowhere from the engine block to the forebody is the hull shallower than 60% of the holds
        for x in [100.0, 122.0, 140.0, 340.0, 354.0, 368.0] {
            assert!(depth(x) > 0.6 * depth(200.0), "X {x}: {} against {}", depth(x), depth(200.0));
            assert!(ring_at(x).zk < -6.5, "the keel at X {x}");
        }
        // no prisms: along each part the beam and the keel change, and every side leans in
        for (a, b) in [(22.0, 52.0), (152.0, 232.0), (252.0, 330.0), (426.0, 460.0)] {
            assert!((beam(a) - beam(b)).abs() > 1.5, "the beam between X {a} and {b}");
            assert!((ring_at(a).zk - ring_at(b).zk).abs() > 0.4, "the keel between X {a} and {b}");
        }
        for r in RINGS {
            assert!(r.bs < r.bc, "X {}: tumblehome", r.x);
        }
        assert!(NOSE <= 480.0, "shorter than round 1's 540 m");
        // budgets: the mock is small
        assert!(whole().triangles() < 60_000, "{}", whole().triangles());
        assert!(pieces().triangles() < 80_000, "{}", pieces().triangles());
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
