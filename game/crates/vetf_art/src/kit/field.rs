//! Field pieces for RIMEWELL's rebuild (`design/maps/ice_station/STORY_LAYOUT.md` 6.1, 7, 14; the requests in
//! `design/maps/KIT_REQUESTS.md`): a cargo sledge, a tent, a lifeboat, a scrap heap, the Pier Lift's headframe, a
//! lift call post, an aircraft tug, an air drop pallet. Schemas: `assets/data/kit/field.ron`. A vehicle's front is
//! at +s.

use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01, to_bevy, to_design};
use bevy::math::{Quat, Vec3};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::field_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("cargo_sledge", cargo_sledge),
        code("tent", tent),
        code("lifeboat", lifeboat),
        code("scrap_heap", scrap_heap),
        code("headframe", headframe),
        code("call_post", call_post),
        code("aircraft_tug", aircraft_tug),
        code("air_drop_pallet", air_drop_pallet),
    ]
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

/// The footprint's frame rolled about the line `t = t0` on the ground and sunk by `sink`: a tipped sledge, a bogged
/// tug. With no roll and no sink it is the footprint's own frame.
struct Tilt<'a> {
    l: &'a Local,
    roll: f32,
    t0: f32,
    sink: f32,
}

impl Tilt<'_> {
    fn p(&self, s: f32, t: f32, z: f32) -> Vec3 {
        let (sn, cs) = self.roll.sin_cos();
        let dt = t - self.t0;
        self.l.p(s, self.t0 + dt * cs - z * sn, dt * sn + z * cs - self.sink)
    }

    fn bx(&self, m: &mut ArtMesh, paint: Paint, lo: (f32, f32, f32), hi: (f32, f32, f32)) {
        if hi.0 <= lo.0 || hi.1 <= lo.1 || hi.2 <= lo.2 {
            return;
        }
        m.hexa(
            paint,
            [
                self.p(lo.0, lo.1, lo.2),
                self.p(hi.0, lo.1, lo.2),
                self.p(hi.0, hi.1, lo.2),
                self.p(lo.0, hi.1, lo.2),
                self.p(lo.0, lo.1, hi.2),
                self.p(hi.0, lo.1, hi.2),
                self.p(hi.0, hi.1, hi.2),
                self.p(lo.0, hi.1, hi.2),
            ],
        );
    }

    fn bar(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        m.bar(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), w);
    }

    fn rod(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), r: f32, sides: u32) {
        m.prism(paint, self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2), r, sides);
    }
}

/// A box about its centre `c` (the footprint's frame), turned about z by `yaw` and tipped by `pitch`.
fn loose_box(m: &mut ArtMesh, l: &Local, paint: Paint, c: Vec3, half: Vec3, yaw: f32, pitch: f32) {
    let rot = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch);
    let at = |a: f32, b: f32, z: f32| {
        let q = c + rot * Vec3::new(a, b, z);
        l.p(q.x, q.y, q.z)
    };
    let (a, b, h) = (half.x, half.y, half.z);
    m.hexa(
        paint,
        [
            at(-a, -b, -h),
            at(a, -b, -h),
            at(a, b, -h),
            at(-a, b, -h),
            at(-a, -b, h),
            at(a, -b, h),
            at(a, b, h),
            at(-a, b, h),
        ],
    );
}

// ---- cargo sledge

/// A load in the region `lo..hi` of the frame `f`: crates, drums, duffel bags or core tubes. `loose`: one layer,
/// lying as it fell.
fn sledge_load(
    m: &mut ArtMesh,
    f: &Tilt,
    kind: &str,
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
    seed: u32,
    loose: bool,
) {
    let (ls, lt, lz) = (hi.0 - lo.0, hi.1 - lo.1, hi.2 - lo.2);
    match kind {
        "crates" => {
            let (ns, nt) = ((ls / 0.9).floor().max(1.0) as u32, (lt / 0.85).floor().max(1.0) as u32);
            let (ps, pt) = (ls / ns as f32, lt / nt as f32);
            for i in 0..ns {
                for j in 0..nt {
                    let k = i * 17 + j;
                    if loose && rnd(k, 1, seed) < 0.12 {
                        continue;
                    }
                    let top = if loose { 0.55 + 0.2 * rnd(k, 2, seed) } else { lz * (0.55 + 0.45 * rnd(k, 2, seed)) };
                    let gap = 0.03 + 0.05 * rnd(k, 3, seed);
                    let (s, t) = (lo.0 + i as f32 * ps, lo.1 + j as f32 * pt);
                    let paint = if k % 3 == 0 { WOOD } else { WOOD_PALE };
                    f.bx(m, paint, (s + gap, t + gap, lo.2), (s + ps - gap, t + pt - gap, lo.2 + top));
                    f.bx(
                        m,
                        WOOD_DARK,
                        (s + gap - 0.01, t + gap - 0.01, lo.2 + top * 0.45),
                        (s + ps - gap + 0.01, t + pt - gap + 0.01, lo.2 + top * 0.45 + 0.07),
                    );
                }
            }
        }
        "drums" => {
            let (ns, nt) = ((ls / 0.66).floor().max(1.0) as u32, (lt / 0.66).floor().max(1.0) as u32);
            let (ps, pt) = (ls / ns as f32, lt / nt as f32);
            let tall = lz.min(0.9);
            for i in 0..ns {
                for j in 0..nt {
                    let k = i * 17 + j;
                    if rnd(k, 1, seed) < if loose { 0.2 } else { 0.12 } {
                        continue;
                    }
                    let (s, t) = (lo.0 + (i as f32 + 0.5) * ps, lo.1 + (j as f32 + 0.5) * pt);
                    let paint = [BOOM_RED, TARP, STEEL][k as usize % 3];
                    if loose {
                        f.rod(
                            m,
                            paint,
                            (s - 0.44, t, lo.2 + 0.29 + 0.004 * (k % 5) as f32),
                            (s + 0.44, t, lo.2 + 0.29),
                            0.29,
                            9,
                        );
                    } else {
                        f.rod(m, paint, (s, t, lo.2), (s, t, lo.2 + tall - 0.01 * (k % 4) as f32), 0.29, 9);
                    }
                }
            }
        }
        "bags" => {
            let ns = (ls / 0.46).floor().max(1.0) as u32;
            let nt = (lt / 0.85).floor().max(1.0) as u32;
            let layers = if loose { 1 } else { ((lz / 0.36).floor() as u32).clamp(1, 3) };
            let pt = lt / nt as f32;
            for layer in 0..layers {
                for i in 0..ns {
                    for j in 0..nt {
                        let k = layer * 211 + i * 17 + j;
                        if rnd(k, 1, seed)
                            < if loose {
                                0.15
                            } else if layer + 1 == layers {
                                0.3
                            } else {
                                0.0
                            }
                        {
                            continue;
                        }
                        let s = lo.0 + (i as f32 + 0.5 + 0.25 * (layer % 2) as f32) * (ls / ns as f32);
                        let t = lo.1 + j as f32 * pt;
                        let z = lo.2 + 0.19 + layer as f32 * 0.33 + 0.004 * (k % 5) as f32;
                        let paint = LUGGAGE[(rnd(k, 2, seed) * 6.0) as usize % LUGGAGE.len()];
                        f.rod(m, paint, (s, t + 0.05, z), (s, t + pt - 0.05, z), 0.2, 7);
                    }
                }
            }
        }
        "tubes" => {
            let n = (lt / 0.21).floor().max(1.0) as u32;
            let layers = if loose { 1 } else { 2 };
            for layer in 0..layers {
                for j in 0..n - layer {
                    let k = layer * 211 + j;
                    if loose && rnd(k, 1, seed) < 0.12 {
                        continue;
                    }
                    let t = lo.1 + (j as f32 + 0.5 + 0.5 * layer as f32) * (lt / n as f32);
                    let z = lo.2 + 0.095 + layer as f32 * 0.17;
                    let (a, b) = (0.3 * rnd(k, 2, seed), 0.3 * rnd(k, 3, seed));
                    let skew = if loose { 0.5 * (rnd(k, 4, seed) - 0.5) } else { 0.0 };
                    let paint = if k % 4 == 0 { STEEL } else { GALV };
                    f.rod(m, paint, (lo.0 + a, t - skew, z), (hi.0 - b, t + skew, z + 0.003 * (k % 3) as f32), 0.09, 7);
                }
            }
        }
        _ => {}
    }
}

