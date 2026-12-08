//! The AI layer's tests (ENEMIES A16): senses, hearing, memory, the aim model, the decision table, the legs' probe,
//! and the fairness property (a bot never fires at an enemy it has not perceived, and through-wall fire never follows
//! the true position past `wallbang_s`).

use super::aim::{Aim, Phase};
use super::legs::{Footwork, Move, clear};
use super::senses::{Eyes, Perception, SenseCfg, cone_mult, hear, range_mult};
use super::*;
use crate::bot::{BotBrain, BotSees, BotTuning, BotWorld, Hit};
use crate::input::Buttons;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use crate::weapon::{WeaponAction, WeaponLoadout, WeaponState};
use glam::{Vec2, Vec3};

const DT: f32 = 1.0 / 60.0;

fn body(id: u64, feet: Vec3, gait: Gait) -> Body {
    Body {
        id,
        head: feet + Vec3::Y * 1.65,
        chest: feet + Vec3::Y * 1.25,
        hips: feet + Vec3::Y * 0.9,
        vel: Vec3::ZERO,
        gait,
        firing: false,
        dark: false,
    }
}

fn cfg<'a>(t: &'a BotTuning, k: BotSkill) -> SenseCfg<'a> {
    SenseCfg { sight: &t.sight, hearing: &t.hearing, memory: &t.memory, skill: &t.skill(k).senses, max_m: 75.0 }
}

const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);

fn north() -> Eyes {
    Eyes { at: EYE, dir: Vec3::NEG_Z }
}

/// Seconds until the meter for `b` fills (looking north from the origin), or none within `max_s`.
fn spot_time(t: &BotTuning, k: BotSkill, b: Body, world: &CollisionWorld, max_s: f32) -> Option<f32> {
    let mut p = Perception::new(1, 0.0);
    let c = cfg(t, k);
    let mut sight = |a: Vec3, b: Vec3| world.line_of_sight(a, b);
    let mut now = 0.0;
    while now < max_s {
        now += DT;
        p.tick(&c, north(), &[b], &[], &mut sight, now, DT);
        if p.memory.get(b.id).is_some_and(|c| c.known) {
            return Some(now);
        }
    }
    None
}

fn open() -> CollisionWorld {
    CollisionWorld::default()
}

/// Nothing behind it is ever seen; the cone has a fast focus and a slower edge.
#[test]
fn no_detection_outside_the_cone() {
    let t = BotTuning::embedded();
    let k = BotSkill::Regular;
    let behind = body(1, Vec3::new(0.0, 0.0, 10.0), Gait::Sprint);
    assert_eq!(spot_time(&t, k, behind, &open(), 10.0), None, "behind it");
    let side = body(1, Vec3::new(-10.0, 0.0, 0.5), Gait::Sprint);
    assert_eq!(spot_time(&t, k, side, &open(), 10.0), None, "beside it (90 degrees, outside a 110 degree cone)");
    let sk = &t.skill(k).senses;
    let at = |deg: f32| {
        let r = deg.to_radians();
        EYE + Vec3::new(-r.sin(), 0.0, -r.cos()) * 20.0
    };
    assert_eq!(cone_mult(&t.sight, sk, north(), at(0.0)), 1.0);
    assert_eq!(cone_mult(&t.sight, sk, north(), at(sk.focus_deg * 0.5 - 1.0)), 1.0, "in the focus");
    let edge = cone_mult(&t.sight, sk, north(), at(sk.fov_deg * 0.5 - 0.5));
    assert!(edge > 0.0 && edge < t.sight.edge_mult + 0.05, "at the edge: {edge}");
    assert_eq!(cone_mult(&t.sight, sk, north(), at(sk.fov_deg * 0.5 + 1.0)), 0.0);
}

