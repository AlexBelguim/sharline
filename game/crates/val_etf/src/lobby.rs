//! The lobby (hub spec 05): the room before a match, in the menu's look (`menu/room.rs` draws it). A raid, a campaign
//! mission, free-for-all and the battle royale show one crew and the place they are going to; a match between two sides
//! shows both, with the slash between them. The host starts it, adds and removes bots and changes the rules on a page of
//! their own (the mode, MAG CHECK, the snapshot rate and the upload it costs, the steppers); everyone else reads them
//! there, live, and presses READY. It is a screen over the match while the match is in `MatchPhase::Lobby`, so the match
//! underneath takes no input; START, or the end of a match (back here), moves everyone on.
//!
//! Not yet: chat, moving or kicking players.

use crate::AppState;
use crate::config::{Cli, Data};
use crate::invite::{CopyInvite, InviteCopied, JoinInfo};
use crate::menu::room::{self, Control, Crew, Mark, Piece, Place, Room, RoomRoot, Rules, RulesPage, SeatLine, Set};
use crate::net::{NetRequest, Role, Session};
use crate::screens::{EscPress, EscSystems, Screen, ScreenRoot, Screens, screen_on_top};
use crate::ui_kit::*;
use bevy::prelude::*;
use lightyear::prelude::client::Client;
use lightyear::prelude::{Controlled, MessageSender};
use vetf_net::*;
use vetf_sim::data::Variant;
use vetf_sim::level::Team;

pub struct LobbyPlugin;

impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RulesOpen>().add_systems(
            Update,
            (
                follow_phase,
                // Esc on the rules goes back to the lobby.
                rules_esc.in_set(EscSystems::Top).run_if(screen_on_top(Screen::Lobby)),
                // Esc does nothing here: LEAVE leaves (the screens over the lobby close with Esc as usual). In the
                // host's ship Esc closes it to walk the ship (Esc there opens it again).
                keep_esc.in_set(EscSystems::Top).run_if(screen_on_top(Screen::Lobby)).run_if(not(lobby_in_ship)),
                buttons,
                mode_toggle,
                mag_check_toggle,
                variant_toggle,
                circle_speed_toggle,
                bot_skill_toggle,
                mission_toggle,
                difficulty_toggle,
                snapshot_toggle,
                setting_steppers.after(kit_controls),
                rows_follow_mode,
                demo,
                refresh.run_if(room::ready),
                show_rules,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LobbyBtn {
    Leave,
    Loadout,
    SwitchTeam,
    Ready,
    Start,
    Copy,
    /// The host's test bots (`bots.rs`).
    AddBot,
    RemoveBot,
    /// The rules page, and back.
    Rules,
    Done,
}

/// The rules page is open.
#[derive(Resource, Default)]
struct RulesOpen(bool);

/// The host's MODE control in the match settings (team deathmatch or free-for-all).
#[derive(Component, Clone)]
struct ModeToggle;

/// The host's MAG CHECK control in the match settings (the estimate or exact rounds).
#[derive(Component, Clone)]
struct MagCheckToggle;

/// The host's VARIANT control in the match settings (Standard, SKYSHOT or LAUNCHERS).
#[derive(Component, Clone)]
struct VariantToggle;

/// The host's CIRCLE SPEED control (the battle royale).
#[derive(Component, Clone)]
struct CircleSpeedToggle;

/// The host's BOT SKILL control (every mode; ENEMIES A5).
#[derive(Component, Clone)]
struct BotSkillToggle;

/// The host's campaign MISSION control (the missions in campaign order; those on another map hidden).
#[derive(Component, Clone)]
struct MissionToggle;

/// The host's campaign DIFFICULTY control (STANDARD, HARD, IRON; CAMPAIGN.md 4.4).
#[derive(Component, Clone)]
struct DifficultyToggle;

/// A control of the rules page that only some matches have (the deathmatches' VARIANT, the battle royale's CIRCLE SPEED).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowFor {
    All,
    /// Everything but a raid, which has one mode.
    Match,
    Deathmatch,
    Royale,
    Campaign,
    Step(MatchSetting),
}

impl RowFor {
    fn shown(self, m: &MatchState) -> bool {
        // a raid has no score, and one life
        let gone = [MatchSetting::ScoreLimit, MatchSetting::RespawnS, MatchSetting::KillRefillMags];
        match self {
            RowFor::All => true,
            RowFor::Match => !m.settings.raid,
            RowFor::Deathmatch => m.mode.is_deathmatch() && !m.settings.raid,
            RowFor::Royale => m.mode.is_royale(),
            RowFor::Campaign => m.mode.is_campaign(),
            RowFor::Step(s) => m.offers(s) && !(m.settings.raid && gone.contains(&s)),
        }
    }
}

/// DIFFICULTY's options, in the toggle's order.
const DIFFICULTIES: [vetf_sim::campaign::Difficulty; 3] = vetf_sim::campaign::Difficulty::ALL;

/// The host's SNAPSHOTS control in the match settings (`net.ron`'s `snapshot_rates`, those above the match's
/// tick rate disabled).
#[derive(Component, Clone)]
struct SnapshotToggle;

/// One of the host's setting steppers in the match settings (item C): it asks the host for the new value, then
/// follows the match.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SettingStepper(MatchSetting);

/// The host's steppers, in the panel's order (two to a row), with their labels.
const STEPPERS: [(MatchSetting, &str); 8] = [
    (MatchSetting::ScoreLimit, "Score to win"),
    (MatchSetting::TimeLimitMin, "Minutes"),
    (MatchSetting::MaxPlayers, "Most players"),
    (MatchSetting::RespawnS, "Seconds to respawn"),
    (MatchSetting::KillRefillMags, "Magazines back per kill"),
    (MatchSetting::GearBudget, "Loadout points"),
    (MatchSetting::Bots, "Bots"),
    (MatchSetting::Machines, "Groups of machines"),
];

/// CIRCLE SPEED's options, in the toggle's order.
const CIRCLE_SPEEDS: [(vetf_sim::royale::CircleSpeed, &str); 3] = [
    (vetf_sim::royale::CircleSpeed::Slow, "Slow"),
    (vetf_sim::royale::CircleSpeed::Normal, "Normal"),
    (vetf_sim::royale::CircleSpeed::Fast, "Fast"),
];

/// BOT SKILL's options, in the toggle's order.
const BOT_SKILLS: [(vetf_sim::ai::BotSkill, &str); 4] = [
    (vetf_sim::ai::BotSkill::Recruit, "Recruit"),
    (vetf_sim::ai::BotSkill::Regular, "Regular"),
    (vetf_sim::ai::BotSkill::Veteran, "Veteran"),
    (vetf_sim::ai::BotSkill::Elite, "Elite"),
];

/// A stepper's value and limits for the match `m` (the steppers' units: whole minutes and seconds). MAX PLAYERS
/// goes from 2 to the mode's seats and HOST GAME's `slots`, by 2 with teams; the others use `rules.ron`
/// `lobby_settings`.
fn stepper_for(data: &vetf_sim::GameData, m: &MatchState, setting: MatchSetting, slots: u32) -> StepperValue {
    let value = m.setting(setting) as i32;
    match data.rules.lobby_settings.get(setting) {
        Some(r) => StepperValue { value, min: r.min as i32, max: r.max as i32, step: r.step as i32 },
        None => StepperValue {
            value,
            min: 2,
            max: crate::server::mode_max_players(data, m.mode, slots) as i32,
            step: if m.has_teams() { 2 } else { 1 },
        },
    }
}

/// VARIANT's options, in the toggle's order.
const VARIANTS: [(Variant, &str); 3] =
    [(Variant::Standard, "Standard"), (Variant::Skyshot, "Skyshot"), (Variant::Launchers, "Launchers")];

/// What the variant changes, as everyone reads it (LAUNCHERS' speed from `rules.ron`).
fn variant_line(data: &vetf_sim::GameData, v: Variant) -> String {
    match v {
        Variant::Standard => String::new(),
        Variant::Skyshot => "Skyshot: low gravity, Warden only, one shot kills".into(),
        Variant::Launchers => {
            let mult = data.rules.variant(v).map_or(1.0, |r| r.move_speed_mult);
            let faster = ((mult - 1.0) * 100.0).round() as i32;
            format!("Launchers: grenade launchers only, no jetpack, run {faster:+} %")
        }
    }
}

/// The loadout of a variant with its own: the gun everyone carries, no shield and no throwables.
fn variant_loadout(data: &vetf_sim::GameData, v: Variant) -> Option<String> {
    let r = data.rules.variant(v)?;
    let l = r.fixed_loadout.as_ref()?;
    let gun = data.weapon(&l.weapon).map_or(l.weapon.clone(), |w| match v {
        Variant::Skyshot => "Warden with a 6–12× sight".to_string(),
        _ => w.name.clone(),
    });
    let shield = if l.shield { "a shield" } else { "no shield" };
    let throws = if r.throwables.total() == 0 { ", no throwables" } else { "" };
    Some(format!("Everyone carries the same: {gun}, {shield}{throws}"))
}

/// MAG CHECK's options, in the toggle's order.
const MAG_CHECKS: [(MagCheckMode, &str); 2] = [(MagCheckMode::Estimate, "Estimate"), (MagCheckMode::Exact, "Exact")];

fn mag_check_line(mode: MagCheckMode) -> &'static str {
    match mode {
        MagCheckMode::Estimate => "Estimate",
        MagCheckMode::Exact => "Exact, with a round counter",
    }
}

