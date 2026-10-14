//! Installing the launcher on this PC (DIRECTION_LOG 39): the INSTALL dialog the first time it runs from anywhere
//! else (a download, the unzipped friend zip), the install row in PLAY's "This PC" card (CREATE SHORTCUTS,
//! UNINSTALL), and the publisher's shortcuts. The work itself is `vetf_launcher::setup`.

use super::game_folder::GameFolderUi;
use super::theme::*;
use eframe::egui::{self, Color32, vec2};
use std::path::{Path, PathBuf};
use vetf_launcher::account::display_path;
use vetf_launcher::core::{Core, Snapshot};
use vetf_launcher::settings::Paths;
use vetf_launcher::setup::{self, Places};

/// Which copy of the launcher is running.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Running {
    /// The installed copy (`%LOCALAPPDATA%\SHARDLINE\launcher`).
    Installed,
    /// A copy anywhere else (Downloads, the unzipped zip): INSTALL is offered.
    Elsewhere,
    /// The publisher's copy (`%LOCALAPPDATA%\SHARDLINE\publisher`).
    Publisher,
    /// A developer build in cargo's `target` folder, or unknown.
    Dev,
}

pub struct InstallUi {
    friend: Places,
    publisher: Places,
    own_exe: Option<PathBuf>,
    running: Running,
    /// The INSTALL dialog is open.
    pub open: bool,
    desktop: bool,
    confirm_uninstall: bool,
    note: Option<(String, Color32)>,
    /// Close the launcher (the installed copy was started, or it was uninstalled).
    pub close: bool,
    demo: bool,
}

fn classify(exe: Option<&Path>, friend: &Places, publisher: &Places) -> Running {
    match exe {
        None => Running::Dev,
        Some(e) if vetf_launcher::selfupdate::is_dev_build(e) => Running::Dev,
        Some(e) if setup::is_installed_copy(e, publisher) => Running::Publisher,
        Some(e) if setup::is_installed_copy(e, friend) => Running::Installed,
        Some(_) => Running::Elsewhere,
    }
}

impl InstallUi {
    /// `offer`: the settings still offer INSTALL; `publisher`: this PC has the release key.
    pub fn new(paths: &Paths, own_exe: Option<PathBuf>, offer: bool, publisher: bool) -> InstallUi {
        let (friend, publisher_places) = (Places::friend(paths), Places::publisher());
        let running = classify(own_exe.as_deref(), &friend, &publisher_places);
        InstallUi {
            open: offer && running == Running::Elsewhere && !publisher,
            friend,
            publisher: publisher_places,
            own_exe,
            running,
            desktop: true,
            confirm_uninstall: false,
            note: None,
            close: false,
            demo: false,
        }
    }

    /// The screenshots: an installed copy (variant 0) or the first-run dialog (1). Nothing is read or written.
    pub fn demo(paths: &Paths) -> InstallUi {
        let mut ui = InstallUi::new(paths, None, false, false);
        ui.demo = true;
        ui.running = Running::Installed;
        ui
    }

    pub fn demo_variant(&mut self, variant: u8) {
        self.open = variant == 1;
        self.running = if variant == 1 { Running::Elsewhere } else { Running::Installed };
    }

    fn restart_installed(&mut self) {
        let args: Vec<String> = std::env::args().skip(1).collect();
        match std::process::Command::new(self.friend.exe()).args(&args).spawn() {
            Ok(_) => self.close = true,
            Err(e) => self.note = Some((format!("Installed, but it did not start: {e}"), BAD)),
        }
    }

