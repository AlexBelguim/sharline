//! The port's second building phase drawn: its walls by make ([`Skin`]), the screened fences, gates, steps, signs,
//! Berth 0's pit, what runs along the ground, the lamps in the new rooms and the marks on their floors. Like `pieces`,
//! every solid is drawn inside its own collision box.

use super::pieces::rail_along_y;
use crate::harbour::Paint::{self, *};
use crate::harbour::kit::{self, Detail, Local};
use crate::harbour::mesh::{ArtMesh, design_box, hash01, to_design};
use bevy::math::Vec3;
use vetf_map_harbour_front::layout::{self, FrontPiece, FrontRole, Plate, Skin};

/// Draws a piece of one of the new roles; false if it is not one.
pub fn piece(m: &mut ArtMesh, p: &FrontPiece) -> bool {
    let (a, b) = design_box(p.min, p.max);
    match p.role {
        FrontRole::Wall(skin) => wall(m, skin, a, b),
        FrontRole::Pales { mesh } => pales(m, a, b, mesh),
        FrontRole::Cage => wire(m, a, b, 0.22, SteelDark, Steel),
        FrontRole::GateLeaf => gate_leaf(m, a, b),
        FrontRole::Tunnel => tunnel(m, a, b),
        FrontRole::Curtain => curtain(m, a, b),
        FrontRole::Steps => steps(m, a, b, p.ramp.map_or(Vec3::Y, to_design)),
        FrontRole::Terrace => {
            m.cuboid(Concrete, a, b.with_z(b.z - 0.02));
            m.poly(Apron, &[a.with_z(b.z), Vec3::new(b.x, a.y, b.z), b, Vec3::new(a.x, b.y, b.z)], Vec3::Z);
            joints(m, a, b, 2.0);
        }
        FrontRole::FlatRoof => {
            let lip = 0.12;
            m.cuboid(Roof, a + Vec3::new(lip, lip, 0.0), b - Vec3::new(lip, lip, 0.07));
            for (lo, hi) in ring(a, b, lip) {
                m.cuboid(Trim, lo, hi);
            }
        }
        FrontRole::ShedRoof => {
            m.cuboid(Roof, a.with_z(a.z + 0.08), b);
            for (lo, hi) in ring(a, b, 0.15) {
                m.cuboid(CraneYellow, lo, hi.with_z(a.z + 0.08));
            }
            let n = ((b.x - a.x) / 2.4).round() as usize;
            for i in 1..n {
                let x = a.x + (b.x - a.x) * i as f32 / n as f32;
                m.cuboid(Steel, Vec3::new(x - 0.06, a.y + 0.15, a.z), Vec3::new(x + 0.06, b.y - 0.15, a.z + 0.08));
            }
        }
        FrontRole::Awning => {
            let l = Local::flat(a, b, None);
            let n = (l.len / 0.5).round() as usize;
            for i in 0..n {
                let (s0, s1) = (l.len * i as f32 / n as f32, l.len * (i + 1) as f32 / n as f32);
                l.cuboid(m, if i % 2 == 0 { SignCoral } else { CabWhite }, s0, 0.0, a.z, s1, l.wid, b.z);
            }
        }
        FrontRole::Post => {
            m.cuboid(Steel, a, b);
            let skirt = Vec3::new(0.012, 0.012, 0.0);
            for z in [0.2, 0.6, 1.0] {
                m.cuboid(Hazard, (a - skirt).with_z(a.z + z), (b + skirt).with_z(a.z + z + 0.2));
            }
        }
        FrontRole::Fit(f, turn) => super::fittings::draw(m, f, turn, a, b),
        FrontRole::Sign(plate) => sign(m, plate, a, b),
        FrontRole::BlankBox => {
            let l = Local::of(a, b, None);
            kit::container(m, &l, b.z - a.z, 7, Detail::Far);
        }
        FrontRole::FrameBar => m.cuboid(BoxFrame(3), a, b),
        FrontRole::Runway => {
            let y = (a.y + b.y) / 2.0;
            m.cuboid(CraneYellow, a, Vec3::new(b.x, b.y, a.z + 0.06));
            m.cuboid(CraneYellow, Vec3::new(a.x, a.y, b.z - 0.06), Vec3::new(b.x, b.y, b.z - 0.002));
            m.cuboid(CraneYellow, Vec3::new(a.x, y - 0.04, a.z + 0.06), Vec3::new(b.x, y + 0.04, b.z - 0.06));
        }
        FrontRole::HungPanel(colour) => {
            let l = Local::flat(a, b, None);
            l.cuboid(m, Box(colour), 0.06, 0.03, a.z + 0.06, l.len - 0.06, l.wid - 0.03, b.z - 0.06);
            let n = (l.len / 0.3) as usize;
            for i in 0..n {
                let s = 0.14 + (l.len - 0.28) * i as f32 / (n - 1) as f32;
                l.cuboid(m, Box(colour), s - 0.06, 0.0, a.z + 0.06, s + 0.06, l.wid, b.z - 0.06);
            }
            for z in [a.z, b.z - 0.06] {
                l.cuboid(m, BoxFrame(colour), 0.0, 0.0, z, l.len, l.wid, z + 0.06);
            }
            for s in [0.3, l.len - 0.3] {
                l.bar(m, SteelDark, (s, l.wid / 2.0, b.z), (s, l.wid / 2.0, layout::areas::CLINIC_Z.0 - 0.5), 0.04);
            }
        }
        FrontRole::BoomSection => boom(m, a, b),
        FrontRole::Trestle => {
            m.cuboid(Wood, a, Vec3::new(b.x, b.y, a.z + 0.2));
            m.cuboid(WoodDark, Vec3::new(a.x + 0.15, a.y, a.z + 0.2), Vec3::new(b.x - 0.15, b.y, b.z - 0.2));
            m.cuboid(Wood, Vec3::new(a.x, a.y, b.z - 0.2), b);
        }
        FrontRole::PitSide { along_x } => {
            m.cuboid(Concrete, a, b.with_z(b.z - 0.3));
            m.cuboid(Hazard, a.with_z(b.z - 0.3), b.with_z(b.z - 0.005));
            let l = Local::flat(a, b, Some(along_x));
            let n = (l.len / 3.0).round() as usize;
            for i in 1..n {
                let s = l.len * i as f32 / n as f32;
                l.cuboid(m, Plinth, s - 0.04, -0.01, a.z + 0.01, s + 0.04, l.wid + 0.01, b.z - 0.31);
            }
        }
        FrontRole::TunnelDoor => {
            let l = Local::flat(a, b, None);
            l.cuboid(m, SteelDark, 0.0, 0.0, a.z, l.len, l.wid - 0.04, b.z);
            let half = l.len / 2.0;
            for (s0, s1) in [(0.15, half - 0.03), (half + 0.03, l.len - 0.15)] {
                for i in 0..4 {
                    let z = a.z + 0.1 + i as f32 * 0.86;
                    l.cuboid(m, Steel, s0, l.wid - 0.04, z, s1, l.wid, z + 0.78);
                }
            }
            // light through the gap: something is lit on the other side
            l.cuboid(m, LinkGlow, half - 0.02, l.wid - 0.04, a.z + 0.1, half + 0.02, l.wid - 0.02, b.z - 0.15);
        }
        FrontRole::Cable => {
            let l = Local::flat(a, b, None);
            l.cuboid(m, Rubber, 0.0, 0.04, a.z, l.len, l.wid - 0.04, b.z);
            let mut s = 1.0;
            while s < l.len {
                l.cuboid(m, Steel, s - 0.05, 0.0, a.z, s + 0.05, l.wid, b.z + 0.012);
                s += 2.0;
            }
        }
        FrontRole::Drain => {
            let l = Local::flat(a, b, None);
            l.cuboid(m, SteelDark, 0.0, 0.0, a.z, l.len, l.wid, a.z + 0.006);
            let n = (l.len / 0.5) as usize;
            for i in 0..n {
                let s = 0.06 + i as f32 * 0.5;
                l.cuboid(m, Steel, s, 0.04, a.z, s + 0.36, l.wid - 0.04, a.z + 0.016);
            }
        }
        _ => return false,
    }
    true
}

