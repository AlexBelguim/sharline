//! The campaign's mission props (`design/maps/KIT_REQUESTS.md` KR-099 to KR-101; CAMPAIGN.md 7.1): the hack
//! console, the beam pad and the drop pod, built to the harbour props' standard. The console and the pad are drawn on
//! the mission props' own collision boxes (`vetf_sim::campaign::props`), so the art and the collision cannot drift
//! apart; the pod is the campaign's scenery pod (an octagonal can, a metre in radius). Schemas:
//! `assets/data/kit/mission.ron`.
//!
//! The game draws a mission's props from the same code: [`console_mesh`], [`beam_pad_mesh`], [`pod_body_mesh`] and
//! [`pod_hatch_mesh`] give each prop in its own foot frame (design axes: +x the way it faces, z up).

use super::detail::{PROUD, beacon, chamfer, grille_s, hazard_s, hazard_t, plate_s, plate_t};
use super::paints::*;
use super::ship::Pose;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::ArtMesh;
use bevy::math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_4, TAU};
use vetf_sim::campaign::props::{CONSOLE, CONSOLE_SCREEN, PAD_H, PAD_POST, PAD_R};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::mission_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![code("hack_console", hack_console), code("beam_pad", beam_pad), code("drop_pod", drop_pod)]
}

fn hack_console(out: &mut KitOut, _: &KitCtx, l: &Local) {
    console(&mut out.mesh, l);
}

fn beam_pad(out: &mut KitOut, _: &KitCtx, l: &Local) {
    pad(&mut out.mesh, l);
}

fn drop_pod(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    pod_body(m, l);
    // the hatch on its hinge, swung out by the setting
    let open = ctx.settings.num("hatch").clamp(0.0, 1.0);
    let hinge = Pose {
        l,
        c: Vec3::new(POD_R + POD_HINGE.0, POD_R + POD_HINGE.1, POD_HINGE.2),
        q: Quat::from_rotation_z(-POD_HATCH_SWING * open),
    };
    pod_hatch(m, &hinge);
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

/// The beam pad in its foot frame: the pad's middle on the ground at the origin, facing +x (the post behind it).
pub fn beam_pad_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    let back = PAD_POST.2 + PAD_POST.0 / 2.0;
    pad(&mut m, &foot((-back, -PAD_R), (back + PAD_R, 2.0 * PAD_R, PAD_POST.1)));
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
pub fn pod_hatch_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    let l = foot((0.0, 0.0), (1.0, 1.0, 1.0));
    pod_hatch(&mut m, &Pose { l: &l, c: Vec3::ZERO, q: Quat::IDENTITY });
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

// ---- the beam pad (KR-100)

/// A flat ring's sector on the ground plane `z`, from `r.0` to `r.1` between two angles (radians).
#[allow(clippy::too_many_arguments)]
fn sector(m: &mut ArtMesh, l: &Local, paint: Paint, c: (f32, f32), r: (f32, f32), a: (f32, f32), z: f32) {
    let at = |r: f32, a: f32| l.p(c.0 + r * a.cos(), c.1 + r * a.sin(), z);
    let up = l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0);
    m.poly(paint, &[at(r.0, a.0), at(r.1, a.0), at(r.1, a.1), at(r.0, a.1)], up);
}

