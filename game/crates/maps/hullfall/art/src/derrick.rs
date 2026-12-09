//! The salvage derrick in the Furrow (DIRECTION_LOG 73: "what is that random big yellow stair"). The collision is a
//! switchback stair up to a platform at +24 (`hulls::derrick`), where the far-bank rope (Z2) starts; drawn bare, it
//! was a yellow zigzag standing in the scar for no reason. Here it gets what makes it the recovery crew's derrick: a
//! rusted lattice tower round the stair, rails on the flights and the platform, a king post and a boom swung out over
//! the scar's floor with a hull plate in its slings, and the guys that hold it back to the berm behind it. (The
//! winch at its foot and the plate are collision: `hulls`.) Salvage colours: rust and bare steel, the boom's tip and
//! the head in the hauler's orange.

use super::dress::bake;
use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::math::Vec3;
use vetf_map_hullfall::hulls::{DERRICK_HALF, PLATE_SIZE, derrick_frame, derrick_height, slung_plate};
use vetf_map_hullfall::terrain::ground;

/// The boom's foot on the tower's south-east face and its tip (the derrick's frame: x along the scar toward the
/// gorge, y toward the scar's middle, z up from the Furrow's floor).
const BOOM: (Vec3, Vec3) = (Vec3::new(0.0, 3.9, 13.0), Vec3::new(3.0, 17.0, 29.0));
/// The king post's top over the platform.
const KING: f32 = 7.5;

/// A square lattice member from `a` to `b`: four chords `wa` apart at `a` and `wb` at `b`, laced on every face.
fn lattice(m: &mut ArtMesh, chord: Paint, lace: Paint, a: Vec3, b: Vec3, wa: f32, wb: f32, bays: usize) {
    let along = (b - a).normalize_or(Vec3::Z);
    let side = along.cross(Vec3::Z).normalize_or(Vec3::X);
    let over = side.cross(along);
    let corner = |k: usize, t: f32| {
        let w = 0.5 * (wa + (wb - wa) * t);
        let (sx, sy) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4];
        a + (b - a) * t + side * sx * w + over * sy * w
    };
    for k in 0..4 {
        m.bar(chord, corner(k, 0.0), corner(k, 1.0), 0.14);
        for i in 0..bays {
            let (t0, t1) = (i as f32 / bays as f32, (i + 1) as f32 / bays as f32);
            let (p, q) = if i % 2 == 0 { (k, k + 1) } else { (k + 1, k) };
            m.bar(lace, corner(p, t0), corner(q, t1), 0.07);
        }
    }
    for t in [0.0, 1.0] {
        for k in 0..4 {
            m.bar(chord, corner(k, t), corner(k + 1, t), 0.1);
        }
    }
}

/// A rail with its posts along a run (posts every 2 m or so).
fn rail(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let up = Vec3::Z * 1.05;
    m.bar(Paint::Steel, a + up, b + up, 0.06);
    m.bar(Paint::Steel, a + up * 0.5, b + up * 0.5, 0.04);
    let n = ((b - a).length() / 2.0).ceil().max(1.0) as usize;
    for i in 0..=n {
        let p = a + (b - a) * i as f32 / n as f32;
        m.bar(Paint::Steel, p, p + up, 0.06);
    }
}

