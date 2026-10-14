//! Where the game is kept (DIRECTION_LOG 44, the user: "can you make the launcher so they can choose where they
//! downlaod the game"). By default it is the install folder (`%LOCALAPPDATA%\SHARDLINE`). The player can pick
//! another folder in INSTALL's dialog or on PLAY before the first download, and can move an installed game later
//! (PLAY > This PC > MOVE). The launcher itself stays in `%LOCALAPPDATA%\SHARDLINE\launcher` either way.
//!
//! Only the game's own entries move ([`ENTRIES`]); the install folder's `launcher` and `publisher` folders stay. A
//! move on the same drive renames them; across drives it copies everything first, the core switches to the new
//! folder, and only then are the old files deleted ([`remove_sources`]), so a failed copy leaves the game where
//! it was.

use anyhow::{Context, Result, bail};
use std::path::{Component, Path, PathBuf};

/// The game's entries in its folder (see [`crate::install`]).
pub const ENTRIES: &[&str] = &["versions", "blobs", "downloads", "current.json", "game.log"];

/// The launcher's own entries in the install folder (they stay when the game moves).
pub const LAUNCHER_ENTRIES: &[&str] = &["launcher", "publisher"];

/// The folder name added to a picked folder ("D:\Games" becomes "D:\Games\SHARDLINE").
pub const FOLDER_NAME: &str = "SHARDLINE";

/// What a folder holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// Missing or empty: the game can go there.
    Empty,
    /// A SHARD/LINE game folder already (it has `current.json` or `versions`): the launcher can use it as it is.
    Game,
    /// Something else.
    Other,
}

/// What a picked folder holds.
pub fn inspect(dir: &Path) -> Found {
    if dir.join("current.json").is_file() || dir.join("versions").is_dir() {
        return Found::Game;
    }
    // The install folder's own launcher folders don't count: the game can always move back there.
    let other = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| !LAUNCHER_ENTRIES.contains(&e.file_name().to_string_lossy().as_ref()));
    if other { Found::Other } else { Found::Empty }
}

/// The game folder for a folder the player picked: the picked folder itself when it is (or is named like) a
/// SHARD/LINE folder, else a `SHARDLINE` folder inside it, so picking `D:\Games` never spreads files over it.
pub fn folder_for(picked: &Path) -> PathBuf {
    let named =
        picked.file_name().map(|n| n.to_string_lossy().to_ascii_uppercase().starts_with(FOLDER_NAME)).unwrap_or(false);
    if named || inspect(picked) == Found::Game { picked.to_path_buf() } else { picked.join(FOLDER_NAME) }
}

/// The path's parts, `.` and `..` resolved, compared without case on Windows.
fn parts(p: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => {
                let s = other.as_os_str().to_string_lossy().trim_end_matches(['\\', '/']).to_string();
                out.push(if cfg!(windows) { s.to_lowercase() } else { s });
            }
        }
    }
    out
}

/// `a` is `b` or inside it.
fn within(a: &Path, b: &Path) -> bool {
    let (a, b) = (parts(a), parts(b));
    a.len() >= b.len() && a[..b.len()] == b[..]
}

pub fn same_folder(a: &Path, b: &Path) -> bool {
    parts(a) == parts(b)
}

/// Why the game can't move from `from` to `to` (None: it can). `to` is the game folder ([`folder_for`]).
pub fn refuse(from: &Path, to: &Path) -> Option<String> {
    if !to.is_absolute() {
        return Some("Pick a whole folder path (with its drive).".into());
    }
    if same_folder(from, to) {
        return None;
    }
    if within(to, from) {
        return Some("That folder is inside the game's folder now; pick one somewhere else.".into());
    }
    if within(from, to) {
        return Some("That folder holds the game's folder now; pick another one.".into());
    }
    if inspect(to) == Found::Other {
        return Some(format!("{} has other files in it; pick an empty folder.", to.display()));
    }
    None
}

fn size_of(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => {
            std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| size_of(&e.path())).sum::<u64>()
        }
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// The game's size in its folder (what a move copies).
pub fn game_size(root: &Path) -> u64 {
    ENTRIES.iter().map(|e| size_of(&root.join(e))).sum()
}

