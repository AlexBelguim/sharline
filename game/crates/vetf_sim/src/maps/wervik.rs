//! WERVIK (TEST): a made-up Flemish street block assembled from the Wervik town kit, the first playable slice of the
//! second map. Not real Wervik geography: an invented terraced street, side streets, back lanes, a car park and a
//! market square (`assets/maps/wervik/test_map/build_test_map.py`, staged by `assets/maps/wervik/deploy.py`).
//!
//! Everything is data under `game/assets/maps/wervik/` (`map_manifest.json` names the files), loaded like an
//! authored Showhome v3 map, so the game draws it with the same kit, ground and prop systems ([`CorePreview`]):
//! - `houses.glb` and `ground.glb`: the assembled street (the kit's family textures under `textures/`);
//! - `collision.json`: convex volumes in the design frame (the build mode's [`CollisionDocument`]): every kit piece's
//!   `COL_` volumes (brick walls with real openings, glass, doors, shop fronts, kerbs' steps, street iron), the ground
//!   slabs (the carriageway is 0.12 m below the pavements), a player clip filling every shut house to the ceiling, the
//!   two open shops' ceilings, and the map bounds;
//! - `placements.json` (or a build-mode `placements.editor.ron`): catalog props (cars, bins, junk, barricades, the
//!   shops' counters, shelves and fridges) and the spawn markers (team A at the west end, team B in the square; the
//!   free-for-all pool is both).

use crate::build_mode::collision::{CollisionDocument, design_to_bevy, instantiate_props};
use crate::build_mode::{BuildError, Placements, PropCatalog};
use crate::level::{Level, SpawnPoint, Team};
use crate::maps::showhome_v3::{CorePreview, brush, safe_spawn};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use glam::Vec3;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// The map's id on the wire and in `--host` (the ship console's Wervik slot); `wervik_test` is an alias.
pub const MAP_ID: &str = "wervik";
pub const TITLE: &str = "WERVIK (TEST)";
/// The map's folder under `game/assets/maps/` (the town kit's textures and arrays live there too).
pub const FOLDER: &str = "wervik";

/// Whether a map name means this map (`wervik` or `wervik_test`, any case).
pub fn is_wervik(name: &str) -> bool {
    let name = name.trim();
    name.eq_ignore_ascii_case(MAP_ID) || name.eq_ignore_ascii_case("wervik_test")
}

/// `map_manifest.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub map_id: String,
    pub title: String,
    /// Design-frame origin of the Bevy frame (Bevy = (x, z, -y) about it).
    pub origin: [f64; 3],
    pub kit_scenes: Vec<String>,
    pub collision: String,
    pub placements: String,
    /// x0, y0, x1, y1 in the design frame.
    pub play_bounds_design: [f64; 4],
    pub ceiling_m: f64,
    pub kill_z: f32,
    #[serde(default)]
    pub layout: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

pub fn folder(assets_root: &Path) -> PathBuf {
    assets_root.join("maps").join(FOLDER)
}

pub fn manifest(assets_root: &Path) -> Result<Manifest, BuildError> {
    let m: Manifest = serde_json::from_slice(&fs::read(folder(assets_root).join("map_manifest.json"))?)?;
    if !is_wervik(&m.map_id) {
        return Err(BuildError::Invalid(format!("maps/{FOLDER}/map_manifest.json is for {}", m.map_id)));
    }
    Ok(m)
}

/// The build mode's file for this map (F8 in a solo session); the map plays with it once it exists.
pub fn editor_path(assets_root: &Path) -> PathBuf {
    folder(assets_root).join("placements.editor.ron")
}

/// The placements the map plays with: the build mode's editor file when there is one, else the authored file.
fn read_placements(folder: &Path, manifest: &Manifest) -> Result<(Placements, PathBuf), BuildError> {
    let editor = folder.join("placements.editor.ron");
    if editor.is_file() {
        return Ok((Placements::load(&editor)?, editor));
    }
    let path = folder.join(&manifest.placements);
    let p = if path.extension().is_some_and(|e| e == "json") {
        let p: Placements = serde_json::from_slice(&fs::read(&path)?)?;
        p.validate()?;
        p
    } else {
        Placements::load(&path)?
    };
    Ok((p, path))
}

