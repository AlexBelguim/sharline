//! The link spike (`ThrowKind::Knife`) and the wheels' picks (DESIGN_DELTAS.md sections 64 and 65).

use super::*;
use crate::GameData;
use crate::grenade::{Body, blast_hit};
use crate::hitbox::Pose;
use crate::movement::Stance;
use crate::movement::collision::{Brush, BrushKind};

const DT: f32 = 1.0 / 60.0;

/// A floor at y = 0 and a wall facing -x at x = 20.
fn yard() -> Level {
    let mut level = Level { kill_y: -20.0, ..Default::default() };
    level.world.push(Brush::cuboid(Vec3::new(-100.0, -1.0, -100.0), Vec3::new(100.0, 0.0, 100.0), BrushKind::Solid));
    level.world.push(Brush::cuboid(Vec3::new(20.0, 0.0, -100.0), Vec3::new(21.0, 5.0, 100.0), BrushKind::Solid));
    level
}

fn knife_from(eye: Vec3, yaw: f32, pitch: f32, d: &GameData, level: &Level) -> Projectile {
    let (origin, vel) = launch_knife(&d.throwables, &level.world, eye, Vec3::ZERO, yaw, pitch);
    let l = Launch { kind: ThrowKind::Knife, seq: 1, origin, vel, ..Default::default() };
    Projectile::new(ThrowId { owner: 1, seq: 1 }, &l)
}

#[test]
fn picks_roundtrip() {
    for kind in ThrowKind::ALL {
        for quick in [false, true] {
            assert_eq!(decode_throw_pick(encode_throw_pick(kind, quick)), Some((kind, quick)));
        }
    }
    assert_eq!(decode_throw_pick(0), None);
    assert_eq!(decode_throw_pick(ThrowKind::ALL.len() as u8 + 1), None);
    assert_eq!(ThrowKind::Knife.button(), 0, "no key of its own: the wheels pick it");
    let mut kit = ThrowKit { knife: 1, ..Default::default() };
    assert!(kit.pick_up_knife(2) && !kit.pick_up_knife(2), "carry at most two");
    assert_eq!(kit.knife, 2);
    assert_eq!(kit.total(), 2);
}

/// A thrown knife flies fast and flat: level at chest height it is still well up 10 m out (a grenade's tap lob is on the
/// ground by then), and the wall it meets holds it by the point: it stands there, its balance point `stuck_m` off.
#[test]
fn a_spike_flies_fast_and_flat_and_sticks_in_a_wall() {
    let d = GameData::embedded();
    let level = yard();
    let mut k = knife_from(Vec3::new(0.0, 1.5, 0.0), -std::f32::consts::FRAC_PI_2, 0.0, &d, &level);
    assert!(k.vel.length() > 20.0, "fast: {}", k.vel.length());
    let mut at_10 = None;
    let mut landed = None;
    for _ in 0..600 {
        match k.step(&d.throwables, &level, DT) {
            Flight::Burst { at } => {
                landed = Some(at);
                break;
            }
            Flight::Lost => panic!("lost"),
            _ => {}
        }
        if at_10.is_none() && k.pos.x >= 10.0 {
            at_10 = Some(k.pos.y);
        }
    }
    let y10 = at_10.expect("it reached 10 m");
    assert!(y10 > 1.0, "flat: {y10} m up 10 m out");
    let at = landed.expect("it came to rest");
    assert!(at.y > 0.3, "still up on the wall: {at}");
    let out = (20.0 - at.x) / k.tip.x;
    assert!((out - d.throwables.knife.stuck_m).abs() < 0.01, "its balance point stands off the wall: {out}");
    assert!(k.tip.x > 0.9 && (k.tip.length() - 1.0).abs() < 1e-3, "point first: {}", k.tip);
}

