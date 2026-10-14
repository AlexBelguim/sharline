//! PLAY (the hero with the big PLAY, the release notes, this PC's install), NEWS, NETWORK's table and LOG.

use super::theme::*;
use super::{job_line, swarm_line};
use eframe::egui::{self, Align, Layout, RichText, vec2};
use vetf_launcher::core::{Job, PeerView, ReleaseInfo, Snapshot};
use vetf_launcher::rates::{format_bytes, format_eta, format_rate, fraction};
use vetf_launcher::settings::Settings;

/// What the hero's buttons asked for.
pub enum HeroAction {
    None,
    Play,
    Update,
    Cancel,
}

/// The top of PLAY: what is installed, what the launcher is doing, the progress, and the big PLAY.
pub fn hero(ui: &mut egui::Ui, s: &Snapshot, running: bool, compact: bool) -> HeroAction {
    let mut action = HeroAction::None;
    let height = if compact { 236.0 } else { 268.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect(rect, egui::CornerRadius::same(RADIUS + 4), SURFACE, egui::Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
    if !compact {
        paint_hero(&p, rect.shrink(1.0));
    }
    let inner = rect.shrink2(vec2(if compact { 18.0 } else { 30.0 }, if compact { 16.0 } else { 26.0 }));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::LEFT)));
    let ui = &mut child;
    let busy = matches!(s.job, Job::Downloading(_) | Job::Installing(_) | Job::Publishing(_));
    let kicker_text = if s.progress.is_some() {
        "Updating"
    } else if s.update_available {
        "Update ready"
    } else if s.current.is_some() {
        "Ready"
    } else {
        "Getting the game"
    };
    ui.label(kicker(kicker_text));
    let version = s.current.as_ref().map_or("Not installed".to_string(), |c| format!("v{}", c.version));
    ui.label(text(version, black(if compact { 30.0 } else { 44.0 }), TEXT).extra_letter_spacing(1.0));
    let (line, color) = job_line(s);
    status_line(ui, &line, color);
    if let Some(p) = &s.progress {
        ui.add_space(4.0);
        ui.allocate_ui(vec2(ui.available_width().min(560.0), 10.0), |ui| progress(ui, fraction(p.done, p.total), 8.0));
        ui.label(text(
            format!(
                "{} of {} · {} · ETA {} · {} seeds · {} peers",
                format_bytes(p.done),
                format_bytes(p.total),
                format_rate(p.bytes_per_sec),
                format_eta(p.eta),
                s.traffic.seeds,
                s.traffic.peers
            ),
            body(12.0),
            TEXT_2,
        ));
    }
    // The buttons sit on the hero's bottom edge, whatever is above them.
    let play_h = if compact { 50.0 } else { 62.0 };
    let row = egui::Rect::from_min_max(egui::pos2(inner.min.x, inner.max.y - play_h), inner.max);
    let mut row_ui = child.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
    let ui = &mut row_ui;
    let label = if running { "RUNNING" } else { "PLAY" };
    let play_w = if compact { (ui.available_width() - 130.0).max(150.0) } else { 260.0 };
    let can_play = s.current.is_some() && !running;
    if button_font(ui, label, Kind::Primary, vec2(play_w, play_h), can_play, black(26.0), 6.0).clicked() {
        action = HeroAction::Play;
    }
    ui.add_space(6.0);
    if s.progress.is_some() {
        if button(ui, "CANCEL", Kind::Secondary, vec2(110.0, play_h), true).clicked() {
            action = HeroAction::Cancel;
        }
    } else if s.update_available || busy {
        let can = s.update_available && !busy && !s.launcher_too_old;
        let label = match &s.latest {
            Some(l) if s.update_available => format!("UPDATE TO {}", l.version),
            _ => "UPDATE".into(),
        };
        if button(ui, &label, Kind::Secondary, vec2(150.0, play_h), can).clicked() {
            action = HeroAction::Update;
        }
    }
    action
}

fn notes_of(s: &Snapshot) -> Option<&ReleaseInfo> {
    if s.update_available { s.latest.as_ref() } else { s.current.as_ref().or(s.latest.as_ref()) }
}