/// The beam pad in the footprint `l` (the post at its -s end, the pad in front of it): a concrete step with
/// anchor plates and marker studs in its corners, a steel deck with a hazard ring, emitter studs round a lit core,
/// a cable ramp back to the post, and the post with its hazard foot, yellow band, switch box, braced arm and the
/// emitter head that looks down at the pad.
fn pad(m: &mut ArtMesh, l: &Local) {
    let (side, ph, back) = PAD_POST;
    let (cs, ct) = (back + side / 2.0, PAD_R);
    let (p0, p1) = (cs - PAD_R, cs + PAD_R);
    let top = PAD_H;
    // the step, the deck on it
    l.cuboid(m, CONCRETE, p0, 0.0, 0.0, p1, 2.0 * PAD_R, top - 0.045);
    m.prism(STEEL, l.p(cs, ct, top - 0.05), l.p(cs, ct, top), PAD_R * 0.96, 24);
    // the corners the deck leaves free: an anchor plate with its bolt and a marker stud, two hazard stripes
    let up = l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0);
    for (gs, gt) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (s, t) = (cs + gs * (PAD_R - 0.22), ct + gt * (PAD_R - 0.22));
        l.cuboid(m, STEEL_DARK, s - 0.14, t - 0.14, top - 0.05, s + 0.14, t + 0.14, top - 0.03);
        m.prism(GALV, l.p(s - gs * 0.07, t - gt * 0.07, top - 0.03), l.p(s - gs * 0.07, t - gt * 0.07, top), 0.03, 6);
        m.prism(
            BEAM_CORE,
            l.p(s + gs * 0.05, t + gt * 0.05, top - 0.03),
            l.p(s + gs * 0.05, t + gt * 0.05, top + 0.03),
            0.045,
            6,
        );
        // stripes across the corner, between the deck and the plate (each on the line s + t = sum, from the deck)
        for (k, sum) in [2.84f32, 2.98].into_iter().enumerate() {
            let (hw, e) = (0.045f32, PAD_R - 0.04);
            let paint = if k == 0 { Paint::LineYellow } else { Paint::Hazard };
            let at = |x: f32, sum: f32| l.p(cs + gs * x, ct + gt * (sum - x), top - 0.045 + 0.004 + 0.002 * k as f32);
            m.poly(
                paint,
                &[at(e, sum - hw), at(e, sum + hw), at(sum + hw - e, sum + hw), at(sum - hw - e, sum - hw)],
                up,
            );
        }
    }
    // the hazard ring: twenty-four tiles, two by two; a dark seam inside it
    let lift = top + 0.006;
    for k in 0..24 {
        let a = (k as f32 / 24.0 * TAU, (k + 1) as f32 / 24.0 * TAU);
        let paint = if (k / 2) % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        sector(m, l, paint, (cs, ct), (PAD_R * 0.8, PAD_R * 0.93), a, lift);
    }
    m.prism(STEEL_DARK, l.p(cs, ct, top - 0.03), l.p(cs, ct, top + 0.012), PAD_R * 0.74, 24);
    // the core: a lit disc, a teal ring on it, the boss in the middle; grooves and emitter studs round it
    m.prism(BEAM_CORE, l.p(cs, ct, top), l.p(cs, ct, top + 0.02), PAD_R * 0.47, 20);
    m.prism(SCREEN_TEAL, l.p(cs, ct, top + 0.01), l.p(cs, ct, top + 0.028), PAD_R * 0.26, 16);
    m.prism(STEEL_DARK, l.p(cs, ct, top + 0.02), l.p(cs, ct, top + 0.05), PAD_R * 0.09, 8);
    for k in 0..6 {
        let a = (k as f32 + 0.5) / 6.0 * TAU;
        let (dx, dy) = (a.cos(), a.sin());
        let at = |r: f32, z: f32| l.p(cs + dx * r, ct + dy * r, z);
        m.bar(GALV, at(PAD_R * 0.5, top + 0.014), at(PAD_R * 0.7, top + 0.014), 0.05);
        m.prism(STEEL, at(PAD_R * 0.62, top + 0.005), at(PAD_R * 0.62, top + 0.07), 0.1, 8);
        m.prism(BEAM_CORE, at(PAD_R * 0.62, top + 0.07), at(PAD_R * 0.62, top + 0.095), 0.06, 8);
    }
    // the cable ramp from the post to the step
    l.cuboid(m, RUBBER, side - 0.02, ct - 0.17, -0.01, p0 + 0.05, ct + 0.17, 0.09);
    for (k, t) in [ct - 0.11, ct + 0.05].into_iter().enumerate() {
        let paint = if k == 0 { Paint::LineYellow } else { Paint::Hazard };
        l.cuboid(m, paint, side + 0.02, t, 0.085, p0 + 0.01, t + 0.06, 0.1);
    }
    // the post: a base plate with bolts, the column, a hazard foot, a yellow band, a cap
    let (c0, c1) = (ct - side / 2.0, ct + side / 2.0);
    l.cuboid(m, STEEL_DARK, 0.0, c0, 0.0, side, c1, 0.05);
    for (s, t) in [(0.05, c0 + 0.05), (side - 0.05, c0 + 0.05), (side - 0.05, c1 - 0.05), (0.05, c1 - 0.05)] {
        m.prism(GALV, l.p(s, t, 0.05), l.p(s, t, 0.085), 0.03, 6);
    }
    let i = 0.07;
    l.cuboid(m, STEEL, i, c0 + i, 0.05, side - i, c1 - i, ph - 0.2);
    hazard_s(m, l, side - i, 1.0, (c0 + i, c1 - i), (0.12, 0.42), 4);
    hazard_t(m, l, c0 + i, -1.0, (i, side - i), (0.12, 0.42), 4);
    hazard_t(m, l, c1 - i, 1.0, (i, side - i), (0.12, 0.42), 4);
    l.cuboid(m, Paint::CraneYellow, i - 0.02, c0 + i - 0.02, 1.1, side - i + 0.02, c1 - i + 0.02, 1.4);
    chamfer(m, l, STEEL_DARK, (0.0, c0, ph - 0.2), (side, c1, ph), 0.06);
    // a switch box on its side with a lamp, its conduit down; rungs up the back
    l.cuboid(m, STEEL_DARK, 0.1, c0 + i - 0.14, 1.5, side - 0.1, c0 + i + 0.01, 1.9);
    plate_t(m, l, SCREEN_TEAL, c0 + i - 0.14, -1.0, (0.16, 0.22), (1.78, 1.84), 0.01);
    plate_t(m, l, GALV, c0 + i - 0.14, -1.0, (0.25, 0.29), (1.6, 1.76), 0.03);
    l.bar(m, GALV, (side / 2.0, c0 + i - 0.04, 0.05), (side / 2.0, c0 + i - 0.04, 1.5), 0.035);
    for k in 0..4 {
        let z = 1.55 + 0.26 * k as f32;
        l.cuboid(m, GALV, i - 0.06, ct - 0.12, z, i + 0.01, ct + 0.12, z + 0.03);
    }
    // the arm over the pad with its brace, and the emitter head on a yoke, looking down at the pad's middle
    let (az, reach) = (ph - 0.28, back * 0.6);
    l.bar(m, STEEL_DARK, (side - i, ct, az), (reach, ct, az), 0.16);
    l.bar(m, GALV, (side - i, ct, az - 0.62), (reach * 0.72, ct, az - 0.07), 0.06);
    for t in [ct - 0.1, ct + 0.1] {
        l.bar(m, Paint::Rubber, (side - i, t, az + 0.1), (reach - 0.1, t, az + 0.1), 0.03);
    }
    let lean = ((cs - reach) / (az - top)).atan();
    let head = Pose { l, c: Vec3::new(reach, ct, az - 0.06), q: Quat::from_rotation_y(-lean) };
    for y in [-0.27f32, 0.24] {
        head.bx(m, STEEL_DARK, (-0.07, y, -0.3), (0.07, y + 0.03, 0.1));
    }
    head.rod(m, STEEL, (0.0, 0.0, -0.1), (0.0, 0.0, -0.22), 0.16, 8);
    m.frustum(STEEL_DARK, head.p(Vec3::new(0.0, 0.0, -0.2)), head.p(Vec3::new(0.0, 0.0, -0.5)), 0.19, 0.27, 10);
    for z in [-0.27f32, -0.34, -0.41] {
        head.rod(m, GALV, (0.0, 0.0, z), (0.0, 0.0, z - 0.02), 0.19 + (-z - 0.2) * 0.267 + 0.035, 10);
    }
    head.rod(m, BEAM_CORE, (0.0, 0.0, -0.49), (0.0, 0.0, -0.52), 0.22, 10);
    beacon(m, l.p(side / 2.0, ct, ph - 0.004));
}

