//! HULLFALL's ground, drawn from the very height field the collision uses (`hullfall::terrain::field`), in 100 m
//! chunks so the far ones are culled. Each cell takes the paint of what it is (forest floor, scar earth, ash, gravel,
//! river bed, crater glass, rock where it is too steep to stand on, the tracks), and flat runs of cells of one paint are
//! merged into big quads, so the 800 000 cells come down to a budget.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use std::collections::HashSet;
use vetf_sim::maps::new_maps::hullfall::layout::*;
use vetf_sim::maps::new_maps::hullfall::terrain::field;
use vetf_sim::movement::collision::Heightfield;

/// A chunk's size (cells, = metres).
pub const CHUNK: usize = 100;
/// How far a merged quad may stray from the cells it covers (m): on the forest floor, where nothing stands on a
/// precise edge, and on the open ground and the play areas.
pub const FOREST_TOL: f32 = 0.12;
pub const FLAT_TOL: f32 = 0.03;

/// The tolerance for a paint's ground.
pub fn tol(paint: Paint) -> f32 {
    match paint {
        Paint::Grass => FOREST_TOL,
        Paint::Rock | Paint::Apron => 0.08,
        _ => FLAT_TOL,
    }
}

/// One chunk of ground.
pub struct Chunk {
    pub i: usize,
    pub j: usize,
    pub mesh: ArtMesh,
}

/// What the ground is at design point `p` (a cell's middle), its height `h` and its slope (degrees).
pub fn paint_at(p: Vec2, h: f32, slope_deg: f32, river: &[Vec2], roads: &[(&'static str, Vec<Vec2>)]) -> Paint {
    let (d, _) = river_dist(river, p);
    if d < RIVER_HW - 0.5 {
        return Paint::Shoal;
    }
    if slope_deg > 46.0 {
        return Paint::Rock;
    }
    if d < GORGE_RIM_HW && h < GORGE_FLOOR_Z + 0.4 {
        return Paint::Apron;
    }
    let r = p.distance(crater());
    if r < CRATER_FLOOR_R + 0.5 && h < CRATER_FLOOR_Z + 0.3 {
        return Paint::Shoal;
    }
    if r < CRATER_RIM_R + 1.0 {
        return Paint::Cardboard;
    }
    let (s, t) = st(p);
    let in_scar = s > -8.0 && s < 662.0 && t.abs() < scar_w(s.clamp(0.0, 650.0)) - 0.5;
    if in_scar {
        if s > FURROW.0 && s < FURROW.1 + 40.0 {
            return Paint::CladdingRib;
        }
        if s > EMBER.0 && s < EMBER.1 {
            return Paint::Apron;
        }
        return Paint::Cardboard;
    }
    if s > 95.0 && s < 260.0 && t.abs() < scar_w(s.clamp(0.0, 650.0)) + 45.0 {
        return Paint::Apron;
    }
    if roads.iter().any(|(_, pts)| polyline_dist(pts, p) < ROAD_HW) {
        return Paint::Sand;
    }
    Paint::Grass
}

/// The paints of every cell (row-major from the south).
fn cell_paints(f: &Heightfield) -> Vec<Paint> {
    let (river, roads) = (river(), roads());
    let (nx, ny) = (f.nx - 1, f.ny - 1);
    let mut out = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            let (h00, h10, h01, h11) = (f.sample(i, j), f.sample(i + 1, j), f.sample(i, j + 1), f.sample(i + 1, j + 1));
            let h = (h00 + h10 + h01 + h11) * 0.25;
            // the steeper of the cell's two triangles
            let g0 = Vec2::new(h10 - h00, h11 - h10).length() / f.cell;
            let g1 = Vec2::new(h11 - h01, h01 - h00).length() / f.cell;
            let slope = g0.max(g1).atan().to_degrees();
            let p = Vec2::new(f.origin[0] + (i as f32 + 0.5) * f.cell, f.origin[1] + (j as f32 + 0.5) * f.cell);
            out.push(paint_at(p, h, slope, &river, &roads));
        }
    }
    out
}

/// A run of cells drawn as one piece.
struct Block {
    paint: Paint,
    i0: usize,
    j0: usize,
    i1: usize,
    j1: usize,
}

struct Ctx<'a> {
    f: &'a Heightfield,
    paints: &'a [Paint],
}