/// "What's new": the release notes of the release that matters now.
pub fn notes_card(ui: &mut egui::Ui, s: &Snapshot) {
    card(ui, |ui| {
        let n = notes_of(s);
        ui.horizontal(|ui| {
            ui.label(kicker("What's new"));
            if let Some(n) = n {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, &format!("v{}", n.version), if s.update_available { EMBER } else { TEXT_2 });
                });
            }
        });
        ui.add_space(4.0);
        match n {
            Some(n) => {
                egui::ScrollArea::vertical().id_salt("notes").max_height(150.0).show(ui, |ui| {
                    notes_text(ui, &n.notes);
                });
                ui.add_space(6.0);
                ui.label(text(
                    format!("{} files · {} · {}", n.files, format_bytes(n.size), date(n.created_unix)),
                    body(11.5),
                    TEXT_3,
                ));
            }
            None => {
                ui.label(text("No release yet. The launcher is looking for one.", body(13.5), TEXT_2));
            }
        }
    });
}

/// Release notes: a "- " line becomes a bullet.
fn notes_text(ui: &mut egui::Ui, notes: &str) {
    if notes.trim().is_empty() {
        ui.label(text("No notes for this release.", body(13.5), TEXT_3));
        return;
    }
    for line in notes.lines() {
        let t = line.trim_end();
        if let Some(item) = t.trim_start().strip_prefix("- ").or_else(|| t.trim_start().strip_prefix("* ")) {
            ui.horizontal_wrapped(|ui| {
                ui.label(text("•", body(13.5), EMBER));
                ui.label(text(item, body(13.5), TEXT));
            });
        } else if t.is_empty() {
            ui.add_space(4.0);
        } else {
            ui.label(text(t, body(13.5), TEXT));
        }
    }
}

/// "This PC": sharing and updates, the install folder, rollback, and who is signed in.
pub fn this_pc_card(
    ui: &mut egui::Ui,
    s: &Snapshot,
    settings: &mut Settings,
    rollback: &mut bool,
    account: Option<(String, String, egui::Color32)>,
    setup: &mut super::install_ui::InstallUi,
) {
    card(ui, |ui| {
        ui.label(kicker("This PC"));
        ui.add_space(4.0);
        switch(ui, &mut settings.auto_update, "Update automatically");
        switch(ui, &mut settings.keep_sharing, "Share the game with friends while open");
        if settings.keep_sharing {
            ui.label(text(
                format!(
                    "Up {} · {} sent this session",
                    format_rate(s.traffic.up_rate),
                    format_bytes(s.traffic.uploaded)
                ),
                body(12.0),
                TEXT_3,
            ));
        }
        if s.settings.pinned {
            ui.label(text("Automatic updates are paused after a rollback; UPDATE resumes them.", body(12.0), WARN));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(text("Installed in", body(12.5), TEXT_3));
            ui.label(text(vetf_launcher::account::display_path(&s.install_dir), mono(11.5), TEXT_2));
            if button(ui, "OPEN", Kind::Ghost, vec2(54.0, 24.0), true).clicked() {
                let _ = vetf_launcher::publish::open_folder(&s.install_dir);
            }
        });
        setup.row(ui);
        if let Some(prev) = &s.previous {
            let busy = !matches!(s.job, Job::Idle | Job::Failed(_));
            if button(ui, &format!("ROLL BACK TO {prev}"), Kind::Secondary, vec2(170.0, 30.0), !busy).clicked() {
                *rollback = true;
            }
        }
        if let Some((name, line, color)) = account {
            ui.add_space(8.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(text(name, semibold(13.5), TEXT));
            });
            status_line(ui, &line, color);
        }
    });
}

/// "YYYY-MM-DD" for Unix seconds.
pub fn date(unix: u64) -> String {
    if unix == 0 { "—".into() } else { vetf_account::backup::date(unix) }
}

