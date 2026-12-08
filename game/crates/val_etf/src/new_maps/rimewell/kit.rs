//! RIMEWELL's kit: each collision brush's role modelled in exactly its box (Harbour Yard's rule: what you see is what
//! you stand on and shoot at), the frames in its doors and windows, and the props that have no collision of their own
//! (zipline cables and masts, hand lines and their storm lamps, traverse and skiway flags, the turrets' mounts).

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, box_corners, design_box, hash01, to_design};
use bevy::math::Vec3;
use vetf_sim::level::Level;
use vetf_sim::maps::new_maps::rimewell::data::Data;
use vetf_sim::maps::new_maps::rimewell::ground as g;
use vetf_sim::maps::new_maps::rimewell::layout::{self, ArtOpening, Bldg, OpeningKind, Piece, RimeArt, Role};
use vetf_sim::movement::collision::Look;

/// How thick the snow caps on roofs are (drawn inside the roof's box).
const CAP: f32 = 0.12;

/// Builds the station: every piece, every opening's frame, and the props.
pub fn build(art: &RimeArt, level: &Level, m: &mut ArtMesh) {
    for p in &art.pieces {
        piece(m, p);
    }
    for o in &art.openings {
        opening(m, o);
    }
    ziplines(m, level);
    hand_lines(m);
    flags(m);
    turrets(m);
    hall_lamps(m);
    barn_pit(m);
    hold_dressing(m);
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

/// A slatted wind fence along its box's long side: posts every 2.5 m, four orange boards with gaps between.
fn wind_fence(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (l0, l1) = if along_x { (a.x, b.x) } else { (a.y, b.y) };
    let (c0, c1) = if along_x { (a.y, b.y) } else { (a.x, b.x) };
    let mid = (c0 + c1) / 2.0;
    let pt = |l: f32, c: f32, z: f32| if along_x { Vec3::new(l, c, z) } else { Vec3::new(c, l, z) };
    let n = ((l1 - l0) / 2.5).ceil().max(1.0) as usize;
    for i in 0..=n {
        let l = (l0 + 0.06 + (l1 - l0 - 0.12) * i as f32 / n as f32).clamp(l0 + 0.06, l1 - 0.06);
        m.cuboid(Paint::SteelDark, pt(l - 0.06, c0, a.z - 0.3), pt(l + 0.06, c1, b.z));
    }
    let h = b.z - a.z;
    for (f0, f1) in [(0.12, 0.3), (0.38, 0.56), (0.64, 0.82), (0.88, 0.98)] {
        let (z0, z1) = (a.z + h * f0, a.z + h * f1);
        m.cuboid(paint_for(Tone::PlaneOrange), pt(l0 + 0.03, mid - 0.04, z0), pt(l1 - 0.03, mid + 0.04, z1));
    }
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
fn barn_wall(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    const LINING: f32 = 0.02;
    let (x0, y0, x1, y1) = layout::cat_barn_plan();
    let half = 0.2;
    let (ix0, iy0, ix1, iy1) = (x0 + half, y0 + half, x1 - half, y1 - half);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    m.cuboid(wall_paint(Bldg::CatBarn), a, b);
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

fn wall_paint(b: Bldg) -> Paint {
    match b {
        Bldg::DrillHouse | Bldg::Doghouse => paint_for(Tone::Derrick),
        Bldg::Module => paint_for(Tone::Module),
        Bldg::Tube => Paint::Steel,
        Bldg::PowerHall => paint_for(Tone::PowerBlue),
        Bldg::CatBarn => paint_for(Tone::BarnGreen),
        Bldg::MetHut => Paint::Box(3),
        Bldg::BalloonShed => Paint::Cladding,
        Bldg::Dome => paint_for(Tone::Radome),
        Bldg::Tower => Paint::Box(7),
        Bldg::Hangar => Paint::Steel,
        Bldg::Plane => paint_for(Tone::PlaneSilver),
        Bldg::Superstructure | Bldg::Bridge => paint_for(Tone::ShipWhite),
        Bldg::Hull => paint_for(Tone::ShipHull),
        Bldg::Platform => Paint::Concrete,
    }
}

fn roof_paint(b: Bldg) -> Paint {
    match b {
        Bldg::PowerHall => Paint::RoofTeal,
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

/// A box whose top face is pulled in by `inset` on every side (blocks and boulders: a chunky bevel, never outside
/// the collision box).
fn tapered(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, inset: f32) {
    let c = box_corners(a, b);
    let k = inset.min((b.x - a.x) * 0.3).min((b.y - a.y) * 0.3);
    let t = |p: Vec3, sx: f32, sy: f32| Vec3::new(p.x + sx * k, p.y + sy * k, p.z);
    m.hexa(
        paint,
        [c[0], c[1], c[2], c[3], t(c[4], 1.0, 1.0), t(c[5], -1.0, 1.0), t(c[6], -1.0, -1.0), t(c[7], 1.0, -1.0)],
    );
}

/// A rounded snow mound along the box's long axis (drifts and berms).
fn mound(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (w, c) = if along_x { (b.y - a.y, (a.y + b.y) / 2.0) } else { (b.x - a.x, (a.x + b.x) / 2.0) };
    let h = w / 2.0;
    let profile = [
        (-h, a.z),
        (h, a.z),
        (h * 0.8, b.z - (b.z - a.z) * 0.35),
        (h * 0.35, b.z),
        (-h * 0.35, b.z),
        (-h * 0.8, b.z - (b.z - a.z) * 0.35),
    ];
    if along_x { m.extrude(paint, &profile, true, c, a.x, b.x) } else { m.extrude(paint, &profile, false, c, a.y, b.y) }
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
pub fn piece(m: &mut ArtMesh, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    if let Some(rise) = p.ramp {
        let rise = to_design(rise);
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
        Role::Wall(Bldg::CatBarn) => barn_wall(m, a, b),
        Role::Wall(bl) => m.cuboid(wall_paint(bl), a, b),
        Role::Roof(Bldg::CatBarn) => {
            // a light ceiling under the roof
            m.cuboid(Paint::CabWhite, a, Vec3::new(b.x, b.y, a.z + 0.04));
            capped(m, roof_paint(Bldg::CatBarn), Vec3::new(a.x, a.y, a.z + 0.04), b);
        }
        Role::Roof(bl) => match bl {
            // the decks people walk on stay bare
            Bldg::Hull | Bldg::Superstructure | Bldg::Plane => m.cuboid(roof_paint(bl), a, b),
            _ => capped(m, roof_paint(bl), a, b),
        },
        // the ship's hold: its floor's top in deck grey (the hull's red below, outside)
        Role::Floor(Bldg::Hull) if (b.z - layout::HOLD_FLOOR).abs() < 0.01 => {
            m.cuboid(paint_for(Tone::ShipHull), a, Vec3::new(b.x, b.y, b.z - 0.05));
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.05), b);
        }
        Role::Floor(bl) => m.cuboid(floor_paint(bl, p.look), a, b),
        Role::Stair(_) => m.cuboid(Paint::Steel, a, b),
        Role::Landing(Bldg::Platform) => m.cuboid(Paint::Concrete, a, b),
        Role::Landing(_) => m.cuboid(Paint::Steel, a, b),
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
        Role::PipeRack | Role::Catwalk | Role::Stilt => m.cuboid(Paint::Steel, a, b),
        Role::Berm | Role::Drift => mound(m, paint_for(Tone::Snow), a, b),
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
        Role::Snowcat => snowcat(m, a, b),
        Role::Workbench => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Role::Pallets => {
            m.cuboid(Paint::Wood, a, Vec3::new(b.x, b.y, a.z + 0.15));
            m.cuboid(Paint::Cardboard, Vec3::new(a.x, a.y, a.z + 0.15), b);
        }
        Role::Rack => m.cuboid(Paint::RackBlue, a, b),
        Role::WindFence => wind_fence(m, a, b),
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
                capped(m, Paint::Box((hash01(a.x, a.y, 11) * 8.0) as u8), a, b);
            } else if long >= 3.5 && size.z >= 2.3 {
                capped(m, Paint::Cladding, a, b);
            } else if long <= 1.6 && size.z <= 1.4 {
                let c = (a + b) / 2.0;
                let paint = [paint_for(Tone::PlaneOrange), Paint::HullRed, Paint::RackBlue]
                    [(hash01(a.x, a.y, 12) * 3.0) as usize % 3];
                m.prism(paint, Vec3::new(c.x, c.y, a.z), Vec3::new(c.x, c.y, b.z), short / 2.0, 10);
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
        Role::Wing => {
            // the orange tip on the free end
            let tip = 2.0f32.min(size.y * 0.3);
            m.cuboid(paint_for(Tone::PlaneSilver), a, Vec3::new(b.x, b.y - tip, b.z));
            m.cuboid(paint_for(Tone::PlaneOrange), Vec3::new(a.x, b.y - tip, a.z), b);
        }
        Role::Engine => {
            let r = size.y.min(size.z) / 2.0;
            m.prism(Paint::SteelDark, Vec3::new(a.x, mid.y, mid.z), Vec3::new(b.x, mid.y, mid.z), r, 12);
        }
        Role::Nose => {
            // narrowing toward the east, its windscreen dark
            let c = box_corners(a, b);
            let k = size.y * 0.25;
            let tz = size.z * 0.3;
            let top =
                [c[4], Vec3::new(c[5].x, c[5].y + k, c[5].z - tz), Vec3::new(c[6].x, c[6].y - k, c[6].z - tz), c[7]];
            let low = [c[0], Vec3::new(c[1].x, c[1].y + k, c[1].z), Vec3::new(c[2].x, c[2].y - k, c[2].z), c[3]];
            m.hexa(paint_for(Tone::PlaneSilver), [low[0], low[1], low[2], low[3], top[0], top[1], top[2], top[3]]);
        }
        Role::TailCone => m.cuboid(paint_for(Tone::PlaneSilver), a, b),
        Role::Fin => m.cuboid(paint_for(Tone::PlaneOrange), a, b),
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
        Role::IceBlock => {
            let j = 0.25 + 0.35 * hash01(a.x, a.y, 3);
            tapered(m, paint_for(Tone::IceFace), a, b, j);
        }
        Role::Boulder => tapered(m, paint_for(Tone::Rock), a, b, 0.4 + 0.3 * hash01(a.x, a.y, 5)),
        #[allow(unreachable_patterns)]
        _ => m.cuboid(look_paint(p.look), a, b),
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

fn snowcat(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let tw = 0.7;
    let red = Paint::Box(0);
    if along_x {
        m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, a.y + tw, a.z + 1.0));
        m.cuboid(Paint::SteelDark, Vec3::new(a.x, b.y - tw, a.z), Vec3::new(b.x, b.y, a.z + 1.0));
        m.cuboid(red, Vec3::new(a.x, a.y + tw, a.z + 0.4), Vec3::new(b.x, b.y - tw, a.z + 1.8));
        m.cuboid(red, Vec3::new(a.x + (b.x - a.x) * 0.45, a.y + tw, a.z + 1.8), Vec3::new(b.x, b.y - tw, b.z));
    } else {
        m.cuboid(Paint::SteelDark, a, Vec3::new(a.x + tw, b.y, a.z + 1.0));
        m.cuboid(Paint::SteelDark, Vec3::new(b.x - tw, a.y, a.z), Vec3::new(b.x, b.y, a.z + 1.0));
        m.cuboid(red, Vec3::new(a.x + tw, a.y, a.z + 0.4), Vec3::new(b.x - tw, b.y, a.z + 1.8));
        m.cuboid(red, Vec3::new(a.x + tw, a.y + (b.y - a.y) * 0.45, a.z + 1.8), Vec3::new(b.x - tw, b.y, b.z));
    }
}

/// A door's or window's frame in its hole (and a window's glass).
pub fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let wall_along_y = b.x - a.x < b.y - a.y;
    let f = 0.08;
    let out = 0.03;
    // the frame's bars, as boxes in the wall's own axes: `s` along the wall, `t` across it
    let (s0, s1, t0, t1) =
        if wall_along_y { (a.y, b.y, a.x - out, b.x + out) } else { (a.x, b.x, a.y - out, b.y + out) };
    let bx = |s0: f32, s1: f32, z0: f32, z1: f32, t0: f32, t1: f32| {
        if wall_along_y {
            (Vec3::new(t0, s0, z0), Vec3::new(t1, s1, z1))
        } else {
            (Vec3::new(s0, t0, z0), Vec3::new(s1, t1, z1))
        }
    };
    let frame = Paint::WindowFrame;
    let mut bar = |s0: f32, s1: f32, z0: f32, z1: f32| {
        let (p, q) = bx(s0, s1, z0, z1, t0, t1);
        m.cuboid(frame, p, q);
    };
    bar(s0, s0 + f, a.z, b.z);
    bar(s1 - f, s1, a.z, b.z);
    bar(s0 + f, s1 - f, b.z - f, b.z);
    if o.kind == OpeningKind::Window {
        bar(s0 + f, s1 - f, a.z, a.z + f);
        let tm = if wall_along_y { (a.x + b.x) / 2.0 } else { (a.y + b.y) / 2.0 };
        let (p, q) = bx(s0 + f, s1 - f, a.z + f, b.z - f, tm - 0.02, tm + 0.02);
        m.cuboid(Paint::GlassClear, p, q);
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

/// Red flags along the traverse road and the skiway.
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
    let road = &g::ROAD;
    for w in road.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let len = (x1 - x0).hypot(y1 - y0);
        let (nx, ny) = (-(y1 - y0) / len, (x1 - x0) / len);
        let n = (len / 30.0).floor() as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (fx, fy) = (x + nx * (g::ROAD_W / 2.0 + 1.5) * side, y + ny * (g::ROAD_W / 2.0 + 1.5) * side);
            if g::crevasse_depth(fx, fy).is_none() {
                flag(m, fx, fy);
            }
        }
    }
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
