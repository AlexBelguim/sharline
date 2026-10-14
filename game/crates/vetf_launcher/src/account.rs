//! The ACCOUNT page's work (`design/systems/ACCOUNTS.md`, DIRECTION_LOG 39): what the page shows, and changing the
//! display name, backups, moving the account to another PC with a pairing code, and deleting the player's data.
//! Plain functions over the three folders, so tests drive them with temp folders; the GUI runs the slow ones
//! (Argon2, the network) on worker threads.
//!
//! The launcher changes the game's account files only while no game holds `game.lock` in the config folder: a
//! running game keeps them in memory and would write over the change.

use crate::settings::Paths;
use anyhow::{Result, anyhow, bail};
use std::path::{Path, PathBuf};
use vetf_account::backup::{self, BackupError, Bundle, KdfParams};
use vetf_account::catalog::{self, Entry};
use vetf_account::wipe::{self, WipePlan, WipeReport};
use vetf_account::{AccountState, DeviceId, SignIn, files, keys, names};

/// The folders the account lives in.
#[derive(Clone, Debug)]
pub struct Places {
    pub game_config: PathBuf,
    pub launcher_data: PathBuf,
    pub install: PathBuf,
}

impl Places {
    pub fn of(paths: &Paths) -> Places {
        Places {
            game_config: paths.game_config_dir(),
            launcher_data: paths.data_dir.clone(),
            install: paths.game_dir(&crate::settings::Settings::load(&paths.settings_file())),
        }
    }
}

/// What is shared with other players and services, as the page lists it (ACCOUNTS.md section 7).
pub const SHARED: &[(&str, &str)] = &[
    (
        "Your player ID and display name",
        "Friends, players you send a friend request to, and the players in your matches.",
    ),
    ("What you are doing", "Friends only: menu, lobby or match, with the map and mode, and whether they can join."),
    ("Match results", "The players in that match keep the scoreboard (names, IDs, kills) in their own history."),
    (
        "Your player ID (never your name)",
        "The n0 discovery service, so friends can reach your game. Your sign-in record goes there too, under a key only your PCs know.",
    ),
    ("Your IP address", "Seen by the players and relays your game or launcher connects to, as with any online game."),
    ("Launcher name and download progress", "Other SHARD/LINE launchers, while they share the game with yours."),
];

/// What is not collected at all.
pub const NOT_COLLECTED: &[&str] = &[
    "No SHARD/LINE server or database: your account lives on your PCs.",
    "No email, phone number or password on any server.",
    "No analytics, tracking or telemetry.",
    "No crash reports sent anywhere (logs stay on this PC).",
    "No Windows user name, hardware IDs or contacts.",
    "No payment data.",
];

/// The account as the page shows it.
#[derive(Clone, Debug)]
pub struct View {
    /// The player ID (None: no account on this PC yet).
    pub account: Option<[u8; 32]>,
    pub name: String,
    pub state: AccountState,
    pub device: Option<DeviceId>,
    pub game_running: bool,
    pub game_files: Vec<Entry>,
    pub launcher_files: Vec<Entry>,
    /// The account key file is there but broken.
    pub problem: Option<String>,
}

impl View {
    pub fn load(p: &Places) -> View {
        let (account, problem) = match keys::read_account_key(&p.game_config) {
            Ok(k) => (k.map(|k| *k.public().as_bytes()), None),
            Err(e) => (None, Some(format!("{e:#}"))),
        };
        View {
            account,
            name: names::read(&p.game_config),
            state: AccountState::load(&p.game_config),
            device: keys::read_device(&p.game_config),
            game_running: files::game_running(&p.game_config),
            game_files: catalog::game_entries(&p.game_config),
            launcher_files: catalog::launcher_entries(&p.launcher_data, &p.install),
            problem,
        }
    }

    pub fn friend_code(&self) -> Option<String> {
        self.account.as_ref().map(vetf_account::friend_code)
    }

    pub fn short_id(&self) -> Option<String> {
        self.account.as_ref().map(vetf_account::short_id)
    }
}