/// The label of `value` in a toggle's options.
fn name_in<T: PartialEq + Copy>(options: &[(T, &'static str)], value: T) -> &'static str {
    options.iter().find(|o| o.0 == value).map_or("", |o| o.1)
}

fn at_in<T: PartialEq + Copy>(options: &[(T, &'static str)], value: T) -> usize {
    options.iter().position(|o| o.0 == value).unwrap_or(0)
}

/// "STANDARD" reads "Standard".
fn sentence_case(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())
}

/// The modes the host can switch the lobby between, in the toggle's order.
const MODES: [(MatchMode, &str); 5] = [
    (MatchMode::Tdm, "Team deathmatch"),
    (MatchMode::Ffa, "Free-for-all"),
    (MatchMode::Br, "Battle royale"),
    (MatchMode::Frontline, "Frontline"),
    (MatchMode::Campaign, "Campaign"),
];

/// A mode the lobby's MODE toggle offers on `map`: the ones its `maps.ron` entry lists (a map the registry does not
/// know: the deathmatches).
fn mode_on_map(reg: Option<&crate::hub::maps::MapRegistry>, map: &str, mode: MatchMode) -> bool {
    match reg.and_then(|r| r.map(map).map(|m| (r, m))) {
        Some((r, m)) => m.modes.iter().any(|id| r.mode(id).is_some_and(|s| s.mode == mode)),
        None => mode.is_deathmatch() && !mode.is_frontline(),
    }
}

/// The mode's name in the lobby and on the scoreboard.
pub fn mode_title(mode: MatchMode) -> &'static str {
    match mode {
        MatchMode::Tdm => "TEAM DEATHMATCH",
        MatchMode::Ffa => "FREE-FOR-ALL",
        MatchMode::Range => "GUN RANGE",
        MatchMode::Br => "BATTLE ROYALE",
        MatchMode::Frontline => "FRONTLINE",
        MatchMode::Campaign => "CAMPAIGN",
    }
}

/// The lobby is open exactly while the match is in its lobby phase.
/// The lobby is the host's ship (`hub::visitors`): the lobby screen can be closed to walk it.
fn lobby_in_ship(ship: Option<Res<crate::hub::ShipView>>) -> bool {
    ship.is_some_and(|s| s.lobby)
}

/// The lobby screen opens as the match enters its lobby (and goes as it leaves). In the host's ship it may be closed
/// to walk the ship; over the map it stays (it is reopened each frame).
fn follow_phase(
    matches: Query<&MatchState>,
    mut screens: ResMut<Screens>,
    ship: Option<Res<crate::hub::ShipView>>,
    mut was: Local<bool>,
) {
    let lobby = matches.iter().next().is_some_and(|m| m.phase == MatchPhase::Lobby);
    let entered = lobby && !*was;
    *was = lobby;
    let in_ship = ship.is_some_and(|s| s.lobby);
    if lobby && !screens.contains(Screen::Lobby) && (entered || !in_ship) {
        // Back from a finished match: whatever was open (the ESC menu, a loadout) makes way.
        screens.clear();
        screens.push(Screen::Lobby);
    } else if !lobby && screens.contains(Screen::Lobby) {
        screens.close(Screen::Lobby);
    }
}

fn rules_esc(mut esc: ResMut<EscPress>, mut open: ResMut<RulesOpen>) {
    if open.0 && esc.take() {
        open.0 = false;
    }
}

fn show_rules(open: Res<RulesOpen>, mut pages: Query<&mut Node, With<RulesPage>>) {
    let want = if open.0 { Display::Flex } else { Display::None };
    for mut node in &mut pages {
        if node.display != want {
            node.display = want;
        }
    }
}

fn keep_esc(mut esc: ResMut<EscPress>) {
    esc.take();
}

fn buttons(
    q: Query<(&Interaction, &LobbyBtn), Changed<Interaction>>,
    me: Query<&PlayerNet, With<Controlled>>,
    matches: Query<&MatchState>,
    mut screens: ResMut<Screens>,
    mut rules: ResMut<RulesOpen>,
    mut requests: MessageWriter<NetRequest>,
    mut copy: MessageWriter<CopyInvite>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() != Some(Screen::Lobby) {
        return;
    }
    for (i, b) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let send = match b {
            LobbyBtn::Leave => {
                requests.write(NetRequest::Leave { reason: None });
                None
            }
            LobbyBtn::Loadout => {
                // (a raid takes what is on the robot)
                let raid = matches.iter().next().is_some_and(|m| m.settings.raid);
                screens.push(if raid { Screen::Inventory } else { Screen::Loadout });
                None
            }
            LobbyBtn::Copy => {
                copy.write(CopyInvite);
                None
            }
            LobbyBtn::Rules | LobbyBtn::Done => {
                rules.0 = *b == LobbyBtn::Rules;
                None
            }
            LobbyBtn::SwitchTeam => Some(LobbyAction::SwitchTeam),
            LobbyBtn::Ready => Some(LobbyAction::Ready(!me.iter().next().is_some_and(|n| n.ready))),
            LobbyBtn::Start => Some(LobbyAction::Start),
            LobbyBtn::AddBot => Some(LobbyAction::AddBot),
            LobbyBtn::RemoveBot => Some(LobbyAction::RemoveBot),
        };
        if let Some(action) = send {
            for mut s in &mut senders {
                s.send::<ReliableChannel>(action);
            }
        }
    }
}

/// The host's MODE toggle: a click asks the host to switch the lobby (the toggle then follows the match's
/// mode, so a refused switch, e.g. too many players for free-for-all, springs back).
fn mode_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<&Children, With<ModeToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<ModeToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
    mut options: Query<(&SegOption, &mut Node)>,
    registry: Option<Res<crate::hub::maps::MapRegistry>>,
    mut commands: Commands,
) {
    let Some(map) = matches.iter().next().map(|m| m.map.clone()) else {
        return;
    };
    // Only the modes the map offers (the battle royale on Landfall Valley).
    for children in &toggles {
        for child in children.iter() {
            if let Ok((opt, mut node)) = options.get_mut(child) {
                commands.entity(child).remove::<Disabled>();
                let on = MODES.get(opt.0).is_some_and(|(mode, _)| mode_on_map(registry.as_deref(), &map, *mode));
                let display = if on { Display::Flex } else { Display::None };
                if node.display != display {
                    node.display = display;
                }
            }
        }
    }
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some((mode, _)) = MODES.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetMode(*mode));
            }
        }
    }
    // Follow the match (not while a click is on its way).
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = MODES.iter().position(|(mode, _)| *mode == m.mode).unwrap_or(0);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's MAG CHECK toggle: a click asks the host to change the match setting; the toggle then follows the
/// match (like MODE).
#[allow(clippy::type_complexity)]
fn mag_check_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<(), With<MagCheckToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<MagCheckToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some((mode, _)) = MAG_CHECKS.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetMagCheck(*mode));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = MAG_CHECKS.iter().position(|(mode, _)| *mode == m.mag_check).unwrap_or(0);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's VARIANT toggle: a click asks the host to change it; the toggle then follows the match (like MAG
/// CHECK).
#[allow(clippy::type_complexity)]
fn variant_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<(), With<VariantToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<VariantToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some((variant, _)) = VARIANTS.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetVariant(*variant));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = VARIANTS.iter().position(|(v, _)| *v == m.settings.variant).unwrap_or(0);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// Whether a lobby button shows: SWITCH TEAM with teams, ADD BOT while a seat is free, REMOVE BOT while there is a
/// bot, LOADOUT unless the variant's loadout is all its own (LAUNCHERS; SKYSHOT lets players pick the optic), the
/// rest always. The one place that decides it: a second system used to hide LOADOUT every frame while `refresh`
/// showed it again four times a second, so in SKYSHOT and LAUNCHERS it flickered and could be clicked.
fn lobby_btn_shown(b: LobbyBtn, data: &vetf_sim::GameData, m: &MatchState, seats: usize, bots: usize) -> bool {
    match b {
        // The campaign's players are all one squad.
        LobbyBtn::SwitchTeam => m.has_teams() && !m.mode.is_campaign(),
        // The battle royale steps its BOTS instead.
        LobbyBtn::AddBot => !m.mode.is_royale() && crate::bots::can_add_bot(m.max_players, seats),
        LobbyBtn::RemoveBot => !m.mode.is_royale() && bots > 0,
        LobbyBtn::Loadout => data.rules.loadout_screen(m.settings.variant),
        LobbyBtn::Leave | LobbyBtn::Ready | LobbyBtn::Start | LobbyBtn::Copy | LobbyBtn::Rules | LobbyBtn::Done => true,
    }
}

