//! HOLLOW SUN's level tests: the ground, the spawns, the routes and the layer changes with the real controller.

use super::layout::{self, Piece, Role};
use super::terrain::{self, SIZE};
use crate::maps::test_util::*;
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

fn level() -> &'static crate::level::Level {
    static L: OnceLock<crate::level::Level> = OnceLock::new();
    L.get_or_init(layout::level)
}

/// The top surface (ground or a piece's top, whichever is higher; holes show their roofs) on a 1 m grid, for the
/// blockout picture.
pub fn top_grid(pieces: &[Piece], step: f32) -> (usize, usize, Vec<f32>) {
    let g = terrain::ground();
    let (nx, ny) = ((SIZE.0 / step) as usize + 1, (SIZE.1 / step) as usize + 1);
    let mut z = vec![f32::NAN; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (i as f32 * step, j as f32 * step);
            let (qi, qj) = (
                ((x / terrain::CELL) as usize).min(terrain::NX - 2),
                ((y / terrain::CELL) as usize).min(terrain::NY - 2),
            );
            if !g.quad_holed(qi, qj) {
                z[j * nx + i] = g.at(x, y);
            }
        }
    }
    for p in pieces.iter().filter(|p| p.role != Role::Clip) {
        let (lo, hi) = p.prism.bounds();
        let (i0, i1) = ((lo.x / step).floor().max(0.0) as usize, ((hi.x / step).ceil() as usize).min(nx - 1));
        let (j0, j1) = ((lo.y / step).floor().max(0.0) as usize, ((hi.y / step).ceil() as usize).min(ny - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, y) = (i as f32 * step, j as f32 * step);
                let top = p.prism.top.at(x, y);
                if p.prism.contains(Vec3::new(x, y, top - 0.02), -0.01)
                    || p.prism.contains(Vec3::new(x, y, (top + p.prism.bottom.at(x, y)) / 2.0), -0.01)
                {
                    let k = j * nx + i;
                    if z[k].is_nan() || top > z[k] {
                        z[k] = top;
                    }
                }
            }
        }
    }
    (nx, ny, z)
}

/// Writes a float grid as a .npy file (row 0 = south).
fn write_npy(path: &std::path::Path, nx: usize, ny: usize, z: &[f32]) {
    let mut header = format!("{{'descr': '<f4', 'fortran_order': False, 'shape': ({ny}, {nx}), }}");
    while (10 + header.len() + 1) % 64 != 0 {
        header.push(' ');
    }
    header.push('\n');
    let mut bytes = b"\x93NUMPY\x01\x00".to_vec();
    bytes.extend((header.len() as u16).to_le_bytes());
    bytes.extend(header.as_bytes());
    for v in z {
        bytes.extend(v.to_le_bytes());
    }
    std::fs::write(path, bytes).unwrap();
}

/// The blockout's top surface as `top.npy` (1 m) in `$HOLLOW_SUN_OUT` (the scratch folder's scripts draw it).
#[test]
#[ignore]
fn export_blockout() {
    let out = std::path::PathBuf::from(std::env::var("HOLLOW_SUN_OUT").expect("HOLLOW_SUN_OUT"));
    let (_, pieces) = layout::build_art();
    let (nx, ny, z) = top_grid(&pieces, 1.0);
    write_npy(&out.join("top.npy"), nx, ny, &z);
    // without the fill (the painted pieces): what the fill pass's script lays its pieces on
    let base: Vec<Piece> = pieces.into_iter().filter(|p| p.paint.is_none()).collect();
    let (nx, ny, z) = top_grid(&base, 1.0);
    write_npy(&out.join("base.npy"), nx, ny, &z);
}

