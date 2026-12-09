//! RIMEWELL's worked surfaces, drawn smooth over the ground's 2 m cells: the traverse road (packed, its ruts, the
//! plough's windrows and the flag line), the blue-ice fields (a wind-scoured rim, a deeper middle, cracks), the
//! brine pits' frozen skins, the leads' refrozen margins and cracked panels, the footpaths along the hand lines and
//! the snowcats' tracks across the open snow.
//!
//! The ground under the road and the blue ice is drawn as plain snow (the 2 m cells would draw their edges as
//! stairs); each region here is an implicit shape (`f(x, y) <= 0`) clipped out of the collision's own triangles, so
//! its edge is a smooth line and every vertex lies on the ground's planes, [`LIFT`] over them.

use super::Tone;
use super::dressing::{Dressing, Ground, LIFT, clear, tri};
use super::paint_for;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_rimewell::data::Data;
use vetf_map_rimewell::layout;
use vetf_map_rimewell::{ground as g, ice};
use vetf_sim::level::Level;

/// Smooth value noise in -1..1, `scale` metres to a lattice step.
pub fn noise(x: f32, y: f32, scale: f32, salt: u32) -> f32 {
    let (fx, fy) = (x / scale, y / scale);
    let (ix, iy) = (fx.floor(), fy.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(fx - ix), s(fy - iy));
    let h = |a: f32, b: f32| hash01(a, b, salt) * 2.0 - 1.0;
    let (a, b, c, d) = (h(ix, iy), h(ix + 1.0, iy), h(ix, iy + 1.0), h(ix + 1.0, iy + 1.0));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// Fills `{ f <= 0 }` inside the box `(x0, y0, x1, y1)`: each of the collision's 2 m triangles there clipped by `f`
/// (linear along its edges), `lift` over the ground; cells whose middle fails `keep` are skipped.
#[allow(clippy::too_many_arguments)]
pub fn fill(
    m: &mut ArtMesh,
    gr: &Ground,
    paint: Paint,
    bx: (f32, f32, f32, f32),
    lift: f32,
    f: &dyn Fn(f32, f32) -> f32,
    keep: &dyn Fn(Vec2) -> bool,
) {
    let (ox, oy) = (g::ORIGIN[0], g::ORIGIN[1]);
    let i0 = (((bx.0 - ox) / g::CELL).floor().max(0.0)) as usize;
    let j0 = (((bx.1 - oy) / g::CELL).floor().max(0.0)) as usize;
    let i1 = (((bx.2 - ox) / g::CELL).ceil() as usize).min(g::NX - 1);
    let j1 = (((bx.3 - oy) / g::CELL).ceil() as usize).min(g::NY - 1);
    if i1 <= i0 || j1 <= j0 {
        return;
    }
    let w = i1 - i0 + 1;
    let at = |i: usize, j: usize| Vec2::new(ox + i as f32 * g::CELL, oy + j as f32 * g::CELL);
    let mut val = Vec::with_capacity(w * (j1 - j0 + 1));
    for j in j0..=j1 {
        for i in i0..=i1 {
            let p = at(i, j);
            val.push(f(p.x, p.y));
        }
    }
    let v = |i: usize, j: usize| val[(j - j0) * w + (i - i0)];
    for j in j0..j1 {
        for i in i0..i1 {
            let c = [v(i, j), v(i + 1, j), v(i, j + 1), v(i + 1, j + 1)];
            if c.iter().all(|&k| k > 0.0) {
                continue;
            }
            if !keep(at(i, j) + Vec2::splat(g::CELL / 2.0)) {
                continue;
            }
            let p = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
            // the collision's split: south-west to north-east
            for t in [[0, 1, 3], [0, 3, 2]] {
                let mut poly: Vec<Vec2> = Vec::with_capacity(4);
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    let (fa, fb) = (c[a], c[b]);
                    if fa <= 0.0 {
                        poly.push(p[a]);
                    }
                    if (fa <= 0.0) != (fb <= 0.0) {
                        let s = fa / (fa - fb);
                        poly.push(p[a].lerp(p[b], s));
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                let q: Vec<Vec3> = poly.iter().map(|v| v.extend(gr.z(v.x, v.y) + lift)).collect();
                for k in 1..q.len() - 1 {
                    tri(m, paint, q[0], q[k], q[k + 1]);
                }
            }
        }
    }
}

/// A thin ribbon draped along `pts` (`half` its half width), `lift` over the ground.
fn ribbon(m: &mut ArtMesh, gr: &Ground, paint: Paint, pts: &[Vec2], half: f32, lift: f32) {
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = (b - a).normalize_or_zero().perp() * half;
        let q = [a - n, b - n, b + n, a + n].map(|v| v.extend(gr.z(v.x, v.y) + lift));
        tri(m, paint, q[0], q[1], q[2]);
        tri(m, paint, q[0], q[2], q[3]);
    }
}

/// Distance from `p` to a polyline.
fn dist(line: &[Vec2], p: Vec2) -> f32 {
    let mut best = f32::INFINITY;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        best = best.min(p.distance(a + d * t));
    }
    best
}

