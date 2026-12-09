//! RIMEWELL's buildings, cover and layer changes as brushes, each tagged with what it is ([`Role`]) so the art kit
//! (`val_etf` `new_maps::rimewell`) draws every piece in exactly its collision box, as Harbour Yard does.
//!
//! Heights are design z (the shelf at 12, the sea ice at 0). Floors that stand on the ground sit 0.2 m above it so
//! no drawn face lies in the terrain's plane.

use super::data::{Data, FillKind};
use super::ground::{self, SHELF};
use crate::maps::{Builder, Dir, FloorPlan, Opening, Rect, WallDef, box_walls};
use crate::movement::collision::{BrushKind, Look as L};
use glam::Vec3;

/// Which building a wall, floor, roof or stair belongs to (the art paints by it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bldg {
    DrillHouse,
    Doghouse,
    Module,
    Tube,
    PowerHall,
    CatBarn,
    MetHut,
    /// The Old Hatch: the first hut of year 95, buried in the Drift Line's bank.
    OldHut,
    BalloonShed,
    Dome,
    Tower,
    Hangar,
    Plane,
    Superstructure,
    Bridge,
    Hull,
    /// The Z3 mast's platform on the cliff top.
    Platform,
}

/// What a drawn brush is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Floor(Bldg),
    Wall(Bldg),
    Roof(Bldg),
    /// A stair flight (a solid wedge rising toward its `ramp`).
    Stair(Bldg),
    /// A stair's landing block.
    Landing(Bldg),
    /// The drill house's raised concrete base.
    DrillBase,
    DerrickLeg,
    Crown,
    MonkeyBoard,
    Drawworks,
    WellCap,
    PipeRack,
    /// Snow berms (the brine pits', the fuel farm's).
    Berm,
    Stilt,
    Generator,
    Breaker,
    Stack,
    /// One of a fuel tank's three crossing boxes (the art draws the round tank once, on its `Tank(true)` core box).
    Tank(bool),
    Snowcat,
    Workbench,
    Pallets,
    Rack,
    Furniture,
    Catwalk,
    Railing,
    Mast,
    Dish,
    Console,
    DomeShell,
    Hut,
    HangarDoor,
    Tug,
    Bladder,
    Wing,
    Engine,
    Nose,
    TailCone,
    Fin,
    HatchCover,
    Bulwark,
    Bow,
    DeckCrane,
    /// Pressure-ridge blocks, ice steps, the bow ridge.
    IceBlock,
    /// Snow drifts across the skiway and on the shelf (low cover).
    Drift,
    Boulder,
    /// A slatted wind fence on posts (the fill's open-snow cover).
    WindFence,
    /// Racks of spare tyres and of spare tracks (the Cat Barn's).
    TyreRack,
    TrackRack,
    /// A steel post (the Cat Barn mezzanine's).
    Column,
    /// The fill's workshop and cargo pieces (see `data::FillKind`).
    Winch,
    CargoNet,
    ToolCart,
    EngineStand,
    WingPanel,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpeningKind {
    Door,
    Window,
    Roller,
}

/// A hole in a wall (Bevy-space box through the wall), for its frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtOpening {
    pub kind: OpeningKind,
    pub bldg: Bldg,
    pub min: Vec3,
    pub max: Vec3,
}

/// The art's view of the map's brushes.
#[derive(Debug, Clone, Default)]
pub struct RimeArt {
    pub pieces: Vec<Piece>,
    pub openings: Vec<ArtOpening>,
}

pub(super) struct Kit {
    pub b: Builder,
    pub art: RimeArt,
}

impl Kit {
    pub fn new() -> Self {
        Self { b: Builder::default(), art: RimeArt::default() }
    }

    /// Run `f` and tag every visible solid brush it added with `role`.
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

    fn ramp(&mut self, role: Role, r: Rect, z0: f32, z1: f32, rise: Dir, look: L) {
        self.with(role, |b| b.ramp(r, z0, z1, rise, BrushKind::Solid, look));
    }

    fn opening(&mut self, kind: OpeningKind, bldg: Bldg, o: &Opening, t: f32) {
        let (min, max) = o.line.rect(o.a0, o.a1, t).bevy_box(o.z0, o.z1);
        self.art.openings.push(ArtOpening { kind, bldg, min, max });
    }

    /// The four walls round `r` (centred on its edges) with `holes` cut, each hole recorded for the art.
    fn walls(&mut self, bldg: Bldg, r: Rect, z0: f32, z1: f32, t: f32, look: L, holes: &[(OpeningKind, Opening)]) {
        for (kind, o) in holes {
            self.opening(*kind, bldg, o, t);
        }
        let cut: Vec<Opening> = holes.iter().map(|(_, o)| *o).collect();
        for w in box_walls(r, z0, z1, t, look) {
            self.with(Role::Wall(bldg), |b| b.wall(&w, &cut));
        }
    }

