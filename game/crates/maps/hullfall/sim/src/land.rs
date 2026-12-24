//! HULLFALL's bigger ground (design/maps/colony_wreck/premium_plan.png): 1400 x 1100 m of forest hills round the 640 m
//! ship. The scar her fall cut runs from the first touch to the river gorge; her tail, the sleepers' hall, the hub and the
//! nose lie in it, each in a bed the ground is dug to from her own hull, so no earth comes up through a deck.
//!
//! What stands where is `land.ron`, which the plan's script writes. Design frame: metres, x east, y north, z up. It
//! takes the old map's place once the places on it are built.

use super::geom::Frame;
use super::layout::{polyline_dist, river_dist, wander};
use super::parts::{Part, pieces};
use super::places::{Tree, TreeKind, patches};
use crate::movement::collision::{CollisionWorld, Heightfield};
use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::sync::{Arc, OnceLock};

/// How busy a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Busy {
    Hot,
    Middle,
    Small,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Place {
    pub name: String,
    pub kind: Busy,
    pub at: Vec2,
    pub r: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hill {
    pub at: Vec2,
    pub reach: Vec2,
    pub h: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Exit {
    pub name: String,
    pub at: Vec2,
    pub open: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Land {
    pub area: (f32, f32, f32, f32),
    pub scar_from: Vec2,
    pub river: Vec<Vec2>,
    pub roads: Vec<Vec<Vec2>>,
    pub hills: Vec<Hill>,
    pub places: Vec<Place>,
    pub finds: Vec<Vec2>,
    pub starts: Vec<Vec2>,
    pub exits: Vec<Exit>,
}

/// The plan, read once.
pub fn land() -> &'static Land {
    static L: OnceLock<Land> = OnceLock::new();
    L.get_or_init(|| {
        #[cfg(not(test))]
        let text = include_str!("../../../../../assets/maps/hullfall/land.ron");
        #[cfg(test)]
        let text =
            &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets/maps/hullfall/land.ron"))
                .expect("land.ron");
        ron::from_str(text).expect("land.ron is what the plan's script writes")
    })
}

/// The scar's length, first touch to the gorge's rim.
pub const SCAR_LEN: f32 = 868.0;
/// The scar's half width to its crest along it: a graze, the tail's trench, the burning middle, the long bed of the hall
/// and the hub, the neck, and the nose's.
const WIDTH: [(f32, f32); 9] = [
    (0.0, 8.0),
    (50.0, 40.0),
    (150.0, 44.0),
    (235.0, 38.0),
    (320.0, 60.0),
    (590.0, 66.0),
    (655.0, 46.0),
    (735.0, 60.0),
    (868.0, 56.0),
];
/// The scar's floor along it.
const FLOOR: [(f32, f32); 7] =
    [(0.0, 0.0), (50.0, -4.0), (150.0, -5.0), (235.0, -3.0), (320.0, -5.0), (590.0, -5.0), (868.0, -3.0)];
/// The run of its walls, and the crest's height over the land outside.
const WALL: f32 = 13.0;
const BERM: f32 = 4.0;
/// Where the scar ran off the straight between the pieces: from, to, how far south-east (m).
const SWINGS: [(f32, f32, f32); 2] = [(150.0, 322.0, 16.0), (590.0, 730.0, -14.0)];

/// The gorge: its floor's and its rim's half width, its floor, the river's bed and the water.
pub const GORGE: (f32, f32) = (16.0, 21.0);
pub const GORGE_Z: f32 = -12.0;
pub const BED_Z: f32 = -13.0;
pub const WATER_Z: f32 = -12.2;
pub const RIVER_HW: f32 = 7.0;

/// A road's half width.
pub const ROAD_HW: f32 = 3.0;
/// The steepest a road climbs (rise over run).
const GRADE: f32 = 0.3;
/// Over how many metres a place's level runs out into the land.
const PAD_RUN: f32 = 24.0;
/// From a bridge's middle to past its ramps.
const BRIDGE_R: f32 = 38.0;

fn table(t: &[(f32, f32)], x: f32) -> f32 {
    let i = t.partition_point(|p| p.0 < x).clamp(1, t.len() - 1);
    let ((a, u), (b, v)) = (t[i - 1], t[i]);
    u + (v - u) * smooth(a, b, x)
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// Along the scar toward the nose, and across it to the ship's port (south-east).
pub fn along() -> Vec2 {
    Vec2::new(-0.829, -0.559).normalize()
}

fn swing(s: f32) -> f32 {
    let one = |&(a, b, out): &(f32, f32, f32)| {
        if s > a && s < b { out * (std::f32::consts::PI * (s - a) / (b - a)).sin().powi(2) } else { 0.0 }
    };
    SWINGS.iter().map(one).sum()
}

/// The point `s` metres along the scar and `t` across from its middle.
pub fn q(s: f32, t: f32) -> Vec2 {
    let d = along();
    land().scar_from + d * s + d.perp() * (t + swing(s))
}

/// The inverse of [`q`].
pub fn st(p: Vec2) -> (f32, f32) {
    let (d, r) = (along(), p - land().scar_from);
    let s = r.dot(d);
    (s, r.dot(d.perp()) - swing(s))
}

/// The scar's half width to its crest on one side: ragged, no two stretches alike.
pub fn scar_edge(s: f32, side: f32) -> f32 {
    table(&WIDTH, s) + 9.0 * (wander(s, if side < 0.0 { 0.37 } else { 1.91 }) - 0.4) * smooth(0.0, 60.0, s)
}

pub fn scar_floor(s: f32) -> f32 {
    table(&FLOOR, s)
}

/// Where a part of the ship lies: `s` along the scar of its frame's x = 0, how far it slewed (degrees, to port), and its
/// deck's height over the scar's floor there.
fn lies(part: Part) -> (f32, f32, f32) {
    match part {
        // the nose ran on alone and pushed its bow up on the earth ahead of it: it looks out over the gorge
        Part::Cockpit | Part::SkinNose | Part::Crew | Part::SkinCrew => (812.0, 2.0, 7.0),
        // the tail came down first and stayed where it struck, its drives half in the earth
        Part::Tail | Part::SkinTail => (42.0, -3.0, 0.6),
        // the hub and its store swung as the hall let go of them
        Part::Hub | Part::Storage | Part::SkinHub => (466.0, -4.0, 0.6),
        _ => (324.0, 3.0, 0.6),
    }
}

/// The frame of a part of the ship in the map. Its lean is in the part's own model.
pub fn frame(part: Part) -> Frame {
    let (s, yaw, up) = lies(part);
    let u = Vec2::from_angle(yaw.to_radians()).rotate(along());
    let o = q(s, 0.0) + u * part.along();
    Frame { o: o.extend(scar_floor(s) + up), u: u.extend(0.0), v: u.perp().extend(0.0), w: Vec3::Z }
}

/// Where the ship tore: the ground there comes up to her deck, which leans with her, so you walk in. The part, the x of
/// the tear, which way is out, and the half width.
const MOUTHS: [(Part, f32, f32, f32); 7] = [
    (Part::Hub, 7.5, -1.0, 34.0),
    (Part::CryoD, 33.0, 1.0, 26.0),
    // the torn cabins: up to the lowest deck's edge
    (Part::SkinHub, 118.2, 1.0, 38.0),
    (Part::SkinCryo, -2.2, -1.0, 24.0),
    (Part::SkinCrew, -2.2, -1.0, 34.0),
    (Part::SkinTail, 106.6, 1.0, 22.0),
    // in under the cowl, up to the drives' bells
    (Part::Tail, 36.0, -1.0, 20.0),
];

/// What the ground is made from.
pub struct Ground {
    /// Under the ship: the height her lowest plate leaves the ground (m), in cells of the field.
    beds: Vec<f32>,
    nx: usize,
    /// The places' middles, how wide each is level, and at what height; the first `yards` are the middle places.
    pads: Vec<(Vec2, f32, f32)>,
    yards: usize,
    /// Where a bridge carries a road over the gorge, and how high the road lies at both its ends.
    crossings: Vec<(Vec2, f32)>,
}

const CELL: f32 = 1.0;
/// How far under her plates the ground stays.
const GAP: f32 = 0.35;

fn size() -> (usize, usize) {
    let (x0, y0, x1, y1) = land().area;
    ((x1 - x0) as usize + 1, (y1 - y0) as usize + 1)
}

fn at(i: usize, j: usize) -> Vec2 {
    let a = land().area;
    Vec2::new(a.0 + i as f32 * CELL, a.1 + j as f32 * CELL)
}

/// The ship's solids, where they lie in the map.
pub fn ship() -> CollisionWorld {
    let mut all = Vec::new();
    for p in Part::ALL {
        pieces(p, frame(p), &mut all);
    }
    let mut w = CollisionWorld::default();
    for p in &all {
        w.push(p.brush());
    }
    w.build_index();
    w
}

/// Outside one of her tears, where the earth is thrown up to the torn edge of the deck and over the shreds of plate below.
fn outside_a_tear(p: Vec2) -> bool {
    MOUTHS.iter().any(|&(part, x, way, half)| {
        let f = frame(part);
        let r = f.local(p.extend(f.o.z));
        (0.0..18.0).contains(&((r.x - x) * way)) && r.y.abs() < half
    })
}

impl Ground {
    pub fn new() -> Self {
        let (nx, ny) = size();
        let l = land();
        let mut me = Self { beds: vec![f32::INFINITY; nx * ny], nx, pads: Vec::new(), yards: 0, crossings: Vec::new() };
        let of = |kind| l.places.iter().filter(move |p| p.kind == kind);
        let ends =
            |at: Vec2| (0..16).map(move |i| at + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * 28.0);
        me.crossings = of(Busy::Small)
            .filter(|p| river_dist(&l.river, p.at).0 < 2.0 && l.roads.iter().any(|r| polyline_dist(r, p.at) < 2.0))
            .map(|p| (p.at, ends(p.at).map(|q| me.land_at(q)).fold(f32::NEG_INFINITY, f32::max)))
            .collect();
        // the yards first: the roads run to them, and the small places lie by the roads. One close to a bridge lies no
        // further above or below it than the road between them can climb
        let level = |p: &Place| {
            me.crossings.iter().fold(me.land_at(p.at), |z, &(c, bridge)| {
                let climb = GRADE * (p.at.distance(c) - p.r - PAD_RUN - BRIDGE_R).max(0.0);
                z.clamp(bridge - climb, bridge + climb)
            })
        };
        me.pads = of(Busy::Middle).map(|p| (p.at, p.r, level(p))).collect();
        me.yards = me.pads.len();
        let small: Vec<_> = of(Busy::Small).map(|p| (p.at, p.r, me.with_roads(p.at))).collect();
        me.pads.extend(small);
        me.dig(nx, ny);
        me
    }

    /// Finds the lowest plate of the ship over every cell, by looking up from far under her.
    fn dig(&mut self, nx: usize, ny: usize) {
        let w = ship();
        let a = land().area;
        let (s0, s1, half) = (40.0, 890.0, 60.0);
        let mut low = vec![f32::INFINITY; nx * ny];
        for s in [s0, s1] {
            debug_assert!(q(s, 0.0).x > a.0);
        }
        for j in 0..ny {
            for i in 0..nx {
                let p = at(i, j);
                let (s, t) = st(p);
                if s < s0 || s > s1 || t.abs() > half || outside_a_tear(p) {
                    continue;
                }
                let (from, to) = (Vec3::new(p.x, -60.0, -p.y), Vec3::new(p.x, 60.0, -p.y));
                let hit = w.trace_box(from, to, Vec3::new(0.5, 0.02, 0.5));
                if hit.hit() {
                    low[j * nx + i] = hit.end.y;
                }
            }
        }
        // a cell's ground runs on to its neighbours: the lowest of them all
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                if outside_a_tear(at(i, j)) {
                    continue;
                }
                let near = (0..9).map(|k| low[(j + k / 3 - 1) * nx + i + k % 3 - 1]);
                self.beds[j * nx + i] = near.fold(f32::INFINITY, f32::min);
            }
        }
    }

    /// The land before anything was built or fell on it: the plan's hills and the rolls between them.
    fn land_at(&self, p: Vec2) -> f32 {
        let l = land();
        let hills: f32 = l.hills.iter().map(|h| h.h * (-((p - h.at) / h.reach).length_squared()).exp()).sum();
        let wave = |turn: f32, len: f32, phase: f32| (p.dot(Vec2::from_angle(turn)) / len + phase).sin();
        let rolls = 2.4 * (wave(0.4, 29.0, 1.1) + 0.72 * wave(1.9, 21.0, 4.0) + 0.5 * wave(2.9, 13.5, 2.2))
            + 0.5 * wave(1.1, 7.0, 0.4) * wave(2.3, 9.0, 1.0);
        let (d, _) = river_dist(&l.river, p);
        // a gully every 140 m or so, down to the river
        let line = (p.y / 45.0 + 0.6 * (p.x / 37.0).sin() + 0.4 * (p.x / 83.0 + 1.0).sin()).sin().abs();
        let gully = -2.8 * (1.0 - line).powi(3) * (1.0 - smooth(120.0, 220.0, d)) * smooth(35.0, 90.0, d);
        let (s, t) = st(p);
        // how far out of the scar, beside it or past either end: the hills come back over the same distance all round
        let beside = t.abs() - table(&WIDTH, s.clamp(0.0, SCAR_LEN));
        let by_scar = smooth(8.0, 40.0, beside.max(-s).max(s - 880.0));
        (hills + rolls + gully) * by_scar * smooth(GORGE.1 + 4.0, GORGE.1 + 60.0, d)
    }

    /// How far from the scar's middle, over its half width to the crest: under 1 inside it. And the wall's place, 0 at the
    /// floor's edge, 1 at the crest.
    pub fn scar_at(p: Vec2) -> Option<(f32, f32)> {
        let (s, t) = st(p);
        if !(-30.0..SCAR_LEN + 22.0).contains(&s) {
            return None;
        }
        let sc = s.clamp(0.0, SCAR_LEN);
        let out = if s < 0.0 { t.hypot(s * 2.5) } else { t.abs() };
        let crest = scar_edge(sc, t.signum());
        Some((out - crest, (out - (crest - WALL).max(2.0)) / (crest - (crest - WALL).max(2.0))))
    }

    /// The height of a road at a point of it: the land's, but it comes to each yard and each bridge on its level and climbs to it
    /// no steeper than `GRADE`.
    fn road_at(&self, p: Vec2) -> f32 {
        let (mut low, mut high) = (f32::NEG_INFINITY, f32::INFINITY);
        let yards = self.pads[..self.yards].iter().copied();
        for (c, r, z) in yards.chain(self.crossings.iter().map(|&(c, z)| (c, BRIDGE_R, z))) {
            let climb = GRADE * (p.distance(c) - r).max(0.0);
            (low, high) = (low.max(z - climb), high.min(z + climb));
        }
        self.land_at(p).max(low).min(high)
    }

    /// The land with the roads cut into it, level across; the deeper the cut, the further back its sides.
    fn with_roads(&self, p: Vec2) -> f32 {
        let z = self.land_at(p);
        let on = land().roads.iter().map(|r| nearest(r, p)).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        let Some((on, d)) = on.map(|q| (q, q.distance(p))).filter(|(_, d)| *d < 70.0) else {
            return z;
        };
        let road = self.road_at(on);
        lerp(road, z, smooth(ROAD_HW, ROAD_HW + 7.0 + 1.5 * (z - road).abs(), d))
    }

    /// The ground's height at a point of the plan, before the ship's bed is dug.
    pub fn open_height(&self, p: Vec2) -> f32 {
        let l = land();
        // each place on a level of its own
        let mut z = self.with_roads(p);
        for &(c, r, pz) in &self.pads {
            z = lerp(pz, z, smooth(0.0, PAD_RUN, p.distance(c) - r));
        }
        if let Some((past, wall)) = Self::scar_at(p) {
            let (s, t) = st(p);
            let sc = s.clamp(0.0, SCAR_LEN);
            let crest = BERM * smooth(10.0, 90.0, sc) * (0.6 + 0.9 * wander(sc * 1.7, t.signum() + 3.5));
            // no berm where a road comes to the scar
            let road = l.roads.iter().map(|r| polyline_dist(r, p)).fold(f32::INFINITY, f32::min);
            let crest = z + crest * smooth(5.0, 13.0, road);
            let floor = scar_floor(sc) + 0.5 * (wander(sc * 2.3, t * 0.05) - 0.5);
            z = if past < 0.0 {
                let k = wall.clamp(0.0, 1.0);
                lerp(floor, crest, 0.75 * k + 0.25 * k * k)
            } else {
                let thrown = 12.0 + 18.0 * wander(sc * 0.8, t.signum() + 7.0).powi(2);
                lerp(crest, z, smooth(0.0, thrown, past))
            };
        }
        // the Listener's crater
        if let Some(c) = l.places.iter().find(|p| p.name == "THE LISTENER") {
            let r = p.distance(c.at);
            let rim = 2.0;
            z = if r < 20.0 {
                -6.0
            } else if r < 35.0 {
                lerp(-6.0, rim, (r - 20.0) / 15.0)
            } else {
                lerp(rim, z, smooth(35.0, 52.0, r))
            };
        }
        // the ground at the ship's tears
        for (part, x, way, half) in MOUTHS {
            let f = frame(part);
            let r = f.local(p.extend(f.o.z));
            let out = (r.x - x) * way;
            if (-3.0..18.0).contains(&out) && r.y.abs() < half + 8.0 {
                let deck = f.o.z + r.y * 5f32.to_radians().tan() - 0.08;
                let k = (1.0 - smooth(3.0, 18.0, out)) * (1.0 - smooth(half, half + 8.0, r.y.abs()));
                z = lerp(z, deck, k);
            }
        }
        // the gorge
        let (d, _) = river_dist(&l.river, p);
        if d < GORGE.1 {
            let g = if d < RIVER_HW {
                BED_Z
            } else if d < GORGE.0 {
                lerp(BED_Z, GORGE_Z, ((d - RIVER_HW) / 1.5).min(1.0))
            } else {
                lerp(GORGE_Z, z, (d - GORGE.0) / (GORGE.1 - GORGE.0))
            };
            z = z.min(g);
        }
        z
    }

    /// The height field over the whole land, its rows shared out over a few threads.
    pub fn field(&self) -> Heightfield {
        let (nx, ny) = size();
        let mut h = vec![0.0f32; nx * ny];
        std::thread::scope(|sc| {
            for (n, rows) in h.chunks_mut(nx * ny.div_ceil(4)).enumerate() {
                sc.spawn(move || {
                    for (k, z) in rows.iter_mut().enumerate() {
                        let c = n * nx * ny.div_ceil(4) + k;
                        let open = self.open_height(at(c % self.nx, c / self.nx));
                        *z = open.min(self.beds[c] - GAP);
                    }
                });
            }
        });
        let a = land().area;
        Heightfield::new([a.0, a.1], CELL, nx, ny, h, |_| false).expect("a valid height field")
    }
}

impl Default for Ground {
    fn default() -> Self {
        Self::new()
    }
}

/// The point of a road nearest to `p`.
fn nearest(road: &[Vec2], p: Vec2) -> Vec2 {
    river_dist(road, p).1
}

/// The land's height field, built once.
pub fn field() -> &'static Arc<Heightfield> {
    static F: OnceLock<Arc<Heightfield>> = OnceLock::new();
    F.get_or_init(|| Arc::new(Ground::new().field()))
}

