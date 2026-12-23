//! The main menu's page (DIRECTION_LOG 84; mockups `art/mocks/ui_premium`): the extraction shooter on the left, the
//! casual modes on the right, cut by the wordmark's slash run down the whole screen. The picked side opens in full
//! colour with its title, its modes and its start button; the other waits as a narrow navy strip.
//!
//! The pictures and the slash are one shader (`menu_front.wgsl`, [`FrontMaterial`]); everything over them is plain
//! text. One accent, the white robot's orange, marks what is picked and what starts a game.

use super::field::{self, FieldId, FieldSpec};
use super::host::HostMode;
use super::{Click, Focus, FocusRing, FocusTarget, MenuAction, MenuState, NameEdit, NameText, NavItem, Page, ring};
use crate::hub::console::play::PendingVariant;
use crate::hub::maps::MapRegistry;
use crate::net::{HostSettings, NetRequest, Session};
use crate::ui_kit::*;
use crate::user_config::PlayerProfile;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::text::{LetterSpacing, LineHeight};
use vetf_net::MatchMode;

/// The page's own colours (the mockups' `:root`).
const PAGE_INK: Color = Color::srgb(0.047, 0.078, 0.141);
pub(super) const PAPER_TEXT: Color = Color::srgb(0.957, 0.941, 0.902);
pub(super) const BODY_TEXT: Color = Color::srgb(0.914, 0.925, 0.945);
pub(super) const MID_TEXT: Color = Color::srgb(0.765, 0.792, 0.839);
pub(super) const SIGNAL: Color = Color::srgb(1.0, 0.416, 0.169);
const SIGNAL_HOVER: Color = Color::srgb(1.0, 0.541, 0.333);
const SIGNAL_OFF: Color = Color::srgb(0.45, 0.31, 0.27);
const ON_SIGNAL: Color = Color::srgb(0.098, 0.039, 0.008);

/// The page's side margin.
pub(super) const SIDE: f32 = 72.0;
/// How long the slash takes to cross.
const SLIDE_S: f32 = 0.38;

/// The two halves of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Half {
    #[default]
    Extraction,
    Casual,
}

/// Casual's modes, in order (`maps.ron` mode ids).
pub(crate) const CASUAL_MODES: [(MatchMode, &str, &str); 2] =
    [(MatchMode::Tdm, "tdm", "Team deathmatch"), (MatchMode::Ffa, "ffa", "Free-for-all")];

/// The mode after `mode` in the row (`delta` -1 or 1), stopping at the ends.
pub(crate) fn step_mode(mode: MatchMode, delta: i32) -> MatchMode {
    let i = CASUAL_MODES.iter().position(|m| m.0 == mode).unwrap_or(0) as i32;
    CASUAL_MODES[(i + delta).clamp(0, CASUAL_MODES.len() as i32 - 1) as usize].0
}

// ---------------------------------------------------------------------------------------------- materials

#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub(crate) struct FrontUniform {
    /// x: 0 Extraction is picked .. 1 Casual; y: the pointer is on the other side (0..1).
    pick: Vec4,
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(crate) struct FrontMaterial {
    #[uniform(0)]
    u: FrontUniform,
    #[texture(1)]
    #[sampler(2)]
    left: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    right: Handle<Image>,
}

impl UiMaterial for FrontMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/menu_front.wgsl".into()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub(crate) struct SlantUniform {
    color: Vec4,
    shape: Vec4,
}

/// A flat fill with the slash for its sides (`ui_slant.wgsl`).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(crate) struct SlantMaterial {
    #[uniform(0)]
    u: SlantUniform,
}

impl SlantMaterial {
    pub(super) fn new(color: Color) -> Self {
        let c = color.to_linear();
        Self {
            u: SlantUniform {
                color: Vec4::new(c.red, c.green, c.blue, c.alpha),
                shape: Vec4::new(0.26, 0.0, 0.0, 0.0),
            },
        }
    }
}

impl UiMaterial for SlantMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_slant.wgsl".into()
    }
}

/// The fills of a start button: at rest, under the pointer, and when it cannot start.
#[derive(Resource)]
pub(crate) struct FrontArt {
    front: Handle<FrontMaterial>,
    idle: Handle<SlantMaterial>,
    hover: Handle<SlantMaterial>,
    off: Handle<SlantMaterial>,
}

/// The orange slash as a node's fill.
pub(crate) type Slant = MaterialNode<SlantMaterial>;

