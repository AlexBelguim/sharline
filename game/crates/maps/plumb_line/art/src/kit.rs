//! SKYFOOT's site kit: every tagged collision brush modelled in its own box (so what you see is what you stand on
//! and shoot at), the openings' frames and glass, the octagons (winch drums, cooling stacks, the Lamp House) and the
//! paint on the ground. Thin trim (rails' bars, frames, treads, strata) may stand a few centimetres proud.
//!
//! The palette is MAP.md 14's: the map's own paints (ochre earth, Line blue, signal orange, the Rim's strata,
//! Spindle's soft walls) and the shared ones.

use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, design_box, hash01, to_bevy, to_design};
use crate::harbour::{Paint, PaintDef};
use bevy::math::Vec3;
use vetf_map_plumb_line::layout::{
    ArtOpening, CRADLE, FENCE_HALF, GATE_W, OctaKind, Octagon, OpeningKind, PLATFORM_Z, POD_H, POD_W, Piece, PlumbArt,
    Role, Style, Thing,
};
use vetf_sim::build_mode::blockout::BlockoutPiece;
use vetf_sim::movement::collision::Look;

// ---------------------------------------------------------------------------------------------- the palette

/// The plateau's ochre earth (MAP.md `#C99A5B`).
pub const EARTH: Paint = Paint::Ochre;
/// The lower terrace's gravel ground (the wall paint `Plinth`'s grey, as its own paint: ground takes a gravel
/// pattern, a wall's plinth takes strokes).
pub const GRAVEL: Paint = Paint::Own(&PaintDef { name: "skyfoot.gravel", srgb: [150, 148, 142], ..PaintDef::BASE });
/// Authority concrete, warm white.
pub const AUTHORITY: Paint = Paint::Render;
/// Signal orange and Line blue.
/// (The map's own: the shared signal orange's colour on layer 1, so the orange trim lies on what it marks.)
pub const SIGNAL: Paint =
    Paint::Own(&PaintDef { name: "skyfoot.signal", srgb: [240, 138, 36], layer: 1, ..PaintDef::BASE });
pub const LINE_BLUE: Paint = Paint::LineBlue;
/// The ribbon's silver white.
pub const RIBBON: Paint = Paint::Wrap;

/// A style's wall paint.
pub fn wall_paint(s: Style) -> Paint {
    match s {
        Style::Anchor | Style::Booth | Style::Office => AUTHORITY,
        Style::Hall => Paint::RollerDoor,
        Style::Tower => AUTHORITY,
        Style::Visitor => Paint::HouseCream,
        Style::Bridge => Paint::Steel,
        Style::Spindle(c) => super::town::SPINDLE[c as usize % 4],
        Style::Hangar => Paint::StsBlue,
        Style::Turbine => Paint::Concrete,
        Style::Camp => Paint::Cladding,
    }
}

fn look_paint(l: Look) -> Paint {
    match l {
        Look::Concrete => Paint::Concrete,
        Look::Metal => Paint::Steel,
        Look::Floor => Paint::ShedFloor,
        Look::Roof => Paint::Roof,
        Look::Glass => Paint::GlassClear,
        Look::Accent => SIGNAL,
        Look::Wall => AUTHORITY,
        Look::Rock => Paint::Rock,
        Look::Prop => Paint::Steel,
        _ => Paint::Concrete,
    }
}

// ---------------------------------------------------------------------------------------------- the whole site

/// Every piece, opening and octagon of the site into `m`, and the ground's paint.
pub fn build(art: &PlumbArt, m: &mut ArtMesh) {
    for p in &art.pieces {
        piece(m, p);
    }
    for o in &art.openings {
        opening(m, o);
    }
    for o in &art.octagons {
        octagon(m, o);
    }
    markings(m);
}

/// One piece's art, in its box.
pub fn piece(m: &mut ArtMesh, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    match p.role {
        Role::Ground | Role::Lower => {
            let paint = match p.look {
                Look::Concrete => Paint::Apron,
                Look::Asphalt => Paint::Asphalt,
                Look::Paving => Paint::QuayCap,
                Look::Gravel => GRAVEL,
                _ => EARTH,
            };
            top(m, paint, a, b);
        }
        Role::RimWall => rim_wall(m, a, b),
        // the water material draws the reservoir's surface
        Role::Water => top(m, Paint::Water, a, b),
        Role::Bank => {
            m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.2));
            m.cuboid(Paint::QuayCap, Vec3::new(a.x, a.y, b.z - 0.2), b);
        }
        Role::Wall(s) => wall(m, a, b, wall_paint(s)),
        Role::Parapet(s) => wall(m, a, b, wall_paint(s)),
        Role::Slab(_) => m.cuboid(look_paint(p.look), a, b),
        Role::Block(s) => block(m, a, b, s),
        Role::Ramp => {
            let rise = p.ramp.map(to_design).unwrap_or(Vec3::X);
            m.wedge(look_paint(p.look), a, b, rise);
            if p.look == Look::Metal {
                treads(m, a, b, rise, 0.0);
            }
        }
        Role::Stair => stair(m, a, b, p.ramp.map(to_design).unwrap_or(Vec3::Y)),
        Role::Rail => rail(m, a, b),
        Role::Post => m.cuboid(look_paint(p.look), a, b),
        Role::Retaining => m.cuboid(Paint::Concrete, a, b),
        Role::Screen => screen(m, a, b),
        // the octagon draws itself
        Role::InOctagon => {}
        Role::Thing(t) => thing(m, t, a, b),
        Role::CollarLeg => collar_leg(m, a, b),
        Role::Gallery => {
            m.cuboid(Paint::Deck, a, Vec3::new(b.x, b.y, b.z - 0.05));
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.05), b);
        }
        // the fallen ribbon draws the whole band, the chute with it (`ribbon.rs`)
        Role::Ribbon | Role::Cliff | Role::TrackBed => {}
    }
}

