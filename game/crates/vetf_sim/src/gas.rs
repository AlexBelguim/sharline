//! The corrosive gas grenade (throwables round): a canister that releases nanite gas, which eats robot plating.
//!
//! - **The volume** ([`flood_fill`]): the gas fills a fixed volume (`volume_m3`) of open space from where it popped,
//!   in cells of `cell_m`, up to the walls and shut doors, through doorways and down corridors, instead of a ball that
//!   would clip through walls. A cell is open when its middle is in no solid; the gas moves between neighbouring cells
//!   (up, down and the four ways across) only where nothing that stops bullets lies between their middles (a wall, a
//!   shut door: the level's movers in their poses at that moment). It takes the open cells nearest first by a
//!   squashed distance (a step up counts `up_weight` times a step across, a step down `down_weight` times), so out in
//!   the open it is a low, wide cloud (a half-ellipsoid of the same volume) and in a building it fills the room it
//!   is in, then spills out of its doors. No cell lies farther than `reach_m` across, `height_m` above or `drop_m`
//!   below the pop. The host fills it once, at the pop, and tells every client the cells ([`GasCells`], runs along
//!   x), so the gas is the same everywhere whatever a door does later.
//! - **Over time** ([`GasCloud`]): it spreads out to the whole volume over `spread_s` (the nearest cells first: a
//!   cell is in the gas once its distance is within the spread's), holds `hold_s` and thins out over `fade_s`.
//! - **Inside** ([`GasCloud::contains`]): a body whose middle is in a cell of the gas, while it is thick enough,
//!   corrodes: `damage.dps` in pulses every `damage.pulse_s`, straight to health on `damage.zone` (the shield is an
//!   energy field over the head; nanites eat the plating under it: the arcs neither soak it nor wait to regen for
//!   it). Everyone in it corrodes, the thrower and teammates too (as in fire). A view inside it is impaired (the
//!   client's look: a sickly tint, blur and grime). Bots walk out of it.
//!
//! Numbers: `throwables.ron` `gas`.

use crate::combat::Health;
use crate::data::SpillToTorso;
use crate::movement::collision::CollisionWorld;
use crate::throwable::{Burn, ThrowId};
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

/// `throwables.ron` `gas`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GasSpec {
    /// It pops this long after the throw, or once it lies still; popping in the air, the gas starts on the ground
    /// up to `lift_m` below.
    pub fuse_s: f32,
    pub lift_m: f32,
    /// The gas fills this much open space (m³) in cells of `cell_m`.
    pub volume_m3: f32,
    pub cell_m: f32,
    /// A step up counts this many steps across (low and wide), a step down this many (it sinks).
    pub up_weight: f32,
    pub down_weight: f32,
    /// No cell farther than this across, above or below the pop (m).
    pub reach_m: f32,
    pub height_m: f32,
    pub drop_m: f32,
    /// It spreads to its whole volume over `spread_s`, holds `hold_s`, thins out over `fade_s`.
    pub spread_s: f32,
    pub hold_s: f32,
    pub fade_s: f32,
    /// It no longer hurts or impairs once thinner than this (its density, 1 when full).
    pub min_density: f32,
    pub damage: GasDamage,
}

/// Corrosion: `dps` in pulses of `pulse_s` straight to health on `zone`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GasDamage {
    pub dps: f32,
    pub pulse_s: f32,
    pub zone: Zone,
}

impl GasSpec {
    pub fn validate(&self) -> Result<(), String> {
        let n = [
            self.fuse_s,
            self.lift_m,
            self.volume_m3,
            self.cell_m,
            self.up_weight,
            self.down_weight,
            self.reach_m,
            self.height_m,
            self.drop_m,
            self.spread_s,
            self.hold_s,
            self.fade_s,
            self.min_density,
            self.damage.dps,
            self.damage.pulse_s,
        ];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("throwables.ron gas: every number finite and 0 or more".into());
        }
        if self.fuse_s <= 0.0 || self.volume_m3 <= 0.0 || self.cell_m < 0.25 || self.damage.pulse_s <= 0.0 {
            return Err("throwables.ron gas: a fuse, a volume and a pulse above 0, cells of 0.25 m or more".into());
        }
        if self.max_cells() > 20_000 {
            return Err("throwables.ron gas: at most 20000 cells (volume_m3 / cell_m³)".into());
        }
        let cells = |m: f32| (m / self.cell_m).ceil();
        if cells(self.reach_m) > 120.0 || cells(self.height_m) > 120.0 || cells(self.drop_m) > 120.0 {
            return Err("throwables.ron gas: reach, height and drop within 120 cells".into());
        }
        if self.min_density > 1.0 {
            return Err("throwables.ron gas: min_density within 0..1".into());
        }
        Ok(())
    }

    /// The most cells it fills.
    pub fn max_cells(&self) -> usize {
        (self.volume_m3 / self.cell_m.powi(3)).ceil() as usize
    }

    /// Seconds it lasts in all.
    pub fn life_s(&self) -> f32 {
        self.spread_s + self.hold_s + self.fade_s
    }
}

