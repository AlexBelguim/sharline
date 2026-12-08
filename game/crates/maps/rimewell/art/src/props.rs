//! The open ground's pieces, each drawn in its collision box as something that reads from far off (picture feedback
//! 2026-12-08: the open snow was an even scatter of small coloured boxes): wind-shaped snow drifts instead of wedges,
//! faceted rocks and ice blocks with snow on them, cargo sledges with their loads under tarps, crate stacks on pallets,
//! fuel drums on pallets in one colour per group, ribbed containers drifted in, field huts on skids, snow fences with
//! their drifts, and snowcats.
//!
//! Every piece keeps to its box (what you see is what you stand on); what lies outside it is low (a pallet's edge, a
//! drift's tail, the snow round a drum group's feet) and never cover.

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::kit::{Detail, Local, container};
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_rimewell::ground as g;

/// The way the prevailing wind blows (design frame, toward): off the ridge to the sea (`dressing::WIND_DEG`).
fn wind() -> Vec2 {
    Vec2::from_angle(74f32.to_radians())
}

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
pub fn drift(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    // the wind across the drift: its lee side is steeper, its crest leans that way
    let w = wind();
    let across = if along_x { w.y } else { w.x };
    let lee = if across >= 0.0 { 1.0 } else { -1.0 };
    let nu = ((len / 0.9).round() as usize).clamp(8, 16);
    let nv = 8;
    let ground = |p: Vec3| g::height(p.x, p.y);
    let top = b.z;
    let seed = a.x * 0.13 + a.y * 0.07;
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
            let paint = if k > 0.82 { paint_for(Tone::SnowCrest) } else { paint_for(Tone::Snow) };
            tri(m, paint, p00, p10, p11);
            tri(m, paint, p00, p11, p01);
        }
    }
}

