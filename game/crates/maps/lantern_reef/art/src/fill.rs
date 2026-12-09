//! The fill pieces (`lantern_reef.ron` `pieces`: cover, furniture, the outer field) drawn as what they are, each
//! inside its own collision shape: a boulder in a rock's cylinder, a coral head, a ribbed cargo pod, a flanged pipe
//! on its saddle, a panelled hut, a battened crate, shop counters and shelves with goods, trees, kiosks, the homes'
//! furniture, the Archive's shelves and benches, the vault's seed racks, the Ventworks' pumps, the Dry Dock's stores.
//! Small things (a till, a book, a stool, pebbles round a rock) may stand a hand's width outside it.

use crate::dress::{Fr, barnacles, weed};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::prelude::*;
use vetf_map_lantern_reef::fill::prisms;
use vetf_map_lantern_reef::layout::seabed_z;
use vetf_sim::build_mode::blockout::BlockoutPiece;

/// Draws one fill piece.
pub fn draw(m: &mut ArtMesh, p: &BlockoutPiece) {
    let [x, y, z] = p.position.map(|v| v as f32);
    let [w, d, h] = p.dimensions_m.map(|v| v as f32);
    let f = Fr::new(Vec3::new(x, y, z), p.yaw_deg as f32);
    let id = p.id.as_str();
    let seed = x * 0.37 + y * 0.73;
    let st = |s: &str| id.starts_with(s);
    let has = |s: &str| id.contains(s);
    if st("of_rock") || st("sb_rock") {
        rock(m, &f, w, d, h, &p.paint, seed);
    } else if st("of_coral") {
        coral_head(m, &f, w, d, h, &p.paint, seed, has("_s"));
    } else if st("of_pod") || st("sb_cargo") || id == "wd_cargo_1" {
        pod(m, &f, w, d, h, if p.paint == "accent" { Paint::CoralOrange } else { Paint::Steel }, z < 0.5, seed);
    } else if st("of_pipe") && has("saddle") {
        saddle(m, &f, w, d, h);
    } else if st("of_pipe") || st("vw_pipe") {
        pipe(m, &f, w, d, h, if st("vw") { Paint::SignalOrange } else { Paint::PlantTeal }, z < 0.5, seed);
    } else if st("op_") && has("wall") {
        hut_wall(m, &f, w, d, h);
    } else if st("op_") && has("roof") {
        hut_roof(m, &f, w, d, h);
    } else if has("crate") || st("wd_cargo") {
        crate_box(m, &f, w, d, h);
    } else if has("bench") && !st("ar_") {
        workbench(m, &f, w, d, h, seed);
    } else if has("shop") && has("counter") {
        counter(m, &f, w, d, h, seed);
    } else if has("shop") && has("shelf") {
        shelves(m, &f, w, d, h, Paint::Trim, Goods::Shop, seed);
    } else if st("cm_tree") && has("trunk") {
        trunk(m, &f, w, h);
    } else if st("cm_tree") && has("crown") {
        crown(m, &f, w, h, seed);
    } else if st("cm_terrace") {
        terrace(m, &f, w, d, h, seed);
    } else if st("cm_kiosk") {
        kiosk(m, &f, w, d, h, seed);
    } else if st("cm_cafe_table") {
        cafe_table(m, &f, w, h, seed);
    } else if has("_sofa") {
        sofa(m, &f, w, d, h, seed);
    } else if has("_kitchen") {
        kitchen(m, &f, w, d, h);
    } else if has("_bed") {
        bed(m, &f, w, d, h, seed);
    } else if has("_partition") {
        partition(m, &f, w, d, h, seed);
    } else if has("_bar") {
        bar(m, &f, w, d, h);
    } else if st("ar_bench") {
        lab_bench(m, &f, w, d, h, seed);
    } else if st("ar_shelf") {
        shelves(m, &f, w, d, h, Paint::Wood, Goods::Records, seed);
    } else if st("ar_case") {
        display_case(m, &f, w, d, h, seed);
    } else if st("ar_table") {
        table(m, &f, w, d, h, seed);
    } else if st("vt_rack") {
        seed_rack(m, &f, w, d, h, seed);
    } else if st("vt_chest") {
        cold_chest(m, &f, w, d, h);
    } else if st("vw_pump") {
        pump(m, &f, w, d, h);
    } else if st("vw_membrane") {
        membrane_rack(m, &f, w, d, h);
    } else if st("dd_bottle") {
        gas_bottle(m, &f, w, h, seed);
    } else if st("dd_rack") {
        shelves(m, &f, w, d, h, Paint::RackBlue, Goods::Parts, seed);
    } else if st("dd_plates") {
        plates(m, &f, w, d, h);
    } else {
        for prism in prisms(p) {
            crate::kit::prism(m, crate::kit::builder_paint(&p.paint), &prism);
        }
    }
}

// ---------------------------------------------------------------------------------------------- shapes

/// A faceted lump round the frame's z axis: `rings` of (height share, radius share) from the bottom up, `sides`
/// corners, each pulled in by up to `jitter`; its top is flat and painted `cap`. It stays inside the `rx` x `ry`
/// ellipse and under `h`.
#[allow(clippy::too_many_arguments)]
pub fn lump(
    m: &mut ArtMesh,
    f: &Fr,
    paint: Paint,
    cap: Paint,
    rx: f32,
    ry: f32,
    h: f32,
    rings: &[(f32, f32)],
    sides: usize,
    jitter: f32,
    seed: f32,
) {
    let ring = |k: usize| -> Vec<Vec3> {
        let (zs, rs) = rings[k];
        (0..sides)
            .map(|i| {
                let a = (i as f32 + if k % 2 == 1 { 0.5 } else { 0.0 }) / sides as f32 * std::f32::consts::TAU;
                let j = 1.0 - jitter * hash01(seed + k as f32 * 3.1, i as f32, 61);
                f.p(a.cos() * rx * rs * j, a.sin() * ry * rs * j, zs * h)
            })
            .collect()
    };
    let centre = f.p(0.0, 0.0, h * 0.4);
    let mut lo = ring(0);
    for k in 1..rings.len() {
        let hi = ring(k);
        for i in 0..sides {
            let j = (i + 1) % sides;
            // two triangles a side (the rings are turned half a step against each other)
            let odd = k % 2 == 1;
            let tris = if odd {
                [[lo[i], lo[j], hi[i]], [lo[j], hi[j], hi[i]]]
            } else {
                [[lo[i], lo[j], hi[j]], [lo[i], hi[j], hi[i]]]
            };
            for t in tris {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                m.poly(paint, &t, if n.dot(mid - centre) < 0.0 { -n } else { n });
            }
        }
        lo = hi;
    }
    m.poly(cap, &lo, Vec3::Z);
}

fn rock(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, paint: &str, seed: f32) {
    let stone = match paint {
        "dark" => Paint::Soot,
        "grey" => Paint::Rock,
        _ => Paint::Ash,
    };
    let r = hash01(seed, 1.0, 62);
    let cap = if r < 0.3 {
        Paint::Kelp
    } else if r < 0.45 {
        Paint::Barnacle
    } else {
        stone
    };
    let rings = [(0.0, 0.96), (0.3, 1.0), (0.68, 0.84), (1.0, 0.46 + r * 0.2)];
    lump(m, f, stone, cap, w / 2.0, d / 2.0, h, &rings, 7, 0.14, seed);
    // growth on it and pebbles round it
    for i in 0..3 {
        let a = (hash01(seed, i as f32, 63) * 360.0).to_radians();
        let out = f.v(a.cos(), a.sin(), 0.0);
        let side = Vec3::new(-out.y, out.x, 0.0);
        if hash01(seed, i as f32, 64) < 0.6 {
            barnacles(
                m,
                f.p(a.cos() * w * 0.4, a.sin() * d * 0.4, h * 0.45),
                (out + Vec3::Z * 0.5).normalize(),
                side,
                Vec3::Z,
                seed + i as f32,
            );
        }
        let b = (a + 1.3 + hash01(seed, i as f32, 65)) % std::f32::consts::TAU;
        let (px, py) = (b.cos() * (w * 0.5 + 0.5), b.sin() * (d * 0.5 + 0.5));
        let pr = 0.18 + hash01(seed, i as f32, 66) * 0.3;
        let ground = |q: Vec3| Vec3::new(q.x, q.y, seabed_z(q.y));
        let pb = ground(f.p(px, py, 0.0));
        m.frustum(
            stone,
            pb - Vec3::Z * (0.05 + 0.05 * hash01(pb.x, pb.y, 63)),
            pb + Vec3::Z * pr * 0.8,
            pr,
            pr * 0.6,
            5,
        );
        if i == 0 {
            weed(m, ground(f.p(-px, -py, 0.0)), 0.6 + r * 0.8, seed);
        }
    }
}

