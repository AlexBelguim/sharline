//! Pieces for a wreck's decks and a salvage camp from `design/maps/KIT_REQUESTS.md`: a heap of furniture slid
//! against a wall (KR-036), a cargo net hung down a face (KR-038), a salvage lift bag (KR-070). Built to the harbour
//! props' standard. Schemas: `assets/data/kit/field.ron`.

use super::detail::chamfer;
use super::paints::*;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::ship_m::*;

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![code("furniture_heap", furniture_heap), code("cargo_net", cargo_net), code("lift_bag", lift_bag)]
}

fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

/// A thing's own frame in the footprint: where its foot's middle is (s, t, z) and how it is turned.
pub(super) struct Pose<'a> {
    pub(super) l: &'a Local,
    pub(super) c: Vec3,
    pub(super) q: Quat,
}

impl Pose<'_> {
    pub(super) fn p(&self, v: Vec3) -> Vec3 {
        let w = self.c + self.q * v;
        self.l.p(w.x, w.y, w.z)
    }

    pub(super) fn bx(&self, m: &mut ArtMesh, paint: Paint, lo: (f32, f32, f32), hi: (f32, f32, f32)) {
        let at = |x: f32, y: f32, z: f32| self.p(Vec3::new(x, y, z));
        m.hexa(
            paint,
            [
                at(lo.0, lo.1, lo.2),
                at(hi.0, lo.1, lo.2),
                at(hi.0, hi.1, lo.2),
                at(lo.0, hi.1, lo.2),
                at(lo.0, lo.1, hi.2),
                at(hi.0, lo.1, hi.2),
                at(hi.0, hi.1, hi.2),
                at(lo.0, hi.1, hi.2),
            ],
        );
    }

    /// A round bar between two points of this frame.
    pub(super) fn rod(
        &self,
        m: &mut ArtMesh,
        paint: Paint,
        a: (f32, f32, f32),
        b: (f32, f32, f32),
        r: f32,
        sides: u32,
    ) {
        m.prism(paint, self.p(Vec3::new(a.0, a.1, a.2)), self.p(Vec3::new(b.0, b.1, b.2)), r, sides);
    }

    pub(super) fn bar(&self, m: &mut ArtMesh, paint: Paint, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        m.bar(paint, self.p(Vec3::new(a.0, a.1, a.2)), self.p(Vec3::new(b.0, b.1, b.2)), w);
    }

    /// A frame hinged off this one: moved by `at`, pitched about its own y.
    pub(super) fn hinged(&self, at: (f32, f32, f32), pitch: f32) -> Pose<'_> {
        Pose { l: self.l, c: self.c + self.q * Vec3::new(at.0, at.1, at.2), q: self.q * Quat::from_rotation_y(pitch) }
    }
}

// ---- furniture heap (KR-036)

fn chair(m: &mut ArtMesh, f: &Pose, seat: Paint, frame: Paint) {
    for (x, y) in [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)] {
        f.bar(m, frame, (x, y, 0.0), (x, y, 0.44), 0.035);
    }
    f.bx(m, seat, (-0.23, -0.23, 0.42), (0.23, 0.23, 0.47));
    for y in [-0.2, 0.2] {
        f.bar(m, frame, (-0.21, y, 0.45), (-0.26, y, 0.9), 0.035);
    }
    f.bx(m, seat, (-0.275, -0.22, 0.62), (-0.235, 0.22, 0.88));
    f.bar(m, frame, (-0.2, -0.2, 0.2), (0.2, -0.2, 0.2), 0.025);
    f.bar(m, frame, (-0.2, 0.2, 0.2), (0.2, 0.2, 0.2), 0.025);
}

fn table(m: &mut ArtMesh, f: &Pose, top: Paint, frame: Paint) {
    f.bx(m, top, (-0.6, -0.4, 0.7), (0.6, 0.4, 0.745));
    for (x, y) in [(-0.52, -0.32), (0.52, -0.32), (0.52, 0.32), (-0.52, 0.32)] {
        f.bar(m, frame, (x, y, 0.0), (x, y, 0.71), 0.05);
    }
    for y in [-0.33, 0.33] {
        f.bx(m, frame, (-0.5, y - 0.015, 0.6), (0.5, y + 0.015, 0.715));
    }
    f.bx(m, frame, (-0.03, -0.31, 0.62), (0.03, 0.31, 0.71));
}

