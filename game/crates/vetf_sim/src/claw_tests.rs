use super::*;
use crate::combat::{HaloSpec, HaloState, Health};
use crate::data::Core;
use crate::gear::HaloChoice;
use crate::grenade::blast_hit;
use crate::hitbox::zone_boxes;
use crate::movement::Stance;
use crate::movement::collision::{Brush, BrushKind};

fn data() -> GameData {
    GameData::embedded()
}

/// SCRAP CLAW's swipe numbers (`frames.ron`).
fn swipe(d: &GameData) -> SwipeSpec {
    d.frame("scrap_claw").claw().expect("SCRAP CLAW has the claw").swipe
}

fn stand(x: f32, z: f32) -> Pose {
    Pose::new(Vec3::new(x, 0.0, z), 0.0, Stance::Stand)
}

/// The attacker's eye, looking down -z (yaw 0, level).
const EYE: (Vec3, f32, f32) = (Vec3::new(0.0, 1.6, 0.0), 0.0, 0.0);

/// The swipe's timing at the data's tick rate: a press starts it (the wind-up), it lands once, `hit_s` after the press,
/// and is over 0.4 s after it; then the cooldown, and only then does a press swipe again. A press while it runs or
/// cools does nothing, nor one the claw is not free for. `since_s` counts the seconds since the press.
#[test]
fn the_swipe_winds_up_lands_once_and_cools_down() {
    let d = data();
    let s = swipe(&d);
    let hz = d.net.tick_hz;
    let total = s.total_ticks(hz);
    assert_eq!(total, crate::weapon::secs_to_ticks(0.4, hz), "0.4 s in all");
    assert!(s.hit_tick(hz) > crate::weapon::secs_to_ticks(s.windup_s, hz), "it lands after the wind-up");
    let mut c = ClawState::default();
    assert!(c.ready() && c.since_s(hz).is_none());
    assert_eq!(c.step(&s, true, false, hz), ClawEvents::default(), "not while the claw is busy (a mantle, an item)");
    assert_eq!(c.step(&s, false, true, hz), ClawEvents::default(), "nothing without the key");
    let ev = c.step(&s, true, true, hz);
    assert!(ev.started && !ev.swiped);
    assert_eq!((c.swipe, c.count, c.since_s(hz)), (Some(0), 1, Some(0.0)));
    let mut landed = Vec::new();
    let mut ticks = 1;
    while c.swipe.is_some() {
        // The key held, or pressed again, changes nothing while it runs.
        let ev = c.step(&s, true, true, hz);
        assert!(!ev.started);
        if ev.swiped {
            landed.push(ticks);
        }
        if let Some(t) = c.since_s(hz) {
            assert!((t - ticks as f32 / hz as f32).abs() < 1e-5);
        }
        ticks += 1;
        assert!(ticks < 1000);
    }
    assert_eq!(landed, [s.hit_tick(hz)], "it lands once");
    assert!((landed[0] as f32 / hz as f32 - s.hit_s).abs() <= 0.5 / hz as f32 + 1e-6);
    assert_eq!(ticks - 1, total, "over {total} ticks after the press");
    // The cooldown.
    let cool = crate::weapon::secs_to_ticks(s.cooldown_s, hz);
    assert_eq!(c.cooldown, cool);
    assert!(!c.ready());
    for _ in 0..cool {
        assert_eq!(c.step(&s, true, true, hz), ClawEvents::default(), "cooling down");
    }
    assert!(c.ready());
    assert!(c.step(&s, true, true, hz).started, "ready again {} s after the press", (total + cool) as f32 / hz as f32);
    assert_eq!(c.count, 2);
}

