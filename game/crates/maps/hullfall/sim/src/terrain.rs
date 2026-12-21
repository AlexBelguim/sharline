//! HULLFALL's ground: one height field over the play area (1 m cells), built from the layout's numbers: the forest
//! floor with its gentle rolls, the north ridge, the impact scar with its berms (each side as high as what pushed
//! it, with three dozer cuts), the river gorge, the Listener's crater and the earth banked against the hull sections
//! ([`Apron`]); and the small marks people and the fall left (STORY_LAYOUT 10, 14): the Furrow's spoil heaps, the
//! Haul Road's ditches, the West Bank Track's washout, the fin's skip gouges, the deadman's drag gouges.

use super::layout::*;
use super::story::{Story, Yard, line, v};
use crate::movement::collision::Heightfield;
use glam::{Vec2, Vec3};
use std::sync::{Arc, OnceLock};

/// The field's cell (m).
pub const CELL: f32 = 1.0;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let k = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// A hull section's floor, for the earth around it: the frame of its floor's top (local z = 0), the floor's extent
/// in that frame and how deep its bottom reaches under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apron {
    pub frame: super::geom::Frame,
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub depth: f32,
    /// How far out from the floor's edge the ground stays level with it before it banks (m): out past the hull's
    /// skin.
    pub shelf: f32,
}

impl Apron {
    /// The floor-top height over design point (x, y), and the local (x, y) there.
    fn floor_at(&self, p: Vec2) -> (f32, Vec2) {
        let f = &self.frame;
        let w = f.w;
        let z = f.o.z - (w.x * (p.x - f.o.x) + w.y * (p.y - f.o.y)) / w.z;
        let l = f.local(p.extend(z));
        (z, Vec2::new(l.x, l.y))
    }

    /// How far `p` is from the floor's edge (0 under the hull).
    fn dist(&self, p: Vec2) -> f32 {
        let (_, l) = self.floor_at(p);
        l.distance(Vec2::new(l.x.clamp(self.x.0, self.x.1), l.y.clamp(self.y.0, self.y.1)))
    }

    /// The ground at `p` given the ground `h` there without the hull: under the hull, just below its bottom; beside
    /// it, banked or dug so the floor's edge is level with the ground and the bank is walkable.
    fn shape(&self, p: Vec2, h: f32) -> f32 {
        let (z, l) = self.floor_at(p);
        let inside = l.x >= self.x.0 && l.x <= self.x.1 && l.y >= self.y.0 && l.y <= self.y.1;
        if inside {
            // inside the bottom plate, just under the floor, so the ground meets the floor's edge (the field's 1 m
            // triangles span the edge)
            return z - 0.05;
        }
        let c = Vec2::new(l.x.clamp(self.x.0, self.x.1), l.y.clamp(self.y.0, self.y.1));
        let d = l.distance(c);
        if d > 16.0 + self.shelf {
            return h;
        }
        let e = self.frame.p(c.extend(0.0)).z - 0.05;
        // a shelf level with the floor's edge, then the bank
        let d = (d - self.shelf).max(0.0);
        h.clamp(e - 0.7 * d, e + 0.65 * d)
    }
}

/// The berms' height over the forest floor along s, north (t < 0) and south-east (t > 0) of the scar: nothing at
/// the first touch, 2 m along the Ember Field, 3 m north and 5 m south-east at the holds (they rolled that way and
/// shoved the earth out), 4 m at the Furrow (STORY_LAYOUT 10).
pub const BERM_NORTH: [(f32, f32); 9] = [
    (0.0, 0.0),
    (30.0, 0.5),
    (100.0, 2.0),
    (245.0, 2.0),
    (270.0, 3.0),
    (434.0, 3.0),
    (460.0, 4.0),
    (560.0, 4.0),
    (650.0, 3.0),
];
pub const BERM_SOUTH: [(f32, f32); 9] = [
    (0.0, 0.0),
    (30.0, 0.5),
    (100.0, 2.0),
    (245.0, 2.0),
    (270.0, 5.0),
    (434.0, 5.0),
    (460.0, 4.0),
    (560.0, 4.0),
    (650.0, 3.0),
];
/// The three dozer cuts through the berms, where the claim's tracks come in: (s, side: -1 north, 1 south), 8 m wide
/// at the bottom and easing out over 4 m more. The North Gate's (the Recovery Track), the Tail's (the Tail Spur) and
/// the junction's opposite the crater (the Junction Cut).
pub const DOZER_CUTS: [(f32, f32); 3] = [(262.0, -1.0), (22.0, -1.0), (420.0, 1.0)];
pub const DOZER_CUT_HW: f32 = 4.0;
/// The Furrow's spoil heaps, where the crew dug under the stern for the cribbing: (s, t, radius, height).
pub const SPOIL_HEAPS: [(f32, f32, f32, f32); 3] =
    [(540.0, -17.0, 5.0, 1.5), (548.0, 18.0, 5.5, 1.6), (532.0, 15.0, 4.5, 1.3)];