/// Detection takes time: slower far away and at the cone's edge, faster for a sprinting body, slower for a still or
/// crouched one; at 20 m a walking body in the focus takes about the skill table's time.
#[test]
fn detection_takes_time_by_distance_gait_and_cone() {
    let t = BotTuning::embedded();
    let k = BotSkill::Regular;
    let w = open();
    let at = |z: f32, g| body(1, Vec3::new(0.0, 0.0, -z), g);
    let near = spot_time(&t, k, at(10.0, Gait::Moving), &w, 10.0).unwrap();
    let far = spot_time(&t, k, at(50.0, Gait::Moving), &w, 10.0).unwrap();
    assert!(far > near * 1.5, "far {far} vs near {near}");
    let sprint = spot_time(&t, k, at(30.0, Gait::Sprint), &w, 10.0).unwrap();
    let walk = spot_time(&t, k, at(30.0, Gait::Moving), &w, 10.0).unwrap();
    let still = spot_time(&t, k, at(30.0, Gait::Still), &w, 10.0).unwrap();
    let crouched = spot_time(&t, k, at(30.0, Gait::CrouchStill), &w, 10.0).unwrap();
    assert!(sprint < walk && walk < still && still < crouched, "{sprint} {walk} {still} {crouched}");
    let r = 40f32.to_radians();
    let edge = body(1, Vec3::new(-20.0 * r.sin(), 0.0, -20.0 * r.cos()), Gait::Moving);
    let centre = spot_time(&t, k, at(20.0, Gait::Moving), &w, 10.0).unwrap();
    let side = spot_time(&t, k, edge, &w, 10.0).unwrap();
    assert!(side > centre * 1.3, "the edge {side} vs the focus {centre}");
    // The skill table (ENEMIES A5): whole body walking at 20 m, 0.8 / 0.6 / 0.45 / 0.35 s (one look of slack).
    for (k, want) in BotSkill::ALL.into_iter().zip([0.8, 0.6, 0.45, 0.35]) {
        let got = spot_time(&t, k, at(20.0, Gait::Moving), &w, 10.0).unwrap();
        assert!((got - want).abs() <= 1.0 / t.sight.update_hz + 0.03, "{k:?}: {got} s, want about {want}");
    }
    assert_eq!(range_mult(&t.sight, 100.0, 75.0), 0.0, "nothing past the sight range");
    assert_eq!(spot_time(&t, k, at(90.0, Gait::Sprint), &w, 10.0), None);
    // A muzzle firing in view fills it at once.
    let mut firing = at(30.0, Gait::Still);
    firing.firing = true;
    assert!(spot_time(&t, k, firing, &w, 10.0).unwrap() <= 1.0 / t.sight.idle_hz + 0.02);
}

/// A body is seen by any of its three points: the head hidden behind a beam still shows the chest and hips; only a head
/// over a box is a third of a body (slower), and the bot aims at what shows.
#[test]
fn a_body_shows_even_with_its_head_hidden() {
    let t = BotTuning::embedded();
    let k = BotSkill::Regular;
    let feet = Vec3::new(0.0, 0.0, -20.0);
    let b = body(1, feet, Gait::Moving);
    // A beam at 10 m covering 1.45-3 m from the eye's line to the head (not the chest or hips).
    let mut beam = CollisionWorld::default();
    beam.push(Brush::cuboid(Vec3::new(-3.0, 1.55, -10.2), Vec3::new(3.0, 3.0, -9.8), BrushKind::Solid));
    assert!(!beam.line_of_sight(EYE, b.head) && beam.line_of_sight(EYE, b.chest), "the beam hides only the head");
    let open_t = spot_time(&t, k, b, &open(), 10.0).unwrap();
    let headless = spot_time(&t, k, b, &beam, 10.0).expect("seen without its head");
    assert!(headless > open_t && headless < open_t * 1.8, "two thirds of a body: {headless} vs {open_t}");
    // A box hiding all but the head.
    let mut cover = CollisionWorld::default();
    cover.push(Brush::cuboid(Vec3::new(-3.0, 0.0, -19.0), Vec3::new(3.0, 1.5, -18.6), BrushKind::Solid));
    let head_only = spot_time(&t, k, b, &cover, 10.0).expect("a head over a box is seen");
    assert!(head_only > open_t * 2.0, "a third of a body: {head_only} vs {open_t}");
    let a = &t.skill(k).aim;
    let mut seen = Perception::new(1, 0.0);
    let mut sight = |x: Vec3, y: Vec3| cover.line_of_sight(x, y);
    let bit = seen.track(EYE, &b, CHEST, &mut sight, 0.0).unwrap();
    assert_eq!(bit, HEAD, "the chest is hidden: the head shows");
    assert_eq!(crate::bot::aim_point(&t.aim_point, a, EYE, &b, bit), b.head, "it aims at what shows");
    // In the open: a veteran aims at the chest raised a little toward the head, a recruit lower, toward the hips (its
    // recoil climbs into the body rather than over the head).
    let vet = crate::bot::aim_point(&t.aim_point, &t.skill(BotSkill::Veteran).aim, EYE, &b, CHEST);
    assert!(vet.y > b.chest.y && vet.y < b.head.y, "a veteran: the chest, raised toward the head");
    let rec = crate::bot::aim_point(&t.aim_point, &t.skill(BotSkill::Recruit).aim, EYE, &b, CHEST);
    assert!(rec.y < b.chest.y && rec.y > b.hips.y, "a recruit: below the chest, above the hips");
}

