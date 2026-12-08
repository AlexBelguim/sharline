//! HOLLOW SUN's ground: one height field over the whole map (x 0..1200, y 0..1000, a 2 m grid), built from the
//! gorge's centreline and offsets (layout.py), the mesas' levels, the Anvil, the Neck and the Sentinels; then cut:
//! slot canyons, pads levelled for the buildings, ramps and stairs set into the rock; and holed where a tunnel or a
//! hall runs under the ground (the level adds a floor and a roof there, see [`super::layout`]).
//!
//! The gorge's walls are a 22 degree talus apron and a 78 degree face, so no wall can be walked up: every change of
//! layer is a stair, ramp, chute, zipline or mover (MAP.md 3).

use super::geo::{GorgePos, along, gorge_point, gorge_pos, poly_dist, smoothstep};
use crate::movement::collision::Heightfield;
use glam::Vec2;
use std::sync::{Arc, OnceLock};

/// The map's bounds (design metres) and the grid.
pub const SIZE: (f32, f32) = (1200.0, 1000.0);
pub const CELL: f32 = 2.0;
pub const NX: usize = (SIZE.0 / CELL) as usize + 1;
pub const NY: usize = (SIZE.1 / CELL) as usize + 1;

// ---------------------------------------------------------------------------------------------- the gorge
/// Rim offsets from the centreline (west, east) and the floor's half widths, per river point (layout.py).
pub const RIM_W: [f32; 14] =
    [84.0, 80.0, 92.0, 112.0, 125.0, 130.0, 128.0, 120.0, 112.0, 108.0, 105.0, 100.0, 98.0, 98.0];
pub const RIM_E: [f32; 14] =
    [86.0, 84.0, 96.0, 112.0, 120.0, 122.0, 118.0, 112.0, 108.0, 108.0, 106.0, 102.0, 100.0, 100.0];
pub const FLOOR_W: [f32; 14] = [40.0, 40.0, 40.0, 44.0, 40.0, 70.0, 82.0, 70.0, 46.0, 48.0, 46.0, 42.0, 40.0, 40.0];
pub const FLOOR_E: [f32; 14] = [40.0, 40.0, 44.0, 46.0, 40.0, 36.0, 36.0, 40.0, 50.0, 46.0, 40.0, 38.0, 40.0, 40.0];
/// The river's half width, and how far its bed lies below the water (the Ford is shallower: [`FORD`]).
pub const RIVER_HALF: f32 = 14.0;
pub const BED_DEPTH: f32 = 1.6;
/// The gravel bars stand this far above the water at the bank, a metre more at the foot of the walls.
pub const BAR: f32 = 1.0;

/// A ledge cut into a gorge wall: its middle's offset from the centreline, half width, the `u` range it runs over,
/// and its height.
#[derive(Debug, Clone, Copy)]
pub struct Ledge {
    pub offset: f32,
    pub half: f32,
    pub u0: f32,
    pub u1: f32,
    pub z: f32,
}

/// Swallow Row's ledge on the west wall, and the Shelf (the old haul road) on the east wall.
pub const LEDGE_W: Ledge = Ledge { offset: -64.0, half: 13.0, u0: 0.35, u1: 3.85, z: 42.0 };
pub const LEDGE_E: Ledge = Ledge { offset: 70.0, half: 11.0, u0: 1.62, u1: 6.75, z: 40.0 };

/// The Anvil: a butte in the river's bend, joined to the west ledge by the Neck.
pub const ANVIL: (Vec2, f32, f32, f32) = (Vec2::new(684.0, 398.0), 46.0, 58.0, 56.0);
pub const NECK: [Vec2; 6] = [
    Vec2::new(632.0, 512.0),
    Vec2::new(668.0, 492.0),
    Vec2::new(690.0, 452.0),
    Vec2::new(668.0, 446.0),
    Vec2::new(648.0, 480.0),
    Vec2::new(622.0, 498.0),
];
/// The Neck's level (the ledge's: MAP.md's 40 is the ledge's 42 here, so the two meet without a step).
pub const NECK_Z: f32 = 42.0;
/// The Sentinels: two sandstone fins on the floor (centre, half length, half width, top), turned along the river.
pub const SENTINELS: [(Vec2, f32, f32, f32); 2] =
    [(Vec2::new(605.0, 599.0), 9.0, 3.5, 49.0), (Vec2::new(683.0, 585.0), 10.0, 3.8, 50.0)];
