//! The small props (`design/maps/KIT_REQUESTS.md` KR-023): ten things that make a story readable at ten metres. A
//! camp chair, a row of jerrycans, a bicycle, a handcart, a wheelbarrow, a survey pillar, a hard hat, a goal post, a
//! shade net, a weighbridge. Built to the harbour props' standard. Schemas: `assets/data/kit/small.ron`.

use super::detail::{chamfer, hazard_t, raked, tyre};
use super::paints::*;
use super::ship::Pose;
use super::site::wire_mesh;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Quat, Vec3};
use std::f32::consts::TAU;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::small_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("camp_chair", camp_chair),
        code("jerrycan_row", jerrycan_row),
        code("bicycle", bicycle),
        code("handcart", handcart),
        code("wheelbarrow", wheelbarrow),
        code("survey_pillar", survey_pillar),
        code("hard_hat", hard_hat),
        code("goal_post", goal_post),
        code("shade_net", shade_net),
        code("weighbridge", weighbridge),
    ]
}

fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

/// A spoked wheel in the frame's x-z plane (its axle along y) at `c`: a rim of `n` bars, a hub, `spokes` spokes.
fn spoked(m: &mut ArtMesh, f: &Pose, rim: Paint, c: (f32, f32, f32), r: f32, w: f32, n: u32, spokes: u32) {
    let at = |k: u32, n: u32, r: f32| {
        let a = TAU * k as f32 / n as f32;
        (c.0 + a.cos() * r, c.1, c.2 + a.sin() * r)
    };
    for k in 0..n {
        f.bar(m, rim, at(k, n, r), at(k + 1, n, r), w);
    }
    for k in 0..spokes {
        f.bar(m, GALV, c, at(k, spokes, r - w * 0.4), w * 0.3);
    }
    f.rod(m, STEEL_DARK, (c.0, c.1 - w * 0.9, c.2), (c.0, c.1 + w * 0.9, c.2), r * 0.13, 6);
}

// ---- camp chair

fn camp_chair(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let paint = [CAP_BLUE, CRATE_GREEN, FADED_RED, SOCK_ORANGE][ctx.settings.int("colour").clamp(0, 3) as usize];
    let fallen = ctx.settings.flag("fallen");
    let (hx, hy, seat) = (len * 0.42, wid * 0.45, h * 0.5);
    // standing, or tipped onto its back
    let f = if fallen {
        Pose {
            l,
            c: Vec3::new(len * 0.35, wid / 2.0, hx * 0.9),
            q: Quat::from_rotation_y(-1.75) * Quat::from_rotation_z(0.15),
        }
    } else {
        Pose { l, c: Vec3::new(len / 2.0, wid / 2.0, 0.0), q: Quat::IDENTITY }
    };
    let f = &f;
    for y in [-hy, hy] {
        // the crossed legs, the back's upright, the arm rest on its strut
        f.rod(m, GALV, (-hx, y, 0.0), (hx, y, seat + 0.02), 0.012, 5);
        f.rod(m, GALV, (hx, y, 0.0), (-hx, y, seat + 0.02), 0.012, 5);
        f.rod(m, GALV, (-hx, y, seat), (-hx - 0.08, y, h), 0.012, 5);
        f.rod(m, GALV, (hx, y, seat), (hx, y, seat + h * 0.2), 0.012, 5);
        f.bar(m, paint, (-hx - 0.04, y, seat + h * 0.22), (hx + 0.03, y, seat + h * 0.2), 0.045);
        for x in [-hx, hx] {
            f.bx(m, RUBBER, (x - 0.02, y - 0.02, -0.004), (x + 0.02, y + 0.02, 0.018));
        }
    }
    for x in [-hx, hx] {
        f.rod(m, GALV, (x, -hy, 0.06), (x, hy, 0.06), 0.01, 5);
    }
    // the seat sagging between its rails, the back with a stripe, a cup in the arm's holder
    f.bx(m, paint, (-hx + 0.01, -hy + 0.01, seat - 0.035), (hx - 0.01, hy - 0.01, seat - 0.015));
    f.bx(m, STEEL_DARK, (-hx + 0.03, -hy + 0.04, seat - 0.016), (hx - 0.05, hy - 0.04, seat - 0.009));
    let back = f.hinged((-hx - 0.012, 0.0, seat + h * 0.14), -0.2);
    back.bx(m, paint, (-0.012, -hy + 0.005, 0.0), (0.012, hy - 0.005, h * 0.34));
    back.bx(m, SOCK_WHITE, (-0.015, -hy + 0.03, h * 0.2), (0.015, hy - 0.03, h * 0.25));
    f.rod(m, STEEL_DARK, (hx * 0.5, hy, seat + h * 0.1), (hx * 0.5, hy, seat + h * 0.215), 0.04, 7);
    f.rod(m, SOCK_WHITE, (hx * 0.5, hy, seat + h * 0.12), (hx * 0.5, hy, seat + h * 0.3), 0.03, 7);
}