/// A flat top face (the ground's slabs show only their top).
fn top(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3) {
    let z = b.z;
    m.poly(
        paint,
        &[Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)],
        Vec3::Z,
    );
}

/// The Rim: banded rock (terracotta, sand and cream strata) with an ochre lip.
fn rim_wall(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    m.cuboid(Paint::StrataSand, a, Vec3::new(b.x, b.y, b.z - 0.4));
    m.cuboid(EARTH, Vec3::new(a.x, a.y, b.z - 0.4), b);
    // the strata, proud of both long faces (sunk as far into the rock, so their backs share no plane with what
    // stands against the face: the rim ramps)
    let bands =
        [(Paint::StrataRed, 0.12), (Paint::OchreShade, 0.36), (Paint::StrataCream, 0.62), (Paint::StrataRed, 0.82)];
    let h = b.z - a.z;
    // (and a centimetre short of the rock's ends, which other rock may abut)
    let (d, e) = (0.04, 0.01);
    for (paint, k) in bands {
        let (z0, z1) = (a.z + h * k, a.z + h * k + 0.9);
        if along_x {
            m.cuboid(paint, Vec3::new(a.x + e, a.y - d, z0), Vec3::new(b.x - e, a.y + d, z1));
            m.cuboid(paint, Vec3::new(a.x + e, b.y - d, z0), Vec3::new(b.x - e, b.y + d, z1));
        } else {
            m.cuboid(paint, Vec3::new(a.x - d, a.y + e, z0), Vec3::new(a.x + d, b.y - e, z1));
            m.cuboid(paint, Vec3::new(b.x - d, a.y + e, z0), Vec3::new(b.x + d, b.y - e, z1));
        }
    }
}

/// A wall piece: its body and a trim cap (a sill or a coping where it ends).
fn wall(m: &mut ArtMesh, a: Vec3, b: Vec3, paint: Paint) {
    let cap = 0.12_f32.min((b.z - a.z) * 0.3);
    m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - cap));
    m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, b.z - cap), b);
}

/// A solid mass: the anchor's core and landings, the tower's core, the massing (window bands on Spindle's blocks, a
/// roof cap on the big halls).
fn block(m: &mut ArtMesh, a: Vec3, b: Vec3, s: Style) {
    let paint = match s {
        Style::Anchor | Style::Tower | Style::Hall => Paint::Concrete,
        _ => wall_paint(s),
    };
    let roof = match s {
        Style::Spindle(_) | Style::Hangar | Style::Turbine | Style::Camp => 0.4,
        _ => 0.0,
    };
    if roof > 0.0 && b.z - a.z > 3.0 {
        m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - roof));
        m.cuboid(Paint::Roof, Vec3::new(a.x, a.y, b.z - roof), b);
    } else {
        m.cuboid(paint, a, b);
    }
    if let Style::Spindle(c) = s {
        super::town::massing_block(m, a, b, c);
    } else if matches!(s, Style::Camp | Style::Hangar | Style::Turbine) {
        window_bands(m, a, b, if s == Style::Hangar { 9.0 } else { 3.5 });
    }
}

/// Glass strips round a massing block, one per storey (`storey` m), proud of its faces.
fn window_bands(m: &mut ArtMesh, a: Vec3, b: Vec3, storey: f32) {
    let mut z = a.z + 1.2;
    while z + 1.4 < b.z - 0.6 {
        let (z0, z1) = (z, z + 1.2);
        let inset = 1.0;
        if b.x - a.x > 2.0 * inset + 1.0 {
            m.cuboid(Paint::Glass, Vec3::new(a.x + inset, a.y - 0.03, z0), Vec3::new(b.x - inset, a.y, z1));
            m.cuboid(Paint::Glass, Vec3::new(a.x + inset, b.y, z0), Vec3::new(b.x - inset, b.y + 0.03, z1));
        }
        if b.y - a.y > 2.0 * inset + 1.0 {
            m.cuboid(Paint::Glass, Vec3::new(a.x - 0.03, a.y + inset, z0), Vec3::new(a.x, b.y - inset, z1));
            m.cuboid(Paint::Glass, Vec3::new(b.x, a.y + inset, z0), Vec3::new(b.x + 0.03, b.y - inset, z1));
        }
        z += storey;
    }
}

/// The low and high ends of a box rising toward `rise`: (along-axis unit, run start, run length).
fn run_of(a: Vec3, b: Vec3, rise: Vec3) -> (bool, f32, f32, bool) {
    let along_x = rise.x.abs() > 0.5;
    let (lo, hi) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let up = if along_x { rise.x > 0.0 } else { rise.y > 0.0 };
    (along_x, lo, hi - lo, up)
}

/// Tread bars across a sloped top from `a.z` (low end) to `b.z` (high end), `lift` over the slope.
fn treads(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3, lift: f32) {
    let (along_x, lo, run, up) = run_of(a, b, rise);
    let n = (run / 0.32).floor().max(1.0) as usize;
    for i in 1..n {
        let s = run * i as f32 / n as f32;
        let k = if up { s / run } else { 1.0 - s / run };
        let z = a.z + (b.z - a.z) * k + lift + 0.02;
        let c = lo + s;
        let (p0, p1) = if along_x {
            (Vec3::new(c, a.y + 0.05, z), Vec3::new(c, b.y - 0.05, z))
        } else {
            (Vec3::new(a.x + 0.05, c, z), Vec3::new(b.x - 0.05, c, z))
        };
        m.bar(Paint::SteelDark, p0, p1, 0.05);
    }
}

