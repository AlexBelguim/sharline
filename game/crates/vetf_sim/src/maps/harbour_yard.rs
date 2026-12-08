//! HARBOUR YARD: a fast team deathmatch and free-for-all map on the ocean moon, about twice Showhome v3's play area
//! (105 m x 70 m against 76 m x 47 m). The layout is `design/maps/harbour_yard/LAYOUT.md`; this is its blockout,
//! playable before any art (the game draws brushes in their look's flat colour, and the ink outlines work on it).
//!
//! Design frame: x = east, y = north, z = up, metres, origin at the site's south-west corner. Team A spawns west,
//! team B east; the map is a mirror about x = [`AXIS`]. Three lanes run between the spawns:
//! - **north, the quay** (y 50-62): the long lane along the water, open with low cover;
//! - **middle, the container yard** (y 22-50): stacks one to three high in tight alleys, under the **gantry crane**
//!   whose beams (11 m) are the map's high ground, reached by jetpack from the three-high stack in the middle;
//! - **south, the warehouse** (y 4-17): close quarters, roller doors at both ends, racks, a mezzanine on each side,
//!   and a narrow flank alley behind it (y 0-4).
//!
//! Containers stop bullets (steel, like vehicles). Heights the plan does not give are blockout values, named below.

use super::{Builder, Dir, FloorPlan, Opening, Rect, box_walls, design, design_yaw};
use crate::level::{Level, SpawnPoint, Team};
use crate::movement::collision::{Brush, BrushKind, Look as L, Plane};
use glam::Vec3;

/// The map id (`--host harbour_yard`, `maps.ron`, `lighting.ron`).
pub const MAP_ID: &str = "harbour_yard";

/// The site (the play area inside the bounds).
pub(crate) const SITE: Rect = Rect::new(0.0, 0.0, 105.0, 70.0);
/// The mirror line between the halves.
pub const AXIS: f32 = 52.5;
const GROUND_BOTTOM: f32 = -2.0;
const KILL_Y: f32 = -8.0;
/// A clip ceiling: jetpacks stop here.
const CEILING: f32 = 25.0;

// ---------------------------------------------------------------- containers (ISO sizes)
/// A container's width and height (m); its length is [`FORTY`] or [`TWENTY`].
const BOX_W: f32 = 2.44;
const BOX_H: f32 = 2.6;
const FORTY: f32 = 12.19;
const TWENTY: f32 = 6.06;

/// A stack of containers on the plan: west-south corner, along x (`true`) or y, its length, how many high, its colour.
#[derive(Debug, Clone, Copy)]
struct Stack {
    x: f32,
    y: f32,
    along_x: bool,
    len: f32,
    high: u8,
    look: L,
}

const fn stack(x: f32, y: f32, along_x: bool, len: f32, high: u8, look: L) -> Stack {
    Stack { x, y, along_x, len, high, look }
}

impl Stack {
    fn rect(&self) -> Rect {
        if self.along_x {
            Rect::new(self.x, self.y, self.x + self.len, self.y + BOX_W)
        } else {
            Rect::new(self.x, self.y, self.x + BOX_W, self.y + self.len)
        }
    }

    fn top(&self) -> f32 {
        self.high as f32 * BOX_H
    }

    fn mirror(&self) -> Stack {
        let r = self.rect().mirror_x(AXIS);
        Stack { x: r.x0, y: r.y0, ..*self }
    }
}

/// The west half's stacks (the east half is their mirror). Each colour is one container; a stack is one colour.
const WEST_STACKS: [Stack; 12] = [
    // the spawn screen: blocks the long look into team A's spawn, with gaps to leave by
    stack(12.0, 24.0, false, FORTY, 2, L::ContainerBlue),
    stack(12.0, 40.0, false, TWENTY, 2, L::ContainerOrange),
    // the yard's west rows
    stack(16.0, 44.0, true, FORTY, 2, L::ContainerRed),
    stack(30.0, 44.0, true, FORTY, 1, L::ContainerBlue),
    stack(18.0, 36.0, true, FORTY, 1, L::ContainerTeal),
    stack(34.0, 26.0, false, FORTY, 2, L::ContainerOrange),
    stack(16.0, 28.0, true, TWENTY, 1, L::ContainerRed),
    stack(25.0, 28.0, true, TWENTY, 1, L::ContainerTeal),
    stack(18.0, 22.0, true, FORTY, 1, L::ContainerBlue),
    stack(39.0, 22.0, true, TWENTY, 1, L::ContainerRed),
    // the quay's cover
    stack(38.0, 56.0, true, TWENTY, 1, L::ContainerOrange),
    stack(16.0, 52.0, false, TWENTY, 1, L::ContainerTeal),
];

/// Containers on top of others (half a stack higher): west-south corner, along x, length, the level it stands on (1 =
/// on a one-high stack), colour. They make the steps up the yard.
const WEST_TOPS: [Stack; 2] = [stack(24.0, 36.0, true, TWENTY, 1, L::ContainerRed), stack(16.0, 44.0, true, TWENTY, 2, L::ContainerTeal)];

/// The middle stack under the crane (its own mirror): three high, a one-high step on its south side, and a loading
/// ramp up to the step. It is the way onto the crane by jetpack.
const MID_TOWER: Stack = stack(AXIS - TWENTY / 2.0, 33.8, true, TWENTY, 3, L::ContainerRed);
const MID_STEP: Stack = stack(AXIS - TWENTY / 2.0, 31.0, true, TWENTY, 1, L::ContainerBlue);
const MID_RAMP: Rect = Rect::new(AXIS - TWENTY / 2.0, 26.0, AXIS + TWENTY / 2.0, 31.0);
/// A 20 ft box stood along the quay's middle: cuts the quay's longest look without closing it.
const QUAY_MID: Stack = stack(AXIS - BOX_W / 2.0, 53.0, false, TWENTY, 1, L::ContainerBlue);

