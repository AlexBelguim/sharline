//! The walk grid (design/systems/AI_REWORK.md section 3): where a bot can walk on any map, found with the same
//! `CollisionWorld` sweeps the movement code uses. The battle royale's grid (`royale::nav`) needs a terrain height
//! field, so the code-first maps had nothing to walk on and bots stood on their spawns (AI_REWORK 1.1).
//!
//! - **Flood fill from seeds** ([`WalkGrid::build`]): from every seed (the map's spawns) the builder steps to the eight
//!   neighbours of a cell. A step is a link when there is ground under the far end within a step up or a short drop,
//!   a standing body fits there, and a body swept across (lifted over a step) meets nothing. Only ground that can be
//!   reached becomes a cell.
//! - **Layers**: a column holds every cell found in it, at different heights (a floor under a mezzanine).
//! - **Paths** ([`WalkGrid::path`]): A* over the links with a cell budget, corners a straight walk skips pulled out.
//! - **Cover** ([`WalkGrid::find_cover`]): cells by a wall (a missing link) near the asker, nearest by walking distance
//!   first, that a threat cannot see; with the cell beside it to peek from.
//!
//! Engine-free; a build is a pure function of the world and the seeds.

use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::Mutex;

/// `bots.ron` `nav`: how the walk grid is built and searched.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NavSpec {
    /// A cell's side (m).
    pub cell_m: f32,
    /// The body that must fit and pass: half extents (x, y, z; m).
    pub body_half: (f32, f32, f32),
    /// The step a body walks up (m), the steepest slope (degrees) and the drop it walks off (m).
    pub step_up_m: f32,
    pub max_slope_deg: f32,
    pub max_drop_m: f32,
    /// The fill stops at this many cells, and goes no further than this from the nearest seed (m; 0: no limit).
    pub max_cells: u32,
    pub max_reach_m: f32,
    /// Most cells one path search may open.
    pub path_budget: u32,
}

impl NavSpec {
    pub fn validate(&self) -> Result<(), String> {
        let (hx, hy, hz) = self.body_half;
        let ok = (0.25..=4.0).contains(&self.cell_m)
            && [hx, hy, hz].iter().all(|h| h.is_finite() && *h > 0.05 && *h < 2.0)
            && self.step_up_m >= 0.0
            && self.step_up_m < hy
            && self.max_slope_deg > 0.0
            && self.max_slope_deg < 70.0
            && self.max_drop_m >= 0.0
            && self.max_cells >= 100
            && self.max_reach_m >= 0.0
            && self.path_budget >= 100;
        if ok {
            Ok(())
        } else {
            Err("nav: cell 0.25-4 m, a body, a step under its half height, a slope in (0, 70)".into())
        }
    }

    fn half(&self) -> Vec3 {
        Vec3::new(self.body_half.0, self.body_half.1, self.body_half.2)
    }
}

/// The eight neighbours, counter-clockwise from +x: (di, dj).
pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
const NONE: u32 = u32::MAX;
/// Two grounds in one column closer than this are the same cell (m).
const SAME_LAYER_M: f32 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
    i: i32,
    j: i32,
    pos: Vec3,
    /// The cell each of [`DIRS`] leads to ([`NONE`]: no link).
    links: [u32; 8],
}

/// A spot to fight from: out of a threat's sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverSpot {
    /// Where to stand (feet).
    pub pos: Vec3,
    /// It hides a crouched body only.
    pub low: bool,
    /// The cell beside it from which the threat's spot shows (feet), if there is one.
    pub peek: Option<Vec3>,
    /// How far the walk there is (m).
    pub walk_m: f32,
}

/// What a cover search needs.
#[derive(Debug, Clone, Copy)]
pub struct CoverQuery<'a> {
    /// The asker's feet.
    pub from: Vec3,
    /// Where the threat's eyes are believed to be.
    pub threat: Vec3,
    /// Cover no further than this walk (m).
    pub radius_m: f32,
    /// Most sight rays to spend.
    pub max_rays: u32,
    /// A standing and a crouched body's chest over its feet (m).
    pub stand_h: f32,
    pub crouch_h: f32,
    /// Spots within `apart_m` of these are taken (squadmates' covers).
    pub taken: &'a [Vec3],
    pub apart_m: f32,
    /// Cover closer to the threat than this is no cover (m).
    pub min_threat_m: f32,
    /// A spot counts as hidden when the threat sees it neither there nor this far to either side (m): a body is
    /// wider than a point, and nobody stops on the exact spot.
    pub margin_m: f32,
    /// The peek (the nearest cell the threat's spot shows from) is looked for within this many metres of the spot.
    pub peek_m: f32,
}