/// Thrown down it stands in the floor; along a wall it glances off and lands beyond.
#[test]
fn a_spike_stands_in_the_floor_and_glances_off_a_shallow_wall() {
    let d = GameData::embedded();
    let level = yard();
    let east = -std::f32::consts::FRAC_PI_2;
    let land = |eye: Vec3, yaw: f32, pitch: f32| {
        let mut k = knife_from(eye, yaw, pitch, &d, &level);
        for _ in 0..600 {
            if let Flight::Burst { at } = k.step(&d.throwables, &level, DT) {
                return (at, k);
            }
        }
        panic!("it never landed");
    };
    let (at, k) = land(Vec3::new(0.0, 1.5, 0.0), east, -0.8);
    assert!(k.tip.y < -0.5, "point down: {}", k.tip);
    assert!((at.y / -k.tip.y - d.throwables.knife.stuck_m).abs() < 0.01, "standing in the floor: {at}");
    // Nearly along the wall at x = 20: it does not stay where it touched.
    let (at, _) = land(Vec3::new(19.0, 1.5, 0.0), east + 1.4, 0.0);
    assert!(at.x < 20.0 && at.z.abs() > 8.0, "it glanced off: {at}");
}

/// A spike that cut a link stands in the body it met and goes where it goes, then drops to the floor there and lies
/// loose. One whose body is gone drops at once.
#[test]
fn a_spike_rides_its_victim_and_then_drops() {
    let d = GameData::embedded();
    let level = yard();
    let eye = Vec3::new(0.0, 1.2, 0.0);
    let body = |x: f32, z: f32| Body { id: 7, feet: Vec3::new(x, 0.0, z), height: 1.8, radius: 0.32 };
    let ride = |ticks: u32, leaves: bool| {
        let mut w = ThrowWorld::default();
        let yaw = -std::f32::consts::FRAC_PI_2;
        let (origin, vel) = launch_knife(&d.throwables, &level.world, eye, Vec3::ZERO, yaw, 0.0);
        w.throw(1, &Launch { kind: ThrowKind::Knife, seq: 2, origin, vel, ..Default::default() });
        let id = loop {
            let ev = w.step_among(&d.throwables, &level, DT, &[body(6.0, 0.0)]);
            if let Some(WorldEvent::KnifeHit { id, .. }) = ev.first() {
                break *id;
            }
        };
        w.stick(id, body(6.0, 0.0).feet, ticks);
        let hit = w.projectiles[0].pos - body(6.0, 0.0).feet;
        for i in 1..600u32 {
            let b = body(6.0, i as f32 * 0.05);
            let bodies = if leaves { vec![] } else { vec![b] };
            for ev in w.step_among(&d.throwables, &level, DT, &bodies) {
                if let WorldEvent::SpikeLanded { at, tip, .. } = ev {
                    return (i, at, tip);
                }
            }
            if !leaves && i <= ticks {
                let off = w.projectiles[0].pos - b.feet;
                assert!(off.y > 0.8 && off.abs_diff_eq(hit, 1e-3), "it rides along: {off} from {hit}");
            }
        }
        panic!("it never dropped");
    };
    let (i, at, tip) = ride(90, false);
    assert!(i > 90, "after its time: {i}");
    assert!((at.z - 90.0 * 0.05).abs() < 0.3 && at.y.abs() < 0.05, "at their feet by then: {at}");
    assert_eq!(tip, Vec3::ZERO, "it lies loose");
    let (i, at, _) = ride(90, true);
    assert!(i < 60 && at.z.abs() < 0.3, "gone: it drops at once ({i}, {at})");
}

