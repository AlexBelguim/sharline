//! SKYFOOT's playable space (MAP.md 4, 6, 7): the first pass builds the core that MAP.md puts at the heart of
//! the map, in full: **the Anchor** (the skirt and its ring hall, the terrace and its winch drums, the platform with
//! the cradle, its boarding screen and the pit under the car, the collar and its gallery), **the Dispatch Tower**
//! (six floors, the ops deck, the outside fire stair, the skybridge and zipline Z1), **the Tension Hall** (floor,
//! galleries, sledges, the Tension Bay, the cuttings at both ends), **the Processional** and **the Visitor Centre**,
//! **the yards' west lead** (tracks, wagons, pod stacks, the signal gantry, Z3 and J4) and **the Rim** with the
//! lower terrace (three rim ramps and the uphill zipline Z5). The rest of the map stands as massing (solid blocks
//! with no interiors): Spindle's blocks, the crew camp's cabins, the Pod Works hangar, the power plant, the Lamp
//! House, the cooling stacks and the Freight Gate's relay mast. BUILD_NOTES.md lists what is left for later.
//!
//! Design frame: x east, y north, z up, metres, origin at the south-west corner (MAP.md 4); the plateau is z 0.
//! Everything is axis-aligned boxes (the collision has no rotation): the round anchor is built square, the drums
//! and stacks are octagons made of three boxes inside them. Each drawn brush carries a [`Role`] for the art kit
//! (`val_etf` `new_maps/plumb_line`), which models that role in exactly that box.

use super::climber;
use crate::build_mode::blockout::{BlockoutPiece, export_piece};
use crate::build_mode::data::BuilderData;
use crate::level::{Level, SpawnPoint, Team, Zipline};
use crate::maps::{Builder, Dir, FloorPlan, Opening, Rect, WallDef, box_walls, design, design_yaw};
use crate::movement::collision::{Brush, BrushKind, Look as L};
use glam::Vec3;

// ---------------------------------------------------------------------------------------------- the frame
/// The map's bounds (MAP.md 4: 1000 x 880 m).
pub(crate) const SITE: Rect = Rect::new(0.0, 0.0, 1000.0, 880.0);
/// [`SITE`] as (x0, y0, x1, y1), for the art crate.
pub const SITE_BOUNDS: (f32, f32, f32, f32) = (0.0, 0.0, 1000.0, 880.0);
pub const KILL_Z: f32 = -40.0;
/// The clip ceiling, except over the climber's shaft ([`SHAFT`]), which is open to [`SHAFT_CEILING`].
pub const CEILING: f32 = 60.0;
pub(crate) const SHAFT: Rect = Rect::new(490.0, 460.0, 510.0, 480.0);
pub const SHAFT_CEILING: f32 = 440.0;
/// The plateau's ground slab and the lower terrace's level and slab.
const SLAB: f32 = 2.0;
pub const LOWER_Z: f32 = -14.0;
/// The lower terrace below the Rim (MAP.md 4: Spindle and the Drop): three rects, stepping down the escarpment.
pub(crate) const LOWER: [Rect; 3] =
    [Rect::new(0.0, 0.0, 300.0, 400.0), Rect::new(300.0, 0.0, 460.0, 330.0), Rect::new(460.0, 0.0, 540.0, 200.0)];
/// Whether `(x, y)` lies on the lower terrace's side of the Rim's control line ([`LOWER`]).
pub fn lower(x: f32, y: f32) -> bool {
    LOWER.iter().any(|r| x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1)
}
/// The Rim's old walls (2 m thick, on the plateau side of each edge of the lower terrace): the plateau's slabs stop
/// at them. The Rim itself is `terrain::rim`: a broken lip, the rock strip's prisms behind it ([`Role::Cliff`]) and
/// the height field's ground on both sides.
pub(crate) const RIM: [Rect; 7] = [
    Rect::new(0.0, 400.0, 302.0, 402.0),
    Rect::new(300.0, 330.0, 302.0, 400.0),
    Rect::new(302.0, 330.0, 462.0, 332.0),
    Rect::new(460.0, 200.0, 462.0, 330.0),
    Rect::new(462.0, 200.0, 542.0, 202.0),
    Rect::new(540.0, 0.0, 542.0, 160.0),
    Rect::new(540.0, 170.0, 542.0, 200.0),
];
/// Spindle's streets: the lower terrace's asphalt (where the height field is the ground, the art paints it).
pub const SPINDLE_STREETS: [Rect; 2] = [Rect::new(170.0, 100.0, 445.0, 330.0), Rect::new(170.0, 330.0, 300.0, 380.0)];
/// The cooling reservoir along the north edge, its bank, and its surface.
pub(crate) const RESERVOIR: Rect = Rect::new(380.0, 838.0, 1000.0, 880.0);
const BANK: Rect = Rect::new(380.0, 836.0, 1000.0, 838.0);
pub const WATER_Z: f32 = -2.5;

// ---------------------------------------------------------------------------------------------- the anchor
/// The cradle's centre: the climber docks here and the Line rises from it (MAP.md 6.1).
pub const CRADLE: (f32, f32) = (500.0, 470.0);
/// The skirt (a ring building 0..8 round the core), the core under the platform, their levels.
pub const SKIRT: Rect = Rect::new(440.0, 410.0, 560.0, 530.0);
pub const CORE: Rect = Rect::new(460.0, 430.0, 540.0, 510.0);
pub const TERRACE_Z: f32 = 8.0;
pub const PLATFORM_Z: f32 = 12.0;
const SKIRT_T: f32 = 1.0;
const RING_CEIL: f32 = 7.4;
const PARAPET_H: f32 = 1.0;
/// The pit under the docked car (open while the car is away), its floor, and the tunnel from it out to the terrace.
pub(crate) const PIT: Rect = Rect::new(491.7, 461.7, 508.3, 478.3);
pub const PIT_Z: f32 = 9.0;
const TUNNEL: Rect = Rect::new(498.5, 430.0, 501.5, 461.7);
const TUNNEL_RAMP: Rect = Rect::new(498.5, 430.0, 501.5, 434.0);
const TUNNEL_CEIL: f32 = 11.6;
/// The ribbon's anchor block in the pit (under the docked car's floor).
pub(crate) const RIBBON_ANCHOR: (Rect, f32) = (Rect::new(497.8, 469.6, 502.2, 470.4), RIBBON_TOP);
/// The ribbon anchor's top, where the drawn ribbon starts.
pub const RIBBON_TOP: f32 = 11.3;
/// The boarding screen round the cradle (player clips: bullets pass), its height and the gates' gaps.
pub const FENCE_HALF: f32 = 10.3;
pub const FENCE_H: f32 = 3.0;
pub const GATE_W: f32 = 4.0;
const FENCE_T: f32 = 0.15;
/// The collar: four legs on a 30 m square, the gallery at +24 with its hole for the car, its legs' top.
pub const COLLAR_HALF: f32 = 15.0;
pub const COLLAR_LEG: f32 = 1.5;
pub const GALLERY_Z: f32 = 24.0;
pub const GALLERY_HOLE: f32 = 8.5;
/// The gallery's leap gaps in its inner rail (west and east, MAP.md 7.3 J2).
const LEAP_GAP: f32 = 1.5;
/// The stairs from the platform up to the gallery (sloped steel slabs).
pub const GALLERY_STAIRS: [(Rect, Dir); 2] =
    [(Rect::new(466.0, 478.0, 485.0, 481.0), Dir::East), (Rect::new(515.0, 459.0, 534.0, 462.0), Dir::West)];
/// The winch drums on the terrace's corners (octagons, Ø 8 m, 6 m tall: the platform sentries stand on them).
pub const DRUMS: [(f32, f32); 4] = [(450.0, 420.0), (550.0, 420.0), (550.0, 520.0), (450.0, 520.0)];
pub const DRUM_R: f32 = 4.0;
pub const DRUM_TOP: f32 = 14.0;
/// The ramps from the ground up to the terrace: (landing, ramp, the way the ramp rises).
pub const SKIRT_RAMPS: [(Rect, Rect, Dir); 4] = [
    (Rect::new(510.0, 530.5, 516.0, 536.5), Rect::new(516.0, 530.5, 540.0, 536.5), Dir::West),
    (Rect::new(470.0, 403.5, 476.0, 409.5), Rect::new(446.0, 403.5, 470.0, 409.5), Dir::East),
    (Rect::new(560.5, 476.0, 566.5, 482.0), Rect::new(560.5, 482.0, 566.5, 506.0), Dir::South),
    (Rect::new(433.5, 458.0, 439.5, 464.0), Rect::new(433.5, 434.0, 439.5, 458.0), Dir::North),
];
/// The stairs from the terrace up to the platform (solid wedges against the core).
pub const TERRACE_STAIRS: [(Rect, Dir); 4] = [
    (Rect::new(516.0, 423.0, 519.0, 430.0), Dir::North),
    (Rect::new(481.0, 510.0, 484.0, 517.0), Dir::South),
    (Rect::new(453.0, 481.0, 460.0, 484.0), Dir::East),
    (Rect::new(540.0, 456.0, 547.0, 459.0), Dir::West),
];
/// The four portals through the skirt (MAP.md 6.1: north to the Tension Hall, east the shuttle spur, south the
/// Processional, west to the tower) and their height.
const PORTAL_W: f32 = 8.0;
const PORTAL_H: f32 = 5.0;
/// The Authority's dispatch office in the ring hall's north-east corner.
pub(crate) const OFFICE: Rect = Rect::new(540.0, 510.0, 560.0, 530.0);

// ---------------------------------------------------------------------------------------------- the tension hall
/// The sunken hall north of the anchor (MAP.md 6.2): floor, the plateau, roof; the Tension Bay at its north end.
pub(crate) const HALL: Rect = Rect::new(472.0, 545.0, 528.0, 702.0);
pub const HALL_FLOOR: f32 = -6.0;
pub const HALL_ROOF: f32 = 4.0;
const HALL_T: f32 = 0.4;
/// The galleries along both long walls, at plateau level, and the stairs down from their south ends.
const HALL_GALLERY_W: f32 = 4.0;
const HALL_GALLERY_Y: (f32, f32) = (545.2, 655.0);
/// The four counterweight sledges at rest (M2): footprint and heights.
pub(crate) const SLEDGES: [(Rect, f32, f32); 4] = [
    (Rect::new(480.0, 560.0, 488.0, 572.0), HALL_FLOOR, HALL_FLOOR + 5.0),
    (Rect::new(480.0, 590.0, 488.0, 602.0), HALL_FLOOR, HALL_FLOOR + 5.0),
    (Rect::new(512.0, 560.0, 520.0, 572.0), HALL_FLOOR, HALL_FLOOR + 5.0),
    (Rect::new(512.0, 590.0, 520.0, 602.0), HALL_FLOOR, HALL_FLOOR + 5.0),
];
/// The cuttings at both ends of the hall: the anchor's north cutting (from the ring hall down to the hall floor)
/// and the Tension Bay's ramp up to the plateau.
/// (The cuttings end at the hall's slab, under its wall's outer face, so neither shares a face with the slab.)
const NORTH_CUT: Rect = Rect::new(494.0, 530.5, 506.0, 544.8);
const BAY_CUT: Rect = Rect::new(494.0, 702.2, 506.0, 730.0);
/// The slack lever's control booth in the Tension Bay (MAP.md 8, I2).
pub(crate) const BOOTH: Rect = Rect::new(478.0, 693.0, 488.0, 700.0);

