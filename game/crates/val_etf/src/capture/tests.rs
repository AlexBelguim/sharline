use super::job::{self, CaptureSettings, Job, MapShots, Shot, check_view, plan};
use super::states::{CaptureStates, CaptureStatesAppExt, MapState, MapStates, StateKey};
use super::view::{self, Bounds, bevy_to_design, design_dir, design_to_bevy, vertical_fov};
use super::{Mode, known_map, parse_args, parse_size};
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;

fn settings() -> CaptureSettings {
    CaptureSettings::embedded()
}

fn registry() -> CaptureStates {
    let mut r = CaptureStates::default();
    r.add(super::harbour_yard::states());
    r.add(MapStates {
        map: "rimewell",
        keys: &[
            StateKey { key: "whiteout", values: &["off", "on"], about: "" },
            StateKey { key: "power", values: &[], about: "any value" },
        ],
        apply: |_, _| {},
    });
    r
}

fn known(m: &str) -> bool {
    matches!(m, "harbour_yard" | "rimewell")
}

fn std_shots() -> Option<Vec<Shot>> {
    Some(vec![
        Shot { name: "a".into(), eye: Some((1.0, 2.0, 1.7)), look_at: Some((5.0, 2.0, 1.0)), ..Default::default() },
        Shot { name: "bird".into(), bird: Some(Default::default()), ..Default::default() },
    ])
}

fn plan_of(text: &str) -> Result<job::Plan, String> {
    let job = Job::parse(text)?;
    plan(&job, &settings(), std_shots(), &registry(), known, Path::new("C:/repo"))
}

#[test]
fn the_capture_settings_and_harbour_shots_parse() {
    let s = settings();
    assert!(s.quiet_frames >= 1 && s.size.0 >= 16);
    let disk = std::fs::read_to_string(crate::config::assets_root().join(job::SETTINGS_FILE)).unwrap();
    assert_eq!(CaptureSettings::parse(&disk).unwrap(), s, "the data file is the embedded one");
    let shots = MapShots::load("harbour_yard").unwrap().expect("harbour_yard has standard shots");
    assert!(shots.len() >= 6, "about six standard shots");
    for s in &shots {
        check_view(s).unwrap_or_else(|e| panic!("{e}"));
        assert!(job::valid_name(&s.name), "{}", s.name);
    }
    assert!(shots.iter().any(|s| s.bird.is_some()), "one bird view");
    assert_eq!(MapShots::load("no_such_map").unwrap(), None);
}

