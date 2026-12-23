//! The Quests page of the menu's Extraction side (DIRECTION_LOG 84; mockup `art/mocks/ui_premium/quests.html`): the
//! list and the season's track on the left, the picked quest's place, story and steps on the right.

use super::front::{
    BODY_TEXT, FrontArt, GROUND, Half, MID_TEXT, PAPER_TEXT, SIDE, SIGNAL, SlantMaterial, copy_text, start_button,
    text_button, title,
};
use super::{Click, Focus, FocusRing, FocusTarget, MenuAction, MenuState, NavItem, Page, ring};
use crate::quests::{Quest, QuestBook, QuestLog, Standing};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

pub(super) const DIM_TEXT: Color = Color::srgb(0.5, 0.545, 0.635);
const TRACK: Color = Color::srgb(0.2, 0.271, 0.431);
const MARK: Color = Color::srgb(0.498, 0.549, 0.671);

#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub(super) struct PlaceUniform {
    /// x: how much darker the picture is, for a page with settings over it (0..1); y: how much wider the navy side is
    /// (px of the page).
    shade: Vec4,
}

/// The navy list, the slash and the quest's place beside it (`menu_quests.wgsl`).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(super) struct PlaceMaterial {
    #[uniform(0)]
    u: PlaceUniform,
    #[texture(1)]
    #[sampler(2)]
    place: Handle<Image>,
}

impl PlaceMaterial {
    pub(super) fn new(place: Handle<Image>, shade: f32) -> Self {
        Self { u: PlaceUniform { shade: Vec4::new(shade, 0.0, 0.0, 0.0) }, place }
    }

    /// The slash `px` further right.
    pub(super) fn cut(mut self, px: f32) -> Self {
        self.u.shade.y = px;
        self
    }
}

impl UiMaterial for PlaceMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/menu_quests.wgsl".into()
    }
}

/// Every quest's page, by its place in the book, and the marks' fills.
#[derive(Resource)]
pub(super) struct QuestArt {
    places: Vec<Handle<PlaceMaterial>>,
    pub(super) paper: Handle<SlantMaterial>,
    pub(super) signal: Handle<SlantMaterial>,
    pub(super) mark: Handle<SlantMaterial>,
    pub(super) track: Handle<SlantMaterial>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<PlaceMaterial>::default()).add_systems(Startup, load);
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut places: ResMut<Assets<PlaceMaterial>>,
    mut slants: ResMut<Assets<SlantMaterial>>,
) {
    let mut fill = |c| slants.add(SlantMaterial::new(c));
    commands.insert_resource(QuestArt {
        places: QuestBook::get()
            .quests
            .iter()
            .map(|q| places.add(PlaceMaterial::new(server.load(format!("ui/menu/quests/{}.jpg", q.id)), 0.0)))
            .collect(),
        paper: fill(PAPER_TEXT),
        signal: fill(SIGNAL),
        mark: fill(MARK),
        track: fill(TRACK),
    });
}

/// The list's height: from under the tabs to over the season's track.
const LIST_PX: f32 = 650.0;

/// A row's height in a list of `n`: one line each, sharing the height.
fn row_px(n: usize, picked: bool) -> f32 {
    if picked { 90.0 } else { ((LIST_PX - 90.0) / (n as f32 - 1.0).max(1.0)).min(72.0) }
}

/// The page's root: its content is laid again when the pick or the progress changes.
#[derive(Component)]
pub(super) struct QuestPage;

pub(super) fn spawn(r: &mut ChildSpawnerCommands) {
    r.spawn((
        QuestPage,
        Pickable::IGNORE,
        BackgroundColor(GROUND),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
    ));
}

/// Whether the Quests page is up.
pub(super) fn open(state: &MenuState) -> bool {
    state.half == Half::Extraction && state.page == Page::Quests
}

pub(super) fn refresh(
    state: Res<MenuState>,
    log: Res<QuestLog>,
    fonts: Res<UiFonts>,
    front: Option<Res<FrontArt>>,
    art: Option<Res<QuestArt>>,
    mut pages: Query<(Entity, &mut Node, Ref<QuestPage>)>,
    mut laid: Local<Option<usize>>,
    mut commands: Commands,
) {
    let (Some(front), Some(art)) = (front, art) else { return };
    for (e, mut node, page) in &mut pages {
        let want = if open(&state) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        if !page.is_added() && !log.is_changed() && *laid == Some(state.quest) {
            continue;
        }
        *laid = Some(state.quest);
        commands.entity(e).despawn_children().with_children(|p| lay(p, &fonts, &front, &art, &log, state.quest));
    }
}

