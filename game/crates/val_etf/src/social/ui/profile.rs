//! The PROFILE panel: the callsign (edit and SAVE, the same `profile.ron` the main menu's EDIT NAME writes), the
//! friend code to share, ONLINE (the presence endpoint on or off), what is shared with whom, the ACCOUNT (where it is
//! signed in, SIGN IN HERE after a sign-in on another PC; DIRECTION_LOG 39), and a summary of the match history.

use super::friends::{input, set_text};
use super::{Act, block, heading};
use crate::net::{Role, Session};
use crate::social::account::{Account, status_text};
use crate::social::book::FriendsBook;
use crate::social::history::MatchHistory;
use crate::social::identity::{Identity, short_code};
use crate::social::{Link, Social, SocialCmd};
use crate::ui_kit::*;
use crate::user_config::PlayerProfile;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextFilter};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (save_name, online_switch, refresh).chain().run_if(resource_exists::<UiFonts>));
}

#[derive(Component)]
struct NameField;

#[derive(Component)]
struct NameNote;

#[derive(Component)]
struct OnlineSwitch;

#[derive(Component)]
struct LinkNote;

#[derive(Component)]
struct AccountNote;

/// SIGN IN HERE's row: shown only while another PC has the account.
#[derive(Component)]
struct SignInHereRow;

#[derive(Component)]
struct Record {
    shown: Option<Vec<(String, String)>>,
}

pub(super) fn spawn(
    p: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    identity: &Identity,
    profile: &PlayerProfile,
    book: &FriendsBook,
) {
    p.spawn(Node { width: percent(100), height: percent(100), column_gap: px(24), ..default() }).with_children(
        |cols| {
            cols.spawn(Node {
                width: px(840),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|left| {
                left.spawn(block(Node::default())).with_children(|b| {
                    b.spawn(heading(fonts, "Callsign"));
                    b.spawn(fonts.role(
                        TextRole::Help,
                        "The name other players see in lobbies, the kill feed and their friends list.",
                    ));
                    b.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(
                        |row| {
                            row.spawn((
                                NameField,
                                input(fonts, 420.0, PlayerProfile::MAX_NAME, &profile.name),
                                EditableTextFilter::new(PlayerProfile::name_char_ok),
                            ));
                            row.spawn((Act::SaveName, button(fonts, "Save", BtnKind::Primary, BtnSize::S)));
                        },
                    );
                    b.spawn((NameNote, fonts.role_color(TextRole::Help, "", TEXT_MID)));
                });
                left.spawn(block(Node::default())).with_children(|b| {
                    b.spawn(heading(fonts, "Friend code"));
                    b.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(
                        |row| {
                            row.spawn(fonts.role(TextRole::CodeM, short_code(&identity.code())));
                            row.spawn((Act::CopyCode, button(fonts, "Copy code", BtnKind::Normal, BtnSize::S)));
                        },
                    );
                    b.spawn(fonts.role_color(TextRole::Note, identity.code(), TEXT_LOW));
                    b.spawn(fonts.role(
                        TextRole::Help,
                        "Your player ID, the same every launch. Friends paste it in FRIENDS > ADD FRIEND.",
                    ));
                });
                left.spawn(block(Node::default())).with_children(|b| {
                    b.spawn(heading(fonts, "Online"));
                    b.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(
                        |row| {
                            row.spawn((OnlineSwitch, switch(book.online)));
                            row.spawn(
                                fonts
                                    .role(TextRole::RowLabel, "Friends see you, and can send you requests and invites"),
                            );
                        },
                    );
                    b.spawn((LinkNote, fonts.role_color(TextRole::Help, "", TEXT_MID)));
                    b.spawn(fonts.role(
                        TextRole::Note,
                        "What is shared: only friends see your name and what you are doing. Your name and ID go to the \
                         players you add or play with, never to anyone else. To be reachable, your ID (never your \
                         name) is published to the n0 discovery service, as a game invite is. Off: the game does not \
                         contact the friends network at all.",
                    ));
                });
            });
            cols.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(16), flex_grow: 1.0, ..default() })
                .with_children(|right| {
                    right.spawn(block(Node::default())).with_children(|b| {
                        b.spawn(heading(fonts, "Account"));
                        b.spawn((AccountNote, fonts.role_color(TextRole::Help, "", TEXT_MID)));
                        b.spawn((
                            SignInHereRow,
                            Node { display: Display::None, column_gap: px(10), align_items: AlignItems::Center, ..default() },
                        ))
                        .with_children(|row| {
                            let act = Act::Cmd(SocialCmd::SignInHere);
                            row.spawn((act, button(fonts, "Sign in here", BtnKind::Primary, BtnSize::S)));
                        });
                        b.spawn(fonts.role(
                            TextRole::Note,
                            "Your data, backups, moving your account to another PC and deleting it: open the SHARD/LINE \
                             launcher > ACCOUNT. Your player ID stays the same on every PC; only one PC is signed in at a \
                             time (the newest sign-in wins).",
                        ));
                    });
                    right.spawn((Record { shown: None }, block(Node { flex_grow: 1.0, ..default() })));
                });
        },
    );
}

