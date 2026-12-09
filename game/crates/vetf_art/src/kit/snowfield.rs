//! Pieces of the open snow, lifted from RIMEWELL's art pass (`maps/rimewell/art/src/props.rs`, which now calls
//! these): wind-shaped drifts, pressure-ridge ice blocks, field huts on skids, snow fences with their lee drift, and
//! snowcats. Each draws in a design-frame box `a..b`; what the map knew by itself (the wind, the ground, where the
//! piece stands as a seed) is given. The kit pieces at the end build them in a piece's own frame on flat ground.

use super::detail::{Cab, cab, chamfer, exhaust, grille_s, grille_t, hazard_s, lamps_s, plate_t};
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_sim::kit::KitCtx;

fn tri(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, c: Vec3) {
    let n = (b - a).cross(c - a);
    if n.length_squared() < 1e-10 {
        return;
    }
    let n = if n.z < 0.0 { -n } else { n };
    m.poly(paint, &[a, b, c], n);
}

/// A wind-shaped snow drift in the box `a..b` (its top at `b.z`): a smooth mound along the box's long side, its
/// crest set toward the lee, rounded ends, its foot sunk into the ground all round so it never floats on the swell.
/// The crest band is the white of fresh crests; the rest is the snow's own white, so it grows out of the ground.
pub fn drift(m: &mut ArtMesh, a: Vec3, b: Vec3, wind: Vec2, seed: f32, ground: &dyn Fn(Vec3) -> f32) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    // the wind across the drift: its lee side is steeper, its crest leans that way
    let w = wind;
    let across = if along_x { w.y } else { w.x };
    let lee = if across >= 0.0 { 1.0 } else { -1.0 };
    let nu = ((len / 0.9).round() as usize).clamp(8, 16);
    let nv = 8;
    let top = b.z;
    // the footprint's half width along it (rounded ends) and the height along it
    let hw = |u: f32| {
        let e = (2.0 * u - 1.0).abs();
        (1.0 - e.powf(2.6)).max(0.0).powf(1.0 / 2.6)
    };
    let along_h = |u: f32| (std::f32::consts::PI * u).sin().max(0.0).powf(0.45);
    // across (v in -1..1, + toward the lee): the crest a quarter toward the lee, a gentle windward slope, a steep lee
    let crest = 0.25;
    let across_h = |v: f32| {
        let v = v * lee;
        let q = if v >= crest { (v - crest) / (1.0 - crest) } else { (crest - v) / (1.0 + crest) };
        let p = if v >= crest { 2.6 } else { 1.5 };
        (1.0 - q.clamp(0.0, 1.0).powf(p)).max(0.0)
    };
    let pt = |i: usize, j: usize| {
        let u = i as f32 / nu as f32;
        let v = -1.0 + 2.0 * j as f32 / nv as f32;
        // a little waviness along the crest, the same every build
        let wob = 1.0 + 0.08 * (u * 9.0 + seed).sin();
        let s = u * len;
        let t = wid / 2.0 + v * wid / 2.0 * hw(u);
        let p = l.p(s, t, 0.0);
        let k = (along_h(u) * across_h(v) * wob).min(1.0);
        let z0 = ground(p) - 0.3;
        (p.with_z(z0 + (top - z0) * k), k)
    };
    for i in 0..nu {
        for j in 0..nv {
            let (p00, k00) = pt(i, j);
            let (p10, k10) = pt(i + 1, j);
            let (p11, k11) = pt(i + 1, j + 1);
            let (p01, k01) = pt(i, j + 1);
            let k = (k00 + k10 + k11 + k01) / 4.0;
            let paint = if k > 0.82 { Paint::SnowCrest } else { Paint::Snow };
            tri(m, paint, p00, p10, p11);
            tri(m, paint, p00, p11, p01);
        }
    }
}