    /// The INSTALL dialog over everything.
    pub fn dialog(
        &mut self,
        ctx: &egui::Context,
        core: Option<&Core>,
        folder: &mut GameFolderUi,
        snap: Option<&Snapshot>,
    ) {
        if !self.open {
            return;
        }
        let frame = egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0, LINE_STRONG))
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::same(26));
        let already = !self.demo && setup::is_installed(&self.friend);
        egui::Modal::new(egui::Id::new("install")).frame(frame).backdrop_color(Color32::from_black_alpha(170)).show(
            ctx,
            |ui| {
                ui.set_width(480.0);
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(26.0, 32.0), egui::Sense::hover());
                    paint_mark(ui.painter(), mark);
                    ui.add_space(6.0);
                    ui.label(text("Install SHARD/LINE on this PC?", bold(20.0), TEXT));
                });
                ui.add_space(8.0);
                if already {
                    ui.label(text(
                        "SHARD/LINE is already installed on this PC. Open that launcher (it is the one that updates \
                         itself and your Start Menu points to), or run this copy once.",
                        body(13.5),
                        TEXT_2,
                    ));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if button(ui, "OPEN THE INSTALLED LAUNCHER", Kind::Primary, vec2(230.0, 38.0), true).clicked() {
                            self.restart_installed();
                        }
                        if button(ui, "RUN THIS COPY", Kind::Ghost, vec2(130.0, 38.0), true).clicked() {
                            self.open = false;
                        }
                    });
                } else {
                    ui.label(text(
                        format!(
                            "The launcher copies itself to {} and adds SHARD/LINE to your Start Menu. It keeps \
                             itself up to date there. Only for you: no admin rights, nothing machine-wide.",
                            display_path(&self.friend.dir)
                        ),
                        body(13.5),
                        TEXT_2,
                    ));
                    ui.add_space(12.0);
                    folder.dialog_row(ui, snap);
                    ui.add_space(10.0);
                    switch(ui, &mut self.desktop, "Also put a shortcut on the Desktop");
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let ready = !folder.busy();
                        if button(ui, "INSTALL", Kind::Primary, vec2(140.0, 40.0), ready).clicked() && !self.demo {
                            folder.confirm();
                            match self.own_exe.as_deref().map(|e| setup::install(e, &self.friend, self.desktop)) {
                                Some(Ok(_)) => self.restart_installed(),
                                Some(Err(e)) => self.note = Some((format!("Not installed: {e:#}"), BAD)),
                                None => self.note = Some(("This launcher can't find its own file.".into(), BAD)),
                            }
                        }
                        if button(ui, "RUN WITHOUT INSTALLING", Kind::Ghost, vec2(190.0, 40.0), ready).clicked() {
                            self.open = false;
                            if !self.demo {
                                folder.confirm();
                            }
                            if let Some(core) = core {
                                core.update_settings(|s| s.install_offer = false);
                            }
                        }
                    });
                    ui.label(text("You can install later from PLAY > This PC.", body(12.0), TEXT_3));
                }
                if let Some((note, color)) = &self.note {
                    ui.add_space(6.0);
                    ui.label(text(note, body(12.5), *color));
                }
            },
        );
    }

    /// The install row in PLAY's "This PC" card.
    pub fn row(&mut self, ui: &mut egui::Ui) {
        match self.running {
            Running::Installed => {
                let links = [self.friend.start_menu_link(), self.friend.desktop_link()];
                let has = |l: &Option<PathBuf>| self.demo || l.as_ref().is_some_and(|p| p.is_file());
                let (menu, desk) = (has(&links[0]), has(&links[1]));
                ui.horizontal(|ui| {
                    dot(ui, TEAL);
                    ui.label(text("Installed", semibold(13.0), TEXT));
                    ui.add_space(6.0);
                    ui.label(text("Start Menu", body(12.5), TEXT_3));
                    check(ui, menu, TEAL);
                    ui.label(text("Desktop", body(12.5), TEXT_3));
                    check(ui, desk, TEAL);
                });
                if self.confirm_uninstall {
                    ui.label(text(
                        "Removes the Start Menu and Desktop shortcuts and the installed launcher, then closes it. \
                         Your game and your account stay: ACCOUNT > Delete my data removes those.",
                        body(12.5),
                        TEXT_2,
                    ));
                    ui.horizontal(|ui| {
                        if button(ui, "UNINSTALL", Kind::Danger, vec2(110.0, 30.0), true).clicked() && !self.demo {
                            match setup::uninstall(&self.friend, self.own_exe.as_deref()) {
                                Ok(_) => self.close = true,
                                Err(e) => self.note = Some((format!("Not uninstalled: {e:#}"), BAD)),
                            }
                        }
                        if button(ui, "KEEP IT", Kind::Ghost, vec2(80.0, 30.0), true).clicked() {
                            self.confirm_uninstall = false;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        if button(ui, "CREATE SHORTCUTS", Kind::Ghost, vec2(140.0, 26.0), true).clicked() && !self.demo
                        {
                            let exe = self.friend.exe();
                            self.note = Some(match setup::create_shortcuts(&exe, &self.friend, true) {
                                Ok(made) => (format!("Shortcuts made: {}.", names(&made)), TEAL),
                                Err(e) => (format!("No shortcuts: {e:#}"), BAD),
                            });
                        }
                        if button(ui, "UNINSTALL…", Kind::Ghost, vec2(110.0, 26.0), true).clicked() {
                            self.confirm_uninstall = true;
                        }
                    });
                }
            }
            Running::Elsewhere => {
                let place = match &self.own_exe {
                    _ if self.demo => r"%USERPROFILE%\Downloads\SHARDLINE".to_string(),
                    Some(exe) => exe.parent().map(display_path).unwrap_or_default(),
                    None => String::new(),
                };
                ui.horizontal(|ui| {
                    dot(ui, WARN);
                    ui.label(text("Not installed", semibold(13.0), TEXT));
                    ui.label(text(format!("running from {place}"), body(12.0), TEXT_3));
                });
                if button(ui, "INSTALL…", Kind::Secondary, vec2(110.0, 28.0), true).clicked() {
                    self.open = true;
                }
            }
            Running::Publisher | Running::Dev => {}
        }
        if let Some((note, color)) = &self.note {
            ui.label(text(note, body(12.0), *color));
        }
    }

    /// PUBLISH's "Create shortcuts": the publisher's Desktop and Start Menu shortcuts (`--publisher`), to the copy in
    /// `%LOCALAPPDATA%\SHARDLINE\publisher` (else this launcher).
    pub fn publisher_shortcuts(&mut self) -> Result<String, String> {
        if self.demo {
            return Ok("Shortcuts made.".into());
        }
        let exe =
            if self.publisher.exe().is_file() { self.publisher.exe() } else { self.own_exe.clone().ok_or("no exe")? };
        match setup::create_shortcuts(&exe, &self.publisher, true) {
            Ok(made) => {
                Ok(format!("Shortcuts made: {} (they start {} --publisher).", names(&made), display_path(&exe)))
            }
            Err(e) => Err(format!("No shortcuts: {e:#}")),
        }
    }
}

/// "Start Menu, Desktop" for the shortcut files made.
fn names(links: &[PathBuf]) -> String {
    let desktop = setup::desktop_dir();
    links
        .iter()
        .map(|l| if desktop.as_ref().is_some_and(|d| l.starts_with(d)) { "Desktop" } else { "Start Menu" })
        .collect::<Vec<_>>()
        .join(", ")
}
