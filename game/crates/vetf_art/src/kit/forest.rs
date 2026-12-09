//! Forest pieces drafted from `design/maps/KIT_REQUESTS.md` (HULLFALL's blockers): a thicket of young conifers over
//! an area (KR-020) and a whole fallen tree with its root plate and branch stubs (KR-021). Schemas:
//! `assets/data/kit/forest.ron`.

use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use std::f32::consts::TAU;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::log_fallen_m;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![code("thicket", thicket), code("log_fallen", log_fallen)]
}

/// The most trees one thicket draws: a larger one stands its trees further apart.
const THICKET_TREES: f32 = 1400.0;

/// A cone of `sides` faces from a ring at `base` to a point, with no underside (nobody sees under a crown).
fn cone(m: &mut ArtMesh, paint: Paint, base: Vec3, r: f32, top: Vec3, sides: u32, turn: f32) {
    let at = |i: u32| {
        let a = TAU * i as f32 / sides as f32 + turn;
        base + Vec3::new(a.cos() * r, a.sin() * r, 0.0)
    };
    for i in 0..sides {
        let (p, q) = (at(i), at(i + 1));
        m.poly(paint, &[p, q, top], ((p + q) / 2.0 - base).with_z(r * 0.4));
    }
}

/// The outline a piece covers, in the frame its art is drawn in: its points when it is placed over an area, else
/// its box.
fn outline(ctx: &KitCtx) -> Vec<Vec2> {
    if ctx.path.len() >= 3 {
        return ctx.path.iter().map(|p| Vec2::new(p[0], p[1])).collect();
    }
    let [l, w, _] = ctx.size;
    vec![Vec2::ZERO, Vec2::new(l, 0.0), Vec2::new(l, w), Vec2::new(0.0, w)]
}

fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            odd = !odd;
        }
    }
    odd
}

fn edge_dist(poly: &[Vec2], p: Vec2) -> f32 {
    (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let k = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a + (b - a) * k)
        })
        .fold(f32::INFINITY, f32::min)
}

// ---- thicket (KR-020)

fn thicket(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let m = &mut out.mesh;
    let poly = outline(ctx);
    let h = ctx.size[2];
    let edge = ctx.settings.num("edge_m").max(0.5);
    let (lo, hi) = poly.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let area = (hi.x - lo.x) * (hi.y - lo.y);
    let step = (1.9 / ctx.settings.num("density").max(0.2).sqrt()).max((area / THICKET_TREES).sqrt());
    let (nx, ny) = (((hi.x - lo.x) / step).ceil() as i32, ((hi.y - lo.y) / step).ceil() as i32);
    for j in 0..ny {
        for i in 0..nx {
            let pick = |salt: u32| hash01(i as f32 + 0.5, j as f32 + 0.5, ctx.seed ^ salt);
            let p = lo + Vec2::new((i as f32 + 0.15 + 0.7 * pick(1)) * step, (j as f32 + 0.15 + 0.7 * pick(2)) * step);
            if !inside(&poly, p) {
                continue;
            }
            let d = edge_dist(&poly, p);
            if d < 0.5 {
                continue;
            }
            // the edge is ragged: shorter and thinner trees, some missing; the inside stands close and even
            let k = (d / edge).min(1.0);
            if k < 1.0 && pick(3) > 0.55 + 0.45 * k {
                continue;
            }
            let tall = h * (0.45 + 0.4 * k + 0.15 * pick(4));
            let r = step * (0.5 + 0.2 * k + 0.12 * pick(5));
            let paint = [PINE, PINE_DARK, PINE_PALE][(pick(6) * 3.0) as usize % 3];
            let base = Vec3::new(p.x, p.y, 0.0);
            let lean = Vec3::new(pick(7) - 0.5, pick(8) - 0.5, 0.0) * 0.25;
            // crowns to the ground: a wide skirt, and a narrower top through it
            cone(m, paint, base + Vec3::Z * 0.05, r, base + lean * 0.5 + Vec3::Z * tall * 0.62, 5, pick(9) * TAU);
            cone(m, paint, base + Vec3::Z * tall * 0.34, r * 0.62, base + lean + Vec3::Z * tall, 5, pick(10) * TAU);
        }
    }
}

// ---- fallen tree (KR-021)

