//! Plan geometry for LANTERN REEF: convex polygons in the design frame (x east, y north), cut and clipped, and the
//! convex prisms built on them (a footprint, a floor plane and a top plane, either of them sloped). A prism is one
//! collision brush and one piece of art, so the art draws exactly what the collision is.
//!
//! The map is round where Harbour Yard is square (domes, rings, tubes at any angle), so its brushes are general convex
//! solids: their side planes come from the footprint's edges, and the six planes of their bounding box are added as
//! bevels (the swept-box trace needs them at edges between faces that are not square to the axes).

use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};

/// Lengths below this are zero.
pub const EPS: f32 = 1e-4;

/// A convex polygon, counter-clockwise seen from above.
pub type Poly = Vec<Vec2>;

/// Twice the signed area (positive: counter-clockwise).
pub fn area2(p: &[Vec2]) -> f32 {
    (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum()
}

pub fn area(p: &[Vec2]) -> f32 {
    area2(p).abs() / 2.0
}

/// The polygon turned counter-clockwise, with repeated corners dropped.
pub fn ccw(mut p: Poly) -> Poly {
    p.dedup_by(|a, b| a.distance(*b) < EPS);
    if p.len() > 1 && p[0].distance(p[p.len() - 1]) < EPS {
        p.pop();
    }
    if area2(&p) < 0.0 {
        p.reverse();
    }
    p
}

/// An axis-aligned rectangle.
pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Poly {
    vec![Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)]
}

/// A rectangle along the segment `a`-`b`, `half` either side of it.
pub fn orect(a: Vec2, b: Vec2, half: f32) -> Poly {
    let d = (b - a).normalize_or_zero();
    let s = d.perp() * half;
    ccw(vec![a - s, b - s, b + s, a + s])
}

/// A regular polygon round `c`: `n` corners at radius `r`, the first at `phase_deg` (counter-clockwise from east).
pub fn ngon(c: Vec2, r: f32, n: usize, phase_deg: f32) -> Poly {
    (0..n)
        .map(|i| {
            let a = (phase_deg + 360.0 * i as f32 / n as f32).to_radians();
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect()
}

/// The unit vector at `deg` (counter-clockwise from east).
pub fn dir(deg: f32) -> Vec2 {
    let a = deg.to_radians();
    Vec2::new(a.cos(), a.sin())
}

/// The part of `p` on the side of the line through `a` where `(q - a) . n <= 0` (`n` points out of what is kept).
pub fn clip(p: &[Vec2], a: Vec2, n: Vec2) -> Poly {
    let mut out = Vec::with_capacity(p.len() + 1);
    for i in 0..p.len() {
        let (s, e) = (p[i], p[(i + 1) % p.len()]);
        let (ds, de) = ((s - a).dot(n), (e - a).dot(n));
        if ds <= 0.0 {
            out.push(s);
        }
        if (ds < 0.0 && de > 0.0) || (ds > 0.0 && de < 0.0) {
            out.push(s + (e - s) * (ds / (ds - de)));
        }
    }
    let out = ccw(out);
    if out.len() < 3 || area(&out) < 1e-4 { vec![] } else { out }
}

/// An edge's outward normal (unit) for a counter-clockwise polygon.
pub fn out_normal(a: Vec2, b: Vec2) -> Vec2 {
    let d = (b - a).normalize_or_zero();
    Vec2::new(d.y, -d.x)
}

/// The intersection of two convex polygons.
pub fn intersect(p: &[Vec2], q: &[Vec2]) -> Poly {
    let mut out = p.to_vec();
    for i in 0..q.len() {
        if out.is_empty() {
            break;
        }
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        out = clip(&out, a, out_normal(a, b));
    }
    out
}

/// `p` with the convex `hole` taken out, as convex pieces (none of them overlap).
pub fn subtract(p: &[Vec2], hole: &[Vec2]) -> Vec<Poly> {
    if intersect(p, hole).is_empty() {
        return vec![p.to_vec()];
    }
    let mut out = Vec::new();
    let mut rest = p.to_vec();
    for i in 0..hole.len() {
        let (a, b) = (hole[i], hole[(i + 1) % hole.len()]);
        let n = out_normal(a, b);
        // outside this edge of the hole: a piece; inside it: what is left to cut
        let piece = clip(&rest, a, -n);
        if !piece.is_empty() {
            out.push(piece);
        }
        rest = clip(&rest, a, n);
        if rest.is_empty() {
            break;
        }
    }
    out
}

/// `p` with every hole taken out.
pub fn subtract_all(p: &[Vec2], holes: &[Poly]) -> Vec<Poly> {
    let mut pieces = vec![p.to_vec()];
    for h in holes {
        pieces = pieces.iter().flat_map(|q| subtract(q, h)).collect();
    }
    pieces
}

/// The convex polygon grown by `t` on every side (its edges moved out, the corners where they meet again).
pub fn offset(p: &[Vec2], t: f32) -> Poly {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a0, a1) = (p[(i + n - 1) % n], p[i]);
            let b1 = p[(i + 1) % n];
            let (n0, n1) = (out_normal(a0, a1), out_normal(a1, b1));
            // the corner of the two moved lines: along the bisector, t / cos(half the turn)
            let m = (n0 + n1).normalize_or_zero();
            let k = t / m.dot(n0).max(0.05);
            a1 + m * k
        })
        .collect()
}

