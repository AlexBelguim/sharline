//! A kit piece placed in a map's data (MAP_KIT.md 1.3), and the same piece ready to draw and collide
//! ([`PlacedPiece`]: its settings complete, its fallback chosen, dropped onto the ground).

use super::catalog::{Catalog, PieceSchema, Place};
use super::solids::{self, PartSolid};
use super::{Detail, Env, KitCtx, Settings, fnv};
use crate::build_mode::collision::{Aabb, ConvexVolume, design_to_bevy_matrix};
use crate::build_mode::{BuildError, all_mode, array3, finite, option_array2, option_array3, vec_array2, vec_array3};
use glam::{DMat4, DQuat, DVec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn yes() -> bool {
    true
}
fn is_true(v: &bool) -> bool {
    *v
}
fn is_false(v: &bool) -> bool {
    !*v
}
fn is_zero(v: &f64) -> bool {
    *v == 0.0
}
fn is_all(v: &String) -> bool {
    v == "all"
}

/// One kit piece of a placements document (`pieces: [...]`): a blockout piece with a `kit` id and settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KitPiece {
    /// Stable, unique in the map.
    pub id: String,
    /// The piece's kit id (`assets/data/kit/`). An unknown id draws `fallback`, or a striped box.
    pub kit: String,
    /// The middle of the bottom face, design metres. With `on_ground` z is an offset from the ground there.
    #[serde(default, deserialize_with = "array3")]
    pub position: [f64; 3],
    /// Length (s), width (t), height (z); none: the schema's default size.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array3")]
    pub dimensions_m: Option<[f64; 3]>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw_deg: f64,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "option_array2")]
    pub tilt_deg: Option<[f64; 2]>,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub collides: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
    /// `position.z` is measured from the ground under the pivot, found again at every load.
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_ground: bool,
    /// Only what differs from the schema's defaults.
    #[serde(default, skip_serializing_if = "Settings::is_empty")]
    pub settings: Settings,
    /// None: from the map's seed and the id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    /// The kit id to draw while `kit` does not exist yet (a kit request's stand-in).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    /// Path pieces: the line, design metres (instead of `position` and `dimensions_m`), `width_m` wide.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "vec_array3")]
    pub points: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_m: Option<f64>,
    /// Area pieces: the outline (x, y).
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "vec_array2")]
    pub outline: Vec<[f64; 2]>,
}

impl KitPiece {
    pub fn new(id: impl Into<String>, kit: impl Into<String>, position: [f64; 3]) -> Self {
        KitPiece {
            id: id.into(),
            kit: kit.into(),
            position,
            dimensions_m: None,
            yaw_deg: 0.0,
            tilt_deg: None,
            collides: true,
            locked: false,
            mode: all_mode(),
            on_ground: false,
            settings: Settings::default(),
            seed: None,
            fallback: None,
            points: Vec::new(),
            width_m: None,
            outline: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<(), BuildError> {
        let bad = |what: &str| Err(BuildError::Invalid(format!("Kit piece {}: {what}", self.id)));
        finite(&self.position)?;
        finite(&[self.yaw_deg, self.width_m.unwrap_or(1.0)])?;
        if let Some(t) = self.tilt_deg {
            finite(&t)?;
        }
        for p in &self.points {
            finite(p)?;
        }
        for p in &self.outline {
            finite(p)?;
        }
        if self.kit.is_empty() {
            return bad("needs a kit id");
        }
        if let Some(d) = self.dimensions_m {
            finite(&d)?;
            if d.iter().any(|v| *v <= 0.0) {
                return bad("dimensions_m must all be positive");
            }
        }
        if self.width_m.is_some_and(|w| w <= 0.0) {
            return bad("width_m must be positive");
        }
        if self.points.len() == 1 || (1..3).contains(&self.outline.len()) {
            return bad("a path needs two points or more, an outline three");
        }
        if !self.points.is_empty() && !self.outline.is_empty() {
            return bad("has both points and an outline");
        }
        Ok(())
    }

    /// The pivot: `position`, or a path's first point, or an outline's first corner.
    pub fn pivot(&self) -> [f64; 3] {
        if let Some(p) = self.points.first() {
            *p
        } else if let Some(p) = self.outline.first() {
            [p[0], p[1], self.position[2]]
        } else {
            self.position
        }
    }

    pub fn in_mode(&self, active_mode: Option<&str>) -> bool {
        active_mode.is_none_or(|m| self.mode == "all" || self.mode == m)
    }

    /// The piece's seed in a map whose seed is `map_seed`.
    pub fn seed_in(&self, map_seed: u32) -> u32 {
        self.seed.unwrap_or_else(|| fnv(self.id.as_bytes(), map_seed as u64) as u32)
    }
}

/// A problem found while placing a piece (the check reports it; a load logs it and carries on).
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceProblem {
    pub code: &'static str,
    pub item_id: String,
    pub message: String,
}

/// A piece ready to draw and collide.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacedPiece {
    pub id: String,
    /// The kit id as the map's data names it.
    pub kit: String,
    /// The catalog id that is drawn: the piece's own, or its fallback's. `None`: the striped request box.
    pub drawn: Option<String>,
    /// Length (s), width (t), height (z).
    pub size: [f32; 3],
    /// Complete: the drawn schema's defaults with the piece's own over them.
    pub settings: Settings,
    pub seed: u32,
    /// The piece's own frame to the design world, column-major (tilt, yaw, pivot; the ground's height included).
    pub matrix: [f64; 16],
    pub collides: bool,
    pub mode: String,
    /// Path and area pieces: the line or outline in the piece's own frame (the first point is its origin; the
    /// frame is not turned). A path's points are its posts. With `on_ground` each point is on the ground under it.
    pub path: Vec<[f32; 3]>,
    /// How it is placed: in its box, along `path`, or over the outline `path`.
    pub place: Place,
}

impl PlacedPiece {
    pub fn design_matrix(&self) -> DMat4 {
        DMat4::from_cols_array(&self.matrix)
    }

