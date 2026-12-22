//! The gun put away while a grenade is in hand: from the moment a smoke or a molotov is equipped, through the
//! wind-up and the recovery after the throw, the gun drops out of the view and hides, and the held grenade
//! (`throw_fx`) is all you hold. It comes back up when the hand is free again (user, 2026-10-10: "when switching
//! to nade the guns still stays active"; before, it only tilted into the sprint pose and stayed on screen).
//!
//! The simulation already stops the gun while the hand is busy (`ThrowHand::busy`: no fire, no aim). This is the
//! picture of it, visual only (`feel.ron` gun.holster_pose).

use super::feel::{FeelData, HolsterPose};
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;

/// How far our own gun is put away (0 in the hands, 1 out of view), eased.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ViewHolster {
    /// Linear progress toward the wanted state; [`ViewHolster::amount`] eases it.
    pub t: f32,
}

impl ViewHolster {
    /// The eased share of the holster pose (0..1).
    pub fn amount(&self) -> f32 {
        let x = self.t.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// Hidden once it is this far down (the gun is out of view by then; hiding also hides its laser).
    pub fn hidden(&self, pose: &HolsterPose) -> bool {
        self.amount() >= pose.hide_at
    }
}

/// One frame toward away (`busy`) or back in the hands: down over `down_s`, up over `up_s`.
pub fn step(t: f32, busy: bool, pose: &HolsterPose, dt: f32) -> f32 {
    if busy { (t + dt / pose.down_s.max(1e-3)).min(1.0) } else { (t - dt / pose.up_s.max(1e-3)).max(0.0) }
}

/// The gun's view pose with `amount` of the holster on top: shifted (view axes, metres) and pitched muzzle down.
pub fn holster_gun(pose: &HolsterPose, gun: Transform, amount: f32) -> Transform {
    if amount <= 0.0 {
        return gun;
    }
    let mut out = gun;
    out.translation += Vec3::from(pose.shift) * amount;
    out.rotation = Quat::from_rotation_x(pose.pitch_deg.to_radians() * amount) * out.rotation;
    out
}

/// How far the gun is put away by a weapon swap (weapon slots round), if one is under way: going away over the held
/// gun's `holster_s` (`holster` ticks), coming out over the drawn one's `equip_s` (`equip` ticks; also each spawn's
/// draw).
pub fn swap_amount(action: vetf_sim::weapon::WeaponAction, holster: u16, equip: u16) -> Option<f32> {
    use vetf_sim::weapon::WeaponAction;
    match action {
        WeaponAction::Holstering { left, .. } => Some(1.0 - left as f32 / holster.max(1) as f32),
        WeaponAction::Equipping { left } => Some((left as f32 / equip.max(1) as f32).min(1.0)),
        _ => None,
    }
}

/// Eases our gun away while our grenade hand is busy or our hands refuel the shield (`port`), and back once they are
/// free (dead: straight back); a weapon swap puts it away and brings the next one out on the swap's own clock.
pub(crate) fn step_view_holster(
    time: Res<Time>,
    feel: Res<FeelData>,
    data: Res<crate::config::Data>,
    me: Query<(&PlayerItems, &Vitals, Option<&PlayerWeapon>, Option<&PlayerLoadout>), With<Controlled>>,
    refill: Res<super::port::RefillView>,
    mut holster: ResMut<ViewHolster>,
) {
    let Some((items, vitals, w, lo)) = me.iter().next() else { return };
    if vitals.health.dead {
        *holster = ViewHolster::default();
        return;
    }
    let busy = items.0.throw.busy() || refill.0 > 0.0;
    let swap = w.zip(lo).filter(|_| !busy).and_then(|(w, lo)| {
        let spec = lo.0.held(&w.0).spec(&data);
        let hz = data.net.tick_hz;
        let ticks = |s: f32| vetf_sim::weapon::secs_to_ticks(s, hz);
        swap_amount(w.0.action, ticks(spec.holster_s), ticks(spec.equip_s))
    });
    holster.t = match swap {
        Some(a) => a,
        None => step(holster.t, busy, &feel.gun.holster_pose, time.delta_secs()),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gun_goes_away_while_a_grenade_is_out_and_comes_back_after() {
        let pose = FeelData::embedded().gun.holster_pose;
        assert!(pose.shift[1] < -0.1, "it drops out of view");
        let dt = 1.0 / 120.0;
        let mut h = ViewHolster::default();
        assert!(!h.hidden(&pose));
        // Equipped: down within `down_s`, hidden by then.
        let mut frames = 0;
        while h.t < 1.0 {
            h.t = step(h.t, true, &pose, dt);
            frames += 1;
        }
        assert!(frames as f32 * dt <= pose.down_s + dt * 1.5);
        assert!(h.hidden(&pose) && (h.amount() - 1.0).abs() < 1e-6);
        // Free again: shown again early on the way up (within a quarter of `up_s`), fully up within `up_s`.
        let mut frames = 0;
        while h.t > 0.0 {
            h.t = step(h.t, false, &pose, dt);
            frames += 1;
            if frames as f32 * dt >= pose.up_s * 0.25 {
                assert!(!h.hidden(&pose), "shown by a quarter of the way back up");
            }
        }
        assert!(frames as f32 * dt <= pose.up_s + dt * 1.5);
        assert_eq!(h.amount(), 0.0);
    }

    /// A swap puts the gun away on the holster's clock and brings the next one up on the draw's; nothing otherwise.
    #[test]
    fn a_swap_puts_the_gun_away_and_draws_the_next() {
        use vetf_sim::weapon::{WeaponAction, WeaponSlot};
        let to = WeaponSlot::Sidearm;
        assert_eq!(swap_amount(WeaponAction::Holstering { left: 24, to }, 24, 18), Some(0.0));
        assert_eq!(swap_amount(WeaponAction::Holstering { left: 6, to }, 24, 18), Some(0.75));
        assert_eq!(swap_amount(WeaponAction::Equipping { left: 18 }, 24, 18), Some(1.0));
        assert_eq!(swap_amount(WeaponAction::Equipping { left: 9 }, 24, 18), Some(0.5));
        assert_eq!(swap_amount(WeaponAction::Ready, 24, 18), None);
    }

    #[test]
    fn the_pose_moves_the_gun_down_and_tips_it_only_while_put_away() {
        let pose = FeelData::embedded().gun.holster_pose;
        let gun = Transform::from_xyz(0.2, -0.2, -0.4);
        assert_eq!(holster_gun(&pose, gun, 0.0), gun);
        let away = holster_gun(&pose, gun, 1.0);
        assert!(away.translation.y < gun.translation.y - 0.1);
        let muzzle = away.rotation * Vec3::NEG_Z;
        assert!(muzzle.y < -0.2, "muzzle tipped down: {muzzle}");
    }
}
