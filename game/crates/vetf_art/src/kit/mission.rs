//! The campaign's mission props (`design/maps/KIT_REQUESTS.md` KR-099 to KR-101; CAMPAIGN.md 7.1): the hack
//! console, the beam pad and the drop pod, built to the harbour props' standard. The console and the pad are drawn on
//! the mission props' own collision boxes (`vetf_sim::campaign::props`), so the art and the collision cannot drift
//! apart; the pod is the shared landing pod (a pearl shell around a recessed frame cradle). Schemas:
//! `assets/data/kit/mission.ron`.
//!
//! The game draws a mission's props from the same code: [`console_mesh`], [`beam_pad_mesh`], [`pod_body_mesh`] and
//! [`pod_hatch_mesh`] give each prop in its own foot frame (design axes: +x the way it faces, z up).

use super::detail::{PROUD, beacon, chamfer, grille_s, hazard_s, plate_s, plate_t};
use super::paints::*;
use super::ship::Pose;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Quat, Vec3};
use std::f32::consts::TAU;
use vetf_sim::campaign::props::{CONSOLE, CONSOLE_SCREEN, LOCK_X, PAD_R, SPINDLE, TALLY};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::mission_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![code("hack_console", hack_console), code("beam_pad", beam_pad), code("drop_pod", drop_pod)]
}

fn hack_console(out: &mut KitOut, _: &KitCtx, l: &Local) {
    console(&mut out.mesh, l);
}

fn beam_pad(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    pad(&mut out.mesh, l, ctx.seed);
}

fn drop_pod(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    pod_body(m, l);
    // the hatch on its hinge, swung out by the setting
    let open = ctx.settings.num("hatch").clamp(0.0, 1.0);
    for side in [-1.0, 1.0] {
        let hinge = Pose {
            l,
            c: Vec3::new(POD_R + POD_HINGE.0, POD_R + side * POD_HINGE.1, POD_HINGE.2),
            q: Quat::from_rotation_z(-side * POD_HATCH_SWING * open),
        };
        pod_hatch(m, &hinge, side);
    }
}

/// A footprint whose corner is at `corner` (design frame), for a prop drawn in its own foot frame.
fn foot(corner: (f32, f32), size: (f32, f32, f32)) -> Local {
    let a = Vec3::new(corner.0, corner.1, 0.0);
    Local::flat(a, a + Vec3::new(size.0, size.1, size.2), Some(true))
}

/// The console in its foot frame: the desk's middle on the ground at the origin, facing +x.
pub fn console_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    console(&mut m, &foot((-CONSOLE.1 / 2.0, -CONSOLE.0 / 2.0), (CONSOLE.1, CONSOLE.0, CONSOLE.2 + CONSOLE_SCREEN.1)));
    m.set_flat();
    m
}

/// The dockers' tally in its foot frame (the board's middle on the ground at the origin, its face to +x): a steel sheet
/// in a frame, with rows of chalk strokes, four and a bar across. The rows start straight and full, and come apart
/// lower down.
pub fn tally_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    let (w, d, h) = TALLY;
    let l = foot((-d / 2.0, -w / 2.0), (d, w, h));
    let face = d * 0.6;
    l.cuboid(&mut m, STEEL_DARK, 0.0, 0.04, 0.04, face, w - 0.04, h - 0.04);
    for (t0, t1, z0, z1) in
        [(0.0, w, 0.0, 0.06), (0.0, w, h - 0.06, h), (0.0, 0.06, 0.06, h - 0.06), (w - 0.06, w, 0.06, h - 0.06)]
    {
        l.cuboid(&mut m, STEEL, 0.0, t0, z0, d, t1, z1);
    }
    let mut n = 0u32;
    let mut roll = || {
        n += 1;
        crate::harbour::mesh::hash01(n as f32 * 1.7, n as f32 * 0.31, 41)
    };
    let (rows, groups) = (11, 13);
    for r in 0..rows {
        // 0 at the top, 1 at the last row
        let worn = r as f32 / (rows - 1) as f32;
        let top = h - 0.14 - r as f32 * 0.16;
        for g in 0..groups {
            let t = 0.13 + g as f32 * 0.182;
            if roll() < worn * worn * 0.45 {
                continue;
            }
            let drop = (roll() - 0.5) * 0.05 * worn;
            for k in 0..4 {
                let a = t + k as f32 * 0.032 + (roll() - 0.5) * 0.016 * worn;
                let len = 0.1 * (1.0 - roll() * 0.5 * worn);
                l.cuboid(&mut m, Paint::QuayCap, face, a, top + drop - len, face + 0.004, a + 0.009, top + drop);
            }
            // lower down some are never closed
            if roll() > worn * 0.8 {
                let z = top + drop - 0.055;
                l.cuboid(&mut m, Paint::QuayCap, face + 0.004, t - 0.012, z, face + 0.008, t + 0.118, z + 0.009);
            }
        }
    }
    m.set_flat();
    m
}

/// The beam pad in its foot frame: the pad's middle on the ground at the origin, facing +x (the post behind it).
pub fn beam_pad_mesh() -> ArtMesh {
    receiver_mesh(0)
}

pub fn receiver_mesh(seed: u32) -> ArtMesh {
    let mut m = ArtMesh::default();
    let back = LOCK_X;
    pad(&mut m, &foot((-back, -PAD_R), (back + PAD_R, 2.0 * PAD_R, SPINDLE[1].4)), seed);
    m.set_flat();
    m
}

