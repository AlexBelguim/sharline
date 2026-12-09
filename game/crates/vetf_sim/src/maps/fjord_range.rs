//! The fjord range: the gun range on the ice moon at polar night (DIRECTION_LOG 35, 36; plan
//! `design/maps/range/FJORD_RANGE.md`, layout `design/maps/range/diagrams/fjord_layout.py`).
//!
//! Same design frame as The Yard ([`super::range`]): origin = centre of the main firing line at floor level, x = east,
//! y = north (downrange), z = up. It keeps The Yard's proven parts (the Ready Room, the deck with its 8 bays, the Recoil
//! Lab, the 32 m x 305 m field, the course pieces) and adds:
//! - the north cliff with a lit **tunnel** to the 400 and 500 m lines (18 m wide, 8 m high);
//! - a **sniper nest** on the deck roof, reached by a ramp in the deck's west end;
//! - four **indoor side rooms** for the aim drills (12 m x 35 m, 2 booths each) off a corridor (DIRECTION_LOG 36);
//! - the random-spawn **arena** (46 m x 60 m) with a raised stand and 24 pop-up pads;
//! - the **grenade yard** against the cliff (kill house, lob wall, balcony, blast pit, launcher lane);
//! - the movement course moved 50 m east onto the shore, its jet gap a water inlet with steps out;
//! - the mountainside, the fjord (water behind a player clip) and the snow.
//!
//! Targets, stations and lamps are not collision: [`fjord_targets`], `assets/maps/fjord_range/stations.ron` and the
//! game's lamp data place them. Heights the plan does not give are blockout values, named below.

use super::range::{RangeTarget, RangeTargetKind};
use super::{Builder, Dir, FloorPlan, Opening, Rect, WallDef, box_walls, design, design_yaw};
use crate::level::{Level, SpawnPoint, Zipline};
use crate::movement::collision::{BrushKind, Look as L};
use glam::Vec3;

/// The map id (`--host fjord_range`, `maps.ron`, `lighting.ron`).
pub const MAP_ID: &str = "fjord_range";

// ---------------------------------------------------------------- site and terrain
const SITE: Rect = Rect::new(-100.0, -105.0, 170.0, 520.0);
const GROUND_BOTTOM: f32 = -3.5;
const KILL_Y: f32 = -10.0;
const BOUNDS_TOP: f32 = 60.0;
const WALL_T: f32 = 0.4;
const DOOR_H: f32 = 3.0;
const ROOF_T: f32 = 0.3;
/// Collision height of the cliffs (the art goes on up to 60-140 m).
const CLIFF_H: f32 = 40.0;
/// The mountainside's foot west of the site (y, x), north to the cliff: collision steps follow it every
/// [`STEP_M`] (the art's cliff face runs through the steps' middles, so the two stay within a metre).
pub const WEST_CLIFF: [(f32, f32); 6] =
    [(-105.0, -88.0), (40.0, -88.0), (92.0, -42.0), (140.0, -28.0), (300.0, -26.0), (520.0, -26.0)];
/// Collision steps along the cliff foot and the shore (metres of y per step).
pub const STEP_M: f32 = 2.0;
/// The north cliff face (the field's backstop) and the tunnel cut into it.
const CLIFF_Y: f32 = 308.0;
const CLIFF_EAST: f32 = 44.0;
pub const TUNNEL: (f32, f32, f32, f32) = (-9.0, 308.0, 9.0, 512.0);
pub const TUNNEL_H: f32 = 8.0;
/// The fjord's waterline (y, x): open water east of it, stepped like the cliff foot. North of the cliff it is the
/// cliff's east end.
pub const SHORE: [(f32, f32); 10] = [
    (-105.0, 158.0),
    (0.0, 157.0),
    (30.0, 153.0),
    (70.0, 134.0),
    (108.0, 86.0),
    (156.0, 46.0),
    (210.0, 32.0),
    (300.0, 29.0),
    (308.0, CLIFF_EAST),
    (520.0, CLIFF_EAST),
];
/// The water surface (a thin bullet-only sheet; a player clip keeps everyone out).
pub const WATER_TOP: f32 = -0.3;

// ---------------------------------------------------------------- 1. Ready Room and the HQ shell
const READY_ROOM: Rect = Rect::new(-18.0, -40.0, 18.0, -10.0);
const READY_ROOM_HEIGHT: f32 = 6.0;
const SPAWN_STRIP: Rect = Rect::new(-15.0, -38.5, 15.0, -35.5);
const SPAWN_Y: f32 = -37.0;
const OPS_TABLE: (f32, f32, f32) = (0.0, -27.0, 2.5);
const WEAPON_WALL: Rect = Rect::new(-18.0, -36.0, -17.4, -22.0);
const HALO_WALL: Rect = Rect::new(17.4, -36.0, 18.0, -22.0);
const RACK_H: f32 = 3.0;
const LOADOUT_BENCHES: [Rect; 2] = [Rect::new(-14.0, -34.0, -12.8, -28.0), Rect::new(-14.0, -27.0, -12.8, -21.0)];
const BENCH_H: f32 = 0.95;
const MANNEQUINS: [(f32, f32); 3] = [(15.6, -33.0), (15.6, -28.5), (15.6, -24.0)];
const FITTING_PAD: Rect = Rect::new(9.0, -31.0, 12.0, -28.0);
const HALL_BOARDS: [Rect; 2] = [Rect::new(-15.0, -10.4, -6.0, -10.1), Rect::new(6.0, -10.4, 15.0, -10.1)];
/// The HQ's cream-panel shell around the Ready Room: solid masses, top at `HQ_H` (the Ready Room's roof is thickened
/// to it). The west and east halls run through it at y -20..-15.
const HQ_BLOCK: Rect = Rect::new(-24.0, -60.0, 30.0, -10.0);
const HQ_H: f32 = 8.0;
const HALL_Y: (f32, f32) = (-20.0, -15.0);
const LANDING_PAD: Rect = Rect::new(-13.0, -95.0, 13.0, -69.0);
/// Walkable ice (DIRECTION_LOG 36: its own surface): the shore ice along the course's water side and two frozen
/// pools on open snow, clear of the lanes, the arena and the drills.
pub(crate) const ICE: [Rect; 3] =
    [Rect::new(148.0, -60.0, 152.0, 20.0), Rect::new(20.0, -78.0, 32.0, -68.0), Rect::new(80.0, 30.0, 94.0, 42.0)];