/// The Haul Road's ditches: their depth, how far out from the road's edge their bottom is, their half width.
pub const DITCH: (f32, f32, f32) = (0.8, 0.9, 0.8);
/// The West Bank Track's washout: where, its half width across the track, its depth, its half length along the gully.
pub const WASHOUT: (Vec2, f32, f32, f32) = (Vec2::new(93.0, 400.0), 3.5, 1.6, 12.0);
/// The fin's skip gouges (at `story.ron` `fin_gouges`): half length along the skip, half width, depth.
pub const GOUGE: (f32, f32, f32) = (5.0, 2.0, 0.8);
/// The deadman's drag gouges: two ruts behind the tractor (away from the Bow), from and to (m behind it), apart, deep.
pub const DRAG: (f32, f32, f32, f32) = (2.5, 8.5, 1.2, 0.35);

/// How much higher the berm stands on the outside of a bend, where the earth was ploughed out (m).
pub const BERM_OUTSIDE: f32 = 1.6;
/// The steepest a scar wall gets (degrees, at its top): under the 46 a boot holds on, so every wall can be climbed.
pub const WALL_MAX_DEG: f32 = 42.0;
/// How much of a wall's rise comes late: 0 a plain ramp, more a wall that starts gently at the floor (the earth that
/// slid down it) and steepens to its crest.
pub const WALL_SAG: f32 = 0.22;

/// The berm's height over the forest floor at (s, t), its dozer cuts taken out. No two stretches of it are alike:
/// it stands up to a third higher or lower than the plan's table along its length, and higher on the outside of a
/// bend.
pub fn berm(s: f32, t: f32) -> f32 {
    let side = if t < 0.0 { -1.0 } else { 1.0 };
    let table: &[(f32, f32)] = if side < 0.0 { &BERM_NORTH } else { &BERM_SOUTH };
    let sc = s.clamp(0.0, 650.0);
    let mut b = table_at(table, sc) * (0.65 + 0.7 * wander(sc * 1.7, if side < 0.0 { 2.6 } else { 4.4 }));
    b += BERM_OUTSIDE * (side * bend_outside(sc)).max(0.0) * ((sc - 30.0) / 40.0).clamp(0.0, 1.0);
    for (sc, cs) in DOZER_CUTS {
        if cs == side {
            b *= smoothstep(DOZER_CUT_HW, DOZER_CUT_HW + 4.0, (s - sc).abs());
        }
    }
    b
}

fn table_at(table: &[(f32, f32)], x: f32) -> f32 {
    if x <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    table[table.len() - 1].1
}

/// How far out from the crest the thrown earth runs at `s` on `side` (m): the plan's berm fall in most places, two
/// or three times that where a tongue of it was flung.
pub fn thrown(s: f32, side: f32) -> f32 {
    let k = wander(s * 0.8, if side < 0.0 { 6.2 } else { 8.9 });
    BERM_FALL * (0.75 + 2.2 * k * k)
}

/// A point's place in the scar's cross-section ([`Shaping::scar_side`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScarSide {
    /// How far from the scar's middle (m): |t| along the scar, the distance round its two ends.
    pub out: f32,
    /// The floor's half width, the half width to the crest, and how far past the crest the thrown earth runs.
    pub floor_hw: f32,
    pub crest_hw: f32,
    pub thrown: f32,
    /// The floor's height and the crest's.
    pub floor_z: f32,
    pub crest_z: f32,
}

impl ScarSide {
    /// Up the wall: 0 at the floor's edge, 1 at the crest (beyond both, out of 0..1).
    pub fn up_wall(&self) -> f32 {
        (self.out - self.floor_hw) / (self.crest_hw - self.floor_hw).max(1.0)
    }
}

