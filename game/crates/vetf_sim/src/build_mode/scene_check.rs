//! The map checks that go past the kit check (`docs/dev/VALIDATION.md`): the scene lists of a map's layer (lights,
//! markers, zones, machines, prefab instances), whether spawns, extracts and markers can be walked to, what stands
//! inside solid geometry, and the light and density budgets. Each finding names its sector file and its item.
//!
//! The walk test builds the level the way the game does (its code-built geometry with the base layer on it: blockouts,
//! clips, kit pieces) and fills the bots' walk grid (`bots.ron` `nav`) from every spawn. A marker with `reachable:
//! true`, every extract and every spawn must be on that grid. That is a heuristic (a jump pad, a zipline or a door the
//! grid does not know of can make a place reachable): the codes it gives are warnings unless the data says otherwise.
//!
//! Thresholds: `assets/data/map_check.ron` (read at run time, defaults below when it is missing).
use super::collision::design_to_bevy;
use super::{Placements, layer};
use crate::kit::check::KitReport;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `assets/data/map_check.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// Data lights in the whole map, and in one sector file, before a warning.
    pub lights_per_map: usize,
    pub lights_per_sector: usize,
    /// Data lights that cast shadows (each is a shadow map every frame).
    pub shadow_lights: usize,
    /// Kit pieces and layer items in one 32 m square of the map before a warning.
    pub items_per_cell: usize,
    pub cell_m: f64,
    /// How far below a spawn or marker the ground may be before it counts as floating (m).
    pub max_float_m: f64,
    /// Fill the walk grid and test reachability (the slowest check: a second or two on a big map).
    pub walk_test: bool,
    /// Codes raised to errors (the rest of this module's codes are warnings, except those in [`ERRORS`]).
    pub errors: Vec<String>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            lights_per_map: 64,
            lights_per_sector: 24,
            shadow_lights: 4,
            items_per_cell: 400,
            cell_m: 32.0,
            max_float_m: 1.5,
            walk_test: true,
            errors: Vec::new(),
        }
    }
}

impl Limits {
    pub fn load(assets_root: &Path) -> Result<Self, String> {
        let path = assets_root.join("data/map_check.ron");
        match std::fs::read_to_string(&path) {
            Ok(text) => ron::from_str::<Self>(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(_) => Ok(Self::default()),
        }
        .map(|mut l| {
            // map_check --no-walk
            if std::env::var("VETF_MAP_CHECK_NO_WALK").is_ok_and(|v| v == "1") {
                l.walk_test = false;
            }
            l
        })
    }
}

/// Codes of this module that are errors whatever the limits say: the map is wrong, not just unusual.
pub const ERRORS: &[&str] = &["spawn_in_solid", "extract_unreachable", "light_bad", "zone_bad"];

/// Which sector file every item id of `map`'s base layer is written in (a prefab instance's parts and a rule's
/// pieces count as their instance's and rule's file): `id -> file name`.
pub fn sector_of_ids(assets_root: &Path, map: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for f in layer::base_files(assets_root, map) {
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let Ok(doc) = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str::<Placements>(&text)
        else {
            continue;
        };
        for id in scene_ids(&doc) {
            out.entry(id).or_insert_with(|| name.clone());
        }
    }
    out
}

/// Every id a document names at its top level: items, rules, prefab instances, lights, markers, zones, machines.
pub fn scene_ids(doc: &Placements) -> Vec<String> {
    let mut ids: Vec<String> = doc.items().iter().map(|i| i.id().to_string()).collect();
    ids.extend(doc.rules.iter().map(|r| r.id.clone()));
    ids.extend(doc.prefabs.iter().map(|p| p.id.clone()));
    ids.extend(doc.lights.iter().map(|p| p.id.clone()));
    ids.extend(doc.markers.iter().map(|p| p.id.clone()));
    ids.extend(doc.zones.iter().map(|p| p.id.clone()));
    ids.extend(doc.machines.iter().map(|p| p.id.clone()));
    ids
}

/// The file an id comes from: its own entry, or its first part's (`inst/child`, `rule#3`).
pub fn file_of<'a>(files: &'a BTreeMap<String, String>, id: &str) -> Option<&'a String> {
    files.get(id).or_else(|| {
        let top = id.split(['/', '#']).next().unwrap_or(id);
        files.get(top)
    })
}

