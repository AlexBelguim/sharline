//! The launcher window (egui), in the launcher's own look ([`theme`], DIRECTION_LOG 39): a header with the mark,
//! the wordmark, the account and the version; a navigation rail (PLAY, NEWS, ACCOUNT, NETWORK, LOG, and PUBLISH on
//! the publisher's PC); the page; a status bar. It only shows [`Snapshot`]s from the core and calls core methods;
//! the publisher's cargo builds and the account's slow work run on worker threads.
//!
//! `--shots <folder>` renders every page with made-up data (no network, no files touched) and saves a PNG of each:
//! the look's mockups and the playtest checklist's pictures.

mod account_page;
mod demo;
mod game_folder;
mod install_ui;
mod pages;
mod publish_page;
pub mod theme;

use eframe::egui::{self, Color32, CornerRadius, Margin, Rect, Stroke, Vec2, pos2, vec2};
use iroh::{EndpointAddr, SecretKey};
use std::path::PathBuf;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use theme::*;
use vetf_launcher::core::{Core, CoreConfig, Job, NetworkMode, SelfUpdate, Snapshot, Timing};
use vetf_launcher::embedded::{self, LauncherId};
use vetf_launcher::rates::{format_bytes, format_eta, format_rate};
use vetf_launcher::settings::{Paths, built_from_repo, load_or_create_identity, load_release_key};