fn coral_paint(paint: &str) -> Paint {
    match paint {
        "accent" => Paint::CoralYellow,
        "coral" => Paint::CoralPink,
        "sage" => Paint::CoralViolet,
        _ => Paint::CoralOrange,
    }
}

#[allow(clippy::too_many_arguments)]
fn coral_head(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, paint: &str, seed: f32, small: bool) {
    let c = coral_paint(paint);
    if small {
        // a small colony of its own kind inside the cylinder
        crate::kit::coral(m, f.o - Vec3::Z * (0.04 + 0.05 * hash01(seed, 8.0, 64)), w * 0.42, hash01(seed, 2.0, 67), c);
        return;
    }
    // a brain coral: a grooved dome, a paler crown
    let rings = [(0.0, 0.9), (0.28, 1.0), (0.6, 0.86), (0.85, 0.56), (1.0, 0.22)];
    lump(m, f, c, Paint::Barnacle, w / 2.0, d / 2.0, h, &rings, 9, 0.06, seed);
    // its neighbours: a sea fan, a clutch of tube sponges, an anemone
    let a = hash01(seed, 3.0, 68) * std::f32::consts::TAU;
    let at = |k: f32, r: f32| f.p((a + k).cos() * (w * 0.5 + r), (a + k).sin() * (d * 0.5 + r), 0.0);
    sea_fan(
        m,
        at(0.0, 0.5),
        a.to_degrees() + f.ux.to_angle().to_degrees() + 90.0,
        1.1 + hash01(seed, 4.0, 69) * 0.9,
        Paint::CoralViolet,
    );
    crate::kit::coral(m, at(2.2, 0.5) - Vec3::Z * 0.083, 0.42, 0.8, Paint::CoralOrange);
    anemone(m, at(4.1, 0.45), 0.3, seed);
}

/// A sea fan: a flat lace of ribs on a short stalk, seen from both sides.
pub fn sea_fan(m: &mut ArtMesh, base: Vec3, yaw_deg: f32, h: f32, paint: Paint) {
    let f = Fr::new(base, yaw_deg);
    f.f(m, paint, (0.0, 0.0, 0.0), (0.0, 0.0, h * 0.3), 0.07, 0.05, 5);
    let n = 7;
    let tip = |i: i32, k: f32| {
        let a = (i as f32 - (n - 1) as f32 / 2.0) * 0.26;
        (a.sin() * h * 0.75 * k, 0.0, h * 0.3 + a.cos() * h * 0.72 * k)
    };
    for i in 0..n {
        f.f(m, paint, (0.0, 0.0, h * 0.3), tip(i, 1.0), 0.045, 0.02, 4);
        if i > 0 {
            for k in [0.45, 0.75] {
                f.bar(m, paint, tip(i - 1, k), tip(i, k), 0.035);
            }
        }
    }
}

/// An anemone: a stubby column and a ring of tentacles.
pub fn anemone(m: &mut ArtMesh, base: Vec3, r: f32, seed: f32) {
    let body = if hash01(seed, 5.0, 70) < 0.5 { Paint::CoralPink } else { Paint::CoralOrange };
    m.frustum(body, base, base + Vec3::Z * r * 0.9, r * 0.8, r * 0.62, 8);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = base + Vec3::Z * r * 0.9 + out * r * 0.4;
        m.frustum(
            Paint::Barnacle,
            p,
            p + out * r * 0.7 + Vec3::Z * r * (0.7 + hash01(seed, i as f32, 71) * 0.5),
            r * 0.14,
            0.03,
            4,
        );
    }
}

/// A cargo pod: a ribbed body in a dark frame on skids, a pale stripe, lifting lugs; on the seabed, sand drifted
/// against one side and barnacles.
#[allow(clippy::too_many_arguments)]
pub fn pod(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, body: Paint, outside: bool, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let e = 0.1;
    f.b(m, body, -x + 0.05, -y + 0.05, 0.14, x - 0.05, y - 0.05, h - 0.05);
    // the frame: corner posts, top and bottom rails
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::SteelDark, sx * x, sy * y, 0.0, sx * (x - e), sy * (y - e), h);
        }
        for z in [0.14, h - e] {
            f.b(m, Paint::SteelDark, sx * x, -y + e, z, sx * (x - e), y - e, z + e);
        }
    }
    for sy in [-1.0, 1.0] {
        for z in [0.14, h - e] {
            f.b(m, Paint::SteelDark, -x + e, sy * y, z, x - e, sy * (y - e), z + e);
        }
        // ribs on the long sides, the stripe
        let n = (w / 0.5).floor() as i32;
        for i in 1..n {
            let s = -x + w * i as f32 / n as f32;
            f.b(m, body, s - 0.05, sy * (y - 0.05), 0.3, s + 0.05, sy * (y - 0.005), h - 0.2);
        }
        f.b(m, Paint::Trim, -x + 0.3, sy * (y - 0.05), h * 0.52, x - 0.3, sy * (y + 0.002), h * 0.52 + 0.16);
    }
    // the door end: two leaves, locking bars
    f.b(m, Paint::SteelDark, x - 0.05, -0.03, 0.24, x + 0.004, 0.03, h - 0.14);
    for sy in [-0.5, 0.5] {
        f.c(m, Paint::Steel, (x + 0.03, sy * y, 0.24), (x + 0.03, sy * y, h - 0.14), 0.035, 5);
    }
    for sy in [-0.6, 0.6] {
        f.b(m, Paint::SteelDark, -0.3, sy * y - 0.12, 0.0, 0.3, sy * y + 0.12, 0.14);
    }
    for sx in [-0.6, 0.6] {
        f.b(m, Paint::CraneYellow, sx * x - 0.1, -0.06, h, sx * x + 0.1, 0.06, h + 0.12);
    }
    if outside {
        let mound = f.turned(hash01(seed, 6.0, 72) * 360.0);
        lump(
            m,
            &mound.at(x * 0.4, y + 0.2, -0.05),
            Paint::ReefSandShade,
            Paint::ReefSandShade,
            x * 0.9,
            0.7,
            h * 0.3,
            &[(0.0, 1.0), (0.6, 0.7), (1.0, 0.3)],
            7,
            0.2,
            seed,
        );
        barnacles(m, f.p(-x * 0.3, -y, h * 0.3), f.v(0.0, -1.0, 0.0), f.v(1.0, 0.0, 0.0), Vec3::Z, seed);
        barnacles(m, f.p(x * 0.4, y * 0.2, h), Vec3::Z, f.v(1.0, 0.0, 0.0), f.v(0.0, 1.0, 0.0), seed + 2.0);
    }
}