#[derive(Debug, Default)]
struct Scratch {
    stamp: Vec<u32>,
    g: Vec<f32>,
    from: Vec<u32>,
    generation: u32,
}

impl Scratch {
    fn begin(&mut self, n: usize) {
        if self.stamp.len() != n {
            self.stamp = vec![0; n];
            self.g = vec![0.0; n];
            self.from = vec![NONE; n];
            self.generation = 0;
        }
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.generation = 1;
        }
    }

    fn seen(&self, c: u32) -> bool {
        self.stamp[c as usize] == self.generation
    }

    fn set(&mut self, c: u32, g: f32, from: u32) {
        self.stamp[c as usize] = self.generation;
        self.g[c as usize] = g;
        self.from[c as usize] = from;
    }
}

/// The walk grid of one map.
#[derive(Debug)]
pub struct WalkGrid {
    pub cell: f32,
    cells: Vec<Cell>,
    columns: HashMap<(i32, i32), Vec<u32>>,
    budget: usize,
    scratch: Mutex<Scratch>,
}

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

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// The lifted body box for sweeps and fits: `half` shortened by half the step, so its bottom rides one step over the
/// feet. Returns (half extents, the centre's height over the feet).
fn lifted(half: Vec3, step: f32) -> (Vec3, f32) {
    let h = Vec3::new(half.x, (half.y - step * 0.5).max(0.1), half.z);
    (h, step + h.y + 0.02)
}

/// The ground a body stands on in the column at `xz`, looking from `top` down to `bottom`: the first surface a thin
/// box meets, when it is not too steep and a body fits on it.
fn stand_at(world: &CollisionWorld, spec: &NavSpec, xz: Vec2, top: f32, bottom: f32) -> Option<f32> {
    let thin = Vec3::new(0.12, 0.02, 0.12);
    let from = Vec3::new(xz.x, top + thin.y, xz.y);
    let to = Vec3::new(xz.x, bottom, xz.y);
    let t = world.trace_box(from, to, thin);
    if !t.hit() || t.start_solid || !t.walkable || t.normal.y < spec.max_slope_deg.to_radians().cos() {
        return None;
    }
    let y = t.end.y - thin.y;
    let (h, up) = lifted(spec.half(), spec.step_up_m);
    world.box_free(Vec3::new(xz.x, y + up, xz.y), h).then_some(y)
}

/// The ground a body reaches walking from the cell at `a` into the column at `xz`, if it can: ground within a step (or
/// the slope's climb) up and `max_drop_m` down, room to stand, and a clear sweep across.
fn step_to(world: &CollisionWorld, spec: &NavSpec, a: Vec3, xz: Vec2) -> Option<f32> {
    let run = flat(a).distance(xz);
    let climb = spec.step_up_m + run * spec.max_slope_deg.to_radians().tan();
    let y = stand_at(world, spec, xz, a.y + climb, a.y - spec.max_drop_m - 0.05)?;
    let half = spec.half();
    // A narrower box for the sweep: the body fits at both ends, and stair edges do not catch its front.
    let narrow = Vec3::new(half.x * 0.6, half.y, half.z * 0.6);
    let (h, up) = lifted(narrow, spec.step_up_m);
    let from = a + Vec3::Y * up;
    let to = Vec3::new(xz.x, y + up, xz.y);
    let t = world.trace_box(from, to, h);
    (!t.hit() && !t.start_solid).then_some(y)
}

