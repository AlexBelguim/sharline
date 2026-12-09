//! RIMEWELL's kit: each collision brush's role modelled in exactly its box (Harbour Yard's rule: what you see is what
//! you stand on and shoot at), the frames in its doors and windows, and the props that have no collision of their own
//! (zipline cables and masts, hand lines and their storm lamps, traverse and skiway flags, the turrets' mounts).

use super::halls;
use super::props;
use super::station::{self, Ctx};
use super::wreck;
use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, box_corners, design_box, hash01, to_design};
use bevy::math::Vec3;
use vetf_map_rimewell::data::Data;
use vetf_map_rimewell::ground as g;
use vetf_map_rimewell::layout::{self, Bldg, Piece, RimeArt, Role};
use vetf_sim::level::Level;
use vetf_sim::movement::collision::Look;

/// How thick the snow caps on roofs are (drawn inside the roof's box).
const CAP: f32 = 0.12;

/// Builds the station: every piece, every opening's frame, and the props.
pub fn build(art: &RimeArt, level: &Level, m: &mut ArtMesh) {
    let ctx = Ctx::new(art);
    for p in &art.pieces {
        piece(&ctx, m, p);
    }
    for o in &art.openings {
        // the plane's door and ramp are cut in its own skin (`wreck`)
        if o.bldg != Bldg::Plane {
            station::opening(&ctx, m, o);
        }
    }
    wreck::plane(m);
    interiors(level, m);
    halls::build(m, level, &art.openings);
    station::services(&ctx, m, level);
    ziplines(m, level);
    hand_lines(m);
    flags(m);
    turrets(m);
    hall_lamps(m);
    barn_pit(m);
    hold_dressing(m);
}

/// The halls' surfaces at Harbour Yard's warehouse depth: trusses and pilasters under the Cat Barn's, the drill
/// hall's and the hangar's roofs, lane and bay lines on their floors, frames and deck beams in the ship's hold.
fn interiors(level: &Level, m: &mut ArtMesh) {
    let (bx0, by0, bx1, by1) = layout::cat_barn_plan();
    station::hall_trusses(level, m, (bx0, by0, bx1, by1), layout::BARN_TOP, layout::BARN_FLOOR, &[], None);
    let fz = layout::BARN_FLOOR;
    // the barn's train lane (the clear middle between the roller doors) and the snowcats' bays
    station::floor_lines(
        m,
        &[
            (599.6, by0 + 0.5, 599.75, by1 - 0.5),
            (620.25, by0 + 0.5, 620.4, by1 - 0.5),
            (581.5, 314.5, 591.5, 314.65),
            (581.5, 320.85, 591.5, 321.0),
            (628.5, 314.5, 638.5, 314.65),
            (628.5, 320.85, 638.5, 321.0),
        ],
        fz,
    );
    station::hall_trusses(
        level,
        m,
        (450.0, 395.0, 520.0, 452.0),
        layout::DRILL_ROOF.0,
        layout::DRILL_FLOOR,
        &[(478.0, 492.0)],
        None,
    );
    station::floor_lines(m, &[(470.0, 396.0, 470.15, 451.0), (476.0, 396.0, 476.15, 433.0)], layout::DRILL_FLOOR);
    station::hall_trusses(
        level,
        m,
        (830.0, 262.0, 885.0, 304.0),
        layout::HANGAR_EAVES,
        layout::BARN_FLOOR,
        &[],
        Some(24.0),
    );
    station::floor_lines(
        m,
        &[(832.0, 282.9, 883.0, 283.1), (838.0, 268.0, 838.15, 298.0), (878.0, 268.0, 878.15, 298.0)],
        layout::BARN_FLOOR,
    );
    station::hold_frames(m);
}

/// Where the work lamps hang (design frame, the lamp's underside) and the floor under each: the Cat Barn's four by
/// three, the drill house's two by three (clear of the derrick), the hangar's three by two, and three along the ship's
/// hold with one by its hatch. [`super`] puts a point light under each.
pub fn hall_lamp_spots() -> Vec<(Vec3, f32)> {
    let mut v = Vec::new();
    for x in [586.0, 598.0, 622.0, 634.0] {
        for y in [310.0, 325.0, 340.0] {
            v.push((Vec3::new(x, y, layout::BARN_TOP - 1.4), layout::BARN_FLOOR));
        }
    }
    for x in [462.0, 504.0] {
        for y in [408.0, 425.0, 442.0] {
            v.push((Vec3::new(x, y, layout::DRILL_ROOF.0 - 1.4), layout::DRILL_FLOOR));
        }
    }
    for x in [842.0, 857.0, 872.0] {
        for y in [272.0, 294.0] {
            v.push((Vec3::new(x, y, layout::HANGAR_EAVES - 1.4), layout::BARN_FLOOR));
        }
    }
    let (_, _, _, _, ceiling) = layout::hold_inside();
    for (x, y) in [(306.0, 700.0), (318.0, 704.0), (330.0, 700.0), (342.0, 698.5)] {
        v.push((Vec3::new(x, y, ceiling - 1.4), layout::HOLD_FLOOR));
    }
    v
}

