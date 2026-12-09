//! The seabed dressed: darker patches and ripple fields on the sand, sea grass beds with shells and starfish, the
//! bommies as rock outcrops crusted with coral, the vent chimneys and small bubble vents, the Pipe Road as a round
//! flanged pipe with its valve houses, the kelp pens' anchor blocks with their lines and floats, cables half buried
//! in the sand between the outposts and the city, and lit marker buoys along the approaches. Clustered, not scattered.
//! Nothing here collides (the rocks, pods and dunes that do are the fill's: `fill.rs`).

use crate::dress::{Fr, barnacles, plume, weed};
use crate::fill::{anemone, lump, sea_fan};
use crate::harbour::mesh::{ArtMesh, hash01, mark_lift};
use crate::harbour::{Paint, PaintDef};
use crate::kit::{clear, coral};
use bevy::prelude::*;
use vetf_map_lantern_reef::layout::{self, seabed_z};
use vetf_map_lantern_reef::{Piece, Role};

const TAU: f32 = std::f32::consts::TAU;

/// The sand in the lee of a drift: clearly darker than the bed, so the patches read through the water's haze.
pub const SAND_DEEP: Paint =
    Paint::Own(&PaintDef { name: "lantern_reef.sand_deep", srgb: [206, 180, 134], layer: 1, ..PaintDef::BASE });
/// A shaft of sunlight in the water: a faint, see-through pale sheet.
pub const SUNBEAM: Paint = Paint::Own(&PaintDef {
    name: "lantern_reef.sunbeam",
    srgb: [226, 250, 240],
    glow: 0.35,
    alpha: 0.07,
    ..PaintDef::BASE
});

/// Whether a point is open sand south of the reef's slope: clear of the city and of the sub channel.
fn open_sand(p: Vec2, margin: f32) -> bool {
    let (cx0, _, cx1, cy1) = layout::SUB_CHANNEL;
    p.x > 3.0
        && p.x < layout::PLAY_X1 - 3.0
        && p.y > 3.0
        && p.y < layout::REEF_SLOPE.0 - margin
        && !(p.x > cx0 - margin && p.x < cx1 + margin && p.y < cy1 + margin)
        && clear(p)
}

/// A flat mark on the sand: a fan round `c` through `pts`, lifted by its paint's layer.
fn mark(m: &mut ArtMesh, paint: Paint, c: Vec2, pts: &[Vec2], z: f32) {
    let z = z + mark_lift(paint);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        m.poly(paint, &[c.extend(z), a.extend(z), b.extend(z)], Vec3::Z);
    }
}

