//! "Join a friend" (DIRECTION_LOG 84): the invite or the address on the navy side with JOIN under it, the games you
//! were in last on the picture. An invite is only the host's address (no relay), so both tabs take the same input.

use super::field::{self, Field, FieldEditor, FieldId, FieldSpec};
use super::front::{BODY_TEXT, FrontArt, MID_TEXT, PAPER_TEXT, SIDE, Underlined, copy_text, text_button, title};
use super::over::{self, FIELD_LINE, LEFT_W, OverArt, RIGHT_W, RIGHT_X};
use super::{Click, Ctx, Focus, FocusRing, FocusTarget, JoinItem, JoinTab, MenuAction, MenuState, Sub, copy, ring};
use crate::AppState;
use crate::config::Data;
use crate::net::{NetRequest, Session};
use crate::screens::Screens;
use crate::ui_kit::*;
use crate::user_config::{RecentServer, RecentServers};
use bevy::clipboard::Clipboard;
use bevy::prelude::*;
use bevy::text::EditableText;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, visuals.run_if(in_state(AppState::MainMenu)));
}

/// RECENT shows this many games.
pub(super) const RECENT_ROWS: usize = 3;

pub(super) fn visible_rows(recent: &RecentServers) -> usize {
    recent.servers.len().min(RECENT_ROWS)
}

/// Keyboard order: tabs, field, PASTE, JOIN, rows.
pub(super) fn order(rows: usize) -> Vec<JoinItem> {
    let mut v = vec![JoinItem::Tabs, JoinItem::Input, JoinItem::Paste, JoinItem::Join];
    v.extend((0..rows).map(JoinItem::Row));
    v
}

pub(super) fn step(item: JoinItem, delta: i32, rows: usize) -> JoinItem {
    let o = order(rows);
    let i = o.iter().position(|j| *j == item).unwrap_or(0) as i32;
    o[(i + delta).rem_euclid(o.len() as i32) as usize]
}

/// Characters a code or an address may use.
fn join_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | ':' | ' ')
}

/// How the field draws a value: a whole SL1 invite short ("SL1-3A38…DC49"), anything else as typed.
pub(super) fn invite_display(value: &str) -> Option<String> {
    crate::iroh_transport::parse_invite(value).map(|_| crate::invite::short_invite(value))
}

/// What PASTE puts in the field: trimmed, upper case on the code tab.
pub(super) fn pasted(text: &str, tab: JoinTab) -> String {
    let t = text.trim();
    if tab == JoinTab::Code { t.to_uppercase() } else { t.to_string() }
}

#[derive(Component, Debug, Clone, Copy)]
pub(super) struct TabBtn(JoinTab);

/// A tab's body.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Block(JoinTab);

/// A tab's help line (replaced by the error while there is one).
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct BlockHelp(JoinTab);

#[derive(Component, Debug, Clone, Copy)]
pub(super) struct RecentRow(usize);

pub(super) fn spawn_page(
    r: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    (front, art): (&FrontArt, &OverArt),
    recent: &RecentServers,
    state: &MenuState,
) {
    let fonts = ctx.fonts;
    over::spawn(r, fonts, art, state, Sub::Join, "Join a friend", |p| {
        p.spawn(over::column(SIDE, 262.0, 700.0)).with_children(|c| {
            let tabs = Focus::Join(JoinItem::Tabs);
            c.spawn((FocusRing(tabs), ring(), Node { column_gap: px(36), ..default() })).with_children(|t| {
                for (tab, label) in [(JoinTab::Code, "Invite"), (JoinTab::Ip, "Address")] {
                    t.spawn((
                        Button,
                        TabBtn(tab),
                        Click(MenuAction::Tab(tab)),
                        FocusTarget(tabs),
                        Underlined::JoinTab,
                        Active(state.tab == tab),
                        Looks::ink(MID_TEXT, PAPER_TEXT, PAPER_TEXT),
                        Node {
                            height: px(46),
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(px(3)),
                            ..default()
                        },
                        children![(fonts.text(label, Face::Body, 600, 28.0, MID_TEXT, 0.0), Ink)],
                    ));
                }
            });
            for tab in JoinTab::ALL {
                block(c, ctx, tab, state);
            }
        });
        let join = Focus::Join(JoinItem::Join);
        over::foot(p, fonts, front, "Join", MenuAction::JoinLobby, join, ());
        p.spawn(over::column(RIGHT_X, 262.0, RIGHT_W)).with_children(|c| {
            c.spawn((
                title(fonts, "Played with lately", 44.0, 1.0, 0.0, PAPER_TEXT),
                Node { margin: UiRect::bottom(px(14)), ..default() },
            ));
            let now = unix_now();
            for (i, s) in recent.servers.iter().take(RECENT_ROWS).enumerate() {
                recent_row(c, fonts, i, s, now);
            }
            if recent.servers.is_empty() {
                c.spawn(copy_text(fonts, copy::RECENT_EMPTY, 24.0, MID_TEXT, RIGHT_W, false, 0.0));
            }
        });
    });
}

