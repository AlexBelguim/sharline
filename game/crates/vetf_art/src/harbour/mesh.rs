//! The art kit's mesh builder: flat-shaded shapes in the design frame (x = east, y = north, z = up, metres),
//! collected per paint and turned into one Bevy mesh per paint (a handful of draw calls for the whole map).
//!
//! Every face gets its own vertices and its own normal, so the cel shading bands each face on its own and the ink
//! pass finds a crease on every edge. A face is wound from the outward normal it is given (or, for closed solids,
//! from the solid's centre), so no shape can come out inside out.

use super::Paint;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::BTreeMap;

/// Design frame to Bevy: (x, y, z) -> (x, z, -y). A rotation, so it keeps the winding.
pub fn to_bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// Bevy to the design frame.
pub fn to_design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

/// A Bevy-space box as its design-frame min and max corners.
pub fn design_box(min: Vec3, max: Vec3) -> (Vec3, Vec3) {
    let (a, b) = (to_design(min), to_design(max));
    (a.min(b), a.max(b))
}

#[derive(Default, Debug, Clone)]
pub struct Part {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    /// Blend weights ([`ArtMesh::poly_w`]): one per vertex from the first on, and vertices past its end have none
    /// (they are solid, as weight 1). Empty for nearly every part, which then draws exactly as it always did.
    pub weights: Vec<f32>,
    /// Which vertices are an object's ([`ArtMesh::object`]: a prop, a vehicle, a loot container, whatever its
    /// paint): one flag per vertex from the first on, and vertices past its end are not. An object's faces keep the
    /// paint's flat colour where the paint has a surface pattern (`harbour::surface`), and no ground cover grows on
    /// them. Written to the mesh as UV_0 = (1, 0) (every other vertex's is (0, 0); the art has no textures).
    pub flat: Vec<bool>,
}

impl Part {
    /// Whether a vertex is an object's ([`ArtMesh::object`]).
    pub fn is_flat(&self, vertex: usize) -> bool {
        self.flat.get(vertex).copied().unwrap_or(false)
    }

    /// A vertex's blend weight: 1 (solid) unless [`ArtMesh::poly_w`] gave it one.
    pub fn weight(&self, vertex: usize) -> f32 {
        self.weights.get(vertex).copied().unwrap_or(1.0)
    }

    /// Whether a triangle (three indices) is part of a blend skirt: any of its corners is weighted below 1.
    fn is_weighted(&self, t: &[u32]) -> bool {
        !self.weights.is_empty() && t.iter().any(|&i| self.weight(i as usize) < 1.0)
    }

    /// Copies vertex `i` of `from` to the end of this part, with its blend weight and its object flag, and returns
    /// its index here: what a map's own chunk splitter moves a vertex with.
    pub fn take_vertex(&mut self, from: &Part, i: usize) -> u32 {
        let at = self.positions.len();
        self.positions.push(from.positions[i]);
        self.normals.push(from.normals[i]);
        if !from.weights.is_empty() || !self.weights.is_empty() {
            self.weights.resize(at, 1.0);
            self.weights.push(from.weight(i));
        }
        if !from.flat.is_empty() || !self.flat.is_empty() {
            self.flat.resize(at, false);
            self.flat.push(from.is_flat(i));
        }
        at as u32
    }

    /// Adds `other`'s faces, its blend weights and object flags with them.
    pub fn append(&mut self, other: &Part) {
        let base = self.positions.len();
        if !other.weights.is_empty() {
            self.weights.resize(base, 1.0);
            self.weights.extend_from_slice(&other.weights[..other.weights.len().min(other.positions.len())]);
        }
        if !other.flat.is_empty() {
            self.flat.resize(base, false);
            self.flat.extend_from_slice(&other.flat[..other.flat.len().min(other.positions.len())]);
        }
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.indices.extend(other.indices.iter().map(|i| i + base as u32));
    }
}

/// Shapes collected per paint.
#[derive(Default, Debug, Clone)]
pub struct ArtMesh {
    pub parts: BTreeMap<Paint, Part>,
    /// When set, `kit::container` notes its box here and draws nothing: for a map with box models of its own.
    pub boxes: Option<Vec<super::kit::BoxSpot>>,
    /// When set, a map notes here what it has models for (what, its foot, its height or scale, its heading) instead of
    /// drawing it.
    pub stands: Option<Vec<(&'static str, Vec3, f32, f32)>>,
}

impl ArtMesh {
    /// A flat polygon (convex, its corners in order either way round) facing `normal`.
    pub fn poly(&mut self, paint: Paint, corners: &[Vec3], normal: Vec3) {
        self.poly_weighted(paint, corners, normal, None);
    }

    /// A piece of a blend skirt (DIRECTION_LOG 74, game/DESIGN_DELTAS.md "Ground and surface look"): `paint` drawn
    /// over a triangle (or flat polygon) of the neighbouring ground, with a blend weight per corner: 1 where the
    /// corner is on the true border of `paint`'s own ground, falling to 0 `width` metres out and on below 0 past
    /// that (`1 - distance / width`: weights are not clamped below, so one straight slope crosses the whole
    /// triangle). The cel shader cuts it along a broken, hard edge (it drops every pixel whose weight is under a
    /// world-space noise, `surface::blend_keeps`), so the two ground colours meet along a ragged line and not along
    /// the triangles' edges.
    ///
    /// **Give the very corners of the ground triangle under the skirt** (the same three points the ground was drawn
    /// with), not a narrow strip of your own: the skirt then has the ground's depth to the last bit and wins by its
    /// pipeline's depth bias (`harbour::SKIRT_BIAS`), wherever the camera is and whatever [`Paint::layer`] the
    /// ground has (up to 1). A strip with corners of its own, lifted a few millimetres, loses to a ground paint with
    /// a layer (sand, rock, packed snow) on a triangle the camera is near. No lift is needed or added. A polygon
    /// whose weights are all 1 is `paint` over the whole triangle. (A weight of 1 is stored as [`SKIRT_FULL`].)
    pub fn poly_w(&mut self, paint: Paint, corners: &[Vec3], normal: Vec3, weights: &[f32]) {
        assert_eq!(corners.len(), weights.len(), "poly_w: one weight per corner");
        self.poly_weighted(paint, corners, normal, Some(weights));
    }

    /// [`Self::poly_w`] for one triangle.
    pub fn tri_w(&mut self, paint: Paint, corners: [Vec3; 3], normal: Vec3, weights: [f32; 3]) {
        self.poly_w(paint, &corners, normal, &weights);
    }

    /// The piece of `paint`'s blend skirt that lies on one triangle `tri` of the neighbouring ground: for each of
    /// the triangle's edges that is a border with `paint`'s ground (`edges[i]`: the edge from corner i to corner
    /// i + 1) a copy of the triangle weighted 1 on that edge and 0 `width` metres in, and for each corner that only
    /// touches `paint`'s ground (`corners[i]`, where no border edge ends there) a copy weighted 1 at that corner and
    /// 0 `width` metres along its two edges ([`Self::poly_w`]: the shader keeps the part near the border). All
    /// three edges: the whole triangle, solid.
    pub fn blend_tri(&mut self, paint: Paint, tri: [Vec3; 3], edges: [bool; 3], corners: [bool; 3], width: f32) {
        self.blend_tri_lifted(paint, tri, edges, corners, width, 0.0);
    }