// ---------------------------------------------------------------- the crane
/// The gantry crane straddling the middle, where it stands at rest: four legs, two beams along y and two along x on
/// top (walkable, 1.2 m wide). It drives east and west on rails under its legs, and its trolley beam runs along the
/// beams with the cab hung under its west end ([`crane`]).
const CRANE_X: (f32, f32) = (46.0, 59.0);
const CRANE_Y: (f32, f32) = (20.2, 49.0);
const CRANE_LEG: f32 = 1.2;
const CRANE_TOP: (f32, f32) = (10.0, 11.0);

// ---------------------------------------------------------------- the warehouse
const SHED: Rect = Rect::new(28.0, 4.0, 77.0, 17.0);
const SHED_WALL_T: f32 = 0.3;
const SHED_H: f32 = 7.0;
const SHED_ROOF_T: f32 = 0.3;
/// Roller doors in both gable ends (y span, height), side doors on the yard side (x spans, west half; mirrored), and
/// the middle door on the yard side.
const ROLLER: (f32, f32, f32) = (7.0, 14.0, 4.5);
const SIDE_DOORS_W: [(f32, f32); 1] = [(36.0, 39.0)];
const MID_DOOR: (f32, f32) = (AXIS - 1.5, AXIS + 1.5);
const DOOR_H: f32 = 3.0;
/// High windows along the yard side (west half; mirrored): sill and head.
const WINDOWS_W: [(f32, f32); 2] = [(30.5, 34.5), (41.0, 47.0)];
const WINDOW_Z: (f32, f32) = (3.6, 5.2);
/// The mezzanine in each back corner (west; mirrored): a steel storage deck along the back wall, clear of the roller
/// door, on two posts; its floor height; the open stair coming down from its front edge (a sloped slab, so there is
/// head room under its top end), and the slab's thickness.
const MEZZ_W: Rect = Rect::new(28.15, 4.15, 34.0, 6.9);
const MEZZ_Z: (f32, f32) = (3.0, 3.3);
const MEZZ_STAIR_W: Rect = Rect::new(32.5, 6.9, 33.9, 12.4);
const MEZZ_POSTS_W: [Rect; 2] = [Rect::new(30.1, 6.68, 30.32, 6.9), Rect::new(33.78, 6.68, 34.0, 6.9)];
const STAIR_SLAB: f32 = 0.35;
/// Racks (west half; mirrored), the crate pile in the middle.
const RACKS_W: [Rect; 2] = [Rect::new(36.0, 7.4, 46.0, 8.4), Rect::new(36.0, 12.6, 46.0, 13.6)];
const RACK_H: f32 = 3.4;
const CRATES: Rect = Rect::new(AXIS - 3.0, 9.4, AXIS + 3.0, 11.6);
const CRATES_H: f32 = 1.5;

// ---------------------------------------------------------------- the quay and the spawns
/// The quay's edge: water to the north of it, a clip along it (nobody falls in).
const QUAY_EDGE: f32 = 62.0;
const WATER_Z: f32 = -1.4;
/// The gatehouse by team A's spawn (mirrored for B): walls, door on the yard side.
const GATEHOUSE_W: Rect = Rect::new(2.0, 52.0, 9.0, 58.0);
const GATEHOUSE_H: f32 = 3.0;
/// Spawn zone floor tint and the spawn points (west; mirrored for team B).
const SPAWN_ZONE_W: Rect = Rect::new(1.0, 20.0, 11.0, 50.0);
const SPAWN_X: f32 = 6.0;
const SPAWN_YS: [f32; 8] = [23.0, 27.0, 31.0, 35.0, 39.0, 43.0, 47.0, 25.0];

/// Free-for-all spawn points (west half; each is mirrored for the east): design x, y and the yaw it faces (degrees,
/// 0 = east). Spread over every part of the map instead of the two team ends: the warehouse floor and its flank
/// alley, the yard's lanes, the pockets under the crane, the north lane and the quay. Each stands on the ground clear
/// of every stack, rack and of the crane's moving legs and boxes. The middle ones (x = [`AXIS`]) are their own mirror.
const FFA_W: [(f32, f32, f32); 10] = [
    // the warehouse: between the racks, and the flank alley behind it
    (40.0, 10.5, 0.0),
    (40.0, 2.0, 0.0),
    // the south yard by the pallets (inside the truck lane's turn, off its path), the west yard's alleys
    (22.5, 14.2, 0.0),
    (24.0, 33.0, 0.0),
    (31.5, 41.0, 0.0),
    // under the crane, west of the tower
    (44.5, 33.0, 0.0),
    // the north lane, the quay
    (22.0, 48.5, 0.0),
    (26.0, 59.5, 0.0),
    (47.5, 57.0, 270.0),
    // the west end, by the spawn screen
    (8.5, 33.0, 0.0),
];
const FFA_MID: [(f32, f32, f32); 4] = [
    // the warehouse's middle, north and south of the crates
    (AXIS, 14.5, 0.0),
    (AXIS, 6.5, 180.0),
    // the crane: south of the loading ramp, and the pocket between the middle box's spots
    (AXIS, 23.5, 90.0),
    (AXIS, 42.9, 0.0),
];

/// Harbour Yard's free-for-all spawn points (see [`FFA_W`]): 24 of them, for anyone.
pub fn ffa_spawns() -> Vec<SpawnPoint> {
    let mut v = Vec::with_capacity(FFA_W.len() * 2 + FFA_MID.len());
    for &(x, y, yaw) in &FFA_W {
        v.push(SpawnPoint { pos: design(x, y, 0.0), yaw: design_yaw(yaw), team: None });
        // mirrored: east becomes west, north and south stay
        v.push(SpawnPoint { pos: design(2.0 * AXIS - x, y, 0.0), yaw: design_yaw(180.0 - yaw), team: None });
    }
    for &(x, y, yaw) in &FFA_MID {
        v.push(SpawnPoint { pos: design(x, y, 0.0), yaw: design_yaw(yaw), team: None });
    }
    v
}

