//! The kit's checks on a map's data (MAP_KIT.md 5.1), run by `kit_check` without a GPU:
//!
//! - `invalid_catalog`: `data/kit/` does not load (a part with no material is one way: DIRECTION_LOG 65);
//! - `invalid_document`, `duplicate_id` (the same id in two dressing files);
//! - `unknown_kit` (an error; `unknown_kit_fallback`, a warning, while the piece has a fallback that exists),
//!   `fallback_unused`;
//! - `setting_unknown`, `setting_range`, `size_range`, `wrong_place`, `no_ground`;
//! - `part_no_material`: a solid of a piece names a part its schema does not have;
//! - `fake_cover`: an art-only piece that looks like cover (an error for everyone: DIRECTION_LOG 64);
//! - `route_blocked`: a colliding piece inside a path tagged `route`;
//! - `chunk_budget`, `map_budget`: triangles over budget, from the schemas' costs;
//! - the placement rules' ([`super::expand`]): `unknown_tool`, `rule_invalid` (a field the tool does not read, a
//!   number outside its range), `rule_no_target` (no such area or path), `scatter_man_made` (a scatter of pieces
//!   that are not natural detail: DIRECTION_LOG 66), `cluster_no_purpose`, `rule_too_many`, and the warnings
//!   `rule_empty`, `rule_starved` (it placed under a quarter of what it wanted, or `cover_within_m` left open
//!   spots) and `except_unused`.
//!
//! Each rule's severity is the default below unless `kit.ron` `severity` says otherwise.