fn game_closed(p: &Places) -> Result<()> {
    if files::game_running(&p.game_config) {
        bail!("Close the game first: it keeps your account in memory and would write over the change.");
    }
    Ok(())
}

/// A new display name (the game's rules). Friends see it the next time they see you online.
pub fn set_name(p: &Places, raw: &str) -> Result<String, String> {
    if files::game_running(&p.game_config) {
        return Err("The game is running: change your name there (COMMS > PROFILE), or close it first.".into());
    }
    names::write(&p.game_config, raw)
}

/// Where a backup goes by default: Documents (or the home folder).
pub fn default_backup_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from);
    match home {
        Some(h) if h.join("Documents").is_dir() => h.join("Documents"),
        Some(h) => h,
        None => PathBuf::from("."),
    }
}

/// Export the account to a backup file in `dir` (named after the short ID and the date). Returns its path.
pub fn export(p: &Places, dir: &Path, password: &str, params: KdfParams) -> Result<PathBuf> {
    backup::check_password(password).map_err(|e| anyhow!(e))?;
    let bundle = Bundle::collect(&p.game_config)?;
    let bytes = backup::seal(&bundle, password, params)?;
    let path = dir.join(backup::file_name(&bundle.account_id(), vetf_account::now_ms()));
    files::write_atomic(&path, &bytes)?;
    Ok(path)
}

/// Open a backup file (slow: Argon2).
pub fn read_backup(file: &Path, password: &str) -> Result<Bundle> {
    let bytes = std::fs::read(file).map_err(|e| anyhow!("Cannot read {}: {e}", file.display()))?;
    backup::open(&bytes, password).map_err(|e: BackupError| anyhow!(e))
}

/// The folders a path may be shown relative to, most specific first.
const PATH_VARS: &[&str] = &["LOCALAPPDATA", "APPDATA", "USERPROFILE", "HOME"];

fn var_bases() -> Vec<(&'static str, PathBuf)> {
    PATH_VARS
        .iter()
        .filter_map(|v| std::env::var_os(v).filter(|b| !b.is_empty()).map(|b| (*v, PathBuf::from(b))))
        .collect()
}

/// A path as the launcher shows it: the player's own folders as `%APPDATA%`, `%LOCALAPPDATA%` or `%USERPROFILE%`, so
/// the Windows user name never shows on screen (nor in a screenshot of the page someone shares).
pub fn display_path(p: &Path) -> String {
    display_path_with(p, &var_bases())
}

fn display_path_with(p: &Path, bases: &[(&str, PathBuf)]) -> String {
    for (var, base) in bases {
        if let Ok(rest) = p.strip_prefix(base) {
            return if rest.as_os_str().is_empty() {
                format!("%{var}%")
            } else {
                format!("%{var}%{}{}", std::path::MAIN_SEPARATOR, rest.display())
            };
        }
    }
    p.display().to_string()
}

/// A path as typed or pasted: quotes (Explorer's "Copy as path") dropped, a leading `%VAR%` of [`display_path`]
/// expanded.
pub fn clean_path(text: &str) -> PathBuf {
    clean_path_with(text, &var_bases())
}

fn clean_path_with(text: &str, bases: &[(&str, PathBuf)]) -> PathBuf {
    let t = text.trim().trim_matches('"');
    if let Some(rest) = t.strip_prefix('%')
        && let Some(end) = rest.find('%')
        && let Some((_, base)) = bases.iter().find(|(v, _)| v.eq_ignore_ascii_case(&rest[..end]))
    {
        let tail = rest[end + 1..].trim_start_matches(['\\', '/']);
        return if tail.is_empty() { base.clone() } else { base.join(tail) };
    }
    PathBuf::from(t)
}

/// Put `bundle`'s account on this PC (replacing the one here) and sign in here: this PC becomes the active one.
/// Returns the new sign-in record (for the beacon).
pub fn install(p: &Places, bundle: &Bundle) -> Result<SignIn> {
    game_closed(p)?;
    let device = keys::load_or_create_device(&p.game_config);
    bundle.install(&p.game_config, device, vetf_account::now_ms())
}

