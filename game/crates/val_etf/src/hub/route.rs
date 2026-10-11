//! The ship console's routing (art/briefs/ship_hub/LAYOUT.md section 3): one console UI with two ways in.
//!
//! - **ESC anywhere in the ship** opens it on the last-used tab (PLAY the first time). In the pilot seat the camera
//!   tilts down onto the flight console; anywhere else it stays where Rain stands and the console opens over it.
//! - **F at a station** opens it on that station's tab (pilot seat: PLAY, comms: FRIENDS, ship's log: HISTORY,
//!   locker: LOADOUT, bunk: SETTINGS) and the camera frames the station. Seats without a tab (sofa, co-pilot) only
//!   sit.
//! - ESC again (or BACK) closes it; Rain is where she was.
//!
//! Everything here is plain data and functions, so the routing is tested without a window.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// The console's navbar, left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ConsoleTab {
    #[default]
    Play,
    Loadout,
    Friends,
    History,
    Settings,
    Quit,
}

impl ConsoleTab {
    pub const ALL: [ConsoleTab; 6] = [
        ConsoleTab::Play,
        ConsoleTab::Loadout,
        ConsoleTab::Friends,
        ConsoleTab::History,
        ConsoleTab::Settings,
        ConsoleTab::Quit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConsoleTab::Play => "Play",
            ConsoleTab::Loadout => "Loadout",
            ConsoleTab::Friends => "Friends",
            ConsoleTab::History => "History",
            ConsoleTab::Settings => "Settings",
            ConsoleTab::Quit => "Quit",
        }
    }

    /// The next (or previous) tab, wrapping.
    pub fn step(self, delta: i32) -> ConsoleTab {
        let i = Self::ALL.iter().position(|t| *t == self).unwrap_or(0) as i32;
        Self::ALL[(i + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}

/// What a station does with F (from its `hub.ron` entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationUse {
    /// Open the console on this tab, framed on the station.
    Console(ConsoleTab),
    /// Sit and look (the sofa, the co-pilot seat).
    Sit,
}

/// The console's state. `station` is the station whose framing the camera holds while it is open (an index into
/// `hub.ron` `stations`); `None` is ESC over the current view.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct ConsoleState {
    pub open: bool,
    pub tab: ConsoleTab,
    /// The tab ESC opens on: the last one used.
    pub last_tab: ConsoleTab,
    pub station: Option<usize>,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self { open: false, tab: ConsoleTab::Play, last_tab: ConsoleTab::Play, station: None }
    }
}

impl ConsoleState {
    /// ESC with the console closed: open on the last-used tab. `seat` is the station Rain sits at, if it has a
    /// console of its own (the pilot seat): the camera frames it, as the boot view's ESC tilts down onto the flight
    /// console.
    pub fn open_on_esc(&mut self, seat: Option<usize>) {
        self.open = true;
        self.tab = self.last_tab;
        self.station = seat;
    }

    /// F at a station with a tab: open on that tab, framed on the station.
    pub fn open_at_station(&mut self, station: usize, tab: ConsoleTab) {
        self.open = true;
        self.select(tab);
        self.station = Some(station);
    }

    /// A navbar pick (a click, Q / E): it is also the tab ESC opens on next time.
    pub fn select(&mut self, tab: ConsoleTab) {
        self.tab = tab;
        self.last_tab = tab;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.station = None;
    }
}

/// What an ESC press that reached the ship does (no screen over the console took it, nor a text field in it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscAction {
    OpenConsole,
    CloseConsole,
}

pub fn esc_action(state: &ConsoleState) -> EscAction {
    if state.open { EscAction::CloseConsole } else { EscAction::OpenConsole }
}

