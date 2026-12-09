//! The kit's enterable building, `building_shell` (MAP_KIT.md 2.1 and 3.3; `design/maps/KIT_REQUESTS.md` KR-097): what a
//! building is, worked out once from its box and settings, for its collision (here) and its art
//! (`vetf_art::kit::building`), so the two cannot drift apart.
//!
//! A building is one or more **blocks** joined at their walls (an L, a T, a U, a main block with an annex or a
//! lean-to, an upper storey set back), each with its own storeys and roof. Its frame is the piece's: `s` along the
//! length, `t` across, `z` up, from the footprint's corner; the front is the `s` side (`t` 0), named as a map
//! names them: `s`, `n`, `w` (`s` 0), `e`.

use super::solids::{PartSolid, cuboid};
use super::{KitCtx, Value, fnv};
use crate::build_mode::blockout::Solid;

/// The schema's parts, by index: the walls by what they are made of, the floors, the roof's sheets, a flat roof's
/// slab, stairs, the low steps and dock, the roof's plant, chimneys.
pub mod part {
    pub const WALL_MASONRY: usize = 0;
    pub const WALL_WOOD: usize = 1;
    pub const WALL_SHEET: usize = 2;
    pub const FLOOR: usize = 3;
    pub const ROOF: usize = 4;
    pub const ROOF_SLAB: usize = 5;
    pub const STAIR: usize = 6;
    pub const STEP: usize = 7;
    pub const PLANT: usize = 8;
    pub const CHIMNEY: usize = 9;
    /// The flights and landings inside (the steel stair outside is [`STAIR`]).
    pub const FLIGHT: usize = 10;
}

