//! LANTERN REEF's map tests: the build (size, spawns, routes walked with the real controller, every layer change
//! climbed), the movers (no overlap with the static map, the lift and a tray carry a player), the water and the
//! loot spots (`game/assets/maps/lantern_reef/loot.ron`).

use super::*;
use crate::data::GameData;
use crate::input::{Buttons, InputFrame};
use crate::level::Team;
use crate::maps::test_util::{
    HALF, assert_spawns_grounded, assert_walks_away, inside_solid, jump_then_jet, ride_zipline, run,
};
use crate::maps::{design, design_yaw};
use crate::movement::{MoveMode, MoveState, step};
use glam::{Vec2, Vec3};
use layout::*;

/// A design point as the sim's.
fn at(x: f32, y: f32, z: f32) -> Vec3 {
    design(x, y, z)
}

/// The design point of a sim one.
fn back(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

/// Walk from `from` (design) toward `deg` for `secs` (sprinting when `sprint`), never inside anything; the end (design).
fn go(level: &Level, from: Vec3, deg: f32, secs: f32) -> Vec3 {
    let st = MoveState::spawn(design(from.x, from.y, from.z), 1.6);
    let ticks = run(level, st, Vec2::Y, design_yaw(deg), |_| 0, secs);
    for (i, s) in ticks.iter().enumerate() {
        assert!(!inside_solid(level, s), "walking {deg} from {from}: inside something on tick {i} at {}", back(s.pos));
    }
    back(ticks.last().unwrap().pos)
}

fn level() -> Level {
    build().expect("lantern reef builds")
}

#[test]
fn by_name_builds_it() {
    let l = crate::maps::by_name(MAP_ID).expect("routed");
    assert_eq!(l.name, MAP_ID);
    assert!(l.world.indexed(), "a big map uses the broad phase");
}

#[test]
fn the_map_fits_its_stated_size() {
    let l = level();
    for b in &l.world.brushes {
        let (lo, hi) = (back(Vec3::new(b.min.x, b.min.y, b.max.z)), back(Vec3::new(b.max.x, b.max.y, b.min.z)));
        assert!(lo.x >= SITE.0 - 1.01 && hi.x <= SITE.2 + 0.01, "x {lo} .. {hi}");
        assert!(lo.y >= SITE.1 - 1.01 && hi.y <= SITE.3 + 1.01, "y {lo} .. {hi}");
        assert!(lo.z >= GROUND_BOTTOM - 0.01 && hi.z <= SLEEVE_TOP + 0.5, "z {lo} .. {hi}");
    }
    // 600 x 480 m, the play bounds to x 578
    assert!((SITE.2 - SITE.0) * (SITE.3 - SITE.1) / 1e6 < 0.3);
}

#[test]
fn spawns_stand_on_the_seabed_and_walk_away() {
    let l = level();
    for team in [Team::A, Team::B] {
        assert!(l.spawns.iter().filter(|s| s.team == Some(team)).count() >= 10, "{team:?}: ten spawns at least");
    }
    assert_spawns_grounded(&l);
    for s in &l.spawns {
        assert_walks_away(&l, MoveState::spawn(s.pos, 1.6), s.yaw);
    }
}

#[test]
fn the_spokes_and_links_are_walkable() {
    let l = level();
    // the Commons' park south through the arcade's passage, the S spoke, the S node, on to the Wet Dock
    let end = go(&l, Vec3::new(300.0, 214.0, FLOOR), 270.0, 18.0);
    assert!(end.y < 130.0 && (end.z - FLOOR).abs() < 0.2, "the S spoke: {end}");
    // north to the Archive's south door
    let end = go(&l, Vec3::new(300.0, 266.0, FLOOR), 90.0, 30.0);
    assert!(end.y > 380.0, "the N spoke: {end}");
    // east to the E node, then on to B1
    let end = go(&l, Vec3::new(326.0, 240.0, FLOOR), 0.0, 16.0);
    assert!(end.x > 358.0, "the E spoke: {end}");
    let end = go(&l, Vec3::new(362.0, 240.0, FLOOR), 45.0, 20.0);
    assert!(end.x > 405.0, "E node to B1: {end}");
    // west to the W node, then the Greenhouse
    let end = go(&l, Vec3::new(274.0, 240.0, FLOOR), 180.0, 16.0);
    assert!(end.x < 242.0, "the W spoke: {end}");
    let d = (GREENHOUSE.c - W_NODE.c).normalize();
    let end = go(&l, W_NODE.c.extend(FLOOR), d.y.atan2(d.x).to_degrees(), 30.0);
    assert!(end.distance(GREENHOUSE.c.extend(FLOOR)) < 40.0, "W node to the Greenhouse: {end}");
    // the Wet Dock's west door through the hangar link, the east door through the Pipe Gallery
    let end = go(&l, Vec3::new(266.0, 86.0, FLOOR), 180.0, 22.0);
    assert!(end.x < 205.0, "the hangar link: {end}");
    let end = go(&l, Vec3::new(334.0, 90.0, FLOOR), 0.0, 30.0);
    assert!(end.x > 425.0, "the Pipe Gallery: {end}");
    // the bubble lane, B1 to B3
    let end = go(&l, BUBBLES[0].c.extend(FLOOR), -2.0, 20.0);
    assert!(end.x > 465.0, "the bubble lane: {end}");
    // the Archive's east door to the Reef Gallery and its node
    let end = go(&l, Vec3::new(326.0, 410.0, ARCHIVE.floor), 0.0, 25.0);
    assert!(end.x > 388.0, "the Reef Gallery: {end}");
}

/// Walking `deg` from `from` for `secs` ends at about `z`.
fn climbs(l: &Level, what: &str, from: Vec3, deg: f32, secs: f32, z: f32) {
    let end = go(l, from, deg, secs);
    assert!((end.z - z).abs() < 0.3, "{what}: from {from} ended at {end}, not at z {z}; near: {}", near(end));
}

/// The built pieces round a player standing at `p` (design), for a failed walk's message.
fn near(p: Vec3) -> String {
    let (_, art) = build_art();
    let r = 1.0;
    art.pieces
        .iter()
        .filter(|pc| {
            let (lo, hi) = pc.prism.bounds();
            lo.x < p.x + r && hi.x > p.x - r && lo.y < p.y + r && hi.y > p.y - r && lo.z < p.z + 2.0 && hi.z > p.z
        })
        .map(|pc| format!("{:?} {:?} {} .. {}", pc.role, pc.dist, pc.prism.bounds().0, pc.prism.bounds().1))
        .collect::<Vec<_>>()
        .join("; ")
}

#[test]
fn every_layer_change_is_climbable() {
    let l = level();
    let c = COMMONS.c;
    // the promenade's four stairs
    for &g in &PROMENADE_STAIRS {
        let p = c + geom::dir(g) * (STAIR_FOOT_R - 1.5);
        climbs(&l, "a promenade stair", p.extend(FLOOR), g, 6.0, PROMENADE_Z);
    }
    // the bridges up to the island
    for q in 0..4 {
        let g = 90.0 * q as f32;
        let p = c + geom::dir(g) * 23.0;
        climbs(&l, "a bridge", p.extend(FLOOR), g + 180.0, 7.0, ISLAND_Z);
    }
    // the Commons' wet porches: from the sand up into the arcade's passage
    for &g in &COMMONS_PORCHES {
        let p = c + geom::dir(g) * 58.5;
        climbs(&l, "a wet porch", p.extend(0.0), g + 180.0, 9.0, FLOOR);
    }
    // the node stairs, down to the ring and back up
    for s in city::junction_stairs() {
        let top = s.at(-1.0);
        let dd = s.d.y.atan2(s.d.x).to_degrees();
        climbs(&l, "down a node stair", top.extend(FLOOR), dd, 8.0, RING_FLOOR);
        let foot = s.at(s.run + 1.5);
        climbs(&l, "up a node stair", foot.extend(RING_FLOOR), dd + 180.0, 9.0, FLOOR);
    }
    // the Archive: the south door's ramp, the vault's stairs, the west porch
    climbs(&l, "the Archive's south ramp", Vec3::new(300.0, 389.0, FLOOR), 90.0, 4.0, ARCHIVE.floor);
    for x in [283.25, 316.75] {
        climbs(&l, "a vault stair", Vec3::new(x, 408.0, 0.0), 90.0, 6.0, ARCHIVE.floor);
    }
    // 5.5 s: on into the hall, not over the vault's pit at x 282
    climbs(&l, "the Archive's west porch", Vec3::new(250.0, 407.0, 0.0), 0.0, 5.5, ARCHIVE.floor);
    // the Wet Dock's mezzanine stair; the moon pool's exit ramp out of the channel
    climbs(&l, "the mezzanine stair", Vec3::new(321.25, 84.0, FLOOR), 270.0, 6.0, 9.0);
    // from its foot at the channel's west edge (on the ramp: a spawn inside it is pushed out over the well)
    let end = go(&l, Vec3::new(291.0, 80.25, CHANNEL_Z + 0.6), 0.0, 12.0);
    assert!(end.z > POOL_RAMP_TOP - 0.5, "the pool ramp: {end}");
    // the Dry Dock's pump room stair, the Ventworks' catwalk stair and porches, a bubble's upper floor
    // 2.8 s: up the stair onto the room's floor, not on out of its door into the dock
    climbs(&l, "the pump room stair", Vec3::new(202.0, 86.0, FLOOR), 180.0, 2.8, PUMP_ROOM_Z);
    climbs(&l, "the catwalk stair", Vec3::new(426.0, 109.25, FLOOR), 0.0, 6.0, 10.0);
    climbs(&l, "the Ventworks' south porch", Vec3::new(460.0, 73.0, 0.0), 90.0, 9.0, FLOOR);
    climbs(&l, "the Ventworks' east porch", Vec3::new(517.0, 122.0, 0.0), 180.0, 9.0, FLOOR);
    let b2 = BUBBLES[1].c;
    climbs(&l, "a bubble's upper floor", Vec3::new(b2.x, b2.y - 10.0, FLOOR), 90.0, 6.0, BUBBLE_UPPER_Z);
    // the north reef's slope
    climbs(&l, "the reef slope", Vec3::new(100.0, 425.0, 0.0), 90.0, 14.0, REEF_TOP);
}

#[test]
fn the_pump_hall_and_the_sea_gates_open_while_the_ring_is_flooded() {
    let l = level();
    let f = data::ReefData::get().flood;
    let hz = 60.0;
    // flooded: the gates are open, a walk from the ring out along a passage reaches the sand
    let full = ((f.dry_s + f.fill_s + 5.0) * hz) as u32;
    l.world.set_scripted(movers::brushes_at_with(full, hz, None).0, vec![]);
    let p = COMMONS.c + geom::dir(45.0) * 62.0;
    let end = go(&l, p.extend(RING_FLOOR), 45.0, 12.0);
    assert!(end.z > -0.3, "out through the open sea gate: {end}; near: {}", near(end));
    // dry: shut
    l.world.set_scripted(movers::brushes_at_with(60, hz, None).0, vec![]);
    let end = go(&l, p.extend(RING_FLOOR), 45.0, 12.0);
    assert!(end.z < -1.0, "the shut gate stops it: {end}");
    // the ring runs round to the Pump Hall and down its ramps
    let start = COMMONS.c + geom::dir(118.0) * (RING_IN + RING_OUT) / 2.0;
    let end = go(&l, start.extend(RING_FLOOR), 118.0 + 90.0, 6.0);
    assert!(end.z < RING_FLOOR - 0.5, "down into the Pump Hall: {end}");
}

#[test]
fn the_ziplines_ride_from_the_promenade_to_the_island() {
    let l = level();
    for z in &l.ziplines {
        let a = back(z.a);
        let feet = Vec3::new(a.x, a.y, PROMENADE_Z) + (COMMONS.c - a.truncate()).normalize().extend(0.0) * -0.6;
        let d = COMMONS.c - a.truncate();
        let (ticks, off) = ride_zipline(
            &l,
            design(feet.x, feet.y, feet.z),
            MoveMode::Ground,
            design_yaw(d.y.atan2(d.x).to_degrees()),
            None,
            12.0,
        );
        let end = back(ticks[off].pos);
        assert!(end.truncate().distance(COMMONS.c) < 9.0, "the ride ends over the island: {end}");
    }
}

/// Run the controller with the movers posed every tick from `tick0`: standing still on whatever is there, never
/// inside anything (checked against that tick's movers).
fn ride(l: &Level, from: Vec3, tick0: u32, secs: f32) -> Vec<MoveState> {
    let data = GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(design(from.x, from.y, from.z), 1.6);
    let input = InputFrame { movement: Vec2::ZERO, yaw: 0.0, pitch: 0.0, buttons: Buttons(0), ..Default::default() };
    let hz = 60.0;
    (0..(secs * hz) as u32)
        .map(|i| {
            let (b, m) = movers::brushes_at_with(tick0 + i, hz, None);
            l.world.set_scripted(b, m);
            step(&data, l, &mut st, &input, &mods, 1.0 / hz);
            assert!(!inside_solid(l, &st), "inside something riding at {} on tick {i}", back(st.pos));
            st
        })
        .collect()
}

#[test]
fn the_glass_lift_carries_a_player_up_to_the_buoy() {
    let l = level();
    let lift = data::ReefData::get().lift;
    let tick0 = ((lift.opens_at_s + lift.board_s - 1.0) * 60.0) as u32;
    let ticks = ride(&l, COMMONS.c.extend(ISLAND_Z + 0.05), tick0, lift.up_s + 3.0);
    let end = back(ticks.last().unwrap().pos);
    assert!((end.z - lift.z_top).abs() < 0.3, "at the top: {end}");
}

#[test]
fn a_carousel_tray_lifts_a_player_toward_the_gantry() {
    let l = level();
    // the lowest tray of the first rack at a time it is at the bottom of its up run
    let t = (0..2520).map(|i| i as f32 / 60.0).find(|&t| {
        movers::trays_at(t).iter().any(|&(j, x, _, z)| {
            j == 0 && (x - (RACKS[0].0 - RACK_R)).abs() < 0.01 && (z - movers::TRAY_LOW).abs() < 0.05
        })
    });
    let t = t.expect("a tray at the foot of its run");
    let (cx, cy) = RACKS[0];
    let ticks = ride(&l, Vec3::new(cx - RACK_R, cy, movers::TRAY_LOW + 0.05), (t * 60.0) as u32, 8.0);
    let end = back(ticks.last().unwrap().pos);
    assert!(end.z > movers::TRAY_LOW + 4.0, "the tray carried the player up: {end}");
}

#[test]
fn movers_never_overlap_the_static_map() {
    let l = level();
    let statics = &l.world;
    statics.set_scripted(vec![], vec![]);
    let sched = breach::Schedule::campaign(0, 600.0).patch_started(700.0);
    let lift = data::ReefData::get().lift;
    let mule = &data::ReefData::get().mule;
    let mut times: Vec<f32> = (0..60).map(|i| i as f32 * 25.0).collect();
    times.extend([
        lift.opens_at_s + 45.0,
        lift.opens_at_s + 65.0,
        mule.docks_at_s[0] + 6.0,
        mule.docks_at_s[0] + 40.0,
        640.0,
        660.0,
    ]);
    for t in times {
        for (i, p) in movers::pieces_at(t, Some(&sched)).iter().enumerate() {
            if p.stowed {
                continue;
            }
            // points well inside the piece: its middle and its corners pulled 15 cm in
            let (lo, hi) = p.prism.bounds();
            let mid = (lo + hi) / 2.0;
            let c = geom::centre(&p.prism.pts);
            let mut pts =
                vec![c.extend(p.prism.bottom.at(c) + 0.1), c.extend(p.prism.top.at(c) - 0.1), c.extend(mid.z)];
            for q in geom::offset(&p.prism.pts, -0.15) {
                pts.push(q.extend((p.prism.bottom.at(q) + p.prism.top.at(q)) / 2.0));
            }
            for q in pts {
                assert!(
                    !statics.solid_at(design(q.x, q.y, q.z)),
                    "mover {i} ({:?}) at t {t} overlaps the map at {q}",
                    p.role
                );
            }
        }
    }
}

#[test]
fn the_breach_seals_its_street() {
    let l = level();
    let s = breach::Schedule::campaign(0, 100.0);
    let shut = ((s.burst_at() + 30.0) * 60.0) as u32;
    l.world.set_scripted(movers::brushes_at_with(shut, 60.0, Some(&s)).0, vec![]);
    let end = go(&l, Vec3::new(334.0, 90.0, FLOOR), 0.0, 12.0);
    assert!(end.x < breach::PIPE_SEALS_X[0], "the seal door stops the walk: {end}");
    // and the street is chest deep
    let site = s.site();
    let w = water::surface_at(cells(), Vec3::new(380.0, 90.0, FLOOR + 0.05), s.burst_at() + 30.0, Some(&s));
    assert!((w - (site.floor + data::ReefData::get().breach.water_z)).abs() < 1e-3);
    assert_eq!(water::depth_of(w, FLOOR), water::Depth::Under);
}

#[test]
fn the_water_is_where_the_map_says() {
    let t = 10.0;
    let depth =
        |x: f32, y: f32, z: f32| water::depth_of(water::surface_at(cells(), Vec3::new(x, y, z + 0.05), t, None), z);
    assert_eq!(depth(100.0, 250.0, 0.0), water::Depth::Under, "the seabed");
    assert_eq!(depth(300.0, 214.0, FLOOR), water::Depth::Dry, "the Commons");
    assert_eq!(depth(300.0, 252.0, POND_FLOOR), water::Depth::Wading, "the pond");
    assert_eq!(depth(160.0, 300.0, FLOOR), water::Depth::Dry, "the Greenhouse");
    assert_eq!(depth(300.0, 120.0, FLOOR), water::Depth::Dry, "a spoke");
    assert_eq!(depth(160.0, 76.0, 0.0), water::Depth::Under, "the flooded Dry Dock");
    assert_eq!(depth(190.0, 82.0, PUMP_ROOM_Z), water::Depth::Dry, "the pump room");
    let ring = COMMONS.c + geom::dir(20.0) * 62.0;
    assert_eq!(depth(ring.x, ring.y, RING_FLOOR), water::Depth::Dry, "the ring between floods");
    let f = data::ReefData::get().flood;
    let full = f.dry_s + f.fill_s + 5.0;
    let w = water::surface_at(cells(), ring.extend(RING_FLOOR + 0.05), full, None);
    assert_eq!(water::depth_of(w, RING_FLOOR), water::Depth::Under, "the ring flooded");
    let bell = BELLS[0];
    assert_eq!(depth(bell.0, bell.1, bell.2 + BELL_POCKET), water::Depth::Dry, "a bell's air pocket");
}

#[test]
fn deep_water_slows_a_frame_and_kills_its_jetpack() {
    // flat ground: the sand south of the city
    let l = level();
    let data = GameData::embedded();
    let base = crate::movement::MoveModifiers::unarmored(&data);
    let go_with = |mods: crate::movement::MoveModifiers, buttons: &dyn Fn(usize) -> u16, movement: Vec2| {
        let mut st = MoveState::spawn(design(60.0, 150.0, 0.0), data.movement.jetpack.fuel_s);
        let mut top: f32 = 0.0;
        for i in 0..120 {
            let input = InputFrame {
                movement,
                yaw: design_yaw(0.0),
                pitch: 0.0,
                buttons: Buttons(buttons(i)),
                ..Default::default()
            };
            step(&data, &l, &mut st, &input, &mods, 1.0 / 60.0);
            top = top.max(st.pos.y);
        }
        (back(st.pos), top)
    };
    let under = water::Effect::for_depth(water::Depth::Under).apply(base);
    let wade = water::Effect::for_depth(water::Depth::Wading).apply(base);
    let (dry_end, _) = go_with(base, &|_| 0, Vec2::Y);
    let (wade_end, _) = go_with(wade, &|_| 0, Vec2::Y);
    let (under_end, _) = go_with(under, &|_| 0, Vec2::Y);
    assert!(wade_end.x < dry_end.x - 0.5 && under_end.x < wade_end.x - 0.3, "{dry_end} {wade_end} {under_end}");
    let (_, dry_top) = go_with(base, &jump_then_jet, Vec2::ZERO);
    let (_, under_top) = go_with(under, &jump_then_jet, Vec2::ZERO);
    assert!(dry_top > 2.0 && under_top < 1.5, "the jetpack is off under water: {dry_top} vs {under_top}");
    let _ = HALF;
}

/// A loot spot as LOOT_SPAWNS.md has it (the build-mode type does not read the new fields yet).
#[derive(Debug, serde::Deserialize)]
struct Spot {
    id: String,
    position: Vec<f32>,
    #[serde(default)]
    yaw_deg: Option<f32>,
    loot_table: String,
    #[serde(default)]
    choices: Option<std::collections::BTreeMap<String, f32>>,
    #[serde(default)]
    group: Option<String>,
    #[serde(default)]
    part_empty_chance: Option<f32>,
    #[serde(default)]
    spawn_chance: Option<f32>,
    #[serde(default)]
    count: Option<(u32, u32)>,
    #[serde(default)]
    spread_m: Option<f32>,
}

#[derive(Debug, serde::Deserialize)]
struct Group {
    id: String,
    min: u32,
    max: u32,
}

#[derive(Debug, serde::Deserialize)]
struct LootDoc {
    schema: u32,
    map_id: String,
    loot_spots: Vec<Spot>,
    loot_groups: Vec<Group>,
}

#[test]
fn every_loot_spot_is_on_a_floor_and_inside_nothing() {
    let doc: LootDoc = ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(include_str!("../../../../../../assets/maps/lantern_reef/loot.ron"))
        .expect("loot.ron parses");
    assert_eq!((doc.schema, doc.map_id.as_str()), (1, MAP_ID));
    let l = level();
    let mut ids = std::collections::BTreeSet::new();
    for g in &doc.loot_groups {
        let members = doc.loot_spots.iter().filter(|s| s.group.as_deref() == Some(&g.id)).count() as u32;
        assert!(g.min <= g.max && g.max <= members, "group {}: {members} members", g.id);
    }
    for s in &doc.loot_spots {
        assert!(ids.insert(s.id.clone()), "{}: ids are unique", s.id);
        assert_eq!(s.position.len(), 3, "{}", s.id);
        let (x, y, z) = (s.position[0], s.position[1], s.position[2]);
        let loose = s.choices.is_none();
        if loose {
            assert!(["shelf", "desk", "ground"].contains(&s.loot_table.as_str()), "{}", s.id);
            assert!(s.count.is_some() && s.spread_m.is_some());
        } else {
            let ch = s.choices.as_ref().unwrap();
            assert!(s.loot_table.is_empty() && s.yaw_deg.is_some(), "{}", s.id);
            assert!(ch.values().all(|w| *w > 0.0));
            if let Some(g) = &s.group {
                assert!(doc.loot_groups.iter().any(|x| &x.id == g), "{}: group {g}", s.id);
            }
        }
        for c in [s.part_empty_chance, s.spawn_chance].into_iter().flatten() {
            assert!((0.0..=1.0).contains(&c));
        }
        // a floor under it (walkable, within a few centimetres) and room for a container above
        let p = design(x, y, z);
        let t = l.world.trace_box(p + Vec3::Y * 0.5, p - Vec3::Y * 0.5, Vec3::new(0.05, 0.0, 0.05));
        assert!(t.hit() && !t.start_solid && t.normal.y > 0.7, "{}: no floor under {:?} ({t:?})", s.id, s.position);
        assert!((t.end.y - z).abs() < 0.08, "{}: the floor is at {} not {z}", s.id, t.end.y);
        let half = if loose { Vec3::new(0.1, 0.1, 0.1) } else { Vec3::new(0.3, 0.45, 0.3) };
        assert!(
            l.world.box_free(p + Vec3::Y * (half.y + 0.02), half),
            "{}: inside something at {:?}",
            s.id,
            s.position
        );
    }
}

/// Walk from `a` to `b` (design) with the real controller, turning toward `b` every tick and sprinting, then
/// stand still a second: `Ok(end)` when it got within half a metre of `b`, its feet within `tol` of `b.z`, and
/// it was never inside anything; otherwise what went wrong.
fn walk_to(l: &Level, a: Vec3, b: Vec3, tol: f32) -> Result<Vec3, String> {
    let data = GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(design(a.x, a.y, a.z), 1.6);
    let hz = 60.0;
    let budget = ((a.truncate().distance(b.truncate()) / 3.0 + 6.0) * hz) as u32;
    let mut settle = None;
    for i in 0..budget {
        let p = back(st.pos);
        let to = b.truncate() - p.truncate();
        let arrived = settle.is_some() || to.length() < 0.5;
        if arrived && settle.is_none() {
            settle = Some(i);
        }
        let deg = to.y.atan2(to.x).to_degrees();
        let input = InputFrame {
            movement: if arrived { Vec2::ZERO } else { Vec2::Y },
            yaw: design_yaw(deg),
            pitch: 0.0,
            buttons: Buttons(0),
            ..Default::default()
        };
        step(&data, l, &mut st, &input, &mods, 1.0 / hz);
        if inside_solid(l, &st) {
            return Err(format!("inside something at {} on tick {i}", back(st.pos)));
        }
        if settle.is_some_and(|s| i > s + hz as u32) {
            break;
        }
    }
    let end = back(st.pos);
    if settle.is_none() {
        return Err(format!("stuck at {end}; near: {}", near(end)));
    }
    if (end.z - b.z).abs() > tol {
        return Err(format!("ended at {end}, not at z {}", b.z));
    }
    Ok(end)
}

/// The fill pass's route graph: every spawn zone reaches every extract on foot (no jetpack, no movers), each
/// link walked with the real controller. Falls are one way. The Glass Lift (X1) and the Mule (X2) count as
/// reached at their doors (the car and the boat are movers).
#[test]
fn every_extract_can_be_reached_from_every_spawn() {
    let l = level();
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let pts: &[(&str, Vec3)] = &[
        // the south-west seabed, the Dry Dock
        ("S4", p(32.0, 60.0, 0.0)),
        ("S5", p(245.0, 18.0, 0.0)),
        ("wsw", p(110.0, 62.0, 0.0)),
        ("sdd", p(160.0, 60.0, 0.0)),
        ("ddin", p(160.0, 76.0, 0.0)),
        ("X3", p(175.0, 86.0, 0.0)),
        ("w1", p(100.0, 100.0, 0.0)),
        ("w2", p(100.0, 160.0, 0.0)),
        ("sws", p(225.0, 215.0, 0.0)),
        // the Commons' SW porch and the park
        ("psw_o", p(258.63, 198.63, 0.0)),
        ("psw_i", p(273.13, 213.13, 4.0)),
        ("c_sw", p(284.02, 224.02, 4.0)),
        ("c_s_mid", p(291.2, 218.75, 4.0)),
        // the bridges and the island (X1: the lift's door)
        ("br_s", p(300.0, 217.0, 4.0)),
        ("br_n", p(300.0, 263.0, 4.0)),
        ("br_e", p(323.0, 240.0, 4.0)),
        ("isl_s", p(300.0, 233.5, 6.0)),
        ("isl_se", p(304.6, 235.4, 6.0)),
        ("isl_e", p(306.5, 240.0, 6.0)),
        ("isl_ne", p(304.6, 244.6, 6.0)),
        ("isl_n", p(300.0, 246.5, 6.0)),
        ("cm", p(300.0, 214.0, 4.0)),
        ("cm_n", p(300.0, 266.0, 4.0)),
        ("cm_e", p(326.0, 240.0, 4.0)),
        // the Wet Dock (X2: the Mule's quay), the hangar link, the Dry Dock's rim
        ("X2", p(300.0, 95.0, 4.0)),
        ("wd_w1", p(279.0, 95.0, 4.0)),
        ("wd_wd", p(266.0, 86.0, 4.0)),
        ("hl_e", p(202.0, 86.0, 4.0)),
        ("pr", p(192.5, 86.0, 8.0)),
        ("pr_w", p(187.0, 86.0, 8.0)),
        ("dd_floor", p(181.0, 86.0, 0.0)),
        ("wd_e", p(334.0, 90.0, 4.0)),
        // the Pipe Gallery, the Ventworks and its two doors out
        ("pg_w", p(345.0, 90.0, 4.0)),
        ("pg_e", p(418.0, 90.0, 4.0)),
        ("vw_w", p(423.0, 90.5, 4.0)),
        ("vw_n", p(430.0, 104.0, 4.0)),
        ("vw_e1", p(490.0, 104.0, 4.0)),
        ("vw_ep_in", p(492.0, 122.0, 4.0)),
        ("vw_ep_out", p(517.0, 122.0, 0.0)),
        ("vw_s", p(440.0, 94.0, 4.0)),
        ("vw_sp_in", p(460.0, 96.0, 4.0)),
        ("vw_sp_out", p(460.0, 72.0, 0.0)),
        ("s6b", p(432.0, 32.0, 0.0)),
        ("X6", p(430.0, 25.4, 0.0)),
        // the east seabed
        ("S6", p(563.0, 130.0, 0.0)),
        ("S3", p(566.0, 309.0, 0.0)),
        ("e2", p(528.0, 300.0, 0.0)),
        ("e3", p(525.0, 250.0, 0.0)),
        ("e4", p(520.0, 205.0, 0.0)),
        ("e5", p(500.0, 180.0, 0.0)),
        // the bubbles and the Capsule Bay
        ("e_node", p(362.0, 240.0, 4.0)),
        ("b1c", p(418.0, 296.0, 4.0)),
        ("b3c", p(476.0, 296.0, 4.0)),
        ("b6w", p(507.0, 321.5, 4.0)),
        ("b6n", p(509.0, 330.0, 4.0)),
        ("b6t", p(521.1, 334.4, 4.0)),
        ("cbt", p(526.2, 340.5, 4.0)),
        ("cbd", p(531.3, 346.5, 4.0)),
        ("X4", p(535.0, 345.0, 4.0)),
        // the north: the Archive, the Crown, the North Bell's door
        ("S1", p(32.0, 400.0, 0.0)),
        ("S2", p(335.0, 464.0, 8.0)),
        ("n1", p(150.0, 420.0, 0.0)),
        ("n2", p(150.0, 452.0, 7.15)),
        ("X5", p(150.0, 458.6, 8.0)),
        ("p1", p(300.0, 460.0, 8.0)),
        ("p2", p(165.0, 458.0, 8.0)),
        ("p4", p(240.0, 445.0, 4.8)),
        ("awp_o", p(245.0, 407.0, 0.0)),
        ("awp_i", p(277.0, 407.0, 6.0)),
        ("a_sw", p(280.5, 401.0, 6.0)),
        ("a_s", p(300.0, 401.0, 6.0)),
        ("n_tube", p(300.0, 380.0, 4.0)),
    ];
    // both ways unless a fall ("a>b")
    let links = [
        "S4-wsw",
        "S5-sdd",
        "sdd-wsw",
        "sdd-ddin",
        "ddin>X3",
        "wsw-w1",
        "w1-w2",
        "w2-sws",
        "sws-psw_o",
        "psw_o-psw_i",
        "psw_i-c_sw",
        "c_sw-c_s_mid",
        "c_s_mid-br_s",
        "br_s-isl_s",
        "isl_s-isl_se",
        "isl_se-isl_e",
        "isl_e-br_e",
        "br_e-cm_e",
        "cm_e-e_node",
        "isl_e-isl_ne",
        "isl_ne-isl_n",
        "isl_n-br_n",
        "br_n-cm_n",
        "cm_n-n_tube",
        "n_tube-a_s",
        "a_s-a_sw",
        "a_sw-awp_i",
        "awp_i-awp_o",
        "awp_o-n1",
        "S1-n1",
        "n1-n2",
        "n2-X5",
        "S2-p1",
        "p1-p2",
        "p2-n2",
        "p1-p4",
        "p4-awp_o",
        "br_s-cm",
        "cm-X2",
        "X2-wd_w1",
        "wd_w1-wd_wd",
        "wd_wd-hl_e",
        "hl_e-pr",
        "pr-pr_w",
        "pr_w>dd_floor",
        "dd_floor>X3",
        "X2-wd_e",
        "wd_e-pg_w",
        "pg_w-pg_e",
        "pg_e-vw_w",
        "vw_w-vw_n",
        "vw_n-vw_e1",
        "vw_e1-vw_ep_in",
        "vw_ep_in-vw_ep_out",
        "vw_w-vw_s",
        "vw_s-vw_sp_in",
        "vw_sp_in-vw_sp_out",
        "vw_sp_out-s6b",
        "s6b-X6",
        "S6-vw_ep_out",
        "S3-e2",
        "e2-e3",
        "e3-e4",
        "e4-e5",
        "e5-vw_ep_out",
        "e_node-b1c",
        "b1c-b3c",
        "b3c-b6w",
        "b6w-b6n",
        "b6n-b6t",
        "b6t-cbt",
        "cbt-cbd",
        "cbd-X4",
    ];
    let pt = |n: &str| pts.iter().find(|(k, _)| *k == n).unwrap_or_else(|| panic!("no waypoint {n}")).1;
    let mut edges: Vec<(&str, &str)> = Vec::new();
    let mut fails = Vec::new();
    for link in links {
        let (a, b, both) = match link.split_once('>') {
            Some((a, b)) => (a, b, false),
            None => {
                let (a, b) = link.split_once('-').unwrap();
                (a, b, true)
            }
        };
        let dirs: &[(&str, &str)] = if both { &[(a, b), (b, a)] } else { &[(a, b)] };
        for &(f, t) in dirs {
            match walk_to(&l, pt(f), pt(t), 0.6) {
                Ok(_) => edges.push((f, t)),
                Err(e) => fails.push(format!("{f} -> {t}: {e}")),
            }
        }
    }
    let mut lost = Vec::new();
    for s in ["S1", "S2", "S3", "S4", "S5", "S6"] {
        let mut seen = std::collections::BTreeSet::from([s]);
        let mut todo = vec![s];
        while let Some(n) = todo.pop() {
            for &(f, t) in &edges {
                if f == n && seen.insert(t) {
                    todo.push(t);
                }
            }
        }
        for x in ["isl_s", "X2", "X3", "X4", "X5", "X6"] {
            if !seen.contains(x) {
                lost.push(format!("{s} cannot reach {x}"));
            }
        }
    }
    assert!(lost.is_empty() && fails.is_empty(), "{}\n\nlinks that failed:\n{}", lost.join("\n"), fails.join("\n"));
}

/// SKATE's lanes and spawns (DIRECTION_LOG 58) are over the seabed or round a breach's hole, in open water: each
/// lane's points and the legs between them have room for the drone (a 1.6 m by 0.6 m box) and the ground under it
/// within a few metres; every machine group with SKATE units and every breach site has a lane; every spawn names a
/// lane and is in open water too.
#[test]
fn skate_lanes_and_spawns_are_in_open_water() {
    let l = level();
    let d = data::ReefData::get();
    let sk = d.raid.skate.as_ref().expect("SKATE's lanes");
    let half = Vec3::new(0.8, 0.3, 0.8);
    let open = |p: Vec3, what: &str| {
        let c = design(p.x, p.y, p.z);
        assert!(l.world.box_free(c, half), "{what}: inside something at {p}");
        let t = l.world.trace_box(c, c - Vec3::Y * 6.0, Vec3::new(0.05, 0.0, 0.05));
        assert!(t.hit(), "{what}: no ground within 6 m under {p}");
    };
    for g in d.raid.machines.iter().filter(|g| g.units.iter().any(|(u, _)| u == "SKATE")) {
        assert!(sk.lanes.iter().any(|ln| ln.group.as_deref() == Some(g.id.as_str())), "{}: a SKATE lane", g.id);
    }
    for site in &d.breach.sites {
        assert!(sk.lanes.iter().any(|ln| ln.breach.as_ref() == Some(site)), "{site}: a SKATE lane");
    }
    for ln in &sk.lanes {
        assert!(ln.points.len() >= 2, "{}", ln.id);
        let pts: Vec<Vec3> = ln.points.iter().map(|&(x, y, z)| Vec3::new(x, y, z)).collect();
        let legs = if ln.loops { pts.len() } else { pts.len() - 1 };
        for i in 0..legs {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let n = (a.distance(b) / 1.0).ceil().max(1.0) as usize;
            for k in 0..=n {
                open(a.lerp(b, k as f32 / n as f32), &ln.id);
            }
        }
    }
    let mut ids = std::collections::BTreeSet::new();
    for s in &sk.spawns {
        assert!(ids.insert(&s.id), "{}: ids are unique", s.id);
        assert!(sk.lanes.iter().any(|ln| ln.id == s.lane), "{}: lane {}", s.id, s.lane);
        open(Vec3::new(s.at.0, s.at.1, s.at.2), &s.id);
    }
}
