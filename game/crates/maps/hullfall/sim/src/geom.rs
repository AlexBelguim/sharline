//! Oriented solids for HULLFALL: everything on the wreck lies in the scar's own frame, rolled or pitched, so the
//! brushes are general convex brushes (a plane list), not boxes. A [`Frame`] places a local shape ([`Shape`]) in the
//! design frame (x east, y north, z up); [`brush`] turns it into the collision brush (Bevy frame) with the bevel
//! planes a swept box needs, and the art models the same shape in the same frame.

use crate::movement::collision::{Brush, BrushKind, Look, Phys, Plane};
use glam::Vec3;

/// A right-handed orthonormal frame in the design frame: a local point `(x, y, z)` is `o + u x + v y + w z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub o: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
}

impl Frame {
    /// The design frame itself.
    pub const WORLD: Frame = Frame { o: Vec3::ZERO, u: Vec3::X, v: Vec3::Y, w: Vec3::Z };

    /// A frame at `o` whose `u` points along the horizontal direction `along` (z ignored), `w` up.
    pub fn level(o: Vec3, along: Vec3) -> Frame {
        let u = Vec3::new(along.x, along.y, 0.0).normalize();
        Frame { o, u, v: Vec3::Z.cross(u), w: Vec3::Z }
    }

    /// The world point of local `l`.
    pub fn p(&self, l: Vec3) -> Vec3 {
        self.o + self.u * l.x + self.v * l.y + self.w * l.z
    }

    /// The world direction of local direction `l`.
    pub fn dir(&self, l: Vec3) -> Vec3 {
        self.u * l.x + self.v * l.y + self.w * l.z
    }

    /// The local coordinates of world point `p`.
    pub fn local(&self, p: Vec3) -> Vec3 {
        let d = p - self.o;
        Vec3::new(d.dot(self.u), d.dot(self.v), d.dot(self.w))
    }

    /// Moved to local point `l` (axes kept).
    pub fn at(&self, l: Vec3) -> Frame {
        Frame { o: self.p(l), ..*self }
    }

    /// Rolled `deg` about `u`: the `+v` side goes down.
    pub fn rolled(&self, deg: f32) -> Frame {
        let (s, c) = deg.to_radians().sin_cos();
        Frame { o: self.o, u: self.u, v: self.v * c - self.w * s, w: self.w * c + self.v * s }
    }

    /// Pitched `deg` about `v`: the `+u` end goes down.
    pub fn pitched(&self, deg: f32) -> Frame {
        let (s, c) = deg.to_radians().sin_cos();
        Frame { o: self.o, u: self.u * c - self.w * s, v: self.v, w: self.w * c + self.u * s }
    }

    /// Turned `deg` about `w` (counter-clockwise seen from above `w`).
    pub fn turned(&self, deg: f32) -> Frame {
        let (s, c) = deg.to_radians().sin_cos();
        Frame { o: self.o, u: self.u * c + self.v * s, v: self.v * c - self.u * s, w: self.w }
    }

    /// Whether the frame's axes are the design axes (its brushes are plain boxes).
    pub fn axial(&self) -> bool {
        (self.u - Vec3::X).length() < 1e-5 && (self.v - Vec3::Y).length() < 1e-5
    }
}

/// Which local axis a ramp rises along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rise {
    PosX,
    NegX,
    PosY,
    NegY,
}

impl Rise {
    /// Local unit direction.
    pub fn dir(self) -> Vec3 {
        match self {
            Rise::PosX => Vec3::X,
            Rise::NegX => Vec3::NEG_X,
            Rise::PosY => Vec3::Y,
            Rise::NegY => Vec3::NEG_Y,
        }
    }
}

/// A local convex shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// The box `lo..hi`.
    Box { lo: Vec3, hi: Vec3 },
    /// A wedge in the box `lo..hi`, its top rising from `lo.z` at one end to `hi.z` at the end toward `rise`.
    Wedge { lo: Vec3, hi: Vec3, rise: Rise },
    /// A stair or ramp slab: the wedge's slope, `thick` deep, so there is head room under its top end.
    Slab { lo: Vec3, hi: Vec3, rise: Rise, thick: f32 },
    /// A regular prism along local x from `x0` to `x1`, `sides` faces round it at `r` from the axis (the faces' middles),
    /// the first face's normal along +z.
    Prism { x0: f32, x1: f32, r: f32, sides: u32 },
}

