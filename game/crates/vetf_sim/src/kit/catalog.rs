//! The kit's catalog: every piece's schema, from `assets/data/kit/<group>.ron`, and the kit-wide numbers of
//! `assets/data/kit/kit.ron` (MAP_KIT.md 1.2). Changing a default, a range or a budget needs no build.

use super::{Settings, Value};
use crate::penetration::Phys;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// How a piece is placed: in a box, along a line, or over an area.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    #[default]
    Box,
    Path,
    Area,
}

/// What of a piece collides (MAP_KIT.md 1.5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Collision {
    /// The piece's own box (its first part's material).
    #[default]
    Box,
    /// The piece's solids function ([`super::solids::SOLIDS`]): each solid names its part.
    Solids,
    /// An upright cylinder at the pivot; the rest (a tree's crown) does not collide.
    Trunk { radius_m: f32 },
    /// Art only.
    None,
}

/// One setting's kind, with its default and range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Num {
        default: f64,
        min: f64,
        max: f64,
        #[serde(default)]
        step: f64,
    },
    Int {
        default: i64,
        min: i64,
        max: i64,
    },
    Bool {
        default: bool,
    },
    /// A palette name.
    Paint {
        default: String,
    },
    Choice {
        default: String,
        of: Vec<String>,
    },
    Text {
        #[serde(default)]
        default: String,
        max_len: usize,
    },
    /// A low and a high, both inside `min..=max`.
    Range {
        default: (f64, f64),
        min: f64,
        max: f64,
    },
    /// Up to `max` entries (a building's openings); the piece's code reads each entry.
    List {
        max: usize,
    },
}

impl Kind {
    pub fn default_value(&self) -> Value {
        match self {
            Kind::Num { default, .. } => Value::Num(*default),
            Kind::Int { default, .. } => Value::Num(*default as f64),
            Kind::Bool { default } => Value::Bool(*default),
            Kind::Paint { default } | Kind::Choice { default, .. } | Kind::Text { default, .. } => {
                Value::Text(default.clone())
            }
            Kind::Range { default, .. } => Value::List(vec![Value::Num(default.0), Value::Num(default.1)]),
            Kind::List { .. } => Value::List(Vec::new()),
        }
    }

