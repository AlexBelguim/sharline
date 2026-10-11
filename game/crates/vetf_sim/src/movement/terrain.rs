//! Height-field terrain collision for large outdoor maps (the extraction map: 1.5 x 1.3 km at 1 m).
//!
//! A regular grid of surface heights in the design frame (x east, y north; Bevy = (x, z, -y)), solid below the
//! surface, so the ground stops players, bullets and throwables like a brush does. Every quad is split along its
//! south-west to north-east diagonal (the same split the terrain meshes use), and each half is a triangular prism
//! from the surface down to a floor below the lowest sample.
//!
//! Traces reuse the brushes' plane clipping ([`super::collision::clip_convex`]), so fractions, normals and
//! `start_solid` mean exactly what they mean for brushes. A box sweep against a prism also gets the separating
//! axes of the prism's top edges crossed with the box axes. Without them, the box-expanded planes of a prism bulge
//! past its top edges, and a box sliding over a convex fold of the ground (every crest, every ridge between two
//! triangles) would snag on the neighbouring prism's side as if it were a tiny wall. With them the expanded prism
//! is the exact Minkowski sum, and walking over terrain is as smooth as walking on one plane.
//!
//! Queries only visit the quads under the sweep: every quad in a short sweep's footprint, or a 2D walk along a
//! long one (a bullet) with an early exit once the walk passes the best hit. No allocation per trace.

use super::broadphase::walk_cells;
use super::collision::{Plane, SKIN, Trace, clip_convex};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

/// The hole value in the u16 height encoding: no ground on the quads touching this sample (another kit supplies it).
pub const HOLE_U16: u16 = u16::MAX;

/// Swept boxes that cover at most this many quads test every quad in their footprint.
const SMALL_SWEEP_QUADS: usize = 64;
/// How far below the lowest sample the prisms reach (metres).
const FLOOR_DEPTH: f32 = 12.0;
/// Most planes a prism can have: 8 sides, caps and bevels, plus 12 edge-axis planes.
const MAX_PLANES: usize = 20;

/// A height field in the design frame.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Heightfield {
    /// Design-frame position (x east, y north) of sample (0, 0), metres.
    pub origin: [f32; 2],
    /// Sample spacing, metres.
    pub cell: f32,
    /// Samples along x (east) and y (north).
    pub nx: usize,
    pub ny: usize,
    /// Surface height (design z = Bevy y) per sample, row-major from the south row. Hole samples hold 0.
    heights: Vec<f32>,
    /// One bit per quad ((nx - 1) x (ny - 1), row-major from the south): set when the quad has no ground.
    holes: Vec<u64>,
    min_h: f32,
    max_h: f32,
}

impl fmt::Debug for Heightfield {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Heightfield")
            .field("origin", &self.origin)
            .field("cell", &self.cell)
            .field("nx", &self.nx)
            .field("ny", &self.ny)
            .field("min_h", &self.min_h)
            .field("max_h", &self.max_h)
            .finish_non_exhaustive()
    }
}

impl Heightfield {
    /// A height field from samples (row-major from the south row) and a hole flag per sample.
    pub fn new(
        origin: [f32; 2],
        cell: f32,
        nx: usize,
        ny: usize,
        mut heights: Vec<f32>,
        hole: impl Fn(usize) -> bool,
    ) -> Result<Self, String> {
        if nx < 2 || ny < 2 || cell.is_nan() || cell <= 0.0 || !cell.is_finite() {
            return Err(format!(
                "height field needs at least 2 x 2 samples and a positive cell, got {nx} x {ny}, {cell}"
            ));
        }
        if heights.len() != nx * ny {
            return Err(format!("height field has {} samples, expected {nx} x {ny}", heights.len()));
        }
        let (qx, qy) = (nx - 1, ny - 1);
        let mut holes = vec![0u64; (qx * qy).div_ceil(64)];
        let mut sample_hole = vec![false; nx * ny];
        for (k, h) in heights.iter_mut().enumerate() {
            if hole(k) || !h.is_finite() {
                sample_hole[k] = true;
                *h = 0.0;
            }
        }
        let (mut min_h, mut max_h) = (f32::INFINITY, f32::NEG_INFINITY);
        for (k, h) in heights.iter().enumerate() {
            if !sample_hole[k] {
                min_h = min_h.min(*h);
                max_h = max_h.max(*h);
            }
        }
        for j in 0..qy {
            for i in 0..qx {
                let k = j * nx + i;
                if sample_hole[k] || sample_hole[k + 1] || sample_hole[k + nx] || sample_hole[k + nx + 1] {
                    let q = j * qx + i;
                    holes[q / 64] |= 1 << (q % 64);
                }
            }
        }
        if !min_h.is_finite() {
            (min_h, max_h) = (0.0, 0.0);
        }
        Ok(Self { origin, cell, nx, ny, heights, holes, min_h, max_h })
    }

