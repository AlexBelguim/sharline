//! The halls' insides, Harbour's warehouse way (MAP.md 12, "the plant kit"): what makes a big shed read as a working
//! building rather than a box. The Turbine Hall gets its roof trusses and purlins, high-bay lamps under them, sodium
//! wall lamps, steel pilasters with the crane rail's corbels, the crane's end trucks, cab and hazard bands, ribs,
//! hatches and ladders on the turbine sets, the penstocks' flanges on the dam's face, pipe runs and a cable tray, the
//! control gallery's screens and buttons, and walkway lines on its floor. The Core Hall gets a poured floor with its
//! joints and walkways, a concrete lining with pilasters on the rock walls to the balcony's height, lamps hung from
//! the dome, the reactor's glowing ports and the coil housings' windows.
//!
//! Nothing here stands where a player walks: what reaches the floor stands a few centimetres proud of a wall or of a
//! collision piece, everything else is overhead (above 8 m in the Turbine Hall, the lamps' cables aside).

use super::dress::{Frame, bar_tiled};
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use std::f32::consts::TAU;
use vetf_map_hollow_sun::data::HollowSunData;
use vetf_map_hollow_sun::places::{HALL, HALL_FLOOR, HALL_ROOF, RING, WELLS};

pub fn dressing(m: &mut ArtMesh) {
    turbine_hall(m);
    core_hall(m);
}

/// A lamp hung from `top` at (x, y, z): its cable or rod, a shade, the lit disc under it.
fn hung_lamp(m: &mut ArtMesh, p: Vec3, top: f32, r: f32) {
    m.frustum(Paint::SteelDark, p + Vec3::Z * 0.05, p + Vec3::Z * 0.5, r, r * 0.4, 8);
    m.prism(Paint::Lamp, p, p + Vec3::Z * 0.05, r * 0.82, 8);
    if top > p.z + 0.55 {
        bar_tiled(m, Paint::SteelDark, p + Vec3::Z * 0.5, Vec3::new(p.x, p.y, top), 0.04);
    }
}

/// A wall lamp on a face at `p` (the wall's surface), sticking out along `out`.
fn wall_lamp(m: &mut ArtMesh, p: Vec3, out: Vec2) {
    let f = Frame::centred(p.truncate() + out * 0.4, out, 0.8, 0.5);
    // the arm's box, its lit underside
    f.obox(m, Paint::SteelDark, 0.0, 0.0, p.z, 0.8, 0.5, p.z + 0.22);
    f.obox(m, Paint::Lamp, 0.15, 0.05, p.z - 0.04, 0.75, 0.45, p.z);
    f.obox(m, Paint::SteelDark, -0.02, 0.1, p.z - 0.25, 0.04, 0.4, p.z + 0.4);
}

// ---------------------------------------------------------------------------------------------- the Turbine Hall