/// No sight through a solid wall, none through smoke.
#[test]
fn walls_and_smoke_block_sight() {
    use crate::throwable::{Smoke, ThrowId, ThrowWorld};
    let d = crate::GameData::embedded();
    let t = BotTuning::embedded();
    let k = BotSkill::Elite;
    let b = body(1, Vec3::new(0.0, 0.0, -20.0), Gait::Sprint);
    let mut wall = CollisionWorld::default();
    wall.push(Brush::cuboid(Vec3::new(-3.0, 0.0, -10.5), Vec3::new(3.0, 3.0, -10.0), BrushKind::Solid));
    assert_eq!(spot_time(&t, k, b, &wall, 5.0), None, "behind the wall");
    let s = &d.throwables.smoke;
    let mut smoke = ThrowWorld::default();
    let grown = (s.grow_s / DT) as u32 + 1;
    smoke.smokes.push(Smoke { id: ThrowId { owner: 1, seq: 1 }, at: Vec3::new(0.0, 0.0, -10.0), age: grown });
    let mut p = Perception::new(1, 0.0);
    let c = cfg(&t, k);
    let mut sight = |a: Vec3, b: Vec3| !smoke.sight_blocked(&d.throwables, DT, a, b);
    for i in 0..300 {
        p.tick(&c, north(), &[b], &[], &mut sight, i as f32 * DT, DT);
    }
    assert!(p.memory.get(1).is_none_or(|c| !c.known && c.meter == 0.0), "behind the smoke");
}

/// Walking and crouching are silent; jogging and sprinting are heard within their radius (times the skill's
/// hearing), not beyond; the heard spot is off by no more than its share of the distance; gunshots carry far.
#[test]
fn hearing_reads_the_noise_radii() {
    let d = crate::GameData::embedded();
    let t = BotTuning::embedded();
    let n = &d.movement.noise_radius_m;
    let sp = &d.movement.speed;
    let mut mv = MoveState::spawn(Vec3::ZERO, 0.0);
    mv.vel = Vec3::new(sp.walk, 0.0, 0.0);
    assert_eq!(move_noise(n, &mv, sp.walk, sp.jog, false), 0.0, "walking is silent");
    mv.vel = Vec3::new(sp.jog, 0.0, 0.0);
    assert_eq!(move_noise(n, &mv, sp.walk, sp.jog, false), n.jog);
    mv.prev_buttons.set(Buttons::WALK, true);
    assert_eq!(move_noise(n, &mv, sp.walk, sp.jog, false), 0.0, "WALK held: silent");
    mv.prev_buttons = Buttons::default();
    mv.sprinting = true;
    mv.vel = Vec3::new(sp.sprint, 0.0, 0.0);
    assert_eq!(move_noise(n, &mv, sp.walk, sp.jog, false), n.sprint);
    assert!((move_noise(n, &mv, sp.walk, sp.jog, true) - n.sprint * n.heavy_mult).abs() < 1e-4, "Heavy is louder");
    mv.stance = Stance::Crouch;
    mv.sprinting = false;
    mv.vel = Vec3::new(sp.crouch, 0.0, 0.0);
    assert_eq!(move_noise(n, &mv, sp.walk, sp.jog, false), 0.0, "crouching is silent");

    let h = &t.hearing;
    let mult = t.skill(BotSkill::Regular).senses.hearing_mult;
    let mut rng = crate::rng::SplitMix::new(3);
    let r = n.sprint * mult;
    let sprint_at = |x: f32| Noise { from: 1, at: Vec3::new(x, 0.0, 0.0), radius_m: n.sprint };
    assert!(hear(h, mult, Vec3::ZERO, &sprint_at(r - 0.5), &mut rng).is_some(), "inside its radius");
    assert!(hear(h, mult, Vec3::ZERO, &sprint_at(r + 0.5), &mut rng).is_none(), "beyond it");
    for _ in 0..500 {
        let (at, err) = hear(h, mult, Vec3::ZERO, &sprint_at(20.0), &mut rng).unwrap();
        assert!(
            at.distance(Vec3::new(20.0, 0.0, 0.0)) <= 20.0 * h.error_frac + 1e-3 && err <= 20.0 * h.error_frac + 1e-4
        );
    }
    let mako = d.weapon("ar7_mako").unwrap().noise_m.unwrap();
    assert!(mako >= 100.0, "a rifle carries far: {mako}");
    assert!(d.weapon("vk50_warden").unwrap().noise_m.unwrap() > mako, "the Warden further");
}