// ---- the drop pod (KR-101)

/// The pod's shell in the footprint `l` (its axis in the middle, the hatch's face toward +s), without the hatch: a
/// scorched heat shield, an octagonal can with a seam and a yellow band, a hatch frame with a step, thruster
/// blocks and grab rails on the quarter faces, access panels with vents on its sides, a radiator and the retro pack
/// behind, shock struts down to the shield's rim, a shoulder, a cap with its pack lid, an aerial and a beacon.
fn pod_body(m: &mut ArtMesh, l: &Local) {
    let c = (POD_R, POD_R);
    let ax = |z: f32| l.p(c.0, c.1, z);
    let r = POD_BODY_R;
    let a = r * (TAU / 16.0).cos();
    let (z0, z1) = (POD_SHIELD_H, POD_SHOULDER);
    // the shield: a dished foot and its rim, scorched; the can on it, its skirt dark from the heat
    m.frustum(POD_DARK, ax(0.0), ax(POD_SHIELD_H * 0.6), POD_R * 0.74, POD_R, 8);
    m.prism(SOOT, ax(POD_SHIELD_H * 0.6), ax(z0), POD_R, 8);
    m.prism(POD_HULL, ax(z0), ax(z1), r, 8);
    m.prism(SOOT, ax(z0 + 0.002), ax(z0 + 0.24), r + 0.008, 8);
    m.prism(STEEL_DARK, ax(1.3), ax(1.325), r + 0.007, 8);
    m.prism(Paint::CraneYellow, ax(POD_BAND.0), ax(POD_BAND.1), r + 0.035, 8);
    // the shoulder, the cap, the pack lid with its handle, an aerial and a beacon
    m.frustum(HULL_DARK, ax(z1), ax(z1 + 0.18), r, r * 0.72, 8);
    m.prism(POD_DARK, ax(z1 + 0.18), ax(POD_H - 0.06), r * 0.72, 8);
    m.prism(Paint::CraneYellow, ax(POD_H - 0.06), ax(POD_H), r * 0.42, 8);
    l.bar(m, GALV, (c.0 - 0.18, c.1, POD_H + 0.04), (c.0 + 0.18, c.1, POD_H + 0.04), 0.03);
    for s in [c.0 - 0.18, c.0 + 0.18] {
        l.bar(m, GALV, (s, c.1, POD_H - 0.01), (s, c.1, POD_H + 0.04), 0.03);
    }
    beacon(m, l.p(c.0 - 0.5, c.1 + 0.2, POD_H - 0.065));
    l.bar(m, GALV, (c.0 - 0.45, c.1 - 0.3, POD_H - 0.07), (c.0 - 0.45, c.1 - 0.3, POD_H + 0.2), 0.016);
    // each face in its own frame: x out through the face (the face's plane at `a`), y along it, z up
    let face = |k: i32| Pose { l, c: Vec3::new(c.0, c.1, 0.0), q: Quat::from_rotation_z(k as f32 * FRAC_PI_4) };
    let plate = |m: &mut ArtMesh, f: &Pose, paint: Paint, y: (f32, f32), z: (f32, f32), proud: f32| {
        f.bx(m, paint, (a - 0.006, y.0, z.0), (a + proud, y.1, z.1));
    };
    // a part that sits on a plate: its back inside the plate (`from` out of the face), never in the plate's plane
    let on = |m: &mut ArtMesh, f: &Pose, paint: Paint, y: (f32, f32), z: (f32, f32), from: f32, proud: f32| {
        f.bx(m, paint, (a + from, y.0, z.0), (a + proud, y.1, z.1));
    };
    // the shield's own flats lie this far from the axis
    let sa = POD_R * (TAU / 16.0).cos();
    // the hatch's face: the frame round the opening, the dark of the cabin in it, a step under it, a lamp over it
    let f = face(0);
    let (hw, hz) = (POD_HATCH.0 / 2.0, (POD_HINGE.2, POD_HINGE.2 + POD_HATCH.1));
    plate(m, &f, STEEL_DARK, (-hw - 0.05, -hw), (hz.0 - 0.05, hz.1 + 0.05), 0.03);
    plate(m, &f, STEEL_DARK, (hw, hw + 0.05), (hz.0 - 0.05, hz.1 + 0.05), 0.03);
    plate(m, &f, STEEL_DARK, (-hw, hw), (hz.1, hz.1 + 0.05), 0.03);
    plate(m, &f, STEEL_DARK, (-hw, hw), (hz.0 - 0.05, hz.0), 0.03);
    plate(m, &f, POD_DARK, (-hw, hw), (hz.0, hz.1), 0.004);
    f.bx(m, STEEL_DARK, (a, -hw, hz.0 - 0.13), (a + 0.2, hw, hz.0 - 0.09));
    for y in [-hw + 0.02, hw - 0.05] {
        f.bar(m, STEEL_DARK, (a, y, hz.0 - 0.3), (a + 0.18, y, hz.0 - 0.11), 0.03);
    }
    plate(m, &f, LAMP, (-0.12, 0.12), (POD_BAND.1 + 0.03, POD_BAND.1 + 0.08), 0.02);
    // the quarter faces: a thruster block with two nozzles, a grab rail, a slit window (front), a strut (all)
    for k in [1, -1, 3, -3] {
        let f = face(k);
        f.bx(m, STEEL_DARK, (a - 0.01, -0.16, 1.72), (a + 0.09, 0.16, 1.98));
        for y in [-0.08f32, 0.08] {
            m.frustum(POD_DARK, f.p(Vec3::new(a + 0.08, y, 1.85)), f.p(Vec3::new(a + 0.17, y, 1.85)), 0.035, 0.06, 6);
        }
        f.bar(m, GALV, (a + 0.06, -0.25, 0.8), (a + 0.06, -0.25, 1.55), 0.03);
        for z in [0.8f32, 1.55] {
            f.bar(m, GALV, (a - 0.005, -0.25, z), (a + 0.06, -0.25, z), 0.03);
        }
        if k.abs() == 1 {
            plate(m, &f, WINDOW, (0.0, 0.22), (1.4, 1.62), 0.008);
            plate(m, &f, STEEL_DARK, (-0.02, 0.24), (1.36, 1.4), 0.014);
            plate(m, &f, STEEL_DARK, (-0.02, 0.24), (1.62, 1.66), 0.014);
        }
        // a shock strut from the can down to the shield's rim, its sleeve dark, its rod bright
        f.bar(m, STEEL_DARK, (a - 0.01, 0.2, 0.95), (a + 0.09, 0.2, 0.62), 0.07);
        f.bar(m, GALV, (a + 0.09, 0.2, 0.62), (sa - 0.06, 0.2, z0 + 0.01), 0.04);
        f.bx(m, STEEL_DARK, (sa - 0.13, 0.12, z0), (sa - 0.01, 0.28, z0 + 0.04));
    }
    // the sides: an access panel with a vent and its latches, three marker blocks, a running lamp
    for k in [2, -2] {
        let f = face(k);
        plate(m, &f, HULL_DARK, (-0.27, 0.27), (0.68, 1.22), 0.012);
        for n in 0..4 {
            let z = 0.76 + 0.1 * n as f32;
            on(m, &f, STEEL_DARK, (-0.2, 0.12), (z, z + 0.055), 0.004, 0.024);
        }
        for z in [0.74f32, 1.12] {
            on(m, &f, GALV, (0.17, 0.23), (z, z + 0.06), 0.004, 0.03);
        }
        for (n, w) in [0.16f32, 0.1, 0.22].into_iter().enumerate() {
            let y = -0.27 + [0.0, 0.2, 0.34][n];
            plate(m, &f, POD_DARK, (y, y + w), (1.5, 1.58), 0.006);
        }
        plate(m, &f, if k > 0 { BOOM_RED } else { SCREEN_TEAL }, (-0.06, 0.06), (1.78, 1.84), 0.02);
        f.bar(m, GALV, (a + 0.06, -0.2, 2.02), (a + 0.06, 0.2, 2.02), 0.03);
        for y in [-0.2f32, 0.2] {
            f.bar(m, GALV, (a - 0.005, y, 2.02), (a + 0.06, y, 2.02), 0.03);
        }
    }
    // behind: a radiator's fins, the retro pack with its three nozzles, the umbilical's socket
    let f = face(4);
    plate(m, &f, STEEL_DARK, (-0.28, 0.28), (1.36, 2.08), 0.01);
    for n in 0..6 {
        let y = -0.25 + 0.092 * n as f32;
        on(m, &f, GALV, (y, y + 0.04), (1.4, 2.04), 0.004, 0.05);
    }
    f.bx(m, HULL_DARK, (a - 0.01, -0.3, 0.6), (a + 0.14, 0.3, 1.0));
    for y in [-0.2f32, 0.0, 0.2] {
        m.frustum(POD_DARK, f.p(Vec3::new(a + 0.07, y, 0.6)), f.p(Vec3::new(a + 0.09, y, 0.42)), 0.05, 0.085, 6);
    }
    f.rod(m, GALV, (a - 0.005, 0.0, 1.18), (a + 0.04, 0.0, 1.18), 0.07, 8);
    f.rod(m, POD_DARK, (a + 0.04, 0.0, 1.18), (a + 0.05, 0.0, 1.18), 0.045, 8);
}

