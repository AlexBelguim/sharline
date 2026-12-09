//! Building blocks for HULLFALL's dressing. Everything on the wreck lies in rolled and pitched frames, so the dressing
//! is built in a solid's own frame, axis-aligned there (as if its local coordinates were design coordinates, so the
//! harbour kit's shapes and props work unchanged), and then baked into the map's mesh by that frame ([`bake`]).
//!
//! [`Face`] is one face of a local box, with the shapes laid on it (plates, strips, rings) measured out of it, so
//! nothing laid on a face shares its plane.

use crate::harbour::Paint;
use crate::harbour::kit::merge;
use crate::harbour::mesh::{ArtMesh, hash01, to_bevy, to_design};
use bevy::math::Vec3;
use vetf_map_hullfall::geom::{Frame, Shape};

/// Adds `w`, built in `f`'s local coordinates, to `m` where `f` puts it.
pub fn bake(m: &mut ArtMesh, mut w: ArtMesh, f: &Frame) {
    if *f != Frame::WORLD {
        for p in w.parts.values_mut() {
            for v in &mut p.positions {
                *v = to_bevy(f.p(to_design(Vec3::from_array(*v)))).to_array();
            }
            for n in &mut p.normals {
                *n = to_bevy(f.dir(to_design(Vec3::from_array(*n)))).to_array();
            }
        }
    }
    merge(m, w);
}

/// Whether two frames are the same.
pub fn same_frame(a: &Frame, b: &Frame) -> bool {
    (a.o - b.o).length() < 1e-3 && (a.u - b.u).length() < 1e-4 && (a.v - b.v).length() < 1e-4
}

/// A box's local bounds (`None` for other shapes).
pub fn box_of(s: &Shape) -> Option<(Vec3, Vec3)> {
    match *s {
        Shape::Box { lo, hi } => Some((lo, hi)),
        _ => None,
    }
}

/// A 0..1 value from a few numbers (steady from build to build).
pub fn h3(a: f32, b: f32, salt: u32) -> f32 {
    hash01(a, b, salt)
}

/// A convex polygon `pts` (in order round, in a plane whose normal is `n`) made solid from `t0` to `t1` along `n`.
pub fn plate(w: &mut ArtMesh, paint: Paint, pts: &[Vec3], n: Vec3, t0: f32, t1: f32) {
    if pts.len() < 3 {
        return;
    }
    let n = n.normalize();
    let a: Vec<Vec3> = pts.iter().map(|p| *p + n * t0).collect();
    let b: Vec<Vec3> = pts.iter().map(|p| *p + n * t1).collect();
    w.poly(paint, &a, -n);
    w.poly(paint, &b, n);
    let c = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        let side = (pts[j] - pts[i]).cross(n).normalize_or_zero();
        let side = if side.dot((pts[i] + pts[j]) * 0.5 - c) < 0.0 { -side } else { side };
        w.poly(paint, &[a[i], a[j], b[j], b[i]], side);
    }
}

/// A cable or hose sagging from `a` to `b` by `droop` at its middle, `segs` straight pieces of width `wd`.
pub fn cable(w: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, droop: f32, wd: f32, segs: usize) {
    let at = |k: f32| a + (b - a) * k - Vec3::Z * droop * 4.0 * k * (1.0 - k);
    for i in 0..segs {
        let (k0, k1) = (i as f32 / segs as f32, (i + 1) as f32 / segs as f32);
        w.bar(paint, at(k0), at(k1), wd);
    }
}

/// One face of a local box: its normal along axis `k` (0 x, 1 y, 2 z) with `sign`, its plane, and its two in-face axes
/// `u` and `v` with their extent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub k: usize,
    pub sign: f32,
    pub plane: f32,
    pub u: usize,
    pub v: usize,
    pub u0: f32,
    pub u1: f32,
    pub v0: f32,
    pub v1: f32,
}

