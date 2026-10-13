//! Publisher side: put exactly what the game needs to run into a release folder.
//!
//! The installed layout is `<version>/SHARDLINE.exe` + `<version>/version.txt` + `<version>/assets/...`. The game
//! looks for an `assets` folder with `data/rules.ron` next to its exe (`val_etf::config::pick_assets_root`), and
//! the launcher also sets `VETF_ASSETS` when it starts the game, so the copy always finds its own assets.
//! `version.txt` holds the release version, which the game shows on its version line
//! (`val_etf::config::pick_release_version`; the launcher also passes it as `SHARDLINE_VERSION`).
//!
//! Left out of `game/assets/`: folders starting with `_` (local test props, thumbnail caches, raw sources) or
//! `.`, `test_props.ron`, notes and prompts (`*.md`), and source or scratch files (`.blend`, `.psd`, `.py`, ...).
//! The same rules as `make_dist.cmd`, plus the source formats.

use crate::manifest::{FileEntry, copy_with_hash};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

/// The game exe's name inside a release.
pub const GAME_EXE: &str = if cfg!(windows) { "SHARDLINE.exe" } else { "SHARDLINE" };
/// The release version, next to the game exe (the game reads it for its version line).
pub const VERSION_FILE: &str = "version.txt";
/// The variable the launcher passes the release version in when it starts the game.
pub const VERSION_ENV: &str = "SHARDLINE_VERSION";

const EXCLUDED_FILES: &[&str] = &["test_props.ron", "thumbs.db", "desktop.ini"];
const EXCLUDED_EXTENSIONS: &[&str] = &[
    "md", "blend", "blend1", "blend2", "psd", "kra", "xcf", "spp", "py", "pyc", "log", "bak", "tmp", "zip", "orig",
    "swp",
];

/// Is this entry of the assets folder left out of a release?
pub fn is_excluded(name: &str, is_dir: bool) -> bool {
    if name.starts_with('.') {
        return true;
    }
    if is_dir {
        return name.starts_with('_');
    }
    let lower = name.to_ascii_lowercase();
    if EXCLUDED_FILES.contains(&lower.as_str()) {
        return true;
    }
    Path::new(&lower).extension().and_then(|e| e.to_str()).is_some_and(|e| EXCLUDED_EXTENSIONS.contains(&e))
}

/// A Git LFS pointer file instead of the real content (the repo was cloned without `git lfs pull`).
pub fn is_lfs_pointer(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    if meta.len() > 1024 {
        return false;
    }
    std::fs::read(path).is_ok_and(|b| b.starts_with(b"version https://git-lfs.github.com/spec/"))
}

fn walk(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let dir = root.join(rel);
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<std::io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let kind = e.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        if is_excluded(&name, kind.is_dir()) {
            continue;
        }
        if kind.is_dir() {
            walk(root, &rel.join(&name), out)?;
        } else {
            out.push(rel.join(&name));
        }
    }
    Ok(())
}

