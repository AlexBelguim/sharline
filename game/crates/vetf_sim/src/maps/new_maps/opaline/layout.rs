//! OPALINE's layout and collision (MAP.md sections 4-6): the MS *Opaline*, 264 m long, grounded on a reef and listing to
//! starboard. The sim keeps the ship level; the list tilts the world around it ([`super::ship`], BUILD_NOTES.md).
//!
//! Ship frame: x east (stern 40, bow 304), y north (centreline 60; starboard = south = y 42, port = north = y 78), z up;
//! z 0 is sea level on the centreline at the raid's start. Bevy = (x, z, -y), as every map.
//!
//! **How the ship is built.** The hull and superstructure are horizontal *bands* (a deck's rooms, or the slab between
//! two decks). Each band is solid mass cut by its *spaces* (rooms, corridors, voids that run through several bands) and
//! its *openings* (doors and windows, with a lintel and a sill left above and below). What is left of the mass is the
//! walls, the hull plating and the sealed parts of the ship (the tanks, the locked cabins, the sealed decks L6-L7), so
//! a wall is exactly where two spaces do not meet. Stair towers, rails, flights, furniture and the open decks' kit are
//! added as their own brushes. Every visible brush carries a [`Role`] and every space a [`Zone`], so the art kit
//! (`val_etf::new_maps::opaline`) models each piece in exactly its box and paints each wall face for the room it faces.
//!
//! **The first pass** builds the playable core well: the hull and the promenades end to end, the Grand Lobby and the
//! atrium with its glass lifts and rings L2-L9, the tender pontoon and the port landings, the Arcade, the casino, the
//! theatre (stalls, circle, stage, trap room, fly tower), the dining room, the cabin deck's corridors, balconies and a
//! few open cabins, the crew spine and engine room B with the ECR, the bridge with its wings and outside stairs, the
//! helipad, the forecastle, the stern terraces, and the pool deck (pools, the Opal Dome, the slide tower, the funnel
//! uplink, the Lido and the forward sun deck). BUILD_NOTES.md lists what is left for later.

use super::super::super::{Builder, Dir, FloorPlan, Opening, Rect, WallDef, design, design_yaw};
use super::movers;
use crate::build_mode::{BlockoutPiece, BlockoutShape};
use crate::level::{Level, SpawnPoint, Team, Zipline};
use crate::movement::collision::{Brush, BrushKind, Look as L, Plane};
use glam::Vec3;

// ------------------------------------------------------------------------------------------------ the frame

/// The hull's ends and sides.
pub const X_AFT: f32 = 40.0;
pub const X_FWD: f32 = 304.0;
/// Where the bow starts to narrow.
pub const X_TAPER: f32 = 262.0;
pub const Y_S: f32 = 42.0;
pub const Y_N: f32 = 78.0;
pub const CL: f32 = 60.0;
pub const HULL_T: f32 = 0.4;
/// A deck slab's thickness (its top is the deck's floor).
pub const SLAB: f32 = 0.4;

pub const Z_KEEL: f32 = -9.0;
pub const Z_L0: f32 = -7.0;
pub const Z_L1: f32 = -3.5;
/// The top of the crew decks' rooms; from here to L2 is the tanks and the crew cabins (solid).
pub const Z_TANK: f32 = -0.4;
pub const Z_L2: f32 = 2.4;
pub const Z_L3: f32 = 6.0;
pub const Z_L4: f32 = 9.5;
pub const Z_L5: f32 = 13.0;
pub const Z_L6: f32 = 16.2;
pub const Z_L7: f32 = 19.4;
pub const Z_L8: f32 = 22.6;
pub const Z_L9: f32 = 26.0;
pub const Z_L10: f32 = 29.5;
/// The stage's floor (theatre) and the backstage, a metre above the lobby deck.
pub const Z_STAGE: f32 = 3.4;
/// The helipad's top (on L5's level) and the funnel uplink's.
pub const Z_PAD: f32 = 13.0;
pub const Z_UPLINK: f32 = 37.0;
pub const Z_SLIDE_TOP: f32 = 38.0;

/// The play bounds (the sea band round the hull) and the clip ceiling.
pub const BOUNDS: (f32, f32, f32, f32) = (28.0, 30.0, 316.0, 90.0);
pub const CEILING: f32 = 48.0;
pub const KILL_Y: f32 = -14.0;
/// Rails on every open edge.
pub const RAIL_H: f32 = 1.1;
pub const RAIL_T: f32 = 0.15;
pub const PARAPET_T: f32 = 0.3;
pub const DOOR_H: f32 = 2.3;
const WALL_T: f32 = 0.25;

/// The stair towers (MAP.md 5): west edge, the floors they serve (bottom to top), and their doors at each floor.
const TOWER_Y: (f32, f32) = (61.0, 70.0);
const TOWER_W: f32 = 6.0;

/// The atrium: the block round it (from L3 up) and its void (L3 up; the whole block is the lobby on L2).
pub const ATRIUM_X: (f32, f32) = (137.2, 176.8);
pub const VOID: (f32, f32, f32, f32) = (141.0, 50.0, 174.0, 70.0);
/// The Opal Dome's pavilion on L9 and its opening over the void.
pub const DOME: (f32, f32, f32, f32) = (143.0, 47.0, 172.0, 73.0);
pub const DOME_HOLE: (f32, f32, f32, f32) = (146.0, 50.0, 169.0, 70.0);
/// The lifts' x (the cars stand on the void's north and south edges).
pub const LIFT_XS: [f32; 2] = [151.0, 164.0];
pub const LIFT_CAR: f32 = 2.6;
/// The theatre's stage lift (in the stage's floor over the trap room) and its stage.
pub const STAGE_LIFT: (f32, f32, f32, f32) = (238.0, 59.0, 244.0, 65.0);
pub const STAGE: (f32, f32, f32, f32) = (236.0, 46.2, 247.8, 73.8);
/// The fly flats' x and their span (y).
pub const FLATS_X: [f32; 4] = [236.6, 237.4, 244.6, 245.4];
pub const FLAT_Y: (f32, f32) = (53.0, 67.0);
pub const FLAT_H: f32 = 7.0;
/// The helipad: its centre and radius; the safety net under its rim.
pub const PAD_C: (f32, f32) = (282.0, 60.0);
pub const PAD_R: f32 = 11.0;
pub const NET_R: f32 = 12.6;
/// Lifeboat davits (both sides): the boats hang outboard of the promenade rail.
pub const BOAT_LEN: f32 = 8.5;
pub const BOAT_Z: (f32, f32) = (6.6, 9.4);
/// The terraces at the stern step back 3 m a deck (L3 to L9).
pub const TERRACE_X: [f32; 7] = [40.0, 43.0, 46.0, 49.0, 52.0, 55.0, 58.0];
/// The pools on L9 (trenches) and how deep.
pub const LAGOON_POOL: (f32, f32, f32, f32) = (127.0, 52.0, 137.0, 64.0);
pub const MAIN_POOL: (f32, f32, f32, f32) = (184.0, 45.0, 203.0, 56.0);
pub const POOL_DEPTH: f32 = 1.4;
/// The slide tower (its body) and the funnel's casing.
pub const SLIDE_TOWER: (f32, f32, f32, f32) = (112.0, 56.0, 124.0, 64.0);
pub const FUNNEL: (f32, f32, f32, f32) = (84.0, 53.0, 101.0, 67.0);
pub const FUNNEL_TOP: f32 = 44.0;
pub const UPLINK: (f32, f32, f32, f32) = (101.0, 56.0, 107.0, 64.0);
/// The Lido and the forward sun deck on its roof.
pub const LIDO: (f32, f32, f32, f32) = (222.0, 44.0, 256.0, 76.0);
pub const SUN_DECK: (f32, f32, f32, f32) = (222.0, 42.3, 256.0, 76.0);
/// The starboard tender pontoon.
pub const PONTOON: (f32, f32, f32, f32) = (148.0, 35.0, 160.0, 42.0);
/// The port boarding ladder's foot, below the swim floor however far the list goes.
pub const LADDER_FOOT: f32 = -4.5;
/// The forward sun deck's zipline mast.
pub const MAST: (f32, f32, f32, f32) = (235.6, 66.6, 236.4, 67.4);

/// The hull's half-width at `x` (the bow narrows from [`X_TAPER`] to the stem).
pub fn hull_half(x: f32) -> f32 {
    if x <= X_TAPER {
        return 18.0;
    }
    let t = ((x - X_TAPER) / (X_FWD - X_TAPER)).clamp(0.0, 1.0);
    18.0 * (1.0 - t * t).max(0.0).powf(0.6)
}

/// The bow's steps (3 m long; each as wide as the hull at its aft end, so the curved hull lies inside it).
const BOW_STEP: f32 = 3.0;

fn hull_outline(x0: f32) -> Vec<Rect> {
    let mut v = vec![Rect::new(x0, Y_S, X_TAPER, Y_N)];
    let mut x = X_TAPER;
    while x < X_FWD - 1e-3 {
        let x1 = (x + BOW_STEP).min(X_FWD);
        let hw = hull_half(x);
        v.push(Rect::new(x, CL - hw, x1, CL + hw));
        x = x1;
    }
    v
}

// ------------------------------------------------------------------------------------------------ what the art draws

/// What a room is, for the art (its wall, floor and ceiling paint, its light).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Zone {
    Crew,
    Engine,
    Ecr,
    Office,
    Stores,
    Citadel,
    TrapRoom,
    Lobby,
    Medical,
    Gallery,
    Theatre,
    Backstage,
    Dining,
    Arcade,
    Casino,
    CardRoom,
    Corridor,
    Cabin,
    Suite,
    Bridge,
    Officers,
    Stair,
    Funnel,
    Lido,
}

/// What a drawn brush is, for the art kit, which draws each piece in its collision box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// The keel band: the bottom of the hull.
    Keel,
    /// What is left of a band once its rooms are cut out: walls, hull plating, sealed parts.
    Mass,
    /// A deck slab (its top is a floor, its underside a ceiling).
    Slab,
    /// A stair tower's walls, its landings and its flights (sloped slabs).
    TowerWall,
    Landing,
    Flight,
    /// A solid stair or ramp to the floor (the grand stair, the stage ramps, outdoor steps).
    Steps,
    Rail,
    Parapet,
    /// Glass that stops players, not bullets (the sea bays, the Opal Dome).
    GlassWall,
    DomeRoof,
    Catwalk,
    Genset,
    Switchboard,
    /// The theatre's raked stalls and the cross aisle behind them.
    Stalls,
    Stage,
    Proscenium,
    Circle,
    /// The lobby's purser's desk, shop and buffet counters, bars.
    Counter,
    SlotRow,
    CardTable,
    Console,
    Bed,
    Planter,
    Lifeboat,
    Davit,
    WinchHouse,
    Pontoon,
    Bollard,
    Windlass,
    Helipad,
    Net,
    Strut,
    Receiver,
    PadLocker,
    PoolBasin,
    SlideTower,
    FunnelCasing,
    Uplink,
    Mast,
    VaultDoor,
    Table,
    Shelf,
    /// A piece of the fill (`opaline.ron` `fill`, the builder's blockout format): cover and furniture.
    Fill,
}

/// One drawn brush: its role, look and Bevy-space box (a ramp rises toward `ramp`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub role: Role,
    pub look: L,
    pub min: Vec3,
    pub max: Vec3,
    pub ramp: Option<Vec3>,
    /// A fill piece: its index in [`OpalineArt::fill`].
    pub fill: Option<u16>,
}

