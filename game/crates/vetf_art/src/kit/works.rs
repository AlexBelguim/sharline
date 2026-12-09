//! Works pieces from `design/maps/KIT_REQUESTS.md` and RIMEWELL's list: the parts of lifts and hoists (KR-013,
//! KR-015), pole lines with their wires, containers (Harbour's, with snow), and road ribbons. Schemas:
//! `assets/data/kit/works.ron`.
//!
//! **Movers.** A lift's motion is the map's sim code, as LANTERN REEF's `movers.rs`. The kit gives the parts: what
//! stands still (rails, a mast, a winch house) and the car, each a piece. A car piece carries a `mover` id in its
//! settings: the map's sim finds the piece's solids by that id and drives them, and draws the car where it is. With
//! no mover code the car stands where it was placed.

use super::paints::*;
use super::site::wire_mesh;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::{Detail, Local, container};
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::{hoist_m, lift_m, pole_m};

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("lift_platform", lift_platform),
        code("lift_incline", lift_incline),
        code("hoist_mast", hoist_mast),
        code("pole_line", pole_line),
        code("container", kit_container),
        code("road_ribbon", road_ribbon),
    ]
}

const INSET: f32 = 0.012;

/// A post-and-rail guard along a line: posts about every 1.5 m, a top and a knee rail.
fn guard(m: &mut ArtMesh, l: &Local, paint: Paint, a: (f32, f32), b: (f32, f32), z: f32, h: f32) {
    let d = Vec2::new(b.0 - a.0, b.1 - a.1);
    let n = (d.length() / 1.5).ceil().max(1.0) as u32;
    for k in 0..=n {
        let p = Vec2::new(a.0, a.1) + d * (k as f32 / n as f32);
        m.prism(paint, l.p(p.x, p.y, z - 0.03), l.p(p.x, p.y, z + h), 0.03, 6);
    }
    for u in [1.0, 0.5] {
        l.bar(m, paint, (a.0, a.1, z + h * u - 0.03), (b.0, b.1, z + h * u - 0.03), 0.05);
    }
}

// ---- lift car (KR-013): a freight deck or a man-lift cage

fn lift_platform(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use lift_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    // the deck: a frame under a plate, a hazard edge at both ends
    l.cuboid(m, STEEL_DARK, 0.0, 0.0, 0.0, len, wid, DECK - 0.05);
    l.cuboid(m, STEEL, 0.04, 0.04, DECK - 0.07, len - 0.04, wid - 0.04, DECK);
    for (s0, s1) in [(0.06, 0.4), (len - 0.4, len - 0.06)] {
        l.cuboid(m, PUMP, s0, 0.1, DECK - 0.03, s1, wid - 0.1, DECK + 0.006);
    }
    // a guide shoe at each corner, where the car rides its rails
    for (s, t) in [(-0.1, 0.3), (-0.1, wid - 0.6), (len - 0.02, 0.3), (len - 0.02, wid - 0.6)] {
        l.cuboid(m, STEEL_DARK, s, t, 0.03, s + 0.12, t + 0.3, DECK + 0.3);
    }
    if ctx.settings.text("kind") == "cage" {
        // corner posts, a roof, wire mesh on three sides, a half gate across the open -s end
        let top = h - ROOF;
        for (s, t) in [(0.05, 0.05), (len - 0.05, 0.05), (len - 0.05, wid - 0.05), (0.05, wid - 0.05)] {
            m.prism(STEEL_DARK, l.p(s, t, DECK - 0.04), l.p(s, t, top + 0.03), 0.045, 6);
        }
        l.cuboid(m, STEEL_DARK, -0.03, -0.03, top, len + 0.03, wid + 0.03, h);
        let (z0, z1) = (DECK + 0.05, top - 0.05);
        wire_mesh(m, [l.p(0.1, 0.05, z0), l.p(len - 0.1, 0.05, z0), l.p(len - 0.1, 0.05, z1), l.p(0.1, 0.05, z1)]);
        wire_mesh(
            m,
            [
                l.p(0.1, wid - 0.05, z0),
                l.p(len - 0.1, wid - 0.05, z0),
                l.p(len - 0.1, wid - 0.05, z1),
                l.p(0.1, wid - 0.05, z1),
            ],
        );
        wire_mesh(
            m,
            [
                l.p(len - 0.05, 0.1, z0),
                l.p(len - 0.05, wid - 0.1, z0),
                l.p(len - 0.05, wid - 0.1, z1),
                l.p(len - 0.05, 0.1, z1),
            ],
        );
        for z in [DECK + 0.55, DECK + 1.05] {
            l.bar(m, PUMP, (0.05, 0.1, z), (0.05, wid - 0.1, z), 0.05);
        }
        return;
    }
    // freight: guards along both long sides, a yellow gate bar across each end
    guard(m, l, GALV, (0.3, 0.06), (len - 0.3, 0.06), DECK, RAIL);
    guard(m, l, GALV, (0.3, wid - 0.06), (len - 0.3, wid - 0.06), DECK, RAIL);
    for s in [0.12, len - 0.12] {
        for t in [0.06, wid - 0.06] {
            m.prism(PUMP, l.p(s, t, DECK - 0.03), l.p(s, t, DECK + RAIL), 0.045, 6);
        }
        l.bar(m, PUMP, (s, 0.06, DECK + RAIL - 0.08), (s, wid - 0.06, DECK + RAIL - 0.08), 0.06);
    }
}