fn turbine_hall(m: &mut ArtMesh) {
    let [x0, y0, x1, y1] = HALL;
    let (yi0, yi1) = (y0 + 0.5, y1);
    let f = HALL_FLOOR;
    let roof = HALL_ROOF;
    // the holes in the south wall (doors and windows): no pilaster over them below their head
    let south_holes =
        [(516.0, 522.0, f + 4.5), (536.0, 540.0, f + 5.0), (568.0, 572.0, f + 5.0), (580.0, 586.0, f + 4.5)];
    // the trusses, every 10 m, each over a pilaster on the south wall
    let mut x = x0 + 5.0;
    while x < x1 - 2.0 {
        // (its end a hand short of the north wall's roof trim, whose face lies at the wall)
        truss(m, x, yi0, yi1 - 0.04, roof - 2.0, roof - 0.02);
        // the pilaster: an H column's flange a hand proud of the wall, from the floor (or a hole's head) to the roof
        let foot = south_holes.iter().find(|h| x > h.0 - 0.5 && x < h.1 + 0.5).map_or(f, |h| h.2 + 0.4);
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.22, yi0, foot), Vec3::new(x + 0.22, yi0 + 0.12, roof - 0.02));
        // the crane rail's corbel under it
        m.wedge(Paint::SteelDark, Vec3::new(x - 0.2, yi0, 12.6), Vec3::new(x + 0.2, yi0 + 0.8, 14.0), Vec3::NEG_Y);
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.25, yi0, 13.85), Vec3::new(x + 0.25, yi0 + 0.82, 13.99));
        x += 10.0;
    }
    // purlins along the hall under the roof
    for y in [yi0 + 3.0, 679.0, 686.25, 694.0, yi1 - 3.0] {
        bar_tiled(m, Paint::Steel, Vec3::new(x0 + 0.5, y, roof - 0.12), Vec3::new(x1 - 0.5, y, roof - 0.12), 0.2);
    }
    // the lamps (hollow_sun.ron `art.hall_lamps`: the high bays hang from the roof, the wall lamps stand out of the
    // south wall and the west one)
    for set in &HollowSunData::get().art.hall_lamps {
        for &(x, y, z) in &set.spots {
            let p = Vec3::new(x, y, z);
            let inside = x > x0 && x < x1 && y > y0 && y < y1 && z < roof;
            if !inside {
                continue;
            }
            if set.name.contains("wall") {
                if (y - yi0).abs() < 1.5 {
                    wall_lamp(m, Vec3::new(x, yi0, z), Vec2::Y);
                } else {
                    wall_lamp(m, Vec3::new(x0 + 0.5, y, z), Vec2::X);
                }
            } else {
                hung_lamp(m, p, roof - 0.2, 0.55);
            }
        }
    }
    // the cable tray along the south wall, and two pipes along the dam's face, on brackets
    m.cuboid(Paint::SteelDark, Vec3::new(x0 + 0.5, yi0, 11.4), Vec3::new(x1 - 0.5, yi0 + 0.5, 11.48));
    m.cuboid(Paint::SteelDark, Vec3::new(x0 + 0.5, yi0 + 0.46, 11.48), Vec3::new(x1 - 0.5, yi0 + 0.5, 11.62));
    let mut x = x0 + 2.0;
    while x < 589.0 {
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.08, yi1 - 0.9, 10.4), Vec3::new(x + 0.08, yi1, 10.5));
        x += 6.0;
    }
    for (z, r, paint) in [(10.85, 0.32, Paint::PlantTeal), (11.65, 0.24, Paint::Steel)] {
        let y = yi1 - 0.5;
        let mut a = x0 + 0.5;
        while a < 589.0 {
            let b = (a + 8.0).min(589.0);
            m.prism(paint, Vec3::new(a, y, z), Vec3::new(b, y, z), r, 10);
            a = b;
        }
    }
    // the crane
    crane(m, yi0, yi1);
    // the turbine sets
    for x in [522.0, 546.0, 570.0] {
        turbine(m, Vec2::new(x, 687.0), f);
        // the penstock's end on the dam's face behind it
        let c = Vec3::new(x, yi1, 6.0);
        m.prism(Paint::SteelDark, c, c - Vec3::Y * 0.18, 1.7, 16);
        m.prism(Paint::Steel, c - Vec3::Y * 0.18, c - Vec3::Y * 0.3, 1.25, 16);
        m.prism(Paint::SteelDark, c - Vec3::Y * 0.3, c - Vec3::Y * 0.36, 0.5, 10);
    }
    // the control gallery's consoles: screens on their backs, buttons on their desks
    let (cx, gz) = (x0 + 1.0, f + 4.3);
    for k in 0..4 {
        let (ya, yb) = (686.3 + k as f32 * 2.4, 686.3 + k as f32 * 2.4 + 2.1);
        m.cuboid(Paint::CoreGlow, Vec3::new(cx + 0.4, ya, gz + 1.12), Vec3::new(cx + 0.42, yb, gz + 1.72));
        for (j, paint) in [Paint::Lamp, Paint::TailRed, Paint::Grass, Paint::Lamp].into_iter().enumerate() {
            let y = ya + 0.3 + j as f32 * 0.45;
            m.cuboid(paint, Vec3::new(cx + 0.7, y, gz + 1.0), Vec3::new(cx + 0.85, y + 0.15, gz + 1.03));
        }
    }
    // walkway lines on the floor, clear of the stairwells, and hazard bands round the wells
    for y in [681.6, 694.4] {
        let mut a = x0 + 1.0;
        for w in WELLS {
            if y > w[1] - 0.3 && y < w[3] + 0.3 {
                m.mark(Paint::LineYellow, a, y - 0.06, w[0] - 0.5, y + 0.06, f);
                a = w[2] + 0.5;
            }
        }
        m.mark(Paint::LineYellow, a, y - 0.06, x1 - 1.0, y + 0.06, f);
    }
    for w in WELLS {
        let b = 0.3;
        m.mark(Paint::Hazard, w[0] - b, w[1] - b, w[2], w[1], f);
        m.mark(Paint::Hazard, w[0] - b, w[3], w[2], w[3] + b, f);
        m.mark(Paint::Hazard, w[0] - b, w[1], w[0], w[3], f);
    }
}