/// Everything the ground is shaped by, beyond the layout's constants.
pub struct Shaping {
    pub aprons: Vec<Apron>,
    river: Vec<Vec2>,
    yards: Vec<Yard>,
    haul: Vec<Vec2>,
    /// The other roads (for the ditches' breaks at crossings).
    others: Vec<Vec<Vec2>>,
    west_bank: Vec<Vec2>,
    /// The level pads: the built places' yards and the small places.
    pads: Vec<Pad>,
}

/// The big rolls' height (m, the first of three waves) and the gullies' depth.
const ROLL_M: f32 = 2.4;
const GULLY_M: f32 = 2.6;
/// How far the gorge's rim strays back from its line at most, in bays (m), and how much deeper a gully is where it
/// cuts through the rim: a notch that hangs over the gorge's floor (DIRECTION_LOG 73, 74).
pub const RIM_STRAY: f32 = 7.0;
const NOTCH_M: f32 = 5.0;
/// How far out from a level pad the land comes back to its own height (m).
const PAD_BLEND: f32 = 22.0;

/// A level pad in the rolling ground: a yard or a small place's round, and the height it is levelled at.
struct Pad {
    yard: Option<Yard>,
    at: Vec2,
    r: f32,
    z: f32,
}

impl Pad {
    fn outside(&self, p: Vec2) -> f32 {
        match &self.yard {
            Some(y) => y.outside(p),
            None => (p.distance(self.at) - self.r).max(0.0),
        }
    }
}

impl Shaping {
    pub fn new(aprons: Vec<Apron>) -> Self {
        let s = Story::get();
        let line_of = |n: &str| s.road(n).map(|r| line(&r.line)).unwrap_or_default();
        let mut me = Self {
            aprons,
            river: river(),
            yards: s.yards.clone(),
            haul: line_of("Haul Road"),
            others: s.roads.iter().filter(|r| r.name != "Haul Road").map(|r| line(&r.line)).collect(),
            west_bank: line_of("West Bank Track"),
            pads: Vec::new(),
        };
        let yards = s.yards.iter().map(|y| (Some(y.clone()), v(y.at), 0.0));
        let small = s.small.iter().map(|m| (None, v(m.at), (m.clear_m * 0.6).max(5.0)));
        me.pads = yards.chain(small).map(|(yard, at, r)| Pad { yard, at, r, z: me.rolls(at) }).collect();
        me
    }

    /// The forest floor: the ridge and the rolls, before the scar, the gorge and the crater cut into it.
    pub fn natural(&self, p: Vec2) -> f32 {
        let mut rolls = self.rolls(p);
        // a built yard and a small place stand on level ground, at the height the land has there
        for pad in &self.pads {
            let out = pad.outside(p);
            if out < PAD_BLEND {
                rolls = lerp(pad.z, rolls, smoothstep(0.0, PAD_BLEND, out));
            }
        }
        self.base(p) + rolls
    }

    /// The land's big shapes, which nothing rolls: the north ridge, the spur and the mast's knoll.
    fn base(&self, p: Vec2) -> f32 {
        let fx = smoothstep(250.0, 330.0, p.x);
        let ridge = RIDGE_Z * smoothstep(RIDGE_Y.0, RIDGE_Y.1, p.y) * fx;
        let spur = 4.5 * (-(p.distance(Z4_SPUR) / 22.0).powi(2)).exp();
        let mast = 2.0 * (-(p.distance(MAST) / 20.0).powi(2)).exp();
        ridge + spur + mast
    }