fn to_manifest_path(rel: &Path) -> String {
    rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// Copy the game exe and its assets into `staging`, write `version.txt` (the release `version`), and return every
/// file with its hash, sorted by path.
pub fn stage_release(
    game_exe: &Path,
    assets_dir: &Path,
    staging: &Path,
    version: &str,
    log: &dyn Fn(String),
) -> Result<Vec<FileEntry>> {
    if !assets_dir.join("data").join("rules.ron").is_file() {
        bail!("{} is not the game's assets folder (no data/rules.ron)", assets_dir.display());
    }
    if !game_exe.is_file() {
        bail!("the game exe {} does not exist", game_exe.display());
    }
    let mut files = Vec::new();
    walk(assets_dir, Path::new(""), &mut files)?;
    log(format!("Staging the game exe and {} asset files...", files.len()));

    let mut entries = Vec::with_capacity(files.len() + 1);
    let (hash, size) = copy_with_hash(game_exe, &staging.join(GAME_EXE)).context("copying the game exe")?;
    entries.push(FileEntry { path: GAME_EXE.to_string(), hash, size });
    let version_text = format!("{}\n", version.trim());
    std::fs::write(staging.join(VERSION_FILE), &version_text).context("writing version.txt")?;
    let hash = blake3::hash(version_text.as_bytes()).to_hex().to_string();
    entries.push(FileEntry { path: VERSION_FILE.to_string(), hash, size: version_text.len() as u64 });

    let mut lfs = Vec::new();
    for rel in &files {
        let src = assets_dir.join(rel);
        if is_lfs_pointer(&src) {
            lfs.push(to_manifest_path(rel));
            continue;
        }
        let rel_in_release = Path::new("assets").join(rel);
        let (hash, size) = copy_with_hash(&src, &staging.join(&rel_in_release))
            .with_context(|| format!("copying {}", src.display()))?;
        entries.push(FileEntry { path: to_manifest_path(&rel_in_release), hash, size });
    }
    if !lfs.is_empty() {
        let shown: Vec<_> = lfs.iter().take(8).cloned().collect();
        bail!(
            "{} asset files are Git LFS pointers, not the real files (run `git lfs pull` in the repo first): {}{}",
            lfs.len(),
            shown.join(", "),
            if lfs.len() > shown.len() { ", ..." } else { "" }
        );
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let total: u64 = entries.iter().map(|e| e.size).sum();
    log(format!("Staged {} files, {:.1} MB.", entries.len(), total as f64 / 1e6));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, noise, write};

    #[test]
    fn exclusion_rules() {
        assert!(is_excluded("_tests", true));
        assert!(is_excluded("_thumbs", true));
        assert!(is_excluded(".git", true));
        assert!(!is_excluded("props", true));
        assert!(!is_excluded("_not_a_dir_rule.png", false));
        for f in
            ["test_props.ron", "NOTES.md", "PROMPT.md", "house.blend", "a.blend1", "tool.py", "x.log", ".gitattributes"]
        {
            assert!(is_excluded(f, false), "{f} kept");
        }
        for f in
            ["rules.ron", "ground.glb", "a.png", "b.ogg", "CREDITS.txt", "OFL.txt", "x.wgsl", "catalog.json", "f.ttf"]
        {
            assert!(!is_excluded(f, false), "{f} dropped");
        }
    }

    #[test]
    fn stages_exe_and_filtered_assets() {
        let dir = TempDir::new("stage");
        let assets = dir.path().join("assets");
        write(&assets.join("data/rules.ron"), b"(rules)");
        write(&assets.join("maps/showhome/ground.glb"), &noise(1, 3000));
        write(&assets.join("maps/showhome/test_props.ron"), b"local only");
        write(&assets.join("maps/showhome_v3/NOTES.md"), b"notes");
        write(&assets.join("props/_tests/trellis.glb"), b"local test prop");
        write(&assets.join("props/_thumbs/a.png"), b"cache");
        write(&assets.join("characters/rain/CREDITS.txt"), b"credits");
        let exe = dir.path().join("val_etf.exe");
        write(&exe, &noise(2, 4000));

        let staging = dir.path().join("staging");
        let files = stage_release(&exe, &assets, &staging, "0.1.5", &|_| {}).unwrap();
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                GAME_EXE,
                "assets/characters/rain/CREDITS.txt",
                "assets/data/rules.ron",
                "assets/maps/showhome/ground.glb",
                VERSION_FILE,
            ]
        );
        assert!(staging.join(GAME_EXE).is_file());
        // The release version sits next to the exe, listed and hashed like every other file (DIRECTION_LOG 39).
        assert_eq!(std::fs::read_to_string(staging.join(VERSION_FILE)).unwrap(), "0.1.5\n");
        let v = files.iter().find(|f| f.path == VERSION_FILE).unwrap();
        assert_eq!(crate::manifest::hash_file(&staging.join(VERSION_FILE)).unwrap(), (v.hash.clone(), v.size));
        assert!(!staging.join("assets/props").exists());
        assert_eq!(files[0].hash, blake3::hash(&noise(2, 4000)).to_hex().to_string());
    }

    #[test]
    fn refuses_lfs_pointers_and_non_asset_folders() {
        let dir = TempDir::new("stage-lfs");
        let assets = dir.path().join("assets");
        let exe = dir.path().join("game.exe");
        write(&exe, b"exe");
        assert!(stage_release(&exe, &assets, &dir.path().join("s1"), "0.1.0", &|_| {}).is_err());

        write(&assets.join("data/rules.ron"), b"(rules)");
        write(&assets.join("maps/a.glb"), b"version https://git-lfs.github.com/spec/v1\noid sha256:abc\nsize 123\n");
        let err = stage_release(&exe, &assets, &dir.path().join("s2"), "0.1.0", &|_| {}).unwrap_err().to_string();
        assert!(err.contains("git lfs pull"), "{err}");
    }
}