pub const SENTINEL_TURN: f32 = -0.75;

/// The reservoir (water 55, out of bounds) north of the dam, and its bed.
pub const RESERVOIR: [Vec2; 15] = [
    Vec2::new(462.0, 729.0),
    Vec2::new(500.0, 747.0),
    Vec2::new(545.0, 747.0),
    Vec2::new(590.0, 747.0),
    Vec2::new(632.0, 731.0),
    Vec2::new(660.0, 760.0),
    Vec2::new(684.0, 810.0),
    Vec2::new(696.0, 880.0),
    Vec2::new(704.0, 940.0),
    Vec2::new(712.0, 1000.0),
    Vec2::new(410.0, 1000.0),
    Vec2::new(414.0, 930.0),
    Vec2::new(424.0, 860.0),
    Vec2::new(436.0, 800.0),
    Vec2::new(450.0, 756.0),
];
pub const RESERVOIR_WATER: f32 = 55.0;
pub const RESERVOIR_BED: f32 = 34.0;

// ---------------------------------------------------------------------------------------------- the cuts
/// (Every connector is at least 3 m to each side of its line: narrower, the 2 m height field leaves jagged walls in it.)
/// A slot canyon, ramp, stair or chute: a polyline with a height and half width at each point. A slot cuts the ground
/// down to its floor; a ramp sets it (cut into rock, or standing as a causeway). The ends are square.
#[derive(Debug, Clone)]
pub struct Cut {
    pub name: &'static str,
    pub pts: Vec<(Vec2, f32, f32)>,
    pub set: bool,
}

/// A rectangle levelled to a height (x0, y0, x1, y1 inclusive of its edge samples).
#[derive(Debug, Clone, Copy)]
pub struct Pad {
    pub name: &'static str,
    pub r: [f32; 4],
    pub z: f32,
}

const fn pad(name: &'static str, x0: f32, y0: f32, x1: f32, y1: f32, z: f32) -> Pad {
    Pad { name, r: [x0, y0, x1, y1], z }
}

/// The pads, in order (a later one wins).
pub const PADS: [Pad; 16] = [
    // the dam's west abutment: the Overlook's terrace at crest level
    pad("overlook", 430.0, 694.0, 466.0, 732.0, 60.0),
    // the Turbine Hall at the dam's toe, and the Coolant Galleries under it
    pad("turbine_hall", 504.0, 672.0, 600.0, 700.0, 1.0),
    pad("galleries", 508.0, 676.0, 594.0, 696.0, -6.0),
    // the Riser's stair tower against the east wall
    pad("riser", 600.0, 668.0, 614.0, 686.0, 1.0),
    // the Shelf's north end in front of the Core Portal
    // (2 m past the Riser's tower, so the drop between the pads falls beyond it: a bridge crosses it)
    pad("portal_yard", 600.0, 688.0, 640.0, 702.0, 40.0),
    // the east abutment: Crest East's terrace at crest level, and the flat rock over the Core Hall
    pad("crest_east", 628.0, 706.0, 658.0, 728.0, 60.0),
    pad("abutment", 660.0, 676.0, 772.0, 756.0, 92.0),
    // the tram stations' platforms' ground
    pad("tram_west", 570.0, 544.0, 600.0, 568.0, 42.0),
    pad("tram_east", 776.0, 544.0, 800.0, 568.0, 40.0),
    // Haul Camp widens the Shelf; the Overland Terminal at its south end
    pad("haul_camp", 834.0, 424.0, 866.0, 462.0, 40.0),
    pad("terminal", 820.0, 328.0, 852.0, 362.0, 40.0),
    // the Cliff Lift: its foot on the floor and its head pad on the East Mesa
    pad("lift_foot", 790.0, 394.0, 804.0, 410.0, 1.5),
    pad("lift_head", 890.0, 394.0, 904.0, 410.0, 82.0),
    // the Uplink's pad and the Drain Adit's apron
    pad("uplink", 262.0, 672.0, 302.0, 712.0, 86.0),
    pad("adit_apron", 520.0, 262.0, 540.0, 282.0, 2.0),
    // the Anvil's Lookout (flat top)
    pad("lookout", 674.0, 396.0, 694.0, 412.0, 56.0),
];

