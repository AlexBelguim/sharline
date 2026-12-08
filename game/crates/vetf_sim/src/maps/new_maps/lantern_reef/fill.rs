//! The map's fill (`lantern_reef.ron` `pieces`): cover, furniture and interiors as the builder's blockout pieces
//! (`build_mode::blockout::BlockoutPiece`, DIRECTION_LOG 55: stable ids, design frame, a paint of the builder's
//! palette), so a later move into the builder's layer is a copy. Each piece becomes the same prisms the city is made
//! of: one brush and one piece of art each.

use super::data::ReefData;
use super::geom::{Poly, Prism, Slope, ccw};
use super::{Dist, Kit, Role};
use crate::build_mode::blockout::{BlockoutPiece, BlockoutShape};
use crate::movement::collision::Look;
use glam::Vec2;

/// What a builder paint stops bullets like.
pub fn look(paint: &str) -> Look {
    match paint {
        "metal" | "sheet" => Look::Metal,
        "sand" => Look::Ground,
        "wood" | "sage" | "teal" | "coral" | "accent" => Look::Prop,
        _ => Look::Concrete,
    }
}

/// A piece's prisms (design frame): the shapes as the builder defines them (the pivot in the middle of the bottom,
/// local X width, Y depth, Z height, turned `yaw_deg` counter-clockwise). Tilt is not used on this map.
pub fn prisms(p: &BlockoutPiece) -> Vec<Prism> {
    let [x, y, z] = p.position.map(|v| v as f32);
    let [w, d, h] = p.dimensions_m.map(|v| v as f32);
    let (s, c) = (p.yaw_deg as f32).to_radians().sin_cos();
    let at = |lx: f32, ly: f32| Vec2::new(x + lx * c - ly * s, y + lx * s + ly * c);
    let rect =
        |x0: f32, x1: f32| -> Poly { ccw(vec![at(x0, -d / 2.0), at(x1, -d / 2.0), at(x1, d / 2.0), at(x0, d / 2.0)]) };
    let (x0, x1) = (-w / 2.0, w / 2.0);
    match p.shape {
        BlockoutShape::Box | BlockoutShape::Wall => vec![Prism::flat(rect(x0, x1), z, z + h)],
        BlockoutShape::Ramp => {
            vec![Prism::sloped(rect(x0, x1), Slope::flat(z), Slope::between(at(x0, 0.0), z, at(x1, 0.0), z + h))]
        }
        BlockoutShape::Stairs => {
            let n = p.steps.unwrap_or(2).max(2) as usize;
            (0..n)
                .map(|i| {
                    let (a, b) = (x0 + w * i as f32 / n as f32, x0 + w * (i + 1) as f32 / n as f32);
                    Prism::flat(rect(a, b), z, z + h * (i + 1) as f32 / n as f32)
                })
                .collect()
        }
        BlockoutShape::Cylinder => {
            let n = p.sides.unwrap_or(12).clamp(3, 64) as usize;
            let pts = (0..n)
                .map(|k| {
                    let a = std::f32::consts::TAU * k as f32 / n as f32;
                    at(w / 2.0 * a.cos(), d / 2.0 * a.sin())
                })
                .collect();
            vec![Prism::flat(ccw(pts), z, z + h)]
        }
        BlockoutShape::Wedge => vec![
            Prism::sloped(rect(x0, 0.0), Slope::flat(z), Slope::between(at(x0, 0.0), z, at(0.0, 0.0), z + h)),
            Prism::sloped(rect(0.0, x1), Slope::flat(z), Slope::between(at(0.0, 0.0), z + h, at(x1, 0.0), z)),
        ],
    }
}

/// Builds every fill piece into the kit (collision unless `collides: false`, art always).
pub(super) fn build(k: &mut Kit) {
    k.dist = Dist::Fill;
    for p in &ReefData::get().pieces {
        for prism in prisms(p) {
            k.painted(Role::Fill, look(&p.paint), &p.paint, prism, p.collides);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every piece is a valid builder piece with a unique id, a palette paint, no tilt, and solid prisms.
    #[test]
    fn the_fill_pieces_are_valid_builder_pieces() {
        let palette = [
            "grey", "white", "dark", "concrete", "brick", "wood", "metal", "sheet", "sand", "sage", "teal", "coral",
            "accent",
        ];
        let mut ids = std::collections::BTreeSet::new();
        let pieces = &ReefData::get().pieces;
        assert!(pieces.len() > 100, "the fill pass: {} pieces", pieces.len());
        for p in pieces {
            p.validate().unwrap_or_else(|e| panic!("{}: {e:?}", p.id));
            assert!(ids.insert(p.id.clone()), "{}: ids are unique", p.id);
            assert!(palette.contains(&p.paint.as_str()), "{}: paint {}", p.id, p.paint);
            assert!(p.tilt_deg.is_none(), "{}: no tilt", p.id);
            assert!(prisms(p).iter().all(Prism::is_solid), "{}", p.id);
        }
    }

    /// A ramp rises along its local X, as the builder's does.
    #[test]
    fn a_ramp_rises_along_its_local_x() {
        let mut p = BlockoutPiece::new("r", BlockoutShape::Ramp, [10.0, 20.0, 1.0], [4.0, 2.0, 2.0]);
        p.yaw_deg = 90.0;
        let r = &prisms(&p)[0];
        assert!((r.top.at(Vec2::new(10.0, 22.0)) - 3.0).abs() < 1e-3);
        assert!((r.top.at(Vec2::new(10.0, 18.0)) - 1.0).abs() < 1e-3);
    }
}
