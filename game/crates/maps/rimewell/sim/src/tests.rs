//! RIMEWELL's tests: the layout with the real controller, the whiteout, station power, thin ice and the features.

use super::data::{Breaker, Data};
use super::layout::{self, Role};
use super::power::{PowerLog, Target, X4, turret_engages};
use super::weather::{self, Phase};
use super::*;
use crate::input::Buttons;
use crate::maps::design_yaw;
use crate::maps::test_util::{
    assert_spawns_grounded, assert_walks_away, inside_solid, jump_then_jet, ride_zipline, run, surface_below,
};
use crate::movement::{MoveMode, MoveState};
use glam::Vec2;
use std::sync::OnceLock;
use vetf_sim::data::GameData;

fn level() -> &'static Level {
    static L: OnceLock<Level> = OnceLock::new();
    L.get_or_init(|| build().expect("RIMEWELL builds"))
}

fn feet(x: f32, y: f32, z: f32) -> Vec3 {
    design(x, y, z)
}

/// The yaw that faces from `a` toward `b` (Bevy points).
fn yaw_to(a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    (-d.x).atan2(-d.z)
}

/// Runs the real controller from `start` through `points` (design x, y), steering toward each in turn with `held`
/// buttons; every point must be reached within 1.2 m in the time allowed. Returns the final state.
fn follow(name: &str, start: Vec3, points: &[(f32, f32)], held: u16) -> MoveState {
    let l = level();
    let data = GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(start, data.movement.jetpack.fuel_s);
    let dt = 1.0 / 60.0;
    for (k, &(x, y)) in points.iter().enumerate() {
        let target = design(x, y, 0.0);
        let mut t = 0.0;
        loop {
            let flat = Vec2::new(target.x - st.pos.x, target.z - st.pos.z);
            if flat.length() < 1.2 {
                break;
            }
            assert!(
                t < 60.0,
                "{name}: stuck before point {k} ({x}, {y}) at {} (design {:?})",
                st.pos,
                (st.pos.x, -st.pos.z, st.pos.y)
            );
            let yaw = (-flat.x).atan2(-flat.y);
            let input = crate::input::InputFrame {
                movement: Vec2::Y,
                yaw,
                pitch: 0.0,
                buttons: Buttons(held),
                ..Default::default()
            };
            crate::movement::step(&data, l, &mut st, &input, &mods, dt);
            assert!(!inside_solid(l, &st), "{name}: inside something at {}", st.pos);
            t += dt;
        }
    }
    st
}

fn z(st: &MoveState) -> f32 {
    st.pos.y
}

// ---------------------------------------------------------------------------------------------- the layout

#[test]
fn it_is_built_by_name_and_fits_its_stated_size() {
    crate::register();
    let l = crate::maps::by_name(MAP_ID).expect("by name");
    assert_eq!(l.name, MAP_ID);
    let (x0, y0, x1, y1) = ground::BOUNDS;
    assert_eq!(((x1 - x0) as i32, (y1 - y0) as i32), (960, 800), "MAP.md 4: 960 x 800 m");
    // the field covers the bounds
    let hf = ground::field();
    let (lo, hi) = hf.bounds();
    assert!(lo.x <= x0 && hi.x >= x1 && -hi.z <= y0 && -lo.z >= y1, "{lo} {hi}");
    let (_, art) = build_art();
    for p in &art.pieces {
        let (a, b) = (p.min, p.max);
        let (dx0, dx1, dy0, dy1) = (a.x, b.x, -b.z, -a.z);
        assert!(dx0 >= x0 && dx1 <= x1 && dy0 >= y0 && dy1 <= y1, "{:?} leaves the map: {a} {b}", p.role);
        assert!(a.y >= -1.5 && b.y <= 48.0, "{:?} out of the height range: {a} {b}", p.role);
    }
}

#[test]
fn every_drawn_brush_has_a_piece_of_art() {
    let (level, art) = build_art();
    let drawn: Vec<_> =
        level.world.brushes.iter().filter(|b| b.look != crate::movement::collision::Look::Invisible).collect();
    assert_eq!(drawn.len(), art.pieces.len(), "every visible brush is tagged once");
    for (b, p) in drawn.iter().zip(&art.pieces) {
        assert_eq!((b.min, b.max, b.look), (p.min, p.max, p.look));
    }
    assert!(art.openings.iter().all(|o| o.min.cmplt(o.max).all()));
    assert!(art.pieces.len() > 300, "{}", art.pieces.len());
}

#[test]
fn spawns_are_grounded_ten_a_side_and_walk_away() {
    let l = level();
    assert_spawns_grounded(l);
    let a = l.spawns.iter().filter(|s| s.team == Some(Team::A)).count();
    let b = l.spawns.iter().filter(|s| s.team == Some(Team::B)).count();
    assert!(a >= 10 && b >= 10, "{a} / {b}");
    for s in &l.spawns {
        assert_walks_away(l, MoveState::spawn(s.pos, 1.6), s.yaw);
    }
}

#[test]
fn the_map_has_its_places() {
    let l = level();
    // the shelf, the sea ice, the ridge's crest, the knoll's top
    assert!((surface_below(l, feet(480.0, 300.0, 40.0)) - 12.0).abs() < 1.5);
    assert!((surface_below(l, feet(480.0, 760.0, 40.0)) - 0.0).abs() < 0.01);
    assert!((surface_below(l, feet(150.0, 10.0, 55.0)) - 44.0).abs() < 0.5);
    assert!((surface_below(l, feet(585.0, 135.0 + 15.0, 50.0)) - 32.0).abs() < 0.01);
    // the drill floor, the monkey board, the derrick's crown is the highest thing (MAP.md: 48)
    assert!((surface_below(l, feet(472.0, 430.0, 20.0)) - layout::DRILL_FLOOR).abs() < 0.01);
    assert!((surface_below(l, feet(495.0, 432.0, 40.0)) - layout::MONKEY_Z).abs() < 0.01);
    // the cliff is 12 m
    let cy = ground::cliff_y(480.0);
    assert!((ground::height(480.0, cy - 4.0) - ground::height(480.0, cy + 4.0)) > 10.5);
}

// ---------------------------------------------------------------------------------------------- routes

#[test]
fn route_sea_ice_up_the_cut_into_the_drill_house() {
    // the pier's head, up the Cut between its banks and its walls, through the Shore Gate, along the Ship Road and
    // the worn path to the yard, up the drill house's north stair
    let end = follow(
        "the Cut",
        feet(300.0, 676.0, 0.0),
        &[
            (288.0, 646.0),
            (284.0, 602.0),
            (285.0, 578.0),
            (296.0, 566.0),
            (300.0, 470.0),
            (440.0, 462.0),
            (466.5, 462.0),
            (466.5, 448.0),
        ],
        0,
    );
    assert!((z(&end) - layout::DRILL_FLOOR).abs() < 0.05, "{}", end.pos);
}

