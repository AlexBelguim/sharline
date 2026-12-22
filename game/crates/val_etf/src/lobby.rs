//! The lobby (hub spec 05, mockup 06): the room before a deathmatch. Team deathmatch shows both teams with
//! halo, ping and READY; free-for-all shows one player list with its seats (no teams, no SWITCH TEAM). Then
//! how friends join, with COPY; the match settings, where the host picks the mode, MAG CHECK and the snapshot rate
//! (with the upload it costs for the players in the lobby) and steps the score limit, time limit, MAX PLAYERS,
//! respawn timer, kill refill and loadout points (item C; everyone else reads them live); and LEAVE, LOADOUT,
//! SWITCH TEAM (teams only), READY and (host only) ADD BOT, REMOVE BOT and START MATCH. It is a screen over the match while the
//! match is in `MatchPhase::Lobby`, so the match underneath takes no input; START MATCH, or the end of a
//! match (back here), moves everyone on.
//!
//! Not yet: chat, moving or kicking players.

use crate::AppState;
use crate::config::{Cli, Data};
use crate::invite::{CopyInvite, InviteCopied, JoinInfo};
use crate::net::{NetRequest, Role, Session};
use crate::screens::{EscPress, EscSystems, Screen, ScreenRoot, Screens, screen_on_top};
use crate::ui_kit::*;
use crate::ui_kit::{bottom_bar as kit_bottom_bar, top_bar as kit_top_bar};
use bevy::prelude::*;
use lightyear::prelude::client::Client;
use lightyear::prelude::{Controlled, MessageSender};
use vetf_net::*;
use vetf_sim::data::Variant;
use vetf_sim::level::Team;

pub struct LobbyPlugin;

impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                follow_phase,
                spawn_root,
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
                refresh,
                map_card,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum LobbyBtn {
    Leave,
    Loadout,
    SwitchTeam,
    Ready,
    Start,
    Copy,
    /// The host's test bots (`bots.rs`).
    AddBot,
    RemoveBot,
}

/// The lobby name and the status line under it.
#[derive(Component)]
struct LobbyName;
#[derive(Component)]
struct LobbyStatus;
/// A team's column (rebuilt).
#[derive(Component)]
struct TeamCol(Team);
/// How friends join (rebuilt), and the COPY button's row.
#[derive(Component)]
struct JoinBox;
/// The match settings (rebuilt: they come from the replicated match).
#[derive(Component)]
struct SettingsBox;
/// "2/3 READY" next to START MATCH.
#[derive(Component)]
struct ReadyCount;
/// Shown to non-hosts where START MATCH is.
#[derive(Component)]
struct WaitingForHost;
/// The host's MODE control in the match settings (team deathmatch or free-for-all).
#[derive(Component)]
struct ModeToggle;

/// The host's MAG CHECK control in the match settings (the estimate or exact rounds).
#[derive(Component)]
struct MagCheckToggle;

/// The host's VARIANT control in the match settings (Standard, SKYSHOT or LAUNCHERS).
#[derive(Component)]
struct VariantToggle;

/// The host's CIRCLE SPEED control (the battle royale).
#[derive(Component)]
struct CircleSpeedToggle;

/// The host's BOT SKILL control (every mode; ENEMIES A5).
#[derive(Component)]
struct BotSkillToggle;

/// The host's campaign MISSION control (the missions in campaign order; those on another map hidden).
#[derive(Component)]
struct MissionToggle;

/// The host's campaign DIFFICULTY control (STANDARD, HARD, IRON; CAMPAIGN.md 4.4).
#[derive(Component)]
struct DifficultyToggle;

/// A control row of the match settings that only some modes have (the deathmatches' VARIANT, the battle royale's
/// CIRCLE SPEED).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum RowFor {
    Deathmatch,
    Royale,
    Campaign,
}

impl RowFor {
    fn shown(self, mode: MatchMode) -> bool {
        match self {
            RowFor::Deathmatch => mode.is_deathmatch(),
            RowFor::Royale => mode.is_royale(),
            RowFor::Campaign => mode.is_campaign(),
        }
    }
}

/// DIFFICULTY's options, in the toggle's order.
const DIFFICULTIES: [vetf_sim::campaign::Difficulty; 3] = vetf_sim::campaign::Difficulty::ALL;

/// The host's SNAPSHOTS control in the match settings (`net.ron`'s `snapshot_rates`, those above the match's
/// tick rate disabled).
#[derive(Component)]
struct SnapshotToggle;

/// One of the host's setting steppers in the match settings (item C): it asks the host for the new value, then
/// follows the match.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SettingStepper(MatchSetting);

