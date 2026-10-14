//! A coarse walkable grid of an open map for the battle royale's bots (DIRECTION_LOG 40: "if its is easy to make the
//! bots move and a bit smarter"). Landfall Valley is a height field with convex volumes on it, so a grid of a few metres
//! is enough for bots to cross it: fields, roads, woods, bridges, around buildings and walls (not into them).
//!
//! - **Cells** ([`NavGrid::build`]): each cell's ground is the first surface a thin box meets falling from a few
//!   metres over the terrain (so a bridge deck is the ground over the river, and a roof is a cell of its own, cut off
//!   from the ground around it). A cell is walkable when that ground is not too steep, not water, and a standing body
//!   fits over it.
//! - **Links**: two neighbouring cells (eight neighbours) are linked when the climb between them is walkable and a
//!   body-sized box swept from one to the other (lifted over a step) meets nothing: fences, hedges, walls, cars, bales
//!   and the river's clips all cut links.
//! - **Paths** ([`NavGrid::path`]): A* over the links, then the corners a straight walk can skip are pulled out.
//! - **Islands** ([`NavGrid::component`]): cells that reach each other share a number, so a bot only heads for places
//!   it can get to.
//!
//! Built once per map on the host, on worker threads (a few seconds for Landfall Valley at 3 m).

