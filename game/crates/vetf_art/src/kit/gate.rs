//! Small pieces for a checkpoint and a camp door from `design/maps/KIT_REQUESTS.md`: a walk-through scanner arch
//! (KR-090, KR-030), a notice board on legs (KR-091), a boot-brush rack (KR-092). Built to the harbour props'
//! standard. Schemas: `assets/data/kit/works.ron`.

use super::detail::*;
use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::hash01;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::gate_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("scanner_arch", scanner_arch),
        code("notice_board", notice_board),
        code("boot_brush_rack", boot_brush_rack),
    ]
}

fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

fn scanner_arch(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (ct, lintel) = (wid / 2.0, h - ARCH_LINTEL);
    // two columns on base plates, each with a sensor strip and its lamps on the inner face
    for (s0, s1, inner, sg) in [(0.0, ARCH_COL, ARCH_COL, 1.0f32), (len - ARCH_COL, len, len - ARCH_COL, -1.0)] {
        l.cuboid(m, STEEL_DARK, s0 - 0.03, -0.03, 0.0, s1 + 0.03, wid + 0.03, 0.06);
        chamfer(m, l, SOCK_WHITE, (s0, 0.0, 0.05), (s1, wid, lintel + 0.02), 0.03);
        plate_s(m, l, STEEL_DARK, inner, sg, (0.08, wid - 0.08), (0.25, lintel - 0.1), 0.01);
        for k in 0..6 {
            let z = 0.4 + (lintel - 0.7) * k as f32 / 5.0;
            l.cuboid(
                m,
                LAMP,
                inner.min(inner + sg * 0.02),
                ct - 0.03,
                z,
                inner.max(inner + sg * 0.02),
                ct + 0.03,
                z + 0.05,
            );
        }
        for (t, tg) in [(0.0, -1.0), (wid, 1.0)] {
            plate_t(m, l, CAB_TRIM, t, tg, (s0 + 0.03, s1 - 0.03), (0.2, 0.28), 0.006);
            plate_t(m, l, CAB_TRIM, t, tg, (s0 + 0.03, s1 - 0.03), (lintel - 0.3, lintel - 0.22), 0.006);
        }
    }
    // the lintel, the light bar on its front: a dark housing, a green and a red lamp, a beacon on top
    chamfer(m, l, SOCK_WHITE, (-0.02, -0.02, lintel), (len + 0.02, wid + 0.02, h), 0.04);
    l.cuboid(m, STEEL_DARK, 0.2, -0.07, lintel + 0.05, len - 0.2, -0.016, h - 0.07);
    let lamp = (len - 0.6) / 2.0;
    l.cuboid(m, Paint::SignTeal, 0.26, -0.085, lintel + 0.08, 0.26 + lamp - 0.04, -0.06, h - 0.1);
    l.cuboid(m, Paint::TailRed, len - 0.26 - lamp + 0.04, -0.085, lintel + 0.08, len - 0.26, -0.06, h - 0.1);
    beacon(m, l.p(len / 2.0, ct, h - 0.005));
    // a control box on the right column's outside with its screen and keys, a conduit down to a floor box
    let s = len;
    l.cuboid(m, STEEL_DARK, s - 0.004, ct - 0.16, 1.05, s + 0.09, ct + 0.16, 1.55);
    plate_s(m, l, WINDOW, s + 0.09, 1.0, (ct - 0.12, ct + 0.12), (1.3, 1.5), 0.008);
    for k in 0..3 {
        let t = ct - 0.11 + 0.08 * k as f32;
        plate_s(m, l, STEEL, s + 0.09, 1.0, (t, t + 0.06), (1.12, 1.2), 0.012);
    }
    l.bar(m, GALV, (s + 0.045, ct, 1.05), (s + 0.045, ct, 0.16), 0.035);
    l.cuboid(m, STEEL_DARK, s + 0.002, ct - 0.1, 0.0, s + 0.16, ct + 0.1, 0.16);
    // a hazard strip on the ground across the walk-through
    for k in 0..6 {
        let at = |i: u32| ARCH_COL + 0.03 + (len - 2.0 * ARCH_COL - 0.06) * i as f32 / 6.0;
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        l.cuboid(m, paint, at(k), 0.05, 0.0, at(k + 1), wid - 0.05, 0.015);
    }
}

