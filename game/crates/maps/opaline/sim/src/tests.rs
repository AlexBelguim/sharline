//! OPALINE's tests: the layout (spawns, routes walked with the real controller, every layer change, the size), the
//! movers (clear of the ship, smooth, riders carried), the signature system (the list, the power switch, the tender)
//! and the extraction features and loot spots (on walkable ground, not inside anything).

use crate::maps::test_util::{
    HALF, assert_spawns_grounded, assert_walks_away, inside_solid, jump_then_jet, ride_zipline, run, surface_below,
};
use crate::maps::{design, design_yaw};
use super::data::{OpalineData, PowerMode};
use super::layout::*;
use super::movers::{self, Part};
use super::ship::{self, PowerLog, PowerSwitch, Side, Tender};
use super::{MAP_ID, NAME, build, opaline_art};
use vetf_sim::data::GameData;
use crate::input::{Buttons, InputFrame};
use crate::level::{Level, Team};
use crate::movement::collision::{BrushKind, Look};
use crate::movement::{MoveMode, MoveModifiers, MoveState, step};
use glam::{Vec2, Vec3};

fn level() -> Level {
    build().expect("OPALINE builds")
}

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    design(x, y, z)
}

/// Walks the real controller through `pts` (design x, y and the floor height expected there, NaN for any), steering
/// at each in turn. Panics if it stalls, ends up inside anything, or a floor height is wrong.
fn walk_route(level: &Level, from: Vec3, pts: &[(f32, f32, f32)], name: &str) -> MoveState {
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(from, data.movement.jetpack.fuel_s);
    let dt = 1.0 / 60.0;
    for (i, &(x, y, z)) in pts.iter().enumerate() {
        let (mut best, mut since) = (f32::MAX, 0);
        loop {
            let (dx, dy) = (x - st.pos.x, y + st.pos.z);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 0.3 {
                break;
            }
            if d < best - 0.02 {
                (best, since) = (d, 0);
            } else {
                since += 1;
            }
            assert!(
                since < 150,
                "{name}: stuck on the way to waypoint {i} ({x}, {y}) at ({:.2}, {:.2}, {:.2})",
                st.pos.x,
                -st.pos.z,
                st.pos.y
            );
            let yaw = design_yaw(dy.atan2(dx).to_degrees());
            let input = InputFrame { movement: Vec2::Y, yaw, pitch: 0.0, buttons: Buttons(0), ..Default::default() };
            step(&data, level, &mut st, &input, &mods, dt);
            assert!(
                !inside_solid(level, &st),
                "{name}: inside something at ({:.2}, {:.2}, {:.2})",
                st.pos.x,
                -st.pos.z,
                st.pos.y
            );
        }
        if !z.is_nan() {
            assert!(
                (st.pos.y - z).abs() < 0.3,
                "{name}: at waypoint {i} ({x}, {y}) the floor is {:.2}, not {z}",
                st.pos.y
            );
        }
    }
    st
}

/// The way down a stair tower from `levels[k]` to `levels[k - n]` (from its south landing, where every floor arrives).
fn tower_down(x0: f32, levels: &[f32]) -> Vec<(f32, f32, f32)> {
    let (w, e) = (x0 + 1.55, x0 + 4.45);
    let mut v = vec![];
    for p in levels.windows(2).rev() {
        let (z0, z1) = (p[0], p[1]);
        let zm = (z0 + z1) / 2.0;
        v.extend([(e, 62.2, z1), (e, 68.6, zm), (w, 68.6, zm), (w, 62.2, z0)]);
    }
    v
}

fn tower_up(x0: f32, levels: &[f32]) -> Vec<(f32, f32, f32)> {
    let (w, e) = (x0 + 1.55, x0 + 4.45);
    let mut v = vec![];
    for p in levels.windows(2) {
        let (z0, z1) = (p[0], p[1]);
        let zm = (z0 + z1) / 2.0;
        v.extend([(w, 62.2, z0), (w, 68.6, zm), (e, 68.6, zm), (e, 62.2, z1)]);
    }
    v
}

const N: f32 = f32::NAN;

// ------------------------------------------------------------------------------------------------ the level

#[test]
fn it_builds_by_its_id_and_name() {
    crate::register();
    let l = crate::maps::by_name("OPALINE").expect("by_name builds it");
    assert_eq!(l.name, MAP_ID);
    assert_eq!(NAME, "OPALINE");
    assert!(crate::maps::scripted_at(MAP_ID, &crate::raid_clock::RaidTime::new(600, 60.0)).is_some());
}

#[test]
fn it_is_the_size_the_map_says() {
    // MAP.md: the ship is 264 m by 36 m; the play space adds the sea round it
    assert_eq!(X_FWD - X_AFT, 264.0);
    assert_eq!(Y_N - Y_S, 36.0);
    let l = level();
    let (bx0, by0, bx1, by1) = BOUNDS;
    for b in &l.world.brushes {
        let (x0, x1, y0, y1) = (b.min.x, b.max.x, -b.max.z, -b.min.z);
        assert!(
            x0 >= bx0 - 1.01 && x1 <= bx1 + 1.01 && y0 >= by0 - 1.01 && y1 <= by1 + 1.01,
            "{b:?} leaves the bounds"
        );
        assert!(b.max.y <= CEILING + 1.01 && b.min.y >= KILL_Y - 0.01, "{b:?} too high or low");
    }
    // big, but nothing like a planet: a minute and a half to run the length of it
    assert!((bx1 - bx0) * (by1 - by0) < 20_000.0);
}

