use super::super::test_util::{HALF, assert_spawns_grounded, surface_below};
use super::*;
use crate::movement::collision::CollisionWorld;

fn level() -> Level {
    fjord_range()
}

/// The ground height under a design point, dropped from `z` (a ray, so thin rails do not count when missed).
fn ground_at(l: &Level, x: f32, y: f32, z: f32) -> f32 {
    surface_below(l, design(x, y, z))
}

/// A standing player fits at the design point (feet on the surface below it) and that surface is walkable.
fn stands_at(world: &CollisionWorld, x: f32, y: f32, z: f32) -> Result<f32, String> {
    let from = design(x, y, z + 1.0);
    let t = world.trace_box(from + Vec3::Y * HALF.y, from + Vec3::Y * HALF.y - Vec3::Y * 3.0, HALF);
    if t.start_solid {
        return Err(format!("({x}, {y}, {z}): starts inside something"));
    }
    if !t.hit() || !t.walkable {
        return Err(format!("({x}, {y}, {z}): no walkable ground below ({t:?})"));
    }
    Ok(t.end.y - HALF.y)
}

#[test]
fn spawns_stand_in_the_ready_room_facing_downrange() {
    let l = level();
    assert_eq!(l.name, MAP_ID);
    assert_eq!(l.spawns.len(), 10);
    assert_spawns_grounded(&l);
    for s in &l.spawns {
        assert!(s.team.is_none() && s.yaw.abs() < 1e-6, "{s:?}");
        // inside the Ready Room
        assert!((-18.0..18.0).contains(&s.pos.x) && (10.0..40.0).contains(&s.pos.z), "{s:?}");
    }
}

#[test]
fn field_runs_into_the_tunnel_to_its_backstop() {
    let l = level();
    let eye = Vec3::new(0.0, 1.6, 0.0);
    // Straight down the middle: the first thing hit is the tunnel's end wall at 512 m.
    let (d, n) = l.world.raycast(eye, Vec3::NEG_Z, 700.0).expect("tunnel backstop");
    assert!((511.5..=512.5).contains(&d), "{d}");
    assert_eq!(n, Vec3::Z);
    // The tunnel is 8 m high and 18 m wide: its roof and walls are there.
    assert!(l.world.raycast(Vec3::new(0.0, 1.6, -400.0), Vec3::Y, 20.0).is_some_and(|(d, _)| (6.0..6.6).contains(&d)));
    assert!(l.world.raycast(Vec3::new(0.0, 1.6, -400.0), Vec3::X, 20.0).is_some_and(|(d, _)| (8.8..9.1).contains(&d)));
    // Outside the portal the cliff stops a shot at 308 m.
    let (d, _) = l.world.raycast(Vec3::new(14.0, 1.6 + BERM_HEIGHT, 0.0), Vec3::NEG_Z, 700.0).expect("cliff");
    assert!((304.9..=308.5).contains(&d), "{d}");
    // The berms keep stray shots in.
    assert!(!l.world.line_of_sight(Vec3::new(0.0, 1.6, -50.0), Vec3::new(-40.0, 1.6, -50.0)));
    assert!(!l.world.line_of_sight(Vec3::new(0.0, 1.6, -50.0), Vec3::new(40.0, 1.6, -50.0)));
}

#[test]
fn every_target_is_seen_from_the_bays_and_the_nest() {
    let l = level();
    let targets = fjord_targets();
    assert_eq!(targets.len(), LONG_TARGETS.len() + BAY_COUNT);
    // The tunnel lines are at 400 and 500 m and inside the tunnel.
    for d in TUNNEL_LINES {
        let line: Vec<_> = targets.iter().filter(|t| (t.pos.z + d).abs() < 0.01).collect();
        assert!(line.len() >= 3, "{d} m line");
        assert!(line.iter().all(|t| t.pos.x.abs() < TUNNEL.2 - 1.0), "{d} m targets inside the tunnel");
    }
    for t in &targets {
        let aim = t.pos + Vec3::Y * 1.0;
        // From just behind the bench of the nearest bay ...
        let from = Vec3::new(t.pos.x.clamp(-12.0, 12.0), 1.6, -0.5);
        assert!(l.world.line_of_sight(from, aim), "bay -> {t:?}");
    }
    // ... and the tunnel targets from every bay and every nest spot.
    for t in targets.iter().filter(|t| t.pos.z < -350.0) {
        let aim = t.pos + Vec3::Y * 1.2;
        for i in 0..BAY_COUNT {
            assert!(l.world.line_of_sight(Vec3::new(bay_centre(i), 1.6, -0.5), aim), "bay {i} -> {t:?}");
        }
        for (x, y) in NEST_SPOTS {
            assert!(l.world.line_of_sight(design(x, y, NEST_FLOOR + 1.6), aim), "nest ({x}, {y}) -> {t:?}");
        }
    }
}