/// The cut is always short: a stab's is longer than a throw's, and both are under the EMP grenade's shortest. A head
/// or a torso behind a full strong shield takes no health damage, so nothing is cut.
#[test]
fn the_link_cut_is_short_and_a_shield_stops_it() {
    let d = GameData::embedded();
    let cut = d.throwables.knife.link_cut;
    assert!(cut.power > 0.0 && cut.power <= 1.0);
    assert!(0.0 < cut.thrown_s && cut.thrown_s < cut.stab_s && cut.stab_s < d.throwables.emp.min_s, "{cut:?}");
    let mut t = d.throwables.clone();
    t.knife.link_cut.power = 1.5;
    assert!(t.validate().is_err(), "power over 1");
    let to_hp = |tier: u8| {
        let halo = crate::gear::HaloChoice::of_tier(&d.rules.deathmatch_loadout, tier, &d.armor);
        let spec = crate::combat::HaloSpec::from_armor(&d.armor.resolve_halo(&halo));
        let mut state = crate::combat::HaloState::full(&spec);
        let mut hp = crate::combat::Health::new(d.armor.zone_hp);
        let k = &d.throwables.knife;
        let zone = crate::Zone::Torso;
        blast_hit(zone, k.damage[zone], &d.weapons.spill_to_torso, &spec, &mut state, &mut hp).to_hp
    };
    assert!(to_hp(0) > 0.0, "a bare torso: cut");
    assert_eq!(to_hp(4), 0.0, "a full T4 arc: not cut");
}

/// It meets the first body on its line once (never its thrower's), drops off it and lands near it; the zone it lands
/// on comes from the height it met the body at.
#[test]
fn a_knife_hits_the_first_body_once_then_drops() {
    let d = GameData::embedded();
    let level = yard();
    let eye = Vec3::new(0.0, 1.55, 0.0);
    let mut k = knife_from(eye, -std::f32::consts::FRAC_PI_2, 0.0, &d, &level);
    let bodies = [
        Body { id: 1, feet: Vec3::new(0.0, 0.0, 0.0), height: 1.8, radius: 0.32 },
        Body { id: 7, feet: Vec3::new(6.0, 0.0, 0.0), height: 1.8, radius: 0.32 },
        Body { id: 8, feet: Vec3::new(9.0, 0.0, 0.0), height: 1.8, radius: 0.32 },
    ];
    let mut hits = vec![];
    let mut rest = None;
    for _ in 0..600 {
        match k.step_among(&d.throwables, &level, &bodies, DT) {
            Flight::Hit { at, body } => hits.push((body, at)),
            Flight::Burst { at } => {
                rest = Some(at);
                break;
            }
            _ => {}
        }
    }
    assert_eq!(hits.len(), 1, "{hits:?}");
    let (body, at) = hits[0];
    assert_eq!(body, 7, "the first body on its line, not its thrower");
    let rest = rest.expect("it lands");
    assert!(rest.distance(Vec3::new(at.x, 0.0, at.z)) < 1.0, "at the victim's feet: {rest} vs {at}");
    assert_eq!(crate::hitbox::zone_at_height(&d, Stance::Stand, at.y), crate::Zone::Head);
    assert_eq!(crate::hitbox::zone_at_height(&d, Stance::Stand, 1.1), crate::Zone::Torso);
    assert_eq!(crate::hitbox::zone_at_height(&d, Stance::Stand, 0.4), crate::Zone::Legs);
    // Crouched, the head is lower.
    assert_eq!(crate::hitbox::zone_at_height(&d, Stance::Crouch, 1.0), crate::Zone::Head);
    // The world turns a hit into its event.
    let mut w = ThrowWorld::default();
    let (origin, vel) = launch_knife(&d.throwables, &level.world, eye, Vec3::ZERO, -std::f32::consts::FRAC_PI_2, 0.0);
    w.throw(1, &Launch { kind: ThrowKind::Knife, seq: 2, origin, vel, ..Default::default() });
    let mut events = vec![];
    for _ in 0..600 {
        events.extend(w.step_among(&d.throwables, &level, DT, &bodies));
    }
    assert!(events.iter().any(|e| matches!(e, WorldEvent::KnifeHit { body: 7, .. })));
    assert!(events.iter().any(|e| matches!(e, WorldEvent::SpikeLanded { tip: Vec3::ZERO, .. })));
    assert!(w.projectiles.is_empty() && w.smokes.is_empty() && w.fires.is_empty(), "a knife leaves no area");
}

