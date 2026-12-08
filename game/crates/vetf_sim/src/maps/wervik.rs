//! The Wervik maps, built from the Wervik town kit and loaded like an authored Showhome v3 map, so the game draws
//! them with the same kit, ground and prop systems ([`CorePreview`]):
//!
//! - **WERVIK (TEST)** (`wervik`, alias `wervik_test`): a made-up Flemish street block, not real Wervik geography
//!   (`assets/maps/wervik/test_map/build_test_map.py`, staged by `assets/maps/wervik/deploy.py`).
//! - **WERVIK TOWN** (`wervik_town`): the real town centre at 1:1, phase B round 1 (DIRECTION_LOG 26): the three
//!   squares, Leiestraat, the church, the town hall, the quay and the road bridge with the Border Post pocket,
//!   from the open data in `art/briefs/wervik_full/` (`assets/maps/wervik/town/plan_town.py` and `build_town.py`,
//!   staged by `assets/maps/wervik/deploy.py --town`). A temporary bounds wall closes the slice.
//!
//! Each map is data in its folder under `game/assets/maps/` (`map_manifest.json` names the files):
//! - the kit scenes (GLBs; the town's houses come in three LOD files, their meshes named `LOD<k>_<from>_<to>_...`
//!   with the distances they show at); they use the kit's family textures in `maps/wervik/textures/`;
//! - `collision.json`: convex volumes in the design frame (the build mode's [`CollisionDocument`]);
//! - optionally `terrain.json` + its height samples: the walkable ground as a height field (the town);
//! - `placements.json` (or a build-mode `placements.editor.ron`): catalog props and the spawn markers.

