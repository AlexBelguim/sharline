//! Beyond RIMEWELL's bounds (MAP.md 14-15): the ground carries on (the shelf east and west, the frozen sea north, the
//! ridge's back rising south into a ring of mountains), and icebergs stand frozen in the sea ice. Cheap and far: no
//! shadows, few triangles.
//!
//! The ground's skirt starts on the drawn ground's own edge samples (so no crack opens between them) and steps out
//! in rings, coarser the further out.

use super::{Tone, paint_for};
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use vetf_sim::maps::new_maps::rimewell::ground as g;

/// How far out each ring of the skirt lies from the drawn ground's edge (m).
const RINGS: [f32; 4] = [0.0, 30.0, 200.0, 1400.0];

/// The ground beyond the bounds: the designed height, the ridge's back climbing south.
fn far_height(x: f32, y: f32) -> f32 {
    let south = (g::ORIGIN[1] - y).max(0.0);
    if south <= 0.0 {
        return g::height(x, y);
    }
    // the ridge's back: the saddle's notch closes up within 25 m (the col's far side), then the ground climbs toward the mountains
    let edge = g::height(x, g::ORIGIN[1]);
    let crest = 44.0f32.max(edge);
    edge + (crest - edge) * g::smoothstep(0.0, 25.0, south) + south * 0.18
}

fn tone(x: f32, y: f32, slope_deg: f32) -> Tone {
    if y > g::cliff_y(x) + 3.0 {
        Tone::SeaIce
    } else if slope_deg > 50.0 && (y - g::cliff_y(x)).abs() < 25.0 {
        Tone::IceFace
    } else if slope_deg > 28.0 {
        Tone::Rock
    } else {
        Tone::Snow
    }
}

/// The drawn ground's edge, counter-clockwise from the south-west corner, every sample (2 m), with its outward
/// direction (corners point out diagonally).
fn edge() -> Vec<(Vec3, (f32, f32))> {
    let (x0, y0) = (g::ORIGIN[0], g::ORIGIN[1]);
    let (x1, y1) = (x0 + (g::NX - 1) as f32 * g::CELL, y0 + (g::NY - 1) as f32 * g::CELL);
    let mut v = Vec::new();
    let mut push = |x: f32, y: f32| {
        let ox = if x <= x0 + 1e-3 {
            -1.0
        } else if x >= x1 - 1e-3 {
            1.0
        } else {
            0.0
        };
        let oy = if y <= y0 + 1e-3 {
            -1.0
        } else if y >= y1 - 1e-3 {
            1.0
        } else {
            0.0
        };
        v.push((Vec3::new(x, y, g::height(x, y)), (ox, oy)));
    };
    for i in 0..g::NX - 1 {
        push(x0 + i as f32 * g::CELL, y0);
    }
    for j in 0..g::NY - 1 {
        push(x1, y0 + j as f32 * g::CELL);
    }
    for i in (1..g::NX).rev() {
        push(x0 + i as f32 * g::CELL, y1);
    }
    for j in (1..g::NY).rev() {
        push(x0, y0 + j as f32 * g::CELL);
    }
    v
}

fn tri(m: &mut ArtMesh, a: Vec3, b: Vec3, c: Vec3) {
    let n = (b - a).cross(c - a);
    if n.length_squared() < 1e-8 {
        return;
    }
    let n = if n.z < 0.0 { -n } else { n };
    let mid = (a + b + c) / 3.0;
    let slope = (n.truncate().length() / n.z.max(1e-4)).atan().to_degrees();
    m.poly(paint_for(tone(mid.x, mid.y, slope)), &[a, b, c], n);
}

/// The skirt round the drawn ground. Its inner ring tucks a little under the ground's edge (inward and lower), so
/// no crack can open between them and no face of one lies in the other's plane.
fn skirt(m: &mut ArtMesh) {
    let e = edge();
    let n = e.len();
    let ring = |k: usize, (p, o): (Vec3, (f32, f32))| -> Vec3 {
        if k == 0 {
            return Vec3::new(p.x - o.0 * 0.6, p.y - o.1 * 0.6, p.z - 0.08);
        }
        let (x, y) = (p.x + o.0 * RINGS[k], p.y + o.1 * RINGS[k]);
        Vec3::new(x, y, far_height(x, y))
    };
    for k in 0..RINGS.len() - 1 {
        for s in 0..n {
            let (a, b) = (e[s], e[(s + 1) % n]);
            let (p0, p1, q0, q1) = (ring(k, a), ring(k, b), ring(k + 1, a), ring(k + 1, b));
            tri(m, p0, p1, q1);
            tri(m, p0, q1, q0);
        }
    }
}

/// The mountains south, beyond the ridge's back: rock with snow on their tops.
fn mountains(m: &mut ArtMesh) {
    let mut x = -900.0;
    let mut i = 0u32;
    while x < 1900.0 {
        let y = -520.0 - 260.0 * hash01(x, 1.0, i);
        let r = 160.0 + 140.0 * hash01(x, 2.0, i);
        let h = 160.0 + 220.0 * hash01(x, 3.0, i);
        let base = far_height(x, y) - 10.0;
        let snow_at = 0.55 + 0.15 * hash01(x, 4.0, i);
        let c0 = Vec3::new(x, y, base);
        let c1 = Vec3::new(x, y, base + h * snow_at);
        m.frustum(paint_for(Tone::Rock), c0, c1, r, r * (1.0 - snow_at), 7);
        m.frustum(paint_for(Tone::SnowCrest), c1, Vec3::new(x, y, base + h), r * (1.0 - snow_at), 0.0, 7);
        x += 150.0 + 90.0 * hash01(x, 5.0, i);
        i += 1;
    }
}

/// Icebergs frozen into the sea ice north of the bounds.
fn icebergs(m: &mut ArtMesh) {
    for i in 0..18u32 {
        let x = -500.0 + 2000.0 * hash01(i as f32, 7.0, 11);
        let y = 900.0 + 900.0 * hash01(i as f32, 8.0, 12);
        let w = 20.0 + 40.0 * hash01(i as f32, 9.0, 13);
        let d = 15.0 + 30.0 * hash01(i as f32, 10.0, 14);
        let h = 10.0 + 28.0 * hash01(i as f32, 11.0, 15);
        let (a, b) = (Vec3::new(x - w / 2.0, y - d / 2.0, -1.0), Vec3::new(x + w / 2.0, y + d / 2.0, h));
        let k = 0.25 * w.min(d);
        let c = crate::harbour::mesh::box_corners(a, b);
        let t = |p: Vec3, sx: f32, sy: f32| Vec3::new(p.x + sx * k, p.y + sy * k * 0.7, p.z);
        m.hexa(
            paint_for(Tone::IceFace),
            [c[0], c[1], c[2], c[3], t(c[4], 1.0, 1.0), t(c[5], -0.4, 1.0), t(c[6], -1.0, -1.0), t(c[7], 0.6, -1.0)],
        );
    }
}

pub fn build(m: &mut ArtMesh) {
    skirt(m);
    mountains(m);
    icebergs(m);
}
