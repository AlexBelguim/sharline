//! The Listener's own art (MAP.md 5.7), laid over its collision (the spindle, its fins, the glass ridges): the
//! relay's people built it, so it is ribbed in their ceramic, its seams glow, a dish and an antenna crown its high
//! end, cables run from its flanks down into the glass pond, and the glass is scorched round its buried foot.
//! Everything sits just proud of the solids' faces or inside them, so no face shares a plane with one of theirs.
//! The crown (the tip, dish and antenna) is out of reach above the spindle's end and has no collision of its own.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Vec2, Vec3};
use vetf_sim::maps::new_maps::hullfall::geom::{Frame, Shape};
use vetf_sim::maps::new_maps::hullfall::hulls::{LISTENER_LEN, LISTENER_R, listener_frame};
use vetf_sim::maps::new_maps::hullfall::layout::{CRATER_FLOOR_Z, crater};
use vetf_sim::maps::new_maps::hullfall::terrain::field;

use super::kit::draw;

/// The ribs' places along the spindle (m from its buried end) and their length.
const RIBS: [f32; 5] = [3.0, 7.5, 12.0, 24.0, 25.2];
const RIB_LEN: f32 = 0.6;
/// The glowing seams round the spindle, between the ribs.
const RINGS: [f32; 3] = [5.2, 9.7, 14.2];

/// A box from `a` to `b` (design points), `w` wide and `h` deep round the line between them.
fn beam(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, w: f32, h: f32) {
    let d = b - a;
    let len = d.length();
    if len < 1e-3 {
        return;
    }
    let u = d / len;
    let side = if u.z.abs() > 0.95 { Vec3::X } else { Vec3::Z.cross(u).normalize() };
    let f = Frame { o: a, u, v: side, w: u.cross(side) };
    draw(m, paint, &f, &Shape::Box { lo: Vec3::new(0.0, -w * 0.5, -h * 0.5), hi: Vec3::new(len, w * 0.5, h * 0.5) });
}

/// The ground's height at a design point.
fn ground_z(p: Vec2) -> f32 {
    field().height_at(Vec3::new(p.x, 0.0, -p.y)).unwrap_or(CRATER_FLOOR_Z)
}

/// Draws the Listener's detail into `m`.
pub fn art(m: &mut ArtMesh) {
    let f = listener_frame();
    let r = LISTENER_R;
    // ribs of ceramic round the spindle, and the glowing seams between them
    for x in RIBS {
        draw(m, Paint::ShellTrim, &f, &Shape::Prism { x0: x, x1: x + RIB_LEN, r: r + 0.2, sides: 8 });
    }
    for x in RINGS {
        draw(m, Paint::CoreGlow, &f, &Shape::Prism { x0: x, x1: x + 0.25, r: r + 0.06, sides: 8 });
    }
    // seams along four of its faces, and ceramic panels between them on the other four
    for k in 0..8 {
        let g = f.rolled(45.0 * k as f32);
        if k % 2 == 0 {
            let lo = Vec3::new(1.0, -0.12, r - 0.05);
            draw(m, Paint::CoreGlow, &g, &Shape::Box { lo, hi: Vec3::new(23.6, 0.12, r + 0.05) });
        } else {
            for (x0, x1) in [(3.8, 7.3), (8.3, 11.8), (12.8, 23.6)] {
                let lo = Vec3::new(x0, -1.1, r - 0.05);
                draw(m, Paint::Shell, &g, &Shape::Box { lo, hi: Vec3::new(x1, 1.1, r + 0.1) });
            }
        }
    }
    // the fins' glowing edges
    for k in 0..3 {
        let fin = f.rolled(120.0 * k as f32 + 30.0);
        let lo = Vec3::new(16.2, -0.34, r + 3.95);
        draw(m, Paint::CoreGlow, &fin, &Shape::Box { lo, hi: Vec3::new(22.8, 0.34, r + 4.12) });
    }
    // the crown: a ceramic tip, a dish facing the sky, an antenna with a light at its end
    let at = |x: f32| f.p(Vec3::new(x, 0.0, 0.0));
    let end = LISTENER_LEN;
    m.frustum(Paint::ShellTrim, at(end - 0.1), at(end + 2.2), r * 0.85, 1.0, 8);
    m.frustum(Paint::ShipWhite, at(end + 2.0), at(end + 3.0), 0.8, 3.4, 12);
    m.frustum(Paint::CoreGlow, at(end + 2.9), at(end + 3.5), 0.7, 0.25, 8);
    m.frustum(Paint::Steel, at(end + 3.0), at(end + 8.0), 0.16, 0.06, 6);
    m.frustum(Paint::CoreGlow, at(end + 7.9), at(end + 8.5), 0.35, 0.1, 6);
    // cables from its low flanks down into the glass pond, each running on across the floor
    let c = crater();
    for (deg, x, out) in
        [(110.0, 5.0, 9.0), (150.0, 8.0, 7.0), (200.0, 6.5, 8.0), (250.0, 9.0, 10.0), (290.0, 4.0, 7.5)]
    {
        let g = f.rolled(deg);
        let a = g.p(Vec3::new(x, 0.0, r - 0.3));
        let flat = (a.truncate() - c).normalize_or_zero();
        let foot = a.truncate() + flat * out;
        let b = foot.extend(ground_z(foot) + 0.1);
        beam(m, Paint::SteelDark, a, b, 0.28, 0.28);
        let tail = foot + flat * 4.0 + flat.perp() * 1.2;
        beam(m, Paint::SteelDark, b, tail.extend(ground_z(tail) + 0.1), 0.28, 0.2);
    }
    // scorch on the glass round its foot: ragged dark patches a hand over the floor
    let foot = f.p(Vec3::new(LISTENER_LEN * 0.18, 0.0, 0.0)).truncate();
    // (each patch at its own height, so where two overlap they never share a plane)
    let patches = [
        (foot, 7.5, 0.3, 0.05),
        (foot + Vec2::new(5.0, -4.0), 3.5, 0.7, 0.07),
        (c + Vec2::new(-6.0, 7.0), 3.0, 0.1, 0.09),
    ];
    for (centre, rad, seed, up) in patches {
        let n = 11;
        let pts: Vec<Vec3> = (0..n)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / n as f32;
                let k = 0.7 + 0.3 * ((a * 3.0 + seed * 10.0).sin() * 0.5 + 0.5);
                let p = centre + Vec2::new(a.cos(), a.sin()) * rad * k;
                p.extend(ground_z(p) + up)
            })
            .collect();
        let mid = centre.extend(ground_z(centre) + up);
        for i in 0..n {
            let t = [mid, pts[i], pts[(i + 1) % n]];
            let nrm = (t[1] - t[0]).cross(t[2] - t[0]);
            if nrm.length_squared() > 1e-10 {
                m.poly(Paint::Asphalt, &t, nrm);
            }
        }
    }
}
