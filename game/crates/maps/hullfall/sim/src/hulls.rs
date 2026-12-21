//! The wreck's static parts (MAP.md section 5): the Tail, Hold Aft, Hold Fore with the spine ramp between them, the
//! keel spar in the Furrow, the Anvil with the recovery crew's scaffold, the derrick and the debris on the scar floor.
//! The Bow moves, so it is in [`super::bow`].
//!
//! Each hull section is built in its own frame: x along the scar from its aft end, y across it (positive to the
//! south-east), z up from its tank top on the centre line, rolled to the south-east by its roll.

use super::geom::{Frame, Rise, Shape};
use super::kit::{Kit, Piece, Role, hole};
use super::layout::*;
use super::terrain::Apron;
use glam::{Vec2, Vec3};

/// Hull plating's thickness.
pub const PLATE: f32 = 0.6;

/// One hull section's frame and size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    pub s0: f32,
    pub len: f32,
    /// The centre line's t.
    pub t_c: f32,
    pub half_w: f32,
    /// Roll to the south-east (degrees).
    pub roll: f32,
    /// The tank top's height on the centre line.
    pub z0: f32,
    /// The bottom's depth below the tank top.
    pub depth: f32,
    /// The top of the side walls (local).
    pub top: f32,
}

impl Section {
    /// Where the section lies: on the scar's line at its place, turned off that line about its own middle and
    /// pitched as the shaped piece lies ([`ATTITUDES`]; DIRECTION_LOG 77, SHIP.md 5), rolled to the south-east.
    pub fn frame(&self) -> Frame {
        let (yaw, pitch) = ATTITUDES.iter().find(|a| a.0 == self.s0).map_or((0.0, 0.0), |a| (a.1, a.2));
        lying(self, yaw, pitch)
    }

    /// The earth round it: level with the floor's edge out past the shaped skin ([`super::skin`]), so a breach's
    /// tunnel through the wing space is on the level.
    pub fn apron(&self) -> Apron {
        let shelf = if self.half_w > 20.0 { 9.0 } else { 18.0 };
        Apron { frame: self.frame(), x: (0.0, self.len), y: (-self.half_w, self.half_w), depth: self.depth, shelf }
    }
}

pub const TAIL_S: Section =
    Section { s0: TAIL.0, len: TAIL.1 - TAIL.0, t_c: 0.0, half_w: 22.0, roll: 6.0, z0: 0.0, depth: 4.0, top: 28.0 };
pub const AFT_S: Section =
    Section { s0: AFT.0, len: AFT.1 - AFT.0, t_c: 3.5, half_w: 15.0, roll: 8.0, z0: -1.0, depth: 1.2, top: 17.0 };
pub const FORE_S: Section =
    Section { s0: FORE.0, len: FORE.1 - FORE.0, t_c: -1.5, half_w: 15.0, roll: 18.0, z0: -3.0, depth: 1.2, top: 14.0 };

/// A hull section's frame turned `yaw` degrees about its own middle (counter-clockwise seen from above) and pitched
/// `pitch` (its fore end down), with the roll it has.
pub fn lying(sec: &Section, yaw: f32, pitch: f32) -> Frame {
    scar()
        .at(Vec3::new(sec.s0 + sec.len * 0.5, sec.t_c, sec.z0))
        .turned(yaw)
        .pitched(pitch)
        .rolled(sec.roll)
        .at(Vec3::new(-sec.len * 0.5, 0.0, 0.0))
}

/// The side breaches (the side: -1 north, +1 south-east; from, to along the hull; height), each with a tunnel out
/// through the wing space and the skin ([`super::skin::tunnels`]).
pub const TAIL_BREACHES: [super::skin::Breach; 2] = [(-1.0, 30.0, 38.0, 4.0), (1.0, 30.0, 38.0, 4.0)];
pub const AFT_BREACHES: [super::skin::Breach; 2] = [(-1.0, 30.0, 37.0, 4.0), (1.0, 46.0, 53.0, 4.0)];
pub const FORE_BREACHES: [super::skin::Breach; 3] =
    [(1.0, 15.0, 20.0, 3.0), (1.0, 40.0, 45.0, 3.0), (1.0, 62.0, 67.0, 3.0)];
