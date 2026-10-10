use super::*;
use crate::combat::Health;
use crate::data::{AmmoChoice, Mode};
use crate::input::{Buttons, InputFrame};
use crate::items::ItemState;
use crate::movement::collision::{Brush, BrushKind};
use crate::movement::{MoveMode, knock};
use crate::player::{self, Loadout, Wounds};
use crate::throwable::{
    Flight, Launch, Projectile, ThrowId, ThrowKind, ThrowStyle, ThrowWorld, WorldEvent, predict_blast,
};
use crate::weapon::{WeaponAction, WeaponLoadout, WeaponState};

const DT: f32 = 1.0 / 60.0;

/// A floor at y = 0 and a wall facing -x at x = 20 (from -20 to 20 along z, 6 m tall).
fn yard() -> Level {
    let mut level = Level { kill_y: -20.0, ..Default::default() };
    level.world.push(Brush::cuboid(Vec3::new(-100.0, -1.0, -100.0), Vec3::new(100.0, 0.0, 100.0), BrushKind::Solid));
    level.world.push(Brush::cuboid(Vec3::new(20.0, 0.0, -20.0), Vec3::new(21.0, 6.0, 20.0), BrushKind::Solid));
    level
}

fn data() -> GameData {
    GameData::embedded()
}

/// A grenade fired flat along +x from `origin` at the data's speed (no lift: the tests aim it themselves).
fn fired(d: &GameData, origin: Vec3, dir: Vec3, seq: u16) -> Launch {
    Launch {
        kind: ThrowKind::Grenade,
        seq,
        origin,
        vel: dir.normalize() * d.throwables.grenade.speed_mps,
        style: ThrowStyle::Launched,
        ..Default::default()
    }
}

fn fly(d: &GameData, level: &Level, l: &Launch, bodies: &[Body], ticks: u32) -> (Projectile, Vec<Flight>) {
    let mut p = Projectile::new(ThrowId { owner: 7, seq: l.seq }, l);
    let mut seen = Vec::new();
    for _ in 0..ticks {
        let f = p.step_among(&d.throwables, level, bodies, DT);
        seen.push(f);
        if matches!(f, Flight::Burst { .. } | Flight::Lost) {
            break;
        }
    }
    (p, seen)
}

fn body(id: u64, feet: Vec3) -> Body {
    Body { id, feet, height: 1.8, radius: 0.32 }
}

#[test]
fn the_grenade_data_parses_and_validates() {
    let g = data().throwables.grenade;
    g.validate().unwrap();
    assert!(g.speed_mps > 30.0 && g.arm_m > 1.0, "a fast round that arms after a few metres");
    assert!(g.ugl.rounds >= 1 && g.ugl.rounds <= 6, "a few rounds per life");
    assert!(g.blast.self_mult < 0.5, "a grenade jump costs a little");
    let mut bad = g;
    bad.blast.full_m = bad.blast.radius_m;
    assert!(bad.validate().is_err());
    bad = g;
    bad.blast.edge_damage = bad.blast.damage + 1.0;
    assert!(bad.validate().is_err());
    bad = g;
    bad.speed_mps = f32::NAN;
    assert!(bad.validate().is_err());
    bad = g;
    bad.blast.self_mult = 1.5;
    assert!(bad.validate().is_err());
}

/// In the open a launched round follows its own gravity's arc (not a thrown grenade's), and the same launch flies the
/// same path to the same blast every time.
#[test]
fn the_arc_is_its_own_and_deterministic() {
    let d = data();
    let level = yard();
    let g = &d.throwables.grenade;
    let l = Launch { vel: Vec3::new(30.0, 8.0, -4.0), ..fired(&d, Vec3::new(0.0, 1.5, 0.0), Vec3::X, 1) };
    let mut p = Projectile::new(ThrowId { owner: 7, seq: 1 }, &l);
    for k in 1..=20u32 {
        p.step(&d.throwables, &level, DT);
        let fall = g.gravity * DT * DT * (k * (k + 1)) as f32 / 2.0;
        let want = l.origin + l.vel * (k as f32 * DT) - Vec3::Y * fall;
        assert!((p.pos - want).length() < 1e-3, "tick {k}: {} vs {want}", p.pos);
        assert!((p.travelled - l.origin.distance(p.pos)).abs() < 0.05, "it counts its flight");
    }
    assert_ne!(g.gravity, d.throwables.projectile.gravity, "its own arc");
    let a = fly(&d, &level, &l, &[], 600);
    let b = fly(&d, &level, &l, &[], 600);
    assert_eq!(a, b, "deterministic");
    assert!(matches!(a.1.last(), Some(Flight::Burst { .. })));
}

