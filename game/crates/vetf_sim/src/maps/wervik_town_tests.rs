//! WERVIK TOWN: the real centre slice (phase B round 1) loads, plays and holds its rules: the spawns, the bounds
//! wall, no crossing the river, the quay steps, the shut houses and the open shops, the bridge to the Border Post.

use super::*;
use crate::build_mode::collision::design_to_bevy;
use crate::maps::test_util::{HALF, assert_spawns_grounded, surface_below, walk};
use crate::movement::collision::SKIN;
use std::sync::OnceLock;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// Loaded once for the whole file.
fn town() -> &'static CorePreview {
    static MAP: OnceLock<CorePreview> = OnceLock::new();
    MAP.get_or_init(|| TOWN.load(&assets()).expect("WERVIK TOWN loads"))
}

/// The deployed layout report.
fn layout() -> &'static serde_json::Value {
    static LAYOUT: OnceLock<serde_json::Value> = OnceLock::new();
    LAYOUT
        .get_or_init(|| serde_json::from_slice(&fs::read(TOWN.folder(&assets()).join("layout.json")).unwrap()).unwrap())
}

fn num(v: &serde_json::Value) -> f32 {
    v.as_f64().unwrap() as f32
}

/// A design-frame point (x, y, z) in Bevy coordinates.
fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::from_array(design_to_bevy([x as f64, y as f64, z as f64], town().origin).map(|v| v as f32))
}

/// The ground height (design z) under a design point, from high above.
fn ground(x: f32, y: f32) -> f32 {
    surface_below(&town().level, at(x, y, 40.0))
}

fn inside_slice(x: f32, y: f32) -> bool {
    let sl: Vec<(f32, f32)> = layout()["slice"].as_array().unwrap().iter().map(|p| (num(&p[0]), num(&p[1]))).collect();
    let mut inside = false;
    for i in 0..sl.len() {
        let (x0, y0) = sl[i];
        let (x1, y1) = sl[(i + 1) % sl.len()];
        if (y0 > y) != (y1 > y) && x < x0 + (y - y0) * (x1 - x0) / (y1 - y0) {
            inside = !inside;
        }
    }
    inside
}

#[test]
fn the_town_loads_its_lods_landmarks_terrain_collision_and_props() {
    let m = town();
    assert_eq!(m.level.name, "wervik_town");
    assert_eq!(by_name(" Wervik_Town "), Some(TOWN));
    assert_eq!(by_name("wervik"), Some(TEST));
    let scenes: Vec<&str> = m.kit_scenes.iter().map(|s| s.rsplit('/').next().unwrap()).collect();
    assert_eq!(scenes, ["houses_lod0.glb", "houses_lod1.glb", "houses_lod2.glb", "landmarks.glb", "ground.glb"]);
    assert!(m.kit_scenes.iter().all(|s| s.starts_with("maps/wervik_town/") && assets().join(s).is_file()));
    assert!(m.level.world.terrain.is_some(), "the walkable ground is a height field");
    assert!(m.volumes.len() > 4000, "{} volumes", m.volumes.len());
    assert!(m.level.world.indexed());
    let counts = &layout()["counts"];
    assert!(counts["houses"].as_u64().unwrap() > 250, "every footprint the slice touches is built");
    assert!(counts["shops"].as_u64().unwrap() >= 20, "a few open shops per block");
    for id in ["boom_barrier", "guard_hut", "shop_counter", "shop_shelf", "site_fence_bay_tarp", "kit_tree_birch_b"] {
        assert!(m.placements.instances.iter().any(|r| r.prop_id == id), "{id} is placed");
    }
    assert_eq!(m.placements.extracts.len(), 1, "the Border Post (X3)");
    assert_eq!(m.placements.extracts[0].name, "Border Post");
    let thumb = TOWN.manifest(&assets()).unwrap().thumbnail.unwrap();
    assert!(TOWN.folder(&assets()).join(thumb).is_file());
    // real north, 1:1: the town hall square, the church tower and Steenakker where the data puts them
    for (x, y) in [(35.0, 42.0), (-95.0, -95.0), (26.0, 224.0)] {
        assert!(inside_slice(x, y), "{x}, {y}");
    }
}