/// A pressure-ridge ice block in its box: a slab tilted as the ice broke, its faces the ice's own blue-white, a
/// darker blue band where it was waterline, a little snow on its high side.
pub fn ice_block(m: &mut ArtMesh, a: Vec3, b: Vec3, pick: Vec2, ground: f32) {
    let k = (0.2 + 0.35 * hash01(pick.x, pick.y, 3)).min((b.x - a.x) * 0.25).min((b.y - a.y) * 0.25);
    let drop = (b.z - a.z) * (0.12 + 0.2 * hash01(pick.x, pick.y, 7));
    let tilt = (hash01(pick.y, pick.x, 9) * 4.0) as usize;
    let c = [Vec3::new(a.x, a.y, a.z), Vec3::new(b.x, a.y, a.z), Vec3::new(b.x, b.y, a.z), Vec3::new(a.x, b.y, a.z)];
    let mut t = [
        Vec3::new(a.x + k, a.y + k, b.z),
        Vec3::new(b.x - k, a.y + k, b.z),
        Vec3::new(b.x - k, b.y - k, b.z),
        Vec3::new(a.x + k, b.y - k, b.z),
    ];
    // two neighbouring corners low: the slab tips one way
    t[tilt].z -= drop;
    t[(tilt + 1) % 4].z -= drop;
    m.hexa(Paint::Ice, [c[0], c[1], c[2], c[3], t[0], t[1], t[2], t[3]]);
    // the waterline band low on its sides: a ring just proud of the faces
    let (z0, z1) = (ground + 0.05, ground + 0.4);
    if z1 < b.z - drop - 0.3 {
        let inset = |z: f32| k * ((z - a.z) / (b.z - a.z)).clamp(0.0, 1.0) - 0.02;
        let (i0, i1) = (inset(z0), inset(z1));
        let lo = [
            Vec3::new(a.x + i0, a.y + i0, z0),
            Vec3::new(b.x - i0, a.y + i0, z0),
            Vec3::new(b.x - i0, b.y - i0, z0),
            Vec3::new(a.x + i0, b.y - i0, z0),
        ];
        let hi = [
            Vec3::new(a.x + i1, a.y + i1, z1),
            Vec3::new(b.x - i1, a.y + i1, z1),
            Vec3::new(b.x - i1, b.y - i1, z1),
            Vec3::new(a.x + i1, b.y - i1, z1),
        ];
        let mid = (a + b) / 2.0;
        for i in 0..4 {
            let j = (i + 1) % 4;
            let q = [lo[i], lo[j], hi[j], hi[i]];
            let n = ((q[0] + q[1]) / 2.0 - mid).with_z(0.0);
            m.poly(Paint::BlueIce, &q, n);
        }
    }
    // snow on the high half of the top
    let (h0, h1) = (t[(tilt + 2) % 4], t[(tilt + 3) % 4]);
    let (l0, l1) = (t[(tilt + 1) % 4], t[tilt]);
    let s = [h0.lerp(l0, 0.12), h1.lerp(l1, 0.12), h1.lerp(l1, 0.55), h0.lerp(l0, 0.55)].map(|p| p + Vec3::Z * 0.05);
    let n = (t[1] - t[0]).cross(t[3] - t[0]);
    m.poly(Paint::SnowCrest, &s, if n.z < 0.0 { -n } else { n });
}

