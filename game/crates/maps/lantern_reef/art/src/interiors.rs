//! The rooms behind the glass and inside the outbuildings, lived in (Harbour's warehouse depth): the built pieces
//! that are furniture or machines drawn as what they are, each in its collision box (planters with shrubs, grow beds
//! with crops, cargo pods, the Ventworks' turbines and membrane racks, the Pelican as a submarine, the escape
//! capsules, drawer banks and counters), and what a room needs round them (roof trusses with lamp fittings, shop
//! signs and awnings, paving joints and park lamps, lilies on the pond, rugs, pendant lamps and pot plants in the
//! homes, quay markings, catwalk hangers). The furniture of the fill pass is `fill.rs`.

use crate::dress::{Fr, houses, porthole, prop};
use crate::fill::{lump, membrane_rack, pod};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01, mark_lift};
use bevy::prelude::*;
use vetf_map_lantern_reef::geom::centre;
use vetf_map_lantern_reef::layout;
use vetf_map_lantern_reef::{Dist, Piece, Role};

const TAU: f32 = std::f32::consts::TAU;

/// The built pieces this module draws itself (the art skips their plain prisms).
pub fn replaces(p: &Piece) -> bool {
    match p.role {
        Role::Planter | Role::GrowBed | Role::CargoPod | Role::Turbine | Role::MembraneRack | Role::Capsule => true,
        Role::Machinery => p.dist == Dist::DryDock,
        Role::Pelican => p.prism.bottom.z < 5.0,
        _ => false,
    }
}

/// A leafy tuft: a few upright leaves.
fn tuft(m: &mut ArtMesh, base: Vec3, h: f32, paint: Paint, seed: f32) {
    for i in 0..3 {
        let a = (i as f32 / 3.0 + hash01(seed, i as f32, 401)) * TAU;
        let lean = Vec3::new(a.cos(), a.sin(), 0.0) * h * 0.45;
        m.frustum(paint, base, base + lean + Vec3::Z * h, h * 0.22, 0.0, 3);
    }
}

/// Crops on a bed's top (`x0..x1`, `y0..y1` at `z`): rows of plants, some in fruit or flower.
fn crops(m: &mut ArtMesh, f: &Fr, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, seed: f32) {
    let rows = ((y1 - y0) / 0.6).floor().max(1.0) as i32;
    let cols = ((x1 - x0) / 0.55).floor().max(1.0) as i32;
    for r in 0..rows {
        let y = y0 + (r as f32 + 0.5) * (y1 - y0) / rows as f32;
        let kind = (hash01(seed, r as f32, 402) * 3.0) as i32;
        for c in 0..cols {
            let x = x0 + (c as f32 + 0.5) * (x1 - x0) / cols as f32;
            let k = hash01(x + seed, y, 403);
            let base = f.p(x, y, z);
            match kind {
                0 => {
                    tuft(m, base, 0.3 + k * 0.2, if c % 2 == 0 { Paint::LeafLight } else { Paint::Leaf }, x + y);
                }
                1 => {
                    // a staked vine with fruit
                    m.frustum(Paint::Wood, base, base + Vec3::Z * 0.75, 0.02, 0.02, 4);
                    m.frustum(Paint::Leaf, base + Vec3::Z * 0.1, base + Vec3::Z * 0.7, 0.2, 0.09, 5);
                    if k > 0.4 {
                        let o = Vec3::new((k * 20.0).cos(), (k * 20.0).sin(), 0.0) * 0.15;
                        m.frustum(Paint::TailRed, base + o + Vec3::Z * 0.3, base + o + Vec3::Z * 0.4, 0.055, 0.055, 5);
                    }
                }
                _ => {
                    m.frustum(Paint::LeafDark, base, base + Vec3::Z * (0.16 + k * 0.1), 0.2, 0.14, 6);
                    if k > 0.55 {
                        m.frustum(
                            if k > 0.8 { Paint::Blossom } else { Paint::CoralYellow },
                            base + Vec3::Z * 0.22,
                            base + Vec3::Z * 0.3,
                            0.07,
                            0.04,
                            5,
                        );
                    }
                }
            }
        }
    }
}

/// A grow bed in its box: a timber tub, soil, crops.
fn grow_bed(m: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let f = Fr::new(Vec3::new(lo.x, lo.y, 0.0), 0.0);
    let (w, d) = (hi.x - lo.x, hi.y - lo.y);
    f.b(m, Paint::Wood, 0.0, 0.0, lo.z, w, d, hi.z - 0.14);
    for (x0, y0, x1, y1) in
        [(0.0, 0.0, w, 0.1), (0.0, d - 0.1, w, d), (0.0, 0.1, 0.1, d - 0.1), (w - 0.1, 0.1, w, d - 0.1)]
    {
        f.b(m, Paint::WoodDark, x0, y0, hi.z - 0.14, x1, y1, hi.z);
    }
    f.b(m, Paint::Topsoil, 0.1, 0.1, hi.z - 0.14, w - 0.1, d - 0.1, hi.z - 0.06);
    let mut x = 2.0;
    while x < w - 0.5 {
        f.b(m, Paint::WoodDark, x - 0.05, -0.02, lo.z, x + 0.05, d + 0.02, hi.z - 0.14);
        x += 2.0;
    }
    crops(m, &f, 0.25, 0.25, w - 0.25, d - 0.25, hi.z - 0.06, lo.x + lo.y + lo.z);
}

