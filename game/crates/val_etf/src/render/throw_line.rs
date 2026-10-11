//! THROW LINE (Settings > Gameplay; user, 2026-10-10: "can you give a throw line for testing"): with a grenade in
//! hand, the arc the far (overhand, LMB) throw would fly, drawn every frame from where we stand and look. It is the
//! simulation's own flight ([`vetf_sim::throwable::predict_path`]) at the charge held so far; the HUD's action bar
//! shows that charge (the strength). User, throwables round: "the UI doesn't show the landing zone, only strength
//! and the line, for the far throw only, not for the lob throw": no landing ring, no bounce marks, and nothing for
//! the soft underhand lob (RMB, never charged).

use super::ViewCamera;
use crate::client::{LocalControl, Smoothed};
use crate::config::{CurrentLevel, Data};
use crate::settings::Settings;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::throwable::{ThrowKind, ThrowStyle, launch_charged, predict_path};

/// The far throw's line.
const OVERHAND: Color = Color::srgba(0.35, 1.0, 0.85, 0.95);

/// The throw to draw for a hand, if any: what is in it and its charge (normalised, 0..=u16::MAX). Selected: the far
/// (overhand) throw at the charge held so far; winding up: the committed throw, if it is a far one. The soft
/// underhand lob gets no line.
pub fn throw_to_draw(hand: &vetf_sim::throwable::ThrowHand, charge_now: f32) -> Option<(ThrowKind, u16)> {
    if let Some(w) = hand.windup {
        return (w.style == ThrowStyle::Overhand).then_some((w.kind, w.charge));
    }
    let kind = hand.selected?;
    Some((kind, (charge_now.clamp(0.0, 1.0) * u16::MAX as f32).round() as u16))
}

/// Draws our grenade's line while one is in hand and THROW LINE is on.
pub(crate) fn draw_throw_line(
    settings: Res<Settings>,
    data: Res<Data>,
    control: Res<LocalControl>,
    fixed: Res<Time<Fixed>>,
    level: Option<Res<CurrentLevel>>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    me: Query<(&PlayerItems, &PlayerMove, Option<&Smoothed>, &Vitals), With<Controlled>>,
    camera: Query<(), With<ViewCamera>>,
    mut gizmos: Gizmos,
) {
    if !settings.gameplay.throw_line || editor.is_some_and(|e| e.0) || camera.is_empty() {
        return;
    }
    let (Some(level), Some((items, mv, smoothed, vitals))) = (level, me.iter().next()) else { return };
    if vitals.health.dead {
        return;
    }
    let hand = &items.0.throw;
    let spec = &data.throwables.throw;
    let Some((kind, charge)) = throw_to_draw(hand, hand.charge_fraction(spec, data.net.tick_hz)) else { return };
    // From where the view is this frame (the eye blended between ticks, as the camera is).
    let feet = smoothed.map_or(mv.0.pos, |s| s.prev.lerp(s.curr, fixed.overstep_fraction()));
    let eye = feet + Vec3::Y * mv.0.eye;
    let dt = data.tick_dt();
    let max_ticks = (data.throwables.projectile.max_flight_s / dt).ceil() as u32 + 2;
    let (origin, vel) = if kind == ThrowKind::Knife {
        vetf_sim::throwable::launch_knife(&data.throwables, &level.world, eye, mv.0.vel, control.yaw, control.pitch)
    } else {
        launch_charged(spec, &level.world, eye, mv.0.vel, control.yaw, control.pitch, ThrowStyle::Overhand, charge)
    };
    let path = predict_path(&data.throwables, &level, kind, origin, vel, charge, dt, max_ticks);
    gizmos.linestrip(path.points.iter().copied(), OVERHAND);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::throwable::{ThrowHand, ThrowKit, Windup};

    /// The line is for the far throw only (user, throwables round): with a grenade in hand, the overhand throw at
    /// the charge held so far; winding up, the committed far throw; the soft underhand lob never gets one.
    #[test]
    fn the_line_shows_only_for_the_far_throw() {
        let mut hand = ThrowHand::new(ThrowKit { smoke: 2, molotov: 1, grenade: 0, knife: 0, ..Default::default() });
        assert_eq!(throw_to_draw(&hand, 0.0), None, "nothing in hand: no line");
        hand.selected = Some(ThrowKind::Molotov);
        let (kind, charge) = throw_to_draw(&hand, 0.5).unwrap();
        assert_eq!(kind, ThrowKind::Molotov);
        assert!((charge as f32 / u16::MAX as f32 - 0.5).abs() < 1e-3, "the charge held so far");
        assert_eq!(throw_to_draw(&hand, 3.0).unwrap().1, u16::MAX, "clamped");
        hand.selected = None;
        hand.windup = Some(Windup { kind: ThrowKind::Smoke, left: 5, style: ThrowStyle::Overhand, charge: 999 });
        assert_eq!(throw_to_draw(&hand, 0.0), Some((ThrowKind::Smoke, 999)));
        hand.windup = Some(Windup { kind: ThrowKind::Smoke, left: 5, style: ThrowStyle::Underhand, charge: 0 });
        assert_eq!(throw_to_draw(&hand, 0.0), None, "the lob: no line");
    }
}
