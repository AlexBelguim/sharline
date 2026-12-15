//! The block's two gantries, drawn for their own shape (`port::gantry`): they straddle the block on rails that run north
//! and south, so their main girders lie along x and the trolley runs along x between them. Harbour Yard's crane stands
//! the other way round and four metres lower, so its kit's legs, trolley and knee braces do not fit here.
//!
//! Every part is drawn where its piece stands at the loop's start, reaches what it is bolted to, and moves with the
//! piece: a brace ends inside the girder it props, the cab hangs from the trolley, the ropes end in the headblock.

use crate::harbour::Paint;
use crate::harbour::kit::{self, Local};
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_map_harbour_front::port::{PortRole, gantry};

const Y: Paint = Paint::CraneYellow;

/// Piece `i` of a gantry (`port::pieces` order) in its box; `drive` is the gantry's middle (y) there.
pub fn part(m: &mut ArtMesh, role: PortRole, i: usize, a: Vec3, b: Vec3, drive: f32) {
    let mid = Vec3::new((gantry::LEGS_X[0] + gantry::LEGS_X[1] + gantry::LEG) / 2.0, drive, 0.0);
    match role {
        PortRole::GantryLeg => leg(m, a, b, mid),
        PortRole::GantryBogie => bogie(m, a, b),
        // the two main girders come first, then the end carriages over the legs
        PortRole::GantryBeam => beam(m, a, b, mid),
        PortRole::GantryTrolley => trolley(m, a, b),
        PortRole::GantryCab => cab(m, a, b),
        PortRole::Spreader => kit::spreader(m, a, b),
        _ => debug_assert!(false, "piece {i} is no gantry part: {role:?}"),
    }
}

/// A leg: its saddle on the bogie, hazard bands, the column up to the girders' undersides, its capital, and a knee
/// brace to each girder that meets over it.
fn leg(m: &mut ArtMesh, a: Vec3, b: Vec3, mid: Vec3) {
    let l = Local::flat(a, b, Some(true));
    let (len, wid, top) = (l.len, l.wid, b.z);
    let foot = gantry::BOGIE.1;
    l.cuboid(m, Paint::SteelDark, 0.04, 0.04, foot, len - 0.04, wid - 0.04, foot + 0.3);
    for k in 0..4 {
        let z = foot + 0.3 + k as f32 * 0.3;
        let paint = if k % 2 == 0 { Paint::Hazard } else { Y };
        l.cuboid(m, paint, 0.03, 0.03, z, len - 0.03, wid - 0.03, z + 0.3);
    }
    let z0 = foot + 1.5;
    l.cuboid(m, Y, 0.08, 0.08, z0, len - 0.08, wid - 0.08, top - 0.45);
    for (s, t) in [(0.0, 0.0), (len - 0.12, 0.0), (0.0, wid - 0.12), (len - 0.12, wid - 0.12)] {
        l.cuboid(m, Y, s, t, z0, s + 0.12, t + 0.12, top - 0.45);
    }
    // bolted flanges where the column's lengths join
    for z in [5.2, 8.8] {
        l.cuboid(m, Y, -0.05, -0.05, z, len + 0.05, wid + 0.05, z + 0.14);
    }
    l.cuboid(m, Y, 0.0, 0.0, top - 0.45, len, wid, top);
    let c = (a + b) * 0.5;
    let (dx, dy) = ((mid.x - c.x).signum(), (mid.y - c.y).signum());
    // their ends run into the girders' bottom flanges
    m.bar(Y, Vec3::new(c.x, c.y, top - 3.6), Vec3::new(c.x + dx * 3.6, c.y, top + 0.1), 0.36);
    m.bar(Y, Vec3::new(c.x, c.y, top - 2.6), Vec3::new(c.x, c.y + dy * 2.6, top + 0.1), 0.36);
    // the service ladder up the leg's outer face, off the ground so nobody reads it as a way up
    let x = if dx > 0.0 { a.x - 0.1 } else { b.x + 0.1 };
    let y = c.y;
    for side in [-0.22, 0.22] {
        m.bar(Paint::Steel, Vec3::new(x, y + side, 3.4), Vec3::new(x, y + side, top), 0.05);
    }
    let mut z = 3.6;
    while z < top - 0.1 {
        m.bar(Paint::Steel, Vec3::new(x, y - 0.22, z), Vec3::new(x, y + 0.22, z), 0.035);
        z += 0.32;
    }
    // a lamp over the lane on the inner face
    let x = c.x + dx * (len / 2.0 + 0.12);
    m.cuboid(Paint::SteelDark, Vec3::new(x - 0.14, y - 0.3, 6.2), Vec3::new(x + 0.14, y + 0.3, 6.5));
    m.cuboid(Paint::Lamp, Vec3::new(x - 0.1, y - 0.24, 6.12), Vec3::new(x + 0.1, y + 0.24, 6.2));
}