// ---- jerrycans

fn jerrycan_row(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let n = ctx.settings.int("count").clamp(1, 8) as u32;
    let pitch = len / n as f32;
    let (cw, cd) = ((pitch - 0.04).min(0.18), (wid - 0.04).min(0.36));
    let paints = [CRATE_GREEN, FADED_RED, SAND_SHADE, CAP_BLUE];
    let mix = ctx.settings.flag("mixed");
    for k in 0..n {
        let r = |salt: u32| rnd(k, salt, ctx.seed);
        let paint = if mix { paints[(r(1) * 4.0) as usize % 4] } else { paints[0] };
        // one of a longer row has fallen over
        let down = n > 2 && k == (rnd(0, 9, ctx.seed) * n as f32) as u32 % n && ctx.settings.flag("one_fallen");
        let c = Vec3::new(pitch * (k as f32 + 0.5), wid / 2.0 + (r(2) - 0.5) * 0.03, if down { cw / 2.0 } else { 0.0 });
        let q = Quat::from_rotation_z((r(3) - 0.5) * 0.3)
            * if down { Quat::from_rotation_x(TAU / 4.0) } else { Quat::IDENTITY };
        let f = Pose { l, c, q };
        let (x, y, top) = (cw / 2.0, cd / 2.0, h * 0.8);
        // the body with its shoulders cut, the pressed cross on each face, three handles, the spout and its cap
        f.bx(m, paint, (-x, -y, 0.0), (x, y, top - 0.05));
        m.hexa(
            paint,
            [
                f.p(Vec3::new(-x, -y, top - 0.05)),
                f.p(Vec3::new(x, -y, top - 0.05)),
                f.p(Vec3::new(x, y, top - 0.05)),
                f.p(Vec3::new(-x, y, top - 0.05)),
                f.p(Vec3::new(-x + 0.01, -y + 0.05, top)),
                f.p(Vec3::new(x - 0.01, -y + 0.05, top)),
                f.p(Vec3::new(x - 0.01, y - 0.03, top)),
                f.p(Vec3::new(-x + 0.01, y - 0.03, top)),
            ],
        );
        for (sg, face) in [(-1.0f32, -x), (1.0, x)] {
            let (a, b) = (face - sg * 0.004, face + sg * 0.006);
            f.bx(m, STEEL_DARK, (a.min(b), -y * 0.7, top * 0.42), (a.max(b), y * 0.7, top * 0.46));
            f.bx(m, STEEL_DARK, (a.min(b) - 0.001, -0.012, top * 0.16), (a.max(b) + 0.001, 0.012, top * 0.74));
        }
        for dx in [-x * 0.6, 0.0, x * 0.6] {
            f.bar(m, paint, (dx, -y * 0.45, top + 0.045), (dx, y * 0.35, top + 0.045), 0.022);
            for dy in [-y * 0.45, y * 0.35] {
                f.bar(m, paint, (dx, dy, top - 0.01), (dx, dy, top + 0.05), 0.02);
            }
        }
        f.rod(m, STEEL_DARK, (0.0, y - 0.07, top - 0.03), (0.0, y + 0.01, top + 0.07), 0.03, 6);
        f.rod(m, GALV, (0.0, y + 0.005, top + 0.062), (0.0, y + 0.03, top + 0.092), 0.036, 6);
    }
}

// ---- bicycle