/// A field hut on skids (a living van): clad walls with a door and a window, a roof with snow and a stove pipe.
pub fn hut(m: &mut ArtMesh, a: Vec3, b: Vec3, ground: f32) {
    let l = Local::of(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let floor = ground.max(0.0) + 0.35;
    // skids
    for t in [0.2, wid - 0.35] {
        l.cuboid(m, Paint::SteelDark, 0.1, t, ground.max(0.0) - 0.2, len - 0.1, t + 0.15, floor);
    }
    l.cuboid(m, Paint::Cladding, 0.05, 0.05, floor, len - 0.05, wid - 0.05, h - 0.35);
    // ribs on the long sides
    let n = (len / 0.7).floor() as usize;
    for i in 0..n {
        let s = len * (i as f32 + 0.5) / n as f32;
        for (t0, t1) in [(0.02, 0.05), (wid - 0.05, wid - 0.02)] {
            l.cuboid(m, Paint::CladdingRib, s - 0.06, t0, floor + 0.1, s + 0.06, t1, h - 0.45);
        }
    }
    // the door on the near end, a window on the long side
    l.cuboid(m, Paint::Door, len - 0.05, wid * 0.3, floor + 0.05, len - 0.02, wid * 0.3 + 0.9, floor + 2.0);
    l.cuboid(m, Paint::WindowFrame, len * 0.3, -0.0, floor + 1.0, len * 0.3 + 1.0, 0.05, floor + 1.8);
    l.cuboid(m, Paint::Glass, len * 0.3 + 0.08, -0.01, floor + 1.08, len * 0.3 + 0.92, 0.0, floor + 1.72);
    // the roof: an eave all round, snow on it, a stove pipe
    l.cuboid(m, Paint::Roof, 0.0, 0.0, h - 0.35, len, wid, h - 0.1);
    l.cuboid(m, Paint::SnowCrest, 0.08, 0.08, h - 0.1, len - 0.08, wid - 0.08, h);
    let p = l.p(len * 0.75, wid * 0.7, h);
    m.prism(Paint::SteelDark, p, p + Vec3::Z * 0.9, 0.08, 8);
    m.frustum(Paint::SteelDark, p + Vec3::Z * 0.9, p + Vec3::Z * 1.0, 0.16, 0.05, 8);
    // the pipe's collar and two stays, a vent cowl, an aerial
    m.prism(Paint::Steel, p - Vec3::Z * 0.02, p + Vec3::Z * 0.12, 0.13, 8);
    for ds in [-0.7f32, 0.7] {
        m.bar(Paint::Steel, p + Vec3::Z * 0.78, l.p(len * 0.75 + ds, wid * 0.7 - 0.5, h - 0.02), 0.018);
    }
    let v = l.p(len * 0.3, wid * 0.35, h - 0.02);
    m.prism(Paint::SteelDark, v, v + Vec3::Z * 0.24, 0.09, 6);
    m.frustum(Paint::SteelDark, v + Vec3::Z * 0.24, v + Vec3::Z * 0.32, 0.15, 0.05, 6);
    l.bar(m, Paint::Steel, (0.16, 0.16, h - 0.12), (0.16, 0.16, h + 1.5), 0.025);
    l.bar(m, Paint::Steel, (0.16, 0.0, h + 1.2), (0.16, 0.32, h + 1.2), 0.018);
    // corner posts and a base rail round the walls
    for (s, t) in [(0.03, 0.03), (len - 0.13, 0.03), (0.03, wid - 0.13), (len - 0.13, wid - 0.13)] {
        l.cuboid(m, Paint::Roof, s, t, floor - 0.03, s + 0.1, t + 0.1, h - 0.36);
    }
    l.cuboid(m, Paint::SteelDark, 0.036, 0.036, floor - 0.07, len - 0.036, wid - 0.036, floor + 0.07);
    // the skids' upturned noses, two cross members, a tow bar with its ring at the -s end
    let low = ground.max(0.0);
    for t in [0.275, wid - 0.275] {
        l.bar(m, Paint::SteelDark, (len - 0.14, t, low - 0.12), (len + 0.22, t, floor - 0.06), 0.14);
        l.bar(m, Paint::SteelDark, (0.14, t, low - 0.12), (-0.22, t, floor - 0.06), 0.14);
    }
    for s in [len * 0.25, len * 0.75] {
        l.cuboid(m, Paint::SteelDark, s - 0.06, 0.3, floor - 0.18, s + 0.06, wid - 0.3, floor - 0.08);
    }
    l.bar(m, Paint::Steel, (-0.2, 0.275, floor - 0.09), (-0.2, wid - 0.275, floor - 0.09), 0.06);
    m.prism(Paint::Steel, l.p(-0.3, wid / 2.0, floor - 0.13), l.p(-0.3, wid / 2.0, floor - 0.05), 0.09, 6);
    // the door: its frame, a small window, a kick plate, a handle, a step, a lamp beside it
    let (d0, d1) = (wid * 0.3, wid * 0.3 + 0.9);
    for (a, b) in [(d0 - 0.07, d0 + 0.01), (d1 - 0.01, d1 + 0.07)] {
        l.cuboid(m, Paint::WindowFrame, len - 0.06, a, floor + 0.03, len - 0.01, b, floor + 2.0);
    }
    l.cuboid(m, Paint::WindowFrame, len - 0.06, d0 - 0.07, floor + 1.99, len - 0.008, d1 + 0.07, floor + 2.07);
    l.cuboid(m, Paint::Glass, len - 0.03, d0 + 0.25, floor + 1.3, len - 0.014, d1 - 0.25, floor + 1.75);
    l.cuboid(m, Paint::Steel, len - 0.03, d0 + 0.06, floor + 0.1, len - 0.016, d1 - 0.06, floor + 0.35);
    l.cuboid(m, Paint::Steel, len - 0.025, d1 - 0.16, floor + 0.95, len + 0.03, d1 - 0.1, floor + 1.1);
    l.cuboid(m, Paint::SteelDark, len + 0.02, d0 - 0.05, floor - 0.2, len + 0.42, d1 + 0.05, floor - 0.15);
    for t in [d0, d1] {
        l.bar(m, Paint::SteelDark, (len + 0.38, t, floor - 0.17), (len + 0.38, t, low), 0.04);
    }
    l.cuboid(m, Paint::SteelDark, len - 0.06, d1 + 0.14, floor + 1.72, len + 0.07, d1 + 0.3, floor + 1.8);
    l.cuboid(m, Paint::Lamp, len + 0.004, d1 + 0.17, floor + 1.62, len + 0.055, d1 + 0.27, floor + 1.725);
    // the window: a sill and its bars; a second, smaller window on the +t side
    let w0 = len * 0.3;
    l.cuboid(m, Paint::Roof, w0 - 0.05, -0.05, floor + 0.94, w0 + 1.05, 0.03, floor + 1.01);
    l.cuboid(m, Paint::WindowFrame, w0 + 0.48, -0.016, floor + 1.07, w0 + 0.52, 0.01, floor + 1.73);
    l.cuboid(m, Paint::WindowFrame, w0 + 0.07, -0.014, floor + 1.38, w0 + 0.93, 0.01, floor + 1.42);
    let w1 = len * 0.52;
    l.cuboid(m, Paint::WindowFrame, w1, wid - 0.05, floor + 1.2, w1 + 0.7, wid, floor + 1.75);
    l.cuboid(m, Paint::Glass, w1 + 0.07, wid, floor + 1.27, w1 + 0.63, wid + 0.01, floor + 1.68);
    l.cuboid(m, Paint::WindowFrame, w1 + 0.33, wid - 0.01, floor + 1.26, w1 + 0.37, wid + 0.016, floor + 1.69);
    // on the -s end: a ladder to the roof, a switch box with its conduit
    for t in [wid * 0.5 - 0.2, wid * 0.5 + 0.2] {
        l.bar(m, Paint::Steel, (-0.03, t, floor - 0.05), (-0.03, t, h + 0.2), 0.04);
    }
    let rungs = ((h - floor) / 0.35) as u32;
    for k in 0..rungs {
        let z = floor + 0.15 + 0.35 * k as f32;
        l.bar(m, Paint::Steel, (-0.03, wid * 0.5 - 0.2, z), (-0.03, wid * 0.5 + 0.2, z), 0.03);
    }
    l.cuboid(m, Paint::Steel, -0.03, wid * 0.12, floor + 1.1, 0.06, wid * 0.12 + 0.32, floor + 1.55);
    l.bar(m, Paint::SteelDark, (0.02, wid * 0.12 + 0.16, floor + 1.1), (0.02, wid * 0.12 + 0.16, floor + 0.05), 0.03);
}

/// A snow fence in its thin box: posts every 2.5 m, weathered slats with gaps, a drift piled against its lee side
/// (low, outside the box).
pub fn snow_fence(m: &mut ArtMesh, a: Vec3, b: Vec3, wind: Vec2, ground_at: &dyn Fn(f32, f32) -> f32) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let ground = ground_at((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let top = b.z;
    let mid = wid / 2.0;
    let n = (len / 2.5).ceil().max(1.0) as usize;
    for i in 0..=n {
        let s = (len * i as f32 / n as f32).clamp(0.06, len - 0.06);
        l.cuboid(m, Paint::Bark, s - 0.06, mid - 0.06, ground - 0.4, s + 0.06, mid + 0.06, top);
    }
    let h = top - ground;
    for (f0, f1) in [(0.1, 0.26), (0.36, 0.52), (0.62, 0.78), (0.86, 0.98)] {
        l.cuboid(m, Paint::WoodDark, 0.02, mid - 0.1, ground + h * f0, len - 0.02, mid - 0.06, ground + h * f1);
    }
    // the lee drift: a low wedge of snow along the fence on the side the wind blows toward
    let w = wind;
    let across = if along_x { w.y } else { w.x };
    let dir = if across >= 0.0 { 1.0 } else { -1.0 };
    let t0 = if dir > 0.0 { mid + 0.07 } else { mid - 0.07 };
    let t1 = t0 + dir * 2.2;
    let rise = 0.42;
    let k = |s: f32| (std::f32::consts::PI * s / len).sin().max(0.0).powf(0.4);
    let steps = (len / 1.0).ceil().max(2.0) as usize;
    for i in 0..steps {
        let (sa, sb) = (len * i as f32 / steps as f32, len * (i + 1) as f32 / steps as f32);
        let p = |s: f32, t: f32, up: f32| {
            let q = l.p(s, t, 0.0);
            q.with_z(ground_at(q.x, q.y) - 0.15 + up)
        };
        let (ha, hb) = (rise * k(sa) + 0.15, rise * k(sb) + 0.15);
        tri(m, Paint::Snow, p(sa, t0, ha), p(sb, t0, hb), p(sb, t1, 0.0));
        tri(m, Paint::Snow, p(sa, t0, ha), p(sb, t1, 0.0), p(sa, t1, 0.0));
    }
}

/// A snowcat in its box: two wide tracks on road wheels, the red body with its engine hood, the cab with windows, a
/// light bar and snow on the roof, a dozer blade on the front.
pub fn snowcat(m: &mut ArtMesh, a: Vec3, b: Vec3, flip: bool, ground: f32, thrown: bool) {
    let along_x = b.x - a.x >= b.y - a.y;
    let mut l = Local::flat(a, b, Some(along_x));
    l.flip = flip;
    let (len, wid) = (l.len, l.wid);
    let z = ground;
    let top = b.z;
    let tw = 0.7;
    let red = Paint::Box(0);
    // the tracks: a rounded loop each side, road wheels on the outer face, grousers on the ground run
    for (t0, t1) in [(0.0, tw), (wid - tw, wid)] {
        let r = 0.45;
        if thrown && t0 > 0.0 {
            // this side's track is off: its road wheels stand bare, the track lies run out behind the cat
            l.cuboid(m, Paint::Rubber, -len * 1.1, t0 + 0.04, z - 0.02, 0.35, t1 - 0.04, z + 0.07);
            let n = (len * 1.1 / 0.45) as usize;
            for k in 0..n {
                let s = -len * 1.1 + 0.2 + k as f32 * 0.45;
                l.cuboid(m, Paint::SteelDark, s, t0 + 0.012, z - 0.01, s + 0.12, t1 - 0.012, z + 0.1);
            }
        } else {
            l.cuboid(m, Paint::Rubber, 0.5 + r - 0.5, t0, z, len - 0.5 - r + 0.5, t1, z + 0.95);
            for s in [0.5, len - 0.5] {
                l.drum(m, Paint::Rubber, s, z + r + 0.02, t0, t1, r + 0.02, 10);
            }
            // grousers along the top run
            let n = ((len - 1.0) / 0.45).round().max(2.0) as usize;
            for k in 0..=n {
                let s = 0.5 + (len - 1.0) * k as f32 / n as f32;
                l.cuboid(m, Paint::SteelDark, s - 0.05, t0 - 0.015, z + 0.94, s + 0.05, t1 + 0.015, z + 0.985);
            }
        }
        let outer = if t0 < wid / 2.0 { t0 - 0.02 } else { t1 + 0.02 };
        let (o0, o1) = if t0 < wid / 2.0 { (outer, t0 + 0.02) } else { (t1 - 0.02, outer) };
        for k in 0..5 {
            let s = 0.6 + (len - 1.2) * k as f32 / 4.0;
            l.drum(m, Paint::SteelDark, s, z + 0.42, o0, o1, 0.3, 10);
            let (h0, h1) = if t0 < wid / 2.0 { (outer - 0.025, outer + 0.01) } else { (outer - 0.01, outer + 0.025) };
            l.drum(m, Paint::Steel, s, z + 0.42, h0, h1, 0.11, 6);
        }
    }
    // the body between the tracks and over them
    l.cuboid(m, red, 0.3, tw, z + 0.35, len - 0.1, wid - tw, z + 0.95);
    l.cuboid(m, red, 0.05, 0.0, z + 0.95, len - 0.05, wid, z + 1.25);
    // a yellow line down each side, a hazard band and the lamps across the tail, a tow hitch
    let ct = wid / 2.0;
    for (t, sg) in [(0.0, -1.0), (wid, 1.0)] {
        plate_t(m, &l, Paint::LineYellow, t, sg, (0.2, len - 0.2), (z + 1.07, z + 1.13), 0.008);
    }
    hazard_s(m, &l, 0.05, -1.0, (0.55, wid - 0.55), (z + 1.0, z + 1.2), 8);
    lamps_s(m, &l, Paint::TailRed, 0.05, -1.0, &[0.3, wid - 0.3], 0.24, (z + 1.0, z + 1.2));
    l.cuboid(m, Paint::SteelDark, 0.0, ct - 0.12, z + 0.5, 0.32, ct + 0.12, z + 0.62);
    // the engine hood at the front with its grille, lamps and side vents, the exhaust behind it
    let cab0 = len * 0.42;
    chamfer(m, &l, red, (cab0 + 0.1, 0.15, z + 1.25), (len - 0.2, wid - 0.15, z + 1.75), 0.1);
    grille_s(m, &l, len - 0.2, 1.0, (0.5, wid - 0.5), (z + 1.32, z + 1.6), 5);
    lamps_s(m, &l, Paint::Lamp, len - 0.2, 1.0, &[0.32, wid - 0.32], 0.2, (z + 1.38, z + 1.54));
    for (t, sg) in [(0.15, -1.0), (wid - 0.15, 1.0)] {
        grille_t(m, &l, t, sg, (cab0 + 0.6, len - 0.7), (z + 1.36, z + 1.6), 5);
    }
    exhaust(m, &l, cab0 + 0.35, wid - 0.45, z + 1.75, top);
    // the cab behind it: glass in its frames, a raked screen, mirrors, wipers, a number on its doors
    let roof = top - 0.12;
    let c = Cab {
        s: (0.25, cab0),
        t: (0.2, wid - 0.2),
        z0: z + 1.25,
        sill: z + 1.75,
        top: roof,
        rake: 0.2,
        pitch: 3.0,
        door: false,
        gear: true,
        beacon: false,
    };
    cab(m, &l, red, &c);
    for (t, sg) in [(0.2, -1.0), (wid - 0.2, 1.0)] {
        for s in [cab0 - 1.25, cab0 - 0.4] {
            plate_t(m, &l, Paint::SteelDark, t, sg, (s - 0.012, s + 0.012), (z + 1.3, z + 1.64), 0.006);
        }
        plate_t(m, &l, Paint::Steel, t, sg, (cab0 - 1.15, cab0 - 1.0), (z + 1.5, z + 1.55), 0.03);
        plate_t(m, &l, super::paints::SOCK_WHITE, t, sg, (cab0 - 0.95, cab0 - 0.6), (z + 1.36, z + 1.58), 0.008);
    }
    // the roof's snow; the light bar over the windscreen, its lamps facing forward, the amber beacon on it
    l.cuboid(m, Paint::SnowCrest, 0.3, 0.25, roof - 0.01, cab0 - 0.4, wid - 0.25, top);
    l.cuboid(m, Paint::SteelDark, cab0 - 0.34, 0.3, roof - 0.01, cab0 - 0.22, wid - 0.3, roof + 0.07);
    lamps_s(
        m,
        &l,
        Paint::Lamp,
        cab0 - 0.22,
        1.0,
        &[0.6, ct - 0.35, ct + 0.35, wid - 0.6],
        0.26,
        (roof + 0.005, roof + 0.065),
    );
    m.prism(Paint::PlaneOrange, l.p(cab0 - 0.28, ct, roof + 0.065), l.p(cab0 - 0.28, ct, top + 0.05), 0.07, 8);
}

// ---- the kit pieces

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("snow_drift", kit_drift),
        code("ice_block", kit_ice_block),
        code("hut_skid", kit_hut),
        code("snow_fence", kit_snow_fence),
        code("snowcat", kit_snowcat),
    ]
}