/// A planter in its octagon: a pale tub with a rim, a shrub with flowers.
fn planter(m: &mut ArtMesh, c: Vec2, z: f32, seed: f32) {
    let p = c.extend(z);
    m.frustum(Paint::Concrete, p, p + Vec3::Z * 0.78, 1.02, 1.16, 8);
    m.frustum(Paint::Trim, p + Vec3::Z * 0.78, p + Vec3::Z * 0.9, 1.2, 1.2, 8);
    m.frustum(Paint::Topsoil, p + Vec3::Z * 0.9, p + Vec3::Z * 0.93, 1.02, 1.02, 8);
    let f = Fr::new(p + Vec3::Z * 0.9, seed * 30.0);
    lump(
        m,
        &f,
        Paint::Leaf,
        Paint::LeafLight,
        0.95,
        0.95,
        1.25,
        &[(0.0, 0.5), (0.35, 1.0), (0.75, 0.8), (1.0, 0.35)],
        7,
        0.14,
        seed,
    );
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + seed;
        let q = f.p(a.cos() * 0.7, a.sin() * 0.7, 0.55 + hash01(seed, i as f32, 404) * 0.5);
        m.frustum(
            if i % 2 == 0 { Paint::Blossom } else { Paint::CoralYellow },
            q,
            q + Vec3::new(a.cos(), a.sin(), 0.4) * 0.12,
            0.09,
            0.05,
            5,
        );
    }
}

/// A turbine in its octagon (r 6, to z 13): a banded casing on a dark base, a domed cap, a hatch, a riser to the
/// roof and a main to the floor.
fn turbine(m: &mut ArtMesh, c: Vec2, z0: f32, z1: f32, roof: f32) {
    let p = c.extend(z0);
    let h = z1 - z0;
    // the octagon's flats are r cos(22.5) from the middle: the casing stays inside them
    let r = 6.0 * 0.92;
    m.frustum(Paint::SteelDark, p, p + Vec3::Z * 0.7, r, r, 16);
    m.frustum(Paint::Apron, p + Vec3::Z * 0.7, p + Vec3::Z * (h - 2.2), r * 0.94, r * 0.94, 16);
    for k in [0.22, 0.5] {
        m.frustum(Paint::SignalOrange, p + Vec3::Z * (h * k), p + Vec3::Z * (h * k + 0.5), r * 0.96, r * 0.96, 16);
    }
    m.frustum(Paint::SteelDark, p + Vec3::Z * (h - 2.2), p + Vec3::Z * (h - 1.9), r, r, 16);
    m.frustum(Paint::Roof, p + Vec3::Z * (h - 1.9), p + Vec3::Z * (h - 0.6), r * 0.94, r * 0.6, 16);
    m.frustum(Paint::Roof, p + Vec3::Z * (h - 0.6), p + Vec3::Z * h, r * 0.6, r * 0.3, 16);
    // the riser up to the roof
    m.frustum(Paint::Steel, p + Vec3::Z * h, Vec3::new(c.x, c.y, roof), 1.1, 1.1, 10);
    for z in [h + 1.5, h + 5.0] {
        m.frustum(Paint::SteelDark, p + Vec3::Z * z, p + Vec3::Z * (z + 0.25), 1.22, 1.22, 10);
    }
    // bolts round the casing's flange, a hatch and a gauge board on its south face
    for i in 0..16 {
        let a = (i as f32 + 0.5) / 16.0 * TAU;
        let q = p + Vec3::new(a.cos(), a.sin(), 0.0) * r * 0.97 + Vec3::Z * (h - 2.05);
        m.frustum(Paint::Steel, q, q + Vec3::new(a.cos(), a.sin(), 0.0) * 0.14, 0.09, 0.09, 5);
    }
    let f = Fr::new(p, -90.0);
    let d = r * 0.94 * (TAU / 32.0).cos();
    f.b(m, Paint::SteelDark, d - 0.02, -0.8, 0.9, d + 0.08, 0.8, 3.0);
    f.b(m, Paint::SignalOrange, d + 0.08, -0.66, 1.04, d + 0.13, 0.66, 2.86);
    m.frustum(Paint::Steel, f.p(d + 0.13, 0.0, 1.95), f.p(d + 0.2, 0.0, 1.95), 0.3, 0.3, 8);
    for (y, paint) in [(1.4, Paint::Lamp), (1.75, Paint::CoreGlow), (2.1, Paint::TailRed)] {
        porthole(m, f.p(d * 0.985, y, 2.3), f.v(1.0, 0.0, 0.0), 0.16, paint);
    }
}

/// A convex ring of the Pelican's hull at `x`: an octagon across (y, z) scaled by `k`.
fn hull_ring(x: f32, k: f32) -> Vec<Vec3> {
    let (yc, zc, hw, hh, c) = (86.0, 5.0, 4.94, 2.96, 1.7);
    [
        (hw, hh - c),
        (hw - c, hh),
        (-(hw - c), hh),
        (-hw, hh - c),
        (-hw, -(hh - c)),
        (-(hw - c), -hh),
        (hw - c, -hh),
        (hw, -(hh - c)),
    ]
    .iter()
    .map(|&(y, z)| Vec3::new(x, yc + y * k, zc + z * k))
    .collect()
}

