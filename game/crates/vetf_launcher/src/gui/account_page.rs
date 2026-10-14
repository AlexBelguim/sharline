//! ACCOUNT (`design/systems/ACCOUNTS.md`, DIRECTION_LOG 39): who you are (name, player ID, where you are signed in),
//! moving the account to another PC (pairing code, backup file), every piece of your data (stored here, shared, not
//! collected), and deleting it. The slow work runs on the launcher's runtime; the page shows its progress.

use super::theme::*;
use super::{Work, WorkSlot, get_work, set_work};
use eframe::egui::{self, Align, Color32, Layout, vec2};
use iroh::{Endpoint, SecretKey};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vetf_account::backup::KdfParams;
use vetf_account::beacon::Beacon;
use vetf_account::catalog::{Entry, Folder};
use vetf_account::net::Net;
use vetf_account::transfer::{self, PairingCode};
use vetf_account::wipe::WipePlan;
use vetf_account::{AccountState, DeviceId, SignIn, SignedOut, keys};
use vetf_launcher::account::{self as acct, NOT_COLLECTED, Places, SHARED, View};
use vetf_launcher::core::{Core, NetworkMode};
use vetf_launcher::rates::format_bytes;

pub struct AccountPage {
    places: Places,
    demo: bool,
    view: Option<View>,
    loaded: Option<Instant>,
    name_edit: Option<String>,
    name_note: Option<(String, Color32)>,
    /// The running account task (sending, receiving, export, import, sign-in, delete).
    op: WorkSlot,
    task: Option<tokio::task::JoinHandle<()>>,
    /// While SEND waits: the code and when it was made.
    send_code: Option<(String, Instant)>,
    /// SEND's endpoint is reachable through a relay: the code is worth typing now.
    send_ready: Arc<AtomicBool>,
    receive_code: String,
    replace_ok: bool,
    export_open: bool,
    export_pw: String,
    export_pw2: String,
    export_dir: String,
    exported: Arc<Mutex<Option<PathBuf>>>,
    import_open: bool,
    import_path: String,
    import_pw: String,
    delete_open: bool,
    delete_typed: String,
    delete_plan: Option<WipePlan>,
    /// Delete my data also removes the installed game.
    delete_game: bool,
    deleted: Arc<Mutex<Option<String>>>,
    viewing: Option<(String, String)>,
    /// Screenshots: the part of the page to scroll to.
    focus: Focus,
    viewer_rect: Option<egui::Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Top,
    Move,
    Data,
    Delete,
}

impl AccountPage {
    /// The game moved (PLAY > This PC > MOVE): "Delete my data" and the file list follow it.
    pub fn set_game_dir(&mut self, dir: &std::path::Path) {
        if !self.demo && self.places.install != dir {
            self.places.install = dir.to_path_buf();
        }
    }

    pub fn new(places: Places) -> Self {
        Self {
            places,
            demo: false,
            view: None,
            loaded: None,
            name_edit: None,
            name_note: None,
            op: Arc::new(Mutex::new(Work::Idle)),
            task: None,
            send_code: None,
            send_ready: Arc::new(AtomicBool::new(false)),
            receive_code: String::new(),
            replace_ok: false,
            export_open: false,
            export_pw: String::new(),
            export_pw2: String::new(),
            export_dir: acct::display_path(&acct::default_backup_dir()),
            exported: Arc::new(Mutex::new(None)),
            import_open: false,
            import_path: String::new(),
            import_pw: String::new(),
            delete_open: false,
            delete_typed: String::new(),
            delete_plan: None,
            delete_game: false,
            deleted: Arc::new(Mutex::new(None)),
            viewing: None,
            focus: Focus::Top,
            viewer_rect: None,
        }
    }

    /// Made-up data for the screenshots: nothing on disk is read or written.
    pub fn demo() -> Self {
        let places = Places {
            game_config: PathBuf::from(r"C:\Users\you\AppData\Roaming\shardline"),
            launcher_data: PathBuf::from(r"C:\Users\you\AppData\Roaming\SHARDLINE\launcher"),
            install: PathBuf::from(r"C:\Users\you\AppData\Local\SHARDLINE"),
        };
        let mut page = Self::new(places);
        page.demo = true;
        page.export_dir = r"C:\Users\you\Documents".into();
        page.view = Some(super::demo::account_view());
        page
    }

