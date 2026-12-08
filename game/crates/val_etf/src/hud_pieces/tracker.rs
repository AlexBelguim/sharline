//! The objective tracker (mockup 02): an ink slab at the top right with a paper title tab and one row per step: a
//! state box (done green, the live step sky blue, the rest empty), the step and its line, and on the right its count
//! or how far it is. A mode with steps fills [`HudTracker`]; without steps the tracker lists the mode's objectives
//! (FRONTLINE's posts) with their distance. Hidden when there is nothing to track. Sizes: `hud.ron` `tracker`.

use super::{Marks, TrackerData, ground_distance, hud_data, marks, metres};
use crate::hud::HudSafeArea;
use crate::minimap::Snap;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;

/// Where a step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepState {
    Done,
    /// The step being played now.
    Active,
    #[default]
    Todo,
    /// A bonus step (listed last, under a rule).
    Optional,
}

/// One step of a mode's objectives.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Step {
    pub text: String,
    /// A line under it ("UPLINK IN PROGRESS").
    pub sub: Option<String>,
    pub state: StepState,
    /// A count on the right ("3/3"); else its distance when it has a place.
    pub count: Option<String>,
    pub at: Option<Vec3>,
}

/// A mode's objective steps and their title ("ACT 1 · COLD IRON"). Empty: the tracker lists the objectives.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
pub struct HudTracker {
    pub title: Option<String>,
    pub steps: Vec<Step>,
}

/// A row as drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub state: StepState,
    pub text: String,
    pub sub: Option<String>,
    pub right: String,
}

/// The rows to draw: the mode's steps (done, the live one, the rest, then the optional ones), else its objectives
/// nearest first; at most `max`.
pub(crate) fn rows(t: &TrackerData, tracker: &HudTracker, m: Option<&Marks>) -> Vec<Row> {
    let dist = |at: Option<Vec3>| match (at, m) {
        (Some(at), Some(m)) => metres(ground_distance(m.pos, at)),
        _ => String::new(),
    };
    let mut out: Vec<Row> = if tracker.steps.is_empty() {
        let Some(m) = m else { return Vec::new() };
        let mut objs: Vec<_> = m.list.iter().filter(|k| !k.extract).collect();
        objs.sort_by(|a, b| ground_distance(m.pos, a.at).total_cmp(&ground_distance(m.pos, b.at)));
        objs.iter()
            .map(|k| Row { state: StepState::Todo, text: k.label.clone(), sub: None, right: dist(Some(k.at)) })
            .collect()
    } else {
        let order = |s: StepState| match s {
            StepState::Done => 0,
            StepState::Active => 1,
            StepState::Todo => 2,
            StepState::Optional => 3,
        };
        let mut steps: Vec<&Step> = tracker.steps.iter().collect();
        steps.sort_by_key(|s| order(s.state));
        steps
            .into_iter()
            .map(|s| Row {
                state: s.state,
                text: s.text.clone(),
                sub: s.sub.clone().or_else(|| (s.state == StepState::Optional).then(|| "OPTIONAL".to_string())),
                right: s.count.clone().unwrap_or_else(|| dist(s.at)),
            })
            .collect()
    };
    out.truncate(t.max_rows);
    out
}

#[derive(Component)]
pub(super) struct TrackerRoot;

#[derive(Component)]
pub(super) struct TrackerTitle;

#[derive(Component)]
pub(super) struct TrackerRows;