/// A finding before it goes in the report.
struct Finding {
    code: &'static str,
    item: Option<String>,
    message: String,
}

/// Every check of this module on `map`, added to `report` (whose diagnostics then all get their sector file).
pub fn check_scene(assets_root: &Path, map: &str, report: &mut KitReport) {
    let limits = match Limits::load(assets_root) {
        Ok(l) => l,
        Err(e) => {
            report.push(None, "invalid_limits", None, e);
            Limits::default()
        }
    };
    let files = sector_of_ids(assets_root, map);
    let mut found: Vec<Finding> = Vec::new();
    if let Ok(Some(doc)) = layer::load_base(assets_root, map) {
        scene_lists(&doc, &files, &limits, &mut found);
        density(&doc, &limits, &mut found);
        if let Some(mut level) = layer::code_level(assets_root, map) {
            let data = super::data::BuilderData::load(assets_root);
            match layer::apply_to_level(&mut level, &doc, &data, assets_root) {
                Ok(_) => {
                    level.world.build_index();
                    placement(&level, &doc, &limits, &mut found);
                    if limits.walk_test {
                        walk(assets_root, &level, &doc, &mut found);
                    }
                }
                Err(e) => found.push(Finding {
                    code: "layer_not_applied",
                    item: None,
                    message: format!("the layer does not go on the level: {e}"),
                }),
            }
        }
    }
    for f in found {
        let before = report.diagnostics.len();
        report.push(None, f.code, f.item.as_deref(), f.message);
        // this module's own severities: warnings unless listed
        let error = ERRORS.contains(&f.code) || limits.errors.iter().any(|c| c == f.code);
        let d = &mut report.diagnostics[before];
        if (d.severity == "error") != error {
            if error {
                report.errors += 1;
                report.warnings -= 1;
                d.severity = "error".into();
            } else {
                report.errors -= 1;
                report.warnings += 1;
                d.severity = "warning".into();
            }
        }
        report.ok = report.errors == 0;
    }
    for d in &mut report.diagnostics {
        if d.file.is_none() {
            d.file = d.item_id.as_deref().and_then(|id| file_of(&files, id)).cloned();
        }
    }
}

/// Lights within their limits and budgets, zones with size, machines naming a mover.
fn scene_lists(doc: &Placements, files: &BTreeMap<String, String>, limits: &Limits, found: &mut Vec<Finding>) {
    for l in &doc.lights {
        if let Some(p) = l.problem() {
            found.push(Finding { code: "light_bad", item: Some(l.id.clone()), message: p });
        }
    }
    let lit: Vec<_> = doc.lights.iter().filter(|l| l.enabled).collect();
    if lit.len() > limits.lights_per_map {
        found.push(Finding {
            code: "light_budget",
            item: None,
            message: format!("{} lights in the map (budget {})", lit.len(), limits.lights_per_map),
        });
    }
    let mut per_file: BTreeMap<&str, usize> = BTreeMap::new();
    for l in &lit {
        *per_file.entry(file_of(files, &l.id).map_or("?", String::as_str)).or_default() += 1;
    }
    for (file, n) in per_file {
        if n > limits.lights_per_sector {
            found.push(Finding {
                code: "light_budget",
                item: None,
                message: format!("{n} lights in sector {file} (budget {})", limits.lights_per_sector),
            });
        }
    }
    let shadows = lit.iter().filter(|l| l.shadows).count();
    if shadows > limits.shadow_lights {
        found.push(Finding {
            code: "light_budget",
            item: None,
            message: format!("{shadows} lights cast shadows (budget {})", limits.shadow_lights),
        });
    }
    for z in &doc.zones {
        if (0..3).any(|k| z.min[k] >= z.max[k]) {
            found.push(Finding { code: "zone_bad", item: Some(z.id.clone()), message: "the zone has no size".into() });
        }
    }
}