// ---- inclined hoist (KR-013 `incline`): the rails and the winch house; its car is a `lift_platform`

fn lift_incline(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use lift_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (house, rise) = (HOUSE.min(len * 0.4), (h - HOUSE_H).max(0.5));
    let run = len - house;
    let ct = wid / 2.0;
    let gauge = (wid * 0.5).min(1.6);
    // two rails up the slope from the ground at s = 0 to the house's floor, sleepers across, trestles under them
    for dt in [-gauge / 2.0, gauge / 2.0] {
        l.bar(m, STEEL_DARK, (0.0, ct + dt, 0.12), (run + 0.2, ct + dt, rise + 0.12), 0.12);
    }
    let n = (run / 1.2).ceil() as u32;
    for k in 0..=n {
        let u = k as f32 / n as f32;
        l.bar(
            m,
            WOOD_DARK,
            (run * u, ct - gauge / 2.0 - 0.2, rise * u + 0.04),
            (run * u, ct + gauge / 2.0 + 0.2, rise * u + 0.04),
            0.1,
        );
    }
    let trestles = (run / 4.0).floor() as u32;
    for k in 1..=trestles {
        let u = k as f32 / (trestles + 1) as f32;
        let (s, z) = (run * u, rise * u);
        if z < 0.6 {
            continue;
        }
        for dt in [-gauge / 2.0, gauge / 2.0] {
            l.bar(m, STEEL, (s, ct + dt * 1.5, 0.0), (s, ct + dt, z - 0.02), 0.1);
        }
        l.bar(m, STEEL, (s, ct - gauge * 0.62, z * 0.5), (s, ct + gauge * 0.62, z * 0.5), 0.07);
    }
    // the haul cable up the middle
    l.bar(m, ROPE, (0.6, ct, 0.3), (run + 0.3, ct, rise + 0.45), 0.03);
    // the winch house on legs at the top: clad walls, an open front toward the rails, the drum inside
    for (s, t) in [(run + 0.1, 0.1), (len - 0.22, 0.1), (len - 0.22, wid - 0.22), (run + 0.1, wid - 0.22)] {
        l.cuboid(m, STEEL, s, t, 0.0, s + 0.12, t + 0.12, rise + 0.03);
    }
    l.cuboid(m, STEEL_DARK, run, 0.0, rise, len, wid, rise + 0.14);
    let (z0, z1) = (rise + 0.1, h - 0.1);
    l.cuboid(m, CAB, run + 0.9, 0.03, z0, len - 0.03, 0.1, z1);
    l.cuboid(m, CAB, run + 0.9, wid - 0.1, z0, len - 0.03, wid - 0.03, z1);
    l.cuboid(m, CAB, len - 0.1, 0.1, z0, len - 0.03, wid - 0.1, z1);
    l.cuboid(m, CAB_TRIM, run + 0.9 + INSET, 0.005, z0 + 0.5, len - 0.03 - INSET, 0.05, z0 + 0.62);
    l.cuboid(m, STEEL_DARK, run - 0.2, -0.15, h - 0.12, len + 0.15, wid + 0.15, h);
    l.drum(m, STEEL_DARK, run + 1.3, rise + 0.75, ct - 0.5, ct + 0.5, 0.42, 10);
    l.cuboid(m, PUMP, run + 1.0, ct + 0.55, rise + 0.14 - 0.02, run + 1.7, ct + 0.95, rise + 1.0);
}