/// A skin between rings of equal corners, closed at both ends.
fn loft(m: &mut ArtMesh, paint: Paint, rings: &[Vec<Vec3>]) {
    let mid = |r: &Vec<Vec3>| r.iter().copied().sum::<Vec3>() / r.len() as f32;
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let axis = (mid(a) + mid(b)) / 2.0;
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            let q = [a[i], a[j], b[j], b[i]];
            let n = (q[1] - q[0]).cross(q[3] - q[0]);
            let c = (q[0] + q[1] + q[2] + q[3]) / 4.0;
            m.poly(paint, &q, if n.dot(c - axis) < 0.0 { -n } else { n });
        }
    }
    let (first, last) = (&rings[0], &rings[rings.len() - 1]);
    m.poly(paint, first, mid(first) - mid(last));
    m.poly(paint, last, mid(last) - mid(first));
}

/// The Pelican, the Dry Dock's research submarine, in its hull's box (x 130-166, y 81-91, z 2-8): a chamfered hull
/// tapering to bow and stern, a viewport dome, bands and a stripe, planes, a shrouded propeller; its sail's windows.
fn pelican(m: &mut ArtMesh) {
    let stations = [(130.0, 0.34), (132.2, 0.78), (135.5, 1.0), (157.0, 1.0), (162.0, 0.72), (166.0, 0.3)];
    let rings: Vec<Vec<Vec3>> = stations.iter().map(|&(x, k)| hull_ring(x, k)).collect();
    loft(m, Paint::ShipWhite, &rings);
    // the navy belly band and the yellow stripe along the flats, bands round the hull
    let f = Fr::new(Vec3::new(0.0, 86.0, 0.0), 0.0);
    for sy in [-1.0, 1.0] {
        f.b(m, Paint::HullBlue, 135.5, sy * 4.94, 3.76, 157.0, sy * 4.99, 4.6);
        f.b(m, Paint::CraneYellow, 135.5, sy * 4.94, 4.6, 157.0, sy * 4.985, 4.85);
        for x in [139.0, 144.0, 149.0, 154.0] {
            porthole(m, f.p(x, sy * 4.94, 5.6), f.v(0.0, sy, 0.0), 0.34, Paint::Lamp);
        }
        // the bow and stern planes (inside the box)
        f.b(m, Paint::HullBlue, 132.4, sy * 3.4, 4.9, 134.4, sy * 4.9, 5.1);
        f.b(m, Paint::HullBlue, 161.0, sy * 3.0, 4.9, 163.6, sy * 4.9, 5.1);
    }
    for x in [137.0, 146.0, 155.5] {
        loft(m, Paint::Steel, &[hull_ring(x - 0.12, 1.006), hull_ring(x + 0.12, 1.006)]);
    }
    // the viewport: a glazed dome in a dark ring at the bow
    m.frustum(Paint::SteelDark, Vec3::new(130.25, 86.0, 5.0), Vec3::new(129.98, 86.0, 5.0), 1.05, 1.0, 12);
    m.frustum(
        Paint::SeaGlass,
        Vec3::new(130.0, 86.0, 5.0),
        Vec3::new(130.0, 86.0, 5.0) + Vec3::NEG_X * 0.02,
        0.86,
        0.86,
        12,
    );
    // the rudder and the propeller in its shroud at the stern
    f.b(m, Paint::HullBlue, 162.2, -0.1, 5.4, 165.4, 0.1, 7.9);
    f.b(m, Paint::HullBlue, 162.2, -0.1, 2.1, 165.4, 0.1, 4.6);
    m.frustum(Paint::SteelDark, Vec3::new(165.2, 86.0, 5.0), Vec3::new(165.95, 86.0, 5.0), 1.5, 1.4, 12);
    m.frustum(Paint::Brass, Vec3::new(165.4, 86.0, 5.0), Vec3::new(165.99, 86.0, 5.0), 0.3, 0.2, 8);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        m.frustum(
            Paint::Brass,
            Vec3::new(165.7, 86.0, 5.0),
            Vec3::new(165.7, 86.0 + a.cos() * 1.3, 5.0 + a.sin() * 1.3),
            0.16,
            0.36,
            4,
        );
    }
    // the sail (z 8-10.5, x 141-150, y 84-88): a window band, a hatch, masts
    let s = Fr::new(Vec3::new(141.0, 84.0, 8.0), 0.0);
    s.b(m, Paint::HullBlue, -0.03, -0.03, 0.012, 9.03, 4.03, 0.3);
    s.b(m, Paint::WindowFrame, -0.05, 0.5, 1.2, 0.0, 3.5, 2.0);
    s.b(m, Paint::Lamp, -0.07, 0.62, 1.3, -0.05, 3.38, 1.9);
    for sy in [-0.04, 4.0] {
        s.b(m, Paint::WindowFrame, 0.4, sy, 1.2, 4.0, sy + 0.04, 2.0);
        s.b(m, Paint::Lamp, 0.52, sy - 0.015, 1.3, 3.88, sy + 0.055, 1.9);
        s.b(m, Paint::CraneYellow, 5.0, sy - 0.01, 0.7, 8.5, sy + 0.05, 1.5);
    }
    s.c(m, Paint::SteelDark, (6.0, 2.0, 2.5), (6.0, 2.0, 2.62), 0.6, 10);
    s.c(m, Paint::Steel, (7.6, 1.2, 2.5), (7.6, 1.2, 4.6), 0.09, 6);
    s.c(m, Paint::Steel, (7.9, 2.8, 2.5), (7.9, 2.8, 3.8), 0.12, 6);
    s.f(m, Paint::TailRed, (7.6, 1.2, 4.6), (7.6, 1.2, 4.8), 0.1, 0.06, 6);
    s.b(m, Paint::Trim, 0.0, 0.0, 2.5, 9.0, 0.08, 2.58);
    s.b(m, Paint::Trim, 0.0, 3.92, 2.5, 9.0, 4.0, 2.58);
}