#[test]
fn route_up_the_outside_stair_through_the_loft_and_down_into_the_barn() {
    // STORY_LAYOUT 6.2: the crew's stair on the west wall, the loft door, the catwalk, the crew room, the
    // dispatcher's office, the gallery, the loft's own stair down into the hall
    let up = follow("the loft", feet(573.6, 286.0, ground::height(573.6, 286.0)), &[(573.6, 305.3), (577.0, 305.3)], 0);
    assert!((z(&up) - layout::CATWALK_Z).abs() < 0.1, "{}", up.pos);
    let office =
        follow("the loft's rooms", up.pos, &[(583.0, 305.3), (587.5, 304.7), (591.7, 304.7), (591.7, 310.9)], 0);
    assert!((z(&office) - layout::CATWALK_Z).abs() < 0.1, "{}", office.pos);
    let down = follow("the loft's stair", office.pos, &[(596.5, 310.9), (596.5, 322.0)], 0);
    assert!((z(&down) - layout::BARN_FLOOR).abs() < 0.1, "{}", down.pos);
}

#[test]
fn route_down_the_trench_into_the_old_hatch() {
    // STORY_LAYOUT 7 (18): from the lee side of the Drift Line's bank, down the dug trench, through the door
    let st = follow(
        "the old hatch",
        feet(505.0, 296.0, ground::height(505.0, 296.0)),
        &[(505.0, 288.0), (505.0, 283.5), (503.0, 284.5)],
        0,
    );
    assert!((z(&st) - layout::OLD_HUT_FLOOR).abs() < 0.1, "{}", st.pos);
    // and the hut is buried: the bank stands over a head's height either side of it
    for x in [497.0, 513.0] {
        assert!(ground::height(x, 283.4) > ground::SHELF + 1.4, "{}", ground::height(x, 283.4));
    }
}

#[test]
fn the_cut_is_a_road_grade_all_the_way() {
    // 12 m over 65 m: no step a snowcat could not take, and the trench's floor is below the shelf at the rim
    let t = Data::embedded().terrain;
    let cut = t.ways.iter().find(|w| w.id == "cut").expect("the Cut");
    let mut last = f32::NAN;
    let mut s = 0.0;
    let (_, _, len) = ground::along(&cut.line, 0.0, 0.0);
    while s <= len {
        let (mut left, mut at) = (s, cut.line[0]);
        for w in cut.line.windows(2) {
            let l = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
            if left <= l {
                at = (w[0].0 + (w[1].0 - w[0].0) * left / l, w[0].1 + (w[1].1 - w[0].1) * left / l);
                break;
            }
            left -= l;
        }
        let h = ground::height(at.0, at.1);
        if !last.is_nan() {
            assert!((h - last).abs() < 0.9, "a step of {:.2} m at {at:?}", h - last);
        }
        last = h;
        s += 2.0;
    }
    assert!(last.abs() < 0.5, "the Cut ends on the sea ice: {last}");
    let at_rim = ground::height(284.0, 598.0);
    assert!((6.0..10.0).contains(&at_rim), "the trench at the rim: {at_rim}");
}

#[test]
fn route_up_the_gully_from_the_sea_ice() {
    // the crevasse's floor runs out through the cliff: from the sea ice in to the 6 m floor
    let end = follow("the Gully", feet(131.0, 646.0, 0.0), &[(131.0, 604.0), (130.0, 588.0), (127.5, 556.0)], 0);
    assert!((z(&end) - ground::CREVASSE_FLOOR).abs() < 0.6, "{}", end.pos);
}

#[test]
fn the_east_slump_is_down_at_a_run_and_up_by_three_jets() {
    let t = Data::embedded().terrain;
    let x = (t.slump.x0 + t.slump.x1) / 2.0;
    let rim = ground::rim_y(&t, x);
    // down at a run: off the rim over the blocks to the sea ice
    let end =
        follow("the slump down", feet(x, rim - 8.0, ground::height(x, rim - 8.0)), &[(x, rim + 34.0)], Buttons::SPRINT);
    assert!(z(&end).abs() < 0.05, "{}", end.pos);
    // up: no walking it (each block is a wall), three jets
    let south = design_yaw(270.0);
    let run: f32 = t.slump.steps.iter().map(|s| s.1).sum();
    let s1 = jet_climb(feet(x, rim + run + 2.5, 0.0), south, 2.5);
    assert!((z(&s1) - t.slump.steps[1].0).abs() < 0.3, "onto the first block: {}", s1.pos);
    let s2 = jet_climb(s1.pos, south, 3.0);
    assert!((z(&s2) - t.slump.steps[0].0).abs() < 0.3, "onto the second block: {}", s2.pos);
    let s3 = jet_climb(s2.pos, south, 3.0);
    assert!(z(&s3) > 11.0, "onto the shelf: {}", s3.pos);
}

#[test]
fn the_drift_ramps_are_gone_and_the_cliff_stands_between_the_ways() {
    // where the West and East Drift ramps were, the cliff is a cliff again (the East Drift is the slump's blocks)
    for (x, y) in [(150.0, 615.0), (200.0, 612.0), (640.0, 612.0), (690.0, 615.0), (450.0, 612.0)] {
        assert!(ground::height(x, y) < 0.5, "({x}, {y}) is {}", ground::height(x, y));
    }
    // the rim's lip: 1.5 m of cornice at the edge, none at the lift's apron
    let t = Data::embedded().terrain;
    let lip =
        ground::height(450.0, ground::rim_y(&t, 450.0) - 2.0) - ground::height(450.0, ground::rim_y(&t, 450.0) - 14.0);
    assert!((1.0..2.0).contains(&lip), "the lip at x 450: {lip}");
    assert!((ground::height(353.0, 580.0) - ground::SHELF).abs() < 0.01);
}

#[test]
fn route_stilts_stair_into_dorm_a_through_the_tube_to_dorm_b() {
    let end = follow(
        "stilts",
        feet(351.8, 566.0, 12.0),
        &[(351.8, 553.0), (362.0, 552.0), (392.0, 552.0), (400.0, 552.0)],
        0,
    );
    assert!((z(&end) - layout::MODULE_FLOOR.1).abs() < 0.05, "{}", end.pos);
    // and round the ring: Dorm B, the tube to the Lab, the Lab's stair down
    let end =
        follow("ring", end.pos, &[(414.5, 552.0), (432.0, 552.0), (432.0, 530.0), (432.0, 517.0), (443.0, 516.8)], 0);
    assert!((z(&end) - 12.0).abs() < 0.3, "{}", end.pos);
}