/// The station F reaches: the nearest interact point within `reach` of the eye and within `cone_deg` of the view
/// direction (the match's F rules, `interact.ron`). `points` are (station index, interact point).
pub fn aimed_station(eye: Vec3, view: Vec3, points: &[(usize, Vec3)], reach: f32, cone_deg: f32) -> Option<usize> {
    let view = view.normalize_or_zero();
    let cos = cone_deg.to_radians().cos();
    points
        .iter()
        .filter_map(|(i, p)| {
            let to = *p - eye;
            let d = to.length();
            (d <= reach && (d < 1e-3 || to.dot(view) / d >= cos)).then_some((*i, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// The faint ESC hint's opacity after `idle_s` seconds without input: nothing until `delay_s` (0 = never), then a
/// fade over `fade_s` up to `alpha`.
pub fn esc_hint_alpha(idle_s: f32, delay_s: f32, fade_s: f32, alpha: f32) -> f32 {
    if delay_s <= 0.0 || idle_s < delay_s {
        return 0.0;
    }
    let t = if fade_s <= 0.0 { 1.0 } else { ((idle_s - delay_s) / fade_s).clamp(0.0, 1.0) };
    alpha * t * t * (3.0 - 2.0 * t)
}

/// Smoothstep from 0 to 1 over `duration` seconds (the camera's ease between framings).
pub fn ease(t: f32, duration: f32) -> f32 {
    if duration <= 0.0 {
        return 1.0;
    }
    let x = (t / duration).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_navbar_wraps() {
        assert_eq!(ConsoleTab::Play.step(1), ConsoleTab::Loadout);
        assert_eq!(ConsoleTab::Play.step(-1), ConsoleTab::Quit);
        assert_eq!(ConsoleTab::Quit.step(1), ConsoleTab::Play);
        let labels: Vec<_> = ConsoleTab::ALL.iter().map(|t| t.label().to_uppercase()).collect();
        assert_eq!(labels, ["PLAY", "LOADOUT", "FRIENDS", "HISTORY", "SETTINGS", "QUIT"], "LAYOUT.md's navbar");
    }

    /// ESC opens the console on PLAY the first time, then on the last tab used; ESC again closes it.
    #[test]
    fn esc_opens_the_console_on_the_last_tab() {
        let mut c = ConsoleState::default();
        assert_eq!(esc_action(&c), EscAction::OpenConsole);
        c.open_on_esc(None);
        assert!(c.open);
        assert_eq!((c.tab, c.station), (ConsoleTab::Play, None), "first time: PLAY, over the current view");
        assert_eq!(esc_action(&c), EscAction::CloseConsole);
        c.select(ConsoleTab::History);
        c.close();
        assert!(!c.open);
        c.open_on_esc(Some(0));
        assert_eq!((c.tab, c.station), (ConsoleTab::History, Some(0)), "last tab; framed on the seat's console");
    }

    /// F at a station opens its own tab and makes it the one ESC comes back to.
    #[test]
    fn a_station_opens_its_tab() {
        let mut c = ConsoleState::default();
        c.open_at_station(3, ConsoleTab::Loadout);
        assert_eq!((c.open, c.tab, c.station), (true, ConsoleTab::Loadout, Some(3)));
        c.close();
        assert_eq!(c.station, None);
        c.open_on_esc(None);
        assert_eq!(c.tab, ConsoleTab::Loadout);
    }

    #[test]
    fn f_reaches_the_nearest_station_in_view() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let ahead = Vec3::NEG_Z;
        let points = [(0, Vec3::new(0.0, 1.4, -2.0)), (1, Vec3::new(0.0, 1.4, -1.2)), (2, Vec3::new(1.5, 1.4, 0.0))];
        assert_eq!(aimed_station(eye, ahead, &points, 2.2, 25.0), Some(1), "nearer of the two ahead");
        assert_eq!(aimed_station(eye, Vec3::X, &points, 2.2, 25.0), Some(2), "turned to the side one");
        assert_eq!(aimed_station(eye, Vec3::Z, &points, 2.2, 25.0), None, "nothing behind");
        assert_eq!(aimed_station(eye, ahead, &points[..1], 1.5, 25.0), None, "out of reach");
    }

    #[test]
    fn the_esc_hint_waits_then_fades_in() {
        assert_eq!(esc_hint_alpha(7.9, 8.0, 0.6, 0.5), 0.0);
        assert_eq!(esc_hint_alpha(8.0, 8.0, 0.6, 0.5), 0.0);
        assert!((esc_hint_alpha(8.3, 8.0, 0.6, 0.5) - 0.25).abs() < 1e-4, "half way through the fade");
        assert_eq!(esc_hint_alpha(60.0, 8.0, 0.6, 0.5), 0.5);
        assert_eq!(esc_hint_alpha(60.0, 0.0, 0.6, 0.5), 0.0, "0 turns it off");
    }

    #[test]
    fn the_ease_runs_from_0_to_1() {
        assert_eq!(ease(0.0, 0.4), 0.0);
        assert_eq!(ease(0.2, 0.4), 0.5);
        assert_eq!(ease(1.0, 0.4), 1.0);
        assert_eq!(ease(0.0, 0.0), 1.0);
    }
}
