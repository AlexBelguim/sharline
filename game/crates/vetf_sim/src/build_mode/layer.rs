//! The placements layer every map has (DIRECTION_LOG 55; `design/systems/BUILDER_MODE.md`): the user's edits and the
//! agents' proposals, loaded on top of the map's own geometry.
//!
//! - A code-built map (Harbour Yard, the new maps, the ranges): `assets/maps/<map>/placements.ron` (the user's edits,
//!   saved by the builder) and `assets/maps/<map>/placements.proposal.ron` (an agent's proposal). Both are optional;
//!   with neither the map is exactly as its code builds it. Design frame, origin `[0, 0, 0]`.
//! - An authored map (Showhome v3, ShowhomeFull, the Wervik maps) keeps its own build-mode file
//!   (`placements.editor.ron`, the whole editable layer, read by its loader) and takes a proposal beside it
//!   (`placements.proposal.ron`).
//!
//! A map's **dressing** (DIRECTION_LOG 63-64; `design/systems/MAP_KIT.md`) is its base layer, written by the map's
//! agents: `assets/maps/<map>/dressing.ron`, or the files of `assets/maps/<map>/dressing/` merged in name order
//! ([`load_base`]). It is the same document type (schema 2: kit pieces, paths, areas). There is one base layer per
//! map; the builder's `placements.ron` goes on beside it as before.
//!
//! [`apply_to_level`] adds a layer to a code-built level: blockout pieces, player clips, props and foliage volumes
//! become collision, spawn markers become spawns. Loot spots are read by the host when it lays a match's loot.
use super::blockout::export_blockouts;
use super::collision::{design_to_bevy, instantiate_props};
use super::data::BuilderData;
use super::foliage::export_foliage;
use super::{BuildError, EditSession, Placements, PropCatalog, compare_proposal};
use crate::level::{Level, Team};
use crate::maps::showhome_v3::{self as v3, brush, safe_spawn};
use crate::movement::collision::{Brush, BrushKind};
use glam::Vec3;
use std::path::{Path, PathBuf};

/// The user file of a code-built map's layer, and its proposal (beside it in `assets/maps/<map>/`).
pub const USER_FILE: &str = "placements.ron";
pub const PROPOSAL_FILE: &str = "placements.proposal.ron";
/// A map's base layer: one file, or a folder of zone files.
pub const BASE_FILE: &str = "dressing.ron";
pub const BASE_DIR: &str = "dressing";

/// The files of a map's base layer, in the order they are merged: those of the map it is a part of
/// ([`crate::maps::registry::MapDef::base`]), `dressing.ron`, then `dressing/*.ron` by name.
pub fn base_files(assets_root: &Path, map: &str) -> Vec<PathBuf> {
    let Some(paths) = layer_paths(assets_root, map).filter(|p| !p.authored) else { return Vec::new() };
    let folder = paths.user.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut files = match crate::maps::registry::get(&paths.map).and_then(|m| m.base) {
        Some(base) if base != paths.map => base_files(assets_root, base),
        _ => Vec::new(),
    };
    if folder.join(BASE_FILE).is_file() {
        files.push(folder.join(BASE_FILE));
    }
    let mut zones: Vec<PathBuf> = std::fs::read_dir(folder.join(BASE_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ron"))
                && p.file_name().is_some_and(|n| !n.to_string_lossy().starts_with('.'))
        })
        .collect();
    zones.sort();
    // the viewer's --only-sector: just these sector files of the map's own folder (comma separated stems)
    if let Ok(only) = std::env::var("VETF_SECTORS")
        && !only.trim().is_empty()
    {
        let keep: Vec<String> = only.split(',').map(|s| s.trim().to_ascii_lowercase()).collect();
        zones.retain(|p| {
            p.file_stem().is_some_and(|s| keep.iter().any(|k| *k == s.to_string_lossy().to_ascii_lowercase()))
        });
    }
    files.extend(zones);
    files
}