impl WalkGrid {
    /// The grid reached from `seeds` (feet positions) in `world`; nothing below `min_y` is a cell.
    pub fn build(world: &CollisionWorld, seeds: &[Vec3], spec: &NavSpec, min_y: f32) -> Self {
        let mut g = WalkGrid {
            cell: spec.cell_m,
            cells: Vec::new(),
            columns: HashMap::new(),
            budget: spec.path_budget as usize,
            scratch: Mutex::new(Scratch::default()),
        };
        let mut queue: VecDeque<u32> = VecDeque::new();
        let seeds_flat: Vec<Vec2> = seeds.iter().map(|s| flat(*s)).collect();
        for s in seeds {
            let (i, j) = g.column_of(flat(*s));
            // The seed's own column, else one beside it (a spawn close to a wall).
            for (di, dj) in std::iter::once((0, 0)).chain(DIRS) {
                let (ci, cj) = (i + di, j + dj);
                let Some(y) = stand_at(world, spec, g.centre(ci, cj), s.y + spec.step_up_m + 0.3, s.y - 1.5) else {
                    continue;
                };
                if g.find(ci, cj, y).is_none() {
                    queue.push_back(g.add(ci, cj, y));
                }
                break;
            }
        }
        let reach2 = spec.max_reach_m * spec.max_reach_m;
        while let Some(c) = queue.pop_front() {
            let Cell { i, j, pos, .. } = g.cells[c as usize];
            for (d, (di, dj)) in DIRS.iter().enumerate() {
                let (ni, nj) = (i + di, j + dj);
                let xz = g.centre(ni, nj);
                let Some(y) = step_to(world, spec, pos, xz) else { continue };
                if y < min_y {
                    continue;
                }
                let n = match g.find(ni, nj, y) {
                    Some(n) => n,
                    None => {
                        let far = spec.max_reach_m > 0.0 && seeds_flat.iter().all(|s| s.distance_squared(xz) > reach2);
                        if far || g.cells.len() >= spec.max_cells as usize {
                            continue;
                        }
                        let n = g.add(ni, nj, y);
                        queue.push_back(n);
                        n
                    }
                };
                g.cells[c as usize].links[d] = n;
            }
        }
        g
    }