/// A sound behind a calm bot turns it that way (it does not fire at what it only heard); a hit from behind does too.
#[test]
fn a_sound_or_a_hit_turns_it_toward_the_source() {
    let d = crate::GameData::embedded();
    let t = BotTuning::embedded();
    let k = BotSkill::Regular;
    let mut w = WeaponState::new(&d, &WeaponLoadout::default_for(&d));
    w.action = WeaponAction::Ready;
    let world = open();
    let behind = Vec3::new(0.0, 0.0, 15.0);
    let noise = [Noise { from: 9, at: behind, radius_m: 28.0 }];
    let run = |brain: &mut BotBrain, noises: &[Noise], hit: Option<Hit>, n: usize| {
        let mut fired = false;
        for i in 0..n {
            let s = BotSees {
                eye: EYE,
                moving: false,
                enemies: &[],
                noises,
                hit: if i == 0 { hit } else { None },
                blind: false,
                engage_m: 60.0,
                capacity: 30,
            };
            let mut sight = |a: Vec3, b: Vec3| world.line_of_sight(a, b);
            let pierce = |_: Vec3, _: Vec3| true;
            let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
            fired |= brain.think(&t, k, &s, &mut bw, &w, None, false, DT).buttons.held(Buttons::FIRE);
        }
        fired
    };
    let mut brain = BotBrain::new(0.0, 0.0, 5);
    assert!(!run(&mut brain, &noise, None, 120), "no shot at a sound");
    let back = aim_angles(EYE, behind).0;
    assert!(wrap(brain.view().0 - back).abs() < 0.6, "it turned toward the sound: {}", brain.view().0);
    let mut brain = BotBrain::new(0.0, 0.0, 6);
    let hit = Hit { from: Some((9, behind)), health: true };
    assert!(!run(&mut brain, &[], Some(hit), 120));
    assert!(wrap(brain.view().0 - back).abs() < 0.7, "a hit from behind turns it too: {}", brain.view().0);
}

/// Memory: a target that slips out of sight is remembered where it was last seen (not where it is), and forgotten
/// after `keep_s`; an EMP stun empties every meter.
#[test]
fn memory_keeps_the_last_seen_spot_and_forgets() {
    let t = BotTuning::embedded();
    let c = cfg(&t, BotSkill::Elite);
    let mut p = Perception::new(1, 0.0);
    let mut b = body(1, Vec3::new(0.0, 0.0, -10.0), Gait::Moving);
    b.vel = Vec3::new(2.0, 0.0, 0.0);
    let mut yes = |_: Vec3, _: Vec3| true;
    let mut now = 0.0;
    for _ in 0..60 {
        now += DT;
        p.tick(&c, north(), &[b], &[], &mut yes, now, DT);
    }
    let seen = p.memory.get(1).copied().unwrap();
    assert!(seen.known && seen.visible);
    // It walks behind a wall (out of sight) and keeps going.
    let mut no = |_: Vec3, _: Vec3| false;
    let mut moved = b;
    for _ in 0..60 {
        now += DT;
        moved.chest += moved.vel * DT;
        p.tick(&c, north(), &[moved], &[], &mut no, now, DT);
    }
    let c1 = p.memory.get(1).copied().unwrap();
    assert!(!c1.visible);
    assert!(c1.pos.distance(seen.pos) < 0.2, "remembered where it was seen, not where it is");
    let guess = c1.predicted(now);
    assert!(guess.x > c1.pos.x, "its guess follows the last seen velocity");
    for _ in 0..((t.memory.keep_s + 2.0) / DT) as u32 {
        now += DT;
        p.tick(&c, north(), &[], &[], &mut no, now, DT);
    }
    assert!(p.memory.get(1).is_none(), "forgotten");
    for _ in 0..60 {
        now += DT;
        p.tick(&c, north(), &[b], &[], &mut yes, now, DT);
    }
    p.blind();
    assert!(p.memory.iter().all(|c| c.meter == 0.0 && !c.known), "an EMP empties every meter");
}