impl Shape {
    pub fn cuboid(lo: Vec3, hi: Vec3) -> Shape {
        Shape::Box { lo: lo.min(hi), hi: lo.max(hi) }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        match *self {
            Shape::Box { lo, hi } | Shape::Wedge { lo, hi, .. } | Shape::Slab { lo, hi, .. } => (lo, hi),
            Shape::Prism { x0, x1, r, sides } => {
                let c = r / (std::f32::consts::PI / sides as f32).cos();
                (Vec3::new(x0, -c, -c), Vec3::new(x1, c, c))
            }
        }
    }

    /// The local corners: every point where three face planes meet inside all the others.
    pub fn verts(&self) -> Vec<Vec3> {
        let planes = self.planes();
        let mut out: Vec<Vec3> = Vec::new();
        for i in 0..planes.len() {
            for j in i + 1..planes.len() {
                for k in j + 1..planes.len() {
                    let (a, b, c) = (planes[i], planes[j], planes[k]);
                    let det = a.0.dot(b.0.cross(c.0));
                    if det.abs() < 1e-6 {
                        continue;
                    }
                    let p = (b.0.cross(c.0) * a.1 + c.0.cross(a.0) * b.1 + a.0.cross(b.0) * c.1) / det;
                    if planes.iter().all(|q| p.dot(q.0) <= q.1 + 1e-4) && !out.iter().any(|o| o.distance(p) < 1e-4) {
                        out.push(p);
                    }
                }
            }
        }
        out
    }

    /// The slope's height over local point `p` (wedges and slabs).
    pub fn slope_z(&self, p: Vec3, rise: Rise) -> f32 {
        let (lo, hi) = self.bounds();
        let k = match rise {
            Rise::PosX => (p.x - lo.x) / (hi.x - lo.x),
            Rise::NegX => (hi.x - p.x) / (hi.x - lo.x),
            Rise::PosY => (p.y - lo.y) / (hi.y - lo.y),
            Rise::NegY => (hi.y - p.y) / (hi.y - lo.y),
        };
        lo.z + (hi.z - lo.z) * k.clamp(0.0, 1.0)
    }

    /// The local face planes (outward normal, distance).
    pub fn planes(&self) -> Vec<(Vec3, f32)> {
        if let Shape::Prism { x0, x1, r, sides } = *self {
            let mut v = vec![(Vec3::X, x1), (Vec3::NEG_X, -x0)];
            for k in 0..sides {
                let a = std::f32::consts::TAU * k as f32 / sides as f32;
                v.push((Vec3::new(0.0, a.sin(), a.cos()), r));
            }
            return v;
        }
        let (lo, hi) = self.bounds();
        let mut v = vec![(Vec3::X, hi.x), (Vec3::NEG_X, -lo.x), (Vec3::Y, hi.y), (Vec3::NEG_Y, -lo.y)];
        // the slope from `z0` at its low edge up to `hi.z` at its high edge
        let slope = |rise: Rise, z0: f32| {
            let d = rise.dir();
            let run = if d.x.abs() > 0.5 { hi.x - lo.x } else { hi.y - lo.y };
            let n = Vec3::new(-d.x * (hi.z - z0), -d.y * (hi.z - z0), run).normalize();
            let low = Vec3::new(if d.x > 0.5 { lo.x } else { hi.x }, if d.y > 0.5 { lo.y } else { hi.y }, z0);
            (n, n.dot(low))
        };
        match *self {
            Shape::Box { .. } => {
                v.push((Vec3::Z, hi.z));
                v.push((Vec3::NEG_Z, -lo.z));
            }
            Shape::Wedge { rise, .. } => {
                v.push((Vec3::NEG_Z, -lo.z));
                v.push(slope(rise, lo.z));
            }
            Shape::Slab { rise, thick, .. } => {
                v.push((Vec3::NEG_Z, -lo.z));
                // a slab's top runs from its z0 (lo.z + thick) to z1, its underside `thick` under that
                let (n, d) = slope(rise, lo.z + thick);
                v.push((n, d));
                // the underside: the slope moved down by `thick` (vertically)
                v.push((-n, -(d - thick * n.z)));
            }
            Shape::Prism { .. } => unreachable!("prisms return early"),
        }
        v
    }
}

