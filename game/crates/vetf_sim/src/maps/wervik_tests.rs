use super::*;
use crate::build_mode::collision::design_to_bevy;
use crate::maps::test_util::{HALF, assert_spawns_grounded, assert_walks_away, surface_below};
use crate::movement::MoveState;
use crate::movement::collision::SKIN;
use std::sync::OnceLock;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// Loaded once for the whole file (a few thousand volumes).
fn map() -> &'static CorePreview {
    static MAP: OnceLock<CorePreview> = OnceLock::new();
    MAP.get_or_init(|| load(&assets()).expect("WERVIK (TEST) loads"))
}

/// The deployed layout report (bounds, houses, open shops).
fn layout() -> &'static serde_json::Value {
    static LAYOUT: OnceLock<serde_json::Value> = OnceLock::new();
    LAYOUT.get_or_init(|| serde_json::from_slice(&fs::read(folder(&assets()).join("layout.json")).unwrap()).unwrap())
}

fn num(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap()
}

fn rect(v: &serde_json::Value) -> [f64; 4] {
    std::array::from_fn(|k| num(&v[k]))
}

/// A design-frame point (x, y, z) in Bevy coordinates.
fn at(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::from_array(design_to_bevy([x, y, z], map().origin).map(|v| v as f32))
}

/// The design (x, y) of a Bevy point.
fn plan(p: Vec3) -> (f64, f64) {
    (p.x as f64 + map().origin[0], -p.z as f64 + map().origin[1])
}

#[test]
fn the_map_loads_its_kit_scenes_collision_and_props() {
    let m = map();
    assert_eq!(m.level.name, MAP_ID);
    assert!(is_wervik(" WERVIK_TEST ") && is_wervik("Wervik") && !is_wervik("showhome") && !is_wervik("wervik2"));
    assert_eq!(m.kit_scenes, vec!["maps/wervik/houses.glb".to_string(), "maps/wervik/ground.glb".to_string()]);
    assert!(m.kit_scenes.iter().all(|s| assets().join(s).is_file()));
    assert!(m.volumes.len() > 3000, "{} volumes", m.volumes.len());
    assert!(m.placements.instances.len() >= 40, "cars, bins, junk, barricades and the shops' furniture");
    for id in ["suv_car_red", "wheelie_bin", "bin_bag_heap", "concrete_barrier", "shop_counter", "shop_shelf"] {
        assert!(m.placements.instances.iter().any(|r| r.prop_id == id), "{id} is placed");
    }
    // the props have their catalog collision in the world
    assert!(m.volumes.iter().any(|v| v.extras.get("instance_id").is_some_and(|i| i.as_str().unwrap().contains("suv"))));
    assert!(m.level.world.indexed(), "the broad phase is built");
    assert_eq!(m.level.kill_y, manifest(&assets()).unwrap().kill_z);
    let thumb = manifest(&assets()).unwrap().thumbnail.unwrap();
    assert!(folder(&assets()).join(thumb).is_file());
}

#[test]
fn spawns_are_inside_the_bounds_on_the_ground_and_clear_of_collision() {
    let m = map();
    let markers = m.placements.spawns.len();
    assert!((10..=16).contains(&markers), "{markers} spawn markers");
    assert_eq!(m.level.spawns.len(), markers, "every authored spawn is accepted");
    assert_spawns_grounded(&m.level);
    let [x0, y0, x1, y1] = m.play_bounds_design;
    for s in &m.level.spawns {
        let (x, y) = plan(s.pos);
        assert!(x > x0 + 0.5 && x < x1 - 0.5 && y > y0 + 0.5 && y < y1 - 0.5, "spawn {x}, {y} is in the bounds");
        let c = s.pos + Vec3::Y * (HALF.y + SKIN * 2.);
        assert!(!m.level.world.trace_solid(c, c, HALF).start_solid, "spawn {x}, {y} is clear");
    }
    for (team, west) in [(Team::A, true), (Team::B, false)] {
        let pool: Vec<_> = m.level.spawns.iter().filter(|s| s.team == Some(team)).collect();
        assert!(pool.len() >= 5, "{team:?}: {} spawns for 5 v 5", pool.len());
        for s in pool {
            let (x, _) = plan(s.pos);
            assert!(if west { x < 20. } else { x > 90. }, "{team:?} spawns at its own end ({x})");
        }
    }
    // free-for-all draws from every spawn: 8-10 players fit
    assert!(m.level.spawns_for(None).count() >= 10);
    // and nobody spawns stuck: a second's walk toward the other end goes somewhere
    for s in m.level.spawns.iter().take(3) {
        let data = crate::GameData::embedded();
        assert_walks_away(&m.level, MoveState::spawn(s.pos, data.movement.jetpack.fuel_s), s.yaw);
    }
}