impl FrontArt {
    pub(crate) fn orange(&self) -> Slant {
        MaterialNode(self.idle.clone())
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((UiMaterialPlugin::<FrontMaterial>::default(), UiMaterialPlugin::<SlantMaterial>::default()))
        .add_systems(Startup, load);
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut fronts: ResMut<Assets<FrontMaterial>>,
    mut slants: ResMut<Assets<SlantMaterial>>,
) {
    commands.insert_resource(FrontArt {
        front: fronts.add(FrontMaterial {
            u: FrontUniform::default(),
            left: server.load("ui/menu/extraction.jpg"),
            right: server.load("ui/menu/casual.jpg"),
        }),
        idle: slants.add(SlantMaterial::new(SIGNAL)),
        hover: slants.add(SlantMaterial::new(SIGNAL_HOVER)),
        off: slants.add(SlantMaterial::new(SIGNAL_OFF)),
    });
}

// ---------------------------------------------------------------------------------------------- markers

/// Shown while `half` is picked (`open`) or while the other is.
#[derive(Component, Clone, Copy)]
pub(super) struct ShownFor {
    half: Half,
    open: bool,
}

/// The strip of the half that is not picked: a click picks it.
#[derive(Component)]
pub(super) struct Strip(Half);

/// A text button whose line shows while it is on.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Underlined {
    Always,
    Mode(MatchMode),
    Page(Page),
    /// One of an over-page's choices (its [`SegValue`] keeps it).
    Choice,
    /// One of JOIN's tabs (`join::visuals` keeps it).
    JoinTab,
}

/// Extraction's tabs.
#[derive(Component)]
pub(super) struct Tabs;

#[derive(Component)]
pub(super) struct StartButton;

/// The friends online, by the player's name.
#[derive(Component)]
pub(super) struct FriendsLine;

// ---------------------------------------------------------------------------------------------- spawn

/// A text button's look: quiet until the pointer is on it.
pub(super) fn link(fonts: &UiFonts, label: &str, size: f32, color: Color) -> impl Bundle {
    (
        Button,
        Looks::ink(color, PAPER_TEXT, PAPER_TEXT),
        Node { height: px(44), align_items: AlignItems::Center, border: UiRect::bottom(px(3)), ..default() },
        children![(fonts.text(label, Face::Body, 600, size, color, 0.0), Ink, TextLayout::no_wrap())],
    )
}

/// The menu's text button.
pub(super) fn text_button(
    fonts: &UiFonts,
    label: &str,
    size: f32,
    color: Color,
    action: MenuAction,
    focus: Focus,
) -> impl Bundle {
    (link(fonts, label, size, color), Click(action), FocusTarget(focus), FocusRing(focus), ring())
}

pub(super) fn title(fonts: &UiFonts, text: &str, size: f32, line: f32, em: f32, color: Color) -> impl Bundle {
    (fonts.text_line(text, Face::Display, 700, size, color, em, LineHeight::Px(size * line)), TextLayout::no_wrap())
}

pub(super) fn copy_text(
    fonts: &UiFonts,
    text: &str,
    size: f32,
    color: Color,
    width: f32,
    right: bool,
    top: f32,
) -> impl Bundle {
    let justify = if right { Justify::Right } else { Justify::Left };
    (
        fonts.text_line(text, Face::Body, 500, size, color, 0.0, LineHeight::Px((size * 1.38).round())),
        TextLayout::justify(justify),
        Node { max_width: px(width), margin: UiRect::top(px(top)), ..default() },
    )
}

/// A half's text block, over the foot of the page on its own side.
fn block(half: Half, open: bool, state: &MenuState) -> impl Bundle {
    let right = half == Half::Casual;
    (
        ShownFor { half, open },
        Pickable::IGNORE,
        Node {
            display: if (state.half == half) == open { Display::Flex } else { Display::None },
            flex_direction: FlexDirection::Column,
            align_items: if right { AlignItems::FlexEnd } else { AlignItems::FlexStart },
            ..if right { abs(None, Some(SIDE), None, Some(132.0)) } else { abs(Some(SIDE), None, None, Some(132.0)) }
        },
    )
}

pub(super) fn start_button(r: &mut ChildSpawnerCommands, fonts: &UiFonts, art: &FrontArt, label: &str) {
    let play = NavItem::Play;
    cta(r, fonts, art, label, MenuAction::Nav(play), Focus::Nav(play), ());
}