/// The account went to another PC with a pairing code: this PC is signed out.
pub fn moved_away(p: &Places, to: DeviceId) -> Result<()> {
    let mut state = AccountState::load(&p.game_config);
    state.moved_to(to, vetf_account::now_ms());
    state.save(&p.game_config)
}

/// Sign in on this PC now (SIGN IN HERE on the page). Returns the record for the beacon.
pub fn sign_in_here(p: &Places, newest_on_beacon: Option<&SignIn>) -> Result<SignIn> {
    game_closed(p)?;
    let key = keys::read_account_key(&p.game_config)?.ok_or_else(|| anyhow!("there is no account on this PC yet"))?;
    let device = keys::load_or_create_device(&p.game_config);
    let mut state = AccountState::load(&p.game_config);
    let rec = state.sign_in(&key, device, newest_on_beacon, vetf_account::now_ms());
    state.save(&p.game_config)?;
    Ok(rec)
}

/// Everything "Delete my data" removes (`game_files`: the installed game too).
pub fn delete_plan(p: &Places, game_files: bool) -> WipePlan {
    wipe::plan(&wipe::Places {
        game_config: p.game_config.clone(),
        launcher_data: Some(p.launcher_data.clone()),
        install: Some(p.install.clone()),
        game_files,
    })
}

/// Who gets a forget message: friends, requests and the players in the history.
pub fn forget_targets(p: &Places) -> Vec<[u8; 32]> {
    let me = keys::read_account_key(&p.game_config).ok().flatten().map(|k| *k.public().as_bytes()).unwrap_or([0; 32]);
    vetf_account::friends::forget_targets(&p.game_config, &me)
}

