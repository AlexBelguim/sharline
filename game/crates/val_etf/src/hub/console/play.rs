//! PLAY on the ship console (LAYOUT.md section 5, "game modes are places"): a star map of the destinations, the map
//! cards on the picked body, a mode picker that only offers the picked map's modes, and CREATE LOBBY (LAUNCH for a
//! map without a lobby, the range). Everything here comes from the map registry (`hub::maps`, `data/maps.ron` and
//! its `maps_*.ron` add-ons), so a new map or mode needs no code. HOST GAME's settings sit beside it (`host.rs`), and
//! JOIN in the same side panel (`join.rs`).

use super::host::{CreateBtn, HostError};
use super::{Click, Ctx, Focus, FocusRing, FocusTarget, MenuAction, MenuState, palette, ring};
use crate::AppState;
use crate::hub::data::srgb;
use crate::hub::maps::{MapRegistry, MapSpec};
use crate::net::{HostSettings, NetRequest, Role, Session};
use crate::ui_kit::*;
use bevy::color::Mix;
use bevy::prelude::*;
use bevy::ui::{
    ColorStop, InterpolationColorSpace, RadialGradient, RadialGradientShape, RelativeCursorPosition, UiPosition,
};
use lightyear::prelude::{Client, MessageSender};
use vetf_net::{LobbyAction, MatchPhase, MatchState, ReliableChannel};
use vetf_sim::data::Variant;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PendingVariant>()
        .add_systems(Startup, init_pick)
        .add_systems(OnEnter(AppState::MainMenu), |mut p: ResMut<PendingVariant>| p.0 = None)
        .add_systems(Update, apply_pending_variant.run_if(in_state(AppState::InGame)))
        .add_systems(Update, scroll_maps.run_if(in_state(AppState::MainMenu)));
}

/// The mouse wheel scrolls the map cards while the pointer is over them (on the window or on a screen).
fn scroll_maps(
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode, &RelativeCursorPosition), With<MapList>>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }
    let step = match scroll.unit {
        bevy::input::mouse::MouseScrollUnit::Line => 60.0,
        bevy::input::mouse::MouseScrollUnit::Pixel => 1.0,
    };
    for (mut pos, node, cursor) in &mut lists {
        if cursor.cursor_over() {
            let max = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
            pos.y = (pos.y - scroll.delta.y * step).clamp(0.0, max);
        }
    }
}

/// What PLAY has picked: a body, a map on it and one of the map's modes (ids of the registry). Kept across visits.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct PlayPick {
    pub body: String,
    pub map: String,
    pub mode: String,
}

impl PlayPick {
    /// The pick for HOST GAME's map and mode (`--host`, `--mode`, or the defaults).
    pub fn from_host(reg: &MapRegistry, host: &HostSettings) -> Self {
        // a retired map (DIRECTION_LOG 56) has no card: open on the first map instead
        let map = reg.maps.iter().find(|m| m.id.eq_ignore_ascii_case(&host.map)).or(reg.maps.first());
        let mode = map
            .and_then(|m| reg.modes_for(m).into_iter().find(|s| s.mode == host.mode && s.variant == Variant::Standard))
            .or_else(|| map.and_then(|m| reg.modes_for(m).first().copied()));
        PlayPick {
            body: map.map_or_else(String::new, |m| m.body.clone()),
            map: map.map_or_else(String::new, |m| m.id.clone()),
            mode: mode.map_or_else(String::new, |m| m.id.clone()),
        }
    }

    /// A body: its first map that can be hosted (else its first), the mode kept if that map has it.
    pub fn pick_body(&mut self, reg: &MapRegistry, body: &str) {
        self.body = body.to_string();
        let maps: Vec<&MapSpec> = reg.maps_on(body).collect();
        match maps.iter().find(|m| reg.available(&m.id)).or(maps.first()) {
            Some(m) => {
                let id = m.id.clone();
                self.pick_map(reg, &id);
            }
            None => self.map.clear(),
        }
    }

    pub fn pick_map(&mut self, reg: &MapRegistry, map: &str) {
        let Some(m) = reg.map(map) else { return };
        self.body.clone_from(&m.body);
        self.map.clone_from(&m.id);
        self.mode = reg.pick_mode(m, &self.mode).map_or_else(String::new, |s| s.id.clone());
    }