/// `more` added to `doc` (a base layer's next file): every list appended. The merged document is validated by the
/// caller, so an id in two files is an error there.
pub fn merge(doc: &mut Placements, more: Placements) {
    doc.schema = doc.schema.max(more.schema);
    if doc.seed == 0 {
        doc.seed = more.seed;
    }
    if doc.env.is_none() {
        doc.env = more.env;
    }
    doc.instances.extend(more.instances);
    doc.player_clips.extend(more.player_clips);
    doc.spawns.extend(more.spawns);
    doc.extracts.extend(more.extracts);
    doc.loot_spots.extend(more.loot_spots);
    doc.loot_groups.extend(more.loot_groups);
    doc.foliage_volumes.extend(more.foliage_volumes);
    doc.decals.extend(more.decals);
    doc.blockouts.extend(more.blockouts);
    doc.pieces.extend(more.pieces);
    doc.paths.extend(more.paths);
    doc.areas.extend(more.areas);
    doc.rules.extend(more.rules);
    doc.suggested_spawn_regions.extend(more.suggested_spawn_regions);
    doc.prefabs.extend(more.prefabs);
    doc.lights.extend(more.lights);
    doc.markers.extend(more.markers);
    doc.zones.extend(more.zones);
    doc.machines.extend(more.machines);
    if doc.sector.is_none() {
        doc.sector = more.sector;
    }
}

/// A map's base layer, its files merged (`None`: the map has none). A file that does not load, or an id in two
/// files, is an error naming the file.
pub fn load_base(assets_root: &Path, map: &str) -> Result<Option<Placements>, BuildError> {
    let files = base_files(assets_root, map);
    let mut merged: Option<Placements> = None;
    for path in &files {
        let text = std::fs::read_to_string(path)?;
        // each file alone need not be whole (a loot spot may name a container of another file): parse, then
        // validate the merged document
        let doc: Placements = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(&text)
            .map_err(|e| BuildError::Ron(format!("{}: {e}", path.display())))?;
        if doc.origin != [0.0; 3] {
            return Err(BuildError::Invalid(format!(
                "{}: a dressing file uses the map's design frame",
                path.display()
            )));
        }
        match &mut merged {
            None => merged = Some(doc),
            Some(m) => merge(m, doc),
        }
    }
    if let Some(m) = &mut merged
        && !m.prefabs.is_empty()
    {
        let lib = super::prefab::PrefabLibrary::load(assets_root, Some(map))
            .map_err(|e| BuildError::Invalid(format!("{map}'s prefabs: {e}")))?;
        super::prefab::expand(m, &lib).map_err(|e| BuildError::Invalid(format!("{map}'s dressing: {e}")))?;
    }
    if let Some(m) = &merged {
        m.validate().map_err(|e| BuildError::Invalid(format!("{map}'s dressing: {e}")))?;
    }
    Ok(merged)
}

/// Where a map's layer lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerPaths {
    /// The map id the layer is for (its folder name for a code-built map).
    pub map: String,
    /// The user's edits (the builder saves here).
    pub user: PathBuf,
    /// The agents' proposal.
    pub proposal: PathBuf,
    /// An authored map: the user file is the whole editable layer its own loader reads (with the kit's props), not a
    /// layer over code-built geometry.
    pub authored: bool,
}

/// A map's layer files, or `None` for a map without a layer (the extraction map, which has its own placements).
pub fn layer_paths(assets_root: &Path, map: &str) -> Option<LayerPaths> {
    let name = map.trim().to_ascii_lowercase();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    if name == "extraction" {
        return None;
    }
    let authored = |user: PathBuf, map: &str| {
        let proposal = user.with_file_name(PROPOSAL_FILE);
        Some(LayerPaths { map: map.into(), user, proposal, authored: true })
    };
    if let Some(id) = v3::canonical_id(&name) {
        return authored(v3::editor_path(assets_root, id), id);
    }
    if let Some(m) = crate::maps::wervik::by_name(&name) {
        return authored(m.editor_path(assets_root), m.id);
    }
    let folder = assets_root.join("maps").join(&name);
    Some(LayerPaths { user: folder.join(USER_FILE), proposal: folder.join(PROPOSAL_FILE), map: name, authored: false })
}

/// Load a layer file: `Ok(None)` when it is not there. A code-built map's layer must use the map's own frame (origin
/// `[0, 0, 0]`).
pub fn load_file(path: &Path, authored: bool) -> Result<Option<Placements>, BuildError> {
    if !path.is_file() {
        return Ok(None);
    }
    let doc = Placements::load(path)?;
    if !authored && doc.origin != [0.0; 3] {
        return Err(BuildError::Invalid(format!(
            "{}: a code-built map's layer uses the map's design frame (origin [0, 0, 0])",
            path.display()
        )));
    }
    Ok(Some(doc))
}

