//! Kit pieces drafted from `design/maps/KIT_REQUESTS.md` (schemas: `assets/data/kit/drafts.ron`). A draft shows on
//! kit sheets; a map uses it once the user has approved its picture (DIRECTION_LOG 64, 71-72).
//!
//! The trim rule (`design/maps/KIT_LIFT_SOURCES.md`): no trim shares a plane with the body it sits on or with other
//! trim. Backs are sunk 2-5 cm into the body at distinct depths, ends inset about 1.2 cm.

use super::paints::*;
use super::{KitArt, KitBuild, KitOut, LightKind, LightSpot};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use std::f32::consts::TAU;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::{drift_board_m, snow_pit_m, watchtower_m};

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("watchtower", watchtower),
        code("fuel_bladder", fuel_bladder),
        code("windsock", windsock),
        code("survey_tripod", survey_tripod),
        code("frame_wreck", frame_wreck),
        code("machine_wreck", machine_wreck),
        code("snow_pit", snow_pit),
        code("brine_hummock", brine_hummock),
        code("fence_drift_board", fence_drift_board),
        code("sheet_snow", sheet_snow),
    ]
}

/// The ends' inset and the first trim depth of the trim rule (m).
const INSET: f32 = 0.012;

/// How far a flat mark (a stain, a bare patch) lies over the ground (m).
const DECAL_Z: f32 = 0.02;

/// A 0..1 value from a piece's seed and a counter.
fn rnd(seed: u32, i: u32) -> f32 {
    hash01(i as f32 * 1.37 + 0.11, (seed % 9973) as f32 * 0.071, seed ^ i.wrapping_mul(2_654_435_761))
}

/// What lies on the ground here: snow where the map has snow, dirt elsewhere.
fn ground_paints(ctx: &KitCtx) -> (Paint, Paint) {
    if ctx.env.snow_m > 0.0 { (SNOW, SNOW_SHADE) } else { (DIRT, DIRT_DARK) }
}

/// A ring of `sides` points round (`cs`, `ct`) at height `z`: an ellipse (`power` 2) or a rounded box (4 and up).
/// `wobble` moves each point in or out by up to that share, the same way on every ring of one seed.
#[allow(clippy::too_many_arguments)]
fn ring(
    l: &Local,
    cs: f32,
    ct: f32,
    rs: f32,
    rt: f32,
    z: f32,
    sides: u32,
    power: f32,
    wobble: f32,
    seed: u32,
) -> Vec<Vec3> {
    (0..sides)
        .map(|i| {
            let a = i as f32 / sides as f32 * TAU;
            let (c, s) = (a.cos(), a.sin());
            let k = (c.abs().powf(power) + s.abs().powf(power)).powf(-1.0 / power);
            let k = k * (1.0 + wobble * (rnd(seed, i) * 2.0 - 1.0));
            l.p(cs + c * k * rs, ct + s * k * rt, z)
        })
        .collect()
}

/// The skin between rings (bottom to top, each the same number of points), in triangles, and a cap on the last.
/// `paint(band, side)` picks each face's paint.
fn loft(m: &mut ArtMesh, rings: &[Vec<Vec3>], paint: &dyn Fn(usize, usize) -> Paint) {
    let n = rings[0].len();
    let mid = rings.iter().flatten().copied().sum::<Vec3>() / (rings.len() * n) as f32;
    for (b, pair) in rings.windows(2).enumerate() {
        for i in 0..n {
            let j = (i + 1) % n;
            let p = paint(b, i);
            for tri in [[pair[0][i], pair[0][j], pair[1][j]], [pair[0][i], pair[1][j], pair[1][i]]] {
                let c = (tri[0] + tri[1] + tri[2]) / 3.0;
                let nrm = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                m.poly(p, &tri, if nrm.dot(c - mid) < 0.0 { -nrm } else { nrm });
            }
        }
    }
    let top = rings.last().unwrap();
    let c = top.iter().copied().sum::<Vec3>() / n as f32;
    for i in 0..n {
        let tri = [c, top[i], top[(i + 1) % n]];
        let nrm = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
        m.poly(paint(rings.len() - 1, i), &tri, if nrm.z < 0.0 { -nrm } else { nrm });
    }
}

/// A mound: a lofted heap from the ground (a little under it) to `h`, `sides` round, in the given paints.
#[allow(clippy::too_many_arguments)]
fn mound(
    m: &mut ArtMesh,
    l: &Local,
    c: (f32, f32),
    r: (f32, f32),
    h: f32,
    sides: u32,
    wobble: f32,
    seed: u32,
    paint: &dyn Fn(usize, usize) -> Paint,
) {
    let levels = [(-0.03, 1.0), (0.3, 0.86), (0.62, 0.62), (0.88, 0.34), (1.0, 0.12)];
    let rings: Vec<Vec<Vec3>> = levels
        .iter()
        .map(|&(z, k)| ring(l, c.0, c.1, r.0 * k, r.1 * k, if z < 0.0 { z } else { z * h }, sides, 2.0, wobble, seed))
        .collect();
    loft(m, &rings, paint);
}

/// A ladder between two points, `w` wide across `t`.
fn ladder(m: &mut ArtMesh, l: &Local, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32, step: f32) {
    for dt in [-w / 2.0, w / 2.0] {
        l.bar(m, paint, (a.0, a.1 + dt, a.2), (b.0, b.1 + dt, b.2), 0.05);
    }
    let len = Vec3::new(b.0 - a.0, b.1 - a.1, b.2 - a.2).length();
    let n = (len / step).floor() as u32;
    for i in 1..n {
        let k = i as f32 * step / len;
        let (s, t, z) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k);
        l.bar(m, paint, (s, t - w / 2.0 + INSET, z), (s, t + w / 2.0 - INSET, z), 0.035);
    }
}