/// The host's steppers, in the panel's order (two to a row), with their labels.
const STEPPERS: [(MatchSetting, &str); 8] = [
    (MatchSetting::ScoreLimit, "Score limit"),
    (MatchSetting::TimeLimitMin, "Time · min"),
    (MatchSetting::MaxPlayers, "Max players"),
    (MatchSetting::RespawnS, "Respawn · s"),
    (MatchSetting::KillRefillMags, "Kill refill"),
    (MatchSetting::GearBudget, "Points"),
    (MatchSetting::Bots, "Bots"),
    (MatchSetting::Machines, "Machines"),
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

/// The VARIANT row in the match settings, as everyone reads it (LAUNCHERS' speed from `rules.ron`).
fn variant_row(data: &vetf_sim::GameData, v: Variant) -> String {
    match v {
        Variant::Standard => "STANDARD".into(),
        Variant::Skyshot => "SKYSHOT · LOW GRAVITY · WARDEN ONLY · ONE SHOT KILLS".into(),
        Variant::Launchers => {
            let mult = data.rules.variant(v).map_or(1.0, |r| r.move_speed_mult);
            let faster = ((mult - 1.0) * 100.0).round() as i32;
            format!("LAUNCHERS · GRENADE LAUNCHERS ONLY · NO JETPACK · RUN {faster:+} %")
        }
    }
}

/// The LOADOUT row for a variant with its own loadout: the gun everyone carries, no halo and no throwables.
fn variant_loadout_row(data: &vetf_sim::GameData, v: Variant) -> Option<String> {
    let r = data.rules.variant(v)?;
    let l = r.fixed_loadout.as_ref()?;
    let gun = data.weapon(&l.weapon).map_or(l.weapon.to_uppercase(), |w| match v {
        Variant::Skyshot => "WARDEN 6–12×".to_string(),
        _ => w.name.to_uppercase(),
    });
    let halo = if l.halo { "HALO" } else { "NO HALO" };
    let throws = if r.throwables.total() == 0 { " · NO THROWABLES" } else { "" };
    Some(format!("THE VARIANT'S OWN: {gun} · {halo}{throws}"))
}

/// MAG CHECK's options, in the toggle's order.
const MAG_CHECKS: [(MagCheckMode, &str); 2] = [(MagCheckMode::Estimate, "Estimate"), (MagCheckMode::Exact, "Exact")];

/// The MAG CHECK row in the match settings, as everyone reads it.
fn mag_check_row(mode: MagCheckMode) -> String {
    match mode {
        MagCheckMode::Estimate => "ESTIMATE".into(),
        MagCheckMode::Exact => "EXACT · ROUND COUNTER ON".into(),
    }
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

fn keep_esc(mut esc: ResMut<EscPress>) {
    esc.take();
}

fn spawn_root(
    screens: Res<Screens>,
    roots: Query<&ScreenRoot>,
    session: Res<Session>,
    (fonts, _images): (Res<UiFonts>, Res<UiImages>),
    data: Res<Data>,
    mut commands: Commands,
) {
    if !screens.contains(Screen::Lobby) || roots.iter().any(|r| r.0 == Screen::Lobby) {
        return;
    }
    let depth = screens.iter().position(|s| s.same_kind(Screen::Lobby)).unwrap_or(0) as i32;
    let host = session.role == Role::Host;
    let fonts = &*fonts;
    commands
        .spawn((
            ScreenRoot(Screen::Lobby),
            GlobalZIndex(100 + depth * 10),
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            // Ink and cel: the light sky under everything (text straight on the page is inked for it).
            BackgroundColor(SKY_4),
        ))
        .with_children(|r| {
            // Ink and cel (DIRECTION_LOG 54): the stepped sky behind the lobby.
            r.spawn(page_background(0.0, 0.0, [(0, 0.0), (0, 0.0), (0, 0.0)]));
            top_bar(r, fonts);
            // Teams: two columns, your team's colour is ALLY wherever it sits.
            r.spawn(Node {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0)],
                column_gap: px(20),
                width: px(1180),
                ..abs(Some(48.0), None, Some(124.0), None)
            })
            .with_children(|t| {
                t.spawn((TeamCol(Team::A), Node { flex_direction: FlexDirection::Column, ..default() }));
                t.spawn((TeamCol(Team::B), Node { flex_direction: FlexDirection::Column, ..default() }));
            });
            r.spawn(panel_of(
                PanelKind::Base,
                Node {
                    width: px(600),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(20), px(18)),
                    row_gap: px(10),
                    ..abs(None, Some(48.0), Some(124.0), None)
                },
            ))
            .with_children(|p| {
                p.spawn(fonts.role(TextRole::Subtitle, "Match settings"));
                if host {
                    // Only the host changes the mode; everyone sees it in the rows below.
                    p.spawn((ModeToggle, SegValue(0), toggle_box(UiRect::vertical(px(4))))).with_children(|t| {
                        for (i, (_, label)) in MODES.iter().enumerate() {
                            t.spawn((segment(fonts, label, TOGGLE, 34.0, false), SegOption(i)));
                        }
                    });
                    // MAG CHECK, a match rule: the estimate (the default) or exact rounds with a HUD counter.
                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(
                        |row| {
                            row.spawn(fonts.role(TextRole::RowLabel, "Mag check"));
                            row.spawn((MagCheckToggle, SegValue(0), toggle_box(UiRect::ZERO))).with_children(|t| {
                                for (i, (_, label)) in MAG_CHECKS.iter().enumerate() {
                                    t.spawn((segment(fonts, label, TOGGLE, 34.0, false), SegOption(i)));
                                }
                            });
                        },
                    );
                    // BOT SKILL (every mode): how well the bots spot, react, aim and track (REGULAR by default).
                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(
                        |row| {
                            row.spawn(fonts.role(TextRole::RowLabel, "Bot skill"));
                            row.spawn((BotSkillToggle, SegValue(1), toggle_box(UiRect::ZERO))).with_children(|t| {
                                for (i, (_, label)) in BOT_SKILLS.iter().enumerate() {
                                    t.spawn((segment(fonts, label, TOGGLE, 34.0, false), SegOption(i)));
                                }
                            });
                        },
                    );
                    // The campaign's MISSION and DIFFICULTY (the briefing card shows what they mean).
                    p.spawn((
                        RowFor::Campaign,
                        Node { align_items: AlignItems::Center, column_gap: px(14), ..default() },
                    ))
                    .with_children(|row| {
                        row.spawn(fonts.role(TextRole::RowLabel, "Mission"));
                        row.spawn((MissionToggle, SegValue(0), toggle_box(UiRect::ZERO))).with_children(|t| {
                            for (i, (c, n, mf)) in crate::campaign::data().in_order().iter().enumerate() {
                                let label = format!("{c}-{n} {}", mf.title);
                                t.spawn((segment(fonts, &label, TOGGLE, 34.0, false), SegOption(i)));
                            }
                        });
                    });
                    p.spawn((
                        RowFor::Campaign,
                        Node { align_items: AlignItems::Center, column_gap: px(14), ..default() },
                    ))
                    .with_children(|row| {
                        row.spawn(fonts.role(TextRole::RowLabel, "Difficulty"));
                        row.spawn((DifficultyToggle, SegValue(0), toggle_box(UiRect::ZERO))).with_children(|t| {
                            for (i, d) in DIFFICULTIES.iter().enumerate() {
                                t.spawn((segment(fonts, d.label(), TOGGLE, 34.0, false), SegOption(i)));
                            }
                        });
                    });
                    // CIRCLE SPEED (the battle royale): every wait and shrink of the circle scaled.
                    p.spawn((
                        RowFor::Royale,
                        Node { align_items: AlignItems::Center, column_gap: px(14), ..default() },
                    ))
                    .with_children(|row| {
                        row.spawn(fonts.role(TextRole::RowLabel, "Circle speed"));
                        row.spawn((CircleSpeedToggle, SegValue(1), toggle_box(UiRect::ZERO))).with_children(|t| {
                            for (i, (_, label)) in CIRCLE_SPEEDS.iter().enumerate() {
                                t.spawn((segment(fonts, label, TOGGLE, 34.0, false), SegOption(i)));
                            }
                        });
                    });
                    // VARIANT: Standard, SKYSHOT (low gravity, Warden only, one shot kills) or LAUNCHERS (grenade
                    // launchers only, no jetpack, faster). Works in both deathmatch modes.
                    p.spawn((
                        RowFor::Deathmatch,
                        Node { align_items: AlignItems::Center, column_gap: px(14), ..default() },
                    ))
                    .with_children(|row| {
                        row.spawn(fonts.role(TextRole::RowLabel, "Variant"));
                        row.spawn((VariantToggle, SegValue(0), toggle_box(UiRect::ZERO))).with_children(|t| {
                            for (i, (_, label)) in VARIANTS.iter().enumerate() {
                                t.spawn((segment(fonts, label, TOGGLE, 34.0, false), SegOption(i)));
                            }
                        });
                    });
                    // The steppers (item C), two to a row: the host's values; everyone else reads them below.
                    p.spawn(Node {
                        display: Display::Grid,
                        grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0)],
                        column_gap: px(18),
                        row_gap: px(8),
                        margin: UiRect::vertical(px(4)),
                        ..default()
                    })
                    .with_children(|g| {
                        for (setting, label) in STEPPERS {
                            g.spawn(Node {
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: px(10),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(fonts.role(TextRole::RowLabel, label));
                                // Placeholder limits: `setting_steppers` puts the match's on before it is seen.
                                row.spawn((stepper(fonts, 0, 0, 0, 1), SettingStepper(setting)));
                            });
                        }
                    });
                    // SNAPSHOTS: smoother other players for more of the host's upload (the row below says how much).
                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(
                        |row| {
                            row.spawn(fonts.role(TextRole::RowLabel, "Snapshots"));
                            row.spawn((SnapshotToggle, SegValue(0), toggle_box(UiRect::ZERO))).with_children(|t| {
                                for (i, hz) in data.net.snapshot_rates.iter().enumerate() {
                                    let label = crate::menu::copy::hz_label(*hz);
                                    t.spawn((segment(fonts, &label, TOGGLE, 34.0, false), SegOption(i)));
                                }
                            });
                        },
                    );
                }
                p.spawn((SettingsBox, Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }));
            });
            // The map's card beside the connection (its thumbnail and name: `map_card`).
            // `panel_bg` carries the Node (with its border and radius), so the card's layout goes in through it: a
            // second Node in the same bundle panics.
            r.spawn((
                LobbyMapCard(String::new()),
                panel_bg(
                    Node {
                        width: px(300),
                        flex_direction: FlexDirection::Column,
                        ..abs(Some(928.0), None, None, Some(112.0))
                    },
                    PAPER,
                ),
            ));
            r.spawn(panel_of(
                PanelKind::Base,
                Node {
                    width: px(860),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(16), px(14)),
                    row_gap: px(8),
                    ..abs(Some(48.0), None, None, Some(112.0))
                },
            ))
            .with_children(|p| {
                p.spawn(fonts.role(TextRole::Subtitle, "Connection"));
                p.spawn((JoinBox, Node { flex_direction: FlexDirection::Column, row_gap: px(6), ..default() }));
                p.spawn(Node { margin: UiRect::top(px(4)), ..default() }).with_children(|b| {
                    b.spawn((LobbyBtn::Copy, button(fonts, "Copy invite", BtnKind::Normal, BtnSize::S)));
                });
            });
            bottom_bar(r, fonts, host);
        });
}