/// A piece's box in its own frame, and a place to seed its looks from.
fn frame(ctx: &KitCtx) -> (Vec3, Vec3, Vec2) {
    let pick = Vec2::new((ctx.seed % 1009) as f32 * 0.37, (ctx.seed / 1009 % 1013) as f32 * 0.29);
    (Vec3::ZERO, Vec3::from_array(ctx.size), pick)
}

/// The wind in a piece's own frame: every one of these has its lee side at +t (and +s), so a placement turns the
/// piece to the map's wind (`yaw: Wind`).
const LEE: Vec2 = Vec2::new(0.6, 0.8);

fn kit_drift(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let (a, b, pick) = frame(ctx);
    drift(&mut out.mesh, a, b, LEE, pick.x, &|_| 0.0);
}

fn kit_ice_block(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let (a, b, pick) = frame(ctx);
    ice_block(&mut out.mesh, a, b, pick, 0.0);
}

fn kit_hut(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let (a, b, _) = frame(ctx);
    hut(&mut out.mesh, a, b, 0.0);
}

fn kit_snow_fence(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let (a, b, _) = frame(ctx);
    snow_fence(&mut out.mesh, a, b, LEE, &|_, _| 0.0);
}

fn kit_snowcat(out: &mut KitOut, ctx: &KitCtx, _: &Local) {
    let (a, b, _) = frame(ctx);
    snowcat(&mut out.mesh, a, b, false, 0.0, ctx.settings.flag("track_thrown"));
}