/// A cell of the gas: across (x), up (y) and across (z) from the pop, in cells.
pub type Cell = [i8; 3];

/// The middle of `cell` of a gas that popped at `at` (the ground point): the first layer's middle is half a cell up.
pub fn cell_centre(at: Vec3, cell_m: f32, c: Cell) -> Vec3 {
    at + Vec3::new(c[0] as f32, c[1] as f32 + 0.5, c[2] as f32) * cell_m
}

/// The cell `p` lies in (of a gas that popped at `at`), if it is within the grid's range.
pub fn cell_of(at: Vec3, cell_m: f32, p: Vec3) -> Option<Cell> {
    let q = (p - at) / cell_m;
    let (x, y, z) = (q.x.round(), q.y.floor(), q.z.round());
    let fits = |v: f32| (-127.0..=127.0).contains(&v);
    (fits(x) && fits(y) && fits(z)).then_some([x as i8, y as i8, z as i8])
}

/// A cell's squashed distance from the pop (m): what the fill takes nearest first, and what the spread reveals by.
pub fn cell_distance(spec: &GasSpec, c: Cell) -> f32 {
    let (x, y, z) = (c[0] as f32, c[1] as f32, c[2] as f32);
    let w = if y >= 0.0 { spec.up_weight } else { spec.down_weight };
    (x * x + z * z + (y * w) * (y * w)).sqrt() * spec.cell_m
}

/// The gas a canister releases at `at` (its ground point) in `world` as it is now: every cell it fills, sorted
/// (lexicographic: the order [`GasCells`] sends and [`GasCloud`] looks them up in). See the module docs.
pub fn flood_fill(spec: &GasSpec, world: &CollisionWorld, at: Vec3) -> Vec<Cell> {
    let c = spec.cell_m;
    let reach = (spec.reach_m / c).floor() as i32;
    let (top, bottom) = ((spec.height_m / c).floor() as i32, -((spec.drop_m / c).floor() as i32));
    let open = |cell: Cell| !world.solid_at(cell_centre(at, c, cell));
    // The pop's own cell, or the one over it when that is in a floor or a kerb.
    let Some(start) = [[0, 0, 0], [0, 1, 0]].into_iter().find(|s| open(*s)) else { return Vec::new() };
    let key = |cell: Cell| (cell_distance(spec, cell) * 1000.0).round() as u32;
    let mut seen: HashSet<Cell> = HashSet::from([start]);
    let mut heap = BinaryHeap::from([Reverse((key(start), start[1], start[0], start[2]))]);
    let mut out = Vec::new();
    let max = spec.max_cells();
    while let Some(Reverse((_, y, x, z))) = heap.pop() {
        let cell = [x, y, z];
        out.push(cell);
        if out.len() >= max {
            break;
        }
        let from = cell_centre(at, c, cell);
        for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]] {
            let n = [x as i32 + d[0], y as i32 + d[1], z as i32 + d[2]];
            if n[0].abs() > reach || n[2].abs() > reach || n[1] > top || n[1] < bottom {
                continue;
            }
            let next = [n[0] as i8, n[1] as i8, n[2] as i8];
            if seen.contains(&next) {
                continue;
            }
            if !open(next) || !world.line_of_sight(from, cell_centre(at, c, next)) {
                continue;
            }
            seen.insert(next);
            heap.push(Reverse((key(next), next[1], next[0], next[2])));
        }
    }
    out.sort_unstable();
    out
}

/// The cells of a gas as runs along x (what the host sends: a room is a few dozen runs): each `[x, y, z, length]`,
/// the run's first cell and how many follow it along +x.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GasCells {
    pub runs: Vec<[i8; 4]>,
}

