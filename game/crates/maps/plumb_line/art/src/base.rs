//! The tether base dressed (design/maps/tether_base/MAP.md 6.1, 6.2 and 6.6), to Harbour Yard's depth: the collar's
//! lattice (ring beams and cross-braces between its legs, the head frame, the red aviation lamps, the guys down to
//! the winch drums), the gallery's underside, the platform's edge paint and lamp masts, the skirt's pilasters and
//! bands, the Lamp House's facets (pilasters, a window band, a door, a cornice, the lens rings on its disc) and the
//! Processional's paving (joints, Line-blue inlays, orange markers, lamps).
//!
//! Art only: none of it adds collision. What a player could walk into stays overhead (the lattice is above the
//! gallery, the knee braces above the platform), flat (the paint, the paving, the lens rings) or at the edges (the
//! lamps), and nothing crosses a stair's head or a car's path (the car rises inside the gallery's hole).

use super::kit::{LINE_BLUE, SIGNAL};
use super::town::put;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, mark_lift};
use bevy::math::Vec3;
use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};
use vetf_map_plumb_line::layout::{
    CEILING, COLLAR_HALF, COLLAR_LEG, CORE, CRADLE, DRUM_R, DRUMS, GALLERY_HOLE, GALLERY_STAIRS, GALLERY_Z, LAMP_HOUSE,
    PLATFORM_Z, PROCESSIONAL, SKIRT, SKIRT_RAMPS, SPLICE, TERRACE_Z,
};
use vetf_sim::maps::Rect;

/// Everything here, into `m` (the caller splits it into the site's chunks).
pub fn dress(m: &mut ArtMesh) {
    collar(m);
    gallery_underside(m);
    guys(m);
    platform(m);
    skirt(m);
    lamp_house(m);
    processional(m);
}

// ---------------------------------------------------------------------------------------------- the collar

/// The collar's four faces: (outer plane, which way is out (-1 or +1), along x).
fn collar_faces() -> [(f32, f32, bool); 4] {
    let (cx, cy) = CRADLE;
    let h = COLLAR_HALF;
    [(cy - h, -1.0, true), (cy + h, 1.0, true), (cx - h, -1.0, false), (cx + h, 1.0, false)]
}

/// A point on a collar face: `s` along it, `d` in from its outer plane, `z` up.
fn on_face((out, sign, along_x): (f32, f32, bool), s: f32, d: f32, z: f32) -> Vec3 {
    let c = out - sign * d;
    if along_x { Vec3::new(s, c, z) } else { Vec3::new(c, s, z) }
}

/// A box on a collar face (`s0..s1` along, `d0..d1` in from the plane, `z0..z1`).
#[allow(clippy::too_many_arguments)]
fn face_box(m: &mut ArtMesh, paint: Paint, f: (f32, f32, bool), s0: f32, s1: f32, d0: f32, d1: f32, z0: f32, z1: f32) {
    let (a, b) = (on_face(f, s0, d0, z0), on_face(f, s1, d1, z1));
    m.cuboid(paint, a.min(b), a.max(b));
}

/// The lattice above the gallery: ring beams between the legs, an X-brace in every bay, the head frame on top with
/// its corner gussets, and the aviation lamps on the legs' tops and halfway up.
fn collar(m: &mut ArtMesh) {
    let (cx, cy) = CRADLE;
    let (h, l) = (COLLAR_HALF, COLLAR_LEG);
    // (the lattice starts a head-room over the gallery's deck)
    let rings = [GALLERY_Z + 3.4, 36.0, 48.0, CEILING - 0.35];
    for f in collar_faces() {
        let c = if f.2 { cx } else { cy };
        let (s0, s1) = (c - h + l, c + h - l);
        for &z in &rings {
            face_box(m, LINE_BLUE, f, s0, s1, 0.05, 0.5, z - 0.3, (z + 0.3).min(CEILING));
        }
        for w in rings.windows(2) {
            let (z0, z1) = (w[0] + 0.3, w[1] - 0.3);
            m.bar(LINE_BLUE, on_face(f, s0, 0.27, z0), on_face(f, s1, 0.27, z1), 0.2);
            m.bar(LINE_BLUE, on_face(f, s0, 0.27, z1), on_face(f, s1, 0.27, z0), 0.2);
        }
    }
    // the head frame's corner gussets (in plan, well clear of the car's path up the middle)
    let top = CEILING - 0.3;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = |a: f32, b: f32| Vec3::new(cx + sx * (h - a), cy + sy * (h - b), top);
        m.bar(Paint::SteelDark, p(l, 6.0), p(6.0, l), 0.35);
    }
    // the red lamps: on each leg's top, and on its outer corner at the middle ring
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, y) = (cx + sx * (h - l / 2.0), cy + sy * (h - l / 2.0));
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.3, y - 0.3, CEILING), Vec3::new(x + 0.3, y + 0.3, CEILING + 0.25));
        m.cuboid(
            Paint::EmergencyRed,
            Vec3::new(x - 0.22, y - 0.22, CEILING + 0.25),
            Vec3::new(x + 0.22, y + 0.22, CEILING + 0.7),
        );
        let (ox, oy) = (cx + sx * (h + 0.05), cy + sy * (h + 0.05));
        let (x0, x1) = (ox.min(ox - sx * 0.35), ox.max(ox - sx * 0.35));
        let (y0, y1) = (oy.min(oy + sy * 0.3), oy.max(oy + sy * 0.3));
        m.cuboid(Paint::EmergencyRed, Vec3::new(x0, y0, 42.0), Vec3::new(x1, y1, 42.5));
    }
}

