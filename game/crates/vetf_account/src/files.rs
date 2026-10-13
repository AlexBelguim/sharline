//! The game's config folder and the account's files in it, and the lock the running game holds there (the
//! launcher changes account files only while no game holds it).

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};

/// The account key (secret): the player ID is its public half.
pub const IDENTITY: &str = "identity.ron";
/// This PC's device id (never copied to another PC).
pub const DEVICE: &str = "device.ron";
/// Sign-in state: this PC's record, the newest seen, signed out or not.
pub const ACCOUNT: &str = "account.ron";
pub const PROFILE: &str = "profile.ron";
pub const FRIENDS: &str = "friends.ron";
pub const HISTORY: &str = "history.ron";
pub const SETTINGS: &str = "settings.ron";
pub const LOADOUTS: &str = "loadouts.ron";
pub const RECENT: &str = "recent.ron";
pub const HOTBAR: &str = "builder_hotbar.ron";
/// Held by the running game.
pub const GAME_LOCK: &str = "game.lock";

/// The files that move with the account (backup and transfer), besides the key itself.
pub const MOVED: &[&str] = &[PROFILE, FRIENDS, HISTORY, SETTINGS, LOADOUTS, RECENT, HOTBAR];

/// The game's config folder (the same rule as `val_etf::user_config::config_dir`): `VETF_CONFIG_DIR`, else
/// `%APPDATA%\shardline` on Windows, `~/Library/Application Support/shardline` on macOS and
/// `$XDG_CONFIG_HOME/shardline` (or `~/.config/shardline`) elsewhere.
pub fn config_dir() -> PathBuf {
    config_dir_for(None)
}

/// The config folder of a launcher `--profile` (`shardline-<profile>`), so a second "PC" can be tried on one
/// machine; `None` is the normal folder. `VETF_CONFIG_DIR` always wins.
pub fn config_dir_for(profile: Option<&str>) -> PathBuf {
    if let Some(dir) = std::env::var_os("VETF_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let home = || std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library").join("Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
    };
    match profile {
        Some(p) => base.join(format!("shardline-{p}")),
        None => base.join("shardline"),
    }
}

/// Write a file through a temporary file and a rename, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// `name` in `dir` as RON (None if missing or broken).
pub fn read_ron<T: DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    let text = std::fs::read_to_string(dir.join(name)).ok()?;
    ron::from_str(&text).ok()
}

/// Save `value` as `name` in `dir`, pretty RON like the game writes its files.
pub fn write_ron<T: Serialize>(dir: &Path, name: &str, value: &T) -> Result<()> {
    let text = ron::ser::to_string_pretty(value, ron::ser::PrettyConfig::default())?;
    write_atomic(&dir.join(name), text.as_bytes())
}

/// The running game's hold on its config folder (released when dropped, or when the game exits or crashes).
pub struct GameLock {
    _file: std::fs::File,
}

/// Take the game lock in `dir`. None if another running game holds it (or the folder can't be written); the
/// game still runs then (two copies on one PC are the same device).
pub fn lock_game(dir: &Path) -> Option<GameLock> {
    std::fs::create_dir_all(dir).ok()?;
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(GAME_LOCK)).ok()?;
    file.try_lock().ok()?;
    Some(GameLock { _file: file })
}

/// Is a game running with this config folder (holding its lock)?
pub fn game_running(dir: &Path) -> bool {
    let path = dir.join(GAME_LOCK);
    let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) else { return false };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(std::fs::TryLockError::WouldBlock) => true,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn the_game_lock_tells_the_launcher_the_game_runs() {
        let dir = TempDir::new("lock");
        assert!(!game_running(dir.path()), "no game");
        let lock = lock_game(dir.path()).expect("free");
        assert!(game_running(dir.path()));
        assert!(lock_game(dir.path()).is_none(), "a second game does not get it");
        drop(lock);
        assert!(!game_running(dir.path()), "released when the game exits");
    }

    #[test]
    fn profiles_get_their_own_config_folder() {
        if std::env::var_os("VETF_CONFIG_DIR").is_some() {
            return;
        }
        assert_ne!(config_dir_for(Some("friend1")), config_dir());
        assert!(config_dir().ends_with("shardline"));
        assert!(config_dir_for(Some("friend1")).ends_with("shardline-friend1"));
    }

    #[test]
    fn ron_files_round_trip_atomically() {
        let dir = TempDir::new("ron");
        write_ron(dir.path(), "x.ron", &vec![1u32, 2]).unwrap();
        assert_eq!(read_ron::<Vec<u32>>(dir.path(), "x.ron"), Some(vec![1, 2]));
        assert!(!dir.path().join("x.ron.tmp").exists());
        assert_eq!(read_ron::<Vec<u32>>(dir.path(), "missing.ron"), None);
    }
}