// ---------------------------------------------------------------------------------------------- the tower
/// The Dispatch Tower (MAP.md 6.3): floors every 6 m, the ops deck at +30, the roof at +36.
pub(crate) const TOWER: Rect = Rect::new(315.0, 490.0, 345.0, 520.0);
pub const TOWER_LEVELS: [f32; 6] = [0.0, 6.0, 12.0, 18.0, 24.0, 30.0];
pub const TOWER_ROOF: f32 = 36.0;
/// The chained gate across the foot of the fire stair's last flight, on the +30 landing (its y0, y1; the lane is the
/// flight's).
const ROOF_GATE: (f32, f32) = (517.05, 517.25);
const TOWER_T: f32 = 0.4;
const TOWER_CORE: Rect = Rect::new(326.0, 501.0, 334.0, 509.0);
/// The outside fire stair on the west face: two lanes, flights between the landings at either end.
pub(crate) const STAIR_LANES: [(f32, f32); 2] = [(312.0, 314.8), (309.0, 312.0)];
const STAIR_RUN: (f32, f32) = (493.0, 517.0);
/// The skybridge from the tower's +12 floor to the platform (MAP.md 6.3).
pub(crate) const BRIDGE: Rect = Rect::new(345.2, 498.0, 460.0, 502.0);
/// The ops deck's balcony for zipline Z1.
pub(crate) const BALCONY: Rect = Rect::new(345.2, 504.5, 349.0, 511.5);

// ---------------------------------------------------------------------------------------------- the processional
/// The Processional from the Visitor Centre to the anchor's south portal (MAP.md 6.9), and the First Splice on it.
pub const PROCESSIONAL: Rect = Rect::new(486.0, 290.0, 514.0, 403.5);
pub const SPLICE: (Rect, Rect, f32) =
    (Rect::new(496.0, 346.0, 504.0, 354.0), Rect::new(498.0, 348.0, 502.0, 352.0), 7.2);
/// The Visitor Centre (two floors and a walkable roof) and its viewing terrace over the Rim.
pub(crate) const VISITOR: Rect = Rect::new(490.0, 225.0, 580.0, 290.0);
pub const VC_FLOOR: f32 = 6.0;
pub const VC_ROOF: f32 = 12.0;
const VC_T: f32 = 0.4;
const VC_ATRIUM: Rect = Rect::new(515.0, 247.0, 535.0, 267.0);
const VC_STAIRS: [(Rect, Dir, f32, f32); 2] = [
    (Rect::new(494.5, 232.0, 497.5, 250.0), Dir::North, 0.0, VC_FLOOR),
    (Rect::new(573.5, 265.0, 576.5, 283.0), Dir::South, VC_FLOOR, VC_ROOF),
];
pub(crate) const VC_TERRACE: Rect = Rect::new(476.0, 238.0, 489.8, 278.0);

// ---------------------------------------------------------------------------------------------- the yards
/// The yards' west lead (MAP.md 6.4): the tracks' centre lines, the wagons on them, the gantry.
pub const TRACKS: [f32; 6] = [350.0, 380.0, 410.0, 440.0, 500.0, 530.0];
pub const TRACK_X: (f32, f32) = (600.0, 820.0);
pub(crate) const GANTRY: Rect = Rect::new(655.0, 340.0, 659.0, 540.0);
pub const GANTRY_Z: f32 = 10.0;
const GANTRY_LEGS: [f32; 6] = [365.0, 395.0, 425.0, 455.0, 485.0, 515.0];
const GANTRY_STAIR: Rect = Rect::new(655.0, 312.0, 659.0, 340.0);
/// A cargo pod's footprint (hexagonal, 2.4 m across the flats) and height.
pub const POD_W: f32 = 2.4;
pub const POD_H: f32 = 2.6;
/// A flat wagon: length, width, deck height.
pub const WAGON: (f32, f32, f32) = (16.0, 2.8, 1.3);

// ---------------------------------------------------------------------------------------------- spawns
/// Team spawns for TDM / FFA: team A west of the tower, team B east of the anchor on the yards' lead.
pub(crate) const SPAWN_A: Rect = Rect::new(268.0, 470.0, 300.0, 545.0);
pub(crate) const SPAWN_B: Rect = Rect::new(605.0, 425.0, 640.0, 515.0);

// ---------------------------------------------------------------------------------------------- what the art draws
/// A building's style (the art picks walls, trims and windows by it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    Anchor,
    Hall,
    Tower,
    Visitor,
    Booth,
    Office,
    Bridge,
    /// Spindle's prefab blocks: the colour (0..4).
    Spindle(u8),
    Hangar,
    Turbine,
    Camp,
}

/// A prop-like piece with its own model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Thing {
    Kiosk,
    CableTray,
    PodCradle,
    Bollard,
    Planter,
    Bench,
    BannerMast,
    Plinth,
    Splice,
    /// A flat wagon (its deck down to the rails).
    Wagon,
    /// A column of hexagonal cargo pods, `POD_H` each.
    Pods,
    Cabin,
    Deadman,
    CableBundle,
    Console,
    /// The scale model of the Line in the Visitor Centre's atrium.
    LineModel,
    ZipPylon,
    RelayMast,
    WaterTower,
    /// Furniture that loose loot lies on ([`FURNITURE`]): a desk (0.76 m), a shelf unit (1.5 m), a shop counter.
    Desk,
    Shelf,
    Counter,
    /// A massing Spindle block's balcony slab (its railing is scenery), roof units: an air-conditioning unit, a water
    /// tank on its stand and the stair's head house ([`spindle_extras`]).
    Balcony,
    RoofUnit,
    RoofTank,
    HeadHouse,
}

/// A massing Spindle block's facade (the art dresses each kind its own way; [`spindle_extras`] puts its solid parts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Facade {
    /// Flats: punched windows with shutters, balconies on the long faces.
    Flats,
    /// Shops under flats: a shop front with an awning and a sign on the ground floor.
    Shops,
    /// Offices and the school: ribbon windows round every storey.
    Offices,
    /// A depot: roller doors on the ground floor, a strip of high windows.
    Depot,
}

/// A massing Spindle block's facade, picked from its south-west corner (design metres).
pub fn spindle_facade(x0: f32, y0: f32, h: f32) -> Facade {
    let k = ((x0 * 0.37 + y0 * 0.61).sin() * 4375.85).fract().abs();
    if h < 8.0 {
        if k < 0.5 { Facade::Depot } else { Facade::Shops }
    } else if k < 0.4 {
        Facade::Flats
    } else if k < 0.72 {
        Facade::Shops
    } else {
        Facade::Offices
    }
}

/// A Spindle storey's height (m).
pub const SPINDLE_STOREY: f32 = 3.5;

/// A massing Spindle block's solid extras: the roof's parapet, its units, and the balconies on its long faces (each
/// with its role and box, design frame).
pub fn spindle_extras(x0: f32, y0: f32, x1: f32, y1: f32, h: f32, colour: u8) -> Vec<(Role, [f32; 6])> {
    let z1 = LOWER_Z + h;
    let mut v = Vec::new();
    // the parapet round the roof (0.6 high, 0.25 thick), its corners on the south and north runs
    let (p, ph) = (0.25, 0.6);
    let par = Role::Parapet(Style::Spindle(colour));
    v.push((par, [x0, y0, z1, x1, y0 + p, z1 + ph]));
    v.push((par, [x0, y1 - p, z1, x1, y1, z1 + ph]));
    v.push((par, [x0, y0 + p, z1, x0 + p, y1 - p, z1 + ph]));
    v.push((par, [x1 - p, y0 + p, z1, x1, y1 - p, z1 + ph]));
    let hash = |s: u32| ((x0 * 12.9898 + y0 * 78.233 + s as f32 * 37.719).sin() * 43758.547).fract().abs();
    let facade = spindle_facade(x0, y0, h);
    // the roof's units (clear of the parapet by a metre)
    let (w, d) = (x1 - x0, y1 - y0);
    let hx = x0 + 1.5 + hash(1) * (w * 0.35);
    v.push((Role::Thing(Thing::HeadHouse), [hx, y1 - 1.0 - 3.2, z1, hx + 2.6, y1 - 1.0, z1 + 2.6]));
    // (an air handler: the art's `hvac` prop, 2.4 x 1.3 x 1.45)
    let ax = x1 - 1.4 - 2.4 - hash(2) * (w * 0.3);
    v.push((Role::Thing(Thing::RoofUnit), [ax, y0 + 1.3, z1, ax + 2.4, y0 + 2.6, z1 + 1.45]));
    if hash(3) < 0.6 {
        let ax = x0 + 1.4 + hash(4) * (w * 0.25);
        v.push((Role::Thing(Thing::RoofUnit), [ax, y0 + 1.3, z1, ax + 2.4, y0 + 2.6, z1 + 1.45]));
    }
    if matches!(facade, Facade::Flats | Facade::Shops) && h > 8.0 {
        let tx = x1 - 1.2 - 2.2;
        v.push((
            Role::Thing(Thing::RoofTank),
            [tx, y1 - 1.2 - 2.2 - d * 0.1, z1, tx + 2.2, y1 - 1.2 - d * 0.1, z1 + 3.0],
        ));
    }
    // balconies: on the flats' long (south and north) faces, two a storey above the ground floor
    if facade == Facade::Flats {
        let storeys = (h / SPINDLE_STOREY).round() as i32;
        for k in 1..storeys {
            let z = LOWER_Z + SPINDLE_STOREY * k as f32;
            for (s0, s1) in [(x0 + 2.0, x0 + 5.4), (x1 - 5.4, x1 - 2.0)] {
                v.push((Role::Thing(Thing::Balcony), [s0, y0 - 1.1, z - 0.18, s1, y0, z]));
                v.push((Role::Thing(Thing::Balcony), [s0, y1, z - 0.18, s1, y1 + 1.1, z]));
            }
        }
    }
    v
}

/// What a drawn brush is, for the art kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// The plateau's surface; its look says earth, paving, gravel, asphalt or concrete apron.
    Ground,
    /// The lower terrace's surface.
    Lower,
    /// The Rim's banded rock.
    RimWall,
    /// The Shift Incline's track bed (the art draws the ballast with the track).
    TrackBed,
    /// A prism of the Rim's rock strip (`terrain::rim`): the art draws the whole face and its cap from the lip.
    Cliff,
    Water,
    Bank,
    Wall(Style),
    Parapet(Style),
    /// A floor, deck or roof (look Floor, Roof or Glass).
    Slab(Style),
    /// A solid mass: the anchor's core, the tower's core, a massing building.
    Block(Style),
    /// A solid wedge (a ramp or a concrete stair) rising toward `ramp`.
    Ramp,
    /// A sloped steel stair slab.
    Stair,
    Rail,
    Post,
    /// The cuttings' retaining walls.
    Retaining,
    /// A player clip drawn as mesh: the cradle's boarding screen, the fire stair's cage.
    Screen,
    /// Part of an octagon (a drum, a stack, the Lamp House): the octagon draws it ([`PlumbArt::octagons`]).
    InOctagon,
    Thing(Thing),
    /// The collar's legs (the lattice round them is scenery).
    CollarLeg,
    /// The gallery's ring.
    Gallery,
    /// The fallen ribbon's chute over the Rim (a sloped slab at its own heading: the art draws the whole ribbon).
    Ribbon,
}

/// One drawn brush: its role, look and Bevy-space box (a ramp rises toward `ramp`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub role: Role,
    pub look: L,
    pub min: Vec3,
    pub max: Vec3,
    pub ramp: Option<Vec3>,
    /// A sloped stair slab (not a solid wedge).
    pub slab: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningKind {
    Door,
    Window,
    /// A big opening with no frame of its own (the anchor's portals, the cuttings' mouths).
    Portal,
}

