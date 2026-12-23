//! The ship console (DIRECTION_LOG 23, `art/briefs/ship_hub/LAYOUT.md` section 3): the one menu UI, styled like the
//! cockpit's screens (a honey-wood frame, a slate bezel, one violet accent), with a navbar of PLAY, LOADOUT, FRIENDS,
//! HISTORY, SETTINGS and QUIT. With the hub on (`hub.ron` `enabled`, or `--hub`) it replaces the old flat main menu
//! (`crate::menu`): the ship (`hub`) is the menu then.
//!
//! - **On the ship's screens** (`surface.rs`): on the art's ship the console is drawn onto the in-world `SCREEN_*`
//!   rectangles, each tab on its station's screen, and the camera reads it; the mouse works through the screen. With
//!   the greybox it draws over the view in a wooden frame.
//! - **Two ways in** (`hub::route`): ESC anywhere in the ship opens it (at a station: that station's screen and tab;
//!   elsewhere the last tab on its screen, the pilot console first); F at a station opens it on that station's tab.
//!   A navbar pick moves the camera to that tab's screen. ESC again, or ESC CLOSE, closes it. In a match ESC keeps
//!   the in-match menu (`esc_menu`).
//! - **PLAY** (`play.rs`): the star map, the map cards and the mode picker from the map registry, CREATE LOBBY; HOST
//!   GAME's settings (`host.rs`) or JOIN (`join.rs`) in the side panel.
//! - **LOADOUT, SETTINGS**: the player card and the existing Loadout and Settings screens, opened over the console
//!   (they return to it). **FRIENDS, HISTORY**: COMMS' own panels inside the tab (`social::spawn_panel`). **QUIT**: a
//!   confirm.
//!
//! Text fields get the keyboard through Bevy's `InputFocus` (see `field.rs`); keyboard focus has zones: the navbar,
//! PLAY's columns, and the side panel's rows.

// The text fields and the copy are the old menu's (`crate::menu`), shared.
pub(crate) use crate::menu::copy;
use crate::menu::field;
mod host;
mod join;
pub(crate) mod play;
mod surface;

use crate::AppState;
use crate::config::{Cli, Data};
use crate::hub::data::HubData;
use crate::hub::greybox::ShipSockets;
use crate::hub::maps::MapRegistry;
use crate::hub::player::HubPlayer;
use crate::hub::route::{ConsoleState, ConsoleTab, EscAction, esc_action, esc_target, station_for_tab};
use crate::hub::screens::ShipScreens;
use crate::loadout::{ActiveLoadout, summary};
use crate::net::{HostSettings, Session};
use crate::screens::{CommsTab, EscPress, EscSystems, Screen, Screens, SettingsTab};
use crate::ui_kit::*;
use crate::user_config::{PlayerProfile, RecentServers};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, FontFeatureTag, LetterSpacing};
use field::{FieldEditor, FieldId, FieldSpec};
use play::{PlayItem, PlayPick};
use vetf_net::LoadoutChoice;

/// The console's own colours (style A: honey wood, slate, cream, one violet accent).
pub(crate) mod palette {
    use crate::ui_kit::{hex, hexa};
    use bevy::prelude::Color;

    pub const WOOD: Color = hex(0x8A5A32);
    pub const WOOD_EDGE: Color = hex(0x6B4426);
    pub const BEZEL: Color = hex(0x2E3338);
    pub const SCREEN: Color = hex(0x12181D);
    pub const CREAM: Color = hex(0xEDE5D3);
    pub const CREAM_HOVER: Color = hex(0xE0D5BF);
    pub const INK_DARK: Color = hex(0x2B3036);
    pub const INK_SOFT: Color = hex(0x5E6773);
    pub const VIOLET: Color = hex(0x7A4DE0);
    pub const PANEL: Color = hexa(0xFFFFFF, 0.035);
}

pub struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .add_message::<MenuAction>()
            .add_systems(OnEnter(AppState::MainMenu), enter_menu)
            // The menu's fields go with it: do not leave the keyboard focused on a despawned field.
            .add_systems(OnExit(AppState::MainMenu), |mut input: ResMut<InputFocus>| input.clear())
            .add_systems(
                Update,
                (
                    // Not at OnEnter: the first OnEnter runs before Startup, which loads the images, the active
                    // loadout and PLAY's pick.
                    spawn_console
                        .run_if(not(any_with_component::<MenuRoot>))
                        .run_if(resource_exists::<UiImages>)
                        .run_if(resource_exists::<ActiveLoadout>)
                        .run_if(resource_exists::<PlayPick>),
                    demo_ui,
                    follow_status,
                    follow_clicked_field,
                    clicks,
                    // The base under the screen stack: it only gets Esc while no screen is open.
                    keyboard.in_set(EscSystems::Base),
                    (nav_actions, join::actions, play::actions),
                    (host::keys, join::keys),
                    sync_input_focus,
                    (console_visuals, side_visuals, ring_visuals, hints, refresh_bound, name_visuals, net_line),
                    (play::refresh, comms_slots),
                )
                    .chain()
                    .run_if(in_state(AppState::MainMenu)),
            );
        field::plugin(app);
        host::plugin(app);
        join::plugin(app);
        play::plugin(app);
        surface::plugin(app);
        app.add_systems(Update, settle_station.before(keyboard).run_if(in_state(AppState::MainMenu)));
    }
}

/// On the screens the console always sits at a station (a session message or a screenshot opens it with none: its
/// tab's own, else the pilot console).
fn settle_station(screens: Res<ShipScreens>, hub: Res<HubData>, mut console: ResMut<ConsoleState>) {
    if screens.is_empty() || !console.open || console.station.is_some() {
        return;
    }
    console.station = hub.home_station(console.tab).or_else(|| hub.home_station(ConsoleTab::Play));
}

// ---------------------------------------------------------------------------------------------- state

/// PLAY's side panel: HOST GAME's settings or JOIN.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Sub {
    #[default]
    Host,
    Join,
}

/// JOIN's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum JoinTab {
    #[default]
    Code,
    Ip,
    Lan,
}

impl JoinTab {
    pub const ALL: [JoinTab; 3] = [JoinTab::Code, JoinTab::Ip, JoinTab::Lan];

    /// The tab's text field (none on ON YOUR NETWORK).
    pub fn field(self) -> Option<FieldId> {
        match self {
            JoinTab::Code => Some(FieldId::JoinCode),
            JoinTab::Ip => Some(FieldId::JoinIp),
            JoinTab::Lan => None,
        }
    }
}

/// HOST GAME's focus order (the password is disabled, so it is skipped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostItem {
    Name,
    Access,
    MaxPlayers,
    TickRate,
    Snapshots,
    Port,
}

/// JOIN's focus order: tabs, field, PASTE, JOIN LOBBY, then the recent rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JoinItem {
    Tabs,
    Input,
    Paste,
    Join,
    Row(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Focus {
    /// The navbar, on a tab.
    Nav(ConsoleTab),
    /// PLAY's star map, map cards, mode picker and CREATE LOBBY.
    Play(PlayItem),
    Host(HostItem),
    Join(JoinItem),
    EditName,
}

/// Where the console's keyboard is (kept across visits, so the side panel picked last stays up).
#[derive(Resource, Debug, Clone, PartialEq)]
pub(crate) struct MenuState {
    pub sub: Sub,
    pub tab: JoinTab,
    pub focus: Focus,
    /// Draw the focus ring: the last move was by keyboard.
    pub focus_visible: bool,
    pub selected_recent: Option<usize>,
    /// Where focus goes back to after editing the name.
    pub before_edit: Focus,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            sub: Sub::Host,
            tab: JoinTab::Code,
            focus: Focus::Nav(ConsoleTab::Play),
            focus_visible: false,
            selected_recent: None,
            before_edit: Focus::Nav(ConsoleTab::Play),
        }
    }
}