/// What `main` found before the window opened.
pub struct Startup {
    pub paths: Paths,
    pub own_exe: Option<PathBuf>,
    pub publisher_flag: bool,
    pub lock: Option<std::fs::File>,
    pub error: Option<String>,
    /// `--shots <folder>`: render every page with made-up data, save PNGs, close.
    pub shots: Option<PathBuf>,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Page {
    Play,
    News,
    Account,
    Network,
    Log,
    Publish,
}

/// A worker thread's progress, as the page shows it.
#[derive(Clone)]
pub enum Work {
    Idle,
    Running(String),
    Done(String),
    Failed(String),
}

pub type WorkSlot = Arc<Mutex<Work>>;

/// A note on a rail entry ("NEW"), in its colour.
type Note = Option<(&'static str, Color32)>;

pub fn set_work(slot: &WorkSlot, w: Work) {
    if let Ok(mut g) = slot.lock() {
        *g = w;
    }
}

pub fn get_work(slot: &WorkSlot) -> Work {
    slot.lock().map(|w| w.clone()).unwrap_or(Work::Idle)
}

pub struct App {
    rt: tokio::runtime::Runtime,
    paths: Paths,
    own_exe: Option<PathBuf>,
    publisher_flag: bool,
    identity: Option<SecretKey>,
    release_secret: Option<SecretKey>,
    embedded: LauncherId,
    core: Option<Core>,
    fatal: Option<String>,
    notice: Option<String>,
    page: Page,
    game: Option<Child>,
    publish: publish_page::PublishPage,
    account: account_page::AccountPage,
    /// INSTALL, the install row, UNINSTALL, the publisher's shortcuts.
    setup: install_ui::InstallUi,
    /// Where the game is kept: CHANGE, MOVE and the first download's card.
    folder: game_folder::GameFolderUi,
    /// The name other launchers see.
    name: String,
    shots: Option<demo::Shots>,
    _lock: Option<std::fs::File>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> Self {
        install_fonts(&cc.egui_ctx);
        install_style(&cc.egui_ctx);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("launcher-net")
            .enable_all()
            .build()
            .expect("tokio runtime");
        if let Some(dir) = startup.shots {
            // Screenshots: made-up data and made-up folders, nothing read or written but the PNGs.
            let you = PathBuf::from(r"C:\Users\you\AppData");
            let paths = Paths {
                data_dir: you.join(r"Roaming\SHARDLINE\launcher"),
                install_dir: you.join(r"Local\SHARDLINE"),
                game_config: None,
                profile: None,
            };
            return Self {
                rt,
                account: account_page::AccountPage::demo(),
                setup: install_ui::InstallUi::demo(&paths),
                folder: game_folder::GameFolderUi::demo(),
                paths,
                own_exe: None,
                publisher_flag: true,
                identity: None,
                release_secret: None,
                embedded: embedded::this_launcher(),
                core: None,
                fatal: None,
                notice: None,
                page: Page::Play,
                game: None,
                publish: publish_page::PublishPage::new(r"D:\Projects\val etf".into()),
                name: "WREN".into(),
                shots: Some(demo::Shots::new(dir)),
                _lock: None,
            };
        }
        let mut fatal = startup.error;
        let identity = match load_or_create_identity(&startup.paths.identity_file()) {
            Ok(k) => Some(k),
            Err(e) => {
                fatal.get_or_insert(format!("Cannot read this launcher's identity: {e:#}"));
                None
            }
        };
        let release_secret = match load_release_key(&startup.paths.release_key_file()) {
            Ok(k) => k,
            Err(e) => {
                fatal.get_or_insert(format!("Cannot read the release key: {e:#}"));
                None
            }
        };
        let publisher_flag = startup.publisher_flag || release_secret.is_some();
        let offer = vetf_launcher::settings::Settings::load(&startup.paths.settings_file()).install_offer;
        let setup = install_ui::InstallUi::new(&startup.paths, startup.own_exe.clone(), offer, publisher_flag);
        let mut app = Self {
            rt,
            setup,
            folder: game_folder::GameFolderUi::new(),
            publisher_flag,
            own_exe: startup.own_exe,
            identity,
            release_secret,
            embedded: embedded::this_launcher(),
            core: None,
            fatal,
            notice: None,
            page: Page::Play,
            game: None,
            publish: publish_page::PublishPage::new(String::new()),
            account: account_page::AccountPage::new(vetf_launcher::account::Places::of(&startup.paths)),
            name: String::new(),
            shots: None,
            _lock: startup.lock,
            paths: startup.paths,
        };
        if app.fatal.is_none() {
            app.start_core();
        }
        if let Some(core) = &app.core {
            let s = core.settings();
            app.name = s.name.clone();
            app.publish.repo = s.repo_path.unwrap_or_else(built_from_repo).display().to_string();
        } else {
            app.publish.repo = built_from_repo().display().to_string();
        }
        if app.release_secret.is_none() && app.publisher_flag {
            app.page = Page::Publish;
        }
        app
    }

    fn start_core(&mut self) {
        let Some(identity) = self.identity.clone() else { return };
        let pubkey = match (&self.release_secret, self.embedded.release_pubkey) {
            (Some(secret), embedded) => {
                if embedded.is_some_and(|e| e != secret.public()) {
                    self.notice = Some(
                        "This launcher was built for a different release key than the one on this PC. Use \
                         \"Build friend launcher\" so friends get a launcher that trusts your key."
                            .into(),
                    );
                }
                secret.public()
            }
            (None, Some(key)) => key,
            (None, None) => {
                if !self.publisher_flag {
                    self.fatal = Some(
                        "This launcher was built without a release key, so it cannot trust any release. Ask the \
                         publisher for the friend launcher zip."
                            .into(),
                    );
                }
                return;
            }
        };
        let cfg = CoreConfig {
            paths: self.paths.clone(),
            identity,
            release_pubkey: pubkey,
            release_secret: self.release_secret.clone(),
            bootstrap: self.embedded.bootstrap.iter().map(|id| EndpointAddr::new(*id)).collect(),
            network: NetworkMode::Internet,
            own_exe: self.own_exe.clone(),
            timing: Timing::default(),
        };
        match self.rt.block_on(Core::start(cfg)) {
            Ok(core) => self.core = Some(core),
            Err(e) => self.fatal = Some(format!("Could not start the network: {e:#}")),
        }
    }

    fn running_from_target(&self) -> bool {
        self.own_exe.as_deref().is_some_and(vetf_launcher::selfupdate::is_dev_build)
    }

    /// Start the (updated) launcher again and close this one.
    fn restart(&mut self, ctx: &egui::Context) {
        let Some(exe) = self.own_exe.clone() else { return };
        let args: Vec<String> = std::env::args().skip(1).collect();
        match std::process::Command::new(&exe).args(&args).spawn() {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => self.notice = Some(format!("Could not restart: {e}")),
        }
    }

    fn play(&mut self) {
        let Some(core) = &self.core else { return };
        match core.play() {
            Ok(child) => self.game = Some(child),
            Err(e) => self.notice = Some(format!("Could not start the game: {e:#}")),
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(core) = self.core.take() {
            let _ = self.rt.block_on(async { tokio::time::timeout(Duration::from_secs(3), core.shutdown()).await });
        }
    }
}

// ----- shared bits ---------------------------------------------------------------------------------------

/// The compact one-line summary (the status bar): download, ETA, seeds/peers, upload.
pub fn swarm_line(s: &Snapshot) -> String {
    let t = &s.traffic;
    let swarm = format!("{} seeds · {} peers", t.seeds, t.peers);
    let sharing = if s.settings.keep_sharing {
        format!("up {} · {} sent", format_rate(t.up_rate), format_bytes(t.uploaded))
    } else {
        "sharing off".to_string()
    };
    match &s.progress {
        Some(p) => format!(
            "Down {} · {} / {} · ETA {} · {swarm} · {sharing}",
            format_rate(p.bytes_per_sec),
            format_bytes(p.done),
            format_bytes(p.total),
            format_eta(p.eta)
        ),
        None => format!("{} launchers online · {swarm} · {sharing}", t.online),
    }
}

/// What the launcher is doing, in a word and a colour.
pub fn job_line(s: &Snapshot) -> (String, Color32) {
    match &s.job {
        Job::Failed(e) => (e.clone(), BAD),
        Job::Downloading(v) => (format!("Downloading {v}"), EMBER),
        Job::Installing(what) => (format!("{what}…"), EMBER),
        Job::Publishing(what) => (format!("{what}…"), EMBER),
        Job::Moving(what) => (format!("{what}…"), EMBER),
        Job::Idle => {
            if s.launcher_too_old {
                ("The newest release needs a newer launcher; it is updating itself.".into(), WARN)
            } else if s.current.is_none() && !s.settings.game_dir_confirmed && !s.publisher && s.latest.is_some() {
                ("Choose where the game goes, below.".into(), EMBER)
            } else if s.update_available {
                (format!("Update available: {}", s.latest.as_ref().map(|l| l.version.as_str()).unwrap_or("")), EMBER)
            } else if s.current.is_some() {
                ("Up to date".into(), TEAL)
            } else if s.traffic.online == 0 {
                ("Looking for other launchers…".into(), TEXT_3)
            } else {
                ("Waiting for a release from the other launchers…".into(), TEXT_3)
            }
        }
    }
}

// ----- the window ----------------------------------------------------------------------------------------

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(250));
        if let Some(child) = &mut self.game
            && !matches!(child.try_wait(), Ok(None))
        {
            self.game = None;
        }
        if let Some(shots) = &mut self.shots {
            shots.step(&ctx, &mut self.page, &mut self.account, &mut self.setup, &mut self.folder);
        }
        let snap = match &self.shots {
            Some(s) => Some(s.snapshot()),
            None => self.core.as_ref().map(Core::snapshot),
        };
        self.folder.attach(self.core.clone(), self.rt.handle().clone(), self.game.is_some(), snap.as_ref());
        if let Some(s) = &snap {
            self.account.set_game_dir(&s.game_dir);
        }
        if self.account.tick(&ctx) {
            self.page = Page::Account;
        }
        let size = ctx.content_rect().size();
        let compact = size.x < 640.0 || size.y < 440.0;

        self.header(ui, snap.as_ref(), compact);
        egui::Panel::bottom("status")
            .exact_size(30.0)
            .frame(egui::Frame::new().fill(RAIL).inner_margin(Margin::symmetric(18, 0)))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.painter()
                    .line_segment([ui.max_rect().left_top(), ui.max_rect().right_top()], Stroke::new(1.0, LINE));
                ui.horizontal_centered(|ui| match &snap {
                    Some(s) => {
                        ui.label(text(swarm_line(s), body(11.5), TEXT_3));
                    }
                    None => {
                        ui.label(text("Not connected", body(11.5), TEXT_3));
                    }
                });
            });
        if !compact {
            self.rail(ui, snap.as_ref());
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin { left: 26, right: 26, top: 22, bottom: 16 }))
            .show(ui, |ui| {
                if let Some(err) = &self.fatal {
                    card(ui, |ui| {
                        ui.label(kicker("The launcher cannot start"));
                        ui.label(text(err, body(15.0), BAD));
                    });
                    return;
                }
                if let Some(n) = self.notice.clone() {
                    card_with(ui, SURFACE, WARN.gamma_multiply(0.5), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(text(n, body(13.5), WARN));
                            if button(ui, "OK", Kind::Ghost, vec2(48.0, 26.0), true).clicked() {
                                self.notice = None;
                            }
                        });
                    });
                    ui.add_space(10.0);
                }
                let page = if compact { Page::Play } else { self.page };
                let area = egui::ScrollArea::vertical().id_salt(("page", page as u8)).auto_shrink([false, false]);
                self.setup.dialog(&ctx, self.core.as_ref(), &mut self.folder, snap.as_ref());
                if self.setup.close {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                area.show(ui, |ui| match (page, &snap) {
                    (Page::Publish, _) => self.publish_page(ui, snap.as_ref()),
                    (Page::Account, _) => {
                        let core = self.core.clone();
                        self.account.ui(ui, core.as_ref(), &self.rt, &mut self.name);
                    }
                    (_, None) => {
                        ui.label(text("The network is not running.", body(14.0), TEXT_2));
                    }
                    (Page::Play, Some(s)) => self.play_page(ui, s, compact),
                    (Page::News, Some(s)) => pages::news(ui, s),
                    (Page::Network, Some(s)) => self.network_page(ui, s),
                    (Page::Log, Some(s)) => pages::log(ui, s),
                });
            });
    }
}

