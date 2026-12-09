//! Road vehicles and luggage from `design/maps/KIT_REQUESTS.md`: the `truck` in its kinds with its loads (KR-007)
//! and a pile of luggage (KR-003). Schemas: `assets/data/kit/works.ron`. A vehicle's front is at +s.

use super::detail::{Cab, cab, chamfer, exhaust, grille_s, hazard_s, lamps_s, plate_s, plate_t, tyre};
use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::{luggage_m, truck_m};

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![code("truck", truck), code("luggage_pile", luggage_pile)]
}

const INSET: f32 = 0.012;

/// A 0..1 value from a piece's seed, a counter and a salt.
fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

/// A pair of wheels on one axle at `s`, each with its rim and hub.
fn axle(m: &mut ArtMesh, l: &Local, s: f32, r: f32, wid: f32) {
    tyre(m, l, s, r, -0.03, 0.27, wid / 2.0);
    tyre(m, l, s, r, wid - 0.27, wid + 0.03, wid / 2.0);
}

/// A dark wheel arch on each side of a body `t0..t1` wide, round the wheel at `s`.
fn arches(m: &mut ArtMesh, l: &Local, s: f32, t: (f32, f32), z: (f32, f32)) {
    for (t, sg) in [(t.0, -1.0), (t.1, 1.0)] {
        plate_t(m, l, STEEL_DARK, t, sg, (s - 0.68, s + 0.68), z, 0.01);
    }
}

const BODIES: [Paint; 5] = [CAB, SOCK_WHITE, TARP, PUMP, BOOM_RED];