/// The engine bells' places across the Tail's stern.
pub const BELLS: [f32; 3] = [-16.0, 0.0, 16.0];

/// How each section is turned off the scar's line as it lies (SHIP.md 5): its `s0`, then yaw and pitch in degrees,
/// for the Tail, Hold Aft and Hold Fore. The Bow keeps its line: its pivot on the rim is the Settle's.
pub const ATTITUDES: [(f32, f32, f32); 3] = [(TAIL.0, -8.0, 0.0), (AFT.0, 4.0, 0.0), (FORE.0, -6.0, 2.5)];

/// The hulls the ground is banked against.
pub fn aprons() -> Vec<Apron> {
    vec![TAIL_S.apron(), AFT_S.apron(), FORE_S.apron()]
}

/// Mezzanine, catwalk and top-deck heights (local) of a hold.
#[derive(Debug, Clone, Copy)]
struct Decks {
    mezz: f32,
    catwalk: f32,
    top: f32,
    /// Catwalk on the south (low) side too.
    south_catwalk: bool,
}

/// The hold's shell and decks (Hold Aft and Hold Fore share the plan).
fn hold(
    out: &mut Vec<Piece>,
    sec: &Section,
    d: Decks,
    side_breaches: &[(f32, f32, f32, f32)],
    aft_end: &[super::kit::Hole],
    fore_end: &[super::kit::Hole],
) {
    let mut k = Kit::new(out, sec.frame());
    let (l, w) = (sec.len, sec.half_w);
    let iw = w - PLATE;
    let bottom = -sec.depth;
    k.bx((0.0, l), (-w, w), (bottom, 0.0), Role::Deck);
    // the sides, with their breaches (y < 0: the north side)
    let north: Vec<_> = side_breaches.iter().filter(|b| b.0 < 0.0).map(|b| hole(b.1, b.2, 0.0, b.3)).collect();
    let south: Vec<_> = side_breaches.iter().filter(|b| b.0 > 0.0).map(|b| hole(b.1, b.2, 0.0, b.3)).collect();
    // the plating stands a hand above the top deck (a lip, and no face of it in the deck's plane)
    let rim = d.top + 0.1;
    k.wall_x((0.0, l), (-w, -iw), (0.0, rim), &north, Role::Hull);
    k.wall_x((0.0, l), (iw, w), (0.0, rim), &south, Role::Hull);
    k.wall_y((-iw, iw), (0.0, PLATE), (0.0, rim), aft_end, Role::Hull);
    k.wall_y((-iw, iw), (l - PLATE, l), (0.0, rim), fore_end, Role::Hull);
    let (x0, x1) = (PLATE, l - PLATE);
    // the mezzanine: galleries along both sides, full width at the ends that meet the spine ramp
    let m = (d.mezz - 0.4, d.mezz);
    // the north gallery stands back over the north stair (x 10 to 19), so a climber has head room
    k.bx((x0, 10.0), (-iw, -6.0), m, Role::Deck);
    k.bx((10.0, 19.0), (-iw, -7.6), m, Role::Deck);
    k.bx((19.0, x1), (-iw, -6.0), m, Role::Deck);
    k.bx((x0, x1), (6.0, iw), m, Role::Deck);
    // stairs from the tank top up to the galleries, a little off their inner edges (the hold is rolled, so a
    // climber's head leans toward the high north side: the north stair keeps clear of its gallery's underside), each
    // onto a landing that joins its gallery
    k.slab((10.0, 19.0), (-6.0, -2.4), 0.0, d.mezz, Rise::PosX, 0.4, Role::Stair);
    k.bx((19.0, 25.0), (-6.0, -2.4), m, Role::Deck);
    k.slab((60.0, 69.0), (2.8, 6.0), 0.0, d.mezz, Rise::PosX, 0.4, Role::Stair);
    k.bx((69.0, 75.0), (2.8, 6.0), m, Role::Deck);
    // catwalks along the sides, a stair up to each from its gallery
    let cw = (d.catwalk - 0.3, d.catwalk);
    k.bx((10.0, 76.0), (-iw, -12.4), cw, Role::Catwalk);
    k.slab((3.0, 10.0), (-iw, -12.4), d.mezz, d.catwalk, Rise::PosX, 0.35, Role::Stair);
    if d.south_catwalk {
        k.bx((10.0, 76.0), (12.4, iw), cw, Role::Catwalk);
        k.slab((76.0, 83.0), (12.4, iw), d.mezz, d.catwalk, Rise::NegX, 0.35, Role::Stair);
    }
    // the top deck: strips along both sides, the spine split open between them, ribs across the split
    let td = (d.top - 0.4, d.top);
    // (the stairs' wells are a little wider than the stairs: the hold is rolled and turned, and a climber's box is not)
    let n_hole = (76.0, 83.6, -iw, -11.6);
    k.floor((x0, x1), (-iw, -9.0), td, &[n_hole], Role::Deck);
    k.slab((76.0, 83.6), (-iw, -12.4), d.catwalk, d.top, Rise::PosX, 0.35, Role::Stair);
    // a bulwark on the end plate where each top-deck stair comes up, so a climber stops at the deck, not over the end
    k.bx((l - PLATE, l), (-w, -12.1), (d.top, d.top + 1.1), Role::Hull);
    if d.south_catwalk {
        k.bx((0.0, PLATE), (9.0, w), (d.top, d.top + 1.1), Role::Hull);
        let s_hole = (1.6, 10.0, 11.6, iw);
        k.floor((x0, x1), (9.0, iw), td, &[s_hole], Role::Deck);
        k.slab((1.6, 10.0), (12.4, iw), d.catwalk, d.top, Rise::NegX, 0.35, Role::Stair);
    } else {
        k.bx((x0, x1), (9.0, iw), td, Role::Deck);
    }
    for i in 1..5 {
        let x = l * i as f32 / 5.0;
        k.bx((x - 0.5, x + 0.5), (-9.0, 9.0), (d.top - 0.8, d.top), Role::Rib);
    }
}

