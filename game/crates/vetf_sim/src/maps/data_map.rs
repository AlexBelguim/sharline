//! Data-only maps (docs/dev/MAP_DATA.md): a map that is nothing but a folder, `assets/maps/<id>/map.ron` (its
//! header: name, ground, edges) and `dressing/` (its sectors: buildings, props, prefabs, lights, spawns, extracts).
//! No Rust is written for it and no central registry is edited: [`register_all`] finds every folder with a `map.ron`
//! and registers it with the map registry, so the game, capture, the viewer and `kit_check` load it by its id.
//!
//! The level holds the ground slab and the invisible edge walls the header describes, and a spawn in the middle;
//! everything else comes from the dressing, which the placements layer puts on it like on any code-built map (its
//! collision from the same pieces the renderer draws).
//!
//! The registry keeps plain function pointers, so each data map takes one of [`SLOTS`] fixed slots (a map's build
//! function reads which id its slot holds). Past that many data maps, the rest are skipped with a warning.
use super::registry::{self, MapDef};
use super::{Rect, design, design_yaw};
use crate::level::{Level, SpawnPoint};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Look};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

/// The header file of a data map.
pub const HEADER: &str = "map.ron";

/// How many data maps can be registered at once.
pub const SLOTS: usize = 16;

fn default_thickness() -> f64 {
    2.0
}
fn default_look() -> Look {
    Look::Concrete
}
fn yes() -> bool {
    true
}
fn default_wall_h() -> f64 {
    40.0
}
fn default_kill() -> f64 {
    -30.0
}

/// The ground: a flat slab whose top is at `z`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// The south-west and north-east corners (design x, y).
    #[serde(deserialize_with = "crate::build_mode::array2")]
    pub min: [f64; 2],
    #[serde(deserialize_with = "crate::build_mode::array2")]
    pub max: [f64; 2],
    #[serde(default)]
    pub z: f64,
    #[serde(default = "default_thickness")]
    pub thickness_m: f64,
    #[serde(default = "default_look")]
    pub look: Look,
}

/// `assets/maps/<id>/map.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataMapHeader {
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// `dev` (tools only), `building`, `released`.
    #[serde(default)]
    pub status: String,
    pub ground: Ground,
    /// Invisible walls round the ground's edge (`edge_height_m` high).
    #[serde(default = "yes")]
    pub edge_walls: bool,
    #[serde(default = "default_wall_h")]
    pub edge_height_m: f64,
    /// Falling below this (design z) resets a player.
    #[serde(default = "default_kill")]
    pub kill_z: f64,
    /// Where a player stands when the dressing has no spawn (design x, y, z) and the bearing they face.
    #[serde(default, deserialize_with = "crate::build_mode::option_array3")]
    pub fallback_spawn: Option<[f64; 3]>,
    #[serde(default)]
    pub fallback_yaw_deg: f64,
}

impl DataMapHeader {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| e.to_string())
    }

    pub fn load(assets_root: &Path, id: &str) -> Result<Self, String> {
        let path = header_path(assets_root, id);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The level: the ground, the edges and the fallback spawn. The dressing goes on it as the map's layer.
    pub fn level(&self, id: &str) -> Level {
        let g = &self.ground;
        let r = Rect::new(g.min[0] as f32, g.min[1] as f32, g.max[0] as f32, g.max[1] as f32);
        let top = g.z as f32;
        let mut world = CollisionWorld::default();
        let slab = |r: Rect, z0: f32, z1: f32| {
            let (a, b) = (design(r.x0, r.y1, z0), design(r.x1, r.y0, z1));
            (a.min(b), a.max(b))
        };
        let (lo, hi) = slab(r, top - g.thickness_m.max(0.1) as f32, top);
        world.push(Brush::cuboid(lo, hi, BrushKind::Solid).with_look(g.look));
        if self.edge_walls {
            let h = top + self.edge_height_m as f32;
            for e in [
                Rect::new(r.x0 - 1.0, r.y0 - 1.0, r.x0, r.y1 + 1.0),
                Rect::new(r.x1, r.y0 - 1.0, r.x1 + 1.0, r.y1 + 1.0),
                Rect::new(r.x0, r.y0 - 1.0, r.x1, r.y0),
                Rect::new(r.x0, r.y1, r.x1, r.y1 + 1.0),
            ] {
                let (lo, hi) = slab(e, top - 1.0, h);
                world.push(Brush::cuboid(lo, hi, BrushKind::PlayerClip));
            }
        }
        world.build_index();
        let at = self.fallback_spawn.unwrap_or([(g.min[0] + g.max[0]) * 0.5, (g.min[1] + g.max[1]) * 0.5, g.z]);
        let spawns = vec![SpawnPoint {
            pos: design(at[0] as f32, at[1] as f32, at[2] as f32),
            yaw: design_yaw(self.fallback_yaw_deg as f32),
            team: None,
        }];
        Level { name: id.to_string(), world, ziplines: vec![], spawns, kill_y: self.kill_z as f32, doors: vec![] }
    }
}