/// What fills a hole in a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningKind {
    Door,
    /// A double-width opening (no leaf drawn).
    Arch,
    Window,
    /// A watertight door on the spine (held open for now).
    Watertight,
    /// The tender shell doors in the hull.
    ShellDoor,
}

/// A hole in a wall (Bevy-space box through the wall), for its frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtOpening {
    pub kind: OpeningKind,
    pub min: Vec3,
    pub max: Vec3,
}

/// A room (Bevy-space box): the art paints the wall faces that face into it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub zone: Zone,
    pub min: Vec3,
    pub max: Vec3,
}

/// The art's view of the map.
#[derive(Debug, Clone, Default)]
pub struct OpalineArt {
    pub pieces: Vec<Piece>,
    pub openings: Vec<ArtOpening>,
    pub rooms: Vec<Room>,
    /// The fill pieces (`opaline.ron` `fill`), as written.
    pub fill: Vec<BlockoutPiece>,
}

/// The builder plus the art's record of what each new brush is.
pub(super) struct Kit {
    pub b: Builder,
    pub art: OpalineArt,
}

impl Kit {
    fn with(&mut self, role: Role, f: impl FnOnce(&mut Builder)) {
        let from = self.b.world.brushes.len();
        f(&mut self.b);
        for br in &self.b.world.brushes[from..] {
            if br.kind != BrushKind::PlayerClip || br.look != L::Invisible {
                self.art.pieces.push(Piece { role, look: br.look, min: br.min, max: br.max, ramp: br.ramp, fill: None });
            }
        }
    }

    fn solid(&mut self, role: Role, r: Rect, z0: f32, z1: f32, look: L) {
        self.with(role, |b| b.solid(r, z0, z1, look));
    }

    /// Glass that stops players but not bullets or sight (drawn as glass).
    fn glass(&mut self, r: Rect, z0: f32, z1: f32) {
        self.with(Role::GlassWall, |b| b.add(r, z0, z1, BrushKind::PlayerClip, L::Glass));
    }

    fn ramp(&mut self, role: Role, r: Rect, z0: f32, z1: f32, rise: Dir, look: L) {
        self.with(role, |b| b.ramp(r, z0, z1, rise, BrushKind::Solid, look));
    }

    /// A sloped slab from `z0` to `z1` over `r` rising toward `rise`, `SLAB` thick under its slope (head room
    /// under it). From Harbour Yard's `stair_slab`, with a base height.
    fn flight(&mut self, role: Role, r: Rect, z0: f32, z1: f32, rise: Dir) {
        self.with(role, |b| {
            let (min, max) = r.bevy_box(z0, z1);
            let mut br = Brush::ramp(min, max, rise.bevy(), BrushKind::Solid).with_look(L::Metal);
            let slope = *br.planes.last().expect("a ramp has its slope plane");
            br.planes.push(Plane { normal: -slope.normal, dist: -(slope.dist - SLAB * slope.normal.y) });
            b.world.push(br);
        });
    }

    fn rail(&mut self, r: Rect, z: f32) {
        self.solid(Role::Rail, r, z, z + RAIL_H, L::Metal);
    }

    fn parapet(&mut self, r: Rect, z: f32) {
        self.solid(Role::Parapet, r, z, z + RAIL_H, L::Wall);
    }

    fn room(&mut self, zone: Zone, r: Rect, z0: f32, z1: f32) {
        let (min, max) = r.bevy_box(z0, z1);
        self.art.rooms.push(Room { zone, min, max });
    }

    fn opening(&mut self, kind: OpeningKind, r: Rect, z0: f32, z1: f32) {
        let (min, max) = r.bevy_box(z0, z1);
        self.art.openings.push(ArtOpening { kind, min, max });
    }
}

// ------------------------------------------------------------------------------------------------ bands

/// A door or window cut through a band's mass: its footprint across the wall, sill and head above the band's floor.
#[derive(Debug, Clone, Copy)]
struct Op {
    r: Rect,
    sill: f32,
    head: f32,
    kind: OpeningKind,
}

const fn door(x0: f32, y0: f32, x1: f32, y1: f32) -> Op {
    Op { r: Rect::new(x0, y0, x1, y1), sill: 0.0, head: DOOR_H, kind: OpeningKind::Door }
}

const fn arch(x0: f32, y0: f32, x1: f32, y1: f32, head: f32) -> Op {
    Op { r: Rect::new(x0, y0, x1, y1), sill: 0.0, head, kind: OpeningKind::Arch }
}

const fn window(x0: f32, y0: f32, x1: f32, y1: f32, sill: f32, head: f32) -> Op {
    Op { r: Rect::new(x0, y0, x1, y1), sill, head, kind: OpeningKind::Window }
}

/// One horizontal band of the ship: its outline (solid), the spaces cut from it, the openings through its walls.
struct Band {
    z0: f32,
    z1: f32,
    outline: Vec<Rect>,
    spaces: Vec<(Rect, Option<Zone>)>,
    ops: Vec<Op>,
    role: Role,
    look: L,
}

impl Band {
    fn new(z0: f32, z1: f32, outline: Vec<Rect>) -> Self {
        Self { z0, z1, outline, spaces: vec![], ops: vec![], role: Role::Mass, look: L::Wall }
    }

    fn slab(top: f32, outline: Vec<Rect>) -> Self {
        Self { z0: top - SLAB, z1: top, outline, spaces: vec![], ops: vec![], role: Role::Slab, look: L::Floor }
    }

    fn space(&mut self, zone: Zone, r: Rect) -> &mut Self {
        self.spaces.push((r, Some(zone)));
        self
    }

    fn hole(&mut self, r: Rect) -> &mut Self {
        self.spaces.push((r, None));
        self
    }

    fn op(&mut self, o: Op) -> &mut Self {
        self.ops.push(o);
        self
    }
}

fn cut(k: &mut Kit, band: &Band) {
    let mut mass: Vec<Rect> = band.outline.clone();
    let holes = band.spaces.iter().map(|s| s.0).chain(band.ops.iter().map(|o| o.r));
    for h in holes {
        mass = mass.iter().flat_map(|m| m.subtract(&h)).collect();
    }
    for m in mass {
        k.solid(band.role, m, band.z0, band.z1, band.look);
    }
    for &(r, zone) in &band.spaces {
        if let Some(z) = zone {
            k.room(z, r, band.z0, band.z1);
        }
    }
    // each opening leaves a sill and a lintel where it crosses mass (not where it runs into a space)
    for o in &band.ops {
        let mut parts: Vec<Rect> = vec![];
        for out in &band.outline {
            if let Some(r) = intersect(&o.r, out) {
                parts.push(r);
            }
        }
        for (s, _) in &band.spaces {
            parts = parts.iter().flat_map(|p| p.subtract(s)).collect();
        }
        if parts.is_empty() {
            continue;
        }
        let (z_sill, z_head) = (band.z0 + o.sill, (band.z0 + o.head).min(band.z1));
        for p in &parts {
            k.solid(band.role, *p, band.z0, z_sill, band.look);
            k.solid(band.role, *p, z_head, band.z1, band.look);
        }
        let bound = parts
            .iter()
            .skip(1)
            .fold(parts[0], |a, b| Rect::new(a.x0.min(b.x0), a.y0.min(b.y0), a.x1.max(b.x1), a.y1.max(b.y1)));
        k.opening(o.kind, bound, z_sill, z_head);
    }
}

fn intersect(a: &Rect, b: &Rect) -> Option<Rect> {
    let r = Rect::new(a.x0.max(b.x0), a.y0.max(b.y0), a.x1.min(b.x1), a.y1.min(b.y1));
    (!r.is_empty()).then_some(r)
}

// ------------------------------------------------------------------------------------------------ stair towers

/// Which wall of a stair tower a door is in (at its south landing, where every floor arrives).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    S,
    W,
    E,
}

struct Tower {
    x0: f32,
    /// The floors it serves, bottom to top (the landings between are half way up).
    levels: &'static [f32],
    /// Doors: (floor height, wall).
    doors: &'static [(f32, Side)],
    /// Its top floor is an open deck: a housing with a roof stands on it.
    housing: bool,
}

const TOWERS: [Tower; 5] = [
    // A: the stern stair, through the dining room's middle, L3-L9
    Tower {
        x0: 66.0,
        levels: &[Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9],
        doors: &[(Z_L3, Side::S), (Z_L3, Side::W), (Z_L5, Side::S), (Z_L5, Side::W), (Z_L9, Side::S), (Z_L9, Side::W)],
        housing: true,
    },
    // B: the engine room's stair, the only one down to L0
    Tower {
        x0: 106.0,
        levels: &[Z_L0, Z_L1, Z_L2, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9],
        doors: &[
            (Z_L0, Side::S),
            (Z_L1, Side::S),
            (Z_L2, Side::E),
            (Z_L3, Side::S),
            (Z_L3, Side::W),
            (Z_L4, Side::S),
            (Z_L5, Side::S),
            (Z_L5, Side::W),
            (Z_L9, Side::S),
            (Z_L9, Side::W),
        ],
        housing: true,
    },
    // D: beside the atrium's forward end, L1-L9
    Tower {
        x0: 177.0,
        levels: &[Z_L1, Z_L2, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9],
        doors: &[
            (Z_L1, Side::S),
            (Z_L2, Side::W),
            (Z_L2, Side::S),
            (Z_L3, Side::W),
            (Z_L3, Side::S),
            (Z_L4, Side::W),
            (Z_L4, Side::S),
            (Z_L5, Side::W),
            (Z_L6, Side::W),
            (Z_L7, Side::W),
            (Z_L8, Side::W),
            (Z_L8, Side::S),
            (Z_L9, Side::S),
            (Z_L9, Side::W),
        ],
        housing: true,
    },
    // E: between the casino and the theatre, L1-L9
    Tower {
        x0: 204.0,
        levels: &[Z_L1, Z_L2, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9],
        doors: &[
            (Z_L1, Side::S),
            (Z_L2, Side::S),
            (Z_L3, Side::S),
            (Z_L4, Side::S),
            (Z_L5, Side::S),
            (Z_L5, Side::W),
            (Z_L8, Side::S),
            (Z_L9, Side::S),
            (Z_L9, Side::E),
        ],
        housing: true,
    },
    // F: the crew stair forward: backstage, the forecastle, the cabin deck by the helipad, the bridge
    Tower {
        x0: 249.0,
        levels: &[Z_L1, Z_STAGE, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8],
        doors: &[
            (Z_L1, Side::S),
            (Z_STAGE, Side::S),
            (Z_STAGE, Side::W),
            (Z_L3, Side::E),
            (Z_L5, Side::S),
            (Z_L5, Side::W),
            (Z_L8, Side::S),
        ],
        housing: false,
    },
];

/// A tower's footprint.
fn tower_rect(t: &Tower) -> Rect {
    Rect::new(t.x0, TOWER_Y.0, t.x0 + TOWER_W, TOWER_Y.1)
}

/// Where a tower's inside parts are (local y): the south landing, the flights, the north landing.
const T_SOUTH: (f32, f32) = (61.25, 63.0);
const T_FLIGHT: (f32, f32) = (63.0, 67.5);
const T_NORTH: (f32, f32) = (67.5, 69.75);
const T_HOUSING_H: f32 = 3.0;

