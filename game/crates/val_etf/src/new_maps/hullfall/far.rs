//! What lies beyond HULLFALL's bounds: the forest floor running on from the map's edge, then the pine-dark hills
//! closing the view, higher the further out (no gap between the ground's edge and them).

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use vetf_sim::maps::new_maps::hullfall::layout::AREA;
use vetf_sim::maps::new_maps::hullfall::terrain::ground;

/// The rings' distances out from the bounds (m) and their paints (the band inside each ring).
const RINGS: [f32; 4] = [0.0, 40.0, 160.0, 480.0];
const STEP: f32 = 20.0;

fn hash(i: i32, k: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// The bounds' edge walked counter-clockwise every [`STEP`] metres, corners included: each point with its outward
/// offset direction (a corner's goes out diagonally, to the expanded rectangle's corner).
fn edge() -> Vec<(Vec2, Vec2)> {
    let (x0, y0, x1, y1) = AREA;
    let corners = [Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)];
    let outs = [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];
    let sides = [Vec2::new(0.0, -1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0)];
    let mut out = Vec::new();
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        out.push((a, outs[k]));
        let n = ((b - a).length() / STEP).round() as i32;
        for i in 1..n {
            out.push((a + (b - a) * i as f32 / n as f32, sides[k]));
        }
    }
    out
}

/// The skirt's height at ring `r` for edge point `i` whose ground is `g`.
fn height(r: usize, i: i32, g: f32) -> f32 {
    match r {
        0 => g,
        1 => g * 0.6 + 3.0 + hash(i, 1) * 3.0,
        2 => 22.0 + hash(i / 2, 2) * 18.0,
        _ => 60.0 + hash(i / 4, 3) * 45.0,
    }
}

pub fn build(m: &mut ArtMesh) {
    let (x0, y0, x1, y1) = AREA;
    let pts = edge();
    // each ring's points
    let rings: Vec<Vec<Vec3>> = RINGS
        .iter()
        .enumerate()
        .map(|(r, &d)| {
            pts.iter()
                .enumerate()
                .map(|(i, &(p, out))| {
                    // the ground just inside the edge, so the skirt meets the drawn ground
                    let g = ground(p.x.clamp(x0 + 0.01, x1 - 0.01), p.y.clamp(y0 + 0.01, y1 - 0.01));
                    (p + out * d).extend(height(r, i as i32, g))
                })
                .collect()
        })
        .collect();
    let paints = [Paint::Grass, Paint::LeafDark, Paint::LeafDark];
    for r in 0..RINGS.len() - 1 {
        let (inner, outer) = (&rings[r], &rings[r + 1]);
        for i in 0..pts.len() {
            let j = (i + 1) % pts.len();
            let (a, b, c, d) = (inner[i], inner[j], outer[j], outer[i]);
            for t in [[a, b, c], [a, c, d]] {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                if n.length_squared() < 1e-8 {
                    continue;
                }
                m.poly(paints[r], &t, if n.z < 0.0 { -n } else { n });
            }
        }
    }
}