/// A bogie under a leg: its frame, two wheels on the rail, buffers at its ends, the drive motor beside it.
fn bogie(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let h = b.z - a.z;
    m.cuboid(Y, Vec3::new(a.x, a.y + 0.1, a.z + h * 0.45), Vec3::new(b.x, b.y - 0.1, b.z));
    let cx = (a.x + b.x) / 2.0;
    m.cuboid(
        Paint::SteelDark,
        Vec3::new(a.x + 0.15, a.y + 0.2, a.z + 0.14),
        Vec3::new(b.x - 0.15, b.y - 0.2, a.z + h * 0.45),
    );
    let r = h * 0.3;
    for y in [a.y + 0.2 + r, b.y - 0.2 - r] {
        m.prism(Paint::Steel, Vec3::new(a.x + 0.05, y, a.z + r), Vec3::new(b.x - 0.05, y, a.z + r), r, 12);
        m.prism(Paint::SteelDark, Vec3::new(a.x, y, a.z + r), Vec3::new(b.x, y, a.z + r), r * 0.4, 8);
    }
    for y in [a.y, b.y - 0.1] {
        m.cuboid(Paint::Hazard, Vec3::new(cx - 0.3, y, a.z + h * 0.5), Vec3::new(cx + 0.3, y + 0.1, b.z - 0.1));
    }
}

/// A girder: the box section, its flanges and stiffeners, the walkway on top and a hand rail along its outer edge. The
/// main girders carry the trolley's rail along their inner edge.
fn beam(m: &mut ArtMesh, a: Vec3, b: Vec3, mid: Vec3) {
    let main = b.x - a.x > b.y - a.y;
    let l = Local::flat(a, b, Some(main));
    let (len, wid, z0, z1) = (l.len, l.wid, a.z, b.z);
    l.cuboid(m, Y, 0.0, 0.07, z0 + 0.12, len, wid - 0.07, z1);
    l.cuboid(m, Y, 0.0, 0.0, z0, len, wid, z0 + 0.12);
    l.cuboid(m, Paint::Deck, 0.08, 0.12, z1, len - 0.08, wid - 0.12, z1 + 0.015);
    let n = (len / 1.8).floor().max(1.0) as usize;
    for i in 1..n {
        let s = len * i as f32 / n as f32;
        for (t0, t1) in [(0.02, 0.07), (wid - 0.07, wid - 0.02)] {
            l.cuboid(m, Y, s - 0.06, t0, z0 + 0.12, s + 0.06, t1, z1);
        }
    }
    // `t` grows with y on a main girder and with x on an end carriage
    let outer_low = if main { (a.y + b.y) / 2.0 < mid.y } else { (a.x + b.x) / 2.0 < mid.x };
    let (outer, inner) = if outer_low { (0.06, wid - 0.16) } else { (wid - 0.06, 0.16) };
    let posts = (len / 2.0).ceil().max(1.0) as usize;
    for i in 0..=posts {
        let s = (len * i as f32 / posts as f32).clamp(0.05, len - 0.05);
        l.bar(m, Y, (s, outer, z1), (s, outer, z1 + 1.05), 0.06);
    }
    for dz in [0.55, 1.05] {
        l.bar(m, Y, (0.05, outer, z1 + dz), (len - 0.05, outer, z1 + dz), 0.06);
    }
    l.cuboid(m, Y, 0.0, outer - 0.03, z1, len, outer + 0.03, z1 + 0.12);
    if main {
        l.cuboid(m, Paint::SteelDark, 1.2, inner - 0.07, z1 + 0.015, len - 1.2, inner + 0.07, z1 + 0.05);
        // the crane's plate on its outer face, and the cable festoon's track under it
        let face = if outer_low { (-0.02, 0.02) } else { (wid - 0.02, wid + 0.02) };
        l.cuboid(m, Paint::SteelDark, len * 0.5 - 2.6, face.0, z0 + 0.24, len * 0.5 + 2.6, face.1, z1 - 0.12);
        for k in 0..6 {
            let s = len * 0.5 - 2.3 + k as f32 * 0.8;
            l.cuboid(m, Paint::Hazard, s, face.0 - 0.005, z0 + 0.36, s + 0.4, face.1 + 0.005, z1 - 0.24);
        }
    }
}

