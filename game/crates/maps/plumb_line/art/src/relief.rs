//! The ground drawn where the height field is the ground (vetf_map_plumb_line `terrain`): the open zones' relief and
//! the Camp Wash, the Rim's talus, the Rim Road's bank and the lifts' scree ribs, on exactly the collision's samples
//! (so what is drawn is what is stood on); and the Rim itself, its rock face in beds down from the broken lip, the
//! plateau's edge over the rock strip, and the bare rock along the lip (DIRECTION_LOG 74).
//!
//! The mesh is [`super::ground`]'s: diagonals along the contour, and the colours cut along the lines where one
//! paint's weight overtakes another's ([`mix`]), with blended edges (`ArtMesh::blend_ground`): the plateau's ochre
//! with the wash's bed in the darker shade and pale sand in the low folds, where the wind leaves it; the lower
//! terrace's gravel, Spindle's asphalt where its streets run up to the Rim, and scree wherever something is heaped.

use crate::ground::{self, Bed, Grid, Mix, Opts};
use crate::harbour::mesh::ArtMesh;
use crate::harbour::{Paint, PaintDef};
use bevy::math::{Vec2, Vec3};
use vetf_map_plumb_line::layout::{LOWER_Z, SPINDLE_STREETS};
use vetf_map_plumb_line::terrain::{self, CELL, NX, NY, ORIGIN};

/// The talus and the fill banks: the Rim's fallen rock, a warm grey-brown between its beds' colours.
pub const SCREE: Paint = Paint::Own(&PaintDef { name: "skyfoot.scree", srgb: [178, 140, 106], ..PaintDef::BASE });
/// The bare rock along the Rim's lip, lying on the plateau's earth.
pub const CAPROCK: Paint =
    Paint::Own(&PaintDef { name: "skyfoot.caprock", srgb: [226, 208, 176], layer: 1, ..PaintDef::BASE });

/// The ground's paints, in [`mix`]'s order.
pub const PAINTS: [Paint; 6] =
    [super::kit::EARTH, super::kit::GRAVEL, Paint::Asphalt, Paint::OchreShade, Paint::DuneSand, SCREE];

/// Which paint's blended edge runs over which: scree over everything it is heaped on, sand over the earth and the
/// wash's bed, gravel over asphalt.
pub fn rank(p: Paint) -> i32 {
    PAINTS.iter().position(|q| *q == p).map_or(0, |k| [2, 1, 0, 3, 4, 5][k])
}

/// Each paint's weight at a sample (the heaviest is drawn; a border runs where two weights cross).
pub fn mix(x: f32, y: f32, z: f32) -> Mix {
    let mut w = [0.0; ground::MAX_PAINTS];
    // (a slow wander, so a border is no height contour's exact copy)
    let n = terrain::value_noise(x, y, 9.0, 4711);
    if terrain::is_low(x, y) {
        let heap = terrain::heaped(x, y);
        w[1] = 0.5;
        // the streets' asphalt, its edge exactly the street's (the weight crosses the gravel's on the edge)
        let street = SPINDLE_STREETS
            .iter()
            .map(|r| (x - r.x0).min(r.x1 - x).min(y - r.y0).min(r.y1 - y))
            .fold(f32::NEG_INFINITY, f32::max);
        w[2] = (0.5 + street / (2.0 * CELL)).clamp(0.0, 0.9);
        w[4] = 0.5 + (-0.6 - (z - LOWER_Z - heap) + 0.25 * n);
        // (not clamped: the weight crosses the gravel's on the heap's foot in one straight slope, so the border
        // cut between two samples is the foot's line and not a step along the grid)
        w[5] = 0.5 + (terrain::heap_over(x, y) - 0.2 + 0.2 * n) * 1.2;
    } else {
        w[0] = 0.5;
        // (nothing but the earth over the Rim's rock strip: the plateau's edge is drawn in it)
        let rim = &vetf_map_plumb_line::data::PlumbData::embedded().terrain.rim;
        // (the strip reaches 1.42 times its depth from the control line at a square corner)
        let behind = rim.depth_m * 1.45;
        let inland = terrain::smoothstep(behind + 0.5, behind + 4.5, terrain::along(&rim.control, x, y).0);
        // the wash's bed and the swells' scoured tops in the darker gravel; pale sand in the hollows, where the
        // wind leaves it, and in drifts across the wind (longer east-west)
        let pan = ((terrain::wash_depth(x, y) - 0.35) * 2.0).max((z - 1.5 + 0.3 * n) * 0.8);
        // (read askew and bent by a slower noise: read straight, a drift's outline shows the noise's own cells
        // as long boxes lying east-west)
        let (bx, by) = (8.0 * terrain::value_noise(x, y, 38.0, 77), 6.0 * terrain::value_noise(x, y, 23.0, 78));
        let (ax, ay) = (0.956 * x + 0.292 * y + bx, -0.292 * x + 0.956 * y + by);
        let drift = terrain::value_noise(ax * 0.3, ay, 11.0, 913) - 0.62;
        // (by the Rim both lose weight outright: scaled down, they would still outweigh the earth by a hair)
        w[3] = 0.5 + pan - 2.0 * (1.0 - inland);
        w[4] = 0.5 + (-1.0 - z + 0.25 * n).max(drift * 1.5) - 2.0 * (1.0 - inland);
    }
    w
}