/// The knife's damage goes through the halo like a blast: it kills a bare head, not a head under a deathmatch T3 or
/// T4 arc; a bare torso takes two; through the default T2 arc the torso takes three.
#[test]
fn a_knife_kills_a_bare_head_and_two_take_a_bare_torso() {
    let d = GameData::embedded();
    let k = &d.throwables.knife;
    let spill = &d.weapons.spill_to_torso;
    let kit = &d.rules.deathmatch_loadout;
    let hit = |tier: u8, zone: crate::Zone, n: u32| {
        let halo = crate::gear::HaloChoice::of_tier(kit, tier, &d.armor);
        let spec = crate::combat::HaloSpec::from_armor(&d.armor.resolve_halo(&halo));
        let mut state = crate::combat::HaloState::full(&spec);
        let mut hp = crate::combat::Health::new(d.armor.zone_hp);
        (0..n).any(|_| blast_hit(zone, k.damage[zone], spill, &spec, &mut state, &mut hp).died)
    };
    use crate::Zone::*;
    assert!(hit(0, Head, 1), "a bare head");
    assert!(hit(1, Head, 1) && hit(2, Head, 1), "T1 and T2 head arcs do not save it");
    assert!(!hit(3, Head, 1) && !hit(4, Head, 1), "T3 and T4 head arcs do");
    assert!(!hit(0, Torso, 1) && hit(0, Torso, 2), "two on a bare torso");
    assert!(!hit(2, Torso, 2) && hit(2, Torso, 3), "three through T2");
}

/// The wheel's pick takes a knife in hand (no toggle; nothing without one left); LMB throws it on the press (a short
/// wind-up, the knife's own launch), RMB slashes and keeps it in hand, landing `hit_s` into the slash. A quick pick (a
/// tap of the grenade wheel) throws at once.
#[test]
fn the_knife_in_hand_throws_on_a_press_and_slashes() {
    let d = GameData::embedded();
    let t = &d.throwables;
    let hz = d.net.tick_hz;
    let mut h = ThrowHand::new(ThrowKit { knife: 2, ..Default::default() });
    let none = Buttons::default();
    let pick = encode_throw_pick(ThrowKind::Knife, false);
    h.step_with(&t.throw, Some(&t.knife), none, pick, true, hz);
    assert_eq!(h.selected, Some(ThrowKind::Knife));
    h.step_with(&t.throw, Some(&t.knife), none, pick, true, hz);
    assert_eq!(h.selected, Some(ThrowKind::Knife), "a second pick keeps it (no toggle)");
    // RMB: a slash; it lands hit_s in; the knife stays in hand.
    let ev = h.step_with(&t.throw, Some(&t.knife), Buttons(Buttons::ADS), 0, true, hz);
    assert!(ev.slash_started && h.busy());
    let mut landed_at = None;
    for i in 1..200 {
        let ev = h.step_with(&t.throw, Some(&t.knife), none, 0, true, hz);
        if ev.slashed {
            landed_at = Some(i);
        }
        if h.slash == 0 {
            break;
        }
    }
    assert_eq!(landed_at, Some(secs_to_ticks(t.knife.slash.hit_s, hz) as i32));
    assert_eq!((h.selected, h.left.knife), (Some(ThrowKind::Knife), 2), "a slash keeps the knife");
    // LMB: the throw, after the knife's wind-up.
    let ev = h.step_with(&t.throw, Some(&t.knife), Buttons(Buttons::FIRE), 0, true, hz);
    assert_eq!(ev.started, Some(ThrowKind::Knife));
    let mut released = None;
    for i in 1..200 {
        if let Some(r) = h.step_with(&t.throw, Some(&t.knife), none, 0, true, hz).released {
            released = Some((i, r));
            break;
        }
    }
    let (ticks, (kind, _, _, _)) = released.expect("it leaves the hand");
    assert_eq!((kind, ticks), (ThrowKind::Knife, secs_to_ticks(t.knife.windup_s, hz) as i32));
    assert_eq!(h.left.knife, 1);
    // A quick pick throws at once.
    while h.busy() {
        h.step_with(&t.throw, Some(&t.knife), none, 0, true, hz);
    }
    let ev = h.step_with(&t.throw, Some(&t.knife), none, encode_throw_pick(ThrowKind::Knife, true), true, hz);
    assert_eq!(ev.started, Some(ThrowKind::Knife));
    assert!(h.windup.is_some());
    // None left: a pick does nothing.
    while h.busy() {
        h.step_with(&t.throw, Some(&t.knife), none, 0, true, hz);
    }
    assert_eq!(h.left.knife, 0);
    h.step_with(&t.throw, Some(&t.knife), none, pick, true, hz);
    assert_eq!(h.selected, None);
}

