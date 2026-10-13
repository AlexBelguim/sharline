//! PUBLISH (the publisher's PC only): the release key, BUILD & PUBLISH, Build friend launcher, and the friend zip's
//! path card with OPEN FOLDER and COPY PATH.

use super::theme::*;
use super::{App, Work, WorkSlot, get_work, set_work};
use eframe::egui::{self, Align, Layout, vec2};
use iroh::SecretKey;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use vetf_launcher::core::{Core, PublishRequest, Snapshot};
use vetf_launcher::embedded;
use vetf_launcher::publish::{self, LAUNCHER_TARGET};
use vetf_launcher::rates::{format_bytes, format_rate};
use vetf_launcher::settings::create_release_key;
use vetf_launcher::version::{Version, next_version};

pub struct PublishPage {
    pub repo: String,
    version: String,
    version_edited: bool,
    notes: String,
    work: WorkSlot,
    friend_zip: Arc<Mutex<Option<PathBuf>>>,
    /// What "Create shortcuts" did.
    shortcuts: Option<(String, eframe::egui::Color32)>,
}

impl PublishPage {
    pub fn new(repo: String) -> Self {
        Self {
            repo,
            version: String::new(),
            version_edited: false,
            notes: String::new(),
            work: Arc::new(Mutex::new(Work::Idle)),
            friend_zip: Arc::new(Mutex::new(None)),
            shortcuts: None,
        }
    }
}

