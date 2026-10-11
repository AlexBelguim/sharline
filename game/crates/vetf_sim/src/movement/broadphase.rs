//! A uniform grid over the brushes of a large map, so a trace tests only the brushes along its path.
//!
//! Small maps keep the plain linear scan (no index is built). A big outdoor map with thousands of brushes builds
//! the grid once at load ([`super::collision::CollisionWorld::build_index`]). Traces then walk the grid cells under
//! the swept box's centre line in order (a 2D DDA) and stop once a cell starts past the best hit so far. Each brush
//! is registered in every cell its AABB, grown by [`MARGIN`], touches, so any box with horizontal half extents up to
//! `MARGIN` that touches a brush has its centre inside one of that brush's cells. A brush tested twice in one trace
//! gives the same answer, but a per-thread visit stamp skips the repeat work without allocating per trace.

use glam::{Vec2, Vec3};
use std::cell::RefCell;

use super::collision::Brush;

/// Cell edge, metres.
pub const CELL: f32 = 16.0;
/// Each brush is registered in the cells of its AABB grown by this much (metres). Boxes with larger horizontal
/// half extents fall back to the plain scan.
pub const MARGIN: f32 = 1.0;
/// A brush whose grown AABB covers more cells than this goes on the always-tested list instead.
const MAX_CELLS_PER_BRUSH: usize = 400;
/// Swept boxes that cover at most this many cells just test every cell in their AABB.
const SMALL_SWEEP_CELLS: usize = 9;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct BrushGrid {
    /// `brushes.len()` when the grid was built; a world that grew since is scanned linearly.
    pub count: usize,
    /// Bevy (x, z) of the grid's corner.
    origin: Vec2,
    nx: usize,
    nz: usize,
    /// CSR layout: the brushes of cell `c` are `items[starts[c]..starts[c + 1]]`.
    starts: Vec<u32>,
    items: Vec<u32>,
    /// Brushes too big for the grid (a map-wide ceiling clip), tested by every trace.
    big: Vec<u32>,
}

thread_local! {
    /// (generation, stamp per brush): a brush is skipped when its stamp equals the current generation.
    static SEEN: RefCell<(u32, Vec<u32>)> = const { RefCell::new((0, Vec::new())) };
}

impl BrushGrid {
    pub fn build(brushes: &[Brush]) -> Self {
        if brushes.is_empty() {
            return Self::default();
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for b in brushes {
            lo = lo.min(Vec2::new(b.min.x, b.min.z));
            hi = hi.max(Vec2::new(b.max.x, b.max.z));
        }
        let origin = lo - Vec2::splat(MARGIN + CELL);
        let nx = (((hi.x - origin.x + MARGIN) / CELL).ceil() as usize + 1).max(1);
        let nz = (((hi.y - origin.y + MARGIN) / CELL).ceil() as usize + 1).max(1);
        let mut grid = Self { count: brushes.len(), origin, nx, nz, ..Default::default() };
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); nx * nz];
        for (i, b) in brushes.iter().enumerate() {
            let (i0, j0) = grid.cell_of(Vec2::new(b.min.x, b.min.z) - Vec2::splat(MARGIN));
            let (i1, j1) = grid.cell_of(Vec2::new(b.max.x, b.max.z) + Vec2::splat(MARGIN));
            if (i1 - i0 + 1) * (j1 - j0 + 1) > MAX_CELLS_PER_BRUSH {
                grid.big.push(i as u32);
                continue;
            }
            for j in j0..=j1 {
                for c in &mut cells[j * nx + i0..=j * nx + i1] {
                    c.push(i as u32);
                }
            }
        }
        grid.starts.reserve(cells.len() + 1);
        grid.starts.push(0);
        for c in cells {
            grid.items.extend_from_slice(&c);
            grid.starts.push(grid.items.len() as u32);
        }
        grid
    }

    /// Cell indices of a Bevy (x, z) point, clamped to the grid.
    fn cell_of(&self, p: Vec2) -> (usize, usize) {
        let g = (p - self.origin) / CELL;
        (g.x.floor().clamp(0.0, (self.nx - 1) as f32) as usize, g.y.floor().clamp(0.0, (self.nz - 1) as f32) as usize)
    }

    /// Whether this grid can serve a sweep of a box with these half extents.
    pub fn serves(&self, half: Vec3) -> bool {
        half.x.max(half.z) <= MARGIN
    }

    /// Calls `test(brush index, best)` once for every brush that the sweep `start -> end` might touch, in roughly
    /// the order of the path, stopping early once the remaining cells all start past `best()`.
    pub fn visit<T>(
        &self,
        start: Vec3,
        end: Vec3,
        best: &mut T,
        frac: impl Fn(&T) -> f32,
        mut test: impl FnMut(usize, &mut T),
    ) {
        if self.count == 0 {
            return;
        }
        SEEN.with(|seen| {
            let mut seen = seen.borrow_mut();
            let (generation, stamps) = &mut *seen;
            *generation = generation.wrapping_add(1);
            if *generation == 0 {
                stamps.fill(0);
                *generation = 1;
            }
            if stamps.len() < self.count {
                stamps.resize(self.count, 0);
            }
            let g = *generation;
            let mut once = |i: u32, best: &mut T| {
                let slot = &mut stamps[i as usize];
                if *slot != g {
                    *slot = g;
                    test(i as usize, best);
                }
            };
            for &i in &self.big {
                once(i, best);
            }
            let a = (Vec2::new(start.x, start.z) - self.origin) / CELL;
            let b = (Vec2::new(end.x, end.z) - self.origin) / CELL;
            let (lo, hi) = (a.min(b), a.max(b));
            let (i0, j0) = (lo.x.floor() as i64, lo.y.floor() as i64);
            let (i1, j1) = (hi.x.floor() as i64, hi.y.floor() as i64);
            if ((i1 - i0 + 1) * (j1 - j0 + 1)) as usize <= SMALL_SWEEP_CELLS {
                for j in j0.max(0)..=j1.min(self.nz as i64 - 1) {
                    for i in i0.max(0)..=i1.min(self.nx as i64 - 1) {
                        let c = j as usize * self.nx + i as usize;
                        for &item in &self.items[self.starts[c] as usize..self.starts[c + 1] as usize] {
                            once(item, best);
                        }
                    }
                }
                return;
            }
            walk_cells(a, b, self.nx, self.nz, |i, j, t_enter| {
                if t_enter > frac(best) {
                    return false;
                }
                let c = j * self.nx + i;
                for &item in &self.items[self.starts[c] as usize..self.starts[c + 1] as usize] {
                    once(item, best);
                }
                true
            });
        });
    }
}

