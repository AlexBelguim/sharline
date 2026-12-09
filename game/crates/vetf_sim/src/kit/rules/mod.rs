//! Placement tools (MAP_KIT.md 4): a rule in a map's data (`rules: [...]`) that [`super::expand`] turns into kit
//! pieces at load, the same on every machine.
//!
//! | `tool` | Places | For |
//! |---|---|---|
//! | `scatter` | pieces over a named area, one candidate per cell of a grid (or on planted rows) | **natural detail only** (rocks, drifts, trees, scrub): DIRECTION_LOG 66 |
//! | `cluster` | pieces round an anchor, with a `purpose` | a small place with a story: a camp, a stranded truck, a work site (DIRECTION_LOG 68-69) |
//! | `along_path` | a piece every few metres along a named path, a continuous Path piece along it (`span`), a Path piece between each pair (`link`) | fences, roads, pole lines, flag lines, lamps |
//! | `grid` | rows and columns | racks, a stack yard, parked vehicles, a mirror field |
//! | `patch` | one Area piece over a named area | ground patches |
//!
//! The tools' numbers (defaults, ranges, caps) are `assets/data/kit/tools.ron` ([`Tools`]).
//!
//! Angles: `yaw_deg` is counter-clockwise from east, like a piece's. A *bearing* (`env.wind_from_deg`, a row
//! pattern's `bearing_deg`) is a compass bearing: clockwise from north.

pub mod along_path;
pub mod cluster;
pub mod geom;
pub mod grid;
pub mod lee;
pub mod scatter;
#[cfg(test)]
mod tests;

use super::catalog::{Catalog, Collision, Kind, PieceSchema, SettingSchema};
use super::piece::KitPiece;
use super::rng::{Stream, asin_deg, atan2_deg, round3, sin_cos_deg, wrap_deg};
use super::{Env, Settings};
use crate::build_mode::{BuildError, Placements, all_mode, option_array2};
use geom::{P, Shape};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

fn one() -> f64 {
    1.0
}
fn yes() -> bool {
    true
}
fn is_true(v: &bool) -> bool {
    *v
}
fn is_false(v: &bool) -> bool {
    !*v
}
fn is_zero(v: &u32) -> bool {
    *v == 0
}
fn is_one(v: &f64) -> bool {
    *v == 1.0
}
fn is_all(v: &String) -> bool {
    v == "all"
}

/// A piece a rule places.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulePiece {
    pub kit: String,
    /// How often it is chosen among a rule's `pieces`.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub weight: f64,
    /// The smallest and the largest box (length, width, height); each placed piece is somewhere between, in
    /// proportion. None: the schema's default size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<SizeSpan>,
    #[serde(default, skip_serializing_if = "Settings::is_empty")]
    pub settings: Settings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub collides: bool,
    /// Metres above the ground (below: negative).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lift_m: Option<f64>,
    // a cluster's ring: how many, how far out, between which angles (from the cluster's own yaw), facing what
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<(u32, u32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_m: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arc_deg: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<Facing>,
    // a cluster's part: its name in the cluster, where it stands from the anchor (the cluster's own frame) and
    // how it is turned from the cluster's yaw
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array2")]
    pub at: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw_deg: Option<f64>,
}

/// A smallest and a largest box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SizeSpan(pub (f64, f64, f64), pub (f64, f64, f64));

impl SizeSpan {
    /// The box `t` (0..1) of the way from the smallest to the largest.
    pub fn at(&self, t: f64) -> [f64; 3] {
        let (a, b) = (self.0, self.1);
        [a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t].map(round3)
    }
}

/// A point of the map, written `[x, y]` (or `(x, y)`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pt(pub [f64; 2]);

impl<'de> Deserialize<'de> for Pt {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Pt;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "a point [x, y]")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Pt, A::Error> {
                let x = seq.next_element()?.ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
                let y = seq.next_element()?.ok_or_else(|| serde::de::Error::invalid_length(1, &self))?;
                if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                    return Err(serde::de::Error::invalid_length(3, &self));
                }
                Ok(Pt([x, y]))
            }
        }
        d.deserialize_any(V)
    }
}

/// What a placed piece faces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Facing {
    /// A point on the map.
    Point(Pt),
    /// The nearest point of a named path (a hut's door to the road).
    Path(String),
    /// The way the rule's path runs (or a row pattern's bearing).
    Along,
    /// The rule's middle: a cluster's anchor, an `along_path`'s line.
    Centre,
    /// Away from it.
    Out,
}

/// How a rule turns its pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Yaw {
    Random,
    Fixed(f64),
    /// Any multiple of this many degrees.
    Steps(f64),
    /// Its length down the map's wind (`env.wind_from_deg`), give or take.
    Wind {
        spread_deg: f64,
    },
    Face(Facing),
}

/// Whether a piece stands upright or tilts with gentle ground.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Align {
    Upright,
    Slope { max_deg: f64 },
}

/// What a rule keeps its pieces clear of, each by so many metres (measured from the piece's footprint).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Avoid {
    /// Every path tagged `route`.
    Routes(f64),
    Spawns(f64),
    Extracts(f64),
    Loot(f64),
    /// The document's own pieces and those of rules earlier in the file (box pieces, and path pieces that collide).
    Pieces(f64),
    /// Those of them with one of these kit ids (fuel a safe way from the huts).
    Kits(Vec<String>, f64),
    /// Paths and areas with one of these tags.
    Tags(Vec<String>, f64),
    /// Named paths; named areas.
    Paths(Vec<String>, f64),
    Areas(Vec<String>, f64),
}