fn bicycle(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let paint = [FADED_RED, CAP_BLUE, CRATE_GREEN, SOCK_WHITE][ctx.settings.int("colour").clamp(0, 3) as usize];
    let r = (h * 0.32).min(len * 0.19);
    // on its stand, leaning a little; or lying on its side
    let f = if ctx.settings.flag("lying") {
        Pose {
            l,
            c: Vec3::new(0.0, wid * 0.5 + h * 0.4, 0.06),
            q: Quat::from_rotation_x(1.5) * Quat::from_rotation_z(0.0),
        }
    } else {
        Pose { l, c: Vec3::new(0.0, wid / 2.0, 0.0), q: Quat::from_rotation_x(-0.13) }
    };
    let f = &f;
    let (xb, xf) = (r + 0.02, len - r - 0.02);
    for x in [xb, xf] {
        spoked(m, f, TYRE, (x, 0.0, r), r - 0.02, 0.04, 12, 6);
    }
    // the frame: seat tube, top and down tubes, the stays, the fork, the head tube
    let (bb, seat, head) =
        ((xb + (xf - xb) * 0.42, 0.0, r * 0.85), (xb + (xf - xb) * 0.32, 0.0, h * 0.82), (xf - r * 0.55, 0.0, h * 0.8));
    f.bar(m, paint, bb, seat, 0.035);
    f.bar(m, paint, (seat.0 + 0.01, 0.0, seat.2 - 0.1), (head.0, 0.0, head.2 - 0.06), 0.035);
    f.bar(m, paint, bb, (head.0 + 0.02, 0.0, head.2 - 0.2), 0.04);
    f.bar(m, paint, (head.0 + 0.04, 0.0, head.2 - 0.26), (head.0 - 0.03, 0.0, head.2 + 0.04), 0.045);
    for y in [-0.04, 0.04] {
        f.bar(m, paint, (bb.0, y, bb.2), (xb, y, r), 0.022);
        f.bar(m, paint, (seat.0 + 0.01, y, seat.2 - 0.12), (xb, y, r), 0.02);
        f.bar(m, GALV, (head.0 + 0.04, y, head.2 - 0.26), (xf, y, r), 0.022);
    }
    // the saddle, the bars with their grips, the crank with its pedals, the chain's guard, the stand, a rack
    f.bx(m, STEEL_DARK, (seat.0 - 0.14, -0.06, seat.2), (seat.0 + 0.1, 0.06, seat.2 + 0.04));
    f.bar(m, GALV, (head.0 - 0.03, 0.0, head.2 + 0.04), (head.0 - 0.05, 0.0, head.2 + 0.14), 0.025);
    f.bar(m, GALV, (head.0 - 0.05, -wid * 0.42, head.2 + 0.14), (head.0 - 0.05, wid * 0.42, head.2 + 0.14), 0.022);
    for y in [-wid * 0.44, wid * 0.34] {
        f.bar(m, RUBBER, (head.0 - 0.05, y, head.2 + 0.14), (head.0 - 0.05, y + wid * 0.1, head.2 + 0.14), 0.03);
    }
    f.rod(m, GALV, (bb.0, -0.035, bb.2), (bb.0, 0.035, bb.2), 0.075, 8);
    for (sg, a) in [(-1.0f32, 0.6f32), (1.0, 0.6 + TAU / 2.0)] {
        let (px, pz) = (bb.0 + a.cos() * 0.16, bb.2 + a.sin() * 0.16);
        f.bar(m, STEEL_DARK, (bb.0, sg * 0.05, bb.2), (px, sg * 0.05, pz), 0.02);
        f.bx(m, RUBBER, (px - 0.04, sg * 0.05, pz - 0.012), (px + 0.04, sg * 0.14, pz + 0.012));
    }
    f.bx(m, paint, (xb + 0.02, 0.045, r - 0.03), (bb.0 + 0.06, 0.06, r * 0.85 + 0.07));
    f.bar(m, GALV, (bb.0 - 0.06, -0.05, bb.2 - 0.03), (bb.0 - 0.2, -0.2, 0.0), 0.016);
    f.bx(m, STEEL_DARK, (xb - r * 0.8, -0.07, 2.0 * r + 0.02), (xb + r * 0.5, 0.07, 2.0 * r + 0.035));
    for y in [-0.06, 0.06] {
        f.bar(m, STEEL_DARK, (xb - r * 0.5, y, 2.0 * r + 0.02), (xb, y, r), 0.012);
    }
    f.bx(
        m,
        Paint::TailRed,
        (xb - r * 0.8 - 0.012, -0.03, 2.0 * r - 0.03),
        (xb - r * 0.8 + 0.004, 0.03, 2.0 * r + 0.018),
    );
    f.rod(m, LAMP, (head.0 + 0.06, 0.0, head.2 - 0.1), (head.0 + 0.1, 0.0, head.2 - 0.1), 0.04, 7);
}

// ---- handcart