impl MenuState {
    /// The text field that has the keyboard, if focus is on one.
    pub fn focused_field(&self) -> Option<FieldId> {
        match self.focus {
            Focus::Host(HostItem::Name) => Some(FieldId::LobbyName),
            Focus::Host(HostItem::Port) => Some(FieldId::Port),
            Focus::Join(JoinItem::Input) => self.tab.field(),
            Focus::EditName => Some(FieldId::PlayerName),
            _ => None,
        }
    }

    /// Into the side panel on its first stop.
    fn enter_side(&mut self) {
        self.focus = match self.sub {
            Sub::Host => Focus::Host(HostItem::Name),
            Sub::Join if self.tab == JoinTab::Lan => Focus::Join(JoinItem::Tabs),
            Sub::Join => Focus::Join(JoinItem::Input),
        };
    }
}

/// Open on `tab` over the current view (no station framing): a session message to show, a screenshot run.
fn open_on(console: &mut ConsoleState, tab: ConsoleTab) {
    console.open = true;
    console.select(tab);
    console.station = None;
}

/// What a click or a key asks for.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum MenuAction {
    /// A navbar tab.
    Nav(ConsoleTab),
    /// PLAY's side panel: HOST or JOIN.
    Side(Sub),
    /// PLAY's picks (indices into the map registry's bodies, maps and modes).
    Body(usize),
    Map(usize),
    Mode(usize),
    CreateLobby,
    JoinLobby,
    Paste,
    Tab(JoinTab),
    PickRecent(usize),
    JoinRecent(usize),
    EditName,
    SaveName,
    CancelName,
    /// LOADOUT: the Loadout screen over the console.
    OpenLoadout,
    /// SETTINGS: the Settings screen on a tab.
    OpenSettings(SettingsTab),
    CloseConsole,
    Quit,
}

// ---------------------------------------------------------------------------------------------- markers

/// The console's root (hidden while it is closed).
#[derive(Component)]
pub(crate) struct MenuRoot;

/// A clickable element and what it does.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Click(pub MenuAction);

/// Clicking this element moves focus here.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FocusTarget(pub Focus);

/// This element draws the teal focus ring while `Focus` has keyboard focus.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FocusRing(pub Focus);

#[derive(Component, Debug, Clone, Copy)]
struct NavTab(ConsoleTab);

/// A tab's page in the console's body.
#[derive(Component, Debug, Clone, Copy)]
struct TabBody(ConsoleTab);

/// The dim over the ship behind the console.
#[derive(Component)]
struct ConsoleDim;

/// The wooden frame (narrower at the locker, where Rain stands on the mirror pad beside it).
#[derive(Component)]
struct ConsoleFrame;

/// A side panel (HOST GAME's settings or JOIN).
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Flyout(pub Sub);

/// The side panel's HOST / JOIN switch.
#[derive(Component, Debug, Clone, Copy)]
struct SideSwitch(Sub);

/// FRIENDS and HISTORY: the COMMS panel is built while the tab shows (one copy at a time).
#[derive(Component, Debug, Clone, Copy)]
struct CommsSlot(CommsTab, bool);

/// The callsign on the navbar.
#[derive(Component)]
struct NameBadge;

#[derive(Component)]
struct NameText;

#[derive(Component)]
struct NameEdit;

#[derive(Component)]
struct HintRow(Option<HintMode>);

/// The footer's hints, or ENTER SAVE · ESC CANCEL while editing the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HintMode {
    Nav,
    Name,
}

#[derive(Component)]
struct NetLine(u16);

/// Content drawn from the active loadout (in HOST GAME's mode); rebuilt when either changes.
#[derive(Component)]
struct LoadoutBound(Option<(LoadoutChoice, vetf_net::MatchMode)>, Bound);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bound {
    Gear,
    Lines,
    Shield,
}

/// The keyboard focus ring (teal, 2 px, 2 px out).
pub(crate) fn ring() -> Outline {
    Outline::new(px(2), px(2), Color::NONE)
}

/// What the spawn helpers share.
pub(crate) struct Ctx<'a> {
    pub fonts: &'a UiFonts,
    pub images: &'a UiImages,
    pub data: &'a Data,
}

// ---------------------------------------------------------------------------------------------- spawn

/// Back in the ship: the console starts closed (the boot view, or the pilot seat after a match), unless the session
/// has something to say (a hosting error, a lost connection): then it opens on PLAY, where the player fixes it.
fn enter_menu(mut state: ResMut<MenuState>, session: Res<Session>, mut console: ResMut<ConsoleState>) {
    state.focus = Focus::Nav(ConsoleTab::Play);
    state.focus_visible = false;
    state.selected_recent = None;
    if session.host_error || session.status.is_some() {
        state.sub = if session.host_error { Sub::Host } else { Sub::Join };
        if state.sub == Sub::Join && state.tab == JoinTab::Lan {
            state.tab = JoinTab::Code;
        }
        open_on(&mut console, ConsoleTab::Play);
    }
}

const NAV_LOOKS: Looks = Looks::new(
    Look::new(Color::NONE, Color::NONE, palette::INK_SOFT),
    Look::new(palette::CREAM_HOVER, Color::NONE, palette::INK_DARK),
    Look::new(Color::WHITE, Color::NONE, palette::VIOLET),
);

const SIDE_LOOKS: Looks = Looks::new(
    Look::new(W04, STROKE, TEXT_MID),
    Look::new(W08, STROKE_HI, TEXT_HI),
    Look::new(hexa(0x7A4DE0, 0.2), palette::VIOLET, TEXT_HI),
);