/// The four strips round a box's edge, `w` wide, that meet without overlapping.
fn ring(a: Vec3, b: Vec3, w: f32) -> [(Vec3, Vec3); 4] {
    [
        (a, Vec3::new(b.x, a.y + w, b.z)),
        (Vec3::new(a.x, b.y - w, a.z), b),
        (Vec3::new(a.x, a.y + w, a.z), Vec3::new(a.x + w, b.y - w, b.z)),
        (Vec3::new(b.x - w, a.y + w, a.z), Vec3::new(b.x, b.y - w, b.z)),
    ]
}

/// Slab joints on a paved top.
fn joints(m: &mut ArtMesh, a: Vec3, b: Vec3, step: f32) {
    let mut x = (a.x / step).ceil() * step;
    while x < b.x - 0.1 {
        m.mark(Joint, x - 0.02, a.y + 0.1, x + 0.02, b.y - 0.1, b.z);
        x += step;
    }
    let mut y = (a.y / step).ceil() * step;
    while y < b.y - 0.1 {
        m.mark(Joint, a.x + 0.1, y - 0.02, b.x - 0.1, y + 0.02, b.z);
        y += step;
    }
}

/// How many of something `step` apart fit along `len` (at least one).
fn count(len: f32, step: f32) -> usize {
    (len / step).round().max(1.0) as usize
}

/// How far what stands proud of a wall stops short of its ends, so no two paints share a plane.
const E: f32 = 0.004;

