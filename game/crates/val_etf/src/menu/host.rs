//! PLAY > HOST GAME (mockup 04b): lobby name, the map (cards with their thumbnails), the mode (the map's own: team
//! deathmatch, free-for-all, SKYSHOT, LAUNCHERS; the range only RANGE), who can join, max players (the mode's cap and
//! the map's), tick rate and snapshot rate (with the upload they cost), port and password, then CREATE LOBBY, which
//! opens the lobby on the map. The maps and modes are the map registry's (`data/maps.ron` and every `maps_*.ron`,
//! `hub::maps`), so a new map needs no UI code; a map whose `requires` file is missing shows INCOMING and cannot be
//! picked. The values live in [`HostSettings`] (kept across menu visits; the gun range hosts with them too, always as
//! the range).

use super::field::{self, Field, FieldEditor, FieldId, FieldSpec};
use super::{Click, Ctx, Focus, FocusRing, FocusTarget, HostItem, MenuAction, MenuState, Sub, copy, ring};
use crate::AppState;
use crate::hub::console::play::PendingVariant;
use crate::hub::maps::{MapRegistry, MapSpec, ModeSpec};
use crate::net::{
    HostSettings, JoinAccess, NetRequest, Session, default_lobby_name, max_players_cap_for, parse_host_port,
};
use crate::screens::Screens;
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::text::EditableText;
use vetf_net::MatchMode;
use vetf_sim::data::Variant;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, init_host_mode).add_systems(
        Update,
        (follow_default_port, settings_from_widgets, follow_map, follow_mode, rebuild_modes, follow_rates, visuals)
            .chain()
            .run_if(in_state(AppState::MainMenu)),
    )
    .add_systems(Update, (scroll_map_cards, show_picked_map).run_if(in_state(AppState::MainMenu)));
}

/// The mouse wheel scrolls MAP's cards while the pointer is over them (more maps than fit: the grid scrolls so MODE
/// stays on screen, 2026-12-10: eleven maps pushed CAMPAIGN off the bottom).
fn scroll_map_cards(
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut grids: Query<(&mut ScrollPosition, &ComputedNode, &bevy::ui::RelativeCursorPosition), With<MapToggle>>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }
    let step = match scroll.unit {
        bevy::input::mouse::MouseScrollUnit::Line => 60.0,
        bevy::input::mouse::MouseScrollUnit::Pixel => 1.0,
    };
    for (mut pos, node, cursor) in &mut grids {
        if cursor.cursor_over() {
            let max = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
            pos.y = (pos.y - scroll.delta.y * step).clamp(0.0, max);
        }
    }
}

/// The scroll that shows card `index`'s row whole in a grid `visible` tall scrolled to `at` (four to a row).
fn scroll_to_row(index: usize, visible: f32, at: f32) -> f32 {
    let top = (index / 4) as f32 * (CARD_H + 16.0);
    let bottom = top + CARD_H;
    if top < at {
        top
    } else if bottom > at + visible {
        (bottom - visible).max(0.0)
    } else {
        at
    }
}

/// A map picked with the keys scrolls its row into view.
fn show_picked_map(
    mut grids: Query<(&mut ScrollPosition, &ComputedNode, &SegValue), (With<MapToggle>, Changed<SegValue>)>,
) {
    for (mut pos, node, v) in &mut grids {
        let visible = node.size().y * node.inverse_scale_factor();
        if visible > 0.0 {
            let y = scroll_to_row(v.0, visible, pos.y);
            if y != pos.y {
                pos.y = y;
            }
        }
    }
}

/// HOST GAME's mode: one of the registry's mode ids (`tdm`, `ffa`, `skyshot`, `launchers`, `range`), always one of
/// the picked map's own. Kept across menu visits; [`HostSettings::mode`] is its match mode.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub(crate) struct HostMode(pub String);

fn init_host_mode(mut commands: Commands, reg: Res<MapRegistry>, mut host: ResMut<HostSettings>) {
    // A map that cannot be hosted (unknown, INCOMING or retired) gives way to the first that can.
    if !reg.has_card(&host.map)
        && let Some(m) = reg.maps.iter().find(|m| reg.available(&m.id))
    {
        host.map.clone_from(&m.id);
    }
    let mode = mode_on_map(&reg, &host.map, "", host.mode).map_or_else(|| "tdm".to_string(), |m| m.id.clone());
    if let Some(spec) = reg.mode(&mode)
        && host.mode != spec.mode
    {
        host.mode = spec.mode;
    }
    commands.insert_resource(HostMode(mode));
}

/// SETTINGS > GAMEPLAY > DEFAULT HOST PORT is HOST GAME's port (and the gun range's), unless `--port` set one
/// for this run: at start-up and whenever the setting changes.
fn follow_default_port(
    settings: Res<crate::settings::Settings>,
    cli: Res<crate::config::Cli>,
    mut host: ResMut<HostSettings>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    mut seen: Local<Option<u16>>,
) {
    let port = settings.network.host_port;
    if cli.port.is_some() || *seen == Some(port) {
        return;
    }
    *seen = Some(port);
    if host.port != port {
        host.port = port;
    }
    for (id, mut ed) in &mut editors {
        if id.0 == FieldId::Port && ed.value().to_string() != port.to_string() {
            field::set_value(&mut ed, &port.to_string());
        }
    }
}

/// WHO CAN JOIN's segments, in order: an internet invite (Iroh), friends only (an internet session only friends
/// get into, from their Friends list), LAN only and direct IP (both plain UDP at ip:port, no Iroh). LAN ONLY has
/// no discovery list yet; friends type the LAN address.
const ACCESS: [(JoinAccess, &str); 4] = [
    (JoinAccess::JoinCode, "Join code"),
    (JoinAccess::FriendsOnly, "Friends only"),
    (JoinAccess::LanOnly, "LAN only"),
    (JoinAccess::DirectIp, "Direct IP"),
];

fn access_enabled(_: JoinAccess) -> bool {
    true
}

/// The map's card index (its place in the registry).
fn map_index(reg: &MapRegistry, map: &str) -> usize {
    reg.maps.iter().position(|m| m.id.eq_ignore_ascii_case(map)).unwrap_or(0)
}

/// The modes HOST GAME offers on `map`: the map's own, in its order.
pub(crate) fn map_modes<'a>(reg: &'a MapRegistry, map: &str) -> Vec<&'a ModeSpec> {
    reg.map(map).map(|m| reg.modes_for(m)).unwrap_or_default()
}

/// The mode to keep on `map`: `current` if the map has it, else its plain mode of the same match mode (`fallback`),
/// else its first.
pub(crate) fn mode_on_map<'a>(
    reg: &'a MapRegistry,
    map: &str,
    current: &str,
    fallback: MatchMode,
) -> Option<&'a ModeSpec> {
    let modes = map_modes(reg, map);
    modes
        .iter()
        .find(|m| m.id.eq_ignore_ascii_case(current))
        .or_else(|| modes.iter().find(|m| m.mode == fallback && m.variant == Variant::Standard))
        .or(modes.first())
        .copied()
}

/// MODE's segment index of `mode` on `map`.
fn mode_index(reg: &MapRegistry, map: &str, mode: &str) -> usize {
    map_modes(reg, map).iter().position(|m| m.id.eq_ignore_ascii_case(mode)).unwrap_or(0)
}

/// MAX PLAYERS' cap: the mode's (`rules.ron`) and the map's own (`maps.ron`).
pub(crate) fn cap_for(data: &vetf_sim::GameData, reg: &MapRegistry, host: &HostSettings) -> u32 {
    reg.map(&host.map).map_or_else(|| max_players_cap_for(data, host.mode), |m| reg.max_players(data, m, host.mode))
}

/// ←/→ on the map cards: the next map that can be hosted that way (INCOMING ones are skipped), no wrap.
pub(crate) fn step_map(reg: &MapRegistry, current: usize, delta: i32) -> usize {
    let n = reg.maps.len() as i32;
    let mut i = current as i32;
    loop {
        i += delta.signum();
        if i < 0 || i >= n {
            return current;
        }
        if reg.available(&reg.maps[i as usize].id) {
            return i as usize;
        }
    }
}

/// MAP: the cards (the registry's maps), the picked one's index.
#[derive(Component)]
pub(super) struct MapToggle;

/// MODE's segments were built for this map (they are rebuilt when another is picked).
#[derive(Component)]
pub(super) struct ModeRowFor(String);