    /// Why `v` is not a value of this kind (`None`: it is).
    pub fn problem(&self, v: &Value) -> Option<String> {
        match (self, v) {
            (Kind::Num { min, max, .. }, Value::Num(n)) => {
                (!n.is_finite() || n < min || n > max).then(|| format!("{n} is outside {min}..{max}"))
            }
            (Kind::Int { min, max, .. }, Value::Num(n)) => (n.fract() != 0.0 || *n < *min as f64 || *n > *max as f64)
                .then(|| format!("{n} is not a whole number in {min}..{max}")),
            (Kind::Bool { .. }, Value::Bool(_)) => None,
            (Kind::Paint { .. }, Value::Text(t)) => t.is_empty().then(|| "an empty paint name".to_string()),
            (Kind::Choice { of, .. }, Value::Text(t)) => {
                (!of.contains(t)).then(|| format!("\"{t}\" is not one of {of:?}"))
            }
            (Kind::Text { max_len, .. }, Value::Text(t)) => {
                (t.chars().count() > *max_len).then(|| format!("longer than {max_len} characters"))
            }
            (Kind::Range { min, max, .. }, Value::List(l)) => match l.as_slice() {
                [Value::Num(a), Value::Num(b)] if a <= b && a >= min && b <= max => None,
                _ => Some(format!("needs (low, high) inside {min}..{max}")),
            },
            (Kind::List { max }, Value::List(l)) => (l.len() > *max).then(|| format!("more than {max} entries")),
            _ => Some("the wrong kind of value".to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingSchema {
    pub key: String,
    pub kind: Kind,
    #[serde(default)]
    pub about: String,
}

/// A piece's default size and its limits: length (s), width (t), height (z), metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeRange {
    pub default: (f64, f64, f64),
    pub min: (f64, f64, f64),
    pub max: (f64, f64, f64),
}

/// One physical part of a piece (DIRECTION_LOG 65): what bullets meet there (`penetration.ron`'s ids). A cabin's
/// walls are `wood_thin`, its windows `glass`, its roof `sheet_metal`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartSchema {
    pub name: String,
    pub phys: String,
    /// It stops players only: bullets and sight pass (a wire mesh). Its solids are player clips.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub clip: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceSchema {
    pub id: String,
    pub name: String,
    pub group: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub place: Place,
    pub size: SizeRange,
    #[serde(default)]
    pub settings: Vec<SettingSchema>,
    #[serde(default)]
    pub collision: Collision,
    /// The piece's physical parts, each with its material. A `Box` or `Trunk` piece's solid is its first part; a
    /// `Solids` piece's solids each name one. Empty only for an art-only piece.
    #[serde(default)]
    pub parts: Vec<PartSchema>,
    /// It hides a player and stops nothing, by the user's choice (foliage: DIRECTION_LOG 64): the `fake_cover`
    /// check leaves it alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sight_cover: bool,
    /// A marker that hides nothing whatever its box (stakes and rope, a flat strip with thin poles): the
    /// `fake_cover` check leaves it alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub see_through: bool,
    /// A piece drafted from a request that the user has not approved yet (DIRECTION_LOG 64): it shows on kit
    /// sheets; the check refuses it in a map's dressing (`draft_piece`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
    /// Whether it is natural detail (a rock, a drift, a tree, scrub), which a `scatter` may strew; everything else
    /// is man-made and is placed with a story (DIRECTION_LOG 66). None: as its group is in `kit.ron`
    /// `natural_groups` ([`Catalog::is_natural`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natural: Option<bool>,
    /// Triangles at the default size and full detail (a test holds it; the check adds them up per chunk).
    pub budget_tris: u32,
    /// Older ids that mean this piece (a merged request; a renamed piece is never removed).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wants: Vec<String>,
}

impl PieceSchema {
    pub fn setting(&self, key: &str) -> Option<&SettingSchema> {
        self.settings.iter().find(|s| s.key == key)
    }

    /// Every setting at its default.
    pub fn defaults(&self) -> Settings {
        Settings(self.settings.iter().map(|s| (s.key.clone(), s.kind.default_value())).collect())
    }

    /// Whether the piece's material at `part` is a glass (its solid is then its own breakable pane).
    pub fn part_is_glass(&self, part: usize) -> bool {
        self.parts.get(part).is_some_and(|p| p.phys.starts_with("glass"))
    }
}

/// Art that does not collide must not look like cover (MAP_KIT.md 1.5): low, thin or overhead.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtOnly {
    pub max_rise_m: f64,
    pub max_thick_m: f64,
    pub head_clear_m: f64,
}

/// What an unknown kit id draws with no `fallback`: its box in hazard stripes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestLook {
    pub size: (f64, f64, f64),
    pub stripe_m: f64,
    pub phys: String,
}

/// A kit sheet: pieces in a row on a bench, a picture each.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetRules {
    /// Between two pieces, and the bench's floor around the row (m).
    pub gap_m: f64,
    pub floor_margin_m: f64,
    /// A piece's picture is taken from its largest side times this, plus `view_back_m`, away; the eye this share
    /// of that distance up.
    pub view_dist: f64,
    pub view_back_m: f64,
    pub view_up: f64,
    pub fov_deg: f32,
    /// The striped post beside each piece, for scale (m): a standing player's height.
    pub figure_m: (f64, f64, f64),
}

/// `assets/data/kit/kit.ron`: the kit-wide numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KitRules {
    /// The side of a drawing chunk, metres.
    pub chunk_m: f64,
    /// Beyond this a chunk draws its far detail.
    pub far_m: f64,
    pub chunk_tris_max: u32,
    /// A map's triangle cap when its header gives none.
    pub map_tris_max: u32,
    pub art_only: ArtOnly,
    /// How far a `Box` piece's art may reach past its box.
    pub trim_m: f64,
    /// Bumped when a placement tool's result would change.
    pub rules_version: u32,
    /// How far above a piece the ground is looked for when it is `on_ground`, and how far down.
    pub ground_probe_m: (f64, f64),
    pub request: RequestLook,
    /// The kit sheet's layout (capture's `kit_sheet` jobs).
    pub sheet: SheetRules,
    /// The comment pins' numbers ([`super::pins`]).
    pub pins: super::pins::PinRules,
    /// The groups whose pieces are natural detail unless a piece says otherwise (`natural: false`): what a
    /// `scatter` may place.
    #[serde(default)]
    pub natural_groups: Vec<String>,
    /// Each check's severity where it is not the default ("error" or "warning").
    #[serde(default)]
    pub severity: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFile {
    pieces: Vec<PieceSchema>,
}