#[test]
fn route_power_plant_east_door_to_the_breaker() {
    let pts = [(266.6, 330.5), (266.6, 328.6), (237.5, 328.8), (234.0, 329.3), (227.2, 331.5)];
    let end = follow("power plant", feet(276.0, 330.5, 12.0), &pts, 0);
    assert!((z(&end) - 12.2).abs() < 0.05, "{}", end.pos);
    let b = layout::BREAKER;
    assert!(Vec2::new(end.pos.x - b.0, -end.pos.z - b.1).length() < 2.5, "within reach of the breaker");
}

#[test]
fn route_up_the_knoll_road_into_the_dome() {
    let mut pts = vec![];
    let (sx, sy, _, _) = ground::knoll_road(0.0);
    let start = feet(sx, sy + 9.0, ground::height(sx, sy + 9.0));
    for i in 0..=20 {
        let (x, y, _, _) = ground::knoll_road(i as f32 / 20.0);
        pts.push((x, y));
    }
    pts.extend([(585.0, 150.0), (585.0, 145.0), (585.0, 138.0)]);
    let end = follow("knoll road", start, &pts, 0);
    assert!((z(&end) - layout::DOME_FLOOR).abs() < 0.05, "{}", end.pos);
}

#[test]
fn the_knoll_cone_is_too_steep_to_walk() {
    // straight up the cone from its foot gets nowhere near the top (the road is the way up; MAP.md: hard to climb)
    let l = level();
    let a = feet(585.0 + 40.0, 135.0, ground::height(625.0, 135.0));
    let ticks = run(l, MoveState::spawn(a, 1.6), Vec2::Y, design_yaw(180.0), |_| 0, 8.0);
    assert!(ticks.last().unwrap().pos.y < 24.0, "walked up the cone to {}", ticks.last().unwrap().pos);
}

#[test]
fn route_met_garden_up_to_the_saddle() {
    let end = follow("saddle", feet(325.0, 198.0, 12.0), &[(305.0, 120.0), (300.0, 60.0), (300.0, 46.0)], 0);
    assert!((z(&end) - 22.0).abs() < 0.1, "{}", end.pos);
}

#[test]
fn route_drill_house_roof_and_the_derrick_to_the_monkey_board() {
    let pts = [
        (448.0, 399.0),
        (447.0, 395.0),
        (451.0, 392.7),
        (465.0, 392.7),
        (466.0, 397.0),
        (494.0, 434.8),
        (494.0, 442.5),
        (495.3, 445.0),
        (496.5, 442.5),
        (496.5, 436.5),
        (495.0, 432.0),
    ];
    let end = follow("monkey board", feet(448.0, 416.0, 12.0), &pts, 0);
    assert!((z(&end) - layout::MONKEY_Z).abs() < 0.05, "{}", end.pos);
}

#[test]
fn route_ship_gangway_deck_and_the_stern_stairs_to_the_bridge_deck() {
    let pts = [
        (298.0, 686.1),
        (314.5, 686.1),
        (315.0, 690.5),
        (275.2, 689.8),
        (275.2, 698.5),
        (276.3, 701.0),
        (277.4, 698.5),
        (277.4, 691.5),
        (276.0, 690.0),
        (270.0, 692.0),
    ];
    let end = follow("ship", feet(290.0, 680.0, 0.0), &pts, 0);
    assert!((z(&end) - layout::BRIDGE_DECK).abs() < 0.05, "{}", end.pos);
}

#[test]
fn route_ship_breach_into_the_hold_and_up_to_the_deck() {
    let end = follow(
        "hold",
        feet(321.0, 678.0, 0.0),
        &[(321.0, 686.0), (321.0, 690.5), (334.0, 693.5), (349.0, 693.5), (352.0, 693.5)],
        0,
    );
    assert!((z(&end) - layout::DECK).abs() < 0.05, "{}", end.pos);
}

#[test]
fn route_cat_barn_south_door_to_the_west_catwalk() {
    let end = follow(
        "cat barn",
        feet(610.0, 290.0, 12.0),
        &[(610.0, 305.0), (594.0, 336.0), (587.5, 341.25), (579.5, 341.25), (576.7, 341.0), (576.7, 320.0)],
        0,
    );
    assert!((z(&end) - layout::CATWALK_Z).abs() < 0.05, "{}", end.pos);
}

#[test]
fn route_small_stairs_tower_z3_mast_and_the_plane() {
    let end = follow("tower", feet(718.0, 400.0, 12.0), &[(729.0, 400.0), (734.0, 400.0)], 0);
    assert!((z(&end) - 17.8).abs() < 0.05, "{}", end.pos);
    let end = follow("z3 mast", feet(328.25, 572.0, 12.0), &[(328.25, 586.0)], 0);
    assert!((z(&end) - layout::Z3_DECK).abs() < 0.05, "{}", end.pos);
    let end = follow("plane tail ramp", feet(806.0, 515.5, 12.0), &[(820.0, 515.5), (838.0, 515.5)], 0);
    assert!((z(&end) - 12.6).abs() < 0.05, "{}", end.pos);
}

#[test]
fn a_crevasse_floor_walks_out_at_its_end() {
    let end = follow("crevasse", feet(125.0, 433.0, 6.0), &[(118.0, 414.0), (112.0, 398.0), (110.0, 392.0)], 0);
    assert!(z(&end) > 11.0, "{}", end.pos);
    assert!((surface_below(level(), feet(125.0, 433.0, 20.0)) - ground::CREVASSE_FLOOR).abs() < 0.01);
    // the snow bridge over the wide one is level with the shelf
    assert!(surface_below(level(), feet(131.5, 505.0, 30.0)) > 11.0);
}

// ---------------------------------------------------------------------------------------------- layer changes

/// From `from` facing `yaw`, jump and jet while holding forward for `secs`: returns where it ends.
fn jet_climb(from: Vec3, yaw: f32, secs: f32) -> MoveState {
    let l = level();
    let ticks =
        run(l, MoveState::spawn(from, GameData::embedded().movement.jetpack.fuel_s), Vec2::Y, yaw, jump_then_jet, secs);
    for (i, s) in ticks.iter().enumerate() {
        assert!(!inside_solid(l, s), "tick {i}: inside something at {}", s.pos);
    }
    *ticks.last().unwrap()
}