fn cargo_sledge(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let tipped = ctx.settings.flag("tipped");
    let tarp = ctx.settings.flag("tarp");
    let load = ctx.settings.text("load");
    let f = Tilt { l, roll: if tipped { SLEDGE_TIP } else { 0.0 }, t0: SLEDGE_RUNNER, sink: 0.0 };
    let (tail, nose) = (SLEDGE_TAIL, len - SLEDGE_NOSE);
    // two runners with upturned fronts, posts up to the deck
    for t in [SLEDGE_RUNNER, wid - SLEDGE_RUNNER] {
        f.bx(m, STEEL_DARK, (tail, t - 0.09, 0.0), (nose, t + 0.09, 0.1));
        f.bar(m, STEEL_DARK, (nose - 0.05, t, 0.05), (nose + 0.5, t, 0.46), 0.17);
        let n = ((nose - tail) / 1.1).round().max(2.0) as u32;
        for k in 0..=n {
            let s = tail + 0.2 + (nose - tail - 0.5) * k as f32 / n as f32;
            f.bx(m, STEEL_DARK, (s, t - 0.045, 0.08), (s + 0.09, t + 0.045, SLEDGE_DECK - 0.1));
        }
    }
    // the deck on its cross bars, the tow bar from the two tips to a ring
    for k in 0..3 {
        let s = tail + 0.3 + (nose - tail - 0.8) * k as f32 / 2.0;
        f.bx(m, STEEL_DARK, (s, 0.16, SLEDGE_DECK - 0.22), (s + 0.12, wid - 0.16, SLEDGE_DECK - 0.11));
    }
    f.bx(m, WOOD, (tail + 0.05, 0.1, SLEDGE_DECK - 0.12), (nose - 0.05, wid - 0.1, SLEDGE_DECK));
    for t in [SLEDGE_RUNNER, wid - SLEDGE_RUNNER] {
        f.bar(m, STEEL, (nose + 0.48, t, 0.42), (len - 0.05, wid / 2.0, 0.3), 0.07);
    }
    // a brace between each pair of posts, stakes in pockets along the deck's edges, a hazard board and two
    // reflectors across the tail, the tow ring
    for t in [SLEDGE_RUNNER, wid - SLEDGE_RUNNER] {
        let n = ((nose - tail) / 1.1).round().max(2.0) as u32;
        for k in 0..n {
            let at = |i: u32| tail + 0.245 + (nose - tail - 0.5) * i as f32 / n as f32;
            let (a, b) = if k % 2 == 0 { (at(k), at(k + 1)) } else { (at(k + 1), at(k)) };
            f.bar(m, STEEL, (a, t, 0.12), (b, t, SLEDGE_DECK - 0.14), 0.05);
        }
    }
    for t in [0.1, wid - 0.1] {
        for k in 0..4 {
            let s = tail + 0.35 + (nose - tail - 0.8) * k as f32 / 3.0;
            f.bx(m, STEEL, (s, t - 0.035, SLEDGE_DECK - 0.16), (s + 0.07, t + 0.035, SLEDGE_DECK + 0.26));
        }
    }
    for k in 0..4 {
        let at = |i: u32| 0.5 + (wid - 1.0) * i as f32 / 4.0;
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        f.bx(m, paint, (tail + 0.036, at(k), SLEDGE_DECK - 0.105), (tail + 0.06, at(k + 1), SLEDGE_DECK - 0.015));
    }
    for t in [0.2, wid - 0.42] {
        f.bx(m, Paint::TailRed, (tail + 0.03, t, SLEDGE_DECK - 0.1), (tail + 0.06, t + 0.22, SLEDGE_DECK - 0.02));
    }
    f.rod(m, STEEL, (len - 0.05, wid / 2.0, 0.26), (len - 0.05, wid / 2.0, 0.34), 0.1, 8);
    let (lo, hi) = ((tail + 0.2, 0.2, SLEDGE_DECK), (nose - 0.2, wid - 0.2, h));
    if tarp && load != "none" {
        // the load under a lashed tarp, in two heights; snow on it where the map has snow
        let mid = lo.0 + (hi.0 - lo.0) * (0.4 + 0.2 * rnd(0, 5, ctx.seed));
        let low = SLEDGE_DECK + (h - SLEDGE_DECK) * 0.72;
        let (top, cap) = if ctx.env.snow_m > 0.0 { (h - 0.07, 0.07) } else { (h, 0.0) };
        let parts = [(lo.0 - 0.06, mid, low - cap, 0.06), (mid - 0.02, hi.0 + 0.06, top, 0.04)];
        for (k, (s0, s1, z, out)) in parts.into_iter().enumerate() {
            let paint = if k == 0 { TARP } else { TARP_DARK };
            f.bx(m, paint, (s0, lo.1 - out, SLEDGE_DECK - 0.03 - 0.02 * k as f32), (s1, hi.1 + out, z));
            if cap > 0.0 {
                f.bx(m, SNOW, (s0 + 0.12, lo.1 + 0.08, z - 0.01), (s1 - 0.12, hi.1 - 0.08, z + cap));
            }
            for u in [0.3, 0.72] {
                let s = s0 + (s1 - s0) * u;
                let (a, b, zz) = (lo.1 - out - 0.03, hi.1 + out + 0.03, z + 0.025);
                f.bar(m, ROPE, (s, a, SLEDGE_DECK - 0.1), (s, a, zz), 0.035);
                f.bar(m, ROPE, (s, a, zz), (s, b, zz), 0.035);
                f.bar(m, ROPE, (s, b, zz), (s, b, SLEDGE_DECK - 0.1), 0.035);
            }
        }
    } else if tipped {
        // the load slid off its low side onto the ground
        let flat = Tilt { l, roll: 0.0, t0: 0.0, sink: 0.0 };
        sledge_load(m, &flat, load, (lo.0, -SLEDGE_SPILL, 0.0), (hi.0, -0.15, h - SLEDGE_DECK), ctx.seed, true);
    } else {
        sledge_load(m, &f, load, lo, hi, ctx.seed, false);
    }
}

// ---- tent

/// The tent's `kind: tarp` (KR-008): a tarp on two poles along +t, pegged to the ground at -t as a lean-to or on
/// two more, shorter poles as a roof. Open sides.
fn tarp_shelter(m: &mut ArtMesh, ctx: &KitCtx, l: &Local) {
    let [len, wid, h] = ctx.size;
    let lean = ctx.settings.flag("lean");
    let paint = match ctx.settings.text("paint") {
        "olive" => TARP_OLIVE,
        "orange" => CAB,
        "yellow" => PUMP,
        _ => TARP,
    };
    let half = TARP_POLE / 2.0;
    let low = if lean { 0.1 } else { h - TARP_DROP };
    for s in [half, len - half] {
        m.prism(WOOD_DARK, l.p(s, wid - half, -0.1), l.p(s, wid - half, h), half, 6);
        l.bar(m, ROPE, (s, wid - half, h - 0.05), (s, wid + 1.0, 0.02), 0.025);
        if lean {
            m.prism(STEEL_DARK, l.p(s, 0.05, -0.05), l.p(s, 0.05, 0.16), 0.025, 5);
        } else {
            m.prism(WOOD_DARK, l.p(s, half, -0.1), l.p(s, half, low), half, 6);
            l.bar(m, ROPE, (s, half, low - 0.05), (s, -1.0, 0.02), 0.025);
        }
    }
    // the sheet: a thin slab from the low edge to the high one, hanging a little past the poles
    let (t0, t1) = (if lean { 0.0 } else { -0.15 }, wid + 0.15);
    let z_at = |t: f32| low + (h - low) * (t - half) / (wid - TARP_POLE).max(0.1) - 0.03;
    let (za, zb) = (z_at(t0).max(0.05), z_at(t1));
    let (s0, s1) = (-0.12, len + 0.12);
    m.hexa(
        paint,
        [
            l.p(s0, t0, za),
            l.p(s1, t0, za),
            l.p(s1, t1, zb),
            l.p(s0, t1, zb),
            l.p(s0, t0, za + 0.03),
            l.p(s1, t0, za + 0.03),
            l.p(s1, t1, zb + 0.03),
            l.p(s0, t1, zb + 0.03),
        ],
    );
    // a ridge line under the high edge
    l.bar(m, ROPE, (half, wid - half, h - 0.09), (len - half, wid - half, h - 0.09), 0.025);
}

