//! Site pieces drafted from `design/maps/KIT_REQUESTS.md` and the story layouts' lists: chain-link fence spans (after
//! HOLLOW SUN's `fill::chain_link`), tanks and pipe runs (after its `tank`, `pipe` and `valve`), flag lines. Schemas: `assets/data/kit/site.ron`. The trim rule of [`super::drafts`] holds here.

use super::paints::*;
use super::{KitArt, KitBuild, KitOut, LightKind, LightSpot};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use std::f32::consts::TAU;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::chain_link_m;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("fence_chain_link", fence_chain_link),
        code("tank", tank),
        code("pipe_run", pipe_run),
        code("flag_line", flag_line),
    ]
}

const INSET: f32 = 0.012;

// ---- chain-link fence (KR-004 `state`, KR-009 `turnstile`)

fn fence_chain_link(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use chain_link_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let t = wid / 2.0;
    let state = ctx.settings.text("state");
    let turnstile = ctx.settings.flag("turnstile") && state == "standing" && len > TURNSTILE + 1.0;
    // the runs of mesh: one, or one each side of the turnstile
    let (g0, g1) = (len / 2.0 - TURNSTILE / 2.0, len / 2.0 + TURNSTILE / 2.0);
    let runs: Vec<(f32, f32)> = if turnstile { vec![(0.0, g0), (g1, len)] } else { vec![(0.0, len)] };
    for (s0, s1) in runs {
        let n = ((s1 - s0) / 3.0).ceil().max(1.0) as usize;
        match state {
            "flat" => {
                // pushed down: the mesh on the ground toward +t, the posts lying on it
                wire_mesh(
                    m,
                    [
                        l.p(s0, t + 0.1, 0.05),
                        l.p(s1, t + 0.1, 0.05),
                        l.p(s1, t + h * 0.95, 0.05),
                        l.p(s0, t + h * 0.95, 0.05),
                    ],
                );
                for k in 0..=n {
                    let s = (s0 + (s1 - s0) * k as f32 / n as f32).clamp(s0 + 0.04, s1 - 0.04);
                    l.bar(m, Paint::FencePost, (s, t, 0.1), (s + 0.15, t + h * 0.97, 0.07), 0.07);
                }
                l.bar(m, Paint::FencePost, (s0, t + h * 0.93, 0.09), (s1, t + h * 0.93, 0.09), 0.05);
            }
            "leaning" => {
                // posts bent over toward +t, the mesh hanging between them
                let (dt, top) = (h * LEAN.sin(), h * LEAN.cos());
                for k in 0..=n {
                    let s = (s0 + (s1 - s0) * k as f32 / n as f32).clamp(s0 + 0.04, s1 - 0.04);
                    l.bar(m, Paint::FencePost, (s, t, -0.05), (s, t + dt * 0.12, top * 0.3), 0.07);
                    l.bar(m, Paint::FencePost, (s, t + dt * 0.12, top * 0.3), (s, t + dt, top), 0.07);
                }
                l.bar(m, Paint::FencePost, (s0, t + dt, top - 0.03), (s1, t + dt, top - 0.03), 0.05);
                wire_mesh(
                    m,
                    [
                        l.p(s0 + INSET, t + dt * 0.14, top * 0.3),
                        l.p(s1 - INSET, t + dt * 0.14, top * 0.3),
                        l.p(s1 - INSET, t + dt * 0.97, top * 0.97),
                        l.p(s0 + INSET, t + dt * 0.97, top * 0.97),
                    ],
                );
            }
            _ => {
                for k in 0..=n {
                    let s = (s0 + (s1 - s0) * k as f32 / n as f32).clamp(s0 + 0.04, s1 - 0.04);
                    m.prism(Paint::FencePost, l.p(s, t, -0.05), l.p(s, t, h), 0.04, 6);
                }
                l.bar(m, Paint::FencePost, (s0, t, h - 0.04), (s1, t, h - 0.04), 0.05);
                wire_mesh(
                    m,
                    [
                        l.p(s0 + INSET, t, 0.05),
                        l.p(s1 - INSET, t, 0.05),
                        l.p(s1 - INSET, t, h - 0.08),
                        l.p(s0 + INSET, t, h - 0.08),
                    ],
                );
            }
        }
    }
    if turnstile {
        // a full-height turnstile: a caged quarter each side of the rotor, the rotor's three wings of bars
        let c = len / 2.0;
        let r = TURNSTILE / 2.0;
        for (ds, dt) in [(-r, -r), (r, -r), (r, r), (-r, r)] {
            m.prism(STEEL_DARK, l.p(c + ds, t + dt, -0.05), l.p(c + ds, t + dt, h), 0.045, 6);
        }
        for dt in [-r, r] {
            l.bar(m, STEEL_DARK, (c - r, t + dt, h - 0.05), (c + r, t + dt, h - 0.05), 0.07);
        }
        for ds in [-r, r] {
            l.bar(m, STEEL_DARK, (c + ds, t - r, h - 0.05), (c + ds, t + r, h - 0.05), 0.07);
        }
        l.cuboid(m, STEEL, c - r + 0.03, t - r + 0.03, h - 0.14, c + r - 0.03, t + r - 0.03, h - 0.02);
        m.prism(STEEL, l.p(c, t, 0.0), l.p(c, t, h - 0.1), 0.06, 8);
        let rows = ((h - 0.5) / 0.28) as u32;
        for wing in 0..3 {
            let a = TAU * wing as f32 / 3.0 + 0.5;
            for k in 0..rows {
                let z = 0.3 + k as f32 * 0.28;
                l.bar(m, GALV, (c, t, z), (c + a.cos() * (r - 0.08), t + a.sin() * (r - 0.08), z), 0.035);
            }
        }
        // the fixed comb that closes the way back, on the -s, +t quarter
        for k in 0..rows {
            let z = 0.44 + k as f32 * 0.28;
            l.bar(m, STEEL_DARK, (c - r, t + r, z), (c - r * 0.25, t + r * 0.45, z), 0.03);
        }
    }
}

