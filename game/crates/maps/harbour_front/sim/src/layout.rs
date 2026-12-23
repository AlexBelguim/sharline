//! HARBOUR FRONT's static layout (design/maps/harbour_front/LAYOUT.md): Harbour Yard as it is, with its bounds
//! opened into four fence gates, plus the street and the port gate, the two depots and their court, the yard block
//! with its rails, the apron under the two quay cranes and the container ship. Design frame (x east, y north, z up),
//! metres, converted once per brush like the other maps.
//!
//! Every drawn brush is tagged with what it is ([`FrontRole`]) for the art (`val_etf` `new_maps::harbour_front`),
//! which draws each piece inside its own collision box, as Harbour Yard's kit does. The yard's own pieces come
//! with Harbour Yard's tags ([`FrontArt::yard`]).
//!
//! Copied from `maps::harbour_yard` (private there): the tagging builder (`Kit`) and the stair's sloped slab
//! (`stair`, which also takes a floor height here).

use crate::level::{Level, SpawnPoint};
use crate::maps::harbour_yard::{self, ArtOpening, HarbourArt, OpeningKind};
use crate::maps::{Builder, Dir, FloorPlan, Line, Opening, Rect, WallDef, box_walls};
use crate::movement::collision::{Brush, BrushKind, Look as L, Plane};
use glam::Vec3;

pub mod areas;
pub mod bumps;
mod edges;
pub mod fit;
mod interiors;
mod sanderling;
pub mod town;
pub use edges::{PALISADE_H, TUNNEL_Z};
pub use fit::Fit;
pub use interiors::CAGE_H;
pub use sanderling::{HOLD_Z, LOWER_Z, PASSAGE};

/// The map's bounds and its ceiling clip.
pub(crate) const BOUNDS: Rect = Rect::new(-20.0, -92.4, 288.0, 97.0);
/// Every stretch of ground the map draws itself: the scenery's land stays out of it.
pub const GROUNDS: [Rect; 9] =
    [STREET, Rect::new(0.0, SOUTH_EDGE, 105.0, -18.0), YARD, BLOCK, APRON, areas::STAFF, BACKREACH, BACK_LANE, BERTH0];
/// Where the port meets the hill (y): the depots' strip and the staff district end at a retaining wall.
pub(crate) const SOUTH_EDGE: f32 = -60.0;
/// The ground the port grew into for V2: the yard behind the quay cranes and its lane, the quay's blind end.
pub(crate) const BACKREACH: Rect = Rect::new(165.0, 8.0, 230.0, 44.0);
pub(crate) const BACK_LANE: Rect = Rect::new(230.0, 34.0, 256.0, 44.0);
pub(crate) const BERTH0: Rect = Rect::new(256.0, 40.0, 288.0, 62.0);
pub const CEILING: f32 = 28.0;
/// The ground slabs' underside, and where a fall kills (the water).
const BOTTOM: f32 = -2.0;
pub const KILL_Z: f32 = -8.0;
pub const AXIS: f32 = harbour_yard::AXIS;
/// Harbour Yard's site (unchanged) and its quay edge, which runs on along the apron.
pub(crate) const YARD: Rect = Rect::new(0.0, 0.0, 105.0, 62.0);
pub const QUAY_EDGE: f32 = 62.0;
/// The low clip along the apron's quay edge (the yard's runs to its ceiling): high enough to stop a walk or a jump into
/// the gap, low enough to jet from a quay crane's sill beam to the deck over it.
const QUAY_CLIP_H: f32 = 3.0;

// ---------------------------------------------------------------------------------------------- the sectors
/// The street (kerbs, pavements, verge) and the port gate's canopy over both lanes.
pub(crate) const STREET: Rect = Rect::new(-15.0, -18.0, 165.0, 0.0);
pub const KERBS: (f32, f32) = (-10.5, -1.5);
pub const VERGE_Y: f32 = -12.0;
pub(crate) const CANOPY: Rect = Rect::new(45.0, -12.0, 60.0, 0.0);
pub const CANOPY_Z: (f32, f32) = (5.7, 6.0);
const CANOPY_COLUMNS: [Rect; 4] = [
    Rect::new(45.2, -11.9, 45.8, -11.3),
    Rect::new(59.2, -11.9, 59.8, -11.3),
    Rect::new(45.2, -0.8, 45.8, -0.2),
    Rect::new(59.2, -0.8, 59.8, -0.2),
];
/// The kerb islands between the lanes (open on the axis for the depot truck; the west one stands clear of the depot
/// truck's turn out of the court), the booth on the east one (from its roof a jet reaches the canopy), and the booths
/// on the pavements under the canopy.
const ISLANDS: [Rect; 2] = [Rect::new(22.0, -6.6, 32.0, -5.4), Rect::new(57.0, -6.6, 67.0, -5.4)];
const ISLAND_H: f32 = 0.2;
const JET_BOOTHS: [Rect; 1] = [Rect::new(60.4, -6.6, 63.4, -5.4)];
const GATE_BOOTHS: [Rect; 2] = [Rect::new(47.0, -12.0, 50.0, -10.8), Rect::new(55.0, -1.2, 58.0, 0.0)];
pub const BOOTH_H: f32 = 2.6;
/// Jersey barriers along the north pavement, bus shelters and parked trailers on the verge.
const STREET_BARRIERS: [Rect; 4] = [
    Rect::new(-12.0, -1.3, -8.0, -0.7),
    Rect::new(1.0, -1.3, 5.0, -0.7),
    Rect::new(24.0, -1.3, 28.0, -0.7),
    Rect::new(77.0, -1.3, 81.0, -0.7),
];
const BARRIER_H: f32 = 0.9;
const SHELTERS: [f32; 2] = [20.0, 85.0];
const SHELTER: (f32, f32) = (2.4, 2.6);
const PARKED: [Rect; 2] = [Rect::new(16.5, -16.6, 29.0, -14.1), Rect::new(76.0, -16.6, 88.5, -14.1)];
pub const TRAILER_DECK: f32 = 1.44;