fn tent(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    if ctx.settings.text("kind") == "tarp" {
        return tarp_shelter(m, ctx, l);
    }
    let (skin, dark) = match ctx.settings.text("paint") {
        "yellow" => (PUMP, TENT_DOOR),
        "olive" => (TARP_OLIVE, TENT_DOOR),
        _ => (CAB, TENT_DOOR),
    };
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let e = 0.05;
    if ctx.settings.text("kind") == "pyramid" {
        // a polar pyramid tent: four faces to the apex, the four poles crossing above it, a door on +s
        let apex = l.p(cs, ct, h - 0.25);
        let base = [l.p(e, e, 0.0), l.p(len - e, e, 0.0), l.p(len - e, wid - e, 0.0), l.p(e, wid - e, 0.0)];
        let out_n = [-Vec3::Y, Vec3::X, Vec3::Y, -Vec3::X];
        for i in 0..4 {
            let paint = if i % 2 == 0 { skin } else { TENT_SHADE };
            m.poly(paint, &[base[i], base[(i + 1) % 4], apex], out_n[i] + Vec3::Z);
            let corner = base[i];
            m.bar(WOOD_DARK, corner.lerp(apex, 0.9), corner.lerp(apex, 1.12), 0.05);
        }
        // the door: a sleeve on the +s face, a hair proud of it
        let on = |t: f32, z: f32| {
            let u = z / (h - 0.25);
            l.p(len - e - (len / 2.0 - e) * u + 0.02, ct + t, z)
        };
        m.poly(dark, &[on(-0.36, 0.25), on(0.36, 0.25), on(0.3, h * 0.5), on(-0.3, h * 0.5)], Vec3::X + Vec3::Z);
        // the sleeve's roped rim and its tie, a cap over the apex, a hem along the skirts
        let rim = [on(-0.36, 0.25), on(0.36, 0.25), on(0.3, h * 0.5), on(-0.3, h * 0.5)];
        for i in 0..4 {
            m.bar(ROPE, rim[i], rim[(i + 1) % 4], 0.035);
        }
        m.bar(ROPE, on(0.0, 0.3), on(0.0, h * 0.47), 0.02);
        m.frustum(dark, l.p(cs, ct, h - 0.55), l.p(cs, ct, h - 0.22), 0.3, 0.04, 8);
        for i in 0..4 {
            m.bar(TENT_DOOR, base[i] + Vec3::Z * 0.04, base[(i + 1) % 4] + Vec3::Z * 0.04, 0.05);
        }
    } else {
        // a ridge tent along s: low walls, the roof to the ridge, a pole and a door at the +s end
        let wall = (h * 0.18).max(0.2);
        for (t, n) in [(e, -1.0f32), (wid - e, 1.0)] {
            m.poly(
                TENT_SHADE,
                &[l.p(e, t, 0.0), l.p(len - e, t, 0.0), l.p(len - e, t, wall), l.p(e, t, wall)],
                Vec3::Y * n,
            );
            let paint = if n < 0.0 { skin } else { TENT_SHADE };
            m.poly(
                paint,
                &[l.p(e, t, wall), l.p(len - e, t, wall), l.p(len - e, ct, h), l.p(e, ct, h)],
                Vec3::Y * n + Vec3::Z,
            );
        }
        for (s, n) in [(e, -1.0f32), (len - e, 1.0)] {
            let end = [l.p(s, e, 0.0), l.p(s, wid - e, 0.0), l.p(s, wid - e, wall), l.p(s, ct, h), l.p(s, e, wall)];
            m.poly(skin, &end, Vec3::X * n);
            m.prism(WOOD_DARK, l.p(s + 0.04 * n, ct, 0.0), l.p(s + 0.04 * n, ct, h + 0.12), 0.03, 6);
        }
        let s = len - e + 0.02;
        m.poly(
            dark,
            &[l.p(s, ct - 0.4, 0.03), l.p(s, ct + 0.4, 0.03), l.p(s, ct + 0.16, h * 0.74), l.p(s, ct - 0.16, h * 0.74)],
            Vec3::X,
        );
        l.bar(m, ROPE, (len - e + 0.04, ct, h + 0.08), (len + 1.1, ct, 0.02), 0.02);
        l.bar(m, ROPE, (e - 0.04, ct, h + 0.08), (-1.1, ct, 0.02), 0.02);
        // the ridge pole and the eaves' seams, the door's rolled flap and its tie
        l.bar(m, WOOD_DARK, (e + 0.03, ct, h), (len - e - 0.03, ct, h), 0.045);
        for t in [e, wid - e] {
            l.bar(m, ROPE, (e + 0.02, t, wall), (len - e - 0.02, t, wall), 0.03);
        }
        m.prism(
            TENT_SHADE,
            l.p(s + 0.03, ct - 0.2, h * 0.74 + 0.04),
            l.p(s + 0.03, ct + 0.2, h * 0.74 + 0.04),
            0.045,
            6,
        );
        for t in [ct - 0.12, ct + 0.12] {
            l.bar(m, ROPE, (s + 0.035, t, h * 0.74 + 0.1), (s + 0.085, t, h * 0.74 - 0.03), 0.02);
        }
        l.bar(m, ROPE, (s + 0.008, ct, 0.06), (s + 0.008, ct, h * 0.7), 0.016);
        // a pennant on the back pole; a stove pipe through the +t roof; guys from the eaves' middles, pegged
        let back = e - 0.04;
        m.prism(WOOD_DARK, l.p(back, ct, h + 0.1), l.p(back, ct, h + 0.36), 0.015, 5);
        for (ds, n) in [(0.0, -1.0f32), (0.004, 1.0)] {
            m.poly(
                Paint::RackOrange,
                &[l.p(back + ds, ct, h + 0.34), l.p(back + ds, ct, h + 0.18), l.p(back + ds, ct + 0.3, h + 0.26)],
                Vec3::X * n,
            );
        }
        let zr = wall + (h - wall) * (1.0 - 0.2 * wid / (wid / 2.0 - e));
        m.prism(
            STEEL_DARK,
            l.p(len * 0.3, ct + 0.2 * wid, zr - 0.06),
            l.p(len * 0.3, ct + 0.2 * wid, zr + 0.5),
            0.05,
            6,
        );
        m.frustum(
            STEEL_DARK,
            l.p(len * 0.3, ct + 0.2 * wid, zr + 0.5),
            l.p(len * 0.3, ct + 0.2 * wid, zr + 0.58),
            0.1,
            0.03,
            6,
        );
        for (t, dt) in [(e, -0.75f32), (wid - e, 0.75)] {
            l.bar(m, ROPE, (cs, t, wall), (cs, t + dt, 0.02), 0.02);
            m.prism(WOOD_DARK, l.p(cs, t + dt, -0.05), l.p(cs, t + dt * 1.1, 0.16), 0.022, 5);
        }
        for (a, b) in [(len + 1.1, len + 1.2), (-1.1, -1.2)] {
            m.prism(WOOD_DARK, l.p(a, ct, -0.05), l.p(b, ct, 0.16), 0.022, 5);
        }
    }
    // guy lines from the corners, and snow banked on the skirts where the map has snow
    for (s, t, ds, dt) in
        [(e, e, -0.5, -0.7), (len - e, e, 0.5, -0.7), (len - e, wid - e, 0.5, 0.7), (e, wid - e, -0.5, 0.7)]
    {
        l.bar(m, ROPE, (s, t, h * 0.2), (s + ds, t + dt, 0.02), 0.02);
        m.prism(WOOD_DARK, l.p(s + ds, t + dt, -0.05), l.p(s + ds * 1.12, t + dt * 1.12, 0.16), 0.022, 5);
    }
    // a duckboard at the door
    for k in 0..3 {
        let s0 = len + 0.06 + 0.2 * k as f32;
        l.cuboid(m, WOOD_PALE, s0, ct - 0.4, 0.02, s0 + 0.16, ct + 0.4, 0.055);
    }
    for t in [ct - 0.3, ct + 0.3] {
        l.cuboid(m, WOOD_DARK, len + 0.04, t - 0.03, -0.02, len + 0.64, t + 0.03, 0.03);
    }
    if ctx.env.snow_m > 0.0 {
        for (t0, t1) in [(-0.22, e + 0.04), (wid - e - 0.04, wid + 0.22)] {
            l.cuboid(m, SNOW, 0.1, t0, -0.02, len - 0.1, t1, 0.13);
        }
        l.cuboid(m, SNOW_SHADE, -0.2, 0.1, -0.02, e + 0.04, wid - 0.1, 0.11);
    }
}

// ---- lifeboat

/// The hull's stations from the stern to the bow: where along the length, the half beam (a share of half the
/// width), the keel's height.
const HULL: [(f32, f32, f32); 7] = [
    (0.0, 0.74, 0.34),
    (0.12, 0.92, 0.12),
    (0.3, 1.0, 0.05),
    (0.55, 1.0, 0.05),
    (0.8, 0.8, 0.12),
    (0.93, 0.46, 0.3),
    (1.0, 0.05, 0.62),
];

