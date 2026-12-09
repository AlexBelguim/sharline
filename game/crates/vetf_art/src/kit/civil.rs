//! SKYFOOT's requests of 2026-12-09 (`design/maps/KIT_REQUESTS.md` KR-093 to KR-096): a high-voltage lattice pylon
//! with its conductors, a sand dune, a sign on posts, a small car. Built to the harbour props' standard. Schemas:
//! `assets/data/kit/works.ron`.

use super::detail::{beacon, chamfer, grille_s, lamps_s, plate_s, plate_t, raked, tyre};
use super::paints::*;
use super::ship::Pose;
use super::{KitArt, KitBuild, KitOut};
use crate::harbour::Paint;
use crate::harbour::kit::Local;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Quat, Vec3};
use std::f32::consts::PI;
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::solids::{dune_m, pylon_m, sign_m};

pub fn pieces() -> Vec<KitArt> {
    let code = |id, f: fn(&mut KitOut, &KitCtx, &Local)| KitArt { id, build: KitBuild::Code(f) };
    vec![
        code("pylon_lattice", pylon_lattice),
        code("dune", dune),
        code("sign_board", sign_board),
        code("car", car),
        code("rock_bare", rock_bare),
    ]
}

fn rnd(i: u32, salt: u32, seed: u32) -> f32 {
    hash01(
        i as f32 * 1.37 + 0.11,
        salt as f32 * 0.71 + 0.3,
        seed ^ i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503),
    )
}

// ---- a bare desert rock (SKYFOOT, 2026-12-09)

/// A bed of harder rock showing round a lump: a thin faceted lens a little wider than the lump is at that height,
/// dipping `dip` (rising toward +s) and rolled `roll`, so it stands out of the lump as a broken ledge line.
#[allow(clippy::too_many_arguments)]
fn rock_bed(
    m: &mut ArtMesh,
    l: &Local,
    c: (f32, f32, f32),
    r: (f32, f32, f32),
    dip: f32,
    roll: f32,
    seg: usize,
    salt: u32,
) {
    use crate::harbour::props::blob;
    let mut lens = ArtMesh::default();
    blob(&mut lens, ROCK_SAND_DARK, Vec3::ZERO, Vec3::new(r.0, r.1, r.2), seg, 2, 0.1, salt);
    // the lens is built level at the origin of the piece's own axes, then turned and put in place
    let (o, sx, ty) = (l.p(0.0, 0.0, 0.0), l.s_dir(), l.t_dir());
    let frame = bevy::math::Mat4::from_cols(sx.extend(0.0), ty.extend(0.0), Vec3::Z.extend(0.0), o.extend(1.0));
    let turn = bevy::math::Mat4::from_translation(Vec3::new(c.0, c.1, c.2))
        * bevy::math::Mat4::from_quat(Quat::from_rotation_y(-dip) * Quat::from_rotation_x(roll));
    super::bake(&lens, frame * turn, m);
}

