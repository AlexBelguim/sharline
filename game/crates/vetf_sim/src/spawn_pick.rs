//! Where a player (re)spawns in a deathmatch, on the host.
//!
//! Free-for-all draws from its own set of points spread over the whole map ([`ffa_points`]): the map's own list when
//! it has one ([`crate::maps::ffa_spawns`], Harbour Yard), otherwise every spawn of the level plus extra points found on
//! walkable ground ([`derive_ffa_points`]). Team deathmatch keeps to the team's spawns. Either way [`choose`] throws out
//! the points a living enemy can see (a line from the enemy's eye to the point's head and chest) and the points too
//! close to an enemy, scores the rest (far from enemies, away from where the player died) and picks among the best few
//! by the roll, so spawns are not predictable. When every point is seen it falls back to the least-seen, farthest one.
//! Every number is `rules.ron` `spawn_pick`.

use crate::level::{Level, SpawnPoint};
use crate::movement::collision::CollisionWorld;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

/// `rules.ron` `spawn_pick`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpawnPickRules {
    /// Free-for-all: every other living player is an enemy.
    pub ffa: PickWeights,
    /// Team deathmatch (and FRONTLINE's fallback to the level's team spawns): the team's spawns, enemies only.
    pub tdm: PickWeights,
    pub los: LosRules,
    /// How a map without its own free-for-all list gets one.
    pub derive: DeriveRules,
}

impl Default for SpawnPickRules {
    fn default() -> Self {
        Self {
            ffa: PickWeights {
                min_enemy_m: 12.0,
                enemy_weight: 1.0,
                enemy_far_m: 40.0,
                death_weight: 0.5,
                death_far_m: 30.0,
                pick_among: 4,
            },
            tdm: PickWeights {
                min_enemy_m: 8.0,
                enemy_weight: 1.0,
                enemy_far_m: 1000.0,
                death_weight: 0.0,
                death_far_m: 0.0,
                pick_among: 1,
            },
            los: LosRules::default(),
            derive: DeriveRules::default(),
        }
    }
}

/// How one mode scores its spawn points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PickWeights {
    /// No point nearer than this (m) to a living enemy while an unseen point farther away exists.
    pub min_enemy_m: f32,
    /// Score per metre to the nearest living enemy, counted up to `enemy_far_m` (past it, farther is no better).
    pub enemy_weight: f32,
    pub enemy_far_m: f32,
    /// Score per metre from where the player died, counted up to `death_far_m`.
    pub death_weight: f32,
    pub death_far_m: f32,
    /// The roll picks among this many best-scoring points (1: always the best).
    pub pick_among: u32,
}

/// The line-of-sight test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LosRules {
    /// Heights above a spawn point's feet that no living enemy's eye may see (head, chest).
    pub sample_heights_m: Vec<f32>,
    /// An enemy farther than this (m) does not count as seeing a point (0: at any distance).
    pub max_m: f32,
}

impl Default for LosRules {
    fn default() -> Self {
        Self { sample_heights_m: vec![1.6, 1.1], max_m: 0.0 }
    }
}

/// A free-for-all set for a map that has none: the level's spawns plus points on walkable ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeriveRules {
    /// The search grid's step (m), and the most columns it may test (a big map gets a coarser grid).
    pub grid_m: f32,
    pub max_columns: u32,
    /// The search covers the level's spawns' footprint grown by this (m).
    pub margin_m: f32,
    /// Only ground within this (m) below the lowest or above the highest spawn (no roofs, no container tops).
    pub height_band_m: f32,
    /// A point needs room to step this far (m) on at least `open_sides` of its four sides.
    pub clear_m: f32,
    pub open_sides: u32,
    /// At most this many extra points, each at least `min_gap_m` from every other point.
    pub extra_max: u32,
    pub min_gap_m: f32,
}

impl Default for DeriveRules {
    fn default() -> Self {
        Self {
            grid_m: 3.0,
            max_columns: 6000,
            margin_m: 15.0,
            height_band_m: 1.0,
            clear_m: 1.5,
            open_sides: 3,
            extra_max: 16,
            min_gap_m: 8.0,
        }
    }
}

/// Who is about to spawn and against whom.
#[derive(Debug, Clone, Copy)]
pub struct SpawnQuery<'a> {
    /// The feet of every living enemy.
    pub enemies: &'a [Vec3],
    /// An enemy's eye above its feet (m).
    pub eye_m: f32,
    /// Where the player died (`None`: joining).
    pub died_at: Option<Vec3>,
    /// The pick's random number in [0, 1) (deterministic: from the player, their deaths and the tick).
    pub roll: f32,
}

/// How many living enemies see a point, and how far the nearest one is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exposure {
    pub seen_by: usize,
    pub nearest_m: f32,
}