/// Jump and jet straight up from `from`, holding forward at `yaw` only on the ticks `forward` says (so the climb clears
/// an eave before it moves over the roof): returns where it ends.
fn jet_steered(from: Vec3, yaw: f32, forward: impl Fn(usize) -> bool, secs: f32) -> MoveState {
    let l = level();
    let data = GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(from, data.movement.jetpack.fuel_s);
    let dt = 1.0 / 60.0;
    for i in 0..(secs / dt).round() as usize {
        let movement = if forward(i) { Vec2::Y } else { Vec2::ZERO };
        let input = crate::input::InputFrame {
            movement,
            yaw,
            pitch: 0.0,
            buttons: Buttons(jump_then_jet(i)),
            ..Default::default()
        };
        crate::movement::step(&data, l, &mut st, &input, &mods, dt);
        assert!(!inside_solid(l, &st), "tick {i}: inside something at {}", st.pos);
        if std::env::var("RIME_TRACE").is_ok() && i % 6 == 0 {
            eprintln!("{i}: {} {:?} fuel {:?}", st.pos, st.mode, st.vel);
        }
    }
    st
}

#[test]
fn the_ice_steps_climb_the_cliff_by_jumps_and_jets() {
    for &(x0, x1) in &layout::ICE_STEPS {
        let x = (x0 + x1) / 2.0;
        let c = layout::cliff_row(x0, x1);
        let south = design_yaw(270.0);
        let s1 = jet_climb(feet(x, c + 14.0, 0.0), south, 2.5);
        assert!((z(&s1) - 4.0).abs() < 0.05, "onto the first block: {}", s1.pos);
        let s2 = jet_climb(s1.pos, south, 2.5);
        assert!((z(&s2) - 8.0).abs() < 0.05, "onto the second block: {}", s2.pos);
        let s3 = jet_climb(s2.pos, south, 2.5);
        assert!(z(&s3) > 11.0, "onto the shelf: {}", s3.pos);
    }
}

#[test]
fn the_bow_ridge_climbs_to_the_deck() {
    let west = design_yaw(180.0);
    let s1 = jet_climb(feet(392.0, 700.0, 0.0), west, 2.0);
    assert!((z(&s1) - 3.0).abs() < 0.05, "{}", s1.pos);
    let s2 = jet_climb(s1.pos, west, 2.0);
    assert!((z(&s2) - 6.0).abs() < 0.05, "{}", s2.pos);
    let s3 = jet_climb(s2.pos, west, 2.5);
    assert!((z(&s3) - layout::DECK).abs() < 0.05, "{}", s3.pos);
}

#[test]
fn a_module_roof_is_a_jet_from_its_stair_head() {
    // from the top of Dorm A's stair (just outside its door): up past the eave, then over onto the roof
    let top = feet(351.8, 557.4, ground::height(351.8, 557.4).max(0.0));
    let l = level();
    let from = feet(351.8, 557.4, surface_below(l, top + Vec3::Y * 6.0));
    assert!(from.y > 14.0, "on the stair: {from}");
    let s = jet_steered(from, design_yaw(270.0), |i| (40..100).contains(&i), 3.5);
    assert!((z(&s) - layout::MODULE_ROOF.1).abs() < 0.05, "{}", s.pos);
}

#[test]
fn the_wing_is_a_ramp_onto_the_fuselage() {
    let up = follow("wing", feet(832.0, 486.0, 12.0), &[(832.0, 511.5)], 0);
    assert!(z(&up) > 14.5, "{}", up.pos);
    let s = jet_steered(up.pos, design_yaw(90.0), |i| i < 15, 3.5);
    assert!((z(&s) - layout::FUSELAGE_TOP).abs() < 0.05, "{}", s.pos);
}

#[test]
fn every_zipline_rides_and_lands_on_its_deck() {
    let l = level();
    let lands = [layout::Z1_DECK, layout::MODULE_ROOF.1, layout::DECK];
    for (i, &(a, b)) in ZIPLINES.iter().enumerate() {
        let from = feet(a.0, a.1, a.2 - 2.8);
        let g = surface_below(l, from + Vec3::Y * 0.5);
        assert!((g - from.y).abs() < 0.05, "Z{} starts on a deck: {g}", i + 1);
        let (ticks, off) = ride_zipline(l, from, MoveMode::Ground, yaw_to(from, design(b.0, b.1, b.2)), None, 30.0);
        let end = ticks.last().unwrap();
        assert!(off > 120, "Z{} rode {off} ticks", i + 1);
        assert_eq!(end.mode, MoveMode::Ground, "Z{}: {end:?}", i + 1);
        assert!((end.pos.y - lands[i]).abs() < 0.1, "Z{} landed at {}", i + 1, end.pos);
        // and walks on the way the line ran
        assert_walks_away(l, *end, yaw_to(design(a.0, a.1, 0.0), design(b.0, b.1, 0.0)));
    }
}

// ---------------------------------------------------------------------------------------------- the features

#[test]
fn the_features_stand_where_their_data_says() {
    let l = level();
    let d = Data::embedded();
    let f = &d.features;
    assert_eq!(f.insertion.len(), 6);
    assert_eq!(f.extracts.len(), 6);
    for x in &f.extracts {
        let g = surface_below(l, feet(x.at.0, x.at.1, x.at.2 + 2.0));
        assert!((g - x.at.2).abs() < 0.25, "{} at {:?}: ground {g}", x.id, x.at);
    }
    for p in f.boss.patrol.iter().chain(f.boss.spawns.iter().map(|s| &s.at)) {
        let g = surface_below(l, feet(p.0, p.1, p.2 + 2.0));
        assert!((g - p.2).abs() < 0.25, "KELVIN's point {p:?}: ground {g}");
        let (x0, y0, x1, y1) = f.boss.leash;
        assert!(p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1, "{p:?} is off its leash");
    }
    // the turrets stand on what the dressing holds too (the yard's two watchtowers)
    let l = super::story_tests::dressed();
    for t in &f.turrets {
        let g = surface_below(l, feet(t.at.0, t.at.1, t.at.2 + 1.5));
        assert!((g - t.at.2).abs() < 0.25, "{} at {:?}: ground {g}", t.id, t.at);
    }
    let sides: std::collections::HashSet<_> = f.insertion.iter().map(|z| z.side).collect();
    assert_eq!(sides.len(), 2);
}