// ---- hoist mast (KR-015)

fn hoist_mast(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use hoist_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let c = LEG / 2.0;
    let corners = [(c, c), (len - c, c), (len - c, wid - c), (c, wid - c)];
    for (s, t) in corners {
        l.cuboid(m, PUMP, s - c, t - c, 0.0, s + c, t + c, h);
    }
    // lattice: a ring and one diagonal per face per bay, the diagonals turning about
    let bays = (h / 1.5).round().max(1.0) as u32;
    let bay = h / bays as f32;
    for b in 0..bays {
        let (z0, z1) = (b as f32 * bay + 0.06, (b + 1) as f32 * bay - 0.06);
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            l.bar(m, STEEL_DARK, (p.0, p.1, z1), (q.0, q.1, z1), 0.05);
            let (from, to) = if (b + i as u32) % 2 == 0 { (p, q) } else { (q, p) };
            l.bar(m, STEEL_DARK, (from.0, from.1, z0), (to.0, to.1, z1 - 0.05), 0.04);
        }
    }
    // the rack the platform climbs, on the landing side's face
    let side = ctx.settings.text("landing_side");
    // the landing side's outward direction and a point on that face's middle
    let (dir, mid) = match side {
        "n" => (Vec2::Y, Vec2::new(len / 2.0, wid)),
        "e" => (Vec2::X, Vec2::new(len, wid / 2.0)),
        "w" => (-Vec2::X, Vec2::new(0.0, wid / 2.0)),
        _ => (-Vec2::Y, Vec2::new(len / 2.0, 0.0)),
    };
    let across = Vec2::new(-dir.y, dir.x);
    let rack = mid + dir * 0.05;
    l.bar(m, STEEL_DARK, (rack.x, rack.y, 0.1), (rack.x, rack.y, h - 0.1), 0.1);
    // the rack's teeth, as rungs
    let teeth = (h / 0.6) as u32;
    for k in 1..teeth {
        let (a, b, z) = (rack - across * 0.09 + dir * 0.03, rack + across * 0.09 + dir * 0.03, k as f32 * 0.6);
        l.bar(m, GALV, (a.x, a.y, z), (b.x, b.y, z), 0.035);
    }
    // the base frame, hazard collars on the legs, a cap with a beacon on the mast's top
    l.cuboid(m, STEEL_DARK, -0.18, -0.18, -0.02, len + 0.18, wid + 0.18, 0.07);
    for (s, t) in corners {
        l.cuboid(m, Paint::Hazard, s - c - 0.012, t - c - 0.012, 0.07, s + c + 0.012, t + c + 0.012, 0.6);
        m.prism(GALV, l.p(s, t, 0.065), l.p(s, t, 0.11), c + 0.06, 6);
    }
    l.cuboid(m, STEEL_DARK, -0.03, -0.03, h - 0.06, len + 0.03, wid + 0.03, h + 0.05);
    super::detail::beacon(m, l.p(len / 2.0, wid / 2.0, h + 0.045));
    // two pairs of ties back to the wall or scaffold behind it, a plate on each
    let back = mid - dir * (if dir.x.abs() > 0.5 { len } else { wid });
    for z in [h * 0.45, h * 0.82] {
        for sgn in [-1.0f32, 1.0] {
            let (a, b) = (back + across * 0.5 * sgn, back - dir * 0.9 + across * 0.75 * sgn);
            l.bar(m, STEEL_DARK, (a.x, a.y, z), (b.x, b.y, z + 0.1), 0.06);
            let (p, q) = (b - across * 0.12 - dir * 0.03, b + across * 0.12 + dir * 0.03);
            l.cuboid(m, STEEL, p.x.min(q.x), p.y.min(q.y), z - 0.05, p.x.max(q.x), p.y.max(q.y), z + 0.25);
        }
    }
    // the cable bin beside the foot with its coil, a control box on a post
    let bin = mid - dir * 0.5 + across * (0.75 + 0.5);
    m.prism(STEEL_DARK, l.p(bin.x, bin.y, 0.0), l.p(bin.x, bin.y, 0.55), 0.32, 8);
    m.prism(HOSE, l.p(bin.x, bin.y, 0.5), l.p(bin.x, bin.y, 0.62), 0.25, 8);
    l.bar(m, HOSE, (bin.x, bin.y, 0.6), (rack.x + across.x * 0.2, rack.y + across.y * 0.2, 2.4), 0.035);
    let post = mid + dir * 0.4 - across * (0.75 + 0.55);
    l.bar(m, GALV, (post.x, post.y, 0.0), (post.x, post.y, 1.25), 0.05);
    l.cuboid(m, PUMP, post.x - 0.13, post.y - 0.13, 1.0, post.x + 0.13, post.y + 0.13, 1.4);
    let face = post + dir * 0.13;
    let (p, q) = (face - across * 0.08, face + across * 0.08 + dir * 0.02);
    l.cuboid(m, STEEL_DARK, p.x.min(q.x), p.y.min(q.y), 1.08, p.x.max(q.x), p.y.max(q.y), 1.32);
    let (p, q) = (face - across * 0.03 + dir * 0.015, face + across * 0.03 + dir * 0.035);
    l.cuboid(m, BOOM_RED, p.x.min(q.x), p.y.min(q.y), 1.22, p.x.max(q.x), p.y.max(q.y), 1.28);
    // the landing gantry at the top: a floor out from the mast, guards on its three open sides
    let (g0, g1, half) = (mid + dir * 0.12, mid + dir * (0.12 + GANTRY), GANTRY_W / 2.0);
    let z = h - GANTRY_DROP;
    let quad = |a: Vec2, b: Vec2| (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
    let (x0, y0, x1, y1) = quad(g0 - across * half, g1 + across * half);
    l.cuboid(m, STEEL, x0, y0, z - 0.12, x1, y1, z);
    for sgn in [-1.0, 1.0] {
        let (a, b) = (g0 + across * half * sgn * 0.96, g1 + across * half * sgn * 0.96 - dir * 0.04);
        guard(m, l, GALV, (a.x, a.y), (b.x, b.y), z, 1.1);
        // a brace from the mast under the floor
        let foot = mid + across * half * sgn * 0.6;
        let tip = g1 + across * half * sgn * 0.6;
        l.bar(m, STEEL_DARK, (foot.x, foot.y, z - 1.4), (tip.x, tip.y, z - 0.12), 0.07);
        // a toe board along the side
        let (p, q) = (
            g0 + dir * 0.03 + across * (half * sgn * 0.96 - 0.015),
            g1 - dir * 0.17 + across * (half * sgn * 0.96 + 0.015),
        );
        l.cuboid(m, PUMP, p.x.min(q.x), p.y.min(q.y), z - 0.01, p.x.max(q.x), p.y.max(q.y), z + 0.14);
    }
    // the gantry's outer end: a hazard edge on the floor, a drop bar across at waist height
    let (p, q) = (g1 - dir * 0.14 - across * half, g1 + dir * 0.012 + across * half);
    l.cuboid(m, Paint::Hazard, p.x.min(q.x), p.y.min(q.y), z - 0.13, p.x.max(q.x), p.y.max(q.y), z + 0.012);
    let (a, b) = (g1 - dir * 0.04 - across * half * 0.96, g1 - dir * 0.04 + across * half * 0.96);
    l.bar(m, BOOM_RED, (a.x, a.y, z + 1.0), (b.x, b.y, z + 1.0), 0.06);
    l.bar(m, BOOM_RED, (a.x, a.y, z + 0.55), (b.x, b.y, z + 0.55), 0.04);
    if ctx.settings.flag("cage") {
        // the caged platform at rest at the mast's foot, on the landing side (the map's mover lifts it)
        let (a, b) = (g0 + dir * 0.06 - across * (CAGE / 2.0), g0 + dir * (0.06 + CAGE) + across * (CAGE / 2.0));
        let (x0, y0, x1, y1) = quad(a, b);
        l.cuboid(m, STEEL, x0, y0, 0.05, x1, y1, 0.17);
        for (s, t) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
            m.prism(STEEL_DARK, l.p(s, t, 0.1), l.p(s, t, CAGE_H), 0.035, 6);
        }
        l.cuboid(m, STEEL_DARK, x0 - 0.03, y0 - 0.03, CAGE_H, x1 + 0.03, y1 + 0.03, CAGE_H + 0.06);
        // a hazard kick band round its foot, the drive on its roof, a gate bar on its open side
        l.cuboid(m, Paint::Hazard, x0 - 0.015, y0 - 0.015, 0.16, x1 + 0.015, y1 + 0.015, 0.34);
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        l.cuboid(m, PUMP, mx - 0.3, my - 0.25, CAGE_H + 0.05, mx + 0.3, my + 0.25, CAGE_H + 0.42);
        m.prism(STEEL_DARK, l.p(mx - 0.38, my, CAGE_H + 0.24), l.p(mx + 0.38, my, CAGE_H + 0.24), 0.13, 8);
        if dir.x.abs() <= 0.5 {
            let y = if dir.y > 0.0 { y1 } else { y0 };
            l.bar(m, BOOM_RED, (x0 + 0.04, y, 1.05), (x1 - 0.04, y, 1.05), 0.05);
        } else {
            l.bar(m, BOOM_RED, (x0, y0 + 0.04, 1.05), (x0, y1 - 0.04, 1.05), 0.05);
        }
        let (z0, z1) = (0.2, CAGE_H - 0.04);
        wire_mesh(m, [l.p(x0, y0, z0), l.p(x1, y0, z0), l.p(x1, y0, z1), l.p(x0, y0, z1)]);
        wire_mesh(m, [l.p(x0, y1, z0), l.p(x1, y1, z0), l.p(x1, y1, z1), l.p(x0, y1, z1)]);
        if dir.x.abs() > 0.5 {
            let x = if dir.x > 0.0 { x1 } else { x0 };
            wire_mesh(m, [l.p(x, y0, z0), l.p(x, y1, z0), l.p(x, y1, z1), l.p(x, y0, z1)]);
        }
    }
}