/// The sand's own look: darker patches in drifts of two or three, and fields of pale ripple crests.
pub fn sand(m: &mut ArtMesh) {
    let mut gy = 12.0;
    while gy < layout::REEF_SLOPE.0 {
        let mut gx = 10.0;
        while gx < layout::PLAY_X1 {
            let (hx, hy) = (hash01(gx, gy, 301), hash01(gy, gx, 302));
            let c = Vec2::new(gx + (hx - 0.5) * 24.0, gy + (hy - 0.5) * 24.0);
            // a drift of patches
            if hash01(gx, gy, 303) < 0.7 {
                let n = 2 + (hx * 2.9) as usize;
                let drift = Vec2::from_angle(hy * TAU);
                for k in 0..n {
                    let pc = c + drift * (k as f32 * 5.0) + drift.perp() * (hash01(gx + k as f32, gy, 304) - 0.5) * 5.0;
                    let r = 3.0 + hash01(gx, gy + k as f32, 305) * 3.6;
                    let pts: Vec<Vec2> = (0..9)
                        .map(|i| {
                            let a = i as f32 / 9.0 * TAU;
                            let rr = r * (0.7 + 0.3 * hash01(pc.x + i as f32, pc.y, 306));
                            pc + Vec2::new(a.cos() * rr * 1.5, a.sin() * rr).rotate(drift)
                        })
                        .collect();
                    if open_sand(pc, r * 1.5) && pts.iter().all(|p| open_sand(*p, 0.5)) {
                        mark(m, SAND_DEEP, pc, &pts, 0.0);
                    }
                }
            }
            // a ripple field: parallel wavy crests
            let rc = c + Vec2::new(hy - 0.5, hx - 0.5) * 30.0;
            if hash01(gx, gy, 307) < 0.85 && open_sand(rc, 7.0) {
                let u = Vec2::from_angle((hash01(gx, gy, 308) - 0.5) * 0.9 + 0.3);
                let v = u.perp();
                let lines = 6 + (hx * 6.0) as i32;
                for l in 0..lines {
                    let off = (l as f32 - lines as f32 / 2.0) * 0.62;
                    let len = 5.0 + hash01(gx + l as f32, gy, 309) * 5.0;
                    let s0 = -len / 2.0 + (hash01(gy + l as f32, gx, 310) - 0.5) * 2.0;
                    let segs = (len / 1.3).ceil() as i32;
                    let wave = |s: f32| (s * 1.1 + l as f32 * 0.4).sin() * 0.16;
                    let z = mark_lift(Paint::ReefRipple);
                    for k in 0..segs {
                        let (a, b) = (s0 + len * k as f32 / segs as f32, s0 + len * (k + 1) as f32 / segs as f32);
                        // the crest thins to a point at both ends
                        let w = |s: f32| 0.17 * (1.0 - ((s - s0) / len * 2.0 - 1.0).abs().powi(3)).max(0.08);
                        let q = |s: f32, side: f32| (rc + u * s + v * (off + wave(s) + side * w(s))).extend(z);
                        if open_sand(rc + u * a + v * off, 0.6) && open_sand(rc + u * b + v * off, 0.6) {
                            m.poly(Paint::ReefRipple, &[q(a, -1.0), q(b, -1.0), q(b, 1.0), q(a, 1.0)], Vec3::Z);
                        }
                    }
                }
            }
            gx += 30.0;
        }
        gy += 30.0;
    }
}

/// A giant clam: two fluted shells, open, its mantle showing.
fn clam(m: &mut ArtMesh, base: Vec3, r: f32, yaw: f32, seed: f32) {
    let f = Fr::new(base, yaw);
    for s in [-1.0, 1.0] {
        let g = Fr { o: f.p(0.0, s * r * 0.28, 0.0), ..f };
        lump(
            m,
            &g,
            Paint::Barnacle,
            Paint::Barnacle,
            r,
            r * 0.42,
            r * 0.8,
            &[(0.0, 0.7), (0.5, 1.0), (1.0, 0.8)],
            7,
            0.12,
            seed + s,
        );
    }
    let c = if hash01(seed, 1.0, 311) < 0.5 { Paint::CoralViolet } else { Paint::SeaGlass };
    f.b(m, c, -r * 0.75, -r * 0.1, r * 0.3, r * 0.75, r * 0.1, r * 0.72);
}

/// A starfish: five flat arms.
fn starfish(m: &mut ArtMesh, base: Vec3, r: f32, seed: f32) {
    let c = if hash01(seed, 2.0, 312) < 0.5 { Paint::CoralOrange } else { Paint::CoralPink };
    let a0 = hash01(seed, 3.0, 313) * TAU;
    for i in 0..5 {
        let a = a0 + i as f32 / 5.0 * TAU;
        let tip = base + Vec3::new(a.cos(), a.sin(), 0.0) * r + Vec3::Z * 0.02;
        m.frustum(c, base + Vec3::Z * 0.05, tip, r * 0.28, 0.02, 4);
    }
}