/// NEWS: every release's notes this launcher knows, newest first (the newest manifest carries the earlier ones),
/// with NEWEST and INSTALLED tags.
pub fn news(ui: &mut egui::Ui, s: &Snapshot) {
    ui.label(text("News", black(26.0), TEXT));
    ui.label(text("What changed in each release, from the publisher's notes, newest first.", body(13.5), TEXT_2));
    ui.add_space(10.0);
    let newest = s.latest.as_ref().map(|l| l.version.as_str());
    let installed = s.current.as_ref().map(|c| c.version.as_str());
    for n in &s.news {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(text(format!("SHARD/LINE {}", n.version), bold(18.0), TEXT));
                if newest == Some(n.version.as_str()) {
                    pill(ui, "NEWEST", EMBER);
                }
                if installed == Some(n.version.as_str()) {
                    pill(ui, "INSTALLED", TEAL);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(text(date(n.created_unix), body(12.0), TEXT_3));
                });
            });
            ui.add_space(6.0);
            notes_text(ui, &n.notes);
            // Size and build only for the releases this launcher has the whole manifest of.
            let info = [s.latest.as_ref(), s.current.as_ref()].into_iter().flatten().find(|i| i.version == n.version);
            if let Some(info) = info {
                ui.add_space(6.0);
                ui.label(text(
                    format!("{} files · {} · build {}", info.files, format_bytes(info.size), info.git_commit),
                    body(11.5),
                    TEXT_3,
                ));
            }
        });
        ui.add_space(12.0);
    }
    if s.news.is_empty() {
        card(ui, |ui| {
            ui.label(text(
                "No releases seen yet. Leave the launcher open; it finds the publisher or a friend.",
                body(13.5),
                TEXT_2,
            ));
        });
    }
    if s.installed.len() > 1 {
        ui.label(text(format!("Kept on this PC: {}", s.installed.join(", ")), body(12.0), TEXT_3));
    }
}

/// LOG: the launcher's log, newest at the bottom.
pub fn log(ui: &mut egui::Ui, s: &Snapshot) {
    card_with(ui, FIELD, LINE, |ui| {
        ui.label(kicker("Launcher log"));
        for line in &s.log {
            let color =
                if line.contains("fail") || line.contains("Fail") || line.contains("error") { BAD } else { TEXT_2 };
            ui.label(RichText::new(line).font(mono(11.5)).color(color));
        }
        ui.label(text(swarm_line(s), body(11.5), TEXT_3));
    });
}

/// The other launchers: who they are, what they have, and traffic both ways.
pub fn peer_table(ui: &mut egui::Ui, peers: &[PeerView], target: Option<&str>) {
    let shown: Vec<&PeerView> = peers.iter().filter(|p| p.connected || p.last_seen_unix > 0).collect();
    if shown.is_empty() {
        ui.label(text("No other launchers seen yet.", body(13.5), TEXT_2));
        return;
    }
    egui::Grid::new("peer_grid").spacing(vec2(18.0, 10.0)).min_col_width(60.0).show(ui, |ui| {
        for h in ["Launcher", "ID", "Has", if target.is_some() { "Target" } else { "Progress" }, "From them", "To them"]
        {
            ui.label(kicker(h));
        }
        ui.end_row();
        for p in shown {
            ui.horizontal(|ui| {
                dot(ui, if p.connected { TEAL } else { TEXT_3 });
                let name = if p.name.is_empty() { "(unknown)".to_string() } else { p.name.clone() };
                ui.label(text(name, semibold(13.0), if p.connected { TEXT } else { TEXT_3 }));
                if p.publisher {
                    pill(ui, "PUBLISHER", EMBER);
                }
            });
            ui.label(text(&p.id, mono(11.5), TEXT_3));
            ui.label(text(p.has.clone().unwrap_or_else(|| "—".into()), body(12.5), TEXT_2));
            match (p.connected, p.progress) {
                (false, _) => {
                    ui.label(text("offline", body(12.5), TEXT_3));
                }
                (true, Some(f)) if f >= 1.0 => {
                    ui.label(text("seed · 100%", body(12.5), TEAL));
                }
                (true, Some(f)) => {
                    ui.allocate_ui(vec2(90.0, 14.0), |ui| progress(ui, f, 6.0));
                }
                (true, None) => {
                    ui.label(text("—", body(12.5), TEXT_3));
                }
            }
            ui.label(text(format!("{} ({})", format_rate(p.down_rate), format_bytes(p.received)), body(12.5), TEXT_2));
            ui.label(text(format!("{} ({})", format_rate(p.up_rate), format_bytes(p.sent)), body(12.5), TEXT_2));
            ui.end_row();
        }
    });
}