fn top_bar(r: &mut ChildSpawnerCommands, fonts: &UiFonts) {
    // Ink and cel: the ink top bar with the crane rule.
    r.spawn(kit_top_bar(96.0, 32.0)).with_children(|t| {
        t.spawn(fonts.role(TextRole::ScreenTitle, "Lobby"));
        t.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|c| {
            c.spawn((LobbyName, fonts.role(TextRole::LobbyName, "")));
            c.spawn((LobbyStatus, fonts.role(TextRole::Micro, "")));
        });
    });
}

fn bottom_bar(r: &mut ChildSpawnerCommands, fonts: &UiFonts, host: bool) {
    // Ink and cel: the paper bar with an ink rule on top.
    r.spawn(kit_bottom_bar(88.0)).with_children(|b| {
        b.spawn((LobbyBtn::Leave, button(fonts, "Leave", BtnKind::Danger, BtnSize::M)));
        b.spawn(Node { flex_grow: 1.0, ..default() });
        b.spawn((LobbyBtn::Loadout, button(fonts, "Inventory", BtnKind::Normal, BtnSize::M)));
        b.spawn((LobbyBtn::SwitchTeam, button(fonts, "Switch team", BtnKind::Normal, BtnSize::M)));
        b.spawn((LobbyBtn::Ready, button(fonts, "Ready", BtnKind::Ally, BtnSize::M)));
        b.spawn((ReadyCount, fonts.role(TextRole::Hint, ""), Node { margin: UiRect::horizontal(px(6)), ..default() }));
        if host {
            b.spawn((LobbyBtn::RemoveBot, button(fonts, "Remove bot", BtnKind::Normal, BtnSize::M)));
            b.spawn((LobbyBtn::AddBot, button(fonts, "Add bot", BtnKind::Normal, BtnSize::M)));
            b.spawn((LobbyBtn::Start, button(fonts, "Start match", BtnKind::Primary, BtnSize::M)));
        } else {
            b.spawn((WaitingForHost, fonts.role(TextRole::Hint, "Waiting for the host to start")));
        }
    });
}