/// `src` turned by `q` about `pivot` and then moved by `shift`, all in the design frame.
fn moved(src: &ArtMesh, pivot: Vec3, q: Quat, shift: Vec3) -> ArtMesh {
    let mut out = src.clone();
    for part in out.parts.values_mut() {
        for p in &mut part.positions {
            let d = to_design(Vec3::from_array(*p));
            *p = to_bevy(pivot + q * (d - pivot) + shift).to_array();
        }
        for n in &mut part.normals {
            *n = to_bevy(q * to_design(Vec3::from_array(*n))).to_array();
        }
    }
    out
}

fn lifeboat(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let hang = ctx.settings.text("hang");
    if hang == "none" {
        return boat(m, ctx, l, true);
    }
    // KR-042: under its davits: stowed on its chocks, swung out to the rail, or hanging by its bow fall
    let (ct, gun) = (wid / 2.0, h - LIFEBOAT_COVER);
    let stowed = hang == "stowed";
    let out_t = if stowed { 0.0 } else { -(wid + DAVIT_RAIL) };
    let shift = l.t_dir() * out_t + Vec3::Z * if stowed { 0.0 } else { DAVIT_UP };
    let pivot = l.p(len * DAVIT_S[1], ct, gun);
    let q = if hang == "one_fall" { Quat::from_axis_angle(l.t_dir(), -DAVIT_TIP) } else { Quat::IDENTITY };
    let mut hull = ArtMesh::default();
    boat(&mut hull, ctx, l, stowed);
    m.append(&moved(&hull, pivot, q, shift));
    let on_boat = |s: f32, z: f32| pivot + q * (l.p(s, ct, z) - pivot) + shift;
    let (tb, tc) = (wid + DAVIT_OUT, ct + out_t);
    let head = |u: f32| l.p(len * u, tc, DAVIT_H);
    for (k, u) in DAVIT_S.into_iter().enumerate() {
        let s = len * u;
        // the post on its plate with a hazard collar, the arm over to the head, the sheave
        l.cuboid(m, STEEL_DARK, s - 0.3, tb - 0.3, 0.0, s + 0.3, tb + 0.3, 0.06);
        super::detail::chamfer(
            m,
            l,
            SOCK_WHITE,
            (s - DAVIT_HALF, tb - DAVIT_HALF, 0.05),
            (s + DAVIT_HALF, tb + DAVIT_HALF, DAVIT_POST),
            0.03,
        );
        l.cuboid(m, Paint::Hazard, s - 0.165, tb - 0.165, 0.06, s + 0.165, tb + 0.165, 0.34);
        let knee = (s, tb + (tc - tb) * 0.3, DAVIT_H - 0.3);
        l.bar(m, SOCK_WHITE, (s, tb, DAVIT_POST - 0.1), knee, 0.2);
        l.bar(m, SOCK_WHITE, knee, (s, tc, DAVIT_H), 0.18);
        l.bar(m, STEEL_DARK, (s, tb - 0.1, DAVIT_POST * 0.7), (s, tb + (tc - tb) * 0.16, DAVIT_H - 0.75), 0.07);
        m.prism(STEEL_DARK, l.p(s - 0.06, tc, DAVIT_H - 0.04), l.p(s + 0.06, tc, DAVIT_H - 0.04), 0.15, 8);
        // the winch at its foot: a drum of wire, a motor, a crank
        m.prism(STEEL_DARK, l.p(s - 0.24, tb - 0.32, 0.8), l.p(s + 0.24, tb - 0.32, 0.8), 0.15, 8);
        m.prism(ROPE, l.p(s - 0.18, tb - 0.32, 0.8), l.p(s + 0.18, tb - 0.32, 0.8), 0.165, 8);
        l.cuboid(m, PUMP, s + 0.24, tb - 0.46, 0.62, s + 0.44, tb - 0.18, 0.98);
        l.bar(m, STEEL_DARK, (s - 0.24, tb - 0.32, 0.8), (s - 0.34, tb - 0.32, 1.02), 0.03);
        l.bar(m, STEEL_DARK, (s, tb - 0.2, 0.4), (s, tb - 0.32, 0.66), 0.08);
        l.bar(m, ROPE, (s, tb - 0.3, 0.95), (knee.0, knee.1, knee.2 - 0.12), 0.025);
        // the fall: two parts of rope down to a block on the boat's hook, or let go and swinging
        let top = head(u) - Vec3::Z * 0.16;
        let held = hang != "one_fall" || k == 1;
        let hook = if held { on_boat(s, gun + 0.04) } else { top - Vec3::Z * 2.3 + l.s_dir() * 0.35 + l.t_dir() * 0.2 };
        for ds in [-0.05f32, 0.05] {
            m.bar(ROPE, top + l.s_dir() * ds, hook + Vec3::Z * 0.3 + l.s_dir() * ds, 0.03);
        }
        m.bar(STEEL_DARK, hook + Vec3::Z * 0.34, hook + Vec3::Z * 0.12, 0.15);
        m.bar(GALV, hook + Vec3::Z * 0.14, hook - Vec3::Z * 0.02, 0.05);
    }
    // a span wire between the heads with three knotted lifelines
    let (a, b) = (head(DAVIT_S[0]) + Vec3::Z * 0.2, head(DAVIT_S[1]) + Vec3::Z * 0.2);
    for p in [a, b] {
        m.bar(GALV, p - Vec3::Z * 0.3, p, 0.04);
    }
    m.bar(ROPE, a, b, 0.03);
    for f in [0.3, 0.5, 0.7] {
        let p = a.lerp(b, f);
        m.bar(ROPE, p, p - Vec3::Z * 1.7, 0.03);
        for d in [0.6, 1.1, 1.6] {
            m.bar(ROPE, p - Vec3::Z * (d - 0.04), p - Vec3::Z * (d + 0.04), 0.07);
        }
    }
    if stowed {
        // gripes over the boat, down to the deck on both sides, a bottle screw on each
        for s in [len * 0.36, len * 0.64] {
            let pts =
                [(s, -0.1, 0.04), (s, 0.0, gun - 0.05), (s, ct, h + 0.03), (s, wid, gun - 0.05), (s, wid + 0.1, 0.04)];
            for w in pts.windows(2) {
                l.bar(m, TARP_DARK, w[0], w[1], 0.06);
            }
            for t in [-0.085, wid + 0.085] {
                m.prism(GALV, l.p(s, t, 0.12), l.p(s, t, 0.34), 0.05, 8);
            }
        }
    } else {
        // the empty chocks on the deck
        for u in [0.28, 0.78] {
            let s = len * u;
            l.cuboid(m, WOOD_DARK, s - 0.12, ct - 0.55, 0.0, s + 0.12, ct + 0.55, 0.2);
            for side in [-1.0f32, 1.0] {
                l.bar(m, WOOD_DARK, (s, ct + side * 0.5, 0.1), (s, ct + side * (wid / 2.0 - 0.1), 0.42), 0.1);
            }
        }
    }
}