/// A map card's size: four to a row, the thumbnail inset on the paper card, the caption under it (ink and cel,
/// mockup 01).
const CARD_W: f32 = 278.0;
const CARD_H: f32 = 232.0;
const CARD_PAD: f32 = 8.0;
const MODE_CARD_H: f32 = 132.0;

/// One map card (ink and cel, mockup 01): its stencil number and thumbnail in an ink frame (an INCOMING chip while
/// its files are not there, its tag chip in the corner, its planet chip low on the picture), then a caption with its
/// name, player count and mode chips that turns crane yellow while the card is picked.
fn map_card(t: &mut ChildSpawnerCommands, ctx: &Ctx, i: usize, m: &MapSpec, picked: bool) {
    let fonts = ctx.fonts;
    let g = &theme().geometry;
    let available = ctx.reg.available(&m.id);
    let thumb_w = CARD_W - 2.0 * CARD_PAD;
    let players = ctx.reg.max_players(ctx.data, m, MatchMode::Tdm).max(m.max_players.min(16));
    let body = ctx.reg.body(&m.body).map_or_else(String::new, |b| b.name.clone());
    let mut card = t.spawn((
        card_node(Node { width: px(CARD_W), height: px(CARD_H), padding: UiRect::all(px(CARD_PAD)), ..default() }),
        Active(picked),
        SegOption(i),
        FocusTarget(Focus::Host(HostItem::Map)),
    ));
    if !available {
        card.insert(Disabled);
    }
    card.with_children(|c| {
        c.spawn((
            ImageNode::new(ctx.server.load(m.thumbnail.clone())),
            Node {
                width: px(thumb_w),
                height: px(thumb_w * 9.0 / 16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(g.line_thin)),
                border_radius: BorderRadius::all(px(g.radius_small)),
                ..default()
            },
            // the placeholder until the picture loads
            BackgroundColor(PAPER_3),
            BorderColor::all(INK_COLOR),
        ))
        .with_children(|img| {
            img.spawn(stencil(fonts, i + 1));
            // The map's planet, low on the picture.
            img.spawn((abs(Some(8.0), None, None, Some(6.0)), children![ink_chip(fonts, &body, INK_COLOR, ON_INK)]));
            if !available {
                img.spawn(ink_chip(fonts, "Incoming", INK_COLOR, ON_INK));
            } else if let Some(tag) = &m.tag {
                img.spawn((abs(None, Some(6.0), Some(6.0), None), children![ink_chip(fonts, tag, ALLY, INK_COLOR)]));
            }
        });
        // The caption: clear at rest (the paper card), crane yellow while picked (`OnFill`), out to the card's edges.
        c.spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                margin: UiRect { left: px(-CARD_PAD), right: px(-CARD_PAD), bottom: px(-CARD_PAD), top: px(8) },
                padding: UiRect::axes(px(CARD_PAD + 2.0), px(6)),
                border: UiRect::top(px(g.line_thin)),
                border_radius: BorderRadius::bottom(px((g.radius - g.line).max(0.0))),
                ..default()
            },
            BackgroundColor(if picked { CRANE } else { Color::NONE }),
            BorderColor::all(INK_COLOR),
            OnFill { on: CRANE, off: Color::NONE },
        ))
        .with_children(|cap| {
            cap.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((fonts.text(m.name.to_uppercase(), Face::Display, 700, 22.0, INK_COLOR, 0.03), Ink));
                r.spawn(spacer());
                r.spawn(fonts.text(format!("2-{players}"), Face::Display, 600, 15.0, ON_PAPER_MID, 0.04));
            });
            cap.spawn(Node {
                margin: UiRect::top(px(5)),
                column_gap: px(4),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|r| {
                // four fit the caption; more read +N (Harbour Yard's five ran off the card)
                let modes = ctx.reg.modes_for(m);
                for mode in modes.iter().take(4) {
                    r.spawn(ink_chip(fonts, &mode.short, PAPER, INK_COLOR));
                }
                if modes.len() > 4 {
                    r.spawn(ink_chip(fonts, &format!("+{}", modes.len() - 4), PAPER, INK_COLOR));
                }
            });
        });
    });
}

/// A mode's icon.
fn mode_icon(id: &str) -> Icon {
    match id {
        "ffa" => Icon::ModeFfa,
        "skyshot" => Icon::ModeSkyshot,
        "launchers" => Icon::ModeLaunchers,
        "range" => Icon::ModeRange,
        "br" => Icon::ModeFfa,
        _ => Icon::ModeTdm,
    }
}

/// MODE's cards for `map`: its own modes, each with its icon, name and what it plays like.
fn mode_cards(
    t: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    images: &UiImages,
    reg: &MapRegistry,
    map: &str,
    picked: &str,
) {
    for (i, m) in map_modes(reg, map).iter().enumerate() {
        let on = m.id.eq_ignore_ascii_case(picked);
        t.spawn((
            // A mode is a tile (mockup 01): paper, picked it turns ink with crane text. (Not `card_node`: that
            // brings the card look, and an entity has one `Looks`.)
            Button,
            Node {
                width: px(CARD_W),
                height: px(MODE_CARD_H),
                padding: UiRect::axes(px(16), px(14)),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            },
            TILE,
            Active(on),
            SegOption(i),
            FocusTarget(Focus::Host(HostItem::Mode)),
        ))
        .with_children(|c| {
            c.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((icon(images, mode_icon(&m.id), 34.0, INK_COLOR), Ink));
                r.spawn((fonts.text(m.name.to_uppercase(), Face::Display, 700, 23.0, TEXT_HI, 0.03), Ink));
            });
            c.spawn((fonts.role(TextRole::Help, m.blurb.clone()), Node { margin: UiRect::top(px(10)), ..default() }));
        });
    }
}

/// Keyboard order (the disabled password is skipped).
pub(super) const ORDER: [HostItem; 9] = [
    HostItem::Name,
    HostItem::Map,
    HostItem::Mode,
    HostItem::Access,
    HostItem::MaxPlayers,
    HostItem::TickRate,
    HostItem::Snapshots,
    HostItem::Port,
    HostItem::Create,
];

pub(super) fn step(item: HostItem, delta: i32) -> HostItem {
    let i = ORDER.iter().position(|h| *h == item).unwrap_or(0) as i32;
    ORDER[(i + delta).rem_euclid(ORDER.len() as i32) as usize]
}

/// The next enabled WHO CAN JOIN option from `current` (no wrap).
pub(super) fn step_access(current: usize, delta: i32) -> usize {
    let enabled: Vec<usize> = (0..ACCESS.len()).filter(|i| access_enabled(ACCESS[*i].0)).collect();
    let pos = enabled.iter().position(|i| *i == current).unwrap_or(0) as i32;
    enabled[(pos + delta).clamp(0, enabled.len() as i32 - 1) as usize]
}

#[derive(Component)]
pub(super) struct AccessToggle;

/// MODE: team deathmatch or free-for-all.
#[derive(Component)]
pub(super) struct ModeToggle;

/// MAX PLAYERS' help (follows the mode).
#[derive(Component)]
pub(super) struct MaxHelp;

/// CREATE LOBBY's help (follows the mode).
#[derive(Component)]
pub(super) struct CreateHelp;

#[derive(Component)]
pub(super) struct MaxStepper;

#[derive(Component)]
pub(super) struct CreateBtn;

#[derive(Component)]
pub(super) struct PortHelp;

/// WHO CAN JOIN's explanation (follows the selected option).
#[derive(Component)]
pub(super) struct AccessHelp;

#[derive(Component)]
pub(super) struct HostError;

/// TICK RATE: `net.ron`'s `tick_rates`, in order.
#[derive(Component)]
pub(super) struct TickToggle;

/// SNAPSHOT RATE: `net.ron`'s `snapshot_rates`, in order (those above the tick rate disabled).
#[derive(Component)]
pub(super) struct SnapshotToggle;

/// SNAPSHOT RATE's help: the upload it costs (follows the rates and MAX PLAYERS).
#[derive(Component)]
pub(super) struct SnapshotHelp;

/// The segment index of `hz` among `rates` (the first if it is not there).
fn rate_index(rates: &[u32], hz: u32) -> usize {
    rates.iter().position(|r| *r == hz).unwrap_or(0)
}

