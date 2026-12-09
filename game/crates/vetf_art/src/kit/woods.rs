//! Pieces for HULLFALL's rebuild and its neighbours from `design/maps/KIT_REQUESTS.md`: a ropeway tower (KR-014),
//! site plant (KR-017), a topped tree (KR-060), log piles (KR-061), a deer fence (KR-063), a canopy caught in the
//! trees (KR-064), a row of hives (KR-065), a culvert (KR-031). Schemas: `assets/data/kit/woods.ron`. A vehicle's
//! front is at +s.

use super::paints::*;
use super::site::wire_mesh;
use super::trucks::{axle, cabin};
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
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
    if ctx.settings.text("end") == "anchor" {
        // an anchor: the rope comes down to a concrete block
        l.cuboid(m, CONCRETE, 0.2, ct - 0.7, 0.0, 1.5, ct + 0.7, 0.9);
        l.bar(m, WIRE, (cs + 0.1, ct, h - 0.52), (0.9, ct, 0.85), 0.06);
    } else if ctx.settings.flag("winch") {
        // a head: the winch hut behind the legs, its drum in front of it, the rope up to the sheave
        let (s0, s1) = ROPE_HUT;
        l.cuboid(m, hut, s0, ct - ROPE_HUT_HALF, 0.0, s1, ct + ROPE_HUT_HALF, 2.0);
        l.cuboid(m, STEEL_DARK, s0 - 0.12, ct - ROPE_HUT_HALF - 0.12, 1.97, s1 + 0.25, ct + ROPE_HUT_HALF + 0.12, 2.14);
        l.cuboid(m, STEEL_DARK, s1 - 0.02, ct - 0.4, 0.05, s1 + 0.015, ct + 0.4, 1.8);
        l.cuboid(m, STEEL_DARK, s1 + 0.2, ct - 0.6, 0.0, s1 + 0.95, ct + 0.6, 0.2);
        l.drum(m, STEEL, s1 + 0.55, 0.62, ct - 0.5, ct + 0.5, 0.42, 10);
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

/// A pair of crawler tracks from `s0` to `s1`.
fn tracks(m: &mut ArtMesh, l: &Local, s0: f32, s1: f32, wid: f32) {
    for t0 in [0.0, wid - 0.6] {
        l.cuboid(m, TYRE, s0 + 0.45, t0, 0.02, s1 - 0.45, t0 + 0.6, 0.9);
        for s in [s0 + 0.45, s1 - 0.45] {
            l.drum(m, TYRE, s, 0.46, t0 + 0.004, t0 + 0.596, 0.42, 10);
        }
        l.cuboid(m, STEEL_DARK, s0 + 0.6, t0 - 0.006, 0.3, s1 - 0.6, t0 + 0.606, 0.62);
    }
}

fn plant_vehicle(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    match ctx.settings.text("kind") {
        "dozer" => {
            tracks(m, l, 0.0, len - 1.0, wid);
            l.cuboid(m, PUMP, 0.3, 0.55, 0.8, len - 1.3, wid - 0.55, 1.75);
            cabin(m, l, PUMP, (0.5, 2.3), (0.62, wid - 0.62), 1.7, 2.25, h, 3.0);
            m.prism(STEEL_DARK, l.p(len - 1.9, ct + 0.5, 1.7), l.p(len - 1.9, ct + 0.5, h - 0.2), 0.07, 6);
            // the blade on its two push arms
            l.cuboid(m, STEEL, len - 0.3, -0.1, 0.1, len - 0.05, wid + 0.1, 1.5);
            for t in [0.3, wid - 0.3] {
                l.bar(m, PUMP, (len - 2.2, t, 0.75), (len - 0.28, t, 0.6), 0.18);
            }
        }
        "excavator" => {
            let house = len * 0.5;
            tracks(m, l, 0.2, house, wid);
            l.cuboid(m, STEEL_DARK, 0.9, 0.5, 0.85, house - 0.7, wid - 0.5, 1.05);
            l.cuboid(m, PUMP, 0.0, 0.2, 1.0, house + 0.4, wid - 0.2, 2.1);
            l.cuboid(m, STEEL_DARK, -0.02, 0.3, 1.1, 0.5, wid - 0.3, 1.9);
            cabin(m, l, PUMP, (house * 0.45, house + 0.3), (0.25, 1.4), 2.05, 2.5, h, 3.0);
            // the boom up from the house, the stick down to the bucket
            let (bt, knee, tip) = (ct + 0.45, (len * 0.72, h - 0.15), (len - 0.75, 1.1));
            l.bar(m, PUMP, (house * 0.9, bt, 2.0), (knee.0, bt, knee.1), 0.42);
            l.bar(m, PUMP, (knee.0, bt, knee.1), (tip.0, bt, tip.1), 0.3);
            l.cuboid(m, STEEL_DARK, len - 1.2, bt - 0.45, 0.3, len - 0.3, bt + 0.45, 1.05);
        }
        "mobile_crane" => {
            for s in [1.2, 2.6, len - 3.4, len - 2.0] {
                axle(m, l, s, 0.55, wid);
            }
            l.cuboid(m, PUMP, 0.0, 0.15, 0.6, len, wid - 0.15, 1.5);
            cabin(m, l, PUMP, (len - 1.8, len - 0.02), (0.17, wid * 0.55), 1.45, 1.9, 2.7, 3.0);
            m.prism(STEEL_DARK, l.p(3.0, ct, 1.45), l.p(3.0, ct, 1.95), 0.9, 10);
            l.cuboid(m, PUMP, 2.2, ct - 0.9, 1.9, 4.2, ct - 0.1, 2.9);
            // the jib, raised by `jib_deg`, a hook on its fall
            let ang = ctx.settings.num("jib_deg").clamp(0.0, 75.0).to_radians();
            let reach = (len - 1.0).max(8.0);
            let tip = (3.0 + reach * ang.cos(), ct + 0.35, 2.3 + reach * ang.sin());
            l.bar(m, PUMP, (2.6, ct + 0.35, 2.3), tip, 0.5);
            l.bar(m, WIRE, (tip.0 - 0.1, tip.1, tip.2), (tip.0 - 0.1, tip.1, tip.2 - 1.6), 0.05);
            l.cuboid(m, BOOM_RED, tip.0 - 0.25, tip.1 - 0.15, tip.2 - 2.0, tip.0 + 0.05, tip.1 + 0.15, tip.2 - 1.58);
            // outriggers out to their pads
            for s in [1.9, len - 2.7] {
                l.bar(m, STEEL_DARK, (s, -0.6, 0.75), (s, wid + 0.6, 0.75), 0.22);
                for t in [-0.6, wid + 0.6] {
                    l.cuboid(m, STEEL_DARK, s - 0.3, t - 0.3, 0.0, s + 0.3, t + 0.3, 0.12);
                    l.bar(m, STEEL, (s, t, 0.1), (s, t, 0.75), 0.14);
                }
            }
        }
        "roller" => {
            l.drum(m, STEEL, len - 1.1, 0.8, 0.1, wid - 0.1, 0.8, 14);
            axle(m, l, 1.1, 0.7, wid);
            l.cuboid(m, PUMP, 0.2, 0.3, 0.9, len - 2.1, wid - 0.3, 1.8);
            for t in [0.05, wid - 0.05] {
                l.bar(m, PUMP, (len - 2.2, t, 1.3), (len - 1.1, t, 0.8), 0.16);
            }
            // an open canopy over the seat
            for (s, t) in [(0.5, 0.4), (0.5, wid - 0.4), (len - 2.4, 0.4), (len - 2.4, wid - 0.4)] {
                m.prism(STEEL_DARK, l.p(s, t, 1.75), l.p(s, t, h - 0.08), 0.05, 6);
            }
            l.cuboid(m, PUMP, 0.3, 0.25, h - 0.1, len - 2.2, wid - 0.25, h);
            l.cuboid(m, STEEL_DARK, 0.9, ct - 0.3, 1.79, 1.5, ct + 0.3, 2.3);
        }
        _ => {
            // a forestry harvester: tracks, a cab, a boom with a felling head, a trunk in it or not
            let body = len * 0.6;
            tracks(m, l, 0.0, body, wid);
            l.cuboid(m, CRATE_GREEN, 0.2, 0.5, 0.8, body, wid - 0.5, 1.7);
            cabin(m, l, CRATE_GREEN, (body * 0.45, body * 0.9), (0.6, wid - 0.6), 1.65, 2.1, h, 3.0);
            let (knee, head) = ((len * 0.8, h - 0.12), (len - 0.62, 1.5));
            l.bar(m, STEEL_DARK, (body * 0.95, ct, 1.7), (knee.0, ct, knee.1), 0.3);
            l.bar(m, STEEL_DARK, (knee.0, ct, knee.1), (head.0, ct, head.1), 0.22);
            l.cuboid(m, PUMP, len - 0.95, ct - 0.4, 0.6, len - 0.3, ct + 0.4, 1.5);
            for z in [0.75, 1.3] {
                l.drum(m, STEEL_DARK, len - 0.62, z, ct - 0.46, ct + 0.46, 0.18, 8);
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
        let reach = 0.78 + 0.22 * rnd(k, 3, ctx.seed);
        l.p(cs + a.cos() * len / 2.0 * reach, ct + a.sin() * wid / 2.0 * reach, h * (0.1 + 0.55 * rnd(k, 4, ctx.seed)))
    };
    let under = Vec3::Y * -0.025;
    for k in 0..gores {
        // each gore sags between the crowns that hold its two ends
        let (a, b) = (rim(k), rim(k + 1));
        let mid = (a + b) / 2.0 - Vec3::Y * (0.25 + 0.4 * rnd(k, 5, ctx.seed));
        let paint = if k % 2 == 0 { SOCK_ORANGE } else { SOCK_WHITE };
        m.poly(paint, &[top, a, mid], Vec3::Y);
        m.poly(paint, &[top, mid, b], Vec3::Y);
        // seen from under
        m.poly(paint, &[top + under, a + under, mid + under], -Vec3::Y);
        m.poly(paint, &[top + under, mid + under, b + under], -Vec3::Y);
        if k % 2 == 0 {
            // a line hanging from the rim
            let sway = Vec3::new(rnd(k, 6, ctx.seed) - 0.5, 0.0, rnd(k, 7, ctx.seed) - 0.5) * 0.8;
            m.bar(ROPE, a, a - Vec3::Y * (1.5 + 2.5 * rnd(k, 8, ctx.seed)) + sway, 0.03);
        }
    }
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