/// The host's CIRCLE SPEED toggle (the battle royale): a click asks the host to change it; the toggle then follows
/// the match (like VARIANT).
#[allow(clippy::type_complexity)]
fn circle_speed_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<(), With<CircleSpeedToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<CircleSpeedToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some((speed, _)) = CIRCLE_SPEEDS.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetCircleSpeed(*speed));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = CIRCLE_SPEEDS.iter().position(|(s, _)| *s == m.settings.circle_speed).unwrap_or(1);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's BOT SKILL toggle: a click asks the host to change it; the toggle then follows the match (like CIRCLE
/// SPEED).
#[allow(clippy::type_complexity)]
fn bot_skill_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<(), With<BotSkillToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<BotSkillToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some((skill, _)) = BOT_SKILLS.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetBotSkill(*skill));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = BOT_SKILLS.iter().position(|(s, _)| *s == m.settings.bot_skill).unwrap_or(1);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's campaign MISSION toggle: a click asks the host for that mission (one on the lobby's map); the toggle
/// follows the match. Missions on other maps are hidden (they are hosted on their own map).
#[allow(clippy::type_complexity)]
fn mission_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<&Children, With<MissionToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<MissionToggle>>,
    mut options: Query<(&SegOption, &mut Node)>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    let Some(m) = matches.iter().next() else { return };
    let order = crate::campaign::data().in_order();
    let map = m.map.trim().to_ascii_lowercase();
    for children in &toggles {
        for child in children.iter() {
            if let Ok((opt, mut node)) = options.get_mut(child) {
                let on = order.get(opt.0).is_some_and(|(.., mf)| mf.map == map);
                let display = if on { Display::Flex } else { Display::None };
                if node.display != display {
                    node.display = display;
                }
            }
        }
    }
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetMission(opt.0 as u8));
            }
        }
    }
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = m.settings.campaign.mission as usize;
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's campaign DIFFICULTY toggle (like BOT SKILL).
#[allow(clippy::type_complexity)]
fn difficulty_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), Changed<Interaction>>,
    toggles: Query<(), With<DifficultyToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut asked: Local<f32>,
    mut groups: Query<&mut SegValue, With<DifficultyToggle>>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some(d) = DIFFICULTIES.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetDifficulty(*d));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    if time.elapsed_secs() - *asked < 1.0 {
        return;
    }
    let want = DIFFICULTIES.iter().position(|d| *d == m.settings.campaign.difficulty).unwrap_or(0);
    for mut v in &mut groups {
        if v.0 != want {
            v.0 = want;
        }
    }
}

/// A LOANER kit as the lobby reads it: "AR-7 Mako, FP-57 Wren, shield II".
fn loaner_line(data: &vetf_sim::GameData, k: &vetf_sim::campaign::LoanerKit) -> String {
    let gun = |id: &str| data.weapon(id).map_or(id.to_string(), |w| w.name.clone());
    let mut parts = vec![gun(&k.weapon)];
    parts.extend(k.sidearm.as_deref().map(gun));
    parts.push(crate::loadout::tank_name(k.tank).replace("NO SHIELD", "no shield").replace("SHIELD", "shield"));
    parts.join(", ")
}