/// The depots: the west shed and its mirror, their walls, roof and the court between them.
pub(crate) const DEPOT_W: Rect = Rect::new(7.0, -48.0, 45.0, -18.0);
pub const DEPOT_H: f32 = 9.0;
const WALL_T: f32 = 0.3;
const ROOF_T: f32 = 0.4;
const COURT_WALL: (Rect, f32) = (Rect::new(45.15, -48.15, 59.85, -47.85), 3.0);
pub const VERGE_SOUTH: f32 = -48.0;
/// West depot's roller doors (street side, x spans), dock doors (court side, y spans) and back door (x span).
const ROLLERS_W: [(f32, f32); 4] = [(9.5, 14.3), (17.5, 22.3), (29.7, 34.5), (37.7, 42.5)];
const ROLLER_H: f32 = 4.6;
const DOCKS: [(f32, f32); 3] = [(-27.0, -23.0), (-34.0, -30.0), (-41.0, -37.0)];
const DOCK_H: f32 = 4.4;
const BACK_DOOR_W: (f32, f32) = (25.0, 26.5);
const DOOR_H: f32 = 2.4;
/// West depot's storage deck, its stair (rising south onto it), posts, rails and racks.
const STORE_DECK_W: Rect = Rect::new(7.15, -47.85, 19.0, -39.0);
const STORE_Z: (f32, f32) = (3.0, 3.3);
const STORE_STAIR_W: Rect = Rect::new(13.0, -39.0, 14.4, -33.0);
// The rear gallery bridges the personnel door with 3 m clear below it.
const GALLERY_W: Rect = Rect::new(19.0, -47.85, 36.0, -45.5);
const RETURN_STAIR_W: Rect = Rect::new(36.0, -47.85, 42.0, -45.5);
const STORE_POSTS_W: [Rect; 5] = [
    Rect::new(18.78, -39.22, 19.0, -39.0),
    Rect::new(18.78, -44.0, 19.0, -43.78),
    Rect::new(9.0, -39.22, 9.22, -39.0),
    Rect::new(28.0, -45.72, 28.22, -45.5),
    Rect::new(35.78, -45.72, 36.0, -45.5),
];
const STORE_RAILS_W: [Rect; 4] = [
    Rect::new(7.15, -39.1, 13.0, -39.0),
    Rect::new(14.4, -39.1, 19.0, -39.0),
    Rect::new(18.9, -45.5, 19.0, -39.1),
    Rect::new(19.0, -45.6, 36.0, -45.5),
];
const RACKS_W: [Rect; 2] = [Rect::new(16.0, -31.0, 36.0, -30.0), Rect::new(16.0, -25.0, 36.0, -24.0)];
const RACK_H: f32 = 3.4;
const STAIR_SLAB: f32 = 0.35;

/// The yard block: its stack columns (x of each column's west side), bays (y of each bay's south end) and heights in
/// boxes per column and bay. The middle bay is open west of x 127 (the gantries' buffer spot and post P4).
pub(crate) const BLOCK: Rect = Rect::new(105.0, 0.0, 165.0, 44.0);
pub const STACK_COLS: [f32; 6] = [119.0, 121.5, 127.0, 129.5, 135.0, 137.5];
pub const STACK_BAYS: [f32; 3] = [3.0, 16.0, 29.0];
pub const STACK_HIGH: [[u8; 3]; 6] = [[1, 0, 2], [2, 0, 3], [3, 1, 2], [2, 2, 4], [4, 3, 1], [3, 4, 4]];
/// The block's south fence (x spans, the gaps let the trucks in and out) and the gantries' rails (x).
const BLOCK_FENCE: (f32, f32) = (120.0, 144.0);
pub const GANTRY_RAILS: [f32; 2] = [112.0, 142.0];
pub(crate) const EAST_ROAD: Rect = Rect::new(144.0, 0.0, 165.0, 44.0);

/// The apron: the screen stack at its west end, the quay cranes (middles, leg spacing, rails, leg size, sill beams)
/// and their stair towers (x of each tower's west side), the hatch covers set down on it.
pub(crate) const APRON: Rect = Rect::new(105.0, 44.0, 256.0, 62.0);
pub(crate) const SCREEN_STACK: (Rect, u8) = (Rect::new(108.0, 47.0, 110.44, 59.19), 4);
/// The boxes the art needs (x0, y0, x1, y1): `Rect` is the crate's own.
pub const CANOPY_BOX: [f32; 4] = [CANOPY.x0, CANOPY.y0, CANOPY.x1, CANOPY.y1];
pub const BLOCK_BOX: [f32; 4] = [BLOCK.x0, BLOCK.y0, BLOCK.x1, BLOCK.y1];
pub const HULL_BOX: [f32; 4] = [HULL.x0, HULL.y0, HULL.x1, HULL.y1];
pub const STS_X: [f32; 2] = [161.6, 214.4];
pub const STS_HALF_SPAN: f32 = 9.0;
pub const STS_RAILS: (f32, f32) = (47.0, 59.5);
pub const STS_LEG: f32 = 1.6;
pub const STS_SILL: (f32, f32) = (12.0, 13.6);
/// Half the sill beams' width (a walkway round the legs) and the bogies under the legs: half their length along the
/// rail, half their width, their height.
pub const STS_WALK: f32 = 1.6;
pub const STS_BOGIE: (f32, f32, f32) = (2.4, 0.55, 2.2);
/// A tower: five flights of `FLIGHT` rise over `FLIGHT_RUN`, switching back between two strips south of the land
/// rail, with landings at its ends; its top joins the land sill beam.
const FLIGHT: f32 = 2.72;
const FLIGHT_RUN: f32 = 3.6;
const LANDING: f32 = 1.2;
const TOWER_Y: (f32, f32, f32) = (44.1, 45.15, 46.2);
const APRON_COVERS: [Rect; 3] =
    [Rect::new(178.0, 44.4, 191.0, 48.6), Rect::new(128.0, 44.4, 141.0, 48.6), Rect::new(178.0, 57.2, 191.0, 61.4)];
const COVER_H: f32 = 1.5;
const BOLLARD_BEAT: (f32, f32, f32) = (110.0, 8.0, 226.0);

/// The ship: hull, deck, hatch covers per bay (middles), the deck stacks per bay and row (rows across y, boxes along
/// x, heights in boxes on the covers), the forecastle, the accommodation block and its decks, the gangway.
pub(crate) const HULL: Rect = Rect::new(125.0, 65.0, 255.0, 95.0);
pub const DECK_Z: f32 = 12.0;
pub const BAY_X: [f32; 6] = [148.4, 161.6, 174.8, 188.0, 201.2, 214.4];
pub const BAY_HALF: f32 = 6.1;
pub const COVER_Y: (f32, f32) = (66.8, 92.2);
pub const COVER_Z: f32 = 12.7;
pub const ROW_Y0: f32 = 67.0;
pub const ROW_PITCH: f32 = 2.5;
pub const ROWS: usize = 10;
pub const DECK_STACKS: [[u8; ROWS]; 6] = [
    [2, 0, 0, 0, 0, 0, 0, 0, 2, 1],
    // the west quay crane's cell is row 4
    [1, 0, 0, 0, 0, 2, 0, 0, 1, 2],
    // P5's well: rows 4 to 6
    [1, 0, 0, 0, 0, 0, 0, 0, 2, 1],
    [0; ROWS],
    [0; ROWS],
    // the east quay crane's cell is row 5
    [0, 0, 0, 1, 0, 0, 0, 0, 1, 2],
];
pub(crate) const FORECASTLE: (Rect, f32) = (Rect::new(226.0, 65.0, 255.0, 95.0), 14.4);
const FORECASTLE_STAIRS: [Rect; 2] = [Rect::new(221.5, 70.0, 226.0, 72.0), Rect::new(221.5, 88.0, 226.0, 90.0)];
pub(crate) const ACCOM: Rect = Rect::new(127.0, 70.0, 137.0, 90.0);
pub const ACCOM_TOP: f32 = 21.0;
const ACCOM_DECKS: [(Rect, f32); 2] =
    [(Rect::new(137.0, 70.0, 139.6, 90.0), 14.8), (Rect::new(137.0, 70.0, 139.6, 85.0), 17.6)];