/// A road's centre line with its corners rounded (radius up to 14 m).
fn rounded(pts: &[Vec2]) -> Vec<Vec2> {
    let n = pts.len();
    let mut out = vec![pts[0]];
    for k in 1..n - 1 {
        let p = pts[k];
        let (prev, next) = (pts[k - 1], pts[k + 1]);
        let (d0, d1) = ((p - prev).normalize(), (next - p).normalize());
        let turn = d0.angle_to(d1);
        let r = 14.0f32.min(0.4 * p.distance(prev).min(p.distance(next)) / (turn.abs() / 2.0).tan().max(1e-3));
        let t = r * (turn.abs() / 2.0).tan();
        if turn.abs() < 0.02 || t < 0.1 {
            out.push(p);
            continue;
        }
        let (a, b) = (p - d0 * t, p + d1 * t);
        let side = if turn > 0.0 { d0.perp() } else { -d0.perp() };
        let c = a + side * r;
        let (a0, a1) = ((a - c).to_angle(), (b - c).to_angle());
        let mut da = a1 - a0;
        while da > std::f32::consts::PI {
            da -= std::f32::consts::TAU;
        }
        while da < -std::f32::consts::PI {
            da += std::f32::consts::TAU;
        }
        let steps = ((r * da.abs()) / 2.0).ceil().max(2.0) as usize;
        for s in 0..=steps {
            out.push(c + Vec2::from_angle(a0 + da * s as f32 / steps as f32) * r);
        }
    }
    out.push(pts[n - 1]);
    out
}

/// The story layout's roads (`rimewell.ron` `terrain.roads`): the ones in use (ploughed, with windrows and flags) and
/// the drifted tracks (faint tracks only; their flag lines are kit pieces).
pub struct Roads {
    /// Each road in use: its rounded centre line and half its width.
    pub used: Vec<(Vec<Vec2>, f32)>,
    pub drifted: Vec<Vec<Vec2>>,
}

impl Roads {
    pub fn new() -> Self {
        let mut r = Roads { used: Vec::new(), drifted: Vec::new() };
        for road in g::roads() {
            let pts: Vec<Vec2> = road.line.iter().map(|&p| Vec2::from(p)).collect();
            if road.in_use {
                r.used.push((rounded(&pts), road.width_m / 2.0));
            } else {
                r.drifted.push(rounded(&pts));
            }
        }
        r
    }

    /// How far `p` is outside the nearest road in use's ragged edge (negative: on the road).
    pub fn sd(&self, p: Vec2) -> f32 {
        let ragged = 0.35 * noise(p.x, p.y, 9.0, 301);
        self.used.iter().map(|(l, half)| dist(l, p) - half).fold(f32::INFINITY, f32::min) - ragged
    }
}

/// Points every `step` metres along a polyline, with the direction there.
fn stations(line: &[Vec2], step: f32) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    let mut carry = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = a.distance(b);
        if len < 1e-4 {
            continue;
        }
        let dir = (b - a) / len;
        let mut s = carry;
        while s < len {
            out.push((a + dir * s, dir));
            s += step;
        }
        carry = s - len;
    }
    out
}

/// Where the road may be drawn: not into a crevasse, a building's floor or a wall.
fn on_ground(gr: &Ground, level: &Level, v: Vec2) -> bool {
    let z = gr.z(v.x, v.y);
    gr.slope(v.x, v.y) < 20.0
        && g::crevasse_depth(v.x, v.y).is_none()
        && clear(level, v, Vec2::splat(0.05), z + 0.1, z + 1.0)
}