#[test]
fn every_loot_spot_sits_on_a_surface_and_none_is_inside_a_brush() {
    let text = include_str!("../../../../../assets/maps/rimewell/loot.ron");
    // the build-mode document (design/systems/LOOT_SPAWNS.md): it validates ids, groups and choices itself
    let file = crate::build_mode::Placements::from_ron(text).expect("loot.ron parses and validates");
    assert_eq!(file.map_id, MAP_ID);
    // with the dressing: a spot may sit on a kit piece (a sledge's deck), and none inside one
    let l = super::story_tests::dressed();
    let ours = ["core_freezer", "sled_crate", "expedition_box"];
    let mut seen = std::collections::HashSet::new();
    let mut bad = Vec::new();
    for s in &file.loot_spots {
        assert!(seen.insert(s.id.clone()), "{} twice", s.id);
        let [x, y, zz] = s.position.map(|v| v as f32);
        let at = feet(x, y, zz);
        let t = l.world.trace_box(at + Vec3::Y * 0.6, at - Vec3::Y * 0.6, Vec3::new(0.15, 0.05, 0.15));
        if !t.hit() || t.start_solid {
            bad.push(format!("{}: nothing under it, or it starts in something", s.id));
            continue;
        }
        let top = t.end.y - 0.05;
        if (top - zz).abs() >= 0.12 || t.normal.y <= 0.85 {
            bad.push(format!("{}: the surface is at {top}, not {zz}", s.id));
        }
        if !l.world.box_free(at + Vec3::new(0.0, 0.32, 0.0), Vec3::new(0.2, 0.3, 0.2)) {
            bad.push(format!("{} is inside a brush", s.id));
        }
        assert!(s.loot_table.is_empty() != s.choices.is_empty(), "{}: a table or choices", s.id);
        if !s.choices.is_empty() {
            assert!(s.yaw_deg.is_some(), "{}: a container needs its front", s.id);
        }
        if let Some(g) = &s.group {
            assert!(file.loot_groups.iter().any(|q| &q.id == g), "{}: no group {g}", s.id);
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
    for g in &file.loot_groups {
        let n = file.loot_spots.iter().filter(|s| s.group.as_ref() == Some(&g.id)).count() as u32;
        assert!(g.min <= g.max && g.max <= n, "{}: {}..{} of {n}", g.id, g.min, g.max);
    }
    for c in ours {
        assert!(file.loot_spots.iter().any(|s| s.choices.contains_key(c)), "the map's own {c} is used");
    }
    // loose loot on shelves, desks and the ground makes the cabins and offices feel lived in
    for table in ["shelf", "desk", "ground"] {
        assert!(file.loot_spots.iter().filter(|s| s.loot_table == table).count() >= 3, "{table}");
    }
}

// ---------------------------------------------------------------------------------------------- the whiteout

#[test]
fn the_whiteout_schedule_is_the_same_for_a_seed_and_differs_between_seeds() {
    let d = Data::embedded().whiteout;
    let a = weather::schedule(42, 1500, &d);
    assert_eq!(a, weather::schedule(42, 1500, &d));
    assert_ne!(a, weather::schedule(43, 1500, &d));
    // the same tick always gives the same weather, and cycle() agrees with the schedule
    for (k, c) in a.iter().enumerate() {
        assert_eq!(*c, weather::cycle(42, k as u32, &d));
    }
    let w = weather::at(42, 60 * 500, 60.0, &d);
    assert_eq!(w, weather::at(42, 60 * 500, 60.0, &d));
    assert_eq!(w, weather::at(42, 120 * 500, 120.0, &d), "tick rates agree");
}

#[test]
fn every_raid_has_two_or_three_storms_and_the_first_after_six_minutes() {
    let data = Data::embedded();
    let d = data.whiteout;
    for seed in 0..500u64 {
        let cycles = weather::schedule(seed, data.raid_s, &d);
        let storms: Vec<_> = cycles.iter().filter(|c| c.storm_s() < data.raid_s).collect();
        assert!((2..=3).contains(&storms.len()), "seed {seed}: {} storms ({cycles:?})", storms.len());
        assert!(cycles[0].storm_s() >= 360, "seed {seed}: the first storm at {} s", cycles[0].storm_s());
        for c in &cycles {
            let first = if c.index == 0 { d.first_clear_s } else { d.clear_s };
            assert!((first.0..=first.1).contains(&c.clear_s), "{c:?}");
            assert!((d.whiteout_s.0..=d.whiteout_s.1).contains(&c.whiteout_s), "{c:?}");
            assert_eq!((c.warning_s, c.build_up_s, c.clearing_s), (d.warning_s, d.build_up_s, d.clearing_s));
        }
        // about a fifth of the raid in the storm (BUILD-UP and WHITEOUT), MAP.md 7.1
        let stormy: u32 =
            (0..data.raid_s).step_by(5).filter(|&s| weather::at_ms(seed, s as u64 * 1000, &d).stormy()).count() as u32
                * 5;
        let share = stormy as f32 / data.raid_s as f32;
        assert!((0.08..0.32).contains(&share), "seed {seed}: {share}");
    }
}

#[test]
fn the_phases_run_in_order_and_the_view_closes_in_and_opens_again() {
    let d = Data::embedded().whiteout;
    let c = weather::cycle(7, 0, &d);
    let at = |s: f32| weather::at_ms(7, (s * 1000.0) as u64, &d);
    assert_eq!(at(1.0).phase, Phase::Clear);
    assert!((at(1.0).visibility_m - d.clear_visibility_m).abs() < 0.01);
    let warn = (c.clear_s - c.warning_s) as f32;
    assert_eq!(at(warn + 1.0).phase, Phase::Warning);
    assert!((at(warn + 1.0).left_s - (c.warning_s as f32 - 1.0)).abs() < 0.01, "WHITEOUT IN n counts down");
    let storm = c.storm_s() as f32;
    assert_eq!(at(storm + 1.0).phase, Phase::BuildUp);
    let mut last = f32::INFINITY;
    for k in 0..=40 {
        let v = at(storm + k as f32 * c.build_up_s as f32 / 40.0 - 0.001).visibility_m;
        assert!(v <= last + 1e-3, "the view only closes in during BUILD-UP");
        last = v;
    }
    let (w0, w1) = c.whiteout_span_s();
    let w = at((w0 + w1) as f32 / 2.0);
    assert_eq!(w.phase, Phase::Whiteout);
    assert!((w.visibility_m - d.storm_visibility_m).abs() < 0.01 && w.storm == 1.0);
    assert!(
        w.sees(30.0, false, &d) && !w.sees(60.0, false, &d) && w.sees(85.0, true, &d),
        "lamps glow through to 90 m"
    );
    assert!((w.footstep_mult(&d) - d.footstep_noise_mult).abs() < 1e-6);
    assert!(w.drones_grounded(&d) && !at(1.0).drones_grounded(&d));
    let (fs, fe) = w.fog((60.0, 650.0), &d);
    assert!((fs - d.storm_fog_start_m).abs() < 0.01 && (fe - d.storm_visibility_m).abs() < 0.01, "{fs} {fe}");
    assert_eq!(at((w1 + c.clearing_s / 2) as f32).phase, Phase::Clearing);
    let next = at((c.start_s + c.len_s()) as f32 + 1.0);
    assert_eq!((next.phase, next.cycle), (Phase::Clear, 1));
    assert!((next.visibility_m - d.clear_visibility_m).abs() < 0.01);
    // DIRECTION_LOG 52: no slower open-sky extracts in a storm
    assert_eq!(w.extract_mult(false, &d), 1.0);
}

#[test]
fn in_a_storm_the_host_only_sends_what_could_be_seen() {
    let d = Data::embedded().whiteout;
    let c = weather::cycle(3, 0, &d);
    let (w0, w1) = c.whiteout_span_s();
    let storm = weather::at_ms(3, (w0 + w1) as u64 * 500, &d);
    let clear = weather::at_ms(3, 1000, &d);
    assert!(weather::relevant(&clear, 500.0, false, None, &d));
    assert!(weather::relevant(&storm, 50.0, false, None, &d), "inside visibility + margin");
    assert!(!weather::relevant(&storm, 70.0, false, None, &d), "a far enemy is not sent");
    assert!(weather::relevant(&storm, 70.0, false, Some(1.0), &d), "a shooter's flash shows to 80 m");
    assert!(!weather::relevant(&storm, 70.0, false, Some(3.0), &d));
    assert!(!weather::relevant(&storm, 120.0, false, Some(0.5), &d));
    assert!(weather::relevant(&storm, 400.0, true, None, &d), "teammates always");
}

// ---------------------------------------------------------------------------------------------- station power

#[test]
fn station_power_spins_up_opens_x4_and_wakes_the_turrets() {
    let p = Data::embedded().power;
    let hz = 60.0;
    let sec = |s: f32| (s * hz) as u32;
    let mut log = PowerLog::default();
    let s0 = log.state_at(sec(10.0), hz, &p);
    assert_eq!(s0.breaker, Breaker::Off, "the raid starts OFF");
    assert!(!s0.turrets_awake && !s0.radar && s0.x4 == X4::Closed);
    assert_eq!(log.try_throw(sec(100.0), hz, &p), Ok(Breaker::Full));
    let spin = log.state_at(sec(105.0), hz, &p);
    assert_eq!(spin.grid, super::power::Grid::SpinningUp);
    assert!(!spin.turrets_awake && spin.x4 == X4::Closed);
    let full = log.state_at(sec(100.0 + p.spin_up_s + 1.0), hz, &p);
    assert!(full.turrets_awake && full.radar && full.lights && full.hangar_door);
    assert!(
        matches!(full.x4, X4::WarmingUp { left_s } if (left_s - (p.x4_warm_up_s - 1.0)).abs() < 0.05),
        "{:?}",
        full.x4
    );
    assert_eq!(log.state_at(sec(100.0 + p.spin_up_s + p.x4_warm_up_s + 0.5), hz, &p).x4, X4::Open);
    // the cooldown holds the breaker
    assert!(log.try_throw(sec(120.0), hz, &p).is_err());
    let back = sec(100.0 + p.cooldown_s + 100.0);
    assert_eq!(log.try_throw(back, hz, &p), Ok(Breaker::Off));
    let off = log.state_at(back, hz, &p);
    assert!(!off.turrets_awake && off.x4 == X4::Closed && !off.radar, "OFF is at once: X4 closes, turrets sleep");
    // the same log gives the same state on every machine, from the tick alone
    assert_eq!(log.state_at(sec(130.0), hz, &p), log.clone().state_at(sec(130.0), hz, &p));
}

#[test]
fn awake_turrets_shoot_everyone_in_their_arc_but_station_property() {
    let d = Data::embedded();
    let p = d.power;
    let hz = 60.0;
    let mut log = PowerLog::default();
    let t = &d.features.turrets[0];
    let ahead = (t.at.0 + 20.0 * t.yaw_deg.to_radians().cos(), t.at.1 + 20.0 * t.yaw_deg.to_radians().sin(), t.at.2);
    let behind = (t.at.0 - 20.0 * t.yaw_deg.to_radians().cos(), t.at.1 - 20.0 * t.yaw_deg.to_radians().sin(), t.at.2);
    let asleep = log.state_at(0, hz, &p);
    assert!(!turret_engages(t, &d.turret, &asleep, ahead, Target::Frame, true));
    log.try_throw(0, hz, &p).unwrap();
    let awake = log.state_at((60.0 * hz) as u32, hz, &p);
    assert!(turret_engages(t, &d.turret, &awake, ahead, Target::Frame, true), "the player who threw it too");
    assert!(turret_engages(t, &d.turret, &awake, ahead, Target::Robot, true));
    assert!(!turret_engages(t, &d.turret, &awake, ahead, Target::StationProperty, true));
    assert!(!turret_engages(t, &d.turret, &awake, behind, Target::Frame, true), "outside its arc");
    assert!(!turret_engages(t, &d.turret, &awake, ahead, Target::Frame, false), "no sight, no shot");
    let far = (t.at.0 + 60.0 * t.yaw_deg.to_radians().cos(), t.at.1 + 60.0 * t.yaw_deg.to_radians().sin(), t.at.2);
    assert!(!turret_engages(t, &d.turret, &awake, far, Target::Frame, true), "out of range");
    assert_eq!(d.features.turrets.len(), 5);
}

// ---------------------------------------------------------------------------------------------- thin ice

#[test]
fn thin_ice_breaks_to_slush_refreezes_and_is_never_lethal() {
    let d = Data::embedded().thin_ice;
    let panels = ice::panels(&d);
    assert!(panels.len() > 60, "{}", panels.len());
    for (i, a) in panels.iter().enumerate() {
        for b in &panels[i + 1..] {
            assert!((a.x - b.x).abs() >= d.panel_m - 1e-3 || (a.y - b.y).abs() >= d.panel_m - 1e-3, "panels overlap");
        }
        assert!(a.y > ground::cliff_y(a.x) + 5.0, "a lead lies on the sea ice");
    }
    let hz = 60.0;
    let mut log = ice::IceLog::default();
    let p = panels[10];
    let broke = log.explode(&panels, p.x + p.half + 2.0, p.y, 600, hz, &d);
    assert!(broke.contains(&10));
    assert_eq!(log.state(10, 600, hz, &d), ice::Ice::Slush);
    let t_new = 600 + ((d.refreeze_s + 1.0) * hz) as u32;
    assert_eq!(log.state(10, t_new, hz, &d), ice::Ice::NewIce);
    // new ice breaks to a wider blast
    assert!(log.explode(&panels, p.x + p.half + 4.5, p.y, t_new, hz, &d).contains(&10));
    let t_thin = t_new + ((d.refreeze_s + d.new_ice_s + 1.0) * hz) as u32;
    assert_eq!(log.state(10, t_thin, hz, &d), ice::Ice::Thin);
    // slush is wading depth: a mantle gets out, and it is far above the kill plane
    let mantle_max = 2.2;
    assert!(d.slush_depth_m > 0.0 && d.slush_depth_m < mantle_max);
    assert!(-d.slush_depth_m > KILL_Y + 10.0);
}

#[test]
fn the_display_name_and_data_load() {
    assert_eq!(NAME, "RIMEWELL");
    let d = Data::embedded();
    assert_eq!(d.raid_s, 1500);
    assert!(layout::MODULES.len() == 6 && layout::TUBES.len() == 6);
    let names: Vec<_> = layout::MODULES.iter().map(|m| m.name).collect();
    assert_eq!(names, ["Mess", "Lab", "Dorm A", "Dorm B", "Med", "Comms"]);
    let roles: std::collections::HashSet<Role> = build_art().1.pieces.iter().map(|p| p.role).collect();
    for r in [Role::DerrickLeg, Role::MonkeyBoard, Role::Tank(true), Role::Wing, Role::IceBlock, Role::DomeShell] {
        assert!(roles.contains(&r), "{r:?}");
    }
}

// ---------------------------------------------------------------------------------------------- the blockout picture

/// Draws the blockout from above (`art/mocks/maps/rimewell/blockout.png`, or the file `RIME_BLOCKOUT` names): the
/// ground shaded by height and slope, every brush filled by its top's height and outlined, the drop-pod zones, the
/// extracts, the turrets, KELVIN's loop and the ziplines.
#[test]
#[ignore = "RIME_BLOCKOUT=<file.png> cargo test -p vetf_sim export_rimewell_blockout -- --ignored"]
fn export_rimewell_blockout() {
    let path = std::env::var("RIME_BLOCKOUT").expect("RIME_BLOCKOUT=<file.png>");
    let px = 1.5f32;
    let (w, h) = ((960.0 * px) as u32, (800.0 * px) as u32);
    let mut img = vec![0u8; (w * h * 4) as usize];
    let put = |img: &mut Vec<u8>, x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
            let i = ((y as u32 * w + x as u32) * 4) as usize;
            img[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    };
    let to_px = |x: f32, y: f32| ((x * px) as i32, ((800.0 - y) * px) as i32);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| (a[k] + (b[k] - a[k]) * t.clamp(0.0, 1.0)) as u8);
    // the ground
    for j in 0..h {
        for i in 0..w {
            let (x, y) = (i as f32 / px, 800.0 - j as f32 / px);
            let z = ground::height(x, y);
            let (dx, dy) = (
                ground::height(x + 1.0, y) - ground::height(x - 1.0, y),
                ground::height(x, y + 1.0) - ground::height(x, y - 1.0),
            );
            let slope = (dx.hypot(dy) / 2.0).atan().to_degrees();
            let shade = (1.0 - 0.35 * ((dx - dy) * 0.5).clamp(-1.0, 1.0)).clamp(0.5, 1.3);
            let base = match ground::surface(x, y, slope) {
                ground::Surface::Snow => [236.0, 232.0, 222.0],
                ground::Surface::Packed => [207.0, 198.0, 182.0],
                ground::Surface::Rock => [110.0, 93.0, 115.0],
                ground::Surface::SeaIce => [170.0, 205.0, 228.0],
                ground::Surface::BlueIce => [143.0, 211.0, 236.0],
                ground::Surface::Brine => [201.0, 138.0, 75.0],
                ground::Surface::Throat => [36.0, 68.0, 110.0],
            };
            let k = 0.75 + 0.25 * (z / 44.0).clamp(0.0, 1.0);
            let c = base.map(|v| (v * k * shade).min(255.0) as u8);
            put(&mut img, i as i32, j as i32, c);
        }
    }
    // contour every 4 m
    for j in 1..h {
        for i in 1..w {
            let (x, y) = (i as f32 / px, 800.0 - j as f32 / px);
            let (a, b, c) = (ground::height(x, y), ground::height(x - 1.0 / px, y), ground::height(x, y + 1.0 / px));
            if (a / 4.0).floor() != (b / 4.0).floor() || (a / 4.0).floor() != (c / 4.0).floor() {
                put(&mut img, i as i32, j as i32, [120, 120, 140]);
            }
        }
    }
    // the brushes, low ones first
    let (_, art) = build_art();
    let mut pieces = art.pieces.clone();
    pieces.sort_by(|a, b| a.max.y.total_cmp(&b.max.y));
    for p in &pieces {
        let (x0, x1, y0, y1) = (p.min.x, p.max.x, -p.max.z, -p.min.z);
        let top = p.max.y;
        let fill = match p.role {
            Role::IceBlock => mix([200.0, 230.0, 245.0], [150.0, 200.0, 235.0], top / 10.0),
            Role::Drift => [250, 250, 252],
            Role::Boulder => [110, 93, 115],
            Role::Wall(_) => [40, 40, 52],
            _ => mix([90.0, 110.0, 160.0], [250.0, 170.0, 70.0], (top - 10.0) / 30.0),
        };
        let (a, b) = (to_px(x0, y1), to_px(x1, y0));
        for y in a.1..=b.1.max(a.1) {
            for x in a.0..=b.0.max(a.0) {
                let edge = x == a.0 || x == b.0 || y == a.1 || y == b.1;
                put(&mut img, x, y, if edge { [30, 30, 40] } else { fill });
            }
        }
    }
    let line = |img: &mut Vec<u8>, a: (f32, f32), b: (f32, f32), c: [u8; 3], thick: i32| {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) * px * 2.0) as i32 + 1;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = to_px(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            for dy in -thick..=thick {
                for dx in -thick..=thick {
                    put(img, x + dx, y + dy, c);
                }
            }
        }
    };
    let ring = |img: &mut Vec<u8>, c: (f32, f32), r: f32, col: [u8; 3]| {
        for k in 0..240 {
            let a0 = k as f32 / 240.0 * std::f32::consts::TAU;
            let a1 = (k + 1) as f32 / 240.0 * std::f32::consts::TAU;
            line(img, (c.0 + r * a0.cos(), c.1 + r * a0.sin()), (c.0 + r * a1.cos(), c.1 + r * a1.sin()), col, 1);
        }
    };
    let d = Data::embedded();
    for z in &d.features.insertion {
        let (x0, y0, x1, y1) = z.rect;
        let c = if z.side == super::data::Side::Sea { [40, 160, 150] } else { [230, 110, 90] };
        for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
            line(&mut img, a, b, c, 1);
        }
    }
    for x in &d.features.extracts {
        ring(&mut img, (x.at.0, x.at.1), x.radius_m, [40, 200, 90]);
        ring(&mut img, (x.at.0, x.at.1), x.radius_m + 1.0, [20, 120, 50]);
    }
    for t in &d.features.turrets {
        let a = t.yaw_deg.to_radians();
        ring(&mut img, (t.at.0, t.at.1), 2.0, [220, 40, 40]);
        for s in [-45.0f32, 45.0] {
            let b = a + s.to_radians();
            line(&mut img, (t.at.0, t.at.1), (t.at.0 + 12.0 * b.cos(), t.at.1 + 12.0 * b.sin()), [220, 40, 40], 0);
        }
    }
    let p = &d.features.boss.patrol;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        line(&mut img, (a.0, a.1), (b.0, b.1), [240, 200, 40], 0);
    }
    for &(a, b) in &ZIPLINES {
        line(&mut img, (a.0, a.1), (b.0, b.1), [255, 60, 200], 1);
    }
    for s in &level().spawns {
        let (x, y) = to_px(s.pos.x, -s.pos.z);
        for dy in -2..=2 {
            for dx in -2..=2 {
                put(&mut img, x + dx, y + dy, [20, 20, 30]);
            }
        }
    }
    let file = std::fs::File::create(&path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&img).unwrap();
}