// ---- watchtower (KR-005)

fn watchtower(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use watchtower_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let f = (h - CAB_H).max(1.0);
    let c = LEG / 2.0;
    // legs (into the floor, so no face ends on it), ring beams and cross braces a bay apart
    let legs = [(0.0, 0.0), (len - LEG, 0.0), (len - LEG, wid - LEG), (0.0, wid - LEG)];
    for (s, t) in legs {
        l.cuboid(m, STEEL, s, t, 0.0, s + LEG, t + LEG, f + 0.04);
    }
    let bays = (f / 3.0).round().max(1.0) as u32;
    let bay = (f - 0.3) / bays as f32;
    let corners = [(c, c), (len - c, c), (len - c, wid - c), (c, wid - c)];
    for b in 0..bays {
        let (z0, z1) = (0.3 + b as f32 * bay, 0.3 + (b + 1) as f32 * bay);
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            l.bar(m, STEEL_DARK, (p.0, p.1, z0), (q.0, q.1, z0), 0.09);
            // the ladder's side keeps its lower bay open
            if !(i == 0 && b == 0) {
                l.bar(m, STEEL_DARK, (p.0, p.1, z0 + 0.1), (q.0, q.1, z1 - 0.1), 0.06);
                l.bar(m, STEEL_DARK, (q.0, q.1, z0 + 0.1), (p.0, p.1, z1 - 0.1), 0.06);
            }
        }
    }
    ladder(m, l, GALV, (len / 2.0, 0.55, 0.0), (len / 2.0, 0.55, f - 0.02), 0.5, 0.42);
    // the cab: a floor a little wider than the legs, corner posts, walls
    l.cuboid(m, WOOD_DARK, -0.04, -0.04, f, len + 0.04, wid + 0.04, f + FLOOR);
    let (z0, top) = (f + 0.06, h - ROOF + 0.03);
    let blind = ctx.settings.text("blind_sides").to_ascii_lowercase();
    let glass = ctx.settings.flag("windows");
    // each side: its letter, and its wall as (s0, t0, s1, t1); `along_s` says which way it runs
    let sides = [
        ('s', (0.0, 0.0, len, WALL), true),
        ('n', (0.0, wid - WALL, len, wid), true),
        ('w', (0.0, WALL, WALL, wid - WALL), false),
        ('e', (len - WALL, WALL, len, wid - WALL), false),
    ];
    for (letter, (s0, t0, s1, t1), along_s) in sides {
        // a box on this wall: `a..b` along it, `d0..d1` through it measured from its outer face inward
        let outer_low = matches!(letter, 's' | 'w');
        let on = |m: &mut ArtMesh, paint: Paint, a: f32, b: f32, d0: f32, d1: f32, za: f32, zb: f32| {
            let (lo, hi) = if outer_low { (d0, d1) } else { (-d1, -d0) };
            let face = match letter {
                's' => 0.0,
                'n' => wid,
                'w' => 0.0,
                _ => len,
            };
            if along_s {
                l.cuboid(m, paint, a, face + lo, za, b, face + hi, zb);
            } else {
                l.cuboid(m, paint, face + lo, a, za, face + hi, b, zb);
            }
        };
        let (a, b) = if along_s { (s0, s1) } else { (t0, t1) };
        if blind.contains(letter) {
            l.cuboid(m, CAB, s0, t0, z0, s1, t1, top);
            // two shutters over where the window would be, proud of the wall and sunk into it
            let mid = (a + b) / 2.0;
            for (p, q) in [(a + 0.3, mid - 0.05), (mid + 0.05, b - 0.3)] {
                on(m, SHUTTER, p, q, -0.03, 0.03, f + SILL - 0.06, f + HEAD + 0.06);
                for k in 1..4 {
                    let z = f + SILL + (HEAD - SILL) * k as f32 / 4.0;
                    on(m, STEEL_DARK, p + INSET, q - INSET, -0.045, 0.02, z - 0.025, z + 0.025);
                }
            }
        } else {
            l.cuboid(m, CAB, s0, t0, z0, s1, t1, f + SILL);
            l.cuboid(m, CAB, s0, t0, f + HEAD, s1, t1, top);
            for (p, q) in [(a, a + 0.14), (b - 0.14, b)] {
                on(m, CAB, p, q, 0.0, WALL, f + SILL, f + HEAD);
            }
            let mid = (a + b) / 2.0;
            on(m, CAB_TRIM, mid - 0.035, mid + 0.035, -0.01, WALL + 0.01, f + SILL - 0.01, f + HEAD + 0.01);
            if glass {
                on(m, GLASS, a + 0.1, b - 0.1, 0.03, 0.05, f + SILL - 0.02, f + HEAD + 0.02);
            }
        }
        // a pale band under the sill line, all round
        on(m, CAB_TRIM, a + INSET, b - INSET, -0.02, 0.02, f + 0.45, f + 0.57);
    }
    l.cuboid(m, STEEL_DARK, -0.15, -0.15, h - ROOF, len + 0.15, wid + 0.15, h);
    l.cuboid(m, STEEL, -0.2, -0.2, h - ROOF + 0.03, len + 0.2, wid + 0.2, h - 0.04);
    if ctx.settings.flag("lamp") {
        // under the roof's south-east corner, looking down the legs
        l.bar(m, STEEL_DARK, (len + 0.05, -0.05, h - ROOF - 0.02), (len + 0.3, -0.3, h - ROOF - 0.22), 0.06);
        l.cuboid(m, STEEL_DARK, len + 0.18, -0.46, h - ROOF - 0.42, len + 0.46, -0.18, h - ROOF - 0.18);
        l.cuboid(m, LAMP, len + 0.21, -0.43, h - ROOF - 0.45, len + 0.43, -0.21, h - ROOF - 0.4);
        out.lights.push(LightSpot {
            pos: l.p(len + 0.32, -0.32, h - ROOF - 0.5),
            color: "warm",
            range_m: 18.0,
            kind: LightKind::Street,
        });
    }
}

