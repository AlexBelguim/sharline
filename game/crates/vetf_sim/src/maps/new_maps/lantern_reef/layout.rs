//! LANTERN REEF's layout numbers (design frame: x east, y north, z up, metres, origin at the map's south-west
//! corner), from `design/maps/deep_city/src/make_plan.py` with a few build changes noted in BUILD_NOTES.md:
//! - B1 moved 2 m south to (420, 298), so the E spoke leaves its node at 45 degrees;
//! - the Gallery node moved to (392, 410), so the Reef Gallery meets the Archive square;
//! - the Ventworks reach south to y 85, so the Pipe Gallery runs straight east from the Wet Dock;
//! - the Dry Dock's pump room floor is at z 8 (MAP.md: 12), so its stair fits inside the room;
//! - the reef rises to a plateau at z 8 inside the bounds (MAP.md: 18 at the crest, now the scenery past the clip);
//! - the Undercroft ring is buried (floor -4.5, roof flush with the sand), so the seabed runs over it.

use glam::Vec2;

/// The map's bounds: x 0-600, y 0-480 (0.29 km2). Players stay west of the drop-off's lip ([`PLAY_X1`]).
pub const SITE: (f32, f32, f32, f32) = (0.0, 0.0, 600.0, 480.0);
pub const PLAY_X1: f32 = 578.0;
/// Dome, tube and dock floors.
pub const FLOOR: f32 = 4.0;
/// Pressure glass and its roofs, and the concrete buildings' walls.
pub const GLASS_T: f32 = 0.3;
pub const ROOF_T: f32 = 0.3;
pub const WALL_T: f32 = 0.5;
pub const GROUND_BOTTOM: f32 = -16.0;
/// A clip over the whole map (the Glass Lift's shaft goes through it).
pub const CEILING: f32 = 31.0;
pub const KILL_Z: f32 = -30.0;

pub const fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

// ---------------------------------------------------------------------------------------------- domes
/// A glass dome: its centre, corners, phase (the first corner's angle) and its tiers as (corner radius, top z). Each
/// tier is a ring of upright glass panels with a glass roof ring on top, stepping in like a lantern; the last tier's
/// roof is the cap.
#[derive(Debug, Clone, Copy)]
pub struct DomeDef {
    pub name: &'static str,
    pub c: Vec2,
    pub n: usize,
    pub phase: f32,
    pub tiers: &'static [(f32, f32)],
}

pub const COMMONS: DomeDef = DomeDef {
    name: "commons",
    c: v(300.0, 240.0),
    n: 32,
    phase: -5.625,
    tiers: &[(50.0, 16.0), (44.0, 22.0), (36.0, 26.0), (26.0, 29.0), (14.0, 30.0)],
};
/// The W spoke arrives at the Greenhouse from -37.57 degrees: a panel's middle faces it.
pub const GREENHOUSE: DomeDef = DomeDef {
    name: "greenhouse",
    c: v(160.0, 300.0),
    n: 24,
    phase: -45.07,
    tiers: &[(38.0, 10.0), (33.0, 18.5), (24.0, 21.0), (14.0, 22.0)],
};

const NODE_TIERS: &[(f32, f32)] = &[(7.0, 10.0), (4.5, 11.0)];
pub const N_NODE: DomeDef = DomeDef { name: "n_node", c: v(300.0, 302.0), n: 16, phase: -11.25, tiers: NODE_TIERS };
pub const E_NODE: DomeDef = DomeDef { name: "e_node", c: v(362.0, 240.0), n: 16, phase: -11.25, tiers: NODE_TIERS };
pub const S_NODE: DomeDef = DomeDef { name: "s_node", c: v(300.0, 178.0), n: 16, phase: -11.25, tiers: NODE_TIERS };
pub const W_NODE: DomeDef = DomeDef { name: "w_node", c: v(238.0, 240.0), n: 16, phase: -11.25, tiers: NODE_TIERS };
pub const GALLERY_NODE: DomeDef =
    DomeDef { name: "gallery_node", c: v(392.0, 410.0), n: 16, phase: -11.25, tiers: NODE_TIERS };
/// The four junction nodes round the Commons (N, E, S, W): each sits over the Undercroft with a stair down to it.
pub const JUNCTIONS: [DomeDef; 4] = [N_NODE, E_NODE, S_NODE, W_NODE];

macro_rules! bubble {
    ($name:literal, $x:expr, $y:expr, $r:expr) => {
        DomeDef { name: $name, c: v($x, $y), n: 16, phase: -11.25, tiers: &[($r, 12.5), ($r * 0.6, 15.0)] }
    };
}
/// The Bubbles: seven homes (B7 is the Capsule Bay, a box).
pub const BUBBLES: [DomeDef; 6] = [
    bubble!("b1", 420.0, 298.0, 13.0),
    bubble!("b2", 448.0, 330.0, 12.0),
    bubble!("b3", 476.0, 296.0, 11.0),
    bubble!("b4", 486.0, 354.0, 12.0),
    bubble!("b5", 446.0, 372.0, 11.0),
    bubble!("b6", 514.0, 326.0, 13.0),
];
/// The bubbles with an upper floor at z 8.5 over their north half.
pub const BUBBLE_UPPER: [&str; 3] = ["b2", "b4", "b6"];
pub const BUBBLE_UPPER_Z: f32 = 8.5;

