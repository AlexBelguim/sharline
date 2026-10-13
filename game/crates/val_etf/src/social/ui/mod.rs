//! COMMS: the friends, match history and profile panels (`Screen::Comms`), over the main menu, the lobby or the
//! match. F7 opens it from anywhere (and closes it); the main menu has FRIENDS and HISTORY rows, the lobby and the
//! ESC menu a FRIENDS button. Toasts show friend requests, invites and news over any screen ([`toast`]).
//!
//! The panels are built to be reused: [`friends::spawn`], [`history::spawn`] and [`profile::spawn`] fill any
//! parent node, and their systems keep them current wherever they are (the hub's spaceship "comms console" will
//! show the same panels). The screen here is only a frame: a tab bar, BACK, and a pane for one panel.

mod friends;
mod history;
mod profile;
mod toast;

use super::{Social, SocialCmd};
use crate::screens::{CommsTab, Screen, ScreenRoot, Screens};
use crate::ui_kit::*;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CommsUi>().add_systems(
        Update,
        (
            hotkey,
            spawn_screen,
            inject_buttons,
            screen_buttons,
            fill_pane,
            tab_looks,
            link_line,
            scroll_lists,
            nav_badge,
        )
            .chain()
            .run_if(resource_exists::<UiFonts>),
    );
    friends::plugin(app);
    history::plugin(app);
    profile::plugin(app);
    toast::plugin(app);
}

/// What the panels keep between visits.
#[derive(Resource, Debug, Default)]
pub(super) struct CommsUi {
    /// HISTORY: the page shown and the record picked (an index into the history).
    pub page: usize,
    pub pick: usize,
}

/// What a press does (every button of the panels, the toasts and the injected FRIENDS buttons).
#[derive(Component, Debug, Clone, PartialEq)]
pub(super) enum Act {
    Cmd(SocialCmd),
    /// Open COMMS on this tab.
    Open(CommsTab),
    Tab(CommsTab),
    Back,
    /// FRIENDS: send a request to the code in the field / paste into it / copy our code.
    SendCode,
    PasteCode,
    CopyCode,
    /// PROFILE: save the typed name.
    SaveName,
    /// HISTORY: pick a record, turn the page.
    Pick(usize),
    Page(i32),
}

/// On the main menu's FRIENDS row: its right-hand label shows who is online and waiting requests.
#[derive(Component)]
pub struct FriendsNavRow;

/// The pane holding the open tab's panel.
#[derive(Component)]
struct CommsPane(Option<CommsTab>);

#[derive(Component)]
struct TabBtn(CommsTab);

/// The top bar's line about the presence endpoint.
#[derive(Component)]
struct LinkLine;

/// A list that scrolls with the mouse wheel while the pointer is over it.
#[derive(Component)]
pub(super) struct Scroll;

/// The scrolling list node (put [`Scroll`] on it).
pub(super) fn scroll_node(node: Node) -> impl Bundle {
    (
        Scroll,
        Node { overflow: Overflow::scroll_y(), ..node },
        ScrollPosition::default(),
        RelativeCursorPosition::default(),
    )
}

/// The tab COMMS shows, if it is open.
fn open_tab(screens: &Screens) -> Option<CommsTab> {
    screens.iter().find_map(|s| match s {
        Screen::Comms(t) => Some(*t),
        _ => None,
    })
}

fn comms_on_top(screens: &Screens) -> bool {
    screens.top().is_some_and(|t| matches!(t, Screen::Comms(_)))
}

/// F7: open COMMS on FRIENDS from anywhere, or close it (not over the first-launch name prompt).
fn hotkey(keys: Res<ButtonInput<KeyCode>>, mut screens: ResMut<Screens>) {
    if !keys.just_pressed(KeyCode::F7) || screens.contains(Screen::NamePrompt) {
        return;
    }
    if comms_on_top(&screens) {
        screens.pop();
    } else {
        screens.push(Screen::Comms(CommsTab::Friends));
    }
}

