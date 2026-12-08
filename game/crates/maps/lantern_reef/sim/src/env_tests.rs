//! The map's environment on the controller ([`vetf_sim::map_env::MoveEffect`] through `MoveModifiers::env`): slow,
//! floaty jumps, the terminal sink speed, no slide, no sprint, no fall damage under water, a current's push; and the
//! carrier fix (a deck that rises and slides at once, HULLFALL request 7). Also the whole path through `player::step` on
//! a level with LANTERN REEF's hooks: the seal and its short, and a shot through its sea. (Moved here from `vetf_sim`'s
//! `movement/env_tests.rs` and `map_env_tests.rs`: they run on LANTERN REEF's numbers.)

use glam::{Vec2, Vec3};
use vetf_sim::data::GameData;
use vetf_sim::input::{Buttons, InputFrame};
use vetf_sim::level::Level;
use vetf_sim::map_env::MoveEffect;
use vetf_sim::movement::collision::{Brush, BrushKind};
use vetf_sim::movement::{MoveMode, MoveModifiers, MoveState, Stance, step};
use vetf_sim::raid_clock::RaidTime;

const DT: f32 = 1.0 / 60.0;

fn flat_level() -> Level {
    let mut level = Level { name: "test".into(), kill_y: -500.0, ..Default::default() };
    level.world.push(Brush::cuboid(Vec3::new(-200.0, -1.0, -200.0), Vec3::new(200.0, 0.0, 200.0), BrushKind::Solid));
    level
}

fn input(mv: Vec2, bits: u16) -> InputFrame {
    InputFrame { movement: mv, yaw: 0.0, pitch: 0.0, buttons: Buttons(bits), ..Default::default() }
}

fn spawn(d: &GameData, pos: Vec3) -> MoveState {
    MoveState::spawn(pos, d.movement.jetpack.fuel_s)
}

/// LANTERN REEF's deep water as the map gives it (its RON).
fn deep() -> MoveEffect {
    use crate::water::{Depth, Effect};
    let e = Effect::for_depth(Depth::Under);
    MoveEffect {
        speed_mult: e.speed_mult,
        gravity_mult: e.gravity_mult,
        terminal_mps: e.terminal_mps,
        no_jetpack: e.no_jetpack,
        no_slide: e.no_slide,
        fall_damage: e.fall_damage,
        ..MoveEffect::NONE
    }
}

fn with(d: &GameData, e: MoveEffect) -> MoveModifiers {
    MoveModifiers::unarmored(d).with_env(&e)
}

/// The top of a standing jump.
fn jump_top(d: &GameData, level: &Level, m: &MoveModifiers) -> f32 {
    let mut st = spawn(d, Vec3::ZERO);
    step(d, level, &mut st, &input(Vec2::ZERO, Buttons::JUMP), m, DT);
    let mut top: f32 = 0.0;
    for _ in 0..600 {
        step(d, level, &mut st, &input(Vec2::ZERO, 0), m, DT);
        top = top.max(st.pos.y);
    }
    top
}

#[test]
fn water_slows_and_floats_the_jump() {
    let d = GameData::embedded();
    let level = flat_level();
    let (dry, wet) = (MoveModifiers::unarmored(&d), with(&d, deep()));
    let mut a = spawn(&d, Vec3::ZERO);
    let mut b = spawn(&d, Vec3::ZERO);
    for _ in 0..60 {
        step(&d, &level, &mut a, &input(Vec2::Y, 0), &dry, DT);
        step(&d, &level, &mut b, &input(Vec2::Y, 0), &wet, DT);
    }
    let k = deep().speed_mult;
    assert!(
        (b.horizontal_speed() - a.horizontal_speed() * k).abs() < 0.01,
        "{} vs {}",
        b.horizontal_speed(),
        a.horizontal_speed()
    );
    // the same push off the floor under a fraction of the gravity: 1 / gravity_mult as high
    let (h_dry, h_wet) = (jump_top(&d, &level, &dry), jump_top(&d, &level, &wet));
    let want = h_dry / deep().gravity_mult;
    assert!((h_wet - want).abs() < want * 0.05, "floaty: {h_wet} vs {want} ({h_dry} dry)");
}