/// Measures the art shares.
pub const SLAB: f32 = 0.25;
pub const CEILING: f32 = 0.12;
pub const ROOF_THICK: f32 = 0.16;
pub const LANE: f32 = 1.15;
pub const TREAD: f32 = 0.27;
/// A stair's step and landing, under its top.
pub const STEP_THICK: f32 = 0.12;
pub const OUT_STAIR_W: f32 = 1.0;
pub const DOCK_H: f32 = 0.12;
pub const DOCK_DEEP: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    S,
    N,
    W,
    E,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::S, Side::N, Side::W, Side::E];
    pub fn of(c: char) -> Option<Side> {
        Some(match c {
            's' => Side::S,
            'n' => Side::N,
            'w' => Side::W,
            'e' => Side::E,
            _ => return None,
        })
    }
    /// A side by its name: `s`, `n`, `w` or `e`, and nothing else (`none` is no side).
    pub fn named(name: &str) -> Option<Side> {
        let mut c = name.chars();
        match (c.next(), c.next()) {
            (Some(c), None) => Side::of(c),
            _ => None,
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    /// Its wall runs along `s` (the front and the back).
    pub fn along_s(self) -> bool {
        matches!(self, Side::S | Side::N)
    }
    /// At the low end of the axis across it.
    pub fn low(self) -> bool {
        matches!(self, Side::S | Side::W)
    }
    pub fn opposite(self) -> Side {
        match self {
            Side::S => Side::N,
            Side::N => Side::S,
            Side::W => Side::E,
            Side::E => Side::W,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Roof {
    Flat,
    Pitched,
    Hipped,
    Mono,
    Sawtooth,
}

impl Roof {
    fn of(name: &str) -> Option<Roof> {
        Some(match name {
            "flat" => Roof::Flat,
            "pitched" => Roof::Pitched,
            "hipped" => Roof::Hipped,
            "mono" => Roof::Mono,
            "sawtooth" => Roof::Sawtooth,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Render,
    Brick,
    Plank,
    Ribbed,
    Precast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    House,
    Terrace,
    Shop,
    Works,
    Office,
    Shed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenKind {
    Window,
    Door,
    BigDoor,
    Shop,
    Dock,
    /// A plain doorway through a wall two blocks share.
    Pass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Porch {
    None,
    Canopy,
    Porch,
}

/// A hole in a wall: from `a0` to `a1` along the wall's axis (the piece's `s` or `t`), `z0` to `z1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    pub side: Side,
    pub a0: f32,
    pub a1: f32,
    pub z0: f32,
    pub z1: f32,
    pub kind: OpenKind,
    pub floor: u32,
}

impl Opening {
    /// How far a roller door's curtain hangs down from the opening's head (0 for every other opening).
    pub fn curtain(&self) -> f32 {
        match self.kind {
            OpenKind::BigDoor | OpenKind::Dock => (self.z1 - self.z0 - 2.5).clamp(0.25, 0.9),
            _ => 0.0,
        }
    }
}

/// A stretch of a block's side that another block stands against, up to `top`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Join {
    pub side: Side,
    pub a0: f32,
    pub a1: f32,
    /// From `z0` up to `top`.
    pub z0: f32,
    pub top: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub lo: [f32; 2],
    pub hi: [f32; 2],
    pub z0: f32,
    pub floors: u32,
    pub floor_h: f32,
    /// The walls' top under the roof (a flat roof's deck).
    pub eave: f32,
    /// A flat roof's walls go on this far above the deck.
    pub parapet: f32,
    pub roof: Roof,
    /// The ridge (or a mono roof's high edge, a sawtooth's teeth) above the eave.
    pub rise: f32,
    /// The ridge runs along `s` (a sawtooth: its teeth follow one another along `s`).
    pub ridge_s: bool,
    /// A mono roof's high side.
    pub high: Side,
    pub teeth: u32,
    /// How far the roof runs past a gable.
    pub verge: f32,
    /// The walls it does not have: it stands against a neighbour's there.
    pub skip: [bool; 4],
    /// How far its roof runs on past each side, into a neighbour's roof.
    pub into: [f32; 4],
    pub joined: Vec<Join>,
    pub openings: Vec<Opening>,
}

/// A polygon in a wall's plane (`a` along the wall, `z`), or a roof's slope in space.
pub type Poly3 = Vec<[f32; 3]>;

impl Block {
    pub fn len(&self, along_s: bool) -> f32 {
        if along_s { self.hi[0] - self.lo[0] } else { self.hi[1] - self.lo[1] }
    }

    /// A side's wall: from `a0` to `a1` along it, between `c0` and `c1` across it (the wall's thickness, `c0` the
    /// outside face for a low side and the inside face for a high one). The front and back walls run the block's
    /// whole length; the end walls stand between them.
    pub fn wall_run(&self, side: Side, wall: f32) -> (f32, f32, f32, f32) {
        let k = if side.along_s() { 0 } else { 1 };
        let (mut a0, mut a1) = (self.lo[k], self.hi[k]);
        if !side.along_s() {
            a0 += if self.skip[Side::S.index()] { 0.0 } else { wall };
            a1 -= if self.skip[Side::N.index()] { 0.0 } else { wall };
        }
        let (c0, c1) =
            if side.low() { (self.lo[1 - k], self.lo[1 - k] + wall) } else { (self.hi[1 - k] - wall, self.hi[1 - k]) };
        (a0, a1, c0, c1)
    }

    /// The top of a side's wall as a rectangle (the gables and a mono roof's cheeks are [`Block::crowns`]).
    pub fn wall_top(&self) -> f32 {
        self.eave + if self.roof == Roof::Flat { self.parapet } else { 0.0 }
    }

    /// The holes of a side, each `(a0, a1, z0, z1)`.
    pub fn holes(&self, side: Side) -> Vec<[f32; 4]> {
        self.openings.iter().filter(|o| o.side == side).map(|o| [o.a0, o.a1, o.z0, o.z1]).collect()
    }

    /// The stretches of a side nothing stands against at height `z`.
    pub fn free(&self, side: Side, z: f32, wall: f32) -> Vec<(f32, f32)> {
        let (a0, a1, ..) = self.wall_run(side, wall);
        let cuts: Vec<(f32, f32)> = self
            .joined
            .iter()
            .filter(|j| j.side == side && j.z0 <= z + 0.05 && j.top > z + 0.05)
            .map(|j| (j.a0, j.a1))
            .collect();
        gaps(a0, a1, &cuts)
    }

    /// The stretches of a side's wall that carry a flat roof's parapet: where no block stands on the wall.
    pub fn parapets(&self, side: Side, wall: f32) -> Vec<(f32, f32)> {
        if self.wall_top() <= self.eave + 1e-3 { Vec::new() } else { self.free(side, self.eave + 0.05, wall) }
    }

    /// What stands on a side's wall above the eave, each a polygon `(a, z)` in the wall's plane: a pitched roof's
    /// gables, a mono roof's high wall and cheeks, a sawtooth's teeth.
    pub fn crowns(&self, side: Side) -> Vec<Vec<[f32; 2]>> {
        let (e, r) = (self.eave, self.rise);
        let k = if side.along_s() { 0 } else { 1 };
        let (a0, a1) = (self.lo[k], self.hi[k]);
        let gable_side = side.along_s() != self.ridge_s;
        match self.roof {
            Roof::Pitched if gable_side => vec![vec![[a0, e], [a1, e], [(a0 + a1) / 2.0, e + r]]],
            Roof::Mono if side == self.high => vec![vec![[a0, e], [a1, e], [a1, e + r], [a0, e + r]]],
            Roof::Mono if side != self.high.opposite() => {
                let top = if self.high.low() { a0 } else { a1 };
                vec![vec![[a0, e], [a1, e], [top, e + r]]]
            }
            Roof::Sawtooth if !gable_side => (0..self.teeth)
                .map(|i| {
                    let step = (a1 - a0) / self.teeth as f32;
                    let (p, q) = (a0 + step * i as f32, a0 + step * (i + 1) as f32);
                    vec![[p, e], [q, e], [p, e + r]]
                })
                .collect(),
            // the wall under the first tooth's glazing
            Roof::Sawtooth if side.low() => vec![vec![[a0, e], [a1, e], [a1, e + r * 0.25], [a0, e + r * 0.25]]],
            _ => Vec::new(),
        }
    }

    /// The roof's slopes, each a flat polygon in space (wound counter-clockwise seen from above), with the eaves'
    /// overhang `over`. A flat roof has none: it is its deck.
    pub fn slopes(&self, over: f32) -> Vec<Poly3> {
        let (e, r) = (self.eave, self.rise);
        // (u along the ridge, v across it) to the piece's (s, t)
        let (ku, kv) = if self.ridge_s { (0, 1) } else { (1, 0) };
        let (u0, u1, v0, v1) = (self.lo[ku], self.hi[ku], self.lo[kv], self.hi[kv]);
        let p = |u: f32, v: f32, z: f32| if self.ridge_s { [u, v, z] } else { [v, u, z] };
        let fix = |mut q: Poly3| {
            if !self.ridge_s {
                q.reverse();
            }
            q
        };
        let (end_lo, end_hi) = if self.ridge_s { (Side::W, Side::E) } else { (Side::S, Side::N) };
        let (side_lo, side_hi) = if self.ridge_s { (Side::S, Side::N) } else { (Side::W, Side::E) };
        let verge = self.verge;
        // how far the roof runs past a side: into a neighbour's roof where it joins one; over a lower neighbour (or
        // into a higher one's wall) a hand's width; else its own verge or eave
        let into = |side: Side| self.into[side.index()] > 0.0;
        let past = |side: Side, own: f32| {
            if into(side) {
                self.into[side.index()]
            } else if self.joined.iter().any(|j| j.side == side) {
                own.min(0.1)
            } else {
                own
            }
        };
        let (vm, hs) = ((v0 + v1) / 2.0, (v1 - v0) / 2.0);
        match self.roof {
            Roof::Flat => Vec::new(),
            Roof::Pitched => {
                let (a, b) = (u0 - past(end_lo, verge), u1 + past(end_hi, verge));
                let low = e - r * over / hs;
                vec![
                    fix(vec![p(a, v0 - over, low), p(b, v0 - over, low), p(b, vm, e + r), p(a, vm, e + r)]),
                    fix(vec![p(a, vm, e + r), p(b, vm, e + r), p(b, v1 + over, low), p(a, v1 + over, low)]),
                ]
            }
            Roof::Hipped => {
                let run = hs.min((u1 - u0) / 2.0 - 0.05);
                let low = e - r * over / hs;
                let (hip_lo, hip_hi) = (!into(end_lo), !into(end_hi));
                let (a, b) = (
                    if hip_lo { u0 - over } else { u0 - past(end_lo, 0.0) },
                    if hip_hi { u1 + over } else { u1 + past(end_hi, 0.0) },
                );
                let (ra, rb) = (if hip_lo { u0 + run } else { a }, if hip_hi { u1 - run } else { b });
                let mut out = vec![
                    fix(vec![p(a, v0 - over, low), p(b, v0 - over, low), p(rb, vm, e + r), p(ra, vm, e + r)]),
                    fix(vec![p(ra, vm, e + r), p(rb, vm, e + r), p(b, v1 + over, low), p(a, v1 + over, low)]),
                ];
                if hip_lo {
                    out.push(fix(vec![p(a, v1 + over, low), p(a, v0 - over, low), p(ra, vm, e + r)]));
                }
                if hip_hi {
                    out.push(fix(vec![p(b, v0 - over, low), p(b, v1 + over, low), p(rb, vm, e + r)]));
                }
                out
            }
            Roof::Mono => {
                // the fall runs across the high side's wall
                let along_s = self.high.along_s();
                let (k, c) = if along_s { (0, 1) } else { (1, 0) };
                let (a0, a1) = (self.lo[k] - verge, self.hi[k] + verge);
                let span = self.hi[c] - self.lo[c];
                let tall = past(self.high, over * 0.5);
                let (ch, cl, zh, zl) = if self.high.low() {
                    (self.lo[c] - tall, self.hi[c] + over, e + r + r * tall / span, e - r * over / span)
                } else {
                    (self.hi[c] + tall, self.lo[c] - over, e + r + r * tall / span, e - r * over / span)
                };
                let q = |a: f32, c: f32, z: f32| if along_s { [a, c, z] } else { [c, a, z] };
                let mut poly = vec![q(a0, cl, zl), q(a1, cl, zl), q(a1, ch, zh), q(a0, ch, zh)];
                // counter-clockwise from above
                if (self.high.low()) == along_s {
                    poly.reverse();
                }
                vec![poly]
            }
            Roof::Sawtooth => {
                // the first tooth's high edge stands a little proud of its wall, the last one's low edge runs on over
                // its wall as an eave (where no neighbour stands)
                let step = (u1 - u0) / self.teeth as f32;
                let last = if self.joined.iter().any(|j| j.side == end_hi) { 0.05 } else { over * 0.5 };
                (0..self.teeth)
                    .map(|i| {
                        let (a, b) = (u0 + step * i as f32, u0 + step * (i + 1) as f32);
                        let (da, db) = (if i == 0 { 0.03 } else { 0.0 }, if i + 1 == self.teeth { last } else { 0.0 });
                        let (za, zb) = (e + r + r * da / step, e - r * db / step);
                        // (its sides stop at a neighbour's wall)
                        let (w0, w1) = (v0 - past(side_lo, over), v1 + past(side_hi, over));
                        fix(vec![p(a - da, w0, za), p(b + db, w0, zb), p(b + db, w1, zb), p(a - da, w1, za)])
                    })
                    .collect()
            }
        }
    }

    /// A sawtooth roof's upright lights, each `(u, v0, v1, z0, z1)`: at `u` along the teeth, across the block.
    pub fn lights(&self) -> Vec<[f32; 5]> {
        if self.roof != Roof::Sawtooth {
            return Vec::new();
        }
        let (ku, kv) = if self.ridge_s { (0, 1) } else { (1, 0) };
        let step = (self.hi[ku] - self.lo[ku]) / self.teeth as f32;
        (0..self.teeth)
            .map(|i| {
                let low = if i == 0 { self.eave + self.rise * 0.25 } else { self.eave };
                [self.lo[ku] + step * i as f32, self.lo[kv], self.hi[kv], low, self.eave + self.rise]
            })
            .collect()
    }
}

/// The stairs inside: a well in the main block's back corner, two lanes wide. Every storey is climbed by two half
/// flights with a landing between them: the first in the lane on the room's side, away from the well's mouth, the
/// second back along the wall to the floor above, where the next storey's first half starts beside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stairwell {
    /// The well's mouth: where the flights start and arrive.
    pub s0: f32,
    /// +1: the flights run toward `+s` from the mouth; -1: toward `-s`.
    pub dir: f32,
    /// A half flight's length.
    pub run: f32,
    /// The wall's inside face the lanes lie along.
    pub back: f32,
    /// A half flight's steps.
    pub half: u32,
    pub floor_h: f32,
    /// The storeys climbed.
    pub flights: u32,
}

impl Stairwell {
    /// A lane across (`t`): 0 at the wall, 1 on the room's side.
    pub fn lane(&self, k: u32) -> (f32, f32) {
        let far = self.back - LANE * (k % 2) as f32;
        (far - LANE, far)
    }
    pub fn rise(&self) -> f32 {
        self.floor_h / (2 * self.half) as f32
    }
    /// `d` from the mouth along the flights, as `s`.
    pub fn at(&self, d: f32) -> f32 {
        self.s0 + self.dir * d
    }
    fn span(&self, d0: f32, d1: f32) -> (f32, f32) {
        let (a, b) = (self.at(d0), self.at(d1));
        (a.min(b), a.max(b))
    }
    /// Step `i` of the storey `k`'s climb: `(s0, s1, t0, t1, top)`.
    pub fn step(&self, k: u32, i: u32) -> [f32; 5] {
        let z = k as f32 * self.floor_h + self.rise() * (i + 1) as f32;
        let (d0, lane) =
            if i < self.half { (i as f32 * TREAD, 1) } else { (self.run - (i - self.half + 1) as f32 * TREAD, 0) };
        let ((s0, s1), (t0, t1)) = (self.span(d0, d0 + TREAD), self.lane(lane));
        [s0, s1, t0, t1, z]
    }
    /// The landing halfway up storey `k`: `(s0, t0, s1, t1)` and its top.
    pub fn landing(&self, k: u32) -> ([f32; 4], f32) {
        let (s0, s1) = self.span(self.run, self.run + LANE);
        ([s0, self.back - 2.0 * LANE, s1, self.back], k as f32 * self.floor_h + self.rise() * self.half as f32)
    }
    /// The well: `(s0, t0, s1, t1)`.
    pub fn well(&self) -> [f32; 4] {
        let (s0, s1) = self.span(0.0, self.run + LANE);
        [s0, self.back - 2.0 * LANE, s1, self.back]
    }
}

/// A steel stair outside, along a wall, up to a landing at the first floor's door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutStair {
    pub side: Side,
    pub a0: f32,
    pub run: f32,
    pub landing: f32,
    pub steps: u32,
    pub top: f32,
    /// Across: from the wall's face outward.
    pub c0: f32,
    pub c1: f32,
}

/// A low slab outside a door: a loading dock's apron or a porch's step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pad {
    pub lo: [f32; 2],
    pub hi: [f32; 2],
    pub h: f32,
    pub side: Side,
    pub dock: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlantKind {
    Ac,
    Tank,
    Head,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub kind: PlantKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub blocks: Vec<Block>,
    pub wall: f32,
    pub over: f32,
    pub style: Style,
    pub usage: Use,
    pub porch: Porch,
    pub stair: Option<Stairwell>,
    pub out_stair: Option<OutStair>,
    pub pads: Vec<Pad>,
    /// Chimneys: `(s0, t0, s1, t1, z0, z1)`.
    pub chimneys: Vec<[f32; 6]>,
    pub plant: Vec<Plant>,
    pub seed: u32,
    /// The side the front door is on: its door has the porch.
    pub door_side: Side,
    /// The end a works' dock is at.
    pub dock_side: Side,
    /// The box keeps the steps, porches, docks, stairs and eaves inside it (`footprint: plot`); or it is the walls'.
    pub plot: bool,
    /// The ground left free inside the box on each side, for those.
    pub apron: [f32; 4],
    /// The box's length and width.
    pub size: [f32; 2],
}

/// 0..1 from a seed and a counter: the same on every machine.
pub fn unit(seed: u32, n: u32) -> f32 {
    (fnv(&n.to_le_bytes(), seed as u64) >> 40) as f32 / (1u64 << 24) as f32
}

/// What is left of `a0..a1` outside the `cuts`.
pub fn gaps(a0: f32, a1: f32, cuts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut cuts: Vec<(f32, f32)> = cuts.iter().copied().filter(|c| c.1 > a0 && c.0 < a1).collect();
    cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
    let (mut out, mut at) = (Vec::new(), a0);
    for (c0, c1) in cuts {
        if c0 > at + 1e-3 {
            out.push((at, c0));
        }
        at = at.max(c1);
    }
    if a1 > at + 1e-3 {
        out.push((at, a1));
    }
    out
}

/// A wall's rectangle `a0..a1` by `z0..z1` less its holes, as upright strips cut at every hole's edge (the way
/// SKYFOOT's wall pieces are cut): each `(a0, a1, z0, z1)`.
pub fn wall_spans(a0: f32, a1: f32, z0: f32, z1: f32, holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut cuts = vec![a0, a1];
    for h in holes {
        for a in [h[0], h[1]] {
            if a > a0 + 1e-3 && a < a1 - 1e-3 {
                cuts.push(a);
            }
        }
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|p, q| (*p - *q).abs() < 1e-3);
    let mut out: Vec<[f32; 4]> = Vec::new();
    for w in cuts.windows(2) {
        let mid = (w[0] + w[1]) / 2.0;
        let open: Vec<(f32, f32)> = holes.iter().filter(|h| h[0] < mid && h[1] > mid).map(|h| (h[2], h[3])).collect();
        for (p, q) in gaps(z0, z1, &open) {
            // a strip the same height as the one before it carries on
            match out.last_mut() {
                Some(l)
                    if (l[1] - w[0]).abs() < 1e-3
                        && (l[2] - p).abs() < 1e-3
                        && (l[3] - q).abs() < 1e-3
                        && open.is_empty() =>
                {
                    l[1] = w[1]
                }
                _ => out.push([w[0], w[1], p, q]),
            }
        }
    }
    out
}

/// A rectangle less a hole, as up to four rectangles: each `(s0, t0, s1, t1)`.
pub fn rect_less(r: [f32; 4], hole: Option<[f32; 4]>) -> Vec<[f32; 4]> {
    let Some(h) = hole else { return vec![r] };
    let h = [h[0].max(r[0]), h[1].max(r[1]), h[2].min(r[2]), h[3].min(r[3])];
    if h[0] >= h[2] || h[1] >= h[3] {
        return vec![r];
    }
    let mut out = Vec::new();
    for q in [[r[0], r[1], h[0], r[3]], [h[2], r[1], r[2], r[3]], [h[0], r[1], h[2], h[1]], [h[0], h[3], h[2], r[3]]] {
        if q[2] - q[0] > 1e-3 && q[3] - q[1] > 1e-3 {
            out.push(q);
        }
    }
    out
}

impl Shell {
    pub fn of(ctx: &KitCtx) -> Shell {
        let [box_len, box_wid, height] = ctx.size;
        let set = ctx.settings;
        let seed = match set.int("seed") {
            0 => ctx.seed,
            n => n as u32,
        };
        let vary = set.num("vary").clamp(0.0, 1.0);
        let u = |n: u32| unit(seed, n);
        let wall = set.num("wall_m").clamp(0.12, 0.6);
        let over = set.num("eave_m").clamp(0.0, 0.8);
        let style = match set.text("style") {
            "brick" => Style::Brick,
            "plank" => Style::Plank,
            "ribbed" => Style::Ribbed,
            "precast" => Style::Precast,
            _ => Style::Render,
        };
        let usage = match set.text("use") {
            "terrace" => Use::Terrace,
            "shop" => Use::Shop,
            "works" => Use::Works,
            "office" => Use::Office,
            "shed" => Use::Shed,
            _ => Use::House,
        };
        // a terrace's unit stands between its neighbours: one block, or one set back on another
        let form = match (usage, set.text("form")) {
            (Use::Terrace, "setback") => "setback",
            (Use::Terrace, _) => "box",
            (_, form) => form,
        };
        let mut roof = Roof::of(set.text("roof")).unwrap_or(Roof::Pitched);
        if vary > 0.0 && u(5) < 0.3 * vary {
            roof = match roof {
                Roof::Pitched => Roof::Hipped,
                Roof::Hipped => Roof::Pitched,
                r => r,
            };
        }
        // a terrace's roof ends at its party walls: it has no hips and no teeth
        if usage == Use::Terrace && matches!(roof, Roof::Hipped | Roof::Sawtooth) {
            roof = Roof::Pitched;
        }
        let floor_h = (set.num("floor_h_m") * (1.0 + 0.08 * vary * (2.0 * u(2) - 1.0))).clamp(2.2, 8.0);
        let pitch = (set.num("pitch_deg") * (1.0 + 0.3 * vary * (2.0 * u(4) - 1.0))).clamp(5.0, 60.0).to_radians();
        let parapet_want = (set.num("parapet_m") + 0.25 * vary * (2.0 * u(7) - 1.0)).max(0.15);
        let flip = set.flag("flip") != (vary > 0.0 && u(6) < 0.5);
        let door_side = Side::named(set.text("door_side")).unwrap_or(Side::S);
        let plot = set.text("footprint") != "walls";
        // a works' dock is at an end: the one no annex stands at
        let dock_side = if matches!(form, "annex" | "lean_to") && !flip { Side::E } else { Side::W };
        let mut porch = match (set.text("porch"), usage) {
            ("none", _) => Porch::None,
            ("canopy", _) => Porch::Canopy,
            ("porch", _) => Porch::Porch,
            (_, Use::House) => Porch::Porch,
            (_, Use::Terrace | Use::Office) => Porch::Canopy,
            _ => Porch::None,
        };

        // the ground the building keeps free inside its box, a side at a time: for the eaves, the front door's porch
        // or canopy, a door's step, a shop's awning, a roller door's bollards, the dock and the stair outside
        let mut apron = [0.0f32; 4];
        if plot {
            let eaves = if roof == Roof::Flat { 0.08 } else { over };
            for side in Side::ALL {
                let party = usage == Use::Terrace && side != door_side && side != door_side.opposite();
                apron[side.index()] = if party { 0.0 } else { eaves };
            }
            let door = |p: Porch| match p {
                Porch::Porch => 1.46,
                Porch::Canopy => 0.96,
                Porch::None => 0.62,
            };
            let mut needs: Vec<(Side, f32)> = Vec::new();
            let list = set.list("openings");
            if list.is_empty() {
                needs.push((
                    door_side,
                    match usage {
                        Use::House | Use::Terrace | Use::Office => door(porch),
                        Use::Shop => 1.2,
                        Use::Works | Use::Shed => 0.75,
                    },
                ));
                if usage != Use::Shed {
                    needs.push((door_side.opposite(), 0.62));
                }
                if usage == Use::Works {
                    needs.push((dock_side, DOCK_DEEP + 0.12));
                }
                match form {
                    "annex" | "lean_to" => needs.push((if flip { Side::E } else { Side::W }, 0.62)),
                    "l" | "t" | "u" => needs.push((Side::S, 0.62)),
                    _ => {}
                }
            } else {
                for item in list {
                    let Value::List(v) = item else { continue };
                    let (Some(Value::Text(name)), Some(Value::Text(kind))) = (v.first(), v.get(3)) else { continue };
                    let Some(side) = name.chars().next().and_then(Side::of) else { continue };
                    let m = match kind.as_str() {
                        "door" if side == door_side => door(porch),
                        "door" => 0.62,
                        "shop" => 1.2,
                        "big_door" => 0.75,
                        "dock" => DOCK_DEEP + 0.12,
                        _ => 0.0,
                    };
                    needs.push((side, m));
                }
            }
            if let Some(side) = Side::named(set.text("outside_stair")) {
                needs.push((side, OUT_STAIR_W + 0.1));
            }
            for (side, m) in needs {
                apron[side.index()] = apron[side.index()].max(m);
            }
            // a small box keeps most of itself for the walls
            for (a, b, dim) in [(Side::W, Side::E, box_len), (Side::S, Side::N, box_wid)] {
                let (total, most) = (apron[a.index()] + apron[b.index()], (dim - (dim * 0.62).max(2.6)).max(0.0));
                if total > most {
                    let f = most / total;
                    apron[a.index()] *= f;
                    apron[b.index()] *= f;
                }
            }
            let at_door = apron[door_side.index()];
            porch = match porch {
                Porch::Porch if at_door < 1.45 => {
                    if at_door >= 0.95 {
                        Porch::Canopy
                    } else {
                        Porch::None
                    }
                }
                Porch::Canopy if at_door < 0.95 => Porch::None,
                p => p,
            };
        }
        let (x0, y0, x1, y1) = (
            apron[Side::W.index()],
            apron[Side::S.index()],
            box_len - apron[Side::E.index()],
            box_wid - apron[Side::N.index()],
        );
        let (len, wid) = (x1 - x0, y1 - y0);
        let front = wid * 0.14 * vary * u(3);
        let depth = (wid - front) * set.num("depth_share").clamp(0.3, 0.9);
        let share = set.num("wing_share").clamp(0.15, 0.7);

        // the main block's footprint by the form
        let (mut lo, mut hi) = ([x0, y0 + front], [x1, y1]);
        let wing_len = (len * share).max(wall * 2.0 + 1.6);
        match form {
            "l" | "t" | "u" => lo[1] = y1 - depth,
            "annex" | "lean_to" => {
                if flip {
                    hi[0] = x1 - wing_len;
                } else {
                    lo[0] = x0 + wing_len;
                }
            }
            _ => {}
        }
        // a roof's ridge runs along its block's longer side; a terrace's along its street
        let ridge_for = |lo: [f32; 2], hi: [f32; 2]| {
            if usage == Use::Terrace { door_side.along_s() } else { hi[0] - lo[0] >= hi[1] - lo[1] }
        };
        let rise_for = |r: Roof, lo: [f32; 2], hi: [f32; 2]| {
            let across = if ridge_for(lo, hi) { hi[1] - lo[1] } else { hi[0] - lo[0] };
            match r {
                Roof::Flat => 0.0,
                Roof::Pitched | Roof::Hipped => across / 2.0 * pitch.tan(),
                Roof::Mono => (hi[1] - lo[1]) * (pitch * 0.5).tan(),
                Roof::Sawtooth => 1.2 + 0.1 * across.min(12.0),
            }
        };
        // its storeys: as many as asked or as fit under the roof
        let crown = |r: Roof| if r == Roof::Flat { parapet_want } else { rise_for(r, lo, hi).min(height * 0.45) };
        let top_floors = if form == "setback" { (set.int("wing_floors").max(1)) as u32 } else { 0 };
        // the room kept over the top storey: a flat roof's plant stands inside a plot's box, a parapet or a low
        // roof takes 0.4 m at the least
        let plant_room = if plot && set.num("plant") > 0.0 { 1.55 } else { 0.0 };
        let head = |r: Roof| if r == Roof::Flat { parapet_want.min(0.4).max(plant_room) } else { crown(r).min(0.4) };
        let mut floors = match set.int("floors") {
            // a roof may come out flatter than its pitch to let a storey in
            0 if roof == Roof::Flat => (((height - parapet_want.max(plant_room)) / floor_h).floor() as u32).max(1),
            0 => (((height - crown(roof) * 0.45) / floor_h).floor() as u32).max(1),
            n => n as u32,
        };
        if vary > 0.0 && floors > 1 && u(1) < 0.45 * vary {
            floors -= 1;
        }
        while floors > 1 && floors as f32 * floor_h + head(roof) > height {
            floors -= 1;
        }
        let floor_h = floor_h.min((height - head(roof).max(0.4)).max(2.0) / floors as f32);
        let block = |lo: [f32; 2], hi: [f32; 2], z0: f32, floors: u32, roof: Roof| {
            let eave = z0 + floors as f32 * floor_h;
            let room = (height - eave).max(0.0);
            let ridge_s = ridge_for(lo, hi);
            let long = if ridge_s { hi[0] - lo[0] } else { hi[1] - lo[1] };
            Block {
                lo,
                hi,
                z0,
                floors,
                floor_h,
                eave,
                parapet: if roof == Roof::Flat { parapet_want.min(room) } else { 0.0 },
                roof,
                rise: rise_for(roof, lo, hi).min(room).max(if roof == Roof::Flat { 0.0 } else { 0.3 }),
                ridge_s,
                high: Side::S,
                teeth: ((long / 5.0).round() as u32).max(2),
                // (a terrace's roof stops a little short of its party walls' faces: the two do not share a plane)
                verge: if usage == Use::Terrace { -0.012 } else { over * 0.6 },
                skip: [false; 4],
                into: [0.0; 4],
                joined: Vec::new(),
                openings: Vec::new(),
            }
        };
        let mut blocks = Vec::new();
        if form == "setback" && floors > top_floors {
            let low = floors - top_floors;
            let mut base = block(lo, hi, 0.0, low, Roof::Flat);
            base.parapet = parapet_want.min(1.0);
            let inset = ((hi[0] - lo[0]).min(hi[1] - lo[1]) * 0.16).clamp(1.0, 3.0);
            let (ulo, uhi) = ([lo[0] + inset, lo[1] + inset], [hi[0] - inset, hi[1]]);
            let top = block(ulo, uhi, base.eave, top_floors, roof);
            base.joined.push(Join {
                side: Side::N,
                a0: ulo[0],
                a1: uhi[0],
                z0: base.eave,
                top: top.wall_top() + top.rise,
            });
            blocks.push(base);
            blocks.push(top);
        } else {
            blocks.push(block(lo, hi, 0.0, floors, roof));
        }

        // the wings: a wing as high as the main block runs its ridge into a ridged roof or shares a flat one; under
        // any other roof, and as an annex or a lean-to, it stays lower
        let main_eave = blocks[0].eave;
        let lean = matches!(form, "annex" | "lean_to");
        let mut wing_roof = match (set.text("wing_roof"), form) {
            ("auto", "annex") => Roof::Flat,
            ("auto", "lean_to") => Roof::Mono,
            ("auto", _) => roof,
            (name, _) => Roof::of(name).unwrap_or(roof),
        };
        let mut wing_floors = match (set.int("wing_floors"), lean) {
            (0, true) => 1,
            (0, false) => floors,
            (n, _) => (n as u32).min(floors),
        };
        let ridged = matches!(roof, Roof::Pitched | Roof::Hipped);
        let mut drop = 0.0f32;
        if wing_floors == floors {
            if lean {
                drop = if form == "lean_to" { 0.9 } else { 0.6 };
            } else if ridged {
                if !matches!(wing_roof, Roof::Pitched | Roof::Hipped) {
                    wing_roof = roof;
                }
            } else if roof == Roof::Flat {
                wing_roof = Roof::Flat;
            } else if floors > 1 {
                wing_floors = floors - 1;
            } else {
                drop = 0.9;
            }
        }
        let drop = drop.min(main_eave - 2.2).max(0.0);
        let mut wings: Vec<([f32; 2], [f32; 2], Side)> = Vec::new();
        match form {
            "l" => {
                let a = if flip { x1 - wing_len } else { x0 };
                wings.push(([a, y0 + front], [a + wing_len, y1 - depth], Side::N));
            }
            "t" => {
                let a = x0 + (len - wing_len) / 2.0;
                wings.push(([a, y0 + front], [a + wing_len, y1 - depth], Side::N));
            }
            "u" => {
                let w = (wing_len * 0.7).max(wall * 2.0 + 1.6).min(len * 0.4);
                wings.push(([x0, y0 + front], [x0 + w, y1 - depth], Side::N));
                wings.push(([x1 - w, y0 + front], [x1, y1 - depth], Side::N));
            }
            "annex" | "lean_to" => {
                let inset = if form == "annex" { (wid - front) * 0.12 } else { (wid - front) * 0.06 };
                if flip {
                    wings.push(([x1 - wing_len, y0 + front + inset], [x1, y1 - inset], Side::W));
                } else {
                    wings.push(([x0, y0 + front + inset], [x0 + wing_len, y1 - inset], Side::E));
                }
            }
            _ => {}
        }
        for (wlo, whi, toward) in wings {
            let mut b = block(wlo, whi, 0.0, wing_floors, wing_roof);
            b.eave -= drop;
            b.skip[toward.index()] = true;
            b.high = toward;
            let k = if toward.along_s() { 0 } else { 1 };
            let main = &mut blocks[0];
            let level = b.eave >= main.eave - 0.05;
            let head = (main.eave - b.eave - 0.25).max(0.3);
            match b.roof {
                Roof::Pitched | Roof::Hipped => {
                    // its ridge runs at the main block; as high as it, the roof runs on into the main roof's slope
                    b.ridge_s = !toward.along_s();
                    let half = (if b.ridge_s { whi[1] - wlo[1] } else { whi[0] - wlo[0] }) / 2.0;
                    b.rise = (half * pitch.tan()).max(0.3);
                    if level && matches!(main.roof, Roof::Pitched | Roof::Hipped) && main.ridge_s != b.ridge_s {
                        b.rise = b.rise.min(main.rise * 0.85);
                        let across =
                            (if main.ridge_s { main.hi[1] - main.lo[1] } else { main.hi[0] - main.lo[0] }) / 2.0;
                        b.into[toward.index()] = (b.rise / main.rise * across + over).min(across);
                    } else if level {
                        b.rise = b.rise.min(main.rise);
                    } else {
                        b.rise = b.rise.min(head);
                    }
                }
                Roof::Flat => b.parapet = if level { main.parapet } else { parapet_want.min(0.6).min(head) },
                Roof::Mono => {
                    let span = if toward.along_s() { whi[1] - wlo[1] } else { whi[0] - wlo[0] };
                    b.rise = (span * (pitch * 0.5).tan()).clamp(0.3, head);
                }
                Roof::Sawtooth => b.rise = b.rise.min(head),
            }
            let long = if b.ridge_s { whi[0] - wlo[0] } else { whi[1] - wlo[1] };
            b.teeth = ((long / 5.0).round() as u32).max(2);
            let top = b.wall_top() + if matches!(b.roof, Roof::Flat) { 0.0 } else { b.rise };
            main.joined.push(Join { side: toward.opposite(), a0: b.lo[k], a1: b.hi[k], z0: 0.0, top });
            b.joined.push(Join { side: toward, a0: b.lo[k], a1: b.hi[k], z0: 0.0, top: main.wall_top() + main.rise });
            blocks.push(b);
        }

        // the stairs inside: a well in the main block's back corner (and up through the set-back storeys over it)
        let stacked = form == "setback" && blocks.len() > 1;
        let total = blocks[0].floors + if stacked { blocks[1].floors } else { 0 };
        let half = ((floor_h / 0.19 / 2.0).ceil() as u32).max(2);
        let run = half as f32 * TREAD;
        let inner = if stacked { &blocks[1] } else { &blocks[0] };
        let (ia, ib) = (inner.lo[0] + wall, inner.hi[0] - wall);
        let deep = inner.hi[1] - inner.lo[1] - 2.0 * wall;
        let roomy = ib - ia >= run + LANE + 1.1 && deep >= 2.0 * LANE + 1.1;
        let east = !(vary > 0.0 && u(8) < 0.5);
        let stair = (set.flag("stairs") && total > 1 && roomy).then(|| Stairwell {
            s0: if east { ib - run - LANE } else { ia + run + LANE },
            dir: if east { 1.0 } else { -1.0 },
            run,
            back: blocks[0].hi[1] - wall,
            half,
            floor_h,
            flights: total - 1,
        });

        let mut shell = Shell {
            blocks,
            wall,
            over,
            style,
            usage,
            porch,
            stair,
            out_stair: None,
            pads: Vec::new(),
            chimneys: Vec::new(),
            plant: Vec::new(),
            seed,
            door_side,
            dock_side,
            plot,
            apron,
            size: [box_len, box_wid],
        };
        shell.open(ctx);
        shell.outside_stair(set.text("outside_stair"));
        shell.passes();
        shell.dress(set.int("chimneys").max(0) as u32, set.num("plant").clamp(0.0, 1.0), height);
        shell
    }

    /// How far a thing can stand out from a block's side on the ground: to the box's edge where the box is the plot.
    pub fn room(&self, b: &Block, side: Side) -> f32 {
        if !self.plot {
            return f32::MAX;
        }
        match side {
            Side::S => b.lo[1],
            Side::N => self.size[1] - b.hi[1],
            Side::W => b.lo[0],
            Side::E => self.size[0] - b.hi[0],
        }
    }

    /// Put an opening in block `b`'s wall, where the wall is free: `at` its middle along the side from the block's
    /// corner, `w` wide, from `sill` over storey `floor`'s floor, `h` high.
    #[allow(clippy::too_many_arguments)]
    fn cut(&mut self, b: usize, side: Side, at: f32, floor: u32, kind: OpenKind, w: f32, h: f32, sill: f32) -> bool {
        let wall = self.wall;
        let blk = &self.blocks[b];
        if blk.skip[side.index()] || floor >= blk.floors || w < 0.3 || h < 0.3 {
            return false;
        }
        let k = if side.along_s() { 0 } else { 1 };
        let (r0, r1, ..) = blk.wall_run(side, wall);
        let edge = if side.along_s() { wall + 0.15 } else { 0.15 };
        let (a0, a1) = ((blk.lo[k] + at - w / 2.0).max(r0 + edge), (blk.lo[k] + at + w / 2.0).min(r1 - edge));
        let z0 = blk.z0 + floor as f32 * blk.floor_h + sill.max(0.0);
        let z1 = (z0 + h).min(blk.z0 + (floor + 1) as f32 * blk.floor_h - 0.3).min(blk.wall_top() - 0.25);
        if a1 - a0 < 0.4 || z1 - z0 < 0.4 {
            return false;
        }
        // not where a neighbour stands against the wall, nor across another opening
        if blk.joined.iter().any(|j| j.side == side && j.top > z0 && j.z0 < z1 && j.a0 < a1 + 0.2 && j.a1 > a0 - 0.2) {
            return false;
        }
        if blk
            .openings
            .iter()
            .any(|o| o.side == side && o.a0 < a1 + 0.15 && o.a1 > a0 - 0.15 && o.z0 < z1 + 0.1 && o.z1 > z0 - 0.1)
        {
            return false;
        }
        self.blocks[b].openings.push(Opening { side, a0, a1, z0, z1, kind, floor });
        true
    }

    /// Where along a side (from the block's corner) something `half` wide each way stands clear of the wall's ends and
    /// of the neighbours: `at` if it does there, else the nearest such place, else the middle of the longest free
    /// stretch.
    fn clear_at(&self, b: usize, side: Side, at: f32, half: f32) -> f32 {
        let blk = &self.blocks[b];
        let lo = blk.lo[if side.along_s() { 0 } else { 1 }];
        let free = blk.free(side, blk.z0 + 1.0, self.wall);
        let mut best: Option<f32> = None;
        for (p, q) in &free {
            let (p, q) = (p - lo + half, q - lo - half);
            if q >= p {
                let c = at.clamp(p, q);
                if best.is_none_or(|x| (c - at).abs() < (x - at).abs()) {
                    best = Some(c);
                }
            }
        }
        best.unwrap_or_else(|| {
            free.iter()
                .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
                .map(|(p, q)| (p + q) / 2.0 - lo)
                .unwrap_or(at)
        })
    }

    /// The openings: the map's list (`[side, at_m, floor, kind, w, h, sill]`, the side's letter followed by a
    /// block's number for a wing's wall), or by the building's use when the list is empty.
    fn open(&mut self, ctx: &KitCtx) {
        let list = ctx.settings.list("openings");
        if !list.is_empty() {
            for item in list {
                let Value::List(v) = item else { continue };
                let (text, num) = (
                    |i: usize| if let Some(Value::Text(t)) = v.get(i) { t.as_str() } else { "" },
                    |i: usize| {
                        if let Some(Value::Num(n)) = v.get(i) { *n as f32 } else { 0.0 }
                    },
                );
                let mut name = text(0).chars();
                let Some(side) = name.next().and_then(Side::of) else { continue };
                let b = name.as_str().parse::<usize>().unwrap_or(0);
                if b >= self.blocks.len() {
                    continue;
                }
                let kind = match text(3) {
                    "door" => OpenKind::Door,
                    "big_door" => OpenKind::BigDoor,
                    "shop" => OpenKind::Shop,
                    "dock" => OpenKind::Dock,
                    _ => OpenKind::Window,
                };
                self.cut(b, side, num(1), num(2).max(0.0) as u32, kind, num(4), num(5), num(6));
            }
            return;
        }
        let set = ctx.settings;
        let usage = self.usage;
        let door_side = self.door_side;
        let bay = set.num("bay_m").clamp(1.6, 12.0);
        let seed = self.seed;
        for b in 0..self.blocks.len() {
            let blk = self.blocks[b].clone();
            let wing = b > 0 && blk.z0 == 0.0;
            for side in Side::ALL {
                if blk.skip[side.index()] {
                    continue;
                }
                let k = if side.along_s() { 0 } else { 1 };
                let long = blk.hi[k] - blk.lo[k];
                let n = ((long - 0.8) / bay).floor().max(1.0) as u32;
                // a narrow house front still has a door and a window side by side
                let n = if matches!(usage, Use::House | Use::Terrace) && n == 1 && long >= 4.6 { 2 } else { n };
                let pitch = long / n as f32;
                let mid = |i: u32| pitch * (i as f32 + 0.5);
                let front = side == door_side && !wing;
                let back = side == door_side.opposite() && !wing;
                let party = usage == Use::Terrace && side != door_side && side != door_side.opposite();
                if party {
                    continue;
                }
                // the ground floor's doors first, then windows wherever a bay is still whole
                let door_bay = if n > 2 { (unit(seed, 40 + b as u32) * n as f32) as u32 % n } else { 0 };
                let room = blk.floor_h - 0.45;
                // what a door has beside it: a porch's posts, a canopy, a roller door's guides and bollards
                let beside = match self.porch {
                    Porch::Porch => 0.62,
                    Porch::Canopy => 0.4,
                    Porch::None => 0.25,
                };
                if front {
                    match usage {
                        Use::House | Use::Terrace => {
                            let at = self.clear_at(b, side, mid(door_bay), 0.5 + beside);
                            self.cut(b, side, at, 0, OpenKind::Door, 1.0, 2.1, 0.0);
                        }
                        Use::Shop => {
                            let at = self.clear_at(b, side, mid(door_bay), 0.55 + beside);
                            self.cut(b, side, at, 0, OpenKind::Door, 1.1, 2.3, 0.0);
                            for i in (0..n).filter(|i| *i != door_bay) {
                                self.cut(b, side, mid(i), 0, OpenKind::Shop, pitch - 0.7, room.min(2.1), 0.5);
                            }
                        }
                        Use::Office => {
                            let at = self.clear_at(b, side, mid(n / 2), 0.9 + beside);
                            self.cut(b, side, at, 0, OpenKind::Door, 1.8, 2.4, 0.0);
                        }
                        Use::Works => {
                            let w = (pitch * 0.9).min(4.6);
                            let at = self.clear_at(b, side, mid(n / 2), w / 2.0 + 0.6);
                            self.cut(b, side, at, 0, OpenKind::BigDoor, w, (room - 0.2).min(4.2), 0.0);
                            if n > 1 {
                                self.cut(b, side, mid(0) - pitch * 0.2, 0, OpenKind::Door, 1.0, 2.1, 0.0);
                            }
                        }
                        Use::Shed => {
                            let w = (long * 0.5).min(3.0);
                            let at = self.clear_at(b, side, mid(n / 2), w / 2.0 + 0.6);
                            self.cut(b, side, at, 0, OpenKind::BigDoor, w, room.min(2.5), 0.0);
                        }
                    }
                } else if back && usage != Use::Shed {
                    // away from the stairs' well in the back corner
                    let at = match self.stair {
                        Some(st) if b == 0 && door_side == Side::S && st.dir < 0.0 => {
                            mid(n - 1).max(st.s0 + 0.9 - blk.lo[0])
                        }
                        Some(st) if b == 0 && door_side == Side::S => mid(0).min(st.s0 - 0.9 - blk.lo[0]),
                        _ => mid(0),
                    };
                    self.cut(b, side, at, 0, OpenKind::Door, 1.0, 2.1, 0.0);
                } else if usage == Use::Works && side == self.dock_side && !wing {
                    let w = (pitch * 0.7).min(3.2);
                    let at = self.clear_at(b, side, mid(n / 2), w / 2.0 + 1.05);
                    self.cut(b, side, at, 0, OpenKind::Dock, w, room.min(3.2), 0.0);
                } else if wing && side == blk.high.opposite() && blk.eave < self.blocks[0].eave - 0.05 {
                    self.cut(b, side, mid(0), 0, OpenKind::Door, 0.95, 2.05, 0.0);
                }
                for floor in 0..blk.floors {
                    for i in 0..n {
                        let (w, h, sill): (f32, f32, f32) = match usage {
                            Use::House | Use::Terrace => (1.1f32.min(pitch - 0.9), 1.3, 0.9),
                            Use::Shop => (1.2f32.min(pitch - 0.9), 1.4, 0.9),
                            Use::Office => (pitch - 0.8, 1.5, 0.9),
                            Use::Works => ((pitch * 0.5).min(2.4), 1.1, (room - 1.4).max(1.6)),
                            Use::Shed => (0.9, 0.8, 1.3),
                        };
                        // a shed: a window in each end, one in every other bay of its back
                        let (rear, end) = (side == door_side.opposite(), side.along_s() != door_side.along_s());
                        if usage == Use::Shed && !(end && i == 0) && !(rear && i % 2 == 0) {
                            continue;
                        }
                        self.cut(b, side, mid(i), floor, OpenKind::Window, w, h.min(room - sill - 0.1), sill);
                    }
                }
            }
        }
    }

    /// The stair outside, along a side of the main block, and the door at its landing.
    fn outside_stair(&mut self, side: &str) {
        let Some(side) = Side::named(side) else { return };
        let wall = self.wall;
        let b = &self.blocks[0];
        if b.floors < 2
            || b.skip[side.index()]
            || b.joined.iter().any(|j| j.side == side)
            || self.room(b, side) < OUT_STAIR_W + 0.04
        {
            return;
        }
        let steps = (b.floor_h / 0.19).ceil() as u32;
        let (run, landing) = (steps as f32 * TREAD, 1.5);
        let (a0, a1, ..) = b.wall_run(side, wall);
        if a1 - a0 < run + landing + 0.6 {
            return;
        }
        let k = if side.along_s() { 1 } else { 0 };
        let (c0, c1) = if side.low() {
            (b.lo[k] - OUT_STAIR_W - 0.02, b.lo[k] - 0.02)
        } else {
            (b.hi[k] + 0.02, b.hi[k] + OUT_STAIR_W + 0.02)
        };
        let start = a1 - 0.3 - landing - run;
        let lo = if side.along_s() { b.lo[0] } else { b.lo[1] };
        // the door first, so no window is in its way: clear what is there
        let (d0, d1) = (start + run + 0.2, start + run + landing - 0.2);
        let floor_z = b.floor_h;
        self.blocks[0].openings.retain(|o| {
            !(o.side == side && o.a0 < d1 + 0.3 && o.a1 > d0 - 0.3 && o.z1 > floor_z && o.z0 < floor_z + 2.4)
        });
        self.cut(0, side, (d0 + d1) / 2.0 - lo, 1, OpenKind::Door, 0.95, 2.05, 0.0);
        // and nothing opens under the flight where it is lower than a head
        self.blocks[0].openings.retain(|o| {
            !(o.side == side
                && o.floor == 0
                && o.kind != OpenKind::Window
                && o.a1 > start
                && o.a0 < start + run + landing)
        });
        self.out_stair = Some(OutStair { side, a0: start, run, landing, steps, top: floor_z, c0, c1 });
    }

    /// A doorway through the wall two blocks share, on every storey they both have; a porch's step or a dock's apron
    /// outside the doors that have one.
    fn passes(&mut self) {
        let wall = self.wall;
        let joins: Vec<(Join, u32)> = self.blocks[0]
            .joined
            .iter()
            .map(|j| (*j, self.blocks.iter().skip(1).filter(|w| w.z0 == 0.0).map(|w| w.floors).max().unwrap_or(1)))
            .collect();
        for (j, storeys) in joins {
            let main = &self.blocks[0];
            let (r0, r1, ..) = main.wall_run(j.side, wall);
            let (a0, a1) = (j.a0.max(r0) + wall + 0.3, j.a1.min(r1) - wall - 0.3);
            if a1 - a0 < 1.0 {
                continue;
            }
            let at = (a0 + a1) / 2.0;
            let (floors, floor_h) = (main.floors, main.floor_h);
            for floor in 0..storeys.min(floors) {
                let z0 = floor as f32 * floor_h;
                self.blocks[0].openings.push(Opening {
                    side: j.side,
                    a0: at - 0.6,
                    a1: at + 0.6,
                    z0,
                    z1: z0 + 2.1,
                    kind: OpenKind::Pass,
                    floor,
                });
            }
        }
        let mut pads = Vec::new();
        for (bi, b) in self.blocks.iter().enumerate() {
            for o in b.openings.iter().filter(|o| o.floor == 0 && b.z0 == 0.0) {
                let (deep, h, grow, dock) = match o.kind {
                    OpenKind::Dock => (DOCK_DEEP, DOCK_H, 1.2, true),
                    OpenKind::Door if self.porch == Porch::Porch && o.side == self.door_side && bi == 0 => {
                        (1.3, 0.1, 0.45, false)
                    }
                    OpenKind::Door => (0.6, 0.06, 0.15, false),
                    _ => continue,
                };
                let deep = deep.min(self.room(b, o.side) - 0.02);
                if deep < if dock { 1.0 } else { 0.25 } {
                    continue;
                }
                let k = if o.side.along_s() { 1 } else { 0 };
                let (c0, c1) = if o.side.low() { (b.lo[k] - deep, b.lo[k]) } else { (b.hi[k], b.hi[k] + deep) };
                let (a0, a1) = (o.a0 - grow, o.a1 + grow);
                let (lo, hi) = if o.side.along_s() { ([a0, c0], [a1, c1]) } else { ([c0, a0], [c1, a1]) };
                pads.push(Pad { lo, hi, h, side: o.side, dock });
            }
        }
        // a dock keeps its step: a pad inside an outside stair's run is left out
        if let Some(st) = self.out_stair {
            pads.retain(|p| {
                let k = if st.side.along_s() { 0 } else { 1 };
                p.side != st.side || p.hi[k] < st.a0 || p.lo[k] > st.a0 + st.run + st.landing
            });
        }
        self.pads = pads;
    }

    /// Chimneys on a ridged roof, plant on a flat one.
    fn dress(&mut self, chimneys: u32, plant: f32, height: f32) {
        let seed = self.seed;
        let main = self.blocks.last().filter(|b| b.z0 > 0.0).unwrap_or(&self.blocks[0]).clone();
        if matches!(main.roof, Roof::Pitched | Roof::Hipped) {
            let (ku, kv) = if main.ridge_s { (0, 1) } else { (1, 0) };
            let (u0, u1) = (main.lo[ku], main.hi[ku]);
            let vm = (main.lo[kv] + main.hi[kv]) / 2.0;
            let inset = if main.roof == Roof::Hipped { (main.hi[kv] - main.lo[kv]) / 2.0 + 0.5 } else { 0.9 };
            for i in 0..chimneys.min(3) {
                let f = match chimneys.min(3) {
                    1 => 0.5 * unit(seed, 70).round(),
                    n => i as f32 / (n - 1) as f32,
                };
                let u = u0 + inset + (u1 - u0 - 2.0 * inset).max(0.0) * f;
                let v = vm + 0.5;
                let (a, b) = if main.ridge_s {
                    ([u - 0.35, v - 0.3], [u + 0.35, v + 0.3])
                } else {
                    ([v - 0.3, u - 0.35], [v + 0.3, u + 0.35])
                };
                self.chimneys.push([a[0], a[1], b[0], b[1], main.eave, main.eave + main.rise + 0.9]);
            }
        }
        for (bi, b) in self.blocks.iter().enumerate() {
            if b.roof != Roof::Flat || plant <= 0.0 {
                continue;
            }
            // the deck's free area: inside the parapet, clear of a block standing on it
            let over = self.blocks.iter().find(|u| u.z0 > 0.0 && bi == 0);
            let m = self.wall + 0.6;
            let (s0, s1, t0, t1) = (b.lo[0] + m, b.hi[0] - m, b.lo[1] + m, b.hi[1] - m);
            let cells = ((s1 - s0) / 3.2).floor().max(0.0) as u32;
            let rows = ((t1 - t0) / 3.0).floor().max(0.0) as u32;
            let mut n = 0;
            for r in 0..rows {
                for c in 0..cells {
                    let q = 100 + bi as u32 * 50 + r * 9 + c;
                    if unit(seed, q) > plant * 0.75 {
                        continue;
                    }
                    let (cs, ct) = (
                        s0 + (c as f32 + 0.5) * (s1 - s0) / cells as f32,
                        t0 + (r as f32 + 0.5) * (t1 - t0) / rows as f32,
                    );
                    let (kind, hs, ht, h) = match (n, unit(seed, q + 300)) {
                        (0, _) if b.floors > 1 && over.is_none() && (!self.plot || b.eave + 2.3 <= height + 1e-3) => {
                            (PlantKind::Head, 1.3, 1.1, 2.3)
                        }
                        (_, x) if x < 0.3 => (PlantKind::Tank, 0.75, 0.75, 1.5),
                        _ => (PlantKind::Ac, 0.7, 0.45, 0.95),
                    };
                    if let Some(u) = over
                        && cs + hs > u.lo[0] - 0.4
                        && cs - hs < u.hi[0] + 0.4
                        && ct + ht > u.lo[1] - 0.4
                    {
                        continue;
                    }
                    // a plot's box holds the plant too
                    if self.plot && b.eave + h > height + 1e-3 {
                        continue;
                    }
                    self.plant.push(Plant { lo: [cs - hs, ct - ht, b.eave], hi: [cs + hs, ct + ht, b.eave + h], kind });
                    n += 1;
                }
            }
        }
    }

    /// The hole a floor at `z` has for the stairs' well: `(s0, t0, s1, t1)`.
    pub fn stair_hole(&self, z: f32) -> Option<[f32; 4]> {
        let st = self.stair?;
        let k = (z / st.floor_h).round() as i64;
        (k >= 1 && k as u32 <= st.flights && (z - k as f32 * st.floor_h).abs() < 0.05).then(|| st.well())
    }

    /// Whether a block's top storey is open to its roof: a works hall or a shed has no ceiling, and nothing has one
    /// under a sawtooth roof's lights.
    pub fn open_roof(&self, bi: usize) -> bool {
        let b = &self.blocks[bi];
        b.roof != Roof::Flat && (matches!(self.usage, Use::Works | Use::Shed) || b.roof == Roof::Sawtooth)
    }

    /// The floors and decks of a block: each a rectangle `(s0, t0, s1, t1)` with its top at `z`, its thickness and
    /// whether it is the roof's deck.
    pub fn slabs(&self, bi: usize) -> Vec<([f32; 4], f32, f32, bool)> {
        let b = &self.blocks[bi];
        let w = self.wall;
        let inner = [b.lo[0] + w, b.lo[1] + w, b.hi[0] - w, b.hi[1] - w];
        let stairs_here = bi == 0 || b.z0 > 0.0;
        let mut out = Vec::new();
        for j in 1..=b.floors {
            let deck = j == b.floors;
            if deck && self.open_roof(bi) {
                continue;
            }
            let z = if deck { b.eave } else { b.z0 + j as f32 * b.floor_h };
            let thick = if !deck || b.roof == Roof::Flat { SLAB } else { CEILING };
            let hole = if stairs_here { self.stair_hole(z) } else { None };
            for r in rect_less(inner, hole) {
                out.push((r, z, thick, deck));
            }
        }
        out
    }
}

/// A convex solid from its corners and faces (corner frame), its faces turned to wind counter-clockwise seen from
/// outside, moved to the pivot's frame.
fn convex(ctx: &KitCtx, part: usize, corners: &[[f32; 3]], faces: Vec<Vec<usize>>) -> PartSolid {
    let n = corners.len() as f32;
    let mid = corners.iter().fold([0.0f32; 3], |m, c| [m[0] + c[0] / n, m[1] + c[1] / n, m[2] + c[2] / n]);
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross =
        |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let faces = faces
        .into_iter()
        .map(|mut f| {
            // Newell's normal
            let mut nrm = [0.0f32; 3];
            for i in 0..f.len() {
                let c = cross(corners[f[i]], corners[f[(i + 1) % f.len()]]);
                nrm = [nrm[0] + c[0], nrm[1] + c[1], nrm[2] + c[2]];
            }
            if dot(nrm, sub(corners[f[0]], mid)) < 0.0 {
                f.reverse();
            }
            f
        })
        .collect();
    let vertices = corners
        .iter()
        .map(|c| [(c[0] - ctx.size[0] / 2.0) as f64, (c[1] - ctx.size[1] / 2.0) as f64, c[2] as f64])
        .collect();
    PartSolid { part, solid: Solid { vertices, faces } }
}

/// A flat polygon pushed along `d`: a prism.
fn prism(ctx: &KitCtx, part: usize, poly: &[[f32; 3]], d: [f32; 3]) -> PartSolid {
    let n = poly.len();
    let mut corners = poly.to_vec();
    corners.extend(poly.iter().map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]]));
    let mut faces = vec![(0..n).collect::<Vec<_>>(), (n..2 * n).collect()];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![i, j, j + n, i + n]);
    }
    convex(ctx, part, &corners, faces)
}