#[test]
fn the_facades_have_brick_collision_that_stops_players_and_bullets() {
    let m = map();
    let brick = m.volumes.iter().filter(|v| v.phys == "brick").count();
    assert!(brick > 800, "{brick} brick volumes");
    assert!(m.volumes.iter().any(|v| v.phys == "glass") && m.volumes.iter().any(|v| v.phys == "wood_thin"));
    let street = &layout()["main_street"];
    let (yn, ys) = (num(&street["north_facades"]), num(&street["south_facades"]));
    let mut hits = 0;
    for x in (14..78).step_by(4).map(f64::from) {
        // a bullet fired at the north row from the pavement hits its facade (brick, a window or a door)
        let from = at(x, yn - 1.5, 1.6);
        let dir = (at(x, yn + 5., 1.6) - from).normalize();
        if let Some((distance, _)) = m.level.world.raycast(from, dir, 6.) {
            let (_, y) = plan(from + dir * distance);
            assert!((y - yn).abs() < 0.45, "x {x}: the facade is at {yn}, the bullet stopped at {y}");
            hits += 1;
        }
    }
    assert!(hits >= 13, "{hits} of 16 shots hit the north row");
    // a player walking at any shut house on the main street stops at its brick face
    let mut walked = 0;
    for h in layout()["houses"].as_array().unwrap() {
        if h["kind"] != "street" || h["shop"].as_bool().unwrap() {
            continue;
        }
        let [x0, _, x1, _] = rect(&h["footprint"]);
        let x = (x0 + x1) / 2.;
        let (y0, y1, face) = if num(&h["yaw"]) == 0. { (yn - 1., yn + 4., yn) } else { (ys + 1., ys - 4., ys) };
        let lift = Vec3::Y * (HALF.y + 0.36);
        let t = m.level.world.trace_box(at(x, y0, 0.) + lift, at(x, y1, 0.) + lift, HALF);
        assert!(t.hit() && !t.start_solid, "house {}: no wall at {face}", h["tag"]);
        let (_, y) = plan(t.end);
        assert!((y - face).abs() < 0.32 + 0.3, "house {}: stopped at {y}, its facade is at {face}", h["tag"]);
        walked += 1;
    }
    assert!(walked >= 25, "{walked} street houses");
}

#[test]
fn the_kerbs_step_down_to_the_road_and_the_map_has_bounds_and_a_ceiling() {
    let m = map();
    let road = rect(&layout()["main_street"]["road"]);
    let ym = (road[1] + road[3]) / 2.;
    let pave = num(&layout()["main_street"]["north_facades"]) - 1.;
    for x in [20., 60., 100.] {
        assert!((surface_below(&m.level, at(x, ym, 2.)) - -0.12).abs() < 0.02, "the road at x {x}");
        assert!(surface_below(&m.level, at(x, pave, 2.)).abs() < 0.02, "the pavement at x {x}");
    }
    let [x0, y0, x1, y1] = m.play_bounds_design;
    let ceiling = manifest(&assets()).unwrap().ceiling_m;
    let (cx, cy) = (60., ym);
    // out of each side, at street level and high up on a jetpack
    for z in [1.0, 12.0] {
        for (tx, ty) in [(x0 - 5., cy), (x1 + 5., cy), (100., y1 + 5.), (cx, y0 - 5.)] {
            let start = if ty > y1 {
                at(100., y1 - 3., z)
            } else if ty < y0 {
                at(cx, y0 + 3., z)
            } else {
                at(cx, cy, z)
            };
            let t = m.level.world.trace_box(start, at(tx, ty, z), HALF);
            assert!(t.hit(), "nothing stops a player going to {tx}, {ty} at {z} m");
            let (x, y) = plan(t.end);
            assert!(x > x0 - 0.5 && x < x1 + 0.5 && y > y0 - 0.5 && y < y1 + 0.5, "left the map at {x}, {y}");
        }
    }
    let up = m.level.world.trace_box(at(100., 60., 3.), at(100., 60., ceiling + 10.), HALF);
    assert!(up.hit() && plan(up.end).0 > 0. && up.end.y < ceiling as f32 + 0.1, "the ceiling holds: {:?}", up.end);
}