// ---- fuel bladder (KR-051)

fn fuel_bladder(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (heap, _) = ground_paints(ctx);
    let pump = ctx.settings.flag("pump");
    // the berm round it (a little into the ground) and the sheet inside
    let (bw, bh) = (0.32, 0.26f32.min(h * 0.4));
    l.cuboid(m, heap, 0.0, 0.0, -0.03, len, bw, bh);
    l.cuboid(m, heap, 0.0, wid - bw, -0.03, len, wid, bh);
    l.cuboid(m, heap, 0.0, bw, -0.03, bw, wid - bw, bh);
    l.cuboid(m, heap, len - bw, bw, -0.03, len, wid - bw, bh);
    l.cuboid(m, GROUND_SHEET, bw - 0.1, bw - 0.1, 0.0, len - bw + 0.1, wid - bw + 0.1, 0.05);
    // the pillow
    let end = if pump { len - bw - 1.25 } else { len - bw - 0.15 };
    let (s0, t0, t1) = (bw + 0.15, bw + 0.15, wid - bw - 0.15);
    let (cs, ct, rs, rt) = ((s0 + end) / 2.0, (t0 + t1) / 2.0, (end - s0) / 2.0, (t1 - t0) / 2.0);
    let top = (h - 0.12) * (0.5 + 0.5 * ctx.settings.num("fill"));
    let levels = [(0.04, 0.9), (0.3, 1.0), (0.62, 0.97), (0.86, 0.84), (1.0, 0.55)];
    let rings: Vec<Vec<Vec3>> = levels
        .iter()
        .map(|&(z, k)| ring(l, cs, ct, rs * k, rt * k, 0.04 + (top - 0.04) * z, 16, 5.0, 0.0, 0))
        .collect();
    loft(m, &rings, &|band, _| if band == 1 { RUBBER_SHEEN } else { RUBBER });
    // the filler cap, and the lashing eyes along the long sides
    m.prism(GALV, l.p(cs, ct, top - 0.04), l.p(cs, ct, top + 0.09), 0.16, 8);
    m.prism(PUMP, l.p(cs, ct, top + 0.05), l.p(cs, ct, top + 0.12), 0.09, 8);
    if pump {
        let ps = end + 0.3;
        l.cuboid(m, STEEL_DARK, ps, ct - 0.34, 0.05 - 0.02, ps + 0.75, ct + 0.34, 0.13);
        l.cuboid(m, PUMP, ps + 0.06, ct - 0.26, 0.11, ps + 0.69, ct + 0.26, 0.6f32.min(h - 0.1));
        l.cuboid(m, STEEL_DARK, ps + 0.06 + INSET, ct - 0.29, 0.3, ps + 0.4, ct + 0.29, 0.42);
        // one hose to the bladder, one over the berm and away
        l.bar(m, HOSE, (ps + 0.1, ct, 0.28), (end - rs * 0.12, ct, 0.2), 0.09);
        l.bar(m, HOSE, (ps + 0.5, ct + 0.2, 0.3), (ps + 0.62, wid - bw / 2.0, bh + 0.05), 0.09);
        l.bar(m, HOSE, (ps + 0.62, wid - bw / 2.0, bh + 0.05), (ps + 0.7, wid - 0.02, 0.06), 0.09);
    }
}

// ---- windsock (KR-016)

fn windsock(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    m.prism(STEEL_DARK, l.p(cs, ct, 0.0), l.p(cs, ct, 0.12), 0.14, 8);
    m.prism(GALV, l.p(cs, ct, 0.05), l.p(cs, ct, h), 0.05, 8);
    // the swivel arm and the hoop, then the sock in bands, drooping as it goes
    let z = h - 0.4;
    // along its own +s, or down the map's wind (KR-010 `wind: map`)
    let (ws, wc) = ctx.wind_deg.to_radians().sin_cos();
    l.bar(m, STEEL_DARK, (cs, ct, z), (cs + 0.3 * wc, ct + 0.3 * ws, z), 0.04);
    let limp = ctx.settings.num("limp");
    let bands = if ctx.settings.flag("torn") { 3 } else { 5 };
    let (mut p, mut r) = (Vec3::new(cs + 0.28 * wc, ct + 0.28 * ws, z), 0.24);
    for i in 0..bands {
        let droop = (limp * 1.45 * (0.35 + 0.65 * (i as f32 + 1.0) / 5.0)).min(1.5);
        let d = Vec3::new(droop.cos() * wc, droop.cos() * ws, -droop.sin());
        let q = p + d * 0.42;
        let r1 = r - 0.028;
        let paint = if i % 2 == 0 { SOCK_ORANGE } else { SOCK_WHITE };
        // each band starts a little inside the last, so no two caps share a plane
        m.frustum(paint, l.p(p.x - d.x * 0.03, p.y - d.y * 0.03, p.z - d.z * 0.03), l.p(q.x, q.y, q.z), r, r1, 8);
        (p, r) = (q, r1);
    }
    if ctx.settings.flag("lit") {
        m.prism(LAMP, l.p(cs, ct, h - 0.02), l.p(cs, ct, h + 0.1), 0.07, 6);
        out.lights.push(LightSpot { pos: l.p(cs, ct, h + 0.1), color: "red", range_m: 8.0, kind: LightKind::Beacon });
    }
}

// ---- survey tripod (KR-054)