fn handcart(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let r = h * 0.38;
    let bed = r + 0.06;
    let (b0, b1) = (len * 0.28, len);
    let f = Pose { l, c: Vec3::new(0.0, 0.0, 0.0), q: Quat::IDENTITY };
    // two big spoked wheels on an axle under the bed's middle
    let ax = b0 + (b1 - b0) * 0.5;
    for (y, sg) in [(0.03, -1.0f32), (wid - 0.03, 1.0)] {
        spoked(m, &f, STEEL_DARK, (ax, y, r), r - 0.02, 0.04, 12, 8);
        let _ = sg;
    }
    l.bar(m, STEEL_DARK, (ax, 0.03, r), (ax, wid - 0.03, r), 0.04);
    // the bed: two bearers, planks with gaps, low side rails on stanchions, an end board
    for t in [0.14, wid - 0.14] {
        l.bar(m, WOOD_DARK, (0.0, t, bed + h * 0.3), (b0, t, bed - 0.03), 0.05);
        l.bar(m, WOOD_DARK, (b0, t, bed - 0.03), (b1, t, bed - 0.03), 0.06);
    }
    let planks = 5;
    for k in 0..planks {
        let (t0, t1) =
            (0.09 + (wid - 0.18) * k as f32 / planks as f32, 0.09 + (wid - 0.18) * (k + 1) as f32 / planks as f32);
        l.cuboid(
            m,
            if k % 2 == 0 { WOOD } else { WOOD_PALE },
            b0,
            t0 + 0.006,
            bed,
            b1 - 0.01 * (k % 2) as f32,
            t1 - 0.006,
            bed + 0.03,
        );
    }
    for t in [0.1, wid - 0.1] {
        for u in [0.05, 0.5, 0.95] {
            let s = b0 + (b1 - b0) * u;
            l.bar(m, WOOD_DARK, (s, t, bed + 0.02), (s, t, h - 0.02), 0.035);
        }
        l.bar(m, WOOD, (b0, t, h - 0.04), (b1, t, h - 0.04), 0.045);
    }
    l.cuboid(m, WOOD, b1 - 0.03, 0.1, bed + 0.03, b1, wid - 0.1, h - 0.06);
    // the handle bar across, a prop leg under the front, iron straps
    l.bar(m, GALV, (0.0, 0.1, bed + h * 0.3), (0.0, wid - 0.1, bed + h * 0.3), 0.035);
    l.bar(m, STEEL_DARK, (b0 + 0.1, ct, bed - 0.04), (b0 + 0.02, ct, 0.0), 0.04);
    for u in [0.2, 0.8] {
        let s = b0 + (b1 - b0) * u;
        l.cuboid(m, STEEL_DARK, s - 0.02, 0.085, bed - 0.004, s + 0.02, wid - 0.085, bed + 0.034);
    }
    if ctx.settings.flag("load") {
        // two sacks and a crate on the bed
        for (k, (u, t)) in [(0.3f32, 0.35f32), (0.55, 0.6)].into_iter().enumerate() {
            let c = Vec3::new(b0 + (b1 - b0) * u, wid * t, bed + 0.034 + 0.16 * k as f32);
            let p = Pose { l, c, q: Quat::from_rotation_z(0.3 + k as f32) };
            p.bx(m, if k == 0 { SACK } else { SACK_DARK }, (-0.3, -0.18, 0.0), (0.3, 0.18, 0.16));
            p.bx(m, ROPE, (0.2, -0.185, 0.02), (0.23, 0.185, 0.165));
        }
        l.cuboid(m, CRATE_GREEN, b1 - 0.45, wid * 0.25, bed + 0.037, b1 - 0.08, wid * 0.7, bed + 0.3);
        l.cuboid(m, STEEL_DARK, b1 - 0.455, wid * 0.25 - 0.005, bed + 0.24, b1 - 0.075, wid * 0.7 + 0.005, bed + 0.26);
    }
}

// ---- wheelbarrow

fn wheelbarrow(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let r = h * 0.27;
    let paint = if ctx.settings.flag("rusty") { RUST } else { CRATE_GREEN };
    // the wheel at the front, between the frame's two tubes; the tubes run back to the handles
    tyre(m, l, len - r, r, ct - 0.045, ct + 0.045, ct - 1.0);
    for (t0, t1) in [(ct - 0.08, wid * 0.08), (ct + 0.08, wid * 0.92)] {
        l.bar(m, GALV, (len - r, t0, r), (len * 0.5, t1, h * 0.42), 0.03);
        l.bar(m, GALV, (len * 0.5, t1, h * 0.42), (0.0, t1, h * 0.78), 0.03);
        l.bar(m, RUBBER, (0.0, t1, h * 0.78), (len * 0.1, t1, h * 0.725), 0.04);
        // a leg under the tray, with a foot
        l.bar(m, GALV, (len * 0.42, t1, h * 0.46), (len * 0.34, t1, 0.0), 0.028);
        l.cuboid(m, STEEL_DARK, len * 0.34 - 0.05, t1 - 0.025, 0.0, len * 0.34 + 0.05, t1 + 0.025, 0.014);
    }
    l.bar(m, GALV, (len * 0.36, wid * 0.08, h * 0.2), (len * 0.36, wid * 0.92, h * 0.2), 0.022);
    // the tray: a pan that widens to its rim, a rolled lip, a brace to the axle
    let (s0, s1, z0, z1) = (len * 0.2, len * 0.78, h * 0.46, h);
    m.hexa(
        paint,
        [
            l.p(s0 + 0.14, wid * 0.24, z0),
            l.p(s1 - 0.2, wid * 0.24, z0),
            l.p(s1 - 0.2, wid * 0.76, z0),
            l.p(s0 + 0.14, wid * 0.76, z0),
            l.p(s0, 0.02, z1 - 0.02),
            l.p(s1, 0.02, z1 - 0.02),
            l.p(s1, wid - 0.02, z1 - 0.02),
            l.p(s0, wid - 0.02, z1 - 0.02),
        ],
    );
    l.cuboid(m, STEEL_DARK, s0 - 0.015, 0.0, z1 - 0.03, s1 + 0.015, wid, z1);
    l.bar(m, STEEL_DARK, (s1 - 0.12, ct, z0 + 0.05), (len - r, ct, r + 0.02), 0.025);
    match ctx.settings.text("load") {
        "sand" => {
            l.cuboid(m, SAND, s0 + 0.03, 0.05, z1 - 0.02, s1 - 0.03, wid - 0.05, z1 + 0.012);
            m.frustum(
                SAND,
                l.p((s0 + s1) / 2.0, ct, z1),
                l.p((s0 + s1) / 2.0 + 0.04, ct, z1 + h * 0.22),
                wid * 0.36,
                0.05,
                7,
            );
            l.bar(m, WOOD, ((s0 + s1) / 2.0 + 0.1, ct + 0.08, z1 + 0.02), (s0 - 0.1, ct + 0.2, z1 + h * 0.5), 0.03);
        }
        "rubble" => {
            l.cuboid(m, GRAVEL_DARK, s0 + 0.03, 0.05, z1 - 0.02, s1 - 0.03, wid - 0.05, z1 + 0.012);
            for k in 0..6u32 {
                let q = |salt: u32| rnd(k, salt, ctx.seed);
                let c =
                    Vec3::new(s0 + 0.12 + (s1 - s0 - 0.24) * q(1), wid * (0.2 + 0.6 * q(2)), z1 + 0.02 + 0.05 * q(3));
                let p = Pose { l, c, q: Quat::from_rotation_z(q(4) * 3.0) * Quat::from_rotation_x(0.5 * q(5) + 0.07) };
                p.bx(m, [BRICK, CONCRETE, BRICK_DARK][k as usize % 3], (-0.09, -0.06, -0.03), (0.09, 0.06, 0.05));
            }
        }
        _ => {}
    }
}

