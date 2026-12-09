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

/// KR-025: a gate between `span.0` and `span.1`: two heavy posts; two framed leaves swung toward +t, or one
/// leaf on a ground rail that slides toward -s behind the fence.
fn fence_gate(m: &mut ArtMesh, ctx: &KitCtx, l: &Local, kind: &str, span: (f32, f32), open: f32) {
    use chain_link_m::*;
    let [_, wid, h] = ctx.size;
    let (t, (g0, g1)) = (wid / 2.0, span);
    for s in [g0, g1] {
        l.cuboid(m, STEEL_DARK, s - GATE_POST, t - GATE_POST, -0.05, s + GATE_POST, t + GATE_POST, h + 0.12);
        l.cuboid(
            m,
            GALV,
            s - GATE_POST - 0.015,
            t - GATE_POST - 0.015,
            h + 0.12,
            s + GATE_POST + 0.015,
            t + GATE_POST + 0.015,
            h + 0.15,
        );
        l.cuboid(
            m,
            Paint::Hazard,
            s - GATE_POST - 0.008,
            t - GATE_POST - 0.008,
            0.0,
            s + GATE_POST + 0.008,
            t + GATE_POST + 0.008,
            0.5,
        );
    }
    // a leaf from `from` along `dir` (in s, t), `long`: its tube frame, a mid rail, a brace, its mesh
    let leaf = |m: &mut ArtMesh, from: (f32, f32), dir: (f32, f32), long: f32| {
        let at = |u: f32, z: f32| (from.0 + dir.0 * u, from.1 + dir.1 * u, z);
        let (z0, z1) = (0.14, h - 0.06);
        for z in [z0, z1] {
            l.bar(m, GALV, at(0.0, z), at(long, z), 0.05);
        }
        let stiles = (long / 1.6).ceil().max(1.0) as u32;
        for k in 0..=stiles {
            let u = long * k as f32 / stiles as f32;
            l.bar(m, GALV, at(u, z0), at(u, z1), 0.05);
        }
        l.bar(m, GALV, at(0.03, (z0 + z1) / 2.0), at(long - 0.03, (z0 + z1) / 2.0), 0.03);
        l.bar(m, STEEL_DARK, at(0.04, z0 + 0.04), at(long - 0.04, z1 - 0.04), 0.03);
        let p = |u: f32, z: f32| {
            let (s, t, z) = at(u, z);
            l.p(s, t, z)
        };
        wire_mesh(m, [p(0.04, z0 + 0.03), p(long - 0.04, z0 + 0.03), p(long - 0.04, z1 - 0.03), p(0.04, z1 - 0.03)]);
    };
    let shut = open < 0.04;
    if kind == "slide" {
        let (gm, tl) = (g1 - g0, t + SLIDE_T);
        let s0 = g0 - open * gm - 0.15;
        leaf(m, (s0, tl), (1.0, 0.0), gm + 0.3);
        // its ground rail, the wheels under it, a guide post with rollers behind the fence, a catch post
        l.cuboid(m, STEEL_DARK, g0 - gm - 0.3, tl - 0.03, 0.0, g1 + 0.3, tl + 0.03, 0.03);
        for u in [0.3, gm] {
            m.prism(STEEL_DARK, l.p(s0 + u, tl - 0.018, 0.075), l.p(s0 + u, tl + 0.018, 0.075), 0.06, 8);
        }
        let guide = g0 - 0.5;
        l.cuboid(m, STEEL_DARK, guide - 0.05, tl + 0.07, -0.05, guide + 0.05, tl + 0.17, h + 0.2);
        l.bar(m, STEEL_DARK, (guide, tl + 0.12, h + 0.16), (guide, tl - 0.08, h + 0.16), 0.05);
        for dt in [-0.055, 0.055] {
            m.prism(GALV, l.p(guide, tl + dt, h - 0.04), l.p(guide, tl + dt, h + 0.13), 0.022, 6);
        }
        l.cuboid(m, STEEL_DARK, g1 + 0.19, tl - 0.05, -0.05, g1 + 0.27, tl + 0.05, h * 0.6);
        l.cuboid(m, GALV, g1 + 0.15, tl - 0.07, h * 0.45, g1 + 0.19, tl + 0.07, h * 0.55);
        if shut && ctx.settings.flag("chained") {
            chain(m, l, (g1 - 0.02, tl, h * 0.5), (g1 + 0.2, tl, h * 0.5));
        }
    } else {
        let (long, a) = ((g1 - g0) / 2.0 - 0.1, open * GATE_SWING);
        for (hinge, sign) in [(g0, 1.0f32), (g1, -1.0)] {
            let dir = (sign * a.cos(), a.sin());
            let from = (hinge + dir.0 * 0.09, t + dir.1 * 0.09);
            leaf(m, from, dir, long);
            // two hinges, a drop bolt at the leaf's free end
            for z in [0.4, h - 0.35] {
                m.prism(
                    STEEL_DARK,
                    l.p(hinge + sign * 0.075, t + 0.02, z - 0.06),
                    l.p(hinge + sign * 0.075, t + 0.02, z + 0.06),
                    0.028,
                    6,
                );
            }
            let (es, et) = (from.0 + dir.0 * (long - 0.1), from.1 + dir.1 * (long - 0.1));
            l.bar(m, STEEL_DARK, (es, et + 0.045, if shut { 0.0 } else { 0.1 }), (es, et + 0.045, 0.65), 0.025);
        }
        if shut {
            let c = (g0 + g1) / 2.0;
            l.cuboid(m, STEEL_DARK, c - 0.14, t - 0.045, h * 0.5 - 0.04, c + 0.14, t - 0.03, h * 0.5 + 0.04);
            if ctx.settings.flag("chained") {
                chain(m, l, (c - 0.12, t - 0.05, h * 0.5 + 0.12), (c + 0.12, t - 0.05, h * 0.5 + 0.12));
            }
        }
    }
}