use super::Detail;
use super::catalog::{Catalog, Collision, Place};
use super::piece::{self, PlacedPiece};
use crate::build_mode::{BuildError, Placements, layer};
use glam::{DMat4, DVec3};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Rules that are warnings unless `kit.ron` says otherwise (every other rule is an error).
pub const WARNINGS: &[&str] = &[
    "unknown_kit_fallback",
    "fallback_unused",
    "chunk_budget",
    "map_budget",
    "no_level",
    "rule_empty",
    "rule_starved",
    "except_unused",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KitDiagnostic {
    /// "error" or "warning".
    pub severity: String,
    pub code: String,
    pub item_id: Option<String>,
    pub message: String,
    /// The sector file the item is written in (`build_mode::scene_check` fills it in).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ChunkCost {
    pub chunk: (i32, i32),
    pub pieces: usize,
    pub tris: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct KitReport {
    pub map: String,
    /// The base layer's files, as merged.
    pub files: Vec<String>,
    /// Kit pieces placed: the documents' own and those their rules placed (`rule_pieces` of them).
    pub pieces: usize,
    pub rule_pieces: usize,
    pub paths: usize,
    pub areas: usize,
    /// What each placement rule did, in file order.
    pub rules: Vec<super::rules::RuleReport>,
    /// Pieces drawn as their fallback or as the request box, by the kit id they ask for.
    pub missing_kit: BTreeMap<String, usize>,
    pub tris: u64,
    pub chunks: Vec<ChunkCost>,
    pub diagnostics: Vec<KitDiagnostic>,
    pub errors: usize,
    pub warnings: usize,
    pub ok: bool,
}

impl KitReport {
    pub fn push(&mut self, catalog: Option<&Catalog>, code: &str, item: Option<&str>, message: String) {
        let default = if WARNINGS.contains(&code) { "warning" } else { "error" };
        let severity = catalog.and_then(|c| c.kit.severity.get(code)).map_or(default, String::as_str).to_string();
        if severity == "error" {
            self.errors += 1;
        } else {
            self.warnings += 1;
        }
        self.ok = self.errors == 0;
        self.diagnostics.push(KitDiagnostic {
            severity,
            code: code.into(),
            item_id: item.map(str::to_string),
            message,
            file: None,
        });
    }
}

/// The ids that are in more than one of `files` (each parsed alone), with the files.
fn duplicate_ids(files: &[std::path::PathBuf]) -> Vec<(String, String)> {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut out = Vec::new();
    for f in files {
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        let Ok(doc) = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str::<Placements>(&text)
        else {
            continue;
        };
        let items = doc.items();
        for id in items.iter().map(|i| i.id()).chain(doc.rules.iter().map(|r| r.id.as_str())) {
            match seen.get(id) {
                Some(first) if *first != name => out.push((id.to_string(), format!("in {first} and {name}"))),
                Some(_) => {}
                None => {
                    seen.insert(id.to_string(), name.clone());
                }
            }
        }
    }
    out
}

/// The checks on placed pieces that need no level: the catalog's and the document's.
pub fn check_placed(
    report: &mut KitReport,
    doc: &Placements,
    placed: &[PlacedPiece],
    catalog: &Catalog,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) {
    let env = doc.env.clone().unwrap_or_default();
    let rules = &catalog.kit;
    let mut chunks: BTreeMap<(i32, i32), ChunkCost> = BTreeMap::new();
    for p in placed {
        let schema = p.drawn.as_deref().and_then(|id| catalog.get(id));
        if p.drawn.as_deref() != catalog.get(&p.kit).map(|s| s.id.as_str()) {
            *report.missing_kit.entry(p.kit.clone()).or_default() += 1;
        }
        if schema.is_some_and(|s| s.draft) {
            let why = format!("{} is a draft the user has not approved yet (design/maps/KIT_REQUESTS.md)", p.kit);
            report.push(Some(catalog), "draft_piece", Some(&p.id), why);
        }
        // a material for every solid
        if let Err(e) = piece::export(p, catalog, &env, &doc.map_id, doc.origin) {
            report.push(Some(catalog), "part_no_material", Some(&p.id), e.to_string());
        }
        // art that looks like cover
        let art_only = !p.collides || schema.is_some_and(|s| s.collision == Collision::None);
        if art_only && !schema.is_some_and(|s| s.sight_cover || s.see_through) {
            let [s, t, z] = p.size.map(|v| v as f64);
            let pivot = p.pivot();
            let lift = ground(pivot[0], pivot[1]).map_or(0.0, |g| pivot[2] - g);
            let a = rules.art_only;
            // "at most": a size kept in single precision (0.3) must not fail by its last bit
            let slack = 1e-4;
            let fine = z <= a.max_rise_m + slack || s.min(t) <= a.max_thick_m + slack || lift >= a.head_clear_m - slack;
            if !fine {
                report.push(
                    Some(catalog),
                    "fake_cover",
                    Some(&p.id),
                    format!(
                        "does not collide but is {s:.2} x {t:.2} x {z:.2} m, {lift:.2} m off the ground: it looks like \
                         cover (art only must be under {} m high, under {} m thick, or {} m overhead)",
                        a.max_rise_m, a.max_thick_m, a.head_clear_m
                    ),
                );
            }
        }
        // a colliding piece on a route (a fence across one needs a gap there); a piece its map moves (a train at
        // its first stop) exports no solids and blocks none
        if p.collides
            && p.mover().is_none()
            && schema.is_none_or(|s| s.collision != Collision::None)
            && p.place != Place::Area
        {
            let inv = p.design_matrix().inverse();
            for path in doc.paths.iter().filter(|x| x.tags.iter().any(|t| t == "route")) {
                let blocked = match p.place {
                    Place::Box => on_path(&inv, p.size, &path.points, path.width_m),
                    _ => line_on_path(p, &path.points, path.width_m),
                };
                if blocked {
                    report.push(
                        Some(catalog),
                        "route_blocked",
                        Some(&p.id),
                        format!("stands in the route {}", path.id),
                    );
                }
            }
        }
        // what it costs to draw
        let cost = schema.map_or(12, |s| {
            let d = s.size.default;
            let scale = match s.place {
                Place::Box => 1.0,
                Place::Path => p.size[0] as f64 / d.0,
                Place::Area => (p.size[0] as f64 * p.size[1] as f64) / (d.0 * d.1),
            };
            (s.budget_tris as f64 * scale.max(1.0)).ceil() as u64
        });
        let c = chunks.entry(p.chunk(rules.chunk_m)).or_default();
        c.chunk = p.chunk(rules.chunk_m);
        c.pieces += 1;
        c.tris += cost;
        report.tris += cost;
    }
    let _ = Detail::Full;
    for c in chunks.values() {
        if c.tris > rules.chunk_tris_max as u64 {
            let msg = format!(
                "chunk {:?}: about {} triangles in {} pieces (the cap is {})",
                c.chunk, c.tris, c.pieces, rules.chunk_tris_max
            );
            report.push(Some(catalog), "chunk_budget", None, msg);
        }
    }
    if report.tris > rules.map_tris_max as u64 {
        let msg = format!("about {} triangles of kit pieces (the cap is {})", report.tris, rules.map_tris_max);
        report.push(Some(catalog), "map_budget", None, msg);
    }
    report.chunks = chunks.into_values().collect();
}

/// Whether the line `points` (`width_m` wide) crosses the footprint of a box `size` whose frame's inverse is `inv`.
fn on_path(inv: &DMat4, size: [f32; 3], points: &[[f64; 3]], width_m: f64) -> bool {
    let half = [size[0] as f64 / 2.0 + width_m / 2.0, size[1] as f64 / 2.0 + width_m / 2.0];
    points.windows(2).any(|w| {
        let (a, b) = (DVec3::from_array(w[0]), DVec3::from_array(w[1]));
        let n = (a.distance(b) / 0.25).ceil().max(1.0) as usize;
        (0..=n).any(|i| {
            let q = inv.transform_point3(a.lerp(b, i as f64 / n as f64));
            q.x.abs() <= half[0] && q.y.abs() <= half[1] && q.z >= -2.0 && q.z <= size[2] as f64 + 2.0
        })
    })
}

/// Whether a path piece's line (as wide as the piece) crosses the line `points` (`width_m` wide).
fn line_on_path(p: &PlacedPiece, points: &[[f64; 3]], width_m: f64) -> bool {
    use super::rules::geom::Shape;
    let pivot = p.pivot();
    let own: Vec<[f64; 2]> = p.path.iter().map(|q| [pivot[0] + q[0] as f64, pivot[1] + q[1] as f64]).collect();
    let route = Shape::Line(points.iter().map(|q| [q[0], q[1]]).collect(), width_m / 2.0);
    own.windows(2).any(|w| {
        // each span as a thin footprint
        let (a, b) = (w[0], w[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 1e-9 {
            return false;
        }
        let n = [-d[1] / len * p.size[1] as f64 / 2.0, d[0] / len * p.size[1] as f64 / 2.0];
        let foot = [
            [a[0] - n[0], a[1] - n[1]],
            [b[0] - n[0], b[1] - n[1]],
            [b[0] + n[0], b[1] + n[1]],
            [a[0] + n[0], a[1] + n[1]],
        ];
        route.clearance(&foot) <= 0.0
    })
}

/// Check map `map`'s kit data: its base layer (the dressing files) and the kit pieces of its `placements.ron`.
/// Needs the map registered to find the ground (`vetf_maps::register()`); without it `no_level` is reported and the
/// ground counts as z 0.
pub fn check_map(assets_root: &Path, map: &str) -> Result<KitReport, BuildError> {
    let paths = layer::layer_paths(assets_root, map)
        .ok_or_else(|| BuildError::Invalid(format!("map {map} has no placements layer")))?;
    let mut report = KitReport { map: paths.map.clone(), ok: true, ..Default::default() };
    let catalog = match Catalog::try_load(assets_root) {
        Ok(c) => c,
        Err(e) => {
            report.push(None, "invalid_catalog", None, format!("data/kit: {e}"));
            return Ok(report);
        }
    };
    let tools = match super::rules::Tools::try_load(assets_root) {
        Ok(t) => t,
        Err(e) => {
            report.push(Some(&catalog), "invalid_catalog", None, format!("data/kit: {e}"));
            return Ok(report);
        }
    };
    let files = layer::base_files(assets_root, map);
    report.files = files.iter().map(|f| f.display().to_string()).collect();
    for (id, whence) in duplicate_ids(&files) {
        report.push(Some(&catalog), "duplicate_id", Some(&id), whence);
    }
    let mut docs: Vec<Placements> = Vec::new();
    match layer::load_base(assets_root, map) {
        Ok(Some(d)) => docs.push(d),
        Ok(None) => {}
        Err(e) => {
            if !report.diagnostics.iter().any(|d| d.code == "duplicate_id") {
                report.push(Some(&catalog), "invalid_document", None, e.to_string());
            }
        }
    }
    match layer::load_user(assets_root, map) {
        Ok(Some(d)) if !d.pieces.is_empty() || !d.rules.is_empty() => docs.push(d),
        Ok(_) => {}
        Err(e) => report.push(Some(&catalog), "invalid_document", None, format!("{}: {e}", paths.user.display())),
    }
    let level = if paths.authored { None } else { layer::code_level(assets_root, &paths.map) };
    if level.is_none() && !docs.is_empty() {
        report.push(Some(&catalog), "no_level", None, format!("{map} does not build here: the ground counts as z 0"));
    }
    for doc in &docs {
        let ground = |x: f64, y: f64| match &level {
            Some(l) => layer::ground_z(&l.world, doc.origin, x, y, catalog.kit.ground_probe_m),
            None => Some(0.0),
        };
        let built = |x: f64, y: f64| match &level {
            Some(l) => layer::built_height(&l.world, doc.origin, x, y, catalog.kit.ground_probe_m),
            None => 0.0,
        };
        let site = super::expand::Site { ground: &ground, built: &built };
        let (placed, problems, rules) = super::expand::placed_on(doc, &catalog, &tools, site);
        for p in problems {
            report.push(Some(&catalog), p.code, Some(&p.item_id), p.message);
        }
        report.pieces += placed.len();
        report.rule_pieces += rules.iter().map(|r| r.placed).sum::<usize>();
        report.rules.extend(rules);
        report.paths += doc.paths.len();
        report.areas += doc.areas.len();
        check_placed(&mut report, doc, &placed, &catalog, &ground);
    }
    Ok(report)
}
