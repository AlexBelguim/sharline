//! What lies beyond SKYFOOT's bounds (never walked, no collision, no shadows): the ochre plateau running on to the
//! horizon, the Rim's escarpment and the lower terrace carrying on south and west with more of Spindle on it, the
//! reservoir stretching north, flat-topped savanna trees, and banded mesas on the skyline.

use super::kit::EARTH;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use vetf_map_plumb_line::layout::{LOWER_Z, SITE_BOUNDS, WATER_Z};

/// How far the far ground runs out from the site: past the sky dome (2400 m round the camera) from anywhere on it,
/// so the ground never ends inside the view.
const OUT: f32 = 4000.0;

fn ground(m: &mut ArtMesh, paint: Paint, x0: f32, y0: f32, x1: f32, y1: f32, z: f32) {
    m.poly(paint, &[Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)], Vec3::Z);
}

/// Whether (x, y) beyond the site is on the lower terrace (south of the Rim's line and west of its corner).
fn lower(x: f32, y: f32) -> bool {
    (x < 0.0 && y < 400.0) || (y < 0.0 && x < 540.0)
}

/// Whether (x, y) is on the far reservoir.
fn water(x: f32, y: f32) -> bool {
    (380.0..1600.0).contains(&x) && (838.0..1300.0).contains(&y)
}

