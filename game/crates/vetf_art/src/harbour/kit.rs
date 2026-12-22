//! The site's art: each tagged collision brush modelled in its own box ([`build`]), plus the paint on the ground
//! ([`markings`]). Solid shapes stay inside their brush, so a player never stands in, or shoots through, something
//! that looks solid. Thin trim (rails, frames, downpipes, the roller-door drums) may stand a few centimetres proud.
//!
//! The shapes are chunky on purpose: frames, ribs, rails and bevels give the ink pass edges to draw, and the cel
//! bands give each face one tone.

use super::Paint;
use super::mesh::{ArtMesh, design_box, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_sim::maps::harbour_yard::{ArtOpening, HarbourArt, OpeningKind, Piece, Role, crane, dims};
use vetf_sim::movement::collision::Look;

/// Local coordinates on a footprint: `s` along its length (flipped when `flip`), `t` across, `z` up from `o.z`.
#[derive(Debug, Clone, Copy)]
pub struct Local {
    pub o: Vec3,
    pub along_x: bool,
    pub len: f32,
    pub wid: f32,
    pub flip: bool,
}

impl Local {
    /// The footprint of the design box `a..b`, its length along its longer side (or along x when told).
    pub fn of(a: Vec3, b: Vec3, along_x: Option<bool>) -> Local {
        let along_x = along_x.unwrap_or(b.x - a.x >= b.y - a.y);
        let (len, wid) = if along_x { (b.x - a.x, b.y - a.y) } else { (b.y - a.y, b.x - a.x) };
        Local { o: a, along_x, len, wid, flip: false }
    }

    /// Like [`Local::of`] but measuring z from the ground (heights given as they are in the world).
    pub fn flat(a: Vec3, b: Vec3, along_x: Option<bool>) -> Local {
        let mut l = Local::of(a, b, along_x);
        l.o.z = 0.0;
        l
    }

    pub fn p(&self, s: f32, t: f32, z: f32) -> Vec3 {
        let s = if self.flip { self.len - s } else { s };
        if self.along_x { self.o + Vec3::new(s, t, z) } else { self.o + Vec3::new(t, s, z) }
    }

    pub fn cuboid(&self, m: &mut ArtMesh, paint: Paint, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32) {
        m.cuboid(paint, self.p(s0, t0, z0), self.p(s1, t1, z1));
    }

    pub fn bar(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        m.bar(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), w);
    }

    /// A wheel or drum whose axis runs across (`t0..t1`) at `s`, `z`.
    pub fn drum(&self, m: &mut ArtMesh, paint: Paint, s: f32, z: f32, t0: f32, t1: f32, r: f32, sides: u32) {
        m.prism(paint, self.p(s, t0, z), self.p(s, t1, z), r, sides);
    }

    /// The direction `s` grows in, in the design frame.
    pub fn s_dir(&self) -> Vec3 {
        let d = if self.along_x { Vec3::X } else { Vec3::Y };
        if self.flip { -d } else { d }
    }

    /// The direction `t` grows in, in the design frame.
    pub fn t_dir(&self) -> Vec3 {
        if self.along_x { Vec3::Y } else { Vec3::X }
    }
}

/// The container colour index of a collision look (the stack's own colour on the ground level).
fn box_colour(look: Look) -> u8 {
    match look {
        Look::ContainerRed => 0,
        Look::ContainerBlue => 1,
        Look::ContainerTeal => 2,
        _ => 3,
    }
}

/// How much a container shows: 2 = everything (the site), 1 = frame and doors (the near port), 0 = a framed box
/// (the ship and the far yards).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    Far,
    Near,
    Full,
}

/// A container's place, for a map that draws its boxes with models of its own ([`ArtMesh::boxes`]).
#[derive(Debug, Clone, Copy)]
pub struct BoxSpot {
    pub at: Local,
    pub h: f32,
    pub colour: u8,
    pub detail: Detail,
}

/// One container in its box `l` (`l.len` long, `l.wid` wide, `h` high), doors at the far end (`s = len`).
pub fn container(m: &mut ArtMesh, l: &Local, h: f32, colour: u8, detail: Detail) {
    if let Some(boxes) = &mut m.boxes {
        boxes.push(BoxSpot { at: *l, h, colour, detail });
        return;
    }
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Box(colour);
    let frame = Paint::BoxFrame(colour);
    let f = 0.15;
    let inset = if detail == Detail::Far { 0.04 } else { 0.07 };
    // the body, set in from the frame
    l.cuboid(m, body, inset, inset, f, len - inset, wid - inset, h - 0.05);
    // corner posts
    for s in [0.0, len - f] {
        for t in [0.0, wid - f] {
            l.cuboid(m, frame, s, t, 0.0, s + f, t + f, h);
        }
    }
    // top and bottom rails, sides and ends
    for (z0, z1) in [(0.0, f), (h - f * 0.9, h)] {
        for t in [0.0, wid - f] {
            l.cuboid(m, frame, f, t, z0, len - f, t + f, z1);
        }
        for s in [0.0, len - f] {
            l.cuboid(m, frame, s, f, z0, s + f, wid - f, z1);
        }
    }
    if detail == Detail::Far {
        return;
    }
    // the doors: a seam down the middle, four locking bars, handles
    let door = len - inset;
    l.cuboid(m, frame, door - 0.01, wid / 2.0 - 0.025, f, door + 0.03, wid / 2.0 + 0.025, h - f);
    for k in [0.13, 0.37, 0.63, 0.87] {
        let t = wid * k;
        l.bar(m, Paint::SteelDark, (door + 0.035, t, f + 0.1), (door + 0.035, t, h - f - 0.1), 0.05);
        let side = if k < 0.5 { 1.0 } else { -1.0 };
        l.bar(m, Paint::SteelDark, (door + 0.045, t, 1.1), (door + 0.045, t + side * 0.28, 1.1), 0.045);
    }
    // the door end's header is deeper
    l.cuboid(m, frame, len - f - 0.06, f, h - f * 1.6, len, wid - f, h);
    // Corrugation, two-tone: a darker groove sheet down each long side, raised ribs in the body colour over it. The
    // ribs alone (one colour) vanished whenever their faces fell in the same light band as the body; the colour
    // keeps the stripes at every angle and distance.
    let groove = Paint::BoxGroove(colour);
    let (z0, z1) = (f + 0.06, h - f - 0.06);
    for (t0, t1) in [(inset - 0.012, inset), (wid - inset, wid - inset + 0.012)] {
        l.cuboid(m, groove, f + 0.04, t0, z0, len - f - 0.04, t1, z1);
    }
    let run = len - 2.0 * f;
    let n = (run / 0.9).floor().max(1.0) as usize;
    let pitch = run / n as f32;
    let proud = if detail == Detail::Full { 0.05 } else { 0.035 };
    for i in 0..n {
        let s = f + pitch * (i as f32 + 0.5);
        for (t0, t1) in [(inset - proud, inset), (wid - inset, wid - inset + proud)] {
            l.cuboid(m, body, s - 0.17, t0, z0, s + 0.17, t1, z1);
        }
    }
    if detail == Detail::Near {
        return;
    }
    // the blind end: grooves and four ribs
    l.cuboid(m, groove, inset - 0.012, f + 0.04, z0, inset, wid - f - 0.04, z1);
    for k in 0..4 {
        let t = f + (wid - 2.0 * f) * (k as f32 + 0.5) / 4.0;
        l.cuboid(m, body, inset - 0.05, t - 0.14, z0, inset, t + 0.14, z1);
    }
    // the plate by the doors
    l.cuboid(m, Paint::LineWhite, door, wid * 0.62, h - 0.62, door + 0.02, wid * 0.86, h - 0.34);
}

/// Builds every piece's art and the ground paint into `m`.
pub fn build(art: &HarbourArt, m: &mut ArtMesh) {
    for p in &art.pieces {
        piece(m, p);
    }
    for o in &art.openings {
        opening(m, o);
    }
    shed_interior(m);
    markings(art, m);
}

/// One piece's art. What is a thing standing in the yard (boxes, racks, cranes, vehicles, barriers) is built as an
/// object ([`ArtMesh::object`]): flat colours whatever its paints. The ground, the walls, the roofs and the quay
/// take their paints' surface patterns.
pub fn piece(m: &mut ArtMesh, p: &Piece) {
    let built = matches!(
        p.role,
        Role::Ground
            | Role::QuayWall
            | Role::Water
            | Role::ShedWall
            | Role::GatehouseWall
            | Role::ShedRoof
            | Role::GatehouseRoof
            | Role::Mezzanine
            | Role::Stair
            | Role::LoadingRamp
    );
    if built { piece_art(m, p) } else { m.object(|m| piece_art(m, p)) }
}

fn piece_art(m: &mut ArtMesh, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    match p.role {
        Role::Ground => {
            let paint = match p.look {
                Look::Concrete => Paint::Apron,
                Look::Floor => Paint::ShedFloor,
                _ => Paint::Asphalt,
            };
            let z = b.z;
            m.poly(
                paint,
                &[Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)],
                Vec3::Z,
            );
        }
        Role::QuayWall => quay_wall(m, a.x, b.x),
        // the sea plane draws the water
        Role::Water => {}
        Role::Containers { along_x } => containers(m, p, a, b, along_x),
        Role::CraneLeg => crane_leg(m, a, b),
        Role::CraneBeam => crane_beam(m, a, b),
        Role::CraneTrolley => crane_trolley(m, a, b),
        Role::CraneCab => crane_cab(m, a, b),
        Role::Spreader => spreader(m, a, b),
        Role::ShedWall => wall(m, a, b, shed_centre(), WallStyle::Shed),
        Role::GatehouseWall => wall(m, a, b, gatehouse_centre(a), WallStyle::Gatehouse),
        Role::ShedRoof => shed_roof(m, a, b),
        Role::GatehouseRoof => flat_roof(m, a, b),
        Role::Mezzanine => mezzanine(m, a, b),
        Role::MezzRail => rail(m, a, b),
        Role::Stair => stair(m, a, b, p.ramp.map(super::mesh::to_design)),
        Role::Rack => rack(m, a, b),
        Role::Crates => crates(m, a, b),
        Role::LoadingRamp => loading_ramp(m, a, b, p.ramp.map(super::mesh::to_design)),
        Role::Bollard => bollard(m, (a + b) * 0.5, a.z),
        Role::Forklift => forklift(m, a, b),
        Role::ForkLoad => fork_load(m, a, b),
        Role::MezzPost => mezz_post(m, a, b),
        Role::Barrier => barrier(m, a, b),
        Role::Pallets => pallets(m, a, b),
    }
}

// ---------------------------------------------------------------------------------------------- containers