/// A roof truss across the hall at `x`: chords, posts and diagonals.
fn truss(m: &mut ArtMesh, x: f32, ya: f32, yb: f32, z0: f32, z1: f32) {
    let w = 0.16;
    bar_tiled(m, Paint::SteelDark, Vec3::new(x, ya, z0 + w / 2.0), Vec3::new(x, yb, z0 + w / 2.0), w);
    bar_tiled(m, Paint::SteelDark, Vec3::new(x, ya, z1 - w / 2.0), Vec3::new(x, yb, z1 - w / 2.0), w);
    let n = ((yb - ya) / 2.4).round().max(2.0) as usize;
    for k in 0..=n {
        let y = ya + (yb - ya) * k as f32 / n as f32;
        m.bar(Paint::SteelDark, Vec3::new(x, y, z0 + w), Vec3::new(x, y, z1 - w), 0.1);
        if k < n {
            let y2 = ya + (yb - ya) * (k + 1) as f32 / n as f32;
            let (a, b) = if k % 2 == 0 { (z0 + w, z1 - w) } else { (z1 - w, z0 + w) };
            m.bar(Paint::Steel, Vec3::new(x, y, a), Vec3::new(x, y2, b), 0.08);
        }
    }
}

/// The crane's bridge dressing (the bridge, the trolley and the hook are the layout's): end trucks on the rails, a
/// hazard band along both girders, the cab under the south end, the hook's ropes.
fn crane(m: &mut ArtMesh, ya: f32, yb: f32) {
    let rail_z = 14.0;
    let (bx0, bx1) = (538.5, 541.5);
    let top = rail_z + 2.0;
    for (a, b) in [(ya + 0.1, ya + 1.9), (yb - 1.9, yb - 0.1)] {
        m.cuboid(Paint::SteelDark, Vec3::new(bx0 - 0.7, a, rail_z + 0.83), Vec3::new(bx1 + 0.7, b, rail_z + 1.7));
        for x in [bx0 - 0.4, bx1 + 0.4] {
            let c = Vec3::new(x, (a + b) / 2.0, rail_z + 1.05);
            m.prism(Paint::Steel, c - Vec3::X * 0.06, c + Vec3::X * 0.06, 0.3, 10);
        }
    }
    for (xa, xb) in [(bx0 - 0.03, bx0), (bx1, bx1 + 0.03)] {
        m.cuboid(Paint::Hazard, Vec3::new(xa, ya + 2.0, top - 0.55), Vec3::new(xb, yb - 2.0, top - 0.3));
    }
    // the cab, hung under the bridge near the south wall, its windows round
    let (cy0, cy1) = (ya + 3.0, ya + 5.2);
    m.cuboid(Paint::CabWhite, Vec3::new(bx0 + 0.3, cy0, rail_z - 1.9), Vec3::new(bx1 - 0.3, cy1, rail_z + 0.8));
    m.cuboid(
        Paint::Glass,
        Vec3::new(bx0 + 0.27, cy0 + 0.2, rail_z - 1.0),
        Vec3::new(bx1 - 0.27, cy1 - 0.2, rail_z - 0.1),
    );
    m.cuboid(Paint::Glass, Vec3::new(bx0 + 0.5, cy1, rail_z - 1.0), Vec3::new(bx1 - 0.5, cy1 + 0.03, rail_z - 0.1));
    // the hook's ropes beside the layout's shaft
    for dx in [-0.3, 0.3] {
        bar_tiled(
            m,
            Paint::SteelDark,
            Vec3::new(540.0 + dx, 686.5, 9.5),
            Vec3::new(540.0 + dx, 686.5, rail_z + 2.0),
            0.05,
        );
    }
}

