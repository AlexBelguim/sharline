//! HARBOUR FRONT's tests: the level stands up (spawns, routes, posts, every way up), the port's loop works (no two
//! trucks meet, nothing drives into the map, every crane is over its truck when it stops, the loop comes round), and
//! the trucks push players without trapping them.

use super::layout::{self, FrontArt};
use super::port::{self, Port, PortRole, Shape, truck};
use super::*;
use crate::frontline::{FrontMap, FrontlineFile};
use crate::input::{Buttons, InputFrame};
use crate::level::Team;
use crate::maps::test_util::{HALF, assert_spawns_grounded, inside_solid, jump_then_jet, run};
use crate::maps::{design, design_yaw};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use crate::movement::{MoveModifiers, MoveState, step};
use glam::{Vec2, Vec3};
use vetf_sim::data::GameData;

fn level() -> Level {
    let l = build().expect("harbour_front builds");
    // the walking tests take the static map; the port's tests pose what they need
    l.world.set_scripted(vec![], vec![]);
    l
}

fn front() -> FrontMap {
    FrontlineFile::embedded().map(MAP_ID).expect("frontline.ron has harbour_front").clone()
}

/// A brush's box in the design frame: (x0, y0, z0), (x1, y1, z1).
fn dbox(b: &Brush) -> (Vec3, Vec3) {
    (Vec3::new(b.min.x, -b.max.z, b.min.y), Vec3::new(b.max.x, -b.min.z, b.max.y))
}

fn statics(l: &Level) -> Vec<(Vec3, Vec3)> {
    l.world
        .brushes
        .iter()
        .filter(|b| matches!(b.kind, BrushKind::Solid | BrushKind::SolidNonWalkable))
        .map(dbox)
        .collect()
}

/// A design-frame box in plan: middle, the two unit axes, half sizes.
#[derive(Debug, Clone, Copy)]
struct Obb {
    mid: Vec2,
    d: Vec2,
    half: Vec2,
    z: (f32, f32),
}

impl Obb {
    fn of(s: &Shape) -> Option<Obb> {
        match *s {
            Shape::Aabb(a, b) => Some(Obb {
                mid: Vec2::new(a.x + b.x, a.y + b.y) / 2.0,
                d: Vec2::X,
                half: Vec2::new(b.x - a.x, b.y - a.y) / 2.0,
                z: (a.z, b.z),
            }),
            Shape::Oriented { mid, yaw, half_len, half_wid, z0, z1 } => {
                Some(Obb { mid, d: Vec2::new(yaw.cos(), yaw.sin()), half: Vec2::new(half_len, half_wid), z: (z0, z1) })
            }
            Shape::Parked => None,
        }
    }

    fn aabb(a: Vec3, b: Vec3) -> Obb {
        Obb {
            mid: Vec2::new(a.x + b.x, a.y + b.y) / 2.0,
            d: Vec2::X,
            half: Vec2::new(b.x - a.x, b.y - a.y) / 2.0,
            z: (a.z, b.z),
        }
    }

    fn radius(&self, axis: Vec2) -> f32 {
        self.half.x * self.d.dot(axis).abs() + self.half.y * self.d.perp().dot(axis).abs()
    }

    /// Whether the two overlap by more than `slack` (touching does not count).
    fn hits(&self, o: &Obb, slack: f32) -> bool {
        if self.z.1 <= o.z.0 + slack || o.z.1 <= self.z.0 + slack {
            return false;
        }
        let gap = o.mid - self.mid;
        [self.d, self.d.perp(), o.d, o.d.perp()]
            .iter()
            .all(|&a| gap.dot(a).abs() < self.radius(a) + o.radius(a) - slack)
    }
}

/// Every `step` seconds over the whole loop: the master time and the port's pieces then.
fn samples(
    p: &Port,
    step: f32,
) -> impl Iterator<Item = (f32, Vec<(PortRole, Shape, crate::movement::collision::Look)>)> + '_ {
    let n = (p.period / step) as usize;
    (0..n).map(move |i| {
        let t = i as f32 * step;
        (t, port::pieces(p, &p.pose(t)))
    })
}

fn is_truck(r: PortRole) -> bool {
    matches!(r, PortRole::Trailer | PortRole::Cab | PortRole::TruckBox)
}

// ---------------------------------------------------------------------------------------------- the level

#[test]
fn it_builds_with_the_yard_inside_and_its_movers() {
    let l = build().expect("builds");
    assert_eq!(l.name, MAP_ID);
    let (brushes, moved) = scripted_at(&crate::raid_clock::RaidTime::new(600, 60.0)).expect("movers");
    assert_eq!(brushes.len(), harbour_yard::crane::PIECES + port::port().brush_count());
    assert_eq!(brushes.len(), moved.len());
    // the yard's bounds gave way to the gates: a box walks from the yard through its east gate into the block
    assert!(l.world.box_free(design(105.2, 25.0, 1.0), HALF));
    assert!(!l.world.box_free(design(105.2, 15.0, 1.0), HALF), "the fence stands between the gates");
}

#[test]
fn team_spawns_stand_on_the_ground() {
    assert_spawns_grounded(&level());
}

#[test]
fn every_frontline_spawn_stands_in_its_area_on_open_ground() {
    let l = level();
    let f = front();
    assert_eq!(f.posts.len(), 5);
    for live in 0..f.posts.len() {
        for team in [Team::A, Team::B] {
            let spawns = f.spawns(team, live);
            assert_eq!(spawns.len(), crate::frontline::SPAWNS_PER_TEAM, "post {live} {team:?}");
            for (p, _) in spawns {
                let c = p + Vec3::Y * HALF.y;
                let t = l.world.trace_box(c + Vec3::Y, c - Vec3::Y * 2.0, HALF);
                assert!(
                    t.hit() && !t.start_solid && t.normal.y > 0.9,
                    "post {live} {team:?} spawn {p}: no flat ground ({t:?})"
                );
                assert!(
                    (t.end.y - HALF.y - p.y).abs() < 0.1,
                    "post {live} {team:?} spawn {p}: ground at {}",
                    t.end.y - HALF.y
                );
                assert!(f.in_area(p, live), "post {live} {team:?} spawn {p} outside the active area");
            }
        }
    }
}

/// The points of post `live`'s zone a spawn must not see: its middle and halfway out each way, a metre up.
fn post_zone(f: &FrontMap, live: usize) -> [Vec3; 5] {
    let post = &f.posts[live];
    let c = post.centre();
    let r = post.radius / 2.0;
    [Vec3::ZERO, Vec3::X * r, -Vec3::X * r, Vec3::Z * r, -Vec3::Z * r].map(|d| c + d + Vec3::Y * 1.0)
}

/// Whether a player standing at `p` (feet) sees any of post `live`'s zone.
fn sees_post(l: &Level, f: &FrontMap, live: usize, p: Vec3) -> Option<Vec3> {
    let eye = p + Vec3::Y * 1.6;
    post_zone(f, live).into_iter().find(|z| l.world.line_of_sight(eye, *z))
}

/// Every spawn that sees its live post.
fn sightings(l: &Level, f: &FrontMap) -> Vec<String> {
    let mut out = Vec::new();
    for live in 0..f.posts.len() {
        for team in [Team::A, Team::B] {
            for (p, _) in f.spawns(team, live) {
                if let Some(z) = sees_post(l, f, live, p) {
                    out.push(format!("post {live} {team:?}: the spawn at {p} sees {z}"));
                }
            }
        }
    }
    out
}