/// A sloped steel stair slab (its top is the collision's slope), treads across it and stringers along its sides.
pub fn stair(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3) {
    let (along_x, _, _, up) = run_of(a, b, rise);
    let thick = 0.35;
    // corners: (s at the low end or the high end, t at either side)
    let at = |high: bool, side: bool, z: f32| {
        let s_hi = if along_x {
            if up { b.x } else { a.x }
        } else if up {
            b.y
        } else {
            a.y
        };
        let s_lo = if along_x {
            if up { a.x } else { b.x }
        } else if up {
            a.y
        } else {
            b.y
        };
        let s = if high { s_hi } else { s_lo };
        let t = if along_x {
            if side { b.y } else { a.y }
        } else if side {
            b.x
        } else {
            a.x
        };
        if along_x { Vec3::new(s, t, z) } else { Vec3::new(t, s, z) }
    };
    let (zl, zh) = (a.z, b.z);
    let low_bottom = zl;
    let high_bottom = (zh - thick).max(zl);
    let c = [
        at(false, false, low_bottom),
        at(true, false, high_bottom),
        at(true, true, high_bottom),
        at(false, true, low_bottom),
        at(false, false, zl + 0.001),
        at(true, false, zh),
        at(true, true, zh),
        at(false, true, zl + 0.001),
    ];
    m.hexa(Paint::Steel, c);
    treads(m, a, b, rise, 0.0);
    // the stringers: bars along both edges, a hand height above the slope
    for side in [false, true] {
        let (p0, p1) = (at(false, side, zl + 1.0), at(true, side, zh + 1.0));
        m.bar(Paint::SteelDark, p0, p1, 0.06);
    }
}

/// A rail: a mesh panel the height of its box under a top bar.
pub fn rail(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let top = 0.07_f32.min((b.z - a.z) * 0.3);
    m.cuboid(Paint::Fence, a, Vec3::new(b.x, b.y, b.z - top));
    m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - top), b);
}

/// The boarding screen and the fire stair's cage: posts every 2.5 m and a mesh panel between them.
fn screen(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (lo, hi) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let n = ((hi - lo) / 2.5).ceil().max(1.0) as usize;
    let post = 0.12_f32.min((hi - lo) / 2.0);
    let mut cuts = vec![lo];
    for i in 1..n {
        cuts.push(lo + (hi - lo) * i as f32 / n as f32);
    }
    cuts.push(hi);
    for (i, &c) in cuts.iter().enumerate() {
        let (c0, c1) = if i == 0 {
            (c, c + post)
        } else if i == cuts.len() - 1 {
            (c - post, c)
        } else {
            (c - post / 2.0, c + post / 2.0)
        };
        let (p0, p1) = if along_x {
            (Vec3::new(c0, a.y, a.z), Vec3::new(c1, b.y, b.z))
        } else {
            (Vec3::new(a.x, c0, a.z), Vec3::new(b.x, c1, b.z))
        };
        m.cuboid(Paint::FencePost, p0, p1);
    }
    for w in cuts.windows(2) {
        let (c0, c1) =
            (w[0] + if w[0] == lo { post } else { post / 2.0 }, w[1] - if w[1] == hi { post } else { post / 2.0 });
        if c1 <= c0 {
            continue;
        }
        let (p0, p1) = if along_x {
            (Vec3::new(c0, a.y + 0.02, a.z + 0.1), Vec3::new(c1, b.y - 0.02, b.z - 0.1))
        } else {
            (Vec3::new(a.x + 0.02, c0, a.z + 0.1), Vec3::new(b.x - 0.02, c1, b.z - 0.1))
        };
        m.cuboid(Paint::Fence, p0, p1);
    }
}

/// The collar's legs: a Line-blue lattice round a solid core (the collision is the whole box).
fn collar_leg(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let w = 0.22;
    m.cuboid(Paint::SteelDark, a + Vec3::new(0.3, 0.3, 0.0), Vec3::new(b.x - 0.3, b.y - 0.3, b.z));
    for (x, y) in [(a.x, a.y), (b.x - w, a.y), (b.x - w, b.y - w), (a.x, b.y - w)] {
        m.cuboid(LINE_BLUE, Vec3::new(x, y, a.z), Vec3::new(x + w, y + w, b.z));
    }
    // braces every 4 m on each face
    let mut z = a.z;
    let mut k = 0;
    while z + 4.0 <= b.z {
        let (z0, z1) = if k % 2 == 0 { (z, z + 4.0) } else { (z + 4.0, z) };
        let h = w / 2.0;
        m.bar(LINE_BLUE, Vec3::new(a.x + h, a.y + h, z0), Vec3::new(b.x - h, a.y + h, z1), 0.12);
        m.bar(LINE_BLUE, Vec3::new(a.x + h, b.y - h, z1), Vec3::new(b.x - h, b.y - h, z0), 0.12);
        m.bar(LINE_BLUE, Vec3::new(a.x + h, a.y + h, z1), Vec3::new(a.x + h, b.y - h, z0), 0.12);
        m.bar(LINE_BLUE, Vec3::new(b.x - h, a.y + h, z0), Vec3::new(b.x - h, b.y - h, z1), 0.12);
        z += 4.0;
        k += 1;
    }
}

// ---------------------------------------------------------------------------------------------- things

