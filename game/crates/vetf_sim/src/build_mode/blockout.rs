//! Blockout pieces (DIRECTION_LOG 55; `design/systems/BUILDER_MODE.md`): plain painted shapes (box, ramp, stairs,
//! wall, cylinder, wedge) that the user places in the builder and agents propose, on any map.
//!
//! One source of geometry for both sides: [`BlockoutPiece::solids`] gives each piece's convex solids in its local
//! design frame (ground-centre pivot, X width, Y depth, Z height, faces wound counter-clockwise seen from outside).
//! The collision adapter ([`export_blockouts`]) turns every solid into a closed convex volume in Bevy coordinates; the
//! renderer triangulates the same faces and puts them under [`BlockoutExport::transform_bevy`].
use super::collision::{Aabb, ConvexVolume, design_to_bevy_matrix};
use super::data::BuilderData;
use super::{BuildError, Placements, all_mode, array3, finite, option_array2};
use glam::{DMat4, DQuat, DVec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The shapes. Every shape fills its `dimensions_m` box (local X width, Y depth, Z height, the pivot at the middle of
/// the bottom face):
/// - `box`: the whole box; `wall`: the same solid, a separate name so palettes and agents can tell cover from walls;
/// - `ramp`: a slope rising along local +X, from the ground at -X to full height at +X;
/// - `stairs`: `steps` solid steps rising along local +X (the first step's riser at -X);
/// - `cylinder`: an upright prism of `sides` faces inside the box (an ellipse when width and depth differ);
/// - `wedge`: a gable, a ridge along local Y at full height over the middle of X.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum BlockoutShape {
    #[default]
    Box,
    Ramp,
    Stairs,
    Wall,
    Cylinder,
    Wedge,
}

impl BlockoutShape {
    pub const ALL: [BlockoutShape; 6] = [Self::Box, Self::Wall, Self::Ramp, Self::Stairs, Self::Wedge, Self::Cylinder];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Ramp => "ramp",
            Self::Stairs => "stairs",
            Self::Wall => "wall",
            Self::Cylinder => "cylinder",
            Self::Wedge => "wedge",
        }
    }
}
impl From<BlockoutShape> for String {
    fn from(value: BlockoutShape) -> Self {
        value.as_str().into()
    }
}
impl TryFrom<String> for BlockoutShape {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|s| s.as_str() == value)
            .ok_or_else(|| format!("Unknown blockout shape {value} (box, wall, ramp, stairs, wedge, cylinder)"))
    }
}

fn yes() -> bool {
    true
}
fn grey() -> String {
    "grey".into()
}

/// Steps a staircase may have, and sides a cylinder may have.
pub const STEPS: std::ops::RangeInclusive<u32> = 2..=64;
pub const SIDES: std::ops::RangeInclusive<u32> = 3..=64;
/// The sides of a cylinder that does not say.
pub const DEFAULT_SIDES: u32 = 12;

/// One blockout piece of a placements document (`blockouts: [...]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockoutPiece {
    /// Stable id (the proposals compare by it).
    pub id: String,
    pub shape: BlockoutShape,
    /// Ground-centre pivot, design world metres (x east, y north, z up); z is the bottom of the piece.
    #[serde(deserialize_with = "array3")]
    pub position: [f64; 3],
    /// Local X width, Y depth, Z height (metres), all positive.
    #[serde(deserialize_with = "array3")]
    pub dimensions_m: [f64; 3],
    /// Turn about the vertical through the pivot, degrees counter-clockwise seen from above (0: local +X faces east).
    #[serde(default)]
    pub yaw_deg: f64,
    /// Optional local X / Y tilt in degrees, applied before the yaw (as for props).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array2")]
    pub tilt_deg: Option<[f64; 2]>,
    /// Stairs only: the number of steps (2..=64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    /// Cylinder only: the number of sides (3..=64; none: 12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<u32>,
    /// A paint of the palette (`assets/data/builder.ron` `paints`): its colour, and the material bullets meet.
    #[serde(default = "grey")]
    pub paint: String,
    /// Whether players and bullets collide with it (false: a picture only).
    #[serde(default = "yes")]
    pub collides: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "all_mode")]
    pub mode: String,
}

/// One convex solid of a piece in its local design frame: vertices, and faces as vertex-index loops wound
/// counter-clockwise seen from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
}

impl Solid {
    /// An upright prism: `poly` (x, y) counter-clockwise seen from above, from `z0` to `z1`.
    fn prism_z(poly: &[[f64; 2]], z0: f64, z1: f64) -> Self {
        let n = poly.len();
        let mut vertices: Vec<[f64; 3]> = poly.iter().map(|p| [p[0], p[1], z0]).collect();
        vertices.extend(poly.iter().map(|p| [p[0], p[1], z1]));
        let mut faces = vec![(0..n).rev().collect::<Vec<_>>(), (n..2 * n).collect()];
        for i in 0..n {
            let j = (i + 1) % n;
            faces.push(vec![i, j, j + n, i + n]);
        }
        Self { vertices, faces }
    }