/// The door rect through a tower's wall on `side`, reaching `reach` m beyond it (through any mass outside).
fn tower_door(t: &Tower, side: Side, reach: f32) -> Rect {
    let r = tower_rect(t);
    match side {
        Side::S => Rect::new(r.x0 + 1.5, r.y0 - reach, r.x0 + 4.5, r.y0 + WALL_T),
        Side::W => Rect::new(r.x0 - reach, T_SOUTH.0, r.x0 + WALL_T, T_SOUTH.1),
        Side::E => Rect::new(r.x1 - WALL_T, T_SOUTH.0, r.x1 + reach, T_SOUTH.1),
    }
}

/// Adds the tower's doors on `band` (the part through the mass outside the tower), for floors in the band.
fn tower_ops(band: &mut Band) {
    for t in &TOWERS {
        for &(z, side) in t.doors {
            if z >= band.z0 - 1e-3 && z < band.z1 - 0.5 {
                let full = tower_door(t, side, 1.2);
                let r = tower_rect(t);
                // only the part outside the tower's footprint (its own wall has its own opening)
                for part in full.subtract(&r) {
                    band.ops.push(Op {
                        r: part,
                        sill: z - band.z0,
                        head: z - band.z0 + DOOR_H,
                        kind: OpeningKind::Door,
                    });
                }
            }
        }
    }
}

/// Every tower's footprint is cut from bands and slabs between its bottom floor and its top (plus its head room).
fn tower_holes(band: &mut Band) {
    for t in &TOWERS {
        let bottom = t.levels[0];
        let top = *t.levels.last().unwrap();
        if band.z0 >= bottom - 1e-3 && band.z0 < top + 2.5 {
            band.hole(tower_rect(t));
        }
    }
}

/// A wall with openings that may stand one above another (a stair tower's door on every floor). `Builder::wall`
/// (maps/mod.rs, which this follows) fills the wall above its first opening at a given spot, so this cuts the wall
/// into strips at every opening's edge and fills each strip's heights round the openings in it.
fn stacked_wall(b: &mut Builder, w: &WallDef, openings: &[Opening]) {
    let (a0, a1) = (w.a0 - w.t / 2.0, w.a1 + w.t / 2.0);
    let holes: Vec<Opening> = openings
        .iter()
        .filter(|o| o.line.same(w.line) && o.a0 < a1 && o.a1 > a0 && o.z0 < w.z1 && o.z1 > w.z0)
        .map(|o| Opening { line: o.line, a0: o.a0.max(a0), a1: o.a1.min(a1), z0: o.z0.max(w.z0), z1: o.z1.min(w.z1) })
        .collect();
    let mut cuts: Vec<f32> = vec![a0, a1];
    for h in &holes {
        cuts.push(h.a0);
        cuts.push(h.a1);
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|p, q| (*p - *q).abs() < 1e-4);
    for s in cuts.windows(2) {
        let (s0, s1) = (s[0], s[1]);
        let mid = (s0 + s1) / 2.0;
        let mut gaps: Vec<(f32, f32)> =
            holes.iter().filter(|h| h.a0 < mid && h.a1 > mid).map(|h| (h.z0, h.z1)).collect();
        gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut z = w.z0;
        for (g0, g1) in gaps {
            if g0 > z + 1e-4 {
                b.solid(w.line.rect(s0, s1, w.t), z, g0, w.look);
            }
            z = z.max(g1);
        }
        if w.z1 > z + 1e-4 {
            b.solid(w.line.rect(s0, s1, w.t), z, w.z1, w.look);
        }
    }
}

fn towers(k: &mut Kit) {
    for t in &TOWERS {
        let r = tower_rect(t);
        let bottom = t.levels[0];
        let top = *t.levels.last().unwrap();
        let wall_top = top + if t.housing { T_HOUSING_H } else { 0.0 };
        // the walls, with a door at each listed floor
        let mut openings = vec![];
        for &(z, side) in t.doors {
            let d = tower_door(t, side, 0.0);
            let o = match side {
                Side::S => Opening::y(r.y0 + WALL_T / 2.0, d.x0, d.x1, z, z + DOOR_H),
                Side::W => Opening::x(r.x0 + WALL_T / 2.0, d.y0, d.y1, z, z + DOOR_H),
                Side::E => Opening::x(r.x1 - WALL_T / 2.0, d.y0, d.y1, z, z + DOOR_H),
            };
            openings.push(o);
            k.opening(OpeningKind::Door, d, z, z + DOOR_H);
        }
        let h = WALL_T / 2.0;
        let walls = [
            WallDef::seg(r.x0 + h, r.y0 + h, r.x1 - h, r.y0 + h, bottom, wall_top, WALL_T),
            WallDef::seg(r.x0 + h, r.y1 - h, r.x1 - h, r.y1 - h, bottom, wall_top, WALL_T),
            // the side walls run between the end walls (no overlap at the corners: the art sees no doubled faces)
            WallDef::seg(r.x0 + h, r.y0 + WALL_T + h, r.x0 + h, r.y1 - WALL_T - h, bottom, wall_top, WALL_T),
            WallDef::seg(r.x1 - h, r.y0 + WALL_T + h, r.x1 - h, r.y1 - WALL_T - h, bottom, wall_top, WALL_T),
        ];
        for w in walls {
            k.with(Role::TowerWall, |b| stacked_wall(b, &w, &openings));
        }
        if t.housing {
            k.solid(Role::Slab, r.grow(0.2), wall_top, wall_top + 0.3, L::Roof);
        }
        let (xi0, xi1) = (r.x0 + WALL_T, r.x1 - WALL_T);
        let mid = r.x0 + TOWER_W / 2.0;
        let (west, east) = ((xi0, mid - 0.15), (mid + 0.15, xi1));
        // the wall between the lanes, up to the top floor
        k.solid(Role::TowerWall, Rect::new(mid - 0.15, T_FLIGHT.0, mid + 0.15, T_FLIGHT.1), bottom, top, L::Wall);
        for (i, w) in t.levels.windows(2).enumerate() {
            let (z0, z1) = (w[0], w[1]);
            let zm = (z0 + z1) / 2.0;
            let _ = i;
            k.flight(Role::Flight, Rect::new(west.0, T_FLIGHT.0, west.1, T_FLIGHT.1), z0, zm, Dir::North);
            k.solid(Role::Landing, Rect::new(xi0, T_NORTH.0, xi1, T_NORTH.1), zm - SLAB, zm, L::Floor);
            k.flight(Role::Flight, Rect::new(east.0, T_FLIGHT.0, east.1, T_FLIGHT.1), zm, z1, Dir::South);
            k.solid(Role::Landing, Rect::new(xi0, T_SOUTH.0, xi1, T_SOUTH.1), z1 - SLAB, z1, L::Floor);
        }
        // the top floor's well: a rail along the open lane
        k.rail(Rect::new(west.0, T_FLIGHT.0, west.1, T_FLIGHT.0 + RAIL_T), top);
        k.room(Zone::Stair, Rect::new(xi0, r.y0 + WALL_T, xi1, r.y1 - WALL_T), bottom, wall_top);
    }
}

// ------------------------------------------------------------------------------------------------ the decks

/// The keel and the lower hull's bands (L0, L1 and the tanks).
fn lower_hull(k: &mut Kit) {
    cut(k, &Band { role: Role::Keel, look: L::Metal, ..Band::new(Z_KEEL, Z_L0, hull_outline(X_AFT)) });

    // engine room B: L0 to the tanks, with its catwalk at L1
    let engine = Rect::new(104.2, 42.4, 125.8, 77.6);
    let mut l0 = Band::new(Z_L0, Z_L1 - SLAB, hull_outline(X_AFT));
    l0.space(Zone::Engine, engine);
    tower_holes(&mut l0);
    tower_ops(&mut l0);
    cut(k, &l0);

    let mut s = Band::slab(Z_L1, hull_outline(X_AFT));
    s.hole(engine);
    tower_holes(&mut s);
    cut(k, &s);

    let mut l1 = Band::new(Z_L1, Z_TANK, hull_outline(X_AFT));
    l1.space(Zone::Engine, engine)
        // the spine, jogging 1.5 m at each watertight door (no line longer than one compartment)
        .space(Zone::Crew, Rect::new(126.2, 55.0, 139.7, 59.0))
        .space(Zone::Crew, Rect::new(140.3, 53.5, 175.7, 57.5))
        .space(Zone::Crew, Rect::new(176.3, 55.0, 209.7, 59.0))
        .space(Zone::Crew, Rect::new(210.3, 53.5, 247.7, 57.5))
        .space(Zone::Crew, Rect::new(248.3, 55.0, 255.7, 59.0))
        // the passages to the towers' south doors
        .space(Zone::Crew, Rect::new(178.0, 59.0, 182.0, 61.0))
        .space(Zone::Crew, Rect::new(205.0, 59.0, 209.0, 61.0))
        .space(Zone::Crew, Rect::new(250.0, 59.0, 254.0, 61.0))
        // the ECR (the power switch) overlooking engine room B, the chief engineer's office
        .space(Zone::Ecr, Rect::new(126.2, 59.2, 139.8, 75.6))
        .space(Zone::Office, Rect::new(126.2, 44.4, 137.8, 54.8))
        // compartment C4: the crew bar and the provisions
        .space(Zone::Crew, Rect::new(140.3, 57.7, 175.7, 75.0))
        .space(Zone::Stores, Rect::new(140.3, 44.4, 175.7, 53.3))
        // C3: stores and the Citadel (locked)
        .space(Zone::Stores, Rect::new(176.3, 44.4, 209.7, 54.8))
        .space(Zone::Citadel, Rect::new(185.0, 61.2, 201.0, 74.0))
        // C2: the cold stores, the crew mess, the stage stair up to the trap room
        .space(Zone::Stores, Rect::new(210.3, 44.4, 247.7, 53.3))
        .space(Zone::Crew, Rect::new(210.3, 57.7, 223.8, 75.0))
        .space(Zone::Crew, Rect::new(224.0, 57.5, 235.8, 60.2));
    for x in [140.0, 176.0, 210.0, 248.0] {
        l1.op(Op { r: Rect::new(x - 0.3, 55.25, x + 0.3, 57.25), sill: 0.0, head: 2.2, kind: OpeningKind::Watertight });
    }
    l1.op(arch(125.8, 55.25, 126.2, 58.75, 2.4))
        .op(window(125.8, 63.0, 126.2, 74.0, 1.0, 2.5))
        .op(door(130.0, 58.9, 132.5, 59.3))
        .op(door(128.0, 54.7, 130.0, 55.1))
        .op(door(150.0, 57.4, 152.0, 57.8))
        .op(door(166.0, 57.4, 168.0, 57.8))
        .op(door(157.0, 53.2, 159.0, 53.6))
        .op(door(190.0, 54.7, 192.0, 55.1))
        .op(door(220.0, 53.2, 222.0, 53.6))
        .op(door(215.0, 57.4, 217.0, 57.8))
        .op(Op { r: Rect::new(192.0, 58.9, 194.0, 61.3), sill: 0.0, head: 2.4, kind: OpeningKind::Door });
    // the stage lift's pit under the trap room (its platform sits flush with the trap room's floor at its lowest)
    let sl = Rect::new(STAGE_LIFT.0, STAGE_LIFT.1, STAGE_LIFT.2, STAGE_LIFT.3);
    l1.hole(sl);
    k.solid(Role::Mass, sl, Z_L1, Z_TANK - movers::STAGE_SLAB, L::Wall);
    tower_holes(&mut l1);
    tower_ops(&mut l1);
    cut(k, &l1);
    // the Citadel's vault door stays shut (the Master Key or the Citadel Key opens it: later)
    k.solid(Role::VaultDoor, Rect::new(192.0, 59.05, 194.0, 59.25), Z_L1, Z_L1 + 2.4, L::Metal);

    // the stage stair up to the trap room, and the tanks band (the trap room under the stage is cut into it)
    k.ramp(Role::Steps, Rect::new(226.0, 57.7, 236.0, 60.0), Z_L1, Z_TANK, Dir::East, L::Metal);
    let mut tank = Band::new(Z_TANK, Z_L2, hull_outline(X_AFT));
    tank.space(Zone::Crew, Rect::new(229.0, 57.7, 236.2, 60.2))
        .space(Zone::TrapRoom, Rect::new(236.2, 57.7, 245.8, 66.0));
    // the glass lifts' pits in the lobby floor (each car's floor plate sits flush at L2)
    let d = super::data::OpalineData::get();
    for c in &d.lifts.cars {
        let (a, b, cx, cy) = movers::car_rect(c.x, c.north);
        tank.hole(Rect::new(a, b, cx, cy));
        k.solid(Role::Slab, Rect::new(a, b, cx, cy), Z_TANK, Z_L2 - movers::CAR_FLOOR, L::Floor);
    }
    tower_holes(&mut tank);
    tower_ops(&mut tank);
    cut(k, &tank);

    // engine room B: the catwalk (the spine crossing it at L1), its branch to stair B, the gensets
    k.solid(Role::Catwalk, Rect::new(104.2, 55.0, 125.8, 59.0), Z_L1 - SLAB, Z_L1, L::Metal);
    k.solid(Role::Catwalk, Rect::new(107.0, 59.0, 111.0, 61.0), Z_L1 - SLAB, Z_L1, L::Metal);
    k.rail(Rect::new(104.2, 55.0, 125.8, 55.0 + RAIL_T), Z_L1);
    k.rail(Rect::new(104.2, 59.0 - RAIL_T, 107.0, 59.0), Z_L1);
    k.rail(Rect::new(111.0, 59.0 - RAIL_T, 125.8, 59.0), Z_L1);
    k.rail(Rect::new(107.0, 59.0, 107.0 + RAIL_T, 61.0), Z_L1);
    k.rail(Rect::new(111.0 - RAIL_T, 59.0, 111.0, 61.0), Z_L1);
    for r in [Rect::new(113.0, 44.5, 124.0, 51.0), Rect::new(113.0, 69.0, 124.0, 76.0)] {
        k.solid(Role::Genset, r, Z_L0, Z_L0 + 6.0, L::Metal);
    }
    // the ECR's switchboard (the power switch) and its consoles
    k.solid(Role::Switchboard, Rect::new(128.0, 74.6, 138.0, 75.6), Z_L1, Z_L1 + 2.2, L::Metal);
    k.solid(Role::Console, Rect::new(130.0, 66.0, 136.0, 67.2), Z_L1, Z_L1 + 1.1, L::Metal);
    k.solid(Role::Console, Rect::new(126.4, 63.0, 127.4, 74.0), Z_L1, Z_L1 + 0.9, L::Metal);
    // stores' shelving and the crew bar's counter
    for x in [143.0, 151.0, 162.0, 170.0] {
        k.solid(Role::Shelf, Rect::new(x, 45.0, x + 4.0, 46.0), Z_L1, Z_L1 + 2.0, L::Prop);
    }
    k.solid(Role::Counter, Rect::new(146.0, 70.0, 156.0, 71.0), Z_L1, Z_L1 + 1.1, L::Prop);
    for x in [213.0, 221.0, 229.0, 237.0] {
        k.solid(Role::Shelf, Rect::new(x, 49.0, x + 5.0, 50.0), Z_L1, Z_L1 + 2.0, L::Prop);
    }
}