const DECK_SLAB: f32 = 0.3;
const ACCOM_STAIRS: [(Rect, f32, f32, Dir); 3] = [
    (Rect::new(137.2, 66.4, 139.4, 70.0), 12.0, 14.8, Dir::North),
    (Rect::new(137.2, 90.0, 139.4, 93.6), 12.0, 14.8, Dir::South),
    (Rect::new(137.2, 85.0, 139.4, 88.6), 14.8, 17.6, Dir::South),
];
pub(crate) const GANGWAY: (Rect, f32, f32) = (Rect::new(135.0, 63.4, 155.0, 64.6), 0.0, DECK_Z);
pub const GANGWAY_TOP_X: f32 = GANGWAY_TOP.x0;
const GANGWAY_FOOT: Rect = Rect::new(131.0, 62.6, 135.0, 64.6);
const GANGWAY_TOP: Rect = Rect::new(155.0, 63.4, 158.5, 65.0);
const RAIL_H: f32 = 0.9;
/// A gangway's rail: how high over its treads and how thick it stops a player.
const RAIL_UP: f32 = 1.05;
const RAIL_T: f32 = 0.12;
/// The stores gangway: its stair (rising west), its foot on the quay, its head at the deck's edge.
pub(crate) const STORES_WAY: Rect = Rect::new(183.0, 63.4, 203.0, 64.6);
pub(crate) const STORES_FOOT: Rect = Rect::new(203.0, 62.6, 207.0, 64.6);
pub(crate) const STORES_HEAD: Rect = Rect::new(179.5, 63.4, 183.0, 65.0);

// ---------------------------------------------------------------------------------------------- what the art draws
/// What a drawn brush of the new sectors is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrontRole {
    /// The ground: its look says asphalt, paving, gravel, concrete or a shed's floor.
    Ground,
    Island,
    Booth,
    Canopy,
    CanopyColumn,
    Barrier,
    ShelterWall,
    ShelterRoof,
    ParkedTrailer,
    DepotWall,
    DepotRoof,
    CourtWall,
    StoreDeck,
    StoreRail,
    StorePost,
    Stair,
    Rack,
    /// A stack of containers (each `BOX_H` high), lying along x or y.
    Stack {
        along_x: bool,
    },
    QuayWall,
    Bollard,
    HatchCover,
    StsLeg,
    StsBogie,
    StsBeam,
    Landing,
    Hull,
    /// The flared bow and the rounded stern beyond the rails, in steps under the model's curves.
    ShipEnd,
    Plating,
    Bulkhead,
    Window,
    Console,
    MessTable,
    Bunk,
    Equipment(&'static str),
    ShipCover,
    Forecastle,
    Accommodation,
    AccomDeck,
    Gangway,
    /// A wall, its make ([`Skin`]).
    Wall(Skin),
    /// A palisade or a wire mesh: you see and shoot through it.
    Pales {
        mesh: bool,
    },
    /// A sliding gate's leaf.
    GateLeaf,
    /// A store's cage wall.
    Cage,
    /// The scanner tunnels at the street's ends and the strip curtains in them.
    Tunnel,
    Curtain,
    /// Concrete steps, the Town Steps' terraces.
    Steps,
    Terrace,
    /// A flat roof with a kerb, a canopy over a door, an open shed's roof and its posts.
    FlatRoof,
    Awning,
    ShedRoof,
    Post,
    /// A fitting and the quarter turns it stands at.
    Fit(Fit, u8),
    Sign(Plate),
    /// A box with no marks; a bar of a box stripped to its frame.
    BlankBox,
    FrameBar,
    /// The clinic's runway and a panel hung from it (its box colour).
    Runway,
    HungPanel(u8),
    /// The spare boom and its trestles.
    BoomSection,
    Trestle,
    /// The pit's concrete sides and the doors its rails run through.
    PitSide {
        along_x: bool,
    },
    TunnelDoor,
    /// The unmarked cable, a drain's grating.
    Cable,
    Drain,
}

/// What a wall is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skin {
    Precast,
    Sheet,
    Retaining,
    Block,
    Partition,
    Insulated,
    Bunker,
    Garden,
}

impl Skin {
    pub const fn look(self) -> L {
        match self {
            Skin::Precast | Skin::Retaining | Skin::Bunker => L::Concrete,
            Skin::Sheet | Skin::Insulated => L::Metal,
            Skin::Block | Skin::Partition | Skin::Garden => L::Wall,
        }
    }
}

/// A sign on a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Plate {
    Canteen,
    Lockers,
    Danger,
    Workshop,
    Lashers,
    Zero,
    Cold,
    Clinic,
    Freight,
    Customs,
    HarbourMaster,
}

/// What fills a hole in a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hole {
    Door,
    Roller,
    Glass,
    /// A cold store's doorway.
    Cold,
}

/// One drawn brush: what it is, its look and its Bevy-space box (a ramp rises toward `ramp`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrontPiece {
    pub role: FrontRole,
    pub look: L,
    pub min: Vec3,
    pub max: Vec3,
    pub ramp: Option<Vec3>,
}

/// The art's view of the map: Harbour Yard's pieces and openings as its kit draws them, the new sectors' pieces and
/// openings, and the ship's rails (clips the art shows). The fences are pieces ([`FrontRole::Pales`]).
#[derive(Debug, Clone, Default)]
pub struct FrontArt {
    pub yard: HarbourArt,
    pub pieces: Vec<FrontPiece>,
    pub openings: Vec<ArtOpening>,
    pub rails: Vec<(Vec3, Vec3)>,
}

/// The builder plus the art's record of what each new brush is (Harbour Yard's `Kit`, copied: it is private there).
struct Kit {
    b: Builder,
    art: FrontArt,
}