/// The host's upload at the snapshot rate in play, with MAX PLAYERS all playing over the network but the host,
/// and whether it is high.
fn upload(data: &vetf_sim::GameData, host: &HostSettings) -> (f32, bool) {
    let players = hosted_players_for(data, host);
    let mbit = data.net.host_upload_mbit(host.snapshot_hz_in_play(data), players, players.saturating_sub(1));
    (mbit, data.net.upload_is_high(mbit))
}

/// The players CREATE LOBBY opens for (MAX PLAYERS within the mode's cap).
fn hosted_players_for(data: &vetf_sim::GameData, host: &HostSettings) -> u32 {
    crate::net::hosted_players(data, host.mode, host.max_players)
}

fn snapshot_help_text(data: &vetf_sim::GameData, host: &HostSettings) -> (String, Color) {
    let (mbit, high) = upload(data, host);
    (copy::snapshot_help(mbit, hosted_players_for(data, host), high), if high { BAD } else { TEXT_MID })
}

fn lobby_char(c: char) -> bool {
    !c.is_control()
}

fn port_char(c: char) -> bool {
    c.is_ascii_digit()
}

/// `.input.sm`: 44 tall, a paper well with an ink line (ink and cel), 8 px below its grid row's top.
fn input_box(width: Option<f32>) -> impl Bundle {
    let g = &theme().geometry;
    (
        Node {
            width: width.map_or(Val::Auto, px),
            flex_shrink: 0.0,
            height: px(44),
            margin: UiRect::top(px(8)),
            padding: UiRect::horizontal(px(16)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(PAPER_HI),
        // The visuals system keeps this border (red when invalid).
        BorderColor::all(INK_COLOR),
    )
}

/// HOST GAME, its own full screen over the main menu (user, 2026-10-10: "can you make the host model its own
/// screen"). Night hangar (DIRECTION_LOG 29): over the blurred hangar, a top bar with BACK [ESC]; on the left the
/// map cards and the picked map's mode cards, on the right the settings column with CREATE LOBBY. The page lives in
/// the menu's tree so the menu's keyboard focus, fields and Esc keep driving it. `MenuState.open` with
/// `sub == Host` shows it (`nav_visuals`).
pub(super) fn spawn_page(
    r: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    host: &HostSettings,
    session: &Session,
    state: &MenuState,
) {
    let fonts = ctx.fonts;
    // Ink and cel: the stepped sky (as the menu's backdrop) instead of the blurred hangar.
    r.spawn(page_background(0.0, 0.0, [(0, 0.0), (0, 0.0), (0, 0.0)]));
    // Top bar: the title and BACK [ESC] (the same close as Esc).
    r.spawn(top_bar(84.0, 24.0)).with_children(|t| {
        t.spawn(fonts.role(TextRole::ScreenTitle, "Host game"));
        t.spawn(fonts.role_color(TextRole::NavSmall, "Play / host game", SKY_4));
        t.spawn(spacer());
        t.spawn((button_with_key(fonts, "Back", "Esc", BtnKind::Normal, BtnSize::M), Click(MenuAction::CloseModal)));
    });
    r.spawn((
        super::Flyout(Sub::Host),
        Node {
            justify_content: JustifyContent::Center,
            column_gap: px(28),
            ..abs(Some(0.0), Some(0.0), Some(104.0), Some(76.0))
        },
        bevy::ui::FocusPolicy::Block,
    ))
    .with_children(|c| {
        spawn_maps(c, ctx, host);
        spawn_form(c, ctx, host, session, state);
    });
}

/// The left panel: MAP (the registry's maps as cards, four to a row) and MODE (the picked map's modes).
fn spawn_maps(r: &mut ChildSpawnerCommands, ctx: &Ctx, host: &HostSettings) {
    let fonts = ctx.fonts;
    let reg = ctx.reg;
    let incoming = reg.maps.iter().filter(|m| !reg.available(&m.id)).count();
    let coming = super::coming::still_coming(super::coming::coming(), reg);
    let mut count = match incoming {
        0 => format!("{} maps", reg.maps.len()),
        n => format!("{} maps · {n} incoming", reg.maps.len()),
    };
    if !coming.is_empty() {
        count.push_str(&format!(" · {} coming", coming.len()));
    }
    let row_w = CARD_W * 4.0 + 16.0 * 3.0;
    r.spawn(panel_of(
        PanelKind::Base,
        Node {
            // the cards' row, the padding and the panel's line at its heaviest (UI OUTLINE: HEAVY)
            width: px(row_w + 56.0 + 2.0 * (theme().geometry.line + theme().outline(true).line_add) + 2.0),
            max_height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(28), px(24)),
            ..default()
        },
    ))
    .with_children(|p| {
        p.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|h| {
            h.spawn(fonts.lbl("Map"));
            h.spawn(spacer());
            h.spawn(fonts.role(TextRole::Help, count));
        });
        p.spawn((
            MapToggle,
            SegValue(map_index(reg, &host.map)),
            FocusRing(Focus::Host(HostItem::Map)),
            ring(),
            // More maps than fit: the grid gives way (scrolls) so MODE below keeps its whole height.
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(16),
                row_gap: px(16),
                margin: UiRect::top(px(12)),
                flex_shrink: 1.0,
                min_height: px(CARD_H),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            bevy::ui::RelativeCursorPosition::default(),
        ))
        .with_children(|t| {
            for (i, m) in reg.maps.iter().enumerate() {
                map_card(t, ctx, i, m, m.id.eq_ignore_ascii_case(&host.map));
            }
        });
        // CANON 3's maps that are being built: a strip of COMING tiles (not pickable) until each is registered.
        if !coming.is_empty() {
            let w = super::coming::tile_w(row_w, coming.len());
            p.spawn(Node { column_gap: px(super::coming::TILE_GAP), margin: UiRect::top(px(14)), ..default() })
                .with_children(|t| {
                    for c in &coming {
                        super::coming::coming_card(t, ctx, c, w);
                    }
                });
        }
        p.spawn(Node { align_items: AlignItems::Center, margin: UiRect::top(px(22)), ..default() }).with_children(
            |h| {
                h.spawn(fonts.lbl("Mode"));
                h.spawn(spacer());
                h.spawn(fonts.role(TextRole::Help, "The map's own modes"));
            },
        );
        // MODE: the map's own modes (SKYSHOT and LAUNCHERS open the lobby on their variant).
        p.spawn((
            ModeToggle,
            ModeRowFor(host.map.clone()),
            SegValue(mode_index(reg, &host.map, &ctx.mode.0)),
            FocusRing(Focus::Host(HostItem::Mode)),
            ring(),
            Node {
                flex_shrink: 0.0,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(16),
                row_gap: px(16),
                margin: UiRect::top(px(12)),
                ..default()
            },
        ))
        .with_children(|t| mode_cards(t, fonts, ctx.images, reg, &host.map, &ctx.mode.0));
    });
}

/// A settings row of the right column: its label, then its control (and help) under it.
fn setting(p: &mut ChildSpawnerCommands, fonts: &UiFonts, label: &str) {
    p.spawn((fonts.lbl(label), Node { margin: UiRect::top(px(16)), ..default() }));
}

