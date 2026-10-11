//! The HISTORY panel: your finished matches, newest first, a page at a time (left), and the picked match in full
//! (right): when, how long, the score, your kills, deaths and assists, and everyone you played with, each with
//! ADD FRIEND.

use super::friends::two_lines;
use super::{Act, CommsUi, block, dot, empty, heading, row_node, scroll_node, small};
use crate::social::book::FriendsBook;
use crate::social::data::SocialData;
use crate::social::history::{MatchHistory, MatchRecord, MatchResult, date_text, duration_text, when_text};
use crate::social::identity::{Identity, PeerKey};
use crate::social::{SocialCmd, presence, unix_now};
use crate::ui_kit::*;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (picks, refresh).chain().run_if(resource_exists::<UiFonts>));
}

#[derive(Component)]
struct ListBox {
    shown: Option<ListView>,
}

/// The picked match's details (`shown`: what was last built, `Some(None)` for no match).
#[derive(Component)]
struct DetailBox {
    shown: Option<Option<DetailView>>,
}

pub(super) fn spawn(p: &mut ChildSpawnerCommands) {
    p.spawn(Node { width: percent(100), height: percent(100), column_gap: px(24), ..default() }).with_children(
        |cols| {
            cols.spawn((
                ListBox { shown: None },
                block(Node { width: px(860), height: percent(100), flex_shrink: 0.0, ..default() }),
            ));
            cols.spawn((
                DetailBox { shown: None },
                scroll_node(Node {
                    flex_grow: 1.0,
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    ..default()
                }),
            ));
        },
    );
}