fn buttons(
    q: Query<(&Interaction, &LobbyBtn), Changed<Interaction>>,
    me: Query<&PlayerNet, With<Controlled>>,
    mut screens: ResMut<Screens>,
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
                screens.push(Screen::Loadout);
                None
            }
            LobbyBtn::Copy => {
                copy.write(CopyInvite);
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
        LobbyBtn::Leave | LobbyBtn::Ready | LobbyBtn::Start | LobbyBtn::Copy => true,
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

/// The match settings as everyone reads them in a campaign lobby: the mission, the squad, the difficulty's rules, the
/// LOANER kit.
fn campaign_rows(data: &vetf_sim::GameData, m: &MatchState, upload_mbit: f32) -> Vec<(&'static str, String)> {
    let cd = crate::campaign::data();
    let d = m.settings.campaign.difficulty;
    let spec = cd.campaign.difficulty(d);
    let mission = crate::campaign::mission_of(m);
    let frames = match spec.frames_per_player {
        Some(n) => format!("{n} FRAMES EACH"),
        None => "NO LIMIT".into(),
    };
    let respawn = match spec.respawn_s {
        Some(s) => format!("NEW POD AFTER {} S · {frames}", s.round() as u32),
        None => "NONE · A WIPE FAILS THE MISSION".into(),
    };
    vec![
        ("Map", crate::showhome_v3::map_title(&m.map).to_uppercase()),
        ("Mode", mode_title(m.mode).to_string()),
        ("Mission", mission.map_or("NONE ON THIS MAP".into(), crate::campaign::mission_title)),
        ("Difficulty", d.label().to_uppercase()),
        ("Players", format!("{} · CO-OP SQUAD", m.max_players)),
        ("Respawn", respawn),
        ("Loadout", mission.and_then(|mf| cd.kit(mf)).map_or("—".into(), |k| loaner_line(data, k))),
        ("Mag check", mag_check_row(m.mag_check)),
        ("Tick rate", format!("{} HZ", m.tick_hz)),
        ("Snapshots", crate::menu::copy::snapshot_row(m.snapshot_hz as u32, upload_mbit)),
    ]
}

/// A LOANER kit as the lobby reads it: "LOANER · AR-7 MAKO · FP-57 WREN · ARMOR T2".
fn loaner_line(data: &vetf_sim::GameData, k: &vetf_sim::campaign::LoanerKit) -> String {
    let gun = |id: &str| data.weapon(id).map_or(id.to_uppercase(), |w| w.name.to_uppercase());
    let mut parts = vec![format!("{} · {}", k.name.to_uppercase(), gun(&k.weapon))];
    if let Some(s) = &k.sidearm {
        parts.push(gun(s));
    }
    parts.push(if k.armor_tier == 0 { "NO HALO".into() } else { format!("ARMOR T{}", k.armor_tier) });
    parts.join(" · ")
}

/// The campaign's wide card (in the second column): the mission's number and title, PELL's briefing, who is out there,
/// the LOANER kit, and this player's record of it.
fn campaign_card(
    c: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    data: &vetf_sim::GameData,
    m: &MatchState,
    progress: Option<&crate::campaign::save::CampaignProgress>,
) {
    let cd = crate::campaign::data();
    let Some(mf) = crate::campaign::mission_of(m) else {
        c.spawn(fonts.role(TextRole::Help, "No campaign mission plays on this map."));
        return;
    };
    let chapter = cd.campaign.chapters.iter().find(|ch| ch.missions.contains(&mf.id));
    c.spawn(header_plate()).with_children(|h| {
        h.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() })
            .with_children(|r| {
                r.spawn(fonts.role_color(TextRole::TeamName, crate::campaign::mission_title(mf), CRANE_DEEP));
                r.spawn(fonts.role(TextRole::Hint, m.settings.campaign.difficulty.label().to_uppercase()));
            });
        h.spawn((Node { height: px(3), margin: UiRect::top(px(8)), ..default() }, BackgroundColor(CRANE)));
    });
    c.spawn(panel_bg(
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            margin: UiRect::top(px(6)),
            padding: UiRect::axes(px(16), px(14)),
            ..default()
        },
        PAPER,
    ))
    .with_children(|p| {
        if let Some(ch) = chapter {
            p.spawn(fonts.role(TextRole::RowLabel, format!("Chapter {} · {}", ch.number, ch.title)));
        }
        p.spawn(fonts.text(format!("PELL: {}", mf.brief), Face::Body, 500, 17.0, INK_COLOR, 0.0));
        if !mf.enemies.is_empty() {
            p.spawn(fonts.role(TextRole::RowLabel, format!("Out there · {}", mf.enemies.join(", "))));
        }
        if let Some(k) = cd.kit(mf) {
            p.spawn(fonts.role(TextRole::RowLabel, format!("Kit · {}", loaner_line(data, k))));
        }
        let record = progress.and_then(|pr| pr.0.missions.get(&mf.id));
        let line = match record {
            Some(r) if r.done => {
                let best = r.best_s.map_or(String::new(), |s| {
                    let s = s.round() as u32;
                    format!(" · BEST {}:{:02}", s / 60, s % 60)
                });
                format!("Your record · done{best}")
            }
            _ => "Your record · not done yet".to_string(),
        };
        p.spawn(fonts.role(TextRole::RowLabel, line));
        p.spawn(fonts.role(
            TextRole::Help,
            "Everyone drops in by pod together and wears the loaner kit. F at the console and the pad; hold to keep \
             at it.",
        ));
    });
}