/// L2, the lobby deck: the Grand Lobby, the medical centre, the photo gallery, the theatre's stalls and stage.
fn lobby_deck(k: &mut Kit) {
    let mut b = Band::new(Z_L2, Z_L3 - SLAB, hull_outline(X_AFT));
    let theatre = Rect::new(210.2, 46.2, 247.8, 73.8);
    b.space(Zone::Lobby, Rect::new(ATRIUM_X.0, 42.4, ATRIUM_X.1, 77.6))
        .space(Zone::Medical, Rect::new(112.2, 46.0, 136.8, 74.0))
        .space(Zone::Lobby, Rect::new(177.2, 46.0, 182.8, 60.75))
        .space(Zone::Gallery, Rect::new(183.2, 46.0, 203.8, 74.0))
        .space(Zone::Lobby, Rect::new(204.2, 42.4, 209.8, 60.75))
        .space(Zone::Lobby, Rect::new(204.2, 70.25, 209.8, 77.6))
        .space(Zone::Lobby, Rect::new(209.8, 42.4, 235.8, 45.8))
        .space(Zone::Lobby, Rect::new(209.8, 74.2, 235.8, 77.6))
        .space(Zone::Theatre, theatre)
        .space(Zone::Backstage, Rect::new(248.2, 46.2, 255.8, 73.8));
    b.op(arch(136.7, 57.0, 137.3, 63.0, 2.8))
        .op(arch(176.7, 47.0, 177.3, 58.0, 3.0))
        .op(door(182.7, 50.0, 183.3, 54.0))
        .op(door(203.7, 50.0, 204.3, 53.0))
        .op(door(203.7, 71.0, 204.3, 74.0))
        .op(door(233.5, 45.7, 235.8, 46.3))
        .op(door(233.5, 73.7, 235.8, 74.3))
        // stage to backstage (the backstage floor is the stage's, a metre up)
        .op(Op { r: Rect::new(247.7, 48.0, 248.3, 52.0), sill: 1.0, head: 3.2, kind: OpeningKind::Door })
        .op(Op { r: Rect::new(247.7, 68.0, 248.3, 72.0), sill: 1.0, head: 3.2, kind: OpeningKind::Door });
    for y in [Y_S, Y_N - HULL_T] {
        b.op(Op { r: Rect::new(150.0, y, 158.0, y + HULL_T), sill: 0.0, head: 2.6, kind: OpeningKind::ShellDoor });
    }
    tower_holes(&mut b);
    tower_ops(&mut b);
    cut(k, &b);

    // the purser's desk and the lobby's kiosks
    k.solid(Role::Counter, Rect::new(152.0, 71.0, 164.0, 72.2), Z_L2, Z_L2 + 1.2, L::Prop);
    k.solid(Role::Counter, Rect::new(143.5, 74.0, 146.5, 75.5), Z_L2, Z_L2 + 1.2, L::Prop);
    k.solid(Role::Counter, Rect::new(168.0, 44.5, 171.0, 46.0), Z_L2, Z_L2 + 1.2, L::Prop);
    // the grand stair: the lobby floor up to the aft ring on L3, then two flights to the L4 rings
    k.ramp(Role::Steps, Rect::new(ATRIUM_X.0 + 3.8, 56.0, 147.0, 64.0), Z_L2, Z_L3, Dir::West, L::Floor);
    for (fy, ly) in [((50.0, 54.0), (50.0, 54.0)), ((66.0, 70.0), (66.0, 70.0))] {
        k.flight(Role::Flight, Rect::new(141.0, fy.0, 147.0, fy.1), Z_L3, Z_L4, Dir::East);
        k.solid(Role::Landing, Rect::new(147.0, ly.0, 149.4, ly.1), Z_L4 - SLAB, Z_L4, L::Floor);
    }
    // the medical centre's beds and the gallery's display walls
    for x in [116.0, 121.0, 126.0] {
        k.solid(Role::Bed, Rect::new(x, 70.5, x + 2.0, 73.5), Z_L2, Z_L2 + 0.7, L::Prop);
    }
    for x in [188.0, 196.0] {
        k.solid(Role::Shelf, Rect::new(x, 56.0, x + 0.4, 64.0), Z_L2, Z_L2 + 2.2, L::Wall);
    }

    // the theatre: the stalls raked up to the cross aisle at L3's level, the stage, the proscenium
    k.solid(Role::Stalls, Rect::new(210.2, 46.2, 212.0, 73.8), Z_L2, Z_L3, L::Floor);
    k.ramp(Role::Stalls, Rect::new(212.0, 46.2, 234.0, 73.8), Z_L2, Z_L3, Dir::West, L::Floor);
    let st = STAGE;
    let lift = STAGE_LIFT;
    let mut stage = FloorPlan::new(Rect::new(st.0, st.1, st.2, st.3), L::Floor);
    stage.cut(Rect::new(lift.0, lift.1, lift.2, lift.3));
    for &(r, look) in stage.pieces() {
        k.solid(Role::Stage, r, Z_L2, Z_STAGE, look);
    }
    // steps up to the stage at both front corners
    k.ramp(Role::Steps, Rect::new(232.0, 50.2, 236.0, 52.2), Z_L2, Z_STAGE, Dir::East, L::Floor);
    k.ramp(Role::Steps, Rect::new(232.0, 67.8, 236.0, 69.8), Z_L2, Z_STAGE, Dir::East, L::Floor);
    // the backstage floor, round stair F
    let mut back = FloorPlan::new(Rect::new(248.2, 46.2, 255.8, 73.8), L::Floor);
    back.cut(tower_rect(&TOWERS[4]));
    for &(r, look) in back.pieces() {
        k.solid(Role::Stage, r, Z_L2, Z_STAGE, look);
    }
    // the proscenium: sides and the head over the opening (y 50-70, up to 10.4)
    let pro = (235.6, 236.0);
    for (y0, y1) in [(46.2, 50.0), (70.0, 73.8)] {
        k.solid(Role::Proscenium, Rect::new(pro.0, y0, pro.1, y1), Z_STAGE, Z_L5 - SLAB, L::Wall);
    }
    k.solid(Role::Proscenium, Rect::new(pro.0, 50.0, pro.1, 70.0), Z_STAGE + FLAT_H, Z_L5 - SLAB, L::Wall);

    // the starboard tender pontoon and the port landings stepping down the hull to the sea
    let p = PONTOON;
    k.solid(Role::Pontoon, Rect::new(p.0, p.1, p.2, p.3), Z_L2 - 0.5, Z_L2, L::Metal);
    for x in [149.0, 159.0] {
        k.solid(Role::Bollard, Rect::new(x - 0.3, 35.5, x + 0.3, 36.1), Z_L2, Z_L2 + 0.7, L::Metal);
    }
    let land = |k: &mut Kit, r: Rect, z: f32| k.solid(Role::Pontoon, r, z - 0.3, z, L::Metal);
    land(k, Rect::new(150.0, Y_N, 158.0, 80.5), Z_L2);
    k.flight(Role::Flight, Rect::new(158.0, Y_N, 162.5, 80.0), 0.9, Z_L2, Dir::West);
    land(k, Rect::new(162.5, Y_N, 166.0, 80.5), 0.9);
    k.flight(Role::Flight, Rect::new(166.0, Y_N, 170.5, 80.0), -0.6, 0.9, Dir::West);
    land(k, Rect::new(170.5, Y_N, 174.0, 81.0), -0.6);
    // the boarding ladder from the lowest landing into the sea (overboard frames climb back here: CANON 45)
    k.flight(Role::Flight, Rect::new(171.0, 81.0, 173.5, 85.5), LADDER_FOOT, -0.6, Dir::South);
    for r in [
        Rect::new(150.0, 80.5 - RAIL_T, 158.0, 80.5),
        Rect::new(162.5, 80.5 - RAIL_T, 166.0, 80.5),
        Rect::new(173.85, Y_N, 174.0, 81.0),
    ] {
        k.rail(
            r,
            if r.x0 < 160.0 {
                Z_L2
            } else if r.x0 < 170.0 {
                0.9
            } else {
                -0.6
            },
        );
    }
}