/// Reach: a standing enemy straight ahead 1.9 m away is hit (on the head, at eye level), one 2.2 m away is not. Arc:
/// one 1.5 m away 35 degrees off the view, either side, is hit; at 50 degrees it is not, nor behind. A wall in between
/// stops it; of two in reach, the nearer is hit.
#[test]
fn the_swipe_reaches_two_metres_across_its_arc() {
    let d = data();
    let s = swipe(&d);
    let level = Level::default();
    let hit = |targets: &[(u64, Pose)]| swipe_target(&d, &level, &s, EYE, targets);
    let near = hit(&[(7, stand(0.0, -1.9))]).expect("1.9 m ahead");
    assert_eq!((near.victim, near.zone), (7, Zone::Head));
    assert!(near.dist <= s.reach_m && (near.point.distance(EYE.0) - near.dist).abs() < 1e-4);
    assert!((near.point.z + 1.9 - 0.12).abs() < 1e-3, "on the head's front face");
    assert_eq!(hit(&[(7, stand(0.0, -2.2))]), None, "2.2 m is past its reach");
    let off = |deg: f32| {
        let a = deg.to_radians();
        stand(1.5 * a.sin(), -1.5 * a.cos())
    };
    assert!(hit(&[(7, off(35.0))]).is_some(), "35 degrees right");
    assert!(hit(&[(7, off(-35.0))]).is_some(), "35 degrees left");
    assert_eq!(hit(&[(7, off(50.0))]), None, "50 degrees: outside the 80-degree sweep");
    assert_eq!(hit(&[(7, off(-50.0))]), None);
    assert_eq!(hit(&[(7, stand(0.0, 1.5))]), None, "behind");
    // Looking down at a crouched enemy close by.
    let low = Pose { stance: Stance::Crouch, ..stand(0.0, -1.2) };
    assert_eq!(hit(&[(7, low)]), None, "a level swipe passes over a crouched head");
    let head = crate::hitbox::zone_center(&d, &low, Zone::Head).unwrap();
    let pitch = ((head.y - EYE.0.y) / (-head.z)).atan();
    assert!(swipe_target(&d, &level, &s, (EYE.0, 0.0, pitch), &[(7, low)]).is_some(), "aimed down, it meets it");
    // A wall between.
    let mut walled = Level::default();
    walled.world.push(Brush::cuboid(Vec3::new(-3.0, 0.0, -1.0), Vec3::new(3.0, 3.0, -0.9), BrushKind::Solid));
    assert_eq!(swipe_target(&d, &walled, &s, EYE, &[(7, stand(0.0, -1.9))]), None);
    // The nearest of two.
    let two = [(7, stand(0.3, -1.8)), (8, stand(-0.3, -1.1))];
    assert_eq!(hit(&two).map(|h| h.victim), Some(8));
    // The rays: 80 degrees in 5-degree steps, centred on the view.
    let rays = swipe_rays(&s, 0.0, 0.0);
    assert_eq!(rays.len(), 17);
    assert!(rays.iter().any(|r| (*r - Vec3::NEG_Z).length() < 1e-5), "one along the view");
    assert_eq!(swipe_rays(&SwipeSpec { arc_deg: 0.0, ..s }, 0.0, 0.0).len(), 1);
}