/// Armed (past `arm_m`), the first impact sets it off right there; before that, an impact makes it a dud that bounces
/// on and never goes off (it is gone after `max_flight_s`).
#[test]
fn it_arms_in_flight_and_a_close_impact_is_a_dud() {
    let d = data();
    let level = yard();
    let g = &d.throwables.grenade;
    // 15 m from the wall at x = 20: armed when it gets there.
    let far = fired(&d, Vec3::new(5.0, 1.5, 0.0), Vec3::X, 1);
    let (p, seen) = fly(&d, &level, &far, &[], 600);
    let Some(Flight::Burst { at }) = seen.last() else { panic!("{:?}", seen.last()) };
    assert!(!p.dud && p.travelled >= g.arm_m);
    // On the wall, as low as the arc has dropped by then (15 m at its speed).
    let t = (20.0 - g.radius_m - 5.0) / g.speed_mps;
    let y = 1.5 - 0.5 * g.gravity * t * t;
    assert!((at.x - (20.0 - g.radius_m)).abs() < 0.1 && (at.y - y).abs() < 0.05, "on the wall: {at} (y {y})");
    // Under arm_m from the wall: it thuds off as a dud and never blasts.
    let close = fired(&d, Vec3::new(20.0 - g.arm_m * 0.5, 1.5, 0.0), Vec3::X, 2);
    let (p, seen) = fly(&d, &level, &close, &[], 2000);
    assert!(p.dud, "a dud");
    assert!(seen.iter().any(|f| matches!(f, Flight::Bounced { .. })), "it bounced off the wall");
    assert!(!seen.iter().any(|f| matches!(f, Flight::Burst { .. })), "never goes off");
    assert_eq!(seen.last(), Some(&Flight::Lost), "gone at the end of its flight");
    assert!(p.pos.x < 20.0, "came back off the wall: {}", p.pos);
    // Straight down at the floor from 1 m: a dud too; from 8 m up it arms first.
    let down = |h: f32, seq| fired(&d, Vec3::new(0.0, h, 0.0), Vec3::NEG_Y, seq);
    assert!(fly(&d, &level, &down(1.0, 3), &[], 600).0.dud);
    let (p, seen) = fly(&d, &level, &down(8.0, 4), &[], 600);
    assert!(!p.dud && matches!(seen.last(), Some(Flight::Burst { at }) if at.y > 0.0 && at.y < 0.2));
    // The same close shot again: the same dud.
    assert_eq!(fly(&d, &level, &close, &[], 2000), fly(&d, &level, &close, &[], 2000));
}