impl App {
    pub(super) fn publish_page(&mut self, ui: &mut egui::Ui, snap: Option<&Snapshot>) {
        let work = get_work(&self.publish.work);
        let working = matches!(work, Work::Running(_));
        let repo = PathBuf::from(self.publish.repo.trim());
        ui.label(text("Publish", black(26.0), TEXT));
        ui.label(text(
            "Build the game, sign it with your release key, and share it with every launcher.",
            body(13.5),
            TEXT_2,
        ));
        ui.add_space(10.0);

        if self.release_secret.is_none() && self.shots.is_none() {
            card(ui, |ui| {
                ui.label(kicker("Publisher setup"));
                ui.label(text(
                    "This PC has no release key yet. The key signs every release; launchers built from this repo trust \
                     only releases signed with it. It stays in your user folder and never goes into the repo.",
                    body(13.5),
                    TEXT_2,
                ));
                ui.horizontal(|ui| {
                    ui.label(text("Repository", body(13.0), TEXT_3));
                    ui.add(egui::TextEdit::singleline(&mut self.publish.repo).desired_width(380.0));
                });
                if button(ui, "CREATE RELEASE KEY", Kind::Primary, vec2(190.0, 38.0), true).clicked() {
                    self.create_key(&repo);
                }
            });
            return;
        }
        let secret = self.release_secret.clone();
        let core = self.core.clone();

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(kicker("Release key"));
                let short = secret.as_ref().map_or("2f9c41d0a7".to_string(), |s| s.public().fmt_short().to_string());
                ui.label(text(short, mono(12.0), TEXT_2));
                let file = vetf_launcher::account::display_path(&self.paths.release_key_file());
                ui.label(text(file, body(11.5), TEXT_3));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_sized([96.0, 20.0], egui::Label::new(text("Repository", body(13.0), TEXT_3)));
                let r = ui.add(egui::TextEdit::singleline(&mut self.publish.repo).desired_width(420.0));
                if r.lost_focus()
                    && let Some(core) = &core
                {
                    let path = PathBuf::from(self.publish.repo.trim());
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
                if !self.publish.version_edited || self.publish.version.is_empty() {
                    self.publish.version = next_version(&known).to_string();
                }
            }
            ui.horizontal(|ui| {
                ui.add_sized([96.0, 20.0], egui::Label::new(text("Next version", body(13.0), TEXT_3)));
                if ui.add(egui::TextEdit::singleline(&mut self.publish.version).desired_width(90.0)).changed() {
                    self.publish.version_edited = true;
                }
                if Version::parse(&self.publish.version).is_none() {
                    ui.label(text("use numbers like 0.1.4", body(12.0), BAD));
                }
            });
            ui.label(text(
                "Release notes (players see them on PLAY and NEWS; start a line with - for a bullet)",
                body(13.0),
                TEXT_3,
            ));
            ui.add(egui::TextEdit::multiline(&mut self.publish.notes).desired_rows(4).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let demo = self.shots.is_some();
                let ok = !working && Version::parse(&self.publish.version).is_some() && (core.is_some() || demo);
                if button(ui, "BUILD & PUBLISH", Kind::Primary, vec2(200.0, 42.0), ok).clicked()
                    && let Some(core) = core.clone()
                {
                    self.build_and_publish(core, repo.clone());
                }
                let can_zip = !working && ((core.is_some() && secret.is_some()) || demo);
                if button(ui, "BUILD FRIEND LAUNCHER", Kind::Secondary, vec2(200.0, 42.0), can_zip).clicked()
                    && let (Some(core), Some(secret)) = (core.clone(), secret.clone())
                {
                    self.build_friend_launcher(core, repo.clone(), &secret);
                }
            });
            ui.horizontal(|ui| {
                ui.label(text("Desktop and Start Menu shortcut to this launcher (--publisher)", body(12.5), TEXT_3));
                if button(ui, "CREATE SHORTCUTS", Kind::Ghost, vec2(140.0, 28.0), !working).clicked() {
                    self.publish.shortcuts = Some(match self.setup.publisher_shortcuts() {
                        Ok(m) => (m, TEAL),
                        Err(e) => (e, BAD),
                    });
                }
            });
            if let Some((note, color)) = &self.publish.shortcuts {
                ui.label(text(note, body(12.0), *color));
            }
            match &work {
                Work::Idle => {}
                Work::Running(w) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(text(w, body(13.0), EMBER));
                    });
                }
                Work::Done(w) => status_line(ui, w, TEAL),
                Work::Failed(w) => status_line(ui, w, BAD),
            }
        });

        // The zip built this session, else one built earlier (it stays in the repo's dist folder), so its path keeps
        // showing for the next friend.
        let zip = self.publish.friend_zip.lock().ok().and_then(|z| z.clone()).or_else(|| {
            let built = repo.join("dist").join("SHARDLINE-Launcher.zip");
            (built.is_file() || self.shots.is_some()).then_some(built)
        });
        if let Some(zip) = zip {
            ui.add_space(12.0);
            card(ui, |ui| {
                ui.label(kicker("Friend launcher"));
                ui.label(text(
                    "Send this zip once to each new friend; their launcher keeps itself up to date after that.",
                    body(13.0),
                    TEXT_2,
                ));
                egui::Frame::new()
                    .fill(FIELD)
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(text(zip.display().to_string(), mono(12.0), TEXT)).wrap());
                    });
                ui.horizontal(|ui| {
                    if button(ui, "OPEN FOLDER", Kind::Secondary, vec2(110.0, 30.0), true).clicked() {
                        let _ = publish::open_folder(zip.parent().unwrap_or(Path::new(".")));
                    }
                    if button(ui, "COPY PATH", Kind::Secondary, vec2(100.0, 30.0), true).clicked() {
                        ui.ctx().copy_text(zip.display().to_string());
                    }
                });
            });
        }

        if let Some(s) = snap {
            ui.add_space(12.0);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(kicker("Seeding"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(text(
                            format!(
                                "{} · up {} · {} sent · {} seeds · {} peers",
                                s.traffic.target.as_deref().unwrap_or("—"),
                                format_rate(s.traffic.up_rate),
                                format_bytes(s.traffic.uploaded),
                                s.traffic.seeds,
                                s.traffic.peers
                            ),
                            body(12.0),
                            TEXT_3,
                        ));
                    });
                });
                super::pages::peer_table(ui, &s.peers, s.traffic.target.as_deref());
            });
            ui.add_space(12.0);
            card_with(ui, FIELD, LINE, |ui| {
                ui.label(kicker("Log"));
                egui::ScrollArea::vertical().id_salt("publog").stick_to_bottom(true).max_height(170.0).show(ui, |ui| {
                    for line in s.log.iter().rev().take(200).rev() {
                        ui.label(text(line, mono(11.0), TEXT_2));
                    }
                });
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
        let version = self.publish.version.trim().to_string();
        let notes = self.publish.notes.clone();
        let own_exe = self.own_exe.clone();
        let from_target = self.running_from_target();
        let work = self.publish.work.clone();
        let handle = self.rt.handle().clone();
        set_work(&work, Work::Running(format!("Building {version} (cargo build --release)…")));
        core.update_settings(|x| x.repo_path = Some(repo.clone()));
        self.publish.version_edited = false;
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
                set_work(&work, Work::Running(format!("Hashing, signing and seeding {version}…")));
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
                Ok(msg) => set_work(&work, Work::Done(msg)),
                Err(e) => {
                    core.log(format!("Publish failed: {e:#}"));
                    set_work(&work, Work::Failed(format!("Publish failed: {e:#}")));
                }
            }
        });
        self.publish.notes.clear();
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
        let work = self.publish.work.clone();
        let zip_slot = self.publish.friend_zip.clone();
        set_work(&work, Work::Running("Building the friend launcher (cargo build --release)…".into()));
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
                    set_work(
                        &work,
                        Work::Done(format!("Friend launcher ready: {}. Send it to each friend once.", out.display())),
                    );
                }
                Err(e) => {
                    core.log(format!("Building the friend launcher failed: {e:#}"));
                    set_work(&work, Work::Failed(format!("Building the friend launcher failed: {e:#}")));
                }
            }
        });
    }
}
