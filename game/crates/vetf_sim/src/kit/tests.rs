use super::catalog::{Catalog, Collision, Kind};
use super::check::{KitReport, check_placed};
use super::piece::{KitPiece, export, place, solid_id};
use super::*;
use crate::build_mode::blockout::{BlockoutPiece, BlockoutShape, export_piece};
use crate::build_mode::{BuilderData, EditCommand, EditSession, EditableItem, Placements, layer};

const KIT: &str = include_str!("../../../../assets/data/kit/kit.ron");

/// A small catalog of its own, so these tests do not move with the real one.
const GROUP: &str = r#"(pieces: [
    (id: "barrier", name: "Barrier", group: "yard", size: (default: (3.0, 0.6, 0.9), min: (1.0, 0.3, 0.3), max: (9.0, 2.0, 2.0)),
     settings: [
        (key: "tail", kind: Num(default: 0.6, min: 0.0, max: 1.0, step: 0.05)),
        (key: "facets", kind: Int(default: 7, min: 4, max: 14)),
        (key: "snow", kind: Bool(default: false)),
        (key: "paint", kind: Paint(default: "concrete")),
        (key: "wind", kind: Choice(default: "map", of: ["map", "own"])),
        (key: "mark", kind: Text(default: "", max_len: 8)),
        (key: "lean", kind: Range(default: (0.0, 2.0), min: 0.0, max: 10.0)),
        (key: "openings", kind: List(max: 4)),
     ],
     parts: [(name: "body", phys: "concrete")], budget_tris: 100, aliases: ["old_barrier"]),
    (id: "tree", name: "Tree", group: "nature", size: (default: (5.0, 5.0, 7.0), min: (2.0, 2.0, 3.0), max: (9.0, 9.0, 14.0)),
     collision: Trunk(radius_m: 0.3), parts: [(name: "trunk", phys: "wood_thick")], budget_tris: 400),
    (id: "bunting", name: "Bunting", group: "lines", size: (default: (4.0, 0.1, 0.4), min: (1.0, 0.05, 0.1), max: (20.0, 3.0, 3.0)),
     collision: None, budget_tris: 60),
])"#;

fn catalog() -> Catalog {
    Catalog::parse(KIT, &[("test.ron".into(), GROUP.into())]).unwrap()
}

fn flat(_: f64, _: f64) -> Option<f64> {
    Some(0.0)
}

#[test]
fn settings_round_trip_through_ron_for_every_kind() {
    let text = r#"{ "tail": 0.8, "facets": 9, "snow": true, "paint": "snow_blue", "wind": "own", "mark": "K-7",
        "lean": (1.0, 3.5), "openings": [("s", 2.9, 0, "window", true), ("w", 8.6, 0, "door", false)] }"#;
    let s: Settings = ron::from_str(text).unwrap();
    assert_eq!(s.num("tail"), 0.8);
    assert_eq!(s.int("facets"), 9);
    assert!(s.flag("snow"));
    assert_eq!((s.text("paint"), s.text("wind"), s.text("mark")), ("snow_blue", "own", "K-7"));
    assert_eq!(s.range("lean"), (1.0, 3.5));
    assert_eq!(s.list("openings").len(), 2);
    let Value::List(first) = &s.list("openings")[0] else { panic!() };
    assert_eq!(first[0], Value::Text("s".into()));
    assert_eq!(first[4], Value::Bool(true));
    // RON -> Settings -> RON -> Settings is the same thing, and so is a trip through JSON (the proposals' digests)
    let again: Settings = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
    assert_eq!(again, s);
    let json: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(json, s);
    // a key that is not there reads as nothing, and is noted
    let _ = take_missing();
    assert_eq!((s.num("nope"), s.text("nope"), s.flag("nope")), (0.0, "", false));
    assert_eq!(take_missing(), vec!["nope".to_string(); 3]);
}

