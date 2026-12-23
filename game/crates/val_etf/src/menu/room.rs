//! How the lobby is drawn (`lobby.rs` says what is in it): the crew on the navy side and the place on the other, or the
//! two sides of a team match with the slash between them; and the rules on a page of their own. The menu's own shapes
//! (`front.rs`, `over.rs`): no boxes, one orange button.

use super::front::{
    BODY_TEXT, FrontArt, GROUND, MID_TEXT, PAPER_TEXT, SIDE, copy_text, cta_look, link, start_hover, title, underline,
};
use super::over::{RIGHT_W, RIGHT_X, choice_row, column, help, label, option, stepper};
use super::quests::{DIM_TEXT, PlaceMaterial, QuestArt};
use crate::AppState;
use crate::lobby::{LobbyBtn, RowFor};
use crate::ui_kit::*;
use bevy::prelude::*;

/// How much wider the navy side is when it is one of two sides, px of the page.
const SIDES_CUT: f32 = 160.0;
/// How much darker the picture is under names, and under the rules.
const SIDES_SHADE: f32 = 0.45;
const RULES_SHADE: f32 = 0.7;

/// The seats' room, from under the title to over the links.
const SEATS_TOP: f32 = 296.0;
const SEATS_PX: f32 = 440.0;
const SEAT_W: f32 = 560.0;
/// More seats than this and the last line counts the rest.
const SEATS_SHOWN: usize = 10;

/// What a seat's mark says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Me,
    Ready,
    Waiting,
    Open,
}

/// One seat, as it is read.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SeatLine {
    pub name: String,
    pub line: String,
    pub ping: Option<String>,
    pub mark: Mark,
}

/// One list of seats.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Crew {
    pub title: String,
    pub line: String,
    pub seats: Vec<SeatLine>,
}

/// Where everyone is going.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Place {
    pub title: String,
    pub text: String,
    pub note: String,
}

/// The rules page's lines.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Rules {
    /// What everyone but the host reads.
    pub rows: Vec<(&'static str, String)>,
    /// Under the host's controls.
    pub variant: String,
    pub loadout: String,
    pub upload: String,
}

/// Everything the lobby shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Room {
    pub host: bool,
    /// The picture's file.
    pub picture: String,
    pub crew: Crew,
    /// The other side of a match between two.
    pub against: Option<Crew>,
    pub place: Place,
    /// How friends join, when the invite itself does not say it.
    pub invite: String,
    /// Beside the way on.
    pub note: String,
    /// The buttons that show, and what they say.
    pub buttons: Vec<(LobbyBtn, String)>,
    pub rules: Rules,
}

impl Room {
    pub fn button(&self, b: LobbyBtn) -> Option<&str> {
        self.buttons.iter().find(|x| x.0 == b).map(|x| x.1.as_str())
    }

    /// The page itself is another one: who hosts, the picture, or one side against two.
    pub fn same_page(&self, o: &Room) -> bool {
        self.host == o.host && self.picture == o.picture && self.against.is_some() == o.against.is_some()
    }
}

/// The lobby's root, with what it shows now.
#[derive(Component)]
pub(crate) struct RoomRoot(pub Room);

/// A piece that is laid again when its words change.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece {
    Crew,
    Against,
    Place,
    Invite,
    Note,
    Rows,
    Variant,
    Loadout,
    Upload,
}

impl Piece {
    pub fn changed(self, a: &Room, b: &Room) -> bool {
        match self {
            Piece::Crew => a.crew != b.crew,
            Piece::Against => a.against != b.against,
            Piece::Place => a.place != b.place,
            Piece::Invite => a.invite != b.invite,
            Piece::Note => a.note != b.note,
            Piece::Rows => a.rules.rows != b.rules.rows,
            Piece::Variant => a.rules.variant != b.rules.variant,
            Piece::Loadout => a.rules.loadout != b.rules.loadout,
            Piece::Upload => a.rules.upload != b.rules.upload,
        }
    }
}

/// The page with the rules, over the lobby.
#[derive(Component)]
pub(crate) struct RulesPage;

/// What the pages are drawn with.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Paint<'w> {
    fonts: Res<'w, UiFonts>,
    front: Res<'w, FrontArt>,
    marks: Res<'w, QuestArt>,
    server: Res<'w, AssetServer>,
    places: ResMut<'w, Assets<PlaceMaterial>>,
}