/// Whether `q` is inside the convex polygon (on an edge counts).
pub fn contains(p: &[Vec2], q: Vec2) -> bool {
    p.len() >= 3
        && (0..p.len()).all(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            (q - a).dot(out_normal(a, b)) <= 1e-4
        })
}

/// Where the ray from `o` along `d` (unit) leaves the convex polygon it starts inside: the distance.
pub fn exit(p: &[Vec2], o: Vec2, d: Vec2) -> Option<f32> {
    let mut best: Option<f32> = None;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let n = out_normal(a, b);
        let den = d.dot(n);
        if den <= 1e-6 {
            continue;
        }
        let t = (a - o).dot(n) / den;
        if t >= -1e-4 && best.is_none_or(|b| t < b) {
            best = Some(t);
        }
    }
    best
}

/// The polygon's centre (the mean of its corners).
pub fn centre(p: &[Vec2]) -> Vec2 {
    p.iter().copied().sum::<Vec2>() / p.len().max(1) as f32
}

// ---------------------------------------------------------------------------------------------- prisms

/// A plane over the plan: `z` at the point `at`, rising by `grad` a metre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slope {
    pub at: Vec2,
    pub z: f32,
    pub grad: Vec2,
}

impl Slope {
    pub const fn flat(z: f32) -> Self {
        Self { at: Vec2::ZERO, z, grad: Vec2::ZERO }
    }

    /// From `z0` at `a` to `z1` at `b`, level across.
    pub fn between(a: Vec2, z0: f32, b: Vec2, z1: f32) -> Self {
        let d = b - a;
        Self { at: a, z: z0, grad: d * ((z1 - z0) / d.length_squared().max(1e-6)) }
    }

    pub fn at(&self, p: Vec2) -> f32 {
        self.z + self.grad.dot(p - self.at)
    }

    pub fn is_flat(&self) -> bool {
        self.grad.length_squared() < 1e-12
    }

    pub fn lifted(self, dz: f32) -> Self {
        Self { z: self.z + dz, ..self }
    }
}

/// A convex prism: a footprint between a bottom and a top plane. One brush, one piece of art.
#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub pts: Poly,
    pub bottom: Slope,
    pub top: Slope,
}

impl Prism {
    pub fn flat(pts: Poly, z0: f32, z1: f32) -> Self {
        Self { pts: ccw(pts), bottom: Slope::flat(z0), top: Slope::flat(z1) }
    }

    pub fn sloped(pts: Poly, bottom: Slope, top: Slope) -> Self {
        Self { pts: ccw(pts), bottom, top }
    }