/// The forklift left by the gatehouse (west; mirrored), facing the middle: its body (to the top of its guard), and
/// the low box in front of it with its forks and the pallet load on them.
const FORKLIFT_W: (Rect, f32) = (Rect::new(11.6, 55.35, 14.1, 56.65), 2.1);
const FORK_LOAD_W: (Rect, f32) = (Rect::new(14.1, 55.35, 15.3, 56.65), 1.35);

fn bollards_w() -> impl Iterator<Item = Rect> {
    (0..6).map(|k| {
        let x = 6.0 + 8.0 * k as f32;
        Rect::new(x - 0.3, QUAY_EDGE - 1.2, x + 0.3, QUAY_EDGE - 0.6)
    })
}

/// Low cover pieces on the quay and in the yard (west half; mirrored): rect, height, look.
const COVER_W: [(Rect, f32, L); 4] = [
    // jersey barriers
    (Rect::new(24.0, 57.0, 28.0, 57.6), 0.9, L::Concrete),
    (Rect::new(44.0, 51.0, 44.6, 55.0), 0.9, L::Concrete),
    // pallets
    (Rect::new(30.0, 52.5, 32.0, 54.5), 1.4, L::Prop),
    // in the south-west yard, inside the truck lane's turn (it was in the lane, DIRECTION_LOG 54)
    (Rect::new(22.0, 10.7, 24.0, 12.7), 1.2, L::Prop),
];

// ---------------------------------------------------------------- what the art draws
/// What a drawn brush is, for the art kit (`val_etf` `harbour`), which draws each piece in its collision box: the
/// art and the collision cannot drift apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// The yard's surface: its look says asphalt, concrete apron, warehouse floor or a team's spawn zone.
    Ground,
    QuayWall,
    Water,
    /// A stack of containers, [`BOX_H`] each, lying along x (`true`) or y.
    Containers { along_x: bool },
    CraneLeg,
    CraneBeam,
    CraneTrolley,
    CraneCab,
    ShedWall,
    ShedRoof,
    Mezzanine,
    MezzRail,
    Stair,
    Rack,
    Crates,
    LoadingRamp,
    Bollard,
    Forklift,
    /// The yard crane's spreader (a scripted mover, [`crane`]).
    Spreader,
    /// The forks in front of a forklift and the pallet load on them.
    ForkLoad,
    /// A steel post under the mezzanine's front edge.
    MezzPost,
    Barrier,
    Pallets,
    GatehouseWall,
    GatehouseRoof,
}

/// One drawn brush: its role, look and Bevy-space box (a ramp rises toward `ramp`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub role: Role,
    pub look: L,
    pub min: Vec3,
    pub max: Vec3,
    pub ramp: Option<Vec3>,
}

/// What fills a hole in a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningKind {
    /// A roller door, rolled up: its drum box sits above the hole.
    Roller,
    Door,
    Window,
}

/// A hole in a wall (Bevy-space box through the wall), for its frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtOpening {
    pub kind: OpeningKind,
    pub min: Vec3,
    pub max: Vec3,
}

/// The art's view of the map.
#[derive(Debug, Clone, Default)]
pub struct HarbourArt {
    pub pieces: Vec<Piece>,
    pub openings: Vec<ArtOpening>,
}

/// Layout numbers the art needs beyond the pieces (design frame, metres).
pub mod dims {
    pub const SITE: (f32, f32, f32, f32) = (super::SITE.x0, super::SITE.y0, super::SITE.x1, super::SITE.y1);
    pub const AXIS: f32 = super::AXIS;
    pub const BOX_H: f32 = super::BOX_H;
    pub const BOX_W: f32 = super::BOX_W;
    pub const TWENTY: f32 = super::TWENTY;
    pub const QUAY_EDGE: f32 = super::QUAY_EDGE;
    pub const WATER_Z: f32 = super::WATER_Z;
    pub const CRANE_X: (f32, f32) = super::CRANE_X;
    pub const CRANE_Y: (f32, f32) = super::CRANE_Y;
    pub const CRANE_TOP: (f32, f32) = super::CRANE_TOP;
    pub const SHED: (f32, f32, f32, f32) = (super::SHED.x0, super::SHED.y0, super::SHED.x1, super::SHED.y1);
    pub const SHED_H: f32 = super::SHED_H;
    pub const CEILING: f32 = super::CEILING;
}

/// The builder plus the art's record of what each new brush is.
struct Kit {
    b: Builder,
    art: HarbourArt,
}

impl Kit {
    /// Run `f` and tag every solid brush it added with `role`.
    fn with(&mut self, role: Role, f: impl FnOnce(&mut Builder)) {
        let from = self.b.world.brushes.len();
        f(&mut self.b);
        for br in &self.b.world.brushes[from..] {
            if br.kind == BrushKind::Solid && br.look != L::Invisible {
                self.art.pieces.push(Piece { role, look: br.look, min: br.min, max: br.max, ramp: br.ramp });
            }
        }
    }

    fn solid(&mut self, role: Role, r: Rect, z0: f32, z1: f32, look: L) {
        self.with(role, |b| b.solid(r, z0, z1, look));
    }

    fn opening(&mut self, kind: OpeningKind, o: &Opening, t: f32) {
        let (min, max) = o.line.rect(o.a0, o.a1, t).bevy_box(o.z0, o.z1);
        self.art.openings.push(ArtOpening { kind, min, max });
    }
}

fn stacks(k: &mut Kit, s: &Stack) {
    k.solid(Role::Containers { along_x: s.along_x }, s.rect(), 0.0, s.top(), s.look);
}