/// The pod without its hatch in its foot frame: its axis on the ground at the origin, the hatch's face toward +x.
pub fn pod_body_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    pod_body(&mut m, &foot((-POD_R, -POD_R), (2.0 * POD_R, 2.0 * POD_R, POD_H)));
    m.set_flat();
    m
}

/// The pod's hatch in its hinge's frame: the hinge line up the z axis at the origin ([`POD_HINGE`] from the pod's
/// foot), the door along +y, its outside toward +x. It swings about z by up to `-POD_HATCH_SWING`.
pub fn pod_hatch_mesh(side: f32) -> ArtMesh {
    let mut m = ArtMesh::default();
    let l = foot((0.0, 0.0), (1.0, 1.0, 1.0));
    pod_hatch(&mut m, &Pose { l: &l, c: Vec3::ZERO, q: Quat::IDENTITY }, side);
    m.set_flat();
    m
}

// ---- the hack console (KR-099)

/// A box whose top slopes along s: `z1.0` high at `s.0`, `z1.1` at `s.1`.
fn sloped(m: &mut ArtMesh, l: &Local, paint: Paint, s: (f32, f32), t: (f32, f32), z0: f32, z1: (f32, f32)) {
    m.hexa(
        paint,
        [
            l.p(s.0, t.0, z0),
            l.p(s.1, t.0, z0),
            l.p(s.1, t.1, z0),
            l.p(s.0, t.1, z0),
            l.p(s.0, t.0, z1.0),
            l.p(s.1, t.0, z1.1),
            l.p(s.1, t.1, z1.1),
            l.p(s.0, t.1, z1.0),
        ],
    );
}