#[test]
fn spawns_stand_on_the_ground_by_their_squares() {
    let m = town();
    assert_eq!(m.level.spawns.len(), m.placements.spawns.len(), "every authored spawn is accepted");
    assert_spawns_grounded(&m.level);
    for s in &m.level.spawns {
        let c = s.pos + Vec3::Y * (HALF.y + SKIN * 2.);
        assert!(!m.level.world.trace_solid(c, c, HALF).start_solid, "spawn {:?} is clear", s.pos);
        let (x, y) = (s.pos.x + m.origin[0] as f32, -s.pos.z + m.origin[1] as f32);
        assert!(inside_slice(x, y), "spawn {x}, {y} is in the slice");
    }
    // TDM: team A on Market Square (north), team B round Church Square (south-west)
    for (team, north) in [(Team::A, true), (Team::B, false)] {
        let pool: Vec<_> = m.level.spawns.iter().filter(|s| s.team == Some(team)).collect();
        assert!(pool.len() >= 6, "{team:?}: {} spawns", pool.len());
        for s in pool {
            let y = -s.pos.z;
            assert!(if north { y > 170. } else { y < -60. }, "{team:?} spawns by its square ({y})");
        }
    }
    assert!(m.level.spawns_for(None).count() >= 16, "free-for-all draws from all");
}

#[test]
fn the_bounds_wall_closes_the_slice_up_to_the_ceiling() {
    let m = town();
    let ceil = num(&layout()["ceiling"]);
    // from Town Hall Square, flying out of the slice in every direction stops at the slice's edge
    let start = at(35.0, 42.0, ground(35.0, 42.0) + 2.0);
    for k in 0..24 {
        let a = k as f32 * std::f32::consts::TAU / 24.0;
        for z in [2.0, 20.0, ceil - 2.0] {
            let from = Vec3::new(start.x, z, start.z);
            let to = from + Vec3::new(a.cos(), 0.0, -a.sin()) * 900.0;
            let t = m.level.world.trace_box(from, to, HALF);
            assert!(t.hit(), "nothing stops a flight toward {a} at {z} m");
            let (x, y) = (t.end.x, -t.end.z);
            assert!(inside_slice(x, y) || inside_slice(x - a.cos(), y - a.sin()), "stopped at {x}, {y}, outside");
        }
    }
    // the ceiling: nothing goes above it
    let t = m.level.world.trace_box(start, start + Vec3::Y * 200.0, HALF);
    assert!(t.hit() && t.end.y <= ceil + 0.01, "the ceiling holds ({})", t.end.y);
}

