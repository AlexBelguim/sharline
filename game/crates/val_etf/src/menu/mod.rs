//! The main menu: the front page (`front.rs`, DIRECTION_LOG 84) with Extraction and Casual side by side, and over it
//! JOIN (`join.rs`, a modal) and the match options (`host.rs`, HOST GAME's full page).
//!
//! With the 3D hub off (DIRECTION_LOG 27, `hub.ron` `enabled`) this is the menu, with everything newer that is not the
//! ship's: the maps and modes from the map registry (`host.rs`), and a plain loading screen in place of the drop pod
//! (`loading.rs`).
//!
//! Focus has two zones, the page and what is open over it. On the page, Up / Down walk its rows (the top bar, the
//! modes, the start button, JOIN, the options, QUIT); Left / Right move along the top bar and the modes, and pick the
//! half everywhere else. Tab / Up / Down move inside JOIN and the options; Esc closes them. Text fields get the
//! keyboard through Bevy's `InputFocus` (see `field.rs`).

mod coming;
pub(crate) mod copy;
pub(crate) mod field;
mod front;
mod host;
mod join;
mod loading;
mod quests;
pub(crate) mod sheet;

use crate::AppState;
use crate::config::{Cli, Data};
use crate::hub::console::play::{PendingVariant, apply_pending_variant};
use crate::hub::maps::MapRegistry;
use crate::loadout::ActiveLoadout;
use crate::net::{HostSettings, NetRequest, Session};
use crate::screens::{CommsTab, EscPress, EscSystems, Screen, Screens, SettingsTab};
use crate::ui_kit::*;
use crate::user_config::{PlayerProfile, RecentServers};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use field::{FieldEditor, FieldId};
use front::{FrontArt, Half};
use vetf_net::MatchMode;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // HOST GAME's maps and modes (`data/maps.ron` and `maps_*.ron`; also MAX PLAYERS' per-map cap when hosting).
        if !app.world().contains_resource::<MapRegistry>() {
            app.insert_resource(MapRegistry::load_shown());
        }
        app.init_resource::<MenuState>()
            .init_resource::<PendingVariant>()
            .add_message::<MenuAction>()
            // SKYSHOT and LAUNCHERS: the lobby opens on its variant.
            .add_systems(OnEnter(AppState::MainMenu), |mut p: ResMut<PendingVariant>| p.0 = None)
            .add_systems(Update, apply_pending_variant.run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(AppState::MainMenu), enter_menu)
            // The menu's fields go with it: do not leave the keyboard focused on a despawned field.
            .add_systems(OnExit(AppState::MainMenu), |mut input: ResMut<InputFocus>| input.clear())
            .add_systems(
                Update,
                (
                    // Not at OnEnter: the first OnEnter runs before Startup, which loads the images and
                    // the active loadout.
                    spawn_menu
                        .run_if(not(any_with_component::<MenuRoot>))
                        .run_if(resource_exists::<UiImages>)
                        .run_if(resource_exists::<ActiveLoadout>)
                        .run_if(resource_exists::<FrontArt>)
                        .run_if(resource_exists::<host::HostMode>),
                    demo_ui,
                    follow_status,
                    follow_clicked_field,
                    clicks,
                    // The base under the screen stack: it only gets Esc while no screen is open.
                    keyboard.in_set(EscSystems::Base),
                    front::follow_options,
                    quests::actions,
                    front::start.before(host::actions),
                    (nav_actions, host::actions, join::actions),
                    (host::keys, join::keys),
                    sync_input_focus,
                    (
                        overlay_visuals,
                        ring_visuals,
                        hints,
                        name_visuals,
                        front::visuals,
                        front::slide,
                        front::start_hover,
                        front::friends_line,
                        quests::refresh,
                    ),
                )
                    .chain()
                    .run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                front::underline
                    .after(LookSystems)
                    .before(bevy::ui::UiSystems::Prepare)
                    .run_if(in_state(AppState::MainMenu)),
            );
        field::plugin(app);
        front::plugin(app);
        quests::plugin(app);
        host::plugin(app);
        join::plugin(app);
        loading::plugin(app);
    }
}