/// Writes (`$HOLLOW_SUN_OUT/places.txt`) the buildings' rooms (wall-and-roof pieces' roofs) and the docks, for placing loot by hand.
#[test]
#[ignore]
fn print_places() {
    use std::fmt::Write;
    let mut o = String::new();
    let (_, pieces) = layout::build_art();
    for p in pieces.iter().filter(|p| p.role == Role::Roof) {
        let (lo, hi) = p.prism.bounds();
        writeln!(o, "roof x {:.1}..{:.1} y {:.1}..{:.1} z {:.1}", lo.x, hi.x, lo.y, hi.y, lo.z).unwrap();
    }
    writeln!(o, "docks {:?}", super::movers::docks()).unwrap();
    for (a, b) in super::places::ziplines() {
        writeln!(o, "zip {a} -> {b}").unwrap();
    }
    let out = std::path::PathBuf::from(std::env::var("HOLLOW_SUN_OUT").expect("HOLLOW_SUN_OUT"));
    std::fs::write(out.join("places.txt"), o).unwrap();
}

#[test]
fn the_ground_is_built_and_the_map_fits_its_size() {
    let l = level();
    let t = l.world.terrain.as_ref().unwrap();
    assert_eq!((t.0.nx, t.0.ny), (terrain::NX, terrain::NY));
    let (lo, hi) = t.0.bounds();
    assert!(lo.x >= -0.01 && hi.x <= SIZE.0 + 0.01 && -hi.z >= -0.01 && -lo.z <= SIZE.1 + 0.01);
    // the mesas and the floor where MAP.md puts them
    let g = terrain::ground();
    for (x, y, z, what) in
        [(250.0, 690.0, 86.0, "the West Mesa"), (900.0, 800.0, 92.0, "Signal Mesa"), (700.0, 520.0, 0.5, "the floor")]
    {
        assert!((g.at(x, y) - z).abs() < 3.0, "{what} at {}", g.at(x, y));
    }
}

#[test]
fn spawns_are_grounded_and_walk_away() {
    let _posed = posing();
    let l = level();
    assert_spawns_grounded(l);
    for team in [crate::level::Team::A, crate::level::Team::B] {
        assert!(l.spawns.iter().filter(|s| s.team == Some(team)).count() >= 10);
    }
    let data = vetf_sim::data::GameData::embedded();
    for s in &l.spawns {
        assert_walks_away(l, crate::movement::MoveState::spawn(s.pos, data.movement.jetpack.fuel_s), s.yaw);
    }
}

fn d(x: f32, y: f32, z: f32) -> Vec3 {
    crate::maps::design(x, y, z)
}

/// The yaw facing from `a` toward `b` (Bevy points).
fn yaw_to(a: Vec3, b: Vec3) -> f32 {
    let v = b - a;
    (-v.x).atan2(-v.z)
}

/// Runs the real controller from `start` (design feet) through `points` (design x, y), steering toward each in turn
/// with the movers posed at their pose `t0` seconds into the raid plus the time walked (so doors and cabins move as
/// they would). Every point must be reached within 1.2 m; never inside anything. Returns the end state.
fn follow(name: &str, start: Vec3, points: &[(f32, f32)], t0: f32) -> crate::movement::MoveState {
    use crate::input::{Buttons, InputFrame};
    let _posed = posing();
    let l = level();
    let data = vetf_sim::data::GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let mut st = crate::movement::MoveState::spawn(d(start.x, start.y, start.z), data.movement.jetpack.fuel_s);
    let dt = 1.0 / 60.0;
    let mut tick = (t0 * 60.0) as u32;
    for (k, &(x, y)) in points.iter().enumerate() {
        let mut t = 0.0;
        loop {
            let flat = Vec2::new(x - st.pos.x, -y - st.pos.z);
            if flat.length() < 1.2 {
                break;
            }
            assert!(
                t < 90.0,
                "{name}: stuck before point {k} ({x}, {y}) at design ({:.1}, {:.1}, {:.1})",
                st.pos.x,
                -st.pos.z,
                st.pos.y
            );
            l.pose_scripted(tick, 60.0);
            let yaw = (-flat.x).atan2(-flat.y);
            let input = InputFrame { movement: Vec2::Y, yaw, pitch: 0.0, buttons: Buttons(0), ..Default::default() };
            crate::movement::step(&data, l, &mut st, &input, &mods, dt);
            if tick % 30 == 0 && std::env::var("HOLLOW_SUN_TRACE").is_ok_and(|v| v == name) {
                eprintln!("{name} {k} t {t:.1}: ({:.1}, {:.1}, {:.1})", st.pos.x, -st.pos.z, st.pos.y);
            }
            assert!(
                !inside_solid(l, &st),
                "{name}: inside something at design ({:.1}, {:.1}, {:.1})",
                st.pos.x,
                -st.pos.z,
                st.pos.y
            );
            t += dt;
            tick += 1;
        }
    }
    st
}