impl Kit {
    fn equipment(&mut self, id: &'static str, x: f32, y: f32, z: f32) {
        let (l, w, h) = match id {
            "reach_stacker" => (11.8, 6.4, 6.4),
            "terminal_tractor" => (6.0, 2.6, 3.3),
            "service_van" => (5.2, 2.1, 2.55),
            "light_tower" => (3.6, 2.4, 8.6),
            "scissor_lift" => (2.5, 1.2, 2.55),
            "pallet_jack" => (1.6, 0.6, 1.25),
            "fuel_bowser" => (4.2, 1.9, 2.6),
            "flatrack" => (6.06, 2.44, 2.9),
            "reefer" => (6.06, 2.44, 2.6),
            "lashing_cage" => (2.4, 1.2, 1.9),
            "twistlock_bin" => (1.2, 1.0, 0.95),
            "tyre_stack" => (1.3, 1.3, 1.05),
            "life_ring" => (0.6, 0.34, 1.9),
            "hydrant" => (0.7, 0.7, 1.05),
            "hose_cabinet" => (1.0, 0.45, 1.75),
            "water_barrier" => (2.0, 0.55, 1.0),
            "jersey_barrier" => (3.0, 0.62, 0.9),
            "cones" => (2.2, 0.8, 0.75),
            "gate_booth" => (2.6, 1.9, 3.05),
            "boom_barrier" => (4.8, 0.7, 1.2),
            "bus_shelter" => (4.2, 1.7, 2.65),
            "street_lamp" => (2.0, 0.5, 8.0),
            "traffic_light" => (0.7, 0.55, 3.9),
            "bench" => (1.8, 0.65, 0.85),
            "litter_bin" => (0.6, 0.6, 1.0),
            "vending" => (0.95, 0.8, 1.9),
            "ev_charger" => (0.6, 0.45, 1.55),
            "planter" => (2.0, 1.0, 1.65),
            "pallets" => (1.25, 1.05, 1.3),
            "crates" => (2.2, 1.5, 1.65),
            "drums" => (1.2, 1.2, 1.05),
            "ibc" => (1.2, 1.0, 1.18),
            "cable_reel" => (1.0, 1.7, 1.7),
            "gas_cage" => (1.6, 0.9, 1.95),
            "skip" => (4.0, 2.0, 1.75),
            "wheelie_bins" => (2.3, 0.85, 1.25),
            "substation" => (2.6, 1.6, 2.35),
            "genset" => (3.2, 1.3, 1.9),
            "site_cabin" => (6.0, 3.3, 2.9),
            "compressor" => (3.0, 1.6, 1.45),
            "pipes" => (6.2, 1.8, 0.95),
            "hvac" => (2.4, 1.3, 1.45),
            "toilet" => (1.2, 1.2, 2.35),
            "tree_round" => (5.4, 5.4, 7.4),
            "tree_poplar" => (2.8, 2.8, 10.0),
            "tree_pine" => (4.4, 4.4, 9.5),
            "tree_palm" => (5.0, 5.0, 7.6),
            "tree_blossom" => (5.0, 5.0, 6.0),
            "tree_young" => (1.8, 1.8, 4.2),
            "bush_round" => (1.8, 1.6, 1.3),
            "bush_flowering" => (1.8, 1.4, 1.15),
            "hedge" => (3.0, 0.95, 1.35),
            "grass" => (1.4, 1.4, 0.7),
            "agave" => (1.5, 1.5, 1.1),
            "rock" => (1.8, 1.4, 0.9),
            _ => panic!("missing port dimensions for {id}"),
        };
        let (r, role) = (Rect::new(x, y, x + l, y + w), FrontRole::Equipment(id));
        let Some(parts) = bumps::bumps(id) else { return self.solid(role, r, z, z + h, L::Metal) };
        // drawn in its whole box, solid only where it is something
        let (min, max) = r.bevy_box(z, z + h);
        self.art.pieces.push(FrontPiece { role, look: L::Metal, min, max, ramp: None });
        for &[x0, y0, z0, x1, y1, z1] in parts {
            self.b.solid(Rect::new(x + x0, y + y0, x + x1, y + y1), z + z0, z + z1, L::Metal);
        }
    }

    /// Run `f` and tag every drawn brush it added with `role`.
    fn with(&mut self, role: FrontRole, f: impl FnOnce(&mut Builder)) {
        let from = self.b.world.brushes.len();
        f(&mut self.b);
        for br in &self.b.world.brushes[from..] {
            if matches!(br.kind, BrushKind::Solid | BrushKind::SolidNonWalkable) && br.look != L::Invisible {
                self.art.pieces.push(FrontPiece { role, look: br.look, min: br.min, max: br.max, ramp: br.ramp });
            }
        }
    }

    fn solid(&mut self, role: FrontRole, r: Rect, z0: f32, z1: f32, look: L) {
        self.with(role, |b| b.solid(r, z0, z1, look));
    }

    fn opening(&mut self, kind: OpeningKind, o: &Opening, t: f32) {
        let (min, max) = o.line.rect(o.a0, o.a1, t).bevy_box(o.z0, o.z1);
        self.art.openings.push(ArtOpening { kind, min, max });
    }

    fn clip(&mut self, r: Rect, z0: f32, z1: f32) {
        self.b.clip(r, z0, z1);
    }

    /// Something the art draws that nothing collides with (a sign, paper on the floor), or whose collision is a clip.
    fn show(&mut self, role: FrontRole, r: Rect, z0: f32, z1: f32) {
        let (min, max) = r.bevy_box(z0, z1);
        self.art.pieces.push(FrontPiece { role, look: L::Invisible, min, max, ramp: None });
    }

    /// A fitting with its south-west corner at (x, y), turned so that its front faces `turn` ([`fit`]).
    fn fit(&mut self, f: Fit, x: f32, y: f32, z: f32, turn: u8) {
        let (l, w, h) = f.size();
        let (l, w) = if turn % 2 == 0 { (l, w) } else { (w, l) };
        let (r, role) = (Rect::new(x, y, x + l, y + w), FrontRole::Fit(f, turn));
        if !f.solid() {
            return self.show(role, r, z, z + h);
        }
        let Some(parts) = bumps::fit_bumps(f) else { return self.solid(role, r, z, z + h, L::Metal) };
        let (min, max) = r.bevy_box(z, z + h);
        self.art.pieces.push(FrontPiece { role, look: L::Metal, min, max, ramp: None });
        for &[x0, y0, z0, x1, y1, z1] in parts {
            // turned with it, a quarter at a time
            let (x0, y0, x1, y1) = match turn % 4 {
                0 => (x0, y0, x1, y1),
                1 => (l - y1, x0, l - y0, x1),
                2 => (l - x1, w - y1, l - x0, w - y0),
                _ => (y0, w - x1, y1, w - x0),
            };
            self.b.solid(Rect::new(x + x0, y + y0, x + x1, y + y1), z + z0, z + z1, L::Metal);
        }
    }

    /// The ground a plan's pieces make.
    fn ground(&mut self, plan: &FloorPlan) {
        for &(r, look) in plan.pieces() {
            self.solid(FrontRole::Ground, r, BOTTOM, 0.0, look);
        }
    }

    /// A hole's frame, and its glass if it is a window.
    fn hole(&mut self, o: &Opening, what: Hole, t: f32) {
        match what {
            Hole::Roller => self.opening(OpeningKind::Roller, o, t),
            Hole::Door | Hole::Cold => self.opening(OpeningKind::Door, o, t),
            Hole::Glass => self.pane(o, t),
        }
    }