/// Sea grass beds: dense tufts in a rough oval, thinning to its edge, with shells and starfish in and about them.
pub fn grass_beds(m: &mut ArtMesh) {
    let mut gy = 20.0;
    while gy < layout::SITE.3 - 10.0 {
        let mut gx = 20.0;
        while gx < layout::PLAY_X1 - 10.0 {
            let (h1, h2) = (hash01(gx, gy, 320), hash01(gy, gx, 321));
            let c = Vec2::new(gx + (h1 - 0.5) * 30.0, gy + (h2 - 0.5) * 30.0);
            let on_slope = c.y > layout::REEF_SLOPE.0 - 8.0 && c.y < layout::REEF_SLOPE.1 + 3.0;
            if hash01(gx, gy, 322) < 0.62 && clear(c) && !on_slope && (c.y > layout::REEF_SLOPE.1 || open_sand(c, 2.0))
            {
                let (rx, ry) = (3.0 + h1 * 4.5, 2.0 + h2 * 3.0);
                let turn = Vec2::from_angle(h1 * TAU);
                let n = 22 + (h2 * 30.0) as i32;
                for k in 0..n {
                    let fk = k as f32;
                    let a = hash01(c.x + fk, c.y, 323) * TAU;
                    // more of them toward the middle
                    let r = hash01(c.y + fk, c.x, 324).powf(0.7);
                    let p = c + Vec2::new(a.cos() * rx * r, a.sin() * ry * r).rotate(turn);
                    if !clear(p) || (p.y > layout::REEF_SLOPE.0 - 1.0 && p.y < layout::REEF_SLOPE.1 + 1.0) {
                        continue;
                    }
                    let base = p.extend(seabed_z(p.y));
                    let hh = (0.35 + hash01(fk, c.x + c.y, 325) * 0.55) * (1.25 - r * 0.5);
                    weed(m, base, hh, c.x + fk);
                    let s = hash01(c.x - fk, c.y, 326);
                    if s < 0.05 {
                        clam(m, base + Vec3::new(0.5, 0.3, -0.03), 0.3 + s * 4.0, s * 3000.0, c.x + fk);
                    } else if s < 0.13 {
                        starfish(m, base + Vec3::new(-0.4, 0.5, 0.0), 0.22 + s, c.y + fk);
                    } else if s < 0.2 {
                        anemone(m, base + Vec3::new(0.3, -0.5, 0.0), 0.16 + s * 0.6, c.x * fk);
                    }
                }
            }
            gx += 42.0;
        }
        gy += 42.0;
    }
}

/// A bommie: a rock outcrop in its two stacked octagons, crusted with coral colonies, fans and anemones.
pub fn bommie(m: &mut ArtMesh, x: f32, y: f32, r: f32) {
    let rr = r * 0.5;
    let h = 3.0 + r * 0.25;
    let base = seabed_z(y - rr) - 0.3;
    let top = seabed_z(y) + h;
    let f = Fr::new(Vec3::new(x, y, base), 22.5);
    let seed = x + y;
    let k = (h * 0.6 + seabed_z(y) - base) / (top - base);
    let rings = [(0.0, 0.92), (k * 0.5, 0.98), (k, 0.9), (k + 0.02, 0.6), ((1.0 + k) / 2.0, 0.58), (1.0, 0.44)];
    lump(m, &f, Paint::Rock, Paint::Barnacle, rr, rr, top - base, &rings, 8, 0.08, seed);
    let paints = [Paint::CoralPink, Paint::CoralYellow, Paint::CoralViolet, Paint::CoralOrange];
    // on the shoulder and the crown
    for i in 0..7 {
        let fi = i as f32;
        let a = fi / 7.0 * TAU + hash01(seed, fi, 330);
        let (ring_r, z) = if i % 2 == 0 { (rr * 0.72, base + (top - base) * k) } else { (rr * 0.22, top) };
        let p = Vec3::new(x + a.cos() * ring_r, y + a.sin() * ring_r, z - 0.06 - 0.013 * fi);
        coral(m, p, 0.45 + hash01(fi, seed, 331) * 0.5, hash01(seed + fi, 1.0, 332), paints[i % 4]);
    }
    // at its foot
    for i in 0..6 {
        let fi = i as f32;
        let a = fi / 6.0 * TAU + hash01(seed, fi, 333) * 0.8;
        let p = Vec2::new(x + a.cos() * (rr + 0.8), y + a.sin() * (rr + 0.8));
        let g = p.extend(seabed_z(p.y));
        match i % 3 {
            0 => sea_fan(m, g, a.to_degrees() + 90.0, 1.2 + hash01(fi, seed, 334), paints[(i + 2) % 4]),
            1 => anemone(m, g, 0.3, seed + fi),
            _ => weed(m, g, 0.9, seed + fi),
        }
    }
    for i in 0..4 {
        let a = (i as f32 * 90.0 + 30.0 + seed).to_radians();
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = Vec3::new(x, y, base + (top - base) * k * 0.55) + out * rr * 0.9;
        barnacles(m, p, out, Vec3::new(-out.y, out.x, 0.0), Vec3::Z, seed + i as f32);
    }
}