fn boat(m: &mut ArtMesh, ctx: &KitCtx, l: &Local, chocks: bool) {
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let gun = h - LIFEBOAT_COVER;
    let tarp = ctx.settings.flag("tarp");
    // a station's points on one side: the keel, the chine, the gunwale
    let st = |i: usize, side: f32, inset: f32| {
        let (u, b, k) = HULL[i];
        let half = (wid / 2.0 - 0.04) * b - inset;
        let (s, k) = (0.02 + (len - 0.04) * u, k + inset);
        [l.p(s, ct, k), l.p(s, ct + side * half * 0.72, k + (gun - k) * 0.34), l.p(s, ct + side * half.max(0.0), gun)]
    };
    for i in 0..HULL.len() - 1 {
        for side in [-1.0f32, 1.0] {
            let (a, b) = (st(i, side, 0.0), st(i + 1, side, 0.0));
            let n = Vec3::Y * side;
            m.poly(HULL_LOW, &[a[0], b[0], b[1]], n - Vec3::Z);
            m.poly(HULL_LOW, &[a[0], b[1], a[1]], n - Vec3::Z);
            m.poly(HULL_TOP, &[a[1], b[1], b[2]], n);
            m.poly(HULL_TOP, &[a[1], b[2], a[2]], n);
            m.bar(SOCK_WHITE, a[2], b[2], 0.09);
            // a rubbing strake along the chine, a grab line looped under the gunwale
            m.bar(Paint::RackOrange, a[1], b[1], 0.05);
            if (1..5).contains(&i) {
                let off = (l.p(0.0, 0.05, 0.0) - l.p(0.0, 0.0, 0.0)) * side;
                let (g0, g1) = (a[2].lerp(a[1], 0.22) + off, b[2].lerp(b[1], 0.22) + off);
                let low = a[2].lerp(b[2], 0.5).lerp(a[1].lerp(b[1], 0.5), 0.6) + off;
                m.bar(ROPE, g0, low, 0.022);
                m.bar(ROPE, low, g1, 0.022);
            }
            if side > 0.0 {
                m.bar(STEEL_DARK, a[0], b[0], 0.07);
            }
            if !tarp {
                // the inside, a hair in from the skin
                let (a, b) = (st(i, side, 0.04), st(i + 1, side, 0.04));
                m.poly(HULL_IN, &[a[0], b[0], b[1]], Vec3::Z - n);
                m.poly(HULL_IN, &[a[0], b[1], a[1]], Vec3::Z - n);
                m.poly(HULL_IN, &[a[1], b[1], b[2]], -n);
                m.poly(HULL_IN, &[a[1], b[2], a[2]], -n);
            }
        }
    }
    // the transom
    let (p, q) = (st(0, -1.0, 0.0), st(0, 1.0, 0.0));
    m.poly(HULL_TOP, &[p[2], p[1], p[0], q[1], q[2]], -Vec3::X);
    m.bar(SOCK_WHITE, p[2], q[2], 0.09);
    // chocks under the keel
    for u in [0.28f32, 0.78].into_iter().filter(|_| chocks) {
        let s = len * u;
        l.cuboid(m, WOOD_DARK, s - 0.12, ct - 0.55, 0.0, s + 0.12, ct + 0.55, 0.2);
        // the cradle: a post each side and a pad in to the hull
        for side in [-1.0f32, 1.0] {
            let t = ct + side * (wid / 2.0 - 0.1);
            l.bar(m, WOOD_DARK, (s, ct + side * 0.5, 0.1), (s, t, 0.1), 0.1);
            l.bar(m, WOOD_DARK, (s, t, 0.05), (s, t, gun * 0.52), 0.1);
            l.bar(m, WOOD_DARK, (s, t, gun * 0.47), (s, ct + side * (wid / 2.0 - 0.04) * 0.7, gun * 0.36), 0.09);
        }
    }
    // the rudder on its pintles, a ring on the stem
    l.cuboid(m, SOCK_WHITE, -0.12, ct - 0.025, 0.3, 0.03, ct + 0.025, gun - 0.08);
    for z in [0.42, gun - 0.25] {
        l.cuboid(m, STEEL_DARK, -0.06, ct - 0.045, z, 0.035, ct + 0.045, z + 0.05);
    }
    m.prism(GALV, l.p(len - 0.06, ct, gun - 0.14), l.p(len + 0.03, ct, gun - 0.14), 0.05, 6);
    if tarp {
        // a cover over a ridge line from stern to bow, lashed down
        let ridge = h - 0.04;
        let edge = |i: usize, side: f32| {
            let (u, b, _) = HULL[i];
            l.p(0.02 + (len - 0.04) * u, ct + side * ((wid / 2.0 - 0.04) * b + 0.05), gun - 0.07)
        };
        let top = |i: usize| {
            let u = HULL[i].0;
            let z = gun + (ridge - gun) * (1.0 - (2.0 * u - 1.0).abs().powi(2) * 0.75);
            l.p(0.02 + (len - 0.04) * u, ct, z)
        };
        for i in 0..HULL.len() - 1 {
            for side in [-1.0f32, 1.0] {
                let paint = if side < 0.0 { TARP } else { TARP_DARK };
                m.poly(paint, &[edge(i, side), edge(i + 1, side), top(i + 1)], Vec3::Y * side + Vec3::Z);
                m.poly(paint, &[edge(i, side), top(i + 1), top(i)], Vec3::Y * side + Vec3::Z);
            }
            if i % 2 == 1 {
                let up = Vec3::Z * 0.025;
                m.bar(ROPE, edge(i, -1.0) + up, top(i) + up, 0.03);
                m.bar(ROPE, top(i) + up, edge(i, 1.0) + up, 0.03);
            }
        }
        let back = l.p(-0.02, 0.0, 0.0) - l.p(0.0, 0.0, 0.0);
        m.poly(TARP_DARK, &[edge(0, -1.0) + back, top(0) + back, edge(0, 1.0) + back], -Vec3::X);
    } else {
        // thwarts across, and the bottom boards
        for u in [0.2, 0.42, 0.64, 0.84] {
            let i = HULL.iter().rposition(|x| x.0 <= u).unwrap_or(0).min(HULL.len() - 2);
            let f = (u - HULL[i].0) / (HULL[i + 1].0 - HULL[i].0);
            let half = ((wid / 2.0 - 0.04) * (HULL[i].1 + (HULL[i + 1].1 - HULL[i].1) * f) - 0.1).max(0.1);
            let s = len * u;
            l.cuboid(m, WOOD_PALE, s - 0.13, ct - half, gun - 0.3, s + 0.13, ct + half, gun - 0.24);
        }
        l.cuboid(m, WOOD, len * 0.14, ct - wid * 0.22, 0.2, len * 0.8, ct + wid * 0.22, 0.24);
        // the boards' seams, a pair of oars lashed along the thwarts, the tiller, a bailer, lifting hooks
        for k in 1..4 {
            let t = ct - wid * 0.22 + wid * 0.44 * k as f32 / 4.0;
            l.cuboid(m, WOOD_DARK, len * 0.145, t - 0.008, 0.236, len * 0.795, t + 0.008, 0.246);
        }
        for t in [ct - 0.24, ct - 0.14] {
            l.bar(m, WOOD_PALE, (len * 0.16, t, gun - 0.21), (len * 0.72, t, gun - 0.21), 0.045);
            l.cuboid(m, WOOD_PALE, len * 0.72, t - 0.045, gun - 0.224, len * 0.72 + 0.5, t + 0.045, gun - 0.196);
        }
        l.bar(m, WOOD, (-0.02, ct, gun - 0.06), (len * 0.13, ct, gun + 0.02), 0.04);
        m.frustum(PUMP, l.p(len * 0.5, ct + wid * 0.12, 0.24), l.p(len * 0.5, ct + wid * 0.12, 0.44), 0.1, 0.13, 8);
        for u in [0.1, 0.88] {
            m.prism(GALV, l.p(len * u, ct, gun - 0.32), l.p(len * u, ct, gun + 0.04), 0.03, 5);
            m.prism(GALV, l.p(len * u - 0.02, ct, gun + 0.03), l.p(len * u + 0.02, ct, gun + 0.03), 0.07, 6);
        }
    }
}

// ---- scrap heap

/// KR-026: a crushed row of brick and render rubble: a core of mounds, stubs of wall still in courses, slabs of
/// render, bricks, beams and bars.
fn masonry_heap(m: &mut ArtMesh, ctx: &KitCtx, l: &Local) {
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let mounds = (len / 1.8).round().max(2.0) as u32;
    let r0 = (wid * 0.46).min(len / mounds as f32 * 0.8);
    for k in 0..mounds {
        let r = |salt: u32| rnd(k, salt + 40, ctx.seed);
        let s = len * (k as f32 + 0.5) / mounds as f32;
        let top = h * (0.4 + 0.42 * r(1));
        let paint = [BRICK_DARK, GRAVEL_DARK, BRICK_DARK, CONCRETE][k as usize % 4];
        m.frustum(paint, l.p(s, ct, -0.05), l.p(s + (r(2) - 0.5) * 0.4, ct + (r(3) - 0.5) * 0.5, top), r0, r0 * 0.3, 7);
        if k % 3 == 1 {
            // a stub of wall still standing in the row: courses, a render face, a broken top
            let (a, b, z) = (s - 0.7, s + 0.5, (h * (0.75 + 0.2 * r(4))).min(h - 0.06));
            let tw = ct + (r(5) - 0.5) * wid * 0.3;
            l.cuboid(m, BRICK, a, tw - 0.12, 0.0, b, tw + 0.12, z * 0.8);
            l.cuboid(m, BRICK, a, tw - 0.12, z * 0.8, a + (b - a) * 0.55, tw + 0.12, z);
            l.cuboid(m, RENDER, a + 0.06, tw - 0.14, 0.2, b - 0.2, tw - 0.118, z * 0.7);
            for c in 1..5 {
                let zc = z * 0.8 * c as f32 / 5.0;
                l.cuboid(m, BRICK_DARK, a + 0.01, tw + 0.119, zc - 0.012, b - 0.01, tw + 0.124, zc + 0.012);
            }
            l.bar(m, RUST, (a + 0.2, tw, z - 0.05), (a + 0.35, tw + 0.1, (z + 0.3).min(h - 0.02)), 0.022);
        }
    }
    let count = (len * wid * 2.5).clamp(14.0, 64.0) as u32;
    for i in 0..count {
        let r = |salt: u32| rnd(i, salt, ctx.seed);
        let (s, off) = (0.3 + (len - 0.6) * r(1), (r(2) - 0.5) * 2.0);
        let c = Vec3::new(s, ct + off * (wid / 2.0 - 0.4), 0.1 + (1.0 - off.abs()) * h * 0.5 * (0.4 + 0.6 * r(3)));
        let (yaw, pitch) = (r(4) * 3.1, (r(5) - 0.5) * 0.9);
        match (r(7) * 6.0) as u32 {
            // a slab of render, a lump of brickwork, loose bricks, a beam, a bar
            0 => loose_box(m, l, RENDER, c, Vec3::new(0.42, 0.3, 0.035), yaw, pitch),
            1 | 2 => {
                loose_box(m, l, if i % 2 == 0 { BRICK } else { BRICK_DARK }, c, Vec3::new(0.3, 0.2, 0.14), yaw, pitch)
            }
            3 => loose_box(m, l, BRICK, c, Vec3::new(0.11, 0.055, 0.035), yaw, pitch),
            4 => loose_box(m, l, WOOD_DARK, c, Vec3::new(0.75, 0.06, 0.08), yaw, pitch * 0.5),
            _ => loose_box(m, l, CONCRETE, c, Vec3::new(0.26, 0.22, 0.09), yaw, pitch),
        }
    }
}

