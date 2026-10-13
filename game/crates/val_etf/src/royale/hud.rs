//! The battle royale on the HUD (DIRECTION_LOG 40: "a HUD timer such as CIRCLE CLOSES IN 1:20"):
//! - the top-centre header (the score boxes' place, `hud::update_score`) reads [`header_lines`]: the stage or the
//!   circle's line, and the robots left with the phase;
//! - a warning under the crosshair while you stand outside the circle, with the damage per second and the way back.

use crate::AppState;
use crate::hud::HudSafeArea;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::royale::CircleStage;

pub(super) fn build(app: &mut App) {
    app.add_systems(Update, (attach_warning, update_warning).chain().run_if(in_state(AppState::InGame)));
}

/// The header's two lines in a battle royale: (title, subline). Before the drop the stage; then the circle
/// ("CIRCLE CLOSES IN 1:20") over "7 / 16 LEFT · PHASE 2 / 6".
pub fn header_lines(s: &RoyaleState, phases: usize) -> (String, String) {
    let left = format!("{} / {} LEFT", s.alive, s.entrants);
    match s.stage {
        RoyaleStage::Waiting => ("BATTLE ROYALE".into(), "LAST ROBOT STANDING".into()),
        RoyaleStage::Pick => (s.headline(), "CLICK THE MAP · M".into()),
        RoyaleStage::Drop => ("DROPPING".into(), left),
        RoyaleStage::Fight | RoyaleStage::Over => {
            let phase = match s.circle.stage {
                CircleStage::Closed => "FINAL".to_string(),
                _ => format!("PHASE {} / {phases}", s.circle.phase),
            };
            (s.headline(), format!("{left} · {phase}"))
        }
    }
}

/// The outside-the-circle warning's text: the damage, and which way the circle is (a compass word from where you
/// stand), or none inside.
pub fn warning_text(s: &RoyaleState, at: Vec2) -> Option<String> {
    if s.stage != RoyaleStage::Fight || s.circle.now.contains(at) {
        return None;
    }
    let to = s.circle.now.centre - at;
    // The map plane: x east, z south.
    let words = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let bearing = to.x.atan2(-to.y).to_degrees().rem_euclid(360.0);
    let way = words[((bearing + 22.5) / 45.0) as usize % 8];
    let past = s.circle.now.outside_by(at);
    Some(format!("OUTSIDE THE CIRCLE · -{:.0} HP/S · {way} {:.0} M", s.circle.damage_per_s, past))
}

#[derive(Component)]
struct OutsideWarning;

fn attach_warning(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<OutsideWarning>>,
) {
    if !have.is_empty() {
        return;
    }
    let Some(area) = area.iter().next() else { return };
    commands.spawn((
        OutsideWarning,
        Node {
            position_type: PositionType::Absolute,
            top: percent(58),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(area),
        children![(fonts.text("", Face::Display, 700, 20.0, kit::BAD, 0.08), TextLayout::no_wrap())],
    ));
}

fn update_warning(
    time: Res<Time>,
    states: Query<&RoyaleState>,
    me: Query<(&PlayerMove, &Vitals), With<Controlled>>,
    mut roots: Query<(&mut Visibility, &Children), With<OutsideWarning>>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let line = states.iter().next().zip(me.iter().next()).and_then(|(s, (mv, v))| {
        (!v.health.dead).then(|| warning_text(s, Vec2::new(mv.0.pos.x, mv.0.pos.z))).flatten()
    });
    for (mut vis, kids) in &mut roots {
        let want = if line.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        for k in kids.iter() {
            if let Ok((mut t, mut c)) = texts.get_mut(k) {
                let s = line.clone().unwrap_or_default();
                if t.0 != s {
                    t.0 = s;
                }
                // A slow pulse.
                let a = 0.65 + 0.35 * (time.elapsed_secs() * 5.0).sin().abs();
                c.0 = kit::BAD.with_alpha(a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::royale::{Circle, CircleNow};

    fn fight() -> RoyaleState {
        RoyaleState {
            stage: RoyaleStage::Fight,
            fight_s: 30.0,
            circle: CircleNow {
                phase: 2,
                stage: CircleStage::Wait,
                left_s: 80.0,
                now: Circle::new(Vec2::new(0.0, 0.0), 100.0),
                next: None,
                damage_per_s: 8.0,
            },
            alive: 7,
            entrants: 16,
            ..Default::default()
        }
    }

    /// The header shows the stage before the drop and the circle's timer with the robots left after it.
    #[test]
    fn the_header_shows_the_circle_and_who_is_left() {
        let s = fight();
        assert_eq!(header_lines(&s, 6), ("CIRCLE CLOSES IN 1:20".into(), "7 / 16 LEFT · PHASE 2 / 6".into()));
        let pick = RoyaleState { stage: RoyaleStage::Pick, stage_left_s: 9.2, ..s.clone() };
        assert_eq!(header_lines(&pick, 6).0, "PICK YOUR LANDING 0:10");
        let closed = RoyaleState { circle: CircleNow { stage: CircleStage::Closed, ..s.circle }, ..s.clone() };
        assert_eq!(header_lines(&closed, 6), ("CIRCLE CLOSED".into(), "7 / 16 LEFT · FINAL".into()));
        assert_eq!(header_lines(&RoyaleState::default(), 6).0, "BATTLE ROYALE");
    }

    /// Outside the circle the warning names the damage and the way back; inside, or before the fight, nothing.
    #[test]
    fn the_warning_points_back_into_the_circle() {
        let s = fight();
        assert_eq!(warning_text(&s, Vec2::new(10.0, 10.0)), None);
        // 30 m east of the edge: the circle is west.
        assert_eq!(warning_text(&s, Vec2::new(130.0, 0.0)).as_deref(), Some("OUTSIDE THE CIRCLE · -8 HP/S · W 30 M"));
        // South of it (+z): north.
        assert!(warning_text(&s, Vec2::new(0.0, 150.0)).unwrap().contains(" N 50 M"));
        let drop = RoyaleState { stage: RoyaleStage::Drop, ..s };
        assert_eq!(warning_text(&drop, Vec2::new(500.0, 0.0)), None);
    }
}
