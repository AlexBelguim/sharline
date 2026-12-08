//! The data-file watcher: which files count ([`watched`]), a snapshot of them ([`snapshot`]) and the debounce that
//! turns successive snapshots into "this file changed" once a file has stopped changing ([`Debouncer`]).
//!
//! It polls instead of using OS notifications: the data folder holds about a hundred small files, so a scan every
//! few tenths of a second costs well under a millisecond, needs no new dependency and behaves the same everywhere
//! (an editor that saves through a temporary file and a rename shows up as one change).

use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

/// What a file looked like in one scan: its modification time and length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub modified: Option<SystemTime>,
    pub len: u64,
}

/// Whether a file under the asset folder is watched: a `.ron` file under `data/` (relative path, `/` separators),
/// not a hidden file, an editor's backup or a temporary file.
pub fn watched(rel: &str) -> bool {
    let rel = rel.replace('\\', "/");
    if !rel.starts_with("data/") || !rel.ends_with(".ron") {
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
