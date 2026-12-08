//! HOLLOW SUN's environment through the simulation's hooks (moved from `vetf_sim`'s `map_env_tests.rs`).

use vetf_sim::map_env::MapEnv;
use vetf_sim::raid_clock::RaidTime;
use glam::Vec3;

/// HOLLOW SUN's vent hazards as the controller and the host take them (BUILD_NOTES request 4): the flooded galleries
/// wade at `wade_speed_mult` with no sprint, slide or jet and hurt shield first over the head; the surge pushes down the
/// Outfall Slot; outside a vent nothing.
#[test]
fn hollow_suns_vent_hazards_reach_the_controller() {
    use crate::{self as hollow_sun, data::HollowSunData, vent};
    let v = &HollowSunData::get().vent;
    let bevy = |x: f32, y: f32, z: f32| Vec3::new(x, z, -y);
    let at = |s: f32| RaidTime::new(((v.first_at_s + s) * 60.0) as u32, 60.0);
    // the galleries' floor 30 s after the first vent: under water, over the head
    let e = hollow_sun::environment_at(bevy(550.0, 686.0, -6.0), &at(30.0));
    assert_eq!(e.movement.speed_mult, v.gallery_flood.wade_speed_mult);
    assert!(e.movement.no_sprint && e.movement.no_slide && e.movement.no_jetpack);
    assert!(e.shield_first_hp_s >= v.gallery_flood.head_hp_s && e.health_only_hp_s == 0.0);
    // long before the vent: dry
    assert_eq!(hollow_sun::environment_at(bevy(550.0, 686.0, -6.0), &RaidTime::new(60, 60.0)), MapEnv::NONE);
    // the surge: a current along the Outfall Slot, the hazard's own direction (design y up is Bevy -z)
    let slot = crate::terrain::cuts().iter().find(|c| c.name == "outfall_slot").unwrap();
    let (p0, p1) = (slot.pts[0].0, slot.pts[1].0);
    let mid = (p0 + p1) * 0.5;
    let ground = crate::terrain::height(mid);
    let h = vent::hazard_at(&vent::Schedule::default(), v.first_at_s + 20.0, Vec3::new(mid.x, mid.y, ground));
    let e = hollow_sun::environment_at(bevy(mid.x, mid.y, ground), &at(20.0));
    assert!(h.current.length() > 0.0, "the surge runs: {h:?}");
    assert_eq!(e.movement.push, Vec3::new(h.current.x, 0.0, -h.current.y));
    assert_eq!(e.shield_first_hp_s, h.hp_s);
}