/// The console in the footprint `l` (its depth along s, the user's side at +s; `CONSOLE.0` across): a pedestal desk
/// between two cheeks, a sloped control deck with keys, a jog wheel, levers, a stop button and status lamps, a
/// vent and a hazard kick band on its front, cooling fins and a conduit behind, and the hooded screen on its back
/// half. All of it inside the desk's and the screen block's collision boxes, but for trim.
fn console(m: &mut ArtMesh, l: &Local) {
    let (w, d, h) = CONSOLE;
    let (sd, sh) = CONSOLE_SCREEN;
    let (body, cheek, trim) = (STEEL, STEEL_DARK, Paint::CraneYellow);
    // where the deck starts (in front of the screen block) and how it falls to the front edge
    let (deck0, deck1) = (sd + 0.03, d - 0.05);
    let (zb, zf) = (h - 0.06, h - 0.2);
    let ck = 0.06;
    // the toe kick, the two cheeks, the body between them
    l.cuboid(m, RUBBER, 0.03, ck, 0.0, d - 0.1, w - ck, 0.1);
    for (t0, t1) in [(0.0, ck), (w - ck, w)] {
        l.cuboid(m, cheek, 0.0, t0, 0.0, deck0, t1, h);
        sloped(m, l, cheek, (deck0, d), (t0, t1), 0.0, (h, zf + 0.05));
    }
    l.cuboid(m, body, 0.04, ck, 0.1, deck0, w - ck, zb);
    sloped(m, l, body, (deck0, deck1), (ck, w - ck), 0.1, (zb, zf));
    // the deck's front lip, the vent and a door seam on the front, a hazard band at the knee
    l.cuboid(m, trim, deck1 - 0.02, ck + 0.004, zf - 0.07, deck1 + 0.03, w - ck - 0.004, zf - 0.015);
    grille_s(m, l, deck1, 1.0, (0.22, w - 0.22), (0.44, 0.7), 5);
    for t in [0.16, w - 0.16] {
        plate_s(m, l, STEEL_DARK, deck1, 1.0, (t - 0.01, t + 0.01), (0.33, zf - 0.1), 0.006);
    }
    hazard_s(m, l, deck1, 1.0, (ck + 0.02, w - ck - 0.02), (0.18, 0.3), 8);
    for (t, sg) in [(0.0, -1.0f32), (w, 1.0)] {
        // a grab bar and a lifting eye on each cheek
        let o = t + sg * 0.05;
        l.bar(m, GALV, (0.12, o, 0.72), (0.4, o, 0.72), 0.03);
        for s in [0.12, 0.4] {
            l.bar(m, GALV, (s, t - sg * 0.01, 0.72), (s, o, 0.72), 0.03);
        }
        plate_t(m, l, trim, t, sg, (0.05, d - 0.08), (0.14, 0.2), PROUD);
    }
    // behind: cooling fins, a conduit down into the ground from its gland
    for k in 0..6 {
        let t = 0.2 + (w - 0.4) * k as f32 / 5.0;
        l.cuboid(m, STEEL_DARK, 0.004, t - 0.02, 0.35, 0.04, t + 0.02, 0.9);
    }
    m.prism(STEEL_DARK, l.p(0.02, w - 0.13, 0.12), l.p(0.02, w - 0.13, 0.3), 0.045, 6);
    m.prism(GALV, l.p(0.02, w - 0.13, -0.03), l.p(0.02, w - 0.13, 0.12), 0.03, 6);
    // the deck's own frame: x down the slope from its top edge, y across, z off its face
    let fall = ((zb - zf) / (deck1 - deck0)).atan();
    let run = ((deck1 - deck0).powi(2) + (zb - zf).powi(2)).sqrt();
    let deck = Pose { l, c: Vec3::new(deck0, 0.0, zb), q: Quat::from_rotation_y(fall) };
    // the key field: a rubber mat and two rows of keys, a wide one at the end of each
    deck.bx(m, RUBBER, (0.07, 0.13, -0.01), (run - 0.03, 0.66, 0.008));
    for row in 0..2 {
        let x = 0.09 + 0.085 * row as f32;
        for k in 0..6 {
            let y = 0.15 + 0.082 * k as f32;
            let wide = if k == 5 { 0.02 } else { 0.0 };
            let paint = if (row == 1 && k == 5) || (row == 0 && k == 0) { trim } else { CAB_TRIM };
            deck.bx(m, paint, (x, y, 0.004), (x + 0.06, y + 0.06 + wide, 0.022));
        }
    }
    // status lamps along the deck's top edge: no counters, three plain lamps
    for (k, paint) in [SCREEN_TEAL, BEACON, LAMP].into_iter().enumerate() {
        let y = 0.16 + 0.07 * k as f32;
        deck.bx(m, paint, (0.015, y, -0.004), (0.05, y + 0.04, 0.016));
    }
    // a jog wheel, two levers in a gate, a key in its switch, the stop button on a yellow base
    deck.rod(m, STEEL_DARK, (run * 0.5, 0.79, -0.004), (run * 0.5, 0.79, 0.014), 0.075, 10);
    deck.rod(m, SCREEN_TEAL, (run * 0.5, 0.79, 0.014), (run * 0.5, 0.79, 0.03), 0.045, 8);
    deck.bx(m, STEEL_DARK, (0.05, 0.9, -0.004), (run - 0.05, 0.99, 0.01));
    for (k, lean) in [0.05f32, -0.04].into_iter().enumerate() {
        let y = 0.925 + 0.04 * k as f32;
        deck.bar(m, GALV, (run * 0.5, y, 0.008), (run * 0.5 + lean, y, 0.12), 0.018);
        deck.bx(m, RUBBER, (run * 0.5 + lean - 0.016, y - 0.016, 0.115), (run * 0.5 + lean + 0.016, y + 0.016, 0.15));
    }
    deck.rod(m, GALV, (0.04, 1.06, -0.004), (0.04, 1.06, 0.016), 0.03, 6);
    deck.bx(m, GALV, (0.034, 1.045, 0.016), (0.046, 1.075, 0.05));
    deck.rod(m, trim, (run - 0.1, 1.06, -0.004), (run - 0.1, 1.06, 0.02), 0.06, 8);
    deck.rod(m, ESTOP, (run - 0.1, 1.06, 0.02), (run - 0.1, 1.06, 0.06), 0.042, 8);
    // the screen on the back half: a housing with a chamfered top, a bezel, the lit panel, a hood over it
    let (t0, t1) = (0.05, w - 0.05);
    let top = h + sh;
    chamfer(m, l, STEEL_DARK, (0.02, t0, zb - 0.004), (sd - 0.03, t1, top), 0.05);
    let face = sd - 0.03;
    let (p0, p1, q0, q1) = (t0 + 0.07, t1 - 0.07, h + 0.03, top - 0.11);
    plate_s(m, l, SCREEN_TEAL, face, 1.0, (p0, p1), (q0, q1), 0.008);
    for (a, b, c, e) in [
        (t0 + 0.02, p0, h - 0.02, top - 0.07),
        (p1, t1 - 0.02, h - 0.02, top - 0.07),
        (p0, p1, h - 0.02, q0),
        (p0, p1, q1, top - 0.07),
    ] {
        plate_s(m, l, STEEL, face, 1.0, (a, b), (c, e), 0.022);
    }
    l.cuboid(m, STEEL, 0.03, t0 - 0.01, top - 0.045, sd + 0.07, t1 + 0.01, top - 0.02);
    // what the screen shows: a lock (its body and shackle) and lines of blocks beside it, nothing that counts
    let ink = |m: &mut ArtMesh, a: f32, b: f32, c: f32, e: f32, paint: Paint| {
        plate_s(m, l, paint, face + 0.008, 1.0, (a, b), (c, e), 0.006)
    };
    let (lc, lz) = (p0 + 0.17, q0 + 0.08);
    ink(m, lc - 0.085, lc + 0.085, lz, lz + 0.13, SCREEN_INK);
    ink(m, lc - 0.065, lc - 0.04, lz + 0.13, lz + 0.22, SCREEN_INK);
    ink(m, lc + 0.04, lc + 0.065, lz + 0.13, lz + 0.22, SCREEN_INK);
    ink(m, lc - 0.065, lc + 0.065, lz + 0.22, lz + 0.245, SCREEN_INK);
    for (k, share) in [0.9f32, 0.55, 0.75, 0.35].into_iter().enumerate() {
        let z = q1 - 0.07 - 0.075 * k as f32;
        let a = p0 + 0.4;
        ink(m, a, a + (p1 - 0.05 - a) * share, z, z + 0.035, if k == 1 { TAPE_WHITE } else { SCREEN_INK });
    }
    // two stays from the cheeks to the housing, an aerial stub and a beacon on its top
    for t in [t0 + 0.03, t1 - 0.03] {
        l.bar(m, GALV, (deck0 + 0.07, t, zb + 0.005), (sd - 0.05, t, h + sh * 0.55), 0.025);
    }
    beacon(m, l.p(0.1, t1 - 0.14, top - 0.004));
    l.bar(m, GALV, (0.1, t0 + 0.12, top - 0.01), (0.1, t0 + 0.12, top + 0.2), 0.016);
}