fn containers(m: &mut ArtMesh, p: &Piece, a: Vec3, b: Vec3, along_x: bool) {
    let h = dims::BOX_H;
    let n = ((b.z - a.z) / h).round().max(1.0) as usize;
    for k in 0..n {
        let z0 = a.z + k as f32 * h;
        let colour = if k == 0 && a.z < 0.1 {
            box_colour(p.look)
        } else {
            (hash01(a.x, a.y, k as u32 + 11) * 8.0) as u8 % 8
        };
        let mut l = Local::of(Vec3::new(a.x, a.y, z0), Vec3::new(b.x, b.y, z0 + h), Some(along_x));
        l.flip = hash01(a.x + z0, a.y, 3) < 0.5;
        container(m, &l, h, colour, Detail::Full);
    }
}

// ---------------------------------------------------------------------------------------------- the quay

/// The quay wall from `x0` to `x1`: its face down to the water, the coping, fenders and ladders (shared with the
/// port beyond the site).
pub fn quay_wall(m: &mut ArtMesh, x0: f32, x1: f32) {
    let edge = dims::QUAY_EDGE;
    let water = dims::WATER_Z;
    m.cuboid(Paint::Concrete, Vec3::new(x0, edge, water - 2.0), Vec3::new(x1, edge + 0.6, -0.3));
    m.cuboid(Paint::QuayCap, Vec3::new(x0, edge, -0.3), Vec3::new(x1, edge + 0.75, 0.0));
    // fenders between the bollards, ladders every 26 m
    let first = (x0 / 8.0).ceil() as i32;
    let last = (x1 / 8.0).floor() as i32;
    for k in first..=last {
        let x = k as f32 * 8.0 + 2.0;
        if x - 0.6 < x0 || x + 0.6 > x1 {
            continue;
        }
        m.cuboid(Paint::Rubber, Vec3::new(x - 0.6, edge + 0.6, water - 0.2), Vec3::new(x + 0.6, edge + 0.95, -0.45));
        m.cuboid(Paint::Rubber, Vec3::new(x - 0.7, edge + 0.6, -0.45), Vec3::new(x + 0.7, edge + 1.0, -0.3));
    }
    let first = (x0 / 26.0).ceil() as i32;
    let last = (x1 / 26.0).floor() as i32;
    for k in first..=last {
        let x = k as f32 * 26.0 + 13.0;
        if x - 0.4 < x0 || x + 0.4 > x1 {
            continue;
        }
        let y = edge + 0.68;
        for dx in [-0.25, 0.25] {
            m.bar(Paint::SteelDark, Vec3::new(x + dx, y, water - 1.0), Vec3::new(x + dx, y, 0.05), 0.06);
        }
        let mut z = water - 0.8;
        while z < -0.2 {
            m.bar(Paint::SteelDark, Vec3::new(x - 0.25, y, z), Vec3::new(x + 0.25, y, z), 0.04);
            z += 0.3;
        }
        // the grab hoop over the coping (inside the quay-edge clip: nobody stands there)
        m.bar(Paint::LineYellow, Vec3::new(x - 0.25, edge + 0.2, 0.0), Vec3::new(x - 0.25, edge + 0.2, 0.9), 0.05);
        m.bar(Paint::LineYellow, Vec3::new(x + 0.25, edge + 0.2, 0.0), Vec3::new(x + 0.25, edge + 0.2, 0.9), 0.05);
        m.bar(Paint::LineYellow, Vec3::new(x - 0.25, edge + 0.2, 0.9), Vec3::new(x + 0.25, edge + 0.2, 0.9), 0.05);
    }
}

/// A mushroom bollard standing on `z` (its collision box is 0.6 m each way).
pub fn bollard(m: &mut ArtMesh, c: Vec3, z: f32) {
    let at = |h: f32| Vec3::new(c.x, c.y, z + h);
    m.prism(Paint::SteelDark, at(0.0), at(0.05), 0.29, 8);
    m.prism(Paint::Rubber, at(0.05), at(0.42), 0.19, 8);
    m.prism(Paint::LineYellow, at(0.28), at(0.36), 0.205, 8);
    m.frustum(Paint::Rubber, at(0.42), at(0.6), 0.29, 0.24, 8);
}

// ---------------------------------------------------------------------------------------------- the crane

pub fn crane_leg(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    // the crane's girders run north-south, so it travels east-west: the bogie rolls along x, on the rails
    let l = Local::flat(a, b, Some(true));
    let (len, wid) = (l.len, l.wid);
    // the bogie: a frame on two wheels rolling along the rail (east-west)
    l.cuboid(m, Paint::SteelDark, 0.0, 0.05, 0.55, len, wid - 0.05, 1.2);
    for s in [len * 0.27, len * 0.73] {
        l.drum(m, Paint::Steel, s, 0.3, 0.18, wid - 0.18, 0.28, 10);
    }
    l.cuboid(m, Paint::SteelDark, 0.04, 0.12, 0.25, len - 0.04, 0.2, 0.6);
    l.cuboid(m, Paint::SteelDark, 0.04, wid - 0.2, 0.25, len - 0.04, wid - 0.12, 0.6);
    // hazard bands, then the column, then its capital
    for k in 0..4 {
        let z = 1.2 + k as f32 * 0.3;
        let paint = if k % 2 == 0 { Paint::Hazard } else { Paint::CraneYellow };
        l.cuboid(m, paint, 0.03, 0.03, z, len - 0.03, wid - 0.03, z + 0.3);
    }
    l.cuboid(m, Paint::CraneYellow, 0.08, 0.08, 2.4, len - 0.08, wid - 0.08, 9.55);
    // flange strips down the corners give the column its edges
    for (s, t) in [(0.0, 0.0), (len - 0.12, 0.0), (0.0, wid - 0.12), (len - 0.12, wid - 0.12)] {
        l.cuboid(m, Paint::CraneYellow, s, t, 2.4, s + 0.12, t + 0.12, 9.55);
    }
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.0, 9.55, len, wid, 10.0);
    // Knee braces into the beams over it (their ends run into the bottom flanges): along the y beam toward the other
    // legs, and along the x beam where one stands over the leg. The south legs have none (the beams run on past them
    // over the truck lane, `crane::BEAM_SOUTH`), so their second brace props that cantilever instead.
    let (cx, cy) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let south = cy < (dims::CRANE_Y.0 + dims::CRANE_Y.1) / 2.0;
    let toward_y = if south { 1.0 } else { -1.0 };
    let top = dims::CRANE_TOP.0 + 0.1;
    m.bar(Paint::CraneYellow, Vec3::new(cx, cy, 7.0), Vec3::new(cx, cy + toward_y * 3.4, top), 0.34);
    if south {
        let reach = cy - crane::BEAM_SOUTH - 0.5;
        m.bar(Paint::CraneYellow, Vec3::new(cx, cy, 7.4), Vec3::new(cx, cy - reach, top), 0.34);
    } else {
        // (its art is built with the gantry at rest, where `CRANE_X` has it)
        let toward_x = if cx < (dims::CRANE_X.0 + dims::CRANE_X.1) / 2.0 { 1.0 } else { -1.0 };
        m.bar(Paint::CraneYellow, Vec3::new(cx, cy, 7.4), Vec3::new(cx + toward_x * 3.0, cy, top), 0.34);
    }
}

pub fn crane_beam(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let z = a.z;
    // the box girder, its bottom flange a little wider, the walkway plate on top
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.06, z + 0.12, len, wid - 0.06, z + h);
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.0, z, len, wid, z + 0.12);
    l.cuboid(m, Paint::Deck, 0.08, 0.12, z + h, len - 0.08, wid - 0.12, z + h + 0.015);
    // stiffeners down both faces
    let n = (len / 1.6).floor().max(1.0) as usize;
    for i in 1..n {
        let s = len * i as f32 / n as f32;
        for (t0, t1) in [(0.02, 0.06), (wid - 0.06, wid - 0.02)] {
            l.cuboid(m, Paint::CraneYellow, s - 0.06, t0, z + 0.12, s + 0.06, t1, z + h);
        }
    }
    // a hand rail along the outer edge of the frame
    let centre = Vec2::new((dims::CRANE_X.0 + dims::CRANE_X.1) / 2.0, (dims::CRANE_Y.0 + dims::CRANE_Y.1) / 2.0);
    let mid = Vec2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let outer_t = if l.along_x {
        if mid.y < centre.y { 0.06 } else { wid - 0.06 }
    } else if mid.x < centre.x {
        0.06
    } else {
        wid - 0.06
    };
    let top = z + h;
    let posts = (len / 2.0).ceil().max(1.0) as usize;
    for i in 0..=posts {
        let s = (len * i as f32 / posts as f32).clamp(0.05, len - 0.05);
        l.bar(m, Paint::CraneYellow, (s, outer_t, top), (s, outer_t, top + 1.1), 0.06);
    }
    for rz in [0.55, 1.1] {
        l.bar(m, Paint::CraneYellow, (0.05, outer_t, top + rz), (len - 0.05, outer_t, top + rz), 0.06);
    }
    l.cuboid(m, Paint::CraneYellow, 0.0, outer_t - 0.03, top, len, outer_t + 0.03, top + 0.12);
}

/// The trolley beam that runs along the crane's beams: its girder, a walkway on top, an end truck with wheels
/// riding each beam, and the hoist under its middle (two drums the ropes come off, in a frame, a motor between).
pub fn crane_trolley(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, Some(true));
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.05, a.z + 0.1, len, wid - 0.05, a.z + h);
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.0, a.z, len, wid, a.z + 0.1);
    l.cuboid(m, Paint::Deck, 0.1, 0.12, a.z + h, len - 0.1, wid - 0.12, a.z + h + 0.015);
    // the end trucks over the beams, wheels on the beams' tops
    for (s0, s1) in [(-0.9, 0.0), (len, len + 0.9)] {
        l.cuboid(m, Paint::CraneYellow, s0, -0.25, a.z + h, s1, wid + 0.25, a.z + h + 0.3);
        l.cuboid(m, Paint::Hazard, s0, -0.27, a.z + h + 0.08, s1, wid + 0.27, a.z + h + 0.18);
        for t in [-0.1, wid + 0.1] {
            m.prism(
                Paint::SteelDark,
                l.p((s0 + s1) / 2.0 - 0.05, t, a.z + h + 0.12),
                l.p((s0 + s1) / 2.0 + 0.05, t, a.z + h + 0.12),
                0.13,
                10,
            );
        }
    }
    // the hoist under the middle: drums along the beam, the ropes' sheaves, its frame and motor
    let c = len / 2.0;
    for s in [c - 2.0, c + 2.0] {
        l.cuboid(m, Paint::CraneYellow, s - 0.7, 0.05, a.z - 0.75, s - 0.6, wid - 0.05, a.z);
        l.cuboid(m, Paint::CraneYellow, s + 0.6, 0.05, a.z - 0.75, s + 0.7, wid - 0.05, a.z);
        m.prism(Paint::SteelDark, l.p(s - 0.6, wid / 2.0, a.z - 0.4), l.p(s + 0.6, wid / 2.0, a.z - 0.4), 0.34, 12);
    }
    l.cuboid(m, Paint::SteelDark, c - 1.2, 0.15, a.z - 0.55, c + 1.2, wid - 0.15, a.z);
    l.cuboid(m, Paint::CabWhite, c - 0.6, 0.2, a.z - 0.5, c + 0.6, wid - 0.2, a.z - 0.05);
}