/// A wall's piece: what reaches the ground has its base, what reaches the top of a free wall its coping.
fn wall(m: &mut ArtMesh, skin: Skin, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (len, wid, z0, z1) = (l.len, l.wid, a.z, b.z);
    let low = z0 < 0.05 && z1 - z0 > 0.6;
    match skin {
        Skin::Precast => {
            // panels slotted between posts, a coping along the top
            let top = (z1 - 0.14).max(z0);
            l.cuboid(m, Concrete, 0.0, 0.05, z0, len, wid - 0.05, top);
            l.cuboid(m, QuayCap, 0.0, 0.0, top, len, wid, z1);
            let n = count(len, 3.0);
            for i in 0..=n {
                let s = (len * i as f32 / n as f32).clamp(0.11, (len - 0.11).max(0.11));
                l.cuboid(m, Plinth, (s - 0.11).max(E), 0.0, z0 + E, (s + 0.11).min(len - E), wid, top - E);
            }
            for z in [0.9, 1.8, 2.7] {
                if z > z0 + 0.1 && z < top - 0.1 {
                    l.cuboid(m, Joint, E, 0.04, z - 0.015, len - E, wid - 0.04, z + 0.015);
                }
            }
        }
        Skin::Sheet => {
            let base = if low { z0 + 0.5 } else { z0 };
            if low {
                l.cuboid(m, Plinth, 0.0, 0.0, z0, len, wid, base);
            }
            let top = (z1 - 0.16).max(base);
            l.cuboid(m, CladdingRib, 0.0, 0.05, base, len, wid - 0.05, top);
            let n = count(len, 0.6);
            for i in 0..n {
                let s = len * (i as f32 + 0.5) / n as f32;
                let half = (len / n as f32 * 0.28).min(0.18);
                l.cuboid(m, Cladding, s - half, 0.012, base + E, s + half, wid - 0.012, top - E);
            }
            l.cuboid(m, Trim, 0.0, 0.0, top, len, wid, z1);
        }
        Skin::Retaining => {
            let top = (z1 - 0.22).max(z0);
            l.cuboid(m, Concrete, 0.0, 0.08, z0, len, wid - 0.08, top);
            l.cuboid(m, QuayCap, 0.0, 0.0, top, len, wid, z1);
            let n = count(len, 4.0);
            for i in 0..=n {
                let s = (len * i as f32 / n as f32).clamp(0.2, (len - 0.2).max(0.2));
                l.cuboid(m, Plinth, (s - 0.2).max(E), 0.0, z0 + E, (s + 0.2).min(len - E), wid, top - E);
                // weep holes with their stain between the buttresses
                let w = s + len / n as f32 / 2.0;
                if i < n && low {
                    l.cuboid(m, SteelDark, w - 0.06, 0.07, 0.7, w + 0.06, wid - 0.07, 0.82);
                    l.cuboid(m, Joint, w - 0.04, 0.072, 0.2, w + 0.04, wid - 0.072, 0.7);
                }
            }
        }
        Skin::Block => {
            let base = if low { z0 + 0.45 } else { z0 };
            if low {
                l.cuboid(m, Plinth, 0.0, 0.0, z0, len, wid, base);
            }
            l.cuboid(m, Render, 0.0, 0.015, base, len, wid - 0.015, z1);
            if low && z1 > 1.25 {
                l.cuboid(m, SignTeal, E, 0.006, 1.0, len - E, wid - 0.006, 1.12);
            }
        }
        Skin::Partition => {
            l.cuboid(m, HouseCream, 0.0, 0.01, z0 + E, len, wid - 0.01, z1 - E);
            if z1 - z0 > 0.6 {
                l.cuboid(m, Trim, E, 0.0, z0 + 2.0 * E, len - E, wid, z0 + 0.1);
            }
        }
        Skin::Insulated => {
            let base = if low { z0 + 0.25 } else { z0 };
            if low {
                l.cuboid(m, Steel, 0.0, 0.0, z0, len, wid, base);
            }
            l.cuboid(m, CabWhite, 0.0, 0.02, base, len, wid - 0.02, z1);
            let n = count(len, 1.2);
            for i in 1..n {
                let s = len * i as f32 / n as f32;
                l.cuboid(m, Steel, s - 0.02, 0.01, base + E, s + 0.02, wid - 0.01, z1 - E);
            }
            if low && z1 > 1.5 {
                l.cuboid(m, StsBlue, E, 0.004, 1.2, len - E, wid - 0.004, 1.45);
            }
        }
        Skin::Bunker => {
            // cast in lifts: the boards' lines and the tie holes
            l.cuboid(m, Concrete, 0.0, 0.0, z0, len, wid, z1);
            let mut z = (z0 / 1.1).floor() * 1.1 + 1.1;
            while z < z1 - 0.15 {
                l.cuboid(m, Joint, E, -0.004, z - 0.015, len - E, wid + 0.004, z + 0.015);
                for i in 0..count(len, 1.6) {
                    let s = 0.5 + i as f32 * 1.6;
                    if s < len - 0.2 && z + 0.6 < z1 {
                        l.cuboid(m, Plinth, s - 0.05, -0.005, z + 0.5, s + 0.05, wid + 0.005, z + 0.6);
                    }
                }
                z += 1.1;
            }
        }
        Skin::Garden => {
            let top = (z1 - 0.12).max(z0);
            l.cuboid(m, HouseCream, 0.0, 0.03, z0, len, wid - 0.03, top);
            l.cuboid(m, RoofTerracotta, 0.0, 0.0, top, len, wid, z1);
        }
    }
}

