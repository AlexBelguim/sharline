//! The collision of kit pieces (MAP_KIT.md 1.5), in the piece's own frame (the pivot at the middle of the bottom
//! face, like a blockout piece). Every solid names the part of the piece it belongs to, and so its material
//! (DIRECTION_LOG 65): a wall is one solid, each window pane another.

use super::KitCtx;
use super::catalog::{Collision, PieceSchema};
use crate::build_mode::blockout::{BlockoutPiece, BlockoutShape, Solid};

/// One solid of a piece, and the index of its part in the schema's `parts`.
#[derive(Debug, Clone, PartialEq)]
pub struct PartSolid {
    pub part: usize,
    pub solid: Solid,
}

/// A `Solids` piece's collision from its size and settings (the same settings as its art, so walls have their
/// door holes).
pub type SolidsFn = fn(&KitCtx) -> Vec<PartSolid>;

/// The pieces whose collision is not a box or a trunk, by kit id. (None yet: the first is `building_shell`.)
pub static SOLIDS: &[(&str, SolidsFn)] = &[];

pub fn solids_fn(id: &str) -> Option<SolidsFn> {
    SOLIDS.iter().find(|(k, _)| *k == id).map(|(_, f)| *f)
}

/// The box `size` as a solid: exactly a blockout box's.
pub fn box_solid(size: [f32; 3]) -> Solid {
    let dims = size.map(|v| v as f64);
    BlockoutPiece::new("kit", BlockoutShape::Box, [0.0; 3], dims).solids().remove(0)
}

/// The sides of a trunk's prism.
pub const TRUNK_SIDES: u32 = 8;

/// A piece's solids in its own frame. An unknown piece (`None`) is its box.
pub fn of(schema: Option<&PieceSchema>, ctx: &KitCtx) -> Vec<PartSolid> {
    match schema.map(|s| (s, s.collision)) {
        None | Some((_, Collision::Box)) => vec![PartSolid { part: 0, solid: box_solid(ctx.size) }],
        Some((_, Collision::None)) => Vec::new(),
        Some((_, Collision::Trunk { radius_m })) => {
            let d = (radius_m * 2.0) as f64;
            let mut p = BlockoutPiece::new("kit", BlockoutShape::Cylinder, [0.0; 3], [d, d, ctx.size[2] as f64]);
            p.sides = Some(TRUNK_SIDES);
            vec![PartSolid { part: 0, solid: p.solids().remove(0) }]
        }
        Some((s, Collision::Solids)) => solids_fn(&s.id).map(|f| f(ctx)).unwrap_or_default(),
    }
}