/// A player's body stops a round: armed, it goes off on them (the world says whose body); unarmed it drops off them
/// as a dud. Its own shooter's body never stops it.
#[test]
fn it_meets_bodies_but_never_its_shooter() {
    let d = data();
    let level = yard();
    let g = &d.throwables.grenade;
    let l = fired(&d, Vec3::new(0.0, 1.2, 0.0), Vec3::X, 1);
    let enemy = body(9, Vec3::new(12.0, 0.0, 0.0));
    let mut world = ThrowWorld::default();
    world.throw(7, &l);
    let mut events = Vec::new();
    for _ in 0..120 {
        events.extend(world.step_among(&d.throwables, &level, DT, &[body(7, Vec3::ZERO), enemy]));
        if !events.is_empty() {
            break;
        }
    }
    let Some(WorldEvent::Blast { at, struck, .. }) = events.first().copied() else { panic!("{events:?}") };
    assert_eq!(struck, Some(9), "on the enemy, not the shooter it started inside");
    assert!(enemy.distance(at) <= g.radius_m + 1e-3 && at.x < 12.0, "at their body: {at}");
    // Too close to arm: it drops off them, a dud, and the world says so.
    let near = body(9, Vec3::new(1.2, 0.0, 0.0));
    assert!(near.distance(l.origin) < g.arm_m);
    let mut world = ThrowWorld::default();
    world.throw(7, &l);
    let mut events = Vec::new();
    for _ in 0..600 {
        events.extend(world.step_among(&d.throwables, &level, DT, &[near]));
    }
    assert!(events.iter().any(|e| matches!(e, WorldEvent::Struck { body: 9, .. })), "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, WorldEvent::Blast { .. })), "a dud never blasts");
    assert!(world.projectiles.is_empty(), "gone in the end");
}

/// The level-only prediction the shooter's step makes is the host's flight: the same world step and the same blast.
#[test]
fn the_predicted_blast_is_the_hosts() {
    let d = data();
    let level = yard();
    for (origin, dir) in [
        (Vec3::new(0.0, 1.5, 0.0), Vec3::X),
        (Vec3::new(0.0, 1.5, 0.0), Vec3::new(1.0, 0.4, 0.3)),
        (Vec3::new(3.0, 6.0, 1.0), Vec3::new(0.2, -1.0, 0.0)),
    ] {
        let l = fired(&d, origin, dir, 5);
        let (ticks, at) = predict_blast(&d.throwables, &level, &l, DT).expect("it goes off");
        let mut world = ThrowWorld::default();
        world.throw(7, &l);
        let mut blast = None;
        for k in 1..=ticks as u32 + 5 {
            for e in world.step(&d.throwables, &level, DT) {
                if let WorldEvent::Blast { at, .. } = e {
                    blast = Some((k, at));
                }
            }
            if blast.is_some() {
                break;
            }
        }
        assert_eq!(blast, Some((ticks as u32, at)), "{origin} {dir}");
    }
    // A dud has no blast to wait for.
    let dud = fired(&d, Vec3::new(20.0 - d.throwables.grenade.arm_m * 0.6, 1.5, 0.0), Vec3::X, 6);
    assert_eq!(predict_blast(&d.throwables, &level, &dud, DT), None);
}

/// Full damage within `full_m`, falling linearly to `edge_damage` at `radius_m`, nothing past it; the knock the same
/// way.
#[test]
fn splash_falls_off_from_the_centre_to_the_edge() {
    let b = data().throwables.grenade.blast;
    assert_eq!(b.damage_at(0.0), b.damage);
    assert_eq!(b.damage_at(b.full_m), b.damage);
    assert!((b.damage_at(b.radius_m) - b.edge_damage).abs() < 1e-3);
    let mid = (b.full_m + b.radius_m) * 0.5;
    assert!((b.damage_at(mid) - (b.damage + b.edge_damage) * 0.5).abs() < 1e-3);
    assert_eq!(b.damage_at(b.radius_m + 0.01), 0.0);
    assert!((b.knock_at(mid) - (b.knock_mps + b.knock_edge_mps) * 0.5).abs() < 1e-3);
    assert_eq!(b.knock_at(b.radius_m + 0.01), 0.0);
    let mut last = f32::MAX;
    for i in 0..=50 {
        let dmg = b.damage_at(i as f32 * 0.1);
        assert!(dmg <= last, "never stronger farther out");
        last = dmg;
    }
}

/// The blast reaches a body it can see, measured to the body's surface, and pushes it away from the centre and up;
/// a wall between them blocks it, unless part of the body (the head over a low wall) is still in sight.
#[test]
fn walls_block_the_blast() {
    let d = data();
    let b = &d.throwables.grenade.blast;
    let mut level = yard();
    // A tall wall across x = 2 (z within -3..3), and a low one (1 m) across z = -2.
    level.world.push(Brush::cuboid(Vec3::new(2.0, 0.0, -3.0), Vec3::new(2.3, 4.0, 3.0), BrushKind::Solid));
    level.world.push(Brush::cuboid(Vec3::new(-3.0, 0.0, -2.3), Vec3::new(1.9, 1.0, -2.0), BrushKind::Solid));
    let at = Vec3::new(0.0, 0.3, 0.0);
    let open = body(1, Vec3::new(-2.5, 0.0, 0.0));
    let r = reach(b, &level.world, at, &open).expect("in the open");
    assert!((r.dist_m - (2.5 - open.radius)).abs() < 1e-3, "to the surface: {}", r.dist_m);
    assert!((r.damage - b.damage_at(r.dist_m)).abs() < 1e-3);
    assert!(r.knock.x < 0.0 && r.knock.y > 0.0, "away and up: {}", r.knock);
    let behind = body(2, Vec3::new(3.0, 0.0, 0.0));
    assert!(behind.distance(at) < b.radius_m, "close enough");
    assert_eq!(reach(b, &level.world, at, &behind), None, "the tall wall blocks it");
    let ducked = Body { height: 0.9, ..body(3, Vec3::new(0.0, 0.0, -3.0)) };
    assert!(ducked.distance(at) < b.radius_m, "close enough");
    assert_eq!(reach(b, &level.world, at, &ducked), None, "all behind the low wall");
    let standing = body(4, Vec3::new(0.0, 0.0, -3.0));
    assert!(reach(b, &level.world, at, &standing).is_some(), "the head shows over the low wall");
    let far = body(5, Vec3::new(-(b.radius_m + 1.0), 0.0, 0.0));
    assert_eq!(reach(b, &level.world, at, &far), None, "out of reach");
}

/// The damage goes through the zone's halo arc first, the rest to health; the full blast kills a bare torso. The
/// shooter's own share is `self_mult` of it.
#[test]
fn the_blast_goes_through_the_halo_and_the_shooter_takes_a_share() {
    let d = data();
    let b = &d.throwables.grenade.blast;
    let spill = &d.weapons.spill_to_torso;
    let bare = HaloSpec::NONE;
    let mut health = Health::new(d.armor.zone_hp);
    let mut halo = HaloState::full(&bare);
    let hit = blast_hit(b.zone, b.damage, spill, &bare, &mut halo, &mut health);
    assert!(hit.died && hit.absorbed == 0.0, "a direct hit kills a bare torso: {hit:?}");
    let mender = Loadout::default_for(&d, Mode::Tdm).halo;
    let mut health = Health::new(d.armor.zone_hp);
    let mut halo = HaloState::full(&mender);
    let arc = halo.shield[b.zone];
    assert!(arc > 0.0);
    let hit = blast_hit(b.zone, b.damage, spill, &mender, &mut halo, &mut health);
    assert!((hit.absorbed - arc).abs() < 1e-3 && hit.shield_broke, "the arc first: {hit:?}");
    assert!((hit.to_hp - (b.damage - arc)).abs() < 1e-3 && !hit.died);
    assert!(halo.regen_wait_s > 0.0, "it delays the regen");
    // The shooter's own grenade at their feet costs them self_mult of it.
    let mut health = Health::new(d.armor.zone_hp);
    let mut halo = HaloState::full(&bare);
    let own = blast_hit(b.zone, b.damage * b.self_mult, spill, &bare, &mut halo, &mut health);
    assert!((own.to_hp - b.damage * b.self_mult).abs() < 1e-3 && !own.died);
    assert!(health.hp[b.zone] > d.armor.zone_hp[b.zone] * 0.5, "a grenade jump costs a little");
}

/// A knock on the ground lifts the player into the air when it pushes up, else only shoves; in the air it adds; a
/// zipline ride is not pushed.
#[test]
fn knock_lifts_and_shoves() {
    let mut st = MoveState::spawn(Vec3::ZERO, 0.0);
    knock(&mut st, Vec3::new(3.0, 0.2, 0.0));
    assert_eq!((st.mode, st.vel), (MoveMode::Ground, Vec3::new(3.0, 0.0, 0.0)), "a shove along the ground");
    knock(&mut st, Vec3::new(0.0, 8.0, 1.0));
    assert_eq!(st.mode, MoveMode::Air);
    assert_eq!(st.vel, Vec3::new(3.0, 8.0, 1.0));
    knock(&mut st, Vec3::new(0.0, -2.0, 0.0));
    assert_eq!(st.vel.y, 6.0, "in the air it adds");
    st.mode = MoveMode::Zipline;
    let before = st.vel;
    knock(&mut st, Vec3::splat(5.0));
    assert_eq!(st.vel, before);
}

/// A Mako with the UGL-40 and a fresh, idle gun on flat ground.
fn ugl_player(d: &GameData) -> (Loadout, MoveState, WeaponState, ItemState) {
    let weapon =
        WeaponLoadout::resolve(d, "ar7_mako", &[AmmoChoice::STANDARD], &["ugl_launcher".into()]).expect("the Mako");
    let l = Loadout { weapon, ..Loadout::default_for(d, Mode::Tdm) };
    let mut ws = WeaponState::new(d, &l.weapon);
    ws.action = WeaponAction::Ready;
    let items = ItemState::for_loadout(&l);
    (l, MoveState::spawn(Vec3::ZERO, 0.0), ws, items)
}

fn frame(bits: u16, pitch: f32) -> InputFrame {
    InputFrame { buttons: Buttons(bits), pitch, yaw: -std::f32::consts::FRAC_PI_2, ..Default::default() }
}

/// The UGL carries `ugl.rounds` grenades a life: each press fires one once it is loaded (`cycle_s` after the last), a
/// press while it loads waits for it; then none are left. A gun without one never fires a grenade.
#[test]
fn the_ugl_fires_its_rounds_per_life() {
    let d = data();
    let level = yard();
    let u = d.throwables.grenade.ugl;
    let (l, mut ms, mut ws, mut items) = ugl_player(&d);
    assert_eq!(l.weapon.ugl_rounds, u.rounds);
    assert_eq!(items.gl.ugl, u.rounds);
    let mut wounds = Wounds::default();
    let mut fired = Vec::new();
    // Tap the key every 10 ticks for 20 s.
    let hz = d.net.tick_hz;
    for t in 0..20 * hz {
        let bits = if t % 10 < 2 { Buttons::UGL } else { 0 };
        let ev = player::step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &frame(bits, 0.0));
        if let Some(launch) = ev.grenade.fired {
            assert!(ev.grenade.ugl);
            assert_eq!((launch.kind, launch.style), (ThrowKind::Grenade, ThrowStyle::Launched));
            fired.push((t, launch.seq));
        }
    }
    assert_eq!(fired.len(), u.rounds as usize, "{fired:?}");
    assert_eq!(items.gl.ugl, 0);
    let cycle = crate::weapon::secs_to_ticks(u.cycle_s, hz) as u32;
    for w in fired.windows(2) {
        assert!(w[1].0 - w[0].0 >= cycle, "it loads between shots: {fired:?}");
        assert_ne!(w[0].1, w[1].1, "each its own number");
    }
    // A Mako without the UGL: nothing.
    let plain = Loadout::default_for(&d, Mode::Tdm);
    assert_eq!(plain.weapon.ugl_rounds, 0);
    let mut items = ItemState::for_loadout(&plain);
    let mut ws = WeaponState::new(&d, &plain.weapon);
    ws.action = WeaponAction::Ready;
    for t in 0..120 {
        let bits = if t % 10 < 2 { Buttons::UGL } else { 0 };
        let ev = player::step(&d, &level, &plain, &mut ms, &mut ws, &mut items, &mut wounds, &frame(bits, 0.0));
        assert_eq!(ev.grenade.fired, None);
    }
}