fn rock_bare(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use crate::harbour::props::blob;
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let salt = ctx.seed % 1000;
    let r = |k: u32| rnd(k, 70, ctx.seed);
    // a blob's radii (along s, up, across t) in the mesh's own axes
    let rad = |s: f32, z: f32, t: f32| (l.p(s, t, z) - l.p(0.0, 0.0, 0.0)).abs();
    // how wide a lump is at `z`, as a share of its radius (its middle at `zc`, `rz` high)
    let girth = |z: f32, zc: f32, rz: f32| (1.0 - ((z - zc) / rz).powi(2)).max(0.0).sqrt();
    if ctx.settings.text("kind") == "outcrop" {
        // one ridge of layered rock (a cuesta): its beds all dip the same way, so the back is a dip slope that
        // rises from the ground at -s to the crest, and the +s side is the steep face where the beds break off,
        // each harder bed (the dark ones) standing a little proud of the softer one under it. Two joints cut every
        // bed into three slabs, which break off at different lengths at the face, askew. The upper beds are worn
        // back from the foot of the dip slope too, each slab to its own line, so the back climbs in broken steps
        // from one bed's top to the next and its outline is not a ramp's. Fallen blocks lie at the foot.
        let n = ((h / 0.75).round() as u32).clamp(3, 6);
        let (s0, crest, lean, jut) = (len * 0.03, len * 0.7, len * 0.15, len * 0.022);
        let rise = h * 0.97;
        let tan = rise / (crest + jut - s0);
        // how deep under the dip slope each bed's top lies (hard beds are thin, soft ones thick)
        let weight = |k: u32| match k {
            0 => 0.85,
            k if k % 2 == 1 => 0.6,
            _ => 1.25,
        };
        let total: f32 = (0..n).map(weight).sum();
        let mut depth = vec![0.0f32];
        for k in 0..n {
            depth.push(depth[k as usize] + rise * weight(k) / total);
        }
        let sink = -0.03 * (h / 4.0).min(1.0);
        for k in 0..n {
            let hard = k % 2 == 1;
            let paint = if hard { ROCK_SAND_DARK } else { ROCK_SAND };
            let (d0, d1) = (depth[k as usize], depth[k as usize + 1]);
            let last = k + 1 == n;
            // the bed's top and its underside over `s`
            let top = |s: f32| (tan * (s - s0) - d0).min(h);
            let under = |s: f32| if last { sink } else { (tan * (s - s0) - d1).max(sink) };
            let ground = s0 + d0 / tan;
            let joints = [wid * (0.29 + 0.1 * r(k + 3)), wid * (0.6 + 0.1 * r(k + 4))];
            // the upper beds stand in from the sides, a hard bed a little out of the one above it
            let step = wid * (0.03 + 0.032 * (n - 1 - k) as f32) - if hard { wid * 0.02 } else { 0.0 };
            // how far up the dip slope the bed is worn back, as a share of the way to the crest
            let worn = match k {
                0 => (0.2, 0.34),
                1 => (0.05, 0.13),
                2 => (0.0, 0.04),
                _ => (0.0, 0.0),
            };
            for strip in 0..3u32 {
                let q = 11 * k + 3 * strip;
                let back = ground + (crest - ground) * (worn.0 + worn.1 * r(q + 11));
                let end = crest
                    + lean * k as f32 / n as f32
                    + jut * 1.5 * (2.0 * r(q + 12) - 1.0)
                    + if hard { jut } else { 0.0 };
                let skew = jut * 0.8 * (r(q + 16) - 0.5);
                let (e0, e1) = (end - skew, end + skew);
                let (edge, tail) = (step + wid * 0.03 * r(q + 13), step + wid * (0.08 + 0.07 * r(q + 14)));
                let (f0, f1, b0, b1) = match strip {
                    0 => (edge, joints[0], tail, joints[0]),
                    1 => (joints[0], joints[1], joints[0], joints[1]),
                    _ => (joints[1], wid - edge, joints[1], wid - tail),
                };
                let lift = h * 0.03 * (r(q + 15) - 0.5);
                // where the bed's underside comes out of the ground, for a slab that runs out at the dip's foot
                let foot = if last { back } else { (s0 + d1 / tan).max(back) };
                // a worn slab thins to a lip at its back edge, each to its own, so no two tops lie in one plane
                let lip = 0.12 + 0.3 * r(q + 17);
                let (zb, sb) = if worn.1 > 0.0 {
                    ((under(back) + (top(back) - under(back)) * lip).max(sink), back)
                } else {
                    (sink, foot.max(back + 0.02))
                };
                m.hexa(
                    paint,
                    [
                        l.p(sb, b0, under(sb).min(zb)),
                        l.p(e0 + jut * 0.6, f0, under(e0)),
                        l.p(e1 + jut * 0.6, f1, under(e1)),
                        l.p(sb, b1, under(sb).min(zb)),
                        l.p(back, b0, zb),
                        l.p(e0, f0, (top(e0) + lift).min(h)),
                        l.p(e1, f1, (top(e1) + lift).min(h)),
                        l.p(back, b1, zb),
                    ],
                );
            }
        }
        // the blocks that fell from the face: angular, tipped every way, the big ones nearest the face
        let foot = crest + lean;
        for k in 0..9u32 {
            let d = (0.5 - 0.04 * k as f32) * (0.1 * h + 0.06 * wid) * (0.8 + 0.5 * r(k + 60));
            let reach = (len * 0.97 - foot - d).max(0.0) * r(k + 61) * (0.35 + 0.09 * k as f32);
            let s = (foot + d * 0.4 + reach).min(len - d * 0.8);
            let t = wid * (0.14 + 0.72 * ((k as f32 * 0.37 + r(k + 62) * 0.2) % 1.0));
            let q = Quat::from_rotation_z(6.0 * r(k + 63))
                * Quat::from_rotation_y(0.9 * r(k + 64) - 0.3)
                * Quat::from_rotation_x(0.6 * r(k + 65));
            let block = Pose { l, c: Vec3::new(s, t, d * 0.42), q };
            block.bx(
                m,
                if k % 3 == 1 { ROCK_SAND_DARK } else { ROCK_SAND },
                (-d * 0.9, -d * 0.6, -d * 0.45),
                (d * 0.9, d * 0.6, d * 0.45),
            );
        }
    } else {
        // a boulder: one big body and a shoulder, two beds of harder rock standing out of the body
        let (zc, rz) = (h * 0.24, h * 0.68);
        blob(m, ROCK_SAND, l.p(len * 0.47, wid * 0.5, zc), rad(len * 0.44, rz, wid * 0.43), 9, 6, 0.13, salt);
        blob(
            m,
            ROCK_SAND,
            l.p(len * 0.74, wid * 0.36, h * 0.1),
            rad(len * 0.22, h * 0.38, wid * 0.26),
            7,
            4,
            0.18,
            salt + 1,
        );
        for (j, zf) in [0.36f32, 0.6].into_iter().enumerate() {
            let z = h * zf;
            let g = girth(z, zc, rz) * 1.05;
            rock_bed(
                m,
                l,
                (len * 0.47, wid * 0.5, z),
                (len * 0.44 * g, wid * 0.43 * g, h * 0.035 + 0.02),
                0.16,
                0.1 - 0.22 * j as f32,
                9,
                salt + 5 + j as u32,
            );
        }
    }
    for k in 0..5u32 {
        let (s, t) = (len * (0.08 + 0.84 * r(k + 40)), if k % 2 == 0 { wid * 0.1 } else { wid * 0.9 });
        let d = 0.12 + 0.14 * r(k + 50);
        blob(
            m,
            if k % 2 == 0 { ROCK_SAND_DARK } else { ROCK_SAND },
            l.p(s, t, d * 0.3),
            rad(d, d * 0.7, d * 0.8),
            5,
            3,
            0.2,
            salt + 9 + k,
        );
    }
}

// ---- lattice pylon (KR-093)