    pub fn pivot(&self) -> [f64; 3] {
        [self.matrix[12], self.matrix[13], self.matrix[14]]
    }

    /// The id the map's mover code drives this piece by (its `mover` setting), if it has one. Such a piece is a
    /// moving part: a level gets no collision from it (the map's `scripted_at` gives it), and the game draws it
    /// where the map's `kit_mover_pose` says it is.
    pub fn mover(&self) -> Option<&str> {
        let id = self.settings.text("mover");
        (!id.is_empty()).then_some(id)
    }

    /// Whether the piece turns a part of itself to the map's wind: its `wind` setting is `map` (KR-010).
    pub fn follows_wind(&self) -> bool {
        matches!(self.settings.0.get("wind"), Some(super::Value::Text(t)) if t == "map")
    }

    /// The piece's turn about z as it stands (degrees, counter-clockwise from east).
    pub fn yaw_deg(&self) -> f64 {
        self.matrix[1].atan2(self.matrix[0]).to_degrees()
    }

    pub fn ctx<'a>(&'a self, env: &'a Env, detail: Detail) -> KitCtx<'a> {
        // the way the wind blows is 270 - its bearing, counter-clockwise from east (as `rules::lee`)
        let wind_deg =
            if self.follows_wind() { (270.0 - env.wind_from_deg as f64 - self.yaw_deg()) as f32 } else { 0.0 };
        KitCtx { size: self.size, settings: &self.settings, seed: self.seed, env, wind_deg, detail, path: &self.path }
    }

    /// What the piece's local mesh depends on (kit id, size, settings, seed): equal keys share one built mesh.
    /// `seeded`: whether the piece's build reads its seed (a prop does not, so a hundred barriers are one mesh).
    pub fn mesh_key(&self, seeded: bool) -> u64 {
        let seed = if seeded { self.seed } else { 0 };
        // a piece that follows the wind is drawn by how it is turned to it
        let turn = if self.follows_wind() { (self.yaw_deg() * 10.0).round() as i64 } else { 0 };
        let text = serde_json::to_vec(&(&self.drawn, self.size, &self.settings, seed, &self.path, turn))
            .expect("a placed piece serializes");
        fnv(&text, 1)
    }

    /// Everything of the piece: a chunk whose pieces' hashes are unchanged need not be rebuilt.
    pub fn content_hash(&self) -> u64 {
        fnv(&serde_json::to_vec(self).expect("a placed piece serializes"), 2)
    }

