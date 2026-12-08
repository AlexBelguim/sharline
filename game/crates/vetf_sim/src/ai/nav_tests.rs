//! The walk grid: links stop at walls and ledges, steps and layers work, paths go round, cover hides.

use super::arena::yard;
use super::nav::{CoverQuery, NavSpec, WalkGrid};
use crate::bot::BotTuning;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use glam::Vec3;

fn spec() -> NavSpec {
    BotTuning::embedded().nav
}

fn solid(w: &mut CollisionWorld, min: [f32; 3], max: [f32; 3]) {
    w.push(Brush::cuboid(Vec3::from(min), Vec3::from(max), BrushKind::Solid));
}

/// A 20 x 20 m floor with a wall across the middle that leaves a gap at one end.
fn walled() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    solid(&mut w, [-10.0, -1.0, -10.0], [10.0, 0.0, 10.0]);
    solid(&mut w, [-0.3, 0.0, -10.0], [0.3, 3.0, 7.0]);
    w.build_index();
    w
}

fn walk_len(from: Vec3, path: &[Vec3]) -> f32 {
    WalkGrid::length(from, path)
}

#[test]
fn the_fill_covers_the_floor_and_stops_at_its_edge() {
    let w = walled();
    let g = WalkGrid::build(&w, &[Vec3::new(-5.0, 0.0, 0.0)], &spec(), -5.0);
    // 20 x 20 m at 0.5 m cells is 1600 columns; the wall and the body's width at the edges take some.
    assert!(g.len() > 1100 && g.len() < 1600, "cells: {}", g.len());
    assert!(g.cell_at(Vec3::new(5.0, 0.0, 0.0), 0).is_some(), "the far side is reached through the gap");
    assert!(g.cell_at(Vec3::new(0.0, 0.0, 0.0), 0).is_none(), "nothing inside the wall");
    assert!(g.cell_at(Vec3::new(14.0, 0.0, 0.0), 2).is_none(), "nothing off the floor");
}