fn notice_board(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let (z0, z1) = (BOARD_Z0, h - 0.14);
    // two legs on feet, a brace between them
    for s in [0.12, len - 0.12] {
        l.cuboid(m, WOOD_DARK, s - 0.05, ct - 0.05, 0.0, s + 0.05, ct + 0.05, h - 0.1);
        l.cuboid(m, WOOD_DARK, s - 0.06, 0.0, 0.0, s + 0.06, wid, 0.07);
        for sg in [-1.0f32, 1.0] {
            l.bar(m, WOOD, (s, ct + sg * (wid / 2.0 - 0.03), 0.06), (s, ct + sg * 0.03, 0.5), 0.05);
        }
    }
    l.cuboid(m, WOOD_DARK, 0.17, ct - 0.02, 0.45, len - 0.17, ct + 0.02, 0.53);
    // the board: its frame, a cork panel each side, a little roof over it
    l.cuboid(m, SACK, 0.2, ct - BOARD_HALF, z0 + 0.05, len - 0.2, ct + BOARD_HALF, z1 - 0.05);
    for (a, b, c, d) in [
        (0.14, len - 0.14, z0, z0 + 0.07),
        (0.14, len - 0.14, z1 - 0.07, z1),
        (0.14, 0.22, z0 + 0.065, z1 - 0.065),
        (len - 0.22, len - 0.14, z0 + 0.065, z1 - 0.065),
    ] {
        l.cuboid(m, WOOD, a, ct - BOARD_HALF - 0.02, c, b, ct + BOARD_HALF + 0.02, d);
    }
    raked(m, l, STEEL_DARK, (0.04, ct - 0.02, h - 0.14), (len - 0.04, ct + 0.02, h), 0.0, 0.0);
    for sg in [-1.0f32, 1.0] {
        let (a, b) = (ct + sg * 0.018, ct + sg * (wid / 2.0 + 0.04));
        m.hexa(
            STEEL_DARK,
            [
                l.p(0.04, a.min(b), h - 0.16 - if a < b { 0.0 } else { 0.07 }),
                l.p(len - 0.04, a.min(b), h - 0.16 - if a < b { 0.0 } else { 0.07 }),
                l.p(len - 0.04, a.max(b), h - 0.16 - if a < b { 0.07 } else { 0.0 }),
                l.p(0.04, a.max(b), h - 0.16 - if a < b { 0.07 } else { 0.0 }),
                l.p(0.04, a.min(b), h - 0.12 - if a < b { 0.0 } else { 0.07 }),
                l.p(len - 0.04, a.min(b), h - 0.12 - if a < b { 0.0 } else { 0.07 }),
                l.p(len - 0.04, a.max(b), h - 0.12 - if a < b { 0.07 } else { 0.0 }),
                l.p(0.04, a.max(b), h - 0.12 - if a < b { 0.07 } else { 0.0 }),
            ],
        );
    }
    // pinned sheets on both faces, each a hair further out than the last, a pin at its top
    let papers = [SOCK_WHITE, SOCK_WHITE, TAPE_WHITE, SOCK_ORANGE, CAP_BLUE, SOCK_WHITE];
    for (face, sg, salt) in [(ct - BOARD_HALF, -1.0f32, 0u32), (ct + BOARD_HALF, 1.0, 50)] {
        let cols = ((len - 0.5) / 0.3).floor().max(1.0) as u32;
        for i in 0..cols {
            let r = |k: u32| rnd(i, salt + k, ctx.seed);
            if r(1) < 0.2 {
                continue;
            }
            let (w, hh) = (0.16 + 0.1 * r(2), 0.2 + 0.16 * r(3));
            let s = 0.25 + (len - 0.5 - w) * (i as f32 + 0.5 * r(4)) / cols as f32;
            let top = z1 - 0.1 - (z1 - z0 - 0.25 - hh).max(0.0) * r(5);
            let proud = 0.004 + 0.002 * i as f32;
            let paint = papers[(r(6) * papers.len() as f32) as usize % papers.len()];
            let (p0, p1) = (face + sg * (proud - 0.003), face + sg * proud);
            l.cuboid(m, paint, s, p0.min(p1), top - hh, s + w, p0.max(p1), top);
            let (a, b) = (face + sg * (proud - 0.0015), face + sg * (proud + 0.012));
            l.cuboid(
                m,
                BOOM_RED,
                s + w / 2.0 - 0.012,
                a.min(b),
                top - 0.035,
                s + w / 2.0 + 0.012,
                a.max(b),
                top - 0.011,
            );
        }
    }
}

