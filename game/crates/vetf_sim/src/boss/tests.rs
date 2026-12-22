use super::hook::{Event, Hook, HookSpec, Phase, Prey};
use super::swing::{Beam, hits, plan};
use super::*;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};

const DT: f32 = 1.0 / 60.0;

fn crew() -> CrewSpec {
    BossesFile::embedded().crews["stevedore"].clone()
}

fn world(brushes: Vec<Brush>) -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.brushes = brushes;
    w.build_index();
    w
}

fn floor() -> Brush {
    Brush::cuboid(Vec3::new(-60.0, -1.0, -60.0), Vec3::new(60.0, 0.0, 60.0), BrushKind::Solid)
}

fn prey(id: u64, feet: Vec3) -> Prey {
    Prey { id, feet, height: 1.8, radius: 0.32, sliding: false }
}

/// Runs the hook at `prey` until it is ready again; moves whoever it pulls.
fn throw(h: &mut Hook, s: &HookSpec, w: &CollisionWorld, mut p: Prey, slide_at: Option<f32>) -> (Vec<Event>, Vec3, f32) {
    let mut all = Vec::new();
    let mut thrown_at = 0.0;
    for i in 0..600 {
        let t = i as f32 * DT;
        p.sliding = slide_at.is_some_and(|a| t >= a);
        for e in h.step(s, w, Vec3::ZERO, Some(p.id), &[p], DT) {
            match e {
                Event::Pull { vel, .. } => p.feet += vel * DT,
                Event::Thrown => thrown_at = t,
                _ => {}
            }
            all.push(e);
        }
        if i > 5 && h.phase == Phase::Ready {
            break;
        }
    }
    (all, p.feet, thrown_at)
}

#[test]
fn the_file_reads_and_its_crew_fits_the_design() {
    let c = crew();
    assert_eq!(c.map, "harbour_front");
    assert_eq!(c.dockers.len(), 3, "three guards");
    assert_eq!((c.chance, c.leash_m, c.hunt_after), (0.35, 25.0, 2));
    assert_eq!((c.hook.range_m, c.hook.pull_m, c.hook.windup_s, c.hook.slow_s), (25.0, 6.0, 0.7, 0.8));
    assert_eq!(c.boss.shield, 3, "torso T3");
    let data = crate::GameData::embedded();
    for m in c.dockers.iter().chain([&c.boss]) {
        let f = data.frames.get(&m.frame).unwrap_or_else(|| panic!("no frame {}", m.frame));
        assert!(f.hidden, "{}: nobody can pick an enemy's body", m.frame);
        assert!(data.weapon(&m.weapon).is_some());
    }
    assert!(data.frames.get(&c.boss.frame).unwrap().melee_only(), "he carries no gun");
}

#[test]
fn bad_numbers_are_refused() {
    let text = include_str!("../../../../assets/data/bosses.ron");
    for (from, to) in [("windup_s: 0.7", "windup_s: 0.1"), ("tell_s: 1.4", "tell_s: 0.2"), ("chance: 0.35", "chance: 3.0")] {
        assert!(text.contains(from));
        assert!(BossesFile::parse(&text.replace(from, to)).is_err(), "{to}");
    }
}

#[test]
fn he_comes_in_about_a_third_of_raids_and_the_spots_keep_their_shares() {
    let c = crew();
    let rolls: Vec<Option<usize>> = (0..4000).map(|s| c.roll(s)).collect();
    let there: Vec<usize> = rolls.iter().flatten().copied().collect();
    let share = there.len() as f32 / 4000.0;
    assert!((share - 0.35).abs() < 0.03, "{share}");
    let deck = there.iter().filter(|i| **i == 0).count() as f32 / there.len() as f32;
    assert!((deck - 0.5).abs() < 0.05, "{deck}");
    assert_eq!(c.roll(7), c.roll(7), "the same raid, the same answer");
}

