//! A precast security wall (KR-022) and the rail set (KR-018: a track, wagons by kind, a buffer stop) from
//! `design/maps/KIT_REQUESTS.md`. Built to the harbour props' standard. Schemas: `assets/data/kit/works.ron`.

use super::detail::{beacon, chamfer};
use super::paints::*;
use super::ship::Pose;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Quat, Vec3};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::{rail_m, wall_m};

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("wall_precast", wall_precast),
        code("rail_track", rail_track),
        code("rail_wagon", rail_wagon),
        code("buffer_stop", buffer_stop),
    ]
}

fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

// ---- precast wall (KR-022)

fn wall_precast(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use wall_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let n = panels(len, ctx.settings.num("panel_m"));
    let pitch = len / n as f32;
    let gap = breach(len, n, ctx.settings.num("breach_at"), ctx.settings.num("breach_m"));
    let wire = ctx.settings.flag("wire");
    let half = PANEL_T / 2.0;
    let post_at = |k: u32| (k as f32 * pitch).clamp(POST / 2.0, len - POST / 2.0);
    let post_gone = |k: u32| gap.is_some_and(|(a, b)| k > a && k < b);
    for k in 0..=n {
        let s = post_at(k);
        if post_gone(k) {
            // snapped off low, its bars standing out of the stump
            let top = 0.35 + 0.45 * rnd(k, 1, ctx.seed);
            l.cuboid(m, CONCRETE, s - POST / 2.0, 0.0, -0.05, s + POST / 2.0, wid, top);
            for (ds, dt) in [(-0.07, 0.08), (0.06, wid - 0.09), (0.02, ct)] {
                l.bar(
                    m,
                    RUST,
                    (s + ds, dt, top - 0.05),
                    (s + ds + 0.12, dt + 0.05, top + 0.3 + 0.2 * rnd(k, 2, ctx.seed)),
                    0.022,
                );
            }
            continue;
        }
        l.cuboid(m, CONCRETE, s - POST / 2.0, 0.0, -0.05, s + POST / 2.0, wid, h);
        chamfer(
            m,
            l,
            CONCRETE,
            (s - POST / 2.0 - 0.04, -0.04, h - 0.02),
            (s + POST / 2.0 + 0.04, wid + 0.04, h + 0.1),
            0.03,
        );
        // the groove's shadow down both faces, a stain at its foot
        for (a, b) in [(-0.004, 0.02), (wid - 0.02, wid + 0.004)] {
            l.cuboid(m, GRAVEL_DARK, s - 0.02, a, 0.3, s + 0.02, b, h - 0.06);
            l.cuboid(m, GRAVEL_DARK, s - POST / 2.0 - 0.006, a - 0.003, -0.04, s + POST / 2.0 + 0.006, b + 0.003, 0.22);
        }
        if wire {
            // a cranked arm each way with two wires on it
            for sg in [-1.0f32, 1.0] {
                l.bar(m, GALV, (s, ct, h + 0.08), (s, ct + sg * 0.32, h + 0.55), 0.04);
            }
        }
    }
    for k in 0..n {
        let (s0, s1) = (post_at(k) + POST / 2.0 - 0.02, post_at(k + 1) - POST / 2.0 + 0.02);
        if s1 - s0 < 0.2 {
            continue;
        }
        if gap.is_some_and(|(a, b)| k >= a && k < b) {
            // a broken panel: a jagged stub, its bars, the rubble both sides, a slab of it lying past +t
            let (ha, hb) = (0.18 + 0.4 * rnd(k, 3, ctx.seed), 0.18 + 0.4 * rnd(k, 4, ctx.seed));
            m.hexa(
                CONCRETE,
                [
                    l.p(s0, ct - half, -0.05),
                    l.p(s1, ct - half, -0.05),
                    l.p(s1, ct + half, -0.05),
                    l.p(s0, ct + half, -0.05),
                    l.p(s0, ct - half, ha),
                    l.p(s1, ct - half, hb),
                    l.p(s1, ct + half, hb),
                    l.p(s0, ct + half, ha),
                ],
            );
            for j in 0..3u32 {
                let u = (j as f32 + 0.5) / 3.0;
                let (s, z) = (s0 + (s1 - s0) * u, ha + (hb - ha) * u);
                l.bar(
                    m,
                    RUST,
                    (s, ct, z - 0.05),
                    (s + 0.1, ct + 0.25 * (rnd(k * 7 + j, 5, ctx.seed) - 0.5), z + 0.45),
                    0.02,
                );
            }
            for j in 0..7u32 {
                let r = |salt: u32| rnd(k * 13 + j, salt, ctx.seed);
                let side = if j % 2 == 0 { -1.0 } else { 1.0 };
                let c = Vec3::new(s0 + (s1 - s0) * r(6), ct + side * (0.25 + 0.75 * r(7)), 0.05 + 0.1 * r(8));
                let f = Pose { l, c, q: Quat::from_rotation_z(r(9) * 3.0) * Quat::from_rotation_x(0.5 * r(10) + 0.06) };
                let d = 0.14 + 0.22 * r(11);
                f.bx(m, if j % 3 == 0 { GRAVEL_DARK } else { CONCRETE }, (-d, -d * 0.7, -0.04), (d, d * 0.7, d * 0.6));
            }
            let slab = Pose {
                l,
                c: Vec3::new((s0 + s1) / 2.0, wid + 0.9 + 0.5 * rnd(k, 12, ctx.seed), 0.1),
                q: Quat::from_rotation_z(0.2 * (rnd(k, 13, ctx.seed) - 0.5)) * Quat::from_rotation_x(0.12),
            };
            slab.bx(m, CONCRETE, (-(s1 - s0) * 0.42, -h * 0.25, 0.0), ((s1 - s0) * 0.42, h * 0.25, PANEL_T));
            slab.bx(
                m,
                GRAVEL_DARK,
                (-(s1 - s0) * 0.3, -0.012, PANEL_T - 0.004),
                ((s1 - s0) * 0.3, 0.012, PANEL_T + 0.004),
            );
            continue;
        }
        l.cuboid(m, CONCRETE, s0, ct - half, -0.05, s1, ct + half, h - 0.03);
        chamfer(m, l, CONCRETE, (s0 + 0.03, ct - 0.11, h - 0.035), (s1 - 0.03, ct + 0.11, h + 0.04), 0.025);
        // the joint between its two slabs, a stain along its foot, lifting sockets, a number on some
        let (a, b) = (ct - half, ct + half);
        l.cuboid(m, GRAVEL_DARK, s0 + 0.03, a - 0.004, h * 0.5 - 0.015, s1 - 0.03, b + 0.004, h * 0.5 + 0.015);
        l.cuboid(m, GRAVEL_DARK, s0 + 0.03, a - 0.006, -0.04, s1 - 0.03, b + 0.006, 0.12 + 0.12 * rnd(k, 14, ctx.seed));
        for u in [0.25, 0.75] {
            let s = s0 + (s1 - s0) * u;
            l.cuboid(m, GRAVEL_DARK, s - 0.05, a - 0.005, h - 0.5, s + 0.05, b + 0.005, h - 0.4);
        }
        if k % 3 == 1 {
            let s = (s0 + s1) / 2.0;
            l.cuboid(m, SOCK_WHITE, s - 0.18, a - 0.005, 1.5, s + 0.18, a + 0.012, 1.72);
            l.cuboid(m, STEEL_DARK, s - 0.12, a - 0.008, 1.56, s + 0.12, a + 0.008, 1.66);
        }
        if wire && !post_gone(k) && !post_gone(k + 1) {
            for sg in [-1.0f32, 1.0] {
                for f in [0.55, 1.0] {
                    let (t, z) = (ct + sg * 0.32 * f, h + 0.08 + 0.47 * f);
                    l.bar(m, WIRE, (post_at(k), t, z), (post_at(k + 1), t, z), 0.02);
                }
            }
        }
    }
}