/// A palisade (pales bolted to two rails, their tops split) or a welded wire panel between posts.
fn pales(m: &mut ArtMesh, a: Vec3, b: Vec3, mesh: bool) {
    // Steel windbreak on the inside of the frame. Mesh and palings remain
    // exposed on the yard side, with a continuous panel behind them.
    let bay = Local::flat(a, b, None);
    let paint = if mesh { HullBlue } else { FencePost };
    bay.cuboid(m, paint, 0.008, 0.031, a.z + 0.012, bay.len - 0.008, 0.059, b.z - 0.012);
    let panels = count(bay.len, 2.7);
    for i in 0..panels {
        let x = bay.len * i as f32 / panels as f32;
        let end = bay.len * (i + 1) as f32 / panels as f32;
        bay.cuboid(m, Steel, x + 0.004, 0.014, a.z + 0.03, x + 0.039, 0.034, b.z - 0.01);
        bay.cuboid(
            m,
            if mesh { CabWhite } else { LineYellow },
            x + 0.04,
            0.021,
            b.z - 0.32,
            end - 0.02,
            0.032,
            b.z - 0.23,
        );
        if i % 4 == 0 {
            bay.cuboid(m, SteelDark, x + 0.15, 0.008, 1.10, x + 0.60, 0.033, 1.49);
            for j in 0..3 {
                let s = x + 0.21 + j as f32 * 0.106;
                bay.bar(m, LineYellow, (s, 0.006, 1.17), (s + 0.098, 0.006, 1.42), 0.041);
            }
        }
    }
    if mesh {
        return wire(m, a, b, 0.2, FencePost, Fence);
    }
    let l = Local::flat(a, b, None);
    let (t, h) = (l.wid / 2.0, b.z);
    let posts = count(l.len, 2.75);
    for i in 0..=posts {
        let s = (l.len * i as f32 / posts as f32).clamp(0.06, l.len - 0.06);
        l.cuboid(m, FencePost, s - 0.06, t - 0.07, a.z, s + 0.06, t + 0.07, h - 0.15);
    }
    for z in [a.z + 0.4, h - 0.5] {
        l.cuboid(m, FencePost, 0.0, t - 0.03, z, l.len, t + 0.03, z + 0.06);
    }
    let n = count(l.len, 0.24);
    for i in 0..n {
        let s = l.len * (i as f32 + 0.5) / n as f32;
        l.cuboid(m, Fence, s - 0.04, t + 0.03, a.z + 0.08, s + 0.04, t + 0.055, h - 0.1);
        for d in [-0.03, 0.03] {
            l.bar(m, Fence, (s + d * 0.4, t + 0.042, h - 0.11), (s + d, t + 0.042, h), 0.02);
        }
    }
}

/// A welded wire panel on posts: wires `step` apart, closer rails at its foot and head.
fn wire(m: &mut ArtMesh, a: Vec3, b: Vec3, step: f32, frame: Paint, wires: Paint) {
    let l = Local::flat(a, b, None);
    let t = l.wid / 2.0;
    let posts = count(l.len, 2.5);
    for i in 0..=posts {
        let s = (l.len * i as f32 / posts as f32).clamp(0.04, (l.len - 0.04).max(0.04));
        l.cuboid(m, frame, s - 0.04, t - 0.04, a.z, s + 0.04, t + 0.04, b.z);
    }
    for z in [a.z + 0.06, (a.z + b.z) / 2.0, b.z - 0.07] {
        l.cuboid(m, frame, 0.0, t - 0.025, z, l.len, t + 0.025, z + 0.05);
    }
    let n = count(l.len, step);
    for i in 0..n {
        let s = l.len * (i as f32 + 0.5) / n as f32;
        l.cuboid(m, wires, s - 0.009, t - 0.009, a.z + 0.1, s + 0.009, t + 0.009, b.z - 0.05);
    }
    let rows = count(b.z - a.z - 0.2, step * 1.6);
    for i in 1..rows {
        let z = a.z + 0.1 + (b.z - a.z - 0.2) * i as f32 / rows as f32;
        l.cuboid(m, wires, 0.0, t - 0.007, z - 0.009, l.len, t + 0.007, z + 0.009);
    }
}

fn gate_leaf(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (t, h) = (l.wid / 2.0, b.z);
    l.cuboid(m, SteelDark, 0., t - 0.08, a.z, l.len, t - 0.061, h);
    for z in [a.z + 0.14, h - 0.1] {
        l.cuboid(m, CraneYellow, 0.1, t - 0.05, z, l.len - 0.1, t + 0.05, z + 0.1);
    }
    for s in [0.0, l.len / 2.0 - 0.05, l.len - 0.1] {
        l.cuboid(m, CraneYellow, s, t - 0.05, a.z + 0.14, s + 0.1, t + 0.05, h);
    }
    let n = count(l.len, 0.2);
    for i in 1..n {
        let s = l.len * i as f32 / n as f32;
        l.cuboid(m, Steel, s - 0.015, t - 0.015, a.z + 0.24, s + 0.015, t + 0.015, h - 0.1);
    }
    l.cuboid(m, Hazard, 0.12, t - 0.04, 0.9, l.len - 0.12, t + 0.04, 1.2);
    for s in [0.5, l.len - 0.5] {
        l.drum(m, SteelDark, s, a.z + 0.08, t - 0.04, t + 0.04, 0.08, 8);
    }
}