/// Wire mesh over the quad `c` (its bottom edge's two ends, then its top edge's, going round): a faint see-through
/// sheet and the wires as thin strips a hair off it on both sides, so a player is seen through it.
pub(super) fn wire_mesh(m: &mut ArtMesh, c: [Vec3; 4]) {
    let (u, v) = (c[1] - c[0], c[3] - c[0]);
    let (lu, lv) = (u.length(), v.length());
    if lu < 0.05 || lv < 0.05 {
        return;
    }
    let (du, dv) = (u / lu, v / lv);
    let n = du.cross(dv).normalize();
    m.poly(MESH_SHEET, &c, n);
    m.poly(MESH_SHEET, &c, -n);
    let at = |a: f32, b: f32| c[0] + du * a + dv * b;
    let half = MESH_WIRE_M / 2.0;
    let count = ((lu + lv) / MESH_PITCH_M).ceil() as i32;
    for k in 0..=count {
        let off = k as f32 * MESH_PITCH_M;
        // one wire up to the right (a - b = off - lv), one up to the left (a + b = off)
        let rising = (off - lv, (lv - off).max(0.0), lv.min(lu - off + lv));
        let falling = (off, (off - lu).max(0.0), lv.min(off));
        for (slope, (base, b0, b1)) in [(1.0f32, rising), (-1.0, falling)] {
            if b1 - b0 < 0.02 {
                continue;
            }
            let (p, q) = (at(base + slope * b0, b0), at(base + slope * b1, b1));
            let side = (du - dv * slope).normalize() * half;
            for face in [n, -n] {
                let lift = face * 0.006;
                m.poly(MESH_WIRE, &[p - side + lift, p + side + lift, q + side + lift, q - side + lift], face);
            }
        }
    }
}

/// The wire mesh's pitch along a panel's edges and a wire's width as drawn (m): far coarser than real chain link,
/// so it reads as mesh at 10-30 m and stays cheap.
const MESH_PITCH_M: f32 = 0.42;
const MESH_WIRE_M: f32 = 0.028;

// ---- tank