    /// A prism lying along Y: `poly` (x, z) counter-clockwise seen from -Y... built as a Z prism with Y and Z swapped
    /// (a mirror, so every face is turned round).
    fn prism_y(poly_xz: &[[f64; 2]], y0: f64, y1: f64) -> Self {
        let mut s = Self::prism_z(poly_xz, y0, y1);
        for v in &mut s.vertices {
            v.swap(1, 2);
        }
        for f in &mut s.faces {
            f.reverse();
        }
        s
    }

    /// The solid's outward planes `[nx, ny, nz, d]` (n . p <= d inside), one per face.
    pub fn planes(&self) -> Vec<[f64; 4]> {
        self.faces
            .iter()
            .map(|f| {
                let p = |i: usize| DVec3::from_array(self.vertices[f[i]]);
                let n = (p(1) - p(0)).cross(p(2) - p(0)).normalize();
                [n.x, n.y, n.z, n.dot(p(0))]
            })
            .collect()
    }

    /// The faces as triangles (a fan per face), vertex indices.
    pub fn triangles(&self) -> Vec<[usize; 3]> {
        self.faces.iter().flat_map(|f| (1..f.len() - 1).map(move |i| [f[0], f[i], f[i + 1]])).collect()
    }
}

impl BlockoutPiece {
    /// A piece of `shape` at `position` with the given size, every other field at its default (the palette's paint
    /// is the caller's: `grey` until set).
    pub fn new(id: impl Into<String>, shape: BlockoutShape, position: [f64; 3], dimensions_m: [f64; 3]) -> Self {
        Self {
            id: id.into(),
            shape,
            position,
            dimensions_m,
            yaw_deg: 0.0,
            tilt_deg: None,
            steps: None,
            sides: None,
            paint: grey(),
            collides: true,
            locked: false,
            mode: all_mode(),
        }
    }

    pub fn validate(&self) -> Result<(), BuildError> {
        let bad = |what: &str| Err(BuildError::Invalid(format!("Blockout {}: {what}", self.id)));
        finite(&self.position)?;
        finite(&self.dimensions_m)?;
        finite(&[self.yaw_deg])?;
        if let Some(t) = self.tilt_deg {
            finite(&t)?;
        }
        if self.id.is_empty() {
            return bad("needs a stable id");
        }
        if self.dimensions_m.iter().any(|v| *v <= 0.0) {
            return bad("dimensions_m must all be positive");
        }
        if self.paint.is_empty() {
            return bad("needs a paint");
        }
        match self.shape {
            BlockoutShape::Stairs => match self.steps {
                Some(n) if STEPS.contains(&n) => {}
                _ => return bad("stairs need `steps` 2..=64"),
            },
            _ if self.steps.is_some() => return bad("only stairs have `steps`"),
            _ => {}
        }
        match self.shape {
            BlockoutShape::Cylinder => {
                if self.sides.is_some_and(|n| !SIDES.contains(&n)) {
                    return bad("a cylinder has 3..=64 `sides`");
                }
            }
            _ if self.sides.is_some() => return bad("only cylinders have `sides`"),
            _ => {}
        }
        Ok(())
    }

    /// The piece's convex solids in its local design frame (see the module docs).
    pub fn solids(&self) -> Vec<Solid> {
        let [w, d, h] = self.dimensions_m;
        let (rx, ry) = (w / 2.0, d / 2.0);
        let rect = [[-rx, -ry], [rx, -ry], [rx, ry], [-rx, ry]];
        match self.shape {
            BlockoutShape::Box | BlockoutShape::Wall => vec![Solid::prism_z(&rect, 0.0, h)],
            BlockoutShape::Ramp => vec![Solid::prism_y(&[[-rx, 0.0], [rx, 0.0], [rx, h]], -ry, ry)],
            BlockoutShape::Wedge => vec![Solid::prism_y(&[[-rx, 0.0], [rx, 0.0], [0.0, h]], -ry, ry)],
            BlockoutShape::Stairs => {
                let n = self.steps.unwrap_or(*STEPS.start()).max(1);
                (0..n)
                    .map(|i| {
                        let x0 = -rx + w * i as f64 / n as f64;
                        let top = h * (i + 1) as f64 / n as f64;
                        Solid::prism_z(&[[x0, -ry], [rx, -ry], [rx, ry], [x0, ry]], 0.0, top)
                    })
                    .collect()
            }
            BlockoutShape::Cylinder => {
                let n = self.sides.unwrap_or(DEFAULT_SIDES).max(3);
                let poly: Vec<[f64; 2]> = (0..n)
                    .map(|k| {
                        let a = std::f64::consts::TAU * (k as f64 + 0.5) / n as f64;
                        [rx * a.cos(), ry * a.sin()]
                    })
                    .collect();
                vec![Solid::prism_z(&poly, 0.0, h)]
            }
        }
    }