/// The right panel: the lobby's settings, what CREATE LOBBY starts, and CREATE LOBBY.
fn spawn_form(r: &mut ChildSpawnerCommands, ctx: &Ctx, host: &HostSettings, session: &Session, state: &MenuState) {
    let fonts = ctx.fonts;
    let data = ctx.data;
    let reg = ctx.reg;
    let cap = cap_for(data, reg, host);
    let mode = ctx.mode;
    let access = ACCESS.iter().position(|(a, _)| *a == host.access).unwrap_or(0);
    let _ = state;
    r.spawn(panel_of(
        PanelKind::Base,
        Node {
            width: px(520),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(28), px(20)),
            ..default()
        },
    ))
    .with_children(|p| {
        p.spawn(fonts.role(TextRole::Help, copy::HOST_INTRO));
        setting(p, fonts, "Lobby name");
        let default_name = default_lobby_name(&session.local_name);
        field::spawn_field(
            p,
            fonts,
            FieldSpec {
                id: FieldId::LobbyName,
                role: TextRole::InputM,
                em: None,
                tnum: false,
                placeholder: default_name.clone(),
                max_chars: HostSettings::LOBBY_NAME_MAX,
                filter: Some(lobby_char),
                initial: if host.lobby_name.is_empty() { default_name } else { host.lobby_name.clone() },
                display: None,
            },
            input_box(None),
            |_| {},
        );

        setting(p, fonts, "Who can join");
        p.spawn((
            AccessToggle,
            SegValue(access),
            FocusRing(Focus::Host(HostItem::Access)),
            ring(),
            toggle_box(UiRect::top(px(8))),
        ))
        .with_children(|t| {
            for (i, (a, label)) in ACCESS.iter().enumerate() {
                let mut seg = t.spawn((
                    segment(fonts, label, TOGGLE, 34.0, false),
                    SegOption(i),
                    FocusTarget(Focus::Host(HostItem::Access)),
                ));
                if i == access {
                    seg.insert(Active(true));
                }
                if !access_enabled(*a) {
                    seg.insert(Disabled);
                }
            }
        });
        // Two lines tall for every option, so switching never moves the rows below.
        p.spawn((
            AccessHelp,
            fonts.role(TextRole::Help, copy::access_help(host.access, host.port)),
            Node { margin: UiRect::top(px(6)), min_height: px(37.7), ..default() },
        ));

        setting(p, fonts, "Max players");
        p.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, margin: UiRect::top(px(8)), ..default() })
            .with_children(|row| {
                let (value, step) = max_stepper(host.mode, host.max_players, cap);
                row.spawn((
                    stepper(fonts, value as i32, 2, cap as i32, step),
                    MaxStepper,
                    FocusRing(Focus::Host(HostItem::MaxPlayers)),
                    ring(),
                ));
                row.spawn((
                    MaxHelp,
                    fonts.role(TextRole::Help, max_help(data, host.mode, cap)),
                    Node { flex_shrink: 1.0, ..default() },
                ));
            });

        // TICK RATE and SNAPSHOT RATE, each with what it means; SNAPSHOT RATE's help is the upload it costs.
        let rates = [
            (HostItem::TickRate, "Tick rate", &data.net.tick_rates, host.tick_hz),
            (HostItem::Snapshots, "Snapshots", &data.net.snapshot_rates, host.snapshot_hz_in_play(data)),
        ];
        for (item, label, options, value) in rates {
            setting(p, fonts, label);
            let mut toggle = p.spawn((
                SegValue(rate_index(options, value)),
                FocusRing(Focus::Host(item)),
                ring(),
                toggle_box(UiRect::top(px(8))),
            ));
            if item == HostItem::TickRate {
                toggle.insert(TickToggle);
            } else {
                toggle.insert(SnapshotToggle);
            }
            toggle.with_children(|t| {
                for (i, hz) in options.iter().enumerate() {
                    let mut seg = t.spawn((
                        segment(fonts, &copy::hz_label(*hz), TOGGLE, 34.0, false),
                        SegOption(i),
                        FocusTarget(Focus::Host(item)),
                    ));
                    if *hz == value {
                        seg.insert(Active(true));
                    }
                    if item == HostItem::Snapshots && *hz > host.tick_hz {
                        seg.insert(Disabled);
                    }
                }
            });
            let below = Node { margin: UiRect::top(px(6)), ..default() };
            if item == HostItem::TickRate {
                p.spawn((fonts.role(TextRole::Help, copy::TICK_RATE_HELP), below));
            } else {
                let (text, color) = snapshot_help_text(data, host);
                p.spawn((SnapshotHelp, fonts.role_color(TextRole::Help, text, color), below));
            }
        }

        setting(p, fonts, "Port");
        p.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|row| {
            field::spawn_field(
                row,
                fonts,
                FieldSpec {
                    id: FieldId::Port,
                    role: TextRole::InputM,
                    em: None,
                    tnum: true,
                    placeholder: data.net.port.to_string(),
                    max_chars: 5,
                    filter: Some(port_char),
                    initial: host.port.to_string(),
                    display: None,
                },
                input_box(Some(136.0)),
                |_| {},
            );
            row.spawn((PortHelp, fonts.role(TextRole::Help, copy::PORT_HELP), Node { flex_shrink: 1.0, ..default() }));
        });

        p.spawn(spacer());
        // What CREATE LOBBY will start, why it could not host (a busy port), and CREATE LOBBY.
        p.spawn((
            CreateHelp,
            fonts.role(TextRole::Help, create_help_for(data, reg, &host.map, &mode.0)),
            Node { margin: UiRect::top(px(18)), ..default() },
        ));
        p.spawn((
            HostError,
            fonts.role_color(TextRole::Help, "", BAD),
            Node { display: Display::None, margin: UiRect::top(px(6)), ..default() },
        ));
        p.spawn(Node { margin: UiRect::top(px(14)), ..default() }).with_children(|b| {
            b.spawn((
                button(fonts, "Create lobby", BtnKind::Primary, BtnSize::L),
                CreateBtn,
                Click(MenuAction::CreateLobby),
                FocusTarget(Focus::Host(HostItem::Create)),
                FocusRing(Focus::Host(HostItem::Create)),
                ring(),
            ));
        });
    });
}

/// MAX PLAYERS' value and step for a mode: even and by twos for teams, by ones in free-for-all.
fn max_stepper(mode: MatchMode, wanted: u32, cap: u32) -> (u32, i32) {
    let v = wanted.clamp(2, cap.max(2));
    if mode.has_teams() { ((v - v % 2).max(2), 2) } else { (v, 1) }
}

/// The MAX PLAYERS the player wants, after the stepper shows `shown`. The stepper showing the wanted value as
/// the mode allows it (a MODE switch clamped it) keeps the wanted value, so a look at free-for-all does not
/// shrink a 5 v 5; any other value was stepped to and becomes the wanted one.
fn wanted_players(mode: MatchMode, wanted: u32, shown: u32, cap: u32) -> u32 {
    if shown == max_stepper(mode, wanted, cap).0 { wanted } else { shown }
}

fn max_help(data: &vetf_sim::GameData, mode: MatchMode, cap: u32) -> String {
    match mode {
        MatchMode::Ffa => copy::ffa_max_players_help(cap),
        MatchMode::Br => copy::br_max_players_help(cap),
        MatchMode::Frontline => copy::max_players_help(cap, data.rules.frontline.max_players),
        MatchMode::Campaign => format!("The squad: up to {cap} players, co-op."),
        _ => copy::max_players_help(cap, data.rules.tdm.max_players),
    }
}

fn create_help(data: &vetf_sim::GameData, mode: MatchMode) -> String {
    match mode {
        MatchMode::Ffa => copy::ffa_create_help(data.rules.ffa.score_limit),
        MatchMode::Br => copy::br_create_help(),
        MatchMode::Frontline => copy::frontline_create_help((data.rules.frontline.time_limit_s / 60.0).round() as u32),
        MatchMode::Campaign => {
            "Campaign: a co-op mission. Pick the mission and the difficulty in the lobby; the squad drops in together."
                .to_string()
        }
        _ => copy::create_help(data.rules.tdm.score_limit),
    }
}

/// What CREATE LOBBY starts: the range, a variant's own line, or the mode's rules.
fn create_help_for(data: &vetf_sim::GameData, reg: &MapRegistry, map: &str, mode: &str) -> String {
    match reg.mode(mode) {
        _ if vetf_sim::maps::is_gun_range(map) => "Gun range · practice and targets.".into(),
        Some(m) if m.mode == MatchMode::Range => "Gun range · practice and targets.".into(),
        Some(m) if m.variant != Variant::Standard && !m.blurb.is_empty() => m.blurb.clone(),
        Some(m) => create_help(data, m.mode),
        None => create_help(data, MatchMode::Tdm),
    }
}

/// The picked map's card lights, the mode stays one of the map's own (its match mode is HOST GAME's mode), and
/// CREATE LOBBY's help follows.
fn follow_map(
    mut host: ResMut<HostSettings>,
    mut mode: ResMut<HostMode>,
    data: Res<crate::config::Data>,
    reg: Res<MapRegistry>,
    mut maps: Query<&mut SegValue, With<MapToggle>>,
    mut help: Query<&mut Text, With<CreateHelp>>,
) {
    for mut value in &mut maps {
        let next = map_index(&reg, &host.map);
        if value.0 != next {
            value.0 = next;
        }
    }
    if let Some(spec) = mode_on_map(&reg, &host.map, &mode.0, host.mode) {
        if !mode.0.eq_ignore_ascii_case(&spec.id) {
            mode.0.clone_from(&spec.id);
        }
        if host.mode != spec.mode {
            host.mode = spec.mode;
        }
    }
    let text = create_help_for(&data, &reg, &host.map, &mode.0);
    for mut current in &mut help {
        if current.0 != text {
            current.0.clone_from(&text);
        }
    }
}

