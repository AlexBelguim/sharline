//! What lies beyond HULLFALL's bounds: the forest floor running on from the map's edge, then the pine-dark hills
//! closing the view, higher the further out (no gap between the ground's edge and them).
//!
//! The hills are one rolling surface (DIRECTION_LOG 73: no giant facets): rings round the bounds, close together
//! near the map and wider further out, their heights from a smooth field of ridges and valleys, and every point lit
//! by the surface's own lie there, so the light's bands follow the hills and no triangle shows as a facet.

use crate::ground::noise;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, to_bevy};
use bevy::math::{Vec2, Vec3};
use vetf_map_hullfall::layout::AREA;
use vetf_map_hullfall::terrain::ground;

/// The rings' distances out from the bounds (m).
const RINGS: [f32; 11] = [0.0, 12.0, 28.0, 50.0, 80.0, 120.0, 170.0, 235.0, 315.0, 410.0, 520.0];
/// The spacing of the points along the bounds (m), and the points round each corner.
const STEP: f32 = 20.0;
const CORNER: usize = 12;
/// The forest floor's green runs this far out (m, give or take), then the pines' dark.
const FLOOR_OUT: f32 = 45.0;

/// The bounds' edge walked counter-clockwise every [`STEP`] metres: each point with the way out from it. Round a
/// corner the way out turns from one side's to the next's, so a ring is the bounds grown evenly, its corners round.
fn edge((x0, y0, x1, y1): (f32, f32, f32, f32)) -> Vec<(Vec2, Vec2)> {
    let corners = [Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)];
    let sides = [Vec2::new(0.0, -1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0)];
    let mut out = Vec::new();
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        // round the corner at `a`, from the side before to this one
        let before = sides[(k + 3) % 4];
        for c in 0..=CORNER {
            let turn = std::f32::consts::FRAC_PI_2 * c as f32 / CORNER as f32;
            out.push((a, Vec2::from_angle(turn).rotate(before)));
        }
        let n = ((b - a).length() / STEP).round() as i32;
        for i in 1..n {
            out.push((a + (b - a) * i as f32 / n as f32, sides[k]));
        }
    }
    out
}

/// The hills' height at `p`, `out` metres beyond the bounds, where the map's own ground at the edge is `g`: the
/// edge's ground runs on and eases off, and the hills rise under it, in ridges with valleys between.
pub fn height(p: Vec2, out: f32, g: f32) -> f32 {
    let k = (out / 520.0).clamp(0.0, 1.0);
    let rise = 95.0 * k * k * (3.0 - 2.0 * k);
    let ridges = 0.3 + 1.1 * noise(p, 150.0, 4.2);
    // (low and broad: a knoll steep enough to shade its own back shows from the air as a dark blot)
    let knolls = 7.0 * (noise(p, 95.0, 7.7) - 0.5) * (out / 120.0).clamp(0.0, 1.0);
    let near = g * (1.0 - 0.6 * (out / 160.0).clamp(0.0, 1.0));
    near + rise * ridges + knolls
}

pub fn build(m: &mut ArtMesh) {
    round(m, AREA, &|p| ground(p.x, p.y));
}

/// The hills round a map of that area whose ground is `ground`.
pub fn round(m: &mut ArtMesh, area: (f32, f32, f32, f32), ground: &dyn Fn(Vec2) -> f32) {
    let (x0, y0, x1, y1) = area;
    let pts = edge(area);
    let n = pts.len();
    // each ring's points: the first on the drawn ground's own edge, so the hills meet it
    let rings: Vec<Vec<Vec3>> = RINGS
        .iter()
        .map(|&d| {
            pts.iter()
                .map(|&(p, out)| {
                    let g = ground(p.clamp(Vec2::new(x0 + 0.01, y0 + 0.01), Vec2::new(x1 - 0.01, y1 - 0.01)));
                    let at = p + out * d;
                    at.extend(height(at, d, g))
                })
                .collect()
        })
        .collect();
    // every point's own facing, from its neighbours round its ring and on the rings either side
    let last = RINGS.len() - 1;
    let facing = |r: usize, i: usize| -> Vec3 {
        let round = rings[r][(i + 1) % n] - rings[r][(i + n - 1) % n];
        let outward = rings[(r + 1).min(last)][i] - rings[r.saturating_sub(1)][i];
        let f = round.cross(outward).normalize_or(Vec3::Z);
        if f.z < 0.0 { -f } else { f }
    };
    for r in 0..last {
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [(r, i), (r, j), (r + 1, j), (r + 1, i)];
            let mid: Vec3 = quad.iter().map(|&(r, i)| rings[r][i]).sum::<Vec3>() / 4.0;
            let d = 0.5 * (RINGS[r] + RINGS[r + 1]);
            // the forest floor's own green near the map (under the map's trees the ground reads as that from the
            // air, not as open grass: no light band round the map), to a line that wanders; then the pines' dark
            let floor = d < FLOOR_OUT * (0.5 + noise(mid.truncate(), 70.0, 2.9));
            let paint = if floor { Paint::ForestFloor } else { Paint::LeafDark };
            let part = m.parts.entry(paint).or_default();
            for t in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let [a, b, c] = t.map(|(r, i)| rings[r][i]);
                let up = (b - a).cross(c - a);
                if up.length_squared() < 1e-8 {
                    continue;
                }
                // counter-clockwise seen from above
                let t = if up.z < 0.0 { [t[0], t[2], t[1]] } else { t };
                let base = part.positions.len() as u32;
                for (r, i) in t {
                    part.positions.push(to_bevy(rings[r][i]).to_array());
                    part.normals.push(to_bevy(facing(r, i)).to_array());
                }
                part.indices.extend([base, base + 1, base + 2]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hills are a rolling surface: no step between two rings is a wall, they close the view, and they start at
    /// the ground's own edge.
    #[test]
    fn the_hills_roll_and_close_the_view() {
        let mut m = ArtMesh::default();
        build(&mut m);
        assert!(m.triangles() > 3000 && m.triangles() < 10_000, "{}", m.triangles());
        let (lo, hi) = m.bounds().expect("hills");
        assert!(hi.z > 70.0, "the far ridges stand over the map: {hi}");
        assert!(lo.x < -400.0 && hi.x > 1400.0);
        for part in m.parts.values() {
            for n in &part.normals {
                // (Bevy's frame: y up) nothing steeper than a hillside
                assert!(n[1] > 0.5, "a face of the hills steeper than 60 degrees: {n:?}");
            }
        }
    }
}