use crate::movement::collision::CollisionWorld;
use crate::royale::circle::Area;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How the grid is built (`battle_royale.ron` `bots.nav`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NavSpec {
    /// A cell's side (m).
    pub cell_m: f32,
    /// The steepest ground a cell may be (degrees).
    pub max_slope_deg: f32,
    /// A step between cells a body walks over on top of the slope (m).
    pub step_m: f32,
    /// The body's half size for the fit and the link sweeps (x, y, z; m).
    pub body_half: [f32; 3],
    /// How high over the terrain the ground probe starts (m): decks under it count, roofs over it are left alone.
    pub probe_m: f32,
}

impl NavSpec {
    pub fn validate(&self) -> Result<(), String> {
        let ok = self.cell_m >= 1.0
            && self.cell_m <= 10.0
            && self.max_slope_deg > 0.0
            && self.max_slope_deg < 70.0
            && self.step_m >= 0.0
            && self.body_half.iter().all(|h| *h > 0.05 && *h < 2.0)
            && self.probe_m > 1.0;
        if ok { Ok(()) } else { Err("bots.nav: cell 1-10 m, a slope in (0, 70), a body and a probe height".into()) }
    }
}

/// The eight neighbours, counter-clockwise from +x: (di, dj).
pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// The grid (see the module doc). Cell (i, j) covers map plane x `min.x + i * cell ..` and z `min.y + j * cell ..`.
#[derive(Debug, Clone, PartialEq)]
pub struct NavGrid {
    pub min: Vec2,
    pub cell: f32,
    pub nx: usize,
    pub ny: usize,
    /// The ground's height per cell (NaN: not walkable).
    ground: Vec<f32>,
    /// Bit k: the link to neighbour `DIRS[k]`.
    links: Vec<u8>,
    /// The island each cell is on (0: none).
    comps: Vec<u32>,
}

impl NavGrid {
    /// The grid over `area` for `world` (`water` says where a ground point is water), on `threads` worker threads.
    pub fn build(
        world: &CollisionWorld,
        area: &Area,
        spec: &NavSpec,
        water: &(dyn Fn(Vec3) -> bool + Sync),
        threads: usize,
    ) -> Self {
        let cell = spec.cell_m;
        let size = area.size();
        let (nx, ny) = (((size.x / cell).ceil() as usize).max(1), ((size.y / cell).ceil() as usize).max(1));
        let min = area.min;
        let half = Vec3::from_array(spec.body_half);
        let max_slope = spec.max_slope_deg.to_radians();
        let threads = threads.clamp(1, 32);
        let rows_per = ny.div_ceil(threads);
        let centre = |i: usize, j: usize| Vec2::new(min.x + (i as f32 + 0.5) * cell, min.y + (j as f32 + 0.5) * cell);
        // 1. The ground of every cell.
        let mut ground = vec![f32::NAN; nx * ny];
        std::thread::scope(|s| {
            for (k, rows) in ground.chunks_mut(rows_per * nx).enumerate() {
                s.spawn(move || {
                    for (r, row) in rows.chunks_mut(nx).enumerate() {
                        let j = k * rows_per + r;
                        for (i, g) in row.iter_mut().enumerate() {
                            *g = ground_at(world, centre(i, j), spec, half, max_slope, water).unwrap_or(f32::NAN);
                        }
                    }
                });
            }
        });
        // 2. The links: the four forward neighbours of each cell, then mirrored.
        let mut forward = vec![0u8; nx * ny];
        let ground_ref = &ground;
        std::thread::scope(|s| {
            for (k, rows) in forward.chunks_mut(rows_per * nx).enumerate() {
                s.spawn(move || {
                    for (r, row) in rows.chunks_mut(nx).enumerate() {
                        let j = k * rows_per + r;
                        for (i, f) in row.iter_mut().enumerate() {
                            let ga = ground_ref[j * nx + i];
                            if ga.is_nan() {
                                continue;
                            }
                            for (d, (di, dj)) in DIRS.iter().enumerate().take(4) {
                                let (bi, bj) = (i as i32 + di, j as i32 + dj);
                                if bi < 0 || bj < 0 || bi >= nx as i32 || bj >= ny as i32 {
                                    continue;
                                }
                                let gb = ground_ref[bj as usize * nx + bi as usize];
                                if gb.is_nan() {
                                    continue;
                                }
                                let a = centre(i, j);
                                let b = centre(bi as usize, bj as usize);
                                if link_clear(world, (a, ga), (b, gb), spec, half, max_slope) {
                                    *f |= 1 << d;
                                }
                            }
                        }
                    }
                });
            }
        });
        let mut links = forward.clone();
        for j in 0..ny {
            for i in 0..nx {
                for (d, (di, dj)) in DIRS.iter().enumerate().take(4) {
                    if forward[j * nx + i] & (1 << d) != 0 {
                        let b = (j as i32 + dj) as usize * nx + (i as i32 + di) as usize;
                        links[b] |= 1 << (d + 4);
                    }
                }
            }
        }
        let mut grid = NavGrid { min, cell, nx, ny, ground, links, comps: vec![0; nx * ny] };
        grid.label_islands();
        grid
    }

    fn label_islands(&mut self) {
        let mut next = 0u32;
        let mut stack = Vec::new();
        for start in 0..self.ground.len() {
            if self.comps[start] != 0 || self.links[start] == 0 {
                continue;
            }
            next += 1;
            self.comps[start] = next;
            stack.push(start);
            while let Some(c) = stack.pop() {
                let around: Vec<usize> = self.neighbours(c).collect();
                for n in around {
                    if self.comps[n] == 0 {
                        self.comps[n] = next;
                        stack.push(n);
                    }
                }
            }
        }
    }

    /// The linked neighbours of cell index `c`.
    fn neighbours(&self, c: usize) -> impl Iterator<Item = usize> + '_ {
        let (i, j) = ((c % self.nx) as i32, (c / self.nx) as i32);
        let l = self.links[c];
        DIRS.iter()
            .enumerate()
            .filter(move |(d, _)| l & (1 << d) != 0)
            .map(move |(_, (di, dj))| (j + dj) as usize * self.nx + (i + di) as usize)
    }

    pub fn len(&self) -> usize {
        self.ground.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ground.is_empty()
    }

    /// The cell index under a map point (x, z), if on the grid.
    pub fn index_of(&self, p: Vec2) -> Option<usize> {
        let g = (p - self.min) / self.cell;
        if g.x < 0.0 || g.y < 0.0 || g.x >= self.nx as f32 || g.y >= self.ny as f32 {
            return None;
        }
        Some(g.y as usize * self.nx + g.x as usize)
    }

    /// A cell's centre on its ground.
    pub fn point(&self, c: usize) -> Vec3 {
        let (i, j) = (c % self.nx, c / self.nx);
        Vec3::new(self.min.x + (i as f32 + 0.5) * self.cell, self.ground[c], self.min.y + (j as f32 + 0.5) * self.cell)
    }

    /// A cell one can walk to and from (walkable, with a link).
    pub fn open(&self, c: usize) -> bool {
        c < self.links.len() && self.links[c] != 0
    }

    /// The island of cell `c` (0: not walkable).
    pub fn component(&self, c: usize) -> u32 {
        self.comps.get(c).copied().unwrap_or(0)
    }

    /// Walkable cells, and how many islands there are.
    pub fn stats(&self) -> (usize, u32) {
        (self.links.iter().filter(|l| **l != 0).count(), self.comps.iter().copied().max().unwrap_or(0))
    }

    /// The open cell nearest to map point `p` within `radius` cells (on island `comp` when given).
    pub fn nearest_open(&self, p: Vec2, radius: usize, comp: Option<u32>) -> Option<usize> {
        self.nearest_open_at(p, None, radius, comp)
    }

    /// [`Self::nearest_open`] whose ground is within 2 m of height `y` when given (a body standing at `y` is on that
    /// cell, not on the wall or roof beside it).
    pub fn nearest_open_at(&self, p: Vec2, y: Option<f32>, radius: usize, comp: Option<u32>) -> Option<usize> {
        let g = (p - self.min) / self.cell;
        let (ci, cj) = (g.x.floor() as i64, g.y.floor() as i64);
        let ok = |c: usize| {
            self.open(c)
                && comp.is_none_or(|k| self.comps[c] == k)
                && y.is_none_or(|y| (self.ground[c] - y).abs() <= 2.0)
        };
        let mut best: Option<(f32, usize)> = None;
        for r in 0..=radius as i64 {
            for j in cj - r..=cj + r {
                for i in ci - r..=ci + r {
                    if (i - ci).abs() != r && (j - cj).abs() != r {
                        continue;
                    }
                    if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.ny as i64 {
                        continue;
                    }
                    let c = j as usize * self.nx + i as usize;
                    if ok(c) {
                        let q = self.point(c);
                        let d = Vec2::new(q.x, q.z).distance_squared(p);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, c));
                        }
                    }
                }
            }
            if best.is_some() {
                return best.map(|(_, c)| c);
            }
        }
        None
    }

    /// The island a body standing at `p` is on (0: none near).
    pub fn island_at(&self, p: Vec3) -> u32 {
        self.nearest_open_at(Vec2::new(p.x, p.z), Some(p.y), 2, None).map_or(0, |c| self.comps[c])
    }

    /// A walk from a body at `from` to map point `to`: the cells' centres on their ground, the first the start's own
    /// cell, with the corners a straight walk skips pulled out; `None` when they are on different islands, off the
    /// grid, or A* gives up after `budget` cells.
    pub fn path(&self, from: Vec3, to: Vec2, budget: usize) -> Option<Vec<Vec3>> {
        let a = self.nearest_open_at(Vec2::new(from.x, from.z), Some(from.y), 3, None)?;
        let b = self.nearest_open(to, 6, Some(self.comps[a]))?;
        let cells = self.astar(a, b, budget)?;
        Some(self.pull(&cells).into_iter().map(|c| self.point(c)).collect())
    }

    fn astar(&self, a: usize, b: usize, budget: usize) -> Option<Vec<usize>> {
        if self.comps[a] != self.comps[b] || self.comps[a] == 0 {
            return None;
        }
        let n = self.ground.len();
        let mut g = vec![f32::INFINITY; n];
        let mut from = vec![usize::MAX; n];
        let mut open = BinaryHeap::new();
        let (bx, by) = ((b % self.nx) as f32, (b / self.nx) as f32);
        let h = |c: usize| {
            let (dx, dy) = (((c % self.nx) as f32 - bx).abs(), ((c / self.nx) as f32 - by).abs());
            dx.max(dy) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dy)
        };
        g[a] = 0.0;
        open.push((Reverse(OrdF32(h(a))), a));
        let mut expanded = 0;
        while let Some((_, c)) = open.pop() {
            if c == b {
                let mut out = vec![b];
                let mut k = b;
                while k != a {
                    k = from[k];
                    out.push(k);
                }
                out.reverse();
                return Some(out);
            }
            expanded += 1;
            if expanded > budget {
                return None;
            }
            let (ci, cj) = (c % self.nx, c / self.nx);
            for nb in self.neighbours(c) {
                let diag = nb % self.nx != ci && nb / self.nx != cj;
                // A climb costs a little more than the flat.
                let climb = (self.ground[nb] - self.ground[c]).abs() / self.cell;
                let step = if diag { std::f32::consts::SQRT_2 } else { 1.0 } + climb * 0.5;
                let cost = g[c] + step;
                if cost < g[nb] {
                    g[nb] = cost;
                    from[nb] = c;
                    open.push((Reverse(OrdF32(cost + h(nb))), nb));
                }
            }
        }
        None
    }

    /// Whether a straight walk from cell `a` to cell `b` stays on linked cells (each step from one cell to the next
    /// along the line is a link).
    pub fn straight(&self, a: usize, b: usize) -> bool {
        let (ax, ay) = ((a % self.nx) as i32, (a / self.nx) as i32);
        let (bx, by) = ((b % self.nx) as i32, (b / self.nx) as i32);
        let steps = (bx - ax).abs().max((by - ay).abs());
        let (mut ci, mut cj) = (ax, ay);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let ni = (ax as f32 + (bx - ax) as f32 * t).round() as i32;
            let nj = (ay as f32 + (by - ay) as f32 * t).round() as i32;
            let (di, dj) = (ni - ci, nj - cj);
            let Some(d) = DIRS.iter().position(|x| *x == (di, dj)) else {
                if (di, dj) == (0, 0) {
                    continue;
                }
                return false;
            };
            if self.links[cj as usize * self.nx + ci as usize] & (1 << d) == 0 {
                return false;
            }
            (ci, cj) = (ni, nj);
        }
        true
    }

    /// The path's cells with the ones a straight walk skips left out (looking up to 24 cells ahead).
    fn pull(&self, cells: &[usize]) -> Vec<usize> {
        let mut out = vec![cells[0]];
        let mut at = 0;
        while at + 1 < cells.len() {
            let mut far = at + 1;
            for k in (at + 2..cells.len().min(at + 25)).rev() {
                if self.straight(cells[at], cells[k]) {
                    far = k;
                    break;
                }
            }
            out.push(cells[far]);
            at = far;
        }
        out
    }
}