#[test]
fn water_caps_the_sink_and_takes_the_fall_damage_away() {
    let d = GameData::embedded();
    let level = flat_level();
    let wet = with(&d, deep());
    let t = deep().terminal_mps.unwrap();
    // from 30 m up, already falling fast: the water slows it to its terminal speed at once
    let mut st = spawn(&d, Vec3::new(0.0, 30.0, 0.0));
    st.mode = MoveMode::Air;
    st.vel.y = -20.0;
    step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &wet, DT);
    assert!((st.vel.y + t).abs() < 1e-4, "{}", st.vel.y);
    let mut hurt = 0.0;
    for _ in 0..1200 {
        hurt += step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &wet, DT).fall_damage;
        assert!(st.vel.y >= -t - 1e-4);
    }
    assert_eq!(st.mode, MoveMode::Ground);
    assert_eq!(hurt, 0.0, "no fall damage under water");
    // dry, the same fall hurts
    let dry = MoveModifiers::unarmored(&d);
    let mut st = spawn(&d, Vec3::new(0.0, 30.0, 0.0));
    st.mode = MoveMode::Air;
    let mut hurt = 0.0;
    for _ in 0..600 {
        hurt += step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &dry, DT).fall_damage;
    }
    assert!(hurt > 0.0);
    // a fall that started in the water and ended out of it does not count the part in the water
    let mut st = spawn(&d, Vec3::new(0.0, 30.0, 0.0));
    st.mode = MoveMode::Air;
    for _ in 0..60 {
        step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &wet, DT);
    }
    let left = st.pos.y;
    let mut hurt = 0.0;
    for _ in 0..600 {
        hurt += step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &dry, DT).fall_damage;
    }
    let free = d.movement.fall_damage.free_drop_m;
    let want = ((left - free).max(0.0)) * d.movement.fall_damage.legs_hp_per_m;
    assert!((hurt - want).abs() < 2.0, "only the drop from where the water ended: {hurt} vs {want}");
}

#[test]
fn no_slide_no_sprint_no_jetpack() {
    let d = GameData::embedded();
    let level = flat_level();
    let e = MoveEffect { no_slide: true, no_sprint: true, no_jetpack: true, ..MoveEffect::NONE };
    let m = with(&d, e);
    let mut st = spawn(&d, Vec3::ZERO);
    for _ in 0..60 {
        step(&d, &level, &mut st, &input(Vec2::Y, Buttons::SPRINT), &m, DT);
    }
    assert!(!st.sprinting);
    assert!((st.horizontal_speed() - d.movement.speed.jog).abs() < 0.01, "a jog: {}", st.horizontal_speed());
    let ev = step(&d, &level, &mut st, &input(Vec2::Y, Buttons::CROUCH), &m, DT);
    assert!(!ev.slide_started && st.mode != MoveMode::Slide);
    // a slide under way ends when the water takes it
    let free = MoveModifiers::unarmored(&d);
    let mut st = spawn(&d, Vec3::ZERO);
    for _ in 0..60 {
        step(&d, &level, &mut st, &input(Vec2::Y, Buttons::SPRINT), &free, DT);
    }
    step(&d, &level, &mut st, &input(Vec2::Y, Buttons::SPRINT | Buttons::CROUCH), &free, DT);
    assert_eq!(st.mode, MoveMode::Slide);
    step(&d, &level, &mut st, &input(Vec2::Y, Buttons::CROUCH), &m, DT);
    assert_eq!(st.mode, MoveMode::Ground);
    // the jetpack does not light
    let mut st = spawn(&d, Vec3::ZERO);
    step(&d, &level, &mut st, &input(Vec2::ZERO, Buttons::JUMP), &m, DT);
    for _ in 0..10 {
        step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &m, DT);
    }
    let ev = step(&d, &level, &mut st, &input(Vec2::ZERO, Buttons::JUMP), &m, DT);
    assert!(!ev.jet_started && st.mode != MoveMode::Jetpack);
}