fn thing(m: &mut ArtMesh, t: Thing, a: Vec3, b: Vec3) {
    let c = (a + b) * 0.5;
    let l = Local::of(a, b, None);
    match t {
        Thing::Kiosk => {
            m.cuboid(AUTHORITY, a, Vec3::new(b.x, b.y, b.z - 0.25));
            m.cuboid(SIGNAL, Vec3::new(a.x, a.y, b.z - 0.25), b);
            l.cuboid(m, Paint::Glass, 0.3, -0.03, 1.1, l.len - 0.3, 0.0, 2.0);
            l.cuboid(m, Paint::Glass, 0.3, l.wid, 1.1, l.len - 0.3, l.wid + 0.03, 2.0);
        }
        Thing::CableTray => {
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, a.z + 0.25));
            m.cuboid(SIGNAL, Vec3::new(a.x + 0.05, a.y + 0.05, a.z + 0.25), Vec3::new(b.x - 0.05, b.y - 0.05, b.z));
        }
        Thing::PodCradle => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, a.z + 0.3));
            for (x, y) in [(a.x, a.y), (b.x - 0.25, a.y), (b.x - 0.25, b.y - 0.25), (a.x, b.y - 0.25)] {
                m.cuboid(Paint::Hazard, Vec3::new(x, y, a.z + 0.3), Vec3::new(x + 0.25, y + 0.25, b.z));
            }
        }
        Thing::Bollard => {
            let r = (b.x - a.x).min(b.y - a.y) * 0.5;
            m.prism(Paint::CraneYellow, Vec3::new(c.x, c.y, a.z), Vec3::new(c.x, c.y, b.z - 0.15), r * 0.95, 8);
            m.prism(Paint::Hazard, Vec3::new(c.x, c.y, b.z - 0.15), Vec3::new(c.x, c.y, b.z), r * 0.95, 8);
        }
        Thing::Planter => {
            m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.1));
            m.cuboid(Paint::LeafDark, Vec3::new(a.x + 0.1, a.y + 0.1, b.z - 0.1), Vec3::new(b.x - 0.1, b.y - 0.1, b.z));
        }
        Thing::Bench => {
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.1), b);
            for s in [0.15, l.len - 0.25] {
                l.cuboid(m, Paint::SteelDark, s, 0.05, 0.0, s + 0.1, l.wid - 0.05, (b.z - a.z) - 0.1);
            }
        }
        Thing::BannerMast => {
            m.cuboid(Paint::Steel, a, b);
            m.cuboid(LINE_BLUE, Vec3::new(b.x, c.y - 0.03, b.z - 4.0), Vec3::new(b.x + 0.9, c.y + 0.03, b.z - 0.4));
        }
        Thing::Plinth => m.cuboid(Paint::Concrete, a, b),
        Thing::Splice => {
            // the First Splice: three cables twisting up round each other, banded orange and white at the top
            let r = (b.x - a.x).min(b.y - a.y) * 0.32;
            let n = 6;
            for k in 0..3 {
                for i in 0..n {
                    let ang = |j: usize| (k as f32 * 2.094) + j as f32 * 0.7;
                    let z0 = a.z + (b.z - a.z) * i as f32 / n as f32;
                    let z1 = a.z + (b.z - a.z) * (i + 1) as f32 / n as f32;
                    let p0 = Vec3::new(c.x + r * ang(i).cos(), c.y + r * ang(i).sin(), z0);
                    let p1 = Vec3::new(c.x + r * ang(i + 1).cos(), c.y + r * ang(i + 1).sin(), z1);
                    m.bar(if i + 1 == n { SIGNAL } else { RIBBON }, p0, p1, 0.5);
                }
            }
        }
        Thing::Wagon => {
            let deck = b.z - a.z;
            l.cuboid(m, Paint::Deck, 0.0, 0.0, deck - 0.35, l.len, l.wid, deck);
            l.cuboid(m, Paint::SteelDark, 0.4, 0.3, 0.45, l.len - 0.4, l.wid - 0.3, deck - 0.35);
            for s in [1.6, 3.0, l.len - 3.0, l.len - 1.6] {
                l.drum(m, Paint::Rubber, s, 0.45, 0.25, l.wid - 0.25, 0.42, 10);
            }
            l.cuboid(m, SIGNAL, 0.0, 0.0, deck - 0.35, 0.3, l.wid, deck);
        }
        Thing::Pods => pods(m, a, b),
        Thing::Cabin => {
            if let Some(p) = crate::harbour::props::CATALOG.iter().find(|p| p.id == "site_cabin") {
                place(m, crate::harbour::props::mesh(p), a, b);
            } else {
                m.cuboid(Paint::Cladding, a, b);
            }
        }
        Thing::Deadman => {
            m.cuboid(Paint::Concrete, a, b);
            for k in [0.25, 0.5, 0.75] {
                let y = a.y + (b.y - a.y) * k;
                m.cuboid(
                    Paint::SteelDark,
                    Vec3::new(a.x + 1.0, y - 0.4, b.z),
                    Vec3::new(b.x - 1.0, y + 0.4, b.z + 0.06),
                );
            }
        }
        Thing::CableBundle => {
            let n = 3;
            let w = (b.x - a.x) / n as f32;
            for i in 0..n {
                let x0 = a.x + w * i as f32;
                m.cuboid(
                    if i == 1 { SIGNAL } else { Paint::SteelDark },
                    Vec3::new(x0 + 0.05, a.y, a.z),
                    Vec3::new(x0 + w - 0.05, b.y, b.z),
                );
            }
        }
        Thing::Console => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.08), b);
            l.cuboid(m, Paint::CoreGlow, 0.3, 0.3, b.z - a.z, l.len - 0.3, l.wid * 0.6, b.z - a.z + 0.03);
        }
        Thing::LineModel => {
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, a.z + 1.0));
            m.cuboid(RIBBON, Vec3::new(c.x - 0.15, c.y - 0.15, a.z + 1.0), Vec3::new(c.x + 0.15, c.y + 0.15, b.z));
            m.cuboid(SIGNAL, Vec3::new(a.x + 0.2, a.y + 0.2, a.z + 2.5), Vec3::new(b.x - 0.2, b.y - 0.2, a.z + 3.1));
        }
        Thing::ZipPylon => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.3));
            m.cuboid(SIGNAL, Vec3::new(a.x, a.y, b.z - 0.3), b);
        }
        Thing::RelayMast => {
            // red and white bands up the mast, a dish near the top
            let n = ((b.z - a.z) / 3.0).floor().max(1.0) as usize;
            for i in 0..n {
                let z0 = a.z + (b.z - a.z) * i as f32 / n as f32;
                let z1 = a.z + (b.z - a.z) * (i + 1) as f32 / n as f32;
                m.cuboid(
                    if i % 2 == 0 { Paint::HullRed } else { Paint::ShipWhite },
                    Vec3::new(a.x, a.y, z0),
                    Vec3::new(b.x, b.y, z1),
                );
            }
            m.frustum(
                Paint::ShipWhite,
                Vec3::new(b.x, c.y, b.z - 3.0),
                Vec3::new(b.x + 0.6, c.y, b.z - 3.0),
                1.2,
                0.2,
                10,
            );
        }
        Thing::WaterTower => {
            let r = (b.x - a.x).min(b.y - a.y) * 0.5;
            for (x, y) in [(a.x, a.y), (b.x - 0.3, a.y), (b.x - 0.3, b.y - 0.3), (a.x, b.y - 0.3)] {
                m.cuboid(Paint::Steel, Vec3::new(x, y, a.z), Vec3::new(x + 0.3, y + 0.3, b.z - 4.5));
            }
            m.prism(Paint::RoofTeal, Vec3::new(c.x, c.y, b.z - 4.5), Vec3::new(c.x, c.y, b.z - 0.6), r * 0.98, 12);
            m.frustum(Paint::Roof, Vec3::new(c.x, c.y, b.z - 0.6), Vec3::new(c.x, c.y, b.z), r * 0.98, 0.4, 12);
        }
        Thing::Desk => {
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.05), b);
            for (x, y) in [(a.x, a.y), (b.x - 0.06, a.y), (b.x - 0.06, b.y - 0.06), (a.x, b.y - 0.06)] {
                m.cuboid(Paint::SteelDark, Vec3::new(x, y, a.z), Vec3::new(x + 0.06, y + 0.06, b.z - 0.05));
            }
        }
        Thing::Shelf => {
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.04), b);
            for k in 0..3 {
                let z = a.z + 0.1 + 0.46 * k as f32;
                m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, z), Vec3::new(b.x, b.y, z + 0.04));
                // boxes on the shelf
                let along_x = b.x - a.x > b.y - a.y;
                let n = (if along_x { b.x - a.x } else { b.y - a.y } / 0.7).floor() as usize;
                for i in 0..n {
                    if hash01(a.x + i as f32, a.y + z, 5) < 0.4 {
                        continue;
                    }
                    let s0 = 0.1 + 0.7 * i as f32;
                    let (p0, p1) = if along_x {
                        (Vec3::new(a.x + s0, a.y + 0.05, z + 0.04), Vec3::new(a.x + s0 + 0.5, b.y - 0.05, z + 0.34))
                    } else {
                        (Vec3::new(a.x + 0.05, a.y + s0, z + 0.04), Vec3::new(b.x - 0.05, a.y + s0 + 0.5, z + 0.34))
                    };
                    m.cuboid(Paint::Cardboard, p0, p1);
                }
            }
            for (x, y) in [(a.x, a.y), (b.x - 0.05, a.y), (b.x - 0.05, b.y - 0.05), (a.x, b.y - 0.05)] {
                m.cuboid(Paint::SteelDark, Vec3::new(x, y, a.z), Vec3::new(x + 0.05, y + 0.05, b.z - 0.04));
            }
        }
        Thing::Counter => {
            m.cuboid(Paint::HouseCream, a, Vec3::new(b.x, b.y, b.z - 0.06));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.06), b);
        }
        Thing::Balcony => balcony(m, a, b),
        Thing::RoofUnit => place(m, prop_mesh("hvac"), a, b),
        Thing::RoofTank => {
            // a round tank on a steel stand, a ladder up its side
            let r = (b.x - a.x).min(b.y - a.y) * 0.5;
            let top = a.z + 0.9;
            for (x, y) in
                [(a.x + 0.15, a.y + 0.15), (b.x - 0.25, a.y + 0.15), (b.x - 0.25, b.y - 0.25), (a.x + 0.15, b.y - 0.25)]
            {
                m.cuboid(Paint::SteelDark, Vec3::new(x, y, a.z), Vec3::new(x + 0.1, y + 0.1, top));
            }
            m.cuboid(
                Paint::SteelDark,
                Vec3::new(a.x + 0.1, a.y + 0.1, top - 0.1),
                Vec3::new(b.x - 0.1, b.y - 0.1, top),
            );
            m.prism(Paint::CabWhite, Vec3::new(c.x, c.y, top), Vec3::new(c.x, c.y, b.z - 0.35), r * 0.95, 12);
            m.frustum(Paint::Steel, Vec3::new(c.x, c.y, b.z - 0.35), Vec3::new(c.x, c.y, b.z), r * 0.95, 0.25, 12);
            m.prism(LINE_BLUE, Vec3::new(c.x, c.y, top + 0.6), Vec3::new(c.x, c.y, top + 0.85), r * 0.95 + 0.04, 12);
        }
        Thing::HeadHouse => {
            // the stair's housing: walls, a door on its south face, a roof slab with a lip
            let w = super::town::SPINDLE[((a.x * 0.1) as usize) % 4];
            m.cuboid(w, a, Vec3::new(b.x, b.y, b.z - 0.2));
            m.cuboid(Paint::Roof, Vec3::new(a.x - 0.0, a.y, b.z - 0.2), b);
            let f = super::town::FaceFrame { face: super::town::Face::S, out: a.y };
            f.cuboid(m, Paint::Door, c.x - 0.45, c.x + 0.45, 0.0, 0.05, a.z, a.z + 2.05);
            f.cuboid(m, Paint::WindowFrame, c.x - 0.55, c.x - 0.45, 0.0, 0.07, a.z, a.z + 2.15);
            f.cuboid(m, Paint::WindowFrame, c.x + 0.45, c.x + 0.55, 0.0, 0.07, a.z, a.z + 2.15);
            f.cuboid(m, Paint::WindowFrame, c.x - 0.45, c.x + 0.45, 0.0, 0.07, a.z + 2.05, a.z + 2.15);
            f.cuboid(m, Paint::Trim, a.x - 0.05, b.x + 0.05, 0.0, 0.08, b.z - 0.28, b.z - 0.08);
        }
    }
}