/// What the enemies see of the point at `feet`.
pub fn exposure(world: &CollisionWorld, feet: Vec3, q: &SpawnQuery, los: &LosRules) -> Exposure {
    let mut seen_by = 0;
    let mut nearest_m = f32::INFINITY;
    for &e in q.enemies {
        let d = e.distance(feet);
        nearest_m = nearest_m.min(d);
        if los.max_m > 0.0 && d > los.max_m {
            continue;
        }
        let eye = e + Vec3::Y * q.eye_m;
        if los.sample_heights_m.iter().any(|h| world.line_of_sight(eye, feet + Vec3::Y * *h)) {
            seen_by += 1;
        }
    }
    Exposure { seen_by, nearest_m }
}

/// The spawn point for `q` among `points` (`None` when there are none): see the module's notes.
pub fn choose(
    world: &CollisionWorld,
    points: &[SpawnPoint],
    q: &SpawnQuery,
    w: &PickWeights,
    los: &LosRules,
) -> Option<SpawnPoint> {
    if points.is_empty() {
        return None;
    }
    let seen: Vec<Exposure> = points.iter().map(|p| exposure(world, p.pos, q, los)).collect();
    let fine: Vec<usize> =
        (0..points.len()).filter(|&i| seen[i].seen_by == 0 && seen[i].nearest_m >= w.min_enemy_m).collect();
    if fine.is_empty() {
        // Every point is seen or crowded: the one the fewest see, then the farthest from enemies.
        let best = (0..points.len()).min_by(|&a, &b| {
            seen[a].seen_by.cmp(&seen[b].seen_by).then(seen[b].nearest_m.total_cmp(&seen[a].nearest_m)).then(a.cmp(&b))
        })?;
        return Some(points[best]);
    }
    let score = |i: usize| {
        let enemy = seen[i].nearest_m.min(w.enemy_far_m.max(0.0));
        let death = q.died_at.map_or(0.0, |d| d.distance(points[i].pos).min(w.death_far_m.max(0.0)));
        w.enemy_weight * enemy + w.death_weight * death
    };
    let mut ranked: Vec<(usize, f32)> = fine.into_iter().map(|i| (i, score(i))).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let k = (w.pick_among.max(1) as usize).min(ranked.len());
    // Points tied with the k-th best are just as good (no enemies alive and nowhere died: every point).
    let floor = ranked[k - 1].1 - 1e-3;
    let pool: Vec<usize> = ranked.iter().take_while(|r| r.1 >= floor).map(|r| r.0).collect();
    let i = ((q.roll.clamp(0.0, 1.0) * pool.len() as f32) as usize).min(pool.len() - 1);
    Some(points[pool[i]])
}

/// The level's free-for-all points: the map's own list ([`crate::maps::ffa_spawns`]) or, for a map without one, the
/// derived set ([`derive_ffa_points`], worked out once per level and kept). `half`: a standing player's box.
pub fn ffa_points(level: &Level, d: &DeriveRules, half: Vec3) -> Arc<Vec<SpawnPoint>> {
    if let Some(own) = crate::maps::ffa_spawns(&level.name) {
        return Arc::new(own);
    }
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Vec<SpawnPoint>>>>> = OnceLock::new();
    let key = fingerprint(level, d, half);
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return hit;
    }
    let points = Arc::new(derive_ffa_points(level, d, half));
    if let Ok(mut c) = cache.lock() {
        c.insert(key, points.clone());
    }
    points
}

/// What the derived set depends on: the level's name, spawns and brushes, and the rules.
fn fingerprint(level: &Level, d: &DeriveRules, half: Vec3) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    level.name.hash(&mut h);
    let mut f = |v: f32| v.to_bits().hash(&mut h);
    f(level.kill_y);
    for v in [half.x, half.y, half.z, d.grid_m, d.margin_m, d.height_band_m, d.clear_m, d.min_gap_m] {
        f(v);
    }
    for s in &level.spawns {
        for v in [s.pos.x, s.pos.y, s.pos.z, s.yaw] {
            f(v);
        }
    }
    for b in &level.world.brushes {
        for v in [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z] {
            f(v);
        }
    }
    (d.max_columns, d.open_sides, d.extra_max, level.spawns.len(), level.world.brushes.len()).hash(&mut h);
    h.finish()
}

/// Where a standing player's box dropped at `(x, z)` from `top` lands on flat, walkable ground no lower than
/// `bottom`, with room around it: its feet. `half`: the box.
fn ground_at(world: &CollisionWorld, x: f32, z: f32, top: f32, bottom: f32, half: Vec3) -> Option<Vec3> {
    let t = world.trace_box(Vec3::new(x, top + half.y, z), Vec3::new(x, bottom + half.y, z), half);
    if t.start_solid || !t.hit() || !t.walkable || t.normal.y < 0.9 {
        return None;
    }
    let feet = Vec3::new(x, t.end.y - half.y, z);
    // standing room, and a metre over it (no spawning under a low beam)
    (world.box_free(feet + Vec3::Y * (half.y + 0.02), half) && world.box_free(feet + Vec3::Y * (half.y + 1.0), half))
        .then_some(feet)
}

