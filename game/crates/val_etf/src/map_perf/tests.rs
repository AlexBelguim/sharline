//! The performance profile's data, and the two Showhome v3 entries side by side (DESIGN_DELTAS 84).

use super::*;
use crate::app_tests::{free_port, headless, run, state};
use crate::config::Cli;
use crate::settings::{LightingStyle, Settings, TextureStyle};
use bevy::ecs::system::RunSystemOnce;
use vetf_sim::maps::showhome_v3::{MAP_ID, OPTIMIZED_MAP_ID};

/// The deployed `map_perf.ron` parses and matches the built-in copy; the optimized core merges, and Showhome v3 itself
/// and every unlisted map are drawn as before with only the settled scans (DESIGN_DELTAS 95: on everywhere).
/// Landfall Valley and Old Haven merge too (DESIGN_DELTAS 99: switched on; `enabled: false` puts one back).
#[test]
fn the_profile_parses_and_only_the_optimized_core_merges() {
    let text = std::fs::read_to_string(crate::config::assets_root().join("data/map_perf.ron")).unwrap();
    let file: MapPerfData = ron::from_str(&text).unwrap();
    assert_eq!(file, MapPerfData::embedded());
    assert_eq!(MapPerfData::load(), file);
    let opt = file.for_map(OPTIMIZED_MAP_ID);
    let merge = *opt.merges().expect("the optimized core merges");
    assert!(merge.cell_m >= 8.0 && merge.settle_frames >= 10 && merge.timeout_s > 10.0, "{merge:?}");
    assert!(opt.drop_kit_lights && opt.settled_scans);
    assert_eq!(file.for_map(" SHOWHOME_V3_OPT "), opt, "map ids match as the registry's do");
    for map in [MAP_ID, "showhome", "showhome_full", "wervik", "range", "nowhere"] {
        assert_eq!(file.for_map(map), &DEFAULT, "{map} is drawn as before");
    }
    assert!(DEFAULT.settled_scans && DEFAULT.merge.is_none() && !DEFAULT.drop_kit_lights && !DEFAULT.gpu_culling);
    assert!(file.maps.values().all(|p| !p.gpu_culling), "GPU-only culling waits for a measurement in the renderer");
    // The big maps: merged, nothing else changed (their kit lights stay); a merge with `enabled: false` is prepared and
    // not run; VETF_MAP_MERGE=on runs every prepared one (and off stops every one).
    for map in ["extraction", "wervik_town"] {
        let p = file.for_map(map);
        let m = p.merge.unwrap_or_else(|| panic!("{map} has a merge"));
        assert!(m.enabled && p.merges().is_some(), "{map}: switched on");
        assert!(m.cell_m >= 8.0 && m.settle_frames >= 10 && m.timeout_s > 10.0, "{map}: {m:?}");
        assert!(p.settled_scans && !p.drop_kit_lights, "{map}");
    }
    let mut forced = file.clone();
    for map in ["extraction", "wervik_town"] {
        forced.maps.get_mut(map).unwrap().merge.as_mut().unwrap().enabled = false;
        assert!(forced.for_map(map).merges().is_none(), "{map}: prepared, not run");
    }
    forced.force_merges(Some(" ON "));
    assert!(forced.for_map("extraction").merges().is_some() && forced.for_map("wervik_town").merges().is_some());
    forced.force_merges(Some("off"));
    assert!(forced.maps.values().all(|p| p.merges().is_none()), "off stops every merge");
    forced.force_merges(Some("maybe"));
    forced.force_merges(None);
    assert!(forced.maps.values().all(|p| p.merges().is_none()), "anything else leaves the data as it is");
    // VETF_SETTLED_SCANS=off: no map scans settled (listed or not), to compare; on: every map again.
    forced.force_settled_scans(Some("off"));
    assert!(!forced.for_map("nowhere").settled_scans && !forced.for_map(OPTIMIZED_MAP_ID).settled_scans);
    forced.force_settled_scans(Some("1"));
    assert!(forced.for_map("nowhere").settled_scans && forced.for_map(OPTIMIZED_MAP_ID).settled_scans);
    forced.force_gpu_culling(Some("on"));
    assert!(forced.for_map("nowhere").gpu_culling && forced.for_map(MAP_ID).gpu_culling);
    // Every profiled map is a map HOST GAME offers.
    let reg = crate::hub::maps::MapRegistry::load();
    for id in file.maps.keys() {
        assert!(reg.map(id).is_some(), "{id} is in maps.ron");
    }
    // An unknown switch is an error, not silently ignored.
    assert!(ron::from_str::<MapPerfData>(r#"(maps: {"x": (merge_everything: true)})"#).is_err());
    assert_eq!(ron::from_str::<MapPerfData>(r#"(maps: {"x": ()})"#).unwrap().for_map("x"), &DEFAULT);
    let off: MapPerfData = ron::from_str(r#"(maps: {"x": (settled_scans: false)})"#).unwrap();
    assert!(!off.for_map("x").settled_scans, "a profile can still turn the scans off");
}

/// The optimized core is retired from the menus (DIRECTION_LOG 56) but still registered and hostable by id, with the
/// core's thumbnail and modes; its lighting (both LIGHTING STYLEs), interiors, sun shadow reach and minimap are the
/// core's.
#[test]
fn the_optimized_core_shares_the_cores_look_data() {
    let reg = crate::hub::maps::MapRegistry::load();
    assert!(reg.map(OPTIMIZED_MAP_ID).is_some_and(|m| m.retired) && !reg.has_card(OPTIMIZED_MAP_ID));
    let (core, opt) = (reg.map(MAP_ID).unwrap(), reg.map(OPTIMIZED_MAP_ID).unwrap());
    assert_eq!(
        (&opt.thumbnail, &opt.modes, opt.max_players, &opt.body),
        (&core.thumbnail, &core.modes, 10, &core.body)
    );
    assert!(reg.available(OPTIMIZED_MAP_ID));
    assert_eq!(crate::showhome_v3::map_title(OPTIMIZED_MAP_ID), "Showhome v3 Core (optimized)");
    assert!(crate::showhome_v3::is_v3(OPTIMIZED_MAP_ID));
    let lighting = crate::lighting::Lighting::load();
    for style in [LightingStyle::Vibrant, LightingStyle::Original] {
        assert_eq!(lighting.get(OPTIMIZED_MAP_ID, style), lighting.get(MAP_ID, style), "{style:?}");
    }
    let interiors = crate::render::interior::InteriorData::embedded();
    assert_eq!(interiors.sun_shadows(OPTIMIZED_MAP_ID), interiors.sun_shadows(MAP_ID));
    assert_eq!(interiors.volumes(OPTIMIZED_MAP_ID), interiors.volumes(MAP_ID));
    assert!(!interiors.volumes(MAP_ID).is_empty());
}

/// `drop_kit_lights` changes nothing anyone sees: every glTF light in the core's kit scenes lies farther from every
/// kit mesh than ten times its range (they were exported at the scene origin, hundreds of metres from the houses).
#[test]
fn the_kit_lights_are_far_from_anything_they_could_light() {
    let root = crate::config::assets_root();
    let preview = vetf_sim::maps::showhome_v3::load(root).unwrap();
    let mut lights = 0;
    for scene in &preview.kit_scenes {
        let bytes = std::fs::read(root.join(scene)).unwrap();
        let json = vetf_sim::build_mode::collision::glb_json(&bytes).unwrap();
        let world = vetf_sim::build_mode::collision::glb_node_world_matrices(&bytes).unwrap();
        let ranges: Vec<f64> = json["extensions"]["KHR_lights_punctual"]["lights"]
            .as_array()
            .map(|l| l.iter().map(|l| l["range"].as_f64().unwrap_or(f64::INFINITY)).collect())
            .unwrap_or_default();
        let nodes = json["nodes"].as_array().unwrap();
        let matrix = |n: &serde_json::Value| {
            n["name"].as_str().and_then(|name| world.get(name).copied()).unwrap_or(bevy::math::DMat4::IDENTITY)
        };
        // Every kit mesh's bounds in the scene, through its node's world matrix.
        let (mut lo, mut hi) = (bevy::math::DVec3::MAX, bevy::math::DVec3::MIN);
        for n in nodes.iter().filter(|n| n.get("mesh").is_some()) {
            let mesh = &json["meshes"][n["mesh"].as_u64().unwrap() as usize];
            for p in mesh["primitives"].as_array().unwrap() {
                let a = &json["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
                let v = |key: &str| bevy::math::DVec3::from_array(std::array::from_fn(|k| a[key][k].as_f64().unwrap()));
                let (min, max) = (v("min"), v("max"));
                for corner in 0..8 {
                    let c = bevy::math::DVec3::new(
                        if corner & 1 == 0 { min.x } else { max.x },
                        if corner & 2 == 0 { min.y } else { max.y },
                        if corner & 4 == 0 { min.z } else { max.z },
                    );
                    let w = matrix(n).transform_point3(c);
                    (lo, hi) = (lo.min(w), hi.max(w));
                }
            }
        }
        for n in nodes {
            let Some(index) = n["extensions"]["KHR_lights_punctual"]["light"].as_u64() else { continue };
            let p = matrix(n).w_axis.truncate();
            let gap = (lo - p).max(p - hi).max(bevy::math::DVec3::ZERO).length();
            let range = ranges[index as usize];
            assert!(gap > range * 10.0, "{scene}: light {} is {gap:.0} m from the kit, range {range}", n["name"]);
            lights += 1;
        }
    }
    assert_eq!(lights, 24, "the houses' lamp lights");
}

/// The map's snapshot is loaded and every kit scene has settled: meshes, materials, ground blend, normal strengths,
/// parallax heights, texture-style images, the lawn and the hedges.
fn kit_settled(app: &mut App) -> bool {
    let world = app.world_mut();
    let Ok(settle) = world.run_system_once(settle_system) else { return false };
    let depth = world.resource::<crate::showhome_kit::KitDepthState>();
    let restyle = world.resource::<crate::texture_style::Restyle>();
    if !settle.ready() || depth.pending_heights() > 0 || depth.unshown_targets() > 0 || restyle.pending() > 0 {
        return false;
    }
    let mut names = world.query::<&Name>();
    let (mut lawn, mut hedge) = (false, false);
    for n in names.iter(world) {
        lawn |= n.as_str() == "Lawn";
        hedge |= n.as_str() == "Hedge leaves";
    }
    lawn && hedge
}

/// Update `app` until `done` (at most `frames` updates); true if it came.
fn until(app: &mut App, frames: usize, mut done: impl FnMut(&mut App) -> bool) -> bool {
    for _ in 0..frames {
        app.update();
        assert!(app.should_exit().is_none(), "the app asked to exit");
        if done(app) {
            return true;
        }
    }
    false
}

/// Host `map` (live), wait until it has settled (and, on a map that merges, merged), then run `then`.
fn hosted<T>(map: &str, frames: usize, mut then: impl FnMut(&mut App) -> T) -> T {
    let cli = Cli { host: Some(map.into()), live: true, port: Some(free_port()), ..Cli::default() };
    let mut app = headless(cli);
    assert!(run(&mut [&mut app], 900, |a| state(a[0]) == AppState::InGame), "hosting {map} never got in game");
    let merges = app.world().resource::<MapPerfData>().for_map(map).merges().is_some();
    let ready =
        until(&mut app, frames, |a| (!merges || a.world().resource::<KitMerge>().report().is_some()) && kit_settled(a));
    assert!(ready, "{map} never settled");
    // A few more frames, and real time: bounds, the flat ground's shadows, the merged meshes' own systems and the
    // texture styles' last images catch up (30 frames alone stopped being enough once the main thread got faster,
    // DESIGN_DELTAS 95: some props were measured before their vibrant images had come in).
    let t0 = std::time::Instant::now();
    let mut frames = 0;
    while frames < 30 || t0.elapsed() < std::time::Duration::from_secs(4) {
        app.update();
        frames += 1;
    }
    assert!(kit_settled(&mut app), "{map} is still settled");
    then(&mut app)
}

/// The median time of `frames` updates (ms).
fn main_world_ms(app: &mut App, frames: usize) -> f64 {
    let mut times: Vec<f64> = (0..frames)
        .map(|_| {
            let t0 = std::time::Instant::now();
            app.update();
            t0.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn table(rows: &[(String, f64, f64)]) -> String {
    let mut out = format!("{:<40} {:>14} {:>14}\n", "", "showhome_v3", "showhome_v3_opt");
    for (k, a, b) in rows {
        out.push_str(&format!("{k:<40} {a:>14.1} {b:>14.1}\n"));
    }
    out
}

/// The heart of DESIGN_DELTAS 84, on the real map in the headless game: the optimized core draws exactly the
/// original's kit (the same triangles, by material name and values, part and shadow setting, however split) and
/// spawns no more than it on any count; in VIBRANT and ORIGINAL texture styles and both lighting styles.
#[test]
fn the_optimized_core_draws_the_same_kit_with_fewer_of_everything() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_map_perf_tests_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    // Each entry: its census and kit in VIBRANT, its main world's time per update (headless: no render world, so
    // this is the host's simulation, the game's systems and Bevy's main-world passes such as visibility), and its kit
    // again once both texture and lighting styles are switched to ORIGINAL and it has settled again.
    let measure = |app: &mut App| {
        let census = census(app.world_mut());
        let sum = kit_checksum(app.world_mut());
        let report = app.world().resource::<KitMerge>().report().cloned();
        let ms = main_world_ms(app, 300);
        {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            settings.video.texture_style = TextureStyle::Original;
            settings.video.lighting_style = LightingStyle::Original;
        }
        for _ in 0..10 {
            app.update();
        }
        assert!(until(app, 3000, kit_settled), "ORIGINAL settles");
        for _ in 0..10 {
            app.update();
        }
        (census, sum, report, ms, kit_checksum(app.world_mut()))
    };
    let frames = 12_000;
    let (core, core_sum, _, core_ms, core_styled) = hosted(MAP_ID, frames, measure);
    let (opt, opt_sum, report, opt_ms, styled) = hosted(OPTIMIZED_MAP_ID, frames, measure);
    let report = report.expect("the optimized core merged");

    let rows: Vec<(String, f64, f64)> =
        core.rows().into_iter().zip(opt.rows()).map(|((k, a), (_, b))| (k, a, b)).collect();
    println!("Showhome v3 census (headless, HIGH preset, VIBRANT):\n{}", table(&rows));
    println!("merge: {report:?}");
    println!("main world per update (headless median, ms): showhome_v3 {core_ms:.3}, showhome_v3_opt {opt_ms:.3}");
    for (k, a, b) in &rows {
        assert!(*b <= *a + 1e-6, "{k}: the optimized core has more ({b}) than the original ({a})");
    }
    assert!(report.members > 4000 && report.merged * 3 < report.members, "{report:?}");
    assert!(!report.timed_out, "the kit settled before the merge");
    assert!(opt.drawn_meshes * 2 < core.drawn_meshes, "{} vs {}", opt.drawn_meshes, core.drawn_meshes);
    assert_eq!(opt.triangles, core.triangles, "the same triangles drawn");
    assert_eq!(opt.shadow_caster_triangles, core.shadow_caster_triangles, "the same shadow casters");
    assert_eq!(opt.parallax_triangles, core.parallax_triangles, "the same parallax surfaces");
    assert_eq!((opt.textures, opt.alpha_blend, opt.alpha_mask), (core.textures, core.alpha_blend, core.alpha_mask));
    assert_eq!(
        (opt.hedge_cards, opt.lawn_triangles, opt.tuft_triangles),
        (core.hedge_cards, core.lawn_triangles, core.tuft_triangles)
    );
    assert_eq!(core.lights - opt.lights, 24, "only the kit's far-away lamp lights are gone");

    // The kit, as drawn: the same materials (by name and values) over the same triangles.
    assert_eq!(core_sum.keys().collect::<Vec<_>>(), opt_sum.keys().collect::<Vec<_>>(), "the same materials");
    for (key, (n, area, centre)) in &core_sum {
        let (m, area2, centre2) = &opt_sum[key];
        assert_eq!(n, m, "{key}: triangles");
        assert!((area - area2).abs() <= 1e-4 * area.max(1.0), "{key}: area {area} vs {area2}");
        for k in 0..3 {
            assert!((centre[k] - centre2[k]).abs() <= 1e-5 * (*n as f64).max(1.0) * 100.0, "{key}: centres");
        }
    }
    // ORIGINAL: both entries' kits show the original images (no vibrant path left), and again the same kit.
    assert!(opt_sum.keys().any(|k| k.contains("textures_vibrant")), "VIBRANT showed vibrant images");
    assert!(styled.keys().all(|k| !k.contains("textures_vibrant")), "ORIGINAL shows no vibrant image");
    assert_eq!(core_styled.keys().collect::<Vec<_>>(), styled.keys().collect::<Vec<_>>(), "ORIGINAL: the same");
    for (key, (n, area, _)) in &core_styled {
        let (m, area2, _) = &styled[key];
        assert_eq!(n, m, "ORIGINAL {key}: triangles");
        assert!((area - area2).abs() <= 1e-4 * area.max(1.0), "ORIGINAL {key}: area");
    }

    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