/// MODE's segments are the map's own: rebuilt when another map is picked.
fn rebuild_modes(
    host: Res<HostSettings>,
    mode: Res<HostMode>,
    reg: Res<MapRegistry>,
    (fonts, images): (Res<UiFonts>, Res<UiImages>),
    mut rows: Query<(Entity, &mut ModeRowFor, &mut SegValue), With<ModeToggle>>,
    mut commands: Commands,
) {
    for (e, mut built, mut value) in &mut rows {
        if built.0 == host.map {
            continue;
        }
        built.0.clone_from(&host.map);
        value.0 = mode_index(&reg, &host.map, &mode.0);
        commands.entity(e).despawn_children();
        let (map, picked) = (host.map.clone(), mode.0.clone());
        commands.entity(e).with_children(|t| mode_cards(t, &fonts, &images, &reg, &map, &picked));
    }
}

/// A new MODE re-limits MAX PLAYERS (free-for-all seats fewer, by ones) and rewrites the help lines.
#[allow(clippy::type_complexity)]
fn follow_mode(
    host: Res<HostSettings>,
    mode: Res<HostMode>,
    data: Res<crate::config::Data>,
    reg: Res<MapRegistry>,
    mut last: Local<Option<(MatchMode, String, String)>>,
    mut steppers: Query<&mut StepperValue, With<MaxStepper>>,
    mut toggles: Query<&mut SegValue, With<ModeToggle>>,
    mut texts: ParamSet<(Query<&mut Text, With<MaxHelp>>, Query<&mut Text, With<CreateHelp>>)>,
) {
    let now = (host.mode, host.map.clone(), mode.0.clone());
    if last.as_ref() == Some(&now) {
        return;
    }
    let first = last.is_none();
    *last = Some(now);
    let cap = cap_for(&data, &reg, &host);
    for mut s in &mut steppers {
        // From the wanted value, not the one shown: TDM 10 -> FFA 8 -> TDM shows 10 again.
        let (value, step) = max_stepper(host.mode, host.max_players, cap);
        let want = StepperValue { value: value as i32, min: 2, max: cap as i32, step };
        if *s != want {
            *s = want;
        }
    }
    for mut t in &mut toggles {
        let i = mode_index(&reg, &host.map, &mode.0);
        if t.0 != i {
            t.0 = i;
        }
    }
    if first {
        return;
    }
    let (max, create) = (max_help(&data, host.mode, cap), create_help_for(&data, &reg, &host.map, &mode.0));
    for mut t in &mut texts.p0() {
        if t.0 != max {
            t.0.clone_from(&max);
        }
    }
    for mut t in &mut texts.p1() {
        if t.0 != create {
            t.0.clone_from(&create);
        }
    }
}

/// TICK RATE limits SNAPSHOT RATE (no more snapshots than ticks: the faster ones are disabled and the toggle shows
/// the rate in play, keeping the wanted one for a switch back), and the upload help follows the rates and MAX
/// PLAYERS.
#[allow(clippy::type_complexity)]
fn follow_rates(
    host: Res<HostSettings>,
    data: Res<crate::config::Data>,
    mut last: Local<Option<(u32, u32, u32, MatchMode)>>,
    mut toggles: Query<(&mut SegValue, &Children), (With<SnapshotToggle>, Without<TickToggle>)>,
    mut ticks: Query<&mut SegValue, (With<TickToggle>, Without<SnapshotToggle>)>,
    segs: Query<(&SegOption, Has<Disabled>)>,
    mut help: Query<(&mut Text, &mut TextColor), With<SnapshotHelp>>,
    mut commands: Commands,
) {
    let now = (host.tick_hz, host.snapshot_hz, host.max_players, host.mode);
    if *last == Some(now) {
        return;
    }
    *last = Some(now);
    let rates = &data.net.snapshot_rates;
    for mut v in &mut ticks {
        let want = rate_index(&data.net.tick_rates, host.tick_hz);
        if v.0 != want {
            v.0 = want;
        }
    }
    for (mut v, kids) in &mut toggles {
        let want = rate_index(rates, host.snapshot_hz_in_play(&data));
        if v.0 != want {
            v.0 = want;
        }
        for kid in kids.iter() {
            let Ok((opt, disabled)) = segs.get(kid) else { continue };
            let off = rates.get(opt.0).is_some_and(|hz| *hz > host.tick_hz);
            if off && !disabled {
                commands.entity(kid).insert(Disabled);
            } else if !off && disabled {
                commands.entity(kid).remove::<Disabled>();
            }
        }
    }
    let (text, color) = snapshot_help_text(&data, &host);
    for (mut t, mut c) in &mut help {
        if t.0 != text {
            t.0.clone_from(&text);
        }
        if c.0 != color {
            c.0 = color;
        }
    }
}

/// The SNAPSHOT RATE the player wants after the toggle shows `shown`: like MAX PLAYERS, the toggle showing the
/// wanted rate as the tick rate allows it keeps the wanted one (a look at 60 Hz does not lose 120 snapshots).
fn wanted_snapshots(data: &vetf_sim::GameData, tick_hz: u32, wanted: u32, shown: u32) -> u32 {
    if shown == data.net.snapshot_hz_for(tick_hz, wanted) { wanted } else { shown }
}

/// CREATE LOBBY: host the map in the chosen mode; it opens in the lobby (on SKYSHOT's or LAUNCHERS' variant), or
/// straight into the range.
pub(super) fn actions(
    mut actions: MessageReader<MenuAction>,
    mut host: ResMut<HostSettings>,
    mode: Res<HostMode>,
    reg: Res<MapRegistry>,
    mut pending: ResMut<PendingVariant>,
    create: Query<Has<Disabled>, With<CreateBtn>>,
    mut requests: MessageWriter<NetRequest>,
) {
    for action in actions.read() {
        if *action != MenuAction::CreateLobby || create.iter().any(|disabled| disabled) || !reg.available(&host.map) {
            continue;
        }
        let Some(spec) = mode_on_map(&reg, &host.map, &mode.0, host.mode) else { continue };
        if host.mode != spec.mode {
            host.mode = spec.mode;
        }
        pending.0 = (spec.variant != Variant::Standard).then_some(spec.variant);
        requests.write(NetRequest::Host { map: host.map.clone(), lobby: spec.lobby });
    }
}