/// Delete everything in `plan` (the game must be closed).
pub fn delete(p: &Places, plan: &WipePlan) -> Result<WipeReport> {
    game_closed(p)?;
    Ok(wipe::wipe(plan))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    fn places(root: &Path, tag: &str) -> Places {
        Places {
            game_config: root.join(tag).join("shardline"),
            launcher_data: root.join(tag).join("launcher"),
            install: root.join(tag).join("install"),
        }
    }

    fn with_account(p: &Places, n: u8) -> iroh::SecretKey {
        let key = iroh::SecretKey::from_bytes(&[n; 32]);
        keys::write_account_key(&p.game_config, &key).unwrap();
        names::write(&p.game_config, "wren").unwrap();
        key
    }

    /// Paths on the page never show the Windows user name, and typed `%VAR%` paths work.
    #[test]
    fn paths_hide_the_user_folder() {
        let bases = [
            ("LOCALAPPDATA", PathBuf::from("/home/wren/AppData/Local")),
            ("APPDATA", PathBuf::from("/home/wren/AppData/Roaming")),
            ("USERPROFILE", PathBuf::from("/home/wren")),
        ];
        let shown = display_path_with(Path::new("/home/wren/AppData/Roaming/shardline"), &bases);
        assert!(shown.starts_with("%APPDATA%") && shown.ends_with("shardline") && !shown.contains("wren"), "{shown}");
        assert_eq!(display_path_with(Path::new("/home/wren"), &bases), "%USERPROFILE%");
        assert_eq!(display_path_with(Path::new("/srv/game"), &bases), Path::new("/srv/game").display().to_string());
        assert_eq!(clean_path_with("%USERPROFILE%/Documents", &bases), PathBuf::from("/home/wren").join("Documents"));
        assert_eq!(clean_path_with("\"%appdata%\"", &bases), PathBuf::from("/home/wren/AppData/Roaming"));
        assert_eq!(clean_path_with(" \"D:/b.slbackup\" ", &bases), PathBuf::from("D:/b.slbackup"));
    }

    #[test]
    fn a_pc_without_an_account_is_unknown_never_the_os_user() {
        let root = TempDir::new("acct_none");
        let v = View::load(&places(root.path(), "a"));
        assert_eq!(v.account, None);
        assert_eq!(v.name, "UNKNOWN");
        assert!(v.game_files.iter().any(|e| e.name == "identity.ron" && e.size.is_none()), "listed before it exists");
        assert!(!v.game_running);
    }

    /// The name changes here only while the game is closed (a running game would write over it).
    #[test]
    fn the_name_changes_while_the_game_is_closed() {
        let root = TempDir::new("acct_name");
        let p = places(root.path(), "a");
        with_account(&p, 1);
        let lock = files::lock_game(&p.game_config).unwrap();
        assert!(View::load(&p).game_running);
        assert!(set_name(&p, "lark").unwrap_err().contains("running"));
        drop(lock);
        assert_eq!(set_name(&p, " lark  2 "), Ok("LARK 2".into()));
        assert_eq!(View::load(&p).name, "LARK 2");
        assert!(set_name(&p, "x!").is_err());
    }

    /// Export on one PC, import on another through the page's own functions: the same ID, signed in there; the
    /// old PC's SEND marks it moved; nothing installs while the new PC's game runs.
    #[test]
    fn export_then_import_moves_the_account_and_signs_in_there() {
        let root = TempDir::new("acct_move");
        let (old, new) = (places(root.path(), "old"), places(root.path(), "new"));
        let key = with_account(&old, 2);
        let out = root.path().join("backups");
        std::fs::create_dir_all(&out).unwrap();
        assert!(export(&old, &out, "short", KdfParams::FAST).is_err(), "8 characters at least");
        let file = export(&old, &out, "correct horse", KdfParams::FAST).unwrap();
        assert!(file.file_name().unwrap().to_string_lossy().ends_with(".slbackup"));
        assert!(read_backup(&file, "wrong horse").unwrap_err().to_string().contains("Wrong password"));
        let bundle = read_backup(&clean_path(&format!("\"{}\"", file.display())), "correct horse").unwrap();

        let lock = files::lock_game(&new.game_config).unwrap();
        assert!(install(&new, &bundle).is_err(), "not while the game runs");
        drop(lock);
        let rec = install(&new, &bundle).unwrap();
        let v = View::load(&new);
        assert_eq!(v.account, Some(*key.public().as_bytes()));
        assert_eq!(v.name, "WREN");
        assert!(v.state.active_here() && v.state.mine == Some(rec));
        assert_eq!(v.device, Some(rec.device));

        moved_away(&old, rec.device).unwrap();
        assert!(View::load(&old).state.signed_out.is_some());
        // SIGN IN HERE on the old PC: above the new PC's record.
        let back = sign_in_here(&old, Some(&rec)).unwrap();
        assert!(back.newer_than(&rec));
        assert!(View::load(&old).state.active_here());
    }

    #[test]
    fn delete_lists_everything_and_refuses_while_the_game_runs() {
        let root = TempDir::new("acct_delete");
        let p = places(root.path(), "a");
        with_account(&p, 3);
        std::fs::create_dir_all(&p.launcher_data).unwrap();
        std::fs::write(p.launcher_data.join("settings.json"), "{}").unwrap();
        std::fs::write(p.launcher_data.join("release_key"), "keep").unwrap();
        let plan = delete_plan(&p, false);
        assert!(plan.files.iter().any(|f| f.ends_with("identity.ron")));
        assert!(plan.files.iter().any(|f| f.ends_with("settings.json")));
        assert!(!plan.files.iter().any(|f| f.ends_with("release_key")));
        let lock = files::lock_game(&p.game_config).unwrap();
        assert!(delete(&p, &plan).is_err());
        drop(lock);
        // The lock file appeared after the plan was made: the folder goes anyway.
        let plan = delete_plan(&p, true);
        let r = delete(&p, &plan).unwrap();
        assert!(r.failed.is_empty(), "{:?}", r.failed);
        assert!(wipe::left_over(&plan).is_empty());
        assert!(!p.game_config.exists());
        assert!(p.launcher_data.join("release_key").is_file());
        assert_eq!(View::load(&p).account, None);
    }
}