    /// A mode, if the map supports it.
    pub fn pick_mode(&mut self, reg: &MapRegistry, mode: &str) {
        if let Some(m) = reg.map(&self.map)
            && reg.modes_for(m).iter().any(|s| s.id == mode)
        {
            self.mode = mode.to_string();
        }
    }

    /// HOST GAME follows the pick (its map and the match mode, which sets MAX PLAYERS' cap).
    pub fn apply(&self, reg: &MapRegistry, host: &mut HostSettings) {
        if let Some(m) = reg.map(&self.map)
            && host.map != m.id
        {
            host.map.clone_from(&m.id);
        }
        if let Some(s) = reg.mode(&self.mode)
            && host.mode != s.mode
        {
            host.mode = s.mode;
        }
    }

    /// The pick can be launched: a map that is there, and a mode of it.
    pub fn launchable(&self, reg: &MapRegistry) -> bool {
        reg.map(&self.map).is_some_and(|m| reg.available(&m.id) && reg.modes_for(m).iter().any(|s| s.id == self.mode))
    }
}

/// SKYSHOT and LAUNCHERS open the lobby on their variant: the host's lobby is told once it is up, as if the host had
/// picked it there (`lobby.rs` VARIANT).
#[derive(Resource, Debug, Default)]
pub struct PendingVariant(pub Option<Variant>);

fn init_pick(mut commands: Commands, reg: Res<MapRegistry>, mut host: ResMut<HostSettings>) {
    let pick = PlayPick::from_host(&reg, &host);
    pick.apply(&reg, &mut host);
    commands.insert_resource(pick);
}

pub(crate) fn apply_pending_variant(
    mut pending: ResMut<PendingVariant>,
    session: Res<Session>,
    matches: Query<&MatchState>,
    mut senders: Query<&mut MessageSender<LobbyAction>, With<Client>>,
) {
    let Some(v) = pending.0 else { return };
    if session.role != Role::Host {
        pending.0 = None;
        return;
    }
    let Some(m) = matches.iter().next() else { return };
    if !m.mode.is_deathmatch() || m.phase != MatchPhase::Lobby || m.settings.variant == v {
        pending.0 = None;
        return;
    }
    for mut s in &mut senders {
        s.send::<ReliableChannel>(LobbyAction::SetVariant(v));
        pending.0 = None;
    }
}

// ---------------------------------------------------------------------------------------------- spawn

/// The PLAY tab's keyboard stops (the side panel's are HOST GAME's and JOIN GAME's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlayItem {
    Bodies,
    Maps,
    Modes,
    Launch,
}

impl PlayItem {
    pub const ORDER: [PlayItem; 4] = [PlayItem::Bodies, PlayItem::Maps, PlayItem::Modes, PlayItem::Launch];

    pub fn step(self, delta: i32) -> PlayItem {
        let i = Self::ORDER.iter().position(|p| *p == self).unwrap_or(0) as i32;
        Self::ORDER[(i + delta).clamp(0, Self::ORDER.len() as i32 - 1) as usize]
    }
}

/// A body on the star map or in the destination list (an index into the registry's bodies).
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct BodyButton(usize);

/// The picked body's map cards, rebuilt when the pick changes.
#[derive(Component)]
pub(super) struct MapList(Option<PlayPick>);

#[derive(Component, Debug, Clone, Copy)]
pub(super) struct MapCard;

/// The mode picker, rebuilt with the map cards.
#[derive(Component)]
pub(super) struct ModeRow;

#[derive(Component, Debug, Clone, Copy)]
pub(super) struct ModeChip;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayText {
    BodyName,
    BodyBlurb,
    ModeBlurb,
    LaunchLabel,
    LaunchHelp,
}

/// On CREATE LOBBY while the picked map cannot be hosted yet (its `requires` asset is missing).
#[derive(Component)]
pub(crate) struct Unavailable;

/// The star map's size and its rings (px).
const STAR_W: f32 = 470.0;
const STAR_H: f32 = 360.0;

fn ring_radius(orbit: f32) -> f32 {
    if orbit <= 0.0 { 0.0 } else { 46.0 + 50.0 * orbit }
}