fn truck(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use truck_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let kind = ctx.settings.text("kind");
    let body = BODIES[ctx.settings.int("colour").clamp(0, 4) as usize];
    let lay = layout(kind, ctx.size);
    let ct = wid / 2.0;
    // a bumper and two lights at the front
    let front = |m: &mut ArtMesh, z: f32| {
        l.cuboid(m, STEEL_DARK, len - 0.06, 0.06, z - 0.33, len + 0.1, wid - 0.06, z);
        l.cuboid(m, SOCK_WHITE, len + 0.094, ct - 0.26, z - 0.27, len + 0.112, ct + 0.26, z - 0.13);
        lamps_s(m, l, LAMP, len, 1.0, &[0.36, wid - 0.36], 0.3, (z + 0.1, z + 0.28));
        lamps_s(m, l, Paint::RackOrange, len, 1.0, &[0.14, wid - 0.14], 0.1, (z + 0.1, z + 0.28));
    };
    match kind {
        "bus" | "coach" => {
            let bags = ctx.settings.flag("roof_bags");
            let top = if bags { h - ROOF_BAGS } else { h };
            let sill = if kind == "coach" { COACH_SILL } else { BUS_SILL };
            let c = Cab {
                s: (0.0, len),
                t: (0.0, wid),
                z0: BUS_FLOOR,
                sill,
                top,
                rake: 0.14,
                pitch: 1.5,
                door: false,
                gear: true,
                beacon: false,
            };
            cab(m, l, body, &c);
            // the engine's grille and the lamps across the tail, the wheel arches, the destination board
            grille_s(m, l, 0.0, -1.0, (ct - 0.7, ct + 0.7), (0.5, 1.0), 5);
            lamps_s(m, l, Paint::TailRed, 0.0, -1.0, &[0.2, wid - 0.2], 0.22, (0.75, 1.1));
            lamps_s(m, l, Paint::RackOrange, 0.0, -1.0, &[0.2, wid - 0.2], 0.22, (1.14, 1.26));
            for s in [2.4, len - 2.3] {
                arches(m, l, s, (0.0, wid), (BUS_FLOOR + 0.01, 2.0 * R + 0.14));
            }
            let (sr, roof) = (len - 0.14 + 0.1, top - ROOF);
            plate_s(m, l, Paint::Hazard, sr, 1.0, (ct - 0.7, ct + 0.7), (roof + 0.03, roof + 0.16), 0.012);
            plate_s(m, l, SOCK_ORANGE, sr, 1.0, (ct - 0.5, ct + 0.3), (roof + 0.06, roof + 0.13), 0.02);
            // a second door behind the back axle on a bus
            if kind == "bus" {
                l.cuboid(m, STEEL_DARK, 3.4, -0.014, BUS_FLOOR + 0.07, 4.3, 0.05, top - ROOF - 0.05);
            }
            l.cuboid(m, CAB_TRIM, INSET, -0.008, sill - 0.3, len - INSET, wid + 0.008, sill - 0.18);
            // the door on the -t side by the front
            l.cuboid(m, STEEL_DARK, len - 2.1, -0.014, BUS_FLOOR + 0.07, len - 1.2, 0.05, top - ROOF - 0.05);
            if kind == "coach" {
                // luggage hatches along the skirt
                for k in 0..3 {
                    let s0 = 3.2 + k as f32 * 1.7;
                    l.cuboid(m, STEEL, s0, -0.011, BUS_FLOOR + 0.12, s0 + 1.4, wid + 0.011, sill - 0.42);
                }
            }
            axle(m, l, 2.4, R, wid);
            axle(m, l, len - 2.3, R, wid);
            front(m, 0.75);
            if bags {
                for side in [0.12, wid - 0.12] {
                    l.bar(m, GALV, (1.0, side, top + 0.22), (len - 1.5, side, top + 0.22), 0.04);
                    for s in [1.0, len / 2.0, len - 1.5] {
                        l.bar(m, GALV, (s, side, top - 0.02), (s, side, top + 0.22), 0.04);
                    }
                }
                let n = ((len - 3.0) / 0.95).floor().max(0.0) as u32;
                for i in 0..n {
                    let s0 = 1.2 + i as f32 * 0.95;
                    let hh = 0.2 + 0.17 * rnd(i, 4, ctx.seed);
                    let w = 0.5 + 0.4 * rnd(i, 5, ctx.seed);
                    let t0 = 0.25 + (wid - 0.5 - w).max(0.0) * rnd(i, 6, ctx.seed);
                    l.cuboid(m, LUGGAGE[i as usize % LUGGAGE.len()], s0, t0, top - 0.01, s0 + 0.8, t0 + w, top + hh);
                }
            }
            return;
        }
        "pickup" => {
            let (c0, c1) = (len * PICKUP_CAB.0, len * PICKUP_CAB.1);
            l.cuboid(m, body, 0.0, 0.0, 0.4, len, wid, 0.8);
            chamfer(m, l, body, (c1 - 0.03, 0.03, 0.75), (len - 0.004, wid - 0.03, 1.05), 0.05);
            let c = Cab {
                s: (c0, c1),
                t: (0.015, wid - 0.015),
                z0: 0.76,
                sill: PICKUP_SILL,
                top: h,
                rake: 0.25,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: false,
            };
            cab(m, l, body, &c);
            grille_s(m, l, len, 1.0, (ct - 0.45, ct + 0.45), (0.44, 0.66), 3);
            for s in [0.9, len - 0.95] {
                arches(m, l, s, (0.0, wid), (0.401, 2.0 * PICKUP_R + 0.1));
            }
            l.cuboid(m, STEEL_DARK, -0.06, 0.1, 0.32, 0.03, wid - 0.1, 0.48);
            lamps_s(m, l, Paint::TailRed, 0.0, -1.0, &[0.14, wid - 0.14], 0.16, (0.52, 0.76));
            plate_s(m, l, STEEL_DARK, 0.0, -1.0, (0.3, wid - 0.3), (0.74, 0.77), 0.008);
            // the bed's three walls
            l.cuboid(m, body, 0.015, 0.02, 0.77, c0 + 0.02, 0.09, PICKUP_SILL - 0.02);
            l.cuboid(m, body, 0.015, wid - 0.09, 0.77, c0 + 0.02, wid - 0.02, PICKUP_SILL - 0.02);
            l.cuboid(m, body, 0.02, 0.09, 0.78, 0.09, wid - 0.09, PICKUP_SILL - 0.03);
            axle(m, l, 0.9, PICKUP_R, wid);
            axle(m, l, len - 0.95, PICKUP_R, wid);
            front(m, 0.7);
        }
        _ => {
            let cab_top = h.min(CAB_TOP);
            let c = Cab {
                s: (len - CAB_L, len),
                t: (0.04, wid - 0.04),
                z0: 0.45,
                sill: SILL,
                top: cab_top,
                rake: 0.22,
                pitch: 3.0,
                door: true,
                gear: true,
                beacon: kind == "bucket",
            };
            cab(m, l, body, &c);
            let g = (ct - 0.56).clamp(0.2, 0.6);
            grille_s(m, l, len, 1.0, (ct - g, ct + g), (0.82, 1.4), 5);
            arches(m, l, len - 1.25, (0.04, wid - 0.04), (0.451, 1.14));
            exhaust(m, l, len - CAB_L - 0.075, wid - 0.35, 0.95, cab_top + 0.25);
            // an underrun bar with a hazard band and the tail lamps
            l.cuboid(m, STEEL_DARK, -0.02, 0.15, 0.42, 0.1, wid - 0.15, 0.6);
            hazard_s(m, l, -0.02, -1.0, (0.45, wid - 0.45), (0.44, 0.58), 6);
            lamps_s(m, l, Paint::TailRed, -0.02, -1.0, &[0.28, wid - 0.28], 0.2, (0.44, 0.58));
            l.cuboid(m, STEEL_DARK, 0.15, 0.5, 0.55, len - CAB_L + 0.1, wid - 0.5, 0.85);
            axle(m, l, len - 1.25, R, wid);
            front(m, 0.75);
            let be = lay.bed_end;
            if kind == "lowloader" {
                // the neck behind the cab, the low deck on small wheels, two ramps stood up at the back
                l.cuboid(m, STEEL, be - NECK, 0.0, 0.8, be, wid, DECK);
                l.cuboid(m, STEEL_DARK, be - NECK - 0.2, 0.3, 0.5, be - NECK + 0.05, wid - 0.3, 0.9);
                l.cuboid(m, STEEL, 0.0, 0.0, LOW_DECK - 0.17, be - NECK - 0.1, wid, LOW_DECK);
                axle(m, l, be - 0.7, R, wid);
                for s in [0.6, 1.3, 2.0] {
                    axle(m, l, s, 0.3, wid);
                }
                for t0 in [0.3, wid - 0.9] {
                    l.cuboid(m, PUMP, 0.0, t0, LOW_DECK - 0.05, 0.12, t0 + 0.6, LOW_DECK + 1.1);
                }
            } else {
                axle(m, l, 1.3, R, wid);
                if len > 7.0 {
                    axle(m, l, 2.55, R, wid);
                }
                if be > 5.2 {
                    // a fuel tank under the deck, mud flaps behind the back wheels
                    m.prism(STEEL, l.p(be - 2.3, 0.3, 0.55), l.p(be - 1.1, 0.3, 0.55), 0.24, 8);
                    for (t0, t1) in [(0.0, 0.3), (wid - 0.3, wid)] {
                        l.cuboid(m, Paint::Rubber, 0.62, t0, 0.2, 0.66, t1, 0.78);
                    }
                }
            }
            match kind {
                "lowloader" => {}
                "mixer" => {
                    l.cuboid(m, STEEL, 0.1, 0.3, 0.8, be, wid - 0.3, DECK);
                    let r0 = (wid / 2.0 - 0.1).min(1.15);
                    let (a, b) = (Vec3::new(be - 0.3, ct, 1.75), Vec3::new(0.7, ct, (h - 0.9).clamp(1.9, 2.5)));
                    let at = |u: f32| {
                        let q = a.lerp(b, u);
                        l.p(q.x, q.y, q.z)
                    };
                    m.frustum(SOCK_WHITE, at(0.0), at(0.22), 0.7, r0, 10);
                    m.prism(SOCK_WHITE, at(0.21), at(0.68), r0, 10);
                    m.prism(body, at(0.4), at(0.5), r0 + 0.02, 10);
                    m.frustum(SOCK_WHITE, at(0.67), at(1.0), r0, 0.5, 10);
                    l.bar(m, PUMP, (b.x + 0.1, ct, b.z - 0.35), (-0.1, ct, 1.25), 0.3);
                    for s in [be - 0.5, 1.2] {
                        l.cuboid(m, STEEL_DARK, s, 0.5, 0.9, s + 0.15, wid - 0.5, 1.5);
                    }
                }
                "bucket" => {
                    l.cuboid(m, body, 0.0, 0.0, 0.8, be, wid, LOCKER);
                    l.cuboid(m, STEEL_DARK, 0.4, -0.008, 0.95, be - 0.4, wid + 0.008, 1.02);
                    // the lockers' doors: a seam and a handle each
                    for k in 1..4 {
                        let s = be * k as f32 / 4.0;
                        for (t, sg) in [(0.0, -1.0), (wid, 1.0)] {
                            plate_t(m, l, STEEL_DARK, t, sg, (s - 0.012, s + 0.012), (1.06, LOCKER - 0.06), 0.006);
                            plate_t(m, l, STEEL, t, sg, (s + 0.1, s + 0.26), (1.3, 1.34), 0.03);
                        }
                    }
                    m.prism(STEEL_DARK, l.p(1.8, ct, LOCKER - 0.05), l.p(1.8, ct, LOCKER + 0.4), 0.4, 8);
                    let boom = ctx.settings.num("boom").clamp(0.0, 1.0);
                    let (ang, reach) = (0.12 + 1.15 * boom, 3.5 + 4.0 * boom);
                    let foot = (1.8, ct, LOCKER + 0.4);
                    let tip = (1.8 + reach * ang.cos(), ct, LOCKER + 0.4 + reach * ang.sin());
                    l.bar(m, SOCK_WHITE, foot, tip, 0.28);
                    l.cuboid(m, PUMP, tip.0 - 0.45, ct - 0.4, tip.2 - 0.1, tip.0 + 0.45, ct + 0.4, tip.2 + 1.0);
                }
                _ => {
                    // flat or log: the deck and a headboard; a log truck's bunks with their stakes
                    let inset = if kind == "log" { 0.3 } else { 0.0 };
                    l.cuboid(m, STEEL, 0.0, inset, 0.8, be, wid - inset, DECK);
                    l.cuboid(m, body, be - 0.12, 0.05, 0.9, be - 0.02, wid - 0.05, HEADBOARD);
                    l.cuboid(m, STEEL_DARK, be - 0.14, 0.03, HEADBOARD - 0.03, be, wid - 0.03, HEADBOARD + 0.04);
                    // a rub rail down each side with its markers
                    for (t, sg) in [(inset, -1.0), (wid - inset, 1.0)] {
                        plate_t(m, l, STEEL_DARK, t, sg, (0.05, be - 0.15), (0.83, 0.9), 0.02);
                        for k in 0..4 {
                            let s = 0.5 + (be - 1.2) * k as f32 / 3.0;
                            plate_t(m, l, Paint::RackOrange, t, sg, (s, s + 0.14), (0.845, 0.885), 0.03);
                        }
                    }
                    if kind == "log" {
                        for k in 0..3 {
                            let s = 0.6 + (be - 1.6) * k as f32 / 2.0;
                            l.cuboid(m, STEEL_DARK, s, 0.0, 0.9, s + 0.2, wid, BUNK);
                            for t0 in [0.0, wid - 0.1] {
                                l.cuboid(m, STEEL_DARK, s + 0.04, t0 + 0.005, 1.0, s + 0.16, t0 + 0.095, h);
                            }
                        }
                    }
                }
            }
        }
    }
    // the load on the bed
    let Some([s0, s1, t0, t1, z]) = lay.bed else { return };
    let amt = ctx.settings.num("load_amt").clamp(0.0, 1.0);
    let load = ctx.settings.text("load");
    match load {
        "logs" => {
            let rr = LOG_R;
            for row in 0..log_rows(amt, z, h) {
                let n = ((t1 - t0 - rr * (row % 2) as f32 * 2.0) / (2.0 * rr)).floor().max(1.0) as u32;
                let start = (t0 + t1) / 2.0 - (n as f32 - 1.0) * rr;
                for i in 0..n {
                    let k = row * 31 + i;
                    let (j0, j1) = (0.5 * rnd(k, 1, ctx.seed), 0.5 * rnd(k, 2, ctx.seed));
                    let (t, zz) = (start + i as f32 * 2.0 * rr, z + rr * 0.95 + row as f32 * rr * 1.75);
                    let paint = if k % 3 == 0 { BARK_DARK } else { BARK };
                    let r = rr * (0.86 + 0.14 * rnd(k, 3, ctx.seed));
                    m.prism(paint, l.p(s0 + j0, t, zz), l.p(s1 - j1, t, zz), r, 7);
                }
            }
        }
        "hull_ribs" => {
            let n = 2 + (amt * 4.0).round() as u32;
            for i in 0..n {
                let s = s0 + 0.3 + (s1 - s0 - 1.0) * i as f32 / (n - 1) as f32;
                let top = (z + 1.5).min(h.max(z + 0.8));
                let pts = [
                    (t0, top, 0.35),
                    (t0 + 0.18, z + 0.6, 0.12),
                    (ct, z + 0.1, 0.0),
                    (t1 - 0.18, z + 0.6, 0.12),
                    (t1, top, 0.35),
                ];
                for w in pts.windows(2) {
                    l.bar(m, RIB, (s + w[0].2, w[0].0, w[0].1), (s + w[1].2, w[1].0, w[1].1), 0.14);
                }
            }
        }
        "bags" | "spilled" => {
            let layers = bag_layers(amt);
            let ns = ((s1 - s0) / 0.85).floor().max(1.0) as u32;
            let nt = ((t1 - t0) / 0.55).floor().max(1.0) as u32;
            for k in 0..layers {
                for i in 0..ns {
                    for j in 0..nt {
                        let id = k * 977 + i * 31 + j;
                        // the top layer is patchy; a spilled load has lost a good part of it
                        let gone = if load == "spilled" { 0.45 } else { 0.0 } + if k + 1 == layers { 0.3 } else { 0.0 };
                        if rnd(id, 7, ctx.seed) < gone {
                            continue;
                        }
                        let (a, b) = (s0 + i as f32 * 0.85 + 0.04 * (k % 2) as f32, t0 + j as f32 * 0.55);
                        let zz = z + k as f32 * BAG_H - 0.01;
                        let paint = if id % 4 == 0 { SACK_DARK } else { SACK };
                        let top = zz + BAG_H + 0.004 * (id % 3) as f32;
                        l.cuboid(m, paint, a + 0.02, b + 0.02, zz, a + 0.8, b + 0.5, top);
                    }
                }
            }
            if load == "spilled" {
                // bags fallen off the -t side, lying on the ground
                for i in 0..7u32 {
                    let a = s0 + (s1 - s0 - 0.9).max(0.0) * rnd(i, 8, ctx.seed);
                    let b = -0.5 - 1.5 * rnd(i, 9, ctx.seed);
                    let zz = 0.004 * i as f32;
                    let paint = if i % 3 == 0 { SACK_DARK } else { SACK };
                    if rnd(i, 10, ctx.seed) < 0.5 {
                        l.cuboid(m, paint, a, b - 0.5, zz, a + 0.8, b, zz + BAG_H);
                    } else {
                        l.cuboid(m, paint, a, b - 0.8, zz, a + 0.5, b, zz + BAG_H);
                    }
                }
            }
        }
        _ => {}
    }
}