impl GasCells {
    /// The runs of `cells` (sorted or not).
    pub fn encode(cells: &[Cell]) -> Self {
        let mut sorted: Vec<Cell> = cells.to_vec();
        // Along x within each (y, z) row.
        sorted.sort_unstable_by_key(|c| (c[1], c[2], c[0]));
        sorted.dedup();
        let mut runs: Vec<[i8; 4]> = Vec::new();
        for c in sorted {
            match runs.last_mut() {
                Some(r)
                    if r[1] == c[1] && r[2] == c[2] && r[0] as i32 + r[3] as i32 == c[0] as i32 && r[3] < i8::MAX =>
                {
                    r[3] += 1;
                }
                _ => runs.push([c[0], c[1], c[2], 1]),
            }
        }
        Self { runs }
    }

    /// The cells again, sorted.
    pub fn decode(&self) -> Vec<Cell> {
        let mut out: Vec<Cell> = self
            .runs
            .iter()
            .flat_map(|r| (0..r[3].max(0) as i32).map(move |k| [(r[0] as i32 + k) as i8, r[1], r[2]]))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// A gas cloud: where it popped, its cells (sorted) and its age in ticks.
#[derive(Debug, Clone, PartialEq)]
pub struct GasCloud {
    pub id: ThrowId,
    pub at: Vec3,
    pub age: u32,
    pub cells: Vec<Cell>,
    /// The farthest cell's squashed distance (m): the spread reaches it at `spread_s`.
    pub reach_m: f32,
}

impl GasCloud {
    pub fn new(spec: &GasSpec, id: ThrowId, at: Vec3, cells: Vec<Cell>) -> Self {
        let mut cells = cells;
        cells.sort_unstable();
        cells.dedup();
        let reach_m = cells.iter().map(|c| cell_distance(spec, *c)).fold(0.0, f32::max);
        Self { id, at, age: 0, cells, reach_m }
    }

    pub fn done(&self, spec: &GasSpec, dt: f32) -> bool {
        self.age as f32 * dt >= spec.life_s()
    }

    /// How far it has spread (m of squashed distance): the nearest cells first, all of them by `spread_s`.
    pub fn spread_m(&self, spec: &GasSpec, dt: f32) -> f32 {
        let x = (self.age as f32 * dt / spec.spread_s.max(1e-3)).clamp(0.0, 1.0);
        // Out fast, then slower (a pressurised canister emptying), a hair past the farthest cell at the end.
        (1.0 - (1.0 - x) * (1.0 - x)) * (self.reach_m + spec.cell_m * 0.01)
    }

    /// How thick it is (0..1): full while it spreads and holds, thinning out over `fade_s`.
    pub fn density(&self, spec: &GasSpec, dt: f32) -> f32 {
        let t = self.age as f32 * dt - spec.spread_s - spec.hold_s;
        if t <= 0.0 {
            return 1.0;
        }
        (1.0 - t / spec.fade_s.max(1e-3)).clamp(0.0, 1.0)
    }

    /// Whether `cell` is in the gas now (filled, and the spread has reached it).
    pub fn has(&self, spec: &GasSpec, dt: f32, cell: Cell) -> bool {
        self.cells.binary_search(&cell).is_ok() && cell_distance(spec, cell) <= self.spread_m(spec, dt)
    }

    /// Whether `p` is in the gas now, thick enough to hurt and impair.
    pub fn contains(&self, spec: &GasSpec, dt: f32, p: Vec3) -> bool {
        self.density(spec, dt) >= spec.min_density.max(1e-4)
            && cell_of(self.at, spec.cell_m, p).is_some_and(|c| self.has(spec, dt, c))
    }

    /// The way out for a body at `p` in the gas (bots walk it): the direction across (y 0) to the middle of the
    /// nearest cell on its layer that is not in the gas, by a breadth-first walk over the gas's cells from `p`'s.
    /// `None` when `p` is not in the gas.
    pub fn way_out(&self, spec: &GasSpec, dt: f32, p: Vec3) -> Option<Vec3> {
        let start = cell_of(self.at, spec.cell_m, p).filter(|c| self.has(spec, dt, *c))?;
        let mut seen = HashSet::from([start]);
        let mut queue = std::collections::VecDeque::from([start]);
        while let Some(c) = queue.pop_front() {
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let n = [c[0].saturating_add(d[0]), c[1], c[2].saturating_add(d[1])];
                if !seen.insert(n) {
                    continue;
                }
                if !self.has(spec, dt, n) {
                    let to = cell_centre(self.at, spec.cell_m, n) - p;
                    return Vec3::new(to.x, 0.0, to.z).try_normalize().or(Some(Vec3::X));
                }
                queue.push_back(n);
            }
        }
        None
    }
}

/// One corrosion pulse (`dps x pulse_s`) straight to health on the data's zone (a broken limb spills into the torso
/// as usual); the shield is not touched.
pub fn corrode(d: &GasDamage, spill: &SpillToTorso, health: &mut Health) -> Burn {
    let dmg = d.dps * d.pulse_s;
    if dmg <= 0.0 || health.dead {
        return Burn::default();
    }
    let died = health.apply(d.zone, dmg, spill).died;
    Burn { absorbed: 0.0, to_hp: dmg, shield_broke: false, died }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameData;
    use crate::movement::collision::{Brush, BrushKind};

    fn spec() -> GasSpec {
        GameData::embedded().throwables.gas
    }

    /// A closed room (4 x 3 x 2.5 m inside, walls 0.2 m) on a big floor, its door opening `door` (a 1 m gap in the
    /// +x wall, or none), with a shut door piece in it when `shut` (the level's movers, as `crate::interact` sets).
    fn room(door: bool, shut: bool) -> CollisionWorld {
        let mut w = CollisionWorld::default();
        let mut solid = |min: Vec3, max: Vec3| w.push(Brush::cuboid(min, max, BrushKind::Solid));
        solid(Vec3::new(-40.0, -1.0, -40.0), Vec3::new(40.0, 0.0, 40.0));
        // Inside: x -2..2, z -1.5..1.5, y 0..2.5; walls 0.2 m; a roof.
        solid(Vec3::new(-2.2, 0.0, -1.7), Vec3::new(-2.0, 2.5, 1.7));
        if door {
            solid(Vec3::new(2.0, 0.0, -1.7), Vec3::new(2.2, 2.5, -0.5));
            solid(Vec3::new(2.0, 0.0, 0.5), Vec3::new(2.2, 2.5, 1.7));
            solid(Vec3::new(2.0, 2.1, -0.5), Vec3::new(2.2, 2.5, 0.5));
        } else {
            solid(Vec3::new(2.0, 0.0, -1.7), Vec3::new(2.2, 2.5, 1.7));
        }
        solid(Vec3::new(-2.2, 0.0, -1.7), Vec3::new(2.2, 2.5, -1.5));
        solid(Vec3::new(-2.2, 0.0, 1.5), Vec3::new(2.2, 2.5, 1.7));
        solid(Vec3::new(-2.2, 2.5, -1.7), Vec3::new(2.2, 2.7, 1.7));
        // A sealed closet against the room's -x wall (inside x -4..-2.2): nothing gets in.
        solid(Vec3::new(-4.2, 0.0, -1.7), Vec3::new(-4.0, 2.5, 1.7));
        solid(Vec3::new(-4.2, 0.0, -1.7), Vec3::new(-2.2, 2.5, -1.5));
        solid(Vec3::new(-4.2, 0.0, 1.5), Vec3::new(-2.2, 2.5, 1.7));
        solid(Vec3::new(-4.2, 2.5, -1.7), Vec3::new(-2.2, 2.7, 1.7));
        if shut {
            w.set_movers(vec![Brush::cuboid(Vec3::new(2.05, 0.0, -0.5), Vec3::new(2.15, 2.1, 0.5), BrushKind::Solid)]);
        }
        w
    }

    /// In the room, up to the shut door's plane (a cell may sit in the doorway, in front of the door).
    fn inside(c: Vec3) -> bool {
        c.x > -2.0 && c.x < 2.05 && c.z > -1.5 && c.z < 1.5 && c.y > 0.0 && c.y < 2.5
    }

    fn in_closet(c: Vec3) -> bool {
        c.x > -4.0 && c.x < -2.2 && c.z > -1.5 && c.z < 1.5 && c.y < 2.5
    }

    /// The gas fills the room it pops in up to the walls (never a cell inside a wall, nor in the sealed closet behind
    /// one), and no more than its volume; with the door shut it stays in; with it open it spills out of the doorway
    /// (and round the outside), still never into the closet. Deterministic.
    #[test]
    fn the_gas_fills_a_room_and_stops_at_walls_and_shut_doors() {
        let s = GasSpec { volume_m3: 1000.0, reach_m: 12.0, ..spec() };
        let at = Vec3::new(-1.0, 0.0, 0.0);
        // A shut room: every cell inside it, and all of it (the room is smaller than the volume).
        let shut = room(true, true);
        let cells = flood_fill(&s, &shut, at);
        let centres: Vec<Vec3> = cells.iter().map(|c| cell_centre(at, s.cell_m, *c)).collect();
        assert!(centres.iter().all(|c| inside(*c)), "it never leaks out of a shut room");
        let room_cells = (4.0 / s.cell_m).floor() * (3.0 / s.cell_m).floor() * (2.5 / s.cell_m).floor();
        assert!(cells.len() as f32 >= room_cells * 0.6, "it fills the room: {} of about {room_cells}", cells.len());
        assert!(centres.iter().all(|c| !shut.solid_at(*c)), "no cell in a wall");
        // Open the door: out through the doorway, never through a wall.
        let open = room(true, false);
        let out = flood_fill(&s, &open, at);
        let outside: Vec<Vec3> = out.iter().map(|c| cell_centre(at, s.cell_m, *c)).filter(|c| !inside(*c)).collect();
        assert!(!outside.is_empty(), "it spills out of the open door");
        assert!(outside.iter().all(|c| !in_closet(*c)), "never into the sealed closet");
        assert!(outside.iter().all(|c| !open.solid_at(*c)), "never in a wall");
        // The room is full before anything leaves it: the inside cells are those of the shut room.
        let inside_now: Vec<Cell> = out.iter().copied().filter(|c| inside(cell_centre(at, s.cell_m, *c))).collect();
        assert_eq!(inside_now, cells);
        assert!(out.len() <= s.max_cells(), "the volume cap");
        assert_eq!(out, flood_fill(&s, &open, at), "deterministic");
        // No door at all: the same, less the doorway in front of the shut door.
        let walled = flood_fill(&s, &room(false, false), at);
        let doorway: Vec<Cell> = cells.iter().copied().filter(|c| !walled.contains(c)).collect();
        assert!(walled.iter().all(|c| cells.contains(c)));
        assert!(doorway.iter().all(|c| cell_centre(at, s.cell_m, *c).x >= 2.0), "{doorway:?}");
    }

    /// DIRECTION_LOG 32 ("the gas ... should not be used as a smoke"): gas hides nothing. A line through the middle of
    /// a full cloud, or from inside it out, is not blocked for sight (`ThrowWorld::sight_blocked`, what the bots and the
    /// markers use) though it runs through the gas; a smoke in the same place does block it.
    #[test]
    fn gas_hides_nothing() {
        use crate::throwable::{Smoke, ThrowWorld};
        let data = GameData::embedded().throwables;
        let s = data.gas;
        let dt = 1.0 / 60.0;
        let mut flat = CollisionWorld::default();
        flat.push(Brush::cuboid(Vec3::new(-60.0, -1.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid));
        let at = Vec3::ZERO;
        let mut cloud = GasCloud::new(&s, ThrowId { owner: 1, seq: 1 }, at, flood_fill(&s, &flat, at));
        cloud.age = ((s.spread_s + 0.5) / dt) as u32;
        let mut w = ThrowWorld::default();
        w.gases.push(cloud);
        let (a, b) = (Vec3::new(-20.0, 1.6, 0.3), Vec3::new(20.0, 1.6, 0.3));
        for x in [-4.0, 0.0, 4.0] {
            assert!(w.gas_at(&data, dt, Vec3::new(x, 1.2, 0.3)).is_some(), "the line runs through the gas at {x}");
        }
        assert!(!w.sight_blocked(&data, dt, a, b), "through the middle");
        assert!(!w.sight_blocked(&data, dt, Vec3::new(0.5, 1.6, 0.0), a), "from inside it out");
        w.smokes.push(Smoke { id: ThrowId { owner: 1, seq: 2 }, at, age: ((data.smoke.rise_s + 1.0) / dt) as u32 });
        assert!(w.sight_blocked(&data, dt, a, b), "a smoke there hides it");
    }

    /// Out in the open it is a low, wide cloud of its volume: the cap holds, wider than tall, nothing under the
    /// ground; a small volume in a big room is the cells nearest the pop.
    #[test]
    fn in_the_open_it_is_a_low_wide_cloud_of_its_volume() {
        let s = spec();
        let mut flat = CollisionWorld::default();
        flat.push(Brush::cuboid(Vec3::new(-60.0, -1.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid));
        let at = Vec3::new(3.0, 0.0, -2.0);
        let cells = flood_fill(&s, &flat, at);
        assert_eq!(cells.len(), s.max_cells(), "all of its volume");
        let vol = cells.len() as f32 * s.cell_m.powi(3);
        assert!((vol - s.volume_m3).abs() <= s.cell_m.powi(3), "{vol} m³");
        let across = cells.iter().map(|c| (c[0] as f32).hypot(c[2] as f32)).fold(0.0, f32::max) * s.cell_m;
        let tall = cells.iter().map(|c| c[1] as f32 + 1.0).fold(0.0, f32::max) * s.cell_m;
        assert!(across > tall * 2.0, "low and wide: {across} across, {tall} tall");
        assert!(cells.iter().all(|c| c[1] >= 0), "nothing under the ground");
        assert!((5.0..=12.0).contains(&across) && tall <= 4.0, "{across} x {tall}");
    }

    /// The runs carry the cells exactly; the cloud spreads from the pop out (nearest first), holds and thins out;
    /// inside it a body is in the gas, outside not; the way out leads out.
    #[test]
    fn the_cloud_spreads_holds_thins_and_has_a_way_out() {
        let s = spec();
        let dt = 1.0 / 60.0;
        let mut flat = CollisionWorld::default();
        flat.push(Brush::cuboid(Vec3::new(-60.0, -1.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid));
        let at = Vec3::ZERO;
        let cells = flood_fill(&s, &flat, at);
        let runs = GasCells::encode(&cells);
        assert!(runs.runs.len() < cells.len() / 3, "{} runs for {} cells", runs.runs.len(), cells.len());
        assert_eq!(runs.decode(), cells, "the runs carry them exactly");
        let mut g = GasCloud::new(&s, ThrowId { owner: 1, seq: 1 }, at, runs.decode());
        let near = Vec3::new(0.2, 0.9, 0.0);
        let far = cell_centre(
            at,
            s.cell_m,
            *cells.iter().max_by(|a, b| cell_distance(&s, **a).total_cmp(&cell_distance(&s, **b))).unwrap(),
        );
        g.age = (s.spread_s * 0.25 / dt) as u32;
        assert!(g.contains(&s, dt, near), "near the pop at once");
        assert!(!g.contains(&s, dt, far), "not yet at its far edge");
        g.age = (s.spread_s / dt) as u32 + 1;
        assert!(g.contains(&s, dt, far), "spread to the edge");
        assert!(!g.contains(&s, dt, Vec3::new(30.0, 0.9, 0.0)), "outside it");
        let out = g.way_out(&s, dt, near).expect("in it");
        assert!(out.y == 0.0 && (out.length() - 1.0).abs() < 1e-4);
        // Walking that way leads out.
        let mut p = near;
        for _ in 0..200 {
            match g.way_out(&s, dt, p) {
                Some(d) => p += d * 0.25,
                None => break,
            }
        }
        assert!(!g.contains(&s, dt, p), "out of it at {p}");
        g.age = ((s.spread_s + s.hold_s) / dt) as u32;
        assert_eq!(g.density(&s, dt), 1.0);
        g.age = ((s.life_s() - s.fade_s * 0.5) / dt) as u32;
        assert!(g.density(&s, dt) < 0.6);
        g.age = (s.life_s() / dt).ceil() as u32;
        assert!(g.done(&s, dt) && !g.contains(&s, dt, near), "gone");
    }

    /// Corrosion goes straight to health (the shield is not touched), dps x pulse_s a pulse; enough of it kills.
    #[test]
    fn corrosion_eats_health_not_the_halo() {
        let g = GameData::embedded();
        let s = &g.throwables.gas;
        let mut health = Health::new(g.armor.zone_hp);
        let before = health.hp[s.damage.zone];
        let b = corrode(&s.damage, &g.weapons.spill_to_torso, &mut health);
        assert_eq!(b.absorbed, 0.0);
        assert!((b.to_hp - s.damage.dps * s.damage.pulse_s).abs() < 1e-5);
        assert!((before - health.hp[s.damage.zone] - b.to_hp).abs() < 1e-4);
        let mut pulses = 1;
        while !health.dead && pulses < 10_000 {
            corrode(&s.damage, &g.weapons.spill_to_torso, &mut health);
            pulses += 1;
        }
        assert!(health.dead, "enough of it kills");
        assert_eq!(corrode(&s.damage, &g.weapons.spill_to_torso, &mut health), Burn::default(), "not the dead");
    }
}