/// The host's controls follow the lobby's mode: VARIANT in the deathmatches, CIRCLE SPEED in the battle royale, and
/// only the steppers the mode offers (`MatchSetting::offered`: the battle royale steps MAX PLAYERS and BOTS).
fn rows_follow_mode(
    matches: Query<&MatchState>,
    mut rows: Query<(&RowFor, &mut Node)>,
    steppers: Query<(&SettingStepper, &ChildOf)>,
    mut nodes: Query<&mut Node, Without<RowFor>>,
) {
    let Some(m) = matches.iter().next() else { return };
    let display = |on: bool| if on { Display::Flex } else { Display::None };
    for (row, mut node) in &mut rows {
        let want = display(row.shown(m.mode));
        if node.display != want {
            node.display = want;
        }
    }
    for (setting, parent) in &steppers {
        if let Ok(mut node) = nodes.get_mut(parent.parent()) {
            let want = display(m.offers(setting.0));
            if node.display != want {
                node.display = want;
            }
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

/// One player's row.
struct Seat {
    id: u64,
    name: String,
    me: bool,
    host: bool,
    team: Option<Team>,
    tiers: vetf_sim::ZoneTable<u8>,
    weight: vetf_sim::data::WeightClass,
    ping_ms: u16,
    ready: bool,
    /// A test bot the host runs.
    bot: bool,
    /// The frame the player's loadout wears (its portrait on the row).
    frame: String,
}

#[allow(clippy::too_many_arguments)]
fn refresh(
    screens: Res<Screens>,
    players: Query<(&PlayerId, &PlayerInfo, &PlayerLoadout, Option<&PlayerNet>, Has<Controlled>, Option<&PlayerAgent>)>,
    matches: Query<&MatchState>,
    session: Res<Session>,
    data: Res<Data>,
    copied: Res<InviteCopied>,
    (fonts, images, portraits): (Res<UiFonts>, Res<UiImages>, Res<crate::frames::FramePortraits>),
    time: Res<Time>,
    progress: Option<Res<crate::campaign::save::CampaignProgress>>,
    cols: Query<(Entity, &TeamCol)>,
    join_box: Query<Entity, With<JoinBox>>,
    settings_box: Query<Entity, With<SettingsBox>>,
    mut btns: Query<(&LobbyBtn, &Children, &mut Node)>,
    mut texts: ParamSet<(
        Query<&mut Text, With<LobbyName>>,
        Query<&mut Text, With<LobbyStatus>>,
        Query<&mut Text, With<ReadyCount>>,
        Query<&mut Text>,
    )>,
    mut next: Local<f32>,
    mut commands: Commands,
) {
    if !screens.contains(Screen::Lobby) || cols.is_empty() || time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 0.25;
    let Some(m) = matches.iter().next() else { return };
    let seats: Vec<Seat> = players
        .iter()
        .map(|(id, info, loadout, net, me, _agent)| Seat {
            id: id.0,
            name: info.name.to_uppercase(),
            me,
            host: id.0 == 0,
            team: info.team,
            tiers: loadout.0.halo.tiers,
            weight: loadout.0.weight,
            ping_ms: net.map_or(0, |n| n.ping_ms),
            ready: net.is_some_and(|n| n.ready),
            bot: info.bot,
            frame: loadout.0.frame.clone(),
        })
        .collect();
    let my_team = seats.iter().find(|s| s.me).and_then(|s| s.team);
    let i_am_ready = seats.iter().any(|s| s.me && s.ready);
    let ready = seats.iter().filter(|s| s.ready).count();
    // The campaign: one squad of every seat (the second column is the mission's card).
    let per_team = if m.mode.is_campaign() { m.max_players as usize } else { (m.max_players / 2).max(1) as usize };
    let teams = m.has_teams();

    for mut t in &mut texts.p0() {
        t.0 = m.lobby_name.to_uppercase();
    }
    for mut t in &mut texts.p1() {
        let mode = match m.settings.variant {
            Variant::Standard => mode_title(m.mode).to_string(),
            v => format!("{} · {}", mode_title(m.mode), v.label()),
        };
        t.0 = format!(
            "{mode} · {} · {}/{} PLAYERS",
            crate::showhome_v3::map_title(&m.map).to_uppercase(),
            seats.len(),
            m.max_players
        );
    }
    // No teams to switch between in free-for-all; ADD BOT while a seat is free, REMOVE BOT while there is a bot.
    let bots = seats.iter().filter(|s| s.bot).count();
    for (b, _, mut node) in &mut btns {
        let shown = lobby_btn_shown(*b, &data, m, seats.len(), bots);
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for mut t in &mut texts.p2() {
        t.0 = format!("{ready}/{} READY", seats.len());
    }
    // Button labels that follow the state.
    let join = JoinInfo::of(&session, data.net.port);
    let copy_label = if copied.recent(time.elapsed_secs()) { "Copied" } else { join.copy_label() };
    for (b, children, _) in &btns {
        let label = match b {
            LobbyBtn::Ready if i_am_ready => "Cancel ready",
            LobbyBtn::Ready => "Ready",
            LobbyBtn::Copy => copy_label,
            _ => continue,
        };
        for c in children.iter() {
            if let Ok(mut t) = texts.p3().get_mut(c) {
                let want = TextRole::Btn.case(label);
                if t.0 != want {
                    t.0 = want;
                }
            }
        }
    }

    let fonts = &*fonts;
    let images = &*images;
    if m.mode.is_campaign() {
        for (e, col) in &cols {
            let members: Vec<&Seat> = seats.iter().filter(|s| s.team != Some(Team::B)).collect();
            commands.entity(e).despawn_children().with_children(|c| match col.0 {
                Team::A => {
                    c.spawn(header_plate()).with_children(|h| {
                        h.spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::FlexEnd,
                            ..default()
                        })
                        .with_children(|r| {
                            r.spawn(fonts.role_color(TextRole::TeamName, "Squad", ALLY));
                            r.spawn(fonts.role(TextRole::Hint, format!("{}/{per_team}", members.len())));
                        });
                        h.spawn((
                            Node { height: px(3), margin: UiRect::top(px(8)), ..default() },
                            BackgroundColor(ALLY),
                        ));
                    });
                    for s in &members {
                        seat_row(c, fonts, images, &portraits, s);
                    }
                    for _ in members.len()..per_team {
                        open_slot(c, fonts);
                    }
                }
                Team::B => campaign_card(c, fonts, &data, m, progress.as_deref()),
            });
        }
    } else if teams {
        for (e, col) in &cols {
            let ally = my_team.is_none_or(|t| t == col.0);
            let members: Vec<&Seat> = seats.iter().filter(|s| s.team == Some(col.0)).collect();
            commands.entity(e).despawn_children().with_children(|c| {
                team_header(c, fonts, col.0, ally, members.len(), per_team);
                for s in &members {
                    seat_row(c, fonts, images, &portraits, s);
                }
                for _ in members.len()..per_team {
                    open_slot(c, fonts);
                }
            });
        }
    } else {
        // Free-for-all: one list of every seat (the host first, then in join order), down the left column
        // and on down the right one.
        let mut list: Vec<&Seat> = seats.iter().collect();
        list.sort_by_key(|s| (!s.host, s.id));
        let total = (m.max_players as usize).max(list.len());
        let split = total.div_ceil(2);
        for (e, col) in &cols {
            let range = if col.0 == Team::A { 0..split } else { split..total };
            let first = col.0 == Team::A;
            commands.entity(e).despawn_children().with_children(|c| {
                ffa_header(c, fonts, first, list.len(), m.max_players as usize);
                for i in range {
                    match list.get(i) {
                        Some(s) => seat_row(c, fonts, images, &portraits, s),
                        None => open_slot(c, fonts),
                    }
                }
            });
        }
    }
    for e in &join_box {
        commands.entity(e).despawn_children().with_children(|j| {
            j.spawn(fonts.role(TextRole::Lbl, join.label()));
            j.spawn(fonts.text(join.headline(), Face::Display, 700, 26.0, TEXT_HI, 0.04));
            if let Some(d) = join.detail() {
                j.spawn(fonts.role(TextRole::Help, d));
            }
        });
    }
    let (upload_mbit, upload_high) = lobby_upload(&data, m.snapshot_hz as u32, &seats);
    // What everyone picks in this mode: one armor tier and one ammo type for six magazines, within the points
    // (the host's setting). Agents are dealt at random when the match starts (these modes have no abilities).
    let fixed = variant_loadout_row(&data, m.settings.variant);
    let loadout = match (data.rules.fixed_loadout(m.mode), m.gear_budget()) {
        _ if fixed.is_some() => fixed.unwrap_or_default(),
        (Some(k), Some(pts)) => {
            format!("NO HALO OR ARMOR T1–T{} · ONE AMMO TYPE · {} MAGS · {pts} PTS", k.armor.len(), k.mags)
        }
        _ => "ANY HALO · AMMO PER MAGAZINE".to_string(),
    };
    let host = session.role == Role::Host;
    // The host steps these above (the steppers show them); everyone else reads them here, live.
    let stepped = |row: &str| {
        host && ["Score limit", "Time limit", "Players", "Respawn", "Kill refill", "Bots", "Bot skill"].contains(&row)
    };
    let rows: Vec<(&str, String)> = if m.mode.is_royale() {
        royale_rows(&data, m, bots, upload_mbit)
    } else if m.mode.is_campaign() {
        campaign_rows(&data, m, upload_mbit)
    } else {
        vec![
            ("Map", crate::showhome_v3::map_title(&m.map).to_uppercase()),
            (
                "Mode",
                match (m.settings.raid, teams) {
                    (false, _) => mode_title(m.mode).to_string(),
                    (true, true) => "RAID · TWO SIDES".into(),
                    (true, false) => "RAID · EVERYONE ALONE".into(),
                },
            ),
            (
                "Score limit",
                if teams { format!("FIRST TO {}", m.score_limit) } else { format!("FIRST TO {} KILLS", m.score_limit) },
            ),
            ("Time limit", format!("{} MIN", m.setting(MatchSetting::TimeLimitMin))),
            (
                "Players",
                if teams {
                    format!("{} V {}", per_team, per_team)
                } else {
                    format!("{} · EVERYONE FOR THEMSELVES", m.max_players)
                },
            ),
            ("Respawn", format!("{} S", m.setting(MatchSetting::RespawnS))),
            ("Kill refill", refill_row(m.settings.kill_refill_mags)),
            ("Loadout", loadout),
            ("Agents", if m.mode.is_deathmatch() { "RANDOM AT THE START" } else { "YOUR PICK" }.to_string()),
            ("Variant", variant_row(&data, m.settings.variant)),
            ("Bot skill", m.settings.bot_skill.label().to_string()),
            ("Mag check", mag_check_row(m.mag_check)),
            ("Tick rate", format!("{} HZ", m.tick_hz)),
            ("Snapshots", crate::menu::copy::snapshot_row(m.snapshot_hz as u32, upload_mbit)),
        ]
    };
    for e in &settings_box {
        commands.entity(e).despawn_children().with_children(|s| {
            // a raid has none of these
            let gone = |k: &str| m.settings.raid && ["Score limit", "Respawn", "Kill refill"].contains(&k);
            for (k, v) in rows.iter().filter(|(k, _)| !stepped(k) && !gone(k)) {
                s.spawn((
                    Node {
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::vertical(px(6)),
                        border: UiRect::bottom(px(theme().geometry.line_thin)),
                        ..default()
                    },
                    BorderColor::all(PAPER_3),
                ))
                .with_children(|row| {
                    row.spawn(fonts.role(TextRole::RowLabel, *k));
                    // A host upload past `net.ron`'s line shows in the warning colour.
                    let color = if *k == "Snapshots" && upload_high { BAD } else { TEXT_HI };
                    row.spawn(fonts.text(v.clone(), Face::Display, 600, 17.0, color, 0.06));
                });
            }
            if upload_high {
                s.spawn(fonts.role_color(
                    TextRole::Help,
                    "That much upload is high for many home connections: fewer snapshots if anyone stutters.",
                    BAD,
                ));
            }
            s.spawn(fonts.role(TextRole::Help, "Only the host can start the match."));
        });
    }
}

/// The match settings as everyone reads them in a battle royale lobby: solo, the bots, the circle's speed and length,
/// what everyone drops with.
fn royale_rows(
    data: &vetf_sim::GameData,
    m: &MatchState,
    bots: usize,
    upload_mbit: f32,
) -> Vec<(&'static str, String)> {
    let royale = crate::royale::royale();
    let speed = m.settings.circle_speed;
    let minutes = ((royale.circle.total_s(speed) + royale.pick_s + royale.drop.total_s()) / 60.0).round() as u32;
    let _ = data;
    vec![
        ("Map", crate::showhome_v3::map_title(&m.map).to_uppercase()),
        ("Mode", mode_title(m.mode).to_string()),
        ("Players", format!("{} · SOLO · LAST ROBOT STANDING", m.max_players)),
        ("Bots", format!("{bots} (WANTED {})", m.settings.bots)),
        ("Bot skill", m.settings.bot_skill.label().to_string()),
        (
            "Circle",
            format!("{} · {} PHASES · ABOUT {minutes} MIN", royale.circle.label(speed), royale.circle.phases.len()),
        ),
        ("Drop", format!("PICK A SPOT ({} S) · DROP POD", royale.pick_s.round() as u32)),
        ("Loadout", "YOUR FRAME AND A PISTOL · FIND THE REST".to_string()),
        ("Respawn", "NONE".to_string()),
        ("Mag check", mag_check_row(m.mag_check)),
        ("Tick rate", format!("{} HZ", m.tick_hz)),
        ("Snapshots", crate::menu::copy::snapshot_row(m.snapshot_hz as u32, upload_mbit)),
    ]
}

/// The kill refill row: how many magazines a kill tops up.
fn refill_row(mags: u8) -> String {
    match mags {
        0 => "NONE".into(),
        1 => "1 MAGAZINE".into(),
        n => format!("{n} MAGAZINES"),
    }
}

/// A list header's plate (ink and cel): an ink slab, so the team colours stay bright on it.
fn header_plate() -> impl Bundle {
    let g = &theme().geometry;
    (
        Node {
            flex_direction: FlexDirection::Column,
            margin: UiRect::bottom(px(6)),
            padding: UiRect { left: px(14), right: px(14), top: px(8), bottom: px(10) },
            border: UiRect::all(px(g.line)),
            border_radius: BorderRadius::all(px(g.radius)),
            ..default()
        },
        BackgroundColor(INK_2),
        BorderColor::all(INK_COLOR),
    )
}

fn team_header(c: &mut ChildSpawnerCommands, fonts: &UiFonts, team: Team, ally: bool, n: usize, per_team: usize) {
    let color = if ally { ALLY } else { ENEMY };
    let name = match team {
        Team::A => "Team A",
        Team::B => "Team B",
    };
    c.spawn(header_plate()).with_children(|h| {
        h.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() })
            .with_children(|r| {
                r.spawn(fonts.role_color(TextRole::TeamName, name, color));
                r.spawn(fonts.role(TextRole::Hint, format!("{n}/{per_team}")));
            });
        h.spawn((Node { height: px(3), margin: UiRect::top(px(8)), ..default() }, BackgroundColor(color)));
    });
}