/// The user's layer of a code-built map (`None`: no file, or an authored map, whose loader reads its own file).
pub fn load_user(assets_root: &Path, map: &str) -> Result<Option<Placements>, BuildError> {
    match layer_paths(assets_root, map) {
        Some(p) if !p.authored => load_file(&p.user, false),
        _ => Ok(None),
    }
}

/// `current` with every pending change of `proposal` accepted (what the map would be if the user took it all). Changes
/// the user already rejected stay rejected; a locked item keeps its current version.
pub fn with_proposal_applied(current: &Placements, proposal: &Placements) -> Result<Placements, BuildError> {
    let mut session = EditSession::new(current.clone())?;
    session.set_proposal(proposal.clone())?;
    for change in compare_proposal(current, proposal)? {
        if change.resolution.is_none() && !change.current.as_ref().is_some_and(super::EditableItem::locked) {
            session.accept(&change.id)?;
        }
    }
    Ok(session.document().clone())
}

/// What [`apply_to_level`] added.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppliedLayer {
    /// The brushes it added (indices into `level.world.brushes`), so a renderer that draws a level's brushes can
    /// leave the blockout pieces to the builder's own meshes.
    pub brushes: std::ops::Range<usize>,
    pub spawns: usize,
    /// Spawn markers that had no room or no ground (ids).
    pub skipped_spawns: Vec<String>,
    /// The document's kit pieces as placed (what the art draws: settings complete, dropped onto the ground).
    pub kit: Vec<crate::kit::PlacedPiece>,
    /// Every solid of those pieces: its stable id, its part and material, and its brush in the level.
    pub kit_solids: Vec<KitSolidRef>,
    /// What placing the kit pieces found wrong (unknown ids, settings out of range): logged, never fatal.
    pub kit_problems: Vec<crate::kit::piece::PlaceProblem>,
    /// What each placement rule of the document did (its outline, the ids of its pieces): the builder draws it.
    pub rules: Vec<crate::kit::rules::RuleReport>,
}

/// One solid of a kit piece in a level: the breakable glass (DIRECTION_LOG 65) finds a pane's brush by its id.
#[derive(Debug, Clone, PartialEq)]
pub struct KitSolidRef {
    /// `kit::piece::solid_id`: map, piece id, part index (and the solid's number in the part after the first).
    pub id: String,
    pub piece: String,
    pub part: String,
    /// The material's id (`penetration.ron`).
    pub phys: String,
    /// Index into `level.world.brushes`.
    pub brush: usize,
}

/// The height of the ground (design z) under design `(x, y)` in `world`: the first surface below `above` metres
/// over the map's top, looking `down` metres.
pub fn ground_z(
    world: &crate::movement::collision::CollisionWorld,
    origin: [f64; 3],
    x: f64,
    y: f64,
    probe: (f64, f64),
) -> Option<f64> {
    let top = world.brushes.iter().map(|b| b.max.y).fold(f32::NEG_INFINITY, f32::max);
    if !top.is_finite() {
        return None;
    }
    let from = Vec3::new((x - origin[0]) as f32, top + probe.0 as f32, -(y - origin[1]) as f32);
    let reach = (top + probe.0 as f32) + probe.1 as f32;
    world.raycast(from, Vec3::NEG_Y, reach.max(1.0)).map(|(d, _)| (from.y - d) as f64 + origin[2])
}

/// How high what is built at design `(x, y)` stands over the ground itself (m): the top surface there
/// ([`ground_z`]) over the terrain under it, or, on a map without terrain (and over a hole in it), over the lowest
/// surface under the spot (the floor a building stands on). 0 on bare ground and where there is nothing. The
/// placement tools keep natural detail off roofs with it (`tools.ron` `built`).
pub fn built_height(
    world: &crate::movement::collision::CollisionWorld,
    origin: [f64; 3],
    x: f64,
    y: f64,
    probe: (f64, f64),
) -> f64 {
    let Some(top) = ground_z(world, origin, x, y, probe) else { return 0.0 };
    let top = (top - origin[2]) as f32;
    let at = Vec3::new((x - origin[0]) as f32, top + 1.0, -(y - origin[1]) as f32);
    let base = world.terrain.as_ref().and_then(|t| t.0.height_at(at)).or_else(|| {
        world
            .brushes
            .iter()
            .filter(|b| b.min.x <= at.x && at.x <= b.max.x && b.min.z <= at.z && at.z <= b.max.z)
            .filter_map(|b| b.ray_span(at, Vec3::NEG_Y).map(|(enter, ..)| at.y - enter))
            .min_by(f32::total_cmp)
    });
    base.map_or(0.0, |b| (top - b).max(0.0) as f64)
}