/// A hole in a wall (Bevy-space box through the wall), for its frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtOpening {
    pub kind: OpeningKind,
    pub style: Style,
    pub min: Vec3,
    pub max: Vec3,
}

/// What an octagon is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OctaKind {
    Drum,
    CoolingStack,
    LampHouse,
}

/// An upright octagonal prism (design frame): flat-to-flat 2 `r`, from `z0` to `z1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Octagon {
    pub kind: OctaKind,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub z0: f32,
    pub z1: f32,
}

/// The art's view of the map.
#[derive(Debug, Clone, Default)]
pub struct PlumbArt {
    pub pieces: Vec<Piece>,
    pub openings: Vec<ArtOpening>,
    pub octagons: Vec<Octagon>,
    /// The fill pass's blockout pieces (the art draws each by its shape and paint, or as a prop by its id).
    pub fill: Vec<BlockoutPiece>,
    /// The fill's brushes in the level's world (they are not in [`PlumbArt::pieces`]).
    pub fill_brushes: std::ops::Range<usize>,
}

struct Kit {
    b: Builder,
    art: PlumbArt,
}

impl Kit {
    /// Run `f` and tag every drawn brush it added (solid, or a clip with a look) with `role`.
    fn with(&mut self, role: Role, f: impl FnOnce(&mut Builder)) {
        let from = self.b.world.brushes.len();
        f(&mut self.b);
        for br in &self.b.world.brushes[from..] {
            if br.look != L::Invisible {
                let slab = br.planes.len() > 7;
                self.art.pieces.push(Piece { role, look: br.look, min: br.min, max: br.max, ramp: br.ramp, slab });
            }
        }
    }

    fn solid(&mut self, role: Role, r: Rect, z0: f32, z1: f32, look: L) {
        self.with(role, |b| b.solid(r, z0, z1, look));
    }

    fn ramp(&mut self, role: Role, r: Rect, z0: f32, z1: f32, rise: Dir, look: L) {
        self.with(role, |b| b.ramp(r, z0, z1, rise, BrushKind::Solid, look));
    }

    fn stair(&mut self, r: Rect, z0: f32, z1: f32, rise: Dir) {
        self.with(Role::Stair, |b| b.world.push(climber::stair_slab(r, z0, z1, rise, BrushKind::Solid, L::Metal)));
    }

    fn screen(&mut self, r: Rect, z0: f32, z1: f32) {
        self.with(Role::Screen, |b| b.add(r, z0, z1, BrushKind::PlayerClip, L::Fence));
    }

    fn walls(&mut self, style: Style, walls: &[WallDef], doors: &[Opening], windows: &[Opening], portals: &[Opening]) {
        for (kind, list) in [(OpeningKind::Door, doors), (OpeningKind::Window, windows), (OpeningKind::Portal, portals)]
        {
            for o in list {
                let t = walls.iter().find(|w| w.line == o.line).map_or(0.4, |w| w.t);
                let (min, max) = o.line.rect(o.a0, o.a1, t).bevy_box(o.z0, o.z1);
                self.art.openings.push(ArtOpening { kind, style, min, max });
            }
        }
        let all: Vec<Opening> = doors.iter().chain(windows).chain(portals).copied().collect();
        for w in walls {
            self.with(Role::Wall(style), |b| cut_wall(b, w, &all));
        }
    }

    /// An upright octagon of flat-to-flat `2 r`: three boxes inside it (the art draws the octagon).
    fn octagon(&mut self, kind: OctaKind, x: f32, y: f32, r: f32, z0: f32, z1: f32, look: L) {
        let c = r * (std::f32::consts::FRAC_PI_8).tan();
        let d = r * std::f32::consts::FRAC_1_SQRT_2 * 1.0;
        // the corner of a regular octagon with flats at `r` lies at (r, c); the inscribed square reaches d
        for (hx, hy) in [(r, c), (c, r), (d.min(r), d.min(r))] {
            self.solid(Role::InOctagon, Rect::new(x - hx, y - hy, x + hx, y + hy), z0, z1, look);
        }
        self.art.octagons.push(Octagon { kind, x, y, r, z0, z1 });
    }
}

/// A wall with its openings cut out, where openings may stand over each other (a door under a window on the floor
/// above): the wall is split at every opening's ends, and each slice is solid between the openings it crosses.
/// Neighbouring slices with the same solid spans are merged. (`Builder::wall` leaves the part under an upper opening
/// solid all the way down, which shuts a door beneath it.)
fn cut_wall(b: &mut Builder, w: &WallDef, openings: &[Opening]) {
    let (a0, a1) = (w.a0 - w.t / 2.0, w.a1 + w.t / 2.0);
    let holes: Vec<(f32, f32, f32, f32)> = openings
        .iter()
        .filter(|o| o.line.same(w.line) && o.a0 < a1 && o.a1 > a0 && o.z0 < w.z1 && o.z1 > w.z0)
        .map(|o| (o.a0.max(a0), o.a1.min(a1), o.z0.max(w.z0), o.z1.min(w.z1)))
        .collect();
    let mut cuts: Vec<f32> = [a0, a1].into_iter().chain(holes.iter().flat_map(|h| [h.0, h.1])).collect();
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-4);
    // each slice's solid spans (z0, z1)
    let solids = |s: f32, e: f32| -> Vec<(f32, f32)> {
        let mid = (s + e) / 2.0;
        let mut gaps: Vec<(f32, f32)> = holes.iter().filter(|h| h.0 <= mid && h.1 >= mid).map(|h| (h.2, h.3)).collect();
        gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut out = vec![];
        let mut z = w.z0;
        for (g0, g1) in gaps {
            if g0 > z + 1e-4 {
                out.push((z, g0));
            }
            z = z.max(g1);
        }
        if w.z1 > z + 1e-4 {
            out.push((z, w.z1));
        }
        out
    };
    let mut run: Option<(f32, f32, Vec<(f32, f32)>)> = None;
    for pair in cuts.windows(2) {
        let (s, e) = (pair[0], pair[1]);
        if e - s < 1e-4 {
            continue;
        }
        let spans = solids(s, e);
        match &mut run {
            Some((_, end, sp)) if *sp == spans && (*end - s).abs() < 1e-4 => *end = e,
            _ => {
                if let Some((rs, re, sp)) = run.take() {
                    for (z0, z1) in sp {
                        b.solid(w.line.rect(rs, re, w.t), z0, z1, w.look);
                    }
                }
                run = Some((s, e, spans));
            }
        }
    }
    if let Some((rs, re, sp)) = run {
        for (z0, z1) in sp {
            b.solid(w.line.rect(rs, re, w.t), z0, z1, w.look);
        }
    }
}