/// A vent chimney in the vent field's lump (r 1.6, 6 m): a crusted, stepped stack, sulphur at its lip, a plume of
/// bubbles, smaller vents and tube worms at its foot.
pub fn chimney(m: &mut ArtMesh, c: Vec2) {
    let (r, h) = (1.6, 6.0);
    let seed = c.x - c.y;
    let f = Fr::new(c.extend(-0.3), seed);
    let rings = [(0.0, 0.98), (0.2, 0.86), (0.42, 0.9), (0.62, 0.58), (0.64, 0.5), (0.86, 0.5), (1.0, 0.34)];
    lump(m, &f, Paint::Soot, Paint::CoralYellow, r, r, h + 0.3, &rings, 8, 0.1, seed);
    plume(m, c.extend(h), 1.0, 12, seed);
    for i in 0..5 {
        let fi = i as f32;
        let a = fi / 5.0 * TAU + hash01(seed, fi, 340);
        let d = r + 0.9 + hash01(fi, seed, 341) * 2.2;
        let p = (c + Vec2::from_angle(a) * d).extend(0.0);
        if i % 2 == 0 {
            let hh = 0.5 + hash01(seed, fi, 342) * 0.9;
            lump(
                m,
                &Fr::new(p - Vec3::Z * 0.1, a),
                Paint::Soot,
                Paint::CoralYellow,
                0.45,
                0.4,
                hh,
                &[(0.0, 1.0), (0.5, 0.7), (1.0, 0.4)],
                6,
                0.15,
                seed + fi,
            );
            plume(m, p + Vec3::Z * hh, 0.4, 6, seed + fi);
        } else {
            // tube worms: pale tubes with red plumes
            for t in 0..5 {
                let ft = t as f32;
                let q = p + Vec3::new((ft * 2.4).cos(), (ft * 2.4).sin(), 0.0) * 0.22;
                let th = 0.45 + hash01(seed + ft, fi, 343) * 0.6;
                m.frustum(Paint::Barnacle, q, q + Vec3::Z * th, 0.06, 0.05, 5);
                m.frustum(Paint::TailRed, q + Vec3::Z * th, q + Vec3::Z * (th + 0.14), 0.045, 0.09, 5);
            }
        }
    }
    for i in 0..3 {
        let a = (i as f32 * 120.0 + seed * 10.0).to_radians();
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        barnacles(
            m,
            c.extend(1.4 + i as f32) + out * r * 0.86,
            out,
            Vec3::new(-out.y, out.x, 0.0),
            Vec3::Z,
            seed + i as f32,
        );
    }
}