#[test]
fn no_spawn_sees_its_live_post() {
    let bad = sightings(&level(), &front());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// For tuning the spawns without a rebuild: reads `frontline.ron` from disk (`HF_FRONT`, default the game's) and
/// prints every spawn that sees its live post. `HF_PROBE="post,x0,y0,x1,y1,z"` also maps that rect a metre a
/// character: `.` flat ground that does not see the post, `X` sees it, `#` no flat ground at z.
#[test]
#[ignore = "a tuning report"]
fn spawn_report() {
    let path = std::env::var("HF_FRONT")
        .unwrap_or_else(|_| format!("{}/../../../../assets/data/frontline.ron", env!("CARGO_MANIFEST_DIR")));
    let file = FrontlineFile::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let f = file.map(MAP_ID).unwrap().clone();
    let l = level();
    for s in sightings(&l, &f) {
        println!("SEES {s}");
    }
    let Ok(probe) = std::env::var("HF_PROBE") else { return };
    let v: Vec<f32> = probe.split(',').map(|s| s.trim().parse().unwrap()).collect();
    let (live, x0, y0, x1, y1, z) = (v[0] as usize, v[1], v[2], v[3], v[4], v[5]);
    let mut y = y1;
    while y >= y0 {
        let mut row = format!("{y:6.1} ");
        let mut x = x0;
        while x <= x1 {
            let p = design(x, y, z);
            let c = p + Vec3::Y * HALF.y;
            let t = l.world.trace_box(c + Vec3::Y, c - Vec3::Y * 2.0, HALF);
            let flat = t.hit() && !t.start_solid && t.normal.y > 0.9 && (t.end.y - HALF.y - p.y).abs() < 0.1;
            row.push(if !flat {
                '#'
            } else if sees_post(&l, &f, live, p).is_some() {
                'X'
            } else {
                '.'
            });
            x += 1.0;
        }
        println!("{row}");
        y -= 1.0;
    }
}

#[test]
fn every_post_stands_on_open_reachable_ground() {
    let l = level();
    for post in &front().posts {
        let c = post.centre();
        let feet = crate::maps::test_util::surface_below(&l, c + Vec3::Y * 1.0);
        assert!((feet - c.y).abs() < 0.05, "{}: floor at {feet}, post at {}", post.id, c.y);
        assert!(l.world.box_free(c + Vec3::Y * (HALF.y + 0.01), HALF), "{}: its middle is inside something", post.id);
    }
}

#[test]
fn windbreak_stops_sight_but_the_gate_stays_open() {
    let l = level();
    for (x, clear) in [(36., false), (53., false), (11., true)] {
        assert_eq!(l.world.line_of_sight(design(x, -0.65, 1.58), design(x, 0.52, 1.58)), clear);
    }
}

#[test]
fn every_drawn_brush_has_art() {
    let (l, art) = build_art();
    let FrontArt { yard, pieces, .. } = &art;
    for b in &l.world.brushes {
        if !matches!(b.kind, BrushKind::Solid | BrushKind::SolidNonWalkable)
            || b.look == crate::movement::collision::Look::Invisible
        {
            continue;
        }
        let drawn = yard.pieces.iter().any(|p| p.min == b.min && p.max == b.max)
            || pieces.iter().any(|p| p.min == b.min && p.max == b.max)
            // a solid part of a tree, a lamp post, a van (`layout::bumps`)
            || pieces.iter().any(|p| {
                matches!(p.role, layout::FrontRole::Equipment(_) | layout::FrontRole::Fit(..))
                    && b.min.cmpge(p.min - Vec3::splat(0.12)).all()
                    && b.max.cmple(p.max + Vec3::splat(0.12)).all()
            });
        assert!(drawn, "{:?} {:?} has no art", b.look, dbox(b));
    }
}

#[test]
fn nothing_static_overlaps_the_port_lanes_cranes_or_trucks_at_rest() {
    // a smoke test of the layout against the movers' footprints: covered tick by tick below
    let l = level();
    assert!(!statics(&l).is_empty());
}

// ---------------------------------------------------------------------------------------------- walking

/// Walks the real character controller through `pts` (design x, y) from `from` (design, feet), jumping when it stalls;
/// returns the state at the end. Asserts it reaches each point in time and never stands inside anything.
fn follow(l: &Level, from: Vec3, pts: &[(f32, f32)]) -> MoveState {
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(design(from.x, from.y, from.z), data.movement.jetpack.fuel_s);
    let dt = 1.0 / 60.0;
    for &(x, y) in pts {
        let mut stalled = 0;
        let mut ticks = 0;
        loop {
            let here = Vec2::new(st.pos.x, -st.pos.z);
            let to = Vec2::new(x, y) - here;
            if to.length() < 0.4 {
                break;
            }
            ticks += 1;
            assert!(ticks < 60 * 30, "stuck at {here} (z {}) on the way to ({x}, {y})", st.pos.y);
            let yaw = design_yaw(to.y.atan2(to.x).to_degrees());
            let before = st.pos;
            let jump = stalled > 20;
            if jump {
                stalled = 0;
            }
            let input = InputFrame {
                movement: Vec2::Y,
                yaw,
                pitch: 0.0,
                buttons: Buttons(if jump { Buttons::JUMP } else { 0 }),
                ..Default::default()
            };
            step(&data, l, &mut st, &input, &mods, dt);
            assert!(!inside_solid(l, &st), "inside something at {} on the way to ({x}, {y})", st.pos);
            let moved = Vec2::new(st.pos.x - before.x, st.pos.z - before.z).length();
            if moved < 0.5 * dt {
                stalled += 1;
            } else {
                stalled = 0;
            }
        }
    }
    st
}

fn feet_z(st: &MoveState) -> f32 {
    st.pos.y
}

#[test]
fn from_the_depots_verge_through_a_depot_to_the_court_and_the_gate() {
    let l = level();
    let st = follow(
        &l,
        Vec3::new(25.75, -55.0, 0.0),
        &[(25.75, -50.0), (25.75, -44.0), (42.0, -39.0), (48.0, -39.0), (52.5, -36.0), (52.5, -20.0), (52.5, -6.0)],
    );
    assert!(feet_z(&st).abs() < 0.3);
}

#[test]
fn from_the_gate_into_the_yard_and_on_into_the_block() {
    let l = level();
    let st = follow(
        &l,
        Vec3::new(52.5, -6.0, 0.0),
        &[
            (60.0, -3.0),
            (94.0, -1.0),
            (94.0, 3.0),
            (99.0, 20.0),
            (99.0, 25.0),
            (103.0, 25.0),
            (108.0, 25.0),
            (116.0, 22.0),
            (121.0, 22.0),
        ],
    );
    assert!(feet_z(&st).abs() < 0.3);
}

#[test]
fn from_the_block_up_a_quay_crane_to_its_seaward_beam() {
    let l = level();
    let cx = layout::STS_X[0];
    let x0 = layout::tower_x(cx);
    let (a, b) = (44.62, 45.68);
    let (w, e0, e1) = (x0 + 0.6, x0 + 1.2, x0 + 4.8);
    let mut pts = vec![(116.0, 30.0), (116.0, 43.0), (x0 - 1.0, 44.6), (w, a)];
    for k in 0..5 {
        if k % 2 == 0 {
            pts.extend([(e0, a), (e1, a), (e1 + 0.6, a)]);
            if k < 4 {
                pts.push((e1 + 0.6, b));
            }
        } else {
            pts.extend([(e1, b), (e0, b), (w, b), (w, a)]);
        }
    }
    // round the south-west leg on the land beam, along the cross beam, round the seaward leg
    let lx = cx - layout::STS_HALF_SPAN;
    pts.extend([(e1 + 0.6, 46.0), (e1 + 0.6, 48.3), (lx, 49.5), (lx, 57.5), (lx + 2.9, 58.2), (lx + 2.9, 59.5)]);
    let st = follow(&l, Vec3::new(121.0, 22.0, 0.0), &pts);
    assert!((feet_z(&st) - layout::STS_SILL.1).abs() < 0.1, "on the sill beam: {}", feet_z(&st));
}

#[test]
fn a_jet_from_the_seaward_beam_reaches_the_deck() {
    let l = level();
    let data = GameData::embedded();
    let x = layout::STS_X[0] - 1.6;
    let st = MoveState::spawn(design(x, layout::STS_RAILS.1, layout::STS_SILL.1), data.movement.jetpack.fuel_s);
    let ticks = run(&l, st, Vec2::Y, design_yaw(90.0), jump_then_jet, 4.0);
    let end = ticks.last().unwrap();
    assert!(ticks.iter().all(|s| !inside_solid(&l, s)));
    assert!(-end.pos.z > layout::HULL.y0 && end.pos.y > layout::DECK_Z - 0.1, "fell short: {}", end.pos);
}

#[test]
fn up_the_gangway_and_across_the_deck_into_the_well() {
    let l = level();
    let st = follow(
        &l,
        Vec3::new(133.0, 58.0, 0.0),
        &[
            (133.0, 63.6),
            (135.6, 64.0),
            (155.6, 64.0),
            (157.0, 64.2),
            (157.0, 65.7),
            (168.2, 65.7),
            (168.2, 80.0),
            (175.0, 80.0),
        ],
    );
    assert!((feet_z(&st) - layout::COVER_Z).abs() < 0.1, "in the well: {}", feet_z(&st));
}

#[test]
fn up_the_accommodation_to_both_decks() {
    let l = level();
    let st = follow(&l, Vec3::new(140.5, 66.0, layout::DECK_Z), &[(138.3, 66.0), (138.3, 72.0)]);
    assert!((feet_z(&st) - 14.8).abs() < 0.1, "deck 1: {}", feet_z(&st));
    let st = follow(&l, Vec3::new(140.5, 94.2, layout::DECK_Z), &[(138.3, 94.2), (138.3, 89.3), (138.3, 84.0)]);
    assert!((feet_z(&st) - 17.6).abs() < 0.1, "deck 2: {}", feet_z(&st));
}

#[test]
fn ship_routes_connect_both_hatches_and_the_east_crane() {
    let l = level();
    let mut path = vec![(181., 71.2), (191.7, 71.2), (191.7, 74.3), (196., 74.3), (196., 88.2), (207., 88.2)];
    for _ in 0..2 {
        let st = follow(&l, Vec3::new(path[0].0, path[0].1, layout::DECK_Z), &path[1..]);
        assert!((feet_z(&st) - layout::DECK_Z).abs() < 0.1);
        path.reverse();
    }
    let st = follow(&l, Vec3::new(209.8, 59.5, 13.6), &[(209.8, 69.)]);
    assert!((feet_z(&st) - layout::DECK_Z).abs() < 0.2 || (feet_z(&st) - layout::COVER_Z).abs() < 0.2);
    for z in [12., 14.8, 17.6] {
        let st = follow(&l, Vec3::new(138., 80., z), &[(132., 80.)]);
        assert!((feet_z(&st) - z).abs() < 0.1);
    }
}

#[test]
fn sanderling_has_a_sampling_route_and_a_lower_return() {
    let l = level();
    for (z, from, to, y) in [(12.7, 165.5, 180.2, 73.55), (3.6, 191.2, 197.0, 88.1)] {
        for (start, end) in [(from, to), (to, from)] {
            let st = follow(&l, Vec3::new(start, y, z), &[(end, y)]);
            assert!((feet_z(&st) - z).abs() < 0.1);
        }
    }
}

#[test]
fn up_onto_the_forecastle() {
    let l = level();
    let st = follow(&l, Vec3::new(223.0, 66.0, layout::DECK_Z), &[(221.0, 67.0), (221.0, 71.0), (227.0, 71.0)]);
    assert!((feet_z(&st) - layout::FORECASTLE.1).abs() < 0.1, "{}", feet_z(&st));
}

#[test]
fn both_rear_stairs_connect_to_the_original_decks() {
    let l = level();
    for (foot, deck) in [(43.3, 14.0), (61.7, 91.0)] {
        let st = follow(&l, Vec3::new(foot, -46.65, 0.0), &[(deck, -46.65), (deck, -42.0)]);
        assert!((feet_z(&st) - 3.3).abs() < 0.1, "{}", feet_z(&st));
    }
}

#[test]
fn up_a_depots_stair_onto_its_storage_deck() {
    let l = level();
    let st = follow(&l, Vec3::new(16.5, -33.0, 0.0), &[(13.7, -32.0), (13.7, -41.0)]);
    assert!((feet_z(&st) - 3.3).abs() < 0.1, "{}", feet_z(&st));
    let st = follow(&l, Vec3::new(88.0, -31.5, 0.0), &[(91.3, -32.0), (91.3, -41.0)]);
    assert!((feet_z(&st) - 3.3).abs() < 0.1, "{}", feet_z(&st));
}

#[test]
fn a_jet_from_a_booth_reaches_the_gate_canopy() {
    let l = level();
    let data = GameData::embedded();
    let st = MoveState::spawn(design(61.9, -6.0, layout::BOOTH_H), data.movement.jetpack.fuel_s);
    let ticks = run(&l, st, Vec2::Y, design_yaw(180.0), jump_then_jet, 4.0);
    let end = ticks.last().unwrap();
    assert!((end.pos.y - layout::CANOPY_Z.1).abs() < 0.1 && end.pos.x < layout::CANOPY.x1, "fell short: {}", end.pos);
}

#[test]
fn a_jet_from_a_four_high_stack_reaches_a_resting_gantrys_beam() {
    let l = level();
    let p = port::port();
    let rest = p.data.gantry_sites[1].rest_y;
    let high = p.data.gantry.high_m;
    let t = (0..(p.period as usize * 4))
        .map(|i| i as f32 * 0.25)
        .find(|&t| {
            let c = p.pose(t).cranes[1];
            (c.drive - rest).abs() < 1e-3
                && (c.hoist - high).abs() < 1e-3
                && (p.pose(t + 4.0).cranes[1].drive - rest).abs() < 1e-3
        })
        .expect("the north gantry rests at some time");
    l.world.set_scripted(port::brushes(p, t), vec![]);
    let data = GameData::embedded();
    // on the stack's south end, just short of the gantry's south beam: jet straight up past it, then north onto it
    let beam_south = rest - port::gantry::HALF_DEPTH;
    let st = MoveState::spawn(design(130.7, beam_south - 1.0, 10.4), data.movement.jetpack.fuel_s);
    let up = run(&l, st, Vec2::ZERO, design_yaw(90.0), jump_then_jet, 1.2);
    let over = run(&l, *up.last().unwrap(), Vec2::Y, design_yaw(90.0), |i| jump_then_jet(i + 100), 0.45);
    let land = run(&l, *over.last().unwrap(), Vec2::ZERO, design_yaw(90.0), |_| 0, 2.0);
    let top = port::gantry::BEAMS.1;
    let stood = up.iter().chain(&over).chain(&land).any(|s| (s.pos.y - top).abs() < 0.05 && s.vel.y.abs() < 0.1);
    let end = land.last().unwrap();
    assert!(
        stood,
        "never stood on the beam: up to {}, over to {}, ends at {}",
        up.last().unwrap().pos,
        over.last().unwrap().pos,
        end.pos
    );
}

// ---------------------------------------------------------------------------------------------- the port

#[test]
fn the_port_loop_works_out() {
    let p = port::port();
    assert_eq!(p.plan_bad, 0, "crane visits that found both full or both empty");
    for c in &p.cranes {
        assert!(c.problems.is_empty(), "{:?}: {:?}", c.crane, c.problems);
    }
    // every gantry serves an even number of trips, so its box comes round
    for g in 0..2 {
        assert_eq!(p.data.port_run.gantry_of_trip.iter().filter(|x| **x == g).count() % 2, 0);
    }
    // about six trucks on the map at once
    let most = (0..(p.period as usize)).map(|t| p.pose(t as f32).trucks.iter().flatten().count()).max().unwrap_or(0);
    assert!((4..=9).contains(&most), "{most} trucks at once");
}

#[test]
fn every_crane_latches_while_its_truck_stands_under_it() {
    let p = port::port();
    for (j, pl) in p.placed.iter().enumerate() {
        let Some(g) = pl.gantry else { continue };
        for s in &p.trips[pl.trip].stops {
            let crane = match s.what {
                super::data::StopKind::Gantry => port::Crane::Gantry(g),
                super::data::StopKind::StsWest => port::Crane::Sts(0),
                super::data::StopKind::StsEast => port::Crane::Sts(1),
                _ => continue,
            };
            let cl = p.cranes.iter().find(|c| c.crane == crane).unwrap();
            let latch = cl.latches.iter().find(|(t, _)| *t == j).map(|l| l.1).expect("a latch per visit");
            let tau = (latch - pl.start).rem_euclid(p.period);
            assert!(tau > s.from && tau < s.to, "trip {j} at {crane:?}: latches at {tau}, stands {}..{}", s.from, s.to);
            // and the spreader is over the truck then
            let pose = p.pose(latch - 0.5);
            let c = pose.cranes[Crane::ALL.iter().position(|c| *c == crane).unwrap()];
            assert!(
                (c.trolley - cl.site.lane).abs() < 1e-2 && (c.drive - cl.site.job_drive).abs() < 1e-2,
                "{crane:?} not over trip {j}"
            );
        }
    }
}

use port::Crane;

/// Every moment two trucks overlap or a truck runs into the map (every `step` seconds, at most `max`).
fn truck_hits(p: &Port, l: &Level, step: f32, max: usize) -> Vec<String> {
    let st: Vec<Obb> = statics(l).into_iter().map(|(a, b)| Obb::aabb(a, b)).collect();
    let mut bad = Vec::new();
    for (t, pieces) in samples(p, step) {
        let trucks: Vec<(usize, Obb)> = pieces
            .iter()
            .enumerate()
            .filter(|(_, (r, _, _))| is_truck(*r))
            .filter_map(|(i, (_, s, _))| Obb::of(s).map(|o| (i / port::TRUCK_PIECES, o)))
            .collect();
        let pose = p.pose(t);
        let who = |slot: usize| match &pose.trucks[slot] {
            Some((j, _, _)) => format!(
                "slot {slot} (placed {j}, trip {}, {:.1} s in)",
                p.placed[*j].trip,
                (t - p.placed[*j].start).rem_euclid(p.period)
            ),
            None => format!("slot {slot}"),
        };
        for (i, (si, a)) in trucks.iter().enumerate() {
            for (sj, b) in &trucks[i + 1..] {
                if si != sj && a.hits(b, 0.0) {
                    bad.push(format!("t {t:.1}: {} and {} meet at {}", who(*si), who(*sj), a.mid));
                }
            }
            for s in &st {
                if a.hits(s, 0.01) {
                    bad.push(format!("t {t:.1}: {} runs into {:?} at {}", who(*si), (s.mid, s.half, s.z), a.mid));
                }
            }
        }
        if bad.len() > max {
            break;
        }
    }
    bad
}

/// Every moment a crane part runs into the map or a truck.
fn crane_hits(p: &Port, l: &Level, step: f32, max: usize) -> Vec<String> {
    let st: Vec<Obb> = statics(l).into_iter().map(|(a, b)| Obb::aabb(a, b)).collect();
    let mut bad = Vec::new();
    for (t, pieces) in samples(p, step) {
        let obbs: Vec<(usize, PortRole, Obb)> =
            pieces.iter().enumerate().filter_map(|(i, (r, s, _))| Obb::of(s).map(|o| (i, *r, o))).collect();
        for (i, r, o) in obbs.iter().filter(|(_, r, _)| !is_truck(*r)) {
            for s in &st {
                if o.hits(s, 0.01) {
                    bad.push(format!("t {t:.1}: piece {i} {r:?} at {} runs into {:?}", o.mid, (s.mid, s.half, s.z)));
                }
            }
            for (j, tr, to) in obbs.iter().filter(|(_, r, _)| is_truck(*r)) {
                if o.hits(to, 0.01) {
                    bad.push(format!(
                        "t {t:.1}: piece {i} {r:?} at {} runs into slot {}'s {tr:?} at {}",
                        o.mid,
                        j / port::TRUCK_PIECES,
                        to.mid
                    ));
                }
            }
        }
        if bad.len() > max {
            break;
        }
    }
    bad
}

#[test]
fn no_two_trucks_ever_meet_and_none_runs_into_the_map() {
    let bad = truck_hits(port::port(), &level(), 0.1, 20);
    assert!(
        bad.is_empty(),
        "{}",
        bad.join(
            "
"
        )
    );
}

#[test]
fn no_crane_part_runs_into_the_map_or_a_truck() {
    let bad = crane_hits(port::port(), &level(), 0.25, 20);
    assert!(
        bad.is_empty(),
        "{}",
        bad.join(
            "
"
        )
    );
}

/// For tuning the port's numbers without a rebuild: builds the port from the RON on disk (`HF_RON`, default the
/// game's) and prints the loop, the crane problems and every clash.
/// `cargo test -p vetf_sim --lib harbour_front::tests::port_report -- --ignored --nocapture`
#[test]
#[ignore = "a tuning report"]
fn port_report() {
    let path = std::env::var("HF_RON").unwrap_or_else(|_| {
        format!("{}/../../../../assets/data/new_maps/harbour_front.ron", env!("CARGO_MANIFEST_DIR"))
    });
    let data: super::data::PortData = ron::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let p = Port::build(data);
    println!("period {} s, {} slots, plan_bad {}", p.period, p.slots, p.plan_bad);
    for (i, t) in p.trips.iter().enumerate() {
        let stops: Vec<String> = t.stops.iter().map(|s| format!("{:?} {:.1}..{:.1}", s.what, s.from, s.to)).collect();
        println!("trip {i}: {:.1} s, stops {}", t.duration(), stops.join(", "));
    }
    for (j, pl) in p.placed.iter().enumerate() {
        println!("placed {j}: trip {} slot {} start {:.1} gantry {:?}", pl.trip, pl.slot, pl.start, pl.gantry);
    }
    let most = (0..(p.period as usize)).map(|t| p.pose(t as f32).trucks.iter().flatten().count()).max().unwrap_or(0);
    println!("at most {most} trucks on the map at once");
    for c in &p.cranes {
        for pr in &c.problems {
            println!("PROBLEM {pr}");
        }
        if !c.problems.is_empty() || std::env::var("HF_LEGS").is_ok() {
            let mut t = c.origin;
            println!("{:?} from {:.1}, latches {:?}", c.crane, c.origin, c.latches);
            for l in &c.legs {
                println!(
                    "  {t:7.1} +{:5.2}  drive {:6.1}->{:6.1} trolley {:6.1}->{:6.1} hoist {:5.1}->{:5.1} carry {:?} spot {:?}",
                    l.secs, l.drive.0, l.drive.1, l.trolley.0, l.trolley.1, l.hoist.0, l.hoist.1, l.carry, l.spot
                );
                t += l.secs;
            }
        }
    }
    let l = level();
    for s in truck_hits(&p, &l, 0.1, 40) {
        println!("TRUCK {s}");
    }
    for s in crane_hits(&p, &l, 0.25, 40) {
        println!("CRANE {s}");
    }
}

#[test]
fn no_spawn_is_ever_in_a_truck_or_crane_path() {
    let p = port::port();
    let f = front();
    let mut spawns: Vec<Vec3> = level().spawns.iter().map(|s| s.pos).collect();
    for live in 0..f.posts.len() {
        for team in [Team::A, Team::B] {
            spawns.extend(f.spawns(team, live).into_iter().map(|(p, _)| p));
        }
    }
    let boxes: Vec<Obb> = spawns
        .iter()
        .map(|s| {
            let (x, y) = (s.x, -s.z);
            Obb::aabb(Vec3::new(x - 1.0, y - 1.0, s.y), Vec3::new(x + 1.0, y + 1.0, s.y + 1.8))
        })
        .collect();
    for (t, pieces) in samples(p, 0.5) {
        for (r, s, _) in &pieces {
            let Some(o) = Obb::of(s) else { continue };
            for b in &boxes {
                assert!(!o.hits(b, 0.0), "t {t}: a {r:?} runs through the spawn at {}", b.mid);
            }
        }
    }
}

#[test]
fn movers_are_a_pure_function_of_the_tick() {
    let a = scripted_at(&crate::raid_clock::RaidTime::new(12_345, 60.0)).unwrap();
    let b = scripted_at(&crate::raid_clock::RaidTime::new(12_345, 60.0)).unwrap();
    assert_eq!(a.0, b.0);
    assert_eq!(a.1, b.1);
    // and the loop comes round to the tick
    let period_ticks = (port::port().period * 60.0).round() as u32;
    let c = port::brushes_at(7 + period_ticks, 60.0);
    let d = port::brushes_at(7, 60.0);
    assert_eq!(c.0, d.0);
    // nothing moves more than a truck or a crane can in a tick
    for t in (0..period_ticks).step_by(37) {
        for m in port::brushes_at(t, 60.0).1 {
            assert!(m.length() < 0.25, "tick {t}: a mover jumps {m}");
        }
    }
}

// ---------------------------------------------------------------------------------------------- pushing

/// A floor, and a box that slides along x into a player standing on it: the player is shoved ahead, never inside.
#[test]
fn a_moving_box_shoves_a_player_ahead_of_it() {
    let mut world = CollisionWorld::default();
    world.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
    let l = Level { name: "push".into(), world, ziplines: vec![], spawns: vec![], kill_y: -10.0, doors: vec![] };
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(Vec3::new(0.0, 0.0, 0.0), data.movement.jetpack.fuel_s);
    let v = 0.1;
    let truck = |x: f32| Brush::cuboid(Vec3::new(x - 3.0, 0.0, -1.25), Vec3::new(x, 3.0, 1.25), BrushKind::Solid);
    for tick in 0..200 {
        let x = -2.0 + v * tick as f32;
        l.world.set_scripted(vec![truck(x)], vec![Vec3::X * v]);
        step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / 60.0);
        assert!(!inside_solid(&l, &st), "tick {tick}: inside the box at {}", st.pos);
        if x > 0.0 {
            assert!(st.pos.x >= x + 0.3, "tick {tick}: not ahead of the box ({} against {x})", st.pos.x);
        }
    }
}