fn survey_tripod(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let kind = ctx.settings.text("kind");
    let apex = h - 0.25;
    let (leg, pad) = if kind == "level" { (0.05, 0.1) } else { (0.09, 0.18) };
    for i in 0..3 {
        let a = TAU * (i as f32 / 3.0) + 0.5;
        let (fs, ft) = (cs + a.cos() * (len / 2.0 - 0.15), ct + a.sin() * (wid / 2.0 - 0.15));
        l.bar(m, STEEL, (fs, ft, 0.03), (cs + a.cos() * 0.06, ct + a.sin() * 0.06, apex), leg);
        m.prism(STEEL_DARK, l.p(fs, ft, 0.0), l.p(fs, ft, 0.05), pad, 6);
        if kind != "level" {
            // a tie to the next leg, a third of the way up
            let b = TAU * ((i + 1) as f32 / 3.0) + 0.5;
            let k = 0.66;
            let at = |a: f32| {
                (cs + a.cos() * (len / 2.0 - 0.15) * k, ct + a.sin() * (wid / 2.0 - 0.15) * k, apex * (1.0 - k))
            };
            l.bar(m, STEEL_DARK, at(a), at(b), 0.045);
        }
    }
    m.prism(STEEL_DARK, l.p(cs, ct, apex - 0.1), l.p(cs, ct, apex + 0.12), 0.13, 8);
    if kind == "level" {
        // the instrument on its head
        l.cuboid(m, PUMP, cs - 0.14, ct - 0.1, apex + 0.1, cs + 0.14, ct + 0.1, apex + 0.25);
        m.prism(STEEL_DARK, l.p(cs + 0.12, ct, apex + 0.175), l.p(cs + 0.24, ct, apex + 0.175), 0.05, 8);
        return;
    }
    // the hole in the ice: a rim of chips and the dark water
    let (heap, shade) = ground_paints(ctx);
    m.frustum(shade, l.p(cs, ct, -0.02), l.p(cs, ct, 0.12), 0.62, 0.46, 10);
    m.frustum(heap, l.p(cs, ct, 0.02), l.p(cs, ct, 0.15), 0.5, 0.4, 10);
    m.prism(PIT, l.p(cs, ct, 0.06), l.p(cs, ct, 0.158), 0.33, 10);
    if kind == "drill" {
        l.cuboid(m, PUMP, cs - 0.17, ct - 0.17, apex - 0.62, cs + 0.17, ct + 0.17, apex - 0.16);
        m.prism(STEEL_DARK, l.p(cs, ct, 0.12), l.p(cs, ct, apex - 0.6), 0.055, 8);
        m.prism(GALV, l.p(cs, ct, 0.5), l.p(cs, ct, 0.74), 0.1, 8);
    } else {
        // a sheave under the head, the cable down the hole and to the winch on the first leg
        let a = 0.5f32;
        let k = 0.72;
        let (ws, wt, wz) =
            (cs + a.cos() * (len / 2.0 - 0.15) * k, ct + a.sin() * (wid / 2.0 - 0.15) * k, apex * (1.0 - k) + 0.1);
        l.drum(m, STEEL_DARK, cs, apex - 0.3, ct - 0.04, ct + 0.04, 0.14, 10);
        l.bar(m, STEEL_DARK, (cs, ct, 0.14), (cs, ct, apex - 0.3), 0.025);
        l.bar(m, STEEL_DARK, (cs + 0.08, ct, apex - 0.28), (ws, wt, wz), 0.025);
        l.cuboid(m, PUMP, ws - 0.2, wt - 0.18, wz - 0.16, ws + 0.2, wt + 0.18, wz + 0.16);
        l.drum(m, STEEL_DARK, ws, wz, wt - 0.24, wt + 0.24, 0.11, 8);
        l.bar(m, GALV, (ws, wt + 0.24, wz), (ws + 0.16, wt + 0.3, wz + 0.16), 0.03);
    }
}

// ---- frame wreck (KR-006)