const KIT_RON: &str = include_str!("../../../../assets/data/kit/kit.ron");
/// The group files built in (tests; the game reads the asset folder). A new group file is added here.
const GROUPS: &[(&str, &str)] = &[
    ("drafts.ron", include_str!("../../../../assets/data/kit/drafts.ron")),
    ("forest.ron", include_str!("../../../../assets/data/kit/forest.ron")),
    ("mission.ron", include_str!("../../../../assets/data/kit/mission.ron")),
    ("buildings.ron", include_str!("../../../../assets/data/kit/buildings.ron")),
    ("site.ron", include_str!("../../../../assets/data/kit/site.ron")),
    ("snow.ron", include_str!("../../../../assets/data/kit/snow.ron")),
    ("works.ron", include_str!("../../../../assets/data/kit/works.ron")),
    ("field.ron", include_str!("../../../../assets/data/kit/field.ron")),
    ("small.ron", include_str!("../../../../assets/data/kit/small.ron")),
    ("woods.ron", include_str!("../../../../assets/data/kit/woods.ron")),
    ("yard.ron", include_str!("../../../../assets/data/kit/yard.ron")),
];
/// Files in `data/kit/` that are not groups of pieces.
const NOT_GROUPS: &[&str] = &["kit.ron", "tools.ron", "paints.ron"];

#[derive(Debug, Clone, PartialEq)]
pub struct Catalog {
    pub kit: KitRules,
    pub pieces: BTreeMap<String, PieceSchema>,
    aliases: BTreeMap<String, String>,
}

fn ron_opts() -> ron::Options {
    ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
}

impl Catalog {
    /// From texts: `kit.ron`'s and each group file's (name, text).
    pub fn parse(kit: &str, groups: &[(String, String)]) -> Result<Self, String> {
        let kit: KitRules = ron_opts().from_str(kit).map_err(|e| format!("kit.ron: {e}"))?;
        let mut pieces = BTreeMap::new();
        let mut aliases = BTreeMap::new();
        for (name, text) in groups {
            let file: GroupFile = ron_opts().from_str(text).map_err(|e| format!("{name}: {e}"))?;
            for p in file.pieces {
                for a in &p.aliases {
                    aliases.insert(a.clone(), p.id.clone());
                }
                if pieces.contains_key(&p.id) {
                    return Err(format!("{name}: the kit id {} is there twice", p.id));
                }
                pieces.insert(p.id.clone(), p);
            }
        }
        let c = Catalog { kit, pieces, aliases };
        c.validate()?;
        Ok(c)
    }

    pub fn embedded() -> Self {
        let groups: Vec<_> = GROUPS.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
        Self::parse(KIT_RON, &groups).expect("game/assets/data/kit is valid")
    }