#[allow(clippy::too_many_arguments)]
fn spawn_console(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    images: Res<UiImages>,
    data: Res<Data>,
    session: Res<Session>,
    host: Res<HostSettings>,
    recent: Res<RecentServers>,
    state: Res<MenuState>,
    reg: Res<MapRegistry>,
    screens: Res<ShipScreens>,
    (mut textures, mut meshes, mut materials): (
        ResMut<Assets<Image>>,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
    ),
) {
    let ctx = Ctx { fonts: &fonts, images: &images, data: &data };
    let full =
        || Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    // On the art's ship the console renders into the in-world screens' texture; with the greybox, over the view.
    let on_screens = !screens.is_empty();
    let mut root = commands.spawn((
        MenuRoot,
        DespawnOnExit(AppState::MainMenu),
        Node { display: Display::None, ..full() },
        // Over the hub's overlays (the ESC hint, the F prompt), under the screens (Loadout 100+).
        GlobalZIndex(50),
    ));
    if on_screens {
        let surface = surface::spawn_surface(root.commands_mut(), &mut textures, &mut meshes, &mut materials);
        root.insert(UiTargetCamera(surface.camera));
        root.commands_mut().insert_resource(surface);
    }
    // The wooden frame and the bezel only over the view: on a screen the ship's own bezel frames it.
    let (frame_inset, frame_pad, frame_radius, wood, bezel_pad, bezel_radius) = if on_screens {
        (0.0, 0.0, 0.0, palette::SCREEN, 0.0, 0.0)
    } else {
        (40.0, 14.0, 30.0, palette::WOOD, 8.0, 18.0)
    };
    root.with_children(|r| {
        r.spawn((ConsoleDim, full(), BackgroundColor(black(if on_screens { 0.0 } else { 0.5 }))));
        r.spawn((
            ConsoleFrame,
            Node {
                padding: UiRect::all(px(frame_pad)),
                border: UiRect::all(px(if on_screens { 0.0 } else { 2.0 })),
                border_radius: BorderRadius::all(px(frame_radius)),
                ..abs(Some(frame_inset), Some(frame_inset), Some(frame_inset * 0.7), Some(frame_inset * 0.7))
            },
            BackgroundColor(wood),
            BorderColor::all(palette::WOOD_EDGE),
            BoxShadow(if on_screens {
                vec![]
            } else {
                vec![ShadowStyle {
                    color: black(0.55),
                    x_offset: px(0),
                    y_offset: px(18),
                    spread_radius: px(0),
                    blur_radius: px(50),
                }]
            }),
            // Clicks on the console stay on it.
            Interaction::None,
            bevy::ui::FocusPolicy::Block,
        ))
        .with_children(|f| {
            f.spawn((
                Node {
                    flex_grow: 1.0,
                    padding: UiRect::all(px(bezel_pad)),
                    border_radius: BorderRadius::all(px(bezel_radius)),
                    ..default()
                },
                BackgroundColor(palette::BEZEL),
            ))
            .with_children(|b| {
                b.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        border_radius: BorderRadius::all(px(if on_screens { 0.0 } else { 12.0 })),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(palette::SCREEN),
                ))
                .with_children(|s| {
                    navbar(s, &ctx, &session);
                    s.spawn(Node { flex_grow: 1.0, min_height: px(0), ..default() }).with_children(|body| {
                        let page = |tab: ConsoleTab| {
                            (
                                TabBody(tab),
                                Node {
                                    display: Display::None,
                                    column_gap: px(24),
                                    ..abs(Some(28.0), Some(28.0), Some(22.0), Some(18.0))
                                },
                            )
                        };
                        body.spawn(page(ConsoleTab::Play)).with_children(|p| {
                            play::spawn(p, &ctx, &reg);
                            side_panel(p, &ctx, &host, &session, &recent, &state);
                        });
                        body.spawn(page(ConsoleTab::Loadout)).with_children(|p| loadout_page(p, &ctx, &session));
                        body.spawn(page(ConsoleTab::Friends)).with_children(|p| comms_page(p, CommsTab::Friends));
                        body.spawn(page(ConsoleTab::History)).with_children(|p| comms_page(p, CommsTab::History));
                        body.spawn(page(ConsoleTab::Settings)).with_children(|p| settings_page(p, &ctx));
                        body.spawn(page(ConsoleTab::Quit)).with_children(|p| quit_page(p, &ctx));
                    });
                    footer(s, &ctx);
                });
            });
        });
    });
}