/// The tower's bays from `z0` to `z1` in the frame `f`, whose origin is the tower's axis at height `zoff`: four
/// legs, a ring at each bay's top, one diagonal a face turning about.
fn lattice(m: &mut ArtMesh, f: &Pose, size: [f32; 3], z: (f32, f32), bays: u32, zoff: f32, leg: f32) {
    let corner = |hx: f32, hy: f32, i: usize| [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)][i % 4];
    for b in 0..bays {
        let (za, zb) = (z.0 + (z.1 - z.0) * b as f32 / bays as f32, z.0 + (z.1 - z.0) * (b + 1) as f32 / bays as f32);
        let ((ax, ay), (bx, by)) = (pylon_m::half(size, za), pylon_m::half(size, zb));
        for i in 0..4 {
            let (pa, pb) = (corner(ax, ay, i), corner(bx, by, i));
            let (qa, qb) = (corner(ax, ay, i + 1), corner(bx, by, i + 1));
            f.bar(m, GALV, (pa.0, pa.1, za - zoff), (pb.0, pb.1, zb - zoff), leg);
            f.bar(m, STEEL, (pb.0, pb.1, zb - zoff - 0.06), (qb.0, qb.1, zb - zoff - 0.06), leg * 0.5);
            let (from, to) = if (b as usize + i) % 2 == 0 { (pa, qb) } else { (qa, pb) };
            f.bar(m, STEEL, (from.0, from.1, za - zoff + 0.1), (to.0, to.1, zb - zoff - 0.14), leg * 0.45);
        }
    }
}

/// The tower's head in the frame `f`: three pairs of cross-arms with their insulator strings, the peak. Returns
/// where the conductors hang (the six strings' feet, then the peak), in the frame's own measures.
fn head(m: &mut ArtMesh, f: &Pose, size: [f32; 3], zoff: f32) -> Vec<(f32, f32, f32)> {
    use pylon_m::*;
    let [_, wid, h] = size;
    let mut hang = Vec::new();
    for (k, (level, reach)) in ARMS.into_iter().enumerate() {
        let z = h * level - zoff;
        for sg in [-1.0f32, 1.0] {
            let tip = (0.0, sg * wid * reach, z);
            for x in [-TOP_HALF, TOP_HALF] {
                f.bar(m, GALV, (x, sg * TOP_HALF, z), tip, 0.12);
                f.bar(m, STEEL, (x, sg * TOP_HALF, z + ARM_RISE), tip, 0.08);
            }
            f.bar(
                m,
                STEEL,
                (0.0, sg * (TOP_HALF + (wid * reach - TOP_HALF) * 0.5), z),
                (0.0, sg * TOP_HALF, z + ARM_RISE * 0.5),
                0.07,
            );
            // the string: a dark rod with three discs, a clamp at its foot
            f.rod(m, STEEL_DARK, (tip.0, tip.1, z - STRING), tip, 0.035, 5);
            for d in [0.35, 0.75, 1.15] {
                m.frustum(
                    SOCK_WHITE,
                    f.p(Vec3::new(tip.0, tip.1, z - d - 0.12)),
                    f.p(Vec3::new(tip.0, tip.1, z - d + 0.04)),
                    0.2,
                    0.07,
                    7,
                );
            }
            f.bx(m, STEEL_DARK, (-0.14, tip.1 - 0.05, z - STRING - 0.07), (0.14, tip.1 + 0.05, z - STRING + 0.02));
            hang.push((0.0, tip.1, z - STRING - 0.05));
            if k == 1 && sg > 0.0 {
                // a marker ball's bracket on the long arm
                f.bx(m, BOOM_RED, (-0.2, tip.1 - 0.6, z + 0.06), (0.2, tip.1 - 0.2, z + 0.34));
            }
        }
    }
    let (top, apex) = (h * BODY_TOP - zoff, h - zoff);
    for (x, y) in [(-TOP_HALF, -TOP_HALF), (TOP_HALF, -TOP_HALF), (TOP_HALF, TOP_HALF), (-TOP_HALF, TOP_HALF)] {
        f.bar(m, GALV, (x, y, top), (0.0, 0.0, apex - 0.1), 0.1);
    }
    f.bx(m, STEEL_DARK, (-0.12, -0.12, apex - 0.16), (0.12, 0.12, apex));
    hang.push((0.0, 0.0, apex - 0.05));
    hang
}

