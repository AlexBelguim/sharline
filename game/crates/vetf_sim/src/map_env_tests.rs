//! The environment's rules on their own: the seal, damage shield-first or health-only, bullets in water.

use super::*;
use crate::combat::{HaloSpec, HaloState, Health};
use crate::data::GameData;

const DT: f32 = 1.0 / 60.0;

fn seal() -> SealSpec {
    // DIRECTION_LOG 60's numbers, as `lantern_reef.ron` has them (the map's own test reads the RON).
    SealSpec { seal_s: 8.0, recover_s: 4.0, hp_per_s: 3.0 }
}

fn deep() -> MapEnv {
    MapEnv { exposed: true, ..MapEnv::NONE }
}

/// Runs `secs` of ticks, returning the damage they did (health only, shield first).
fn run(env: &MapEnv, s: Option<&SealSpec>, spent: &mut f32, secs: f32) -> (f32, f32) {
    let mut total = (0.0, 0.0);
    for _ in 0..(secs / DT).round() as u32 {
        let h = tick(env, s, spent, DT);
        total.0 += h.health_only;
        total.1 += h.shield_first;
    }
    total
}

#[test]
fn the_seal_holds_then_shorts_then_refills() {
    let s = seal();
    let mut spent = 0.0;
    // 8 s free
    let (hp, shield) = run(&deep(), Some(&s), &mut spent, 7.9);
    assert_eq!((hp, shield), (0.0, 0.0), "the seal holds for its seconds");
    assert!(s.fraction(spent) > 0.0 && s.fraction(spent) < 0.05, "{}", s.fraction(spent));
    // then 3 hp a second to health
    let (hp, _) = run(&deep(), Some(&s), &mut spent, 10.1);
    assert!((hp - 3.0 * 10.0).abs() < 0.1, "10 s past the seal: {hp}");
    assert_eq!(s.fraction(spent), 0.0);
    // out of the water it refills over 4 s, from empty
    let (hp, _) = run(&MapEnv::NONE, Some(&s), &mut spent, 2.0);
    assert_eq!(hp, 0.0);
    assert!((s.fraction(spent) - 0.5).abs() < 0.01, "half after 2 s: {}", s.fraction(spent));
    run(&MapEnv::NONE, Some(&s), &mut spent, 2.05);
    assert_eq!(spent, 0.0, "full after 4 s");
    // back in: 8 s free again
    assert_eq!(run(&deep(), Some(&s), &mut spent, 7.9).0, 0.0);
}

#[test]
fn a_map_without_a_seal_never_shorts_and_keeps_it_full() {
    let mut spent = 3.0;
    let h = tick(&deep(), None, &mut spent, DT);
    assert!(!h.any());
    assert_eq!(spent, 0.0);
}

#[test]
fn damage_over_time_is_per_second() {
    let env = MapEnv { shield_first_hp_s: 10.0, health_only_hp_s: 2.0, ..MapEnv::NONE };
    let mut spent = 0.0;
    let (hp, shield) = run(&env, None, &mut spent, 1.0);
    assert!((shield - 10.0).abs() < 1e-3 && (hp - 2.0).abs() < 1e-3, "{shield} {hp}");
}

#[test]
fn shield_first_takes_the_torso_arc_before_health_and_health_only_skips_it() {
    let d = GameData::embedded();
    let spec = HaloSpec {
        tiers: crate::zone::ZoneTable { head: 0, torso: 2, arms: 0, legs: 0 },
        capacity: crate::zone::ZoneTable { head: 0.0, torso: 40.0, arms: 0.0, legs: 0.0 },
        ..HaloSpec::NONE
    };
    let spill = d.weapons.spill_to_torso;
    let fresh = || (HaloState::full(&spec), Health::new(d.armor.zone_hp));
    // a hit smaller than the arc: all shield
    let (mut halo, mut health) = fresh();
    let cap = halo.shield.torso;
    apply_hurt(HazardHurt { shield_first: cap - 5.0, health_only: 0.0 }, &spec, &mut halo, &mut health, &spill);
    assert!((halo.shield.torso - 5.0).abs() < 1e-3);
    assert_eq!(health.hp.torso, health.max.torso, "the shield took it all");
    // past the arc: the rest to torso health
    let out = apply_hurt(HazardHurt { shield_first: 15.0, health_only: 0.0 }, &spec, &mut halo, &mut health, &spill);
    assert_eq!(halo.shield.torso, 0.0);
    assert!((health.max.torso - health.hp.torso - 10.0).abs() < 1e-3);
    assert!(!out.died);
    // health only: the shield is untouched
    let (mut halo, mut health) = fresh();
    apply_hurt(HazardHurt { shield_first: 0.0, health_only: 12.0 }, &spec, &mut halo, &mut health, &spill);
    assert_eq!(halo.shield.torso, cap);
    assert!((health.max.torso - health.hp.torso - 12.0).abs() < 1e-3);
    assert_eq!(health.hp.legs, health.max.legs, "limbs untouched");
    // enough of it kills
    let out = apply_hurt(HazardHurt { shield_first: 0.0, health_only: 1.0e4 }, &spec, &mut halo, &mut health, &spill);
    assert!(out.died && health.dead);
}

