//! RIMEWELL's ground, drawn from the same samples as the collision's height field
//! (`vetf_map_rimewell::ground`), in 64 m chunks.
//!
//! Most of the shelf is a gentle swell and the pads and the sea ice are flat, so a 2 m quad everywhere would be most
//! of the triangle budget for nothing. Each chunk is a quadtree: a block is drawn whole when every sample in it lies
//! within [`TOLERANCE`] of the block's two triangles and every cell in it is the same surface; otherwise it splits,
//! down to the collision's own 2 m cells (split south-west to north-east, as the collision's are). A block's edges
//! carry every vertex its finer neighbours put there (it is drawn as a fan round its middle sample), so no T-junction
//! leaves a crack.
//!
//! The Radar Knoll's steep cone and the cut of its road are drawn finer ([`FINE`] quads a cell side) from the ground's
//! own function, each small quad split along the diagonal that follows the true surface and toned by its own slope:
//! the 2 m grid had drawn the road's cut walls and the cone's rock edge as saw teeth. Where a fine cell meets a coarse
//! one their shared edge stays the 2 m grid's straight line (no cracks). The collision keeps the 2 m grid: on the
//! cone (52 degrees, too steep to stand on) and the cut walls the art can stand up to a metre or so off it; the road's
//! bed and the top are level, so where anyone stands the art is the collision.

use super::{Tone, paint_for};
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_map_rimewell::ground as g;

/// Cells along a chunk's side (64 m).
pub const CHUNK_CELLS: usize = 32;
/// The most triangles one chunk may hold (the steepest: the knoll's finer cone and road bank, the cliff, the
/// crevasses). One chunk of 208; the whole ground stays near half MAP.md's 180k.
#[cfg_attr(not(test), allow(dead_code))]
pub const CHUNK_BUDGET: usize = 16_000;
/// Fine quads along a fine cell's side (the knoll's cone: 0.5 m).
pub const FINE: usize = 4;
/// The knoll's cells drawn finer: within this of its middle (the cone, the road's cut and the road's outer bank where
/// it leaves the foot, a metre out, not the gentle foot beyond).
pub const FINE_R: f32 = g::KNOLL_FOOT_R + 1.0 + g::ROAD_HALF + g::ROAD_BANK + 2.0;
/// Within this of the knoll's middle every not-level cell beside a steep one is drawn finer (the cone and the cut).
pub const FINE_CONE_R: f32 = g::KNOLL_FOOT_R + 4.0;
/// Past [`FINE_CONE_R`] a cell is drawn finer only beside one that drops more than this (m) across it: the road's bank.
pub const BANK_SPAN: f32 = 1.0;
/// How far (m) a merged block may stray from the samples it covers.
pub const TOLERANCE: f32 = 0.04;

/// One chunk of the ground: its index (east, north) and mesh.
pub struct Chunk {
    pub i: usize,
    pub j: usize,
    pub mesh: ArtMesh,
}

pub struct Grid {
    h: Vec<f32>,
    tone: Vec<Tone>,
    /// Which cells are drawn finer.
    fine: Vec<bool>,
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

    fn fine(&self, i: usize, j: usize) -> bool {
        i < CX && j < CY && self.fine[j * CX + i]
    }