/// Runs a Mako with the UGL on flat ground for 3 s: `fire` presses the UGL on that tick, `jump` jumps on tick 0, all
/// looking straight down. Returns the tick its own step knocked it, the tick the host's world set the grenade off,
/// the highest its feet got and where it ended.
fn feet_shot(d: &GameData, jump: bool, fire: u32) -> (Option<u32>, Option<u32>, f32, Vec3) {
    let level = yard();
    let (l, mut ms, mut ws, mut items) = ugl_player(d);
    let mut wounds = Wounds::default();
    let mut world = ThrowWorld::default();
    let mut peak: f32 = 0.0;
    let (mut knocked, mut blasted) = (None, None);
    for t in 0..3 * d.net.tick_hz {
        let mut bits = if t == fire { Buttons::UGL } else { 0 };
        if jump && t == 0 {
            bits |= Buttons::JUMP;
        }
        let ev = player::step(d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &frame(bits, -1.5));
        if let Some(launch) = ev.grenade.fired {
            world.throw(7, &launch);
        }
        if ev.grenade.self_knock.is_some() {
            knocked = Some(t);
        }
        // The host's world steps after the players, the same tick.
        for e in world.step_among(&d.throwables, &level, d.tick_dt(), &[Body::of(d, 7, &ms)]) {
            if let WorldEvent::Blast { .. } = e {
                blasted = Some(t);
            }
        }
        peak = peak.max(ms.pos.y);
    }
    (knocked, blasted, peak, ms.pos)
}

