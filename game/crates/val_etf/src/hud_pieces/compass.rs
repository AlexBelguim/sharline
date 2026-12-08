//! The compass (mockup 02): a heading tape on an ink slab at the top centre. Ticks every few degrees, the bearings
//! on the longer ones (the cardinals and intercardinals by name), your heading in a paper chip under the middle, and
//! the objectives and extracts as diamonds in their colour (riding the tape's ends when they are behind you), each
//! with its distance. Sizes: `hud.ron` `compass`.

use super::{CompassData, Marks, ground_distance, hud_data, marks, metres};
use crate::hud::HudSafeArea;
use crate::minimap::Snap;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;

/// Your heading in degrees from the minimap's yaw: 0 north, 90 east, clockwise, in 0..360.
pub fn heading_deg(yaw: f32) -> f32 {
    (-yaw.to_degrees()).rem_euclid(360.0)
}

/// The bearing from `from` to `to` along the ground (0 north = −Z, 90 east = +X), in 0..360.
pub fn bearing_deg(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    d.x.atan2(-d.z).to_degrees().rem_euclid(360.0)
}

/// How far `bearing` is right of `heading` (negative: left), in −180..180.
pub fn rel_deg(bearing: f32, heading: f32) -> f32 {
    let r = (bearing - heading).rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// A tick on the tape.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    /// Its bearing, 0..360.
    pub deg: f32,
    /// From the tape's left edge (px).
    pub x: f32,
    pub major: bool,
    /// The cardinals and intercardinals by name, other major ticks by bearing; none on minor ticks.
    pub label: Option<String>,
}

/// A bearing's name on the tape.
pub fn bearing_label(deg: f32) -> String {
    let d = deg.round().rem_euclid(360.0) as i32;
    match d {
        0 => "N".into(),
        45 => "NE".into(),
        90 => "E".into(),
        135 => "SE".into(),
        180 => "S".into(),
        225 => "SW".into(),
        270 => "W".into(),
        315 => "NW".into(),
        _ => format!("{d}"),
    }
}

/// The ticks the tape shows at `heading`, left to right.
pub fn ticks(c: &CompassData, heading: f32) -> Vec<Tick> {
    let half = c.width / 2.0 / c.px_per_deg;
    let first = ((heading - half) / c.tick_every_deg).ceil() as i64;
    let last = ((heading + half) / c.tick_every_deg).floor() as i64;
    (first..=last)
        .map(|k| {
            let d = k as f32 * c.tick_every_deg;
            let deg = d.rem_euclid(360.0);
            let near = |step: f32| {
                let r = deg.rem_euclid(step);
                r < 0.01 || step - r < 0.01
            };
            let major = near(c.major_every_deg) || near(45.0);
            Tick {
                deg,
                x: (d - heading) * c.px_per_deg + c.width / 2.0,
                major,
                label: major.then(|| bearing_label(deg)),
            }
        })
        .collect()
}

/// How many tick slots the tape needs (the most ticks it can show, with one to spare).
pub fn tick_slots(c: &CompassData) -> usize {
    (c.width / c.px_per_deg / c.tick_every_deg).ceil() as usize + 2
}

/// Where a mark sits on the tape (px from the left edge), clamped to the ends when it is outside the tape's view,
/// and whether it was clamped.
pub fn mark_x(c: &CompassData, rel: f32) -> (f32, bool) {
    let half = c.width / 2.0;
    let x = rel * c.px_per_deg;
    let edge = half - c.marker_size;
    if x.abs() > edge { (half + edge * x.signum(), true) } else { (half + x, false) }
}

