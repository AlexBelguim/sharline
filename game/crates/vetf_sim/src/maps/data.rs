//! One store for the maps' data files (`design/systems/MAP_KIT.md` 3.4), so a capture session can show a changed
//! file without a restart.
//!
//! [`load`] gives a map's `assets/data/new_maps/<map>.ron`, parsed once: from the asset folder when one is set
//! ([`set_assets_root`]: the game, capture, the check), else the copy built into the map's crate (tests).
//! [`invalidate`] drops it, so the next `load` reads the file again. What a map derives from its data (a height
//! field, its static pieces) is cached by content ([`derived`]): a reload that did not touch the part it was built
//! from reuses it.
//!
//! A played match never swaps its data: only a capture session invalidates (`val_etf`'s `dev_reload`).

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

type Shared = Arc<dyn Any + Send + Sync>;

#[derive(Default)]
struct Store {
    root: Option<PathBuf>,
    data: HashMap<(String, TypeId), Shared>,
    /// A derived value by map and slot, with the key of what it was built from.
    derived: HashMap<(String, &'static str), (u64, Shared)>,
    /// How many times a map's file was parsed, and a derived value built (by map and slot).
    loads: HashMap<String, u64>,
    builds: HashMap<(String, &'static str), u64>,
}

fn store() -> &'static RwLock<Store> {
    static S: OnceLock<RwLock<Store>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// Where data files are read from (`game/assets`). Until it is set, every map's data is its built-in copy.
pub fn set_assets_root(root: &Path) {
    let mut s = store().write().unwrap_or_else(|e| e.into_inner());
    if s.root.as_deref() != Some(root) {
        s.root = Some(root.to_path_buf());
        s.data.clear();
    }
}

/// The file a map's data is read from, if an asset folder is set.
pub fn file_of(map: &str) -> Option<PathBuf> {
    let s = store().read().unwrap_or_else(|e| e.into_inner());
    s.root.as_ref().map(|r| r.join("data").join("new_maps").join(format!("{map}.ron")))
}

/// Map `map`'s data as `T`: cached; from the asset folder's file when one is set and it parses, else from
/// `embedded` (the copy built into the map's crate, which must parse).
pub fn load<T: serde::de::DeserializeOwned + Send + Sync + 'static>(map: &str, embedded: &str) -> Arc<T> {
    let key = (map.to_string(), TypeId::of::<T>());
    if let Some(v) = store().read().unwrap_or_else(|e| e.into_inner()).data.get(&key) {
        return v.clone().downcast::<T>().expect("the store keeps a type under its own id");
    }
    let parse = |text: &str| ron::from_str::<T>(text);
    let from_file = file_of(map).and_then(|path| {
        let text = std::fs::read_to_string(&path).ok()?;
        parse(&text).map_err(|e| eprintln!("{}: {e}; using the built-in copy", path.display())).ok()
    });
    let value: Arc<T> = Arc::new(match from_file {
        Some(v) => v,
        None => parse(embedded).unwrap_or_else(|e| panic!("game/assets/data/new_maps/{map}.ron is valid: {e}")),
    });
    let mut s = store().write().unwrap_or_else(|e| e.into_inner());
    *s.loads.entry(map.to_string()).or_default() += 1;
    s.data.insert(key, value.clone());
    value
}

/// Forget map `map`'s data: the next [`load`] reads its file again. What was derived from it stays until its
/// content key changes.
pub fn invalidate(map: &str) {
    let mut s = store().write().unwrap_or_else(|e| e.into_inner());
    s.data.retain(|(m, _), _| m != map);
}

/// How many times map `map`'s data was parsed.
pub fn loads(map: &str) -> u64 {
    store().read().unwrap_or_else(|e| e.into_inner()).loads.get(map).copied().unwrap_or(0)
}

/// A key for [`derived`] from the content a value is built from (its `Debug` text: stable within one run).
pub fn content_key<T: std::fmt::Debug + ?Sized>(content: &T) -> u64 {
    crate::kit::fnv(format!("{content:?}").as_bytes(), 5)
}

/// A value a map derives from part of its data (`slot`: "height_field", "static_pieces"), cached by the key of that
/// part: built again only when the key differs from the one it was last built with.
pub fn derived<V: Send + Sync + 'static>(map: &str, slot: &'static str, key: u64, build: impl FnOnce() -> V) -> Arc<V> {
    let id = (map.to_string(), slot);
    if let Some((k, v)) = store().read().unwrap_or_else(|e| e.into_inner()).derived.get(&id)
        && *k == key
        && let Ok(v) = v.clone().downcast::<V>()
    {
        return v;
    }
    // built outside the lock: a build may load data itself
    let value = Arc::new(build());
    let mut s = store().write().unwrap_or_else(|e| e.into_inner());
    *s.builds.entry(id.clone()).or_default() += 1;
    s.derived.insert(id, (key, value.clone()));
    value
}