impl Ctx<'_> {
    fn point(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.f.origin[0] + i as f32 * self.f.cell,
            self.f.origin[1] + j as f32 * self.f.cell,
            self.f.sample(i, j),
        )
    }

    /// Whether the cells `i0..i1` x `j0..j1` share one paint and lie on the plane through the block's corners.
    fn flat(&self, i0: usize, j0: usize, i1: usize, j1: usize) -> Option<Paint> {
        let nx = self.f.nx - 1;
        let paint = self.paints[j0 * nx + i0];
        let (a, b, c) = (self.f.sample(i0, j0), self.f.sample(i1, j0), self.f.sample(i0, j1));
        let (di, dj) = ((i1 - i0) as f32, (j1 - j0) as f32);
        for j in j0..=j1 {
            for i in i0..=i1 {
                if i < i1 && j < j1 && self.paints[j * nx + i] != paint {
                    return None;
                }
                let want = a + (b - a) * (i - i0) as f32 / di + (c - a) * (j - j0) as f32 / dj;
                if (self.f.sample(i, j) - want).abs() > tol(paint) {
                    return None;
                }
            }
        }
        Some(paint)
    }

    /// Splits the block into flat runs (merged where flat, else halved along the longer side down to single cells).
    fn split(&self, out: &mut Vec<Block>, i0: usize, j0: usize, i1: usize, j1: usize) {
        if i1 - i0 == 1 && j1 - j0 == 1 {
            out.push(Block { paint: self.paints[j0 * (self.f.nx - 1) + i0], i0, j0, i1, j1 });
            return;
        }
        if let Some(paint) = self.flat(i0, j0, i1, j1) {
            out.push(Block { paint, i0, j0, i1, j1 });
            return;
        }
        if i1 - i0 >= j1 - j0 {
            let im = (i0 + i1) / 2;
            self.split(out, i0, j0, im, j1);
            self.split(out, im, j0, i1, j1);
        } else {
            let jm = (j0 + j1) / 2;
            self.split(out, i0, j0, i1, jm);
            self.split(out, i0, jm, i1, j1);
        }
    }

    /// Draws a block. Its border carries every grid point where another block (in this chunk or the next) has a
    /// corner, so neighbours meet at exactly the same vertices: no T-junctions, no cracks. With no such point it is
    /// two triangles; with some, a fan from its middle round them all.
    fn draw(&self, m: &mut ArtMesh, b: &Block, corners: &HashSet<(usize, usize)>) {
        let (i0, j0, i1, j1) = (b.i0, b.j0, b.i1, b.j1);
        let mut ring = Vec::with_capacity(8);
        let mut keep = |i: usize, j: usize, corner: bool| {
            if corner || corners.contains(&(i, j)) {
                ring.push(self.point(i, j));
            }
        };
        for i in i0..i1 {
            keep(i, j0, i == i0);
        }
        for j in j0..j1 {
            keep(i1, j, j == j0);
        }
        for i in (i0 + 1..=i1).rev() {
            keep(i, j1, i == i1);
        }
        for j in (j0 + 1..=j1).rev() {
            keep(i0, j, j == j1);
        }
        if ring.len() == 4 {
            self.quad(m, b.paint, i0, j0, i1, j1);
            return;
        }
        // a corner whose two sides carry no other point: a fan from it covers the block in the fewest triangles
        let n = ring.len();
        let is_corner =
            |p: Vec3| [self.point(i0, j0), self.point(i1, j0), self.point(i1, j1), self.point(i0, j1)].contains(&p);
        if let Some(c) =
            (0..n).find(|&k| is_corner(ring[k]) && is_corner(ring[(k + 1) % n]) && is_corner(ring[(k + n - 1) % n]))
        {
            for k in 1..n - 1 {
                let t = [ring[c], ring[(c + k) % n], ring[(c + k + 1) % n]];
                let nrm = (t[1] - t[0]).cross(t[2] - t[0]);
                if nrm.length_squared() > 1e-12 {
                    m.poly(b.paint, &t, nrm);
                }
            }
            return;
        }
        let mut c = (self.point(i0, j0) + self.point(i1, j0) + self.point(i0, j1) + self.point(i1, j1)) * 0.25;
        // the middle on the ground itself
        c.z = self.f.height_at(Vec3::new(c.x, 0.0, -c.y)).unwrap_or(c.z);
        for k in 0..ring.len() {
            let t = [c, ring[k], ring[(k + 1) % ring.len()]];
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() > 1e-12 {
                m.poly(b.paint, &t, n);
            }
        }
    }

    /// Two triangles split as the collision splits a cell (corner (i0, j0) to (i1, j1)).
    fn quad(&self, m: &mut ArtMesh, paint: Paint, i0: usize, j0: usize, i1: usize, j1: usize) {
        let (p00, p10, p01, p11) = (self.point(i0, j0), self.point(i1, j0), self.point(i0, j1), self.point(i1, j1));
        for t in [[p00, p10, p11], [p00, p11, p01]] {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() > 1e-12 {
                m.poly(paint, &t, n);
            }
        }
    }
}

/// The ground in chunks.
pub fn build() -> Vec<Chunk> {
    let f = field();
    let paints = cell_paints(&f);
    let ctx = Ctx { f: &f, paints: &paints };
    let (nx, ny) = (f.nx - 1, f.ny - 1);
    // every chunk's runs first, so each run knows where all the others have corners
    let mut chunks = Vec::new();
    for cj in (0..ny).step_by(CHUNK) {
        for ci in (0..nx).step_by(CHUNK) {
            let mut blocks = Vec::new();
            ctx.split(&mut blocks, ci, cj, (ci + CHUNK).min(nx), (cj + CHUNK).min(ny));
            chunks.push((ci / CHUNK, cj / CHUNK, blocks));
        }
    }
    let mut corners = HashSet::new();
    for b in chunks.iter().flat_map(|c| c.2.iter()) {
        corners.extend([(b.i0, b.j0), (b.i1, b.j0), (b.i0, b.j1), (b.i1, b.j1)]);
    }
    chunks
        .into_iter()
        .map(|(i, j, blocks)| {
            let mut mesh = ArtMesh::default();
            for b in &blocks {
                ctx.draw(&mut mesh, b, &corners);
            }
            Chunk { i, j, mesh }
        })
        .collect()
}

/// The river's water: a flat strip over its bed, a little under the gravel bars.
pub fn water(m: &mut ArtMesh) {
    let r = river();
    let hw = RIVER_HW - 0.3;
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        let side = Vec2::new(-(b - a).y, (b - a).x).normalize() * hw;
        // overlap the joints so the bends have no gaps
        let along = (b - a).normalize() * hw;
        let (a, b) = (a - along, b + along);
        let c = [a - side, b - side, b + side, a + side].map(|p| p.extend(WATER_Z));
        m.poly(Paint::Water, &c, Vec3::Z);
    }
}