/// A catalog prop's mesh (or nothing).
fn prop_mesh(id: &str) -> ArtMesh {
    crate::harbour::props::CATALOG.iter().find(|p| p.id == id).map(crate::harbour::props::mesh).unwrap_or_default()
}

/// A balcony: its slab (the box), a steel railing round its three open sides standing on it, a planter.
fn balcony(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.04));
    m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, b.z - 0.04), b);
    // which long side is the wall's: the one nearer a block's (the balconies stand 1.1 m out)
    let along_x = b.x - a.x >= b.y - a.y;
    // the top rail's underside (0.92) stays clear of the window sills' (0.9) where the side rails meet the wall
    let (h, w) = (0.97, 0.05);
    let top = b.z + h;
    if along_x {
        // the open long side is away from the wall: the balcony's y side that is not flush with a block face
        let cx = (a.x + b.x) / 2.0;
        let out_y = if vetf_map_plumb_line::layout::in_spindle_block(cx, a.y - 0.5) { b.y - w } else { a.y };
        m.cuboid(Paint::SteelDark, Vec3::new(a.x, out_y, top - w), Vec3::new(b.x, out_y + w, top));
        for x in [a.x, b.x - w] {
            m.cuboid(Paint::SteelDark, Vec3::new(x, a.y, b.z), Vec3::new(x + w, b.y, b.z + 0.04));
            m.cuboid(Paint::SteelDark, Vec3::new(x, a.y, top - w), Vec3::new(x + w, b.y, top));
        }
        let mut x = a.x;
        while x <= b.x - w + 1e-3 {
            m.cuboid(Paint::SteelDark, Vec3::new(x, out_y, b.z), Vec3::new(x + w, out_y + w, top - w));
            x += (b.x - a.x - w) / ((b.x - a.x) / 0.5).round().max(1.0);
        }
        // a glass panel low along the open side
        m.cuboid(
            Paint::GlassClear,
            Vec3::new(a.x + w, out_y + 0.015, b.z + 0.1),
            Vec3::new(b.x - w, out_y + 0.035, b.z + 0.65),
        );
    }
}