/// A body's place on the star map (its centre) and its diameter.
pub fn star_place(orbit: f32, angle_deg: f32, size: f32) -> (Vec2, f32) {
    let r = ring_radius(orbit);
    let a = angle_deg.to_radians();
    (Vec2::new(STAR_W * 0.5 + r * a.cos(), STAR_H * 0.5 - r * a.sin()), 20.0 + 70.0 * size)
}

fn body_gradient(color: u32, color2: u32) -> BackgroundGradient {
    BackgroundGradient::from(
        RadialGradient::new(
            UiPosition::TOP_LEFT.at_percent(35.0, 32.0),
            RadialGradientShape::FarthestCorner,
            vec![
                ColorStop::new(srgb(color2).mix(&Color::WHITE, 0.15), percent(0)),
                ColorStop::new(srgb(color), percent(55)),
                ColorStop::new(srgb(color).mix(&Color::BLACK, 0.55), percent(100)),
            ],
        )
        .in_color_space(InterpolationColorSpace::Srgba),
    )
}

/// A body circle's looks: a violet ring when picked.
const BODY_LOOKS: Looks = Looks::new(
    Look::new(Color::NONE, Color::NONE, TEXT_MID),
    Look::new(Color::NONE, white(0.5), TEXT_HI),
    Look::new(Color::NONE, palette::VIOLET, TEXT_HI),
);

const CARD_LOOKS: Looks = Looks::new(
    Look::new(W04, STROKE, TEXT),
    Look::new(W07, STROKE_HI, TEXT_HI),
    Look::new(hexa(0x7A4DE0, 0.16), palette::VIOLET, TEXT_HI),
);

const CHIP_LOOKS: Looks = Looks::new(
    Look::new(W05, STROKE, TEXT_MID),
    Look::new(W10, STROKE_HI, TEXT_HI),
    Look::new(palette::VIOLET, palette::VIOLET, TEXT_HI),
);

const ROW_LOOKS: Looks = Looks::new(
    Look::new(Color::NONE, Color::NONE, TEXT_MID),
    Look::new(W05, Color::NONE, TEXT_HI),
    Look::new(hexa(0x7A4DE0, 0.14), Color::NONE, TEXT_HI),
);