fn lay(p: &mut ChildSpawnerCommands, fonts: &UiFonts, front: &FrontArt, art: &QuestArt, log: &QuestLog, pick: usize) {
    let book = QuestBook::get();
    let Some(quest) = book.quests.get(pick) else { return };
    p.spawn((
        Pickable::IGNORE,
        MaterialNode(art.places[pick].clone()),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
    ));
    p.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(SIDE),
        top: px(226),
        width: px(620),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|l| {
        for (i, q) in book.quests.iter().enumerate() {
            row(l, fonts, art, book, log, q, i, i == pick);
        }
    });
    season(p, fonts, art, book, log);
    detail(p, fonts, front, book, log, quest);
}

#[allow(clippy::too_many_arguments)]
fn row(
    l: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &QuestArt,
    book: &QuestBook,
    log: &QuestLog,
    q: &Quest,
    i: usize,
    picked: bool,
) {
    let standing = log.standing(book, q);
    let tracked = log.tracked.as_ref() == Some(&q.id);
    let mark = match standing {
        _ if tracked => &art.signal,
        Standing::Done => &art.paper,
        _ => &art.mark,
    };
    let (size, color) = match (picked, standing) {
        (true, _) => (56.0, PAPER_TEXT),
        (false, Standing::Open) => (36.0, PAPER_TEXT),
        (false, Standing::Done) => (36.0, MID_TEXT),
        (false, Standing::Locked) => (36.0, DIM_TEXT),
    };
    let n = book.quests.len();
    let focus = Focus::Nav(NavItem::Quest);
    let mut e = l.spawn((
        Button,
        Click(MenuAction::Quest(i)),
        FocusTarget(focus),
        ring(),
        Node { height: px(row_px(n, picked)), align_items: AlignItems::Center, column_gap: px(22), ..default() },
    ));
    if picked {
        e.insert(FocusRing(focus));
    }
    e.with_children(|b| {
        // the mark is hollow in the mockup; here a locked or open quest's is grey
        b.spawn((
            Pickable::IGNORE,
            MaterialNode(mark.clone()),
            Node { width: px(26), height: px(28), flex_shrink: 0.0, ..default() },
        ));
        // the title, and at the right where it is or what it waits for
        let words = Node {
            flex_grow: 1.0,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        };
        b.spawn((Pickable::IGNORE, words)).with_children(|t| {
            t.spawn((title(fonts, &q.title, size, 1.0, 0.0, color), Pickable::IGNORE));
            let line = match standing {
                _ if picked => return,
                Standing::Done => "Done".into(),
                Standing::Open => q.place.clone(),
                Standing::Locked => needs(book, log, q),
            };
            let color = if standing == Standing::Locked { DIM_TEXT } else { MID_TEXT };
            t.spawn((fonts.text(line, Face::Body, 500, 20.0, color, 0.0), Pickable::IGNORE));
        });
    });
}

/// What a locked quest waits for.
fn needs(book: &QuestBook, log: &QuestLog, q: &Quest) -> String {
    let left: Vec<&Quest> = q.after.iter().filter_map(|id| book.quest(id)).filter(|b| !log.done(b)).collect();
    match left.as_slice() {
        [one] => format!("Finish {} first", one.title),
        many => format!("Finish {} others first", many.len()),
    }
}

fn season(p: &mut ChildSpawnerCommands, fonts: &UiFonts, art: &QuestArt, book: &QuestBook, log: &QuestLog) {
    p.spawn(Node {
        position_type: PositionType::Absolute,
        left: px(SIDE),
        bottom: px(112),
        width: px(560),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|s| {
        let done = log.finished(book);
        s.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|h| {
            h.spawn(fonts.text(book.season.clone(), Face::Body, 600, 22.0, PAPER_TEXT, 0.0));
            let all = book.season().count();
            let of = format!("{done} of {all} quests done");
            h.spawn(fonts.text(of, Face::Body, 500, 22.0, MID_TEXT, 0.0));
        });
        s.spawn(Node { column_gap: px(4), margin: UiRect::top(px(14)), ..default() }).with_children(|b| {
            for i in 0..book.season().count() {
                let fill = if i < done { &art.paper } else { &art.track };
                b.spawn((MaterialNode(fill.clone()), Node { height: px(14), flex_grow: 1.0, ..default() }));
            }
        });
    });
}