    /// The asset folder's `data/kit/` (every group file there, in name order), else the built-in copy.
    pub fn load(assets_root: &Path) -> Self {
        match Self::try_load(assets_root) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("data/kit: {e}; using the built-in copy");
                Self::embedded()
            }
        }
    }

    pub fn try_load(assets_root: &Path) -> Result<Self, String> {
        let dir = assets_root.join("data").join("kit");
        let kit = std::fs::read_to_string(dir.join("kit.ron")).map_err(|e| format!("kit.ron: {e}"))?;
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.ends_with(".ron") && !n.starts_with('.') && !NOT_GROUPS.contains(&n.as_str()))
            .collect();
        names.sort();
        let mut groups = Vec::new();
        for n in names {
            let text = std::fs::read_to_string(dir.join(&n)).map_err(|e| format!("{n}: {e}"))?;
            groups.push((n, text));
        }
        Self::parse(&kit, &groups)
    }

    /// The schema of a kit id (or of the id it is an alias of).
    pub fn get(&self, id: &str) -> Option<&PieceSchema> {
        self.pieces.get(id).or_else(|| self.aliases.get(id).and_then(|real| self.pieces.get(real)))
    }

    /// Whether a piece is natural detail: its own `natural`, else its group's (`kit.ron` `natural_groups`).
    pub fn is_natural(&self, schema: &PieceSchema) -> bool {
        schema.natural.unwrap_or_else(|| self.kit.natural_groups.contains(&schema.group))
    }

    /// Ids unique (aliases too), sizes and defaults inside their ranges, every part with a known material.
    pub fn validate(&self) -> Result<(), String> {
        let k = &self.kit;
        if !(k.chunk_m > 1.0 && k.far_m > 0.0 && k.trim_m >= 0.0 && k.request.stripe_m > 0.0)
            || k.ground_probe_m.0 < 0.0
            || k.ground_probe_m.1 <= 0.0
            || Phys::from_id(&k.request.phys).is_none()
        {
            return Err("kit.ron: numbers out of range".into());
        }
        if k.severity.values().any(|s| s != "error" && s != "warning") {
            return Err("kit.ron: a severity is \"error\" or \"warning\"".into());
        }
        for (alias, real) in &self.aliases {
            if self.pieces.contains_key(alias) || !self.pieces.contains_key(real) {
                return Err(format!("the alias {alias} is also a kit id"));
            }
        }
        for p in self.pieces.values() {
            let bad = |what: String| Err(format!("kit piece {}: {what}", p.id));
            let ok_id = |s: &str| {
                !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
            };
            if !ok_id(&p.id) || p.name.is_empty() || p.group.is_empty() {
                return bad("needs an id (lowercase, digits, _ and .), a name and a group".into());
            }
            let (d, lo, hi) = (p.size.default, p.size.min, p.size.max);
            let axes = [(d.0, lo.0, hi.0), (d.1, lo.1, hi.1), (d.2, lo.2, hi.2)];
            if axes.iter().any(|(d, lo, hi)| !(*lo > 0.0 && lo <= d && d <= hi && hi.is_finite())) {
                return bad("its default size must be inside min..max, all above 0".into());
            }
            let mut keys = std::collections::BTreeSet::new();
            for s in &p.settings {
                if s.key.is_empty() || !keys.insert(&s.key) {
                    return bad(format!("the setting {} is empty or there twice", s.key));
                }
                if let Kind::Num { step, .. } = s.kind
                    && !(step >= 0.0)
                {
                    return bad(format!("setting {}: a step is 0 or more", s.key));
                }
                if let Some(why) = s.kind.problem(&s.kind.default_value()) {
                    return bad(format!("setting {}: its default: {why}", s.key));
                }
            }
            // a material per part (DIRECTION_LOG 65)
            if p.collision != Collision::None && p.parts.is_empty() {
                return bad("it collides, so it needs at least one part with a material".into());
            }
            let mut names = std::collections::BTreeSet::new();
            for part in &p.parts {
                if part.name.is_empty() || !names.insert(&part.name) {
                    return bad(format!("the part {} is empty or there twice", part.name));
                }
                if Phys::from_id(&part.phys).is_none() {
                    return bad(format!(
                        "part {} has no material (\"{}\" is not in penetration.ron)",
                        part.name, part.phys
                    ));
                }
            }
            if let Collision::Trunk { radius_m } = p.collision
                && !(radius_m > 0.0)
            {
                return bad("a trunk needs a radius".into());
            }
            if p.collision == Collision::Solids && super::solids::solids_fn(&p.id).is_none() {
                return bad("collision Solids, but no solids function (vetf_sim::kit::solids::SOLIDS)".into());
            }
        }
        Ok(())
    }

    /// `given` over the schema's defaults: complete settings for a build, and what was wrong with `given`
    /// (`setting_unknown` / `setting_range`, the key, why). A bad value falls back to the default.
    pub fn resolve(schema: &PieceSchema, given: &Settings) -> (Settings, Vec<(&'static str, String, String)>) {
        let mut out = schema.defaults();
        let mut problems = Vec::new();
        for (key, value) in &given.0 {
            match schema.setting(key) {
                None => problems.push(("setting_unknown", key.clone(), format!("{} has no setting {key}", schema.id))),
                Some(s) => match s.kind.problem(value) {
                    None => {
                        out.0.insert(key.clone(), value.clone());
                    }
                    Some(why) => problems.push(("setting_range", key.clone(), why)),
                },
            }
        }
        (out, problems)
    }
}