    fn pane(&mut self, o: &Opening, t: f32) {
        self.solid(FrontRole::Window, o.line.rect(o.a0, o.a1, t), o.z0, o.z1, L::Glass);
    }

    /// A building's four walls on its footprint's edges, `z` low and high, with their doors and windows.
    fn room(&mut self, r: Rect, z: (f32, f32), skin: Skin, holes: &[(Opening, Hole)]) {
        for (o, what) in holes {
            self.hole(o, *what, WALL_T);
        }
        let cut: Vec<Opening> = holes.iter().map(|h| h.0).collect();
        for w in box_walls(r, z.0, z.1, WALL_T, skin.look()) {
            self.with(FrontRole::Wall(skin), |b| b.wall(&w, &cut));
        }
    }

    /// A thin wall inside a building on `line`, `a` from and to along it; its openings are cut through it, bare.
    fn partition(&mut self, line: Line, a: (f32, f32), z: (f32, f32), holes: &[Opening]) {
        let w = WallDef { line, a0: a.0, a1: a.1, z0: z.0, z1: z.1, t: 0.16, look: L::Wall };
        self.with(FrontRole::Wall(Skin::Partition), |b| b.wall(&w, holes));
    }

    /// A building's roof on its walls.
    fn roof(&mut self, r: Rect, z: f32, role: FrontRole) {
        self.solid(role, r.grow(WALL_T / 2.0 + 0.1), z, z + 0.3, L::Roof);
    }

    /// A container with everything but its frame taken off.
    fn frame_box(&mut self, r: Rect, z: f32) {
        let (w, h) = (0.16, super::port::BOX_H);
        for x in [r.x0, r.x1 - w] {
            for y in [r.y0, r.y1 - w] {
                self.solid(FrontRole::FrameBar, Rect::new(x, y, x + w, y + w), z + w, z + h - w, L::Metal);
            }
            for z in [z, z + h - w] {
                self.solid(FrontRole::FrameBar, Rect::new(x, r.y0 + w, x + w, r.y1 - w), z, z + w, L::Metal);
            }
        }
        for y in [r.y0, r.y1 - w] {
            for z in [z, z + h - w] {
                self.solid(FrontRole::FrameBar, Rect::new(r.x0, y, r.x1, y + w), z, z + w, L::Metal);
            }
        }
    }

    /// The rail on a gangway's open side (its south), up the stair and along its head: it stops a player as high as it
    /// is drawn, so somebody can come at the stair over it with a jetpack. Below the stair it stays shut to the water.
    fn stair_rail(&mut self, way: Rect, rise: Dir, head: Rect) {
        let low = BOTTOM - 1.0;
        // over the landing at its head
        self.clip(Rect::new(head.x0, way.y0 - RAIL_T, head.x1, way.y0), low, DECK_Z + RAIL_UP);
        let (min, max) = Rect::new(way.x0, way.y0 - RAIL_T, way.x1, way.y0).bevy_box(0.0, DECK_Z);
        let mut b = Brush::ramp(min, max, rise.bevy(), BrushKind::PlayerClip);
        // the slope lifted to the handrail, the box round it stretched to match
        let slope = b.planes.last_mut().expect("a ramp has its slope plane");
        slope.dist += RAIL_UP * slope.normal.y;
        for p in &mut b.planes {
            if p.normal == Vec3::Y {
                p.dist = DECK_Z + RAIL_UP;
            } else if p.normal == Vec3::NEG_Y {
                p.dist = -low;
            }
        }
        (b.min.y, b.max.y) = (low, DECK_Z + RAIL_UP);
        self.b.world.push(b);
        // the gap between the stair and the quay, shut where the stair leaves its foot
        let x = if head.x0 > way.x0 { way.x0 } else { way.x1 - RAIL_T };
        self.clip(Rect::new(x, QUAY_EDGE + 0.6, x + RAIL_T, way.y0 - RAIL_T), low, QUAY_CLIP_H);
    }

    /// A rail the art draws (the ship's and the gangway's): a clip `z0..z1`.
    fn rail(&mut self, r: Rect, z0: f32, z1: f32) {
        self.b.clip(r, z0, z1);
        self.art.rails.push(r.bevy_box(z0, z1));
    }
}

/// An open stair's collision: the ramp over `r` from `z0` up to `top` toward `rise`, cut off [`STAIR_SLAB`] under its
/// slope, so it is a sloped slab with head room under its top end (Harbour Yard's `stair_slab`, with a floor height).
fn stair(b: &mut Builder, r: Rect, z0: f32, top: f32, rise: Dir) {
    let (min, max) = r.bevy_box(z0, top);
    let mut br = Brush::ramp(min, max, rise.bevy(), BrushKind::Solid).with_look(L::Metal);
    let slope = *br.planes.last().expect("a ramp has its slope plane");
    br.planes.push(Plane { normal: -slope.normal, dist: -(slope.dist - STAIR_SLAB * slope.normal.y) });
    b.world.push(br);
}

fn mirror(r: Rect) -> Rect {
    r.mirror_x(AXIS)
}

// ---------------------------------------------------------------------------------------------- the ground
fn ground(k: &mut Kit) {
    let mut south = FloorPlan::new(Rect::new(0.0, SOUTH_EDGE, 105.0, STREET.y0), L::Concrete);
    south.patch(Rect::new(0.0, SOUTH_EDGE, 105.0, VERGE_SOUTH), L::Gravel);
    south.patch(DEPOT_W, L::Floor);
    south.patch(mirror(DEPOT_W), L::Floor);
    let mut street = FloorPlan::new(STREET, L::Asphalt);
    street.patch(Rect::new(STREET.x0, STREET.y0, STREET.x1, VERGE_Y), L::Gravel);
    street.patch(Rect::new(STREET.x0, VERGE_Y, STREET.x1, KERBS.0), L::Paving);
    street.patch(Rect::new(STREET.x0, KERBS.1, STREET.x1, STREET.y1), L::Paving);
    let mut block = FloorPlan::new(BLOCK, L::Concrete);
    block.patch(EAST_ROAD, L::Asphalt);
    block.patch(areas::COLD, L::Floor);
    block.patch(areas::CLINIC, L::Concrete);
    block.patch(Rect::new(112.6, BLOCK.y0, 117.6, BLOCK.y1), L::Asphalt);
    let apron = FloorPlan::new(APRON, L::Concrete);
    for plan in [&south, &street, &block, &apron] {
        k.ground(plan);
    }
    // the quay wall on along the apron (the yard's own stops at its site)
    k.solid(
        FrontRole::QuayWall,
        Rect::new(YARD.x1, QUAY_EDGE, BERTH0.x1, QUAY_EDGE + 0.6),
        BOTTOM - 1.0,
        0.0,
        L::Concrete,
    );
}