    /// The screenshots' variants of the page.
    pub fn demo_variant(&mut self, variant: u8) {
        self.send_code = None;
        self.delete_open = false;
        self.viewing = None;
        self.export_open = false;
        self.focus = Focus::Top;
        set_work(&self.op, Work::Idle);
        let mut view = super::demo::account_view();
        match variant {
            5 => {
                self.focus = Focus::Move;
                self.export_open = true;
                self.export_pw = "correct horse".into();
                self.export_pw2 = "correct horse".into();
                set_work(
                    &self.op,
                    Work::Done(
                        r"Backup saved: %USERPROFILE%\Documents\SHARDLINE-backup-SLF-Q2W8-2026-10-13.slbackup".into(),
                    ),
                );
            }
            1 => {
                self.send_code = Some(("K7Q2-M9XD-4RPA".into(), Instant::now()));
                self.send_ready.store(true, Ordering::Relaxed);
                set_work(&self.op, Work::Running("Waiting for the other PC… type the code there (RECEIVE).".into()));
            }
            2 => {
                self.focus = Focus::Delete;
                self.delete_open = true;
                self.delete_typed = "DELETE".into();
                self.delete_plan = Some(super::demo::wipe_plan(&self.places));
            }
            3 => {
                let key = SecretKey::from_bytes(&[7; 32]);
                let other = SignIn::new(
                    &key,
                    DeviceId([0x91, 0xC0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
                    2,
                    vetf_account::now_ms() - 600_000,
                );
                view.state.hear(
                    &other,
                    key.public().as_bytes(),
                    DeviceId([0x4F, 0x2A, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
                    vetf_account::now_ms() - 540_000,
                );
            }
            4 => {
                self.focus = Focus::Data;
                self.viewing = Some(("friends.ron".into(), super::demo::FRIENDS_RON.into()));
            }
            _ => {}
        }
        self.view = Some(view);
    }

    fn reload(&mut self) {
        if self.demo {
            return;
        }
        self.view = Some(View::load(&self.places));
        self.loaded = Some(Instant::now());
    }

    /// Keep the view fresh (files change when the game runs), and take a backup file dropped on the window.
    /// True: show the ACCOUNT page.
    pub fn tick(&mut self, ctx: &egui::Context) -> bool {
        if self.loaded.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            self.reload();
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if let Some(file) =
            dropped.into_iter().find(|p| p.extension().is_some_and(|e| e == vetf_account::backup::EXTENSION))
        {
            self.import_open = true;
            self.import_path = file.display().to_string();
            return true;
        }
        if self.task.as_ref().is_some_and(|t| t.is_finished()) {
            self.task = None;
            self.send_code = None;
            self.loaded = None;
        }
        false
    }

    /// The account in the header: a small avatar, the name and the short ID. Click: ACCOUNT.
    pub fn chip(&mut self, ui: &mut egui::Ui, page: &mut super::Page) {
        let Some(v) = &self.view else { return };
        let (dot_color, short) = match (&v.account, &v.state.signed_out) {
            (None, _) => (TEXT_3, "no account yet".to_string()),
            (Some(_), Some(_)) => (WARN, v.short_id().unwrap_or_default()),
            (Some(_), None) => (TEAL, v.short_id().unwrap_or_default()),
        };
        let name = v.name.clone();
        let resp = ui
            .scope(|ui| {
                let galley = ui.ctx().fonts_mut(|f| f.layout_no_wrap(name.clone(), semibold(13.0), TEXT));
                let sub = ui.ctx().fonts_mut(|f| f.layout_no_wrap(short.clone(), mono(10.5), TEXT_3));
                let w = 34.0 + galley.size().x.max(sub.size().x) + 22.0;
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), egui::Sense::click());
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(rect, egui::CornerRadius::same(8), SURFACE);
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let c = egui::pos2(rect.min.x + 18.0, rect.center().y);
                avatar(p, c, 13.0, &name);
                p.circle_filled(c + vec2(10.0, 9.0), 4.0, dot_color);
                p.circle_stroke(c + vec2(10.0, 9.0), 4.5, egui::Stroke::new(1.5, RAIL));
                p.galley(egui::pos2(rect.min.x + 38.0, rect.center().y - galley.size().y + 1.0), galley, TEXT);
                p.galley(egui::pos2(rect.min.x + 38.0, rect.center().y + 1.0), sub, TEXT_3);
                resp
            })
            .inner;
        if resp.clicked() {
            *page = super::Page::Account;
        }
    }

    /// A note on the rail's ACCOUNT entry.
    pub fn rail_note(&self) -> Option<(&'static str, Color32)> {
        let v = self.view.as_ref()?;
        if v.account.is_some() && v.state.signed_out.is_some() { Some(("ELSEWHERE", WARN)) } else { None }
    }

    /// Name, sign-in line and its colour, for PLAY's "This PC" card.
    pub fn summary(&self) -> Option<(String, String, Color32)> {
        let v = self.view.as_ref()?;
        let id = v.short_id()?;
        let (line, color) = sign_in_line(v);
        Some((format!("{} · {id}", v.name), line, color))
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        core: Option<&Core>,
        rt: &tokio::runtime::Runtime,
        launcher_name: &mut String,
    ) {
        if self.view.is_none() {
            self.reload();
        }
        let Some(view) = self.view.clone() else { return };
        ui.label(text("Account", black(26.0), TEXT));
        ui.label(text(
            "Your player ID stays the same on every PC; your name can change any time. Only one PC is signed in at a \
             time: the newest sign-in wins. No server: everything below lives on your PCs.",
            body(13.5),
            TEXT_2,
        ));
        ui.add_space(10.0);
        if let Some(report) = self.deleted.lock().ok().and_then(|d| d.clone()) {
            self.deleted_card(ui, &report);
            return;
        }
        if view.game_running {
            card_with(ui, SURFACE, WARN.gamma_multiply(0.5), |ui| {
                status_line(
                    ui,
                    "The game is running. Close it to change your name, move, import or delete your account here.",
                    WARN,
                );
            });
            ui.add_space(10.0);
        }
        if let Some(problem) = &view.problem {
            card_with(ui, SURFACE, BAD.gamma_multiply(0.5), |ui| {
                status_line(ui, &format!("Your account key file can't be read: {problem}. Nothing was changed."), BAD);
            });
            ui.add_space(10.0);
        }
        self.identity_card(ui, &view, core, rt, launcher_name);
        ui.add_space(12.0);
        let moving = ui.scope(|ui| {
            self.op_line(ui);
            self.move_card(ui, &view, core, rt);
        });
        ui.add_space(12.0);
        let data = ui.scope(|ui| self.data_card(ui, &view));
        ui.add_space(12.0);
        let delete = ui.scope(|ui| self.delete_card(ui, &view, core, rt));
        let anim = egui::style::ScrollAnimation::none();
        match self.focus {
            Focus::Top => {}
            Focus::Move => ui.scroll_to_rect_animation(moving.response.rect, Some(Align::Min), anim),
            Focus::Data => {
                let target = self.viewer_rect.unwrap_or(data.response.rect);
                ui.scroll_to_rect_animation(target, Some(Align::Max), anim)
            }
            Focus::Delete => ui.scroll_to_rect_animation(delete.response.rect, Some(Align::Max), anim),
        }
    }

    /// VIEW on a file: its text, in the data card.
    fn viewer(&mut self, ui: &mut egui::Ui) {
        let Some((name, body_text)) = self.viewing.clone() else { return };
        ui.add_space(4.0);
        let shown = ui.scope(|ui| {
            card_with(ui, FIELD, LINE_STRONG, |ui| {
                ui.horizontal(|ui| {
                    ui.label(kicker(format!("Viewing {name}")));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, "CLOSE", Kind::Ghost, vec2(60.0, 24.0), true).clicked() {
                            self.viewing = None;
                        }
                    });
                });
                egui::ScrollArea::vertical().id_salt("viewing").max_height(260.0).min_scrolled_height(180.0).show(
                    ui,
                    |ui| {
                        ui.label(text(body_text, mono(11.5), TEXT_2));
                    },
                );
            })
        });
        self.viewer_rect = Some(shown.response.rect);
        ui.add_space(8.0);
    }

    fn busy(&self) -> bool {
        matches!(get_work(&self.op), Work::Running(_))
    }

    fn op_line(&mut self, ui: &mut egui::Ui) {
        match get_work(&self.op) {
            Work::Idle => {}
            Work::Running(w) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(text(w, body(13.5), EMBER));
                });
                ui.add_space(8.0);
            }
            Work::Done(w) => {
                status_line(ui, &w, TEAL);
                ui.add_space(8.0);
            }
            Work::Failed(w) => {
                status_line(ui, &w, BAD);
                ui.add_space(8.0);
            }
        }
    }

    fn identity_card(
        &mut self,
        ui: &mut egui::Ui,
        v: &View,
        core: Option<&Core>,
        rt: &tokio::runtime::Runtime,
        launcher_name: &mut String,
    ) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(72.0, 72.0), egui::Sense::hover());
                avatar(ui.painter(), rect.center(), 34.0, &v.name);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(kicker("Display name"));
                    match &mut self.name_edit {
                        Some(edit) => {
                            let mut save = false;
                            let mut cancel = false;
                            ui.horizontal(|ui| {
                                let r = ui.add(egui::TextEdit::singleline(edit).desired_width(220.0).font(semibold(18.0)).char_limit(16));
                                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    save = true;
                                }
                                if button(ui, "SAVE", Kind::Primary, vec2(70.0, 32.0), !v.game_running).clicked() {
                                    save = true;
                                }
                                if button(ui, "CANCEL", Kind::Ghost, vec2(70.0, 32.0), true).clicked() {
                                    cancel = true;
                                }
                            });
                            if save && !self.demo {
                                match acct::set_name(&self.places, edit) {
                                    Ok(name) => {
                                        self.name_note = Some((format!("Saved. Friends see {name} the next time they see you online."), TEAL));
                                        *launcher_name = name.clone();
                                        if let Some(core) = core {
                                            core.update_settings(|s| s.name = name);
                                        }
                                        self.name_edit = None;
                                        self.loaded = None;
                                    }
                                    Err(e) => self.name_note = Some((e, BAD)),
                                }
                            } else if cancel {
                                self.name_edit = None;
                                self.name_note = None;
                            }
                        }
                        None => {
                            ui.horizontal(|ui| {
                                ui.label(text(&v.name, black(26.0), TEXT));
                                if v.account.is_some() && button(ui, "EDIT NAME", Kind::Ghost, vec2(90.0, 28.0), !v.game_running).clicked() {
                                    self.name_edit = Some(v.name.clone());
                                    self.name_note = Some(("3–16 characters: letters, digits, spaces and - _ .".into(), TEXT_3));
                                }
                            });
                        }
                    }
                    if let Some((note, color)) = &self.name_note {
                        ui.label(text(note, body(12.0), *color));
                    }
                    match (v.short_id(), v.friend_code()) {
                        (Some(short), Some(code)) => {
                            ui.horizontal(|ui| {
                                ui.label(text("Player ID", body(12.5), TEXT_3));
                                ui.label(text(short, mono(13.0), TEXT));
                                if button(ui, "COPY FRIEND CODE", Kind::Ghost, vec2(130.0, 26.0), true).clicked() {
                                    ui.ctx().copy_text(code);
                                    self.name_note = Some(("Friend code copied. Friends paste it in the game: COMMS > FRIENDS > ADD FRIEND.".into(), TEAL));
                                }
                            });
                        }
                        _ => {
                            ui.label(text(
                                "No account on this PC yet. Start the game once to make one, or move yours here (below).",
                                body(13.5),
                                TEXT_2,
                            ));
                        }
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(300.0);
                        ui.label(kicker("Signed in"));
                        let (line, color) = sign_in_line(v);
                        status_line(ui, &line, color);
                        if let Some(d) = v.device {
                            ui.label(text(format!("This PC is {}", d.label()), body(12.0), TEXT_3));
                        }
                        if v.account.is_some() && v.state.signed_out.is_some() {
                            let ok = !v.game_running && !self.busy();
                            if button(ui, "SIGN IN HERE", Kind::Primary, vec2(150.0, 34.0), ok).clicked() && !self.demo {
                                self.sign_in_here(core, rt);
                            }
                            if v.game_running {
                                ui.label(text("Or in the game: COMMS > PROFILE > SIGN IN HERE.", body(11.5), TEXT_3));
                            }
                        }
                    });
                });
            });
        });
    }

    fn move_card(&mut self, ui: &mut egui::Ui, v: &View, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        card(ui, |ui| {
            ui.label(kicker("Move your account to another PC"));
            ui.label(text(
                "Moving makes the other PC the active one; this PC is then signed out. Friends, match history and \
                 settings go with it. The game must be closed on both PCs.",
                body(13.0),
                TEXT_2,
            ));
            ui.add_space(8.0);
            let busy = self.busy();
            ui.columns(2, |cols| {
                cols[0].with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                    ui.label(text("Send from this PC", semibold(14.5), TEXT));
                    match &self.send_code {
                        Some(_) if !self.send_ready.load(Ordering::Relaxed) => {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(text("Getting ready (reaching the relay)…", body(12.5), TEXT_2));
                            });
                        }
                        Some((code, since)) => {
                            ui.label(text("Type this code on the new PC (ACCOUNT > RECEIVE):", body(12.5), TEXT_2));
                            egui::Frame::new()
                                .fill(FIELD)
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(16, 10))
                                .show(ui, |ui| {
                                    ui.label(text(code, mono(28.0), EMBER).extra_letter_spacing(3.0));
                                });
                            let left = transfer::CODE_TTL.saturating_sub(since.elapsed());
                            ui.label(text(
                                format!("Valid for {}:{:02} · works once", left.as_secs() / 60, left.as_secs() % 60),
                                body(12.0),
                                TEXT_3,
                            ));
                            if button(ui, "STOP", Kind::Secondary, vec2(80.0, 30.0), true).clicked() {
                                if let Some(t) = self.task.take() {
                                    t.abort();
                                }
                                self.send_code = None;
                                set_work(&self.op, Work::Idle);
                            }
                        }
                        None => {
                            ui.label(text("Shows a short code to type on the new PC.", body(12.5), TEXT_2));
                            let ok = v.account.is_some()
                                && !v.game_running
                                && !busy
                                && core.is_some_and(|c| c.network() == NetworkMode::Internet);
                            if button(ui, "SEND", Kind::Primary, vec2(110.0, 36.0), ok || self.demo).clicked()
                                && !self.demo
                            {
                                self.send(rt);
                            }
                        }
                    }
                });
                cols[1].with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                    ui.label(text("Receive on this PC", semibold(14.5), TEXT));
                    ui.label(text("The code from your other PC:", body(12.5), TEXT_2));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.receive_code)
                                .hint_text("XXXX-XXXX-XXXX")
                                .font(mono(15.0))
                                .desired_width(170.0)
                                .char_limit(20),
                        );
                        let parsed = PairingCode::parse(&self.receive_code);
                        let ok = parsed.is_some()
                            && !v.game_running
                            && !busy
                            && (v.account.is_none() || self.replace_ok)
                            && core.is_some();
                        if button(ui, "RECEIVE", Kind::Secondary, vec2(100.0, 32.0), ok).clicked()
                            && let Some(code) = parsed
                        {
                            self.receive(code, core, rt);
                        }
                    });
                    if !self.receive_code.trim().is_empty() && PairingCode::parse(&self.receive_code).is_none() {
                        ui.label(text("That code is not complete or has a typo (12 characters).", body(11.5), WARN));
                    }
                    if let Some(short) = v.short_id() {
                        ui.checkbox(
                            &mut self.replace_ok,
                            text(format!("Replace the account on this PC ({short})"), body(12.0), TEXT_2),
                        );
                    }
                });
            });
            ui.add_space(10.0);
            ui.separator();
            ui.label(text("Or a backup file", semibold(14.5), TEXT));
            ui.label(text(
                "A file locked with a password (Argon2id + XChaCha20-Poly1305). Anyone with the file and the password \
                 is you: keep both safe. You can also drop a .slbackup file on this window.",
                body(12.5),
                TEXT_2,
            ));
            ui.horizontal(|ui| {
                if button(ui, "EXPORT BACKUP…", Kind::Secondary, vec2(140.0, 32.0), v.account.is_some() && !busy)
                    .clicked()
                {
                    self.export_open = !self.export_open;
                    self.import_open = false;
                }
                if button(ui, "IMPORT BACKUP…", Kind::Secondary, vec2(140.0, 32.0), !busy).clicked() {
                    self.import_open = !self.import_open;
                    self.export_open = false;
                }
            });
            if self.export_open {
                self.export_form(ui, rt);
            }
            if self.import_open {
                self.import_form(ui, v, core, rt);
            }
        });
    }

    fn export_form(&mut self, ui: &mut egui::Ui, rt: &tokio::runtime::Runtime) {
        form_frame(ui, |ui| {
            form_row(ui, "Save in", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.export_dir).desired_width(420.0));
            });
            form_row(ui, "Password", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.export_pw).password(true).desired_width(240.0));
            });
            form_row(ui, "Again", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.export_pw2).password(true).desired_width(240.0));
            });
            let problem = match vetf_account::backup::check_password(&self.export_pw) {
                Err(e) if !self.export_pw.is_empty() => Some(e),
                _ if self.export_pw != self.export_pw2 && !self.export_pw2.is_empty() => {
                    Some("The passwords differ.".into())
                }
                _ => None,
            };
            if let Some(p) = &problem {
                ui.label(text(p, body(12.0), WARN));
            }
            let ok =
                problem.is_none() && !self.export_pw.is_empty() && self.export_pw == self.export_pw2 && !self.busy();
            ui.horizontal(|ui| {
                ui.add_space(FORM_LABEL + 8.0);
                if button(ui, "SAVE BACKUP", Kind::Primary, vec2(130.0, 32.0), ok).clicked() && !self.demo {
                    let (places, dir, pw, op, out) = (
                        self.places.clone(),
                        acct::clean_path(&self.export_dir),
                        self.export_pw.clone(),
                        self.op.clone(),
                        self.exported.clone(),
                    );
                    set_work(&op, Work::Running("Locking the backup with your password…".into()));
                    self.task =
                        Some(rt.spawn_blocking(move || match acct::export(&places, &dir, &pw, KdfParams::BACKUP) {
                            Ok(path) => {
                                set_work(&op, Work::Done(format!("Backup saved: {}", acct::display_path(&path))));
                                if let Ok(mut o) = out.lock() {
                                    *o = Some(path);
                                }
                            }
                            Err(e) => set_work(&op, Work::Failed(format!("Not saved: {e:#}"))),
                        }));
                    self.export_pw.clear();
                    self.export_pw2.clear();
                }
                if let Some(path) = self.exported.lock().ok().and_then(|p| p.clone())
                    && button(ui, "OPEN FOLDER", Kind::Ghost, vec2(100.0, 30.0), true).clicked()
                {
                    let _ = vetf_launcher::publish::open_folder(path.parent().unwrap_or(&path));
                }
            });
        });
    }

    fn import_form(&mut self, ui: &mut egui::Ui, v: &View, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        form_frame(ui, |ui| {
            form_row(ui, "Backup file", |ui| {
                let field = egui::TextEdit::singleline(&mut self.import_path)
                    .hint_text("drop the file on this window, or paste its path")
                    .desired_width(420.0);
                ui.add(field);
            });
            form_row(ui, "Password", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.import_pw).password(true).desired_width(240.0));
            });
            if let Some(short) = v.short_id() {
                ui.horizontal(|ui| {
                    ui.add_space(FORM_LABEL + 8.0);
                    let label = format!("Replace the account on this PC ({short}) if the backup holds another one");
                    ui.checkbox(&mut self.replace_ok, text(label, body(12.0), TEXT_2));
                });
            }
            let ok =
                !self.import_path.trim().is_empty() && !self.import_pw.is_empty() && !v.game_running && !self.busy();
            ui.horizontal(|ui| {
                ui.add_space(FORM_LABEL + 8.0);
                if button(ui, "IMPORT", Kind::Primary, vec2(110.0, 32.0), ok).clicked() && !self.demo {
                    self.import(v.account, core, rt);
                }
            });
        });
    }

    fn data_card(&mut self, ui: &mut egui::Ui, v: &View) {
        card(ui, |ui| {
            ui.label(kicker("Your data"));
            ui.label(text("Stored on this PC", bold(17.0), TEXT));
            ui.label(text(
                "Every file the game and the launcher keep about you. VIEW shows what is in one (never your secret key).",
                body(12.5),
                TEXT_2,
            ));
            ui.add_space(4.0);
            for (folder, entries, dir) in [
                (Folder::Game, &v.game_files, self.places.game_config.clone()),
                (Folder::Launcher, &v.launcher_files, self.places.launcher_data.clone()),
            ] {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(text(folder.title(), semibold(13.5), TEXT));
                    ui.label(text(acct::display_path(&dir), mono(11.0), TEXT_3));
                    if button(ui, "OPEN FOLDER", Kind::Ghost, vec2(96.0, 24.0), dir.is_dir()).clicked() {
                        let _ = vetf_launcher::publish::open_folder(&dir);
                    }
                });
                egui::Frame::new()
                    .fill(SURFACE_2)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (i, e) in entries.iter().enumerate() {
                            if i > 0 {
                                let r = ui.available_rect_before_wrap();
                                ui.painter().line_segment(
                                    [egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.min.y)],
                                    egui::Stroke::new(1.0, LINE),
                                );
                            }
                            self.file_row(ui, e);
                        }
                    });
                if folder == Folder::Game {
                    self.viewer(ui);
                }
            }
            ui.add_space(10.0);
            ui.columns(2, |cols| {
                cols[0].with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                    ui.label(text("Shared with others", bold(17.0), TEXT));
                    for (what, with) in SHARED {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(text("•", body(13.0), EMBER));
                            ui.label(text(*what, semibold(13.0), TEXT));
                        });
                        ui.label(text(*with, body(12.5), TEXT_2));
                        ui.add_space(2.0);
                    }
                });
                cols[1].with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                    ui.label(text("Not collected at all", bold(17.0), TEXT));
                    for line in NOT_COLLECTED {
                        ui.horizontal_wrapped(|ui| {
                            check(ui, true, TEAL);
                            ui.label(text(*line, body(13.0), TEXT_2));
                        });
                    }
                });
            });
        });
    }

    /// One file: name, size and summary on top, what it holds below, VIEW on the right.
    fn file_row(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let present = e.size.is_some();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let left = Layout::left_to_right(Align::Center);
            ui.allocate_ui_with_layout(vec2(190.0, 20.0), left, |ui| {
                ui.set_min_width(190.0);
                ui.label(text(&e.name, mono(12.5), if present { TEXT } else { TEXT_3 }));
            });
            let size = e.size.map_or("not there yet".to_string(), format_bytes);
            ui.allocate_ui_with_layout(vec2(96.0, 20.0), left, |ui| {
                ui.set_min_width(96.0);
                ui.label(text(size, body(12.0), TEXT_3));
            });
            if let Some(s) = &e.summary {
                ui.label(text(s, body(12.5), TEAL));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if present && e.viewable {
                    if button(ui, "VIEW", Kind::Ghost, vec2(54.0, 22.0), true).clicked() {
                        let body_text = if self.demo {
                            super::demo::FRIENDS_RON.to_string()
                        } else {
                            vetf_account::catalog::view(e, 64 * 1024).unwrap_or_default()
                        };
                        self.viewing = Some((e.name.clone(), body_text));
                    }
                } else if e.name == vetf_account::files::IDENTITY && present {
                    ui.label(text("secret · never shown", body(11.5), TEXT_3));
                }
            });
        });
        ui.label(text(e.what, body(12.0), TEXT_2));
        ui.add_space(4.0);
    }

    fn delete_card(&mut self, ui: &mut egui::Ui, v: &View, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        card_with(ui, SURFACE, BAD.gamma_multiply(0.45), |ui| {
            ui.label(text("Delete my data", bold(18.0), BAD));
            ui.label(text(
                "Wipes your account, name, friends, match history, settings, logs and caches from this PC, and asks \
                 every player whose game knows you to forget you.",
                body(13.0),
                TEXT_2,
            ));
            ui.label(text(
                "Copies on other PCs can't be forced: friends who are offline, players on old game builds, and anyone \
                 who copied a file keep what they have. A backup you exported is not touched; delete it yourself.",
                semibold(13.0),
                TEXT,
            ));
            if !self.delete_open {
                if button(ui, "DELETE MY DATA…", Kind::Danger, vec2(150.0, 34.0), !self.busy()).clicked() {
                    self.delete_open = true;
                    self.delete_typed.clear();
                    self.delete_plan = Some(acct::delete_plan(&self.places, self.delete_game));
                }
                return;
            }
            ui.add_space(4.0);
            let game = "Also remove the installed game (it downloads again if you keep the launcher)";
            if ui.checkbox(&mut self.delete_game, text(game, body(12.5), TEXT_2)).changed() && !self.demo {
                self.delete_plan = Some(acct::delete_plan(&self.places, self.delete_game));
            }
            ui.label(text(
                "The launcher itself stays installed: UNINSTALL on PLAY > This PC removes it and its shortcuts.",
                body(12.0),
                TEXT_3,
            ));
            let plan = self.delete_plan.clone().unwrap_or_default();
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(FIELD)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(kicker(format!("These {} files go", plan.files.len())));
                    egui::ScrollArea::vertical().id_salt("plan").max_height(150.0).min_scrolled_height(120.0).show(
                        ui,
                        |ui| {
                            for f in &plan.files {
                                ui.label(text(acct::display_path(f), mono(11.0), TEXT_2));
                            }
                        },
                    );
                    if !plan.kept.is_empty() {
                        ui.add_space(4.0);
                        ui.label(kicker("These stay"));
                        for (path, why) in &plan.kept {
                            ui.label(text(format!("{} ({why})", acct::display_path(path)), body(11.5), TEXT_3));
                        }
                    }
                    let targets = if self.demo { 6 } else { acct::forget_targets(&self.places).len() };
                    ui.add_space(4.0);
                    ui.label(text(
                        format!("{targets} players are asked to forget you (friends, requests, match history)."),
                        body(12.0),
                        TEXT_2,
                    ));
                });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(text("Type DELETE to confirm", body(12.5), TEXT_2));
                ui.add(egui::TextEdit::singleline(&mut self.delete_typed).desired_width(110.0).font(mono(14.0)));
                let ok = self.delete_typed.trim() == "DELETE" && !v.game_running && !self.busy();
                if button(ui, "DELETE EVERYTHING", Kind::Danger, vec2(170.0, 32.0), ok).clicked() && !self.demo {
                    self.delete(plan.clone(), core, rt);
                }
                if button(ui, "KEEP MY DATA", Kind::Ghost, vec2(110.0, 32.0), true).clicked() {
                    self.delete_open = false;
                    self.delete_plan = None;
                }
            });
        });
    }

    fn deleted_card(&mut self, ui: &mut egui::Ui, report: &str) {
        card_with(ui, SURFACE, TEAL.gamma_multiply(0.5), |ui| {
            ui.label(text("Your data is deleted", bold(18.0), TEAL));
            ui.label(text(report, body(13.5), TEXT_2));
            ui.label(text(
                "The launcher closes now. The game stays installed; its next start is a new player (UNKNOWN) with a new ID.",
                body(13.0),
                TEXT_2,
            ));
            if button(ui, "CLOSE LAUNCHER", Kind::Primary, vec2(160.0, 36.0), true).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    // ----- the work ---------------------------------------------------------------------------------------

    fn endpoint(core: Option<&Core>) -> Option<Endpoint> {
        core.filter(|c| c.network() == NetworkMode::Internet).map(|c| c.endpoint().clone())
    }

    fn sign_in_here(&mut self, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        let (places, op, endpoint) = (self.places.clone(), self.op.clone(), Self::endpoint(core));
        set_work(&op, Work::Running("Signing in on this PC…".into()));
        self.task = Some(rt.spawn(async move {
            let key = keys::read_account_key(&places.game_config).ok().flatten();
            let beacon = match (&endpoint, &key) {
                (Some(ep), Some(k)) => Beacon::pkarr(ep, k).ok(),
                _ => None,
            };
            let stored = match &beacon {
                Some(b) => {
                    tokio::time::timeout(Duration::from_secs(8), b.read()).await.ok().and_then(Result::ok).flatten()
                }
                None => None,
            };
            match acct::sign_in_here(&places, stored.as_ref()) {
                Ok(rec) => {
                    if let Some(b) = &beacon {
                        let _ = tokio::time::timeout(Duration::from_secs(8), b.write(&rec)).await;
                    }
                    set_work(
                        &op,
                        Work::Done("Signed in on this PC. The other PC goes offline within a minute.".into()),
                    );
                }
                Err(e) => set_work(&op, Work::Failed(format!("{e:#}"))),
            }
        }));
    }

    fn send(&mut self, rt: &tokio::runtime::Runtime) {
        let bundle = match vetf_account::backup::Bundle::collect(&self.places.game_config) {
            Ok(b) => b,
            Err(e) => {
                set_work(&self.op, Work::Failed(format!("{e:#}")));
                return;
            }
        };
        let code = PairingCode::random();
        self.send_code = Some((code.text(), Instant::now()));
        self.send_ready = Arc::new(AtomicBool::new(false));
        let (places, op, ready) = (self.places.clone(), self.op.clone(), self.send_ready.clone());
        set_work(&op, Work::Running("Getting ready…".into()));
        self.task = Some(rt.spawn(async move {
            let shown = op.clone();
            let on_ready = move |_| {
                ready.store(true, Ordering::Relaxed);
                set_work(&shown, Work::Running("Waiting for the other PC… type the code there (ACCOUNT > RECEIVE).".into()));
            };
            match transfer::send(code, &bundle, Net::Internet, transfer::CODE_TTL, on_ready).await {
                Ok(device) => {
                    let _ = acct::moved_away(&places, device);
                    set_work(
                        &op,
                        Work::Done(format!(
                            "Your account is on {} now. This PC is signed out; your data stays here until you delete it.",
                            device.label()
                        )),
                    );
                }
                Err(e) => set_work(&op, Work::Failed(format!("{e:#}"))),
            }
        }));
    }

    fn receive(&mut self, code: PairingCode, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        let (places, op, endpoint) = (self.places.clone(), self.op.clone(), Self::endpoint(core));
        let current = self.view.as_ref().and_then(|v| v.account);
        let replace_ok = self.replace_ok;
        set_work(&op, Work::Running("Finding the other PC…".into()));
        self.task = Some(rt.spawn(async move {
            let device = keys::load_or_create_device(&places.game_config);
            let signed = Arc::new(Mutex::new(None::<SignIn>));
            let slot = signed.clone();
            let install = |b: &vetf_account::backup::Bundle| -> anyhow::Result<()> {
                if current.is_some_and(|c| c != b.account_id()) && !replace_ok {
                    anyhow::bail!("this PC has another account; tick \"Replace the account on this PC\" first");
                }
                let rec = acct::install(&places, b)?;
                if let Ok(mut s) = slot.lock() {
                    *s = Some(rec);
                }
                Ok(())
            };
            match transfer::receive(code, Net::Internet, None, device, Duration::from_secs(120), install).await {
                Ok(bundle) => {
                    let rec = signed.lock().ok().and_then(|s| *s);
                    if let (Some(ep), Some(rec)) = (&endpoint, rec)
                        && let Ok(b) = Beacon::pkarr(ep, &bundle.account_key())
                    {
                        let _ = tokio::time::timeout(Duration::from_secs(8), b.write(&rec)).await;
                    }
                    set_work(
                        &op,
                        Work::Done(format!(
                            "Your account ({}) is on this PC now and signed in here. The other PC is signed out.",
                            vetf_account::short_id(&bundle.account_id())
                        )),
                    );
                }
                Err(e) => set_work(&op, Work::Failed(format!("{e:#}"))),
            }
        }));
    }

    fn import(&mut self, current: Option<[u8; 32]>, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        let (places, op, endpoint) = (self.places.clone(), self.op.clone(), Self::endpoint(core));
        let (file, pw, replace_ok) = (acct::clean_path(&self.import_path), self.import_pw.clone(), self.replace_ok);
        self.import_pw.clear();
        set_work(&op, Work::Running("Unlocking the backup…".into()));
        self.task = Some(rt.spawn(async move {
            let opened = tokio::task::spawn_blocking(move || acct::read_backup(&file, &pw)).await;
            let bundle = match opened {
                Ok(Ok(b)) => b,
                Ok(Err(e)) => return set_work(&op, Work::Failed(format!("{e:#}"))),
                Err(e) => return set_work(&op, Work::Failed(format!("{e}"))),
            };
            if current.is_some_and(|c| c != bundle.account_id()) && !replace_ok {
                return set_work(
                    &op,
                    Work::Failed(format!(
                        "This backup holds another account ({}). Tick \"Replace the account on this PC\" to put it here \
                         (export this PC's account first if you want to keep it).",
                        vetf_account::short_id(&bundle.account_id())
                    )),
                );
            }
            match acct::install(&places, &bundle) {
                Ok(rec) => {
                    if let Some(ep) = &endpoint
                        && let Ok(b) = Beacon::pkarr(ep, &bundle.account_key())
                    {
                        let _ = tokio::time::timeout(Duration::from_secs(8), b.write(&rec)).await;
                    }
                    set_work(
                        &op,
                        Work::Done(format!(
                            "Imported {} and signed in on this PC. Any other PC with this account goes offline.",
                            vetf_account::short_id(&bundle.account_id())
                        )),
                    );
                }
                Err(e) => set_work(&op, Work::Failed(format!("{e:#}"))),
            }
        }));
    }

    fn delete(&mut self, plan: WipePlan, core: Option<&Core>, rt: &tokio::runtime::Runtime) {
        let (places, op, deleted) = (self.places.clone(), self.op.clone(), self.deleted.clone());
        let core = core.cloned();
        let internet = core.as_ref().is_some_and(|c| c.network() == NetworkMode::Internet);
        set_work(&op, Work::Running("Asking the players who know you to forget you…".into()));
        self.task = Some(rt.spawn(async move {
            let key = keys::read_account_key(&places.game_config).ok().flatten();
            let targets = acct::forget_targets(&places);
            let told = match (&key, internet && !targets.is_empty()) {
                (Some(k), true) => {
                    let r = vetf_account::friends::tell_forget(
                        k,
                        &targets,
                        Net::Internet,
                        &HashMap::new(),
                        Duration::from_secs(15),
                    )
                    .await;
                    let mut line = format!("Told {} of {} players to forget you.", r.told.len(), targets.len());
                    if !r.unreachable.is_empty() {
                        line.push_str(&format!(
                            " {} were offline: their games keep your name and ID.",
                            r.unreachable.len()
                        ));
                    }
                    if !r.old_build.is_empty() {
                        line.push_str(&format!(" {} run an older game that can't forget yet.", r.old_build.len()));
                    }
                    line
                }
                (Some(_), false) if !targets.is_empty() => {
                    "The network is off, so no player could be asked to forget you.".into()
                }
                _ => "No other player knew you.".into(),
            };
            set_work(&op, Work::Running("Deleting your data on this PC…".into()));
            if let Some(core) = &core {
                core.forget_local_data();
            }
            match acct::delete(&places, &plan) {
                Ok(r) if r.failed.is_empty() => {
                    set_work(&op, Work::Idle);
                    if let Ok(mut d) = deleted.lock() {
                        *d = Some(format!("{told} {} files deleted from this PC.", r.removed));
                    }
                }
                Ok(r) => {
                    let first = r.failed.first().map(|(p, e)| format!("{}: {e}", p.display())).unwrap_or_default();
                    set_work(
                        &op,
                        Work::Failed(format!("{told} {} files could not be deleted ({first}).", r.failed.len())),
                    );
                }
                Err(e) => set_work(&op, Work::Failed(format!("{e:#}"))),
            }
        }));
    }
}

/// Where the account is signed in, as one line and a colour.
pub fn sign_in_line(v: &View) -> (String, Color32) {
    let ago = |ms: u64| {
        let s = vetf_account::now_ms().saturating_sub(ms) / 1000;
        match s {
            0..60 => "just now".to_string(),
            60..3600 => format!("{} min ago", s / 60),
            3600..86_400 => format!("{} h ago", s / 3600),
            _ => format!("{} days ago", s / 86_400),
        }
    };
    match (&v.account, &v.state) {
        (None, _) => ("No account on this PC".into(), TEXT_3),
        (Some(_), AccountState { signed_out: Some(SignedOut::OtherDevice { device, issued_ms, .. }), .. }) => {
            (format!("Signed in on another PC ({}), {}", device.label(), ago(*issued_ms)), WARN)
        }
        (Some(_), AccountState { signed_out: Some(SignedOut::Moved { device, at_ms }), .. }) => {
            (format!("Moved to {}, {}", device.label(), ago(*at_ms)), WARN)
        }
        (Some(_), AccountState { mine: Some(m), .. }) => {
            (format!("Active on this PC since {}", ago(m.issued_ms)), TEAL)
        }
        (Some(_), _) => ("Signs in when the game starts".into(), TEXT_3),
    }
}

/// A round avatar with the name's first letters.
pub fn avatar(p: &egui::Painter, center: egui::Pos2, radius: f32, name: &str) {
    let initials: String = name.split([' ', '-', '_', '.']).filter_map(|w| w.chars().next()).take(2).collect();
    let initials = if initials.is_empty() { "?".to_string() } else { initials.to_uppercase() };
    p.circle_filled(center, radius, SURFACE_3);
    p.circle_stroke(center, radius, egui::Stroke::new((radius / 12.0).max(1.5), EMBER));
    p.text(center, egui::Align2::CENTER_CENTER, initials, black(radius * 0.8), TEXT);
}

const FORM_LABEL: f32 = 100.0;

/// A darker inset holding a small form.
fn form_frame(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(SURFACE_2)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
}

/// A form row: a label in a fixed column, then the field.
fn form_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(FORM_LABEL, 28.0), Layout::right_to_left(Align::Center), |ui| {
            ui.set_min_width(FORM_LABEL);
            ui.label(text(label, body(12.5), TEXT_3));
        });
        add(ui);
    });
}