/// Put a layer on a code-built level: the collision of its blockout pieces, player clips, props and foliage volumes,
/// and its spawn markers (team `A`, `B`, or none for free-for-all) where a player fits. Every item counts in every
/// mode (the level is built before the mode is known).
pub fn apply_to_level(
    level: &mut Level,
    doc: &Placements,
    data: &BuilderData,
    assets_root: &Path,
) -> Result<AppliedLayer, BuildError> {
    doc.validate()?;
    let indexed = level.world.indexed();
    let start = level.world.brushes.len();
    let mut brushes: Vec<Brush> = vec![];
    // Kit pieces first, on the ground as it is before this layer (so a piece never lands on another of its layer).
    let mut applied = AppliedLayer::default();
    if !doc.pieces.is_empty() || !doc.rules.is_empty() {
        let catalog = crate::kit::Catalog::load(assets_root);
        let tools = crate::kit::rules::Tools::load(assets_root);
        let env = doc.env.clone().unwrap_or_default();
        let ground = |x: f64, y: f64| ground_z(&level.world, doc.origin, x, y, catalog.kit.ground_probe_m);
        // the rules expand on the ground as it is before this layer, like the pieces
        let built = |x: f64, y: f64| built_height(&level.world, doc.origin, x, y, catalog.kit.ground_probe_m);
        let site = crate::kit::expand::Site { ground: &ground, built: &built };
        let (placed, problems, rules) = crate::kit::expand::placed_on(doc, &catalog, &tools, site);
        applied.rules = rules;
        for p in &placed {
            // a moving part: its collision is the map's own, posed by the tick (`maps::scripted_at`)
            if p.mover().is_some() {
                continue;
            }
            for s in crate::kit::piece::export(p, &catalog, &env, &doc.map_id, doc.origin)? {
                applied.kit_solids.push(KitSolidRef {
                    id: s.id,
                    piece: s.piece,
                    part: s.part_name,
                    phys: s.volume.phys.clone(),
                    brush: start + brushes.len(),
                });
                brushes.push(brush(&s.volume));
            }
        }
        applied.kit = placed;
        applied.kit_problems = problems;
    }
    for piece in export_blockouts(doc, data, None)? {
        brushes.extend(piece.collision.iter().map(brush));
    }
    for clip in &doc.player_clips {
        let a = Vec3::from_array(design_to_bevy(clip.min, doc.origin).map(|v| v as f32));
        let b = Vec3::from_array(design_to_bevy(clip.max, doc.origin).map(|v| v as f32));
        brushes.push(Brush::cuboid(a.min(b), a.max(b), BrushKind::PlayerClip));
    }
    if !doc.instances.is_empty() {
        let catalog = PropCatalog::load(&assets_root.join("props/catalog.json"))?;
        brushes.extend(instantiate_props(assets_root, &catalog, doc, None)?.iter().map(brush));
    }
    brushes.extend(export_foliage(doc, None)?.iter().map(|f| brush(&f.collision)));
    for b in brushes {
        level.world.push(b);
    }
    let end = level.world.brushes.len();
    if indexed {
        level.world.build_index();
    }
    applied.brushes = start..end;
    for marker in &doc.spawns {
        let team = match marker.team.as_deref() {
            Some("B") | Some("b") => Some(Team::B),
            Some(_) => Some(Team::A),
            None => None,
        };
        match safe_spawn(&level.world, doc.origin, marker.position, team.unwrap_or(Team::A)) {
            Some(mut s) => {
                s.yaw = (marker.yaw_deg as f32 - 90.0).to_radians();
                s.team = team;
                level.spawns.push(s);
                applied.spawns += 1;
            }
            None => applied.skipped_spawns.push(marker.id.clone()),
        }
    }
    Ok(applied)
}

/// The base level of a code-built map, as its code builds it (no layer): `maps::by_name`, or the fjord range's
/// authored snapshot. `None` for an authored map or an unknown id.
pub fn code_level(assets_root: &Path, map: &str) -> Option<Level> {
    if map.trim().eq_ignore_ascii_case(crate::maps::fjord_range::MAP_ID) {
        return crate::maps::fjord_range::preview(assets_root).ok().map(|p| p.level);
    }
    crate::maps::by_name(map)
}