/// The host's controls follow the lobby's mode ([`RowFor::shown`]).
fn rows_follow_mode(matches: Query<&MatchState>, mut rows: Query<(&RowFor, &mut Node)>) {
    let Some(m) = matches.iter().next() else { return };
    for (row, mut node) in &mut rows {
        let want = if row.shown(m) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
}

/// The host's SNAPSHOTS toggle: a click asks the host to change the match setting; the toggle then follows the
/// match (like MODE), with the rates above the match's tick rate disabled.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn snapshot_toggle(
    presses: Query<(&Interaction, &SegOption, &ChildOf), (Changed<Interaction>, Without<Disabled>)>,
    toggles: Query<(), With<SnapshotToggle>>,
    screens: Res<Screens>,
    time: Res<Time>,
    data: Res<Data>,
    mut asked: Local<f32>,
    mut groups: Query<(&mut SegValue, &Children), With<SnapshotToggle>>,
    segs: Query<(&SegOption, Has<Disabled>)>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
    mut commands: Commands,
) {
    let rates = &data.net.snapshot_rates;
    if screens.top() == Some(Screen::Lobby) {
        for (i, opt, parent) in &presses {
            if *i != Interaction::Pressed || !toggles.contains(parent.parent()) {
                continue;
            }
            let Some(hz) = rates.get(opt.0) else { continue };
            *asked = time.elapsed_secs();
            for mut s in &mut senders {
                s.send::<ReliableChannel>(LobbyAction::SetSnapshotHz(*hz as u16));
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    for (mut v, kids) in &mut groups {
        for kid in kids.iter() {
            let Ok((opt, disabled)) = segs.get(kid) else { continue };
            let off = rates.get(opt.0).is_none_or(|hz| *hz > m.tick_hz as u32);
            if off && !disabled {
                commands.entity(kid).insert(Disabled);
            } else if !off && disabled {
                commands.entity(kid).remove::<Disabled>();
            }
        }
        let want = rates.iter().position(|hz| *hz == m.snapshot_hz as u32).unwrap_or(0);
        if time.elapsed_secs() - *asked >= 1.0 && v.0 != want {
            v.0 = want;
        }
    }
}

/// The host's setting steppers: a press on − / + (the kit has already stepped the value within its limits) asks
/// the host for the new value; otherwise, a second after the last press, each stepper follows the match (a
/// refused or clamped value springs back), with − / + disabled at the limits.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn setting_steppers(
    presses: Query<(&Interaction, &ChildOf), (Changed<Interaction>, With<StepperButton>)>,
    mut steppers: Query<(&SettingStepper, &mut StepperValue, &Children)>,
    cells: Query<&Children>,
    mut texts: Query<&mut Text, With<StepperText>>,
    step_buttons: Query<(Entity, &StepperButton, Has<Disabled>)>,
    screens: Res<Screens>,
    time: Res<Time>,
    data: Res<Data>,
    hosted: Option<Res<crate::server::HostedMatch>>,
    mut asked: Local<f32>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
    mut commands: Commands,
) {
    if screens.top() == Some(Screen::Lobby) {
        for (i, parent) in &presses {
            if *i != Interaction::Pressed {
                continue;
            }
            let Ok((setting, v, _)) = steppers.get(parent.parent()) else { continue };
            *asked = time.elapsed_secs();
            let action = LobbyAction::SetSetting(setting.0, v.value.max(0) as u32);
            for mut s in &mut senders {
                s.send::<ReliableChannel>(action);
            }
        }
    }
    let Some(m) = matches.iter().next() else { return };
    let slots = hosted.map_or(m.max_players, |h| h.slots);
    let follow = time.elapsed_secs() - *asked >= 1.0;
    for (setting, mut v, kids) in &mut steppers {
        let want = stepper_for(&data, m, setting.0, slots);
        let want = if follow { want } else { StepperValue { value: v.value, ..want } };
        if *v != want {
            *v = want;
        }
        for cell in kids.iter() {
            for t in cells.get(cell).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default() {
                if let Ok(mut text) = texts.get_mut(t) {
                    let shown = v.value.to_string();
                    if text.0 != shown {
                        text.0 = shown;
                    }
                }
            }
            if let Ok((e, b, disabled)) = step_buttons.get(cell) {
                let at_limit = (b.0 < 0 && v.value <= v.min) || (b.0 > 0 && v.value >= v.max);
                if at_limit && !disabled {
                    commands.entity(e).insert(Disabled);
                } else if !at_limit && disabled {
                    commands.entity(e).remove::<Disabled>();
                }
            }
        }
    }
}

/// The host's upload for the players in the lobby (bots and the host's own player cost none, but their state is
/// in every snapshot), and whether it is high.
fn lobby_upload(data: &vetf_sim::GameData, snapshot_hz: u32, seats: &[Seat]) -> (f32, bool) {
    let remote = seats.iter().filter(|s| !s.bot && !s.host).count() as u32;
    let mbit = data.net.host_upload_mbit(snapshot_hz, seats.len() as u32, remote);
    (mbit, data.net.upload_is_high(mbit))
}

/// `--demo-ui lobby-ready | lobby-switch | lobby-start | lobby-ffa`: press READY; SWITCH TEAM then READY; READY
/// then START MATCH; or (the host) switch to free-for-all, READY and START MATCH, a few seconds in (demo runs
/// ignore the desktop's mouse), to test the lobby over the network. `loadout-pick:...` readies and starts
/// after picking a loadout.
fn demo(
    cli: Res<Cli>,
    time: Res<Time>,
    screens: Res<Screens>,
    mut step: Local<usize>,
    players: Query<&PlayerNet>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    let plan: &[(f32, LobbyAction)] = match cli.demo_ui.as_deref() {
        Some("lobby-ready") => &[(4.0, LobbyAction::Ready(true))],
        Some("lobby-switch") => &[(4.0, LobbyAction::SwitchTeam), (5.0, LobbyAction::Ready(true))],
        Some("lobby-start") => &[(4.0, LobbyAction::Ready(true)), (7.0, LobbyAction::Start)],
        // The host switches a team deathmatch lobby to free-for-all, readies and starts it.
        Some("lobby-ffa") => {
            &[(4.0, LobbyAction::SetMode(MatchMode::Ffa)), (5.0, LobbyAction::Ready(true)), (12.0, LobbyAction::Start)]
        }
        // After picking a loadout on the Loadout screen (`loadout::demo_open`): READY, then START once a joiner
        // has readied too (or after a minute alone).
        Some(d) if d.starts_with("loadout-pick") => &[(9.0, LobbyAction::Ready(true)), (18.0, LobbyAction::Start)],
        _ => return,
    };
    let Some((at, action)) = plan.get(*step) else { return };
    let waiting_for_others = cli.demo_ui.as_deref().is_some_and(|d| d.starts_with("loadout-pick"))
        && *action == LobbyAction::Start
        && time.elapsed_secs() < 60.0
        && (players.iter().count() < 2 || players.iter().any(|n| !n.ready));
    if screens.contains(Screen::Lobby) && time.elapsed_secs() >= *at && !waiting_for_others {
        *step += 1;
        info!("--demo-ui: {action:?}");
        for mut s in &mut senders {
            s.send::<ReliableChannel>(*action);
        }
    }
}

/// One player's seat.
#[derive(Clone)]
struct Seat {
    id: u64,
    name: String,
    me: bool,
    host: bool,
    team: Option<Team>,
    ping_ms: u16,
    ready: bool,
    /// A test bot the host runs.
    bot: bool,
}

impl Seat {
    /// The host starts the match, so nobody waits for the host's READY.
    fn set(&self) -> bool {
        self.ready || self.host || self.bot
    }

    fn line(&self) -> SeatLine {
        let line = match (self.host, self.bot, self.ready) {
            (true, ..) => "Host",
            (_, true, _) => "Bot",
            (.., true) => "Ready",
            _ => "Not ready",
        };
        let mark = match (self.me, self.set()) {
            (true, _) => Mark::Me,
            (_, true) => Mark::Ready,
            _ => Mark::Waiting,
        };
        let ping = (!self.me && !self.bot).then(|| format!("{} ms", self.ping_ms));
        SeatLine { name: self.name.clone(), line: line.into(), ping, mark }
    }
}

/// "3 of 5 are here, 2 are ready".
fn here_line(here: usize, of: usize, ready: usize) -> String {
    let are = |n: usize| if n == 1 { "is" } else { "are" };
    let end = match ready {
        _ if here == 0 => return format!("Nobody here yet, {of} open"),
        r if r == here => ", all ready".to_string(),
        r => format!(", {r} {} ready", are(r)),
    };
    format!("{here} of {of} {} here{end}", are(here))
}

/// A list of seats: the host first, then in join order, then the open ones up to `of`.
fn crew(title: &str, mut members: Vec<&Seat>, of: usize) -> Crew {
    members.sort_by_key(|s| (!s.host, s.id));
    let ready = members.iter().filter(|s| s.set()).count();
    let open = SeatLine { name: "Open".into(), line: String::new(), ping: None, mark: Mark::Open };
    let line = here_line(members.len(), of, ready);
    let mut seats: Vec<SeatLine> = members.iter().map(|s| s.line()).collect();
    seats.resize(of.max(seats.len()), open);
    Crew { title: title.into(), line, seats }
}

/// The kill refill: how many magazines a kill tops up.
fn refill_line(mags: u8) -> &'static str {
    match mags {
        0 => "None",
        1 => "1 magazine",
        _ => "2 magazines",
    }
}

fn upload_line(mbit: f32, high: bool, players: usize) -> String {
    if mbit <= 0.0 {
        return "No upload while nobody else is on the network".into();
    }
    let end = if high { ". That is high for many home connections" } else { "" };
    format!("About {mbit:.1} Mbit/s of upload with {players} players{end}")
}

/// Why there is no invite to copy, or the address itself. Nothing while the invite is ready: "Copy invite" says it.
fn invite_line(join: &JoinInfo) -> String {
    match join {
        JoinInfo::None | JoinInfo::Ready { .. } => String::new(),
        JoinInfo::Preparing { .. } => "The invite is ready in a few seconds".into(),
        JoinInfo::Unavailable { lan: Some(_), .. } => {
            "No internet invite. Friends on your network can still join".into()
        }
        JoinInfo::Unavailable { lan: None, .. } => "Friends can't join: there is no network connection".into(),
        JoinInfo::Address { addr, lan_only: true } => format!("Friends on your network join with {addr}"),
        JoinInfo::Address { addr, lan_only: false } => format!("Friends join with {addr}"),
        JoinInfo::FriendsOnly { .. } => "Only friends can join, from Friends or by your invite".into(),
        JoinInfo::Offline => "Offline. Nobody can join this game".into(),
    }
}

/// What the room is made from.
struct Here<'a> {
    data: &'a vetf_sim::GameData,
    m: &'a MatchState,
    seats: &'a [Seat],
    join: JoinInfo,
    copied: bool,
    host: bool,
    /// The map's name and its picture (`maps.ron`).
    map: (String, Option<String>),
    /// The campaign mission on it was finished before, in so many seconds.
    done: Option<Option<f32>>,
}

