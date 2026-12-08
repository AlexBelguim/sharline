//! Geometry helpers for HOLLOW SUN: the river's centreline (the gorge is built as offsets of it, as in
//! `design/maps/canyon_reactor/src/layout.py`), polygons, and convex brushes that need not be axis-aligned.

use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

/// The river's centreline below the dam, north to south, with the water's height (layout.py `RIVER`).
pub const RIVER: [(f32, f32, f32); 14] = [
    (546.0, 752.0, 0.0),
    (545.0, 700.0, 0.0),
    (585.0, 645.0, -0.2),
    (640.0, 590.0, -0.4),
    (705.0, 540.0, -0.6),
    (758.0, 470.0, -0.8),
    (775.0, 400.0, -1.0),
    (755.0, 330.0, -1.2),
    (700.0, 278.0, -1.5),
    (620.0, 242.0, -1.8),
    (540.0, 205.0, -2.0),
    (478.0, 150.0, -2.3),
    (442.0, 80.0, -2.6),
    (425.0, 0.0, -3.0),
];

/// Samples per centreline segment (layout.py `smooth`).
pub const N_SMOOTH: usize = 12;

/// Catmull-Rom through the river's points, [`N_SMOOTH`] samples a segment (layout.py `smooth`).
pub fn centreline() -> &'static [Vec2] {
    static C: OnceLock<Vec<Vec2>> = OnceLock::new();
    C.get_or_init(|| {
        let p: Vec<Vec2> = RIVER.iter().map(|&(x, y, _)| Vec2::new(x, y)).collect();
        let mut q = vec![p[0] * 2.0 - p[1]];
        q.extend(&p);
        q.push(p[p.len() - 1] * 2.0 - p[p.len() - 2]);
        let mut out = Vec::new();
        for i in 1..q.len() - 2 {
            let (p0, p1, p2, p3) = (q[i - 1], q[i], q[i + 1], q[i + 2]);
            for k in 0..N_SMOOTH {
                let t = k as f32 / N_SMOOTH as f32;
                let (t2, t3) = (t * t, t * t * t);
                out.push(
                    0.5 * ((2.0 * p1)
                        + (-p0 + p2) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3),
                );
            }
        }
        out.push(q[q.len() - 2]);
        out
    })
}

/// Where a point lies against the gorge: `u` along the river (in units of [`RIVER`]'s points), `d` across it
/// (metres, east positive), and whether it lies north of the centreline's start (beyond the dam).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GorgePos {
    pub u: f32,
    pub d: f32,
    pub north: bool,
}

/// The nearest point of the centreline to `p`.
pub fn gorge_pos(p: Vec2) -> GorgePos {
    let c = centreline();
    let mut best = f32::INFINITY;
    let mut out = GorgePos { u: 0.0, d: 0.0, north: false };
    for i in 0..c.len() - 1 {
        let (a, b) = (c[i], c[i + 1]);
        let ab = b - a;
        let l2 = ab.length_squared();
        let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
        let q = a + ab * t;
        let d2 = (p - q).length_squared();
        if d2 < best {
            best = d2;
            let east = Vec2::new(-ab.y, ab.x) / l2.sqrt();
            out.u = (i as f32 + t) / N_SMOOTH as f32;
            out.d = (p - q).dot(east);
        }
    }
    let t0 = (c[1] - c[0]).normalize();
    out.north = (p - c[0]).dot(t0) < 0.0;
    out
}

/// A point `off` metres east (west if negative) of the centreline at `u`, and the river's direction there.
pub fn gorge_point(u: f32, off: f32) -> (Vec2, Vec2) {
    let c = centreline();
    let k = (u * N_SMOOTH as f32).clamp(0.0, (c.len() - 1) as f32 - 1e-4);
    let i = k.floor() as usize;
    let f = k - i as f32;
    let (a, b) = (c[i], c[i + 1]);
    let t = (b - a).normalize();
    (a + (b - a) * f + Vec2::new(-t.y, t.x) * off, t)
}