// ---- pole line, with or without its wires (KR-004 `state`)

fn pole_line(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use pole_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let n = (len / ctx.settings.num("every_m").max(5.0)).round().max(1.0) as u32;
    let state = ctx.settings.text("state");
    let wires = ctx.settings.flag("wires");
    let arm = (wid / 2.0 - 0.05).min(1.1);
    // each pole's foot and head: upright, leaning toward +t, or down along +t on the ground
    let pole = |k: u32| {
        let s = POLE_R + (len - 2.0 * POLE_R) * k as f32 / n as f32;
        let lean: f32 = match state {
            "leaning" => 0.18 + 0.2 * crate::harbour::mesh::hash01(k as f32, 2.0, ctx.seed),
            "down" => 1.5,
            _ => 0.0,
        };
        (Vec3::new(s, ct, -0.3), Vec3::new(s, ct + h * lean.sin(), (h * lean.cos()).max(POLE_R)))
    };
    for k in 0..=n {
        let (foot, head) = pole(k);
        m.frustum(WOOD_DARK, l.p(foot.x, foot.y, foot.z), l.p(head.x, head.y, head.z), POLE_R, POLE_R * 0.7, 6);
        // the crossarm a little under the head, three insulators on it
        let at = foot + (head - foot) * 0.93;
        l.bar(m, WOOD, (at.x, at.y - arm, at.z), (at.x, at.y + arm, at.z), 0.12);
        for dt in [-arm * 0.9, 0.0, arm * 0.9] {
            m.prism(GLASS, l.p(at.x, at.y + dt, at.z + 0.04), l.p(at.x, at.y + dt, at.z + 0.2), 0.05, 6);
        }
        if !wires || k == n {
            continue;
        }
        let (f1, h1) = pole(k + 1);
        let to = f1 + (h1 - f1) * 0.93;
        let sag = (to.x - at.x) * if state == "standing" { 0.035 } else { 0.07 };
        for dt in [-arm * 0.9, 0.0, arm * 0.9] {
            for i in 0..5 {
                let p = |u: f32| {
                    let q = at + (to - at) * u;
                    (q.x, q.y + dt, (q.z + 0.2 - sag * 4.0 * u * (1.0 - u)).max(0.04))
                };
                l.bar(m, WIRE, p(i as f32 / 5.0), p((i + 1) as f32 / 5.0), 0.03);
            }
        }
    }
}