/// Under the gallery: a fascia round its outer edge (with lamps in it), an orange beam round the car's hole, joists
/// between them, diagonals in the corners, knee braces down to the legs (none across a stair's head), and a
/// floodlight on each leg's inner corner lighting the platform.
fn gallery_underside(m: &mut ArtMesh) {
    let (cx, cy) = CRADLE;
    let (h, l, hole) = (COLLAR_HALF, COLLAR_LEG, GALLERY_HOLE);
    let under = GALLERY_Z - 0.3;
    for f in collar_faces() {
        let c = if f.2 { cx } else { cy };
        let (s0, s1) = (c - h + l, c + h - l);
        face_box(m, LINE_BLUE, f, s0, s1, 0.05, 0.35, under - 0.6, under);
        // lamps in the fascia, every 6 m
        let mut s = c - 9.0;
        while s <= c + 9.0 + 1e-3 {
            face_box(m, Paint::Lamp, f, s - 0.3, s + 0.3, -0.03, 0.05, under - 0.45, under - 0.25);
            s += 6.0;
        }
        // the hole's edge beam (on the slab's side of the edge) and the joists across to the fascia
        let edge = h - hole - 0.02;
        face_box(m, SIGNAL, f, c - hole - 0.3, c + hole + 0.3, edge - 0.3, edge, under - 0.5, under);
        let mut s = c - hole + 1.0;
        while s < c + hole - 0.5 {
            face_box(m, Paint::SteelDark, f, s - 0.12, s + 0.12, 0.35, edge - 0.3, under - 0.35, under);
            s += 3.0;
        }
        // knee braces from each leg out along the face, under the fascia (skipping the stairs' heads)
        for (from, dir) in [(s0, 1.0), (s1, -1.0)] {
            let to = from + dir * 4.0;
            let (lo, hi) = (from.min(to) - 1.0, from.max(to) + 1.0);
            let blocked = GALLERY_STAIRS.iter().any(|(r, _)| {
                let at_face = if f.2 {
                    (r.y0 - f.0).abs() < 0.6 || (r.y1 - f.0).abs() < 0.6
                } else {
                    (r.x0 - f.0).abs() < 0.6 || (r.x1 - f.0).abs() < 0.6
                };
                let (a, b) = if f.2 { (r.x0, r.x1) } else { (r.y0, r.y1) };
                at_face && a < hi && b > lo
            });
            if !blocked {
                m.bar(LINE_BLUE, on_face(f, from, 0.2, GALLERY_Z - 6.0), on_face(f, to, 0.2, under - 0.6), 0.18);
            }
        }
    }
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        // the corner diagonal from the hole's corner to the leg
        let p = |a: f32| Vec3::new(cx + sx * a, cy + sy * a, under - 0.2);
        m.bar(Paint::SteelDark, p(hole + 0.4), p(h - l - 0.2), 0.3);
        // the floodlight on the leg's inner corner
        let (x, y) = (cx + sx * (h - l), cy + sy * (h - l));
        let (x0, x1) = (x.min(x - sx * 0.8), x.max(x - sx * 0.8));
        let (y0, y1) = (y.min(y - sy * 0.8), y.max(y - sy * 0.8));
        let z = GALLERY_Z - 2.6;
        m.cuboid(Paint::SteelDark, Vec3::new(x0, y0, z), Vec3::new(x1, y1, z + 0.5));
        m.cuboid(Paint::Lamp, Vec3::new(x0 + 0.06, y0 + 0.06, z - 0.08), Vec3::new(x1 - 0.06, y1 - 0.06, z));
    }
}