// ---- rail track (KR-018)

fn rail_track(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use rail_m::*;
    let m = &mut out.mesh;
    let [len, wid, _] = ctx.size;
    let ct = wid / 2.0;
    let g = gauge(ctx.settings.text("gauge")).min(wid - 0.9);
    let concrete = ctx.settings.text("sleepers") == "concrete";
    // the ballast bed, its shoulders sloping out
    m.hexa(
        GRAVEL,
        [
            l.p(0.0, 0.0, -0.04),
            l.p(len, 0.0, -0.04),
            l.p(len, wid, -0.04),
            l.p(0.0, wid, -0.04),
            l.p(0.0, 0.28, BED),
            l.p(len, 0.28, BED),
            l.p(len, wid - 0.28, BED),
            l.p(0.0, wid - 0.28, BED),
        ],
    );
    let half = (g / 2.0 + 0.42).min(wid / 2.0 - 0.06);
    let n = (len / 0.65).floor().max(1.0) as u32;
    for k in 0..n {
        let s = len * (k as f32 + 0.5) / n as f32;
        let skew = 0.03 * (rnd(k, 1, ctx.seed) - 0.5);
        let paint = if concrete {
            CONCRETE
        } else if k % 5 == 3 {
            WOOD
        } else {
            WOOD_DARK
        };
        l.cuboid(m, paint, s - 0.12 + skew, ct - half, BED - 0.06, s + 0.12 + skew, ct + half, BED + 0.045);
        if k % 4 == 1 {
            // a stone or two thrown up on the shoulder
            let t = if k % 8 == 1 { 0.12 } else { wid - 0.2 };
            l.cuboid(m, GRAVEL_DARK, s - 0.3, t, 0.0, s - 0.16, t + 0.1, 0.09);
        }
    }
    for t in [ct - g / 2.0, ct + g / 2.0] {
        l.cuboid(m, RUST_DARK, 0.0, t - 0.065, BED + 0.04, len, t + 0.065, BED + 0.07);
        l.cuboid(m, RUST, 0.003, t - 0.02, BED + 0.06, len - 0.003, t + 0.02, BED + RAIL - 0.03);
        l.cuboid(m, STEEL, 0.006, t - 0.035, BED + RAIL - 0.035, len - 0.006, t + 0.035, BED + RAIL);
        // a fishplate at every joint
        let joints = (len / 10.0).floor() as u32;
        for j in 1..=joints {
            let s = len * j as f32 / (joints + 1) as f32;
            l.cuboid(m, STEEL_DARK, s - 0.28, t - 0.03, BED + 0.072, s + 0.28, t + 0.03, BED + RAIL - 0.04);
            for ds in [-0.18, -0.06, 0.06, 0.18] {
                l.cuboid(m, GALV, s + ds - 0.015, t - 0.042, BED + 0.085, s + ds + 0.015, t + 0.042, BED + 0.104);
            }
        }
    }
    if ctx.settings.flag("overgrown") {
        // weeds between the sleepers
        for k in 0..(len / 1.4) as u32 {
            let r = |salt: u32| rnd(k, salt + 20, ctx.seed);
            let (s, t) = (len * r(1), ct + (r(2) - 0.5) * (wid - 0.5));
            let hgt = 0.2 + 0.3 * r(3);
            for j in 0..3 {
                let a = j as f32 * 2.1 + r(4) * 3.0;
                l.bar(
                    m,
                    if j == 1 { PINE_PALE } else { PINE },
                    (s, t, BED - 0.02),
                    (s + a.cos() * 0.12, t + a.sin() * 0.12, BED + hgt),
                    0.035,
                );
            }
        }
    }
}