/// The hatch in its hinge's frame `h` (the hinge line up z at the origin, the door along +y, outside +x): the door
/// with a raised panel, its porthole in a ring, a lever handle, two hinge knuckles and a yellow kick strip.
fn pod_hatch(m: &mut ArtMesh, h: &Pose) {
    let (w, tall) = POD_HATCH;
    h.bx(m, POD_HULL, (0.0, 0.0, 0.0), (0.05, w, tall));
    h.bx(m, HULL_DARK, (0.05, 0.06, 0.1), (0.066, w - 0.06, tall - 0.08));
    h.rod(m, STEEL_DARK, (0.04, w / 2.0, tall * 0.7), (0.08, w / 2.0, tall * 0.7), 0.17, 10);
    h.rod(m, WINDOW, (0.08, w / 2.0, tall * 0.7), (0.086, w / 2.0, tall * 0.7), 0.12, 10);
    h.bar(m, GALV, (0.09, w - 0.14, tall * 0.42), (0.09, w - 0.34, tall * 0.42), 0.035);
    h.rod(m, GALV, (0.066, w - 0.14, tall * 0.42), (0.1, w - 0.14, tall * 0.42), 0.035, 6);
    for z in [tall * 0.18, tall * 0.8] {
        h.rod(m, STEEL_DARK, (0.04, -0.012, z - 0.07), (0.04, -0.012, z + 0.07), 0.035, 6);
    }
    h.bx(m, Paint::CraneYellow, (0.066, 0.1, 0.14), (0.074, w - 0.1, 0.2));
}
