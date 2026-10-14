//! `--shots <folder>`: every page with made-up data, saved as PNGs (the look's mockups, and pictures for the
//! playtest checklist). Nothing is read from or written to the player's folders, and the network never starts.

use super::Page;
use super::account_page::AccountPage;
use super::game_folder::GameFolderUi;
use super::install_ui::InstallUi;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::Duration;
use vetf_account::catalog::{Entry, Folder};
use vetf_account::wipe::WipePlan;
use vetf_account::{AccountState, DeviceId, SignIn};
use vetf_launcher::account::{Places, View};
use vetf_launcher::core::{Job, PeerView, ProgressView, ReleaseInfo, SelfUpdate, Snapshot, Traffic};
use vetf_launcher::manifest::ReleaseNote;
use vetf_launcher::settings::Settings;

struct Shot {
    file: &'static str,
    page: Page,
    /// [`AccountPage::demo_variant`].
    account: u8,
    /// 0: up to date; 1: downloading an update; 2: the first run, nothing installed (the folder card).
    snap: u8,
    /// Window size, when not the default.
    size: Option<(f32, f32)>,
    /// [`InstallUi::demo_variant`]: 1 shows the first-run INSTALL dialog.
    install: u8,
    /// [`GameFolderUi::demo_variant`]: 1 shows MOVE's confirm.
    folder: u8,
}

const SHOTS: &[Shot] = &[
    Shot { file: "01_play.png", page: Page::Play, account: 0, snap: 0, size: None, install: 0, folder: 0 },
    Shot { file: "02_play_updating.png", page: Page::Play, account: 0, snap: 1, size: None, install: 0, folder: 0 },
    Shot { file: "03_news.png", page: Page::News, account: 0, snap: 1, size: None, install: 0, folder: 0 },
    Shot { file: "04_account.png", page: Page::Account, account: 0, snap: 0, size: None, install: 0, folder: 0 },
    Shot {
        file: "05_account_send_code.png",
        page: Page::Account,
        account: 1,
        snap: 0,
        size: None,
        install: 0,
        folder: 0,
    },
    Shot {
        file: "06_account_signed_in_elsewhere.png",
        page: Page::Account,
        account: 3,
        snap: 0,
        size: None,
        install: 0,
        folder: 0,
    },
    Shot { file: "07_account_backup.png", page: Page::Account, account: 5, snap: 0, size: None, install: 0, folder: 0 },
    Shot {
        file: "08_account_your_data.png",
        page: Page::Account,
        account: 4,
        snap: 0,
        size: None,
        install: 0,
        folder: 0,
    },
    Shot { file: "09_account_delete.png", page: Page::Account, account: 2, snap: 0, size: None, install: 0, folder: 0 },
    Shot { file: "10_network.png", page: Page::Network, account: 0, snap: 1, size: None, install: 0, folder: 0 },
    Shot { file: "11_publish.png", page: Page::Publish, account: 0, snap: 0, size: None, install: 0, folder: 0 },
    Shot {
        file: "12_compact.png",
        page: Page::Play,
        account: 0,
        snap: 0,
        size: Some((560.0, 400.0)),
        install: 0,
        folder: 0,
    },
    Shot {
        file: "13_install.png",
        page: Page::Play,
        account: 0,
        snap: 2,
        size: Some((1120.0, 740.0)),
        install: 1,
        folder: 0,
    },
    Shot { file: "14_first_download.png", page: Page::Play, account: 0, snap: 2, size: None, install: 0, folder: 0 },
    Shot { file: "15_move_game.png", page: Page::Play, account: 0, snap: 0, size: None, install: 0, folder: 1 },
];

pub struct Shots {
    dir: PathBuf,
    i: usize,
    frames: u32,
    asked: bool,
}

impl Shots {
    pub fn new(dir: PathBuf) -> Shots {
        let _ = std::fs::create_dir_all(&dir);
        Shots { dir, i: 0, frames: 0, asked: false }
    }