/// Free-for-all's list header over both columns: the title and seat count on the left, an empty header on
/// the right so the rows line up; the rule in the enemy colour (everyone else is one).
fn ffa_header(c: &mut ChildSpawnerCommands, fonts: &UiFonts, first: bool, n: usize, seats: usize) {
    c.spawn(header_plate()).with_children(|h| {
        h.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() })
            .with_children(|r| {
                let (title, count) = if first {
                    ("Free-for-all".to_string(), format!("{n}/{seats}"))
                } else {
                    (" ".into(), String::new())
                };
                r.spawn(fonts.role_color(TextRole::TeamName, title, TEXT_HI));
                r.spawn(fonts.role(TextRole::Hint, count));
            });
        h.spawn((Node { height: px(3), margin: UiRect::top(px(8)), ..default() }, BackgroundColor(ENEMY)));
    });
}

fn seat_row(
    c: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    images: &UiImages,
    portraits: &crate::frames::FramePortraits,
    s: &Seat,
) {
    // Ink and cel: a paper row with an ink line; yours has a thick ally-green edge on the left.
    let g = &theme().geometry;
    let mut border = UiRect::all(px(g.line_thin));
    if s.me {
        border.left = px(8.0);
    }
    c.spawn((
        Node {
            height: px(64),
            margin: UiRect::top(px(6)),
            padding: UiRect::horizontal(px(14)),
            column_gap: px(14),
            align_items: AlignItems::Center,
            border,
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor { left: if s.me { ALLY } else { INK_COLOR }, ..BorderColor::all(INK_COLOR) },
    ))
    .with_children(|row| {
        // The frame's portrait (Night hangar, DIRECTION_LOG 29).
        row.spawn((
            ImageNode::new(portraits.get(&s.frame)),
            Node { width: px(48), height: px(48), flex_shrink: 0.0, ..default() },
        ));
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_grow: 1.0, ..default() })
            .with_children(|n| {
                n.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|t| {
                    t.spawn(fonts.text(s.name.clone(), Face::Display, 700, 20.0, INK_COLOR, 0.04));
                    let tag = |x: &str| fonts.text(x.to_string(), Face::Display, 600, 12.0, ON_PAPER_MID, 0.14);
                    if s.host {
                        t.spawn(icon(images, Icon::Crown, 14.0, ORANGE));
                        t.spawn(tag("HOST"));
                    }
                    if s.me {
                        t.spawn(tag("· YOU"));
                    }
                    if s.bot {
                        t.spawn(tag("BOT"));
                    }
                });
                // Only your own halo: another player's is read by scanning them (DIRECTION_LOG 42).
                if s.me {
                    n.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(
                        |h| {
                            h.spawn(arc_chip(images, s.tiers));
                            h.spawn(weight_squares(weight_lit(s.weight)));
                        },
                    );
                }
            });
        let ping = if s.bot { "BOT".to_string() } else { format!("{} MS", s.ping_ms) };
        row.spawn(fonts.text(ping, Face::Display, 600, 15.0, ON_PAPER_MID, 0.06));
        // READY: an ally-green chip with ink text; not ready: a paper chip.
        let (label, fill, ink) =
            if s.ready { ("Ready", ALLY, INK_COLOR) } else { ("Not ready", PAPER_2, ON_PAPER_MID) };
        row.spawn((
            Node { width: px(110), justify_content: JustifyContent::Center, ..default() },
            children![ink_chip(fonts, label, fill, ink)],
        ));
    });
}