fn lounger(m: &mut ArtMesh, f: &Pose, cushion: Paint, frame: Paint) {
    f.bx(m, frame, (-0.95, -0.32, 0.25), (0.5, 0.32, 0.31));
    f.bx(m, cushion, (-0.93, -0.3, 0.3), (0.48, 0.3, 0.37));
    for (x, y) in [(-0.85, -0.28), (-0.85, 0.28), (0.35, -0.28), (0.35, 0.28)] {
        f.bar(m, frame, (x, y, 0.0), (x, y, 0.27), 0.04);
    }
    // the back rest, raised
    let b = f.hinged((0.5, 0.0, 0.27), -0.6);
    b.bx(m, frame, (0.0, -0.32, 0.0), (0.58, 0.32, 0.05));
    b.bx(m, cushion, (0.02, -0.3, 0.045), (0.56, 0.3, 0.11));
    f.bar(m, frame, (0.78, -0.3, 0.02), (0.82, -0.3, 0.42), 0.03);
    f.bar(m, frame, (0.78, 0.3, 0.02), (0.82, 0.3, 0.42), 0.03);
}

fn mattress(m: &mut ArtMesh, f: &Pose, tick: Paint, stripe: Paint) {
    f.bx(m, tick, (-0.95, -0.45, 0.0), (0.95, 0.45, 0.18));
    for x in [-0.6, -0.05, 0.5] {
        f.bx(m, stripe, (x, -0.453, 0.015), (x + 0.1, 0.453, 0.184));
    }
    f.bx(m, stripe, (-0.955, -0.455, 0.07), (0.955, 0.455, 0.11));
}