/// The art is loaded ([`Paint`] can be had).
pub(crate) fn ready(world: &World) -> bool {
    world.contains_resource::<FrontArt>()
        && world.contains_resource::<QuestArt>()
        && world.contains_resource::<Assets<PlaceMaterial>>()
}

impl Paint<'_> {
    pub fn fill(&self, c: &mut ChildSpawnerCommands, room: &Room, piece: Piece) {
        fill(c, &self.fonts, &self.marks, room, piece);
    }
}

/// One of the host's controls on the rules page.
pub(crate) enum Control {
    /// What there is to pick (and whether it shows), and the one that is on.
    Pick(Vec<(String, bool)>, usize),
    Step(StepperValue),
}

/// A control with its label. `tag` puts `lobby.rs`'s own marker on the control, and `row` goes on the whole set.
pub(crate) struct Set {
    pub label: &'static str,
    pub control: Control,
    pub shown: bool,
    /// The words under it.
    pub under: Option<Piece>,
    pub row: RowFor,
    pub tag: Box<dyn Fn(&mut EntityCommands) + Send + Sync>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, start_hover.run_if(in_state(AppState::InGame))).add_systems(
        PostUpdate,
        underline.after(LookSystems).before(bevy::ui::UiSystems::Prepare).run_if(in_state(AppState::InGame)),
    );
}

/// The lobby and its rules page. `left` and `right`: the host's controls.
pub(crate) fn spawn(
    commands: &mut Commands,
    paint: &mut Paint,
    room: &Room,
    z: i32,
    rules_open: bool,
    (left, right): (Vec<Set>, Vec<Set>),
) -> Entity {
    let picture: Handle<Image> = paint.server.load(room.picture.clone());
    let two = room.against.is_some();
    let ground = if two {
        PlaceMaterial::new(picture.clone(), SIDES_SHADE).cut(SIDES_CUT)
    } else {
        PlaceMaterial::new(picture.clone(), 0.0)
    };
    let ground = paint.places.add(ground);
    let rules_ground = paint.places.add(PlaceMaterial::new(picture, RULES_SHADE));
    let (fonts, art, marks) = (&*paint.fonts, &*paint.front, &*paint.marks);
    commands
        .spawn((
            RoomRoot(room.clone()),
            GlobalZIndex(z),
            BackgroundColor(GROUND),
            Node {
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..abs(Some(0.0), None, Some(0.0), None)
            },
        ))
        .with_children(|r| {
            r.spawn(backdrop(ground));
            r.spawn(abs(Some(SIDE), None, Some(44.0), None))
                .with_children(|b| button(b, fonts, room, LobbyBtn::Leave, 21.0));
            let mut piece = |p: Piece, node: Node| {
                r.spawn((p, node)).with_children(|c| fill(c, fonts, marks, room, p));
            };
            piece(Piece::Crew, column(SIDE, 118.0, 640.0));
            if two {
                piece(
                    Piece::Against,
                    Node {
                        width: px(640),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        ..abs(None, Some(SIDE), Some(118.0), None)
                    },
                );
            }
            r.spawn(Node { column_gap: px(40), ..abs(Some(SIDE), None, Some(746.0), None) }).with_children(|b| {
                use LobbyBtn::*;
                for x in [Copy, AddBot, RemoveBot, SwitchTeam] {
                    button(b, fonts, room, x, 23.0);
                }
            });
            r.spawn((Piece::Invite, column(SIDE, 800.0, SEAT_W)))
                .with_children(|c| fill(c, fonts, marks, room, Piece::Invite));
            r.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(34),
                ..abs(Some(SIDE), None, None, Some(84.0))
            })
            .with_children(|b| {
                let go = if room.host { LobbyBtn::Start } else { LobbyBtn::Ready };
                b.spawn((go, cta_look(fonts, art, room.button(go).unwrap_or_default())));
                button(b, fonts, room, LobbyBtn::Loadout, 23.0);
                b.spawn((Piece::Note, Node::default())).with_children(|c| fill(c, fonts, marks, room, Piece::Note));
            });
            r.spawn(Node {
                width: px(if two { 760.0 } else { SEAT_W }),
                flex_direction: FlexDirection::Column,
                align_items: if two { AlignItems::FlexEnd } else { AlignItems::FlexStart },
                row_gap: px(20),
                ..abs(None, Some(SIDE), None, Some(84.0))
            })
            .with_children(|b| {
                b.spawn((
                    Piece::Place,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: if two { AlignItems::FlexEnd } else { AlignItems::FlexStart },
                        ..default()
                    },
                ))
                .with_children(|c| fill(c, fonts, marks, room, Piece::Place));
                button(b, fonts, room, LobbyBtn::Rules, 23.0);
            });
            rules_page(r, fonts, art, marks, room, rules_ground, rules_open, left, right);
        })
        .id()
}

