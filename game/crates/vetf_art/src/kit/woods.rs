//! Pieces for HULLFALL's rebuild and its neighbours from `design/maps/KIT_REQUESTS.md`: a ropeway tower (KR-014),
//! site plant (KR-017), a topped tree (KR-060), log piles (KR-061), a deer fence (KR-063), a canopy caught in the
//! trees (KR-064), a row of hives (KR-065), a culvert (KR-031). Schemas: `assets/data/kit/woods.ron`. A vehicle's
//! front is at +s.

use super::detail::*;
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
use vetf_sim::kit::solids::woods_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("ropeway_tower", ropeway_tower),
        code("plant_vehicle", plant_vehicle),
        code("tree_snag", tree_snag),
        code("log_pile", log_pile),
        code("fence_deer", fence_deer),
        code("chute_canopy", chute_canopy),
        code("hive_row", hive_row),
        code("culvert", culvert),
        code("ropeway_span", ropeway_span),
    ]
}

/// A 0..1 value from a piece's seed, a counter and a salt.
fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

// ---- ropeway span (KR-098)

/// A ropeway's ropes across a gap: from the piece's top at its -s end to its top at the +s end (lower by `far_m`),
/// sagging `sag_m` in the middle; a track rope and a thinner haul rope under it. With `car` "hand", a hand
/// cable-car hangs from them at `car_at`: an open steel basket with a rail under a two-wheel carriage.
fn ropeway_span(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (sag, far) = (ctx.settings.num("sag_m"), ctx.settings.num("far_m"));
    let ct = wid / 2.0;
    let rope = |u: f32| h - far * u - 4.0 * sag * u * (1.0 - u);
    let n = ((len / 3.0).round() as u32).clamp(8, 24);
    for k in 0..n {
        let (u0, u1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        m.prism(STEEL_DARK, l.p(len * u0, ct, rope(u0)), l.p(len * u1, ct, rope(u1)), 0.035, 5);
        m.prism(ROPE, l.p(len * u0, ct, rope(u0) - 0.32), l.p(len * u1, ct, rope(u1) - 0.32), 0.02, 4);
    }
    // a clamp where each rope ends
    for (s, u) in [(0.0, 0.0f32), (len, 1.0)] {
        let inn = if u < 0.5 { 0.25 } else { -0.25 };
        m.prism(GALV, l.p(s, ct, rope(u)), l.p(s + inn, ct, rope(u + inn / len)), 0.06, 6);
    }
    if ctx.settings.text("car") != "hand" {
        return;
    }
    let u = ctx.settings.num("car_at").clamp(0.05, 0.95);
    let slope = (rope(u + 0.01) - rope(u - 0.01)) / (0.02 * len);
    // the carriage follows the rope; the basket hangs plumb under it, a little askew where it stuck
    let carriage = Pose { l, c: Vec3::new(len * u, ct, rope(u)), q: Quat::from_rotation_y(-slope.atan()) };
    for x in [-0.32f32, 0.32] {
        carriage.rod(m, GALV, (x, -0.05, 0.13), (x, 0.05, 0.13), 0.13, 10);
        carriage.rod(m, STEEL_DARK, (x, -0.08, 0.13), (x, 0.08, 0.13), 0.03, 6);
    }
    carriage.bx(m, RUST, (-0.48, 0.055, -0.1), (0.48, 0.085, 0.24));
    carriage.bx(m, RUST, (-0.48, -0.085, -0.1), (0.48, -0.055, 0.24));
    carriage.bx(m, STEEL_DARK, (-0.1, -0.1, -0.44), (0.1, 0.1, -0.24));
    let b = Pose {
        l,
        c: Vec3::new(len * u, ct, rope(u) - 0.1),
        q: Quat::from_rotation_x(0.07) * Quat::from_rotation_z(0.12),
    };
    let (hs, ht) = (CAR_LEN / 2.0, (CAR_WID / 2.0).min(wid / 2.0 - 0.05));
    let (floor, rail) = (-CAR_DROP, -CAR_DROP + 1.0);
    // the hanger: a bar down from the carriage to a yoke, four rods from the yoke to the basket's corners
    b.bar(m, STEEL_DARK, (0.0, 0.0, 0.0), (0.0, 0.0, -0.5), 0.07);
    b.bx(m, STEEL_DARK, (-0.3, -0.05, -0.56), (0.3, 0.05, -0.48));
    for (x, y) in [(-hs, -ht), (hs, -ht), (hs, ht), (-hs, ht)] {
        b.bar(m, STEEL, (x.signum() * 0.28, 0.0, -0.52), (x, y, rail), 0.035);
        b.bar(m, FADED_RED, (x, y, floor + 0.164), (x, y, rail), 0.05);
    }
    // the floor: a frame and boards with gaps
    b.bx(m, STEEL_DARK, (-hs, -ht, floor - 0.06), (hs, ht, floor));
    for k in 0..5 {
        let x0 = -hs + 0.04 + k as f32 * (2.0 * hs - 0.08) / 5.0;
        b.bx(m, WOOD, (x0, -ht + 0.03, floor), (x0 + (2.0 * hs - 0.08) / 5.0 - 0.03, ht - 0.03, floor + 0.035));
    }
    // a top rail and a mid rail round it, a toe plate, open at the +s end but for a chain
    for z in [rail, floor + 0.52] {
        b.bar(m, FADED_RED, (-hs, -ht, z), (hs, -ht, z), 0.045);
        b.bar(m, FADED_RED, (-hs, ht, z), (hs, ht, z), 0.045);
        b.bar(m, FADED_RED, (-hs, -ht, z), (-hs, ht, z), 0.045);
    }
    b.bx(m, RUST, (-hs, -ht - 0.012, floor), (hs, -ht + 0.012, floor + 0.16));
    b.bx(m, RUST, (-hs, ht - 0.012, floor), (hs, ht + 0.012, floor + 0.16));
    b.bx(m, RUST, (-hs - 0.012, -ht, floor), (-hs + 0.012, ht, floor + 0.16));
    b.bar(m, GALV, (hs, -ht, rail - 0.05), (hs, 0.0, rail - 0.22), 0.02);
    b.bar(m, GALV, (hs, 0.0, rail - 0.22), (hs, ht, rail - 0.05), 0.02);
    // the hand crank on its post: a wheel that grips the haul rope, a handle
    b.bar(m, STEEL_DARK, (-hs + 0.25, 0.0, floor + 0.02), (-hs + 0.25, 0.0, -0.3), 0.05);
    b.rod(m, GALV, (-hs + 0.25, -0.04, -0.22), (-hs + 0.25, 0.04, -0.22), 0.16, 10);
    b.bar(m, STEEL, (-hs + 0.25, 0.04, -0.22), (-hs + 0.25, 0.2, -0.22), 0.03);
    b.bar(m, WOOD_DARK, (-hs + 0.25, 0.2, -0.22), (-hs + 0.25, 0.2, -0.4), 0.04);
    // a number plate on its side, a coil of rope and a tool box on the floor
    b.bx(m, TAPE_WHITE, (-0.22, -ht - 0.03, floor + 0.6), (0.22, -ht - 0.015, floor + 0.82));
    b.bx(m, CRATE_GREEN, (hs - 0.5, -ht + 0.08, floor + 0.035), (hs - 0.12, -ht + 0.34, floor + 0.24));
    b.rod(m, ROPE, (0.1, ht - 0.28, floor + 0.035), (0.1, ht - 0.28, floor + 0.13), 0.17, 8);
}

// ---- ropeway tower (KR-014)

fn ropeway_tower(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let steel = ctx.settings.text("style") == "steel";
    let (leg, tie, hut) = if steel { (PUMP, STEEL_DARK, CAB) } else { (WOOD_DARK, WOOD, WOOD_PALE) };
    let (cs, ct) = (len * ROPE_AT, wid / 2.0);
    let apex = (cs, ct, h - 0.6);
    // the A-frame across t, a tie between its legs
    for t in [0.2, wid - 0.2] {
        l.bar(m, leg, (cs, t, 0.0), apex, ROPE_LEG);
        l.cuboid(m, STEEL_DARK, cs - 0.4, t - 0.35, 0.0, cs + 0.4, t + 0.35, 0.2);
    }
    let half = (ct - 0.2) * 0.5;
    l.bar(m, tie, (cs, ct - half, apex.2 * 0.5), (cs, ct + half, apex.2 * 0.5), ROPE_LEG * 0.6);
    // two stays back to the ground at the -s end, one each side of the hut
    for t in [0.2, wid - 0.2] {
        l.bar(m, if steel { WIRE } else { tie }, (cs - 0.2, ct, apex.2), (0.3, t, 0.1), if steel { 0.08 } else { 0.2 });
    }
    // the head beam with its sheave, the haul rope out of the +s end
    l.cuboid(m, leg, cs - 0.5, ct - 0.35, h - 0.78, cs + 0.95, ct + 0.35, h - 0.5);
    l.drum(m, STEEL_DARK, cs + 0.6, h - 0.52, ct - 0.1, ct + 0.1, 0.5, 12);
    l.bar(m, WIRE, (cs + 0.6, ct, h - 0.03), (len, ct, h - 0.4), 0.06);
    // crossed braces under the tie, cleats up one leg to the head, a guard over the sheave, a lamp on the beam
    let lean = |z: f32| (ct - 0.2) * (1.0 - z / apex.2);
    for (a, b) in [(-1.0f32, 1.0f32), (1.0, -1.0)] {
        let (z0, z1) = (0.5, apex.2 * 0.5 - 0.2);
        l.bar(m, tie, (cs, ct + a * lean(z0), z0), (cs, ct + b * lean(z1), z1), ROPE_LEG * 0.35);
    }
    let rungs = ((apex.2 - 1.0) / 0.6) as u32;
    for k in 0..rungs {
        let z = 0.8 + k as f32 * 0.6;
        let t = ct - lean(z);
        l.cuboid(m, STEEL_DARK, cs - 0.32, t - 0.05, z, cs + 0.32, t + 0.05, z + 0.05);
    }
    l.cuboid(m, STEEL_DARK, cs + 0.05, ct - 0.16, h - 0.5, cs + 1.15, ct - 0.12, h - 0.02);
    l.cuboid(m, STEEL_DARK, cs + 0.05, ct + 0.12, h - 0.5, cs + 1.15, ct + 0.16, h - 0.02);
    plate_s(m, l, LAMP, cs - 0.5, -1.0, (ct - 0.12, ct + 0.12), (h - 0.72, h - 0.56), 0.04);
    if ctx.settings.text("end") == "anchor" {
        // an anchor: the rope comes down to a concrete block with a hazard band and its shackle
        l.cuboid(m, CONCRETE, 0.2, ct - 0.7, 0.0, 1.5, ct + 0.7, 0.9);
        hazard_s(m, l, 1.5, 1.0, (ct - 0.7, ct + 0.7), (0.62, 0.84), 6);
        l.cuboid(m, STEEL_DARK, 0.7, ct - 0.12, 0.9 - 0.01, 1.1, ct + 0.12, 1.02);
        l.bar(m, WIRE, (cs + 0.1, ct, h - 0.52), (0.9, ct, 0.85), 0.06);
    } else if ctx.settings.flag("winch") {
        // a head: the winch hut behind the legs, its drum in front of it, the rope up to the sheave
        let (s0, s1) = ROPE_HUT;
        l.cuboid(m, hut, s0, ct - ROPE_HUT_HALF, 0.0, s1, ct + ROPE_HUT_HALF, 2.0);
        l.cuboid(m, STEEL_DARK, s0 - 0.12, ct - ROPE_HUT_HALF - 0.12, 1.97, s1 + 0.25, ct + ROPE_HUT_HALF + 0.12, 2.14);
        l.cuboid(m, STEEL_DARK, s1 - 0.02, ct - 0.4, 0.05, s1 + 0.015, ct + 0.4, 1.8);
        l.cuboid(m, STEEL_DARK, s1 + 0.2, ct - 0.6, 0.0, s1 + 0.95, ct + 0.6, 0.2);
        l.drum(m, STEEL, s1 + 0.55, 0.62, ct - 0.5, ct + 0.5, 0.42, 10);
        // the drum's flanges and its brake lever, a window and a handle on the hut, a stove pipe through its roof
        for t in [ct - 0.56, ct + 0.5] {
            l.drum(m, STEEL_DARK, s1 + 0.55, 0.62, t, t + 0.06, 0.56, 10);
        }
        l.bar(m, STEEL_DARK, (s1 + 0.9, ct + 0.62, 0.2), (s1 + 1.05, ct + 0.62, 1.25), 0.05);
        l.cuboid(m, BOOM_RED, s1 + 1.0, ct + 0.58, 1.22, s1 + 1.1, ct + 0.66, 1.36);
        for (t, sg) in [(ct - ROPE_HUT_HALF, -1.0), (ct + ROPE_HUT_HALF, 1.0)] {
            l.cuboid(
                m,
                STEEL_DARK,
                s0 + 0.5,
                t.min(t + sg * 0.012) - 0.002 * (sg > 0.0) as u32 as f32,
                1.02,
                s0 + 1.4,
                t.max(t + sg * 0.012) + 0.002 * (sg < 0.0) as u32 as f32,
                1.62,
            );
            plate_t(m, l, WINDOW, t, sg, (s0 + 0.56, s0 + 1.34), (1.08, 1.56), 0.02);
        }
        plate_s(m, l, STEEL, s1 + 0.015, 1.0, (ct + 0.22, ct + 0.3), (0.95, 1.1), 0.03);
        m.prism(STEEL_DARK, l.p(s0 + 0.4, ct + 0.5, 2.1), l.p(s0 + 0.4, ct + 0.5, 2.8), 0.07, 6);
        m.prism(STEEL_DARK, l.p(s0 + 0.4, ct + 0.5, 2.78), l.p(s0 + 0.4, ct + 0.5, 2.86), 0.12, 6);
        l.bar(m, WIRE, (s1 + 0.55, ct, 1.0), (cs + 0.15, ct, h - 0.55), 0.06);
    }
    if ctx.settings.flag("buckets") {
        // a carrier on the rope near the +s end, its bucket under it
        let (s, z) = (len - 0.9, h - 0.4);
        l.cuboid(m, STEEL_DARK, s - 0.25, ct - 0.08, z - 0.12, s + 0.25, ct + 0.08, z + 0.12);
        l.bar(m, STEEL_DARK, (s, ct, z - 0.1), (s, ct, z - 1.3), 0.07);
        l.cuboid(m, RUST, s - 0.5, ct - 0.4, z - 2.0, s + 0.5, ct + 0.4, z - 1.25);
    }
}

// ---- site plant (KR-017)

/// A two-part boom in the plane `t`: from its foot over a knee to its tip, pins at the three joints, a ram
/// under the first part and one over the second.
#[allow(clippy::too_many_arguments)]
fn boom(
    m: &mut ArtMesh,
    l: &Local,
    paints: (Paint, Paint),
    t: f32,
    foot: (f32, f32),
    knee: (f32, f32),
    tip: (f32, f32),
    w: (f32, f32),
) {
    l.bar(m, paints.0, (foot.0, t, foot.1), (knee.0, t, knee.1), w.0);
    l.bar(m, paints.1, (knee.0, t, knee.1), (tip.0, t, tip.1), w.1);
    for ((s, z), half) in [(foot, w.0), (knee, w.0), (tip, w.1)] {
        pin(m, l, s, z, (t - half / 2.0 - 0.05, t + half / 2.0 + 0.05), half * 0.42);
    }
    let on = |a: (f32, f32), b: (f32, f32), u: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
    let (a, b) = (on(foot, knee, 0.08), on(foot, knee, 0.62));
    ram(m, l, (a.0 + 0.25, t, a.1 - 0.45), (b.0, t, b.1 - w.0 * 0.6), 0.14);
    let (a, b) = (on(foot, knee, 0.7), on(knee, tip, 0.3));
    ram(m, l, (a.0, t, a.1 + w.0 * 0.75), (b.0 + 0.12, t, b.1 + w.1 * 0.9), 0.12);
}

/// The tail of a machine at `s` (looking back): a hazard band and two tail lamps over it.
fn tail(m: &mut ArtMesh, l: &Local, s: f32, t: (f32, f32), z: f32) {
    hazard_s(m, l, s, -1.0, (t.0 + 0.1, t.1 - 0.1), (z, z + 0.22), 6);
    lamps_s(m, l, Paint::TailRed, s, -1.0, &[t.0 + 0.2, t.1 - 0.2], 0.2, (z + 0.3, z + 0.42));
}

fn plant_vehicle(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let both = |m: &mut ArtMesh, s0: f32, s1: f32| {
        track(m, l, s0, s1, 0.0, 0.6, 0.9, ct);
        track(m, l, s0, s1, wid - 0.6, wid, 0.9, ct);
    };
    match ctx.settings.text("kind") {
        "dozer" => {
            both(m, 0.0, len - 1.0);
            l.cuboid(m, STEEL_DARK, 0.28, 0.55, 0.35, len - 1.3, wid - 0.55, 0.85);
            // fenders over the tracks, the platform under the cab, the engine hood in front of it
            for (t0, t1) in [(-0.04, 0.72), (wid - 0.72, wid + 0.04)] {
                l.cuboid(m, PUMP, 0.15, t0, 0.96, len - 1.25, t1, 1.02);
            }
            chamfer(m, l, PUMP, (0.3, 0.6, 0.8), (2.36, wid - 0.6, 1.72), 0.06);
            chamfer(m, l, PUMP, (2.3, 0.78, 0.8), (len - 1.15, wid - 0.78, 1.74), 0.12);
            grille_s(m, l, len - 1.15, 1.0, (0.95, wid - 0.95), (0.95, 1.58), 6);
            lamps_s(m, l, LAMP, len - 1.15, 1.0, &[0.87, wid - 0.87], 0.14, (1.3, 1.5));
            for (t, sg) in [(0.78, -1.0), (wid - 0.78, 1.0)] {
                grille_t(m, l, t, sg, (2.6, len - 1.5), (1.08, 1.56), 5);
            }
            exhaust(m, l, len - 1.75, ct + 0.45, 1.74, h - 0.15);
            m.prism(STEEL_DARK, l.p(len - 1.75, ct - 0.45, 1.72), l.p(len - 1.75, ct - 0.45, 2.08), 0.11, 8);
            // the fuel tank across the tail
            l.cuboid(m, STEEL_DARK, 0.04, 0.7, 0.9, 0.42, wid - 0.7, 1.62);
            tail(m, l, 0.04, (0.7, wid - 0.7), 1.0);
            let c = Cab {
                s: (0.5, 2.3),
                t: (0.62, wid - 0.62),
                z0: 1.7,
                sill: 2.25,
                top: h,
                rake: 0.18,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: true,
            };
            cab(m, l, PUMP, &c);
            // the blade: its mould board, a cutting edge, a top rail, ribs on its back; push arms outside the tracks,
            // a lift ram each side of the hood
            l.cuboid(m, STEEL, len - 0.3, -0.1, 0.12, len - 0.12, wid + 0.1, 1.46);
            l.cuboid(m, STEEL_DARK, len - 0.16, -0.11, 0.05, len - 0.02, wid + 0.11, 0.3);
            l.cuboid(m, PUMP, len - 0.36, -0.11, 1.4, len - 0.08, wid + 0.11, 1.52);
            for k in 0..4 {
                let t = 0.2 + (wid - 0.4) * k as f32 / 3.0;
                l.cuboid(m, PUMP, len - 0.44, t - 0.05, 0.3, len - 0.295, t + 0.05, 1.3);
            }
            for t in [-0.09, wid + 0.09] {
                l.bar(m, PUMP, (len - 2.6, t, 0.62), (len - 0.36, t, 0.5), 0.2);
                pin(m, l, len - 2.6, 0.62, (t - 0.14, t + 0.14), 0.13);
            }
            for t in [0.68, wid - 0.68] {
                ram(m, l, (len - 1.6, t, 1.6), (len - 0.4, t, 1.1), 0.12);
            }
        }
        "excavator" => {
            let house = len * 0.5;
            both(m, 0.2, house);
            l.cuboid(m, STEEL_DARK, 0.9, 0.5, 0.35, house - 0.7, wid - 0.5, 0.82);
            m.prism(STEEL_DARK, l.p(house * 0.5 + 0.1, ct, 0.8), l.p(house * 0.5 + 0.1, ct, 1.03), 0.8, 12);
            // the house: its deck, the engine cover at the back, the counterweight across the tail, a tank box on
            // the right with a handrail
            l.cuboid(m, STEEL_DARK, 0.02, 0.2, 1.0, house + 0.4, wid - 0.2, 1.12);
            chamfer(m, l, PUMP, (0.3, 0.22, 1.1), (house * 0.45, wid - 0.22, 1.95), 0.1);
            l.cuboid(m, STEEL_DARK, -0.03, 0.3, 1.05, 0.32, wid - 0.3, 1.8);
            tail(m, l, -0.03, (0.3, wid - 0.3), 1.2);
            for (t, sg) in [(0.22, -1.0), (wid - 0.22, 1.0)] {
                grille_t(m, l, t, sg, (0.55, house * 0.45 - 0.2), (1.3, 1.8), 5);
            }
            exhaust(m, l, 0.8, wid - 0.7, 1.95, 2.75);
            chamfer(m, l, PUMP, (house * 0.45 + 0.05, 2.25, 1.1), (house + 0.36, wid - 0.22, 1.72), 0.06);
            crate::harbour::props::railing(
                m,
                l,
                GALV,
                (house * 0.45 + 0.15, wid - 0.28),
                (house + 0.3, wid - 0.28),
                1.71,
                0.5,
            );
            let c = Cab {
                s: (house * 0.45, house + 0.3),
                t: (0.25, 1.4),
                z0: 1.1,
                sill: 1.95,
                top: h,
                rake: 0.22,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: true,
            };
            cab(m, l, PUMP, &c);
            // the boom up from the house, the stick down to the bucket with its teeth
            let bt = ct + 0.45;
            let (foot, knee, tip) = ((house * 0.9, 1.5), (len * 0.72, h - 0.2), (len - 0.75, 1.15));
            l.cuboid(m, PUMP, foot.0 - 0.35, bt - 0.3, 1.1, foot.0 + 0.3, bt + 0.3, 1.5);
            boom(m, l, (PUMP, PUMP), bt, foot, knee, tip, (0.42, 0.3));
            raked(m, l, STEEL_DARK, (len - 1.2, bt - 0.45, 0.3), (len - 0.3, bt + 0.45, 1.05), 0.0, 0.3);
            for k in 0..4 {
                let t = bt - 0.36 + 0.72 * k as f32 / 3.0;
                l.cuboid(m, STEEL, len - 0.32, t - 0.05, 0.28, len - 0.16, t + 0.05, 0.4);
            }
        }
        "mobile_crane" => {
            // the carrier: its frame, the deck, four axles under fenders, a bumper with its lamps
            l.cuboid(m, STEEL_DARK, 0.2, 0.5, 0.55, len - 0.3, wid - 0.5, 0.95);
            chamfer(m, l, PUMP, (0.0, 0.15, 0.9), (len - 2.2, wid - 0.15, 1.5), 0.08);
            for s in [1.3, 2.7, len - 3.6, len - 1.2] {
                crate::harbour::props::axle(m, l, s, 0.58, 0.36);
                for (t0, t1) in [(-0.03, 0.46), (wid - 0.46, wid + 0.03)] {
                    l.cuboid(m, STEEL_DARK, s - 0.72, t0, 1.2, s + 0.72, t1, 1.26);
                }
            }
            l.cuboid(m, STEEL_DARK, len - 0.1, 0.1, 0.45, len + 0.06, wid - 0.1, 0.8);
            hazard_s(m, l, len + 0.06, 1.0, (0.6, wid - 0.6), (0.52, 0.74), 6);
            lamps_s(m, l, LAMP, len + 0.06, 1.0, &[0.32, wid - 0.32], 0.3, (0.54, 0.72));
            tail(m, l, 0.0, (0.15, wid - 0.15), 0.98);
            let c = Cab {
                s: (len - 2.2, len - 0.02),
                t: (0.12, wid - 0.12),
                z0: 0.8,
                sill: 1.65,
                top: 2.5,
                rake: 0.3,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: false,
            };
            cab(m, l, PUMP, &c);
            grille_s(m, l, len - 0.02, 1.0, (ct - 0.6, ct + 0.6), (0.95, 1.4), 4);
            // the turntable: the slew ring, the machinery house, the counterweight across its back, the
            // operator's cab beside the jib
            m.prism(STEEL_DARK, l.p(3.0, ct, 1.45), l.p(3.0, ct, 1.95), 0.95, 12);
            chamfer(m, l, PUMP, (2.1, ct - 0.3, 1.9), (4.2, ct + 0.9, 2.5), 0.08);
            grille_t(m, l, ct + 0.9, 1.0, (2.4, 3.6), (2.02, 2.36), 6);
            exhaust(m, l, 2.5, ct + 0.6, 2.5, 3.1);
            l.cuboid(m, STEEL_DARK, 1.5, ct - 1.2, 1.9, 2.1, ct + 1.2, 2.7);
            hazard_s(m, l, 1.5, -1.0, (ct - 1.1, ct + 1.1), (2.05, 2.3), 8);
            let c = Cab {
                s: (3.2, 4.6),
                t: (ct - 1.25, ct - 0.35),
                z0: 1.9,
                sill: 2.35,
                top: 3.2,
                rake: 0.25,
                pitch: 3.0,
                door: true,
                gear: false,
                beacon: true,
            };
            cab(m, l, PUMP, &c);
            // the jib in three sections, raised by `jib_deg`; its ram; the hook block on its fall
            let ang = ctx.settings.num("jib_deg").clamp(0.0, 75.0).to_radians();
            let reach = (len - 3.4).max(6.0);
            let (jt, foot) = (ct + 0.3, (2.0, 2.85));
            let at = |u: f32| (foot.0 + reach * u * ang.cos(), jt, foot.1 + reach * u * ang.sin());
            l.cuboid(m, PUMP, 1.75, jt - 0.34, 2.45, 2.3, jt + 0.34, 2.9);
            pin(m, l, foot.0, foot.1, (jt - 0.4, jt + 0.4), 0.16);
            l.bar(m, PUMP, at(0.0), at(0.46), 0.55);
            l.bar(m, STEEL, at(0.44), at(0.76), 0.44);
            l.bar(m, PUMP, at(0.74), at(1.0), 0.34);
            let tip = at(1.0);
            pin(m, l, tip.0, tip.2, (jt - 0.24, jt + 0.24), 0.22);
            let on = at(0.36);
            ram(m, l, (3.7, jt, 2.3), (on.0, jt, on.2 - 0.2), 0.2);
            l.bar(m, WIRE, (tip.0 + 0.1, jt, tip.2), (tip.0 + 0.1, jt, tip.2 - 1.6), 0.05);
            chamfer(
                m,
                l,
                BOOM_RED,
                (tip.0 - 0.08, jt - 0.16, tip.2 - 2.0),
                (tip.0 + 0.28, jt + 0.16, tip.2 - 1.58),
                0.06,
            );
            l.bar(m, STEEL_DARK, (tip.0 + 0.1, jt, tip.2 - 2.0), (tip.0 + 0.1, jt, tip.2 - 2.25), 0.07);
            // outriggers out to their pads
            for s in [2.0, len - 2.7] {
                l.bar(m, STEEL_DARK, (s, -0.6, 0.75), (s, wid + 0.6, 0.75), 0.22);
                for t in [-0.6, wid + 0.6] {
                    l.cuboid(m, STEEL_DARK, s - 0.3, t - 0.3, 0.0, s + 0.3, t + 0.3, 0.1);
                    l.bar(m, STEEL, (s, t, 0.08), (s, t, 0.7), 0.12);
                    l.cuboid(m, PUMP, s - 0.16, t - 0.16, 0.62, s + 0.16, t + 0.16, 0.9);
                }
            }
        }
        "roller" => {
            // the drum in its yoke, a scraper bar over it
            l.drum(m, STEEL, len - 1.1, 0.8, 0.14, wid - 0.14, 0.8, 14);
            for (t0, t1, face, sg) in [(0.0, 0.1, 0.0, -1.0), (wid - 0.1, wid, wid, 1.0)] {
                l.cuboid(m, PUMP, len - 2.25, t0, 0.62, len - 0.85, t1, 1.0);
                let (a, b) = (face - sg * 0.004, face + sg * 0.03);
                l.drum(m, STEEL_DARK, len - 1.1, 0.8, a.min(b), a.max(b), 0.16, 8);
            }
            l.cuboid(m, STEEL_DARK, len - 1.24, 0.1, 1.62, len - 0.96, wid - 0.1, 1.68);
            for t in [0.05, wid - 0.05] {
                l.bar(m, STEEL_DARK, (len - 1.1, t, 1.0), (len - 1.1, t, 1.65), 0.06);
            }
            // the back wheels under fenders, the body with its engine at the back, the hitch between
            tyre(m, l, 1.1, 0.7, -0.02, 0.5, ct);
            tyre(m, l, 1.1, 0.7, wid - 0.5, wid + 0.02, ct);
            for (t0, t1) in [(-0.04, 0.54), (wid - 0.54, wid + 0.04)] {
                l.cuboid(m, STEEL_DARK, 0.3, t0, 1.44, 1.9, t1, 1.5);
            }
            chamfer(m, l, PUMP, (0.15, 0.32, 0.55), (len - 2.1, wid - 0.32, 1.8), 0.1);
            l.cuboid(m, STEEL_DARK, len - 2.3, ct - 0.25, 0.6, len - 1.9, ct + 0.25, 1.1);
            l.cuboid(m, STEEL_DARK, 0.0, 0.2, 0.5, 0.16, wid - 0.2, 0.86);
            hazard_s(m, l, 0.0, -1.0, (0.5, wid - 0.5), (0.56, 0.78), 6);
            lamps_s(m, l, Paint::TailRed, 0.0, -1.0, &[0.34, wid - 0.34], 0.2, (0.6, 0.76));
            grille_s(m, l, 0.15, -1.0, (0.5, wid - 0.5), (1.0, 1.62), 6);
            for (t, sg) in [(0.32, -1.0), (wid - 0.32, 1.0)] {
                grille_t(m, l, t, sg, (0.35, 1.2), (1.1, 1.6), 5);
            }
            exhaust(m, l, 0.5, wid - 0.6, 1.8, h - 0.25);
            // the seat, the console and its wheel under an open canopy on four posts; a beacon, two work lamps
            l.cuboid(m, STEEL_DARK, len - 2.75, ct - 0.3, 1.79, len - 2.4, ct + 0.3, 2.35);
            let hub = l.p(len - 2.85, ct, 2.38);
            m.prism(Paint::Rubber, hub, hub + bevy::math::Vec3::Z * 0.035, 0.19, 12);
            l.cuboid(m, Paint::Rubber, 1.3, ct - 0.27, 1.79, 1.8, ct + 0.27, 1.92);
            l.cuboid(m, Paint::Rubber, 1.22, ct - 0.27, 1.9, 1.34, ct + 0.27, 2.4);
            for (s, t) in [(0.5, 0.4), (0.5, wid - 0.4), (len - 2.4, 0.4), (len - 2.4, wid - 0.4)] {
                l.bar(m, STEEL_DARK, (s, t, 1.75), (s, t, h - 0.1), 0.07);
            }
            chamfer(m, l, PUMP, (0.3, 0.25, h - 0.14), (len - 2.2, wid - 0.25, h), 0.05);
            lamps_s(m, l, LAMP, len - 2.2, 1.0, &[0.5, wid - 0.5], 0.2, (h - 0.12, h - 0.03));
            beacon(m, l.p(0.6, ct, h - 0.005));
        }
        _ => {
            // a forestry harvester: tracks, the engine house at the back, a cab, a crane with a felling head
            let body = len * 0.6;
            both(m, 0.0, body);
            l.cuboid(m, STEEL_DARK, 0.3, 0.55, 0.35, body - 0.3, wid - 0.55, 0.88);
            for (t0, t1) in [(-0.04, 0.72), (wid - 0.72, wid + 0.04)] {
                l.cuboid(m, CRATE_GREEN, 0.1, t0, 0.96, body - 0.1, t1, 1.02);
            }
            chamfer(m, l, CRATE_GREEN, (0.1, 0.45, 0.85), (body * 0.45 + 0.05, wid - 0.45, 1.72), 0.1);
            l.cuboid(m, CRATE_GREEN, body * 0.45, 0.45, 0.85, body, wid - 0.45, 1.3);
            grille_s(m, l, 0.1, -1.0, (0.7, wid - 0.7), (1.3, 1.62), 4);
            tail(m, l, 0.1, (0.45, wid - 0.45), 0.92);
            for (t, sg) in [(0.45, -1.0), (wid - 0.45, 1.0)] {
                grille_t(m, l, t, sg, (0.5, body * 0.45 - 0.3), (1.1, 1.56), 5);
            }
            exhaust(m, l, 0.7, wid - 0.85, 1.72, 2.6);
            let c = Cab {
                s: (body * 0.45, body * 0.9),
                t: (0.6, wid - 0.6),
                z0: 1.28,
                sill: 2.1,
                top: h,
                rake: 0.25,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: true,
            };
            cab(m, l, CRATE_GREEN, &c);
            // a guard of bars before the screen
            for k in 0..3 {
                let t = 0.9 + (wid - 1.8) * k as f32 / 2.0;
                l.bar(m, STEEL_DARK, (body * 0.9 + 0.04, t, 2.1), (body * 0.9 - 0.2, t, h - 0.28), 0.035);
            }
            m.prism(STEEL_DARK, l.p(body - 0.3, ct, 1.22), l.p(body - 0.3, ct, 1.75), 0.34, 10);
            let (foot, knee, tip) = ((body - 0.3, 1.75), (len * 0.8, h - 0.2), (len - 0.62, 1.62));
            boom(m, l, (CRATE_GREEN, STEEL_DARK), ct, foot, knee, tip, (0.3, 0.22));
            for t in [ct - 0.2, ct + 0.2] {
                l.bar(m, Paint::Rubber, (knee.0 + 0.2, t, knee.1 - 0.2), (len - 0.7, t, 1.5), 0.035);
            }
            // the head: its frame, two feed rollers, the saw box, a pair of knives
            chamfer(m, l, PUMP, (len - 0.95, ct - 0.4, 0.6), (len - 0.3, ct + 0.4, 1.5), 0.08);
            for z in [0.78, 1.28] {
                l.drum(m, STEEL_DARK, len - 0.62, z, ct - 0.47, ct + 0.47, 0.19, 8);
            }
            l.cuboid(m, BOOM_RED, len - 0.9, ct - 0.52, 0.52, len - 0.36, ct - 0.4 + 0.004, 0.74);
            for (t, sg) in [(ct - 0.42, -1.0), (ct + 0.42, 1.0)] {
                l.bar(m, STEEL, (len - 0.34, t, 1.42), (len - 0.02, t + sg * 0.1, 1.2), 0.06);
            }
            if ctx.settings.flag("trunk_in_head") {
                m.frustum(BARK, l.p(len - 0.2, ct - 3.2, 1.0), l.p(len - 0.2, ct + 3.2, 1.05), 0.24, 0.16, 8);
            }
        }
    }
}

// ---- topped tree (KR-060)

fn tree_snag(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let s = SNAG_AT;
    m.frustum(BARK, l.p(s, ct, -0.2), l.p(s, ct, h), SNAG_R, SNAG_R * 0.62, 8);
    // the splintered end, a few dead stubs
    for i in 0..6u32 {
        let a = TAU * i as f32 / 6.0 + 0.3;
        let r = SNAG_R * 0.4;
        let up = 0.3 + 0.7 * rnd(i, 1, ctx.seed);
        let foot = l.p(s + a.cos() * r, ct + a.sin() * r, h - 0.2);
        m.frustum(WOOD_PALE, foot, l.p(s + a.cos() * r * 1.5, ct + a.sin() * r * 1.5, h + up), 0.08, 0.012, 4);
    }
    for i in 0..4u32 {
        let a = TAU * rnd(i, 2, ctx.seed);
        let z = h * (0.35 + 0.5 * rnd(i, 3, ctx.seed));
        let reach = 0.5 + 0.6 * rnd(i, 4, ctx.seed);
        l.bar(m, BARK_DARK, (s, ct, z), (s + a.cos() * reach, ct + a.sin() * reach, z + 0.2), 0.08);
    }
    if ctx.settings.flag("top") && len > 3.5 {
        // the top where it fell beside the stump: its stem along +s, its crown in cones along it
        let (a, b) = (Vec3::new(s + 1.2, ct + 0.3, 0.32), Vec3::new(len - 0.2, ct - 0.2, 0.22));
        m.frustum(BARK, l.p(a.x, a.y, a.z), l.p(b.x, b.y, b.z), 0.26, 0.05, 7);
        let cones = 5;
        for k in 0..cones {
            let (u0, u1) = (0.2 + 0.16 * k as f32, 0.2 + 0.16 * k as f32 + 0.3);
            let (p, q) = (a.lerp(b, u0), a.lerp(b, u1.min(1.0)));
            let paint = [PINE, PINE_DARK, PINE_PALE][k % 3];
            let r = (wid * 0.42).min(1.3) * (1.0 - 0.14 * k as f32);
            m.frustum(paint, l.p(p.x, p.y, p.z + r * 0.45), l.p(q.x, q.y, q.z + 0.1), r, 0.03, 7);
        }
    }
}

// ---- log piles (KR-061)

fn log_pile(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    match ctx.settings.text("kind") {
        "slash" => {
            // a long low row of lopped branches
            let n = (len * wid * 3.0).clamp(12.0, 70.0) as u32;
            for i in 0..n {
                let r = |salt: u32| rnd(i, salt, ctx.seed);
                let c = Vec3::new(0.3 + (len - 0.6) * r(1), wid * (0.2 + 0.6 * r(2)), h * (0.1 + 0.55 * r(3)));
                let (a, reach) = (TAU * r(4), 0.5 + 0.9 * r(5));
                let d = Vec3::new(a.cos() * reach, a.sin() * reach * 0.6, (r(6) - 0.5) * 0.3);
                let (p, q) = (c - d, c + d);
                if i % 3 == 0 {
                    let paint = if i % 2 == 0 { PINE_DARK } else { PINE };
                    m.frustum(paint, l.p(p.x, p.y, p.z.max(0.15)), l.p(q.x, q.y, q.z.max(0.1)), 0.34, 0.03, 6);
                } else {
                    l.bar(m, BARK_DARK, (p.x, p.y, p.z.max(0.04)), (q.x, q.y, q.z.max(0.04)), 0.06);
                }
            }
        }
        "cribbing" => {
            // squared timbers in crossed layers
            let layers = (h / CRIB).floor().max(1.0) as u32;
            for k in 0..layers {
                let (z0, z1) = (k as f32 * CRIB, (k + 1) as f32 * CRIB - 0.006);
                let paint = if k % 2 == 0 { WOOD } else { WOOD_PALE };
                if k % 2 == 0 {
                    let n = ((wid - CRIB) / 0.7).floor().max(1.0) as u32;
                    for i in 0..=n {
                        let t = (wid - CRIB) * i as f32 / n as f32;
                        l.cuboid(m, paint, 0.0, t, z0, len, t + CRIB, z1);
                    }
                } else {
                    let n = ((len - CRIB - 0.3) / 1.1).floor().max(1.0) as u32;
                    for i in 0..=n {
                        let s = 0.15 + (len - CRIB - 0.3) * i as f32 / n as f32;
                        l.cuboid(m, paint, s, 0.02, z0, s + CRIB, wid - 0.02, z1);
                    }
                }
            }
        }
        _ => {
            // logs stacked in rows, each row one fewer
            let (rr, n0, rows) = log_rows(ctx.size);
            for row in 0..rows {
                let n = n0 - row;
                let start = wid / 2.0 - (n as f32 - 1.0) * rr;
                for i in 0..n {
                    let k = row * 31 + i;
                    let (j0, j1) = (0.4 * rnd(k, 1, ctx.seed), 0.4 * rnd(k, 2, ctx.seed));
                    let (t, z) = (start + i as f32 * 2.0 * rr, rr * 0.95 + row as f32 * rr * 1.75);
                    let paint = if k % 3 == 0 { BARK_DARK } else { BARK };
                    let r = rr * (0.86 + 0.14 * rnd(k, 3, ctx.seed));
                    m.prism(paint, l.p(j0, t, z), l.p(len - j1, t, z), r, 7);
                }
            }
        }
    }
}

// ---- deer fence (KR-063)

fn fence_deer(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let n = (len / DEER_BAY).ceil().max(1.0) as u32;
    for k in 0..=n {
        let s = (len * k as f32 / n as f32).clamp(DEER_POST, len - DEER_POST);
        m.prism(WOOD_DARK, l.p(s, ct, -0.2), l.p(s, ct, h), DEER_POST, 6);
    }
    wire_mesh(m, [l.p(0.0, ct, 0.05), l.p(len, ct, 0.05), l.p(len, ct, h - 0.12), l.p(0.0, ct, h - 0.12)]);
    l.bar(m, GALV, (0.0, ct, h - 0.06), (len, ct, h - 0.06), 0.03);
    if ctx.settings.flag("stile") {
        // a ladder stile over the fence at its middle: a ladder up each side to a board on top
        let sm = len / 2.0;
        for side in [-1.0f32, 1.0] {
            let foot = ct + side * STILE_OUT;
            for ds in [-0.3, 0.3] {
                l.bar(m, WOOD, (sm + ds, foot, 0.0), (sm + ds, ct + side * 0.12, h + 0.08), 0.07);
            }
            for r in 1..=5 {
                let u = r as f32 / 6.0;
                let (t, z) = (foot + (ct + side * 0.12 - foot) * u, (h + 0.08) * u);
                l.bar(m, WOOD_PALE, (sm - 0.3, t, z), (sm + 0.3, t, z), 0.06);
            }
        }
        l.cuboid(m, WOOD_PALE, sm - STILE_HALF, ct - 0.2, h + 0.06, sm + STILE_HALF, ct + 0.2, h + 0.11);
    }
}

// ---- a canopy caught in the trees (KR-064)

fn chute_canopy(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let gores = 10u32;
    let top = l.p(cs + (rnd(0, 1, ctx.seed) - 0.5), ct + (rnd(0, 2, ctx.seed) - 0.5), h);
    let rim = |k: u32| {
        let k = k % gores;
        let a = TAU * k as f32 / gores as f32;
        let reach = 0.58 + 0.42 * rnd(k, 3, ctx.seed);
        l.p(cs + a.cos() * len / 2.0 * reach, ct + a.sin() * wid / 2.0 * reach, h * (0.02 + 0.6 * rnd(k, 4, ctx.seed)))
    };
    let under = Vec3::Z * -0.025;
    for k in 0..gores {
        // each gore sags between the crowns that hold its two ends
        let (a, b) = (rim(k), rim(k + 1));
        let mid = (a + b) / 2.0 - Vec3::Z * (0.3 + 0.7 * rnd(k, 5, ctx.seed));
        // one gore is torn out
        if k == 3 {
            continue;
        }
        let paint = if k % 2 == 0 { SOCK_ORANGE } else { SOCK_WHITE };
        m.poly(paint, &[top, a, mid], Vec3::Z);
        m.poly(paint, &[top, mid, b], Vec3::Z);
        // seen from under
        m.poly(paint, &[top + under, a + under, mid + under], -Vec3::Z);
        m.poly(paint, &[top + under, mid + under, b + under], -Vec3::Z);
        // a line hanging from the rim, well below the crowns
        let sway = Vec3::new(rnd(k, 6, ctx.seed) - 0.5, rnd(k, 7, ctx.seed) - 0.5, 0.0) * 1.2;
        m.bar(ROPE, a, a - Vec3::Z * (2.5 + 3.0 * rnd(k, 8, ctx.seed)) + sway, 0.045);
    }
    // the lines gathered to the harness: four risers down from the crown's middle to a pack swinging under it
    let pack = l.p(cs + 0.6, ct - 0.4, -2.6);
    for k in [0, 2, 5, 7] {
        m.bar(ROPE, rim(k).lerp(top, 0.35) - Vec3::Z * 0.4, pack + Vec3::Z * 0.5, 0.04);
    }
    m.bar(SOCK_ORANGE, pack + Vec3::Z * 0.5, pack + Vec3::Z * 0.1, 0.12);
    m.bar(TARP_DARK, pack + Vec3::Z * 0.12, pack - Vec3::Z * 0.45, 0.42);
    m.bar(ROPE, pack - Vec3::Z * 0.45, pack - Vec3::Z * 1.3 + Vec3::X * 0.2, 0.04);
}

// ---- a row of hives (KR-065)

fn hive_row(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let count = ctx.settings.int("count").clamp(1, 12) as u32;
    let tipped = ctx.settings.flag("tipped");
    // the stand: two rails on short legs
    for t in [0.08, wid - 0.08] {
        l.bar(m, WOOD_DARK, (0.0, t, HIVE_STAND - 0.05), (len, t, HIVE_STAND - 0.05), 0.08);
        for s in [0.15, len - 0.15] {
            l.cuboid(m, WOOD_DARK, s - 0.04, t - 0.035, 0.0, s + 0.04, t + 0.035, HIVE_STAND - 0.07);
        }
    }
    let pitch = len / count as f32;
    let half = (pitch * 0.5 - 0.06).min(0.25);
    let body = (h - HIVE_STAND - 0.06).max(0.3);
    for i in 0..count {
        let s = (i as f32 + 0.5) * pitch;
        let paint = [SOCK_WHITE, PUMP, TARP, CRATE_GREEN][(rnd(i, 1, ctx.seed) * 4.0) as usize % 4];
        if tipped && rnd(i, 2, ctx.seed) < 0.45 {
            // knocked off the stand: the boxes on their side on the ground past -t, the lid beside them
            let t1 = -0.3 - 0.4 * rnd(i, 3, ctx.seed);
            let lift = 0.004 * i as f32;
            l.cuboid(m, paint, s - half, t1 - body, lift, s + half, t1, lift + 0.44);
            l.cuboid(m, GALV, s - half - 0.04, t1 - body - 0.75, lift, s + half + 0.04, t1 - body - 0.2, lift + 0.05);
            continue;
        }
        let (z0, mid) = (HIVE_STAND, HIVE_STAND + body * 0.52);
        l.cuboid(m, paint, s - half, 0.05, z0, s + half, wid - 0.05, mid);
        l.cuboid(m, paint, s - half + 0.012, 0.062, mid - 0.01, s + half - 0.012, wid - 0.062, z0 + body);
        l.cuboid(m, GALV, s - half - 0.03, 0.02, z0 + body - 0.01, s + half + 0.03, wid - 0.02, z0 + body + 0.05);
        l.cuboid(m, TENT_DOOR, s - half * 0.6, 0.038, z0 + 0.02, s + half * 0.6, 0.06, z0 + 0.05);
        // a landing board under the entrance, a hand cleat on each box, a stone on some lids
        l.cuboid(m, WOOD_PALE, s - half * 0.8, -0.03, z0 - 0.012, s + half * 0.8, 0.055, z0 + 0.012);
        for z in [z0 + body * 0.3, z0 + body * 0.76] {
            l.cuboid(m, WOOD_DARK, s - 0.09, 0.03, z, s + 0.09, 0.055 + 0.012 * (z > mid) as u32 as f32, z + 0.035);
        }
        if rnd(i, 5, ctx.seed) < 0.5 {
            let (a, b) = (s - 0.1 + 0.1 * rnd(i, 6, ctx.seed), 0.2 + 0.15 * rnd(i, 7, ctx.seed));
            l.cuboid(m, GRAVEL_DARK, a, b, z0 + body + 0.045, a + 0.16, b + 0.11, z0 + body + 0.11);
        }
    }
}

// ---- culvert (KR-031)

fn culvert(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let r = culvert_r(ctx);
    let cs = len / 2.0;
    let across = l.p(0.0, 1.0, 0.0) - l.p(0.0, 0.0, 0.0);
    // a headwall at each end of the pipe: a pier each side of the opening and a lintel over it
    for (t0, t1, face, n) in [(0.0, CULV_WALL, 0.0, -1.0f32), (wid - CULV_WALL, wid, wid, 1.0)] {
        l.cuboid(m, CONCRETE, 0.0, t0, 0.0, cs - r, t1, h);
        l.cuboid(m, CONCRETE, cs + r, t0, 0.0, len, t1, h);
        l.cuboid(m, GRAVEL_DARK, cs - r - 0.03, t0 + 0.004, 2.0 * r, cs + r + 0.03, t1 - 0.004, h - 0.004);
        // the square opening's four corners, filled down to the round pipe
        let k = r * 0.414;
        for (ds, dz) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = l.p(cs + ds * r, face, 2.0 * r * dz);
            let up = l.p(cs + ds * r, face, r + (dz * 2.0 - 1.0) * k);
            let along = l.p(cs + ds * k, face, 2.0 * r * dz);
            m.poly(CONCRETE, &[corner, up, along], across * n);
        }
    }
    // a coping on each headwall, formwork seams down its outer face, a collar round each mouth of the pipe
    for (t0, t1, face, sg) in [(0.0, CULV_WALL, 0.0, -1.0f32), (wid - CULV_WALL, wid, wid, 1.0)] {
        l.cuboid(m, GRAVEL_DARK, -0.06, t0 - 0.06, h - 0.14, len + 0.06, t1 + 0.06, h + 0.03);
        let n = (len / 2.0).round().max(2.0) as u32;
        for k in 1..n {
            let s = len * k as f32 / n as f32;
            if (s - cs).abs() > r + 0.15 {
                plate_t(m, l, GRAVEL_DARK, face, sg, (s - 0.012, s + 0.012), (0.04, h - 0.16), 0.005);
            }
        }
        let rim = |i: u32, rad: f32, out: f32| {
            let a = TAU * (i as f32 + 0.5) / 8.0;
            l.p(cs + a.cos() * rad, face + sg * out, r + 0.02 + a.sin() * rad)
        };
        let (inn, outer) = ((r - 0.012) / (TAU / 16.0).cos(), (r + 0.16) / (TAU / 16.0).cos());
        for i in 0..8 {
            let (near, far) = if sg < 0.0 { (0.05, -0.012) } else { (-0.012, 0.05) };
            m.hexa(
                STEEL_DARK,
                [
                    rim(i, inn, near),
                    rim(i + 1, inn, near),
                    rim(i + 1, inn, far),
                    rim(i, inn, far),
                    rim(i, outer, near),
                    rim(i + 1, outer, near),
                    rim(i + 1, outer, far),
                    rim(i, outer, far),
                ],
            );
        }
    }
    // the pipe: eight plates round, from wall to wall
    let (ta, tb) = (CULV_WALL - 0.03, wid - CULV_WALL + 0.03);
    let big = (r - 0.012) / (TAU / 16.0).cos();
    let at = |i: u32, rad: f32, t: f32| {
        let a = TAU * (i as f32 + 0.5) / 8.0;
        l.p(cs + a.cos() * rad, t, r + 0.02 + a.sin() * rad)
    };
    for i in 0..8 {
        let paint = if i % 2 == 0 { GALV } else { STEEL };
        let (inn, outer) = (big, big * 1.07);
        m.hexa(
            paint,
            [
                at(i, inn, ta),
                at(i + 1, inn, ta),
                at(i + 1, inn, tb),
                at(i, inn, tb),
                at(i, outer, ta),
                at(i + 1, outer, ta),
                at(i + 1, outer, tb),
                at(i, outer, tb),
            ],
        );
    }
}
