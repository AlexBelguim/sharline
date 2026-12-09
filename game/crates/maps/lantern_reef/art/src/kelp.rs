//! Kelp: ribbons that sway up from a holdfast, with fronds along them and lighter tips, standing in clumps of varied
//! height (they were straight green sticks).

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::prelude::*;

/// A flat face seen from both sides.
fn both(m: &mut ArtMesh, paint: Paint, pts: &[Vec3]) {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    m.poly(paint, pts, n);
    m.poly(paint, pts, -n);
}

/// One stipe `h` tall from `base`: a ribbon in an S-curve, twisting as it rises so it shows from every side, a frond
/// at each joint on alternate sides, the top and the upper fronds lighter.
pub fn stipe(m: &mut ArtMesh, base: Vec3, h: f32, seed: f32) {
    let segs = if h > 9.0 {
        6
    } else if h > 5.0 {
        5
    } else {
        4
    };
    let a = hash01(seed, 1.0, 201) * std::f32::consts::TAU;
    let (d1, d2) = (Vec3::new(a.cos(), a.sin(), 0.0), Vec3::new(-a.sin(), a.cos(), 0.0));
    let phase = hash01(seed, 2.0, 202) * 3.0;
    let amp = 0.035 + hash01(seed, 3.0, 203) * 0.04;
    let lean = 0.08 + hash01(seed, 4.0, 204) * 0.14;
    let dark = hash01(seed, 5.0, 205) < 0.35;
    let at = |t: f32| {
        base + Vec3::Z * h * t + d1 * (h * amp * ((t * 4.2 + phase).sin() - phase.sin())) + d2 * (h * lean * t * t)
    };
    let wide = |t: f32| {
        let tw = a + t * 2.2;
        Vec3::new(tw.cos(), tw.sin(), 0.0) * (0.3 - 0.2 * t) * (0.8 + h * 0.03)
    };
    for s in 0..segs {
        let (t0, t1) = (s as f32 / segs as f32, (s + 1) as f32 / segs as f32);
        let (p0, p1, w0, w1) = (at(t0), at(t1), wide(t0), wide(t1));
        let paint = if s + 1 == segs {
            Paint::KelpTip
        } else if dark {
            Paint::LeafDark
        } else {
            Paint::Kelp
        };
        if s + 1 == segs {
            both(m, paint, &[p0 - w0, p0 + w0, p1]);
        } else {
            both(m, paint, &[p0 - w0, p0 + w0, p1 + w1]);
            both(m, paint, &[p0 - w0, p1 + w1, p1 - w1]);
        }
        if s > 0 {
            // a frond at the joint: a leaf out to one side, drooping at its tip
            let side = if s % 2 == 0 { 1.0 } else { -1.0 };
            let out = w0.normalize_or_zero() * side;
            let up = (p1 - p0).normalize_or_zero();
            let l = (0.7 + h * 0.05) * (1.15 - t0 * 0.5);
            let tip = p0 + out * l + Vec3::Z * l * 0.15;
            let fp = if t0 > 0.55 {
                Paint::KelpTip
            } else if dark {
                Paint::Kelp
            } else {
                Paint::LeafLight
            };
            both(m, fp, &[p0 - up * l * 0.22, p0 + up * l * 0.28, tip]);
        }
    }
}

/// A clump of `n` stipes on one holdfast at `base`, the tallest about `h`, leaning apart.
pub fn clump(m: &mut ArtMesh, base: Vec3, h: f32, n: usize, seed: f32) {
    m.frustum(Paint::Soot, base - Vec3::Z * 0.1, base + Vec3::Z * 0.28, 0.5 + n as f32 * 0.05, 0.3, 6);
    for i in 0..n {
        let fi = i as f32;
        let a = (fi / n as f32 + hash01(seed, fi, 206) * 0.2) * std::f32::consts::TAU;
        let r = 0.15 + hash01(fi, seed, 207) * (0.3 + n as f32 * 0.07);
        let hh = h * (0.45 + 0.55 * hash01(seed + fi, 7.0, 208));
        stipe(m, base + Vec3::new(a.cos() * r, a.sin() * r, 0.15), hh, seed + fi * 1.7);
    }
}
