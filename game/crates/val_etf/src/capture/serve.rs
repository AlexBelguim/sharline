//! The capture server's folder (`--capture-serve <folder>`): jobs are dropped into it as `<name>.ron` files and taken
//! oldest first. A taken job moves to `done/<name>.ron`, and its result goes to `done/<name>.result.json` (the same
//! report as `capture.json`) once its pictures are written. `status.json` says what the server is doing. A file
//! named `stop` in the folder closes the server (so does `serve.idle_exit_s` without a job).
//!
//! Only one server runs on the machine at a time: it holds a lock file in the temp folder for as long as it runs (the
//! OS lets go of it if the process dies).

use std::fs::File;
use std::path::{Path, PathBuf};

/// The machine-wide lock, and the note beside it saying who holds it.
pub fn lock_dir() -> PathBuf {
    std::env::temp_dir().join("vetf_capture")
}

/// Take the server lock; an error names the folder the running server serves.
pub fn acquire_lock(folder: &Path) -> Result<File, String> {
    let dir = lock_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join("serve.lock");
    let info = dir.join("serve.info");
    match open_exclusive(&path) {
        Ok(f) => {
            let _ = std::fs::write(&info, format!("pid {}\nfolder {}\n", std::process::id(), folder.display()));
            Ok(f)
        }
        Err(e) => {
            let who = std::fs::read_to_string(&info).unwrap_or_default().replace('\n', "; ");
            Err(format!("another capture server is running ({}): {e}", who.trim_end_matches("; ")))
        }
    }
}

#[cfg(windows)]
fn open_exclusive(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    // No sharing: a second open fails while this process holds it, and the OS closes it if the process dies.
    std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).share_mode(0).open(path)
}

#[cfg(not(windows))]
fn open_exclusive(path: &Path) -> std::io::Result<File> {
    std::fs::OpenOptions::new().write(true).create_new(true).open(path)
}

/// Let go of the lock (on platforms where it is a file that must be removed).
pub fn release_lock(lock: File) {
    drop(lock);
    #[cfg(not(windows))]
    let _ = std::fs::remove_file(lock_dir().join("serve.lock"));
}

/// The next job file in the folder: `*.ron`, oldest first (by modification time, then name).
#[cfg(test)]
pub fn next_job(folder: &Path) -> Option<PathBuf> {
    jobs(folder).into_iter().next()
}

/// Every job file in the folder, oldest first.
pub fn jobs(folder: &Path) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut jobs: Vec<(std::time::SystemTime, PathBuf)> = dir
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let meta = e.metadata().ok()?;
            let is_job = meta.is_file()
                && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ron"))
                && !p.file_name()?.to_string_lossy().starts_with('.');
            is_job.then(|| (meta.modified().unwrap_or(std::time::UNIX_EPOCH), p))
        })
        .collect();
    jobs.sort();
    jobs.into_iter().map(|(_, p)| p).collect()
}

/// The next job with map affinity (MAP_KIT.md 5.1): the oldest job for the map already loaded goes first, so five
/// agents on five maps do not make the server load a level per job; after `max_streak` such jobs in a row the
/// oldest job of all goes, so nobody waits for ever. `streak`: how many jobs in a row the loaded map has had.
pub fn pick_job(folder: &Path, loaded: Option<&str>, streak: u32, max_streak: u32) -> Option<PathBuf> {
    let jobs = jobs(folder);
    let oldest = jobs.first()?.clone();
    let Some(loaded) = loaded.filter(|_| streak < max_streak) else { return Some(oldest) };
    let same = jobs.iter().find(|p| map_of(p).is_some_and(|m| m.eq_ignore_ascii_case(loaded)));
    Some(same.cloned().unwrap_or(oldest))
}

/// The map a job file asks for (none: it does not parse; the server refuses it when it is taken).
pub fn map_of(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    super::job::Job::parse(&text).ok().map(|j| j.map)
}

/// The waiting jobs' names, oldest first.
pub fn queue(folder: &Path) -> Vec<String> {
    jobs(folder).iter().filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).collect()
}

/// A number that changes when the kit's catalog does (`data/kit/*.ron`): `status.json` gives it, so an agent sees
/// whether the server has the catalog it wrote.
pub fn kit_rev(assets_root: &Path) -> u64 {
    let mut files: Vec<PathBuf> = std::fs::read_dir(assets_root.join("data").join("kit"))
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect())
        .unwrap_or_default();
    files.sort();
    let mut bytes = Vec::new();
    for f in files {
        bytes.extend_from_slice(f.file_name().unwrap_or_default().to_string_lossy().as_bytes());
        bytes.extend(std::fs::read(&f).unwrap_or_default());
    }
    vetf_sim::kit::fnv(&bytes, 6) & 0xffff_ffff
}

/// Take a job: read it and move it to `done/`. Returns its text and its name (the file stem).
pub fn take(path: &Path) -> Result<(String, String), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "job".into());
    let done = done_dir(path.parent().unwrap_or(Path::new(".")));
    std::fs::create_dir_all(&done).map_err(|e| format!("{}: {e}", done.display()))?;
    let to = done.join(path.file_name().unwrap_or_default());
    let _ = std::fs::remove_file(&to);
    if std::fs::rename(path, &to).is_err() {
        std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok((text, stem))
}

pub fn done_dir(folder: &Path) -> PathBuf {
    folder.join("done")
}

/// Where a job's result goes.
pub fn result_path(folder: &Path, stem: &str) -> PathBuf {
    done_dir(folder).join(format!("{stem}.result.json"))
}

/// Whether the folder holds a `stop` file (removed when seen).
pub fn stop_requested(folder: &Path) -> bool {
    let stop = folder.join("stop");
    if stop.exists() {
        let _ = std::fs::remove_file(stop);
        true
    } else {
        false
    }
}

/// What `status.json` says beside the state: the map loaded, and the last job done.
#[derive(Debug, Clone, Default)]
pub struct StatusNote {
    pub map: Option<String>,
    /// The last job: its name, its seconds, and whether it kept the level.
    pub last: Option<(String, f32, bool)>,
}

/// `status.json`: idle or working on a job, since when; the map loaded, the jobs waiting, the kit catalog's
/// revision, and the last job's time.
pub fn write_status(folder: &Path, state: &str, job: Option<&str>, note: &StatusNote) {
    let v = serde_json::json!({
        "pid": std::process::id(),
        "state": state,
        "job": job,
        "since": super::report::unix_now(),
        "map": note.map,
        "queue": queue(folder),
        "kit_rev": kit_rev(crate::config::assets_root()),
        "last": note.last.as_ref().map(|(name, s, kept)| serde_json::json!({ "job": name, "seconds": s, "level_kept": kept })),
    });
    let _ = std::fs::write(folder.join("status.json"), serde_json::to_string_pretty(&v).unwrap_or_default());
}