impl Avoid {
    pub fn metres(&self) -> f64 {
        match self {
            Avoid::Routes(m) | Avoid::Spawns(m) | Avoid::Extracts(m) | Avoid::Loot(m) | Avoid::Pieces(m) => *m,
            Avoid::Kits(_, m) | Avoid::Tags(_, m) | Avoid::Paths(_, m) | Avoid::Areas(_, m) => *m,
        }
    }
}

/// Where a scatter thins out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FalloffFrom {
    /// Toward the area's edge.
    Edge,
    /// Away from a point; away from a named path.
    Point(Pt),
    Path(String),
}

/// A scatter's density: full `over_m` or more inside the edge (or at the point or path), `to` of it at the edge
/// (or `over_m` away).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Falloff {
    pub from: FalloffFrom,
    pub over_m: f64,
    pub to: f64,
}

/// A slow noise over a scatter: nothing is placed where it is under `cut` (clumps and clearings).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mask {
    pub scale_m: f64,
    pub cut: f64,
}

/// Where a scatter's candidates come from.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Pattern {
    /// One per cell of a grid, anywhere in the cell's middle (the default).
    Jitter,
    /// Planted rows (KIT_REQUESTS KR-011): rows `row_m` apart running along `bearing_deg` (a compass bearing), a
    /// candidate every `along_m`; `missing` of them are gone; `stagger` shifts every other row half a step.
    Rows {
        row_m: f64,
        along_m: f64,
        bearing_deg: f64,
        #[serde(default)]
        missing: f64,
        #[serde(default)]
        jitter_m: f64,
        #[serde(default)]
        stagger: bool,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sides {
    #[default]
    Left,
    Right,
    Both,
}

/// A gap in an `along_path`: from `at_m` along the path, `width_m` long (a gate).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gap {
    pub at_m: f64,
    pub width_m: f64,
}

/// One placement rule of a map's data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Stable, unique in the map, no `#`. Its pieces are `<id>#<n>`.
    pub id: String,
    /// `scatter`, `cluster`, `along_path`, `grid` or `patch`.
    pub tool: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seed: u32,
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
    /// What the placed things are there for, as a tag checks read (`camp`, `stranded_vehicle`, `supply_dump`,
    /// `perimeter`). A cluster must have one: every man-made thing is placed with a story (DIRECTION_LOG 66-69).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// The story in a line, for whoever reads the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,

    // where
    /// `scatter`, `patch`: a named area of the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    /// `along_path`: a named path of the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// `cluster`: the anchor.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array2")]
    pub at: Option<[f64; 2]>,
    /// `grid`: the middle of the first cell.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array2")]
    pub origin: Option<[f64; 2]>,
    /// `grid`, `cluster`: the rule's own turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw_deg: Option<f64>,

    // what
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<RulePiece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<RulePiece>,
    /// `along_path`: one continuous Path piece along the path (a fence, a road), cut at the `gaps`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<RulePiece>,
    /// `along_path`: a Path piece between each two placed pieces (a wire between pylons).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<RulePiece>,
    /// `cluster`: the piece on the anchor, the named parts standing where the author put them, and the ring of
    /// loose things round it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<RulePiece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<RulePiece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ring: Vec<RulePiece>,

    // scatter
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jitter: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub falloff: Option<Falloff>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Mask>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Pattern>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_within_m: Option<f64>,

    // along_path
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<Sides>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub stagger: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<Gap>,
    /// Settings for single placed pieces by their number (`each: { 3: { "fallen": true } }`: the fourth pylon).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub each: BTreeMap<u32, Settings>,

    // grid
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cols: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch_m: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<(u32, u32)>,

    // cluster
    /// How far the place reaches from its anchor (its outline; a part or a ring beyond it is a mistake).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_m: Option<f64>,

    // lee_of
    /// The pieces a drift gathers behind: a piece id, a rule id (all its pieces) or a kit id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lee_of: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_per_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_share: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_share: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlap_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_height_m: Option<f64>,

    // every tool
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw: Option<Yaw>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw_jitter_deg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jitter_m: Option<f64>,
    /// Only on ground this steep (degrees, low and high).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slope_deg: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub on_ground: bool,
    /// No piece on, in or this near what is built on the level (a building, a wall): the whole footprint, this much
    /// wider, has to drop onto the ground itself. A scatter has a default (`tools.ron`); the other tools only when
    /// it is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_m: Option<f64>,
    /// The pieces may stand on built things after all (rubble on a roof).
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_built: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avoid: Vec<Avoid>,
    /// Expanded ids that are left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<String>,
}

impl Rule {
    pub fn new(id: impl Into<String>, tool: impl Into<String>) -> Self {
        // every other field at its default, as the data would give it
        let text = format!("(id: {:?}, tool: {:?})", id.into(), tool.into());
        ron_opts().from_str(&text).expect("a bare rule parses")
    }

    /// The rule's single `piece` and its `pieces`, in that order.
    pub fn choices(&self) -> Vec<&RulePiece> {
        self.piece.iter().chain(&self.pieces).collect()
    }

    /// Every piece entry of the rule, whatever it is for.
    pub fn all_pieces(&self) -> Vec<&RulePiece> {
        self.piece
            .iter()
            .chain(&self.pieces)
            .chain(&self.span)
            .chain(&self.link)
            .chain(&self.centre)
            .chain(&self.parts)
            .chain(&self.ring)
            .collect()
    }