/// The derrick's dressing, in the design frame.
pub fn art() -> ArtMesh {
    let f = derrick_frame();
    let h = derrick_height();
    let (hx, hy) = (DERRICK_HALF.0 + 0.5, DERRICK_HALF.1 + 0.5);
    let mut m = ArtMesh::default();
    let p = Vec3::new;

    // the tower: four legs on pads, a girt round it at every landing, the long faces cross-braced
    let flights = (h / 5.0).ceil().max(1.0) as usize;
    let rise = h / flights as f32;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, y) = (sx * hx, sy * hy);
        m.cuboid(Paint::Concrete, p(x - 0.7, y - 0.7, -0.4), p(x + 0.7, y + 0.7, 0.25));
        m.bar(Paint::HullRust, p(x, y, 0.2), p(x, y, h + 1.1), 0.42);
    }
    for k in 1..=flights {
        let z = rise * k as f32 - 0.45;
        for (a, b) in [((-hx, -hy), (hx, -hy)), ((hx, -hy), (hx, hy)), ((hx, hy), (-hx, hy)), ((-hx, hy), (-hx, -hy))] {
            m.bar(Paint::HullRust, p(a.0, a.1, z), p(b.0, b.1, z), 0.26);
        }
    }
    for k in 0..flights {
        let (z0, z1) = (rise * k as f32 - 0.45, rise * (k + 1) as f32 - 0.45);
        for sy in [-1.0, 1.0] {
            let y = sy * hy;
            if k == 0 {
                // the ground bay stays open to walk through: knee braces only
                for sx in [-1.0, 1.0] {
                    m.bar(Paint::Steel, p(sx * hx, y, z1 - 2.2), p(sx * (hx - 2.2), y, z1), 0.16);
                }
            } else {
                m.bar(Paint::Steel, p(-hx, y, z0), p(hx, y, z1), 0.14);
                m.bar(Paint::Steel, p(hx, y, z0), p(-hx, y, z1), 0.14);
            }
        }
        if k > 0 {
            for sx in [-1.0, 1.0] {
                let (a, b) = if k % 2 == 0 { (-hy, hy) } else { (hy, -hy) };
                m.bar(Paint::Steel, p(sx * hx, a, z0), p(sx * hx, b, z1), 0.14);
            }
        }
    }

    // rails: down the outside of every flight, round the landings' ends, round the platform (but where the rope
    // leaves and where the last flight comes up)
    for k in 0..flights {
        let (z0, z1) = (rise * k as f32, rise * (k + 1) as f32);
        let y = if k % 2 == 0 { -3.0 } else { 3.0 };
        let (x0, x1) = if k % 2 == 0 { (-4.0, 4.0) } else { (4.0, -4.0) };
        rail(&mut m, p(x0, y, z0), p(x1, y, z1));
        if k + 1 < flights {
            let x = x1.signum() * 6.0;
            rail(&mut m, p(x, -3.0, z1), p(x, 3.0, z1));
            rail(&mut m, p(x1, y, z1), p(x, y, z1));
            rail(&mut m, p(x1, -y, z1), p(x, -y, z1));
        }
    }
    let (dx, dy) = DERRICK_HALF;
    rail(&mut m, p(-dx, -dy, h), p(dx, -dy, h));
    rail(&mut m, p(-dx, dy, h), p(dx, dy, h));
    rail(&mut m, p(-dx, -dy, h), p(-dx, dy, h));
    rail(&mut m, p(dx, -dy, h), p(dx, -1.6, h));
    rail(&mut m, p(dx, 1.6, h), p(dx, dy, h));

    // the head: a king post on the boom's side of the platform, stayed back to the far corners
    let king = p(0.0, hy, h + KING);
    lattice(&mut m, Paint::Funnel, Paint::Steel, p(0.0, hy, h - 0.4), king, 1.1, 0.6, 5);
    m.cuboid(Paint::SteelDark, king - Vec3::new(0.5, 0.35, 0.2), king + Vec3::new(0.5, 0.35, 0.5));
    for sx in [-1.0, 1.0] {
        m.bar(Paint::SteelDark, king, p(sx * hx, -hy, h + 1.0), 0.07);
    }

    // the boom, swung out over the keel: a lattice from its foot bracket to its orange tip, held by two topping
    // lines from the king post; the hoist line down to the hook block and two slack slings
    let (foot, tip) = BOOM;
    m.cuboid(Paint::SteelDark, foot - Vec3::new(0.8, 0.5, 0.6), foot + Vec3::new(0.8, 0.3, 0.6));
    let orange = foot + (tip - foot) * 0.84;
    lattice(&mut m, Paint::HullRust, Paint::Steel, foot, orange, 1.2, 0.8, 11);
    // (a sleeve over the rust's end, so their end frames are not in each other)
    let sleeve = orange + (tip - foot).normalize() * 0.16;
    lattice(&mut m, Paint::Funnel, Paint::Steel, sleeve, tip, 0.88, 0.5, 2);
    m.cuboid(Paint::SteelDark, tip - Vec3::splat(0.4), tip + Vec3::splat(0.4));
    for dx in [-0.25, 0.25] {
        m.bar(Paint::SteelDark, king + Vec3::X * dx, tip + Vec3::X * dx, 0.05);
    }
    // the hoist's fall runs back along the boom to the winch (down the tower's face)
    m.bar(Paint::SteelDark, tip, foot + Vec3::Z * 1.0, 0.04);
    m.bar(Paint::SteelDark, foot + Vec3::Z * 1.0, p(0.0, hy, 1.2), 0.04);
    // the hook block hangs over the plate; the slings go on in the design frame, below
    let hook = Vec3::new(tip.x, tip.y, 8.0);
    m.bar(Paint::SteelDark, tip, hook, 0.05);
    m.cuboid(Paint::Funnel, hook - Vec3::new(0.35, 0.2, 0.9), hook + Vec3::new(0.35, 0.2, 0.0));
    m.bar(Paint::SteelDark, hook - Vec3::Z * 0.9, hook - Vec3::Z * 1.5, 0.12);

    let mut out = ArtMesh::default();
    bake(&mut out, m, &f);

    // the slings: from the hook to the plate's top corners
    let plate = slung_plate();
    for sx in [-1.0, 1.0] {
        let on = plate.p(Vec3::new(sx * (PLATE_SIZE.0 - 0.8), 0.0, PLATE_SIZE.2));
        out.bar(Paint::Rubber, f.p(hook - Vec3::Z * 1.5), on, 0.05);
    }

    // the guys: from the head's far corners and the king post back to deadmen behind the berm (in the design
    // frame: they end in the ground)
    for (from, to) in [(p(-hx, -hy, h + 1.1), p(-20.0, -27.0, 0.0)), (p(hx, -hy, h + 1.1), p(20.0, -27.0, 0.0))] {
        let a = f.p(from);
        let b = f.p(to);
        let b = b.truncate().extend(ground(b.x, b.y));
        out.bar(Paint::SteelDark, a, b - Vec3::Z * 0.3, 0.06);
        out.cuboid(Paint::Concrete, b - Vec3::new(0.7, 0.7, 0.3), b + Vec3::new(0.7, 0.7, 0.45));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The derrick is a tower with a boom, not a bare stair: its dressing stands over the platform, reaches out over
    /// the scar's middle, and stays a small share of a chunk's budget.
    #[test]
    fn the_derrick_has_its_tower_and_boom() {
        let m = art();
        let f = derrick_frame();
        let (lo, hi) = m.bounds().expect("the derrick's dressing");
        let top = f.p(Vec3::new(0.0, 0.0, derrick_height())).z;
        assert!(hi.z > top + 6.0, "a king post over the platform: {hi} over {top}");
        assert!(lo.z < f.o.z + 0.5);
        let tip = f.p(BOOM.1);
        let (_, t) = vetf_map_hullfall::layout::st(tip.truncate());
        assert!(t.abs() < 6.0, "the boom's tip hangs over the scar's middle: t {t}");
        assert!(m.triangles() < 9000, "{}", m.triangles());
    }
}