/// The navbar: the six tabs on a cream band, the callsign and ESC CLOSE.
fn navbar(s: &mut ChildSpawnerCommands, ctx: &Ctx, session: &Session) {
    let fonts = ctx.fonts;
    s.spawn((
        Node {
            height: px(66),
            flex_shrink: 0.0,
            padding: UiRect::horizontal(px(12)),
            column_gap: px(6),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(palette::CREAM),
    ))
    .with_children(|n| {
        for tab in ConsoleTab::ALL {
            let mut t = n.spawn((
                Button,
                NavTab(tab),
                Click(MenuAction::Nav(tab)),
                FocusTarget(Focus::Nav(tab)),
                FocusRing(Focus::Nav(tab)),
                ring(),
                Node {
                    height: px(50),
                    min_width: px(130),
                    padding: UiRect::horizontal(px(22)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                NAV_LOOKS,
                Active(false),
            ));
            t.with_children(|b| {
                b.spawn((fonts.role_color(TextRole::Tab, tab.label(), palette::INK_SOFT), Ink));
                b.spawn((
                    OnBar,
                    Visibility::Hidden,
                    Node { width: px(28), height: px(3), margin: UiRect::top(px(3)), ..default() },
                    BackgroundColor(palette::VIOLET),
                ));
            });
            if tab == ConsoleTab::Friends {
                // Who is online and waiting requests: `social` writes its badge into the tab's last text.
                t.insert(crate::social::FriendsNavRow).with_children(|b| {
                    b.spawn((fonts.role_color(TextRole::Micro, "", palette::INK_SOFT), Ink));
                });
            }
        }
        n.spawn(spacer());
        n.spawn((fonts.role_color(TextRole::Hint, session.local_name.clone(), palette::INK_DARK), NameBadge));
        n.spawn((
            Button,
            Click(MenuAction::CloseConsole),
            Node {
                height: px(40),
                margin: UiRect::left(px(14)),
                padding: UiRect::horizontal(px(12)),
                column_gap: px(8),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Looks::new(
                Look::new(Color::NONE, Color::NONE, palette::INK_SOFT),
                Look::new(palette::CREAM_HOVER, Color::NONE, palette::INK_DARK),
                Look::new(palette::CREAM_HOVER, Color::NONE, palette::INK_DARK),
            ),
            children![
                (
                    Node {
                        height: px(24),
                        padding: UiRect::horizontal(px(7)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(3)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(palette::INK_SOFT),
                    children![(fonts.role_color(TextRole::Keycap, "Esc", palette::INK_SOFT), Ink)],
                ),
                (fonts.role_color(TextRole::Hint, "Close", palette::INK_SOFT), Ink),
            ],
        ));
    });
}

/// PLAY's side panel: HOST / JOIN, then HOST GAME's settings or JOIN.
fn side_panel(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    host: &HostSettings,
    session: &Session,
    recent: &RecentServers,
    state: &MenuState,
) {
    let fonts = ctx.fonts;
    p.spawn((
        Node {
            width: px(600),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(20)),
            row_gap: px(16),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(palette::PANEL),
        BorderColor::all(STROKE),
    ))
    .with_children(|side| {
        side.spawn(Node { column_gap: px(8), ..default() }).with_children(|sw| {
            for (sub, label) in [(Sub::Host, "Host"), (Sub::Join, "Join")] {
                sw.spawn((
                    Button,
                    SideSwitch(sub),
                    Click(MenuAction::Side(sub)),
                    Node {
                        height: px(40),
                        flex_grow: 1.0,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(8)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(SIDE_LOOKS.idle.bg),
                    BorderColor::all(SIDE_LOOKS.idle.border),
                    SIDE_LOOKS,
                    Active(state.sub == sub),
                    children![(fonts.role(TextRole::Toggle, label), Ink)],
                ));
            }
        });
        host::spawn_panel(side, ctx, host, session);
        join::spawn_flyout(side, ctx, recent, state);
    });
}

/// LOADOUT: the player card (callsign, gear points, the loadout, the shield) and EDIT LOADOUT.
fn loadout_page(p: &mut ChildSpawnerCommands, ctx: &Ctx, session: &Session) {
    let fonts = ctx.fonts;
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(18), max_width: px(820), ..default() })
        .with_children(|col| {
            col.spawn(fonts.role(TextRole::FlyoutTitle, "The locker"));
            col.spawn(fonts.role(
                TextRole::Help,
                "What you take down in the pod: the gun and its parts, the shield tank and the ammo. Every mode shapes it its \
                 own way (team deathmatch and free-for-all: one shield tank and one ammo type within the points).",
            ));
            player_card(col, ctx, session);
            col.spawn((
                LoadoutBound(None, Bound::Shield),
                Node { column_gap: px(10), align_items: AlignItems::Center, ..default() },
            ));
            col.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                row.spawn((
                    button(fonts, "Edit loadout", BtnKind::Primary, BtnSize::L),
                    Click(MenuAction::OpenLoadout),
                ));
                row.spawn(keycap(fonts, "Enter", KeyStyle::Solid, 22.0));
            });
        });
}

fn player_card(r: &mut ChildSpawnerCommands, ctx: &Ctx, session: &Session) {
    let fonts = ctx.fonts;
    r.spawn(panel(Node {
        column_gap: px(16),
        align_items: AlignItems::Center,
        padding: UiRect { left: px(12), right: px(18), top: px(12), bottom: px(12) },
        max_width: px(760),
        ..default()
    }))
    .with_children(|c| {
        c.spawn((
            ImageNode::new(ctx.images.shape(Shape::KestrelHex)),
            Node { width: px(64), height: px(64), flex_shrink: 0.0, ..default() },
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            min_width: px(0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|col| {
            // Name, EDIT NAME and the gear budget share a baseline (Bevy has no text baselines in flex, so the
            // small texts sit on the name's baseline by margin).
            col.spawn(Node { align_items: AlignItems::FlexEnd, ..default() }).with_children(|line| {
                line.spawn((
                    Button,
                    Node::default(),
                    Click(MenuAction::EditName),
                    children![(NameText, fonts.role(TextRole::PlayerName, session.local_name.clone()))],
                ));
                let spec = FieldSpec {
                    id: FieldId::PlayerName,
                    role: TextRole::PlayerName,
                    em: None,
                    tnum: false,
                    placeholder: String::new(),
                    max_chars: PlayerProfile::MAX_NAME,
                    filter: Some(PlayerProfile::name_char_ok),
                    initial: session.local_name.clone(),
                    display: None,
                };
                let edit = field::spawn_field(
                    line,
                    fonts,
                    spec,
                    (
                        Node {
                            display: Display::None,
                            width: px(270),
                            height: px(29),
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(px(1)),
                            ..default()
                        },
                        BorderColor::all(STROKE_HI),
                        Interaction::None,
                        FocusTarget(Focus::EditName),
                    ),
                    |_| {},
                );
                line.commands().entity(edit).insert(NameEdit);
                line.spawn((
                    Button,
                    Node { margin: UiRect { left: px(7), bottom: px(2.6), ..default() }, ..default() },
                    Looks::ink(TEXT_LOW, TEXT_MID, TEXT_MID),
                    Click(MenuAction::EditName),
                    children![(fonts.micro("Edit name"), Ink)],
                ));
                line.spawn((
                    LoadoutBound(None, Bound::Gear),
                    Node {
                        margin: UiRect { left: px(14), bottom: px(2.2), ..default() },
                        column_gap: px(5),
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    },
                ));
            });
            col.spawn((LoadoutBound(None, Bound::Lines), Node { flex_direction: FlexDirection::Column, ..default() }));
        });
    });
}

/// FRIENDS and HISTORY: COMMS' panel fills the tab while it shows (`comms_slots`).
fn comms_page(p: &mut ChildSpawnerCommands, tab: CommsTab) {
    p.spawn((CommsSlot(tab, false), Node { width: percent(100), height: percent(100), ..default() }));
}

const SETTINGS_TABS: [(SettingsTab, &str, &str); 7] = [
    (SettingsTab::Gameplay, "Play", "Moving, rings and the port when you host"),
    (SettingsTab::MouseAim, "Mouse", "Speed, aiming and the view"),
    (SettingsTab::Crosshair, "Crosshair", "Its lines, colour and code"),
    (SettingsTab::Keybinds, "Keys", "Every key, two per action"),
    (SettingsTab::Video, "Picture", "The screen, quality and shadows"),
    (SettingsTab::Audio, "Sound", "How loud, and what you hear"),
    (SettingsTab::Hud, "HUD", "What the match shows, and where"),
];

/// SETTINGS: one card per Settings tab; each opens the Settings screen there (it comes back to the console).
fn settings_page(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let fonts = ctx.fonts;
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(18), width: percent(100), ..default() })
        .with_children(|col| {
            col.spawn(fonts.role(TextRole::FlyoutTitle, "Settings"));
            col.spawn(Node {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0), GridTrack::flex(1.0)],
                column_gap: px(14),
                row_gap: px(14),
                ..default()
            })
            .with_children(|g| {
                for (tab, title, sub) in SETTINGS_TABS {
                    g.spawn((
                        Button,
                        Click(MenuAction::OpenSettings(tab)),
                        Node {
                            height: px(120),
                            padding: UiRect::all(px(20)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            row_gap: px(6),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        },
                        BackgroundColor(W04),
                        BorderColor::all(STROKE),
                        Looks::new(
                            Look::new(W04, STROKE, TEXT),
                            Look::new(W08, STROKE_HI, TEXT_HI),
                            Look::new(W08, palette::VIOLET, TEXT_HI),
                        ),
                        children![(fonts.role(TextRole::ListName, title), Ink), fonts.role(TextRole::Help, sub)],
                    ));
                }
            });
        });
}

/// QUIT: leave the game, after a second click.
fn quit_page(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let fonts = ctx.fonts;
    p.spawn(Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(18),
        ..default()
    })
    .with_children(|col| {
        col.spawn(fonts.role(TextRole::ModalTitle, "Leave the ship?"));
        col.spawn(fonts.role(TextRole::Help, "The game closes. Your loadout, friends and history are saved."));
        col.spawn(Node { column_gap: px(14), margin: UiRect::top(px(10)), ..default() }).with_children(|row| {
            row.spawn((
                button(fonts, "Back to Play", BtnKind::Normal, BtnSize::L),
                Click(MenuAction::Nav(ConsoleTab::Play)),
            ));
            row.spawn((button(fonts, "Quit to desktop", BtnKind::Danger, BtnSize::L), Click(MenuAction::Quit)));
        });
    });
}

/// The footer: the key hints on the left, the version and the network on the right.
fn footer(s: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let fonts = ctx.fonts;
    s.spawn((
        Node {
            height: px(42),
            flex_shrink: 0.0,
            padding: UiRect::horizontal(px(24)),
            column_gap: px(22),
            align_items: AlignItems::Center,
            border: UiRect::top(px(1)),
            ..default()
        },
        BorderColor::all(STROKE),
    ))
    .with_children(|f| {
        f.spawn((HintRow(None), Node { column_gap: px(22), align_items: AlignItems::Center, ..default() }));
        f.spawn(spacer());
        f.spawn(fonts.micro(copy::version_line()));
        f.spawn((NetLine(0), fonts.micro(""))).with_children(|l| {
            l.spawn((
                TextSpan::new(""),
                fonts.role_font(TextRole::Micro),
                TextColor(TEXT_LOW),
                LetterSpacing::Px(TextRole::Micro.spacing_px()),
            ));
        });
    });
}

// ---------------------------------------------------------------------------------------------- input

/// `--demo-ui menu-join | menu-join-ip | menu-host`: the console on PLAY with that side panel and a field focused,
/// for screenshots.
fn demo_ui(
    cli: Res<Cli>,
    mut state: ResMut<MenuState>,
    mut console: ResMut<ConsoleState>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    roots: Query<(), With<MenuRoot>>,
    mut done: Local<bool>,
) {
    let Some(demo) = cli.demo_ui.as_deref() else { return };
    if *done || roots.is_empty() || cli.host.is_some() || cli.join.is_some() {
        return;
    }
    *done = true;
    let (sub, tab, focus) = match demo {
        "menu-join" => (Sub::Join, JoinTab::Code, Focus::Join(JoinItem::Input)),
        "menu-join-ip" => (Sub::Join, JoinTab::Ip, Focus::Join(JoinItem::Input)),
        "menu-host" => (Sub::Host, state.tab, Focus::Host(HostItem::Name)),
        _ => return,
    };
    state.sub = sub;
    state.tab = tab;
    state.focus = focus;
    open_on(&mut console, ConsoleTab::Play);
    if demo == "menu-join" {
        // A real-format SL1 internet invite (the field shows it short).
        let code = crate::iroh_transport::invite(iroh::SecretKey::from_bytes(&[0x3A; 32]).public());
        for (id, mut ed) in &mut editors {
            if id.0 == FieldId::JoinCode {
                field::set_value(&mut ed, &code);
            }
        }
    }
}

/// A new error opens the console on PLAY with the panel that shows it: HOST for a hosting failure (a busy port, also
/// from `--host`), JOIN for anything else.
fn follow_status(
    session: Res<Session>,
    mut state: ResMut<MenuState>,
    mut console: ResMut<ConsoleState>,
    mut last: Local<Option<String>>,
) {
    if session.status == *last {
        return;
    }
    last.clone_from(&session.status);
    if session.status.is_none() {
        return;
    }
    let sub = if session.host_error { Sub::Host } else { Sub::Join };
    if sub == Sub::Join && state.tab == JoinTab::Lan {
        state.tab = JoinTab::Code;
    }
    state.sub = sub;
    if !console.open || console.tab != ConsoleTab::Play {
        open_on(&mut console, ConsoleTab::Play);
    }
}

/// A click into a text field (Bevy focuses it) moves the menu's focus there.
fn follow_clicked_field(
    input: Res<InputFocus>,
    editors: Query<&FieldEditor>,
    mut state: ResMut<MenuState>,
    screens: Res<Screens>,
) {
    if !input.is_changed() || !screens.is_empty() {
        return;
    }
    let Some(id) = input.get().and_then(|e| editors.get(e).ok()) else { return };
    let focus = match id.0 {
        FieldId::JoinCode | FieldId::JoinIp => Focus::Join(JoinItem::Input),
        FieldId::LobbyName => Focus::Host(HostItem::Name),
        FieldId::Port => Focus::Host(HostItem::Port),
        FieldId::PlayerName => Focus::EditName,
    };
    if state.focus != focus {
        state.focus = focus;
        state.focus_visible = false;
    }
}

/// The text field the menu's focus is on gets the keyboard; no field has it while the console is closed or an
/// overlay is open.
fn sync_input_focus(
    state: Res<MenuState>,
    screens: Res<Screens>,
    console: Res<ConsoleState>,
    editors: Query<(Entity, &FieldEditor)>,
    mut input: ResMut<InputFocus>,
) {
    let want_id = if screens.is_empty() && console.open { state.focused_field() } else { None };
    let want = want_id.and_then(|id| editors.iter().find(|(_, f)| f.0 == id).map(|(e, _)| e));
    let current = input.get();
    match want {
        Some(e) if current != Some(e) => input.set(e, FocusCause::Navigated),
        None if current.is_some_and(|c| editors.contains(c)) => input.clear(),
        _ => {}
    }
}

/// Mouse clicks: run the element's action and move focus to it.
fn clicks(
    q: Query<
        (&Interaction, Option<&Click>, Option<&FocusTarget>, Has<Disabled>),
        (Changed<Interaction>, Or<(With<Click>, With<FocusTarget>)>),
    >,
    mut state: ResMut<MenuState>,
    mut actions: MessageWriter<MenuAction>,
    screens: Res<Screens>,
    time: Res<Time>,
    mut last_pick: Local<Option<(usize, f32)>>,
) {
    if !screens.is_empty() {
        return;
    }
    let now = time.elapsed_secs();
    for (interaction, click, target, disabled) in &q {
        if *interaction != Interaction::Pressed || disabled {
            continue;
        }
        if let Some(FocusTarget(f)) = target {
            state.focus = *f;
            state.focus_visible = false;
        }
        let Some(Click(action)) = click else { continue };
        // A second click on the same recent row joins it.
        let action = match *action {
            MenuAction::PickRecent(i) => {
                let double = last_pick.is_some_and(|(j, t)| j == i && now - t < 0.45);
                *last_pick = Some((i, now));
                if double { MenuAction::JoinRecent(i) } else { MenuAction::PickRecent(i) }
            }
            other => other,
        };
        actions.write(action);
    }
}

/// Keys: ESC opens and closes the console (the ship's way in); Q / E switch tabs; ↑↓ select, ←→ change, Enter
/// confirms, Tab goes into PLAY's side panel.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut esc_press: ResMut<EscPress>,
    mut state: ResMut<MenuState>,
    mut console: ResMut<ConsoleState>,
    mut actions: MessageWriter<MenuAction>,
    recent: Res<RecentServers>,
    screens: Res<Screens>,
    input: Res<InputFocus>,
    editors: Query<(), With<FieldEditor>>,
    (hub, player, reg, pick): (Res<HubData>, Option<Res<HubPlayer>>, Res<MapRegistry>, Option<ResMut<PlayPick>>),
    (ship_screens, sockets, data): (Res<ShipScreens>, Res<ShipSockets>, Res<Data>),
    mut live: Local<bool>,
) {
    // Not while an overlay is open, nor on the frame it closes (the Enter or click that closed it must not act on
    // the console too; Esc cannot, the screen stack used it).
    let open = screens.is_empty();
    let was_open = std::mem::replace(&mut *live, open);
    if !open || !was_open {
        return;
    }
    if esc_press.take() {
        match esc_action(&console) {
            // ESC anywhere in the ship: at a station, its screen and tab; elsewhere the last tab on its screen.
            EscAction::OpenConsole => {
                let near = crate::hub::esc_near(&hub, player.as_deref(), &sockets, data.interact.reach_m);
                let (tab, station) =
                    esc_target(near, console.last_tab, !ship_screens.is_empty(), |t| hub.home_station(t));
                console.open_at(tab, station);
            }
            // The name being edited first, then the console.
            EscAction::CloseConsole if state.focus == Focus::EditName => {
                actions.write(MenuAction::CancelName);
            }
            EscAction::CloseConsole => {
                actions.write(MenuAction::CloseConsole);
            }
        }
        return;
    }
    if !console.open {
        return;
    }
    // A text field outside the console's own (the friend code) has the keyboard: typing, not navigating.
    if input.get().is_some_and(|e| !editors.contains(e)) {
        return;
    }
    let typing = state.focused_field().is_some();
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let tab_key = keys.just_pressed(KeyCode::Tab);
    let down = keys.just_pressed(KeyCode::ArrowDown);
    let up = keys.just_pressed(KeyCode::ArrowUp);
    let left = keys.just_pressed(KeyCode::ArrowLeft);
    let right = keys.just_pressed(KeyCode::ArrowRight);
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    if !typing && (keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::KeyE)) {
        let tab = console.tab.step(if keys.just_pressed(KeyCode::KeyE) { 1 } else { -1 });
        actions.write(MenuAction::Nav(tab));
        state.focus_visible = true;
        return;
    }
    if !(tab_key || down || up || left || right || enter) {
        return;
    }
    match state.focus {
        Focus::EditName => {
            if enter {
                actions.write(MenuAction::SaveName);
            }
            return;
        }
        Focus::Nav(_) => {
            if left || right {
                actions.write(MenuAction::Nav(console.tab.step(if right { 1 } else { -1 })));
            } else if down || enter || tab_key {
                match console.tab {
                    ConsoleTab::Play => state.focus = Focus::Play(PlayItem::Bodies),
                    ConsoleTab::Loadout if enter => {
                        actions.write(MenuAction::OpenLoadout);
                    }
                    ConsoleTab::Settings if enter => {
                        actions.write(MenuAction::OpenSettings(SettingsTab::Gameplay));
                    }
                    _ => {}
                }
            }
        }
        Focus::Play(item) => {
            if tab_key && !shift {
                state.enter_side();
            } else if up && item == PlayItem::Bodies {
                state.focus = Focus::Nav(console.tab);
            } else if up || down {
                state.focus = Focus::Play(item.step(if down { 1 } else { -1 }));
            } else if left || right {
                if let Some(mut pick) = pick {
                    play::step_value(item, if right { 1 } else { -1 }, &reg, &mut pick);
                }
            } else if enter {
                if item == PlayItem::Launch {
                    actions.write(MenuAction::CreateLobby);
                } else {
                    state.focus = Focus::Play(item.step(1));
                }
            }
        }
        Focus::Host(item) => {
            if tab_key || up || down {
                let back = up || (tab_key && shift);
                state.focus = Focus::Host(host::step(item, if back { -1 } else { 1 }));
            } else if enter {
                actions.write(MenuAction::CreateLobby);
            }
        }
        Focus::Join(item) => {
            let rows = join::visible_rows(&recent);
            if tab_key || up || down {
                let back = up || (tab_key && shift);
                state.focus = Focus::Join(join::step(item, if back { -1 } else { 1 }, state.tab, rows));
            } else if enter {
                match item {
                    JoinItem::Tabs if state.tab != JoinTab::Lan => state.focus = Focus::Join(JoinItem::Input),
                    JoinItem::Tabs => {}
                    JoinItem::Input | JoinItem::Join => {
                        actions.write(MenuAction::JoinLobby);
                    }
                    JoinItem::Paste => {
                        actions.write(MenuAction::Paste);
                    }
                    JoinItem::Row(i) => {
                        actions.write(MenuAction::JoinRecent(i));
                    }
                }
            }
        }
    }
    if tab_key || up || down || left || right {
        state.focus_visible = true;
    }
}

