//! The self-storage site (`assets/maps/extraction/src/storage.py`, `sites/self_storage/PLAN.md`): the fence a
//! jetpack hops but nobody walks through, its gates and breaches open; the row roofs a jump and a mantle reach; the
//! half-raised doors a crouching player passes and a standing one does not; closed curtains that stop players and
//! catch bullets; the block's three stairs, its walkway and the loading-bay canopy a player walks and mantles onto;
//! nothing walkable high enough to be a nest; the loot; the four locked units' roll-up doors, which rise for the holder
//! of their key (DESIGN_DELTAS 76).
use super::*;
use crate::data::{GameData, WeightClass};
use crate::input::{Buttons, InputFrame};
use crate::movement::{self, MoveModifiers, MoveState, Stance};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};
use std::path::PathBuf;
use std::sync::OnceLock;

const DT: f32 = 1.0 / 60.0;
/// Facing design +x, +y, -x, -y (yaw 0 looks down Bevy -Z, design north).
const EAST: f32 = -FRAC_PI_2;
const NORTH: f32 = 0.0;
const SOUTH: f32 = PI;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn map() -> &'static ExtractionMap {
    static MAP: OnceLock<ExtractionMap> = OnceLock::new();
    MAP.get_or_init(|| load(&assets()).expect("the extraction map loads"))
}

fn plan() -> &'static serde_json::Value {
    static PLAN: OnceLock<serde_json::Value> = OnceLock::new();
    PLAN.get_or_init(|| {
        let path = assets().join("../../assets/maps/extraction/sites/self_storage/plan.json");
        serde_json::from_slice(&std::fs::read(path).expect("plan.json")).expect("plan.json parses")
    })
}

/// Design (x, y, z) to Bevy.
fn b(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, z, -y)
}

/// The storage yard's level (the terrain pad).
fn yard() -> f32 {
    map().terrain.height_at(b(1145.0, 826.0, 0.0)).expect("ground at the site")
}

/// The first walkable top under (x, y) from `from` down (a thin probe), as a height above the yard.
fn top(x: f32, y: f32, from: f32) -> Option<f32> {
    let w = &map().level.world;
    let t = w.trace_box(b(x, y, yard() + from), b(x, y, yard() - 2.0), Vec3::new(0.15, 0.05, 0.15));
    (t.hit() && t.walkable).then(|| t.end.y - 0.05 - yard())
}

/// A player box moved from a to b (design, feet heights above the yard): whether anything stops it.
fn blocked(a: (f32, f32), bb: (f32, f32), feet: f32, half: Vec3) -> bool {
    let w = &map().level.world;
    let y = yard() + feet + half.y + 0.02;
    w.trace_box(b(a.0, a.1, y), b(bb.0, bb.1, y), half).hit()
}

const STAND: Vec3 = Vec3::new(0.32, 0.9, 0.32);

/// Runs the movement from design (x, y, feet above the yard) with one input for `secs`; returns the final state.
fn walk(x: f32, y: f32, feet: f32, yaw: f32, buttons: u16, secs: f32) -> MoveState {
    let d = GameData::embedded();
    let mods = MoveModifiers::unarmored(&d);
    let mut st = MoveState::spawn(b(x, y, yard() + feet + 0.02), d.movement.jetpack.fuel_s);
    let input = InputFrame { movement: Vec2::Y, yaw, buttons: Buttons(buttons), ..Default::default() };
    for _ in 0..(secs / DT) as usize {
        movement::step(&d, &map().level, &mut st, &input, &mods, DT);
    }
    // let it settle
    let rest = InputFrame { yaw, ..Default::default() };
    for _ in 0..30 {
        movement::step(&d, &map().level, &mut st, &rest, &mods, DT);
    }
    st
}

fn feet(st: &MoveState) -> f32 {
    st.pos.y - yard()
}