/// The reaction: about `reaction_s` (within its spread), longer off-centre and when switching targets.
#[test]
fn the_reaction_time_is_human() {
    let t = BotTuning::embedded();
    for k in BotSkill::ALL {
        let a = &t.skill(k).aim;
        let mut aim = Aim::new(0.0, 0.0, 9);
        let rolls: Vec<f32> = (0..2000).map(|_| aim.roll_reaction(a, 0.0, false)).collect();
        let mean = rolls.iter().sum::<f32>() / rolls.len() as f32;
        assert!((mean - a.reaction_s).abs() < 0.02, "{k:?}: mean {mean}");
        assert!(
            rolls
                .iter()
                .all(|r| *r >= a.reaction_s * 0.4 - 1e-4 && *r <= a.reaction_s + 2.0 * a.reaction_spread_s + 1e-4)
        );
        let behind = aim.roll_reaction(a, std::f32::consts::PI, false);
        assert!(behind > a.reaction_s + a.off_angle_s_per_45 * 3.0, "{k:?}: off-centre takes longer");
        assert!(aim.roll_reaction(a, 0.0, true) > a.reaction_s * 0.4 + a.busy_s - 1e-4);
    }
}

/// A target at `at` from the eye, tracked by an `Aim` from the start; the view each tick until `ticks`.
fn follow(a: &AimSpec, seed: u64, path: &dyn Fn(f32) -> (Vec3, Vec3), ticks: usize) -> (Aim, Vec<(f32, f32, bool)>) {
    let mut aim = Aim::new(0.0, 0.0, seed);
    let (p0, _) = path(0.0);
    aim.engage(a, 1, EYE, p0, false);
    let mut out = Vec::new();
    for i in 0..ticks {
        let now = i as f32 * DT;
        let (p, v) = path(now);
        aim.observe(now, p, v);
        let o = aim.step(a, EYE, now, DT, false, 0.0);
        out.push((aim.yaw, aim.pitch, o.ready));
    }
    (aim, out)
}

/// The flick: never faster than `max_turn_deg_s`; it lands within `flick_error_frac` of the angle travelled (plus the
/// wander), then settles onto the target.
#[test]
fn the_flick_is_fast_but_human_and_settles() {
    let t = BotTuning::embedded();
    for k in BotSkill::ALL {
        let a = &t.skill(k).aim;
        let target = Vec3::new(-15.0, 1.6, 0.0); // 90 degrees left
        let truth = aim_angles(EYE, target);
        let mut worst_settled: f32 = 0.0;
        for seed in 0..40 {
            let (_, views) = follow(a, seed, &|_| (target, Vec3::ZERO), 180);
            for w in views.windows(2) {
                let step = view_gap((w[0].0, w[0].1), (w[1].0, w[1].1));
                assert!(step <= a.max_turn_deg_s.to_radians() * DT * 1.01 + 1e-5, "{k:?}: turned too fast");
            }
            let first_ready = views.iter().position(|v| v.2).expect("it gets ready");
            let at_ready = view_gap((views[first_ready].0, views[first_ready].1), truth);
            let bound = 1.1 * a.flick_error_frac * std::f32::consts::FRAC_PI_2 + (5.0 * a.track_noise_deg).to_radians();
            assert!(at_ready <= bound, "{k:?} seed {seed}: {at_ready} off at the first chance to fire (bound {bound})");
            let end = views.last().unwrap();
            worst_settled = worst_settled.max(view_gap((end.0, end.1), truth));
        }
        assert!(
            worst_settled < (5.0 * a.track_noise_deg).to_radians(),
            "{k:?}: settled within its wander ({worst_settled})"
        );
    }
}