// ---- survey pillar

fn survey_pillar(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let half = len.min(wid) / 2.0;
    // a base slab, a tapered pillar, a painted band, the brass plate with its bolt, a number plate, a stencil
    chamfer(m, l, CONCRETE, (cs - half, ct - half, -0.05), (cs + half, ct + half, 0.12), 0.03);
    m.frustum(CONCRETE, l.p(cs, ct, 0.1), l.p(cs, ct, h - 0.03), half * 0.82, half * 0.5, 4);
    m.frustum(SOCK_WHITE, l.p(cs, ct, h * 0.62), l.p(cs, ct, h * 0.8), half * 0.636, half * 0.572, 4);
    m.frustum(STEEL_DARK, l.p(cs, ct, h * 0.69), l.p(cs, ct, h * 0.73), half * 0.622, half * 0.608, 4);
    l.cuboid(m, CONCRETE, cs - half * 0.42, ct - half * 0.42, h - 0.04, cs + half * 0.42, ct + half * 0.42, h - 0.012);
    m.prism(BELL, l.p(cs, ct, h - 0.016), l.p(cs, ct, h), half * 0.3, 8);
    m.prism(STEEL_DARK, l.p(cs, ct, h - 0.004), l.p(cs, ct, h + 0.02), 0.012, 6);
    let face = ct - half * 0.66;
    l.cuboid(m, GALV, cs - 0.07, face - 0.03, h * 0.36, cs + 0.07, face + 0.06, h * 0.45);
    l.cuboid(m, STEEL_DARK, cs - 0.05, face - 0.034, h * 0.39, cs + 0.05, face + 0.05, h * 0.42);
    if ctx.settings.flag("witness_posts") {
        // three low marker posts round it
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.4;
            let (s, t) = (cs + a.cos() * half * 2.6, ct + a.sin() * half * 2.6);
            m.prism(SOCK_WHITE, l.p(s, t, 0.0), l.p(s, t, h * 0.5), 0.035, 6);
            m.prism(BOOM_RED, l.p(s, t, h * 0.5 - 0.004), l.p(s, t, h * 0.5 + 0.1), 0.037, 6);
        }
    }
}

// ---- hard hat

fn hard_hat(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let paint = [SOCK_ORANGE, SOCK_WHITE, CAP_BLUE, PUMP][ctx.settings.int("colour").clamp(0, 3) as usize];
    let upturned = ctx.settings.flag("upturned");
    let (rx, top) = (wid * 0.46, h);
    let f = if upturned {
        Pose { l, c: Vec3::new(len / 2.0, wid / 2.0, h * 0.98), q: Quat::from_rotation_x(TAU / 2.0 - 0.25) }
    } else {
        Pose { l, c: Vec3::new(len / 2.0, wid / 2.0, 0.0), q: Quat::IDENTITY }
    };
    // the brim with its peak, the shell in two rings, the ridge over its crown, the cradle inside
    let at = |x: f32, z: f32| f.p(Vec3::new(x, 0.0, z));
    m.frustum(paint, at(0.0, 0.0), at(0.0, 0.02), rx * 1.08, rx * 1.06, 10);
    f.bx(m, paint, (rx * 0.7, -rx * 0.62, 0.0), (len / 2.0, rx * 0.62, 0.018));
    m.frustum(paint, at(0.0, 0.016), at(0.0, top * 0.6), rx * 0.98, rx * 0.84, 10);
    m.frustum(paint, at(0.0, top * 0.6), at(0.0, top * 0.94), rx * 0.84, rx * 0.4, 10);
    f.bx(m, paint, (-rx * 0.8, -0.018, top * 0.55), (rx * 0.8, 0.018, top));
    f.bx(m, STEEL_DARK, (rx * 0.3, -rx * 0.3, top * 0.3), (rx * 0.995, rx * 0.3, top * 0.42));
    m.frustum(STEEL_DARK, at(0.0, -0.004), at(0.0, 0.006), rx * 0.9, rx * 0.9, 10);
}