/// Design frame to Bevy (`(x, z, -y)`).
pub fn bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// The collision brush of `shape` placed by `frame` (Bevy frame), with axial bevels and the edge planes a swept
/// box needs on a turned solid, so sliding along it never snags on an edge that is not there.
pub fn brush(frame: &Frame, shape: &Shape, kind: BrushKind, look: Look) -> Brush {
    let verts: Vec<Vec3> = shape.verts().iter().map(|v| bevy(frame.p(*v))).collect();
    let mut planes: Vec<Plane> = Vec::new();
    for (n, _) in shape.planes() {
        let nb = bevy(frame.dir(n)).normalize();
        let dist = verts.iter().map(|v| v.dot(nb)).fold(f32::NEG_INFINITY, f32::max);
        // drop near-duplicates (a slab whose ends shrink to nothing)
        if !planes.iter().any(|p| p.normal.abs_diff_eq(nb, 1e-5) && (p.dist - dist).abs() < 1e-4) {
            planes.push(Plane { normal: nb, dist });
        }
    }
    let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for v in &verts {
        min = min.min(*v);
        max = max.max(*v);
    }
    let turned = planes.iter().any(|p| p.normal.abs().max_element() < 0.9999);
    if turned {
        add_bevels(&mut planes, &verts, min, max);
    }
    let ramp = match shape {
        Shape::Wedge { rise, .. } | Shape::Slab { rise, .. } if frame.axial() => Some(bevy(rise.dir())),
        _ => None,
    };
    Brush { planes, min, max, kind, look, ramp, phys: None }
}

/// The axial planes of the box and the planes through each edge along each axis that support the solid: with
/// them the box-expanded planes are the exact Minkowski sum (as the terrain's prisms have).
fn add_bevels(planes: &mut Vec<Plane>, verts: &[Vec3], min: Vec3, max: Vec3) {
    for (normal, dist) in [
        (Vec3::X, max.x),
        (Vec3::NEG_X, -min.x),
        (Vec3::Y, max.y),
        (Vec3::NEG_Y, -min.y),
        (Vec3::Z, max.z),
        (Vec3::NEG_Z, -min.z),
    ] {
        if !planes.iter().any(|p| p.normal.abs_diff_eq(normal, 1e-4)) {
            planes.push(Plane { normal, dist });
        }
    }
    // edges: vertex pairs that share two face planes that are not parallel
    let faces: Vec<Plane> = planes.clone();
    let on = |v: Vec3, p: &Plane| (v.dot(p.normal) - p.dist).abs() < 1e-3;
    let mut extra: Vec<Plane> = Vec::new();
    for i in 0..verts.len() {
        for j in i + 1..verts.len() {
            let (a, b) = (verts[i], verts[j]);
            if a.distance(b) < 1e-4 {
                continue;
            }
            let shared: Vec<&Plane> = faces.iter().filter(|p| on(a, p) && on(b, p)).collect();
            let is_edge = shared
                .iter()
                .enumerate()
                .any(|(k, p)| shared[k + 1..].iter().any(|q| p.normal.cross(q.normal).length() > 1e-3));
            if !is_edge {
                continue;
            }
            let e = (b - a).normalize();
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let n = e.cross(axis);
                if n.length() < 1e-3 {
                    continue;
                }
                let n = n.normalize();
                for n in [n, -n] {
                    let top = verts.iter().map(|v| v.dot(n)).fold(f32::NEG_INFINITY, f32::max);
                    if (a.dot(n) - top).abs() > 1e-3 || (b.dot(n) - top).abs() > 1e-3 {
                        continue;
                    }
                    let known = planes.iter().chain(extra.iter()).any(|p| p.normal.abs_diff_eq(n, 1e-3));
                    if !known {
                        extra.push(Plane { normal: n, dist: top });
                    }
                }
            }
        }
    }
    planes.extend(extra);
}

/// One drawn or collision solid of the map: what it is for the art, how it looks and where it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid<R> {
    pub role: R,
    pub look: Look,
    pub kind: BrushKind,
    pub phys: Option<Phys>,
    pub frame: Frame,
    pub shape: Shape,
}

impl<R: Copy> Solid<R> {
    pub fn brush(&self) -> Brush {
        let b = brush(&self.frame, &self.shape, self.kind, self.look);
        match self.phys {
            Some(p) => b.with_phys(p),
            None => b,
        }
    }

