//! Everything HOLLOW SUN builds on its ground: the floors and roofs of the holes (halls and tunnels), the dam and the
//! reactor, the stations, the villages, the bridges, the stairs and the ziplines, the bounds. Each piece is a convex
//! prism with a role; the collision is exactly the prism, and the art draws exactly the prism (`val_etf`'s
//! `new_maps::hollow_sun`).

use super::geo::{Prism, ZPlane};
use super::terrain::{self, CELL, HOLES, NX};
use crate::level::{Level, SpawnPoint, Team, Zipline};
use crate::maps::design;
use crate::movement::collision::{BrushKind, CollisionWorld, Look, TerrainRef};
use glam::{Vec2, Vec3};

/// Below this the player is dead (the lowest floor is the galleries' at -6).
pub const KILL_Y: f32 = -40.0;
/// The clip ceiling: above the highest perch (the Spire, 97) and the Uplink's tower (112).
pub const CEILING: f32 = 140.0;

/// What a piece is, for the art (its kit) and the collision (its kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Cut rock (the roofs over halls and tunnels, boulders).
    Rock,
    /// Poured concrete: floors, walls of the works, platforms.
    Concrete,
    /// The dam's mass.
    Dam,
    /// Structural steel: frames, stair flights, beams.
    Steel,
    /// Steel grating: catwalks, landings.
    Grate,
    /// Railings (1.1 m).
    Rail,
    /// Prefab and building walls.
    Wall,
    Roof,
    /// Glass: stops players, not bullets.
    Glass,
    Timber,
    /// Machines and housings: cover.
    Machine,
    /// Jersey barriers and low walls.
    Barrier,
    /// Invisible player clip (bounds, the reservoir): never drawn.
    Clip,
}

impl Role {
    pub fn look(self) -> Look {
        match self {
            Role::Rock => Look::Rock,
            Role::Concrete | Role::Barrier => Look::Concrete,
            Role::Dam => Look::Concrete,
            Role::Steel | Role::Grate | Role::Rail | Role::Machine => Look::Metal,
            Role::Wall => Look::Wall,
            Role::Roof => Look::Roof,
            Role::Glass => Look::Glass,
            Role::Timber => Look::Prop,
            Role::Clip => Look::Invisible,
        }
    }

    pub fn kind(self) -> BrushKind {
        match self {
            Role::Glass | Role::Clip => BrushKind::PlayerClip,
            _ => BrushKind::Solid,
        }
    }
}

/// One piece: a prism and its role.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub prism: Prism,
    pub role: Role,
    /// A fill piece's paint (`builder.ron`'s palette); none: the role's.
    pub paint: Option<String>,
}

/// The pieces and their collision, built together.
#[derive(Default)]
pub struct Kit {
    pub world: CollisionWorld,
    pub pieces: Vec<Piece>,
}

impl Kit {
    pub fn put(&mut self, prism: Prism, role: Role) {
        self.world.push(prism.brush(role.kind(), role.look()));
        self.pieces.push(Piece { prism, role, paint: None });
    }

    /// A fill piece: painted by name, and solid only when it `collides`.
    pub fn put_painted(&mut self, prism: Prism, role: Role, paint: &str, collides: bool) {
        if collides {
            self.world.push(prism.brush(role.kind(), role.look()));
        }
        self.pieces.push(Piece { prism, role, paint: Some(paint.to_string()) });
    }

    /// An axis-aligned box.
    pub fn boxr(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, z0: f32, z1: f32, role: Role) {
        if x1 - x0 > 1e-3 && y1 - y0 > 1e-3 && z1 - z0 > 1e-3 {
            self.put(Prism::rect(x0, y0, x1, y1, z0, z1), role);
        }
    }

    /// An axis-aligned wall on the line from (x0, y0) to (x1, y1) (one of them equal), `t` thick centred on it,
    /// with openings (from, to along it; bottom, top).
    pub fn wall(&mut self, a: Vec2, b: Vec2, z0: f32, z1: f32, t: f32, role: Role, openings: &[(f32, f32, f32, f32)]) {
        let along_x = (b.y - a.y).abs() < 1e-4;
        let (lo, hi) = if along_x { (a.x.min(b.x), a.x.max(b.x)) } else { (a.y.min(b.y), a.y.max(b.y)) };
        let (lo, hi) = (lo - t / 2.0, hi + t / 2.0);
        let c = if along_x { a.y } else { a.x };
        let put = |k: &mut Kit, s0: f32, s1: f32, h0: f32, h1: f32| {
            if along_x {
                k.boxr(s0, c - t / 2.0, s1, c + t / 2.0, h0, h1, role);
            } else {
                k.boxr(c - t / 2.0, s0, c + t / 2.0, s1, h0, h1, role);
            }
        };
        let mut holes: Vec<(f32, f32, f32, f32)> = openings
            .iter()
            .map(|&(s0, s1, h0, h1)| (s0.max(lo), s1.min(hi), h0.max(z0), h1.min(z1)))
            .filter(|o| o.0 < o.1)
            .collect();
        holes.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut at = lo;
        for (s0, s1, h0, h1) in holes {
            put(self, at, s0, z0, z1);
            put(self, s0, s1, z0, h0);
            put(self, s0, s1, h1, z1);
            at = at.max(s1);
        }
        put(self, at, hi, z0, z1);
    }