// ---- goal post

/// A patch of bare ground round `c` (s, t), `r` in s and t, its top `z` over the ground: a ragged outline (each of
/// its `n` corners nearer or further by the seed), with `skirt` a rim down into the ground so nothing shows under it
/// (a patch that lies on another needs none).
#[allow(clippy::too_many_arguments)]
fn scuff(
    m: &mut ArtMesh,
    l: &Local,
    paint: Paint,
    c: (f32, f32),
    r: (f32, f32),
    z: f32,
    n: u32,
    skirt: bool,
    seed: u32,
) {
    let up = l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0);
    let at = |i: u32, grow: f32, z: f32| {
        let i = i % n;
        let a = std::f32::consts::TAU * (i as f32 + 0.35 * (rnd(i, 3, seed) - 0.5)) / n as f32;
        let k = (0.72 + 0.4 * rnd(i, 5, seed)) * grow;
        l.p(c.0 + r.0 * k * a.cos(), c.1 + r.1 * k * a.sin(), z)
    };
    let mid = l.p(c.0, c.1, z);
    for i in 0..n {
        let (a, b) = (at(i, 1.0, z), at(i + 1, 1.0, z));
        m.poly(paint, &[mid, a, b], up);
        if !skirt {
            continue;
        }
        let (a0, b0) = (at(i, 1.12, -0.03), at(i + 1, 1.12, -0.03));
        let out = ((a + b) / 2.0 - mid).normalize_or_zero();
        m.poly(paint, &[a0, b0, b, a], (up + out * 0.3).normalize());
    }
}

fn goal_post(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let bar = GOAL_BAR;
    let paint = if ctx.settings.flag("rusty") { RUST } else { SOCK_WHITE };
    // the mouth faces -t: two posts and a crossbar, stays back to a ground bar, the net behind
    let front = bar;
    for s in [bar, len - bar] {
        m.prism(paint, l.p(s, front, -0.05), l.p(s, front, h - bar), bar, 8);
        l.bar(m, paint, (s, front, h - bar), (s, front + wid * 0.35, h - bar), bar * 1.2);
        l.bar(m, paint, (s, front + wid * 0.35, h - bar), (s, wid - 0.04, 0.04), bar);
        l.bar(m, paint, (s, front + 0.05, 0.035), (s, wid - 0.04, 0.035), bar * 0.9);
        l.cuboid(m, STEEL_DARK, s - 0.1, front - 0.1, 0.0, s + 0.1, front + 0.1, 0.02);
    }
    l.bar(m, paint, (0.0, front, h - bar), (len, front, h - bar), bar * 2.0);
    l.bar(m, paint, (bar, wid - 0.04, 0.04), (len - bar, wid - 0.04, 0.04), bar);
    if ctx.settings.flag("net") {
        let (a, b, top, back) = (bar * 1.8, len - bar * 1.8, h - bar * 2.2, front + wid * 0.35);
        wire_mesh(m, [l.p(a, back, top), l.p(b, back, top), l.p(b, wid - 0.05, 0.06), l.p(a, wid - 0.05, 0.06)]);
        wire_mesh(m, [l.p(a, front + 0.06, top), l.p(b, front + 0.06, top), l.p(b, back, top), l.p(a, back, top)]);
        for s in [a, b] {
            wire_mesh(
                m,
                [l.p(s, front + 0.06, 0.08), l.p(s, wid - 0.06, 0.08), l.p(s, back, top), l.p(s, front + 0.06, top)],
            );
        }
        // sand bags on the ground bar
        for u in [0.25, 0.7] {
            let p = Pose { l, c: Vec3::new(len * u, wid - 0.06, 0.07), q: Quat::from_rotation_z(0.2 - u) };
            p.bx(m, SACK, (-0.25, -0.14, 0.0), (0.25, 0.14, 0.12));
        }
    }
    // the goal mouth: bare scuffed ground. A worn oval across the mouth with a ragged edge, the darker hollow where
    // the keeper stands, a paler rim of grit kicked out in front, and a few scrapes across it
    let k = (len / 5.0).min(1.3);
    scuff(m, l, DIRT, (len * 0.5, -0.15), (len * 0.4, 1.05 * k), 0.008, 12, true, ctx.seed ^ 11);
    scuff(m, l, GRAVEL, (len * 0.56, -0.95 * k), (len * 0.2, 0.42 * k), 0.013, 8, true, ctx.seed ^ 23);
    scuff(m, l, DIRT_DARK, (len * 0.48, 0.02), (len * 0.2, 0.5 * k), 0.018, 9, false, ctx.seed ^ 37);
    scuff(m, l, DIRT_DARK, (len * 0.2, -0.3 * k), (len * 0.07, 0.3 * k), 0.018, 6, false, ctx.seed ^ 41);
    scuff(m, l, DIRT_DARK, (len * 0.8, -0.2 * k), (len * 0.06, 0.26 * k), 0.018, 6, false, ctx.seed ^ 53);
    for k in 0..3u32 {
        let q = |salt: u32| rnd(k, salt + 60, ctx.seed);
        let (s, t) = (len * (0.3 + 0.4 * q(1)), -0.7 + 0.8 * q(2));
        l.bar(m, DIRT_DARK, (s, t, 0.03), (s + 0.5 * (q(3) - 0.5), t + 0.35, 0.03), 0.05);
    }
    if ctx.settings.flag("ball") {
        let c = l.p(len * 0.62, wid * 0.5, 0.11);
        m.frustum(SOCK_WHITE, c - (l.p(0.0, 0.0, 0.1) - l.p(0.0, 0.0, 0.0)), c, 0.07, 0.11, 8);
        m.frustum(SOCK_WHITE, c, c + (l.p(0.0, 0.0, 0.1) - l.p(0.0, 0.0, 0.0)), 0.11, 0.06, 8);
    }
}