/// The Cliff Lift's track (design x along y = [`LIFT_Y`]): the foot, the Shelf's inner and outer edge (the cage
/// rolls level across the road), and the head; between them it climbs at 50 degrees in a cutting.
pub const LIFT_Y: f32 = 402.0;
pub const LIFT_TRACK: [(f32, f32); 4] = [(802.0, 1.5), (834.8, 40.0), (856.0, 40.0), (891.0, 82.0)];
/// How far the cuttings lie below the cage's floor line (so the level cage clears the slope under it).
pub const LIFT_CUT_DEPTH: f32 = 4.2;

/// Everything cut or set into the ground, in order.
pub fn cuts() -> &'static [Cut] {
    static CUTS: OnceLock<Vec<Cut>> = OnceLock::new();
    CUTS.get_or_init(|| {
        let abs = |name, set, pts: &[(f32, f32, f32, f32)]| Cut {
            name,
            set,
            pts: pts.iter().map(|&(x, y, z, h)| (Vec2::new(x, y), z, h)).collect(),
        };
        // a cut given along the gorge: (u, offset, z, half)
        let rel = |name, set, pts: &[(f32, f32, f32, f32)]| Cut {
            name,
            set,
            pts: pts.iter().map(|&(u, off, z, h)| (gorge_point(u, off).0, z, h)).collect(),
        };
        vec![
            // slot canyons (MAP.md 4): Dry Fork and the Corkscrew climb from the floor to the plateaus; the Outfall
            // Slot runs from the Core Hall's south side down to the floor
            abs(
                "dry_fork",
                false,
                &[
                    (518.0, 244.0, 1.0, 3.0),
                    (484.0, 262.0, 6.0, 3.0),
                    (444.0, 250.0, 12.0, 3.0),
                    (404.0, 276.0, 20.0, 3.0),
                    (362.0, 268.0, 28.0, 3.5),
                    (322.0, 302.0, 37.0, 5.5),
                    (282.0, 302.0, 45.0, 5.5),
                    (240.0, 322.0, 53.0, 3.5),
                    (192.0, 330.0, 60.0, 3.0),
                    (150.0, 336.0, 66.0, 4.0),
                ],
            ),
            abs(
                "corkscrew",
                false,
                &[
                    (800.0, 489.0, 1.0, 3.5),
                    (838.0, 470.0, 5.0, 3.5),
                    (870.0, 494.0, 12.0, 3.5),
                    (905.0, 484.0, 24.0, 3.5),
                    (930.0, 503.0, 38.0, 3.5),
                    (942.0, 506.0, 38.0, 11.5),
                    (954.0, 503.0, 38.0, 3.5),
                    (985.0, 496.0, 50.0, 3.5),
                    (1030.0, 520.0, 62.0, 3.5),
                    (1082.0, 524.0, 72.0, 4.0),
                ],
            ),
            abs(
                "outfall_slot",
                false,
                &[
                    (722.0, 688.0, 30.0, 3.5),
                    (716.0, 672.0, 26.0, 3.5),
                    (700.0, 652.0, 19.0, 3.5),
                    (684.0, 636.0, 12.0, 3.5),
                    (668.0, 622.0, 6.0, 3.5),
                    (652.0, 612.0, 2.5, 3.5),
                ],
            ),
            // the Mesa Road: from the West Mesa down to the Overlook's terrace, cut into the mesa
            abs("mesa_road", true, &[(320.0, 712.0, 86.0, 4.0), (380.0, 712.0, 74.0, 4.0), (432.0, 712.0, 60.0, 4.0)]),
            // the Drain Adit: a cutting into the west wall at floor level (its tunnel is built in it)
            abs("drain_adit", true, &[(530.0, 272.0, 2.0, 4.0), (500.0, 276.0, 2.0, 4.0)]),
            // the Core Portal's cleft from the Shelf's north end into the abutment (the tunnel goes on under the rock)
            // the crest's seat: the east wall rises into the crest's east part; levelled under it (inside the dam's
            // block, below its deck)
            abs("crest_seat", true, &[(590.0, 742.0, 58.0, 5.0), (632.0, 726.0, 58.0, 5.0)]),
            abs("portal_cleft", true, &[(640.0, 695.0, 40.0, 3.0), (658.0, 695.0, 39.0, 3.0)]),
            // the Chimney: a stair cleft from the West Rim down to Swallow Row
            rel("chimney", true, &[(1.8, -150.0, 86.0, 1.75), (1.8, -77.0, 42.0, 1.75)]),
            // the Tram Stair: a stair cleft from the Overland Terminal up to the East Mesa
            rel("tram_stair", true, &[(6.3, 80.0, 40.0, 3.0), (6.3, 150.0, 82.0, 3.0)]),
            // the Ferry Steps: down the lower west wall from Tram West to the Strand
            // (it starts on the ledge behind the wall's edge and its foot turns out onto the Strand, so neither end
            // stands on the cliff face)
            rel(
                "ferry_steps",
                true,
                &[
                    (3.1, -56.0, 42.0, 3.0),
                    (2.95, -49.0, 42.0, 3.0),
                    (2.5, -49.0, 22.0, 3.0),
                    (2.05, -49.0, 2.0, 3.0),
                    (2.0, -37.0, 2.0, 3.0),
                ],
            ),
            // the Red Chute (SL1): scree from the Neck to the Anvil's foot
            abs("red_chute", true, &[(646.0, 507.0, 42.0, 3.0), (702.0, 479.0, 1.5, 3.0)]),
            // the Steps: cut stairs from the Neck up to the Anvil
            abs("anvil_steps", true, &[(662.0, 470.0, 42.0, 3.0), (680.0, 449.0, 56.0, 3.0)]),
            // the Talus Run (SL2): scree from the Shelf's south end to the east bank
            abs("talus_run", true, &[(830.0, 330.0, 40.0, 3.0), (776.0, 292.0, 1.0, 3.0)]),
            // the Ranch Trail: switchbacks from the Saddleback down to the Canyon Mouth
            rel(
                "ranch_trail",
                true,
                &[
                    (12.2, -70.0, 11.0, 3.5),
                    (11.6, -78.0, 26.0, 3.5),
                    // (the last leg runs inside the mesa, a cutting, not along the cliff's edge)
                    (11.8, -104.0, 34.0, 3.5),
                    (12.6, -106.0, 78.0, 3.5),
                ],
            ),
            // the Quarry Ramp: the haul road from the east bank up to the South Rim, one straight cutting (22 degrees)
            // from the wall's foot into the rim
            abs("quarry_ramp", true, &[(514.0, 53.0, 14.5, 3.5), (660.0, 22.0, 74.0, 3.5)]),
            // the Cliff Lift's cuttings (too steep to walk)
            abs(
                "lift_cut_low",
                true,
                &[
                    (LIFT_TRACK[0].0, LIFT_Y, LIFT_TRACK[0].1 - LIFT_CUT_DEPTH, 2.6),
                    (LIFT_TRACK[1].0, LIFT_Y, LIFT_TRACK[1].1 - LIFT_CUT_DEPTH, 2.6),
                ],
            ),
            abs(
                "lift_cut_high",
                true,
                &[
                    (LIFT_TRACK[2].0, LIFT_Y, LIFT_TRACK[2].1 - LIFT_CUT_DEPTH, 2.6),
                    (LIFT_TRACK[3].0, LIFT_Y, LIFT_TRACK[3].1 - LIFT_CUT_DEPTH, 2.6),
                ],
            ),
        ]
    })
}