fn pylon_lattice(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    use pylon_m::*;
    let m = &mut out.mesh;
    let size = ctx.size;
    let [len, wid, h] = size;
    let (cs, ct) = (len / 2.0, wid / 2.0);
    let down = ctx.settings.text("state") == "down";
    let wires = ctx.settings.num("wires_m");
    let stand = Pose { l, c: Vec3::new(cs, ct, 0.0), q: Quat::IDENTITY };
    // the four footings, the legs' shoes
    let (fx, fy) = half(size, 0.0);
    for (x, y) in [(-fx, -fy), (fx, -fy), (fx, fy), (-fx, fy)] {
        chamfer(m, l, CONCRETE, (cs + x - 0.5, ct + y - 0.5, -0.05), (cs + x + 0.5, ct + y + 0.5, 0.4), 0.1);
        stand.bx(m, STEEL_DARK, (x - 0.24, y - 0.24, 0.4), (x + 0.24, y + 0.24, 0.47));
    }
    let hinge = h * HINGE;
    let waist = h * WAIST;
    let low_bays = 5;
    let hang: Vec<Vec3> = if down {
        // the stub still standing, its legs torn off above the second bay; the rest lying along +s
        lattice(m, &stand, size, (0.4, hinge), 2, 0.0, 0.2);
        let (hx, hy) = half(size, hinge);
        for (k, (x, y)) in [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)].into_iter().enumerate() {
            let r = rnd(k as u32, 3, ctx.seed);
            stand.bar(m, GALV, (x, y, hinge), (x + 0.5 + 0.5 * r, y * 0.9, hinge + 0.7 + 0.8 * r), 0.18);
        }
        let lie = Pose { l, c: Vec3::new(cs + hx * 0.6, ct, hinge), q: Quat::from_rotation_y(fall(h)) };
        lattice(m, &lie, size, (hinge + 0.8, waist), low_bays - 2, hinge, 0.2);
        lattice(m, &lie, size, (waist, h * BODY_TOP), 4, hinge, 0.14);
        head(m, &lie, size, hinge).into_iter().map(|p| lie.p(Vec3::new(p.0, p.1, p.2))).collect()
    } else {
        lattice(m, &stand, size, (0.4, waist), low_bays, 0.0, 0.2);
        lattice(m, &stand, size, (waist, h * BODY_TOP), 4, 0.0, 0.14);
        let hang = head(m, &stand, size, 0.0);
        beacon(m, l.p(cs, ct, h - 0.005));
        hang.into_iter().map(|p| stand.p(Vec3::new(p.0, p.1, p.2))).collect()
    };
    // the anti-climb guard round the stub: a collar of spikes, a hazard plate and a number on the -t face
    let zg = (h * 0.11).min(hinge - 0.3);
    let (gx, gy) = half(size, zg);
    for i in 0..4 {
        let c = [(-gx, -gy), (gx, -gy), (gx, gy), (-gx, gy)];
        let (a, b) = (c[i], c[(i + 1) % 4]);
        stand.bar(m, STEEL_DARK, (a.0, a.1, zg), (b.0, b.1, zg), 0.1);
        for k in 1..6 {
            let u = k as f32 / 6.0;
            let (x, y) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
            let n = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][i];
            stand.bar(m, STEEL_DARK, (x, y, zg), (x + n.0 * 0.45, y + n.1 * 0.45, zg - 0.3), 0.04);
        }
    }
    stand.bx(m, Paint::Hazard, (-0.5, -gy - 0.09, zg - 1.3), (0.5, -gy - 0.05, zg - 0.6));
    stand.bx(m, STEEL_DARK, (-0.3, -gy - 0.1, zg - 1.12), (0.3, -gy - 0.04, zg - 0.78));
    stand.bx(m, SOCK_WHITE, (0.65, -gy - 0.085, zg - 1.2), (1.05, -gy - 0.05, zg - 0.85));
    if wires > 1.0 {
        // the conductors to the next tower along +s: a catenary each, or lying slack on the ground
        let sag = ctx.settings.num("sag_m");
        let away = l.p(1.0, 0.0, 0.0) - l.p(0.0, 0.0, 0.0);
        let up = l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0);
        let side = l.p(0.0, 1.0, 0.0) - l.p(0.0, 0.0, 0.0);
        let ground = l.p(0.0, 0.0, 0.0).dot(up);
        for (k, a) in hang.iter().enumerate() {
            let n = 8;
            let at = |j: u32| {
                let u = j as f32 / n as f32;
                if down {
                    // from where the fallen arm lies, along the ground, wandering a little
                    let wob = (rnd(k as u32 * 9 + j, 5, ctx.seed) - 0.5) * 1.6;
                    let p = *a + away * (wires * u) + side * wob * (u * PI).sin();
                    p - up * ((p.dot(up) - ground - 0.06) * (u * 3.0).min(1.0))
                } else {
                    *a + away * (wires * u) - up * (sag * 4.0 * u * (1.0 - u))
                }
            };
            for j in 0..n {
                m.bar(WIRE, at(j), at(j + 1), if k == 6 { 0.05 } else { 0.07 });
            }
        }
    }
}

// ---- dune (KR-094)

fn dune(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, _] = ctx.size;
    let kind = ctx.settings.text("kind");
    let (nx, ny) = (((len / 1.1).round() as usize).clamp(8, 16), ((wid / 1.1).round() as usize).clamp(6, 12));
    let up = l.p(0.0, 0.0, 1.0) - l.p(0.0, 0.0, 0.0);
    let at = |i: usize, j: usize| {
        let (s, t) = (len * i as f32 / nx as f32, wid * j as f32 / ny as f32);
        // a little unevenness, none at the rim
        let z = dune_m::height(kind, ctx.size, s, t);
        let rough = if z > 0.05 { 0.06 * (rnd((i * 31 + j) as u32, 1, ctx.seed) - 0.5) } else { 0.0 };
        l.p(s, t, z + rough - 0.03)
    };
    for i in 0..nx {
        for j in 0..ny {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            for tri in [[a, b, c], [a, c, d]] {
                let mut n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                if n.dot(up) < 0.0 {
                    n = -n;
                }
                // the slip face and whatever else is steep lies in shade
                let paint = if n.dot(up) < 0.86 { SAND_SHADE } else { SAND };
                m.poly(paint, &tri, n);
            }
        }
    }
    // wind ripples across the windward slope, a few stones and a dead bush caught at its foot
    for k in 0..5u32 {
        let s = len * (0.12 + 0.1 * k as f32);
        for j in 1..ny - 1 {
            let (t0, t1) = (wid * j as f32 / ny as f32, wid * (j + 1) as f32 / ny as f32);
            let (z0, z1) = (dune_m::height(kind, ctx.size, s, t0), dune_m::height(kind, ctx.size, s, t1));
            if z0 > 0.12 && z1 > 0.12 {
                l.bar(m, SAND_SHADE, (s, t0, z0 + 0.03), (s, t1, z1 + 0.03), 0.07);
            }
        }
    }
    for k in 0..4u32 {
        let r = |salt: u32| rnd(k, salt + 10, ctx.seed);
        let (s, t) = (len * (0.05 + 0.2 * r(1)), wid * (0.2 + 0.6 * r(2)));
        let z = dune_m::height(kind, ctx.size, s, t);
        let f =
            Pose { l, c: Vec3::new(s, t, z), q: Quat::from_rotation_z(r(3) * 3.0) * Quat::from_rotation_x(0.3 * r(4)) };
        f.bx(m, GRAVEL_DARK, (-0.16, -0.12, -0.05), (0.16, 0.12, 0.1 + 0.08 * r(5)));
    }
    let (s, t) = (len * 0.2, wid * 0.72);
    let z = dune_m::height(kind, ctx.size, s, t);
    for k in 0..5 {
        let a = k as f32 * 1.3;
        l.bar(m, NEEDLE_DEAD, (s, t, z), (s + a.cos() * 0.3, t + a.sin() * 0.3, z + 0.35 + 0.05 * k as f32), 0.03);
    }
}