/// A spreader in its box, lying along its longer side (its frame; the headblock rises above it to where the ropes hang it from):
/// a yellow frame with hazard-striped ends, twistlock castings at the corners, a guide arm at each corner.
pub fn spreader(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid) = (l.len, l.wid);
    let (z0, z1) = (a.z, b.z);
    // two long beams and the cross members
    for (t0, t1) in [(0.0, 0.3), (wid - 0.3, wid)] {
        l.cuboid(m, Paint::CraneYellow, 0.0, t0, z0 + 0.05, len, t1, z1);
    }
    for s in [0.0, len / 2.0 - 0.15, len - 0.3] {
        l.cuboid(m, Paint::CraneYellow, s, 0.3, z0 + 0.1, s + 0.3, wid - 0.3, z1 - 0.03);
    }
    for (s0, s1) in [(0.0, 0.5), (len - 0.5, len)] {
        for k in 0..3 {
            let t0 = wid * k as f32 / 3.0;
            if k % 2 == 1 {
                l.cuboid(m, Paint::Hazard, s0, t0, z1 - 0.02, s1, t0 + wid / 3.0, z1 + 0.005);
            }
        }
    }
    // twistlocks at the corners, flippers (guide arms) down past them
    for s in [0.12, len - 0.12] {
        for t in [0.12, wid - 0.12] {
            l.cuboid(m, Paint::SteelDark, s - 0.1, t - 0.1, z0, s + 0.1, t + 0.1, z0 + 0.05);
            let (fs, ft) = (if s < len / 2.0 { -0.04 } else { len + 0.04 }, if t < wid / 2.0 { -0.04 } else { wid + 0.04 });
            l.bar(m, Paint::CraneYellow, (fs, ft, z1), (fs, ft, z0 - 0.25), 0.07);
        }
    }
    // the headblock up to the ropes, its sheaves
    let (c, mid) = (len / 2.0, wid / 2.0);
    l.cuboid(m, Paint::SteelDark, c - 2.3, mid - 0.7, z1, c + 2.3, mid + 0.7, z0 + crane::HEADBLOCK - 0.1);
    for s in [c - 2.0, c + 2.0] {
        m.prism(Paint::Steel, l.p(s, mid - 0.6, z0 + crane::HEADBLOCK - 0.12), l.p(s, mid + 0.6, z0 + crane::HEADBLOCK - 0.12), 0.12, 10);
    }
}

pub fn crane_cab(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid) = (l.len, l.wid);
    let (z0, z1) = (a.z, b.z);
    l.cuboid(m, Paint::CabWhite, 0.0, 0.0, z0, len, wid, z0 + 0.45);
    l.cuboid(m, Paint::Glass, 0.06, 0.06, z0 + 0.45, len - 0.06, wid - 0.06, z1 - 0.35);
    l.cuboid(m, Paint::CabWhite, -0.05, -0.05, z1 - 0.35, len + 0.05, wid + 0.05, z1);
    // mullions
    let n = (len / 1.25).round().max(1.0) as usize;
    for i in 0..=n {
        let s = (len * i as f32 / n as f32).clamp(0.05, len - 0.05);
        for t in [0.03, wid - 0.03] {
            l.bar(m, Paint::CabWhite, (s, t, z0 + 0.45), (s, t, z1 - 0.35), 0.1);
        }
    }
    for t in [wid * 0.5] {
        for s in [0.03, len - 0.03] {
            l.bar(m, Paint::CabWhite, (s, t, z0 + 0.45), (s, t, z1 - 0.35), 0.1);
        }
    }
    // the warning beacon under the cab
    m.prism(Paint::SignCoral, l.p(len / 2.0, wid / 2.0, z0 - 0.2), l.p(len / 2.0, wid / 2.0, z0), 0.14, 8);
}

// ---------------------------------------------------------------------------------------------- walls

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WallStyle {
    Shed,
    Gatehouse,
}