/// The damage (heavy, through the halo): a swipe on any zone never kills through a full halo of any core, on any
/// frame's body (each arc at the loadout cap, the frame's HP); it does kill a head with no halo, and a body with no halo
/// survives it. It hits harder than a hand cannon's body shot and the knife's slash. The halo takes it first (1:1),
/// then health.
#[test]
fn the_swipe_is_heavy_but_never_kills_through_a_full_halo() {
    let d = data();
    let s = swipe(&d);
    let spill = &d.weapons.spill_to_torso;
    let caps = d.armor.loadout_tier_caps;
    for frame in &d.frames.frames {
        let hp = d.frame_zone_hp(&frame.id);
        for core in Core::ALL {
            let spec = HaloSpec::from_armor(&d.armor.resolve_halo(&HaloChoice { core, tiers: caps }));
            for zone in Zone::ALL {
                let (mut halo, mut health) = (HaloState::full(&spec), Health::new(hp));
                let out = blast_hit(zone, s.damage[zone], spill, &spec, &mut halo, &mut health);
                assert!(!out.died, "{} {core:?} {zone:?}: a full halo holds one swipe", frame.id);
                assert!(out.absorbed > 0.0, "the arc takes it first");
            }
        }
    }
    // No halo: the head goes, the body holds.
    let none = HaloSpec::NONE;
    let (mut halo, mut health) = (HaloState::full(&none), Health::new(d.armor.zone_hp));
    assert!(blast_hit(Zone::Head, s.damage.head, spill, &none, &mut halo, &mut health).died);
    let (mut halo, mut health) = (HaloState::full(&none), Health::new(d.armor.zone_hp));
    let out = blast_hit(Zone::Torso, s.damage.torso, spill, &none, &mut halo, &mut health);
    assert!(!out.died && out.to_hp == s.damage.torso);
    // Heavy: more than a hand cannon's body shot and the knife's slash; a limb takes less than the body.
    let mastiff = d.weapon("hc50_mastiff").unwrap();
    assert!(s.damage.torso > mastiff.damage * mastiff.zone_mult.torso);
    assert!(s.damage.torso > d.throwables.knife.slash.damage.torso);
    assert!(s.damage.arms <= s.damage.torso && s.damage.legs <= s.damage.torso);
}

/// Through the player's tick (the host's, and the owner's prediction): on SCRAP CLAW the Melee key (and primary fire:
/// it is melee only) swipes once and it lands once, and its stowed gun never fires; with an item in hand the claw
/// waits. On every other frame the key does nothing and the gun fires.
#[test]
fn only_the_claw_frame_swipes_and_its_gun_keeps_firing() {
    use crate::data::{AmmoChoice, Mode};
    use crate::input::{Buttons, InputFrame};
    use crate::items::ItemState;
    use crate::movement::MoveState;
    use crate::player::{Loadout, Wounds, step};
    use crate::weapon::{WeaponLoadout, WeaponState};
    let d = data();
    let mut level = Level::default();
    level.world.push(Brush::cuboid(Vec3::splat(-50.0).with_y(-1.0), Vec3::splat(50.0).with_y(0.0), BrushKind::Solid));
    let setup = |frame: &str| {
        let mut l = Loadout::default_for(&d, Mode::Tdm).with_frame(frame);
        l.weapon = WeaponLoadout::resolve(&d, "hc50_mastiff", &[AmmoChoice::STANDARD; 6], &[]).unwrap();
        let (ms, ws, items) =
            (MoveState::spawn(Vec3::ZERO, 1.6), WeaponState::new(&d, &l.weapon), ItemState::for_loadout(&l));
        (l, ms, ws, items, Wounds::default())
    };
    for frame in ["scrap_claw", "standard", "rearview", "workframe"] {
        let (l, mut ms, mut ws, mut items, mut wounds) = setup(frame);
        for _ in 0..120 {
            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame::default());
        }
        let (mut started, mut landed, mut shots) = (0, 0, 0);
        for t in 0..60 {
            let fire = if t % 2 == 0 { Buttons::FIRE } else { 0 };
            let input = InputFrame { melee: t == 0, buttons: Buttons(fire), ..Default::default() };
            let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &input);
            started += ev.claw.started as u32;
            landed += ev.claw.swiped as u32;
            shots += ev.weapon.shot.is_some() as u32;
        }
        if frame == "scrap_claw" {
            assert_eq!(shots, 0, "melee only: the stowed gun never fires");
        } else {
            assert!(shots > 0, "{frame}: the gun fires on");
        }
        if frame == "scrap_claw" {
            assert_eq!((started, landed), (1, 1), "one press, one swipe, one hit");
            assert_eq!(items.claw.count, 1);
        } else {
            assert_eq!((started, landed), (0, 0), "{frame}: no claw, no swipe");
            assert_eq!(items.claw, ClawState::default());
        }
    }
    // An item in hand: the claw waits for it.
    let (l, mut ms, mut ws, mut items, mut wounds) = setup("scrap_claw");
    for _ in 0..120 {
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame::default());
    }
    let (use_item, use_zone) = crate::items::encode_pick(0, None);
    step(
        &d,
        &level,
        &l,
        &mut ms,
        &mut ws,
        &mut items,
        &mut wounds,
        &InputFrame { use_item, use_zone, ..Default::default() },
    );
    assert!(items.using.is_some());
    let ev = step(
        &d,
        &level,
        &l,
        &mut ms,
        &mut ws,
        &mut items,
        &mut wounds,
        &InputFrame { melee: true, ..Default::default() },
    );
    assert!(!ev.claw.started && items.claw.ready());
}