fn scrap_heap(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    if ctx.settings.text("kind") == "masonry" {
        return masonry_heap(m, ctx, l);
    }
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    // a core, so nothing is seen through the heap
    let r = len.min(wid) * 0.42;
    for (ds, k) in [(-(len / 2.0 - r) * 0.8, 0.5), (0.0, 0.62), ((len / 2.0 - r) * 0.8, 0.45)] {
        m.frustum(RUST_DARK, l.p(cs + ds, ct, -0.05), l.p(cs + ds * 0.8, ct, h * k), r, r * 0.25, 7);
    }
    let count = (len * wid * 3.0).clamp(12.0, 48.0) as u32;
    for i in 0..count {
        let r = |salt: u32| rnd(i, salt, ctx.seed);
        // nearer the middle, higher up
        let (a, d) = (r(1) * std::f32::consts::TAU, r(2).sqrt());
        let c = Vec3::new(
            cs + a.cos() * d * (len / 2.0 - 0.45),
            ct + a.sin() * d * (wid / 2.0 - 0.45),
            0.12 + (1.0 - d) * h * 0.72 * (0.5 + 0.5 * r(3)),
        );
        let (yaw, pitch) = (r(4) * 3.1, (r(5) - 0.5) * 0.9);
        let paint = [RUST, RUST_DARK, STEEL_DARK, GALV, RUST, FADED_RED][(r(6) * 6.0) as usize % 6];
        match (r(7) * 4.0) as u32 {
            // a bent plate, a beam, a crushed drum, a wheel
            0 => loose_box(m, l, paint, c, Vec3::new(0.55, 0.38, 0.025), yaw, pitch),
            1 => loose_box(m, l, paint, c, Vec3::new(0.8, 0.07, 0.07), yaw, pitch * 0.6),
            2 => {
                let dir = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch * 0.5) * Vec3::X * 0.36;
                m.prism(
                    paint,
                    l.p(c.x - dir.x, c.y - dir.y, c.z - dir.z),
                    l.p(c.x + dir.x, c.y + dir.y, c.z + dir.z),
                    0.24,
                    7,
                );
            }
            _ => {
                let up = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch) * Vec3::Z * 0.11;
                m.prism(
                    TYRE,
                    l.p(c.x - up.x, c.y - up.y, c.z - up.z),
                    l.p(c.x + up.x, c.y + up.y, c.z + up.z),
                    0.36,
                    9,
                );
            }
        }
    }
}

// ---- headframe (KR-058)

/// A lattice tower in the box `lo..hi`: four chords, a ring and a diagonal on each face about every `bay`.
fn lattice(
    m: &mut ArtMesh,
    l: &Local,
    chord_paint: Paint,
    lace: Paint,
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
    chord: f32,
    bay: f32,
) {
    let c = chord / 2.0;
    let corners = [(lo.0 + c, lo.1 + c), (hi.0 - c, lo.1 + c), (hi.0 - c, hi.1 - c), (lo.0 + c, hi.1 - c)];
    for (s, t) in corners {
        l.cuboid(m, chord_paint, s - c, t - c, lo.2, s + c, t + c, hi.2);
    }
    let bays = ((hi.2 - lo.2) / bay).round().max(1.0) as u32;
    let step = (hi.2 - lo.2) / bays as f32;
    for b in 0..bays {
        let (z0, z1) = (lo.2 + b as f32 * step + 0.08, lo.2 + (b + 1) as f32 * step - 0.08);
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            l.bar(m, lace, (p.0, p.1, z1), (q.0, q.1, z1), chord * 0.5);
            let (from, to) = if (b + i as u32) % 2 == 0 { (p, q) } else { (q, p) };
            l.bar(m, lace, (from.0, from.1, z0), (to.0, to.1, z1 - 0.1), chord * 0.42);
        }
    }
}

/// A handrail along a line at `z`: posts about every 2 m, a top and a knee rail.
fn handrail(m: &mut ArtMesh, l: &Local, a: (f32, f32), b: (f32, f32), z: f32, h: f32) {
    let n = (((b.0 - a.0).abs() + (b.1 - a.1).abs()) / 2.0).ceil().max(1.0) as u32;
    for k in 0..=n {
        let u = k as f32 / n as f32;
        let (s, t) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
        m.prism(GALV, l.p(s, t, z - 0.04), l.p(s, t, z + h), 0.035, 5);
    }
    for u in [1.0, 0.5] {
        l.bar(m, GALV, (a.0, a.1, z + h * u - 0.03), (b.0, b.1, z + h * u - 0.03), 0.06);
    }
}