fn frame_wreck(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid * 0.56;
    let (heap, shade) = ground_paints(ctx);
    let drift = ctx.settings.num("drift");
    let limb = 0.11;
    if ctx.settings.text("pose") == "sitting" {
        // its back at s = 0, legs out along +s, head down on its chest
        let (ks, kz) = (len / 1.1, h / 1.2);
        l.cuboid(m, HULL_DARK, 0.06 * ks, ct - 0.17, 0.02, 0.36 * ks, ct + 0.17, 0.26 * kz);
        m.hexa(HULL_GREY, slab(l, (0.02 * ks, 0.24 * kz), (0.16 * ks, 0.84 * kz), 0.3 * ks, ct, 0.46));
        m.hexa(HULL_DARK, slab(l, (0.07 * ks, 0.5 * kz), (0.15 * ks, 0.76 * kz), 0.345 * ks, ct, 0.3));
        m.hexa(HULL_GREY, slab(l, (0.2 * ks, 0.84 * kz), (0.34 * ks, 1.08 * kz), 0.22 * ks, ct, 0.24));
        m.hexa(EYE_DEAD, slab(l, (0.33 * ks, 0.9 * kz), (0.39 * ks, 1.0 * kz), 0.14 * ks, ct, 0.18));
        for side in [-1.0f32, 1.0] {
            let t = ct + side * 0.13;
            l.bar(m, HULL_GREY, (0.3 * ks, t, 0.16 * kz), (0.72 * ks, t + side * 0.04, 0.13), limb + 0.02);
            l.bar(m, HULL_DARK, (0.72 * ks, t + side * 0.04, 0.13), (1.02 * ks, t + side * 0.07, 0.09), limb);
            l.cuboid(
                m,
                HULL_GREY,
                0.98 * ks,
                t + side * 0.07 - 0.07,
                0.0,
                1.08 * ks,
                t + side * 0.07 + 0.07,
                0.24 * kz,
            );
            // arms: one in its lap, one fallen to the ground
            let ta = ct + side * 0.29;
            l.bar(m, HULL_GREY, (0.14 * ks, ta, 0.78 * kz), (0.22 * ks, ta, 0.42 * kz), limb);
            let hand = if side < 0.0 { (0.5 * ks, ta + 0.05, 0.3 * kz) } else { (0.52 * ks, ta + 0.08, 0.06) };
            l.bar(m, HULL_DARK, (0.22 * ks, ta, 0.42 * kz), hand, limb - 0.02);
        }
        if ctx.settings.flag("pack") {
            l.cuboid(m, PACK, 0.5 * ks, 0.02, 0.0, 0.92 * ks, 0.26, 0.4 * kz);
            l.cuboid(m, PACK_DARK, 0.5 * ks + INSET, -0.01, 0.12 * kz, 0.92 * ks - INSET, 0.05, 0.3 * kz);
        }
        if drift > 0.02 {
            mound(
                m,
                l,
                (0.62 * ks, ct + 0.05),
                (0.52 * ks, wid * 0.42),
                0.1 + 0.3 * kz * drift,
                8,
                0.12,
                ctx.seed,
                &|b, _| {
                    if b == 0 { shade } else { heap }
                },
            );
        }
        return;
    }
    // lying on its back along s, head at the far end
    let (ks, kz) = (len / 1.9, h / 0.5);
    let z = 0.04;
    l.cuboid(m, HULL_DARK, 0.78 * ks, ct - 0.17, z - 0.015, 1.02 * ks, ct + 0.17, 0.25 * kz);
    l.cuboid(m, HULL_GREY, 1.0 * ks, ct - 0.23, z, 1.52 * ks, ct + 0.23, 0.33 * kz);
    l.cuboid(m, HULL_DARK, 1.1 * ks, ct - 0.15, 0.31 * kz, 1.42 * ks, ct + 0.15, 0.37 * kz);
    l.cuboid(m, HULL_GREY, 1.56 * ks, ct - 0.12, z + 0.02, 1.82 * ks, ct + 0.12, 0.3 * kz);
    l.cuboid(m, EYE_DEAD, 1.62 * ks, ct - 0.09, 0.28 * kz, 1.76 * ks, ct + 0.09, 0.33 * kz);
    l.bar(m, HULL_DARK, (1.5 * ks, ct, 0.16 * kz), (1.58 * ks, ct, 0.16 * kz), 0.1);
    for side in [-1.0f32, 1.0] {
        let t = ct + side * 0.12;
        // one knee up, one leg straight
        let knee = if side < 0.0 { (0.42 * ks, t, 0.42 * kz) } else { (0.4 * ks, t + 0.03, 0.12) };
        let foot = if side < 0.0 { (0.2 * ks, t, 0.08) } else { (0.04 * ks, t + 0.05, 0.1) };
        l.bar(m, HULL_GREY, (0.8 * ks, t, 0.14 * kz), knee, limb + 0.02);
        l.bar(m, HULL_DARK, knee, foot, limb);
        let ta = ct + side * 0.31;
        let elbow = (1.1 * ks, ta + side * 0.03, 0.1);
        l.bar(m, HULL_GREY, (1.46 * ks, ta - side * 0.02, 0.2 * kz), elbow, limb);
        let hand = if side < 0.0 { (0.86 * ks, ta, 0.08) } else { (1.0 * ks, ct + 0.1, 0.4 * kz) };
        l.bar(m, HULL_DARK, elbow, hand, limb - 0.02);
    }
    if ctx.settings.flag("pack") {
        l.cuboid(m, PACK, 1.05 * ks, 0.0, 0.0, 1.5 * ks, 0.2, 0.34 * kz);
        l.cuboid(m, PACK_DARK, 1.05 * ks + INSET, -0.03, 0.1 * kz, 1.5 * ks - INSET, 0.03, 0.26 * kz);
    }
    if drift > 0.02 {
        mound(m, l, (0.55 * ks, ct), (0.6 * ks, wid * 0.48), 0.08 + 0.36 * kz * drift, 8, 0.12, ctx.seed, &|b, _| {
            if b == 0 { shade } else { heap }
        });
    }
}

/// A leaning slab: its side view runs from (`s`, `z`) `a` to `b` (the middle of its two ends), `thick` through,
/// `wide` across `t` about `ct`.
fn slab(l: &Local, a: (f32, f32), b: (f32, f32), thick: f32, ct: f32, wide: f32) -> [Vec3; 8] {
    let d = Vec3::new(b.0 - a.0, 0.0, b.1 - a.1).normalize_or_zero();
    let n = Vec3::new(d.z, 0.0, -d.x) * thick / 2.0;
    let (t0, t1) = (ct - wide / 2.0, ct + wide / 2.0);
    let end = |p: (f32, f32)| {
        [
            l.p(p.0 - n.x, t0, p.1 - n.z),
            l.p(p.0 + n.x, t0, p.1 + n.z),
            l.p(p.0 + n.x, t1, p.1 + n.z),
            l.p(p.0 - n.x, t1, p.1 - n.z),
        ]
    };
    let (e0, e1) = (end(a), end(b));
    [e0[0], e0[1], e0[2], e0[3], e1[0], e1[1], e1[2], e1[3]]
}

// ---- machine wreck (KR-002)

