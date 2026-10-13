//! The FRIENDS panel: ADD FRIEND by friend code (and our own code to share), friend requests both ways, invites,
//! the friends list with what each friend is doing (JOIN, INVITE, REMOVE, BLOCK), the players of this match (or
//! the last one) to add, and the blocked players.
//!
//! The lists are rebuilt from a [`View`] of the state whenever it changes; the code field is built once.

use super::{Act, block, dot, empty, heading, row_node, scroll_node, small};
use crate::net::{Role, Session};
use crate::social::book::FriendsBook;
use crate::social::history::{MatchHistory, when_text};
use crate::social::identity::{Identity, PeerKey, parse_friend_code, short_code};
use crate::social::{Link, Social, SocialCmd, presence, unix_now};
use crate::ui_kit::*;
use bevy::clipboard::Clipboard;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use lightyear::prelude::Controlled;
use vetf_net::{PlayerInfo, PlayerKey};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (code_actions, refresh).chain().run_if(resource_exists::<UiFonts>));
}

/// The friend code field.
#[derive(Component)]
struct CodeField;

/// The line saying what just happened.
#[derive(Component)]
struct NoteText;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    /// Requests, invites, blocked.
    Left,
    /// Friends, the players to add.
    Right,
}

/// A rebuilt list column and the view it shows.
#[derive(Component)]
struct Lists {
    side: Side,
    shown: Option<View>,
}