fn tank(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let shell = if ctx.settings.text("paint") == "white" { CAB_TRIM } else { GALV };
    if ctx.settings.flag("lying") {
        // on two saddles, its axis along s, a dished end each side, a manhole on top
        let r = (wid / 2.0).min((h - 0.25) / 2.0) * 0.98;
        let zc = h - r - 0.12;
        m.prism(shell, l.p(0.25, ct, zc), l.p(len - 0.25, ct, zc), r, 14);
        m.frustum(shell, l.p(0.25 + INSET, ct, zc), l.p(0.02, ct, zc), r, r * 0.55, 14);
        m.frustum(shell, l.p(len - 0.25 - INSET, ct, zc), l.p(len - 0.02, ct, zc), r, r * 0.55, 14);
        for s in [len * 0.25, len * 0.75] {
            m.prism(STEEL_DARK, l.p(s - 0.05, ct, zc), l.p(s + 0.05, ct, zc), r + 0.025, 14);
            l.cuboid(m, STEEL_DARK, s - 0.2, ct - r * 0.8, -0.05, s + 0.2, ct + r * 0.8, zc - r * 0.55);
        }
        m.prism(STEEL_DARK, l.p(cs, ct, zc + r - 0.05), l.p(cs, ct, zc + r + 0.1), 0.28, 10);
        return;
    }
    let r = cs.min(ct) * 0.98;
    let lid = (r * 0.25).min(h * 0.3);
    m.prism(shell, l.p(cs, ct, 0.0), l.p(cs, ct, h - lid), r * 0.98, 14);
    for k in 1..3 {
        let z = (h - lid) * k as f32 / 3.0;
        m.prism(STEEL_DARK, l.p(cs, ct, z - 0.04), l.p(cs, ct, z + 0.04), r, 14);
    }
    m.frustum(STEEL, l.p(cs, ct, h - lid - 0.02), l.p(cs, ct, h), r, 0.2, 14);
    // the ladder up its -t side
    for ds in [-0.22f32, 0.22] {
        l.bar(m, PUMP, (cs + ds, ct - r - 0.03, 0.2), (cs + ds, ct - r - 0.03, h - lid + 0.3), 0.05);
    }
    let rungs = ((h - lid) / 0.4) as u32;
    for k in 1..rungs {
        let z = 0.2 + k as f32 * 0.4;
        l.bar(m, PUMP, (cs - 0.2, ct - r - 0.03, z), (cs + 0.2, ct - r - 0.03, z), 0.03);
    }
}

// ---- pipe run

fn pipe_run(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let r = (wid * 0.36).min(h * 0.3);
    let zc = h - r - 0.06;
    let paint = if ctx.settings.text("paint") == "fuel" { HOSE } else { PIPE };
    m.prism(paint, l.p(0.0, ct, zc), l.p(len, ct, zc), r, 10);
    for s in [0.07, len - 0.07] {
        m.prism(STEEL_DARK, l.p(s - 0.05, ct, zc), l.p(s + 0.05, ct, zc), r + 0.06, 10);
    }
    let n = (len / 3.0).round().max(1.0) as u32;
    for k in 0..n {
        let s = len * (k as f32 + 0.5) / n as f32 + if ctx.settings.flag("valve") && n % 2 == 1 { 0.9 } else { 0.0 };
        let s = s.min(len - 0.4);
        l.cuboid(m, CONCRETE, s - 0.25, ct - r * 0.95, -0.08, s + 0.25, ct + r * 0.95, zc - r * 0.55);
        l.cuboid(m, STEEL_DARK, s - 0.07, ct - r * 1.06, zc - r * 0.7, s + 0.07, ct + r * 1.06, zc + r * 0.25);
    }
    if ctx.settings.flag("valve") {
        // a gate valve in the middle: the body, the stem, the hand wheel
        let s = len / 2.0;
        m.prism(VALVE, l.p(s - 0.22, ct, zc), l.p(s + 0.22, ct, zc), r + 0.05, 8);
        for ds in [-0.24, 0.24] {
            m.prism(STEEL_DARK, l.p(s + ds - 0.03, ct, zc), l.p(s + ds + 0.03, ct, zc), r + 0.09, 10);
        }
        let top = (zc + r + 0.5).min(h + 0.45);
        m.prism(STEEL_DARK, l.p(s, ct, zc), l.p(s, ct, top), 0.045, 6);
        m.prism(VALVE, l.p(s, ct, top - 0.03), l.p(s, ct, top + 0.03), r * 0.95 + 0.08, 10);
    }
}