    /// The forest floor's rolls at `p`, without the level pads: rises and hollows a hundred metres and more across,
    /// the small rolls on them, and the gullies that drain to the river. Level along the gorge's rim, along the scar
    /// (its berms are measured from level ground) and round the crater.
    fn rolls(&self, p: Vec2) -> f32 {
        let wave = |turn: f32, len: f32, phase: f32| (p.dot(Vec2::from_angle(turn)) / len + phase).sin();
        let big = ROLL_M * (wave(0.4, 29.0, 1.1) + 0.72 * wave(1.9, 21.0, 4.0) + 0.5 * wave(2.9, 13.5, 2.2));
        let small = 0.8 * (p.x / 47.0 + 0.7).sin() * (p.y / 39.0).cos() + 0.5 * ((p.x + 1.7 * p.y) / 31.0).sin();
        let (dr, _) = river_dist(&self.river, p);
        // a gully every 140 m or so along the river, wandering, deepest a little way back from the rim and gone
        // 200 m from it
        let line = (p.y / 45.0 + 0.6 * (p.x / 37.0).sin() + 0.4 * (p.x / 83.0 + 1.0).sin()).sin().abs();
        let chan = (1.0 - line).powi(3) * (1.0 - smoothstep(120.0, 220.0, dr));
        let gully = -GULLY_M * chan * smoothstep(GORGE_RIM_HW + 20.0, GORGE_RIM_HW + 70.0, dr);
        // where nothing is built, a gully runs on to the rim and cuts a notch in it
        let near = 1.0 - smoothstep(GORGE_RIM_HW + 8.0, GORGE_RIM_HW + 60.0, dr);
        let notch = if near > 0.0 && chan > 0.0 { -NOTCH_M * chan * near * self.open(p) } else { 0.0 };
        let mut mask: f32 = 1.0;
        let (s, t) = st(p);
        if s > -40.0 && s < 700.0 {
            // (level from the widest a scar's edge gets: the crest's height must not depend on the edge it sets)
            mask = mask.min(smoothstep(scar_w(s.max(0.0)) + 12.0, scar_w(s.max(0.0)) + 26.0, t.abs()));
        }
        mask = mask.min(smoothstep(CRATER_OUT_R, CRATER_OUT_R + 25.0, p.distance(crater())));
        let rim = smoothstep(GORGE_RIM_HW + 6.0, GORGE_RIM_HW + 40.0, dr);
        (big + small + gully) * mask.min(rim) + notch * mask
    }

    /// 0 at anything built or dug near `p` (a road, a yard, a small place, thrown wreckage, the scar), 1 from 22 m
    /// off it: where the gorge's rim may stray and a gully may cut it. (0 everywhere until the pads are known.)
    fn open(&self, p: Vec2) -> f32 {
        if self.pads.is_empty() {
            return 0.0;
        }
        let mut d = polyline_dist(&self.haul, p) - 4.0;
        for r in &self.others {
            d = d.min(polyline_dist(r, p) - 3.0);
        }
        for pad in &self.pads {
            d = d.min(pad.outside(p));
        }
        for w in &Story::get().wreckage {
            d = d.min(p.distance(v(w.at)) - 8.0);
        }
        let (s, t) = st(p);
        if s > -40.0 && s < 720.0 {
            d = d.min(t.abs() - scar_w(s.clamp(0.0, 650.0)) - 30.0);
        }
        smoothstep(6.0, 22.0, d)
    }

    /// How far from the river's middle the gorge's cliff tops out at `p`: its line, and bays worn back from it
    /// where nothing is built.
    pub fn rim_hw(&self, p: Vec2) -> f32 {
        let (d, c) = river_dist(&self.river, p);
        if d > GORGE_RIM_HW + RIM_STRAY {
            return GORGE_RIM_HW;
        }
        let bank = if p.x < c.x { 0.83 } else { 2.47 };
        let bay = ((wander(p.y * 0.8 + p.x * 0.35, bank) - 0.3) / 0.7).max(0.0);
        GORGE_RIM_HW + RIM_STRAY * bay * bay * self.open(p)
    }

    /// Where `p` is in the scar's cross-section, if it is along the scar at all: the floor, the wall up to the
    /// berm's crest (each side's own ragged edge, and never nearer the floor than a wall that can be climbed needs),
    /// and the earth thrown out past it.
    pub fn scar_side(&self, p: Vec2) -> Option<ScarSide> {
        let (s, t) = st(p);
        if !(s > -40.0 && s < 670.0) {
            return None;
        }
        let sc = s.clamp(0.0, 650.0);
        let side = if t < 0.0 { -1.0 } else { 1.0 };
        let (floor_z, floor_hw) = (scar_floor(sc), scar_floor_hw(sc));
        let out = if s < 0.0 {
            (t * t + (s * 3.0) * (s * 3.0)).sqrt()
        } else if s > 650.0 {
            (t * t + ((s - 650.0) * 3.0).powi(2)).sqrt()
        } else {
            t.abs()
        };
        let crest_z = self.natural(p) + berm(s, t);
        // wide enough that the wall's top is no steeper than a boot holds
        let run = (1.0 + WALL_SAG) * (crest_z - floor_z).max(0.0) / WALL_MAX_DEG.to_radians().tan();
        let crest_hw = scar_edge(sc, side).max(floor_hw + run);
        Some(ScarSide { out, floor_hw, crest_hw, thrown: thrown(sc, side), floor_z, crest_z })
    }