/// A tab's field with PASTE, and its help.
fn block(c: &mut ChildSpawnerCommands, ctx: &Ctx, tab: JoinTab, state: &MenuState) {
    let fonts = ctx.fonts;
    let (label, placeholder, em) = match tab {
        JoinTab::Code => (copy::CODE_LABEL, copy::CODE_PLACEHOLDER, 0.08),
        JoinTab::Ip => (copy::IP_LABEL, copy::IP_PLACEHOLDER, 0.04),
    };
    c.spawn((
        Block(tab),
        Node {
            display: if state.tab == tab { Display::Flex } else { Display::None },
            flex_direction: FlexDirection::Column,
            ..default()
        },
    ))
    .with_children(|b| {
        b.spawn(over::label(fonts, label, 44.0));
        let spec = FieldSpec {
            id: tab.field(),
            role: TextRole::CodeXl,
            em: Some(em),
            tnum: true,
            placeholder: placeholder.to_string(),
            max_chars: 80,
            filter: Some(join_char),
            initial: String::new(),
            // A pasted invite is 68 characters: show it short (it is never typed by hand).
            display: Some(invite_display),
        };
        field::spawn_field(b, fonts, spec, over::field_line(LEFT_W + 60.0, 64.0), |f| {
            f.spawn(spacer());
            let paste = Focus::Join(JoinItem::Paste);
            f.spawn(text_button(fonts, "Paste", 23.0, PAPER_TEXT, MenuAction::Paste, paste));
        });
        b.spawn((BlockHelp(tab), over::help(fonts, &help_text(tab, ctx.data), LEFT_W + 20.0, 3.0)));
    });
}

fn help_text(tab: JoinTab, data: &Data) -> String {
    match tab {
        JoinTab::Code => copy::CODE_HELP.to_string(),
        JoinTab::Ip => copy::ip_help(data.net.port),
    }
}

pub(super) fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

fn recent_row(list: &mut ChildSpawnerCommands, fonts: &UiFonts, i: usize, s: &RecentServer, now: u64) {
    let focus = Focus::Join(JoinItem::Row(i));
    let line = copy::recent_subline(&s.map, s.mode, &s.address, s.by_ip, s.last_joined, now);
    list.spawn((
        Button,
        Looks::ink(BODY_TEXT, PAPER_TEXT, PAPER_TEXT),
        Active(false),
        Underlined::Choice,
        RecentRow(i),
        Click(MenuAction::PickRecent(i)),
        FocusTarget(focus),
        FocusRing(focus),
        ring(),
        Node {
            flex_direction: FlexDirection::Column,
            align_self: AlignSelf::FlexStart,
            padding: UiRect::vertical(px(12)),
            border: UiRect::bottom(px(3)),
            overflow: Overflow::clip(),
            max_width: percent(100),
            ..default()
        },
    ))
    .with_children(|row| {
        row.spawn((fonts.text(s.name.clone(), Face::Body, 600, 28.0, BODY_TEXT, 0.0), Ink, TextLayout::no_wrap()));
        row.spawn((fonts.text(line, Face::Body, 500, 19.0, MID_TEXT, 0.0), TextLayout::no_wrap()));
    });
}

/// JOIN LOBBY, PASTE, tabs and recent rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn actions(
    mut actions: MessageReader<MenuAction>,
    mut state: ResMut<MenuState>,
    mut session: ResMut<Session>,
    mut requests: MessageWriter<NetRequest>,
    mut editors: Query<(&FieldEditor, &mut EditableText)>,
    recent: Res<RecentServers>,
    clipboard: Option<ResMut<Clipboard>>,
) {
    let mut clipboard = clipboard;
    for action in actions.read() {
        match *action {
            MenuAction::Tab(tab) => {
                state.tab = tab;
                state.focus = Focus::Join(JoinItem::Input);
            }
            MenuAction::JoinLobby => {
                let id = state.tab.field();
                let text =
                    editors.iter().find(|(f, _)| f.0 == id).map(|(_, e)| e.value().to_string()).unwrap_or_default();
                if text.trim().is_empty() {
                    session.status = Some(copy::EMPTY_JOIN.into());
                    session.host_error = false;
                } else {
                    requests.write(NetRequest::Join { address: text.trim().to_string() });
                }
            }
            MenuAction::Paste => {
                let Some(cb) = clipboard.as_deref_mut() else { continue };
                let Some(Ok(text)) = cb.fetch_text().poll_result() else { continue };
                if text.trim().is_empty() {
                    continue;
                }
                // An invite pasted on DIRECT IP belongs on the invite tab.
                if crate::iroh_transport::parse_invite(&text).is_some() {
                    state.tab = JoinTab::Code;
                }
                let id = state.tab.field();
                let text = pasted(&text, state.tab);
                for (f, mut ed) in &mut editors {
                    if f.0 == id {
                        field::set_value(&mut ed, &text);
                    }
                }
                state.focus = Focus::Join(JoinItem::Input);
            }
            MenuAction::PickRecent(i) => {
                let Some(s) = recent.servers.get(i) else { continue };
                state.tab = if s.by_ip { JoinTab::Ip } else { JoinTab::Code };
                let id = if s.by_ip { FieldId::JoinIp } else { FieldId::JoinCode };
                for (f, mut ed) in &mut editors {
                    if f.0 == id {
                        field::set_value(&mut ed, &s.address);
                    }
                }
                state.selected_recent = Some(i);
                state.focus = Focus::Join(JoinItem::Join);
            }
            MenuAction::JoinRecent(i) => {
                if let Some(s) = recent.servers.get(i) {
                    requests.write(NetRequest::Join { address: s.address.clone() });
                }
            }
            _ => {}
        }
    }
}