/// Hold Aft (MAP.md 5.3): rolled 8°, tank top -1, mezzanine +5, catwalks +10, top deck +16.
fn hold_aft(out: &mut Vec<Piece>) {
    let s = AFT_S;
    let d = Decks { mezz: 6.0, catwalk: 11.0, top: s.top, south_catwalk: true };
    hold(
        out,
        &s,
        d,
        &AFT_BREACHES,
        // the broken aft end: open from the tank top
        &[hole(-10.0, 10.0, 0.0, 14.0)],
        // the end on the Spine Gap: a door at the tank top, open above the mezzanine for the ramp
        &[hole(-2.0, 2.0, 0.0, 3.0), hole(-12.0, 12.0, d.mezz, s.top - 0.6)],
    );
    let mut k = Kit::new(out, s.frame());
    // the mezzanine runs full width at the fore end, where the ramp lands
    k.bx((76.0, s.len - PLATE), (-6.0, 6.0), (d.mezz - 0.4, d.mezz), Role::Deck);
    // cargo pods and racks in the bays (cover)
    for (x, y) in [(24.0, -2.0), (40.0, 3.0), (52.0, -3.5), (70.0, 1.5)] {
        k.bx((x - 3.0, x + 3.0), (y - 1.2, y + 1.2), (0.0, 2.6), Role::Pod);
    }
}