/// The guys: a pair of cables from each leg's top down to the winch drum on that corner of the terrace, wound onto
/// the drum's side (they run high over the platform and the terrace).
fn guys(m: &mut ArtMesh) {
    let (cx, cy) = CRADLE;
    let h = COLLAR_HALF;
    for &(dx, dy) in &DRUMS {
        let (sx, sy) = ((dx - cx).signum(), (dy - cy).signum());
        let top = Vec3::new(cx + sx * (h - 0.2), cy + sy * (h - 0.2), CEILING - 0.6);
        let towards = Vec3::new(top.x - dx, top.y - dy, 0.0).normalize();
        let side = Vec3::new(-towards.y, towards.x, 0.0);
        for k in [-0.35, 0.35] {
            let foot = Vec3::new(dx, dy, TERRACE_Z + 4.5) + towards * (DRUM_R - 0.1) + side * k;
            m.bar(Paint::SteelDark, top + side * k * 0.5, foot, 0.09);
        }
        // the cable's clamp on the drum
        let c = Vec3::new(dx, dy, TERRACE_Z + 4.5) + towards * (DRUM_R + 0.05);
        m.bar(SIGNAL, c - side * 0.7, c + side * 0.7, 0.3);
    }
}

// ---------------------------------------------------------------------------------------------- the platform, the skirt

/// The platform's yellow edge line and a lamp mast on each of its corners.
fn platform(m: &mut ArtMesh) {
    let c = CORE;
    m.outline(Paint::LineYellow, c.x0 + 0.4, c.y0 + 0.4, c.x1 - 0.4, c.y1 - 0.4, 0.3, PLATFORM_Z);
    for (x, y, sx, sy) in [
        (c.x0 + 1.6, c.y0 + 1.6, 1.0, 1.0),
        (c.x1 - 1.6, c.y0 + 1.6, -1.0, 1.0),
        (c.x1 - 1.6, c.y1 - 1.6, -1.0, -1.0),
        (c.x0 + 1.6, c.y1 - 1.6, 1.0, -1.0),
    ] {
        let z0 = PLATFORM_Z;
        m.prism(Paint::Concrete, Vec3::new(x, y, z0), Vec3::new(x, y, z0 + 0.5), 0.35, 8);
        m.prism(Paint::SteelDark, Vec3::new(x, y, z0 + 0.5), Vec3::new(x, y, z0 + 10.0), 0.14, 8);
        m.prism(Paint::Hazard, Vec3::new(x, y, z0 + 0.5), Vec3::new(x, y, z0 + 1.6), 0.16, 8);
        // a head of two lamps facing in over the platform
        let head = Vec3::new(x, y, z0 + 10.0);
        let arm = Vec3::new(sx, sy, 0.0).normalize() * 1.2;
        m.bar(Paint::SteelDark, head - Vec3::Z * 0.1, head + arm, 0.12);
        for k in [-1.0, 1.0] {
            let p = head + arm + Vec3::new(-sy, sx, 0.0).normalize() * 0.45 * k;
            m.cuboid(Paint::SteelDark, p + Vec3::new(-0.3, -0.3, -0.15), p + Vec3::new(0.3, 0.3, 0.2));
            m.cuboid(Paint::Lamp, p + Vec3::new(-0.24, -0.24, -0.22), p + Vec3::new(0.24, 0.24, -0.15));
        }
    }
}

/// One face of the skirt: (outer plane, out sign, along x, centre along).
fn skirt_faces() -> [(f32, f32, bool, f32); 4] {
    let s = SKIRT;
    let (cx, cy) = CRADLE;
    // (the skirt's walls are 1 m thick, centred on its lines)
    let t = 0.5;
    [(s.y0 - t, -1.0, true, cx), (s.y1 + t, 1.0, true, cx), (s.x0 - t, -1.0, false, cy), (s.x1 + t, 1.0, false, cy)]
}