/// L3, the promenade deck, and its slab; the lifeboats; the stern terrace and the forecastle.
fn promenade_deck(k: &mut Kit) {
    let theatre = Rect::new(210.2, 46.2, 247.8, 73.8);
    let void = Rect::new(VOID.0, VOID.1, VOID.2, VOID.3);
    let mut s = Band::slab(Z_L3, hull_outline(X_AFT));
    s.hole(void).hole(theatre);
    tower_holes(&mut s);
    cut(k, &s);

    let mut b = Band::new(Z_L3, Z_L4 - SLAB, vec![Rect::new(TERRACE_X[1], 46.0, 256.0, 74.0)]);
    b.space(Zone::Dining, Rect::new(43.2, 46.2, 99.8, 73.8))
        .space(Zone::Arcade, Rect::new(100.2, 46.2, 136.8, 73.8))
        .space(Zone::Lobby, Rect::new(ATRIUM_X.0, 46.2, ATRIUM_X.1, 73.8))
        .space(Zone::Lobby, Rect::new(177.2, 46.2, 182.8, 60.75))
        .space(Zone::Lobby, Rect::new(177.2, 70.25, 182.8, 73.8))
        .space(Zone::Casino, Rect::new(183.2, 46.2, 203.8, 73.8))
        .space(Zone::Lobby, Rect::new(204.2, 46.2, 209.8, 60.75))
        .space(Zone::Lobby, Rect::new(204.2, 70.25, 209.8, 73.8))
        .space(Zone::Theatre, theatre);
    b.op(arch(99.7, 57.0, 100.3, 60.0, 2.6))
        .op(arch(TERRACE_X[1] - 0.3, 58.0, TERRACE_X[1] + 0.3, 62.0, 2.6))
        .op(arch(136.7, 48.0, 137.3, 52.0, 2.6))
        .op(arch(136.7, 68.0, 137.3, 72.0, 2.6))
        .op(arch(136.7, 57.0, 137.3, 63.0, 2.6))
        .op(arch(176.7, 47.0, 177.3, 50.0, 2.6))
        .op(arch(176.7, 70.5, 177.3, 73.5, 2.6))
        .op(door(182.7, 48.0, 183.3, 51.0))
        .op(door(182.7, 70.5, 183.3, 73.5))
        .op(door(203.7, 50.0, 204.3, 53.0))
        .op(door(203.7, 70.5, 204.3, 73.5))
        .op(door(209.7, 50.0, 210.3, 53.0))
        .op(door(209.7, 70.5, 210.3, 73.5))
        // the sea bays: the atrium opens onto the glass lounges over the promenade
        .op(arch(ATRIUM_X.0 + 1.5, 45.9, ATRIUM_X.1 - 1.5, 46.3, 3.0))
        .op(arch(ATRIUM_X.0 + 1.5, 73.7, ATRIUM_X.1 - 1.5, 74.1, 3.0));
    for (y0, y1) in [(45.9, 46.3), (73.7, 74.1)] {
        // promenade doors: dining room, Arcade, casino
        for x in [54.0, 92.0, 104.0, 130.0, 188.0, 197.0] {
            b.op(door(x, y0, x + 2.0, y1));
        }
        // the dining room's and the Arcade's windows
        for x in [58.0, 64.0, 74.0, 80.0, 86.0, 112.0, 118.0, 124.0] {
            b.op(window(x, y0, x + 4.0, y1, 0.9, 2.6));
        }
    }
    tower_holes(&mut b);
    tower_ops(&mut b);
    cut(k, &b);
    // the sea bays' roofs over the promenade
    for (y0, y1) in [(Y_S, 46.0), (74.0, Y_N)] {
        k.solid(Role::Slab, Rect::new(ATRIUM_X.0 - 0.2, y0, ATRIUM_X.1 + 0.2, y1), Z_L4 - SLAB, Z_L4, L::Floor);
    }

    // the promenade's rails, broken by the sea bays' glass; the stern terrace's rail
    for (y0, y1) in [(Y_S, Y_S + RAIL_T), (Y_N - RAIL_T, Y_N)] {
        k.rail(Rect::new(TERRACE_X[0], y0, ATRIUM_X.0 - 0.2, y1), Z_L3);
        k.rail(Rect::new(ATRIUM_X.1 + 0.2, y0, 256.0, y1), Z_L3);
        k.solid(Role::Parapet, Rect::new(ATRIUM_X.0 - 0.2, y0, ATRIUM_X.1 + 0.2, y1), Z_L3, Z_L3 + 1.0, L::Wall);
        k.glass(Rect::new(ATRIUM_X.0 - 0.2, y0, ATRIUM_X.1 + 0.2, y1), Z_L3 + 1.0, Z_L4 - SLAB);
    }
    k.rail(Rect::new(TERRACE_X[0], Y_S + RAIL_T, TERRACE_X[0] + RAIL_T, Y_N - RAIL_T), Z_L3);

    // the lifeboats outboard of the rail, their davits and winch houses
    let d = super::data::OpalineData::get();
    for &x in &d.lifeboats.slots_x {
        for south in [true, false] {
            let f = |r: Rect| if south { r } else { Rect::new(r.x0, 2.0 * CL - r.y1, r.x1, 2.0 * CL - r.y0) };
            k.solid(
                Role::Lifeboat,
                f(Rect::new(x - BOAT_LEN / 2.0, 38.4, x + BOAT_LEN / 2.0, 41.6)),
                BOAT_Z.0,
                BOAT_Z.1,
                L::Prop,
            );
            for dx in [-BOAT_LEN / 2.0 - 0.6, BOAT_LEN / 2.0 + 0.2] {
                k.solid(Role::Davit, f(Rect::new(x + dx, 41.4, x + dx + 0.4, 41.85)), Z_L3 - 1.0, 11.4, L::Metal);
            }
            k.solid(Role::WinchHouse, f(Rect::new(x - 1.0, 42.4, x + 1.0, 43.8)), Z_L3, Z_L3 + 2.4, L::Metal);
        }
    }

    // the forecastle: the bulwark along the narrowing bow, the windlasses, the hatch stair up to the helipad
    let mut x = 256.0;
    let mut prev = hull_half(256.0);
    while x < X_FWD - 1e-3 {
        let x1 = if x < X_TAPER { X_TAPER } else { (x + BOW_STEP).min(X_FWD) };
        let hw = hull_half(x);
        for south in [true, false] {
            let f = |y0: f32, y1: f32| if south { (CL - y1, CL - y0) } else { (CL + y0, CL + y1) };
            let (a, b) = f(hw - 0.2, hw);
            k.rail(Rect::new(x, a, x1, b), Z_L3);
            if prev - hw > 0.05 {
                let (a, b) = f(hw, prev);
                k.rail(Rect::new(x - 0.2, a, x, b), Z_L3);
            }
        }
        prev = hw;
        x = x1;
    }
    for y in [52.0, 65.0] {
        k.solid(Role::Windlass, Rect::new(288.0, y, 291.5, y + 3.0), Z_L3, Z_L3 + 1.6, L::Metal);
    }
    for (x, y) in [(298.0, 56.5), (298.0, 63.0), (284.0, 47.5), (284.0, 72.0)] {
        k.solid(Role::Bollard, Rect::new(x - 0.4, y - 0.4, x + 0.4, y + 0.4), Z_L3, Z_L3 + 0.8, L::Metal);
    }
    k.ramp(Role::Steps, Rect::new(274.0, 52.0, 280.5, 54.0), Z_L3, Z_L4, Dir::East, L::Metal);
    k.solid(Role::Steps, Rect::new(280.5, 52.0, 283.0, 56.0), Z_L3, Z_L4, L::Metal);
    k.solid(Role::Steps, Rect::new(274.0, 54.0, 280.5, 56.0), Z_L3, Z_L4, L::Metal);
    k.ramp(Role::Steps, Rect::new(274.0, 54.0, 280.5, 56.0), Z_L4, Z_PAD, Dir::West, L::Metal);
}

/// L4: the Arcade's gallery, the atrium ring, the card room, the theatre's circle.
fn gallery_deck(k: &mut Kit) {
    let void = Rect::new(VOID.0, VOID.1, VOID.2, VOID.3);
    let theatre = Rect::new(210.2, 46.2, 247.8, 73.8);
    let mut s = Band::slab(Z_L4, vec![Rect::new(TERRACE_X[1], 46.0, 256.0, 74.0)]);
    s.hole(Rect::new(46.2, 46.2, 99.8, 73.8))
        .hole(Rect::new(112.2, 50.0, 124.0, 70.0))
        .hole(Rect::new(126.0, 50.0, 136.8, 70.0))
        .hole(void)
        .hole(theatre);
    tower_holes(&mut s);
    cut(k, &s);
    // the circle (the theatre's balcony)
    k.solid(Role::Circle, Rect::new(210.2, 46.2, 222.0, 73.8), Z_L4 - SLAB, Z_L4, L::Floor);
    k.parapet(Rect::new(222.0 - PARAPET_T, 46.2, 222.0, 73.8), Z_L4);

    let mut b = Band::new(Z_L4, Z_L5 - SLAB, vec![Rect::new(TERRACE_X[2], 47.0, 256.0, 73.0)]);
    b.space(Zone::Dining, Rect::new(46.2, 47.2, 99.8, 72.8))
        .space(Zone::Arcade, Rect::new(100.2, 47.2, 136.8, 72.8))
        .space(Zone::Lobby, Rect::new(ATRIUM_X.0, 47.2, ATRIUM_X.1, 72.8))
        .space(Zone::Lobby, Rect::new(177.2, 47.2, 182.8, 60.75))
        .space(Zone::Lobby, Rect::new(177.2, 70.25, 182.8, 72.8))
        .space(Zone::CardRoom, Rect::new(183.2, 47.2, 203.8, 72.8))
        .space(Zone::Lobby, Rect::new(204.2, 47.2, 209.8, 60.75))
        .space(Zone::Lobby, Rect::new(204.2, 70.25, 209.8, 72.8))
        .space(Zone::Theatre, Rect::new(210.2, 47.2, 247.8, 72.8));
    b.op(arch(136.7, 47.3, 137.3, 50.0, 2.6))
        .op(arch(136.7, 70.0, 137.3, 72.7, 2.6))
        .op(arch(176.7, 47.3, 177.3, 50.0, 2.6))
        .op(arch(176.7, 70.3, 177.3, 72.7, 2.6))
        .op(door(182.7, 48.0, 183.3, 51.0))
        .op(door(182.7, 70.5, 183.3, 72.5))
        .op(door(203.7, 50.0, 204.3, 53.0))
        .op(door(203.7, 70.5, 204.3, 72.5))
        .op(door(209.7, 50.0, 210.3, 53.0))
        .op(door(209.7, 70.5, 210.3, 72.5));
    tower_holes(&mut b);
    tower_ops(&mut b);
    cut(k, &b);
    // the stern's L4 terrace rail
    k.rail(Rect::new(TERRACE_X[1], 46.0, TERRACE_X[1] + RAIL_T, 74.0), Z_L4);
    // the Arcade's gallery: parapets along its walkways and the bridge at x 124-126, and along the B lobby's edge
    for (x0, x1) in [(112.2, 124.0), (126.0, 136.8)] {
        k.parapet(Rect::new(x0, 50.0 - PARAPET_T, x1, 50.0), Z_L4);
        k.parapet(Rect::new(x0, 70.0, x1, 70.0 + PARAPET_T), Z_L4);
    }
    k.parapet(Rect::new(124.0 - PARAPET_T, 50.0, 124.0, 70.0), Z_L4);
    k.parapet(Rect::new(126.0, 50.0, 126.0 + PARAPET_T, 70.0), Z_L4);
    k.parapet(Rect::new(112.2, 50.0, 112.2 + PARAPET_T, 70.0), Z_L4);
}