#[test]
fn the_hook_warns_then_drags_them_six_metres_and_sets_them_down() {
    let s = crew().hook;
    let w = world(vec![floor()]);
    let mut h = Hook::default();
    let (ev, end, thrown) = throw(&mut h, &s, &w, prey(9, Vec3::new(0.0, 0.0, -20.0)), None);
    assert!(matches!(ev[0], Event::WindupStarted { target: 9 }));
    assert!((thrown - 0.7).abs() < 0.05, "the tell lasts {thrown}");
    assert!(ev.contains(&Event::Caught { victim: 9 }) && ev.contains(&Event::Dropped { victim: 9 }));
    assert!((end.z + 14.0).abs() < 0.3, "dragged to {end}");
    assert!(h.wait_s > s.every_s - 0.1, "a rest before the next");
}

#[test]
fn a_slide_or_cover_beats_the_hook_and_range_ends_it() {
    let s = crew().hook;
    let open = world(vec![floor()]);
    let at = Vec3::new(0.0, 0.0, -20.0);
    let (ev, end, _) = throw(&mut Hook::default(), &s, &open, prey(9, at), Some(0.6));
    assert!(ev.contains(&Event::Missed) && end == at, "a slide goes under it");
    // Cover: he does not even wind up.
    let wall = Brush::cuboid(Vec3::new(-3.0, 0.0, -10.5), Vec3::new(3.0, 3.0, -10.0), BrushKind::Solid);
    let w = world(vec![floor(), wall]);
    let mut h = Hook::default();
    assert!((0..200).all(|_| h.step(&s, &w, Vec3::ZERO, Some(9), &[prey(9, at)], DT).is_empty()));
    // They step behind it once it is on its way: the wall takes it.
    let mut h = Hook { phase: Phase::Fly { from: Vec3::Y * 1.5, dir: Vec3::NEG_Z, dist: 0.0 }, ..Default::default() };
    let ev: Vec<Event> = (0..60).flat_map(|_| h.step(&s, &w, Vec3::ZERO, None, &[prey(9, at)], DT)).collect();
    assert_eq!(ev, [Event::Missed]);
    // Too far, or right in front of him: no throw.
    for z in [-30.0, -2.0] {
        let mut h = Hook::default();
        assert!(h.step(&s, &open, Vec3::ZERO, Some(9), &[prey(9, Vec3::new(0.0, 0.0, z))], DT).is_empty());
    }
}

#[test]
fn the_finishing_hook_always_brings_them_in() {
    let s = crew().hook;
    let wall = Brush::cuboid(Vec3::new(-30.0, 0.0, -10.5), Vec3::new(30.0, 12.0, -10.0), BrushKind::Solid);
    let w = world(vec![floor(), wall]);
    let mut h = Hook { finish: Some(9), ..Default::default() };
    let mut p = prey(9, Vec3::new(0.0, 0.0, -40.0));
    p.sliding = true;
    let mut done = false;
    for _ in 0..1200 {
        for e in h.step(&s, &w, Vec3::ZERO, None, &[p], DT) {
            match e {
                Event::Pull { vel, .. } => p.feet += vel * DT,
                Event::Finished { victim } => done = victim == 9,
                Event::Missed | Event::Dropped { .. } => panic!("it let go"),
                _ => {}
            }
        }
    }
    assert!(done && h.finish.is_none(), "behind a wall, out of range and sliding: still in");
}

fn beam() -> Beam {
    Beam { crane: 0, beam: 1, a: Vec3::new(-15.0, 13.0, 0.0), b: Vec3::new(15.0, 13.0, 0.0) }
}

