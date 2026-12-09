//! Ribbon 4, fallen in the Parting (STORY_LAYOUT.md 3.7, 3.8; set piece `skyfoot.fallen_ribbon`): a 4 m band in the
//! Line's orange and white from the platform's south-west corner, down off the skirt, through the Line wall's breach,
//! over the Rim on its walkable chute (the sim's `RIBBON_CHUTE`) and across Spindle to the Drop, draped over what it
//! fell on: the ground, the crushed lots' rubble, the roofs of the buildings that stood. And the Car Six memorial on
//! the Rim's rail where it went over: hard hats and a strip of ribbon tied round.

use super::kit::{RIBBON, SIGNAL};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, design_box};
use bevy::prelude::*;
use vetf_map_plumb_line::layout::{MEMORIAL_RAIL, PlumbArt, RIBBON_CHUTE, RIBBON_FALL, RIBBON_W, Role};

/// Its course above the Rim (design x, y): off the platform's corner, through the breach in the Line wall, to the
/// chute's top. Below the Rim it runs from the chute's foot along the fall line to the Drop.
const UPPER: [(f32, f32); 3] = [(462.0, 432.0), (446.0, 390.0), (RIBBON_CHUTE.0.0, RIBBON_CHUTE.0.1)];
/// How thick the band is, and how far over what it lies on.
const T: f32 = 0.12;
const LIFT: f32 = 0.06;
/// The lifts' footprints (the incline's stair passes over the band; the band passes under it).
const UNDER: [(f32, f32, f32, f32); 1] = [(399.0, 286.0, 407.0, 332.0)];

/// The top of what the band lies on at design `(x, y)`: the highest solid there that a fallen band could drape over
/// (a building, the skirt, the platform), else the ground (the plateau or the lower terrace).
fn rest_z(tops: &[(f32, f32, f32, f32, f32)], x: f32, y: f32) -> f32 {
    let ground = vetf_map_plumb_line::ground_under(x, y);
    if UNDER.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1) {
        return ground;
    }
    // (what stands under half a metre, a kerb or a paving slab, it lies flat over)
    tops.iter()
        .filter(|&&(x0, y0, x1, y1, z)| x >= x0 && x <= x1 && y >= y0 && y <= y1 && z > ground + 0.5)
        .map(|t| t.4)
        .fold(ground, f32::max)
}

/// How far a fallen band strays from the straight line it fell along (m), at `s` metres along a run of `len`: two
/// long waves and a short one, nothing at the run's ends (where it leaves the platform, goes through the breach, meets
/// the chute and lands), so it lies as it came down, not ruler-straight (DIRECTION_LOG 73).
fn stray(s: f32, len: f32, amp: f32) -> f32 {
    let taper = (std::f32::consts::PI * (s / len).clamp(0.0, 1.0)).sin().min(1.0);
    let taper = (taper * 2.5).min(1.0) * taper.signum();
    amp * taper * ((s / 23.0).sin() * 0.7 + (s / 9.4 + 1.3).sin() * 0.3 + (s / 51.0 + 0.4).sin() * 0.5)
}