/// Jump, look down and fire: the grenade arms on the way down, goes off under you and lifts you well past a jump's
/// height (a grenade jump). The knock comes from the shooter's own step on the very tick the host's world sets the
/// grenade off, so prediction and host agree, and the same inputs give the same jump. Standing still, a shot at your
/// own feet is a dud (it cannot arm in a metre): nothing happens.
#[test]
fn jump_and_fire_down_is_a_grenade_jump() {
    let d = data();
    let near_apex = (0.2 * d.net.tick_hz as f32) as u32;
    let (knocked, blasted, peak, end) = feet_shot(&d, true, near_apex);
    assert!(knocked.is_some(), "knocked");
    assert_eq!(knocked, blasted, "on the host's blast tick");
    let jump = d.movement.air.jump_height;
    assert!(peak > jump * 2.5, "well past a plain jump: {peak} m");
    assert!(end.y.abs() < 0.01, "landed again");
    assert_eq!(feet_shot(&d, true, near_apex), (knocked, blasted, peak, end), "deterministic");
    let (knocked, blasted, peak, _) = feet_shot(&d, false, 5);
    assert_eq!((knocked, blasted), (None, None), "a dud at your feet");
    assert!(peak < 0.01);
}

/// A press on the run waits for the gun to come up from the sprint, then fires; a reload drops it.
#[test]
fn a_ugl_press_on_the_run_waits_for_the_gun() {
    let d = data();
    let level = yard();
    let (l, mut ms, mut ws, mut items) = ugl_player(&d);
    let mut wounds = Wounds::default();
    let run = |bits: u16| InputFrame { movement: glam::Vec2::Y, ..frame(bits | Buttons::SPRINT, 0.0) };
    for _ in 0..d.net.tick_hz {
        player::step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &run(0));
    }
    assert!(ws.lowered(), "the gun is down on the run");
    let mut fired_at = None;
    for t in 0..d.net.tick_hz {
        let bits = if t < 2 { Buttons::UGL } else { 0 };
        let ev = player::step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &run(bits));
        if ev.grenade.fired.is_some() {
            fired_at = Some(t);
            break;
        }
    }
    let raise =
        crate::weapon::secs_to_ticks(l.weapon.spec(&d).sprint_to_fire_s * l.weapon.mods.sprint_to_fire, d.net.tick_hz);
    let t = fired_at.expect("it fired once the gun was up");
    assert!(t >= 1 && t <= raise as u32 + 1, "after the raise ({raise} ticks): {t}");
    // A reload drops a waiting press.
    let mut g = Launcher::new(2);
    assert!(g.press(Buttons(Buttons::UGL)));
    assert!(!g.fire(&d.throwables.grenade.ugl, true, true, 60), "busy");
    assert!(!g.queued && g.ugl == 2);
}