fn furniture_heap(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let kind = ctx.settings.text("kind");
    let lean = ctx.settings.flag("lean");
    let count = ctx.settings.int("count").clamp(2, 16) as u32;
    let seats = [SOCK_WHITE, CAP_BLUE, WOOD_PALE, FADED_RED, PUMP, SOCK_ORANGE];
    for i in 0..count {
        let r = |salt: u32| rnd(i, salt, ctx.seed);
        let which = match kind {
            "chairs" => 0,
            "tables" => 1,
            "loungers" => 2,
            "mattresses" => 3,
            _ => [0, 0, 1, 2, 0, 3, 0, 1][(r(1) * 8.0) as usize % 8],
        };
        // where it lies: along the heap, pushed toward the wall at +t when it leans, the later ones higher up
        let u = (i as f32 + 0.5) / count as f32;
        let across = if lean { 0.25 + 0.75 * r(2).sqrt() } else { 0.15 + 0.7 * r(2) };
        let reach = [0.45, 0.7, 0.95, 0.95][which];
        let s = (len * (0.12 + 0.76 * ((u * 5.0 + r(3)) % 1.0))).clamp(reach * 0.7, len - reach * 0.7);
        let t = (wid * across).clamp(0.4, wid - 0.35);
        let rise = if lean { across * across } else { 1.0 - (2.0 * across - 1.0).abs() };
        let room = (h - [0.9, 0.75, 0.65, 0.5][which]).max(0.1);
        let z = 0.03 + 0.004 * i as f32 + room * rise * (0.25 + 0.75 * u) * 0.85;
        // how it lies: upright, on its side, on its back, or thrown over, never quite square
        let yaw = r(4) * TAU;
        // a chair never stands: it lies on its side, its back, or thrown over
        let lie = if which == 0 { 1 + (r(5) * 3.0) as u32 % 3 } else { (r(5) * 5.0) as u32 };
        let (roll, pitch) = match lie {
            0 => (0.08 + 0.2 * r(6), 0.06 + 0.15 * r(7)),
            1 => (PI / 2.0 + 0.3 * (r(6) - 0.5), 0.1 + 0.2 * r(7)),
            2 => (0.1 * (r(6) - 0.5) + 0.05, -PI / 2.0 + 0.4 * r(7)),
            3 => (PI - 0.3 * r(6) - 0.05, 0.25 * r(7) + 0.05),
            _ => (0.9 * (r(6) - 0.5) + 0.06, 0.9 * (r(7) - 0.5) + 0.07),
        };
        // a thing on its side or on its back is lifted so it does not sink through the floor
        let up = if roll.abs() > 0.6 || pitch.abs() > 0.6 { reach * 0.45 } else { 0.0 };
        let lean_in = if lean { Quat::from_rotation_x(-0.35 * across) } else { Quat::IDENTITY };
        let q = lean_in * Quat::from_rotation_z(yaw) * Quat::from_rotation_x(roll) * Quat::from_rotation_y(pitch);
        let f = Pose { l, c: Vec3::new(s, t, z + up), q };
        let paint = seats[(r(8) * seats.len() as f32) as usize % seats.len()];
        match which {
            0 => chair(m, &f, paint, if r(9) < 0.5 { GALV } else { WOOD_DARK }),
            1 => table(m, &f, if r(9) < 0.5 { WOOD } else { WOOD_PALE }, if r(10) < 0.6 { WOOD_DARK } else { GALV }),
            2 => lounger(m, &f, paint, if r(9) < 0.5 { SOCK_WHITE } else { GALV }),
            _ => mattress(m, &f, if r(9) < 0.6 { SOCK_WHITE } else { SACK }, CAP_BLUE),
        }
    }
    // what slid with them: a rug bunched at the foot of the heap, cushions, a broken plank
    let rug = Pose { l, c: Vec3::new(len * 0.5, wid * 0.22, 0.012), q: Quat::from_rotation_z(0.12) };
    rug.bx(m, FADED_RED, (-len * 0.3, -0.3, 0.0), (len * 0.3, 0.25, 0.03));
    rug.bx(m, SACK, (-len * 0.3 + 0.08, -0.26, 0.004), (len * 0.3 - 0.08, 0.21, 0.036));
    for k in 0..3u32 {
        let r = |salt: u32| rnd(100 + k, salt, ctx.seed);
        let c = Vec3::new(len * (0.15 + 0.7 * r(1)), wid * (0.08 + 0.3 * r(2)), 0.04 + 0.01 * k as f32);
        let f = Pose { l, c, q: Quat::from_rotation_z(r(3) * TAU) * Quat::from_rotation_x(0.2 * r(4) + 0.05) };
        f.bx(m, [CAP_BLUE, SOCK_WHITE, SOCK_ORANGE][k as usize], (-0.22, -0.22, 0.0), (0.22, 0.22, 0.11));
    }
    let plank = Pose {
        l,
        c: Vec3::new(len * 0.7, wid * 0.4, 0.05),
        q: Quat::from_rotation_z(0.7) * Quat::from_rotation_y(-0.25),
    };
    plank.bx(m, WOOD_PALE, (-0.7, -0.07, 0.0), (0.7, 0.07, 0.03));
}

// ---- cargo net (KR-038)

/// A flat strand from `a` to `b`, seen from both sides of the net.
fn strand(m: &mut ArtMesh, a: Vec3, b: Vec3, face: Vec3, w: f32) {
    let d = b - a;
    if d.length_squared() < 1e-6 {
        return;
    }
    let side = d.cross(face).normalize_or_zero() * (w / 2.0);
    for n in [face, -face] {
        let lift = n * 0.004;
        m.poly(ROPE, &[a - side + lift, a + side + lift, b + side + lift, b - side + lift], n);
    }
}