#[test]
fn bullets_lose_damage_in_water_and_stop_in_it() {
    let rules = BulletWater { loss_per_m: 0.015, stop_m: 60.0 };
    let ray = WaterRay { spans: vec![(10.0, 30.0), (50.0, 200.0)], rules };
    // dry up to 10 m
    assert_eq!(ray.effect(5.0), (None, 1.0));
    // 10 m of water: 15 % less
    let (stop, left) = ray.effect(20.0);
    assert!(stop.is_none() && (left - 0.85).abs() < 1e-4, "{left}");
    // the dry gap does not count
    let (_, left) = ray.effect(45.0);
    assert!((left - (1.0 - 0.015 * 20.0)).abs() < 1e-4);
    // 20 m in the first span + 40 m in the second: stopped at 90 m, with 60 m of loss
    let (stop, left) = ray.effect(150.0);
    assert!((stop.unwrap() - 90.0).abs() < 1e-3, "{stop:?}");
    assert!((left - (1.0 - 0.015 * 60.0)).abs() < 1e-4);
}

#[test]
fn water_is_sampled_into_spans_along_a_ray() {
    // water below y = 0, a ray going down and level
    let wet = |p: Vec3| p.y < 0.0;
    let spans = sample_water(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y, 20.0, 0.5, 60.0, wet);
    assert_eq!(spans.len(), 1);
    assert!((spans[0].0 - 5.5).abs() < 0.51 && (spans[0].1 - 20.0).abs() < 1e-3, "{spans:?}");
    // a level ray in the water stops sampling past `stop_m`
    let spans = sample_water(Vec3::new(0.0, -1.0, 0.0), Vec3::X, 500.0, 0.5, 60.0, wet);
    assert!(spans[0].1 <= 61.0, "{spans:?}");
    assert!(sample_water(Vec3::Y, Vec3::X, 100.0, 0.5, 60.0, wet).is_empty());
}

/// LANTERN REEF's water through the shot code: a bullet fired through the open sea loses `bullet_loss_per_m` a metre
/// and stops after `bullet_stop_m` (its RON), the host's re-trace (`PenetrationFile::trace`) and the client's alike; on
/// a dry map the same shot keeps everything.
#[test]
fn a_shot_through_lantern_reefs_sea_loses_damage_and_stops() {
    use crate::level::Level;
    use crate::maps::new_maps::lantern_reef;
    let d = GameData::embedded();
    let w = &lantern_reef::data::ReefData::get().water;
    let level = Level { name: lantern_reef::MAP_ID.into(), kill_y: -500.0, ..Default::default() };
    level.pose_raid(RaidTime::new(0, 60.0));
    let round = d.penetration.round("ar7_mako", crate::data::AmmoChoice::STANDARD);
    // level, 1 m above the seabed far out in the sea: water all the way
    let origin = Vec3::new(5000.0, 1.0, -5000.0);
    let near = d.penetration.trace(&level.world, origin, Vec3::X, 20.0, round);
    assert!((near.damage - (1.0 - w.bullet_loss_per_m * 20.0)).abs() < 0.02, "20 m of water: {}", near.damage);
    assert!(near.alive_at(20.0));
    let far = d.penetration.trace(&level.world, origin, Vec3::X, 200.0, round);
    assert!((far.end - w.bullet_stop_m).abs() < 0.6, "stops after {} m: {}", w.bullet_stop_m, far.end);
    assert!(!far.alive_at(w.bullet_stop_m + 1.0));
    // the same shot on a map without water
    let dry = Level { name: "test".into(), kill_y: -500.0, ..Default::default() };
    dry.pose_raid(RaidTime::new(0, 60.0));
    let t = d.penetration.trace(&dry.world, origin, Vec3::X, 200.0, round);
    assert_eq!((t.end, t.damage), (200.0, 1.0));
}

/// HOLLOW SUN's vent hazards as the controller and the host take them (BUILD_NOTES request 4): the flooded galleries
/// wade at `wade_speed_mult` with no sprint, slide or jet and hurt shield first over the head; the surge pushes down the
/// Outfall Slot; outside a vent nothing.
#[test]
fn hollow_suns_vent_hazards_reach_the_controller() {
    use crate::maps::new_maps::hollow_sun::{self, data::HollowSunData, vent};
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
    let slot = crate::maps::new_maps::hollow_sun::terrain::cuts().iter().find(|c| c.name == "outfall_slot").unwrap();
    let (p0, p1) = (slot.pts[0].0, slot.pts[1].0);
    let mid = (p0 + p1) * 0.5;
    let ground = crate::maps::new_maps::hollow_sun::terrain::height(mid);
    let h = vent::hazard_at(&vent::Schedule::default(), v.first_at_s + 20.0, Vec3::new(mid.x, mid.y, ground));
    let e = hollow_sun::environment_at(bevy(mid.x, mid.y, ground), &at(20.0));
    assert!(h.current.length() > 0.0, "the surge runs: {h:?}");
    assert_eq!(e.movement.push, Vec3::new(h.current.x, 0.0, -h.current.y));
    assert_eq!(e.shield_first_hp_s, h.hp_s);
}
