//! The legs, measured (user playtest 2026-12-08: "they still feel like bots with constantly strafing"). A bot in a fight
//! should mostly hold and shoot, strafe in short bursts only in a close duel, change direction at uneven moments, stand
//! still to shoot at range, break for cover when hurt and peek back, and leave the spot after a kill. Each test drives
//! [`Footwork`] on open ground (or by a pillar) with the shipped `bots.ron` numbers and measures what it did.
//!
//! The table of measured numbers: `cargo test -p vetf_sim footwork_table -- --nocapture`.

use super::BotSkill;
use super::legs::{Footwork, FootworkSpec, LegsSpec, Move};
use crate::bot::BotTuning;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use glam::Vec3;

const DT: f32 = 1.0 / 60.0;
const HALF: Vec3 = Vec3::new(0.35, 0.9, 0.35);
/// How fast its feet carry it while the legs walk (m/s): about a jog.
const SPEED: f32 = 4.0;

fn floor() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-400.0, -1.0, -400.0), Vec3::new(400.0, 0.0, 400.0), BrushKind::Solid));
    w
}

/// What it did over a fight of `secs` against a still target `dist` m north, shooting all along.
#[derive(Debug, Default)]
struct Fight {
    ticks: u32,
    moving: u32,
    crouched: u32,
    /// Seconds between changes of strafe direction (east / west).
    flips: Vec<f32>,
    /// Strafe bursts: their lengths (s).
    bursts: Vec<f32>,
}

impl Fight {
    fn moving_share(&self) -> f32 {
        self.moving as f32 / self.ticks.max(1) as f32
    }
    fn crouched_share(&self) -> f32 {
        self.crouched as f32 / self.ticks.max(1) as f32
    }
}

fn fight(l: &LegsSpec, f: &FootworkSpec, dist: f32, secs: f32, seed: u64) -> Fight {
    let world = floor();
    let mut fw = Footwork::new(seed);
    let mut feet = Vec3::ZERO;
    let mut out = Fight::default();
    let (mut last_side, mut since_flip, mut burst) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..(secs / DT) as u32 {
        // The target stays `dist` north of it (a still enemy it keeps facing); keep_m is the distance, so the line
        // never pulls it.
        let target = feet + Vec3::new(0.0, 0.0, -dist);
        let o = fw.step(l, f, &world, feet, HALF, Some(target), dist, true, DT).expect("in a fight");
        out.ticks += 1;
        since_flip += DT;
        if o.crouch {
            out.crouched += 1;
        }
        if o.dir != Vec3::ZERO {
            out.moving += 1;
            burst += DT;
            let side = o.dir.x.signum();
            if last_side != 0.0 && side != last_side {
                out.flips.push(since_flip);
                since_flip = 0.0;
            }
            last_side = side;
        } else if burst > 0.0 {
            out.bursts.push(burst);
            burst = 0.0;
        }
        feet += o.dir * SPEED * DT;
    }
    out
}

/// Many seeded fights pooled.
fn pooled(t: &BotTuning, k: BotSkill, dist: f32) -> Fight {
    let mut all = Fight::default();
    for seed in 0..40 {
        let one = fight(&t.legs, &t.skill(k).footwork, dist, 30.0, 500 + seed);
        all.ticks += one.ticks;
        all.moving += one.moving;
        all.crouched += one.crouched;
        all.flips.extend(one.flips);
        all.bursts.extend(one.bursts);
    }
    all
}

fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len().max(1) as f32
}

/// The coefficient of variation (spread over mean): near 0 is a metronome.
fn cv(v: &[f32]) -> f32 {
    let m = mean(v);
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / v.len().max(1) as f32;
    var.sqrt() / m.max(1e-6)
}

/// In a close duel (7 m) it strafes only part of the time, in bursts, and the share grows with skill; it never strafes
/// all the time (the old legs strafed about 80 % of every fight).
#[test]
fn in_a_duel_it_strafes_in_bursts_not_all_the_time() {
    let t = BotTuning::embedded();
    let shares: Vec<f32> = BotSkill::ALL.iter().map(|k| pooled(&t, *k, 7.0).moving_share()).collect();
    for (k, s) in BotSkill::ALL.iter().zip(&shares) {
        assert!((0.08..=0.55).contains(s), "{k:?}: strafing {:.0} % of a duel", s * 100.0);
    }
    assert!(shares[0] < shares[1] && shares[1] < shares[3], "more movement with skill: {shares:?}");
    let reg = pooled(&t, BotSkill::Regular, 7.0);
    let longest = reg.bursts.iter().copied().fold(0.0, f32::max);
    assert!(longest <= t.skill(BotSkill::Regular).footwork.burst_s.1 + 0.05, "bursts end: longest {longest:.2} s");
    assert!(mean(&reg.bursts) < 1.2, "short bursts: {:.2} s", mean(&reg.bursts));
}

/// Changes of direction come at uneven moments, not on a beat: a wide spread of intervals (the old legs changed side
/// every 0.5-1.4 s, a spread of about 0.27 of the mean).
#[test]
fn direction_changes_are_not_periodic() {
    let t = BotTuning::embedded();
    for k in BotSkill::ALL {
        let flips = pooled(&t, k, 7.0).flips;
        assert!(flips.len() >= 40, "{k:?}: enough changes to measure ({})", flips.len());
        let spread = cv(&flips);
        assert!(spread >= 0.5, "{k:?}: intervals spread {spread:.2} of the mean (mean {:.2} s)", mean(&flips));
        // No interval length dominates: the fullest 0.1 s bin holds under a quarter of them.
        let mut bins = [0u32; 100];
        for x in &flips {
            bins[((x / 0.1) as usize).min(99)] += 1;
        }
        let top = *bins.iter().max().unwrap() as f32 / flips.len() as f32;
        assert!(top < 0.25, "{k:?}: {:.0} % of the changes in one 0.1 s bin", top * 100.0);
    }
}