/// Lag compensation (as a hitscan claim's): an enemy backs away at 6 m/s; at the host's tick it is out of reach, but
/// the attacker, 0.1 s behind, saw it in reach: the swipe on the poses rewound to the attacker's view meets it, the one
/// on where it is now does not. The rewind is capped at `max_rewind_s` and needs a sane delay.
#[test]
fn a_rewound_swipe_meets_the_victim_where_the_attacker_saw_it() {
    let d = data();
    let s = swipe(&d);
    let level = Level::default();
    let hz = d.net.tick_hz as f32;
    let mut h = PoseHistory::default();
    for t in 0..=100u32 {
        // At z = -2.6 at tick 100 (its head's front 2.48 m from the eye: out of reach), 0.6 m nearer 0.1 s before.
        h.push(t, stand(0.0, -2.6 + (100 - t) as f32 * 6.0 / hz), 120);
    }
    let victims = [(7u64, &h)];
    let now = rewound_targets(&victims, view_tick(&d, 100, 0.0));
    assert_eq!(swipe_target(&d, &level, &s, EYE, &now), None, "where it is now: out of reach");
    let seen = view_tick(&d, 100, 0.1 * hz);
    assert!((seen - (100.0 - 0.1 * hz)).abs() < 1e-4);
    let then = rewound_targets(&victims, seen);
    assert!((then[0].1.pos.z + 2.0).abs() < 1e-3, "where the attacker saw it: 2 m away");
    assert_eq!(swipe_target(&d, &level, &s, EYE, &then).map(|h| h.victim), Some(7));
    // The rewind is capped like a claim's, and a bad delay is none.
    let max = d.combat.shot_validation.max_rewind_s * hz;
    assert!((view_tick(&d, 100, 1000.0) - (100.0 - max)).abs() < 1e-4);
    assert_eq!(view_tick(&d, 100, f32::NAN), 100.0);
    assert_eq!(view_tick(&d, 100, -5.0), 100.0);
    assert!(rewound_targets(&[(9, &PoseHistory::default())], seen).is_empty(), "no history, no target");
    // The claw's own box takes swipes like any body's: SCRAP CLAW's claw counts as the arm.
    let claw = stand(0.0, -1.0).with_body(d.body_of("scrap_claw"));
    assert!(zone_boxes(&d, &claw).filter(|b| b.zone == Zone::Arms).count() >= 3, "both arms and the claw");
}

// ---------------------------------------------------------------------------------------------- energy (DIRECTION_LOG 34)

fn abilities(d: &GameData) -> ClawAbilities {
    *d.frame("scrap_claw").claw_abilities().expect("SCRAP CLAW's energy is on")
}