fn cargo_net(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let rail = ctx.settings.flag("rail");
    let (nu, nv) = ((len / NET_MESH).round().max(2.0) as u32, (h / NET_MESH).round().max(2.0) as u32);
    let hang = wid * 0.62;
    // the knots: the net bellies off the face in its middle, its foot hangs unevenly
    let knot = |i: u32, j: u32| {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let belly = (PI * v).sin() * (0.35 + 0.65 * rnd(i, 1, ctx.seed)) * (wid * 0.5);
        let foot = if j == nv { 0.35 * rnd(i, 2, ctx.seed) } else { 0.0 };
        let pull = (PI * u).sin() * 0.12 * v;
        l.p(
            len * u + 0.05 * (rnd(i * 31 + j, 3, ctx.seed) - 0.5),
            hang - belly,
            (h - 0.1) * (1.0 - v) + 0.06 + foot - pull,
        )
    };
    let face = l.t_dir();
    // a hole torn in it, low on one side
    let (hi, hj) = (1 + (rnd(0, 4, ctx.seed) * (nu - 2) as f32) as u32, nv * 2 / 3);
    for i in 0..nu {
        for j in 0..nv {
            if (i == hi || i + 1 == hi) && (j == hj || j == hj + 1) {
                continue;
            }
            strand(m, knot(i, j), knot(i + 1, j + 1), face, 0.05);
            strand(m, knot(i + 1, j), knot(i, j + 1), face, 0.05);
        }
    }
    // the bolt rope round its edge
    for i in 0..nu {
        m.bar(ROPE, knot(i, 0), knot(i + 1, 0), 0.06);
        m.bar(ROPE, knot(i, nv), knot(i + 1, nv), 0.06);
    }
    for j in 0..nv {
        m.bar(ROPE, knot(0, j), knot(0, j + 1), 0.06);
        m.bar(ROPE, knot(nu, j), knot(nu, j + 1), 0.06);
    }
    if rail {
        // a rail it is lashed to, on brackets off the face
        m.prism(GALV, l.p(-0.15, hang, h - 0.03), l.p(len + 0.15, hang, h - 0.03), 0.04, 6);
        let brackets = (len / 2.0).ceil().max(1.0) as u32;
        for k in 0..=brackets {
            let s = len * k as f32 / brackets as f32;
            l.bar(m, STEEL_DARK, (s, hang, h - 0.03), (s, wid, h - 0.03), 0.05);
            l.bar(m, STEEL_DARK, (s, wid - 0.02, h - 0.03), (s, hang + 0.05, h - 0.3), 0.035);
            l.cuboid(m, STEEL_DARK, s - 0.07, wid - 0.02, h - 0.38, s + 0.07, wid, h + 0.05);
        }
        for i in 0..=nu {
            let s = len * i as f32 / nu as f32;
            m.prism(ROPE, l.p(s - 0.03, hang, h - 0.03), l.p(s + 0.03, hang, h - 0.03), 0.06, 6);
        }
    } else {
        // hooks on the face, a short lashing to each
        for i in 0..=nu {
            let s = len * i as f32 / nu as f32;
            l.cuboid(m, STEEL_DARK, s - 0.04, wid - 0.06, h - 0.1, s + 0.04, wid, h + 0.02);
            m.bar(ROPE, knot(i, 0), l.p(s, wid - 0.05, h - 0.04), 0.03);
        }
    }
    // floats along the foot, a buoy and a plank caught in the mesh, a loose end trailing from one corner
    for i in (0..=nu).step_by(2) {
        let p = knot(i, nv);
        let paint = if i % 4 == 0 { FADED_RED } else { SOCK_ORANGE };
        m.prism(paint, p - Vec3::Z * 0.16, p + Vec3::Z * 0.02, 0.07, 6);
    }
    let b = knot(nu / 2, nv / 2) - face * 0.16;
    m.prism(SOCK_ORANGE, b - Vec3::Z * 0.2, b + Vec3::Z * 0.12, 0.17, 8);
    m.frustum(SOCK_ORANGE, b + Vec3::Z * 0.12, b + Vec3::Z * 0.26, 0.17, 0.05, 8);
    m.prism(SOCK_WHITE, b - Vec3::Z * 0.06, b + Vec3::Z * 0.02, 0.176, 8);
    let (p0, p1) = (knot(1, nv - 2) - face * 0.07, knot(nu - 1, nv - 1) - face * 0.07);
    m.bar(WOOD_PALE, p0.lerp(p1, 0.1), p0.lerp(p1, 0.55), 0.1);
    let end = knot(nu, nv);
    m.bar(ROPE, end, end + l.s_dir() * 0.25 - Vec3::Z * end.z.min(0.9), 0.04);
}

// ---- lift bag (KR-070)

/// The bag's rings from its neck to its crown: how far up (a share of its height) and how wide (a share of its
/// radius).
const BAG: [(f32, f32); 7] =
    [(0.0, 0.14), (0.12, 0.34), (0.36, 0.86), (0.6, 1.0), (0.82, 0.9), (0.95, 0.52), (1.0, 0.12)];