/// Small bubble vents on the sand: a cracked mound and a string of bubbles; most of them in the vent field.
pub fn bubble_vents(m: &mut ArtMesh) {
    let mut spots: Vec<Vec2> = Vec::new();
    for (i, v) in layout::VENTS.iter().enumerate() {
        for k in 0..4 {
            let a = hash01(v.x, k as f32, 350) * TAU;
            spots.push(*v + Vec2::from_angle(a) * (7.0 + hash01(v.y, k as f32 + i as f32, 351) * 9.0));
        }
    }
    for i in 0..22 {
        let fi = i as f32;
        spots.push(Vec2::new(20.0 + hash01(fi, 1.0, 352) * 540.0, 12.0 + hash01(fi, 2.0, 353) * 400.0));
    }
    for (i, p) in spots.into_iter().enumerate() {
        if !open_sand(p, 2.0) {
            continue;
        }
        let seed = p.x * 0.3 + p.y;
        let f = Fr::new(p.extend(-0.05), seed * 40.0);
        lump(
            m,
            &f,
            Paint::Soot,
            Paint::ReefSandShade,
            0.6,
            0.5,
            0.3,
            &[(0.0, 1.0), (0.6, 0.7), (1.0, 0.35)],
            6,
            0.2,
            seed,
        );
        plume(m, p.extend(0.25), 0.5, 6 + i % 4, seed);
        m.frustum(Paint::CoralYellow, p.extend(0.24), p.extend(0.27), 0.2, 0.16, 6);
    }
}

/// The Pipe Road: a round pipe in the collision's square run, flanged every 5 m, banded in the plant's orange, on its
/// saddles (the sim's), weed and barnacles along it.
pub fn pipe_road(m: &mut ArtMesh) {
    for (i, w) in layout::PIPE_ROAD.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let len = a.distance(b);
        let f = Fr::along(a.extend(0.0), (b - a) / len);
        let (z, r) = (1.1, 0.78);
        f.c(m, Paint::Steel, (0.0, 0.0, z), (len, 0.0, z), r, 12);
        let n = (len / 5.0).round() as i32;
        for k in 0..=n {
            let s = len * k as f32 / n as f32;
            let (s0, s1) = ((s - 0.12).max(0.0), (s + 0.12).min(len));
            f.c(m, Paint::SteelDark, (s0, 0.0, z), (s1, 0.0, z), r + 0.02, 12);
            if k % 4 == 2 {
                f.c(m, Paint::SignalOrange, (s + 0.5, 0.0, z), (s + 1.6, 0.0, z), r + 0.012, 12);
            }
            if k < n {
                let sm = s + len / n as f32 * 0.5;
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                weed(m, f.p(sm, side * 1.1, 0.0), 0.6 + hash01(sm, 1.0, 360) * 0.8, sm + i as f32);
                if k % 3 == 0 {
                    barnacles(m, f.p(sm + 1.0, 0.0, z + r - 0.02), Vec3::Z, f.v(1.0, 0.0, 0.0), f.v(0.0, 1.0, 0.0), sm);
                }
            }
        }
        // an elbow's collar at the corner
        m.frustum(Paint::SteelDark, b.extend(z - 0.95), b.extend(z + 0.95), 0.95, 0.95, 10);
    }
}

/// A valve house beside the Pipe Road (the sim's 2 m box, 2.5 tall): a hand wheel, a stub to the pipe, plates, a lamp.
pub fn valve_house(m: &mut ArtMesh, c: Vec2) {
    let f = Fr::new(c.extend(0.0), 0.0);
    f.b(m, Paint::SteelDark, -1.03, -1.03, 0.0, 1.03, 1.03, 0.25);
    f.b(m, Paint::SteelDark, -1.03, -1.03, 2.3, 1.03, 1.03, 2.53);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.b(m, Paint::SteelDark, sx * 1.03, sy * 1.03, 0.25, sx * 0.88, sy * 0.88, 2.3);
        }
    }
    f.c(m, Paint::Steel, (0.0, -1.0, 1.1), (0.0, -2.2, 1.1), 0.35, 8);
    f.c(m, Paint::SteelDark, (0.0, -1.05, 1.1), (0.0, -1.2, 1.1), 0.45, 8);
    f.c(m, Paint::SteelDark, (0.0, 0.0, 2.53), (0.0, 0.0, 3.0), 0.08, 6);
    f.c(m, Paint::TailRed, (0.0, 0.0, 3.0), (0.0, 0.0, 3.08), 0.5, 10);
    f.bar(m, Paint::TailRed, (-0.5, 0.0, 3.04), (0.5, 0.0, 3.04), 0.07);
    f.b(m, Paint::Hazard, -0.5, 1.0, 1.0, 0.5, 1.035, 1.7);
    f.b(m, Paint::Lamp, -0.2, 1.0, 1.9, 0.2, 1.05, 2.05);
    barnacles(m, f.p(0.9, 1.03, 0.6), Vec3::Y, Vec3::X, Vec3::Z, c.x);
}

