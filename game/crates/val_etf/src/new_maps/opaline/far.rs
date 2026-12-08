//! What lies round the *Opaline*: the ocean moon's sea out to the haze, the reef she is stuck on (rocks breaking the
//! surface round her bow, coral shallows under it), the atoll's islands on the horizon, and the gas giant the moon
//! circles, low in the sky. All of it is drawn level with the world, so the art tilts it against the level ship by the
//! list ([`super::world_tilt`]).

use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;
use vetf_sim::maps::new_maps::opaline::layout::{BOUNDS, CL, X_AFT, X_FWD};
use vetf_sim::maps::new_maps::opaline::movers::sea_rects;

/// How far the sea runs from the ship's middle (m).
pub const SEA_R: f32 = 1600.0;

/// The sea's surface (one paint: the water material draws it), with a hole where the hull is (her lower decks are
/// below the waterline and must stay dry inside): inside the play bounds the sim's own swim-floor pieces
/// ([`sea_rects`], the bands round the hull and the water beside the narrowing bow), outside them tiles of at most
/// `STEP` so the far edge's depth stays exact.
pub fn sea(m: &mut ArtMesh) {
    let mut quad = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let q = [Vec3::new(x0, y0, 0.0), Vec3::new(x1, y0, 0.0), Vec3::new(x1, y1, 0.0), Vec3::new(x0, y1, 0.0)];
        m.poly(Paint::Water, &q, Vec3::Z);
    };
    for (x0, y0, x1, y1) in sea_rects() {
        quad(x0, y0, x1, y1);
    }
    const STEP: f32 = 400.0;
    let c = Vec3::new((X_AFT + X_FWD) / 2.0, CL, 0.0);
    let (lo, hi) = (c - Vec3::splat(SEA_R), c + Vec3::splat(SEA_R));
    let (bx0, by0, bx1, by1) = BOUNDS;
    // four bands round the bounds, each cut into tiles
    let bands = [(lo.x, lo.y, hi.x, by0), (lo.x, by1, hi.x, hi.y), (lo.x, by0, bx0, by1), (bx1, by0, hi.x, by1)];
    for (x0, y0, x1, y1) in bands {
        let (nx, ny) = (((x1 - x0) / STEP).ceil().max(1.0) as u32, ((y1 - y0) / STEP).ceil().max(1.0) as u32);
        for i in 0..nx {
            for j in 0..ny {
                let xs = |k: u32| x0 + (x1 - x0) * k as f32 / nx as f32;
                let ys = |k: u32| y0 + (y1 - y0) * k as f32 / ny as f32;
                quad(xs(i), ys(j), xs(i + 1), ys(j + 1));
            }
        }
    }
}

/// The reef and the islands (the sky draws the moon's planet).
pub fn build(m: &mut ArtMesh) {
    reef(m);
    atoll(m);
}

/// Rocks and coral heads round the bow (she ran onto the reef bow first) and a scatter along her starboard side;
/// the coral shelf under the water.
fn reef(m: &mut ArtMesh) {
    // the shelf she sits on, under the water: pale sand and coral, seen through the shallows
    // (clear of the hull: the world leans against her, so nothing may reach under her plating)
    for (x0, y0, x1, y1, z) in [
        (308.0, -10.0, 420.0, 130.0, -6.0),
        (250.0, -10.0, 308.0, 36.0, -6.0),
        (250.0, 84.0, 308.0, 130.0, -6.0),
        (150.0, 0.0, 250.0, 36.0, -7.5),
        (150.0, 84.0, 250.0, 120.0, -8.0),
    ] {
        m.cuboid(Paint::Sand, Vec3::new(x0, y0, z - 1.0), Vec3::new(x1, y1, z));
    }
    // rocks breaking the surface, outside the play bounds (x 28-316, y 30-90)
    let mut k = 0u32;
    let spots = [
        (330.0, 52.0, 9.0),
        (336.0, 70.0, 7.0),
        (348.0, 60.0, 11.0),
        (324.0, 24.0, 6.0),
        (360.0, 40.0, 8.0),
        (372.0, 78.0, 10.0),
        (300.0, 104.0, 6.5),
        (262.0, 18.0, 5.0),
        (220.0, 14.0, 7.0),
        (180.0, 22.0, 4.5),
        (395.0, 58.0, 12.0),
        (410.0, 92.0, 8.0),
        (286.0, 112.0, 5.0),
        (340.0, 120.0, 9.0),
    ];
    for &(x, y, r) in &spots {
        k += 1;
        // low heads, wide at the waterline and sunk deep, each in a ring of pale shallows just under the surface
        let h = 0.3 + hash01(x, y, k) * 0.9;
        m.frustum(Paint::OliveDark, Vec3::new(x, y, -4.0), Vec3::new(x, y, h), r * 1.1, r * 0.3, 7);
        m.frustum(Paint::Shoal, Vec3::new(x, y, -4.5), Vec3::new(x, y, -0.15), r * 2.2, r * 1.8, 11);
    }
}

/// The atoll's islands on the horizon: sand rings with palms, some hazed by distance.
fn atoll(m: &mut ArtMesh) {
    let c = Vec3::new((X_AFT + X_FWD) / 2.0, CL, 0.0);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU + 0.4;
        let d = 900.0 + hash01(i as f32, 3.0, 7) * 600.0;
        let p = c + Vec3::new(a.cos() * d, a.sin() * d, 0.0);
        let r = 40.0 + hash01(i as f32, 5.0, 9) * 90.0;
        m.frustum(Paint::Sand, Vec3::new(p.x, p.y, -2.0), Vec3::new(p.x, p.y, 2.5), r, r * 0.8, 12);
        m.frustum(
            Paint::LeafDark,
            Vec3::new(p.x, p.y, 2.5),
            Vec3::new(p.x, p.y, 9.0 + r * 0.06),
            r * 0.6,
            r * 0.25,
            10,
        );
        // palms on the beach
        for j in 0..5 {
            let b = j as f32 / 5.0 * std::f32::consts::TAU + a;
            let q = Vec3::new(p.x + b.cos() * r * 0.7, p.y + b.sin() * r * 0.7, 2.5);
            m.bar(Paint::Bark, q, q + Vec3::new(1.5, 0.5, 14.0), 0.9);
            m.frustum(Paint::Leaf, q + Vec3::new(1.5, 0.5, 13.0), q + Vec3::new(1.5, 0.5, 16.0), 5.0, 0.5, 6);
        }
    }
}