// ---------------------------------------------------------------------------------------------- state

/// The two PLAY flyouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Sub {
    Host,
    #[default]
    Join,
}

/// JOIN GAME's tabs.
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

/// Extraction's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[default]
    Raid,
    Quests,
}

/// What the front page can focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavItem {
    // The top bar.
    GunRange,
    /// The Loadout screen (DIRECTION_LOG 29).
    Loadout,
    /// COMMS on FRIENDS (`social`).
    Friends,
    /// COMMS on HISTORY.
    History,
    Settings,
    /// Extraction's tabs.
    Tabs,
    /// The Quests page's list.
    Quest,
    /// The Quests page's TRACK.
    Track,
    /// Casual's modes.
    Mode,
    /// The start button.
    Play,
    Join,
    /// The match options: HOST GAME's page.
    Host,
    Quit,
}

/// The top bar, left to right.
const BAR: [NavItem; 5] = [NavItem::GunRange, NavItem::Loadout, NavItem::Friends, NavItem::History, NavItem::Settings];

impl NavItem {
    /// The page's rows, top to bottom (the top bar is one row, entered on INVENTORY).
    fn rows(half: Half, page: Page) -> &'static [NavItem] {
        use NavItem as N;
        match (half, page) {
            (Half::Casual, _) => &[N::Loadout, N::Mode, N::Play, N::Join, N::Host, N::Quit],
            (_, Page::Raid) => &[N::Loadout, N::Tabs, N::Play, N::Join, N::Host, N::Quit],
            (_, Page::Quests) => &[N::Loadout, N::Tabs, N::Quest, N::Play, N::Track, N::Quit],
        }
    }

    /// The row below (or above), wrapping.
    fn row_step(self, delta: i32, half: Half, page: Page) -> NavItem {
        let rows = Self::rows(half, page);
        let row = if BAR.contains(&self) { NavItem::Loadout } else { self };
        let i = rows.iter().position(|n| *n == row).unwrap_or(0) as i32;
        rows[(i + delta).rem_euclid(rows.len() as i32) as usize]
    }

    /// Along the top bar, stopping at its ends. None: not on the bar.
    fn bar_step(self, delta: i32, gun_range: bool) -> Option<NavItem> {
        let bar = if gun_range { &BAR[..] } else { &BAR[1..] };
        let i = bar.iter().position(|n| *n == self)? as i32;
        Some(bar[(i + delta).clamp(0, bar.len() as i32 - 1) as usize])
    }

    fn sub(sub: Sub) -> NavItem {
        match sub {
            Sub::Host => NavItem::Host,
            Sub::Join => NavItem::Join,
        }
    }
}

/// HOST GAME's focus order (the password is disabled, so it is skipped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostItem {
    Name,
    Map,
    Mode,
    Access,
    MaxPlayers,
    TickRate,
    Snapshots,
    Port,
    Create,
}

/// JOIN GAME's focus order: tabs, field, PASTE, JOIN LOBBY, then the recent rows.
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
    Nav(NavItem),
    Host(HostItem),
    Join(JoinItem),
    EditName,
}

/// Where the main menu is (kept across visits, so the flyout and tab picked last stay open).
#[derive(Resource, Debug, Clone, PartialEq)]
pub(crate) struct MenuState {
    pub sub: Sub,
    pub tab: JoinTab,
    pub focus: Focus,
    /// Draw the focus ring: the last move was by keyboard.
    pub focus_visible: bool,
    pub selected_recent: Option<usize>,
    /// The HOST GAME / JOIN GAME modal (`sub`) is open.
    pub open: bool,
    /// Where focus goes back to after editing the name.
    pub before_edit: Focus,
    /// The picked half of the page, and Casual's mode.
    pub half: Half,
    pub casual: MatchMode,
    /// Extraction's page, and the quest picked on it.
    pub page: Page,
    pub quest: usize,
    /// The GUN RANGE entry is there (its map has a card: `showcase.ron`).
    pub gun_range: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            sub: Sub::Join,
            tab: JoinTab::Code,
            focus: Focus::Nav(NavItem::Play),
            focus_visible: false,
            selected_recent: None,
            open: false,
            before_edit: Focus::Nav(NavItem::Play),
            half: Half::Extraction,
            casual: MatchMode::Tdm,
            page: Page::Raid,
            quest: 0,
            gun_range: true,
        }
    }
}