/// The Rim's beds, from its lip down: the pale cap, then red, sand and cream beds, each set back or standing out a
/// hand's width to a forearm's (the collision's face is the lip's line; nothing drawn stands out past it).
pub(crate) fn beds() -> [Bed; 7] {
    [
        Bed { below_top: 0.0, paint: Paint::StrataCream, out_m: 0.0 },
        Bed { below_top: 1.3, paint: Paint::StrataRed, out_m: -0.35 },
        Bed { below_top: 3.4, paint: Paint::StrataSand, out_m: -0.1 },
        Bed { below_top: 6.3, paint: Paint::StrataRed, out_m: -0.3 },
        Bed { below_top: 7.9, paint: Paint::StrataCream, out_m: 0.0 },
        Bed { below_top: 9.2, paint: Paint::StrataSand, out_m: -0.25 },
        Bed { below_top: 11.8, paint: Paint::StrataRed, out_m: -0.05 },
    ]
}

/// The field's ground into `m`, and the Rim.
pub fn draw(m: &mut ArtMesh) {
    let hf = terrain::shared_field();
    let grid = Grid {
        origin: ORIGIN,
        cell: CELL,
        nx: NX,
        ny: NY,
        height: &|i, j| hf.sample(i, j),
        hole: &|i, j| hf.is_hole(i, j),
    };
    let g = ground::mesh(&grid, &PAINTS, &mix, &Opts { flip_m: 0.2, run: 16 });
    let mut ground = ArtMesh::default();
    g.draw(&mut ground);
    ground.blend_ground(&g.border, rank, crate::harbour::surface::SurfaceLook::current().blend.width_m);
    // lit by the ground's own slope, not triangle by triangle
    ground::shade(&mut ground, &grid);
    m.append(&ground);
    rim(m);
}