    /// The chunk the pivot is in.
    pub fn chunk(&self, chunk_m: f64) -> (i32, i32) {
        let p = self.pivot();
        ((p[0] / chunk_m).floor() as i32, (p[1] / chunk_m).floor() as i32)
    }
}

/// Place `pieces` (a document's, in `active_mode`): each one's schema (or its fallback's), complete settings, size,
/// seed and place. `ground(x, y)` is the height of the ground there (design z) for `on_ground` pieces.
pub fn place(
    pieces: &[KitPiece],
    map_seed: u32,
    catalog: &Catalog,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> (Vec<PlacedPiece>, Vec<PlaceProblem>) {
    let mut out = Vec::with_capacity(pieces.len());
    let mut problems = Vec::new();
    for p in pieces {
        let mut problem =
            |code: &'static str, message: String| problems.push(PlaceProblem { code, item_id: p.id.clone(), message });
        let own = catalog.get(&p.kit);
        let fallback = p.fallback.as_deref().and_then(|f| catalog.get(f));
        match (own, &p.fallback, fallback) {
            (Some(_), Some(f), _) => {
                problem("fallback_unused", format!("{} exists now: delete `fallback: \"{f}\"`", p.kit))
            }
            (None, Some(f), Some(_)) => {
                problem("unknown_kit_fallback", format!("no kit piece {} yet; drawing its fallback {f}", p.kit))
            }
            (None, Some(f), None) => {
                problem("unknown_kit", format!("no kit piece {}, and no fallback piece {f} either", p.kit))
            }
            (None, None, _) => {
                problem("unknown_kit", format!("no kit piece {} and no fallback: a striped box is drawn", p.kit))
            }
            _ => {}
        }
        let schema: Option<&PieceSchema> = own.or(fallback);
        let settings = match schema {
            Some(s) => {
                let (settings, bad) = Catalog::resolve(s, &p.settings);
                // a fallback is not asked to know the real piece's settings
                if own.is_some() {
                    for (code, key, why) in bad {
                        problem(code, format!("setting {key}: {why}"));
                    }
                }
                settings
            }
            None => Settings::default(),
        };
        let default = schema.map_or(catalog.kit.request.size, |s| s.size.default);
        let mut size = p.dimensions_m.unwrap_or([default.0, default.1, default.2]);
        let mut pivot = p.pivot();
        let mut path: Vec<[f32; 3]> = Vec::new();
        let rel = |q: [f64; 3], o: [f64; 3]| [(q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32];
        let placed_as = if !p.points.is_empty() {
            Place::Path
        } else if !p.outline.is_empty() {
            Place::Area
        } else {
            Place::Box
        };
        // the points in the world: a path's own, an outline's at the piece's height
        let mut world: Vec<[f64; 3]> = match placed_as {
            Place::Path => p.points.clone(),
            Place::Area => p.outline.iter().map(|q| [q[0], q[1], p.position[2]]).collect(),
            Place::Box => Vec::new(),
        };
        if p.on_ground {
            // every point of a path or an outline drops onto the ground under it (z is each one's offset)
            let mut missing = false;
            let pivot_ground = ground(pivot[0], pivot[1]);
            for q in &mut world {
                match ground(q[0], q[1]).or(pivot_ground) {
                    Some(z) => q[2] += z,
                    None => missing = true,
                }
            }
            match pivot_ground {
                Some(z) => pivot[2] += z,
                None => missing = true,
            }
            if missing {
                problem("no_ground", "on_ground, but there is no ground under it".into());
            }
        }
        if let Some(first) = world.first() {
            pivot = *first;
            path = world.iter().map(|q| rel(*q, pivot)).collect();
        }
        match placed_as {
            Place::Path => {
                let len: f64 =
                    world.windows(2).map(|w| DVec3::from_array(w[0]).distance(DVec3::from_array(w[1]))).sum();
                size = [len.max(0.01), p.width_m.unwrap_or(default.1), p.dimensions_m.map_or(default.2, |d| d[2])];
            }
            Place::Area => {
                let span = |k: usize| {
                    let lo = world.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min);
                    let hi = world.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max);
                    (hi - lo).max(0.01)
                };
                size = [span(0), span(1), p.dimensions_m.map_or(default.2, |d| d[2])];
            }
            Place::Box => {}
        }
        if let Some(s) = schema {
            if placed_as != s.place {
                problem("wrong_place", format!("{} is placed as {:?}; it is given as {placed_as:?}", s.id, s.place));
            }
            if s.place == Place::Box && own.is_some() {
                let (lo, hi) = (s.size.min, s.size.max);
                let (lo, hi) = ([lo.0, lo.1, lo.2], [hi.0, hi.1, hi.2]);
                if (0..3).any(|k| size[k] < lo[k] - 1e-9 || size[k] > hi[k] + 1e-9) {
                    problem("size_range", format!("dimensions_m {size:?} is outside {lo:?}..{hi:?}"));
                }
            }
        }
        // path and area pieces lie in the world's own directions; a box piece turns about its pivot
        let rotation = if path.is_empty() {
            let tilt = p.tilt_deg.unwrap_or([0.0, 0.0]);
            DQuat::from_rotation_z(p.yaw_deg.to_radians())
                * DQuat::from_rotation_y(tilt[1].to_radians())
                * DQuat::from_rotation_x(tilt[0].to_radians())
        } else {
            DQuat::IDENTITY
        };
        out.push(PlacedPiece {
            id: p.id.clone(),
            kit: p.kit.clone(),
            drawn: schema.map(|s| s.id.clone()),
            size: size.map(|v| v as f32),
            settings,
            seed: p.seed_in(map_seed),
            matrix: DMat4::from_rotation_translation(rotation, DVec3::from_array(pivot)).to_cols_array(),
            collides: p.collides,
            mode: p.mode.clone(),
            path,
            place: placed_as,
        });
    }
    (out, problems)
}

/// The stable id of one solid of a piece: the map, the piece's id and its part's index, and the solid's number
/// within the part when it is not the first (`rimewell/rw_hut_02/1`, `rimewell/rw_hut_02/1/3`). The breakable
/// glass keys a pane by it (DIRECTION_LOG 65).
pub fn solid_id(map: &str, piece: &str, part: usize, nth_of_part: usize) -> String {
    if nth_of_part == 0 { format!("{map}/{piece}/{part}") } else { format!("{map}/{piece}/{part}/{nth_of_part}") }
}

/// One solid of a placed piece in the Bevy world.
#[derive(Debug, Clone, PartialEq)]
pub struct KitSolid {
    /// [`solid_id`].
    pub id: String,
    pub piece: String,
    pub part: usize,
    /// The part's name in the schema ("body" for the request box).
    pub part_name: String,
    pub volume: ConvexVolume,
}

/// The collision of a placed piece in the Bevy world (empty when it does not collide): one closed convex volume
/// per solid, each with its part's material and its stable id (the volume's `name`).
pub fn export(
    piece: &PlacedPiece,
    catalog: &Catalog,
    env: &Env,
    map: &str,
    origin: [f64; 3],
) -> Result<Vec<KitSolid>, BuildError> {
    if !piece.collides {
        return Ok(Vec::new());
    }
    let schema = piece.drawn.as_deref().and_then(|id| catalog.get(id));
    let matrix = design_to_bevy_matrix(origin) * piece.design_matrix();
    let ctx = piece.ctx(env, Detail::Full);
    let solids: Vec<PartSolid> = match piece.place {
        Place::Box => solids::of(schema, &ctx),
        place => super::path_solids::of(schema, place, &ctx),
    };
    let mut nth: BTreeMap<usize, usize> = BTreeMap::new();
    let mut out = Vec::with_capacity(solids.len());
    for PartSolid { part, solid } in solids {
        let (part_name, phys, clip) = match schema {
            None => ("body".to_string(), catalog.kit.request.phys.clone(), false),
            Some(s) => match s.parts.get(part) {
                Some(p) => (p.name.clone(), p.phys.clone(), p.clip),
                None => {
                    return Err(BuildError::Invalid(format!(
                        "Kit piece {} ({}): a solid names part {part}, which the schema does not have (no material)",
                        piece.id, s.id
                    )));
                }
            },
        };
        let k = nth.entry(part).or_default();
        let id = solid_id(map, &piece.id, part, *k);
        *k += 1;
        let lo = std::array::from_fn(|i| solid.vertices.iter().map(|v| v[i]).fold(f64::INFINITY, f64::min));
        let hi = std::array::from_fn(|i| solid.vertices.iter().map(|v| v[i]).fold(f64::NEG_INFINITY, f64::max));
        let local = ConvexVolume {
            name: id.clone(),
            phys,
            kind: if clip { "player_clip" } else { "solid" }.into(),
            walkable: true,
            planes: solid.planes(),
            vertices: solid.vertices.clone(),
            aabb: Aabb { min: lo, max: hi },
            thickness_m: 1.0,
            parent: None,
            extras: BTreeMap::from([
                ("editable_id".into(), piece.id.clone().into()),
                ("kit".into(), piece.kit.clone().into()),
                ("part".into(), part_name.clone().into()),
                ("mode".into(), piece.mode.clone().into()),
            ]),
        };
        out.push(KitSolid { id, piece: piece.id.clone(), part, part_name, volume: local.transformed(matrix)? });
    }
    Ok(out)
}

/// A named line in a map's data (`paths: [...]`): a route, a road, a fence line. Placement tools and checks read
/// them by id and tag (`route`: colliding pieces must keep off it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapPath {
    pub id: String,
    #[serde(deserialize_with = "vec_array3")]
    pub points: Vec<[f64; 3]>,
    #[serde(default)]
    pub width_m: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// A named area in a map's data (`areas: [...]`): its outline (x, y) and tags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapArea {
    pub id: String,
    #[serde(deserialize_with = "vec_array2")]
    pub outline: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl MapPath {
    pub fn validate(&self) -> Result<(), BuildError> {
        for p in &self.points {
            finite(p)?;
        }
        if self.id.is_empty() || self.points.len() < 2 || !(self.width_m >= 0.0) {
            return Err(BuildError::Invalid(format!("Path {} needs an id, two points or more and a width", self.id)));
        }
        Ok(())
    }
}

impl MapArea {
    pub fn validate(&self) -> Result<(), BuildError> {
        for p in &self.outline {
            finite(p)?;
        }
        if self.id.is_empty() || self.outline.len() < 3 {
            return Err(BuildError::Invalid(format!("Area {} needs an id and three corners or more", self.id)));
        }
        Ok(())
    }
}