fn boot_brush_rack(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let cs = len / 2.0;
    // a tray on four feet with a rim and a grate of slats
    for (s, t) in [(0.04, 0.04), (len - 0.1, 0.04), (0.04, wid - 0.1), (len - 0.1, wid - 0.1)] {
        l.cuboid(m, Paint::Rubber, s, t, 0.0, s + 0.06, t + 0.06, 0.04);
    }
    l.cuboid(m, STEEL_DARK, 0.0, 0.0, 0.035, len, wid, 0.08);
    for (a, b, c, d) in [
        (0.0, len, 0.0, 0.03),
        (0.0, len, wid - 0.03, wid),
        (0.0, 0.03, 0.03, wid - 0.03),
        (len - 0.03, len, 0.03, wid - 0.03),
    ] {
        l.cuboid(m, STEEL, a - 0.004, c - 0.004, 0.07, b + 0.004, d + 0.004, 0.13);
    }
    let n = ((len - 0.12) / 0.07) as u32;
    for k in 0..n {
        let s = 0.06 + (len - 0.14) * k as f32 / (n - 1).max(1) as f32;
        l.cuboid(m, GALV, s, 0.035, 0.078, s + 0.02, wid - 0.035, 0.1);
    }
    // two upright brushes facing each other and one lying between them: a wooden back, a block of bristle
    let (b0, b1) = (wid * 0.25, wid * 0.8);
    for (back, sg) in [(cs - 0.2, 1.0f32), (cs + 0.2, -1.0)] {
        let (a, b) = (back - sg * 0.03, back);
        l.cuboid(m, WOOD, a.min(b), b0, 0.12, a.max(b), b1, BRUSH_BASE + 0.12);
        let (c, d) = (back + sg * 0.001, back + sg * 0.085);
        l.cuboid(m, BARK_DARK, c.min(d), b0 + 0.015, 0.14, c.max(d), b1 - 0.015, BRUSH_BASE + 0.1);
        l.bar(m, STEEL_DARK, (back - sg * 0.03, b0 + 0.04, 0.1), (back - sg * 0.13, b0 + 0.04, 0.11), 0.03);
        l.bar(m, STEEL_DARK, (back - sg * 0.03, b1 - 0.04, 0.1), (back - sg * 0.13, b1 - 0.04, 0.11), 0.03);
    }
    l.cuboid(m, WOOD, cs - 0.11, b0, 0.1, cs + 0.11, b1, 0.125);
    l.cuboid(m, BARK_DARK, cs - 0.1, b0 + 0.015, 0.124, cs + 0.1, b1 - 0.015, 0.19);
    // a scraper bar across the front, a grab post at the back with a rubber grip, a number plate on it
    for s in [0.07, len - 0.07] {
        l.bar(m, STEEL_DARK, (s, 0.07, 0.1), (s, 0.07, 0.3), 0.03);
    }
    l.cuboid(m, STEEL, 0.05, 0.062, 0.29, len - 0.05, 0.078, 0.34);
    m.prism(GALV, l.p(cs, wid - 0.05, 0.08), l.p(cs, wid - 0.05, h - 0.03), 0.022, 6);
    l.bar(m, Paint::Rubber, (cs - 0.16, wid - 0.05, h - 0.02), (cs + 0.16, wid - 0.05, h - 0.02), 0.045);
    plate_t(m, l, SOCK_WHITE, wid - 0.072, -1.0, (cs - 0.07, cs + 0.07), (h - 0.3, h - 0.2), 0.004);
    for s in [cs - 0.035, cs + 0.035] {
        l.bar(m, STEEL_DARK, (s, wid - 0.075, 0.1), (s, wid - 0.03, 0.45), 0.02);
    }
}