    /// Local design frame to world design frame: the tilt (X, then Y), the yaw, then the pivot's position.
    pub fn design_matrix(&self) -> DMat4 {
        let tilt = self.tilt_deg.unwrap_or([0.0, 0.0]);
        let rotation = DQuat::from_rotation_z(self.yaw_deg.to_radians())
            * DQuat::from_rotation_y(tilt[1].to_radians())
            * DQuat::from_rotation_x(tilt[0].to_radians());
        DMat4::from_rotation_translation(rotation, DVec3::from_array(self.position))
    }

    /// Whether a piece takes part in `active_mode` (`None`: every mode).
    pub fn in_mode(&self, active_mode: Option<&str>) -> bool {
        active_mode.is_none_or(|m| self.mode == "all" || self.mode == m)
    }
}

/// One piece ready for the renderer and the collision world.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockoutExport {
    pub id: String,
    pub shape: BlockoutShape,
    /// The paint as written, and the palette entry it resolved to (the palette's default for an unknown name).
    pub paint: String,
    pub resolved_paint: String,
    pub phys: String,
    /// The solids in the local design frame (draw them under `transform_bevy`).
    pub solids: Vec<Solid>,
    /// Column-major: local design frame to the Bevy world (the document origin included).
    pub transform_bevy: [f64; 16],
    /// Every solid's closed convex volume in Bevy coordinates; empty when the piece does not collide.
    pub collision: Vec<ConvexVolume>,
    /// Broad-phase bounds of the whole piece in Bevy coordinates (also for a piece that does not collide).
    pub world_bounds_bevy: Aabb,
}

/// The pieces of `document` in `active_mode` (`None`: every mode), by stable id, with their solids and collision.
pub fn export_blockouts(
    document: &Placements,
    data: &BuilderData,
    active_mode: Option<&str>,
) -> Result<Vec<BlockoutExport>, BuildError> {
    let mut pieces = document.blockouts.iter().filter(|p| p.in_mode(active_mode)).collect::<Vec<_>>();
    pieces.sort_by(|a, b| a.id.cmp(&b.id));
    pieces.into_iter().map(|p| export_piece(p, document.origin, data)).collect()
}

/// [`export_blockouts`] for one piece (in a document whose origin is `origin`).
pub fn export_piece(piece: &BlockoutPiece, origin: [f64; 3], data: &BuilderData) -> Result<BlockoutExport, BuildError> {
    piece.validate()?;
    let paint = data.paint(&piece.paint);
    let matrix = design_to_bevy_matrix(origin) * piece.design_matrix();
    let solids = piece.solids();
    let mut collision = vec![];
    let mut all = vec![];
    for (k, solid) in solids.iter().enumerate() {
        let planes = solid.planes();
        let lo = std::array::from_fn(|i| solid.vertices.iter().map(|v| v[i]).fold(f64::INFINITY, f64::min));
        let hi = std::array::from_fn(|i| solid.vertices.iter().map(|v| v[i]).fold(f64::NEG_INFINITY, f64::max));
        let local = ConvexVolume {
            name: format!("BLK_{}_{k}", piece.id),
            phys: paint.phys.clone(),
            kind: "solid".into(),
            walkable: true,
            planes,
            vertices: solid.vertices.clone(),
            aabb: Aabb { min: lo, max: hi },
            thickness_m: 1.0,
            parent: None,
            extras: BTreeMap::from([
                ("editable_id".into(), piece.id.clone().into()),
                ("blockout".into(), piece.shape.as_str().into()),
                ("paint".into(), paint.name.clone().into()),
                ("mode".into(), piece.mode.clone().into()),
            ]),
        };
        let volume = local.transformed(matrix)?;
        all.push(volume.clone());
        if piece.collides {
            collision.push(volume);
        }
    }
    let world_bounds_bevy = Aabb {
        min: std::array::from_fn(|i| all.iter().map(|v| v.aabb.min[i]).fold(f64::INFINITY, f64::min)),
        max: std::array::from_fn(|i| all.iter().map(|v| v.aabb.max[i]).fold(f64::NEG_INFINITY, f64::max)),
    };
    Ok(BlockoutExport {
        id: piece.id.clone(),
        shape: piece.shape,
        paint: piece.paint.clone(),
        resolved_paint: paint.name.clone(),
        phys: paint.phys.clone(),
        solids,
        transform_bevy: matrix.to_cols_array(),
        collision,
        world_bounds_bevy,
    })
}