fn lift_bag(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let r = len.min(wid) / 2.0 * 0.95;
    let state = ctx.settings.text("state");
    let stake = |m: &mut ArtMesh, s: f32, t: f32| {
        let out = Vec3::new(s - cs, t - ct, 0.0).normalize_or_zero() * 0.08;
        m.prism(GALV, l.p(s, t, -0.05), l.p(s + out.x, t + out.y, 0.22), 0.022, 5);
    };
    if state == "flat" {
        // let down: the skin in a low wrinkled heap, its webbing over it, the tether coiled beside it
        m.frustum(SOCK_ORANGE, l.p(cs, ct, 0.0), l.p(cs + 0.1, ct, BAG_FLAT * 0.6), r * 0.95, r * 0.6, 9);
        m.frustum(
            SOCK_ORANGE,
            l.p(cs - r * 0.3, ct + r * 0.2, 0.05),
            l.p(cs - r * 0.25, ct + r * 0.2, BAG_FLAT),
            r * 0.5,
            r * 0.2,
            7,
        );
        m.frustum(
            SOCK_WHITE,
            l.p(cs + r * 0.35, ct - r * 0.25, 0.04),
            l.p(cs + r * 0.3, ct - r * 0.2, BAG_FLAT * 0.85),
            r * 0.4,
            r * 0.14,
            7,
        );
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0 + 0.4;
            let (e, mid) = (r * 0.96, r * 0.45);
            l.bar(
                m,
                TARP_DARK,
                (cs + a.cos() * e, ct + a.sin() * e, 0.035),
                (cs + a.cos() * mid, ct + a.sin() * mid, BAG_FLAT * 0.62),
                0.07,
            );
        }
        for k in 0..3 {
            m.prism(
                ROPE,
                l.p(cs + r * 0.55, ct + r * 0.6, 0.04 * k as f32),
                l.p(cs + r * 0.55, ct + r * 0.6, 0.04 * k as f32 + 0.045),
                0.24 - 0.02 * k as f32,
                8,
            );
        }
        m.prism(GALV, l.p(cs - r * 0.7, ct - r * 0.55, 0.0), l.p(cs - r * 0.7, ct - r * 0.55, 0.05), 0.09, 6);
        m.prism(STEEL_DARK, l.p(cs - r * 0.2, ct - r * 0.75, 0.1), l.p(cs - r * 0.05, ct - r * 0.9, 0.14), 0.05, 6);
        return;
    }
    // blown up: floating on its tether over an anchor block, or sat on the ground and guyed to four stakes
    let staked = state == "staked";
    let z0 = if staked { 0.06 } else { h * BAG_FLOAT };
    let hb = if staked { h * BAG_STAKED - z0 } else { h - z0 };
    let ring = |i: usize| (z0 + hb * BAG[i].0, r * BAG[i].1);
    for i in 0..BAG.len() - 1 {
        let ((za, ra), (zb, rb)) = (ring(i), ring(i + 1));
        m.frustum(SOCK_ORANGE, l.p(cs, ct, za), l.p(cs, ct, zb), ra, rb, 10);
    }
    // a white band at its widest, a patch over the crown, the dump valve
    let (zw, rw) = ring(3);
    m.prism(SOCK_WHITE, l.p(cs, ct, zw - 0.1), l.p(cs, ct, zw + 0.1), rw * 1.012, 10);
    let (zc, _) = ring(6);
    m.prism(TARP_DARK, l.p(cs, ct, zc - 0.03), l.p(cs, ct, zc + 0.03), r * 0.2, 8);
    m.prism(STEEL_DARK, l.p(cs, ct, zc), l.p(cs, ct, zc + 0.09), 0.06, 6);
    // the webbing: five straps over the skin from the crown down to the shackle under the neck
    let hook = (cs, ct, z0 - if staked { 0.0 } else { 0.3 });
    for k in 0..5 {
        let a = TAU * (k as f32 + 0.3) / 5.0;
        let at = |i: usize| {
            let (z, rr) = ring(i);
            (cs + a.cos() * (rr + 0.025), ct + a.sin() * (rr + 0.025), z)
        };
        for i in 0..BAG.len() - 1 {
            l.bar(m, TARP_DARK, at(i), at(i + 1), 0.07);
        }
        if !staked {
            l.bar(m, TARP_DARK, at(0), hook, 0.05);
        }
        // a lifting eye where each strap crosses the band
        let (z, rr) = ring(3);
        m.prism(
            GALV,
            l.p(cs + a.cos() * (rr + 0.04), ct + a.sin() * (rr + 0.04), z - 0.2),
            l.p(cs + a.cos() * (rr + 0.09), ct + a.sin() * (rr + 0.09), z - 0.2),
            0.05,
            6,
        );
    }
    // the fill valve low on its side and its hose down to an air bottle on the ground
    let (zv, rv) = ring(1);
    let valve = (cs + rv + 0.1, ct, zv);
    m.prism(STEEL_DARK, l.p(cs + rv * 0.8, ct, zv), l.p(valve.0, valve.1, valve.2), 0.05, 6);
    let bottle = (len - 0.2, ct - 0.45, 0.14);
    l.bar(m, HOSE, valve, (valve.0 + 0.12, ct - 0.2, zv * 0.45), 0.04);
    l.bar(m, HOSE, (valve.0 + 0.12, ct - 0.2, zv * 0.45), (bottle.0, bottle.1 + 0.3, 0.16), 0.04);
    m.prism(PUMP, l.p(bottle.0, bottle.1 - 0.4, bottle.2), l.p(bottle.0, bottle.1 + 0.25, bottle.2), 0.13, 8);
    m.frustum(PUMP, l.p(bottle.0, bottle.1 + 0.25, bottle.2), l.p(bottle.0, bottle.1 + 0.34, bottle.2), 0.13, 0.05, 8);
    m.prism(STEEL_DARK, l.p(bottle.0, bottle.1 + 0.32, bottle.2), l.p(bottle.0, bottle.1 + 0.42, bottle.2), 0.04, 6);
    for dy in [-0.25, 0.1] {
        l.cuboid(m, WOOD_DARK, bottle.0 - 0.16, bottle.1 + dy, 0.0, bottle.0 + 0.16, bottle.1 + dy + 0.07, 0.05);
    }
    if staked {
        // four guys from the lifting eyes to stakes at the corners
        let (z, rr) = ring(3);
        for (s, t) in [(0.08, 0.08), (len - 0.08, 0.08), (len - 0.08, wid - 0.08), (0.08, wid - 0.08)] {
            let d = Vec3::new(s - cs, t - ct, 0.0).normalize_or_zero() * rr * 0.98;
            l.bar(m, ROPE, (cs + d.x, ct + d.y, z - 0.2), (s, t, 0.1), 0.03);
            stake(m, s, t);
        }
    } else {
        // the shackle, the tether down to a concrete anchor with its ring, a tag line trailing
        m.prism(GALV, l.p(hook.0 - 0.03, hook.1, hook.2), l.p(hook.0 + 0.03, hook.1, hook.2), 0.09, 6);
        let anchor = (cs - 0.25, ct + 0.1);
        chamfer(m, l, CONCRETE, (anchor.0 - 0.3, anchor.1 - 0.3, 0.0), (anchor.0 + 0.3, anchor.1 + 0.3, 0.3), 0.05);
        m.prism(GALV, l.p(anchor.0 - 0.025, anchor.1, 0.33), l.p(anchor.0 + 0.025, anchor.1, 0.33), 0.08, 6);
        l.cuboid(m, Paint::Hazard, anchor.0 - 0.302, anchor.1 - 0.2, 0.08, anchor.0 + 0.302, anchor.1 + 0.2, 0.2);
        l.bar(m, ROPE, (hook.0, hook.1, hook.2 - 0.05), (anchor.0, anchor.1, 0.36), 0.045);
        l.bar(m, ROPE, (hook.0, hook.1, hook.2 - 0.05), (cs + r * 0.7, ct + r * 0.6, 0.03), 0.025);
        l.bar(m, ROPE, (cs + r * 0.7, ct + r * 0.6, 0.03), (cs + r * 0.2, ct + r * 0.9, 0.03), 0.025);
    }
}