#[test]
fn a_job_file_parses_with_plain_optional_fields() {
    let job = Job::parse(
        r#"(
            map: "harbour_yard",
            tick: 600,
            lighting: "bright",
            states: { "road_trucks": "off" },
            shots: [
                (name: "quay", eye: (25, 59.5, 1.7), look_at: (8, 61.8, 0.4), fov: 70),
                (name: "top", bird: ()),
                (name: "north", eye: (10, 10, 2), yaw_deg: 0, pitch_deg: -10),
            ],
        )"#,
    )
    .unwrap();
    assert_eq!(job.tick, 600);
    assert_eq!(job.shots[0].eye, Some((25.0, 59.5, 1.7)), "integers read as numbers, no Some(..) needed");
    assert_eq!(job.shots[1].bird, Some(Default::default()));
    assert_eq!(job.shots[2].pitch_deg, Some(-10.0));
    assert!(Job::parse(r#"(map: "harbour_yard", shotz: [])"#).is_err(), "a misspelt field is an error");
    assert!(Job::parse(r#"(shots: [])"#).is_err(), "a job names its map");
}

#[test]
fn a_plan_resolves_standard_and_own_shots_with_their_states() {
    let p = plan_of(r#"(map: "Harbour_Yard", tick: 30, states: { "road_trucks": "off" })"#).unwrap();
    assert_eq!(p.map, "harbour_yard");
    let names: Vec<&str> = p.shots.iter().map(|s| s.shot.name.as_str()).collect();
    assert_eq!(names, ["a", "bird"], "no shots of its own: every standard shot");
    assert!(p.shots.iter().all(|s| s.tick == 30 && s.states["road_trucks"] == "off" && s.standard));
    assert_eq!(p.shots[0].fov, settings().fov);
    assert_eq!(p.shots[1].fov, settings().bird.fov, "a bird view has its own default fov");
    assert_eq!(p.out, Path::new("C:/repo").join("art/mocks/capture/harbour_yard"));
    assert_eq!(p.size, settings().size);

    let p = plan_of(
        r#"(map: "harbour_yard", standard: ["bird"], out: "D:/pics", size: (640, 360), quality: "LOW", shadows: "high",
            shots: [(name: "mine", eye: (1, 1, 1), yaw_deg: 90, tick: 5, states: { "road_trucks": "on" })])"#,
    )
    .unwrap();
    let names: Vec<&str> = p.shots.iter().map(|s| s.shot.name.as_str()).collect();
    assert_eq!(names, ["bird", "mine"]);
    assert_eq!((p.shots[1].tick, p.shots[1].standard), (5, false), "a shot's own tick");
    assert_eq!(p.out, Path::new("D:/pics"));
    assert_eq!(p.size, (640, 360));
    assert_eq!(p.quality, Some(crate::settings::Preset::Low));
    assert_eq!(p.shadows, Some(crate::settings::Shadows::High));

    let p = plan_of(r#"(map: "harbour_yard", shots: [(name: "x", bird: ())])"#).unwrap();
    assert_eq!(p.shots.len(), 1, "own shots and no `standard`: only the own ones");
}

#[test]
fn wrong_jobs_are_refused_before_anything_renders() {
    let err = |t: &str| plan_of(t).unwrap_err();
    assert!(err(r#"(map: "atlantis")"#).contains("unknown map"));
    assert!(err(r#"(map: "harbour_yard", states: { "crane": "up" })"#).contains("no state \"crane\""));
    assert!(err(r#"(map: "harbour_yard", states: { "road_trucks": "maybe" })"#).contains("no value \"maybe\""));
    assert!(err(r#"(map: "rimewell", states: { "road_trucks": "off" })"#).contains("rimewell has no state"));
    assert!(err(r#"(map: "harbour_yard", standard: ["nope"])"#).contains("no standard shot \"nope\""));
    assert!(err(r#"(map: "harbour_yard", standard: [])"#).contains("no shots"));
    assert!(err(r#"(map: "harbour_yard", lighting: "noon")"#).contains("unknown lighting"));
    assert!(err(r#"(map: "harbour_yard", quality: "epic")"#).contains("unknown quality"));
    assert!(err(r#"(map: "harbour_yard", size: (8, 8))"#).contains("size"));
    assert!(err(r#"(map: "harbour_yard", shots: [(name: "A b", bird: ())])"#).contains("shot name"));
    assert!(err(r#"(map: "harbour_yard", standard: ["all"], shots: [(name: "a", bird: ())])"#).contains("two shots"));
    // a shot's own states are checked too
    assert!(
        err(r#"(map: "harbour_yard", shots: [(name: "x", bird: (), states: { "fog": "on" })])"#).contains("shot x")
    );
    // a state that takes any value
    assert!(plan_of(r#"(map: "rimewell", states: { "power": "47", "whiteout": "on" })"#).is_ok());
}

#[test]
fn a_shot_names_exactly_one_view() {
    let shot = |s: Shot| check_view(&Shot { name: "s".into(), ..s });
    let eye = Some((0.0, 0.0, 1.7));
    assert!(shot(Shot { eye, look_at: Some((1.0, 0.0, 1.7)), ..Default::default() }).is_ok());
    assert!(shot(Shot { eye, yaw_deg: Some(45.0), pitch_deg: Some(-20.0), ..Default::default() }).is_ok());
    assert!(shot(Shot { bird: Some(Default::default()), ..Default::default() }).is_ok());
    assert!(shot(Shot::default()).is_err(), "no view");
    assert!(shot(Shot { eye, ..Default::default() }).is_err(), "an eye looking nowhere");
    assert!(shot(Shot { eye, look_at: eye, ..Default::default() }).is_err(), "looking at itself");
    assert!(shot(Shot { eye, look_at: Some((1.0, 0.0, 0.0)), yaw_deg: Some(1.0), ..Default::default() }).is_err());
    assert!(shot(Shot { eye, bird: Some(Default::default()), ..Default::default() }).is_err());
    assert!(shot(Shot { eye, yaw_deg: Some(0.0), fov: Some(170.0), ..Default::default() }).is_err(), "fov");
    let bird = |b: job::Bird| shot(Shot { bird: Some(b), ..Default::default() });
    assert!(bird(job::Bird { pitch_deg: Some(2.0), ..Default::default() }).is_err(), "too flat for a bird view");
    assert!(bird(job::Bird { bounds: Some(((0.0, 0.0, 0.0), (10.0, 10.0, 5.0))), ..Default::default() }).is_ok());
    assert!(bird(job::Bird { bounds: Some(((10.0, 0.0, 0.0), (0.0, 10.0, 5.0))), ..Default::default() }).is_err());
}

#[test]
fn design_points_and_bearings_become_bevy_ones() {
    // design (x east, y north, z up) -> Bevy (x, z, -y)
    assert_eq!(design_to_bevy(Vec3::new(1.0, 2.0, 3.0)), Vec3::new(1.0, 3.0, -2.0));
    let p = Vec3::new(-4.5, 17.0, 0.25);
    assert_eq!(bevy_to_design(design_to_bevy(p)), p);
    // north is -Z in Bevy, east +X, up +Y
    assert!(design_to_bevy(design_dir(0.0, 0.0)).abs_diff_eq(Vec3::NEG_Z, 1e-6));
    assert!(design_to_bevy(design_dir(90.0, 0.0)).abs_diff_eq(Vec3::X, 1e-6));
    assert!(design_to_bevy(design_dir(180.0, 0.0)).abs_diff_eq(Vec3::Z, 1e-6));
    assert!(design_to_bevy(design_dir(0.0, 90.0)).abs_diff_eq(Vec3::Y, 1e-6));
    // the camera looks where its shot says
    let s = settings();
    let shot =
        Shot { name: "s".into(), eye: Some((10.0, 20.0, 1.7)), look_at: Some((10.0, 30.0, 1.7)), ..Default::default() };
    let v = view::resolve(&shot, 90.0, 16.0 / 9.0, &s, None);
    assert!(v.transform.translation.abs_diff_eq(Vec3::new(10.0, 1.7, -20.0), 1e-5));
    assert!(v.transform.forward().as_vec3().abs_diff_eq(Vec3::NEG_Z, 1e-5), "looking north");
    assert!(v.transform.up().as_vec3().abs_diff_eq(Vec3::Y, 1e-5), "upright");
    assert!(v.eye.abs_diff_eq(Vec3::new(10.0, 20.0, 1.7), 1e-5), "the sidecar's eye is in the design frame");
    let east = Shot { name: "e".into(), eye: Some((0.0, 0.0, 2.0)), yaw_deg: Some(90.0), ..Default::default() };
    assert!(view::resolve(&east, 90.0, 1.0, &s, None).transform.forward().as_vec3().abs_diff_eq(Vec3::X, 1e-5));
    // straight down keeps north at the top of the picture
    let down = view::look(Vec3::new(0.0, 50.0, 0.0), Vec3::ZERO);
    assert!(down.up().as_vec3().abs_diff_eq(Vec3::NEG_Z, 1e-5));
    // a horizontal 90 degrees at 16:9 is the 58.7 degrees vertical Bevy wants; square pictures keep it
    assert!((vertical_fov(90.0, 16.0 / 9.0).to_degrees() - 58.72).abs() < 0.05);
    assert!((vertical_fov(60.0, 1.0).to_degrees() - 60.0).abs() < 1e-3);
}

#[test]
fn a_bird_view_frames_the_whole_map() {
    let bounds = Bounds::from_design(Vec3::new(0.0, 0.0, -2.0), Vec3::new(105.0, 70.0, 12.0));
    for (yaw, pitch, aspect) in [(20.0, 50.0, 16.0 / 9.0), (0.0, 89.0, 1.0), (250.0, 30.0, 0.5)] {
        let vfov = vertical_fov(50.0, aspect);
        let (eye, target) = view::bird_eye(bounds, yaw, pitch, vfov, aspect, 1.05);
        assert!(target.abs_diff_eq(bounds.center(), 1e-4));
        let cam = view::look(eye, target);
        let to_view = cam.compute_affine().inverse();
        let (tv, th) = ((vfov * 0.5).tan(), (vfov * 0.5).tan() * aspect);
        for i in 0..8 {
            let corner = Vec3::new(
                if i & 1 == 0 { bounds.min.x } else { bounds.max.x },
                if i & 2 == 0 { bounds.min.y } else { bounds.max.y },
                if i & 4 == 0 { bounds.min.z } else { bounds.max.z },
            );
            let p = to_view.transform_point3(corner);
            assert!(p.z < 0.0, "in front of the camera");
            assert!((p.x / -p.z).abs() <= th && (p.y / -p.z).abs() <= tv, "corner {i} in view at yaw {yaw}");
        }
        // looking down at the angle asked for
        let fwd = cam.forward().as_vec3();
        assert!((fwd.y.asin().to_degrees() + pitch).abs() < 0.01);
    }
}

#[test]
fn level_bounds_leave_out_invisible_clip_brushes() {
    let level = vetf_sim::maps::by_name("harbour_yard").unwrap();
    let b = Bounds::of_level(&level).unwrap();
    let (lo, hi) = (bevy_to_design(b.min), bevy_to_design(b.max));
    // the site is 105 x 70 m; the jetpack ceiling (an invisible clip at 25 m) is not in it
    assert!(lo.x >= -15.0 && hi.x <= 120.0, "{lo} {hi}");
    assert!(b.max.y < 25.0, "{}", b.max.y);
}

#[test]
fn the_state_registry_checks_and_applies_a_maps_states() {
    let mut app = App::new();
    app.add_capture_states(MapStates {
        map: "test_map",
        keys: &[StateKey { key: "lamp", values: &["on", "off"], about: "the lamp" }],
        apply: |world, s| {
            world.insert_resource(Probe(format!("{}@{}", s.get("lamp").unwrap_or("-"), s.tick)));
        },
    });
    app.add_capture_states(MapStates {
        map: "TEST_MAP",
        keys: &[StateKey { key: "fog", values: &[], about: "" }],
        apply: |_, _| {},
    });
    let reg = app.world().resource::<CaptureStates>().clone();
    assert_eq!(reg.keys("test_map").len(), 2, "two modules' keys for one map");
    let st = |k: &str, v: &str| BTreeMap::from([(k.to_string(), v.to_string())]);
    assert!(reg.check("test_map", &st("lamp", "on")).is_ok());
    assert!(reg.check("test_map", &st("fog", "anything")).is_ok());
    assert!(reg.check("test_map", &st("lamp", "dim")).is_err());
    assert!(reg.check("other", &st("lamp", "on")).unwrap_err().contains("none"));
    let state = MapState { map: "test_map".into(), tick: 120, hz: 60.0, states: st("lamp", "off") };
    assert_eq!(state.secs(), 2.0);
    reg.apply(app.world_mut(), &state);
    assert_eq!(app.world().resource::<Probe>().0, "off@120");
}

#[derive(Resource)]
struct Probe(String);

#[test]
fn harbour_yards_movers_go_where_the_tick_has_them() {
    use crate::harbour::cranes::{YardPart, yard_place};
    use vetf_sim::maps::harbour_yard::crane;
    let mut world = World::new();
    let parts: Vec<Entity> = (0..3).map(|i| world.spawn((YardPart(i), Transform::default())).id()).collect();
    let hz = 60.0;
    for tick in [0u32, 600, 1234] {
        let state = MapState { map: "harbour_yard".into(), tick, hz, states: BTreeMap::new() };
        (super::harbour_yard::states().apply)(&mut world, &state);
        let pose = crane::pose(crane::secs(tick, 0.0, hz));
        for (i, e) in parts.iter().enumerate() {
            assert_eq!(*world.get::<Transform>(*e).unwrap(), yard_place(i, &pose), "part {i} at tick {tick}");
        }
    }
}

#[test]
fn known_maps_are_the_ones_the_game_loads() {
    assert!(known_map("harbour_yard"));
    assert!(known_map("Showhome"));
    assert!(known_map("rimewell"));
    assert!(!known_map("atlantis"));
    assert!(!known_map(""));
}

#[test]
fn the_command_line_gives_a_job_or_a_folder() {
    let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let Ok(Mode::Once { job, .. }) = parse_args(&args(
        "--capture-map harbour_yard --shots quay_edge,bird --tick 600 --state road_trucks=off --lighting bright \
         --quality high --size 800x450 --out art/x",
    )) else {
        panic!("a --capture-map job")
    };
    assert_eq!(job.map, "harbour_yard");
    assert_eq!(job.standard, Some(vec!["quay_edge".to_string(), "bird".to_string()]));
    assert_eq!((job.tick, job.size, job.out.as_deref()), (600, Some((800, 450)), Some("art/x")));
    assert_eq!(job.states["road_trucks"], "off");
    assert_eq!(job.lighting.as_deref(), Some("bright"));
    assert_eq!(parse_args(&args("--capture-serve C:/q")), Ok(Mode::Serve { folder: "C:/q".into() }));
    assert!(parse_args(&args("--capture-serve C:/q --tick 3")).is_err());
    assert!(parse_args(&args("--capture job.ron --tick 3")).is_err(), "a job file has everything");
    assert!(parse_args(&args("--capture-map x --bogus 1")).is_err());
    assert!(parse_args(&args("--capture-map x --tick soon")).is_err());
    assert!(parse_args(&args("--capture-map")).is_err());
    assert!(parse_args(&args("--capture-map a --capture-serve b")).is_err());
    assert!(parse_args(&args("--capture C:/definitely/missing.ron")).is_err());
    assert!(super::requested(&args("--capture-map x")) && !super::requested(&args("--host showhome")));
    assert_eq!(parse_size("1920x1080"), Some((1920, 1080)));
    assert_eq!(parse_size("1920 X 1080"), Some((1920, 1080)));
    assert_eq!(parse_size("wide"), None);
}

#[test]
fn a_serve_folder_hands_out_jobs_oldest_first() {
    use super::serve;
    let dir = std::env::temp_dir().join(format!("vetf_capture_serve_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(serve::next_job(&dir), None);
    std::fs::write(dir.join("b.ron"), "(map: \"harbour_yard\")").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(dir.join("a.ron"), "(map: \"rimewell\")").unwrap();
    std::fs::write(dir.join("notes.txt"), "not a job").unwrap();
    let first = serve::next_job(&dir).unwrap();
    assert_eq!(first.file_name().unwrap(), "b.ron", "oldest first");
    let (text, stem) = serve::take(&first).unwrap();
    assert!(text.contains("harbour_yard"));
    assert_eq!(stem, "b");
    assert!(dir.join("done").join("b.ron").is_file(), "a taken job moves to done/");
    assert_eq!(serve::next_job(&dir).unwrap().file_name().unwrap(), "a.ron");
    assert_eq!(serve::result_path(&dir, "b"), dir.join("done").join("b.result.json"));
    std::fs::write(dir.join("stop"), "").unwrap();
    assert!(serve::stop_requested(&dir));
    assert!(!serve::stop_requested(&dir), "the stop file is used up");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_report_lists_every_shot() {
    use super::report::{Report, ShotReport};
    let r = Report {
        map: "harbour_yard".into(),
        ok: false,
        exit_code: 3,
        size: [1600, 900],
        shots: vec![
            ShotReport { name: "a".into(), ok: true, file: Some("a.png".into()), ..Default::default() },
            ShotReport { name: "b".into(), error: Some("never steady".into()), ..Default::default() },
        ],
        ..Default::default()
    };
    let md = r.markdown();
    assert!(md.contains("FAILED") && md.contains("[a.png](a.png)") && md.contains("failed: never steady"));
    let json: serde_json::Value = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert_eq!(json["shots"][1]["error"], "never steady");
    assert_eq!(json["exit_code"], 3);
}

#[test]
fn every_maps_standard_shots_parse_and_name_one_view() {
    let dir = crate::config::assets_root().join("data/capture");
    let mut maps = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if path.extension().is_none_or(|e| e != "ron") || stem == "settings" {
            continue;
        }
        let shots = MapShots::load(stem).unwrap_or_else(|e| panic!("{e}")).unwrap();
        assert!(!shots.is_empty(), "{stem}: no shots");
        for s in &shots {
            check_view(s).unwrap_or_else(|e| panic!("data/capture/{stem}.ron: {e}"));
            assert!(job::valid_name(&s.name), "{stem}: {}", s.name);
        }
        maps += 1;
    }
    assert!(maps >= 1);
}

#[test]
fn fog_and_ortho_shots_parse_and_plan() {
    let job = Job::parse(
        r#"(map: "harbour_yard", fog: Scale(2.5), shots: [
            (name: "near", eye: (1, 1, 2), yaw_deg: 0),
            (name: "clear", eye: (1, 1, 2), yaw_deg: 0, fog: Off),
            (name: "top", ortho: 0),
            (name: "top_fog", ortho: 120, look_at: (50, 30, 0), yaw_deg: 90, fog: Scale(4)),
            (name: "high", bird: ()),
        ])"#,
    )
    .unwrap();
    assert_eq!(job.fog, Some(job::Fog::Scale(2.5)));
    assert_eq!(job.shots[2].ortho, Some(0.0));
    let p = plan(&job, &settings(), None, &registry(), known, Path::new("C:/repo")).unwrap();
    let fog: Vec<_> = p.shots.iter().map(|s| s.fog).collect();
    use job::Fog::*;
    assert_eq!(
        fog,
        [Some(Scale(2.5)), Some(Off), Some(Off), Some(Scale(4.0)), Some(Scale(2.5))],
        "the shot's fog, else none for ortho, else the job's"
    );
    // with no job fog a bird view takes the settings' default, a plain shot the map's own
    let p = plan_of(r#"(map: "harbour_yard")"#).unwrap();
    assert_eq!((p.shots[0].fog, p.shots[1].fog), (None, settings().bird.fog));
    assert_eq!(settings().bird.fog, Some(Off), "big maps' bird views are not swallowed by fog");

    assert_eq!(job::parse_fog("off"), Ok(Off));
    assert_eq!(job::parse_fog("x3"), Ok(Scale(3.0)));
    assert_eq!(job::parse_fog("2.5"), Ok(Scale(2.5)));
    assert!(job::parse_fog("0").is_err() && job::parse_fog("thick").is_err());
    let Ok(Mode::Once { job, .. }) = parse_args(&["--capture-map", "harbour_yard", "--fog", "off"].map(String::from))
    else {
        panic!("--fog parses")
    };
    assert_eq!(job.fog, Some(Off));

    let shot = |s: Shot| check_view(&Shot { name: "s".into(), ..s });
    assert!(shot(Shot { ortho: Some(80.0), ..Default::default() }).is_ok());
    assert!(shot(Shot { ortho: Some(-1.0), ..Default::default() }).is_err());
    assert!(shot(Shot { ortho: Some(80.0), eye: Some((0.0, 0.0, 9.0)), ..Default::default() }).is_err());
    assert!(shot(Shot { ortho: Some(80.0), bird: Some(Default::default()), ..Default::default() }).is_err());
    assert!(shot(Shot { ortho: Some(80.0), fov: Some(60.0), ..Default::default() }).is_err());
    assert!(shot(Shot { ortho: Some(0.0), fog: Some(Scale(0.0)), ..Default::default() }).is_err());
}

#[test]
fn an_ortho_view_looks_straight_down_north_up_and_frames_the_map() {
    let bounds = Bounds::from_design(Vec3::new(0.0, 0.0, -2.0), Vec3::new(400.0, 100.0, 30.0));
    let aspect = 16.0 / 9.0;
    let (tf, width, far) = view::ortho_view(bounds, None, 0.0, 0.0, aspect, 1.05);
    assert!(tf.forward().as_vec3().abs_diff_eq(Vec3::NEG_Y, 1e-5), "straight down");
    assert!(bevy_to_design(tf.up().as_vec3()).abs_diff_eq(Vec3::Y, 1e-5), "north at the top");
    assert!(bevy_to_design(tf.right().as_vec3()).abs_diff_eq(Vec3::X, 1e-5), "east on the right");
    let eye = bevy_to_design(tf.translation);
    assert!((eye.x - 200.0).abs() < 1e-3 && (eye.y - 50.0).abs() < 1e-3 && eye.z > 30.0);
    assert!(eye.z - far < -2.0, "it sees down past the lowest point");
    // a wide map: its 400 m fill the width (with the margin); every corner is in the picture
    assert!((width - 420.0).abs() < 1e-3, "{width}");
    let height = width / aspect;
    for (x, y) in [(0.0, 0.0), (400.0, 0.0), (0.0, 100.0), (400.0, 100.0)] {
        assert!((x - eye.x).abs() <= width / 2.0 && (y - eye.y).abs() <= height / 2.0);
    }
    // a tall map is framed by its height
    let tall = Bounds::from_design(Vec3::ZERO, Vec3::new(100.0, 400.0, 10.0));
    let (_, w, _) = view::ortho_view(tall, None, 0.0, 0.0, aspect, 1.0);
    assert!((w - 400.0 * aspect).abs() < 1e-2, "{w}");
    // a given width and centre, turned to look with east at the top
    let (tf, w, _) = view::ortho_view(bounds, Some(Vec2::new(10.0, 20.0)), 90.0, 150.0, aspect, 1.05);
    assert_eq!(w, 150.0);
    assert!(bevy_to_design(tf.up().as_vec3()).abs_diff_eq(Vec3::X, 1e-5), "east at the top");
    let eye = bevy_to_design(tf.translation);
    assert!((eye.x - 10.0).abs() < 1e-4 && (eye.y - 20.0).abs() < 1e-4);
    // resolve() makes an ortho shot an orthographic view
    let s = Shot { name: "top".into(), ortho: Some(0.0), ..Default::default() };
    let v = view::resolve(&s, 80.0, aspect, &settings(), Some(bounds));
    assert!(v.ortho.is_some_and(|w| (w - 420.0).abs() < 1e-3), "{:?}", v.ortho);
}

#[test]
fn a_shots_fog_is_put_off_or_further_away() {
    use super::run::{flat_share, fog_with};
    use bevy::pbr::{DistanceFog, FogFalloff};
    let fog = DistanceFog { falloff: FogFalloff::Linear { start: 80.0, end: 400.0 }, ..default() };
    let far = fog_with(&fog, job::Fog::Scale(3.0));
    assert!(matches!(far.falloff, FogFalloff::Linear { start, end } if start == 240.0 && end == 1200.0));
    assert_eq!(far.color, fog.color);
    let off = fog_with(&fog, job::Fog::Off);
    assert!(matches!(off.falloff, FogFalloff::Linear { start, .. } if start >= 1.0e6));
    assert_eq!(off.color.alpha(), 0.0);
    let exp = DistanceFog { falloff: FogFalloff::Exponential { density: 0.02 }, ..default() };
    assert!(
        matches!(fog_with(&exp, job::Fog::Scale(2.0)).falloff, FogFalloff::Exponential { density } if density == 0.01)
    );

    // a fogged-out picture is flagged; a real one is not
    let flat: Vec<u8> = (0..300).flat_map(|i| [180, 190 + (i % 3) as u8, 200]).collect();
    assert!(flat_share(&flat).unwrap() >= 0.97);
    let busy: Vec<u8> = (0..300).flat_map(|i| [(i * 7 % 256) as u8, (i * 13 % 256) as u8, 90]).collect();
    assert!(flat_share(&busy).unwrap() < 0.5);
    assert_eq!(flat_share(&[]), None);
}

fn map_fly() -> job::Flythrough {
    job::parse_ron(
        r#"(
            seconds: 40,
            states: { "road_trucks": "off" },
            tick: 600,
            keys: [
                (eye: (0, 0, 40), look_at: (50, 50, 0), note: "high"),
                (eye: (30, 20, 10), look_at: (50, 50, 2), fov: 60),
                (eye: (60, 40, 2), look_at: (80, 60, 2)),
            ],
        )"#,
    )
    .unwrap()
}

fn fly_plan(text: &str) -> Result<job::Plan, String> {
    let job = Job::parse(text)?;
    job::plan_with(&job, &settings(), std_shots(), Some(&map_fly()), 120.0, &registry(), known, Path::new("C:/repo"))
}

#[test]
fn a_flythrough_parses_from_a_job_and_a_maps_file() {
    // a job's own fly-through, keyed by seconds
    let job = Job::parse(
        r#"(map: "harbour_yard", flythrough: (
            name: "quay_run", fps: 24, size: (1280, 720), fog: Scale(3), lighting: "bright",
            keys: [
                (eye: (0, 0, 30), look_at: (10, 10, 0), at: 0),
                (eye: (20, 0, 10), look_at: (30, 10, 0), at: 8.5, fov: 55),
            ],
        ))"#,
    )
    .unwrap();
    let f = job.flythrough.as_ref().unwrap();
    assert_eq!((f.fps, f.size, f.fog), (Some(24.0), Some((1280, 720)), Some(job::Fog::Scale(3.0))));
    assert_eq!(f.keys[1].at, Some(8.5));
    assert_eq!(f.keys[1].fov, Some(55.0));
    let p =
        job::plan_with(&job, &settings(), std_shots(), None, 120.0, &registry(), known, Path::new("C:/repo")).unwrap();
    assert!(p.shots.is_empty(), "a fly-through job takes no standard shots unless asked");
    assert_eq!(p.size, (1280, 720));
    let fly = p.fly.as_ref().unwrap();
    assert_eq!((fly.name.as_str(), fly.fps, fly.path.seconds()), ("quay_run", 24.0, 8.5));
    assert_eq!(fly.frames(), (8.5f32 * 24.0).round() as u32 + 1);
    assert_eq!(fly.dir, Path::new("C:/vetf-target/cap/frames/harbour_yard"), "frames outside the repository");
    assert_eq!(fly.video, Path::new("C:/repo/art/mocks/maps/harbour_yard/quay_run.mp4"));
    assert_eq!(p.out, fly.dir, "the sidecar goes with the frames, not over the map's pictures");
    assert_eq!(fly.frame_file(7), "quay_run_00007.png");
    assert_eq!(fly.pattern(), "quay_run_%05d.png");

    // `flythrough: ()` takes the map's; what the job says goes over it
    let p = fly_plan(r#"(map: "harbour_yard", flythrough: (), tick: 0)"#).unwrap();
    let fly = p.fly.as_ref().unwrap();
    assert_eq!((fly.name.as_str(), fly.fps, fly.tick), ("flythrough", settings().flythrough.fps, 600));
    assert_eq!(p.size, settings().flythrough.size);
    assert_eq!(fly.states.get("road_trucks").map(String::as_str), Some("off"));
    assert_eq!(fly.path.keys()[1].fov, 60.0);
    assert_eq!(fly.path.keys()[0].fov, settings().flythrough.fov);
    assert_eq!(fly.tick_at(2.0, 120.0), 840, "the tick runs on with the video");
    let p = fly_plan(
        r#"(map: "harbour_yard", tick: 50, size: (640, 360), states: { "road_trucks": "on" },
            flythrough: (fps: 60, seconds: 20), shots: [(name: "x", eye: (1, 1, 2), yaw_deg: 0)])"#,
    )
    .unwrap();
    let fly = p.fly.as_ref().unwrap();
    assert_eq!((fly.fps, fly.path.seconds(), fly.tick, p.size), (60.0, 20.0, 50, (640, 360)));
    assert_eq!(fly.states.get("road_trucks").map(String::as_str), Some("on"), "the job's states win");
    assert_eq!(p.shots.len(), 1, "shots first, then the fly-through");
    assert_eq!(p.out, Path::new("C:/repo/art/mocks/capture/harbour_yard"), "with shots the sidecar is with them");

    // stills along the path instead of the video
    let p = fly_plan(r#"(map: "harbour_yard", flythrough: (samples: 5, stills: [12.5]))"#).unwrap();
    assert!(p.fly.is_none(), "stills, no video");
    let names: Vec<&str> = p.shots.iter().map(|s| s.shot.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "flythrough_t012_5",
            "flythrough_t000_0",
            "flythrough_t010_0",
            "flythrough_t020_0",
            "flythrough_t030_0",
            "flythrough_t040_0"
        ]
    );
    assert_eq!(p.shots[1].shot.eye, Some((0.0, 0.0, 40.0)));
    assert_eq!(p.shots[3].tick, 600 + 20 * 120);
    assert_eq!(p.out, Path::new("C:/vetf-target/cap/frames/harbour_yard/stills"));

    // a map's file with a fly-through parses
    let m: MapShots = job::parse_ron(
        r#"(shots: [(name: "b", bird: ())], flythrough: (seconds: 10, keys: [
            (eye: (0, 0, 9), look_at: (1, 1, 0)), (eye: (5, 0, 9), look_at: (6, 1, 0))]))"#,
    )
    .unwrap();
    assert_eq!(m.flythrough.unwrap().keys.len(), 2);
}

#[test]
fn wrong_flythroughs_are_refused_before_anything_renders() {
    for (job, why) in [
        (r#"(map: "rimewell", flythrough: ())"#, "a map with no fly-through"),
        (r#"(map: "harbour_yard", flythrough: (fps: 0))"#, "fps"),
        (r#"(map: "harbour_yard", flythrough: (name: "Big Run"))"#, "a name is a file name"),
        (r#"(map: "harbour_yard", flythrough: (states: { "road_trucks": "maybe" }))"#, "a state value"),
        (r#"(map: "harbour_yard", flythrough: (stills: [99]))"#, "a still past the end"),
        (r#"(map: "harbour_yard", flythrough: (keys: [(eye: (0, 0, 9), look_at: (1, 1, 0))], seconds: 9))"#, "one key"),
        (
            r#"(map: "harbour_yard", flythrough: (keys: [(eye: (0, 0, 9), look_at: (1, 1, 0), at: 0),
                (eye: (5, 0, 9), look_at: (1, 1, 0))]))"#,
            "some keys timed",
        ),
        (r#"(map: "harbour_yard", flythrough: (bogus: 1))"#, "a misspelt field"),
    ] {
        let planned = if job.contains("rimewell") {
            Job::parse(job).and_then(|j| {
                job::plan_with(&j, &settings(), None, None, 120.0, &registry(), known, Path::new("C:/repo"))
            })
        } else {
            fly_plan(job)
        };
        assert!(planned.is_err(), "{why}: {job}");
    }
}

#[test]
fn the_command_line_asks_for_the_maps_flythrough() {
    let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let Ok(Mode::Once { job, .. }) = parse_args(&args("--capture-map hullfall --flythrough --size 960x540")) else {
        panic!("--flythrough parses")
    };
    assert_eq!(job.flythrough, Some(job::Flythrough::default()));
    assert_eq!(job.size, Some((960, 540)));
    let Ok(Mode::Once { job, .. }) = parse_args(&args("--capture-map hullfall --flythrough-samples 5")) else {
        panic!()
    };
    assert_eq!(job.flythrough.unwrap().samples, Some(5));
    let Ok(Mode::Once { job, .. }) = parse_args(&args("--capture-map hullfall --flythrough-at 0,12.5,30")) else {
        panic!()
    };
    assert_eq!(job.flythrough.unwrap().stills, Some(vec![0.0, 12.5, 30.0]));
    assert!(parse_args(&args("--capture-map hullfall --flythrough-at soon")).is_err());
    assert!(parse_args(&args("--capture job.ron --flythrough")).is_err(), "a job file has everything");
}

#[test]
fn every_maps_flythrough_plans() {
    let s = settings();
    assert!(s.flythrough.fps == 30.0 && s.flythrough.size == (1920, 1080));
    assert!(s.flythrough.encode.min_mb <= s.flythrough.encode.target_mb);
    let dir = crate::config::assets_root().join("data/capture");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if path.extension().is_none_or(|e| e != "ron") || stem == "settings" {
            continue;
        }
        let file = MapShots::load_all(stem).unwrap().unwrap();
        let Some(f) = &file.flythrough else { continue };
        let job = Job { map: stem.into(), flythrough: Some(Default::default()), ..Default::default() };
        // the map's own states are checked when the game runs; here only the path and its numbers
        let p = job::plan_with(
            &job,
            &s,
            Some(file.shots.clone()),
            Some(f),
            120.0,
            &CaptureStates::default(),
            |_| true,
            Path::new("C:/repo"),
        );
        let p = match p {
            Ok(p) => p,
            // a map's states are registered by the game (not in this registry): plan without them
            Err(e) if e.contains("has no state") => {
                let bare = job::Flythrough { states: Default::default(), ..f.clone() };
                job::plan_with(
                    &job,
                    &s,
                    None,
                    Some(&bare),
                    120.0,
                    &CaptureStates::default(),
                    |_| true,
                    Path::new("C:/repo"),
                )
                .unwrap_or_else(|e| panic!("{stem}: {e}"))
            }
            Err(e) => panic!("data/capture/{stem}.ron: {e}"),
        };
        let fly = p.fly.unwrap();
        let secs = fly.path.seconds();
        assert!((45.0..=75.0).contains(&secs), "{stem}: the show-off path is {secs:.1} s (45..75)");
    }
}

/// Renders Harbour Yard's bird view for real (needs a GPU; run by hand with `--ignored`).
#[test]
#[ignore]
fn a_real_capture_writes_a_picture() {
    let exe = std::env::current_exe().unwrap();
    let bin = exe.parent().unwrap().parent().unwrap().join(format!("val_etf{}", std::env::consts::EXE_SUFFIX));
    let out = std::env::temp_dir().join(format!("vetf_capture_real_{}", std::process::id()));
    let status = std::process::Command::new(&bin)
        .args(["--capture-map", "harbour_yard", "--shots", "bird", "--size", "640x360", "--out"])
        .arg(&out)
        .status()
        .unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
    assert!(status.success(), "{status}");
    assert!(out.join("bird.png").is_file() && out.join("capture.json").is_file());
    std::fs::remove_dir_all(&out).ok();
}

#[test]
fn the_server_prefers_the_loaded_map_for_a_few_jobs_then_takes_the_oldest() {
    use super::serve;
    let dir = std::env::temp_dir().join(format!("vetf_capture_affinity_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, map) in [("a", "hullfall"), ("b", "rimewell"), ("c", "hullfall"), ("d", "rimewell")] {
        std::fs::write(dir.join(format!("{name}.ron")), format!("(map: \"{map}\")")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let name = |p: Option<std::path::PathBuf>| p.unwrap().file_stem().unwrap().to_string_lossy().into_owned();
    assert_eq!(serve::queue(&dir), ["a", "b", "c", "d"]);
    assert_eq!(name(serve::pick_job(&dir, None, 0, 4)), "a", "nothing loaded: the oldest");
    assert_eq!(name(serve::pick_job(&dir, Some("RIMEWELL"), 0, 4)), "b", "the loaded map's oldest job first");
    assert_eq!(name(serve::pick_job(&dir, Some("rimewell"), 4, 4)), "a", "after the streak: the oldest of all");
    assert_eq!(name(serve::pick_job(&dir, Some("opaline"), 0, 4)), "a", "no job for the loaded map: the oldest");
    // a job that does not parse is still handed out (and refused with a reason when taken)
    std::fs::write(dir.join("a.ron"), "(map: ").unwrap();
    assert_eq!(serve::map_of(&dir.join("a.ron")), None);
    assert_eq!(serve::pick_job(&dir, None, 0, 4).map(|p| p.extension().is_some()), Some(true));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn reruns_are_kept_per_agent_and_taken_again_only_for_their_own_map() {
    use super::run::{Rerun, remember, reruns_for};
    use crate::dev_reload::scope;
    let job = |map: &str, agent: &str| Job { map: map.into(), agent: Some(agent.into()), rerun_on_change: true, ..Job::default() };
    let mut last: Vec<Rerun> = Vec::new();
    remember(&mut last, &job("rimewell", "rw"), "rw-1", 2);
    remember(&mut last, &job("hullfall", "hf"), "hf-1", 2);
    remember(&mut last, &job("rimewell", "rw"), "rw-2", 2);
    remember(&mut last, &job("rimewell", "rw"), "rw-3", 2);
    let names = |l: &[Rerun]| l.iter().map(|r| r.stem.clone()).collect::<Vec<_>>();
    assert_eq!(names(&last), ["hf-1", "rw-2", "rw-3"], "an agent keeps its last two; another agent's stay");
    remember(&mut last, &job("rimewell", "rw"), "rw-2", 2);
    assert_eq!(names(&last), ["hf-1", "rw-3", "rw-2"], "the same job again is one entry, the newest");

    let changed = |files: &[&str]| files.iter().map(|f| scope::of(f)).collect::<Vec<_>>();
    assert_eq!(reruns_for(&last, &changed(&["maps/rimewell/dressing.ron"])), ["rw-3", "rw-2"]);
    assert_eq!(reruns_for(&last, &changed(&["data/new_maps/hullfall.ron"])), ["hf-1"]);
    assert_eq!(reruns_for(&last, &changed(&["data/maps/hullfall/comments.ron"])), ["hf-1"]);
    assert_eq!(reruns_for(&last, &changed(&["data/new_maps/opaline.ron"])), Vec::<String>::new());
    assert_eq!(reruns_for(&last, &changed(&["data/kit/yard.ron"])).len(), 3, "the kit is everyone's");
    assert_eq!(reruns_for(&last, &changed(&["data/lighting.ron"])).len(), 3);
    assert!(reruns_for(&last, &[]).is_empty());
}

#[test]
fn an_agents_pictures_go_into_its_own_folder_and_serve_needs_no_folder() {
    use super::job::agent_folder;
    assert_eq!(agent_folder(Some("Rimewell Art/2")), Some("rimewell_art_2".to_string()));
    assert_eq!(agent_folder(Some("  ")), None);
    assert_eq!(agent_folder(None), None);
    assert_eq!(parse_args(&["--capture-serve".to_string()]), Ok(Mode::Serve { folder: "".into() }), "the settings' folder");
    let s = CaptureSettings::load();
    assert!(!s.serve.folder.is_empty() && s.serve.reruns_per_agent >= 1 && s.serve.same_map_streak >= 1);
    let job = Job { map: "RimeWell".into(), ..Job::default() };
    assert_eq!(job.level_key(), "rimewell");
}
