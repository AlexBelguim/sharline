//! RIMEWELL's ground, drawn from the same samples as the collision's height field
//! (`vetf_sim::maps::new_maps::rimewell::ground`), in 64 m chunks.
//!
//! Most of the shelf is a gentle swell and the pads and the sea ice are flat, so a 2 m quad everywhere would be most
//! of the triangle budget for nothing. Each chunk is a quadtree: a block is drawn whole when every sample in it lies
//! within [`TOLERANCE`] of the block's two triangles and every cell in it is the same surface; otherwise it splits,
//! down to the collision's own 2 m cells (split south-west to north-east, as the collision's are). A block's edges
//! carry every vertex its finer neighbours put there (it is drawn as a fan round its middle sample), so no T-junction
//! leaves a crack.

use super::{Tone, paint_for};
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_sim::maps::new_maps::rimewell::ground as g;

/// Cells along a chunk's side (64 m).
pub const CHUNK_CELLS: usize = 32;
/// The most triangles one chunk may hold (the steepest: the knoll, the cliff, the crevasses).
pub const CHUNK_BUDGET: usize = 4_200;
/// How far (m) a merged block may stray from the samples it covers.
pub const TOLERANCE: f32 = 0.04;

/// One chunk of the ground: its index (east, north) and mesh.
pub struct Chunk {
    pub i: usize,
    pub j: usize,
    pub mesh: ArtMesh,
}

struct Grid {
    h: Vec<f32>,
    tone: Vec<Tone>,
    /// Which samples are a corner of some drawn block.
    corner: Vec<bool>,
}

const NX: usize = g::NX;
const NY: usize = g::NY;
const CX: usize = NX - 1;
const CY: usize = NY - 1;

fn at(i: usize, j: usize) -> (f32, f32) {
    (g::ORIGIN[0] + i as f32 * g::CELL, g::ORIGIN[1] + j as f32 * g::CELL)
}

impl Grid {
    fn h(&self, i: usize, j: usize) -> f32 {
        self.h[j * NX + i]
    }

    fn p(&self, i: usize, j: usize) -> Vec3 {
        let (x, y) = at(i, j);
        Vec3::new(x, y, self.h(i, j))
    }

    /// The height of the block's two triangles (split south-west to north-east) at sample `(i, j)` inside it.
    fn flat(&self, i0: usize, j0: usize, s: usize, i: usize, j: usize) -> f32 {
        let (u, v) = ((i - i0) as f32 / s as f32, (j - j0) as f32 / s as f32);
        let (h00, h10, h01, h11) = (self.h(i0, j0), self.h(i0 + s, j0), self.h(i0, j0 + s), self.h(i0 + s, j0 + s));
        if u >= v { h00 + (h10 - h00) * u + (h11 - h10) * v } else { h00 + (h11 - h01) * u + (h01 - h00) * v }
    }

    fn whole(&self, i0: usize, j0: usize, s: usize) -> bool {
        if s == 1 {
            return true;
        }
        let t = self.tone[j0 * CX + i0];
        for j in j0..j0 + s {
            for i in i0..i0 + s {
                if self.tone[j * CX + i] != t {
                    return false;
                }
            }
        }
        for j in j0..=j0 + s {
            for i in i0..=i0 + s {
                if (self.h(i, j) - self.flat(i0, j0, s, i, j)).abs() > TOLERANCE {
                    return false;
                }
            }
        }
        true
    }

    fn split(&self, i0: usize, j0: usize, s: usize, out: &mut Vec<(usize, usize, usize)>) {
        if i0 >= CX || j0 >= CY {
            return;
        }
        if i0 + s <= CX && j0 + s <= CY && self.whole(i0, j0, s) {
            out.push((i0, j0, s));
            return;
        }
        let h = s / 2;
        for (di, dj) in [(0, 0), (h, 0), (0, h), (h, h)] {
            self.split(i0 + di, j0 + dj, h, out);
        }
    }
}