#[test]
fn spawns_are_grounded_ten_a_side_and_walk_out() {
    let l = level();
    assert_spawns_grounded(&l);
    let a = l.spawns.iter().filter(|s| s.team == Some(Team::A)).count();
    let b = l.spawns.iter().filter(|s| s.team == Some(Team::B)).count();
    assert!(a >= 10 && b >= 10, "{a} / {b}");
    for s in &l.spawns {
        assert_walks_away(&l, MoveState::spawn(s.pos, 1.6), s.yaw);
        // team A aft on the pool deck, team B forward on the forecastle
        assert_eq!(s.pos.x < 160.0, s.team == Some(Team::A), "{s:?}");
    }
}

#[test]
fn every_drawn_brush_has_a_piece_of_art() {
    let (level, art) = opaline_art();
    let drawn: Vec<_> = level
        .world
        .brushes
        .iter()
        .filter(|b| !(b.kind == BrushKind::PlayerClip && b.look == Look::Invisible))
        .collect();
    assert_eq!(drawn.len(), art.pieces.len(), "every visible brush is tagged once");
    for (b, p) in drawn.iter().zip(&art.pieces) {
        assert_eq!((b.min, b.max, b.look), (p.min, p.max, p.look));
    }
    assert!(art.openings.iter().all(|o| o.min.cmple(o.max).all()));
    assert!(art.rooms.iter().any(|r| r.zone == Zone::Ecr) && art.rooms.iter().any(|r| r.zone == Zone::Theatre));
    for p in &art.pieces {
        assert!(p.min.cmplt(p.max).all(), "an empty piece {p:?}");
    }
}

// ------------------------------------------------------------------------------------------------ routes

#[test]
fn stair_a_takes_you_from_the_aft_sun_deck_down_to_the_dining_room() {
    let l = level();
    let levels = [Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9];
    let mut pts = vec![(65.0, 62.2, Z_L9), (67.5, 62.2, Z_L9)];
    pts.extend(tower_down(66.0, &levels));
    pts.extend([(69.0, 62.0, Z_L3), (69.0, 59.0, Z_L3), (60.0, 55.0, Z_L3), (45.0, 60.0, Z_L3), (41.5, 60.0, Z_L3)]);
    walk_route(&l, at(61.0, 62.0, Z_L9), &pts, "stair A");
}

#[test]
fn stair_b_runs_from_the_pool_deck_to_the_engine_room() {
    let l = level();
    let levels = [Z_L0, Z_L1, Z_L2, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9];
    let mut pts = vec![(109.0, 59.0, Z_L9), (109.0, 62.2, Z_L9)];
    pts.extend(tower_down(106.0, &levels));
    pts.extend([(109.0, 59.5, Z_L0), (115.0, 58.0, Z_L0)]);
    walk_route(&l, at(109.0, 55.0, Z_L9), &pts, "stair B");
}

#[test]
fn stairs_d_and_e_climb_from_the_spine_to_the_pool_deck() {
    let l = level();
    for x0 in [177.0, 204.0] {
        let levels = [Z_L1, Z_L2, Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9];
        let mut pts = vec![(x0 + 3.0, 59.6, Z_L1), (x0 + 3.0, 62.2, Z_L1)];
        pts.extend(tower_up(x0, &levels));
        pts.extend([(x0 + 3.0, 59.0, Z_L9), (x0 + 3.0, 57.5, Z_L9)]);
        walk_route(&l, at(x0 + 3.0, 56.5, Z_L1), &pts, &format!("stair at {x0}"));
    }
}

#[test]
fn the_grand_stair_climbs_from_the_lobby_to_the_rings() {
    let l = level();
    let pts = [
        (147.6, 60.0, Z_L2),
        (141.4, 60.0, Z_L3),
        (139.5, 60.0, Z_L3),
        (139.5, 52.0, Z_L3),
        (141.4, 52.0, Z_L3),
        (148.3, 52.0, Z_L4),
        (148.3, 48.6, Z_L4),
        (160.0, 48.6, Z_L4),
    ];
    walk_route(&l, at(158.0, 58.0, Z_L2), &pts, "grand stair");
}

#[test]
fn the_lobby_opens_onto_the_tender_pontoon() {
    let l = level();
    let p = OpalineData::get().tender.pontoon_y;
    let end = walk_route(&l, at(154.0, 50.0, Z_L2), &[(154.0, 43.0, Z_L2), (154.0, 38.5, Z_L2)], "pontoon");
    assert!(-end.pos.z < p);
}

/// Falling overboard kills (DIRECTION_LOG 58): off either side, and down the port landings past their last step, there is
/// nothing to stand on above the level's kill height (the sea is drawn, not collision).
#[test]
fn falling_overboard_falls_to_the_kill_height() {
    let l = level();
    for (x, y) in [(170.0, 32.0), (170.0, 86.0), (172.0, 82.5), (100.0, 37.0), (310.0, 60.0), (34.0, 60.0)] {
        let from = at(x, y, 1.0);
        let t = l.world.trace_box(from, Vec3::new(from.x, l.kill_y - 1.0, from.z), Vec3::new(0.3, 0.1, 0.3));
        assert!(!t.hit() || t.end.y < l.kill_y + 0.5, "something holds a frame up at ({x}, {y}): {}", t.end.y);
    }
}

