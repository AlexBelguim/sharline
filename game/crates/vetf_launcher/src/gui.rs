//! The launcher window (egui). It only shows [`Snapshot`]s from the core and calls core methods; the
//! publisher's cargo builds run on worker threads.

use eframe::egui::{self, Color32, RichText, Vec2, vec2};
use iroh::{EndpointAddr, SecretKey};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vetf_launcher::core::{Core, CoreConfig, Job, NetworkMode, PeerView, PublishRequest, SelfUpdate, Snapshot, Timing};
use vetf_launcher::embedded::{self, LauncherId};
use vetf_launcher::publish::{self, LAUNCHER_TARGET};
use vetf_launcher::rates::{format_bytes, format_eta, format_rate, fraction};
use vetf_launcher::settings::{Paths, built_from_repo, create_release_key, load_or_create_identity, load_release_key};
use vetf_launcher::version::{Version, next_version};

const ACCENT: Color32 = Color32::from_rgb(255, 84, 92);
const TEAL: Color32 = Color32::from_rgb(64, 210, 196);
const DIM: Color32 = Color32::from_rgb(140, 148, 160);
const BAD: Color32 = Color32::from_rgb(255, 120, 100);
const BG: Color32 = Color32::from_rgb(16, 18, 24);
const PANEL: Color32 = Color32::from_rgb(24, 27, 35);

/// What `main` found before the window opened.
pub struct Startup {
    pub paths: Paths,
    pub own_exe: Option<PathBuf>,
    pub publisher_flag: bool,
    pub lock: Option<std::fs::File>,
    pub error: Option<String>,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Play,
    Publish,
    Peers,
    Log,
}

#[derive(Clone)]
enum Work {
    Idle,
    Running(String),
    Done(String),
    Failed(String),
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
    tab: Tab,
    game: Option<Child>,
    repo: String,
    version: String,
    version_edited: bool,
    notes: String,
    work: Arc<Mutex<Work>>,
    friend_zip: Arc<Mutex<Option<PathBuf>>>,
    name: String,
    _lock: Option<std::fs::File>,
}

fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 7.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = PANEL;
        s.visuals.extreme_bg_color = Color32::from_rgb(10, 11, 15);
        s.visuals.faint_bg_color = PANEL;
        s.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.6);
        s.visuals.hyperlink_color = TEAL;
    });
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> Self {
        style(&cc.egui_ctx);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("launcher-net")
            .enable_all()
            .build()
            .expect("tokio runtime");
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
        let mut app = Self {
            rt,
            publisher_flag: startup.publisher_flag || release_secret.is_some(),
            own_exe: startup.own_exe,
            identity,
            release_secret,
            embedded: embedded::this_launcher(),
            core: None,
            fatal,
            notice: None,
            tab: Tab::Play,
            game: None,
            repo: String::new(),
            version: String::new(),
            version_edited: false,
            notes: String::new(),
            work: Arc::new(Mutex::new(Work::Idle)),
            friend_zip: Arc::new(Mutex::new(None)),
            name: String::new(),
            _lock: startup.lock,
            paths: startup.paths,
        };
        if app.fatal.is_none() {
            app.start_core();
        }
        if let Some(core) = &app.core {
            let s = core.settings();
            app.name = s.name.clone();
            app.repo = s.repo_path.unwrap_or_else(built_from_repo).display().to_string();
        } else {
            app.repo = built_from_repo().display().to_string();
        }
        if app.release_secret.is_none() && app.publisher_flag {
            app.tab = Tab::Publish;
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

    fn work(&self) -> Work {
        self.work.lock().map(|w| w.clone()).unwrap_or(Work::Idle)
    }

    fn set_work(work: &Arc<Mutex<Work>>, w: Work) {
        if let Ok(mut g) = work.lock() {
            *g = w;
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

/// The compact one-line summary (also the status bar): download, ETA, seeds/peers, upload.
pub fn status_line(s: &Snapshot) -> String {
    let t = &s.traffic;
    let swarm = format!("{} seeds · {} peers", t.seeds, t.peers);
    let sharing = if s.settings.keep_sharing {
        format!("Up {} · {} sent", format_rate(t.up_rate), format_bytes(t.uploaded))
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
        None => format!("{} online · {swarm} · {sharing}", t.online),
    }
}

fn job_line(s: &Snapshot) -> (String, Color32) {
    match &s.job {
        Job::Failed(e) => (e.clone(), BAD),
        Job::Downloading(v) => (format!("Downloading {v}"), TEAL),
        Job::Installing(what) => (format!("{what}..."), TEAL),
        Job::Publishing(what) => (format!("{what}..."), TEAL),
        Job::Idle => {
            if s.launcher_too_old {
                ("The newest release needs a newer launcher; it is updating itself.".into(), BAD)
            } else if s.update_available {
                (format!("Update available: {}", s.latest.as_ref().map(|l| l.version.as_str()).unwrap_or("")), ACCENT)
            } else if s.current.is_some() {
                ("Up to date".into(), TEAL)
            } else if s.traffic.online == 0 {
                ("Looking for other launchers...".into(), DIM)
            } else {
                ("Waiting for a release from the other launchers...".into(), DIM)
            }
        }
    }
}

fn peer_grid(ui: &mut egui::Ui, peers: &[PeerView], target: Option<&str>) {
    let shown: Vec<&PeerView> = peers.iter().filter(|p| p.connected || p.last_seen_unix > 0).collect();
    if shown.is_empty() {
        ui.weak("No other launchers seen yet.");
        return;
    }
    egui::ScrollArea::vertical().id_salt("peers").max_height(260.0).show(ui, |ui| {
        egui::Grid::new("peer_grid").striped(true).spacing(vec2(14.0, 4.0)).show(ui, |ui| {
            for h in ["Launcher", "ID", "Has", target.map_or("Progress", |_| "Target"), "From them", "To them"] {
                ui.label(RichText::new(h).color(DIM).small());
            }
            ui.end_row();
            for p in shown {
                let name = if p.name.is_empty() { "(unknown)".to_string() } else { p.name.clone() };
                let tag = if p.publisher { " · publisher" } else { "" };
                let color = if p.connected { Color32::WHITE } else { DIM };
                ui.label(RichText::new(format!("{name}{tag}")).color(color));
                ui.label(RichText::new(&p.id).monospace().color(DIM));
                ui.label(p.has.clone().unwrap_or_else(|| "—".into()));
                match (p.connected, p.progress) {
                    (false, _) => ui.label(RichText::new("offline").color(DIM)),
                    (true, Some(f)) if f >= 1.0 => ui.label(RichText::new("seed 100%").color(TEAL)),
                    (true, Some(f)) => {
                        ui.add(egui::ProgressBar::new(f).desired_width(90.0).text(format!("{:.0}%", f * 100.0)))
                    }
                    (true, None) => ui.label(RichText::new("—").color(DIM)),
                };
                ui.label(format!("{} ({})", format_rate(p.down_rate), format_bytes(p.received)));
                ui.label(format!("{} ({})", format_rate(p.up_rate), format_bytes(p.sent)));
                ui.end_row();
            }
        });
    });
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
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
        let snap = self.core.as_ref().map(Core::snapshot);

        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("SHARD/LINE").size(24.0).strong().color(ACCENT));
                ui.label(RichText::new("launcher").size(16.0).color(DIM));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mode = if self.release_secret.is_some() { "PUBLISHER" } else { "PLAYER" };
                    ui.label(RichText::new(format!("v{} · {mode}", self.embedded.version)).small().color(DIM));
                    if let Some(s) = &snap {
                        ui.label(RichText::new(format!("{} online", s.traffic.online)).small().color(TEAL));
                    }
                });
            });
            ui.add_space(2.0);
        });

        if let Some(s) = &snap {
            egui::Panel::bottom("status").show(ui, |ui| {
                ui.add_space(3.0);
                ui.label(RichText::new(status_line(s)).small().color(DIM));
                ui.add_space(3.0);
            });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(err) = &self.fatal {
                ui.add_space(30.0);
                ui.label(RichText::new(err).size(16.0).color(BAD));
                return;
            }
            let compact = ui.available_width() < 620.0 || ui.available_height() < 430.0;
            if !compact {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab, Tab::Play, "Play");
                    if self.publisher_flag {
                        ui.selectable_value(&mut self.tab, Tab::Publish, "Publish");
                    }
                    ui.selectable_value(&mut self.tab, Tab::Peers, "Peers");
                    ui.selectable_value(&mut self.tab, Tab::Log, "Log");
                });
                ui.separator();
            }
            if let Some(n) = self.notice.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(n).color(ACCENT));
                    if ui.small_button("OK").clicked() {
                        self.notice = None;
                    }
                });
            }
            let tab = if compact { Tab::Play } else { self.tab };
            match (tab, &snap) {
                (Tab::Publish, _) => self.publish_tab(ui, snap.as_ref()),
                (_, None) => {
                    ui.label("Not running.");
                }
                (Tab::Play, Some(s)) => self.play_tab(ui, s, compact),
                (Tab::Peers, Some(s)) => self.peers_tab(ui, s),
                (Tab::Log, Some(s)) => {
                    egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        for line in &s.log {
                            ui.label(RichText::new(line).monospace().size(11.5));
                        }
                    });
                }
            }
        });
    }
}