// ---- container (Harbour's, with snow on it where the map has snow)

fn kit_container(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let h = ctx.size[2];
    let snow = ctx.env.snow_m > 0.0 && ctx.settings.flag("snow_cap");
    let cap = if snow { 0.08 } else { 0.0 };
    container(&mut out.mesh, l, h - cap, ctx.settings.int("colour").clamp(0, 7) as u8, Detail::Full);
    if snow {
        l.cuboid(&mut out.mesh, Paint::SnowCrest, 0.2, 0.2, h - cap, l.len - 0.2, l.wid - 0.2, h);
    }
}

// ---- road ribbon: a strip along a path

/// The road's surface over the ground and its tracks over the surface (m): decals, a hair apart.
const ROAD_Z: f32 = 0.02;
const TRACK_Z: f32 = 0.032;
/// Between two points of the ribbon as drawn, and the stretch over which a windrow rises from nothing at an end.
const ROAD_STEP_M: f32 = 3.0;
const WINDROW_TAPER_M: f32 = 5.0;

fn road_ribbon(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    // along the path's points, or down the middle of the box
    let given: Vec<Vec3> = if ctx.path.len() >= 2 {
        ctx.path.iter().map(|p| Vec3::from_array(*p)).collect()
    } else {
        vec![Vec3::new(0.0, wid / 2.0, 0.0), Vec3::new(len, wid / 2.0, 0.0)]
    };
    // cut into short steps, so the banks can taper and a long span follows its ends' heights
    let mut pts = vec![given[0]];
    for w in given.windows(2) {
        let n = ((w[1] - w[0]).length() / ROAD_STEP_M).ceil().max(1.0) as u32;
        pts.extend((1..=n).map(|k| w[0].lerp(w[1], k as f32 / n as f32)));
    }
    let mut along = vec![0.0f32];
    for w in pts.windows(2) {
        along.push(along[along.len() - 1] + (w[1] - w[0]).length());
    }
    let total = along[along.len() - 1];
    let half = wid / 2.0;
    let windrow = ctx.settings.num("windrow");
    let (surface, dark, track) = match ctx.settings.text("surface") {
        "gravel" => (GRAVEL, GRAVEL_DARK, GRAVEL_TRACK),
        "asphalt" => (ASPHALT, ASPHALT_DARK, ASPHALT_TRACK),
        _ => (PACKED, PACKED_DARK, PACKED_TRACK),
    };
    // each point's sideways direction: across the mean of the spans meeting there
    let side: Vec<Vec3> = (0..pts.len())
        .map(|i| {
            let a = pts[i.saturating_sub(1)];
            let b = pts[(i + 1).min(pts.len() - 1)];
            let d = (b - a).with_z(0.0).normalize_or_zero();
            Vec3::new(-d.y, d.x, 0.0)
        })
        .collect();
    let up = Vec3::Z;
    let at = |k: usize, off: f32, z: f32| pts[k] + side[k] * off + up * z;
    // a windrow's height at a point: nothing at the ribbon's two ends
    let rise = |k: usize| {
        let u = (along[k].min(total - along[k]) / WINDROW_TAPER_M).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    for i in 0..pts.len() - 1 {
        let strip = |m: &mut ArtMesh, paint: Paint, a: f32, b: f32, z: f32| {
            m.poly(paint, &[at(i, a, z), at(i, b, z), at(i + 1, b, z), at(i + 1, a, z)], up);
        };
        strip(m, surface, -half, half, ROAD_Z);
        if ctx.settings.flag("ruts") {
            // a worn lane each way, and in each the two tyre tracks
            for lane in [-half * 0.45, half * 0.45] {
                let w = (half * 0.34).min(1.3);
                strip(m, dark, lane - w, lane + w, TRACK_Z);
                for tyre in [-w * 0.62, w * 0.62] {
                    strip(m, track, lane + tyre - 0.17, lane + tyre + 0.17, TRACK_Z + 0.012);
                }
            }
        }
        if windrow > 0.02 {
            // the ploughed bank outside each edge: a low rounded heap in three faces
            let (bw, bh) = (1.0 + 1.2 * windrow, 0.1 + 0.32 * windrow);
            let (h0, h1) = (bh * rise(i), bh * rise(i + 1));
            if h0.max(h1) < 0.01 {
                continue;
            }
            for sgn in [-1.0f32, 1.0] {
                let prof = [(0.05, 0.0), (0.3, 0.8), (0.55, 1.0), (1.0, 0.0)];
                for (j, w) in prof.windows(2).enumerate() {
                    let (a, b) = ((half + bw * w[0].0) * sgn, (half + bw * w[1].0) * sgn);
                    let paint = if j == 0 { SNOW_SHADE } else { SNOW };
                    let n = up * (bw * (w[1].0 - w[0].0)) - side[i] * sgn * (bh * (w[1].1 - w[0].1));
                    m.poly(
                        paint,
                        &[
                            at(i, a, h0 * w[0].1 - 0.02),
                            at(i + 1, a, h1 * w[0].1 - 0.02),
                            at(i + 1, b, h1 * w[1].1 - 0.02),
                            at(i, b, h0 * w[1].1 - 0.02),
                        ],
                        n,
                    );
                }
            }
        }
    }
    // marker poles outside both edges: a thin orange pole with a reflective top
    let every = ctx.settings.num("poles_every_m");
    if every >= 5.0 {
        let n = (total / every).floor() as u32;
        let first = (total - n as f32 * every) / 2.0;
        for k in 0..=n {
            let d = first + k as f32 * every;
            let i = along.partition_point(|a| *a < d).clamp(1, pts.len() - 1);
            let u = ((d - along[i - 1]) / (along[i] - along[i - 1]).max(1e-3)).clamp(0.0, 1.0);
            let (c, sd) = (pts[i - 1].lerp(pts[i], u), side[i - 1].lerp(side[i], u).normalize_or_zero());
            for sgn in [-1.0f32, 1.0] {
                let foot = c + sd * (half + 0.45) * sgn;
                m.prism(FLAG, foot - up * 0.2, foot + up * (h - 0.3), 0.03, 6);
                m.prism(REFLECTOR, foot + up * (h - 0.3 - INSET), foot + up * h, 0.055, 6);
            }
        }
    }
}