fn detail(
    p: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    front: &FrontArt,
    book: &QuestBook,
    log: &QuestLog,
    q: &Quest,
) {
    let standing = log.standing(book, q);
    p.spawn(Node {
        position_type: PositionType::Absolute,
        right: px(SIDE),
        bottom: px(132),
        width: px(640),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|d| {
        // a long title gets a smaller size, so it stays on one line
        let size = if q.title.chars().count() > 13 { 88.0 } else { 128.0 };
        d.spawn(title(fonts, &q.title, size, 0.9, -0.01, PAPER_TEXT));
        if standing == Standing::Done {
            d.spawn(copy_text(fonts, &q.found, 25.0, BODY_TEXT, 640.0, false, 20.0));
            if q.mission.is_some() {
                d.spawn(Node { margin: UiRect::top(px(32)), ..default() })
                    .with_children(|g| start_button(g, fonts, front, "Play it again"));
            }
            return;
        }
        d.spawn(copy_text(fonts, &q.story, 25.0, BODY_TEXT, 640.0, false, 20.0));
        d.spawn(Node { flex_direction: FlexDirection::Column, margin: UiRect::top(px(24)), ..default() })
            .with_children(|s| {
                let done = log.steps_done(q);
                for (i, step) in q.steps.iter().enumerate() {
                    let over = i < done;
                    let (number, body) = if over { (PAPER_TEXT, MID_TEXT) } else { (SIGNAL, BODY_TEXT) };
                    s.spawn(Node { padding: UiRect::vertical(px(8)), ..default() }).with_children(|l| {
                        let n = if over { "Done".to_string() } else { (i + 1).to_string() };
                        l.spawn((
                            fonts.text(n, Face::Body, 600, 25.0, number, 0.0),
                            Node { width: px(if done > 0 { 76 } else { 40 }), flex_shrink: 0.0, ..default() },
                        ));
                        l.spawn(fonts.text(step.text.clone(), Face::Body, 500, 25.0, body, 0.0));
                    });
                }
            });
        if standing == Standing::Locked {
            d.spawn(copy_text(fonts, &needs(book, log, q), 23.0, MID_TEXT, 640.0, false, 24.0));
            return;
        }
        d.spawn(Node { align_items: AlignItems::Center, column_gap: px(34), margin: UiRect::top(px(32)), ..default() })
            .with_children(|g| {
                if q.mission.is_some() {
                    start_button(g, fonts, front, "Start the quest");
                    g.spawn(fonts.text("Alone and offline", Face::Body, 500, 23.0, MID_TEXT, 0.0));
                    return;
                }
                start_button(g, fonts, front, "Start a raid");
                if log.tracked.as_ref() == Some(&q.id) {
                    g.spawn(fonts.text("Tracked", Face::Body, 600, 23.0, MID_TEXT, 0.0));
                } else {
                    let track = Focus::Nav(NavItem::Track);
                    g.spawn(text_button(fonts, "Track", 23.0, PAPER_TEXT, MenuAction::Nav(NavItem::Track), track));
                }
            });
    });
}

/// The mission the start button plays: the picked quest's, when it is one.
pub(super) fn mission(state: &MenuState) -> Option<&'static str> {
    QuestBook::get().quests.get(state.quest).filter(|_| open(state))?.mission.as_deref()
}

/// TRACK follows the picked quest, and so does starting a raid from its page.
pub(super) fn actions(mut actions: MessageReader<MenuAction>, state: Res<MenuState>, mut log: ResMut<QuestLog>) {
    for a in actions.read() {
        if matches!(a, MenuAction::Nav(NavItem::Track | NavItem::Play)) && open(&state) {
            let book = QuestBook::get();
            if let Some(q) = book.quests.get(state.quest)
                && log.tracked.as_ref() != Some(&q.id)
            {
                log.track(book, &q.id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_quest_says_what_it_waits_for() {
        let book = QuestBook::get();
        let log = QuestLog::default();
        assert_eq!(needs(book, &log, book.quest("unmarked_cable").unwrap()), "Finish Cold chain first");
        assert_eq!(needs(book, &log, book.quest("berth_zero").unwrap()), "Finish 5 others first");
    }

    #[test]
    fn the_list_stays_over_the_season() {
        for n in 1..=12 {
            let list = row_px(n, true) + (n as f32 - 1.0) * row_px(n, false);
            assert!(list <= LIST_PX + 1.0 && row_px(n, false) >= 44.0, "{n}: {list}");
        }
    }

    #[test]
    fn every_quest_has_its_picture() {
        for q in &QuestBook::get().quests {
            let file = crate::config::assets_root().join(format!("ui/menu/quests/{}.jpg", q.id));
            assert!(file.is_file(), "{}", file.display());
        }
    }
}