/// An ascent capsule in its octagon (r 1.2, 3 m): a white body with an orange nose and band, a lit hatch window, a
/// docking ring at its foot.
fn capsule(m: &mut ArtMesh, c: Vec2, z0: f32) {
    let p = c.extend(z0);
    let r = 1.1;
    m.frustum(Paint::SteelDark, p, p + Vec3::Z * 0.25, r, r, 12);
    m.frustum(Paint::ShipWhite, p + Vec3::Z * 0.25, p + Vec3::Z * 2.0, r * 0.94, r * 0.94, 12);
    m.frustum(Paint::CoralOrange, p + Vec3::Z * 1.2, p + Vec3::Z * 1.5, r * 0.96, r * 0.96, 12);
    m.frustum(Paint::CoralOrange, p + Vec3::Z * 2.0, p + Vec3::Z * 2.75, r * 0.94, r * 0.45, 12);
    m.frustum(Paint::SteelDark, p + Vec3::Z * 2.75, p + Vec3::Z * 3.0, r * 0.45, r * 0.3, 12);
    let out = Vec3::NEG_Y;
    porthole(m, p + Vec3::Z * 0.95 + out * r * 0.94 * (TAU / 24.0).cos(), out, 0.36, Paint::Lamp);
    for s in [-1.0, 1.0] {
        m.frustum(
            Paint::Steel,
            p + Vec3::new(s * 0.75, -0.62, 0.4),
            p + Vec3::new(s * 0.75, -0.62, 1.8),
            0.04,
            0.04,
            5,
        );
    }
}

/// Draws the built pieces this module replaces, and dresses the others it knows.
pub fn pieces(m: &mut ArtMesh, pieces: &[Piece]) {
    let mut pelican_done = false;
    let mut pod_n = 0;
    for p in pieces {
        let (lo, hi) = p.prism.bounds();
        let c = centre(&p.prism.pts);
        match p.role {
            Role::Planter => planter(m, c, lo.z, c.x + c.y),
            Role::GrowBed => grow_bed(m, lo, hi),
            Role::CargoPod => {
                let f = Fr::new(Vec3::new(c.x, c.y, lo.z), if pod_n % 2 == 0 { 0.0 } else { 180.0 });
                let body = [Paint::HullBlue, Paint::CraneYellow, Paint::Box(2), Paint::CoralOrange][pod_n % 4];
                pod(m, &f, hi.x - lo.x, hi.y - lo.y, hi.z - lo.z, body, false, c.x);
                pod_n += 1;
            }
            Role::Turbine => turbine(m, c, lo.z, hi.z, layout::VENTWORKS.top),
            Role::MembraneRack => {
                let f = Fr::new(Vec3::new(c.x, c.y, lo.z), 0.0);
                membrane_rack(m, &f, hi.x - lo.x, hi.y - lo.y, hi.z - lo.z);
            }
            Role::Machinery if p.dist == Dist::DryDock => {
                let f = Fr::new(Vec3::new(c.x, c.y, lo.z), 90.0);
                crate::fill::pump(m, &f, hi.y - lo.y, hi.x - lo.x, hi.z - lo.z);
            }
            Role::Capsule => capsule(m, c, lo.z),
            Role::Pelican if lo.z < 5.0 && !pelican_done => {
                pelican(m);
                pelican_done = true;
            }
            Role::Drawers => drawers(m, lo, hi),
            Role::Counter => long_counter(m, lo, hi),
            Role::Catwalk => catwalk(m, lo, hi),
            Role::Cradle => {
                // the Pelican's cradles: hazard bands and a padded saddle
                let f = Fr::new(Vec3::new(lo.x, lo.y, lo.z), 0.0);
                let (w, d, h) = (hi.x - lo.x, hi.y - lo.y, hi.z - lo.z);
                for (y0, y1) in [(-0.02, 0.5), (d - 0.5, d + 0.02)] {
                    f.b(m, Paint::Hazard, -0.02, y0, h - 0.6, w + 0.02, y1, h - 0.3);
                }
                f.b(m, Paint::Rubber, 0.2, 1.0, h, w - 0.2, d - 1.0, h + 0.04);
            }
            Role::ShopWall if (lo.z - 6.4).abs() < 0.05 => shop_sign(m, c, hi.z, pieces.len() as f32 + c.x * 3.0 + c.y),
            _ => {}
        }
    }
}

/// A drawer bank (the Archive's seed drawers) dressed on its faces: rows of drawer fronts with brass pulls, a cap.
fn drawers(m: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let f = Fr::new(Vec3::new(lo.x, lo.y, lo.z), 0.0);
    let (w, d, h) = (hi.x - lo.x, hi.y - lo.y, hi.z - lo.z);
    f.b(m, Paint::Trim, -0.03, -0.03, h, w + 0.03, d + 0.03, h + 0.05);
    f.b(m, Paint::WoodDark, -0.013, -0.013, 0.02, w + 0.013, d + 0.013, 0.12);
    // the long faces carry the drawers
    let along_x = w >= d;
    let (len, rows) = (if along_x { w } else { d }, 5);
    let cols = (len / 0.9).round().max(1.0) as i32;
    let (cw, rh) = (len / cols as f32, (h - 0.2) / rows as f32);
    for side in [0.0, 1.0] {
        for c in 0..cols {
            for r in 0..rows {
                let (a, b) = (c as f32 * cw + 0.04, (c + 1) as f32 * cw - 0.04);
                let (z0, z1) = (0.16 + r as f32 * rh, 0.16 + (r + 1) as f32 * rh - 0.06);
                let paint = if (c + r) % 5 == 0 { Paint::Ice } else { Paint::Wood };
                let (pa, pb) = ((a + b) / 2.0 - 0.12, (a + b) / 2.0 + 0.12);
                let pz = (z0 + z1) / 2.0;
                if along_x {
                    let (y0, y1) = if side < 0.5 { (-0.017, 0.01) } else { (d - 0.01, d + 0.017) };
                    f.b(m, paint, a, y0, z0, b, y1, z1);
                    f.b(m, Paint::Brass, pa, y0 - 0.02, pz - 0.02, pb, y1 + 0.02, pz + 0.02);
                } else {
                    let (x0, x1) = if side < 0.5 { (-0.017, 0.01) } else { (w - 0.01, w + 0.017) };
                    f.b(m, paint, x0, a, z0, x1, b, z1);
                    f.b(m, Paint::Brass, x0 - 0.02, pa, pz - 0.02, x1 + 0.02, pb, pz + 0.02);
                }
            }
        }
    }
}