fn spawn_screen(
    screens: Res<Screens>,
    roots: Query<&ScreenRoot>,
    fonts: Res<UiFonts>,
    mut cmds: MessageWriter<SocialCmd>,
    mut commands: Commands,
) {
    let Some(Screen::Comms(tab)) = screens.top() else { return };
    if roots.iter().any(|r| matches!(r.0, Screen::Comms(_))) {
        return;
    }
    let depth = screens.iter().position(|s| matches!(s, Screen::Comms(_))).unwrap_or(0) as i32;
    let fonts = &*fonts;
    commands
        .spawn((
            ScreenRoot(Screen::Comms(tab)),
            GlobalZIndex(100 + depth * 10),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(BG0),
            // A click anywhere stays on this screen.
            Interaction::None,
            bevy::ui::FocusPolicy::Block,
        ))
        .with_children(|r| {
            r.spawn(page_background(50.0, 20.0, [(0x131A24, 0.0), (0x090C11, 60.0), (0x06080B, 100.0)]));
            r.spawn(top_bar(84.0, 28.0)).with_children(|t| {
                t.spawn(fonts.role(TextRole::ScreenTitle, "Comms"));
                t.spawn(Node { column_gap: px(4), align_items: AlignItems::Center, ..default() }).with_children(
                    |tabs| {
                        for (tab, label) in [
                            (CommsTab::Friends, "Friends"),
                            (CommsTab::History, "History"),
                            (CommsTab::Profile, "Profile"),
                        ] {
                            tabs.spawn((TabBtn(tab), Act::Tab(tab), underline_tab(fonts, label)));
                        }
                    },
                );
                t.spawn(spacer());
                t.spawn((LinkLine, fonts.text("", Face::Display, 600, 14.0, TEXT_MID, 0.14)));
                t.spawn(Node { column_gap: px(7), align_items: AlignItems::Center, ..default() }).with_children(|h| {
                    h.spawn(keycap(fonts, "F7", KeyStyle::Ghost, 22.0));
                    h.spawn(fonts.role(TextRole::Hint, "Close"));
                });
                t.spawn((Act::Back, button_with_key(fonts, "Back", "Esc", BtnKind::Normal, BtnSize::M)));
            });
            r.spawn((CommsPane(None), Node { ..abs(Some(48.0), Some(48.0), Some(108.0), Some(36.0)) }));
        });
    cmds.write(SocialCmd::PanelOpened);
}

/// A COMMS panel in another frame (the ship console's FRIENDS and HISTORY tabs): the panels keep themselves current
/// wherever they are.
pub(crate) fn spawn_panel(
    p: &mut ChildSpawnerCommands,
    tab: CommsTab,
    fonts: &UiFonts,
    identity: &super::identity::Identity,
    profile: &crate::user_config::PlayerProfile,
    book: &super::book::FriendsBook,
) {
    match tab {
        CommsTab::Friends => friends::spawn(p, fonts, identity),
        CommsTab::History => history::spawn(p),
        CommsTab::Profile => profile::spawn(p, fonts, identity, profile, book),
    }
}

/// The lobby and the ESC menu get a FRIENDS button (added to their roots as they open, so those screens need not
/// know about friends).
fn inject_buttons(roots: Query<(Entity, &ScreenRoot), Added<ScreenRoot>>, fonts: Res<UiFonts>, mut commands: Commands) {
    for (e, root) in &roots {
        let at = match root.0 {
            // The lobby's top bar, right end.
            Screen::Lobby => abs(None, Some(48.0), Some(30.0), None),
            // The ESC menu, over its match card.
            Screen::Esc => abs(None, Some(96.0), Some(84.0), None),
            _ => continue,
        };
        commands.entity(e).with_children(|r| {
            r.spawn(at).with_children(|b| {
                b.spawn((
                    Act::Open(CommsTab::Friends),
                    button_with_key(&fonts, "Friends", "F7", BtnKind::Normal, BtnSize::S),
                ));
            });
        });
    }
}

/// The frame's buttons: tabs, BACK, and every OPEN (the injected FRIENDS buttons, the toasts' F7).
fn screen_buttons(
    q: Query<(&Interaction, &Act), (Changed<Interaction>, Without<Disabled>)>,
    mut screens: ResMut<Screens>,
    mut cmds: MessageWriter<SocialCmd>,
) {
    for (i, act) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match act {
            Act::Cmd(c) => {
                cmds.write(c.clone());
            }
            Act::Open(tab) => screens.push(Screen::Comms(*tab)),
            Act::Tab(tab) if comms_on_top(&screens) => screens.replace_top(Screen::Comms(*tab)),
            Act::Back if comms_on_top(&screens) => {
                screens.pop();
            }
            _ => {}
        }
    }
}

/// The pane shows the open tab's panel (rebuilt when the tab changes).
#[allow(clippy::too_many_arguments)]
fn fill_pane(
    screens: Res<Screens>,
    mut panes: Query<(Entity, &mut CommsPane)>,
    fonts: Res<UiFonts>,
    identity: Res<super::identity::Identity>,
    profile: Res<crate::user_config::PlayerProfile>,
    book: Res<super::book::FriendsBook>,
    mut commands: Commands,
) {
    let Some(tab) = open_tab(&screens) else { return };
    for (e, mut pane) in &mut panes {
        if pane.0 == Some(tab) {
            continue;
        }
        pane.0 = Some(tab);
        let fonts = &*fonts;
        commands.entity(e).despawn_children().with_children(|p| match tab {
            CommsTab::Friends => friends::spawn(p, fonts, &identity),
            CommsTab::History => history::spawn(p),
            CommsTab::Profile => profile::spawn(p, fonts, &identity, &profile, &book),
        });
    }
}

fn tab_looks(screens: Res<Screens>, mut tabs: Query<(&TabBtn, &mut Active)>) {
    let tab = open_tab(&screens);
    for (t, mut on) in &mut tabs {
        let want = Some(t.0) == tab;
        if on.0 != want {
            on.0 = want;
        }
    }
}