// ---- rail wagon (KR-018)

/// A wheel set at `x`: two wheels with their flanges on an axle, `g` apart.
fn wheel_set(m: &mut ArtMesh, f: &Pose, x: f32, ct: f32, g: f32, r: f32) {
    f.rod(m, STEEL_DARK, (x, ct - g / 2.0, r), (x, ct + g / 2.0, r), r * 0.16, 6);
    for sg in [-1.0f32, 1.0] {
        let t = ct + sg * g / 2.0;
        f.rod(m, STEEL_DARK, (x, t - sg * 0.02, r), (x, t + sg * 0.1, r), r, 10);
        f.rod(m, RUST_DARK, (x, t - sg * 0.05, r), (x, t - sg * 0.015, r), r + 0.045, 10);
        f.rod(m, STEEL, (x, t + sg * 0.1, r), (x, t + sg * 0.13, r), r * 0.4, 8);
    }
}

fn rail_wagon(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use rail_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let kind = ctx.settings.text("kind");
    let d = ctx.settings.num("derailed").clamp(0.0, 1.0);
    let body = [RUST, FADED_RED, PUMP, CRATE_GREEN, CAB_TRIM][ctx.settings.int("colour").clamp(0, 4) as usize];
    // on the rails it stands on their top; off them it rolls over toward -t about its -t foot and digs in
    let (dt, z0, roll) = wagon_frame(d);
    let f = Pose { l, c: Vec3::new(0.0, dt, z0), q: Quat::from_rotation_x(roll) };
    let f = &f;
    if kind == "muck" {
        // a narrow-gauge tipping skip: a frame on four small wheels, a V tub in two end stands
        let (g, r) = (gauge("narrow").min(wid - 0.3), 0.2);
        for x in [len * 0.25, len * 0.75] {
            wheel_set(m, f, x, ct, g, r);
        }
        for t in [ct - g / 2.0 + 0.12, ct + g / 2.0 - 0.12] {
            f.bx(m, STEEL_DARK, (0.05, t - 0.04, r + 0.02), (len - 0.05, t + 0.04, r + 0.16));
        }
        for x in [0.0, len - 0.1] {
            f.bx(m, STEEL_DARK, (x, ct - g / 2.0, r + 0.03), (x + 0.1, ct + g / 2.0, r + 0.2));
            f.bx(m, Paint::Hazard, (x - 0.004, ct - 0.2, r + 0.05), (x + 0.104, ct + 0.2, r + 0.18));
            f.rod(m, GALV, (x + 0.05, ct, r + 0.1), (x + if x < 0.05 { -0.14 } else { 0.24 }, ct, r + 0.1), 0.035, 6);
        }
        let (x0, x1, z0) = (0.2, len - 0.2, MUCK_DECK);
        for x in [x0 - 0.04, x1 - 0.02] {
            f.bar(m, STEEL_DARK, (x + 0.03, ct - 0.2, r + 0.15), (x + 0.03, ct, h * 0.72), 0.05);
            f.bar(m, STEEL_DARK, (x + 0.03, ct + 0.2, r + 0.15), (x + 0.03, ct, h * 0.72), 0.05);
            f.rod(m, GALV, (x - 0.02, ct, h * 0.72), (x + 0.08, ct, h * 0.72), 0.05, 6);
        }
        m.hexa(
            body,
            [
                f.p(Vec3::new(x0, ct - 0.14, z0)),
                f.p(Vec3::new(x1, ct - 0.14, z0)),
                f.p(Vec3::new(x1, ct + 0.14, z0)),
                f.p(Vec3::new(x0, ct + 0.14, z0)),
                f.p(Vec3::new(x0, 0.02, h - 0.03)),
                f.p(Vec3::new(x1, 0.02, h - 0.03)),
                f.p(Vec3::new(x1, wid - 0.02, h - 0.03)),
                f.p(Vec3::new(x0, wid - 0.02, h - 0.03)),
            ],
        );
        f.bx(m, STEEL_DARK, (x0 - 0.02, 0.0, h - 0.06), (x1 + 0.02, wid, h));
        f.bx(m, SOIL_DARK, (x0 + 0.04, 0.06, h - 0.05), (x1 - 0.04, wid - 0.06, h + 0.012));
        f.rod(m, SOIL, (len * 0.45, ct, h - 0.02), (len * 0.5, ct, h + 0.14), 0.3, 6);
        f.bar(m, GALV, (x1 + 0.03, ct - 0.25, h * 0.72), (x1 + 0.06, ct - 0.5, h * 0.95), 0.03);
        f.bx(m, SOCK_WHITE, (len * 0.4, ct - 0.02, z0 + 0.1), (len * 0.6, ct + 0.02, z0 + 0.2));
        return;
    }
    let (g, r) = (gauge("standard").min(wid - 0.5), WHEEL);
    // two bogies: side frames, a bolster, axle boxes and springs
    for xb in [(len * 0.2).max(1.3), len - (len * 0.2).max(1.3)] {
        for dx in [-0.85, 0.85] {
            wheel_set(m, f, xb + dx, ct, g, r);
        }
        for sg in [-1.0f32, 1.0] {
            let t = ct + sg * (g / 2.0 + 0.2);
            f.bx(m, STEEL_DARK, (xb - 1.2, t - 0.045, r - 0.1), (xb + 1.2, t + 0.045, r + 0.14));
            for dx in [-0.85, 0.85] {
                f.bx(m, PUMP, (xb + dx - 0.1, t - 0.06, r - 0.09), (xb + dx + 0.1, t + 0.07, r + 0.1));
            }
            f.bx(m, STEEL, (xb - 0.2, t - 0.07, r + 0.02), (xb + 0.2, t + 0.07, r + 0.3));
        }
        f.bx(m, STEEL_DARK, (xb - 0.16, ct - g / 2.0 - 0.2, r + 0.12), (xb + 0.16, ct + g / 2.0 + 0.2, DECK - 0.36));
    }
    // the underframe: solebars, a centre sill, headstocks with buffers and a hook, steps, a brake wheel
    for (a, b) in [(0.1, 0.22), (wid - 0.22, wid - 0.1)] {
        f.bx(m, STEEL_DARK, (0.14, a, DECK - 0.38), (len - 0.14, b, DECK - 0.13));
    }
    f.bx(m, STEEL_DARK, (0.14, ct - 0.12, DECK - 0.4), (len - 0.14, ct + 0.12, DECK - 0.15));
    for (x, sg) in [(0.0, -1.0f32), (len, 1.0)] {
        let (x0, x1) = (x.min(x - sg * 0.15), x.max(x - sg * 0.15));
        f.bx(m, STEEL_DARK, (x0, 0.05, DECK - 0.44), (x1, wid - 0.05, DECK - 0.1));
        for t0 in [0.12, wid - 0.52] {
            let (a, b) = (x + sg * 0.004, x - sg * 0.02);
            f.bx(m, Paint::Hazard, (a.min(b), t0, DECK - 0.4), (a.max(b), t0 + 0.4, DECK - 0.16));
        }
        for t in [ct - 0.87, ct + 0.87] {
            f.rod(m, STEEL_DARK, (x, t, DECK - 0.27), (x + sg * 0.36, t, DECK - 0.27), 0.07, 6);
            f.rod(m, STEEL, (x + sg * 0.36, t, DECK - 0.27), (x + sg * 0.42, t, DECK - 0.27), 0.2, 8);
        }
        f.bar(m, STEEL_DARK, (x, ct, DECK - 0.3), (x + sg * 0.3, ct, DECK - 0.3), 0.08);
        f.bar(m, GALV, (x + sg * 0.3, ct, DECK - 0.3), (x + sg * 0.38, ct, DECK - 0.52), 0.045);
        for (t, tg) in [(0.02, -1.0f32), (wid - 0.02, 1.0)] {
            let xs = x - sg * 0.5;
            f.bar(m, GALV, (xs, t, DECK - 0.2), (xs, t + tg * 0.1, 0.42), 0.035);
            f.bx(m, STEEL_DARK, (xs - 0.16, t + tg * 0.1 - 0.09, 0.38), (xs + 0.16, t + tg * 0.1 + 0.09, 0.42));
        }
    }
    f.bar(m, GALV, (0.1, wid - 0.3, DECK - 0.1), (0.1, wid - 0.3, DECK + 0.95), 0.04);
    f.rod(m, STEEL_DARK, (0.07, wid - 0.3, DECK + 0.95), (0.13, wid - 0.3, DECK + 0.95), 0.2, 8);
    match kind {
        "ballast" => {
            // an open steel box with ribs and a rim, its load heaped to the brim
            f.bx(m, body, (0.1, 0.04, DECK - 0.12), (len - 0.1, wid - 0.04, h - 0.06));
            f.bx(m, STEEL_DARK, (0.06, 0.0, h - 0.09), (len - 0.06, wid, h));
            let ribs = ((len - 0.6) / 1.1).round().max(2.0) as u32;
            for k in 0..=ribs {
                let x = 0.3 + (len - 0.6) * k as f32 / ribs as f32;
                for (a, b) in [(0.004, 0.045), (wid - 0.045, wid - 0.004)] {
                    f.bx(m, STEEL_DARK, (x - 0.05, a, DECK - 0.1), (x + 0.05, b, h - 0.07));
                }
            }
            f.bx(m, GRAVEL, (0.22, 0.14, h - 0.04), (len - 0.22, wid - 0.14, h + 0.015));
            for k in 0..3u32 {
                let x = len * (0.25 + 0.25 * k as f32);
                f.rod(
                    m,
                    if k == 1 { GRAVEL_DARK } else { GRAVEL },
                    (x, ct, h),
                    (x + 0.1, ct, h + 0.16 + 0.05 * k as f32),
                    0.7,
                    7,
                );
            }
            for (t, tg) in [(0.04, -1.0f32), (wid - 0.04, 1.0)] {
                let (a, b) = (t + tg * 0.006, t - tg * 0.02);
                f.bx(m, SOCK_WHITE, (len * 0.5 - 0.3, a.min(b), DECK + 0.25), (len * 0.5 + 0.3, a.max(b), DECK + 0.5));
                for x in [len * 0.3, len * 0.7] {
                    f.rod(m, STEEL, (x, t, DECK + 0.05), (x, t + tg * 0.07, DECK + 0.05), 0.14, 8);
                }
            }
        }
        "pod" => {
            // a sealed pod in three cradles: bands, a hatch with a walkway, a ladder, an outlet, hazard plates
            let pr = (wid / 2.0 - 0.1).min((h - DECK) / 2.0 - 0.08);
            let zc = DECK + pr + 0.06;
            f.bx(m, STEEL_DARK, (0.0, 0.0, DECK - 0.14), (len, wid, DECK - 0.04));
            f.rod(m, SOCK_WHITE, (0.75, ct, zc), (len - 0.75, ct, zc), pr, 12);
            m.frustum(SOCK_WHITE, f.p(Vec3::new(0.76, ct, zc)), f.p(Vec3::new(0.3, ct, zc)), pr, pr * 0.5, 12);
            m.frustum(
                SOCK_WHITE,
                f.p(Vec3::new(len - 0.76, ct, zc)),
                f.p(Vec3::new(len - 0.3, ct, zc)),
                pr,
                pr * 0.5,
                12,
            );
            for u in [0.22, 0.5, 0.78] {
                let x = len * u;
                f.rod(m, body, (x - 0.06, ct, zc), (x + 0.06, ct, zc), pr + 0.02, 12);
                f.bx(m, STEEL_DARK, (x - 0.16, ct - pr * 0.8, DECK - 0.06), (x + 0.16, ct + pr * 0.8, zc - pr * 0.5));
            }
            f.rod(m, STEEL_DARK, (len * 0.36, ct, zc + pr - 0.05), (len * 0.36, ct, zc + pr + 0.12), 0.3, 10);
            f.rod(m, STEEL, (len * 0.36, ct, zc + pr + 0.11), (len * 0.36, ct, zc + pr + 0.15), 0.25, 10);
            f.bx(m, GALV, (len * 0.45, ct - 0.25, zc + pr + 0.0), (len - 1.0, ct + 0.25, zc + pr + 0.04));
            for t in [ct - 0.25, ct + 0.25] {
                f.bar(m, GALV, (len * 0.45, t, zc + pr + 0.45), (len - 1.0, t, zc + pr + 0.45), 0.03);
                for x in [len * 0.45, len * 0.7, len - 1.0] {
                    f.bar(m, GALV, (x, t, zc + pr), (x, t, zc + pr + 0.45), 0.03);
                }
            }
            for t in [ct - 0.2, ct + 0.2] {
                f.bar(m, GALV, (len - 0.22, t, DECK - 0.05), (len - 0.9, t, zc + pr + 0.05), 0.035);
            }
            for k in 0..6 {
                let u = k as f32 / 5.0;
                let (x, z) = (len - 0.22 - 0.66 * u, DECK + (zc + pr - DECK) * u);
                f.bar(m, GALV, (x, ct - 0.2, z), (x, ct + 0.2, z), 0.028);
            }
            f.rod(m, STEEL_DARK, (len * 0.5, ct, zc - pr + 0.05), (len * 0.5, ct, DECK - 0.3), 0.09, 8);
            f.rod(
                m,
                VALVE,
                (len * 0.5 - 0.02, ct - 0.3, DECK - 0.24),
                (len * 0.5 + 0.02, ct - 0.3, DECK - 0.24),
                0.12,
                8,
            );
            f.bar(m, STEEL_DARK, (len * 0.5, ct, DECK - 0.24), (len * 0.5, ct - 0.3, DECK - 0.24), 0.03);
            for (t, tg) in [(ct - pr * 0.97, -1.0f32), (ct + pr * 0.97, 1.0)] {
                let (a, b) = (t + tg * 0.03, t - tg * 0.02);
                f.bx(m, SOCK_ORANGE, (len * 0.6, a.min(b), zc - 0.2), (len * 0.6 + 0.4, a.max(b), zc + 0.2));
                f.bx(
                    m,
                    STEEL_DARK,
                    (len * 0.6 + 0.1, a.min(b) - 0.004, zc - 0.1),
                    (len * 0.6 + 0.3, a.max(b) + 0.004, zc + 0.1),
                );
            }
        }
        _ => {
            // a flat: a planked deck, stake pockets, lashing rings, a few stakes still in, low end boards
            f.bx(m, WOOD, (0.006, 0.0, DECK - 0.13), (len - 0.006, wid, DECK));
            let planks = (len / 0.9).round().max(2.0) as u32;
            for k in 1..planks {
                let x = len * k as f32 / planks as f32;
                f.bx(m, WOOD_DARK, (x - 0.008, 0.012, DECK - 0.004), (x + 0.008, wid - 0.012, DECK + 0.006));
            }
            let pockets = ((len - 0.8) / 1.3).round().max(2.0) as u32;
            for k in 0..=pockets {
                let x = 0.4 + (len - 0.8) * k as f32 / pockets as f32;
                for (a, b, t) in [(-0.03, 0.05, 0.0), (wid - 0.05, wid + 0.03, wid)] {
                    f.bx(m, STEEL, (x - 0.05, a, DECK - 0.2), (x + 0.05, b, DECK + 0.03));
                    if rnd(k * 2 + (t > 0.0) as u32, 1, ctx.seed) < 0.55 {
                        f.bx(m, STEEL_DARK, (x - 0.035, a + 0.012, DECK - 0.1), (x + 0.035, b - 0.012, h));
                    }
                    f.rod(
                        m,
                        GALV,
                        (x + 0.3, t, DECK - 0.08),
                        (x + 0.3, t + if t > 0.0 { 0.04 } else { -0.04 }, DECK - 0.08),
                        0.05,
                        6,
                    );
                }
            }
            for x in [0.02, len - 0.08] {
                f.bx(m, body, (x, 0.06, DECK - 0.01), (x + 0.06, wid - 0.06, DECK + 0.3));
            }
            f.bx(m, SOCK_WHITE, (len * 0.5 - 0.3, -0.012, DECK - 0.34), (len * 0.5 + 0.3, 0.11, DECK - 0.17));
        }
    }
}