/// A hole in the ground (a rectangle of whole cells) with the room under it: its floor (flat, or a ramp from `z0`
/// at the `x0`/`y0` side to `z1` at the far side along `along_x` or y) and its clear height. The level builds the
/// floor and the roof (matching the ground over it) as brushes.
#[derive(Debug, Clone, Copy)]
pub struct Hole {
    pub name: &'static str,
    pub r: [f32; 4],
    pub z0: f32,
    pub z1: f32,
    pub along_x: bool,
    pub height: f32,
}

impl Hole {
    /// The floor's height at (x, y).
    pub fn floor(&self, x: f32, y: f32) -> f32 {
        let t = if self.along_x {
            (x - self.r[0]) / (self.r[2] - self.r[0])
        } else {
            (y - self.r[1]) / (self.r[3] - self.r[1])
        };
        self.z0 + (self.z1 - self.z0) * t.clamp(0.0, 1.0)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.r[0] && x <= self.r[2] && y >= self.r[1] && y <= self.r[3]
    }
}

const fn hole(name: &'static str, r: [f32; 4], z0: f32, z1: f32, along_x: bool, height: f32) -> Hole {
    Hole { name, r, z0, z1, along_x, height }
}

/// The halls and tunnels under the ground.
pub const HOLES: [Hole; 6] = [
    // the Core Hall: floor 30, the dome's spring at 55
    hole("core_hall", [700.0, 688.0, 756.0, 744.0], 30.0, 30.0, true, 25.0),
    // the Cask Vault off its east side
    hole("cask_vault", [756.0, 708.0, 770.0, 724.0], 30.0, 30.0, true, 4.5),
    // the crest tunnel: Crest East's terrace (60) down to the control gallery (40)
    hole("crest_tunnel", [658.0, 716.0, 700.0, 722.0], 60.0, 40.0, true, 4.0),
    // the Core Portal's tunnel: from its cleft (39) down to the hall's floor (30)
    hole("portal_tunnel", [658.0, 692.0, 700.0, 698.0], 39.0, 30.0, true, 4.5),
    // the intake shaft in Crest East's terrace (open: its house stands over it), and the intake tunnel from its foot
    // to the hall (dry window only)
    hole("intake_shaft", [634.0, 706.0, 646.0, 718.0], 30.0, 30.0, true, 30.0),
    hole("intake_tunnel", [646.0, 708.0, 700.0, 712.0], 30.0, 30.0, true, 4.0),
];