/// The atrium's ring parapets at `z` (gaps at the lift doors when the lifts stop there, and where the grand stair's
/// flights leave L3 and arrive on L4).
fn ring_parapets(k: &mut Kit, z: f32, lift_stop: bool) {
    let (x0, y0, x1, y1) = VOID;
    let mut gaps: Vec<(f32, f32)> =
        if lift_stop { LIFT_XS.iter().map(|x| (x - 1.5, x + 1.5)).collect() } else { vec![] };
    if (z - Z_L4).abs() < 0.01 {
        gaps.push((147.0, 149.6));
    }
    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (ya, yb) in [(y0 - PARAPET_T, y0), (y1, y1 + PARAPET_T)] {
        let mut at = x0;
        for &(g0, g1) in &gaps {
            if g0 - at > 0.3 {
                k.parapet(Rect::new(at, ya, g0, yb), z);
            }
            at = at.max(g1);
        }
        k.parapet(Rect::new(at, ya, x1, yb), z);
    }
    // the void's aft end: on L3 the grand stair arrives in its middle and the flights to L4 leave at its corners
    if (z - Z_L3).abs() > 0.01 {
        k.parapet(Rect::new(x0 - PARAPET_T, y0, x0, y1), z);
    } else {
        k.parapet(Rect::new(x0 - PARAPET_T, 54.0, x0, 56.0), z);
        k.parapet(Rect::new(x0 - PARAPET_T, 64.0, x0, 66.0), z);
    }
    k.parapet(Rect::new(x1, y0, x1 + PARAPET_T, y1), z);
}

/// L5 to L8: the cabin deck, the sealed decks with the atrium's rings, the bridge deck; the helipad.
fn upper_decks(k: &mut Kit) {
    let void = Rect::new(VOID.0, VOID.1, VOID.2, VOID.3);
    let fly = Rect::new(236.2, 50.0, 247.8, 70.0);
    ring_parapets(k, Z_L3, true);
    ring_parapets(k, Z_L4, true);

    // ---- L5, the cabin deck
    let mut s = Band::slab(Z_L5, vec![Rect::new(TERRACE_X[2], Y_S, 270.0, Y_N)]);
    s.hole(void).hole(fly);
    tower_holes(&mut s);
    cut(k, &s);
    let mut b = Band::new(Z_L5, Z_L6 - SLAB, vec![Rect::new(TERRACE_X[3], 43.4, 270.0, 76.6)]);
    // corridor segments between the stair lobbies; the starboard one jogs 1.5 m at every other lobby, so no sight line
    // runs the length of the deck
    let segs = [
        (TERRACE_X[3] + 0.2, 63.5, 0.0),
        (72.0, 103.5, 1.5),
        (112.0, ATRIUM_X.0, 0.0),
        (183.0, 201.5, 1.5),
        (210.0, 246.5, 0.0),
    ];
    for &(x0, x1, o) in &segs {
        b.space(Zone::Corridor, Rect::new(x0, 47.6 + o, x1, 49.8 + o));
        b.space(Zone::Corridor, Rect::new(x0, 70.2, x1, 72.4));
    }
    // the stair lobbies: a cross passage west of each tower, the way in to its south door, a passage past its north end
    for t in &TOWERS {
        if t.levels.contains(&Z_L5) && t.x0 != 177.0 {
            b.space(Zone::Corridor, Rect::new(t.x0 - 2.5, 47.6, t.x0, 72.4));
            b.space(Zone::Corridor, Rect::new(t.x0, 47.6, t.x0 + TOWER_W, TOWER_Y.0 - 0.25));
            b.space(Zone::Corridor, Rect::new(t.x0, TOWER_Y.1 + 0.25, t.x0 + TOWER_W, 72.4));
        }
    }
    // the terrace doors at the stern
    b.op(door(TERRACE_X[3] - 0.3, 47.8, TERRACE_X[3] + 0.3, 49.6)).op(door(
        TERRACE_X[3] - 0.3,
        70.4,
        TERRACE_X[3] + 0.3,
        72.2,
    ));
    // the atrium ring and its forward end by stair D; the forward suites and the helipad door
    b.space(Zone::Lobby, Rect::new(ATRIUM_X.0, 47.2, ATRIUM_X.1, 72.8))
        .space(Zone::Lobby, Rect::new(ATRIUM_X.1, 47.6, 183.0, 51.3))
        .space(Zone::Lobby, Rect::new(ATRIUM_X.1, 70.2, 183.0, 72.4))
        .space(Zone::Suite, Rect::new(255.2, 47.6, 269.6, 72.4))
        .hole(fly);
    b.op(door(254.9, 58.0, 255.3, 62.0)).op(Op {
        r: Rect::new(269.5, 58.0, 270.1, 62.0),
        sill: 0.0,
        head: 2.4,
        kind: OpeningKind::Door,
    });
    // a few open cabins (balcony cabins, both sides); the rest are locked doors with no room behind
    for &(x, south) in &[
        (76.0, true),
        (88.0, true),
        (118.0, true),
        (186.0, true),
        (214.0, true),
        (226.0, true),
        (80.0, false),
        (96.0, false),
        (124.0, false),
        (192.0, false),
        (218.0, false),
        (232.0, false),
    ] {
        let o = if south { segs.iter().find(|s| x >= s.0 && x + 3.2 <= s.1).map_or(0.0, |s| s.2) } else { 0.0 };
        let (cy0, cy1) = if south { (43.6, 47.6 + o - 0.2) } else { (72.4 + 0.2, 76.4) };
        b.space(Zone::Cabin, Rect::new(x, cy0, x + 3.0, cy1));
        let dy = if south { cy1 } else { cy0 };
        b.op(door(x + 0.3, dy - 0.25, x + 1.3, dy + 0.25));
        let by = if south { 43.4 } else { 76.6 };
        b.op(door(x + 1.6, by - 0.25, x + 2.8, by + 0.25));
        // the bed against the side wall, clear of the way from the door to the balcony
        let mid = (cy0 + cy1) / 2.0;
        let bed = Rect::new(x + 0.1, mid - 1.0, x + 1.5, mid + 1.0);
        k.solid(Role::Bed, bed, Z_L5, Z_L5 + 0.6, L::Prop);
    }
    tower_holes(&mut b);
    tower_ops(&mut b);
    cut(k, &b);
    ring_parapets(k, Z_L5, true);
    // the balcony line: a rail and a vaultable planter screen between every two cabins
    for (y0, y1, py0, py1) in [(Y_S, Y_S + RAIL_T, Y_S + RAIL_T, 43.4), (Y_N - RAIL_T, Y_N, 76.6, Y_N - RAIL_T)] {
        k.rail(Rect::new(TERRACE_X[3], y0, 270.0, y1), Z_L5);
        let mut x = TERRACE_X[3] + 3.2;
        while x < 268.0 {
            k.solid(Role::Planter, Rect::new(x - 0.15, py0, x + 0.15, py1), Z_L5, Z_L5 + 1.2, L::Hedge);
            x += 3.2;
        }
    }
    k.rail(Rect::new(TERRACE_X[2], Y_S + RAIL_T, TERRACE_X[2] + RAIL_T, Y_N - RAIL_T), Z_L5);
    // the walkway from the forward suites' door to the helipad, the pad, its net, struts, ring and lockers
    k.solid(Role::Helipad, Rect::new(270.0, 57.0, 271.6, 63.0), Z_PAD - SLAB, Z_PAD, L::Metal);
    helipad(k);

    // ---- L6 and L7, sealed but for the atrium's rings and the stair landings
    for (z, x_band, x_slab) in [(Z_L6, TERRACE_X[4], TERRACE_X[3]), (Z_L7, TERRACE_X[5], TERRACE_X[4])] {
        let mut s = Band::slab(z, vec![Rect::new(x_slab, 43.4, 270.0, 76.6)]);
        s.hole(void).hole(fly);
        tower_holes(&mut s);
        cut(k, &s);
        let mut b = Band::new(z, z + 3.2 - SLAB, vec![Rect::new(x_band, 43.4, 270.0, 76.6)]);
        b.space(Zone::Lobby, Rect::new(ATRIUM_X.0, 47.2, ATRIUM_X.1, 72.8)).hole(fly);
        tower_holes(&mut b);
        tower_ops(&mut b);
        cut(k, &b);
        ring_parapets(k, z, false);
        k.rail(Rect::new(x_slab, 43.4, x_slab + RAIL_T, 76.6), z);
    }

    // ---- L8, the bridge deck
    let mut s = Band::slab(
        Z_L8,
        vec![
            Rect::new(TERRACE_X[5], 43.4, 270.0, 76.6),
            Rect::new(256.0, 37.0, 270.0, 43.4),
            Rect::new(256.0, 76.6, 270.0, 83.0),
        ],
    );
    s.hole(void);
    tower_holes(&mut s);
    cut(k, &s);
    let mut b = Band::new(Z_L8, Z_L9 - SLAB, vec![Rect::new(TERRACE_X[6], 43.4, 270.0, 76.6)]);
    b.space(Zone::Lobby, Rect::new(ATRIUM_X.0, 47.2, ATRIUM_X.1, 72.8))
        .space(Zone::Officers, Rect::new(ATRIUM_X.1, 57.5, 240.2, 60.5))
        .space(Zone::Officers, Rect::new(240.2, 57.5, 255.8, 60.75))
        .space(Zone::Suite, Rect::new(240.2, 45.2, 248.8, 57.3))
        .space(Zone::Officers, Rect::new(240.2, 61.2, 248.8, 74.8))
        .space(Zone::Bridge, Rect::new(256.2, 43.8, 269.6, 76.2));
    b.op(door(243.0, 57.2, 245.0, 57.6))
        .op(door(242.0, 60.4, 244.0, 61.3))
        .op(Op { r: Rect::new(255.7, 57.6, 256.3, 60.6), sill: 0.0, head: 2.4, kind: OpeningKind::Door })
        .op(window(269.5, 45.0, 270.1, 75.0, 0.8, 2.9))
        .op(door(262.0, 43.3, 264.0, 43.9))
        .op(door(262.0, 76.1, 264.0, 76.7))
        .op(window(257.0, 43.3, 261.0, 43.9, 0.9, 2.8))
        .op(window(257.0, 76.1, 261.0, 76.7, 0.9, 2.8))
        .op(window(265.0, 43.3, 268.5, 43.9, 0.9, 2.8))
        .op(window(265.0, 76.1, 268.5, 76.7, 0.9, 2.8));
    // the pools' basins sink into this band from the deck above
    for p in [LAGOON_POOL, MAIN_POOL] {
        b.hole(Rect::new(p.0, p.1, p.2, p.3));
    }
    tower_holes(&mut b);
    tower_ops(&mut b);
    cut(k, &b);
    ring_parapets(k, Z_L8, true);
    k.rail(Rect::new(TERRACE_X[5], 43.4, TERRACE_X[5] + RAIL_T, 76.6), Z_L8);
    // the bridge's consoles and the captain's quarters' furniture
    k.solid(Role::Console, Rect::new(266.0, 50.0, 268.5, 70.0), Z_L8, Z_L8 + 1.1, L::Metal);
    k.solid(Role::Console, Rect::new(260.0, 57.5, 262.0, 62.5), Z_L8, Z_L8 + 1.1, L::Metal);
    k.solid(Role::Bed, Rect::new(244.5, 50.0, 248.4, 52.4), Z_L8, Z_L8 + 0.6, L::Prop);
    k.solid(Role::Table, Rect::new(244.0, 66.0, 247.0, 69.0), Z_L8, Z_L8 + 1.0, L::Prop);
    // the wings: rails round their open edges, and the outside stairs down to the helipad
    for south in [true, false] {
        let f = |r: Rect| if south { r } else { Rect::new(r.x0, 2.0 * CL - r.y1, r.x1, 2.0 * CL - r.y0) };
        k.rail(f(Rect::new(256.0, 37.0, 270.0, 37.0 + RAIL_T)), Z_L8);
        k.rail(f(Rect::new(256.0, 37.0 + RAIL_T, 256.0 + RAIL_T, 43.4)), Z_L8);
        k.rail(f(Rect::new(270.0 - RAIL_T, 37.0 + RAIL_T, 270.0, 38.0)), Z_L8);
        k.rail(f(Rect::new(270.0 - RAIL_T, 40.0, 270.0, 43.4)), Z_L8);
        k.flight(Role::Flight, f(Rect::new(270.0, 38.0, 283.5, 40.0)), Z_PAD, Z_L8, Dir::West);
        k.solid(Role::Helipad, f(Rect::new(283.5, 38.0, 286.0, 49.0)), Z_PAD - SLAB, Z_PAD, L::Metal);
        k.rail(f(Rect::new(286.0 - RAIL_T, 38.0, 286.0, 48.5)), Z_PAD);
        k.rail(f(Rect::new(283.5, 38.0, 286.0 - RAIL_T, 38.0 + RAIL_T)), Z_PAD);
    }
}