fn saddle(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Concrete, -x, -y, 0.0, x, y, h * 0.6);
    f.b(m, Paint::Concrete, -x * 0.8, -y, h * 0.6, x * 0.8, -y * 0.45, h);
    f.b(m, Paint::Concrete, -x * 0.8, y * 0.45, h * 0.6, x * 0.8, y, h);
    f.b(m, Paint::SteelDark, -x * 0.3, -y - 0.03, h * 0.2, x * 0.3, y + 0.03, h * 0.35);
}

/// A pipe along the frame's x, inside its box: flanges, a band, a valve wheel now and then; sand and weed on the bed.
#[allow(clippy::too_many_arguments)]
pub fn pipe(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, paint: Paint, outside: bool, seed: f32) {
    let r = d.min(h) / 2.0 - 0.03;
    let z = h - r - 0.02;
    f.c(m, paint, (-w / 2.0 + 0.012, 0.0, z), (w / 2.0 - 0.012, 0.0, z), r, 10);
    let n = (w / 3.0).round().max(1.0) as i32;
    for i in 0..=n {
        let s = -w / 2.0 + w * i as f32 / n as f32;
        let (a, b) = ((s - 0.09).max(-w / 2.0), (s + 0.09).min(w / 2.0));
        f.c(m, Paint::SteelDark, (a, 0.0, z), (b, 0.0, z), r + 0.03, 10);
        if z - r > 0.12 && i < n {
            f.b(
                m,
                Paint::Concrete,
                s + w / n as f32 / 2.0 - 0.25,
                -r,
                0.0,
                s + w / n as f32 / 2.0 + 0.25,
                r,
                z - r * 0.5,
            );
        }
    }
    if w > 8.0 {
        // a valve: a body on the pipe and a hand wheel over it (inside the box's footprint)
        let s = w * (hash01(seed, 7.0, 73) - 0.5) * 0.5;
        f.c(m, Paint::SteelDark, (s - 0.3, 0.0, z), (s + 0.3, 0.0, z), r + 0.02, 10);
        f.c(m, Paint::SteelDark, (s, 0.0, z + r), (s, 0.0, z + r + 0.3), 0.07, 6);
        f.c(m, Paint::CraneYellow, (s, 0.0, z + r + 0.3), (s, 0.0, z + r + 0.36), 0.26, 8);
    }
    if outside {
        for i in 0..(w / 4.0) as i32 {
            let s = -w / 2.0 + 1.0 + i as f32 * 4.0 + hash01(seed, i as f32, 74) * 2.0;
            let sy = if i % 2 == 0 { 1.0 } else { -1.0 };
            weed(m, f.p(s, sy * (r + 0.3), 0.0), 0.5 + hash01(seed, i as f32, 75) * 0.6, seed + i as f32);
            barnacles(
                m,
                f.p(s + 1.3, 0.0, z + r - 0.02),
                Vec3::Z,
                f.v(1.0, 0.0, 0.0),
                f.v(0.0, 1.0, 0.0),
                seed - i as f32,
            );
        }
    }
}

/// An outpost hut's wall: sheet panels with ribs on both faces, a base rail and a top rail.
fn hut_wall(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    // the wall runs along its longer side
    let (f, l, t) = if w >= d { (*f, w, d) } else { (f.turned(90.0), d, w) };
    let (x, y) = (l / 2.0, t / 2.0);
    f.b(m, Paint::RollerDoor, -x + 0.015, -y + 0.04, 0.0, x - 0.015, y - 0.04, h);
    for sy in [-1.0, 1.0] {
        f.b(m, Paint::SteelDark, -x, sy * (y - 0.04), 0.0, x, sy * y, 0.3);
        f.b(m, Paint::SteelDark, -x, sy * (y - 0.04), h - 0.18, x, sy * y, h);
        let n = (l / 0.75).floor().max(1.0) as i32;
        for i in 0..=n {
            let s = (-x + l * i as f32 / n as f32).clamp(-x + 0.06, x - 0.06);
            f.b(m, Paint::Steel, s - 0.05, sy * (y - 0.04), 0.3, s + 0.05, sy * y, h - 0.18);
        }
        if l > 4.0 {
            f.b(m, Paint::CoralOrange, -x + 0.4, sy * (y - 0.02), h * 0.62, x - 0.4, sy * (y + 0.004), h * 0.62 + 0.2);
        }
    }
    if l > 4.0 {
        let out = f.v(0.0, 1.0, 0.0);
        crate::dress::porthole(m, f.p(0.0, y, h * 0.42), out, 0.34, Paint::Lamp);
        crate::dress::porthole(m, f.p(0.0, -y, h * 0.42), -out, 0.34, Paint::Lamp);
    }
}

/// An outpost hut's roof: a slab with a pale edge, a lamp, a whip aerial, a little solar wing.
fn hut_roof(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Roof, -x + 0.06, -y + 0.06, 0.0, x - 0.06, y - 0.06, h);
    f.b(m, Paint::Trim, -x, -y, 0.06, x, -y + 0.06, h - 0.04);
    f.b(m, Paint::Trim, -x, y - 0.06, 0.06, x, y, h - 0.04);
    f.b(m, Paint::Trim, -x, -y + 0.06, 0.06, -x + 0.06, y - 0.06, h - 0.04);
    f.b(m, Paint::Trim, x - 0.06, -y + 0.06, 0.06, x, y - 0.06, h - 0.04);
    f.c(m, Paint::Steel, (x - 0.6, y - 0.6, h), (x - 0.6, y - 0.6, h + 3.2), 0.04, 5);
    f.f(m, Paint::TailRed, (x - 0.6, y - 0.6, h + 3.2), (x - 0.6, y - 0.6, h + 3.4), 0.09, 0.05, 5);
    f.b(m, Paint::SteelDark, -x + 0.6, -0.9, h, -x + 2.4, 0.9, h + 0.1);
    f.b(m, Paint::Glass, -x + 0.7, -0.8, h + 0.1, -x + 2.3, 0.8, h + 0.14);
    for sy in [-1.0, 1.0] {
        f.b(m, Paint::SteelDark, -0.3, sy * y - 0.1, -0.2, 0.3, sy * y + sy * 0.4, -0.08);
        f.b(m, Paint::Lamp, -0.22, sy * y + sy * 0.08, -0.26, 0.22, sy * y + sy * 0.36, -0.2);
    }
}

/// A wooden crate: battens along every edge and round the middle (Harbour's crate).
pub fn crate_box(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let e = 0.09_f32.min(w * 0.12);
    f.b(m, Paint::Wood, -x + 0.03, -y + 0.03, 0.0, x - 0.03, y - 0.03, h - 0.02);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::WoodDark, sx * x, sy * y, 0.0, sx * (x - e), sy * (y - e), h);
        }
    }
    for (z0, z1) in [(0.0, e), (h - e, h), (h / 2.0 - e / 2.0, h / 2.0 + e / 2.0)] {
        for s in [-1.0, 1.0] {
            f.b(m, Paint::WoodDark, -x + e, s * y, z0, x - e, s * (y - e), z1);
            f.b(m, Paint::WoodDark, s * x, -y + e, z0, s * (x - e), y - e, z1);
        }
    }
    f.b(m, Paint::Trim, -x * 0.4, -y - 0.003, h * 0.62, x * 0.4, -y + 0.03, h * 0.82);
}