#[test]
fn nobody_crosses_the_river_and_the_quay_steps_climb_out() {
    let m = town();
    let water_z = num(&layout()["water_z"]);
    let bank: Vec<(f32, f32)> =
        layout()["north_bank"].as_array().unwrap().iter().map(|p| (num(&p[0]), num(&p[1]))).collect();
    let bank_y = |x: f32| {
        let i = bank.windows(2).position(|w| w[0].0 <= x && x <= w[1].0).unwrap();
        let (a, b) = (bank[i], bank[i + 1]);
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
    };
    // a player in the water by the quay (feet on the river floor) is stopped mid-river by the bounds wall, and so
    // is a jetpack hop from there
    for x in [-200.0f32, -120.0, 40.0, 80.0] {
        let y = bank_y(x) - 3.0;
        let floor = surface_below(&m.level, at(x, y, water_z + 2.0));
        assert!(floor < water_z, "the river floor at x {x} is under the water ({floor})");
        for dz in [HALF.y + 0.1, 6.0] {
            let f = Vec3::new(at(x, y, 0.0).x, floor + dz, at(x, y, 0.0).z);
            let t = m.level.world.trace_box(f, f + Vec3::new(0.0, 0.0, 120.0), HALF);
            assert!(t.hit(), "nothing stops a wade south at x {x}");
            let y_end = -t.end.z;
            assert!(inside_slice(x, y_end), "the wade at x {x} stops in the slice (y {y_end})");
            assert!(y - y_end < 40.0, "the wade at x {x} stops mid-river ({} m out)", y - y_end);
        }
    }
    // the steps: from the river floor beside the wall, walking up the steps reaches the quay
    for lad in layout()["ladders"].as_array().unwrap() {
        let (x, y) = (num(&lad["x"]), num(&lad["y"]));
        let (ux, uy) = (num(&lad["dir"][0]), num(&lad["dir"][1]));
        let top = num(&lad["top_z"]);
        assert!(lad["steps"].as_u64().unwrap() >= 10, "{x}: a full flight");
        // start in the water at the foot of the flight (0.6 m out from the wall, before the first step)
        let (ox, oy) = (uy, -ux);
        let fx = x - ux * 2.6 + ox * 0.6;
        let fy = y - uy * 2.6 + oy * 0.6;
        let feet = surface_below(&m.level, at(fx, fy, top + 3.0));
        let from = Vec3::new(at(fx, fy, 0.0).x, feet, at(fx, fy, 0.0).z);
        let yaw = uy.atan2(ux) - std::f32::consts::FRAC_PI_2;
        // up the flight along the wall until level with the quay, then inland onto it
        let mut up = from;
        for _ in 0..40 {
            if up.y > top - 0.35 {
                break;
            }
            up = walk(&m.level, up, yaw, 0.1);
        }
        let end = walk(&m.level, up, yaw + std::f32::consts::FRAC_PI_2, 1.5);
        assert!(end.y > top - 0.15, "the steps at x {x} lead onto the quay (feet {} for the quay at {top})", end.y);
    }
}

#[test]
fn shut_houses_are_closed_and_the_open_shops_are_rooms() {
    let m = town();
    // every shut house inside the slice: its middle is closed to players (a sample point inside its footprint)
    let (mut shut, mut houses) = (0, 0);
    for h in layout()["houses"].as_array().unwrap() {
        if h["shop"].as_bool().unwrap() {
            continue;
        }
        let (x, y) = (num(&h["inside"][0]), num(&h["inside"][1]));
        if !inside_slice(x, y) {
            continue;
        }
        houses += 1;
        let base = num(&h["base"]);
        let c = at(x, y, base + HALF.y + 0.2);
        if !m.level.world.box_free(c, HALF) {
            shut += 1;
        }
    }
    assert!(houses > 200 && shut == houses, "{shut} of {houses} shut houses are closed");
    for s in layout()["shops"].as_array().unwrap() {
        let room: Vec<(f32, f32)> = s["room"].as_array().unwrap().iter().map(|p| (num(&p[0]), num(&p[1]))).collect();
        let cx = room.iter().map(|p| p.0).sum::<f32>() / 4.0;
        let cy = room.iter().map(|p| p.1).sum::<f32>() / 4.0;
        // between the front and the counter: half way across, a metre in
        let fx = (room[0].0 + room[1].0) / 2.0 * 0.75 + cx * 0.25;
        let fy = (room[0].1 + room[1].1) / 2.0 * 0.75 + cy * 0.25;
        let base = num(&s["base"]);
        let c = at(fx, fy, base + HALF.y + 0.15);
        assert!(m.level.world.box_free(c, HALF), "shop {} has room inside at {fx}, {fy}", s["id"]);
        let up = m.level.world.trace_box(c, c + Vec3::Y * 10.0, HALF);
        assert!(up.hit() && up.end.y < base + 3.4, "shop {} has a ceiling", s["id"]);
    }
}

