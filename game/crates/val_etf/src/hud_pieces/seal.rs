//! The seal bar (DIRECTION_LOG 60): how much of your frame's seal is left while the map's environment drains it
//! (LANTERN REEF's deep water). A small ink slab under the crosshair with its name and a paper well whose fill empties
//! as the seal runs out and turns the warning colour once it is spent (the short is hurting you). Never a number. It
//! shows only while the seal is not full, on a map that has one (`vetf_sim::map_env`). Sizes: `hud.ron` `seal`.

use super::hud_data;
use crate::config::CurrentLevel;
use crate::hud::HudSafeArea;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerMove, Vitals};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Root,
    Fill,
}

/// The bar's fill (0..1) and whether it shows: only on a map with a seal, while it is not full.
pub fn seal_bar(spec: Option<&vetf_sim::map_env::SealSpec>, spent_s: f32) -> Option<f32> {
    let s = spec?;
    let f = s.fraction(spent_s);
    (f < 1.0).then_some(f)
}

pub(super) fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<Part>>,
) {
    let c = &hud_data().seal;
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
                    padding: UiRect::axes(px(12), px(6)),
                    row_gap: px(4),
                    ..default()
                },
                kit::PANEL,
            ),
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    commands
        .spawn((fonts.text(&c.label.to_uppercase(), Face::Display, 700, 12.0, kit::ON_INK_MID, 0.14), ChildOf(slab)));
    commands.spawn((
        Node {
            height: px(c.bar_height),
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
    level: Option<Res<CurrentLevel>>,
    me: Query<(&PlayerMove, Option<&Vitals>), With<Controlled>>,
    mut nodes: Query<(&Part, &mut Node, Option<&mut BackgroundColor>)>,
) {
    let spec = level.as_ref().and_then(|l| vetf_sim::maps::env_hooks(&l.name).seal);
    let bar = me
        .iter()
        .next()
        .filter(|(_, v)| !v.is_some_and(|v| v.health.dead))
        .and_then(|(mv, _)| seal_bar(spec.as_ref(), mv.0.seal_spent_s));
    for (p, mut n, bg) in &mut nodes {
        match p {
            Part::Root => {
                let want = if bar.is_some() { Display::Flex } else { Display::None };
                if n.display != want {
                    n.display = want;
                }
            }
            Part::Fill => {
                let Some(f) = bar else { continue };
                // spent: a full well in the warning colour (the short is on)
                let (w, col) = if f <= 0.0 { (100.0, kit::HP_DMG) } else { (f * 100.0, kit::SKY) };
                if n.width != percent(w) {
                    n.width = percent(w);
                }
                if let Some(mut bg) = bg
                    && bg.0 != col
                {
                    bg.0 = col;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::map_env::SealSpec;

    #[test]
    fn the_bar_shows_only_while_the_seal_is_not_full() {
        let s = SealSpec { seal_s: 8.0, recover_s: 4.0, hp_per_s: 3.0 };
        assert_eq!(seal_bar(Some(&s), 0.0), None, "full: hidden");
        assert_eq!(seal_bar(Some(&s), 2.0), Some(0.75));
        assert_eq!(seal_bar(Some(&s), 8.0), Some(0.0), "spent: shown empty");
        assert_eq!(seal_bar(None, 5.0), None, "a map without a seal shows nothing");
    }
}