// ---- Orbital hardware. Cross sections in the part's own frame, z up.
const PEARL: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "house.pearl",
    srgb: [244, 236, 215],
    roughness: 0.38,
    ..crate::harbour::PaintDef::BASE
});
const SEA_GLASS: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "house.crystal",
    srgb: [88, 209, 183],
    glow: 0.31,
    alpha: 0.67,
    roughness: 0.19,
    ..crate::harbour::PaintDef::BASE
});
const GLAZE: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "house.glaze",
    srgb: [206, 187, 164],
    roughness: 0.43,
    ..crate::harbour::PaintDef::BASE
});
const CINDER: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "house.cinder",
    srgb: [137, 93, 61],
    ..crate::harbour::PaintDef::BASE
});
const MINT: Paint = Paint::Own(&crate::harbour::PaintDef {
    name: "house.rime",
    srgb: [115, 246, 201],
    glow: 0.83,
    ..crate::harbour::PaintDef::BASE
});

fn skin(m: &mut ArtMesh, f: &Pose, paint: Paint, points: [Vec3; 4], out: Vec3) {
    let pts = points.map(|v| f.p(v));
    let normal = (pts[1] - pts[0]).cross(pts[3] - pts[0]);
    let dir = f.p(out) - f.p(Vec3::ZERO);
    m.poly(paint, &pts, if normal.dot(dir) < 0.0 { -normal } else { normal });
}

// Tapered ceramic sections. Each row gives the elevation, centre and two radii.
fn blade(m: &mut ArtMesh, f: &Pose, rows: &[(f32, f32, f32, f32)], paints: &[Paint]) {
    let at = |(z, x, r, w): (f32, f32, f32, f32), a: f32| Vec3::new(x + r * a.cos(), w * a.sin(), z);
    for (i, pair) in rows.windows(2).enumerate() {
        for j in 0..16 {
            let a = j as f32 * TAU / 16.0;
            let b = a + TAU / 16.0;
            let paint = if j == 10 && paints[i] == PEARL { BLD_WHITE } else { paints[i] };
            skin(
                m,
                f,
                paint,
                [at(pair[0], a), at(pair[0], b), at(pair[1], b), at(pair[1], a)],
                Vec3::new(a.cos(), a.sin(), 0.0),
            );
        }
    }
    for (row, normal) in [(rows[0], -Vec3::Z), (rows[rows.len() - 1], Vec3::Z)] {
        let ring: Vec<_> = (0..16).map(|k| f.p(at(row, k as f32 * TAU / 16.0))).collect();
        m.poly(POD_DARK, &ring, f.p(normal) - f.p(Vec3::ZERO));
    }
}