    /// Whether it is worth a brush: a real footprint, the top never under the bottom, and some height somewhere (a
    /// wedge, a ramp's first step, has none along its thin edge).
    pub fn is_solid(&self) -> bool {
        let h = |p: &Vec2| self.top.at(*p) - self.bottom.at(*p);
        self.pts.len() >= 3
            && area(&self.pts) > 1e-3
            && self.pts.iter().all(|p| h(p) > -1e-3)
            && self.pts.iter().any(|p| h(p) > 1e-2)
    }

    /// Its corners in the design frame: the bottom ring, then the top ring.
    pub fn corners(&self) -> (Vec<Vec3>, Vec<Vec3>) {
        let lo = self.pts.iter().map(|p| p.extend(self.bottom.at(*p))).collect();
        let hi = self.pts.iter().map(|p| p.extend(self.top.at(*p))).collect();
        (lo, hi)
    }

    /// The design-frame bounds.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (lo, hi) = self.corners();
        let all = lo.iter().chain(hi.iter());
        let mut a = Vec3::splat(f32::INFINITY);
        let mut b = Vec3::splat(f32::NEG_INFINITY);
        for p in all {
            a = a.min(*p);
            b = b.max(*p);
        }
        (a, b)
    }

    /// The same prism moved by `d` (design frame).
    pub fn moved(&self, d: Vec3) -> Self {
        let m = |s: Slope| Slope { at: s.at + d.truncate(), z: s.z + d.z, ..s };
        Self { pts: self.pts.iter().map(|p| *p + d.truncate()).collect(), bottom: m(self.bottom), top: m(self.top) }
    }

    /// Whether the footprint is an axis-aligned rectangle with flat ends (a plain box).
    fn is_box(&self) -> bool {
        self.bottom.is_flat()
            && self.top.is_flat()
            && self.pts.len() == 4
            && (0..4).all(|i| {
                let d = self.pts[(i + 1) % 4] - self.pts[i];
                d.x.abs() < 1e-5 || d.y.abs() < 1e-5
            })
    }

    /// The collision brush (Bevy frame).
    pub fn brush(&self, kind: BrushKind, look: Look) -> Brush {
        let (a, b) = self.bounds();
        let (min, max) = (Vec3::new(a.x, a.z, -b.y), Vec3::new(b.x, b.z, -a.y));
        if self.is_box() {
            return Brush::cuboid(min, max, kind).with_look(look);
        }
        // a design-frame plane n . p = d is the Bevy plane (n.x, n.z, -n.y) . q = d
        let bevy = |n: Vec3, d: f32| Plane { normal: Vec3::new(n.x, n.z, -n.y), dist: d };
        let mut planes = Vec::with_capacity(self.pts.len() + 8);
        let n = self.pts.len();
        for i in 0..n {
            let (p, q) = (self.pts[i], self.pts[(i + 1) % n]);
            let o = out_normal(p, q);
            planes.push(bevy(o.extend(0.0), o.dot(p)));
        }
        let plane_of = |s: Slope, up: bool| {
            let k = Vec3::new(-s.grad.x, -s.grad.y, 1.0);
            let len = k.length();
            let d = (s.z - s.grad.dot(s.at)) / len;
            if up { bevy(k / len, d) } else { bevy(-k / len, -d) }
        };
        planes.push(plane_of(self.top, true));
        planes.push(plane_of(self.bottom, false));
        // the bounding box's planes as bevels
        planes.extend([
            Plane { normal: Vec3::X, dist: max.x },
            Plane { normal: Vec3::NEG_X, dist: -min.x },
            Plane { normal: Vec3::Y, dist: max.y },
            Plane { normal: Vec3::NEG_Y, dist: -min.y },
            Plane { normal: Vec3::Z, dist: max.z },
            Plane { normal: Vec3::NEG_Z, dist: -min.z },
        ]);
        let ramp = (!self.top.is_flat()).then(|| {
            let g = self.top.grad.normalize_or_zero();
            Vec3::new(g.x, 0.0, -g.y)
        });
        Brush { planes, min, max, kind, look, ramp, phys: None }
    }
}