/// ←/→ switch tabs while the tab row has focus.
pub(super) fn keys(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<MenuState>, screens: Res<Screens>) {
    if !screens.is_empty() || state.focus != Focus::Join(JoinItem::Tabs) {
        return;
    }
    let delta = if keys.just_pressed(KeyCode::ArrowRight) {
        1
    } else if keys.just_pressed(KeyCode::ArrowLeft) {
        -1
    } else {
        return;
    };
    let i = JoinTab::ALL.iter().position(|t| *t == state.tab).unwrap_or(0) as i32;
    let tab = JoinTab::ALL[(i + delta).clamp(0, JoinTab::ALL.len() as i32 - 1) as usize];
    if state.tab != tab {
        state.tab = tab;
    }
    state.focus_visible = true;
}

#[allow(clippy::type_complexity)]
fn visuals(
    state: Res<MenuState>,
    mut session: ResMut<Session>,
    mut tabs: Query<(&TabBtn, &mut Active), Without<RecentRow>>,
    mut blocks: Query<(&Block, &mut Node)>,
    mut rows: Query<(&RecentRow, &mut Active), Without<TabBtn>>,
    mut fields: Query<(&Field, &mut BorderColor)>,
    mut helps: Query<(&BlockHelp, &mut Text, &mut TextColor)>,
    data: Res<Data>,
) {
    // Typing clears a join error and brings the help back.
    if fields.iter().any(|(f, _)| f.edited && matches!(f.id, FieldId::JoinCode | FieldId::JoinIp))
        && session.status.is_some()
        && !session.host_error
    {
        session.status = None;
    }
    let error = session.status.as_deref().filter(|_| !session.host_error);
    for (f, mut border) in &mut fields {
        if matches!(f.id, FieldId::JoinCode | FieldId::JoinIp) {
            let bad = error.is_some() && f.id == state.tab.field();
            border.set_if_neq(BorderColor::all(if bad { BAD } else { FIELD_LINE }));
        }
    }
    for (h, mut t, mut c) in &mut helps {
        let (copy, color) = match error {
            Some(e) if h.0 == state.tab => (e.to_string(), BAD),
            _ => (help_text(h.0, &data), MID_TEXT),
        };
        if t.0 != copy {
            t.0 = copy;
            c.0 = color;
        }
    }
    for (t, mut on) in &mut tabs {
        on.set_if_neq(Active(t.0 == state.tab));
    }
    for (b, mut node) in &mut blocks {
        let want = if b.0 == state.tab { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (r, mut on) in &mut rows {
        let want = state.selected_recent == Some(r.0) || state.focus == Focus::Join(JoinItem::Row(r.0));
        on.set_if_neq(Active(want));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_focus_order() {
        assert_eq!(order(2).len(), 6);
        assert_eq!(step(JoinItem::Join, 1, 2), JoinItem::Row(0));
        assert_eq!(step(JoinItem::Row(1), 1, 2), JoinItem::Tabs, "wraps");
        assert_eq!(step(JoinItem::Tabs, -1, 0), JoinItem::Join);
        let r = RecentServers { servers: vec![RecentServer::default(); 5] };
        assert_eq!(visible_rows(&r), RECENT_ROWS);
    }

    #[test]
    fn paste_trims_and_upper_cases_codes() {
        assert_eq!(pasted("  6000-105e-pc\n", JoinTab::Code), "6000-105E-PC");
        assert_eq!(pasted(" 192.168.1.20:47820 ", JoinTab::Ip), "192.168.1.20:47820");
        assert!("6000-105E-PC".chars().all(join_char) && "10.0.0.2:47820".chars().all(join_char));
        assert!(!join_char('/'));
    }

    #[test]
    fn a_pasted_invite_shows_short() {
        let invite = crate::iroh_transport::invite(iroh::SecretKey::from_bytes(&[0x3A; 32]).public());
        assert!(invite.chars().all(join_char), "an invite can be pasted into the field");
        let shown = invite_display(&pasted(&invite.to_lowercase(), JoinTab::Code)).unwrap();
        assert_eq!(shown, crate::invite::short_invite(&invite));
        assert_eq!(invite_display("6000-105E-PC"), None, "codes and addresses show as typed");
        assert_eq!(invite_display(&invite[..20]), None, "half an invite too");
    }
}