/// The work lamps (they go dark without station power: capture's `power` state; the game's hookup is a request).
fn hall_lamps(m: &mut ArtMesh) {
    for (p, _) in hall_lamp_spots() {
        let (x, y, roof) = (p.x, p.y, p.z + 1.4);
        m.bar(Paint::SteelDark, Vec3::new(x, y, roof - 1.2), Vec3::new(x, y, roof), 0.05);
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.7, y - 0.25, roof - 1.32), Vec3::new(x + 0.7, y + 0.25, roof - 1.2));
        m.cuboid(
            paint_for(Tone::Lamp),
            Vec3::new(x - 0.6, y - 0.18, roof - 1.4),
            Vec3::new(x + 0.6, y + 0.18, roof - 1.32),
        );
    }
}

/// The ship's hold: a light lining on its four walls (2 cm proud, one face each, round the breach) and two steel
/// ladders up the north wall (wall dressing: the way up is the hatch stair).
fn hold_dressing(m: &mut ArtMesh) {
    let (x0, y0, x1, y1, top) = layout::hold_inside();
    let z0 = layout::HOLD_FLOOR;
    let lin = Paint::Steel;
    let d = 0.02;
    let wall = |m: &mut ArtMesh, a: Vec3, b: Vec3, n: Vec3| {
        m.poly(lin, &[a, Vec3::new(b.x, b.y, a.z), b, Vec3::new(a.x, a.y, b.z)], n);
    };
    // the south wall, round the breach (x 318-324, to z 5)
    let ys = y0 + d;
    wall(m, Vec3::new(x0 + d, ys, z0), Vec3::new(318.0, ys, top), Vec3::Y);
    wall(m, Vec3::new(324.0, ys, z0), Vec3::new(x1 - d, ys, top), Vec3::Y);
    wall(m, Vec3::new(318.0, ys, 5.0), Vec3::new(324.0, ys, top), Vec3::Y);
    wall(m, Vec3::new(x0 + d, y1 - d, z0), Vec3::new(x1 - d, y1 - d, top), -Vec3::Y);
    wall(m, Vec3::new(x0 + d, y0 + d, z0), Vec3::new(x0 + d, y1 - d, top), Vec3::X);
    wall(m, Vec3::new(x1 - d, y0 + d, z0), Vec3::new(x1 - d, y1 - d, top), -Vec3::X);
    for x in [312.0, 340.0] {
        let y = y1 - 0.12;
        for dx in [-0.25, 0.25] {
            m.cuboid(Paint::SteelDark, Vec3::new(x + dx - 0.03, y - 0.03, z0), Vec3::new(x + dx + 0.03, y + 0.03, top));
        }
        let mut z = z0 + 0.3;
        while z < top - 0.2 {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.22, y - 0.02, z), Vec3::new(x + 0.22, y + 0.02, z + 0.04));
            z += 0.3;
        }
    }
}

/// A cargo winch: a base, a yellow drum along its long side, the cable's grey wrap.
fn winch(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, a.z + 0.35));
    let mid = (a + b) / 2.0;
    let r = ((b.z - a.z - 0.4) / 2.0).min(if along_x { b.y - a.y } else { b.x - a.x } / 2.0 - 0.05);
    let zc = a.z + 0.36 + r;
    let (p0, p1) = if along_x {
        (Vec3::new(a.x + 0.3, mid.y, zc), Vec3::new(b.x - 0.3, mid.y, zc))
    } else {
        (Vec3::new(mid.x, a.y + 0.3, zc), Vec3::new(mid.x, b.y - 0.3, zc))
    };
    m.prism(Paint::CraneYellow, p0, p1, r, 14);
    let k = 0.35;
    m.prism(Paint::Steel, p0.lerp(p1, k), p1.lerp(p0, k), r + 0.04, 14);
}

/// Crates stacked under a cargo net: the crates inset, the net's straps in the outer 4 cm.
fn cargo_net(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let i = 0.06;
    m.cuboid(Paint::Wood, Vec3::new(a.x + i, a.y + i, a.z), Vec3::new(b.x - i, b.y - i, a.z + 0.15));
    let h = (b.z - a.z - 0.15 - i) / 2.0;
    m.cuboid(Paint::Cardboard, Vec3::new(a.x + i, a.y + i, a.z + 0.15), Vec3::new(b.x - i, b.y - i, a.z + 0.15 + h));
    m.cuboid(
        Paint::WoodDark,
        Vec3::new(a.x + i + 0.2, a.y + i + 0.2, a.z + 0.15 + h),
        Vec3::new(b.x - i - 0.2, b.y - i - 0.2, b.z - i),
    );
    // straps: over the top both ways and down every side
    let s = Paint::OliveDark;
    let w = 0.05;
    for k in 1..4 {
        let t = k as f32 / 4.0;
        let x = a.x + (b.x - a.x) * t;
        m.cuboid(s, Vec3::new(x - w, a.y + 0.01, b.z - 0.05), Vec3::new(x + w, b.y - 0.01, b.z - 0.01));
        m.cuboid(s, Vec3::new(x - w, a.y + 0.01, a.z + 0.02), Vec3::new(x + w, a.y + 0.05, b.z - 0.05));
        m.cuboid(s, Vec3::new(x - w, b.y - 0.05, a.z + 0.02), Vec3::new(x + w, b.y - 0.01, b.z - 0.05));
        let y = a.y + (b.y - a.y) * t;
        m.cuboid(s, Vec3::new(a.x + 0.01, y - w, b.z - 0.04), Vec3::new(b.x - 0.01, y + w, b.z));
        m.cuboid(s, Vec3::new(a.x + 0.01, y - w, a.z + 0.02), Vec3::new(a.x + 0.05, y + w, b.z - 0.05));
        m.cuboid(s, Vec3::new(b.x - 0.05, y - w, a.z + 0.02), Vec3::new(b.x - 0.01, y + w, b.z - 0.05));
    }
}

