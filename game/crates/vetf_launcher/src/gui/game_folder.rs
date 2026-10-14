//! Choosing where the game is kept (DIRECTION_LOG 44; the user's friend has no room on their main drive): the
//! folder row in INSTALL's dialog, the card PLAY shows before the first download, and This PC's MOVE. The picker
//! is the Windows one (`setup::shell::pick_folder`), on a thread of its own so the window keeps drawing; what the
//! picked folder holds and the game's size are read on that thread too. The move is the core's
//! (`Core::set_game_dir`).
//!
//! Before anything is installed a picked folder is used at once (there is nothing to move); with a game installed,
//! MOVE asks first and shows the size and the free space.

use super::theme::*;
use eframe::egui::{self, Color32, vec2};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, TryRecvError};
use vetf_launcher::account::display_path;
use vetf_launcher::core::{Core, Job, Snapshot};
use vetf_launcher::gamedir::{self, Found};
use vetf_launcher::rates::format_bytes;

/// A folder the player picked, read on the picker's thread.
struct Picked {
    /// The game folder (`gamedir::folder_for`).
    to: PathBuf,
    found: Found,
    /// Why the game can't go there (None: it can).
    refused: Option<String>,
    /// The game's size where it is now.
    size: u64,
    free: Option<u64>,
    /// The game is on the same drive already (a rename, no room needed).
    same_drive: bool,
}

type PickResult = Result<Option<Picked>, String>;

pub struct GameFolderUi {
    picking: Option<mpsc::Receiver<PickResult>>,
    /// A folder waiting for MOVE's confirm.
    pending: Option<Picked>,
    /// The core's `set_game_dir` running, and the folder it goes to.
    task: Option<(PathBuf, tokio::task::JoinHandle<anyhow::Result<()>>)>,
    note: Option<(String, Color32)>,
    /// From the app, every frame.
    core: Option<Core>,
    rt: Option<tokio::runtime::Handle>,
    game_running: bool,
    installed: bool,
    demo: bool,
}

impl GameFolderUi {
    pub fn new() -> Self {
        GameFolderUi {
            picking: None,
            pending: None,
            task: None,
            note: None,
            core: None,
            rt: None,
            game_running: false,
            installed: false,
            demo: false,
        }
    }

    /// The screenshots: nothing is read or written; made-up free space.
    pub fn demo() -> Self {
        GameFolderUi { demo: true, ..Self::new() }
    }

    /// 1: MOVE asking to move the game to another drive.
    pub fn demo_variant(&mut self, variant: u8) {
        self.pending = (variant == 1).then(|| Picked {
            to: PathBuf::from(r"D:\Games\SHARDLINE"),
            found: Found::Empty,
            refused: None,
            size: 2_184_000_000,
            free: Some(412_000_000_000),
            same_drive: false,
        });
    }

