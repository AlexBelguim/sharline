//! "Delete my data" on this PC (ACCOUNTS.md section 6.2): every file of the game's config folder, the launcher's
//! personal files, and the install folder's log and download caches. The installed game and the publisher's
//! release key stay. [`plan`] lists every file first (the confirm shows it), [`wipe`] deletes exactly that list.

use std::path::{Path, PathBuf};

/// The launcher's files about the player (in its data folder).
pub const LAUNCHER_PERSONAL: &[&str] = &["settings.json", "identity_key", "peers.json", "launcher.log"];
/// Kept in the launcher's data folder, and why.
pub const LAUNCHER_KEPT: &[(&str, &str)] = &[
    ("release_key", "the publisher's release key signs releases, not you; without it no friend's launcher updates"),
    ("launcher.lock", "held by the open launcher"),
];

/// The folders to clean.
#[derive(Clone, Debug)]
pub struct Places {
    /// The game's config folder (`%APPDATA%\shardline`): wiped whole.
    pub game_config: PathBuf,
    /// The launcher's data folder (`%APPDATA%\SHARDLINE\launcher`).
    pub launcher_data: Option<PathBuf>,
    /// The install folder (`%LOCALAPPDATA%\SHARDLINE`).
    pub install: Option<PathBuf>,
    /// Also the installed game (`versions`, `blobs`, `current.json`); the launcher's own folders stay (UNINSTALL
    /// removes the launcher).
    pub game_files: bool,
}

/// What goes and what stays.
#[derive(Clone, Debug, Default)]
pub struct WipePlan {
    /// Every file that is deleted.
    pub files: Vec<PathBuf>,
    /// Folders deleted after their files (the game's config folder, download caches).
    pub dirs: Vec<PathBuf>,
    /// What stays, and why.
    pub kept: Vec<(PathBuf, String)>,
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&path, out),
            Ok(_) => out.push(path),
            Err(_) => {}
        }
    }
}

/// Everything "Delete my data" removes from these folders.
pub fn plan(places: &Places) -> WipePlan {
    let mut p = WipePlan::default();
    if places.game_config.is_dir() {
        walk(&places.game_config, &mut p.files);
        p.dirs.push(places.game_config.clone());
    }
    if let Some(data) = &places.launcher_data {
        for name in LAUNCHER_PERSONAL {
            let f = data.join(name);
            if f.is_file() {
                p.files.push(f);
            }
        }
        // Half-written settings or peer files.
        if let Ok(entries) = std::fs::read_dir(data) {
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().ends_with(".tmp") && e.path().is_file() {
                    p.files.push(e.path());
                }
            }
        }
        for (name, why) in LAUNCHER_KEPT {
            let f = data.join(name);
            if f.exists() {
                p.kept.push((f, why.to_string()));
            }
        }
    }
    if let Some(install) = &places.install {
        let log = install.join("game.log");
        if log.is_file() {
            p.files.push(log);
        }
        let downloads = install.join("downloads");
        if downloads.is_dir() {
            walk(&downloads, &mut p.files);
            p.dirs.push(downloads);
        }
        if let Ok(entries) = std::fs::read_dir(install.join("versions")) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if (name.starts_with(".staging-") || name.starts_with(".trash-")) && e.path().is_dir() {
                    walk(&e.path(), &mut p.files);
                    p.dirs.push(e.path());
                }
            }
        }
        if places.game_files {
            for dir in ["versions", "blobs"] {
                let d = install.join(dir);
                if d.is_dir() {
                    walk(&d, &mut p.files);
                    p.dirs.push(d);
                }
            }
            let pointer = install.join("current.json");
            if pointer.is_file() {
                p.files.push(pointer);
            }
        } else if install.join("versions").is_dir() {
            p.kept.push((install.join("versions"), "the installed game (not personal data)".into()));
        }
    }
    p
}

/// What [`wipe`] did.
#[derive(Clone, Debug, Default)]
pub struct WipeReport {
    pub removed: usize,
    pub failed: Vec<(PathBuf, String)>,
}