/// A red tool cart: castors, the body with its drawers' dark lines, the handle.
fn tool_cart(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let red = Paint::HullRed;
    m.cuboid(Paint::Rubber, Vec3::new(a.x + 0.05, a.y + 0.05, a.z), Vec3::new(b.x - 0.05, b.y - 0.05, a.z + 0.12));
    m.cuboid(red, Vec3::new(a.x, a.y, a.z + 0.12), Vec3::new(b.x - 0.12, b.y, b.z));
    let n = 4;
    for k in 1..n {
        let z = a.z + 0.12 + (b.z - a.z - 0.12) * k as f32 / n as f32;
        m.cuboid(Paint::SteelDark, Vec3::new(a.x + 0.05, a.y - 0.01, z - 0.015), Vec3::new(b.x - 0.17, a.y, z + 0.015));
    }
    m.cuboid(Paint::Steel, Vec3::new(b.x - 0.08, a.y + 0.08, b.z - 0.35), Vec3::new(b.x, b.y - 0.08, b.z - 0.3));
}

/// A spare engine on its stand: a steel frame, the nacelle across its long side.
fn engine_stand(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let frame = Paint::CraneYellow;
    for (x, y) in [(a.x, a.y), (b.x - 0.1, a.y), (a.x, b.y - 0.1), (b.x - 0.1, b.y - 0.1)] {
        m.cuboid(frame, Vec3::new(x, y, a.z), Vec3::new(x + 0.1, y + 0.1, a.z + 0.7));
    }
    m.cuboid(frame, Vec3::new(a.x, a.y, a.z + 0.6), Vec3::new(b.x, b.y, a.z + 0.7));
    let mid = (a + b) / 2.0;
    let r = ((b.z - a.z - 0.7) / 2.0).min(if along_x { b.y - a.y } else { b.x - a.x } / 2.0);
    let zc = a.z + 0.7 + r;
    let (p0, p1) = if along_x {
        (Vec3::new(a.x + 0.1, mid.y, zc), Vec3::new(b.x - 0.1, mid.y, zc))
    } else {
        (Vec3::new(mid.x, a.y + 0.1, zc), Vec3::new(mid.x, b.y - 0.1, zc))
    };
    m.prism(Paint::SteelDark, p0, p1, r, 14);
    m.prism(Paint::Steel, p0.lerp(p1, 0.02), p0.lerp(p1, 0.25), r + 0.03, 14);
}

/// A wing section on two trestles: silver, its orange tip at the east or north end.
fn wing_panel(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let top = b.z - 0.25;
    for t in [0.2, 0.8] {
        let (lo, hi) = if along_x {
            let x = a.x + (b.x - a.x) * t;
            (Vec3::new(x - 0.15, a.y + 0.1, a.z), Vec3::new(x + 0.15, b.y - 0.1, top))
        } else {
            let y = a.y + (b.y - a.y) * t;
            (Vec3::new(a.x + 0.1, y - 0.15, a.z), Vec3::new(b.x - 0.1, y + 0.15, top))
        };
        m.cuboid(Paint::SteelDark, lo, hi);
    }
    let tip = 1.2;
    if along_x {
        m.cuboid(paint_for(Tone::PlaneSilver), Vec3::new(a.x, a.y, top), Vec3::new(b.x - tip, b.y, b.z));
        m.cuboid(paint_for(Tone::PlaneOrange), Vec3::new(b.x - tip, a.y, top), b);
    } else {
        m.cuboid(paint_for(Tone::PlaneSilver), Vec3::new(a.x, a.y, top), Vec3::new(b.x, b.y - tip, b.z));
        m.cuboid(paint_for(Tone::PlaneOrange), Vec3::new(a.x, b.y - tip, top), b);
    }
}

/// The Cat Barn's service pit, drawn in its floor: a dark well with a yellow kerb round it (the snowcat stands over it).
fn barn_pit(m: &mut ArtMesh) {
    let (x0, y0, x1, y1) = layout::barn_pit_plan();
    let z = layout::BARN_FLOOR + 0.012;
    let k = 0.3;
    let quad = |m: &mut ArtMesh, p: Paint, a: (f32, f32), b: (f32, f32), z: f32| {
        m.poly(
            p,
            &[Vec3::new(a.0, a.1, z), Vec3::new(b.0, a.1, z), Vec3::new(b.0, b.1, z), Vec3::new(a.0, b.1, z)],
            Vec3::Z,
        );
    };
    quad(m, Paint::SteelDark, (x0 + k, y0 + k), (x1 - k, y1 - k), z);
    let kerb = Paint::CraneYellow;
    quad(m, kerb, (x0, y0), (x1, y0 + k), z);
    quad(m, kerb, (x0, y1 - k), (x1, y1), z);
    quad(m, kerb, (x0, y0 + k), (x0 + k, y1 - k), z);
    quad(m, kerb, (x1 - k, y0 + k), (x1, y1 - k), z);
}