fn tops(k: &mut Kit, s: &Stack) {
    let z0 = s.high as f32 * BOX_H;
    k.solid(Role::Containers { along_x: s.along_x }, s.rect(), z0, z0 + BOX_H, s.look);
}

fn ground(k: &mut Kit) {
    let mut g = FloorPlan::new(Rect::new(SITE.x0, SITE.y0, SITE.x1, QUAY_EDGE), L::Asphalt);
    // the quay apron is concrete, the spawn zones tinted, the warehouse floored
    g.patch(Rect::new(SITE.x0, 50.0, SITE.x1, QUAY_EDGE), L::Concrete);
    g.patch(SPAWN_ZONE_W, L::TeamA);
    g.patch(SPAWN_ZONE_W.mirror_x(AXIS), L::TeamB);
    g.patch(SHED, L::Floor);
    for &(r, look) in g.pieces() {
        k.solid(Role::Ground, r, GROUND_BOTTOM, 0.0, look);
    }
    // the quay wall and the water beyond it
    k.solid(Role::QuayWall, Rect::new(SITE.x0, QUAY_EDGE, SITE.x1, QUAY_EDGE + 0.6), GROUND_BOTTOM - 1.0, 0.0, L::Concrete);
    k.solid(Role::Water, Rect::new(SITE.x0, QUAY_EDGE + 0.6, SITE.x1, SITE.y1), GROUND_BOTTOM - 1.0, WATER_Z, L::Water);
    k.b.clip(Rect::new(SITE.x0, QUAY_EDGE, SITE.x1, QUAY_EDGE + 0.6), 0.0, CEILING);
}

// ---------------------------------------------------------------- the yard crane at work, and its trucks
/// The yard crane's loop: it shifts boxes in the yard and loads and unloads the trucks in the lane south of it
/// (DIRECTION_LOG 54). See [`crane`] and [`trucks`].
pub mod crane;
pub mod trucks;

fn warehouse(k: &mut Kit) {
    let rollers =
        [Opening::x(SHED.x0, ROLLER.0, ROLLER.1, 0.0, ROLLER.2), Opening::x(SHED.x1, ROLLER.0, ROLLER.1, 0.0, ROLLER.2)];
    let mut doors = vec![Opening::y(SHED.y1, MID_DOOR.0, MID_DOOR.1, 0.0, DOOR_H)];
    for &(a0, a1) in &SIDE_DOORS_W {
        let o = Opening::y(SHED.y1, a0, a1, 0.0, DOOR_H);
        // and the same in the back wall, onto the flank alley
        let back = Opening::y(SHED.y0, a0, a1, 0.0, DOOR_H);
        doors.extend([o, o.mirror_x(AXIS), back, back.mirror_x(AXIS)]);
    }
    let mut windows = vec![];
    for &(a0, a1) in &WINDOWS_W {
        let o = Opening::y(SHED.y1, a0, a1, WINDOW_Z.0, WINDOW_Z.1);
        windows.extend([o, o.mirror_x(AXIS)]);
    }
    for o in &rollers {
        k.opening(OpeningKind::Roller, o, SHED_WALL_T);
    }
    for o in &doors {
        k.opening(OpeningKind::Door, o, SHED_WALL_T);
    }
    for o in &windows {
        k.opening(OpeningKind::Window, o, SHED_WALL_T);
    }
    let openings: Vec<Opening> = rollers.iter().chain(&doors).chain(&windows).copied().collect();
    for w in box_walls(SHED, 0.0, SHED_H, SHED_WALL_T, L::CladClay) {
        k.with(Role::ShedWall, |b| b.wall(&w, &openings));
    }
    k.solid(Role::ShedRoof, SHED.grow(SHED_WALL_T / 2.0 + 0.4), SHED_H, SHED_H + SHED_ROOF_T, L::Roof);
    let (m, st) = (MEZZ_W, MEZZ_STAIR_W);
    // rails along the open edges: the front, up to the stair's head, and the side facing the shed
    let rails = [Rect::new(m.x0, m.y1 - 0.1, st.x0, m.y1), Rect::new(m.x1 - 0.1, m.y0, m.x1, m.y1 - 0.1)];
    for flip in [false, true] {
        let f = |r: Rect| if flip { r.mirror_x(AXIS) } else { r };
        k.solid(Role::Mezzanine, f(m), MEZZ_Z.0, MEZZ_Z.1, L::Metal);
        for r in rails {
            k.solid(Role::MezzRail, f(r), MEZZ_Z.1, MEZZ_Z.1 + 1.0, L::Metal);
        }
        for r in MEZZ_POSTS_W {
            k.solid(Role::MezzPost, f(r), 0.0, MEZZ_Z.0, L::Metal);
        }
        k.with(Role::Stair, |b| stair_slab(b, f(st), MEZZ_Z.1, Dir::South));
    }
    for r in RACKS_W {
        k.solid(Role::Rack, r, 0.0, RACK_H, L::Metal);
        k.solid(Role::Rack, r.mirror_x(AXIS), 0.0, RACK_H, L::Metal);
    }
    k.solid(Role::Crates, CRATES, 0.0, CRATES_H, L::Prop);
}

/// An open stair's collision: the ramp over `r` from the floor up to `top` toward `rise`, cut off `STAIR_SLAB`
/// under its slope, so it is a sloped slab with head room under its top end.
fn stair_slab(b: &mut Builder, r: Rect, top: f32, rise: Dir) {
    let (min, max) = r.bevy_box(0.0, top);
    let mut br = Brush::ramp(min, max, rise.bevy(), BrushKind::Solid).with_look(L::Metal);
    let slope = *br.planes.last().expect("a ramp has its slope plane");
    br.planes.push(Plane { normal: -slope.normal, dist: -(slope.dist - STAIR_SLAB * slope.normal.y) });
    b.world.push(br);
}