#[test]
fn the_crane_hook_is_drawn_back_then_sweeps_low_with_its_shadow_ahead() {
    let s = crew().swing.unwrap();
    let (pivot, dir) = (Vec3::new(0.0, 13.0, 0.0), Vec3::X);
    let at = |t: f32| s.hook_at(pivot, 0.0, dir, t);
    assert!(at(0.0).x.abs() < 1e-3 && at(s.tell_s).x < -7.0 && at(s.tell_s).y > 4.0, "drawn back and up");
    let low = at(s.tell_s + s.pass_s * 0.5);
    assert!(low.x.abs() < 1e-2 && (low.y - s.clear_m - s.radius_m).abs() < 1e-3, "lowest under its wire: {low}");
    assert!(at(s.tell_s + s.pass_s).x > 7.0, "over to the other side");
    // While it is still going out the shadow is ahead of it.
    let t = s.tell_s + 0.3;
    assert!(s.shadow_at(pivot, 0.0, dir, t).0.x > at(t).x + 2.0);
    // The shadow crosses its lowest point a clear moment before the hook does.
    let first = |f: &dyn Fn(f32) -> f32| (0..400).map(|i| i as f32 * 0.01).find(|t| *t > 0.6 && f(*t) > -0.5).unwrap();
    let warned = first(&|t| at(t).x) - first(&|t| s.shadow_at(pivot, 0.0, dir, t).0.x);
    assert!(warned > 0.6, "a warning of {warned} s");
}

#[test]
fn the_crane_swings_through_its_target_and_not_through_walls() {
    let s = crew().swing.unwrap();
    let open = world(vec![floor()]);
    let target = Vec3::new(4.0, 0.0, 0.5);
    let run = plan(&s, &open, &[beam()], Vec3::ZERO, target, 100).expect("in reach");
    assert_eq!((run.crane, run.beam, run.start_tick), (0, 1, 100));
    let pivot = run.pivot(&[beam()]).unwrap();
    let (stands, aside) = (prey(1, target), prey(2, target + Vec3::new(0.0, 0.0, 14.0)));
    let mut hit = Vec::new();
    let mut t = 0.0;
    while t < s.total_s() {
        for (id, _) in hits(&s, pivot, &run, t, t + DT, &[stands, aside]) {
            assert!(t + DT >= s.tell_s, "nothing during the tell");
            hit.push(id);
        }
        t += DT;
    }
    assert!(hit.contains(&1) && !hit.contains(&2), "{hit:?}");
    assert!(plan(&s, &open, &[beam()], Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 0).is_none(), "no beam near them");
    // Boxes stacked on every side: no swing.
    let boxes = [-1.0, 1.0].map(|k: f32| {
        let c = target + Vec3::X * 3.5 * k;
        Brush::cuboid(c - Vec3::new(1.2, 0.0, 9.0), c + Vec3::new(1.2, 6.0, 9.0), BrushKind::Solid)
    });
    let ends = [-1.0, 1.0].map(|k: f32| {
        let c = target + Vec3::Z * 3.5 * k;
        Brush::cuboid(c - Vec3::new(9.0, 0.0, 1.2), c + Vec3::new(9.0, 6.0, 1.2), BrushKind::Solid)
    });
    let w = world([floor()].into_iter().chain(boxes).chain(ends).collect());
    assert!(plan(&s, &w, &[beam()], Vec3::ZERO, target, 0).is_none());
}

#[test]
fn a_run_follows_its_crane() {
    let run = plan(&crew().swing.unwrap(), &world(vec![floor()]), &[beam()], Vec3::ZERO, Vec3::ZERO, 0).unwrap();
    let mut moved = beam();
    moved.a.z += 3.0;
    moved.b.z += 3.0;
    assert!((run.pivot(&[moved]).unwrap().z - 3.0).abs() < 1e-4);
    assert!(run.pivot(&[]).is_none());
}

#[test]
fn a_floor_keeps_him_standing() {
    let data = crate::GameData::embedded();
    let mut h = crate::combat::Health::new(data.armor.zone_hp);
    h.floor = 0.45;
    for z in crate::Zone::ALL {
        h.apply(z, 10_000.0, &data.weapons.spill_to_torso);
        assert!((h.hp[z] / h.max[z] - 0.45).abs() < 1e-4);
    }
    assert!(!h.dead);
}