#[derive(Debug, Clone, PartialEq)]
struct Line {
    index: usize,
    result: String,
    good: Option<bool>,
    what: String,
    kda: String,
    when: String,
    picked: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct ListView {
    lines: Vec<Line>,
    page: usize,
    pages: usize,
    total: usize,
}

#[derive(Debug, Clone, PartialEq)]
struct Player {
    name: String,
    kda: String,
    ally: Option<bool>,
    key: Option<PeerKey>,
    tag: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
struct DetailView {
    title: String,
    good: Option<bool>,
    facts: Vec<(&'static str, String)>,
    players: Vec<Player>,
}

/// Win, loss or neither, for the result's colour.
fn tone(r: &MatchResult) -> Option<bool> {
    match r {
        MatchResult::Victory | MatchResult::Placed { place: 1, .. } => Some(true),
        MatchResult::Defeat => Some(false),
        _ => None,
    }
}

fn mode_name(r: &MatchRecord) -> &'static str {
    presence::mode_title(presence::mode_word(r.mode))
}

fn list_view(h: &MatchHistory, page: usize, pick: usize, page_size: usize, now: u64) -> ListView {
    let total = h.records.len();
    let size = page_size.max(1);
    let pages = total.div_ceil(size).max(1);
    let page = page.min(pages - 1);
    let lines = h
        .records
        .iter()
        .enumerate()
        .skip(page * size)
        .take(size)
        .map(|(i, r)| Line {
            index: i,
            result: r.result.label(),
            good: tone(&r.result),
            what: format!("{} · {}", mode_name(r), crate::showhome_v3::map_title(&r.map)),
            kda: format!("{} / {} / {}", r.me.kills, r.me.deaths, r.me.assists),
            when: when_text(r.ended_at, now),
            picked: i == pick,
        })
        .collect();
    ListView { lines, page, pages, total }
}

fn detail_view(r: &MatchRecord, book: &FriendsBook, me: PeerKey, now: u64) -> DetailView {
    let mut facts = vec![
        ("When", format!("{} · {}", when_text(r.ended_at, now), date_text(r.ended_at))),
        ("Duration", duration_text(r.duration_s)),
    ];
    if !r.lobby.is_empty() {
        facts.push(("Lobby", format!("{}{}", r.lobby, if r.hosted { " · you hosted" } else { "" })));
    }
    if let Some((ours, theirs)) = r.score {
        facts.push(("Score", format!("{ours} – {theirs}")));
    }
    let damage = r.me.damage.map_or("not tracked yet".to_string(), |d| d.to_string());
    facts.push((
        "You",
        format!("{} · {} / {} / {} K/D/A · damage {damage}", r.me.name, r.me.kills, r.me.deaths, r.me.assists),
    ));
    let players = r
        .players
        .iter()
        .map(|p| {
            let tag = match p.key {
                _ if p.bot => Some("BOT"),
                None => Some("NO ID"),
                Some(k) if k == me => Some("YOU"),
                Some(k) if book.is_friend(k) => Some("FRIEND"),
                Some(k) if book.has_outgoing(k) => Some("REQUEST SENT"),
                Some(k) if book.is_blocked(k) => Some("BLOCKED"),
                Some(_) => None,
            };
            Player {
                name: p.name.clone(),
                kda: format!("{} / {} / {}", p.kills, p.deaths, p.assists),
                ally: r.score.map(|_| p.team.is_some() && p.team == r.me.team),
                key: p.key,
                tag,
            }
        })
        .collect();
    DetailView {
        title: format!("{} · {} · {}", r.result.label(), mode_name(r), crate::showhome_v3::map_title(&r.map)),
        good: tone(&r.result),
        facts,
        players,
    }
}

/// A record picked, a page turned.
fn picks(
    q: Query<(&Interaction, &Act), Changed<Interaction>>,
    mut ui: ResMut<CommsUi>,
    history: Res<MatchHistory>,
    data: Res<SocialData>,
) {
    let size = data.history.page_size.max(1);
    let pages = history.records.len().div_ceil(size).max(1);
    for (i, act) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match act {
            Act::Pick(n) => ui.pick = *n,
            Act::Page(d) => {
                ui.page = (ui.page as i64 + *d as i64).clamp(0, pages as i64 - 1) as usize;
                ui.pick = ui.page * size;
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn refresh(
    mut lists: Query<(Entity, &mut ListBox)>,
    mut details: Query<(Entity, &mut DetailBox), Without<ListBox>>,
    history: Res<MatchHistory>,
    book: Res<FriendsBook>,
    identity: Res<Identity>,
    ui: Res<CommsUi>,
    data: Res<SocialData>,
    fonts: Res<UiFonts>,
    mut commands: Commands,
) {
    if lists.is_empty() && details.is_empty() {
        return;
    }
    let now = unix_now();
    let fonts = &*fonts;
    let lv = list_view(&history, ui.page, ui.pick, data.history.page_size, now);
    for (e, mut l) in &mut lists {
        if l.shown.as_ref() == Some(&lv) {
            continue;
        }
        l.shown = Some(lv.clone());
        commands.entity(e).despawn_children().with_children(|b| list(b, fonts, &lv));
    }
    let dv = history.records.get(ui.pick).map(|r| detail_view(r, &book, identity.key(), now));
    for (e, mut d) in &mut details {
        if d.shown.as_ref() == Some(&dv) {
            continue;
        }
        d.shown = Some(dv.clone());
        commands.entity(e).despawn_children().with_children(|b| detail(b, fonts, dv.as_ref()));
    }
}

fn result_color(good: Option<bool>) -> Color {
    match good {
        Some(true) => ALLY,
        Some(false) => ENEMY,
        None => TEXT_HI,
    }
}

fn list(b: &mut ChildSpawnerCommands, fonts: &UiFonts, v: &ListView) {
    b.spawn(heading(fonts, format!("Match history · {}", v.total)));
    if v.lines.is_empty() {
        b.spawn(empty(fonts, "No matches yet. Finished team deathmatch and free-for-all matches show here."));
        return;
    }
    b.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|rows| {
        for l in &v.lines {
            rows.spawn((
                Act::Pick(l.index),
                Button,
                row_node(),
                BorderColor::all(STROKE),
                BackgroundColor(Color::NONE),
                LIST_ROW,
                Active(l.picked),
            ))
            .with_children(|r| {
                r.spawn((
                    Node { width: px(150), flex_shrink: 0.0, ..default() },
                    children![fonts.text(l.result.clone(), Face::Display, 700, 16.0, result_color(l.good), 0.08)],
                ));
                r.spawn((fonts.role(TextRole::ListName, l.what.clone()), Node { flex_grow: 1.0, ..default() }));
                r.spawn(fonts.role_color(TextRole::NumCell, l.kda.clone(), TEXT));
                r.spawn((
                    Node { width: px(150), justify_content: JustifyContent::FlexEnd, flex_shrink: 0.0, ..default() },
                    children![fonts.role_color(TextRole::CardLine, l.when.clone(), TEXT_MID)],
                ));
            });
        }
    });
    b.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, margin: UiRect::top(px(6)), ..default() })
        .with_children(|p| {
            let mut prev = p.spawn(small(fonts, "Newer", BtnKind::Normal, Act::Page(-1)));
            if v.page == 0 {
                prev.insert(Disabled);
            }
            p.spawn(fonts.micro(format!("Page {} of {} · K / D / A", v.page + 1, v.pages)));
            let mut next = p.spawn(small(fonts, "Older", BtnKind::Normal, Act::Page(1)));
            if v.page + 1 >= v.pages {
                next.insert(Disabled);
            }
        });
}

fn detail(b: &mut ChildSpawnerCommands, fonts: &UiFonts, v: Option<&DetailView>) {
    let Some(v) = v else { return };
    b.spawn(block(Node::default())).with_children(|c| {
        c.spawn(fonts.text(v.title.clone(), Face::Display, 700, 22.0, result_color(v.good), 0.10));
        c.spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![GridTrack::px(130.0), GridTrack::flex(1.0)],
            row_gap: px(8),
            margin: UiRect::top(px(6)),
            ..default()
        })
        .with_children(|g| {
            for (k, val) in &v.facts {
                g.spawn(fonts.lbl(*k));
                g.spawn(fonts.role(TextRole::KvValue, val.clone()));
            }
        });
    });
    b.spawn(block(Node { margin: UiRect::top(px(16)), ..default() })).with_children(|c| {
        c.spawn(heading(fonts, format!("Players · {}", v.players.len())));
        if v.players.is_empty() {
            c.spawn(empty(fonts, "You played alone."));
        }
        for p in &v.players {
            c.spawn((row_node(), BorderColor::all(STROKE))).with_children(|r| {
                r.spawn(dot(match p.ally {
                    Some(true) => ALLY,
                    Some(false) => ENEMY,
                    None => TEXT_LOW,
                }));
                two_lines(r, fonts, &p.name, &p.kda);
                r.spawn(spacer());
                match (p.tag, p.key) {
                    (None, Some(key)) => {
                        let add = SocialCmd::Add { key, name: p.name.clone() };
                        r.spawn(small(fonts, "Add friend", BtnKind::Normal, Act::Cmd(add)));
                    }
                    (tag, _) => {
                        r.spawn(fonts.role_color(TextRole::Micro, tag.unwrap_or(""), TEXT_MID));
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::history::PlayerLine;
    use vetf_net::MatchMode;
    use vetf_sim::level::Team;

    fn line(name: &str, team: Option<Team>, key: Option<u8>) -> PlayerLine {
        PlayerLine {
            name: name.into(),
            key: key.map(|k| PeerKey([k; 32])),
            team,
            kills: 3,
            deaths: 2,
            assists: 1,
            damage: None,
            bot: key.is_none(),
        }
    }

    fn record(at: u64) -> MatchRecord {
        MatchRecord {
            ended_at: at,
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            lobby: "ASH'S GAME".into(),
            duration_s: 431,
            result: MatchResult::Victory,
            hosted: false,
            score: Some((50, 41)),
            me: line("WREN", Some(Team::A), Some(0)),
            players: vec![
                line("ASH", Some(Team::A), Some(1)),
                line("LARK", Some(Team::B), Some(2)),
                line("BOT 1", Some(Team::B), None),
            ],
        }
    }

    #[test]
    fn the_history_list_pages_and_the_details_offer_add_friend() {
        let mut h = MatchHistory::default();
        for i in 0..30 {
            h.record(record(i), 200);
        }
        let v = list_view(&h, 0, 0, 12, 100);
        assert_eq!((v.lines.len(), v.pages, v.total), (12, 3, 30));
        assert!(v.lines[0].picked && v.lines[0].result == "VICTORY");
        let last = list_view(&h, 9, 25, 12, 100);
        assert_eq!((last.page, last.lines.len()), (2, 6), "the last page, never past it");
        assert!(last.lines.iter().any(|l| l.picked));
        let mut book = FriendsBook::default();
        let l = SocialData::embedded().friends;
        book.ask(PeerKey([0; 32]), PeerKey([1; 32]), "", 1, &l);
        book.accepted_by(PeerKey([1; 32]), "ASH", 2);
        let d = detail_view(&h.records[0], &book, PeerKey([0; 32]), 100);
        assert_eq!(d.players.iter().map(|p| p.tag).collect::<Vec<_>>(), [Some("FRIEND"), None, Some("BOT")]);
        assert_eq!(d.players.iter().map(|p| p.ally).collect::<Vec<_>>(), [Some(true), Some(false), Some(false)]);
        assert!(d.title.starts_with("VICTORY · Team deathmatch"), "{}", d.title);
        assert!(d.facts.iter().any(|(k, v)| *k == "Score" && v == "50 – 41"));
        assert!(d.facts.iter().any(|(k, v)| *k == "You" && v.contains("damage not tracked yet")));
    }
}