#[test]
fn the_spine_runs_from_engine_room_b_past_the_ecr_to_the_stage() {
    let l = level();
    let mut pts = vec![
        (125.0, 57.0, Z_L1),
        (131.2, 57.0, Z_L1),
        (131.2, 60.5, Z_L1),
        (131.0, 64.0, Z_L1),
        (131.2, 57.0, Z_L1),
        (139.0, 56.25, Z_L1),
        (141.2, 56.25, Z_L1),
        (142.0, 55.5, Z_L1),
        (175.0, 55.5, Z_L1),
        (176.8, 56.25, Z_L1),
        (178.0, 57.0, Z_L1),
        (209.0, 57.0, Z_L1),
        (210.8, 56.25, Z_L1),
        (212.0, 55.5, Z_L1),
        (247.0, 55.5, Z_L1),
        (248.8, 56.25, Z_L1),
        (250.0, 57.0, Z_L1),
        (252.0, 57.0, Z_L1),
        (252.0, 60.0, Z_L1),
    ];
    pts.extend(tower_up(249.0, &[Z_L1, Z_STAGE]));
    pts.extend([
        (252.0, 60.0, Z_STAGE),
        (252.0, 50.0, Z_STAGE),
        (247.0, 50.0, Z_STAGE),
        (241.0, 51.2, Z_STAGE),
        (237.0, 51.2, Z_STAGE),
        (233.0, 51.2, N),
        (226.0, 51.2, N),
    ]);
    let end = walk_route(&l, at(115.0, 57.0, Z_L1), &pts, "spine");
    assert!(end.pos.y > Z_L2 && end.pos.y < Z_L3, "on the stalls: {}", end.pos.y);
}

#[test]
fn the_bridge_wing_stairs_come_down_to_the_helipad() {
    let l = level();
    let pts = [
        (263.0, 45.0, Z_L8),
        (263.0, 41.5, Z_L8),
        (269.0, 39.0, Z_L8),
        (284.0, 39.0, Z_PAD),
        (284.7, 40.0, Z_PAD),
        (284.7, 48.5, Z_PAD),
        (284.7, 51.0, Z_PAD),
        (286.0, 56.0, Z_PAD),
    ];
    walk_route(&l, at(264.0, 59.0, Z_L8), &pts, "wing stairs");
}

#[test]
fn the_officers_corridor_runs_from_the_atrium_to_the_bridge() {
    let l = level();
    let pts = [
        (176.0, 62.2, Z_L8),
        (178.5, 62.2, Z_L8),
        (180.0, 62.2, Z_L8),
        (180.0, 59.0, Z_L8),
        (240.0, 59.0, Z_L8),
        (255.0, 59.0, Z_L8),
        (258.0, 59.0, Z_L8),
        (259.0, 64.0, Z_L8),
        (264.0, 64.0, Z_L8),
    ];
    walk_route(&l, at(175.0, 63.0, Z_L8), &pts, "officers' corridor");
}

#[test]
fn the_cabin_deck_runs_from_the_atrium_to_a_balcony() {
    let l = level();
    let pts = [
        (113.0, 48.7, Z_L5),
        (109.0, 49.0, Z_L5),
        (104.75, 50.2, Z_L5),
        (76.8, 50.2, Z_L5),
        (76.8, 48.3, Z_L5),
        (78.3, 47.9, Z_L5),
        (78.3, 44.0, Z_L5),
        (78.3, 42.8, Z_L5),
    ];
    walk_route(&l, at(139.0, 48.6, Z_L5), &pts, "cabin deck");
}

#[test]
fn the_slide_tower_climbs_to_the_top() {
    let l = level();
    let pts = [
        (111.5, 55.0, Z_L9),
        (124.6, 55.0, Z_L9 + 4.0),
        (125.0, 56.2, N),
        (125.0, 63.5, N),
        (125.0, 65.0, Z_L9 + 8.0),
        (112.6, 65.0, Z_SLIDE_TOP),
        (112.6, 63.0, Z_SLIDE_TOP),
        (118.0, 60.0, Z_SLIDE_TOP),
    ];
    walk_route(&l, at(108.0, 52.0, Z_L9), &pts, "slide tower");
}

#[test]
fn the_funnel_stair_climbs_to_the_uplink() {
    let l = level();
    let pts = [
        (84.6, 60.0, Z_L9),
        (85.4, 60.0, Z_L9),
        (99.7, 60.0, Z_UPLINK),
        (101.5, 60.0, Z_UPLINK),
        (104.0, 60.0, Z_UPLINK),
    ];
    walk_route(&l, at(80.0, 60.0, Z_L9), &pts, "funnel");
}

#[test]
fn the_sun_deck_stair_climbs_over_the_lido() {
    let l = level();
    let pts = [(209.5, 43.3, Z_L9), (223.0, 43.3, Z_L10), (230.0, 50.0, Z_L10)];
    walk_route(&l, at(215.0, 46.0, Z_L9), &pts, "sun deck");
}

