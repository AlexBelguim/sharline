//! The fill: cover, clutter and small blockout pieces kept in data (`hullfall.ron` `fill`), in the builder's blockout
//! format (`design/systems/BUILDER_MODE.md`, [`BlockoutPiece`]: stable id, shape, ground-centre pivot in the design
//! frame, `dimensions_m`, yaw, tilt, paint), so the builder can take them over as they are. Each piece becomes the
//! map's own solids here, so the collision and the art (which draws every static piece by its role) read the same
//! data. The builder's paints map onto the map's roles ([`role_of`]).

use super::data::HullfallData;
use super::geom::{Frame, Rise, Shape};
use super::kit::{Kit, Piece, Role};
use crate::build_mode::{BlockoutPiece, BlockoutShape};
use glam::Vec3;

/// The builder palette's paints (`assets/data/builder.ron`) and the role (look, art paint, bullet material) each
/// becomes on HULLFALL.
pub const PAINTS: [(&str, Role); 13] = [
    ("grey", Role::Rock),
    ("white", Role::Plate),
    ("dark", Role::Machinery),
    ("concrete", Role::Concrete),
    ("brick", Role::Roof),
    ("wood", Role::Timber),
    ("metal", Role::Spar),
    ("sheet", Role::Catwalk),
    ("sand", Role::Floor),
    ("sage", Role::Vehicle),
    ("teal", Role::Glass),
    ("coral", Role::Pod),
    ("accent", Role::Lattice),
];

/// A paint's role (`None`: not a palette paint).
pub fn role_of(paint: &str) -> Option<Role> {
    PAINTS.iter().find(|(p, _)| *p == paint).map(|(_, r)| *r)
}

/// The piece's frame: its pivot, its tilt (local x, then y) and its yaw, as the builder applies them.
pub fn frame_of(p: &BlockoutPiece) -> Frame {
    let m = p.design_matrix();
    let col = |i: usize| {
        let c = m.col(i);
        Vec3::new(c.x as f32, c.y as f32, c.z as f32)
    };
    Frame { o: col(3), u: col(0), v: col(1), w: col(2) }
}

/// One blockout piece as the map's solids (none when it does not collide or its paint is unknown: the tests catch
/// both).
pub fn solids_of(p: &BlockoutPiece, out: &mut Vec<Piece>) {
    let Some(role) = role_of(&p.paint) else { return };
    if !p.collides {
        return;
    }
    let f = frame_of(p);
    let [w, d, h] = p.dimensions_m.map(|v| v as f32);
    let (rx, ry) = (w * 0.5, d * 0.5);
    let mut k = Kit::new(out, f);
    match p.shape {
        BlockoutShape::Box | BlockoutShape::Wall => k.bx((-rx, rx), (-ry, ry), (0.0, h), role),
        BlockoutShape::Ramp => k.wedge((-rx, rx), (-ry, ry), 0.0, h, Rise::PosX, role),
        BlockoutShape::Wedge => {
            k.wedge((-rx, 0.0), (-ry, ry), 0.0, h, Rise::PosX, role);
            k.wedge((0.0, rx), (-ry, ry), 0.0, h, Rise::NegX, role);
        }
        BlockoutShape::Stairs => {
            let n = p.steps.unwrap_or(2).max(1);
            for i in 0..n {
                let x0 = -rx + w * i as f32 / n as f32;
                k.bx((x0, rx), (-ry, ry), (0.0, h * (i + 1) as f32 / n as f32), role);
            }
        }
        BlockoutShape::Cylinder => {
            // an upright prism: the map's prisms lie along their frame's x, so x goes up
            let up = Frame { o: f.o, u: f.w, v: f.u, w: f.v };
            let sides = p.sides.unwrap_or(12).max(3);
            let r = rx.min(ry) * (std::f32::consts::PI / sides as f32).cos();
            Kit::new(&mut *k.out, up).shape(Shape::Prism { x0: 0.0, x1: h, r, sides }, role);
        }
    }
}

/// Every fill piece's solids.
pub fn pieces(out: &mut Vec<Piece>) {
    for p in &HullfallData::get().fill {
        solids_of(p, out);
    }
}