/// The scanner over the road: two thick sides and a roof, hazard edges at both mouths.
fn tunnel(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let side = a.z < 0.1;
    let base = if side { 0.5 } else { a.z };
    if side {
        m.cuboid(Plinth, a, b.with_z(base));
    }
    let top = if side { b.z } else { b.z - 0.35 };
    m.cuboid(CabWhite, Vec3::new(a.x + 0.3, a.y, base), Vec3::new(b.x - 0.3, b.y, top));
    if !side {
        m.cuboid(SignTeal, Vec3::new(a.x + 0.3, a.y, top), Vec3::new(b.x - 0.3, b.y, b.z));
        for x in [a.x, b.x - 0.3] {
            m.cuboid(SignTeal, Vec3::new(x, a.y, a.z), Vec3::new(x + 0.3, b.y, b.z));
            // three lamps over each lane
            for y in [a.y + 9.2, a.y + 14.4] {
                for (i, c) in [TailRed, LineYellow, SignTeal].into_iter().enumerate() {
                    let y = y + 0.5 * i as f32;
                    m.cuboid(
                        SteelDark,
                        Vec3::new(x - 0.05, y - 0.22, a.z + 0.5),
                        Vec3::new(x + 0.35, y + 0.22, a.z + 1.0),
                    );
                    m.cuboid(c, Vec3::new(x - 0.07, y - 0.14, a.z + 0.6), Vec3::new(x + 0.37, y + 0.14, a.z + 0.9));
                }
            }
        }
        return;
    }
    for x in [a.x, b.x - 0.3] {
        m.cuboid(Hazard, Vec3::new(x, a.y, base), Vec3::new(x + 0.3, b.y, 2.6));
        m.cuboid(CabWhite, Vec3::new(x, a.y, 2.6), Vec3::new(x + 0.3, b.y, b.z));
    }
    // the wide side is the operators' room: its door and window at each end
    if b.y - a.y > 3.0 {
        for x in [a.x - 0.02, b.x - 0.02] {
            m.cuboid(Glass, Vec3::new(x, a.y + 2.6, 3.0), Vec3::new(x + 0.04, b.y - 1.0, 4.2));
            m.cuboid(Door, Vec3::new(x, a.y + 1.0, 0.01), Vec3::new(x + 0.04, a.y + 2.1, 2.3));
        }
    }
}

/// A strip curtain: rubber strips, every other one behind, hazard strips at the lanes' edges.
fn curtain(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let n = count(l.len, 0.34);
    let w = l.len / n as f32;
    for i in 0..n {
        let s = w * i as f32;
        let (t0, t1) = if i % 2 == 0 { (0.02, 0.06) } else { (l.wid - 0.06, l.wid - 0.02) };
        let foot = a.z + 0.06 + 0.1 * hash01(i as f32, a.x, 2);
        let paint = if i % 7 == 3 { Hazard } else { Rubber };
        l.cuboid(m, paint, (s - 0.04).max(0.0), t0, foot, (s + w + 0.04).min(l.len), t1, b.z);
    }
}

/// Concrete steps on a sloped slab: each tread's middle lies on the slope.
fn steps(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Vec3) {
    let along_x = rise.x.abs() > 0.5;
    let mut l = Local::flat(a, b, Some(along_x));
    l.flip = rise.x + rise.y < 0.0;
    let h = b.z - a.z;
    let n = count(h, 0.18);
    let run = l.len / n as f32;
    for i in 0..n {
        let (s0, z) = (run * i as f32, a.z + h * (i as f32 + 0.5) / n as f32);
        l.cuboid(m, Concrete, s0, 0.0, a.z - 0.1, s0 + run, l.wid, z - 0.04);
        l.cuboid(m, QuayCap, s0, 0.0, z - 0.04, s0 + run, l.wid, z);
    }
    if l.wid > 4.0 {
        // a hand rail down the middle
        let (t, up) = (l.wid / 2.0, 0.95);
        l.bar(m, SteelDark, (0.1, t, a.z + up), (l.len - 0.1, t, b.z + up), 0.06);
        for i in 0..=3 {
            let s = 0.1 + (l.len - 0.2) * i as f32 / 3.0;
            let z = a.z + h * s / l.len;
            l.bar(m, SteelDark, (s, t, z - 0.05), (s, t, z + up), 0.05);
        }
    }
}

/// The spare boom: two girders side by side, plated over, its stiffeners and its hinge plates.
fn boom(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    l.cuboid(m, StsBlue, 0.3, 0.06, a.z + 0.06, l.len - 0.3, l.wid - 0.06, b.z - 0.06);
    let n = count(l.len, 2.0);
    for i in 0..=n {
        let s = (l.len * i as f32 / n as f32).clamp(0.15, l.len - 0.15);
        let paint = if i == 0 || i == n { Hazard } else { StsBlue };
        l.cuboid(m, paint, s - 0.15, 0.0, a.z, s + 0.15, l.wid, b.z);
    }
    for t in [0.02, l.wid - 0.06] {
        for (s, w) in [(4.4, 1.4), (14.4, 1.4)] {
            l.cuboid(m, CabWhite, s - w, t, a.z + 0.9, s + w, t + 0.04, a.z + 1.5);
        }
    }
}

// ---------------------------------------------------------------------------------------------- signs

/// A sign's plate: `s` (0 to 1 along it) and `z` (0 to 1 up it), drawn on both its faces.
struct Panel<'a> {
    m: &'a mut ArtMesh,
    l: Local,
    z: (f32, f32),
}