// ---- luggage pile (KR-003)

/// A box turned about z: the middle of its bottom `c` and its half sizes, in the footprint's frame.
fn turned_box(m: &mut ArtMesh, l: &Local, paint: Paint, c: Vec3, half: Vec3, yaw: f32) {
    let (sn, cs) = yaw.sin_cos();
    let at = |a: f32, b: f32, z: f32| l.p(c.x + a * cs - b * sn, c.y + a * sn + b * cs, c.z + z);
    let (a, b, top) = (half.x, half.y, half.z * 2.0);
    m.hexa(
        paint,
        [
            at(-a, -b, 0.0),
            at(a, -b, 0.0),
            at(a, b, 0.0),
            at(-a, b, 0.0),
            at(-a, -b, top),
            at(a, -b, top),
            at(a, b, top),
            at(-a, b, top),
        ],
    );
}

fn luggage_pile(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use luggage_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let count = ctx.settings.int("count").clamp(1, 60) as u32;
    let spill = ctx.settings.num("spill").clamp(0.0, 1.0);
    let row = ctx.settings.text("layout") == "row";
    let layers = (h / LAYER).floor().max(1.0) as u32;
    // a row: upright cases side by side along s, in lines across t, stacked when there are more than fit
    let per_line = (len / ROW_PITCH).floor().max(1.0) as u32;
    let lines = (wid / LINE_PITCH).floor().max(1.0) as u32;
    let per_layer = if row { per_line * lines } else { count.div_ceil(layers).max(1) };
    for i in 0..count {
        let r = |salt: u32| rnd(i, salt, ctx.seed);
        let hard = r(1) < 0.55;
        let paint = LUGGAGE[(r(2) * LUGGAGE.len() as f32) as usize % LUGGAGE.len()];
        let lift = 0.004 * (i % 7) as f32;
        let k = (i / per_layer).min(layers - 1);
        let (c, yaw, upright) = if r(3) < spill * 0.5 {
            // out past the footprint's edge, flat on the ground
            let ang = r(4) * std::f32::consts::TAU;
            let d = 0.5 + 0.9 * r(5);
            let c = Vec3::new(len / 2.0 + ang.cos() * (len / 2.0 + d), wid / 2.0 + ang.sin() * (wid / 2.0 + d), lift);
            (c, r(6) * 3.0, false)
        } else if row {
            let j = i % per_layer;
            let (a, b) = (j % per_line, j / per_line);
            let s = (len - per_line as f32 * ROW_PITCH) / 2.0 + (a as f32 + 0.5) * ROW_PITCH;
            let t = (wid - lines as f32 * LINE_PITCH) / 2.0 + (b as f32 + 0.5) * LINE_PITCH;
            (Vec3::new(s, t, k as f32 * 0.52 + lift), (r(6) - 0.5) * 0.25, true)
        } else {
            let margin = |side: f32| (0.3 + k as f32 * 0.1).min(side * 0.45);
            let (ms, mt) = (margin(len), margin(wid));
            let c = Vec3::new(ms + (len - 2.0 * ms) * r(4), mt + (wid - 2.0 * mt) * r(5), k as f32 * LAYER + lift);
            (c, r(6) * 3.0, false)
        };
        if hard {
            let half = if upright { Vec3::new(0.2, 0.12, 0.25) } else { Vec3::new(0.33, 0.22, LAYER * 0.5) };
            turned_box(m, l, paint, c, half, yaw);
            // a handle on top
            let top = c + Vec3::Z * (half.z * 2.0 - 0.01);
            turned_box(m, l, STEEL_DARK, top, Vec3::new(0.09, 0.02, 0.025), yaw);
        } else {
            // a soft bag: a fat prism along its length
            let (sn, cs) = yaw.sin_cos();
            let (rr, half) = (LAYER * 0.52, 0.3);
            let mid = c + Vec3::Z * rr * 0.9;
            let end = |sgn: f32| l.p(mid.x + cs * half * sgn, mid.y + sn * half * sgn, mid.z);
            m.prism(paint, end(-1.0), end(1.0), rr, 7);
        }
    }
}
