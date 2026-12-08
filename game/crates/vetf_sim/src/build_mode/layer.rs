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
    let mut applied = AppliedLayer { brushes: start..end, ..Default::default() };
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