/// A kelp pen's anchor block (2 m, 1.5 tall): an iron ring, a line up to a float, mussels on the line.
pub fn pen_anchor(m: &mut ArtMesh, c: Vec2, i: usize) {
    let z = seabed_z(c.y);
    let f = Fr::new(c.extend(z), 0.0);
    for sx in [-1.0, 1.0] {
        f.b(m, Paint::Plinth, sx * 1.02, -1.02, 0.0, sx * 0.86, 1.02, 0.3);
        f.b(m, Paint::Plinth, -0.86, sx * 1.02, 0.0, 0.86, sx * 0.86, 0.3);
    }
    f.c(m, Paint::SteelDark, (0.0, 0.0, 1.5), (0.0, 0.0, 1.62), 0.3, 8);
    f.c(m, Paint::SteelDark, (-0.2, 0.0, 1.78), (0.2, 0.0, 1.78), 0.07, 6);
    for s in [-0.2, 0.2] {
        f.c(m, Paint::SteelDark, (s, 0.0, 1.6), (s, 0.0, 1.8), 0.05, 5);
    }
    let seed = c.x + c.y;
    let top =
        f.p((hash01(seed, 1.0, 370) - 0.5) * 3.0, (hash01(seed, 2.0, 371) - 0.5) * 3.0, 11.0 + (i % 3) as f32 * 2.5);
    let foot = f.p(0.0, 0.0, 1.8);
    m.frustum(Paint::Hazard, foot, top, 0.05, 0.05, 4);
    for k in 1..7 {
        let p = foot.lerp(top, k as f32 / 7.5);
        m.frustum(Paint::Soot, p - Vec3::Z * 0.25, p + Vec3::Z * 0.25, 0.14, 0.2, 5);
    }
    m.frustum(Paint::Trim, top, top + Vec3::Z * 1.1, 0.42, 0.42, 8);
    m.frustum(Paint::SignCoral, top + Vec3::Z * 0.4, top + Vec3::Z * 0.7, 0.44, 0.44, 8);
    m.frustum(Paint::Trim, top + Vec3::Z * 1.1, top + Vec3::Z * 1.4, 0.42, 0.12, 8);
    barnacles(m, f.p(1.02, 0.2, 0.8), Vec3::X, Vec3::Y, Vec3::Z, seed);
    barnacles(m, f.p(-0.3, 0.4, 1.5), Vec3::Z, Vec3::X, Vec3::Y, seed + 1.0);
    weed(m, f.p(1.4, -0.6, 0.0), 1.0, seed);
}