fn pad(m: &mut ArtMesh, l: &Local, seed: u32) {
    let h = seed.wrapping_mul(0x9e3779b9).rotate_left(11);
    let u = |n: u32| ((h >> n) & 255) as f32 / 255.0;
    let yaw = (u(0) - 0.5) * 0.34;
    let f = Pose {
        l,
        c: Vec3::new(1.11, PAD_R, -0.006 - u(16) * 0.039),
        q: Quat::from_rotation_z(yaw) * Quat::from_rotation_y(-0.365 - 0.055 * u(8)),
    };
    blade(
        m,
        &f,
        &[
            (-0.095, 0.0, 0.25, 0.24),
            (0.22, 0.0, 0.43, 0.36),
            (0.42, 0.0, 0.52, 0.44),
            (0.95, 0.0, 0.62, 0.50),
            (1.32, 0.0, 0.57, 0.46),
            (1.48, 0.0, 0.46, 0.38),
        ],
        &[SOOT, POD_DARK, BLD_WHITE, PEARL, HULL_DARK],
    );
    // The asymmetric split shell cradles the exposed coil.
    blade(
        m,
        &f,
        &[
            (1.17, -0.36, 0.205, 0.30),
            (1.86, -0.56, 0.178, 0.345),
            (2.57, -0.59, 0.146, 0.29),
            (3.09, -0.43, 0.105, 0.21),
            (3.38, -0.19, 0.07, 0.14),
            (3.61, 0.235, 0.008, 0.012),
        ],
        &[BLD_WHITE, PEARL, PEARL, BLD_WHITE, PEARL],
    );
    blade(
        m,
        &f,
        &[(1.27, 0.36, 0.21, 0.31), (1.73, 0.55, 0.18, 0.34), (2.19, 0.57, 0.117, 0.25), (2.54, 0.41, 0.01, 0.01)],
        &[PEARL, BLD_WHITE, PEARL],
    );
    for sign in [-1.0, 1.0] {
        let y = sign * 0.44;
        f.bar(m, POD_DARK, (-0.43, y, 0.38), (0.23, y, 1.21), 0.126);
        f.bar(m, SOCK_ORANGE, (-0.25, y, 0.61), (0.14, y, 1.12), 0.147);
        f.bar(m, GALV, (-0.45, y, 0.41), (-0.64, y * 0.65, 1.85), 0.066);
        for (x, z) in [(-0.43, 0.38), (0.23, 1.21)] {
            f.rod(m, STEEL_DARK, (x, 0.0, z), (x, y * 1.25, z), 0.112, 8);
            f.rod(m, GALV, (x, y * 1.24, z), (x, y * 1.30, z), 0.053, 6);
        }
        // Hinged orange cargo shackle bridging the two ceramic halves.
        let clamp = Pose { l, c: f.c + f.q * Vec3::new(-0.02, y * 1.17, 0.935), q: f.q * Quat::from_rotation_y(-0.36) };
        clamp.bx(m, SOCK_ORANGE, (-0.38, -0.085, -0.13), (0.38, 0.085, 0.13));
        clamp.bx(m, STEEL_DARK, (-0.19, -0.09, -0.047), (0.19, 0.09, 0.047));
        for x in [-0.29, 0.29] {
            clamp.rod(m, HULL_DARK, (x, 0.075 * sign, 0.0), (x, 0.11 * sign, 0.0), 0.042, 8);
            clamp.rod(m, GALV, (x, 0.105 * sign, 0.0), (x, 0.119 * sign, 0.0), 0.023, 6);
        }
        let cable = [(0.27, 1.02), (0.36, 0.925), (0.50, 0.924), (0.54, 1.16), (0.48, 1.30)];
        for v in cable.windows(2) {
            f.bar(m, RUBBER, (v[0].0, y * 1.12, v[0].1), (v[1].0, y * 1.12, v[1].1), 0.044);
        }
        f.bar(m, STEEL_DARK, (0.48, y * 1.12, 1.30), (0.45, 0.0, 1.30), 0.086);
        // A twisted crystal ribbon, with its fine luminous edges and internal fractures.
        let crystal = |i: f32, offset: f32| {
            let u = i / 24.0;
            let a = TAU * (u - 0.045) + offset * 0.36;
            let r = 0.20 + 0.125 * (u * std::f32::consts::PI).sin();
            f.p(Vec3::new(sign * r * a.sin(), sign * r * 0.91 * a.cos(), 1.53 + 1.764 * u - offset * 0.054))
        };
        for i in 0..24 {
            let j = i as f32;
            let [a, b, c, d] = [crystal(j, -1.0), crystal(j, 1.0), crystal(j + 1.0, 1.0), crystal(j + 1.0, -1.0)];
            let n = (b - a).cross(d - a);
            m.poly(SEA_GLASS, &[a, b, c, d], n);
            m.poly(SEA_GLASS, &[a, b, c, d], -n);
            m.bar(MINT, a, d, 0.009);
            m.bar(MINT, b, c, 0.009);
            if i % 2 == 0 {
                m.bar(BEAM_CORE, a, c, 0.005);
            }
        }
    }
    f.rod(m, POD_DARK, (0.0, 0.0, 1.43), (0.0, 0.0, 1.55), 0.33, 10);
    f.rod(m, MINT, (0.0, 0.0, 1.54), (0.0, 0.0, 1.60), 0.23, 10);
    blade(m, &f, &[(1.97, 0.0, 0.01, 0.01), (2.31, 0.0, 0.15, 0.135), (2.67, 0.0, 0.01, 0.01)], &[MINT, BEAM_CORE]);
    // Port stencil on the colony retrofit. Wrap each painted stroke around
    // the forward fairing instead of floating a rectangular label above it.
    for sign in [-1.0, 1.0] {
        let stencil = |u: f32, v: f32| {
            let a = sign * 1.15 + u;
            let z = 1.77 + v;
            let t = (z - 1.73) / 0.46;
            f.p(Vec3::new(0.55 + 0.02 * t + (0.184 - 0.063 * t) * a.cos(), (0.348 - 0.09 * t) * a.sin(), z))
        };
        // L I S L E   0 4
        for (i, bits) in [
            0b100100100100111,
            0b111010010010111,
            0b111100111001111,
            0b100100100100111,
            0b111100110100111,
            0,
            0b111101101101111,
            0b101101111001001,
        ]
        .into_iter()
        .enumerate()
        {
            for pixel in 0..15 {
                if bits & (1 << (14 - pixel)) == 0 {
                    continue;
                }
                let u = 0.082 * (i as f32 - 4.0) + (pixel % 3) as f32 * 0.022;
                let v = 0.015 * (4 - pixel / 3) as f32;
                m.poly(
                    POD_DARK,
                    &[stencil(u, v), stencil(u + 0.022, v), stencil(u + 0.022, v + 0.015), stencil(u, v + 0.015)],
                    f.q * Vec3::new(0.3, sign, 0.0),
                );
            }
        }
        f.bar(m, GALV, (-0.49, sign * 0.291, 1.50), (-0.557, sign * 0.338, 1.88), 0.052);
        f.rod(m, SOCK_ORANGE, (-0.55, sign * 0.27, 1.86), (-0.55, sign * 0.39, 1.86), 0.083, 8);
        f.rod(m, HULL_DARK, (-0.55, sign * 0.38, 1.86), (-0.55, sign * 0.41, 1.86), 0.049, 6);
    }
    // Shattered tips and heat streaks follow the taper of the nose.
    for i in 0..32 {
        let a = i as f32 * TAU / 32.0;
        let z = 0.47 + 0.45 * ((i * 17 % 29) as f32 / 29.0).powi(2);
        let pt = |angle: f32, height: f32| {
            let u = (height - 0.42) / 0.53;
            f.p(Vec3::new((0.524 + 0.10 * u) * angle.cos(), (0.444 + 0.06 * u) * angle.sin(), height))
        };
        let norm = f.q * Vec3::new(a.cos(), a.sin(), 0.0);
        m.poly(
            if i % 4 == 0 { CINDER } else { SOOT },
            &[pt(a - 0.085, 0.42), pt(a + 0.085, 0.42), pt(a + 0.02, z)],
            norm,
        );
    }
    // A fan of broken pavement marks the direction of impact.
    for i in 0..11 {
        let a = i as f32 * 2.4 + yaw;
        let r = 0.45 + 0.111 * (a * 3.1).sin().abs();
        let shard = Pose {
            l,
            c: Vec3::new(1.11 + r * a.cos(), PAD_R + r * a.sin(), 0.005),
            q: Quat::from_rotation_z(a) * Quat::from_rotation_y(0.23 + 0.33 * (a * 1.7).cos()),
        };
        shard.bx(m, if i % 3 == 0 { SOOT } else { CONCRETE }, (-0.145, -0.11, -0.054), (0.14, 0.12, 0.086));
    }
}