/// A workbench: a frame, a thick top, a drawer unit, a vice and a toolbox on it.
fn workbench(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::SteelDark, sx * x, sy * y, 0.0, sx * (x - 0.08), sy * (y - 0.08), h - 0.08);
        }
    }
    f.b(m, Paint::WoodDark, -x, -y, h - 0.08, x, y, h);
    f.b(m, Paint::SteelDark, -x + 0.08, -y + 0.1, 0.18, x - 0.08, y - 0.1, 0.24);
    f.b(m, Paint::RackBlue, x * 0.2, -y + 0.06, 0.24, x - 0.1, y - 0.06, h - 0.1);
    for k in 0..3 {
        let z = 0.3 + k as f32 * (h - 0.45) / 3.0;
        f.b(m, Paint::Steel, x * 0.3, -y + 0.03, z + 0.08, x - 0.2, -y + 0.06, z + 0.12);
    }
    f.b(m, Paint::TailRed, -x + 0.2, -0.16, h, -x + 0.75, 0.16, h + 0.22);
    f.b(m, Paint::SteelDark, -x + 0.3, -0.03, h + 0.22, -x + 0.65, 0.03, h + 0.27);
    if hash01(seed, 8.0, 76) < 0.7 {
        f.b(m, Paint::Steel, 0.1, y - 0.3, h, 0.36, y - 0.08, h + 0.16);
        f.b(m, Paint::SteelDark, 0.14, y - 0.34, h + 0.16, 0.32, y - 0.04, h + 0.24);
    }
}

// ---------------------------------------------------------------------------------------------- the Commons