/// What a 2 m cell is, from its middle and its slope.
fn cell_tone(x: f32, y: f32, h: [f32; 4]) -> Tone {
    let [h00, h10, h01, h11] = h;
    let dx = ((h10 - h00) + (h11 - h01)) / (2.0 * g::CELL);
    let dy = ((h01 - h00) + (h11 - h10)) / (2.0 * g::CELL);
    let slope = dx.hypot(dy).atan().to_degrees();
    let cy = g::cliff_y(x);
    if slope > 50.0 && (y - cy).abs() < 4.0 {
        return Tone::IceFace;
    }
    match g::surface(x, y, slope) {
        g::Surface::Snow => Tone::Snow,
        g::Surface::Packed => Tone::Packed,
        g::Surface::Rock => Tone::Rock,
        g::Surface::SeaIce => Tone::SeaIce,
        g::Surface::BlueIce if y > cy && slope > 40.0 => Tone::IceFace,
        g::Surface::BlueIce => Tone::BlueIce,
        g::Surface::Brine => Tone::Brine,
        g::Surface::Throat if h.iter().copied().fold(f32::INFINITY, f32::min) < g::CREVASSE_FLOOR + 2.0 => {
            Tone::ThroatDeep
        }
        g::Surface::Throat => Tone::Throat,
    }
}

/// The ground in chunks.
pub fn build() -> Vec<Chunk> {
    let mut h = Vec::with_capacity(NX * NY);
    for j in 0..NY {
        for i in 0..NX {
            let (x, y) = at(i, j);
            h.push(g::height(x, y));
        }
    }
    let mut grid = Grid { h, tone: Vec::with_capacity(CX * CY), corner: vec![false; NX * NY] };
    for j in 0..CY {
        for i in 0..CX {
            let (x, y) = at(i, j);
            let c = [grid.h(i, j), grid.h(i + 1, j), grid.h(i, j + 1), grid.h(i + 1, j + 1)];
            grid.tone.push(cell_tone(x + g::CELL / 2.0, y + g::CELL / 2.0, c));
        }
    }
    let (nci, ncj) = (CX.div_ceil(CHUNK_CELLS), CY.div_ceil(CHUNK_CELLS));
    let mut blocks: Vec<Vec<(usize, usize, usize)>> = Vec::new();
    for cj in 0..ncj {
        for ci in 0..nci {
            let mut out = Vec::new();
            grid.split(ci * CHUNK_CELLS, cj * CHUNK_CELLS, CHUNK_CELLS, &mut out);
            for &(i0, j0, s) in &out {
                for (i, j) in [(i0, j0), (i0 + s, j0), (i0, j0 + s), (i0 + s, j0 + s)] {
                    grid.corner[j * NX + i] = true;
                }
            }
            blocks.push(out);
        }
    }
    let mut chunks = Vec::new();
    for cj in 0..ncj {
        for ci in 0..nci {
            let mut mesh = ArtMesh::default();
            for &(i0, j0, s) in &blocks[cj * nci + ci] {
                draw_block(&grid, &mut mesh, i0, j0, s);
            }
            chunks.push(Chunk { i: ci, j: cj, mesh });
        }
    }
    chunks
}

fn tri(m: &mut ArtMesh, tone: Tone, a: Vec3, b: Vec3, c: Vec3) {
    let n = (b - a).cross(c - a);
    let n = if n.z < 0.0 { -n } else { n };
    m.poly(paint_for(tone), &[a, b, c], n);
}

fn draw_block(grid: &Grid, m: &mut ArtMesh, i0: usize, j0: usize, s: usize) {
    let tone = grid.tone[j0 * CX + i0];
    // its boundary, counter-clockwise from the south-west corner, with every corner a neighbour put on it
    let mut ring: Vec<(usize, usize)> = Vec::new();
    let marked = |i: usize, j: usize| grid.corner[j * NX + i];
    for i in i0..i0 + s {
        if i == i0 || marked(i, j0) {
            ring.push((i, j0));
        }
    }
    for j in j0..j0 + s {
        if j == j0 || marked(i0 + s, j) {
            ring.push((i0 + s, j));
        }
    }
    for i in (i0 + 1..=i0 + s).rev() {
        if i == i0 + s || marked(i, j0 + s) {
            ring.push((i, j0 + s));
        }
    }
    for j in (j0 + 1..=j0 + s).rev() {
        if j == j0 + s || marked(i0, j) {
            ring.push((i0, j));
        }
    }
    let (p00, p10, p01, p11) = (grid.p(i0, j0), grid.p(i0 + s, j0), grid.p(i0, j0 + s), grid.p(i0 + s, j0 + s));
    if ring.len() == 4 {
        tri(m, tone, p00, p10, p11);
        tri(m, tone, p00, p11, p01);
        return;
    }
    let c = grid.p(i0 + s / 2, j0 + s / 2);
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        tri(m, tone, c, grid.p(a.0, a.1), grid.p(b.0, b.1));
    }
}