/// The lobby's map card, built for this map (rebuilt if the map changes).
#[derive(Component)]
struct LobbyMapCard(String);

/// The map's card: its thumbnail (the map registry's) and name.
fn map_card(
    matches: Query<&MatchState>,
    reg: Option<Res<crate::hub::maps::MapRegistry>>,
    server: Res<AssetServer>,
    fonts: Res<UiFonts>,
    mut cards: Query<(Entity, &mut LobbyMapCard)>,
    mut commands: Commands,
) {
    let Some(m) = matches.iter().next() else { return };
    for (e, mut card) in &mut cards {
        if card.0 == m.map {
            continue;
        }
        card.0.clone_from(&m.map);
        let spec = reg.as_ref().and_then(|r| r.map(&m.map));
        let name = spec.map_or_else(|| crate::showhome_v3::map_title(&m.map).to_string(), |s| s.name.clone());
        let thumb = spec.map(|s| server.load::<Image>(s.thumbnail.clone()));
        commands.entity(e).despawn_related::<Children>();
        commands.entity(e).with_children(|c| {
            let mut pic = c.spawn((
                Node {
                    width: px(278),
                    height: px(156),
                    margin: UiRect::all(px(8)),
                    border: UiRect::all(px(theme().geometry.line_thin)),
                    border_radius: BorderRadius::all(px(theme().geometry.radius_small)),
                    ..default()
                },
                // the placeholder until the picture loads, in an ink frame
                BackgroundColor(PAPER_3),
                BorderColor::all(INK_COLOR),
            ));
            if let Some(t) = thumb {
                pic.insert(ImageNode::new(t));
            }
            c.spawn(Node { padding: UiRect { left: px(12), right: px(12), top: px(0), bottom: px(12) }, ..default() })
                .with_children(|r| {
                    r.spawn(fonts.text(name.to_uppercase(), Face::Display, 700, 22.0, INK_COLOR, 0.03));
                });
        });
    }
}