/// A turbine set's dressing over the layout's drums (housing r 4 from `f` + 1.2 to + 5, its band, cap and exciter):
/// ribs round the housing, a flange at its top, a hatch and a name plate, a ladder up its east side.
fn turbine(m: &mut ArtMesh, c: Vec2, f: f32) {
    let (za, zb) = (f + 1.2, f + 5.0);
    let n = 20;
    let apothem = 4.0 * (std::f32::consts::PI / n as f32).cos();
    for k in 0..n {
        // every other face but the east one (the ladder's)
        if k % 2 == 1 || k == 0 {
            continue;
        }
        let a = k as f32 / n as f32 * TAU;
        let d = Vec2::new(a.cos(), a.sin());
        let fr = Frame::centred(c + d * (apothem + 0.03), d, 0.08, 0.14);
        for (z0, z1) in [(za + 0.05, f + 3.6), (f + 4.2, zb - 0.05)] {
            fr.obox(m, Paint::SteelDark, 0.0, 0.0, z0, 0.08, 0.14, z1);
        }
    }
    m.prism(Paint::SteelDark, c.extend(zb - 0.12), c.extend(zb + 0.02), 4.08, n as u32);
    // the hatch on the south face (the face straight south)
    let ys = c.y - apothem;
    m.cuboid(Paint::SteelDark, Vec3::new(c.x - 0.5, ys - 0.04, za + 0.4), Vec3::new(c.x + 0.5, ys + 0.01, za + 1.9));
    // the ladder up the east side (on the face straight east)
    let x = c.x + apothem;
    for y in [c.y - 0.25, c.y + 0.25] {
        m.cuboid(Paint::CraneYellow, Vec3::new(x, y - 0.03, za), Vec3::new(x + 0.2, y + 0.03, zb + 0.9));
    }
    let mut z = za + 0.3;
    while z < zb {
        m.cuboid(Paint::CraneYellow, Vec3::new(x + 0.08, c.y - 0.22, z), Vec3::new(x + 0.13, c.y + 0.22, z + 0.04));
        z += 0.3;
    }
}

// ---------------------------------------------------------------------------------------------- the Core Hall

/// The Core Hall's box (the hole's walls) and floor.
const CORE: [f32; 4] = [700.0, 688.0, 756.0, 744.0];
const CORE_FLOOR: f32 = 30.0;
/// The lining's top: the balcony's rail height.
const LINING_TOP: f32 = 42.0;