// ---------------------------------------------------------------- 2. Main range: deck, bays, Recoil Lab, nest
const DECK: Rect = Rect::new(-20.0, -10.0, 30.0, 0.0);
const DECK_ROOF: Rect = Rect::new(-20.0, -10.0, 30.0, 2.0);
const DECK_ROOF_Z: f32 = 4.0;
const BAY_COUNT: usize = 8;
const BAY_WIDTH: f32 = 3.5;
const BAY_X0: f32 = -14.0;
const PARTITION: (f32, f32, f32, f32) = (0.2, -4.0, 0.0, 2.2);
const FIRING_BENCH: Rect = Rect::new(-1.2, -0.8, 1.2, 0.0);
const LANE_READOUT: (f32, f32) = (1.2, 5.0);
const LANE_READOUT_TOP: f32 = 0.45;
const RANGE_BOARD: Rect = Rect::new(-20.0, -9.0, -19.7, -1.0);
const RECOIL_LAB: Rect = Rect::new(22.0, 0.0, 30.0, 29.0);
const RECOIL_BAY_CENTRES: [f32; 2] = [24.0, 28.0];
const RECOIL_WALLS: [Rect; 4] = [
    Rect::new(22.0, -4.0, 22.3, 29.0),
    Rect::new(25.9, 0.0, 26.1, 28.0),
    Rect::new(29.7, -4.0, 30.0, 29.0),
    Rect::new(22.0, 28.0, 30.0, 29.0),
];
const RECOIL_WALL_H: f32 = 4.0;
/// The deck's east end opens onto the bridge to the arena stand.
const DECK_EAST_DOOR: (f32, f32) = (-9.5, -6.5);
/// Sniper nest on the deck roof (x -20..-2.5), its front parapet, and the ramp up in the deck's west end (rising north
/// from the deck floor to the roof top through a hole in the roof).
pub const NEST_FLOOR: f32 = DECK_ROOF_Z + ROOF_T;
const NEST_PARAPET: Rect = Rect::new(-20.3, 1.8, -2.5, 2.0);
const NEST_PARAPET_H: f32 = 0.9;
const NEST_RAMP: Rect = Rect::new(-17.6, -9.8, -15.6, -0.5);
const NEST_HOLE: Rect = Rect::new(-17.6, -6.0, -15.6, -0.5);
/// The nest's four rest spots, above bays B2-B5: from each, every tunnel target shows through the portal.
pub const NEST_SPOTS: [(f32, f32); 4] = [(-14.75, 1.2), (-11.25, 1.2), (-7.75, 1.2), (-4.25, 1.2)];

// ---------------------------------------------------------------- 3. Field, cliff, tunnel
const BERM_W: Rect = Rect::new(-22.0, 0.0, -16.0, 305.0);
const BERM_E: Rect = Rect::new(16.0, 0.0, 22.0, 305.0);
const BERM_HEIGHT: f32 = 4.0;
/// A low snow lip at the field's end, in front of the cliff (the old backstop berm's place).
const FIELD_END: Rect = Rect::new(-26.0, 305.0, -9.0, CLIFF_Y);
const FIELD_END_E: Rect = Rect::new(9.0, 305.0, 30.0, CLIFF_Y);
const FIELD_END_H: f32 = 2.0;
const DISTANCE_LINES: [f32; 8] = [10.0, 25.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0];
pub const TUNNEL_LINES: [f32; 2] = [400.0, 500.0];
const MARKER_POST_X: [f32; 2] = [-15.5, 15.5];
const MARKER_POST: (f32, f32) = (0.3, 1.5);
/// Floodlight masts on the berm tops (x, y): poles from the berm top to `FLOOD_MAST_TOP`.
const FLOOD_MASTS_Y: [f32; 6] = [25.0, 75.0, 125.0, 175.0, 225.0, 275.0];
const FLOOD_MASTS_X: [f32; 2] = [-19.0, 19.0];
const FLOOD_MAST_TOP: f32 = 12.0;
const LANE_TRACK_OFFSET: f32 = -0.40;
const LANE_DUMMY_Y: f32 = 25.0;
const LANE_DUMMY_DEFAULT: &str = "L T2 Mender [H,T]";

// ---------------------------------------------------------------- 4. Side rooms (indoor aim drills)
/// The side hall: a corridor along the south (y -18..-13) and four rooms north of it, 12 m wide, to y 22.
const SIDE_HALL: Rect = Rect::new(-76.0, -18.0, -24.0, 22.0);
const SIDE_CORRIDOR_Y1: f32 = -13.0;
const SIDE_ROOM_X0: f32 = -72.0;
const SIDE_ROOM_W: f32 = 12.0;
const SIDE_HALL_H: f32 = 6.0;
/// Each room's door from the corridor (x relative to the room's west wall).
const SIDE_ROOM_DOOR: (f32, f32) = (4.0, 8.0);
/// The pads (booths A and B at x0 + 3 and x0 + 9), as The Yard's Aim Lab.
pub const SIDE_PAD_Y: f32 = -10.0;
const SIDE_PAD_SIZE: f32 = 1.6;
/// Glass divider between the booths: from just behind the pads to the far wall, 3 m tall.
const SIDE_GLASS: (f32, f32, f32) = (-12.0, 22.0, 3.0);
/// The far wall's dark holo backdrop (y0, y1) in each room.
const SIDE_BACKDROP: (f32, f32) = (20.0, 21.8);

/// The side rooms' default drills, west to east.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideDrill {
    Gridshot,
    Flick,
    Tracking,
    Reflex,
}
pub const SIDE_DRILLS: [SideDrill; 4] = [SideDrill::Gridshot, SideDrill::Flick, SideDrill::Tracking, SideDrill::Reflex];

// ---------------------------------------------------------------- 5. Arena (random-spawn round)
pub(crate) const ARENA: Rect = Rect::new(30.0, 0.0, 76.0, 60.0);
const ARENA_BACKSTOP: Rect = Rect::new(30.0, 60.0, 76.3, 66.0);
const ARENA_BACKSTOP_H: f32 = 6.0;
const ARENA_WALL_H: f32 = 3.0;
const ARENA_STAND: Rect = Rect::new(41.0, -12.0, 65.0, 0.0);
pub const ARENA_STAND_Z: f32 = 1.5;
const ARENA_STAND_ROOF_Z: f32 = 5.5;
const ARENA_RAIL_H: f32 = 1.0;
/// The bridge from the deck's east door, rising east to the stand, and the steps up from the path to the south.
const ARENA_BRIDGE: Rect = Rect::new(30.0, -10.0, 41.0, -6.0);
const ARENA_BRIDGE_RAMP: Rect = Rect::new(33.0, -10.0, 41.0, -6.0);
const ARENA_STEPS: Rect = Rect::new(50.0, -18.0, 56.0, -12.0);
pub const ARENA_SPOTS: [(f32, f32); 3] = [(53.0, -1.0), (47.0, -1.0), (59.0, -1.0)];
/// Pop-up pads (x, y, z): close 8-16 m, mid 16-32 m, far 32-56 m from the main spot, and three high ones.
pub const ARENA_PADS: [(f32, f32, f32); 24] = [
    (46.0, 6.0, 0.0),
    (51.0, 9.0, 0.0),
    (58.0, 7.0, 0.0),
    (61.0, 10.0, 0.0),
    (43.0, 12.0, 0.0),
    (55.0, 13.0, 0.0),
    (36.0, 18.0, 0.0),
    (44.0, 22.0, 0.0),
    (50.0, 26.0, 0.0),
    (58.0, 21.0, 0.0),
    (66.0, 17.0, 0.0),
    (62.0, 28.0, 0.0),
    (71.0, 24.0, 0.0),
    (34.0, 40.0, 0.0),
    (42.0, 36.0, 0.0),
    (50.0, 46.0, 0.0),
    (58.0, 38.0, 0.0),
    (66.0, 44.0, 0.0),
    (73.0, 36.0, 0.0),
    (46.0, 53.0, 0.0),
    (60.0, 54.0, 0.0),
    (65.5, 30.0, ARENA_PLATFORM.4),
    (68.5, 30.0, ARENA_PLATFORM.4),
    (37.0, 46.0, ARENA_TOWER.4),
];
const ARENA_PLATFORM: (f32, f32, f32, f32, f32) = (64.0, 28.0, 70.0, 32.0, 2.5);
const ARENA_TOWER: (f32, f32, f32, f32, f32) = (35.0, 44.0, 39.0, 48.0, 5.0);
const ARENA_COVER: [Rect; 9] = [
    Rect::new(38.0, 14.0, 42.0, 15.0),
    Rect::new(52.0, 17.0, 56.0, 18.0),
    Rect::new(62.0, 13.0, 63.0, 17.0),
    Rect::new(44.0, 30.0, 49.0, 31.0),
    Rect::new(68.0, 21.0, 72.0, 22.0),
    Rect::new(54.0, 33.0, 55.0, 37.0),
    Rect::new(40.0, 42.0, 44.0, 43.0),
    Rect::new(63.0, 48.0, 68.0, 49.0),
    Rect::new(31.5, 26.0, 34.5, 27.0),
];
const ARENA_COVER_H: f32 = 1.2;
/// The holo scoreboard over the backstop (plan rect, z range). Not collision.
pub const SCOREBOARD: ((f32, f32, f32), f32, f32) = ((53.0, 64.0, 11.0), 24.0, 8.0);