/// A quick pick of a grenade (the grenade wheel's tap) winds up an overhand throw at `quick_charge` at once.
#[test]
fn a_quick_pick_throws_a_grenade_at_the_quick_charge() {
    let d = GameData::embedded();
    let t = &d.throwables;
    let mut h = ThrowHand::new(ThrowKit { smoke: 1, ..Default::default() });
    let ev = h.step_with(
        &t.throw,
        Some(&t.knife),
        Buttons::default(),
        encode_throw_pick(ThrowKind::Smoke, true),
        true,
        d.net.tick_hz,
    );
    assert_eq!(ev.started, Some(ThrowKind::Smoke));
    let w = h.windup.unwrap();
    assert_eq!(w.style, ThrowStyle::Overhand);
    assert!((w.charge as f32 / u16::MAX as f32 - t.throw.quick_charge).abs() < 1e-3);
    // Hands busy: nothing.
    let mut h = ThrowHand::new(ThrowKit { smoke: 1, ..Default::default() });
    let pick = encode_throw_pick(ThrowKind::Smoke, true);
    h.step_with(&t.throw, Some(&t.knife), Buttons::default(), pick, false, d.net.tick_hz);
    assert!(h.windup.is_none() && h.selected.is_none());
}

/// A slash meets the nearest enemy hitbox in its reach on the view or a little either side, never through a wall.
#[test]
fn a_slash_meets_what_is_in_reach() {
    let d = GameData::embedded();
    let level = yard();
    let eye = Vec3::new(0.0, 1.55, 0.0);
    let east = -std::f32::consts::FRAC_PI_2;
    let pose = |x: f32, z: f32| Pose::new(Vec3::new(x, 0.0, z), 0.0, Stance::Stand);
    let reach = d.throwables.knife.slash.range_m;
    let near = [(5, pose(reach - 0.6, 0.0))];
    let hit = slash_target(&d, &level, eye, east, 0.0, &near).expect("in reach");
    assert_eq!((hit.0, hit.1), (5, crate::Zone::Head));
    assert!(slash_target(&d, &level, eye, east, 0.0, &[(5, pose(reach + 0.5, 0.0))]).is_none(), "out of reach");
    assert!(slash_target(&d, &level, eye, -east, 0.0, &near).is_none(), "behind");
    // A little to the side: the fan finds them.
    let side = [(6, pose(1.2, 0.3))];
    assert!(slash_target(&d, &level, eye, east, -0.4, &side).is_some(), "the fan");
    // Through a wall: nothing.
    let walled = Level { ..yard() };
    walled.world.set_movers(vec![Brush::cuboid(Vec3::new(0.5, 0.0, -2.0), Vec3::new(0.6, 3.0, 2.0), BrushKind::Solid)]);
    assert!(slash_target(&d, &walled, eye, east, 0.0, &near).is_none());
}