    /// [`Self::blend_tri`], the copies `lift` metres off the triangle (a millimetre or two: what keeps two paints'
    /// skirts on one triangle apart, [`Self::blend_ground_by`]).
    fn blend_tri_lifted(
        &mut self,
        paint: Paint,
        tri: [Vec3; 3],
        edges: [bool; 3],
        corners: [bool; 3],
        width: f32,
        lift: f32,
    ) {
        let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
        if n == Vec3::ZERO || width <= 0.0 {
            return;
        }
        let n = if n.z < 0.0 { -n } else { n };
        let tri = tri.map(|p| p + n * lift);
        if edges == [true; 3] {
            self.poly_w(paint, &tri, n, &[1.0; 3]);
            return;
        }
        // a corner's weight `d` metres from the border; a triangle smaller than the skirt ends it at its far corner
        let far = |d: f32| (1.0 - d / width).min(0.0);
        for i in 0..3 {
            let (a, b, c) = (tri[i], tri[(i + 1) % 3], tri[(i + 2) % 3]);
            if edges[i] {
                let along = (b - a).normalize_or_zero();
                let d = ((c - a) - along * (c - a).dot(along)).length();
                self.poly_w(paint, &[a, b, c], n, &[1.0, 1.0, far(d)]);
            }
            if corners[i] && !edges[i] && !edges[(i + 2) % 3] {
                self.poly_w(paint, &[a, b, c], n, &[1.0, far((b - a).length()), far((c - a).length())]);
            }
        }
    }

    /// The blend skirts of a whole ground (DIRECTION_LOG 74): give every ground triangle with its paint (triangles
    /// that meet share their corners, to a millimetre), and which paint lies over which (`rank`: the higher one's
    /// skirt runs over the lower one's ground; two paints of one rank keep their hard edge). Adds, for every
    /// triangle, the skirt pieces of each higher paint it borders ([`Self::blend_tri`]), `width` metres deep
    /// (`surface_look.ron` `blend.width_m`). The ground itself is drawn by the caller, as before, with these same
    /// triangles.
    pub fn blend_ground(&mut self, tris: &[(Paint, [Vec3; 3])], rank: impl Fn(Paint) -> i32, width: f32) {
        self.blend_ground_by(tris, rank, |_, _| width);
    }

    /// [`Self::blend_ground`] with a width per pair of paints: `width(over, under)` metres (`surface_look.ron`
    /// `blend.pairs`, `SurfaceLook::blend_width`: grass may run 2.5 m over sand and 0.8 m over a path). Where two
    /// higher paints' skirts lie on one triangle, the higher-ranked one lies a millimetre over the other.
    pub fn blend_ground_by(
        &mut self,
        tris: &[(Paint, [Vec3; 3])],
        rank: impl Fn(Paint) -> i32,
        width: impl Fn(Paint, Paint) -> f32,
    ) {
        use std::collections::{HashMap, HashSet};
        type Key = (i64, i64, i64);
        let key = |p: Vec3| -> Key {
            ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64, (p.z * 1000.0).round() as i64)
        };
        let edge = |a: Key, b: Key| if a <= b { (a, b) } else { (b, a) };
        let mut at_corner: HashMap<Key, Vec<Paint>> = HashMap::new();
        let mut at_edge: HashSet<((Key, Key), Paint)> = HashSet::new();
        for (paint, tri) in tris {
            let k = tri.map(key);
            for i in 0..3 {
                let list = at_corner.entry(k[i]).or_default();
                if !list.contains(paint) {
                    list.push(*paint);
                }
                at_edge.insert((edge(k[i], k[(i + 1) % 3]), *paint));
            }
        }
        for (under, tri) in tris {
            let k = tri.map(key);
            let mut over: Vec<Paint> = Vec::new();
            for c in &k {
                for &p in &at_corner[c] {
                    if rank(p) > rank(*under) && !over.contains(&p) {
                        over.push(p);
                    }
                }
            }
            // the lowest-ranked skirt on the triangle itself, each higher one a millimetre over the last
            over.sort_by_key(|&p| (rank(p), p.srgb()));
            for (i, paint) in over.into_iter().enumerate() {
                let edges = [0, 1, 2].map(|i| at_edge.contains(&(edge(k[i], k[(i + 1) % 3]), paint)));
                let corners = [0, 1, 2].map(|i| at_corner[&k[i]].contains(&paint));
                self.blend_tri_lifted(paint, *tri, edges, corners, width(paint, *under), SKIRT_STEP * i as f32);
            }
        }
    }

    fn poly_weighted(&mut self, paint: Paint, corners: &[Vec3], normal: Vec3, weights: Option<&[f32]>) {
        if corners.len() < 3 {
            return;
        }
        let n = normal.normalize_or_zero();
        let mut pts: Vec<Vec3> = corners.to_vec();
        // (not clamped below 0: a skirt's weight falls on past its outer edge, so its slope is one plane)
        // and at most [`SKIRT_FULL`], so a skirt's faces are told from plain ones
        let mut ws: Vec<f32> = weights.map(|w| w.iter().map(|v| v.min(SKIRT_FULL)).collect()).unwrap_or_default();
        // the polygon's own normal (Newell's method) decides the winding
        let mut own = Vec3::ZERO;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            own += Vec3::new((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y));
        }
        if own.length_squared() < 1e-12 {
            return;
        }
        if own.dot(n) < 0.0 {
            pts.reverse();
            ws.reverse();
        }
        let part = self.parts.entry(paint).or_default();
        let base = part.positions.len() as u32;
        if !ws.is_empty() {
            part.weights.resize(base as usize, 1.0);
            part.weights.extend_from_slice(&ws);
        }
        let nb = to_bevy(n).to_array();
        for p in &pts {
            part.positions.push(to_bevy(*p).to_array());
            part.normals.push(nb);
        }
        for i in 1..pts.len() as u32 - 1 {
            part.indices.extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }

    /// A closed solid from its faces' corner lists: each face faces away from the solid's centre.
    fn solid(&mut self, paint: Paint, faces: &[Vec<Vec3>]) {
        let all: Vec<Vec3> = faces.iter().flatten().copied().collect();
        let centre = all.iter().copied().sum::<Vec3>() / all.len().max(1) as f32;
        for f in faces {
            if f.len() < 3 {
                continue;
            }
            let mid = f.iter().copied().sum::<Vec3>() / f.len() as f32;
            let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or_zero();
            let n = if n.dot(mid - centre) < 0.0 { -n } else { n };
            self.poly(paint, f, n);
        }
    }