// ---------------------------------------------------------------------------------------------- the street
fn street(k: &mut Kit) {
    k.solid(FrontRole::Canopy, CANOPY, CANOPY_Z.0, CANOPY_Z.1, L::Roof);
    for r in CANOPY_COLUMNS {
        k.solid(FrontRole::CanopyColumn, r, 0.0, CANOPY_Z.0, L::Metal);
    }
    for r in ISLANDS {
        k.solid(FrontRole::Island, r, 0.0, ISLAND_H, L::Concrete);
    }
    for r in JET_BOOTHS {
        k.solid(FrontRole::Booth, r, ISLAND_H, BOOTH_H, L::Wall);
    }
    for r in GATE_BOOTHS {
        k.solid(FrontRole::Booth, r, 0.0, BOOTH_H, L::Wall);
    }
    for r in STREET_BARRIERS {
        k.solid(FrontRole::Barrier, r, 0.0, BARRIER_H, L::Concrete);
    }
    for x in SHELTERS {
        k.solid(FrontRole::ShelterWall, Rect::new(x - 2.0, -13.1, x + 2.0, -12.9), 0.0, SHELTER.0, L::Glass);
        k.solid(FrontRole::ShelterRoof, Rect::new(x - 2.0, -13.4, x + 2.0, -12.0), SHELTER.0, SHELTER.1, L::Roof);
    }
    for r in PARKED {
        k.solid(FrontRole::ParkedTrailer, r, 0.0, TRAILER_DECK, L::Vehicle);
    }
}

// ---------------------------------------------------------------------------------------------- the depots
fn depot(k: &mut Kit, flip: bool) {
    let f = |r: Rect| if flip { mirror(r) } else { r };
    let shed = f(DEPOT_W);
    let court_x = if flip { shed.x0 } else { shed.x1 };
    let mut openings = Vec::new();
    // the offices in the depots' outer corners have a door and windows on the gate where a roller door would be
    for (o, what) in interiors::office_openings(flip) {
        k.hole(&o, what, WALL_T);
        openings.push(o);
    }
    for &(a0, a1) in if flip { &ROLLERS_W[1..3] } else { &ROLLERS_W[..3] } {
        let o = Opening::y(shed.y1, a0, a1, 0.0, ROLLER_H);
        let o = if flip { o.mirror_x(AXIS) } else { o };
        k.opening(OpeningKind::Roller, &o, WALL_T);
        openings.push(o);
    }
    for &(a0, a1) in if flip { &DOCKS[..] } else { &DOCKS[1..] } {
        let o = Opening::x(court_x, a0, a1, 0.0, DOCK_H);
        k.opening(OpeningKind::Roller, &o, WALL_T);
        openings.push(o);
    }
    let back = Opening::y(shed.y0, BACK_DOOR_W.0, BACK_DOOR_W.1, 0.0, DOOR_H);
    let back = if flip { back.mirror_x(AXIS) } else { back };
    k.opening(OpeningKind::Door, &back, WALL_T);
    openings.push(back);
    for w in box_walls(shed, 0.0, DEPOT_H, WALL_T, L::CladSage) {
        k.with(FrontRole::DepotWall, |b| b.wall(&w, &openings));
    }
    k.solid(FrontRole::DepotRoof, shed.grow(WALL_T / 2.0 + 0.4), DEPOT_H, DEPOT_H + ROOF_T, L::Roof);
    // no one stands on the roof (it is a sawtooth in the art)
    k.clip(shed.grow(WALL_T / 2.0 + 0.4), DEPOT_H + ROOF_T, CEILING);
    k.solid(FrontRole::StoreDeck, f(STORE_DECK_W), STORE_Z.0, STORE_Z.1, L::Metal);
    k.solid(FrontRole::StoreDeck, f(GALLERY_W), STORE_Z.0, STORE_Z.1, L::Metal);
    let rise = if flip { Dir::East } else { Dir::West };
    k.with(FrontRole::Stair, |b| stair(b, f(RETURN_STAIR_W), 0.0, STORE_Z.1, rise));
    for r in STORE_POSTS_W {
        k.solid(FrontRole::StorePost, f(r), 0.0, STORE_Z.0, L::Metal);
    }
    for r in STORE_RAILS_W {
        k.solid(FrontRole::StoreRail, f(r), STORE_Z.1, STORE_Z.1 + 1.0, L::Metal);
    }
    k.with(FrontRole::Stair, |b| stair(b, f(STORE_STAIR_W), 0.0, STORE_Z.1, Dir::South));
    for r in RACKS_W {
        k.solid(FrontRole::Rack, f(r), 0.0, RACK_H, L::Metal);
    }
}

fn depots(k: &mut Kit) {
    depot(k, false);
    depot(k, true);
    k.solid(FrontRole::CourtWall, COURT_WALL.0, 0.0, COURT_WALL.1, L::Concrete);
}

// ---------------------------------------------------------------------------------------------- the block
/// Each static stack in the block: its footprint and height in boxes.
pub(crate) fn block_stacks() -> Vec<(Rect, u8)> {
    let mut v = Vec::new();
    for (c, &x) in STACK_COLS.iter().enumerate() {
        for (b, &y) in STACK_BAYS.iter().enumerate() {
            let h = STACK_HIGH[c][b];
            if h > 0 {
                v.push((Rect::new(x, y, x + super::port::BOX_W, y + super::port::BOX_L), h));
            }
        }
    }
    v
}

fn block(k: &mut Kit) {
    let h = super::port::BOX_H;
    for (r, n) in block_stacks() {
        let look = [L::ContainerRed, L::ContainerBlue, L::ContainerTeal, L::ContainerOrange]
            [(r.x0 as usize + r.y0 as usize) % 4];
        k.solid(FrontRole::Stack { along_x: false }, r, 0.0, h * n as f32, look);
    }
}