/// Openings that keep clear of `taken` (the same line and overlapping heights): windows never cut into a door.
fn clear_of(list: Vec<Opening>, taken: &[Opening]) -> Vec<Opening> {
    list.into_iter()
        .filter(|o| {
            !taken
                .iter()
                .any(|t| t.line == o.line && t.a0 < o.a1 + 0.3 && o.a0 < t.a1 + 0.3 && t.z0 < o.z1 && o.z0 < t.z1)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------- the ground

fn ground(k: &mut Kit) {
    let mut g = FloorPlan::new(SITE, L::Ground);
    // the anchor's apron and the roads round it, the Processional, the yards' ballast
    g.patch(Rect::new(420.0, 390.0, 580.0, 545.0), L::Concrete);
    g.patch(Rect::new(560.0, 462.0, 655.0, 478.0), L::Asphalt);
    g.patch(Rect::new(345.0, 494.0, 420.0, 506.0), L::Asphalt);
    g.patch(Rect::new(420.0, 545.0, 580.0, 740.0), L::Concrete);
    g.patch(PROCESSIONAL, L::Paving);
    g.patch(Rect::new(470.0, 205.0, 600.0, 290.0), L::Paving);
    g.patch(Rect::new(TRACK_X.0 + 20.0, 330.0, TRACK_X.1, 545.0), L::Gravel);
    g.patch(Rect::new(300.0, 480.0, 360.0, 530.0), L::Paving);
    // the fill's enterable buildings: concrete floors where the massing stood
    let hollow: Vec<Rect> = super::data::PlumbData::embedded()
        .fill
        .hollow
        .iter()
        .map(|&(x0, y0, x1, y1)| Rect::new(x0, y0, x1, y1))
        .collect();
    let below = |r: &Rect| LOWER.iter().any(|q| r.x0 >= q.x0 && r.x1 <= q.x1 && r.y0 >= q.y0 && r.y1 <= q.y1);
    for r in hollow.iter().filter(|r| !below(r)) {
        g.patch(*r, L::Concrete);
    }
    // (the cuttings with their retaining walls: the walls' tops are the surface there)
    let cuts = [NORTH_CUT, BAY_CUT].map(|c| Rect::new(c.x0 - 1.0, c.y0, c.x1 + 1.0, c.y1));
    for r in LOWER.iter().chain(&RIM).chain([&BANK, &RESERVOIR, &HALL.grow(HALL_T / 2.0), &cuts[0], &cuts[1]]) {
        g.cut(*r);
    }
    // the ground's relief (`terrain`): the height field is the ground in its regions, so the slabs stop there
    let terrain = &super::data::PlumbData::embedded().terrain;
    let region = |r: &super::data::TerrainRegion| Rect::new(r.rect.0, r.rect.1, r.rect.2, r.rect.3);
    for r in &terrain.regions {
        g.cut(region(r));
    }
    for &(r, look) in g.pieces() {
        k.solid(Role::Ground, r, -SLAB, 0.0, look);
    }
    // the lower terrace and the Rim
    let mut lower = FloorPlan::new(LOWER[0], L::Gravel);
    for r in &LOWER[1..] {
        lower.patch(*r, L::Gravel);
    }
    // Spindle's streets
    for r in SPINDLE_STREETS {
        lower.patch(r, L::Asphalt);
    }
    for r in hollow.iter().filter(|r| below(r)) {
        lower.patch(*r, L::Concrete);
    }
    for r in &terrain.regions {
        lower.cut(region(r));
    }
    for &(r, look) in lower.pieces() {
        k.solid(Role::Lower, r, LOWER_Z - SLAB, LOWER_Z, look);
    }
    // the Rim: the rock strip behind its lip, its face exactly the lip's line (the art draws the face and the cap)
    let strip = super::terrain::rim().lip.brushes(LOWER_Z - SLAB, 0.0, L::Rock);
    k.with(Role::Cliff, |b| strip.into_iter().for_each(|br| b.world.push(br)));
    // the bank over the West Road's culvert, beside and over its pipe (the culvert's headwalls are a kit piece)
    for (x0, y0, x1, y1, z0, z1) in super::terrain::culvert_banks() {
        k.solid(Role::Ground, Rect::new(x0, y0, x1, y1), z0, z1, L::Gravel);
    }
    // (the Rim Road is graded into the height field: `terrain.grades`)
    k.solid(Role::Bank, BANK, WATER_Z - 3.5, 0.0, L::Concrete);
    k.solid(Role::Water, RESERVOIR, WATER_Z - 3.5, WATER_Z, L::Water);
    k.b.clip(BANK, 0.0, CEILING);
}

// ---------------------------------------------------------------------------------------------- the anchor

fn anchor(k: &mut Kit) {
    let (cx, cy) = CRADLE;
    // the skirt: its walls, portals and slit windows, the terrace over the ring hall, the parapet
    let portals = [
        Opening::y(SKIRT.y1, cx - PORTAL_W / 2.0, cx + PORTAL_W / 2.0, 0.0, PORTAL_H),
        Opening::y(SKIRT.y0, cx - PORTAL_W / 2.0, cx + PORTAL_W / 2.0, 0.0, PORTAL_H),
        Opening::x(SKIRT.x1, cy - PORTAL_W / 2.0, cy + PORTAL_W / 2.0, 0.0, PORTAL_H),
        Opening::x(SKIRT.x0, cy - PORTAL_W / 2.0, cy + PORTAL_W / 2.0, 0.0, PORTAL_H),
    ];
    let mut windows = vec![];
    for d in [-34.0, -20.0, 20.0, 34.0] {
        for (y, x) in [(SKIRT.y0, SKIRT.x0), (SKIRT.y1, SKIRT.x1)] {
            windows.push(Opening::y(y, cx + d - 1.5, cx + d + 1.5, 2.6, 4.2));
            windows.push(Opening::x(x, cy + d - 1.5, cy + d + 1.5, 2.6, 4.2));
        }
    }
    let walls = box_walls(SKIRT, 0.0, TERRACE_Z, SKIRT_T, L::Concrete);
    k.walls(Style::Anchor, &walls, &[], &windows, &portals);
    for r in SKIRT.grow(-SKIRT_T / 2.0).subtract(&CORE) {
        k.solid(Role::Slab(Style::Anchor), r, RING_CEIL, TERRACE_Z, L::Floor);
    }
    let gaps: Vec<Opening> = SKIRT_RAMPS
        .iter()
        .map(|(landing, _, _)| {
            if (landing.y0 - SKIRT.y1).abs() < 1.0 || (landing.y1 - SKIRT.y0).abs() < 1.0 {
                let y = if (landing.y0 - SKIRT.y1).abs() < 1.0 { SKIRT.y1 } else { SKIRT.y0 };
                Opening::y(y, landing.x0, landing.x1, TERRACE_Z, TERRACE_Z + PARAPET_H)
            } else {
                let x = if (landing.x0 - SKIRT.x1).abs() < 1.0 { SKIRT.x1 } else { SKIRT.x0 };
                Opening::x(x, landing.y0, landing.y1, TERRACE_Z, TERRACE_Z + PARAPET_H)
            }
        })
        .collect();
    for w in box_walls(SKIRT, TERRACE_Z, TERRACE_Z + PARAPET_H, SKIRT_T, L::Concrete) {
        k.with(Role::Parapet(Style::Anchor), |b| cut_wall(b, &w, &gaps));
    }
    // the ramps up to the terrace and the stairs on to the platform
    for (landing, ramp, rise) in SKIRT_RAMPS {
        k.solid(Role::Block(Style::Anchor), landing, 0.0, TERRACE_Z, L::Concrete);
        k.ramp(Role::Ramp, ramp, 0.0, TERRACE_Z, rise, L::Concrete);
    }
    for (r, rise) in TERRACE_STAIRS {
        k.ramp(Role::Ramp, r, TERRACE_Z, PLATFORM_Z, rise, L::Metal);
    }
    // the ring hall's pillars and the dispatch office
    for (x, y) in ring_pillars() {
        k.solid(Role::Post, Rect::new(x - 0.6, y - 0.6, x + 0.6, y + 0.6), 0.0, RING_CEIL, L::Concrete);
    }
    let o = OFFICE;
    let office = [
        WallDef::seg(o.x0, o.y0, o.x0, o.y1 - SKIRT_T / 2.0, 0.0, RING_CEIL, 0.3),
        WallDef::seg(o.x0, o.y0, o.x1 - SKIRT_T / 2.0, o.y0, 0.0, RING_CEIL, 0.3),
    ];
    let doors = [Opening::x(o.x0, 517.0, 519.2, 0.0, 2.4), Opening::y(o.y0, 547.0, 549.2, 0.0, 2.4)];
    let wins = [Opening::x(o.x0, 522.0, 527.0, 1.0, 2.4), Opening::y(o.y0, 552.0, 557.0, 1.0, 2.4)];
    k.walls(Style::Office, &office, &doors, &wins, &[]);
    // the core under the platform: the pit under the car and the tunnel from it out to the south terrace
    for r in CORE.subtract(&TUNNEL_RAMP) {
        k.solid(Role::Block(Style::Anchor), r, 0.0, PIT_Z, L::Concrete);
    }
    k.solid(Role::Block(Style::Anchor), TUNNEL_RAMP, 0.0, TERRACE_Z, L::Concrete);
    k.ramp(Role::Ramp, TUNNEL_RAMP, TERRACE_Z, PIT_Z, Dir::North, L::Concrete);
    for r in CORE.subtract(&PIT) {
        for q in r.subtract(&TUNNEL) {
            k.solid(Role::Block(Style::Anchor), q, PIT_Z, TUNNEL_CEIL, L::Concrete);
        }
    }
    for r in CORE.subtract(&PIT) {
        k.solid(Role::Slab(Style::Anchor), r, TUNNEL_CEIL, PLATFORM_Z, L::Concrete);
    }
    let (ra, top) = RIBBON_ANCHOR;
    k.solid(Role::Thing(Thing::PodCradle), ra, PIT_Z, top, L::Metal);
    // the terrace's winch drums
    for (x, y) in DRUMS {
        k.octagon(OctaKind::Drum, x, y, DRUM_R, TERRACE_Z, DRUM_TOP, L::Metal);
    }
    // the boarding screen round the cradle, with the gates' gaps (the leaves are movers)
    let h = FENCE_HALF;
    let g = GATE_W / 2.0;
    let t = FENCE_T / 2.0;
    for (a0, a1) in [(-h - t, -g), (g, h + t)] {
        k.screen(Rect::new(cx + a0, cy - h - t, cx + a1, cy - h + t), PLATFORM_Z, PLATFORM_Z + FENCE_H);
        k.screen(Rect::new(cx + a0, cy + h - t, cx + a1, cy + h + t), PLATFORM_Z, PLATFORM_Z + FENCE_H);
        k.screen(
            Rect::new(cx - h - t, cy + a0 + 2.0 * t, cx - h + t, cy + a1 - 2.0 * t),
            PLATFORM_Z,
            PLATFORM_Z + FENCE_H,
        );
        k.screen(
            Rect::new(cx + h - t, cy + a0 + 2.0 * t, cx + h + t, cy + a1 - 2.0 * t),
            PLATFORM_Z,
            PLATFORM_Z + FENCE_H,
        );
    }
    // platform cover: two control kiosks, cable trays, pod cradles, bollards at the gates
    for r in [Rect::new(474.0, 486.0, 478.0, 489.0), Rect::new(522.0, 451.0, 526.0, 454.0)] {
        k.solid(Role::Thing(Thing::Kiosk), r, PLATFORM_Z, PLATFORM_Z + 2.6, L::Wall);
    }
    for r in [
        Rect::new(470.0, 446.0, 484.0, 446.6),
        Rect::new(516.0, 493.4, 530.0, 494.0),
        Rect::new(466.0, 458.0, 466.6, 470.0),
        Rect::new(533.4, 474.0, 534.0, 486.0),
    ] {
        k.solid(Role::Thing(Thing::CableTray), r, PLATFORM_Z, PLATFORM_Z + 0.9, L::Metal);
    }
    for r in [Rect::new(470.0, 494.0, 473.0, 496.0), Rect::new(527.0, 440.0, 530.0, 442.0)] {
        k.solid(Role::Thing(Thing::PodCradle), r, PLATFORM_Z, PLATFORM_Z + 1.2, L::Metal);
    }
    for (x, y) in
        [(cx - 4.0, cy - h - 2.0), (cx + 4.0, cy - h - 2.0), (cx - 4.0, cy + h + 2.0), (cx + 4.0, cy + h + 2.0)]
    {
        k.solid(
            Role::Thing(Thing::Bollard),
            Rect::new(x - 0.3, y - 0.3, x + 0.3, y + 0.3),
            PLATFORM_Z,
            PLATFORM_Z + 0.9,
            L::Metal,
        );
    }
    collar(k);
}

/// The ring hall's pillars: a row down the middle of each side of the ring, clear of the portals and the office.
pub fn ring_pillars() -> Vec<(f32, f32)> {
    let (cx, cy) = CRADLE;
    let mid = (SKIRT.x1 - CORE.x1) / 2.0 + CORE.x1 - cx;
    let mut v = vec![];
    for a in [-45.0, -30.0, -15.0, 15.0, 30.0, 45.0] {
        v.extend([(cx + a, cy - mid), (cx + a, cy + mid), (cx - mid, cy + a), (cx + mid, cy + a)]);
    }
    v.retain(|&(x, y)| !(x > OFFICE.x0 - 1.0 && y > OFFICE.y0 - 1.0));
    v
}

fn collar(k: &mut Kit) {
    let (cx, cy) = CRADLE;
    let (h, l) = (COLLAR_HALF, COLLAR_LEG);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x0, y0) = (if sx < 0.0 { cx - h } else { cx + h - l }, if sy < 0.0 { cy - h } else { cy + h - l });
        k.solid(Role::CollarLeg, Rect::new(x0, y0, x0 + l, y0 + l), PLATFORM_Z, CEILING, L::Metal);
    }
    let outer = Rect::new(cx - h, cy - h, cx + h, cy + h);
    let hole = Rect::new(cx - GALLERY_HOLE, cy - GALLERY_HOLE, cx + GALLERY_HOLE, cy + GALLERY_HOLE);
    for r in outer.subtract(&hole) {
        // round the legs
        let mut pieces = vec![r];
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let (x0, y0) = (if sx < 0.0 { cx - h } else { cx + h - l }, if sy < 0.0 { cy - h } else { cy + h - l });
            let leg = Rect::new(x0, y0, x0 + l, y0 + l);
            pieces = pieces.iter().flat_map(|p| p.subtract(&leg)).collect();
        }
        for p in pieces {
            k.solid(Role::Gallery, p, GALLERY_Z - 0.3, GALLERY_Z, L::Metal);
        }
    }
    // rails: the outer edge (gaps at the stairs' heads), the inner edge (the leap gaps west and east)
    let rz = (GALLERY_Z, GALLERY_Z + 1.1);
    let rt = 0.1;
    let (w_head, e_head) = (GALLERY_STAIRS[0].0, GALLERY_STAIRS[1].0);
    let outer_rails = [
        Rect::new(cx - h + l, cy - h, cx + h - l, cy - h + rt),
        Rect::new(cx - h + l, cy + h - rt, cx + h - l, cy + h),
        Rect::new(cx - h, cy - h + l, cx - h + rt, w_head.y0),
        Rect::new(cx - h, w_head.y1, cx - h + rt, cy + h - l),
        Rect::new(cx + h - rt, cy - h + l, cx + h, e_head.y0),
        Rect::new(cx + h - rt, e_head.y1, cx + h, cy + h - l),
    ];
    for r in outer_rails {
        k.solid(Role::Rail, r, rz.0, rz.1, L::Metal);
    }
    let hi = GALLERY_HOLE;
    let inner_rails = [
        Rect::new(cx - hi - rt, cy - hi - rt, cx + hi + rt, cy - hi),
        Rect::new(cx - hi - rt, cy + hi, cx + hi + rt, cy + hi + rt),
        Rect::new(cx - hi - rt, cy - hi, cx - hi, cy - LEAP_GAP),
        Rect::new(cx - hi - rt, cy + LEAP_GAP, cx - hi, cy + hi),
        Rect::new(cx + hi, cy - hi, cx + hi + rt, cy - LEAP_GAP),
        Rect::new(cx + hi, cy + LEAP_GAP, cx + hi + rt, cy + hi),
    ];
    for r in inner_rails {
        k.solid(Role::Rail, r, GALLERY_Z, GALLERY_Z + 1.0, L::Metal);
    }
    for (r, rise) in GALLERY_STAIRS {
        k.stair(r, PLATFORM_Z, GALLERY_Z, rise);
    }
}