fn log_fallen(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use log_fallen_m::*;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let plate = ctx.settings.flag("root_plate");
    let r0 = TRUNK_R.min(h * 0.4);
    let s0 = if plate { PLATE * 0.6 } else { 0.0 };
    // the trunk, thinner toward its top, lying a little into the ground; its top end rests lower
    let (a, b) = (l.p(s0, ct, r0 * 0.9), l.p(len, ct, r0 * 0.45));
    m.frustum(BARK, a, b, r0, r0 * 0.4, 8);
    m.prism(BARK_DARK, l.p(len * 0.46, ct, r0 * 0.68), l.p(len * 0.47 + 0.5, ct, r0 * 0.67), r0 * 0.78, 8);
    if plate {
        // the root plate: a ragged disc of soil stood on edge, roots through it, the hole it left in front
        let (rw, rh) = (wid / 2.0, h * 0.5);
        let ring = |s: f32, k: f32| -> Vec<Vec3> {
            (0..10)
                .map(|i| {
                    let ang = TAU * i as f32 / 10.0;
                    let j = k * (0.8 + 0.2 * hash01(i as f32, 3.1, ctx.seed));
                    l.p(s, ct + ang.cos() * rw * j, (rh + ang.sin() * rh * j).max(-0.1))
                })
                .collect()
        };
        let (front, back) = (ring(0.05, 0.92), ring(PLATE, 1.0));
        let (cf, cb) = (l.p(-0.12, ct, rh), l.p(PLATE + 0.1, ct, rh));
        for i in 0..10 {
            let j = (i + 1) % 10;
            let rim = (front[i] + front[j]) / 2.0 - l.p(0.4, ct, rh);
            m.poly(SOIL, &[front[i], front[j], back[j], back[i]], rim);
            m.poly(if i % 3 == 0 { SOIL } else { SOIL_DARK }, &[cf, front[i], front[j]], -Vec3::X);
            m.poly(SOIL_DARK, &[cb, back[i], back[j]], Vec3::X);
        }
        for i in 0..6 {
            let ang = TAU * (i as f32 + 0.3) / 6.0;
            let k = 0.75 + 0.5 * hash01(i as f32, 9.2, ctx.seed);
            let tip = (
                -0.25 - 0.4 * hash01(i as f32, 5.5, ctx.seed),
                ct + ang.cos() * rw * k,
                (rh + ang.sin() * rh * k).max(0.05),
            );
            l.bar(m, BARK_DARK, (0.3, ct + ang.cos() * 0.2, rh + ang.sin() * 0.2), tip, 0.14);
        }
        let hole: Vec<Vec3> = (0..8)
            .map(|i| {
                let ang = TAU * i as f32 / 8.0;
                l.p(-rw * 0.75 + ang.cos() * rw * 0.7, ct + ang.sin() * rw * 0.85, 0.02)
            })
            .collect();
        m.poly(SOIL_DARK, &hole, Vec3::Z);
    }
    if ctx.settings.flag("branches") {
        // branch stubs up and out of the trunk's upper half, a few still with dead needles
        let n = ((len - s0) / 1.5) as u32;
        for i in 1..n {
            let u = i as f32 / n as f32;
            if u < 0.3 {
                continue;
            }
            let pick = |salt: u32| hash01(i as f32, 0.7, ctx.seed ^ salt);
            let s = s0 + (len - s0) * u;
            let z = r0 * (0.9 - 0.45 * u);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let reach = (0.8 + 1.6 * pick(1)) * (1.2 - 0.5 * u);
            let up = 0.35 + 0.6 * pick(2);
            let tip = (
                s + 0.5 * reach * (pick(3) + 0.2),
                (ct + side * reach * (1.0 - up * 0.5)).clamp(0.05, wid - 0.05),
                (z + reach * up).min(h - 0.05),
            );
            l.bar(m, BARK_DARK, (s, ct, z), tip, 0.09);
            if pick(4) < 0.45 {
                let c = l.p(tip.0, tip.1, tip.2 - 0.25);
                cone(
                    m,
                    NEEDLE_DEAD,
                    c,
                    0.4,
                    c + Vec3::new(0.2, 0.0, 0.7).min(Vec3::splat(h - tip.2 + 0.2)),
                    5,
                    pick(5),
                );
            }
        }
    }
}