/// A steel rack along its box's long side: end posts and two shelves, `fill` drawing what sits on each shelf.
fn rack_frame(m: &mut ArtMesh, a: Vec3, b: Vec3, mut fill: impl FnMut(&mut ArtMesh, Vec3, Vec3)) {
    let along_x = b.x - a.x >= b.y - a.y;
    let h = b.z - a.z;
    let p = 0.08;
    let (l0, l1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let n = ((l1 - l0) / 2.5).ceil().max(1.0) as usize;
    for i in 0..=n {
        let l = l0 + (l1 - l0 - p) * i as f32 / n as f32;
        for side in [0.0, 1.0] {
            let (lo, hi) = if along_x {
                let y = a.y + (b.y - a.y - p) * side;
                (Vec3::new(l, y, a.z), Vec3::new(l + p, y + p, b.z))
            } else {
                let x = a.x + (b.x - a.x - p) * side;
                (Vec3::new(x, l, a.z), Vec3::new(x + p, l + p, b.z))
            };
            m.cuboid(Paint::SteelDark, lo, hi);
        }
    }
    for z in [a.z + 0.1, a.z + h * 0.5] {
        let (lo, hi) = (Vec3::new(a.x + 0.01, a.y + 0.01, z), Vec3::new(b.x - 0.01, b.y - 0.01, z + 0.06));
        m.cuboid(Paint::Steel, lo, hi);
        fill(m, lo.with_z(z + 0.06), Vec3::new(hi.x, hi.y, (z + h * 0.5 - 0.15).min(b.z - 0.02)));
    }
}

/// Cartons and boxes along a shelf (`a`..`b` is the space over it).
fn shelf_goods(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (l0, l1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let mut l = l0 + 0.1;
    let mut k = 0;
    while l < l1 - 0.5 {
        let w = 0.45 + 0.35 * hash01(l, a.z, 51);
        let h = (b.z - a.z) * (0.55 + 0.4 * hash01(l, a.z, 52));
        let e = (l + w).min(l1 - 0.1);
        let paint = [Paint::Cardboard, Paint::Cardboard, Paint::RackBlue, Paint::Box(4)][k % 4];
        let (lo, hi) = if along_x {
            (Vec3::new(l, a.y + 0.08, a.z), Vec3::new(e, b.y - 0.08, a.z + h))
        } else {
            (Vec3::new(a.x + 0.08, l, a.z), Vec3::new(b.x - 0.08, e, a.z + h))
        };
        m.cuboid(paint, lo, hi);
        l = e + 0.08;
        k += 1;
    }
}

/// Spare tyres standing in a row on a shelf (`a`..`b` is the space over it).
fn tyres(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (l0, l1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let c = if along_x { (a.y + b.y) / 2.0 } else { (a.x + b.x) / 2.0 };
    let r = ((b.z - a.z) / 2.0 - 0.02).min(0.5);
    let w = 0.32;
    let mut l = l0 + 0.15;
    while l + w < l1 - 0.15 {
        let (p0, p1) = if along_x {
            (Vec3::new(l, c, a.z + r + 0.01), Vec3::new(l + w, c, a.z + r + 0.01))
        } else {
            (Vec3::new(c, l, a.z + r + 0.01), Vec3::new(c, l + w, a.z + r + 0.01))
        };
        m.prism(Paint::Rubber, p0, p1, r, 12);
        l += w + 0.12;
    }
}

/// Spare track sections hung on edge on a shelf.
fn tracks(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (l0, l1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let mut l = l0 + 0.2;
    while l + 0.12 < l1 - 0.2 {
        let (lo, hi) = if along_x {
            (Vec3::new(l, a.y + 0.1, a.z + 0.01), Vec3::new(l + 0.12, b.y - 0.1, b.z))
        } else {
            (Vec3::new(a.x + 0.1, l, a.z + 0.01), Vec3::new(b.x - 0.1, l + 0.12, b.z))
        };
        m.cuboid(Paint::Rubber, lo, hi);
        l += 0.42;
    }
}

/// A Cat Barn wall: deep green, with a light lining 2 cm proud of its inner face (so the hall reads light inside): one
/// face toward the room, stopping at the hall's inner corners, so it meets no other face.
fn barn_wall(ctx: &Ctx, m: &mut ArtMesh, a: Vec3, b: Vec3) {
    const LINING: f32 = 0.02;
    let (x0, y0, x1, y1) = layout::cat_barn_plan();
    let half = 0.2;
    let (ix0, iy0, ix1, iy1) = (x0 + half, y0 + half, x1 - half, y1 - half);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    station::wall(ctx, m, Bldg::CatBarn, a, b);
    let lining = Paint::CabWhite;
    let mid = (a + b) / 2.0;
    if b.x - a.x < b.y - a.y {
        // a west or east wall
        let (l0, l1) = (a.y.max(iy0 + 0.002), b.y.min(iy1 - 0.002));
        if l1 <= l0 {
            return;
        }
        let (x, n) = if mid.x < cx { (b.x + LINING, Vec3::X) } else { (a.x - LINING, -Vec3::X) };
        let q = [Vec3::new(x, l0, a.z), Vec3::new(x, l1, a.z), Vec3::new(x, l1, b.z), Vec3::new(x, l0, b.z)];
        m.poly(lining, &q, n);
    } else {
        let (l0, l1) = (a.x.max(ix0), b.x.min(ix1));
        if l1 <= l0 {
            return;
        }
        let (y, n) = if mid.y < cy { (b.y + LINING, Vec3::Y) } else { (a.y - LINING, -Vec3::Y) };
        let q = [Vec3::new(l0, y, a.z), Vec3::new(l1, y, a.z), Vec3::new(l1, y, b.z), Vec3::new(l0, y, b.z)];
        m.poly(lining, &q, n);
    }
}

fn roof_paint(b: Bldg) -> Paint {
    match b {
        Bldg::PowerHall => Paint::RoofTeal,
        // (under its snow)
        Bldg::OldHut => paint_for(Tone::Snow),
        Bldg::Plane => paint_for(Tone::PlaneSilver),
        Bldg::Hull | Bldg::Superstructure => Paint::Deck,
        Bldg::Bridge => paint_for(Tone::ShipWhite),
        _ => Paint::Roof,
    }
}

fn floor_paint(b: Bldg, look: Look) -> Paint {
    match (b, look) {
        (Bldg::Hull, _) => paint_for(Tone::ShipHull),
        // the Cat Barn's floor is a light blue-grey concrete (a lit workshop, not a dark box; the paler apron washed
        // out to a white slab under the lamps)
        (Bldg::CatBarn, _) => Paint::Concrete,
        (_, Look::Concrete) => Paint::Concrete,
        (_, Look::Metal) => Paint::Deck,
        _ => Paint::ShedFloor,
    }
}

/// A brush's own paint when its role has no better one.
fn look_paint(look: Look) -> Paint {
    match look {
        Look::Concrete => Paint::Concrete,
        Look::Snow => paint_for(Tone::Snow),
        Look::Ice => paint_for(Tone::IceFace),
        Look::Rock => paint_for(Tone::Rock),
        Look::Vehicle => Paint::Box(0),
        Look::Prop => Paint::Wood,
        Look::Roof => Paint::Roof,
        Look::Floor => Paint::ShedFloor,
        _ => Paint::Steel,
    }
}

/// A slab with a snow cap: the roof's paint below, the cap's top `CAP` in snow.
fn capped(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3) {
    if b.z - a.z <= CAP * 1.5 {
        m.cuboid(paint_for(Tone::SnowCrest), a, b);
        return;
    }
    m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - CAP));
    m.cuboid(paint_for(Tone::SnowCrest), Vec3::new(a.x, a.y, b.z - CAP), b);
}

/// One brush, modelled in its box.
pub fn piece(ctx: &Ctx, m: &mut ArtMesh, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    if let Some(rise) = p.ramp {
        let rise = to_design(rise);
        match p.role {
            Role::Stair(Bldg::Plane) => {
                // the cargo ramp: a steel plate with cross treads
                m.wedge(Paint::Steel, a, b, rise);
                return;
            }
            Role::Stair(_) if p.look == Look::Concrete => return station::concrete_stair(m, a, b, rise),
            Role::Stair(_) => return station::steel_stair(m, a, b, rise),
            Role::Roof(Bldg::Hangar) => return station::hangar_roof(m, a, b, rise),
            _ => {}
        }
        let paint = match p.role {
            Role::Roof(bl) => roof_paint(bl),
            Role::Wing => paint_for(Tone::PlaneSilver),
            Role::IceBlock => paint_for(Tone::IceFace),
            _ => Paint::Steel,
        };
        m.wedge(paint, a, b, rise);
        return;
    }
    let size = b - a;
    let mid = (a + b) / 2.0;
    match p.role {
        // the plane is drawn whole (`wreck`)
        Role::Wall(Bldg::Plane)
        | Role::Roof(Bldg::Plane)
        | Role::Wing
        | Role::Engine
        | Role::Nose
        | Role::TailCone
        | Role::Fin => {}
        Role::Wall(Bldg::CatBarn) => barn_wall(ctx, m, a, b),
        Role::Wall(bl) => station::wall(ctx, m, bl, a, b),
        Role::Roof(Bldg::CatBarn) => {
            // a light ceiling under the roof
            m.cuboid(Paint::CabWhite, a, Vec3::new(b.x, b.y, a.z + 0.04));
            station::flat_roof(
                ctx,
                m,
                Bldg::CatBarn,
                roof_paint(Bldg::CatBarn),
                Vec3::new(a.x, a.y, a.z + 0.04),
                b,
                Paint::Trim,
            );
            station::roof_kit(m, Bldg::CatBarn, a, b);
        }
        // the Old Hatch's roof and the snow packed round it: plain snow
        Role::Roof(Bldg::OldHut) => m.cuboid(paint_for(Tone::Snow), a, b),
        Role::Roof(bl) => match bl {
            // the decks people walk on stay bare
            Bldg::Hull | Bldg::Superstructure | Bldg::Plane => m.cuboid(roof_paint(bl), a, b),
            _ => {
                station::flat_roof(ctx, m, bl, roof_paint(bl), a, b, Paint::Trim);
                station::roof_kit(m, bl, a, b);
            }
        },
        // the ship's hold: its floor's top in deck grey (the hull's red below, outside)
        Role::Floor(Bldg::Hull) if (b.z - layout::HOLD_FLOOR).abs() < 0.01 => {
            m.cuboid(paint_for(Tone::ShipHull), a, Vec3::new(b.x, b.y, b.z - 0.05));
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.05), b);
        }
        Role::Floor(bl @ (Bldg::Module | Bldg::Tube | Bldg::Tower)) => {
            // a steel-framed floor on its girders, its top in the floor's paint
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.05));
            m.cuboid(floor_paint(bl, p.look), Vec3::new(a.x, a.y, b.z - 0.05), b);
            station::floor_girders(m, a, b);
        }
        Role::Floor(bl) => m.cuboid(floor_paint(bl, p.look), a, b),
        Role::Stair(_) => m.cuboid(Paint::Steel, a, b),
        Role::Landing(Bldg::Platform) => m.cuboid(Paint::Concrete, a, b),
        Role::Landing(_) => station::landing(m, a, b),
        Role::DrillBase => m.cuboid(Paint::Concrete, a, b),
        Role::DerrickLeg => m.cuboid(paint_for(Tone::Derrick), a, b),
        Role::Crown => {
            m.cuboid(paint_for(Tone::Derrick), a, b);
            derrick_braces(m, a, b);
            // the red beacon on the crown: art above the box, small
            m.prism(paint_for(Tone::Beacon), Vec3::new(mid.x, mid.y, b.z), Vec3::new(mid.x, mid.y, b.z + 0.8), 0.35, 8);
        }
        Role::MonkeyBoard => m.cuboid(Paint::Deck, a, b),
        Role::Drawworks => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 1.0));
            m.prism(
                Paint::Steel,
                Vec3::new(a.x + 0.6, mid.y, b.z - 0.5),
                Vec3::new(b.x - 0.6, mid.y, b.z - 0.5),
                0.48,
                12,
            );
        }
        Role::WellCap | Role::Console => m.cuboid(Paint::SteelDark, a, b),
        Role::Stilt => station::stilt(ctx, m, a, b),
        Role::PipeRack => pipe_rack(m, a, b),
        Role::Catwalk => {
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.06), b);
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.06));
        }
        Role::Berm | Role::Drift => props::drift(m, a, b),
        Role::Generator => {
            m.cuboid(Paint::Olive, a, Vec3::new(b.x, b.y, b.z - 0.5));
            m.cuboid(Paint::OliveDark, Vec3::new(a.x, a.y, b.z - 0.5), b);
        }
        Role::Breaker => {
            m.cuboid(Paint::SteelDark, a, b);
            // the big lever on its face, toward the room
            let z = a.z + size.z * 0.6;
            m.bar(paint_for(Tone::Derrick), Vec3::new(b.x, mid.y, z), Vec3::new(b.x + 0.35, mid.y, z + 0.3), 0.08);
        }
        Role::Stack => {
            let r = size.x.min(size.y) / 2.0;
            m.prism(Paint::SteelDark, Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, b.z - 1.5), r, 10);
            m.prism(paint_for(Tone::Beacon), Vec3::new(mid.x, mid.y, b.z - 1.5), Vec3::new(mid.x, mid.y, b.z), r, 10);
        }
        Role::Tank(true) => {
            m.prism(Paint::Box(4), Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, b.z - 0.5), 5.6, 16);
            m.frustum(
                paint_for(Tone::SnowCrest),
                Vec3::new(mid.x, mid.y, b.z - 0.5),
                Vec3::new(mid.x, mid.y, b.z),
                5.6,
                4.6,
                16,
            );
        }
        Role::Tank(false) => {}
        Role::Snowcat => props::snowcat(m, a, b),
        Role::Workbench => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Role::Pallets => props::crates(m, a, b),
        // a long thin rack out on the snow is a snow fence; indoors, shelving with goods on it
        Role::Rack if size.x.min(size.y) < 0.6 && size.x.max(size.y) > 5.0 => props::snow_fence(m, a, b),
        Role::Rack => rack_frame(m, a, b, shelf_goods),
        Role::WindFence => props::snow_fence(m, a, b),
        Role::TyreRack => rack_frame(m, a, b, tyres),
        Role::TrackRack => rack_frame(m, a, b, tracks),
        Role::Column => m.cuboid(Paint::SteelDark, a, b),
        Role::Winch => winch(m, a, b),
        Role::CargoNet => cargo_net(m, a, b),
        Role::ToolCart => tool_cart(m, a, b),
        Role::EngineStand => engine_stand(m, a, b),
        Role::WingPanel => wing_panel(m, a, b),
        Role::Furniture => {
            // by its size: the fill pass's cargo containers, huts and fuel drums, else furniture
            let (long, short) = (size.x.max(size.y), size.x.min(size.y));
            if long >= 5.0 && size.z >= 2.3 {
                // a calm set: red, blue, grey-blue, orange, cream (no teal or green next to the players')
                let colour = [0u8, 1, 7, 3, 4][(hash01(a.x, a.y, 11) * 5.0) as usize % 5];
                props::drifted_container(m, a, b, colour);
            } else if long >= 3.5 && size.z >= 2.3 {
                props::hut(m, a, b);
            } else if long <= 1.6 && size.z <= 1.4 {
                let c = (a + b) / 2.0;
                let _ = short;
                props::drum(m, a, b, props::drum_paint(bevy::math::Vec2::new(c.x, c.y)));
            } else {
                m.cuboid(Paint::WoodDark, a, b);
            }
        }
        Role::Railing => {
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.08), b);
            let along_x = size.x > size.y;
            let n = ((if along_x { size.x } else { size.y }) / 1.5).ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let (x, y) = if along_x {
                    (a.x + 0.04 + (size.x - 0.08) * t, mid.y)
                } else {
                    (mid.x, a.y + 0.04 + (size.y - 0.08) * t)
                };
                m.cuboid(Paint::Steel, Vec3::new(x - 0.04, y - 0.04, a.z), Vec3::new(x + 0.04, y + 0.04, b.z - 0.08));
            }
            m.cuboid(
                Paint::Steel,
                Vec3::new(a.x, a.y, a.z + size.z * 0.45),
                Vec3::new(b.x, b.y, a.z + size.z * 0.45 + 0.05),
            );
        }
        Role::Mast => {
            m.cuboid(Paint::Steel, a, b);
            m.prism(paint_for(Tone::Lamp), Vec3::new(mid.x, mid.y, b.z), Vec3::new(mid.x, mid.y, b.z + 0.5), 0.3, 8);
        }
        Role::Dish => {
            m.prism(Paint::SteelDark, Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, a.z + 0.5), 0.4, 8);
            m.frustum(
                paint_for(Tone::Radome),
                Vec3::new(mid.x, mid.y, a.z + 0.5),
                Vec3::new(mid.x, mid.y, b.z),
                0.3,
                size.x.min(size.y) / 2.0,
                16,
            );
        }
        Role::DomeShell => {
            // the round shell is drawn once, round the widest of its three stepped boxes
            if size.x > 14.0 {
                radome(m, a, b);
            }
        }
        Role::Hut => {
            m.cuboid(Paint::Box(3), a, Vec3::new(b.x, b.y, b.z - 0.3));
            capped(m, Paint::Roof, Vec3::new(a.x, a.y, b.z - 0.3), b);
        }
        Role::HangarDoor => {
            m.cuboid(Paint::RollerDoor, a, b);
        }
        Role::Tug => {
            m.cuboid(paint_for(Tone::Derrick), a, Vec3::new(b.x, b.y, a.z + size.z * 0.6));
            m.cuboid(Paint::SteelDark, Vec3::new(a.x + size.x * 0.5, a.y, a.z + size.z * 0.6), b);
        }
        Role::Bladder => {
            let profile =
                [(-size.y / 2.0, a.z), (size.y / 2.0, a.z), (size.y / 2.0 - 0.3, b.z), (-size.y / 2.0 + 0.3, b.z)];
            m.extrude(Paint::OliveDark, &profile, true, mid.y, a.x, b.x);
        }
        Role::HatchCover => capped(m, Paint::Box(7), a, b),
        Role::Bulwark => m.cuboid(paint_for(Tone::ShipHull), a, b),
        Role::Bow => {
            let c = box_corners(a, b);
            let k = size.y * 0.38;
            let pull = |p: Vec3| Vec3::new(p.x, if p.y > mid.y { p.y - k } else { p.y + k }, p.z);
            m.hexa(paint_for(Tone::ShipHull), [c[0], pull(c[1]), pull(c[2]), c[3], c[4], pull(c[5]), pull(c[6]), c[7]]);
        }
        Role::DeckCrane => {
            m.cuboid(Paint::CraneYellow, a, b);
            m.bar(
                Paint::CraneYellow,
                Vec3::new(mid.x, mid.y, b.z - 0.3),
                Vec3::new(mid.x + 6.0, mid.y, b.z + 2.0),
                0.3,
            );
        }
        Role::IceBlock => props::ice_block(m, a, b),
        Role::Boulder => props::boulder(m, a, b),
        #[allow(unreachable_patterns)]
        _ => m.cuboid(look_paint(p.look), a, b),
    }
}