// ---------------------------------------------------------------------------------------------- buildings
/// The opaque buildings' outer footprints (x0, y0, x1, y1), floor, and wall top.
#[derive(Debug, Clone, Copy)]
pub struct BoxDef {
    pub name: &'static str,
    pub r: (f32, f32, f32, f32),
    pub floor: f32,
    pub top: f32,
}

pub const ARCHIVE: BoxDef = BoxDef { name: "archive", r: (265.0, 392.0, 335.0, 428.0), floor: 6.0, top: 14.0 };
pub const WET_DOCK: BoxDef = BoxDef { name: "wet_dock", r: (260.0, 67.0, 340.0, 103.0), floor: FLOOR, top: 14.0 };
pub const DRY_DOCK: BoxDef = BoxDef { name: "dry_dock", r: (120.0, 70.0, 200.0, 102.0), floor: 0.0, top: 20.0 };
pub const VENTWORKS: BoxDef = BoxDef { name: "ventworks", r: (420.0, 85.0, 500.0, 150.0), floor: FLOOR, top: 22.0 };
pub const CAPSULE_BAY: BoxDef = BoxDef { name: "capsule_bay", r: (530.0, 337.0, 556.0, 353.0), floor: FLOOR, top: 9.0 };

/// The Archive's vault: a pit in its floor down to the seabed, a bridge across it and two stairs down.
pub const VAULT: (f32, f32, f32, f32) = (282.0, 402.0, 318.0, 422.0);
/// The Wet Dock's moon pool (open to the sea through its floor) and the well under it, and the sub channel.
pub const MOON_POOL: (f32, f32, f32, f32) = (282.0, 79.0, 318.0, 91.0);
pub const SUB_CHANNEL: (f32, f32, f32, f32) = (290.0, 0.0, 310.0, 79.0);
pub const CHANNEL_Z: f32 = -8.0;
/// The exit ramp up the moon pool's south side, from the channel's floor to a step under the quay.
pub const POOL_RAMP: (f32, f32, f32, f32) = (290.0, 79.0, 318.0, 81.5);
pub const POOL_RAMP_TOP: f32 = 3.0;
/// The Dry Dock's pump room (a dry room in the flooded dock, against its east wall), its floor and its roof.
pub const PUMP_ROOM: (f32, f32, f32, f32) = (186.0, 78.0, 199.5, 94.0);
pub const PUMP_ROOM_Z: f32 = 8.0;
pub const PUMP_ROOM_TOP: f32 = 13.0;

// ---------------------------------------------------------------------------------------------- the Undercroft
/// The Ballast Ring round the Commons: corners, inner and outer radius of the tunnel, floor and roof.
pub const RING_N: usize = 40;
pub const RING_IN: f32 = 59.5;
pub const RING_OUT: f32 = 64.5;
pub const RING_FLOOR: f32 = -4.5;
/// The roof's underside; its top is the sand (z 0), so the ring is buried and the seabed runs over it.
pub const RING_ROOF: f32 = -0.5;
/// The Pump Hall: the sector of the ring between these corners' angles, from `PUMP_R.0` to `PUMP_R.1`, floor z -4.
pub const PUMP_DEG: (f32, f32) = (126.0, 144.0);
pub const PUMP_R: (f32, f32) = (54.0, 70.0);
pub const PUMP_FLOOR: f32 = -6.5;
/// The sea gates (angles): open only while the ring is flooded. The Pump Hall's own is at 135.
pub const SEA_GATES: [f32; 4] = [45.0, 135.0, 225.0, 315.0];
/// Where a gate's passage comes out on the sand.
pub const GATE_MOUTH_R: f32 = 82.0;
pub const GATE_HALF: f32 = 2.0;

// ---------------------------------------------------------------------------------------------- the Commons
pub const POND_R: f32 = 20.0;
pub const POND_FLOOR: f32 = 3.0;
pub const RIM_T: f32 = 0.6;
pub const RIM_TOP: f32 = 4.6;
pub const ISLAND_R: f32 = 8.0;
pub const ISLAND_Z: f32 = 6.0;
/// The Arcade's shop fronts and the promenade on top.
pub const ARCADE_R: f32 = 42.0;
pub const SHOP_TOP: f32 = 8.0;
pub const PROMENADE_Z: f32 = 12.0;
/// The stairs up to the promenade (at sector corners, so no shop door is blocked) and their foot.
pub const PROMENADE_STAIRS: [f32; 4] = [16.875, 106.875, 196.875, 286.875];
pub const STAIR_FOOT_R: f32 = 27.0;
/// The Glass Lift: the car's half width, the shaft's inner half width, the sleeve to the surface.
pub const CAR_HALF: f32 = 2.2;
pub const SHAFT_HALF: f32 = 2.45;
pub const SLEEVE_TOP: f32 = 46.0;
/// The wet porches into the Commons (angles): a ramp from the sand up through the plinth into a pool at the floor.
pub const COMMONS_PORCHES: [f32; 4] = [45.0, 135.0, 225.0, 315.0];
pub const PORCH_HALF: f32 = 1.75;
/// Where a Commons porch's ramp meets the sand (inside the glass at r 50: 36 degrees up to the floor at r 42.5).
pub const PORCH_RAMP_FOOT: f32 = 48.0;