/// The most marks the tape shows.
const MARKS: usize = 10;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Slot {
    Root,
    Tick(usize),
    TickLine(usize),
    Mark(usize),
    MarkDot(usize),
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SlotText {
    Heading,
    Tick(usize),
    MarkDist(usize),
}

pub(super) fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<Slot>>,
) {
    let c = &hud_data().compass;
    if !c.enabled || !have.is_empty() {
        return;
    }
    let (Some(fonts), Some(area)) = (fonts, area.iter().next()) else { return };
    let g = &kit::theme().geometry;
    let root = commands
        .spawn((
            Slot::Root,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                display: Display::None,
                ..kit::abs(Some(0.0), None, Some(c.top), None)
            },
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    // the tape: an ink slab (the HUD's surface), clipped
    let tape = commands
        .spawn((
            kit::panel_bg(
                Node { width: px(c.width), height: px(c.height), overflow: Overflow::clip(), ..default() },
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    for i in 0..tick_slots(c) {
        let tick = commands
            .spawn((
                Slot::Tick(i),
                Node {
                    width: px(40),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexEnd,
                    ..kit::abs(Some(0.0), None, Some(0.0), None)
                },
                Pickable::IGNORE,
                ChildOf(tape),
            ))
            .id();
        commands.spawn((
            SlotText::Tick(i),
            fonts.text("", Face::Display, 700, 14.0, kit::ON_INK, 0.06),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
            ChildOf(tick),
        ));
        commands.spawn((
            Slot::TickLine(i),
            Node { width: px(2), height: px(8), margin: UiRect::top(px(2)), ..default() },
            BackgroundColor(kit::ON_INK_MID),
            Pickable::IGNORE,
            ChildOf(tick),
        ));
    }
    // the middle: a paper notch
    commands.spawn((
        Node { width: px(3), height: px(14), ..kit::abs(Some(c.width / 2.0 - 1.5 - g.line), None, None, Some(0.0)) },
        BackgroundColor(kit::PAPER),
        Pickable::IGNORE,
        ChildOf(tape),
    ));
    for i in 0..MARKS {
        let mark = commands
            .spawn((
                Slot::Mark(i),
                Node {
                    width: px(60),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..kit::abs(Some(0.0), None, Some(c.height + 2.0), None)
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        // a diamond: a small square turned 45 degrees, its colour with an ink line
        commands.spawn((
            Slot::MarkDot(i),
            Node {
                width: px(c.marker_size),
                height: px(c.marker_size),
                border: UiRect::all(px(g.line_thin)),
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(45.0)),
            BackgroundColor(kit::PAPER),
            BorderColor::all(kit::INK_COLOR),
            Pickable::IGNORE,
            ChildOf(mark),
        ));
        commands.spawn((
            Node {
                margin: UiRect::top(px(4)),
                padding: UiRect::axes(px(5), px(0)),
                border_radius: BorderRadius::all(px(g.radius_small)),
                ..default()
            },
            BackgroundColor(kit::INK_COLOR),
            Pickable::IGNORE,
            ChildOf(mark),
            children![(SlotText::MarkDist(i), fonts.text("", Face::Display, 700, 12.0, kit::ON_INK, 0.06))],
        ));
    }
    // your heading: three digits in a paper chip under the middle
    commands.spawn((
        Node {
            margin: UiRect::top(px(-g.line_thin)),
            padding: UiRect::axes(px(8), px(0)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BackgroundColor(kit::PAPER),
        BorderColor::all(kit::INK_COLOR),
        Pickable::IGNORE,
        ChildOf(root),
        children![(SlotText::Heading, fonts.text("000", Face::Display, 700, 15.0, kit::INK_COLOR, 0.08))],
    ));
}

#[allow(clippy::type_complexity)]
pub(super) fn update(
    snap: Res<Snap>,
    mut nodes: Query<(&Slot, &mut Node)>,
    mut fills: Query<(&Slot, &mut BackgroundColor)>,
    mut texts: Query<(&SlotText, &mut Text)>,
) {
    let c = &hud_data().compass;
    let m: Option<Marks> = marks(&snap);
    let Some(m) = m else {
        for (s, mut n) in &mut nodes {
            if *s == Slot::Root && n.display != Display::None {
                n.display = Display::None;
            }
        }
        return;
    };
    let heading = heading_deg(m.yaw);
    let ts = ticks(c, heading);
    // the marks on the tape, nearest first (so the nearest wins the slots)
    let mut near: Vec<(f32, f32, Color)> = m
        .list
        .iter()
        .map(|k| {
            let d = ground_distance(m.pos, k.at);
            let (x, _) = mark_x(c, rel_deg(bearing_deg(m.pos, k.at), heading));
            (d, x, k.color)
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(MARKS);
    let on: Vec<(f32, Color, String)> = near
        .into_iter()
        .map(|(d, x, col)| (x, col, if d >= c.distance_from_m { metres(d) } else { String::new() }))
        .collect();
    for (s, mut n) in &mut nodes {
        match *s {
            Slot::Root => {
                if n.display != Display::Flex {
                    n.display = Display::Flex;
                }
            }
            Slot::Tick(i) => match ts.get(i) {
                Some(t) => {
                    n.left = px(t.x - 20.0);
                    n.display = Display::Flex;
                }
                None => n.display = Display::None,
            },
            Slot::TickLine(i) => {
                let major = ts.get(i).is_some_and(|t| t.major);
                n.height = px(if major { 14.0 } else { 7.0 });
            }
            Slot::Mark(i) => match on.get(i) {
                Some((x, ..)) => {
                    // The slot (60 wide) sits in the root, which centres the tape: from the root's middle.
                    n.left = percent(50);
                    n.margin = UiRect::left(px(x - c.width / 2.0 - 30.0));
                    n.display = Display::Flex;
                }
                None => n.display = Display::None,
            },
            Slot::MarkDot(_) => {}
        }
    }
    for (s, mut bg) in &mut fills {
        match *s {
            Slot::MarkDot(i) => {
                if let Some((_, col, _)) = on.get(i)
                    && bg.0 != *col
                {
                    bg.0 = *col;
                }
            }
            Slot::TickLine(i) => {
                let col = if ts.get(i).is_some_and(|t| t.major) { kit::ON_INK } else { kit::ON_INK_MID };
                if bg.0 != col {
                    bg.0 = col;
                }
            }
            _ => {}
        }
    }
    for (s, mut t) in &mut texts {
        let want = match *s {
            SlotText::Heading => format!("{:03}", heading.round() as i32 % 360),
            SlotText::Tick(i) => ts.get(i).and_then(|t| t.label.clone()).unwrap_or_default(),
            SlotText::MarkDist(i) => on.get(i).map(|(_, _, d)| d.clone()).unwrap_or_default(),
        };
        if t.0 != want {
            t.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> CompassData {
        hud_data().compass.clone()
    }

    /// The heading follows the minimap's yaw (0 north, growing to the left) and reads clockwise.
    #[test]
    fn heading_reads_clockwise_from_north() {
        assert!((heading_deg(0.0) - 0.0).abs() < 1e-4);
        // turning right by 90 degrees (yaw −π/2) faces east
        assert!((heading_deg(-std::f32::consts::FRAC_PI_2) - 90.0).abs() < 1e-3);
        assert!((heading_deg(std::f32::consts::FRAC_PI_2) - 270.0).abs() < 1e-3);
        // the yaw's own forward is the heading's bearing
        let yaw = -0.7f32;
        let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        assert!((bearing_deg(Vec3::ZERO, forward) - heading_deg(yaw)).abs() < 1e-3);
    }

    #[test]
    fn bearings_and_relative_angles() {
        assert!((bearing_deg(Vec3::ZERO, Vec3::new(0.0, 0.0, -5.0)) - 0.0).abs() < 1e-4, "north is −Z");
        assert!((bearing_deg(Vec3::ZERO, Vec3::new(5.0, 3.0, 0.0)) - 90.0).abs() < 1e-4, "east is +X");
        assert!((bearing_deg(Vec3::ZERO, Vec3::new(0.0, 0.0, 5.0)) - 180.0).abs() < 1e-4);
        assert!((rel_deg(10.0, 350.0) - 20.0).abs() < 1e-4, "across north");
        assert!((rel_deg(350.0, 10.0) + 20.0).abs() < 1e-4);
        assert!((rel_deg(190.0, 10.0) - 180.0).abs() < 1e-4);
    }

    /// The ticks sit evenly, the middle one at the tape's middle, the cardinals named, and they always fit their
    /// slots.
    #[test]
    fn the_tape_ticks_fit_and_name_the_cardinals() {
        let c = data();
        for heading in [0.0, 3.3, 44.9, 90.0, 181.7, 359.9] {
            let ts = ticks(&c, heading);
            assert!(ts.len() <= tick_slots(&c), "{heading}: {} ticks", ts.len());
            assert!(ts.iter().all(|t| t.x >= -0.01 && t.x <= c.width + 0.01), "{heading}");
            for w in ts.windows(2) {
                assert!((w[1].x - w[0].x - c.tick_every_deg * c.px_per_deg).abs() < 0.01);
            }
        }
        let at_north = ticks(&c, 0.0);
        let n = at_north.iter().find(|t| t.deg == 0.0).unwrap();
        assert_eq!(n.label.as_deref(), Some("N"));
        assert!((n.x - c.width / 2.0).abs() < 0.01, "north under the middle when facing north");
        assert!(at_north.iter().any(|t| t.label.as_deref() == Some("NE")));
        assert!(at_north.iter().any(|t| t.label.as_deref() == Some("NW")));
        assert_eq!(bearing_label(30.0), "30");
        assert_eq!(bearing_label(360.0), "N");
    }

    /// A mark behind you rides the nearer end of the tape.
    #[test]
    fn marks_outside_the_view_ride_the_ends() {
        let c = data();
        assert_eq!(mark_x(&c, 0.0), (c.width / 2.0, false));
        let (x, clamped) = mark_x(&c, 170.0);
        assert!(clamped && x > c.width / 2.0 && x <= c.width);
        let (x, clamped) = mark_x(&c, -170.0);
        assert!(clamped && x < c.width / 2.0 && x >= 0.0);
    }
}