// ---------------------------------------------------------------- 6. Grenade yard
pub(crate) const GRENADE_YARD: Rect = Rect::new(-80.0, -66.0, -28.0, -22.0);
const YARD_WALL_H: f32 = 3.0;
const THROW_DECK: Rect = Rect::new(-36.0, -66.0, -28.0, -22.0);
const THROW_DECK_H: f32 = 0.3;
/// The balcony at the throw deck's north end and the ramp up to it (rising north).
const BALCONY: Rect = Rect::new(-36.0, -30.0, -28.0, -22.0);
pub const BALCONY_Z: f32 = 3.5;
const BALCONY_RAMP: Rect = Rect::new(-30.0, -42.0, -28.0, -30.0);
/// Throw spots (x, y, z), throwing west.
pub const THROW_SPOTS: [(f32, f32, f32); 5] = [
    (-32.0, -63.0, THROW_DECK_H),
    (-32.0, -54.0, THROW_DECK_H),
    (-32.0, -44.0, THROW_DECK_H),
    (-34.0, -34.0, THROW_DECK_H),
    (-32.0, -26.0, BALCONY_Z),
];
const KILL_HOUSE: Rect = Rect::new(-66.0, -42.0, -50.0, -32.0);
const KILL_HOUSE_H: f32 = 3.2;
const KILL_HOUSE_SPLIT_X: f32 = -58.0;
const LOB_WALL: Rect = Rect::new(-46.0, -30.0, -45.4, -22.0);
const LOB_WALL_H: f32 = 3.0;
pub const BLAST_PIT: (f32, f32) = (-56.0, -52.0);
pub const YARD_DUMMIES: [(f32, f32); 11] = [
    (-55.0, -52.0),
    (-56.0, -49.5),
    (-60.5, -52.0),
    (-56.0, -56.5),
    (-51.5, -52.0),
    (-53.0, -38.5),
    (-55.5, -34.5),
    (-62.0, -39.0),
    (-63.5, -34.5),
    (-49.0, -27.5),
    (-49.0, -24.0),
];
const LAUNCHER_PLATES: [(f32, f32); 3] = [(-47.0, -64.0), (-62.0, -64.0), (-77.0, -64.0)];
/// The corridor's south door and the path down to the yard's north-east corner.
const GRENADE_PATH: Rect = Rect::new(-36.0, -22.0, -32.0, -18.0);

// ---------------------------------------------------------------- 7. Movement course (The Yard's, +50 m east)
const COURSE_DX: f32 = 50.0;
const COURSE_PATH: [Rect; 2] = [Rect::new(30.0, -20.0, 86.0, -15.0), Rect::new(82.0, -50.0, 86.0, -15.0)];
const START_GRID: Rect = Rect::new(88.0, -50.0, 96.0, -47.0);
const START_GATE: Rect = Rect::new(87.0, -46.2, 97.0, -45.8);
const COURSE_LANES: [Rect; 3] =
    [Rect::new(87.0, -46.0, 97.0, 20.0), Rect::new(97.0, 12.0, 122.0, 20.0), Rect::new(102.0, -48.0, 146.0, -40.0)];
const S2_RAMP: Rect = Rect::new(87.0, -16.0, 97.0, -10.0);
const S2_PLATFORM: Rect = Rect::new(87.0, -10.0, 97.0, -8.0);
const S2_CHUTE: Rect = Rect::new(87.0, -8.0, 97.0, 4.0);
const S2_HEIGHT: f32 = 2.0;
const SLIDE_TUNNEL: Rect = Rect::new(87.0, 4.0, 97.0, 12.0);
const TUNNEL_CEILING: f32 = 1.3;
const MANTLE_WALLS: [(Rect, f32); 3] = [
    (Rect::new(102.0, 12.0, 102.6, 20.0), 1.0),
    (Rect::new(108.0, 12.0, 108.6, 20.0), 1.5),
    (Rect::new(114.0, 12.0, 114.8, 20.0), 2.0),
];
const JET_WALL: (Rect, f32) = (Rect::new(122.0, 12.0, 128.0, 20.0), 5.0);
/// The jet gap: a 3 m water inlet, with steps out to the south.
pub(crate) const INLET: Rect = Rect::new(128.0, 12.0, 138.0, 20.0);
pub const INLET_FLOOR: f32 = -3.0;
const INLET_WATER: f32 = -0.8;
const INLET_STEPS: Rect = Rect::new(130.0, 6.0, 136.0, 12.0);
const TOWER: (Rect, f32) = (Rect::new(138.0, 12.0, 144.0, 20.0), 6.0);
const SLIDE_GATE: Rect = Rect::new(130.0, -48.0, 130.6, -40.0);
const SLIDE_GATE_Z: (f32, f32) = (1.3, 3.3);
const FINAL_BOX: (Rect, f32) = (Rect::new(116.0, -48.0, 117.2, -40.0), 1.2);
const ZIPLINE: [(f32, f32, f32); 2] = [(141.0, 11.5, 8.5), (141.0, -40.0, 3.0)];