// ---------------------------------------------------------------------------------------------- the tension hall

fn tension_hall(k: &mut Kit) {
    let hl = HALL;
    // the floor of the hall and the bay, the north cutting's ramp up to the ring hall, the bay's ramp up to the plateau
    k.solid(Role::Slab(Style::Hall), hl.grow(HALL_T / 2.0), HALL_FLOOR - SLAB, HALL_FLOOR, L::Floor);
    k.solid(Role::Block(Style::Hall), NORTH_CUT, HALL_FLOOR - SLAB, HALL_FLOOR, L::Concrete);
    k.ramp(Role::Ramp, NORTH_CUT, HALL_FLOOR, 0.0, Dir::South, L::Concrete);
    k.solid(Role::Block(Style::Hall), BAY_CUT, HALL_FLOOR - SLAB, HALL_FLOOR, L::Concrete);
    k.ramp(Role::Ramp, BAY_CUT, HALL_FLOOR, 0.0, Dir::North, L::Concrete);
    // the retaining walls stop at the hall wall's outer face (their inner faces would share its plane)
    for (cut, y0, y1) in [(NORTH_CUT, NORTH_CUT.y0, hl.y0 - HALL_T / 2.0), (BAY_CUT, hl.y1 + HALL_T / 2.0, BAY_CUT.y1)]
    {
        for r in [Rect::new(cut.x0 - 1.0, y0, cut.x0, y1), Rect::new(cut.x1, y0, cut.x1 + 1.0, y1)] {
            k.solid(Role::Retaining, r, HALL_FLOOR - SLAB, 0.0, L::Concrete);
            k.solid(Role::Rail, Rect::new(r.x0 + 0.4, r.y0, r.x1 - 0.4, r.y1), 0.0, 1.0, L::Metal);
        }
    }
    // the walls: the cuttings' mouths at both ends, gallery doors at plateau level along the long sides
    let ends = [
        Opening::y(hl.y0, NORTH_CUT.x0, NORTH_CUT.x1, HALL_FLOOR, -1.0),
        Opening::y(hl.y1, BAY_CUT.x0, BAY_CUT.x1, HALL_FLOOR, -1.0),
    ];
    let mut doors = vec![];
    for y in [565.0, 610.0, 645.0] {
        doors.push(Opening::x(hl.x0, y - 1.1, y + 1.1, 0.0, 2.4));
        doors.push(Opening::x(hl.x1, y - 1.1, y + 1.1, 0.0, 2.4));
    }
    let mut windows = vec![];
    for i in 0..9 {
        let y = 556.0 + 16.0 * i as f32;
        windows.push(Opening::x(hl.x0, y - 3.0, y + 3.0, 2.8, 3.6));
        windows.push(Opening::x(hl.x1, y - 3.0, y + 3.0, 2.8, 3.6));
    }
    let windows = clear_of(windows, &doors);
    let walls = box_walls(hl, HALL_FLOOR, HALL_ROOF, HALL_T, L::Wall);
    k.walls(Style::Hall, &walls, &doors, &windows, &ends);
    // the roof, with glass skylight strips over the aisle
    let roof = hl.grow(HALL_T / 2.0);
    let mut glass = vec![];
    for i in 0..7 {
        let y = 556.0 + 20.0 * i as f32;
        glass.push(Rect::new(494.0, y, 506.0, y + 8.0));
    }
    let mut pieces = vec![roof];
    for gl in &glass {
        pieces = pieces.iter().flat_map(|p| p.subtract(gl)).collect();
    }
    for p in pieces {
        k.solid(Role::Slab(Style::Hall), p, HALL_ROOF, HALL_ROOF + 0.4, L::Roof);
    }
    for gl in glass {
        k.solid(Role::Slab(Style::Hall), gl, HALL_ROOF, HALL_ROOF + 0.4, L::Glass);
    }
    // the roof's outside stairs (west and east), with landings onto the roof
    for (ramp, landing, rise) in [
        (
            Rect::new(466.0, 590.0, hl.x0 - HALL_T / 2.0, 600.0),
            Rect::new(466.0, 600.0, hl.x0 - HALL_T / 2.0, 603.0),
            Dir::North,
        ),
        (
            Rect::new(hl.x1 + HALL_T / 2.0, 590.0, 534.0, 600.0),
            Rect::new(hl.x1 + HALL_T / 2.0, 600.0, 534.0, 603.0),
            Dir::North,
        ),
    ] {
        k.ramp(Role::Ramp, ramp, 0.0, HALL_ROOF + 0.4, rise, L::Metal);
        k.solid(Role::Block(Style::Hall), landing, 0.0, HALL_ROOF + 0.4, L::Concrete);
    }
    // the galleries at plateau level, the stairs down at their south ends, the inner rails
    let (g0, g1) = HALL_GALLERY_Y;
    let inner = hl.grow(-HALL_T / 2.0);
    for flip in [false, true] {
        let f = |r: Rect| if flip { r.mirror_x((hl.x0 + hl.x1) / 2.0) } else { r };
        let gal = Rect::new(inner.x0, g0, inner.x0 + HALL_GALLERY_W, g1);
        k.solid(Role::Slab(Style::Hall), f(gal), -0.4, 0.0, L::Metal);
        let landing = Rect::new(gal.x1, g0, gal.x1 + 3.0, 548.0);
        k.solid(Role::Slab(Style::Hall), f(landing), -0.4, 0.0, L::Metal);
        k.ramp(Role::Ramp, f(Rect::new(gal.x1, 548.0, gal.x1 + 3.0, 560.0)), HALL_FLOOR, 0.0, Dir::South, L::Metal);
        k.solid(Role::Rail, f(Rect::new(gal.x1, 560.0, gal.x1 + 0.1, g1)), 0.0, 1.0, L::Metal);
        k.solid(Role::Rail, f(Rect::new(inner.x0, g1 - 0.1, gal.x1, g1)), 0.0, 1.0, L::Metal);
    }
    // the cable bundles from the sledges to the anchor, the deadmen and the booth in the Tension Bay
    for (r, _, _) in SLEDGES.iter().filter(|(r, _, _)| r.y0 < 580.0) {
        k.solid(
            Role::Thing(Thing::CableBundle),
            Rect::new(r.x0 + 2.0, 547.0, r.x1 - 2.0, r.y0 - 0.2),
            HALL_FLOOR,
            HALL_FLOOR + 0.9,
            L::Metal,
        );
    }
    for r in [Rect::new(476.0, 672.0, 490.0, 688.0), Rect::new(510.0, 672.0, 524.0, 688.0)] {
        k.solid(Role::Thing(Thing::Deadman), r, HALL_FLOOR, HALL_FLOOR + 8.0, L::Concrete);
    }
    let b = BOOTH;
    let door = [Opening::x(b.x1, 695.0, 697.2, HALL_FLOOR, HALL_FLOOR + 2.4)];
    let win = [Opening::y(b.y0, 480.0, 486.0, HALL_FLOOR + 1.0, HALL_FLOOR + 2.4)];
    let walls = [
        WallDef::seg(b.x0, b.y0, b.x1, b.y0, HALL_FLOOR, HALL_FLOOR + 3.0, 0.25),
        WallDef::seg(b.x1, b.y0, b.x1, b.y1, HALL_FLOOR, HALL_FLOOR + 3.0, 0.25),
        WallDef::seg(b.x0, b.y0, b.x0, b.y1, HALL_FLOOR, HALL_FLOOR + 3.0, 0.25),
    ];
    k.walls(Style::Booth, &walls, &door, &win, &[]);
    k.solid(
        Role::Slab(Style::Booth),
        Rect::new(b.x0 - 0.3, b.y0 - 0.3, b.x1 + 0.3, b.y1 - HALL_T / 2.0),
        HALL_FLOOR + 3.0,
        HALL_FLOOR + 3.25,
        L::Roof,
    );
    k.solid(Role::Thing(Thing::Console), Rect::new(479.0, 697.5, 483.0, 699.5), HALL_FLOOR, HALL_FLOOR + 1.1, L::Metal);
}

// ---------------------------------------------------------------------------------------------- the tower