    /// Set the page up for the current shot, ask for a screenshot once it has settled, save it when it comes.
    pub fn step(
        &mut self,
        ctx: &egui::Context,
        page: &mut Page,
        account: &mut AccountPage,
        setup: &mut InstallUi,
        folder: &mut GameFolderUi,
    ) {
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image
            && self.asked
        {
            if let Some(shot) = SHOTS.get(self.i)
                && let Err(e) = save_png(&self.dir.join(shot.file), &image)
            {
                eprintln!("{}: {e}", shot.file);
            }
            self.i += 1;
            self.frames = 0;
            self.asked = false;
        }
        let Some(shot) = SHOTS.get(self.i) else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        if self.frames == 0 {
            *page = shot.page;
            account.demo_variant(shot.account);
            setup.demo_variant(shot.install);
            folder.demo_variant(shot.folder);
            if let Some((w, h)) = shot.size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            }
        }
        self.frames += 1;
        // Asked once the page has settled, and again now and then if no picture came (a hidden window may skip it).
        if self.frames == 30 || (self.asked && self.frames % 120 == 30) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            self.asked = true;
        }
        ctx.request_repaint();
    }

    pub fn snapshot(&self) -> Snapshot {
        snapshot(SHOTS.get(self.i).map_or(0, |s| s.snap))
    }
}

fn save_png(path: &Path, image: &egui::ColorImage) -> std::io::Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(file, image.size[0] as u32, image.size[1] as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().map_err(std::io::Error::other)?;
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    w.write_image_data(&bytes).map_err(std::io::Error::other)?;
    Ok(())
}

const NOTES: &str = "- Landfall Valley: a first look at the new map (terrain and bridges)
- The main menu shows this release's version, the same number as here
- Accounts: move yours to another PC with a code or a backup file, see all your data, delete it
- Only one PC is signed in at a time: the newest sign-in wins

Thanks for the playtest notes. Keep them coming.";

fn release(version: &str, notes: &str, days_ago: u64) -> ReleaseInfo {
    ReleaseInfo {
        version: version.into(),
        notes: notes.into(),
        git_commit: "850e30e2a1b4".into(),
        created_unix: (vetf_account::now_ms() / 1000).saturating_sub(days_ago * 86_400),
        size: 2_184_000_000,
        files: 2318,
    }
}

fn peer(name: &str, id: &str, connected: bool, progress: Option<f32>, publisher: bool) -> PeerView {
    PeerView {
        id: id.into(),
        name: name.into(),
        connected,
        current: Some("0.1.5".into()),
        has: Some(if progress == Some(1.0) { "0.1.6".into() } else { "0.1.5".into() }),
        downloading: None,
        sharing: true,
        publisher,
        last_seen_unix: 1,
        received: if connected { 412_000_000 } else { 0 },
        sent: if connected { 38_000_000 } else { 0 },
        down_rate: if connected { 6_400_000.0 } else { 0.0 },
        up_rate: if connected { 900_000.0 } else { 0.0 },
        progress,
    }
}