/// The launcher's bookkeeping: rounds, loading, the blasts it waits for (counted down, the oldest first, a few at
/// most) and forgetting one the host settled.
#[test]
fn the_launcher_counts_rounds_and_waits_for_its_blasts() {
    let u = UglSpec { rounds: 2, cycle_s: 0.5, kick_deg: 1.0 };
    let mut g = Launcher::new(u.rounds);
    assert!(!g.fire(&u, true, false, 60), "nothing pressed");
    g.press(Buttons(Buttons::UGL));
    assert!(g.fire(&u, true, false, 60));
    assert_eq!((g.ugl, g.cooldown), (1, 30));
    // Held down: no second shot; a new press while it loads waits for it.
    g.press(Buttons(Buttons::UGL));
    g.press(Buttons(0));
    g.press(Buttons(Buttons::UGL));
    assert!(!g.fire(&u, true, false, 60), "still loading");
    for _ in 0..26 {
        g.press(Buttons(0));
        assert!(!g.fire(&u, true, false, 60));
    }
    g.press(Buttons(0));
    assert!(g.fire(&u, true, false, 60), "loaded: the waiting press fires");
    assert_eq!(g.ugl, 0);
    g.press(Buttons(0));
    assert!(!g.press(Buttons(Buttons::UGL)), "empty: a press waits for nothing");
    g.expect(1, 3, Vec3::X);
    g.expect(2, 1, Vec3::Y);
    assert_eq!(g.due(), vec![Vec3::Y]);
    assert!(g.due().is_empty());
    assert!(g.forget(1) && !g.forget(1));
    assert!(g.due().is_empty() && g.pending.is_empty());
    for s in 0..MAX_PENDING as u16 + 3 {
        g.expect(s, 100, Vec3::ZERO);
    }
    assert_eq!(g.pending.len(), MAX_PENDING);
    assert_eq!(g.pending[0].seq, 3, "the oldest go first");
}