    fn whole(&self, i0: usize, j0: usize, s: usize) -> bool {
        if s == 1 {
            return true;
        }
        for j in j0..j0 + s {
            for i in i0..i0 + s {
                if self.fine(i, j) {
                    return false;
                }
            }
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

/// What a cell `size` metres square is, from its middle and its slope.
fn cell_tone(x: f32, y: f32, h: [f32; 4], size: f32) -> Tone {
    let [h00, h10, h01, h11] = h;
    let dx = ((h10 - h00) + (h11 - h01)) / (2.0 * size);
    let dy = ((h01 - h00) + (h11 - h10)) / (2.0 * size);
    let slope = dx.hypot(dy).atan().to_degrees();
    let cy = g::cliff_y(x);
    if slope > 50.0 && (y - cy).abs() < 4.0 {
        return Tone::IceFace;
    }
    match g::surface(x, y, slope) {
        g::Surface::Snow => Tone::Snow,
        // the traverse road and the blue ice are drawn smooth over plain snow (`surface`): their 2 m cells would be stairs
        g::Surface::Packed
            if g::off_road(&vetf_map_rimewell::data::Data::shared().terrain, x, y) <= 0.5 && !on_pad(x, y) =>
        {
            Tone::Snow
        }
        g::Surface::BlueIce if y <= cy => Tone::Snow,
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

/// Whether `(x, y)` is on one of the pads (drawn packed, square, as laid).
fn on_pad(x: f32, y: f32) -> bool {
    g::PADS.iter().any(|&((x0, y0, x1, y1), _, _)| x >= x0 && x <= x1 && y >= y0 && y <= y1)
}

/// The ground's samples, its cells' tones and which cells are drawn finer.
pub fn grid() -> Grid {
    let mut h = Vec::with_capacity(NX * NY);
    for j in 0..NY {
        for i in 0..NX {
            let (x, y) = at(i, j);
            h.push(g::height(x, y));
        }
    }
    let mut grid =
        Grid { h, tone: Vec::with_capacity(CX * CY), fine: vec![false; CX * CY], corner: vec![false; NX * NY] };
    for j in 0..CY {
        for i in 0..CX {
            let (x, y) = at(i, j);
            let c = [grid.h(i, j), grid.h(i + 1, j), grid.h(i, j + 1), grid.h(i + 1, j + 1)];
            grid.tone.push(cell_tone(x + g::CELL / 2.0, y + g::CELL / 2.0, c, g::CELL));
        }
    }
    // the knoll's cone and road cut: every cell there that is not level, and its not-level neighbours
    let span = |i: usize, j: usize| {
        let c = [grid.h(i, j), grid.h(i + 1, j), grid.h(i, j + 1), grid.h(i + 1, j + 1)];
        c.iter().copied().fold(f32::NEG_INFINITY, f32::max) - c.iter().copied().fold(f32::INFINITY, f32::min)
    };
    let radius = |i: usize, j: usize| {
        let (x, y) = at(i, j);
        (x + g::CELL / 2.0 - g::KNOLL.0).hypot(y + g::CELL / 2.0 - g::KNOLL.1)
    };
    // past the cone's own ring only the road's outer bank (a metre and more across a cell) is drawn finer, not the
    // gentle foot round it (that would cost the chunk its budget)
    let bank_only = |i: usize, j: usize| radius(i, j) > FINE_CONE_R;
    let mut steep = vec![false; CX * CY];
    let mut bank = vec![false; CX * CY];
    for j in 0..CY {
        for i in 0..CX {
            let near = radius(i, j) <= FINE_R;
            steep[j * CX + i] = near && span(i, j) > 0.3;
            bank[j * CX + i] = near && span(i, j) > BANK_SPAN;
        }
    }
    let mut fine = Vec::with_capacity(CX * CY);
    for j in 0..CY {
        for i in 0..CX {
            let by = if bank_only(i, j) { &bank } else { &steep };
            let beside = (j.saturating_sub(1)..=(j + 1).min(CY - 1))
                .any(|b| (i.saturating_sub(1)..=(i + 1).min(CX - 1)).any(|a| by[b * CX + a]));
            fine.push(radius(i, j) <= FINE_R && span(i, j) > 0.02 && beside);
        }
    }
    grid.fine = fine;
    grid
}

/// The ground in chunks.
pub fn build() -> Vec<Chunk> {
    let mut grid = grid();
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

/// A fine cell's points, `FINE + 1` a side (south to north rows of west to east): inside and on edges shared with
/// another fine cell from the ground's function, on an edge shared with a coarse cell on the 2 m grid's straight line.
fn fine_points(grid: &Grid, i: usize, j: usize) -> Vec<Vec3> {
    let (x0, y0) = at(i, j);
    let step = g::CELL / FINE as f32;
    let (h00, h10, h01, h11) = (grid.h(i, j), grid.h(i + 1, j), grid.h(i, j + 1), grid.h(i + 1, j + 1));
    let west = i > 0 && grid.fine(i - 1, j);
    let east = grid.fine(i + 1, j);
    let south = j > 0 && grid.fine(i, j - 1);
    let north = grid.fine(i, j + 1);
    let mut pts = Vec::with_capacity((FINE + 1) * (FINE + 1));
    for b in 0..=FINE {
        for a in 0..=FINE {
            let (u, v) = (a as f32 / FINE as f32, b as f32 / FINE as f32);
            let (x, y) = (x0 + a as f32 * step, y0 + b as f32 * step);
            let z = if (a == 0 || a == FINE) && (b == 0 || b == FINE) {
                grid.h(i + a / FINE, j + b / FINE)
            } else if b == 0 && !south {
                h00 + (h10 - h00) * u
            } else if b == FINE && !north {
                h01 + (h11 - h01) * u
            } else if a == 0 && !west {
                h00 + (h01 - h00) * v
            } else if a == FINE && !east {
                h10 + (h11 - h10) * v
            } else {
                g::height(x, y)
            };
            pts.push(Vec3::new(x, y, z));
        }
    }
    pts
}

/// One fine quad (`a`, `b` from the cell's south-west): its corners (sw, se, nw, ne) and whether it splits along the
/// south-west to north-east diagonal (the one nearer the true surface at its middle).
fn fine_quad(pts: &[Vec3], a: usize, b: usize) -> ([Vec3; 4], bool) {
    let n = FINE + 1;
    let q = [pts[b * n + a], pts[b * n + a + 1], pts[(b + 1) * n + a], pts[(b + 1) * n + a + 1]];
    let mid = (q[0] + q[3]) / 2.0;
    let t = g::height(mid.x, mid.y);
    let sw_ne = ((q[0].z + q[3].z) / 2.0 - t).abs() <= ((q[1].z + q[2].z) / 2.0 - t).abs();
    (q, sw_ne)
}

fn fine_cell(grid: &Grid, m: &mut ArtMesh, i: usize, j: usize) {
    let pts = fine_points(grid, i, j);
    let step = g::CELL / FINE as f32;
    for b in 0..FINE {
        for a in 0..FINE {
            let ([q00, q10, q01, q11], sw_ne) = fine_quad(&pts, a, b);
            let mid = (q00 + q11) / 2.0;
            let tone = cell_tone(mid.x, mid.y, [q00.z, q10.z, q01.z, q11.z], step);
            if sw_ne {
                tri(m, tone, q00, q10, q11);
                tri(m, tone, q00, q11, q01);
            } else {
                tri(m, tone, q00, q10, q01);
                tri(m, tone, q10, q11, q01);
            }
        }
    }
}

/// The drawn ground's height at `(x, y)` where it is drawn finer (`None` elsewhere): the tests' view of the art.
#[cfg_attr(not(test), allow(dead_code))]
pub fn art_height(grid: &Grid, x: f32, y: f32) -> Option<f32> {
    let (fx, fy) = ((x - g::ORIGIN[0]) / g::CELL, (y - g::ORIGIN[1]) / g::CELL);
    let (i, j) = (fx.floor() as usize, fy.floor() as usize);
    if !grid.fine(i, j) {
        return None;
    }
    let pts = fine_points(grid, i, j);
    let (u, v) = ((fx - i as f32) * FINE as f32, (fy - j as f32) * FINE as f32);
    let (a, b) = ((u.floor() as usize).min(FINE - 1), (v.floor() as usize).min(FINE - 1));
    let ([q00, q10, q01, q11], sw_ne) = fine_quad(&pts, a, b);
    let (s, t) = (u - a as f32, v - b as f32);
    Some(if sw_ne {
        if s >= t {
            q00.z + (q10.z - q00.z) * s + (q11.z - q10.z) * t
        } else {
            q00.z + (q11.z - q01.z) * s + (q01.z - q00.z) * t
        }
    } else if s + t <= 1.0 {
        q00.z + (q10.z - q00.z) * s + (q01.z - q00.z) * t
    } else {
        q11.z + (q01.z - q11.z) * (1.0 - s) + (q10.z - q11.z) * (1.0 - t)
    })
}

fn draw_block(grid: &Grid, m: &mut ArtMesh, i0: usize, j0: usize, s: usize) {
    if s == 1 && grid.fine(i0, j0) {
        fine_cell(grid, m, i0, j0);
        return;
    }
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