fn headframe(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, _] = ctx.size;
    let h = head_h(ctx);
    let drop = ctx.settings.num("drop_m").max(0.0);
    let legs = [HEAD_LEG_IN, len - HEAD_LEG_IN];
    let half = HEAD_LEG / 2.0;
    let deck = h - HEAD_DECK;
    let girder = deck - HEAD_GIRDER;
    let back = wid - 0.3;
    // two lattice legs by the rim's edge (the piece's -t side), each on a footing, each braced back to the ground
    // by a laced strut
    for s in legs {
        let (t0, t1) = (HEAD_LEG_T - half, HEAD_LEG_T + half);
        lattice(m, l, PUMP, STEEL_DARK, (s - half, t0, 0.2), (s + half, t1, girder + 0.08), HEAD_CHORD, 2.0);
        l.cuboid(m, STEEL_DARK, s - half - 0.2, t0 - 0.2, 0.0, s + half + 0.2, t1 + 0.2, 0.26);
        let top = (girder - 0.6).max(2.0);
        let at = |u: f32| (t1 + (back - t1) * u, top + (0.2 - top) * u);
        for ds in [-0.55, 0.55] {
            l.bar(m, PUMP, (s + ds, at(0.0).0, at(0.0).1), (s + ds, at(1.0).0, at(1.0).1), 0.28);
        }
        let rungs = (((back - t1).powi(2) + top * top).sqrt() / 1.8).round().max(2.0) as u32;
        for k in 0..rungs {
            let (a, b) = (at((k as f32 + 0.5) / rungs as f32), at((k as f32 + 1.0) / rungs as f32));
            l.bar(m, STEEL_DARK, (s - 0.55, a.0, a.1), (s + 0.55, a.0, a.1), 0.12);
            let (x0, x1) = if k % 2 == 0 { (-0.55, 0.55) } else { (0.55, -0.55) };
            if k + 1 < rungs {
                l.bar(m, STEEL_DARK, (s + x0, a.0, a.1), (s + x1, b.0, b.1), 0.1);
            }
        }
        l.cuboid(m, STEEL_DARK, s - 0.95, back - 0.4, 0.0, s + 0.95, wid, 0.24);
    }
    // three girders along the span: over the drop, at the rim's edge, over the legs; cross beams at the legs
    for t in [HEAD_OVER - 0.6, -0.4, HEAD_LEG_T] {
        l.cuboid(m, PUMP, 0.0, t - 0.25, girder, len, t + 0.25, deck - 0.1);
    }
    for s in legs {
        l.cuboid(m, PUMP, s - 0.3, HEAD_OVER - 0.6, girder + 0.1, s + 0.3, HEAD_LEG_T + 1.0, deck - 0.2);
    }
    // a truss under the girder between the legs
    let (z0, z1) = (girder - 2.4, girder);
    let (a, b) = (legs[0] + half, legs[1] - half);
    if z0 > 2.0 {
        l.bar(m, PUMP, (a, HEAD_LEG_T, z0), (b, HEAD_LEG_T, z0), 0.3);
        let bays = ((b - a) / 3.0).round().max(2.0) as u32;
        for k in 0..bays {
            let (p, q) = (a + (b - a) * k as f32 / bays as f32, a + (b - a) * (k + 1) as f32 / bays as f32);
            let (from, to) = if k % 2 == 0 { (z0, z1) } else { (z1, z0) };
            l.bar(m, STEEL_DARK, (p, HEAD_LEG_T, from), (q, HEAD_LEG_T, to), 0.2);
        }
    }
    // the walkway deck behind the sheaves, a handrail all round it, a beacon at each end
    l.cuboid(m, STEEL, 0.02, -0.7, deck - 0.15, len - 0.02, HEAD_LEG_T + 1.0, deck);
    let (f, r) = (-0.64, HEAD_LEG_T + 0.94);
    handrail(m, l, (0.06, r), (len - 0.06, r), deck, HEAD_DECK);
    handrail(m, l, (0.06, f), (len - 0.06, f), deck, HEAD_DECK);
    for s in [0.06, len - 0.06] {
        handrail(m, l, (s, f + 0.1), (s, r - 0.1), deck, HEAD_DECK);
        m.prism(BEACON, l.p(s, HEAD_OVER - 0.6, deck - 0.1 - INSET), l.p(s, HEAD_OVER - 0.6, deck + 0.25), 0.12, 6);
    }
    // four big sheaves over the drop between the front girders, two falls of cable from each down to the platform
    let zc = deck - 0.15;
    for u in [0.3, 0.43, 0.57, 0.7] {
        let s = len * u;
        l.drum(m, STEEL_DARK, s, zc, HEAD_OVER - 0.12, HEAD_OVER + 0.12, 0.9, 14);
        l.drum(m, PUMP, s, zc, HEAD_OVER - 0.17, HEAD_OVER + 0.17, 0.3, 8);
        l.bar(m, STEEL_DARK, (s, HEAD_OVER - 0.45, zc), (s, -0.3, zc), 0.2);
        for side in [-0.86, 0.86] {
            l.bar(m, WIRE, (s + side, HEAD_OVER, zc), (s + side, HEAD_OVER, -drop), 0.1);
        }
    }
    if ctx.settings.flag("counterweights") {
        // a stack in front of each leg in its guides, which run from the foot of the drop up to the girder; the
        // stacks hang high while the platform is down, so they show above the rim
        let top = head_cw_top(h);
        let (cw, ct, ch) = HEAD_CW;
        for s in legs {
            for ds in [-cw / 2.0 - 0.14, cw / 2.0 + 0.14] {
                l.cuboid(
                    m,
                    STEEL_DARK,
                    s + ds - 0.1,
                    HEAD_OVER - 0.16,
                    -drop,
                    s + ds + 0.1,
                    HEAD_OVER + 0.16,
                    girder + 0.05,
                );
            }
            let (t0, t1) = (HEAD_OVER - ct / 2.0, HEAD_OVER + ct / 2.0);
            l.cuboid(m, STEEL_DARK, s - cw / 2.0, t0, top - ch, s + cw / 2.0, t1, top);
            for k in 0..4 {
                let z = top - ch + 0.35 + k as f32 * 1.2;
                l.cuboid(m, PUMP, s - cw / 2.0 - INSET, t0 - INSET, z, s + cw / 2.0 + INSET, t1 + INSET, z + 0.4);
            }
            l.drum(m, STEEL_DARK, s, zc - 0.3, HEAD_OVER - 0.1, HEAD_OVER + 0.1, 0.5, 10);
            l.bar(m, WIRE, (s, HEAD_OVER, top - 0.02), (s, HEAD_OVER, zc - 0.3), 0.1);
        }
    }
}

// ---- call post (KR-059)

fn call_post(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    l.cuboid(m, STEEL_DARK, cs - 0.13, ct - 0.13, 0.0, cs + 0.13, ct + 0.13, 0.05);
    m.prism(GALV, l.p(cs, ct, 0.03), l.p(cs, ct, h - 0.24), 0.045, 8);
    // the call box on the -t face: a button, a speaker grille
    let (z0, z1) = (h * 0.46, h * 0.46 + 0.4);
    l.cuboid(m, PUMP, cs - 0.12, ct - 0.14, z0, cs + 0.12, ct + 0.06, z1);
    l.cuboid(m, BOOM_RED, cs - 0.045, ct - 0.165, z0 + 0.07, cs + 0.045, ct - 0.13, z0 + 0.16);
    l.cuboid(m, STEEL_DARK, cs - 0.08, ct - 0.152, z0 + 0.22, cs + 0.08, ct - 0.13, z0 + 0.34);
    // the beacon on top, lit or not
    let lamp = if ctx.settings.flag("lit") { BEACON } else { BEACON_OFF };
    m.prism(STEEL_DARK, l.p(cs, ct, h - 0.26), l.p(cs, ct, h - 0.2), 0.09, 8);
    m.prism(lamp, l.p(cs, ct, h - 0.2 - INSET), l.p(cs, ct, h - 0.04), 0.07, 8);
    m.prism(STEEL_DARK, l.p(cs, ct, h - 0.04 - INSET), l.p(cs, ct, h), 0.085, 8);
    if ctx.settings.text("sound") == "bell" {
        m.prism(BELL, l.p(cs, ct - 0.19, h - 0.52), l.p(cs, ct - 0.11, h - 0.52), 0.1, 10);
        l.bar(m, STEEL_DARK, (cs, ct - 0.11, h - 0.52), (cs, ct, h - 0.52), 0.035);
    } else {
        m.frustum(BELL, l.p(cs, ct - 0.04, h - 0.5), l.p(cs, ct - 0.2, h - 0.46), 0.035, 0.1, 8);
    }
}

// ---- aircraft tug (KR-049)