/// Delete everything in the plan (files first, then the folders).
pub fn wipe(plan: &WipePlan) -> WipeReport {
    let mut r = WipeReport::default();
    for f in &plan.files {
        match std::fs::remove_file(f) {
            Ok(()) => r.removed += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => r.failed.push((f.clone(), e.to_string())),
        }
    }
    for d in &plan.dirs {
        match std::fs::remove_dir_all(d) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => r.failed.push((d.clone(), e.to_string())),
        }
    }
    r
}

/// Listed files that still exist (empty after a clean wipe).
pub fn left_over(plan: &WipePlan) -> Vec<PathBuf> {
    plan.files.iter().chain(&plan.dirs).filter(|p| p.exists()).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;
    use crate::testutil::TempDir;

    fn write(p: &Path, text: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Wipe completeness: every file the plan lists is gone afterwards, unknown files in the config folder too;
    /// the release key and the installed game stay.
    #[test]
    fn every_listed_file_is_gone_and_the_game_and_release_key_stay() {
        let root = TempDir::new("wipe");
        let cfg = root.path().join("shardline");
        for name in [
            files::IDENTITY,
            files::DEVICE,
            files::ACCOUNT,
            files::PROFILE,
            files::FRIENDS,
            files::HISTORY,
            files::SETTINGS,
            files::LOADOUTS,
            files::RECENT,
            files::HOTBAR,
            files::GAME_LOCK,
            "something_new.ron",
        ] {
            write(&cfg.join(name), "x");
        }
        write(&cfg.join("cache").join("thumb.png"), "x");
        let data = root.path().join("launcher");
        for name in LAUNCHER_PERSONAL {
            write(&data.join(name), "x");
        }
        write(&data.join("settings.json.tmp"), "x");
        write(&data.join("release_key"), "keep me");
        let install = root.path().join("install");
        write(&install.join("game.log"), "WREN joined");
        write(&install.join("downloads").join("abc.part"), "x");
        write(&install.join("versions").join(".staging-0.1.6").join("SHARDLINE.exe"), "x");
        write(&install.join("versions").join("0.1.5").join("SHARDLINE.exe"), "game");
        write(&install.join("current.json"), "{}");

        let places = Places {
            game_config: cfg.clone(),
            launcher_data: Some(data.clone()),
            install: Some(install.clone()),
            game_files: false,
        };
        let p = plan(&places);
        assert_eq!(p.files.len(), 12 + 1 + 4 + 1 + 3, "{:#?}", p.files);
        assert!(p.files.contains(&cfg.join("something_new.ron")), "files the plan does not know go too");
        let report = wipe(&p);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(report.removed, p.files.len());
        assert!(left_over(&p).is_empty(), "{:?}", left_over(&p));
        assert!(!cfg.exists(), "the config folder itself is gone");
        assert_eq!(std::fs::read_to_string(data.join("release_key")).unwrap(), "keep me");
        assert!(install.join("versions").join("0.1.5").join("SHARDLINE.exe").is_file(), "the game stays");
        assert!(p.kept.iter().any(|(k, _)| k.ends_with("release_key")));
        // Nothing to do the second time.
        assert!(plan(&places).files.is_empty());

        // With the game files too: the versions, blobs and pointer go; the installed launcher stays.
        write(&install.join("blobs").join("abc"), "x");
        write(&install.join("launcher").join("SHARDLINE Launcher.exe"), "launcher");
        let all = Places { game_files: true, ..places };
        let p = plan(&all);
        assert!(p.files.contains(&install.join("current.json")));
        assert!(wipe(&p).failed.is_empty());
        assert!(left_over(&p).is_empty());
        assert!(!install.join("versions").exists() && !install.join("blobs").exists());
        assert!(install.join("launcher").join("SHARDLINE Launcher.exe").is_file(), "UNINSTALL's job");
    }
}