#[test]
fn the_forecastle_hatch_climbs_to_the_helipad() {
    let l = level();
    let pts = [
        (273.5, 53.0, Z_L3),
        (281.8, 53.0, Z_L4),
        (281.8, 55.0, Z_L4),
        (274.6, 55.0, N),
        (273.0, 55.0, Z_PAD),
        (276.0, 57.0, Z_PAD),
    ];
    walk_route(&l, at(265.0, 52.0, Z_L3), &pts, "hatch");
}

#[test]
fn the_terraces_at_the_stern_step_up_a_jet_at_a_time() {
    let l = level();
    // from each terrace, a jump and a jet forward (east) lands on the next one up
    let floors = [Z_L3, Z_L4, Z_L5, Z_L6, Z_L7, Z_L8, Z_L9];
    for k in 0..6 {
        let x = TERRACE_X[k] + 1.5;
        let ticks =
            run(&l, MoveState::spawn(at(x, 56.0, floors[k]), 1.6), Vec2::Y, design_yaw(0.0), jump_then_jet, 3.0);
        let end = ticks.last().unwrap();
        assert!((end.pos.y - floors[k + 1]).abs() < 0.05, "terrace {k}: ended at {} (x {})", end.pos.y, end.pos.x);
        assert!(ticks.iter().all(|s| !inside_solid(&l, s)));
    }
}

#[test]
fn the_ziplines_run_from_the_slide_tower() {
    let l = level();
    // the Skyline: to the forward sun deck's mast
    let (ticks, off) = ride_zipline(&l, at(123.6, 62.6, Z_SLIDE_TOP), MoveMode::Ground, design_yaw(0.0), None, 40.0);
    let end = ticks[off..].last().unwrap();
    assert!((end.pos.y - Z_L10).abs() < 0.05 && end.pos.x > 225.0, "skyline ended at {}", end.pos);
    // the Plunge: into the Lagoon Pool
    let (ticks, off) = ride_zipline(&l, at(123.6, 57.6, Z_SLIDE_TOP), MoveMode::Ground, design_yaw(0.0), None, 10.0);
    let end = ticks[off..].last().unwrap();
    assert!((end.pos.y - (Z_L9 - POOL_DEPTH)).abs() < 0.05, "plunge ended at {}", end.pos);
}

// ------------------------------------------------------------------------------------------------ the movers

#[test]
fn the_movers_stay_clear_of_the_ship() {
    let l = level();
    let log = PowerLog::default();
    let mut swept: Vec<(Part, Vec3, Vec3)> = vec![];
    let mut t = 0.0;
    while t <= 1500.0 {
        for (i, (part, b)) in movers::parts(&movers::pose(t, &log)).into_iter().enumerate() {
            if part == Part::Sea {
                continue;
            }
            if let Some(s) = swept.get_mut(i) {
                s.1 = s.1.min(b.min);
                s.2 = s.2.max(b.max);
            } else {
                swept.push((part, b.min, b.max));
            }
        }
        t += 0.5;
    }
    for (part, min, max) in &swept {
        let (min, max) = (*min + Vec3::splat(0.02), *max - Vec3::splat(0.02));
        for b in &l.world.brushes {
            let hit = min.cmplt(b.max).all() && b.min.cmplt(max).all();
            assert!(!hit, "{part:?} sweeps through {:?} {:?}..{:?}", b.look, b.min, b.max);
        }
    }
}

#[test]
fn nothing_jumps_from_one_tick_to_the_next() {
    let log = PowerLog::default();
    let dt = 1.0 / 60.0;
    let mut prev = movers::pose(0.0, &log);
    let mut t = dt;
    while t < 1500.0 {
        let p = movers::pose(t, &log);
        for (a, b) in p.lifts.iter().zip(&prev.lifts) {
            assert!((a.0 - b.0).abs() < 0.1, "a lift jumps at {t}");
        }
        assert!((p.stage - prev.stage).abs() < 0.05, "the stage lift jumps at {t}");
        for (a, b) in p.flats.iter().zip(&prev.flats) {
            assert!((a - b).abs() < 0.1, "a flat jumps at {t}");
        }
        for (a, b) in p.props.iter().zip(&prev.props) {
            assert!(Vec2::new(a.0 - b.0, a.1 - b.1).length() < 0.15, "a prop jumps at {t}");
        }
        let sea = |p: &movers::Pose| movers::swim_z(p.tide, p.list_deg, BOUNDS.1);
        assert!((sea(&p) - sea(&prev)).abs() < 0.05, "the sea jumps at {t}");
        prev = p;
        t += dt;
    }
}

#[test]
fn the_lifts_stop_at_the_ring_floors() {
    let l = level();
    let d = OpalineData::get();
    for c in &d.lifts.cars {
        let (x0, y0, x1, y1) = movers::car_rect(c.x, c.north);
        let ring_y = if c.north { y1 + 0.6 } else { y0 - 0.6 };
        for &z in &d.lifts.stops {
            let floor = surface_below(&l, at((x0 + x1) / 2.0, ring_y, z + 1.0));
            assert!((floor - z).abs() < 0.01, "car {} at {z}: the ring beside it is at {floor}", c.id);
        }
    }
}