impl Panel<'_> {
    /// The square the picture is drawn in: its middle and half its side.
    fn at(&self, u: f32, v: f32) -> (f32, f32) {
        let h = self.z.1 - self.z.0;
        let r = h.min(self.l.len) * 0.42;
        (self.l.len / 2.0 + u * r, (self.z.0 + self.z.1) / 2.0 + v * r)
    }

    fn rect(&mut self, paint: Paint, u0: f32, v0: f32, u1: f32, v1: f32) {
        let (a, b) = (self.at(u0, v0), self.at(u1, v1));
        self.l.cuboid(self.m, paint, a.0, -0.02, a.1, b.0, self.l.wid + 0.02, b.1);
    }

    fn stroke(&mut self, paint: Paint, a: (f32, f32), b: (f32, f32)) {
        let (a, b) = (self.at(a.0, a.1), self.at(b.0, b.1));
        let w = ((self.z.1 - self.z.0) * 0.07).clamp(0.05, 0.14);
        for t in [0.0, self.l.wid] {
            self.l.bar(self.m, paint, (a.0, t, a.1), (b.0, t, b.1), w.min(0.07));
            let d = w * 0.4;
            self.l.bar(self.m, paint, (a.0 + d, t, a.1), (b.0 + d, t, b.1), w.min(0.07));
        }
    }

    fn ring(&mut self, paint: Paint, r: (f32, f32)) {
        let at = |i: i32| {
            let t = i as f32 * std::f32::consts::TAU / 12.0;
            (r.0 * t.cos(), r.1 * t.sin())
        };
        for i in 0..12 {
            self.stroke(paint, at(i), at(i + 1));
        }
    }
}