#[test]
fn a_path_goes_round_the_wall() {
    let w = walled();
    let g = WalkGrid::build(&w, &[Vec3::new(-5.0, 0.0, 0.0)], &spec(), -5.0);
    let (a, b) = (Vec3::new(-5.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
    let path = g.path(a, b).expect("a way round");
    let len = walk_len(a, &path);
    // Straight is 10 m; round the gap at z = 7..10 it is about 5 + 8.5 + 8.5 + 5.
    assert!(len > 18.0 && len < 30.0, "length {len}: {path:?}");
    // No leg of it goes through the wall.
    let mut at = a;
    for p in &path {
        assert!(w.line_of_sight(at + Vec3::Y * 0.5, *p + Vec3::Y * 0.5), "{at} -> {p} crosses the wall");
        at = *p;
    }
    assert!(path.len() <= 6, "corners only: {path:?}");
    assert!(path.last().expect("a goal").distance(b) < 0.8);
}

#[test]
fn a_ledge_is_no_link_but_stairs_are() {
    let mut w = CollisionWorld::default();
    solid(&mut w, [-10.0, -1.0, -10.0], [10.0, 0.0, 10.0]);
    // A platform 1.8 m up along the east side, and stairs of 0.3 m steps up to it at z = 0..2.
    solid(&mut w, [4.0, 0.0, -10.0], [10.0, 1.8, 10.0]);
    for k in 0..5 {
        let x = 1.0 + 0.6 * k as f32;
        solid(&mut w, [x, 0.0, 0.0], [4.0, 0.3 * (k + 1) as f32, 2.0]);
    }
    w.build_index();
    let g = WalkGrid::build(&w, &[Vec3::new(-5.0, 0.0, -5.0)], &spec(), -5.0);
    let top = Vec3::new(7.0, 1.8, -6.0);
    assert!(g.cell_at(top, 0).is_some_and(|c| (g.point(c).y - 1.8).abs() < 0.1), "the platform is reached");
    let from = Vec3::new(2.0, 0.0, -6.0);
    let path = g.path(from, top).expect("up the stairs");
    // The straight way is 5 m and a wall 1.8 m high; the stairs are 6 m north.
    assert!(walk_len(from, &path) > 10.0, "it takes the stairs: {path:?}");
    assert!(path.iter().any(|p| p.z > -0.5 && p.y > 0.2 && p.y < 1.7), "a waypoint on the stairs: {path:?}");
}

#[test]
fn a_floor_under_a_floor_is_two_layers() {
    let mut w = CollisionWorld::default();
    solid(&mut w, [-10.0, -1.0, -10.0], [10.0, 0.0, 10.0]);
    // A deck 3 m up over the west half, a ramp of steps up to it from the east.
    solid(&mut w, [-10.0, 3.0, -4.0], [0.0, 3.3, 4.0]);
    for k in 0..11 {
        let x = 0.0 + 0.6 * k as f32;
        solid(&mut w, [x, 0.0, -1.0], [x + 0.6, 3.3 - 0.3 * (k + 1) as f32, 1.0]);
    }
    w.build_index();
    let g = WalkGrid::build(&w, &[Vec3::new(8.0, 0.0, 6.0)], &spec(), -5.0);
    let under = g.cell_at(Vec3::new(-5.0, 0.0, 0.0), 0).map(|c| g.point(c).y);
    let over = g.cell_at(Vec3::new(-5.0, 3.3, 0.0), 0).map(|c| g.point(c).y);
    assert!(under.is_some_and(|y| y.abs() < 0.1), "the floor under the deck: {under:?}");
    assert!(over.is_some_and(|y| (y - 3.3).abs() < 0.1), "the deck: {over:?}");
}

#[test]
fn cover_hides_from_the_threat_and_has_a_peek() {
    let level = yard();
    let seeds: Vec<Vec3> = level.spawns.iter().map(|s| s.pos).collect();
    let g = WalkGrid::build(&level.world, &seeds, &spec(), -5.0);
    let w = &level.world;
    // Standing west of the middle crate (x -2..2, z -2..2), shot at from the east.
    let from = Vec3::new(-6.0, 0.0, 4.0);
    let threat = Vec3::new(18.0, 1.5, 0.0);
    let mut rays = 0;
    let mut sight = |a: Vec3, b: Vec3| {
        rays += 1;
        w.line_of_sight(a, b)
    };
    let q = CoverQuery {
        from,
        threat,
        radius_m: 14.0,
        max_rays: 80,
        stand_h: 1.2,
        crouch_h: 0.75,
        taken: &[],
        apart_m: 2.5,
        min_threat_m: 5.0,
        margin_m: 0.45,
        peek_m: 1.5,
    };
    let spot = g.find_cover(&q, &mut sight).expect("the crate is cover");
    let h = if spot.low { 0.75 } else { 1.2 };
    assert!(!w.line_of_sight(threat, spot.pos + Vec3::Y * h), "hidden at {spot:?}");
    assert!(spot.walk_m < 14.0);
    let peek = spot.peek.expect("a way to peek");
    assert!(w.line_of_sight(threat, peek + Vec3::Y * 1.2), "the peek sees the threat");
    assert!(peek.distance(spot.pos) <= 1.5 * 1.5);
    // A body's width to either side is hidden too.
    let to = threat - spot.pos;
    let side = Vec3::new(-to.z, 0.0, to.x).normalize() * 0.45;
    for off in [side, -side] {
        assert!(!w.line_of_sight(threat, spot.pos + off + Vec3::Y * h), "hidden with a margin at {spot:?}");
    }
    assert!(rays <= 80 + 40, "within the ray budget: {rays}");
    // A squadmate's cover is left alone.
    let taken = [spot.pos];
    let other = g.find_cover(&CoverQuery { taken: &taken, ..q }, &mut |a, b| w.line_of_sight(a, b));
    assert!(other.is_none_or(|o| o.pos.distance(spot.pos) >= 2.5), "{other:?}");
}

#[test]
fn hiding_places_are_out_of_sight_and_apart() {
    let level = yard();
    let seeds: Vec<Vec3> = level.spawns.iter().map(|s| s.pos).collect();
    let g = WalkGrid::build(&level.world, &seeds, &spec(), -5.0);
    let w = &level.world;
    let eye = Vec3::new(-12.0, 1.6, 0.0);
    let spots = g.hiding_spots(Vec3::new(0.0, 0.0, 4.0), eye, 16.0, 4, 5.0, 80, &mut |a, b| w.line_of_sight(a, b));
    assert!(!spots.is_empty(), "the crate hides something");
    for (i, s) in spots.iter().enumerate() {
        assert!(!w.line_of_sight(eye, *s + Vec3::Y * 1.2), "{s} is in sight");
        assert!(spots[..i].iter().all(|o| o.distance(*s) >= 5.0));
    }
}

/// The grid of a real map: how big, how long to build, how long a path takes.
#[test]
#[ignore = "prints the walk grid's size and cost on Harbour Yard; run with --ignored --nocapture"]
fn harbour_yard_grid() {
    let level = crate::maps::by_name("harbour_yard").expect("the map");
    let seeds: Vec<Vec3> = level.spawns.iter().map(|s| s.pos).collect();
    let t0 = std::time::Instant::now();
    let g = WalkGrid::build(&level.world, &seeds, &spec(), level.kill_y);
    let built = t0.elapsed();
    println!("harbour_yard: {} cells from {} spawns in {:.2} s", g.len(), seeds.len(), built.as_secs_f32());
    let mut rng = crate::rng::SplitMix::from_parts(&[5]);
    let t1 = std::time::Instant::now();
    let (mut found, mut total) = (0, 0.0);
    for _ in 0..200 {
        let a = g.point(g.random_cell(&mut rng).expect("cells"));
        let b = g.point(g.random_cell(&mut rng).expect("cells"));
        if let Some(p) = g.path(a, b) {
            found += 1;
            total += WalkGrid::length(a, &p);
        }
    }
    let per = t1.elapsed().as_secs_f32() / 200.0 * 1000.0;
    println!("200 random paths: {found} found, mean {:.0} m, {per:.2} ms each", total / found.max(1) as f32);
    assert!(g.len() > 1000);
    assert!(found >= 150, "most of the map is one piece: {found}");
}