#[test]
fn a_lift_carries_its_rider_from_the_lobby_to_the_promenade_ring() {
    let l = level();
    let log = PowerLog::default();
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let car = &OpalineData::get().lifts.cars[0];
    let (x0, y0, x1, y1) = movers::car_rect(car.x, car.north);
    let mut st = MoveState::spawn(at((x0 + x1) / 2.0, (y0 + y1) / 2.0, Z_L2), 1.6);
    let dt = 1.0 / 60.0;
    let mut prev = movers::brushes(0.0, &log);
    let mut arrived = None;
    for i in 1..(30.0 / dt) as usize {
        let t = i as f32 * dt - car.offset_s;
        let now = movers::brushes(t, &log);
        let moved = now.iter().zip(&prev).map(|(a, b)| (a.min + a.max - b.min - b.max) / 2.0).collect();
        l.world.set_scripted(now.clone(), moved);
        prev = now;
        // stand still until the car has stopped at L3 with its door open, then walk out onto the ring
        let (z, door) = movers::lift_at(t + car.offset_s);
        let go = arrived.is_some() || ((z - Z_L3).abs() < 1e-3 && door < 0.01);
        if go && arrived.is_none() {
            arrived = Some(i);
        }
        let dir = if car.north { 90.0 } else { 270.0 };
        let input =
            InputFrame { movement: if go { Vec2::Y } else { Vec2::ZERO }, yaw: design_yaw(dir), ..Default::default() };
        step(&data, &l, &mut st, &input, &mods, dt);
        assert!(!inside_solid(&l, &st), "inside something at {} ({t} s)", st.pos);
        if arrived.is_some_and(|a| i > a + 90) {
            break;
        }
    }
    assert!(arrived.is_some(), "the car never stopped at L3");
    assert!((st.pos.y - Z_L3).abs() < 0.05, "ended at {}", st.pos);
    let y = -st.pos.z;
    assert!(if car.north { y > VOID.3 + 0.5 } else { y < VOID.1 - 0.5 }, "still in the car at y {y}");
}

#[test]
fn the_lifts_and_the_show_stop_when_the_power_leaves_hotel() {
    let mut log = PowerLog::default();
    log.push(200.0, PowerMode::Pumps);
    let a = movers::pose(200.0, &log);
    let b = movers::pose(500.0, &log);
    assert_eq!(a.lifts, b.lifts);
    assert_eq!((a.stage, a.flats), (b.stage, b.flats));
    log.push(600.0, PowerMode::Hotel);
    let c = movers::pose(650.0, &log);
    assert_ne!(a.lifts, c.lifts, "back on HOTEL they run again");
    // the props and the sea do not care about the power
    assert_eq!(movers::pose(1000.0, &log).props, movers::pose(1000.0, &PowerLog::default()).props);
}

#[test]
fn the_show_sinks_the_stage_then_raises_it_for_the_finale_and_flies_the_flats() {
    let th = OpalineData::get().theatre;
    let (rest, flats) = movers::theatre_at(th.first_s - 1.0);
    assert_eq!(rest, Z_STAGE);
    assert!(flats.iter().all(|&f| f == movers::FLAT_OUT_Z));
    let (low, _) = movers::theatre_at(th.first_s + 20.0);
    assert!((low - th.lift_low_z).abs() < 1e-3, "{low}");
    let (high, flats) = movers::theatre_at(th.first_s + th.lift_high_at_s + 8.0);
    assert!((high - th.lift_high_z).abs() < 1e-3, "{high}");
    assert!(flats.iter().all(|&f| (f - movers::FLAT_IN_Z).abs() < 1e-3), "{flats:?}");
    let (after, flats) = movers::theatre_at(th.first_s + th.show_s + 1.0);
    assert_eq!(after, Z_STAGE);
    assert!(flats.iter().all(|&f| f == movers::FLAT_OUT_Z));
}

#[test]
fn the_props_slide_to_starboard_at_each_lurch() {
    let d = OpalineData::get();
    for (i, p) in d.sliding_props.iter().enumerate() {
        assert_eq!(movers::prop_at(i, 0.0), p.from, "{}", p.id);
        assert_eq!(movers::prop_at(i, d.list.raid_s), p.to, "{}", p.id);
        assert!(p.to.1 < p.from.1, "{} slides south, to the low side", p.id);
        let after1 = movers::prop_at(i, d.list.lurches[0].at_s + p.slide_s + 0.5);
        let f = (after1.1 - p.from.1) / (p.to.1 - p.from.1);
        assert!((f - p.after_lurch[0]).abs() < 1e-3, "{}: {f}", p.id);
    }
}

#[test]
fn the_sea_rises_on_the_low_side_as_the_list_grows() {
    let log = PowerLog::default();
    let early = movers::pose(0.0, &log);
    let late = movers::pose(1499.0, &log);
    let s = |p: &movers::Pose, y: f32| movers::swim_z(p.tide, p.list_deg, y);
    assert!(s(&late, 35.0) > s(&early, 35.0) + 1.5, "starboard floods");
    assert!(s(&late, 85.0) < s(&early, 85.0), "port rises out of the sea");
}

// ------------------------------------------------------------------------------------------------ the ship