impl MenuState {
    /// The text field that has the keyboard, if focus is on one.
    /// Close the modal, back to its nav row.
    fn close_modal(&mut self) {
        self.open = false;
        self.focus = Focus::Nav(NavItem::sub(self.sub));
    }

    pub fn focused_field(&self) -> Option<FieldId> {
        match self.focus {
            Focus::Host(HostItem::Name) => Some(FieldId::LobbyName),
            Focus::Host(HostItem::Port) => Some(FieldId::Port),
            Focus::Join(JoinItem::Input) => self.tab.field(),
            Focus::EditName => Some(FieldId::PlayerName),
            _ => None,
        }
    }

    /// Open the modal on its first stop.
    fn enter_flyout(&mut self) {
        self.open = true;
        self.focus = match self.sub {
            Sub::Host => Focus::Host(HostItem::Name),
            Sub::Join if self.tab == JoinTab::Lan => Focus::Join(JoinItem::Tabs),
            Sub::Join => Focus::Join(JoinItem::Input),
        };
    }
}

/// What a click or a key asks for.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum MenuAction {
    Nav(NavItem),
    /// Pick a half of the page.
    Half(Half),
    /// Pick Casual's mode.
    Mode(MatchMode),
    /// Pick Extraction's page.
    Page(Page),
    /// Pick a quest.
    Quest(usize),
    /// The top bar's PLAY: focus back on the start button.
    ToPlay,
    CreateLobby,
    JoinLobby,
    Paste,
    Tab(JoinTab),
    PickRecent(usize),
    JoinRecent(usize),
    EditName,
    SaveName,
    CancelName,
    CloseModal,
}

// ---------------------------------------------------------------------------------------------- markers

#[derive(Component)]
struct MenuRoot;

/// A clickable element and what it does.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Click(pub MenuAction);

/// Clicking this element moves focus here.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FocusTarget(pub Focus);

/// This element draws the teal focus ring while `Focus` has keyboard focus.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FocusRing(pub Focus);

/// The dimmed layer the HOST GAME / JOIN GAME modal sits on.
#[derive(Component)]
struct ModalLayer;

/// A PLAY flyout panel.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Flyout(pub Sub);

/// HOST GAME's full-screen page over the menu (its own screen; JOIN stays a modal).
#[derive(Component)]
struct HostPage;

/// Which of the two is up: the HOST GAME page, or the modal layer (JOIN GAME).
fn host_page_open(state: &MenuState) -> bool {
    state.open && state.sub == Sub::Host
}
fn modal_open(state: &MenuState) -> bool {
    state.open && state.sub != Sub::Host
}

#[derive(Component)]
struct NameText;

#[derive(Component)]
struct NameEdit;

#[derive(Component)]
struct HintRow(Option<HintMode>);

/// The mockups keep ↑↓ SELECT · ENTER CONFIRM · ESC BACK while a flyout field is focused; only editing the
/// name (no mockup) shows its own keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HintMode {
    Nav,
    Name,
}

/// ESC CLOSE in the modal's top-right corner (clickable, like the backdrop).
pub(crate) fn close_button(p: &mut ChildSpawnerCommands, fonts: &UiFonts) {
    p.spawn((
        Button,
        Click(MenuAction::CloseModal),
        Node { column_gap: px(7), align_items: AlignItems::Center, ..abs(None, Some(24.0), Some(26.0), None) },
    ))
    .with_children(|b| {
        b.spawn(keycap(fonts, "Esc", KeyStyle::Ghost, 20.0));
        b.spawn(fonts.role(TextRole::Hint, "Close"));
    });
}