/// Tracking lags: a target that reverses (an A-D strafe) is overshot in its old direction, more for a slower skill.
#[test]
fn tracking_lags_a_strafing_target() {
    let t = BotTuning::embedded();
    let reverse_at = 2.0;
    let path = |now: f32| {
        let v = if now < reverse_at { 4.0 } else { -4.0 };
        let x = if now < reverse_at { 4.0 * now } else { 4.0 * reverse_at - 4.0 * (now - reverse_at) };
        (Vec3::new(x - 4.0, 1.6, -8.0), Vec3::new(v, 0.0, 0.0))
    };
    let overshoot = |k: BotSkill| {
        let a = &AimSpec { track_noise_deg: 0.0, noise_per_rad_s: 0.0, ..t.skill(k).aim.clone() };
        let (_, views) = follow(a, 1, &path, ((reverse_at + 0.4) / DT) as usize);
        // After the reversal: how far the view goes past the target in the old direction (+x is lower yaw).
        let from = (reverse_at / DT) as usize;
        (from..views.len())
            .map(|i| wrap(aim_angles(EYE, path(i as f32 * DT).0).0 - views[i].0))
            .fold(f32::MIN, f32::max)
    };
    let recruit = overshoot(BotSkill::Recruit);
    let elite = overshoot(BotSkill::Elite);
    assert!(recruit > 0.01, "it overshoots in the old direction: {recruit}");
    assert!(recruit > elite, "a recruit lags more: {recruit} vs {elite}");
}

/// Recoil: of each kick it counters `recoil_comp` (after its lag); the rest climbs. A flinch kicks the view and makes the
/// wander larger.
#[test]
fn recoil_control_is_partial_and_flinch_hurts_the_aim() {
    let t = BotTuning::embedded();
    for k in [BotSkill::Recruit, BotSkill::Elite] {
        let a = &t.skill(k).aim;
        let mut aim = Aim::new(0.0, 0.0, 1);
        for _ in 0..6 {
            aim.on_shot(a, 1.0, 0.0);
        }
        let want = 6.0f32.to_radians() * (1.0 - a.recoil_comp);
        assert!((aim.climb().y - want).abs() < 1e-4, "{k:?}: climb {} want {want}", aim.climb().y);
    }
    // Spread of the view around a still target, with and without flinching.
    let a = &t.skill(BotSkill::Regular).aim;
    let target = Vec3::new(0.0, 1.6, -20.0);
    let spread = |flinch: bool| {
        let mut total = 0.0;
        for seed in 0..30 {
            let mut aim = Aim::new(0.0, 0.0, seed);
            aim.engage(a, 1, EYE, target, true);
            for i in 0..120 {
                let now = i as f32 * DT;
                aim.observe(now, target, Vec3::ZERO);
                aim.step(a, EYE, now, DT, false, 0.0);
            }
            if flinch {
                aim.flinch(a, true);
            }
            for i in 120..150 {
                let now = i as f32 * DT;
                aim.observe(now, target, Vec3::ZERO);
                aim.step(a, EYE, now, DT, false, 0.0);
                total += view_gap(aim.view(), (0.0, 0.0));
            }
        }
        total
    };
    assert!(spread(true) > spread(false) * 1.3, "a flinch throws the aim off");
}

/// The decision table (ENEMIES A16 "Decisions"): a target in sight wins; behind pierceable cover it suppresses briefly;
/// an empty gun reloads; a sound or last known spot is looked at; a low magazine is topped up when calm.
#[test]
fn the_decision_table() {
    let base = Situation { mag_frac: 1.0, calm_reload_frac: 0.35, can_reload: true, ..Default::default() };
    let p = Vec3::new(1.0, 2.0, 3.0);
    let cases: [(Situation, Act); 8] = [
        (base, Act::Look),
        (Situation { target: Some(4), lead: Some(p), ..base }, Act::Fight { target: 4 }),
        (Situation { target: Some(4), empty: true, ..base }, Act::Fight { target: 4 }),
        (Situation { wallbang: Some((4, p)), lead: Some(p), ..base }, Act::Suppress { target: 4, at: p }),
        (Situation { wallbang: Some((4, p)), empty: true, ..base }, Act::Reload),
        (Situation { empty: true, lead: Some(p), ..base }, Act::Reload),
        (Situation { lead: Some(p), mag_frac: 0.1, ..base }, Act::Turn { to: p }),
        (Situation { mag_frac: 0.1, ..base }, Act::Reload),
    ];
    for (s, want) in cases {
        assert_eq!(decide(&s), want, "{s:?}");
    }
    assert_eq!(decide(&Situation { empty: true, can_reload: false, ..base }), Act::Look, "nothing to load");
}

