use super::*;
use crate::data::GameData;
use crate::level::Team;
use crate::maps::test_util::{HALF, assert_spawns_grounded, inside_solid, run};
use crate::movement::MoveState;
use crate::movement::collision::{Brush, BrushKind};

const EYE: f32 = 1.6;

/// Nothing is ever seen (no sample heights): for the tests about distance.
fn blind() -> LosRules {
    LosRules { sample_heights_m: vec![], max_m: 0.0 }
}

/// Walking forward at `yaw` for a second from `st` moves the player more than 2 m, never inside anything.
fn walks(level: &Level, st: MoveState, yaw: f32) -> bool {
    let ticks = run(level, st, Vec2::Y, yaw, |_| 0, 1.0);
    let end = ticks.last().unwrap().pos;
    ticks.iter().all(|s| !inside_solid(level, s)) && Vec2::new(end.x - st.pos.x, end.z - st.pos.z).length() > 2.0
}

/// A floor at y = 0 (200 m square) and nothing else.
fn floor() -> Level {
    let mut level = Level { name: "spawn_pick_test".into(), kill_y: -20.0, ..Default::default() };
    level.world.push(Brush::cuboid(Vec3::new(-100.0, -1.0, -100.0), Vec3::new(100.0, 0.0, 100.0), BrushKind::Solid));
    level
}

/// [`floor`] with a wall `height` tall along x = 0 (z -60..60).
fn walled(height: f32) -> Level {
    let mut level = floor();
    level.world.push(Brush::cuboid(Vec3::new(-0.5, 0.0, -60.0), Vec3::new(0.5, height, 60.0), BrushKind::Solid));
    level
}

fn at(x: f32, z: f32) -> SpawnPoint {
    SpawnPoint { pos: Vec3::new(x, 0.0, z), yaw: 0.0, team: None }
}

fn rules() -> SpawnPickRules {
    GameData::embedded().rules.spawn_pick.clone()
}

fn query(enemies: &[Vec3], died_at: Option<Vec3>, roll: f32) -> SpawnQuery<'_> {
    SpawnQuery { enemies, eye_m: EYE, died_at, roll }
}

fn rolls() -> impl Iterator<Item = f32> {
    (0..40).map(|i| i as f32 / 40.0)
}

#[test]
fn the_rules_load_from_rules_ron() {
    let r = rules();
    assert!(r.ffa.min_enemy_m > 0.0 && r.ffa.pick_among > 1, "free-for-all keeps away and varies: {r:?}");
    assert!(r.ffa.death_weight > 0.0, "free-for-all avoids where you died");
    assert!(r.tdm.pick_among == 1 && r.tdm.death_weight == 0.0, "team deathmatch: the farthest team spawn, as before");
    assert!(r.los.sample_heights_m.len() >= 2, "head and chest");
    assert!(r.derive.extra_max > 0 && r.derive.min_gap_m > 0.0);
}

#[test]
fn never_a_point_an_enemy_sees_while_an_unseen_one_exists() {
    let level = walled(4.0);
    let r = rules();
    // An enemy east of the wall. The east points are far away but in plain sight; the one behind the wall is nearer.
    let enemy = [Vec3::new(20.0, 0.0, 0.0)];
    let points = [at(90.0, 0.0), at(70.0, 30.0), at(-6.0, 5.0), at(60.0, -40.0)];
    for roll in rolls() {
        let s = choose(&level.world, &points, &query(&enemy, None, roll), &r.ffa, &r.los).unwrap();
        assert_eq!(s.pos, points[2].pos, "roll {roll}");
        let s = choose(&level.world, &points, &query(&enemy, None, roll), &r.tdm, &r.los).unwrap();
        assert_eq!(s.pos, points[2].pos, "team deathmatch too, roll {roll}");
    }
    let seen = exposure(&level.world, points[0].pos, &query(&enemy, None, 0.0), &r.los);
    assert_eq!(seen, Exposure { seen_by: 1, nearest_m: 70.0 });
    assert_eq!(exposure(&level.world, points[2].pos, &query(&enemy, None, 0.0), &r.los).seen_by, 0);
}

#[test]
fn the_head_and_the_chest_are_both_checked() {
    // A wall to the chest: the enemy's eye sees the head over it.
    let level = walled(1.3);
    let enemy = [Vec3::new(20.0, 0.0, 0.0)];
    let point = Vec3::new(-6.0, 0.0, 0.0);
    let q = query(&enemy, None, 0.0);
    let both = LosRules { sample_heights_m: vec![1.6, 1.1], max_m: 0.0 };
    assert_eq!(exposure(&level.world, point, &q, &both).seen_by, 1, "the head shows over the wall");
    let chest = LosRules { sample_heights_m: vec![1.1], max_m: 0.0 };
    assert_eq!(exposure(&level.world, point, &q, &chest).seen_by, 0, "the chest alone is hidden");
    // past max_m an enemy does not count
    let near = LosRules { max_m: 10.0, ..both };
    assert_eq!(exposure(&level.world, point, &q, &near).seen_by, 0);
}