/// The Turbine Hall's south wall: the river runs from its tailrace south (the hall stands over it upstream).
pub const TAILRACE_Y: f32 = 672.0;

// ---------------------------------------------------------------------------------------------- the height
/// The mesa tops' height at a point (outside the gorge), on its west or east side.
pub fn mesa(p: Vec2, east: bool) -> f32 {
    let dres = poly_dist(p, &RESERVOIR);
    if east {
        // Signal Mesa 92 north of y 600, the East Mesa 82, the South Rim 74; the Corkscrew head's bowl at 72; a
        // cliff down to the reservoir
        let mut z = if p.y > 520.0 {
            82.0 + 10.0 * smoothstep(520.0, 600.0, p.y)
        } else {
            74.0 + 8.0 * smoothstep(110.0, 180.0, p.y)
        };
        z = z.min(72.0 + (z - 72.0) * smoothstep(25.0, 85.0, p.distance(Vec2::new(1082.0, 524.0))));
        RESERVOIR_BED + (z - RESERVOIR_BED) * smoothstep(0.0, 5.0, dres)
    } else {
        // the West Mesa 86 north of y 420, the Saddleback 78 south of 360; Dry Fork's head bowl at 66; the shore
        // slopes gently down to the reservoir
        let mut z = 78.0 + 8.0 * smoothstep(360.0, 420.0, p.y);
        z = z.min(66.0 + (z - 66.0) * smoothstep(30.0, 95.0, p.distance(Vec2::new(150.0, 336.0))));
        56.0 + (z - 56.0) * smoothstep(8.0, 130.0, dres)
    }
}