/// The pad's pipe rack in its box: posts and crossbeams, a bundle of pipes along it (waist cover, as solid as its
/// box).
fn pipe_rack(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = crate::harbour::kit::Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let n = (len / 4.0).ceil().max(1.0) as usize;
    for k in 0..=n {
        let s = (len * k as f32 / n as f32).clamp(0.08, len - 0.08);
        for t in [0.08, wid - 0.08] {
            l.cuboid(m, Paint::SteelDark, s - 0.08, t - 0.08, a.z, s + 0.08, t + 0.08, b.z - 0.36);
        }
        l.cuboid(m, Paint::SteelDark, s - 0.07, 0.0, b.z - 0.46, s + 0.07, wid, b.z - 0.36);
        l.cuboid(m, Paint::SteelDark, s - 0.07, 0.0, a.z + 0.6, s + 0.07, wid, a.z + 0.7);
    }
    // the pipes: three on the top beam, two on the lower, painted by what they carry
    let paints = [Paint::Box(6), Paint::Trim, Paint::HullRed, Paint::Steel, Paint::Box(5)];
    for (k, (t, z, r)) in [
        (wid * 0.22, b.z - 0.36 + 0.18, 0.18),
        (wid * 0.52, b.z - 0.36 + 0.13, 0.13),
        (wid * 0.78, b.z - 0.36 + 0.18, 0.18),
        (wid * 0.3, a.z + 0.7 + 0.13, 0.13),
        (wid * 0.7, a.z + 0.7 + 0.13, 0.13),
    ]
    .into_iter()
    .enumerate()
    {
        m.prism(paints[k], l.p(0.02, t, z), l.p(len - 0.02, t, z), r, 8);
    }
}