#[test]
fn the_list_follows_the_map_doc() {
    let hotel = PowerLog::default();
    let l = |m: f32| ship::list_deg(m * 60.0, &hotel);
    assert!((l(0.0) - 3.0).abs() < 1e-4);
    assert!((l(25.0) - 8.0).abs() < 0.01, "{}", l(25.0));
    // each lurch adds half a degree in a second and a half
    for z in &OpalineData::get().list.lurches {
        let jump = ship::list_deg(z.at_s + z.over_s, &hotel) - ship::list_deg(z.at_s, &hotel);
        assert!((jump - 0.5).abs() < 0.01, "{jump}");
    }
    // the port boats jam around 13:00
    assert!(!ship::port_boats_jammed(l(12.0)) && ship::port_boats_jammed(l(13.5)), "{} {}", l(12.0), l(13.5));
    // the starboard pontoon goes awash with the second lurch at 15:00
    let p = OpalineData::get().tender;
    assert!(ship::sea_z(899.0, p.pontoon_y, &hotel) < p.starboard_awash_z);
    assert!(ship::sea_z(902.0, p.pontoon_y, &hotel) > p.starboard_awash_z);
    // it only grows
    let mut prev = 0.0;
    for s in 0..1500 {
        let v = ship::list_deg(s as f32, &hotel);
        assert!(v >= prev);
        prev = v;
    }
}

#[test]
fn pumps_halve_the_list_growth_and_it_resets_every_raid() {
    let pumps = PowerLog::new(PowerMode::Pumps);
    assert!((ship::list_deg(1500.0, &pumps) - 6.25).abs() < 0.01, "{}", ship::list_deg(1500.0, &pumps));
    // a raid starts at the start list whatever happened last raid (CANON 55): the list is a pure function of the raid
    // clock and this raid's log
    assert_eq!(ship::list_deg(0.0, &pumps), OpalineData::get().list.start_deg);
    let mut half = PowerLog::default();
    half.push(750.0, PowerMode::Pumps);
    let v = ship::list_deg(1500.0, &half);
    assert!(v > 6.25 && v < 8.0, "{v}");
}

#[test]
fn the_tender_lands_starboard_until_the_pontoon_is_awash() {
    let hotel = PowerLog::default();
    assert!(matches!(ship::tender(100.0, &hotel), Tender::Away { next_s } if next_s == 150.0));
    assert!(
        matches!(ship::tender(160.0, &hotel), Tender::Docked { side: Side::Starboard, leaves_s } if leaves_s == 195.0)
    );
    assert!(matches!(ship::tender(200.0, &hotel), Tender::Leaving { side: Side::Starboard, .. }));
    assert!(matches!(ship::tender(760.0, &hotel), Tender::Docked { side: Side::Starboard, .. }));
    assert!(matches!(ship::tender(1060.0, &hotel), Tender::Docked { side: Side::Port, .. }));
}

#[test]
fn the_power_switch_takes_a_six_second_hold_and_cools_down() {
    let mut sw = PowerSwitch::default();
    assert_eq!(sw.mode(0.0), PowerMode::Hotel);
    let dt = 0.1;
    let hold = |sw: &mut PowerSwitch, from: f32, secs: f32, m: Option<PowerMode>, hurt_at: Option<f32>| {
        // each hold starts with the hand off the lever
        let mut out = sw.step(from - dt, None, false).map(|x| (x, from - dt));
        let mut t = from;
        while t < from + secs {
            if let Some(x) = sw.step(t, m, hurt_at.is_some_and(|h| (t - h).abs() < dt / 2.0)) {
                out = Some((x, t));
            }
            t += dt;
        }
        out
    };
    // five seconds is not enough; letting go resets
    assert_eq!(hold(&mut sw, 10.0, 5.0, Some(PowerMode::Beam), None), None);
    assert_eq!(hold(&mut sw, 15.0, 1.0, None, None), None);
    assert_eq!(hold(&mut sw, 16.0, 2.0, Some(PowerMode::Beam), None), None, "the hold started again");
    // taking a hit lets go
    assert_eq!(hold(&mut sw, 20.0, 9.0, Some(PowerMode::Beam), Some(24.0)), None);
    // six seconds throws it
    let (m, t) = hold(&mut sw, 40.0, 7.0, Some(PowerMode::Beam), None).expect("thrown");
    assert_eq!(m, PowerMode::Beam);
    assert!((t - 46.0).abs() < 0.15, "{t}");
    assert!(!sw.ready(t + 10.0) && sw.ready(t + 45.0));
    // inside the cooldown nothing throws; after it, PUMPS does
    assert_eq!(hold(&mut sw, 50.0, 30.0, Some(PowerMode::Pumps), None), None);
    assert!(hold(&mut sw, 100.0, 7.0, Some(PowerMode::Pumps), None).is_some());
    assert_eq!(sw.log.changes.len(), 2);
    let e = sw.effects(110.0);
    assert!(e.pumps && !e.hotel_clock && !e.funnel_uplink);
    assert!(OpalineData::get().effects(PowerMode::Beam).funnel_uplink);
    // the HOTEL clock ran only while on HOTEL
    assert!((sw.log.hotel_secs(200.0) - t).abs() < 0.15);
}