    /// The ground height at design point `p`.
    pub fn height(&self, p: Vec2) -> f32 {
        let nat = self.natural(p);
        let mut z = nat;

        // the scar: its floor, its walls and the berms thrown up either side
        let (s, t) = st(p);
        if let Some(c) = self.scar_side(p) {
            z = if c.out <= c.floor_hw {
                c.floor_z
            } else if c.out <= c.crest_hw {
                // the wall: gentle at its foot, where the earth slid down, steeper to the crest
                let k = c.up_wall();
                lerp(c.floor_z, c.crest_z, (1.0 - WALL_SAG) * k + WALL_SAG * k * k)
            } else if c.out <= c.crest_hw + c.thrown {
                lerp(c.crest_z, nat, smoothstep(0.0, 1.0, (c.out - c.crest_hw) / c.thrown)).max(nat)
            } else {
                nat
            };
        }

        // the Listener's crater, with the recovery crew's cut through its south rim
        let c = crater();
        let r = p.distance(c);
        if r < CRATER_OUT_R + 2.0 {
            let rim = crater_rim_z();
            let slope = 28f32.to_radians().tan();
            let bowl = if r <= CRATER_FLOOR_R {
                CRATER_FLOOR_Z
            } else if r <= CRATER_RIM_R {
                CRATER_FLOOR_Z + (r - CRATER_FLOOR_R) * slope
            } else {
                lerp(rim, nat, smoothstep(CRATER_RIM_R, CRATER_OUT_R, r))
            };
            z = bowl;
        }
        if p.y < c.y && r < CRATER_OUT_R + 14.0 {
            let dx = (p.x - c.x).abs();
            let k = ((r - CRATER_FLOOR_R) / (CRATER_OUT_R + 10.0 - CRATER_FLOOR_R)).clamp(0.0, 1.0);
            let cut = lerp(CRATER_FLOOR_Z, nat, k) + (dx - CRATER_CUT_HW).max(0.0);
            if r > CRATER_FLOOR_R - 1.0 {
                z = z.min(cut);
            }
        }

        // the earth banked against the hulls (after the scar, before the gorge)
        // (between two hulls each has its say by how near it is, and under a hull only that hull)
        let near: Vec<(f32, f32)> =
            self.aprons.iter().map(|a| (a.dist(p), a.shape(p, z))).filter(|(d, _)| *d < 16.0 + 18.0).collect();
        if !near.is_empty() {
            let w: f32 = near.iter().map(|(d, _)| 1.0 / (d + 1e-3)).sum();
            z = near.iter().map(|(d, h)| h / (d + 1e-3)).sum::<f32>() / w;
        }

        z = self.marks(p, s, t, z);

        // the lip breach's mound, north of the Bow where it rides the rim
        let (lo_s, hi_s, lo_t, hi_t) = (628.0, 645.0, -20.5, -16.4);
        if s > lo_s - 8.0 && s < hi_s + 4.0 && t > lo_t - 8.0 && t < -16.0 {
            let ds = (lo_s - s).max(s - hi_s).max(0.0);
            let dt = (lo_t - t).max(t - hi_t).max(0.0);
            let mound = -0.3 - 0.6 * (ds * ds + dt * dt).sqrt();
            z = z.max(mound);
        }

        // the gorge: cliffs to a gravel floor, the river bed in the middle
        let (d, _) = river_dist(&self.river, p);
        let rim = self.rim_hw(p);
        if d < rim {
            let g = if d < RIVER_HW - 1.0 {
                RIVER_BED_Z
            } else if d < RIVER_HW {
                lerp(RIVER_BED_Z, GORGE_FLOOR_Z, d - (RIVER_HW - 1.0))
            } else if d < GORGE_FLOOR_HW {
                GORGE_FLOOR_Z
            } else {
                lerp(GORGE_FLOOR_Z, z.min(0.0), (d - GORGE_FLOOR_HW) / (rim - GORGE_FLOOR_HW))
            };
            z = z.min(g);
        }
        z
    }