// ---- sign board (KR-095)

/// The seven bars of a glyph, as a mask: top, upper left, upper right, middle, lower left, lower right, bottom.
fn glyph_mask(c: char) -> u8 {
    match c {
        '0' => 0b1110111,
        '1' => 0b0010010,
        '2' => 0b1011101,
        '3' => 0b1011011,
        '4' => 0b0111010,
        '5' => 0b1101011,
        '6' => 0b1101111,
        '7' => 0b1010010,
        '8' => 0b1111111,
        '9' => 0b1111011,
        'A' => 0b1111110,
        'C' => 0b1100101,
        'E' => 0b1101101,
        'F' => 0b1101100,
        'H' => 0b0111110,
        'L' => 0b0100101,
        'P' => 0b1111100,
        'U' => 0b0110111,
        '-' => 0b0001000,
        _ => 0,
    }
}

/// `text` in bars on a face looking along -t at `t`, from `(s, z)`, each glyph `w` wide and `g` high.
fn glyphs(m: &mut ArtMesh, l: &Local, paint: Paint, text: &str, at: (f32, f32, f32), w: f32, g: f32) {
    let (s0, t, z0) = at;
    let b = (g * 0.14).max(0.012);
    for (k, c) in text.chars().enumerate() {
        let mask = glyph_mask(c.to_ascii_uppercase());
        let s = s0 + k as f32 * w * 1.35;
        let bars = [
            (0.0, g - b, w, g),
            (0.0, g / 2.0, b, g),
            (w - b, g / 2.0, w, g),
            (0.0, g / 2.0 - b / 2.0, w, g / 2.0 + b / 2.0),
            (0.0, 0.0, b, g / 2.0),
            (w - b, 0.0, w, g / 2.0),
            (0.0, 0.0, w, b),
        ];
        for (i, (a0, c0, a1, c1)) in bars.into_iter().enumerate() {
            if mask & (1 << (6 - i)) != 0 {
                l.cuboid(m, paint, s + a0, t - 0.009, z0 + c0, s + a1, t + 0.004, z0 + c1);
            }
        }
    }
}

/// The sign's words: the piece's own `text`, or a block letter and a number from its seed.
fn sign_text(ctx: &KitCtx) -> String {
    let own = ctx.settings.text("text");
    if !own.is_empty() {
        return own.to_string();
    }
    let letter = ['A', 'C', 'E', 'F', 'H', 'L', 'P', 'U'][(rnd(1, 1, ctx.seed) * 8.0) as usize % 8];
    format!("{letter}-{:02}", 1 + (rnd(2, 2, ctx.seed) * 48.0) as u32)
}