// ---------------------------------------------------------------------------------------------- the apron
/// A quay crane's legs (up through the clip: the art's legs run on to the boom), the bogies under them on the rails,
/// and its sill beams, as wide as a walkway round the legs: (role, footprint, z0, z1) each. The land beam runs on west
/// to its stair tower's top.
pub(crate) fn sts_frame(cx: f32) -> Vec<(FrontRole, Rect, f32, f32)> {
    let (h, l, w) = (STS_HALF_SPAN, STS_LEG / 2.0, STS_WALK);
    let (land, sea) = STS_RAILS;
    let mut v = Vec::new();
    for x in [cx - h, cx + h] {
        for y in [land, sea] {
            v.push((FrontRole::StsLeg, Rect::new(x - l, y - l, x + l, y + l), 0.0, CEILING));
            for (x0, x1) in [(x - STS_BOGIE.0, x - l), (x + l, x + STS_BOGIE.0)] {
                v.push((FrontRole::StsBogie, Rect::new(x0, y - STS_BOGIE.1, x1, y + STS_BOGIE.1), 0.0, STS_BOGIE.2));
            }
        }
    }
    let tower_top = tower_x(cx) + LANDING + FLIGHT_RUN;
    let beam = |r: Rect| -> Vec<Rect> {
        [cx - h, cx + h].iter().fold(vec![r], |acc, &x| {
            acc.iter()
                .flat_map(|q| q.subtract(&leg_hole(x, land)).into_iter().flat_map(|q| q.subtract(&leg_hole(x, sea))))
                .collect()
        })
    };
    let mut beams = beam(Rect::new(tower_top, land - w, cx + h + w, land + w));
    beams.extend(beam(Rect::new(cx - h - w, sea - w, cx + h + w, sea + w)));
    for x in [cx - h, cx + h] {
        beams.extend(beam(Rect::new(x - w, land + w, x + w, sea - w)));
    }
    for r in beams {
        v.push((FrontRole::StsBeam, r, STS_SILL.0, STS_SILL.1));
    }
    v
}

/// A leg's footprint, cut out of the beams round it (they meet it, they do not run through it).
fn leg_hole(x: f32, y: f32) -> Rect {
    let l = STS_LEG / 2.0;
    Rect::new(x - l, y - l, x + l, y + l)
}

/// The west side of a quay crane's stair tower: just west of its south-west leg.
pub fn tower_x(cx: f32) -> f32 {
    cx - STS_HALF_SPAN - STS_LEG / 2.0 - 2.0 * LANDING - FLIGHT_RUN
}

/// A stair tower's flights (footprint, low z, high z, the way it rises) and landings (footprint, top z).
#[allow(clippy::type_complexity)]
pub(crate) fn tower(cx: f32) -> (Vec<(Rect, f32, f32, Dir)>, Vec<(Rect, f32)>) {
    let x0 = tower_x(cx);
    let (ya, ym, yb) = TOWER_Y;
    let (run0, run1) = (x0 + LANDING, x0 + LANDING + FLIGHT_RUN);
    let mut flights = Vec::new();
    let mut landings = Vec::new();
    let n = (STS_SILL.1 / FLIGHT).round() as usize;
    for k in 0..n {
        let (z0, z1) = (FLIGHT * k as f32, FLIGHT * (k + 1) as f32);
        if k % 2 == 0 {
            flights.push((Rect::new(run0, ya, run1, ym), z0, z1, Dir::East));
            let y1 = if k + 1 == n { yb.min(STS_RAILS.0 - STS_WALK) } else { yb };
            landings.push((Rect::new(run1, ya, run1 + LANDING, y1), z1));
        } else {
            flights.push((Rect::new(run0, ym, run1, yb), z0, z1, Dir::West));
            landings.push((Rect::new(x0, ya, run0, yb), z1));
        }
    }
    (flights, landings)
}

fn apron(k: &mut Kit) {
    let (r, n) = SCREEN_STACK;
    k.solid(FrontRole::Stack { along_x: false }, r, 0.0, super::port::BOX_H * n as f32, L::ContainerTeal);
    for cx in STS_X {
        for (role, r, z0, z1) in sts_frame(cx) {
            k.solid(role, r, z0, z1, L::Accent);
        }
        let (flights, landings) = tower(cx);
        for (r, z0, z1, rise) in flights {
            k.with(FrontRole::Stair, |b| stair(b, r, z0, z1, rise));
        }
        for (r, z) in landings {
            k.solid(FrontRole::Landing, r, z - DECK_SLAB, z, L::Metal);
        }
    }
    for r in APRON_COVERS {
        k.solid(FrontRole::HatchCover, r, 0.0, COVER_H, L::Metal);
    }
    let (x0, beat, x1) = BOLLARD_BEAT;
    let mut x = x0;
    while x <= x1 {
        let r = Rect::new(x - 0.3, QUAY_EDGE - 1.2, x + 0.3, QUAY_EDGE - 0.6);
        let clear = !APRON_COVERS.iter().any(|c| c.overlaps(&r.grow(0.3))) && !GANGWAY_FOOT.grow(1.5).overlaps(&r);
        if clear {
            k.solid(FrontRole::Bollard, r, 0.0, 0.6, L::Metal);
        }
        x += beat;
    }
}

// ---------------------------------------------------------------------------------------------- the ship
/// The middle (y) of deck row `r`.
pub fn row_y(r: usize) -> f32 {
    ROW_Y0 + ROW_PITCH * r as f32 + super::port::BOX_W / 2.0
}

/// Each deck stack: its footprint and height in boxes.
pub(crate) fn deck_stacks() -> Vec<(Rect, u8)> {
    let (hl, hw) = (super::port::BOX_L / 2.0, super::port::BOX_W / 2.0);
    let mut v = Vec::new();
    for (b, &cx) in BAY_X.iter().enumerate() {
        for r in 0..ROWS {
            let n = DECK_STACKS[b][r];
            if n > 0 {
                let y = row_y(r);
                v.push((Rect::new(cx - hl, y - hw, cx + hl, y + hw), n));
            }
        }
    }
    v
}