fn core_hall(m: &mut ArtMesh) {
    let [x0, y0, x1, y1] = CORE;
    let f = CORE_FLOOR;
    // the poured floor over the rock, its joints every 4 m, a walkway ring round the reactor and lines to the doors
    let mut x = x0;
    while x < x1 {
        let mut y = y0;
        while y < y1 {
            m.poly(
                Paint::ShedFloor,
                &[
                    Vec3::new(x, y, f + 0.003),
                    Vec3::new(x + 8.0, y, f + 0.003),
                    Vec3::new(x + 8.0, y + 8.0, f + 0.003),
                    Vec3::new(x, y + 8.0, f + 0.003),
                ],
                Vec3::Z,
            );
            y += 8.0;
        }
        x += 8.0;
    }
    let lift = 0.003;
    for k in 1..14 {
        let s = k as f32 * 4.0;
        m.mark(Paint::Joint, x0 + s - 0.03, y0, x0 + s + 0.03, y1, f + lift);
        m.mark(Paint::Joint, x0, y0 + s - 0.03, x1, y0 + s + 0.03, f + lift);
    }
    // the walkway ring (in short straight pieces) and the hazard ring at the plinth's edge
    let ring = |r: f32, w: f32, paint: Paint, m: &mut ArtMesh| {
        let n = 40;
        for k in 0..n {
            let (a, b) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
            let (da, db) = (Vec2::new(a.cos(), a.sin()), Vec2::new(b.cos(), b.sin()));
            let z = f + crate::harbour::mesh::mark_lift(paint) + lift;
            let q = [
                (RING + da * r).extend(z),
                (RING + db * r).extend(z),
                (RING + db * (r + w)).extend(z),
                (RING + da * (r + w)).extend(z),
            ];
            m.poly(paint, &q, Vec3::Z);
        }
    };
    ring(13.0, 0.14, Paint::LineYellow, m);
    ring(10.6, 0.35, Paint::Hazard, m);
    // the lining on the walls: panels to the balcony's rail height, cut round the tunnels' mouths, the vault and the
    // outfall, pilasters every 8 m, a dark dado at its foot
    // (wall from, to, its inward normal, the openings along it: (from, to, bottom, top) in the wall's own x or y)
    type Holes = &'static [(f32, f32, f32, f32)];
    let walls: [(Vec2, Vec2, Vec2, Holes); 4] = [
        (
            Vec2::new(x0, y0),
            Vec2::new(x0, y1),
            Vec2::X,
            &[(691.5, 698.5, 0.0, 35.0), (707.5, 712.5, 0.0, 34.5), (715.5, 722.5, 39.6, 44.5)],
        ),
        (Vec2::new(x1, y1), Vec2::new(x1, y0), Vec2::NEG_X, &[(707.5, 724.5, 0.0, 34.8)]),
        (Vec2::new(x1, y0), Vec2::new(x0, y0), Vec2::Y, &[(718.5, 725.5, 0.0, 36.5)]),
        (Vec2::new(x0, y1), Vec2::new(x1, y1), Vec2::NEG_Y, &[]),
    ];
    for (a, b, inward, holes) in walls {
        let len = a.distance(b);
        let u = (b - a) / len;
        // a frame along the wall, t growing inward from just off the rock
        let fr = Frame { o: a + inward * 0.02, u, v: inward, len, wid: 0.1 };
        let along = |v: f32| if u.x.abs() > 0.5 { (v - a.x) * u.x } else { (v - a.y) * u.y };
        let spans: Vec<(f32, f32, f32, f32)> =
            holes.iter().map(|&(p, q, z0, z1)| (along(p).min(along(q)), along(p).max(along(q)), z0, z1)).collect();
        // panels 4 m wide; over a hole, the panel under it (if it starts above the floor) and the one over it
        let mut s = 0.0;
        while s < len - 1e-3 {
            let e = (s + 4.0).min(len);
            let mut cuts: Vec<(f32, f32, f32, f32)> = spans.iter().copied().filter(|h| h.0 < e && h.1 > s).collect();
            cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut at = s;
            for (h0, h1, hz0, hz1) in cuts {
                let (c0, c1) = (h0.max(s), h1.min(e));
                if c0 > at {
                    panel(m, &fr, at, c0, f, LINING_TOP);
                }
                if hz0 > f + 0.5 {
                    panel(m, &fr, c0, c1, f, hz0 - 0.2);
                }
                if hz1 + 0.3 < LINING_TOP {
                    panel(m, &fr, c0, c1, hz1 + 0.3, LINING_TOP);
                }
                at = c1.max(at);
            }
            if at < e {
                panel(m, &fr, at, e, f, LINING_TOP);
            }
            s = e;
        }
        // pilasters at every 8 m, where no hole is
        let mut s = 4.0;
        while s < len - 2.0 {
            let clear = spans.iter().all(|h| s < h.0 - 0.6 || s > h.1 + 0.6);
            if clear {
                fr.obox(m, Paint::Render, s - 0.35, 0.1, f, s + 0.35, 0.22, LINING_TOP + 0.4);
                fr.obox(m, Paint::QuayCap, s - 0.4, 0.1, LINING_TOP + 0.4, s + 0.4, 0.27, LINING_TOP + 0.6);
            }
            s += 8.0;
        }
    }
    // the lamps: the hall's hung from the dome, the work lamps on their cables
    for set in &HollowSunData::get().art.hall_lamps {
        for &(x, y, z) in &set.spots {
            if !(x > x0 && x < x1 && y > y0 && y < y1) {
                continue;
            }
            let r = if set.name.contains("work") { 0.35 } else { 0.7 };
            hung_lamp(m, Vec3::new(x, y, z), f + 25.0, r);
        }
    }
    // the reactor: glowing ports on the core vessel between its bands, windows on the coil housings' inner faces
    for z in [f + 4.4, f + 8.0] {
        for k in 0..4 {
            let a = (k as f32 * 4.0 + 2.0) / 16.0 * TAU;
            let d = Vec2::new(a.cos(), a.sin());
            let apothem = 2.5 * (std::f32::consts::PI / 16.0).cos();
            let fr = Frame::centred(RING + d * (apothem + 0.02), d, 0.04, 0.7);
            fr.obox(m, Paint::SteelDark, -0.02, -0.08, z - 0.08, 0.06, 0.78, z + 1.38);
            fr.obox(m, Paint::CoreGlow, 0.04, 0.0, z, 0.08, 0.7, z + 1.3);
        }
    }
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let d = Vec2::new(a.cos(), a.sin());
        // the housing (5.5 along, 2.4 across, centred 8 m out): its inner face 1.2 m nearer the core
        let along = Vec2::new(-d.y, d.x);
        let fr = Frame::centred(RING + d * (8.0 - 1.2 - 0.02), along, 3.6, 0.04);
        // (the frame's t grows toward the core from the face at t = 0)
        fr.obox(m, Paint::SteelDark, 0.0, -0.02, f + 1.1, 3.6, 0.03, f + 2.5);
        fr.obox(m, Paint::CoreGlow, 0.15, 0.03, f + 1.3, 3.45, 0.05, f + 2.3);
        // the ribs on its outer face
        let out = Frame::centred(RING + d * (8.0 + 1.2 + 0.02), along, 5.0, 0.04);
        for k in 0..6 {
            let s = 0.25 + k as f32 * 0.9;
            out.obox(m, Paint::SteelDark, s, -0.02, f + 0.3, s + 0.12, 0.04, f + 3.3);
        }
    }
}