fn backdrop(ground: Handle<PlaceMaterial>) -> impl Bundle {
    (
        Pickable::IGNORE,
        MaterialNode(ground),
        Node { width: percent(100), height: percent(100), ..abs(Some(0.0), None, Some(0.0), None) },
    )
}

/// A quiet button; one that does not show now is there, hidden, for when it does.
fn button(p: &mut ChildSpawnerCommands, fonts: &UiFonts, room: &Room, b: LobbyBtn, size: f32) {
    let words = room.button(b);
    let mut e = p.spawn((b, link(fonts, words.unwrap_or_default(), size, PAPER_TEXT)));
    if words.is_none() {
        e.entry::<Node>().and_modify(|mut n| n.display = Display::None);
    }
}

/// What `piece` says.
fn fill(c: &mut ChildSpawnerCommands, fonts: &UiFonts, marks: &QuestArt, room: &Room, piece: Piece) {
    match piece {
        Piece::Crew => crew(c, fonts, marks, &room.crew, false),
        Piece::Against => {
            if let Some(side) = &room.against {
                crew(c, fonts, marks, side, true);
            }
        }
        Piece::Place => {
            let two = room.against.is_some();
            let (size, text, width): (f32, f32, f32) = if two { (44.0, 23.0, 760.0) } else { (88.0, 25.0, SEAT_W) };
            // a long name keeps to the side
            let size = if two { size } else { size.min(SEAT_W * 2.1 / room.place.title.chars().count().max(1) as f32) };
            c.spawn(title(fonts, &room.place.title, size, 0.95, -0.01, PAPER_TEXT));
            c.spawn(copy_text(fonts, &room.place.text, text, BODY_TEXT, width, two, 14.0));
            if !room.place.note.is_empty() {
                c.spawn(copy_text(fonts, &room.place.note, 20.0, MID_TEXT, width, two, 10.0));
            }
        }
        Piece::Invite => {
            if !room.invite.is_empty() {
                c.spawn(help(fonts, &room.invite, SEAT_W, 1.0));
            }
        }
        Piece::Note => {
            c.spawn(fonts.text(room.note.clone(), Face::Body, 500, 21.0, MID_TEXT, 0.0));
        }
        Piece::Rows => {
            for (k, v) in &room.rules.rows {
                c.spawn(Node { min_height: px(46), column_gap: px(24), align_items: AlignItems::Center, ..default() })
                    .with_children(|r| {
                        // fixed widths: a text measured at its narrowest makes its row too tall
                        r.spawn(Node { width: px(220), flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn((fonts.text(*k, Face::Body, 500, 20.0, MID_TEXT, 0.0), TextLayout::no_wrap()));
                        });
                        r.spawn(Node { width: px(RIGHT_W - 244.0), flex_shrink: 0.0, ..default() }).with_children(
                            |c| {
                                c.spawn(copy_text(fonts, v, 22.0, PAPER_TEXT, RIGHT_W - 244.0, false, 0.0));
                            },
                        );
                    });
            }
        }
        Piece::Variant => under(c, fonts, &room.rules.variant, 600.0),
        Piece::Loadout => under(c, fonts, &room.rules.loadout, 600.0),
        Piece::Upload => under(c, fonts, &room.rules.upload, RIGHT_W),
    }
}

fn under(c: &mut ChildSpawnerCommands, fonts: &UiFonts, text: &str, width: f32) {
    if !text.is_empty() {
        c.spawn(help(fonts, text, width, 1.0));
    }
}

/// A seat's height with `n` in the list.
fn seat_px(n: usize) -> f32 {
    (SEATS_PX / n.max(1) as f32).min(86.0)
}

