//! The open desert's ground paint: long pale drifts and gravel pans across the open plateau, so the ground is not
//! one flat ochre.
//!
//! Art only. The paint lies flat on the ochre ground slabs (a few millimetres up, each kind at its own height so no two
//! share a plane). The story layout (design/maps/tether_base/STORY_LAYOUT.md 11) took out the fill's desert pieces
//! and, with them, the stones, tracks and wires drawn round them; the relief's own ground is drawn by [`super::relief`].

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;

/// The open desert (`gen_fill.py` `DESERT`): x0, y0, x1, y1.
const DESERT: [(f32, f32, f32, f32); 6] = [
    (20.0, 420.0, 265.0, 680.0),
    (180.0, 730.0, 720.0, 835.0),
    (860.0, 30.0, 995.0, 230.0),
    (880.0, 230.0, 995.0, 760.0),
    (560.0, 20.0, 860.0, 140.0),
    (640.0, 300.0, 690.0, 440.0),
];

/// Each kind of paint on the ground at its own height (m above the ground), so none share a plane.
const DRIFT_Z: f32 = 0.003;
const PAN_Z: f32 = 0.006;

/// A desert rock's (or the wash's) paint for what the catalog rock draws grey: the Rim's strata, by its spot.
pub fn rock_paint(id: &str, x: f32, y: f32) -> Option<Paint> {
    if !id.starts_with("pl_desert_") {
        return None;
    }
    let k = hash01(x, y, 61);
    Some(if k < 0.4 {
        Paint::OchreShade
    } else if k < 0.75 {
        Paint::StrataRed
    } else {
        Paint::StrataSand
    })
}

/// `w`'s parts of `from` repainted `to`.
pub fn repaint(w: &mut ArtMesh, from: Paint, to: Paint) {
    if from == to {
        return;
    }
    if let Some(part) = w.parts.remove(&from) {
        let mut other = ArtMesh::default();
        other.parts.insert(to, part);
        w.append(&other);
    }
}

/// A blob of paint on the ground: a jittered ellipse (`rx` by `ry`, turned `rot` rad) round (x, y), fanned from its
/// middle, `lift` over the ground; only where all of it lies on the ochre earth.
#[allow(clippy::too_many_arguments)]
fn blob(
    m: &mut ArtMesh,
    paint: Paint,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    rot: f32,
    lift: f32,
    earth: &dyn Fn(f32, f32) -> bool,
) {
    let n = 12;
    let (c, s) = (rot.cos(), rot.sin());
    let pts: Vec<Vec3> = (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = 0.78 + 0.34 * hash01(x + i as f32, y, 67);
            let (u, v) = (rx * k * t.cos(), ry * k * t.sin());
            Vec3::new(x + u * c - v * s, y + u * s + v * c, lift)
        })
        .collect();
    if !earth(x, y) || pts.iter().any(|p| !earth(p.x, p.y)) {
        return;
    }
    let mid = Vec3::new(x, y, lift);
    for i in 0..n {
        m.poly(paint, &[mid, pts[i], pts[(i + 1) % n]], Vec3::Z);
    }
}

/// The drifts and pans; `earth(x, y)`: whether the ground there is the plateau's bare ochre slab.
pub fn dress(m: &mut ArtMesh, earth: &dyn Fn(f32, f32) -> bool) {
    // a few per hectare
    for (i, &(x0, y0, x1, y1)) in DESERT.iter().enumerate() {
        let area = (x1 - x0) * (y1 - y0);
        let n = (area / 2600.0) as usize;
        for k in 0..n {
            let (h1, h2, h3) =
                (hash01(i as f32, k as f32, 81), hash01(k as f32, i as f32, 83), hash01(i as f32 + k as f32, 1.0, 87));
            let (x, y) = (x0 + (x1 - x0) * h1, y0 + (y1 - y0) * h2);
            if k % 3 == 2 {
                blob(m, Paint::OchreShade, x, y, 7.0 + 9.0 * h3, 5.0 + 7.0 * h1, h2 * 3.0, PAN_Z, earth);
            } else {
                // long and thin across the wind (east-west), a little askew
                blob(m, Paint::DuneSand, x, y, 18.0 + 24.0 * h3, 4.0 + 7.0 * h1, (h2 - 0.5) * 0.35, DRIFT_Z, earth);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desert_paint_lies_on_the_earth() {
        let mut m = ArtMesh::default();
        dress(&mut m, &|_, _| true);
        assert!(m.triangles() > 500, "{}", m.triangles());
        assert!(m.fighting_faces(20).is_empty(), "{:#?}", m.fighting_faces(20));
        // nothing where the ground is not bare earth
        let mut none = ArtMesh::default();
        dress(&mut none, &|_, _| false);
        assert_eq!(none.triangles(), 0);
    }
}