/// Free space on the drive `dir` is (or would be) on: its nearest existing folder's drive. None where unknown.
pub fn free_space(dir: &Path) -> Option<u64> {
    let existing = dir.ancestors().find(|a| a.is_dir())?;
    free_on(existing)
}

#[cfg(windows)]
fn free_on(dir: &Path) -> Option<u64> {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::HSTRING;
    let mut free = 0u64;
    // SAFETY: a plain call with an owned string and a u64 the call writes to.
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir.as_os_str()), Some(&mut free), None, None).ok()? };
    Some(free)
}

#[cfg(not(windows))]
fn free_on(_: &Path) -> Option<u64> {
    None
}

/// A finished move: the old files still to delete (after the core switched to the new folder).
#[derive(Debug, Default)]
pub struct Moved {
    /// The game was renamed (same drive): nothing is left behind.
    pub renamed: bool,
    pub sources: Vec<PathBuf>,
    pub bytes: u64,
}

fn copy_tree(from: &Path, to: &Path, done: &mut u64, total: u64, progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
    let meta = std::fs::symlink_metadata(from)?;
    if meta.is_dir() {
        std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            copy_tree(&e.path(), &to.join(e.file_name()), done, total, progress)?;
        }
    } else {
        let n = std::fs::copy(from, to).with_context(|| format!("copying {}", from.display()))?;
        *done += n;
        progress(*done, total);
    }
    Ok(())
}