#[test]
fn storage_fence_gates_and_breaches() {
    let y0 = yard();
    assert!((y0 - 3.5).abs() < 0.05, "the storage pad is at 3.5: {y0}");
    // the palisade stops a walking player, a jetpacker clears it (no ceiling over it)
    for (a, c) in
        [((1160.0, 757.0), (1160.0, 767.0)), ((1072.0, 850.0), (1082.0, 850.0)), ((1222.0, 820.0), (1212.0, 820.0))]
    {
        let ground = map().terrain.height_at(b(a.0, a.1, 0.0)).unwrap().max(y0) - y0;
        assert!(blocked(a, c, ground + 0.4, STAND), "the fence stops a player at {a:?}");
        assert!(!blocked(a, c, ground + 3.0, STAND), "a jetpacker hops the fence at {a:?}");
    }
    assert!(blocked((1150.0, 895.0), (1150.0, 885.0), 0.4, STAND), "the north fence stops a player");
    // the ways in: the front gate's entry lane, the rear gate, the three breaches
    let ways = [
        ("K8 front gate", (1141.9, 755.0), (1141.9, 765.5)),
        ("GR rear gate", (1085.6, 896.0), (1085.6, 884.0)),
        ("B1 east breach", (1223.0, 868.0), (1211.0, 868.0)),
        ("B2 west breach", (1071.0, 830.9), (1083.0, 830.9)),
        ("B3 north breach", (1183.0, 896.0), (1183.0, 884.0)),
    ];
    for (name, a, c) in ways {
        let ground = map().terrain.height_at(b(a.0, a.1, 0.0)).unwrap() - y0;
        assert!(!blocked(a, c, ground.max(0.0) + 0.6, Vec3::new(0.3, 0.6, 0.3)), "{name} is open");
    }
}

#[test]
fn storage_rows_doors_and_roofs() {
    // the row roofs: walkable at +3.0, a jump and a mantle from the aisle reach them
    for x in [1093.0, 1113.0, 1133.0, 1153.0, 1173.0] {
        let z = top(x, 840.0, 10.0).expect("a row roof");
        assert!((z - 3.0).abs() < 0.1, "the row roof at x {x} is at +3.0: {z}");
    }
    let st = walk(1108.3, 840.0, 0.0, EAST, Buttons::JUMP, 1.2);
    assert!((feet(&st) - 3.0).abs() < 0.1 && st.pos.x > 1109.2, "mantled onto R2's roof: {} {}", st.pos, feet(&st));
    // the half-raised door of R3W16: a crouching player gets in, a standing one does not
    let u = plan()["units"].as_array().unwrap().iter().find(|u| u["id"] == "R3W16").unwrap();
    assert_eq!(u["state"], "half");
    let yd = u["door"][1].as_f64().unwrap() as f32;
    let st = walk(1126.5, yd, 0.0, EAST, Buttons::CROUCH, 2.4);
    assert!(st.pos.x > 1130.5, "crouched under the half door into the unit: {}", st.pos);
    assert_ne!(st.stance, Stance::Slide);
    let st = walk(1126.5, yd, 0.0, EAST, 0, 2.0);
    assert!(st.pos.x < 1129.0, "a standing player is stopped by the half door: {}", st.pos);
    // a closed unit: its curtain stops a player and catches a shot at chest height (sheet metal, the spine behind)
    let c = plan()["units"].as_array().unwrap().iter().find(|u| u["id"] == "R3W10").unwrap();
    assert_eq!(c["state"], "closed");
    let yc = c["door"][1].as_f64().unwrap() as f32;
    assert!(blocked((1126.0, yc), (1131.0, yc), 0.02, STAND), "a closed door stops a player");
    let w = &map().level.world;
    let (d, _) = w.raycast(b(1126.0, yc, yard() + 1.3), Vec3::X, 10.0).expect("the curtain catches the shot");
    assert!((d - 3.03).abs() < 0.1, "the shot meets the curtain at the face: {d}");
    // the breezeway through R2 is open end to end
    let bz = plan()["rows"]["rows"].as_array().unwrap().iter().find(|r| r["id"] == "R2").unwrap()["breezeway"]
        .as_f64()
        .unwrap() as f32;
    let yb = plan()["rows"]["side_y0"].as_f64().unwrap() as f32
        + plan()["rows"]["pitch"].as_f64().unwrap() as f32 * (bz + 0.5);
    assert!(!blocked((1106.0, yb), (1120.0, yb), 0.02, STAND), "the R2 breezeway is open");
}