fn shed_centre() -> Vec2 {
    let (x0, y0, x1, y1) = dims::SHED;
    Vec2::new((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

/// The gatehouse a wall piece belongs to: the west one or its mirror.
fn gatehouse_centre(a: Vec3) -> Vec2 {
    if a.x < dims::AXIS { Vec2::new(5.5, 55.0) } else { Vec2::new(2.0 * dims::AXIS - 5.5, 55.0) }
}

/// A wall piece: its core, plinth, ribs (shed) or render (gatehouse), and the band at the top.
fn wall(m: &mut ArtMesh, a: Vec3, b: Vec3, centre: Vec2, style: WallStyle) {
    // the wall runs along its longer side; t = 0 is the side toward the building's centre
    let along_x = b.x - a.x >= b.y - a.y;
    let mut l = Local::flat(a, b, Some(along_x));
    let inner_low = if along_x { (a.y + b.y) / 2.0 > centre.y } else { (a.x + b.x) / 2.0 > centre.x };
    // `inner_low`: the inside is at low t
    let (len, wid) = (l.len, l.wid);
    let z0 = 0.0;
    let (za, zb) = (a.z, b.z);
    l.o.z = z0;
    // a span across the wall reaching `d` past its outside face
    let proud = |d: f32| if inner_low { (0.0, wid + d) } else { (-d, wid) };
    let (core, rib, plinth_paint, plinth_h, band) = match style {
        WallStyle::Shed => (Paint::Cladding, Paint::CladdingRib, Paint::Plinth, 0.6, Some(6.55)),
        WallStyle::Gatehouse => (Paint::Render, Paint::Render, Paint::Plinth, 0.35, None),
    };
    // The core stops where the plinth and the top band (both full depth) take over: overlapping them left two faces
    // on one plane at every door and wall end, which z-fought.
    let core_z0 = if za < plinth_h { zb.min(plinth_h) } else { za };
    let core_z1 = match band {
        Some(bz) if zb > bz => bz.max(za),
        _ => zb,
    };
    if core_z1 > core_z0 {
        l.cuboid(m, core, 0.0, 0.035, core_z0, len, wid - 0.035, core_z1);
    }
    if za < plinth_h {
        let (t0, t1) = proud(0.03);
        l.cuboid(m, plinth_paint, 0.0, t0, za, len, t1, zb.min(plinth_h));
    }
    if style == WallStyle::Shed && len > 0.5 {
        // ribs on both faces
        let (r0, r1) = (za.max(plinth_h), zb.min(6.55));
        if r1 - r0 > 0.3 {
            let n = (len / 0.8).floor().max(1.0) as usize;
            for i in 0..n {
                let s = len * (i as f32 + 0.5) / n as f32;
                for (t0, t1) in [(0.0, 0.035), (wid - 0.035, wid)] {
                    l.cuboid(m, rib, s - 0.07, t0, r0, s + 0.07, t1, r1);
                }
            }
        }
    }
    if let Some(bz) = band
        && zb > bz
    {
        // the fascia and a teal stripe under it, outside only
        let (c0, c1) = proud(0.04);
        l.cuboid(m, Paint::Trim, 0.0, c0, bz.max(za), len, c1, zb);
        if za < bz {
            let (s0, s1) = if inner_low { (wid, wid + 0.045) } else { (-0.045, 0.0) };
            l.cuboid(m, Paint::SignTeal, 0.0, s0, (bz - 0.35).max(za), len, s1, bz);
        }
    }
}

/// A frame round a hole in a wall; doors get their leaf opened flat against the outside, windows a sill, roller
/// doors their drum and guide rails.
pub fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let (z0, z1) = (a.z, b.z);
    // which side is outside: away from the building the opening belongs to
    let mid = (a + b) * 0.5;
    let shed = shed_centre();
    let (x0, y0, x1, y1) = dims::SHED;
    let in_shed = mid.x > x0 - 1.0 && mid.x < x1 + 1.0 && mid.y > y0 - 1.0 && mid.y < y1 + 1.0;
    let centre = if in_shed { shed } else { gatehouse_centre(a) };
    let out_high = if along_x { mid.y > centre.y } else { mid.x > centre.x };
    let w = 0.12;
    // The frame reaches `lip` into the hole: its faces stand in front of the wall's cut faces (the reveal, the
    // lintel's soffit, the sill below) instead of on them, which z-fought.
    let lip = 0.02;
    match o.kind {
        OpeningKind::Window => {
            // a dark frame round the hole, a sill outside
            let fp = Paint::WindowFrame;
            for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
                l.cuboid(m, fp, s0, -0.05, z0 - 0.05, s1, wid + 0.05, z1 + w);
            }
            l.cuboid(m, fp, -w, -0.05, z1 - lip, len + w, wid + 0.05, z1 + w);
            let (s0, s1) = if out_high { (-0.05, wid + 0.14) } else { (-0.14, wid + 0.05) };
            l.cuboid(m, Paint::Trim, -w - 0.05, s0, z0 - 0.08, len + w + 0.05, s1, z0 + lip);
            // the glass in the middle of the wall, in panes about a metre wide, a glint across each
            let mid = wid / 2.0;
            l.cuboid(m, Paint::GlassClear, lip, mid - 0.01, z0 + lip, len - lip, mid + 0.01, z1 - lip);
            let panes = (len / 1.1).round().max(1.0) as usize;
            for k in 1..panes {
                let sk = len * k as f32 / panes as f32;
                l.cuboid(m, fp, sk - 0.03, mid - 0.04, z0, sk + 0.03, mid + 0.04, z1);
            }
            let pane = len / panes as f32;
            for k in 0..panes {
                let s0 = pane * k as f32 + pane * 0.2;
                let rise = (z1 - z0) * 0.7;
                for face in [mid + 0.012, mid - 0.012] {
                    let n = if face > mid { 1.0 } else { -1.0 };
                    let pts = [
                        l.p(s0, face, z0 + 0.1),
                        l.p(s0 + 0.09, face, z0 + 0.1),
                        l.p(s0 + 0.09 + rise * 0.5, face, z0 + 0.1 + rise),
                        l.p(s0 + rise * 0.5, face, z0 + 0.1 + rise),
                    ];
                    m.poly(Paint::GlassGlint, &pts, l.t_dir() * n);
                }
            }
        }
        OpeningKind::Door => {
            // a dark steel frame, a threshold plate
            let fp = Paint::WindowFrame;
            for (s0, s1) in [(-w, lip), (len - lip, len + w)] {
                l.cuboid(m, fp, s0, -0.04, z0, s1, wid + 0.04, z1 + w);
            }
            l.cuboid(m, fp, -w, -0.04, z1 - lip, len + w, wid + 0.04, z1 + w);
            l.cuboid(m, Paint::Steel, lip, -0.02, z0, len - lip, wid + 0.02, z0 + 0.025);
            // The leaf, swung right round and held open flat against the outside wall, hinged on the far jamb: its
            // inside face shows, with the push bar, the kick plate and the vision panel.
            let (f0, f1) = if out_high { (wid + 0.045, wid + 0.09) } else { (-0.09, -0.045) };
            let face = if out_high { f1 } else { f0 };
            let out = if out_high { 1.0 } else { -1.0 };
            let (l0, l1) = (len + w + 0.02, len + w + len - 0.02);
            l.cuboid(m, Paint::Door, l0, f0, z0 + 0.02, l1, f1, z1 - 0.02);
            // two sunk panels, a darker edge round the leaf
            for (p0, p1) in [(z0 + 0.35, z0 + 0.95), (z0 + 1.6, z1 - 0.35)] {
                let (d0, d1) = if out_high { (face, face + 0.006) } else { (face - 0.006, face) };
                l.cuboid(m, Paint::DoorDark, l0 + 0.18, d0, p0, l1 - 0.18, d1, p1);
            }
            // the vision panel, the push bar on its brackets, the kick plate
            let (g0, g1) = if out_high { (face, face + 0.01) } else { (face - 0.01, face) };
            l.cuboid(m, Paint::Glass, l0 + 0.3, g0, z1 - 0.95, l1 - 0.3, g1, z1 - 0.45);
            let (b0, b1) = if out_high { (face + 0.05, face + 0.09) } else { (face - 0.09, face - 0.05) };
            l.cuboid(m, Paint::Steel, l0 + 0.12, b0, z0 + 0.98, l1 - 0.12, b1, z0 + 1.06);
            for sb in [l0 + 0.15, l1 - 0.2] {
                let (k0, k1) = if out_high { (face, face + 0.06) } else { (face - 0.06, face) };
                l.cuboid(m, Paint::SteelDark, sb, k0, z0 + 0.96, sb + 0.05, k1, z0 + 1.08);
            }
            l.cuboid(m, Paint::Steel, l0 + 0.02, g0, z0 + 0.04, l1 - 0.02, g1, z0 + 0.28);
            // hinges between the jamb and the leaf
            for zh in [z0 + 0.25, z0 + 1.05, z1 - 0.3] {
                l.cuboid(m, Paint::SteelDark, len + w - 0.02, f0 - 0.01 * out, zh, l0 + 0.04, f1, zh + 0.12);
            }
            // the closer's arm from the head of the frame to the top of the leaf
            let arm_t = if out_high { wid + 0.08 } else { -0.08 };
            l.bar(m, Paint::SteelDark, (len + w - 0.05, arm_t, z1 + 0.06), (l0 + 0.45, arm_t, z1 - 0.12), 0.04);
            // a canopy over the door, its lamp under it
            let (c0, c1) = if out_high { (wid, wid + 0.75) } else { (-0.75, 0.0) };
            l.cuboid(m, Paint::SteelDark, -0.25, c0, z1 + 0.32, len + 0.25, c1, z1 + 0.42);
            for sb in [-0.15, len + 0.1] {
                let (k0, k1) = if out_high { (wid, wid + 0.6) } else { (-0.6, 0.0) };
                l.cuboid(m, Paint::SteelDark, sb, k0, z1 + 0.42, sb + 0.05, k1, z1 + 0.5);
            }
            let (h0, h1) = if out_high { (wid + 0.25, wid + 0.5) } else { (-0.5, -0.25) };
            l.cuboid(m, Paint::Lamp, len / 2.0 - 0.2, h0, z1 + 0.27, len / 2.0 + 0.2, h1, z1 + 0.32);
        }
        OpeningKind::Roller => {
            // the drum box over the door, outside
            let (d0, d1) = if out_high { (wid, wid + 0.55) } else { (-0.55, 0.0) };
            l.cuboid(m, Paint::RollerDoor, -0.2, d0, z1, len + 0.2, d1, z1 + 0.6);
            l.cuboid(m, Paint::SteelDark, -0.22, d0.min(d1) - 0.01, z1 + 0.6, len + 0.22, d0.max(d1) + 0.01, z1 + 0.66);
            // the rolled-up door's bottom slat shows under the drum
            l.cuboid(m, Paint::RollerDoor, 0.0, 0.08, z1 - 0.18, len, wid - 0.08, z1);
            // guide rails with hazard stripes at the bottom
            let (r0, r1) = if out_high { (wid, wid + 0.12) } else { (-0.12, 0.0) };
            for (s0, s1) in [(-0.16, 0.0), (len, len + 0.16)] {
                l.cuboid(m, Paint::SteelDark, s0, r0, z0 + 1.2, s1, r1, z1);
                for k in 0..4 {
                    let z = z0 + k as f32 * 0.3;
                    let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
                    l.cuboid(m, paint, s0, r0, z, s1, r1, z + 0.3);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the warehouse

pub fn shed_roof(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let (z0, z1) = (a.z, b.z);
    // The slab, with a hole under each skylight strip: the glazing casts no shadow (`Paint::Skylight`), so the sun
    // falls through in patches on the floor and the racks inside. The collision roof stays whole.
    let lights = skylights(a, b);
    let mut x = a.x;
    for &(s0, s1) in &lights {
        m.cuboid(Paint::Roof, Vec3::new(x, a.y, z0), Vec3::new(s0, b.y, z1));
        m.cuboid(Paint::Roof, Vec3::new(s0, a.y, z0), Vec3::new(s1, a.y + 1.6, z1));
        m.cuboid(Paint::Roof, Vec3::new(s0, b.y - 1.6, z0), Vec3::new(s1, b.y, z1));
        x = s1;
    }
    m.cuboid(Paint::Roof, Vec3::new(x, a.y, z0), Vec3::new(b.x, b.y, z1));
    // standing seams north-south (not across the glazing), skylight strips, gutters along both long sides
    let mut x = a.x + 0.45;
    while x < b.x - 0.3 {
        if !lights.iter().any(|&(s0, s1)| x > s0 - 0.1 && x < s1 + 0.1) {
            m.cuboid(Paint::Roof, Vec3::new(x - 0.04, a.y + 0.05, z1), Vec3::new(x + 0.04, b.y - 0.05, z1 + 0.06));
        }
        x += 0.9;
    }
    for &(s0, s1) in &lights {
        m.cuboid(Paint::Skylight, Vec3::new(s0, a.y + 1.6, z1 - 0.04), Vec3::new(s1, b.y - 1.6, z1 + 0.09));
        m.cuboid(Paint::Trim, Vec3::new(s0 - 0.06, a.y + 1.5, z1), Vec3::new(s1 + 0.06, a.y + 1.6, z1 + 0.12));
        m.cuboid(Paint::Trim, Vec3::new(s0 - 0.06, b.y - 1.6, z1), Vec3::new(s1 + 0.06, b.y - 1.5, z1 + 0.12));
    }
    for (y0, y1) in [(a.y - 0.18, a.y), (b.y, b.y + 0.18)] {
        m.cuboid(Paint::Trim, Vec3::new(a.x, y0, z0 - 0.1), Vec3::new(b.x, y1, z1 - 0.05));
    }
    // fascia on the gable ends
    for (x0, x1) in [(a.x - 0.04, a.x), (b.x, b.x + 0.04)] {
        m.cuboid(Paint::Trim, Vec3::new(x0, a.y, z0), Vec3::new(x1, b.y, z1));
    }
    // downpipes from the gutters, clear of every door and window
    let (_, sy0, _, sy1) = dims::SHED;
    for x in [29.0, 48.5, 2.0 * dims::AXIS - 48.5, 2.0 * dims::AXIS - 29.0] {
        for (y, out) in [(sy0, -1.0), (sy1, 1.0)] {
            let yy = y + out * 0.24;
            m.bar(Paint::Trim, Vec3::new(x, yy, 0.1), Vec3::new(x, yy, z0 - 0.05), 0.12);
            m.cuboid(Paint::Trim, Vec3::new(x - 0.12, yy - 0.12, 0.0), Vec3::new(x + 0.12, yy + 0.12, 0.12));
        }
    }
}

/// The skylight strips across a roof piece (x spans): five, 9.5 m apart.
fn skylights(a: Vec3, b: Vec3) -> Vec<(f32, f32)> {
    (0..5).map(|k| a.x + 6.0 + k as f32 * 9.5).map(|x| (x, x + 1.35)).filter(|&(_, x1)| x1 < b.x - 0.5).collect()
}

/// Where the warehouse's point lights hang: under its ceiling lamps, over the two aisles.
pub fn shed_lamp_spots() -> Vec<Vec3> {
    let (x0, y0, x1, y1) = dims::SHED;
    let mut v = Vec::new();
    let mut x = x0 + 9.0;
    while x < x1 - 4.0 {
        for y in [y0 + 3.0, y1 - 3.0] {
            v.push(Vec3::new(x, y, dims::SHED_H - 1.3));
        }
        x += 12.0;
    }
    v
}

/// The trusses, the lamps and the lamps' fittings under the shed roof (above anyone's head).
fn shed_interior(m: &mut ArtMesh) {
    let (x0, y0, x1, y1) = dims::SHED;
    let top = dims::SHED_H;
    let (ya, yb) = (y0 + 0.15, y1 - 0.15);
    let mut x = x0 + 6.0;
    while x < x1 - 3.0 {
        m.bar(Paint::SteelDark, Vec3::new(x, ya, top - 0.75), Vec3::new(x, yb, top - 0.75), 0.14);
        m.bar(Paint::SteelDark, Vec3::new(x, ya, top - 0.12), Vec3::new(x, yb, top - 0.12), 0.14);
        let n = 8;
        for i in 0..n {
            let y = ya + (yb - ya) * i as f32 / n as f32;
            let y2 = ya + (yb - ya) * (i + 1) as f32 / n as f32;
            let (za, zb) = if i % 2 == 0 { (top - 0.75, top - 0.12) } else { (top - 0.12, top - 0.75) };
            m.bar(Paint::SteelDark, Vec3::new(x, y, za), Vec3::new(x, y2, zb), 0.08);
        }
        for y in [y0 + 3.0, (y0 + y1) / 2.0, y1 - 3.0] {
            let lx = x + 3.0;
            if lx < x1 - 1.0 {
                m.cuboid(Paint::SteelDark, Vec3::new(lx - 0.25, y - 0.9, top - 0.95), Vec3::new(lx + 0.25, y + 0.9, top - 0.85));
                m.cuboid(Paint::Lamp, Vec3::new(lx - 0.18, y - 0.8, top - 1.0), Vec3::new(lx + 0.18, y + 0.8, top - 0.95));
                m.bar(Paint::SteelDark, Vec3::new(lx, y, top - 0.85), Vec3::new(lx, y, top - 0.3), 0.03);
            }
        }
        x += 6.0;
    }
}

/// The gatehouses' roofs: a slab with a white fascia.
pub fn flat_roof(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    m.cuboid(Paint::Roof, Vec3::new(a.x + 0.06, a.y + 0.06, a.z), Vec3::new(b.x - 0.06, b.y - 0.06, b.z));
    let f = 0.06;
    m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, a.z), Vec3::new(b.x, a.y + f, b.z + 0.05));
    m.cuboid(Paint::Trim, Vec3::new(a.x, b.y - f, a.z), Vec3::new(b.x, b.y, b.z + 0.05));
    m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, a.z), Vec3::new(a.x + f, b.y, b.z + 0.05));
    m.cuboid(Paint::Trim, Vec3::new(b.x - f, a.y, a.z), Vec3::new(b.x, b.y, b.z + 0.05));
    // a sign over the yard-side door in the team's colour
    let west = a.x < dims::AXIS;
    let paint = if west { Paint::SignTeal } else { Paint::SignCoral };
    let x = if west { b.x } else { a.x };
    let out = if west { 1.0 } else { -1.0 };
    // beside the door (y 54-55.5), on the wall's outside face
    let (sx0, sx1) = (x - 0.275 * out, x - 0.22 * out);
    m.cuboid(paint, Vec3::new(sx0.min(sx1), 52.3, a.z - 0.75), Vec3::new(sx0.max(sx1), 53.8, a.z - 0.2));
}

/// The storage deck in a back corner of the warehouse: chequer plate on joists, a yellow channel along its open
/// edges, an angle along the walls it is bolted to. Its posts are their own pieces (`mezz_post`).
pub fn mezzanine(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let west = a.x < dims::AXIS;
    m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.06), b);
    // the open edges: the front (north) and the side facing into the shed
    let (e0, e1) = if west { (b.x - 0.12, b.x) } else { (a.x, a.x + 0.12) };
    m.cuboid(Paint::CraneYellow, Vec3::new(a.x, b.y - 0.12, a.z), Vec3::new(b.x, b.y, b.z - 0.06));
    m.cuboid(Paint::CraneYellow, Vec3::new(e0, a.y, a.z), Vec3::new(e1, b.y - 0.12, b.z - 0.06));
    // joists across, from the back wall to the front edge
    let n = ((b.x - a.x) / 1.1).round().max(2.0) as usize;
    for k in 1..n {
        let x = a.x + (b.x - a.x) * k as f32 / n as f32;
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.05, a.y, a.z + 0.06), Vec3::new(x + 0.05, b.y - 0.12, b.z - 0.06));
    }
    // the ledger angle along the back wall and the gable
    m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, a.z + 0.1), Vec3::new(b.x, a.y + 0.08, b.z - 0.06));
    let (g0, g1) = if west { (a.x, a.x + 0.08) } else { (b.x - 0.08, b.x) };
    m.cuboid(Paint::SteelDark, Vec3::new(g0, a.y, a.z + 0.1), Vec3::new(g1, b.y, b.z - 0.06));
    // the deck's plate seams
    let n = ((b.x - a.x) / 1.5).round().max(1.0) as usize;
    for k in 1..n {
        let x = a.x + (b.x - a.x) * k as f32 / n as f32;
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.01, a.y, b.z), Vec3::new(x + 0.01, b.y, b.z + 0.005));
    }
}