/// The ground's height at design (x, y).
pub fn ground(p: Vec2) -> f32 {
    field().height_at(Vec3::new(p.x, 0.0, -p.y)).unwrap_or(0.0)
}

/// A steady 0..1 for a grid cell.
fn dice(i: i32, j: i32, salt: u32) -> f32 {
    let mut h =
        (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// How far the fire of her middle's fuel ran into the woods: 1 beside the scar there, 0 past it.
pub fn burnt(p: Vec2) -> f32 {
    let (s, t) = st(p);
    let past = t.abs() - table(&WIDTH, s.clamp(0.0, SCAR_LEN));
    let far =
        95.0 * smooth(120.0, 180.0, s) * (1.0 - smooth(270.0, 340.0, s)) * (0.4 + wander(s * 1.3, t.signum() + 2.0));
    if far < 1.0 { 0.0 } else { 1.0 - smooth(far * 0.8, far, past) }
}

/// The forest: thickets and glades, burnt snags where the fire ran, trees snapped off along the scar. None on a road, in
/// the gorge, or where a place, a find, a start or a way out stands.
pub fn trees() -> &'static [Tree] {
    static T: OnceLock<Vec<Tree>> = OnceLock::new();
    T.get_or_init(|| {
        const STEP: f32 = 6.5;
        let l = land();
        let (x0, y0, x1, y1) = l.area;
        let clear: Vec<(Vec2, f32)> = l
            .places
            .iter()
            .filter(|p| p.kind != Busy::Hot)
            .map(|p| (p.at, p.r + 2.0))
            .chain(l.places.iter().filter(|p| p.name == "THE LISTENER").map(|p| (p.at, 50.0)))
            .chain(l.exits.iter().map(|e| (e.at, 9.0)))
            .chain(l.starts.iter().map(|&p| (p, 5.0)))
            .chain(l.finds.iter().map(|&p| (p, 2.5)))
            .collect();
        let mut out = Vec::new();
        for j in 1..((y1 - y0) / STEP) as i32 {
            for i in 1..((x1 - x0) / STEP) as i32 {
                let d = |salt| dice(i, j, salt);
                let p =
                    Vec2::new(x0, y0) + Vec2::new(i as f32 + 0.8 * (d(1) - 0.5), j as f32 + 0.8 * (d(2) - 0.5)) * STEP;
                // thickets with glades between them
                let thick = 0.6 * patches(p, 62.0, 3) + 0.4 * patches(p, 23.0, 5);
                if d(3) > ((thick - 0.28) * 2.4).clamp(0.04, 0.82) {
                    continue;
                }
                if clear.iter().any(|&(c, r)| p.distance_squared(c) < r * r)
                    || l.roads.iter().any(|r| polyline_dist(r, p) < ROAD_HW + 2.5)
                    || river_dist(&l.river, p).0 < GORGE.1 + 2.0
                {
                    continue;
                }
                let past = Ground::scar_at(p).map_or(f32::INFINITY, |s| s.0);
                if past < 3.0 {
                    continue;
                }
                let fire = burnt(p) > 0.3 + 0.4 * d(4);
                let snapped = !fire && past < 26.0 && d(5) < 0.75 * (1.0 - past / 26.0);
                out.push(Tree {
                    at: p.extend(ground(p) - 0.05),
                    burnt: fire,
                    kind: if fire { TreeKind::Snag } else { TreeKind::Old },
                    seed: d(6),
                    row_deg: 0.0,
                    snap_m: if snapped { 1.2 + 2.6 * d(7) } else { 0.0 },
                });
            }
        }
        out
    })
}

/// What lies between the trees and is solid: a tree thrown over with its roots, a boulder, an old log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LitterKind {
    Thrown,
    Rock,
    Log,
}