/// A shop's counter: panelled front, a pale top, a till and a little display.
fn counter(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let front = [Paint::SignTeal, Paint::SignCoral, Paint::CraneYellow, Paint::StsBlue]
        [(hash01(seed, 9.0, 77) * 4.0) as usize % 4];
    f.b(m, Paint::Wood, -x + 0.03, -y + 0.03, 0.1, x - 0.03, y - 0.03, h - 0.06);
    f.b(m, Paint::WoodDark, -x + 0.06, -y + 0.06, 0.0, x - 0.06, y - 0.06, 0.1);
    f.b(m, Paint::Trim, -x, -y, h - 0.06, x, y, h);
    for sy in [-1.0, 1.0] {
        for i in 0..3 {
            let s = -x + 0.12 + i as f32 * (w - 0.24) / 3.0;
            f.b(m, front, s + 0.04, sy * (y - 0.03), 0.2, s + (w - 0.24) / 3.0 - 0.04, sy * (y - 0.005), h - 0.16);
        }
    }
    // the till and a stand of small things
    f.b(m, Paint::SteelDark, x - 0.6, -0.16, h, x - 0.2, 0.16, h + 0.12);
    f.bz(m, Paint::Hazard, x - 0.56, -0.14, x - 0.24, 0.14, &|_, _| h + 0.12, &|_, y| h + 0.2 + (y + 0.14) * 0.5);
    for i in 0..3 {
        let s = -x + 0.25 + i as f32 * 0.24;
        let c = Paint::Box((hash01(seed, i as f32, 78) * 8.0) as u8);
        f.c(m, c, (s, 0.0, h), (s, 0.0, h + 0.2 + hash01(seed, i as f32, 79) * 0.1), 0.07, 6);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Goods {
    Shop,
    Records,
    Parts,
}

/// Shelving filled with goods (the depth of Harbour's racks): uprights, boards, and on every board boxes, bottles,
/// files or parts, by what the room keeps.
#[allow(clippy::too_many_arguments)]
fn shelves(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, frame: Paint, goods: Goods, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let bays = (w / 1.2).round().max(1.0) as i32;
    let bay = w / bays as f32;
    let levels = ((h - 0.15) / 0.55).floor().max(2.0) as i32;
    let step = (h - 0.12) / levels as f32;
    for i in 0..=bays {
        let s = (-x + bay * i as f32).clamp(-x, x - 0.06);
        f.b(m, frame, s, -y, 0.0, s + 0.06, y, h);
    }
    f.b(m, frame, -x, -y, h - 0.06, x, y, h);
    let back = if goods == Goods::Parts { Paint::SteelDark } else { Paint::WoodDark };
    f.b(m, back, -x + 0.06, -0.02, 0.03, x - 0.06, 0.02, h - 0.03);
    for l in 0..levels {
        let z = 0.06 + step * l as f32;
        f.b(m, frame, -x + 0.06, -y + 0.02, z, x - 0.06, y - 0.02, z + 0.05);
        for i in 0..bays {
            let (s0, s1) = (-x + bay * i as f32 + 0.1, -x + bay * (i + 1) as f32 - 0.04);
            let r = hash01(seed + i as f32, l as f32, 80);
            let room = step - 0.1;
            let top = z + 0.05;
            for (sy, r) in [(-1.0, r), (1.0, hash01(seed - i as f32, l as f32, 81))] {
                let (t0, t1) = if sy < 0.0 { (-y + 0.04, -0.03) } else { (0.03, y - 0.04) };
                match goods {
                    Goods::Records => {
                        // files and boxes standing in a row, a gap now and then
                        let n = ((s1 - s0) / 0.14).floor() as i32;
                        let mut k = 0;
                        while k < n {
                            let rr = hash01(seed + k as f32, i as f32 + l as f32 * 7.0 + sy, 82);
                            let wide = if rr < 0.2 { 3 } else { 1 };
                            if rr > 0.12 && k + wide <= n {
                                let c = [
                                    Paint::Ice,
                                    Paint::StsBlue,
                                    Paint::Cardboard,
                                    Paint::Trim,
                                    Paint::SignTeal,
                                    Paint::Mahogany,
                                ][(rr * 60.0) as usize % 6];
                                let a = s0 + k as f32 * 0.14;
                                f.b(
                                    m,
                                    c,
                                    a + 0.01,
                                    t0,
                                    top,
                                    a + wide as f32 * 0.14 - 0.01,
                                    t1,
                                    top + room * (0.62 + rr * 0.34),
                                );
                            }
                            k += wide;
                        }
                    }
                    Goods::Shop => {
                        if r < 0.5 {
                            let n = ((s1 - s0) / 0.3).floor().max(1.0) as i32;
                            for k in 0..n {
                                let rr = hash01(seed + k as f32, i as f32 + l as f32 * 5.0 + sy, 83);
                                let a = s0 + k as f32 * (s1 - s0) / n as f32;
                                f.b(
                                    m,
                                    Paint::Box((rr * 8.0) as u8),
                                    a + 0.02,
                                    t0,
                                    top,
                                    a + (s1 - s0) / n as f32 - 0.02,
                                    t1,
                                    top + room * (0.5 + rr * 0.4),
                                );
                            }
                        } else {
                            let n = ((s1 - s0) / 0.2).floor().max(1.0) as i32;
                            for k in 0..n {
                                let rr = hash01(seed + k as f32, i as f32 + l as f32 * 3.0 + sy, 84);
                                let a = s0 + (k as f32 + 0.5) * (s1 - s0) / n as f32;
                                let c = [Paint::SeaGlass, Paint::Brass, Paint::SignCoral, Paint::LeafLight]
                                    [(rr * 4.0) as usize % 4];
                                let ty = (t0 + t1) / 2.0;
                                f.c(m, c, (a, ty, top), (a, ty, top + room * 0.6), 0.06, 6);
                                f.c(m, Paint::Trim, (a, ty, top + room * 0.6), (a, ty, top + room * 0.78), 0.025, 5);
                            }
                        }
                    }
                    Goods::Parts => {
                        if r < 0.4 {
                            f.b(m, Paint::Cardboard, s0, t0, top, s1 - 0.1, t1, top + room * 0.8);
                            f.b(
                                m,
                                Paint::Wrap,
                                s0 + 0.1,
                                t0 - 0.004,
                                top + room * 0.3,
                                s1 - 0.2,
                                t1 + 0.004,
                                top + room * 0.42,
                            );
                        } else if r < 0.75 {
                            let ty = (t0 + t1) / 2.0;
                            for k in 0..3 {
                                let a = s0 + 0.18 + k as f32 * 0.32;
                                if a < s1 - 0.14 {
                                    f.c(
                                        m,
                                        if k % 2 == 0 { Paint::Door } else { Paint::SignCoral },
                                        (a, ty, top),
                                        (a, ty, top + room * 0.75),
                                        0.13,
                                        8,
                                    );
                                }
                            }
                        } else {
                            f.b(m, Paint::RackOrange, s0, t0, top, s1, t1, top + 0.16);
                            f.c(
                                m,
                                Paint::Steel,
                                (s0 + 0.1, (t0 + t1) / 2.0, top + 0.26),
                                (s1 - 0.1, (t0 + t1) / 2.0, top + 0.26),
                                0.1,
                                6,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn trunk(m: &mut ArtMesh, f: &Fr, w: f32, h: f32) {
    f.f(m, Paint::Trunk, (0.0, 0.0, 0.0), (0.0, 0.0, h * 0.6), w * 0.5, w * 0.36, 7);
    f.f(m, Paint::Trunk, (0.0, 0.0, h * 0.6), (0.0, 0.0, h + 0.4), w * 0.36, w * 0.26, 7);
    for (a, l) in [(20.0_f32, 1.5), (140.0, 1.3), (255.0, 1.6)] {
        let (s, c) = a.to_radians().sin_cos();
        f.f(m, Paint::Trunk, (0.0, 0.0, h * 0.78), (c * l, s * l, h + 0.5), w * 0.2, w * 0.1, 5);
    }
    // a ring of grass and a tree grate at its foot
    f.c(m, Paint::SteelDark, (0.0, 0.0, 0.0), (0.0, 0.0, 0.04), w * 1.5, 8);
}

fn crown(m: &mut ArtMesh, f: &Fr, w: f32, h: f32, seed: f32) {
    let r = w / 2.0;
    let rings = [(0.0, 0.55), (0.25, 0.96), (0.6, 0.98), (0.86, 0.7), (1.0, 0.3)];
    lump(m, f, Paint::Leaf, Paint::LeafLight, r, r, h, &rings, 8, 0.1, seed);
    // lighter and darker clumps on it, a few blossoms
    for i in 0..5 {
        let a = (i as f32 * 72.0 + hash01(seed, i as f32, 85) * 40.0).to_radians();
        let g = f.at(a.cos() * r * 0.5, a.sin() * r * 0.5, h * (0.25 + hash01(seed, i as f32, 86) * 0.35));
        let paint = if i % 2 == 0 { Paint::LeafLight } else { Paint::LeafDark };
        lump(
            m,
            &g,
            paint,
            paint,
            r * 0.5,
            r * 0.5,
            h * 0.5,
            &[(0.0, 0.5), (0.4, 0.98), (0.8, 0.7), (1.0, 0.25)],
            6,
            0.12,
            seed + i as f32,
        );
    }
}

/// A terrace wall: a low wall with a pale cap and a strip of planting in it.
fn terrace(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Concrete, -x + 0.02, -y + 0.03, 0.0, x - 0.02, y - 0.03, h - 0.2);
    f.b(m, Paint::Trim, -x, -y, h - 0.2, x, -y + 0.1, h - 0.06);
    f.b(m, Paint::Trim, -x, y - 0.1, h - 0.2, x, y, h - 0.06);
    f.b(m, Paint::Trim, -x, -y + 0.1, h - 0.2, -x + 0.1, y - 0.1, h - 0.06);
    f.b(m, Paint::Trim, x - 0.1, -y + 0.1, h - 0.2, x, y - 0.1, h - 0.06);
    f.b(m, Paint::Topsoil, -x + 0.1, -y + 0.1, h - 0.2, x - 0.1, y - 0.1, h - 0.1);
    let n = (w / 0.45).floor() as i32;
    for i in 0..n {
        let s = -x + 0.3 + i as f32 * (w - 0.6) / (n - 1).max(1) as f32;
        let r = hash01(seed, i as f32, 87);
        let paint = [Paint::LeafDark, Paint::Leaf, Paint::LeafLight][(r * 3.0) as usize % 3];
        f.f(m, paint, (s, 0.0, h - 0.1), (s, 0.0, h), 0.14, 0.11, 6);
        if r > 0.6 {
            f.c(
                m,
                if r > 0.8 { Paint::Blossom } else { Paint::CoralYellow },
                (s, 0.0, h - 0.02),
                (s, 0.0, h + 0.03),
                0.06,
                5,
            );
        }
    }
    for s in [-x + 0.5, 0.0, x - 0.5] {
        f.b(m, Paint::Plinth, s - 0.04, -y, 0.012, s + 0.04, y, h - 0.213);
    }
}

/// A park kiosk: a serving hatch with a counter and a striped awning, a sign on its roof.
fn kiosk(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let body = [Paint::SignTeal, Paint::SignCoral, Paint::StsBlue, Paint::SpindleMint]
        [(hash01(seed, 1.0, 88) * 4.0) as usize % 4];
    f.b(m, body, -x + 0.04, -y + 0.04, 0.012, x - 0.04, y - 0.04, h - 0.16);
    f.b(m, Paint::Trim, -x, -y, h - 0.16, x, y, h);
    f.b(m, Paint::Plinth, -x, -y, 0.0, x, y, 0.14);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::Trim, sx * x, sy * y, 0.14, sx * (x - 0.08), sy * (y - 0.08), h - 0.16);
        }
    }
    // the hatch on the front (+x): a dark opening, a shelf, bottles, the awning's stripes inside the footprint's edge
    f.b(m, Paint::Hazard, x - 0.04, -y + 0.3, 1.0, x - 0.01, y - 0.3, 2.05);
    f.b(m, Paint::Wood, x - 0.3, -y + 0.2, 0.94, x, y - 0.2, 1.0);
    for i in 0..5 {
        let t = -y + 0.45 + i as f32 * (d - 0.9) / 4.0;
        let c = [Paint::SeaGlass, Paint::Brass, Paint::SignCoral][i % 3];
        f.c(m, c, (x - 0.14, t, 1.0), (x - 0.14, t, 1.22), 0.05, 6);
    }
    let n = 6;
    for i in 0..n {
        let (t0, t1) = (-y + 0.1 + i as f32 * (d - 0.2) / n as f32, -y + 0.1 + (i + 1) as f32 * (d - 0.2) / n as f32);
        let paint = if i % 2 == 0 { Paint::Trim } else { Paint::SignCoral };
        f.bz(m, paint, x - 0.02, t0, x + 0.55, t1, &|xx, _| 2.34 - (xx - x) * 0.45, &|xx, _| 2.4 - (xx - x) * 0.45);
    }
    f.b(m, Paint::CraneYellow, -0.5, -y + 0.3, h, 0.5, -y + 0.42, h + 0.5);
    f.b(m, Paint::CraneYellow, x - 0.14, -0.6, h, x - 0.02, 0.6, h + 0.42);
    // side: a menu board; back: a door
    f.b(m, Paint::Hazard, -0.5, -y - 0.004, 1.0, 0.5, -y + 0.04, 1.9);
    f.b(m, Paint::Door, -x - 0.004, -0.4, 0.14, -x + 0.04, 0.4, 2.0);
}

fn cafe_table(m: &mut ArtMesh, f: &Fr, w: f32, h: f32, seed: f32) {
    let r = w / 2.0;
    f.c(m, Paint::SteelDark, (0.0, 0.0, 0.0), (0.0, 0.0, 0.04), r * 0.6, 8);
    f.c(m, Paint::SteelDark, (0.0, 0.0, 0.04), (0.0, 0.0, h - 0.05), 0.05, 6);
    f.c(m, Paint::Trim, (0.0, 0.0, h - 0.05), (0.0, 0.0, h), r, 10);
    // a cup, and three stools tucked under the top's edge
    f.c(m, Paint::SignCoral, (r * 0.3, 0.1, h), (r * 0.3, 0.1, h + 0.09), 0.045, 6);
    for i in 0..3 {
        let a = (i as f32 * 120.0 + hash01(seed, 1.0, 89) * 90.0).to_radians();
        let (sx, sy) = (a.cos() * (r + 0.32), a.sin() * (r + 0.32));
        f.c(m, Paint::SteelDark, (sx, sy, 0.0), (sx, sy, 0.42), 0.035, 5);
        f.c(m, [Paint::SignTeal, Paint::CraneYellow, Paint::SignCoral][i % 3], (sx, sy, 0.42), (sx, sy, 0.48), 0.19, 8);
    }
}

// ---------------------------------------------------------------------------------------------- the homes

fn sofa(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let (body, cushion) = [
        (Paint::RoofTeal, Paint::SpindleMint),
        (Paint::SpindleCoral, Paint::SpindleButter),
        (Paint::StsBlue, Paint::SpindleSky),
    ][(hash01(seed, 2.0, 90) * 3.0) as usize % 3];
    f.b(m, Paint::WoodDark, -x + 0.08, -y + 0.08, 0.0, x - 0.08, y - 0.08, 0.1);
    f.b(m, body, -x, -y, 0.1, x, y, h * 0.5);
    f.b(m, body, -x, y - 0.24, h * 0.5, x, y, h);
    for sx in [-1.0, 1.0] {
        f.b(m, body, sx * x, -y, h * 0.5, sx * (x - 0.2), y - 0.24, h * 0.78);
    }
    for i in 0..2 {
        let (a, b) = (-x + 0.22 + i as f32 * (w - 0.44) / 2.0, -x + 0.22 + (i + 1) as f32 * (w - 0.44) / 2.0);
        f.b(m, cushion, a + 0.02, -y + 0.02, h * 0.5, b - 0.02, y - 0.26, h * 0.62);
        f.b(m, cushion, a + 0.05, y - 0.36, h * 0.62, b - 0.05, y - 0.24, h * 0.96);
    }
}

fn kitchen(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Plinth, -x + 0.06, -y + 0.06, 0.0, x - 0.06, y - 0.06, 0.1);
    f.b(m, Paint::Render, -x + 0.02, -y + 0.02, 0.1, x - 0.02, y - 0.02, h - 0.05);
    f.b(m, Paint::WoodDark, -x, -y, h - 0.05, x, y, h);
    for sy in [-1.0, 1.0] {
        for i in 0..4 {
            let s = -x + 0.06 + i as f32 * (w - 0.12) / 4.0;
            f.b(
                m,
                Paint::Trim,
                s + 0.03,
                sy * (y - 0.02),
                0.16,
                s + (w - 0.12) / 4.0 - 0.03,
                sy * (y + 0.004),
                h - 0.1,
            );
            f.b(m, Paint::SteelDark, s + 0.1, sy * y, h - 0.2, s + (w - 0.12) / 4.0 - 0.1, sy * (y + 0.03), h - 0.17);
        }
    }
    // a sink, a hob, a kettle, a bowl of fruit
    f.b(m, Paint::Steel, -x + 0.2, -0.22, h, -x + 0.8, 0.22, h + 0.012);
    f.c(m, Paint::Steel, (-x + 0.5, 0.28, h), (-x + 0.5, 0.28, h + 0.26), 0.02, 5);
    f.b(m, Paint::Hazard, 0.1, -0.26, h, 0.75, 0.26, h + 0.012);
    f.c(m, Paint::TailRed, (0.28, 0.0, h + 0.012), (0.28, 0.0, h + 0.018), 0.1, 8);
    f.c(m, Paint::Steel, (0.58, 0.0, h + 0.012), (0.58, 0.0, h + 0.2), 0.09, 8);
    f.f(m, Paint::Wood, (x - 0.3, 0.0, h), (x - 0.3, 0.0, h + 0.08), 0.1, 0.17, 8);
    f.c(m, Paint::SignalOrange, (x - 0.3, 0.0, h + 0.08), (x - 0.3, 0.0, h + 0.14), 0.09, 6);
}

fn bed(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let blanket = [Paint::SpindleCoral, Paint::SpindleSky, Paint::SpindleMint, Paint::SpindleButter]
        [(hash01(seed, 3.0, 91) * 4.0) as usize % 4];
    f.b(m, Paint::WoodDark, -x, -y, 0.0, x, y, h * 0.45);
    f.b(m, Paint::Trim, -x + 0.065, -y + 0.05, h * 0.45, x - 0.05, y - 0.05, h * 0.86);
    f.b(m, blanket, -x + 0.55, -y + 0.03, h * 0.5, x - 0.03, y - 0.03, h * 0.94);
    f.b(m, Paint::Trim, -x + 0.55, -y + 0.03, h * 0.94, -x + 0.8, y - 0.03, h);
    for sy in [-0.5, 0.5] {
        f.b(m, Paint::Render, -x + 0.1, sy * y - 0.26, h * 0.86, -x + 0.5, sy * y + 0.26, h);
    }
    // the headboard stands a little over the mattress
    f.b(m, Paint::WoodDark, -x, -y, h * 0.45, -x + 0.06, y, h + 0.35);
}

/// A room divider: a panelled wall with a shelf of books and a picture on each face.
fn partition(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Render, -x + 0.03, -y + 0.02, 0.0, x - 0.03, y - 0.02, h);
    f.b(m, Paint::WoodDark, -x, -y, 0.0, -x + 0.06, y, h);
    f.b(m, Paint::WoodDark, x - 0.06, -y, 0.0, x, y, h);
    f.b(m, Paint::WoodDark, -x, -y, h - 0.06, x, y, h);
    f.b(m, Paint::WoodDark, -x, -y, 0.0, x, y, 0.1);
    for sy in [-1.0, 1.0] {
        // a shelf with books
        let sz = 1.25;
        f.b(m, Paint::Wood, -x + 0.3, sy * y, sz, 0.2, sy * (y + 0.22), sz + 0.04);
        let mut s = -x + 0.34;
        let mut k = 0.0;
        while s < 0.1 {
            let r = hash01(seed + k, sy, 92);
            let t = 0.05 + r * 0.05;
            let c = [Paint::SignCoral, Paint::StsBlue, Paint::CraneYellow, Paint::SignTeal, Paint::Trim]
                [(r * 50.0) as usize % 5];
            f.b(m, c, s, sy * (y + 0.02), sz + 0.04, s + t, sy * (y + 0.19), sz + 0.22 + r * 0.1);
            s += t + 0.005;
            k += 1.0;
        }
        // a picture
        let c = [Paint::SeaGlass, Paint::CoralPink, Paint::CoralYellow][(hash01(seed, sy, 93) * 3.0) as usize % 3];
        f.b(m, Paint::WoodDark, 0.5, sy * (y - 0.011), 1.2, x - 0.3, sy * (y + 0.031), 1.95);
        f.b(m, c, 0.56, sy * (y + 0.031), 1.26, x - 0.36, sy * (y + 0.043), 1.89);
        f.b(m, Paint::Trim, 0.56, sy * (y + 0.043), 1.26, x - 0.36, sy * (y + 0.049), 1.5);
    }
}

/// The Snug's bar: a panelled counter with a dark top and a brass foot rail, bottles and glasses on it.
fn bar(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Wood, -x + 0.03, -y + 0.05, 0.0, x - 0.03, y - 0.05, h - 0.07);
    f.b(m, Paint::Mahogany, -x, -y, h - 0.07, x, y, h);
    for i in 0..6 {
        let s = -x + 0.1 + i as f32 * (w - 0.2) / 6.0;
        f.b(m, Paint::WoodDark, s + 0.05, -y + 0.02, 0.2, s + (w - 0.2) / 6.0 - 0.05, -y + 0.05, h - 0.2);
    }
    f.c(m, Paint::Brass, (-x + 0.1, -y - 0.02, 0.22), (x - 0.1, -y - 0.02, 0.22), 0.03, 6);
    for i in 0..7 {
        let s = -x + 0.4 + i as f32 * (w - 0.8) / 6.0;
        let c = [Paint::SeaGlass, Paint::Brass, Paint::LeafDark, Paint::SignCoral][i % 4];
        f.c(m, c, (s, y - 0.2, h), (s, y - 0.2, h + 0.22), 0.045, 6);
        f.c(m, c, (s, y - 0.2, h + 0.22), (s, y - 0.2, h + 0.32), 0.018, 5);
    }
    for s in [-x + 0.5, x - 0.6] {
        f.c(m, Paint::Brass, (s, 0.0, h), (s, 0.0, h + 0.34), 0.03, 5);
        f.c(m, Paint::Brass, (s, 0.0, h + 0.34), (s, -0.1, h + 0.3), 0.02, 5);
    }
}

// ---------------------------------------------------------------------------------------------- the Archive

/// A lab bench: cabinets under a pale top, a microscope, a screen, sample trays.
fn lab_bench(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Plinth, -x + 0.05, -y + 0.05, 0.0, x - 0.05, y - 0.05, 0.1);
    f.b(m, Paint::Render, -x + 0.02, -y + 0.02, 0.1, x - 0.02, y - 0.02, h - 0.05);
    f.b(m, Paint::Ice, -x, -y, h - 0.05, x, y, h);
    for sy in [-1.0, 1.0] {
        for i in 0..5 {
            let s = -x + 0.06 + i as f32 * (w - 0.12) / 5.0;
            f.b(
                m,
                Paint::Trim,
                s + 0.03,
                sy * (y - 0.02),
                0.16,
                s + (w - 0.12) / 5.0 - 0.03,
                sy * (y + 0.004),
                h - 0.1,
            );
            f.b(m, Paint::StsBlue, s + 0.12, sy * y, h - 0.22, s + (w - 0.12) / 5.0 - 0.12, sy * (y + 0.025), h - 0.19);
        }
    }
    // on it: a screen, a microscope, a rack of tubes, a tray
    let k = hash01(seed, 4.0, 94);
    let s = -x + 0.5 + k * 0.4;
    f.b(m, Paint::SteelDark, s - 0.12, -0.08, h, s + 0.12, 0.08, h + 0.03);
    f.b(m, Paint::SteelDark, s - 0.02, -0.02, h + 0.03, s + 0.02, 0.02, h + 0.2);
    f.b(m, Paint::SteelDark, s - 0.28, -0.025, h + 0.14, s + 0.28, 0.025, h + 0.5);
    f.b(m, Paint::CoreGlow, s - 0.25, -0.032, h + 0.17, s + 0.25, 0.032, h + 0.47);
    let s = 0.2 + k * 0.5;
    f.b(m, Paint::Trim, s - 0.1, -0.12, h, s + 0.1, 0.12, h + 0.04);
    f.bar(m, Paint::Trim, (s, 0.08, h + 0.04), (s, -0.02, h + 0.34), 0.05);
    f.c(m, Paint::SteelDark, (s, -0.02, h + 0.34), (s, -0.1, h + 0.16), 0.034, 5);
    let s = x - 0.8;
    f.b(m, Paint::Steel, s, -0.1, h, s + 0.5, 0.1, h + 0.06);
    for i in 0..5 {
        let c = [Paint::SeaGlass, Paint::CoralPink, Paint::CoralYellow, Paint::LeafLight, Paint::CoralViolet][i];
        f.c(m, c, (s + 0.06 + i as f32 * 0.095, 0.0, h + 0.06), (s + 0.06 + i as f32 * 0.095, 0.0, h + 0.2), 0.025, 5);
    }
}

/// A display case: a base, a glass box in a dark frame, a specimen inside.
fn display_case(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    let b = h * 0.55;
    f.b(m, Paint::SignTeal, -x + 0.03, -y + 0.03, 0.0, x - 0.03, y - 0.03, b);
    f.b(m, Paint::Trim, -x, -y, b - 0.05, x, y, b);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::SteelDark, sx * x, sy * y, b, sx * (x - 0.04), sy * (y - 0.04), h);
        }
    }
    f.b(m, Paint::SteelDark, -x, -y, h - 0.04, x, y, h);
    f.b(m, Paint::GlassClear, -x + 0.04, -y + 0.01, b, x - 0.04, y - 0.01, h - 0.04);
    let g = f.at(0.0, 0.0, b);
    let c = [Paint::CoralPink, Paint::CoralYellow, Paint::CoralViolet][(hash01(seed, 5.0, 95) * 3.0) as usize % 3];
    lump(
        m,
        &g,
        c,
        c,
        x * 0.45,
        y * 0.5,
        (h - b) * 0.7,
        &[(0.0, 0.7), (0.4, 1.0), (0.8, 0.7), (1.0, 0.3)],
        7,
        0.15,
        seed,
    );
    f.b(m, Paint::Brass, -0.2, -y - 0.004, b * 0.5, 0.2, -y + 0.03, b * 0.5 + 0.1);
}