/// Free-for-all points for a map without its own list: every spawn of the level (for anyone), then up to
/// `extra_max` points on walkable ground around them, as far from each other as they can be. Each extra point stands
/// on flat ground at the spawns' height (no roofs or container tops) that a player can walk to from a spawn, is not
/// inside anything, has room to step out on most sides, and faces the middle of the spawns.
pub fn derive_ffa_points(level: &Level, d: &DeriveRules, half: Vec3) -> Vec<SpawnPoint> {
    let mut out: Vec<SpawnPoint> = level.spawns.iter().map(|s| SpawnPoint { team: None, ..*s }).collect();
    if level.spawns.is_empty() || d.extra_max == 0 {
        return out;
    }
    let xz = |p: Vec3| Vec2::new(p.x, p.z);
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for s in &level.spawns {
        lo = lo.min(xz(s.pos));
        hi = hi.max(xz(s.pos));
        y0 = y0.min(s.pos.y);
        y1 = y1.max(s.pos.y);
    }
    let middle = (lo + hi) / 2.0;
    lo -= Vec2::splat(d.margin_m.max(0.0));
    hi += Vec2::splat(d.margin_m.max(0.0));
    let size = hi - lo;
    let step = d.grid_m.max(0.5).max((size.x * size.y / d.max_columns.max(1) as f32).sqrt());
    let (top, bottom) = (y1 + d.height_band_m, (y0 - d.height_band_m).max(level.kill_y + 1.0));
    let world = &level.world;
    let sides = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
    let (nx, nz) = ((size.x / step).ceil() as usize, (size.y / step).ceil() as usize);
    let cell = |ix: usize, iz: usize| (lo.x + (ix as f32 + 0.5) * step, lo.y + (iz as f32 + 0.5) * step);
    let ground: Vec<Option<Vec3>> = (0..nx * nz)
        .map(|k| {
            let (x, z) = cell(k / nz, k % nz);
            ground_at(world, x, z, top, bottom, half)
        })
        .collect();
    // Only ground a player can walk to from a spawn (not the far side of the map's bounds): a flood fill over the
    // grid, one cell to the next where a box raised a step's height passes between them.
    let walk = |a: Vec3, b: Vec3| {
        let up = Vec3::Y * (half.y + 0.5);
        (a.y - b.y).abs() <= 0.6 && !world.trace_box(a + up, b + up, half).hit()
    };
    let mut reached = vec![false; nx * nz];
    let mut queue = std::collections::VecDeque::new();
    for s in &level.spawns {
        let (sx, sz) = (((s.pos.x - lo.x) / step) as isize, ((s.pos.z - lo.y) / step) as isize);
        for (dx, dz) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (dx, dz))) {
            let (ix, iz) = (sx + dx, sz + dz);
            if ix < 0 || iz < 0 || ix >= nx as isize || iz >= nz as isize {
                continue;
            }
            let k = ix as usize * nz + iz as usize;
            if !reached[k] && ground[k].is_some_and(|g| walk(s.pos, g)) {
                reached[k] = true;
                queue.push_back(k);
            }
        }
    }
    while let Some(k) = queue.pop_front() {
        let (ix, iz) = (k / nz, k % nz);
        let from = ground[k].expect("only ground is queued");
        let next = [(ix + 1, iz), (ix.wrapping_sub(1), iz), (ix, iz + 1), (ix, iz.wrapping_sub(1))];
        for (jx, jz) in next {
            if jx >= nx || jz >= nz {
                continue;
            }
            let j = jx * nz + jz;
            if !reached[j] && ground[j].is_some_and(|g| walk(from, g)) {
                reached[j] = true;
                queue.push_back(j);
            }
        }
    }
    let mut found = Vec::new();
    for k in (0..nx * nz).filter(|&k| reached[k]) {
        let feet = ground[k].expect("reached cells are ground");
        let c = feet + Vec3::Y * (half.y + 0.02);
        let open = sides
            .iter()
            .filter(|dir| {
                let to = c + **dir * d.clear_m;
                !world.trace_box(c, to, half).hit()
                    && ground_at(world, to.x, to.z, feet.y + 0.3, feet.y - 0.3, half).is_some()
            })
            .count();
        if open >= d.open_sides as usize {
            found.push(feet);
        }
    }
    // Farthest-point sampling: each extra point is the candidate farthest from every point taken so far.
    let mut taken: Vec<Vec3> = out.iter().map(|s| s.pos).collect();
    for _ in 0..d.extra_max {
        let gap = |p: &Vec3| taken.iter().map(|t| t.distance(*p)).fold(f32::INFINITY, f32::min);
        let best =
            found.iter().enumerate().map(|(i, p)| (i, gap(p))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let Some((i, g)) = best else { break };
        if g < d.min_gap_m {
            break;
        }
        let p = found.swap_remove(i);
        taken.push(p);
        let to = middle - xz(p);
        // Forward is (-sin yaw, 0, -cos yaw): face the middle.
        let yaw = if to.length() > 1e-3 { (-to.x).atan2(-to.y) } else { 0.0 };
        out.push(SpawnPoint { pos: p, yaw, team: None });
    }
    out
}

#[cfg(test)]
mod tests;