/// A column (or a row) of hexagonal cargo pods, one `POD_H` high each, in the box.
fn pods(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let n_up = ((b.z - a.z) / POD_H).round().max(1.0) as usize;
    let c = (a + b) * 0.5;
    let r = POD_W / 2.0 / (std::f32::consts::PI / 6.0).cos();
    for k in 0..n_up {
        let z0 = a.z + POD_H * k as f32;
        let tilt = hash01(a.x, a.y + k as f32, 9);
        // a hexagon with flats across y (inside the box: corners reach r along x, flats at POD_W / 2)
        let hex = |z: f32, rr: f32| -> Vec<Vec3> {
            (0..6)
                .map(|i| {
                    let t = i as f32 * std::f32::consts::FRAC_PI_3;
                    Vec3::new(c.x + rr * t.cos(), c.y + rr * t.sin(), z)
                })
                .collect()
        };
        let r = r.min((b.x - a.x) / 2.0);
        let shell = |m: &mut ArtMesh, paint: Paint, z0: f32, z1: f32, rr: f32| {
            let (lo, hi) = (hex(z0, rr), hex(z1, rr));
            m.poly(paint, &lo, -Vec3::Z);
            m.poly(paint, &hi, Vec3::Z);
            for i in 0..6 {
                let j = (i + 1) % 6;
                let mid = (lo[i] + lo[j]) * 0.5 - Vec3::new(c.x, c.y, z0);
                m.poly(paint, &[lo[i], lo[j], hi[j], hi[i]], Vec3::new(mid.x, mid.y, 0.0));
            }
        };
        shell(m, Paint::ShipWhite, z0 + 0.02, z0 + POD_H * 0.45, r);
        shell(m, LINE_BLUE, z0 + POD_H * 0.45, z0 + POD_H * 0.6, r);
        shell(m, Paint::ShipWhite, z0 + POD_H * 0.6, z0 + POD_H - 0.02, r);
        // the orange hatch on the east face
        let hz = z0 + 0.5 + tilt * 0.2;
        m.cuboid(
            SIGNAL,
            Vec3::new(c.x + r * 0.5 - 0.02, c.y - 0.5, hz),
            Vec3::new(c.x + r * 0.5 + 0.03, c.y + 0.5, hz + 1.2),
        );
    }
}