// ---- buffer stop (KR-018)

fn buffer_stop(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use rail_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let g = gauge("standard").min(wid - 0.5);
    // a concrete block behind, the frame of old rail in front of it, the beam across with its two pads
    chamfer(m, l, CONCRETE, (len * STOP_BLOCK, 0.15, -0.05), (len, wid - 0.15, h * 0.75), 0.06);
    l.cuboid(m, GRAVEL_DARK, len * STOP_BLOCK - 0.006, 0.2, -0.04, len + 0.006, wid - 0.2, 0.14);
    let beam = len * STOP_BLOCK - 0.16;
    for t in [ct - g / 2.0, ct + g / 2.0] {
        l.bar(m, RUST, (0.1, t, 0.08), (beam + 0.05, t, h * 0.66), 0.09);
        l.bar(m, RUST, (beam + 0.05, t, 0.0), (beam + 0.05, t, h * 0.8), 0.09);
        l.bar(m, RUST_DARK, (beam * 0.5, t, 0.05), (beam * 0.5, t, h * 0.33), 0.07);
        l.cuboid(m, STEEL_DARK, 0.0, t - 0.1, 0.0, 0.25, t + 0.1, 0.05);
    }
    l.cuboid(m, WOOD_DARK, beam - 0.12, 0.05, h * 0.5, beam + 0.02, wid - 0.05, h * 0.78);
    let pad = (wid / 2.0 - 0.32).min(0.87);
    for t in [ct - pad, ct + pad] {
        m.prism(STEEL_DARK, l.p(beam - 0.2, t, h * 0.64), l.p(beam - 0.11, t, h * 0.64), 0.2, 8);
        m.prism(STEEL, l.p(beam - 0.215, t, h * 0.64), l.p(beam - 0.19, t, h * 0.64), 0.14, 8);
    }
    // a red and white board on the beam, a red lamp on a post over it, a number plate on the block
    let stripes = 6;
    let (a, b) = (ct - (wid / 2.0 - 0.25).min(0.55), ct + (wid / 2.0 - 0.25).min(0.55));
    for k in 0..stripes {
        let (t0, t1) = (a + (b - a) * k as f32 / stripes as f32, a + (b - a) * (k + 1) as f32 / stripes as f32);
        let paint = if k % 2 == 0 { BOOM_RED } else { SOCK_WHITE };
        l.cuboid(m, paint, beam - 0.135, t0, h * 0.52, beam - 0.1, t1, h * 0.76);
    }
    l.bar(m, GALV, (beam - 0.05, ct, h * 0.76), (beam - 0.05, ct, h - 0.12), 0.05);
    l.cuboid(m, STEEL_DARK, beam - 0.13, ct - 0.1, h - 0.3, beam + 0.03, ct + 0.1, h - 0.1);
    l.cuboid(m, Paint::TailRed, beam - 0.145, ct - 0.07, h - 0.27, beam - 0.12, ct + 0.07, h - 0.13);
    beacon(m, l.p(beam - 0.05, ct, h - 0.105));
    l.cuboid(m, SOCK_WHITE, len - 0.3, 0.138, h * 0.4, len - 0.05, 0.16, h * 0.55);
}