#[test]
fn a_current_pushes_on_the_ground_and_in_the_air() {
    let d = GameData::embedded();
    let level = flat_level();
    let current = Vec3::new(3.0, 0.0, 0.0);
    let m = with(&d, MoveEffect { push: current, ..MoveEffect::NONE });
    let mut st = spawn(&d, Vec3::ZERO);
    for _ in 0..60 {
        step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &m, DT);
    }
    assert!((st.pos.x - 3.0).abs() < 0.1 && st.pos.y.abs() < 0.01, "carried 3 m in a second: {}", st.pos);
    // walking across it: the walk plus the current's drift
    let (mut a, mut b) = (spawn(&d, Vec3::ZERO), spawn(&d, Vec3::ZERO));
    for _ in 0..120 {
        step(&d, &level, &mut a, &input(Vec2::Y, 0), &m, DT);
        step(&d, &level, &mut b, &input(Vec2::Y, 0), &MoveModifiers::unarmored(&d), DT);
    }
    assert!((a.pos - b.pos - Vec3::X * 6.0).length() < 0.05, "{} vs {}", a.pos, b.pos);
    // a wall stops it
    let mut walled = flat_level();
    walled.world.push(Brush::cuboid(Vec3::new(1.0, 0.0, -5.0), Vec3::new(2.0, 3.0, 5.0), BrushKind::Solid));
    let mut st = spawn(&d, Vec3::ZERO);
    for _ in 0..120 {
        step(&d, &walled, &mut st, &input(Vec2::ZERO, 0), &m, DT);
    }
    assert!(st.pos.x < 1.0 - d.movement.capsule.radius + 0.01, "{}", st.pos);
    // a steam jet lifts a player in the air
    let up = with(&d, MoveEffect { push: Vec3::Y * 4.0, ..MoveEffect::NONE });
    let mut st = spawn(&d, Vec3::new(0.0, 10.0, 0.0));
    st.mode = MoveMode::Air;
    let mut still = st;
    step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &up, DT);
    step(&d, &level, &mut still, &input(Vec2::ZERO, 0), &MoveModifiers::unarmored(&d), DT);
    assert!((st.pos.y - still.pos.y - 4.0 * DT).abs() < 1e-3);
}

/// HULLFALL request 7: a deck that rises and slides at once carries a player standing on it exactly (no lag), and
/// they stay standing (the unstick used to pop them out in the low stance).
#[test]
fn a_deck_that_rises_and_slides_carries_its_rider() {
    let d = GameData::embedded();
    let level = flat_level();
    let m = MoveModifiers::unarmored(&d);
    let deck = |t: u32| {
        let off = Vec3::new(1.5, 0.8, -0.6) * (t as f32 * DT);
        Brush::cuboid(Vec3::new(-4.0, 1.0, -4.0) + off, Vec3::new(4.0, 2.0, 4.0) + off, BrushKind::Solid)
    };
    let pose = |t: u32| {
        let moved = if t == 0 { Vec3::ZERO } else { deck(t).min - deck(t - 1).min };
        level.world.set_scripted(vec![deck(t)], vec![moved]);
    };
    pose(0);
    let mut st = spawn(&d, Vec3::new(0.5, 2.0, 0.5));
    step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &m, DT);
    let start = st.pos - deck(0).min;
    for t in 1..=180 {
        pose(t);
        step(&d, &level, &mut st, &input(Vec2::ZERO, 0), &m, DT);
        let rel = st.pos - deck(t).min;
        assert!((rel - start).length() < 0.05, "tick {t}: lags the deck by {}", rel - start);
        assert_eq!(st.stance, Stance::Stand, "tick {t}: stays standing");
        assert_eq!(st.mode, MoveMode::Ground, "tick {t}");
    }
}