/// Cables on the sand between the outposts, the bells and the city: sagging runs, part of each buried, a marker
/// stake where one dives under.
pub fn cables(m: &mut ArtMesh) {
    let v = Vec2::new;
    let runs: [(Vec2, Vec2); 9] = [
        (v(398.0, 30.0), v(426.5, 23.0)),
        (v(433.0, 25.5), v(452.0, 84.6)),
        (v(128.0, 33.0), v(140.0, 69.6)),
        (v(470.0, 167.0), v(470.0, 150.4)),
        (v(557.0, 201.0), v(543.0, 219.0)),
        (v(556.4, 343.0), v(574.0, 330.0)),
        (v(150.0, 458.3), v(158.0, 339.0)),
        (v(264.6, 398.0), v(233.2, 402.0)),
        (v(120.0, 74.0), v(96.0, 120.0)),
    ];
    for (ri, (a, b)) in runs.into_iter().enumerate() {
        let len = a.distance(b);
        let u = (b - a) / len;
        let n = (len / 2.4).ceil() as i32;
        let at = |k: i32| {
            let s = len * k as f32 / n as f32;
            let p = a + u * s + u.perp() * ((s * 0.21 + ri as f32).sin() * 0.9 * (1.0 - (2.0 * s / len - 1.0).powi(4)));
            p.extend(seabed_z(p.y))
        };
        for k in 0..n {
            let (p, q) = (at(k), at(k + 1));
            // every fifth and sixth piece lies under the sand
            let buried = k % 7 >= 5 && k > 0 && k < n - 1;
            if buried {
                if k % 7 == 5 {
                    let g = Fr::new(p - Vec3::Z * 0.05, ri as f32 * 50.0);
                    lump(
                        m,
                        &g,
                        Paint::ReefSandShade,
                        Paint::ReefSandShade,
                        0.8,
                        0.55,
                        0.22,
                        &[(0.0, 1.0), (0.6, 0.7), (1.0, 0.3)],
                        6,
                        0.2,
                        p.x,
                    );
                    let s = p + Vec3::new(0.7, 0.5, 0.0);
                    m.frustum(Paint::Steel, s, s + Vec3::Z * 1.1, 0.03, 0.03, 4);
                    m.bar(Paint::SignalOrange, s + Vec3::Z * 0.95, s + Vec3::new(0.3, 0.0, 0.95), 0.2);
                }
                continue;
            }
            let lift = |p: Vec3, k: i32| p + Vec3::Z * if k % 7 == 0 || k % 7 == 5 { 0.0 } else { 0.07 };
            m.frustum(Paint::Hazard, lift(p, k), lift(q, k + 1), 0.075, 0.075, 5);
            if k % 7 == 2 {
                m.frustum(Paint::SteelDark, lift(p, k), lift(p, k).lerp(lift(q, k + 1), 0.15), 0.12, 0.12, 6);
            }
        }
    }
}

/// A marker buoy tethered over `at`: a sinker, a line, a banded float with a lamp on top.
pub fn buoy(m: &mut ArtMesh, at: Vec2, h: f32, body: Paint, seed: f32) {
    let g = at.extend(seabed_z(at.y));
    m.frustum(Paint::Plinth, g, g + Vec3::Z * 0.45, 0.5, 0.36, 6);
    m.frustum(Paint::SteelDark, g + Vec3::Z * 0.45, g + Vec3::Z * 0.6, 0.1, 0.1, 5);
    let lean = Vec3::new((seed * 3.1).cos(), (seed * 3.1).sin(), 0.0) * h * 0.12;
    let c = g + lean + Vec3::Z * h;
    m.frustum(Paint::Hazard, g + Vec3::Z * 0.55, c - Vec3::Z * 0.55, 0.035, 0.035, 4);
    m.frustum(body, c - Vec3::Z * 0.6, c - Vec3::Z * 0.1, 0.16, 0.48, 8);
    m.frustum(Paint::Trim, c - Vec3::Z * 0.1, c + Vec3::Z * 0.12, 0.5, 0.5, 8);
    m.frustum(body, c + Vec3::Z * 0.12, c + Vec3::Z * 0.5, 0.48, 0.2, 8);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        let o = Vec3::new(a.cos(), a.sin(), 0.0) * 0.16;
        m.frustum(Paint::SteelDark, c + o + Vec3::Z * 0.5, c + o * 0.8 + Vec3::Z * 0.92, 0.025, 0.025, 4);
    }
    m.frustum(Paint::Lamp, c + Vec3::Z * 0.62, c + Vec3::Z * 0.86, 0.11, 0.11, 6);
    m.frustum(Paint::SteelDark, c + Vec3::Z * 0.9, c + Vec3::Z * 0.96, 0.17, 0.17, 6);
}