    /// The small marks on the ground: the Furrow's spoil heaps, the Haul Road's ditches, the washout, the fin's
    /// skip gouges, the deadman's drag gouges.
    fn marks(&self, p: Vec2, s: f32, t: f32, mut z: f32) -> f32 {
        let story = Story::get();
        // the spoil heaps on the Furrow's floor
        for (hs, ht, r, h) in SPOIL_HEAPS {
            let d = p.distance(q(hs, ht));
            if d < r {
                let k = 1.0 - (d / r).powi(2);
                z = z.max(scar_floor(s.clamp(0.0, 650.0)) + h * k * k.sqrt());
            }
        }
        let _ = t;
        // the Haul Road's ditches, both sides, broken where another road joins, at the bridge and the yards
        let (deep, out, hw) = DITCH;
        let road_hw = story.road("Haul Road").map_or(3.5, |r| r.width_m * 0.5);
        let d = polyline_dist(&self.haul, p);
        let x = (d - road_hw - out).abs();
        if x < hw
            && self.others.iter().all(|o| polyline_dist(o, p) > 9.0)
            && river_dist(&self.river, p).0 > GORGE_RIM_HW + 10.0
            && self.yards.iter().all(|y| y.outside(p) > 4.0)
        {
            z -= deep * (1.0 - (x / hw).powi(2));
        }
        // the West Bank Track's washout: a gully across the track
        let (c, hw, deep, half) = WASHOUT;
        let r = p - c;
        if r.y.abs() < hw && r.x.abs() < half + 4.0 && polyline_dist(&self.west_bank, p) < half + 4.0 {
            let k = (1.0 - (r.y / hw).powi(2)) * (1.0 - smoothstep(half, half + 4.0, r.x.abs()));
            z -= deep * k;
        }
        // the fin's three skip gouges, in a line back toward the Furrow
        let fin = FIN_STRAY;
        let back = (q(495.0, 0.0) - fin).normalize();
        let (gl, gw, gd) = GOUGE;
        for g in &story.fin_gouges {
            let r = p - v(*g);
            let (a, b) = (r.dot(back) / gl, r.perp_dot(back) / gw);
            let k = 1.0 - a * a - b * b;
            if k > 0.0 {
                z -= gd * k;
            }
        }
        // the deadman's drag gouges: two ruts behind the tractor, away from the Bow's stern it holds
        let dm = v(story.deadman);
        let away = (dm - q(556.0, -10.0)).normalize();
        let (from, to, apart, deep) = DRAG;
        let r = p - dm;
        let (a, b) = (r.dot(away), r.perp_dot(away));
        if a > from - 0.5 && a < to + 0.5 {
            for side in [-1.0, 1.0] {
                let x = (b - side * apart * 0.5).abs();
                if x < 0.4 {
                    let ends = smoothstep(from - 0.5, from + 0.5, a) * (1.0 - smoothstep(to - 0.5, to + 0.5, a));
                    z -= deep * (1.0 - (x / 0.4).powi(2)) * ends;
                }
            }
        }
        z
    }

    /// The height field over the play area.
    pub fn field(&self) -> Heightfield {
        let (x0, y0, x1, y1) = AREA;
        let nx = ((x1 - x0) / CELL).round() as usize + 1;
        let ny = ((y1 - y0) / CELL).round() as usize + 1;
        let mut h = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                h.push(self.height(Vec2::new(x0 + i as f32 * CELL, y0 + j as f32 * CELL)));
            }
        }
        Heightfield::new([x0, y0], CELL, nx, ny, h, |_| false).expect("a valid height field")
    }
}

/// The map's height field, built once.
pub fn field() -> Arc<Heightfield> {
    static FIELD: OnceLock<Arc<Heightfield>> = OnceLock::new();
    FIELD.get_or_init(|| Arc::new(Shaping::new(super::hulls::aprons()).field())).clone()
}

/// The ground height at design (x, y), from the field.
pub fn ground(x: f32, y: f32) -> f32 {
    field().height_at(Vec3::new(x, 0.0, -y)).unwrap_or(0.0)
}