/// Items per square of the map (kit pieces, blockouts, props, lights).
fn density(doc: &Placements, limits: &Limits, found: &mut Vec<Finding>) {
    let cell = limits.cell_m.max(4.0);
    let mut cells: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut add = |p: [f64; 3]| {
        *cells.entry(((p[0] / cell).floor() as i64, (p[1] / cell).floor() as i64)).or_default() += 1;
    };
    doc.pieces.iter().for_each(|p| add(p.position));
    doc.blockouts.iter().for_each(|p| add(p.position));
    doc.instances.iter().for_each(|p| add(p.position));
    doc.lights.iter().for_each(|p| add(p.position));
    for ((i, j), n) in cells {
        if n > limits.items_per_cell {
            found.push(Finding {
                code: "density",
                item: None,
                message: format!(
                    "{n} items in the square x {:.0}..{:.0}, y {:.0}..{:.0} (budget {})",
                    i as f64 * cell,
                    (i + 1) as f64 * cell,
                    j as f64 * cell,
                    (j + 1) as f64 * cell,
                    limits.items_per_cell
                ),
            });
        }
    }
}

fn bevy(p: [f64; 3]) -> Vec3 {
    let b = design_to_bevy(p, [0.0; 3]);
    Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32)
}

/// The ground under a design point: how far down the first surface is (None: nothing within 50 m).
fn drop_to_ground(level: &crate::level::Level, at: Vec3) -> Option<f32> {
    level.world.raycast(at + Vec3::Y * 0.05, Vec3::NEG_Y, 50.0).map(|(d, _)| d - 0.05)
}

/// What stands inside solid geometry or floats: spawns, lights, markers, machines.
fn placement(level: &crate::level::Level, doc: &Placements, limits: &Limits, found: &mut Vec<Finding>) {
    for s in &doc.spawns {
        // the body's middle, a metre up
        let at = bevy(s.position) + Vec3::Y * 1.0;
        if level.world.solid_at(at) {
            found.push(Finding {
                code: "spawn_in_solid",
                item: Some(s.id.clone()),
                message: format!("spawn {} at {:?} is inside geometry", s.id, s.position),
            });
        } else if drop_to_ground(level, bevy(s.position)).is_none_or(|d| d as f64 > limits.max_float_m) {
            found.push(Finding {
                code: "spawn_floating",
                item: Some(s.id.clone()),
                message: format!("spawn {} has no ground within {} m below it", s.id, limits.max_float_m),
            });
        }
    }
    for l in doc.lights.iter().filter(|l| l.enabled) {
        if level.world.solid_at(bevy(l.position)) {
            found.push(Finding {
                code: "light_in_solid",
                item: Some(l.id.clone()),
                message: format!("light {} at {:?} is inside geometry: it lights nothing", l.id, l.position),
            });
        }
    }
    for m in &doc.markers {
        let at = bevy(m.position) + Vec3::Y * 0.1;
        if level.world.solid_at(at) {
            found.push(Finding {
                code: "marker_in_solid",
                item: Some(m.id.clone()),
                message: format!("marker {} at {:?} is inside geometry", m.id, m.position),
            });
        }
    }
    for m in &doc.machines {
        let Some(at) = m.position else { continue };
        if level.world.solid_at(bevy(at)) {
            found.push(Finding {
                code: "machine_in_geometry",
                item: Some(m.id.clone()),
                message: format!("machine {} ({}) stands inside static geometry at {at:?}", m.id, m.mover),
            });
        }
    }
}