#[test]
fn storage_block_stairs_walkway_and_canopy() {
    // heights: the walkway +3.6, the block roof +7.2 inside a parapet to +8.2, the canopy +5.5, the office +3.6,
    // the vehicle canopy +4.2, the dock +1.2
    for (what, x, y, h) in [
        ("walkway", 1188.1, 830.0, 3.6),
        ("block roof", 1195.0, 830.0, 7.2),
        ("loading-bay canopy", 1197.0, 797.0, 5.5),
        ("office roof", 1128.0, 768.0, 3.6),
        ("vehicle canopy", 1098.0, 768.0, 4.2),
        ("dock", 1198.0, 804.0, 1.2),
    ] {
        let from = if h < 3.0 { 3.0 } else { 12.0 }; // under the canopy for the dock
        let z = top(x, y, from).unwrap_or(-9.0);
        assert!((z - h).abs() < 0.12, "{what} at +{h}: {z}");
    }
    let parapet = top(1189.15, 830.0, 12.0).unwrap_or(0.0);
    assert!((parapet - 8.2).abs() < 0.12, "the parapet's top at +8.2: {parapet}");
    // the external stair up to the walkway, the walkway's end to the canopy (a mantle)
    let st = walk(1188.1, 871.5, 0.0, SOUTH, 0, 3.5);
    assert!((feet(&st) - 3.6).abs() < 0.1 && -st.pos.z < 861.0, "up the external stair: {} {}", st.pos, feet(&st));
    let st = walk(1188.1, 808.0, 3.6, SOUTH, Buttons::JUMP, 1.5);
    assert!((feet(&st) - 5.5).abs() < 0.1, "mantled from the walkway onto the canopy: {} {}", st.pos, feet(&st));
    // the dock steps, the hall's stair to the upper floor, the roof stair
    let st = walk(1185.6, 804.2, 0.0, EAST, 0, 1.6);
    assert!((feet(&st) - 1.2).abs() < 0.1, "up the dock steps: {} {}", st.pos, feet(&st));
    let st = walk(1190.1, 807.2, 1.2, NORTH, 0, 2.6);
    assert!((feet(&st) - 3.6).abs() < 0.1 && -st.pos.z > 814.0, "up the hall stair: {} {}", st.pos, feet(&st));
    let st = walk(1197.5, 849.5, 3.6, NORTH, 0, 2.6);
    assert!((feet(&st) - 7.2).abs() < 0.1 && -st.pos.z > 856.8, "up the roof stair: {} {}", st.pos, feet(&st));
    // the steps from the hall down into the ground corridor
    let st = walk(1198.0, 815.0, 1.2, NORTH, 0, 2.0);
    assert!((feet(&st) - 0.1).abs() < 0.1 && -st.pos.z > 820.0, "down into the corridor: {} {}", st.pos, feet(&st));
}

/// The loot: every spot of the plan has a lootable catalog container in the placements, the four L4 units are
/// locked (closed until keys and crowbars exist), the unit keys hang in the office.
#[test]
fn storage_loot_matches_the_plan() {
    let sh = map().showhome.as_ref().unwrap();
    let spots: Vec<_> = sh.placements.loot_spots.iter().filter(|l| l.id.starts_with("storage_loot")).collect();
    assert!(spots.len() >= 27, "{} storage loot spots", spots.len());
    let inst = |id: &str| sh.placements.instances.iter().find(|i| i.id == id);
    for s in &spots {
        let cid = s.container_id.as_deref().unwrap_or_else(|| panic!("{} has no container", s.id));
        let c = inst(cid).unwrap_or_else(|| panic!("{}'s container {cid} is placed", s.id));
        assert!(c.lootable, "{cid} is lootable");
        let d = ((c.position[0] - s.position[0]).powi(2) + (c.position[1] - s.position[1]).powi(2)).sqrt();
        assert!(d < 0.05 && s.position[0] > 1077.0 && s.position[0] < 1217.0, "{} sits at its container", s.id);
    }
    let locked: Vec<_> = spots.iter().filter(|s| s.locked).map(|s| s.id.as_str()).collect();
    assert_eq!(locked.len(), 4, "the four L4 units are locked: {locked:?}");
    assert!(spots.iter().filter(|s| s.tier.as_deref() == Some("L4")).all(|s| s.locked));
    assert!(spots.iter().any(|s| s.loot_table == "storage_keys"), "the office's key cabinet");
    // every L3 open unit of the plan is furnished with its container
    for u in plan()["units"].as_array().unwrap() {
        if u["tier"].is_string() {
            let id = format!("storage_loot_{}", u["id"].as_str().unwrap());
            assert!(spots.iter().any(|s| s.id == id), "{id} is placed");
        }
    }
}