/// An f32 that orders (never NaN here).
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrdF32(f32);

impl Eq for OrdF32 {}

impl PartialOrd for OrdF32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrdF32 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// The walkable ground of the cell at map point `p`, if any.
fn ground_at(
    world: &CollisionWorld,
    p: Vec2,
    spec: &NavSpec,
    half: Vec3,
    max_slope: f32,
    water: &(dyn Fn(Vec3) -> bool + Sync),
) -> Option<f32> {
    let terrain = world.terrain.as_ref()?;
    let probe = Vec3::new(p.x, 0.0, p.y);
    let base = terrain.height_at(probe);
    let top = base.map_or(terrain.height_range().1 + spec.probe_m, |h| h + spec.probe_m);
    let bottom = base.map_or(terrain.floor(), |h| h - 1.0);
    let thin = Vec3::new(0.2, 0.05, 0.2);
    let from = Vec3::new(p.x, top, p.y);
    let to = Vec3::new(p.x, bottom, p.y);
    let t = world.trace_box(from, to, thin);
    if !t.hit() || t.start_solid || t.normal.y < max_slope.cos() {
        return None;
    }
    let y = t.end.y - thin.y;
    let g = Vec3::new(p.x, y, p.y);
    // Water is the ground itself in the river; a deck over it is dry.
    if water(g) && base.is_none_or(|h| y < h + 0.5) {
        return None;
    }
    // A body stands there.
    world.box_free(g + Vec3::Y * (half.y + spec.step_m + 0.02), half).then_some(y)
}