/// Builds every worked surface into the dressing.
pub fn build(d: &mut Dressing, gr: &Ground, level: &Level) {
    let road = &Roads::new();
    road_bed(d, gr, level, road);
    windrows(d, gr, level, road);
    flag_line(d, gr, level, road);
    blue_ice(d, gr, road);
    fan(d, gr, level, road);
    brine(d, gr);
    leads(d, gr);
    footpaths(d, gr, level, road);
    tracks(d, gr, level, road);
    skiway(d, gr, level);
}

// ---------------------------------------------------------------------------------------------- the road

/// The packed bed and the train's two ruts (a darker band and a cleated strip down each).
fn road_bed(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    let t = &vetf_map_rimewell::data::Data::shared().terrain;
    let f = |x: f32, y: f32| {
        // the rounded lines only near a road (the raw ones are cheaper to reject with)
        if g::off_road(t, x, y) > 8.0 {
            return 10.0;
        }
        road.sd(Vec2::new(x, y))
    };
    let keep = |c: Vec2| on_ground(gr, level, c);
    fill(&mut d.decals, gr, Paint::SnowPacked, (250.0, 320.0, 770.0, 660.0), LIFT, &f, &keep);
    // the ruts: the snowcats' tracks a metre and a half either side of the middle, wobbling a little
    const HALF: f32 = 0.42;
    for (line, side) in road.used.iter().flat_map(|(l, _)| [(l, -1.45f32), (l, 1.45)]) {
        let st = stations(line, 1.0);
        let mut prev: Option<[Vec2; 2]> = None;
        for (k, &(p, dir)) in st.iter().enumerate() {
            let n = dir.perp();
            let off = side + 0.15 * noise(p.x, p.y, 23.0, 311 + (side > 0.0) as u32);
            let c = p + n * off;
            let pair = [c - n * HALF, c + n * HALF];
            let ok = pair.iter().all(|v| on_ground(gr, level, *v));
            if let (Some(q), true) = (prev, ok) {
                // a cleat mark every second metre: the strip broken by a hair-thin gap reads as the treads
                if k % 2 == 0 {
                    let quad = [q[0], pair[0], pair[1], q[1]].map(|v| v.extend(gr.z(v.x, v.y) + LIFT + 0.012));
                    tri(&mut d.decals, Paint::SnowRut, quad[0], quad[1], quad[2]);
                    tri(&mut d.decals, Paint::SnowRut, quad[0], quad[2], quad[3]);
                    d.counts.rut_m += 2.0;
                }
            }
            prev = if ok { Some(pair) } else { None };
        }
    }
}

/// The plough's windrows: a low, broken bank of snow along both edges of the road.
fn windrows(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    for (line, half, side) in road.used.iter().flat_map(|(l, h)| [(l, *h, -1.0f32), (l, *h, 1.0)]) {
        let st = stations(line, 2.0);
        // each section's outline (inner foot, crest, outer foot) and how high it may stand
        let mut run: Vec<([Vec3; 5], f32)> = Vec::new();
        let flush = |run: &mut Vec<([Vec3; 5], f32)>, m: &mut ArtMesh| {
            if run.len() >= 4 {
                let n = run.len();
                // the ends sink into the snow
                for k in [0, n - 1] {
                    let h = run[k].1;
                    for e in 1..4 {
                        run[k].0[e].z -= h + 0.06;
                    }
                }
                let run: Vec<[Vec3; 5]> = run.iter().map(|r| r.0).collect();
                for k in 0..n - 1 {
                    let (a, b) = (run[k], run[k + 1]);
                    for e in 0..4 {
                        let paint = if e < 2 { paint_for(Tone::Snow) } else { Paint::SnowShade };
                        tri(m, paint, a[e], b[e], b[e + 1]);
                        tri(m, paint, a[e], b[e + 1], a[e + 1]);
                    }
                }
            }
            run.clear();
        };
        for &(p, dir) in &st {
            let n = dir.perp() * side;
            let e = half + 0.35 * noise(p.x, p.y, 9.0, 301) + 0.1;
            let foot_in = p + n * (e - 0.1);
            let crest = p + n * (e + 0.55);
            let foot_out = p + n * (e + 1.5);
            let z = gr.z(crest.x, crest.y);
            let gap = noise(p.x, p.y, 30.0, 321 + (side > 0.0) as u32) < -0.45;
            let ok = !gap
                // not across another road's bed (the junctions stay open)
                && road.sd(foot_in) > -0.3
                && road.sd(crest) > 0.3
                && [foot_in, crest, foot_out].iter().all(|v| on_ground(gr, level, *v) && beside_road(gr, *v))
                && clear(level, crest, Vec2::splat(1.4), z + 0.3, z + 2.0);
            if !ok {
                flush(&mut run, &mut d.low);
                continue;
            }
            let h = 0.2 + 0.08 * noise(p.x, p.y, 11.0, 323);
            let at = |v: Vec2, k: f32| v.extend(gr.z(v.x, v.y) + k);
            let shoulder_in = p + n * (e + 0.25);
            let shoulder_out = p + n * (e + 1.0);
            run.push((
                [
                    at(foot_in, -0.08),
                    at(shoulder_in, h * 0.75),
                    at(crest, h),
                    at(shoulder_out, h * 0.55),
                    at(foot_out, -0.08),
                ],
                h,
            ));
        }
        flush(&mut run, &mut d.low);
    }
}