fn tower(k: &mut Kit) {
    let t = TOWER;
    let inner = t.grow(-TOWER_T / 2.0);
    // landing ends: the stair's landings alternate north (levels 6, 18, 30) and south (12, 24, the roof)
    let north = |lvl: f32| ((lvl / 6.0).round() as i32) % 2 == 1;
    let mut doors = vec![
        Opening::y(t.y0, 318.0, 321.0, 0.0, 2.6),
        Opening::y(t.y0, 339.0, 342.0, 0.0, 2.6),
        Opening::y(t.y1, 339.0, 342.0, 0.0, 2.6),
        Opening::x(t.x1, 512.0, 515.0, 0.0, 2.6),
        // the skybridge door at +12 and the balcony door at +30
        Opening::x(t.x1, BRIDGE.y0, BRIDGE.y1, 12.0, 14.6),
        Opening::x(t.x1, 506.0, 510.0, 30.0, 32.6),
    ];
    for &lvl in &TOWER_LEVELS[1..] {
        let (a0, a1) = if north(lvl) { (517.2, 519.6) } else { (490.4, 492.8) };
        doors.push(Opening::x(t.x0, a0, a1, lvl, lvl + 2.4));
    }
    let mut windows = vec![];
    for &lvl in &TOWER_LEVELS[..5] {
        let (s, h) = (lvl + 1.0, lvl + 2.8);
        for a in [317.0, 324.0, 335.5, 342.0] {
            windows.push(Opening::y(t.y0, a - 1.5, a + 1.5, s, h));
            windows.push(Opening::y(t.y1, a - 1.5, a + 1.5, s, h));
        }
        for a in [495.0, 505.0, 515.0] {
            windows.push(Opening::x(t.x0, a - 1.5, a + 1.5, s, h));
            windows.push(Opening::x(t.x1, a - 1.5, a + 1.5, s, h));
        }
    }
    // the ops deck: glass to the south and east; its west and north storm shutters came down in the storm of the
    // Parting and never went up again (STORY_LAYOUT.md 3.3, nest N1: it sees a cone, not the plateau)
    let ops = TOWER_LEVELS[5];
    for i in 0..6 {
        let a = t.x0 + 0.8 + 4.8 * i as f32;
        windows.push(Opening::y(t.y0, a, a + 4.2, ops + 1.0, ops + 5.2));
        let b = t.y0 + 0.8 + 4.8 * i as f32;
        windows.push(Opening::x(t.x1, b, b + 4.2, ops + 1.0, ops + 5.2));
    }
    let windows = clear_of(windows, &doors);
    // the roof's parapet, with the stair's gap
    let roof_gap = Opening::x(t.x0, 490.4, 492.8, TOWER_ROOF, TOWER_ROOF + 1.1);
    let walls = box_walls(t, 0.0, TOWER_ROOF + 1.1, TOWER_T, L::Wall);
    k.walls(Style::Tower, &walls, &doors, &windows, &[roof_gap]);
    for &lvl in &TOWER_LEVELS[1..] {
        for r in inner.subtract(&TOWER_CORE) {
            k.solid(Role::Slab(Style::Tower), r, lvl - 0.3, lvl, L::Floor);
        }
    }
    for r in inner.subtract(&TOWER_CORE) {
        k.solid(Role::Slab(Style::Tower), r, TOWER_ROOF - 0.3, TOWER_ROOF, L::Roof);
    }
    k.solid(Role::Block(Style::Tower), TOWER_CORE, 0.0, TOWER_ROOF + 2.5, L::Concrete);
    // the ops deck's dispatch console, the mast on the roof
    k.solid(Role::Thing(Thing::Console), Rect::new(336.0, 514.5, 342.0, 516.5), ops, ops + 1.1, L::Metal);
    k.solid(Role::Thing(Thing::RelayMast), Rect::new(339.0, 494.0, 340.5, 495.5), TOWER_ROOF, CEILING, L::Accent);
    // the outside fire stair: flights alternating lanes, landings at the ends, its cage
    for (i, w) in TOWER_LEVELS.windows(2).map(|w| (w[0], w[1])).chain([(TOWER_LEVELS[5], TOWER_ROOF)]).enumerate() {
        let (x0, x1) = STAIR_LANES[i % 2];
        let rise = if i % 2 == 0 { Dir::North } else { Dir::South };
        k.stair(Rect::new(x0, STAIR_RUN.0, x1, STAIR_RUN.1), w.0, w.1, rise);
        let landing = if i % 2 == 0 {
            Rect::new(STAIR_LANES[1].0, STAIR_RUN.1, STAIR_LANES[0].1, t.y1)
        } else {
            Rect::new(STAIR_LANES[1].0, t.y0, STAIR_LANES[0].1, STAIR_RUN.0)
        };
        k.solid(Role::Slab(Style::Tower), landing, w.1 - 0.3, w.1, L::Metal);
    }
    k.screen(Rect::new(STAIR_LANES[1].0 - 0.2, t.y0, STAIR_LANES[1].0, t.y1), 0.0, TOWER_ROOF + 1.1);
    // the roof closes (STORY_LAYOUT.md 3.3, question 2): the stair's top gate is chained at the foot of its last
    // flight, and the roof is the mast's aerial farm, closed to the sky by a clip over the tower and its stair
    let (lx0, lx1) = STAIR_LANES[5 % 2];
    k.solid(
        Role::Rail,
        Rect::new(lx0, ROOF_GATE.0, lx1, ROOF_GATE.1),
        TOWER_LEVELS[5],
        TOWER_LEVELS[5] + 2.4,
        L::Metal,
    );
    k.b.clip(Rect::new(STAIR_LANES[1].0 - 0.2, t.y0, t.x1, t.y1), TOWER_ROOF - 0.05, CEILING);
    // the balcony for Z1, its rails (the gap where the line leaves)
    let b = BALCONY;
    k.solid(Role::Slab(Style::Tower), b, ops - 0.3, ops, L::Metal);
    for r in [
        Rect::new(b.x0, b.y0, b.x1, b.y0 + 0.1),
        Rect::new(b.x0, b.y1 - 0.1, b.x1, b.y1),
        Rect::new(b.x1 - 0.1, b.y0 + 0.1, b.x1, 506.0),
        Rect::new(b.x1 - 0.1, 510.0, b.x1, b.y1 - 0.1),
    ] {
        k.solid(Role::Rail, r, ops, ops + 1.1, L::Metal);
    }
    // the skybridge: deck, waist walls, pylons
    let br = BRIDGE;
    k.solid(Role::Slab(Style::Bridge), br, PLATFORM_Z - 0.4, PLATFORM_Z, L::Floor);
    for r in [Rect::new(br.x0, br.y0 - 0.2, br.x1, br.y0), Rect::new(br.x0, br.y1, br.x1, br.y1 + 0.2)] {
        k.solid(Role::Wall(Style::Bridge), r, PLATFORM_Z, PLATFORM_Z + 1.1, L::Wall);
    }
    for x in [370.0, 395.0, 420.0] {
        k.solid(Role::Post, Rect::new(x - 0.6, 499.4, x + 0.6, 500.6), 0.0, PLATFORM_Z - 0.4, L::Concrete);
    }
}

// ---------------------------------------------------------------------------------------------- processional, visitor centre

fn processional(k: &mut Kit) {
    let (plinth, sculpture, top) = SPLICE;
    k.solid(Role::Thing(Thing::Plinth), plinth, 0.0, 1.2, L::Concrete);
    k.solid(Role::Thing(Thing::Splice), sculpture, 1.2, top, L::Accent);
    let p = PROCESSIONAL;
    for i in 0..7 {
        let y = 300.0 + 15.0 * i as f32;
        for x in [p.x0 + 1.0, p.x1 - 1.0] {
            k.solid(
                Role::Thing(Thing::BannerMast),
                Rect::new(x - 0.15, y - 0.15, x + 0.15, y + 0.15),
                0.0,
                9.0,
                L::Metal,
            );
        }
        if (y - 350.0).abs() > 8.0 {
            let (x0, x1) = if i % 2 == 0 { (p.x0 + 3.0, p.x0 + 5.0) } else { (p.x1 - 5.0, p.x1 - 3.0) };
            k.solid(Role::Thing(Thing::Planter), Rect::new(x0, y + 4.0, x1, y + 8.0), 0.0, 0.9, L::Concrete);
            let (b0, b1) = if i % 2 == 0 { (p.x1 - 3.0, p.x1 - 2.35) } else { (p.x0 + 2.35, p.x0 + 3.0) };
            k.solid(Role::Thing(Thing::Bench), Rect::new(b0, y + 5.0, b1, y + 6.8), 0.0, 0.85, L::Prop);
        }
    }
    // the Visitor Centre
    let v = VISITOR;
    let inner = v.grow(-VC_T / 2.0);
    let doors = [
        Opening::y(v.y1, 530.0, 536.0, 0.0, 3.0),
        Opening::y(v.y0, 530.0, 536.0, 0.0, 3.0),
        Opening::x(v.x1, 255.0, 259.0, 0.0, 3.0),
        Opening::x(v.x0, 260.0, 264.0, 0.0, 3.0),
        Opening::x(v.x0, 250.0, 252.4, VC_FLOOR, VC_FLOOR + 2.6),
    ];
    let mut windows = vec![];
    for (z0, z1) in [(1.0, 4.6), (VC_FLOOR + 1.0, VC_FLOOR + 4.6)] {
        let mut a = v.x0 + 3.0;
        while a + 6.0 < v.x1 - 2.0 {
            windows.push(Opening::y(v.y0, a, a + 6.0, z0, z1));
            windows.push(Opening::y(v.y1, a, a + 6.0, z0, z1));
            a += 8.0;
        }
        let mut b = v.y0 + 3.0;
        while b + 6.0 < v.y1 - 2.0 {
            windows.push(Opening::x(v.x0, b, b + 6.0, z0, z1));
            windows.push(Opening::x(v.x1, b, b + 6.0, z0, z1));
            b += 8.0;
        }
    }
    let windows = clear_of(windows, &doors);
    let walls = box_walls(v, 0.0, VC_ROOF + 1.1, VC_T, L::CladClay);
    k.walls(Style::Visitor, &walls, &doors, &windows, &[]);
    let (s0, s1) = (VC_STAIRS[0].0, VC_STAIRS[1].0);
    let mut first = vec![inner];
    for hole in [VC_ATRIUM, Rect::new(s0.x0 - 0.5, s0.y0, s0.x1 + 0.5, s0.y1)] {
        first = first.iter().flat_map(|p| p.subtract(&hole)).collect();
    }
    for r in first {
        k.solid(Role::Slab(Style::Visitor), r, VC_FLOOR - 0.3, VC_FLOOR, L::Floor);
    }
    for r in inner.subtract(&Rect::new(s1.x0 - 0.5, s1.y0, s1.x1 + 0.5, s1.y1)) {
        k.solid(Role::Slab(Style::Visitor), r, VC_ROOF - 0.3, VC_ROOF, L::Roof);
    }
    for (r, rise, z0, z1) in VC_STAIRS {
        k.stair(r, z0, z1, rise);
    }
    // the atrium's rail and the scale model of the Line rising through it
    let a = VC_ATRIUM;
    for r in [
        Rect::new(a.x0, a.y0 - 0.1, a.x1, a.y0),
        Rect::new(a.x0, a.y1, a.x1, a.y1 + 0.1),
        Rect::new(a.x0 - 0.1, a.y0, a.x0, a.y1),
        Rect::new(a.x1, a.y0, a.x1 + 0.1, a.y1),
    ] {
        k.solid(Role::Rail, r, VC_FLOOR, VC_FLOOR + 1.0, L::Metal);
    }
    k.solid(Role::Thing(Thing::LineModel), Rect::new(524.4, 256.4, 525.6, 257.6), 0.0, VC_ROOF - 0.3, L::Accent);
    // the viewing terrace at +6 on the west side, over the Rim
    let tr = VC_TERRACE;
    k.solid(Role::Slab(Style::Visitor), tr, VC_FLOOR - 0.3, VC_FLOOR, L::Concrete);
    for r in [
        Rect::new(tr.x0, tr.y0, tr.x0 + 0.1, tr.y1),
        Rect::new(tr.x0 + 0.1, tr.y0, tr.x1, tr.y0 + 0.1),
        Rect::new(tr.x0 + 0.1, tr.y1 - 0.1, tr.x1, tr.y1),
    ] {
        k.solid(Role::Rail, r, VC_FLOOR, VC_FLOOR + 1.1, L::Metal);
    }
    for (x, y) in [(tr.x0 + 0.5, tr.y0 + 0.5), (tr.x0 + 0.5, tr.y1 - 0.5), (tr.x0 + 0.5, (tr.y0 + tr.y1) / 2.0)] {
        k.solid(Role::Post, Rect::new(x - 0.25, y - 0.25, x + 0.25, y + 0.25), 0.0, VC_FLOOR - 0.3, L::Concrete);
    }
}

// ---------------------------------------------------------------------------------------------- the yards

/// The yards' wagons: (west end x, track index, pods on it).
pub const WAGONS: [(f32, usize, u8); 7] =
    [(680.0, 0, 3), (720.0, 1, 2), (690.0, 2, 4), (744.0, 3, 0), (676.0, 4, 3), (760.0, 4, 2), (700.0, 5, 4)];
/// Pod stacks on the ground between the tracks: (west x, south y, pods along x, how high).
pub const POD_STACKS: [(f32, f32, u8, u8); 9] = [
    (690.0, 362.0, 3, 1),
    (730.0, 393.0, 2, 2),
    (670.0, 424.0, 4, 1),
    (708.0, 453.0, 3, 2),
    (760.0, 455.0, 2, 3),
    (690.0, 512.0, 3, 1),
    (742.0, 362.0, 2, 1),
    (780.0, 420.0, 3, 2),
    (775.0, 515.0, 2, 2),
];
/// J4 (MAP.md 7.3): a pod staircase, three high next to the gantry, 4 m across from it.
pub const J4: [(f32, u8); 3] = [(663.0, 3), (665.4, 2), (667.8, 1)];
pub const J4_Y: f32 = 400.0;