/// The same box running a player into a wall: they come out at its side, never inside either.
#[test]
fn a_moving_box_shoves_a_pinned_player_aside() {
    let mut world = CollisionWorld::default();
    world.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
    world.push(Brush::cuboid(Vec3::new(3.0, 0.0, -10.0), Vec3::new(4.0, 4.0, 10.0), BrushKind::Solid));
    let l = Level { name: "pin".into(), world, ziplines: vec![], spawns: vec![], kill_y: -10.0, doors: vec![] };
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(Vec3::new(2.0, 0.0, 0.3), data.movement.jetpack.fuel_s);
    let v = 0.1;
    let truck =
        |x: f32| Brush::cuboid(Vec3::new(x - 3.0, 0.0, -1.25), Vec3::new(x.min(2.99), 3.0, 1.25), BrushKind::Solid);
    for tick in 0..60 {
        let x = 0.0 + v * tick as f32;
        l.world.set_scripted(vec![truck(x)], vec![if x < 2.99 { Vec3::X * v } else { Vec3::ZERO }]);
        step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / 60.0);
        assert!(!inside_solid(&l, &st), "tick {tick}: inside something at {}", st.pos);
    }
    assert!(st.pos.z.abs() > 1.25, "moved out to the side: {}", st.pos);
}