    /// The fields the data gives, by name (the shared ones left out): a tool refuses those it does not read.
    pub fn given(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        let mut add = |name: &'static str, given: bool| {
            if given {
                out.push(name)
            }
        };
        add("area", self.area.is_some());
        add("path", self.path.is_some());
        add("at", self.at.is_some());
        add("origin", self.origin.is_some());
        add("yaw_deg", self.yaw_deg.is_some());
        add("piece", self.piece.is_some());
        add("pieces", !self.pieces.is_empty());
        add("span", self.span.is_some());
        add("link", self.link.is_some());
        add("centre", self.centre.is_some());
        add("parts", !self.parts.is_empty());
        add("ring", !self.ring.is_empty());
        add("spacing_m", self.spacing_m.is_some());
        add("fill", self.fill.is_some());
        add("jitter", self.jitter.is_some());
        add("falloff", self.falloff.is_some());
        add("mask", self.mask.is_some());
        add("pattern", self.pattern.is_some());
        add("cover_within_m", self.cover_within_m.is_some());
        add("every_m", self.every_m.is_some());
        add("offset_m", self.offset_m.is_some());
        add("start_m", self.start_m.is_some());
        add("end_m", self.end_m.is_some());
        add("span_m", self.span_m.is_some());
        add("sides", self.sides.is_some());
        add("stagger", self.stagger);
        add("gaps", !self.gaps.is_empty());
        add("each", !self.each.is_empty());
        add("cols", self.cols.is_some());
        add("rows", self.rows.is_some());
        add("pitch_m", self.pitch_m.is_some());
        add("missing", self.missing.is_some());
        add("stack", self.stack.is_some());
        add("radius_m", self.radius_m.is_some());
        add("gap_m", self.gap_m.is_some());
        add("jitter_m", self.jitter_m.is_some());
        add("yaw_jitter_deg", self.yaw_jitter_deg.is_some());
        add("clear_m", self.clear_m.is_some());
        add("lee_of", !self.lee_of.is_empty());
        add("length_per_m", self.length_per_m.is_some());
        add("width_share", self.width_share.is_some());
        add("height_share", self.height_share.is_some());
        add("min_length_m", self.min_length_m.is_some());
        add("max_length_m", self.max_length_m.is_some());
        add("overlap_m", self.overlap_m.is_some());
        add("min_height_m", self.min_height_m.is_some());
        add("on_built", self.on_built);
        out
    }

    /// A number of the rule by its field's name (`None`: not given, or not a plain number).
    pub fn number(&self, key: &str) -> Option<f64> {
        match key {
            "spacing_m" => self.spacing_m,
            "fill" => self.fill,
            "jitter" => self.jitter,
            "cover_within_m" => self.cover_within_m,
            "every_m" => self.every_m,
            "offset_m" => self.offset_m,
            "start_m" => self.start_m,
            "end_m" => self.end_m,
            "span_m" => self.span_m,
            "cols" => self.cols.map(f64::from),
            "rows" => self.rows.map(f64::from),
            "missing" => self.missing,
            "radius_m" => self.radius_m,
            "gap_m" => self.gap_m,
            "jitter_m" => self.jitter_m,
            "yaw_jitter_deg" => self.yaw_jitter_deg,
            "yaw_deg" => self.yaw_deg,
            "clear_m" => self.clear_m,
            "length_per_m" => self.length_per_m,
            "width_share" => self.width_share,
            "height_share" => self.height_share,
            "min_length_m" => self.min_length_m,
            "max_length_m" => self.max_length_m,
            "overlap_m" => self.overlap_m,
            "min_height_m" => self.min_height_m,
            _ => None,
        }
    }

    /// What a document can say of a rule without the tools' data: an id, finite numbers, ranges the right way
    /// round. (What a tool reads and its ranges: [`Tools::check`].)
    pub fn validate(&self) -> Result<(), BuildError> {
        let bad = |what: String| Err(BuildError::Invalid(format!("Rule {}: {what}", self.id)));
        if self.id.is_empty() || self.id.contains('#') || self.tool.is_empty() || self.mode.is_empty() {
            return bad("needs an id (no #), a tool and a mode".into());
        }
        let numbers = [
            self.spacing_m,
            self.fill,
            self.jitter,
            self.cover_within_m,
            self.every_m,
            self.offset_m,
            self.start_m,
            self.end_m,
            self.span_m,
            self.missing,
            self.radius_m,
            self.gap_m,
            self.jitter_m,
            self.yaw_jitter_deg,
            self.yaw_deg,
            self.clear_m,
            self.length_per_m,
            self.width_share,
            self.height_share,
            self.min_length_m,
            self.max_length_m,
            self.overlap_m,
            self.min_height_m,
        ];
        let pairs = [self.at, self.origin, self.pitch_m.map(|p| [p.0, p.1]), self.slope_deg.map(|p| [p.0, p.1])];
        if numbers.iter().flatten().any(|v| !v.is_finite()) || pairs.iter().flatten().flatten().any(|v| !v.is_finite())
        {
            return bad("a number is not finite".into());
        }
        if self.clear_m.is_some_and(|c| !(0.0..=50.0).contains(&c)) {
            return bad("clear_m is 0 to 50 m".into());
        }
        if self.slope_deg.is_some_and(|(a, b)| a > b || a < 0.0 || b > 90.0) {
            return bad("slope_deg is (low, high) inside 0..90".into());
        }
        if self.stack.is_some_and(|(a, b)| a > b || a == 0) {
            return bad("stack is (low, high), 1 or more".into());
        }
        if let Some(Align::Slope { max_deg }) = self.align
            && !(0.0..=60.0).contains(&max_deg)
        {
            return bad("align: Slope(max_deg) is inside 0..60".into());
        }
        if let Some(f) = &self.falloff
            && !(f.over_m > 0.0 && (0.0..=1.0).contains(&f.to))
        {
            return bad("falloff needs over_m above 0 and to inside 0..1".into());
        }
        if let Some(m) = &self.mask
            && !(m.scale_m > 0.0 && (0.0..=1.0).contains(&m.cut))
        {
            return bad("mask needs scale_m above 0 and cut inside 0..1".into());
        }
        if let Some(Pattern::Rows { row_m, along_m, bearing_deg, missing, jitter_m, .. }) = self.pattern
            && !(row_m > 0.0
                && along_m > 0.0
                && bearing_deg.is_finite()
                && (0.0..=1.0).contains(&missing)
                && jitter_m >= 0.0
                && jitter_m.is_finite())
        {
            return bad("pattern: Rows needs row_m and along_m above 0, missing inside 0..1".into());
        }
        if let Some(Yaw::Steps(s)) = self.yaw
            && !(s > 0.0 && s <= 360.0)
        {
            return bad("yaw: Steps(deg) is above 0".into());
        }
        if self.avoid.iter().any(|a| !(a.metres() >= 0.0 && a.metres().is_finite())) {
            return bad("an avoid distance is 0 or more".into());
        }
        if self.gaps.iter().any(|g| !(g.at_m.is_finite() && g.width_m > 0.0 && g.width_m.is_finite())) {
            return bad("a gap needs at_m and a width_m above 0".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for p in self.all_pieces() {
            let bad = |what: &str| Err(BuildError::Invalid(format!("Rule {}, piece {}: {what}", self.id, p.kit)));
            if p.kit.is_empty() || !(p.weight >= 0.0 && p.weight.is_finite()) {
                return bad("needs a kit id and a weight of 0 or more");
            }
            if let Some(SizeSpan(a, b)) = p.size {
                let (a, b) = ([a.0, a.1, a.2], [b.0, b.1, b.2]);
                if (0..3).any(|k| !(a[k] > 0.0 && a[k] <= b[k] && b[k].is_finite())) {
                    return bad("size is (smallest, largest), all above 0");
                }
            }
            if p.count.is_some_and(|(a, b)| a > b)
                || p.radius_m.is_some_and(|(a, b)| !(a >= 0.0 && a <= b && b.is_finite()))
            {
                return bad("count and radius_m are (low, high)");
            }
            if p.arc_deg.is_some_and(|(a, b)| !(a.is_finite() && b.is_finite() && a <= b))
                || p.at.is_some_and(|a| !(a[0].is_finite() && a[1].is_finite()))
                || [p.lift_m, p.yaw_deg].iter().flatten().any(|v| !v.is_finite())
            {
                return bad("a number is not finite, or arc_deg is not (from, to)");
            }
        }
        for p in &self.parts {
            let name = p.id.as_deref().unwrap_or("");
            let ok = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !ok || !names.insert(name) || p.at.is_none() {
                return bad(format!(
                    "a part needs its own id (letters, digits, _; once in the rule) and `at`: {}",
                    p.kit
                ));
            }
        }
        Ok(())
    }
}

/// One placement tool as data: what it reads and its numbers (the builder's TOOLS tab is made from it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSchema {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// It places only pieces the catalog calls natural (`scatter`: DIRECTION_LOG 66).
    #[serde(default)]
    pub natural_only: bool,
    /// A rule of it must say what it is for (`cluster`).
    #[serde(default)]
    pub needs_purpose: bool,
    /// The rule fields it reads besides `Tools::shared`.
    pub fields: Vec<String>,
    /// Its numbers: default, range and step, by field name.
    #[serde(default)]
    pub numbers: Vec<SettingSchema>,
}