/// The interval (metres along `a`-`b`, from `a`) where the segment lies inside the strip of half-width `half` round
/// the ray from `o` along `d`, on its forward side.
pub fn strip_span(a: Vec2, b: Vec2, o: Vec2, d: Vec2, half: f32) -> Option<(f32, f32)> {
    let len = a.distance(b);
    let u = (b - a) / len.max(1e-6);
    // the lateral offset from the ray's line, linear along the segment
    let l0 = d.perp_dot(a - o);
    let dl = d.perp_dot(u);
    let (s0, s1) = if dl.abs() < 1e-6 {
        if l0.abs() <= half { (0.0, len) } else { return None }
    } else {
        let (x, y) = ((-half - l0) / dl, (half - l0) / dl);
        (x.min(y), x.max(y))
    };
    let (s0, s1) = (s0.max(0.0), s1.min(len));
    if s1 - s0 < 1e-3 {
        return None;
    }
    let mid = a + u * ((s0 + s1) / 2.0);
    ((mid - o).dot(d) > 0.0).then_some((s0, s1))
}

/// The wall piece on the inner edge `a`-`b` (outer edge `oa`-`ob`) between `s0` and `s1` metres along it: the quad
/// cut square to the edge.
pub fn panel(a: Vec2, b: Vec2, oa: Vec2, ob: Vec2, s0: f32, s1: f32) -> Poly {
    let quad = ccw(vec![a, b, ob, oa]);
    let u = (b - a).normalize_or_zero();
    let mut p = clip(&quad, a + u * s1, u);
    if !p.is_empty() {
        p = clip(&p, a + u * s0, -u);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtract_and_offset_keep_the_area() {
        let sq = rect(0.0, 0.0, 10.0, 10.0);
        let hole = orect(Vec2::new(-2.0, 5.0), Vec2::new(12.0, 5.0), 1.0);
        let pieces = subtract(&sq, &hole);
        let a: f32 = pieces.iter().map(|p| area(p)).sum();
        assert!((a - 80.0).abs() < 1e-2, "{a}");
        for p in &pieces {
            assert!(intersect(p, &hole).is_empty());
        }
        let g = offset(&ngon(Vec2::ZERO, 10.0, 8, 0.0), 1.0);
        let apothem = |p: &[Vec2]| (p[0] + p[1]).length() / 2.0;
        assert!((apothem(&g) - apothem(&ngon(Vec2::ZERO, 10.0, 8, 0.0)) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_sloped_prism_is_a_walkable_brush() {
        use crate::movement::collision::CollisionWorld;
        let p = Prism::sloped(
            orect(Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0), 1.5),
            Slope::flat(0.0),
            Slope::between(Vec2::ZERO, 0.0, Vec2::new(10.0, 10.0), 5.0),
        );
        let mut w = CollisionWorld::default();
        w.push(p.brush(BrushKind::Solid, Look::Concrete));
        // half-way along it the surface is 2.5 m up (Bevy frame: design (5, 5) is (5, _, -5))
        let t = w.trace_box(Vec3::new(5.0, 10.0, -5.0), Vec3::new(5.0, -1.0, -5.0), Vec3::ZERO);
        assert!((t.end.y - 2.5).abs() < 0.01 && t.normal.y > 0.8, "{t:?}");
        // and beside it nothing
        assert!(!w.trace_box(Vec3::new(5.0, 10.0, -9.0), Vec3::new(5.0, -1.0, -9.0), Vec3::ZERO).hit());
    }

    #[test]
    fn strips_cut_the_right_part_of_an_edge() {
        // an edge at x = 10 from y -5 to 5; a strip east along y = 0, half 2: y -2..2 is 3..7 m along the edge
        let s = strip_span(Vec2::new(10.0, -5.0), Vec2::new(10.0, 5.0), Vec2::ZERO, Vec2::X, 2.0).unwrap();
        assert!((s.0 - 3.0).abs() < 1e-4 && (s.1 - 7.0).abs() < 1e-4, "{s:?}");
        assert!(strip_span(Vec2::new(-10.0, -5.0), Vec2::new(-10.0, 5.0), Vec2::ZERO, Vec2::X, 2.0).is_none());
    }
}