/// The helipad on its struts over the forecastle, its safety net, the receiver ring and the lockers.
fn helipad(k: &mut Kit) {
    let (cx, cy) = PAD_C;
    let hatch = Rect::new(274.0, 54.0, 280.5, 56.0);
    let strips = |r: f32, step: f32| {
        let mut v = vec![];
        let mut x = cx - r;
        while x < cx + r - 1e-3 {
            let x1 = (x + step).min(cx + r);
            let near = if x1 <= cx {
                x1
            } else if x >= cx {
                x
            } else {
                cx
            };
            let hw = (r * r - (near - cx).powi(2)).max(0.0).sqrt();
            v.push(Rect::new(x, cy - hw, x1, cy + hw));
            x = x1;
        }
        v
    };
    let mut pad = FloorPlan::new(Rect::new(0.0, 0.0, 0.0, 0.0), L::Metal);
    for r in strips(PAD_R, 1.0) {
        pad.patch(r, L::Metal);
    }
    pad.cut(hatch);
    for &(r, look) in pad.pieces() {
        if !r.is_empty() {
            k.solid(Role::Helipad, r, Z_PAD - SLAB, Z_PAD, look);
        }
    }
    // the net: only outside the pad's rim
    for r in strips(NET_R, 1.0) {
        let mut ring = FloorPlan::new(r, L::Fence);
        for p in strips(PAD_R - 0.6, 1.0) {
            ring.cut(p);
        }
        for &(q, _) in ring.pieces() {
            k.solid(Role::Net, q, Z_PAD - 1.7, Z_PAD - 1.5, L::Fence);
        }
    }
    for (x, y) in [(274.0, 51.0), (274.0, 68.6), (289.6, 51.0), (289.6, 68.6), (282.0, 49.8), (282.0, 69.8)] {
        k.solid(Role::Strut, Rect::new(x - 0.2, y - 0.2, x + 0.2, y + 0.2), Z_L3, Z_PAD - SLAB, L::Metal);
    }
    // the receiver ring (the extract), 4 m across, 1.2 m high
    let (a, b) = (cx - 2.0, cx + 2.0);
    for r in [
        Rect::new(a, cy - 2.0, b, cy - 1.6),
        Rect::new(a, cy + 1.6, b, cy + 2.0),
        Rect::new(a, cy - 1.6, a + 0.4, cy + 1.6),
        Rect::new(b - 0.4, cy - 1.6, b, cy + 1.6),
    ] {
        k.solid(Role::Receiver, r, Z_PAD, Z_PAD + 1.2, L::Metal);
    }
    for y in [52.5, 66.5] {
        k.solid(Role::PadLocker, Rect::new(289.0, y, 290.4, y + 1.0), Z_PAD, Z_PAD + 1.8, L::Metal);
    }
}

/// L9, the pool deck, and L10's forward sun deck: the pools, the Opal Dome, the slide tower, the funnel and its
/// uplink, the Lido.
fn pool_deck(k: &mut Kit) {
    let dome_hole = Rect::new(DOME_HOLE.0, DOME_HOLE.1, DOME_HOLE.2, DOME_HOLE.3);
    let mut s = Band::slab(Z_L9, vec![Rect::new(TERRACE_X[6], Y_S, 256.0, Y_N), Rect::new(256.0, 43.4, 270.0, 76.6)]);
    s.hole(dome_hole);
    for p in [LAGOON_POOL, MAIN_POOL] {
        s.hole(Rect::new(p.0, p.1, p.2, p.3));
    }
    tower_holes(&mut s);
    cut(k, &s);
    for p in [LAGOON_POOL, MAIN_POOL] {
        let r = Rect::new(p.0, p.1, p.2, p.3);
        k.solid(Role::PoolBasin, r, Z_L8, Z_L9 - POOL_DEPTH, L::Water);
        // steps out at the pool's aft end
        k.ramp(Role::Steps, Rect::new(p.0, p.1, p.0 + 2.5, p.3), Z_L9 - POOL_DEPTH, Z_L9, Dir::West, L::Floor);
    }
    // the deck's rails (aft edge, both sides)
    k.rail(Rect::new(TERRACE_X[6], Y_S, 256.0, Y_S + RAIL_T), Z_L9);
    k.rail(Rect::new(TERRACE_X[6], Y_N - RAIL_T, 256.0, Y_N), Z_L9);
    k.rail(Rect::new(TERRACE_X[6], Y_S + RAIL_T, TERRACE_X[6] + RAIL_T, Y_N - RAIL_T), Z_L9);
    // the Opal Dome: glass walls with a doorway in each side, a stepped glass roof; the ring round its opening
    let (x0, y0, x1, y1) = DOME;
    let t = 0.15;
    for (r, gap_along_x) in [
        (Rect::new(x0, y0, x1, y0 + t), true),
        (Rect::new(x0, y1 - t, x1, y1), true),
        (Rect::new(x0, y0 + t, x0 + t, y1 - t), false),
        (Rect::new(x1 - t, y0 + t, x1, y1 - t), false),
    ] {
        let pieces = if gap_along_x {
            let m = (x0 + x1) / 2.0;
            vec![Rect::new(r.x0, r.y0, m - 2.0, r.y1), Rect::new(m + 2.0, r.y0, r.x1, r.y1)]
        } else {
            vec![Rect::new(r.x0, r.y0, r.x1, CL - 2.0), Rect::new(r.x0, CL + 2.0, r.x1, r.y1)]
        };
        for p in pieces {
            k.glass(p, Z_L9, 29.0);
        }
    }
    for (inset, z0, z1) in [(0.0, 29.0, 29.3), (4.0, 29.3, 30.1), (8.0, 30.1, 30.9)] {
        k.solid(Role::DomeRoof, Rect::new(x0 + inset, y0 + inset, x1 - inset, y1 - inset), z0, z1, L::Glass);
    }
    let (hx0, hy0, hx1, hy1) = DOME_HOLE;
    for (r, lifts) in [
        (Rect::new(hx0, hy0 - PARAPET_T, hx1, hy0), true),
        (Rect::new(hx0, hy1, hx1, hy1 + PARAPET_T), true),
        (Rect::new(hx0 - PARAPET_T, hy0 - PARAPET_T, hx0, hy1 + PARAPET_T), false),
        (Rect::new(hx1, hy0 - PARAPET_T, hx1 + PARAPET_T, hy1 + PARAPET_T), false),
    ] {
        if lifts {
            let mut at = r.x0;
            for x in LIFT_XS {
                k.parapet(Rect::new(at, r.y0, x - 1.5, r.y1), Z_L9);
                at = x + 1.5;
            }
            k.parapet(Rect::new(at, r.y0, r.x1, r.y1), Z_L9);
        } else {
            k.parapet(r, Z_L9);
        }
    }

    // the slide tower: its body, three flights wrapping round it to the top at 38 m, rails on two edges of the top
    let (sx0, sy0, sx1, sy1) = SLIDE_TOWER;
    k.solid(Role::SlideTower, Rect::new(sx0, sy0, sx1, sy1), Z_L9, Z_SLIDE_TOP, L::Wall);
    let z1 = Z_L9 + 4.0;
    let z2 = z1 + 4.0;
    k.ramp(Role::Steps, Rect::new(sx0, sy0 - 2.0, sx1, sy0), Z_L9, z1, Dir::East, L::Metal);
    k.solid(Role::Steps, Rect::new(sx1, sy0 - 2.0, sx1 + 2.0, sy0), Z_L9, z1, L::Metal);
    k.solid(Role::Steps, Rect::new(sx1, sy0, sx1 + 2.0, sy1), Z_L9, z1, L::Metal);
    k.ramp(Role::Steps, Rect::new(sx1, sy0, sx1 + 2.0, sy1), z1, z2, Dir::North, L::Metal);
    k.solid(Role::Steps, Rect::new(sx1, sy1, sx1 + 2.0, sy1 + 2.0), Z_L9, z2, L::Metal);
    k.solid(Role::Steps, Rect::new(sx0, sy1, sx1, sy1 + 2.0), Z_L9, z2, L::Metal);
    k.ramp(Role::Steps, Rect::new(sx0, sy1, sx1, sy1 + 2.0), z2, Z_SLIDE_TOP, Dir::West, L::Metal);
    k.rail(Rect::new(sx0, sy0, sx1, sy0 + RAIL_T), Z_SLIDE_TOP);
    k.rail(Rect::new(sx0, sy0 + RAIL_T, sx0 + RAIL_T, sy1 - 1.5), Z_SLIDE_TOP);

    // the funnel: a casing with a stair inside up to the uplink platform on its forward face
    let (fx0, fy0, fx1, fy1) = FUNNEL;
    let fr = Rect::new(fx0, fy0, fx1, fy1);
    let ft = 0.3;
    let door_in = Opening::x(fx0 + ft / 2.0, 59.0, 61.0, Z_L9, Z_L9 + DOOR_H);
    let door_out = Opening::x(fx1 - ft / 2.0, 59.0, 61.0, Z_UPLINK, Z_UPLINK + DOOR_H);
    k.opening(OpeningKind::Door, Rect::new(fx0, 59.0, fx0 + ft, 61.0), Z_L9, Z_L9 + DOOR_H);
    k.opening(OpeningKind::Door, Rect::new(fx1 - ft, 59.0, fx1, 61.0), Z_UPLINK, Z_UPLINK + DOOR_H);
    let h = ft / 2.0;
    for w in [
        WallDef::seg(fr.x0 + h, fr.y0 + h, fr.x1 - h, fr.y0 + h, Z_L9, FUNNEL_TOP, ft),
        WallDef::seg(fr.x0 + h, fr.y1 - h, fr.x1 - h, fr.y1 - h, Z_L9, FUNNEL_TOP, ft),
        WallDef::seg(fr.x0 + h, fr.y0 + h, fr.x0 + h, fr.y1 - h, Z_L9, FUNNEL_TOP, ft),
        WallDef::seg(fr.x1 - h, fr.y0 + h, fr.x1 - h, fr.y1 - h, Z_L9, FUNNEL_TOP, ft),
    ] {
        k.with(Role::FunnelCasing, |b| b.wall(&w, &[door_in, door_out]));
    }
    k.solid(Role::FunnelCasing, fr, FUNNEL_TOP - 0.3, FUNNEL_TOP, L::Metal);
    k.ramp(Role::Steps, Rect::new(85.5, 59.2, 99.5, 60.8), Z_L9, Z_UPLINK, Dir::East, L::Metal);
    k.solid(Role::Steps, Rect::new(99.5, 59.2, fx1 - ft, 60.8), Z_L9, Z_UPLINK, L::Metal);
    k.room(Zone::Funnel, Rect::new(fx0 + ft, fy0 + ft, fx1 - ft, fy1 - ft), Z_L9, FUNNEL_TOP - 0.3);
    let (ux0, uy0, ux1, uy1) = UPLINK;
    k.solid(Role::Uplink, Rect::new(ux0, uy0, ux1, uy1), Z_UPLINK - SLAB, Z_UPLINK, L::Metal);
    k.rail(Rect::new(ux0, uy0, ux1, uy0 + RAIL_T), Z_UPLINK);
    k.rail(Rect::new(ux0, uy1 - RAIL_T, ux1, uy1), Z_UPLINK);

    // the pool bar, the Lido with the forward sun deck on its roof, the stair up to it, the zipline's mast
    k.solid(Role::Counter, Rect::new(212.0, 55.0, 216.0, 65.0), Z_L9, Z_L9 + 1.1, L::Prop);
    let (lx0, ly0, lx1, ly1) = LIDO;
    let lr = Rect::new(lx0, ly0, lx1, ly1);
    let lt = 0.3;
    let lido_doors = [
        Opening::x(lx0 + lt / 2.0, 50.0, 54.0, Z_L9, Z_L9 + DOOR_H),
        Opening::x(lx0 + lt / 2.0, 66.0, 70.0, Z_L9, Z_L9 + DOOR_H),
        Opening::x(lx1 - lt / 2.0, 58.0, 62.0, Z_L9, Z_L9 + DOOR_H),
    ];
    for o in &lido_doors {
        let (a, b) = (o.a0, o.a1);
        let x = match o.line {
            super::super::super::Line::X(c) => c,
            _ => unreachable!(),
        };
        k.opening(OpeningKind::Door, Rect::new(x - lt / 2.0, a, x + lt / 2.0, b), Z_L9, Z_L9 + DOOR_H);
    }
    let h = lt / 2.0;
    let z_roof = Z_L10 - SLAB;
    for w in [
        WallDef::seg(lr.x0 + h, lr.y0 + h, lr.x1 - h, lr.y0 + h, Z_L9, z_roof, lt),
        WallDef::seg(lr.x0 + h, lr.y1 - h, lr.x1 - h, lr.y1 - h, Z_L9, z_roof, lt),
        WallDef::seg(lr.x0 + h, lr.y0 + h, lr.x0 + h, lr.y1 - h, Z_L9, z_roof, lt),
        WallDef::seg(lr.x1 - h, lr.y0 + h, lr.x1 - h, lr.y1 - h, Z_L9, z_roof, lt),
    ] {
        k.with(Role::Mass, |b| b.wall(&w.look(L::Wall), &lido_doors));
    }
    k.room(Zone::Lido, Rect::new(lx0 + lt, ly0 + lt, lx1 - lt, ly1 - lt), Z_L9, z_roof);
    for x in [228.0, 238.0] {
        k.solid(Role::Counter, Rect::new(x, 52.0, x + 6.0, 53.0), Z_L9, Z_L9 + 1.0, L::Prop);
        k.solid(Role::Counter, Rect::new(x, 67.0, x + 6.0, 68.0), Z_L9, Z_L9 + 1.0, L::Prop);
    }
    let (dx0, dy0, dx1, dy1) = SUN_DECK;
    k.solid(Role::Slab, Rect::new(dx0, dy0, dx1, dy1), Z_L10 - SLAB, Z_L10, L::Floor);
    k.ramp(Role::Steps, Rect::new(210.0, dy0, dx0, dy0 + 2.0), Z_L9, Z_L10, Dir::East, L::Floor);
    k.rail(Rect::new(dx0, dy0, dx1, dy0 + RAIL_T), Z_L10);
    k.rail(Rect::new(dx0, dy1 - RAIL_T, dx1, dy1), Z_L10);
    k.rail(Rect::new(dx1 - RAIL_T, dy0 + RAIL_T, dx1, dy1 - RAIL_T), Z_L10);
    k.rail(Rect::new(dx0, dy0 + 2.0, dx0 + RAIL_T, dy1 - RAIL_T), Z_L10);
    let (mx0, my0, mx1, my1) = MAST;
    k.solid(Role::Mast, Rect::new(mx0, my0, mx1, my1), Z_L10, Z_L10 + 5.0, L::Metal);
}