impl ToolSchema {
    /// A number's default (0 when the tool has no such number).
    pub fn default(&self, key: &str) -> f64 {
        match self.numbers.iter().find(|n| n.key == key).map(|n| &n.kind) {
            Some(Kind::Num { default, .. }) => *default,
            Some(Kind::Int { default, .. }) => *default as f64,
            _ => 0.0,
        }
    }
}

/// What counts as cover for `cover_within_m`, and how the open spots are looked for.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverRules {
    /// A colliding piece this high and this long or wide is cover.
    pub min_height_m: f64,
    pub min_width_m: f64,
    /// Open spots are looked for on a grid of this share of `cover_within_m`.
    pub sample_share: f64,
}

/// What is built on a level and what is its ground (`tools.ron` `built`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltRules {
    /// A surface more than this over the ground is built (a kerb or a slab lower than this is ground).
    pub step_m: f64,
    /// A footprint is probed for built things on a grid of this pitch.
    pub probe_m: f64,
    /// `cover_within_m` looks for standing buildings on a grid of this pitch.
    pub cover_probe_m: f64,
}

/// `assets/data/kit/tools.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tools {
    /// The most pieces one rule may place (the rest are dropped and the check says so).
    pub max_pieces: usize,
    /// A rule that placed under this share of what it wanted is starved.
    pub starved_share: f64,
    /// The ground's slope is measured this far to each side of a piece's pivot (m).
    pub slope_probe_m: f64,
    /// How often a cluster tries another spot for a ring piece that does not fit.
    pub cluster_tries: u32,
    pub cover: CoverRules,
    pub built: BuiltRules,
    /// The rule fields every tool reads.
    pub shared: Vec<String>,
    pub tools: Vec<ToolSchema>,
}

const TOOLS_RON: &str = include_str!("../../../../../assets/data/kit/tools.ron");

pub(crate) fn ron_opts() -> ron::Options {
    ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
}

impl Tools {
    pub fn parse(text: &str) -> Result<Self, String> {
        let t: Tools = ron_opts().from_str(text).map_err(|e| format!("tools.ron: {e}"))?;
        t.validate()?;
        Ok(t)
    }

    pub fn embedded() -> Self {
        Self::parse(TOOLS_RON).expect("game/assets/data/kit/tools.ron is valid")
    }

    /// The asset folder's `data/kit/tools.ron`; the built-in copy when the folder has none (a kit folder from
    /// before the tools). A file that does not parse is an error.
    pub fn try_load(assets_root: &Path) -> Result<Self, String> {
        let path = assets_root.join("data").join("kit").join("tools.ron");
        if !path.is_file() {
            return Ok(Self::embedded());
        }
        Self::parse(&std::fs::read_to_string(path).map_err(|e| format!("tools.ron: {e}"))?)
    }