/// Open snow beside the road: off the pads, the knoll, the blue ice, the crevasses and the cliff.
fn beside_road(gr: &Ground, v: Vec2) -> bool {
    let in_pad = g::PADS
        .iter()
        .any(|&((x0, y0, x1, y1), _, _)| v.x > x0 - 1.5 && v.x < x1 + 1.5 && v.y > y0 - 1.5 && v.y < y1 + 1.5);
    let s = gr.slope(v.x, v.y);
    !in_pad
        && (v.y - g::cliff_y(v.x)).abs() > 8.0
        && (v.x - g::KNOLL.0).hypot(v.y - g::KNOLL.1) > g::KNOLL_BASE_R + 2.0
        && !g::CREVASSES.iter().any(|c| g::along(c.line, v.x, v.y).0 < c.width / 2.0 + 2.5)
        && s < 8.0
        && matches!(g::surface(v.x, v.y, s), g::Surface::Snow | g::Surface::Packed)
}

/// The flag line: a bamboo pole with a red flag every 30 m, alternating sides (MAP.md 7.2).
fn flag_line(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    let all: Vec<(Vec2, Vec2, f32)> =
        road.used.iter().flat_map(|(l, h)| stations(l, 30.0).into_iter().map(|(p, dir)| (p, dir, *h))).collect();
    for (k, &(p, dir, half)) in all.iter().enumerate() {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let v = p + dir.perp() * side * (half + 2.4);
        if road.sd(v) < 1.5 {
            continue;
        }
        let z = gr.z(v.x, v.y);
        if !on_ground(gr, level, v) || !clear(level, v, Vec2::splat(0.6), z + 0.1, z + 2.4) {
            continue;
        }
        let m = &mut d.markers;
        m.cuboid(
            Paint::Bark,
            Vec3::new(v.x - 0.025, v.y - 0.025, z - 0.2),
            Vec3::new(v.x + 0.025, v.y + 0.025, z + 2.0),
        );
        let paint = paint_for(Tone::Beacon);
        let fl = dir * 0.42;
        m.poly(
            paint,
            &[v.extend(z + 1.98), (v + fl).extend(z + 1.86), (v + fl * 0.95).extend(z + 1.66), v.extend(z + 1.7)],
            dir.perp().extend(0.0),
        );
        m.poly(
            paint,
            &[v.extend(z + 1.7), (v + fl * 0.95).extend(z + 1.66), (v + fl).extend(z + 1.86), v.extend(z + 1.98)],
            -dir.perp().extend(0.0),
        );
        d.counts.stakes += 1;
    }
}

// ---------------------------------------------------------------------------------------------- ice