/// `w` (a prop or a container built at the origin, front toward +x, its size from 0 up) fitted into the box.
pub fn place(m: &mut ArtMesh, mut w: ArtMesh, a: Vec3, _b: Vec3) {
    use crate::harbour::mesh::to_bevy;
    let off = to_bevy(a);
    for p in w.parts.values_mut() {
        for v in &mut p.positions {
            v[0] += off.x;
            v[1] += off.y;
            v[2] += off.z;
        }
    }
    crate::harbour::kit::merge(m, w);
}

// ---------------------------------------------------------------------------------------------- openings, octagons, paint

/// A window's frame and glass, a door's frame (doors are open holes), a portal's hazard-striped lintel.
pub fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let along_x = b.x - a.x >= b.y - a.y;
    let f = 0.09;
    let frame = Paint::WindowFrame;
    // jambs and head (and the sill of a window), as thick as the wall
    let (s0, s1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let (t0, t1) = if along_x { (a.y, b.y) } else { (a.x, b.x) };
    let bx = |m: &mut ArtMesh, paint: Paint, s0: f32, s1: f32, z0: f32, z1: f32, t0: f32, t1: f32| {
        if along_x {
            m.cuboid(paint, Vec3::new(s0, t0, z0), Vec3::new(s1, t1, z1));
        } else {
            m.cuboid(paint, Vec3::new(t0, s0, z0), Vec3::new(t1, s1, z1));
        }
    };
    match o.kind {
        OpeningKind::Portal => {
            bx(m, Paint::Hazard, s0, s1, b.z - 0.25, b.z, t0 - 0.03, t0);
            bx(m, Paint::Hazard, s0, s1, b.z - 0.25, b.z, t1, t1 + 0.03);
        }
        OpeningKind::Door | OpeningKind::Window => {
            bx(m, frame, s0, s0 + f, a.z, b.z, t0, t1);
            bx(m, frame, s1 - f, s1, a.z, b.z, t0, t1);
            bx(m, frame, s0 + f, s1 - f, b.z - f, b.z, t0, t1);
            if o.kind == OpeningKind::Window {
                bx(m, frame, s0 + f, s1 - f, a.z, a.z + f, t0, t1);
                let mid = (t0 + t1) / 2.0;
                bx(m, Paint::GlassClear, s0 + f, s1 - f, a.z + f, b.z - f, mid - 0.015, mid + 0.015);
            }
        }
    }
}

/// An upright octagon (flats at `r`): its body, and the kind's trim.
pub fn octagon(m: &mut ArtMesh, o: &Octagon) {
    let corner = o.r / (std::f32::consts::PI / 8.0).cos();
    let c0 = Vec3::new(o.x, o.y, o.z0);
    let c1 = Vec3::new(o.x, o.y, o.z1);
    match o.kind {
        OctaKind::Drum => {
            m.prism(Paint::Steel, c0, c1 - Vec3::Z * 0.3, corner, 8);
            m.prism(SIGNAL, c1 - Vec3::Z * 0.3, c1, corner, 8);
            for k in [0.3, 0.6] {
                let z = o.z0 + (o.z1 - o.z0) * k;
                m.prism(LINE_BLUE, Vec3::new(o.x, o.y, z), Vec3::new(o.x, o.y, z + 0.5), corner + 0.04, 8);
            }
        }
        // (the base bands stand under the bodies, not inside them: no two bottoms share a plane)
        OctaKind::CoolingStack => {
            m.prism(Paint::RoofTeal, c0, c0 + Vec3::Z * 3.0, corner + 0.05, 8);
            m.prism(Paint::Concrete, c0 + Vec3::Z * 3.0, c1 - Vec3::Z * 1.0, corner, 8);
            m.prism(Paint::Plinth, c1 - Vec3::Z * 1.0, c1, corner, 8);
        }
        OctaKind::LampHouse => {
            m.prism(Paint::RoofTeal, c0, c0 + Vec3::Z * 1.2, corner + 0.05, 8);
            m.prism(AUTHORITY, c0 + Vec3::Z * 1.2, c1 - Vec3::Z * 0.4, corner, 8);
            m.prism(Paint::Trim, c1 - Vec3::Z * 0.4, c1, corner, 8);
            // the emitter ring on the disc and its glow, the emitter's steel hub on the ring
            m.prism(Paint::CoreGlow, c1, c1 + Vec3::Z * 0.06, corner * 0.55, 8);
            m.prism(Paint::Steel, c1 + Vec3::Z * 0.06, c1 + Vec3::Z * 0.16, corner * 0.4, 8);
        }
    }
}