/// A long counter (the Wet Dock's workshop bench, the Archive's desk): a pale top, panelled fronts, things on it.
fn long_counter(m: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let (w, d) = (hi.x - lo.x, hi.y - lo.y);
    let (f, len, wid) = if w >= d {
        (Fr::new(Vec3::new(lo.x, lo.y, lo.z), 0.0), w, d)
    } else {
        (Fr::new(Vec3::new(hi.x, lo.y, lo.z), 90.0), d, w)
    };
    let h = hi.z - lo.z;
    f.b(m, Paint::Trim, -0.03, -0.03, h, len + 0.03, wid + 0.03, h + 0.05);
    let n = (len / 1.0).round().max(1.0) as i32;
    for i in 0..n {
        let (a, b) = (i as f32 * len / n as f32 + 0.05, (i + 1) as f32 * len / n as f32 - 0.05);
        for (y0, y1) in [(-0.03, 0.0), (wid, wid + 0.03)] {
            f.b(m, Paint::WoodDark, a, y0, 0.12, b, y1, h - 0.1);
            f.b(m, Paint::Steel, (a + b) / 2.0 - 0.1, y0 - 0.02, h - 0.24, (a + b) / 2.0 + 0.1, y1 + 0.02, h - 0.2);
        }
        // on the top: a screen, a toolbox or a lamp by turns
        let x = (a + b) / 2.0;
        let z = h + 0.05;
        match (i + (lo.x as i32)) % 4 {
            0 => {
                f.b(m, Paint::SteelDark, x - 0.06, wid * 0.5 - 0.06, z, x + 0.06, wid * 0.5 + 0.06, z + 0.16);
                f.b(m, Paint::SteelDark, x - 0.3, wid * 0.5 - 0.03, z + 0.12, x + 0.3, wid * 0.5 + 0.03, z + 0.5);
                f.b(m, Paint::CoreGlow, x - 0.26, wid * 0.5 - 0.04, z + 0.16, x + 0.26, wid * 0.5 + 0.04, z + 0.46);
            }
            1 => {
                f.b(m, Paint::TailRed, x - 0.28, wid * 0.3, z, x + 0.28, wid * 0.3 + 0.3, z + 0.22);
                f.b(m, Paint::SteelDark, x - 0.16, wid * 0.3 + 0.12, z + 0.22, x + 0.16, wid * 0.3 + 0.18, z + 0.27);
            }
            2 => {
                f.c(m, Paint::Brass, (x, wid * 0.7, z), (x, wid * 0.7, z + 0.34), 0.025, 5);
                f.f(m, Paint::Lamp, (x, wid * 0.7, z + 0.28), (x, wid * 0.7, z + 0.44), 0.16, 0.08, 8);
            }
            _ => {
                f.b(m, Paint::Cardboard, x - 0.22, wid * 0.4, z, x + 0.22, wid * 0.4 + 0.34, z + 0.26);
            }
        }
    }
}

/// A catwalk: toe boards on both edges, joists under it, hanger rods up to the roof.
fn catwalk(m: &mut ArtMesh, lo: Vec3, hi: Vec3) {
    let (w, d) = (hi.x - lo.x, hi.y - lo.y);
    let (f, len, wid) = if w >= d {
        (Fr::new(Vec3::new(lo.x, lo.y, 0.0), 0.0), w, d)
    } else {
        (Fr::new(Vec3::new(hi.x, lo.y, 0.0), 90.0), d, w)
    };
    let top = layout::VENTWORKS.top;
    for y in [0.0, wid - 0.05] {
        f.b(m, Paint::CraneYellow, 0.0, y, hi.z, len, y + 0.05, hi.z + 0.14);
    }
    f.b(m, Paint::SteelDark, 0.0, 0.0, lo.z - 0.2, len, 0.12, lo.z);
    f.b(m, Paint::SteelDark, 0.0, wid - 0.12, lo.z - 0.2, len, wid, lo.z);
    let n = (len / 4.0).round().max(1.0) as i32;
    for i in 0..=n {
        let x = (len * i as f32 / n as f32).clamp(0.06, len - 0.06);
        f.b(m, Paint::SteelDark, x - 0.06, 0.12, lo.z - 0.16, x + 0.06, wid - 0.12, lo.z);
        for y in [0.03, wid - 0.03] {
            f.c(m, Paint::Steel, (x, y, hi.z), (x, y, top), 0.035, 5);
        }
    }
}

