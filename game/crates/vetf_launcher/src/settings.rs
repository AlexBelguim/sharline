//! Where the launcher keeps things, its settings, and its keys.
//!
//! - Data (`%APPDATA%\SHARDLINE\launcher`): `settings.json`, `identity_key` (this launcher's iroh identity),
//!   `peers.json` (launchers met before), `launcher.log`, and on the publisher's PC only, `release_key`.
//! - Install (`%LOCALAPPDATA%\SHARDLINE`): the installed launcher, and the game unless the player chose another
//!   folder ([`Settings::game_dir`], [`crate::gamedir`]); see [`crate::install`].
//!
//! - Game config (`%APPDATA%\shardline`, `vetf_account::files::config_dir`): the player's account, friends and
//!   settings, which the ACCOUNT page shows and manages.
//!
//! `--profile <name>` gives a second set of all three folders (the game is started with `VETF_CONFIG_DIR`), so a
//! "friend" launcher, or a second PC for moving an account, can be tried on the same PC.

use anyhow::{Context, Result, bail};
use iroh::SecretKey;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Paths {
    pub data_dir: PathBuf,
    pub install_dir: PathBuf,
    /// The game's config folder when it is not the standard one (a `--profile`, tests): passed to the game as
    /// `VETF_CONFIG_DIR`.
    pub game_config: Option<PathBuf>,
    /// The `--profile` name (None: the normal launcher); INSTALL names its shortcut after it.
    pub profile: Option<String>,
}

impl Paths {
    /// Where the game is kept: the folder the player chose, else the install folder.
    pub fn game_dir(&self, s: &Settings) -> PathBuf {
        s.game_dir.clone().unwrap_or_else(|| self.install_dir.clone())
    }
}

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

impl Paths {
    pub fn standard(profile: Option<&str>) -> Self {
        let suffix = profile.map(|p| format!("-{p}")).unwrap_or_default();
        let home = || env_dir("HOME").unwrap_or_else(|| PathBuf::from("."));
        let (config, local) = if cfg!(windows) {
            let roaming = env_dir("APPDATA").unwrap_or_else(home);
            let local = env_dir("LOCALAPPDATA").unwrap_or_else(|| roaming.clone());
            (roaming.join("SHARDLINE"), local.join(format!("SHARDLINE{suffix}")))
        } else {
            let config = env_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config"));
            let data = env_dir("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local").join("share"));
            (config.join("SHARDLINE"), data.join(format!("SHARDLINE{suffix}")))
        };
        Self {
            data_dir: config.join(format!("launcher{suffix}")),
            install_dir: local,
            game_config: profile.map(|p| vetf_account::files::config_dir_for(Some(p))),
            profile: profile.map(str::to_string),
        }
    }

    /// The game's config folder (account, friends, history, settings).
    pub fn game_config_dir(&self) -> PathBuf {
        self.game_config.clone().unwrap_or_else(vetf_account::files::config_dir)
    }

    pub fn release_key_file(&self) -> PathBuf {
        self.data_dir.join("release_key")
    }
    pub fn identity_file(&self) -> PathBuf {
        self.data_dir.join("identity_key")
    }
    pub fn settings_file(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }
    pub fn peers_file(&self) -> PathBuf {
        self.data_dir.join("peers.json")
    }
    pub fn log_file(&self) -> PathBuf {
        self.data_dir.join("launcher.log")
    }
    pub fn lock_file(&self) -> PathBuf {
        self.data_dir.join("launcher.lock")
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    /// Download and install a new release as soon as one is found.
    pub auto_update: bool,
    /// Serve the release to other launchers while this one is open.
    pub keep_sharing: bool,
    /// The name other launchers see.
    pub name: String,
    /// Publisher: the repository to build releases from.
    pub repo_path: Option<PathBuf>,
    /// Set by a rollback: no automatic updates until the player presses UPDATE.
    pub pinned: bool,
    /// Offer INSTALL when the launcher runs from somewhere else (a download); off after "Run without installing".
    pub install_offer: bool,
    /// Where the game is kept, when the player chose a folder (INSTALL's dialog, PLAY, This PC > MOVE). None: the
    /// install folder.
    pub game_dir: Option<PathBuf>,
    /// The player has seen where the game goes. The first download waits for it (DIRECTION_LOG 44); an installed
    /// game updates anyway.
    pub game_dir_confirmed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_update: true,
            keep_sharing: true,
            name: default_player_name(),
            repo_path: None,
            pinned: false,
            install_offer: true,
            game_dir: None,
            game_dir_confirmed: false,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }
}