#[test]
fn the_border_bridge_leads_only_to_the_border_post() {
    let m = town();
    let b = &layout()["bridge"];
    let (nx, ny) = (num(&b["north"][0]), num(&b["north"][1]));
    let (ux, uy) = (num(&b["u"][0]), num(&b["u"][1]));
    let (ex, ey) = (num(&b["e"][0]), num(&b["e"][1]));
    let len = num(&b["length"]);
    let p = |s: f32, e: f32| (nx + ux * s + ex * e, ny + uy * s + ey * e);
    // walk the east footway from the north end to the south end
    let (x0, y0) = p(-3.0, 7.0);
    let feet = surface_below(&m.level, at(x0, y0, 30.0));
    let from = Vec3::new(at(x0, y0, 0.0).x, feet, at(x0, y0, 0.0).z);
    let yaw = uy.atan2(ux) - std::f32::consts::FRAC_PI_2;
    let end = walk(&m.level, from, yaw, 16.0);
    let (x1, y1) = (end.x, -end.z);
    let s_end = (x1 - nx) * ux + (y1 - ny) * uy;
    assert!(s_end > len - 2.0, "the deck walk reaches the French end ({s_end} of {len} m)");
    // the deck stands about 5 m over the water and nothing below it is reachable from it (the girders and clips)
    let (mx, my) = p(len / 2.0, 0.0);
    let deck = surface_below(&m.level, at(mx, my, 30.0));
    assert!(deck - num(&layout()["water_z"]) > 4.0, "the deck is {deck}");
    // the Border Post pocket on the French bank is in the slice, with the extract by it
    let bp = &layout()["border_post"];
    assert!(inside_slice(num(&bp[0]), num(&bp[1])));
    let ex_ = &m.placements.extracts[0];
    assert!(inside_slice(ex_.position[0] as f32, ex_.position[1] as f32));
}

/// `build_mode_check wervik_town` reads the staged map and reports it valid.
#[test]
fn build_mode_inspects_the_town() {
    let report = crate::build_mode::inspect_map(&assets(), TOWN.id).expect("build_mode_check wervik_town");
    assert!(report.valid);
    assert_eq!(report.instances, town().placements.instances.len());
    assert_eq!(report.spawns, town().placements.spawns.len());
    assert!(report.warnings.iter().all(|w| w.code != "no_spawns"), "{:?}", report.warnings);
}

/// The church frame from the layout report: a church-frame point (x along the axis, y to the north side) in plan.
fn church_pt(x: f32, y: f32) -> (f32, f32) {
    let c = &layout()["landmarks"]["church"]["frame"];
    let (ox, oy) = (num(&c["origin"][0]), num(&c["origin"][1]));
    let (ux, uy) = (num(&c["u"][0]), num(&c["u"][1]));
    (ox + ux * x - uy * y, oy + uy * x + ux * y)
}

#[test]
fn the_church_is_walk_in_from_the_west_portal_to_the_nave() {
    let m = town();
    let church = &layout()["landmarks"]["church"];
    let base = num(&church["frame"]["base"]);
    let tw = num(&church["tower_half"]);
    // outside the west portal, through the tower's ground floor (round the stair's core, under the flights on its
    // north side) and the arch into the nave
    let (x, y) = church_pt(-tw - 2.5, 0.0);
    let mut end = Vec3::new(at(x, y, 0.0).x, ground(x, y), at(x, y, 0.0).z);
    let lane = (num(&church["core_half"]) + num(&church["stair"]["inner"])) / 2.0;
    for (lx, ly) in [(-lane, 0.0), (-lane, lane), (lane, lane), (lane, 0.0), (tw + 6.0, 0.0)] {
        let (tx, ty) = church_pt(lx, ly);
        let target = at(tx, ty, 0.0);
        for _ in 0..40 {
            let d = Vec3::new(target.x - end.x, 0.0, target.z - end.z);
            if d.length() < 0.3 {
                break;
            }
            end = walk(&m.level, end, (-d.z).atan2(d.x) - std::f32::consts::FRAC_PI_2, 0.1);
        }
    }
    let c = &church["frame"];
    let (ox, oy, ux, uy) = (num(&c["origin"][0]), num(&c["origin"][1]), num(&c["u"][0]), num(&c["u"][1]));
    let along = (end.x - ox) * ux + (-end.z - oy) * uy;
    assert!(along > tw + 4.0, "the walk reaches the nave ({along} m along the axis)");
    assert!((end.y - base).abs() < 0.3, "on the church floor ({} for {base})", end.y);
}