/// How many times map `map`'s `slot` was built.
pub fn builds(map: &str, slot: &'static str) -> u64 {
    store().read().unwrap_or_else(|e| e.into_inner()).builds.get(&(map.to_string(), slot)).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Terrain {
        seed: u32,
        height_m: f32,
    }

    #[derive(Debug, Deserialize, PartialEq)]
    struct Demo {
        raid_s: u32,
        terrain: Terrain,
    }

    const BUILT_IN: &str = "(raid_s: 100, terrain: (seed: 1, height_m: 6.0))";

    /// One test for the whole store: it is one global, and tests run side by side.
    #[test]
    fn data_loads_once_reloads_after_invalidate_and_derived_values_follow_their_content() {
        // no asset folder: the built-in copy, parsed once
        let a = load::<Demo>("store_test_embedded", BUILT_IN);
        assert_eq!(a.raid_s, 100);
        let b = load::<Demo>("store_test_embedded", BUILT_IN);
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(loads("store_test_embedded"), 1);

        // an asset folder: its file wins, and a changed file shows after `invalidate`
        let root = std::env::temp_dir().join(format!("vetf_data_store_{}", std::process::id()));
        let dir = root.join("data").join("new_maps");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("store_test.ron");
        std::fs::write(&file, "(raid_s: 200, terrain: (seed: 1, height_m: 6.0))").unwrap();
        set_assets_root(&root);
        assert_eq!(file_of("store_test"), Some(file.clone()));
        let d = load::<Demo>("store_test", BUILT_IN);
        assert_eq!(d.raid_s, 200);
        let field = |d: &Demo| {
            let (seed, h) = (d.terrain.seed, d.terrain.height_m);
            derived("store_test", "height_field", content_key(&d.terrain), move || vec![h; 4 + seed as usize])
        };
        let f1 = field(&d);
        assert_eq!(builds("store_test", "height_field"), 1);

        // a gameplay number changes: the file is read again, the height field is the same one (no rebuild)
        std::fs::write(&file, "(raid_s: 300, terrain: (seed: 1, height_m: 6.0))").unwrap();
        assert_eq!(load::<Demo>("store_test", BUILT_IN).raid_s, 200, "cached until it is invalidated");
        invalidate("store_test");
        let d = load::<Demo>("store_test", BUILT_IN);
        assert_eq!((d.raid_s, loads("store_test")), (300, 2));
        let f2 = field(&d);
        assert!(Arc::ptr_eq(&f1, &f2));
        assert_eq!(builds("store_test", "height_field"), 1, "an unchanged terrain block reuses the height field");

        // the terrain changes: built again
        std::fs::write(&file, "(raid_s: 300, terrain: (seed: 2, height_m: 9.0))").unwrap();
        invalidate("store_test");
        let d = load::<Demo>("store_test", BUILT_IN);
        let f3 = field(&d);
        assert_eq!((f3.len(), f3[0]), (6, 9.0));
        assert_eq!(builds("store_test", "height_field"), 2);

        // a file that does not parse: the built-in copy (said on stderr), never a panic
        std::fs::write(&file, "(raid_s: oops").unwrap();
        invalidate("store_test");
        assert_eq!(load::<Demo>("store_test", BUILT_IN).raid_s, 100);
        // a map with no file in the folder: its built-in copy
        assert_eq!(load::<Demo>("store_test_nofile", BUILT_IN).raid_s, 100);
        let _ = std::fs::remove_dir_all(&root);
    }
}