/// SAVE (or Enter in the field): the same rules and file as the main menu's EDIT NAME.
#[allow(clippy::too_many_arguments)]
fn save_name(
    q: Query<(&Interaction, &Act), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    mut fields: Query<(Entity, &mut EditableText), With<NameField>>,
    mut notes: Query<&mut Text, With<NameNote>>,
    mut profile: ResMut<PlayerProfile>,
    mut session: ResMut<Session>,
) {
    let pressed = q.iter().any(|(i, a)| *i == Interaction::Pressed && *a == Act::SaveName);
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        && fields.iter().any(|(e, _)| focus.get() == Some(e));
    if !(pressed || enter) {
        return;
    }
    let Some((_, mut ed)) = fields.iter_mut().next() else { return };
    let typed = ed.value().to_string();
    let note = match crate::first_run::validate_name(&typed) {
        Ok(name) => {
            set_text(&mut ed, &name);
            session.local_name.clone_from(&name);
            profile.name = name;
            match crate::user_config::save(PlayerProfile::FILE, &*profile) {
                Err(e) => format!("Not saved: {e}"),
                Ok(()) if session.role != Role::Offline => "Saved. Players see it from your next game.".into(),
                Ok(()) => "Saved.".into(),
            }
        }
        Err(e) => e.message(),
    };
    for mut t in &mut notes {
        t.0.clone_from(&note);
    }
}

/// ONLINE switched: the endpoint starts or stops (`social::run_service`).
fn online_switch(switches: Query<&Switch, (With<OnlineSwitch>, Changed<Switch>)>, mut cmds: MessageWriter<SocialCmd>) {
    for s in &switches {
        cmds.write(SocialCmd::SetOnline(s.0));
    }
}

fn link_note(social: &Social, book: &FriendsBook) -> String {
    match (&social.link, book.online) {
        (Link::Elsewhere(pc), _) => {
            format!("Offline: your account is signed in on {pc}. SIGN IN HERE (ACCOUNT) takes it back.")
        }
        (Link::Online, _) => format!("Online. {} friends online now.", social.online_count()),
        (Link::Failed(e), true) => format!("Cannot reach the friends network ({e}). Trying again in a minute."),
        (_, true) => "Connecting…".into(),
        (_, false) => "Offline: friends see you as offline; requests and invites do not reach you.".into(),
    }
}

/// The link and account lines, and the history summary when the history changes.
#[allow(clippy::too_many_arguments)]
fn refresh(
    social: Res<Social>,
    book: Res<FriendsBook>,
    account: Res<Account>,
    history: Res<MatchHistory>,
    fonts: Res<UiFonts>,
    mut links: Query<&mut Text, (With<LinkNote>, Without<AccountNote>)>,
    mut account_notes: Query<&mut Text, (With<AccountNote>, Without<LinkNote>)>,
    mut sign_in_rows: Query<&mut Node, With<SignInHereRow>>,
    mut records: Query<(Entity, &mut Record)>,
    mut commands: Commands,
) {
    let want = link_note(&social, &book);
    for mut t in &mut links {
        if t.0 != want {
            t.0 = want.clone();
        }
    }
    let want = status_text(&account.state, account.device);
    for mut t in &mut account_notes {
        if t.0 != want {
            t.0 = want.clone();
        }
    }
    let shown = if account.signed_out().is_some() { Display::Flex } else { Display::None };
    for mut n in &mut sign_in_rows {
        if n.display != shown {
            n.display = shown;
        }
    }
    let summary = summary(&history);
    let fonts = &*fonts;
    for (e, mut r) in &mut records {
        if r.shown.as_ref() == Some(&summary) {
            continue;
        }
        r.shown = Some(summary.clone());
        commands.entity(e).despawn_children().with_children(|b| {
            b.spawn(heading(fonts, "Your record"));
            b.spawn(Node {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(170.0), GridTrack::flex(1.0)],
                row_gap: px(8),
                ..default()
            })
            .with_children(|g| {
                for (k, v) in &summary {
                    g.spawn(fonts.lbl(k.clone()));
                    g.spawn(fonts.role(TextRole::KvValue, v.clone()));
                }
            });
        });
    }
}

/// Matches, wins, kills / deaths / assists over the history.
fn summary(h: &MatchHistory) -> Vec<(String, String)> {
    let n = h.records.len();
    if n == 0 {
        return vec![("Matches".into(), "None yet".into())];
    }
    let wins = h.records.iter().filter(|r| r.result.good()).count();
    let (k, d, a) = h.records.iter().fold((0u32, 0u32, 0u32), |(k, d, a), r| {
        (k + r.me.kills as u32, d + r.me.deaths as u32, a + r.me.assists as u32)
    });
    let last: Vec<String> = h.records.iter().take(5).map(|r| r.result.label()).collect();
    vec![
        ("Matches".into(), n.to_string()),
        ("Wins".into(), format!("{wins} ({}%)", wins * 100 / n)),
        ("K / D / A".into(), format!("{k} / {d} / {a} · KDA {:.1}", (k + a) as f32 / d.max(1) as f32)),
        ("Last matches".into(), last.join(" · ")),
    ]
}