pub(super) fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<TrackerRoot>>,
) {
    let t = &hud_data().tracker;
    if !t.enabled || !have.is_empty() {
        return;
    }
    let (Some(fonts), Some(area)) = (fonts, area.iter().next()) else { return };
    let g = &kit::theme().geometry;
    let root = commands
        .spawn((
            TrackerRoot,
            kit::panel_bg(
                Node {
                    width: px(t.width),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect { left: px(16), right: px(16), top: px(22), bottom: px(12) },
                    display: Display::None,
                    ..kit::abs(None, Some(0.0), Some(t.top), None)
                },
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    // the title: a paper tab on the slab's top edge
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(14),
            top: px(-g.tab_head_height / 2.0 - g.line),
            height: px(g.tab_head_height),
            padding: UiRect::horizontal(px(12)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(kit::PAPER),
        BorderColor::all(kit::INK_COLOR),
        Pickable::IGNORE,
        ChildOf(root),
        children![(TrackerTitle, fonts.text("", Face::Display, 700, 15.0, kit::INK_COLOR, 0.14))],
    ));
    commands.spawn((
        TrackerRows,
        Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() },
        Pickable::IGNORE,
        ChildOf(root),
    ));
}

/// A row's state box.
fn state_box(state: StepState) -> impl Bundle {
    let g = &kit::theme().geometry;
    let (fill, line) = match state {
        StepState::Done => (kit::ALLY, kit::INK_COLOR),
        StepState::Active => (kit::SKY, kit::INK_COLOR),
        StepState::Todo => (Color::NONE, kit::ON_INK_MID),
        StepState::Optional => (Color::NONE, kit::ON_INK_LOW),
    };
    (
        Node {
            width: px(20),
            height: px(20),
            flex_shrink: 0.0,
            margin: UiRect::top(px(2)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(line),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut commands: Commands,
    snap: Res<Snap>,
    tracker: Res<HudTracker>,
    fonts: Option<Res<UiFonts>>,
    mut root: Query<&mut Node, With<TrackerRoot>>,
    mut title: Query<&mut Text, With<TrackerTitle>>,
    list: Query<Entity, With<TrackerRows>>,
    mut drawn: Local<Option<Vec<Row>>>,
) {
    let t = &hud_data().tracker;
    let Some(fonts) = fonts else { return };
    let m = marks(&snap);
    let want = rows(t, &tracker, m.as_ref());
    let Ok(mut node) = root.single_mut() else { return };
    let display = if want.is_empty() { Display::None } else { Display::Flex };
    if node.display != display {
        node.display = display;
    }
    let head = tracker.title.clone().unwrap_or_else(|| t.title.clone()).to_uppercase();
    for mut tx in &mut title {
        if tx.0 != head {
            tx.0.clone_from(&head);
        }
    }
    if drawn.as_ref() == Some(&want) {
        return;
    }
    let Ok(list) = list.single() else { return };
    commands.entity(list).despawn_related::<Children>();
    let g = &kit::theme().geometry;
    commands.entity(list).with_children(|l| {
        let mut ruled = false;
        for r in &want {
            if r.state == StepState::Optional && !ruled {
                ruled = true;
                l.spawn((
                    Node { height: px(g.line_thin), margin: UiRect::vertical(px(2)), ..default() },
                    BackgroundColor(kit::ON_INK_LOW),
                ));
            }
            let (ink, sub_ink) = match r.state {
                StepState::Done => (kit::ON_INK_LOW, kit::ON_INK_LOW),
                StepState::Active => (kit::ON_INK, kit::SKY_3),
                StepState::Todo => (kit::ON_INK, kit::ON_INK_MID),
                StepState::Optional => (kit::ON_INK_MID, kit::ON_INK_LOW),
            };
            l.spawn(Node { column_gap: px(12), align_items: AlignItems::FlexStart, ..default() }).with_children(
                |row| {
                    row.spawn(state_box(r.state));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        row_gap: px(2),
                        ..default()
                    })
                    .with_children(|c| {
                        c.spawn(fonts.text(r.text.clone(), Face::Display, 700, 18.0, ink, 0.02));
                        if let Some(sub) = &r.sub {
                            c.spawn(fonts.text(sub.to_uppercase(), Face::Display, 700, 12.0, sub_ink, 0.12));
                        }
                    });
                    row.spawn((
                        fonts.text(r.right.clone(), Face::Display, 700, 14.0, kit::ON_INK_MID, 0.06),
                        TextLayout::no_wrap(),
                        Node { margin: UiRect::top(px(3)), ..default() },
                    ));
                },
            );
        }
    });
    *drawn = Some(want);
}

#[cfg(test)]
mod tests {
    use super::super::Mark;
    use super::*;

    fn marks_at(list: &[(&str, Vec3, bool)]) -> Marks {
        Marks {
            pos: Vec3::ZERO,
            yaw: 0.0,
            list: list
                .iter()
                .map(|(l, at, x)| Mark {
                    key: l.to_string(),
                    label: l.to_string(),
                    at: *at,
                    color: Color::WHITE,
                    extract: *x,
                })
                .collect(),
        }
    }

    /// With no steps, the tracker lists the objectives (not the extracts), nearest first, with their distance.
    #[test]
    fn objectives_fill_the_tracker_nearest_first() {
        let t = &hud_data().tracker;
        let m = marks_at(&[
            ("POST C", Vec3::new(0.0, 0.0, -120.0), false),
            ("POST B", Vec3::new(30.0, 0.0, 40.0), false),
            ("NORTH QUAY", Vec3::new(5.0, 0.0, 0.0), true),
        ]);
        let r = rows(t, &HudTracker::default(), Some(&m));
        assert_eq!(r.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["POST B", "POST C"]);
        assert_eq!(r[0].right, "50 M");
        assert!(rows(t, &HudTracker::default(), None).is_empty(), "no match: nothing to track");
    }

    /// A mode's steps: done first, then the live one, the rest, the optional ones last (marked OPTIONAL); a count
    /// wins over a distance; at most `max_rows`.
    #[test]
    fn steps_order_and_cap() {
        let t = &hud_data().tracker;
        let step = |text: &str, state, count: Option<&str>, at: Option<Vec3>| Step {
            text: text.into(),
            sub: None,
            state,
            count: count.map(Into::into),
            at,
        };
        let tracker = HudTracker {
            title: Some("Act 1 · Cold iron".into()),
            steps: vec![
                step("Crack the safe", StepState::Optional, None, Some(Vec3::new(0.0, 0.0, 38.0))),
                step("Beam out", StepState::Active, None, None),
                step("Restore power", StepState::Done, None, None),
                step("Recover the drives", StepState::Done, Some("3/3"), None),
            ],
        };
        let m = marks_at(&[]);
        let r = rows(t, &tracker, Some(&m));
        let states: Vec<StepState> = r.iter().map(|r| r.state).collect();
        assert_eq!(states, [StepState::Done, StepState::Done, StepState::Active, StepState::Optional]);
        assert_eq!(r[1].right, "3/3");
        assert_eq!(r[3].right, "38 M");
        assert_eq!(r[3].sub.as_deref(), Some("OPTIONAL"));
        let many = HudTracker { title: None, steps: vec![Step::default(); 20] };
        assert_eq!(rows(t, &many, None).len(), t.max_rows);
    }
}