/// Write a file through a temp file and a rename, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// The player's display name (the game's `profile.ron`), else `UNKNOWN`: never the operating system's user name.
pub fn default_player_name() -> String {
    vetf_account::names::read(&vetf_account::files::config_dir())
}

/// The repository this launcher was built from (the default for the publisher's repo path).
pub fn built_from_repo() -> PathBuf {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    crate_dir.ancestors().nth(3).map(Path::to_path_buf).unwrap_or_else(|| crate_dir.to_path_buf())
}

fn read_key(path: &Path) -> Result<SecretKey> {
    let text = std::fs::read_to_string(path)?;
    text.trim().parse::<SecretKey>().with_context(|| format!("{} is not a valid key file", path.display()))
}

fn write_key(path: &Path, key: &SecretKey) -> Result<()> {
    write_atomic(path, data_encoding::HEXLOWER.encode(&key.to_bytes()).as_bytes())
}

/// This launcher's network identity, created on first start.
pub fn load_or_create_identity(path: &Path) -> Result<SecretKey> {
    if path.is_file() {
        return read_key(path);
    }
    let key = SecretKey::generate();
    write_key(path, &key)?;
    Ok(key)
}

/// The release signing key, if this PC is the publisher's.
pub fn load_release_key(path: &Path) -> Result<Option<SecretKey>> {
    if !path.exists() {
        return Ok(None);
    }
    read_key(path).map(Some)
}

/// Create the release signing key. Never overwrites one: launchers in the wild trust only the old one.
pub fn create_release_key(path: &Path) -> Result<SecretKey> {
    if path.exists() {
        bail!("a release key already exists at {}", path.display());
    }
    let key = SecretKey::generate();
    write_key(path, &key)?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn keys_persist_and_release_key_is_never_overwritten() {
        let dir = TempDir::new("keys");
        let id = dir.path().join("identity_key");
        let a = load_or_create_identity(&id).unwrap();
        let b = load_or_create_identity(&id).unwrap();
        assert_eq!(a.public(), b.public());

        let rk = dir.path().join("release_key");
        assert!(load_release_key(&rk).unwrap().is_none());
        let key = create_release_key(&rk).unwrap();
        assert_eq!(load_release_key(&rk).unwrap().unwrap().public(), key.public());
        assert!(create_release_key(&rk).is_err());
        assert_eq!(load_release_key(&rk).unwrap().unwrap().public(), key.public());
    }

    #[test]
    fn settings_round_trip_and_defaults() {
        let dir = TempDir::new("settings");
        let path = dir.path().join("settings.json");
        let mut s = Settings::load(&path);
        assert!(s.auto_update && s.keep_sharing && !s.pinned);
        s.keep_sharing = false;
        s.name = "Tester".into();
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::write(&path, r#"{"auto_update": false}"#).unwrap();
        let partial = Settings::load(&path);
        assert!(!partial.auto_update && partial.keep_sharing);
    }

    #[test]
    fn profiles_get_their_own_folders() {
        let a = Paths::standard(None);
        let b = Paths::standard(Some("friend1"));
        assert_ne!(a.data_dir, b.data_dir);
        assert_ne!(a.install_dir, b.install_dir);
        assert_eq!(a.game_config, None, "the game finds its own folder");
        assert!(b.game_config.is_some() && b.game_config_dir() != a.game_config_dir(), "a profile is another PC");
        assert!(a.release_key_file().ends_with("release_key"));
    }
}