/// Loads the map: the level (collision, spawns) and the snapshot the game draws it from.
pub fn load(assets_root: &Path) -> Result<CorePreview, BuildError> {
    load_with_placements(assets_root, None)
}

/// [`load`] with a build-mode document in place of the map's placements (nothing is written).
pub fn load_with_placements(assets_root: &Path, overlay: Option<&Placements>) -> Result<CorePreview, BuildError> {
    let folder = folder(assets_root);
    let manifest = manifest(assets_root)?;
    let (mut p, source) = match overlay {
        Some(p) => (p.clone(), editor_path(assets_root)),
        None => read_placements(&folder, &manifest)?,
    };
    if p.origin != manifest.origin {
        return Err(BuildError::Invalid("Wervik placements and manifest origins differ".into()));
    }
    p.map_id = MAP_ID.into();
    let catalog = PropCatalog::load(&assets_root.join("props/catalog.json"))?;
    let mut volumes = CollisionDocument::load(&folder.join(&manifest.collision))?.in_bevy(p.origin)?;
    let kit_scenes: Vec<String> = manifest.kit_scenes.iter().map(|s| format!("maps/{FOLDER}/{s}")).collect();
    if kit_scenes.is_empty() || kit_scenes.iter().any(|s| !assets_root.join(s).is_file()) {
        return Err(BuildError::Invalid("Wervik kit scenes are missing (run assets/maps/wervik/deploy.py)".into()));
    }
    // Every prop is in every mode (the map has no extraction layer yet).
    volumes.extend(instantiate_props(assets_root, &catalog, &p, Some("tdm"))?);
    let mut world = CollisionWorld::default();
    for v in &volumes {
        world.push(brush(v));
    }
    for clip in &p.player_clips {
        let a = Vec3::from_array(design_to_bevy(clip.min, p.origin).map(|v| v as f32));
        let b = Vec3::from_array(design_to_bevy(clip.max, p.origin).map(|v| v as f32));
        world.push(Brush::cuboid(a.min(b), a.max(b), BrushKind::PlayerClip));
    }
    // A few thousand volumes: traces walk a grid instead of testing them all.
    world.build_index();
    let mut level =
        Level { name: MAP_ID.into(), world, ziplines: vec![], spawns: vec![], kill_y: manifest.kill_z, doors: vec![] };
    level.pose_doors(&[]);
    level.spawns = spawns(&level.world, &p)?;
    Ok(CorePreview {
        level,
        origin: p.origin,
        placements: p,
        catalog,
        placements_source: source,
        volumes,
        kit_scenes,
        play_bounds_design: manifest.play_bounds_design,
        fixed_foliage: vec![],
        foliage: vec![],
        asset_mode: "tdm".into(),
    })
}

/// The spawn markers that stand on walkable ground with room for a player (team A, team B, or neutral). TDM uses a
/// team's own; free-for-all uses them all.
fn spawns(world: &CollisionWorld, p: &Placements) -> Result<Vec<SpawnPoint>, BuildError> {
    let mut out: Vec<SpawnPoint> = vec![];
    for marker in p.spawns.iter().filter(|m| matches!(m.mode.as_str(), "all" | "tdm" | "ffa")) {
        let team = match marker.team.as_deref() {
            Some("B") => Team::B,
            _ => Team::A,
        };
        if let Some(mut s) = safe_spawn(world, p.origin, marker.position, team) {
            s.yaw = (marker.yaw_deg as f32 - 90.).to_radians();
            s.team = marker.team.as_ref().map(|_| team);
            if out.iter().all(|old| old.pos.distance(s.pos) > 1.) {
                out.push(s);
            }
        }
    }
    for team in [Team::A, Team::B] {
        if !out.iter().any(|s| s.team.is_none() || s.team == Some(team)) {
            return Err(BuildError::Invalid(format!("Wervik has no collision-free spawn for {team:?}")));
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "wervik_tests.rs"]
mod tests;