impl App {
    fn play_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot, compact: bool) {
        let Some(core) = self.core.clone() else { return };
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("INSTALLED").small().color(DIM));
                    let v = s.current.as_ref().map_or("—".to_string(), |c| c.version.clone());
                    ui.label(RichText::new(v).size(22.0).strong());
                });
                ui.add_space(40.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("LATEST").small().color(DIM));
                    let v = s.latest.as_ref().map_or("—".to_string(), |l| l.version.clone());
                    ui.label(RichText::new(v).size(22.0).strong());
                });
            });
            let (line, color) = job_line(s);
            ui.label(RichText::new(line).color(color));
            match &s.self_update {
                SelfUpdate::Ready(_) => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("A new launcher is ready.").color(TEAL));
                        if ui.button("Restart launcher").clicked() {
                            self.restart(ui.ctx());
                        }
                    });
                }
                SelfUpdate::Downloading(_) => {
                    ui.label(RichText::new("Updating the launcher...").color(DIM));
                }
                SelfUpdate::Failed(e) => {
                    ui.label(RichText::new(format!("Launcher update failed: {e}")).color(BAD).small());
                }
                SelfUpdate::None => {}
            }
        });

        if let Some(p) = &s.progress {
            ui.add_space(4.0);
            let f = fraction(p.done, p.total);
            ui.add(egui::ProgressBar::new(f).fill(TEAL).text(format!("{:.0}%", f * 100.0)));
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{} / {}  ·  {}  ·  ETA {}  ·  {} seeds  ·  {} peers",
                    format_bytes(p.done),
                    format_bytes(p.total),
                    format_rate(p.bytes_per_sec),
                    format_eta(p.eta),
                    s.traffic.seeds,
                    s.traffic.peers
                ));
                if ui.small_button("Cancel").clicked() {
                    core.cancel();
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let busy = matches!(s.job, Job::Downloading(_) | Job::Installing(_) | Job::Publishing(_));
            let can_update = s.update_available && !busy && !s.launcher_too_old;
            let update = egui::Button::new(RichText::new("UPDATE").size(18.0).strong()).min_size(vec2(130.0, 52.0));
            if ui.add_enabled(can_update, update).clicked() {
                core.spawn_update();
            }
            let running = self.game.is_some();
            let label = if running { "RUNNING" } else { "PLAY" };
            let play = egui::Button::new(RichText::new(label).size(26.0).strong().color(Color32::WHITE))
                .fill(if running { DIM } else { ACCENT })
                .min_size(vec2((ui.available_width() - 8.0).max(160.0), 52.0));
            if ui.add_enabled(s.current.is_some() && !running, play).clicked() {
                match core.play() {
                    Ok(child) => self.game = Some(child),
                    Err(e) => self.notice = Some(format!("Could not start the game: {e:#}")),
                }
            }
        });
        if compact {
            return;
        }

        ui.add_space(8.0);
        let notes = if s.update_available { s.latest.as_ref() } else { s.current.as_ref().or(s.latest.as_ref()) };
        if let Some(n) = notes {
            card(ui, |ui| {
                ui.label(RichText::new(format!("RELEASE NOTES · {}", n.version)).small().color(DIM));
                egui::ScrollArea::vertical().id_salt("notes").max_height(110.0).show(ui, |ui| {
                    let text = if n.notes.is_empty() { "(no notes)" } else { n.notes.as_str() };
                    ui.label(text);
                });
                ui.label(RichText::new(format!("{} files · {}", n.files, format_bytes(n.size))).small().color(DIM));
            });
        }

        ui.add_space(6.0);
        let mut settings = s.settings.clone();
        ui.horizontal_wrapped(|ui| {
            if ui.checkbox(&mut settings.keep_sharing, "Keep sharing while open").changed() {
                let on = settings.keep_sharing;
                core.update_settings(|x| x.keep_sharing = on);
            }
            if settings.keep_sharing {
                ui.label(
                    RichText::new(format!(
                        "Up {} · {} sent this session · {} seeds · {} peers",
                        format_rate(s.traffic.up_rate),
                        format_bytes(s.traffic.uploaded),
                        s.traffic.seeds,
                        s.traffic.peers
                    ))
                    .color(DIM),
                );
            }
        });
        if ui.checkbox(&mut settings.auto_update, "Update automatically").changed() {
            let on = settings.auto_update;
            core.update_settings(|x| x.auto_update = on);
        }
        if s.settings.pinned {
            ui.label(RichText::new("Automatic updates are paused after a rollback; UPDATE resumes them.").color(DIM));
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("Install folder:").color(DIM));
            ui.monospace(s.install_dir.display().to_string());
            if ui.small_button("Open").clicked() {
                let _ = publish::open_folder(&s.install_dir);
            }
        });
        if let Some(prev) = &s.previous {
            let busy = !matches!(s.job, Job::Idle | Job::Failed(_));
            if ui.add_enabled(!busy, egui::Button::new(format!("Roll back to {prev}"))).clicked()
                && let Err(e) = self.rt.block_on(core.rollback())
            {
                self.notice = Some(format!("{e:#}"));
            }
        }
    }

    fn peers_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let Some(core) = self.core.clone() else { return };
        ui.horizontal(|ui| {
            ui.label("Your name:");
            let r = ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(160.0));
            if r.lost_focus() {
                let name: String = self.name.trim().chars().take(32).collect();
                if !name.is_empty() {
                    core.update_settings(|x| x.name = name);
                }
            }
            ui.label(RichText::new(format!("ID {}", &s.id[..10.min(s.id.len())])).monospace().color(DIM));
        });
        ui.label(
            RichText::new(format!(
                "Down {} · Up {} · {} received · {} sent this session · {} seeds · {} peers (release {})",
                format_rate(s.traffic.down_rate),
                format_rate(s.traffic.up_rate),
                format_bytes(s.traffic.downloaded),
                format_bytes(s.traffic.uploaded),
                s.traffic.seeds,
                s.traffic.peers,
                s.traffic.target.as_deref().unwrap_or("—")
            ))
            .color(DIM),
        );
        ui.separator();
        peer_grid(ui, &s.peers, s.traffic.target.as_deref());
    }

    fn publish_tab(&mut self, ui: &mut egui::Ui, snap: Option<&Snapshot>) {
        let work = self.work();
        let working = matches!(work, Work::Running(_));
        let repo = PathBuf::from(self.repo.trim());

        if self.release_secret.is_none() {
            card(ui, |ui| {
                ui.label(RichText::new("Publisher setup").size(18.0).strong());
                ui.label(
                    "This PC has no release key yet. The key signs every release; launchers built from this repo \
                     trust only releases signed with it. It stays in your user folder and never goes into the repo.",
                );
                ui.horizontal(|ui| {
                    ui.label("Repository:");
                    ui.add(egui::TextEdit::singleline(&mut self.repo).desired_width(360.0));
                });
                if ui.add(egui::Button::new(RichText::new("Create release key").strong()).fill(ACCENT)).clicked() {
                    self.create_key(&repo);
                }
            });
            return;
        }
        let secret = self.release_secret.clone().expect("checked");
        let Some(core) = self.core.clone() else {
            ui.label("The network is not running.");
            return;
        };

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Release key").color(DIM));
                ui.monospace(secret.public().fmt_short().to_string());
                ui.label(RichText::new(self.paths.release_key_file().display().to_string()).small().color(DIM));
            });
            ui.horizontal(|ui| {
                ui.label("Repository:");
                let r = ui.add(egui::TextEdit::singleline(&mut self.repo).desired_width(380.0));
                if r.lost_focus() {
                    let path = PathBuf::from(self.repo.trim());
                    core.update_settings(|x| x.repo_path = Some(path));
                }
            });
            if let Some(s) = snap {
                let known: Vec<Version> = s
                    .installed
                    .iter()
                    .chain(s.latest.as_ref().map(|l| &l.version))
                    .filter_map(|v| Version::parse(v))
                    .collect();
                if !self.version_edited || self.version.is_empty() {
                    self.version = next_version(&known).to_string();
                }
            }
            ui.horizontal(|ui| {
                ui.label("Next version:");
                if ui.add(egui::TextEdit::singleline(&mut self.version).desired_width(90.0)).changed() {
                    self.version_edited = true;
                }
                if Version::parse(&self.version).is_none() {
                    ui.label(RichText::new("use numbers like 0.1.4").color(BAD));
                }
            });
            ui.label("Release notes:");
            ui.add(egui::TextEdit::multiline(&mut self.notes).desired_rows(4).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                let ok = !working && Version::parse(&self.version).is_some();
                let button =
                    egui::Button::new(RichText::new("BUILD & PUBLISH").size(17.0).strong().color(Color32::WHITE))
                        .fill(ACCENT)
                        .min_size(vec2(200.0, 40.0));
                if ui.add_enabled(ok, button).clicked() {
                    self.build_and_publish(core.clone(), repo.clone());
                }
                let friend = egui::Button::new("Build friend launcher").min_size(vec2(170.0, 40.0));
                if ui.add_enabled(!working, friend).clicked() {
                    self.build_friend_launcher(core.clone(), repo.clone(), &secret);
                }
            });
            match &work {
                Work::Idle => {}
                Work::Running(w) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(w).color(TEAL));
                    });
                }
                Work::Done(w) => {
                    ui.label(RichText::new(w).color(TEAL));
                }
                Work::Failed(w) => {
                    ui.label(RichText::new(w).color(BAD));
                }
            }
            // The zip built this session, else one built earlier (it stays in the repo's dist folder), so its path
            // keeps showing for the next friend.
            let zip = self.friend_zip.lock().ok().and_then(|z| z.clone()).or_else(|| {
                let built = repo.join("dist").join("SHARDLINE-Launcher.zip");
                built.is_file().then_some(built)
            });
            if let Some(zip) = zip {
                ui.horizontal(|ui| {
                    ui.label("Friend launcher (send once to each new friend):");
                    ui.monospace(zip.display().to_string());
                    if ui.small_button("Open folder").clicked() {
                        let _ = publish::open_folder(zip.parent().unwrap_or(Path::new(".")));
                    }
                    if ui.small_button("Copy path").clicked() {
                        ui.ctx().copy_text(zip.display().to_string());
                    }
                });
            }
        });

        if let Some(s) = snap {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Seeding {} · Up {} · {} sent this session · {} seeds · {} peers",
                    s.traffic.target.as_deref().unwrap_or("—"),
                    format_rate(s.traffic.up_rate),
                    format_bytes(s.traffic.uploaded),
                    s.traffic.seeds,
                    s.traffic.peers
                ))
                .color(DIM),
            );
            peer_grid(ui, &s.peers, s.traffic.target.as_deref());
            ui.add_space(4.0);
            ui.label(RichText::new("LOG").small().color(DIM));
            egui::ScrollArea::vertical().id_salt("publog").stick_to_bottom(true).max_height(150.0).show(ui, |ui| {
                for line in s.log.iter().rev().take(200).rev() {
                    ui.label(RichText::new(line).monospace().size(11.0));
                }
            });
        }
    }

    fn create_key(&mut self, repo: &Path) {
        let Some(identity) = self.identity.clone() else { return };
        if let Err(e) = publish::workspace_dir(repo) {
            self.notice = Some(format!("{e:#}"));
            return;
        }
        let key = match create_release_key(&self.paths.release_key_file()) {
            Ok(k) => k,
            Err(e) => {
                self.notice = Some(format!("{e:#}"));
                return;
            }
        };
        let written = publish::write_identity(repo, &key.public(), identity.public());
        self.release_secret = Some(key);
        if let Some(core) = self.core.take() {
            self.rt.block_on(core.shutdown());
        }
        self.start_core();
        if let Some(core) = &self.core {
            core.update_settings(|x| x.repo_path = Some(repo.to_path_buf()));
        }
        self.notice = Some(match written {
            Ok(_) => format!(
                "Release key created. Commit {} (release_pubkey and bootstrap_peers), and back up {} somewhere safe: \
                 without it you cannot publish releases your friends' launchers accept.",
                publish::identity_dir(repo).display(),
                self.paths.release_key_file().display()
            ),
            Err(e) => format!("Release key created, but writing the identity files into the repo failed: {e:#}"),
        });
    }

    fn build_and_publish(&mut self, core: Core, repo: PathBuf) {
        let version = self.version.trim().to_string();
        let notes = self.notes.clone();
        let own_exe = self.own_exe.clone();
        let from_target = self.running_from_target();
        let work = self.work.clone();
        let handle = self.rt.handle().clone();
        Self::set_work(&work, Work::Running(format!("Building {version} (cargo build --release)...")));
        core.update_settings(|x| x.repo_path = Some(repo.clone()));
        self.version_edited = false;
        std::thread::spawn(move || {
            let log = |line: String| core.log(line);
            let result = (|| -> anyhow::Result<String> {
                let exes = publish::cargo_build(&repo, &["val_etf"], &log)?;
                let game_exe =
                    exes.get("val_etf").cloned().ok_or_else(|| anyhow::anyhow!("cargo built no val_etf exe"))?;
                // Built on its own, exactly like "Build friend launcher", so the bytes match the friend zip.
                // A launcher started from target/ can't be rebuilt while it runs; ship the running copy then.
                let launcher_exe = if from_target {
                    own_exe
                } else {
                    publish::cargo_build(&repo, &["vetf_launcher"], &log)?.get(LAUNCHER_TARGET).cloned()
                };
                let git_commit = publish::git_commit(&repo);
                Self::set_work(&work, Work::Running(format!("Hashing, signing and seeding {version}...")));
                let m = handle.block_on(core.publish(PublishRequest {
                    version: version.clone(),
                    notes,
                    git_commit,
                    game_exe,
                    assets_dir: repo.join("game").join("assets"),
                    launcher_exe,
                }))?;
                Ok(format!(
                    "Published {} ({} files, {}). Leave the launcher open so friends can download it.",
                    m.version,
                    m.manifest.files.len(),
                    format_bytes(m.total_size())
                ))
            })();
            match result {
                Ok(msg) => Self::set_work(&work, Work::Done(msg)),
                Err(e) => {
                    core.log(format!("Publish failed: {e:#}"));
                    Self::set_work(&work, Work::Failed(format!("Publish failed: {e:#}")));
                }
            }
        });
        self.notes.clear();
    }

    fn build_friend_launcher(&mut self, core: Core, repo: PathBuf, secret: &SecretKey) {
        if self.running_from_target() {
            self.notice = Some(
                "This launcher runs from cargo's target folder, so cargo can't rebuild it. Start the publisher with \
                 \"Launcher - publisher.cmd\" in the repo's main folder (it runs a copy)."
                    .into(),
            );
            return;
        }
        let Some(identity) = self.identity.clone() else { return };
        let pubkey = secret.public();
        let name = self.name.clone();
        let work = self.work.clone();
        let zip_slot = self.friend_zip.clone();
        Self::set_work(&work, Work::Running("Building the friend launcher (cargo build --release)...".into()));
        std::thread::spawn(move || {
            let log = |line: String| core.log(line);
            let result = (|| -> anyhow::Result<PathBuf> {
                let changed = publish::write_identity(&repo, &pubkey, identity.public())?;
                for f in &changed {
                    log(format!("Updated {} (commit it).", f.display()));
                }
                let exes = publish::cargo_build(&repo, &["vetf_launcher"], &log)?;
                let exe =
                    exes.get(LAUNCHER_TARGET).cloned().ok_or_else(|| anyhow::anyhow!("cargo built no launcher exe"))?;
                let id = embedded::find_marker(&std::fs::read(&exe)?)
                    .ok_or_else(|| anyhow::anyhow!("the built launcher has no identity marker"))?;
                anyhow::ensure!(
                    id.release_pubkey == Some(pubkey),
                    "the built launcher does not embed your release key"
                );
                anyhow::ensure!(
                    id.bootstrap.contains(&identity.public()),
                    "the built launcher does not know your launcher's id"
                );
                let out = repo.join("dist").join("SHARDLINE-Launcher.zip");
                publish::friend_zip(&exe, &out, &name)?;
                log(format!("Friend launcher ready: {}", out.display()));
                Ok(out)
            })();
            match result {
                Ok(out) => {
                    if let Ok(mut z) = zip_slot.lock() {
                        *z = Some(out.clone());
                    }
                    Self::set_work(
                        &work,
                        Work::Done(format!("Friend launcher ready: {}. Send it to each friend once.", out.display())),
                    );
                }
                Err(e) => {
                    core.log(format!("Building the friend launcher failed: {e:#}"));
                    Self::set_work(&work, Work::Failed(format!("Building the friend launcher failed: {e:#}")));
                }
            }
        });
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
}

/// Window options: a compact window that can shrink to the status essentials.
pub fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SHARD/LINE Launcher")
            .with_inner_size(Vec2::new(820.0, 640.0))
            .with_min_inner_size(Vec2::new(420.0, 300.0)),
        ..Default::default()
    }
}