/// A reading table: legs, a top, books, a lamp.
fn table(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::WoodDark, sx * (x - 0.05), sy * (y - 0.05), 0.0, sx * (x - 0.14), sy * (y - 0.14), h - 0.06);
        }
    }
    f.b(m, Paint::WoodDark, -x + 0.1, -y + 0.1, h - 0.16, x - 0.1, y - 0.1, h - 0.06);
    f.b(m, Paint::Wood, -x, -y, h - 0.06, x, y, h);
    for i in 0..4 {
        let r = hash01(seed, i as f32, 96);
        let (s, t) = (-x + 0.4 + i as f32 * (w - 0.8) / 3.0, (r - 0.5) * (d - 0.6));
        let c = [Paint::StsBlue, Paint::SignCoral, Paint::Trim, Paint::SignTeal][i];
        Fr { o: f.p(s, t, h), ..f.turned(r * 60.0) }.b(m, c, -0.16, -0.11, 0.0, 0.16, 0.11, 0.04 + r * 0.05);
    }
    f.c(m, Paint::Brass, (0.0, y - 0.25, h), (0.0, y - 0.25, h + 0.03), 0.1, 8);
    f.c(m, Paint::Brass, (0.0, y - 0.25, h + 0.03), (0.0, y - 0.25, h + 0.36), 0.02, 5);
    f.f(m, Paint::Lamp, (0.0, y - 0.25, h + 0.3), (0.0, y - 0.25, h + 0.46), 0.15, 0.08, 8);
}