/// A steel post under the deck's front edge: safety yellow with hazard bands at its foot, a base plate and a cap.
pub fn mezz_post(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let c = (a + b) * 0.5;
    let r = ((b.x - a.x).min(b.y - a.y) / 2.0 - 0.03).max(0.04);
    let at = |z0: f32, z1: f32, r: f32| (Vec3::new(c.x - r, c.y - r, z0), Vec3::new(c.x + r, c.y + r, z1));
    let (lo, hi) = at(a.z, a.z + 0.02, r + 0.03);
    m.cuboid(Paint::SteelDark, lo, hi);
    let (lo, hi) = at(a.z + 0.02, b.z - 0.04, r);
    m.cuboid(Paint::CraneYellow, lo, hi);
    for k in 0..4 {
        let z = a.z + 0.1 + k as f32 * 0.22;
        if k % 2 == 0 {
            let (lo, hi) = at(z, z + 0.22, r + 0.004);
            m.cuboid(Paint::Hazard, lo, hi);
        }
    }
    let (lo, hi) = at(b.z - 0.04, b.z, r + 0.03);
    m.cuboid(Paint::SteelDark, lo, hi);
}

/// A rail in its thin box: posts, a top rail, a knee rail and a kick plate, all inside it.
pub fn rail(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let t = wid / 2.0;
    let n = (len / 1.2).ceil().max(1.0) as usize;
    for i in 0..=n {
        let s = (len * i as f32 / n as f32).clamp(0.04, len - 0.04);
        l.bar(m, Paint::CraneYellow, (s, t, a.z), (s, t, a.z + h - 0.04), wid * 0.8);
    }
    l.bar(m, Paint::CraneYellow, (0.0, t, a.z + h - 0.04), (len, t, a.z + h - 0.04), wid * 0.9);
    l.bar(m, Paint::CraneYellow, (0.0, t, a.z + h * 0.5), (len, t, a.z + h * 0.5), wid * 0.7);
    l.cuboid(m, Paint::CraneYellow, 0.0, 0.01, a.z, len, wid - 0.01, a.z + 0.15);
}

/// An open steel stair in its slab's box: two yellow channel stringers on the slope, grating treads with yellow
/// nosings and open risers between them, hand rails on both sides. Nothing fills in under it: the collision is a
/// sloped slab too, so there is head room under its top end.
pub fn stair(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Option<Vec3>) {
    let rise = rise.unwrap_or(Vec3::X);
    let along_x = rise.x.abs() > 0.5;
    let mut l = Local::flat(a, b, Some(along_x));
    // s runs from the low end up
    l.flip = (along_x && rise.x < 0.0) || (!along_x && rise.y < 0.0);
    let (run, wid, h) = (l.len, l.wid, b.z - a.z);
    let slope = |s: f32| a.z + h * s / run;
    // the stringers: channels just under the slope, from a foot plate on the floor to the deck's edge
    let sw = 0.08;
    for t in [sw / 2.0, wid - sw / 2.0] {
        for dz in [0.05, 0.13, 0.21, 0.29] {
            let s0 = ((dz + 0.04) * run / h).min(run);
            l.bar(m, Paint::CraneYellow, (s0, t, slope(s0) - dz), (run - 0.03, t, slope(run - 0.03) - dz), sw);
        }
        l.cuboid(m, Paint::SteelDark, 0.0, t - sw / 2.0, a.z, 0.4, t + sw / 2.0, a.z + 0.03);
    }
    // treads, their tops on the slope at their middle (a foot on the slab stands on them)
    let n = (h / 0.2).ceil().max(1.0) as usize;
    let tread = run / n as f32;
    for k in 0..n {
        let s0 = tread * k as f32 + 0.02;
        let s1 = tread * (k + 1) as f32 - 0.02;
        let tz = slope(tread * (k as f32 + 0.5)).max(a.z + 0.05);
        l.cuboid(m, Paint::Steel, s0, sw, tz - 0.04, s1, wid - sw, tz);
        l.cuboid(m, Paint::LineYellow, s0, sw, tz - 0.04, s0 + 0.05, wid - sw, tz + 0.005);
        // the grating's bars under the tread
        for q in [0.3, 0.7] {
            let tq = sw + (wid - 2.0 * sw) * q;
            l.cuboid(m, Paint::SteelDark, s0, tq - 0.015, tz - 0.08, s1, tq + 0.015, tz - 0.04);
        }
    }
    // hand rails on both sides: posts on the stringers, a top rail and a knee rail along the slope
    for t in [sw / 2.0, wid - sw / 2.0] {
        let posts = [0.2, run * 0.35, run * 0.68, run - 0.08];
        for s in posts {
            l.bar(m, Paint::CraneYellow, (s, t, slope(s)), (s, t, slope(s) + 1.0), 0.05);
        }
        l.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 1.0), (run - 0.08, t, slope(run - 0.08) + 1.0), 0.06);
        l.bar(m, Paint::CraneYellow, (0.2, t, slope(0.2) + 0.5), (run - 0.08, t, slope(run - 0.08) + 0.5), 0.04);
    }
}

/// Adds every part of `w` to `m`.
pub fn merge(m: &mut ArtMesh, w: ArtMesh) {
    for (paint, p) in w.parts {
        m.parts.entry(paint).or_default().append(&p);
    }
}

/// A pallet rack filled with goods, as solid as its collision box.
pub fn rack(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let bays = (len / 2.5).round().max(1.0) as usize;
    let bay = len / bays as f32;
    let levels = [0.0, 1.15, 2.28];
    let beam_h = 0.12;
    // uprights: a post pair and its bracing at every bay line
    for i in 0..=bays {
        let s = (bay * i as f32).clamp(0.0, len - 0.09);
        for t in [0.0, wid - 0.09] {
            l.cuboid(m, Paint::RackBlue, s, t, 0.0, s + 0.09, t + 0.09, h);
        }
        for k in 0..4 {
            let z0 = 0.2 + k as f32 * 0.8;
            l.bar(m, Paint::RackBlue, (s + 0.045, 0.09, z0), (s + 0.045, wid - 0.09, (z0 + 0.8).min(h - 0.1)), 0.04);
        }
        l.cuboid(m, Paint::RackBlue, s - 0.04, -0.02, 0.0, s + 0.13, wid + 0.02, 0.04);
    }
    // beams at every level along both faces, and the goods on them
    for (li, &z) in levels.iter().enumerate() {
        let zb = z + 0.12;
        for t in [0.0, wid - 0.07] {
            l.cuboid(m, Paint::RackOrange, 0.09, t, zb, len - 0.09, t + 0.07, zb + beam_h);
        }
        let next = levels.get(li + 1).copied().unwrap_or(h);
        for i in 0..bays {
            let s0 = bay * i as f32 + 0.15;
            let s1 = bay * (i + 1) as f32 - 0.15;
            let base = zb + beam_h;
            l.cuboid(m, Paint::Wood, s0, 0.06, base, s1, wid - 0.06, base + 0.13);
            let room = next - base - 0.13 - 0.06;
            let r = hash01(a.x + s0, a.y + z, 7);
            let gh = room * (0.78 + 0.2 * r);
            let gz = base + 0.13;
            if r < 0.45 {
                // cartons, two by two
                let sm = (s0 + s1) / 2.0;
                let tm = wid / 2.0;
                for (ss0, ss1) in [(s0 + 0.02, sm - 0.02), (sm + 0.02, s1 - 0.02)] {
                    for (tt0, tt1) in [(0.08, tm - 0.02), (tm + 0.02, wid - 0.08)] {
                        let hh = gh * (0.85 + 0.15 * hash01(ss0, tt0 + z, 5));
                        l.cuboid(m, Paint::Cardboard, ss0, tt0, gz, ss1, tt1, gz + hh);
                        l.cuboid(m, Paint::Wrap, ss0 + 0.1, tt0 - 0.005, gz + hh * 0.45, ss1 - 0.1, tt1 + 0.005, gz + hh * 0.55);
                    }
                }
            } else if r < 0.75 {
                l.cuboid(m, Paint::Wrap, s0 + 0.03, 0.07, gz, s1 - 0.03, wid - 0.07, gz + gh);
                for k in [0.3, 0.7] {
                    let s = s0 + (s1 - s0) * k;
                    l.cuboid(m, Paint::SteelDark, s - 0.03, 0.06, gz, s + 0.03, wid - 0.06, gz + gh + 0.01);
                }
            } else {
                // drums
                let n = ((s1 - s0) / 0.62).floor().max(1.0) as usize;
                for d in 0..n {
                    let s = s0 + (s1 - s0) * (d as f32 + 0.5) / n as f32;
                    for t in [wid * 0.3, wid * 0.7] {
                        let c = l.p(s, t, gz);
                        let paint = if (d + li) % 2 == 0 { Paint::Door } else { Paint::SignCoral };
                        m.prism(paint, c, c + Vec3::Z * gh.min(0.9), 0.27, 10);
                    }
                }
            }
        }
    }
    // the top beams
    for t in [0.0, wid - 0.07] {
        l.cuboid(m, Paint::RackOrange, 0.09, t, h - beam_h, len - 0.09, t + 0.07, h);
    }
}