// ---------------------------------------------------------------------------------------------- the fill pass

/// Every fill piece (`rimewell.ron` `fill`) has a unique id, a size, a box or wall shape turned in quarter turns, a
/// builder paint, collision, and stands on what is under it: the ground (within 0.2 m of it under its middle) or a
/// floor.
#[test]
fn the_fill_is_well_formed_and_stands_on_something() {
    let d = Data::embedded();
    let paints = [
        "grey", "white", "dark", "concrete", "brick", "wood", "metal", "sheet", "sand", "sage", "teal", "coral",
        "accent",
    ];
    let mut ids = std::collections::HashSet::new();
    let mut bad = Vec::new();
    for p in &d.fill {
        assert!(ids.insert(p.id.as_str()), "two fill pieces are called {}", p.id);
        assert!(
            p.position.len() == 3 && p.dimensions_m.len() == 3,
            "{}: position and dimensions_m are [x, y, z]",
            p.id
        );
        let (x, y, z) = (p.position[0], p.position[1], p.position[2]);
        let ok = matches!(p.shape.as_str(), "box" | "wall")
            && p.dimensions_m.iter().all(|v| *v > 0.0)
            && p.yaw_deg.rem_euclid(90.0).abs() < 1e-3
            && paints.contains(&p.paint.as_str())
            && p.collides;
        if !ok {
            bad.push(format!("{}: not a collided box or wall in quarter turns with a builder paint", p.id));
            continue;
        }
        let g = ground::height(x, y);
        // or a floor: something solid just under its bottom's middle
        let on_floor = !level().world.box_free(design(x, y, z - 0.05), Vec3::splat(0.01));
        if p.buried() {
            // a drifted-in container: sunk 0.6 to 1.5 m, a good metre still showing
            let top = z + p.dimensions_m[2];
            if !(g - 1.5..=g - 0.6).contains(&z) || top < g + 1.0 {
                bad.push(format!("{}: buried {:.2} m deep with {:.2} m showing", p.id, g - z, top - g));
            }
            continue;
        }
        if (z - g).abs() > 0.2 && !on_floor {
            bad.push(format!("{}: its bottom {z:.2} is on neither the ground ({g:.2}) nor a floor", p.id));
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
}

/// Every extract can be reached on foot from every insertion: a flood over the ground (1 m steps, no steeper than
/// 45 degrees, a player's box free at every step). X2 (the ship's mast) and X3 (the drill floor) stand on decks: the
/// flood reaches the foot of their stairs (the gangway and the drill house's north stair), and the routes above walk
/// those stairs with the real controller.
#[test]
fn every_extract_is_reachable_from_every_spawn() {
    let l = level();
    let d = Data::embedded();
    let (nx, ny) = (961usize, 801usize);
    let mut z = vec![f32::NAN; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (i as f32, j as f32);
            let g = ground::height(x, y);
            if l.world.box_free(Vec3::new(x, g + 1.15, -y), Vec3::new(0.3, 0.75, 0.3)) {
                z[j * nx + i] = g;
            }
        }
    }
    let nearest = |x: f32, y: f32, r: f32| {
        let mut best: Option<(usize, f32)> = None;
        let rr = r.ceil() as i32;
        for dj in -rr..=rr {
            for di in -rr..=rr {
                let (i, j) = (x.round() as i32 + di, y.round() as i32 + dj);
                if i < 0 || j < 0 || i >= nx as i32 || j >= ny as i32 {
                    continue;
                }
                let k = j as usize * nx + i as usize;
                let dist = ((i as f32 - x).powi(2) + (j as f32 - y).powi(2)).sqrt();
                if !z[k].is_nan() && dist <= r && best.is_none_or(|(_, b)| dist < b) {
                    best = Some((k, dist));
                }
            }
        }
        best.map(|(k, _)| k)
    };
    let flood = |from: usize| {
        let mut seen = vec![false; nx * ny];
        let mut todo = std::collections::VecDeque::from([from]);
        seen[from] = true;
        while let Some(k) = todo.pop_front() {
            let (i, j) = (k % nx, k / nx);
            for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (i as i32 + di, j as i32 + dj);
                if a < 0 || b < 0 || a >= nx as i32 || b >= ny as i32 {
                    continue;
                }
                let n = b as usize * nx + a as usize;
                if !seen[n] && !z[n].is_nan() && (z[n] - z[k]).abs() <= 1.0 {
                    seen[n] = true;
                    todo.push_back(n);
                }
            }
        }
        seen
    };
    // where each extract is reached from the ground
    let goal = |id: &str, at: (f32, f32, f32), r: f32| match id {
        "X2" => (295.5, 686.0, 1.5),
        "X3" => (466.5, 459.5, 1.5),
        _ => (at.0, at.1, r),
    };
    let mut bad = Vec::new();
    for s in &d.features.insertion {
        let (x0, y0, x1, y1) = s.rect;
        let from = nearest((x0 + x1) / 2.0, (y0 + y1) / 2.0, 6.0).unwrap_or_else(|| panic!("{}: no ground", s.id));
        let seen = flood(from);
        for e in d.features.extracts.iter().filter(|e| e.requires_upgrade.is_none()) {
            let (gx, gy, r) = goal(&e.id, e.at, e.radius_m);
            let ok = (0..nx * ny).any(|k| {
                seen[k] && {
                    let (i, j) = ((k % nx) as f32, (k / nx) as f32);
                    (i - gx).hypot(j - gy) <= r
                }
            });
            if !ok {
                bad.push(format!("{} ({}) cannot reach {} ({})", s.id, s.name, e.id, e.name));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