/// Whether a body walks from `a` to `b` (map points with their ground heights): a climb the slope allows, and a box
/// swept between them (lifted over a step) meets nothing.
fn link_clear(
    world: &CollisionWorld,
    a: (Vec2, f32),
    b: (Vec2, f32),
    spec: &NavSpec,
    half: Vec3,
    max_slope: f32,
) -> bool {
    let run = a.0.distance(b.0);
    if (a.1 - b.1).abs() > spec.step_m + run * max_slope.tan() {
        return false;
    }
    let lift = half.y + spec.step_m + 0.02;
    let from = Vec3::new(a.0.x, a.1 + lift, a.0.y);
    let to = Vec3::new(b.0.x, b.1 + lift, b.0.y);
    let t = world.trace_box(from, to, half);
    !t.hit() && !t.start_solid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::{Brush, BrushKind, Heightfield, TerrainRef};
    use std::sync::Arc;

    fn spec() -> NavSpec {
        NavSpec { cell_m: 2.0, max_slope_deg: 40.0, step_m: 0.35, body_half: [0.3, 0.85, 0.3], probe_m: 6.0 }
    }

    /// A 120 x 120 m flat map with a wall across it (a gap at one end), a pond and a hill too steep to climb.
    fn world() -> CollisionWorld {
        let n = 121;
        let heights: Vec<f32> = (0..n * n)
            .map(|k| {
                let (x, y) = ((k % n) as f32, (k / n) as f32);
                // A steep mound around design (95, 95): 3 m up per metre.
                let d = ((x - 95.0).powi(2) + (y - 95.0).powi(2)).sqrt();
                (6.0 - d).max(0.0) * 3.0
            })
            .collect();
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, heights, |_| false).unwrap();
        let mut w = CollisionWorld::default();
        w.terrain = Some(TerrainRef(Arc::new(hf)));
        // A wall along Bevy x = 60, from z -120 to -12 (a 12 m gap at the north end, z -12..0).
        w.push(Brush::cuboid(Vec3::new(59.5, -1.0, -120.0), Vec3::new(60.5, 4.0, -12.0), BrushKind::Solid));
        w.build_index();
        w
    }

    fn area() -> Area {
        Area::new(Vec2::new(0.0, -120.0), Vec2::new(120.0, 0.0))
    }

    fn pond(p: Vec3) -> bool {
        p.x < 20.0 && p.z < -100.0
    }

    #[test]
    fn the_grid_finds_ground_walls_water_and_steep_ground() {
        let w = world();
        let g = NavGrid::build(&w, &area(), &spec(), &pond, 4);
        let at = |x: f32, z: f32| g.index_of(Vec2::new(x, z)).unwrap();
        assert!(g.open(at(30.0, -60.0)), "flat open ground");
        assert!(!g.open(at(10.0, -110.0)), "the pond");
        assert!(!g.open(at(95.0, -95.0)), "the steep mound's flank");
        assert!(!g.straight(at(58.0, -60.0), at(62.0, -60.0)), "no way straight through the wall");
        assert!(g.straight(at(58.0, -5.0), at(62.0, -5.0)), "through the gap");
        assert_eq!(g.component(at(30.0, -60.0)), g.component(at(90.0, -60.0)), "one island: round by the gap");
        assert_eq!(
            g.island_at(Vec3::new(58.0, 0.0, -60.0)),
            g.component(at(30.0, -60.0)),
            "beside the wall: the ground's"
        );
        let (walkable, islands) = g.stats();
        assert!(walkable > 2500, "{walkable}");
        assert!(islands >= 1);
        // Built the same on one thread as on many.
        let one = NavGrid::build(&w, &area(), &spec(), &pond, 1);
        assert!(g.links == one.links && g.comps == one.comps, "the same on one thread");
        assert!(g.ground.iter().zip(&one.ground).all(|(a, b)| a.to_bits() == b.to_bits()));
    }

    /// A path from one side of the wall to the other goes round by the gap, never through the wall or the pond, and
    /// every straight leg of it is walkable.
    #[test]
    fn paths_go_round_walls() {
        let w = world();
        let g = NavGrid::build(&w, &area(), &spec(), &pond, 4);
        let (from, to) = (Vec3::new(30.0, 0.0, -100.0), Vec2::new(90.0, -100.0));
        let path = g.path(from, to, 100_000).expect("a way round");
        assert!(path.len() >= 3, "a corner at least: {path:?}");
        assert!(path.iter().any(|p| p.z > -14.0), "through the gap at the north end: {path:?}");
        assert!(path.first().unwrap().distance(Vec3::new(30.0, 0.0, -100.0)) < 3.0);
        assert!(path.last().unwrap().distance(Vec3::new(90.0, 0.0, -100.0)) < 3.0);
        for leg in path.windows(2) {
            let (a, b) = (
                g.index_of(Vec2::new(leg[0].x, leg[0].z)).unwrap(),
                g.index_of(Vec2::new(leg[1].x, leg[1].z)).unwrap(),
            );
            assert!(g.straight(a, b), "{leg:?}");
            for k in 0..=20 {
                let p = leg[0].lerp(leg[1], k as f32 / 20.0);
                assert!((p.x - 60.0).abs() > 0.5 || p.z > -12.5, "through the wall at {p}");
            }
        }
        // Along open ground: a straight line, two points.
        let straight = g.path(Vec3::new(10.0, 0.0, -50.0), Vec2::new(40.0, -40.0), 100_000).unwrap();
        assert_eq!(straight.len(), 2, "{straight:?}");
        // Into the pond: to the nearest open cell by it.
        let wet = g.path(Vec3::new(30.0, 0.0, -60.0), Vec2::new(10.0, -110.0), 100_000).unwrap();
        assert!(!pond(*wet.last().unwrap()));
        // Too small a budget: no path.
        assert!(g.path(from, to, 5).is_none());
    }
}