#[test]
fn the_catalog_is_valid_and_bad_schemas_are_refused() {
    let c = Catalog::embedded();
    c.validate().unwrap();
    for p in c.pieces.values() {
        for s in &p.settings {
            assert_eq!(s.kind.problem(&s.kind.default_value()), None, "{} {}", p.id, s.key);
        }
        assert!(p.collision == Collision::None || !p.parts.is_empty(), "{} has a material", p.id);
    }
    let c = catalog();
    assert_eq!(c.get("old_barrier").map(|p| p.id.as_str()), Some("barrier"), "an alias finds its piece");
    let parse = |group: &str| Catalog::parse(KIT, &[("t.ron".into(), group.into())]);
    let piece = |extra: &str| {
        format!(
            r#"(pieces: [(id: "x", name: "X", group: "g", size: (default: (1.0, 1.0, 1.0), min: (0.5, 0.5, 0.5),
            max: (2.0, 2.0, 2.0)), budget_tris: 10, {extra})])"#
        )
    };
    assert!(parse(&piece(r#"parts: [(name: "body", phys: "concrete")]"#)).is_ok());
    // a default outside its range, a choice that is not offered
    let e = parse(&piece(
        r#"parts: [(name: "b", phys: "concrete")], settings: [(key: "a", kind: Num(default: 2.0, min: 0.0, max: 1.0))]"#,
    ));
    assert!(e.unwrap_err().contains("default"));
    let e = parse(&piece(
        r#"parts: [(name: "b", phys: "concrete")], settings: [(key: "a", kind: Choice(default: "z", of: ["x"]))]"#,
    ));
    assert!(e.is_err());
    // a material per part (DIRECTION_LOG 65): none at all, or one penetration.ron does not have
    assert!(parse(&piece("collision: Box")).unwrap_err().contains("material"));
    assert!(parse(&piece(r#"parts: [(name: "pane", phys: "perspex")]"#)).unwrap_err().contains("no material"));
    assert!(parse(&piece("collision: None")).is_ok(), "art only needs none");
    // the same id twice; a size whose default is outside its limits
    let twice = format!(
        "(pieces: [{0}, {0}])",
        r#"(id: "x", name: "X", group: "g", size: (default: (1.0, 1.0, 1.0),
        min: (0.5, 0.5, 0.5), max: (2.0, 2.0, 2.0)), budget_tris: 1, collision: None)"#
    );
    assert!(parse(&twice).unwrap_err().contains("twice"));
    assert!(parse(&piece("collision: None").replace("default: (1.0, 1.0, 1.0)", "default: (3.0, 1.0, 1.0)")).is_err());
}

#[test]
fn a_piece_is_placed_with_complete_settings_and_bad_values_fall_back() {
    let c = catalog();
    let mut p = KitPiece::new("b1", "barrier", [10.0, 20.0, 0.0]);
    p.settings = ron::from_str(r#"{ "tail": 0.9, "facets": 99, "nope": 1 }"#).unwrap();
    p.dimensions_m = Some([30.0, 0.6, 0.9]);
    let (placed, problems) = place(&[p.clone()], 7, &c, &flat);
    let codes: Vec<&str> = problems.iter().map(|x| x.code).collect();
    assert_eq!(codes, ["setting_range", "setting_unknown", "size_range"]);
    let s = &placed[0].settings;
    assert_eq!((s.num("tail"), s.int("facets")), (0.9, 7), "the bad value fell back to the default");
    assert_eq!(s.0.len(), c.get("barrier").unwrap().settings.len(), "every key of the schema is there");
    // the seed: from the map's seed and the id, the same every time; an own seed stays
    assert_eq!(placed[0].seed, place(&[p.clone()], 7, &c, &flat).0[0].seed);
    assert_ne!(placed[0].seed, place(&[p.clone()], 8, &c, &flat).0[0].seed);
    p.seed = Some(5);
    assert_eq!(place(&[p], 8, &c, &flat).0[0].seed, 5);
    // an unknown id: its fallback (whose settings it need not match), else the request box
    let mut q = KitPiece::new("q", "snow_fence", [0.0; 3]);
    q.settings = ron::from_str(r#"{ "slats": 9 }"#).unwrap();
    let (placed, problems) = place(&[q.clone()], 0, &c, &flat);
    assert_eq!((placed[0].drawn.as_deref(), problems[0].code), (None, "unknown_kit"));
    assert_eq!(placed[0].size, [2.0, 2.0, 2.0], "kit.ron's request size");
    q.fallback = Some("barrier".into());
    let (placed, problems) = place(&[q], 0, &c, &flat);
    assert_eq!(placed[0].drawn.as_deref(), Some("barrier"));
    assert_eq!(problems.iter().map(|x| x.code).collect::<Vec<_>>(), ["unknown_kit_fallback"]);
    let mut r = KitPiece::new("r", "barrier", [0.0; 3]);
    r.fallback = Some("tree".into());
    assert_eq!(place(&[r], 0, &c, &flat).1[0].code, "fallback_unused");
}

#[test]
fn a_box_pieces_collision_is_the_blockout_box() {
    let c = catalog();
    let mut p = KitPiece::new("b1", "barrier", [10.0, 20.0, 1.0]);
    p.dimensions_m = Some([4.0, 0.75, 1.25]);
    p.yaw_deg = 30.0;
    p.tilt_deg = Some([5.0, -3.0]);
    let (placed, _) = place(&[p.clone()], 0, &c, &flat);
    let solids = export(&placed[0], &c, &Env::default(), "m", [0.0; 3]).unwrap();
    let mut b = BlockoutPiece::new("b1", BlockoutShape::Box, p.position, [4.0, 0.75, 1.25]);
    b.yaw_deg = 30.0;
    b.tilt_deg = Some([5.0, -3.0]);
    let blockout = export_piece(&b, [0.0; 3], &BuilderData::embedded()).unwrap();
    assert_eq!(solids.len(), 1);
    assert_eq!(solids[0].volume.vertices, blockout.collision[0].vertices);
    assert_eq!(solids[0].volume.planes, blockout.collision[0].planes);
    // its part's material, and its stable id
    assert_eq!((solids[0].volume.phys.as_str(), solids[0].id.as_str()), ("concrete", "m/b1/0"));
    assert_eq!(solid_id("m", "b1", 2, 3), "m/b1/2/3");
    // a trunk is a thin prism at the pivot; art only and `collides: false` are nothing
    let (placed, _) =
        place(&[KitPiece::new("t", "tree", [0.0; 3]), KitPiece::new("u", "bunting", [0.0; 3])], 0, &c, &flat);
    let trunk = export(&placed[0], &c, &Env::default(), "m", [0.0; 3]).unwrap();
    assert_eq!(trunk[0].volume.phys, "wood_thick");
    let w = trunk[0].volume.aabb.max[0] - trunk[0].volume.aabb.min[0];
    assert!(w <= 0.61 && w > 0.5, "{w}");
    assert!(export(&placed[1], &c, &Env::default(), "m", [0.0; 3]).unwrap().is_empty());
    p.collides = false;
    assert!(export(&place(&[p], 0, &c, &flat).0[0], &c, &Env::default(), "m", [0.0; 3]).unwrap().is_empty());
}

#[test]
fn schema_1_documents_load_unchanged_and_kit_fields_need_schema_2() {
    let old = r#"(schema: 1, map_id: "m", blockouts: [(id: "a", shape: "box", position: [1, 2, 0], dimensions_m: [2, 2, 1])])"#;
    let doc = Placements::from_ron(old).unwrap();
    assert!(!doc.uses_kit());
    let text = doc.to_ron().unwrap();
    for field in ["pieces", "paths", "areas", "seed"] {
        assert!(!text.contains(field), "a schema 1 document is saved without {field}");
    }
    assert_eq!(Placements::from_ron(&text).unwrap(), doc);
    // every layer file in the repository still loads
    let maps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps");
    let mut n = 0;
    for dir in std::fs::read_dir(&maps).unwrap().flatten() {
        for name in ["placements.ron", "placements.proposal.ron", "placements.editor.ron", "dressing.ron"] {
            let f = dir.path().join(name);
            if f.is_file() {
                Placements::load(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
                n += 1;
            }
        }
    }
    assert!(n > 0);
    let kit = r#"(schema: 1, map_id: "m", pieces: [(id: "p", kit: "barrier", position: [1, 2, 0])])"#;
    assert!(Placements::from_ron(kit).unwrap_err().to_string().contains("schema: 2"));
    let new = r#"(schema: 2, map_id: "m", seed: 4107,
        pieces: [(id: "p", kit: "barrier", position: [1, 2, 0], on_ground: true, settings: { "tail": 0.8 })],
        paths: [(id: "road", points: [[0, 0, 0], [10, 0, 0]], width_m: 4.0, tags: ["route"])],
        areas: [(id: "yard", outline: [[0, 0], [5, 0], [5, 5]])])"#;
    let doc = Placements::from_ron(new).unwrap();
    assert_eq!(Placements::from_ron(&doc.to_ron().unwrap()).unwrap(), doc);
    // ids are unique across every kind of item
    let clash = new.replace(
        "paths:",
        r#"blockouts: [(id: "p", shape: "box", position: [0, 0, 0], dimensions_m: [1, 1, 1])], paths:"#,
    );
    assert!(Placements::from_ron(&clash).is_err());
}

#[test]
fn a_kit_piece_moves_turns_sizes_and_undoes_like_a_blockout() {
    let mut s = EditSession::new(Placements::empty("m")).unwrap();
    s.apply(EditCommand::Add(EditableItem::Kit(KitPiece::new("p", "barrier", [1.0, 2.0, 0.0])))).unwrap();
    assert_eq!(s.document().schema, 2);
    s.apply(EditCommand::Move { id: "p".into(), position: [5.0, 6.0, 0.0] }).unwrap();
    s.apply(EditCommand::Rotate { id: "p".into(), yaw_deg: 45.0, tilt_deg: None }).unwrap();
    s.apply(EditCommand::Resize { id: "p".into(), dimensions_m: [4.0, 1.0, 1.0] }).unwrap();
    let mut set = s.document().pieces[0].clone();
    set.settings.0.insert("tail".into(), Value::Num(0.2));
    s.apply(EditCommand::Replace(EditableItem::Kit(set))).unwrap();
    let p = &s.document().pieces[0];
    assert_eq!((p.position, p.yaw_deg, p.dimensions_m), ([5.0, 6.0, 0.0], 45.0, Some([4.0, 1.0, 1.0])));
    assert_eq!(p.settings.num("tail"), 0.2);
    assert!(s.undo() && s.undo() && s.undo() && s.undo());
    assert_eq!(s.document().pieces[0].position, [1.0, 2.0, 0.0]);
    // a proposal that changes a setting is a change of that piece
    let mut proposal = s.document().clone();
    proposal.pieces[0].settings.0.insert("snow".into(), Value::Bool(true));
    s.set_proposal(proposal).unwrap();
    assert_eq!(s.proposals().unwrap().len(), 1);
    s.accept("p").unwrap();
    assert!(s.document().pieces[0].settings.flag("snow"));
}

fn temp_assets(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("vetf_kit_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("maps/testmap/dressing")).unwrap();
    std::fs::create_dir_all(dir.join("data/kit")).unwrap();
    std::fs::write(dir.join("data/kit/kit.ron"), KIT).unwrap();
    std::fs::write(dir.join("data/kit/test.ron"), GROUP).unwrap();
    dir
}

#[test]
fn the_base_layer_is_the_dressing_files_merged_in_name_order() {
    let root = temp_assets("base");
    let map = root.join("maps/testmap");
    assert_eq!(layer::load_base(&root, "testmap").unwrap(), None, "no files: no base layer");
    std::fs::write(
        map.join("dressing.ron"),
        r#"(schema: 2, map_id: "testmap", seed: 3, pieces: [(id: "a", kit: "barrier", position: [1, 1, 0])])"#,
    )
    .unwrap();
    std::fs::write(
        map.join("dressing/b_north.ron"),
        r#"(schema: 2, map_id: "testmap", pieces: [(id: "n", kit: "tree", position: [9, 9, 0])])"#,
    )
    .unwrap();
    std::fs::write(
        map.join("dressing/a_south.ron"),
        r#"(schema: 2, map_id: "testmap", pieces: [(id: "s", kit: "tree", position: [5, 5, 0])])"#,
    )
    .unwrap();
    let doc = layer::load_base(&root, "testmap").unwrap().unwrap();
    assert_eq!(doc.pieces.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["a", "s", "n"]);
    assert_eq!(doc.seed, 3);
    // the kit pieces collide in a level, each solid with its material and its stable id
    let mut level = crate::level::Level::default();
    level.world.push(crate::movement::collision::Brush::cuboid(
        glam::Vec3::new(-50.0, -1.0, -50.0),
        glam::Vec3::new(50.0, 0.5, 50.0),
        crate::movement::collision::BrushKind::Solid,
    ));
    let mut doc2 = doc.clone();
    doc2.pieces[0].on_ground = true;
    let applied = layer::apply_to_level(&mut level, &doc2, &BuilderData::embedded(), &root).unwrap();
    assert_eq!(applied.kit.len(), 3);
    assert!(
        (applied.kit[0].pivot()[2] - 0.5).abs() < 0.01,
        "dropped onto the ground (the floor's top is design z 0.5)"
    );
    assert_eq!(
        applied.kit_solids.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["testmap/a/0", "testmap/s/0", "testmap/n/0"]
    );
    let b = &level.world.brushes[applied.kit_solids[0].brush];
    assert_eq!(b.phys, crate::penetration::Phys::from_id("concrete"));
    assert!((b.min.y - 0.5).abs() < 0.01 && (b.max.y - 1.4).abs() < 0.01, "{:?} {:?}", b.min, b.max);
    assert_eq!(level.world.brushes[applied.kit_solids[1].brush].phys, crate::penetration::Phys::from_id("wood_thick"));
    // a player is stopped by it: the barrier is at design (1, 1), Bevy (1, y, -1)
    assert!(level.world.solid_at(glam::Vec3::new(1.0, 0.9, -1.0)));
    // the same id in two files is an error that names it
    std::fs::write(
        map.join("dressing/c.ron"),
        r#"(schema: 2, map_id: "testmap", pieces: [(id: "a", kit: "tree", position: [0, 0, 0])])"#,
    )
    .unwrap();
    assert!(layer::load_base(&root, "testmap").unwrap_err().to_string().contains("duplicate"));
    let report = check::check_map(&root, "testmap").unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "duplicate_id" && d.item_id.as_deref() == Some("a")));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_check_finds_fake_cover_blocked_routes_and_missing_materials() {
    let c = catalog();
    let mut doc = Placements::empty("m");
    doc.schema = 2;
    doc.paths.push(crate::build_mode::MapPath {
        id: "road".into(),
        points: vec![[0.0, 0.0, 0.0], [40.0, 0.0, 0.0]],
        width_m: 4.0,
        tags: vec!["route".into()],
    });
    let mut on_road = KitPiece::new("on_road", "barrier", [20.0, 1.0, 0.0]);
    on_road.yaw_deg = 90.0;
    let beside = KitPiece::new("beside", "barrier", [20.0, 9.0, 0.0]);
    // art only: low bunting is fine, a tall one is fake cover, a tall one overhead is fine again
    let low = KitPiece::new("low", "bunting", [0.0, 30.0, 0.0]);
    let mut tall = KitPiece::new("tall", "bunting", [0.0, 34.0, 0.0]);
    tall.dimensions_m = Some([4.0, 1.0, 1.5]);
    let mut high = tall.clone();
    (high.id, high.position) = ("high".into(), [0.0, 38.0, 3.0]);
    // a colliding piece switched off is art only too
    let mut ghost = KitPiece::new("ghost", "barrier", [0.0, 42.0, 0.0]);
    ghost.collides = false;
    doc.pieces = vec![on_road, beside, low, tall, high, ghost];
    let (placed, problems) = place(&doc.pieces, 0, &c, &flat);
    assert!(problems.is_empty(), "{problems:?}");
    let mut report = KitReport { ok: true, ..Default::default() };
    check_placed(&mut report, &doc, &placed, &c, &flat);
    let found: Vec<(&str, &str)> =
        report.diagnostics.iter().map(|d| (d.code.as_str(), d.item_id.as_deref().unwrap_or(""))).collect();
    assert_eq!(found, [("route_blocked", "on_road"), ("fake_cover", "tall"), ("fake_cover", "ghost")]);
    assert!(report.diagnostics.iter().all(|d| d.severity == "error"), "fake cover is an error for everyone");
    assert_eq!(report.tris, 100 * 3 + 60 * 3);
    assert_eq!(report.chunks.len(), 1);
    // a catalog whose part has no material does not load, and the check says so
    let root = temp_assets("nomat");
    std::fs::write(root.join("data/kit/test.ron"), GROUP.replace(r#"phys: "wood_thick""#, r#"phys: """#)).unwrap();
    let report = check::check_map(&root, "testmap").unwrap();
    assert_eq!(report.diagnostics[0].code, "invalid_catalog");
    assert!(report.diagnostics[0].message.contains("no material") && !report.ok);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn list_kinds_and_ranges_are_checked() {
    let k = Kind::Range { default: (0.0, 1.0), min: 0.0, max: 5.0 };
    assert!(k.problem(&Value::List(vec![Value::Num(1.0), Value::Num(6.0)])).is_some());
    assert!(k.problem(&Value::List(vec![Value::Num(3.0), Value::Num(2.0)])).is_some());
    assert!(k.problem(&Value::List(vec![Value::Num(2.0), Value::Num(3.0)])).is_none());
    assert!(Kind::List { max: 1 }.problem(&Value::List(vec![Value::Num(1.0), Value::Num(2.0)])).is_some());
    assert!(Kind::Int { default: 1, min: 0, max: 4 }.problem(&Value::Num(1.5)).is_some());
    assert!(Kind::Bool { default: true }.problem(&Value::Num(1.0)).is_some());
}

#[test]
fn the_plan_picture_shows_a_piece_where_it_stands() {
    use crate::kit::plan::plan;
    let c = catalog();
    let mut level = crate::level::Level::default();
    level.world.push(crate::movement::collision::Brush::cuboid(
        glam::Vec3::new(-20.0, -1.0, -20.0),
        glam::Vec3::new(20.0, 0.0, 20.0),
        crate::movement::collision::BrushKind::Solid,
    ));
    let mut p = KitPiece::new("b", "barrier", [10.0, -5.0, 0.0]);
    p.dimensions_m = Some([4.0, 1.0, 1.0]);
    let missing = KitPiece::new("m", "not_made_yet", [-10.0, 8.0, 0.0]);
    let (placed, _) = place(&[p, missing], 1, &c, &|_, _| Some(0.0));
    let img = plan(&level, &placed, [0.0; 3], 256);
    assert_eq!(img.rgba.len(), (img.width * img.height * 4) as usize);
    let at = |x: f64, y: f64| {
        let (i, j) = (((x - img.west_m) / img.m_per_px) as usize, ((img.north_m - y) / img.m_per_px) as usize);
        let k = (j * img.width as usize + i) * 4;
        [img.rgba[k], img.rgba[k + 1], img.rgba[k + 2]]
    };
    assert_eq!(at(10.0, -5.0), [255, 150, 40], "the barrier, orange");
    assert_eq!(at(11.5, -5.0), [255, 150, 40], "along its length");
    assert_ne!(at(10.0, -3.0), [255, 150, 40], "not beside it");
    assert_eq!(at(-10.0, 8.0), [255, 40, 220], "a kit id that is not there yet, magenta");
}