/// The marker buoys: red and green pairs down the sub channel, orange ones on the approaches from the insertion
/// zones, yellow ones at the outposts.
pub fn buoys(m: &mut ArtMesh) {
    let put = |m: &mut ArtMesh, p: Vec2, h: f32, body: Paint| buoy(m, p, h, body, p.x + p.y);
    let (cx0, _, cx1, _) = layout::SUB_CHANNEL;
    for y in [10.0, 32.0, 54.0] {
        put(m, Vec2::new(cx0 - 2.5, y), 3.2, Paint::TailRed);
        put(m, Vec2::new(cx1 + 2.5, y), 3.2, Paint::SpawnA);
    }
    let approaches = [
        (200.0, 44.0),
        (244.0, 112.0),
        (356.0, 44.0),
        (392.0, 112.0),
        (40.0, 150.0),
        (104.0, 236.0),
        (44.0, 330.0),
        (544.0, 150.0),
        (500.0, 262.0),
        (556.0, 396.0),
        (250.0, 466.0),
        (352.0, 466.0),
        (452.0, 466.0),
        (196.0, 204.0),
        (404.0, 204.0),
        (232.0, 344.0),
    ];
    for (x, y) in approaches {
        let p = Vec2::new(x, y);
        if clear(p) {
            put(m, p, 3.4 + hash01(x, y, 380) * 1.2, Paint::CoralOrange);
        }
    }
    for (x, y) in [(134.0, 36.0), (401.0, 34.0), (476.0, 176.0), (566.0, 206.0)] {
        put(m, Vec2::new(x, y), 4.6, Paint::CraneYellow);
    }
}

/// The seabed's own pieces drawn as what they are (the art skips their plain prisms): the bommies, the vent chimneys,
/// the Pipe Road.
pub fn replaces(p: &Piece) -> bool {
    p.dist == vetf_map_lantern_reef::Dist::Seabed && matches!(p.role, Role::Coral | Role::Rock | Role::Pipe)
}

/// Everything on the seabed that stands in the site's mesh (it casts shadows).
pub fn build(m: &mut ArtMesh) {
    sand(m);
    for &(x, y, r) in &layout::BOMMIES {
        bommie(m, x, y, r);
    }
    for c in layout::VENTS {
        chimney(m, c);
    }
    pipe_road(m);
    for x in [380.0, 280.0, 240.0] {
        valve_house(m, Vec2::new(x, 137.0));
    }
    for (i, c) in layout::PENS.into_iter().enumerate() {
        pen_anchor(m, c, i);
    }
}

/// The seabed's light dressing (no shadows needed from it, drawn with the props): grass beds, bubble vents, cables.
pub fn dressing(m: &mut ArtMesh) {
    grass_beds(m);
    bubble_vents(m);
    cables(m);
    buoys(m);
}

/// Shafts of sunlight slanting down through the open water, in loose groups over the sand: two crossed see-through
/// sheets each, wider at the bed. They cast no shadow (the art draws them with the far dressing).
pub fn sunbeams(m: &mut ArtMesh) {
    let lean = Vec3::new(0.22, -0.3, 0.0);
    for g in 0..26 {
        let fg = g as f32;
        let c = Vec2::new(30.0 + hash01(fg, 1.0, 390) * 520.0, 20.0 + hash01(fg, 2.0, 391) * 400.0);
        for k in 0..3 {
            let fk = k as f32;
            let p = c + Vec2::new(hash01(fg, fk, 392) - 0.5, hash01(fk, fg, 393) - 0.5) * 16.0;
            if !open_sand(p, 6.0) {
                continue;
            }
            let top_z = 34.0;
            let (foot, top) = (p.extend(0.05), (p.extend(0.0) + lean * top_z).with_z(top_z));
            let (w0, w1) = (1.6 + hash01(fg + fk, 3.0, 394) * 1.8, 0.7);
            for a in [0.6_f32, 2.2] {
                let side = Vec3::new(a.cos(), a.sin(), 0.0);
                let q = [foot - side * w0, foot + side * w0, top + side * w1, top - side * w1];
                let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
                m.poly(SUNBEAM, &q, n);
                m.poly(SUNBEAM, &[q[3], q[2], q[1], q[0]], -n);
            }
        }
    }
}