/// The one orange button of a page, as it looks.
pub(super) fn cta_look(fonts: &UiFonts, art: &FrontArt, label: &str) -> impl Bundle {
    (
        Button,
        StartButton,
        MaterialNode(art.idle.clone()),
        Node { height: px(76), padding: UiRect::horizontal(px(46)), align_items: AlignItems::Center, ..default() },
        children![(fonts.text(label, Face::Display, 700, 38.0, ON_SIGNAL, 0.01), TextLayout::no_wrap())],
    )
}

/// The one orange button of a page.
pub(super) fn cta(
    r: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &FrontArt,
    label: &str,
    action: MenuAction,
    focus: Focus,
    marker: impl Bundle,
) {
    r.spawn((marker, cta_look(fonts, art, label), Click(action), FocusTarget(focus), FocusRing(focus), ring()));
}

/// The start button with JOIN and the match options beside it.
fn start_row(p: &mut ChildSpawnerCommands, fonts: &UiFonts, art: &FrontArt, label: &str, right: bool) {
    p.spawn(Node {
        flex_direction: if right { FlexDirection::RowReverse } else { FlexDirection::Row },
        align_items: AlignItems::Center,
        column_gap: px(34),
        margin: UiRect::top(px(38)),
        ..default()
    })
    .with_children(|r| {
        start_button(r, fonts, art, label);
        let join = NavItem::Join;
        r.spawn(text_button(fonts, "Join a friend", 23.0, PAPER_TEXT, MenuAction::Nav(join), Focus::Nav(join)));
        let options = NavItem::Host;
        r.spawn(text_button(fonts, "Match options", 23.0, MID_TEXT, MenuAction::Nav(options), Focus::Nav(options)));
    });
}

pub(super) fn spawn(
    r: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &FrontArt,
    session: &Session,
    state: &MenuState,
) {
    r.spawn((
        Pickable::IGNORE,
        MaterialNode(art.front.clone()),
        Node { width: percent(100), height: percent(100), ..abs(Some(0.0), None, Some(0.0), None) },
    ));
    for half in [Half::Extraction, Half::Casual] {
        r.spawn((
            Button,
            Strip(half),
            Click(MenuAction::Half(half)),
            Node {
                display: if state.half == half { Display::None } else { Display::Flex },
                height: percent(100),
                // the strip's width at the page's foot (Extraction) or head (Casual), where it is narrowest
                width: percent(100.0 * 630.0 / 1920.0),
                ..if half == Half::Casual {
                    abs(None, Some(0.0), Some(0.0), None)
                } else {
                    abs(Some(0.0), None, Some(0.0), None)
                }
            },
        ));
    }

    r.spawn(block(Half::Extraction, true, state)).with_children(|b| {
        b.spawn(title(fonts, "Extraction", 176.0, 0.84, -0.015, PAPER_TEXT));
        let line =
            "Search the port, fill your pack and reach a beam pad. What you carry is only yours once you are out.";
        b.spawn(copy_text(fonts, line, 26.0, BODY_TEXT, 620.0, false, 22.0));
        start_row(b, fonts, art, "Start a raid", false);
    });
    r.spawn(block(Half::Extraction, false, state)).with_children(|b| {
        b.spawn((title(fonts, "Extraction", 92.0, 0.9, -0.01, BODY_TEXT), Pickable::IGNORE));
        b.spawn((
            copy_text(fonts, "Loot the port and get out alive", 22.0, MID_TEXT, 420.0, false, 12.0),
            Pickable::IGNORE,
        ));
    });
    r.spawn(block(Half::Casual, true, state)).with_children(|b| {
        b.spawn(title(fonts, "Casual", 176.0, 0.84, -0.015, PAPER_TEXT));
        let line = "Quick matches with nothing to lose. Pick your guns, respawn and go again.";
        b.spawn(copy_text(fonts, line, 26.0, BODY_TEXT, 620.0, true, 22.0));
        b.spawn(Node { column_gap: px(36), margin: UiRect::top(px(26)), ..default() }).with_children(|m| {
            for (mode, _, label) in CASUAL_MODES {
                let focus = Focus::Nav(NavItem::Mode);
                m.spawn((
                    text_button(fonts, label, 28.0, MID_TEXT, MenuAction::Mode(mode), focus),
                    Underlined::Mode(mode),
                    Active(state.casual == mode),
                ));
            }
        });
        start_row(b, fonts, art, "Start a match", true);
    });
    r.spawn(block(Half::Casual, false, state)).with_children(|b| {
        b.spawn((title(fonts, "Casual", 92.0, 0.9, -0.01, BODY_TEXT), Pickable::IGNORE));
        b.spawn((
            copy_text(fonts, "Team deathmatch and free-for-all", 22.0, MID_TEXT, 420.0, true, 12.0),
            Pickable::IGNORE,
        ));
    });

    super::quests::spawn(r);
    super::ship::spawn(r);
    let shown = if state.half == Half::Extraction { Display::Flex } else { Display::None };
    r.spawn((Tabs, Node { display: shown, column_gap: px(36), ..abs(Some(SIDE), None, Some(142.0), None) }))
        .with_children(|t| {
            for (page, label) in
                [(Page::Raid, "Raid"), (Page::Quests, "Quests"), (Page::Ship, "Ship"), (Page::Stash, "Stash")]
            {
                let focus = Focus::Nav(NavItem::Tabs);
                t.spawn((
                    text_button(fonts, label, 28.0, MID_TEXT, MenuAction::Page(page), focus),
                    Underlined::Page(page),
                    Active(state.page == page),
                ));
            }
        });
    header(r, fonts, session, state);
    r.spawn((
        Node { ..abs(None, Some(SIDE), None, Some(36.0)) },
        children![text_button(
            fonts,
            "Quit",
            19.0,
            MID_TEXT,
            MenuAction::Nav(NavItem::Quit),
            Focus::Nav(NavItem::Quit)
        )],
    ));
}