/// The tests share one level, and posing its movers is global: a test that poses them holds this while it runs.
fn posing() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The design height of a state's feet.
fn z(st: &crate::movement::MoveState) -> f32 {
    st.pos.y
}

/// The points up (or down) a [`layout::Kit::stair`] tower: lane middles, flight by flight, ending on the top landing.
fn stair_points(r: [f32; 4], z0: f32, z1: f32, along_y: bool, top_far: bool, down: bool) -> Vec<(f32, f32)> {
    let mut n = ((z1 - z0) / 3.5).ceil().max(1.0) as usize;
    if (n % 2 == 1) != top_far {
        n += 1;
    }
    let [x0, y0, x1, y1] = r;
    let (s0, s1, w0, w1) = if along_y { (y0, y1, x0, x1) } else { (x0, x1, y0, y1) };
    let wm = (w0 + w1) / 2.0;
    let lane = |f: usize| if f % 2 == 0 { (w0 + wm) / 2.0 } else { (wm + w1) / 2.0 };
    let pt = |s: f32, w: f32| if along_y { (w, s) } else { (s, w) };
    let mut v = vec![pt(s0 + 1.0, lane(0))];
    for f in 0..n {
        let end = if f % 2 == 0 { s1 - 1.0 } else { s0 + 1.0 };
        v.push(pt(end, lane(f)));
        if f + 1 < n {
            v.push(pt(end, lane(f + 1)));
        }
    }
    if down {
        v.reverse();
    }
    v
}