pub fn build(m: &mut ArtMesh) {
    let (x0, y0, x1, y1) = SITE_BOUNDS;
    // the plateau
    ground(m, EARTH, -OUT, y1, 380.0, y1 + OUT, 0.0);
    ground(m, EARTH, 380.0, 1300.0, 1600.0, y1 + OUT, 0.0);
    ground(m, EARTH, 1600.0, 836.0, x1 + OUT, y1 + OUT, 0.0);
    ground(m, EARTH, x1, 0.0, 1600.0, 836.0, 0.0);
    ground(m, EARTH, 1600.0, 0.0, x1 + OUT, 836.0, 0.0);
    ground(m, EARTH, 540.0, y0 - OUT, x1 + OUT, 0.0, 0.0);
    ground(m, EARTH, -OUT, 400.0, x0, y1, 0.0);
    // the reservoir carries on north and east, a concrete bank on its south shore past the site
    ground(m, Paint::Water, 380.0, y1, 1600.0, 1300.0, WATER_Z);
    ground(m, Paint::Water, x1, 838.0, 1600.0, y1, WATER_Z);
    m.cuboid(Paint::Concrete, Vec3::new(x1, 836.0, WATER_Z - 3.5), Vec3::new(1600.0, 838.0, -0.2));
    m.cuboid(Paint::QuayCap, Vec3::new(x1, 836.0, -0.2), Vec3::new(1600.0, 838.0, 0.0));
    m.cuboid(Paint::Rock, Vec3::new(1600.0, 838.0, WATER_Z - 3.5), Vec3::new(1602.0, 1300.0, 0.0));
    // the lower terrace and the escarpment carrying on south and west
    ground(m, Paint::Plinth, -OUT, y0 - OUT, 540.0, 0.0, LOWER_Z);
    ground(m, Paint::Plinth, -OUT, 0.0, x0, 400.0, LOWER_Z);
    for (a, b) in [
        (Vec3::new(-OUT, 400.0, LOWER_Z - 2.0), Vec3::new(x0, 402.0, 0.0)),
        (Vec3::new(540.0, y0 - OUT, LOWER_Z - 2.0), Vec3::new(542.0, y0, 0.0)),
    ] {
        m.cuboid(Paint::Rock, a, Vec3::new(b.x, b.y, b.z - 0.4));
        m.cuboid(Paint::Sand, Vec3::new(a.x, a.y, b.z - 0.4), b);
        let along_x = b.x - a.x > b.y - a.y;
        for (paint, k) in [(Paint::RoofTerracotta, 0.15), (Paint::Wood, 0.45), (Paint::HouseCream, 0.72)] {
            let z = a.z + (b.z - a.z) * k;
            if along_x {
                m.cuboid(paint, Vec3::new(a.x, a.y - 0.04, z), Vec3::new(b.x, a.y, z + 0.9));
            } else {
                m.cuboid(paint, Vec3::new(b.x, a.y, z), Vec3::new(b.x + 0.04, b.y, z + 0.9));
            }
        }
    }
    // more of Spindle, beyond the site's south-west corner
    // (in the town's own soft colours, as on the site)
    let colours = super::town::SPINDLE;
    for i in 0..6 {
        for j in 0..12 {
            let (x, y) = (-170.0 + 28.0 * i as f32, -200.0 + 28.0 * j as f32);
            if x + 18.0 > 0.0 && y + 14.0 > 0.0 {
                continue;
            }
            let h = [7.0, 10.5, 12.5, 7.0][((i * 3 + j * 5) % 4) as usize];
            let paint = colours[(i + j) % 4];
            m.cuboid(paint, Vec3::new(x, y, LOWER_Z), Vec3::new(x + 18.0, y + 14.0, LOWER_Z + h - 0.4));
            m.cuboid(Paint::Roof, Vec3::new(x, y, LOWER_Z + h - 0.4), Vec3::new(x + 18.0, y + 14.0, LOWER_Z + h));
            let mut z = LOWER_Z + 1.2;
            while z + 1.4 < LOWER_Z + h - 0.6 {
                m.cuboid(Paint::Glass, Vec3::new(x + 1.0, y - 0.03, z), Vec3::new(x + 17.0, y, z + 1.2));
                m.cuboid(Paint::Glass, Vec3::new(x + 18.0, y + 1.0, z), Vec3::new(x + 18.03, y + 13.0, z + 1.2));
                z += 3.5;
            }
        }
    }
    // savanna trees: flat crowns on thin trunks, scattered round the site
    let mut n = 0;
    let mut k = 0u32;
    while n < 220 && k < 4000 {
        k += 1;
        let x = -700.0 + hash01(k as f32, 1.0, 31) * 2400.0;
        let y = -700.0 + hash01(k as f32, 2.0, 37) * 2300.0;
        let inside = x > x0 - 15.0 && x < x1 + 15.0 && y > y0 - 15.0 && y < y1 + 15.0;
        let on_mesa = MESAS.iter().any(|&(mx, my, r, _, n)| (x - mx).hypot(y - my) < mesa_reach(r, n) + 10.0);
        if inside || on_mesa || water(x, y) || (x > 375.0 && x < 1605.0 && y > 830.0 && y < 1305.0) {
            continue;
        }
        let z = if lower(x, y) { LOWER_Z } else { 0.0 };
        // keep off the escarpment's faces
        if (y > 395.0 && y < 407.0 && x < 0.0) || (x > 535.0 && x < 547.0 && y < 0.0) {
            continue;
        }
        let s = 0.7 + hash01(x, y, 41) * 0.8;
        let trunk = 3.5 * s;
        m.bar(Paint::Trunk, Vec3::new(x, y, z - 0.05), Vec3::new(x, y, z + trunk + 0.3), 0.35 * s);
        let crown = if hash01(x, y, 43) < 0.5 { Paint::Olive } else { Paint::LeafDark };
        m.frustum(crown, Vec3::new(x, y, z + trunk), Vec3::new(x, y, z + trunk + 1.4 * s), 3.2 * s, 4.2 * s, 7);
        n += 1;
    }
}

/// The mesas and buttes on the skyline, drawn without fog in the haze's own paints (see [`skyline`]).
/// (centre x, y, radius, height, sides): near enough that from anywhere on the site they stand whole inside the sky
/// dome (2,400 m round the camera: `the_mesas_stand_inside_the_dome`), clear of the far reservoir.
pub const MESAS: [(f32, f32, f32, f32, u32); 12] = [
    (-850.0, 250.0, 210.0, 95.0, 11),
    (-700.0, 1000.0, 220.0, 125.0, 12),
    (-260.0, 1520.0, 120.0, 150.0, 8),
    (300.0, 1720.0, 200.0, 110.0, 11),
    (1250.0, 1500.0, 100.0, 120.0, 8),
    (1900.0, 600.0, 220.0, 135.0, 12),
    (1820.0, 180.0, 110.0, 160.0, 8),
    (1600.0, -380.0, 190.0, 100.0, 11),
    (900.0, -900.0, 220.0, 120.0, 11),
    (300.0, -1000.0, 100.0, 140.0, 8),
    (-420.0, -560.0, 180.0, 90.0, 11),
    (-900.0, -100.0, 90.0, 130.0, 8),
];