/// Everything the lobby shows.
fn room(h: &Here) -> Room {
    let (m, data) = (h.m, h.data);
    let max = m.max_players as usize;
    let of_team = |t: Team| h.seats.iter().filter(|s| s.team == Some(t)).collect::<Vec<_>>();
    let mine = h.seats.iter().find(|s| s.me).and_then(|s| s.team).unwrap_or(Team::A);
    let other = if mine == Team::A { Team::B } else { Team::A };
    let sides = m.has_teams() && !m.mode.is_campaign();
    let raid = m.settings.raid;
    let (crew_, against) = match (sides, raid) {
        (true, false) => (
            crew("Your side", of_team(mine), (max / 2).max(1)),
            Some(crew("Their side", of_team(other), (max / 2).max(1))),
        ),
        (true, true) => (crew("Your crew", of_team(mine), (max / 2).max(1)), None),
        _ if m.mode.is_campaign() => (crew("Your crew", h.seats.iter().collect(), max), None),
        _ => (crew("Players", h.seats.iter().collect(), max), None),
    };
    let mut place = place(h);
    let rivals = of_team(other);
    if raid && sides && !rivals.is_empty() {
        let names: Vec<&str> = rivals.iter().map(|s| s.name.as_str()).collect();
        place.note = format!("Raiding against you: {}. {}", names.join(", "), place.note);
    }
    let bots = h.seats.iter().filter(|s| s.bot).count();
    let ready = h.seats.iter().any(|s| s.me && s.ready);
    use LobbyBtn::*;
    let buttons = [Leave, Loadout, SwitchTeam, Ready, Start, Copy, AddBot, RemoveBot, Rules]
        .into_iter()
        .filter(|b| match b {
            Copy => h.join.copy_text().is_some(),
            Start | AddBot | RemoveBot => h.host,
            Ready => !h.host,
            _ => true,
        })
        .filter(|b| lobby_btn_shown(*b, data, m, h.seats.len(), bots))
        .map(|b| {
            let words = match b {
                Leave => "Leave",
                Loadout => "Inventory",
                SwitchTeam => "Switch side",
                Ready if ready => "Cancel ready",
                Ready => "Ready",
                Start if raid => "Start the raid",
                Start if m.mode.is_campaign() => "Start the mission",
                Start => "Start the match",
                Copy if h.copied => "Copied",
                Copy if matches!(h.join, JoinInfo::Ready { .. }) => "Copy invite",
                Copy => "Copy address",
                AddBot => "Add a bot",
                RemoveBot => "Remove a bot",
                Rules if h.host => "Change the rules",
                Rules => "Read the rules",
                Done => "Done",
            };
            (b, words.to_string())
        })
        .collect();
    // the port's own pictures from the menu; elsewhere the map's
    let picture = match h.map.1.clone() {
        Some(p) if !m.map.starts_with("harbour_front") => p,
        _ if raid => "ui/menu/extraction.jpg".into(),
        _ => "ui/menu/casual.jpg".into(),
    };
    let note = if h.host { "" } else { "The host starts it" };
    Room {
        host: h.host,
        picture,
        crew: crew_,
        against,
        place,
        invite: invite_line(&h.join),
        note: note.into(),
        buttons,
        rules: rules(h),
    }
}

/// Where everyone is going, and what it is.
fn place(h: &Here) -> Place {
    let (m, map) = (h.m, h.map.0.as_str());
    let minutes = m.setting(MatchSetting::TimeLimitMin);
    let mode = name_in(&MODES, m.mode);
    let habits = format!(
        "{} bots, mag check on {}",
        name_in(&BOT_SKILLS, m.settings.bot_skill),
        if m.mag_check == MagCheckMode::Exact { "exact rounds" } else { "estimate" }
    );
    if m.mode.is_campaign() {
        let cd = crate::campaign::data();
        let Some(mf) = crate::campaign::mission_of(m) else {
            return Place { title: map.into(), text: "No mission plays on this map.".into(), note: String::new() };
        };
        let mut note = vec![format!("Difficulty: {}.", sentence_case(m.settings.campaign.difficulty.label()))];
        if !mf.enemies.is_empty() {
            note.push(format!("Out there: {}.", mf.enemies.join(", ")));
        }
        if let Some(k) = cd.kit(mf) {
            note.push(format!("You are lent {}.", loaner_line(h.data, k)));
        }
        note.push(match h.done {
            Some(Some(s)) => format!("Done before, best {}:{:02}.", s.round() as u32 / 60, s.round() as u32 % 60),
            Some(None) => "Done before.".into(),
            None => "Not done yet.".into(),
        });
        return Place { title: mf.title.clone(), text: mf.brief.clone(), note: note.join(" ") };
    }
    if m.settings.raid {
        let text =
            format!("A raid of {minutes} minutes. What you carry is only yours once you are out, your own gear too.");
        return Place { title: map.into(), text, note: habits };
    }
    if m.mode.is_royale() {
        let text = format!(
            "Battle royale, everyone alone, about {} minutes. Drop in with a pistol and find the rest. The last robot \
             standing wins.",
            royale_minutes(m)
        );
        return Place { title: map.into(), text, note: habits };
    }
    let who = if m.has_teams() { "First side" } else { "First" };
    let what = if m.mode.is_frontline() { "points" } else { "kills" };
    Place {
        title: format!("{mode} on {map}"),
        text: format!("{who} to {} {what}, or the most after {minutes} minutes", m.score_limit),
        note: variant_line(h.data, m.settings.variant),
    }
}

/// How long a battle royale takes at the lobby's circle speed.
fn royale_minutes(m: &MatchState) -> u32 {
    let royale = crate::royale::royale();
    ((royale.circle.total_s(m.settings.circle_speed) + royale.pick_s + royale.drop.total_s()) / 60.0).round() as u32
}