/// A standing player fits at a design point on a floor: ground within `tol` under it, flat, nothing in the box.
fn stands_at(p: Vec3, tol: f32) -> Result<f32, String> {
    let l = level();
    let c = d(p.x, p.y, p.z + HALF.y + 1.0);
    let t = l.world.trace_box(c, c - Vec3::Y * (2.0 + tol), HALF);
    if !t.hit() || t.start_solid {
        return Err(format!("no floor under {p} ({t:?})"));
    }
    let feet = t.end.y - HALF.y;
    if (feet - p.z).abs() > tol {
        return Err(format!("floor at {feet}, not {}", p.z));
    }
    if t.normal.y < 0.7 {
        return Err(format!("floor too steep ({:?})", t.normal));
    }
    let c = d(p.x, p.y, feet + HALF.y + 0.02);
    if !l.world.box_free(c, HALF) {
        return Err(format!("a player does not fit at {p}"));
    }
    Ok(feet)
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn every_raid_point_stands_on_walkable_ground() {
    let _posed = posing();
    let l = level();
    l.pose_scripted(0, 60.0);
    let mut bad = Vec::new();
    for (what, p, z) in super::raid::all_points() {
        let z = z.or_else(|| super::raid::surface(l, p.x, p.y, 130.0)).unwrap_or(f32::NAN);
        if let Err(e) = stands_at(p.extend(z), 0.6) {
            bad.push(format!("{what} at {p}: {e}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn every_zipline_rides_and_lands() {
    let _posed = posing();
    let l = level();
    let mut bad = Vec::new();
    for (i, (a, b)) in super::places::ziplines().into_iter().enumerate() {
        let from = d(a.x, a.y, a.z - 2.5);
        let yaw = yaw_to(from, d(b.x, b.y, b.z));
        let ride = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ride_zipline(l, from, crate::movement::MoveMode::Ground, yaw, None, 40.0)
        }));
        let Ok((ticks, off)) = ride else {
            bad.push(format!("Z{} {a} -> {b}: the ride failed (above)", i + 1));
            continue;
        };
        let end = ticks.last().unwrap();
        let at = |p: Vec3| format!("({:.1}, {:.1}, {:.1})", p.x, -p.z, p.y);
        if off <= 120 || end.mode != crate::movement::MoveMode::Ground || (end.pos.y - (b.z - 2.5)).abs() >= 1.5 {
            bad.push(format!(
                "Z{} {a} -> {b}: rode {off} ticks, left at {}, ended {:?} at {}",
                i + 1,
                at(ticks[off].pos),
                end.mode,
                at(end.pos)
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_riser_climbs_from_the_turbine_hall_to_the_portal_yard() {
    let mut pts = vec![(560.0, 679.0), (596.0, 679.0), (603.0, 679.0), (604.0, 669.0)];
    pts.extend(stair_points([607.0, 668.0, 612.0, 686.0], 1.0, 40.0, true, true, false));
    pts.push((608.0, 692.0));
    let st = follow("riser", Vec3::new(560.0, 679.0, 2.0), &pts, 100.0);
    assert!((z(&st) - 40.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_portal_runs_from_the_yard_into_the_core_hall() {
    let st = follow(
        "portal",
        Vec3::new(620.0, 695.0, 40.0),
        &[(640.0, 695.0), (659.0, 695.0), (699.0, 695.0), (708.0, 696.0)],
        100.0,
    );
    assert!((z(&st) - 30.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_crest_tunnel_reaches_the_control_gallery_and_its_stair_the_floor() {
    let st = follow(
        "crest tunnel",
        Vec3::new(648.0, 719.0, 60.0),
        &[
            (657.0, 719.0),
            (699.0, 719.0),
            (706.0, 719.0),
            (706.0, 711.0),
            (713.0, 710.75),
            (727.0, 710.75),
            (730.0, 704.0),
        ],
        100.0,
    );
    assert!((z(&st) - 30.0).abs() < 0.2, "{}", z(&st));
    // and stair A back up to the gallery
    let st =
        follow("stair A", Vec3::new(713.25, 718.0, 30.0), &[(713.25, 722.0), (713.25, 737.0), (708.0, 737.0)], 100.0);
    assert!((z(&st) - 40.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_intake_shaft_and_tunnel_open_in_the_dry_window() {
    let mut pts = vec![(640.0, 721.0), (635.5, 719.5), (635.5, 717.0)];
    pts.extend(stair_points([634.0, 706.0, 639.0, 718.0], 30.0, 60.0, true, true, true));
    pts.extend([(637.0, 707.5), (642.0, 710.0), (660.0, 710.0), (699.0, 710.0), (706.0, 704.0)]);
    // the first vent is at 240 s: the dry window is 250-340
    let st = follow("intake", Vec3::new(645.0, 722.0, 60.0), &pts, 200.0);
    assert!((z(&st) - 30.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_crest_stair_climbs_to_signal_edge() {
    let mut pts = vec![(645.0, 723.25)];
    pts.extend(stair_points([646.5, 722.0, 657.5, 727.0], 60.0, 92.0, false, true, false));
    pts.extend([(663.0, 724.5), (670.0, 724.5)]);
    let st = follow("crest stair", Vec3::new(640.0, 723.25, 60.0), &pts, 100.0);
    assert!((z(&st) - 92.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_galleries_run_between_their_stairs() {
    let pts = [
        (524.0, 679.5),
        (509.5, 679.5),
        (512.0, 686.0),
        (575.0, 691.8),
        (581.0, 691.8),
        (593.0, 691.8),
        (596.0, 686.0),
    ];
    let st = follow("galleries", Vec3::new(530.0, 679.5, 2.0), &pts, 100.0);
    assert!((z(&st) - 2.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_dam_crest_runs_end_to_end() {
    let st = follow(
        "crest",
        Vec3::new(450.0, 714.0, 60.0),
        &[(464.0, 721.0), (500.0, 740.0), (589.0, 740.0), (631.0, 724.0), (644.0, 721.0)],
        0.0,
    );
    assert!((z(&st) - 60.0).abs() < 0.2, "{}", z(&st));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn the_mesa_road_and_the_abutment_stair_join_the_west_mesa_to_swallow_row() {
    let st = follow(
        "mesa road",
        Vec3::new(300.0, 712.0, 86.0),
        &[(320.0, 712.0), (431.0, 712.0), (462.0, 700.0), (465.0, 695.0)],
        0.0,
    );
    assert!((z(&st) - 60.0).abs() < 0.2, "{}", z(&st));
}

/// Containers' sizes (CONTAINERS.md: across the front, front to back, tall), the map's own three included.
const CONTAINERS: [(&str, [f32; 3]); 17] = [
    ("supply_crate", [1.0, 1.2, 1.55]),
    ("ammo_box", [0.55, 0.8, 0.85]),
    ("med_case", [0.56, 0.66, 0.6]),
    ("weapon_case", [0.62, 1.3, 0.6]),
    ("secure_safe", [1.4, 0.8, 1.0]),
    ("gang_box", [0.9, 1.3, 1.45]),
    ("duffel", [0.55, 1.0, 0.45]),
    ("frame_canister", [1.05, 1.2, 1.3]),
    ("drop_cache", [1.45, 1.3, 1.9]),
    ("filing_cabinet", [1.15, 0.52, 1.36]),
    ("locker", [0.98, 0.86, 1.92]),
    ("cooler", [0.62, 0.95, 1.0]),
    ("ewaste_cage", [1.65, 1.25, 1.78]),
    ("backpack", [0.8, 0.56, 0.38]),
    ("fuel_cask", [2.5, 1.15, 1.22]),
    ("survey_case", [0.62, 0.95, 0.62]),
    ("blasting_box", [0.85, 1.15, 1.35]),
];

/// Every loot spot (`assets/maps/hollow_sun/loot.ron`) parses, stands on a walkable floor or surface (within 5 cm of
/// its z), and has room for the largest thing it can hold: the container's box, turned to its yaw, clear of every
/// brush (the movers posed as at 200 s, when the Cask Vault is shut: the vault's trolleys still count).
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn every_loot_spot_sits_on_walkable_ground_and_none_is_inside_a_brush() {
    let doc =
        crate::build_mode::Placements::from_ron(include_str!("../../../../../assets/maps/hollow_sun/loot.ron"))
            .expect("loot.ron parses");
    assert_eq!(doc.map_id, super::MAP_ID);
    let _posed = posing();
    let l = level();
    l.pose_scripted(200 * 60, 60.0);
    let mut bad = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for s in &doc.loot_spots {
        assert!(seen.insert(s.id.clone()), "{} twice", s.id);
        let [x, y, z] = s.position.map(|v| v as f32);
        let from = d(x, y, z + 0.3);
        let t = l.world.trace_box(from, from - Vec3::Y * 3.0, Vec3::ZERO);
        if !t.hit() || t.start_solid {
            bad.push(format!("{}: nothing under ({x}, {y}, {z})", s.id));
            continue;
        }
        if (t.end.y - z).abs() > 0.05 || t.normal.y < 0.7 {
            bad.push(format!("{}: the surface is at {:.2} (normal {:.2})", s.id, t.end.y, t.normal.y));
            continue;
        }
        // the box it needs: the largest choice's, or a loose item's
        let mut half = Vec3::new(0.15, 0.1, 0.15);
        for c in s.choices.keys().filter(|c| c.as_str() != "none") {
            let Some((_, [w, dp, h])) = CONTAINERS.iter().find(|(id, _)| id == c) else {
                bad.push(format!("{}: no container {c}", s.id));
                continue;
            };
            // the front faces yaw: depth along it, width across; design yaw 0 = east = Bevy +x
            let yaw = s.yaw_deg.unwrap_or(0.0).to_radians() as f32;
            let (along, across) = (Vec2::new(yaw.cos(), yaw.sin()), Vec2::new(-yaw.sin(), yaw.cos()));
            let ext = (along * dp / 2.0).abs() + (across * w / 2.0).abs();
            half = half.max(Vec3::new(ext.x, h / 2.0, ext.y) * 0.95);
        }
        // (0.15 m up: a case on a sloping slot floor stands on its feet)
        if !l.world.box_free(d(x, y, z + half.y + 0.15), half) {
            bad.push(format!("{}: no room for {half} at ({x}, {y}, {z})", s.id));
        }
        if let Some(g) = &s.group {
            assert!(doc.loot_groups.iter().any(|gr| &gr.id == g), "{}: no group {g}", s.id);
        }
    }
    for g in &doc.loot_groups {
        let members = doc.loot_spots.iter().filter(|s| s.group.as_ref() == Some(&g.id)).count() as u32;
        assert!(g.min <= g.max && g.max <= members, "group {} picks {}..={} of {members}", g.id, g.min, g.max);
    }
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(doc.loot_spots.len() >= 60, "{}", doc.loot_spots.len());
}

/// Every connector cut into the ground (MAP.md 5.3: the Chimney, the Tram Stair, the Ferry Steps, the Red Chute, the
/// Anvil Steps, the Talus Run, the Ranch Trail, the Quarry Ramp, the Mesa Road, the slots) is walked by the real
/// controller from end to end, down and back up.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn every_cut_connector_walks_both_ways() {
    let names = [
        "chimney",
        "tram_stair",
        "ferry_steps",
        "red_chute",
        "anvil_steps",
        "talus_run",
        "ranch_trail",
        "quarry_ramp",
        "dry_fork",
        "corkscrew",
    ];
    let mut bad = Vec::new();
    for name in names {
        let cut = terrain::cuts().iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no cut {name}"));
        for back in [false, true] {
            let mut pts: Vec<(Vec2, f32)> = cut.pts.iter().map(|&(p, z, _)| (p, z)).collect();
            if back {
                pts.reverse();
            }
            let (p0, _) = pts[0];
            let path: Vec<(f32, f32)> = pts[1..].iter().map(|(p, _)| (p.x, p.y)).collect();
            let end = pts.last().unwrap().1;
            // (a cut's square end meets the ground beyond it: start on the surface there)
            let z0 = terrain::ground().at(p0.x, p0.y) + 0.05;
            let walk = std::panic::catch_unwind(|| follow(name, p0.extend(z0), &path, 100.0));
            match walk {
                // (the ends meet floors whose height varies round the cut's own)
                Ok(st) if (z(&st) - end).abs() < 1.5 => {}
                Ok(st) => bad.push(format!("{name} (back: {back}): ended at {:.1}, not {end}", z(&st))),
                Err(_) => bad.push(format!("{name} (back: {back}): failed (above)")),
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The fill (`hollow_sun.ron` `fill`) is valid builder blockout: every piece passes the builder's own check (a stable
/// id, positive sizes, a shape's own fields), no id twice, a paint of `builder.ron`'s palette, no tilt (not built
/// here), inside the map.
#[test]
fn the_fill_is_valid_blockout() {
    let d = super::data::HollowSunData::get();
    assert!(d.fill.len() >= 500, "{} fill pieces", d.fill.len());
    let paints = [
        "grey", "white", "dark", "concrete", "brick", "wood", "metal", "sheet", "sand", "sage", "teal", "coral",
        "accent",
    ];
    let mut seen = std::collections::HashSet::new();
    for p in &d.fill {
        if let Err(e) = p.validate() {
            panic!("{}: {e:?}", p.id);
        }
        assert!(seen.insert(p.id.clone()), "{} twice", p.id);
        assert!(p.tilt_deg.is_none(), "{}: a tilt is not built", p.id);
        assert!(paints.contains(&p.paint.as_str()), "{}: paint {}", p.id, p.paint);
        let [x, y, z] = p.position;
        assert!((0.0..=SIZE.0 as f64).contains(&x) && (0.0..=SIZE.1 as f64).contains(&y), "{} at {x}, {y}", p.id);
        assert!(z > -10.0 && z + p.dimensions_m[2] < layout::CEILING as f64, "{} from {z}", p.id);
    }
}

/// No main route (`hollow_sun.ron` `routes`: the floor's banks, the ledges, the crest, the mesas' paths between the
/// spawns and the places) runs open longer than its limit (25 m): every 2 m along it, something stands at least 1 m
/// over the route's ground within 6 m (a piece, a wall of rock, a rise), or the stretch counts as open.
#[test]
fn no_main_route_runs_open_longer_than_its_limit() {
    let routes = &super::data::HollowSunData::get().routes;
    assert!(routes.len() >= 20, "{} routes", routes.len());
    let (_, pieces) = layout::build_art();
    let (nx, ny, top) = top_grid(&pieces, 1.0);
    let at = |i: i64, j: i64| {
        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 { f32::NAN } else { top[j as usize * nx + i as usize] }
    };
    let mut bad = Vec::new();
    for r in routes {
        let mut dense = Vec::new();
        for w in r.points.windows(2) {
            let (a, b) = (Vec2::new(w[0].0, w[0].1), Vec2::new(w[1].0, w[1].1));
            let n = ((a.distance(b) / 2.0) as usize).max(1);
            dense.extend((0..n).map(|t| a + (b - a) * t as f32 / n as f32));
        }
        dense.extend(r.points.last().map(|p| Vec2::new(p.0, p.1)));
        let (mut run, mut start, mut prev): (f32, Option<Vec2>, Option<Vec2>) = (0.0, None, None);
        for p in dense {
            let (i, j) = (p.x.round() as i64, p.y.round() as i64);
            let h0 = at(i, j);
            if h0.is_nan() {
                continue;
            }
            let mut cover = false;
            'w: for dj in -6..=6 {
                for di in -6..=6 {
                    if at(i + di, j + dj) >= h0 + 1.0 {
                        cover = true;
                        break 'w;
                    }
                }
            }
            if cover {
                if run > r.open_m {
                    bad.push(format!("{}: open {run:.0} m from {:?} to {:?}", r.id, start, prev));
                }
                (run, start) = (0.0, None);
            } else if start.is_none() {
                start = Some(p);
            } else if let Some(q) = prev {
                run += q.distance(p);
            }
            prev = Some(p);
        }
        if run > r.open_m {
            bad.push(format!("{}: open {run:.0} m from {:?} to its end", r.id, start));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// An extraction raid can start and end on the map: from every drop-pod point (MAP.md 8.1) and every team spawn, a
/// body walks (the bots' walk grid: steps, slopes to 46 degrees, drops of 1 m; no ziplines, trams, lifts or jets) to
/// every extract (MAP.md 7: the Uplink's pad, the Cliff Lift's foot and its head, the Overland Terminal's platform,
/// the Drain Adit), with the doors as between vents.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_hollow_sun --features slow-tests")]
fn every_extract_is_reached_on_foot_from_every_spawn() {
    use crate::ai::nav::{NavSpec, WalkGrid};
    let _posed = posing();
    let l = level();
    l.pose_scripted(200 * 60, 60.0);
    let spec = NavSpec {
        cell_m: 1.0,
        body_half: (0.32, 0.9, 0.32),
        step_up_m: 0.35,
        max_slope_deg: 46.0,
        max_drop_m: 1.0,
        max_cells: 6_000_000,
        max_reach_m: 0.0,
        path_budget: 6_000_000,
    };
    let mut starts: Vec<(String, Vec3)> = super::raid::insertion_points(l)
        .into_iter()
        .map(|(id, _, p)| (format!("drop pod {id}"), d(p.x, p.y, p.z)))
        .collect();
    starts.extend(
        l.spawns.iter().enumerate().filter(|(i, _)| i % 6 == 0).map(|(i, s)| (format!("team spawn {i}"), s.pos)),
    );
    assert!(starts.len() >= 24, "{} starts", starts.len());
    let seeds: Vec<Vec3> = starts.iter().map(|s| s.1).collect();
    let t0 = std::time::Instant::now();
    let g = WalkGrid::build(&l.world, &seeds, &spec, layout::KILL_Y);
    eprintln!("hollow_sun walk grid: {} cells in {:.1} s", g.len(), t0.elapsed().as_secs_f32());
    let mut goals: Vec<(String, Vec2)> = super::data::HollowSunData::get()
        .raid
        .extracts
        .iter()
        .map(|x| (format!("{} {}", x.id, x.name), Vec2::new(x.at.0, x.at.1)))
        .collect();
    // the Cliff Lift's ride starts at its foot (its cage stands there at the raid's start)
    goals.push(("X2 CLIFF LIFT (foot)".into(), Vec2::new(797.0, 402.0)));
    let mut bad = Vec::new();
    for (what, p) in &goals {
        let Some(z) = super::raid::surface(l, p.x, p.y, 130.0) else {
            bad.push(format!("{what}: no ground"));
            continue;
        };
        let goal = d(p.x, p.y, z);
        for (from, s) in &starts {
            match g.path(*s, goal) {
                Some(path) if path.last().is_some_and(|e| e.distance(goal) < 3.0) => {}
                Some(path) => bad.push(format!("{from} -> {what}: ends at {:?}", path.last())),
                None => bad.push(format!("{from} -> {what}: no walk")),
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// M8's haul trucks (DIRECTION_LOG 58): every stop is on the route and on the Shelf's road (z 40), and the truck
/// standing there leaves the road's drop side open: a player passes between it and the barriers.
#[test]
fn the_haul_trucks_stand_on_the_shelf_at_their_stops() {
    let h = super::data::HollowSunData::get().haul_trucks.as_ref().expect("haul_trucks");
    assert!(h.route.len() >= 20 && h.stops.len() >= 3 && h.count >= 1);
    let g = terrain::ground();
    for s in &h.stops {
        let p = Vec2::new(s.at.0, s.at.1);
        let route: Vec<Vec2> = h.route.iter().map(|q| Vec2::new(q.0, q.1)).collect();
        let near = route
            .windows(2)
            .map(|w| {
                let ab = w[1] - w[0];
                p.distance(w[0] + ab * ((p - w[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0))
            })
            .fold(f32::INFINITY, f32::min);
        assert!(near < 2.0, "{}: {near} m off the route", s.id);
        assert!((g.at(p.x, p.y) - terrain::LEDGE_E.z).abs() < 0.1, "{}: ground {}", s.id, g.at(p.x, p.y));
        // the lane beside it, toward the gorge: 2.5 m past the truck's side, a player fits
        let dir = Vec2::from_angle(s.yaw_deg.to_radians());
        let toward_gorge = {
            let side = Vec2::new(-dir.y, dir.x);
            let gp = super::geo::gorge_pos(p);
            if super::geo::gorge_pos(p + side).d.abs() < gp.d.abs() { side } else { -side }
        };
        let q = p + toward_gorge * (h.size_m.1 / 2.0 + 1.2);
        assert!(stands_at(q.extend(terrain::LEDGE_E.z), 0.2).is_ok(), "{}: no way past at {q}", s.id);
    }
}