/// How far a mesa's foot reaches from its centre at most (the talus's spread and the rings' jitter).
pub fn mesa_reach(r: f32, sides: u32) -> f32 {
    r * if sides <= 8 { 1.5 } else { 1.35 } * 1.18
}

/// A ring of `n` points round (x, y) at radius `r` (jittered per mesa, the same jitter on every ring so the cliffs
/// stand straight), at height `z`.
fn ring(x: f32, y: f32, r: f32, n: u32, z: f32, seed: f32) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = 0.78 + 0.4 * hash01(seed, i as f32, 53);
            Vec3::new(x + r * k * t.cos(), y + r * k * t.sin(), z)
        })
        .collect()
}

/// The sides between two rings of the same count (bottom, top), each facing out.
fn loft(m: &mut ArtMesh, paint: Paint, lo: &[Vec3], hi: &[Vec3], c: Vec3) {
    for i in 0..lo.len() {
        let j = (i + 1) % lo.len();
        let mid = (lo[i] + lo[j] + hi[i] + hi[j]) * 0.25;
        let e = lo[j] - lo[i];
        let up = hi[i] - lo[i];
        let mut n = e.cross(up).normalize_or_zero();
        if n.dot(mid - Vec3::new(c.x, c.y, mid.z)) < 0.0 {
            n = -n;
        }
        m.poly(paint, &[lo[i], lo[j], hi[j], hi[i]], n);
    }
}

/// The skyline: each mesa a talus skirt, three cliff bands of the strata (red, sand, cream, as on the Rim) and a
/// flat cap, in the haze-tinted paints; buttes (the narrow ones) the same, steeper. Fogless (`mod.rs`): drawn in fog
/// they sat past the fog's end and came out as flat fog-coloured ghosts; here their colours are the haze's.
pub fn skyline(m: &mut ArtMesh) {
    for (x, y, r, h, n) in MESAS {
        let base = if lower(x, y) { LOWER_Z } else { 0.0 };
        let seed = x * 0.37 + y * 0.11;
        let c = Vec3::new(x, y, base);
        let butte = n <= 8;
        let talus = if butte { 0.25 } else { 0.32 };
        let levels = [
            (0.0, if butte { 1.5 } else { 1.35 }, Paint::HazeSand),
            (talus, 1.0, Paint::HazeRed),
            (talus + (1.0 - talus) * 0.38, 0.985, Paint::HazeSand),
            (talus + (1.0 - talus) * 0.58, 0.97, Paint::HazeRed),
            (talus + (1.0 - talus) * 0.86, 0.96, Paint::HazeCream),
            (1.0, 0.95, Paint::HazeCream),
        ];
        let rings: Vec<Vec<Vec3>> = levels.iter().map(|&(k, s, _)| ring(x, y, r * s, n, base + h * k, seed)).collect();
        for i in 0..levels.len() - 1 {
            loft(m, levels[i].2, &rings[i], &rings[i + 1], c);
        }
        // the cap, fanned from its middle (the jittered ring is not convex)
        let top = rings.last().unwrap();
        let mid = Vec3::new(x, y, top[0].z);
        for i in 0..top.len() {
            m.poly(Paint::HazeSand, &[mid, top[i], top[(i + 1) % top.len()]], Vec3::Z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From every corner of the site each mesa stands whole inside the sky dome, off the far reservoir, and far enough
    /// out to read as the skyline.
    #[test]
    fn the_mesas_stand_inside_the_dome() {
        let (x0, y0, x1, y1) = SITE_BOUNDS;
        for (x, y, r, _, n) in MESAS {
            let reach = mesa_reach(r, n);
            for (cx, cy) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                let d = (x - cx).hypot(y - cy);
                assert!(d + reach < crate::harbour::sky::RADIUS - 40.0, "mesa at ({x}, {y}) from ({cx}, {cy})");
                assert!(d - reach > 300.0, "mesa at ({x}, {y}) too near ({cx}, {cy})");
            }
            let (wx, wy) = (x.clamp(380.0, 1600.0), y.clamp(838.0, 1300.0));
            assert!((x - wx).hypot(y - wy) > reach, "mesa at ({x}, {y}) stands in the reservoir");
        }
    }
}