/// The Rim: the plateau's edge over the rock strip, the bare rock along the lip, the face in its beds.
pub fn rim(m: &mut ArtMesh) {
    let model = terrain::rim();
    let lip = &model.lip;
    for piece in &lip.pieces {
        let pts: Vec<Vec3> = piece.iter().map(|p| Vec3::new(p.x, p.y, 0.0)).collect();
        m.poly(super::kit::EARTH, &pts, Vec3::Z);
    }
    // the bare rock: a band along the lip, as wide as the rock shows through the earth there
    let n = lip.line.len();
    let width = |i: usize| 0.9 + 1.5 * (0.5 + 0.5 * terrain::value_noise(lip.s[i], 1.7, 13.0, 91));
    let inward = |i: usize| {
        let a = if i > 0 { (lip.line[i] - lip.line[i - 1]).normalize_or_zero() } else { Vec2::ZERO };
        let b = if i + 1 < n { (lip.line[i + 1] - lip.line[i]).normalize_or_zero() } else { Vec2::ZERO };
        let d = (a + b).normalize_or_zero();
        Vec2::new(-d.y, d.x)
    };
    for i in 0..n - 1 {
        let (a, b) = (lip.line[i], lip.line[i + 1]);
        let (qa, qb) = (a + inward(i) * width(i), b + inward(i + 1) * width(i + 1));
        m.poly(CAPROCK, &[a.extend(0.0), b.extend(0.0), qb.extend(0.0), qa.extend(0.0)], Vec3::Z);
    }
    // the face, down to the ground at its foot (the talus, the Rim Road, the terrace)
    let foot = |i: usize| {
        let p = lip.line[i];
        terrain::height(p.x.clamp(0.0, 999.0), p.y.clamp(0.0, 879.0))
    };
    ground::face(m, &lip.line, 0.0, &beds(), &foot, &|bed, i| bed_wander(bed, lip.s[i]));
}

/// How far a bed's top lies off its level `s` metres along the Rim: a slow dip and a quicker waver, each bed its
/// own, so the strata are no ruled lines.
pub(crate) fn bed_wander(bed: usize, s: f32) -> f32 {
    let b = bed as f32 * 7.7;
    0.7 * terrain::value_noise(s, b, 60.0, 300 + bed as u32) + 0.3 * terrain::value_noise(s, b, 14.0, 400 + bed as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every drawn vertex lies on the collision's ground, and the field is drawn where it is the ground.
    #[test]
    fn the_relief_is_drawn_on_the_collision() {
        let mut m = ArtMesh::default();
        let hf = terrain::shared_field();
        let grid = Grid {
            origin: ORIGIN,
            cell: CELL,
            nx: NX,
            ny: NY,
            height: &|i, j| hf.sample(i, j),
            hole: &|i, j| hf.is_hole(i, j),
        };
        let g = ground::mesh(&grid, &PAINTS, &mix, &Opts { flip_m: 0.2, run: 16 });
        g.draw(&mut m);
        assert!(g.triangles() > 10_000, "{}", g.triangles());
        let mut n = 0;
        for p in m.parts.values() {
            for v in p.positions.iter().step_by(3) {
                // (the mesh is in Bevy space: x east, y up, -z north)
                let (x, y, z) = (v[0], -v[2], v[1]);
                let Some(g) = hf.height_at(Vec3::new(x.clamp(0.01, 999.99), 0.0, -y.clamp(0.01, 879.99))) else {
                    continue;
                };
                // (a quad cut along the contour's diagonal leaves the collision's by at most the mesher's `flip_m`
                // at its middle; a corner lies on it)
                assert!((z - g).abs() < 0.21, "the ground drawn at ({x}, {y}) is {} off", z - g);
                n += 1;
            }
        }
        assert!(n > 1000);
    }

    /// The Rim's face stands on the collision's: every corner of the drawn face lies in the rock strip's prisms or
    /// within a hand of their faces, never out in front of them.
    #[test]
    fn the_rims_face_is_drawn_on_its_collision() {
        let mut m = ArtMesh::default();
        rim(&mut m);
        assert!(m.triangles() > 3000, "{}", m.triangles());
        let lip = &terrain::rim().lip;
        let mut n = 0;
        for (paint, p) in &m.parts {
            if *paint == super::super::kit::EARTH || *paint == CAPROCK {
                continue;
            }
            for v in &p.positions {
                let (x, y) = (v[0], -v[2]);
                let (sd, _) = lip.signed(Vec2::new(x, y), 30.0).expect("by the lip");
                assert!(sd > -0.02 && sd < 0.6, "a corner of the face at ({x}, {y}) lies {sd} m behind the lip");
                n += 1;
            }
        }
        assert!(n > 3000);
    }
}