    /// Decodes the u16 encoding (`z = offset + v * scale`, [`HOLE_U16`] = hole), as the map files store it.
    pub fn from_u16(
        origin: [f32; 2],
        cell: f32,
        nx: usize,
        ny: usize,
        raw: &[u16],
        offset: f32,
        scale: f32,
    ) -> Result<Self, String> {
        let heights = raw.iter().map(|&v| offset + v as f32 * scale).collect();
        Self::new(origin, cell, nx, ny, heights, |k| raw[k] == HOLE_U16)
    }

    /// Lowest and highest surface sample.
    pub fn height_range(&self) -> (f32, f32) {
        (self.min_h, self.max_h)
    }

    /// The bottom of the solid (Bevy y).
    pub fn floor(&self) -> f32 {
        self.min_h - FLOOR_DEPTH
    }

    /// Bevy-space bounds of the field (from its floor to its highest sample).
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (x0, y0) = (self.origin[0], self.origin[1]);
        let (x1, y1) = (x0 + (self.nx - 1) as f32 * self.cell, y0 + (self.ny - 1) as f32 * self.cell);
        (Vec3::new(x0, self.floor(), -y1), Vec3::new(x1, self.max_h, -y0))
    }

    /// Sample height (design z) at grid indices.
    #[inline]
    pub fn sample(&self, i: usize, j: usize) -> f32 {
        self.heights[j * self.nx + i]
    }

    /// Whether quad `(i, j)` has no ground.
    #[inline]
    pub fn is_hole(&self, i: usize, j: usize) -> bool {
        let q = j * (self.nx - 1) + i;
        self.holes[q / 64] & (1 << (q % 64)) != 0
    }

    /// Grid coordinates (fractional sample units) of a Bevy point.
    #[inline]
    fn grid(&self, p: Vec3) -> Vec2 {
        Vec2::new((p.x - self.origin[0]) / self.cell, (-p.z - self.origin[1]) / self.cell)
    }

    /// The quad under a Bevy point and the local (u, v) inside it, if the point is over ground.
    fn locate(&self, p: Vec3) -> Option<(usize, usize, f32, f32)> {
        let g = self.grid(p);
        let (i, j) = (g.x.floor(), g.y.floor());
        if i < 0.0 || j < 0.0 || i >= (self.nx - 1) as f32 || j >= (self.ny - 1) as f32 {
            return None;
        }
        let (i, j) = (i as usize, j as usize);
        (!self.is_hole(i, j)).then_some((i, j, g.x - i as f32, g.y - j as f32))
    }

    /// Surface height (Bevy y) under a Bevy point, `None` off the field or over a hole.
    pub fn height_at(&self, p: Vec3) -> Option<f32> {
        let (i, j, u, v) = self.locate(p)?;
        let (h00, h10, h01, h11) = self.corners(i, j);
        Some(if u >= v { h00 + (h10 - h00) * u + (h11 - h10) * v } else { h00 + (h11 - h01) * u + (h01 - h00) * v })
    }

    /// Upward surface normal (Bevy) under a Bevy point.
    pub fn normal_at(&self, p: Vec3) -> Option<Vec3> {
        let (i, j, u, v) = self.locate(p)?;
        let (h00, h10, h01, h11) = self.corners(i, j);
        let c = self.cell;
        let n = if u >= v { Vec3::new(-(h10 - h00), c, h11 - h10) } else { Vec3::new(h01 - h11, c, h01 - h00) };
        Some(n.normalize())
    }

    #[inline]
    fn corners(&self, i: usize, j: usize) -> (f32, f32, f32, f32) {
        let k = j * self.nx + i;
        (self.heights[k], self.heights[k + 1], self.heights[k + self.nx], self.heights[k + self.nx + 1])
    }

    /// The convex prism under one triangle of quad `(i, j)`: `upper` = the north-west half. With `edges`, the
    /// separating axes of its top edges against the box axes are added (needed for box sweeps, not for rays).
    fn prism(&self, i: usize, j: usize, upper: bool, edges: bool, out: &mut [Plane; MAX_PLANES]) -> usize {
        let c = self.cell;
        let x0 = self.origin[0] + i as f32 * c;
        let z0 = -(self.origin[1] + j as f32 * c);
        let (x1, z1) = (x0 + c, z0 - c);
        let (h00, h10, h01, h11) = self.corners(i, j);
        let top = if upper {
            [Vec3::new(x0, h00, z0), Vec3::new(x1, h11, z1), Vec3::new(x0, h01, z1)]
        } else {
            [Vec3::new(x0, h00, z0), Vec3::new(x1, h10, z0), Vec3::new(x1, h11, z1)]
        };
        let floor = self.floor();
        let n_top = (top[1] - top[0]).cross(top[2] - top[0]).normalize();
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let diag = if upper {
            Plane { normal: Vec3::new(s, 0.0, s), dist: (x0 + z0) * s }
        } else {
            Plane { normal: Vec3::new(-s, 0.0, -s), dist: -(x0 + z0) * s }
        };
        let base = [
            Plane { normal: n_top, dist: n_top.dot(top[0]) },
            diag,
            Plane { normal: Vec3::X, dist: x1 },
            Plane { normal: Vec3::NEG_X, dist: -x0 },
            Plane { normal: Vec3::Z, dist: z0 },
            Plane { normal: Vec3::NEG_Z, dist: -z1 },
            Plane { normal: Vec3::Y, dist: top[0].y.max(top[1].y).max(top[2].y) },
            Plane { normal: Vec3::NEG_Y, dist: -floor },
        ];
        out[..base.len()].copy_from_slice(&base);
        let mut n = base.len();
        if edges {
            let verts = [top[0], top[1], top[2], top[0].with_y(floor), top[1].with_y(floor), top[2].with_y(floor)];
            for k in 0..3 {
                let e = top[(k + 1) % 3] - top[k];
                for axis in [Vec3::X, Vec3::Z] {
                    let a = e.cross(axis);
                    let len2 = a.length_squared();
                    if len2 < 1e-10 {
                        continue;
                    }
                    let a = a / len2.sqrt();
                    // Skip axes that are (nearly) axial: the bevels above already cover them.
                    if a.abs().max_element() > 0.9999 {
                        continue;
                    }
                    for dir in [a, -a] {
                        let dist = verts.iter().map(|v| dir.dot(*v)).fold(f32::NEG_INFINITY, f32::max);
                        out[n] = Plane { normal: dir, dist };
                        n += 1;
                    }
                }
            }
        }
        n
    }

    /// Clips the sweep of a box (`half` extents, centred on the moving point) from `start` to `end` against the
    /// ground, updating `best` like a brush would.
    pub(crate) fn clip_trace(&self, start: Vec3, end: Vec3, half: Vec3, best: &mut Trace) {
        let a = self.grid(start);
        let b = self.grid(end);
        let reach = Vec2::new(half.x, half.z) / self.cell + Vec2::splat(SKIN / self.cell);
        let lo = a.min(b) - reach;
        let hi = a.max(b) + reach;
        let (qx, qy) = (self.nx as i64 - 1, self.ny as i64 - 1);
        let (i0, j0) = ((lo.x.floor() as i64).max(0), (lo.y.floor() as i64).max(0));
        let (i1, j1) = ((hi.x.floor() as i64).min(qx - 1), (hi.y.floor() as i64).min(qy - 1));
        if i0 > i1 || j0 > j1 {
            return;
        }
        let edges = half != Vec3::ZERO;
        if ((i1 - i0 + 1) * (j1 - j0 + 1)) as usize <= SMALL_SWEEP_QUADS {
            for j in j0..=j1 {
                for i in i0..=i1 {
                    self.clip_quad(i as usize, j as usize, start, end, half, edges, best);
                }
            }
            return;
        }
        let r = reach.x.max(reach.y).ceil() as i64;
        walk_cells(a, b, qx as usize, qy as usize, |ci, cj, t_enter| {
            if t_enter > best.fraction {
                return false;
            }
            let (ci, cj) = (ci as i64, cj as i64);
            for j in (cj - r).max(0)..=(cj + r).min(qy - 1) {
                for i in (ci - r).max(0)..=(ci + r).min(qx - 1) {
                    self.clip_quad(i as usize, j as usize, start, end, half, edges, best);
                }
            }
            true
        });
        // A sweep that starts or ends off the grid's walk still has its end cells covered by the reach above.
    }

    #[allow(clippy::too_many_arguments)]
    fn clip_quad(&self, i: usize, j: usize, start: Vec3, end: Vec3, half: Vec3, edges: bool, best: &mut Trace) {
        if self.is_hole(i, j) {
            return;
        }
        let (h00, h10, h01, h11) = self.corners(i, j);
        let qmax = h00.max(h10).max(h01).max(h11);
        // The part of the sweep over this quad (its footprint grown by the box), then a height reject.
        let c = self.cell;
        let x0 = self.origin[0] + i as f32 * c;
        let z0 = -(self.origin[1] + j as f32 * c);
        let (lo_x, hi_x) = (x0 - half.x - SKIN, x0 + c + half.x + SKIN);
        let (lo_z, hi_z) = (z0 - c - half.z - SKIN, z0 + half.z + SKIN);
        let d = end - start;
        let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
        for (p, dp, lo, hi) in [(start.x, d.x, lo_x, hi_x), (start.z, d.z, lo_z, hi_z)] {
            if dp.abs() < 1e-12 {
                if p < lo || p > hi {
                    return;
                }
            } else {
                let (mut ta, mut tb) = ((lo - p) / dp, (hi - p) / dp);
                if ta > tb {
                    std::mem::swap(&mut ta, &mut tb);
                }
                t0 = t0.max(ta);
                t1 = t1.min(tb);
            }
        }
        if t0 > t1 {
            return;
        }
        let low = (start.y + d.y * t0).min(start.y + d.y * t1) - half.y;
        if low > qmax + SKIN * 2.0 {
            return;
        }
        let mut planes = [Plane { normal: Vec3::ZERO, dist: 0.0 }; MAX_PLANES];
        for upper in [false, true] {
            let n = self.prism(i, j, upper, edges, &mut planes);
            clip_convex(&planes[..n], true, start, end, half, best);
        }
    }

    /// For every terrain prism the box (`half` extents, centred at `c`) is inside: the move out through each of its
    /// faces, just past it (the brushes' rule in `CollisionWorld::push_out`).
    pub(crate) fn face_pushes(&self, c: Vec3, half: Vec3, out: &mut Vec<Vec3>) {
        let lo = self.grid(c) - Vec2::new(half.x, half.z) / self.cell;
        let hi = self.grid(c) + Vec2::new(half.x, half.z) / self.cell;
        let (qx, qy) = (self.nx as i64 - 1, self.ny as i64 - 1);
        let mut planes = [Plane { normal: Vec3::ZERO, dist: 0.0 }; MAX_PLANES];
        let (i0, j0) = ((lo.x.floor() as i64).max(0), (lo.y.floor() as i64).max(0));
        let (i1, j1) = ((hi.x.floor() as i64).min(qx - 1), (hi.y.floor() as i64).min(qy - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (i, j) = (i as usize, j as usize);
                if self.is_hole(i, j) {
                    continue;
                }
                for upper in [false, true] {
                    let n = self.prism(i, j, upper, half != Vec3::ZERO, &mut planes);
                    let inside =
                        planes[..n].iter().all(|p| c.dot(p.normal) - (p.dist + half.dot(p.normal.abs())) <= 0.0);
                    if !inside {
                        continue;
                    }
                    for p in &planes[..n] {
                        let depth = c.dot(p.normal) - (p.dist + half.dot(p.normal.abs()));
                        out.push(p.normal * (-depth + SKIN * 2.0));
                    }
                }
            }
        }
    }
}

/// A shared, cheaply cloned height field (levels are cloned; the samples are not).
#[derive(Clone)]
pub struct TerrainRef(pub Arc<Heightfield>);

impl Deref for TerrainRef {
    type Target = Heightfield;
    fn deref(&self) -> &Heightfield {
        &self.0
    }
}

impl fmt::Debug for TerrainRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl PartialEq for TerrainRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

impl Serialize for TerrainRef {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

impl<'de> Deserialize<'de> for TerrainRef {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Heightfield::deserialize(d).map(|h| TerrainRef(Arc::new(h)))
    }
}

#[cfg(test)]
mod tests;