/// A text field: an `EditableText` in a `.inp` box (`width` px).
pub(super) fn input(fonts: &UiFonts, width: f32, max_chars: usize, initial: &str) -> impl Bundle {
    let mut ed = EditableText::new(initial);
    ed.allow_newlines = false;
    ed.max_characters = Some(max_chars);
    (
        Node {
            width: px(width),
            height: px(40),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(K35),
        BorderColor::all(STROKE_HI),
        ed,
        fonts.role_font(TextRole::Field),
        TextColor(TextRole::Field.spec().color),
        TextCursorStyle { color: TEAL, ..default() },
    )
}

/// Replace a field's text (caret at the end).
pub(super) fn set_text(ed: &mut EditableText, text: &str) {
    ed.clear();
    ed.editor_mut().set_text(text);
    ed.queue_edit(TextEdit::TextEnd(false));
}

pub(super) fn spawn(p: &mut ChildSpawnerCommands, fonts: &UiFonts, identity: &Identity) {
    p.spawn(Node { width: percent(100), height: percent(100), column_gap: px(24), ..default() }).with_children(
        |cols| {
            cols.spawn(Node {
                width: px(840),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|left| {
                left.spawn(block(Node::default())).with_children(|b| {
                    b.spawn(fonts.role(TextRole::Subtitle, "Add friend"));
                    b.spawn(fonts.role(TextRole::Help, "Paste a friend's code (SLF-…). They get a pop-up to accept."));
                    b.spawn((CodeField, input(fonts, 800.0, 80, "")));
                    b.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(
                        |row| {
                            row.spawn((Act::PasteCode, button(fonts, "Paste", BtnKind::Normal, BtnSize::S)));
                            row.spawn((Act::SendCode, button(fonts, "Send request", BtnKind::Primary, BtnSize::S)));
                            row.spawn(spacer());
                            row.spawn(fonts.micro("Your code"));
                            row.spawn(fonts.text(
                                short_code(&identity.code()),
                                Face::Display,
                                700,
                                17.0,
                                TEXT_HI,
                                0.08,
                            ));
                            row.spawn((Act::CopyCode, button(fonts, "Copy", BtnKind::Normal, BtnSize::Xs)));
                        },
                    );
                    b.spawn((NoteText, fonts.role_color(TextRole::Help, "", TEXT_MID)));
                });
                left.spawn((
                    Lists { side: Side::Left, shown: None },
                    scroll_node(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(16),
                        flex_grow: 1.0,
                        min_height: px(0),
                        ..default()
                    }),
                ));
            });
            cols.spawn((
                Lists { side: Side::Right, shown: None },
                scroll_node(Node {
                    flex_grow: 1.0,
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(16),
                    ..default()
                }),
            ));
        },
    );
}

// ---------------------------------------------------------------------------------------------- the view

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dot {
    InGame,
    Menu,
    Offline,
    NotMutual,
}

#[derive(Debug, Clone, PartialEq)]
struct FriendRow {
    key: PeerKey,
    name: String,
    line: String,
    dot: Dot,
    join: bool,
    joining: bool,
    invite: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct PlayerRow {
    key: PeerKey,
    name: String,
    line: String,
    /// ADD shows; else this tag ("FRIEND", "REQUEST SENT", "BLOCKED").
    tag: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct View {
    incoming: Vec<(PeerKey, String)>,
    outgoing: Vec<(PeerKey, String, bool)>,
    invites: Vec<(PeerKey, String, String)>,
    friends: Vec<FriendRow>,
    online: usize,
    players_title: String,
    players: Vec<PlayerRow>,
    blocked: Vec<(PeerKey, String)>,
}

/// A player we were with, as a row with ADD (or why not).
fn player_row(book: &FriendsBook, me: PeerKey, key: PeerKey, name: &str, line: String) -> Option<PlayerRow> {
    if key == me {
        return None;
    }
    let tag = if book.is_friend(key) {
        Some("FRIEND")
    } else if book.has_outgoing(key) {
        Some("REQUEST SENT")
    } else if book.is_blocked(key) {
        Some("BLOCKED")
    } else {
        None
    };
    Some(PlayerRow { key, name: name.to_string(), line, tag })
}

#[allow(clippy::too_many_arguments)]
fn view(
    book: &FriendsBook,
    social: &Social,
    session: &Session,
    here: &[(String, Option<PeerKey>, bool, bool)],
    history: &MatchHistory,
    me: PeerKey,
    now: u64,
) -> View {
    let online_link = social.link == Link::Online;
    let in_game = session.role != Role::Offline;
    let mut friends: Vec<FriendRow> = book
        .friends
        .iter()
        .map(|f| {
            let live = social.live.get(&f.key);
            let status = live.and_then(|l| l.status.as_ref());
            let not_mutual = live.is_some_and(|l| l.not_mutual);
            let (dot, line) = match status {
                Some((_, a)) if a.room().is_some() => (Dot::InGame, presence::activity_line(a)),
                Some((_, a)) => (Dot::Menu, presence::activity_line(a)),
                None if not_mutual => (Dot::NotMutual, "Not friends on their side (removed you?)".into()),
                None if !f.told => (Dot::Offline, "Telling them you accepted…".into()),
                None if !online_link => (Dot::Offline, "—".into()),
                None => (Dot::Offline, "Offline".into()),
            };
            let joinable = status.and_then(|(_, a)| a.room()).is_some_and(|r| r.joinable);
            FriendRow {
                key: f.key,
                name: f.name.clone(),
                line,
                dot,
                join: joinable && online_link && session.role != Role::Host,
                joining: social.joining() == Some(f.key),
                invite: in_game && status.is_some() && online_link,
            }
        })
        .collect();
    friends.sort_by(|a, b| a.dot.cmp(&b.dot).then_with(|| a.name.cmp(&b.name)));
    let online = friends.iter().filter(|f| matches!(f.dot, Dot::InGame | Dot::Menu)).count();
    // The players of this match, or else of the last match in the history.
    let (players_title, players) = if in_game && here.iter().any(|h| !h.2) {
        let rows = here
            .iter()
            .filter(|(_, _, me_row, bot)| !me_row && !bot)
            .filter_map(|(name, key, ..)| match key {
                Some(k) => player_row(book, me, *k, name, "In this match".into()),
                None => None,
            })
            .collect();
        ("In this match".to_string(), rows)
    } else if let Some(last) = history.records.first() {
        let title =
            format!("Last match · {} · {}", crate::showhome_v3::map_title(&last.map), when_text(last.ended_at, now));
        let rows = last
            .addable()
            .filter_map(|p| {
                let line = format!("{} / {} / {}", p.kills, p.deaths, p.assists);
                player_row(book, me, p.key?, &p.name, line)
            })
            .collect();
        (title, rows)
    } else {
        ("Recent players".to_string(), Vec::new())
    };
    View {
        incoming: book.incoming.iter().rev().map(|p| (p.key, p.name.clone())).collect(),
        outgoing: book.outgoing.iter().rev().map(|p| (p.key, p.name.clone(), p.delivered)).collect(),
        invites: social
            .invites
            .iter()
            .rev()
            .map(|i| {
                let line = presence::activity_line(&crate::social::wire::Activity::Lobby { room: i.room.clone() });
                (i.from, i.name.clone(), line.replacen("In lobby · ", "", 1))
            })
            .collect(),
        friends,
        online,
        players_title,
        players,
        blocked: book.blocked.iter().map(|b| (b.key, b.name.clone())).collect(),
    }
}

fn shown_name(name: &str, key: PeerKey) -> String {
    if name.is_empty() { short_code(&key.code()) } else { name.to_string() }
}

// ---------------------------------------------------------------------------------------------- systems

/// SEND REQUEST (or Enter in the field), PASTE and COPY.
#[allow(clippy::too_many_arguments)]
fn code_actions(
    q: Query<(&Interaction, &Act), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    mut fields: Query<(Entity, &mut EditableText), With<CodeField>>,
    clipboard: Option<ResMut<Clipboard>>,
    identity: Res<Identity>,
    mut social: ResMut<Social>,
    mut cmds: MessageWriter<SocialCmd>,
) {
    let mut clipboard = clipboard;
    let mut acts: Vec<Act> = q.iter().filter(|(i, _)| **i == Interaction::Pressed).map(|(_, a)| a.clone()).collect();
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    if enter && fields.iter().any(|(e, _)| focus.get() == Some(e)) {
        acts.push(Act::SendCode);
    }
    for act in acts {
        match act {
            Act::SendCode => {
                let Some((_, mut ed)) = fields.iter_mut().next() else { continue };
                let text = ed.value().to_string();
                if parse_friend_code(&text).is_some() {
                    set_text(&mut ed, "");
                }
                cmds.write(SocialCmd::AddCode(text));
            }
            Act::PasteCode => {
                let Some(cb) = clipboard.as_deref_mut() else { continue };
                let Some(Ok(text)) = cb.fetch_text().poll_result() else { continue };
                if let Some((_, mut ed)) = fields.iter_mut().next() {
                    set_text(&mut ed, text.trim());
                }
            }
            Act::CopyCode => {
                let Some(cb) = clipboard.as_deref_mut() else { continue };
                match cb.set_text(identity.code()) {
                    Ok(()) => social.say("Your friend code is on the clipboard: send it to a friend."),
                    Err(e) => social.say(format!("Cannot copy: {e}")),
                }
            }
            _ => {}
        }
    }
}

/// Rebuild the lists when what they show changed; keep the note line current.
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut lists: Query<(Entity, &mut Lists)>,
    mut notes: Query<&mut Text, With<NoteText>>,
    social: Res<Social>,
    book: Res<FriendsBook>,
    session: Res<Session>,
    history: Res<MatchHistory>,
    identity: Res<Identity>,
    players: Query<(&PlayerInfo, Option<&PlayerKey>, Has<Controlled>)>,
    fonts: Res<UiFonts>,
    mut commands: Commands,
) {
    if lists.is_empty() {
        return;
    }
    let note = social.note.clone().unwrap_or_default();
    for mut t in &mut notes {
        if t.0 != note {
            t.0 = note.clone();
        }
    }
    let here: Vec<(String, Option<PeerKey>, bool, bool)> =
        players.iter().map(|(i, k, me)| (i.name.clone(), k.map(|k| PeerKey(k.0)), me, i.bot)).collect();
    let v = view(&book, &social, &session, &here, &history, identity.key(), unix_now());
    let fonts = &*fonts;
    for (e, mut l) in &mut lists {
        if l.shown.as_ref() == Some(&v) {
            continue;
        }
        l.shown = Some(v.clone());
        let side = l.side;
        commands.entity(e).despawn_children().with_children(|c| match side {
            Side::Left => left_lists(c, fonts, &v),
            Side::Right => right_lists(c, fonts, &v),
        });
    }
}

fn left_lists(c: &mut ChildSpawnerCommands, fonts: &UiFonts, v: &View) {
    c.spawn(block(Node::default())).with_children(|b| {
        b.spawn(heading(fonts, format!("Friend requests · {}", v.incoming.len())));
        if v.incoming.is_empty() && v.outgoing.is_empty() {
            b.spawn(empty(fonts, "No requests. Share your code, or ADD a player you met."));
        }
        for (key, name) in &v.incoming {
            b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                r.spawn(dot(TEAL));
                two_lines(r, fonts, &shown_name(name, *key), &with_id("Wants to be friends", *key));
                r.spawn(spacer());
                r.spawn(small(fonts, "Accept", BtnKind::Ally, Act::Cmd(SocialCmd::Accept(*key))));
                r.spawn(small(fonts, "Decline", BtnKind::Normal, Act::Cmd(SocialCmd::Decline(*key))));
                let block = SocialCmd::Block { key: *key, name: name.clone() };
                r.spawn(small(fonts, "Block", BtnKind::Danger, Act::Cmd(block)));
            });
        }
        for (key, name, delivered) in &v.outgoing {
            let line = if *delivered { "Request delivered · waiting for them" } else { "Sent when they are online" };
            b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                r.spawn(dot(TEXT_LOW));
                two_lines(r, fonts, &shown_name(name, *key), &with_id(line, *key));
                r.spawn(spacer());
                r.spawn(small(fonts, "Cancel", BtnKind::Normal, Act::Cmd(SocialCmd::Cancel(*key))));
            });
        }
    });
    if !v.invites.is_empty() {
        c.spawn(block(Node::default())).with_children(|b| {
            b.spawn(heading(fonts, "Invites"));
            for (key, name, line) in &v.invites {
                b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                    r.spawn(dot(ALLY));
                    two_lines(r, fonts, &format!("{name} invites you"), line);
                    r.spawn(spacer());
                    r.spawn(small(fonts, "Join", BtnKind::Primary, Act::Cmd(SocialCmd::JoinInvite(*key))));
                    r.spawn(small(fonts, "Dismiss", BtnKind::Normal, Act::Cmd(SocialCmd::DismissInvite(*key))));
                });
            }
        });
    }
    if !v.blocked.is_empty() {
        c.spawn(block(Node::default())).with_children(|b| {
            b.spawn(heading(fonts, format!("Blocked · {}", v.blocked.len())));
            for (key, name) in &v.blocked {
                b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                    r.spawn(dot(ENEMY));
                    two_lines(r, fonts, &shown_name(name, *key), &with_id("Gets no answers from your game", *key));
                    r.spawn(spacer());
                    r.spawn(small(fonts, "Unblock", BtnKind::Normal, Act::Cmd(SocialCmd::Unblock(*key))));
                });
            }
        });
    }
}