fn sign_board(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let kind = ctx.settings.text("kind");
    let (z0, z1, posts) = sign_m::board(kind);
    let (z0, z1) = (h * z0, h * z1);
    let text = sign_text(ctx);
    let face = ct - 0.03;
    // the posts on their base plates
    let at: Vec<f32> = if posts == 1 { vec![len / 2.0] } else { vec![sign_m::POST + 0.02, len - sign_m::POST - 0.02] };
    for &s in &at {
        l.cuboid(m, STEEL_DARK, s - 0.16, ct - 0.16, 0.0, s + 0.16, ct + 0.16, 0.03);
        for (ds, dt) in [(-0.11, -0.11), (0.11, -0.11), (0.11, 0.11), (-0.11, 0.11)] {
            m.prism(GALV, l.p(s + ds, ct + dt, 0.025), l.p(s + ds, ct + dt, 0.06), 0.025, 5);
        }
        let post = if kind == "map_board" { WOOD_DARK } else { GALV };
        l.cuboid(
            m,
            post,
            s - sign_m::POST,
            ct - sign_m::POST + 0.03,
            0.02,
            s + sign_m::POST,
            ct + sign_m::POST + 0.03,
            z1 - 0.02,
        );
        // two clamps behind the board
        for z in [z0 + (z1 - z0) * 0.2, z0 + (z1 - z0) * 0.8] {
            l.cuboid(
                m,
                STEEL_DARK,
                s - sign_m::POST - 0.03,
                ct - 0.012,
                z - 0.03,
                s + sign_m::POST + 0.03,
                ct + sign_m::POST + 0.05,
                z + 0.03,
            );
        }
    }
    match kind {
        "map_board" => {
            // a framed board under a little roof: a header with the district's number, the map in blocks with
            // its roads, a red mark where you stand, a legend down its side
            l.cuboid(m, WOOD_DARK, 0.0, face - 0.02, z0, len, face + 0.05, z1 - 0.12);
            l.cuboid(m, SOCK_WHITE, 0.07, face - 0.026, z0 + 0.07, len - 0.07, face + 0.02, z1 - 0.19);
            raked(m, l, WOOD, (-0.14, ct - 0.34, z1 - 0.1), (len + 0.14, ct + 0.34, z1 - 0.04), 0.04, 0.04);
            l.cuboid(m, RUST_DARK, -0.12, ct - 0.2, z1 - 0.045, len + 0.12, ct + 0.2, z1);
            let (a, b, top, foot) = (0.12, len - 0.12, z1 - 0.24, z0 + 0.12);
            l.cuboid(m, CAP_BLUE, a, face - 0.03, top - 0.22, b, face + 0.01, top);
            glyphs(m, l, SOCK_WHITE, &text, (a + 0.08, face - 0.03, top - 0.18), 0.07, 0.14);
            let map_r = b - (b - a) * 0.26;
            let paints = [CRATE_GREEN, SAND, CAP_BLUE, FADED_RED, SAND_SHADE, RENDER];
            let (cols, rows) = (4, 3);
            for i in 0..cols {
                for j in 0..rows {
                    let r = |salt: u32| rnd((i * 5 + j) as u32, salt + 30, ctx.seed);
                    let (s0, s1) =
                        (a + (map_r - a) * i as f32 / cols as f32, a + (map_r - a) * (i + 1) as f32 / cols as f32);
                    let (c0, c1) = (
                        foot + (top - 0.28 - foot) * j as f32 / rows as f32,
                        foot + (top - 0.28 - foot) * (j + 1) as f32 / rows as f32,
                    );
                    let paint = paints[(r(1) * 6.0) as usize % 6];
                    l.cuboid(
                        m,
                        paint,
                        s0 + 0.03,
                        face - 0.032,
                        c0 + 0.03,
                        s1 - 0.03 - 0.06 * r(2),
                        face + 0.012,
                        c1 - 0.03 - 0.05 * r(3),
                    );
                }
            }
            let (mi, mj) = (
                (rnd(7, 7, ctx.seed) * cols as f32) as usize % cols,
                (rnd(8, 8, ctx.seed) * rows as f32) as usize % rows,
            );
            let (ms, mz) = (
                a + (map_r - a) * (mi as f32 + 0.5) / cols as f32,
                foot + (top - 0.28 - foot) * (mj as f32 + 0.5) / rows as f32,
            );
            m.prism(BOOM_RED, l.p(ms, face - 0.045, mz), l.p(ms, face, mz), 0.05, 8);
            for k in 0..5 {
                let z = top - 0.34 - 0.16 * k as f32;
                if z > foot + 0.05 {
                    l.cuboid(
                        m,
                        paints[k % 6],
                        map_r + 0.06,
                        face - 0.031,
                        z - 0.03,
                        map_r + 0.14,
                        face + 0.011,
                        z + 0.03,
                    );
                    l.cuboid(m, STEEL_DARK, map_r + 0.18, face - 0.03, z - 0.012, b - 0.03, face + 0.01, z + 0.012);
                }
            }
        }
        "direction" => {
            // three blades, each pointing one way, with a number and two lines of words in bars
            let blade = (z1 - z0) / 3.0;
            for k in 0..3u32 {
                let (c0, c1) = (z0 + blade * k as f32 + 0.05, z0 + blade * (k + 1) as f32 - 0.05);
                let right = (k + ctx.seed % 2) % 2 == 0;
                let paint = [CRATE_GREEN, CAP_BLUE, RUST_DARK][k as usize];
                let (a, b) = if right { (0.0, len - 0.35) } else { (0.35, len) };
                l.cuboid(m, paint, a, face - 0.02, c0, b, face + 0.03, c1);
                // the point
                let (tip, base) = if right { (len, b) } else { (0.0, a) };
                let mid = (c0 + c1) / 2.0;
                m.hexa(
                    paint,
                    [
                        l.p(base.min(tip), face - 0.02, if right { c0 } else { mid - 0.01 }),
                        l.p(base.max(tip), face - 0.02, if right { mid - 0.01 } else { c0 }),
                        l.p(base.max(tip), face + 0.03, if right { mid - 0.01 } else { c0 }),
                        l.p(base.min(tip), face + 0.03, if right { c0 } else { mid - 0.01 }),
                        l.p(base.min(tip), face - 0.02, if right { c1 } else { mid + 0.01 }),
                        l.p(base.max(tip), face - 0.02, if right { mid + 0.01 } else { c1 }),
                        l.p(base.max(tip), face + 0.03, if right { mid + 0.01 } else { c1 }),
                        l.p(base.min(tip), face + 0.03, if right { c1 } else { mid + 0.01 }),
                    ],
                );
                l.cuboid(m, SOCK_WHITE, a + 0.04, face - 0.026, c0 + 0.03, b - 0.04, face + 0.024, c0 + 0.05);
                l.cuboid(m, SOCK_WHITE, a + 0.04, face - 0.026, c1 - 0.05, b - 0.04, face + 0.024, c1 - 0.03);
                let num = format!("{}", 1 + (rnd(k, 40, ctx.seed) * 38.0) as u32);
                let g = (c1 - c0) * 0.5;
                glyphs(
                    m,
                    l,
                    SOCK_WHITE,
                    &num,
                    (if right { b - 0.2 - g * 0.9 } else { a + 0.12 }, face - 0.02, c0 + g * 0.5),
                    g * 0.42,
                    g,
                );
                let (w0, w1) = if right { (a + 0.15, b - 0.5 - g) } else { (a + 0.5 + g, b - 0.15) };
                for (j, z) in [(0u32, mid + g * 0.18), (1, mid - g * 0.3)] {
                    let short = (w1 - w0) * 0.3 * rnd(k * 3 + j, 41, ctx.seed);
                    l.cuboid(m, SOCK_WHITE, w0, face - 0.028, z - 0.03, w1 - short, face + 0.022, z + 0.03);
                }
            }
        }
        _ => {
            // a block number: a blue plate with a white rim, the block's letter and number, a strip under it
            l.cuboid(m, CAP_BLUE, 0.0, face - 0.02, z0, len, face + 0.02, z1);
            for (c0, c1) in [(z0 + 0.03, z0 + 0.055), (z1 - 0.055, z1 - 0.03)] {
                l.cuboid(m, SOCK_WHITE, 0.03, face - 0.026, c0, len - 0.03, face + 0.014, c1);
            }
            for (a, b) in [(0.03, 0.055), (len - 0.055, len - 0.03)] {
                l.cuboid(m, SOCK_WHITE, a, face - 0.025, z0 + 0.055, b, face + 0.013, z1 - 0.055);
            }
            let g = (z1 - z0) * 0.52;
            let w = (len - 0.3) / (text.chars().count().max(1) as f32 * 1.35);
            glyphs(m, l, SOCK_WHITE, &text, (0.15, face - 0.02, z0 + (z1 - z0) * 0.3), w.min(g * 0.6), g);
            l.cuboid(m, STEEL_DARK, len * 0.2, face - 0.028, z0 + 0.09, len * 0.8, face + 0.012, z0 + 0.12);
            l.cuboid(m, GALV, len / 2.0 - 0.1, ct - 0.1, z1 - 0.025, len / 2.0 + 0.1, ct + 0.14, z1 + 0.012);
        }
    }
}