/// Shared long-field and tunnel targets (layout `LONG_TARGETS`): The Yard's 100 m gallery and 200 m core line, the
/// 300 m line moved to the flanks (the tunnel's window, |x| < 9, stays clear) and the tunnel's 400 / 500 m lines.
const LONG_TARGETS: [(RangeTargetKind, f32, f32, &str); 31] = {
    use RangeTargetKind::{Dummy as D, Plate as P};
    [
        (D, -14.0, 100.0, "none (no halo)"),
        (D, -11.5, 100.0, "L T1 Phase [H,T]"),
        (D, -9.5, 100.0, "L T2 Mender [H,T]"),
        (D, -7.5, 100.0, "L T3 Volt [T]"),
        (D, -5.5, 100.0, "L T4 Phase [H]"),
        (P, -3.75, 100.0, "P30"),
        (D, -2.0, 100.0, "M T2 Mender [H,T,A,L]"),
        (D, 0.0, 100.0, "M T3 Volt [T,A]"),
        (D, 2.0, 100.0, "M T4 Bulwark [H,T]"),
        (P, 4.25, 100.0, "P50"),
        (D, 6.5, 100.0, "H T3 Bulwark [H,T,A]"),
        (D, 8.5, 100.0, "H T3 Volt [H,T,A,L]"),
        (D, 10.5, 100.0, "H T4 Bulwark [H,T,A,L]"),
        (D, -9.0, 200.0, "M T3 Bulwark [H,T]"),
        (D, -3.0, 200.0, "M T3 Mender [H,T]"),
        (D, 3.0, 200.0, "M T3 Volt [H,T]"),
        (D, 9.0, 200.0, "M T3 Phase [H,T]"),
        (P, -13.5, 200.0, "SIL"),
        (P, 13.5, 200.0, "P50"),
        (D, -12.0, 300.0, "H T4 Bulwark [H,T,A,L]"),
        (D, 12.0, 300.0, "L T1 Phase [T]"),
        (P, -14.5, 300.0, "P75"),
        (P, -10.0, 300.0, "SIL"),
        (P, 10.0, 300.0, "SIL"),
        (P, 14.5, 300.0, "P100"),
        (D, -3.0, 400.0, "M T3 Volt [H,T]"),
        (P, 3.0, 400.0, "SIL"),
        (P, -6.0, 400.0, "P75"),
        (D, 0.0, 500.0, "H T4 Bulwark [H,T,A,L]"),
        (P, -4.5, 500.0, "P100"),
        (P, 4.5, 500.0, "SIL"),
    ]
};

pub fn bay_centre(i: usize) -> f32 {
    BAY_X0 + BAY_WIDTH * (i as f32 + 0.5)
}

/// The long-field and tunnel targets plus one lane dummy per firing bay at its 25 m preset (Bevy coordinates).
pub fn fjord_targets() -> Vec<RangeTarget> {
    let long = LONG_TARGETS.iter().map(|&(kind, x, y, label)| RangeTarget {
        label: label.into(),
        pos: design(x, y, 0.0),
        kind,
    });
    let lanes = (0..BAY_COUNT).map(|i| RangeTarget {
        label: LANE_DUMMY_DEFAULT.into(),
        pos: design(bay_centre(i) + LANE_TRACK_OFFSET, LANE_DUMMY_Y, 0.0),
        kind: RangeTargetKind::Dummy,
    });
    long.chain(lanes).collect()
}

