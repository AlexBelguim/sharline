//! The quest and objective tracker, right-aligned under the kill feed: the title, then a line per step (what is done
//! dimmed, the live step bright, the rest quieter) with its count or how far it is in orange. A mode with steps fills
//! [`HudTracker`]; without steps the tracker lists the mode's objectives (FRONTLINE's posts) with their distance.
//! Hidden when there is nothing to track. Sizes: `hud.ron` `tracker`.

use super::style::{self, MID, PAPER, SIGNAL};
use super::{FEED_ROW_PX, Marks, TrackerData, ground_distance, hud_data, marks, metres};
use crate::hud::HudSafeArea;
use crate::minimap::Snap;
use crate::settings::Settings;
use crate::ui_kit::{self as kit, UiFonts};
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
                sub: s.sub.clone().or_else(|| (s.state == StepState::Optional).then(|| "Optional".to_string())),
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
    let root = commands
        .spawn((
            TrackerRoot,
            Node {
                max_width: px(t.width),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                display: Display::None,
                ..kit::abs(None, Some(4.0), Some(t.top), None)
            },
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    commands.spawn((TrackerTitle, style::title(&fonts, "", 38.0, PAPER), Pickable::IGNORE, ChildOf(root)));
    commands.spawn((
        TrackerRows,
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: px(6), ..default() },
        Pickable::IGNORE,
        ChildOf(root),
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut commands: Commands,
    snap: Res<Snap>,
    tracker: Res<HudTracker>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<Settings>>,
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
    // under as many kill feed lines as the player asked for
    let lines = settings.map_or(0, |s| s.hud.kill_feed.lines());
    let top = px(t.top + lines as f32 * FEED_ROW_PX);
    if node.top != top {
        node.top = top;
    }
    let head = tracker.title.clone().unwrap_or_else(|| t.title.clone());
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
    commands.entity(list).with_children(|l| {
        for r in &want {
            let (ink, right) = match r.state {
                StepState::Done => (MID.with_alpha(0.6), MID.with_alpha(0.6)),
                StepState::Active => (PAPER, SIGNAL),
                StepState::Todo => (MID, SIGNAL),
                StepState::Optional => (MID, MID),
            };
            l.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() })
                .with_children(|c| {
                    c.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(
                        |row| {
                            row.spawn(style::body(&fonts, r.text.clone(), 21.0, ink));
                            if !r.right.is_empty() {
                                row.spawn(style::body(&fonts, r.right.clone(), 21.0, right));
                            }
                        },
                    );
                    if let Some(sub) = &r.sub {
                        c.spawn(style::body(&fonts, style::sentence(sub), 17.0, MID));
                    }
                });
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
        assert_eq!(r[0].right, "50 m");
        assert!(rows(t, &HudTracker::default(), None).is_empty(), "no match: nothing to track");
    }

    /// A mode's steps: done first, then the live one, the rest, the optional ones last (marked optional); a count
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
        assert_eq!(r[3].right, "38 m");
        assert_eq!(r[3].sub.as_deref(), Some("Optional"));
        let many = HudTracker { title: None, steps: vec![Step::default(); 20] };
        assert_eq!(rows(t, &many, None).len(), t.max_rows);
    }
}
