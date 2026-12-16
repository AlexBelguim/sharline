//! The data-file watcher: which files count ([`watched`]), a snapshot of them ([`snapshot`]) and the debounce that
//! turns successive snapshots into "this file changed" once a file has stopped changing ([`Debouncer`]).
//!
//! It polls instead of using OS notifications: the data folder holds about a hundred small files, so a scan every
//! few tenths of a second costs well under a millisecond, needs no new dependency and behaves the same everywhere
//! (an editor that saves through a temporary file and a rename shows up as one change).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What a file looked like in one scan: its modification time and length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub modified: Option<SystemTime>,
    pub len: u64,
}

/// The builder's placements layer files in a map's folder (DIRECTION_LOG 55, design/systems/BUILDER_MODE.md):
/// watched too, so a capture server takes a job again when an agent saves its proposal.
/// And the map's base layer (DIRECTION_LOG 63: `dressing.ron`, and every `.ron` in `dressing/`).
pub const LAYER_FILES: [&str; 4] =
    ["placements.ron", "placements.proposal.ron", "placements.editor.ron", "dressing.ron"];
/// The folder of a map's dressing files beside `dressing.ron`.
pub const DRESSING_DIR: &str = "dressing";
/// A data map's header and the viewer's bookmarks (`docs/dev/MAP_DATA.md`, `docs/dev/VIEWER.md`).
pub const MAP_FILES: [&str; 3] = ["map.ron", "viewer_cameras.ron", "lighting.ron"];
/// Prefab folders: the shared library (`prefabs/`) and a map's own (`maps/<map>/prefabs/`).
pub const PREFAB_DIR: &str = "prefabs";

/// Every `.ron` file under `dir` (any depth), as (path relative to `root`, stamp), for those [`watched`] keeps.
fn scan_tree(root: &Path, dir: PathBuf, out: &mut Vec<(String, Stamp)>) {
    let mut stack = vec![dir];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            if watched(&rel) {
                out.push((rel, Stamp { modified: meta.modified().ok(), len: meta.len() }));
            }
        }
    }
}

/// Whether a file under the asset folder is watched: a `.ron` file under `data/` (relative path, `/` separators), or
/// a map's placements layer (`maps/<map>/placements.ron`, `.proposal.ron`, `.editor.ron`); not a hidden file, an
/// editor's backup or a temporary file.
pub fn watched(rel: &str) -> bool {
    let rel = rel.replace('\\', "/");
    let layer = rel.strip_prefix("maps/").and_then(|r| r.split_once('/')).is_some_and(|(_, f)| {
        LAYER_FILES.contains(&f)
            || MAP_FILES.contains(&f)
            || f.strip_prefix("dressing/").is_some_and(|d| d.ends_with(".ron") && !d.contains('/'))
            || f.strip_prefix("prefabs/").is_some_and(|d| d.ends_with(".ron"))
    });
    let prefab = rel.starts_with("prefabs/") && rel.ends_with(".ron");
    if !(rel.starts_with("data/") && rel.ends_with(".ron")) && !layer && !prefab {
        return false;
    }
    rel.split('/')
        .all(|part| !part.is_empty() && !part.starts_with('.') && !part.starts_with('~') && !part.ends_with('~'))
        && !rel.contains(".tmp")
        && !rel.contains(".swp")
}

/// Every watched file under `root` (the asset folder): its path relative to `root` with `/` separators, and its
/// stamp. Unreadable folders and files are skipped.
pub fn snapshot(root: &Path) -> Vec<(String, Stamp)> {
    let mut out = Vec::new();
    // the maps' own folders (not deeper: their art) for the layer files
    if let Ok(maps) = std::fs::read_dir(root.join("maps")) {
        for dir in maps.flatten().filter(|d| d.path().is_dir()) {
            scan_tree(root, dir.path().join(PREFAB_DIR), &mut out);
            for name in LAYER_FILES.iter().chain(MAP_FILES.iter()) {
                let path = dir.path().join(name);
                let Ok(meta) = std::fs::metadata(&path) else { continue };
                let Ok(rel) = path.strip_prefix(root) else { continue };
                let rel = rel.to_string_lossy().replace('\\', "/");
                out.push((rel, Stamp { modified: meta.modified().ok(), len: meta.len() }));
            }
            let Ok(dressing) = std::fs::read_dir(dir.path().join(DRESSING_DIR)) else { continue };
            for entry in dressing.flatten() {
                let (path, Ok(meta)) = (entry.path(), entry.metadata()) else { continue };
                let Ok(rel) = path.strip_prefix(root) else { continue };
                let rel = rel.to_string_lossy().replace('\\', "/");
                if meta.is_file() && watched(&rel) {
                    out.push((rel, Stamp { modified: meta.modified().ok(), len: meta.len() }));
                }
            }
        }
    }
    scan_tree(root, root.join(PREFAB_DIR), &mut out);
    let mut stack = vec![root.join("data")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            if watched(&rel) {
                out.push((rel, Stamp { modified: meta.modified().ok(), len: meta.len() }));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Turns scans into changes. The first scan only learns the files. After that a file whose stamp differs from the
/// one last reported counts as changed once it has kept its new stamp for `debounce_s` (an editor that writes in
/// several steps gives one change, after the last step). A new file counts like a change; a deleted one is forgotten.
#[derive(Debug, Clone, Default)]
pub struct Debouncer {
    debounce_s: f64,
    primed: bool,
    known: HashMap<String, Stamp>,
    /// A file seen with a new stamp: the stamp and when it was first seen.
    changing: HashMap<String, (Stamp, f64)>,
}

impl Debouncer {
    pub fn new(debounce_s: f64) -> Self {
        Debouncer { debounce_s: debounce_s.max(0.0), ..Default::default() }
    }

    /// One scan at `now` (seconds, any clock that only goes forward): the files that changed, sorted.
    pub fn step(&mut self, now: f64, files: impl IntoIterator<Item = (String, Stamp)>) -> Vec<String> {
        let files: HashMap<String, Stamp> = files.into_iter().collect();
        if !self.primed {
            self.primed = true;
            self.known = files;
            return Vec::new();
        }
        self.known.retain(|p, _| files.contains_key(p));
        self.changing.retain(|p, _| files.contains_key(p));
        let mut out = Vec::new();
        for (path, stamp) in files {
            if self.known.get(&path) == Some(&stamp) {
                self.changing.remove(&path);
                continue;
            }
            let since = match self.changing.get(&path) {
                Some((s, t)) if *s == stamp => *t,
                _ => {
                    self.changing.insert(path.clone(), (stamp, now));
                    now
                }
            };
            if now - since >= self.debounce_s {
                self.changing.remove(&path);
                self.known.insert(path.clone(), stamp);
                out.push(path);
            }
        }
        out.sort();
        out
    }
}
