//! The Rim's lifts (STORY_LAYOUT.md 8; set pieces `skyfoot.incline` and `skyfoot.camp_hoist`): each track's two
//! rails on sleepers up the Rim's face, in a bed of ballast on a scree rib (DIRECTION_LOG 74); the Shift Incline's car (built at the foot,
//! moved by its mover's offset each frame like the climber's parts); the Camp Hoist's car, stuck, with its pallet of
//! water drums (the dressing's). The stairs, the bed and the stuck car's deck are the level's own pieces.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use vetf_map_plumb_line::data::{Incline, PlumbData};
use vetf_map_plumb_line::incline;

/// The track bed's ballast: dark crushed rock.
pub const BALLAST: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "skyfoot.ballast",
    srgb: [118, 108, 100],
    ..crate::harbour::PaintDef::BASE
});

/// The track: two rails on sleepers along the slope, in a bed of ballast on the scree rib up the Rim's face (the
/// height field's; the ballast's shoulders run down into it).
pub fn track(m: &mut ArtMesh, i: &Incline) {
    let (x0, x1) = i.track_x;
    // the rails' slope: the deck's, offset under the car's frame
    let k = incline::slope(i);
    let first = i.foot_y + i.car_len_m;
    let rail_z = |y: f32| i.foot_z + k * (y - first).max(0.0) - i.deck_t - 0.6;
    let mut y = i.foot_y + 1.0;
    while y < i.head_y - 0.5 {
        let z = rail_z(y);
        m.cuboid(Paint::WoodDark, Vec3::new(x0 + 0.1, y - 0.15, z - 0.16), Vec3::new(x1 - 0.1, y + 0.15, z));
        y += 1.0;
    }
    // the ballast under the sleepers, from where the bed leaves the ground up to the Rim's edge: its top, and a
    // shoulder each side down into the rib
    let (bed, bz0, bz1) = incline::bed(i);
    let top = |y: f32| bz0 + (bz1 - bz0) * (y - bed.y0) / (bed.y1 - bed.y0) - 0.26;
    let (ya, yb) = (bed.y0, bed.y1);
    let c = |x: f32, y: f32, drop: f32| Vec3::new(x, y, top(y) - drop);
    let slope_n = Vec3::new(0.0, -k, 1.0).normalize();
    m.poly(BALLAST, &[c(x0, ya, 0.0), c(x1, ya, 0.0), c(x1, yb, 0.0), c(x0, yb, 0.0)], slope_n);
    m.poly(
        BALLAST,
        &[c(x0 - 0.5, ya, 0.6), c(x0, ya, 0.0), c(x0, yb, 0.0), c(x0 - 0.5, yb, 0.6)],
        Vec3::new(-0.77, 0.0, 0.64),
    );
    m.poly(
        BALLAST,
        &[c(x1, ya, 0.0), c(x1 + 0.5, ya, 0.6), c(x1 + 0.5, yb, 0.6), c(x1, yb, 0.0)],
        Vec3::new(0.77, 0.0, 0.64),
    );
    for x in [x0 + 0.6, x1 - 0.6] {
        let n = ((i.head_y - i.foot_y) / 2.0) as usize;
        for s in 0..n {
            let (ya, yb) = (i.foot_y + 2.0 * s as f32, i.foot_y + 2.0 * (s + 1) as f32);
            let (za, zb) = (rail_z(ya), rail_z(yb));
            m.cuboid(Paint::Rail, Vec3::new(x - 0.06, ya, za.min(zb)), Vec3::new(x + 0.06, yb, za.max(zb) + 0.14));
        }
    }
}

/// A car `f` of the way up: its deck and side rails (unless the level draws them: the stuck car's are its pieces),
/// four corner posts and a roof (art only, 2.4 m over the deck), and its frame down to the rails at the low end.
pub fn car_at(m: &mut ArtMesh, i: &Incline, f: f32, deck_and_rails: bool) {
    for (r, z0, z1, rail) in incline::car_boxes(i, f).into_iter().filter(|_| deck_and_rails) {
        let (a, b) = (Vec3::new(r.x0, r.y0, z0), Vec3::new(r.x1, r.y1, z1));
        if rail {
            m.cuboid(Paint::CraneYellow, Vec3::new(a.x, a.y, b.z - 0.08), b);
            for y in [a.y + 0.05, (a.y + b.y) / 2.0, b.y - 0.1] {
                m.cuboid(Paint::CraneYellow, Vec3::new(a.x, y, a.z), Vec3::new(b.x, y + 0.05, b.z));
            }
        } else {
            m.cuboid(Paint::Deck, a, b);
            m.cuboid(Paint::Hazard, Vec3::new(a.x, a.y, b.z - 0.02), Vec3::new(b.x, a.y + 0.25, b.z + 0.01));
            m.cuboid(Paint::Hazard, Vec3::new(a.x, b.y - 0.25, b.z - 0.02), Vec3::new(b.x, b.y, b.z + 0.01));
        }
    }
    let r = incline::car_rect(i, f);
    let z = incline::deck_z(i, f);
    for (x, y) in [(r.x0, r.y0), (r.x1 - 0.1, r.y0), (r.x0, r.y1 - 0.1), (r.x1 - 0.1, r.y1 - 0.1)] {
        m.cuboid(Paint::CraneYellow, Vec3::new(x, y, z), Vec3::new(x + 0.1, y + 0.1, z + 2.4));
    }
    m.cuboid(Paint::Roof, Vec3::new(r.x0 - 0.1, r.y0 - 0.1, z + 2.4), Vec3::new(r.x1 + 0.1, r.y1 + 0.1, z + 2.5));
    // the frame under the deck down to the rails, deepest at the low (south) end
    let drop = incline::slope(i) * i.car_len_m + 0.6;
    m.cuboid(
        Paint::SteelDark,
        Vec3::new(r.x0 + 0.3, r.y0 + 0.2, z - i.deck_t - drop),
        Vec3::new(r.x1 - 0.3, r.y0 + 0.5, z - i.deck_t),
    );
}

/// The Shift Incline's car with its deck at the foot (its mover lifts it).
pub fn car_mesh(d: &PlumbData) -> ArtMesh {
    let mut m = ArtMesh::default();
    car_at(&mut m, &d.incline, 0.0, true);
    m
}

/// Both tracks, and the Camp Hoist's stuck car where it stopped.
pub fn draw(m: &mut ArtMesh, d: &PlumbData) {
    track(m, &d.incline);
    track(m, &d.hoist);
    car_at(m, &d.hoist, incline::along(&d.hoist, 0.0), false);
}

/// The Shift Incline car's offset (design metres) from the foot at `f` of the way up.
pub fn offset(i: &Incline, f: f32) -> Vec3 {
    let (r0, r) = (incline::car_rect(i, 0.0), incline::car_rect(i, f));
    Vec3::new(0.0, r.y0 - r0.y0, incline::deck_z(i, f) - incline::deck_z(i, 0.0))
}