// ---- shade net

fn shade_net(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let torn = ctx.settings.flag("torn");
    let n = shade_posts(len);
    let at = |k: u32| SHADE_POST + (len - 2.0 * SHADE_POST) * k as f32 / (n - 1) as f32;
    let sag = h * 0.1;
    for k in 0..n {
        let s = at(k);
        for (t, sg) in [(SHADE_POST, -1.0f32), (wid - SHADE_POST, 1.0)] {
            // a post on a foot, a cap, a guy to a peg outside
            m.prism(GALV, l.p(s, t, -0.05), l.p(s, t, h), SHADE_POST, 6);
            l.cuboid(m, STEEL_DARK, s - 0.12, t - 0.12, 0.0, s + 0.12, t + 0.12, 0.025);
            m.prism(STEEL_DARK, l.p(s, t, h - 0.01), l.p(s, t, h + 0.04), SHADE_POST + 0.015, 6);
            l.bar(m, ROPE, (s, t, h - 0.1), (s, t + sg * h * 0.45, 0.03), 0.025);
            l.bar(m, STEEL_DARK, (s, t + sg * h * 0.45, 0.0), (s + 0.04, t + sg * (h * 0.45 + 0.06), 0.2), 0.03);
        }
    }
    // the net in panels between the posts, sagging in the middle; torn, its last panel hangs from one side
    let (t0, t1, tm) = (SHADE_POST, wid - SHADE_POST, wid / 2.0);
    for k in 0..n - 1 {
        let (a, b) = (at(k), at(k + 1));
        if torn && k == n - 2 {
            wire_mesh(
                m,
                [
                    l.p(a, t0, h - 0.06),
                    l.p(a, tm, h - 0.06 - sag),
                    l.p(b - 0.4, tm * 0.6, h * 0.35),
                    l.p(b, t0, h - 0.06),
                ],
            );
            l.bar(m, ROPE, (a, tm, h - 0.06 - sag), (b - 0.4, tm * 0.6, h * 0.35), 0.03);
            l.bar(m, ROPE, (b, t1, h - 0.08), (b + 0.2, t1 - 0.3, h * 0.45), 0.025);
            continue;
        }
        wire_mesh(
            m,
            [l.p(a, t0, h - 0.06), l.p(b, t0, h - 0.06), l.p(b, tm, h - 0.06 - sag), l.p(a, tm, h - 0.06 - sag)],
        );
        wire_mesh(
            m,
            [l.p(a, tm, h - 0.06 - sag), l.p(b, tm, h - 0.06 - sag), l.p(b, t1, h - 0.06), l.p(a, t1, h - 0.06)],
        );
        for t in [t0 - 0.04, t1 + 0.04] {
            l.bar(m, ROPE, (a, t, h - 0.05), (b, t, h - 0.05), 0.03);
        }
    }
    for s in [at(0) - 0.04, at(n - 1) + 0.04] {
        l.bar(m, ROPE, (s, t0, h - 0.05), (s, tm, h - 0.05 - sag), 0.03);
        l.bar(m, ROPE, (s, tm, h - 0.05 - sag), (s, t1, h - 0.05), 0.03);
    }
    // what stands in its shade: a bench and a water drum
    if ctx.settings.flag("bench") {
        let (s, t) = (len * 0.3, wid * 0.62);
        l.cuboid(m, WOOD, s - 0.9, t - 0.16, 0.42, s + 0.9, t + 0.16, 0.47);
        for ds in [-0.75, 0.75] {
            l.cuboid(m, WOOD_DARK, s + ds - 0.04, t - 0.14, 0.0, s + ds + 0.04, t + 0.14, 0.42);
        }
        m.prism(CAP_BLUE, l.p(len * 0.72, wid * 0.7, 0.0), l.p(len * 0.72, wid * 0.7, 0.88), 0.29, 10);
        m.prism(STEEL_DARK, l.p(len * 0.72, wid * 0.7, 0.87), l.p(len * 0.72, wid * 0.7, 0.9), 0.3, 10);
    }
}