fn ship(k: &mut Kit) {
    sanderling::build(k);
    for (bay, cx) in BAY_X.into_iter().enumerate() {
        if matches!(bay, 3 | 4) {
            continue;
        }
        k.solid(
            FrontRole::ShipCover,
            Rect::new(cx - BAY_HALF, COVER_Y.0, cx + BAY_HALF, COVER_Y.1),
            DECK_Z,
            COVER_Z,
            L::Metal,
        );
    }
    let h = super::port::BOX_H;
    for (i, (r, n)) in deck_stacks().into_iter().enumerate() {
        let look = [L::ContainerBlue, L::ContainerRed, L::ContainerOrange, L::ContainerTeal][i % 4];
        k.solid(FrontRole::Stack { along_x: true }, r, COVER_Z, COVER_Z + h * n as f32, look);
    }
    let (fc, ftop) = FORECASTLE;
    k.solid(FrontRole::Forecastle, fc, DECK_Z, ftop, L::Metal);
    for r in FORECASTLE_STAIRS {
        k.with(FrontRole::Stair, |b| stair(b, r, DECK_Z, ftop, Dir::East));
    }
    // Outside stairs and galleries serve the cabins and bridge.
    let a = ACCOM;
    for (r, top) in ACCOM_DECKS {
        k.solid(FrontRole::AccomDeck, r, top - DECK_SLAB, top, L::Metal);
    }
    for (r, z0, z1, rise) in ACCOM_STAIRS {
        k.with(FrontRole::Stair, |b| stair(b, r, z0, z1, rise));
    }
    // nothing stands on its roof (the bridge and the funnel are above the clip)
    k.clip(Rect::new(a.x0, a.y0, ACCOM_DECKS[0].0.x1, a.y1), ACCOM_TOP, CEILING);
    // the gangway in the gap: its foot on the quay, the stair along the hull, its head at the deck's edge
    let (g, z0, z1) = GANGWAY;
    k.solid(FrontRole::Landing, GANGWAY_FOOT, -DECK_SLAB, 0.0, L::Metal);
    k.with(FrontRole::Gangway, |b| stair(b, g, z0, z1, Dir::East));
    k.solid(FrontRole::Landing, GANGWAY_TOP, DECK_Z - DECK_SLAB, DECK_Z, L::Metal);
    // its rail over the gap and the foot's open side
    k.stair_rail(g, Dir::East, GANGWAY_TOP);
    k.art.rails.push(Rect::new(g.x0, QUAY_EDGE + 0.6, GANGWAY_TOP.x1, g.y0).bevy_box(BOTTOM - 1.0, DECK_Z + 1.2));
    k.rail(
        Rect::new(GANGWAY_FOOT.x0 - 0.3, QUAY_EDGE + 0.6, GANGWAY_FOOT.x0, GANGWAY_FOOT.y1),
        BOTTOM - 1.0,
        QUAY_CLIP_H,
    );
    sanderling::stores_gangway(k);
    // the deck's rails: round the hull, open at the gangway's head; higher along the forecastle
    let hl = HULL;
    let fx = FORECASTLE.0.x0;
    let fz = FORECASTLE.1 + RAIL_H;
    for (x0, x1, z1) in [
        (hl.x0, g.x1, DECK_Z + RAIL_H),
        (GANGWAY_TOP.x1, STORES_HEAD.x0, DECK_Z + RAIL_H),
        (STORES_HEAD.x1, PASSAGE.0, DECK_Z + RAIL_H),
        (PASSAGE.1, fx, DECK_Z + RAIL_H),
        (fx, hl.x1, fz),
    ] {
        k.rail(Rect::new(x0, hl.y0 - 0.3, x1, hl.y0), DECK_Z, z1);
    }
    for (x0, x1, z1) in [(hl.x0, fx, DECK_Z + RAIL_H), (fx, hl.x1, fz)] {
        k.rail(Rect::new(x0, hl.y1, x1, hl.y1 + 0.3), DECK_Z, z1);
    }
    k.rail(Rect::new(hl.x0 - 0.3, hl.y0 - 0.3, hl.x0, hl.y1 + 0.3), DECK_Z, DECK_Z + RAIL_H);
    k.rail(Rect::new(hl.x1, hl.y0 - 0.3, hl.x1 + 0.3, hl.y1 + 0.3), DECK_Z, fz);
}

// ---------------------------------------------------------------------------------------------- bounds
/// Harbour Yard's fence gates: south (x spans) and east (y spans).
pub const YARD_GATES_S: [(f32, f32); 2] = [(8.0, 14.0), (91.0, 97.0)];
pub const YARD_GATES_E: [(f32, f32); 2] = [(22.0, 28.0), (50.0, 56.0)];

fn spans(from: f32, to: f32, gaps: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut v = Vec::new();
    let mut at = from;
    for &(a, b) in gaps {
        if a > at {
            v.push((at, a));
        }
        at = at.max(b);
    }
    if to > at {
        v.push((at, to));
    }
    v
}

/// Whether a brush of Harbour Yard is one of its own bounds (its fence clips and its ceiling), which this map
/// replaces with its own. Its quay clip stays.
fn yard_bound(b: &Brush) -> bool {
    let (x0, x1) = (b.min.x, b.max.x);
    let (y0, y1) = (-b.max.z, -b.min.z);
    b.kind == BrushKind::PlayerClip
        && (x1 <= YARD.x0 + 1e-3
            || x0 >= YARD.x1 - 1e-3
            || y1 <= YARD.y0 + 1e-3
            || y0 >= harbour_yard::dims::SITE.3 - 1e-3
            || b.min.y >= harbour_yard::dims::CEILING - 1e-3)
}

/// What runs along the ground: the quay's and the yards' drains, and the cable that is on no plan, from the substation's
/// switch house to the pit under Berth 0 (The Unmarked Cable follows it).
fn services(k: &mut Kit) {
    let line = |k: &mut Kit, role, w: f32, pts: &[(f32, f32)]| {
        for p in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (p[0], p[1]);
            let r = Rect::new(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)).grow(w / 2.0);
            k.show(role, r, 0.0, 0.06);
        }
    };
    line(k, FrontRole::Cable, 0.22, &[(157.2, -53.6), (151.0, -53.6), (151.0, -47.4), (145.4, -47.4), (145.4, -19.2)]);
    line(k, FrontRole::Cable, 0.22, &[(145.4, -19.2), (145.4, 2.6), (144.2, 2.6), (144.2, 18.9)]);
    line(k, FrontRole::Cable, 0.22, &[(144.2, 22.2), (144.2, 43.7), (166.6, 43.7), (166.6, 40.0), (229.0, 40.0)]);
    line(k, FrontRole::Cable, 0.22, &[(229.0, 40.0), (229.0, 43.0), (255.2, 43.0), (255.2, 49.2), (264.4, 49.2)]);
    for (x0, x1) in [(106.0, 126.0), (145.0, 176.0), (193.0, 255.0)] {
        line(k, FrontRole::Drain, 0.3, &[(x0, 52.6), (x1, 52.6)]);
    }
    for pts in [[(22.0, -56.0), (48.0, -56.0)], [(58.0, -56.0), (90.0, -56.0)], [(168.0, 28.2), (174.0, 28.2)]] {
        line(k, FrontRole::Drain, 0.3, &pts);
    }
}

/// HARBOUR FRONT's static level (no movers posed yet) and what its art draws. The team spawns are Harbour Yard's
/// (team deathmatch plays the yard); FRONTLINE takes its spawns from `frontline.ron`.
pub fn build() -> (Level, FrontArt) {
    let (yard, yard_art) = harbour_yard::harbour_yard_art();
    let mut k = Kit { b: Builder::default(), art: FrontArt { yard: yard_art, ..Default::default() } };
    for br in yard.world.brushes {
        if !yard_bound(&br) {
            k.b.world.push(br);
        }
    }
    ground(&mut k);
    street(&mut k);
    depots(&mut k);
    block(&mut k);
    apron(&mut k);
    ship(&mut k);
    areas::staff(&mut k);
    areas::backreach(&mut k);
    areas::berth0(&mut k);
    areas::block_extras(&mut k);
    town::build(&mut k);
    interiors::build(&mut k);
    edges::build(&mut k);
    services(&mut k);
    let Kit { b, art } = k;
    let mut world = b.finish();
    world.build_index();
    let spawns: Vec<SpawnPoint> = yard.spawns;
    (Level { name: super::MAP_ID.into(), world, ziplines: vec![], spawns, kill_y: KILL_Z, doors: vec![] }, art)
}