/// The rules as they are read, and the lines under the host's controls.
fn rules(h: &Here) -> Rules {
    let (m, data) = (h.m, h.data);
    let raid = m.settings.raid;
    let players = h.seats.len();
    let (mbit, high) = lobby_upload(data, m.snapshot_hz as u32, h.seats);
    // What everyone picks in this mode: one shield tank and one ammo type for six magazines, within the points (the
    // host's setting).
    let own = variant_loadout(data, m.settings.variant);
    let loadout = match (own, data.rules.fixed_loadout(m.mode), m.gear_budget()) {
        _ if m.mode.is_campaign() => crate::campaign::mission_of(m)
            .and_then(|mf| crate::campaign::data().kit(mf))
            .map_or("Your own".into(), |k| loaner_line(data, k)),
        _ if m.mode.is_royale() => "Your frame and a pistol, find the rest".into(),
        (Some(own), ..) => own,
        (_, Some(k), Some(pts)) => {
            format!("Any shield, one ammo type, {} magazines, {pts} points", k.mags)
        }
        _ => "Any shield, ammo per magazine".to_string(),
    };
    let mut rows: Vec<(&'static str, String)> = vec![("Map", h.map.0.clone())];
    if !raid {
        rows.push(("Mode", name_in(&MODES, m.mode).into()));
    }
    if RowFor::Deathmatch.shown(m) {
        let v = variant_line(data, m.settings.variant);
        rows.push(("Variant", if v.is_empty() { "Standard".into() } else { v }));
    }
    if m.mode.is_campaign() {
        let cd = crate::campaign::data();
        let d = m.settings.campaign.difficulty;
        let spec = cd.campaign.difficulty(d);
        rows.push(("Difficulty", sentence_case(d.label())));
        let frames = spec.frames_per_player.map_or("no limit".into(), |n| format!("{n} frames each"));
        rows.push((
            "Respawn",
            match spec.respawn_s {
                Some(s) => format!("A new pod after {} s, {frames}", s.round() as u32),
                None => "None. If everyone is down the mission fails".into(),
            },
        ));
    }
    if m.mode.is_royale() {
        let phases = crate::royale::royale().circle.phases.len();
        let speed = name_in(&CIRCLE_SPEEDS, m.settings.circle_speed);
        rows.push(("Circle", format!("{speed}, {phases} phases, about {} minutes", royale_minutes(m))));
        rows.push(("Respawn", "None".into()));
    }
    for (setting, label) in STEPPERS {
        if RowFor::Step(setting).shown(m) {
            let v = match setting {
                MatchSetting::KillRefillMags => refill_line(m.settings.kill_refill_mags).into(),
                s => m.setting(s).to_string(),
            };
            rows.push((label, v));
        }
    }
    rows.push(("Loadout", loadout.clone()));
    rows.push(("Bot skill", name_in(&BOT_SKILLS, m.settings.bot_skill).into()));
    rows.push(("Mag check", mag_check_line(m.mag_check).into()));
    rows.push(("Updates", format!("{} a second, the match runs at {} Hz", m.snapshot_hz, m.tick_hz)));
    Rules {
        rows,
        variant: variant_line(data, m.settings.variant),
        loadout: format!("Loadout: {loadout}"),
        upload: upload_line(mbit, high, players),
    }
}

/// The host's controls: the ones beside each other on the navy side, and the ones on the picture.
fn controls(
    data: &vetf_sim::GameData,
    m: &MatchState,
    reg: Option<&crate::hub::maps::MapRegistry>,
) -> (Vec<Set>, Vec<Set>) {
    fn set<C: Component + Clone>(
        m: &MatchState,
        label: &'static str,
        row: RowFor,
        marker: C,
        options: Vec<(String, bool)>,
        on: usize,
    ) -> Set {
        Set {
            label,
            control: Control::Pick(options, on),
            shown: row.shown(m),
            under: None,
            row,
            tag: Box::new(move |e| {
                e.insert(marker.clone());
            }),
        }
    }
    fn all<T>(options: &[(T, &'static str)]) -> Vec<(String, bool)> {
        options.iter().map(|o| (o.1.to_string(), true)).collect()
    }
    let s = &m.settings;
    let modes = MODES.iter().map(|(mode, l)| (l.to_string(), mode_on_map(reg, &m.map, *mode))).collect();
    let map = m.map.trim().to_ascii_lowercase();
    let missions = crate::campaign::data().in_order();
    let missions = missions.iter().map(|(c, n, mf)| (format!("{c}-{n} {}", mf.title), mf.map == map)).collect();
    let difficulties = DIFFICULTIES.iter().map(|d| (sentence_case(d.label()), true)).collect();
    let difficulty = DIFFICULTIES.iter().position(|d| *d == s.campaign.difficulty).unwrap_or(0);
    let left = vec![
        set(m, "Mode", RowFor::Match, ModeToggle, modes, at_in(&MODES, m.mode)),
        Set {
            under: Some(Piece::Variant),
            ..set(m, "Variant", RowFor::Deathmatch, VariantToggle, all(&VARIANTS), at_in(&VARIANTS, s.variant))
        },
        set(m, "Mission", RowFor::Campaign, MissionToggle, missions, s.campaign.mission as usize),
        set(m, "Difficulty", RowFor::Campaign, DifficultyToggle, difficulties, difficulty),
        set(
            m,
            "Circle speed",
            RowFor::Royale,
            CircleSpeedToggle,
            all(&CIRCLE_SPEEDS),
            at_in(&CIRCLE_SPEEDS, s.circle_speed),
        ),
        set(m, "Mag check", RowFor::All, MagCheckToggle, all(&MAG_CHECKS), at_in(&MAG_CHECKS, m.mag_check)),
        set(m, "Bot skill", RowFor::All, BotSkillToggle, all(&BOT_SKILLS), at_in(&BOT_SKILLS, s.bot_skill)),
    ];
    let mut right: Vec<Set> = STEPPERS
        .iter()
        .map(|(setting, label)| {
            let (setting, row) = (*setting, RowFor::Step(*setting));
            Set {
                label,
                control: Control::Step(stepper_for(data, m, setting, m.max_players)),
                shown: row.shown(m),
                under: None,
                row,
                tag: Box::new(move |e| {
                    e.insert(SettingStepper(setting));
                }),
            }
        })
        .collect();
    let rates = &data.net.snapshot_rates;
    let hz = rates.iter().map(|hz| (format!("{hz} Hz"), true)).collect();
    let on = rates.iter().position(|hz| *hz == m.snapshot_hz as u32).unwrap_or(0);
    right.push(Set {
        under: Some(Piece::Upload),
        ..set(m, "Updates sent to each player", RowFor::All, SnapshotToggle, hz, on)
    });
    (left, right)
}

/// Four times a second (and at once when it opens): the lobby as it stands, laid again where its words changed.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn refresh(
    screens: Res<Screens>,
    players: Query<(&PlayerId, &PlayerInfo, Option<&PlayerNet>, Has<Controlled>)>,
    matches: Query<&MatchState>,
    session: Res<Session>,
    data: Res<Data>,
    copied: Res<InviteCopied>,
    time: Res<Time>,
    (progress, registry): (
        Option<Res<crate::campaign::save::CampaignProgress>>,
        Option<Res<crate::hub::maps::MapRegistry>>,
    ),
    mut paint: room::Paint,
    mut open: ResMut<RulesOpen>,
    mut roots: Query<(Entity, &mut RoomRoot)>,
    pieces: Query<(Entity, &Piece)>,
    mut btns: Query<(&LobbyBtn, &Children, &mut Node)>,
    mut texts: Query<&mut Text>,
    mut next: Local<f32>,
    mut commands: Commands,
) {
    if !screens.contains(Screen::Lobby) || (!roots.is_empty() && time.elapsed_secs() < *next) {
        return;
    }
    *next = time.elapsed_secs() + 0.25;
    let Some(m) = matches.iter().next() else { return };
    let seats: Vec<Seat> = players
        .iter()
        .map(|(id, info, net, me)| Seat {
            id: id.0,
            name: info.name.clone(),
            me,
            host: id.0 == 0,
            team: info.team,
            ping_ms: net.map_or(0, |n| n.ping_ms),
            ready: net.is_some_and(|n| n.ready),
            bot: info.bot,
        })
        .collect();
    let spec = registry.as_ref().and_then(|r| r.map(&m.map));
    let record = crate::campaign::mission_of(m)
        .and_then(|mf| progress.as_ref().and_then(|p| p.0.missions.get(&mf.id)))
        .filter(|r| r.done);
    let want = room(&Here {
        data: &data,
        m,
        seats: &seats,
        join: JoinInfo::of(&session, data.net.port),
        copied: copied.recent(time.elapsed_secs()),
        host: session.role == Role::Host,
        map: (
            spec.map_or_else(|| crate::showhome_v3::map_title(&m.map).to_string(), |s| s.name.clone()),
            spec.map(|s| s.thumbnail.clone()),
        ),
        done: record.map(|r| r.best_s),
    });
    if let Some((root, mut shown)) = roots.iter_mut().next() {
        if shown.0.same_page(&want) {
            if shown.0 == want {
                return;
            }
            for (e, piece) in &pieces {
                if piece.changed(&shown.0, &want) {
                    commands.entity(e).despawn_children().with_children(|c| paint.fill(c, &want, *piece));
                }
            }
            for (b, children, mut node) in &mut btns {
                if *b == LobbyBtn::Done {
                    continue;
                }
                let words = want.button(*b);
                let display = if words.is_some() { Display::Flex } else { Display::None };
                if node.display != display {
                    node.display = display;
                }
                for c in children.iter() {
                    if let (Ok(mut t), Some(words)) = (texts.get_mut(c), words)
                        && t.0 != words
                    {
                        t.0 = words.into();
                    }
                }
            }
            shown.0 = want;
            return;
        }
        commands.entity(root).despawn();
    } else {
        open.0 = false;
    }
    let depth = screens.iter().position(|s| s.same_kind(Screen::Lobby)).unwrap_or(0) as i32;
    let sets = controls(&data, m, registry.as_deref());
    let root = room::spawn(&mut commands, &mut paint, &want, 100 + depth * 10, open.0, sets);
    commands.entity(root).insert(ScreenRoot(Screen::Lobby));
}

/// The lobbies in `--ui-sheet`'s pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sample {
    Raid,
    Match,
    Everyone,
    Rules,
    Guest,
}

fn sample_match(d: &vetf_sim::GameData, sample: Sample) -> MatchState {
    let mode = if sample == Sample::Everyone { MatchMode::Ffa } else { MatchMode::Tdm };
    let mut settings = d.rules.tdm.settings();
    settings.raid = sample == Sample::Raid;
    if settings.raid {
        settings.time_limit_s = 25.0 * 60.0;
    }
    MatchState {
        mode,
        map: "harbour_front".into(),
        score_a: 0,
        score_b: 0,
        score_limit: d.rules.tdm.score_limit,
        time_left_s: settings.time_limit_s,
        phase: MatchPhase::Lobby,
        lobby_name: String::new(),
        max_players: 10,
        rules: d.rules.rulesets.tdm,
        mag_check: Default::default(),
        tick_hz: 120,
        snapshot_hz: 60,
        settings,
    }
}

fn sample_seats(sample: Sample) -> Vec<Seat> {
    let guest = sample == Sample::Guest;
    let all = [
        ("Player", Team::A, 0, false, false),
        ("Mara", Team::A, 24, true, false),
        ("Tobi", Team::A, 38, false, false),
        ("Vesper", Team::B, 31, true, false),
        ("Wren", Team::B, 0, false, true),
    ];
    all.into_iter()
        .enumerate()
        .filter(|(i, _)| *i < 3 || sample != Sample::Raid)
        .map(|(i, (name, team, ping_ms, ready, bot))| Seat {
            id: i as u64,
            name: name.into(),
            me: i == if guest { 1 } else { 0 },
            host: i == 0,
            team: (sample != Sample::Everyone).then_some(team),
            ping_ms,
            ready,
            bot,
        })
        .collect()
}

/// Put a lobby up for a picture, over whatever was up before.
pub(crate) fn put_up(world: &mut World, sample: Sample) {
    let old: Vec<Entity> = world.query_filtered::<Entity, With<RoomRoot>>().iter(world).collect();
    for e in old {
        world.despawn(e);
    }
    let mut roots = world.query_filtered::<&mut Node, Without<ChildOf>>();
    for mut n in roots.iter_mut(world) {
        n.display = Display::None;
    }
    let d = vetf_sim::GameData::embedded();
    let m = sample_match(&d, sample);
    let seats = sample_seats(sample);
    let want = room(&Here {
        data: &d,
        m: &m,
        seats: &seats,
        join: JoinInfo::Ready { invite: String::new(), lan: None },
        copied: false,
        host: sample != Sample::Guest,
        map: ("Harbour Front".into(), None),
        done: None,
    });
    let laid = world.run_system_cached_with(
        |In((want, m, open)): In<(Room, MatchState, bool)>, mut commands: Commands, mut paint: room::Paint| {
            let sets = controls(&vetf_sim::GameData::embedded(), &m, None);
            room::spawn(&mut commands, &mut paint, &want, 100, open, sets);
        },
        (want, m, matches!(sample, Sample::Rules | Sample::Guest)),
    );
    if let Err(e) = laid {
        error!("ui sheet: the lobby: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// VARIANT offers every variant, LAUNCHERS among them; its rows say what it changes, from the data.
    #[test]
    fn the_variant_toggle_offers_launchers_and_says_what_it_is() {
        let d = vetf_sim::GameData::embedded();
        assert_eq!(VARIANTS.map(|(v, _)| v), Variant::ALL, "every variant, in order");
        let row = variant_line(&d, Variant::Launchers);
        assert!(row.starts_with("Launchers") && row.contains("no jetpack") && row.contains("+18 %"), "{row}");
        let own = |v| variant_loadout(&d, v).unwrap_or_default();
        assert!(own(Variant::Launchers).ends_with("no shield, no throwables"), "{}", own(Variant::Launchers));
        assert!(own(Variant::Skyshot).contains("Warden with a 6–12× sight, no shield"), "{}", own(Variant::Skyshot));
        assert_eq!(variant_loadout(&d, Variant::Standard), None);
    }

    /// The lobby's upload counts every player's state in each snapshot, sent to the players on the network only:
    /// alone with bots it is nothing, and 9 friends at 120 snapshots is high.
    #[test]
    fn the_lobby_estimates_the_hosts_upload_for_its_players() {
        let d = vetf_sim::GameData::embedded();
        let seat = |id: u64, host: bool, bot: bool| Seat {
            id,
            name: String::new(),
            me: host,
            host,
            team: None,
            ping_ms: 0,
            ready: false,
            bot,
        };
        let alone: Vec<Seat> =
            std::iter::once(seat(0, true, false)).chain((1..4).map(|i| seat(i, false, true))).collect();
        assert_eq!(lobby_upload(&d, 120, &alone), (0.0, false));
        let full: Vec<Seat> = (0..10).map(|i| seat(i, i == 0, false)).collect();
        let (at30, high30) = lobby_upload(&d, 30, &full);
        let (at120, high120) = lobby_upload(&d, 120, &full);
        assert!(!high30 && high120, "{at30} {at120}");
        assert_eq!(upload_line(5.46, false, 10), "About 5.5 Mbit/s of upload with 10 players");
    }

    /// The host's steppers start from the match (rules.ron's values) within their ranges: MAX PLAYERS up to the
    /// mode's seats and HOST GAME's slots, by 2 with teams; every setting has one stepper.
    #[test]
    fn the_setting_steppers_follow_the_match_and_its_limits() {
        let d = vetf_sim::GameData::embedded();
        let m = MatchState {
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: d.rules.tdm.score_limit,
            time_left_s: d.rules.tdm.time_limit_s,
            phase: MatchPhase::Lobby,
            lobby_name: String::new(),
            max_players: 10,
            rules: d.rules.rulesets.tdm,
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: d.rules.tdm.settings(),
        };
        assert_eq!(STEPPERS.map(|(s, _)| s), MatchSetting::ALL);
        let r = d.rules.lobby_settings;
        let score = stepper_for(&d, &m, MatchSetting::ScoreLimit, 10);
        assert_eq!(
            score,
            StepperValue { value: 50, min: r.score_limit.min as i32, max: r.score_limit.max as i32, step: 5 }
        );
        assert_eq!(stepper_for(&d, &m, MatchSetting::TimeLimitMin, 10).value, 10, "600 s is 10 minutes");
        assert_eq!(stepper_for(&d, &m, MatchSetting::KillRefillMags, 10).max, 2);
        assert_eq!(
            stepper_for(&d, &m, MatchSetting::MaxPlayers, 10),
            StepperValue { value: 10, min: 2, max: 10, step: 2 }
        );
        assert_eq!(stepper_for(&d, &m, MatchSetting::MaxPlayers, 6).max, 6, "HOST GAME opened 6");
        let ffa = MatchState { mode: MatchMode::Ffa, max_players: 8, ..m.clone() };
        assert_eq!(
            stepper_for(&d, &ffa, MatchSetting::MaxPlayers, 10),
            StepperValue { value: 8, min: 2, max: 8, step: 1 }
        );
        assert_eq!((refill_line(0), refill_line(1), refill_line(2)), ("None", "1 magazine", "2 magazines"));
    }

    /// The bug (user: "in this mode the loadout button bugs in the menu"): in SKYSHOT the LOADOUT button flickered,
    /// hidden every frame by one system and shown four times a second by `refresh`. Now one rule decides every
    /// button, and LOADOUT shows wherever the Loadout screen has something to pick: Standard, and SKYSHOT (its optic),
    /// never LAUNCHERS.
    #[test]
    fn the_loadout_button_follows_the_variant_from_one_rule() {
        let d = vetf_sim::GameData::embedded();
        let base = MatchState {
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: d.rules.tdm.score_limit,
            time_left_s: d.rules.tdm.time_limit_s,
            phase: MatchPhase::Lobby,
            lobby_name: String::new(),
            max_players: 10,
            rules: d.rules.rulesets.tdm,
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: d.rules.tdm.settings(),
        };
        let with = |variant| MatchState { settings: MatchSettings { variant, ..base.settings }, ..base.clone() };
        for (variant, shown) in [(Variant::Standard, true), (Variant::Skyshot, true), (Variant::Launchers, false)] {
            assert_eq!(lobby_btn_shown(LobbyBtn::Loadout, &d, &with(variant), 3, 0), shown, "{variant:?}");
        }
        // The other buttons keep their rules.
        let ffa = MatchState { mode: MatchMode::Ffa, ..base.clone() };
        assert!(
            !lobby_btn_shown(LobbyBtn::SwitchTeam, &d, &ffa, 3, 0)
                && lobby_btn_shown(LobbyBtn::SwitchTeam, &d, &base, 3, 0)
        );
        assert!(
            !lobby_btn_shown(LobbyBtn::AddBot, &d, &base, 10, 0) && lobby_btn_shown(LobbyBtn::AddBot, &d, &base, 9, 0)
        );
        assert!(
            lobby_btn_shown(LobbyBtn::RemoveBot, &d, &base, 3, 1)
                && !lobby_btn_shown(LobbyBtn::RemoveBot, &d, &base, 3, 0)
        );
    }

    /// The toggle offers both values, the estimate first (the default), and the row says what EXACT means.
    #[test]
    fn the_mag_check_setting_reads_estimate_by_default() {
        assert_eq!(MAG_CHECKS[0].0, MagCheckMode::default());
        assert_eq!(MAG_CHECKS.map(|(m, _)| m), MagCheckMode::ALL);
        assert_eq!(mag_check_line(MagCheckMode::default()), "Estimate");
        assert_eq!(mag_check_line(MagCheckMode::Exact), "Exact, with a round counter");
    }

    fn here<'a>(d: &'a vetf_sim::GameData, m: &'a MatchState, seats: &'a [Seat], host: bool) -> Here<'a> {
        Here {
            data: d,
            m,
            seats,
            join: JoinInfo::Ready { invite: "SL1-key".into(), lan: None },
            copied: false,
            host,
            map: ("Harbour Front".into(), None),
            done: None,
        }
    }

    /// A team match has both sides, yours first wherever you sit; a raid shows your crew only and says who is against
    /// you; free-for-all is one list.
    #[test]
    fn the_lobby_shows_your_side_first() {
        let d = vetf_sim::GameData::embedded();
        let m = sample_match(&d, Sample::Match);
        let mut seats = sample_seats(Sample::Match);
        let r = room(&here(&d, &m, &seats, true));
        assert_eq!(r.crew.line, "3 of 5 are here, 2 are ready", "the host counts as ready");
        assert_eq!((r.crew.seats.len(), r.crew.seats[4].mark), (5, Mark::Open));
        assert_eq!(r.against.as_ref().map(|s| s.line.as_str()), Some("2 of 5 are here, all ready"));
        for s in &mut seats {
            s.me = s.name == "Vesper";
        }
        let r = room(&here(&d, &m, &seats, false));
        assert_eq!(r.crew.seats[0].name, "Vesper");
        assert_eq!(r.against.map(|s| s.title), Some("Their side".into()));

        let raid = sample_match(&d, Sample::Raid);
        let r = room(&here(&d, &raid, &sample_seats(Sample::Match), true));
        assert!(r.against.is_none() && r.place.note.starts_with("Raiding against you: Vesper, Wren."), "{:?}", r.place);
        let ffa = sample_match(&d, Sample::Everyone);
        let r = room(&here(&d, &ffa, &sample_seats(Sample::Everyone), true));
        assert_eq!((r.crew.seats.len(), r.against), (10, None));
    }

    /// The host starts and changes the rules; everyone else readies and reads them.
    #[test]
    fn the_host_starts_and_the_others_ready() {
        let d = vetf_sim::GameData::embedded();
        let (m, seats) = (sample_match(&d, Sample::Match), sample_seats(Sample::Match));
        let host = room(&here(&d, &m, &seats, true));
        assert_eq!(host.button(LobbyBtn::Start), Some("Start the match"));
        assert_eq!((host.button(LobbyBtn::Ready), host.button(LobbyBtn::Rules)), (None, Some("Change the rules")));
        let guest = room(&here(&d, &m, &sample_seats(Sample::Guest), false));
        assert_eq!((guest.button(LobbyBtn::Start), guest.button(LobbyBtn::AddBot)), (None, None));
        assert_eq!((guest.button(LobbyBtn::Ready), guest.note.as_str()), (Some("Cancel ready"), "The host starts it"));
        assert!(!host.same_page(&guest));
    }

    /// A raid has one mode, no score and one life, so the host has no controls for them.
    #[test]
    fn a_raid_leaves_out_what_it_does_not_have() {
        let d = vetf_sim::GameData::embedded();
        let (raid, m) = (sample_match(&d, Sample::Raid), sample_match(&d, Sample::Match));
        for row in [RowFor::Match, RowFor::Deathmatch, RowFor::Step(MatchSetting::ScoreLimit)] {
            assert!(row.shown(&m) && !row.shown(&raid), "{row:?}");
        }
        assert!(RowFor::Step(MatchSetting::TimeLimitMin).shown(&raid));
        let (left, right) = controls(&d, &m, None);
        assert_eq!((left.len(), right.len()), (7, STEPPERS.len() + 1));
    }

    #[test]
    fn the_count_reads_well_for_one_and_for_none() {
        assert_eq!(here_line(1, 5, 1), "1 of 5 is here, all ready");
        assert_eq!(here_line(3, 5, 1), "3 of 5 are here, 1 is ready");
        assert_eq!(here_line(0, 5, 0), "Nobody here yet, 5 open");
    }
}