#[test]
fn the_minimum_distance_is_kept() {
    let level = floor();
    let r = rules();
    // Every point unseen, at different distances from the enemy.
    let enemy = [Vec3::new(0.0, 0.0, 0.0)];
    let points: Vec<SpawnPoint> =
        [3.0, 6.0, r.ffa.min_enemy_m - 0.5, r.ffa.min_enemy_m + 1.0, 30.0].iter().map(|d| at(*d, 0.0)).collect();
    let mut picked = Vec::new();
    for roll in rolls() {
        let s = choose(&level.world, &points, &query(&enemy, None, roll), &r.ffa, &blind()).unwrap();
        assert!(s.pos.x >= r.ffa.min_enemy_m, "spawned {} m from an enemy", s.pos.x);
        picked.push(s.pos.x);
    }
    assert!(picked.contains(&(r.ffa.min_enemy_m + 1.0)) && picked.contains(&30.0), "{picked:?}");
}

#[test]
fn every_point_seen_falls_back_to_the_least_seen_then_the_farthest() {
    let level = walled(4.0);
    let r = rules();
    // Two enemies east of the wall see every east point; one west of it sees the west points.
    let enemies = [Vec3::new(10.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 20.0), Vec3::new(-40.0, 0.0, 0.0)];
    let points = [at(60.0, 0.0), at(-20.0, 0.0), at(-80.0, 30.0), at(80.0, 0.0)];
    for roll in rolls() {
        let s = choose(&level.world, &points, &query(&enemies, None, roll), &r.ffa, &r.los).unwrap();
        // the west points are seen by one enemy, the east ones by two; of the west ones -80 is the farther
        assert_eq!(s.pos, points[2].pos, "roll {roll}");
    }
    // Only crowded points (none seen): the farthest.
    let close = [at(-3.0, 0.0), at(-5.0, 0.0)];
    let enemy = [Vec3::new(2.0, 0.0, 0.0)];
    let s = choose(&level.world, &close, &query(&enemy, None, 0.9), &r.ffa, &r.los).unwrap();
    assert_eq!(s.pos.x, -5.0);
    assert_eq!(choose(&level.world, &[], &query(&enemy, None, 0.5), &r.ffa, &r.los), None);
}

#[test]
fn picks_repeat_for_the_same_roll_vary_with_it_and_avoid_where_you_died() {
    let level = floor();
    let r = rules();
    let points: Vec<SpawnPoint> = (0..12).map(|i| at(-80.0 + i as f32 * 15.0, (i % 3) as f32 * 20.0)).collect();
    let died = points[0].pos;
    let mut seen = std::collections::BTreeSet::new();
    for roll in rolls() {
        let q = query(&[], Some(died), roll);
        let a = choose(&level.world, &points, &q, &r.ffa, &r.los).unwrap();
        assert_eq!(Some(a), choose(&level.world, &points, &q, &r.ffa, &r.los), "the same roll, the same point");
        assert!(a.pos.distance(died) >= r.ffa.death_far_m.min(50.0) - 1e-3, "{a:?} is by where we died");
        seen.insert(points.iter().position(|p| *p == a).unwrap());
    }
    assert!(seen.len() > 1, "a little randomness: {seen:?}");
    // Joining a match nobody is alive in: any point at all, by the roll.
    let all: std::collections::BTreeSet<usize> = rolls()
        .map(|roll| {
            let s = choose(&level.world, &points, &query(&[], None, roll), &r.ffa, &r.los).unwrap();
            points.iter().position(|p| *p == s).unwrap()
        })
        .collect();
    assert_eq!(all.len(), points.len());
}

#[test]
fn far_from_enemies_wins_up_to_the_cap() {
    let level = floor();
    let mut r = rules();
    r.ffa.pick_among = 1;
    r.ffa.death_weight = 0.0;
    let enemy = [Vec3::new(0.0, 0.0, 0.0)];
    let points = [at(15.0, 0.0), at(60.0, 0.0), at(-90.0, 0.0)];
    assert!((15.0..=60.0).contains(&r.ffa.enemy_far_m), "the test's points straddle the cap");
    let s = choose(&level.world, &points, &query(&enemy, None, 0.0), &r.ffa, &blind()).unwrap();
    assert_eq!(s.pos.x, 60.0, "past enemy_far_m ({} m) farther is no better: the first of the tied", r.ffa.enemy_far_m);
    r.ffa.enemy_far_m = 1000.0;
    let s = choose(&level.world, &points, &query(&enemy, None, 0.0), &r.ffa, &blind()).unwrap();
    assert_eq!(s.pos.x, -90.0);
}