/// Move the game's entries from `from` to `to` (see the module doc). `progress(done, total)` gets the bytes
/// copied (a rename reports everything at once). On an error nothing has moved: renames are put back and partial
/// copies removed.
pub fn move_game(from: &Path, to: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<Moved> {
    if let Some(why) = refuse(from, to) {
        bail!(why);
    }
    if inspect(to) == Found::Game {
        bail!("{} already holds a SHARD/LINE game", to.display());
    }
    let entries: Vec<&str> = ENTRIES.iter().copied().filter(|e| from.join(e).exists()).collect();
    let total = entries.iter().map(|e| size_of(&from.join(e))).sum::<u64>();
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    if let Some(free) = free_space(to)
        && free < total + total / 50
        && !same_drive(from, to)
    {
        bail!(
            "{} has {} free; the game needs {}",
            to.display(),
            crate::rates::format_bytes(free),
            crate::rates::format_bytes(total)
        );
    }
    // Same drive: a rename per entry, put back if one fails (a file in use, say), then try copying instead.
    let mut renamed: Vec<&str> = Vec::new();
    for e in &entries {
        if std::fs::rename(from.join(e), to.join(e)).is_err() {
            break;
        }
        renamed.push(e);
    }
    if renamed.len() == entries.len() {
        progress(total, total);
        return Ok(Moved { renamed: true, sources: Vec::new(), bytes: total });
    }
    for e in renamed.iter().rev() {
        std::fs::rename(to.join(e), from.join(e)).with_context(|| format!("putting {e} back"))?;
    }
    let mut done = 0;
    for (i, e) in entries.iter().enumerate() {
        if let Err(err) = copy_tree(&from.join(e), &to.join(e), &mut done, total, progress) {
            for made in &entries[..=i] {
                let p = to.join(made);
                let _ = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
            }
            let _ = std::fs::remove_dir(to);
            return Err(err);
        }
    }
    Ok(Moved { renamed: false, sources: entries.iter().map(|e| from.join(e)).collect(), bytes: total })
}

/// Whether two folders are on the same drive (Windows: the same drive letter or share; elsewhere unknown, so no).
pub fn same_drive(a: &Path, b: &Path) -> bool {
    match (a.components().next(), b.components().next()) {
        (Some(Component::Prefix(x)), Some(Component::Prefix(y))) => {
            x.as_os_str().to_string_lossy().eq_ignore_ascii_case(&y.as_os_str().to_string_lossy())
        }
        _ => false,
    }
}

/// Delete the old copy after a move across drives, and the old folder when it is empty then. Returns what could
/// not be deleted (a file in use stays; OPEN shows it).
pub fn remove_sources(moved: &Moved, from: &Path) -> Vec<String> {
    let mut left = Vec::new();
    for p in &moved.sources {
        let r = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
        if let Err(e) = r
            && p.exists()
        {
            left.push(format!("could not delete {}: {e}", p.display()));
        }
    }
    // Only an empty folder goes (the install folder keeps the launcher's own folders).
    let _ = std::fs::remove_dir(from);
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};

    fn game(root: &Path) {
        write(&root.join("versions/0.1.6/game.exe"), b"exe bytes");
        write(&root.join("versions/0.1.6/.shardline/manifest.json"), b"{}");
        write(&root.join("blobs/abc.exe"), b"launcher");
        write(&root.join("current.json"), br#"{"current":"0.1.6"}"#);
        write(&root.join("game.log"), b"log");
        write(&root.join("launcher/SHARDLINE Launcher.exe"), b"the installed launcher");
    }

    #[test]
    fn a_picked_folder_gets_a_shardline_folder_unless_it_is_one() {
        let dir = TempDir::new("pick");
        let games = dir.path().join("Games");
        std::fs::create_dir_all(&games).unwrap();
        assert_eq!(folder_for(&games), games.join("SHARDLINE"));
        assert_eq!(folder_for(&games.join("shardline")), games.join("shardline"));
        let old = dir.path().join("old copy");
        game(&old);
        assert_eq!(folder_for(&old), old, "a folder with a game in it is used as it is");
        assert_eq!(inspect(&old), Found::Game);
        assert_eq!(inspect(&dir.path().join("nothing here")), Found::Empty);
    }

    #[test]
    fn refuses_nested_and_full_folders() {
        let dir = TempDir::new("refuse");
        let from = dir.path().join("Local/SHARDLINE");
        game(&from);
        assert!(refuse(&from, &from.join("versions/SHARDLINE")).is_some(), "inside the game folder");
        assert!(refuse(&from, &dir.path().join("Local")).is_some(), "holds the game folder");
        let busy = dir.path().join("Docs/SHARDLINE");
        write(&busy.join("thesis.docx"), b"x");
        assert!(refuse(&from, &busy).is_some(), "other files");
        assert!(refuse(&from, &dir.path().join("D/SHARDLINE")).is_none());
        assert!(refuse(&from, &from).is_none(), "the same folder is no move at all");
        assert!(refuse(&from, Path::new("Games")).is_some(), "a relative path");
    }

    #[test]
    fn moving_takes_the_game_and_leaves_the_launcher() {
        let dir = TempDir::new("move");
        let from = dir.path().join("Local/SHARDLINE");
        let to = dir.path().join("Games/SHARDLINE");
        game(&from);
        let size = game_size(&from);
        let mut seen = 0;
        let moved = move_game(&from, &to, &mut |d, _| seen = d).unwrap();
        assert_eq!((moved.bytes, seen), (size, size));
        let left = remove_sources(&moved, &from);
        assert!(left.is_empty(), "{left:?}");
        for e in ["versions/0.1.6/game.exe", "blobs/abc.exe", "current.json", "game.log"] {
            assert!(to.join(e).is_file(), "{e} moved");
            assert!(!from.join(e).exists(), "{e} gone from the old folder");
        }
        assert!(from.join("launcher/SHARDLINE Launcher.exe").is_file(), "the launcher stays");
        assert!(!to.join("launcher").exists());
        assert_eq!(inspect(&to), Found::Game);
        assert!(move_game(&to, &dir.path().join("Local/SHARDLINE"), &mut |_, _| {}).is_ok(), "and back");
    }

    #[test]
    fn a_folder_that_already_has_a_game_is_not_moved_into() {
        let dir = TempDir::new("into");
        let (from, to) = (dir.path().join("a/SHARDLINE"), dir.path().join("b/SHARDLINE"));
        game(&from);
        game(&to);
        assert!(move_game(&from, &to, &mut |_, _| {}).is_err());
        assert!(from.join("current.json").is_file(), "nothing moved");
    }

    #[test]
    fn same_folder_compares_parts() {
        assert!(same_folder(Path::new("/a/b/../c"), Path::new("/a/c/")));
        assert!(!same_folder(Path::new("/a/c"), Path::new("/a/cd")));
        assert!(within(Path::new("/a/c/d"), Path::new("/a/c")));
        assert!(!within(Path::new("/a/cd"), Path::new("/a/c")));
    }
}