fn right_lists(c: &mut ChildSpawnerCommands, fonts: &UiFonts, v: &View) {
    c.spawn(block(Node::default())).with_children(|b| {
        b.spawn(heading(fonts, format!("Friends · {} online", v.online)));
        if v.friends.is_empty() {
            b.spawn(empty(fonts, "No friends yet. Add one with their code, or from a match (below and in HISTORY)."));
        }
        for f in &v.friends {
            b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                r.spawn(dot(match f.dot {
                    Dot::InGame => ALLY,
                    Dot::Menu => TEAL,
                    Dot::Offline => W20,
                    Dot::NotMutual => WARN,
                }));
                two_lines(r, fonts, &f.name, &with_id(&f.line, f.key));
                r.spawn(spacer());
                if f.joining {
                    r.spawn((button(fonts, "Joining…", BtnKind::Primary, BtnSize::Xs), Disabled));
                } else if f.join {
                    r.spawn(small(fonts, "Join", BtnKind::Primary, Act::Cmd(SocialCmd::Join(f.key))));
                }
                if f.invite {
                    r.spawn(small(fonts, "Invite", BtnKind::Normal, Act::Cmd(SocialCmd::Invite(f.key))));
                }
                r.spawn(small(fonts, "Remove", BtnKind::Normal, Act::Cmd(SocialCmd::Remove(f.key))));
                let block = SocialCmd::Block { key: f.key, name: f.name.clone() };
                r.spawn(small(fonts, "Block", BtnKind::Danger, Act::Cmd(block)));
            });
        }
    });
    c.spawn(block(Node::default())).with_children(|b| {
        b.spawn(heading(fonts, v.players_title.clone()));
        if v.players.is_empty() {
            b.spawn(empty(fonts, "Players you play with show here, to add as friends."));
        }
        for p in &v.players {
            b.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                two_lines(r, fonts, &p.name, &with_id(&p.line, p.key));
                r.spawn(spacer());
                match p.tag {
                    Some(tag) => {
                        r.spawn(fonts.role_color(TextRole::Micro, tag, TEXT_MID));
                    }
                    None => {
                        let add = SocialCmd::Add { key: p.key, name: p.name.clone() };
                        r.spawn(small(fonts, "Add friend", BtnKind::Normal, Act::Cmd(add)));
                    }
                }
            });
        }
    });
}