fn yards(k: &mut Kit) {
    for &(x, track, pods) in &WAGONS {
        let y = TRACKS[track];
        let (len, w, deck) = WAGON;
        k.solid(Role::Thing(Thing::Wagon), Rect::new(x, y - w / 2.0, x + len, y + w / 2.0), 0.0, deck, L::Vehicle);
        for p in 0..pods {
            let px = x + 1.2 + 3.4 * p as f32;
            k.solid(
                Role::Thing(Thing::Pods),
                Rect::new(px, y - POD_W / 2.0, px + POD_W, y + POD_W / 2.0),
                deck,
                deck + POD_H,
                L::Prop,
            );
        }
    }
    for &(x, y, n, high) in &POD_STACKS {
        for p in 0..n {
            let px = x + (POD_W + 0.3) * p as f32;
            k.solid(
                Role::Thing(Thing::Pods),
                Rect::new(px, y, px + POD_W, y + POD_W),
                0.0,
                POD_H * high as f32,
                L::Prop,
            );
        }
    }
    for (x, high) in J4 {
        k.solid(
            Role::Thing(Thing::Pods),
            Rect::new(x, J4_Y, x + POD_W, J4_Y + POD_W),
            0.0,
            POD_H * high as f32,
            L::Prop,
        );
    }
    // the signal gantry: its walkway at +10, legs between the tracks, the stair up at its south end, rails
    let g = GANTRY;
    k.solid(Role::Slab(Style::Bridge), g, GANTRY_Z - 0.4, GANTRY_Z, L::Metal);
    for y in GANTRY_LEGS {
        for x in [g.x0, g.x1 - 1.0] {
            k.solid(Role::Post, Rect::new(x, y - 0.5, x + 1.0, y + 0.5), 0.0, GANTRY_Z - 0.4, L::Metal);
        }
    }
    k.stair(GANTRY_STAIR, 0.0, GANTRY_Z, Dir::North);
    let zy = super::ZIPLINES[1].1.1;
    for r in [
        Rect::new(g.x0, g.y0 + 0.0, g.x0 + 0.1, zy - 3.0),
        Rect::new(g.x0, zy + 3.0, g.x0 + 0.1, g.y1),
        Rect::new(g.x1 - 0.1, g.y0, g.x1, g.y1),
        Rect::new(g.x0 + 0.1, g.y1 - 0.1, g.x1 - 0.1, g.y1),
    ] {
        k.solid(Role::Rail, r, GANTRY_Z, GANTRY_Z + 1.1, L::Metal);
    }
}

// ---------------------------------------------------------------------------------------------- the rim and the massing

/// The rim ramps from the lower terrace up to the plateau (each rises into the Rim's edge). The east ramp is gone
/// (STORY_LAYOUT.md 8: no bus climbs 35 %): the Rim Road replaced it.
pub(crate) const RIM_RAMPS: [(Rect, Dir); 2] =
    [(Rect::new(400.0, 290.0, 406.0, 330.0), Dir::North), (Rect::new(150.0, 360.0, 156.0, 400.0), Dir::North)];

/// The Rim Road (STORY_LAYOUT.md 5, 8): 8 m of road along the Rim's east foot, from the Low Road at (536, 30) up
/// 14 m to (536, 160), about 11 %, and its top, level with the plateau, by the coach park. Its ground is the height
/// field's (`terrain.grades`: a bench on a fill bank against the Rim's face).
pub const RIM_ROAD: Rect = Rect::new(532.0, 30.0, 540.0, 160.0);
pub const RIM_ROAD_TOP: Rect = Rect::new(532.0, 160.0, 542.0, 170.0);

/// The memorial's rail (STORY_LAYOUT.md 4, 18): on the Rim's edge east of the Shift Incline's head, clear of it and
/// of the ribbon's chute.
pub const MEMORIAL_RAIL: Rect = Rect::new(407.0, 331.0, 419.5, 331.3);
/// The fallen ribbon's width, and its chute down the Rim's face (design points, top and foot of the band's centre
/// line): it went over the edge where the memorial is and hangs straight down the face, at 32 degrees, from the
/// Rim's lip (the wall's outer face, flush with its top) to the lower terrace, east of the Shift Incline's track.
pub const RIBBON_W: f32 = 4.0;
pub const RIBBON_CHUTE: ((f32, f32, f32), (f32, f32, f32)) = ((422.0, 330.0, 0.0), (422.0, 307.6, LOWER_Z));

/// A straight slab `w` wide and `t` thick whose top runs from design `a` to `b` (each the top's centre line): the
/// fallen ribbon's chute. A convex brush, so it may lie at any heading and slope.
pub fn chute_brush(a: (f32, f32, f32), b: (f32, f32, f32), w: f32, t: f32) -> Brush {
    use crate::movement::collision::Plane;
    let (pa, pb) = (design(a.0, a.1, a.2), design(b.0, b.1, b.2));
    let along = (pb - pa).normalize();
    let across = along.cross(Vec3::Y).normalize();
    let up = across.cross(along).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    let mid = (pa + pb) / 2.0;
    let half_len = (pb - pa).length() / 2.0;
    let centre = mid - up * (t / 2.0);
    let mut planes = Vec::new();
    for (n, h) in [(along, half_len), (across, w / 2.0), (up, t / 2.0)] {
        planes.push(Plane { normal: n, dist: n.dot(centre) + h });
        planes.push(Plane { normal: -n, dist: -n.dot(centre) + h });
    }
    let corners = [-1.0f32, 1.0].iter().flat_map(|&i| {
        [-1.0f32, 1.0].iter().flat_map(move |&j| {
            [-1.0f32, 1.0].map(move |k| centre + along * half_len * i + across * (w / 2.0) * j + up * (t / 2.0) * k)
        })
    });
    let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for c in corners {
        min = min.min(c);
        max = max.max(c);
    }
    // its bounding box's six planes as bevels: they cut nothing off the slab, and keep a box swept against it from
    // catching on its tilted top end (without them the slab's edge reaches above the plateau a box's width out)
    for (n, d) in [(Vec3::X, max.x), (Vec3::Y, max.y), (Vec3::Z, max.z)] {
        planes.push(Plane { normal: n, dist: d });
    }
    for (n, d) in [(Vec3::X, min.x), (Vec3::Y, min.y), (Vec3::Z, min.z)] {
        planes.push(Plane { normal: -n, dist: -d });
    }
    Brush { planes, min, max, kind: BrushKind::Solid, look: L::Floor, ramp: None, phys: None }
}

/// Ribbon 4's fall line across Spindle in the Parting (STORY_LAYOUT 3.7): from the Rim's edge to the Drop.
pub const RIBBON_FALL: [(f32, f32); 2] = [(425.0, 332.0), (95.0, 108.0)];
/// A lot whose middle is nearer the fall line than this was crushed open (unless it is one of the enterable twelve,
/// which stand with the ribbon over their roofs).
pub const CRUSH_M: f32 = 11.0;

/// How far design (x, y) is from [`RIBBON_FALL`].
pub fn ribbon_fall_dist(x: f32, y: f32) -> f32 {
    let ([ax, ay], [bx, by]) = ([RIBBON_FALL[0].0, RIBBON_FALL[0].1], [RIBBON_FALL[1].0, RIBBON_FALL[1].1]);
    let t = (((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2))).clamp(0.0, 1.0);
    (x - (ax + t * (bx - ax))).hypot(y - (ay + t * (by - ay)))
}

/// Spindle's lots on the grid (18 x 14 m, the market square and the rim ramps' feet left open): footprint, height
/// above the lower terrace, colour, and whether it is one of the twelve enterable buildings (the fill's).
fn spindle_lots() -> Vec<(Rect, f32, u8, bool)> {
    let fill = &super::data::PlumbData::embedded().fill;
    let mut v = Vec::new();
    let xs = [180.0, 208.0, 236.0, 264.0, 300.0, 328.0, 356.0, 384.0, 412.0];
    let ys = [110.0, 138.0, 166.0, 194.0, 222.0, 250.0, 278.0];
    for (i, &x) in xs.iter().enumerate() {
        for (j, &y) in ys.iter().enumerate() {
            // the market square, and room round the ramps and Z5
            if (236.0..=264.0).contains(&x) && (166.0..=194.0).contains(&y) {
                continue;
            }
            if x >= 400.0 && y >= 250.0 {
                continue;
            }
            let r = Rect::new(x, y, x + 18.0, y + 14.0);
            // and clear of the rim ramps' feet
            if RIM_RAMPS
                .iter()
                .any(|(q, _)| q.x0 < r.x1 + 2.0 && r.x0 < q.x1 + 2.0 && q.y0 < r.y1 + 2.0 && r.y0 < q.y1 + 2.0)
            {
                continue;
            }
            let h = if r == CLINIC { CLINIC_ROOF - LOWER_Z } else { [7.0, 10.5, 12.5, 7.0, 10.5][(i * 3 + j * 5) % 5] };
            v.push((r, h, ((i + j) % 4) as u8, fill.is_hollow(x + 9.0, y + 7.0)));
        }
    }
    v
}