/// PLAY's two left columns (the side panel is the menu's).
pub(super) fn spawn(p: &mut ChildSpawnerCommands, ctx: &Ctx, reg: &MapRegistry) {
    let fonts = ctx.fonts;
    // The star map and the destination list.
    p.spawn(Node { width: px(STAR_W), flex_shrink: 0.0, flex_direction: FlexDirection::Column, ..default() })
        .with_children(|col| {
            col.spawn(fonts.lbl("Star map"));
            col.spawn((
                Node {
                    width: px(STAR_W),
                    height: px(STAR_H),
                    margin: UiRect::top(px(10)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(12)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(hexa(0x9FB394, 0.10)),
                BorderColor::all(STROKE),
            ))
            .with_children(|m| {
                let mut rings: Vec<f32> = reg.bodies.iter().map(|b| b.orbit).filter(|o| *o > 0.0).collect();
                rings.sort_by(f32::total_cmp);
                rings.dedup();
                for o in rings {
                    let r = ring_radius(o);
                    m.spawn((
                        Node {
                            width: px(2.0 * r),
                            height: px(2.0 * r),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(percent(50)),
                            ..abs(Some(STAR_W * 0.5 - r), None, Some(STAR_H * 0.5 - r), None)
                        },
                        BorderColor::all(white(0.14)),
                        Pickable::IGNORE,
                    ));
                }
                for (i, b) in reg.bodies.iter().enumerate() {
                    let (c, d) = star_place(b.orbit, b.angle_deg, b.size);
                    m.spawn((
                        Button,
                        BodyButton(i),
                        Click(MenuAction::Body(i)),
                        FocusTarget(Focus::Play(PlayItem::Bodies)),
                        Node {
                            width: px(d),
                            height: px(d),
                            border: UiRect::all(px(3)),
                            border_radius: BorderRadius::all(percent(50)),
                            ..abs(Some(c.x - d * 0.5), None, Some(c.y - d * 0.5), None)
                        },
                        BorderColor::all(Color::NONE),
                        BODY_LOOKS,
                        Active(false),
                    ))
                    .with_children(|ball| {
                        ball.spawn((
                            Node {
                                width: percent(100),
                                height: percent(100),
                                border_radius: BorderRadius::all(percent(50)),
                                ..default()
                            },
                            body_gradient(b.color, b.color2),
                            Pickable::IGNORE,
                        ));
                    });
                    m.spawn((
                        fonts.micro(b.name.clone()),
                        Pickable::IGNORE,
                        Node {
                            width: px(140),
                            justify_content: JustifyContent::Center,
                            ..abs(Some(c.x - 70.0), None, Some(c.y + d * 0.5 + 4.0), None)
                        },
                        TextLayout::justify(Justify::Center),
                    ));
                }
            });
            // The same destinations as a list: what each holds.
            col.spawn((
                FocusRing(Focus::Play(PlayItem::Bodies)),
                ring(),
                Node { flex_direction: FlexDirection::Column, margin: UiRect::top(px(14)), ..default() },
            ))
            .with_children(|list| {
                for (i, b) in reg.bodies.iter().enumerate() {
                    let n = reg.maps_on(&b.id).count();
                    let right = match n {
                        0 => "Kept for later".to_string(),
                        1 => "1 map".to_string(),
                        n => format!("{n} maps"),
                    };
                    list.spawn((
                        Button,
                        BodyButton(i),
                        Click(MenuAction::Body(i)),
                        FocusTarget(Focus::Play(PlayItem::Bodies)),
                        Node {
                            height: px(40),
                            padding: UiRect::horizontal(px(12)),
                            column_gap: px(12),
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(px(8)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ROW_LOOKS,
                        Active(false),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                width: px(14),
                                height: px(14),
                                border_radius: BorderRadius::all(percent(50)),
                                ..default()
                            },
                            body_gradient(b.color, b.color2),
                        ));
                        row.spawn((fonts.role(TextRole::NavSub, b.name.clone()), Ink));
                        row.spawn(spacer());
                        row.spawn(fonts.micro(right));
                    });
                }
            });
        });
    // The picked body's maps, the mode picker and CREATE LOBBY.
    p.spawn(Node { flex_grow: 1.0, min_width: px(0), flex_direction: FlexDirection::Column, ..default() })
        .with_children(|col| {
            col.spawn((PlayText::BodyName, fonts.role(TextRole::FlyoutTitle, "")));
            col.spawn((
                PlayText::BodyBlurb,
                fonts.role(TextRole::Help, ""),
                Node { margin: UiRect::top(px(4)), ..default() },
            ));
            col.spawn((
                MapList(None),
                FocusRing(Focus::Play(PlayItem::Maps)),
                ring(),
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    margin: UiRect::top(px(14)),
                    max_height: px(400),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition::default(),
                RelativeCursorPosition::default(),
            ));
            col.spawn((fonts.lbl("Mode"), Node { margin: UiRect::top(px(18)), ..default() }));
            col.spawn((
                ModeRow,
                FocusRing(Focus::Play(PlayItem::Modes)),
                ring(),
                Node {
                    column_gap: px(8),
                    row_gap: px(8),
                    flex_wrap: FlexWrap::Wrap,
                    margin: UiRect::top(px(8)),
                    ..default()
                },
            ));
            col.spawn((
                PlayText::ModeBlurb,
                fonts.role(TextRole::Help, ""),
                Node { margin: UiRect::top(px(10)), min_height: px(38), ..default() },
            ));
            col.spawn(spacer());
            col.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                let looks = BtnKind::Primary.looks();
                row.spawn((
                    Button,
                    button_node(BtnSize::L),
                    BackgroundColor(looks.idle.bg),
                    BorderColor::all(looks.idle.border),
                    looks,
                    CreateBtn,
                    Click(MenuAction::CreateLobby),
                    FocusTarget(Focus::Play(PlayItem::Launch)),
                    FocusRing(Focus::Play(PlayItem::Launch)),
                    ring(),
                    children![(
                        PlayText::LaunchLabel,
                        fonts.role_color(TextRole::BtnL, "Create lobby", looks.idle.ink),
                        Ink
                    )],
                ));
                row.spawn(keycap(fonts, "Enter", KeyStyle::Solid, 22.0));
                row.spawn((
                    PlayText::LaunchHelp,
                    fonts.role(TextRole::Help, ""),
                    Node { flex_shrink: 1.0, ..default() },
                ));
            });
            // Why it could not host (a busy port).
            col.spawn((
                HostError,
                fonts.role_color(TextRole::Help, "", BAD),
                Node { display: Display::None, margin: UiRect::top(px(8)), ..default() },
            ));
        });
}