/// The navbar, the side switch, LOADOUT, SETTINGS, QUIT, ESC CLOSE and the name.
#[allow(clippy::too_many_arguments)]
fn nav_actions(
    mut actions: MessageReader<MenuAction>,
    mut state: ResMut<MenuState>,
    mut console: ResMut<ConsoleState>,
    mut screens: ResMut<Screens>,
    mut exit: MessageWriter<AppExit>,
    mut session: ResMut<Session>,
    mut profile: ResMut<PlayerProfile>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    (hub, ship_screens): (Res<HubData>, Res<ShipScreens>),
) {
    for action in actions.read() {
        match *action {
            MenuAction::Nav(tab) => {
                // On the screens a tab lives on its station's screen: the camera goes there.
                let on_screens = !ship_screens.is_empty();
                console.station = station_for_tab(console.station, tab, on_screens, |t| hub.home_station(t));
                console.select(tab);
                state.focus = Focus::Nav(tab);
            }
            MenuAction::Side(sub) => {
                state.sub = sub;
                if sub == Sub::Join && state.tab == JoinTab::Lan {
                    state.focus = Focus::Join(JoinItem::Tabs);
                }
            }
            MenuAction::OpenLoadout => screens.push(Screen::Loadout),
            MenuAction::OpenSettings(tab) => screens.push(Screen::Settings(tab)),
            MenuAction::CloseConsole => {
                console.close();
                if state.focus == Focus::EditName {
                    state.focus = state.before_edit;
                }
            }
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
            MenuAction::EditName if state.focus != Focus::EditName => {
                state.before_edit = state.focus;
                state.focus = Focus::EditName;
                for (id, mut ed) in &mut editors {
                    if id.0 == FieldId::PlayerName {
                        field::set_value(&mut ed, &session.local_name);
                    }
                }
            }
            MenuAction::SaveName => {
                let typed =
                    editors.iter().find(|(id, _)| id.0 == FieldId::PlayerName).map(|(_, e)| e.value().to_string());
                if let Some(name) = typed.as_deref().and_then(PlayerProfile::clean_name) {
                    // Hello carries the name, so it must be set before connecting.
                    session.local_name.clone_from(&name);
                    profile.name = name;
                    if let Err(e) = crate::user_config::save(PlayerProfile::FILE, &*profile) {
                        warn!("cannot save the player name: {e}");
                    }
                }
                state.focus = state.before_edit;
            }
            MenuAction::CancelName => state.focus = state.before_edit,
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------- visuals

/// The console shows while it is open: the frame (narrower at the locker), the dim behind it (light at a station,
/// where the camera frames the screen), the tab's page and the lit navbar tab. Opening it puts the keyboard on the
/// navbar.
#[allow(clippy::type_complexity)]
fn console_visuals(
    console: Res<ConsoleState>,
    hub: Res<HubData>,
    screens: Res<ShipScreens>,
    mut state: ResMut<MenuState>,
    added: Query<(), Added<MenuRoot>>,
    mut roots: Query<&mut Node, With<MenuRoot>>,
    mut frames: Query<&mut Node, (With<ConsoleFrame>, Without<MenuRoot>, Without<TabBody>)>,
    mut dims: Query<&mut BackgroundColor, With<ConsoleDim>>,
    mut pages: Query<(&TabBody, &mut Node), (Without<MenuRoot>, Without<ConsoleFrame>)>,
    mut tabs: Query<(&NavTab, &mut Active)>,
    mut was_open: Local<bool>,
) {
    if !console.is_changed() && added.is_empty() {
        return;
    }
    if console.open && !*was_open {
        state.focus = Focus::Nav(console.tab);
        state.focus_visible = false;
    }
    *was_open = console.open;
    for mut n in &mut roots {
        let want = if console.open { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    // Over the view only (the greybox): the frame takes the right side at the locker, and the view behind is dimmed.
    if !screens.is_empty() {
        for (p, mut n) in &mut pages {
            let want = if p.0 == console.tab { Display::Flex } else { Display::None };
            if n.display != want {
                n.display = want;
            }
        }
        for (t, mut on) in &mut tabs {
            let want = t.0 == console.tab;
            if on.0 != want {
                on.0 = want;
            }
        }
        return;
    }
    let station = console.station.and_then(|s| hub.stations.get(s));
    let side = station.is_some_and(|s| s.third_person);
    for mut n in &mut frames {
        n.left = if side { percent((1.0 - hub.console.locker_panel_width) * 100.0) } else { px(40) };
    }
    let dim = if side {
        0.0
    } else if station.is_some() {
        0.15
    } else {
        hub.console.dim_alpha
    };
    for mut bg in &mut dims {
        bg.0 = black(dim);
    }
    for (p, mut n) in &mut pages {
        let want = if p.0 == console.tab { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    for (t, mut on) in &mut tabs {
        let want = t.0 == console.tab;
        if on.0 != want {
            on.0 = want;
        }
    }
}

/// PLAY's side panel shows HOST or JOIN.
fn side_visuals(
    state: Res<MenuState>,
    mut panels: Query<(&Flyout, &mut Node)>,
    mut switches: Query<(&SideSwitch, &mut Active)>,
    added: Query<(), Added<Flyout>>,
) {
    if !state.is_changed() && added.is_empty() {
        return;
    }
    for (f, mut node) in &mut panels {
        let want = if f.0 == state.sub { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (s, mut on) in &mut switches {
        let want = s.0 == state.sub;
        if on.0 != want {
            on.0 = want;
        }
    }
}

fn ring_visuals(state: Res<MenuState>, mut rings: Query<(&FocusRing, &mut Outline)>) {
    if !state.is_changed() {
        return;
    }
    for (r, mut o) in &mut rings {
        let want = if state.focus_visible && state.focus == r.0 { TEAL } else { Color::NONE };
        if o.color != want {
            o.color = want;
        }
    }
}

/// The footer's hints: Q E TABS · ↑↓ SELECT · ENTER CONFIRM · ESC CLOSE (ENTER SAVE · ESC CANCEL while editing the
/// name).
fn hints(
    state: Res<MenuState>,
    mut rows: Query<(Entity, &mut HintRow)>,
    fonts: Res<UiFonts>,
    images: Res<UiImages>,
    mut commands: Commands,
) {
    let mode = if state.focus == Focus::EditName { HintMode::Name } else { HintMode::Nav };
    for (e, mut row) in &mut rows {
        if row.0 == Some(mode) {
            continue;
        }
        row.0 = Some(mode);
        let items: Vec<(&[&str], &str)> = match mode {
            HintMode::Nav => {
                vec![(&["Q", "E"], "Tabs"), (&["↑↓"], "Select"), (&["Enter"], "Confirm"), (&["Esc"], "Close")]
            }
            HintMode::Name => vec![(&["Enter"], "Save"), (&["Esc"], "Cancel")],
        };
        commands.entity(e).despawn_children().with_children(|h| {
            for (keys, label) in items {
                h.spawn(Node { column_gap: px(7), align_items: AlignItems::Center, ..default() }).with_children(|i| {
                    for key in keys {
                        if *key == "↑↓" {
                            // Barlow has no arrows: an icon in a 28-wide ghost cap.
                            i.spawn((
                                Node {
                                    width: px(28),
                                    height: px(22),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(2)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BorderColor::all(STROKE_HI),
                                children![(
                                    ImageNode::new(images.shape(Shape::KeyUpDown)).with_color(TEXT_HI),
                                    Node { width: px(12), height: px(16), ..default() },
                                )],
                            ));
                        } else {
                            i.spawn(keycap(&fonts, key, KeyStyle::Ghost, 22.0));
                        }
                    }
                    i.spawn(fonts.role(TextRole::Hint, label));
                });
            }
        });
    }
}

/// Rebuild what shows the active loadout when it changes, as the mode HOST GAME is set to takes it (team
/// deathmatch and free-for-all: one shield, one ammo type).
fn refresh_bound(
    active: Res<ActiveLoadout>,
    host: Res<HostSettings>,
    mut bound: Query<(Entity, &mut LoadoutBound)>,
    fonts: Res<UiFonts>,
    images: Res<UiImages>,
    data: Res<Data>,
    mut commands: Commands,
) {
    for (e, mut b) in &mut bound {
        let shown = (active.0.clone(), host.mode);
        if b.0.as_ref() == Some(&shown) {
            continue;
        }
        b.0 = Some(shown);
        let s = summary(&active.0, &data, host.mode);
        let mut ec = commands.entity(e);
        ec.despawn_children();
        match b.1 {
            Bound::Gear => {
                let (numbers, over) = copy::gear_text(s.gear_cost, s.gear_budget);
                let mut font = fonts.font(Face::Display, 700, 13.0);
                font.font_features = [FontFeatureTag::TABULAR_FIGURES].into();
                let color = if over { BAD } else { TEXT_HI };
                ec.with_children(|g| {
                    g.spawn((
                        fonts.role_color(TextRole::Micro, "Gear", TEXT_MID),
                        Node { margin: UiRect::bottom(px(0.4)), ..default() },
                    ));
                    g.spawn((Text::new(numbers), font, TextColor(color)));
                    if over {
                        g.spawn((
                            fonts.role_color(TextRole::Micro, "· Over budget", BAD),
                            Node { margin: UiRect::bottom(px(0.4)), ..default() },
                        ));
                    }
                });
            }
            Bound::Lines => {
                let line = copy::loadout_line(&active.0, &s, &data);
                let slots = copy::mag_slots(&s);
                let one_ammo = s.one_ammo().filter(|_| s.one_kit);
                ec.with_children(|l| {
                    l.spawn((
                        fonts.role(TextRole::CardLine, line),
                        TextLayout::no_wrap(),
                        Node { margin: UiRect::top(px(2)), ..default() },
                    ));
                    // One ammo type (team deathmatch, free-for-all): AMMO AP II x 4.
                    if let Some((label, kind, n)) = one_ammo {
                        l.spawn(Node {
                            margin: UiRect::top(px(2)),
                            height: px(15),
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|m| {
                            m.spawn(fonts.micro("Ammo"));
                            m.spawn(fonts.text(label, Face::Display, 700, 12.0, ammo_color(kind), 0.5 / 12.0));
                            m.spawn(fonts.text(copy::mags_count(n), Face::Display, 600, 12.0, TEXT_LOW, 0.0));
                        });
                        return;
                    }
                    // MAGS: the six slots in order, so the player sees where the good magazines sit.
                    l.spawn(Node {
                        margin: UiRect::top(px(2)),
                        height: px(15),
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        ..default()
                    })
                    .with_children(|m| {
                        m.spawn((fonts.micro("Mags"), Node { margin: UiRect::right(px(-2)), ..default() }));
                        for (i, slot) in slots.iter().enumerate() {
                            m.spawn(Node { column_gap: px(3), align_items: AlignItems::Center, ..default() })
                                .with_children(|e| {
                                    e.spawn(fonts.text((i + 1).to_string(), Face::Display, 600, 12.0, TEXT_LOW, 0.0));
                                    match slot {
                                        Some((label, kind)) => {
                                            e.spawn(fonts.text(
                                                label.clone(),
                                                Face::Display,
                                                700,
                                                12.0,
                                                ammo_color(*kind),
                                                0.5 / 12.0,
                                            ));
                                        }
                                        None => {
                                            e.spawn(fonts.text("—", Face::Display, 700, 12.0, TEXT_LOW, 0.0));
                                        }
                                    }
                                });
                        }
                    });
                });
            }
            Bound::Shield => {
                let micro = copy::agent_micro(&s);
                ec.with_children(|h| {
                    if let Some((label, tier)) = copy::agent_tank(&s) {
                        h.spawn(Node { column_gap: px(4), align_items: AlignItems::Center, ..default() })
                            .with_children(|c| {
                                // One pip per grade, in the tank's colour.
                                c.spawn(tank_chip(&images, s.tank));
                                c.spawn(fonts.role_color(TextRole::TierText, label, tier_color(tier)));
                            });
                    }
                    h.spawn(fonts.role_color(TextRole::Micro, micro, TEXT_MID));
                });
            }
        }
    }
}

/// The name on the player card and the navbar, and its editor while editing.
#[allow(clippy::type_complexity)]
fn name_visuals(
    state: Res<MenuState>,
    session: Res<Session>,
    mut names: Query<(&mut Text, &ChildOf), With<NameText>>,
    mut badges: Query<&mut Text, (With<NameBadge>, Without<NameText>)>,
    mut nodes: Query<&mut Node>,
    edits: Query<Entity, With<NameEdit>>,
) {
    if !state.is_changed() && !session.is_changed() {
        return;
    }
    let editing = state.focus == Focus::EditName;
    for (mut t, parent) in &mut names {
        if t.0 != session.local_name {
            t.0.clone_from(&session.local_name);
        }
        if let Ok(mut n) = nodes.get_mut(parent.parent()) {
            n.display = if editing { Display::None } else { Display::Flex };
        }
    }
    let badge = TextRole::Hint.case(session.local_name.clone());
    for mut t in &mut badges {
        if t.0 != badge {
            t.0.clone_from(&badge);
        }
    }
    for e in &edits {
        if let Ok(mut n) = nodes.get_mut(e) {
            n.display = if editing { Display::Flex } else { Display::None };
        }
    }
}

/// The footer's network line: the port to host on and this machine's LAN address.
fn net_line(
    host: Res<HostSettings>,
    mut lines: Query<(&mut NetLine, &mut Text, &Children)>,
    mut spans: Query<(&mut TextSpan, &mut TextColor)>,
) {
    for (mut line, mut text, kids) in &mut lines {
        if line.0 == host.port {
            continue;
        }
        line.0 = host.port;
        let (head, tail, warn) = copy::network_line(host.port, crate::net::local_ipv4());
        text.0 = head.to_uppercase();
        for k in kids.iter() {
            if let Ok((mut span, mut color)) = spans.get_mut(k) {
                span.0 = tail.to_uppercase();
                color.0 = if warn { WARN } else { TEXT_LOW };
            }
        }
    }
}

/// FRIENDS and HISTORY build COMMS' panel while their tab shows, and drop it when it hides (so the F7 COMMS screen
/// never has a twin). Opening FRIENDS asks the friends where they are, like COMMS does.
#[allow(clippy::too_many_arguments)]
fn comms_slots(
    console: Res<ConsoleState>,
    mut slots: Query<(Entity, &mut CommsSlot)>,
    fonts: Res<UiFonts>,
    identity: Res<crate::social::identity::Identity>,
    profile: Res<PlayerProfile>,
    book: Res<crate::social::book::FriendsBook>,
    mut cmds: MessageWriter<crate::social::SocialCmd>,
    mut commands: Commands,
) {
    for (e, mut slot) in &mut slots {
        let tab = match slot.0 {
            CommsTab::Friends => ConsoleTab::Friends,
            CommsTab::History => ConsoleTab::History,
            CommsTab::Profile => continue,
        };
        let shown = console.open && console.tab == tab;
        if shown == slot.1 {
            continue;
        }
        slot.1 = shown;
        let which = slot.0;
        let mut ec = commands.entity(e);
        ec.despawn_children();
        if shown {
            ec.with_children(|p| crate::social::spawn_panel(p, which, &fonts, &identity, &profile, &book));
            if which == CommsTab::Friends {
                cmds.write(crate::social::SocialCmd::PanelOpened);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An Esc press for the test app.
    #[derive(Resource, Default)]
    struct TestEsc(bool);

    #[test]
    fn focus_names_the_field_with_the_keyboard() {
        let mut s = MenuState::default();
        assert_eq!(s.focused_field(), None);
        s.sub = Sub::Join;
        s.enter_side();
        assert_eq!(s.focused_field(), Some(FieldId::JoinCode));
        s.tab = JoinTab::Ip;
        assert_eq!(s.focused_field(), Some(FieldId::JoinIp));
        s.tab = JoinTab::Lan;
        s.enter_side();
        assert_eq!(s.focus, Focus::Join(JoinItem::Tabs), "nothing to type on ON YOUR NETWORK");
        s.sub = Sub::Host;
        s.enter_side();
        assert_eq!(s.focused_field(), Some(FieldId::LobbyName));
    }

    /// A small app with the console's keyboard and actions: ESC opens the console on PLAY (the first time) framed on
    /// the flight console from the pilot seat, Q / E and the navbar pick tabs, ESC closes it and opens it again on
    /// the last tab over Rain's own view; a screen opened from it (Settings) takes ESC first and returns to it.
    #[test]
    fn esc_opens_the_console_and_tabs_route() {
        let hub = HubData::embedded();
        let pilot = hub.station("pilot_seat").unwrap();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<AppState>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<InputFocus>()
            .add_plugins(crate::screens::ScreensPlugin)
            .add_message::<MenuAction>()
            .add_message::<AppExit>()
            .init_resource::<MenuState>()
            .init_resource::<ConsoleState>()
            .init_resource::<RecentServers>()
            .init_resource::<Session>()
            .insert_resource(PlayerProfile::default())
            .insert_resource(MapRegistry::embedded())
            .insert_resource(HubPlayer::seated(pilot))
            .insert_resource(ShipScreens::default())
            .insert_resource(crate::hub::greybox::Greybox::embedded().sockets())
            .insert_resource(Data(std::sync::Arc::new(vetf_sim::GameData::embedded())))
            .insert_resource(hub)
            .init_resource::<TestEsc>()
            // Esc goes through the screen stack's routing (`EscPress`), as the key does.
            .add_systems(
                Update,
                (|mut t: ResMut<TestEsc>, mut esc: ResMut<EscPress>| {
                    if std::mem::take(&mut t.0) {
                        esc.press();
                    }
                })
                .in_set(EscSystems::Top)
                .before(crate::screens::back_on_esc),
            )
            .add_systems(Update, (keyboard.in_set(EscSystems::Base), nav_actions).chain());
        app.update();
        let esc = |app: &mut App| {
            app.world_mut().resource_mut::<TestEsc>().0 = true;
            app.update();
            app.update();
        };
        let press = |app: &mut App, key: KeyCode| {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
            keys.clear();
            app.update();
        };
        let console = |app: &App| app.world().resource::<ConsoleState>().clone();
        esc(&mut app);
        let c = console(&app);
        assert!(c.open);
        assert_eq!((c.tab, c.station), (ConsoleTab::Play, Some(pilot)), "PLAY, framed on the flight console");
        press(&mut app, KeyCode::KeyE);
        assert_eq!(console(&app).tab, ConsoleTab::Loadout, "E: the next tab");
        app.world_mut().write_message(MenuAction::Nav(ConsoleTab::History));
        app.update();
        assert_eq!(console(&app).tab, ConsoleTab::History);
        esc(&mut app);
        assert!(!console(&app).open, "ESC again closes it");
        app.world_mut().resource_mut::<HubPlayer>().view = crate::hub::player::HubView::Walking;
        esc(&mut app);
        let c = console(&app);
        assert_eq!((c.open, c.tab, c.station), (true, ConsoleTab::History, None), "the last tab, over her own view");
        // A screen over the console (Settings) takes ESC first and returns to it.
        app.world_mut().write_message(MenuAction::OpenSettings(SettingsTab::Video));
        app.update();
        assert_eq!(app.world().resource::<Screens>().top(), Some(Screen::Settings(SettingsTab::Video)));
        esc(&mut app);
        assert!(app.world().resource::<Screens>().is_empty());
        assert!(console(&app).open, "back to the console, still open");
    }
}