/// A shop's sign and awning over its door (the lintel's middle at `c`, its top at `top`), facing the park.
fn shop_sign(m: &mut ArtMesh, c: Vec2, top: f32, seed: f32) {
    let park = layout::COMMONS.c;
    let inward = (park - c).normalize();
    let f = Fr { o: c.extend(0.0), ux: inward.perp(), uy: inward };
    let k = (hash01(seed, 1.0, 410) * 5.0) as usize % 5;
    let (board, stripe) = [
        (Paint::CraneYellow, Paint::SignCoral),
        (Paint::SignTeal, Paint::Trim),
        (Paint::SignCoral, Paint::Trim),
        (Paint::StsBlue, Paint::CraneYellow),
        (Paint::SpindleMint, Paint::SignTeal),
    ][k];
    // the board on the lintel, a symbol on it, a lamp over it
    f.b(m, Paint::WindowFrame, -1.3, 0.15, top - 1.25, 1.3, 0.22, top - 0.35);
    f.b(m, board, -1.22, 0.22, top - 1.17, 1.22, 0.26, top - 0.43);
    match k % 3 {
        0 => f.c(m, stripe, (-0.0, 0.26, top - 0.8), (0.0, 0.3, top - 0.8), 0.24, 8),
        1 => f.b(m, stripe, -0.8, 0.26, top - 0.9, 0.8, 0.29, top - 0.7),
        _ => {
            for s in [-0.5, 0.0, 0.5] {
                f.b(m, stripe, s - 0.12, 0.26, top - 1.0, s + 0.12, 0.29, top - 0.6);
            }
        }
    }
    f.b(m, Paint::SteelDark, -0.2, 0.15, top - 0.3, 0.2, 0.6, top - 0.24);
    f.b(m, Paint::Lamp, -0.15, 0.3, top - 0.36, 0.15, 0.56, top - 0.3);
    // the awning under it: stripes sloping out over the door, above head height
    let z = top - 1.3;
    let n = 6;
    for i in 0..n {
        let (a, b) = (-1.5 + 3.0 * i as f32 / n as f32, -1.5 + 3.0 * (i + 1) as f32 / n as f32);
        let paint = if i % 2 == 0 { board } else { Paint::Trim };
        f.bz(m, paint, a, 0.16, b, 1.0, &|_, y| z - (y - 0.15) * 0.35, &|_, y| z + 0.06 - (y - 0.15) * 0.35);
    }
    for s in [-1.45, 1.45] {
        f.bar(m, Paint::SteelDark, (s, 0.15, z - 0.35), (s, 1.0, z - 0.28), 0.04);
    }
}

/// Roof trusses across a building's short span with lamp fittings under them (Harbour's warehouse).
fn trusses(m: &mut ArtMesh, r: (f32, f32, f32, f32), top: f32, step: f32, lamps: usize) {
    let (x0, y0, x1, y1) = (r.0 + layout::WALL_T, r.1 + layout::WALL_T, r.2 - layout::WALL_T, r.3 - layout::WALL_T);
    let (zt, zb) = (top - 0.14, top - 0.95);
    let mut x = x0 + step / 2.0;
    while x < x1 - 1.0 {
        m.bar(Paint::SteelDark, Vec3::new(x, y0, zb), Vec3::new(x, y1, zb), 0.14);
        m.bar(Paint::SteelDark, Vec3::new(x, y0, zt), Vec3::new(x, y1, zt), 0.14);
        let n = ((y1 - y0) / 2.6).round().max(2.0) as i32;
        for i in 0..n {
            let (a, b) = (y0 + (y1 - y0) * i as f32 / n as f32, y0 + (y1 - y0) * (i + 1) as f32 / n as f32);
            let (za, zc) = if i % 2 == 0 { (zb, zt) } else { (zt, zb) };
            m.bar(Paint::SteelDark, Vec3::new(x, a, za), Vec3::new(x, b, zc), 0.08);
        }
        for i in 0..lamps {
            let y = y0 + (y1 - y0) * (i as f32 + 0.5) / lamps as f32;
            let lx = x + step / 2.0;
            if lx < x1 - 1.0 {
                m.cuboid(
                    Paint::SteelDark,
                    Vec3::new(lx - 0.28, y - 0.95, zb - 0.22),
                    Vec3::new(lx + 0.28, y + 0.95, zb - 0.1),
                );
                m.cuboid(
                    Paint::Lamp,
                    Vec3::new(lx - 0.2, y - 0.85, zb - 0.27),
                    Vec3::new(lx + 0.2, y + 0.85, zb - 0.22),
                );
                m.bar(Paint::SteelDark, Vec3::new(lx, y, zb - 0.1), Vec3::new(lx, y, top), 0.035);
            }
        }
        x += step;
    }
    // purlins along the building
    for k in 1..4 {
        let y = y0 + (y1 - y0) * k as f32 / 4.0;
        m.bar(Paint::SteelDark, Vec3::new(x0, y, zt), Vec3::new(x1, y, zt), 0.1);
    }
}

/// A flat line on a floor from `a` to `b`, `w` wide.
fn line(m: &mut ArtMesh, paint: Paint, a: Vec2, b: Vec2, w: f32, z: f32) {
    let len = a.distance(b);
    if len < 1e-3 {
        return;
    }
    let u = (b - a) / len;
    let v = u.perp() * w / 2.0;
    let z = z + mark_lift(paint) + 0.004;
    let n = (len / 6.0).ceil() as i32;
    for i in 0..n {
        let (p, q) = (a + u * (len * i as f32 / n as f32), a + u * (len * (i + 1) as f32 / n as f32));
        m.poly(paint, &[(p - v).extend(z), (q - v).extend(z), (q + v).extend(z), (p + v).extend(z)], Vec3::Z);
    }
}