/// ←/→ on MODE, WHO CAN JOIN, TICK RATE and SNAPSHOTS; ←/→ and -/+ on MAX PLAYERS.
#[allow(clippy::type_complexity)]
pub(super) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<MenuState>,
    screens: Res<Screens>,
    (host, reg): (Res<HostSettings>, Res<MapRegistry>),
    data: Res<crate::config::Data>,
    mut toggles: Query<&mut SegValue, (With<AccessToggle>, Without<ModeToggle>, Without<MapToggle>)>,
    mut modes: Query<&mut SegValue, (With<ModeToggle>, Without<AccessToggle>, Without<MapToggle>)>,
    mut maps: Query<
        &mut SegValue,
        (With<MapToggle>, Without<ModeToggle>, Without<AccessToggle>, Without<TickToggle>, Without<SnapshotToggle>),
    >,
    mut rates: ParamSet<(
        Query<&mut SegValue, (With<TickToggle>, Without<ModeToggle>, Without<AccessToggle>, Without<MapToggle>)>,
        Query<&mut SegValue, (With<SnapshotToggle>, Without<ModeToggle>, Without<AccessToggle>, Without<MapToggle>)>,
    )>,
    mut steppers: Query<(Entity, &mut StepperValue), With<MaxStepper>>,
    step_buttons: Query<(&Interaction, &ChildOf), (Changed<Interaction>, With<StepperButton>)>,
) {
    // A click on the stepper's − / + also moves focus to it.
    for (i, parent) in &step_buttons {
        if *i == Interaction::Pressed && steppers.contains(parent.parent()) {
            state.focus = Focus::Host(HostItem::MaxPlayers);
            state.focus_visible = false;
        }
    }
    if !screens.is_empty() {
        return;
    }
    let less = keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::Minus, KeyCode::NumpadSubtract]);
    let more = keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::Equal, KeyCode::NumpadAdd]);
    if !(less || more) {
        return;
    }
    let delta = if more { 1 } else { -1 };
    match state.focus {
        Focus::Host(HostItem::Map) if !keys.any_just_pressed([KeyCode::Minus, KeyCode::Equal]) => {
            for mut v in &mut maps {
                let next = step_map(&reg, v.0, delta);
                if v.0 != next {
                    v.0 = next;
                }
            }
            state.focus_visible = true;
        }
        Focus::Host(HostItem::Mode) if !keys.any_just_pressed([KeyCode::Minus, KeyCode::Equal]) => {
            let n = map_modes(&reg, &host.map).len().max(1);
            for mut v in &mut modes {
                let next = (v.0 as i32 + delta).clamp(0, n as i32 - 1) as usize;
                if v.0 != next {
                    v.0 = next;
                }
            }
            state.focus_visible = true;
        }
        Focus::Host(HostItem::Access) if !keys.any_just_pressed([KeyCode::Minus, KeyCode::Equal]) => {
            for mut v in &mut toggles {
                let next = step_access(v.0, delta);
                if v.0 != next {
                    v.0 = next;
                }
            }
            state.focus_visible = true;
        }
        Focus::Host(HostItem::MaxPlayers) => {
            for (_, mut s) in &mut steppers {
                let next = (s.value + delta * s.step).clamp(s.min, s.max);
                if s.value != next {
                    s.value = next;
                }
            }
            state.focus_visible = true;
        }
        Focus::Host(HostItem::TickRate) if !keys.any_just_pressed([KeyCode::Minus, KeyCode::Equal]) => {
            for mut v in &mut rates.p0() {
                let next = (v.0 as i32 + delta).clamp(0, data.net.tick_rates.len() as i32 - 1) as usize;
                if v.0 != next {
                    v.0 = next;
                }
            }
            state.focus_visible = true;
        }
        Focus::Host(HostItem::Snapshots) if !keys.any_just_pressed([KeyCode::Minus, KeyCode::Equal]) => {
            // Only the rates the tick rate allows.
            let allowed = data.net.snapshot_rates.iter().filter(|hz| **hz <= host.tick_hz).count().max(1);
            for mut v in &mut rates.p1() {
                let next = (v.0 as i32 + delta).clamp(0, allowed as i32 - 1) as usize;
                if v.0 != next {
                    v.0 = next;
                }
            }
            state.focus_visible = true;
        }
        _ => {}
    }
}