/// The numbers: a 100-point pool refilling 0.6 s after the last spend, full in 3 s; a +45 % burst of 1.5 s at most from
/// a full pool; a guard that blocks within 50 degrees either side, slows to 70 % and rests 0.5 s. A frame without
/// abilities (switched off) has none.
#[test]
fn scrap_claws_energy_numbers() {
    let d = data();
    let a = abilities(&d);
    assert_eq!((a.energy.max, a.energy.refill_delay_s, a.energy.refill_full_s), (100.0, 0.6, 3.0));
    assert!((a.burst.speed_mult - 1.45).abs() < 1e-6);
    assert!((a.energy.max / a.burst.drain_per_s - 1.5).abs() < 0.01, "1.5 s from a full pool");
    assert_eq!((a.guard.front_arc_deg, a.guard.move_mult, a.guard.cooldown_s), (50.0, 0.7, 0.5));
    assert!(a.guard.per_block > 0.0 && a.guard.drain_per_s > 0.0);
    assert!(a.validate().is_ok());
    assert!(d.frame("standard").claw_abilities().is_none());
    let bad = |edit: fn(&mut ClawAbilities)| {
        let mut x = a;
        edit(&mut x);
        x.validate().is_err()
    };
    assert!(bad(|x| x.energy.max = 0.0));
    assert!(bad(|x| x.burst.speed_mult = 0.5), "a burst that slows");
    assert!(bad(|x| x.guard.move_mult = 1.5), "a guard that speeds up");
    assert!(bad(|x| x.guard.front_arc_deg = 120.0));
    assert!(bad(|x| x.burst.min_start = 200.0), "more than the pool to start");
    assert!(bad(|x| x.guard.per_block = f32::NAN));
}

/// The pool drains while the burst runs, waits `refill_delay_s` after the last spend, then refills to full in
/// `refill_full_s`; letting go mid-pause and holding again restarts the pause.
#[test]
fn energy_drains_waits_then_refills_fast() {
    let d = data();
    let a = abilities(&d);
    let hz = d.net.tick_hz;
    let dt = 1.0 / hz as f32;
    let mut c = ClawState::default();
    assert_eq!(c.energy(&a.energy), a.energy.max, "a life starts full");
    // Half a second of burst.
    let n = hz / 2;
    for _ in 0..n {
        c.step_abilities(&a, true, false, true, hz);
    }
    let spent = a.burst.drain_per_s * dt * n as f32;
    assert!((c.energy(&a.energy) - (a.energy.max - spent)).abs() < 0.05, "{} left", c.energy(&a.energy));
    // Let go: nothing comes back for the pause.
    let after = c.energy(&a.energy);
    let pause = crate::weapon::secs_to_ticks(a.energy.refill_delay_s, hz);
    for _ in 0..pause {
        c.step_abilities(&a, false, false, true, hz);
        assert_eq!(c.energy(&a.energy), after, "waiting");
    }
    // Then it refills at max / refill_full_s.
    c.step_abilities(&a, false, false, true, hz);
    let rate = a.energy.max / a.energy.refill_full_s;
    assert!((c.energy(&a.energy) - (after + rate * dt)).abs() < 1e-3);
    let mut t = 1;
    while c.energy(&a.energy) < a.energy.max {
        c.step_abilities(&a, false, false, true, hz);
        t += 1;
        assert!(t < 10 * hz as usize);
    }
    let want = (a.energy.max - after) / rate;
    assert!((t as f32 * dt - want).abs() <= 2.0 * dt, "full again {} s after the pause", t as f32 * dt);
    // An empty pool refills from empty to full in refill_full_s.
    let mut e = ClawState { spent: a.energy.max, ..Default::default() };
    let (mut ticks, full) = (0, (a.energy.refill_full_s * hz as f32).round() as usize);
    while e.energy(&a.energy) < a.energy.max {
        e.step_abilities(&a, false, false, true, hz);
        ticks += 1;
        assert!(ticks < 10 * hz as usize);
    }
    assert!((ticks as i64 - full as i64).abs() <= 2, "{ticks} ticks, about {full}");
}