#[test]
fn the_nest_is_on_the_roof_and_the_ramp_reaches_it() {
    let l = level();
    for (x, y) in NEST_SPOTS {
        let z = stands_at(&l.world, x, y, NEST_FLOOR).unwrap();
        assert!((z - NEST_FLOOR).abs() < 0.05, "nest spot ({x}, {y}) at {z}");
    }
    // Half way up the ramp, and its top meets the roof.
    let mid = ground_at(&l, -16.6, -5.15, 8.0);
    assert!((mid - NEST_FLOOR / 2.0).abs() < 0.1, "ramp midway {mid}");
    // Walking up the ramp from the deck floor reaches the roof.
    let end = super::super::test_util::walk(&l, design(-16.6, -9.0, 0.5), design_yaw(90.0), 4.0);
    assert!(end.y > NEST_FLOOR - 0.05, "{end}");
}

#[test]
fn the_hub_doors_connect() {
    let l = level();
    let y = HALF.y + 0.02;
    for (from, to) in [
        // Ready Room -> deck (north door), -> west hall -> side corridor, -> east hall -> outside.
        (design(0.0, -14.0, y), design(0.0, -6.0, y)),
        (design(-15.0, -17.5, y), design(-30.0, -16.0, y)),
        (design(15.0, -17.5, y), design(36.0, -17.5, y)),
        // Corridor -> each side room.
        (design(-67.0, -15.5, y), design(-67.0, -10.0, y)),
        (design(-55.0, -15.5, y), design(-55.0, -10.0, y)),
        (design(-43.0, -15.5, y), design(-43.0, -10.0, y)),
        (design(-31.0, -15.5, y), design(-31.0, -10.0, y)),
        // Corridor -> grenade path -> the yard's throw deck.
        (design(-34.0, -16.0, y), design(-34.0, -21.0, y)),
        // Deck east door -> the bridge.
        (design(28.5, -8.0, y), design(32.0, -8.0, y)),
    ] {
        let t = l.world.trace_box(from, to, HALF);
        assert!(!t.hit() && !t.start_solid, "{from} -> {to}: {t:?}");
    }
    // ... and a wall where there is none: the Ready Room's south wall, between two side rooms.
    assert!(l.world.trace_box(design(0.0, -38.0, y), design(0.0, -45.0, y), HALF).hit());
    assert!(l.world.trace_box(design(-62.0, 0.0, y), design(-58.0, 0.0, y), HALF).hit());
}

#[test]
fn heights_of_the_stand_the_yard_and_the_course() {
    let l = level();
    let at = |x: f32, y: f32| ground_at(&l, x, y, 12.0);
    assert!((ground_at(&l, 53.0, -6.0, 4.0) - ARENA_STAND_Z).abs() < 0.01, "arena stand (under its roof)");
    assert!((at(37.0, -8.0) - ARENA_STAND_Z / 2.0).abs() < 0.05, "bridge ramp midway");
    assert!((at(-32.0, -26.0) - BALCONY_Z).abs() < 0.01, "balcony");
    assert!((at(-29.0, -36.0) - (THROW_DECK_H + BALCONY_Z) / 2.0).abs() < 0.05, "balcony ramp midway");
    assert!((at(-32.0, -54.0) - THROW_DECK_H).abs() < 0.01, "throw deck");
    assert!((at(92.0, -13.0) - 1.0).abs() < 0.01, "course ramp halfway");
    assert!((at(92.0, -9.0) - 2.0).abs() < 0.01, "platform");
    assert!((at(125.0, 16.0) - 5.0).abs() < 0.01, "jet wall");
    assert!((at(141.0, 16.0) - 6.0).abs() < 0.01, "tower");
    assert!((at(0.0, -5.0) - NEST_FLOOR).abs() < 0.01, "deck roof");
    // The water inlet: 3 m deep, with steps out.
    let pit = surface_below(&l, design(133.0, 16.0, -1.5));
    assert!((pit - INLET_FLOOR).abs() < 0.01, "inlet floor {pit}");
    let step = surface_below(&l, design(133.0, 9.0, 0.5));
    assert!((step - INLET_FLOOR / 2.0).abs() < 0.05, "inlet steps midway {step}");
    let out = super::super::test_util::walk(&l, design(133.0, 13.0, INLET_FLOOR), design_yaw(-90.0), 3.0);
    assert!(out.y > -0.05, "walks out of the inlet: {out}");
    let zl = l.ziplines[0];
    assert!(zl.a.y > zl.b.y && (zl.a - design(141.0, 11.5, 8.5)).length() < 1e-4);
}