/// The derrick's lattice: X braces on its four faces from the drill house's roof to the crown.
fn derrick_braces(m: &mut ArtMesh, a: Vec3, _b: Vec3) {
    let d = layout::DRILL_ROOF.1;
    let top = layout::DERRICK_TOP;
    let (x0, y0, x1, y1) = (a.x + 0.4, a.y + 0.4, _b.x - 0.4, _b.y - 0.4);
    let bays = 4;
    let paint = paint_for(Tone::Derrick);
    for k in 0..bays {
        let z0 = d + (top - d) * k as f32 / bays as f32;
        let z1 = d + (top - d) * (k + 1) as f32 / bays as f32;
        for (p, q) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
            let (p0, q0) = (Vec3::new(p.0, p.1, z0), Vec3::new(q.0, q.1, z1));
            m.bar(paint, p0, q0, 0.22);
            m.bar(paint, Vec3::new(q.0, q.1, z0 + 0.4), Vec3::new(p.0, p.1, z1 - 0.4), 0.22);
            m.bar(paint, Vec3::new(p.0, p.1, z1 - 0.2), Vec3::new(q.0, q.1, z1 - 0.2), 0.18);
        }
    }
}

/// The radome: a cream sphere's cap with a coral band, over the stepped boxes.
fn radome(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let c = Vec3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, a.z);
    let r = (b.x - a.x) / 2.0 + 0.4;
    let h = b.z + 5.5 - a.z;
    let rings = 6;
    let mut prev = (a.z, r);
    for i in 1..=rings {
        let t = i as f32 / rings as f32;
        let ang = t * std::f32::consts::FRAC_PI_2;
        let (z, rr) = (a.z + h * ang.sin(), r * ang.cos());
        let paint = if i == 1 { paint_for(Tone::RadomeBand) } else { paint_for(Tone::Radome) };
        m.frustum(paint, Vec3::new(c.x, c.y, prev.0), Vec3::new(c.x, c.y, z), prev.1, rr.max(0.0), 20);
        prev = (z, rr);
    }
}