#[test]
fn the_vault_opens_on_the_hotel_clock() {
    let v = &OpalineData::get().vault;
    assert_eq!(ship::vault(v.opens_at_s[0] - 5.0), (false, true));
    assert_eq!(ship::vault(v.opens_at_s[0] + 5.0), (true, false));
    assert_eq!(ship::vault(v.opens_at_s[0] + v.open_s + 1.0), (false, false));
    let mut log = PowerLog::default();
    log.push(100.0, PowerMode::Beam);
    assert!(!ship::now(v.opens_at_s[0] + 5.0, &log).vault_open, "off HOTEL the time lock waits");
}

// ------------------------------------------------------------------------------------------------ features, loot

fn on_floor(l: &Level, bad: &mut Vec<String>, what: &str, (x, y, z): (f32, f32, f32)) {
    let floor = surface_below(l, at(x, y, z + 0.5));
    if (floor - z).abs() >= 0.05 {
        bad.push(format!("{what} at ({x}, {y}, {z}): the floor is {floor}"));
    }
    let c = at(x, y, z) + Vec3::Y * (HALF.y + 0.02);
    if !l.world.box_free(c, HALF) {
        bad.push(format!("{what} at ({x}, {y}, {z}) is inside something"));
    }
}

#[test]
fn the_extraction_features_stand_on_walkable_floors() {
    let l = level();
    let d = OpalineData::get();
    let mut bad = vec![];
    for p in &d.insertion {
        for &pod in &p.pods {
            on_floor(&l, &mut bad, &format!("pod {}", p.id), pod);
        }
    }
    for x in &d.extracts {
        on_floor(&l, &mut bad, &format!("extract {}", x.id), x.at);
    }
    for s in &d.boss.spawns {
        on_floor(&l, &mut bad, "boss spawn", s.at);
    }
    for &p in &d.boss.patrol {
        on_floor(&l, &mut bad, "boss patrol stop", p);
    }
    for m in &d.machines {
        if m.kind == "lookout" {
            let (x, y, z) = m.home;
            if !l.world.box_free(at(x, y, z), Vec3::splat(0.5)) {
                bad.push(format!("lookout {} home inside something", m.id));
            }
        } else {
            on_floor(&l, &mut bad, &format!("machines {}", m.id), m.home);
        }
    }
    for &t in &d.turrets {
        on_floor(&l, &mut bad, "turret", t);
    }
    assert!(
        bad.is_empty(),
        "{}",
        bad.join(
            "
"
        )
    );
}

/// The container ids this map uses (from `val_etf::harbour::containers::CONTAINERS`, design/systems/CONTAINERS.md).
const CONTAINER_IDS: [&str; 12] = [
    "pursers_safe",
    "luggage_trolley",
    "cash_cart",
    "locker",
    "filing_cabinet",
    "med_case",
    "duffel",
    "backpack",
    "cooler",
    "supply_crate",
    "gang_box",
    "weapon_case",
];

#[test]
fn every_loot_spot_sits_on_a_floor_or_a_surface_and_none_is_inside_a_brush() {
    // read by the game's own reader
    let doc = crate::build_mode::Placements::from_ron(include_str!("../../../../../assets/maps/opaline/loot.ron"))
        .expect("loot.ron is a Placements doc");
    assert_eq!(doc.map_id, MAP_ID);
    let l = level();
    let mut seen = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in &doc.loot_spots {
        assert!(seen.insert(&s.id), "{} twice", s.id);
        let [x, y, z] = s.position.map(|v| v as f32);
        let floor = surface_below(&l, at(x, y, z + 0.3));
        if (floor - z).abs() >= 0.05 {
            bad.push(format!("{} at ({x}, {y}, {z}): the surface is {floor}", s.id));
        }
        // a container's footprint (or a loose item's) is clear of anything solid just above its floor
        let half = if s.loot_table.is_empty() { Vec3::new(0.3, 0.3, 0.3) } else { Vec3::new(0.12, 0.1, 0.12) };
        if !l.world.box_free(at(x, y, z) + Vec3::Y * (half.y + 0.02), half) {
            bad.push(format!("{} at ({x}, {y}, {z}) is inside something", s.id));
        }
        for c in s.choices.keys() {
            assert!(c == "none" || CONTAINER_IDS.contains(&c.as_str()), "{}: no container {c}", s.id);
        }
        if let Some(g) = &s.group {
            assert!(doc.loot_groups.iter().any(|gr| &gr.id == g), "{}: no group {g}", s.id);
        }
    }
    assert!(
        bad.is_empty(),
        "{}",
        bad.join(
            "
"
        )
    );
    for g in &doc.loot_groups {
        let members = doc.loot_spots.iter().filter(|s| s.group.as_ref() == Some(&g.id)).count() as u32;
        assert!(g.min <= g.max && g.max <= members, "group {} picks {}..={} of {members}", g.id, g.min, g.max);
    }
    assert!(doc.loot_spots.len() >= 40, "{}", doc.loot_spots.len());
}