/// The speed burst: +45 % while it runs; from a full pool it lasts 1.5 s at most, then stops and stays off while the
/// key stays held, until it is let go (and the pool has `min_start` again). It needs `min_start` to start, and does
/// not run behind a raised guard.
#[test]
fn the_burst_speeds_up_and_runs_out() {
    let d = data();
    let a = abilities(&d);
    let hz = d.net.tick_hz;
    let mut c = ClawState::default();
    assert_eq!(c.speed_mult(&a), 1.0);
    let ev = c.step_abilities(&a, true, false, true, hz);
    assert!(ev.burst_started && c.burst == Some(0));
    assert!((c.speed_mult(&a) - 1.45).abs() < 1e-6);
    let mut ticks = 1;
    while c.burst.is_some() {
        c.step_abilities(&a, true, false, true, hz);
        ticks += 1;
        assert!(ticks < 10 * hz as usize);
    }
    let ran = ticks as f32 / hz as f32;
    assert!((ran - 1.5).abs() <= 0.05, "1.5 s from a full pool, ran {ran} s");
    assert!(c.energy(&a.energy) <= 1e-3 && c.speed_mult(&a) == 1.0);
    // Held on: it does not start again, though the pool refills.
    for _ in 0..(3 * hz) {
        let ev = c.step_abilities(&a, true, false, true, hz);
        assert!(!ev.burst_started && c.burst.is_none());
    }
    assert!(c.energy(&a.energy) > a.burst.min_start, "the pool refilled meanwhile");
    c.step_abilities(&a, false, false, true, hz);
    assert!(c.step_abilities(&a, true, false, true, hz).burst_started, "let go and pressed again: it runs");
    // Below min_start it does not start.
    let mut low = ClawState { spent: a.energy.max - a.burst.min_start * 0.5, ..Default::default() };
    assert!(!low.step_abilities(&a, true, false, true, hz).burst_started);
    // Not behind a raised guard: the guard takes the claw.
    let mut g = ClawState::default();
    g.step_abilities(&a, true, true, true, hz);
    assert!(g.guard.is_some() && g.burst.is_none(), "the guard takes the claw: no burst behind it");
}

/// The guard: it rises with the aim button held, with `min_start` energy, and drains while up; it drops when let go,
/// when the claw gets busy or the pool runs out, then rests `cooldown_s` before it can rise again. A blocked bullet
/// costs `per_block` (and restarts the refill's pause). It slows to 70 %.
#[test]
fn the_guard_rises_drains_drops_and_rests() {
    let d = data();
    let a = abilities(&d);
    let hz = d.net.tick_hz;
    let dt = 1.0 / hz as f32;
    let mut c = ClawState::default();
    assert!(!c.step_abilities(&a, false, true, false, hz).guard_raised, "not while the claw is busy");
    let ev = c.step_abilities(&a, false, true, true, hz);
    assert!(ev.guard_raised && c.guard == Some(0));
    assert!((c.speed_mult(&a) - 0.7).abs() < 1e-6);
    for _ in 0..hz {
        c.step_abilities(&a, false, true, true, hz);
    }
    let drained = a.guard.drain_per_s * dt * (hz + 1) as f32;
    assert!((c.energy(&a.energy) - (a.energy.max - drained)).abs() < 0.05, "it drains while up");
    assert!(c.guard_up(&a.guard, hz) >= 1.0, "fully up after raise_s");
    // A blocked bullet.
    let before = c.energy(&a.energy);
    c.block(&a, hz);
    assert!((before - c.energy(&a.energy) - a.guard.per_block).abs() < 1e-4);
    assert_eq!(c.blocks, 1);
    assert_eq!(c.refill_wait, crate::weapon::secs_to_ticks(a.energy.refill_delay_s, hz));
    // Let go: it drops and rests.
    let ev = c.step_abilities(&a, false, false, true, hz);
    assert!(ev.guard_dropped && c.guard.is_none());
    let rest = crate::weapon::secs_to_ticks(a.guard.cooldown_s, hz);
    assert_eq!(c.guard_rest, rest);
    for _ in 0..rest {
        assert!(!c.step_abilities(&a, false, true, true, hz).guard_raised, "resting");
    }
    assert!(c.step_abilities(&a, false, true, true, hz).guard_raised, "up again after {} s", a.guard.cooldown_s);
    // The pool runs out: it drops and stays down while held.
    c.spent = a.energy.max - 0.01;
    c.step_abilities(&a, false, true, true, hz);
    let ev = c.step_abilities(&a, false, true, true, hz);
    assert!(ev.guard_dropped && c.guard.is_none());
    for _ in 0..(3 * hz) {
        assert!(!c.step_abilities(&a, false, true, true, hz).guard_raised, "out of energy: held on, it stays down");
    }
    // No swipe starts while the guard is up, and the guard does not rise mid-swipe.
    let mut busy = ClawState { swipe: Some(3), ..Default::default() };
    assert!(!busy.step_abilities(&a, false, true, true, hz).guard_raised);
}