    /// A rail from `a` to `b` (plan) standing on `z`.
    pub fn rail(&mut self, a: Vec2, b: Vec2, z: f32) {
        self.put(Prism::bar(a, b, 0.12, z, z + 1.1), Role::Rail);
    }

    /// A building: four walls (0.3 m) round `r` from `z` to `z + h`, a roof slab, doors (side, from, to along it:
    /// 'n', 's', 'e', 'w') 2.4 m tall and windows 1.2 m up, 1.2 m tall.
    pub fn building(&mut self, r: [f32; 4], z: f32, h: f32, doors: &[(char, f32, f32)], windows: &[(char, f32, f32)]) {
        let [x0, y0, x1, y1] = r;
        let t = 0.3;
        for (side, a, b) in [
            ('s', Vec2::new(x0, y0), Vec2::new(x1, y0)),
            ('n', Vec2::new(x0, y1), Vec2::new(x1, y1)),
            ('w', Vec2::new(x0, y0), Vec2::new(x0, y1)),
            ('e', Vec2::new(x1, y0), Vec2::new(x1, y1)),
        ] {
            let mut ops: Vec<(f32, f32, f32, f32)> =
                doors.iter().filter(|d| d.0 == side).map(|d| (d.1, d.2, z, z + 2.4)).collect();
            ops.extend(windows.iter().filter(|w| w.0 == side).map(|w| (w.1, w.2, z + 1.2, z + 2.4)));
            self.wall(a, b, z, z + h, t, Role::Wall, &ops);
        }
        self.boxr(x0 - 0.4, y0 - 0.4, x1 + 0.4, y1 + 0.4, z + h, z + h + 0.3, Role::Roof);
    }

    /// A switchback stair tower over `r` (its long side along y when `along_y`), from `z0` to `z1`: two lanes, flights
    /// of at most 3.5 m at about 35 degrees, landings at both ends. The first flight starts at the south (west) end of
    /// the first lane (west or south lane). The flights are as many as it takes for the last one to arrive at the far
    /// (north or east) end when `top_far`, else at the near end. Returns the top landing's rectangle.
    pub fn stair(&mut self, r: [f32; 4], z0: f32, z1: f32, along_y: bool, top_far: bool) -> [f32; 4] {
        let [x0, y0, x1, y1] = r;
        let mut n = ((z1 - z0) / 3.5).ceil().max(1.0) as usize;
        // flight f arrives at the far end when f is even, so n flights end there when n is odd
        if (n % 2 == 1) != top_far {
            n += 1;
        }
        let rise = (z1 - z0) / n as f32;
        // in the tower's own frame: s along its length, w across
        let (s0, s1, w0, w1) = if along_y { (y0, y1, x0, x1) } else { (x0, x1, y0, y1) };
        let land = 2.0;
        let wm = (w0 + w1) / 2.0;
        let rect = |a0: f32, a1: f32, b0: f32, b1: f32| if along_y { [b0, a0, b1, a1] } else { [a0, b0, a1, b1] };
        let mut top = [0.0; 4];
        for f in 0..n {
            let zb = z0 + rise * f as f32;
            let lane = if f % 2 == 0 { (w0, wm) } else { (wm, w1) };
            let rising_up = f % 2 == 0;
            let [rx0, ry0, rx1, ry1] = rect(s0 + land, s1 - land, lane.0, lane.1);
            let dir = match (along_y, rising_up) {
                (true, true) => Vec2::Y,
                (true, false) => Vec2::NEG_Y,
                (false, true) => Vec2::X,
                (false, false) => Vec2::NEG_X,
            };
            let start = if rising_up { s0 + land } else { s1 - land };
            let p0 = if along_y { Vec3::new(0.0, start, zb) } else { Vec3::new(start, 0.0, zb) };
            let run = s1 - s0 - 2.0 * land;
            let top_plane = ZPlane::sloped(p0, dir, rise / run);
            let poly = vec![Vec2::new(rx0, ry0), Vec2::new(rx1, ry0), Vec2::new(rx1, ry1), Vec2::new(rx0, ry1)];
            self.put(Prism::sloped(poly, ZPlane::flat(zb - 0.3), top_plane), Role::Steel);
            // the landing it arrives at
            let zt = zb + rise;
            let l = if rising_up { rect(s1 - land, s1, w0, w1) } else { rect(s0, s0 + land, w0, w1) };
            self.boxr(l[0], l[1], l[2], l[3], zt - 0.3, zt, Role::Grate);
            top = l;
        }
        top
    }