/// The paint on the ground: the platform's boarding lines at the gates, the roads' centre lines.
pub fn markings(m: &mut ArtMesh) {
    let (cx, cy) = CRADLE;
    let h = FENCE_HALF + 1.2;
    let g = GATE_W / 2.0;
    // a yellow boarding box outside each gate
    for (x0, y0, x1, y1) in [
        (cx - g, cy - h - 1.6, cx + g, cy - h),
        (cx - g, cy + h, cx + g, cy + h + 1.6),
        (cx - h - 1.6, cy - g, cx - h, cy + g),
        (cx + h, cy - g, cx + h + 1.6, cy + g),
    ] {
        m.outline(Paint::LineYellow, x0, y0, x1, y1, 0.12, PLATFORM_Z);
    }
    // the east road's and the bridge road's centre dashes
    let mut x = 562.0;
    while x < 650.0 {
        m.mark(Paint::LineWhite, x, 469.9, x + 3.0, 470.1, 0.0);
        x += 6.0;
    }
    let mut x = 362.0;
    while x < 418.0 {
        m.mark(Paint::LineWhite, x, 499.9, x + 3.0, 500.1, 0.0);
        x += 6.0;
    }
}

// ---------------------------------------------------------------------------------------------- the fill pass

/// A builder paint (`assets/data/builder.ron`) as the nearest kit paint.
pub fn builder_paint(name: &str) -> Paint {
    match name {
        "white" => AUTHORITY,
        "dark" => Paint::SteelDark,
        "concrete" | "grey" => Paint::Concrete,
        "brick" => Paint::RoofTerracotta,
        "wood" => Paint::Wood,
        "metal" => Paint::Steel,
        "sheet" => Paint::Cladding,
        "sand" => Paint::Sand,
        "sage" => Paint::Shoal,
        "teal" => Paint::RoofTeal,
        "coral" => Paint::SignCoral,
        "accent" => SIGNAL,
        _ => Paint::Concrete,
    }
}

/// A fill piece's paint: Spindle's walls in the town's soft colours, the rest the builder paint's nearest.
pub fn fill_paint(p: &BlockoutPiece) -> Paint {
    if p.id.starts_with("pl_desert_") && p.id.ends_with("_dune") {
        return Paint::DuneSand;
    }
    // the desert's scrub is the dusty sage; elsewhere "sage" stays the plant's teal (turbines, gensets, skips)
    if p.id.starts_with("pl_desert_") && p.paint == "sage" {
        return Paint::Sage;
    }
    if p.id.starts_with("pl_sp_") && p.id.contains("_wall_") {
        return match p.paint.as_str() {
            "coral" => Paint::SpindleCoral,
            "sage" => Paint::SpindleMint,
            "sand" => Paint::SpindleButter,
            "teal" => Paint::SpindleSky,
            _ => builder_paint(&p.paint),
        };
    }
    builder_paint(&p.paint)
}

/// The catalog prop a fill piece stands for: its id ends in the prop's id (`pl_cov_12_jersey_barrier`).
pub fn fill_prop(p: &BlockoutPiece) -> Option<&'static crate::harbour::props::Prop> {
    crate::harbour::props::CATALOG.iter().find(|c| p.id.ends_with(&format!("_{}", c.id)))
}

/// One fill piece: a catalog prop fitted into its box, or the piece's own solids in its paint.
pub fn fill_piece(m: &mut ArtMesh, p: &BlockoutPiece) {
    let mx = p.design_matrix().as_mat4();
    if let Some(prop) = fill_prop(p) {
        let w = crate::harbour::props::mesh(prop);
        // the catalog footprint (0, 0, 0)..size fitted to the piece's box (scale 1 at the catalog size, so the prop's
        // own trim keeps its offsets), centred on the pivot, its floor at the pivot's height; trim may stand proud
        // (a rock is sunk into the ground and lumpy, so it is fitted by what it draws instead)
        let (lo, hi) = if prop.id == "rock" {
            let mut it = w.parts.values().flat_map(|p| p.positions.iter()).map(|p| to_design(Vec3::from_array(*p)));
            let Some(first) = it.next() else { return };
            let (lo, hi) = it.fold((first, first), |(a, b), p| (a.min(p), b.max(p)));
            (Vec3::new(lo.x, lo.y, 0.0), hi)
        } else {
            (Vec3::ZERO, Vec3::new(prop.size.0, prop.size.1, prop.size.2))
        };
        let size = (hi - lo).max(Vec3::splat(1e-3));
        let [dx, dy, dz] = p.dimensions_m.map(|v| v as f32);
        let scale = Vec3::new(dx, dy, dz) / size;
        let pivot = Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, 0.0);
        let rot = mx.to_scale_rotation_translation().1;
        let mut w = w;
        // the desert's rocks in the Rim's strata, their moss gone to dry scrub
        if let Some(rock) = super::desert::rock_paint(&p.id, p.position[0] as f32, p.position[1] as f32) {
            super::desert::repaint(&mut w, Paint::Rock, rock);
            super::desert::repaint(&mut w, Paint::LeafDark, Paint::Sage);
        }
        for part in w.parts.values_mut() {
            for (v, n) in part.positions.iter_mut().zip(part.normals.iter_mut()) {
                let d = (to_design(Vec3::from_array(*v)) - pivot) * scale;
                *v = to_bevy(mx.transform_point3(d)).to_array();
                let nd = (to_design(Vec3::from_array(*n)) / scale).normalize_or_zero();
                *n = to_bevy(rot * nd).to_array();
            }
        }
        crate::harbour::kit::merge(m, w);
        return;
    }
    let paint = fill_paint(p);
    for solid in p.solids() {
        let pts: Vec<Vec3> = solid
            .vertices
            .iter()
            .map(|v| mx.transform_point3(Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)))
            .collect();
        for f in &solid.faces {
            let corners: Vec<Vec3> = f.iter().map(|&i| pts[i]).collect();
            // the face's own normal (wound counter-clockwise seen from outside)
            let mut n = Vec3::ZERO;
            for i in 0..corners.len() {
                let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                n += Vec3::new((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y));
            }
            m.poly(paint, &corners, n);
        }
    }
}