/// The zipline cables (no collision) and a mast at each anchor.
fn ziplines(m: &mut ArtMesh, level: &Level) {
    for z in &level.ziplines {
        let (a, b) = (to_design(z.a), to_design(z.b));
        m.bar(Paint::SteelDark, a, b, 0.05);
        for p in [a, b] {
            let dir = (b - a).normalize();
            let dir = if p == b { -dir } else { dir };
            // the mast stands just behind the anchor, its arm over the cable's end
            let base = Vec3::new(p.x - dir.x * 0.6, p.y - dir.y * 0.6, p.z - 2.8);
            m.cuboid(
                Paint::Steel,
                base - Vec3::new(0.12, 0.12, 0.0),
                Vec3::new(base.x + 0.12, base.y + 0.12, p.z + 0.7),
            );
            m.bar(Paint::Steel, Vec3::new(base.x, base.y, p.z + 0.5), p + Vec3::Z * 0.05, 0.1);
        }
    }
}

/// The hand lines between the buildings (MAP.md 7.1): posts every 10 m, a rope at chest height, a storm lamp on
/// every second post.
fn hand_lines(m: &mut ArtMesh) {
    for line in layout::HAND_LINES {
        let mut prev: Option<Vec3> = None;
        for w in line.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let len = (x1 - x0).hypot(y1 - y0);
            let n = (len / 10.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                if i == 0 && prev.is_some() {
                    continue;
                }
                let t = i as f32 / n as f32;
                let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                let z = g::height(x, y);
                let top = Vec3::new(x, y, z + 1.5);
                m.cuboid(Paint::Wood, Vec3::new(x - 0.05, y - 0.05, z - 0.2), Vec3::new(x + 0.05, y + 0.05, z + 1.5));
                if (i + (prev.is_some() as usize)) % 2 == 0 {
                    m.prism(paint_for(Tone::Lamp), top, top + Vec3::Z * 0.25, 0.1, 6);
                }
                let rope = Vec3::new(x, y, z + 1.2);
                if let Some(p) = prev {
                    m.bar(Paint::CraneYellow, p, rope, 0.03);
                }
                prev = Some(rope);
            }
        }
    }
}