    /// The asset folder's `data/kit/tools.ron`, else the built-in copy.
    pub fn load(assets_root: &Path) -> Self {
        Self::try_load(assets_root).unwrap_or_else(|e| {
            eprintln!("data/kit: {e}; using the built-in copy");
            Self::embedded()
        })
    }

    pub fn get(&self, id: &str) -> Option<&ToolSchema> {
        self.tools.iter().find(|t| t.id == id)
    }

    pub fn validate(&self) -> Result<(), String> {
        let c = &self.cover;
        if self.max_pieces == 0
            || !(self.starved_share >= 0.0 && self.starved_share <= 1.0)
            || !(self.slope_probe_m > 0.0)
            || self.cluster_tries == 0
            || !(c.min_height_m > 0.0 && c.min_width_m > 0.0 && c.sample_share > 0.0 && c.sample_share <= 1.0)
            || !(self.built.step_m >= 0.0 && self.built.probe_m >= 0.1 && self.built.cover_probe_m >= 0.5)
        {
            return Err("tools.ron: numbers out of range".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for t in &self.tools {
            if t.id.is_empty() || t.name.is_empty() || !ids.insert(&t.id) {
                return Err(format!("tools.ron: the tool {} is unnamed or there twice", t.id));
            }
            for n in &t.numbers {
                if !t.fields.contains(&n.key) && !self.shared.contains(&n.key) {
                    return Err(format!("tools.ron: {}: the number {} is not one of its fields", t.id, n.key));
                }
                if !matches!(n.kind, Kind::Num { .. } | Kind::Int { .. }) {
                    return Err(format!("tools.ron: {}: {} is not a number", t.id, n.key));
                }
                if let Some(why) = n.kind.problem(&n.kind.default_value()) {
                    return Err(format!("tools.ron: {}: {}'s default: {why}", t.id, n.key));
                }
            }
        }
        for id in ["scatter", "cluster", "along_path", "grid", "patch", "lee_of"] {
            if !ids.contains(&id.to_string()) {
                return Err(format!("tools.ron: the tool {id} is missing"));
            }
        }
        Ok(())
    }

    /// Why `rule` is not a rule of `tool` (`None`: it is): a field the tool does not read, a number outside its
    /// range.
    pub fn check(&self, rule: &Rule, tool: &ToolSchema) -> Option<String> {
        for name in rule.given() {
            if !tool.fields.iter().any(|f| f == name) && !self.shared.iter().any(|f| f == name) {
                return Some(format!("the tool {} does not read `{name}`", tool.id));
            }
        }
        for n in &tool.numbers {
            if let Some(v) = rule.number(&n.key)
                && let Some(why) = n.kind.problem(&super::Value::Num(v))
            {
                return Some(format!("{}: {why}", n.key));
            }
        }
        None
    }
}

/// What a rule did: `kit_check --expand` prints it, the builder draws its outline.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RuleReport {
    pub id: String,
    pub tool: String,
    pub purpose: Option<String>,
    pub mode: String,
    /// Spots the tool looked at (a scatter's cells inside its area, a path's stations, a grid's cells).
    pub candidates: usize,
    /// Those it meant to fill (after `fill`, `mask`, `missing`, gaps).
    pub wanted: usize,
    /// Pieces it placed.
    pub placed: usize,
    /// Its pieces that the document gives itself (an explicit piece with the same id wins).
    pub pinned: usize,
    /// Its pieces the rule's `except` leaves out.
    pub excepted: usize,
    /// Why spots stayed empty: `fill`, `mask`, `missing`, `gap`, `slope`, `no_ground`, `avoid`, `crowded`.
    pub rejected: BTreeMap<String, usize>,
    /// `cover_within_m`: pieces added for cover, and open spots that still have none in reach.
    pub cover_added: usize,
    pub cover_open: usize,
    /// Placed pieces by kit id.
    pub by_kit: BTreeMap<String, usize>,
    /// The placed pieces' ids, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
    /// What the builder draws for the rule: its area's outline, its path, its grid's corners, a cluster's reach.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<[f64; 2]>,
    pub closed: bool,
    /// A cluster's anchor, a grid's origin.
    pub anchor: Option<[f64; 2]>,
}

impl RuleReport {
    pub fn reject(&mut self, why: &str) {
        *self.rejected.entry(why.to_string()).or_default() += 1;
    }
}

/// Why a spot is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refuse {
    NoGround,
    Slope,
    Avoid,
    /// On, in or too near something built on the level.
    Built,
}

impl Refuse {
    pub fn name(self) -> &'static str {
        match self {
            Refuse::NoGround => "no_ground",
            Refuse::Slope => "slope",
            Refuse::Avoid => "avoid",
            Refuse::Built => "built",
        }
    }
}

/// Something already on the map that a rule may have to keep clear of.
#[derive(Debug, Clone, PartialEq)]
pub struct Obstacle {
    pub id: String,
    pub kit: String,
    pub shape: Shape,
    /// A circle round the shape.
    pub centre: P,
    pub radius: f64,
    /// It stops a bullet and is big enough to stand behind.
    pub cover: bool,
    /// How high it stands (its box).
    pub height: f64,
}

/// The pieces placed so far: the document's own, then each rule's as it expands.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub pieces: Vec<Obstacle>,
}

/// The footprint size (length, width, height) a rule piece would have: its own, or its schema's default.
pub fn default_size(catalog: &Catalog, kit: &str, fallback: Option<&str>) -> [f64; 3] {
    let schema = catalog.get(kit).or_else(|| fallback.and_then(|f| catalog.get(f)));
    let d = schema.map_or(catalog.kit.request.size, |s| s.size.default);
    [d.0, d.1, d.2]
}