/// The named areas for the minimap's labels (name, Bevy position).
pub fn fjord_areas() -> Vec<(&'static str, Vec3)> {
    let c = |r: Rect| design((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0, 0.0);
    vec![
        ("READY ROOM", c(READY_ROOM)),
        ("RANGE DECK", c(DECK)),
        ("RECOIL LAB", c(RECOIL_LAB)),
        ("100 M", design(0.0, 100.0, 0.0)),
        ("200 M", design(0.0, 200.0, 0.0)),
        ("300 M", design(0.0, 300.0, 0.0)),
        ("TUNNEL", design(0.0, 330.0, 0.0)),
        ("SIDE ROOMS", c(SIDE_HALL)),
        ("ARENA", c(ARENA)),
        ("GRENADE YARD", c(GRENADE_YARD)),
        ("MOVEMENT COURSE", design(112.0, -16.0, 0.0)),
    ]
}

/// Rect of `w` x `d` centred on (x, y).
fn centred(x: f32, y: f32, w: f32, d: f32) -> Rect {
    Rect::new(x - w / 2.0, y - d / 2.0, x + w / 2.0, y + d / 2.0)
}

/// A polyline (y, x) sampled at the middle of each [`STEP_M`] band from `y0` to `y1`, with runs of the same x (to
/// 5 cm) merged: (band y0, band y1, x).
pub fn steps(line: &[(f32, f32)], y0: f32, y1: f32) -> Vec<(f32, f32, f32)> {
    let x_at = |y: f32| {
        let i = line.windows(2).position(|w| y <= w[1].0).unwrap_or(line.len() - 2);
        let (a, b) = (line[i], line[i + 1]);
        let t = ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        a.1 + (b.1 - a.1) * t
    };
    let mut out: Vec<(f32, f32, f32)> = vec![];
    let mut y = y0;
    while y < y1 - 1e-3 {
        let top = (y + STEP_M).min(y1);
        let x = (x_at((y + top) / 2.0) * 20.0).round() / 20.0;
        match out.last_mut() {
            Some(last) if (last.2 - x).abs() < 1e-3 => last.1 = top,
            _ => out.push((y, top, x)),
        }
        y = top;
    }
    out
}

/// The water areas: everything east of the shore steps, inside the site.
fn water_rects() -> Vec<Rect> {
    steps(&SHORE, SITE.y0, SITE.y1).into_iter().map(|(y0, y1, x)| Rect::new(x, y0, SITE.x1, y1)).collect()
}

fn terrain(b: &mut Builder, g: &mut FloorPlan) {
    // The mountainside (stepped along its foot) and the north cliff (the tunnel is the gap between its halves).
    for (y0, y1, x) in steps(&WEST_CLIFF, SITE.y0, CLIFF_Y) {
        b.solid(Rect::new(SITE.x0, y0, x, y1), 0.0, CLIFF_H, L::Rock);
        g.cut(Rect::new(SITE.x0, y0, x, y1));
    }
    let (tx0, ty0, tx1, ty1) = TUNNEL;
    b.solid(Rect::new(SITE.x0, CLIFF_Y, tx0, SITE.y1), 0.0, CLIFF_H, L::Rock);
    b.solid(Rect::new(tx1, CLIFF_Y, CLIFF_EAST, SITE.y1), 0.0, CLIFF_H, L::Rock);
    b.solid(Rect::new(tx0, ty0, tx1, ty1), TUNNEL_H, CLIFF_H, L::Rock);
    b.solid(Rect::new(tx0, ty1, tx1, SITE.y1), 0.0, CLIFF_H, L::Rock);
    g.cut(Rect::new(SITE.x0, CLIFF_Y, SITE.x1, SITE.y1));
    g.patch(Rect::new(tx0, ty0, tx1, ty1), L::Concrete);
    // The fjord: a bullet-only sheet at the waterline under a player clip.
    for r in water_rects() {
        g.cut(r);
        b.add(r, WATER_TOP - 0.3, WATER_TOP, BrushKind::BulletOnly, L::Water);
        b.clip(r, WATER_TOP, BOUNDS_TOP);
    }
}

fn hq(b: &mut Builder, g: &mut FloorPlan) {
    let doors = [
        Opening::y(READY_ROOM.y1, -4.0, 4.0, 0.0, DOOR_H),
        Opening::x(READY_ROOM.x0, HALL_Y.0, HALL_Y.1, 0.0, DOOR_H),
        Opening::x(READY_ROOM.x1, HALL_Y.0, HALL_Y.1, 0.0, DOOR_H),
    ];
    for w in box_walls(READY_ROOM, 0.0, READY_ROOM_HEIGHT, WALL_T, L::Wall) {
        b.wall(&w, &doors);
    }
    b.solid(READY_ROOM.grow(WALL_T / 2.0), READY_ROOM_HEIGHT, HQ_H, L::Roof);
    g.patch(READY_ROOM, L::Concrete);
    g.patch(SPAWN_STRIP, L::Accent);
    g.patch(FITTING_PAD, L::Accent);
    let (x, y, r) = OPS_TABLE;
    b.solid(centred(x, y, 2.0 * r, 2.0 * r), 0.0, 1.0, L::Prop);
    b.solid(WEAPON_WALL, 0.0, RACK_H, L::Metal);
    b.solid(HALO_WALL, 0.0, RACK_H, L::Metal);
    for r in LOADOUT_BENCHES {
        b.solid(r, 0.0, BENCH_H, L::Prop);
    }
    for (x, y) in MANNEQUINS {
        b.solid(centred(x, y, 1.2, 1.2), 0.0, 0.4, L::Prop);
    }
    for r in HALL_BOARDS {
        b.solid(r, 2.0, 4.0, L::Accent);
    }

    // The shell: masses west and east of the Ready Room (the halls cut through them at y -20..-15) and behind it.
    let rw = WALL_T / 2.0;
    let (hy0, hy1) = HALL_Y;
    let west = (HQ_BLOCK.x0, READY_ROOM.x0 - rw);
    let east = (READY_ROOM.x1 + rw, HQ_BLOCK.x1);
    for (x0, x1) in [west, east] {
        b.solid(Rect::new(x0, HQ_BLOCK.y0, x1, hy0), 0.0, HQ_H, L::Wall);
        b.solid(Rect::new(x0, hy1, x1, HQ_BLOCK.y1), 0.0, HQ_H, L::Wall);
        b.solid(Rect::new(x0, hy0, x1, hy1), DOOR_H, HQ_H, L::Roof);
        g.patch(Rect::new(x0, hy0, x1, hy1), L::Concrete);
    }
    b.solid(Rect::new(READY_ROOM.x0 - rw, HQ_BLOCK.y0, READY_ROOM.x1 + rw, READY_ROOM.y0 - rw), 0.0, HQ_H, L::Wall);
    g.patch(LANDING_PAD, L::Concrete);
}

fn deck(b: &mut Builder, g: &mut FloorPlan) {
    let (rw, z) = (WALL_T / 2.0, DECK_ROOF_Z);
    g.patch(DECK, L::Concrete);
    g.patch(RECOIL_LAB, L::Concrete);
    // West end wall, back walls either side of the Ready Room, east end wall with the door to the arena bridge.
    b.solid(Rect::new(DECK.x0 - 0.3, DECK.y0 - rw, DECK.x0, DECK.y1), 0.0, z, L::Wall);
    b.solid(Rect::new(DECK.x0 - 0.3, DECK.y0 - rw, READY_ROOM.x0 - rw, DECK.y0 + rw), 0.0, z, L::Wall);
    b.solid(Rect::new(READY_ROOM.x1 + rw, DECK.y0 - rw, DECK.x1, DECK.y0 + rw), 0.0, z, L::Wall);
    b.wall(
        &WallDef::seg(DECK.x1 - 0.15, DECK.y0 + rw, DECK.x1 - 0.15, -4.0, 0.0, z, 0.3),
        &[Opening::x(DECK.x1 - 0.15, DECK_EAST_DOOR.0, DECK_EAST_DOOR.1, 0.0, DOOR_H)],
    );
    // Roof, with the stairwell hole for the ramp up to the nest.
    let roof = Rect::new(DECK_ROOF.x0 - 0.3, DECK_ROOF.y0 - rw, DECK_ROOF.x1, DECK_ROOF.y1);
    for r in roof.subtract(&NEST_HOLE) {
        b.solid(r, z, z + ROOF_T, L::Roof);
    }
    b.solid(RANGE_BOARD, 1.5, z, L::Accent);
    let (t, y0, y1, h) = PARTITION;
    for k in 0..=BAY_COUNT {
        let x = BAY_X0 + BAY_WIDTH * k as f32;
        b.solid(Rect::new(x - t / 2.0, y0, x + t / 2.0, y1), 0.0, h, L::Wall);
    }
    for i in 0..BAY_COUNT {
        let xc = bay_centre(i);
        let f = FIRING_BENCH;
        b.solid(Rect::new(xc + f.x0, f.y0, xc + f.x1, f.y1), 0.0, BENCH_H, L::Prop);
        let (dx, y) = LANE_READOUT;
        b.solid(centred(xc + dx, y, 1.2, 0.3), 0.0, LANE_READOUT_TOP, L::Accent);
    }
    // The nest: the ramp up through the roof and the front parapet.
    b.ramp(NEST_RAMP, 0.0, NEST_FLOOR, Dir::North, BrushKind::Solid, L::Concrete);
    b.solid(NEST_PARAPET, NEST_FLOOR, NEST_FLOOR + NEST_PARAPET_H, L::Metal);
    // Recoil Lab: two enclosed lanes, roofed at the deck height.
    for r in RECOIL_WALLS {
        b.solid(r, 0.0, RECOIL_WALL_H, L::Wall);
    }
    b.solid(Rect::new(RECOIL_LAB.x0, DECK_ROOF.y1, RECOIL_LAB.x1, RECOIL_LAB.y1), z, z + ROOF_T, L::Roof);
    for xc in RECOIL_BAY_CENTRES {
        b.solid(Rect::new(xc - 0.4, -0.8, xc + 0.4, 0.0), 0.0, BENCH_H, L::Prop);
    }
}

fn field(b: &mut Builder) {
    b.solid(BERM_W, 0.0, BERM_HEIGHT, L::Snow);
    b.solid(BERM_E, 0.0, BERM_HEIGHT, L::Snow);
    b.solid(FIELD_END, 0.0, FIELD_END_H, L::Snow);
    b.solid(FIELD_END_E, 0.0, FIELD_END_H, L::Snow);
    let (w, h) = MARKER_POST;
    for d in DISTANCE_LINES {
        for x in MARKER_POST_X {
            b.solid(centred(x, d, w, w), 0.0, h, L::Accent);
        }
    }
    for d in TUNNEL_LINES {
        for x in [TUNNEL.0 + 0.5, TUNNEL.2 - 0.5] {
            b.solid(centred(x, d, w, w), 0.0, h, L::Accent);
        }
    }
    for y in FLOOD_MASTS_Y {
        for x in FLOOD_MASTS_X {
            b.solid(centred(x, y, 0.4, 0.4), BERM_HEIGHT, FLOOD_MAST_TOP, L::Metal);
        }
    }
}

fn side_rooms(b: &mut Builder, g: &mut FloorPlan) {
    let h = SIDE_HALL;
    // Outer walls: the east door to the HQ's west hall, the south door to the grenade path.
    let doors = [
        Opening::x(h.x1, h.y0 + 0.5, SIDE_CORRIDOR_Y1 - 0.5, 0.0, DOOR_H),
        Opening::y(h.y0, GRENADE_PATH.x0, GRENADE_PATH.x1, 0.0, DOOR_H),
    ];
    for w in box_walls(h, 0.0, SIDE_HALL_H, WALL_T, L::Wall) {
        b.wall(&w, &doors);
    }
    b.solid(h.grow(WALL_T / 2.0), SIDE_HALL_H, SIDE_HALL_H + ROOF_T, L::Roof);
    g.patch(h, L::Concrete);
    // The corridor's north wall with a door into each room, and the walls between the rooms.
    let room_doors: Vec<Opening> = (0..4)
        .map(|i| {
            let x0 = SIDE_ROOM_X0 + SIDE_ROOM_W * i as f32;
            Opening::y(SIDE_CORRIDOR_Y1, x0 + SIDE_ROOM_DOOR.0, x0 + SIDE_ROOM_DOOR.1, 0.0, DOOR_H)
        })
        .collect();
    b.wall(&WallDef::seg(h.x0, SIDE_CORRIDOR_Y1, h.x1, SIDE_CORRIDOR_Y1, 0.0, SIDE_HALL_H, WALL_T), &room_doors);
    for k in 0..=4 {
        let x = SIDE_ROOM_X0 + SIDE_ROOM_W * k as f32;
        if x < h.x1 - 0.5 {
            b.wall(&WallDef::seg(x, SIDE_CORRIDOR_Y1, x, h.y1, 0.0, SIDE_HALL_H, WALL_T), &[]);
        }
    }
    // the glass dividers, in window-sized panes (`range_glass.ron`)
    let glass = super::glass_wall::GlassWalls::embedded().for_map(MAP_ID);
    for (i, drill) in SIDE_DRILLS.into_iter().enumerate() {
        let x0 = SIDE_ROOM_X0 + SIDE_ROOM_W * i as f32;
        let (gy0, gy1, gh) = SIDE_GLASS;
        super::glass_wall::glass_wall(b, Rect::new(x0 + 5.95, gy0, x0 + 6.05, gy1), 0.0, gh, &glass);
        b.solid(
            Rect::new(x0 + 0.2, SIDE_BACKDROP.0, x0 + SIDE_ROOM_W - 0.2, SIDE_BACKDROP.1),
            0.0,
            SIDE_HALL_H,
            L::Metal,
        );
        for xb in [x0 + 3.0, x0 + 9.0] {
            g.patch(centred(xb, SIDE_PAD_Y, SIDE_PAD_SIZE, SIDE_PAD_SIZE), L::Accent);
            match drill {
                SideDrill::Reflex => b.solid(Rect::new(xb - 2.0, -2.15, xb + 2.0, -1.85), 0.4, 2.8, L::Target),
                SideDrill::Flick => {
                    for ry in [5.0, 10.0, 15.0] {
                        b.solid(Rect::new(xb - 2.5, ry - 0.15, xb + 2.5, ry + 0.15), 0.0, 1.0, L::Concrete);
                    }
                }
                SideDrill::Tracking => {}
                SideDrill::Gridshot => b.solid(Rect::new(xb - 2.8, 0.5, xb + 2.8, 0.6), 0.2, 3.0, L::Concrete),
            }
        }
    }
}

fn arena(b: &mut Builder, g: &mut FloorPlan) {
    let a = ARENA;
    g.patch(a, L::Snow);
    b.solid(ARENA_BACKSTOP, 0.0, ARENA_BACKSTOP_H, L::Snow);
    b.solid(Rect::new(a.x0, RECOIL_LAB.y1, a.x0 + 0.3, a.y1), 0.0, ARENA_WALL_H, L::Wall);
    b.solid(Rect::new(a.x1, ARENA_STAND.y0, a.x1 + 0.3, a.y1), 0.0, ARENA_WALL_H, L::Wall);
    for r in ARENA_COVER {
        b.solid(r, 0.0, ARENA_COVER_H, L::Concrete);
    }
    let (x0, y0, x1, y1, z) = ARENA_PLATFORM;
    b.solid(Rect::new(x0, y0, x1, y1), 0.0, z, L::Concrete);
    let (x0, y0, x1, y1, z) = ARENA_TOWER;
    b.solid(Rect::new(x0, y0, x1, y1), 0.0, z, L::Concrete);
    for (x, y, z) in ARENA_PADS {
        if z == 0.0 {
            g.patch(centred(x, y, 1.8, 1.8), L::Accent);
        }
    }
    // The stand: raised floor, front rail, roof on four posts; the bridge from the deck and the steps from the path.
    let s = ARENA_STAND;
    b.solid(s, 0.0, ARENA_STAND_Z, L::Concrete);
    b.solid(Rect::new(s.x0, s.y1 - 0.3, s.x1, s.y1), ARENA_STAND_Z, ARENA_STAND_Z + ARENA_RAIL_H, L::Metal);
    b.solid(s.grow(0.3), ARENA_STAND_ROOF_Z, ARENA_STAND_ROOF_Z + ROOF_T, L::Roof);
    for (x, y) in [(s.x0, s.y0), (s.x1 - 0.4, s.y0), (s.x0, s.y1 - 0.7), (s.x1 - 0.4, s.y1 - 0.7)] {
        b.solid(Rect::new(x, y, x + 0.4, y + 0.4), ARENA_STAND_Z, ARENA_STAND_ROOF_Z, L::Metal);
    }
    g.patch(ARENA_BRIDGE, L::Concrete);
    b.ramp(ARENA_BRIDGE_RAMP, 0.0, ARENA_STAND_Z, Dir::East, BrushKind::Solid, L::Concrete);
    b.ramp(ARENA_STEPS, 0.0, ARENA_STAND_Z, Dir::North, BrushKind::Solid, L::Concrete);
}

fn grenade_yard(b: &mut Builder, g: &mut FloorPlan) {
    let y = GRENADE_YARD;
    g.patch(y, L::Gravel);
    g.patch(GRENADE_PATH, L::Concrete);
    // Walls on the open sides: south, west, east, and the north side west of the path.
    b.solid(Rect::new(y.x0, y.y0 - 0.3, y.x1, y.y0), 0.0, YARD_WALL_H, L::Concrete);
    b.solid(Rect::new(y.x0 - 0.3, y.y0 - 0.3, y.x0, y.y1), 0.0, YARD_WALL_H, L::Concrete);
    b.solid(Rect::new(y.x1, y.y0 - 0.3, y.x1 + 0.3, y.y1), 0.0, YARD_WALL_H, L::Concrete);
    b.solid(Rect::new(y.x0 - 0.3, y.y1, GRENADE_PATH.x0, y.y1 + 0.3), 0.0, YARD_WALL_H, L::Concrete);
    b.solid(Rect::new(GRENADE_PATH.x1, y.y1, y.x1 + 0.3, y.y1 + 0.3), 0.0, YARD_WALL_H, L::Concrete);
    // The throw deck (one step up), the balcony and its ramp.
    b.solid(THROW_DECK, 0.0, THROW_DECK_H, L::Concrete);
    b.solid(BALCONY, THROW_DECK_H, BALCONY_Z, L::Concrete);
    b.solid(Rect::new(BALCONY.x0, BALCONY.y0, BALCONY.x0 + 0.2, BALCONY.y1), BALCONY_Z, BALCONY_Z + 1.0, L::Metal);
    b.ramp(BALCONY_RAMP, THROW_DECK_H, BALCONY_Z, Dir::North, BrushKind::Solid, L::Concrete);
    // The kill house: two rooms (the west one roofed) with doors and windows.
    let k = KILL_HOUSE;
    let (door, win) = ((0.0, 2.2), (1.1, 2.1));
    let openings = [
        Opening::x(k.x1, -40.4, -39.2, door.0, door.1),
        Opening::x(k.x1, -35.6, -34.4, win.0, win.1),
        Opening::y(k.y0, -62.6, -61.4, door.0, door.1),
        Opening::y(k.y1, -55.6, -54.4, win.0, win.1),
        Opening::x(KILL_HOUSE_SPLIT_X, -37.6, -36.4, door.0, door.1),
    ];
    for w in box_walls(k, 0.0, KILL_HOUSE_H, 0.3, L::Concrete) {
        b.wall(&w, &openings);
    }
    // Open-top, so grenades lob in and the range modes' dummies (placed by a trace from above) land inside.
    b.wall(&WallDef::seg(KILL_HOUSE_SPLIT_X, k.y0, KILL_HOUSE_SPLIT_X, k.y1, 0.0, KILL_HOUSE_H, 0.3), &openings);
    g.patch(k, L::Concrete);
    b.solid(LOB_WALL, 0.0, LOB_WALL_H, L::Concrete);
    for (x, y) in LAUNCHER_PLATES {
        b.solid(centred(x, y, 0.2, 0.2), 0.0, 1.0, L::Metal);
    }
    let (bx, by) = BLAST_PIT;
    g.patch(centred(bx, by, 1.8, 1.8), L::Accent);
}

fn course(b: &mut Builder, g: &mut FloorPlan) {
    for r in COURSE_PATH.into_iter().chain(COURSE_LANES) {
        g.patch(r, L::Concrete);
    }
    g.patch(START_GRID, L::Accent);
    g.patch(START_GATE, L::Accent);
    for r in ICE {
        g.patch(r, L::Ice);
    }
    b.ramp(S2_RAMP, 0.0, S2_HEIGHT, Dir::North, BrushKind::Solid, L::Concrete);
    b.solid(S2_PLATFORM, 0.0, S2_HEIGHT, L::Concrete);
    b.ramp(S2_CHUTE, 0.0, S2_HEIGHT, Dir::South, BrushKind::Solid, L::Concrete);
    let t = SLIDE_TUNNEL;
    b.solid(t.grow(0.3), TUNNEL_CEILING, TUNNEL_CEILING + 0.3, L::Concrete);
    b.solid(Rect::new(t.x0 - 0.3, t.y0, t.x0, t.y1), 0.0, TUNNEL_CEILING, L::Concrete);
    b.solid(Rect::new(t.x1, t.y0, t.x1 + 0.3, t.y1), 0.0, TUNNEL_CEILING, L::Concrete);
    for (r, h) in MANTLE_WALLS {
        b.solid(r, 0.0, h, L::Accent);
    }
    b.solid(JET_WALL.0, 0.0, JET_WALL.1, L::Concrete);
    // The water inlet: a 3 m pit with a water sheet, and steps out to the south.
    g.cut(INLET);
    g.cut(INLET_STEPS);
    b.solid(INLET, GROUND_BOTTOM, INLET_FLOOR, L::Concrete);
    b.add(INLET, INLET_WATER - 0.05, INLET_WATER, BrushKind::BulletOnly, L::Water);
    b.solid(INLET_STEPS, GROUND_BOTTOM, INLET_FLOOR, L::Concrete);
    b.ramp(INLET_STEPS, INLET_FLOOR, 0.0, Dir::South, BrushKind::Solid, L::Concrete);
    b.solid(TOWER.0, 0.0, TOWER.1, L::Concrete);
    let [(x, y, z), (x2, y2, z2)] = ZIPLINE;
    b.solid(centred(x + 0.75, y - 0.2, 0.3, 0.3), 0.0, z + 0.3, L::Metal);
    b.solid(centred(x2 + 0.75, y2, 0.3, 0.3), 0.0, z2 + 0.3, L::Metal);
    let s = SLIDE_GATE;
    b.solid(s, SLIDE_GATE_Z.0, SLIDE_GATE_Z.1, L::Accent);
    b.solid(Rect::new(s.x0, s.y0 - 0.3, s.x1, s.y0), 0.0, SLIDE_GATE_Z.1, L::Metal);
    b.solid(Rect::new(s.x0, s.y1, s.x1, s.y1 + 0.3), 0.0, SLIDE_GATE_Z.1, L::Metal);
    b.solid(FINAL_BOX.0, 0.0, FINAL_BOX.1, L::Accent);
}

/// The fjord range.
pub fn fjord_range() -> Level {
    let mut b = Builder::default();
    let mut g = FloorPlan::new(SITE, L::Snow);
    terrain(&mut b, &mut g);
    hq(&mut b, &mut g);
    deck(&mut b, &mut g);
    field(&mut b);
    side_rooms(&mut b, &mut g);
    arena(&mut b, &mut g);
    grenade_yard(&mut b, &mut g);
    course(&mut b, &mut g);
    // The art kit's props that bring their own collision (columns, roof units, counters, crates, sandbags, pines).
    for p in props::kit_props().into_iter().filter(|p| p.collide) {
        b.solid(Rect::new(p.min[0], p.min[1], p.max[0], p.max[1]), p.min[2], p.max[2], p.look);
    }
    for &(r, look) in g.pieces() {
        b.solid(r, GROUND_BOTTOM, 0.0, look);
    }
    let s = SITE;
    for r in [
        Rect::new(s.x0 - 1.0, s.y0 - 1.0, s.x0, s.y1 + 1.0),
        Rect::new(s.x1, s.y0 - 1.0, s.x1 + 1.0, s.y1 + 1.0),
        Rect::new(s.x0, s.y0 - 1.0, s.x1, s.y0),
        Rect::new(s.x0, s.y1, s.x1, s.y1 + 1.0),
    ] {
        b.clip(r, GROUND_BOTTOM, BOUNDS_TOP);
    }
    let spawns = (0..10)
        .map(|k| SpawnPoint { pos: design(-13.5 + 3.0 * k as f32, SPAWN_Y, 0.0), yaw: design_yaw(90.0), team: None })
        .collect();
    let [a, z] = ZIPLINE;
    // Over a thousand brushes: traces walk a grid instead of testing them all.
    let mut world = b.finish();
    world.build_index();
    Level {
        name: MAP_ID.into(),
        world,
        ziplines: vec![Zipline { a: design(a.0, a.1, a.2), b: design(z.0, z.1, z.2) }],
        spawns,
        kill_y: KILL_Y,
        doors: vec![],
    }
}

/// The art kit: `assets/maps/fjord_range/src/build_kit.py` dresses this map's own brushes in Blender, so the art
/// stands on the collision (asset paths under `game/assets`).
pub const KIT_SCENES: [&str; 1] = ["maps/fjord_range/kit.glb"];

/// The map as an authored-map snapshot (the same the Showhome v3 and Wervik maps load into), so the game draws its
/// art kit with the kit systems (mips, the sky box, the merge, interiors) over this code-built level: no placements,
/// no props, no foliage, its origin the design frame's.
pub fn preview(
    assets_root: &std::path::Path,
) -> Result<super::showhome_v3::CorePreview, crate::build_mode::BuildError> {
    use crate::build_mode::{BuildError, Placements, PropCatalog};
    if let Some(missing) = KIT_SCENES.iter().find(|s| !assets_root.join(s).is_file()) {
        return Err(BuildError::Invalid(format!("the fjord range's kit {missing} is missing (run build_kit.py)")));
    }
    let folder = assets_root.join("maps").join(MAP_ID);
    Ok(super::showhome_v3::CorePreview {
        level: fjord_range(),
        placements: Placements::empty(MAP_ID),
        catalog: PropCatalog::load(&assets_root.join("props/catalog.json"))?,
        placements_source: folder,
        origin: [0.0; 3],
        volumes: vec![],
        kit_scenes: KIT_SCENES.iter().map(|s| s.to_string()).collect(),
        play_bounds_design: [SITE.x0 as f64, SITE.y0 as f64, SITE.x1 as f64, SITE.y1 as f64],
        fixed_foliage: vec![],
        foliage: vec![],
        prop_foliage: vec![],
        asset_mode: "tdm".into(),
    })
}

/// This level's brushes as the build mode's collision document (design frame, `inside: dot(normal, point) <= d`), so
/// `build_mode_check` can inspect the map like the authored ones (`game/assets/maps/fjord_range/collision.json`,
/// written by the `export_brushes` example; a test keeps the file equal to this).
pub fn collision_document() -> crate::build_mode::collision::CollisionDocument {
    use crate::build_mode::collision::{Aabb, CollisionDocument, ConvexVolume};
    use crate::penetration::Phys;
    let to_design = |v: Vec3| [v.x as f64, -v.z as f64, v.y as f64];
    let volumes = fjord_range()
        .world
        .brushes
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let planes: Vec<[f64; 4]> = b
                .planes
                .iter()
                .map(|p| {
                    let n = to_design(p.normal);
                    [n[0], n[1], n[2], p.dist as f64]
                })
                .collect();
            let corners = (0..8).map(|k| {
                Vec3::new(
                    if k & 1 == 0 { b.min.x } else { b.max.x },
                    if k & 2 == 0 { b.min.y } else { b.max.y },
                    if k & 4 == 0 { b.min.z } else { b.max.z },
                )
            });
            let vertices: Vec<[f64; 3]> =
                corners.filter(|c| b.planes.iter().all(|p| p.normal.dot(*c) <= p.dist + 1e-3)).map(to_design).collect();
            let (lo, hi) = (to_design(b.min), to_design(b.max));
            let min = [lo[0].min(hi[0]), lo[1].min(hi[1]), lo[2].min(hi[2])];
            let max = [lo[0].max(hi[0]), lo[1].max(hi[1]), lo[2].max(hi[2])];
            let kind = match b.kind {
                BrushKind::PlayerClip => "player_clip",
                BrushKind::BulletOnly => "bullet_only",
                BrushKind::Solid | BrushKind::SolidNonWalkable => "solid",
            };
            ConvexVolume {
                name: format!("FJ_{i:04}_{:?}", b.look),
                phys: b.phys.unwrap_or_else(|| Phys::for_look(b.look)).id().into(),
                kind: kind.into(),
                walkable: b.kind != BrushKind::SolidNonWalkable,
                planes,
                vertices,
                aabb: Aabb { min, max },
                thickness_m: (0..3).map(|k| max[k] - min[k]).fold(f64::INFINITY, f64::min),
                parent: None,
                extras: Default::default(),
            }
        })
        .collect();
    CollisionDocument {
        schema: 1,
        frame: "design metres east X north Y up Z".into(),
        plane_convention: Some("inside: dot(normal,point) <= d".into()),
        volumes,
        extras: Default::default(),
    }
}