/// The made-up launcher state: 0 up to date on 0.1.5, 1 downloading 0.1.6, 2 the first run (nothing installed,
/// 0.1.6 found, the folder not chosen yet).
pub fn snapshot(variant: u8) -> Snapshot {
    if variant == 2 {
        return first_run();
    }
    let downloading = variant == 1;
    let settings = Settings { name: "WREN".into(), ..Settings::default() };
    Snapshot {
        id: "4f2a9c11d07be3a5".into(),
        publisher: false,
        current: Some(release("0.1.5", NOTES, 2)),
        previous: Some("0.1.4".into()),
        installed: vec!["0.1.4".into(), "0.1.5".into()],
        latest: Some(if downloading {
            release("0.1.6", "- Faster loading on Landfall Valley\n- Fixes from the last playtest", 0)
        } else {
            release("0.1.5", NOTES, 2)
        }),
        update_available: downloading,
        launcher_too_old: false,
        job: if downloading { Job::Downloading("0.1.6".into()) } else { Job::Idle },
        progress: downloading.then(|| ProgressView {
            version: "0.1.6".into(),
            done: 1_312_000_000,
            total: 2_190_000_000,
            files_done: 1410,
            files_total: 2320,
            sources: 3,
            bytes_per_sec: 18_400_000.0,
            eta: Some(Duration::from_secs(48)),
        }),
        traffic: Traffic {
            down_rate: if downloading { 18_400_000.0 } else { 0.0 },
            up_rate: 1_200_000.0,
            downloaded: if downloading { 1_312_000_000 } else { 0 },
            uploaded: 286_000_000,
            target: Some(if downloading { "0.1.6" } else { "0.1.5" }.into()),
            seeds: 2,
            peers: 1,
            online: 4,
        },
        peers: vec![
            peer("ALEX", "a91c03f2e8", true, Some(1.0), true),
            peer("ASH", "7d10be44c2", true, Some(1.0), false),
            peer("LARK", "c3e5aa0b19", true, Some(0.42), false),
            peer("ZED", "e04f71d6a8", false, None, false),
        ],
        log: vec![
            "[18:02:11 UTC] Launcher 1.1.0 started as 4f2a9c11d0 (player).".into(),
            "[18:02:12 UTC] Remembered 4 launchers from earlier sessions.".into(),
            "[18:02:14 UTC] Connected to ALEX (publisher).".into(),
            "[18:02:15 UTC] Release 0.1.6 is out (signed by the publisher's key).".into(),
            "[18:02:15 UTC] Downloading 0.1.6: 2320 files, 1406 reused from 0.1.5.".into(),
        ],
        settings,
        self_update: SelfUpdate::None,
        game_dir: PathBuf::from(r"C:\Users\you\AppData\Local\SHARDLINE"),
        news: news(downloading),
    }
}

/// A friend's first start: nothing installed, 0.1.6 known, the folder not chosen (the first download waits).
fn first_run() -> Snapshot {
    let latest = release("0.1.6", "- Faster loading on Landfall Valley\n- Fixes from the last playtest", 0);
    Snapshot {
        current: None,
        previous: None,
        installed: Vec::new(),
        latest: Some(latest),
        update_available: true,
        log: vec!["[18:02:11 UTC] The game is not installed yet.".into()],
        news: news(true),
        ..snapshot(0)
    }
}

/// The made-up release notes, newest first.
fn news(with_016: bool) -> Vec<ReleaseNote> {
    let day = |d: u64| (vetf_account::now_ms() / 1000).saturating_sub(d * 86_400);
    let mut out = vec![
        ReleaseNote { version: "0.1.5".into(), created_unix: day(2), notes: NOTES.into() },
        ReleaseNote {
            version: "0.1.4".into(),
            created_unix: day(3),
            notes: "- The fjord range: the gun range on an ice moon at polar night\n- Range modes: stations, target \
                    bots, aim drills, the grenade yard"
                .into(),
        },
        ReleaseNote {
            version: "0.1.3".into(),
            created_unix: day(4),
            notes: "- SCRAP CLAW: melee only, faster, with a claw guard\n- Friends, presence and match history".into(),
        },
    ];
    if with_016 {
        out.insert(
            0,
            ReleaseNote {
                version: "0.1.6".into(),
                created_unix: day(0),
                notes: "- Faster loading on Landfall Valley\n- Fixes from the last playtest".into(),
            },
        );
    }
    out
}

pub const FRIENDS_RON: &str = r#"(
    friends: [
        (key: "7d10be44c2…", name: "ASH", since: 1791700000, told: true),
        (key: "c3e5aa0b19…", name: "LARK", since: 1791750000, told: true),
        (key: "e04f71d6a8…", name: "ZED", since: 1791790000, told: true),
    ],
    incoming: [
        (key: "5b2290c7f1…", name: "KESTREL 7", at: 1791850000, delivered: true),
    ],
    outgoing: [],
    blocked: [],
    online: true,
)"#;