/// Wooden crates filling the pile's box.
pub fn crates(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let n = (len / 2.0).round().max(1.0) as usize;
    for i in 0..n {
        let s0 = len * i as f32 / n as f32;
        let s1 = len * (i + 1) as f32 / n as f32;
        let top = if i == 1 { h } else { h * (0.75 + 0.2 * hash01(a.x + s0, a.y, 2)) };
        crate_box(m, &l, s0 + 0.03, 0.0, a.z, s1 - 0.03, wid, a.z + top);
    }
}

pub fn crate_box(m: &mut ArtMesh, l: &Local, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32) {
    let e = 0.09;
    l.cuboid(m, Paint::Wood, s0 + 0.03, t0 + 0.03, z0, s1 - 0.03, t1 - 0.03, z1 - 0.02);
    // battens along every edge and round the middle
    for (sa, sb) in [(s0, s0 + e), (s1 - e, s1)] {
        for (ta, tb) in [(t0, t0 + e), (t1 - e, t1)] {
            l.cuboid(m, Paint::WoodDark, sa, ta, z0, sb, tb, z1);
        }
    }
    for (za, zb) in [(z0, z0 + e), (z1 - e, z1), ((z0 + z1) / 2.0 - e / 2.0, (z0 + z1) / 2.0 + e / 2.0)] {
        for (ta, tb) in [(t0, t0 + e), (t1 - e, t1)] {
            l.cuboid(m, Paint::WoodDark, s0, ta, za, s1, tb, zb);
        }
        for (sa, sb) in [(s0, s0 + e), (s1 - e, s1)] {
            l.cuboid(m, Paint::WoodDark, sa, t0, za, sb, t1, zb);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the props

pub fn loading_ramp(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Option<Vec3>) {
    let rise = rise.unwrap_or(Vec3::Y);
    m.wedge(Paint::Steel, Vec3::new(a.x + 0.12, a.y, a.z), Vec3::new(b.x - 0.12, b.y, b.z - 0.02), rise);
    for (x0, x1) in [(a.x, a.x + 0.12), (b.x - 0.12, b.x)] {
        // yellow side skirts: the dark hazard paint read as a black hole on these big triangles
        m.wedge(Paint::CraneYellow, Vec3::new(x0, a.y, a.z), Vec3::new(x1, b.y, b.z), rise);
    }
    // grip bars across the slope, yellow edges along it
    let run = b.y - a.y;
    let h = b.z - a.z;
    let slope_z = |y: f32| a.z + h * ((y - a.y) / run).clamp(0.0, 1.0);
    let mut y = a.y + 0.4;
    while y < b.y - 0.2 {
        let z = slope_z(y) - 0.02;
        m.cuboid(Paint::SteelDark, Vec3::new(a.x + 0.2, y - 0.03, z), Vec3::new(b.x - 0.2, y + 0.03, z + 0.035));
        y += 0.45;
    }
    for x in [a.x + 0.12, b.x - 0.27] {
        m.bar(Paint::LineYellow, Vec3::new(x + 0.075, a.y + 0.05, a.z + 0.02), Vec3::new(x + 0.075, b.y - 0.1, b.z - 0.08), 0.12);
    }
    // the lip plate at the top
    m.cuboid(Paint::SteelDark, Vec3::new(a.x + 0.12, b.y - 0.35, b.z - 0.03), Vec3::new(b.x - 0.12, b.y, b.z));
}

/// The forklift: forks toward the middle of the map.
/// A counterbalance forklift in its box, facing the box it carries its load in (`fork_load`): the rounded
/// counterweight at the back, the body with the engine hood under the seat, a foot well and the cowl with its
/// steering wheel and levers, an overhead guard on four posts, and the mast with its lift cylinder, chains, carriage,
/// load backrest and the forks' shanks (their blades run on in the load's box).
pub fn forklift(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let mut l = Local::flat(a, b, Some(true));
    l.flip = a.x > dims::AXIS;
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let (w0, w1) = (0.24, wid - 0.24);
    let body = Paint::ForkliftBody;
    // the wheels: small steer wheels at the back, the big drive wheels under the mast, each with its hub
    for (s, r) in [(0.6, 0.27), (1.78, 0.33)] {
        for (t0, t1) in [(0.02, w0), (w1, wid - 0.02)] {
            l.drum(m, Paint::Rubber, s, r, t0, t1, r, 12);
            let (h0, h1) = if t0 < c { (t0 - 0.005, t0 + 0.02) } else { (t1 - 0.02, t1 + 0.005) };
            l.drum(m, Paint::Steel, s, r, h0, h1, r * 0.55, 8);
            l.drum(m, Paint::SteelDark, s, r, h0 - 0.005, h1 + 0.005, r * 0.18, 6);
        }
    }
    // fenders over the drive wheels
    for (t0, t1) in [(0.02, w0 + 0.02), (w1 - 0.02, wid - 0.02)] {
        l.cuboid(m, Paint::SteelDark, 1.42, t0, 0.72, 2.12, t1, 0.77);
    }
    // the counterweight: rounded at the back between the steer wheels, its shoulders over them as wide as the
    // truck, a hazard band across its tail and the tail lamps in it
    l.drum(m, Paint::SteelDark, 0.44, 0.74, w0 + 0.02, w1 - 0.02, 0.42, 12);
    l.cuboid(m, Paint::SteelDark, 0.44, w0 + 0.02, 0.32, 0.75, w1 - 0.02, 0.62);
    l.cuboid(m, Paint::SteelDark, 0.12, 0.04, 0.62, 0.75, wid - 0.04, 1.16);
    for k in 0..5 {
        let t0 = 0.3 + (wid - 0.6) * k as f32 / 5.0;
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        l.cuboid(m, paint, 0.09, t0, 0.98, 0.12, t0 + (wid - 0.6) / 5.0, 1.1);
    }
    for t in [0.08, wid - 0.2] {
        l.cuboid(m, Paint::SignCoral, 0.09, t, 0.96, 0.12, t + 0.12, 1.1);
    }
    // the body, the foot well and the cowl in front of the driver
    l.cuboid(m, body, 0.7, w0, 0.24, 1.25, w1, 0.98);
    l.cuboid(m, body, 1.25, w0, 0.24, 1.72, w1, 0.5);
    l.cuboid(m, Paint::Rubber, 1.25, w0 + 0.05, 0.5, 1.72, w1 - 0.05, 0.52);
    l.cuboid(m, body, 1.72, w0, 0.24, 2.0, w1, 1.22);
    l.cuboid(m, Paint::SteelDark, 1.72, w0 + 0.1, 1.22, 1.95, w1 - 0.1, 1.25);
    // side steps into the well
    for (t0, t1) in [(w0 - 0.06, w0), (w1, w1 + 0.06)] {
        l.cuboid(m, Paint::SteelDark, 1.3, t0, 0.36, 1.68, t1, 0.4);
    }
    // the engine hood and the seat on it, the backrest, a hip restraint on each side
    l.cuboid(m, body, 0.72, w0 + 0.06, 0.98, 1.24, w1 - 0.06, 1.06);
    l.cuboid(m, Paint::Rubber, 0.78, c - 0.27, 1.06, 1.2, c + 0.27, 1.16);
    l.cuboid(m, Paint::Rubber, 0.76, c - 0.27, 1.16, 0.86, c + 0.27, 1.58);
    for t in [c - 0.3, c + 0.3] {
        l.bar(m, Paint::SteelDark, (0.86, t, 1.16), (1.05, t, 1.3), 0.04);
    }
    // the steering column and wheel, a spinner knob; the hydraulic levers by the right hand
    let (col0, col1) = ((1.82, c, 1.22), (1.62, c, 1.5));
    l.bar(m, Paint::SteelDark, col0, col1, 0.07);
    let axis = (l.p(col1.0, col1.1, col1.2) - l.p(col0.0, col0.1, col0.2)).normalize();
    let hub = l.p(col1.0, col1.1, col1.2);
    m.prism(Paint::Rubber, hub, hub + axis * 0.035, 0.19, 14);
    m.prism(Paint::SteelDark, hub + axis * 0.035, hub + axis * 0.08, 0.025, 6);
    for (k, t) in [c + 0.32, c + 0.38, c + 0.44].into_iter().enumerate() {
        let top = 1.5 - 0.03 * k as f32;
        l.bar(m, Paint::SteelDark, (1.9, t, 1.22), (1.78, t, top), 0.025);
        l.cuboid(m, Paint::Rubber, 1.76, t - 0.02, top, 1.8, t + 0.02, top + 0.06);
    }
    // the overhead guard: upright posts behind the seat, raked posts from the cowl, a frame of slats on top
    let gz = 1.98;
    for t in [w0 + 0.04, w1 - 0.04] {
        l.bar(m, Paint::SteelDark, (0.62, t, 1.0), (0.62, t, gz), 0.07);
        l.bar(m, Paint::SteelDark, (1.96, t, 1.0), (1.8, t, gz), 0.07);
        l.bar(m, Paint::SteelDark, (0.58, t, gz + 0.03), (1.84, t, gz + 0.03), 0.06);
    }
    for s in [0.62, 1.8] {
        l.bar(m, Paint::SteelDark, (s, w0 + 0.01, gz + 0.03), (s, w1 - 0.01, gz + 0.03), 0.06);
    }
    for k in 1..6 {
        let s = 0.62 + (1.8 - 0.62) * k as f32 / 6.0;
        l.cuboid(m, Paint::SteelDark, s - 0.02, w0 + 0.04, gz + 0.02, s + 0.02, w1 - 0.04, gz + 0.05);
    }
    // a work lamp on each front post, a beacon on the guard
    for t in [w0 + 0.04, w1 - 0.04] {
        l.cuboid(m, Paint::SteelDark, 1.86, t - 0.06, 1.8, 1.9, t + 0.06, 1.9);
        l.cuboid(m, Paint::Lamp, 1.9, t - 0.05, 1.81, 1.92, t + 0.05, 1.89);
    }
    m.prism(Paint::SteelDark, l.p(0.7, c, gz + 0.06), l.p(0.7, c, gz + 0.075), 0.06, 8);
    m.prism(Paint::RackOrange, l.p(0.7, c, gz + 0.075), l.p(0.7, c, b.z + 0.01), 0.045, 8);
    // the mast: two outer channels, the inner ones inside them, ties, tilt rams to the body
    let (m0, m1) = (len - 0.4, len - 0.26);
    for (t0, t1) in [(c - 0.48, c - 0.36), (c + 0.36, c + 0.48)] {
        l.cuboid(m, Paint::SteelDark, m0, t0, 0.12, m1, t1, b.z - 0.04);
        let (i0, i1) = if t0 < c { (t1, t1 + 0.07) } else { (t0 - 0.07, t0) };
        l.cuboid(m, Paint::Steel, m0 + 0.03, i0, 0.2, m1, i1, b.z - 0.12);
        l.bar(m, Paint::Steel, (2.0, (t0 + t1) / 2.0, 0.82), (m0, (t0 + t1) / 2.0, 1.0), 0.07);
    }
    for z in [0.5, b.z - 0.14] {
        l.cuboid(m, Paint::SteelDark, m0, c - 0.36, z, m0 + 0.06, c + 0.36, z + 0.1);
    }
    // the lift cylinder in the middle, its chains over the sheave to the carriage
    m.prism(Paint::Steel, l.p(m0 + 0.07, c, 0.14), l.p(m0 + 0.07, c, 1.5), 0.055, 8);
    m.prism(Paint::SteelDark, l.p(m0 + 0.07, c, 1.5), l.p(m0 + 0.07, c, 1.9), 0.035, 8);
    for t in [c - 0.16, c + 0.16] {
        l.bar(m, Paint::Rubber, (m1 - 0.02, t, 0.62), (m1 - 0.02, t, 1.9), 0.025);
    }
    l.cuboid(m, Paint::SteelDark, m1 - 0.06, c - 0.22, 1.88, m1, c + 0.22, 1.95);
    // the carriage and the load backrest, the forks' shanks on it, their blades setting off into the load box
    l.cuboid(m, body, m1, c - 0.58, 0.3, m1 + 0.08, c + 0.58, 0.62);
    for k in 0..7 {
        let t = c - 0.55 + 1.1 * k as f32 / 6.0;
        l.cuboid(m, Paint::SteelDark, m1 + 0.02, t - 0.02, 0.62, m1 + 0.06, t + 0.02, 1.25);
    }
    l.cuboid(m, Paint::SteelDark, m1 + 0.02, c - 0.58, 1.22, m1 + 0.07, c + 0.58, 1.27);
    for t in FORK_TS {
        let t = c + t;
        l.cuboid(m, Paint::SteelDark, m1 + 0.08, t - 0.06, FORK_Z.0, len, t + 0.06, 0.7);
    }
}

/// Where the forks are across a forklift (from its middle) and their blades' height.
const FORK_TS: [f32; 2] = [-0.32, 0.32];
const FORK_Z: (f32, f32) = (0.2, 0.26);

/// The forks' blades in front of a forklift and the pallet load on them: a pallet of stretch-wrapped cartons.
pub fn fork_load(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let mut l = Local::flat(a, b, Some(true));
    l.flip = a.x > dims::AXIS;
    let (len, wid, top) = (l.len, l.wid, b.z);
    let c = wid / 2.0;
    for t in FORK_TS {
        let t = c + t;
        l.cuboid(m, Paint::SteelDark, 0.0, t - 0.06, FORK_Z.0, len - 0.12, t + 0.06, FORK_Z.1);
        // the tip tapers
        let mut w = ArtMesh::default();
        let rise = -l.s_dir();
        w.wedge(Paint::SteelDark, l.p(len - 0.12, t - 0.06, FORK_Z.0), l.p(len - 0.02, t + 0.06, FORK_Z.1), rise);
        merge(m, w);
    }
    // the pallet: blocks and stringers, deck boards across
    let (p0, p1) = (0.04, len - 0.06);
    let (q0, q1) = (0.08, wid - 0.08);
    let z = FORK_Z.1;
    for t in [q0, c - 0.06, q1 - 0.12] {
        l.cuboid(m, Paint::WoodDark, p0, t, z, p1, t + 0.12, z + 0.1);
    }
    for k in 0..6 {
        let s = p0 + (p1 - p0 - 0.12) * k as f32 / 5.0;
        l.cuboid(m, Paint::Wood, s, q0, z + 0.1, s + 0.12, q1, z + 0.14);
    }
    // the load: two layers of cartons under stretch wrap, a strap round it
    let gz = z + 0.14;
    let (sm, tm) = ((p0 + p1) / 2.0, c);
    for (s0, s1) in [(p0 + 0.03, sm - 0.01), (sm + 0.01, p1 - 0.03)] {
        for (t0, t1) in [(q0 + 0.03, tm - 0.01), (tm + 0.01, q1 - 0.03)] {
            let mid = (gz + top) / 2.0;
            for (z0, z1) in [(gz, mid - 0.01), (mid + 0.01, top - 0.02)] {
                l.cuboid(m, Paint::Cardboard, s0, t0, z0, s1, t1, z1);
            }
        }
    }
    l.cuboid(m, Paint::Wrap, p0 + 0.01, q0 + 0.01, gz + 0.1, p1 - 0.01, q1 - 0.01, top - 0.1);
    l.cuboid(m, Paint::SignTeal, sm - 0.04, q0 + 0.005, gz, sm + 0.04, q1 - 0.005, top);
    l.cuboid(m, Paint::SignTeal, sm - 0.04, q0 + 0.01, top - 0.02, sm + 0.04, q1 - 0.01, top);
}

/// A jersey barrier: the profile run along its length, in two cast sections.
pub fn barrier(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::of(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let half = wid / 2.0;
    let k = h / 0.9;
    let profile = [
        (-half, 0.0),
        (half, 0.0),
        (half, 0.08 * k),
        (half * 0.42, 0.3 * k),
        (half * 0.3, h),
        (-half * 0.3, h),
        (-half * 0.42, 0.3 * k),
        (-half, 0.08 * k),
    ];
    let sections = (len / 2.0).round().max(1.0) as usize;
    let (c, s_base) = if l.along_x { (a.y + half, a.x) } else { (a.x + half, a.y) };
    for i in 0..sections {
        let s0 = s_base + len * i as f32 / sections as f32 + 0.02;
        let s1 = s_base + len * (i + 1) as f32 / sections as f32 - 0.02;
        let mut w = ArtMesh::default();
        w.extrude(Paint::Concrete, &profile, l.along_x, c, s0, s1);
        // move it up to the box's floor
        for p in w.parts.values_mut() {
            for v in &mut p.positions {
                v[1] += a.z;
            }
        }
        merge(m, w);
        // a reflector strip near the top, red and white
        let mid = (s0 + s1) / 2.0;
        for (j, (p0, p1)) in [(s0 + 0.2, mid), (mid, s1 - 0.2)].into_iter().enumerate() {
            let paint = if (i + j) % 2 == 0 { Paint::SignCoral } else { Paint::LineWhite };
            let (t0, t1) = (-half * 0.36, half * 0.36);
            let z0 = a.z + h - 0.2;
            if l.along_x {
                m.cuboid(paint, Vec3::new(p0, c + t0, z0), Vec3::new(p1, c + t1, z0 + 0.08));
            } else {
                m.cuboid(paint, Vec3::new(c + t0, p0, z0), Vec3::new(c + t1, p1, z0 + 0.08));
            }
        }
    }
}

/// Goods on a pallet: cartons or a wrapped load, as tall as the box.
pub fn pallets(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let z = a.z;
    // the pallet: three runners and the deck boards
    for t in [0.0, wid / 2.0 - 0.06, wid - 0.12] {
        l.cuboid(m, Paint::WoodDark, 0.0, t, z, len, t + 0.12, z + 0.09);
    }
    let boards = 7;
    for i in 0..boards {
        let s = len * i as f32 / (boards - 1) as f32;
        let s0 = (s - 0.07).max(0.0);
        let s1 = (s + 0.07).min(len);
        l.cuboid(m, Paint::Wood, s0, 0.0, z + 0.09, s1, wid, z + 0.14);
    }
    l.cuboid(m, Paint::Wood, 0.0, 0.0, z + 0.14, len, wid, z + 0.15);
    let gz = z + 0.15;
    let gh = h - 0.15;
    if hash01(a.x, a.y, 21) < 0.5 {
        let (sm, tm) = (len / 2.0, wid / 2.0);
        for (s0, s1) in [(0.04, sm - 0.02), (sm + 0.02, len - 0.04)] {
            for (t0, t1) in [(0.04, tm - 0.02), (tm + 0.02, wid - 0.04)] {
                for (z0, z1) in [(gz, gz + gh / 2.0 - 0.01), (gz + gh / 2.0 + 0.01, gz + gh)] {
                    l.cuboid(m, Paint::Cardboard, s0, t0, z0, s1, t1, z1);
                    l.cuboid(m, Paint::Wrap, s0 + 0.2, t0 - 0.005, z1 - 0.06, s1 - 0.2, t1 + 0.005, z1 - 0.02);
                }
            }
        }
    } else {
        l.cuboid(m, Paint::Wrap, 0.05, 0.05, gz, len - 0.05, wid - 0.05, gz + gh);
        for k in [0.25, 0.75] {
            let s = len * k;
            l.cuboid(m, Paint::SignTeal, s - 0.04, 0.04, gz, s + 0.04, wid - 0.04, gz + gh + 0.005);
        }
        l.cuboid(m, Paint::SignTeal, 0.04, wid / 2.0 - 0.04, gz + gh, len - 0.04, wid / 2.0 + 0.04, gz + gh + 0.005);
    }
}

// ---------------------------------------------------------------------------------------------- paint on the ground

/// A crane rail along x from `x0` to `x1` at `y`, set in the ground: a darker strip of concrete under it, the base
/// plate, the web and the head, and a clip each side every `clip` metres. It stands 7 cm proud (players walk over
/// it: it has no collision).
pub fn crane_rail(m: &mut ArtMesh, x0: f32, x1: f32, y: f32, clip: f32) {
    m.mark(Paint::Joint, x0 - 0.1, y - 0.24, x1 + 0.1, y + 0.24, 0.0);
    m.cuboid(Paint::SteelDark, Vec3::new(x0, y - 0.13, 0.0), Vec3::new(x1, y + 0.13, 0.016));
    m.cuboid(Paint::Rail, Vec3::new(x0, y - 0.022, 0.016), Vec3::new(x1, y + 0.022, 0.045));
    m.cuboid(Paint::Steel, Vec3::new(x0, y - 0.04, 0.045), Vec3::new(x1, y + 0.04, 0.07));
    let n = ((x1 - x0) / clip).floor() as usize;
    for i in 0..=n {
        let x = (x0 + 0.1 + i as f32 * clip).min(x1 - 0.1);
        for side in [-1.0, 1.0] {
            let (t0, t1) = (y + side * 0.03, y + side * 0.115);
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.05, t0.min(t1), 0.016), Vec3::new(x + 0.05, t0.max(t1), 0.038));
        }
    }
}

/// The y of the crane's two rails: under the middle of its legs.
pub fn crane_rail_ys() -> [f32; 2] {
    let (y0, y1) = dims::CRANE_Y;
    let half = 0.6;
    [y0 + half, y1 - half]
}

/// Where a crane rail at `y` runs: from the spawn zones' inner edge to the other's, less every stretch where a piece
/// stands on the ground across it (containers, props), with a little clearance.
pub fn crane_rail_runs(art: &HarbourArt, y: f32) -> Vec<(f32, f32)> {
    let (sx0, _, sx1, _) = dims::SITE;
    let mut runs = vec![(sx0 + 12.5, sx1 - 12.5)];
    for p in &art.pieces {
        // the crane's own legs stand on the rails
        if matches!(p.role, Role::Ground | Role::CraneLeg) {
            continue;
        }
        let (a, b) = design_box(p.min, p.max);
        if a.z > 0.3 || b.y < y - 0.3 || a.y > y + 0.3 {
            continue;
        }
        let (c0, c1) = (a.x - 0.4, b.x + 0.4);
        runs = runs
            .into_iter()
            .flat_map(|(r0, r1)| {
                if c1 <= r0 || c0 >= r1 {
                    vec![(r0, r1)]
                } else {
                    [(r0, c0), (c1, r1)].into_iter().filter(|(u, v)| v - u > 0.5).collect()
                }
            })
            .collect();
    }
    runs
}

fn markings(art: &HarbourArt, m: &mut ArtMesh) {
    let (sx0, _, sx1, _) = dims::SITE;
    let edge = dims::QUAY_EDGE;
    let axis = dims::AXIS;
    // bays round every container stack standing on the yard
    for p in &art.pieces {
        if let Role::Containers { .. } = p.role {
            let (a, b) = design_box(p.min, p.max);
            if a.z < 0.1 {
                m.outline(Paint::LineWhite, a.x - 0.35, a.y - 0.35, b.x + 0.35, b.y + 0.35, 0.1, 0.0);
            }
        }
    }
    // the quay edge's yellow line and the apron's dashed border
    m.mark(Paint::LineYellow, sx0, edge - 0.45, sx1, edge - 0.15, 0.0);
    let mut x = 12.0;
    while x < sx1 - 12.0 {
        m.mark(Paint::LineYellow, x, 49.85, x + 2.0, 50.05, 0.0);
        x += 3.0;
    }
    // apron slab joints
    let mut x = sx0 + 7.5;
    while x < sx1 {
        m.mark(Paint::Joint, x - 0.025, 50.1, x + 0.025, edge - 0.5, 0.0);
        x += 7.5;
    }
    m.mark(Paint::Joint, sx0, 55.975, sx1, 56.025, 0.0);
    // the crane's rails: under its legs, east-west (the way it travels), broken where something stands on them
    for y in crane_rail_ys() {
        for (x0, x1) in crane_rail_runs(art, y) {
            crane_rail(m, x0, x1, y, 0.75);
        }
    }
    // the bays the crane sets its boxes down in
    for (k, &x) in crane::STOPS.iter().enumerate() {
        for y in crane::SPOTS[k] {
            let (hl, hw) = (dims::TWENTY / 2.0 + 0.35, dims::BOX_W / 2.0 + 0.35);
            m.outline(Paint::LineWhite, x - hl, y - hw, x + hl, y + hw, 0.1, 0.0);
        }
    }
    // crossings in front of the shed's yard doors
    let (_, _, _, shed_y1) = dims::SHED;
    for (d0, d1) in [(36.0, 39.0), (axis - 1.5, axis + 1.5), (2.0 * axis - 39.0, 2.0 * axis - 36.0)] {
        let mut x = d0 - 0.6;
        while x < d1 + 0.5 {
            m.mark(Paint::LineWhite, x, shed_y1 + 0.4, x + 0.4, shed_y1 + 2.6, 0.0);
            x += 0.8;
        }
    }
    // the spawn zones: a thick border in the team's colour, a white line inside it, and hatching along the side
    // that faces the yard
    for (x0, x1, paint, yard_east) in
        [(1.0, 11.0, Paint::SpawnA, true), (2.0 * axis - 11.0, 2.0 * axis - 1.0, Paint::SpawnB, false)]
    {
        m.outline(paint, x0, 20.0, x1, 50.0, 0.35, 0.0);
        m.outline(Paint::LineWhite, x0 + 0.55, 20.55, x1 - 0.55, 49.45, 0.1, 0.0);
        let (h0, h1) = if yard_east { (x1 - 1.6, x1 - 0.35) } else { (x0 + 0.35, x0 + 1.6) };
        let mut y = 20.6;
        while y < 49.0 {
            let z = super::mesh::mark_lift(paint);
            let lean = if yard_east { 1.0 } else { -1.0 };
            let (ya, yb) = (y, y + 0.45);
            let (xa, xb) = (h0, h1);
            let shift = (xb - xa) * 0.8 * lean;
            let (sa, sb) = if lean > 0.0 { (0.0, shift) } else { (-shift, 0.0) };
            m.poly(
                paint,
                &[Vec3::new(xa, ya + sa, z), Vec3::new(xb, ya + sb, z), Vec3::new(xb, yb + sb, z), Vec3::new(xa, yb + sa, z)],
                Vec3::Z,
            );
            y += 1.1;
        }
    }
    // repairs in the asphalt
    for i in 0..26u32 {
        let x = 13.0 + hash01(i as f32, 1.0, 81) * 79.0;
        let y = 18.5 + hash01(i as f32, 2.0, 82) * 30.0;
        let (w, h) = (1.2 + hash01(i as f32, 3.0, 83) * 3.5, 0.8 + hash01(i as f32, 4.0, 84) * 2.5);
        m.mark(Paint::AsphaltPatch, x, y, x + w, y + h, -0.004);
    }
    // drains along the yard
    for x in [20.0, 34.0, axis, 2.0 * axis - 34.0, 2.0 * axis - 20.0] {
        for y in [20.5, 48.5] {
            m.mark(Paint::Joint, x - 0.45, y - 0.25, x + 0.45, y + 0.25, 0.0);
        }
    }
    // inside the shed: walkway lines and hazard stripes inside the roller doors
    let (shx0, shy0, shx1, shy1) = dims::SHED;
    for y in [shy0 + 2.6, shy1 - 2.6] {
        m.mark(Paint::LineYellow, shx0 + 5.5, y - 0.06, shx1 - 5.5, y + 0.06, 0.0);
    }
    for (x0, x1) in [(shx0 + 0.2, shx0 + 0.8), (shx1 - 0.8, shx1 - 0.2)] {
        let mut y = 7.0;
        let mut k = 0;
        while y < 14.0 - 1e-3 {
            let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
            m.mark(paint, x0, y, x1, (y + 0.5).min(14.0), 0.0);
            y += 0.5;
            k += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::maps::harbour_yard::harbour_yard_art;

    /// How far a role's art may stand out of its collision box (thin trim only).
    fn slack(role: Role) -> f32 {
        match role {
            Role::CraneLeg => 3.5,
            Role::CraneBeam => 0.05,
            Role::CraneTrolley => 1.0,
            Role::CraneCab => 0.25,
            Role::ShedWall | Role::GatehouseWall => 0.06,
            Role::ShedRoof => 0.3,
            Role::GatehouseRoof => 0.06,
            Role::Mezzanine => 0.3,
            Role::Stair => 0.02,
            Role::Rack => 0.06,
            Role::Barrier => 0.01,
            Role::Pallets => 0.01,
            Role::Forklift | Role::ForkLoad | Role::MezzPost => 0.02,
            Role::Crates => 0.01,
            Role::LoadingRamp => 0.01,
            Role::Bollard => 0.01,
            Role::Containers { .. } => 0.01,
            Role::QuayWall => 1.2,
            _ => 0.02,
        }
    }

    #[test]
    fn every_piece_stays_in_its_box() {
        let (_, art) = harbour_yard_art();
        let mut out = Vec::new();
        for p in &art.pieces {
            let mut m = ArtMesh::default();
            piece(&mut m, p);
            let Some((lo, hi)) = m.bounds() else {
                assert_eq!(p.role, Role::Water, "{p:?} draws nothing");
                continue;
            };
            let (a, b) = design_box(p.min, p.max);
            let s = slack(p.role);
            // the solid parts may only rise above their box by trim (rails, seams, fascia)
            let above = match p.role {
                Role::CraneBeam => 1.2,
                Role::MezzRail | Role::GatehouseRoof => 0.06,
                Role::ShedRoof => 0.13,
                Role::Stair => 1.05,
                // the ladders' grab hoops, inside the quay edge's clip
                Role::QuayWall => 0.95,
                _ => 0.02,
            };
            if !(lo.x >= a.x - s && lo.y >= a.y - s && hi.x <= b.x + s && hi.y <= b.y + s) {
                out.push(format!("{:?} {lo}..{hi} out of {a}..{b} across", p.role));
            }
            let below = match p.role {
                Role::ShedRoof => 7.5,
                _ => 3.5,
            };
            if !(hi.z <= b.z + above && lo.z >= a.z - below) {
                out.push(format!("{:?} {lo}..{hi} out of {a}..{b} in height", p.role));
            }
        }
        out.dedup();
        assert!(out.is_empty(), "{}", out.join("
"));
    }

    #[test]
    fn the_containers_are_one_per_level_and_coloured() {
        let (_, art) = harbour_yard_art();
        let tower = art
            .pieces
            .iter()
            .find(|p| matches!(p.role, Role::Containers { .. }) && design_box(p.min, p.max).1.z > 7.0)
            .expect("the three-high tower");
        let mut m = ArtMesh::default();
        piece(&mut m, tower);
        let boxes = m.parts.keys().filter(|k| matches!(k, Paint::Box(_))).count();
        assert!(boxes >= 1);
        let (lo, hi) = m.bounds().unwrap();
        assert!((hi.z - 3.0 * dims::BOX_H).abs() < 0.01 && lo.z.abs() < 0.01, "{lo} {hi}");
    }

    #[test]
    fn the_whole_site_builds_within_budget() {
        let (_, art) = harbour_yard_art();
        let mut m = ArtMesh::default();
        build(&art, &mut m);
        let tris = m.triangles();
        assert!(tris > 20_000 && tris < 400_000, "{tris} triangles");
        assert!(m.parts.len() > 30, "a full palette: {}", m.parts.len());
        let (lo, hi) = m.bounds().unwrap();
        let (x0, y0, x1, y1) = dims::SITE;
        assert!(lo.x > x0 - 1.0 && hi.x < x1 + 1.0 && lo.y > y0 - 1.0 && hi.y < y1 + 1.0, "{lo} {hi}");
    }

    #[test]
    fn openings_get_frames() {
        let (_, art) = harbour_yard_art();
        for o in &art.openings {
            let mut m = ArtMesh::default();
            opening(&mut m, o);
            assert!(m.triangles() >= 36, "{o:?}");
        }
    }
}