    /// The same solid in another frame (local to `outer`): the Bow's pieces posed by the settle.
    pub fn in_frame(&self, outer: &Frame) -> Self {
        let f = &self.frame;
        let frame = Frame { o: outer.p(f.o), u: outer.dir(f.u), v: outer.dir(f.v), w: outer.dir(f.w) };
        Self { frame, ..*self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::CollisionWorld;

    #[test]
    fn frames_stay_right_handed() {
        let f = Frame::level(Vec3::new(10.0, 5.0, 0.0), Vec3::new(-0.829, -0.559, 0.0))
            .rolled(18.0)
            .pitched(-7.0)
            .turned(30.0);
        assert!((f.u.cross(f.v) - f.w).length() < 1e-5);
        let p = Vec3::new(3.0, -2.0, 7.0);
        assert!((f.local(f.p(p)) - p).length() < 1e-4);
        // rolled: the +v side goes down
        let r = Frame::WORLD.rolled(10.0);
        assert!(r.p(Vec3::Y).z < 0.0);
        let q = Frame::WORLD.pitched(10.0);
        assert!(q.p(Vec3::X).z < 0.0);
    }

    #[test]
    fn a_turned_box_stops_a_player_on_its_faces_only() {
        let f = Frame::level(Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0));
        let b = brush(
            &f,
            &Shape::cuboid(Vec3::new(-5.0, -0.5, 0.0), Vec3::new(5.0, 0.5, 3.0)),
            BrushKind::Solid,
            Look::Wall,
        );
        assert!(b.planes.len() > 8, "{}", b.planes.len());
        let mut w = CollisionWorld::default();
        w.push(b);
        let half = Vec3::new(0.32, 0.9, 0.32);
        // walking at the wall along the design x axis from its far side stops at its face
        let t = w.trace_box(bevy(Vec3::new(-3.0, 3.0, 1.0)), bevy(Vec3::new(3.0, -3.0, 1.0)), half);
        assert!(t.hit());
        // a box passing its end, clear of it, is not stopped (no phantom corner)
        let end = f.p(Vec3::new(5.0, 0.0, 0.0));
        let side = f.v * 0.0 + f.u * (0.32 * 2f32.sqrt() + 0.05);
        let t = w.trace_box(bevy(end + side + f.v * 3.0 + Vec3::Z), bevy(end + side - f.v * 3.0 + Vec3::Z), half);
        assert!(!t.hit(), "{t:?}");
    }

    #[test]
    fn a_tilted_slab_is_walkable_ground_at_its_height() {
        let f = Frame::level(Vec3::ZERO, Vec3::X).rolled(18.0);
        let mut w = CollisionWorld::default();
        w.push(brush(
            &f,
            &Shape::cuboid(Vec3::new(-10.0, -10.0, -1.0), Vec3::new(10.0, 10.0, 0.0)),
            BrushKind::Solid,
            Look::Floor,
        ));
        let at = f.p(Vec3::new(0.0, 4.0, 0.0));
        let t = w.trace_box(bevy(at + Vec3::Z * 5.0), bevy(at - Vec3::Z * 5.0), Vec3::ZERO);
        assert!((t.end.y - at.z).abs() < 0.01, "{t:?} {at}");
        assert!(t.normal.y > 46f32.to_radians().cos(), "{:?}", t.normal);
    }

    #[test]
    fn a_prism_has_its_corners_and_stops_at_its_faces() {
        let p = Shape::Prism { x0: 0.0, x1: 10.0, r: 2.0, sides: 8 };
        assert_eq!(p.verts().len(), 16);
        let mut w = CollisionWorld::default();
        w.push(brush(&Frame::WORLD, &p, BrushKind::Solid, Look::Metal));
        let t = w.trace_box(bevy(Vec3::new(5.0, 0.0, 9.0)), bevy(Vec3::new(5.0, 0.0, -1.0)), Vec3::ZERO);
        assert!((t.end.y - 2.0).abs() < 0.01, "{t:?}");
    }

    #[test]
    fn slabs_and_wedges_have_their_slope() {
        let s =
            Shape::Slab { lo: Vec3::new(0.0, 0.0, 0.0), hi: Vec3::new(10.0, 2.0, 5.0), rise: Rise::PosX, thick: 0.4 };
        let mut w = CollisionWorld::default();
        w.push(brush(&Frame::WORLD, &s, BrushKind::Solid, Look::Metal));
        let t = w.trace_box(bevy(Vec3::new(5.0, 1.0, 9.0)), bevy(Vec3::new(5.0, 1.0, -1.0)), Vec3::ZERO);
        // the top runs from lo.z + thick (0.4) at x 0 to hi.z (5) at x 10
        assert!((t.end.y - 2.7).abs() < 0.01, "{t:?}");
        // head room under the middle
        let t = w.trace_box(bevy(Vec3::new(5.0, 1.0, 0.1)), bevy(Vec3::new(5.0, 1.0, 1.9)), Vec3::ZERO);
        assert!(!t.hit(), "{t:?}");
        let wd = Shape::Wedge { lo: Vec3::ZERO, hi: Vec3::new(4.0, 2.0, 2.0), rise: Rise::NegY };
        let mut w = CollisionWorld::default();
        w.push(brush(&Frame::WORLD, &wd, BrushKind::Solid, Look::Metal));
        let t = w.trace_box(bevy(Vec3::new(2.0, 0.5, 9.0)), bevy(Vec3::new(2.0, 0.5, -1.0)), Vec3::ZERO);
        assert!((t.end.y - 1.5).abs() < 0.01, "{t:?}");
    }
}