/// One map card: the thumbnail, the name with its tags, the modes it has, its seats.
fn card(
    list: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    server: &AssetServer,
    reg: &MapRegistry,
    data: &vetf_sim::GameData,
    i: usize,
    picked: bool,
) {
    let m = &reg.maps[i];
    let body = reg.body(&m.body);
    let available = reg.available(&m.id);
    list.spawn((
        Button,
        MapCard,
        Click(MenuAction::Map(i)),
        FocusTarget(Focus::Play(PlayItem::Maps)),
        Node {
            height: px(124),
            flex_shrink: 0.0,
            padding: UiRect::all(px(8)),
            column_gap: px(16),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(CARD_LOOKS.idle.bg),
        BorderColor::all(CARD_LOOKS.idle.border),
        CARD_LOOKS,
        Active(picked),
    ))
    .with_children(|c| {
        let thumb = Node {
            width: px(186),
            height: px(104),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(6)),
            overflow: Overflow::clip(),
            ..default()
        };
        if crate::config::assets_root().join(&m.thumbnail).is_file() {
            c.spawn((thumb, Pickable::IGNORE)).with_children(|t| {
                t.spawn((
                    ImageNode::new(server.load(m.thumbnail.clone())),
                    Node { width: percent(100), height: percent(100), ..default() },
                ));
            });
        } else {
            // No picture yet: the body's colours.
            let (a, b) = body.map_or((0x5E6773, 0x2B3036), |b| (b.color, b.color2));
            c.spawn((thumb, body_gradient(a, b), Pickable::IGNORE));
        }
        c.spawn((
            Node { flex_direction: FlexDirection::Column, min_width: px(0), row_gap: px(6), ..default() },
            Pickable::IGNORE,
        ))
        .with_children(|t| {
            t.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|h| {
                h.spawn((fonts.role(TextRole::ListName, m.name.to_uppercase()), Ink, TextLayout::no_wrap()));
                if let Some(tag) = &m.tag {
                    h.spawn(tag_chip(fonts, tag, WARN));
                }
                if !available {
                    h.spawn(tag_chip(fonts, "Incoming", TEXT_LOW));
                }
            });
            t.spawn(Node { column_gap: px(6), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
                for s in reg.modes_for(m) {
                    r.spawn((
                        Node {
                            padding: UiRect::axes(px(7), px(2)),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(W08),
                        children![fonts.micro(s.short.clone())],
                    ));
                }
            });
            let seats = reg.modes_for(m).iter().map(|s| reg.max_players(data, m, s.mode)).max().unwrap_or(2);
            t.spawn(fonts.role(TextRole::Sub, format!("Up to {seats} players").to_uppercase()));
        });
    });
}

fn tag_chip(fonts: &UiFonts, label: &str, color: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(6), px(1)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BorderColor::all(color),
        children![fonts.role_color(TextRole::Micro, label.to_uppercase(), color)],
    )
}

// ---------------------------------------------------------------------------------------------- systems