/// The legs' probe: open ground is fine, a wall or a ledge ahead is not; a strafing bot against a wall goes the other
/// way, and a holding bot keeps about its distance.
#[test]
fn strafing_avoids_walls_and_ledges() {
    let t = BotTuning::embedded();
    let (l, f) = (&t.legs, &t.skill(BotSkill::Regular).footwork);
    let half = Vec3::new(0.35, 0.9, 0.35);
    let mut world = CollisionWorld::default();
    // A floor 20 x 20 m with its east edge at x = 3, a drop beyond; a wall west at x = -2.
    world.push(Brush::cuboid(Vec3::new(-10.0, -1.0, -10.0), Vec3::new(3.0, 0.0, 10.0), BrushKind::Solid));
    world.push(Brush::cuboid(Vec3::new(-2.5, 0.0, -10.0), Vec3::new(-2.0, 3.0, 10.0), BrushKind::Solid));
    let feet = Vec3::ZERO;
    assert!(clear(l, &world, feet, half, Vec3::Z), "open ground");
    assert!(!clear(l, &world, Vec3::new(-1.2, 0.0, 0.0), half, Vec3::NEG_X), "a wall");
    assert!(!clear(l, &world, Vec3::new(2.4, 0.0, 0.0), half, Vec3::X), "a ledge");
    // Target north, 8 m (a duel); strafing is east-west. Near the wall it never walks west into it; near the edge never
    // east off it, whatever the footwork picks.
    for (start, bad) in [(Vec3::new(-1.3, 0.0, 0.0), Vec3::NEG_X), (Vec3::new(2.3, 0.0, 0.0), Vec3::X)] {
        let mut fw = Footwork::new(3);
        fw.mode = Move::Burst { left_s: 100.0, side: 1.0, flip_in_s: 100.0 };
        for _ in 0..600 {
            let o = fw.step(l, f, &world, start, half, Some(Vec3::new(start.x, 0.0, -8.0)), 18.0, true, DT).unwrap();
            assert!(o.dir.dot(bad) <= 1e-4, "{start}: {:?}", o.dir);
        }
    }
    // Too close: it backs off; too far: it closes in (out of shooting, so it may walk).
    let mut fw = Footwork::new(4);
    let o = fw.step(l, f, &world, feet, half, Some(Vec3::new(0.0, 0.0, -3.0)), 18.0, false, DT).unwrap();
    assert!(o.dir.z > 0.0, "backs off: {:?}", o.dir);
    let o = fw.step(l, f, &world, feet, half, Some(Vec3::new(0.0, 0.0, -40.0)), 18.0, false, DT).unwrap();
    assert!(o.dir.z < 0.0, "closes in: {:?}", o.dir);
    // Out of a fight with nowhere to go: nothing for the legs.
    assert_eq!(fw.step(l, f, &world, feet, half, None, 18.0, false, DT), None);
}