/// The seats that get a line, and how many people and open seats the last line counts.
fn cut_seats(seats: &[SeatLine]) -> (&[SeatLine], Option<String>) {
    if seats.len() <= SEATS_SHOWN {
        return (seats, None);
    }
    let (shown, rest) = seats.split_at(SEATS_SHOWN - 1);
    let open = rest.iter().filter(|s| s.mark == Mark::Open).count();
    let line = match (rest.len() - open, open) {
        (0, o) => format!("{o} more open"),
        (p, 0) => format!("{p} more"),
        (p, o) => format!("{p} more, {o} open"),
    };
    (shown, Some(line))
}

fn crew(c: &mut ChildSpawnerCommands, fonts: &UiFonts, marks: &QuestArt, side: &Crew, right: bool) {
    c.spawn(title(fonts, &side.title, 104.0, 0.95, -0.01, PAPER_TEXT));
    c.spawn(copy_text(fonts, &side.line, 24.0, MID_TEXT, 640.0, right, 8.0));
    let (shown, more) = cut_seats(&side.seats);
    let h = seat_px(shown.len() + more.is_some() as usize);
    let edge = if right { abs(None, Some(0.0), None, None) } else { abs(Some(0.0), None, None, None) };
    c.spawn(Node {
        width: px(SEAT_W),
        flex_direction: FlexDirection::Column,
        ..Node { top: px(SEATS_TOP - 118.0), ..edge }
    })
    .with_children(|l| {
        for s in shown {
            seat(l, fonts, marks, s, h, right);
        }
        if let Some(more) = more {
            l.spawn((
                fonts.text(more, Face::Body, 500, 20.0, MID_TEXT, 0.0),
                Node { margin: UiRect::axes(px(48), px(8)), ..default() },
            ));
        }
    });
}

