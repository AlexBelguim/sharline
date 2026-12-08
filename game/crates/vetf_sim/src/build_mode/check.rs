//! The builder's headless check (`cargo run -p vetf_sim --example builder_check -- <map>`; `BUILDER_MODE.md`): the
//! map's layer (with its proposal applied, by default) is validated and its blockout pieces are tested against the map:
//!
//! - `spawn_overlap`: a piece takes up a spawn (a standing player there would be inside it);
//! - `spawn_exit`: a piece closes a spawn's ways out (fewer than `min_free_exits` of `exit_directions` stay open
//!   `exit_distance_m` out, where the map alone left enough open);
//! - `floating`: no part of the piece's bottom rests on anything (within `float_tolerance_m`);
//! - `buried`: the piece is wholly under the ground; `sunk`: deeper than `buried_tolerance_m` into it;
//! - `outside_bounds`: the piece reaches past the map's bounds (plus `bounds_margin_m`);
//! - `unknown_paint`, `invalid_document`, `spawn_unsafe` (a layer spawn marker with no ground or no room).
//!
//! Every number and each rule's severity is in `assets/data/builder.ron` `check`.
use super::blockout::{BlockoutExport, export_piece};
use super::data::{BuilderData, CheckRules};
use super::layer::{self, LayerPaths};
use super::{BuildError, Placements, ProposalKind, compare_proposal};
use crate::level::{Level, SpawnPoint, Team};
use crate::maps::showhome_v3::{self as v3, brush, safe_spawn};
use crate::movement::collision::CollisionWorld;
use glam::{DMat4, DVec3, Vec3};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckDiagnostic {
    /// "error" or "warning".
    pub severity: String,
    pub code: String,
    pub item_id: Option<String>,
    /// Whether the item is one of the proposal's pending changes.
    pub in_proposal: bool,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ProposalSummary {
    pub file: String,
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
    /// Changes the user has not accepted or rejected yet.
    pub pending: usize,
    pub pending_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LayerCounts {
    pub blockouts: usize,
    pub props: usize,
    pub player_clips: usize,
    pub spawns: usize,
    pub loot_spots: usize,
    pub foliage_volumes: usize,
    pub decals: usize,
    pub extracts: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CheckReport {
    pub map: String,
    /// "saved" (the user's layer) or "proposal" (the layer with the proposal's pending changes accepted).
    pub checked: String,
    pub user_file: String,
    pub user_file_exists: bool,
    pub authored_map: bool,
    pub counts: LayerCounts,
    pub proposal: Option<ProposalSummary>,
    /// `inspect_map`'s report, for a map with a `map_manifest.json` it understands (or why it could not run).
    pub inspection: Option<serde_json::Value>,
    pub level_spawns: usize,
    pub bounds_design: [f64; 4],
    pub diagnostics: Vec<CheckDiagnostic>,
    pub errors: usize,
    pub warnings: usize,
    pub ok: bool,
}

impl CheckReport {
    fn push(&mut self, rules: &CheckRules, code: &str, item: Option<&str>, pending: &[String], message: String) {
        let error = rules.is_error(code);
        self.diagnostics.push(CheckDiagnostic {
            severity: if error { "error" } else { "warning" }.into(),
            code: code.into(),
            item_id: item.map(str::to_string),
            in_proposal: item.is_some_and(|i| pending.iter().any(|p| p == i)),
            message,
        });
        if error {
            self.errors += 1;
        } else {
            self.warnings += 1;
        }
        self.ok = self.errors == 0;
    }
}

/// The user's document of a map: its layer file, or for an authored map without one the placements its loader reads.
fn user_document(assets_root: &Path, paths: &LayerPaths) -> Result<Placements, BuildError> {
    if let Some(doc) = layer::load_file(&paths.user, paths.authored)? {
        return Ok(doc);
    }
    if !paths.authored {
        return Ok(Placements::empty(paths.map.clone()));
    }
    Ok(authored_level(assets_root, &paths.map, None)?.1)
}

/// An authored map's level and the placements it was built from (`overlay` in place of its own).
fn authored_level(
    assets_root: &Path,
    map: &str,
    overlay: Option<&Placements>,
) -> Result<(Level, Placements), BuildError> {
    let preview = match crate::maps::wervik::by_name(map) {
        Some(m) => m.load_with_placements(assets_root, overlay)?,
        None => v3::load_with_placements(assets_root, map, overlay)?,
    };
    Ok((preview.level, preview.placements))
}

/// The map's level with everything of `doc` but its blockout pieces (what the pieces are tested against).
fn base_level(
    assets_root: &Path,
    paths: &LayerPaths,
    doc: &Placements,
    data: &BuilderData,
) -> Result<Level, BuildError> {
    let mut rest = doc.clone();
    rest.blockouts.clear();
    if paths.authored {
        return Ok(authored_level(assets_root, &paths.map, Some(&rest))?.0);
    }
    let mut level = layer::code_level(assets_root, &paths.map)
        .ok_or_else(|| BuildError::Invalid(format!("no map {} (vetf_sim::maps::by_name)", paths.map)))?;
    layer::apply_to_level(&mut level, &rest, data, assets_root)?;
    Ok(level)
}

/// The design-frame rectangle a map's pieces must stay in: `check.bounds` for the map, else its collision's extent.
fn map_bounds(rules: &CheckRules, map: &str, level: &Level, origin: [f64; 3]) -> [f64; 4] {
    if let Some(b) = rules.bounds.get(map) {
        return [b.0, b.1, b.2, b.3];
    }
    let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for br in &level.world.brushes {
        b[0] = b[0].min(br.min.x as f64 + origin[0]);
        b[2] = b[2].max(br.max.x as f64 + origin[0]);
        b[1] = b[1].min(-br.max.z as f64 + origin[1]);
        b[3] = b[3].max(-br.min.z as f64 + origin[1]);
    }
    b
}

fn world_of(piece: &BlockoutExport) -> CollisionWorld {
    let mut w = CollisionWorld::default();
    for v in &piece.collision {
        w.push(brush(v));
    }
    w
}

/// The piece's vertices in the Bevy world.
fn world_vertices(piece: &BlockoutExport) -> Vec<Vec3> {
    let m = DMat4::from_cols_array(&piece.transform_bevy);
    piece
        .solids
        .iter()
        .flat_map(|s| s.vertices.iter().map(|v| m.transform_point3(DVec3::from_array(*v)).as_vec3()))
        .collect()
}

/// How many of a spawn's ways out are open in every world of `worlds`.
fn free_exits(worlds: &[&CollisionWorld], spawn: &SpawnPoint, rules: &CheckRules) -> u32 {
    let half = Vec3::new(rules.player_half_m.0, rules.player_half_m.1, rules.player_half_m.2);
    let c = spawn.pos + Vec3::Y * (half.y + rules.exit_lift_m);
    (0..rules.exit_directions)
        .filter(|k| {
            let a = std::f32::consts::TAU * *k as f32 / rules.exit_directions as f32;
            let end = c + Vec3::new(a.cos(), 0.0, a.sin()) * rules.exit_distance_m;
            worlds.iter().all(|w| {
                let t = w.trace_box(c, end, half);
                !t.start_solid && t.fraction >= 0.999
            })
        })
        .count() as u32
}

/// The nearest surface below `p` among `worlds` (distance), or 0 when `p` is inside one of them.
fn gap_below(worlds: &[&CollisionWorld], p: Vec3) -> Option<f32> {
    if worlds.iter().any(|w| w.solid_at(p)) {
        return Some(0.0);
    }
    worlds.iter().filter_map(|w| w.raycast(p, Vec3::NEG_Y, 200.0).map(|(d, _)| d)).min_by(f32::total_cmp)
}

/// Check map `map`'s layer: with the proposal's pending changes accepted when `with_proposal` (and there is one),
/// else the user's saved layer. `Err` only when the files cannot be read at all.
pub fn check_map(assets_root: &Path, map: &str, with_proposal: bool) -> Result<CheckReport, BuildError> {
    let paths = layer::layer_paths(assets_root, map)
        .ok_or_else(|| BuildError::Invalid(format!("map {map} has no placements layer")))?;
    let data = BuilderData::load(assets_root);
    let rules = data.check.clone();
    let mut report = CheckReport {
        map: paths.map.clone(),
        user_file: paths.user.display().to_string(),
        user_file_exists: paths.user.is_file(),
        authored_map: paths.authored,
        ok: true,
        ..Default::default()
    };
    let user = match user_document(assets_root, &paths) {
        Ok(d) => d,
        Err(e) => {
            report.checked = "saved".into();
            report.push(&rules, "invalid_document", None, &[], format!("{}: {e}", paths.user.display()));
            return Ok(report);
        }
    };
    let mut pending = vec![];
    let mut doc = user.clone();
    report.checked = "saved".into();
    match layer::load_file(&paths.proposal, paths.authored) {
        Ok(Some(proposal)) => match compare_proposal(&user, &proposal) {
            Ok(changes) => {
                let mut s = ProposalSummary { file: paths.proposal.display().to_string(), ..Default::default() };
                for c in &changes {
                    match c.kind {
                        ProposalKind::Added => s.added += 1,
                        ProposalKind::Changed => s.changed += 1,
                        ProposalKind::Removed => s.removed += 1,
                    }
                    if c.resolution.is_none() {
                        s.pending += 1;
                        s.pending_ids.push(c.id.clone());
                    }
                }
                pending = s.pending_ids.clone();
                report.proposal = Some(s);
                if with_proposal {
                    match layer::with_proposal_applied(&user, &proposal) {
                        Ok(d) => {
                            doc = d;
                            report.checked = "proposal".into();
                        }
                        Err(e) => report.push(&rules, "invalid_document", None, &[], format!("proposal: {e}")),
                    }
                }
            }
            Err(e) => report.push(&rules, "invalid_document", None, &[], format!("proposal: {e}")),
        },
        Ok(None) => {}
        Err(e) => report.push(&rules, "invalid_document", None, &[], format!("{}: {e}", paths.proposal.display())),
    }
    report.counts = LayerCounts {
        blockouts: doc.blockouts.len(),
        props: doc.instances.len(),
        player_clips: doc.player_clips.len(),
        spawns: doc.spawns.len(),
        loot_spots: doc.loot_spots.len(),
        foliage_volumes: doc.foliage_volumes.len(),
        decals: doc.decals.len(),
        extracts: doc.extracts.len(),
    };
    if paths.authored && assets_root.join("maps").join(&paths.map).join("map_manifest.json").is_file() {
        report.inspection = Some(match super::inspect_map(assets_root, &paths.map) {
            Ok(i) => serde_json::to_value(i).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e.to_string() }),
        });
    }
    let level = match base_level(assets_root, &paths, &doc, &data) {
        Ok(l) => l,
        Err(e) => {
            report.push(&rules, "invalid_document", None, &pending, format!("the map does not build with it: {e}"));
            return Ok(report);
        }
    };
    report.level_spawns = level.spawns.len();
    report.bounds_design = map_bounds(&rules, &paths.map, &level, doc.origin);

    let mut pieces = vec![];
    for p in &doc.blockouts {
        if !data.has_paint(&p.paint) {
            let msg = format!("paint {} is not in builder.ron's palette (drawn as {})", p.paint, data.default_paint);
            report.push(&rules, "unknown_paint", Some(&p.id), &pending, msg);
        }
        match export_piece(p, doc.origin, &data) {
            Ok(e) => pieces.push(e),
            Err(e) => report.push(&rules, "invalid_document", Some(&p.id), &pending, e.to_string()),
        }
    }
    let worlds: Vec<CollisionWorld> = pieces.iter().map(world_of).collect();
    let half = Vec3::new(rules.player_half_m.0, rules.player_half_m.1, rules.player_half_m.2);
    let base_exits: Vec<u32> = level.spawns.iter().map(|s| free_exits(&[&level.world], s, &rules)).collect();
    let [x0, y0, x1, y1] = report.bounds_design;
    let m = rules.bounds_margin_m as f64;
    for (i, piece) in pieces.iter().enumerate() {
        let id = piece.id.as_str();
        let world = &worlds[i];
        // the spawns
        if !piece.collision.is_empty() {
            for (s, spawn) in level.spawns.iter().enumerate() {
                let c = spawn.pos + Vec3::Y * (half.y + 0.01);
                if world.trace_box(c, c, half).start_solid {
                    let msg = format!("takes up the spawn at {}", design_text(spawn.pos, doc.origin));
                    report.push(&rules, "spawn_overlap", Some(id), &pending, msg);
                    continue;
                }
                let with = free_exits(&[&level.world, world], spawn, &rules);
                if base_exits[s] >= rules.min_free_exits && with < rules.min_free_exits {
                    let msg = format!(
                        "leaves {with} of {} ways out of the spawn at {} open (needs {})",
                        rules.exit_directions,
                        design_text(spawn.pos, doc.origin),
                        rules.min_free_exits
                    );
                    report.push(&rules, "spawn_exit", Some(id), &pending, msg);
                }
            }
        }
        // resting on something
        let verts = world_vertices(piece);
        let lo = verts.iter().fold(Vec3::splat(f32::MAX), |a, v| a.min(*v));
        let hi = verts.iter().fold(Vec3::splat(f32::MIN), |a, v| a.max(*v));
        let mut support: Vec<&CollisionWorld> = vec![&level.world];
        support.extend(worlds.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, w)| w));
        let mid = (lo + hi) * 0.5;
        let reach = (hi - lo) * 0.4;
        let samples = [(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(a, b)| Vec3::new(mid.x + a * reach.x, lo.y + 0.05, mid.z + b * reach.z));
        let rests =
            samples.iter().any(|p| gap_below(&support, *p).is_some_and(|g| g - 0.05 <= rules.float_tolerance_m));
        if !rests {
            let gap = samples.iter().filter_map(|p| gap_below(&support, *p)).min_by(f32::total_cmp);
            let msg = match gap {
                Some(g) => format!("floats {:.2} m above what is under it", g - 0.05),
                None => "has nothing under it".to_string(),
            };
            report.push(&rules, "floating", Some(id), &pending, msg);
        }
        // under the ground
        let top = Vec3::new(mid.x, hi.y - 0.02, mid.z);
        if level.world.solid_at(top) {
            report.push(&rules, "buried", Some(id), &pending, "is wholly inside the map's geometry".into());
        } else if let Some((d, _)) = level.world.raycast(top, Vec3::NEG_Y, 200.0) {
            let sink = (top.y - d) - lo.y;
            if sink > rules.buried_tolerance_m {
                report.push(&rules, "sunk", Some(id), &pending, format!("is sunk {sink:.2} m into what is under it"));
            }
        }
        // inside the map
        let (dx0, dx1) = (lo.x as f64 + doc.origin[0], hi.x as f64 + doc.origin[0]);
        let (dy0, dy1) = (-hi.z as f64 + doc.origin[1], -lo.z as f64 + doc.origin[1]);
        if dx0 < x0 - m || dx1 > x1 + m || dy0 < y0 - m || dy1 > y1 + m {
            let msg = format!(
                "reaches x {dx0:.1}..{dx1:.1}, y {dy0:.1}..{dy1:.1}; the map is x {x0:.1}..{x1:.1}, y {y0:.1}..{y1:.1}"
            );
            report.push(&rules, "outside_bounds", Some(id), &pending, msg);
        }
    }
    // the pieces together may close a spawn none closes alone
    if pieces.len() > 1 {
        let mut refs: Vec<&CollisionWorld> = vec![&level.world];
        refs.extend(worlds.iter());
        for (s, spawn) in level.spawns.iter().enumerate() {
            let with = free_exits(&refs, spawn, &rules);
            let single = report.diagnostics.iter().any(|d| d.code == "spawn_exit" || d.code == "spawn_overlap");
            if base_exits[s] >= rules.min_free_exits && with < rules.min_free_exits && !single {
                let msg = format!(
                    "the pieces together leave {with} ways out of the spawn at {} open",
                    design_text(spawn.pos, doc.origin)
                );
                report.push(&rules, "spawn_exit", None, &pending, msg);
            }
        }
    }
    // the layer's own spawn markers stand somewhere a player fits
    let mut all = level.world.clone();
    for w in &worlds {
        for b in &w.brushes {
            all.push(b.clone());
        }
    }
    for marker in &doc.spawns {
        let team = if marker.team.as_deref() == Some("B") { Team::B } else { Team::A };
        if safe_spawn(&all, doc.origin, marker.position, team).is_none() {
            let msg = "has no walkable ground under it or no room for a standing player".to_string();
            report.push(&rules, "spawn_unsafe", Some(&marker.id), &pending, msg);
        }
    }
    Ok(report)
}

fn design_text(p: Vec3, origin: [f64; 3]) -> String {
    format!("[{:.1}, {:.1}, {:.1}]", p.x as f64 + origin[0], -p.z as f64 + origin[1], p.y as f64 + origin[2])
}