/// A sign: its building's colour, a frame and a picture (no letters anywhere on the map).
fn sign(m: &mut ArtMesh, plate: Plate, a: Vec3, b: Vec3) {
    let l = Local::flat(a, b, None);
    let (back, ink) = match plate {
        Plate::Canteen => (SignCoral, CabWhite),
        Plate::Lockers | Plate::Freight | Plate::Lashers => (SignTeal, CabWhite),
        Plate::Danger => (LineYellow, SteelDark),
        Plate::Workshop => (CraneYellow, SteelDark),
        Plate::Zero => (Plinth, CabWhite),
        Plate::Cold => (StsBlue, CabWhite),
        Plate::Clinic => (CabWhite, SignCoral),
        Plate::Customs => (SignCoral, CabWhite),
        Plate::HarbourMaster => (HullBlue, CabWhite),
    };
    l.cuboid(m, back, 0.05, 0.01, a.z + 0.05, l.len - 0.05, l.wid - 0.01, b.z - 0.05);
    for z in [a.z, b.z - 0.05] {
        l.cuboid(m, SteelDark, 0.0, 0.0, z, l.len, l.wid, z + 0.05);
    }
    for s in [0.0, l.len - 0.05] {
        l.cuboid(m, SteelDark, s, 0.0, a.z + 0.05, s + 0.05, l.wid, b.z - 0.05);
    }
    // a stripe either side of the picture on the long ones
    let side = l.len / (b.z - a.z);
    if side > 2.0 {
        let h = b.z - a.z;
        for (s0, s1) in [(0.25, l.len / 2.0 - h * 0.6), (l.len / 2.0 + h * 0.6, l.len - 0.25)] {
            if s1 > s0 + 0.1 {
                for v in [0.36, 0.56] {
                    l.cuboid(m, ink, s0, -0.005, a.z + h * v, s1, l.wid + 0.005, a.z + h * (v + 0.08));
                }
            }
        }
    }
    let mut p = Panel { m, l, z: (a.z, b.z) };
    match plate {
        // a steaming mug
        Plate::Canteen => {
            p.rect(ink, -0.5, -0.8, 0.4, 0.15);
            p.stroke(ink, (0.4, 0.0), (0.75, -0.1));
            p.stroke(ink, (0.75, -0.1), (0.72, -0.5));
            p.stroke(ink, (0.72, -0.5), (0.4, -0.6));
            for u in [-0.3, 0.1] {
                p.stroke(ink, (u, 0.35), (u + 0.12, 0.6));
                p.stroke(ink, (u + 0.12, 0.6), (u, 0.85));
            }
        }
        // a coat on a hook
        Plate::Lockers => {
            p.stroke(ink, (0.0, 0.85), (0.0, 0.5));
            p.stroke(ink, (0.0, 0.5), (-0.7, 0.1));
            p.stroke(ink, (0.0, 0.5), (0.7, 0.1));
            p.rect(ink, -0.4, -0.85, 0.4, 0.1);
        }
        // the bolt
        Plate::Danger => {
            p.stroke(ink, (0.25, 0.85), (-0.3, 0.0));
            p.stroke(ink, (-0.3, 0.0), (0.3, 0.1));
            p.stroke(ink, (0.3, 0.1), (-0.25, -0.85));
        }
        // a spanner across a hammer
        Plate::Workshop => {
            p.stroke(ink, (-0.6, -0.7), (0.5, 0.5));
            p.stroke(ink, (0.5, 0.5), (0.4, 0.85));
            p.stroke(ink, (0.5, 0.5), (0.85, 0.4));
            p.stroke(ink, (0.6, -0.7), (-0.45, 0.45));
            p.stroke(ink, (-0.8, 0.3), (-0.2, 0.85));
        }
        // crossed lashing rods on a box
        Plate::Lashers => {
            p.ring(ink, (0.9, 0.9));
            p.stroke(ink, (-0.55, -0.55), (0.55, 0.55));
            p.stroke(ink, (0.55, -0.55), (-0.55, 0.55));
        }
        // a nought, painted over once already
        Plate::Zero => {
            p.ring(ink, (0.55, 0.9));
            p.rect(Concrete, -0.9, -0.2, 0.2, 0.0);
        }
        Plate::Cold => {
            for (x, y) in [(0.0, 0.9), (0.78, 0.45), (0.78, -0.45)] {
                p.stroke(ink, (-x, -y), (x, y));
            }
            for (x, y) in [(0.0, 0.6), (0.0, -0.6)] {
                p.stroke(ink, (x, y), (-0.25, y * 1.45));
                p.stroke(ink, (x, y), (0.25, y * 1.45));
            }
        }
        // a box with a cross on it
        Plate::Clinic => {
            p.rect(ink, -0.22, -0.8, 0.22, 0.8);
            p.rect(ink, -0.8, -0.22, 0.8, 0.22);
        }
        Plate::Freight => {
            p.rect(ink, -0.75, -0.7, -0.05, 0.0);
            p.stroke(ink, (-0.6, 0.45), (0.8, 0.45));
            p.stroke(ink, (0.45, 0.8), (0.8, 0.45));
            p.stroke(ink, (0.45, 0.1), (0.8, 0.45));
        }
        // the seal: a ring, a key in it
        Plate::Customs => {
            p.ring(ink, (0.9, 0.9));
            p.rect(ink, -0.25, 0.1, 0.25, 0.5);
            p.stroke(ink, (0.0, 0.1), (0.0, -0.6));
            p.stroke(ink, (0.0, -0.55), (0.3, -0.55));
            p.stroke(ink, (0.0, -0.25), (0.25, -0.25));
        }
        // an anchor
        Plate::HarbourMaster => {
            p.stroke(ink, (0.0, 0.75), (0.0, -0.8));
            p.stroke(ink, (-0.4, 0.45), (0.4, 0.45));
            p.stroke(ink, (0.0, -0.8), (-0.7, -0.3));
            p.stroke(ink, (0.0, -0.8), (0.7, -0.3));
            p.rect(ink, -0.14, 0.7, 0.14, 0.95);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the lamps

/// How a lamp in one of the new rooms burns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    /// A tube in an office, a canteen: warm white.
    Warm,
    /// A cold store's or a ship's: blue white.
    Cold,
    /// An emergency lamp: the only one left on.
    Red,
}

/// The new rooms' lamps: each the middle of a fitting hung that high, and how it burns.
pub fn room_lamps() -> Vec<(Vec3, Glow)> {
    use Glow::*;
    let v = Vec3::new;
    vec![
        // the canteen and its kitchen
        (v(112.5, -28.0, 3.9), Warm),
        (v(122.5, -28.0, 3.9), Warm),
        (v(115.0, -34.2, 3.9), Warm),
        // the changing rooms and the showers
        (v(116.0, -46.6, 3.5), Warm),
        (v(112.0, -52.7, 3.5), Cold),
        (v(121.0, -52.7, 3.5), Warm),
        (v(160.6, -54.5, 3.1), Red),
        // the Backreach
        (v(178.5, 19.5, 6.9), Warm),
        (v(190.0, 19.5, 6.9), Warm),
        (v(220.5, 14.5, 3.1), Warm),
        // Berth 0
        (v(266.0, 50.0, 5.9), Cold),
        (v(276.5, 49.5, 5.9), Red),
        (v(280.5, 45.2, -1.2), Cold),
        // the Cold Row
        (v(150.1, 30.0, 3.3), Cold),
        (v(150.1, 39.4, 3.3), Cold),
        // the harbour master's, the gate office, customs
        (v(40.9, -22.6, 2.7), Warm),
        (v(40.9, -22.6, 5.9), Warm),
        (v(64.4, -20.4, 2.9), Warm),
        (v(93.6, -22.3, 2.9), Warm),
        // the ship's lower hold: the engine's emergency lamps, somebody's work light over the cargo
        (v(178.0, 75.4, 7.1), Red),
        (v(187.0, 88.0, 7.1), Red),
        (v(202.0, 78.0, 11.4), Cold),
        (v(184.5, 90.3, 10.4), Warm),
        (v(174.0, 80.0, 7.1), Warm),
        (v(183.0, 70.6, 7.1), Warm),
        (v(191.9, 80.0, 7.1), Cold),
        (v(196.1, 70.6, 7.1), Cold),
        (v(196.1, 84.0, 7.1), Cold),
        (v(202.4, 89.4, 7.1), Cold),
        (v(207.4, 72.0, 7.1), Cold),
        // The unlogged reefer transfer, with a red backup over the bypass.
        (v(172.6, 73.0, 15.30), Cold),
        (v(177.5, 73.0, 15.30), Cold),
        (v(192.1, 88.0, 7.05), Red),
        // the bosun's store
        (v(192.0, 82.0, 14.7), Warm),
        // the town's houses: left burning
        (v(43.0, -87.0, 6.5), Warm),
        (v(54.2, -87.0, 6.5), Warm),
        (v(65.4, -87.0, 6.5), Warm),
    ]
}

/// A lamp's fitting: a tube under a tray, or a bulkhead lamp in its cage.
pub fn lamp(m: &mut ArtMesh, at: Vec3, glow: Glow) {
    if glow == Glow::Red {
        m.prism(SteelDark, at + Vec3::Z * 0.1, at + Vec3::Z * 0.25, 0.17, 10);
        m.prism(TailRed, at - Vec3::Z * 0.06, at + Vec3::Z * 0.1, 0.12, 10);
        return;
    }
    m.cuboid(CabWhite, at + Vec3::new(-0.7, -0.13, 0.08), at + Vec3::new(0.7, 0.13, 0.16));
    m.cuboid(Lamp, at + Vec3::new(-0.64, -0.06, 0.02), at + Vec3::new(0.64, 0.06, 0.08));
    for x in [-0.5, 0.5] {
        m.bar(SteelDark, at + Vec3::new(x, 0.0, 0.16), at + Vec3::new(x, 0.0, 0.42), 0.03);
    }
}

// ---------------------------------------------------------------------------------------------- marks on the ground

/// The paint on the new floors, and the frames inside the ship's hold.
pub fn markings(m: &mut ArtMesh) {
    // the staff car park's bays, its way in
    for y in [-45.5, -42.8, -40.1, -37.4, -34.7, -32.0, -29.3, -26.6, -23.9] {
        m.mark(LineWhite, 131.6, y - 0.05, 136.6, y + 0.05, 0.0);
        m.mark(LineWhite, 157.6, y - 0.05, 162.6, y + 0.05, 0.0);
    }
    for (x, y) in [(139.4, -24.0), (143.6, -24.0)] {
        m.mark(LineWhite, x, y, x + 0.16, y + 3.0, 0.0);
    }
    m.mark(LineWhite, 137.4, -18.9, 146.6, -18.6, 0.0);
    // the substation's keep-clear line and the canteen's queue
    m.outline(LineYellow, 144.9, -58.4, 154.3, -55.0, 0.12, 0.0);
    // the Backreach's lanes and the bay the spare boom lies in
    m.outline(LineYellow, 199.2, 28.6, 224.8, 32.6, 0.14, 0.0);
    m.outline(LineWhite, 177.4, 33.4, 191.0, 38.8, 0.12, 0.0);
    for x in [167.0, 192.0] {
        let mut y = 12.0;
        while y < 42.0 && x < 170.0 {
            m.mark(LineYellow, x, y, x + 0.12, y + 2.0, 0.0);
            y += 4.0;
        }
    }
    let mut x = 168.0;
    while x < 254.0 {
        m.mark(LineWhite, x, 41.3, x + 2.4, 41.42, 0.0);
        x += 5.0;
    }
    // the workshop: its two repair bays and a walkway between them
    m.outline(LineYellow, 176.6, 16.8, 183.6, 20.1, 0.1, 0.0);
    m.outline(LineYellow, 186.6, 18.0, 190.6, 20.0, 0.1, 0.0);
    // freight: the sorting line's clear strip, the bays' colours
    for y in [-37.0, -34.6] {
        m.mark(SignTeal, 17.6, y - 0.05, 38.0, y + 0.05, 0.0);
    }
    // customs: the line nobody crosses without a stamp, the cages' aisle
    m.mark(TailRed, 60.4, -23.4, 68.8, -23.28, 0.0);
    for y in [-34.8, -35.1] {
        m.mark(SignCoral, 66.6, y, 85.4, y + 0.1, 0.0);
    }
    // the yard's own stripe, on past Berth 0
    m.mark(LineYellow, 256.0, layout::QUAY_EDGE - 0.45, 287.6, layout::QUAY_EDGE - 0.15, 0.0);
    // the crane rails: the sea leg's to the quay's end, the land leg's in under the blockhouse's door
    kit::crane_rail(m, 256.4, 287.0, layout::STS_RAILS.1, 1.5);
    kit::crane_rail(m, 256.05, 262.7, layout::STS_RAILS.0, 1.5);
    for x in [272.4, 275.0] {
        rail_along_y(m, x, 46.0, 55.4, 0.6, layout::areas::PIT_Z);
    }
}

/// The kit's lining of the ship's hold: white over a blue foot on both its decks, and its frames.
pub(super) fn hold_lining(m: &mut ArtMesh) {
    for (lo, hi) in [(layout::LOWER_Z + 1.0, 7.46), (layout::HOLD_Z + 1.0, 11.6)] {
        for (a, b) in [
            (Vec3::new(172.02, 67.5, lo), Vec3::new(208.98, 67.516, hi)),
            (Vec3::new(172.02, 92.484, lo), Vec3::new(208.98, 92.5, hi)),
            (Vec3::new(172.0, 67.52, lo), Vec3::new(172.016, 92.48, hi)),
            (Vec3::new(208.984, 67.52, lo), Vec3::new(209.0, 92.48, hi)),
        ] {
            m.cuboid(ShipWhite, a, b);
        }
    }
    // the hold's frames, rising from its floor to the weather deck
    let (z0, z1) = (layout::LOWER_Z, layout::DECK_Z - 0.35);
    let mut x = 174.35;
    while x < 208.5 {
        if !(193.0..195.0).contains(&x) {
            for (y0, y1) in [(67.53, 67.65), (92.35, 92.47)] {
                m.cuboid(Steel, Vec3::new(x - 0.1, y0, z0), Vec3::new(x + 0.1, y1, z1));
            }
        }
        x += 2.9;
    }
}