    /// The app's state this frame; finishes a pick or a move that came back.
    pub fn attach(&mut self, core: Option<Core>, rt: tokio::runtime::Handle, game_running: bool, s: Option<&Snapshot>) {
        self.core = core;
        self.rt = Some(rt);
        self.game_running = game_running;
        self.installed = s.is_some_and(|s| s.current.is_some());
        if let Some(rx) = &self.picking {
            match rx.try_recv() {
                Ok(result) => {
                    self.picking = None;
                    match result {
                        Ok(Some(p)) => self.picked(p),
                        Ok(None) => {}
                        Err(e) => self.note = Some((format!("No folder picker: {e}"), BAD)),
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.picking = None,
            }
        }
        if self.task.as_ref().is_some_and(|(_, t)| t.is_finished())
            && let (Some((to, task)), Some(rt)) = (self.task.take(), &self.rt)
        {
            self.note = Some(match rt.block_on(task) {
                Ok(Ok(())) => (format!("The game is kept in {} now.", display_path(&to)), TEAL),
                Ok(Err(e)) => (format!("Not moved: {e:#}"), BAD),
                Err(e) => (format!("Not moved: {e}"), BAD),
            });
        }
    }

    pub fn busy(&self) -> bool {
        self.picking.is_some() || self.task.is_some()
    }

    /// Open the picker on its own thread.
    fn pick(&mut self, from: &Path) {
        if self.demo || self.busy() {
            return;
        }
        self.note = None;
        self.pending = None;
        let (tx, rx) = mpsc::channel();
        let from = from.to_path_buf();
        std::thread::spawn(move || {
            let title = "Choose where SHARD/LINE keeps the game";
            let result = match vetf_launcher::setup::shell::pick_folder(title, None) {
                Ok(Some(dir)) => {
                    let to = gamedir::folder_for(&dir);
                    Ok(Some(Picked {
                        refused: gamedir::refuse(&from, &to),
                        found: gamedir::inspect(&to),
                        size: gamedir::game_size(&from),
                        free: gamedir::free_space(&to),
                        same_drive: gamedir::same_drive(&from, &to),
                        to,
                    }))
                }
                Ok(None) => Ok(None),
                Err(e) => Err(format!("{e:#}")),
            };
            let _ = tx.send(result);
        });
        self.picking = Some(rx);
    }

    fn picked(&mut self, p: Picked) {
        if let Some(why) = &p.refused {
            self.note = Some((why.clone(), BAD));
        } else if self.installed {
            self.pending = Some(p);
        } else {
            // Nothing installed yet: nothing to move, so the folder is used at once.
            self.start(p.to);
        }
    }

    fn start(&mut self, to: PathBuf) {
        let (Some(core), Some(rt)) = (self.core.clone(), self.rt.clone()) else { return };
        let target = to.clone();
        self.task = Some((to, rt.spawn(async move { core.set_game_dir(target).await })));
    }

    fn free(&self, dir: &Path) -> Option<u64> {
        if self.demo {
            // The friend's case: a full main drive.
            return Some(if dir.starts_with("C:") { 1_200_000_000 } else { 412_000_000_000 });
        }
        gamedir::free_space(dir)
    }

    fn notes(&self, ui: &mut egui::Ui) {
        if self.picking.is_some() {
            ui.label(text("Choose a folder in the window that opened…", body(12.5), TEXT_3));
        }
        if let Some((note, color)) = &self.note {
            ui.label(text(note, body(12.5), *color));
        }
    }

    /// The folder, the free space against the game's size, and CHANGE…: INSTALL's dialog and PLAY's first card.
    fn place(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        ui.horizontal(|ui| {
            ui.label(text(display_path(&s.game_dir), mono(12.5), TEXT));
            if button(ui, "CHANGE…", Kind::Ghost, vec2(96.0, 26.0), !self.busy()).clicked() {
                self.pick(&s.game_dir);
            }
        });
        let free = self.free(&s.game_dir);
        let need = s.latest.as_ref().map(|l| l.size);
        let line = match (free, need) {
            (Some(f), Some(n)) => {
                format!("{} free on this drive · the game needs {}", format_bytes(f), format_bytes(n))
            }
            (Some(f), None) => format!("{} free on this drive", format_bytes(f)),
            (None, Some(n)) => format!("The game needs {}", format_bytes(n)),
            (None, None) => String::new(),
        };
        let short = matches!((free, need), (Some(f), Some(n)) if f < n + n / 20);
        ui.label(text(line, body(12.5), if short { WARN } else { TEXT_3 }));
        if short {
            ui.label(text("Not enough room on this drive: CHANGE it to another drive.", semibold(12.5), WARN));
        }
    }

    /// INSTALL's dialog: where the game will go.
    pub fn dialog_row(&mut self, ui: &mut egui::Ui, s: Option<&Snapshot>) {
        let Some(s) = s else { return };
        ui.label(kicker("Game folder"));
        if s.current.is_some() {
            ui.label(text(display_path(&s.game_dir), mono(12.5), TEXT));
            ui.label(text("The game is installed there; PLAY > This PC > MOVE moves it.", body(12.5), TEXT_3));
        } else {
            self.place(ui, s);
        }
        self.notes(ui);
    }

    /// The player confirms the folder (INSTALL, RUN WITHOUT INSTALLING, DOWNLOAD HERE): the first download starts.
    pub fn confirm(&self) {
        if let Some(core) = &self.core {
            core.update_settings(|x| x.game_dir_confirmed = true);
        }
    }

    /// PLAY before the first download: the card that asks where the game goes.
    pub fn wants_first_card(s: &Snapshot) -> bool {
        s.current.is_none() && !s.settings.game_dir_confirmed && !s.publisher
    }

    pub fn first_card(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        card_with(ui, SURFACE, EMBER.gamma_multiply(0.5), |ui| {
            ui.label(kicker("Where the game goes"));
            ui.label(text(
                "Pick a drive with room for the game before it downloads. You can move it later from This PC.",
                body(13.5),
                TEXT_2,
            ));
            ui.add_space(6.0);
            self.place(ui, s);
            ui.add_space(8.0);
            if button(ui, "DOWNLOAD HERE", Kind::Primary, vec2(170.0, 36.0), !self.busy()).clicked() && !self.demo {
                self.confirm();
            }
            self.notes(ui);
        });
    }

    /// This PC: the game's folder, OPEN, MOVE… and MOVE's confirm.
    pub fn this_pc_row(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        ui.horizontal_wrapped(|ui| {
            ui.label(text("Game folder", body(12.5), TEXT_3));
            ui.label(text(display_path(&s.game_dir), mono(11.5), TEXT_2));
        });
        ui.horizontal(|ui| {
            if button(ui, "OPEN", Kind::Ghost, vec2(54.0, 24.0), true).clicked() && !self.demo {
                let _ = vetf_launcher::publish::open_folder(&s.game_dir);
            }
            let idle = matches!(s.job, Job::Idle | Job::Failed(_));
            let can = idle && !self.busy() && !self.game_running;
            let r = button(ui, "MOVE…", Kind::Ghost, vec2(70.0, 24.0), can);
            if r.clicked() {
                self.pick(&s.game_dir);
            }
            if self.game_running {
                r.on_disabled_hover_text("Close the game first.");
            } else if !idle {
                r.on_disabled_hover_text("Wait for the download to finish (or cancel it).");
            }
        });
        if let Some(p) = &self.pending {
            let (to, size, free, found, same) = (p.to.clone(), p.size, p.free, p.found.clone(), p.same_drive);
            let mut answer = None;
            card_with(ui, SURFACE_2, LINE_STRONG, |ui| {
                if found == Found::Game {
                    ui.label(text(
                        format!(
                            "{} already has SHARD/LINE in it. Use that copy? The game here stays where it is (OPEN \
                             shows it, to delete it).",
                            display_path(&to)
                        ),
                        body(12.5),
                        TEXT,
                    ));
                } else {
                    ui.label(text(
                        format!("Move the game ({}) to {}?", format_bytes(size), display_path(&to)),
                        body(12.5),
                        TEXT,
                    ));
                    if let Some(f) = free {
                        ui.label(text(format!("{} free there", format_bytes(f)), body(12.0), TEXT_3));
                    }
                }
                let room = same || found == Found::Game || free.is_none_or(|f| f >= size + size / 50);
                if !room {
                    ui.label(text("Not enough room there; pick another drive.", semibold(12.5), WARN));
                }
                ui.horizontal(|ui| {
                    let label = if found == Found::Game { "USE IT" } else { "MOVE" };
                    if button(ui, label, Kind::Secondary, vec2(90.0, 28.0), room).clicked() {
                        answer = Some(true);
                    }
                    if button(ui, "CANCEL", Kind::Ghost, vec2(80.0, 28.0), true).clicked() {
                        answer = Some(false);
                    }
                });
            });
            match answer {
                Some(true) if !self.demo => {
                    self.pending = None;
                    self.start(to);
                }
                Some(false) => self.pending = None,
                _ => {}
            }
        }
        self.notes(ui);
    }
}