    /// A slab over `r` with `holes` cut out of it.
    fn slab(&mut self, role: Role, r: Rect, z0: f32, z1: f32, look: L, holes: &[Rect]) {
        let mut plan = FloorPlan::new(r, look);
        for h in holes {
            plan.cut(*h);
        }
        for &(p, l) in plan.pieces() {
            self.solid(role, p, z0, z1, l);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the drill

/// The drill house (MAP.md 5): on a 4 m concrete base, the drill floor at 16, walls to 24, a walkable roof.
pub(crate) const DRILL_HOUSE: Rect = Rect::new(450.0, 395.0, 520.0, 452.0);
pub const DRILL_FLOOR: f32 = 16.0;
pub const DRILL_ROOF: (f32, f32) = (24.0, 24.4);
/// The derrick over the shaft at the house's north end: its legs' square, their top, the crown.
pub(crate) const DERRICK: Rect = Rect::new(479.0, 434.0, 491.0, 446.0);
pub const DERRICK_TOP: f32 = 46.0;
pub const CROWN_TOP: f32 = 47.5;
/// The monkey board (z 34) and the stair flights up to it from the roof.
pub(crate) const MONKEY_BOARD: Rect = Rect::new(491.0, 429.0, 499.5, 436.0);
pub const MONKEY_Z: f32 = 34.0;

fn drill(k: &mut Kit) {
    let h = DRILL_HOUSE;
    let f = DRILL_FLOOR;
    k.solid(Role::DrillBase, h, 10.5, f, L::Concrete);
    let door = |o| (OpeningKind::Door, o);
    let window = |o| (OpeningKind::Window, o);
    let holes = [
        door(Opening::y(h.y1, 464.5, 468.5, f, f + 3.0)),
        door(Opening::y(h.y0, 483.0, 487.0, f, f + 3.0)),
        door(Opening::x(h.x0, 420.0, 424.0, f, f + 3.0)),
        (OpeningKind::Roller, Opening::x(h.x1, 404.0, 418.0, f, f + 5.0)),
        window(Opening::x(h.x0, 400.0, 408.0, 18.0, 20.0)),
        window(Opening::x(h.x0, 432.0, 444.0, 18.0, 20.0)),
        window(Opening::x(h.x1, 428.0, 440.0, 18.5, 20.5)),
        window(Opening::y(h.y0, 495.0, 510.0, 18.5, 20.5)),
        window(Opening::y(h.y1, 495.0, 512.0, 18.5, 20.5)),
    ];
    k.walls(Bldg::DrillHouse, h, f, DRILL_ROOF.0, 0.4, L::Wall, &holes);
    k.slab(Role::Roof(Bldg::DrillHouse), h.grow(0.2), DRILL_ROOF.0, DRILL_ROOF.1, L::Roof, &[DERRICK]);
    // the derrick: four legs through the roof's hole, the crown on top
    let d = DERRICK;
    let l = 0.8;
    for (x, y) in [(d.x0, d.y0), (d.x1 - l, d.y0), (d.x0, d.y1 - l), (d.x1 - l, d.y1 - l)] {
        k.solid(Role::DerrickLeg, Rect::new(x, y, x + l, y + l), f, DERRICK_TOP, L::Metal);
    }
    k.solid(Role::Crown, d, DERRICK_TOP, CROWN_TOP, L::Metal);
    // up from the roof to the monkey board: a flight north, a landing, a flight back south
    let r = DRILL_ROOF.1;
    k.ramp(Role::Stair(Bldg::DrillHouse), Rect::new(493.0, 436.0, 495.0, 443.0), r, 29.0, Dir::North, L::Metal);
    k.solid(Role::Landing(Bldg::DrillHouse), Rect::new(493.0, 443.0, 497.5, 447.0), r, 29.0, L::Metal);
    k.ramp(Role::Stair(Bldg::DrillHouse), Rect::new(495.5, 436.0, 497.5, 443.0), 29.0, MONKEY_Z, Dir::South, L::Metal);
    k.solid(Role::MonkeyBoard, MONKEY_BOARD, MONKEY_Z - 0.3, MONKEY_Z, L::Metal);
    // inside: the draw-works, the well cap over the shaft (the lift and the Brine Hall come later), the doghouse
    k.solid(Role::Drawworks, Rect::new(494.0, 437.0, 502.0, 445.0), f, f + 2.5, L::Metal);
    k.solid(Role::WellCap, Rect::new(483.5, 438.5, 486.5, 441.5), f, f + 0.5, L::Metal);
    let dog = Rect::new(452.0, 397.0, 464.0, 405.0);
    let dog_holes = [
        door(Opening::y(dog.y1, 456.0, 458.5, f, f + 2.2)),
        window(Opening::x(dog.x1, 399.0, 403.0, f + 1.0, f + 2.4)),
    ];
    k.walls(Bldg::Doghouse, dog, f, f + 3.0, 0.2, L::Wall, &dog_holes);
    k.solid(Role::Roof(Bldg::Doghouse), dog.grow(0.1), f + 3.0, f + 3.2, L::Roof);
    // the stairs up the base to the doors (4 m)
    let st = Role::Stair(Bldg::DrillHouse);
    k.ramp(st, Rect::new(464.0, 452.2, 469.0, 458.2), SHELF, f, Dir::South, L::Concrete);
    k.ramp(st, Rect::new(482.0, 388.8, 488.0, 394.8), SHELF, f, Dir::North, L::Concrete);
    k.ramp(st, Rect::new(443.8, 419.0, 449.8, 425.0), SHELF, f, Dir::East, L::Concrete);
    k.ramp(st, Rect::new(520.2, 404.0, 532.2, 418.0), SHELF, f, Dir::West, L::Concrete);
    // the outside stair to the roof at the south-west corner: north to south up the west wall, a landing, east
    // along the south wall
    k.ramp(st, Rect::new(446.0, 398.0, 449.8, 412.0), SHELF, 18.0, Dir::South, L::Metal);
    k.solid(Role::Landing(Bldg::DrillHouse), Rect::new(444.0, 392.6, 449.8, 398.0), SHELF - 0.5, 18.0, L::Metal);
    k.ramp(st, Rect::new(449.8, 390.8, 466.0, 394.6), 18.0, DRILL_ROOF.1, Dir::East, L::Metal);
    // the pad: the pipe rack (waist cover), the brine pits' berms
    for r in [Rect::new(430.0, 387.0, 480.0, 389.0), Rect::new(490.0, 387.0, 580.0, 389.0)] {
        k.solid(Role::PipeRack, r, SHELF - 0.3, SHELF + 1.2, L::Metal);
    }
    for r in [
        Rect::new(530.0, 418.0, 578.0, 420.0),
        Rect::new(530.0, 440.0, 578.0, 442.0),
        Rect::new(530.0, 420.0, 532.0, 440.0),
        Rect::new(576.0, 420.0, 578.0, 440.0),
        Rect::new(552.0, 420.0, 556.0, 440.0),
    ] {
        k.solid(Role::Berm, r, 10.8, SHELF + 1.0, L::Snow);
    }
}

// ---------------------------------------------------------------------------------------------- the Stilts

/// The Stilts' floors (on stilts over the Undercroft), wall tops and roofs.
pub const MODULE_FLOOR: (f32, f32) = (15.0, 15.5);
pub const MODULE_ROOF: (f32, f32) = (19.0, 19.3);
pub const TUBE_ROOF: (f32, f32) = (18.5, 18.8);
const MODULE_T: f32 = 0.2;

/// A module: its name, footprint, its outside door (the wall it is in, the span along it) and the stair's rect and
/// the way it rises.
pub(crate) struct Module {
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub rect: Rect,
    door: Opening,
    stair: (Rect, Dir),
}

pub(crate) const MODULES: [Module; 6] = [
    Module {
        name: "Mess",
        rect: Rect::new(318.0, 505.0, 326.0, 529.0),
        door: Opening { line: crate::maps::Line::X(318.0), a0: 516.0, a1: 517.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(312.9, 515.8, 317.9, 517.8), Dir::East),
    },
    Module {
        name: "Lab",
        rect: Rect::new(428.0, 505.0, 436.0, 529.0),
        door: Opening { line: crate::maps::Line::X(436.0), a0: 516.0, a1: 517.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(436.1, 515.8, 441.1, 517.8), Dir::West),
    },
    Module {
        name: "Dorm A",
        rect: Rect::new(340.0, 548.0, 364.0, 556.0),
        door: Opening { line: crate::maps::Line::Y(556.0), a0: 351.0, a1: 352.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(350.8, 556.1, 352.8, 561.1), Dir::South),
    },
    Module {
        name: "Dorm B",
        rect: Rect::new(390.0, 548.0, 414.0, 556.0),
        door: Opening { line: crate::maps::Line::Y(556.0), a0: 401.0, a1: 402.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(400.8, 556.1, 402.8, 561.1), Dir::South),
    },
    Module {
        name: "Med",
        rect: Rect::new(340.0, 478.0, 364.0, 486.0),
        door: Opening { line: crate::maps::Line::Y(478.0), a0: 351.0, a1: 352.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(350.8, 472.9, 352.8, 477.9), Dir::North),
    },
    Module {
        name: "Comms",
        rect: Rect::new(390.0, 478.0, 414.0, 486.0),
        door: Opening { line: crate::maps::Line::Y(478.0), a0: 401.0, a1: 402.6, z0: 15.5, z1: 17.7 },
        stair: (Rect::new(400.8, 472.9, 402.8, 477.9), Dir::North),
    },
];

/// The enclosed tube bridges joining the modules in a ring: each a list of non-overlapping rects (3 m wide).
pub(crate) const TUBES: [&[Rect]; 6] = [
    &[Rect::new(364.0, 550.5, 390.0, 553.5)],
    &[Rect::new(364.0, 480.5, 390.0, 483.5)],
    &[Rect::new(320.5, 529.0, 323.5, 550.5), Rect::new(320.5, 550.5, 340.0, 553.5)],
    &[Rect::new(320.5, 483.5, 323.5, 505.0), Rect::new(320.5, 480.5, 340.0, 483.5)],
    &[Rect::new(430.5, 529.0, 433.5, 550.5), Rect::new(414.0, 550.5, 433.5, 553.5)],
    &[Rect::new(430.5, 483.5, 433.5, 505.0), Rect::new(414.0, 480.5, 433.5, 483.5)],
];

fn inside(r: &Rect, x: f32, y: f32) -> bool {
    x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1
}

/// Where a tube meets a module: the module's wall line and the span of the opening (the tube's inside).
fn tube_mouths() -> Vec<Opening> {
    let mut v = Vec::new();
    for tube in TUBES {
        for t in tube.iter() {
            for m in &MODULES {
                let r = m.rect;
                let (z0, z1) = (MODULE_FLOOR.1, TUBE_ROOF.0 - 0.2);
                if (t.x1 - r.x0).abs() < 1e-3 || (t.x0 - r.x1).abs() < 1e-3 {
                    if t.y0 >= r.y0 && t.y1 <= r.y1 {
                        let x = if (t.x1 - r.x0).abs() < 1e-3 { r.x0 } else { r.x1 };
                        v.push(Opening::x(x, t.y0 + MODULE_T, t.y1 - MODULE_T, z0, z1));
                    }
                }
                if (t.y1 - r.y0).abs() < 1e-3 || (t.y0 - r.y1).abs() < 1e-3 {
                    if t.x0 >= r.x0 && t.x1 <= r.x1 {
                        let y = if (t.y1 - r.y0).abs() < 1e-3 { r.y0 } else { r.y1 };
                        v.push(Opening::y(y, t.x0 + MODULE_T, t.x1 - MODULE_T, z0, z1));
                    }
                }
            }
        }
    }
    v
}

fn stilts(k: &mut Kit) {
    let mouths = tube_mouths();
    let (f0, f1) = MODULE_FLOOR;
    for m in &MODULES {
        let r = m.rect;
        let mut holes: Vec<(OpeningKind, Opening)> = vec![(OpeningKind::Door, m.door)];
        for o in mouths.iter().filter(|o| match o.line {
            crate::maps::Line::X(c) => (c - r.x0).abs() < 1e-3 || (c - r.x1).abs() < 1e-3,
            crate::maps::Line::Y(c) => (c - r.y0).abs() < 1e-3 || (c - r.y1).abs() < 1e-3,
        } && match o.line {
            crate::maps::Line::X(_) => o.a0 >= r.y0 && o.a1 <= r.y1,
            crate::maps::Line::Y(_) => o.a0 >= r.x0 && o.a1 <= r.x1,
        }) {
            holes.push((OpeningKind::Door, *o));
        }
        // windows along the long sides, every 6 m, clear of the doors
        let along_x = r.x1 - r.x0 > r.y1 - r.y0;
        let (a0, a1) = if along_x { (r.x0, r.x1) } else { (r.y0, r.y1) };
        let mut a = a0 + 3.0;
        while a + 1.6 < a1 - 2.0 {
            for side in [0, 1] {
                let o = if along_x {
                    Opening::y(if side == 0 { r.y0 } else { r.y1 }, a, a + 1.6, 16.4, 17.9)
                } else {
                    Opening::x(if side == 0 { r.x0 } else { r.x1 }, a, a + 1.6, 16.4, 17.9)
                };
                let clash = holes.iter().any(|(_, h)| h.line.same(o.line) && h.a0 < o.a1 + 0.6 && h.a1 > o.a0 - 0.6);
                if !clash {
                    holes.push((OpeningKind::Window, o));
                }
            }
            a += 6.0;
        }
        k.solid(Role::Floor(Bldg::Module), r, f0, f1, L::Floor);
        k.walls(Bldg::Module, r, f1, MODULE_ROOF.0, MODULE_T, L::CladClay, &holes);
        k.solid(Role::Roof(Bldg::Module), r.grow(0.15), MODULE_ROOF.0, MODULE_ROOF.1, L::Roof);
        let (sr, dir) = m.stair;
        k.ramp(Role::Stair(Bldg::Module), sr, SHELF, f1, dir, L::Metal);
        // stilts at the corners and every 8 m
        let mut posts = Vec::new();
        let (n, along) = if along_x {
            (((r.x1 - r.x0) / 8.0).round() as usize, true)
        } else {
            (((r.y1 - r.y0) / 8.0).round() as usize, false)
        };
        for i in 0..=n {
            let t = i as f32 / n as f32;
            for side in [0.0, 1.0] {
                let (x, y) = if along {
                    (r.x0 + 0.3 + (r.x1 - r.x0 - 0.6) * t, r.y0 + 0.3 + (r.y1 - r.y0 - 0.6) * side)
                } else {
                    (r.x0 + 0.3 + (r.x1 - r.x0 - 0.6) * side, r.y0 + 0.3 + (r.y1 - r.y0 - 0.6) * t)
                };
                posts.push((x, y));
            }
        }
        for (x, y) in posts {
            k.solid(Role::Stilt, Rect::new(x - 0.2, y - 0.2, x + 0.2, y + 0.2), SHELF - 0.5, f0, L::Metal);
        }
    }
    // the tubes: floor, walls (inward of each outer edge, none where a tube or a module carries on), roof
    let blocks = |x: f32, y: f32, me: usize, tube: &[Rect]| {
        tube.iter().enumerate().any(|(i, t)| i != me && inside(t, x, y))
            || MODULES.iter().any(|m| inside(&m.rect.grow(MODULE_T), x, y))
    };
    for tube in TUBES {
        for (i, t) in tube.iter().enumerate() {
            k.solid(Role::Floor(Bldg::Tube), *t, f0, f1, L::Floor);
            k.solid(Role::Roof(Bldg::Tube), *t, TUBE_ROOF.0, TUBE_ROOF.1, L::Roof);
            // the edges: (start, end, fixed, along x?, outward sign)
            let edges = [
                (t.x0, t.x1, t.y0, true, -1.0),
                (t.x0, t.x1, t.y1, true, 1.0),
                (t.y0, t.y1, t.x0, false, -1.0),
                (t.y0, t.y1, t.x1, false, 1.0),
            ];
            for (a0, a1, c, ax, out) in edges {
                // split at every other rect's and module's corner
                let mut cuts = vec![a0, a1];
                for o in tube.iter().map(|r| *r).chain(MODULES.iter().map(|m| m.rect.grow(MODULE_T))) {
                    for v in if ax { [o.x0, o.x1] } else { [o.y0, o.y1] } {
                        if v > a0 && v < a1 {
                            cuts.push(v);
                        }
                    }
                }
                cuts.sort_by(|p, q| p.total_cmp(q));
                for w in cuts.windows(2) {
                    let (s0, s1) = (w[0], w[1]);
                    if s1 - s0 < 1e-3 {
                        continue;
                    }
                    let mid = (s0 + s1) / 2.0;
                    let (px, py) = if ax { (mid, c + out * 0.05) } else { (c + out * 0.05, mid) };
                    if blocks(px, py, i, tube) {
                        continue;
                    }
                    // the wall lies inside the edge
                    let r = if ax {
                        let y = if out < 0.0 { c } else { c - MODULE_T };
                        Rect::new(s0, y, s1, y + MODULE_T)
                    } else {
                        let x = if out < 0.0 { c } else { c - MODULE_T };
                        Rect::new(x, s0, x + MODULE_T, s1)
                    };
                    k.solid(Role::Wall(Bldg::Tube), r, f1, TUBE_ROOF.0, L::CladClay);
                }
            }
            // stilts under each rect's corners
            for (x, y) in
                [(t.x0 + 0.4, t.y0 + 0.4), (t.x1 - 0.4, t.y0 + 0.4), (t.x0 + 0.4, t.y1 - 0.4), (t.x1 - 0.4, t.y1 - 0.4)]
            {
                if MODULES.iter().any(|m| inside(&m.rect.grow(0.4), x, y)) {
                    continue;
                }
                k.solid(Role::Stilt, Rect::new(x - 0.2, y - 0.2, x + 0.2, y + 0.2), SHELF - 0.5, f0, L::Metal);
            }
        }
    }
    // a little furniture: bunks in the dorms, tables in the mess, benches in the lab
    for r in [
        Rect::new(342.0, 554.8, 348.0, 555.8),
        Rect::new(354.0, 554.8, 360.0, 555.8),
        Rect::new(392.0, 554.8, 398.0, 555.8),
        Rect::new(406.0, 554.8, 412.0, 555.8),
        Rect::new(320.0, 510.0, 322.0, 514.0),
        Rect::new(320.0, 520.0, 322.0, 524.0),
        Rect::new(434.8, 508.0, 435.8, 514.0),
        Rect::new(434.8, 521.0, 435.8, 527.0),
        Rect::new(392.0, 478.3, 398.0, 479.3),
    ] {
        let h = if r.y1 - r.y0 < 1.5 || r.x1 - r.x0 < 1.5 { 1.6 } else { 0.8 };
        k.solid(Role::Furniture, r, f1, f1 + h, L::Prop);
    }
}

// ---------------------------------------------------------------------------------------------- the Power Plant

pub(crate) const POWER_HALL: Rect = Rect::new(225.0, 320.0, 268.0, 342.0);
pub const HALL_TOP: f32 = 22.0;
/// The fuel tanks' centres; each is 12 m across and 9 m tall.
pub const TANKS: [(f32, f32); 4] = [(182.0, 361.0), (182.0, 330.0), (182.0, 300.0), (208.0, 300.0)];
pub const TANK_TOP: f32 = 21.0;
/// The station breaker in the switch room (MAP.md 7.4): where a player holds interact.
pub const BREAKER: (f32, f32, f32) = (226.4, 331.5, 12.2);

fn power_plant(k: &mut Kit) {
    let h = POWER_HALL;
    let g = SHELF + 0.2;
    let door = |o| (OpeningKind::Door, o);
    let window = |o| (OpeningKind::Window, o);
    let holes = [
        door(Opening::x(h.x1, 329.0, 332.0, g, g + 3.0)),
        door(Opening::y(h.y1, 250.0, 253.0, g, g + 3.0)),
        (OpeningKind::Roller, Opening::y(h.y0, 244.0, 256.0, g, g + 5.0)),
        door(Opening::x(h.x0, 336.0, 338.5, g, g + 2.4)),
        window(Opening::y(h.y1, 228.0, 234.0, 17.0, 19.5)),
        window(Opening::y(h.y1, 256.0, 266.0, 17.0, 19.5)),
        window(Opening::y(h.y0, 228.0, 234.0, 17.0, 19.5)),
        window(Opening::y(h.y0, 258.0, 266.0, 17.0, 19.5)),
    ];
    k.solid(Role::Floor(Bldg::PowerHall), h, SHELF - 0.4, g, L::Concrete);
    k.walls(Bldg::PowerHall, h, g, HALL_TOP, 0.4, L::Wall, &holes);
    k.solid(Role::Roof(Bldg::PowerHall), h.grow(0.3), HALL_TOP, HALL_TOP + 0.4, L::Roof);
    // the switch room's wall, with its door
    let inner = WallDef::seg(236.0, h.y0 + 0.2, 236.0, h.y1 - 0.2, g, HALL_TOP, 0.3).look(L::Wall);
    let inner_door = Opening::x(236.0, 328.0, 330.5, g, g + 2.4);
    k.opening(OpeningKind::Door, Bldg::PowerHall, &inner_door, 0.3);
    k.with(Role::Wall(Bldg::PowerHall), |b| b.wall(&inner, &[inner_door]));
    for x in [240.0, 250.0, 259.0] {
        k.solid(Role::Generator, Rect::new(x, 330.0, x + 6.0, 334.0), g, g + 3.0, L::Metal);
    }
    k.solid(Role::Breaker, Rect::new(225.4, 330.0, 226.2, 333.0), g, g + 2.0, L::Metal);
    for x in [254.0, 260.0] {
        k.solid(Role::Stack, Rect::new(x, 343.0, x + 1.6, 344.6), SHELF - 0.5, 34.0, L::Metal);
    }
    for (i, &(cx, cy)) in TANKS.iter().enumerate() {
        let _ = i;
        for (r, core) in [
            (Rect::new(cx - 4.25, cy - 4.25, cx + 4.25, cy + 4.25), true),
            (Rect::new(cx - 6.0, cy - 2.5, cx + 6.0, cy + 2.5), false),
            (Rect::new(cx - 2.5, cy - 6.0, cx + 2.5, cy + 6.0), false),
        ] {
            k.solid(Role::Tank(core), r, SHELF - 0.5, TANK_TOP, L::Metal);
        }
    }
    // the snow berm round the tank farm, with three gaps
    for r in [
        Rect::new(166.0, 284.0, 190.0, 286.0),
        Rect::new(200.0, 284.0, 224.0, 286.0),
        Rect::new(166.0, 375.0, 190.0, 377.0),
        Rect::new(200.0, 375.0, 224.0, 377.0),
        Rect::new(166.0, 286.0, 168.0, 375.0),
        Rect::new(222.0, 286.0, 224.0, 315.0),
        Rect::new(222.0, 325.0, 224.0, 375.0),
    ] {
        k.solid(Role::Berm, r, SHELF - 0.6, SHELF + 1.5, L::Snow);
    }
}

// ---------------------------------------------------------------------------------------------- the Cat Barn

pub(crate) const CAT_BARN: Rect = Rect::new(575.0, 300.0, 645.0, 350.0);
pub const BARN_TOP: f32 = 22.0;
pub const CATWALK_Z: f32 = 18.0;

fn cat_barn(k: &mut Kit) {
    let h = CAT_BARN;
    let g = SHELF + 0.2;
    let door = |o| (OpeningKind::Door, o);
    let window = |o| (OpeningKind::Window, o);
    let holes = [
        (OpeningKind::Roller, Opening::y(h.y1, 600.0, 620.0, g, g + 7.0)),
        (OpeningKind::Roller, Opening::y(h.y0, 600.0, 620.0, g, g + 7.0)),
        door(Opening::x(h.x0, 323.0, 326.0, g, g + 3.0)),
        door(Opening::x(h.x1, 323.0, 326.0, g, g + 3.0)),
        // the Loft's outside door, at the head of the crew's stair on the west wall
        door(Opening::x(h.x0, LOFT_DOOR.0, LOFT_DOOR.1, CATWALK_Z, CATWALK_Z + 2.2)),
        window(Opening::x(h.x0, 310.0, 318.0, 19.0, 20.8)),
        window(Opening::x(h.x0, 331.0, 345.0, 19.0, 20.8)),
        window(Opening::x(h.x1, 305.0, 318.0, 19.0, 20.8)),
        window(Opening::x(h.x1, 331.0, 345.0, 19.0, 20.8)),
    ];
    k.solid(Role::Floor(Bldg::CatBarn), h, SHELF - 0.4, g, L::Concrete);
    k.walls(Bldg::CatBarn, h, g, BARN_TOP, 0.4, L::CladSage, &holes);
    k.solid(Role::Roof(Bldg::CatBarn), h.grow(0.3), BARN_TOP, BARN_TOP + 0.4, L::Roof);
    // catwalks along both long walls, each with a stair and a railing open at the stair's head
    let c = CATWALK_Z;
    for west in [true, false] {
        let (walk, rail_x, stair, rise) = if west {
            (Rect::new(575.2, 302.0, 578.2, 348.0), 578.0, Rect::new(578.2, 340.0, 586.2, 342.5), Dir::West)
        } else {
            (Rect::new(641.8, 302.0, 644.8, 348.0), 641.8, Rect::new(633.8, 340.0, 641.8, 342.5), Dir::East)
        };
        k.solid(Role::Catwalk, walk, c - 0.3, c, L::Metal);
        // the west one opens onto the mezzanine at its south end
        let from = if west { BARN_MEZZANINE.y1 + 0.2 } else { 302.0 };
        for (y0, y1) in [(from, 339.8), (342.7, 348.0)] {
            k.solid(Role::Railing, Rect::new(rail_x, y0, rail_x + 0.2, y1), c, c + 1.1, L::Metal);
        }
        k.ramp(Role::Stair(Bldg::CatBarn), stair, g, c, rise, L::Metal);
    }
    // the Loft (STORY_LAYOUT 6.2): the parts loft grown to a second floor of two rooms off the west catwalk, a
    // gallery along its north edge, its own stair down into the hall and the crew's outside stair on the west wall
    let m = BARN_MEZZANINE;
    k.solid(Role::Catwalk, m, c - 0.3, c, L::Metal);
    for (x, y) in [(m.x1 - 0.4, m.y1 - 0.4), (m.x1 - 0.4, m.y0 + 4.0), (588.0, m.y1 - 0.4)] {
        k.solid(Role::Column, Rect::new(x - 0.15, y - 0.15, x + 0.15, y + 0.15), g, c - 0.3, L::Metal);
    }
    let s = BARN_MEZZANINE_STAIR;
    k.ramp(Role::Stair(Bldg::CatBarn), s, g, c, Dir::South, L::Metal);
    // the gallery's railing, open at the stair's head
    k.solid(Role::Railing, Rect::new(m.x0, m.y1 - 0.2, s.x0 - 0.1, m.y1), c, c + 1.1, L::Metal);
    k.solid(Role::Railing, Rect::new(m.x1 - 0.2, LOFT_ROOMS_Y1 + 0.25, m.x1, s.y0), c, c + 1.1, L::Metal);
    // the crew room (west) and the dispatcher's office (east): a door each onto the gallery, one between them, the
    // crew room's west door to the catwalk and the outside stair, the office's glazed window over the bays
    let (top, t) = (c + 2.8, 0.2);
    let crew = Rect::new(m.x0, m.y0, LOFT_SPLIT_X, LOFT_ROOMS_Y1);
    let office = Rect::new(LOFT_SPLIT_X, m.y0, m.x1, LOFT_ROOMS_Y1);
    let between = Opening::x(LOFT_SPLIT_X, 304.0, 305.4, c, c + 2.2);
    k.walls(
        Bldg::CatBarn,
        crew,
        c,
        top,
        t,
        L::Wall,
        &[
            door(Opening::x(crew.x0, LOFT_DOOR.0, LOFT_DOOR.1, c, c + 2.2)),
            door(Opening::y(crew.y1, 582.0, 583.4, c, c + 2.2)),
            door(between),
        ],
    );
    k.walls(
        Bldg::CatBarn,
        office,
        c,
        top,
        t,
        L::Wall,
        &[
            door(Opening::y(office.y1, 591.0, 592.4, c, c + 2.2)),
            door(between),
            window(Opening::x(office.x1, 302.0, 308.6, c + 0.9, c + 2.2)),
        ],
    );
    k.solid(Role::Catwalk, Rect::new(m.x0, m.y0, m.x1, LOFT_ROOMS_Y1), top, top + 0.1, L::Metal);
    // the crew's outside stair up the west wall from the Knoll Road side, and its landing at the door
    let land = Rect::new(h.x0 - 2.6, LOFT_DOOR.0 - 0.6, h.x0, LOFT_DOOR.1 + 0.6);
    k.solid(Role::Catwalk, land, c - 0.3, c - 0.03, L::Metal);
    k.ramp(
        Role::Stair(Bldg::CatBarn),
        Rect::new(land.x0, land.y0 - 16.0, land.x0 + 2.4, land.y0),
        SHELF - 0.3,
        c,
        Dir::North,
        L::Metal,
    );
    k.solid(Role::Railing, Rect::new(land.x0, land.y0, land.x0 + 0.2, land.y1), c, c + 1.1, L::Metal);
    k.solid(Role::Railing, Rect::new(land.x0, land.y1 - 0.2, h.x0, land.y1), c, c + 1.1, L::Metal);
    // three snowcats: two in their bays, one over the service pit; the middle stays clear for the train
    for r in [Rect::new(583.0, 316.0, 590.0, 319.5), Rect::new(630.0, 316.0, 637.0, 319.5), BARN_PIT_CAT] {
        k.solid(Role::Snowcat, r, g, g + 3.0, L::Vehicle);
    }
    k.solid(Role::Workbench, Rect::new(626.0, 346.0, 632.0, 347.2), g, g + 0.95, L::Prop);
    // parts racks and a bench under the Loft
    k.solid(Role::Workbench, Rect::new(592.0, 304.4, 597.0, 305.6), g, g + 0.95, L::Prop);
    k.solid(Role::Rack, Rect::new(580.0, 300.6, 588.0, 301.8), g, g + 2.6, L::Metal);
    for r in [
        Rect::new(586.0, 330.0, 588.0, 332.0),
        Rect::new(631.0, 330.0, 633.0, 332.0),
        Rect::new(594.0, 344.0, 596.0, 346.0),
    ] {
        k.solid(Role::Pallets, r, g, g + 1.4, L::Prop);
    }
    k.solid(Role::Rack, Rect::new(621.0, 347.4, 626.0, 348.6), g, g + 2.6, L::Metal);
}

/// The Cat Barn's mezzanine (deck at `CATWALK_Z`), its stair (rising west to it) and the snowcat over the service pit
/// (the pit itself is art: a dark well with a yellow edge in the floor round it, `BARN_PIT`).
pub(crate) const BARN_MEZZANINE: Rect = Rect::new(578.2, 300.4, 598.0, 312.0);
pub(crate) const BARN_MEZZANINE_STAIR: Rect = Rect::new(595.3, 312.0, 597.8, 320.0);
/// The Loft's rooms end here; north of it is the gallery. The wall between the crew room and the office.
pub(crate) const LOFT_ROOMS_Y1: f32 = 309.8;
pub(crate) const LOFT_SPLIT_X: f32 = 589.0;
/// The Loft's west doors (y span): the crew room's onto the catwalk and the barn wall's onto the outside stair.
pub(crate) const LOFT_DOOR: (f32, f32) = (304.6, 306.0);
pub(crate) const BARN_PIT: Rect = Rect::new(626.5, 333.5, 639.5, 339.8);
/// For the art: the barn's plan and the pit's (x0, y0, x1, y1), and the barn's floor.
pub fn cat_barn_plan() -> (f32, f32, f32, f32) {
    let r = CAT_BARN;
    (r.x0, r.y0, r.x1, r.y1)
}
pub fn barn_pit_plan() -> (f32, f32, f32, f32) {
    let r = BARN_PIT;
    (r.x0, r.y0, r.x1, r.y1)
}
pub const BARN_FLOOR: f32 = SHELF + 0.2;
pub(crate) const BARN_PIT_CAT: Rect = Rect::new(629.0, 334.9, 637.0, 338.4);

// ---------------------------------------------------------------------------------------------- small places

fn met_garden(k: &mut Kit) {
    let g = SHELF + 0.2;
    let hut = Rect::new(314.0, 222.0, 322.0, 228.0);
    k.solid(Role::Floor(Bldg::MetHut), hut, SHELF - 0.4, g, L::Floor);
    let holes = [
        (OpeningKind::Door, Opening::x(hut.x1, 224.0, 225.4, g, g + 2.2)),
        (OpeningKind::Window, Opening::y(hut.y0, 316.0, 319.0, 13.4, 14.4)),
    ];
    k.walls(Bldg::MetHut, hut, g, 15.0, 0.2, L::Wall, &holes);
    k.solid(Role::Roof(Bldg::MetHut), hut.grow(0.15), 15.0, 15.2, L::Roof);
    let shed = Rect::new(336.0, 204.0, 346.0, 216.0);
    k.solid(Role::Floor(Bldg::BalloonShed), shed, SHELF - 0.4, g, L::Floor);
    k.walls(
        Bldg::BalloonShed,
        shed,
        g,
        20.0,
        0.3,
        L::CladClay,
        &[(OpeningKind::Roller, Opening::y(shed.y1, 338.0, 344.0, g, 18.5))],
    );
    k.solid(Role::Roof(Bldg::BalloonShed), shed.grow(0.2), 20.0, 20.3, L::Roof);
    k.solid(Role::Mast, Rect::new(325.7, 211.7, 326.3, 212.3), SHELF - 0.5, 42.0, L::Metal);
}

/// The Old Hatch (STORY_LAYOUT 7, place 18): the first hut of year 95, buried by the drift the snow fences were then
/// built to stop. Its floor is the shelf's, the bank stands round its walls to the eaves; only the roof's hatch
/// tower and the stove's vent show from the south. A trench dug through the bank's lee side leads to its door.
pub const OLD_HUT: Rect = Rect::new(500.0, 280.0, 510.0, 286.0);
pub const OLD_HUT_FLOOR: f32 = SHELF + 0.1;

fn old_hatch(k: &mut Kit) {
    let (hut, g) = (OLD_HUT, OLD_HUT_FLOOR);
    let top = g + 2.2;
    k.solid(Role::Floor(Bldg::OldHut), hut, SHELF - 0.4, g, L::Floor);
    let door = [(OpeningKind::Door, Opening::y(hut.y1, 504.3, 505.7, g, g + 2.0))];
    k.walls(Bldg::OldHut, hut, g, top, 0.2, L::Wall, &door);
    // the roof under its snow: flush with the mound the bank has piled over the hut (`terrain.banks`
    // `old_hatch_mound`), so from the south only the hatch tower and the vent show
    // the roof under 0.7 m of snow, level with the mound the bank has piled over the hut (`terrain.banks`
    // `old_hatch_mound`): from every side only the hatch tower and the vent show
    let cap = top + 0.7;
    k.solid(Role::Roof(Bldg::OldHut), hut.grow(0.1), top, cap, L::Snow);
    // the packed snow against its walls, as high as the roof's snow: the height field cannot stand nearer than a
    // cell (2 m) to a wall, and this fills that gap. On the north side it leaves the door and half a metre of wall
    // each side of it, under a lip of the roof's snow.
    let (w, z0) = (2.0, SHELF - 0.4);
    k.solid(Role::Roof(Bldg::OldHut), Rect::new(hut.x0 - w, hut.y0 - w, hut.x0 - 0.1, hut.y1 + w), z0, cap, L::Snow);
    k.solid(Role::Roof(Bldg::OldHut), Rect::new(hut.x1 + 0.1, hut.y0 - w, hut.x1 + w, hut.y1 + w), z0, cap, L::Snow);
    k.solid(
        Role::Roof(Bldg::OldHut),
        Rect::new(hut.x0 - 0.1, hut.y0 - w, hut.x1 + 0.1, hut.y0 - 0.1),
        z0,
        cap,
        L::Snow,
    );
    k.solid(Role::Roof(Bldg::OldHut), Rect::new(hut.x0 - 0.1, hut.y1 + 0.1, 503.75, hut.y1 + w), z0, cap, L::Snow);
    k.solid(Role::Roof(Bldg::OldHut), Rect::new(506.25, hut.y1 + 0.1, hut.x1 + 0.1, hut.y1 + w), z0, cap, L::Snow);
    k.solid(Role::Roof(Bldg::OldHut), Rect::new(503.75, hut.y1 + 0.1, 506.25, hut.y1 + 0.9), g + 2.05, cap, L::Snow);
    // the hatch tower (shut: the ladder under it is gone) and the stove's vent
    k.solid(Role::Wall(Bldg::OldHut), Rect::new(506.0, 282.0, 507.4, 283.4), cap, cap + 0.9, L::Wall);
    k.solid(Role::Mast, Rect::new(501.3, 281.1, 501.6, 281.4), cap - 0.05, cap + 1.6, L::Metal);
    // one room: a bunk along the south wall, a stove under the vent
    k.solid(Role::Furniture, Rect::new(506.0, 280.2, 509.6, 281.2), g, g + 0.5, L::Prop);
    k.solid(Role::Furniture, Rect::new(501.1, 280.9, 501.8, 281.6), g, g + 0.9, L::Prop);
    // the trench's boarded sides, holding the bank back
    for x in [503.9 - 0.15, 506.1] {
        k.solid(
            Role::Wall(Bldg::OldHut),
            Rect::new(x, hut.y1 + 2.0, x + 0.15, 291.0),
            SHELF - 0.4,
            SHELF + 1.6,
            L::Wall,
        );
    }
}

/// The radome's base room on the knoll's top.
pub(crate) const DOME_ROOM: Rect = Rect::new(577.0, 127.0, 593.0, 143.0);
pub const DOME_FLOOR: f32 = 32.2;

fn radar(k: &mut Kit) {
    let top = ground::KNOLL_TOP_Z;
    let r = DOME_ROOM;
    k.solid(Role::Floor(Bldg::Dome), r, top - 0.4, DOME_FLOOR, L::Concrete);
    k.walls(
        Bldg::Dome,
        r,
        DOME_FLOOR,
        38.0,
        0.4,
        L::Wall,
        &[(OpeningKind::Door, Opening::y(r.y1, 583.0, 587.0, DOME_FLOOR, DOME_FLOOR + 3.0))],
    );
    k.solid(Role::Roof(Bldg::Dome), r.grow(0.2), 38.0, 38.4, L::Roof);
    // the dome over it: three stepped boxes the round shell is drawn inside
    for (rr, z0, z1) in [
        (Rect::new(577.5, 127.5, 592.5, 142.5), 38.4, 42.0),
        (Rect::new(579.5, 129.5, 590.5, 140.5), 42.0, 45.0),
        (Rect::new(582.0, 132.0, 588.0, 138.0), 45.0, 47.5),
    ] {
        k.solid(Role::DomeShell, rr, z0, z1, L::Wall);
    }
    k.solid(Role::Dish, Rect::new(583.5, 133.5, 586.5, 136.5), DOME_FLOOR, DOME_FLOOR + 1.2, L::Metal);
    k.solid(Role::Console, Rect::new(589.0, 139.6, 591.0, 140.6), DOME_FLOOR, DOME_FLOOR + 1.1, L::Metal);
    k.solid(Role::Hut, Rect::new(596.0, 144.0, 600.0, 148.0), top - 0.4, top + 2.5, L::Metal);
    for rr in [
        Rect::new(567.0, 146.0, 571.0, 149.0),
        Rect::new(599.0, 124.0, 602.0, 128.0),
        Rect::new(574.0, 117.0, 578.0, 120.0),
    ] {
        k.solid(Role::Boulder, rr, top - 0.5, top + 1.3, L::Rock);
    }
}

fn skiway(k: &mut Kit) {
    // the tower: a cab on four legs, a stair to its door
    let cab = Rect::new(731.0, 396.0, 739.0, 404.0);
    let fz = 17.8;
    for (x, y) in [(cab.x0, cab.y0), (cab.x1 - 0.4, cab.y0), (cab.x0, cab.y1 - 0.4), (cab.x1 - 0.4, cab.y1 - 0.4)] {
        k.solid(Role::Stilt, Rect::new(x, y, x + 0.4, y + 0.4), SHELF - 0.4, fz - 0.3, L::Metal);
    }
    k.solid(Role::Floor(Bldg::Tower), cab, fz - 0.3, fz, L::Floor);
    let w = |o| (OpeningKind::Window, o);
    let holes = [
        (OpeningKind::Door, Opening::x(cab.x0, 399.2, 400.8, fz, fz + 2.2)),
        w(Opening::x(cab.x0, 396.6, 398.6, 18.8, 20.4)),
        w(Opening::x(cab.x0, 401.4, 403.4, 18.8, 20.4)),
        w(Opening::x(cab.x1, 396.6, 403.4, 18.8, 20.4)),
        w(Opening::y(cab.y0, 731.6, 738.4, 18.8, 20.4)),
        w(Opening::y(cab.y1, 731.6, 738.4, 18.8, 20.4)),
    ];
    k.walls(Bldg::Tower, cab, fz, 20.8, 0.2, L::Wall, &holes);
    k.solid(Role::Roof(Bldg::Tower), cab.grow(0.2), 20.8, 21.0, L::Roof);
    k.ramp(Role::Stair(Bldg::Tower), Rect::new(723.0, 399.0, 730.9, 401.0), SHELF, fz, Dir::East, L::Metal);
}

/// The hangar's walls' top (its roof's underside).
pub const HANGAR_EAVES: f32 = 20.0;

fn hangar(k: &mut Kit) {
    let h = Rect::new(830.0, 262.0, 885.0, 304.0);
    let g = SHELF + 0.2;
    let holes = [
        (OpeningKind::Roller, Opening::x(h.x0, 270.0, 296.0, g, 19.0)),
        (OpeningKind::Door, Opening::y(h.y1, 870.0, 871.6, g, g + 2.2)),
        (OpeningKind::Door, Opening::y(h.y0, 845.0, 846.6, g, g + 2.2)),
    ];
    k.solid(Role::Floor(Bldg::Hangar), h, SHELF - 0.4, g, L::Concrete);
    k.walls(Bldg::Hangar, h, g, HANGAR_EAVES, 0.4, L::Metal, &holes);
    let mid = (h.y0 + h.y1) / 2.0;
    k.ramp(
        Role::Roof(Bldg::Hangar),
        Rect::new(h.x0 - 0.4, h.y0 - 0.4, h.x1 + 0.4, mid),
        20.0,
        24.0,
        Dir::North,
        L::Roof,
    );
    k.ramp(
        Role::Roof(Bldg::Hangar),
        Rect::new(h.x0 - 0.4, mid, h.x1 + 0.4, h.y1 + 0.4),
        20.0,
        24.0,
        Dir::South,
        L::Roof,
    );
    // the big door is shut (it opens on FULL power later: a request for the coordinator)
    k.solid(Role::HangarDoor, Rect::new(829.8, 270.0, 830.2, 296.0), g, 19.0, L::Metal);
    k.solid(Role::Tug, Rect::new(850.0, 272.0, 854.0, 275.0), g, g + 1.6, L::Vehicle);
    k.solid(Role::Pallets, Rect::new(874.0, 292.0, 878.0, 296.0), g, g + 1.5, L::Prop);
    for y in [268.0, 284.0] {
        k.solid(Role::Bladder, Rect::new(892.0, y, 900.0, y + 8.0), SHELF - 0.2, SHELF + 0.9, L::Prop);
    }
}

/// The ski cargo plane (MAP.md 5): its fuselage (enter by the tail ramp or the crew door), the south wing a ramp up
/// onto the fuselage's top.
pub(crate) const FUSELAGE: Rect = Rect::new(815.0, 513.0, 847.0, 518.0);
pub const FUSELAGE_TOP: f32 = 17.0;

fn plane(k: &mut Kit) {
    let f = FUSELAGE;
    let fl = 12.6;
    k.solid(Role::Floor(Bldg::Plane), f, SHELF - 0.2, fl, L::Floor);
    let holes = [
        (OpeningKind::Roller, Opening::x(f.x0, 513.6, 517.4, fl, 15.6)),
        (OpeningKind::Door, Opening::y(f.y0, 840.0, 841.4, fl, fl + 2.0)),
    ];
    k.walls(Bldg::Plane, f, fl, 16.6, 0.3, L::CladSage, &holes);
    k.solid(Role::Roof(Bldg::Plane), f.grow(0.15), 16.6, FUSELAGE_TOP, L::CladSage);
    k.solid(Role::Nose, Rect::new(847.15, 513.5, 852.0, 517.5), SHELF - 0.2, 16.0, L::CladSage);
    k.ramp(Role::Stair(Bldg::Plane), Rect::new(811.0, 513.6, 814.85, 517.4), SHELF - 0.2, fl, Dir::East, L::Metal);
    k.solid(Role::TailCone, Rect::new(806.0, 514.0, 814.85, 517.0), 15.6, 17.5, L::CladSage);
    k.solid(Role::Fin, Rect::new(806.0, 515.3, 810.0, 515.7), 17.5, 23.0, L::CladSage);
    k.ramp(Role::Wing, Rect::new(828.0, 492.0, 836.0, f.y0 - 0.15), SHELF - 0.2, 15.0, Dir::North, L::CladSage);
    k.solid(Role::Wing, Rect::new(828.0, f.y1 + 0.15, 836.0, 540.0), 14.6, 15.0, L::CladSage);
    for y in [522.0, 532.0] {
        k.solid(Role::Engine, Rect::new(830.0, y, 834.0, y + 4.0), 13.2, 14.6, L::Metal);
    }
}

// ---------------------------------------------------------------------------------------------- the ship

/// The icebreaker frozen into the sea ice (MAP.md 5): hull, deck at 9, the accommodation and bridge at the stern.
pub(crate) const HULL: Rect = Rect::new(248.0, 688.0, 362.0, 712.0);
pub const DECK: f32 = 9.0;
pub(crate) const SUPERSTRUCTURE: Rect = Rect::new(250.0, 691.0, 274.0, 709.0);
pub const BRIDGE_DECK: f32 = 19.4;
const HOLD: Rect = Rect::new(300.0, 688.0, 350.0, 712.0);
pub const HOLD_FLOOR: f32 = 1.0;
/// For the art: the hold's inside (x0, y0, x1, y1, between its side walls' inner faces) and its ceiling (the deck's
/// underside).
pub fn hold_inside() -> (f32, f32, f32, f32, f32) {
    (HOLD.x0, 688.8, HOLD.x1, 711.2, DECK - 0.4)
}
const HOLD_HATCH: Rect = Rect::new(336.0, 691.5, 348.0, 695.5);

fn ship(k: &mut Kit) {
    let h = HULL;
    let low = -1.0;
    let ud = DECK - 0.4;
    // the hull: solid fore and aft of the hold, the hold's floor and its sides (a breach in the south side)
    k.solid(Role::Floor(Bldg::Hull), Rect::new(h.x0, h.y0, HOLD.x0, h.y1), low, ud, L::Metal);
    k.solid(Role::Floor(Bldg::Hull), Rect::new(HOLD.x1, h.y0, h.x1, h.y1), low, ud, L::Metal);
    k.solid(Role::Floor(Bldg::Hull), HOLD, low, HOLD_FLOOR, L::Metal);
    let breach = Opening::y(688.4, 318.0, 324.0, HOLD_FLOOR, 5.0);
    k.opening(OpeningKind::Door, Bldg::Hull, &breach, 0.8);
    let south = WallDef::seg(HOLD.x0, 688.4, HOLD.x1, 688.4, HOLD_FLOOR, ud, 0.8).look(L::Metal);
    k.with(Role::Wall(Bldg::Hull), |b| b.wall(&south, &[breach]));
    k.solid(Role::Wall(Bldg::Hull), Rect::new(HOLD.x0 + 0.4, 711.2, HOLD.x1 - 0.4, 712.0), HOLD_FLOOR, ud, L::Metal);
    k.slab(Role::Roof(Bldg::Hull), h, ud, DECK, L::Metal, &[HOLD_HATCH]);
    k.ramp(Role::Stair(Bldg::Hull), HOLD_HATCH, HOLD_FLOOR, DECK, Dir::East, L::Metal);
    k.ramp(Role::IceBlock, Rect::new(318.0, 684.0, 324.0, 688.0), -0.3, HOLD_FLOOR, Dir::North, L::Ice);
    k.solid(Role::Bow, Rect::new(h.x1, 692.0, 374.0, 708.0), low, DECK, L::Metal);
    // the bulwarks, open at the gangway and over the bow ridge
    let bz = (DECK, DECK + 1.0);
    for r in [
        Rect::new(h.x0, h.y0, 313.0, h.y0 + 0.3),
        Rect::new(317.0, h.y0, h.x1, h.y0 + 0.3),
        Rect::new(h.x0, h.y1 - 0.3, h.x1, h.y1),
        Rect::new(h.x0, h.y0 + 0.3, h.x0 + 0.3, h.y1 - 0.3),
        Rect::new(h.x1, 692.0, 374.0, 692.3),
        Rect::new(h.x1, 707.7, 374.0, 708.0),
        Rect::new(373.7, 692.3, 374.0, 697.0),
        Rect::new(373.7, 703.0, 374.0, 707.7),
    ] {
        k.solid(Role::Bulwark, r, bz.0, bz.1, L::Metal);
    }
    // the gangway: a flight east up the hull's side to a landing at deck height, through the bulwark's gap
    k.ramp(Role::Stair(Bldg::Hull), Rect::new(297.0, 684.6, 313.0, 687.7), 0.0, DECK, Dir::East, L::Metal);
    k.solid(Role::Landing(Bldg::Hull), Rect::new(313.0, 684.6, 317.0, h.y0), 0.0, DECK, L::Metal);
    // the bow ridge: pressure-ridge blocks piled to the bow (3 m, 6 m, then a 3 m jet to the deck)
    k.solid(Role::IceBlock, Rect::new(380.0, 695.0, 388.0, 705.0), -0.5, 3.0, L::Ice);
    k.solid(Role::IceBlock, Rect::new(374.0, 695.0, 380.0, 705.0), -0.5, 6.0, L::Ice);
    // deck cover
    for r in [Rect::new(282.0, 693.0, 294.0, 707.0), Rect::new(316.0, 693.0, 330.0, 707.0)] {
        k.solid(Role::HatchCover, r, DECK, DECK + 1.2, L::Metal);
    }
    k.solid(Role::DeckCrane, Rect::new(304.0, 698.0, 306.0, 702.0), DECK, DECK + 3.0, L::Metal);
    k.solid(Role::Mast, Rect::new(349.6, 699.6, 350.4, 700.4), DECK, 30.0, L::Metal);
    // the accommodation block: two decks inside, the bridge house on its roof, an outside stair up its east face
    let s = SUPERSTRUCTURE;
    let door = |o| (OpeningKind::Door, o);
    let window = |o| (OpeningKind::Window, o);
    let holes = [
        door(Opening::x(s.x1, 704.0, 706.0, DECK, DECK + 2.2)),
        door(Opening::x(s.x1, 700.0, 702.0, 14.2, 16.4)),
        window(Opening::y(s.y0, 254.0, 270.0, 15.5, 17.0)),
        window(Opening::y(s.y1, 254.0, 270.0, 15.5, 17.0)),
        window(Opening::y(s.y0, 254.0, 262.0, 10.5, 12.0)),
        window(Opening::y(s.y1, 262.0, 270.0, 10.5, 12.0)),
    ];
    k.walls(Bldg::Superstructure, s, DECK, BRIDGE_DECK - 0.4, 0.4, L::Wall, &holes);
    k.solid(
        Role::Floor(Bldg::Superstructure),
        Rect::new(s.x0 + 0.2, s.y0 + 0.2, s.x1 - 0.2, s.y1 - 0.2),
        13.8,
        14.2,
        L::Floor,
    );
    k.solid(Role::Roof(Bldg::Superstructure), s.grow(0.2), BRIDGE_DECK - 0.4, BRIDGE_DECK, L::Roof);
    let br = Rect::new(254.0, 694.0, 266.0, 706.0);
    let bz0 = BRIDGE_DECK;
    let bholes = [
        door(Opening::x(br.x1, 699.0, 700.6, bz0, bz0 + 2.2)),
        window(Opening::x(br.x0, 694.8, 705.2, 20.4, 21.8)),
        window(Opening::y(br.y0, 254.8, 265.2, 20.4, 21.8)),
        window(Opening::y(br.y1, 254.8, 265.2, 20.4, 21.8)),
        window(Opening::x(br.x1, 701.4, 705.2, 20.4, 21.8)),
    ];
    k.walls(Bldg::Bridge, br, bz0, 22.4, 0.3, L::Wall, &bholes);
    k.solid(Role::Roof(Bldg::Bridge), br.grow(0.3), 22.4, 22.6, L::Roof);
    let st = Role::Stair(Bldg::Superstructure);
    k.ramp(st, Rect::new(274.2, 691.0, 276.2, 699.0), DECK, 14.2, Dir::North, L::Metal);
    k.solid(Role::Landing(Bldg::Superstructure), Rect::new(274.2, 699.0, 278.4, 703.0), DECK, 14.2, L::Metal);
    k.ramp(st, Rect::new(276.4, 691.0, 278.4, 699.0), 14.2, BRIDGE_DECK, Dir::South, L::Metal);
    k.solid(
        Role::Landing(Bldg::Superstructure),
        Rect::new(274.2, 689.0, 278.4, 691.0),
        BRIDGE_DECK - 0.4,
        BRIDGE_DECK,
        L::Metal,
    );
}

// ---------------------------------------------------------------------------------------------- the open ground

/// The Z3 mast's platform on the cliff top (the zipline down to the ship's foredeck).
pub(crate) const Z3_PLATFORM: Rect = Rect::new(325.0, 584.0, 335.0, 590.0);
pub const Z3_DECK: f32 = 16.0;

/// The Berg Steps, the ice-step climb at the cliff's foot in the east (an x span): blocks at 4 m and 8 m, then a 4 m
/// jet to the shelf. (The west steps went with the story layout: they stood 50 m from the Cut.)
pub const ICE_STEPS: [(f32, f32); 1] = [(838.0, 846.0)];

/// The ropeway's lower mast in the Cat Barn's south yard (Z1, the radar's supply ropeway): its platform and deck.
pub(crate) const Z1_PLATFORM: Rect = Rect::new(590.0, 279.0, 596.0, 297.0);
pub const Z1_DECK: f32 = 17.2;

/// The met mast's observers' platform (N5): a deck at 9 m round the mast, a storm wall on its windward side.
pub(crate) const MET_PLATFORM: Rect = Rect::new(322.5, 210.5, 326.5, 216.5);
pub const MET_PLATFORM_Z: f32 = 21.0;

/// The Slump Hoist's top landing (the cage stands east of it, its door on its west side).
pub(crate) const HOIST_LANDING: Rect = Rect::new(678.8, 597.0, 681.0, 602.2);

/// The Cliff Relay's ledge under the rim (X6): reached by ICE SPIKES only.
pub(crate) const X6_LEDGE: Rect = Rect::new(696.0, 597.0, 704.0, 601.2);
pub const X6_LEDGE_Z: f32 = 6.0;

/// Where the pressure ridges stay open: in front of the ways down the cliff (x spans).
const RIDGE_GAPS: [(f32, f32); 5] = [(118.0, 142.0), (270.0, 300.0), (340.0, 366.0), (646.0, 690.0), (838.0, 846.0)];

/// The last shelf sample row at or south of the cliff over `x0..x1` (the cliff's face starts there).
pub fn cliff_row(x0: f32, x1: f32) -> f32 {
    let mut c = f32::NEG_INFINITY;
    let mut x = x0;
    while x <= x1 + 1e-3 {
        c = c.max(ground::cliff_y(x));
        x += ground::CELL;
    }
    let o = ground::ORIGIN[1];
    o + ((c - o) / ground::CELL).floor() * ground::CELL
}

/// Pressure ridges on the sea ice (MAP.md plan): jumbled blocks along these lines, with gaps.
pub const PRESSURE_RIDGES: [&[(f32, f32)]; 4] = [
    &[(440.0, 650.0), (520.0, 660.0), (600.0, 645.0), (700.0, 668.0), (800.0, 650.0), (900.0, 672.0), (955.0, 660.0)],
    &[(20.0, 765.0), (120.0, 750.0), (220.0, 770.0), (300.0, 752.0)],
    &[(640.0, 760.0), (720.0, 745.0), (800.0, 762.0)],
    &[(405.0, 740.0), (420.0, 790.0)],
];

fn hash(x: f32, y: f32, salt: u32) -> f32 {
    let mut r = crate::rng::SplitMix::from_parts(&[x.to_bits() as u64, y.to_bits() as u64, salt as u64]);
    r.next_f32()
}

fn open_ground(k: &mut Kit) {
    // the Z3 mast's platform and its stair
    k.solid(Role::Landing(Bldg::Platform), Z3_PLATFORM, SHELF - 0.6, Z3_DECK, L::Concrete);
    k.ramp(
        Role::Stair(Bldg::Platform),
        Rect::new(327.0, 578.0, 329.5, 584.0),
        SHELF - 0.6,
        Z3_DECK,
        Dir::North,
        L::Metal,
    );
    // the ice steps up the cliff
    for &(x0, x1) in &ICE_STEPS {
        let c = cliff_row(x0, x1);
        k.solid(Role::IceBlock, Rect::new(x0, c + 0.4, x1, c + 6.0), -0.5, 8.0, L::Ice);
        k.solid(Role::IceBlock, Rect::new(x0, c + 6.0, x1, c + 12.0), -0.5, 4.0, L::Ice);
    }
    // pressure ridges: a block every 7 m, every fourth left out (the gaps through)
    for line in PRESSURE_RIDGES {
        let (_, _, len) = ground::along(line, 0.0, 0.0);
        let n = (len / 7.0) as usize;
        let mut s = 0.0;
        let mut walked = 0.0;
        let mut seg = 0;
        for i in 0..n {
            let target = i as f32 * 7.0 + 3.5;
            while seg + 1 < line.len() - 1 && walked + seg_len(line, seg) < target {
                walked += seg_len(line, seg);
                seg += 1;
            }
            let t = ((target - walked) / seg_len(line, seg)).clamp(0.0, 1.0);
            let (x, y) =
                (line[seg].0 + (line[seg + 1].0 - line[seg].0) * t, line[seg].1 + (line[seg + 1].1 - line[seg].1) * t);
            s += 1.0;
            // gaps: every fourth block, and clear runs in front of the drifts, the ice steps and the ship
            let clear = RIDGE_GAPS.iter().any(|&(x0, x1)| x > x0 - 10.0 && x < x1 + 10.0)
                || (x > HULL.x0 - 12.0 && x < 392.0 && y > HULL.y0 - 12.0 && y < HULL.y1 + 12.0);
            if i % 4 == 3 || clear || y < ground::cliff_y(x) + 3.0 {
                continue;
            }
            let hx = 2.0 + 1.2 * hash(x, y, 1);
            let hy = 1.6 + 1.0 * hash(x, y, 2);
            let top = 2.0 + 2.0 * hash(x, y, 3);
            k.solid(Role::IceBlock, Rect::new(x - hx, y - hy, x + hx, y + hy), -0.5, top, L::Ice);
        }
        let _ = s;
    }
    // the Pier Lift's bay: sheet-piled walls either side of the 8 m shaft and at its back, flush with the apron
    let (bx0, by0, bx1, _) = Data::shared().terrain.lift_bay;
    let rim = cliff_row(bx0, bx1) + ground::CELL;
    for r in [
        Rect::new(bx0 - 2.0, by0 - 2.0, bx0 + 1.0, rim),
        Rect::new(bx1 - 1.0, by0 - 2.0, bx1 + 2.0, rim),
        Rect::new(bx0 + 1.0, by0 - 2.0, bx1 - 1.0, by0),
    ] {
        // (a hair under the apron's pad, which is drawn over them)
        k.solid(Role::Landing(Bldg::Platform), r, -0.5, SHELF - 0.04, L::Concrete);
    }
    // the Slump Hoist's landing: a steel deck out from the rim to the cage's door, railed on its open sides
    let hl = HOIST_LANDING;
    k.solid(Role::Catwalk, hl, SHELF - 0.2, SHELF, L::Metal);
    k.solid(Role::Railing, Rect::new(hl.x0, 599.5, hl.x0 + 0.2, hl.y1), SHELF, SHELF + 1.1, L::Metal);
    k.solid(Role::Railing, Rect::new(hl.x0, hl.y1 - 0.2, hl.x1, hl.y1), SHELF, SHELF + 1.1, L::Metal);
    k.solid(Role::Railing, Rect::new(hl.x1 - 0.2, 599.5, hl.x1, 600.2), SHELF, SHELF + 1.1, L::Metal);
    // K3: the two rock shoulders on the knoll's rim, either side of the radar crew's ledge (N2): from the ledge you
    // see a slice of the station, not all of it
    for r in [Rect::new(576.0, 153.0, 581.2, 158.6), Rect::new(585.8, 153.0, 591.0, 158.6)] {
        k.solid(Role::Boulder, r, ground::KNOLL_TOP_Z - 6.0, ground::KNOLL_TOP_Z + 3.6, L::Rock);
    }
    // the ropeway's lower mast (Z1): a steel platform on the mast's foot in the Cat Barn's yard, a stair up its west
    let z1 = Z1_PLATFORM;
    k.solid(Role::Landing(Bldg::Platform), z1, SHELF - 0.6, Z1_DECK, L::Concrete);
    k.ramp(
        Role::Stair(Bldg::Platform),
        Rect::new(z1.x0 - 6.0, z1.y0 + 1.0, z1.x0, z1.y0 + 3.5),
        SHELF - 0.4,
        Z1_DECK,
        Dir::East,
        L::Metal,
    );
    // the met mast's platform (N5): the deck, its storm wall on the south and east (the windward sides), a stair on
    // its north side
    let mp = MET_PLATFORM;
    let mz = MET_PLATFORM_Z;
    k.solid(Role::Catwalk, mp, mz - 0.3, mz, L::Metal);
    k.solid(Role::Railing, Rect::new(mp.x0, mp.y0, mp.x1, mp.y0 + 0.2), mz, mz + 2.0, L::Metal);
    k.solid(Role::Railing, Rect::new(mp.x1 - 0.2, mp.y0, mp.x1, mp.y1), mz, mz + 2.0, L::Metal);
    k.ramp(
        Role::Stair(Bldg::MetHut),
        Rect::new(mp.x0 - 9.0, mp.y1 - 1.6, mp.x0, mp.y1),
        SHELF - 0.4,
        mz,
        Dir::East,
        L::Metal,
    );
    // the Cliff Relay's ledge (X6), an ice shelf on the cliff's face
    k.solid(Role::IceBlock, X6_LEDGE, X6_LEDGE_Z - 1.2, X6_LEDGE_Z, L::Ice);
    // boulders along the ridge's foot (natural: they were there before the station)
    for &(x, y) in &[(170.0, 108.0), (210.0, 100.0), (420.0, 105.0), (520.0, 95.0), (660.0, 92.0), (860.0, 100.0)] {
        let g = ground::height(x, y);
        let (hx, hy) = (1.5 + hash(x, y, 4), 1.2 + hash(x, y, 5));
        k.solid(Role::Boulder, Rect::new(x - hx, y - hy, x + hx, y + hy), g - 1.5, g + 1.4 + hash(x, y, 6), L::Rock);
    }
}

fn seg_len(line: &[(f32, f32)], i: usize) -> f32 {
    let ((x0, y0), (x1, y1)) = (line[i], line[i + 1]);
    ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt().max(1e-6)
}

/// Every building and piece of cover.
pub(super) fn build(k: &mut Kit) {
    drill(k);
    stilts(k);
    power_plant(k);
    cat_barn(k);
    met_garden(k);
    old_hatch(k);
    radar(k);
    skiway(k);
    hangar(k);
    plane(k);
    ship(k);
    open_ground(k);
    fill(k);
}

/// The fill pass (`rimewell.ron` `fill`, builder blockout pieces): each a box the kit draws by its paint's kind.
/// Drifts, rocks and ice blocks reach a metre below their bottom, so they never float on the swell.
fn fill(k: &mut Kit) {
    for p in Data::embedded().fill.iter().filter(|p| p.collides) {
        let (x0, y0, x1, y1) = p.footprint();
        let r = Rect::new(x0, y0, x1, y1);
        let base = p.position[2];
        let top = base + p.dimensions_m[2];
        let (role, look, down) = match p.kind() {
            FillKind::Drift => (Role::Drift, L::Snow, 1.0),
            FillKind::Boulder => (Role::Boulder, L::Rock, 1.0),
            FillKind::IceBlock => (Role::IceBlock, L::Ice, 1.0),
            FillKind::Crates => (Role::Pallets, L::Prop, 0.0),
            FillKind::Rack => (Role::Rack, L::Metal, 0.0),
            FillKind::Workbench => (Role::Workbench, L::Prop, 0.0),
            FillKind::Furniture => (Role::Furniture, L::Prop, 0.0),
            FillKind::Snowcat => (Role::Snowcat, L::Vehicle, 0.0),
            FillKind::WindFence => (Role::WindFence, L::Metal, 0.0),
            FillKind::TyreRack => (Role::TyreRack, L::Metal, 0.0),
            FillKind::TrackRack => (Role::TrackRack, L::Metal, 0.0),
            FillKind::Winch => (Role::Winch, L::Metal, 0.0),
            FillKind::CargoNet => (Role::CargoNet, L::Prop, 0.0),
            FillKind::ToolCart => (Role::ToolCart, L::Metal, 0.0),
            FillKind::EngineStand => (Role::EngineStand, L::Metal, 0.0),
            FillKind::WingPanel => (Role::WingPanel, L::Metal, 0.0),
        };
        k.solid(role, r, base - down, top, look);
    }
}

/// The hand lines with storm lamps between the buildings (MAP.md 6): the storm's roads. Art only (posts and rope).
pub const HAND_LINES: [&[(f32, f32)]; 6] = [
    &[(436.0, 510.0), (428.0, 470.0), (416.0, 455.0)], // the Stilts to the Crew Gate
    &[(592.0, 380.0), (600.0, 362.0), (604.0, 352.0)], // the Assay Gate to the Cat Barn
    &[(318.0, 500.0), (300.0, 500.0)],                 // the Stilts to the Ship Road
    &[(647.0, 340.0), (700.0, 350.0), (728.0, 394.0)], // the Cat Barn to the Air Gate and the tower
    &[(325.0, 235.0), (296.0, 290.0), (272.0, 320.0)], // the Met Garden to the Power Plant
    &[(380.0, 562.0), (345.0, 570.0), (331.0, 577.0)], // the Stilts to the Z3 mast
];