/// The whole path: a player standing in LANTERN REEF's open sea (deep water everywhere outside its rooms), stepped by
/// `player::step` on a level with the map's hooks, keeps the seabed's slow, holds their seal 8 s, then shorts at 3 hp a
/// second to health; out of the water it refills in 4 s (the RON's numbers).
#[test]
fn lantern_reefs_sea_drains_the_seal_then_shorts() {
    use crate as lantern_reef;
    use vetf_sim::items::ItemState;
    use vetf_sim::player::{Loadout, Wounds};
    use vetf_sim::weapon::WeaponState;
    crate::register();
    let d = GameData::embedded();
    // a flat floor far out in the sea, on a level that is LANTERN REEF by name (its hooks)
    let mut level = Level { name: lantern_reef::MAP_ID.into(), kill_y: -500.0, ..Default::default() };
    let at = Vec3::new(5000.0, 0.0, -5000.0);
    level.world.push(Brush::cuboid(at - Vec3::new(50.0, 1.0, 50.0), at + Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
    let hz = d.net.tick_hz as f32;
    let seal = lantern_reef::env_hooks().seal.expect("the reef has a seal");
    let w = &lantern_reef::data::ReefData::get().water.deep;
    assert_eq!(
        (seal.seal_s, seal.recover_s, seal.hp_per_s),
        (w.deep_seal_s, w.deep_seal_recover_s, w.deep_shorts_hp_per_s)
    );
    assert_eq!((seal.seal_s, seal.recover_s, seal.hp_per_s), (8.0, 4.0, 3.0), "DIRECTION_LOG 60's numbers");
    let l = Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
    let mut ms = MoveState::spawn(at, d.movement.jetpack.fuel_s);
    let mut ws = WeaponState::new(&d, &l.weapon);
    let mut items = ItemState::new(&l.kit);
    let mut wounds = Wounds::default();
    let mut tick = 0u32;
    let mut go = |level: &Level, ms: &mut MoveState, secs: f32| {
        let mut hp = 0.0;
        for _ in 0..(secs * hz).round() as u32 {
            level.pose_raid(crate::raid_clock::RaidClock::default().at(tick, hz));
            tick += 1;
            let ev = vetf_sim::player::step(&d, level, &l, ms, &mut ws, &mut items, &mut wounds, &InputFrame::default());
            assert_eq!(ev.hazard.shield_first, 0.0);
            hp += ev.hazard.health_only;
        }
        hp
    };
    assert_eq!(go(&level, &mut ms, 7.9), 0.0, "the seal holds");
    assert_eq!(level.world.env_at(at).movement.speed_mult, deep().speed_mult, "the sea's slow");
    assert!(level.world.env_at(at).exposed);
    let hp = go(&level, &mut ms, 5.1);
    assert!((hp - 3.0 * 5.0).abs() < 0.2, "5 s past the seal: {hp}");
    assert_eq!(seal.fraction(ms.seal_spent_s), 0.0);
    // the seal refills in dry air: lift the player into a level without water (another map) for 4 s
    let dry = Level { name: "test".into(), ..level.clone() };
    go(&dry, &mut ms, 4.05);
    assert_eq!(ms.seal_spent_s, 0.0, "full again after 4 s");
}

/// LANTERN REEF's water through the shot code: a bullet fired through the open sea loses `bullet_loss_per_m` a metre
/// and stops after `bullet_stop_m` (its RON), the host's re-trace (`PenetrationFile::trace`) and the client's alike; on
/// a dry map the same shot keeps everything.
#[test]
fn a_shot_through_lantern_reefs_sea_loses_damage_and_stops() {
    use crate as lantern_reef;
    crate::register();
    let d = GameData::embedded();
    let w = &lantern_reef::data::ReefData::get().water;
    let level = Level { name: lantern_reef::MAP_ID.into(), kill_y: -500.0, ..Default::default() };
    level.pose_raid(RaidTime::new(0, 60.0));
    let round = d.penetration.round("ar7_mako", vetf_sim::data::AmmoChoice::STANDARD);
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