/// The guard's front arc on the host's rewound pose: a bullet from straight ahead or 40 degrees off that meets the
/// raised claw is blocked where it meets it; from 70 degrees off, from the side or from behind it is not (it hits the
/// claw as an arm, or the body); with the guard down (the frame's own boxes) nothing is blocked.
#[test]
fn the_guard_blocks_the_front_arc_only() {
    use crate::hitbox::{guard_blocks, raycast};
    let d = data();
    let a = abilities(&d);
    let up = ClawState { guard: Some(10), ..Default::default() };
    let body_up = d.body_now("scrap_claw", &up);
    let body_down = d.body_now("scrap_claw", &ClawState::default());
    assert_eq!(body_down, d.body_of("scrap_claw"));
    assert_ne!(body_up, body_down, "the guard's own hitbox profile");
    assert_eq!(d.body_now("standard", &up), 0, "no claw, no guard profile");
    let pose = stand(0.0, 0.0).with_body(body_up);
    // The guard box's middle (facing -z): aim at it from 10 m away at each angle off the facing.
    let guard = zone_boxes(&d, &pose).find(|b| b.guard).expect("a guard box");
    let shot = |deg: f32| {
        let off = deg.to_radians();
        let from = Vec3::new(-off.sin() * 10.0, guard.center.y, -off.cos() * 10.0);
        let dir = (guard.center - from).normalize();
        (from, dir, guard_blocks(&d, &pose, from, dir, a.guard.front_arc_deg))
    };
    for deg in [0.0, 25.0, -40.0] {
        let (from, dir, blocked) = shot(deg);
        let at = blocked.unwrap_or_else(|| panic!("{deg} degrees off: blocked"));
        assert!(guard.contains(at, 0.01), "where it meets the claw");
        assert!((at - from).dot(dir) > 0.0);
    }
    for deg in [70.0, -90.0, 180.0, 135.0] {
        let (from, dir, blocked) = shot(deg);
        assert!(blocked.is_none(), "{deg} degrees off: not blocked");
        // ... though it may meet the raised claw as an arm.
        let _ = raycast(&d, &pose, from, dir, 50.0);
    }
    // From the side the raised claw is an arm.
    let side = Vec3::new(-10.0, guard.center.y, guard.center.z);
    assert_eq!(raycast(&d, &pose, side, Vec3::X, 50.0).map(|h| h.0), Some(Zone::Arms));
    // Guard down: no guard box, nothing blocked.
    let down = stand(0.0, 0.0).with_body(body_down);
    assert!(zone_boxes(&d, &down).all(|b| !b.guard));
    let from = Vec3::new(0.0, guard.center.y, -10.0);
    assert!(guard_blocks(&d, &down, from, (guard.center - from).normalize(), 50.0).is_none());
    // Under the guard (the legs, from the front): not blocked.
    let legs = Vec3::new(0.11, 0.4, -10.0);
    assert!(guard_blocks(&d, &pose, legs, Vec3::Z, 50.0).is_none());
}