/// The cards, the mode picker and the texts follow the pick (and the registry).
#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    pick: Option<Res<PlayPick>>,
    reg: Res<MapRegistry>,
    data: Res<crate::config::Data>,
    fonts: Res<UiFonts>,
    server: Res<AssetServer>,
    mut lists: Query<(Entity, &mut MapList)>,
    modes: Query<Entity, With<ModeRow>>,
    mut bodies: Query<(&BodyButton, &mut Active), (Without<MapCard>, Without<ModeChip>)>,
    mut texts: Query<(&PlayText, &mut Text)>,
    create: Query<(Entity, Has<Unavailable>), With<CreateBtn>>,
    mut commands: Commands,
) {
    let Some(pick) = pick else { return };
    for (e, mut shown) in &mut lists {
        if shown.0.as_ref() == Some(&*pick) && !reg.is_changed() {
            continue;
        }
        shown.0 = Some(pick.clone());
        let on_body: Vec<usize> = (0..reg.maps.len()).filter(|i| reg.maps[*i].body == pick.body).collect();
        commands.entity(e).despawn_children().with_children(|list| {
            for i in &on_body {
                card(list, &fonts, &server, &reg, &data, *i, reg.maps[*i].id == pick.map);
            }
            if on_body.is_empty() {
                list.spawn((
                    Node {
                        height: px(124),
                        padding: UiRect::all(px(16)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(10)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(STROKE),
                    children![fonts.role(TextRole::Help, "Nothing to land on here yet: kept for a future map.")],
                ));
            }
        });
        let map = reg.map(&pick.map).filter(|m| m.body == pick.body);
        for row in &modes {
            commands.entity(row).despawn_children().with_children(|r| {
                for s in map.map(|m| reg.modes_for(m)).unwrap_or_default() {
                    let i = reg.modes.iter().position(|x| x.id == s.id).unwrap_or(0);
                    r.spawn((
                        Button,
                        ModeChip,
                        Click(MenuAction::Mode(i)),
                        FocusTarget(Focus::Play(PlayItem::Modes)),
                        Node {
                            height: px(40),
                            padding: UiRect::horizontal(px(18)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(8)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(CHIP_LOOKS.idle.bg),
                        BorderColor::all(CHIP_LOOKS.idle.border),
                        CHIP_LOOKS,
                        Active(s.id == pick.mode),
                        children![(fonts.role(TextRole::Toggle, s.name.clone()), Ink)],
                    ));
                }
            });
        }
        let body = reg.body(&pick.body);
        let mode = reg.mode(&pick.mode).filter(|_| map.is_some());
        let available = map.is_some_and(|m| reg.available(&m.id));
        let launch = match (map, mode) {
            (Some(_), _) if !available => "Incoming",
            (Some(_), Some(s)) if !s.lobby => "Launch",
            _ => "Create lobby",
        };
        let help = match (map, mode) {
            (Some(m), Some(s)) if available => {
                let seats = reg.max_players(&data, m, s.mode);
                let line = match s.mode {
                    vetf_net::MatchMode::Ffa => super::copy::ffa_create_help(data.rules.ffa.score_limit),
                    vetf_net::MatchMode::Tdm => super::copy::create_help(data.rules.tdm.score_limit),
                    vetf_net::MatchMode::Range => "The range: friends can join while you shoot.".to_string(),
                    vetf_net::MatchMode::Br => super::copy::br_create_help(),
                    vetf_net::MatchMode::Frontline => {
                        "Frontline: take the live post to push the front toward their end; take their last post to win."
                            .to_string()
                    }
                    vetf_net::MatchMode::Campaign => {
                        "Campaign: a mission with your squad against the port's frames. Pick it in the lobby."
                            .to_string()
                    }
                };
                format!("{line} Up to {seats} players.")
            }
            (Some(_), _) => "Not in this build yet: it lands as soon as its map is in the game files.".to_string(),
            _ => String::new(),
        };
        for (which, mut t) in &mut texts {
            let want = match which {
                PlayText::BodyName => body.map_or_else(String::new, |b| b.name.to_uppercase()),
                PlayText::BodyBlurb => body.map_or_else(String::new, |b| b.blurb.clone()),
                PlayText::ModeBlurb => mode.map_or_else(String::new, |s| s.blurb.clone()),
                PlayText::LaunchLabel => TextRole::BtnL.case(launch),
                PlayText::LaunchHelp => help.clone(),
            };
            if t.0 != want {
                t.0 = want;
            }
        }
        for (e, unavailable) in &create {
            let blocked = !pick.launchable(&reg);
            if blocked && !unavailable {
                commands.entity(e).insert(Unavailable);
            } else if !blocked && unavailable {
                commands.entity(e).remove::<Unavailable>();
            }
        }
    }
    let picked = reg.bodies.iter().position(|b| b.id == pick.body);
    for (b, mut on) in &mut bodies {
        let want = Some(b.0) == picked;
        if on.0 != want {
            on.0 = want;
        }
    }
}

/// The picks and CREATE LOBBY / LAUNCH.
#[allow(clippy::too_many_arguments)]
pub(super) fn actions(
    mut actions: MessageReader<MenuAction>,
    mut state: ResMut<MenuState>,
    reg: Res<MapRegistry>,
    pick: Option<ResMut<PlayPick>>,
    mut host: ResMut<HostSettings>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingVariant>,
    create: Query<Has<Disabled>, With<CreateBtn>>,
    mut requests: MessageWriter<NetRequest>,
) {
    let Some(mut pick) = pick else { return };
    for action in actions.read() {
        match *action {
            MenuAction::Body(i) => {
                if let Some(b) = reg.bodies.get(i) {
                    let id = b.id.clone();
                    pick.pick_body(&reg, &id);
                    state.focus = Focus::Play(PlayItem::Bodies);
                }
            }
            MenuAction::Map(i) => {
                if let Some(m) = reg.maps.get(i) {
                    let id = m.id.clone();
                    pick.pick_map(&reg, &id);
                    state.focus = Focus::Play(PlayItem::Maps);
                }
            }
            MenuAction::Mode(i) => {
                if let Some(s) = reg.modes.get(i) {
                    let id = s.id.clone();
                    pick.pick_mode(&reg, &id);
                    state.focus = Focus::Play(PlayItem::Modes);
                }
            }
            MenuAction::CreateLobby => {
                if !pick.launchable(&reg) || create.iter().any(|disabled| disabled) {
                    continue;
                }
                let (Some(map), Some(mode)) = (reg.map(&pick.map), reg.mode(&pick.mode)) else { continue };
                pick.apply(&reg, &mut host);
                session.host_error = false;
                pending.0 = (mode.variant != Variant::Standard).then_some(mode.variant);
                requests.write(NetRequest::Host { map: map.id.clone(), lobby: mode.lobby });
            }
            _ => {}
        }
        // HOST GAME follows every pick (MAX PLAYERS' cap follows the match mode).
        pick.apply(&reg, &mut host);
    }
}

/// ←/→ on the star map, the map cards and the modes (↑/↓ move between them, in the menu's keyboard).
pub(super) fn step_value(item: PlayItem, delta: i32, reg: &MapRegistry, pick: &mut PlayPick) {
    match item {
        PlayItem::Bodies => {
            let n = reg.bodies.len() as i32;
            if n == 0 {
                return;
            }
            let i = reg.bodies.iter().position(|b| b.id == pick.body).unwrap_or(0) as i32;
            let id = reg.bodies[(i + delta).rem_euclid(n) as usize].id.clone();
            pick.pick_body(reg, &id);
        }
        PlayItem::Maps => {
            let ids: Vec<String> = reg.maps_on(&pick.body).map(|m| m.id.clone()).collect();
            let Some(i) = ids.iter().position(|m| *m == pick.map) else { return };
            let next = (i as i32 + delta).clamp(0, ids.len() as i32 - 1) as usize;
            pick.pick_map(reg, &ids[next]);
        }
        PlayItem::Modes => {
            let Some(m) = reg.map(&pick.map) else { return };
            let ids: Vec<String> = reg.modes_for(m).iter().map(|s| s.id.clone()).collect();
            let Some(i) = ids.iter().position(|s| *s == pick.mode) else { return };
            let next = (i as i32 + delta).clamp(0, ids.len() as i32 - 1) as usize;
            pick.mode.clone_from(&ids[next]);
        }
        PlayItem::Launch => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (MapRegistry, HostSettings) {
        let d = vetf_sim::GameData::embedded();
        (MapRegistry::embedded(), HostSettings::new(&d, None))
    }

    /// PLAY opens on HOST GAME's map and mode; picking another body takes its first map and keeps the mode where it
    /// can; a mode the map lacks cannot be picked.
    #[test]
    fn picks_follow_the_registry() {
        let (reg, mut host) = setup();
        let mut pick = PlayPick::from_host(&reg, &host);
        assert_eq!((pick.body.as_str(), pick.map.as_str(), pick.mode.as_str()), ("ocean_moon", "harbour_yard", "tdm"));
        pick.pick_mode(&reg, "ffa");
        // The gun range is the fjord range on the ice moon (DIRECTION_LOG 36).
        pick.pick_body(&reg, "ice_moon");
        assert_eq!((pick.map.as_str(), pick.mode.as_str()), ("rimewell", "ffa"), "its first map, the mode kept");
        pick.pick_map(&reg, "fjord_range");
        assert_eq!(
            (pick.map.as_str(), pick.mode.as_str()),
            ("fjord_range", "range"),
            "the range has only its own mode"
        );
        pick.pick_mode(&reg, "tdm");
        assert_eq!(pick.mode, "range", "no TDM on the range");
        pick.apply(&reg, &mut host);
        assert_eq!((host.map.as_str(), host.mode), ("fjord_range", vetf_net::MatchMode::Range));
        pick.pick_map(&reg, "showhome_v3");
        assert_eq!((pick.body.as_str(), pick.mode.as_str()), ("ocean_moon", "tdm"));
        pick.pick_mode(&reg, "skyshot");
        pick.apply(&reg, &mut host);
        assert_eq!((host.map.as_str(), host.mode), ("showhome_v3", vetf_net::MatchMode::Tdm), "SKYSHOT is a TDM");
        assert!(pick.launchable(&reg));
        // The range moon has nothing since The Yard left (its body stays on the star map).
        pick.pick_body(&reg, "range_moon");
        assert!(pick.map.is_empty() && !pick.launchable(&reg), "nothing on the range moon now");
    }

    /// The planet's first map is LANDFALL VALLEY (`extraction`). OLD HAVEN (`wervik_town`) is retired for now
    /// (DIRECTION_LOG 56) and WERVIK (TEST) is not offered (DIRECTION_LOG 38): neither has a card.
    #[test]
    fn the_planet_offers_landfall_valley_only() {
        let (reg, _) = setup();
        let mut pick = PlayPick::from_host(&reg, &setup().1);
        pick.pick_body(&reg, "planet");
        assert_eq!(pick.map, "extraction");
        assert!(reg.maps_on("planet").all(|m| m.id != "wervik"), "no Wervik test card");
        assert!(reg.maps_on("planet").all(|m| m.id != "wervik_town"), "no Old Haven card");
    }

    #[test]
    fn arrows_step_through_bodies_maps_and_modes() {
        let (reg, host) = setup();
        let mut pick = PlayPick::from_host(&reg, &host);
        assert_eq!(pick.map, "harbour_yard", "the default host map (DIRECTION_LOG 56)");
        step_value(PlayItem::Maps, 1, &reg, &mut pick);
        assert_eq!(pick.map, "harbour_front");
        step_value(PlayItem::Maps, 99, &reg, &mut pick);
        let last = reg.maps_on("ocean_moon").last().unwrap().id.clone();
        assert_eq!(pick.map, last, "clamped at the ocean moon's last map");
        pick.pick_map(&reg, "showhome_v3");
        step_value(PlayItem::Modes, 1, &reg, &mut pick);
        assert_eq!(pick.mode, "ffa");
        step_value(PlayItem::Modes, 9, &reg, &mut pick);
        assert_eq!(pick.mode, "launchers", "clamped at the end");
        let before = pick.body.clone();
        step_value(PlayItem::Bodies, 1, &reg, &mut pick);
        assert_ne!(pick.body, before);
        assert_eq!(PlayItem::Bodies.step(-1), PlayItem::Bodies);
        assert_eq!(PlayItem::Modes.step(1), PlayItem::Launch);
    }

    #[test]
    fn the_star_map_keeps_bodies_inside() {
        let reg = MapRegistry::embedded();
        for b in &reg.bodies {
            let (c, d) = star_place(b.orbit, b.angle_deg, b.size);
            assert!(c.x - d * 0.5 >= 0.0 && c.x + d * 0.5 <= STAR_W, "{}", b.id);
            assert!(c.y - d * 0.5 >= 0.0 && c.y + d * 0.5 + 18.0 <= STAR_H, "{} (and its label)", b.id);
        }
    }
}