/// Hold Fore (MAP.md 5.4): rolled 18°, tank top -2, mezzanine +4, a catwalk on the high north side at +8, top deck
/// +12; the strongroom cage at the fore end of the mezzanine.
fn hold_fore(out: &mut Vec<Piece>) {
    let s = FORE_S;
    let d = Decks { mezz: 6.0, catwalk: 10.0, top: s.top, south_catwalk: false };
    hold(
        out,
        &s,
        d,
        &FORE_BREACHES,
        &[hole(-2.0, 2.0, 0.0, 3.0), hole(-12.0, 12.0, d.mezz, s.top - 0.6)],
        // torn open onto the Furrow
        &[hole(-12.0, 12.0, 0.0, 12.0)],
    );
    let mut k = Kit::new(out, s.frame());
    k.bx((PLATE, 8.0), (-6.0, 6.0), (d.mezz - 0.4, d.mezz), Role::Deck);
    k.bx((76.0, s.len - PLATE), (-6.0, 6.0), (d.mezz - 0.4, d.mezz), Role::Deck);
    // the strongroom's cage
    k.wall_y(
        (-6.0, 6.0),
        (76.0, 76.2),
        (d.mezz, d.mezz + 3.0),
        &[hole(-1.0, 1.0, d.mezz, d.mezz + 2.2)],
        Role::Bulkhead,
    );
    // the cargo that slid to the low side
    for (x, y) in [(22.0, 10.5), (30.0, 9.0), (48.0, 11.0), (55.0, 8.5), (72.0, 10.0)] {
        k.bx((x - 3.0, x + 3.0), (y - 1.2, y + 1.2), (0.0, 2.6), Role::Pod);
    }
}

/// The spine ramp (SW3) across the Spine Gap, mezzanine to mezzanine, built lowered.
pub fn ramp_ends() -> (Vec3, Vec3) {
    let a = AFT_S.frame().p(Vec3::new(AFT_S.len - 1.0, 0.0, 6.0));
    // straight on from Hold Aft's middle, as near as Hold Fore's doorway lets it
    let f = FORE_S.frame();
    let y = f.local(AFT_S.frame().p(Vec3::new(AFT_S.len + 14.0, 0.0, 6.0))).y.clamp(-4.0, 4.0);
    let b = f.p(Vec3::new(1.0, y, 6.0));
    (a, b)
}

fn spine_ramp(out: &mut Vec<Piece>) {
    let (a, b) = ramp_ends();
    let f = Frame::level(a, b - a).rolled(13.0);
    let l = f.local(b);
    let mut k = Kit::new(out, f);
    k.slab(
        (0.0, l.x),
        (-2.0, 2.0),
        l.z.min(0.0),
        l.z.max(0.0),
        if l.z < 0.0 { Rise::NegX } else { Rise::PosX },
        0.5,
        Role::Stair,
    );
}