// ---- House descent pod, with a matching pair of curved shell doors.
// The same quarter arc drives the interior rim, both opening leaves and the outer hull.
const CANOPY: [(f32, f32); 14] = [
    (0.165, 0.50),
    (0.237, 0.72),
    (0.36, 0.83),
    (0.52, 0.90),
    (0.73, 0.985),
    (1.04, 1.055),
    (1.39, 1.077),
    (1.74, 1.061),
    (2.09, 0.999),
    (2.4, 0.90),
    (2.585, 0.77),
    (2.744, 0.59),
    (2.864, 0.32),
    (2.90, 0.03),
];

fn hull_point(i: usize, a: f32, offset: f32) -> Vec3 {
    let (z, r) = CANOPY[i];
    Vec3::new((r + offset) * a.cos(), (r + offset) * a.sin(), z)
}

fn pod_body(m: &mut ArtMesh, l: &Local) {
    let f = Pose { l, c: Vec3::new(POD_R, POD_R, 0.0), q: Quat::IDENTITY };
    let axis = |z| f.p(Vec3::Z * z);
    for i in 0..CANOPY.len() - 1 {
        for j in 0..32 {
            if (3..9).contains(&i) && !(4..28).contains(&j) {
                continue;
            }
            let a = j as f32 * TAU / 32.0;
            let b = a + TAU / 32.0;
            let paint = match i {
                0 => POD_DARK,
                1 | 2 => SOOT,
                3 => GLAZE,
                4 => BLD_WHITE,
                12 => HULL_DARK,
                _ => PEARL,
            };
            let pt = |k, t| hull_point(k, t, 0.0);
            let dir = Vec3::new(a.cos(), a.sin(), 0.0);
            skin(m, &f, paint, [pt(i, a), pt(i, b), pt(i + 1, b), pt(i + 1, a)], dir);
            // Seams and scratches sit on individual plates, following their curvature.
            let surface = |u: f32, v: f32| {
                let p = pt(i, a).lerp(pt(i, b), u).lerp(pt(i + 1, a).lerp(pt(i + 1, b), u), v);
                f.p(p + dir * 0.003 + Vec3::Z * 0.001)
            };
            if j % 4 == 0 && (4..12).contains(&i) {
                m.poly(GLAZE, &[surface(0., 0.), surface(0.048, 0.), surface(0.048, 1.), surface(0., 1.)], dir);
            }
            if i == 9 || i == 11 {
                m.poly(GLAZE, &[surface(0., 0.), surface(1., 0.), surface(1., 0.033), surface(0., 0.033)], dir);
            }
            if i == 3 || i == 4 {
                for k in 0..5 {
                    let u = k as f32 * 0.2;
                    let len = ((j * 19 + k * 7 + i * 13) % 31) as f32 / 31.;
                    let edge = if i == 3 { 0.52 + len * 0.48 } else { len.powi(5) * 0.82 + 0.02 };
                    m.poly(
                        if k == 1 { CINDER } else { SOOT },
                        &[surface(u, 0.), surface(u + 0.195, 0.), surface(u + 0.16, edge)],
                        dir,
                    );
                }
            } else if i >= 5 && j % 3 == 1 {
                m.poly(GLAZE, &[surface(0.06, 0.02), surface(0.14, 0.02), surface(0.11, 0.19)], dir);
            }
        }
    }
    m.prism(POD_DARK, axis(0.136), axis(0.18), 0.54, 16);
    m.prism(MINT, axis(2.855), axis(2.881), 0.235, 16);
    for sign in [-1.0, 1.0] {
        f.bar(m, MINT, (0.89, 0.0, 2.428), (0.814, sign * 0.083, 2.545), 0.021);
        f.bar(m, MINT, (0.814, sign * 0.083, 2.545), (0.712, 0.0, 2.65), 0.021);
        f.bar(m, MINT, (0.712, 0., 2.65), (0.482, 0., 2.804), 0.012);
        // A deep, rounded pressure seal around the doorway.
        let jamb = [
            (0.43, 0.50),
            (0.56, 0.65),
            (0.586, 0.91),
            (0.595, 1.77),
            (0.56, 2.09),
            (0.44, 2.27),
            (0.29, 2.36),
            (0.0, 2.36),
        ];
        for v in jamb.windows(2) {
            let path = |x: f32, scale: f32, (y, z): (f32, f32)| {
                (x, sign * (y * scale + (1.0 - scale) * 0.043), 1.43 + (z - 1.43) * scale)
            };
            for (x, r, w, paint) in
                [(0.605, 1., 0.125, POD_DARK), (0.659, 0.89, 0.043, STEEL), (0.535, 0.86, 0.045, RUBBER)]
            {
                f.bar(m, paint, path(x, r, v[0]), path(x, r, v[1]), w);
            }
        }
        let y = sign * 0.50;
        f.bx(m, POD_DARK, (-0.39, y - 0.037, 0.51), (0.59, y + 0.037, 2.37));
        for z in [0.83, 1.95] {
            f.rod(m, SOCK_ORANGE, (0.654, sign * 0.635, z - 0.105), (0.654, sign * 0.635, z + 0.105), 0.095, 8);
            f.bar(m, MINT, (0.67, y * 1.075, z - 0.085), (0.67, y * 1.075, z + 0.085), 0.035);
        }
        // Ribbed seat and the two released restraints.
        f.bar(m, STEEL_DARK, (-0.14, y * 0.51, 1.79), (0.24, y * 0.70, 1.37), 0.115);
        f.bar(m, SOCK_ORANGE, (0.21, y * 0.68, 1.395), (0.325, y * 0.61, 1.29), 0.128);
        f.rod(m, STEEL, (0.273, y * 0.57, 1.345), (0.273, y * 0.82, 1.345), 0.044, 8);
        f.bar(m, MINT, (0.33, y * 0.61, 1.335), (0.302, y * 0.61, 1.37), 0.017);
        f.bar(m, STEEL_DARK, (0.61, sign * 0.44, 0.51), (1.061, sign * 0.44, 0.392), 0.084);
        let side = Pose { l, c: f.c, q: Quat::from_rotation_z(sign * 1.39) };
        for k in 0..5 {
            let z = 1.255 + k as f32 * 0.051;
            side.bar(m, HULL_DARK, (1.072, -0.133, z), (1.072, 0.133, z), 0.027);
        }
        side.bar(m, GLAZE, (1.072, -0.15, 1.54), (1.072, 0.15, 1.54), 0.036);
    }
    f.bx(m, POD_DARK, (-0.44, -0.52, 0.48), (-0.38, 0.52, 2.41));
    f.bx(m, POD_DARK, (-0.4, -0.52, 0.46), (0.78, 0.52, 0.52));
    f.bx(m, POD_DARK, (-0.4, -0.52, 2.36), (0.78, 0.52, 2.41));
    f.bar(m, MINT, (0.68, -0.145, 2.306), (0.68, 0.145, 2.306), 0.03);
    let step = Pose { l, c: f.c + Vec3::new(0.69, 0.0, 0.51), q: Quat::from_rotation_y(0.264) };
    step.bx(m, BLD_WHITE, (-0.045, -0.46, -0.092), (0.422, 0.46, -0.008));
    step.bx(m, STEEL_DARK, (-0.04, -0.397, -0.012), (0.38, 0.397, 0.006));
    for i in 0..8 {
        let x = 0.045 * i as f32;
        step.bar(m, GALV, (x, -0.355, 0.011), (x, 0.355, 0.011), 0.013);
    }
    step.bx(m, MINT, (0.42, -0.105, -0.061), (0.433, 0.105, -0.037));
    f.bx(m, HULL_DARK, (-0.22, -0.31, 0.77), (0.27, 0.31, 0.93));
    f.bar(m, STEEL, (-0.19, 0.0, 0.94), (-0.33, 0.0, 1.98), 0.44);
    for z in [1.01, 1.149, 1.288, 1.427, 1.566, 1.705] {
        let x = 0.051 - (z - 1.12) * 0.134;
        f.bx(m, HULL_DARK, (x - 0.066, -0.20, z), (x + 0.02, 0.2, z + 0.12));
    }
    f.bx(m, RUBBER, (-0.37, -0.17, 1.88), (-0.10, 0.17, 2.17));
    f.bx(m, HULL_DARK, (-0.11, -0.143, 1.90), (-0.065, 0.143, 2.15));
    for sign in [-1.0, 1.0] {
        let y = sign * 0.278;
        f.bar(m, RUBBER, (-0.245, y, 1.95), (-0.105, y, 0.85), 0.101);
        f.bar(m, STEEL_DARK, (-0.28, y, 0.86), (0.22, y, 0.85), 0.106);
        f.bar(m, STEEL_DARK, (-0.245, y, 1.86), (-0.134, sign * 0.166, 2.13), 0.085);
        f.bar(m, STEEL, (0.2, y, 0.835), (0.26, y, 0.573), 0.068);
        f.bar(m, SOCK_ORANGE, (0.89, sign * 0.432, 0.438), (1.052, sign * 0.432, 0.402), 0.038);
    }
    for k in 0..3 {
        let leg = Pose { l, c: f.c, q: Quat::from_rotation_z((k as f32 + 0.5) * TAU / 3.0) };
        leg.bar(m, STEEL_DARK, (0.83, 0.0, 0.87), (1.15, 0.0, 0.07), 0.174);
        leg.bar(m, PEARL, (0.90, 0.0, 0.688), (1.04, 0.0, 0.352), 0.199);
        leg.bar(m, GALV, (0.66, 0.0, 0.36), (1.07, 0.0, 0.095), 0.075);
        leg.rod(m, RUBBER, (1.13, 0.0, 0.0), (1.13, 0.0, 0.081), 0.206, 10);
        leg.rod(m, STEEL_DARK, (1.13, 0.0, 0.076), (1.13, 0.0, 0.118), 0.181, 10);
        leg.rod(m, SOCK_ORANGE, (1.103, -0.107, 0.19), (1.103, 0.107, 0.19), 0.098, 8);
        leg.rod(m, STEEL_DARK, (1.103, -0.12, 0.19), (1.103, 0.12, 0.19), 0.05, 8);
        leg.rod(m, STEEL_DARK, (0.61, 0.0, 0.105), (0.61, 0.0, 0.346), 0.135, 8);
        leg.rod(m, SOOT, (0.61, 0.0, 0.095), (0.61, 0.0, 0.117), 0.095, 8);
    }
}

