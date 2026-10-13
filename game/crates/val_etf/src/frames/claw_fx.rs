//! SCRAP CLAW's energy as everyone sees and hears it (DIRECTION_LOG 34): the speed burst's hydraulic hiss and a puff
//! of steam from its back (the enemy's tell), the guard's clank as the claw comes up, and sparks and a metal ring
//! where the raised guard blocks a bullet (the host's [`vetf_net::GuardSpark`], in `client::Feedback`). Your own
//! burst and guard come from your predicted tick (`LocalPlayerEvents`); the others' from their replicated claw state.

use crate::AppState;
use crate::client::Feedback;
use crate::impacts::{Debris, ImpactData, SurfaceKind};
use crate::shared::LocalPlayerEvents;
use crate::sound::{Play, Sfx, cue};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerItems, PlayerLook, PlayerMove};

pub struct ClawFxPlugin;

impl Plugin for ClawFxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (ability_fx, guard_sparks).run_if(in_state(AppState::InGame)));
    }
}

/// Where the burst's steam leaves a robot standing at `feet` facing `yaw`: from its back, at the shoulders, blown
/// back and up.
pub fn steam_from(feet: Vec3, yaw: f32) -> (Vec3, Vec3) {
    let back = Quat::from_rotation_y(yaw) * Vec3::Z;
    (feet + Vec3::Y * 1.3 + back * 0.15, (back + Vec3::Y * 0.4).normalize())
}

/// The burst and the guard as they start: their sounds, and the burst's steam (others' only: your own back is out of
/// view).
#[allow(clippy::type_complexity)]
fn ability_fx(
    mut own: MessageReader<LocalPlayerEvents>,
    others: Query<(Entity, &PlayerItems, &PlayerMove, &PlayerLook), Without<Controlled>>,
    data: Option<Res<ImpactData>>,
    mut debris: Option<ResMut<Debris>>,
    mut seen: Local<HashMap<Entity, (bool, bool)>>,
    mut sfx: Sfx,
) {
    for e in own.read() {
        if e.events.abilities.burst_started {
            sfx.play(Play::new(cue::CLAW_BURST));
        }
        if e.events.abilities.guard_raised {
            sfx.play(Play::new(cue::CLAW_GUARD));
        }
    }
    for (e, items, mv, look) in &others {
        let now = (items.0.claw.burst.is_some(), items.0.claw.guard.is_some());
        let before = seen.insert(e, now).unwrap_or((false, false));
        let at = mv.0.pos + Vec3::Y * 1.2;
        if now.0 && !before.0 {
            sfx.play(Play::new(cue::CLAW_BURST).at(Some(at)));
            if let (Some(d), Some(debris)) = (&data, debris.as_mut()) {
                let (from, dir) = steam_from(mv.0.pos, look.yaw);
                debris.steam(&d.debris, from, dir, 6);
            }
        }
        if now.1 && !before.1 {
            sfx.play(Play::new(cue::CLAW_GUARD).at(Some(at)));
        }
    }
    seen.retain(|e, _| others.contains(*e));
}

/// A bullet the guard blocked: metal sparks off the claw, flying back toward the shooter, and the ring.
fn guard_sparks(
    mut feedback: ResMut<Feedback>,
    data: Option<Res<ImpactData>>,
    mut debris: Option<ResMut<Debris>>,
    mut sfx: Sfx,
) {
    for (at, from) in std::mem::take(&mut feedback.guard_sparks) {
        if let (Some(d), Some(debris)) = (&data, debris.as_mut()) {
            debris.throw(d, SurfaceKind::Metal, at, (from - at).normalize_or(Vec3::Y));
        }
        sfx.play(Play::new(cue::CLAW_BLOCK).at(Some(at)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steam leaves the robot's back at shoulder height and blows back and up: facing -z (yaw 0), back is +z.
    #[test]
    fn the_steam_blows_from_the_back() {
        let (from, dir) = steam_from(Vec3::ZERO, 0.0);
        assert!(from.z > 0.0 && from.y > 1.0);
        assert!(dir.z > 0.5 && dir.y > 0.0);
        let (_, turned) = steam_from(Vec3::ZERO, std::f32::consts::FRAC_PI_2);
        assert!(turned.z.abs() < 1e-5 && turned.x.abs() > 0.5, "it turns with the robot");
    }
}