/// The bots' walk grid from every spawn: extracts, spawns and markers marked `reachable` must be on it.
fn walk(assets_root: &Path, level: &crate::level::Level, doc: &Placements, found: &mut Vec<Finding>) {
    let Some(spec) = nav_spec(assets_root) else {
        found.push(Finding { code: "no_walk_test", item: None, message: "bots.ron's nav does not load".into() });
        return;
    };
    let mut seeds: Vec<Vec3> = level.spawns.iter().map(|s| s.pos).collect();
    seeds.extend(doc.spawns.iter().map(|s| bevy(s.position)));
    if seeds.is_empty() {
        found.push(Finding { code: "no_walk_test", item: None, message: "no spawn to walk from".into() });
        return;
    }
    let grid = crate::ai::nav::WalkGrid::build(&level.world, &seeds, &spec, level.kill_y);
    let on_grid = |p: [f64; 3]| grid.cell_at(bevy(p), 2).is_some_and(|c| grid.point(c).distance(bevy(p)) < 2.5);
    for e in &doc.extracts {
        if !on_grid(e.position) {
            found.push(Finding {
                code: "extract_unreachable",
                item: Some(e.id.clone()),
                message: format!("extract {} at {:?} cannot be walked to from any spawn", e.id, e.position),
            });
        }
    }
    for s in &doc.spawns {
        if !on_grid(s.position) {
            found.push(Finding {
                code: "spawn_unreachable",
                item: Some(s.id.clone()),
                message: format!(
                    "spawn {} at {:?} is not on the walk grid (boxed in, or on a ledge)",
                    s.id, s.position
                ),
            });
        }
    }
    for m in doc.markers.iter().filter(|m| m.reachable) {
        if !on_grid(m.position) {
            found.push(Finding {
                code: "marker_unreachable",
                item: Some(m.id.clone()),
                message: format!("marker {} ({}) at {:?} cannot be walked to", m.id, m.kind, m.position),
            });
        }
    }
}

/// `bots.ron` `nav`, read from disk (so a tuning change shows without a rebuild).
pub fn nav_spec(assets_root: &Path) -> Option<crate::ai::nav::NavSpec> {
    let text = std::fs::read_to_string(assets_root.join("data/bots.ron")).ok()?;
    crate::bot::BotTuning::parse(&text).ok().map(|t| t.nav)
}

/// A report as a short Markdown page: the counts, then each finding with its sector file.
pub fn markdown(report: &KitReport) -> String {
    let mut s = format!(
        "# Map check: {}\n\n{} errors, {} warnings. {} kit pieces ({} from rules), {} triangles.\n\nFiles: {}\n\n",
        report.map,
        report.errors,
        report.warnings,
        report.pieces,
        report.rule_pieces,
        report.tris,
        report
            .files
            .iter()
            .map(|f| PathBuf::from(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(", ")
    );
    if report.diagnostics.is_empty() {
        s.push_str("Nothing to fix.\n");
        return s;
    }
    s.push_str("| severity | code | sector | item | message |\n|---|---|---|---|---|\n");
    let mut sorted: Vec<_> = report.diagnostics.iter().collect();
    sorted.sort_by_key(|d| (d.severity != "error", d.file.clone(), d.code.clone()));
    for d in sorted {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            d.severity,
            d.code,
            d.file.as_deref().unwrap_or("-"),
            d.item_id.as_deref().unwrap_or("-"),
            d.message.replace('|', "/")
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_finds_its_file_through_its_instance_or_rule() {
        let mut files = BTreeMap::new();
        files.insert("wh_office".to_string(), "warehouse.ron".to_string());
        files.insert("trees".to_string(), "yard.ron".to_string());
        assert_eq!(file_of(&files, "wh_office/desk").map(String::as_str), Some("warehouse.ron"));
        assert_eq!(file_of(&files, "trees#4").map(String::as_str), Some("yard.ron"));
        assert_eq!(file_of(&files, "nothing"), None);
    }

    #[test]
    fn the_limits_have_defaults_and_read_partial_files() {
        let l: Limits = ron::from_str("(lights_per_map: 10)").unwrap();
        assert_eq!(l.lights_per_map, 10);
        assert_eq!(l.shadow_lights, Limits::default().shadow_lights);
    }

    #[test]
    fn too_many_lights_and_a_crowded_square_are_found() {
        let mut doc = Placements::empty("t");
        for k in 0..5 {
            doc.lights.push(
                ron::from_str(&format!("(id: \"l{k}\", position: [{}, 1, 3], shadows: true)", k as f64)).unwrap(),
            );
        }
        let limits = Limits { lights_per_map: 3, shadow_lights: 2, items_per_cell: 4, ..Default::default() };
        let mut found = Vec::new();
        scene_lists(&doc, &BTreeMap::new(), &limits, &mut found);
        density(&doc, &limits, &mut found);
        let codes: Vec<_> = found.iter().map(|f| f.code).collect();
        assert_eq!(codes.iter().filter(|c| **c == "light_budget").count(), 2, "{codes:?}");
        assert!(codes.contains(&"density"), "{codes:?}");
    }
}
