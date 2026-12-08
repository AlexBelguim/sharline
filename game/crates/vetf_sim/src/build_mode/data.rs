//! The builder's numbers (`game/assets/data/builder.ron`): the blockout paint palette, the shapes the hotbar offers
//! with their starting sizes, the proposal ghost colours and the headless check's rules. The game reads the data
//! folder's copy; the copy compiled in is the fallback (and what tests use).
use super::BuildError;
use super::blockout::BlockoutShape;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

const EMBEDDED: &str = include_str!("../../../../assets/data/builder.ron");
/// Where the file lives, relative to the asset folder.
pub const FILE: &str = "data/builder.ron";

/// One paint: its colour (sRGB 0..1), its roughness, and the material bullets meet (a collision `phys` id).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    pub name: String,
    pub color: (f32, f32, f32),
    pub roughness: f32,
    pub phys: String,
}

/// A shape on the hotbar's palette and the size, steps and sides a new piece of it starts with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShapeDefault {
    pub shape: BlockoutShape,
    pub dimensions_m: (f64, f64, f64),
    #[serde(default)]
    pub steps: Option<u32>,
    #[serde(default)]
    pub sides: Option<u32>,
}

/// The ghosts of a proposal (in the editor and in capture pictures): RGBA, sRGB 0..1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GhostColors {
    pub added: (f32, f32, f32, f32),
    pub changed: (f32, f32, f32, f32),
    pub removed: (f32, f32, f32, f32),
    /// Removed and changed ghosts are drawn this much bigger than the item (metres each side), so they show over it.
    pub inflate_m: f32,
    /// The box drawn for an item without a shape of its own (a spawn, a loot spot), metres.
    pub marker_m: f32,
}

/// The headless check's rules (`builder_check`, `design/systems/BUILDER_MODE.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRules {
    /// A standing player's box, half extents (Bevy x, y, z).
    pub player_half_m: (f32, f32, f32),
    /// A piece whose every bottom sample is higher than this above what is under it floats.
    pub float_tolerance_m: f32,
    /// A piece sunk deeper than this into what is under it is reported (fully under: an error).
    pub buried_tolerance_m: f32,
    /// Spawn exits: how far a player must be able to walk out, in how many directions round the spawn, at least how
    /// many of them must stay open, and how high the walk is lifted (what a player steps over does not block).
    pub exit_distance_m: f32,
    pub exit_directions: u32,
    pub min_free_exits: u32,
    pub exit_lift_m: f32,
    /// How far past the map's bounds a piece may reach.
    pub bounds_margin_m: f32,
    /// A map's bounds (design x0, y0, x1, y1) when its collision's extent is not the playable area.
    #[serde(default)]
    pub bounds: BTreeMap<String, (f64, f64, f64, f64)>,
    /// Severity per rule: "error" or "warning" (a rule not listed is an error).
    #[serde(default)]
    pub severity: BTreeMap<String, String>,
}

/// Where a capture picture of one proposed change puts its camera (`focus` shots, `design/systems/CAPTURE_MODE.md`):
/// the change's box fills `fill` of the picture's height; the camera tries each pitch (degrees down, lowest first),
/// each distance (times the fill distance) and each compass heading (the way it looks) in order, and takes the first
/// place from which `min_visible` of the box's sample points are in plain sight (else the best one).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameRules {
    pub fill: f32,
    pub pitches_deg: Vec<f32>,
    pub distances: Vec<f32>,
    pub headings_deg: Vec<f32>,
    pub min_visible: f32,
    /// The camera is never nearer than this (metres), nor this close to anything solid.
    pub min_distance_m: f32,
    pub eye_clearance_m: f32,
    /// The outline drawn round the framed change: bar thickness (metres per metre of camera distance, so it reads
    /// the same in any picture) and colour (sRGB 0..1).
    pub outline_per_m: f32,
    pub outline_color: (f32, f32, f32),
}