/// Walks the unit cells of an `nx` x `ny` grid crossed by the segment `a -> b` (grid units), in order, calling
/// `visit(i, j, t)` with the segment parameter `t` (0..1) at which it enters each cell. The part of the segment
/// outside the grid is skipped. Stops when `visit` returns false.
pub(crate) fn walk_cells(a: Vec2, b: Vec2, nx: usize, ny: usize, mut visit: impl FnMut(usize, usize, f32) -> bool) {
    if nx == 0 || ny == 0 {
        return;
    }
    let d = b - a;
    // Clip the segment to the grid rectangle (slab test).
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for (p, dp, max) in [(a.x, d.x, nx as f32), (a.y, d.y, ny as f32)] {
        if dp.abs() < 1e-12 {
            if p < 0.0 || p >= max {
                return;
            }
        } else {
            let (mut ta, mut tb) = ((0.0 - p) / dp, (max - p) / dp);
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
    let p = a + d * t0;
    let mut i = (p.x.floor() as i64).clamp(0, nx as i64 - 1);
    let mut j = (p.y.floor() as i64).clamp(0, ny as i64 - 1);
    let step_i = if d.x > 0.0 { 1 } else { -1 };
    let step_j = if d.y > 0.0 { 1 } else { -1 };
    let next = |c: i64, step: i64, p0: f32, dp: f32| -> f32 {
        if dp.abs() < 1e-12 {
            return f32::INFINITY;
        }
        let edge = if step > 0 { (c + 1) as f32 } else { c as f32 };
        (edge - p0) / dp
    };
    let mut t_max_i = next(i, step_i, a.x, d.x);
    let mut t_max_j = next(j, step_j, a.y, d.y);
    let t_delta_i = if d.x.abs() < 1e-12 { f32::INFINITY } else { 1.0 / d.x.abs() };
    let t_delta_j = if d.y.abs() < 1e-12 { f32::INFINITY } else { 1.0 / d.y.abs() };
    let mut t_enter = t0;
    for _ in 0..(nx + ny + 2) {
        if !visit(i as usize, j as usize, t_enter) {
            return;
        }
        if t_max_i < t_max_j {
            t_enter = t_max_i;
            i += step_i;
            t_max_i += t_delta_i;
        } else {
            t_enter = t_max_j;
            j += step_j;
            t_max_j += t_delta_j;
        }
        if t_enter > t1 || i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
            return;
        }
    }
}