/// The aisles and lanes between the rows: a walking route runs down each from row end to row end past its cover
/// stations, and the standing lines down it stay short (the plan: 44-72 m; at most 80 m here, fence to fence).
#[test]
fn storage_aisles_have_lanes_and_broken_lines() {
    let w = &map().level.world;
    let y0 = yard();
    let half = Vec3::new(0.32, 0.9, 0.32);
    let aisles = [
        ("W", 1077.6, 1088.3),
        ("A1", 1097.7, 1108.3),
        ("A2", 1117.7, 1128.3),
        ("A3", 1137.7, 1148.3),
        ("A4", 1157.7, 1168.3),
        ("A5", 1177.7, 1188.9),
        ("E", 1207.7, 1216.4),
    ];
    let res = 0.5;
    let (ya, yb) = (797.0, 879.0);
    let mut report = Vec::new();
    for (name, xa, xb) in aisles {
        let nx = ((xb - xa) / res) as usize;
        let ny = ((yb - ya) / res) as usize;
        let free: Vec<Vec<bool>> = (0..ny)
            .map(|j| {
                (0..nx)
                    .map(|i| {
                        let p = b(xa + (i as f32 + 0.5) * res, ya + (j as f32 + 0.5) * res, y0 + half.y + 0.06);
                        !w.trace_box(p, p + Vec3::Y * 0.01, half).start_solid
                    })
                    .collect()
            })
            .collect();
        // breadth first from the south row to the north row (8-connected)
        let mut seen = vec![vec![false; nx]; ny];
        let mut queue: std::collections::VecDeque<(usize, usize)> =
            (0..nx).filter(|&i| free[0][i]).map(|i| (0, i)).collect();
        for &(j, i) in &queue {
            seen[j][i] = true;
        }
        let mut through = false;
        while let Some((j, i)) = queue.pop_front() {
            if j == ny - 1 {
                through = true;
                break;
            }
            for (dj, di) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nj, ni) = (j as i32 + dj, i as i32 + di);
                if nj < 0 || ni < 0 || nj >= ny as i32 || ni >= nx as i32 {
                    continue;
                }
                let (nj, ni) = (nj as usize, ni as usize);
                if free[nj][ni] && !seen[nj][ni] {
                    seen[nj][ni] = true;
                    queue.push_back((nj, ni));
                }
            }
        }
        assert!(through, "{name}: no walking route down the aisle past its cover");
        // the longest standing line at chest height (1.3 m), fence to fence, in bands 0.75 m wide
        let step = 0.25;
        let samples = ((889.5 - 762.5) / step) as usize;
        let mut runs = Vec::new();
        let mut x = xa + 0.4;
        while x < xb - 0.4 {
            let mut run: f32 = 0.0;
            let mut best: f32 = 0.0;
            for k in 0..samples {
                // a continuous sweep over each step, so thin walls (a skip's sides) are never stepped over
                let p = b(x, 762.5 + k as f32 * step, y0 + 1.3);
                let q = b(x, 762.5 + (k + 1) as f32 * step, y0 + 1.3);
                let hit = w.trace_box(p, q, Vec3::splat(0.01)).hit();
                run = if hit { 0.0 } else { run + step };
                best = best.max(run);
            }
            runs.push(best);
            x += step;
        }
        let band: Vec<f32> = runs.windows(3).map(|r| r.iter().cloned().fold(f32::MAX, f32::min)).collect();
        let (at, longest) = band.iter().enumerate().fold((0, 0.0f32), |a, (k, &v)| if v > a.1 { (k, v) } else { a });
        report.push((name, longest, xa + 0.4 + (at + 1) as f32 * step));
    }
    eprintln!("storage aisle lines: {report:?}");
    for (name, longest, x) in report {
        assert!(longest <= 80.0, "{name}: a standing line of {longest:.0} m down the aisle at x {x}");
    }
}