impl CheckRules {
    /// Whether rule `code` counts as an error.
    pub fn is_error(&self, code: &str) -> bool {
        self.severity.get(code).is_none_or(|s| s != "warning")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderData {
    pub paints: Vec<Paint>,
    /// The paint a new piece gets, and the one an unknown paint name falls back to.
    pub default_paint: String,
    pub shapes: Vec<ShapeDefault>,
    pub ghost: GhostColors,
    pub check: CheckRules,
    pub frame: FrameRules,
}

impl BuilderData {
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        let d: Self = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| BuildError::Ron(e.to_string()))?;
        d.validate()?;
        Ok(d)
    }

    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/builder.ron is valid")
    }

    /// The asset folder's copy, else the built-in one.
    pub fn load(assets_root: &Path) -> Self {
        std::fs::read_to_string(assets_root.join(FILE))
            .ok()
            .and_then(|t| Self::parse(&t).map_err(|e| eprintln!("{FILE}: {e}; using the built-in copy")).ok())
            .unwrap_or_else(Self::embedded)
    }

    pub fn validate(&self) -> Result<(), BuildError> {
        let bad = |what: String| Err(BuildError::Invalid(format!("{FILE}: {what}")));
        if self.paints.is_empty() || !self.paints.iter().any(|p| p.name == self.default_paint) {
            return bad("the default paint must be one of the paints".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for p in &self.paints {
            let c = [p.color.0, p.color.1, p.color.2, p.roughness];
            if p.name.is_empty() || !names.insert(&p.name) || c.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return bad(format!("paint {} needs a unique name and colour / roughness in 0..1", p.name));
            }
            if crate::penetration::Phys::from_id(&p.phys).is_none() {
                return bad(format!("paint {}: unknown phys {}", p.name, p.phys));
            }
        }
        for s in &self.shapes {
            let d = [s.dimensions_m.0, s.dimensions_m.1, s.dimensions_m.2];
            let mut probe = super::blockout::BlockoutPiece::new("probe", s.shape, [0.0; 3], d);
            probe.steps = s.steps;
            probe.sides = s.sides;
            if let Err(e) = probe.validate() {
                return bad(format!("shape {}: {e}", s.shape.as_str()));
            }
        }
        let c = &self.check;
        let positive = [c.player_half_m.0, c.player_half_m.1, c.player_half_m.2, c.exit_distance_m];
        if positive.iter().any(|v| !(*v > 0.0))
            || [c.float_tolerance_m, c.buried_tolerance_m, c.exit_lift_m, c.bounds_margin_m]
                .iter()
                .any(|v| !(v.is_finite() && *v >= 0.0))
            || c.exit_directions < 4
            || c.min_free_exits > c.exit_directions
        {
            return bad("check rules out of range".into());
        }
        if c.severity.values().any(|s| s != "error" && s != "warning") {
            return bad("check severity is \"error\" or \"warning\"".into());
        }
        let f = &self.frame;
        let col = [f.outline_color.0, f.outline_color.1, f.outline_color.2];
        if !(0.05..=0.9).contains(&f.fill)
            || !(0.0..=1.0).contains(&f.min_visible)
            || f.pitches_deg.is_empty()
            || f.pitches_deg.iter().any(|p| !(5.0..=85.0).contains(p))
            || f.distances.is_empty()
            || f.distances.iter().any(|d| !(*d > 0.0 && d.is_finite()))
            || f.headings_deg.is_empty()
            || f.headings_deg.iter().any(|h| !h.is_finite())
            || ![f.min_distance_m, f.eye_clearance_m, f.outline_per_m].iter().all(|v| v.is_finite() && *v >= 0.0)
            || col.iter().any(|v| !(0.0..=1.0).contains(v))
        {
            return bad("frame rules out of range (fill 0.05..0.9, pitches 5..85, distances above 0)".into());
        }
        Ok(())
    }

    /// The paint called `name`, else the default paint.
    pub fn paint(&self, name: &str) -> &Paint {
        self.paints
            .iter()
            .find(|p| p.name == name)
            .or_else(|| self.paints.iter().find(|p| p.name == self.default_paint))
            .unwrap_or(&self.paints[0])
    }

    /// Whether the palette has a paint called `name`.
    pub fn has_paint(&self, name: &str) -> bool {
        self.paints.iter().any(|p| p.name == name)
    }

    /// The starting size (and steps, sides) of a new `shape` piece.
    pub fn shape(&self, shape: BlockoutShape) -> Option<&ShapeDefault> {
        self.shapes.iter().find(|s| s.shape == shape)
    }
}