/// `s0..s1` along a skirt face less what stands against it (the ramps up to the terrace and their landings).
fn skirt_free(face: (f32, f32, bool, f32), s0: f32, s1: f32) -> Vec<(f32, f32)> {
    let (out, _, along_x, _) = face;
    let mut blocked: Vec<(f32, f32)> = vec![];
    for (landing, ramp, _) in SKIRT_RAMPS {
        for r in [landing, ramp] {
            let touches = if along_x {
                (r.y0 - out).abs() < 0.2 || (r.y1 - out).abs() < 0.2
            } else {
                (r.x0 - out).abs() < 0.2 || (r.x1 - out).abs() < 0.2
            };
            if touches {
                blocked.push(if along_x { (r.x0 - 0.2, r.x1 + 0.2) } else { (r.y0 - 0.2, r.y1 + 0.2) });
            }
        }
    }
    let mut free = vec![(s0, s1)];
    for (b0, b1) in blocked {
        free = free
            .into_iter()
            .flat_map(|(a, b)| {
                if b1 <= a || b0 >= b {
                    vec![(a, b)]
                } else {
                    [(a, b0.max(a)), (b1.min(b), b)].into_iter().filter(|(p, q)| q - p > 0.05).collect()
                }
            })
            .collect();
    }
    free
}