fn schema_of<'a>(catalog: &'a Catalog, kit: &str, fallback: Option<&str>) -> Option<&'a PieceSchema> {
    catalog.get(kit).or_else(|| fallback.and_then(|f| catalog.get(f)))
}

impl Scene {
    pub fn add(&mut self, piece: &KitPiece, catalog: &Catalog, tools: &Tools) {
        let schema = schema_of(catalog, &piece.kit, piece.fallback.as_deref());
        let d = default_size(catalog, &piece.kit, piece.fallback.as_deref());
        let collides = piece.collides && schema.is_none_or(|s| s.collision != Collision::None);
        let height = piece.dimensions_m.map_or(d[2], |s| s[2]);
        let (shape, cover) = if !piece.points.is_empty() {
            if !collides {
                return;
            }
            let pts: Vec<P> = piece.points.iter().map(|p| [p[0], p[1]]).collect();
            (Shape::Line(pts, piece.width_m.unwrap_or(d[1]) / 2.0), false)
        } else if !piece.outline.is_empty() {
            return;
        } else {
            let size = piece.dimensions_m.unwrap_or(d);
            let solid = collides && schema.is_none_or(|s| !matches!(s.collision, Collision::Trunk { .. }));
            let c = &tools.cover;
            let cover = solid && size[2] >= c.min_height_m && size[0].max(size[1]) >= c.min_width_m;
            let foot =
                geom::footprint([piece.position[0], piece.position[1]], [size[0] / 2.0, size[1] / 2.0], piece.yaw_deg);
            (Shape::Fill(foot.to_vec()), cover)
        };
        let (centre, radius) = shape.bounds();
        self.pieces.push(Obstacle {
            id: piece.id.clone(),
            kit: piece.kit.clone(),
            shape,
            centre,
            radius,
            cover,
            height,
        });
    }
}

/// What one `avoid` entry keeps clear of, as shapes.
struct Keep {
    metres: f64,
    shapes: Vec<(Shape, P, f64)>,
}

/// What the tools share while one rule expands.
pub struct Ctx<'a> {
    pub doc: &'a Placements,
    pub catalog: &'a Catalog,
    pub tools: &'a Tools,
    pub tool: &'a ToolSchema,
    pub rule: &'a Rule,
    pub ground: &'a dyn Fn(f64, f64) -> Option<f64>,
    /// How high what is built at a spot stands over the ground there (0: bare ground, or none).
    pub built: &'a dyn Fn(f64, f64) -> f64,
    pub env: Env,
    pub rng: Stream,
    /// The cover standing before this rule (middles and radii), for `cover_within_m`.
    pub standing_cover: Vec<(P, f64)>,
    /// The pieces standing before this rule, but for its own pins (`lee_of` reads them).
    pub standing: Vec<Obstacle>,
    keeps: Vec<Keep>,
}

/// The draws every tool makes for a candidate (each tool's own count from 16).
pub mod draw {
    pub const PICK: u32 = 1;
    pub const SIZE: u32 = 2;
    pub const YAW: u32 = 3;
    pub const YAW_JITTER: u32 = 4;
    pub const JITTER_X: u32 = 5;
    pub const JITTER_Y: u32 = 6;
    pub const KEEP: u32 = 7;
    pub const MISSING: u32 = 8;
    pub const COUNT: u32 = 9;
    pub const STACK: u32 = 10;
}