/// The building's collision: walls with their openings cut, floors with the stairs' holes, the flights, the roof's
/// slopes or deck, the stair outside, the docks and steps, chimneys and the roof's plant.
pub fn solids(ctx: &KitCtx) -> Vec<PartSolid> {
    let shell = Shell::of(ctx);
    let wall = shell.wall;
    let walls = match shell.style {
        Style::Plank => part::WALL_WOOD,
        Style::Ribbed => part::WALL_SHEET,
        _ => part::WALL_MASONRY,
    };
    let mut out = Vec::new();
    for (bi, b) in shell.blocks.iter().enumerate() {
        for side in Side::ALL {
            if b.skip[side.index()] {
                continue;
            }
            let (a0, a1, c0, c1) = b.wall_run(side, wall);
            let at = |a: f32, c: f32, z: f32| if side.along_s() { [a, c, z] } else { [c, a, z] };
            for [p, q, z0, z1] in wall_spans(a0, a1, b.z0, b.eave, &b.holes(side)) {
                let (lo, hi) = (at(p, c0, z0), at(q, c1, z1));
                out.push(cuboid(ctx, walls, lo, hi));
            }
            // a flat roof's parapet, where no block stands on the wall
            for (p, q) in b.parapets(side, wall) {
                out.push(cuboid(ctx, walls, at(p, c0, b.eave), at(q, c1, b.wall_top())));
            }
            // a roller door's curtain, as far as it hangs
            for o in b.openings.iter().filter(|o| o.side == side && o.curtain() > 0.0) {
                let mid = (c0 + c1) / 2.0;
                out.push(cuboid(
                    ctx,
                    part::WALL_SHEET,
                    at(o.a0, mid - 0.03, o.z1 - o.curtain()),
                    at(o.a1, mid + 0.03, o.z1),
                ));
            }
            for crown in b.crowns(side) {
                let poly: Vec<[f32; 3]> = crown.iter().map(|p| at(p[0], c0, p[1])).collect();
                out.push(prism(ctx, walls, &poly, sub3(at(0.0, c1, 0.0), at(0.0, c0, 0.0))));
            }
        }
        for (r, z, thick, deck) in shell.slabs(bi) {
            let part = if deck && b.roof == Roof::Flat { part::ROOF_SLAB } else { part::FLOOR };
            out.push(cuboid(ctx, part, [r[0], r[1], z - thick], [r[2], r[3], z]));
        }
        for slope in b.slopes(shell.over) {
            out.push(prism(ctx, part::ROOF, &slope, [0.0, 0.0, -ROOF_THICK]));
        }
        for [u, v0, v1, z0, z1] in b.lights() {
            let (lo, hi) =
                if b.ridge_s { ([u, v0, z0], [u + 0.12, v1, z1]) } else { ([v0, u, z0], [v1, u + 0.12, z1]) };
            out.push(cuboid(ctx, part::ROOF, lo, hi));
        }
    }
    if let Some(st) = shell.stair {
        for k in 0..st.flights {
            for i in 0..2 * st.half {
                let [s0, s1, t0, t1, z] = st.step(k, i);
                out.push(cuboid(ctx, part::FLIGHT, [s0, t0, (z - st.rise() - STEP_THICK).max(0.0)], [s1, t1, z]));
            }
            let (r, z) = st.landing(k);
            out.push(cuboid(ctx, part::FLIGHT, [r[0], r[1], z - STEP_THICK], [r[2], r[3], z]));
        }
    }
    if let Some(st) = shell.out_stair {
        let rise = st.top / st.steps as f32;
        let at = |a: f32, c: f32, z: f32| if st.side.along_s() { [a, c, z] } else { [c, a, z] };
        for i in 0..st.steps {
            let z = rise * (i + 1) as f32;
            let (lo, hi) = (
                at(st.a0 + i as f32 * TREAD, st.c0, (z - rise - 0.06).max(0.0)),
                at(st.a0 + (i + 1) as f32 * TREAD, st.c1, z),
            );
            out.push(cuboid(ctx, part::STAIR, lo, hi));
        }
        let (lo, hi) = (at(st.a0 + st.run, st.c0, st.top - 0.12), at(st.a0 + st.run + st.landing, st.c1, st.top));
        out.push(cuboid(ctx, part::STAIR, lo, hi));
    }
    for p in &shell.pads {
        out.push(cuboid(ctx, part::STEP, [p.lo[0], p.lo[1], 0.0], [p.hi[0], p.hi[1], p.h]));
    }
    for c in &shell.chimneys {
        out.push(cuboid(ctx, part::CHIMNEY, [c[0], c[1], c[4]], [c[2], c[3], c[5]]));
    }
    for p in &shell.plant {
        out.push(cuboid(ctx, part::PLANT, p.lo, p.hi));
    }
    out
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_mode::collision::ConvexVolume;
    use crate::kit::Env;
    use crate::kit::catalog::Catalog;
    use crate::kit::piece::{KitPiece, KitSolid, export, place};

    fn flat(_: f64, _: f64) -> Option<f64> {
        Some(0.0)
    }

    /// A building's solids, in its corner frame: the piece stands with its footprint's corner at the origin.
    fn build(size: [f64; 3], settings: &str) -> Vec<KitSolid> {
        let c = Catalog::embedded();
        let mut p = KitPiece::new("b", "building_shell", [size[0] / 2.0, size[1] / 2.0, 0.0]);
        p.dimensions_m = Some(size);
        p.settings = ron::from_str(settings).unwrap();
        let (placed, problems) = place(&[p], 3, &c, &flat);
        assert!(
            problems.iter().all(|x| x.code == "draft"),
            "{:?}",
            problems.iter().map(|x| x.code).collect::<Vec<_>>()
        );
        let mut solids = export(&placed[0], &c, &Env::default(), "m", [0.0; 3]).unwrap();
        // the export is in the game's frame (x, up, -y): back to the piece's (s, t, z)
        for s in &mut solids {
            let v = &mut s.volume;
            for p in &mut v.vertices {
                *p = [p[0], -p[2], p[1]];
            }
            for pl in &mut v.planes {
                *pl = [pl[0], -pl[2], pl[1], pl[3]];
            }
            for k in 0..3 {
                v.aabb.min[k] = v.vertices.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
                v.aabb.max[k] = v.vertices.iter().map(|p| p[k]).fold(f64::MIN, f64::max);
            }
        }
        solids
    }

    /// Whether `p` is inside a convex volume (whichever way its planes' offsets are signed).
    fn inside(v: &ConvexVolume, p: [f64; 3]) -> bool {
        let n = v.vertices.len() as f64;
        let mid = v.vertices.iter().fold([0.0; 3], |m, c| [m[0] + c[0] / n, m[1] + c[1] / n, m[2] + c[2] / n]);
        let f = |q: [f64; 3], pl: &[f64; 4], sign: f64| pl[0] * q[0] + pl[1] * q[1] + pl[2] * q[2] + sign * pl[3];
        let sign = if v.planes.iter().all(|pl| f(mid, pl, 1.0) <= 0.0) { 1.0 } else { -1.0 };
        v.planes.iter().all(|pl| f(p, pl, sign) <= 1e-9)
    }

    fn hit<'a>(solids: &'a [KitSolid], p: [f64; 3]) -> Option<&'a KitSolid> {
        solids.iter().find(|s| inside(&s.volume, p))
    }

    #[test]
    fn a_wall_is_cut_into_strips_at_its_holes_edges() {
        let spans =
            wall_spans(0.0, 10.0, 0.0, 6.0, &[[2.0, 3.0, 1.0, 2.0], [2.0, 3.0, 4.0, 5.0], [6.0, 7.5, 0.0, 2.1]]);
        assert_eq!(
            spans,
            vec![
                [0.0, 2.0, 0.0, 6.0],
                [2.0, 3.0, 0.0, 1.0],
                [2.0, 3.0, 2.0, 4.0],
                [2.0, 3.0, 5.0, 6.0],
                [3.0, 6.0, 0.0, 6.0],
                [6.0, 7.5, 2.1, 6.0],
                [7.5, 10.0, 0.0, 6.0]
            ]
        );
        // their area is the wall's less the holes'
        let area: f32 = spans.iter().map(|s| (s[1] - s[0]) * (s[3] - s[2])).sum();
        assert!((area - (60.0 - 1.0 - 1.0 - 3.15)).abs() < 1e-4);
        assert_eq!(rect_less([0.0, 0.0, 4.0, 4.0], Some([1.0, 1.0, 2.0, 5.0])).len(), 3);
        assert_eq!(gaps(0.0, 5.0, &[(1.0, 2.0), (1.5, 3.0), (4.5, 9.0)]), vec![(0.0, 1.0), (3.0, 4.5)]);
    }

    /// SKYFOOT's hostel (`pl_sp_hostel`, Spoil Town) as its map draws it: a box of wall pieces cut at every opening.
    /// The same box as one `building_shell`, its openings read back from those pieces the way SKYFOOT's own art
    /// reads them (`town::fill_buildings`), collides the same: every point of the four walls is in a wall of both
    /// or of neither.
    #[test]
    fn the_hostel_as_a_piece_collides_like_skyfoots_wall_pieces() {
        let doc = include_str!("../../../../assets/data/new_maps/plumb_line.ron");
        let nums = |line: &str, key: &str| -> [f64; 3] {
            let at = line.find(key).unwrap() + key.len();
            let end = at + line[at..].find(']').unwrap();
            let v: Vec<f64> = line[at..end].split(',').map(|x| x.trim().parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        };
        // each piece: its side and its box (low corner, high corner), in the building's corner frame
        let origin = [208.0, 166.0, -14.0];
        let mut walls: Vec<(char, [f64; 3], [f64; 3])> = Vec::new();
        for line in doc.lines().filter(|l| l.contains("(id: \"pl_sp_hostel_wall_")) {
            let side = line.split("pl_sp_hostel_wall_").nth(1).unwrap().chars().next().unwrap();
            let (p, d) = (nums(line, "position: ["), nums(line, "dimensions_m: ["));
            let lo = [p[0] - d[0] / 2.0 - origin[0], p[1] - d[1] / 2.0 - origin[1], p[2] - origin[2]];
            walls.push((side, lo, [lo[0] + d[0], lo[1] + d[1], lo[2] + d[2]]));
        }
        assert_eq!(walls.len(), 56, "the hostel's wall pieces");
        let size = [18.0, 14.0, 8.0];
        // the holes: along each side, wherever the pieces leave the wall open
        let mut openings = String::new();
        let mut holes = 0;
        for side in ['s', 'n', 'w', 'e'] {
            let k = if side == 's' || side == 'n' { 0 } else { 1 };
            let mine: Vec<&(char, [f64; 3], [f64; 3])> = walls.iter().filter(|w| w.0 == side).collect();
            let mut cuts: Vec<f64> = mine.iter().flat_map(|w| [w.1[k], w.2[k]]).collect();
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            // (a0, a1, z0, z1), a hole that runs on across a cut joined to the one before it
            let mut found: Vec<[f64; 4]> = Vec::new();
            for w in cuts.windows(2) {
                let mid = (w[0] + w[1]) / 2.0;
                let mut solid: Vec<(f64, f64)> =
                    mine.iter().filter(|p| p.1[k] < mid && p.2[k] > mid).map(|p| (p.1[2], p.2[2])).collect();
                solid.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut at = 0.0;
                for (z0, z1) in solid.into_iter().chain([(size[2], size[2])]) {
                    if z0 > at + 1e-6 {
                        match found.iter_mut().find(|h| {
                            (h[1] - w[0]).abs() < 1e-6 && (h[2] - at).abs() < 1e-6 && (h[3] - z0).abs() < 1e-6
                        }) {
                            Some(h) => h[1] = w[1],
                            None => found.push([w[0], w[1], at, z0]),
                        }
                    }
                    at = at.max(z1);
                }
            }
            for h in found {
                let floor = (h[2] / 3.5).floor();
                let kind = if h[2] == 0.0 { "door" } else { "window" };
                openings += &format!(
                    "[\"{side}\", {:.3}, {floor}, \"{kind}\", {:.3}, {:.3}, {:.3}], ",
                    (h[0] + h[1]) / 2.0,
                    h[1] - h[0],
                    h[3] - h[2],
                    h[2] - floor * 3.5
                );
                holes += 1;
            }
        }
        assert_eq!(
            holes,
            8 + 8 + 5 + 4,
            "two rows of four windows front and back, four and a door west, two, a door and a window over it east"
        );
        let settings = format!(
            r#"{{ "footprint": "walls", "roof": "flat", "floors": 2, "floor_h_m": 3.5, "parapet_m": 1.0, "wall_m": 0.3,
                 "stairs": false, "plant": 0.0, "porch": "none", "openings": [{openings}] }}"#
        );
        let solids = build(size, &settings);
        let kit_walls: Vec<&KitSolid> = solids.iter().filter(|s| s.part == part::WALL_MASONRY).collect();
        assert!(kit_walls.len() >= 40 && kit_walls.iter().all(|s| s.volume.phys == "concrete"));
        // sample the four walls' slabs, off every piece's faces
        let (mut both, mut neither, mut differ) = (0, 0, 0);
        let mut where_: Vec<String> = Vec::new();
        let step = 0.0731;
        let mut x = 0.013;
        while x < size[0] {
            let mut y = 0.017;
            while y < size[1] {
                if x < 0.3 || x > size[0] - 0.3 || y < 0.3 || y > size[1] - 0.3 {
                    let mut z = 0.011;
                    while z < size[2] {
                        let p = [x, y, z];
                        let theirs = walls.iter().any(|w| (0..3).all(|i| p[i] > w.1[i] && p[i] < w.2[i]));
                        let ours = kit_walls.iter().any(|s| inside(&s.volume, p));
                        match (theirs, ours) {
                            (true, true) => both += 1,
                            (false, false) => neither += 1,
                            _ => {
                                differ += 1;
                                if differ % 97 == 1 {
                                    where_.push(format!("({x:.2}, {y:.2}, {z:.2}) theirs {theirs}"));
                                }
                            }
                        }
                        z += step;
                    }
                }
                y += step;
            }
            x += step;
        }
        assert_eq!(differ, 0, "{both} points in both, {neither} in neither; {where_:?}");
        assert!(both > 100_000 && neither > 5_000, "{both} {neither}");
        // and the rest of the box: a floor between the storeys, the roof's deck under the parapet
        assert_eq!(hit(&solids, [9.0, 7.0, 3.4]).map(|s| s.part), Some(part::FLOOR));
        assert_eq!(hit(&solids, [9.0, 7.0, 6.9]).map(|s| s.part), Some(part::ROOF_SLAB));
        assert!(hit(&solids, [9.0, 7.0, 1.5]).is_none() && hit(&solids, [9.0, 7.0, 7.5]).is_none());
    }

    #[test]
    fn every_form_roof_and_use_exports_inside_its_box() {
        let mut n = 0;
        for form in ["box", "l", "t", "u", "annex", "lean_to", "setback"] {
            for roof in ["flat", "pitched", "hipped", "mono", "sawtooth"] {
                for (usage, size) in [
                    ("house", [12.0, 9.0, 8.5]),
                    ("terrace", [6.0, 10.0, 9.0]),
                    ("shop", [14.0, 10.0, 8.0]),
                    ("works", [30.0, 18.0, 11.0]),
                    ("office", [22.0, 16.0, 16.0]),
                    ("shed", [7.0, 5.0, 4.0]),
                    ("house", [4.0, 4.0, 2.8]),
                    ("office", [60.0, 40.0, 30.0]),
                ] {
                    let settings = format!(
                        r#"{{ "form": "{form}", "roof": "{roof}", "use": "{usage}", "chimneys": 2, "outside_stair": "e", "vary": 0.6 }}"#
                    );
                    let solids = build(size, &settings);
                    assert!(solids.len() >= 6, "{form} {roof} {usage}");
                    for s in &solids {
                        let (lo, hi) = (s.volume.aabb.min, s.volume.aabb.max);
                        let fits = lo[0] > -0.02
                            && lo[1] > -0.02
                            && lo[2] > -0.02
                            && hi[0] < size[0] + 0.02
                            && hi[1] < size[1] + 0.02
                            && hi[2] < size[2] + 1.3;
                        assert!(fits, "{form} {roof} {usage} {size:?}: {} {lo:?} {hi:?}", s.part_name);
                    }
                    n += 1;
                }
            }
        }
        assert_eq!(n, 7 * 5 * 8);
    }

    #[test]
    fn roofs_stairs_and_floors_collide_and_openings_are_open() {
        // a pitched house: under the ridge's slope there is roof, and nothing a hand's width above it
        let house = build(
            [12.0, 9.0, 8.5],
            r#"{ "use": "house", "roof": "pitched", "footprint": "walls", "stairs": true, "floors": 2 }"#,
        );
        let roof: Vec<&KitSolid> = house.iter().filter(|s| s.part == part::ROOF).collect();
        assert_eq!(roof.len(), 2, "two slopes");
        let top = roof.iter().flat_map(|s| s.volume.vertices.iter().map(|v| v[2])).fold(0.0, f64::max);
        assert!(top > 6.5 && top <= 8.5, "{top}");
        // a quarter of the way up the front slope: find the roof's height there by walking down
        let column = |solids: &[KitSolid], x: f64, y: f64, from: f64| {
            let mut z = from;
            while z > 0.0 && hit(solids, [x, y, z]).is_none() {
                z -= 0.02;
            }
            (z, hit(solids, [x, y, z]).map(|s| s.part))
        };
        let (z, part_hit) = column(&house, 6.0, 2.25, 9.0);
        assert_eq!(part_hit, Some(part::ROOF));
        assert!(z > 6.0 && z < top - 0.5, "a slope, not a lid: {z} under {top}");
        // the front door is open at a walker's height, the wall beside it is not
        let shell_door = house.iter().filter(|s| s.part == part::WALL_MASONRY).count();
        assert!(shell_door > 12);
        let open_at = |x: f64| hit(&house, [x, 0.15, 1.0]).is_none();
        assert!((0..120).any(|i| open_at(i as f64 * 0.1)), "a door in the front wall");
        assert!(!(0..120).all(|i| open_at(i as f64 * 0.1)));
        // the stairs: steps to stand on all the way up, and a hole in the floor over them
        let steps: Vec<&KitSolid> = house.iter().filter(|s| s.part == part::FLIGHT).collect();
        assert!(steps.len() >= 16, "{}", steps.len());
        let reach = steps.iter().flat_map(|s| s.volume.vertices.iter().map(|v| v[2])).fold(0.0, f64::max);
        assert!((reach - 3.0).abs() < 0.02, "the flights reach the first floor: {reach}");
        // every step is no higher than a frame can step, from the one before it
        let mut tops: Vec<f64> = steps.iter().map(|s| s.volume.aabb.max[2]).collect();
        tops.sort_by(f64::total_cmp);
        tops.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        assert!(tops[0] < 0.25 && tops.windows(2).all(|w| w[1] - w[0] < 0.25), "{tops:?}");
        // a flat roof is a deck to stand on inside its parapet
        let office = build([20.0, 14.0, 13.0], r#"{ "use": "office", "roof": "flat", "plant": 1.0 }"#);
        let (z, part_hit) = column(&office, 10.0, 7.0, 12.9);
        assert!(matches!(part_hit, Some(part::ROOF_SLAB) | Some(part::PLANT)), "{part_hit:?} at {z}");
        assert!(office.iter().any(|s| s.part == part::PLANT));
        // a row of the same piece varies: the seed changes the building
        let row: Vec<usize> = (1..=6)
            .map(|i| build([8.0, 10.0, 9.0], &format!(r#"{{ "use": "terrace", "vary": 1.0, "seed": {i} }}"#)).len())
            .collect();
        assert!(row.iter().any(|n| *n != row[0]), "{row:?}");
    }
}
