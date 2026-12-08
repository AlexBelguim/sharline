//! The countdown slab (mockup 02's uplink): an ink slab at the top centre with where it happens, the big title and
//! clock ("UPLINK IN 0:07"), a rule line, and a paper bar that empties as the time runs out. A mode fills
//! [`HudCountdown`] (the extraction's beam-out will); nothing fills it yet, so it stays hidden. Sizes: `hud.ron`
//! `countdown`.

use super::hud_data;
use crate::hud::HudSafeArea;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;

/// One countdown.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Countdown {
    /// Where ("BEAM STATION · NORTH QUAY").
    pub place: String,
    /// What happens when it ends ("UPLINK IN").
    pub title: String,
    /// The rule while it runs ("STAY INSIDE THE RING").
    pub line: String,
    pub secs_left: f32,
    pub total_s: f32,
}

/// The countdown a mode shows, if any.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
pub struct HudCountdown(pub Option<Countdown>);

/// The clock as the slab writes it: "0:07", "1:30" (seconds rounded up, so it reads 0:00 only at the end).
pub fn clock(secs: f32) -> String {
    let s = secs.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// How much of the bar is left, 0..1.
pub fn left_fraction(c: &Countdown) -> f32 {
    if c.total_s <= 0.0 { 0.0 } else { (c.secs_left / c.total_s).clamp(0.0, 1.0) }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Root,
    Place,
    Title,
    Clock,
    Line,
    Fill,
}

pub(super) fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<Part>>,
) {
    let c = &hud_data().countdown;
    if !c.enabled || !have.is_empty() {
        return;
    }
    let (Some(fonts), Some(area)) = (fonts, area.iter().next()) else { return };
    let g = &kit::theme().geometry;
    let row = commands
        .spawn((
            Part::Root,
            Node {
                width: percent(100),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..kit::abs(Some(0.0), None, Some(c.top), None)
            },
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    let slab = commands
        .spawn((
            kit::panel_bg(
                Node {
                    width: px(c.width),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(22), px(14)),
                    row_gap: px(4),
                    ..default()
                },
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    commands.spawn((Part::Place, fonts.text("", Face::Display, 700, 13.0, kit::SKY_3, 0.14), ChildOf(slab)));
    commands.spawn((
        Node { column_gap: px(12), align_items: AlignItems::Baseline, ..default() },
        ChildOf(slab),
        children![
            (Part::Title, fonts.text("", Face::Display, 700, 40.0, kit::ON_INK, 0.02)),
            (Part::Clock, fonts.text("", Face::Display, 700, 40.0, kit::ON_INK, 0.02)),
        ],
    ));
    commands.spawn((Part::Line, fonts.text("", Face::Display, 700, 12.0, kit::ON_INK_MID, 0.14), ChildOf(slab)));
    // the time left: a paper well with an ink line, emptying
    commands.spawn((
        Node {
            height: px(10),
            margin: UiRect::top(px(6)),
            border: UiRect::all(px(g.line_thin)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(kit::PAPER),
        BorderColor::all(kit::INK_COLOR),
        ChildOf(slab),
        children![(
            Part::Fill,
            Node { width: percent(100), height: percent(100), ..default() },
            BackgroundColor(kit::SKY)
        )],
    ));
}

pub(super) fn update(
    countdown: Res<HudCountdown>,
    mut nodes: Query<(&Part, &mut Node)>,
    mut texts: Query<(&Part, &mut Text, &mut TextColor)>,
) {
    let d = &hud_data().countdown;
    let c = countdown.0.as_ref();
    for (p, mut n) in &mut nodes {
        match p {
            Part::Root => {
                let want = if c.is_some() { Display::Flex } else { Display::None };
                if n.display != want {
                    n.display = want;
                }
            }
            Part::Fill => {
                if let Some(c) = c {
                    n.width = percent(left_fraction(c) * 100.0);
                }
            }
            _ => {}
        }
    }
    let Some(c) = c else { return };
    for (p, mut t, mut col) in &mut texts {
        let want = match p {
            Part::Place => c.place.to_uppercase(),
            Part::Title => c.title.to_uppercase(),
            Part::Clock => {
                // the last seconds in the warning colour
                let warn = if c.secs_left <= d.warn_below_s { kit::HP_DMG } else { kit::ON_INK };
                if col.0 != warn {
                    col.0 = warn;
                }
                clock(c.secs_left)
            }
            Part::Line => c.line.to_uppercase(),
            _ => continue,
        };
        if t.0 != want {
            t.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_rounds_up_and_the_bar_empties() {
        assert_eq!(clock(6.2), "0:07");
        assert_eq!(clock(90.0), "1:30");
        assert_eq!(clock(0.0), "0:00");
        assert_eq!(clock(-3.0), "0:00");
        let c = Countdown { secs_left: 5.0, total_s: 20.0, ..default() };
        assert_eq!(left_fraction(&c), 0.25);
        assert_eq!(left_fraction(&Countdown { secs_left: 30.0, total_s: 20.0, ..default() }), 1.0);
        assert_eq!(left_fraction(&Countdown::default()), 0.0);
    }
}
