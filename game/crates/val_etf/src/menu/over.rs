//! The pages over the menu, "Join a friend" and "Match options" (DIRECTION_LOG 84), in the Quests page's shape: a navy
//! side with the page's title and its way on, cut by the wordmark's slash from the picked half's picture, which is
//! darker here because settings stand on it. No boxes: a label over each control, and orange under what is on.

use super::front::{BODY_TEXT, FrontArt, Half, MID_TEXT, PAPER_TEXT, SIDE, Underlined, copy_text, text_button, title};
use super::quests::PlaceMaterial;
use super::{Focus, FocusTarget, MenuAction, MenuState, Sub, ring};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::text::LineHeight;

/// Where the right side's column starts, and how wide it is.
pub(super) const RIGHT_X: f32 = 1080.0;
pub(super) const RIGHT_W: f32 = 768.0;
/// The navy side's column (the slash takes the rest at the page's foot).
pub(super) const LEFT_W: f32 = 540.0;

/// How much darker the picture is under the settings.
const SHADE: f32 = 0.62;

/// The two halves' pictures as an over-page's ground.
#[derive(Resource)]
pub(super) struct OverArt {
    extraction: Handle<PlaceMaterial>,
    casual: Handle<PlaceMaterial>,
}

impl OverArt {
    fn of(&self, half: Half) -> &Handle<PlaceMaterial> {
        if half == Half::Extraction { &self.extraction } else { &self.casual }
    }
}

/// One of the two pages.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct OverPage(Sub);

/// An over-page's picture.
#[derive(Component)]
pub(super) struct OverPicture;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut places: ResMut<Assets<PlaceMaterial>>) {
    let mut ground = |file: &'static str| places.add(PlaceMaterial::new(server.load(file), SHADE));
    commands.insert_resource(OverArt {
        extraction: ground("ui/menu/extraction.jpg"),
        casual: ground("ui/menu/casual.jpg"),
    });
}

/// The page for `sub`: its ground, BACK and its title, then `body`.
pub(super) fn spawn(
    r: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &OverArt,
    state: &MenuState,
    sub: Sub,
    name: &str,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    r.spawn((
        OverPage(sub),
        ZIndex(12),
        // the menu under it gets no clicks
        Interaction::None,
        bevy::ui::FocusPolicy::Block,
        BackgroundColor(super::front::GROUND),
        Node {
            display: shown(state, sub),
            width: percent(100),
            height: percent(100),
            overflow: Overflow::clip(),
            ..abs(Some(0.0), None, Some(0.0), None)
        },
    ))
    .with_children(|p| {
        p.spawn((
            OverPicture,
            Pickable::IGNORE,
            MaterialNode(art.of(state.half).clone()),
            Node { width: percent(100), height: percent(100), ..abs(Some(0.0), None, Some(0.0), None) },
        ));
        p.spawn(Node {
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..abs(Some(SIDE), None, Some(44.0), None)
        })
        .with_children(|b| {
            let back = Focus::Nav(super::NavItem::sub(sub));
            b.spawn(text_button(fonts, "Back", 21.0, PAPER_TEXT, MenuAction::CloseModal, back));
            b.spawn(fonts.text("Esc", Face::Body, 500, 19.0, MID_TEXT, 0.0));
        });
        p.spawn((
            Node { ..abs(Some(SIDE), None, Some(118.0), None) },
            children![title(fonts, name, 104.0, 0.95, -0.01, PAPER_TEXT)],
        ));
        body(p);
    });
}

fn shown(state: &MenuState, sub: Sub) -> Display {
    if state.open && state.sub == sub { Display::Flex } else { Display::None }
}

pub(super) fn visuals(
    state: Res<MenuState>,
    art: Option<Res<OverArt>>,
    mut pages: Query<(&OverPage, &mut Node)>,
    mut pictures: Query<&mut MaterialNode<PlaceMaterial>, With<OverPicture>>,
) {
    if !state.is_changed() {
        return;
    }
    for (p, mut node) in &mut pages {
        node.display = shown(&state, p.0);
    }
    let Some(art) = art else { return };
    for mut m in &mut pictures {
        m.0 = art.of(state.half).clone();
    }
}

