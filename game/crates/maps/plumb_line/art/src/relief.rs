//! The ground's relief drawn (vetf_map_plumb_line `terrain`): the height field's quads, where the field is the
//! ground (the open zones, the Camp Wash), on exactly the collision's samples, so what is drawn is what is stood on.
//!
//! The plateau's ochre, the lower terrace's gravel; the wash's bed in the darker shade, and pale sand in the open
//! zones' low folds, where the wind leaves it. Runs of level quads in a row are drawn as one.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_map_plumb_line::terrain::{self, CELL, NX, NY, ORIGIN};

/// What paints the quad whose south-west sample is (i, j), with its four heights.
fn paint(x: f32, y: f32, h: [f32; 4]) -> Paint {
    let (cx, cy) = (x + CELL / 2.0, y + CELL / 2.0);
    let base = terrain::region_z(cx, cy).unwrap_or(0.0);
    if base < -1.0 {
        return Paint::Plinth;
    }
    if terrain::wash_depth(cx, cy) > 0.35 {
        return Paint::OchreShade;
    }
    let mean = h.iter().sum::<f32>() / 4.0;
    if mean < base - 0.7 { Paint::DuneSand } else { super::kit::EARTH }
}

/// The field's quads into `m`.
pub fn draw(m: &mut ArtMesh) {
    let hf = terrain::shared_field();
    let at = |i: usize, j: usize| {
        let (x, y) = (ORIGIN[0] + i as f32 * CELL, ORIGIN[1] + j as f32 * CELL);
        Vec3::new(x, y, terrain::height(x, y))
    };
    for j in 0..NY - 1 {
        let mut i = 0;
        while i < NX - 1 {
            if hf.is_hole(i, j) {
                i += 1;
                continue;
            }
            let c = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let p = paint(c[0].x, c[0].y, [c[0].z, c[1].z, c[2].z, c[3].z]);
            let level = c.iter().all(|v| (v.z - c[0].z).abs() < 1e-4);
            if level {
                // the run of level quads at this height with this paint
                let mut k = i + 1;
                while k < NX - 1 && !hf.is_hole(k, j) {
                    let d = [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)];
                    if d.iter().any(|v| (v.z - c[0].z).abs() >= 1e-4)
                        || paint(d[0].x, d[0].y, [d[0].z, d[1].z, d[2].z, d[3].z]) != p
                    {
                        break;
                    }
                    k += 1;
                }
                let (e1, e2) = (at(k, j), at(k, j + 1));
                m.poly(p, &[c[0], e1, e2, c[3]], Vec3::Z);
                i = k;
                continue;
            }
            for tri in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                m.poly(p, &tri, if n.z < 0.0 { -n } else { n });
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every drawn vertex lies on the collision's ground, and the field is drawn where it is the ground.
    #[test]
    fn the_relief_is_drawn_on_the_collision() {
        let mut m = ArtMesh::default();
        draw(&mut m);
        assert!(m.triangles() > 10_000, "{}", m.triangles());
        let hf = terrain::shared_field();
        let mut n = 0;
        for p in m.parts.values() {
            for v in p.positions.iter().step_by(3) {
                // (the mesh is in Bevy space: x east, y up, -z north)
                let (x, y, z) = (v[0], -v[2], v[1]);
                let g = hf.height_at(Vec3::new(x.clamp(0.01, 999.99), 0.0, -y.clamp(0.01, 879.99)));
                let g = g.unwrap_or_else(|| terrain::height(x, y));
                assert!((z - g).abs() < 0.05, "the ground drawn at ({x}, {y}) is {} off", z - g);
                n += 1;
            }
        }
        assert!(n > 1000);
    }
}