impl App {
    fn header(&mut self, ui: &mut egui::Ui, snap: Option<&Snapshot>, compact: bool) {
        egui::Panel::top("header")
            .exact_size(62.0)
            .frame(egui::Frame::new().fill(RAIL).inner_margin(Margin::symmetric(20, 0)))
            .show_separator_line(false)
            .show(ui, |ui| {
                let full = ui.max_rect();
                // The line under the header: ember at the mark, fading out to the right.
                let y = full.max.y - 1.0;
                let line = Rect::from_min_max(pos2(full.min.x - 20.0, y - 1.0), pos2(full.max.x + 20.0, y + 1.0));
                ui.painter().rect_filled(line, CornerRadius::ZERO, LINE);
                let glow = Rect::from_min_max(line.min, pos2(line.min.x + 420.0, line.max.y));
                gradient_rect(ui.painter(), glow, EMBER, Color32::TRANSPARENT);
                ui.horizontal_centered(|ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(24.0, 30.0), egui::Sense::hover());
                    paint_mark(ui.painter(), mark);
                    ui.add_space(6.0);
                    wordmark(ui, 21.0);
                    if !compact {
                        ui.add_space(4.0);
                        ui.label(kicker("Launcher"));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(v) = snap.and_then(|s| s.current.as_ref()) {
                            pill(ui, &format!("GAME {}", v.version), TEXT_2);
                        }
                        if self.release_secret.is_some() || (self.shots.is_some() && self.publisher_flag) {
                            pill(ui, "PUBLISHER", EMBER);
                        }
                        if !compact {
                            ui.add_space(6.0);
                            self.account.chip(ui, &mut self.page);
                        }
                    });
                });
            });
    }

    fn rail(&mut self, ui: &mut egui::Ui, snap: Option<&Snapshot>) {
        egui::Panel::left("rail")
            .exact_size(206.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(RAIL).inner_margin(Margin { left: 12, right: 12, top: 18, bottom: 14 }))
            .show_separator_line(false)
            .show(ui, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [pos2(r.max.x + 12.0, r.min.y - 18.0), pos2(r.max.x + 12.0, r.max.y + 14.0)],
                    Stroke::new(1.0, LINE),
                );
                let update = snap.is_some_and(|s| s.update_available || s.progress.is_some());
                let account_note = self.account.rail_note();
                let mut items: Vec<(Page, Icon, &str, Note)> = vec![
                    (Page::Play, Icon::Play, "Play", update.then_some(("NEW", EMBER))),
                    (Page::News, Icon::News, "News", None),
                    (Page::Account, Icon::Account, "Account", account_note),
                    (Page::Network, Icon::Network, "Network", None),
                    (Page::Log, Icon::Log, "Log", None),
                ];
                if self.publisher_flag {
                    items.push((Page::Publish, Icon::Publish, "Publish", None));
                }
                for (page, icon, label, note) in items {
                    if nav_item(ui, icon, label, self.page == page, note).clicked() {
                        self.page = page;
                    }
                    ui.add_space(2.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(text(format!("Launcher {}", self.embedded.version), body(11.0), TEXT_3));
                    if let Some(s) = snap {
                        ui.horizontal(|ui| {
                            dot(ui, if s.traffic.online > 0 { TEAL } else { TEXT_3 });
                            ui.label(text(format!("{} launchers online", s.traffic.online), body(11.5), TEXT_2));
                        });
                    }
                });
            });
    }

    fn play_page(&mut self, ui: &mut egui::Ui, s: &Snapshot, compact: bool) {
        let core = self.core.clone();
        // A new launcher waiting for a restart comes first.
        match &s.self_update {
            SelfUpdate::Ready(v) => {
                card_with(ui, SURFACE, TEAL.gamma_multiply(0.5), |ui| {
                    ui.horizontal(|ui| {
                        status_line(ui, &format!("Launcher {v} is ready. It runs from the next start."), TEAL);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if button(ui, "RESTART LAUNCHER", Kind::Secondary, vec2(150.0, 32.0), true).clicked() {
                                self.restart(ui.ctx());
                            }
                        });
                    });
                });
                ui.add_space(12.0);
            }
            SelfUpdate::Failed(e) => {
                ui.label(text(format!("Launcher update failed: {e}"), body(12.0), BAD));
            }
            SelfUpdate::Downloading(_) | SelfUpdate::None => {}
        }
        let running = self.game.is_some();
        let action = pages::hero(ui, s, running, compact);
        match action {
            pages::HeroAction::Play => self.play(),
            pages::HeroAction::Update => {
                if let Some(c) = &core {
                    c.spawn_update();
                }
            }
            pages::HeroAction::Cancel => {
                if let Some(c) = &core {
                    c.cancel();
                }
            }
            pages::HeroAction::None => {}
        }
        if game_folder::GameFolderUi::wants_first_card(s) {
            ui.add_space(12.0);
            self.folder.first_card(ui, s);
        }
        if compact {
            return;
        }
        ui.add_space(14.0);
        let mut settings = s.settings.clone();
        let mut rollback = false;
        ui.columns(2, |cols| {
            pages::notes_card(&mut cols[0], s);
            let account = self.account.summary();
            let (setup, folder) = (&mut self.setup, &mut self.folder);
            pages::this_pc_card(&mut cols[1], s, &mut settings, &mut rollback, account, setup, folder);
        });
        if let Some(core) = &core {
            if settings.keep_sharing != s.settings.keep_sharing {
                let on = settings.keep_sharing;
                core.update_settings(|x| x.keep_sharing = on);
            }
            if settings.auto_update != s.settings.auto_update {
                let on = settings.auto_update;
                core.update_settings(|x| x.auto_update = on);
            }
            if rollback && let Err(e) = self.rt.block_on(core.rollback()) {
                self.notice = Some(format!("{e:#}"));
            }
        }
    }

    fn network_page(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let core = self.core.clone();
        card(ui, |ui| {
            ui.label(kicker("This launcher"));
            ui.horizontal(|ui| {
                ui.label(text("Name other launchers see", body(13.0), TEXT_2));
                let r = ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(180.0));
                if r.lost_focus() {
                    let name: String = self.name.trim().chars().take(32).collect();
                    if let (Some(core), false) = (&core, name.is_empty()) {
                        core.update_settings(|x| x.name = name);
                    }
                }
                ui.label(text(format!("ID {}", &s.id[..10.min(s.id.len())]), mono(12.0), TEXT_3));
            });
            ui.label(text(
                format!(
                    "Down {} · up {} · {} received · {} sent this session · release {}",
                    format_rate(s.traffic.down_rate),
                    format_rate(s.traffic.up_rate),
                    format_bytes(s.traffic.downloaded),
                    format_bytes(s.traffic.uploaded),
                    s.traffic.target.as_deref().unwrap_or("—")
                ),
                body(12.5),
                TEXT_3,
            ));
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(kicker("Launchers"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(text(
                        format!("{} seeds · {} peers", s.traffic.seeds, s.traffic.peers),
                        body(12.0),
                        TEXT_3,
                    ));
                });
            });
            pages::peer_table(ui, &s.peers, s.traffic.target.as_deref());
        });
    }
}

/// Window options: room for the rail and two columns; it can shrink to the PLAY essentials.
pub fn native_options(shots: bool) -> eframe::NativeOptions {
    let size = if shots { Vec2::new(1120.0, 740.0) } else { Vec2::new(1040.0, 700.0) };
    let icon = egui::IconData { rgba: vetf_launcher::icon::rgba(64), width: 64, height: 64 };
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SHARD/LINE Launcher")
            .with_icon(icon)
            .with_inner_size(size)
            .with_min_inner_size(Vec2::new(420.0, 300.0)),
        ..Default::default()
    }
}