/// The skirt's outside: a plinth, pilasters between its openings, a Line-blue band and a coping under the parapet.
fn skirt(m: &mut ArtMesh) {
    let s = SKIRT;
    let half = (s.x1 - s.x0) / 2.0 + 0.5;
    for face in skirt_faces() {
        let (out, sign, along_x, c) = face;
        let f = (out, -sign, along_x);
        // (`face_box` measures d in from the plane; the skirt's trim stands out of it: d negative)
        // (each paint a few millimetres off the wall, its own gap, so no two backs share the wall's plane)
        let bx = |m: &mut ArtMesh, paint: Paint, s0: f32, s1: f32, d: f32, z0: f32, z1: f32| {
            let gap = match paint {
                Paint::LineBlue => 0.004,
                Paint::Trim => 0.008,
                Paint::Plinth => 0.012,
                _ => 0.016,
            };
            face_box(m, paint, f, s0, s1, gap, d, z0, z1);
        };
        let (a, b) = (c - half, c + half);
        for (s0, s1) in skirt_free(face, a, b) {
            bx(m, Paint::LineBlue, s0, s1, 0.06, TERRACE_Z - 1.1, TERRACE_Z - 0.7);
            bx(m, Paint::Trim, s0, s1, 0.2, TERRACE_Z - 0.4, TERRACE_Z);
            // the plinth, round the portal
            for (p0, p1) in [(s0, s1.min(c - 4.0)), (s0.max(c + 4.0), s1)] {
                if p1 - p0 > 0.05 {
                    // its foot a little below grade, under the rails that stand against it
                    bx(m, Paint::Plinth, p0, p1, 0.1, -0.013, 0.6);
                }
            }
        }
        for d in [-50.0, -42.0, -27.0, -12.0, 12.0, 27.0, 42.0, 50.0] {
            let (p0, p1) = (c + d - 0.45, c + d + 0.45);
            if skirt_free(face, p0, p1) == vec![(p0, p1)] {
                bx(m, Paint::Concrete, p0, p1, 0.25, 0.6, TERRACE_Z - 0.4);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the Lamp House

/// A point on the Lamp House's face `i` (0 east, counter-clockwise in eighths): `s` along it, `d` out, `z` up.
fn lamp_pt(i: usize, s: f32, d: f32, z: f32) -> Vec3 {
    let (x, y, r, _) = LAMP_HOUSE;
    let th = i as f32 * FRAC_PI_4;
    let (n, t) = (Vec3::new(th.cos(), th.sin(), 0.0), Vec3::new(-th.sin(), th.cos(), 0.0));
    Vec3::new(x, y, z) + n * (r + d) + t * s
}

#[allow(clippy::too_many_arguments)]
fn lamp_box(m: &mut ArtMesh, paint: Paint, i: usize, s0: f32, s1: f32, d0: f32, d1: f32, z0: f32, z1: f32) {
    let p = |s, d, z| lamp_pt(i, s, d, z);
    m.hexa(
        paint,
        [
            p(s0, d0, z0),
            p(s1, d0, z0),
            p(s1, d1, z0),
            p(s0, d1, z0),
            p(s0, d0, z1),
            p(s1, d0, z1),
            p(s1, d1, z1),
            p(s0, d1, z1),
        ],
    );
}

/// An octagonal ring (flats `r0` to `r1` from `c`) as a thin slab `z0..z1`, or as a mark when `z1` is `None`.
fn oct_ring(m: &mut ArtMesh, paint: Paint, c: (f32, f32), r0: f32, r1: f32, z0: f32, z1: Option<f32>) {
    let k = FRAC_PI_8.tan();
    for i in 0..8 {
        let th = i as f32 * FRAC_PI_4;
        let (n, t) = (Vec3::new(th.cos(), th.sin(), 0.0), Vec3::new(-th.sin(), th.cos(), 0.0));
        let o = Vec3::new(c.0, c.1, 0.0);
        let p = |r: f32, s: f32, z: f32| o + n * r + t * (s * r * k) + Vec3::Z * z;
        match z1 {
            Some(z1) => m.hexa(
                paint,
                [
                    p(r0, -1.0, z0),
                    p(r0, 1.0, z0),
                    p(r1, 1.0, z0),
                    p(r1, -1.0, z0),
                    p(r0, -1.0, z1),
                    p(r0, 1.0, z1),
                    p(r1, 1.0, z1),
                    p(r1, -1.0, z1),
                ],
            ),
            None => {
                let z = z0 + mark_lift(paint);
                m.poly(paint, &[p(r0, -1.0, z), p(r0, 1.0, z), p(r1, 1.0, z), p(r1, -1.0, z)], Vec3::Z);
            }
        }
    }
}

/// The Lamp House: pilasters at its corners, a window band and a Line-blue band round it, a cornice under the disc,
/// a door with a canopy on its north face, the disc's yellow edge line and the emitter's lens rings.
fn lamp_house(m: &mut ArtMesh) {
    let (x, y, r, top) = LAMP_HOUSE;
    let w = r * FRAC_PI_8.tan();
    let base = 1.2;
    let cornice = top - 0.4;
    for i in 0..8 {
        for (s0, s1) in [(-w + 0.1, -w + 0.9), (w - 0.9, w - 0.1)] {
            lamp_box(m, Paint::Concrete, i, s0, s1, 0.0, 0.3, base - 0.013, cornice - 0.4);
        }
        // the window band: sill, glass, mullions, head
        let (g0, g1) = (-w + 1.6, w - 1.6);
        lamp_box(m, Paint::Trim, i, g0 - 0.1, g1 + 0.1, 0.0, 0.18, 8.8, 8.95);
        lamp_box(m, Paint::Glass, i, g0, g1, 0.0, 0.04, 9.0, 11.4);
        lamp_box(m, Paint::WindowFrame, i, g0 - 0.1, g1 + 0.1, 0.0, 0.09, 11.4, 11.55);
        for k in 0..=6 {
            let s = g0 + (g1 - g0) * k as f32 / 6.0;
            lamp_box(m, Paint::WindowFrame, i, s - 0.07, s + 0.07, 0.01, 0.09, 8.95, 11.45);
        }
        lamp_box(m, LINE_BLUE, i, -w + 0.9, w - 0.9, 0.0, 0.05, 13.4, 14.0);
    }
    // the cornice: a ring standing out under the disc's trim
    let corner = r / FRAC_PI_8.cos();
    m.prism(Paint::Trim, Vec3::new(x, y, cornice - 0.4), Vec3::new(x, y, cornice), corner + 0.35, 8);
    // the door on the north face (face 2), its frame and canopy, a lamp under it
    let n = 2;
    lamp_box(m, Paint::Door, n, -1.3, 1.3, 0.05, 0.12, 0.0, 3.2);
    for (s0, s1) in [(-1.45, -1.3), (1.3, 1.45)] {
        lamp_box(m, Paint::WindowFrame, n, s0, s1, 0.05, 0.16, 0.0, 3.35);
    }
    lamp_box(m, Paint::WindowFrame, n, -1.3, 1.3, 0.05, 0.16, 3.2, 3.35);
    lamp_box(m, Paint::Concrete, n, -2.0, 2.0, 0.05, 1.4, 3.6, 3.8);
    lamp_box(m, SIGNAL, n, -2.0, 2.0, 1.4, 1.48, 3.55, 3.8);
    lamp_box(m, Paint::Lamp, n, -0.3, 0.3, 0.6, 0.9, 3.5, 3.6);
    // the disc: a yellow line round its edge, the emitter's lens rings on the hub (4 cm: walked over)
    oct_ring(m, Paint::LineYellow, (x, y), r - 1.2, r - 0.9, top, None);
    let hub = top + 0.16;
    for (r0, r1, paint) in
        [(1.0, 1.6, Paint::Glass), (3.2, 3.6, Paint::Glass), (5.4, 5.8, Paint::Glass), (7.6, 7.9, LINE_BLUE)]
    {
        oct_ring(m, paint, (x, y), r0, r1, hub, Some(hub + 0.04));
    }
    m.prism(Paint::GlassClear, Vec3::new(x, y, hub), Vec3::new(x, y, hub + 0.04), 0.9 / FRAC_PI_8.cos(), 8);
}

// ---------------------------------------------------------------------------------------------- the Processional

/// A flat diamond mark centred on `(x, y)`, half-diagonal `r`.
fn diamond(m: &mut ArtMesh, paint: Paint, x: f32, y: f32, r: f32, z: f32) {
    let z = z + mark_lift(paint);
    m.poly(
        paint,
        &[Vec3::new(x, y - r, z), Vec3::new(x + r, y, z), Vec3::new(x, y + r, z), Vec3::new(x - r, y, z)],
        Vec3::Z,
    );
}

/// The Processional's paving: concrete borders, joints on a 3 m grid, a Line-blue inlay up the middle to a ring round
/// the Splice, orange markers beside it every 15 m, and a lamp each side between the banner masts.
fn processional(m: &mut ArtMesh) {
    let p: Rect = PROCESSIONAL;
    let (plinth, _, _) = SPLICE;
    let (cx, cy) = ((plinth.x0 + plinth.x1) / 2.0, (plinth.y0 + plinth.y1) / 2.0);
    let z = 0.0;
    let bw = 1.2;
    m.mark(Paint::Concrete, p.x0, p.y0, p.x0 + bw, p.y1, z);
    m.mark(Paint::Concrete, p.x1 - bw, p.y0, p.x1, p.y1, z);
    // the joints (not under the Splice's plinth)
    let jw = 0.03;
    let mut y = p.y0 + 1.5;
    while y < p.y1 {
        if y > plinth.y0 && y < plinth.y1 {
            m.mark(Paint::Joint, p.x0 + bw, y - jw, plinth.x0, y + jw, z);
            m.mark(Paint::Joint, plinth.x1, y - jw, p.x1 - bw, y + jw, z);
        } else {
            m.mark(Paint::Joint, p.x0 + bw, y - jw, p.x1 - bw, y + jw, z);
        }
        y += 3.0;
    }
    for x in [p.x0 + 4.0, p.x0 + 8.0, p.x1 - 8.0, p.x1 - 4.0] {
        m.mark(Paint::Joint, x - jw, p.y0, x + jw, p.y1, z);
    }
    // the inlay up the middle and its ring round the Splice
    let ring = (6.5, 7.1);
    m.mark(LINE_BLUE, cx - 0.6, p.y0, cx + 0.6, cy - ring.0 - 0.2, z);
    m.mark(LINE_BLUE, cx - 0.6, cy + ring.0 + 0.2, cx + 0.6, p.y1, z);
    oct_ring(m, LINE_BLUE, (cx, cy), ring.0, ring.1, z, None);
    for i in 0..7 {
        let y = p.y0 + 17.5 + 15.0 * i as f32;
        if y > p.y1 - 1.0 {
            break;
        }
        if (y - cy).abs() > ring.1 + 1.0 {
            for x in [cx - 2.5, cx + 2.5] {
                diamond(m, SIGNAL, x, y, 0.6, z);
            }
        }
        put(m, "street_lamp", Vec3::new(p.x0 + 1.6, y, z), 0.0);
        put(m, "street_lamp", Vec3::new(p.x1 - 1.6, y, z), 180.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_dressing_draws_and_holds_no_fights() {
        let mut m = ArtMesh::default();
        dress(&mut m);
        assert!(m.triangles() > 2_000, "{} triangles", m.triangles());
        let bad = m.fighting_faces(20);
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// The skirt's trim stops short of the ramps and landings against it.
    #[test]
    fn the_skirt_trim_stops_at_the_ramps() {
        for face in skirt_faces() {
            let (_, _, _, c) = face;
            let free = skirt_free(face, c - 60.5, c + 60.5);
            assert!(free.len() >= 2, "{face:?}: {free:?}");
        }
    }
}