fn pod_hatch(m: &mut ArtMesh, h: &Pose, side: f32) {
    let point = |i: usize, j: usize, depth: f32| {
        let p = hull_point(i + 3, (4 - j) as f32 * TAU / 32., depth);
        Vec3::new(p.x - POD_HINGE.0, side * (POD_HATCH.0 * 0.5 - p.y - 0.004), p.z - POD_HINGE.2)
    };
    for i in 0..6 {
        for j in 0..4 {
            for (d, paint, dir) in [
                (0.012, if i == 0 { GLAZE } else { PEARL }, Vec3::X),
                (-0.086, if j == 0 || i == 5 || i == 0 { STEEL_DARK } else { HULL_DARK }, -Vec3::X),
            ] {
                skin(
                    m,
                    h,
                    paint,
                    [point(i, j, d), point(i, j + 1, d), point(i + 1, j + 1, d), point(i + 1, j, d)],
                    dir,
                );
            }
            if i == 0 || i == 5 {
                let t = if i == 0 { 0 } else { 6 };
                skin(
                    m,
                    h,
                    BLD_WHITE,
                    [point(t, j, 0.012), point(t, j + 1, 0.012), point(t, j + 1, -0.086), point(t, j, -0.086)],
                    if i == 0 { -Vec3::Z } else { Vec3::Z },
                );
            }
        }
        for j in [0, 4] {
            skin(
                m,
                h,
                BLD_WHITE,
                [point(i, j, 0.012), point(i + 1, j, 0.012), point(i + 1, j, -0.086), point(i, j, -0.086)],
                Vec3::Y * side * (j as f32 - 2.0),
            );
            m.bar(
                if i == 2 && j == 4 { MINT } else { GLAZE },
                h.p(point(i, j, -0.073)),
                h.p(point(i + 1, j, -0.073)),
                0.028,
            );
        }
    }
    // Raised tips overlap the crown in flight. They split into curved petals
    // as the lock releases, leaving the full centre of the doorway clear.
    for j in 0..4 {
        let tip = |k: usize, d: f32| {
            let u = k as f32 / 4.0;
            let mut p = point(6, k, d + 0.029);
            p.x -= 0.18 * u;
            p.y += side * 0.016 * u;
            p.z += 0.016 + 0.365 * u * u;
            p
        };
        for (d, paint, dir) in [(0.012, PEARL, Vec3::X), (-0.086, BLD_WHITE, Vec3::NEG_X)] {
            skin(m, h, paint, [point(6, j, d), point(6, j + 1, d), tip(j + 1, d), tip(j, d)], dir);
        }
        skin(m, h, GLAZE, [tip(j, 0.012), tip(j + 1, 0.012), tip(j + 1, -0.086), tip(j, -0.086)], Vec3::Z);
        if j == 3 {
            skin(
                m,
                h,
                BLD_WHITE,
                [point(6, 4, 0.012), tip(4, 0.012), tip(4, -0.086), point(6, 4, -0.086)],
                Vec3::Y * side,
            );
        }
    }
    for i in 0..6 {
        let a = point(i, 1, -0.094);
        let b = point(i + 1, 1, -0.094);
        m.bar(STEEL_DARK, h.p(a), h.p(b), 0.051);
        for j in [1, 3] {
            let at = point(i, j, -0.093);
            m.prism(GALV, h.p(at), h.p(at - Vec3::X * 0.021), 0.016, 6);
        }
    }
    for z in [0.31, 1.43] {
        h.rod(m, STEEL_DARK, (0., 0., z - 0.074), (0., 0., z + 0.074), 0.111, 8);
        h.bar(m, SOCK_ORANGE, (-0.011, 0., z), (0.043, side * 0.174, z), 0.081);
        h.rod(m, GALV, (-0.07, 0., z), (0.108, 0., z), 0.036, 8);
    }
    h.bar(m, STEEL_DARK, (0.02, side * 0.12, 0.39), (0.092, side * 0.08, 1.38), 0.058);
    h.bar(m, GALV, (0.03, side * 0.12, 0.63), (0.066, side * 0.09, 1.05), 0.071);
}