/// Fairness (the most important set): over many seeded scenes of walls and a moving enemy, a bot never fires unless it
/// had seen the enemy (in its cone, in sight) and through cover it never fires longer than `wallbang_s` after it last
/// had a line of sight; and a silent enemy it never saw never turns it.
#[test]
fn fairness_a_bot_never_fires_at_what_it_has_not_perceived() {
    let d = crate::GameData::embedded();
    let t = BotTuning::embedded();
    let mut w = WeaponState::new(&d, &WeaponLoadout::default_for(&d));
    w.action = WeaponAction::Ready;
    let mut rng = crate::rng::SplitMix::new(77);
    let mut fired_scenes = 0;
    for scene in 0..300u64 {
        let k = BotSkill::ALL[(scene % 4) as usize];
        let mut world = CollisionWorld::default();
        for _ in 0..4 {
            let c = Vec3::new(rng.next_signed() * 15.0, 0.0, -5.0 - rng.next_f32() * 20.0);
            let h = Vec3::new(0.5 + rng.next_f32() * 3.0, 1.0 + rng.next_f32() * 2.5, 0.3 + rng.next_f32() * 2.0);
            world.push(Brush::cuboid(c - Vec3::new(h.x, 0.0, h.z), c + Vec3::new(h.x, h.y, h.z), BrushKind::Solid));
        }
        let start = Vec3::new(rng.next_signed() * 25.0, 0.0, rng.next_signed() * 30.0);
        let vel = Vec3::new(rng.next_signed() * 4.0, 0.0, rng.next_signed() * 4.0);
        let mut brain = BotBrain::new(rng.next_f32() * std::f32::consts::TAU, 0.0, scene);
        let fov = (t.skill(k).senses.fov_deg * 0.5).to_radians();
        let mut seen_ever = false;
        let mut last_los = f32::NEG_INFINITY;
        for i in 0..300 {
            let now = i as f32 * DT;
            let mut feet = start + vel * now;
            feet.y = 0.0;
            let mut b = body(1, feet, Gait::Moving);
            b.vel = vel;
            let los = b.points().iter().any(|p| world.line_of_sight(EYE, *p));
            let view = view_dir(brain.view().0, brain.view().1);
            let in_cone = b.points().iter().any(|p| view.angle_between(*p - EYE) <= fov);
            if los {
                last_los = now;
            }
            seen_ever |= los && in_cone && EYE.distance(b.chest) <= 75.0;
            let s = BotSees {
                eye: EYE,
                moving: false,
                enemies: &[b],
                noises: &[],
                hit: None,
                blind: false,
                engage_m: 60.0,
                capacity: 30,
            };
            let mut sight = |a: Vec3, c: Vec3| world.line_of_sight(a, c);
            let pierce = |_: Vec3, _: Vec3| true; // the worst case: every wall is thin
            let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
            let f = brain.think(&t, k, &s, &mut bw, &w, None, false, DT);
            if f.buttons.held(Buttons::FIRE) {
                fired_scenes += 1;
                assert!(seen_ever, "scene {scene}: fired at an enemy it never saw");
                let wall_s = t.skill(k).aim.wallbang_s;
                assert!(
                    now - last_los <= wall_s + DT * 2.0,
                    "scene {scene}: fired {}s after losing sight",
                    now - last_los
                );
            }
            if !seen_ever {
                assert!(
                    !matches!(brain.act, Act::Fight { .. } | Act::Suppress { .. } | Act::Turn { .. }),
                    "scene {scene} tick {i}: acted on an enemy it never perceived: {:?}",
                    brain.act
                );
            }
        }
    }
    assert!(fired_scenes > 20, "the scenes had fights in them ({fired_scenes})");
}

/// The aim's own clock: before the reaction is over the view does not move, and it reaches Track in the end.
#[test]
fn the_hand_waits_for_the_reaction() {
    let t = BotTuning::embedded();
    let a = &t.skill(BotSkill::Regular).aim;
    let target = Vec3::new(-10.0, 1.6, -10.0);
    let mut aim = Aim::new(0.0, 0.0, 2);
    aim.engage(a, 1, EYE, target, false);
    let Phase::React { left_s } = aim.phase else { panic!("{:?}", aim.phase) };
    for i in 0..((left_s / DT) as usize).saturating_sub(1) {
        aim.observe(i as f32 * DT, target, Vec3::ZERO);
        aim.step(a, EYE, i as f32 * DT, DT, false, 0.0);
        assert_eq!(aim.view(), (0.0, 0.0), "still reacting");
    }
    for i in 0..120 {
        let now = 2.0 + i as f32 * DT;
        aim.observe(now, target, Vec3::ZERO);
        aim.step(a, EYE, now, DT, false, 0.0);
    }
    assert!(matches!(aim.phase, Phase::Track { .. }), "{:?}", aim.phase);
    let _ = Vec2::ZERO;
}