/// Red flags along the skiway (the traverse road's flag line is drawn with its bed: `surface`).
fn flags(m: &mut ArtMesh) {
    let flag = |m: &mut ArtMesh, x: f32, y: f32| {
        let z = g::height(x, y);
        m.cuboid(Paint::Bark, Vec3::new(x - 0.03, y - 0.03, z - 0.2), Vec3::new(x + 0.03, y + 0.03, z + 2.4));
        m.cuboid(
            paint_for(Tone::Beacon),
            Vec3::new(x + 0.03, y - 0.01, z + 1.9),
            Vec3::new(x + 0.6, y + 0.01, z + 2.35),
        );
    };
    let mut y = 150.0;
    while y < 630.0 {
        flag(m, 757.0, y);
        flag(m, 803.0, y);
        y += 40.0;
    }
}

/// The station turrets' mounts (PICKET), facing their arcs. Asleep, they look the same: the turret entities that
/// read station power are a request for the coordinator.
fn turrets(m: &mut ArtMesh) {
    for t in &Data::embedded().features.turrets {
        let (x, y, z) = t.at;
        let base = Vec3::new(x, y, z);
        m.prism(Paint::SteelDark, base, base + Vec3::Z * 1.1, 0.3, 8);
        let head = base + Vec3::Z * 1.1;
        m.cuboid(Paint::Olive, head + Vec3::new(-0.4, -0.4, 0.0), head + Vec3::new(0.4, 0.4, 0.5));
        let yaw = t.yaw_deg.to_radians();
        let f = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let muzzle = head + Vec3::Z * 0.25 + f * 1.2;
        m.bar(Paint::SteelDark, head + Vec3::Z * 0.25 + f * 0.35, muzzle, 0.12);
        m.prism(paint_for(Tone::Beacon), head + Vec3::Z * 0.5, head + Vec3::Z * 0.62, 0.1, 6);
    }
}