#[test]
fn storage_has_no_nest() {
    // nothing walkable more than 1.6 m above the block roof (its HVAC units) anywhere in the site
    let y0 = yard();
    let w = &map().level.world;
    let (lo, hi) = (b(1077.0, 890.0, y0 + 9.0), b(1217.0, 762.0, y0 + 40.0));
    let nest = w.brushes.iter().find(|br| {
        br.kind == BrushKind::Solid
            && br.max.y > y0 + 9.0
            && br.max.x > lo.x
            && br.min.x < hi.x
            && br.max.z > lo.z
            && br.min.z < hi.z
            && br.max.x - br.min.x > 0.3
            && br.max.z - br.min.z > 0.3
            && br.planes.iter().any(|pl| pl.normal.y > 0.7)
    });
    assert!(nest.is_none(), "a walkable top above +9 m in the site: {:?}", nest.map(|b| (b.min, b.max)));
    // the block roof is out of a jetpack's reach from the yard: a full jet and a mantle stop short of the parapet
    let d = GameData::embedded();
    let reach = d.movement.jetpack.max_rise_m[&WeightClass::Light] + d.movement.mantle.max_ledge;
    assert!(reach < 8.2, "a jet and a mantle from the yard reach {reach}, the parapet is at +8.2");
}

/// The four locked units (DESIGN_DELTAS 76): each roll-up door is a level door that lifts, its lock names a key that
/// `loot.ron` defines for that door; shut it stops a player and a shot, raised (its key's holder pressed F) the player
/// walks in. The keys lie in the office where a player standing there reaches them with F.
#[test]
fn storage_locked_units_open_with_their_keys() {
    let d = GameData::embedded();
    // A copy of its own: its doors move here only (the shared map's doors stay shut for the other tests).
    let m = load(&assets()).expect("the extraction map loads");
    let level = &m.level;
    assert_eq!(
        level.doors.len(),
        4,
        "the four locked units' doors: {:?}",
        level.doors.iter().map(|x| &x.key).collect::<Vec<_>>()
    );
    for unit in ["R1E10", "R3E05", "R4W18", "H1_lock"] {
        let door = level.doors.iter().find(|x| x.key == format!("storage_{unit}")).unwrap_or_else(|| panic!("{unit}"));
        assert_eq!(door.motion, crate::interact::DoorMotion::Lift);
        assert_eq!(door.node, format!("DOOR-{}", unit.replace('_', "-")), "the kit node the game raises");
        let lock = door.lock.as_deref().expect("locked");
        let key = d.loot.keys.iter().find(|k| k.id == lock).unwrap_or_else(|| panic!("{lock} is a loot.ron key"));
        assert_eq!(key.door, door.key);
        assert!(!crate::interact::may_operate(door, 0, &d.loot.keys));
        let held = 1u64 << d.loot.key_index(lock).unwrap();
        assert!(crate::interact::may_operate(door, held, &d.loot.keys));
    }
    let yard_y = m.terrain.height_at(b(1145.0, 826.0, 0.0)).unwrap();
    let walk_in = |x: f32, y: f32, feet: f32, yaw: f32| {
        let mods = MoveModifiers::unarmored(&d);
        let mut st = MoveState::spawn(b(x, y, yard_y + feet + 0.02), d.movement.jetpack.fuel_s);
        let input = InputFrame { movement: Vec2::Y, yaw, ..Default::default() };
        for _ in 0..(2.0 / DT) as usize {
            movement::step(&d, level, &mut st, &input, &mods, DT);
        }
        st
    };
    let pose = |open: &str| {
        let states: Vec<crate::interact::DoorState> = level
            .doors
            .iter()
            .map(|x| {
                let a = if x.key == open { 100.0 } else { 0.0 };
                crate::interact::DoorState { angle_deg: a, target_deg: a }
            })
            .collect();
        level.pose_doors(&states);
    };
    const WEST: f32 = FRAC_PI_2;
    // R3E05: west into the unit (its curtain at x 1136.92..1136.97, y 819.0..821.6) from the 1.3 m gap between the
    // door and the sedan parked along A3's west side in front of it
    pose("");
    let st = walk_in(1137.65, 820.3, 0.0, WEST);
    assert!(st.pos.x > 1137.0, "the shut door stops a player: {}", st.pos);
    let shot = level.world.raycast(b(1137.65, 820.3, yard_y + 1.3), Vec3::NEG_X, 10.0).map(|h| h.0);
    assert!(shot.is_some_and(|t| (t - 0.68).abs() < 0.1), "the shut curtain catches a shot at its face: {shot:?}");
    pose("storage_R3E05");
    let st = walk_in(1137.65, 820.3, 0.0, WEST);
    assert!(st.pos.x < 1135.8, "raised: in the unit: {}", st.pos);
    let shot = level.world.raycast(b(1137.65, 820.3, yard_y + 1.3), Vec3::NEG_X, 10.0).map(|h| h.0);
    assert!(shot.is_none_or(|t| t > 1.2), "raised: a shot goes in: {shot:?}");
    // H1_lock: the block's upper corridor (+3.6), east into the deep unit (its curtain at x 1199.23..1199.28)
    pose("");
    let st = walk_in(1197.9, 849.55, 3.6, EAST);
    assert!(st.pos.x < 1199.2, "the shut door stops a player: {}", st.pos);
    pose("storage_H1_lock");
    let st = walk_in(1197.9, 849.55, 3.6, EAST);
    assert!(st.pos.x > 1200.5 && (st.pos.y - yard_y - 3.6).abs() < 0.1, "raised: in the unit: {}", st.pos);
    pose("");
    // The keys: they lie on the office's key cabinet and floor safe (`LootFile::rest_point`), within F's reach of the
    // eye of a player standing on the office floor nearby, with nothing in between.
    let sh = m.showhome.as_ref().unwrap();
    for id in ["storage_loot_office_keys", "storage_loot_office_safe"] {
        let s = sh.placements.loot_spots.iter().find(|l| l.id == id).unwrap();
        let at = crate::loot::LootFile::rest_point(
            &level.world,
            b(s.position[0] as f32, s.position[1] as f32, s.position[2] as f32),
        );
        assert!(at.y > s.position[2] as f32 + 0.2, "{id}: the key lies on its container: {at}");
        let eye_h = d.movement.eye_height.stand;
        let reachable = (0..16).any(|k| {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            (0..3).any(|r| {
                let r = 0.6 + 0.25 * r as f32;
                let foot = b(s.position[0] as f32 + r * a.cos(), s.position[1] as f32 + r * a.sin(), yard_y + 1.0);
                let down = level.world.trace_box(foot, foot - Vec3::Y * 2.0, STAND * Vec3::new(1.0, 0.0, 1.0));
                if !down.hit() || down.start_solid || !down.walkable || (down.end.y - yard_y - 0.15).abs() > 0.1 {
                    return false;
                }
                let feet = down.end + Vec3::Y * 0.02;
                let centre = feet + Vec3::Y * (STAND.y + 0.02);
                if level.world.trace_solid(centre, centre, STAND).start_solid {
                    return false;
                }
                let eye = feet + Vec3::Y * eye_h;
                let to = at - eye;
                let seen = level.world.raycast(eye, to.normalize(), to.length() - 0.05).is_none();
                to.length() <= d.interact.reach_m && seen
            })
        });
        assert!(reachable, "{id}: a player on the office floor reaches it with F");
    }
}