/// The LAUNCHERS gun: every shot is a 40 mm grenade along the aim (the gun's shot still counts its cylinder, so a
/// mag check and the reload work as for any gun), six to a cylinder, then a long reload; each its own number.
#[test]
fn the_launcher_gun_fires_grenades_from_its_cylinder() {
    let d = data();
    let level = yard();
    let weapon = WeaponLoadout::resolve(&d, "gl6_bullfrog", &[AmmoChoice::STANDARD; 6], &[]).expect("the GL-6");
    let spec = weapon.spec(&d);
    assert_eq!(spec.ballistics, crate::data::Ballistics::Grenade);
    assert!(spec.hidden, "no loadout offers it");
    assert!((4..=6).contains(&weapon.mag_capacity), "a short cylinder: {}", weapon.mag_capacity);
    assert!(spec.reload_empty_s >= 3.0, "a long reload");
    assert_eq!(weapon.ugl_rounds, 0);
    let l = Loadout { weapon, ..Loadout::default_for(&d, Mode::Tdm) };
    let mut ws = WeaponState::new(&d, &l.weapon);
    ws.action = WeaponAction::Ready;
    let mut items = ItemState::for_loadout(&l);
    let mut ms = MoveState::spawn(Vec3::ZERO, 0.0);
    let mut wounds = Wounds::default();
    let mut fired = Vec::new();
    let hz = d.net.tick_hz;
    // Pull the trigger every 5 ticks for 4 s: the cylinder empties, then it only clicks.
    for t in 0..4 * hz {
        let bits = if t % 5 == 0 { Buttons::FIRE } else { 0 };
        let ev = player::step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &frame(bits, 0.1));
        if let Some(launch) = ev.grenade.fired {
            let shot = ev.weapon.shot.expect("the gun's own shot");
            assert!(!ev.grenade.ugl, "the gun's, not a UGL's");
            assert_eq!((launch.kind, launch.style), (ThrowKind::Grenade, ThrowStyle::Launched));
            let (yaw, pitch) = shot.aim(-std::f32::consts::FRAC_PI_2, 0.1);
            let (origin, vel) = launch_of(&d, &ms, yaw, pitch);
            let off = launch.origin.distance(origin) + launch.vel.distance(vel);
            assert!(off < 1e-4, "along the aim, from the muzzle: {launch:?} vs {origin} {vel}");
            fired.push(launch.seq);
        } else {
            assert!(ev.weapon.shot.is_none(), "every shot is a grenade");
        }
    }
    assert_eq!(fired.len(), l.weapon.mag_capacity as usize);
    fired.dedup();
    assert_eq!(fired.len(), l.weapon.mag_capacity as usize, "each its own number");
    assert_eq!(ws.mag(), 0);
}