#[test]
fn two_shops_are_open_and_every_other_house_is_shut() {
    let m = map();
    let shops = layout()["shops"].as_array().unwrap();
    assert!((1..=2).contains(&shops.len()));
    for shop in shops {
        let tag = shop["tag"].as_str().unwrap();
        let paths = shop["paths"].as_array().unwrap();
        assert!(paths.len() >= 2, "{tag}: two ways in");
        for p in paths {
            let (a, b) = (&p[0], &p[1]);
            let (ax, ay, bx, by) = (num(&a[0]), num(&a[1]), num(&b[0]), num(&b[1]));
            let lift = Vec3::Y * (HALF.y + 0.36);
            let t = m.level.world.trace_box(at(ax, ay, 0.) + lift, at(bx, by, 0.) + lift, HALF);
            assert!(!t.hit(), "{tag}: the way in from {ax}, {ay} to {bx}, {by} is blocked at {:?}", plan(t.end));
            assert!(surface_below(&m.level, at(bx, by, 1.)).abs() < 0.05, "{tag}: a floor inside");
        }
        // the room has a ceiling at the ground floor's height (no jetpacking into the empty storeys above)
        let (bx, by) = (num(&paths[0][1][0]), num(&paths[0][1][1]));
        let up = m.level.world.trace_box(at(bx, by, 0.5), at(bx, by, 10.), HALF);
        assert!(up.hit() && up.end.y < 3.4, "{tag}: the ceiling is at {}", up.end.y);
        // catalog furniture stands in it
        // x0, y0, z0, x1, y1, z1
        let inside: [f64; 6] = std::array::from_fn(|k| num(&shop["interior"][k]));
        let furniture = m
            .placements
            .instances
            .iter()
            .filter(|r| {
                let [x, y, _] = r.position;
                x > inside[0] && x < inside[3] && y > inside[1] && y < inside[4]
            })
            .map(|r| r.prop_id.as_str())
            .collect::<Vec<_>>();
        assert!(furniture.contains(&"shop_counter") && furniture.contains(&"shop_shelf"), "{tag}: {furniture:?}");
    }
    let houses = layout()["houses"].as_array().unwrap();
    assert_eq!(houses.iter().filter(|h| h["shop"].as_bool().unwrap()).count(), shops.len());
    let mut shut = 0;
    for h in houses.iter().filter(|h| !h["shop"].as_bool().unwrap()) {
        let [x0, y0, x1, y1] = rect(&h["footprint"]);
        let c = at((x0 + x1) / 2., (y0 + y1) / 2., 0.) + Vec3::Y * (HALF.y + 0.1);
        assert!(!m.level.world.box_free(c, HALF), "house {} is shut", h["tag"]);
        shut += 1;
    }
    assert!(shut > 80);
}

/// The build-mode tools take the map as staged. `build_mode_check wervik` (inspect_map) reads its placements.json and
/// reports it valid without writing anything; F8's document round-trips through the RON the editor saves, and the
/// map rebuilds from it unchanged.
#[test]
fn build_mode_inspects_the_staged_map_and_round_trips_its_document() {
    let root = assets();
    let source = folder(&root).join("placements.json");
    let before = fs::read(&source).unwrap();
    let report = crate::build_mode::inspect_map(&root, MAP_ID).expect("build_mode_check wervik");
    assert!(report.valid);
    let m = map();
    assert_eq!(report.instances, m.placements.instances.len());
    assert_eq!(report.spawns, m.placements.spawns.len());
    assert_eq!(report.player_clips, m.placements.player_clips.len());
    let fixed = CollisionDocument::load(&folder(&root).join("collision.json")).unwrap().volumes.len();
    assert_eq!(report.fixed_collision_volumes, fixed);
    assert!(report.prop_collision_volumes > 0);
    assert!(report.warnings.iter().all(|w| w.code != "no_spawns"), "{:?}", report.warnings);
    assert_eq!(fs::read(&source).unwrap(), before, "inspection is read-only");
    assert_eq!(Placements::load(&source).unwrap(), m.placements, "JSON placements load as the map plays them");
    // F8: the editor starts from the loaded placements and saves them as RON; the map reloads from that document.
    let doc = Placements::from_ron(&m.placements.to_ron().unwrap()).unwrap();
    assert_eq!(doc, m.placements);
    let reloaded = load_with_placements(&root, Some(&doc)).unwrap();
    assert_eq!(reloaded.volumes.len(), m.volumes.len());
    assert_eq!(reloaded.level.spawns.len(), m.level.spawns.len());
    assert_eq!(reloaded.placements_source, editor_path(&root));
}