/// A chain looped between two points, sagging, with a padlock in its middle.
fn chain(m: &mut ArtMesh, l: &Local, a: (f32, f32, f32), b: (f32, f32, f32)) {
    let at = |u: f32| {
        (
            a.0 + (b.0 - a.0) * u,
            a.1 + (b.1 - a.1) * u - 0.03,
            a.2 + (b.2 - a.2) * u - 0.22 * (1.0 - (2.0 * u - 1.0).powi(2)),
        )
    };
    for k in 0..6 {
        let (p, q) = (at(k as f32 / 6.0), at((k + 1) as f32 / 6.0));
        l.bar(m, if k % 2 == 0 { STEEL } else { STEEL_DARK }, p, q, 0.03);
    }
    let c = at(0.5);
    l.cuboid(m, BOOM_RED, c.0 - 0.045, c.1 - 0.05, c.2 - 0.13, c.0 + 0.045, c.1 - 0.015, c.2 - 0.03);
}

fn fence_chain_link(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use chain_link_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let t = wid / 2.0;
    let state = ctx.settings.text("state");
    let turnstile = ctx.settings.flag("turnstile") && state == "standing" && len > TURNSTILE + 1.0;
    // the runs of mesh: one, or one each side of the turnstile or the gate
    let (g0, g1) = (len / 2.0 - TURNSTILE / 2.0, len / 2.0 + TURNSTILE / 2.0);
    let gate = gate(ctx);
    let runs: Vec<(f32, f32)> = match gate {
        Some((_, a, b, _)) => vec![(0.0, a), (b, len)],
        None if turnstile => vec![(0.0, g0), (g1, len)],
        None => vec![(0.0, len)],
    };
    if let Some((kind, a, b, open)) = gate {
        fence_gate(m, ctx, l, kind, (a, b), open);
    }
    if let Some((a, b)) = buried(ctx) {
        // a drift of sand over the fence's foot: a ridge along it, highest in its middle
        let n = ((b - a) / 1.5).ceil().max(2.0) as u32;
        let at = |k: u32| {
            let u = k as f32 / n as f32;
            let rise = (u * std::f32::consts::PI).sin().powf(0.6);
            (a + (b - a) * u, 0.04 + h * DRIFT_H * rise, 0.35 + DRIFT_OUT * (0.35 + 0.65 * rise))
        };
        for k in 0..n {
            let ((sa, ha, wa), (sb, hb, wb)) = (at(k), at(k + 1));
            // the lee side (+t) is steeper and in shade
            m.hexa(
                SAND,
                [
                    l.p(sa, t - wa, -0.05),
                    l.p(sb, t - wb, -0.05),
                    l.p(sb, t + 0.1, -0.05),
                    l.p(sa, t + 0.1, -0.05),
                    l.p(sa, t - 0.02, ha),
                    l.p(sb, t - 0.02, hb),
                    l.p(sb, t + 0.1, hb),
                    l.p(sa, t + 0.1, ha),
                ],
            );
            m.hexa(
                SAND_SHADE,
                [
                    l.p(sa, t + 0.1, -0.05),
                    l.p(sb, t + 0.1, -0.05),
                    l.p(sb, t + wb * 0.7, -0.05),
                    l.p(sa, t + wa * 0.7, -0.05),
                    l.p(sa, t + 0.1, ha),
                    l.p(sb, t + 0.1, hb),
                    l.p(sb, t + 0.14, hb - 0.03),
                    l.p(sa, t + 0.14, ha - 0.03),
                ],
            );
        }
    }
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
            _ if ctx.settings.flag("on_blocks") => {
                // temporary panels: a tube frame with a brace, mesh in it, a concrete foot under every joint, a
                // clamp at each joint, a notice on every other panel
                let n = ((s1 - s0) / 3.5).ceil().max(1.0) as usize;
                let at = |k: usize| s0 + (s1 - s0) * k as f32 / n as f32;
                for k in 0..=n {
                    let s = at(k).clamp(s0 + 0.12, s1 - 0.12);
                    super::detail::chamfer(m, l, CONCRETE, (s - 0.12, t - 0.34, 0.0), (s + 0.12, t + 0.34, 0.14), 0.03);
                    for dt in [-0.2f32, 0.2] {
                        l.cuboid(m, STEEL_DARK, s - 0.04, t + dt - 0.04, 0.1, s + 0.04, t + dt + 0.04, 0.146);
                    }
                    if k > 0 && k < n {
                        l.cuboid(m, STEEL, s - 0.06, t - 0.04, h * 0.62, s + 0.06, t + 0.04, h * 0.62 + 0.08);
                        m.prism(
                            STEEL_DARK,
                            l.p(s, t - 0.07, h * 0.62 + 0.04),
                            l.p(s, t + 0.07, h * 0.62 + 0.04),
                            0.02,
                            5,
                        );
                    }
                }
                for k in 0..n {
                    let (a, b) = (at(k) + 0.03, at(k + 1) - 0.03);
                    for s in [a + 0.02, b - 0.02] {
                        m.prism(GALV, l.p(s, t, 0.1), l.p(s, t, h), 0.022, 6);
                    }
                    for z in [0.24, h - 0.02] {
                        l.bar(m, GALV, (a, t, z), (b, t, z), 0.04);
                    }
                    l.bar(m, GALV, (a + 0.03, t, h * 0.52), (b - 0.03, t, h * 0.52), 0.025);
                    wire_mesh(
                        m,
                        [
                            l.p(a + 0.03, t, 0.26),
                            l.p(b - 0.03, t, 0.26),
                            l.p(b - 0.03, t, h - 0.04),
                            l.p(a + 0.03, t, h - 0.04),
                        ],
                    );
                    if k % 2 == 0 && b - a > 1.6 {
                        let c = (a + b) / 2.0;
                        l.cuboid(m, SOCK_WHITE, c - 0.3, t - 0.014, h * 0.56, c + 0.3, t + 0.014, h * 0.56 + 0.4);
                        l.cuboid(
                            m,
                            BOOM_RED,
                            c - 0.26,
                            t - 0.017,
                            h * 0.56 + 0.27,
                            c + 0.26,
                            t + 0.017,
                            h * 0.56 + 0.36,
                        );
                    }
                }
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
        // the manhole's lid and handle, a vent and a fill cap, a seam round the middle
        m.prism(STEEL, l.p(cs, ct, zc + r + 0.09), l.p(cs, ct, zc + r + 0.115), 0.24, 10);
        l.bar(m, STEEL_DARK, (cs - 0.1, ct, zc + r + 0.13), (cs + 0.1, ct, zc + r + 0.13), 0.03);
        let q = len * 0.17;
        m.prism(STEEL_DARK, l.p(cs + q, ct, zc + r - 0.05), l.p(cs + q, ct, zc + r + 0.2), 0.05, 6);
        m.prism(STEEL_DARK, l.p(cs + q, ct, zc + r + 0.17), l.p(cs + q, ct, zc + r + 0.21), 0.09, 6);
        m.prism(PUMP, l.p(cs - q, ct, zc + r - 0.05), l.p(cs - q, ct, zc + r + 0.1), 0.1, 8);
        m.prism(STEEL, l.p(cs + q * 2.0 - 0.02, ct, zc), l.p(cs + q * 2.0 + 0.02, ct, zc), r + 0.01, 14);
        // footings under the saddles; the outlet under the belly, out to a valve on the -t side
        for s in [len * 0.25, len * 0.75] {
            l.cuboid(m, CONCRETE, s - 0.32, ct - r * 0.9, -0.08, s + 0.32, ct + r * 0.9, 0.1);
        }
        let end = ct - r * 0.85;
        m.prism(PIPE, l.p(cs, ct, zc - r + 0.06), l.p(cs, ct, 0.2), 0.07, 8);
        m.prism(PIPE, l.p(cs, ct, 0.26), l.p(cs, end, 0.26), 0.07, 8);
        m.prism(VALVE, l.p(cs, end + 0.3, 0.26), l.p(cs, end + 0.12, 0.26), 0.11, 8);
        m.prism(STEEL_DARK, l.p(cs, end + 0.03, 0.26), l.p(cs, end - 0.01, 0.26), 0.13, 8);
        m.prism(STEEL_DARK, l.p(cs, end + 0.21, 0.3), l.p(cs, end + 0.21, 0.56), 0.02, 5);
        m.prism(VALVE, l.p(cs, end + 0.21, 0.55), l.p(cs, end + 0.21, 0.58), 0.12, 8);
        // a name plate on one end, a gauge on the other
        m.prism(SOCK_WHITE, l.p(0.0, ct, zc), l.p(0.03, ct, zc), r * 0.25, 8);
        m.prism(STEEL_DARK, l.p(len - 0.03, ct, zc), l.p(len, ct, zc), r * 0.24, 10);
        m.prism(SOCK_WHITE, l.p(len - 0.02, ct, zc), l.p(len + 0.008, ct, zc), r * 0.17, 10);
        l.bar(m, BOOM_RED, (len + 0.012, ct, zc), (len + 0.012, ct + r * 0.1, zc + r * 0.1), 0.02);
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
    for z in [h * 0.3, h * 0.68] {
        for ds in [-0.22f32, 0.22] {
            l.bar(m, STEEL_DARK, (cs + ds, ct - r - 0.03, z), (cs + ds, ct - r * 0.94, z), 0.04);
        }
    }
    // a concrete ring under it, a rim under the lid, a painted band, a cap and a vent on the lid
    let white = ctx.settings.text("paint") == "white";
    m.prism(CONCRETE, l.p(cs, ct, -0.05), l.p(cs, ct, 0.12), r * 1.015, 14);
    m.prism(STEEL_DARK, l.p(cs, ct, h - lid - 0.07), l.p(cs, ct, h - lid + 0.015), r * 1.008, 14);
    let band = (h - lid) * 0.8;
    m.prism(if white { PIPE } else { CAB_TRIM }, l.p(cs, ct, band), l.p(cs, ct, band + 0.22), r * 0.992, 14);
    m.prism(STEEL_DARK, l.p(cs, ct, h - 0.07), l.p(cs, ct, h + 0.04), 0.27, 8);
    m.prism(STEEL_DARK, l.p(cs + r * 0.5, ct, h - lid * 0.6), l.p(cs + r * 0.5, ct, h + 0.06), 0.05, 6);
    m.prism(STEEL_DARK, l.p(cs + r * 0.5, ct, h + 0.04), l.p(cs + r * 0.5, ct, h + 0.08), 0.09, 6);
    // a low rail round the lid's edge
    let rail = 0.4f32.min(lid + 0.04);
    let post = |k: u32, z: f32| {
        let a = TAU * (k as f32 + 0.5) / 10.0;
        l.p(cs + r * 0.94 * a.cos(), ct + r * 0.94 * a.sin(), z)
    };
    for k in 0..10 {
        m.bar(GALV, post(k, h - lid), post(k, h - lid + rail), 0.035);
        m.bar(GALV, post(k, h - lid + rail), post(k + 1, h - lid + rail), 0.03);
    }
    // in the box's corners, where the round shell leaves room: a manhole, the outlet with its valve, a level
    // gauge
    let d = std::f32::consts::FRAC_1_SQRT_2;
    let at = |ds: f32, dt: f32, f: f32, z: f32| l.p(cs + ds * d * r * f, ct + dt * d * r * f, z);
    let (mz, mr) = ((h * 0.22).max(0.55), (r * 0.2).min(0.3));
    m.prism(STEEL_DARK, at(1.0, 1.0, 0.9, mz), at(1.0, 1.0, 1.06, mz), mr, 10);
    m.prism(STEEL, at(1.0, 1.0, 1.05, mz), at(1.0, 1.0, 1.09, mz), mr * 0.86, 10);
    m.bar(STEEL_DARK, at(1.0, 1.0, 1.11, mz - mr * 0.3), at(1.0, 1.0, 1.11, mz + mr * 0.3), 0.03);
    let pr = (r * 0.07).clamp(0.05, 0.1);
    m.prism(PIPE, at(-1.0, 1.0, 0.9, 0.35), at(-1.0, 1.0, 1.22, 0.35), pr, 8);
    m.prism(VALVE, at(-1.0, 1.0, 1.04, 0.35), at(-1.0, 1.0, 1.13, 0.35), pr * 1.5, 8);
    m.prism(STEEL_DARK, at(-1.0, 1.0, 1.2, 0.35), at(-1.0, 1.0, 1.24, 0.35), pr * 1.8, 8);
    m.prism(STEEL_DARK, at(-1.0, 1.0, 1.085, 0.35), at(-1.0, 1.0, 1.085, 0.35 + pr + 0.25), 0.02, 5);
    m.prism(VALVE, at(-1.0, 1.0, 1.085, 0.33 + pr + 0.25), at(-1.0, 1.0, 1.085, 0.36 + pr + 0.25), 0.12, 8);
    let g = 1.0 + 0.03 / r;
    let top = h - lid - 0.25;
    m.bar(SOCK_WHITE, at(1.0, -1.0, g, 0.4), at(1.0, -1.0, g, top), 0.07);
    for k in 0..5 {
        let z = 0.5 + (top - 0.7) * k as f32 / 4.0;
        m.bar(STEEL_DARK, at(1.0, -1.0, g, z), at(1.0, -1.0, g, z + 0.03), 0.085);
    }
    let z = 0.4 + (top - 0.4) * 0.62;
    m.bar(BOOM_RED, at(1.0, -1.0, g, z), at(1.0, -1.0, g, z + 0.08), 0.1);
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
        // the saddle's clamp bolts
        for t in [ct - r * 1.02, ct + r * 1.02] {
            m.prism(GALV, l.p(s, t, zc + r * 0.2), l.p(s, t, zc + r * 0.25 + 0.05), 0.025, 5);
        }
    }
    // a welded seam between the saddles, a white and a yellow band near each end
    for k in 1..n {
        let s = len * k as f32 / n as f32;
        m.prism(STEEL, l.p(s - 0.02, ct, zc), l.p(s + 0.02, ct, zc), r + 0.015, 10);
    }
    if len > 2.4 {
        for (s, sg) in [(0.45, 1.0f32), (len - 0.45, -1.0)] {
            m.prism(SOCK_WHITE, l.p(s, ct, zc), l.p(s + sg * 0.14, ct, zc), r + 0.01, 10);
            m.prism(Paint::LineYellow, l.p(s + sg * 0.17, ct, zc), l.p(s + sg * 0.22, ct, zc), r + 0.01, 10);
        }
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
        // the bonnet, the yoke up to the wheel, the wheel's spokes and hub, a drain cock beside it
        let wr = r * 0.95 + 0.08;
        m.frustum(VALVE, l.p(s, ct, zc + r * 0.5), l.p(s, ct, zc + r + 0.18), r * 0.75, 0.09, 8);
        for ds in [-0.1, 0.1] {
            l.bar(m, STEEL_DARK, (s + ds, ct, zc + r + 0.1), (s + ds, ct, top - 0.05), 0.035);
        }
        l.bar(m, STEEL_DARK, (s - wr * 0.9, ct, top + 0.02), (s + wr * 0.9, ct, top + 0.02), 0.04);
        l.bar(m, STEEL_DARK, (s, ct - wr * 0.9, top + 0.022), (s, ct + wr * 0.9, top + 0.022), 0.04);
        m.prism(STEEL_DARK, l.p(s, ct, top - 0.045), l.p(s, ct, top + 0.06), 0.06, 6);
        m.prism(STEEL_DARK, l.p(s + 0.5, ct, zc - r + 0.03), l.p(s + 0.5, ct, zc - r - 0.1), 0.03, 5);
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