/// The Tail (MAP.md 5.1): rolled 6°, decks 0, 7 and 14, the roof at 28; three engine bells at its stern whose
/// throats climb into the drive room on deck 7.
fn tail(out: &mut Vec<Piece>) {
    let s = TAIL_S;
    let mut k = Kit::new(out, s.frame());
    let (l, w) = (s.len, s.half_w);
    let iw = w - PLATE;
    let bottom = -s.depth;
    let (x0, x1) = (PLATE, l - PLATE);
    k.bx((0.0, l), (-w, w), (bottom, 0.0), Role::Deck);
    for (side, x0, x1, h) in TAIL_BREACHES {
        let y = if side < 0.0 { (-w, -iw) } else { (iw, w) };
        k.wall_x((0.0, l), y, (0.0, s.top), &[hole(x0, x1, 0.0, h)], Role::Hull);
    }
    let bells = BELLS;
    let throats: Vec<_> = bells.iter().map(|&y| hole(y - 4.0, y + 4.0, 7.0, 11.0)).collect();
    k.wall_y((-iw, iw), (0.0, PLATE), (0.0, s.top), &throats, Role::Hull);
    k.wall_y((-iw, iw), (l - PLATE, l), (0.0, s.top), &[hole(-16.0, 16.0, 0.0, 20.0)], Role::Hull);
    // decks, their stairs and the roof
    k.floor((x0, x1), (-iw, iw), (6.6, 7.0), &[(43.0, 50.0, 14.0, 17.0)], Role::Deck);
    k.floor((x0, x1), (-iw, iw), (13.6, 14.0), &[(43.0, 50.0, -17.0, -14.0)], Role::Deck);
    k.floor((x0, x1), (-iw, iw), (s.top - 0.4, s.top), &[(49.5, 57.0, 17.5, iw), (18.0, 28.0, -8.0, 4.0)], Role::Hull);
    k.slab((40.0, 50.0), (14.0, 17.0), 0.0, 7.0, Rise::PosX, 0.4, Role::Stair);
    // (0.35 thick where a stair starts on a 0.4 m deck, so its underside is not in the deck's)
    k.slab((40.0, 50.0), (-17.0, -14.0), 7.0, 14.0, Rise::PosX, 0.35, Role::Stair);
    // (its foot a little short of x 50, where the deck's strips meet, so its end face is not in theirs)
    k.slab((49.7, 60.0), (14.0, 17.0), 14.0, 21.0, Rise::PosX, 0.35, Role::Stair);
    k.bx((60.0, 63.5), (13.5, iw), (20.6, 21.0), Role::Catwalk);
    k.slab((50.0, 60.0), (18.0, iw), 21.0, s.top, Rise::NegX, 0.4, Role::Stair);
    // machinery: engine casings in the drive room, pipe banks on deck 0, the cell bay's racks on deck 14
    for (x, y) in [(14.0, -7.0), (14.0, 7.0)] {
        k.bx((x - 4.0, x + 4.0), (y - 2.5, y + 2.5), (7.0, 11.0), Role::Machinery);
    }
    for (x, y) in [(15.0, -12.0), (15.0, 12.0), (58.0, -6.0), (25.0, 0.0)] {
        k.bx((x - 3.0, x + 3.0), (y - 1.5, y + 1.5), (0.0, 3.0), Role::Machinery);
    }
    for x in [20.0, 30.0] {
        k.bx((x - 3.0, x + 3.0), (-iw, -19.6), (14.0, 16.0), Role::Machinery);
    }
    // the engine bells: a floor of fallen plating climbing up each throat (the bells themselves are the shaped
    // hull's: [`super::skin`])
    for y in bells {
        // a little over deck 7 at its top, so the throat's sill in the end wall is a small step
        k.slab((-20.0, PLATE), (y - 4.0, y + 4.0), -5.0, 7.25, Rise::PosX, 1.0, Role::Bell);
    }
}

/// The keel spar's slope and where it is.
pub const SPAR_DEG: f32 = 26.0;
/// The spar's top end (s, z): just aft of the Bow's stern at the start.
pub const SPAR_TOP: (f32, f32) = (560.3, 14.16);

fn keel_spar(out: &mut Vec<Piece>) {
    let run = (SPAR_TOP.1 - scar_floor(519.0) + 1.0) / SPAR_DEG.to_radians().tan();
    let s0 = SPAR_TOP.0 - run;
    let z0 = SPAR_TOP.1 - run * SPAR_DEG.to_radians().tan();
    let mut k = Kit::new(out, scar());
    k.slab((s0, SPAR_TOP.0), (-1.2, 1.2), z0, SPAR_TOP.1, Rise::PosX, 1.2, Role::Spar);
}

/// The Anvil's top (m) and extent (s, t).
pub const ANVIL_TOP: f32 = -8.0;
pub const ANVIL_S_RANGE: (f32, f32) = (658.0, 668.0);
pub const ANVIL_T_RANGE: (f32, f32) = (-5.0, 5.0);

/// The Anvil, its stair down to the gravel and the scaffold catwalk and stair up the west cliff.
fn anvil(out: &mut Vec<Piece>) {
    let mut k = Kit::new(out, scar());
    k.bx(ANVIL_S_RANGE, ANVIL_T_RANGE, (RIVER_BED_Z - 1.0, ANVIL_TOP), Role::Rock);
    k.slab((659.0, 661.0), (-11.5, ANVIL_T_RANGE.0), GORGE_FLOOR_Z, ANVIL_TOP, Rise::PosY, 0.4, Role::Scaffold);
    k.bx((ANVIL_S_RANGE.1, 679.8), (1.0, 3.0), (ANVIL_TOP - 0.3, ANVIL_TOP), Role::Scaffold);
    k.slab((677.5, 679.8), (3.0, 14.4), ANVIL_TOP, 0.0, Rise::PosY, 0.4, Role::Scaffold);
    k.bx((677.5, 682.0), (14.4, 17.5), (-0.3, 0.1), Role::Scaffold);
}