fn seat(l: &mut ChildSpawnerCommands, fonts: &UiFonts, marks: &QuestArt, s: &SeatLine, h: f32, right: bool) {
    let roomy = h >= 72.0;
    let row = if right { FlexDirection::RowReverse } else { FlexDirection::Row };
    let mark = match s.mark {
        Mark::Me => &marks.signal,
        Mark::Ready => &marks.paper,
        Mark::Waiting => &marks.mark,
        Mark::Open => &marks.track,
    };
    let ink = if s.mark == Mark::Open { DIM_TEXT } else { PAPER_TEXT };
    l.spawn(Node {
        height: px(h),
        flex_direction: row,
        align_items: AlignItems::Center,
        column_gap: px(22),
        ..default()
    })
    .with_children(|r| {
        let (w, tall) = if roomy { (26.0, 28.0) } else { (20.0, 22.0) };
        r.spawn((MaterialNode(mark.clone()), Node { width: px(w), height: px(tall), flex_shrink: 0.0, ..default() }));
        let words = Node {
            flex_direction: if roomy { FlexDirection::Column } else { row },
            align_items: match (roomy, right) {
                (true, true) => AlignItems::FlexEnd,
                (true, false) => AlignItems::FlexStart,
                (false, _) => AlignItems::Center,
            },
            column_gap: px(16),
            flex_grow: 1.0,
            min_width: px(0),
            overflow: Overflow::clip_x(),
            ..default()
        };
        r.spawn(words).with_children(|w| {
            w.spawn(title(fonts, &s.name, if roomy { 42.0 } else { 32.0 }, 1.0, 0.0, ink));
            if !s.line.is_empty() {
                w.spawn(copy_text(fonts, &s.line, 19.0, MID_TEXT, SEAT_W, right, if roomy { 3.0 } else { 0.0 }));
            }
        });
        if let Some(ping) = &s.ping {
            r.spawn((fonts.text(ping.clone(), Face::Body, 500, 20.0, MID_TEXT, 0.0), TextLayout::no_wrap()));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn rules_page(
    r: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &FrontArt,
    marks: &QuestArt,
    room: &Room,
    ground: Handle<PlaceMaterial>,
    open: bool,
    left: Vec<Set>,
    right: Vec<Set>,
) {
    r.spawn((
        RulesPage,
        ZIndex(12),
        // the lobby under it gets no clicks
        Interaction::None,
        bevy::ui::FocusPolicy::Block,
        BackgroundColor(GROUND),
        Node {
            display: if open { Display::Flex } else { Display::None },
            width: percent(100),
            height: percent(100),
            overflow: Overflow::clip(),
            ..abs(Some(0.0), None, Some(0.0), None)
        },
    ))
    .with_children(|p| {
        p.spawn(backdrop(ground));
        p.spawn(Node {
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..abs(Some(SIDE), None, Some(44.0), None)
        })
        .with_children(|b| {
            b.spawn((LobbyBtn::Done, link(fonts, "Back", 21.0, PAPER_TEXT)));
            b.spawn(fonts.text("Esc", Face::Body, 500, 19.0, MID_TEXT, 0.0));
        });
        let line =
            if room.host { "Everyone in the lobby sees a change at once." } else { "Only the host can change these." };
        p.spawn(column(SIDE, 118.0, 640.0)).with_children(|c| {
            c.spawn(title(fonts, "Rules", 104.0, 0.95, -0.01, PAPER_TEXT));
            c.spawn(copy_text(fonts, line, 24.0, MID_TEXT, 640.0, false, 8.0));
        });
        if room.host {
            p.spawn(column(SIDE, 262.0, 600.0)).with_children(|c| {
                for s in left {
                    set(c, fonts, marks, room, s);
                }
                c.spawn((Piece::Loadout, Node { margin: UiRect::top(px(22)), ..default() }))
                    .with_children(|c| fill(c, fonts, marks, room, Piece::Loadout));
            });
            p.spawn(Node {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0)],
                ..column(RIGHT_X, 222.0, RIGHT_W)
            })
            .with_children(|c| {
                for s in right {
                    set(c, fonts, marks, room, s);
                }
            });
        } else {
            p.spawn((Piece::Rows, column(RIGHT_X, 246.0, RIGHT_W)))
                .with_children(|c| fill(c, fonts, marks, room, Piece::Rows));
        }
        p.spawn(abs(Some(SIDE), None, None, Some(84.0))).with_children(|b| {
            b.spawn((LobbyBtn::Done, cta_look(fonts, art, "Done")));
        });
    });
}

fn set(p: &mut ChildSpawnerCommands, fonts: &UiFonts, marks: &QuestArt, room: &Room, s: Set) {
    let wide = s.under == Some(Piece::Upload);
    p.spawn((
        s.row,
        Node {
            display: if s.shown { Display::Flex } else { Display::None },
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            grid_column: if wide { GridPlacement::span(2) } else { GridPlacement::auto() },
            ..default()
        },
    ))
    .with_children(|c| {
        c.spawn(label(fonts, s.label, 24.0));
        let mut e = match &s.control {
            Control::Pick(options, on) => {
                let mut e = c.spawn((SegValue(*on), choice_row()));
                e.with_children(|t| {
                    for (i, (text, shown)) in options.iter().enumerate() {
                        let mut o = t.spawn(option(fonts, text, i, i == *on));
                        if !shown {
                            o.entry::<Node>().and_modify(|mut n| n.display = Display::None);
                        }
                    }
                });
                e
            }
            Control::Step(v) => c.spawn(stepper(fonts, v.value, v.min, v.max, v.step)),
        };
        (s.tag)(&mut e);
        if let Some(u) = s.under {
            c.spawn((u, Node::default())).with_children(|c| fill(c, fonts, marks, room, u));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats(people: usize, open: usize) -> Vec<SeatLine> {
        let line = |mark| SeatLine { name: "Mara".into(), line: String::new(), ping: None, mark };
        (0..people).map(|_| line(Mark::Ready)).chain((0..open).map(|_| line(Mark::Open))).collect()
    }

    /// However many seats a mode has, the list stays over the links under it.
    #[test]
    fn the_seats_stay_over_the_links() {
        for n in 1..=40 {
            let all = seats(n.min(3), n - n.min(3));
            let (shown, more) = cut_seats(&all);
            let lines = shown.len() + more.is_some() as usize;
            assert!(lines <= SEATS_SHOWN && lines as f32 * seat_px(lines) <= SEATS_PX + 0.5, "{n}");
        }
    }

    #[test]
    fn a_long_list_counts_the_rest() {
        assert_eq!(cut_seats(&seats(4, 6)).1, None);
        assert_eq!(cut_seats(&seats(3, 21)).1.as_deref(), Some("15 more open"));
        assert_eq!(cut_seats(&seats(12, 0)).1.as_deref(), Some("3 more"));
        assert_eq!(cut_seats(&seats(12, 8)).1.as_deref(), Some("3 more, 8 open"));
    }
}