/// The blue-ice fields: glare ice with a deeper blue middle, a wind-scoured snow rim and a web of cracks.
fn blue_ice(d: &mut Dressing, gr: &Ground, road: &Roads) {
    let ponds = vetf_map_rimewell::data::Data::shared().terrain.blue_ice.clone();
    for (e, &(cx, cy, rx, ry)) in ponds.iter().enumerate() {
        let salt = 400 + e as u32 * 10;
        let r = rx.min(ry);
        // a signed distance, roughly, from the ellipse's edge (negative inside), the edge a little lobed
        let sd = move |x: f32, y: f32| {
            let k = (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt();
            (k - 1.0) * r - 0.9 * noise(x, y, 7.0, salt)
        };
        let bx = (cx - rx - 4.0, cy - ry - 4.0, cx + rx + 4.0, cy + ry + 4.0);
        let off_road = |c: Vec2| road.sd(c) > 0.5 && g::surface(c.x, c.y, 0.0) != g::Surface::Throat;
        // (a few millimetres under the road's bed, where the two meet)
        fill(&mut d.decals, gr, Paint::BlueIce, bx, LIFT - 0.004, &sd, &off_road);
        // the rim: snow scoured into a pale lip round it
        let rim = move |x: f32, y: f32| {
            let s = sd(x, y);
            (-s).max(s - 1.4 - 0.6 * noise(x, y, 5.0, salt + 1))
        };
        fill(&mut d.decals, gr, paint_for(Tone::SnowCrest), bx, LIFT - 0.01, &rim, &off_road);
        // the deeper middle: a few lobes of darker ice
        let deep = move |x: f32, y: f32| sd(x, y) + 0.42 * r - 2.5 * noise(x, y, 13.0, salt + 2).max(-0.4);
        fill(&mut d.decals, gr, Paint::BlueIceDeep, bx, LIFT + 0.01, &deep, &off_road);
        // cracks: from points inside, wandering out, one branch each
        let count = 6 + (r / 6.0) as usize;
        for c in 0..count {
            let s = salt + 3 + c as u32 * 5;
            let a = hash01(cx, cy, s) * std::f32::consts::TAU;
            let start =
                Vec2::new(cx, cy) + Vec2::new(a.cos() * rx, a.sin() * ry) * (0.15 + 0.5 * hash01(cy, cx, s + 1));
            let mut heading = hash01(cx + c as f32, cy, s + 2) * std::f32::consts::TAU;
            let mut pts = vec![start];
            let mut p = start;
            let len = 8.0 + 14.0 * hash01(cx, cy + c as f32, s + 3);
            let steps = (len / 1.2) as usize;
            for k in 0..steps {
                heading += (hash01(p.x, p.y, s + 4) - 0.5) * 0.8;
                let q = p + Vec2::from_angle(heading) * 1.2;
                if sd(q.x, q.y) > -0.6 || !off_road(q) {
                    break;
                }
                pts.push(q);
                p = q;
                // one branch off the middle
                if k == steps / 2 {
                    let mut bh = heading + if hash01(p.x, p.y, s) < 0.5 { 0.9 } else { -0.9 };
                    let mut bp = p;
                    let mut branch = vec![bp];
                    for _ in 0..steps / 3 {
                        bh += (hash01(bp.x, bp.y, s + 6) - 0.5) * 0.7;
                        let bq = bp + Vec2::from_angle(bh) * 1.1;
                        if sd(bq.x, bq.y) > -0.6 || !off_road(bq) {
                            break;
                        }
                        branch.push(bq);
                        bp = bq;
                    }
                    if branch.len() > 1 {
                        ribbon(&mut d.decals, gr, Paint::IceCrack, &branch, 0.035, LIFT + 0.02);
                    }
                }
            }
            if pts.len() > 1 {
                ribbon(&mut d.decals, gr, Paint::IceCrack, &pts, 0.05, LIFT + 0.02);
            }
        }
    }
}

/// The blowout fan (STORY_LAYOUT 6: the Glass Yard's fan): brine sprayed downwind from the well and frozen to glare
/// ice, rust-stained near the yard, fading to clear ice at the rim.
fn fan(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    let poly: Vec<(f32, f32)> = Data::shared().terrain.fan.clone();
    if poly.len() < 3 {
        return;
    }
    let pts: Vec<Vec2> = poly.iter().map(|&p| Vec2::from(p)).chain([Vec2::from(poly[0])]).collect();
    let (mut bx, mut top) = ((f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY), f32::INFINITY);
    for p in &pts {
        bx = (bx.0.min(p.x - 4.0), bx.1.min(p.y - 4.0), bx.2.max(p.x + 4.0), bx.3.max(p.y + 4.0));
        top = top.min(p.y);
    }
    let len = bx.3 - top;
    let poly2 = poly.clone();
    let sd = &move |x: f32, y: f32| {
        let e = dist(&pts, Vec2::new(x, y));
        (if g::in_outline(&poly2, x, y) { -e } else { e }) - 1.2 * noise(x, y, 8.0, 451)
    };
    let keep = |c: Vec2| on_ground(gr, level, c) && road.sd(c) > 0.5 && c.y < g::cliff_y(c.x) - 1.0;
    fill(&mut d.decals, gr, Paint::BlueIce, bx, LIFT - 0.004, sd, &keep);
    // the stain: lobes of rust near the well, thinning down the wind
    let stain = move |x: f32, y: f32| {
        let k = ((y - top) / len).clamp(0.0, 1.0);
        sd(x, y).max(-3.0) + 3.4 + 5.0 * k - 3.5 * noise(x, y, 11.0, 453).max(-0.3)
    };
    fill(&mut d.decals, gr, Paint::BrineRust, bx, LIFT + 0.008, &stain, &keep);
    let deep = move |x: f32, y: f32| sd(x, y) + 9.0 - 6.0 * noise(x, y, 16.0, 455).max(-0.4);
    fill(&mut d.decals, gr, Paint::BlueIceDeep, bx, LIFT + 0.004, &deep, &keep);
}

/// The brine pits: a refrozen skin over the slush, rust-dark where it is thin, cracked, a frost rim round the edge.
fn brine(d: &mut Dressing, gr: &Ground) {
    for (k, &((x0, y0, x1, y1), _, _)) in g::PADS.iter().enumerate().filter(|(_, p)| p.2 == 0.0) {
        let salt = 500 + k as u32 * 10;
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let floor = |c: Vec2| c.x > x0 + 1.0 && c.x < x1 - 1.0 && c.y > y0 + 1.0 && c.y < y1 - 1.0;
        let bx = (x0, y0, x1, y1);
        // the thin, dark middle
        let thin = move |x: f32, y: f32| {
            let k = ((x - cx) / (x1 - x0)).abs().max(((y - cy) / (y1 - y0)).abs());
            k - 0.26 - 0.1 * noise(x, y, 4.0, salt)
        };
        fill(&mut d.decals, gr, Paint::BrineRust, bx, LIFT, &thin, &floor);
        // cracks across the skin
        for c in 0..5 {
            let s = salt + 1 + c * 3;
            let a = Vec2::new(x0 + 2.0 + (x1 - x0 - 4.0) * hash01(cx, cy, s), y0 + 2.0);
            let b = Vec2::new(x0 + 2.0 + (x1 - x0 - 4.0) * hash01(cy, cx, s + 1), y1 - 2.0);
            let (a, b) = if c % 2 == 0 {
                (a, b)
            } else {
                (Vec2::new(x0 + 2.0, a.y + (a.x - x0)), Vec2::new(x1 - 2.0, b.y - (x1 - b.x)))
            };
            let mut pts = Vec::new();
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let p = a.lerp(b, t) + (b - a).perp().normalize() * noise(t * 20.0, c as f32, 1.7, s + 2) * 0.8;
                if floor(p) {
                    pts.push(p);
                }
            }
            if pts.len() > 1 {
                ribbon(&mut d.decals, gr, Paint::IceCrack, &pts, 0.04, LIFT + 0.02);
            }
        }
        // a frost rim round the pit's top edge
        let rim = move |x: f32, y: f32| {
            let out = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
            out.abs() - 0.5 - 0.25 * noise(x, y, 2.5, salt + 9)
        };
        let top = |c: Vec2| !floor(c) && (gr.z(c.x, c.y) - g::SHELF).abs() < 0.6;
        fill(&mut d.decals, gr, Paint::SnowCrust, (x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0), LIFT, &rim, &top);
    }
}