/// A seed rack: a steel frame of small ice-blue drawers with handles, a status light on each column.
fn seed_rack(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32, seed: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::Steel, -x + 0.02, -y + 0.04, 0.0, x - 0.02, y - 0.04, h);
    f.b(m, Paint::SteelDark, -x, -y, 0.0, x, y, 0.12);
    f.b(m, Paint::SteelDark, -x, -y, h - 0.1, x, y, h);
    let cols = (w / 0.62).round().max(1.0) as i32;
    let rows = 6;
    let (cw, rh) = (w / cols as f32, (h - 0.3) / rows as f32);
    for i in 0..=cols {
        let s = (-x + cw * i as f32).clamp(-x, x - 0.05);
        f.b(m, Paint::SteelDark, s, -y, 0.12, s + 0.05, y, h - 0.1);
    }
    for sy in [-1.0, 1.0] {
        for i in 0..cols {
            let s = -x + cw * i as f32;
            for r in 0..rows {
                let z = 0.16 + rh * r as f32;
                let out = hash01(seed + i as f32, r as f32 + sy, 97) < 0.08;
                let o = if out { 0.16 } else { 0.0 };
                f.b(m, Paint::Ice, s + 0.08, sy * (y - 0.04), z, s + cw - 0.03, sy * (y - 0.005 + o), z + rh - 0.05);
                f.b(
                    m,
                    Paint::SteelDark,
                    s + cw * 0.35,
                    sy * (y - 0.005 + o),
                    z + rh * 0.4,
                    s + cw * 0.7,
                    sy * (y + 0.02 + o),
                    z + rh * 0.4 + 0.035,
                );
            }
            let lit = hash01(seed + i as f32, sy, 98) < 0.75;
            f.b(
                m,
                if lit { Paint::CoreGlow } else { Paint::TailRed },
                s + cw * 0.45,
                sy * (y - 0.002),
                h - 0.08,
                s + cw * 0.6,
                sy * (y + 0.01),
                h - 0.03,
            );
        }
    }
}