/// The salvage derrick in the Furrow (Z2's top end): a stair tower to +24 (the art puts the lattice, the boom and
/// the guys round it), a winch at its foot.
pub fn derrick_at() -> Vec2 {
    q(521.0, -14.0)
}
pub const DERRICK_TOP: f32 = 24.0;
/// The platform's half size along and across the scar.
pub const DERRICK_HALF: (f32, f32) = (6.0, 3.0);
/// The derrick's frame: on the Furrow's floor, x along the scar toward the gorge, y toward the scar's middle.
pub fn derrick_frame() -> Frame {
    Frame { o: derrick_at().extend(scar_floor(521.0)), ..scar() }
}
/// The platform's height over the derrick's foot.
pub fn derrick_height() -> f32 {
    DERRICK_TOP - scar_floor(521.0)
}
/// The hull plate the derrick has in its slings (cover, like the other plates on the scar's floor).
pub fn slung_plate() -> Frame {
    scar_at(524.0).at(Vec3::new(0.0, 3.0, scar_floor(524.0) - 0.4)).turned(60.0).rolled(-10.0)
}
/// The slung plate's size: half its length, half its thickness, its height.
pub const PLATE_SIZE: (f32, f32, f32) = (3.5, 0.25, 3.2);

fn derrick(out: &mut Vec<Piece>) {
    let mut k = Kit::new(out, derrick_frame());
    k.stair_tower(0.0, derrick_height(), Role::Stair);
    // the winch, on the boom's side of the tower
    k.bx((-1.6, 1.6), (4.6, 6.6), (0.0, 1.7), Role::Machinery);
}

/// Debris on the scar floor: cargo pods, standing hull plates and the deck crane's jib (cover).
fn debris(out: &mut Vec<Piece>) {
    let pods = [
        (120.0, -8.0, 20.0),
        (150.0, 10.0, -15.0),
        (175.0, -3.0, 70.0),
        (205.0, 12.0, 10.0),
        (232.0, -11.0, -30.0),
        (445.0, 6.0, 15.0),
        (470.0, -10.0, 80.0),
        (500.0, 9.0, -20.0),
        (540.0, -6.0, 35.0),
    ];
    for (s, t, yaw) in pods {
        let f = scar_at(s).at(Vec3::new(0.0, t, scar_floor(s))).turned(yaw);
        Kit::new(out, f).bx((-3.0, 3.0), (-1.2, 1.2), (-0.3, 2.6), Role::Pod);
    }
    let plates = [
        (112.0, 4.0, 30.0, 8.0),
        (138.0, -12.0, -40.0, -12.0),
        (160.0, 2.0, 80.0, 6.0),
        (190.0, -14.0, 10.0, 10.0),
        (214.0, -1.0, -65.0, -8.0),
        (238.0, 8.0, 45.0, 14.0),
        (455.0, -2.0, -30.0, 9.0),
    ];
    for (s, t, yaw, lean) in plates {
        let f = scar_at(s).at(Vec3::new(0.0, t, scar_floor(s) - 0.4)).turned(yaw).rolled(lean);
        Kit::new(out, f).bx((-3.5, 3.5), (-0.25, 0.25), (0.0, 3.2), Role::Plate);
    }
    let (l, w, h) = PLATE_SIZE;
    Kit::new(out, slung_plate()).bx((-l, l), (-w, w), (0.0, h), Role::Plate);
    // the deck crane's jib, lying across the scar in the Ember Field
    let f = scar_at(182.0).at(Vec3::new(0.0, 0.0, scar_floor(182.0))).turned(78.0);
    Kit::new(out, f).bx((-22.0, 22.0), (-0.8, 0.8), (-0.2, 1.4), Role::Machinery);
}