// ---------------------------------------------------------------------------------------------- the Greenhouse
/// The west aisle's partition (x), and its two seal doors (y spans): a breach site.
pub const AISLE_X: f32 = 132.0;
pub const AISLE_DOORS: [(f32, f32); 2] = [(279.0, 282.0), (318.0, 321.0)];
/// The six carousels: centres; each rack is 8 m along x, 3 m along y, its trays loop in the x-z plane.
pub const RACKS: [(f32, f32); 6] =
    [(140.0, 290.0), (160.0, 290.0), (180.0, 290.0), (140.0, 310.0), (160.0, 310.0), (180.0, 310.0)];
pub const RACK_R: f32 = 2.0;
pub const TRAY_HALF: (f32, f32) = (1.5, 1.3);
pub const TRAY_T: f32 = 0.2;
/// The gantry's level (trays reach it at the top of their up run) and its two strips and the east cross-link.
pub const GANTRY_Z: f32 = 14.0;
pub const GANTRY: [(f32, f32, f32, f32); 3] =
    [(136.0, 291.6, 190.0, 294.0), (136.0, 306.0, 190.0, 308.4), (186.0, 294.0, 189.0, 306.0)];

// ---------------------------------------------------------------------------------------------- the Mule
/// The Mule's hull when docked: the deck over the moon pool, the sail and the hold (a cabin on the deck, its door
/// facing the north quay).
pub const MULE_HULL: (f32, f32, f32, f32) = (282.6, 82.0, 317.4, 90.6);
pub const MULE_HULL_H: f32 = 4.0;
pub const MULE_HOLD: (f32, f32, f32, f32) = (292.0, 82.6, 308.0, 89.2);
pub const MULE_HOLD_H: f32 = 2.6;
pub const MULE_SAIL: (f32, f32, f32, f32) = (310.0, 84.0, 314.0, 87.0);
pub const MULE_SAIL_H: f32 = 3.3;
pub const MULE_DOOR: (f32, f32) = (298.5, 301.5);

// ---------------------------------------------------------------------------------------------- outside
pub const REEF_SLOPE: (f32, f32) = (430.0, 455.0);
pub const REEF_TOP: f32 = 8.0;

/// The seabed's height (the sand, then the reef's slope and plateau in the north).
pub fn seabed_z(y: f32) -> f32 {
    let (y0, y1) = REEF_SLOPE;
    if y <= y0 {
        0.0
    } else if y >= y1 {
        REEF_TOP
    } else {
        REEF_TOP * (y - y0) / (y1 - y0)
    }
}

/// The snorkel bells (X5 north, X6 south): centre and the sand under them.
pub const BELLS: [(f32, f32, f32); 2] = [(150.0, 462.0, REEF_TOP), (430.0, 22.0, 0.0)];
pub const BELL_R: f32 = 3.5;
pub const BELL_POCKET: f32 = 1.6;

/// The Pipe Road on the sand (from the Ventworks west to the Dry Dock's corner).
pub const PIPE_ROAD: [Vec2; 3] = [v(420.0, 135.0), v(215.0, 135.0), v(200.5, 102.5)];
/// The wreck Kittiwake: centre, length, beam, heading (degrees).
pub const WRECK: (f32, f32, f32, f32, f32) = (548.0, 248.0, 58.0, 12.0, 78.0);
pub const PENS: [Vec2; 6] =
    [v(198.0, 402.0), v(214.0, 420.0), v(232.0, 402.0), v(198.0, 436.0), v(232.0, 436.0), v(250.0, 420.0)];
pub const BOMMIES: [(f32, f32, f32); 11] = [
    (110.0, 200.0, 9.0),
    (225.0, 165.0, 7.0),
    (380.0, 200.0, 8.0),
    (400.0, 440.0, 8.0),
    (520.0, 420.0, 10.0),
    (120.0, 150.0, 6.0),
    (90.0, 340.0, 8.0),
    (560.0, 440.0, 8.0),
    (230.0, 468.0, 8.0),
    (470.0, 225.0, 7.0),
    (205.0, 372.0, 5.0),
];
pub const VENTS: [Vec2; 5] = [v(515.0, 92.0), v(542.0, 138.0), v(520.0, 186.0), v(563.0, 72.0), v(566.0, 172.0)];