/// A cold chest: a white body, an ice-blue lid with a handle, a vent grille and a light.
fn cold_chest(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::SteelDark, -x + 0.05, -y + 0.05, 0.0, x - 0.05, y - 0.05, 0.08);
    f.b(m, Paint::Render, -x, -y, 0.08, x, y, h - 0.16);
    f.b(m, Paint::Ice, -x - 0.0, -y, h - 0.14, x, y, h);
    f.b(m, Paint::SteelDark, -x + 0.01, -y + 0.01, h - 0.16, x - 0.01, y - 0.01, h - 0.14);
    f.b(m, Paint::Steel, -0.35, -y - 0.05, h - 0.1, 0.35, -y, h - 0.06);
    for k in 0..4 {
        f.b(
            m,
            Paint::SteelDark,
            x - 0.6,
            -y - 0.004,
            0.2 + k as f32 * 0.09,
            x - 0.12,
            -y + 0.02,
            0.24 + k as f32 * 0.09,
        );
    }
    f.b(m, Paint::CoreGlow, -x + 0.14, -y - 0.006, h - 0.4, -x + 0.3, -y + 0.02, h - 0.32);
    f.b(m, Paint::StsBlue, -x + 0.03, -y - 0.003, 0.5, x - 0.03, -y + 0.02, 0.58);
}

// ---------------------------------------------------------------------------------------------- the plant and the dock

/// A pump on a skid: a motor, a volute, flanged stubs, a control box.
pub fn pump(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    f.b(m, Paint::SteelDark, -x, -y, 0.0, x, y, 0.18);
    f.b(m, Paint::CraneYellow, -x, -y, 0.18, x, -y + 0.06, 0.24);
    f.b(m, Paint::CraneYellow, -x, y - 0.06, 0.18, x, y, 0.24);
    let z = 0.18 + (h - 0.3) * 0.5;
    let r = ((h - 0.3) * 0.48).min(y * 0.7);
    f.c(m, Paint::SignalOrange, (-x + 0.15, 0.0, z), (0.0, 0.0, z), r * 0.8, 10);
    for k in 0..5 {
        let s = -x + 0.25 + k as f32 * (x - 0.4) / 4.0;
        f.c(m, Paint::SteelDark, (s, 0.0, z), (s + 0.04, 0.0, z), r * 0.86, 10);
    }
    f.c(m, Paint::Steel, (0.0, 0.0, z), (0.25, 0.0, z), r * 0.4, 8);
    f.c(m, Paint::Roof, (0.25, 0.0, z), (0.8, 0.0, z), r, 12);
    f.c(m, Paint::Roof, (0.52, 0.0, z), (0.52, 0.0, h - 0.06), r * 0.42, 8);
    f.c(m, Paint::SteelDark, (0.52, 0.0, h - 0.06), (0.52, 0.0, h), r * 0.56, 8);
    f.c(m, Paint::Roof, (0.8, 0.0, z), (x - 0.05, 0.0, z), r * 0.42, 8);
    f.c(m, Paint::SteelDark, (x - 0.05, 0.0, z), (x, 0.0, z), r * 0.56, 8);
    f.b(m, Paint::Steel, -x + 0.2, y - 0.4, 0.18, -x + 0.7, y - 0.1, h * 0.8);
    f.b(m, Paint::Lamp, -x + 0.28, y - 0.1, h * 0.62, -x + 0.4, y - 0.09, h * 0.7);
    f.b(m, Paint::TailRed, -x + 0.48, y - 0.1, h * 0.62, -x + 0.6, y - 0.09, h * 0.7);
}

/// A desalination membrane rack: a frame holding rows of long white pressure tubes with orange end caps.
pub fn membrane_rack(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    // the tubes lie along the longer side
    let (f, l, t) = if w >= d { (*f, w, d) } else { (f.turned(90.0), d, w) };
    let (x, y) = (l / 2.0, t / 2.0);
    let n = (l / 3.0).round().max(1.0) as i32;
    for i in 0..=n {
        let s = (-x + l * i as f32 / n as f32).clamp(-x, x - 0.1);
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::SteelDark, s, sy * y, 0.0, s + 0.1, sy * (y - 0.1), h);
        }
        f.b(m, Paint::SteelDark, s, -y, h - 0.1, s + 0.1, y, h);
        f.b(m, Paint::SteelDark, s, -y, 0.0, s + 0.1, y, 0.1);
    }
    let rows = ((h - 0.3) / 0.5).floor().max(1.0) as i32;
    let cols = ((t - 0.2) / 0.5).floor().max(1.0) as i32;
    let r = 0.2_f32.min((t - 0.2) / cols as f32 * 0.42);
    for k in 0..rows {
        let z = 0.36 + k as f32 * (h - 0.5) / rows as f32;
        for c in 0..cols {
            let ty = -y + 0.1 + (c as f32 + 0.5) * (t - 0.2) / cols as f32;
            f.c(m, Paint::Trim, (-x + 0.25, ty, z), (x - 0.25, ty, z), r, 8);
            for e in [-1.0, 1.0] {
                f.c(m, Paint::SignalOrange, (e * (x - 0.25), ty, z), (e * (x - 0.03), ty, z), r * 1.08, 8);
            }
        }
    }
}

fn gas_bottle(m: &mut ArtMesh, f: &Fr, w: f32, h: f32, seed: f32) {
    let r = w / 2.0 - 0.03;
    let c = [Paint::CraneYellow, Paint::SignTeal, Paint::SignCoral, Paint::Trim]
        [(hash01(seed, 6.0, 99) * 4.0) as usize % 4];
    f.c(m, c, (0.0, 0.0, 0.0), (0.0, 0.0, h * 0.8), r, 10);
    f.f(m, c, (0.0, 0.0, h * 0.8), (0.0, 0.0, h * 0.9), r, r * 0.4, 10);
    f.c(m, Paint::SteelDark, (0.0, 0.0, h * 0.9), (0.0, 0.0, h), r * 0.45, 8);
    f.c(m, Paint::SteelDark, (0.0, 0.0, h * 0.5), (0.0, 0.0, h * 0.5 + 0.05), r + 0.01, 10);
}

/// A stack of hull plates on timbers, each a little askew.
fn plates(m: &mut ArtMesh, f: &Fr, w: f32, d: f32, h: f32) {
    let (x, y) = (w / 2.0, d / 2.0);
    for s in [-x * 0.6, 0.0, x * 0.6] {
        f.b(m, Paint::WoodDark, s - 0.1, -y, 0.0, s + 0.1, y, 0.12);
    }
    let n = 5;
    let t = (h - 0.12) / n as f32;
    for i in 0..n {
        let k = hash01(i as f32, x, 100) * 0.16;
        let paint = [Paint::Steel, Paint::HullBlue, Paint::Steel, Paint::HullRed, Paint::Roof][i];
        f.b(
            m,
            paint,
            -x + k,
            -y + 0.16 - k,
            0.12 + t * i as f32,
            x - 0.16 + k,
            y - k,
            0.12 + t * (i + 1) as f32 - 0.02,
        );
    }
}