    /// An axis-aligned box (design frame). Empty boxes add nothing. A box of a paint drawn over others (a
    /// [`Paint::layer`] above 0: rails, plates, coping, trim) longer than [`TILE_M`] has its faces cut into tiles of at
    /// most that, so its depth bias stays a hair's width at any distance (see [`TILE_M`]).
    pub fn cuboid(&mut self, paint: Paint, min: Vec3, max: Vec3) {
        let (a, b) = (min.min(max), min.max(max));
        let size = b - a;
        if size.min_element() < 1e-4 {
            return;
        }
        if paint.layer() == 0 || size.max_element() <= TILE_M {
            self.hexa(paint, box_corners(a, b));
            return;
        }
        let n = (size / TILE_M).ceil().max(Vec3::ONE).as_uvec3();
        // the cut along an axis: exactly the box's own faces at both ends, so the tiles of two faces meet at its edges
        let at =
            |axis: usize, i: u32| if i >= n[axis] { b[axis] } else { a[axis] + size[axis] * i as f32 / n[axis] as f32 };
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for (side, w) in [(-1.0, a[axis]), (1.0, b[axis])] {
                let mut normal = Vec3::ZERO;
                normal[axis] = side;
                let corner = |i: u32, j: u32| {
                    let mut p = Vec3::ZERO;
                    p[axis] = w;
                    p[u] = at(u, i);
                    p[v] = at(v, j);
                    p
                };
                for i in 0..n[u] {
                    for j in 0..n[v] {
                        self.poly(
                            paint,
                            &[corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)],
                            normal,
                        );
                    }
                }
            }
        }
    }

    /// A box from its 8 corners: bottom four then top four, both in the same order round.
    pub fn hexa(&mut self, paint: Paint, c: [Vec3; 8]) {
        let faces = [
            vec![c[0], c[1], c[2], c[3]],
            vec![c[4], c[5], c[6], c[7]],
            vec![c[0], c[1], c[5], c[4]],
            vec![c[1], c[2], c[6], c[5]],
            vec![c[2], c[3], c[7], c[6]],
            vec![c[3], c[0], c[4], c[7]],
        ];
        self.solid(paint, &faces);
    }

    /// A square-section bar of width `w` from `p0` to `p1` (braces, rails, ropes).
    pub fn bar(&mut self, paint: Paint, p0: Vec3, p1: Vec3, w: f32) {
        let d = p1 - p0;
        if d.length() < 1e-4 {
            return;
        }
        let dir = d.normalize();
        let side = if dir.cross(Vec3::Z).length() < 1e-3 { Vec3::X } else { dir.cross(Vec3::Z).normalize() };
        let up = side.cross(dir).normalize();
        let (s, u) = (side * w * 0.5, up * w * 0.5);
        let ring = |p: Vec3| [p - s - u, p + s - u, p + s + u, p - s + u];
        let (r0, r1) = (ring(p0), ring(p1));
        self.hexa(paint, [r0[0], r0[1], r0[2], r0[3], r1[0], r1[1], r1[2], r1[3]]);
    }

    /// A prism of `sides` sides round the axis `c0`-`c1`, radius `r` (posts, wheels, drums, bollards).
    pub fn prism(&mut self, paint: Paint, c0: Vec3, c1: Vec3, r: f32, sides: u32) {
        self.frustum(paint, c0, c1, r, r, sides);
    }

    /// A prism that narrows from radius `r0` at `c0` to `r1` at `c1` (cones, hills, lighthouses, trees).
    pub fn frustum(&mut self, paint: Paint, c0: Vec3, c1: Vec3, r0: f32, r1: f32, sides: u32) {
        let d = c1 - c0;
        if d.length() < 1e-4 || sides < 3 {
            return;
        }
        let dir = d.normalize();
        let a = if dir.cross(Vec3::Z).length() < 1e-3 { Vec3::X } else { dir.cross(Vec3::Z).normalize() };
        let b = dir.cross(a).normalize();
        let pt = |c: Vec3, r: f32, i: u32| {
            let t = i as f32 / sides as f32 * std::f32::consts::TAU + std::f32::consts::PI / sides as f32;
            c + (a * t.cos() + b * t.sin()) * r
        };
        let bottom: Vec<Vec3> = (0..sides).map(|i| pt(c0, r0, i)).collect();
        let top: Vec<Vec3> = (0..sides).map(|i| pt(c1, r1.max(1e-3), i)).collect();
        if r0 > 1e-3 {
            self.poly(paint, &bottom, -dir);
        }
        if r1 > 1e-3 {
            self.poly(paint, &top, dir);
        }
        for i in 0..sides as usize {
            let j = (i + 1) % sides as usize;
            // the side's outward normal: across the axis, tilted by the taper
            let mid = (bottom[i] + bottom[j]) * 0.5 - c0;
            let across = (mid - dir * mid.dot(dir)).normalize_or_zero();
            let slope = (r0 - r1) / d.length();
            let n = (across + dir * slope).normalize_or_zero();
            if r1 > 1e-3 {
                self.poly(paint, &[bottom[i], bottom[j], top[j], top[i]], n);
            } else {
                self.poly(paint, &[bottom[i], bottom[j], c1], n);
            }
        }
    }

    /// A convex profile (`(across, z)` pairs, in order round) extruded along x (`along_x`) or y from `s0` to `s1`;
    /// `across` is measured from `c` (the other horizontal axis).
    pub fn extrude(&mut self, paint: Paint, profile: &[(f32, f32)], along_x: bool, c: f32, s0: f32, s1: f32) {
        let at = |s: f32, (a, z): (f32, f32)| if along_x { Vec3::new(s, c + a, z) } else { Vec3::new(c + a, s, z) };
        let mut faces = vec![
            profile.iter().map(|&p| at(s0, p)).collect::<Vec<_>>(),
            profile.iter().map(|&p| at(s1, p)).collect::<Vec<_>>(),
        ];
        for i in 0..profile.len() {
            let j = (i + 1) % profile.len();
            faces.push(vec![at(s0, profile[i]), at(s0, profile[j]), at(s1, profile[j]), at(s1, profile[i])]);
        }
        self.solid(paint, &faces);
    }

    /// A wedge over the box `min..max` whose top rises toward `rise` (a unit design-frame axis: ±x or ±y).
    pub fn wedge(&mut self, paint: Paint, min: Vec3, max: Vec3, rise: Vec3) {
        let (a, b) = (min.min(max), min.max(max));
        let c = box_corners(a, b);
        // the top corners on the low side drop to the bottom
        let mut top = [c[4], c[5], c[6], c[7]];
        for t in &mut top {
            let low = if rise.x > 0.5 {
                t.x < a.x + 1e-4
            } else if rise.x < -0.5 {
                t.x > b.x - 1e-4
            } else if rise.y > 0.5 {
                t.y < a.y + 1e-4
            } else {
                t.y > b.y - 1e-4
            };
            if low {
                t.z = a.z;
            }
        }
        let faces = [
            vec![c[0], c[1], c[2], c[3]],
            vec![top[0], top[1], top[2], top[3]],
            vec![c[0], c[1], top[1], top[0]],
            vec![c[1], c[2], top[2], top[1]],
            vec![c[2], c[3], top[3], top[2]],
            vec![c[3], c[0], top[0], top[3]],
        ];
        // a side whose top fell flat is a triangle: drop the repeated corner
        let faces: Vec<Vec<Vec3>> = faces
            .iter()
            .map(|f| {
                let mut g: Vec<Vec3> = Vec::new();
                for p in f {
                    if g.iter().all(|q| q.distance(*p) > 1e-4) {
                        g.push(*p);
                    }
                }
                g
            })
            .collect();
        self.solid(paint, &faces);
    }

    /// A flat mark on the ground (paint lines, bays, joints) just above `z`: marks of a higher [`Paint::layer`] lie
    /// higher, so crossing marks never share a plane. A long mark is laid in pieces of at most [`TILE_M`] (see there).
    pub fn mark(&mut self, paint: Paint, x0: f32, y0: f32, x1: f32, y1: f32, z: f32) {
        let z = z + mark_lift(paint);
        let (x0, x1, y0, y1) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
        let (nx, ny) = (((x1 - x0) / TILE_M).ceil().max(1.0) as u32, ((y1 - y0) / TILE_M).ceil().max(1.0) as u32);
        let xs = |i: u32| if i >= nx { x1 } else { x0 + (x1 - x0) * i as f32 / nx as f32 };
        let ys = |j: u32| if j >= ny { y1 } else { y0 + (y1 - y0) * j as f32 / ny as f32 };
        for i in 0..nx {
            for j in 0..ny {
                let (a0, a1, b0, b1) = (xs(i), xs(i + 1), ys(j), ys(j + 1));
                let corners = [Vec3::new(a0, b0, z), Vec3::new(a1, b0, z), Vec3::new(a1, b1, z), Vec3::new(a0, b1, z)];
                self.poly(paint, &corners, Vec3::Z);
            }
        }
    }

    /// A rectangle outline of line width `w` on the ground.
    pub fn outline(&mut self, paint: Paint, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, z: f32) {
        self.mark(paint, x0, y0, x1, y0 + w, z);
        self.mark(paint, x0, y1 - w, x1, y1, z);
        self.mark(paint, x0, y0 + w, x0 + w, y1 - w, z);
        self.mark(paint, x1 - w, y0 + w, x1, y1 - w, z);
    }

    /// The design-frame bounds of everything added so far (the maps' art tests check theirs with it).
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.parts.values().flat_map(|p| p.positions.iter()).map(|p| to_design(Vec3::from_array(*p)));
        let first = it.next()?;
        Some(it.fold((first, first), |(a, b), p| (a.min(p), b.max(p))))
    }

    /// Adds `other`'s faces to this mesh.
    pub fn append(&mut self, other: &ArtMesh) {
        for (&paint, p) in &other.parts {
            self.parts.entry(paint).or_default().append(p);
        }
        if let (Some(mine), Some(theirs)) = (&mut self.boxes, &other.boxes) {
            mine.extend_from_slice(theirs);
        }
        if let (Some(mine), Some(theirs)) = (&mut self.stands, &other.stands) {
            mine.extend_from_slice(theirs);
        }
    }

    pub fn triangles(&self) -> usize {
        self.parts.values().map(|p| p.indices.len() / 3).sum()
    }

    /// Marks everything in the mesh so far as an object (a prop, a vehicle, a loot container): its faces keep their
    /// paints' flat colours where a paint has a surface pattern (DIRECTION_LOG 75: small things stay flat), and no
    /// ground cover grows on them. For a thing built into a mesh of its own; [`Self::object`] for one built into a
    /// shared mesh.
    pub fn set_flat(&mut self) {
        for p in self.parts.values_mut() {
            p.flat = vec![true; p.positions.len()];
        }
    }

    /// Builds an object into this mesh: what `build` adds is marked as [`Self::set_flat`] does.
    pub fn object(&mut self, build: impl FnOnce(&mut ArtMesh)) {
        let mut m = ArtMesh {
            boxes: self.boxes.as_ref().map(|_| Vec::new()),
            stands: self.stands.as_ref().map(|_| Vec::new()),
            ..default()
        };
        build(&mut m);
        m.set_flat();
        self.append(&m);
    }

    /// Faces of different paints of the same [`Paint::layer`] lying in the same plane, facing the same way and
    /// overlapping: the depth test cannot pick between them, so they flicker (z-fighting). Each as "paint a / paint b at (x, y, z)", design
    /// frame; at most `limit`. (The maps' art tests run it on theirs.) Blend skirts are left out: they lie in their
    /// ground's plane by design and win by their pipelines' depth bias (`harbour::SKIRT_BIAS`).
    pub fn fighting_faces(&self, limit: usize) -> Vec<String> {
        use std::collections::HashMap;
        struct Tri {
            paint: Paint,
            p: [Vec3; 3],
            n: Vec3,
            lo: Vec3,
            hi: Vec3,
        }
        let mut tris = Vec::new();
        for (&paint, part) in &self.parts {
            for t in part.indices.chunks(3) {
                if part.is_weighted(t) {
                    continue;
                }
                let p = [t[0], t[1], t[2]].map(|i| to_design(Vec3::from_array(part.positions[i as usize])));
                let n = (p[1] - p[0]).cross(p[2] - p[0]);
                if n.length() < 2e-6 {
                    continue;
                }
                let n = n.normalize();
                tris.push(Tri { paint, p, n, lo: p[0].min(p[1]).min(p[2]), hi: p[0].max(p[1]).max(p[2]) });
            }
        }
        // Faces are grouped by their normal (to a fiftieth) only. A plane's offset from the world's origin is no
        // use as a key: a kilometre out, f32 positions put a small face's normal a little off, and that times the
        // distance to the origin is centimetres, so faces 5 cm apart looked coplanar (and coplanar ones did not).
        // Whether two faces share a plane is measured between the two faces themselves (below).
        let key = |t: &Tri| {
            let q = (t.n * 50.0).round();
            (q.x as i32, q.y as i32, q.z as i32, 0i64)
        };
        let mut planes: HashMap<(i32, i32, i32, i64), Vec<usize>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            planes.entry(key(t)).or_default().push(i);
        }
        // the overlap of two coplanar triangles: clip one by the other in the plane's two main axes
        let area = |a: &Tri, b: &Tri| -> f32 {
            let drop = a.n.abs().max_position();
            let flat = |v: Vec3| match drop {
                0 => Vec2::new(v.y, v.z),
                1 => Vec2::new(v.x, v.z),
                _ => Vec2::new(v.x, v.y),
            };
            let mut poly: Vec<Vec2> = a.p.iter().map(|v| flat(*v)).collect();
            let mut clip: Vec<Vec2> = b.p.iter().map(|v| flat(*v)).collect();
            let signed = |q: &[Vec2]| (0..q.len()).map(|i| q[i].perp_dot(q[(i + 1) % q.len()])).sum::<f32>() / 2.0;
            if signed(&clip) < 0.0 {
                clip.reverse();
            }
            for i in 0..3 {
                let (e0, e1) = (clip[i], clip[(i + 1) % 3]);
                let inside = |v: Vec2| (e1 - e0).perp_dot(v - e0) > 1e-5;
                let mut out = Vec::new();
                for k in 0..poly.len() {
                    let (s, e) = (poly[k], poly[(k + 1) % poly.len()]);
                    let cut = |s: Vec2, e: Vec2| {
                        let (ds, de) = ((e1 - e0).perp_dot(s - e0), (e1 - e0).perp_dot(e - e0));
                        s + (e - s) * (ds / (ds - de))
                    };
                    match (inside(s), inside(e)) {
                        (true, true) => out.push(e),
                        (true, false) => out.push(cut(s, e)),
                        (false, true) => {
                            out.push(cut(s, e));
                            out.push(e);
                        }
                        _ => {}
                    }
                }
                poly = out;
                if poly.len() < 3 {
                    return 0.0;
                }
            }
            signed(&poly).abs()
        };
        let mut found = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (k, ids) in &planes {
            {
                let Some(other) = planes.get(&(k.0, k.1, k.2, k.3)) else { continue };
                // a coarse grid in the plane, so a big flat floor is not every triangle against every other
                let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
                let cell = |v: Vec3| (v / 4.0).floor().as_ivec3();
                for &j in other {
                    let (a, b) = (cell(tris[j].lo), cell(tris[j].hi));
                    for x in a.x..=b.x {
                        for y in a.y..=b.y {
                            for z in a.z..=b.z {
                                grid.entry((x, y, z)).or_default().push(j);
                            }
                        }
                    }
                }
                for &i in ids {
                    let a = &tris[i];
                    let (c0, c1) = (cell(a.lo), cell(a.hi));
                    for x in c0.x..=c1.x {
                        for y in c0.y..=c1.y {
                            for z in c0.z..=c1.z {
                                let Some(js) = grid.get(&(x, y, z)) else { continue };
                                for &j in js {
                                    let b = &tris[j];
                                    if i >= j
                                        || a.paint.layer() != b.paint.layer()
                                        || a.paint == b.paint
                                        || a.n.dot(b.n) < 0.999
                                    {
                                        continue;
                                    }
                                    // the same plane: each face's corners lie within a millimetre of the other's
                                    // plane, measured from that face (not from the world's origin)
                                    let off = |t: &Tri, u: &Tri| {
                                        u.p.iter().map(|q| t.n.dot(*q - t.p[0]).abs()).fold(0.0f32, f32::max)
                                    };
                                    if off(a, b) > 1e-3 || off(b, a) > 1e-3 {
                                        continue;
                                    }
                                    if (a.lo - b.hi).max_element() > 1e-3 || (b.lo - a.hi).max_element() > 1e-3 {
                                        continue;
                                    }
                                    let pair =
                                        (a.paint.min(b.paint), a.paint.max(b.paint), (a.lo * 2.0).round().as_ivec3());
                                    // a sliver thinner than a millimetre is two faces meeting at an edge, give or take rounding
                                    let long = |t: &Tri| {
                                        (0..3).map(|k| t.p[k].distance(t.p[(k + 1) % 3])).fold(0.0f32, f32::max)
                                    };
                                    let floor = (1e-3 * long(a).min(long(b))).max(2e-4);
                                    if seen.contains(&pair) || area(a, b) < floor {
                                        continue;
                                    }
                                    seen.insert(pair);
                                    found.push(format!(
                                        "{:?} / {:?} at {:.2} ({:.3}..{:.3} / {:.3}..{:.3})",
                                        a.paint,
                                        b.paint,
                                        (a.lo + a.hi) / 2.0,
                                        a.lo,
                                        a.hi,
                                        b.lo,
                                        b.hi
                                    ));
                                    if found.len() >= limit {
                                        return found;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        found
    }

    /// One Bevy mesh per paint; and for a paint with blend skirts ([`Self::poly_w`]) a second one after it, holding
    /// only the skirts' triangles, with the weights as `COLOR_0` = (1, 1, 1, w). So a paint can come twice in the
    /// list (both take the paint's one material), and everything that is not a skirt draws exactly as it did.
    ///
    /// A map that cuts its mesh into chunks itself (its own splitter, part by part) must carry [`Part::weights`]
    /// and [`Part::flat`] with the vertices it moves ([`Part::take_vertex`], [`Part::append`] and
    /// [`Part::split_skirts`] do): a skirt that loses its weights is a solid face in its ground's plane, and an
    /// object that loses its flags takes its paints' patterns.
    pub fn into_meshes(self) -> Vec<(Paint, Mesh)> {
        let mut out = Vec::new();
        for (paint, p) in self.parts {
            if p.indices.is_empty() {
                continue;
            }
            let (solid, skirt) = p.split_skirts();
            for (part, weighted) in [(solid, false), (skirt, true)] {
                if part.indices.is_empty() {
                    continue;
                }
                let uvs: Vec<[f32; 2]> =
                    (0..part.positions.len()).map(|i| [if part.is_flat(i) { 1.0 } else { 0.0 }, 0.0]).collect();
                let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
                if weighted {
                    let colours: Vec<[f32; 4]> =
                        (0..part.positions.len()).map(|i| [1.0, 1.0, 1.0, part.weight(i)]).collect();
                    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
                }
                let mesh = mesh
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, part.positions)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, part.normals)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                    .with_inserted_indices(Indices::U32(part.indices));
                out.push((paint, mesh));
            }
        }
        out
    }
}

impl Part {
    /// The part without its blend skirts (untouched when it has none), and the skirts alone with their weights.
    pub fn split_skirts(self) -> (Part, Part) {
        if !self.indices.chunks(3).any(|t| self.is_weighted(t)) {
            return (Part { weights: Vec::new(), ..self }, Part::default());
            // (the flags of an object's vertices stay with them)
        }
        let (mut solid, mut skirt) = (Part::default(), Part::default());
        let mut moved: [Vec<u32>; 2] = [vec![u32::MAX; self.positions.len()], vec![u32::MAX; self.positions.len()]];
        for t in self.indices.chunks(3) {
            let weighted = self.is_weighted(t);
            let (to, seen) = if weighted { (&mut skirt, &mut moved[1]) } else { (&mut solid, &mut moved[0]) };
            for &i in t {
                let i = i as usize;
                if seen[i] == u32::MAX {
                    seen[i] = to.positions.len() as u32;
                    to.positions.push(self.positions[i]);
                    to.normals.push(self.normals[i]);
                    if weighted {
                        to.weights.push(self.weight(i));
                    } else if !self.flat.is_empty() {
                        to.flat.push(self.is_flat(i));
                    }
                }
                to.indices.push(seen[i]);
            }
        }
        (solid, skirt)
    }
}

/// How far above the surface a mark of `paint` lies: a few millimetres, a step more per [`Paint::layer`], so a mark
/// never shares a plane with the ground or a crossing mark (the reverse-Z float depth tells 2 mm apart at 300 m by
/// a factor of fifty) and anything standing on the ground (a truck's tyre) covers it.
pub fn mark_lift(paint: Paint) -> f32 {
    0.003 + 0.002 * paint.layer() as f32
}

/// The weight a blend skirt's corner on the border is stored with: under 1, which is what tells a skirt's faces from
/// plain ones (a plain vertex weighs 1), and over anything the shader's edge can ask for (0.97 at most), so the
/// border always stays.
pub const SKIRT_FULL: f32 = 0.999;

/// How far the second of two paints' blend skirts on one ground triangle lies over the first (m), and the third
/// over the second ([`ArtMesh::blend_ground_by`]): they share the skirts' depth bias, so this alone keeps them
/// apart; a millimetre is told apart to some hundred metres.
pub const SKIRT_STEP: f32 = 0.001;

/// The longest piece of a mark, or of a box's face, in a paint drawn over others (metres). The depth bias that settles
/// a tie between two paints in one plane (harbour/mod.rs `material`) is a constant one, which the GPU counts in steps
/// of the triangle's NEAREST depth: on one long triangle (a 445 m road line seen from 12 m) the steps it counts at
/// its far end are those of 12 m, and the bias there grew to tens of centimetres, so the lines were drawn over the
/// trucks driving on them (playtest 2026-12). Cut into pieces this short, a piece's nearest point is never much
/// nearer than the rest of it, and the bias stays a fraction of a millimetre out to the map's far side
/// (`the_paint_bias_stays_a_hairs_width`).
pub const TILE_M: f32 = 8.0;

/// A box's corners: bottom four round, then the top four the same way.
pub fn box_corners(a: Vec3, b: Vec3) -> [Vec3; 8] {
    [
        Vec3::new(a.x, a.y, a.z),
        Vec3::new(b.x, a.y, a.z),
        Vec3::new(b.x, b.y, a.z),
        Vec3::new(a.x, b.y, a.z),
        Vec3::new(a.x, a.y, b.z),
        Vec3::new(b.x, a.y, b.z),
        Vec3::new(b.x, b.y, b.z),
        Vec3::new(a.x, b.y, b.z),
    ]
}

/// A deterministic 0..1 value from a position and a salt (colour picks, small variations).
pub fn hash01(x: f32, y: f32, salt: u32) -> f32 {
    let mut h = (x * 7.31).to_bits() ^ (y * 3.17).to_bits().rotate_left(13) ^ salt.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h & 0xFF_FFFF) as f32 / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every triangle of a closed solid winds counter-clockwise seen from outside (Bevy's front faces).
    fn assert_outward(m: &ArtMesh, centre: Vec3) {
        for p in m.parts.values() {
            for t in p.indices.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(p.positions[i as usize]));
                let n = (b - a).cross(c - a);
                let mid = (a + b + c) / 3.0;
                assert!(n.dot(mid - to_bevy(centre)) > -1e-6, "a face winds inward at {mid}");
                let stored = Vec3::from_array(p.normals[t[0] as usize]);
                assert!(stored.dot(n.normalize()) > 0.99, "the stored normal matches the winding");
            }
        }
    }

    #[test]
    fn boxes_bars_prisms_and_wedges_face_outward() {
        let mut m = ArtMesh::default();
        m.cuboid(Paint::Steel, Vec3::new(1.0, 2.0, 0.0), Vec3::new(3.0, 5.0, 2.0));
        assert_eq!(m.triangles(), 12);
        assert_outward(&m, Vec3::new(2.0, 3.5, 1.0));
        let mut m = ArtMesh::default();
        m.bar(Paint::Steel, Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 3.0), 0.2);
        assert_outward(&m, Vec3::new(1.0, 0.5, 1.5));
        let mut m = ArtMesh::default();
        m.prism(Paint::Steel, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 0.3, 8);
        assert_outward(&m, Vec3::new(0.0, 0.0, 0.5));
        let mut m = ArtMesh::default();
        m.prism(Paint::Steel, Vec3::new(-1.0, 0.0, 0.5), Vec3::new(1.0, 0.0, 0.5), 0.4, 10);
        assert_outward(&m, Vec3::new(0.0, 0.0, 0.5));
        for rise in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
            let mut m = ArtMesh::default();
            m.wedge(Paint::Steel, Vec3::ZERO, Vec3::new(4.0, 2.0, 1.0), rise);
            assert_eq!(m.triangles(), 8, "two quads, a slope and two triangles");
            // a wedge's centroid is inside it
            let c = Vec3::new(2.0, 1.0, 0.33) + rise * 0.5;
            assert_outward(&m, c);
            let (_, hi) = m.bounds().unwrap();
            assert!((hi.z - 1.0).abs() < 1e-5);
        }
        let mut m = ArtMesh::default();
        m.extrude(Paint::Concrete, &[(-0.3, 0.0), (0.3, 0.0), (0.1, 0.9), (-0.1, 0.9)], true, 5.0, 0.0, 4.0);
        assert_outward(&m, Vec3::new(2.0, 5.0, 0.4));
    }

    /// The blend contract's mesh side: a skirt's weights stay with their corners whichever way the polygon is
    /// wound, it lies exactly on the corners it was given (its depth bias makes it win, not a lift), its weights
    /// run on below 0, and only its triangles get vertex colours.
    #[test]
    fn a_blend_skirt_keeps_its_weights_and_gets_its_own_mesh() {
        let mut m = ArtMesh::default();
        // 40 m2 of plain grass, then its skirt on the sand east of it: the border at x = 4 (weight 1), 0 at 4.8
        m.poly(
            Paint::Grass,
            &[Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 10.0, 0.0), Vec3::new(0.0, 10.0, 0.0)],
            Vec3::Z,
        );
        let skirt =
            [Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 10.0, 0.0), Vec3::new(8.0, 10.0, 0.0), Vec3::new(8.0, 0.0, 0.0)];
        // given clockwise (seen from above) on purpose: poly_w turns it, and the weights must turn with it
        m.poly_w(Paint::Grass, &skirt, Vec3::Z, &[1.0, 1.0, -4.0, -4.0]);
        m.tri_w(
            Paint::Sand,
            [Vec3::new(9.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 0.0), Vec3::new(9.0, 1.0, 0.0)],
            Vec3::Z,
            [1.0, 2.0, -1.0],
        );
        let part = &m.parts[&Paint::Grass];
        assert_eq!((part.positions.len(), part.weights.len()), (8, 8));
        for (i, p) in part.positions.iter().enumerate() {
            let d = to_design(Vec3::from_array(*p));
            let want = if i < 4 {
                1.0
            } else if d.x < 4.4 {
                SKIRT_FULL
            } else {
                -4.0
            };
            assert_eq!(part.weight(i), want, "corner {i} at {d}");
            assert_eq!(d.z, 0.0, "a skirt lies on the very corners it was given ({d})");
        }
        assert_eq!(
            m.parts[&Paint::Sand].weights,
            vec![SKIRT_FULL, SKIRT_FULL, -1.0],
            "weights are capped, not clamped below"
        );
        assert!(SKIRT_FULL < 1.0 && SKIRT_FULL > 0.97, "a border corner is a skirt's and always kept");

        // appended to a mesh with plain grass in it, the weights still sit on the skirt's corners
        let mut all = ArtMesh::default();
        all.cuboid(Paint::Grass, Vec3::new(20.0, 0.0, 0.0), Vec3::new(21.0, 1.0, 1.0));
        all.append(&m);
        all.cuboid(Paint::Grass, Vec3::new(30.0, 0.0, 0.0), Vec3::new(31.0, 1.0, 1.0));
        let part = &all.parts[&Paint::Grass];
        assert_eq!((part.positions.len(), part.weights.len()), (24 + 8 + 24, 24 + 8));
        assert_eq!((0..part.positions.len()).filter(|&i| part.weight(i) < 1.0).count(), 4);

        // one mesh per paint as before, and the skirt's two triangles in a second one with the weights as colours
        let meshes = all.into_meshes();
        let grass: Vec<&Mesh> = meshes.iter().filter(|(p, _)| *p == Paint::Grass).map(|(_, m)| m).collect();
        assert_eq!(grass.len(), 2);
        assert!(grass[0].attribute(Mesh::ATTRIBUTE_COLOR).is_none(), "everything that is no skirt draws as it did");
        assert_eq!(grass[0].indices().unwrap().len(), (12 + 2 + 12) * 3);
        assert_eq!(grass[1].indices().unwrap().len(), 2 * 3);
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) = grass[1].attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("the skirt's mesh carries its weights");
        };
        assert_eq!(c.len(), grass[1].count_vertices());
        assert!(c.iter().all(|c| c[..3] == [1.0, 1.0, 1.0]) && c.iter().filter(|c| c[3] == -4.0).count() == 2);
        // a skirt over a whole triangle (all weights 1) is still a skirt: its own mesh, its own depth bias
        let mut whole = ArtMesh::default();
        whole.blend_tri(Paint::Grass, [Vec3::ZERO, Vec3::X, Vec3::Y], [true; 3], [true; 3], 0.8);
        assert_eq!(whole.parts[&Paint::Grass].weights, vec![SKIRT_FULL; 3]);
        let meshes = whole.into_meshes();
        assert!(meshes.len() == 1 && meshes[0].1.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
        // a paint with no skirt: one mesh, no colours
        let mut plain = ArtMesh::default();
        plain.cuboid(Paint::Steel, Vec3::ZERO, Vec3::ONE);
        let meshes = plain.into_meshes();
        assert!(meshes.len() == 1 && meshes[0].1.attribute(Mesh::ATTRIBUTE_COLOR).is_none());
        // a skirt in its ground's plane is no flicker (its depth bias decides)
        let mut ground = ArtMesh::default();
        let tri = [Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 4.0, 0.0)];
        ground.poly(Paint::Topsoil, &tri, Vec3::Z);
        ground.tri_w(Paint::Grass, tri, Vec3::Z, [1.0, 1.0, -4.0]);
        assert_eq!(ground.fighting_faces(4), Vec::<String>::new());
        ground.poly(Paint::Grass, &tri, Vec3::Z);
        assert_eq!(ground.fighting_faces(4).len(), 1, "two plain grounds in one plane still do");
    }

    /// An object's faces are flagged, wherever they end up: built into a shared mesh, appended, beside a skirt.
    /// The flag is the mesh's UV (1, 0); everything else keeps (0, 0).
    #[test]
    fn an_objects_faces_are_flagged_flat() {
        let mut m = ArtMesh::default();
        m.cuboid(Paint::Wood, Vec3::ZERO, Vec3::ONE);
        m.object(|m| {
            m.cuboid(Paint::Wood, Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 1.0, 1.0));
            m.cuboid(Paint::Steel, Vec3::new(2.0, 0.0, 1.0), Vec3::new(3.0, 1.0, 1.2));
        });
        m.cuboid(Paint::Wood, Vec3::new(4.0, 0.0, 0.0), Vec3::new(5.0, 1.0, 1.0));
        m.tri_w(Paint::Wood, [Vec3::ZERO, Vec3::X, Vec3::Y], Vec3::Z, [1.0, 1.0, -1.0]);
        let wood = &m.parts[&Paint::Wood];
        let flat: Vec<bool> = (0..wood.positions.len()).map(|i| wood.is_flat(i)).collect();
        assert_eq!(flat.iter().filter(|f| **f).count(), 24);
        assert!(flat[..24].iter().all(|f| !f) && flat[24..48].iter().all(|f| *f) && flat[48..].iter().all(|f| !f));
        let mut all = ArtMesh::default();
        all.cuboid(Paint::Wood, Vec3::splat(9.0), Vec3::splat(10.0));
        all.append(&m);
        let uv = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv.clone(),
            _ => panic!("art meshes carry UV_0"),
        };
        for (paint, mesh) in all.into_meshes() {
            let (uv, skirt) = (uv(&mesh), mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
            let flagged = uv.iter().filter(|u| **u == [1.0, 0.0]).count();
            assert!(uv.iter().all(|u| *u == [1.0, 0.0] || *u == [0.0, 0.0]));
            let want = match (paint, skirt) {
                (Paint::Wood, false) => 24,
                (Paint::Steel, false) => 24,
                _ => 0,
            };
            assert_eq!(flagged, want, "{paint:?} (skirt: {skirt})");
        }
        // a splitter that moves vertices one by one keeps both the flags and the weights
        let mut chunk = Part::default();
        let moved: Vec<u32> = (0..wood.positions.len()).map(|i| chunk.take_vertex(wood, i)).collect();
        assert_eq!(moved.last().copied(), Some(wood.positions.len() as u32 - 1));
        assert!(
            (0..wood.positions.len()).all(|i| chunk.is_flat(i) == wood.is_flat(i) && chunk.weight(i) == wood.weight(i))
        );
        let mut late = Part::default();
        late.take_vertex(wood, 0);
        late.take_vertex(wood, 24);
        late.take_vertex(wood, wood.positions.len() - 1);
        assert_eq!((late.is_flat(0), late.is_flat(1), late.is_flat(2)), (false, true, false));
        assert_eq!((late.weight(0), late.weight(1), late.weight(2)), (1.0, 1.0, -1.0));
        // a mesh of its own, all of it an object
        let mut prop = ArtMesh::default();
        prop.cuboid(Paint::Concrete, Vec3::ZERO, Vec3::ONE);
        prop.set_flat();
        assert!(uv(&prop.into_meshes()[0].1).iter().all(|u| *u == [1.0, 0.0]));
    }

    /// A whole ground's skirts: grass (over) beside sand (under) on a grid. Each sand triangle on the border is
    /// drawn again in grass, corner for corner (so the copy has the ground's own depth), weighted by the distance
    /// from the border; the grass's own triangles get nothing; where two paints run over one triangle the higher
    /// one lies a millimetre over the other.
    #[test]
    fn a_grounds_skirts_follow_its_borders() {
        // 3 x 2 cells of 4 m: grass where x < 4 (and the cell at x 4..8, y 4..8), sand elsewhere
        let cell = |i: i32, j: i32| if i == 0 || (i == 1 && j == 1) { Paint::Grass } else { Paint::Sand };
        let mut tris = Vec::new();
        for i in 0..3 {
            for j in 0..2 {
                let p = |a: i32, b: i32| Vec3::new((i + a) as f32 * 4.0, (j + b) as f32 * 4.0, 0.0);
                tris.push((cell(i, j), [p(0, 0), p(1, 0), p(1, 1)]));
                tris.push((cell(i, j), [p(0, 0), p(1, 1), p(0, 1)]));
            }
        }
        let rank = |p: Paint| if p == Paint::Grass { 1 } else { 0 };
        let mut m = ArtMesh::default();
        m.blend_ground(&tris, rank, 0.8);
        assert!(!m.parts.contains_key(&Paint::Sand), "the lower paint has no skirt");
        let part = &m.parts[&Paint::Grass];
        // the true border: x = 4 for y in 0..4, y = 4 for x in 4..8, x = 8 for y in 4..8
        let border = |p: Vec3| {
            let seg = |a: Vec2, b: Vec2| {
                let t = ((p.truncate() - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                (a + (b - a) * t).distance(p.truncate())
            };
            seg(Vec2::new(4.0, 0.0), Vec2::new(4.0, 4.0))
                .min(seg(Vec2::new(4.0, 4.0), Vec2::new(8.0, 4.0)))
                .min(seg(Vec2::new(8.0, 4.0), Vec2::new(8.0, 8.0)))
        };
        let sand: Vec<[Vec3; 3]> = tris.iter().filter(|(p, _)| *p == Paint::Sand).map(|(_, t)| *t).collect();
        let (mut kept, mut on_border) = (0.0, 0);
        for t in part.indices.chunks(3) {
            let c = [t[0], t[1], t[2]].map(|i| to_design(Vec3::from_array(part.positions[i as usize])));
            let w = [t[0], t[1], t[2]].map(|i| part.weight(i as usize));
            // the copy is one of the sand's triangles, corner for corner
            assert!(sand.iter().any(|s| c.iter().all(|p| s.contains(p))), "a skirt that is no sand triangle: {c:?}");
            for (p, w) in c.iter().zip(w) {
                let d = border(*p);
                // never more than the distance from the border allows (where two border edges meet in a corner,
                // each copy's weight counts from its own edge, and the other copy covers the rest)
                assert!(w <= 1.0 - d / 0.8 + 0.02, "weight {w} at {d} m ({p})");
                on_border += (w == SKIRT_FULL && d < 1e-3) as u32;
            }
            // the part of the copy the shader can keep (weight over 0): sampled
            let area = (c[1] - c[0]).cross(c[2] - c[0]).length() / 2.0;
            let n = 60;
            let mut inside = 0;
            for i in 0..n {
                for j in 0..n - i {
                    let (u, v) = ((i as f32 + 0.33) / n as f32, (j as f32 + 0.33) / n as f32);
                    let wt = w[0] * (1.0 - u - v) + w[1] * u + w[2] * v;
                    let p = c[0] * (1.0 - u - v) + c[1] * u + c[2] * v;
                    if wt > 0.0 {
                        inside += 1;
                        assert!(border(p) < 0.8 + 0.05, "kept {} m from the border at {p}", border(p));
                    }
                }
            }
            kept += area * inside as f32 / (n * (n + 1) / 2) as f32;
        }
        // 12 m of border, 0.8 m deep, with the corners' overlaps and cut-offs
        assert!((7.0..=11.5).contains(&kept), "{kept} m2 of skirt can be kept");
        assert!(on_border >= 6, "every border edge's two corners are in the skirt, at full weight ({on_border})");
        // two paints of one rank keep their edge
        let mut m = ArtMesh::default();
        m.blend_ground(&tris, |_| 0, 0.8);
        assert_eq!(m.triangles(), 0);
        // a width per pair of paints; and two paints over one triangle: the higher-ranked a millimetre over the other
        let three = [
            (Paint::Sand, [Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 4.0, 0.0)]),
            (Paint::Grass, [Vec3::ZERO, Vec3::new(0.0, 4.0, 0.0), Vec3::new(-4.0, 0.0, 0.0)]),
            (Paint::Topsoil, [Vec3::ZERO, Vec3::new(4.0, -4.0, 0.0), Vec3::new(4.0, 0.0, 0.0)]),
        ];
        let rank = |p: Paint| match p {
            Paint::Grass => 2,
            Paint::Topsoil => 1,
            _ => 0,
        };
        let mut m = ArtMesh::default();
        m.blend_ground_by(&three, rank, |over, _| if over == Paint::Grass { 2.0 } else { 0.5 });
        let height = |paint: Paint| to_design(Vec3::from_array(m.parts[&paint].positions[0])).z;
        assert_eq!(height(Paint::Topsoil), 0.0);
        assert!((height(Paint::Grass) - SKIRT_STEP).abs() < 1e-7, "grass lies over the soil's skirt on the sand");
        // the grass's weight falls to 0 2 m from its border (x = 0), the soil's 0.5 m from its own (y = 0): at the
        // sand triangle's far corner, 4 m off, they are 1 - 4 / 2 and 1 - 4 / 0.5
        let has = |paint: Paint, w: f32| m.parts[&paint].weights.iter().any(|v| (v - w).abs() < 1e-4);
        assert!(has(Paint::Grass, -1.0) && has(Paint::Topsoil, -7.0));
    }

    #[test]
    fn the_frame_conversion_round_trips() {
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(to_bevy(p), Vec3::new(1.0, 3.0, -2.0));
        assert_eq!(to_design(to_bevy(p)), p);
        let (a, b) = design_box(Vec3::new(0.0, 0.0, -5.0), Vec3::new(1.0, 2.0, -3.0));
        assert_eq!((a, b), (Vec3::new(0.0, 3.0, 0.0), Vec3::new(1.0, 5.0, 2.0)));
    }

    #[test]
    fn marks_face_up_and_the_hash_is_steady() {
        let mut m = ArtMesh::default();
        m.mark(Paint::LineWhite, 0.0, 0.0, 2.0, 0.1, 0.0);
        let p = &m.parts[&Paint::LineWhite];
        assert!(p.normals.iter().all(|n| (Vec3::from_array(*n) - Vec3::Y).length() < 1e-6));
        assert_eq!(hash01(3.0, 4.0, 1), hash01(3.0, 4.0, 1));
        assert_ne!(hash01(3.0, 4.0, 1), hash01(3.0, 4.0, 2));
        assert!((0.0..1.0).contains(&hash01(-7.5, 12.25, 9)));
    }
}