/// A faceted rock in its box: a jittered, tapered block with a bevel ring, snow lying on its top.
pub fn boulder(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let c = (a + b) / 2.0;
    let half = Vec2::new((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
    let seed = (a.x * 3.1 + a.y * 1.7) as u32;
    let ring = |z: f32, k: f32, salt: u32| -> Vec<Vec3> {
        (0..7)
            .map(|i| {
                let ang = i as f32 / 7.0 * std::f32::consts::TAU + 0.4 * hash01(a.x, a.y, salt + i);
                let r = k * (0.82 + 0.18 * hash01(a.y, a.x, salt + 20 + i));
                let d = Vec2::from_angle(ang);
                // keep inside the box: a superellipse of the half extents
                let sx = d.x.abs().powf(0.6).copysign(d.x);
                let sy = d.y.abs().powf(0.6).copysign(d.y);
                Vec3::new(c.x + sx * half.x * r, c.y + sy * half.y * r, z)
            })
            .collect()
    };
    let gz = g::height(c.x, c.y);
    let z0 = gz - 0.4;
    let zm = gz + (b.z - gz) * 0.55;
    let lo = ring(z0, 0.98, seed);
    let mid = ring(zm, 1.0, seed + 40);
    let hi = ring(b.z - 0.12, 0.62, seed + 80);
    let rock = paint_for(Tone::Rock);
    for i in 0..7 {
        let j = (i + 1) % 7;
        for (r0, r1) in [(&lo, &mid), (&mid, &hi)] {
            let q = [r0[i], r0[j], r1[j], r1[i]];
            let mid_pt = (q[0] + q[1] + q[2] + q[3]) / 4.0;
            let n = (q[1] - q[0]).cross(q[3] - q[0]);
            let n = if n.dot(mid_pt - c.with_z(mid_pt.z)) < 0.0 { -n } else { n };
            m.poly(rock, &[q[0], q[1], q[2]], n);
            m.poly(rock, &[q[0], q[2], q[3]], n);
        }
    }
    // the top: a snow cap a little proud of the rock's top ring
    let cap: Vec<Vec3> = hi.iter().map(|p| *p + Vec3::Z * 0.12).collect();
    m.poly(paint_for(Tone::SnowCrest), &cap, Vec3::Z);
    for i in 0..7 {
        let j = (i + 1) % 7;
        let q = [hi[i], hi[j], cap[j], cap[i]];
        let mid_pt = (q[0] + q[2]) / 2.0;
        let n = (mid_pt - c.with_z(mid_pt.z)).with_z(0.0);
        m.poly(paint_for(Tone::SnowCrest), &q, n);
    }
}

/// A pressure-ridge ice block in its box: a slab tilted as the ice broke, its faces the ice's own blue-white, a
/// darker blue band where it was waterline, a little snow on its high side.
pub fn ice_block(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let k = (0.2 + 0.35 * hash01(a.x, a.y, 3)).min((b.x - a.x) * 0.25).min((b.y - a.y) * 0.25);
    let drop = (b.z - a.z) * (0.12 + 0.2 * hash01(a.x, a.y, 7));
    let tilt = (hash01(a.y, a.x, 9) * 4.0) as usize;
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
    m.hexa(paint_for(Tone::IceFace), [c[0], c[1], c[2], c[3], t[0], t[1], t[2], t[3]]);
    // the waterline band low on its sides: a ring just proud of the faces
    let ground = g::height((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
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
            m.poly(paint_for(Tone::BlueIce), &q, n);
        }
    }
    // snow on the high half of the top
    let (h0, h1) = (t[(tilt + 2) % 4], t[(tilt + 3) % 4]);
    let (l0, l1) = (t[(tilt + 1) % 4], t[tilt]);
    let s = [h0.lerp(l0, 0.12), h1.lerp(l1, 0.12), h1.lerp(l1, 0.55), h0.lerp(l0, 0.55)].map(|p| p + Vec3::Z * 0.05);
    let n = (t[1] - t[0]).cross(t[3] - t[0]);
    m.poly(paint_for(Tone::SnowCrest), &s, if n.z < 0.0 { -n } else { n });
}

/// A wooden crate in `l`'s coordinates: its body, edge battens, a stencilled band, snow on its top.
fn crate_box(m: &mut ArtMesh, l: &Local, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32, snow: bool) {
    let e = 0.06;
    l.cuboid(m, Paint::Wood, s0 + 0.02, t0 + 0.02, z0, s1 - 0.02, t1 - 0.02, z1 - 0.02);
    for (a0, a1) in [(s0, s0 + e), (s1 - e, s1)] {
        for (b0, b1) in [(t0, t0 + e), (t1 - e, t1)] {
            l.cuboid(m, Paint::WoodDark, a0, b0, z0, a1, b1, z1);
        }
    }
    for (b0, b1) in [(t0, t0 + e), (t1 - e, t1)] {
        l.cuboid(m, Paint::WoodDark, s0 + e, b0, z1 - e, s1 - e, b1, z1);
        l.cuboid(m, Paint::WoodDark, s0 + e, b0, z0, s1 - e, b1, z0 + e);
    }
    for (a0, a1) in [(s0, s0 + e), (s1 - e, s1)] {
        l.cuboid(m, Paint::WoodDark, a0, t0 + e, z1 - e, a1, t1 - e, z1);
        l.cuboid(m, Paint::WoodDark, a0, t0 + e, z0, a1, t1 - e, z0 + e);
    }
    // the stencil band on its long face
    let zm = (z0 + z1) / 2.0;
    l.cuboid(
        m,
        Paint::SteelDark,
        s0 + (s1 - s0) * 0.25,
        t0 + 0.005,
        zm - 0.06,
        s0 + (s1 - s0) * 0.75,
        t0 + 0.02,
        zm + 0.06,
    );
    if snow {
        l.cuboid(m, paint_for(Tone::SnowCrest), s0 + e, t0 + e, z1 - 0.02, s1 - e, t1 - e, z1 + 0.06);
    }
}

/// A pallet in `l`'s coordinates: three bearers and the top boards.
fn pallet(m: &mut ArtMesh, l: &Local, s0: f32, t0: f32, s1: f32, t1: f32, z: f32) {
    for k in 0..3 {
        let t = t0 + (t1 - t0 - 0.1) * k as f32 / 2.0;
        l.cuboid(m, Paint::WoodDark, s0, t, z, s1, t + 0.1, z + 0.1);
    }
    l.cuboid(m, Paint::Wood, s0, t0, z + 0.1, s1, t1, z + 0.14);
}

/// Crate stacks on pallets (the fill's 2.4 m square wood pieces), or, longer, a cargo sledge with its load (4.5 m).
pub fn crates(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let ground = g::height((a.x + b.x) / 2.0, (a.y + b.y) / 2.0).max(a.z);
    let h = b.z - ground;
    if len > 3.5 && wid < 2.2 {
        return sledge(m, &l, ground, h, hash01(a.x, a.y, 21));
    }
    if wid < 1.5 || h < 0.8 {
        crate_box(m, &l, 0.0, 0.0, a.z, len, wid, b.z, true);
        return;
    }
    pallet(m, &l, 0.05, 0.05, len - 0.05, wid - 0.05, ground);
    let z = ground + 0.14;
    // two crates side by side, a smaller one on top of the first
    let split = len * (0.45 + 0.1 * hash01(a.x, a.y, 22));
    let top1 = z + (h - 0.14) * 0.62;
    crate_box(m, &l, 0.1, 0.1, z, split - 0.03, wid - 0.1, top1, false);
    crate_box(m, &l, split + 0.03, 0.15, z, len - 0.1, wid - 0.15, z + (h - 0.14) * 0.55, true);
    crate_box(m, &l, 0.25, 0.25, top1, split - 0.2, wid - 0.3, b.z - 0.06, true);
}

/// A cargo sledge in `l` (its length along s): two runners curling up at the front, cross members and a deck, and
/// its load: a tarped bundle under straps, or crates, or a fuel bladder.
fn sledge(m: &mut ArtMesh, l: &Local, ground: f32, h: f32, pick: f32) {
    let (len, wid) = (l.len, l.wid);
    let z = ground - 0.05;
    let deck = z + 0.38;
    for t in [0.12, wid - 0.22] {
        l.cuboid(m, Paint::SteelDark, 0.4, t, z, len - 0.2, t + 0.1, z + 0.08);
        // the curl at the front
        l.bar(m, Paint::SteelDark, (len - 0.25, t + 0.05, z + 0.04), (len - 0.02, t + 0.05, z + 0.42), 0.1);
        // stanchions from the runner to the deck
        for s in [0.6, len * 0.5, len - 0.6] {
            l.cuboid(m, Paint::SteelDark, s - 0.04, t + 0.02, z + 0.08, s + 0.04, t + 0.08, deck - 0.06);
        }
    }
    l.cuboid(m, Paint::WoodDark, 0.3, 0.05, deck - 0.06, len - 0.3, wid - 0.05, deck);
    // the tow bar
    l.bar(m, Paint::CraneYellow, (len - 0.3, wid / 2.0, deck - 0.1), (len - 0.02, wid / 2.0, z + 0.2), 0.08);
    let top = ground + h;
    if pick < 0.45 {
        // a tarped bundle: a rounded load, straps over it
        let tarp = if pick < 0.2 { Paint::Olive } else { Paint::RackBlue };
        let profile = [
            (-(wid / 2.0 - 0.12), deck),
            (wid / 2.0 - 0.12, deck),
            (wid / 2.0 - 0.2, top - 0.25),
            (wid / 2.0 - 0.45, top - 0.02),
            (-(wid / 2.0 - 0.45), top - 0.02),
            (-(wid / 2.0 - 0.2), top - 0.25),
        ];
        let c = if l.along_x { l.o.y + wid / 2.0 } else { l.o.x + wid / 2.0 };
        let (s0, s1) = if l.along_x { (l.o.x + 0.45, l.o.x + len - 0.5) } else { (l.o.y + 0.45, l.o.y + len - 0.5) };
        m.extrude(tarp, &profile, l.along_x, c, s0, s1);
        // straps
        for k in 1..4 {
            let s = 0.45 + (len - 0.95) * k as f32 / 4.0;
            l.cuboid(m, Paint::CraneYellow, s - 0.04, 0.08, deck, s + 0.04, wid - 0.08, top);
        }
        // snow on its top
        l.cuboid(
            m,
            paint_for(Tone::SnowCrest),
            0.6,
            wid / 2.0 - 0.35,
            top - 0.02,
            len - 0.7,
            wid / 2.0 + 0.35,
            top + 0.04,
        );
    } else if pick < 0.75 {
        // crates, lashed down
        let n = 3;
        for k in 0..n {
            let s0 = 0.45 + (len - 0.95) * k as f32 / n as f32;
            let s1 = 0.45 + (len - 0.95) * (k + 1) as f32 / n as f32 - 0.06;
            let zt = if k == 1 { top - 0.06 } else { deck + (top - deck) * 0.8 };
            crate_box(m, l, s0, 0.12, deck, s1, wid - 0.12, zt, true);
        }
        l.cuboid(
            m,
            Paint::CraneYellow,
            0.45,
            wid * 0.5 - 0.03,
            deck,
            len - 0.5,
            wid * 0.5 + 0.03,
            deck + (top - deck) * 0.8 + 0.02,
        );
    } else {
        // a fuel bladder: a flat rounded pillow, its fittings and a hose
        let r = ((top - deck) / 2.0).min(wid / 2.0 - 0.1);
        let c = if l.along_x { l.o.y + wid / 2.0 } else { l.o.x + wid / 2.0 };
        let (s0, s1) = if l.along_x { (l.o.x + 0.5, l.o.x + len - 0.5) } else { (l.o.y + 0.5, l.o.y + len - 0.5) };
        let hw = wid / 2.0 - 0.12;
        let profile = [
            (-hw, deck),
            (hw, deck),
            (hw, deck + r * 0.7),
            (hw - r * 0.5, deck + 2.0 * r - 0.02),
            (-(hw - r * 0.5), deck + 2.0 * r - 0.02),
            (-hw, deck + r * 0.7),
        ];
        m.extrude(Paint::OliveDark, &profile, l.along_x, c, s0, s1);
        let p = l.p(len - 0.6, wid / 2.0, deck + 2.0 * r - 0.02);
        m.prism(Paint::SteelDark, p, p + Vec3::Z * 0.08, 0.12, 8);
        l.cuboid(
            m,
            paint_for(Tone::SnowCrest),
            0.8,
            wid / 2.0 - 0.4,
            deck + 2.0 * r - 0.02,
            len - 1.0,
            wid / 2.0 + 0.4,
            deck + 2.0 * r + 0.03,
        );
    }
}

/// A fuel drum standing in its box: hoops and a rim, the bung on its lid, snow on it; standing on its pallet.
pub fn drum(m: &mut ArtMesh, a: Vec3, b: Vec3, paint: Paint) {
    let c = Vec2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let r = ((b.x - a.x).min(b.y - a.y) / 2.0 - 0.04).min(0.42);
    let ground = g::height(c.x, c.y).max(a.z);
    let half = (b.x - a.x).min(b.y - a.y) / 2.0;
    // its own pallet square
    m.cuboid(
        Paint::WoodDark,
        Vec3::new(c.x - half, c.y - half, ground - 0.1),
        Vec3::new(c.x + half, c.y + half, ground + 0.045),
    );
    m.cuboid(
        Paint::Wood,
        Vec3::new(c.x - half, c.y - half, ground + 0.045),
        Vec3::new(c.x + half, c.y + half, ground + 0.12),
    );
    let z0 = ground + 0.12;
    let z1 = b.z - 0.06;
    m.prism(paint, c.extend(z0), c.extend(z1), r, 12);
    for f in [0.3, 0.68] {
        let z = z0 + (z1 - z0) * f;
        m.prism(Paint::SteelDark, c.extend(z - 0.025), c.extend(z + 0.025), r + 0.015, 12);
    }
    m.prism(Paint::SteelDark, c.extend(z1 - 0.03), c.extend(z1 + 0.01), r + 0.01, 12);
    m.prism(paint_for(Tone::SnowCrest), c.extend(z1 + 0.01), c.extend(b.z), r - 0.02, 12);
}

/// A container drifted in: Harbour Yard's ribbed box in its collision box, snow on its roof, a drift banked against
/// its windward side (low, outside it).
pub fn drifted_container(m: &mut ArtMesh, a: Vec3, b: Vec3, colour: u8) {
    let l = Local::of(a, b, None);
    let h = b.z - a.z;
    container(m, &l, h - 0.08, colour, Detail::Full);
    l.cuboid(m, paint_for(Tone::SnowCrest), 0.2, 0.2, h - 0.08, l.len - 0.2, l.wid - 0.2, h);
}

/// A field hut on skids (a living van): clad walls with a door and a window, a roof with snow and a stove pipe.
pub fn hut(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let l = Local::of(a, b, None);
    let (len, wid, h) = (l.len, l.wid, b.z - a.z);
    let ground = g::height((a.x + b.x) / 2.0, (a.y + b.y) / 2.0) - a.z;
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
    l.cuboid(m, paint_for(Tone::SnowCrest), 0.08, 0.08, h - 0.1, len - 0.08, wid - 0.08, h);
    let p = l.p(len * 0.75, wid * 0.7, h);
    m.prism(Paint::SteelDark, p, p + Vec3::Z * 0.9, 0.08, 8);
    m.frustum(Paint::SteelDark, p + Vec3::Z * 0.9, p + Vec3::Z * 1.0, 0.16, 0.05, 8);
}

/// A snow fence in its thin box: posts every 2.5 m, weathered slats with gaps, a drift piled against its lee side
/// (low, outside the box).
pub fn snow_fence(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let l = Local::flat(a, b, Some(along_x));
    let (len, wid) = (l.len, l.wid);
    let ground = g::height((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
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
    let w = wind();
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
            q.with_z(g::height(q.x, q.y) - 0.15 + up)
        };
        let (ha, hb) = (rise * k(sa) + 0.15, rise * k(sb) + 0.15);
        tri(m, paint_for(Tone::Snow), p(sa, t0, ha), p(sb, t0, hb), p(sb, t1, 0.0));
        tri(m, paint_for(Tone::Snow), p(sa, t0, ha), p(sb, t1, 0.0), p(sa, t1, 0.0));
    }
}

/// A snowcat in its box: two wide tracks on road wheels, the red body with its engine hood, the cab with windows, a
/// light bar and snow on the roof, a dozer blade on the front.
pub fn snowcat(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let mut l = Local::flat(a, b, Some(along_x));
    l.flip = hash01(a.x, a.y, 31) < 0.5;
    let (len, wid) = (l.len, l.wid);
    let ground = g::height((a.x + b.x) / 2.0, (a.y + b.y) / 2.0).max(a.z);
    let z = ground;
    let top = b.z;
    let tw = 0.7;
    let red = Paint::Box(0);
    // the tracks: a rounded loop each side, road wheels on the outer face, grousers on the ground run
    for (t0, t1) in [(0.0, tw), (wid - tw, wid)] {
        let r = 0.45;
        l.cuboid(m, Paint::Rubber, 0.5 + r - 0.5, t0, z, len - 0.5 - r + 0.5, t1, z + 0.95);
        for s in [0.5, len - 0.5] {
            l.drum(m, Paint::Rubber, s, z + r + 0.02, t0, t1, r + 0.02, 10);
        }
        let outer = if t0 < wid / 2.0 { t0 - 0.02 } else { t1 + 0.02 };
        let (o0, o1) = if t0 < wid / 2.0 { (outer, t0 + 0.02) } else { (t1 - 0.02, outer) };
        for k in 0..5 {
            let s = 0.6 + (len - 1.2) * k as f32 / 4.0;
            l.drum(m, Paint::SteelDark, s, z + 0.42, o0, o1, 0.3, 10);
        }
    }
    // the body between the tracks and over them
    l.cuboid(m, red, 0.3, tw, z + 0.35, len - 0.1, wid - tw, z + 0.95);
    l.cuboid(m, red, 0.05, 0.0, z + 0.95, len - 0.05, wid, z + 1.25);
    // the engine hood at the front, the cab behind it
    let cab0 = len * 0.42;
    l.cuboid(m, red, cab0 + 0.1, 0.15, z + 1.25, len - 0.2, wid - 0.15, z + 1.75);
    l.cuboid(m, Paint::SteelDark, len - 0.25, 0.4, z + 1.3, len - 0.19, wid - 0.4, z + 1.65);
    let roof = top - 0.12;
    l.cuboid(m, red, 0.25, 0.2, z + 1.25, cab0, wid - 0.2, roof);
    // windows round the cab
    let (w0, w1) = (z + 1.75, roof - 0.12);
    l.cuboid(m, Paint::Glass, cab0, 0.3, w0, cab0 + 0.02, wid - 0.3, w1);
    for (t0, t1) in [(0.18, 0.2), (wid - 0.2, wid - 0.18)] {
        l.cuboid(m, Paint::Glass, 0.45, t0, w0, cab0 - 0.2, t1, w1);
    }
    // the roof's snow; the light bar over the windscreen, its lamps facing forward, the amber beacon on it
    l.cuboid(m, paint_for(Tone::SnowCrest), 0.3, 0.25, roof, cab0 - 0.08, wid - 0.25, top);
    l.cuboid(m, Paint::SteelDark, cab0 - 0.06, 0.3, roof - 0.02, cab0 + 0.06, wid - 0.3, roof + 0.08);
    for t in [0.45, wid - 0.75] {
        l.cuboid(m, paint_for(Tone::Lamp), cab0 + 0.06, t, roof, cab0 + 0.08, t + 0.3, roof + 0.07);
    }
    l.cuboid(
        m,
        paint_for(Tone::PlaneOrange),
        cab0 - 0.05,
        wid / 2.0 - 0.1,
        roof + 0.08,
        cab0 + 0.05,
        wid / 2.0 + 0.1,
        top,
    );
}

/// The paint a fuel drum takes: one colour for a whole group (from where the group stands), from a calm set.
pub fn drum_paint(c: Vec2) -> Paint {
    let k = hash01((c.x / 9.0).round(), (c.y / 9.0).round(), 41);
    [Paint::Box(0), Paint::Box(1), Paint::Box(7), Paint::OliveDark, Paint::Box(0)][(k * 5.0) as usize % 5]
}
