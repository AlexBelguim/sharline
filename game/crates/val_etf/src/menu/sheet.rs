//! The menu's pages (and the HUD's, `hud/sheet.rs`) for `--ui-sheet` (`ui_sheet.rs`), in order: a name and what puts it up.

use super::front::Half;
use super::ship::{Mode, sample};
use super::{Focus, MenuState, NavItem, Page, Sub};
use crate::hud::sheet::{Sample, put_up};
use bevy::prelude::*;
use vetf_net::MatchMode;

pub(crate) type Sheet = (&'static str, fn(&mut World));

pub(crate) const PAGES: [Sheet; 15] = [
    ("menu_extraction", |w| front(w, Half::Extraction)),
    ("menu_casual", |w| front(w, Half::Casual)),
    ("menu_quests_first", |w| quest(w, 0)),
    ("menu_quests", |w| quest(w, 2)),
    ("menu_quests_locked", |w| quest(w, 5)),
    ("menu_ship", |w| sample(w, Mode::Look, None)),
    ("menu_ship_machine", |w| sample(w, Mode::Look, Some(0))),
    ("menu_ship_jar", |w| sample(w, Mode::Look, Some(99))),
    ("menu_ship_build", |w| sample(w, Mode::Place(1), None)),
    ("menu_join", |w| over(w, Half::Extraction, Sub::Join)),
    ("menu_options", |w| over(w, Half::Extraction, Sub::Host)),
    ("menu_options_casual", |w| over(w, Half::Casual, Sub::Host)),
    ("hud_raid", |w| put_up(w, Sample::Raid)),
    ("hud_hurt", |w| put_up(w, Sample::Hurt)),
    ("hud_match", |w| put_up(w, Sample::Match)),
];

fn front(world: &mut World, half: Half) {
    let mut s = world.resource_mut::<MenuState>();
    (s.half, s.casual, s.open, s.page) = (half, MatchMode::Tdm, false, Page::Raid);
    s.focus = Focus::Nav(NavItem::Play);
}

fn quest(world: &mut World, i: usize) {
    front(world, Half::Extraction);
    let mut s = world.resource_mut::<MenuState>();
    (s.page, s.quest) = (Page::Quests, i);
}

fn over(world: &mut World, half: Half, sub: Sub) {
    front(world, half);
    let mut s = world.resource_mut::<MenuState>();
    s.sub = sub;
    s.enter_flyout();
}
