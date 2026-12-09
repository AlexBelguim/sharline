//! The open desert's ground paint: long pale drifts and gravel pans across the open plateau, so the ground is not
//! one flat ochre.
//!
//! Art only. The paint lies flat on the ochre ground slabs (a few millimetres up, each kind at its own height so no two
//! share a plane). The story layout (design/maps/tether_base/STORY_LAYOUT.md 11) took out the fill's desert pieces
//! and, with them, the stones, tracks and wires drawn round them; the relief's own ground is drawn by [`super::relief`].

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use crate::kit::EARTH;
use bevy::math::Vec3;
use vetf_map_plumb_line::terrain::value_noise;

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

/// How many corners a patch's outline has.
const OUTLINE: usize = 36;

/// A patch of paint on the ground: an ellipse (`rx` by `ry`, turned `rot` rad) round (x, y) whose outline wanders
/// in and out (broad lobes and a finer wobble, so no two patches match and none is a regular polygon), fanned from
/// its middle, `lift` over the ground; only where all of it lies on the ochre earth. Its edge is blended into the
/// earth (`ArtMesh::blend_ground`): `ground` takes its triangles and a ring of earth round it, which the blend's
/// skirt lies on (the ring is not drawn: the slab under it is the same earth).
#[allow(clippy::too_many_arguments)]
fn patch(
    m: &mut ArtMesh,
    ground: &mut Vec<(Paint, [Vec3; 3])>,
    paint: Paint,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    rot: f32,
    lift: f32,
    ring_m: f32,
    earth: &dyn Fn(f32, f32) -> bool,
) {
    let (c, s) = (rot.cos(), rot.sin());
    // (noise read round a circle closes on itself)
    let wobble = |t: f32, r: f32, wl: f32, seed: u32| value_noise(x + r * t.cos(), y + r * t.sin(), wl, seed);
    let at = |i: usize, grow: f32| {
        let t = i as f32 / OUTLINE as f32 * std::f32::consts::TAU;
        let k = 0.8 + 0.3 * wobble(t, 3.0, 2.6, 67) + 0.12 * wobble(t, 3.0, 0.9, 71);
        let (u, v) = ((rx * k + grow) * t.cos(), (ry * k + grow) * t.sin());
        Vec3::new(x + u * c - v * s, y + u * s + v * c, lift)
    };
    let pts: Vec<Vec3> = (0..OUTLINE).map(|i| at(i, 0.0)).collect();
    let ring: Vec<Vec3> = (0..OUTLINE).map(|i| at(i, ring_m)).collect();
    if !earth(x, y) || ring.iter().any(|p| !earth(p.x, p.y)) {
        return;
    }
    let mid = Vec3::new(x, y, lift);
    for i in 0..OUTLINE {
        let j = (i + 1) % OUTLINE;
        m.poly(paint, &[mid, pts[i], pts[j]], Vec3::Z);
        ground.push((paint, [mid, pts[i], pts[j]]));
        ground.push((EARTH, [pts[i], ring[i], ring[j]]));
        ground.push((EARTH, [pts[i], ring[j], pts[j]]));
    }
}

/// The drifts and pans; `earth(x, y)`: whether the ground there is the plateau's bare ochre slab.
pub fn dress(m: &mut ArtMesh, earth: &dyn Fn(f32, f32) -> bool) {
    let width = crate::harbour::surface::SurfaceLook::current().blend.width_m;
    // a few per hectare
    for (i, &(x0, y0, x1, y1)) in DESERT.iter().enumerate() {
        let area = (x1 - x0) * (y1 - y0);
        let n = (area / 2600.0) as usize;
        for k in 0..n {
            let (h1, h2, h3) =
                (hash01(i as f32, k as f32, 81), hash01(k as f32, i as f32, 83), hash01(i as f32 + k as f32, 1.0, 87));
            let (x, y) = (x0 + (x1 - x0) * h1, y0 + (y1 - y0) * h2);
            // (each patch is blended alone: two that overlap lie at their own heights and share no corner)
            let mut ground = vec![];
            let ring = width + 0.4;
            if k % 3 == 2 {
                let (rx, ry) = (7.0 + 9.0 * h3, 5.0 + 7.0 * h1);
                patch(m, &mut ground, Paint::OchreShade, x, y, rx, ry, h2 * 3.0, PAN_Z, ring, earth);
            } else {
                // long and thin across the wind (east-west), a little askew
                let (rx, ry) = (18.0 + 24.0 * h3, 4.0 + 7.0 * h1);
                patch(m, &mut ground, Paint::DuneSand, x, y, rx, ry, (h2 - 0.5) * 0.35, DRIFT_Z, ring, earth);
            }
            m.blend_ground(&ground, |p| i32::from(p != EARTH), width);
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
        // (the blended edges lie in their ground's plane by design: they are left out)
        for part in m.parts.values_mut() {
            *part = std::mem::take(part).split_skirts().0;
        }
        assert!(m.fighting_faces(20).is_empty(), "{:#?}", m.fighting_faces(20));
        // no patch is a regular polygon: its corners stand at many distances from its middle
        let mut one = ArtMesh::default();
        let mut ground = vec![];
        patch(&mut one, &mut ground, Paint::DuneSand, 100.0, 100.0, 10.0, 10.0, 0.0, DRIFT_Z, 1.2, &|_, _| true);
        let r: Vec<f32> = ground
            .iter()
            .filter(|(p, _)| *p == Paint::DuneSand)
            .map(|(_, t)| (t[1].truncate() - bevy::math::Vec2::splat(100.0)).length())
            .collect();
        let (lo, hi) = r.iter().fold((f32::MAX, f32::MIN), |a, &v| (a.0.min(v), a.1.max(v)));
        assert!(r.len() == OUTLINE && hi - lo > 2.0 && lo > 4.0, "{lo}..{hi}");
        // nothing where the ground is not bare earth
        let mut none = ArtMesh::default();
        dress(&mut none, &|_, _| false);
        assert_eq!(none.triangles(), 0);
    }
}