/// A cliff from (a, za) up to (b, zb): a 22 degree talus apron, then a 78 degree face.
fn wall(ad: f32, a: f32, b: f32, za: f32, zb: f32) -> f32 {
    let w = (b - a).max(1e-3);
    let h = zb - za;
    if h <= 0.0 {
        return zb;
    }
    let cw = ((h - 0.40 * w) / 4.3).clamp(w.min(2.0), w);
    let aw = w - cw;
    let ar = aw * 0.40;
    let t = (ad - a).clamp(0.0, w);
    if t < aw { za + t * 0.40 } else { za + ar + (t - aw) * (h - ar) / cw }
}

/// The water's height at `u` along the river.
pub fn water_z(u: f32) -> f32 {
    let z: Vec<f32> = super::geo::RIVER.iter().map(|r| r.2).collect();
    along(&z, u)
}

/// The Ford: where the river is knee deep (the floor's only crossing in the north): a band across the river.
pub const FORD: (f32, f32) = (2.3, 2.6);
pub const FORD_DEPTH: f32 = 0.5;

fn ledge_on(l: &Ledge, east: bool, u: f32) -> Option<(f32, f32, f32)> {
    ((l.offset > 0.0) == east && u >= l.u0 && u <= l.u1)
        .then(|| (l.offset.abs() - l.half, l.offset.abs() + l.half, l.z))
}

/// The ground before anything is cut into it.
fn base(p: Vec2, g: GorgePos) -> f32 {
    let east = g.d > 0.0;
    if g.north {
        return if poly_dist(p, &RESERVOIR) < 0.0 { RESERVOIR_BED } else { mesa(p, east) };
    }
    let ad = g.d.abs();
    let wz = water_z(g.u);
    let rim = along(if east { &RIM_E } else { &RIM_W }, g.u);
    let fl = along(if east { &FLOOR_E } else { &FLOOR_W }, g.u);
    let mz = mesa(p, east);
    let ford = g.u >= FORD.0 && g.u <= FORD.1;
    let bed = wz - if ford { FORD_DEPTH } else { BED_DEPTH };
    let bar = wz + BAR;
    if ad <= RIVER_HALF - 2.0 {
        return bed;
    }
    if ad <= RIVER_HALF + 2.0 {
        return bed + (bar - bed) * (ad - (RIVER_HALF - 2.0)) / 4.0;
    }
    if ad <= fl {
        return bar + smoothstep(RIVER_HALF + 2.0, fl, ad);
    }
    let foot = bar + 1.0;
    let ledge = ledge_on(&LEDGE_W, east, g.u).or(ledge_on(&LEDGE_E, east, g.u));
    match ledge {
        Some((inner, outer, lz)) if ad <= outer => {
            if ad < inner {
                wall(ad, fl, inner, foot, lz)
            } else {
                lz
            }
        }
        Some((_, outer, lz)) => {
            if ad < rim {
                wall(ad, outer, rim, lz, mz)
            } else {
                mz
            }
        }
        None => {
            if ad < rim {
                wall(ad, fl, rim, foot, mz)
            } else {
                mz
            }
        }
    }
}

fn butte(z: f32, p: Vec2, c: Vec2, rx: f32, ry: f32, top: f32, turn: f32, cliff: f32) -> f32 {
    let (ca, sa) = (turn.cos(), turn.sin());
    let d = p - c;
    let l = Vec2::new(d.x * ca + d.y * sa, -d.x * sa + d.y * ca);
    let e = (l.x / rx).hypot(l.y / ry);
    let r = (rx + ry) / 2.0;
    z.max(if e <= 1.0 { top } else { top - (e - 1.0) * r * cliff })
}