#[test]
fn the_shore_and_the_cliffs_keep_players_in() {
    let l = level();
    let y = HALF.y + 0.02;
    // East into the fjord, west into the mountainside, north past the cliff beside the portal.
    for (from, to) in [
        (design(140.0, -60.0, y), design(170.0, -60.0, y)),
        (design(25.0, 250.0, y), design(40.0, 250.0, y)),
        (design(-80.0, 0.0, y), design(-95.0, 0.0, y)),
        (design(-24.0, 250.0, y), design(-30.0, 250.0, y)),
        (design(20.0, 306.0, y + FIELD_END_H), design(20.0, 312.0, y + FIELD_END_H)),
    ] {
        assert!(l.world.trace_box(from, to, HALF).hit(), "{from} -> {to}");
    }
    // Water takes bullets.
    let (d, _) = l.world.raycast(design(160.0, 0.0, 2.0), Vec3::NEG_Y, 5.0).expect("the water takes the shot");
    assert!((d - (2.0 - WATER_TOP)).abs() < 0.05, "{d}");
}

#[test]
fn slide_tunnel_needs_a_slide() {
    let l = level();
    let stand = l.world.trace_box(design(92.0, 13.0, 0.92), design(92.0, 6.0, 0.92), HALF);
    assert!(stand.hit() && !stand.start_solid);
    let slide = Vec3::new(0.32, 0.45, 0.32);
    let t = l.world.trace_box(design(92.0, 13.0, 0.47), design(92.0, 4.5, 0.47), slide);
    assert!(!t.hit() && !t.start_solid, "{t:?}");
}

#[test]
fn zipline_rides_end_clear() {
    use super::super::test_util::{assert_walks_away, ride_zipline};
    use crate::movement::MoveMode;
    let l = level();
    let (ticks, _) = ride_zipline(&l, design(141.0, 12.33, 6.0), MoveMode::Ground, design_yaw(-90.0), None, 7.0);
    let last = *ticks.last().unwrap();
    assert_eq!(last.mode, MoveMode::Ground, "{last:?}");
    assert_walks_away(&l, last, design_yaw(-90.0));
}

#[test]
fn stations_stand_on_walkable_ground() {
    let l = level();
    // The anchors the range modes' stations use (assets/maps/fjord_range/stations.ron): every stand, and the
    // grenade yard's dummies.
    let stations = super::stations::stations();
    assert!(stations.len() >= 14, "{}", stations.len());
    for s in &stations {
        let (x, y, z) = s.stand;
        let ground = stands_at(&l.world, x, y, z).unwrap_or_else(|e| panic!("{}: {e}", s.id));
        assert!((ground - z).abs() < 0.06, "{}: stand z {z}, ground {ground}", s.id);
        for &(dx, dy, dz) in s.dummies.iter().chain(&s.pads) {
            let g = stands_at(&l.world, dx, dy, dz).unwrap_or_else(|e| panic!("{} dummy / pad: {e}", s.id));
            assert!((g - dz).abs() < 0.06, "{} dummy / pad ({dx}, {dy}) at {g}", s.id);
        }
    }
    for (x, y, z) in ARENA_PADS {
        let g = stands_at(&l.world, x, y, z).unwrap_or_else(|e| panic!("arena pad: {e}"));
        assert!((g - z).abs() < 0.06, "pad ({x}, {y}) at {g}");
    }
    for (x, y, z) in THROW_SPOTS {
        let g = stands_at(&l.world, x, y, z).unwrap_or_else(|e| panic!("throw spot: {e}"));
        assert!((g - z).abs() < 0.06, "throw spot ({x}, {y}) at {g}");
    }
}

