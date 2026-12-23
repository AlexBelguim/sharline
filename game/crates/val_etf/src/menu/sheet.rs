//! The menu's pages (and the HUD's, `hud/sheet.rs`) for `--ui-sheet` (`ui_sheet.rs`), in order: a name and what puts it up.

use super::front::Half;
use super::ship::{Mode, sample};
use super::{Focus, MenuState, NavItem, Page, Sub};
use crate::hud::sheet::{Sample, put_up};
use crate::lobby::{Sample as Lobby, put_up as lobby};
use crate::screens::SettingsTab;
use crate::settings::sheet as settings;
use crate::world_loot::sheet::{Sample as Bag, gun_parts, put_up as bag};
use bevy::prelude::*;
use vetf_net::MatchMode;
use vetf_sim::data::AttachmentCategory;

pub(crate) type Sheet = (&'static str, fn(&mut World));

pub(crate) const PAGES: [Sheet; 43] = [
    ("menu_extraction", |w| front(w, Half::Extraction)),
    ("menu_casual", |w| front(w, Half::Casual)),
    ("menu_quests_first", |w| quest(w, 0)),
    ("menu_quests", |w| quest(w, 2)),
    ("menu_quests_locked", |w| quest(w, 8)),
    ("menu_ship", |w| sample(w, Mode::Look, None)),
    ("menu_ship_machine", |w| sample(w, Mode::Look, Some(0))),
    ("menu_ship_jar", |w| sample(w, Mode::Look, Some(99))),
    ("menu_ship_still", |w| sample(w, Mode::Look, Some(1))),
    ("menu_ship_recipes", |w| sample(w, Mode::Make, Some(2))),
    ("menu_ship_shop", |w| sample(w, Mode::Shop, None)),
    ("menu_ship_build", |w| sample(w, Mode::Place(1), None)),
    ("menu_join", |w| over(w, Half::Extraction, Sub::Join)),
    ("menu_options", |w| over(w, Half::Extraction, Sub::Host)),
    ("menu_options_casual", |w| over(w, Half::Casual, Sub::Host)),
    ("lobby_raid", |w| lobby(w, Lobby::Raid)),
    ("lobby_match", |w| lobby(w, Lobby::Match)),
    ("lobby_everyone", |w| lobby(w, Lobby::Everyone)),
    ("lobby_rules", |w| lobby(w, Lobby::Rules)),
    ("lobby_rules_guest", |w| lobby(w, Lobby::Guest)),
    ("hud_raid", |w| put_up(w, Sample::Raid)),
    ("hud_hurt", |w| put_up(w, Sample::Hurt)),
    ("hud_match", |w| put_up(w, Sample::Match)),
    ("bag_drawer", |w| bag(w, Bag::Drawer)),
    ("bag_wreck", |w| bag(w, Bag::Wreck)),
    ("bag_alone", |w| bag(w, Bag::Alone)),
    ("bag_royale", |w| bag(w, Bag::Royale)),
    ("stash", |w| bag(w, Bag::Stash)),
    ("stash_parts", |w| bag(w, Bag::StashParts)),
    ("stash_new", |w| bag(w, Bag::StashNew)),
    ("gun_parts", |w| gun_parts(w, "ar7_mako", AttachmentCategory::Under, Some(1), false)),
    ("gun_parts_sight", |w| gun_parts(w, "ar7_mako", AttachmentCategory::Optic, None, false)),
    ("gun_parts_builds", |w| gun_parts(w, "ar7_mako", AttachmentCategory::Optic, Some(0), true)),
    ("gun_parts_pistol", |w| gun_parts(w, "fp57_wren", AttachmentCategory::Mag, None, false)),
    ("settings_play", |w| settings(w, SettingsTab::Gameplay, 3, false)),
    ("settings_mouse", |w| settings(w, SettingsTab::MouseAim, 2, false)),
    ("settings_crosshair", |w| settings(w, SettingsTab::Crosshair, 3, false)),
    ("settings_keys", |w| settings(w, SettingsTab::Keybinds, 10, true)),
    ("settings_picture", |w| settings(w, SettingsTab::Video, 12, false)),
    ("settings_sound", |w| settings(w, SettingsTab::Audio, 2, false)),
    ("settings_hud", |w| settings(w, SettingsTab::Hud, 13, false)),
    // Last: a film stays up.
    ("film", crate::film::sheet),
    ("film_skip", crate::film::sheet_skip),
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