fn aircraft_tug(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let bogged = ctx.settings.flag("bogged");
    let f = Tilt { l, roll: if bogged { 0.07 } else { 0.0 }, t0: wid / 2.0, sink: if bogged { TUG_SINK } else { 0.0 } };
    let ct = wid / 2.0;
    let body = len - TUG_BAR;
    // a low slab of a tractor: the body, a ballast block on its tail, a hood at the front
    f.bx(m, PUMP, (0.25, 0.12, 0.32), (body, wid - 0.12, TUG_BODY));
    f.bx(m, STEEL_DARK, (0.0, 0.2, 0.3), (0.3, wid - 0.2, TUG_BODY - 0.12));
    f.bx(m, PUMP, (body - 1.1, 0.2, TUG_BODY - 0.02), (body - 0.08, wid - 0.2, TUG_BODY + 0.2));
    f.bx(m, STEEL_DARK, (0.6, -0.008, 0.5), (body - 0.3, wid + 0.008, 0.58));
    for (s, r) in [(0.85, TUG_WHEEL), (body - 0.75, TUG_WHEEL)] {
        for (t0, t1) in [(0.0, 0.3), (wid - 0.3, wid)] {
            f.rod(m, TYRE, (s, t0 - 0.02, r), (s, t1 + 0.02, r), r, 10);
        }
    }
    // a rim and a hub cap on each wheel
    for s in [0.85, body - 0.75] {
        for (t, sg) in [(-0.02, -1.0), (wid + 0.02, 1.0)] {
            f.rod(m, STEEL, (s, t - sg * 0.01, TUG_WHEEL), (s, t + sg * 0.022, TUG_WHEEL), TUG_WHEEL * 0.56, 8);
            f.rod(m, STEEL_DARK, (s, t, TUG_WHEEL), (s, t + sg * 0.034, TUG_WHEEL), TUG_WHEEL * 0.2, 6);
        }
    }
    // a hazard band and two lamps across the ballast's tail; a grille and two lamps on the nose
    for k in 0..6 {
        let at = |i: u32| 0.3 + (wid - 0.6) * i as f32 / 6.0;
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        f.bx(m, paint, (-0.012, at(k), 0.4), (0.01, at(k + 1), 0.58));
    }
    for t in [0.21, wid - 0.37] {
        f.bx(m, Paint::TailRed, (-0.02, t, 0.62), (0.01, t + 0.16, 0.72));
    }
    for k in 0..4 {
        let z = 0.42 + (TUG_BODY - 0.56) * k as f32 / 4.0;
        let g = (ct - 0.4).clamp(0.15, 0.45);
        f.bx(m, STEEL_DARK, (body - 0.006, ct - g, z), (body + 0.012, ct + g, z + (TUG_BODY - 0.56) / 8.0));
    }
    for t in [0.16, wid - 0.36] {
        f.bx(m, LAMP, (body - 0.006, t, TUG_BODY - 0.3), (body + 0.03, t + 0.2, TUG_BODY - 0.14));
    }
    // a mirror on a stalk each side of the seat, a number plate on each flank
    for (t, sg) in [(0.14, -1.0), (wid - 0.14, 1.0)] {
        f.bar(m, STEEL_DARK, (body - 1.0, t, TUG_BODY + 0.18), (body - 0.95, t + sg * 0.12, TUG_BODY + 0.62), 0.03);
        f.bx(
            m,
            STEEL_DARK,
            (body - 0.97, t + sg * 0.12 - 0.07, TUG_BODY + 0.58),
            (body - 0.93, t + sg * 0.12 + 0.07, TUG_BODY + 0.8),
        );
        let (a, b) = (t - 0.02 - sg * 0.006, t - 0.02 + sg * 0.03);
        f.bx(m, SOCK_WHITE, (1.3, a.min(b), TUG_BODY - 0.3), (1.75, a.max(b), TUG_BODY - 0.1));
    }
    // the open seat, the wheel on its column, a roll hoop with a beacon
    let seat = body - 1.75;
    f.bx(m, STEEL_DARK, (seat, ct - 0.3, TUG_BODY - 0.01), (seat + 0.5, ct + 0.3, TUG_BODY + 0.1));
    f.bx(m, STEEL_DARK, (seat - 0.05, ct - 0.3, TUG_BODY + 0.08), (seat + 0.08, ct + 0.3, TUG_BODY + 0.55));
    f.bar(m, STEEL_DARK, (seat + 0.75, ct, TUG_BODY + 0.18), (seat + 0.55, ct, TUG_BODY + 0.52), 0.05);
    f.rod(m, STEEL_DARK, (seat + 0.52, ct, TUG_BODY + 0.5), (seat + 0.57, ct, TUG_BODY + 0.55), 0.17, 8);
    for t in [0.2, wid - 0.2] {
        f.bar(m, GALV, (seat - 0.2, t, TUG_BODY - 0.05), (seat - 0.2, t, h - 0.1), 0.07);
    }
    f.bar(m, GALV, (seat - 0.2, 0.2, h - 0.1), (seat - 0.2, wid - 0.2, h - 0.1), 0.07);
    f.rod(m, BEACON, (seat - 0.2, ct, h - 0.07), (seat - 0.2, ct, h), 0.06, 6);
    // the tow bar out of the front, a ring at its end
    f.bar(m, STEEL, (body - 0.1, ct, 0.5), (len - 0.12, ct, 0.38), 0.09);
    f.rod(m, STEEL, (len - 0.12, ct, 0.32), (len - 0.12, ct, 0.44), 0.11, 8);
    if bogged {
        // snow heaped where the wheels dug in, and over the tail
        for (s, t) in [(0.85, 0.1), (0.85, wid - 0.1), (body - 0.75, 0.1), (body - 0.75, wid - 0.1)] {
            let side = if t < ct { -0.25 } else { 0.25 };
            m.frustum(SNOW, l.p(s, t + side, -0.05), l.p(s + 0.1, t + side * 0.6, 0.3), 0.75, 0.2, 7);
        }
        m.frustum(SNOW_SHADE, l.p(-0.1, ct, -0.05), l.p(0.1, ct, 0.38), 1.0, 0.3, 7);
    }
}

// ---- air drop pallet (KR-052)

fn air_drop_pallet(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let burst = ctx.settings.flag("burst");
    let (cs, ct) = (len / 2.0, wid / 2.0);
    // the crushed pad, the pallet on it
    l.cuboid(m, SACK_DARK, 0.0, 0.06, -0.03, len, wid - 0.06, PAD - 0.05);
    l.cuboid(m, SACK, 0.07, 0.0, 0.0, len - 0.07, wid, PAD);
    l.cuboid(m, WOOD, 0.12, 0.12, PAD - 0.02, len - 0.12, wid - 0.12, PAD + 0.13);
    let base = PAD + 0.13;
    let layers = if burst { 1 } else { 2 };
    let lh = (h - base - 0.03) / 2.0;
    let (ps, pt) = ((len - 0.36) / 2.0, (wid - 0.36) / 2.0);
    for k in 0..layers {
        for i in 0..2u32 {
            for j in 0..2u32 {
                let id = k * 4 + i * 2 + j;
                if burst && id == 3 {
                    continue;
                }
                let (s, t, z) = (0.18 + i as f32 * ps, 0.18 + j as f32 * pt, base + k as f32 * lh - 0.01);
                let g = 0.02 + 0.03 * rnd(id, 1, ctx.seed);
                let paint = if id % 3 == 0 { CRATE_GREEN } else { WOOD_PALE };
                l.cuboid(m, paint, s + g, t + g, z, s + ps - g, t + pt - g, z + lh - 0.004 * id as f32);
            }
        }
    }
    if burst {
        // the top layer thrown off round the pallet, one box split open
        for i in 0..5u32 {
            let r = |salt: u32| rnd(i, salt + 10, ctx.seed);
            let a = r(1) * std::f32::consts::TAU;
            let d = len.max(wid) * 0.5 + 0.6 + 1.1 * r(2);
            let c = Vec3::new(cs + a.cos() * d, ct + a.sin() * d, lh * 0.42 + 0.01 * i as f32);
            let paint = if i % 3 == 0 { CRATE_GREEN } else { WOOD_PALE };
            if i == 0 {
                loose_box(
                    m,
                    l,
                    paint,
                    c - Vec3::Z * (lh * 0.42 - 0.03),
                    Vec3::new(ps * 0.48, pt * 0.48, 0.02),
                    r(3) * 3.0,
                    0.0,
                );
                loose_box(
                    m,
                    l,
                    paint,
                    c + Vec3::new(0.2, 0.5, 0.0),
                    Vec3::new(ps * 0.48, 0.02, lh * 0.4),
                    r(3) * 3.0 + 0.4,
                    0.3,
                );
            } else {
                loose_box(m, l, paint, c, Vec3::new(ps * 0.46, pt * 0.46, lh * 0.42), r(3) * 3.0, (r(4) - 0.5) * 0.3);
            }
        }
    } else {
        // straps over the load
        for u in [0.3, 0.7] {
            let s = len * u;
            l.cuboid(m, PUMP, s - 0.04, 0.16, base - 0.02, s + 0.04, wid - 0.16, h);
        }
    }
    if ctx.settings.flag("chute") {
        // the parachute frozen stiff across the ice past the -s end, its lines back to the load
        let apex = Vec3::new(-CHUTE_NEAR, ct, 0.05);
        let gores = 8;
        let rim = |k: u32, lift: f32| {
            let a = (k as f32 / gores as f32 - 0.5) * 1.9;
            let reach = CHUTE_REACH * (0.82 + 0.18 * rnd(k, 20, ctx.seed));
            l.p(apex.x - a.cos() * reach, apex.y + a.sin() * reach, 0.03 + lift)
        };
        let top = l.p(apex.x, apex.y, apex.z);
        for k in 0..gores {
            // each gore a stiff fold: a ridge down its middle
            let (a, b) = (rim(k, 0.0), rim(k + 1, 0.0));
            let fold = 0.18 + 0.3 * rnd(k, 21, ctx.seed);
            let mid = (a + b) / 2.0 + Vec3::Z * fold;
            let ridge = top.lerp(mid, 0.55) + Vec3::Z * fold * 0.4;
            let paint = if k % 2 == 0 { SOCK_ORANGE } else { SOCK_WHITE };
            m.poly(paint, &[top, a, ridge], Vec3::Z);
            m.poly(paint, &[a, mid, ridge], Vec3::Z);
            m.poly(paint, &[top, ridge, b], Vec3::Z);
            m.poly(paint, &[ridge, mid, b], Vec3::Z);
        }
        for t in [0.2, wid - 0.2] {
            l.bar(m, ROPE, (0.14, t, base + 0.1), (apex.x, apex.y, apex.z + 0.02), 0.02);
        }
    }
}