/// Through the player's tick on SCRAP CLAW: the aim button raises the guard (and slows), the ability key bursts
/// (faster); its ground speed is 10 % over its frame's and no gun weighs on it (melee only); the guard stops the swipe.
#[test]
fn melee_only_speed_burst_and_guard_through_the_tick() {
    use crate::data::Mode;
    use crate::input::{Buttons, InputFrame};
    use crate::items::ItemState;
    use crate::movement::MoveState;
    use crate::player::{Loadout, Wounds, move_modifiers, step};
    use crate::weapon::WeaponState;
    let d = data();
    let a = abilities(&d);
    let mut level = Level::default();
    level.world.push(Brush::cuboid(Vec3::splat(-50.0).with_y(-1.0), Vec3::splat(50.0).with_y(0.0), BrushKind::Solid));
    let l = Loadout::default_for(&d, Mode::Tdm).with_frame("scrap_claw");
    let std_l = Loadout::default_for(&d, Mode::Tdm);
    let (mut ms, mut ws, mut items, mut wounds) = (
        MoveState::spawn(Vec3::ZERO, 1.6),
        WeaponState::new(&d, &l.weapon),
        ItemState::for_loadout(&l),
        Wounds::default(),
    );
    // The move-speed numbers: SCRAP CLAW 1.1, no gun on it; STANDARD carries its gun's weight.
    let base = move_modifiers(&d, &l, &ws, &items, &wounds).speed_mult;
    assert!((base - 1.1).abs() < 1e-6, "{base}");
    let std_ws = WeaponState::new(&d, &std_l.weapon);
    let held = std_l.held(&std_ws);
    let std_speed = move_modifiers(&d, &std_l, &std_ws, &ItemState::for_loadout(&std_l), &wounds).speed_mult;
    let gun = held.spec(&d).move_mult_held * held.mods.move_mult;
    assert!((std_speed - gun).abs() < 1e-6 && base > std_speed, "faster than STANDARD with its gun");
    for _ in 0..30 {
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame::default());
    }
    // The burst.
    let burst = InputFrame { ability: true, movement: glam::Vec2::new(0.0, 1.0), ..Default::default() };
    let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &burst);
    assert!(ev.abilities.burst_started);
    let fast = move_modifiers(&d, &l, &ws, &items, &wounds).speed_mult;
    assert!((fast - 1.1 * a.burst.speed_mult).abs() < 1e-5, "{fast}");
    for _ in 0..30 {
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &burst);
    }
    let v_burst = ms.horizontal_speed();
    // The guard (the aim button): the burst stops, it slows, no swipe while it is up.
    let guard =
        InputFrame { buttons: Buttons(Buttons::ADS), movement: glam::Vec2::new(0.0, 1.0), ..Default::default() };
    let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &guard);
    assert!(ev.abilities.guard_raised && items.claw.burst.is_none());
    let slow = move_modifiers(&d, &l, &ws, &items, &wounds).speed_mult;
    assert!((slow - 1.1 * a.guard.move_mult).abs() < 1e-5);
    for _ in 0..40 {
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &guard);
    }
    assert!(ms.horizontal_speed() < v_burst * 0.6, "guarding is slower than bursting");
    let swipe = InputFrame { melee: true, buttons: Buttons(Buttons::ADS | Buttons::FIRE), ..Default::default() };
    let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &swipe);
    assert!(!ev.claw.started && items.claw.guard.is_some(), "no swipe behind the guard");
    assert!(ws.ads == 0.0, "the stowed gun never aims");
    // On another frame the aim button aims the gun and raises nothing.
    let (mut ms2, mut ws2, mut it2) =
        (MoveState::spawn(Vec3::ZERO, 1.6), WeaponState::new(&d, &std_l.weapon), ItemState::for_loadout(&std_l));
    let aim = InputFrame { buttons: Buttons(Buttons::ADS), ..Default::default() };
    for _ in 0..120 {
        step(&d, &level, &std_l, &mut ms2, &mut ws2, &mut it2, &mut wounds, &aim);
    }
    assert!(it2.claw.guard.is_none() && ws2.ads > 0.0, "ads {}", ws2.ads);
}