/// On the real map: a player standing in the east-bound lane as trucks come by is never inside a truck.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_harbour_front --features slow-tests")]
fn players_in_a_truck_lane_are_pushed_never_trapped() {
    let l = build().unwrap();
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let hz = 60.0;
    let p = port::port();
    for &(x, y) in &[(30.0, -8.3), (115.0, 20.0), (190.0, 51.0), (158.0, 30.0)] {
        let mut st = MoveState::spawn(design(x, y, 0.0), data.movement.jetpack.fuel_s);
        // two trucks' worth of the loop
        for tick in 0..(2.0 * p.data.port_run.spacing_s * hz) as u32 {
            l.pose_scripted(tick, hz);
            step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / hz);
            assert!(!inside_solid(&l, &st), "from ({x}, {y}), tick {tick}: inside something at {}", st.pos);
        }
    }
    let _ = truck::BODY;
}

// ---------------------------------------------------------------------------------------------- V2: what fills it

/// What was placed by hand: fittings, equipment, vehicles.
fn placed(r: layout::FrontRole) -> bool {
    matches!(r, layout::FrontRole::Fit(..) | layout::FrontRole::Equipment(_) | layout::FrontRole::BlankBox)
}

#[test]
fn nothing_placed_stands_inside_anything_else() {
    let (_, art) = build_art();
    let boxes: Vec<_> = art
        .pieces
        .iter()
        .filter(|p| p.look != crate::movement::collision::Look::Invisible)
        .map(|p| (p.role, p.min, p.max, p.ramp))
        .collect();
    let mut bad = Vec::new();
    let show =
        |a: Vec3, b: Vec3| format!("({:.2}, {:.2}, {:.2})..({:.2}, {:.2}, {:.2})", a.x, -b.z, a.y, b.x, -a.z, b.y);
    let yard = art.yard.pieces.iter().map(|p| (format!("yard {:?}", p.role), p.min, p.max, p.ramp));
    let all: Vec<_> = boxes.iter().map(|b| (format!("{:?}", b.0), b.1, b.2, b.3)).chain(yard).collect();
    for (i, p) in boxes.iter().enumerate().filter(|(_, b)| placed(b.0)) {
        for (j, q) in all.iter().enumerate() {
            if i == j || (j < boxes.len() && placed(boxes[j].0) && j < i) {
                continue;
            }
            let over = p.2.min(q.2) - p.1.max(q.1);
            // under a stair's low end is inside its box, not inside it: only its upper part counts there
            let slack = if q.3.is_some() { 0.6 } else { 0.02 };
            if over.min_element() > slack {
                bad.push(format!("{:?} {} is in {} {}", p.0, show(p.1, p.2), q.0, show(q.1, q.2)));
            }
        }
    }
    assert!(bad.is_empty(), "{} overlaps:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn every_door_is_clear_on_both_sides() {
    let (l, art) = build_art();
    let mut bad = Vec::new();
    for o in art.openings.iter().filter(|o| o.kind != harbour_yard::OpeningKind::Window) {
        let mid = (o.min + o.max) / 2.0;
        let thin_x = o.max.x - o.min.x < o.max.z - o.min.z;
        let out = if thin_x { Vec3::X } else { Vec3::Z };
        for d in [-0.9, -0.5, 0.0, 0.5, 0.9] {
            let c = Vec3::new(mid.x, o.min.y + HALF.y + 0.05, mid.z) + out * d;
            if !l.world.box_free(c, HALF) {
                bad.push(format!("{:?} at ({:.1}, {:.1}, {:.1}): blocked {d} m off", o.kind, mid.x, -mid.z, o.min.y));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Every loot spot stands on a floor with nothing in it.
#[test]
fn every_loot_spot_stands_clear() {
    let l = level();
    let path = format!("{}/../../../../assets/maps/harbour_front/loot.ron", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let mut bad = Vec::new();
    for line in text.lines().filter(|t| t.trim_start().starts_with("(id: ") && t.contains("position: [")) {
        let id = line.split('"').nth(1).unwrap();
        let at = line.split("position: [").nth(1).unwrap().split(']').next().unwrap();
        let v: Vec<f32> = at.split(',').map(|s| s.trim().parse().unwrap()).collect();
        let p = design(v[0], v[1], v[2]);
        let half = Vec3::new(0.2, 0.25, 0.2);
        if !l.world.box_free(p + Vec3::Y * 0.3, half) {
            bad.push(format!("{id}: something stands at {v:?}"));
        }
        let t = l.world.trace_box(p + Vec3::Y * 0.3, p - Vec3::Y * 0.5, Vec3::new(0.2, 0.05, 0.2));
        if !t.hit() || (t.end.y - 0.05 - p.y).abs() > 0.08 {
            bad.push(format!("{id}: the floor is not at {v:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn v2_routes_join_the_new_ground() {
    let l = level();
    // the depots' strip, past the time clock, round the changing rooms to the canteen, through it to the street
    let st = follow(
        &l,
        Vec3::new(96.0, -54.0, 0.0),
        &[
            (103.0, -53.4),
            (107.5, -53.4),
            (107.3, -40.0),
            (125.3, -38.0),
            (125.3, -33.6),
            (123.7, -32.9),
            (123.7, -31.4),
            (118.0, -28.6),
            (118.0, -20.0),
        ],
    );
    assert!(feet_z(&st).abs() < 0.1);
    // the street up the truck road into the Backreach, through the workshop, the back lane to Berth 0
    let st = follow(
        &l,
        Vec3::new(155.0, -5.0, 0.0),
        &[
            (163.0, 5.0),
            (163.0, 18.0),
            (170.0, 18.5),
            (174.5, 20.0),
            (183.4, 23.0),
            (183.0, 26.0),
            (188.5, 26.0),
            (188.5, 29.0),
            (196.8, 33.0),
            (197.0, 41.6),
            (234.0, 41.6),
            (252.0, 39.6),
            (252.0, 43.0),
            (257.5, 48.8),
            (262.0, 50.8),
            (264.8, 50.8),
        ],
    );
    assert!(feet_z(&st).abs() < 0.1);
    // down into the pit by one stair and out by the other
    let st = follow(
        &l,
        Vec3::new(264.8, 48.8, 0.0),
        &[(266.4, 46.6), (266.4, 44.6), (276.0, 44.6), (276.2, 52.6), (275.9, 54.8)],
    );
    assert!((feet_z(&st) - layout::areas::PIT_Z).abs() < 0.1, "{}", feet_z(&st));
    let st = follow(&l, Vec3::new(275.9, 54.8, -4.2), &[(284.9, 54.8), (284.9, 56.8), (279.8, 56.8), (279.8, 60.0)]);
    assert!(feet_z(&st).abs() < 0.1, "{}", feet_z(&st));
    // the Town Steps, from the strip to the square
    let st = follow(&l, Vec3::new(53.0, -56.0, 0.0), &[(53.0, -67.0), (53.0, -76.0)]);
    assert!((feet_z(&st) - layout::town::SQUARE_Z).abs() < 0.1, "{}", feet_z(&st));
    // the harbour master's, by the stair in the freight shed
    let st = follow(&l, Vec3::new(36.2, -27.9, 0.0), &[(43.8, -27.9), (43.8, -26.0), (41.6, -24.6)]);
    assert!((feet_z(&st) - 3.3).abs() < 0.1, "{}", feet_z(&st));
}

#[test]
fn the_ships_lower_hold_and_its_second_gangway() {
    let l = level();
    let st = follow(
        &l,
        Vec3::new(205.0, 60.0, 0.0),
        &[(205.0, 63.6), (202.4, 64.0), (182.4, 64.0), (181.0, 64.2), (181.0, 66.0)],
    );
    assert!((feet_z(&st) - layout::DECK_Z).abs() < 0.1, "{}", feet_z(&st));
    // down to the engine, through the bulkhead, up out of the cargo hold
    let st = follow(
        &l,
        Vec3::new(174.0, 85.7, layout::HOLD_Z),
        &[(184.8, 85.7), (191.8, 84.6), (191.8, 80.2), (196.6, 80.2), (196.6, 74.3)],
    );
    assert!((feet_z(&st) - layout::LOWER_Z).abs() < 0.1, "{}", feet_z(&st));
    let st = follow(&l, Vec3::new(196.6, 74.3, layout::LOWER_Z), &[(206.8, 74.3)]);
    assert!((feet_z(&st) - layout::HOLD_Z).abs() < 0.1, "{}", feet_z(&st));
}

#[test]
fn up_the_gantrys_stair_tower_onto_its_beam() {
    let l = level();
    let (a, b) = (19.92, 20.98);
    let (w, e) = (143.3, 148.1);
    let mut pts = vec![(149.6, 18.95), (149.4, a)];
    for f in 0..5 {
        if f % 2 == 0 { pts.extend([(w, a), (w, if f < 4 { b } else { a })]) } else { pts.extend([(e, b), (e, a)]) }
    }
    pts.push((142.0, a));
    let st = follow(&l, Vec3::new(150.0, 22.5, 0.0), &pts);
    assert!((feet_z(&st) - 14.0).abs() < 0.1, "{}", feet_z(&st));
}

fn assets_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
}

/// The level with its dressing on, as the game loads it.
fn dressed() -> Level {
    use vetf_sim::build_mode::{BuilderData, layer};
    let root = assets_root();
    let mut l = level();
    let doc = layer::load_base(&root, MAP_ID).expect("the dressing loads").expect("there is a dressing");
    let applied = layer::apply_to_level(&mut l, &doc, &BuilderData::embedded(), &root).expect("the dressing applies");
    assert!(applied.kit_problems.is_empty(), "{:?}", applied.kit_problems);
    l
}

/// The dressing (`dressing/*.ron`) breaks none of the kit's rules, and nothing in it stands in the map or in another
/// piece.
#[test]
fn the_dressing_is_clean() {
    use vetf_sim::build_mode::layer;
    register();
    let report = vetf_sim::kit::check::check_map(&assets_root(), MAP_ID).expect("the check runs");
    let problems: Vec<String> = report
        .diagnostics
        .iter()
        .map(|d| format!("{} {} {:?}: {}", d.severity, d.code, d.item_id, d.message))
        .collect();
    assert!(report.ok && problems.is_empty(), "{}", problems.join("\n"));

    let l = level();
    let doc = layer::load_base(&assets_root(), MAP_ID).unwrap().unwrap();
    let mut bad = Vec::new();
    let mut boxes: Vec<(String, Vec3, Vec3)> = Vec::new();
    for p in doc.pieces.iter().filter(|p| p.kit != "building_shell") {
        let [x, y, z] = p.position;
        let [len, wid, h] = p.dimensions_m.expect("a size");
        let (s, c) = (p.yaw_deg as f32).to_radians().sin_cos();
        let (len, wid, h) = (len as f32, wid as f32, h as f32);
        let half = Vec3::new((c * len).abs() + (s * wid).abs(), h - 0.12, (s * len).abs() + (c * wid).abs()) / 2.0;
        let half = (half - Vec3::new(0.04, 0.0, 0.04)).max(Vec3::splat(0.01));
        let at = design(x as f32, y as f32, z as f32) + Vec3::Y * (half.y + 0.06);
        if !l.world.box_free(at, half) {
            bad.push(format!("{} at ({x}, {y}, {z}) stands in the map", p.id));
        }
        // a small thing must lie on something
        let t = l.world.trace_box(at, at - Vec3::Y * (half.y + 0.5), Vec3::new(0.05, 0.02, 0.05));
        if !t.hit() || (t.end.y - 0.02 - z as f32).abs() > 0.06 {
            bad.push(format!("{} at ({x}, {y}, {z}) has no floor under it", p.id));
        }
        for (id, lo, hi) in &boxes {
            if ((at + half).min(*hi) - (at - half).max(*lo)).min_element() > 0.0 {
                bad.push(format!("{} stands in {id}", p.id));
            }
        }
        boxes.push((p.id.clone(), at - half, at + half));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// With the dressing on: into each house on the square, and the ways past the cars and the boats.
#[test]
fn the_dressed_map_walks() {
    let l = dressed();
    for (door, inside) in [(40.2, -86.4), (54.4, -84.6), (68.0, -85.6)] {
        let st = follow(&l, Vec3::new(54.0, -77.0, 3.6), &[(door, -81.0), (door, inside)]);
        assert!((feet_z(&st) - 3.6).abs() < 0.35, "into the house at x {door}: {}", feet_z(&st));
    }
    follow(&l, Vec3::new(142.0, -20.0, 0.0), &[(142.0, -45.0), (154.0, -45.0), (154.0, -24.0)]);
    // (round the stair up to the crew's deck)
    follow(&l, Vec3::new(125.9, 68.9, 12.0), &[(136.2, 68.9), (136.2, 65.75), (140.6, 65.75)]);
    follow(&l, Vec3::new(125.9, 90.9, 12.0), &[(136.2, 90.9), (136.2, 94.2), (140.6, 94.2)]);
}

// ---------------------------------------------------------------------------------------------- the sections

/// A map id's level with every dressing file of it on.
fn dressed_as(id: &str) -> Level {
    use vetf_sim::build_mode::{BuilderData, layer};
    register();
    let root = assets_root();
    let mut l = vetf_sim::maps::by_name(id).unwrap_or_else(|| panic!("{id} builds"));
    l.world.set_scripted(vec![], vec![]);
    let doc = layer::load_base(&root, id).expect("the dressing loads").expect("there is a dressing");
    let applied = layer::apply_to_level(&mut l, &doc, &BuilderData::embedded(), &root).expect("the dressing applies");
    assert!(applied.kit_problems.is_empty(), "{id}: {:?}", applied.kit_problems);
    l.world.build_index();
    l
}

/// Every section is registered, seats both teams on clear ground in its own area, and shares the port's name (so its
/// art, light, minimap and movers).
#[test]
fn every_section_seats_both_teams_in_its_area() {
    use super::sections::{DEFS, Sections};
    register();
    let data = Sections::embedded();
    assert_eq!(DEFS.map(|d| d.id.to_string()).to_vec(), data.sections.iter().map(|s| s.id.clone()).collect::<Vec<_>>());
    for s in &data.sections {
        let l = dressed_as(&s.id);
        assert_eq!(l.name, MAP_ID);
        let area = s.rects();
        for team in [Team::A, Team::B] {
            let at: Vec<Vec3> = l.spawns.iter().filter(|p| p.team == Some(team)).map(|p| p.pos).collect();
            assert!(at.len() >= 8, "{}: {} spawns for {team:?}", s.id, at.len());
            for p in at {
                let (x, y) = (p.x, -p.z);
                assert!(area.iter().any(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1), "{}: {p} is outside", s.id);
                assert!(l.world.box_free(p + Vec3::Y * (HALF.y + 0.03), HALF), "{}: {p} is not clear", s.id);
            }
        }
        // no spawn sees the other team's
        for a in l.spawns.iter().filter(|p| p.team == Some(Team::A)) {
            for b in l.spawns.iter().filter(|p| p.team == Some(Team::B)) {
                let up = Vec3::Y * 1.6;
                assert!(!l.world.line_of_sight(a.pos + up, b.pos + up), "{}: {} sees {}", s.id, a.pos, b.pos);
            }
        }
    }
}

/// Round every section, whatever a player could have walked through is shut by something they see: the clip is never
/// the only thing in the way, but on a truck's lane.
#[test]
fn every_section_is_shut_by_something_you_see() {
    use super::sections::Sections;
    let open = level();
    // the truck lanes' mouths: the clip alone (a truck drives through it), site fence on both sides
    let lanes: [(f32, f32, f32, f32); 4] =
        [(111.0, -1.0, 121.0, 1.0), (152.0, -1.0, 165.5, 1.0), (104.0, -11.5, 106.0, 0.5), (189.0, 47.5, 191.0, 62.5)];
    let mut bad = Vec::new();
    for s in &Sections::embedded().sections {
        let l = dressed_as(&s.id);
        let mut seen = l.clone();
        // without the section's own clip (a mesh gate stops players with a clip too: that one is seen)
        let own: Vec<(Vec3, Vec3)> = s.outline().iter().map(|r| r.bevy_box(-6.0, layout::CEILING)).collect();
        let n = seen.world.brushes.len();
        seen.world.brushes.retain(|b| !own.iter().any(|o| (b.min - o.0).length() + (b.max - o.1).length() < 1e-3));
        assert_eq!(n - seen.world.brushes.len(), own.len(), "{}: its clip", s.id);
        seen.world.build_index();
        for r in s.outline() {
            let along_x = r.x1 - r.x0 > r.y1 - r.y0;
            let len = if along_x { r.x1 - r.x0 } else { r.y1 - r.y0 };
            for i in 0..(len / 0.5) as usize {
                let t = i as f32 * 0.5 + 0.25;
                let (x, y) = if along_x { (r.x0 + t, (r.y0 + r.y1) / 2.0) } else { ((r.x0 + r.x1) / 2.0, r.y0 + t) };
                if lanes.iter().any(|q| x > q.0 && x < q.2 && y > q.1 && y < q.3) {
                    continue;
                }
                for z in [0.0, 1.8, 3.6, 7.8, 12.0, 14.4] {
                    let c = design(x, y, z) + Vec3::Y * (HALF.y + 0.1);
                    let d = if along_x { Vec3::Z } else { Vec3::X } * 0.75;
                    let clear = |w: &CollisionWorld| {
                        w.box_free(c - d, HALF) && w.box_free(c + d, HALF) && !w.trace_box(c - d, c + d, HALF).hit()
                    };
                    let floor = |q: Vec3| open.world.trace_box(q, q - Vec3::Y * 0.6, HALF).hit();
                    if clear(&open.world) && floor(c - d) && floor(c + d) {
                        assert!(!clear(&l.world), "{}: open at ({x}, {y}, {z})", s.id);
                        if clear(&seen.world) {
                            bad.push(format!("{} ({x:.1}, {y:.1}, {z})", s.id));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "only a clip stops a player at {} places:\n{}", bad.len(), bad.join("\n"));
}

/// No truck drives into what the dressing put down, on the whole port or in a section.
#[test]
fn no_truck_hits_the_dressing() {
    let mut bad = Vec::new();
    for id in std::iter::once(MAP_ID).chain(super::sections::DEFS.map(|d| d.id)) {
        let mut l = dressed_as(id);
        l.world.brushes.retain(|b| b.kind != BrushKind::PlayerClip);
        l.world.build_index();
        bad.extend(truck_hits(port::port(), &l, 0.1, 6).into_iter().map(|t| format!("{id}: {t}")));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ---------------------------------------------------------------------------------------------- the raid

/// Ground a player can walk to over the whole dressed port: a flood from Harbour Yard's spawns, one 0.2 m cell to the
/// next, straight on (under a low lintel) or a step's height up. The key: cell x, cell y, the floor in half metres.
const CELL: f32 = 0.2;
fn walked(l: &Level) -> std::collections::HashMap<(i32, i32, i32), f32> {
    let key = |p: Vec3| ((p.x / CELL).round() as i32, (-p.z / CELL).round() as i32, (p.y * 2.0).round() as i32);
    let mut seen = std::collections::HashMap::new();
    let mut queue = std::collections::VecDeque::new();
    for s in &l.spawns {
        if seen.insert(key(s.pos), s.pos.y).is_none() {
            queue.push_back(s.pos);
        }
    }
    while let Some(p) = queue.pop_front() {
        let k = key(p);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let to = Vec3::new((k.0 + dx) as f32 * CELL, p.y, -((k.1 + dy) as f32) * CELL);
            for rise in [0.03, 0.25, 0.5] {
                let up = Vec3::Y * (HALF.y + rise);
                if l.world.trace_box(p + up, to + up, HALF).hit() {
                    continue;
                }
                let t = l.world.trace_box(to + up, to + up - Vec3::Y * (rise + 0.55), HALF);
                if t.hit() && t.walkable {
                    let q = Vec3::new(to.x, t.end.y - HALF.y, to.z);
                    if seen.insert(key(q), q.y).is_none() {
                        queue.push_back(q);
                    }
                }
                break;
            }
        }
    }
    seen
}

/// Every drop, extract, switch and loot spot of the raid can be walked to; a side's free way out is far from where it
/// drops; a section leaves out what lies behind its gates.
#[test]
fn the_raid_can_be_walked() {
    use super::raid_plan::{RaidFile, plan};
    let l = dressed_as(MAP_ID);
    let p = plan(&l);
    let seen = walked(&l);
    // within `r` metres along the ground and 0.6 m of its height
    let near = |at: Vec3, r: f32| {
        let n = (r / CELL).ceil() as i32;
        let (x, y) = ((at.x / CELL).round() as i32, (at.y / CELL).round() as i32);
        (-n..=n).any(|i| {
            (-n..=n).any(|j| {
                (-2..=2).any(|k| {
                    let z = (at.z * 2.0).round() as i32 + k;
                    seen.get(&(x + i, y + j, z)).is_some_and(|f| (f - at.z).abs() < 0.6)
                })
            })
        })
    };
    let mut bad = Vec::new();
    for d in &RaidFile::embedded().drops {
        for &(x, y, z, _) in &d.points {
            let at = design(x, y, z) + Vec3::Y * (HALF.y + 0.03);
            let floor = l.world.trace_box(at, at - Vec3::Y * 0.2, HALF);
            if !l.world.box_free(at, HALF) || !floor.hit() || !near(Vec3::new(x, y, z), 0.5) {
                bad.push(format!("{} ({x}, {y}, {z})", d.id));
            }
        }
    }
    for x in &p.extracts {
        if !near(x.at, 1.0) {
            bad.push(format!("{} {}", x.id, x.at));
        }
    }
    for s in &p.switches {
        s.check().unwrap();
        if !near(s.point(), 1.0) {
            bad.push(format!("{} {:?}", s.id, s.at));
        }
    }
    let path = format!("{}/../../../../assets/maps/harbour_front/loot.ron", env!("CARGO_MANIFEST_DIR"));
    let loot = vetf_sim::build_mode::Placements::from_ron(&std::fs::read_to_string(path).unwrap()).unwrap();
    for s in &loot.loot_spots {
        let at = Vec3::new(s.position[0] as f32, s.position[1] as f32, s.position[2] as f32);
        // what lies on a rack, a crate or a stack is reached with a jump or the jetpack
        let high = s.loot_table == "shelf"
            || ["hf_stack_top", "hf_sts_w", "hf_sts_e", "hf_well", "hf_canopy"].contains(&s.id.as_str());
        if !high && !near(at, 1.2) {
            bad.push(format!("{} {at}", s.id));
        }
    }
    assert!(bad.is_empty(), "not reached on foot:\n{}", bad.join("\n"));
    for x in p.extracts.iter().filter(|x| x.kind == vetf_sim::raid::ExtractKind::Always) {
        for s in p.spawns.iter().filter(|s| s.side == x.for_side) {
            let d = Vec2::new(s.pos.x - x.at.x, -s.pos.z - x.at.y).length();
            assert!(d >= 115.0, "{} is {d:.0} m from a drop at {}", x.id, s.zone);
        }
    }
    let yard = plan(&vetf_sim::maps::by_name("harbour_front_yard").unwrap());
    assert!(yard.extracts.iter().all(|x| x.id == "X1") && yard.spawns.iter().all(|s| s.pos.x < 105.0));
}

/// What the dressing put down stands in the open: no piece of it reaches into the port's own walls and equipment.
#[test]
fn the_beam_pads_stand_clear() {
    let (bare, dressed) = (level(), dressed_as(MAP_ID));
    for x in &super::raid_plan::plan(&bare).extracts {
        let c = design(x.at.x, x.at.y, x.at.z);
        let new: Vec<_> = dressed
            .world
            .brushes
            .iter()
            .filter(|b| !bare.world.brushes.contains(b) && ((b.min + b.max) / 2.0).distance(c) < 4.5)
            .collect();
        assert!(!new.is_empty(), "{}: a pad stands there", x.id);
        for b in new {
            let (mid, half) = ((b.min + b.max) / 2.0, (b.max - b.min) / 2.0 - Vec3::splat(0.03));
            assert!(bare.world.box_free(mid + Vec3::Y * 0.04, half), "{}: {:?} stands in something", x.id, dbox(b));
        }
    }
}

/// What does not fill its box is solid only where it is drawn: a player walks under a tree and between a bus shelter's
/// ends, and still bumps into the trunk.
#[test]
fn a_tree_is_as_solid_as_its_trunk() {
    let l = level();
    let free = |x: f32, y: f32, z: f32| l.world.box_free(design(x, y, z) + Vec3::Y * (HALF.y + 0.03), HALF);
    // the round tree and the blossom at the back of the staff district (areas.rs)
    for (x, y, trunk) in [(127.0, -57.5, 2.7), (134.5, -57.0, 2.55)] {
        assert!(!free(x + trunk, y + trunk, 0.0), "no trunk at ({x}, {y})");
        for (dx, dy) in [(-1.3, 0.0), (1.3, 0.0), (0.0, 1.3), (1.0, 1.0)] {
            assert!(
                free(x + trunk + dx, y + trunk + dy, 0.0),
                "({x}, {y}): air stops a player {dx}, {dy} off the trunk"
            );
        }
    }
    // the bus shelter: in under its roof
    assert!(free(127.8, -20.4, 0.0));
}

/// The gangway's rail is as high as it is drawn all the way up, and holds whoever walks along it.
#[test]
fn a_gangways_rail_follows_its_stair() {
    let l = level();
    let (g, top) = (layout::GANGWAY.0, layout::DECK_Z);
    for k in 1..10 {
        let x = g.x0 + (g.x1 - g.x0) * k as f32 / 10.0;
        let z = top * k as f32 / 10.0;
        let half = Vec3::new(0.05, 0.05, 0.3);
        let over = design(x, g.y0 - 0.1, z + 1.75);
        assert!(l.world.box_free(over, half), "air stops a player over the rail at x {x}");
        assert!(!l.world.box_free(design(x, g.y0 - 0.05, z + 0.6), half), "no rail at x {x}");
    }
}

/// Where someone who only runs (no jump, no jetpack) over the edge of the ground they can walk to ends up dead below the
/// map, or somewhere below it that nobody can walk to: `cargo test ... fall_report -- --ignored --nocapture`.
#[test]
#[ignore = "a report, not a check"]
fn fall_report() {
    use std::collections::{BTreeMap, HashSet};
    let l = dressed_as(MAP_ID);
    let seen = walked(&l);
    let ground: HashSet<(i32, i32)> = seen.keys().map(|k| (k.0, k.1)).collect();
    // the cells beside a drop or a wall, one for each metre of ground and storey
    let mut starts = BTreeMap::new();
    for (&(x, y, z), &f) in &seen {
        let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(i, j)| !(-1..=1).any(|k| seen.contains_key(&(x + i, y + j, z + k))));
        if open {
            starts.entry((x.div_euclid(4), y.div_euclid(4), z)).or_insert((x as f32 * CELL, y as f32 * CELL, f));
        }
    }
    let starts: Vec<_> = starts.into_values().collect();
    let data = GameData::embedded();
    let lost = std::sync::Mutex::new(BTreeMap::<(i32, i32, i32, bool), (usize, Vec3, Vec3)>::new());
    std::thread::scope(|s| {
        for part in starts.chunks(starts.len() / 6 + 1) {
            let (l, data, lost, ground) = (&l, &data, &lost, &ground);
            s.spawn(move || {
                let mods = MoveModifiers::unarmored(data);
                for &(x, y, z) in part {
                    for a in 0..8 {
                        let mut st = MoveState::spawn(design(x, y, z), data.movement.jetpack.fuel_s);
                        let from = st.pos;
                        let input = InputFrame {
                            movement: Vec2::Y,
                            yaw: design_yaw(a as f32 * 45.0),
                            pitch: 0.0,
                            buttons: Buttons(Buttons::SPRINT),
                            ..Default::default()
                        };
                        for t in 0..240 {
                            step(data, l, &mut st, &input, &mods, 1.0 / 60.0);
                            let (away, drop) = ((st.pos - from).with_y(0.0).length(), from.y - st.pos.y);
                            if st.pos.y < l.kill_y || t > 40 && drop < 0.6 && away > 2.5 {
                                break;
                            }
                        }
                        let dead = st.pos.y < l.kill_y;
                        let cell = ((st.pos.x / CELL).round() as i32, (-st.pos.z / CELL).round() as i32);
                        let pit = st.pos.y < from.y - 0.6
                            && !(-2..=2).any(|i| (-2..=2).any(|j| ground.contains(&(cell.0 + i, cell.1 + j))));
                        if dead || pit {
                            let k =
                                ((x / 5.0).floor() as i32, (y / 5.0).floor() as i32, (z / 2.0).round() as i32, dead);
                            let mut lost = lost.lock().unwrap();
                            let e = lost.entry(k).or_insert((0, from, st.pos));
                            e.0 += 1;
                        }
                    }
                }
            });
        }
    });
    println!("{} starts", starts.len());
    for ((.., dead), (n, a, b)) in lost.into_inner().unwrap() {
        let what = if dead { "DEAD" } else { "pit " };
        println!("{what} {n:4} from ({:.1}, {:.1}, {:.1}) to ({:.1}, {:.1}, {:.1})", a.x, -a.z, a.y, b.x, -b.z, b.y);
    }
}