/// The art kit is deployed (not an LFS pointer), loads into the authored-map snapshot over this level, and is dressed
/// in the fjord's own materials, each with its physical id and its textures beside it; it stays a few hundred meshes.
#[test]
fn the_kit_is_deployed_and_dressed() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let p = preview(&root).expect("the fjord kit loads");
    assert_eq!(p.level.name, MAP_ID);
    assert_eq!(p.level.world.brushes.len(), fjord_range().world.brushes.len());
    assert!(p.placements.instances.is_empty() && p.volumes.is_empty());
    let bytes = std::fs::read(root.join(KIT_SCENES[0])).unwrap();
    let json = crate::build_mode::collision::glb_json(&bytes).expect("a GLB, not an LFS pointer");
    let mats = json["materials"].as_array().unwrap();
    assert!(mats.len() >= 15, "{} materials", mats.len());
    // (the art pass adds sandbag fabric, the pines' bark and needles, and the vents' steam)
    let ids = [
        "snow",
        "ice",
        "concrete",
        "gravel",
        "cladding",
        "metal_heavy",
        "plastic",
        "glass",
        "water",
        "fabric",
        "wood_thick",
        "foliage_thin",
    ];
    for m in mats {
        let name = m["name"].as_str().unwrap();
        assert!(name.starts_with("M_FJ_"), "{name}");
        let phys = m["extras"]["phys"].as_str().unwrap_or_default();
        assert!(ids.contains(&phys), "{name}: phys {phys:?}");
    }
    for im in json["images"].as_array().unwrap() {
        let uri = im["uri"].as_str().expect("images are external files");
        assert!(root.join("maps").join(MAP_ID).join(uri).is_file(), "{uri}");
    }
    let meshes = json["meshes"].as_array().unwrap().len();
    assert!((50..600).contains(&meshes), "{meshes} meshes");
}

/// The build mode's files (written by the export_brushes example) are this code's level, so `build_mode_check`
/// inspects the map as it plays: the same volumes, the same spawns; and the inspection passes.
#[test]
fn the_build_mode_files_match_the_level() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let dir = root.join("maps").join(MAP_ID);
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(dir.join(name)).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    let stale = "run: cargo run -p vetf_sim --example export_brushes -- fjord_range \
                 ../assets/maps/fjord_range/_work/brushes.json assets/maps/fjord_range";
    // (numbers within 1e-6: serde_json reads a float back to within an ulp or two)
    let doc = crate::build_mode::collision::CollisionDocument::load(&dir.join("collision.json")).unwrap();
    let want = collision_document();
    assert_eq!(doc.volumes.len(), want.volumes.len(), "{stale}");
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
    for (a, b) in doc.volumes.iter().zip(&want.volumes) {
        assert!(
            a.name == b.name && a.phys == b.phys && a.kind == b.kind && a.walkable == b.walkable,
            "{} / {}: {stale}",
            a.name,
            b.name
        );
        assert!(a.planes.iter().zip(&b.planes).all(|(p, q)| near(p, q)) && a.planes.len() == b.planes.len(), "{stale}");
        assert!(a.vertices.iter().zip(&b.vertices).all(|(p, q)| near(p, q)), "{}: {stale}", a.name);
        assert!(near(&a.aabb.min, &b.aabb.min) && near(&a.aabb.max, &b.aabb.max), "{}: {stale}", a.name);
    }
    let placements = crate::build_mode::Placements::load(&dir.join("placements.json")).unwrap();
    assert_eq!(placements.spawns, placements_document().spawns, "{stale}");
    assert_eq!(read("map_manifest.json"), manifest_json(), "{stale}");
    assert_eq!(doc.volumes.len(), fjord_range().world.brushes.len());
    let inspection = crate::build_mode::inspect_map(&root, MAP_ID).expect("build_mode_check passes");
    let json = serde_json::to_value(&inspection).unwrap();
    assert!(json.to_string().contains(MAP_ID), "{json}");
}

/// Every kit prop has its box in the level (the art builds its piece there): a tagged one matches a brush the level
/// already has, a new one brings its brush; none starts inside a spawn's standing space.
#[test]
fn every_kit_prop_has_its_collision() {
    let l = level();
    let design_box =
        |b: &crate::movement::collision::Brush| ([b.min.x, -b.max.z, b.min.y], [b.max.x, -b.min.z, b.max.y]);
    let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(p, q)| (p - q).abs() < 0.01);
    for p in props::kit_props() {
        let found = l.world.brushes.iter().any(|b| {
            let (mn, mx) = design_box(b);
            near(mn, p.min) && near(mx, p.max)
        });
        assert!(found, "{} at {:?}..{:?} has no brush", p.kind, p.min, p.max);
    }
    assert_spawns_grounded(&l);
}

#[test]
fn brush_budget() {
    let n = level().world.brushes.len();
    assert!(n > 200 && n < 2000, "{n} brushes");
}