// ---- weighbridge

fn weighbridge(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, _] = ctx.size;
    let (r0, r1) = (WEIGH_RAMP, len - WEIGH_RAMP);
    let (k0, k1) = (WEIGH_KERB, wid - WEIGH_KERB);
    // a concrete frame with a ramp at each end, the steel deck in it in plates, a kerb each side with hazard paint
    raked(m, l, CONCRETE, (0.0, k0, -0.05), (r0, k1, WEIGH_DECK), r0 * 0.92, 0.0);
    raked(m, l, CONCRETE, (r1, k0, -0.05), (len, k1, WEIGH_DECK), 0.0, r0 * 0.92);
    l.cuboid(m, STEEL_DARK, r0, k0, -0.05, r1, k1, WEIGH_DECK - 0.012);
    let plates = ((r1 - r0) / 2.4).round().max(1.0) as u32;
    for k in 0..plates {
        let (a, b) = (r0 + (r1 - r0) * k as f32 / plates as f32, r0 + (r1 - r0) * (k + 1) as f32 / plates as f32);
        l.cuboid(m, STEEL, a + 0.02, k0 + 0.03, WEIGH_DECK - 0.03, b - 0.02, k1 - 0.03, WEIGH_DECK);
        // tread bars and four lifting eyes on each plate
        for j in 1..6 {
            let s = a + (b - a) * j as f32 / 6.0;
            l.cuboid(m, GALV, s - 0.02, k0 + 0.2, WEIGH_DECK - 0.004, s + 0.02, k1 - 0.2, WEIGH_DECK + 0.008);
        }
        for (s, t) in [(a + 0.14, k0 + 0.12), (b - 0.14, k0 + 0.12), (b - 0.14, k1 - 0.12), (a + 0.14, k1 - 0.12)] {
            m.prism(STEEL_DARK, l.p(s, t, WEIGH_DECK - 0.002), l.p(s, t, WEIGH_DECK + 0.006), 0.04, 6);
        }
    }
    for (a, b, sg) in [(0.0, k0, -1.0f32), (k1, wid, 1.0)] {
        chamfer(m, l, CONCRETE, (r0 * 0.5, a, -0.05), (len - r0 * 0.5, b, WEIGH_KERB_H), 0.04);
        let face = if sg < 0.0 { a } else { b };
        hazard_t(m, l, face, sg, (r0, r1), (WEIGH_KERB_H * 0.35, WEIGH_KERB_H * 0.8), ((r1 - r0) / 0.8) as u32);
    }
    // the readout on a post outside the +t kerb: a box with a lit window, a lamp, its cable down to the frame
    let (s, t) = (len * 0.5, wid + 0.25);
    l.cuboid(m, STEEL_DARK, s - 0.14, t - 0.14, 0.0, s + 0.14, t + 0.14, 0.03);
    m.prism(GALV, l.p(s, t, 0.02), l.p(s, t, 1.5), 0.045, 6);
    l.cuboid(m, PUMP, s - 0.26, t - 0.1, 1.3, s + 0.26, t + 0.1, 1.75);
    l.cuboid(m, STEEL_DARK, s - 0.2, t - 0.108, 1.5, s + 0.2, t - 0.09, 1.69);
    l.cuboid(m, LAMP, s - 0.16, t - 0.114, 1.54, s + 0.16, t - 0.1, 1.65);
    l.cuboid(m, STEEL_DARK, s - 0.3, t - 0.14, 1.75, s + 0.3, t + 0.12, 1.78);
    m.prism(Paint::TailRed, l.p(s - 0.15, t, 1.78), l.p(s - 0.15, t, 1.9), 0.05, 6);
    m.prism(CRATE_GREEN, l.p(s + 0.15, t, 1.78), l.p(s + 0.15, t, 1.9), 0.05, 6);
    l.bar(m, HOSE, (s, t - 0.05, 0.3), (s, wid - 0.02, WEIGH_KERB_H - 0.02), 0.03);
}