/// A status line with the player's short ID, so two players with the same name can be told apart (names are not
/// unique and can change; the ID never does).
fn with_id(line: &str, key: PeerKey) -> String {
    format!("{line} · {}", short_code(&key.code()))
}

/// A name over a status line.
pub(super) fn two_lines(r: &mut ChildSpawnerCommands, fonts: &UiFonts, name: &str, line: &str) {
    r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2), min_width: px(0), ..default() })
        .with_children(|t| {
            t.spawn(fonts.role(TextRole::ListName, name.to_string()));
            t.spawn(fonts.role_color(TextRole::CardLine, line.to_string(), TEXT_MID));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::wire::{Activity, Room};
    use crate::social::{Live, data::SocialData};

    fn k(n: u8) -> PeerKey {
        PeerKey([n; 32])
    }

    /// The panel's view: online friends first, JOIN only on a joinable game (never while hosting), INVITE only
    /// from a game to an online friend, and the match's players with ADD unless they are friends already.
    #[test]
    fn the_friends_view_orders_and_offers_the_right_buttons() {
        let l = SocialData::embedded().friends;
        let mut book = FriendsBook::default();
        for (n, name) in [(1, "ZED"), (2, "ASH"), (3, "LARK")] {
            book.ask(k(0), k(n), "", 1, &l);
            book.accepted_by(k(n), name, 2);
        }
        let mut social = Social { link: Link::Online, ..Default::default() };
        let room = Room { mode: "tdm".into(), map: "showhome".into(), players: 3, max: 10, joinable: true };
        social.live.insert(k(1), Live { status: Some(("ZED".into(), Activity::Lobby { room })), not_mutual: false });
        social.live.insert(k(3), Live { status: Some(("LARK".into(), Activity::Menu)), not_mutual: false });
        let mut session = Session::default();
        let v = view(&book, &social, &session, &[], &MatchHistory::default(), k(0), 0);
        assert_eq!(v.friends.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["ZED", "LARK", "ASH"]);
        assert_eq!(v.online, 2);
        assert!(v.friends[0].join && !v.friends[1].join, "only a friend in a joinable game");
        assert!(v.friends.iter().all(|f| !f.invite), "nothing to invite to from the menu");
        session.role = Role::Host;
        let here = vec![
            ("ME".to_string(), Some(k(0)), true, false),
            ("ZED".to_string(), Some(k(1)), false, false),
            ("NEW".to_string(), Some(k(9)), false, false),
            ("BOT 1".to_string(), None, false, true),
        ];
        let v = view(&book, &social, &session, &here, &MatchHistory::default(), k(0), 0);
        assert!(!v.friends[0].join, "a host stops hosting before joining someone");
        assert!(v.friends[0].invite && v.friends[1].invite && !v.friends[2].invite, "online friends only");
        assert_eq!(
            v.players.iter().map(|p| (p.name.as_str(), p.tag)).collect::<Vec<_>>(),
            [("ZED", Some("FRIEND")), ("NEW", None)]
        );
    }
}