/// The wordmark, the other screens, and who is here.
fn header(r: &mut ChildSpawnerCommands, fonts: &UiFonts, session: &Session, state: &MenuState) {
    r.spawn(Node { height: px(44), align_items: AlignItems::Center, ..abs(Some(SIDE), Some(SIDE), Some(44.0), None) })
        .with_children(|h| {
            h.spawn((fonts.text("SHARD", Face::Display, 700, 38.0, PAPER_TEXT, 0.06), TextLayout::no_wrap()))
                .with_children(|w| {
                    for (s, c) in [("/", SIGNAL), ("LINE", PAPER_TEXT)] {
                        w.spawn((
                            TextSpan::new(s),
                            fonts.font(Face::Display, 700, 38.0),
                            TextColor(c),
                            LetterSpacing::Px(38.0 * 0.06),
                            LineHeight::Px(css_normal_line(38.0)),
                        ));
                    }
                });
            h.spawn(Node { column_gap: px(44), margin: UiRect::left(px(72)), ..default() }).with_children(|n| {
                let play = Focus::Nav(NavItem::Play);
                n.spawn((
                    text_button(fonts, "Play", 21.0, PAPER_TEXT, MenuAction::ToPlay, play),
                    Underlined::Always,
                    Active(true),
                ));
                for (item, label) in [
                    (NavItem::GunRange, "Gun range"),
                    (NavItem::Loadout, "Inventory"),
                    (NavItem::Friends, "Friends"),
                    (NavItem::History, "History"),
                    (NavItem::Settings, "Settings"),
                ] {
                    if item != NavItem::GunRange || state.gun_range {
                        n.spawn(text_button(fonts, label, 21.0, MID_TEXT, MenuAction::Nav(item), Focus::Nav(item)));
                    }
                }
            });
            h.spawn(spacer());
            h.spawn((
                FriendsLine,
                fonts.text("", Face::Body, 500, 21.0, MID_TEXT, 0.0),
                TextLayout::no_wrap(),
                Node { margin: UiRect::right(px(32)), ..default() },
            ));
            h.spawn((
                Button,
                Click(MenuAction::EditName),
                Node::default(),
                children![(
                    NameText,
                    fonts.role_color(TextRole::PlayerName, session.local_name.clone(), PAPER_TEXT),
                    TextLayout::no_wrap()
                )],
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
            let node = Node {
                display: Display::None,
                width: px(270),
                height: px(32),
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(3)),
                ..default()
            };
            let edit = field::spawn_field(h, fonts, spec, (node, BorderColor::all(SIGNAL)), |_| {});
            h.commands().entity(edit).insert(NameEdit);
        });
}

/// The page's own ground, under the pictures while they load.
pub(super) const GROUND: Color = PAGE_INK;

// ---------------------------------------------------------------------------------------------- systems

/// What the start button of `half` hosts: the map (HOST GAME's if it has the mode, else the first that does) and the
/// mode. A raid is played by sides, so friends who join stand together.
pub(crate) fn pick(
    reg: &MapRegistry,
    half: Half,
    casual: MatchMode,
    map: &str,
) -> Option<(String, &'static str, MatchMode)> {
    let mode = if half == Half::Extraction { MatchMode::Tdm } else { casual };
    let (_, id, _) = CASUAL_MODES.into_iter().find(|m| m.0 == mode)?;
    let offers = |m: &str| {
        reg.has_card(m)
            && reg.available(m)
            && super::host::map_modes(reg, m).iter().any(|s| s.id.eq_ignore_ascii_case(id))
    };
    let map = if offers(map) { map.to_string() } else { reg.maps.iter().find(|m| offers(&m.id))?.id.clone() };
    Some((map, id, mode))
}

/// START hosts what the page shows, into its lobby. A lobby made from the options is a raid too when Extraction is
/// picked.
#[allow(clippy::too_many_arguments)]
pub(super) fn start(
    mut actions: MessageReader<MenuAction>,
    state: Res<MenuState>,
    reg: Res<MapRegistry>,
    mut host: ResMut<HostSettings>,
    mut mode: ResMut<HostMode>,
    mut pending: ResMut<PendingVariant>,
    mut requests: MessageWriter<NetRequest>,
) {
    for action in actions.read() {
        match *action {
            MenuAction::Nav(NavItem::Play) if super::quests::mission(&state).is_some() => {
                requests.write(NetRequest::Mission { id: super::quests::mission(&state).unwrap_or_default().into() });
            }
            // the Quests page plays it (`quests::films`)
            MenuAction::Nav(NavItem::Play) if super::quests::film(&state).is_some() => {}
            MenuAction::Nav(NavItem::Play) => {
                let Some((map, id, m)) = pick(&reg, state.half, state.casual, &host.map) else { continue };
                host.raid = state.half == Half::Extraction;
                host.map.clone_from(&map);
                host.mode = m;
                mode.0 = id.into();
                pending.0 = None;
                requests.write(NetRequest::Host { map, lobby: true });
            }
            MenuAction::CreateLobby => {
                host.raid = state.half == Half::Extraction;
                // A raid has one mode, and the options do not offer the gun range (the top bar does).
                if (host.raid || vetf_sim::maps::is_gun_range(&host.map))
                    && let Some((map, id, m)) = pick(&reg, state.half, state.casual, &host.map)
                {
                    host.map = map;
                    host.mode = m;
                    mode.0 = id.into();
                }
            }
            MenuAction::Nav(NavItem::GunRange) => host.raid = false,
            MenuAction::Mode(m) => {
                if let Some((_, id, _)) = CASUAL_MODES.iter().find(|c| c.0 == m) {
                    host.mode = m;
                    mode.0 = (*id).into();
                }
            }
            _ => {}
        }
    }
}

/// A mode picked in the options shows on the page.
pub(super) fn follow_options(host: Res<HostSettings>, mut state: ResMut<MenuState>) {
    let known = CASUAL_MODES.iter().any(|m| m.0 == host.mode);
    if host.is_changed() && known && state.half == Half::Casual && state.casual != host.mode {
        state.casual = host.mode;
    }
}

/// The slash slides to the picked half, and the other half clears a little under the pointer.
pub(super) fn slide(
    time: Res<Time>,
    state: Res<MenuState>,
    art: Option<Res<FrontArt>>,
    mut fronts: ResMut<Assets<FrontMaterial>>,
    strips: Query<(&Strip, &Interaction)>,
    mut at: Local<Option<(f32, f32)>>,
) {
    let Some(art) = art else { return };
    let goal = if state.half == Half::Casual { 1.0 } else { 0.0 };
    let hover = strips.iter().any(|(s, i)| s.0 != state.half && *i != Interaction::None);
    let hover = if hover { 1.0 } else { 0.0 };
    let was = *at;
    let (pick, over) = was.unwrap_or((goal, hover));
    let step = time.delta_secs() / SLIDE_S;
    let next = (toward(pick, goal, step), toward(over, hover, step * 2.0));
    if was == Some(next) {
        return;
    }
    *at = Some(next);
    if let Some(mut m) = fronts.get_mut(&art.front) {
        m.u.pick = Vec4::new(ease(next.0), next.1, 0.0, 0.0);
    }
}

fn toward(from: f32, to: f32, step: f32) -> f32 {
    from + (to - from).clamp(-step, step)
}

/// Slow at both ends.
fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// The blocks, the strips and the lines follow the picked half and mode.
#[allow(clippy::type_complexity)]
pub(super) fn visuals(
    state: Res<MenuState>,
    mut shown: Query<(&ShownFor, &mut Node), (Without<Strip>, Without<Tabs>)>,
    mut strips: Query<(&Strip, &mut Node), (Without<ShownFor>, Without<Tabs>)>,
    mut tabs: Query<&mut Node, With<Tabs>>,
    mut lines: Query<(Ref<Underlined>, &mut Active)>,
) {
    if !state.is_changed() && !lines.iter().any(|l| l.0.is_added()) {
        return;
    }
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    for (s, mut node) in &mut shown {
        node.display = show((state.half == s.half) == s.open);
    }
    for (s, mut node) in &mut strips {
        node.display = show(state.half != s.0);
    }
    for mut node in &mut tabs {
        node.display = show(state.half == Half::Extraction);
    }
    for (u, mut active) in &mut lines {
        active.0 = match &*u {
            Underlined::Always => true,
            Underlined::Mode(m) => state.casual == *m,
            Underlined::Page(p) => state.page == *p,
            Underlined::Choice | Underlined::JoinTab => continue,
        };
    }
}

/// The orange line under what is on (after the looks, which paint every border).
pub(super) fn underline(mut lines: Query<(&Active, &mut BorderColor), With<Underlined>>) {
    for (on, mut border) in &mut lines {
        let want = BorderColor { bottom: if on.0 { SIGNAL } else { Color::NONE }, ..BorderColor::all(Color::NONE) };
        border.set_if_neq(want);
    }
}

pub(super) fn start_hover(
    art: Option<Res<FrontArt>>,
    mut buttons: Query<(&Interaction, &mut MaterialNode<SlantMaterial>, Has<Disabled>), With<StartButton>>,
) {
    let Some(art) = art else { return };
    for (i, mut m, disabled) in &mut buttons {
        let want = match i {
            _ if disabled => &art.off,
            Interaction::None => &art.idle,
            _ => &art.hover,
        };
        if m.0 != *want {
            m.0 = want.clone();
        }
    }
}

/// "2 friends online", or the invites and requests waiting.
pub(super) fn friends_line(
    social: Option<Res<crate::social::Social>>,
    book: Option<Res<crate::social::book::FriendsBook>>,
    mut lines: Query<&mut Text, With<FriendsLine>>,
) {
    let (Some(social), Some(book)) = (social, book) else { return };
    let waiting = book.incoming.len() + social.invites.len();
    let want = friends_text(waiting, social.online_count());
    for mut t in &mut lines {
        if t.0 != want {
            t.0.clone_from(&want);
        }
    }
}

fn friends_text(waiting: usize, online: usize) -> String {
    match (waiting, online) {
        (0, 0) => String::new(),
        (0, 1) => "1 friend online".into(),
        (0, n) => format!("{n} friends online"),
        (1, _) => "1 new request".into(),
        (n, _) => format!("{n} new requests"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn casual_modes_step_and_stop_at_the_ends() {
        assert_eq!(step_mode(MatchMode::Tdm, 1), MatchMode::Ffa);
        assert_eq!(step_mode(MatchMode::Ffa, 1), MatchMode::Ffa);
        assert_eq!(step_mode(MatchMode::Tdm, -1), MatchMode::Tdm);
    }

    #[test]
    fn start_hosts_what_the_page_shows() {
        let reg = MapRegistry::load_shown();
        let casual = pick(&reg, Half::Casual, MatchMode::Ffa, "fjord_range");
        assert_eq!(casual, Some(("harbour_front".into(), "ffa", MatchMode::Ffa)), "the range has no free-for-all");
        let raid = pick(&reg, Half::Extraction, MatchMode::Ffa, "harbour_front");
        assert_eq!(raid, Some(("harbour_front".into(), "tdm", MatchMode::Tdm)), "a raid is played by sides");
    }

    #[test]
    fn the_friends_line_counts() {
        assert_eq!(friends_text(0, 0), "");
        assert_eq!(friends_text(0, 1), "1 friend online");
        assert_eq!(friends_text(0, 3), "3 friends online");
        assert_eq!(friends_text(2, 3), "2 new requests");
    }

    #[test]
    fn the_slide_arrives_and_stays() {
        let mut t = 0.0;
        for _ in 0..20 {
            t = toward(t, 1.0, 0.1);
        }
        assert_eq!(t, 1.0);
        assert_eq!((ease(0.0), ease(1.0)), (0.0, 1.0));
    }
}