/// The build mode's placements for this map: no props, the Ready Room's ten spawns
/// (`game/assets/maps/fjord_range/placements.json`).
pub fn placements_document() -> crate::build_mode::Placements {
    let mut p = crate::build_mode::Placements::empty(MAP_ID);
    p.spawns = (0..10)
        .map(|k| crate::build_mode::SpawnMarker {
            id: format!("spawn_{:02}", k + 1),
            position: [-13.5 + 3.0 * k as f64, SPAWN_Y as f64, 0.0],
            yaw_deg: 90.0,
            mode: "all".into(),
            team: None,
            group: Some("ready_room".into()),
            locked: true,
        })
        .collect();
    p
}

/// The build mode's `map_manifest.json` for this map.
pub fn manifest_json() -> serde_json::Value {
    serde_json::json!({
        "map_id": MAP_ID,
        "title": "Fjord range",
        "kit_scenes": ["kit.glb"],
        "collision": "collision.json",
        "placements": "placements.json",
        "core_bounds_design": [SITE.x0, SITE.y0, SITE.x1, SITE.y1],
        "note": "Code-built (vetf_sim maps/fjord_range.rs); these files are written from it by the export_brushes example for build_mode_check.",
    })
}

/// The course start (design), for tests and the tutorial.
pub const COURSE_START: (f32, f32) = (92.0, -48.5);
/// How far the course moved east from The Yard's.
pub const COURSE_SHIFT: f32 = COURSE_DX;

#[path = "fjord_stations.rs"]
pub mod stations;

#[path = "fjord_props.rs"]
pub mod props;

#[cfg(test)]
#[path = "fjord_range_tests.rs"]
mod tests;