/// The fill (cover and furniture, in the builder's blockout format): every piece is one the layout can build, its id
/// is unique, its paint is the builder's, and it stands on something (a floor, the stalls' rake).
#[test]
fn the_fill_stands_on_the_decks_and_is_the_builders_format() {
    let d = OpalineData::get();
    let l = level();
    let paints = [
        "grey", "white", "dark", "concrete", "brick", "wood", "metal", "sheet", "sand", "sage", "teal", "coral",
        "accent",
    ];
    let mut ids = std::collections::HashSet::new();
    let mut bad = vec![];
    assert!(d.fill.len() >= 100, "{} fill pieces", d.fill.len());
    for p in &d.fill {
        if let Err(e) = p.validate() {
            bad.push(format!("{e:?}"));
        }
        if !ids.insert(p.id.clone()) {
            bad.push(format!("{}: the id is used twice", p.id));
        }
        if !paints.contains(&p.paint.as_str()) {
            bad.push(format!("{}: paint {} is not the builder's", p.id, p.paint));
        }
        let (r, z0, _) = match fill_box(p) {
            Ok(b) => b,
            Err(e) => {
                bad.push(e);
                continue;
            }
        };
        // something solid just under its bottom, near its middle
        let (cx, cy) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
        let mut found = false;
        for (dx, dy) in [(-0.45, 0.0), (0.45, 0.0), (0.0, -0.45), (0.0, 0.45)] {
            let (x, y) = (cx + dx * (r.x1 - r.x0), cy + dy * (r.y1 - r.y0));
            if !l.world.box_free(at(x, y, z0 - 0.05), Vec3::splat(0.01)) {
                found = true;
            }
        }
        if !found {
            bad.push(format!("{} at ({cx:.1}, {cy:.1}, {z0:.2}) stands on nothing", p.id));
        }
    }
    assert!(
        bad.is_empty(),
        "{} bad fill pieces:
{}",
        bad.len(),
        bad.join(
            "
"
        )
    );
}

/// Every extract can be walked to from every drop pod (the bots' walk grid over the whole ship, the movers at the
/// raid's start: stairs, ramps, doors; no jets, no ziplines, no swimming).
#[test]
fn every_extract_can_be_walked_to_from_every_drop_pod() {
    use crate::ai::nav::WalkGrid;
    let d = OpalineData::get();
    let l = level();
    let mut spec = crate::bot::BotTuning::embedded().nav;
    spec.max_cells = 4_000_000;
    spec.max_reach_m = 0.0;
    spec.path_budget = 4_000_000;
    let pods: Vec<(String, Vec3)> = d
        .insertion
        .iter()
        .flat_map(|i| i.pods.iter().enumerate().map(move |(k, p)| (format!("{}_{}", i.id, k + 1), at(p.0, p.1, p.2))))
        .collect();
    let seeds: Vec<Vec3> = pods.iter().map(|p| p.1).collect();
    let grid = WalkGrid::build(&l.world, &seeds, &spec, l.kill_y);
    let mut bad = vec![];
    for e in &d.extracts {
        // the nearest walkable ground to the extract's middle (the helipad's receiver ring stands on its centre)
        let Some(cell) = grid.cell_at(at(e.at.0, e.at.1, e.at.2), 8) else {
            bad.push(format!("{} has no walkable ground within 4 m", e.id));
            continue;
        };
        let goal = grid.point(cell);
        for (id, pod) in &pods {
            if grid.cell_at(*pod, 4).is_none() {
                bad.push(format!("pod {id} has no walkable ground"));
                continue;
            }
            if grid.path(*pod, goal).is_none() {
                bad.push(format!("no walk from pod {id} to {}", e.id));
            }
        }
    }
    assert!(bad.is_empty(), "{} cells; {}", grid.len(), bad.join("; "));
}

/// The raid markers: every pod a spawn for the extraction mode, every extract a marker where `opaline.ron` puts it.
#[test]
fn the_raid_markers_hold_every_pod_and_extract() {
    let d = OpalineData::get();
    let p = super::raid::placements();
    let pods: usize = d.insertion.iter().map(|i| i.pods.len()).sum();
    assert_eq!(p.spawns.len(), pods);
    assert!(p.spawns.iter().all(|s| s.mode == "extraction"));
    assert_eq!(p.extracts.len(), 4);
    for e in &d.extracts {
        let m = p.extracts.iter().find(|m| m.id == e.id).expect("every extract");
        assert!((m.position[0] - e.at.0 as f64).abs() < 1e-3 && (m.position[2] - e.at.2 as f64).abs() < 1e-3);
    }
}

/// Writes the collision's tagged pieces for the blockout picture (`blockout.csv` in the folder `OPALINE_BLOCKOUT`
/// names): role, look, design-frame box.
#[test]
#[ignore = "OPALINE_BLOCKOUT=<folder> cargo test -p vetf_sim export_opaline_blockout -- --ignored"]
fn export_opaline_blockout() {
    let dir = std::path::PathBuf::from(std::env::var("OPALINE_BLOCKOUT").expect("OPALINE_BLOCKOUT=<folder>"));
    let (_, art) = opaline_art();
    let mut out = String::from("role,x0,y0,z0,x1,y1,z1,ramp\n");
    for p in &art.pieces {
        // Bevy (x, z, -y) back to design
        let (a, b) = (p.min, p.max);
        out += &format!(
            "{:?},{},{},{},{},{},{},{}\n",
            p.role,
            a.x,
            -b.z,
            a.y,
            b.x,
            -a.z,
            b.y,
            p.ramp.map(|r| format!("{:.0}:{:.0}", r.x, -r.z)).unwrap_or_default()
        );
    }
    std::fs::write(dir.join("blockout.csv"), out).unwrap();
}