/// Inside a cut (square ends): its height and whether it sets or only lowers.
fn in_cut(c: &Cut, p: Vec2) -> Option<f32> {
    let mut best: Option<(f32, f32)> = None;
    for i in 0..c.pts.len() - 1 {
        let ((a, za, ha), (b, zb, hb)) = (c.pts[i], c.pts[i + 1]);
        let ab = b - a;
        let t = (p - a).dot(ab) / ab.length_squared();
        // square ends, but the joints between segments stay closed
        let lo = if i == 0 { 0.0 } else { -0.5 };
        let hi = if i == c.pts.len() - 2 { 1.0 } else { 1.5 };
        if !(lo..=hi).contains(&t) {
            continue;
        }
        let tc = t.clamp(0.0, 1.0);
        let d = p.distance(a + ab * tc);
        let half = ha + (hb - ha) * tc;
        if d <= half + 1e-4 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, za + (zb - za) * tc));
        }
    }
    best.map(|(_, z)| z)
}

/// The ground's height at a design point, before the holes (pure: the art and the level both read it).
pub fn height(p: Vec2) -> f32 {
    let g = gorge_pos(p);
    let mut z = base(p, g);
    let (c, rx, ry, top) = ANVIL;
    z = butte(z, p, c, rx, ry, top, 0.0, 4.7);
    if poly_dist(p, &NECK) < 0.0 {
        z = z.max(NECK_Z);
    }
    for (c, a, b, top) in SENTINELS {
        z = butte(z, p, c, a, b, top, SENTINEL_TURN, 6.0);
    }
    for pd in &PADS {
        let [x0, y0, x1, y1] = pd.r;
        if p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 {
            z = pd.z;
        }
    }
    for c in cuts() {
        if let Some(cz) = in_cut(c, p) {
            z = if c.set { cz } else { z.min(cz) };
        }
    }
    z
}

/// The ground sampled on the grid, before the holes, and the height field the level collides with.
pub struct Ground {
    pub heights: Vec<f32>,
    pub field: Arc<Heightfield>,
}

impl Ground {
    pub fn sample(&self, i: usize, j: usize) -> f32 {
        self.heights[j * NX + i]
    }

    /// The surface over the design point (no holes), from the grid's triangles (split south-west to north-east, as
    /// the height field's).
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let gx = (x / CELL).clamp(0.0, (NX - 1) as f32 - 1e-3);
        let gy = (y / CELL).clamp(0.0, (NY - 1) as f32 - 1e-3);
        let (i, j) = (gx.floor() as usize, gy.floor() as usize);
        let (u, v) = (gx - i as f32, gy - j as f32);
        let (h00, h10, h01, h11) =
            (self.sample(i, j), self.sample(i + 1, j), self.sample(i, j + 1), self.sample(i + 1, j + 1));
        if u >= v { h00 + (h10 - h00) * u + (h11 - h10) * v } else { h00 + (h11 - h01) * u + (h01 - h00) * v }
    }

    /// Whether quad (i, j) (south-west corner at (i, j) * CELL) is holed.
    pub fn quad_holed(&self, i: usize, j: usize) -> bool {
        self.field.is_hole(i, j)
    }
}

/// Whether the sample at grid (i, j) is strictly inside a hole (so every quad touching it is holed: exactly the
/// hole's cells).
fn sample_in_hole(i: usize, j: usize) -> bool {
    let (x, y) = (i as f32 * CELL, j as f32 * CELL);
    HOLES.iter().any(|h| x > h.r[0] + 1e-3 && x < h.r[2] - 1e-3 && y > h.r[1] + 1e-3 && y < h.r[3] - 1e-3)
}

/// The ground (built once per process; the level shares it).
pub fn ground() -> &'static Ground {
    static G: OnceLock<Ground> = OnceLock::new();
    G.get_or_init(|| {
        let mut heights = Vec::with_capacity(NX * NY);
        for j in 0..NY {
            for i in 0..NX {
                heights.push(height(Vec2::new(i as f32 * CELL, j as f32 * CELL)));
            }
        }
        let field = Heightfield::new([0.0, 0.0], CELL, NX, NY, heights.clone(), |k| sample_in_hole(k % NX, k / NX))
            .expect("the ground's grid is valid");
        Ground { heights, field: Arc::new(field) }
    })
}