/// The band's centre line, a point a metre, each at the height it rests at (the chute's straight slope over the Rim).
pub fn course(art: &PlumbArt) -> Vec<Vec3> {
    let tops: Vec<(f32, f32, f32, f32, f32)> = art
        .pieces
        .iter()
        .filter(|p| matches!(p.role, Role::Block(_) | Role::Slab(_) | Role::Wall(_) | Role::Parapet(_)))
        .map(|p| {
            let (a, b) = design_box(p.min, p.max);
            (a.x, a.y, b.x, b.y, b.z)
        })
        .filter(|t| (t.2 - t.0) * (t.3 - t.1) > 1.0 && t.4 < 20.0)
        .collect();
    let mut pts = Vec::new();
    let run = |a: (f32, f32), b: (f32, f32), amp: f32, pts: &mut Vec<Vec3>| {
        let len = Vec2::new(a.0, a.1).distance(Vec2::new(b.0, b.1));
        let n = len.ceil().max(1.0) as usize;
        let side = Vec2::new(a.1 - b.1, b.0 - a.0) / len.max(1e-3);
        for i in 0..n {
            let f = i as f32 / n as f32;
            let off = side * stray(f * len, len, amp);
            let (x, y) = (a.0 + (b.0 - a.0) * f + off.x, a.1 + (b.1 - a.1) * f + off.y);
            pts.push(Vec3::new(x, y, rest_z(&tops, x, y) + LIFT));
        }
    };
    for w in UPPER.windows(2) {
        run(w[0], w[1], 1.2, &mut pts);
    }
    let ((ax, ay, az), (bx, by, bz)) = RIBBON_CHUTE;
    for i in 0..=20 {
        let f = i as f32 / 20.0;
        pts.push(Vec3::new(ax + (bx - ax) * f, ay + (by - ay) * f, az + (bz - az) * f + 0.01));
    }
    run((bx, by), RIBBON_FALL[1], 3.0, &mut pts);
    // drape: a fallen band cannot dip into a gap narrower than itself; it hangs a little past an edge
    let h: Vec<f32> = pts.iter().map(|p| p.z).collect();
    for (i, p) in pts.iter_mut().enumerate() {
        p.z = h[i.saturating_sub(1)..=(i + 1).min(h.len() - 1)].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    }
    pts
}

/// The band: its top in alternating orange and white 10 m lengths, Line-blue edges, its underside.
pub fn draw(m: &mut ArtMesh, art: &PlumbArt) {
    let pts = course(art);
    let mut along = 0.0f32;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let flat = Vec3::new(b.x - a.x, b.y - a.y, 0.0);
        if flat.length() < 1e-3 {
            continue;
        }
        // (its edges frayed: the width wanders a little; on the chute it stays the chute's)
        let fray = if a.z < b.z - 0.3 || b.z < a.z - 0.3 {
            0.0
        } else {
            0.07 * (along / 6.1).sin() + 0.04 * (along / 2.3).sin()
        };
        let across = Vec3::new(-flat.y, flat.x, 0.0).normalize() * (RIBBON_W / 2.0 * (1.0 + fray));
        let paint = if (along / 10.0) as i32 % 2 == 0 { RIBBON } else { SIGNAL };
        along += (b - a).length();
        let dir = (b - a).normalize();
        let up = across.normalize().cross(dir).normalize();
        let up = if up.z < 0.0 { -up } else { up };
        let (a1, a2, b1, b2) = (a - across, a + across, b - across, b + across);
        m.poly(paint, &[a1, b1, b2, a2], up);
        let d = Vec3::Z * T;
        m.poly(Paint::SteelDark, &[a1 - d, a2 - d, b2 - d, b1 - d], -up);
        for (p, q, n) in [(a1, b1, -across.normalize()), (b2, a2, across.normalize())] {
            m.poly(Paint::LineBlue, &[p - d, q - d, q, p], n);
        }
    }
    memorial(m);
}

/// The Car Six memorial: hard hats along the Rim's rail and a strip of ribbon tied round it.
fn memorial(m: &mut ArtMesh) {
    let r = MEMORIAL_RAIL;
    let top = 1.1;
    for i in 0..7 {
        let x = r.x0 + 1.2 + 1.7 * i as f32 + if i % 2 == 0 { 0.0 } else { 0.35 };
        let paint = if i % 3 == 0 { Paint::CabWhite } else { Paint::CraneYellow };
        m.frustum(
            paint,
            Vec3::new(x, (r.y0 + r.y1) / 2.0, top),
            Vec3::new(x, (r.y0 + r.y1) / 2.0, top + 0.22),
            0.17,
            0.12,
            8,
        );
    }
    let x = (r.x0 + r.x1) / 2.0;
    m.cuboid(RIBBON, Vec3::new(x - 0.3, r.y0 - 0.04, top - 0.5), Vec3::new(x + 0.3, r.y1 + 0.04, top + 0.04));
    m.cuboid(RIBBON, Vec3::new(x + 0.1, r.y0 - 0.05, top - 1.0), Vec3::new(x + 0.35, r.y0 - 0.01, top - 0.5));
}