#[derive(Debug, Clone, Copy)]
pub struct Litter {
    pub kind: LitterKind,
    pub at: Vec3,
    /// The ground's up where it lies.
    pub up: Vec3,
    /// Design radians.
    pub yaw: f32,
    /// Which of its kind's models.
    pub pick: u32,
}

/// The forest's litter, clear of the roads, the places and the trees: thrown trees thick beside the scar, their tops away
/// from it; boulders and logs all over.
pub fn litter() -> &'static [Litter] {
    static L: OnceLock<Vec<Litter>> = OnceLock::new();
    L.get_or_init(|| {
        const STEP: f32 = 17.0;
        let l = land();
        let (x0, y0, x1, y1) = l.area;
        let mut near: std::collections::HashMap<(i32, i32), Vec<Vec2>> = Default::default();
        let cell = |p: Vec2| ((p.x / 8.0).floor() as i32, (p.y / 8.0).floor() as i32);
        for t in trees() {
            near.entry(cell(t.at.truncate())).or_default().push(t.at.truncate());
        }
        let room = |p: Vec2| {
            let (i, j) = cell(p);
            (-1..=1)
                .flat_map(|a| (-1..=1).map(move |b| (i + a, j + b)))
                .filter_map(|c| near.get(&c))
                .flatten()
                .map(|t| t.distance(p))
                .fold(9.0, f32::min)
        };
        let mut out = Vec::new();
        for j in 1..((y1 - y0) / STEP) as i32 {
            for i in 1..((x1 - x0) / STEP) as i32 {
                let d = |salt: u32| dice(i, j, 90 + salt);
                let p =
                    Vec2::new(x0, y0) + Vec2::new(i as f32 + 0.9 * (d(1) - 0.5), j as f32 + 0.9 * (d(2) - 0.5)) * STEP;
                let past = Ground::scar_at(p).map_or(f32::INFINITY, |s| s.0);
                let kind = match d(3) {
                    _ if past < 4.0 => continue,
                    x if past < 34.0 && x < 0.55 => LitterKind::Thrown,
                    x if x < 0.03 => LitterKind::Thrown,
                    x if x < 0.30 => LitterKind::Rock,
                    x if x < 0.48 => LitterKind::Log,
                    _ => continue,
                };
                let (r, long) = match kind {
                    LitterKind::Thrown => (2.4, 14.0),
                    LitterKind::Rock => (1.6, 0.0),
                    LitterKind::Log => (1.0, 2.6),
                };
                let (s, side) = st(p);
                let away = (q(s, side + side.signum()) - p).normalize_or_zero() + along() * 0.6;
                let yaw = if past < 34.0 { away.to_angle() + 0.9 * (d(4) - 0.5) } else { d(4) * std::f32::consts::TAU };
                let to = Vec2::from_angle(yaw);
                let line = [p - to * if kind == LitterKind::Log { long } else { 0.0 }, p, p + to * long];
                let shut = line.iter().any(|&a| {
                    l.roads.iter().any(|r| polyline_dist(r, a) < ROAD_HW + 2.5)
                        || river_dist(&l.river, a).0 < GORGE.1 + 3.0
                        || l.places.iter().any(|c| c.kind != Busy::Hot && c.at.distance(a) < c.r + 2.0)
                        || l.exits.iter().any(|e| e.at.distance(a) < 9.0)
                        || l.starts.iter().chain(&l.finds).any(|&c| c.distance(a) < 5.0)
                }) || room(p) < r;
                if shut {
                    continue;
                }
                // it lies along the ground
                let h = |a: Vec2| ground(a);
                let (fore, wide) = (long.max(1.0), Vec2::new(-to.y, to.x));
                let (a, b) = (p - to * if kind == LitterKind::Log { fore } else { 0.0 }, p + to * fore);
                let u = (b - a).extend(h(b) - h(a)).normalize();
                let v = (wide * 2.0).extend(h(p + wide) - h(p - wide)).normalize();
                let up = u.cross(v).normalize();
                if up.z < 0.86 {
                    continue;
                }
                let z = if kind == LitterKind::Log { 0.5 * (h(a) + h(b)) } else { h(p) };
                out.push(Litter { kind, at: p.extend(z - 0.03), up, yaw, pick: (d(6) * 16.0) as u32 });
            }
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing of the ship is under the earth: every place to search and every lamp in her stands clear of the ground.
    #[test]
    fn no_earth_comes_up_through_her_decks() {
        let mut buried = Vec::new();
        for part in Part::ALL {
            let f = frame(part);
            let d = part.data();
            for (kind, p) in d.loot.iter().map(|l| (&l.kind, l.at)).chain(d.lamps.iter().map(|l| (&l.kind, l.at))) {
                let p = f.p(p);
                let g = ground(p.truncate());
                if g > p.z + 0.15 {
                    buried.push(format!("{} {kind} at {p}: {:.1} m under", part.name(), g - p.z));
                }
            }
        }
        assert!(buried.is_empty(), "{}:\n{}", buried.len(), buried.join("\n"));
    }

    /// You can walk from the scar into the hub and into the sleepers' hall.
    #[test]
    fn the_ground_meets_the_deck_at_each_tear() {
        for (part, x, way, half) in MOUTHS {
            let f = frame(part);
            for k in -2..=2 {
                let y = half * 0.3 * k as f32;
                let p = f.p(Vec3::new(x + way * 3.5, y, 0.0));
                let deck = f.o.z + y * 5f32.to_radians().tan();
                let g = ground(p.truncate());
                assert!((g - deck).abs() < 0.6, "{}: ground {g:.2}, deck {deck:.2} at y {y}", part.name());
            }
        }
    }

    /// The nose hangs over the gorge and the ship stands high over the land beside her.
    #[test]
    fn she_lies_where_the_plan_has_her() {
        let l = land();
        let nose = frame(Part::Cockpit).p(Vec3::new(57.0, 0.0, 0.0)).truncate();
        assert!(river_dist(&l.river, nose).0 < 34.0, "{}", river_dist(&l.river, nose).0);
        let hub = frame(Part::Hub).p(Vec3::new(58.0, 0.0, 0.0));
        assert!(hub.truncate().distance(l.places[1].at) < l.places[1].r + 20.0, "{hub}");
        let (gap, _) = st(frame(Part::CryoD).p(Vec3::new(34.0, 0.0, 0.0)).truncate());
        let (hub, _) = st(frame(Part::Hub).o.truncate());
        assert!((15.0..60.0).contains(&(hub - gap)), "{gap} {hub}");
    }

    /// Every start, way out, find and place stands inside the map, on ground a player can stand on.
    #[test]
    fn everything_on_the_plan_stands_on_walkable_ground() {
        let l = land();
        let mut bad = Vec::new();
        let named = l.places.iter().filter(|p| p.kind != Busy::Hot).map(|p| (p.name.as_str(), p.at));
        let all = named
            .chain(l.exits.iter().map(|e| (e.name.as_str(), e.at)))
            .chain(l.starts.iter().map(|p| ("a start", *p)))
            .chain(l.finds.iter().map(|p| ("a find", *p)));
        for (n, p) in all {
            let g = |d: Vec2| ground(p + d);
            let slope = Vec2::new(g(Vec2::X) - g(-Vec2::X), g(Vec2::Y) - g(-Vec2::Y)).length() / 2.0;
            if slope > 0.75 || p.x < l.area.0 + 5.0 || p.x > l.area.2 - 5.0 {
                bad.push(format!("{n} at {p}: slope {slope:.2}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