/// Two team ends 80 m apart on a floor walled in by player clips, with a box and a pillar in the middle.
fn arena() -> Level {
    let mut level = floor();
    let w = &mut level.world;
    for (min, max) in [
        (Vec3::new(-51.0, -1.0, -31.0), Vec3::new(-50.0, 10.0, 31.0)),
        (Vec3::new(50.0, -1.0, -31.0), Vec3::new(51.0, 10.0, 31.0)),
        (Vec3::new(-50.0, -1.0, -31.0), Vec3::new(50.0, 10.0, -30.0)),
        (Vec3::new(-50.0, -1.0, 30.0), Vec3::new(50.0, 10.0, 31.0)),
    ] {
        w.push(Brush::cuboid(min, max, BrushKind::PlayerClip));
    }
    // a container (2.6 m) and a pillar
    w.push(Brush::cuboid(Vec3::new(-6.0, 0.0, -1.2), Vec3::new(6.0, 2.6, 1.2), BrushKind::Solid));
    w.push(Brush::cuboid(Vec3::new(10.0, 0.0, 10.0), Vec3::new(12.0, 6.0, 12.0), BrushKind::Solid));
    for z in [-10.0, 0.0, 10.0] {
        level.spawns.push(SpawnPoint { pos: Vec3::new(-40.0, 0.0, z), yaw: 0.0, team: Some(Team::A) });
        level.spawns.push(SpawnPoint { pos: Vec3::new(40.0, 0.0, z), yaw: 0.0, team: Some(Team::B) });
    }
    level
}

#[test]
fn a_map_without_a_list_derives_one_over_the_whole_map() {
    let level = arena();
    let r = rules().derive;
    let pts = derive_ffa_points(&level, &r, HALF);
    assert!(pts.len() > level.spawns.len() + 4, "{} points", pts.len());
    assert!(pts.len() <= level.spawns.len() + r.extra_max as usize);
    assert!(pts.iter().all(|s| s.team.is_none()), "for anyone");
    for s in &level.spawns {
        assert!(pts.iter().any(|p| p.pos == s.pos), "every spawn is kept: {s:?}");
    }
    // the extras: on the floor (not on the container), inside the walls, apart, and some in the middle
    let extra = &pts[level.spawns.len()..];
    for (i, p) in extra.iter().enumerate() {
        assert!(p.pos.y.abs() < 0.05, "{p:?} is not on the floor");
        assert!(p.pos.x.abs() < 50.0 && p.pos.z.abs() < 30.0, "{p:?} is outside the walls");
        for q in pts.iter().filter(|q| q.pos != p.pos) {
            assert!(p.pos.distance(q.pos) >= r.min_gap_m - 1e-3, "{p:?} is by {q:?}");
        }
        assert!(p.yaw.is_finite(), "extra {i}: {p:?}");
    }
    assert!(extra.iter().any(|p| p.pos.x.abs() < 20.0), "the middle has points: {extra:?}");
    let mut check = level.clone();
    check.spawns = pts.clone();
    assert_spawns_grounded(&check);
    // the same level gives the same set, worked out once
    assert_eq!(derive_ffa_points(&level, &r, HALF), pts);
    let a = ffa_points(&level, &r, HALF);
    assert!(Arc::ptr_eq(&a, &ffa_points(&level, &r, HALF)), "kept, not worked out again");
    assert_eq!(*a, pts);
}

#[test]
fn every_existing_map_gets_a_free_for_all_set_its_players_can_walk_out_of() {
    let d = GameData::embedded();
    let r = &d.rules.spawn_pick.derive;
    for level in [crate::maps::showhome(), crate::maps::harbour_yard::harbour_yard()] {
        let pts = ffa_points(&level, r, HALF);
        assert!(pts.len() >= level.spawns.len().min(16), "{}: {} points", level.name, pts.len());
        let mut check = level.clone();
        check.spawns = pts.to_vec();
        assert_spawns_grounded(&check);
        for s in pts.iter() {
            let st = MoveState::spawn(s.pos, d.movement.jetpack.fuel_s);
            // a derived point faces the middle; it has room to step out on most sides
            let ok = [s.yaw, s.yaw + 1.5708, s.yaw - 1.5708, s.yaw + 3.1416].iter().any(|y| walks(&check, st, *y));
            assert!(ok, "{}: stuck at {s:?}", level.name);
        }
    }
    // Harbour Yard brings its own
    assert_eq!(
        *ffa_points(&crate::maps::harbour_yard::harbour_yard(), r, HALF),
        crate::maps::harbour_yard::ffa_spawns()
    );
}