fn machine_wreck(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let (heap, shade) = ground_paints(ctx);
    if ctx.settings.flag("scorch_ring") {
        // the burnt ground: a dark stain under it and a paler, see-through one round that, both ragged
        let r = len.max(wid);
        let edge = |k: f32, salt: u32| -> Vec<Vec3> {
            (0..14)
                .map(|i| {
                    let a = TAU * i as f32 / 14.0;
                    let rr = r * k * (0.85 + 0.3 * rnd(ctx.seed ^ salt, i));
                    l.p(cs + a.cos() * rr, ct + a.sin() * rr, DECAL_Z)
                })
                .collect()
        };
        let (hub, inner, outer) = (l.p(cs, ct, DECAL_Z), edge(0.5, 71), edge(0.78, 72));
        for i in 0..14 {
            let j = (i + 1) % 14;
            m.poly(SCORCH, &[hub, inner[i], inner[j]], Vec3::Z);
            m.poly(SCORCH_SOFT, &[inner[i], outer[i], outer[j], inner[j]], Vec3::Z);
        }
    }
    if ctx.settings.text("kind") == "hound" {
        // on its side: the body low, the two legs of its upper side in the air
        let (ks, kt, kz) = (len / 1.3, wid / 0.7, h / 0.7);
        l.cuboid(m, HULL_GREY, 0.2 * ks, 0.2 * kt, 0.0, 1.0 * ks, 0.62 * kt, 0.34 * kz);
        l.cuboid(m, HULL_DARK, 0.3 * ks, 0.26 * kt, 0.32 * kz, 0.9 * ks, 0.56 * kt, 0.4 * kz);
        l.cuboid(m, HULL_GREY, 0.98 * ks, 0.27 * kt, 0.03, 1.26 * ks, 0.55 * kt, 0.28 * kz);
        l.cuboid(m, EYE_DEAD, 1.24 * ks, 0.32 * kt, 0.08 * kz, 1.3 * ks, 0.5 * kt, 0.22 * kz);
        for (i, s) in [0.32f32, 0.88].into_iter().enumerate() {
            let up = if i == 0 { 0.98 } else { 0.8 };
            l.bar(m, HULL_DARK, (s * ks, 0.3 * kt, 0.3 * kz), ((s - 0.1) * ks, 0.16 * kt, up * kz * 0.72), 0.1);
            l.bar(
                m,
                HULL_GREY,
                ((s - 0.1) * ks, 0.16 * kt, up * kz * 0.72),
                ((s + 0.08) * ks, 0.04 * kt, up * kz),
                0.08,
            );
            l.bar(m, HULL_DARK, (s * ks, 0.6 * kt, 0.1), ((s - 0.14) * ks, 0.86 * kt, 0.08), 0.1);
            l.bar(m, HULL_GREY, ((s - 0.14) * ks, 0.86 * kt, 0.08), ((s + 0.04) * ks, 0.98 * kt, 0.06), 0.08);
        }
        return;
    }
    // the lookout: a lens of a hull nose-down in the ground (+s), a rotor ring on each of three arms, one arm torn off
    let (rs, rt) = (len * 0.3, wid * 0.3);
    let tilt = 0.32f32;
    let at = |k: f32, z: f32, i: u32, n: u32| {
        let a = TAU * i as f32 / n as f32;
        let (x, y) = (a.cos() * rs * k, a.sin() * rt * k);
        // tip the disc nose-down about the t axis, through its middle
        l.p(cs + 0.1 + x * tilt.cos() + z * tilt.sin(), ct + y, (h * 0.4 - x * tilt.sin() + z * tilt.cos()).max(-0.05))
    };
    let levels = [(0.55, -0.2), (1.0, -0.05), (1.0, 0.07), (0.6, 0.2), (0.3, 0.24)];
    let rings: Vec<Vec<Vec3>> =
        levels.iter().map(|&(k, z)| (0..10).map(|i| at(k, z * h / 0.8, i, 10)).collect()).collect();
    loft(m, &rings, &|band, i| match band {
        1 => HULL_DARK,
        2 if i == 0 || i == 9 => EYE_DEAD,
        _ => HULL_GREY,
    });
    for (i, a) in [2.1f32, 4.2, 5.6].into_iter().enumerate() {
        let c0 = l.p(cs + 0.1 + a.cos() * rs * 0.9, ct + a.sin() * rt * 0.9, h * 0.4 - a.cos() * rs * 0.9 * tilt.sin());
        let lift = (h * 0.4 - a.cos() * rs * 1.55 * tilt.sin()).max(0.1);
        let c1 = l.p(cs + 0.1 + a.cos() * rs * 1.55, ct + a.sin() * rt * 1.55, lift);
        if i == 2 {
            // the torn arm: a stub on the hull, the ring lying apart
            m.bar(HULL_DARK, c0, c0 + (c1 - c0) * 0.3, 0.09);
            let g = l.p(len * 0.12, wid * 0.14, 0.0);
            m.prism(HULL_DARK, g, g + Vec3::Z * 0.09, len * 0.13, 10);
            m.prism(HULL_GREY, g + Vec3::Z * 0.02, g + Vec3::Z * 0.12, len * 0.045, 6);
        } else {
            m.bar(HULL_DARK, c0, c1, 0.09);
            let n = Vec3::new(tilt.sin(), 0.0, tilt.cos());
            m.prism(HULL_DARK, c1 - n * 0.05, c1 + n * 0.05, len * 0.13, 10);
            m.prism(HULL_GREY, c1 - n * 0.02, c1 + n * 0.09, len * 0.045, 6);
        }
    }
    // the ground it threw up at its nose, and the furrow behind it (outside the box, along -s)
    mound(m, l, (len * 0.86, ct), (len * 0.2, wid * 0.36), h * 0.42, 8, 0.15, ctx.seed, &|b, _| {
        if b == 0 { shade } else { heap }
    });
    let furrow = ctx.settings.num("furrow_m");
    if furrow > 0.5 {
        // over the scorch stain
        const GOUGE_Z: f32 = DECAL_Z + 0.008;
        // a gouge: the dark floor it scraped bare, and the spoil banked up on both sides, steep toward the gouge,
        // lumpy along its length, lower and narrower toward the tail where it first touched
        let n = (furrow / 0.9).ceil() as u32;
        let s_at = |i: u32| len * 0.35 - furrow * i as f32 / n as f32;
        let grow = |i: u32| 0.3 + 0.7 * (1.0 - i as f32 / n as f32).powf(0.7);
        // each station: the gouge's half width, and per side the crest's place and height and the bank's foot
        let st: Vec<(f32, [(f32, f32, f32); 2])> = (0..=n)
            .map(|i| {
                let g = grow(i);
                let half = wid * 0.15 * g;
                let side = |k: u32| {
                    let lump = 0.7 + 0.6 * rnd(ctx.seed ^ (90 + k), i);
                    let crest = half + wid * 0.07 * g;
                    (crest, 0.5 * h * g * lump, crest + wid * (0.16 + 0.1 * rnd(ctx.seed ^ (95 + k), i)) * g)
                };
                (half, [side(0), side(1)])
            })
            .collect();
        for i in 0..n as usize {
            let (s0, s1) = (s_at(i as u32), s_at(i as u32 + 1));
            let (a, b) = (&st[i], &st[i + 1]);
            m.poly(
                GOUGE,
                &[
                    l.p(s0, ct - a.0, GOUGE_Z),
                    l.p(s0, ct + a.0, GOUGE_Z),
                    l.p(s1, ct + b.0, GOUGE_Z),
                    l.p(s1, ct - b.0, GOUGE_Z),
                ],
                Vec3::Z,
            );
            for (k, side) in [(0usize, -1.0f32), (1, 1.0)] {
                let ((c0, h0, f0), (c1, h1, f1)) = (a.1[k], b.1[k]);
                let (in0, in1) = (l.p(s0, ct + side * a.0, GOUGE_Z), l.p(s1, ct + side * b.0, GOUGE_Z));
                let (top0, top1) = (l.p(s0, ct + side * c0, h0), l.p(s1, ct + side * c1, h1));
                let (out0, out1) = (l.p(s0, ct + side * f0, -0.03), l.p(s1, ct + side * f1, -0.03));
                for tri in [[in0, in1, top1], [in0, top1, top0]] {
                    m.poly(GOUGE_WALL, &tri, Vec3::new(0.0, -side, 0.6));
                }
                for (t, tri) in [[top0, top1, out1], [top0, out1, out0]].into_iter().enumerate() {
                    m.poly(if (i + t + k) % 3 == 0 { shade } else { heap }, &tri, Vec3::new(0.0, side, 1.0));
                }
            }
        }
        // the tail's end
        let (e, se) = (&st[n as usize], s_at(n));
        for (k, side) in [(0usize, -1.0f32), (1, 1.0)] {
            let (c, hh, f) = e.1[k];
            m.poly(
                shade,
                &[l.p(se, ct + side * e.0, GOUGE_Z), l.p(se, ct + side * c, hh), l.p(se, ct + side * f, -0.03)],
                -Vec3::X,
            );
        }
    }
}