// ---- a small car (KR-096)

fn car(out: &mut KitOut, ctx: &KitCtx, l: &Local) {
    let m = &mut out.mesh;
    let [len, wid, h] = ctx.size;
    let ct = wid / 2.0;
    let hatch = ctx.settings.text("kind") == "hatch";
    let wrecked = ctx.settings.flag("wrecked");
    let open = ctx.settings.flag("doors_open");
    let buried = ctx.settings.num("buried").clamp(0.0, 1.0);
    let colours = [SOCK_WHITE, FADED_RED, CAP_BLUE, CRATE_GREEN, SAND_SHADE, STEEL];
    let paint = colours[ctx.settings.int("colour").clamp(0, 5) as usize];
    let body = if wrecked { RUST } else { paint };
    let glass = if wrecked { SCORCH } else { WINDOW };
    let r = (h * 0.21).min(0.32);
    let (tub, belt, roof) = (h * 0.42, h * 0.58, h);
    let floor = if wrecked { 0.12 } else { r * 0.8 };
    let (ax0, ax1) = (len * 0.19, len * 0.8);
    // the cabin's ends at the belt and how far its glass leans in at each
    let (c0, c1) = if hatch { (len * 0.04, len * 0.66) } else { (len * 0.24, len * 0.68) };
    let (back, front) = if hatch { (len * 0.07, len * 0.11) } else { (len * 0.09, len * 0.11) };
    // the tub, the shoulder over it tapering to the nose and the tail, a dark sill, the bumpers
    l.cuboid(m, body, 0.0, 0.0, floor, len, wid, tub);
    raked(m, l, body, (0.004, 0.02, tub), (len - 0.004, wid - 0.02, belt), len * 0.02, len * 0.035);
    for (t, sg) in [(0.0, -1.0f32), (wid, 1.0)] {
        plate_t(m, l, STEEL_DARK, t, sg, (ax0 + r + 0.08, ax1 - r - 0.08), (floor + 0.01, floor + 0.09), 0.012);
        // the arches round the wheels
        for s in [ax0, ax1] {
            plate_t(
                m,
                l,
                STEEL_DARK,
                t,
                sg,
                (s - r - 0.07, s + r + 0.07),
                (floor + 0.012, (2.0 * r + 0.07).min(tub - 0.02)),
                0.008,
            );
        }
    }
    for (s, sg) in [(0.0, -1.0f32), (len, 1.0)] {
        let (a, b) = (s - sg * 0.05, s + sg * 0.06);
        l.cuboid(m, STEEL_DARK, a.min(b), 0.05, floor + 0.02, a.max(b), wid - 0.05, floor + 0.16);
        plate_s(
            m,
            l,
            SOCK_WHITE,
            s + sg * 0.06,
            sg,
            (ct - wid * 0.13, ct + wid * 0.13),
            (floor + 0.045, floor + 0.135),
            0.008,
        );
    }
    let lamp_z = (floor + 0.2, tub - 0.03);
    grille_s(m, l, len, 1.0, (ct - wid * 0.22, ct + wid * 0.22), lamp_z, 3);
    lamps_s(m, l, if wrecked { STEEL_DARK } else { LAMP }, len, 1.0, &[wid * 0.14, wid * 0.86], wid * 0.16, lamp_z);
    lamps_s(
        m,
        l,
        if wrecked { RUST_DARK } else { Paint::TailRed },
        0.0,
        -1.0,
        &[wid * 0.13, wid * 0.87],
        wid * 0.15,
        lamp_z,
    );
    plate_s(m, l, STEEL_DARK, 0.0, -1.0, (wid * 0.3, wid * 0.7), (tub - 0.07, tub - 0.04), 0.012);
    // the cabin: glass set in behind its pillars, a roof that overhangs it
    raked(m, l, glass, (c0 + 0.02, 0.075, belt - 0.02), (c1 - 0.02, wid - 0.075, roof - 0.05), back, front);
    chamfer(m, l, body, (c0 + back - 0.06, 0.05, roof - 0.07), (c1 - front + 0.06, wid - 0.05, roof), 0.035);
    let mid = (c0 + back + c1 - front) / 2.0 + if hatch { len * 0.06 } else { 0.0 };
    for t in [0.09, wid - 0.09] {
        l.bar(m, body, (c1 - 0.045, t, belt - 0.02), (c1 - front + 0.01, t, roof - 0.04), 0.075);
        l.bar(m, body, (c0 + 0.045, t, belt - 0.02), (c0 + back - 0.01, t, roof - 0.04), 0.085);
    }
    for t in [0.052, wid - 0.112] {
        l.cuboid(m, body, mid - 0.04, t, belt - 0.015, mid + 0.04, t + 0.06, roof - 0.045);
        if hatch {
            let s = c0 + back + (mid - c0 - back) * 0.45;
            l.cuboid(m, body, s - 0.035, t, belt - 0.015, s + 0.035, t + 0.06, roof - 0.045);
        }
    }
    // the doors: seams, handles, a mirror each side; open, the front pair stand out and the way in is dark
    let hinge = c1 - len * 0.035;
    let door = (hinge - mid - 0.03).max(0.5);
    for (t, sg) in [(0.0, -1.0f32), (wid, 1.0)] {
        for s in [hinge, mid, c0 + back * 0.6 + 0.12] {
            plate_t(m, l, STEEL_DARK, t, sg, (s - 0.01, s + 0.01), (floor + 0.12, belt - 0.04), 0.006);
        }
        plate_t(m, l, STEEL, t, sg, (mid - 0.26, mid - 0.12), (belt - 0.14, belt - 0.1), 0.02);
        if !open {
            plate_t(m, l, STEEL, t, sg, (mid + 0.1, mid + 0.24), (belt - 0.14, belt - 0.1), 0.02);
        }
        let (ms, mz, mt) = (c1 - 0.02, belt + 0.02, t + sg * wid * 0.07);
        l.bar(m, STEEL_DARK, (ms, t - sg * 0.04, mz), (ms + 0.03, mt, mz + 0.03), 0.03);
        l.cuboid(m, body, ms, mt - 0.05, mz - 0.03, ms + 0.05, mt + 0.05, mz + 0.1);
        if open {
            plate_t(m, l, SCORCH, t, sg, (mid + 0.03, hinge - 0.03), (floor + 0.14, belt - 0.05), 0.004);
            let swing = if sg < 0.0 { PI + 1.05 } else { PI - 1.05 };
            let f = Pose { l, c: Vec3::new(hinge, t + sg * 0.02, 0.0), q: Quat::from_rotation_z(swing) };
            f.bx(m, body, (0.02, -0.03, floor + 0.12), (door, 0.03, belt - 0.03));
            f.bx(m, STEEL_DARK, (0.08, -sg * 0.045, floor + 0.2), (door - 0.08, -sg * 0.03, belt - 0.12));
            f.bar(m, body, (0.04, 0.0, belt - 0.03), (0.04 + front * 0.75, 0.0, roof - 0.07), 0.05);
            f.bar(m, body, (door - 0.03, 0.0, belt - 0.03), (door - 0.03, 0.0, roof - 0.07), 0.05);
            f.bar(m, body, (0.04 + front * 0.75, 0.0, roof - 0.07), (door - 0.03, 0.0, roof - 0.07), 0.05);
        }
    }
    // the wheels: a wreck stands on two bare hubs
    for (k, (s, t0, t1)) in
        [(ax0, 0.02, 0.2), (ax0, wid - 0.2, wid - 0.02), (ax1, 0.02, 0.2), (ax1, wid - 0.2, wid - 0.02)]
            .into_iter()
            .enumerate()
    {
        if wrecked && (k == 1 || k == 2) {
            l.drum(m, RUST_DARK, s, r * 0.55, t0 + 0.04, t1 - 0.04, r * 0.5, 8);
        } else if wrecked {
            l.drum(m, TYRE, s, r * 0.8, t0, t1, r * 0.8, 10);
            l.drum(m, RUST_DARK, s, r * 0.8, t0 - 0.008, t1 + 0.008, r * 0.4, 8);
        } else {
            tyre(m, l, s, r, t0, t1, ct);
        }
    }
    if wrecked {
        // the bonnet thrown up, the engine bay black under it, soot up the screen pillars, a patch of old paint
        l.cuboid(m, SCORCH, c1 + 0.06, 0.12, belt - 0.02, len - len * 0.07, wid - 0.12, belt + 0.004);
        let f = Pose { l, c: Vec3::new(c1 + 0.03, ct, belt + 0.01), q: Quat::from_rotation_y(-0.95) };
        f.bx(m, body, (0.0, -wid / 2.0 + 0.1, 0.0), (len - c1 - len * 0.08, wid / 2.0 - 0.1, 0.03));
        f.bx(m, RUST_DARK, (0.06, -wid / 2.0 + 0.16, -0.012), (len - c1 - len * 0.1, wid / 2.0 - 0.16, 0.004));
        l.bar(m, STEEL_DARK, (len - len * 0.1, ct + 0.3, belt), (c1 + 0.45, ct + 0.3, belt + 0.55), 0.025);
        for (t, sg) in [(0.0, -1.0f32), (wid, 1.0)] {
            plate_t(m, l, paint, t, sg, (len * 0.3, len * 0.42), (floor + 0.2, tub - 0.02), 0.004);
            plate_t(m, l, SCORCH, t, sg, (c1 - 0.3, len - 0.25), (tub + 0.02, belt - 0.02), 0.005);
        }
    } else {
        // wipers, an aerial, an exhaust
        for t in [ct - wid * 0.25, ct + wid * 0.08] {
            l.bar(
                m,
                STEEL_DARK,
                (c1 + 0.0, t, belt + 0.01),
                (c1 - front * 0.4, t + wid * 0.12, belt + (roof - belt) * 0.42),
                0.02,
            );
        }
        l.bar(
            m,
            STEEL_DARK,
            (c0 + back + 0.1, wid - 0.2, roof - 0.01),
            (c0 + back - 0.05, wid - 0.2, roof + h * 0.09),
            0.015,
        );
        m.prism(STEEL_DARK, l.p(-0.07, wid * 0.24, floor + 0.03), l.p(0.1, wid * 0.24, floor + 0.03), 0.03, 6);
    }
    if buried > 0.02 {
        // sand drifted against its -t side and over its nose, the wind from -t: the same wind-cut drift as a
        // fence's, deeper the more it is buried
        let (top, phase) = (h * 0.85 * buried, (ctx.seed % 89) as f32 * 0.41);
        let (s0, s1, t0, t1) = (-1.2 - buried, len + 1.4 + buried, -1.4 - 1.2 * buried, wid * 0.85);
        let vc = -t0 / (t1 - t0);
        super::detail::sand_surface(m, l, ctx.seed, (s0, s1), (t0, t1), (10, 10), &|u, v| {
            top * (0.55 + 0.45 * u) * super::detail::drift_height(u, v, vc, 1.5, phase)
        });
    }
}