/// At range (25 m) it stands still to shoot, every skill: no strafing, and some holds crouched from REGULAR up.
#[test]
fn at_range_it_stops_to_shoot() {
    let t = BotTuning::embedded();
    for k in BotSkill::ALL {
        let fight = pooled(&t, k, 25.0);
        assert!(fight.moving_share() <= 0.01, "{k:?}: moving {:.1} % of a fight at 25 m", fight.moving_share() * 100.0);
        if k != BotSkill::Recruit {
            assert!(fight.crouched_share() > 0.05, "{k:?}: crouched {:.0} %", fight.crouched_share() * 100.0);
        }
    }
}

/// Hurt with cover near, it breaks for it: walks to a spot the attacker cannot see, waits there crouched, then peeks
/// back out the way it came.
#[test]
fn hurt_it_breaks_for_cover_and_peeks_back() {
    let t = BotTuning::embedded();
    let l = &t.legs;
    let f = FootworkSpec { hurt_cover_chance: 1.0, ..t.skill(BotSkill::Regular).footwork.clone() };
    let mut world = floor();
    // A wall stub north-east of it (x 1-4, 1.5-3 m north); the attacker 20 m north sees it in the open, not behind the
    // stub's east part.
    world.push(Brush::cuboid(Vec3::new(1.0, 0.0, -3.0), Vec3::new(4.0, 3.0, -1.5), BrushKind::Solid));
    let threat = Vec3::new(0.0, 1.6, -20.0);
    assert!(world.line_of_sight(threat, Vec3::Y * 1.2), "in the open where it stands");
    let start = Vec3::ZERO;
    let mut fw = Footwork::new(9);
    fw.on_hurt(l, &f, &world, start, HALF, threat);
    let Move::Cover { to, back, .. } = fw.mode else { panic!("it breaks for cover: {:?}", fw.mode) };
    assert_eq!(back, start);
    assert!(!world.line_of_sight(threat, to + Vec3::Y * 1.2), "the spot is out of the attacker's sight");
    let mut feet = start;
    let (mut waited, mut peeked) = (0.0, false);
    for _ in 0..(8.0 / DT) as u32 {
        let o = fw.step(l, &f, &world, feet, HALF, None, 18.0, false, DT);
        match fw.mode {
            Move::Cover { .. } if o.is_some_and(|o| o.dir == Vec3::ZERO) => {
                assert!(o.unwrap().crouch, "it waits crouched");
                assert!(!world.line_of_sight(threat, feet + Vec3::Y * 1.2), "hidden while it waits: {feet}");
                waited += DT;
            }
            Move::Peek { .. } => peeked = true,
            _ => {}
        }
        if let Some(o) = o {
            feet += o.dir * SPEED * DT;
        }
    }
    assert!(waited >= f.cover_s.0 - 0.05, "it waits in cover: {waited:.2} s");
    assert!(peeked, "then peeks");
    assert!(feet.distance(start) < 1.0, "back out where it came from: {feet}");
}

/// Its target dropped: it leaves the spot, a few metres, then stops.
#[test]
fn after_a_kill_it_leaves_the_spot() {
    let t = BotTuning::embedded();
    let l = &t.legs;
    let f = FootworkSpec { kill_move_chance: 1.0, ..t.skill(BotSkill::Veteran).footwork.clone() };
    let world = floor();
    let mut fw = Footwork::new(5);
    fw.on_kill(l, &f, &world, Vec3::ZERO, HALF);
    assert!(fw.walking(), "it moves on: {:?}", fw.mode);
    let mut feet = Vec3::ZERO;
    let mut steps = 0;
    while let Some(o) = fw.step(l, &f, &world, feet, HALF, None, 18.0, false, DT) {
        feet += o.dir * SPEED * DT;
        steps += 1;
        assert!(steps < 600, "it stops");
    }
    let moved = feet.length();
    assert!(moved >= f.reposition_m.0 - l.arrive_m - 0.1 && moved <= f.reposition_m.1 + 0.1, "moved {moved:.1} m");
}

/// The measured table for the playtest note (prints; checks nothing the tests above do not).
#[test]
fn footwork_table() {
    let t = BotTuning::embedded();
    println!(
        "| Skill | strafing in a 7 m duel | mean burst | direction changes: mean, spread | moving at 25 m | crouched at 25 m |"
    );
    println!("|---|---:|---:|---:|---:|---:|");
    for k in BotSkill::ALL {
        let duel = pooled(&t, k, 7.0);
        let far = pooled(&t, k, 25.0);
        println!(
            "| {} | {:.0} % | {:.2} s | {:.2} s, {:.2} | {:.0} % | {:.0} % |",
            k.label(),
            duel.moving_share() * 100.0,
            mean(&duel.bursts),
            mean(&duel.flips),
            cv(&duel.flips),
            far.moving_share() * 100.0,
            far.crouched_share() * 100.0
        );
    }
}