use crate::build_mode::collision::{CollisionDocument, design_to_bevy, instantiate_props};
use crate::build_mode::{BuildError, Placements, PropCatalog};
use crate::level::{Level, SpawnPoint, Team};
use crate::maps::showhome_v3::{CorePreview, brush, safe_spawn};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Heightfield, SKIN, TerrainRef};
use glam::Vec3;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One Wervik map: its id on the wire and in `--host`, its title, its folder under `game/assets/maps/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WervikMap {
    pub id: &'static str,
    pub title: &'static str,
    pub folder: &'static str,
    aliases: &'static [&'static str],
}

/// WERVIK (TEST): the made-up street block. It has no card in HOST GAME or on the ship console any more
/// (DIRECTION_LOG 38: one version per map); `--host wervik` still loads it.
pub const TEST: WervikMap =
    WervikMap { id: "wervik", title: "WERVIK (TEST)", folder: "wervik", aliases: &["wervik_test"] };
/// OLD HAVEN (DIRECTION_LOG 38; the colony's first town): the real Wervik centre, phase B round 1. Its id stays
/// `wervik_town`.
pub const TOWN: WervikMap =
    WervikMap { id: "wervik_town", title: "Old Haven (WIP)", folder: "wervik_town", aliases: &[] };
pub const MAPS: [WervikMap; 2] = [TEST, TOWN];

/// WERVIK (TEST)'s id, title and folder (the town kit's textures and arrays live in that folder too).
pub const MAP_ID: &str = TEST.id;
pub const TITLE: &str = TEST.title;
pub const FOLDER: &str = TEST.folder;

/// The Wervik map a name means (its id or an alias, any case).
pub fn by_name(name: &str) -> Option<WervikMap> {
    let name = name.trim();
    MAPS.into_iter().find(|m| m.matches(name))
}

/// Whether a map name means one of the Wervik maps.
pub fn is_wervik(name: &str) -> bool {
    by_name(name).is_some()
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
    /// The walkable ground as a height field (`terrain.json`), when the map has one.
    #[serde(default)]
    pub terrain: Option<String>,
}

/// `terrain.json`: a height field in the design frame, f32 little-endian samples, rows from the south.
#[derive(Debug, Clone, Deserialize)]
pub struct TerrainHeader {
    pub origin: [f32; 2],
    pub cell: f32,
    pub nx: usize,
    pub ny: usize,
    pub file: String,
}

impl WervikMap {
    fn matches(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case(self.id) || self.aliases.iter().any(|a| name.eq_ignore_ascii_case(a))
    }

    pub fn folder(&self, assets_root: &Path) -> PathBuf {
        assets_root.join("maps").join(self.folder)
    }

    pub fn manifest(&self, assets_root: &Path) -> Result<Manifest, BuildError> {
        let path = self.folder(assets_root).join("map_manifest.json");
        let m: Manifest = serde_json::from_slice(&fs::read(&path)?)?;
        if !self.matches(&m.map_id) {
            return Err(BuildError::Invalid(format!("{} is for {}", path.display(), m.map_id)));
        }
        Ok(m)
    }

    /// The build mode's file for this map (F8 in a solo session); the map plays with it once it exists.
    pub fn editor_path(&self, assets_root: &Path) -> PathBuf {
        self.folder(assets_root).join("placements.editor.ron")
    }

    /// Loads the map: the level (collision, terrain, spawns) and the snapshot the game draws it from.
    pub fn load(&self, assets_root: &Path) -> Result<CorePreview, BuildError> {
        self.load_with_placements(assets_root, None)
    }

    /// [`Self::load`] with a build-mode document in place of the map's placements (nothing is written).
    pub fn load_with_placements(
        &self,
        assets_root: &Path,
        overlay: Option<&Placements>,
    ) -> Result<CorePreview, BuildError> {
        let folder = self.folder(assets_root);
        let manifest = self.manifest(assets_root)?;
        let (mut p, source) = match overlay {
            Some(p) => (p.clone(), self.editor_path(assets_root)),
            None => read_placements(&folder, &manifest)?,
        };
        if p.origin != manifest.origin {
            return Err(BuildError::Invalid(format!("{} placements and manifest origins differ", self.title)));
        }
        p.map_id = self.id.into();
        let catalog = PropCatalog::load(&assets_root.join("props/catalog.json"))?;
        let mut volumes = CollisionDocument::load(&folder.join(&manifest.collision))?.in_bevy(p.origin)?;
        let kit_scenes: Vec<String> = manifest.kit_scenes.iter().map(|s| format!("maps/{}/{s}", self.folder)).collect();
        if kit_scenes.is_empty() || kit_scenes.iter().any(|s| !assets_root.join(s).is_file()) {
            return Err(BuildError::Invalid(format!(
                "{} kit scenes are missing (run assets/maps/wervik/deploy.py)",
                self.title
            )));
        }
        // Every prop is in every mode (the maps have no extraction layer yet).
        volumes.extend(instantiate_props(assets_root, &catalog, &p, Some("tdm"))?);
        let prop_foliage = crate::build_mode::foliage::prop_foliage(assets_root, &catalog, &p, Some("tdm"))?;
        // Blockout pieces (DIRECTION_LOG 55), painted from builder.ron's palette.
        let builder = crate::build_mode::BuilderData::load(assets_root);
        for piece in crate::build_mode::blockout::export_blockouts(&p, &builder, Some("tdm"))? {
            volumes.extend(piece.collision);
        }
        let mut world = CollisionWorld::default();
        for v in &volumes {
            world.push(brush(v));
        }
        for clip in &p.player_clips {
            let a = Vec3::from_array(design_to_bevy(clip.min, p.origin).map(|v| v as f32));
            let b = Vec3::from_array(design_to_bevy(clip.max, p.origin).map(|v| v as f32));
            world.push(Brush::cuboid(a.min(b), a.max(b), BrushKind::PlayerClip));
        }
        if let Some(t) = &manifest.terrain {
            world.terrain = Some(TerrainRef(Arc::new(terrain(&folder.join(t), p.origin)?)));
        }
        // Thousands of volumes: traces walk a grid instead of testing them all.
        world.build_index();
        let mut level = Level {
            name: self.id.into(),
            world,
            ziplines: vec![],
            spawns: vec![],
            kill_y: manifest.kill_z,
            doors: vec![],
        };
        level.pose_doors(&[]);
        level.spawns = spawns(self, &level.world, &p)?;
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
            prop_foliage,
            asset_mode: "tdm".into(),
        })
    }
}

/// WERVIK (TEST)'s folder.
pub fn folder(assets_root: &Path) -> PathBuf {
    TEST.folder(assets_root)
}

/// WERVIK (TEST)'s manifest.
pub fn manifest(assets_root: &Path) -> Result<Manifest, BuildError> {
    TEST.manifest(assets_root)
}

/// WERVIK (TEST)'s build-mode file.
pub fn editor_path(assets_root: &Path) -> PathBuf {
    TEST.editor_path(assets_root)
}

/// Loads WERVIK (TEST).
pub fn load(assets_root: &Path) -> Result<CorePreview, BuildError> {
    TEST.load(assets_root)
}

/// [`load`] with a build-mode document in place of WERVIK (TEST)'s placements.
pub fn load_with_placements(assets_root: &Path, overlay: Option<&Placements>) -> Result<CorePreview, BuildError> {
    TEST.load_with_placements(assets_root, overlay)
}

/// The placements the map plays with: the build mode's editor file when there is one, else the authored file.
fn read_placements(folder: &Path, manifest: &Manifest) -> Result<(Placements, PathBuf), BuildError> {
    let editor = folder.join("placements.editor.ron");
    if editor.is_file() {
        return Ok((Placements::load(&editor)?, editor));
    }
    let path = folder.join(&manifest.placements);
    Ok((Placements::load(&path)?, path))
}

/// The walkable height field from `terrain.json` (design frame; the map's origin is subtracted).
fn terrain(header_path: &Path, origin: [f64; 3]) -> Result<Heightfield, BuildError> {
    let h: TerrainHeader = serde_json::from_slice(&fs::read(header_path)?)?;
    let dir = header_path.parent().unwrap_or(Path::new(""));
    let raw = fs::read(dir.join(&h.file))?;
    if raw.len() != h.nx * h.ny * 4 {
        return Err(BuildError::Invalid(format!("{} has {} bytes for {} x {} samples", h.file, raw.len(), h.nx, h.ny)));
    }
    let heights: Vec<f32> = raw.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b) - origin[2] as f32).collect();
    if heights.iter().any(|z| !z.is_finite()) {
        return Err(BuildError::Invalid(format!("{} has a non-finite height", h.file)));
    }
    Heightfield::new(
        [h.origin[0] - origin[0] as f32, h.origin[1] - origin[1] as f32],
        h.cell,
        h.nx,
        h.ny,
        heights,
        |_| false,
    )
    .map_err(BuildError::Invalid)
}

/// A spawn at a marker ([`safe_spawn`]); on a sloping height field, whose ground at the player box's corners can be
/// a centimetre or two above its middle, the box is lifted a few centimetres until it is clear (the player drops
/// onto the ground on the first tick).
fn spawn_at(world: &CollisionWorld, origin: [f64; 3], position: [f64; 3], team: Team) -> Option<SpawnPoint> {
    if let Some(s) = safe_spawn(world, origin, position, team) {
        return Some(s);
    }
    let base = Vec3::from_array(design_to_bevy(position, origin).map(|v| v as f32));
    let ground = world.trace_box(base + Vec3::Y * 0.3, base - Vec3::Y * 0.6, Vec3::ZERO);
    if !ground.hit() || ground.start_solid || !ground.walkable || ground.normal.y < 0.97 {
        return None;
    }
    let half = Vec3::new(0.32, 0.9, 0.32);
    [0.03, 0.06, 0.09].into_iter().find_map(|lift| {
        let feet = ground.end + Vec3::Y * (SKIN * 3. + lift);
        let centre = feet + Vec3::Y * half.y;
        (!world.trace_solid(centre, centre, half).start_solid).then_some(SpawnPoint {
            pos: feet,
            yaw: if team == Team::A { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 },
            team: Some(team),
        })
    })
}

/// The spawn markers that stand on walkable ground with room for a player (team A, team B, or neutral). TDM uses a
/// team's own; free-for-all uses them all.
fn spawns(map: &WervikMap, world: &CollisionWorld, p: &Placements) -> Result<Vec<SpawnPoint>, BuildError> {
    let mut out: Vec<SpawnPoint> = vec![];
    for marker in p.spawns.iter().filter(|m| matches!(m.mode.as_str(), "all" | "tdm" | "ffa")) {
        let team = match marker.team.as_deref() {
            Some("B") => Team::B,
            _ => Team::A,
        };
        if let Some(mut s) = spawn_at(world, p.origin, marker.position, team) {
            s.yaw = (marker.yaw_deg as f32 - 90.).to_radians();
            s.team = marker.team.as_ref().map(|_| team);
            if out.iter().all(|old| old.pos.distance(s.pos) > 1.) {
                out.push(s);
            }
        }
    }
    for team in [Team::A, Team::B] {
        if !out.iter().any(|s| s.team.is_none() || s.team == Some(team)) {
            return Err(BuildError::Invalid(format!("{} has no collision-free spawn for {team:?}", map.title)));
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "wervik_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "wervik_town_tests.rs"]
mod town_tests;