    /// A ramp (a slab whose top rises from `z0` at `a` to `z1` at `b`), `wid` wide, 0.4 thick.
    pub fn ramp(&mut self, a: Vec2, b: Vec2, wid: f32, z0: f32, z1: f32, role: Role) {
        let dir = (b - a).normalize();
        let top = ZPlane::sloped(a.extend(z0), dir, (z1 - z0) / a.distance(b));
        let p = Prism::bar(a, b, wid, 0.0, 1.0);
        self.put(Prism::sloped(p.poly, ZPlane { a: top.a - 0.4, ..top }, top), role);
    }
}

/// The floors and roofs of the holes: a slab under each floor; over it, rock from the ceiling to the ground above, in
/// strips along the floor's slope.
fn holes(k: &mut Kit) {
    let g = terrain::ground();
    for h in &HOLES {
        let [x0, y0, x1, y1] = h.r;
        let slope = (h.z1 - h.z0) / if h.along_x { x1 - x0 } else { y1 - y0 };
        let floor = if h.along_x {
            ZPlane { a: h.z0 - slope * x0, b: slope, c: 0.0 }
        } else {
            ZPlane { a: h.z0 - slope * y0, b: 0.0, c: slope }
        };
        let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
            vec![Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)]
        };
        k.put(Prism::sloped(rect(x0, y0, x1, y1), ZPlane { a: floor.a - 1.0, ..floor }, floor), Role::Concrete);
        let ceiling = ZPlane { a: floor.a + h.height, ..floor };
        let (i0, i1, j0, j1) = ((x0 / CELL) as usize, (x1 / CELL) as usize, (y0 / CELL) as usize, (y1 / CELL) as usize);
        let strips: Vec<(usize, usize, usize, usize)> = if slope == 0.0 {
            vec![(i0, i1, j0, j1)]
        } else if h.along_x {
            (i0..i1).map(|i| (i, i + 1, j0, j1)).collect()
        } else {
            (j0..j1).map(|j| (i0, i1, j, j + 1)).collect()
        };
        for (a0, a1, b0, b1) in strips {
            let mut top = f32::NEG_INFINITY;
            for j in b0..=b1 {
                for i in a0..=a1 {
                    top = top.max(g.heights[j * NX + i]);
                }
            }
            let (sx0, sy0, sx1, sy1) = (a0 as f32 * CELL, b0 as f32 * CELL, a1 as f32 * CELL, b1 as f32 * CELL);
            let low = [ceiling.at(sx0, sy0), ceiling.at(sx1, sy0), ceiling.at(sx0, sy1), ceiling.at(sx1, sy1)];
            if low.iter().all(|&z| z < top - 0.05) {
                k.put(Prism::sloped(rect(sx0, sy0, sx1, sy1), ceiling, ZPlane::flat(top)), Role::Rock);
            }
        }
    }
}

/// The map's bounds and ceiling.
fn bounds(k: &mut Kit) {
    let (w, h) = terrain::SIZE;
    let low = -30.0;
    k.boxr(-1.0, -1.0, 0.0, h + 1.0, low, CEILING, Role::Clip);
    k.boxr(w, -1.0, w + 1.0, h + 1.0, low, CEILING, Role::Clip);
    k.boxr(0.0, -1.0, w, 0.0, low, CEILING, Role::Clip);
    k.boxr(0.0, h, w, h + 1.0, low, CEILING, Role::Clip);
    k.boxr(0.0, 0.0, w, h, CEILING, CEILING + 1.0, Role::Clip);
}

/// The TDM / FFA spawns: team A on the West Mesa by the Uplink, team B on Signal Mesa by the Comms Array; twelve
/// each, facing the dam.
pub fn spawns() -> Vec<SpawnPoint> {
    let g = terrain::ground();
    let mut v = Vec::new();
    for (team, x0, y0, face) in
        [(Team::A, 220.0, 620.0, Vec2::new(546.0, 720.0)), (Team::B, 880.0, 760.0, Vec2::new(546.0, 720.0))]
    {
        for i in 0..4 {
            for j in 0..3 {
                let (x, y) = (x0 + i as f32 * 12.0, y0 + j as f32 * 14.0);
                let d = face - Vec2::new(x, y);
                let yaw = crate::maps::design_yaw(d.y.atan2(d.x).to_degrees());
                v.push(SpawnPoint { pos: design(x, y, g.at(x, y)), yaw, team: Some(team) });
            }
        }
    }
    v
}

/// The pieces (for the art) and the level.
pub fn build_art() -> (Level, Vec<Piece>) {
    let mut k = Kit::default();
    holes(&mut k);
    super::places::build(&mut k);
    bounds(&mut k);
    let Kit { mut world, pieces } = k;
    world.terrain = Some(TerrainRef(terrain::ground().field.clone()));
    world.build_index();
    let ziplines = super::places::ziplines()
        .into_iter()
        .map(|(a, b)| Zipline { a: design(a.x, a.y, a.z), b: design(b.x, b.y, b.z) })
        .collect();
    let level = Level { name: super::MAP_ID.into(), world, ziplines, spawns: spawns(), kill_y: KILL_Y, doors: vec![] };
    (level, pieces)
}

pub fn level() -> Level {
    build_art().0
}