// ---- snow pit (KR-053)

fn snow_pit(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use snow_pit_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let depth = ctx.settings.num("depth");
    let back = wid - 0.1;
    // the block wall round three sides, two courses with the joints staggered
    let course = BLOCKS / 2.0;
    let runs: [((f32, f32), (f32, f32)); 3] =
        [((0.0, 0.0), (len, 0.0)), ((0.0, THICK), (0.0, back)), ((len, THICK), (len, back))];
    let mut k = 0u32;
    for (r, (a, b)) in runs.into_iter().enumerate() {
        let run = (b.0 - a.0).abs() + (b.1 - a.1).abs();
        for c in 0..2u32 {
            let n = (run / 0.62).round().max(1.0) as u32;
            let step = run / n as f32;
            let shift = if c == 1 { step / 2.0 } else { 0.0 };
            let mut x = 0.0;
            while x < run - 0.01 {
                let x1 = if x == 0.0 && c == 1 { shift } else { (x + step).min(run) };
                k += 1;
                let thin = 0.05 * rnd(ctx.seed, k);
                let paint = if (k + c) % 2 == 0 { SNOW } else { SNOW_SHADE };
                let (z0, z1) = (
                    c as f32 * course + if c == 0 { -0.02 } else { 0.008 },
                    (c + 1) as f32 * course - 0.03 * rnd(ctx.seed, k + 50),
                );
                let g = 0.012;
                if r == 0 {
                    l.cuboid(m, paint, x + g, thin, z0, x1 - g, THICK - thin, z1);
                } else {
                    let s0 = if r == 1 { thin } else { len - THICK + thin };
                    l.cuboid(m, paint, s0, THICK + x + g, z0, s0 + THICK - 2.0 * thin, THICK + x1 - g, z1);
                }
                x = x1;
            }
        }
    }
    // the windbreak on the +t side: poles and a tarp
    for i in 0..3 {
        let s = 0.1 + (len - 0.2) * i as f32 / 2.0;
        l.bar(m, WOOD_DARK, (s, wid - 0.05, -0.1), (s, wid - 0.05, h), 0.07);
    }
    l.cuboid(m, TARP, 0.1, wid - 0.075, 0.12, len - 0.1, wid - 0.055, h - 0.12);
    l.cuboid(m, TARP_DARK, 0.1 + INSET, wid - 0.093, h - 0.42, len - 0.1 - INSET, wid - 0.041, h - 0.24);
    let (s0, s1, t0, t1) = (THICK + 0.06, len - THICK - 0.06, THICK + 0.06, back - 0.12);
    if depth < 0.05 {
        // no hole: the trampled floor
        l.cuboid(m, PIT, s0, t0, -0.02, s1, t1, 0.02);
        return;
    }
    // the hole: its four sides seen from inside, and its floor (the ground over it has to be cut)
    let c = [l.p(s0, t0, 0.0), l.p(s1, t0, 0.0), l.p(s1, t1, 0.0), l.p(s0, t1, 0.0)];
    let d = Vec3::Z * depth;
    let inward = [Vec3::Y, -Vec3::X, -Vec3::Y, Vec3::X];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let paint = if i % 2 == 0 { SNOW_SHADE } else { PIT };
        m.poly(paint, &[c[i], c[j], c[j] - d, c[i] - d], inward[i]);
    }
    m.poly(PIT_FLOOR, &[c[0] - d, c[1] - d, c[2] - d, c[3] - d], Vec3::Z);
    ladder(m, l, WOOD, (s1 - 0.5, t1 - 0.75, -depth), (s1 - 0.5, t1 - 0.2, 0.55), 0.45, 0.3);
}