fn open_slot(c: &mut ChildSpawnerCommands, fonts: &UiFonts) {
    c.spawn((
        Node {
            height: px(64),
            margin: UiRect::top(px(6)),
            padding: UiRect::horizontal(px(14)),
            align_items: AlignItems::Center,
            border: UiRect::all(px(theme().geometry.line_thin)),
            border_radius: BorderRadius::all(px(theme().geometry.radius_small)),
            ..default()
        },
        // an empty seat: see-through paper, a soft ink line
        BackgroundColor(PAPER.with_alpha(0.55)),
        BorderColor::all(INK_COLOR.with_alpha(0.45)),
        children![fonts.role_color(TextRole::Hint, "Open slot", ON_PAPER_MID)],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// VARIANT offers every variant, LAUNCHERS among them; its rows say what it changes, from the data.
    #[test]
    fn the_variant_toggle_offers_launchers_and_says_what_it_is() {
        let d = vetf_sim::GameData::embedded();
        assert_eq!(VARIANTS.map(|(v, _)| v), Variant::ALL, "every variant, in order");
        let row = variant_row(&d, Variant::Launchers);
        assert!(row.starts_with("LAUNCHERS") && row.contains("NO JETPACK") && row.contains("+18 %"), "{row}");
        assert_eq!(
            variant_loadout_row(&d, Variant::Launchers).as_deref(),
            Some("THE VARIANT'S OWN: GL-6 BULLFROG · NO HALO · NO THROWABLES")
        );
        assert_eq!(
            variant_loadout_row(&d, Variant::Skyshot).as_deref(),
            Some("THE VARIANT'S OWN: WARDEN 6–12× · NO HALO · NO THROWABLES")
        );
        assert_eq!(variant_loadout_row(&d, Variant::Standard), None);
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
            tiers: Default::default(),
            weight: vetf_sim::data::WeightClass::None,
            ping_ms: 0,
            ready: false,
            bot,
            frame: String::new(),
        };
        let alone: Vec<Seat> =
            std::iter::once(seat(0, true, false)).chain((1..4).map(|i| seat(i, false, true))).collect();
        assert_eq!(lobby_upload(&d, 120, &alone), (0.0, false));
        let full: Vec<Seat> = (0..10).map(|i| seat(i, i == 0, false)).collect();
        let (at30, high30) = lobby_upload(&d, 30, &full);
        let (at120, high120) = lobby_upload(&d, 120, &full);
        assert!(!high30 && high120, "{at30} {at120}");
        assert_eq!(crate::menu::copy::snapshot_row(60, 5.46), "60 HZ · ≈ 5.5 MBIT/S UP");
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
        assert_eq!(
            (refill_row(0), refill_row(1), refill_row(2)),
            ("NONE".into(), "1 MAGAZINE".into(), "2 MAGAZINES".into())
        );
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
        assert_eq!(mag_check_row(MagCheckMode::default()), "ESTIMATE");
        assert_eq!(mag_check_row(MagCheckMode::Exact), "EXACT · ROUND COUNTER ON");
    }
}
