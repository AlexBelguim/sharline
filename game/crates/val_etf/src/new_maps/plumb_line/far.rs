//! What lies beyond SKYFOOT's bounds (never walked, no collision, no shadows): the ochre plateau running on to the
//! horizon, the Rim's escarpment and the lower terrace carrying on south and west with more of Spindle on it, the
//! reservoir stretching north, flat-topped savanna trees, and banded mesas on the skyline.

use super::kit::EARTH;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use vetf_sim::maps::new_maps::plumb_line::layout::{LOWER_Z, SITE_BOUNDS, WATER_Z};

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
    let colours = [Paint::SignCoral, Paint::Shoal, Paint::Sand, Paint::StsBlue];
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
        if inside || water(x, y) || (x > 375.0 && x < 1605.0 && y > 830.0 && y < 1305.0) {
            continue;
        }
        let z = if lower(x, y) { LOWER_Z } else { 0.0 };
        // keep off the escarpment's faces
        if (y > 395.0 && y < 407.0 && x < 0.0) || (x > 535.0 && x < 547.0 && y < 0.0) {
            continue;
        }
        let s = 0.7 + hash01(x, y, 41) * 0.8;
        let trunk = 3.5 * s;
        m.bar(Paint::Trunk, Vec3::new(x, y, z), Vec3::new(x, y, z + trunk + 0.3), 0.35 * s);
        let crown = if hash01(x, y, 43) < 0.5 { Paint::Olive } else { Paint::LeafDark };
        m.frustum(crown, Vec3::new(x, y, z + trunk), Vec3::new(x, y, z + trunk + 1.4 * s), 3.2 * s, 4.2 * s, 7);
        n += 1;
    }
    // the mesas on the skyline: banded flat-topped rocks
    for (x, y, r, h) in [
        (-900.0, 300.0, 220.0, 90.0),
        (-1200.0, 1150.0, 260.0, 130.0),
        (350.0, 1950.0, 200.0, 110.0),
        (1450.0, 1750.0, 240.0, 80.0),
        (2050.0, 650.0, 260.0, 140.0),
        (1900.0, -450.0, 200.0, 100.0),
        (700.0, -1150.0, 230.0, 120.0),
        (-650.0, -950.0, 210.0, 90.0),
    ] {
        let base = if lower(x, y) { LOWER_Z } else { 0.0 };
        let mut z = base;
        let bands = [Paint::RoofTerracotta, Paint::Wood, Paint::HouseCream, Paint::RoofTerracotta, Paint::Sand];
        for (i, paint) in bands.into_iter().enumerate() {
            let z1 = base + h * (i + 1) as f32 / bands.len() as f32;
            let r0 = r * (1.0 - 0.06 * i as f32);
            let r1 = r * (1.0 - 0.06 * (i + 1) as f32);
            m.frustum(paint, Vec3::new(x, y, z), Vec3::new(x, y, z1), r0, r1, 9);
            z = z1;
        }
    }
}