/// The trolley: a frame across the gap on an end truck at each girder, rolling on the rails along the girders' inner
/// edges, with the hoist's drum and motors in its middle over the ropes.
fn trolley(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let (z0, z1) = (a.z, b.z);
    let (cx, cy) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    // two cross beams along y and the plates that tie them
    for x in [a.x, b.x - 0.5] {
        m.cuboid(Y, Vec3::new(x, a.y, z0), Vec3::new(x + 0.5, b.y, z1));
    }
    for y in [a.y, cy - 1.5, cy + 1.1, b.y - 0.4] {
        m.cuboid(Y, Vec3::new(a.x + 0.5, y, z0 + 0.1), Vec3::new(b.x - 0.5, y + 0.4, z1 - 0.1));
    }
    m.cuboid(Paint::Deck, Vec3::new(a.x + 0.06, a.y + 0.06, z1), Vec3::new(b.x - 0.06, b.y - 0.06, z1 + 0.015));
    // the end trucks stand on the girders' rails, clear of the walkway
    for (y0, y1) in [(a.y - 0.32, a.y + 0.3), (b.y - 0.3, b.y + 0.32)] {
        m.cuboid(Y, Vec3::new(a.x - 0.15, y0, z1 + 0.16), Vec3::new(b.x + 0.15, y1, z1 + 0.42));
        let wy = if y0 < cy { a.y - 0.16 } else { b.y + 0.16 };
        for x in [a.x + 0.25, b.x - 0.25] {
            m.prism(Paint::SteelDark, Vec3::new(x, wy - 0.07, z1 + 0.19), Vec3::new(x, wy + 0.07, z1 + 0.19), 0.14, 12);
        }
        for x in [a.x - 0.2, b.x + 0.15] {
            m.cuboid(Paint::Hazard, Vec3::new(x, y0 + 0.1, z1 + 0.2), Vec3::new(x + 0.05, y1 - 0.1, z1 + 0.38));
        }
        // posts down into the frame
        let py = if y0 < cy { a.y + 0.08 } else { b.y - 0.28 };
        for x in [a.x + 0.15, b.x - 0.35] {
            m.cuboid(Y, Vec3::new(x, py, z1 - 0.05), Vec3::new(x + 0.2, py + 0.2, z1 + 0.2));
        }
    }
    // the hoist: a drum at each pair of ropes, the motor between them
    for y in [cy - 2.4, cy + 2.4] {
        m.prism(Paint::SteelDark, Vec3::new(a.x + 0.5, y, z0 + 0.45), Vec3::new(b.x - 0.5, y, z0 + 0.45), 0.36, 14);
    }
    m.cuboid(Paint::CabWhite, Vec3::new(cx - 0.6, cy - 1.0, z0 + 0.1), Vec3::new(cx + 0.6, cy + 1.0, z0 + 0.8));
}

/// The driver's cab hung under the trolley's east side: its roof runs up into the trolley's frame on two hangers.
fn cab(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let roof = b.z - 0.3;
    kit::crane_cab(m, a, b.with_z(roof));
    for y in [a.y + 0.25, b.y - 0.45] {
        m.cuboid(Y, Vec3::new(a.x, y, roof - 0.02), Vec3::new(b.x - 0.4, y + 0.2, b.z));
    }
}