/// A pot plant on a floor.
fn pot_plant(m: &mut ArtMesh, p: Vec3, seed: f32) {
    let pot = [Paint::SignCoral, Paint::Trim, Paint::SignTeal][(hash01(seed, 2.0, 420) * 3.0) as usize % 3];
    m.frustum(pot, p, p + Vec3::Z * 0.4, 0.2, 0.28, 8);
    m.frustum(Paint::Topsoil, p + Vec3::Z * 0.4, p + Vec3::Z * 0.42, 0.24, 0.24, 8);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + seed;
        let tip = p
            + Vec3::new(a.cos(), a.sin(), 0.0) * (0.35 + hash01(seed, i as f32, 421) * 0.2)
            + Vec3::Z * (1.0 + hash01(i as f32, seed, 422) * 0.5);
        m.frustum(if i % 2 == 0 { Paint::Leaf } else { Paint::LeafLight }, p + Vec3::Z * 0.42, tip, 0.1, 0.0, 3);
    }
}

/// What the rooms need round their furniture.
pub fn rooms(m: &mut ArtMesh) {
    // --- the outbuildings: trusses and lamp fittings under every roof
    for h in houses() {
        let (step, lamps) = match h.dist {
            Dist::Bubbles => (6.0, 1),
            Dist::Ventworks => (8.0, 4),
            _ => (8.0, 3),
        };
        trusses(m, h.b.r, h.b.top, step, lamps);
    }
    // --- the Wet Dock: the moon pool's hazard edge and bollards, a ladder into it
    let (px0, py0, px1, py1) = layout::MOON_POOL;
    let z = layout::FLOOR;
    let o = 0.45;
    let v = Vec2::new;
    for (a, b) in [
        (v(px0 - o, py0 - o), v(px1 + o, py0 - o)),
        (v(px1 + o, py0 - o), v(px1 + o, py1 + o)),
        (v(px1 + o, py1 + o), v(px0 - o, py1 + o)),
        (v(px0 - o, py1 + o), v(px0 - o, py0 - o)),
    ] {
        line(m, Paint::LineYellow, a, b, 0.22, z);
    }
    let mut x = px0 + 3.0;
    while x < px1 - 1.0 {
        for y in [py0 - 1.1, py1 + 1.1] {
            m.frustum(Paint::SteelDark, Vec3::new(x, y, z), Vec3::new(x, y, z + 0.38), 0.16, 0.14, 8);
            m.frustum(Paint::CraneYellow, Vec3::new(x, y, z + 0.38), Vec3::new(x, y, z + 0.48), 0.22, 0.22, 8);
        }
        x += 6.0;
    }
    for y in [py0 + 0.03, py0 + 0.5] {
        m.bar(Paint::Steel, Vec3::new(px0 + 0.03, y, z - 3.5), Vec3::new(px0 + 0.03, y, z + 0.9), 0.06);
    }
    for k in 0..9 {
        let lz = z - 3.3 + k as f32 * 0.45;
        m.bar(Paint::Steel, Vec3::new(px0 + 0.03, py0 + 0.03, lz), Vec3::new(px0 + 0.03, py0 + 0.5, lz), 0.045);
    }
    // --- the Ventworks: walkways marked round the turbines
    for (x0, y0, x1, y1) in [(444.0, 113.5, 476.0, 130.5)] {
        for (a, b) in [(v(x0, y0), v(x1, y0)), (v(x1, y0), v(x1, y1)), (v(x1, y1), v(x0, y1)), (v(x0, y1), v(x0, y0))] {
            line(m, Paint::LineYellow, a, b, 0.16, z);
        }
    }
    // --- the Archive: a blue runner from the south ramp to the vault's bridge
    let af = layout::ARCHIVE.floor;
    line(m, Paint::StsBlue, v(300.0, 400.4), v(300.0, 401.8), 2.6, af);
    // --- the Commons: paving joints in rings and spokes, park lamps, lilies on the pond, flowers on the island
    let c = layout::COMMONS.c;
    for r in [24.0, 28.5, 33.0, 37.5] {
        let n = 64;
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            line(m, Paint::Joint, c + Vec2::from_angle(a) * r, c + Vec2::from_angle(b) * r, 0.06, z);
        }
    }
    for i in 0..32 {
        let a = (i as f32 + 0.5) / 32.0 * TAU;
        line(m, Paint::Joint, c + Vec2::from_angle(a) * 21.4, c + Vec2::from_angle(a) * 40.5, 0.06, z);
    }
    for q in 0..8 {
        let a = (45.0 * q as f32).to_radians() + 0.12;
        let p = c + Vec2::from_angle(a) * 30.0;
        prop(m, "street_lamp", p.extend(z), a.to_degrees() + 180.0, 0.58);
    }
    let pond_z = vetf_map_lantern_reef::data::ReefData::get().water.pond_z;
    for i in 0..26 {
        let fi = i as f32;
        let a = hash01(fi, 1.0, 430) * TAU;
        let r = layout::ISLAND_R + 1.6 + hash01(fi, 2.0, 431) * (layout::POND_R - layout::ISLAND_R - 3.2);
        let p = (c + Vec2::from_angle(a) * r).extend(pond_z + 0.015);
        // clear of the four bridges
        if (0..4).any(|k| {
            ((a.to_degrees() - 90.0 * k as f32 + 540.0).rem_euclid(360.0) - 180.0).abs() * r.to_radians() < 2.4
        }) {
            continue;
        }
        let pr = 0.3 + hash01(fi, 3.0, 432) * 0.3;
        m.frustum(Paint::LeafLight, p, p + Vec3::Z * 0.02, pr, pr, 7);
        if i % 3 == 0 {
            m.frustum(Paint::Blossom, p + Vec3::Z * 0.02, p + Vec3::Z * 0.14, 0.1, 0.16, 6);
            m.frustum(Paint::CoralYellow, p + Vec3::Z * 0.1, p + Vec3::Z * 0.17, 0.05, 0.05, 5);
        }
    }
    for i in 0..40 {
        let fi = i as f32;
        let a = hash01(fi, 4.0, 433) * TAU;
        let r = 3.6 + hash01(fi, 5.0, 434) * (layout::ISLAND_R - 4.4);
        let p = (c + Vec2::from_angle(a) * r).extend(layout::ISLAND_Z);
        tuft(m, p, 0.22 + hash01(fi, 6.0, 435) * 0.2, if i % 2 == 0 { Paint::LeafLight } else { Paint::LeafDark }, fi);
        if i % 4 == 0 {
            m.frustum(
                [Paint::Blossom, Paint::CoralYellow, Paint::Trim][i % 3],
                p + Vec3::new(0.2, 0.1, 0.12),
                p + Vec3::new(0.2, 0.1, 0.2),
                0.07,
                0.04,
                5,
            );
        }
    }
    // --- the homes: a rug, a pendant lamp under the cap, pot plants by the glass
    for (i, b) in layout::BUBBLES.iter().enumerate() {
        let r = b.tiers[0].0;
        let rug = [Paint::SpindleCoral, Paint::SpindleSky, Paint::SpindleButter, Paint::SpindleMint][i % 4];
        let rc = b.c + Vec2::from_angle(i as f32 * 1.9) * r * 0.25;
        let pts: Vec<Vec2> = (0..10).map(|k| rc + Vec2::from_angle(k as f32 / 10.0 * TAU) * 2.2).collect();
        let rz = z + mark_lift(rug) + 0.004;
        for k in 0..10 {
            m.poly(rug, &[rc.extend(rz), pts[k].extend(rz), pts[(k + 1) % 10].extend(rz)], Vec3::Z);
        }
        let pts: Vec<Vec2> = (0..10).map(|k| rc + Vec2::from_angle(k as f32 / 10.0 * TAU) * 1.5).collect();
        let rz = rz + 0.004;
        for k in 0..10 {
            m.poly(
                Paint::Trim,
                &[
                    pts[k].extend(rz),
                    pts[(k + 1) % 10].extend(rz),
                    (rc + (pts[(k + 1) % 10] - rc) * 0.9).extend(rz),
                    (rc + (pts[k] - rc) * 0.9).extend(rz),
                ],
                Vec3::Z,
            );
        }
        // the pendant: a rod from the cap's glass, a shade, a bulb
        let cap = b.tiers[1].1;
        let p = b.c.extend(cap - 4.2);
        m.frustum(Paint::SteelDark, b.c.extend(cap - 0.3), p + Vec3::Z * 0.5, 0.03, 0.03, 5);
        m.frustum(Paint::Brass, p + Vec3::Z * 0.5, p, 0.2, 0.75, 10);
        m.frustum(Paint::Lamp, p + Vec3::Z * 0.12, p - Vec3::Z * 0.1, 0.22, 0.22, 8);
        for k in 0..4 {
            let a = (k as f32 * 90.0 + 40.0 + i as f32 * 23.0).to_radians();
            pot_plant(m, (b.c + Vec2::from_angle(a) * (r - 1.6)).extend(z), b.c.x + k as f32);
        }
    }
    // --- the Greenhouse: grow lamps hanging in rows over the aisle beds, hoses on reels by the partition
    for x in [141.0, 157.0, 163.0] {
        let p = Vec3::new(x, 300.0, 8.4);
        m.cuboid(Paint::SteelDark, p + Vec3::new(-2.6, -0.3, 0.0), p + Vec3::new(2.6, 0.3, 0.12));
        m.cuboid(Paint::GrowLight, p + Vec3::new(-2.5, -0.24, -0.05), p + Vec3::new(2.5, 0.24, 0.0));
        for s in [-2.2, 2.2] {
            m.bar(Paint::SteelDark, p + Vec3::new(s, 0.0, 0.12), p + Vec3::new(s, 0.0, 5.3), 0.03);
        }
    }
}

/// Plants on a carousel tray's top (the tray is a mover: this goes into its mesh, at its rest pose).
pub fn tray_plants(m: &mut ArtMesh, lo: Vec3, hi: Vec3, seed: f32) {
    let f = Fr::new(Vec3::new(lo.x, lo.y, 0.0), 0.0);
    let (w, d) = (hi.x - lo.x, hi.y - lo.y);
    for (x0, y0, x1, y1) in
        [(0.0, 0.0, w, 0.06), (0.0, d - 0.06, w, d), (0.0, 0.06, 0.06, d - 0.06), (w - 0.06, 0.06, w, d - 0.06)]
    {
        f.b(m, Paint::Trim, x0, y0, hi.z, x1, y1, hi.z + 0.1);
    }
    f.b(m, Paint::Topsoil, 0.06, 0.06, hi.z, w - 0.06, d - 0.06, hi.z + 0.04);
    crops(m, &f, 0.2, 0.2, w - 0.2, d - 0.2, hi.z + 0.04, seed);
}