    fn column_of(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.cell).floor() as i32, (p.y / self.cell).floor() as i32)
    }

    fn centre(&self, i: i32, j: i32) -> Vec2 {
        Vec2::new((i as f32 + 0.5) * self.cell, (j as f32 + 0.5) * self.cell)
    }

    fn add(&mut self, i: i32, j: i32, y: f32) -> u32 {
        let xz = self.centre(i, j);
        let n = self.cells.len() as u32;
        self.cells.push(Cell { i, j, pos: Vec3::new(xz.x, y, xz.y), links: [NONE; 8] });
        self.columns.entry((i, j)).or_default().push(n);
        n
    }

    /// The cell in column (i, j) whose ground is at about `y`.
    fn find(&self, i: i32, j: i32, y: f32) -> Option<u32> {
        self.columns.get(&(i, j))?.iter().copied().find(|c| (self.cells[*c as usize].pos.y - y).abs() <= SAME_LAYER_M)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// A cell's centre on its ground.
    pub fn point(&self, c: u32) -> Vec3 {
        self.cells[c as usize].pos
    }

    /// A cell by a wall, a ledge or the grid's end: one of its eight links is missing.
    pub fn edge(&self, c: u32) -> bool {
        self.cells[c as usize].links.contains(&NONE)
    }

    /// The cell a body with its feet at `p` stands on (or the nearest within `radius` cells, by height first).
    pub fn cell_at(&self, p: Vec3, radius: i32) -> Option<u32> {
        let (ci, cj) = self.column_of(flat(p));
        let mut best: Option<(f32, u32)> = None;
        for r in 0..=radius {
            for j in cj - r..=cj + r {
                for i in ci - r..=ci + r {
                    if (i - ci).abs() != r && (j - cj).abs() != r {
                        continue;
                    }
                    let Some(col) = self.columns.get(&(i, j)) else { continue };
                    for c in col {
                        let q = self.cells[*c as usize].pos;
                        let dy = (q.y - p.y).abs();
                        if dy > 2.0 {
                            continue;
                        }
                        let d = flat(q).distance(flat(p)) + dy * 2.0;
                        if best.is_none_or(|(b, _)| d < b) {
                            best = Some((d, *c));
                        }
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        best.map(|(_, c)| c)
    }

    /// A random cell (a place to walk to), from the caller's seed.
    pub fn random_cell(&self, rng: &mut SplitMix) -> Option<u32> {
        (!self.cells.is_empty()).then(|| (rng.next_u64() % self.cells.len() as u64) as u32)
    }

    /// A random cell between `min_m` and `max_m` from `from` (straight-line), trying a few times; else any.
    pub fn random_near(&self, from: Vec3, min_m: f32, max_m: f32, rng: &mut SplitMix) -> Option<Vec3> {
        let mut any = None;
        for _ in 0..24 {
            let c = self.random_cell(rng)?;
            let p = self.point(c);
            let d = flat(p).distance(flat(from));
            if d >= min_m && d <= max_m && (p.y - from.y).abs() < 6.0 {
                return Some(p);
            }
            any = Some(p);
        }
        any
    }

    /// Whether a straight walk from cell `a` reaches cell `b` on linked cells.
    pub fn straight(&self, a: u32, b: u32) -> bool {
        let (ca, cb) = (self.cells[a as usize], self.cells[b as usize]);
        let steps = (cb.i - ca.i).abs().max((cb.j - ca.j).abs());
        let (mut at, mut ci, mut cj) = (a, ca.i, ca.j);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let ni = (ca.i as f32 + (cb.i - ca.i) as f32 * t).round() as i32;
            let nj = (ca.j as f32 + (cb.j - ca.j) as f32 * t).round() as i32;
            if (ni, nj) == (ci, cj) {
                continue;
            }
            let Some(d) = DIRS.iter().position(|x| *x == (ni - ci, nj - cj)) else { return false };
            let next = self.cells[at as usize].links[d];
            if next == NONE {
                return false;
            }
            (at, ci, cj) = (next, ni, nj);
        }
        at == b
    }

    /// A walk from `from` to `to` (feet): waypoints on the ground, the last the goal's cell; corners a straight walk
    /// skips are left out. `None` when either end is off the grid or the search runs out of its budget.
    pub fn path(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        let a = self.cell_at(from, 3)?;
        let b = self.cell_at(to, 6)?;
        let cells = self.astar(a, b)?;
        Some(self.pull(&cells).into_iter().map(|c| self.point(c)).collect())
    }

    /// The walking distance of a path (m) from `from`.
    pub fn length(from: Vec3, path: &[Vec3]) -> f32 {
        let mut at = from;
        let mut len = 0.0;
        for p in path {
            len += flat(at).distance(flat(*p));
            at = *p;
        }
        len
    }

    fn astar(&self, a: u32, b: u32) -> Option<Vec<u32>> {
        if a == b {
            return Some(vec![a]);
        }
        let mut s = self.scratch.lock().ok()?;
        s.begin(self.cells.len());
        let goal = self.cells[b as usize].pos;
        let h = |c: u32| self.cells[c as usize].pos.distance(goal);
        let mut open = BinaryHeap::new();
        s.set(a, 0.0, NONE);
        open.push((Reverse(OrdF32(h(a))), a));
        let mut opened = 0usize;
        while let Some((Reverse(OrdF32(f)), c)) = open.pop() {
            if c == b {
                let mut out = vec![b];
                let mut k = b;
                while s.from[k as usize] != NONE {
                    k = s.from[k as usize];
                    out.push(k);
                }
                out.reverse();
                return Some(out);
            }
            let gc = s.g[c as usize];
            if f > gc + h(c) + 1e-3 {
                continue; // an old entry
            }
            opened += 1;
            if opened > self.budget {
                return None;
            }
            let pc = self.cells[c as usize].pos;
            for n in self.cells[c as usize].links {
                if n == NONE {
                    continue;
                }
                let pn = self.cells[n as usize].pos;
                // Cells by a wall cost a little more: paths keep off the walls where there is room.
                let wall = if self.edge(n) { 0.3 * self.cell } else { 0.0 };
                let cost = gc + pc.distance(pn) + wall;
                if !s.seen(n) || cost < s.g[n as usize] {
                    s.set(n, cost, c);
                    open.push((Reverse(OrdF32(cost + h(n))), n));
                }
            }
        }
        None
    }

    fn pull(&self, cells: &[u32]) -> Vec<u32> {
        let mut out = Vec::new();
        let mut at = 0;
        while at + 1 < cells.len() {
            let mut far = at + 1;
            for k in (at + 2..cells.len().min(at + 41)).rev() {
                if self.straight(cells[at], cells[k]) {
                    far = k;
                    break;
                }
            }
            out.push(cells[far]);
            at = far;
        }
        if out.is_empty() {
            out.push(*cells.last().expect("a path has a cell"));
        }
        out
    }

    /// The cells within `radius_m` of walking from cell `a`, nearest first, with their walking distance.
    fn around(&self, a: u32, radius_m: f32) -> Vec<(u32, f32)> {
        let Ok(mut s) = self.scratch.lock() else { return Vec::new() };
        s.begin(self.cells.len());
        let mut open = BinaryHeap::new();
        let mut out = Vec::new();
        s.set(a, 0.0, NONE);
        open.push((Reverse(OrdF32(0.0)), a));
        while let Some((Reverse(OrdF32(d)), c)) = open.pop() {
            if d > s.g[c as usize] + 1e-4 {
                continue;
            }
            out.push((c, d));
            let pc = self.cells[c as usize].pos;
            for n in self.cells[c as usize].links {
                if n == NONE {
                    continue;
                }
                let nd = d + pc.distance(self.cells[n as usize].pos);
                if nd <= radius_m && (!s.seen(n) || nd < s.g[n as usize]) {
                    s.set(n, nd, c);
                    open.push((Reverse(OrdF32(nd)), n));
                }
            }
        }
        out
    }

    /// Cover near `q.from` that `q.threat` cannot see: of the cells by a wall within the walk, the nearest hidden one
    /// (a standing body hidden wins over a crouched one a little further), not one of `q.taken`, not right by the
    /// threat. `sight(a, b)`: a ray from `a` reaches `b`.
    pub fn find_cover(&self, q: &CoverQuery, sight: &mut dyn FnMut(Vec3, Vec3) -> bool) -> Option<CoverSpot> {
        let a = self.cell_at(q.from, 3)?;
        let mut rays = 0;
        let mut best: Option<(f32, CoverSpot)> = None;
        for (c, walk) in self.around(a, q.radius_m) {
            if rays >= q.max_rays {
                break;
            }
            if best.is_some_and(|(score, _)| walk > score) {
                break; // nothing further can beat it
            }
            if !self.edge(c) {
                continue;
            }
            let p = self.point(c);
            if flat(p).distance(flat(q.threat)) < q.min_threat_m
                || q.taken.iter().any(|t| flat(*t).distance(flat(p)) < q.apart_m)
            {
                continue;
            }
            // Hidden there and a body's width to either side (a spot the threat sees past by a hair is no cover).
            let to = flat(q.threat) - flat(p);
            let side = Vec3::new(-to.y, 0.0, to.x).normalize_or_zero() * q.margin_m;
            let mut hidden = |h: f32, rays: &mut u32| {
                [Vec3::ZERO, side, -side].into_iter().all(|off| {
                    *rays += 1;
                    !sight(q.threat, p + off + Vec3::Y * h)
                })
            };
            let low = if hidden(q.stand_h, &mut rays) {
                // The head too: a wall that hides the chest and shows the head is low cover.
                rays += 1;
                sight(q.threat, p + Vec3::Y * (q.stand_h + 0.4))
            } else if hidden(q.crouch_h, &mut rays) {
                true
            } else {
                continue;
            };
            // Low cover costs a little, running toward the threat costs more.
            let toward = (flat(q.from).distance(flat(q.threat)) - flat(p).distance(flat(q.threat))).max(0.0);
            let score = walk + if low { 1.5 } else { 0.0 } + toward * 0.6;
            if best.is_none_or(|(b, _)| score < b) {
                let peek = self.peek_from(c, q, &mut rays, sight);
                best = Some((score, CoverSpot { pos: p, low, peek, walk_m: walk }));
            }
        }
        best.map(|(_, s)| s)
    }

    /// The nearest cell within `q.peek_m` of cover cell `c` (by links, so no wall is between) from which the threat's
    /// spot shows: where to step out to shoot.
    fn peek_from(
        &self,
        c: u32,
        q: &CoverQuery,
        rays: &mut u32,
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
    ) -> Option<Vec3> {
        let steps = (q.peek_m / self.cell).ceil() as usize;
        let mut seen = vec![c];
        let mut front = vec![c];
        for _ in 0..steps {
            let mut next = Vec::new();
            for f in front {
                for n in self.cells[f as usize].links {
                    if n == NONE || seen.contains(&n) {
                        continue;
                    }
                    seen.push(n);
                    *rays += 1;
                    let p = self.point(n);
                    if sight(q.threat, p + Vec3::Y * q.stand_h) {
                        return Some(p);
                    }
                    next.push(n);
                }
            }
            front = next;
        }
        None
    }

    /// Up to `n` cells by a wall within `radius_m` of walking from `from` that `eye` cannot see: where someone who
    /// left `from` may hide (a search checks them). Spread out: no two within `apart_m`.
    pub fn hiding_spots(
        &self,
        from: Vec3,
        eye: Vec3,
        radius_m: f32,
        n: usize,
        apart_m: f32,
        max_rays: u32,
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
    ) -> Vec<Vec3> {
        let mut out: Vec<Vec3> = Vec::new();
        let Some(a) = self.cell_at(from, 4) else { return out };
        let mut rays = 0;
        for (c, walk) in self.around(a, radius_m) {
            if out.len() >= n || rays >= max_rays {
                break;
            }
            let p = self.point(c);
            if walk < apart_m || !self.edge(c) || out.iter().any(|o| o.distance(p) < apart_m) {
                continue;
            }
            rays += 1;
            if !sight(eye, p + Vec3::Y * 1.2) {
                out.push(p);
            }
        }
        out
    }
}