/// The Listener's frame: its axis (local x) from its buried end up its length, tilted 28° (MAP.md 5.7).
pub fn listener_frame() -> Frame {
    let along = Frame::level(Vec3::ZERO, Vec3::X).turned(LISTENER_YAW).u;
    // the buried end: half its length (as seen from above) back from the crater's middle, 2 m under the glass
    let o = crater().extend(CRATER_FLOOR_Z - 2.0) - along * LISTENER_LEN * 0.5 * LISTENER_TILT.to_radians().cos();
    Frame::level(o, along).pitched(-LISTENER_TILT)
}
pub const LISTENER_LEN: f32 = 26.0;
pub const LISTENER_R: f32 = 4.0;
pub const LISTENER_TILT: f32 = 28.0;
pub const LISTENER_YAW: f32 = 25.0;

/// The Listener: a smooth spindle with three swept fins near its high end, and the glass ridges thrown up round it.
fn listener(out: &mut Vec<Piece>) {
    let f = listener_frame();
    let mut k = Kit::new(out, f);
    k.shape(Shape::Prism { x0: 0.0, x1: LISTENER_LEN, r: LISTENER_R, sides: 8 }, Role::Listener);
    for k3 in 0..3 {
        let fin = f.rolled(120.0 * k3 as f32 + 30.0);
        Kit::new(out, fin).bx((16.0, 23.0), (-0.3, 0.3), (LISTENER_R - 0.5, LISTENER_R + 4.0), Role::Listener);
    }
    let c = crater();
    for (deg, r, len) in [(80.0, 14.0, 9.0), (200.0, 15.0, 11.0), (320.0, 13.0, 8.0)] {
        let a = (deg as f32).to_radians();
        let at = c + Vec2::new(a.cos(), a.sin()) * r;
        let g = Frame::level(at.extend(CRATER_FLOOR_Z), Vec3::new(-a.sin(), a.cos(), 0.0));
        Kit::new(out, g).bx((-len * 0.5, len * 0.5), (-0.6, 0.6), (-0.4, 1.1), Role::Glass);
    }
}

/// Every static piece of the wreck.
pub fn pieces(out: &mut Vec<Piece>) {
    listener(out);
    tail(out);
    hold_aft(out);
    hold_fore(out);
    super::skin::pieces(out);
    spine_ramp(out);
    keel_spar(out);
    anvil(out);
    derrick(out);
    debris(out);
}

/// Points for tests and the raid data: (name, design point on a floor).
pub fn floor_points() -> Vec<(&'static str, Vec3)> {
    let (t, a, f) = (TAIL_S.frame(), AFT_S.frame(), FORE_S.frame());
    vec![
        ("tail deck 0", t.p(Vec3::new(34.0, 0.0, 0.0))),
        ("tail deck 7", t.p(Vec3::new(30.0, 0.0, 7.0))),
        ("tail deck 14", t.p(Vec3::new(30.0, 0.0, 14.0))),
        ("tail roof", t.p(Vec3::new(40.0, 10.0, 28.0))),
        ("aft tank top", a.p(Vec3::new(30.0, -6.0, 0.0))),
        ("aft mezzanine", a.p(Vec3::new(40.0, -10.0, 6.0))),
        ("aft catwalk", a.p(Vec3::new(40.0, -13.4, 11.0))),
        ("aft top deck", a.p(Vec3::new(40.0, -11.5, 17.0))),
        ("fore tank top", f.p(Vec3::new(30.0, 0.0, 0.0))),
        ("fore mezzanine", f.p(Vec3::new(40.0, -10.0, 6.0))),
        ("fore catwalk", f.p(Vec3::new(40.0, -13.4, 10.0))),
        ("fore top deck", f.p(Vec3::new(40.0, -11.5, 14.0))),
    ]
}