/// A column of settings: on the navy side under the title, or on the picture.
pub(super) fn column(left: f32, top: f32, width: f32) -> Node {
    Node { width: px(width), flex_direction: FlexDirection::Column, ..abs(Some(left), None, Some(top), None) }
}

/// What a control sets, over it.
pub(super) fn label(fonts: &UiFonts, text: &str, top: f32) -> impl Bundle {
    (fonts.text(text, Face::Body, 500, 19.0, MID_TEXT, 0.0), Node { margin: UiRect::top(px(top)), ..default() })
}

/// The line under a control. `lines`: the room it keeps, so nothing below moves when its text changes.
pub(super) fn help(fonts: &UiFonts, text: &str, width: f32, lines: f32) -> impl Bundle {
    (
        fonts.text_line(text, Face::Body, 500, 19.0, MID_TEXT, 0.0, LineHeight::Px(26.0)),
        Node { max_width: px(width), margin: UiRect::top(px(8)), min_height: px(lines * 26.0), ..default() },
    )
}

/// A row of choices, as it is laid.
pub(super) fn choice_row() -> Node {
    Node { flex_wrap: FlexWrap::Wrap, column_gap: px(32), margin: UiRect::top(px(2)), ..default() }
}

/// A row of choices; put the control's own marker and [`SegValue`] on it.
pub(super) fn choices(focus: Focus) -> impl Bundle {
    (super::FocusRing(focus), ring(), choice_row())
}

/// One choice as it looks: quiet until it is on, then paper with the orange line.
pub(super) fn option(fonts: &UiFonts, text: &str, i: usize, on: bool) -> impl Bundle {
    (
        Button,
        SegOption(i),
        Underlined::Choice,
        Active(on),
        Looks::ink(MID_TEXT, PAPER_TEXT, PAPER_TEXT),
        Node { height: px(46), align_items: AlignItems::Center, border: UiRect::bottom(px(3)), ..default() },
        children![(fonts.text(text, Face::Body, 600, 24.0, MID_TEXT, 0.0), Ink, TextLayout::no_wrap())],
    )
}

/// One of the menu's choices.
pub(super) fn choice(fonts: &UiFonts, text: &str, i: usize, on: bool, focus: Focus) -> impl Bundle {
    (option(fonts, text, i, on), FocusTarget(focus))
}

/// − value +, on the page's own ground.
pub(super) fn stepper(fonts: &UiFonts, value: i32, min: i32, max: i32, step: i32) -> impl Bundle {
    let cell = |w: f32| Node {
        width: px(w),
        height: px(46),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let key = |text: &'static str, by: i32| {
        (
            Button,
            StepperButton(by),
            Looks::ink(MID_TEXT, PAPER_TEXT, PAPER_TEXT),
            cell(40.0),
            children![(fonts.text(text, Face::Body, 600, 30.0, MID_TEXT, 0.0), Ink)],
        )
    };
    (
        Node { margin: UiRect::left(px(-12)), ..default() },
        StepperValue { value, min, max, step },
        children![
            key("−", -1),
            (
                cell(56.0),
                children![(StepperText, fonts.text(value.to_string(), Face::Display, 700, 34.0, PAPER_TEXT, 0.0))]
            ),
            key("+", 1),
        ],
    )
}

/// A text field: the value over a line (which turns red when it is wrong).
pub(super) fn field_line(width: f32, height: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            border: UiRect::bottom(px(2)),
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        BorderColor::all(FIELD_LINE),
    )
}

pub(super) const FIELD_LINE: Color = MID_TEXT;

/// The page's way on, at the foot of the navy side.
pub(super) fn foot(
    p: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    art: &FrontArt,
    text: &str,
    action: MenuAction,
    focus: Focus,
    marker: impl Bundle,
) {
    p.spawn(Node { ..abs(Some(SIDE), None, None, Some(84.0)) }).with_children(|b| {
        super::front::cta(b, fonts, art, text, action, focus, marker);
    });
}

/// The page's own sentence under its title.
pub(super) fn intro(fonts: &UiFonts, text: &str) -> impl Bundle {
    copy_text(fonts, text, 24.0, BODY_TEXT, LEFT_W + 60.0, false, 0.0)
}
