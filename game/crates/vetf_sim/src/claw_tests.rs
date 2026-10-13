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

/// Through the player's tick (the host's, and the owner's prediction): on SCRAP CLAW the Melee key swipes once and it
/// lands once, with the gun up and firing meanwhile (the claw is its own arm); with an item in hand the claw waits. On
/// every other frame the key does nothing.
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
        assert!(shots > 0, "{frame}: the gun fires on");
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
