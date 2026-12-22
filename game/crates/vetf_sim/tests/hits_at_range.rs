//! Every bullet gun's aimed shot lands at every distance it reaches, through the whole path a shot takes: the shooter's
//! ray against the target's boxes, then the host's check of the claim. On a target that never moved, one that runs
//! across, and one that crouches. (The user, 2026-12-22: the MAKO "doesnt hit at all after x distance".)

use glam::Vec3;
use vetf_sim::GameData;
use vetf_sim::data::AmmoChoice;
use vetf_sim::hitbox::{FiredShot, HitClaim, Pose, PoseHistory, Verdict, raycast, validate_claim, zone_center};
use vetf_sim::movement::Stance;
use vetf_sim::movement::collision::CollisionWorld;
use vetf_sim::weapon::{shot_direction, shot_seed};
use vetf_sim::zone::Zone;

const TICK: u32 = 400;

#[test]
fn aimed_shots_land_at_every_distance() {
    let d = &GameData::embedded();
    let world = CollisionWorld::default();
    let dt = 1.0 / d.net.tick_hz as f32;
    let eye = Vec3::new(120.0, 1.6, 80.0);
    let mut checked = 0;
    for gun in ["ar7_mako", "dm4_heron", "vk50_warden"] {
        let w = d.weapon(gun).unwrap();
        for range in [10.0, 25.0, 50.0, 75.0, 100.0, 150.0, 200.0, 250.0] {
            for (what, stance, speed) in [
                ("still", Stance::Stand, 0.0),
                ("running", Stance::Stand, 7.0),
                ("crouched", Stance::Crouch, 0.0),
            ] {
                // The shooter is the host (it sees the present), or a joined player seeing 0.1 s back.
                for behind in [0.0, 0.1 / dt] {
                    let pose_at = |t: f32| {
                        let x = (t - TICK as f32) * dt * speed;
                        Pose::new(Vec3::new(eye.x + x, 0.0, eye.z - range), 0.4, stance)
                    };
                    let mut history = PoseHistory::default();
                    for t in TICK - 60..=TICK {
                        history.push(t, pose_at(t as f32), 120);
                    }
                    let view_tick = TICK as f32 - behind;
                    let seen = pose_at(view_tick);
                    for zone in [Zone::Head, Zone::Torso] {
                        let case = format!("{gun}, {range} m, {what}, {behind:.0} ticks behind, {zone:?}");
                        let to = (zone_center(d, &seen, zone).unwrap() - eye).normalize();
                        let (yaw, pitch) = ((-to.x).atan2(-to.z), to.y.asin());
                        let dir = shot_direction(yaw, pitch, 0.0, shot_seed(1, 1));
                        let hit = raycast(d, &seen, eye, dir, w.max_range_m);
                        let Some((hit_zone, t)) = hit else { panic!("{case}: the shooter's ray missed") };
                        assert_eq!(hit_zone, zone, "{case}");
                        let round = d.round(w, &d.ammo.resolve(w.cls, AmmoChoice::STANDARD).unwrap());
                        let shot = FiredShot::bullet(1, TICK, eye, dir, 0.0, 0).with_round(round);
                        let claim = HitClaim { origin: eye, dir, view_tick, zone, point: eye + dir * t };
                        let v = validate_claim(d, &world, &shot, &claim, &history, TICK, w.max_range_m);
                        assert!(matches!(v, Verdict::Hit { zone: z, .. } if z == zone), "{case}: {v:?}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 3 * 8 * 3 * 2 * 2);
}

/// Why the shot counter must never start again while the host still holds old shots (`server::equip`): the same good
/// claim, checked against an older shot that has its number, is refused.
#[test]
fn a_claim_checked_against_an_older_shot_is_refused() {
    let d = &GameData::embedded();
    let world = CollisionWorld::default();
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let pose = Pose::new(Vec3::new(0.0, 0.0, -100.0), 0.0, Stance::Stand);
    let mut history = PoseHistory::default();
    for t in TICK - 60..=TICK {
        history.push(t, pose, 120);
    }
    let dir = (zone_center(d, &pose, Zone::Torso).unwrap() - eye).normalize();
    let (_, t) = raycast(d, &pose, eye, dir, 300.0).unwrap();
    let claim = HitClaim { origin: eye, dir, view_tick: TICK as f32, zone: Zone::Torso, point: eye + dir * t };
    let check = |shot: &FiredShot| validate_claim(d, &world, shot, &claim, &history, TICK, 300.0);
    let own = FiredShot::bullet(1, TICK, eye, dir, 0.0, 0);
    assert!(matches!(check(&own), Verdict::Hit { .. }), "against its own shot: {:?}", check(&own));
    // The older shot number 1: from another spot, at something else.
    let old = FiredShot::bullet(1, TICK - 300, eye + Vec3::X * 12.0, Vec3::X, 0.0, 0);
    assert!(matches!(check(&old), Verdict::Rejected(_)), "against the old one: {:?}", check(&old));
}