/// A lining panel on a wall frame (its t from 0 at the rock): the concrete, a joint at its edge, the dado at its foot.
fn panel(m: &mut ArtMesh, fr: &Frame, s0: f32, s1: f32, z0: f32, z1: f32) {
    if s1 - s0 < 0.05 || z1 - z0 < 0.05 {
        return;
    }
    fr.obox(m, Paint::Concrete, s0, 0.0, z0, s1, 0.1, z1);
    if z0 <= CORE_FLOOR + 0.01 {
        fr.obox(m, Paint::SteelDark, s0, 0.1, z0, s1, 0.13, z0 + 0.9);
        fr.obox(m, Paint::Hazard, s0, 0.1, z0 + 0.9, s1, 0.12, z0 + 1.05);
    }
    // the horizontal joint halfway up, the vertical one at the panel's start, and the coping at its top
    let zm = (z0 + z1) / 2.0;
    fr.obox(m, Paint::Joint, s0, 0.1, zm - 0.03, s1, 0.115, zm + 0.03);
    fr.obox(m, Paint::Joint, s0, 0.1, z0.max(CORE_FLOOR + 1.05), s0 + 0.06, 0.115, z1);
    fr.obox(m, Paint::QuayCap, s0, 0.0, z1, s1, 0.16, z1 + 0.15);
}