/// The lots Ribbon 4 crushed open in the Parting (STORY_LAYOUT 3.7): rubble now (the dressing's `spindle.ron`).
pub fn crushed_lots() -> Vec<Rect> {
    spindle_lots()
        .into_iter()
        .filter(|(r, _, _, enterable)| {
            !enterable && ribbon_fall_dist((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0) < CRUSH_M
        })
        .map(|(r, ..)| r)
        .collect()
}

/// Spindle's blocks (massing): footprint, height above the lower terrace, colour. The first is J1's four-storey
/// block, 7 m from the Rim. The town's homes are terraces (STORY_LAYOUT 3.7): a home lot is joined to its east
/// neighbour across the side street between them when both are homes on the same row (two or three in a row, so
/// the streets left between the rows read as alleys); the crushed lots ([`crushed_lots`]) are gone.
pub(crate) fn spindle_blocks() -> Vec<(Rect, f32, u8)> {
    let mut v = vec![(Rect::new(356.0, 309.0, 374.0, 323.0), 12.5, 2)];
    let lots = spindle_lots();
    let crushed = crushed_lots();
    let standing = |r: &Rect| !crushed.contains(r);
    for (r, h, colour, enterable) in &lots {
        if !standing(r) {
            continue;
        }
        v.push((*r, *h, *colour));
        if *enterable || ![180.0, 208.0, 328.0, 356.0, 384.0].contains(&r.x0) || r.x0 + 28.0 == 236.0 {
            continue;
        }
        let east = lots.iter().find(|(q, ..)| q.x0 == r.x0 + 28.0 && q.y0 == r.y0);
        if let Some((q, qh, _, false)) = east {
            if standing(q) {
                v.push((Rect::new(r.x1, r.y0 + 1.5, q.x0, r.y1 - 1.5), h.min(*qh), *colour));
            }
        }
    }
    v
}

/// Whether design (x, y) lies in one of Spindle's blocks (massing or enterable).
pub fn in_spindle_block(x: f32, y: f32) -> bool {
    spindle_blocks().iter().any(|(r, _, _)| x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1)
}

/// The crew camp's cabins (MAP.md 6.10): 6 x 3.3 x 2.9 site cabins in rows. The 24 the keep-alive crew lived in
/// east of the camp's spine; the other 40 were craned away and left their pads (STORY_LAYOUT.md 3.10, 11).
pub(crate) fn cabins() -> Vec<Rect> {
    let mut v = vec![];
    for row in 0..4 {
        for col in 5..8 {
            let (x, y) = (160.0 + 15.0 * col as f32, 580.0 + 26.0 * row as f32);
            v.push(Rect::new(x, y, x + 6.0, y + 3.3));
            v.push(Rect::new(x, y + 9.0, x + 6.0, y + 12.3));
        }
    }
    v
}

/// Spindle's clinic (MAP.md 6.7, extract X5 on its roof): one of [`spindle_blocks`], with an outside stair up its west
/// side to the roof.
pub(crate) const CLINIC: Rect = Rect::new(328.0, 166.0, 346.0, 180.0);
pub const CLINIC_ROOF: f32 = LOWER_Z + 7.0;
const CLINIC_STAIR: Rect = Rect::new(324.5, 166.5, 327.5, 177.0);
/// (3 cm short of the clinic's wall, so its face and the clinic's window glass never share a plane.)
const CLINIC_LANDING: Rect = Rect::new(324.5, 177.0, 327.97, 180.0);
/// The Lamp House's outside stair up its south face to the disc (+16, extract X2).
pub const LAMP_STAIR: Rect = Rect::new(826.0, 690.0, 829.0, 708.0);

/// The furniture that loose loot lies on (`loot.ron`'s `shelf` and `desk` spots): what it is, its footprint, its floor.
pub(crate) fn furniture() -> Vec<(Thing, Rect, f32)> {
    let mut v = vec![
        // the dispatch office in the ring hall
        (Thing::Desk, Rect::new(544.0, 525.0, 548.0, 526.6), 0.0),
        (Thing::Desk, Rect::new(551.0, 525.0, 555.0, 526.6), 0.0),
        (Thing::Shelf, Rect::new(558.9, 512.0, 559.4, 518.0), 0.0),
        // the Visitor Centre: the shop's counter and shelves, the first floor's admin desks
        (Thing::Counter, Rect::new(540.0, 270.0, 552.0, 271.2), 0.0),
        (Thing::Shelf, Rect::new(545.0, 277.0, 555.0, 277.6), 0.0),
        (Thing::Shelf, Rect::new(545.0, 281.0, 555.0, 281.6), 0.0),
        (Thing::Desk, Rect::new(560.0, 235.0, 564.0, 236.6), VC_FLOOR),
        (Thing::Desk, Rect::new(560.0, 241.0, 564.0, 242.6), VC_FLOOR),
    ];
    // the tower's five office floors: a desk each side of the core and a shelf unit south of it
    for &lvl in &TOWER_LEVELS[..5] {
        v.push((Thing::Desk, Rect::new(317.0, 505.0, 321.0, 506.6), lvl));
        v.push((Thing::Desk, Rect::new(338.0, 503.0, 342.0, 504.6), lvl));
        v.push((Thing::Shelf, Rect::new(327.0, 500.2, 333.0, 500.7), lvl));
    }
    v
}

/// A piece of furniture's height.
pub fn furniture_height(t: Thing) -> f32 {
    match t {
        Thing::Shelf => 1.5,
        Thing::Counter => 1.05,
        _ => 0.76,
    }
}

pub(crate) const HANGAR: Rect = Rect::new(690.0, 150.0, 870.0, 270.0);
pub const HANGAR_H: f32 = 28.0;
pub(crate) const TURBINE: Rect = Rect::new(700.0, 640.0, 800.0, 700.0);
pub const TURBINE_H: f32 = 20.0;
pub const LAMP_HOUSE: (f32, f32, f32, f32) = (830.0, 730.0, 22.0, 16.0);
pub const STACKS: [(f32, f32); 2] = [(700.0, 780.0), (745.0, 790.0)];
pub const STACK_R: f32 = 12.0;
pub const STACK_H: f32 = 45.0;
pub(crate) const CANTEEN: Rect = Rect::new(165.0, 685.0, 205.0, 700.0);
pub const WATER_TOWER: (f32, f32) = (255.0, 700.0);

fn rim_and_massing(k: &mut Kit) {
    let fill = &super::data::PlumbData::embedded().fill;
    let massing = |r: &Rect| !fill.is_hollow((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
    // the Rim's two lifts in the old ramps' footprints (STORY_LAYOUT.md 8; `super::incline`): a stair beside each
    // track; the Shift Incline's moving car is a scripted mover with a bed under its low end, the Camp Hoist's stuck
    // car stands where it stopped
    let d = super::data::PlumbData::embedded();
    for (i, moving) in [(&d.incline, true), (&d.hoist, false)] {
        k.stair(Rect::new(i.stair_x.0, i.foot_y, i.stair_x.1, i.head_y), i.foot_z, i.head_z, Dir::North);
        if moving {
            let (bed, z0, z1) = super::incline::bed(i);
            k.with(Role::TrackBed, |b| b.ramp(bed, z0, z1, Dir::North, BrushKind::SolidNonWalkable, L::Concrete));
        } else {
            for (r, z0, z1, rail) in super::incline::car_boxes(i, super::incline::along(i, 0.0)) {
                k.solid(if rail { Role::Rail } else { Role::Slab(Style::Bridge) }, r, z0, z1, L::Metal);
            }
        }
    }
    // the Car Six memorial's rail at the Rim's edge where Ribbon 4 went over (STORY_LAYOUT.md 4, 18)
    k.solid(Role::Rail, MEMORIAL_RAIL, 0.0, 1.1, L::Metal);
    // the fallen ribbon's chute over the Rim: walkable, 4 m wide, from the plateau down onto the lower terrace
    let (a, b) = RIBBON_CHUTE;
    k.with(Role::Ribbon, |bd| bd.world.push(chute_brush(a, b, RIBBON_W, 0.3)));
    for (r, h, colour) in spindle_blocks() {
        if massing(&r) {
            k.solid(Role::Block(Style::Spindle(colour)), r, LOWER_Z, LOWER_Z + h, L::Wall);
            for (role, [a, b, z0, c, d, z1]) in spindle_extras(r.x0, r.y0, r.x1, r.y1, h, colour) {
                let look = if matches!(role, Role::Parapet(_)) { L::Wall } else { L::Prop };
                k.solid(role, Rect::new(a, b, c, d), z0, z1, look);
            }
        }
    }
    for r in cabins() {
        k.solid(Role::Thing(Thing::Cabin), r, 0.0, 2.9, L::Prop);
    }
    if massing(&CANTEEN) {
        k.solid(Role::Block(Style::Camp), CANTEEN, 0.0, 5.0, L::Wall);
    }
    let (wx, wy) = WATER_TOWER;
    k.solid(Role::Thing(Thing::WaterTower), Rect::new(wx - 3.0, wy - 3.0, wx + 3.0, wy + 3.0), 0.0, 12.0, L::Metal);
    if massing(&HANGAR) {
        k.solid(Role::Block(Style::Hangar), HANGAR, 0.0, HANGAR_H, L::Wall);
    }
    if massing(&TURBINE) {
        k.solid(Role::Block(Style::Turbine), TURBINE, 0.0, TURBINE_H, L::Wall);
    }
    let (lx, ly, lr, lz) = LAMP_HOUSE;
    k.octagon(OctaKind::LampHouse, lx, ly, lr, 0.0, lz, L::Concrete);
    for (x, y) in STACKS {
        k.octagon(OctaKind::CoolingStack, x, y, STACK_R, 0.0, STACK_H, L::Concrete);
    }
    // the clinic's stair and landing, the Lamp House's stair
    k.stair(CLINIC_STAIR, LOWER_Z, CLINIC_ROOF, Dir::North);
    k.solid(Role::Slab(Style::Bridge), CLINIC_LANDING, LOWER_Z, CLINIC_ROOF, L::Concrete);
    k.stair(LAMP_STAIR, 0.0, LAMP_HOUSE.3, Dir::North);
    // the Freight Gate's relay mast (X3) and its pad
    k.solid(Role::Thing(Thing::RelayMast), Rect::new(968.0, 92.0, 969.5, 93.5), 0.0, 22.0, L::Accent);
    k.solid(Role::Slab(Style::Bridge), Rect::new(956.0, 82.0, 968.0, 94.0), 0.0, 0.3, L::Concrete);
}

// ---------------------------------------------------------------------------------------------- spawns, ziplines

/// Team spawns: twelve a side in a grid, facing the anchor.
pub fn team_spawns() -> Vec<SpawnPoint> {
    let mut v = vec![];
    for (zone, team, yaw) in [(SPAWN_A, Team::A, 0.0), (SPAWN_B, Team::B, 180.0)] {
        for i in 0..3 {
            for j in 0..4 {
                let x = zone.x0 + (zone.x1 - zone.x0) * (i as f32 + 0.5) / 3.0;
                let y = zone.y0 + (zone.y1 - zone.y0) * (j as f32 + 0.5) / 4.0;
                v.push(SpawnPoint { pos: design(x, y, 0.0), yaw: design_yaw(yaw), team: Some(team) });
            }
        }
    }
    v
}

/// The level and what its art draws.
pub fn build() -> (Level, PlumbArt) {
    let mut k = Kit { b: Builder::default(), art: PlumbArt::default() };
    ground(&mut k);
    anchor(&mut k);
    tension_hall(&mut k);
    tower(&mut k);
    processional(&mut k);
    yards(&mut k);
    rim_and_massing(&mut k);
    // the zipline pylons (each just past its anchor, so the ride ends clear of it)
    for (_, a, b) in super::ZIPLINES {
        for (p, q) in [(a, b), (b, a)] {
            let d = Vec3::new(p.0 - q.0, p.1 - q.1, 0.0).normalize_or_zero() * 0.6;
            let (x, y) = (p.0 + d.x, p.1 + d.y);
            let base = super::ground_under(x, y);
            k.solid(
                Role::Thing(Thing::ZipPylon),
                Rect::new(x - 0.2, y - 0.2, x + 0.2, y + 0.2),
                base,
                p.2 + 0.5,
                L::Metal,
            );
        }
    }
    // the furniture loose loot lies on (the containers themselves are loot spots: assets/maps/plumb_line/loot.ron)
    for (thing, r, z) in furniture() {
        k.solid(Role::Thing(thing), r, z, z + furniture_height(thing), L::Prop);
    }
    // the fill pass (`plumb_line.ron` `fill`): its pieces' collision, as the builder exports it
    let fill = fill_pieces();
    let from = k.b.world.brushes.len();
    let builder = BuilderData::embedded();
    for p in &fill {
        let export = export_piece(p, [0.0; 3], &builder).unwrap_or_else(|e| panic!("fill piece {}: {e:?}", p.id));
        for v in &export.collision {
            k.b.world.push(crate::maps::showhome_v3::brush(v));
        }
    }
    k.art.fill_brushes = from..k.b.world.brushes.len();
    k.art.fill = fill;
    // bounds and the ceiling (open over the shaft, for the climber's ride)
    let s = SITE;
    for r in [
        Rect::new(s.x0 - 1.0, s.y0 - 1.0, s.x0, s.y1 + 1.0),
        Rect::new(s.x1, s.y0 - 1.0, s.x1 + 1.0, s.y1 + 1.0),
        Rect::new(s.x0, s.y0 - 1.0, s.x1, s.y0),
        Rect::new(s.x0, s.y1, s.x1, s.y1 + 1.0),
    ] {
        k.b.clip(r, KILL_Z, CEILING);
    }
    for r in s.subtract(&SHAFT) {
        k.b.clip(r, CEILING, CEILING + 1.0);
    }
    k.b.clip(SHAFT, SHAFT_CEILING, SHAFT_CEILING + 1.0);
    let ziplines = super::ZIPLINES
        .iter()
        .map(|(_, a, b)| Zipline { a: design(a.0, a.1, a.2), b: design(b.0, b.1, b.2) })
        .collect();
    let Kit { b, art } = k;
    let mut world = b.finish();
    world.terrain = Some(crate::movement::collision::TerrainRef(super::terrain::shared_field().clone()));
    world.build_index();
    let level =
        Level { name: super::MAP_ID.into(), world, ziplines, spawns: team_spawns(), kill_y: KILL_Z, doors: vec![] };
    level.world.set_scripted(
        climber::brushes(super::data::PlumbData::embedded(), 0.0, &climber::SwitchLog::default()),
        vec![],
    );
    (level, art)
}

/// The fill pass's pieces (`plumb_line.ron` `fill.pieces`).
pub fn fill_pieces() -> Vec<BlockoutPiece> {
    super::data::PlumbData::embedded().fill.pieces.clone()
}

/// Every drawn brush that does not block players lies in [`Role::Screen`]; nothing else is a clip.
pub fn is_clip(b: &Brush) -> bool {
    b.kind == BrushKind::PlayerClip
}