fn gatehouse(k: &mut Kit, r: Rect, door_x: f32) {
    let door = Opening::x(door_x, 54.0, 55.5, 0.0, 2.2);
    let window = Opening::y(r.y0, r.x0 + 2.0, r.x1 - 2.0, 1.0, 2.1);
    k.opening(OpeningKind::Door, &door, 0.25);
    k.opening(OpeningKind::Window, &window, 0.25);
    for w in box_walls(r, 0.0, GATEHOUSE_H, 0.25, L::Wall) {
        k.with(Role::GatehouseWall, |b| b.wall(&w, &[door, window]));
    }
    k.solid(Role::GatehouseRoof, r.grow(0.4), GATEHOUSE_H, GATEHOUSE_H + 0.25, L::Roof);
}

/// HARBOUR YARD.
pub fn harbour_yard() -> Level {
    build().0
}

/// HARBOUR YARD and what its art draws.
pub fn harbour_yard_art() -> (Level, HarbourArt) {
    build()
}

fn build() -> (Level, HarbourArt) {
    let mut k = Kit { b: Builder::default(), art: HarbourArt::default() };
    ground(&mut k);
    for s in WEST_STACKS.iter().chain([&QUAY_MID, &MID_TOWER, &MID_STEP]) {
        stacks(&mut k, s);
    }
    for s in &WEST_STACKS {
        stacks(&mut k, &s.mirror());
    }
    for s in &WEST_TOPS {
        tops(&mut k, s);
        tops(&mut k, &s.mirror());
    }
    k.with(Role::LoadingRamp, |b| b.ramp(MID_RAMP, 0.0, MID_STEP.top(), Dir::North, BrushKind::Solid, L::Metal));
    warehouse(&mut k);
    gatehouse(&mut k, GATEHOUSE_W, GATEHOUSE_W.x1);
    let east_gate = GATEHOUSE_W.mirror_x(AXIS);
    gatehouse(&mut k, east_gate, east_gate.x0);
    for r in bollards_w() {
        k.solid(Role::Bollard, r, 0.0, 0.6, L::Metal);
        k.solid(Role::Bollard, r.mirror_x(AXIS), 0.0, 0.6, L::Metal);
    }
    for (role, (r, h)) in [(Role::Forklift, FORKLIFT_W), (Role::ForkLoad, FORK_LOAD_W)] {
        k.solid(role, r, 0.0, h, L::Vehicle);
        k.solid(role, r.mirror_x(AXIS), 0.0, h, L::Vehicle);
    }
    for &(r, h, look) in &COVER_W {
        let role = match look {
            L::Concrete => Role::Barrier,
            _ => Role::Pallets,
        };
        k.solid(role, r, 0.0, h, look);
        k.solid(role, r.mirror_x(AXIS), 0.0, h, look);
    }
    // bounds and the ceiling
    let s = SITE;
    for r in [
        Rect::new(s.x0 - 1.0, s.y0 - 1.0, s.x0, s.y1 + 1.0),
        Rect::new(s.x1, s.y0 - 1.0, s.x1 + 1.0, s.y1 + 1.0),
        Rect::new(s.x0, s.y0 - 1.0, s.x1, s.y0),
        Rect::new(s.x0, s.y1, s.x1, s.y1 + 1.0),
    ] {
        k.b.clip(r, GROUND_BOTTOM, CEILING);
    }
    k.b.clip(s, CEILING, CEILING + 1.0);

    let mut spawns = Vec::with_capacity(SPAWN_YS.len() * 2);
    for (i, &y) in SPAWN_YS.iter().enumerate() {
        // the last one stands a step back, between two others
        let x = if i == SPAWN_YS.len() - 1 { SPAWN_X - 3.0 } else { SPAWN_X };
        spawns.push(SpawnPoint { pos: design(x, y, 0.0), yaw: design_yaw(0.0), team: Some(Team::A) });
        spawns.push(SpawnPoint { pos: design(2.0 * AXIS - x, y, 0.0), yaw: design_yaw(180.0), team: Some(Team::B) });
    }
    let Kit { b, art } = k;
    let level = Level { name: MAP_ID.into(), world: b.finish(), ziplines: vec![], spawns, kill_y: KILL_Y, doors: vec![] };
    level.world.set_scripted(crane::brushes_at(0, 60.0).0, vec![]);
    (level, art)
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{assert_spawns_grounded, assert_walks_away, surface_below};
    use super::*;
    use crate::movement::MoveState;

    fn all_stacks() -> Vec<Stack> {
        let mut v: Vec<Stack> = WEST_STACKS.to_vec();
        v.extend(v.clone().iter().map(Stack::mirror));
        v.extend([QUAY_MID, MID_TOWER, MID_STEP]);
        v
    }

    #[test]
    fn it_is_about_twice_showhome_v3() {
        // Showhome v3's TDM bounds are 76.3 m x 47.45 m
        let ratio = (SITE.x1 - SITE.x0) * (SITE.y1 - SITE.y0) / (76.3 * 47.45);
        assert!((1.8..2.3).contains(&ratio), "{ratio}");
    }

    #[test]
    fn spawns_stand_on_the_ground_one_per_team_side() {
        let level = harbour_yard();
        assert_spawns_grounded(&level);
        let a = level.spawns.iter().filter(|s| s.team == Some(Team::A)).count();
        let b = level.spawns.iter().filter(|s| s.team == Some(Team::B)).count();
        assert!(a >= 8 && a == b, "{a} / {b}");
        for s in &level.spawns {
            let west = s.pos.x < AXIS;
            assert_eq!(west, s.team == Some(Team::A), "team A spawns west, B east: {s:?}");
        }
    }

    #[test]
    fn every_spawn_can_walk_out() {
        let level = harbour_yard();
        for s in &level.spawns {
            let st = MoveState::spawn(s.pos, 1.6);
            assert_walks_away(&level, st, s.yaw);
        }
    }

    #[test]
    fn free_for_all_points_are_grounded_spread_out_and_walk_out() {
        let mut level = harbour_yard();
        let ffa = ffa_spawns();
        assert!((16..=24).contains(&ffa.len()), "{}", ffa.len());
        assert_eq!(super::super::ffa_spawns(MAP_ID), Some(ffa.clone()));
        assert!(ffa.iter().all(|s| s.team.is_none()));
        level.spawns = ffa.clone();
        assert_spawns_grounded(&level);
        for s in &ffa {
            assert_walks_away(&level, MoveState::spawn(s.pos, 1.6), s.yaw);
        }
        // apart from each other, and over the whole map: both halves, the warehouse, the quay and the crane's middle
        for (i, a) in ffa.iter().enumerate() {
            for b in &ffa[i + 1..] {
                assert!(a.pos.distance(b.pos) >= 6.0, "{a:?} and {b:?} are too close");
            }
        }
        let at = |s: &SpawnPoint| (s.pos.x, -s.pos.z);
        let count = |f: &dyn Fn(f32, f32) -> bool| ffa.iter().filter(|s| f(at(s).0, at(s).1)).count();
        assert_eq!(count(&|x, _| x < AXIS - 1.0), count(&|x, _| x > AXIS + 1.0), "mirrored");
        assert!(count(&|x, y| SHED.grow(-0.5).overlaps(&Rect::new(x, y, x + 0.01, y + 0.01))) >= 4, "the warehouse");
        assert!(count(&|_, y| y > 50.0) >= 4, "the quay");
        assert!(count(&|x, y| (x - AXIS).abs() < 12.0 && (20.0..50.0).contains(&y)) >= 4, "the crane");
        assert!(count(&|x, _| !(12.0..93.0).contains(&x)) <= 2, "not bunched at the team ends");
    }

    #[test]
    fn the_crane_and_its_trucks_never_move_onto_a_spawn() {
        // the crane, and the trucks in the lane under it (DIRECTION_LOG 54): never onto a free-for-all point or a
        // team spawn, across their whole loop
        let level = harbour_yard();
        let mut spawns = ffa_spawns();
        spawns.extend(level.spawns.iter().cloned());
        let half = Vec3::new(0.32, 0.9, 0.32);
        let hz = 4.0;
        let period_ticks = (crane::period() * hz).round() as u32;
        for tick in 0..period_ticks {
            level.world.set_scripted(crane::brushes_at(tick, hz).0, vec![]);
            for s in &spawns {
                let c = s.pos + Vec3::Y * (half.y + 0.02);
                assert!(level.world.box_free(c, half), "the crane or a truck is on {s:?} at tick {tick} ({hz} Hz)");
            }
        }
        level.pose_scripted(0, 120.0);
    }

    #[test]
    fn containers_do_not_overlap_each_other_or_the_crane_legs() {
        let mut rects: Vec<(String, Rect)> =
            all_stacks().iter().enumerate().map(|(i, s)| (format!("stack {i} {s:?}"), s.rect())).collect();
        let (x0, x1) = CRANE_X;
        let (y0, y1) = CRANE_Y;
        for (x, y) in [(x0, y0), (x1 - CRANE_LEG, y0), (x0, y1 - CRANE_LEG), (x1 - CRANE_LEG, y1 - CRANE_LEG)] {
            rects.push((format!("crane leg {x},{y}"), Rect::new(x, y, x + CRANE_LEG, y + CRANE_LEG)));
        }
        rects.push(("warehouse".into(), SHED));
        for (i, (na, a)) in rects.iter().enumerate() {
            for (nb, b) in &rects[i + 1..] {
                assert!(!a.overlaps(b), "{na} overlaps {nb}");
            }
            assert!(a.x0 >= SITE.x0 && a.x1 <= SITE.x1 && a.y0 >= SITE.y0 && a.y1 <= QUAY_EDGE, "{na} leaves the site");
        }
    }

    #[test]
    fn the_containers_on_top_stand_on_containers() {
        for s in WEST_TOPS {
            let r = s.rect();
            let below = all_stacks().into_iter().find(|t| t.top() == s.high as f32 * BOX_H && {
                let tr = t.rect();
                tr.x0 <= r.x0 + 1e-3 && tr.x1 >= r.x1 - 1e-3 && tr.y0 <= r.y0 + 1e-3 && tr.y1 >= r.y1 - 1e-3
            });
            assert!(below.is_some(), "{s:?} floats");
        }
    }

    #[test]
    fn the_crane_beams_are_high_ground_and_the_tower_is_a_jet_away() {
        let level = harbour_yard();
        let beam = surface_below(&level, design(CRANE_X.0 + CRANE_LEG / 2.0, 30.0, 20.0));
        assert!((beam - CRANE_TOP.1).abs() < 0.01, "{beam}");
        let tower = surface_below(&level, design(AXIS, MID_TOWER.y + 1.0, 20.0));
        assert!((tower - MID_TOWER.top()).abs() < 0.01, "{tower}");
        assert!(CRANE_TOP.1 - tower < 4.0, "the beams are a short jet from the tower");
    }

    #[test]
    fn the_quay_edge_holds_players_in() {
        let level = harbour_yard();
        // walking north off the quay ends at the edge, above the water
        let from = design(20.0, QUAY_EDGE - 2.0, 0.0);
        let end = super::super::test_util::walk(&level, from, design_yaw(90.0), 3.0);
        let y = -end.z;
        assert!(y < QUAY_EDGE + 0.01, "fell in at y {y}");
        assert!(y > QUAY_EDGE - 1.0, "stopped short of the edge at y {y}");
        assert!(end.y > -0.5, "dropped off the quay to {}", end.y);
    }

    #[test]
    fn every_drawn_brush_has_a_piece_of_art() {
        let (level, art) = harbour_yard_art();
        let drawn: Vec<_> = level.world.brushes.iter().filter(|b| b.look != L::Invisible).collect();
        assert_eq!(drawn.len(), art.pieces.len(), "every visible brush is tagged once");
        for (b, p) in drawn.iter().zip(&art.pieces) {
            assert_eq!((b.min, b.max, b.look), (p.min, p.max, p.look));
        }
        let count = |r: Role| art.pieces.iter().filter(|p| p.role == r).count();
        assert_eq!(count(Role::CraneLeg) + count(Role::CraneBeam) + count(Role::CraneCab), 0, "the whole crane moves: scripted movers");
        assert_eq!(art.openings.iter().filter(|o| o.kind == OpeningKind::Roller).count(), 2);
        assert!(art.openings.iter().all(|o| o.min.cmplt(o.max).all()));
    }

    #[test]
    fn the_mezzanine_stair_climbs_to_the_deck_with_head_room_under_its_top() {
        let level = harbour_yard();
        let x = (MEZZ_STAIR_W.x0 + MEZZ_STAIR_W.x1) / 2.0;
        for flip in [false, true] {
            let x = if flip { 2.0 * AXIS - x } else { x };
            // up the stair from its foot, south onto the deck
            let end = super::super::test_util::walk(&level, design(x, MEZZ_STAIR_W.y1 + 1.0, 0.0), design_yaw(270.0), 4.0);
            assert!((end.y - MEZZ_Z.1).abs() < 0.05, "climbed to {} at y {}", end.y, -end.z);
            // under the deck, north under the stair's top end: the slab leaves head room
            let end = super::super::test_util::walk(&level, design(x, MEZZ_W.y0 + 1.0, 0.0), design_yaw(90.0), 1.2);
            assert!(end.y.abs() < 0.05 && -end.z > MEZZ_STAIR_W.y0 + 1.0, "stopped at y {} z {}", -end.z, end.y);
            // and the stair stays clear of the roller door and the racks
            let st = if flip { MEZZ_STAIR_W.mirror_x(AXIS) } else { MEZZ_STAIR_W };
            for r in RACKS_W {
                assert!(!st.overlaps(&r.mirror_x(AXIS)) && !st.overlaps(&r), "{st:?} hits a rack");
            }
        }
        assert!(MEZZ_W.y1 <= ROLLER.0, "the deck stays out of the roller doorway");
    }

    #[test]
    fn the_crane_loop_comes_round_and_nothing_jumps() {
        let period = crane::period();
        assert!((180.0..600.0).contains(&period), "{period}");
        let a = crane::pose(0.0);
        let b = crane::pose(period - 1e-3);
        assert!((a.gantry_x - b.gantry_x).abs() < 0.01 && (a.trolley_y - b.trolley_y).abs() < 0.01, "{a:?} {b:?}");
        assert!((a.hoist - b.hoist).abs() < 0.01);
        for k in 0..3 {
            assert!(a.boxes[k].distance(b.boxes[k]) < 0.01, "box {k}: {a:?} {b:?}");
        }
        assert_eq!(a.gantry_x, AXIS, "at rest it stands where CRANE_X draws it");
        // at 60 Hz nothing moves more than a few centimetres a tick: a player on it rides it step by step
        let dt = 1.0 / 60.0;
        let mut prev = a;
        let mut t = dt;
        let mut seen = [[false; 2]; 3];
        while t < period * 1.05 {
            let p = crane::pose(t);
            assert!((p.gantry_x - prev.gantry_x).abs() < 0.05, "the gantry jumps at {t}");
            assert!((p.trolley_y - prev.trolley_y).abs() < 0.05, "trolley jumps at {t}");
            assert!((p.hoist - prev.hoist).abs() < 0.05, "spreader jumps at {t}");
            for k in 0..3 {
                // a box that goes onto a truck or comes off one changes hands with the truck's (crane::trucks)
                let away = p.away(k) || prev.away(k);
                assert!(away || p.boxes[k].distance(prev.boxes[k]) < 0.05, "box {k} jumps at {t}");
                let b = p.boxes[k];
                let hung = (b - Vec3::new(p.gantry_x, p.trolley_y, p.hoist)).length() < 1e-4;
                let spot = crane::SPOTS[k].iter().position(|y| (b - Vec3::new(crane::STOPS[k], *y, BOX_H)).length() < 1e-4);
                assert!(hung || spot.is_some() || p.away(k), "box {k} floats at {t}: {b}");
                if let Some(i) = spot {
                    seen[k][i] = true;
                }
                // a box only hangs while the gantry stands at its stop
                assert!(!hung || (p.gantry_x - crane::STOPS[k]).abs() < 1e-3, "box {k} is dragged off its stop at {t}");
            }
            assert!(p.hoist >= BOX_H - 1e-4 && p.hoist <= crane::HOIST_HIGH + 1e-4, "the spreader at {t}");
            prev = p;
            t += dt;
        }
        assert_eq!(seen, [[true; 2]; 3], "every box is shifted both ways");
        // the gantry visits every stop
        for x in crane::STOPS {
            assert!((0..400).any(|i| (crane::pose(period * i as f32 / 400.0).gantry_x - x).abs() < 1e-3), "never at {x}");
        }
    }

    #[test]
    fn the_crane_never_runs_into_the_yard() {
        let level = harbour_yard();
        let solid: Vec<&Brush> = level.world.brushes.iter().filter(|b| b.blocks_players() && b.look != L::Invisible).collect();
        let period = crane::period();
        let mut t = 0.0;
        while t < period {
            let p = crane::pose(t);
            let pieces = crane::pieces(&p);
            assert_eq!(pieces.len(), crane::PIECES);
            for (i, m) in crane::brushes(&p).iter().enumerate() {
                // shrunk a little: the legs and the boxes stand on the ground, the trolley on the beams
                let (lo, hi) = (m.min + Vec3::splat(0.02), m.max - Vec3::splat(0.02));
                for s in &solid {
                    let apart = hi.cmplt(s.min).any() || lo.cmpgt(s.max).any();
                    assert!(apart, "at {t} s the crane's {:?} {:?}..{:?} runs into {:?}..{:?}", pieces[i].0, m.min, m.max, s.min, s.max);
                }
            }
            // the cab, the spreader and the boxes never meet each other (a box only touches the spreader it hangs on)
            let (cab, spreader) = (&pieces[9], &pieces[10]);
            for (k, b) in pieces[11..].iter().enumerate() {
                let meets = |o: &(Role, Vec3, Vec3)| (b.2 - Vec3::splat(0.02)).cmpgt(o.1).all() && (b.1 + Vec3::splat(0.02)).cmplt(o.2).all();
                assert!(!meets(cab), "the cab hits box {k} at {t}");
                assert!(!meets(spreader), "the spreader sinks into box {k} at {t}");
            }
            t += 0.25;
        }
        assert!(crane::HOIST_CARRY - BOX_H >= 4.0, "a box on the move hangs above a jetting player's head");
        assert!(crane::HOIST_HIGH > MID_TOWER.top() + 1.0, "the spreader runs empty over the tower");
    }

    #[test]
    fn the_crane_box_is_collision_that_moves_with_the_tick() {
        let level = harbour_yard();
        let hz = 120.0;
        let y = crane::SPOTS[1][0];
        // a shot along the yard at chest height through the middle box's first spot
        let (from, to) = (design(45.0, y, 1.3), design(65.0, y, 1.3));
        let hit_at = |tick: u32| {
            level.pose_scripted(tick, hz);
            let t = level.world.trace_box(from, to, Vec3::ZERO);
            t.hit().then(|| t.end.x)
        };
        let x = hit_at(0).expect("the middle box on its first spot stops the shot");
        assert!((x - (AXIS - TWENTY / 2.0)).abs() < 0.05, "{x}");
        // later the crane has shifted it to its other spot
        let moved = (0..200)
            .map(|i| crane::period() * i as f32 / 200.0)
            .find(|t| (crane::pose(*t).boxes[1].y - crane::SPOTS[1][1]).abs() < 1e-3)
            .expect("the middle box is shifted");
        assert_eq!(hit_at((moved * hz) as u32 + 1), None, "the box has gone from the first spot");
        // the same tick always gives the same place, however long the session has run
        let period_ticks = (crane::period() * hz).round() as u32;
        assert_eq!(crane::secs(7, 0.0, hz), crane::secs(7 + 1000 * period_ticks, 0.0, hz));
        level.pose_scripted(0, hz);
    }

    #[test]
    fn a_player_under_the_lowering_box_is_pushed_out() {
        let level = harbour_yard();
        // the middle box half-way down onto its second spot: a standing player there is inside it
        let half = Vec3::new(0.35, 0.9, 0.35);
        let y = crane::SPOTS[1][1];
        let mut p = crane::pose(0.0);
        p.trolley_y = y;
        p.hoist = BOX_H + 1.0;
        p.boxes[1] = Vec3::new(AXIS, y, BOX_H + 1.0);
        level.world.set_scripted(crane::brushes(&p), vec![]);
        let c = design(AXIS + 1.0, y + 0.3, 0.0) + Vec3::Y * half.y;
        let push = level.world.push_out(c, half, 0.4).expect("a way out");
        assert!(push.y.abs() < 0.5 && push.length() < 2.0, "{push}");
        level.pose_scripted(0, 120.0);
    }

    #[test]
    fn a_player_standing_on_the_gantry_rides_it() {
        use crate::GameData;
        use crate::input::InputFrame;
        use crate::movement::{MoveModifiers, step};
        let level = harbour_yard();
        let data = GameData::embedded();
        let mods = MoveModifiers::unarmored(&data);
        let hz = 60.0;
        // the first time the gantry drives off from the middle stop
        let legs = crane::legs();
        let mut t0 = 0.0;
        let drive = legs
            .iter()
            .find(|l| {
                let found = l.gantry.0 != l.gantry.1;
                if !found {
                    t0 += l.secs;
                }
                found
            })
            .copied()
            .expect("the gantry drives");
        let tick0 = (t0 * hz).ceil() as u32;
        level.pose_scripted(tick0, hz);
        // stand on the west beam, half-way along it
        let start_x = crane::pose(tick0 as f32 / hz).gantry_x - AXIS + CRANE_X.0 + CRANE_LEG / 2.0;
        let mut st = MoveState::spawn(design(start_x, 34.0, CRANE_TOP.1 + 0.02), data.movement.jetpack.fuel_s);
        let idle = InputFrame::default();
        for i in 1..=(drive.secs * hz) as u32 {
            level.pose_scripted(tick0 + i, hz);
            step(&data, &level, &mut st, &idle, &mods, 1.0 / hz);
        }
        let end = crane::pose((tick0 + (drive.secs * hz) as u32) as f32 / hz);
        let rode = st.pos.x - start_x;
        let went = end.gantry_x - crane::pose(tick0 as f32 / hz).gantry_x;
        assert!(went.abs() > 10.0, "{went}");
        assert!((rode - went).abs() < 0.3, "the gantry went {went} m, the player rode {rode} m");
        assert!((st.pos.y - CRANE_TOP.1).abs() < 0.05, "still on the beam: {}", st.pos.y);
        level.pose_scripted(0, hz);
    }

    #[test]
    fn it_is_built_by_name() {
        assert_eq!(super::super::by_name(MAP_ID).unwrap().name, MAP_ID);
    }
}