/// Copy the panel's widgets into [`HostSettings`].
#[allow(clippy::too_many_arguments)]
fn settings_from_widgets(
    mut host: ResMut<HostSettings>,
    (mut mode, reg): (ResMut<HostMode>, Res<MapRegistry>),
    data: Res<crate::config::Data>,
    mut session: ResMut<Session>,
    fields: Query<&Field>,
    toggles: Query<&SegValue, (With<AccessToggle>, Changed<SegValue>)>,
    modes: Query<&SegValue, (With<ModeToggle>, Changed<SegValue>)>,
    maps: Query<&SegValue, (With<MapToggle>, Changed<SegValue>)>,
    steppers: Query<&StepperValue, (With<MaxStepper>, Changed<StepperValue>)>,
    ticks: Query<&SegValue, (With<TickToggle>, Changed<SegValue>)>,
    snapshots: Query<&SegValue, (With<SnapshotToggle>, Changed<SegValue>)>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    mut last_name: Local<String>,
) {
    let mut edited = false;
    for f in &fields {
        if !f.edited {
            continue;
        }
        match f.id {
            FieldId::LobbyName => {
                edited = true;
                let typed = if f.value.trim() == default_lobby_name(&session.local_name) { "" } else { f.value.trim() };
                if host.lobby_name != typed {
                    host.lobby_name = typed.to_string();
                }
            }
            FieldId::Port => {
                edited = true;
                if let Some(p) = parse_host_port(&f.value)
                    && host.port != p
                {
                    host.port = p;
                }
            }
            _ => {}
        }
    }
    // Typing clears a hosting error.
    if edited && session.host_error {
        session.status = None;
        session.host_error = false;
    }
    for v in &toggles {
        let access = ACCESS.get(v.0).map_or(JoinAccess::JoinCode, |(a, _)| *a);
        if host.access != access {
            host.access = access;
        }
    }
    // The map first: a new map rebuilds MODE (its segments then are the new map's).
    let mut new_map = false;
    for v in &maps {
        let Some(map) = reg.maps.get(v.0).filter(|m| reg.available(&m.id)) else { continue };
        if host.map != map.id {
            host.map.clone_from(&map.id);
            session.host_error = false;
            session.status = None;
            new_map = true;
        }
    }
    for v in modes.iter().filter(|_| !new_map) {
        let Some(spec) = map_modes(&reg, &host.map).get(v.0).copied() else { continue };
        if !mode.0.eq_ignore_ascii_case(&spec.id) {
            mode.0.clone_from(&spec.id);
        }
        if host.mode != spec.mode {
            host.mode = spec.mode;
        }
    }
    for s in &steppers {
        let cap = cap_for(&data, &reg, &host);
        let n = wanted_players(host.mode, host.max_players, s.value.max(2) as u32, cap);
        if host.max_players != n {
            host.max_players = n;
        }
    }
    for v in &ticks {
        let hz = data.net.tick_rates.get(v.0).copied().unwrap_or(data.net.tick_hz);
        if host.tick_hz != hz {
            host.tick_hz = hz;
        }
    }
    for v in &snapshots {
        let shown = data.net.snapshot_rates.get(v.0).copied().unwrap_or(data.net.snapshot_hz);
        let hz = wanted_snapshots(&data, host.tick_hz, host.snapshot_hz, shown);
        if host.snapshot_hz != hz {
            host.snapshot_hz = hz;
        }
    }
    // A new player name renames a lobby that still has the default name.
    if *last_name != session.local_name {
        let first = last_name.is_empty();
        last_name.clone_from(&session.local_name);
        if !first && host.lobby_name.is_empty() {
            for (id, mut ed) in &mut editors {
                if id.0 == FieldId::LobbyName {
                    field::set_value(&mut ed, &default_lobby_name(&session.local_name));
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn visuals(
    session: Res<Session>,
    host: Res<HostSettings>,
    reg: Res<MapRegistry>,
    mut fields: Query<(&Field, &mut BorderColor)>,
    steppers: Query<(&StepperValue, &Children), (With<MaxStepper>, Changed<StepperValue>)>,
    cells: Query<&Children>,
    step_buttons: Query<(Entity, &StepperButton, Has<Disabled>)>,
    create: Query<(Entity, Has<Disabled>), With<CreateBtn>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<StepperText>>,
        Query<(&mut Text, &mut TextColor), With<PortHelp>>,
        Query<(&mut Text, &mut Node), With<HostError>>,
        Query<&mut Text, With<AccessHelp>>,
    )>,
    mut commands: Commands,
) {
    // Port: digits, 1024-65535; anything else turns the field red and disables CREATE LOBBY.
    let mut port_ok = true;
    for (f, mut border) in &mut fields {
        if f.id != FieldId::Port {
            continue;
        }
        port_ok = parse_host_port(&f.value).is_some();
        let want = BorderColor::all(if port_ok { INK_COLOR } else { BAD });
        if *border != want {
            *border = want;
        }
    }
    let can = port_ok && reg.available(&host.map);
    for (e, disabled) in &create {
        if disabled == can {
            if can {
                commands.entity(e).remove::<Disabled>();
            } else {
                commands.entity(e).insert(Disabled);
            }
        }
    }
    for (mut t, mut c) in &mut texts.p1() {
        let (copy, color) = if port_ok { (copy::PORT_HELP, TEXT_MID) } else { (copy::PORT_ERROR, BAD) };
        if t.0 != copy {
            t.0 = copy.to_string();
            c.0 = color;
        }
    }
    // The stepper's value, and its − / + at the limits.
    for (v, kids) in &steppers {
        for cell in kids.iter() {
            for t in cells.get(cell).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default() {
                if let Ok(mut text) = texts.p0().get_mut(t) {
                    text.0 = v.value.to_string();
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
    if host.is_changed() {
        let help = copy::access_help(host.access, host.port);
        for mut t in &mut texts.p3() {
            if t.0 != help {
                t.0.clone_from(&help);
            }
        }
    }
    // A hosting error (port in use) shows under the action row.
    let msg = session.status.as_deref().filter(|_| session.host_error).unwrap_or_default();
    for (mut t, mut n) in &mut texts.p2() {
        if t.0 != msg {
            t.0 = msg.to_string();
        }
        let display = if msg.is_empty() { Display::None } else { Display::Flex };
        if n.display != display {
            n.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_focus_wraps_and_lan_only_is_skipped() {
        assert_eq!(step(HostItem::Name, 1), HostItem::Map);
        assert_eq!(step(HostItem::Map, 1), HostItem::Mode);
        assert_eq!(step(HostItem::Mode, 1), HostItem::Access);
        assert_eq!(step(HostItem::Name, -1), HostItem::Create);
        assert_eq!(step(HostItem::Create, 1), HostItem::Name);
        assert_eq!(step_access(0, 1), 1, "FRIENDS ONLY: an internet session only friends get into");
        assert_eq!(step_access(1, 1), 2, "LAN ONLY hosts without an internet invite");
        assert_eq!(step_access(3, -1), 2);
        assert_eq!(step_access(3, 1), 3, "no wrap");
        assert_eq!(step_access(0, -1), 0);
    }

    /// A test app running HOST GAME's widget systems (not the ones that need fonts), on the built-in registry.
    fn host_app() -> App {
        let d = vetf_sim::GameData::embedded();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(HostSettings::new(&d, None));
        app.insert_resource(crate::config::Data(std::sync::Arc::new(d)));
        app.insert_resource(MapRegistry::embedded());
        app.init_resource::<Session>();
        app.init_resource::<MenuState>();
        app.init_resource::<Screens>();
        app.init_resource::<PendingVariant>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.add_message::<MenuAction>();
        app.add_message::<NetRequest>();
        app.add_systems(Startup, init_host_mode);
        app.add_systems(Update, (keys, settings_from_widgets, follow_map, follow_mode, actions).chain());
        app
    }

    fn reg() -> MapRegistry {
        MapRegistry::embedded()
    }

    /// A map picked with the keys brings its row into view: up when above, down just enough when below.
    #[test]
    fn a_picked_map_scrolls_its_row_into_view() {
        let row = CARD_H + 16.0;
        let two_rows = 2.0 * CARD_H + 16.0;
        assert_eq!(scroll_to_row(0, two_rows, 0.0), 0.0);
        assert_eq!(scroll_to_row(5, two_rows, 0.0), 0.0, "row 2 shows already");
        assert_eq!(scroll_to_row(9, two_rows, 0.0), 2.0 * row + CARD_H - two_rows, "row 3: down just enough");
        assert_eq!(scroll_to_row(1, two_rows, 2.0 * row), 0.0, "row 1: back to the top");
    }

    /// HOST GAME's maps are the registry's: a card per map in its order, with its name; a map whose files are
    /// missing is INCOMING and ←/→ skip it.
    #[test]
    fn host_game_lists_the_registry_maps() {
        let reg = reg();
        let ids: Vec<&str> = reg.maps.iter().map(|m| m.id.as_str()).collect();
        for id in ["showhome_v3", "harbour_yard", "extraction", "fjord_range"] {
            assert!(ids.contains(&id), "{id} is a card");
        }
        // retired maps have no card (DIRECTION_LOG 56)
        for id in ["showhome", "showhome_v3_opt", "wervik_town"] {
            assert!(!ids.contains(&id), "{id} is retired");
        }
        assert!(!ids.contains(&"range"), "the fjord range replaced The Yard (DIRECTION_LOG 36)");
        // one version per map (DIRECTION_LOG 38): the full suburb lives on inside Landfall Valley, the Wervik test
        // block is gone from the menus
        for id in ["showhome_full", "wervik"] {
            assert!(!ids.contains(&id), "{id} has no card");
        }
        assert_eq!(map_index(&reg, "showhome_v3"), ids.iter().position(|i| *i == "showhome_v3").unwrap());
        let from = map_index(&reg, "showhome_v3");
        let next = step_map(&reg, from, 1);
        assert!(next != from && reg.available(&reg.maps[next].id), "the next map that can be hosted");
        assert_eq!(step_map(&reg, reg.maps.len() - 1, 1), reg.maps.len() - 1, "no wrap");
        // An INCOMING map (its `requires` missing) is skipped.
        let file: crate::hub::maps::MapsFile = ron::from_str(
            "(bodies: [(id: \"p\", name: \"P\", orbit: 0.0, angle_deg: 0.0, size: 1.0, color: 0, color2: 0)],
              modes: [(id: \"tdm\", name: \"T\", short: \"T\", mode: Tdm, lobby: true)],
              maps: [
                (id: \"a\", name: \"A\", body: \"p\", thumbnail: \"x.jpg\", modes: [\"tdm\"], max_players: 10),
                (id: \"b\", name: \"B\", body: \"p\", thumbnail: \"x.jpg\", modes: [\"tdm\"], max_players: 10,
                 requires: Some(\"nowhere\")),
                (id: \"c\", name: \"C\", body: \"p\", thumbnail: \"x.jpg\", modes: [\"tdm\"], max_players: 10),
              ])",
        )
        .unwrap();
        let small = MapRegistry::from_files([file], |p| p != "nowhere");
        assert!(!small.available("b"), "INCOMING");
        assert_eq!(step_map(&small, 0, 1), 2, "B is skipped");
        assert_eq!(step_map(&small, 2, -1), 0);
    }

    /// MODE offers the map's own modes: Showhome has SKYSHOT and LAUNCHERS, the range only RANGE; a mode the new map
    /// lacks falls back to its plain mode of the same match mode, else its first.
    #[test]
    fn mode_follows_the_maps_own_modes() {
        let reg = reg();
        let ids = |map: &str| map_modes(&reg, map).iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids("showhome"), ["tdm", "ffa", "skyshot", "launchers"]);
        assert_eq!(ids("fjord_range"), ["range"]);
        // Landfall Valley opens on its battle royale (DIRECTION_LOG 40), then the deathmatches.
        assert_eq!(ids("extraction"), ["br", "tdm", "ffa"]);
        assert_eq!(mode_on_map(&reg, "extraction", "br", MatchMode::Br).unwrap().id, "br");
        assert_eq!(mode_on_map(&reg, "showhome", "br", MatchMode::Br).unwrap().id, "tdm", "no battle royale there");
        assert_eq!(mode_on_map(&reg, "extraction", "skyshot", MatchMode::Tdm).unwrap().id, "tdm");
        assert_eq!(mode_on_map(&reg, "extraction", "ffa", MatchMode::Ffa).unwrap().id, "ffa");
        assert_eq!(mode_on_map(&reg, "fjord_range", "tdm", MatchMode::Tdm).unwrap().id, "range");
        assert_eq!(mode_on_map(&reg, "showhome", "launchers", MatchMode::Tdm).unwrap().id, "launchers");
        assert_eq!(mode_index(&reg, "showhome", "skyshot"), 2);
        let d = vetf_sim::GameData::embedded();
        assert!(create_help_for(&d, &reg, "showhome_v3", "tdm").contains("Team Deathmatch"));
        assert!(create_help_for(&d, &reg, "fjord_range", "range").starts_with("Gun range"));
        let sky = reg.mode("skyshot").unwrap();
        assert_eq!(create_help_for(&d, &reg, "showhome", "skyshot"), sky.blurb, "a variant's own line");
    }

    /// MAX PLAYERS' cap is the mode's and the map's own.
    #[test]
    fn max_players_follow_the_map_too() {
        let reg = reg();
        let d = vetf_sim::GameData::embedded();
        let mut h = HostSettings::new(&d, None);
        h.mode = MatchMode::Tdm;
        h.map = "showhome".into();
        assert_eq!(cap_for(&d, &reg, &h), 10);
        h.mode = MatchMode::Ffa;
        assert_eq!(cap_for(&d, &reg, &h), max_players_cap_for(&d, MatchMode::Ffa).min(10));
        h.map = "extraction".into();
        h.mode = MatchMode::Tdm;
        let m = reg.map("extraction").unwrap();
        assert_eq!(cap_for(&d, &reg, &h), m.max_players.min(max_players_cap_for(&d, MatchMode::Tdm)).max(2));
    }

    /// The widgets carry the picks into HOST GAME: a map card, then SKYSHOT; a map without SKYSHOT falls back to team
    /// deathmatch; CREATE LOBBY hosts the map in a lobby on SKYSHOT's variant, the range straight in.
    #[test]
    fn the_picks_carry_into_host_settings_and_create_lobby() {
        let mut app = host_app();
        app.update();
        let reg = reg();
        let map = app.world_mut().spawn((MapToggle, SegValue(map_index(&reg, "showhome_v3")))).id();
        let mode = app.world_mut().spawn((ModeToggle, SegValue(0))).id();
        app.update();
        assert_eq!(app.world().resource::<HostSettings>().map, "showhome_v3");
        app.world_mut().get_mut::<SegValue>(mode).unwrap().0 = mode_index(&reg, "showhome_v3", "skyshot");
        app.update();
        assert_eq!(app.world().resource::<HostMode>().0, "skyshot");
        assert_eq!(app.world().resource::<HostSettings>().mode, MatchMode::Tdm);
        app.world_mut().write_message(MenuAction::CreateLobby);
        app.update();
        let sent: Vec<NetRequest> = app.world_mut().resource_mut::<Messages<NetRequest>>().drain().collect();
        assert!(
            sent.iter().any(|r| matches!(r, NetRequest::Host { map, lobby: true } if map == "showhome_v3")),
            "{sent:?}"
        );
        assert_eq!(app.world().resource::<PendingVariant>().0, Some(Variant::Skyshot));
        // Extraction has no SKYSHOT: team deathmatch.
        app.world_mut().get_mut::<SegValue>(map).unwrap().0 = map_index(&reg, "extraction");
        app.update();
        app.update();
        assert_eq!(app.world().resource::<HostSettings>().map, "extraction");
        assert_eq!(app.world().resource::<HostMode>().0, "tdm");
        // The range: RANGE only, and no lobby.
        app.world_mut().get_mut::<SegValue>(map).unwrap().0 = map_index(&reg, "fjord_range");
        app.update();
        app.update();
        assert_eq!(app.world().resource::<HostMode>().0, "range");
        assert_eq!(app.world().resource::<HostSettings>().mode, MatchMode::Range);
        app.world_mut().write_message(MenuAction::CreateLobby);
        app.update();
        let sent: Vec<NetRequest> = app.world_mut().resource_mut::<Messages<NetRequest>>().drain().collect();
        let range = |r: &NetRequest| matches!(r, NetRequest::Host { map, lobby: false } if map == "fjord_range");
        assert!(sent.iter().any(range), "{sent:?}");
    }

    /// OLD HAVEN (`wervik_town`, the real Wervik centre, phase B; DIRECTION_LOG 38) stays in the registry, retired
    /// (DIRECTION_LOG 56): maps_wervik.ron fills maps.ron's slot, TDM and FFA, hostable once staged by `--host
    /// wervik_town`, and its id loads the town; it has no card.
    #[test]
    fn old_haven_is_retired_but_still_loads() {
        let registry = crate::hub::maps::MapRegistry::load();
        let m = registry.map("wervik_town").expect("wervik_town is registered");
        assert_eq!((m.name.as_str(), m.body.as_str()), ("Old Haven", "planet"));
        assert_eq!(m.modes, ["tdm", "ffa"]);
        assert!(crate::config::assets_root().join(&m.thumbnail).is_file(), "{}", m.thumbnail);
        assert!(registry.available("wervik_town"), "the staged town is there");
        // retired for now (DIRECTION_LOG 56): no card in HOST GAME, but the id still resolves and loads
        assert!(m.retired && registry.maps.iter().all(|x| !x.id.eq_ignore_ascii_case("wervik_town")));
        assert_eq!(vetf_sim::maps::wervik::by_name(&m.id), Some(vetf_sim::maps::wervik::TOWN));
        assert_eq!(crate::showhome_v3::map_title("wervik_town"), "Old Haven (WIP)");
        assert!(crate::showhome_v3::is_wervik("wervik_town"), "drawn with the Wervik kit and ground arrays");
    }

    /// TICK RATE and SNAPSHOTS: 120 Hz and 60 snapshots by default; at 60 Hz the 120-snapshot option is shown as
    /// 60 (no more snapshots than ticks) but stays wanted for a switch back; a rate stepped to sticks. The help
    /// warns past `net.ron`'s upload line.
    #[test]
    fn the_rates_default_to_120_hz_and_60_snapshots() {
        let d = vetf_sim::GameData::embedded();
        let mut h = HostSettings::new(&d, None);
        assert_eq!((h.tick_hz, h.snapshot_hz_in_play(&d)), (120, 60));
        assert_eq!(rate_index(&d.net.tick_rates, h.tick_hz), 1);
        assert_eq!(rate_index(&d.net.snapshot_rates, 60), 1);
        h.snapshot_hz = 120;
        h.tick_hz = 60;
        assert_eq!(h.snapshot_hz_in_play(&d), 60, "no more snapshots than ticks");
        assert_eq!(wanted_snapshots(&d, 60, 120, 60), 120, "only shown clamped");
        h.tick_hz = 120;
        assert_eq!(h.snapshot_hz_in_play(&d), 120, "back at 120 Hz: the wanted rate");
        assert_eq!(wanted_snapshots(&d, 120, 120, 30), 30, "a rate stepped to sticks");
        // 10 players at 120 snapshots: high; 30 snapshots: fine.
        assert!(upload(&d, &h).1, "{:?}", upload(&d, &h));
        h.snapshot_hz = 30;
        assert!(!upload(&d, &h).1);
        let (text, color) = snapshot_help_text(&d, &h);
        assert!(text.starts_with("≈ 2.") && text.contains("with 10 players"), "{text}");
        assert_eq!(color, TEXT_MID);
        h.max_players = 2;
        assert!(upload(&d, &h).0 < 0.2, "one friend: next to nothing");
    }

    #[test]
    fn max_players_follow_the_mode() {
        let d = vetf_sim::GameData::embedded();
        let (tdm, ffa) = (max_players_cap_for(&d, MatchMode::Tdm), max_players_cap_for(&d, MatchMode::Ffa));
        assert_eq!((tdm, ffa), (10, 8));
        assert_eq!(max_stepper(MatchMode::Tdm, 10, tdm), (10, 2));
        assert_eq!(max_stepper(MatchMode::Ffa, 10, ffa), (8, 1), "free-for-all seats 8");
        assert_eq!(max_stepper(MatchMode::Ffa, 5, ffa), (5, 1), "odd is fine without teams");
        assert_eq!(max_stepper(MatchMode::Tdm, 5, tdm), (4, 2), "teams of equal size");
        assert_eq!(max_stepper(MatchMode::Tdm, 0, tdm), (2, 2));
        assert!(create_help(&d, MatchMode::Ffa).contains("first to 25 kills"));
        assert!(max_help(&d, MatchMode::Ffa, ffa).starts_with("2–8"));
    }

    /// A look at free-for-all does not shrink a 5 v 5: MODE's clamp is only shown, the wanted 10 stays and
    /// team deathmatch shows it again. A value stepped to is kept, in either mode.
    #[test]
    fn max_players_survive_a_mode_round_trip() {
        let d = vetf_sim::GameData::embedded();
        let (tdm, ffa) = (max_players_cap_for(&d, MatchMode::Tdm), max_players_cap_for(&d, MatchMode::Ffa));
        let mut wanted = 10;
        // TDM -> FFA: the stepper shows 8 (follow_mode), which settings_from_widgets reads back next frame.
        let shown = max_stepper(MatchMode::Ffa, wanted, ffa).0;
        assert_eq!(shown, 8);
        wanted = wanted_players(MatchMode::Ffa, wanted, shown, ffa);
        assert_eq!(wanted, 10, "only shown clamped");
        // FFA -> TDM: back to 10.
        assert_eq!(max_stepper(MatchMode::Tdm, wanted, tdm).0, 10);
        assert_eq!(wanted_players(MatchMode::Tdm, wanted, 10, tdm), 10);
        // The player steps FFA down to 7: that sticks, and TDM shows 6 (even) but keeps wanting 7.
        wanted = wanted_players(MatchMode::Ffa, wanted, 7, ffa);
        assert_eq!(wanted, 7);
        assert_eq!(max_stepper(MatchMode::Tdm, wanted, tdm).0, 6);
        assert_eq!(wanted_players(MatchMode::Tdm, wanted, 6, tdm), 7);
        // ... and the lobby that CREATE LOBBY opens from it.
        assert_eq!(crate::net::hosted_players(&d, MatchMode::Tdm, 10), 10);
        assert_eq!(crate::net::hosted_players(&d, MatchMode::Ffa, 10), 8);
    }
}
