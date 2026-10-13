//! What is stored on this PC, file by file, for the account page (ACCOUNTS.md section 3): each file's place, what
//! it holds, its size, and a plain summary ("4 friends, 1 request, 0 blocked").

use crate::files;
use crate::signin::{AccountState, SignedOut};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Which folder a file is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    Game,
    Launcher,
    Install,
}

impl Folder {
    pub fn title(&self) -> &'static str {
        match self {
            Folder::Game => "Game settings and account",
            Folder::Launcher => "Launcher",
            Folder::Install => "Installed game",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub folder: Folder,
    pub name: String,
    pub path: PathBuf,
    /// None: not there (yet).
    pub size: Option<u64>,
    pub what: &'static str,
    pub summary: Option<String>,
    /// Can be shown as text on the page (never the account key).
    pub viewable: bool,
}

const GAME_FILES: &[(&str, &str)] = &[
    (
        files::IDENTITY,
        "Your account key. Its public half is your player ID; the secret never leaves this PC except in your own backup or transfer.",
    ),
    (files::DEVICE, "This PC's device id (never copied to another PC)."),
    (files::ACCOUNT, "Sign-in state: which PC is active, and when."),
    (files::PROFILE, "Your display name."),
    (files::FRIENDS, "Friends, friend requests and blocked players: their IDs and names."),
    (files::HISTORY, "Your last matches: mode, map, time, result, and the players' names and IDs."),
    (files::SETTINGS, "Video, audio, controls and gameplay settings."),
    (files::LOADOUTS, "Loadout presets."),
    (files::RECENT, "Games you joined (codes or addresses)."),
    (files::HOTBAR, "The map builder's hotbar."),
    (files::GAME_LOCK, "Empty; held while the game runs."),
];

const LAUNCHER_FILES: &[(&str, &str)] = &[
    ("settings.json", "Launcher settings, and the name other launchers see."),
    ("identity_key", "The launcher's own network key for sharing game files (not your account)."),
    ("peers.json", "Launchers met before: their ids, names and addresses."),
    ("launcher.log", "The launcher's log."),
    ("release_key", "Publisher only: the key that signs releases."),
];

fn size(p: &Path) -> Option<u64> {
    std::fs::metadata(p).ok().filter(|m| m.is_file()).map(|m| m.len())
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Named {
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Book {
    friends: Vec<Named>,
    incoming: Vec<Named>,
    outgoing: Vec<Named>,
    blocked: Vec<Named>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Line {
    key: Option<String>,
    bot: bool,
}

#[derive(Deserialize)]
struct Record {
    #[serde(default)]
    players: Vec<Line>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct History {
    records: Vec<Record>,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn summary(dir: &Path, name: &str) -> Option<String> {
    match name {
        files::IDENTITY => {
            let key = crate::keys::read_account_key(dir).ok()??;
            Some(format!("Player ID {}", crate::short_id(key.public().as_bytes())))
        }
        files::DEVICE => crate::keys::read_device(dir).map(|d| d.label()),
        files::ACCOUNT => {
            let s = AccountState::load(dir);
            Some(match (&s.mine, &s.signed_out) {
                (None, _) => "Not signed in on this PC yet".into(),
                (Some(_), None) => "Active on this PC".into(),
                (Some(_), Some(SignedOut::OtherDevice { device, .. })) => {
                    format!("Signed in on another PC ({})", device.label())
                }
                (Some(_), Some(SignedOut::Moved { device, .. })) => format!("Moved to {}", device.label()),
            })
        }
        files::PROFILE => files::read_ron::<Named>(dir, name).map(|p| format!("Name {}", p.name)),
        files::FRIENDS => files::read_ron::<Book>(dir, name).map(|b| {
            format!(
                "{}, {} in, {} sent, {} blocked",
                plural(b.friends.len(), "friend", "friends"),
                plural(b.incoming.len(), "request", "requests"),
                b.outgoing.len(),
                b.blocked.len()
            )
        }),
        files::HISTORY => files::read_ron::<History>(dir, name).map(|h| {
            let players: std::collections::HashSet<&str> =
                h.records.iter().flat_map(|r| &r.players).filter(|l| !l.bot).filter_map(|l| l.key.as_deref()).collect();
            format!(
                "{}, {}",
                plural(h.records.len(), "match", "matches"),
                plural(players.len(), "other player", "other players")
            )
        }),
        _ => None,
    }
}

/// The game's config folder, file by file (known files first, then any others found there).
pub fn game_entries(dir: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = GAME_FILES
        .iter()
        .map(|(name, what)| {
            let path = dir.join(name);
            let size = size(&path);
            Entry {
                folder: Folder::Game,
                name: name.to_string(),
                summary: size.and_then(|_| summary(dir, name)),
                viewable: *name != files::IDENTITY && *name != files::GAME_LOCK,
                path,
                size,
                what,
            }
        })
        .collect();
    let mut others: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            e.path().is_file() && !GAME_FILES.iter().any(|(k, _)| *k == n)
        })
        .collect();
    others.sort_by_key(|e| e.file_name());
    for e in others {
        let name = e.file_name().to_string_lossy().into_owned();
        out.push(Entry {
            folder: Folder::Game,
            size: size(&e.path()),
            viewable: name.ends_with(".ron") || name.ends_with(".txt") || name.ends_with(".json"),
            name,
            path: e.path(),
            what: "Another file the game keeps.",
            summary: None,
        });
    }
    out
}

/// The launcher's data folder and the install folder's personal bits.
pub fn launcher_entries(data_dir: &Path, install_dir: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = LAUNCHER_FILES
        .iter()
        .map(|(name, what)| {
            let path = data_dir.join(name);
            Entry {
                folder: Folder::Launcher,
                name: name.to_string(),
                size: size(&path),
                summary: None,
                viewable: matches!(*name, "settings.json" | "peers.json" | "launcher.log"),
                path,
                what,
            }
        })
        .filter(|e| e.name != "release_key" || e.size.is_some())
        .collect();
    let log = install_dir.join("game.log");
    out.push(Entry {
        folder: Folder::Install,
        name: "game.log".into(),
        size: size(&log),
        path: log,
        what: "The last game run's console output (it can name players).",
        summary: None,
        viewable: true,
    });
    out
}

/// A file's text for VIEW (at most `max` bytes; never the account key).
pub fn view(entry: &Entry, max: usize) -> Option<String> {
    if !entry.viewable {
        return None;
    }
    let bytes = std::fs::read(&entry.path).ok()?;
    let cut = bytes.len() > max;
    let mut text = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(max)..]).into_owned();
    if cut {
        text.insert_str(0, "… (only the end is shown)\n");
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn the_page_lists_every_file_with_a_summary_and_never_shows_the_key() {
        let dir = TempDir::new("catalog");
        let key = iroh::SecretKey::from_bytes(&[4; 32]);
        crate::keys::write_account_key(dir.path(), &key).unwrap();
        std::fs::write(dir.path().join(files::PROFILE), "(\n    name: \"WREN\",\n)").unwrap();
        let k1 = "11".repeat(32);
        let k2 = "22".repeat(32);
        std::fs::write(
            dir.path().join(files::FRIENDS),
            format!(
                r#"(friends: [(key: "{k1}", name: "ASH", since: 5, told: true)], incoming: [(key: "{k2}", name: "LARK", at: 1, delivered: true)], outgoing: [], blocked: [], online: true)"#
            ),
        )
        .unwrap();
        // A history record as the game writes it (enums, tuples and options included).
        std::fs::write(
            dir.path().join(files::HISTORY),
            format!(
                r#"(records: [(ended_at: 1791849600, mode: Tdm, map: "showhome", lobby: "", duration_s: 300, result: Placed(place: 2, of: 6), hosted: true, score: Some((30, 21)), me: (name: "WREN", key: None, team: Some(A), kills: 10, deaths: 3, assists: 2, damage: None, bot: false), players: [(name: "ASH", key: Some("{k1}"), team: Some(B), kills: 5, deaths: 7, assists: 1, damage: None, bot: false), (name: "BOT", key: None, team: None, kills: 0, deaths: 9, assists: 0, damage: None, bot: true)])])"#
            ),
        )
        .unwrap();
        std::fs::write(dir.path().join("mystery.ron"), "()").unwrap();
        let entries = game_entries(dir.path());
        let get = |n: &str| entries.iter().find(|e| e.name == n).unwrap();
        assert!(get(files::IDENTITY).summary.as_deref().unwrap().starts_with("Player ID SLF-"));
        assert!(!get(files::IDENTITY).viewable && view(get(files::IDENTITY), 1000).is_none(), "the key is never shown");
        assert_eq!(get(files::PROFILE).summary.as_deref(), Some("Name WREN"));
        assert_eq!(get(files::FRIENDS).summary.as_deref(), Some("1 friend, 1 request in, 0 sent, 0 blocked"));
        assert_eq!(get(files::HISTORY).summary.as_deref(), Some("1 match, 1 other player"));
        assert_eq!(get(files::SETTINGS).size, None, "listed even before it exists");
        assert!(get("mystery.ron").viewable, "unknown files are listed too");
        assert!(view(get(files::PROFILE), 1000).unwrap().contains("WREN"));
        assert_eq!(get(files::ACCOUNT).summary, None);
    }
}