/// The keyboard focus ring (teal, 2 px, 2 px out).
pub(crate) fn ring() -> Outline {
    Outline::new(px(2), px(2), Color::NONE)
}

// ---------------------------------------------------------------------------------------------- spawn

fn enter_menu(mut state: ResMut<MenuState>, session: Res<Session>, reg: Res<MapRegistry>) {
    state.gun_range = reg.has_card(vetf_sim::maps::GUN_RANGE);
    state.focus = Focus::Nav(NavItem::Play);
    state.focus_visible = false;
    state.selected_recent = None;
    state.open = false;
    if session.host_error {
        state.sub = Sub::Host;
        state.enter_flyout();
    } else if session.status.is_some() {
        // Show why we are back (disconnected, timed out) where the player rejoins.
        state.sub = Sub::Join;
        if state.tab == JoinTab::Lan {
            state.tab = JoinTab::Code;
        }
        state.enter_flyout();
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_menu(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    images: Res<UiImages>,
    data: Res<Data>,
    session: Res<Session>,
    host: Res<HostSettings>,
    recent: Res<RecentServers>,
    state: Res<MenuState>,
    (reg, server, mode, art): (Res<MapRegistry>, Res<AssetServer>, Res<host::HostMode>, Res<FrontArt>),
) {
    let ctx = Ctx { fonts: &fonts, images: &images, data: &data, reg: &reg, server: &server, mode: &mode };
    commands
        .spawn((
            MenuRoot,
            DespawnOnExit(AppState::MainMenu),
            Node { width: percent(100), height: percent(100), overflow: Overflow::clip(), ..default() },
            // dark, so the kit leaves the page's pale text alone
            BackgroundColor(front::GROUND),
        ))
        .with_children(|r| {
            front::spawn(r, &fonts, &art, &session, &state);
            // JOIN GAME: a modal over the dimmed menu; a click on the backdrop closes it.
            r.spawn((
                ModalLayer,
                Button,
                Click(MenuAction::CloseModal),
                ZIndex(10),
                Node {
                    display: if modal_open(&state) { Display::Flex } else { Display::None },
                    width: percent(100),
                    height: percent(100),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..abs(Some(0.0), None, Some(0.0), None)
                },
                BackgroundColor(MODAL_BACKDROP),
            ))
            .with_children(|m| {
                join::spawn_flyout(m, &ctx, &recent, &state);
            });
            // HOST GAME: its own full screen (user, 2026-10-10), blocking the menu under it.
            r.spawn((
                HostPage,
                ZIndex(12),
                Interaction::None,
                bevy::ui::FocusPolicy::Block,
                Node {
                    display: if host_page_open(&state) { Display::Flex } else { Display::None },
                    width: percent(100),
                    height: percent(100),
                    overflow: Overflow::clip(),
                    ..abs(Some(0.0), None, Some(0.0), None)
                },
                // a light page, like the menu
                BackgroundColor(SKY_4),
            ))
            .with_children(|p| host::spawn_page(p, &ctx, &host, &session, &state));
            // The key hints stay readable over the backdrop.
            r.spawn((
                HintRow(None),
                ZIndex(20),
                Node { align_items: AlignItems::Center, column_gap: px(32), ..abs(Some(72.0), None, None, Some(44.0)) },
            ));
        });
}

/// What the spawn helpers share.
pub(crate) struct Ctx<'a> {
    pub fonts: &'a UiFonts,
    pub images: &'a UiImages,
    pub data: &'a Data,
    /// HOST GAME's maps and modes, the thumbnails' loader, and HOST GAME's mode.
    pub reg: &'a MapRegistry,
    pub server: &'a AssetServer,
    pub mode: &'a host::HostMode,
}

// ---------------------------------------------------------------------------------------------- input

/// `--demo-ui menu-join | menu-join-ip | menu-host`: open a flyout with a field focused, for screenshots.
fn demo_ui(
    cli: Res<Cli>,
    mut state: ResMut<MenuState>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    roots: Query<(), With<MenuRoot>>,
    mut done: Local<bool>,
) {
    let Some(demo) = cli.demo_ui.as_deref() else { return };
    if *done || roots.is_empty() || cli.host.is_some() || cli.join.is_some() {
        return;
    }
    *done = true;
    match demo {
        "menu-join" => {
            state.sub = Sub::Join;
            state.tab = JoinTab::Code;
            state.open = true;
            state.focus = Focus::Join(JoinItem::Input);
            // A real-format SL1 internet invite (the field shows it short); the mockup's sample is an old
            // 8-character code.
            let code = crate::iroh_transport::invite(iroh::SecretKey::from_bytes(&[0x3A; 32]).public());
            for (id, mut ed) in &mut editors {
                if id.0 == FieldId::JoinCode {
                    field::set_value(&mut ed, &code);
                }
            }
        }
        "menu-join-ip" => {
            state.sub = Sub::Join;
            state.tab = JoinTab::Ip;
            state.open = true;
            state.focus = Focus::Join(JoinItem::Input);
        }
        "menu-host" => {
            state.sub = Sub::Host;
            state.open = true;
            state.focus = Focus::Host(HostItem::Name);
        }
        _ => {}
    }
}

/// A new error opens the flyout that shows it: HOST GAME for a hosting failure (a busy port, also from
/// `--host`), JOIN GAME for anything else.
fn follow_status(session: Res<Session>, mut state: ResMut<MenuState>, mut last: Local<Option<String>>) {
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
    if state.sub != sub || !state.open {
        state.sub = sub;
        state.enter_flyout();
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

/// The text field the menu's focus is on gets the keyboard; no field has it while an overlay is open.
fn sync_input_focus(
    state: Res<MenuState>,
    screens: Res<Screens>,
    editors: Query<(Entity, &FieldEditor)>,
    mut input: ResMut<InputFocus>,
) {
    let want_id = if screens.is_empty() { state.focused_field() } else { None };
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

/// Keyboard: ↑↓ select, Enter confirm, Esc back, Tab / Shift+Tab inside a flyout.
fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut esc_press: ResMut<EscPress>,
    mut state: ResMut<MenuState>,
    mut actions: MessageWriter<MenuAction>,
    recent: Res<RecentServers>,
    screens: Res<Screens>,
    mut live: Local<bool>,
) {
    // Not while an overlay is open, nor on the frame it closes (the Enter or click that closed it must
    // not act on the menu too; Esc cannot, the screen stack used it).
    let open = screens.is_empty();
    let was_open = std::mem::replace(&mut *live, open);
    if !open || !was_open {
        return;
    }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let tab = keys.just_pressed(KeyCode::Tab);
    let next = keys.just_pressed(KeyCode::ArrowDown) || (tab && !shift);
    let prev = keys.just_pressed(KeyCode::ArrowUp) || (tab && shift);
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    // The menu is the last stop for Esc (name edit: cancel; flyout: back to the nav; nav: nothing).
    let esc = esc_press.take();
    let right = keys.just_pressed(KeyCode::ArrowRight);
    let left = keys.just_pressed(KeyCode::ArrowLeft);
    if !(next || prev || enter || esc || right || left) {
        return;
    }
    let delta = if next { 1 } else { -1 };
    match state.focus {
        Focus::EditName => {
            if enter {
                actions.write(MenuAction::SaveName);
            } else if esc {
                actions.write(MenuAction::CancelName);
            }
            return;
        }
        Focus::Nav(item) => {
            let side = if right { 1 } else { -1 };
            let quests = crate::quests::QuestBook::get().quests.len();
            if (next || prev)
                && item == NavItem::Quest
                && state.quest.checked_add_signed(delta as isize).is_some_and(|q| q < quests)
            {
                actions.write(MenuAction::Quest(state.quest.saturating_add_signed(delta as isize)));
            } else if next || prev {
                state.focus = Focus::Nav(item.row_step(delta, state.half, state.page));
            } else if right || left {
                if let Some(to) = item.bar_step(side, state.gun_range) {
                    state.focus = Focus::Nav(to);
                } else if item == NavItem::Mode {
                    actions.write(MenuAction::Mode(front::step_mode(state.casual, side)));
                } else if item == NavItem::Tabs {
                    actions.write(MenuAction::Page(if right { Page::Quests } else { Page::Raid }));
                } else if !quests::open(&state) {
                    actions.write(MenuAction::Half(if right { Half::Casual } else { Half::Extraction }));
                }
            } else if esc {
                // never straight out of the game: Esc goes to QUIT, Enter confirms it
                state.focus = Focus::Nav(NavItem::Quit);
            } else if enter {
                // Enter on a mode starts it
                match item {
                    NavItem::Mode => actions.write(MenuAction::Nav(NavItem::Play)),
                    // Enter on a quest follows it
                    NavItem::Quest => actions.write(MenuAction::Nav(NavItem::Track)),
                    _ => actions.write(MenuAction::Nav(item)),
                };
            }
        }
        Focus::Host(item) => {
            if esc {
                state.close_modal();
            } else if next || prev {
                state.focus = Focus::Host(host::step(item, delta));
            } else if enter {
                actions.write(MenuAction::CreateLobby);
            }
        }
        Focus::Join(item) => {
            let rows = join::visible_rows(&recent);
            if esc {
                state.close_modal();
            } else if next || prev {
                state.focus = Focus::Join(join::step(item, delta, state.tab, rows));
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
    if next || prev || esc || right || left {
        state.focus_visible = true;
    }
}

/// The nav rows' and the name's actions.
#[allow(clippy::too_many_arguments)]
fn nav_actions(
    mut actions: MessageReader<MenuAction>,
    mut state: ResMut<MenuState>,
    mut requests: MessageWriter<NetRequest>,
    mut screens: ResMut<Screens>,
    mut exit: MessageWriter<AppExit>,
    mut session: ResMut<Session>,
    mut profile: ResMut<PlayerProfile>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
) {
    for action in actions.read() {
        match *action {
            // The start button (`start` hosts it).
            MenuAction::Nav(NavItem::Play | NavItem::Mode) => state.focus = Focus::Nav(NavItem::Play),
            MenuAction::ToPlay => state.focus = Focus::Nav(NavItem::Play),
            MenuAction::Half(half) => {
                state.half = half;
                // the modes and the strips go with the half they were on
                state.focus = Focus::Nav(NavItem::Play);
            }
            MenuAction::Mode(mode) => state.casual = mode,
            MenuAction::Page(page) => {
                state.page = page;
                state.focus = Focus::Nav(NavItem::Tabs);
            }
            MenuAction::Quest(i) => {
                state.quest = i;
                state.focus = Focus::Nav(NavItem::Quest);
            }
            MenuAction::Nav(NavItem::Host) => {
                state.sub = Sub::Host;
                state.enter_flyout();
            }
            MenuAction::Nav(NavItem::Join) => {
                state.sub = Sub::Join;
                state.enter_flyout();
            }
            MenuAction::Nav(NavItem::GunRange) => {
                state.focus = Focus::Nav(NavItem::GunRange);
                requests.write(NetRequest::Host { map: vetf_sim::maps::GUN_RANGE.into(), lobby: false });
            }
            MenuAction::Nav(NavItem::Loadout) => {
                state.focus = Focus::Nav(NavItem::Loadout);
                screens.push(Screen::Loadout);
            }
            MenuAction::Nav(NavItem::Friends) => {
                state.focus = Focus::Nav(NavItem::Friends);
                screens.push(Screen::Comms(CommsTab::Friends));
            }
            MenuAction::Nav(NavItem::History) => {
                state.focus = Focus::Nav(NavItem::History);
                screens.push(Screen::Comms(CommsTab::History));
            }
            MenuAction::Nav(NavItem::Settings) => {
                state.focus = Focus::Nav(NavItem::Settings);
                screens.push(Screen::Settings(SettingsTab::Gameplay));
            }
            MenuAction::Nav(NavItem::Quit) => {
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
            MenuAction::CloseModal => state.close_modal(),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------- visuals

/// JOIN's layer and the options' page show while they are open.
#[allow(clippy::type_complexity)]
fn overlay_visuals(
    state: Res<MenuState>,
    mut flyouts: Query<(&Flyout, &mut Node), Without<ModalLayer>>,
    mut layer: Query<&mut Node, (With<ModalLayer>, Without<Flyout>)>,
    mut page: Query<&mut Node, (With<HostPage>, Without<ModalLayer>, Without<Flyout>)>,
) {
    if !state.is_changed() {
        return;
    }
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    for (f, mut node) in &mut flyouts {
        node.display = show(f.0 == state.sub);
    }
    for mut node in &mut layer {
        node.display = show(modal_open(&state));
    }
    for mut node in &mut page {
        node.display = show(host_page_open(&state));
    }
}

fn ring_visuals(state: Res<MenuState>, mut rings: Query<(&FocusRing, &mut Outline)>) {
    if !state.is_changed() {
        return;
    }
    for (r, mut o) in &mut rings {
        // the gamepad / keyboard focus ring is crane yellow (UI_STYLE 8)
        let want = if state.focus_visible && state.focus == r.0 { CRANE } else { Color::NONE };
        if o.color != want {
            o.color = want;
        }
    }
}

/// The footer's keys: what Left / Right, Enter and Esc do here.
fn hints(
    state: Res<MenuState>,
    mut rows: Query<(Entity, &mut HintRow, &mut Node)>,
    fonts: Res<UiFonts>,
    mut commands: Commands,
) {
    let mode = if state.focus == Focus::EditName { HintMode::Name } else { HintMode::Nav };
    // JOIN and the options bring their own
    let want = if state.open { Display::None } else { Display::Flex };
    for (e, mut row, mut node) in &mut rows {
        if node.display != want {
            node.display = want;
        }
        if row.0 == Some(mode) {
            continue;
        }
        row.0 = Some(mode);
        let items: &[(&str, &str)] = match mode {
            HintMode::Nav => &[("Left / Right", "Switch"), ("Enter", "Select"), ("Esc", "Back")],
            HintMode::Name => &[("Enter", "Save"), ("Esc", "Cancel")],
        };
        commands.entity(e).despawn_children().with_children(|h| {
            for (key, label) in items {
                h.spawn(Node { column_gap: px(8), ..default() }).with_children(|i| {
                    i.spawn(fonts.text(*key, Face::Body, 600, 19.0, front::PAPER_TEXT, 0.0));
                    i.spawn(fonts.text(*label, Face::Body, 500, 19.0, front::MID_TEXT, 0.0));
                });
            }
        });
    }
}

/// The name in the top bar, and its editor while editing.
fn name_visuals(
    state: Res<MenuState>,
    session: Res<Session>,
    mut names: Query<(&mut Text, &ChildOf), With<NameText>>,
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
    for e in &edits {
        if let Ok(mut n) = nodes.get_mut(e) {
            n.display = if editing { Display::Flex } else { Display::None };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_and_down_walk_the_pages_rows() {
        use NavItem as N;
        assert_eq!(N::Play.row_step(1, Half::Extraction, Page::Raid), N::Join);
        assert_eq!(N::Play.row_step(-1, Half::Extraction, Page::Raid), N::Tabs, "Extraction has pages, not modes");
        assert_eq!(N::Play.row_step(-1, Half::Casual, Page::Raid), N::Mode);
        assert_eq!(N::Settings.row_step(1, Half::Casual, Page::Raid), N::Mode, "the top bar is one row");
        assert_eq!(N::Quit.row_step(1, Half::Casual, Page::Raid), N::Loadout, "wraps");
        assert_eq!(N::Tabs.row_step(1, Half::Extraction, Page::Quests), N::Quest);
    }

    #[test]
    fn left_and_right_walk_the_top_bar() {
        use NavItem as N;
        assert_eq!(N::Loadout.bar_step(-1, true), Some(N::GunRange));
        assert_eq!(N::Loadout.bar_step(-1, false), Some(N::Loadout), "no range entry without its map");
        assert_eq!(N::Settings.bar_step(1, true), Some(N::Settings));
        assert_eq!(N::Play.bar_step(1, true), None);
    }

    #[test]
    fn focus_names_the_field_with_the_keyboard() {
        let mut s = MenuState::default();
        assert_eq!(s.focused_field(), None);
        s.sub = Sub::Join;
        s.enter_flyout();
        assert_eq!(s.focused_field(), Some(FieldId::JoinCode));
        s.tab = JoinTab::Ip;
        assert_eq!(s.focused_field(), Some(FieldId::JoinIp));
        s.tab = JoinTab::Lan;
        s.enter_flyout();
        assert_eq!(s.focus, Focus::Join(JoinItem::Tabs), "nothing to type on ON YOUR NETWORK");
        s.sub = Sub::Host;
        s.enter_flyout();
        assert_eq!(s.focused_field(), Some(FieldId::LobbyName));
    }

    /// The 2D menu's flows with the hub off: HOST GAME and JOIN GAME open their pages, GUN RANGE hosts the range
    /// straight in, LOADOUT opens the Loadout, FRIENDS and HISTORY open COMMS, SETTINGS opens Settings, QUIT quits.
    /// (DIRECTION_LOG 29: LOADOUT is on the main nav again.)
    #[test]
    fn the_menus_flows() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<MenuState>();
        app.init_resource::<Screens>();
        app.init_resource::<Session>();
        app.init_resource::<PlayerProfile>();
        app.add_message::<MenuAction>();
        app.add_message::<NetRequest>();
        app.add_message::<AppExit>();
        app.add_systems(Update, nav_actions);
        let act = |app: &mut App, a: MenuAction| {
            app.world_mut().write_message(a);
            app.update();
        };
        act(&mut app, MenuAction::Nav(NavItem::Host));
        let s = app.world().resource::<MenuState>();
        assert!(s.open && s.sub == Sub::Host, "HOST GAME");
        act(&mut app, MenuAction::Nav(NavItem::Join));
        let s = app.world().resource::<MenuState>();
        assert!(s.open && s.sub == Sub::Join, "JOIN GAME");
        act(&mut app, MenuAction::Nav(NavItem::GunRange));
        let sent: Vec<NetRequest> = app.world_mut().resource_mut::<Messages<NetRequest>>().drain().collect();
        // THE gun range is the fjord range (DIRECTION_LOG 36)
        let gun_range = |r: &NetRequest| matches!(r, NetRequest::Host { map, lobby: false } if map == "fjord_range");
        assert!(sent.iter().any(gun_range), "{sent:?}");
        act(&mut app, MenuAction::Nav(NavItem::Loadout));
        assert_eq!(app.world().resource::<Screens>().top(), Some(Screen::Loadout), "LOADOUT is on the main nav");
        act(&mut app, MenuAction::Nav(NavItem::Friends));
        assert_eq!(app.world().resource::<Screens>().top(), Some(Screen::Comms(CommsTab::Friends)));
        act(&mut app, MenuAction::Nav(NavItem::History));
        assert_eq!(app.world().resource::<Screens>().top(), Some(Screen::Comms(CommsTab::History)));
        act(&mut app, MenuAction::Nav(NavItem::Settings));
        assert_eq!(app.world().resource::<Screens>().top(), Some(Screen::Settings(SettingsTab::Gameplay)));
        act(&mut app, MenuAction::Nav(NavItem::Quit));
        assert!(app.world_mut().resource_mut::<Messages<AppExit>>().drain().next().is_some(), "QUIT");
    }

    /// The 3D hub is off by default (`hub.ron`); `--hub` turns it on for a run.
    #[test]
    fn the_hub_is_off_unless_asked_for() {
        assert!(!crate::hub::data::HubData::embedded().enabled, "hub.ron enabled: false");
        assert!(!crate::hub::enabled(&Cli::default()));
        assert!(crate::hub::enabled(&Cli { hub: true, ..Cli::default() }));
    }
}