/// The leads: a smooth margin of refrozen blue ice along each, the thin-ice panels darker on it with cracks.
fn leads(d: &mut Dressing, gr: &Ground) {
    let data = Data::embedded().thin_ice;
    let panels = ice::panels(&data);
    let flat = |c: Vec2| (gr.z(c.x, c.y) - g::SEA_ICE).abs() < 0.01;
    for (l, lead) in ice::LEADS.iter().enumerate() {
        let line: Vec<Vec2> = lead.iter().map(|&p| Vec2::from(p)).collect();
        let mine: Vec<_> = panels.iter().filter(|p| dist(&line, Vec2::new(p.x, p.y)) < 8.0).copied().collect();
        let salt = 600 + l as u32 * 7;
        let margin = |x: f32, y: f32| {
            let p = Vec2::new(x, y);
            let along = dist(&line, p) - 5.5 - 1.2 * noise(x, y, 9.0, salt);
            let sq =
                mine.iter().map(|q| (x - q.x).abs().max((y - q.y).abs()) - q.half - 1.5).fold(f32::INFINITY, f32::min);
            along.min(sq)
        };
        let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in &line {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        let bx = (x0 - 12.0, y0 - 12.0, x1 + 12.0, y1 + 12.0);
        fill(&mut d.decals, gr, Paint::BlueIce, bx, LIFT * 0.5 + 0.006, &margin, &flat);
        // a pale scoured edge round the margin
        let edge = |x: f32, y: f32| {
            let s = margin(x, y);
            (-s).max(s - 0.9 - 0.5 * noise(x, y, 4.0, salt + 1))
        };
        fill(&mut d.decals, gr, paint_for(Tone::SnowCrest), bx, LIFT * 0.5, &edge, &flat);
    }
    for p in &panels {
        let c = Vec2::new(p.x, p.y);
        let h = p.half - 0.25;
        let square = [c + Vec2::new(-h, -h), c + Vec2::new(h, -h), c + Vec2::new(h, h), c + Vec2::new(-h, h)];
        if !square.iter().all(|v| flat(*v)) {
            continue;
        }
        d.decals.poly(Paint::BlueIceDeep, &square.map(|v| v.extend(g::SEA_ICE + LIFT)), Vec3::Z);
        d.counts.panels += 1;
        // two or three cracks across it, meeting near the middle
        let hub = c + Vec2::new(hash01(p.x, p.y, 61) - 0.5, hash01(p.y, p.x, 62) - 0.5) * h;
        for k in 0..3 {
            let a = (k as f32 + hash01(p.x, p.y, 63 + k)) * std::f32::consts::TAU / 3.0;
            let mut pts = vec![hub];
            let mut q = hub;
            for i in 0..8 {
                q += Vec2::from_angle(a + (hash01(q.x, q.y, 70 + i) - 0.5) * 0.7) * (h / 4.0);
                if (q - c).abs().max_element() > h - 0.15 {
                    break;
                }
                pts.push(q);
            }
            if pts.len() > 1 {
                ribbon(&mut d.decals, gr, Paint::IceCrack, &pts, 0.03, LIFT + 0.015);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- paths and tracks

/// Footpaths trodden along the hand lines over the open snow.
fn footpaths(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    for (k, line) in layout::HAND_LINES.iter().enumerate() {
        let line: Vec<Vec2> = line.iter().map(|&p| Vec2::from(p)).collect();
        let salt = 700 + k as u32;
        let f = |x: f32, y: f32| {
            let p = Vec2::new(x, y);
            // a little off the line (people walk beside the rope), narrowing and widening
            let d0 = dist(&line, p - Vec2::new(0.9, 0.6));
            let path = d0 - 0.75 - 0.3 * noise(x, y, 5.0, salt);
            path.max(-(road.sd(p) - 0.6))
        };
        let keep = |c: Vec2| g::surface(c.x, c.y, gr.slope(c.x, c.y)) == g::Surface::Snow && on_ground(gr, level, c);
        let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in &line {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        fill(&mut d.decals, gr, Paint::SnowCrust, (x0 - 4.0, y0 - 4.0, x1 + 4.0, y1 + 4.0), LIFT + 0.008, &f, &keep);
    }
}

/// The snowcats' old tracks along the drifted roads (`terrain.roads` not in use): two faint lines of crust.
fn tracks(d: &mut Dressing, gr: &Ground, level: &Level, road: &Roads) {
    for (k, pts) in road.drifted.iter().enumerate() {
        for side in [-1.3f32, 1.3] {
            let st = stations(pts, 1.0);
            let mut prev: Option<[Vec2; 2]> = None;
            for (i, &(p, dir)) in st.iter().enumerate() {
                let n = dir.perp();
                let c = p + n * (side + 0.4 * noise(p.x, p.y, 40.0, 800 + k as u32));
                let pair = [c - n * 0.38, c + n * 0.38];
                let ok = pair.iter().all(|v| {
                    on_ground(gr, level, *v) && road.sd(*v) > 1.6 && g::surface(v.x, v.y, 0.0) != g::Surface::BlueIce
                });
                if let (Some(q), true) = (prev, ok)
                    && i % 2 == 0
                {
                    let quad = [q[0], pair[0], pair[1], q[1]].map(|v| v.extend(gr.z(v.x, v.y) + LIFT + 0.004));
                    tri(&mut d.decals, Paint::SnowCrust, quad[0], quad[1], quad[2]);
                    tri(&mut d.decals, Paint::SnowCrust, quad[0], quad[2], quad[3]);
                }
                prev = if ok { Some(pair) } else { None };
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the skiway

/// The skiway (MAP.md 5): the groomed strip, the groomer's corduroy down it, red threshold bars and a dashed centre
/// line, edge lights between the red flags, a row of red lights across each end.
fn skiway(d: &mut Dressing, gr: &Ground, level: &Level) {
    let (x0, y0, x1, y1) = (760.0f32, 130.0f32, 800.0f32, 590.0f32);
    let (cx, cy, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0 - 0.5, (y1 - y0) / 2.0 - 0.5);
    let strip = |x: f32, y: f32| (x - cx).abs().max((y - cy).abs() - (hy - hx)) - hx - 0.3 * noise(x, y, 6.0, 901);
    let keep = |c: Vec2| on_ground(gr, level, c);
    fill(&mut d.decals, gr, Paint::SnowPacked, (x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0), LIFT, &strip, &keep);
    let flat = |q: [Vec2; 4]| q.iter().all(|v| on_ground(gr, level, *v));
    let quad = |m: &mut ArtMesh, paint: Paint, q: [Vec2; 4], lift: f32| {
        let p = q.map(|v| v.extend(gr.z(v.x, v.y) + lift));
        tri(m, paint, p[0], p[1], p[2]);
        tri(m, paint, p[0], p[2], p[3]);
    };
    let rect = |a: Vec2, b: Vec2| [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
    // the corduroy: the groomer's passes, a hair line every 3 m
    let mut x = x0 + 3.5;
    while x < x1 - 2.0 {
        let mut y = y0 + 3.0;
        while y < y1 - 3.0 {
            let q = rect(Vec2::new(x - 0.04, y), Vec2::new(x + 0.04, y + 4.0));
            if flat(q) {
                quad(&mut d.decals, Paint::SnowRut, q, LIFT + 0.012);
            }
            y += 4.0;
        }
        x += 3.0;
    }
    // the centre line's dashes
    let mut y = y0 + 30.0;
    while y < y1 - 30.0 {
        let q = rect(Vec2::new(cx - 0.5, y), Vec2::new(cx + 0.5, y + 12.0));
        if flat(q) {
            quad(&mut d.decals, Paint::SnowRut, q, LIFT + 0.012);
        }
        y += 30.0;
    }
    // the threshold bars at both ends
    for (ya, yb) in [(y0 + 4.0, y0 + 16.0), (y1 - 16.0, y1 - 4.0)] {
        for k in 0..8 {
            let xa = x0 + 3.0 + k as f32 * 4.4;
            let q = rect(Vec2::new(xa, ya), Vec2::new(xa + 1.8, yb));
            if flat(q) {
                quad(&mut d.decals, paint_for(Tone::Beacon), q, LIFT + 0.015);
            }
        }
    }
    // the edge lights (between the flags, which stand every 40 m from y 150), the red end lights
    let light = |d: &mut Dressing, v: Vec2, head: Paint| {
        let z = gr.z(v.x, v.y);
        if !on_ground(gr, level, v) || !clear(level, v, Vec2::splat(0.3), z + 0.1, z + 1.0) {
            return;
        }
        d.markers.cuboid(
            Paint::SteelDark,
            (v - Vec2::splat(0.03)).extend(z - 0.1),
            (v + Vec2::splat(0.03)).extend(z + 0.42),
        );
        d.markers.cuboid(head, (v - Vec2::splat(0.08)).extend(z + 0.42), (v + Vec2::splat(0.08)).extend(z + 0.56));
        d.markers.cuboid(
            paint_for(Tone::SnowCrest),
            (v - Vec2::splat(0.07)).extend(z + 0.56),
            (v + Vec2::splat(0.07)).extend(z + 0.6),
        );
    };
    let mut y = 170.0;
    while y < y1 {
        light(d, Vec2::new(x0 - 1.4, y), Paint::Lamp);
        light(d, Vec2::new(x1 + 1.4, y), Paint::Lamp);
        y += 40.0;
    }
    for ye in [y0 - 1.2, y1 + 1.2] {
        let mut x = x0 + 2.0;
        while x < x1 {
            light(d, Vec2::new(x, ye), paint_for(Tone::Beacon));
            x += 4.0;
        }
    }
}