// ---- brine hummock (KR-057)

fn brine_hummock(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let stain = ctx.settings.num("stain");
    let seed = ctx.seed;
    let paint = move |salt: u32| {
        move |band: usize, i: usize| {
            // a streak runs down a side of the mound from where the brine came out, darker at its foot
            let v = rnd(seed ^ salt, i as u32);
            let from = (rnd(seed ^ salt, 40 + i as u32) * 3.0) as usize;
            if v >= stain * 0.75 || band > 3 - from.min(3) {
                ICE
            } else if band == 0 {
                BRINE_DARK
            } else {
                BRINE
            }
        }
    };
    mound(m, l, (len * 0.46, wid * 0.5), (len * 0.44, wid * 0.46), h * 0.97, 10, 0.1, seed, &paint(1));
    // two lumps against it
    mound(m, l, (len * 0.84, wid * 0.3), (len * 0.15, wid * 0.24), h * 0.42, 7, 0.14, seed ^ 5, &paint(2));
    mound(m, l, (len * 0.2, wid * 0.8), (len * 0.17, wid * 0.18), h * 0.3, 7, 0.14, seed ^ 9, &paint(3));
}

// ---- drift-board fence (KR-050)

fn fence_drift_board(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use drift_board_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    // the boards stand at the box's +t side; `y(d)` is `d` in front of their back face, toward the bank
    let y = |d: f32| wid - d;
    let bays = (len / 2.0).round().max(1.0) as u32;
    let bay = (len - 0.14) / bays as f32;
    // posts, a little into the ground, with a strut behind; the boards on their front face, sunk into them
    for i in 0..=bays {
        let s = i as f32 * bay;
        l.cuboid(m, WOOD_DARK, s, y(0.2), -0.05, s + 0.14, y(0.06), h);
        l.bar(m, WOOD_DARK, (s + 0.07, y(0.1), h * 0.5), (s + 0.07, y(0.0) - 0.03, 0.02), 0.06);
    }
    let rows = ((h - 0.2) / 0.24).floor().max(1.0) as u32;
    let pitch = (h - 0.2) / rows as f32;
    let gaps = ctx.settings.int("gaps").max(0) as u32;
    for b in 0..bays {
        let (s0, s1) = (b as f32 * bay + 0.07 + INSET, (b + 1) as f32 * bay + 0.07 - INSET);
        for r in 0..rows {
            // the gaps: this bay's own rows, from the seed
            if (0..gaps).any(|g| (rnd(ctx.seed, b * 31 + g * 7 + 3) * rows as f32) as u32 == r && r > 0) {
                continue;
            }
            let z0 = 0.14 + r as f32 * pitch;
            let paint = if rnd(ctx.seed, b * 97 + r) < 0.3 { WOOD_PALE } else { WOOD };
            l.cuboid(m, paint, s0, y(0.24), z0, s1, y(0.18), z0 + pitch - 0.035);
        }
    }
    // the bank: highest against the boards, running out to the box's -t side
    let crest = ctx.settings.num("bank") * h * BANK_UP;
    if crest > 0.1 && wid > BOARDS + 0.2 {
        let n = (len / 1.5).ceil() as u32;
        let hs: Vec<f32> = (0..=n).map(|i| crest * (0.78 + 0.22 * rnd(ctx.seed, 200 + i))).collect();
        let (t0, tm, t1) = (y(0.26), y(0.26) * 0.6, 0.0);
        let up = Vec3::new(0.0, -0.3, 1.0);
        for i in 0..n as usize {
            let (s0, s1) = (len * i as f32 / n as f32, len * (i + 1) as f32 / n as f32);
            let a = [l.p(s0, t0, hs[i]), l.p(s1, t0, hs[i + 1])];
            let b = [l.p(s0, tm, hs[i] * 0.55), l.p(s1, tm, hs[i + 1] * 0.55)];
            let c = [l.p(s0, t1, -0.02), l.p(s1, t1, -0.02)];
            for tri in [[a[0], a[1], b[1]], [a[0], b[1], b[0]]] {
                m.poly(SNOW, &tri, up);
            }
            for tri in [[b[0], b[1], c[1]], [b[0], c[1], c[0]]] {
                m.poly(SNOW_SHADE, &tri, up);
            }
        }
        // its two ends
        for (s, hh, nrm) in [(0.0, hs[0], -Vec3::X), (len, hs[n as usize], Vec3::X)] {
            m.poly(SNOW_SHADE, &[l.p(s, t0, -0.02), l.p(s, t0, hh), l.p(s, tm, hh * 0.55), l.p(s, t1, -0.02)], nrm);
        }
    }
}

// ---- the kit sheet's snow floor

/// A sheet of snow just over the bench's floor, for sheets of snowy pieces (not for maps: their ground is the map's).
fn sheet_snow(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let [len, wid, _] = ctx.size;
    // a floor a hair over the bench, or a block as high as the piece (a rim for a piece that hangs over a drop)
    let top = if ctx.size[2] > 0.05 { ctx.size[2] } else { 0.006 };
    l.cuboid(&mut out.mesh, SNOW_SHADE, 0.0, 0.0, -0.05, len, wid, top);
}