/// Linear in `u` between per-point values (layout.py `interp`).
pub fn along(vals: &[f32], u: f32) -> f32 {
    let i = (u.floor().max(0.0) as usize).min(vals.len() - 2);
    let f = (u - i as f32).clamp(0.0, 1.0);
    vals[i] + (vals[i + 1] - vals[i]) * f
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Distance from `p` to a closed polygon's edges, negative inside.
pub fn poly_dist(p: Vec2, poly: &[Vec2]) -> f32 {
    let mut best = f32::INFINITY;
    let mut inside = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        best = best.min(p.distance(a + ab * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    if inside { -best } else { best }
}

/// Distance from `p` to the polyline `pts` (x, y), the parameter of the nearest point along it (segment index plus
/// fraction), and that segment's fraction.
pub fn polyline_nearest(p: Vec2, pts: &[Vec2]) -> (f32, usize, f32) {
    let mut best = (f32::INFINITY, 0, 0.0);
    for i in 0..pts.len() - 1 {
        let (a, b) = (pts[i], pts[i + 1]);
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let d = p.distance(a + ab * t);
        if d < best.0 {
            best = (d, i, t);
        }
    }
    best
}

/// A plane over the design frame: `z = a + b x + c y`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZPlane {
    pub a: f32,
    pub b: f32,
    pub c: f32,
}

impl ZPlane {
    pub const fn flat(z: f32) -> Self {
        Self { a: z, b: 0.0, c: 0.0 }
    }

    /// The plane through `p0` and rising along `dir` (unit, design xy) by `slope` (dz per metre).
    pub fn sloped(p0: Vec3, dir: Vec2, slope: f32) -> Self {
        let (b, c) = (dir.x * slope, dir.y * slope);
        Self { a: p0.z - b * p0.x - c * p0.y, b, c }
    }

    /// The plane through three points.
    pub fn through(p: [Vec3; 3]) -> Self {
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        let n = if n.z < 0.0 { -n } else { n };
        let (b, c) = (-n.x / n.z, -n.y / n.z);
        Self { a: p[0].z - b * p[0].x - c * p[0].y, b, c }
    }

    pub fn at(&self, x: f32, y: f32) -> f32 {
        self.a + self.b * x + self.c * y
    }
}

/// A convex solid: a convex footprint (design x, y, either winding) between a bottom and a top plane. The art draws
/// exactly this.
#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub poly: Vec<Vec2>,
    pub bottom: ZPlane,
    pub top: ZPlane,
}

impl Prism {
    pub fn new(poly: Vec<Vec2>, z0: f32, z1: f32) -> Self {
        Self::sloped(poly, ZPlane::flat(z0), ZPlane::flat(z1))
    }

    pub fn sloped(mut poly: Vec<Vec2>, bottom: ZPlane, top: ZPlane) -> Self {
        // counter-clockwise from above
        let area: f32 = (0..poly.len()).map(|i| poly[i].perp_dot(poly[(i + 1) % poly.len()])).sum();
        if area < 0.0 {
            poly.reverse();
        }
        Self { poly, bottom, top }
    }

    /// A rectangle between flat heights.
    pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32, z0: f32, z1: f32) -> Self {
        Self::new(vec![Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)], z0, z1)
    }

    /// A box of `len` x `wid` centred on `c`, its length along `dir`.
    pub fn oriented(c: Vec2, dir: Vec2, len: f32, wid: f32, z0: f32, z1: f32) -> Self {
        let d = dir.normalize() * len / 2.0;
        let s = Vec2::new(-dir.y, dir.x).normalize() * wid / 2.0;
        Self::new(vec![c - d - s, c + d - s, c + d + s, c - d + s], z0, z1)
    }

    /// A bar of width `wid` from `a` to `b` (plan), between flat heights.
    pub fn bar(a: Vec2, b: Vec2, wid: f32, z0: f32, z1: f32) -> Self {
        Self::oriented((a + b) / 2.0, b - a, a.distance(b), wid, z0, z1)
    }

    /// A regular polygon of `sides` round `c`.
    pub fn round(c: Vec2, r: f32, sides: usize, z0: f32, z1: f32) -> Self {
        let poly = (0..sides)
            .map(|i| {
                let t = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
                c + Vec2::new(t.cos(), t.sin()) * r
            })
            .collect();
        Self::new(poly, z0, z1)
    }

    /// Whether every side is axis-aligned and both planes flat (an ordinary box).
    pub fn is_box(&self) -> bool {
        self.poly.len() == 4
            && self.bottom.b == 0.0
            && self.bottom.c == 0.0
            && self.top.b == 0.0
            && self.top.c == 0.0
            && (0..4).all(|i| {
                let d = self.poly[(i + 1) % 4] - self.poly[i];
                d.x.abs() < 1e-5 || d.y.abs() < 1e-5
            })
    }

    /// The corners in the design frame: bottom ring then top ring, the footprint's order.
    pub fn corners(&self) -> (Vec<Vec3>, Vec<Vec3>) {
        let lo = self.poly.iter().map(|p| Vec3::new(p.x, p.y, self.bottom.at(p.x, p.y))).collect();
        let hi = self.poly.iter().map(|p| Vec3::new(p.x, p.y, self.top.at(p.x, p.y))).collect();
        (lo, hi)
    }

    /// The prism moved by `d` (design metres).
    pub fn moved(&self, d: Vec3) -> Prism {
        let shift = |p: ZPlane| ZPlane { a: p.a + d.z - p.b * d.x - p.c * d.y, ..p };
        Prism {
            poly: self.poly.iter().map(|p| *p + Vec2::new(d.x, d.y)).collect(),
            bottom: shift(self.bottom),
            top: shift(self.top),
        }
    }

    /// Design-frame bounds.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (lo, hi) = self.corners();
        let mut a = Vec3::splat(f32::INFINITY);
        let mut b = Vec3::splat(f32::NEG_INFINITY);
        for p in lo.iter().chain(&hi) {
            a = a.min(*p);
            b = b.max(*p);
        }
        (a, b)
    }

    /// Whether the design point `p` is inside (shrunk by `eps`).
    pub fn contains(&self, p: Vec3, eps: f32) -> bool {
        let n = self.poly.len();
        (0..n).all(|i| {
            let (a, b) = (self.poly[i], self.poly[(i + 1) % n]);
            (b - a).perp_dot(Vec2::new(p.x, p.y) - a) > eps * (b - a).length()
        }) && p.z > self.bottom.at(p.x, p.y) + eps
            && p.z < self.top.at(p.x, p.y) - eps
    }

    /// The collision brush (Bevy frame), with axial bevels when a side or plane is not axial.
    pub fn brush(&self, kind: BrushKind, look: Look) -> Brush {
        let (lo, hi) = self.bounds();
        let (min, max) = (Vec3::new(lo.x, lo.z, -hi.y), Vec3::new(hi.x, hi.z, -lo.y));
        if self.is_box() {
            return Brush::cuboid(min, max, kind).with_look(look);
        }
        let mut planes = Vec::new();
        let n = self.poly.len();
        for i in 0..n {
            let (a, b) = (self.poly[i], self.poly[(i + 1) % n]);
            let e = (b - a).normalize();
            let out = Vec2::new(e.y, -e.x);
            planes.push(Plane { normal: Vec3::new(out.x, 0.0, -out.y), dist: out.dot(a) });
        }
        let top = Vec3::new(-self.top.b, 1.0, self.top.c);
        let l = top.length();
        planes.push(Plane { normal: top / l, dist: self.top.a / l });
        let bot = Vec3::new(self.bottom.b, -1.0, -self.bottom.c);
        let l = bot.length();
        planes.push(Plane { normal: bot / l, dist: -self.bottom.a / l });
        for (normal, dist) in [
            (Vec3::X, max.x),
            (Vec3::NEG_X, -min.x),
            (Vec3::Y, max.y),
            (Vec3::NEG_Y, -min.y),
            (Vec3::Z, max.z),
            (Vec3::NEG_Z, -min.z),
        ] {
            if !planes.iter().any(|p| p.normal.dot(normal) > 0.9999) {
                planes.push(Plane { normal, dist });
            }
        }
        Brush { planes, min, max, kind, look, ramp: None, phys: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centreline_runs_through_the_river_points() {
        let c = centreline();
        assert_eq!(c.len(), (RIVER.len() - 1) * N_SMOOTH + 1);
        for (k, &(x, y, _)) in RIVER.iter().enumerate() {
            assert!(c[k * N_SMOOTH].distance(Vec2::new(x, y)) < 1e-3);
        }
        let g = gorge_pos(Vec2::new(545.0 + 30.0, 700.0));
        // off the dam's bend the nearest centreline point is a little downstream
        assert!((g.u - 1.0).abs() < 0.35 && g.d > 20.0 && !g.north, "{g:?}");
        assert!(gorge_pos(Vec2::new(546.0, 800.0)).north);
        let (p, _) = gorge_point(1.0, 0.0);
        assert!(p.distance(Vec2::new(545.0, 700.0)) < 1e-3);
    }

    #[test]
    fn a_turned_prism_is_solid_inside_only() {
        let p = Prism::oriented(Vec2::new(10.0, 10.0), Vec2::new(1.0, 1.0), 6.0, 2.0, 0.0, 3.0);
        let b = p.brush(BrushKind::Solid, Look::Concrete);
        let mut w = crate::movement::collision::CollisionWorld::default();
        w.push(b);
        // a ray down onto its middle hits its top; one beside its corner of the bounding box misses
        let bevy = |x: f32, y: f32, z: f32| Vec3::new(x, z, -y);
        assert!(!w.line_of_sight(bevy(10.0, 10.0, 5.0), bevy(10.0, 10.0, 1.0)));
        assert!(w.line_of_sight(bevy(7.9, 12.1, 5.0), bevy(7.9, 12.1, 1.0)));
        assert!(p.contains(Vec3::new(10.0, 10.0, 1.0), 0.01) && !p.contains(Vec3::new(7.9, 12.1, 1.0), 0.01));
        // a sloped top
        let s = Prism::sloped(
            vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(10.0, 4.0), Vec2::new(0.0, 4.0)],
            ZPlane::flat(0.0),
            ZPlane::sloped(Vec3::new(0.0, 0.0, 1.0), Vec2::X, 0.5),
        );
        let mut w = crate::movement::collision::CollisionWorld::default();
        w.push(s.brush(BrushKind::Solid, Look::Concrete));
        let t = w.trace_box(bevy(8.0, 2.0, 9.0), bevy(8.0, 2.0, 0.0), Vec3::ZERO);
        assert!((t.end.y - 5.0).abs() < 0.01, "{t:?}");
    }
}