// ---- flag line (KR-001)

fn flag_line(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let kind = ctx.settings.text("kind");
    let every = ctx.settings.num("every_m").max(0.5);
    let n = (len / every).round().max(1.0) as u32;
    let at = |k: u32| (0.05 + (len - 0.1) * k as f32 / n as f32, ct);
    // how far a stake leans, from the seed: a line nobody has straightened for a while
    let lean = |k: u32| (crate::harbour::mesh::hash01(k as f32, 1.7, ctx.seed) - 0.5) * 0.16;
    for k in 0..=n {
        let (s, t) = at(k);
        let d = lean(k);
        match kind {
            "capped" => {
                // a short marker with a coloured cap
                m.prism(GALV, l.p(s, t, -0.05), l.p(s, t, h * 0.6), 0.035, 6);
                let cap = if k % 2 == 0 { FLAG } else { CAP_BLUE };
                m.prism(cap, l.p(s, t, h * 0.6 - 0.04), l.p(s, t, h * 0.6 + 0.3), 0.15, 8);
            }
            "lamps" => {
                m.prism(STEEL_DARK, l.p(s, t, -0.05), l.p(s + d, t, h - 0.3), 0.03, 6);
                m.prism(STEEL_DARK, l.p(s + d, t, h - 0.34), l.p(s + d, t, h - 0.27), 0.12, 8);
                m.frustum(LAMP, l.p(s + d, t, h - 0.28), l.p(s + d, t, h - 0.1), 0.13, 0.17, 8);
                m.frustum(LAMP, l.p(s + d, t, h - 0.1 - INSET), l.p(s + d, t, h + 0.04), 0.17, 0.06, 8);
                out.lights.push(LightSpot {
                    pos: l.p(s + d, t, h),
                    color: "warm",
                    range_m: 5.0,
                    kind: LightKind::Beacon,
                });
            }
            _ => {
                m.prism(WOOD, l.p(s, t, -0.05), l.p(s + d, t, h), 0.03, 5);
                if kind == "flags" {
                    // a pennant flying toward +t (turn the line, or the map's wind, decides which way that is)
                    let (z0, z1) = (h - 0.72, h - 0.04);
                    let paint = if k % 3 == 2 { TAPE_WHITE } else { FLAG };
                    let c = [
                        l.p(s + d, t + 0.02, z0),
                        l.p(s + d, t + 0.02, z1),
                        l.p(s + d + 0.05, t + 1.05, (z0 + z1) / 2.0 - 0.08),
                    ];
                    m.poly(paint, &c, Vec3::X);
                    m.poly(paint, &c, -Vec3::X);
                }
            }
        }
        if k == n || !matches!(kind, "tape" | "guide_line") {
            continue;
        }
        // the line to the next stake, sagging: tape in bands, or a rope
        let (s1, _) = at(k + 1);
        let (d1, z) = (lean(k + 1), if kind == "tape" { h - 0.12 } else { h * 0.72 });
        let (a, b) = (s + d * z / h, s1 + d1 * z / h);
        let sag = (b - a) * 0.035;
        let parts = if kind == "tape" { 6 } else { 4 };
        for i in 0..parts {
            let (u0, u1) = (i as f32 / parts as f32, (i + 1) as f32 / parts as f32);
            let p = |u: f32| (a + (b - a) * u, ct, z - sag * 4.0 * u * (1.0 - u));
            if kind == "tape" {
                let paint = if i % 2 == 0 { FLAG } else { TAPE_WHITE };
                let (p0, p1) = (p(u0), p(u1));
                let c = [
                    l.p(p0.0, ct, p0.2 - 0.11),
                    l.p(p1.0, ct, p1.2 - 0.11),
                    l.p(p1.0, ct, p1.2 + 0.11),
                    l.p(p0.0, ct, p0.2 + 0.11),
                ];
                m.poly(paint, &c, Vec3::Y);
                m.poly(paint, &c, -Vec3::Y);
            } else {
                l.bar(m, ROPE, p(u0), p(u1), 0.055);
            }
        }
    }
}