fn entry(
    folder: Folder,
    name: &str,
    size: Option<u64>,
    what: &'static str,
    summary: Option<&str>,
    viewable: bool,
) -> Entry {
    Entry {
        folder,
        name: name.into(),
        path: PathBuf::from(name),
        size,
        what,
        summary: summary.map(str::to_string),
        viewable,
    }
}

/// The made-up account: WREN, active on PC-4F2A.
pub fn account_view() -> View {
    let key = iroh::SecretKey::from_bytes(&[7; 32]);
    let device = DeviceId([0x4F, 0x2A, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    let mut state = AccountState::default();
    state.signed_in(SignIn::new(&key, device, 1, vetf_account::now_ms() - 3_600_000 * 3));
    let g = Folder::Game;
    View {
        account: Some(*key.public().as_bytes()),
        name: "WREN".into(),
        state,
        device: Some(device),
        game_running: false,
        game_files: vec![
            entry(
                g,
                "identity.ron",
                Some(84),
                "Your account key. Its public half is your player ID.",
                Some("Player ID SLF-Q2W8…H4MC"),
                false,
            ),
            entry(
                g,
                "device.ron",
                Some(52),
                "This PC's device id (never copied to another PC).",
                Some("PC-4F2A"),
                true,
            ),
            entry(
                g,
                "account.ron",
                Some(912),
                "Sign-in state: which PC is active, and when.",
                Some("Active on this PC"),
                true,
            ),
            entry(g, "profile.ron", Some(22), "Your display name.", Some("Name WREN"), true),
            entry(
                g,
                "friends.ron",
                Some(1_408),
                "Friends, friend requests and blocked players.",
                Some("3 friends, 1 request in, 0 sent, 0 blocked"),
                true,
            ),
            entry(
                g,
                "history.ron",
                Some(48_220),
                "Your last matches and the players in them.",
                Some("37 matches, 19 other players"),
                true,
            ),
            entry(g, "settings.ron", Some(3_310), "Video, audio, controls and gameplay settings.", None, true),
            entry(g, "loadouts.ron", Some(2_051), "Loadout presets.", None, true),
            entry(g, "recent.ron", Some(640), "Games you joined (codes or addresses).", None, true),
            entry(g, "builder_hotbar.ron", None, "The map builder's hotbar.", None, true),
        ],
        launcher_files: vec![
            entry(
                Folder::Launcher,
                "settings.json",
                Some(212),
                "Launcher settings, and the name other launchers see.",
                None,
                true,
            ),
            entry(
                Folder::Launcher,
                "identity_key",
                Some(64),
                "The launcher's own network key (not your account).",
                None,
                false,
            ),
            entry(
                Folder::Launcher,
                "peers.json",
                Some(1_906),
                "Launchers met before: ids, names, addresses.",
                None,
                true,
            ),
            entry(Folder::Launcher, "launcher.log", Some(88_400), "The launcher's log.", None, true),
            entry(Folder::Install, "game.log", Some(240_118), "The last game run's console output.", None, true),
        ],
        problem: None,
    }
}

/// A plan as "Delete my data" would show it (made up).
pub fn wipe_plan(p: &Places) -> WipePlan {
    let mut files: Vec<PathBuf> = [
        "identity.ron",
        "device.ron",
        "account.ron",
        "profile.ron",
        "friends.ron",
        "history.ron",
        "settings.ron",
        "loadouts.ron",
        "recent.ron",
    ]
    .iter()
    .map(|f| p.game_config.join(f))
    .collect();
    files.extend(
        ["settings.json", "identity_key", "peers.json", "launcher.log"].iter().map(|f| p.launcher_data.join(f)),
    );
    files.push(p.install.join("game.log"));
    WipePlan {
        files,
        dirs: vec![p.game_config.clone()],
        kept: vec![(p.install.join("versions"), "the installed game (not personal data)".into())],
    }
}