impl Face {
    /// The face of the box `lo..hi` facing `sign` along axis `k`. For walls (k 0 or 1) `v` is z; on a floor or roof
    /// (k = 2) `u` is x and `v` is y.
    pub fn of(lo: Vec3, hi: Vec3, k: usize, sign: f32) -> Face {
        let (u, v) = match k {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let plane = if sign > 0.0 { hi[k] } else { lo[k] };
        Face { k, sign, plane, u, v, u0: lo[u], u1: hi[u], v0: lo[v], v1: hi[v] }
    }

    /// The local point at `(u, v)`, `d` out of the face.
    pub fn p(&self, u: f32, v: f32, d: f32) -> Vec3 {
        let mut p = Vec3::ZERO;
        p[self.k] = self.plane + self.sign * d;
        p[self.u] = u;
        p[self.v] = v;
        p
    }

    /// The outward normal.
    pub fn n(&self) -> Vec3 {
        let mut n = Vec3::ZERO;
        n[self.k] = self.sign;
        n
    }

    /// The unit direction of `u` (and of `v`).
    pub fn du(&self) -> Vec3 {
        let mut d = Vec3::ZERO;
        d[self.u] = 1.0;
        d
    }

    pub fn dv(&self) -> Vec3 {
        let mut d = Vec3::ZERO;
        d[self.v] = 1.0;
        d
    }

    /// A box laid on the face: `u0..u1` x `v0..v1`, from `d0` to `d1` out of it.
    ///
    /// A box laid flat on the face (`d0` = 0, `d1` out of it) has no back face (it would lie in the face's plane, where
    /// whatever butts against the surface has its own faces), its foot is kept a little inside its extent along the
    /// face (by paint, so two things laid side by side to one edge never share a side's plane) and its sides are
    /// bevelled in to its top.
    pub fn bx(&self, w: &mut ArtMesh, paint: Paint, u0: f32, v0: f32, u1: f32, v1: f32, d0: f32, d1: f32) {
        self.laid(w, paint, u0, v0, u1, v1, d0, d1, true);
    }

    /// A hull plate: [`Face::bx`]'s top alone (its sides are a few centimetres of chamfer, which at a plate's size no
    /// one sees, and a plate's ten triangles become two: the hulls are plated all over).
    pub fn plate(&self, w: &mut ArtMesh, paint: Paint, u0: f32, v0: f32, u1: f32, v1: f32, d1: f32) {
        self.laid(w, paint, u0, v0, u1, v1, 0.0, d1, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn laid(&self, w: &mut ArtMesh, paint: Paint, u0: f32, v0: f32, u1: f32, v1: f32, d0: f32, d1: f32, sides: bool) {
        if d0.abs() > 1e-5 || d1 < 0.0 {
            let (a, b) = (self.p(u0, v0, d0), self.p(u1, v1, d1));
            w.cuboid(paint, a.min(b), a.max(b));
            return;
        }
        let (u0, u1, v0, v1) = (u0.min(u1), u0.max(u1), v0.min(v1), v0.max(v1));
        if u1 - u0 < 1e-4 || v1 - v0 < 1e-4 || d1 < 1e-5 {
            return;
        }
        // each paint its own distance in from the edges, so two laid side by side to one edge never share a side
        let e = 0.0015 + 0.0025 * inset_rank(paint) as f32;
        let (u0, u1) = if u1 - u0 > 4.0 * e { (u0 + e, u1 - e) } else { (u0, u1) };
        let (v0, v1) = if v1 - v0 > 4.0 * e { (v0 + e, v1 - e) } else { (v0, v1) };
        // the sides bevelled in to the top: a chamfer the light catches, and a slope no wall's face can share
        // (each paint its own slope too, so no two paints' chamfers lie in one plane)
        let slope = 0.45 + 0.07 * inset_rank(paint) as f32;
        let bu = (d1 * slope).min((u1 - u0) * 0.25);
        let bv = (d1 * slope).min((v1 - v0) * 0.25);
        let (tu0, tu1, tv0, tv1) = (u0 + bu, u1 - bu, v0 + bv, v1 - bv);
        let n = self.n();
        // the top, cut in tiles of at most 8 m (a detail paint's depth bias stays fine at any distance)
        let (nu, nv) = (((tu1 - tu0) / 8.0).ceil().max(1.0) as usize, ((tv1 - tv0) / 8.0).ceil().max(1.0) as usize);
        for i in 0..nu {
            for j in 0..nv {
                let (a0, a1) =
                    (tu0 + (tu1 - tu0) * i as f32 / nu as f32, tu0 + (tu1 - tu0) * (i + 1) as f32 / nu as f32);
                let (b0, b1) =
                    (tv0 + (tv1 - tv0) * j as f32 / nv as f32, tv0 + (tv1 - tv0) * (j + 1) as f32 / nv as f32);
                w.poly(paint, &[self.p(a0, b0, d1), self.p(a1, b0, d1), self.p(a1, b1, d1), self.p(a0, b1, d1)], n);
            }
        }
        if !sides {
            return;
        }
        // the four sides, from the foot's edge to the top's
        let (du, dv) = (self.du(), self.dv());
        let foot = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
        let top = [(tu0, tv0), (tu1, tv0), (tu1, tv1), (tu0, tv1)];
        for (k, out) in [-dv, du, dv, -du].into_iter().enumerate() {
            let (a, b) = (k, (k + 1) % 4);
            let q = [
                self.p(foot[a].0, foot[a].1, 0.0),
                self.p(foot[b].0, foot[b].1, 0.0),
                self.p(top[b].0, top[b].1, d1),
                self.p(top[a].0, top[a].1, d1),
            ];
            w.poly(paint, &q, out + n * 0.5);
        }
    }

    /// A round boss (a porthole's ring, a bolt, a dish) at `(u, v)`: `r` across, from `d0` to `d1` out of the face.
    pub fn disc(&self, w: &mut ArtMesh, paint: Paint, u: f32, v: f32, r: f32, d0: f32, d1: f32, sides: u32) {
        w.prism(paint, self.p(u, v, d0), self.p(u, v, d1), r, sides);
    }

    /// Whether the face covers `(u, v)` with `m` to spare.
    pub fn covers(&self, u: f32, v: f32, m: f32) -> bool {
        u >= self.u0 + m && u <= self.u1 - m && v >= self.v0 + m && v <= self.v1 - m
    }
}

/// A flat triangle of torn plate on face `f`: its base from `a` to `b` (in-face (u, v)), its tip at `tip`, `t0..t1`
/// out of the face.
pub fn tooth(w: &mut ArtMesh, paint: Paint, f: &Face, a: (f32, f32), b: (f32, f32), tip: (f32, f32), t0: f32, t1: f32) {
    let pts = [f.p(a.0, a.1, 0.0), f.p(b.0, b.1, 0.0), f.p(tip.0, tip.1, 0.0)];
    plate(w, paint, &pts, f.n(), t0, t1);
}

/// A small pixel font (3 x 5) for hull markings: each glyph as five rows of three bits, the top row first.
pub fn glyph(c: char) -> [u8; 5] {
    match c {
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b011, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        _ => [0; 5],
    }
}

/// Text in [`glyph`]s on face `f`, starting at `(u, v)` (its bottom left), pixels `px` big, `d0..d1` out of the face.
/// `dir` is +1 when the text reads along +u seen from outside the face, else -1. Pixels that would leave the face are
/// left out.
pub fn text(w: &mut ArtMesh, paint: Paint, f: &Face, s: &str, u: f32, v: f32, px: f32, dir: f32, d0: f32, d1: f32) {
    for (i, c) in s.chars().enumerate() {
        let g = glyph(c);
        let cu = u + dir * i as f32 * 4.0 * px;
        for (row, bits) in g.iter().enumerate() {
            for col in 0..3 {
                if bits & (0b100 >> col) == 0 {
                    continue;
                }
                let pu = cu + dir * col as f32 * px;
                let pv = v + (4 - row) as f32 * px;
                let (ua, ub) = if dir > 0.0 { (pu, pu + px) } else { (pu - px, pu) };
                if ua < f.u0 || ub > f.u1 || pv < f.v0 || pv + px > f.v1 {
                    continue;
                }
                f.bx(w, paint, ua, pv, ub, pv + px, d0, d1);
            }
        }
    }
}

/// A paint's place in the order of insets ([`Face::bx`]): the paints laid edge to edge on the hulls and the cabins
/// each have their own; the rest take one by their colour.
fn inset_rank(paint: Paint) -> u32 {
    match paint {
        Paint::HullBlue => 0,
        Paint::CabWhite => 1,
        Paint::HullSoot => 2,
        Paint::HullScorch => 3,
        Paint::HullSeam => 4,
        Paint::EmergencyRed => 5,
        Paint::Steel => 6,
        Paint::SteelDark => 7,
        Paint::Funnel => 8,
        Paint::Trim => 9,
        Paint::WoodDark => 10,
        Paint::LineYellow => 11,
        _ => {
            let [r, g, b] = paint.srgb();
            (r as u32 * 7 + g as u32 * 3 + b as u32) % 12
        }
    }
}