// ------------------------------------------------------------------------------------------------ the fill

/// The collision a fill piece is: its box in the design frame (boxes, walls and cylinders; a cylinder collides as
/// its box), or why it cannot be one.
pub fn fill_box(p: &BlockoutPiece) -> Result<(Rect, f32, f32), String> {
    if !matches!(p.shape, BlockoutShape::Box | BlockoutShape::Wall | BlockoutShape::Cylinder) {
        return Err(format!("fill {}: only boxes, walls and cylinders (not {})", p.id, p.shape.as_str()));
    }
    if p.tilt_deg.is_some_and(|t| t != [0.0, 0.0]) {
        return Err(format!("fill {}: no tilt", p.id));
    }
    let q = (p.yaw_deg / 90.0).round();
    if (p.yaw_deg - q * 90.0).abs() > 1e-6 {
        return Err(format!("fill {}: a quarter turn at most (yaw {})", p.id, p.yaw_deg));
    }
    let [w, d, h] = p.dimensions_m.map(|v| v as f32);
    let (w, d) = if (q as i64).rem_euclid(2) == 1 { (d, w) } else { (w, d) };
    let [x, y, z] = p.position.map(|v| v as f32);
    Ok((Rect::new(x - w / 2.0, y - d / 2.0, x + w / 2.0, y + d / 2.0), z, z + h))
}

/// What a fill paint stops bullets as.
fn fill_look(paint: &str) -> L {
    match paint {
        "metal" | "sheet" | "dark" => L::Metal,
        "concrete" | "grey" | "brick" => L::Wall,
        "sage" => L::Hedge,
        _ => L::Prop,
    }
}

/// The fill (`opaline.ron` `fill`): every piece that collides is a solid, and the art draws each from its entry.
fn fill(k: &mut Kit) {
    let d = super::data::OpalineData::get();
    for (i, p) in d.fill.iter().enumerate() {
        let (r, z0, z1) = fill_box(p).expect("opaline.ron fill");
        k.art.fill.push(p.clone());
        if !p.collides {
            let (min, max) = r.bevy_box(z0, z1);
            k.art.pieces.push(Piece { role: Role::Fill, look: L::Prop, min, max, ramp: None, fill: Some(i as u16) });
            continue;
        }
        let from = k.art.pieces.len();
        k.solid(Role::Fill, r, z0, z1, fill_look(&p.paint));
        for piece in &mut k.art.pieces[from..] {
            piece.fill = Some(i as u16);
        }
    }
}

// ------------------------------------------------------------------------------------------------ spawns, ziplines

/// Team deathmatch spawns: team A on the aft sun deck (L9), team B on the forecastle (L3), ten each.
pub const SPAWNS_A: [(f32, f32); 10] = [
    (61.0, 46.0),
    (61.0, 52.0),
    (61.0, 58.0),
    (61.0, 66.0),
    (61.0, 74.0),
    (76.0, 46.0),
    (76.0, 52.0),
    (76.0, 58.0),
    (76.0, 66.0),
    (76.0, 74.0),
];
pub const SPAWNS_B: [(f32, f32); 10] = [
    (259.0, 46.0),
    (259.0, 52.0),
    (259.0, 68.0),
    (259.0, 74.0),
    (265.0, 46.0),
    (265.0, 52.0),
    (265.0, 68.0),
    (265.0, 74.0),
    (269.0, 57.0),
    (269.0, 63.0),
];

/// The Skyline zipline (the slide tower's top to the forward sun deck's mast) and the Plunge (the tower's top to the
/// Lagoon Pool): design-frame ends.
pub const SKYLINE: [(f32, f32, f32); 2] = [(123.6, 62.6, 40.8), (234.6, 65.6, 31.8)];
pub const PLUNGE: [(f32, f32, f32); 2] = [(123.6, 57.6, 40.8), (134.5, 58.0, 30.0)];

// ------------------------------------------------------------------------------------------------ the level

pub(super) fn build() -> (Level, OpalineArt) {
    let mut k = Kit { b: Builder::default(), art: OpalineArt::default() };
    lower_hull(&mut k);
    lobby_deck(&mut k);
    promenade_deck(&mut k);
    gallery_deck(&mut k);
    upper_decks(&mut k);
    pool_deck(&mut k);
    towers(&mut k);
    fill(&mut k);
    // the stern terraces' rails are added with their decks; the bounds and the ceiling
    let (bx0, by0, bx1, by1) = BOUNDS;
    for r in [
        Rect::new(bx0 - 1.0, by0 - 1.0, bx0, by1 + 1.0),
        Rect::new(bx1, by0 - 1.0, bx1 + 1.0, by1 + 1.0),
        Rect::new(bx0, by0 - 1.0, bx1, by0),
        Rect::new(bx0, by1, bx1, by1 + 1.0),
    ] {
        k.b.clip(r, KILL_Y, CEILING);
    }
    k.b.clip(Rect::new(bx0, by0, bx1, by1), CEILING, CEILING + 1.0);

    let mut spawns = Vec::with_capacity(20);
    for &(x, y) in &SPAWNS_A {
        spawns.push(SpawnPoint { pos: design(x, y, Z_L9), yaw: design_yaw(0.0), team: Some(Team::A) });
    }
    for &(x, y) in &SPAWNS_B {
        spawns.push(SpawnPoint { pos: design(x, y, Z_L3), yaw: design_yaw(180.0), team: Some(Team::B) });
    }
    let z = |p: (f32, f32, f32)| design(p.0, p.1, p.2);
    let ziplines = vec![Zipline { a: z(SKYLINE[0]), b: z(SKYLINE[1]) }, Zipline { a: z(PLUNGE[0]), b: z(PLUNGE[1]) }];
    let Kit { b, art } = k;
    let mut world = b.finish();
    world.build_index();
    let level = Level { name: super::MAP_ID.into(), world, ziplines, spawns, kill_y: KILL_Y, doors: vec![] };
    let (brushes, _) = movers::brushes_at(0, 60.0);
    level.world.set_scripted(brushes, vec![]);
    (level, art)
}