impl<'a> Ctx<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        doc: &'a Placements,
        catalog: &'a Catalog,
        tools: &'a Tools,
        tool: &'a ToolSchema,
        rule: &'a Rule,
        ground: &'a dyn Fn(f64, f64) -> Option<f64>,
        built: &'a dyn Fn(f64, f64) -> f64,
        scene: &Scene,
    ) -> Self {
        let line = |pts: &[[f64; 3]]| pts.iter().map(|p| [p[0], p[1]]).collect::<Vec<P>>();
        let own = format!("{}#", rule.id);
        let mut keeps = Vec::new();
        for a in &rule.avoid {
            let mut shapes: Vec<Shape> = Vec::new();
            match a {
                Avoid::Routes(_) => {
                    for p in doc.paths.iter().filter(|p| p.tags.iter().any(|t| t == "route")) {
                        shapes.push(Shape::Line(line(&p.points), p.width_m / 2.0));
                    }
                }
                Avoid::Spawns(_) => {
                    shapes.extend(doc.spawns.iter().map(|s| Shape::Disc([s.position[0], s.position[1]], 0.0)))
                }
                Avoid::Extracts(_) => {
                    shapes.extend(doc.extracts.iter().map(|s| Shape::Disc([s.position[0], s.position[1]], s.radius_m)))
                }
                Avoid::Loot(_) => {
                    shapes.extend(doc.loot_spots.iter().map(|s| Shape::Disc([s.position[0], s.position[1]], 0.0)))
                }
                // an explicit piece with one of this rule's ids is the rule's own (a pin): not in its way
                Avoid::Pieces(_) => {
                    shapes.extend(scene.pieces.iter().filter(|o| !o.id.starts_with(&own)).map(|o| o.shape.clone()))
                }
                Avoid::Kits(kits, _) => shapes.extend(
                    scene
                        .pieces
                        .iter()
                        .filter(|o| !o.id.starts_with(&own) && kits.contains(&o.kit))
                        .map(|o| o.shape.clone()),
                ),
                Avoid::Tags(tags, _) => {
                    let has = |own: &[String]| own.iter().any(|t| tags.contains(t));
                    for p in doc.paths.iter().filter(|p| has(&p.tags)) {
                        shapes.push(Shape::Line(line(&p.points), p.width_m / 2.0));
                    }
                    for a in doc.areas.iter().filter(|a| has(&a.tags)) {
                        shapes.push(Shape::Fill(a.outline.clone()));
                    }
                }
                Avoid::Paths(ids, _) => {
                    for p in doc.paths.iter().filter(|p| ids.contains(&p.id)) {
                        shapes.push(Shape::Line(line(&p.points), p.width_m / 2.0));
                    }
                }
                Avoid::Areas(ids, _) => {
                    for a in doc.areas.iter().filter(|a| ids.contains(&a.id)) {
                        shapes.push(Shape::Fill(a.outline.clone()));
                    }
                }
            }
            let shapes = shapes
                .into_iter()
                .map(|s| {
                    let (c, r) = s.bounds();
                    (s, c, r)
                })
                .collect();
            keeps.push(Keep { metres: a.metres(), shapes });
        }
        Ctx {
            doc,
            catalog,
            tools,
            tool,
            rule,
            ground,
            built,
            env: doc.env.clone().unwrap_or_default(),
            rng: Stream::new(doc.seed, &rule.id, rule.seed),
            standing_cover: scene.pieces.iter().filter(|o| o.cover).map(|o| (o.centre, o.radius)).collect(),
            standing: scene.pieces.iter().filter(|o| !o.id.starts_with(&own)).cloned().collect(),
            keeps,
        }
    }

    /// A number of the rule, or the tool's default for it.
    pub fn num(&self, key: &str) -> f64 {
        self.rule.number(key).unwrap_or_else(|| self.tool.default(key))
    }

    /// How far the rule's pieces keep from built things (`None`: they need not): its `clear_m`, or its tool's.
    pub fn built_clear(&self) -> Option<f64> {
        if !self.rule.on_ground || self.rule.on_built {
            return None;
        }
        self.rule
            .clear_m
            .or_else(|| self.tool.numbers.iter().any(|n| n.key == "clear_m").then(|| self.tool.default("clear_m")))
    }

    /// Whether anything built stands under the footprint of `size` at `pos`, made `clear` wider all round: probed
    /// on a grid of `tools.ron` `built.probe_m`, its edges and corners always.
    pub fn on_built(&self, pos: P, size: [f64; 3], yaw_deg: f64, clear: f64) -> bool {
        let b = &self.tools.built;
        let half = [size[0] / 2.0 + clear, size[1] / 2.0 + clear];
        let n = |h: f64| ((2.0 * h / b.probe_m).ceil() as i64).max(1);
        let (nx, ny) = (n(half[0]), n(half[1]));
        for i in 0..=nx {
            for j in 0..=ny {
                let local =
                    [-half[0] + 2.0 * half[0] * i as f64 / nx as f64, -half[1] + 2.0 * half[1] * j as f64 / ny as f64];
                let p = geom::add(pos, geom::turn(local, yaw_deg));
                if (self.built)(p[0], p[1]) > b.step_m {
                    return true;
                }
            }
        }
        false
    }

    /// Whether the footprint keeps every `avoid` distance.
    pub fn clear(&self, foot: &[P]) -> bool {
        let (c, r) = Shape::Fill(foot.to_vec()).bounds();
        self.keeps.iter().all(|k| {
            k.shapes
                .iter()
                .all(|(shape, sc, sr)| geom::dist(c, *sc) - r - sr >= k.metres || shape.clearance(foot) >= k.metres)
        })
    }

    /// The piece of the rule's choices for candidate `key`, with its footprint box (the rule's size span at this
    /// candidate's draw, or the schema's default) and whether that box is the rule's own.
    pub fn choose<'r>(&self, choices: &[&'r RulePiece], key: (i64, i64)) -> (&'r RulePiece, [f64; 3], bool) {
        let weights: Vec<f64> = choices.iter().map(|c| c.weight).collect();
        let rp = choices[self.rng.pick(key.0, key.1, draw::PICK, &weights)];
        let (size, own) = self.size(rp, key);
        (rp, size, own)
    }

    pub fn size(&self, rp: &RulePiece, key: (i64, i64)) -> ([f64; 3], bool) {
        match rp.size {
            Some(span) => (span.at(self.rng.unit(key.0, key.1, draw::SIZE)), true),
            None => (default_size(self.catalog, &rp.kit, rp.fallback.as_deref()), false),
        }
    }

    /// A piece's yaw: the rule's `yaw` (or `default`), for candidate `key` at `pos`. `along`: the way the rule's
    /// line runs there; `centre`: the rule's middle as seen from there.
    pub fn yaw(&self, yaw: &Yaw, key: (i64, i64), pos: P, along: Option<P>, centre: Option<P>) -> f64 {
        let toward = |q: P| atan2_deg(q[1] - pos[1], q[0] - pos[0]);
        let base = match yaw {
            Yaw::Random => self.rng.unit(key.0, key.1, draw::YAW) * 360.0,
            Yaw::Fixed(d) => *d,
            Yaw::Steps(step) => {
                let n = (360.0 / step).floor().max(1.0);
                (self.rng.unit(key.0, key.1, draw::YAW) * n).floor() * step
            }
            // a compass bearing the wind comes from; the piece's length points the way it blows
            Yaw::Wind { spread_deg } => {
                270.0 - self.env.wind_from_deg as f64 + self.rng.signed(key.0, key.1, draw::YAW) * spread_deg
            }
            Yaw::Face(Facing::Point(q)) => toward(q.0),
            Yaw::Face(Facing::Path(id)) => match self.doc.paths.iter().find(|p| &p.id == id) {
                Some(p) => toward(geom::Line::new(&p.points).nearest(pos)),
                None => 0.0,
            },
            Yaw::Face(Facing::Along) => along.map_or(0.0, |d| atan2_deg(d[1], d[0])),
            Yaw::Face(Facing::Centre) => centre.map_or(0.0, toward),
            Yaw::Face(Facing::Out) => centre.map_or(0.0, |c| toward(c) + 180.0),
        };
        let jitter = self.rule.yaw_jitter_deg.unwrap_or(0.0);
        let turn = if jitter > 0.0 { self.rng.signed(key.0, key.1, draw::YAW_JITTER) * jitter } else { 0.0 };
        round3(wrap_deg(base + turn))
    }

    /// Whether a piece may stand at `pos` (its footprint `size`, turned `yaw_deg`): ground under it, the slope
    /// inside `slope_deg`, every `avoid` distance kept, nothing built under it ([`Ctx::built_clear`]). Gives the tilt that lays it on gentle ground (`align`).
    pub fn admit(&self, pos: P, size: [f64; 3], yaw_deg: f64, avoid: bool) -> Result<Option<[f64; 2]>, Refuse> {
        let rule = self.rule;
        let mut tilt = None;
        let wants_slope = rule.slope_deg.is_some() || matches!(rule.align, Some(Align::Slope { .. }));
        if rule.on_ground || wants_slope {
            let g = (self.ground)(pos[0], pos[1]);
            if g.is_none() && rule.on_ground {
                return Err(Refuse::NoGround);
            }
            if wants_slope && g.is_some() {
                let h = self.tools.slope_probe_m;
                let at = |dx: f64, dy: f64| (self.ground)(pos[0] + dx, pos[1] + dy);
                let (Some(e), Some(w), Some(n), Some(s)) = (at(h, 0.0), at(-h, 0.0), at(0.0, h), at(0.0, -h)) else {
                    return Err(Refuse::NoGround);
                };
                let (gx, gy) = ((e - w) / (2.0 * h), (n - s) / (2.0 * h));
                let grade = (gx * gx + gy * gy).sqrt();
                let slope = atan2_deg(grade, 1.0);
                if let Some((lo, hi)) = rule.slope_deg
                    && (slope < lo || slope > hi)
                {
                    return Err(Refuse::Slope);
                }
                if let Some(Align::Slope { max_deg }) = rule.align
                    && grade > 1e-4
                {
                    // the ground's normal, leaned no further than max_deg, in the piece's own turned frame
                    let lean = slope.min(max_deg);
                    let (sl, cl) = sin_cos_deg(lean);
                    let up_hill = [gx / grade, gy / grade];
                    let n_world = [-up_hill[0] * sl, -up_hill[1] * sl];
                    let n = geom::turn(n_world, -yaw_deg);
                    let a = -asin_deg(n[1]);
                    let b = atan2_deg(n[0], cl);
                    tilt = Some([round3(a), round3(b)]);
                }
            }
        }
        if avoid && !self.keeps.is_empty() {
            let foot = geom::footprint(pos, [size[0] / 2.0, size[1] / 2.0], yaw_deg);
            if !self.clear(&foot) {
                return Err(Refuse::Avoid);
            }
        }
        if avoid
            && let Some(clear) = self.built_clear()
            && self.on_built(pos, size, yaw_deg, clear)
        {
            return Err(Refuse::Built);
        }
        Ok(tilt)
    }

    /// The kit piece a rule places.
    #[allow(clippy::too_many_arguments)]
    pub fn piece(
        &self,
        suffix: &str,
        rp: &RulePiece,
        pos: P,
        lift_m: f64,
        size: Option<[f64; 3]>,
        yaw_deg: f64,
        tilt: Option<[f64; 2]>,
        extra: Option<&Settings>,
    ) -> KitPiece {
        let mut p = KitPiece::new(
            format!("{}#{suffix}", self.rule.id),
            rp.kit.clone(),
            [round3(pos[0]), round3(pos[1]), round3(lift_m + rp.lift_m.unwrap_or(0.0))],
        );
        p.dimensions_m = size;
        p.yaw_deg = round3(yaw_deg);
        p.tilt_deg = tilt;
        p.collides = rp.collides;
        p.mode = self.rule.mode.clone();
        p.on_ground = self.rule.on_ground;
        p.settings = rp.settings.clone();
        if let Some(extra) = extra {
            p.settings.0.extend(extra.0.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        p.fallback = rp.fallback.clone();
        p
    }
}

/// What a tool gives back: the pieces it would place, in order.
#[derive(Debug, Default)]
pub struct Out {
    pub pieces: Vec<KitPiece>,
    /// Problems of the rule itself (`rule_no_target`, `rule_invalid`), as code and message.
    pub problems: Vec<(&'static str, String)>,
}

/// `patch`: one Area piece over a named area.
pub fn patch(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let Some(area) = rule.area.as_ref().and_then(|id| cx.doc.areas.iter().find(|a| &a.id == id)) else {
        out.problems.push(("rule_no_target", format!("no area {:?} in the document", rule.area)));
        return;
    };
    let Some(rp) = rule.piece.as_ref() else {
        out.problems.push(("rule_invalid", "a patch needs its `piece`".into()));
        return;
    };
    report.outline = area.outline.clone();
    report.closed = true;
    report.candidates = 1;
    report.wanted = 1;
    let mut p = cx.piece("patch", rp, area.outline[0], 0.0, None, 0.0, None, None);
    p.position = [0.0, 0.0, round3(rp.lift_m.unwrap_or(0.0))];
    p.outline = area.outline.iter().map(|q| [round3(q[0]), round3(q[1])]).collect();
    if let Some(span) = rp.size {
        // only its height means anything: the outline is its length and width
        p.dimensions_m = Some(span.at(0.0));
    }
    out.pieces.push(p);
}