/// Where a data map's header is.
pub fn header_path(assets_root: &Path, id: &str) -> PathBuf {
    assets_root.join("maps").join(id).join(HEADER)
}

/// Whether `assets/maps/<id>/` is a data map.
pub fn is_data_map(assets_root: &Path, id: &str) -> bool {
    header_path(assets_root, id).is_file()
}

/// The ids of every data map under `assets/maps/`, sorted.
pub fn discover(assets_root: &Path) -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(assets_root.join("maps"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join(HEADER).is_file())
        .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
        .collect();
    ids.sort();
    ids
}

struct Slots {
    root: PathBuf,
    ids: Vec<String>,
}

fn slots() -> &'static RwLock<Slots> {
    static S: OnceLock<RwLock<Slots>> = OnceLock::new();
    S.get_or_init(|| RwLock::new(Slots { root: PathBuf::new(), ids: Vec::new() }))
}

fn build_slot(k: usize) -> Option<Level> {
    let (root, id) = {
        let s = slots().read().unwrap_or_else(|e| e.into_inner());
        (s.root.clone(), s.ids.get(k)?.clone())
    };
    match DataMapHeader::load(&root, &id) {
        Ok(h) => Some(h.level(&id)),
        Err(e) => {
            eprintln!("data map {id}: {e}");
            None
        }
    }
}

macro_rules! slot_fns {
    ($($k:literal),*) => { [$({ fn b() -> Option<Level> { build_slot($k) } b as fn() -> Option<Level> }),*] };
}
static BUILDS: [fn() -> Option<Level>; SLOTS] = slot_fns!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);

/// Register every data map under `assets_root/maps/` (again is a no-op for a map already registered). A map id the
/// registry already has (a code-built map with a `map.ron` beside it) is left to its code. Returns the ids
/// registered.
pub fn register_all(assets_root: &Path) -> Vec<String> {
    let mut done = Vec::new();
    for id in discover(assets_root) {
        if registry::get(&id).is_some() {
            continue;
        }
        let k = {
            let mut s = slots().write().unwrap_or_else(|e| e.into_inner());
            s.root = assets_root.to_path_buf();
            if s.ids.len() >= SLOTS {
                eprintln!("data map {id}: more than {SLOTS} data maps; this one is not registered");
                continue;
            }
            s.ids.push(id.clone());
            s.ids.len() - 1
        };
        let def: &'static MapDef = Box::leak(Box::new(MapDef {
            id: Box::leak(id.clone().into_boxed_str()),
            build: BUILDS[k],
            ..MapDef::NONE
        }));
        registry::register(def);
        done.push(id);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER_TEXT: &str = r#"(
        name: "TEST YARD",
        status: "dev",
        ground: (min: [0, 0], max: [40, 30], z: 0.5, look: Asphalt),
        fallback_spawn: [5, 5, 0.5],
    )"#;

    #[test]
    fn a_header_builds_its_ground_edges_and_spawn() {
        let h = DataMapHeader::parse(HEADER_TEXT).unwrap();
        let l = h.level("test_yard");
        assert_eq!(l.name, "test_yard");
        assert_eq!(l.world.brushes.len(), 5, "the slab and four edge walls");
        let slab = &l.world.brushes[0];
        assert!((slab.max.y - 0.5).abs() < 1e-6, "the ground's top is at z");
        assert_eq!(slab.look, Look::Asphalt);
        assert_eq!(l.spawns.len(), 1);
        assert!((l.spawns[0].pos - design(5.0, 5.0, 0.5)).length() < 1e-6);
        assert!(l.world.brushes[1..].iter().all(|b| b.kind == BrushKind::PlayerClip));
    }

    #[test]
    fn a_folder_with_a_header_is_found_and_registered() {
        let root = std::env::temp_dir().join(format!("vetf_data_map_{}", std::process::id()));
        let dir = root.join("maps").join("zz_test_data_map");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(HEADER), HEADER_TEXT).unwrap();
        std::fs::create_dir_all(root.join("maps").join("no_header")).unwrap();
        assert_eq!(discover(&root), vec!["zz_test_data_map".to_string()]);
        let done = register_all(&root);
        assert_eq!(done, vec!["zz_test_data_map".to_string()]);
        let level = crate::maps::by_name("zz_test_data_map").expect("registered and built");
        assert_eq!(level.world.brushes.len(), 5);
        // again: nothing new
        assert!(register_all(&root).is_empty());
        std::fs::remove_dir_all(&root).ok();
    }
}