/// "ONLINE · 2 FRIENDS ONLINE", "OFFLINE (PROFILE > ONLINE)", "FRIENDS NETWORK DOWN · RETRYING".
pub(super) fn link_text(social: &Social) -> String {
    match &social.link {
        super::Link::Online => match social.online_count() {
            1 => "ONLINE · 1 FRIEND ONLINE".into(),
            n => format!("ONLINE · {n} FRIENDS ONLINE"),
        },
        super::Link::Off => "OFFLINE · PROFILE > ONLINE".into(),
        super::Link::Failed(_) => "FRIENDS NETWORK DOWN · RETRYING".into(),
        super::Link::Elsewhere(pc) => format!("SIGNED IN ON {pc} · PROFILE"),
    }
}

fn link_line(social: Res<Social>, mut lines: Query<&mut Text, With<LinkLine>>) {
    let want = link_text(&social);
    for mut t in &mut lines {
        if t.0 != want {
            t.0 = want.clone();
        }
    }
}

/// The mouse wheel scrolls the list under the pointer.
fn scroll_lists(
    scroll: Res<AccumulatedMouseScroll>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode, &RelativeCursorPosition), With<Scroll>>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }
    let step = match scroll.unit {
        MouseScrollUnit::Line => 48.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    for (mut pos, node, cursor) in &mut lists {
        if !cursor.cursor_over() {
            continue;
        }
        let max = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
        pos.y = (pos.y - scroll.delta.y * step).clamp(0.0, max);
    }
}

/// The main menu's FRIENDS row: "2 ONLINE · 1 REQUEST · F7".
fn nav_badge(
    social: Res<Social>,
    book: Res<super::book::FriendsBook>,
    rows: Query<&Children, With<FriendsNavRow>>,
    mut texts: Query<&mut Text>,
) {
    let mut parts = Vec::new();
    if social.link == super::Link::Online {
        parts.push(format!("{} online", social.online_count()));
    }
    match book.incoming.len() + social.invites.len() {
        0 => {}
        1 => parts.push("1 new".into()),
        n => parts.push(format!("{n} new")),
    }
    parts.push("F7".into());
    let want = TextRole::NavSmall.case(parts.join(" · "));
    for kids in &rows {
        // The right-hand label is the row's last text.
        let Some(label) = kids.iter().rev().find(|k| texts.contains(*k)) else { continue };
        if let Ok(mut t) = texts.get_mut(label)
            && t.0 != want
        {
            t.0 = want.clone();
        }
    }
}

// ---------------------------------------------------------------------------------------------- shared bits

/// A titled block of a panel. It never shrinks: in a scrolling list, a long list scrolls instead of squashing.
pub(super) fn block(node: Node) -> impl Bundle {
    panel_of(
        PanelKind::Base,
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(18), px(14)),
            row_gap: px(8),
            flex_shrink: 0.0,
            ..node
        },
    )
}

/// A small button that does `act`.
pub(super) fn small(fonts: &UiFonts, label: &str, kind: BtnKind, act: Act) -> impl Bundle {
    (act, button(fonts, label, kind, BtnSize::Xs))
}

/// A status dot.
pub(super) fn dot(color: Color) -> impl Bundle {
    (
        Node { width: px(9), height: px(9), border_radius: BorderRadius::MAX, flex_shrink: 0.0, ..default() },
        BackgroundColor(color),
    )
}

/// One list row: content on the left, buttons on the right.
pub(super) fn row_node() -> Node {
    Node {
        min_height: px(46),
        padding: UiRect::axes(px(10), px(6)),
        column_gap: px(10),
        align_items: AlignItems::Center,
        border: UiRect::bottom(px(1)),
        ..default()
    }
}

/// A list's title with a count: "FRIENDS · 2 ONLINE".
pub(super) fn heading(fonts: &UiFonts, text: impl Into<String>) -> impl Bundle {
    (fonts.role(TextRole::Subtitle, text), Node { margin: UiRect::top(px(4)), ..default() })
}

/// The line under an empty list.
pub(super) fn empty(fonts: &UiFonts, text: &str) -> impl Bundle {
    (fonts.role_color(TextRole::Help, text, TEXT_LOW), Node { padding: UiRect::axes(px(10), px(6)), ..default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_line_says_who_is_online() {
        let mut s = Social::default();
        assert_eq!(link_text(&s), "OFFLINE · PROFILE > ONLINE");
        s.link = super::super::Link::Online;
        assert_eq!(link_text(&s), "ONLINE · 0 FRIENDS ONLINE");
        s.live.insert(
            super::super::identity::PeerKey([1; 32]),
            super::super::Live { status: Some(("WREN".into(), super::super::wire::Activity::Menu)), not_mutual: false },
        );
        assert_eq!(link_text(&s), "ONLINE · 1 FRIEND ONLINE");
    }
}