fn launch_of(d: &GameData, ms: &MoveState, yaw: f32, pitch: f32) -> (Vec3, Vec3) {
    launch(&d.throwables.grenade, &yard().world, ms.eye_pos(), ms.vel, yaw, pitch)
}

/// The kill streak's hand grenade: on its own key (6), thrown like a smoke (here the soft underhand toss at your
/// feet). It bounces and rolls through bodies, and goes off `fuse_s` after the throw where it lies, with the
/// launchers' blast; its thrower's own knock comes on the host's blast tick (predicted), the same every time.
#[test]
fn the_hand_grenade_goes_off_on_its_fuse() {
    let d = data();
    let level = yard();
    let toss = || {
        let mut l = Loadout::default_for(&d, Mode::Tdm);
        l.throws = crate::throwable::ThrowKit::default();
        let mut ws = WeaponState::new(&d, &l.weapon);
        ws.action = WeaponAction::Ready;
        let mut items = ItemState::for_loadout(&l);
        items.throw.left.grenade = 1;
        let mut ms = MoveState::spawn(Vec3::ZERO, 0.0);
        let mut wounds = Wounds::default();
        let mut world = ThrowWorld::default();
        let (mut thrown, mut knocked, mut blast) = (None, None, None);
        for t in 0..4 * d.net.tick_hz {
            let bits = match t {
                0 => Buttons::THROW_GRENADE,
                2 => Buttons::ADS,
                _ => 0,
            };
            let ev = player::step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &frame(bits, -0.3));
            if let Some(launch) = ev.throw.launched {
                assert_eq!((launch.kind, launch.style), (ThrowKind::Grenade, ThrowStyle::Underhand));
                world.throw(7, &launch);
                thrown = Some(t);
            }
            if ev.grenade.self_knock.is_some() {
                knocked = Some(t);
            }
            // Its thrower's own body never stops it, nor anyone's.
            let bodies = [Body::of(&d, 7, &ms), body(9, Vec3::new(1.0, 0.0, 0.0))];
            for e in world.step_among(&d.throwables, &level, d.tick_dt(), &bodies) {
                if let WorldEvent::Blast { at, struck, .. } = e {
                    assert_eq!(struck, None, "it went off on its fuse");
                    blast = Some((t, at));
                }
            }
        }
        assert_eq!(items.throw.left.grenade, 0, "thrown");
        (thrown, knocked, blast, ms.pos)
    };
    let (thrown, knocked, blast, end) = toss();
    let thrown = thrown.expect("thrown");
    let (t, at) = blast.expect("it went off");
    let fuse = crate::weapon::secs_to_ticks(d.throwables.grenade.fuse_s, d.net.tick_hz) as u32;
    assert!((t - thrown).abs_diff(fuse) <= 1, "on its fuse: {} ticks", t - thrown);
    assert!(at.y < 0.2 && glam::Vec2::new(at.x, at.z).length() < 4.0, "at the thrower's feet: {at}");
    assert_eq!(knocked, Some(t), "the thrower's own knock on the blast tick");
    assert_eq!(toss(), (Some(thrown), knocked, blast, end), "deterministic");
}