#[test]
fn the_belfry_is_reached_by_the_one_stair_and_nothing_is_above_it() {
    let m = town();
    let church = &layout()["landmarks"]["church"];
    let base = num(&church["frame"]["base"]);
    let floor = num(&church["belfry_floor"]);
    let ceiling = num(&church["belfry_ceiling"]);
    assert!((floor - base - 30.0).abs() < 0.01, "the belfry at about 30 m");
    // climb: from the ground-floor landing, steering up each flight to the next landing's middle, turning there
    let stair = &church["stair"];
    let (sx, sy) = (num(&stair["start"][0]), num(&stair["start"][1]));
    let lane = (num(&church["core_half"]) + num(&stair["inner"])) / 2.0;
    let mut pos = Vec3::new(at(sx, sy, 0.0).x, base, at(sx, sy, 0.0).z);
    for f in stair["flights"].as_array().unwrap() {
        let (dx, dy) = (num(&f["dir"][0]), num(&f["dir"][1]));
        // the landing this flight leads to: the corner ahead, on the flight's lane
        let lx = if dx != 0.0 { dx * lane } else { dy * lane };
        let ly = if dy != 0.0 { dy * lane } else { -dx * lane };
        let (tx, ty) = church_pt(lx, ly);
        let target = at(tx, ty, 0.0);
        for _ in 0..40 {
            let d = Vec3::new(target.x - pos.x, 0.0, target.z - pos.z);
            if d.length() < 0.3 {
                break;
            }
            let yaw = (-d.z).atan2(d.x) - std::f32::consts::FRAC_PI_2;
            pos = walk(&m.level, pos, yaw, 0.1);
        }
        assert!(pos.y > num(&f["top"]) + base - 0.4, "flight up to {} reached ({})", num(&f["top"]), pos.y - base);
    }
    assert!((pos.y - floor).abs() < 0.2, "the stair ends on the belfry floor ({} for {floor})", pos.y);
    // the belfry's ceiling closes it; nothing above the belfry is walkable
    let c = pos + Vec3::Y * HALF.y;
    let up = m.level.world.trace_box(c, c + Vec3::Y * 30.0, HALF);
    assert!(up.hit() && up.end.y + HALF.y <= ceiling + 0.05, "the belfry ceiling ({})", up.end.y + HALF.y);
    let (tx, ty) = church_pt(0.0, 0.0);
    let top = m.level.world.trace_box(at(tx, ty, base + 120.0), at(tx, ty, base + 31.0), Vec3::ZERO);
    assert!(top.hit() && !top.walkable, "the spire and the tower top are not walkable");
    // the firing slots: a bullet from the belfry gets out through each of the eight; a player does not
    let tw = num(&church["tower_half"]);
    let mut slots = 0;
    for (nx, ny) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        for off in [-2.4f32, 2.4] {
            let (px, py) = (nx * (tw - 2.0) + ny.abs() * off, ny * (tw - 2.0) + nx.abs() * off);
            let (ix, iy) = church_pt(px, py);
            let (ex, ey) = church_pt(px + nx * 40.0, py + ny * 40.0);
            let eye = at(ix, iy, floor + 1.75);
            let dir = (at(ex, ey, floor + 1.75) - eye).normalize();
            if m.level.world.line_of_sight(eye, eye + dir * 4.0) {
                slots += 1;
                let t = m.level.world.trace_box(eye, eye + dir * 4.0, HALF * 0.9);
                assert!(t.hit(), "a player squeezes out of the belfry through a slot");
            }
        }
    }
    assert_eq!(slots, 8, "two firing slots per side");
}
