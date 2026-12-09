//! The placement tools' tests (MAP_KIT.md phase 4): determinism, a snapshot hash per tool, stability under edits,
//! `avoid` over 200 seeds, pins and `except`, the scatter of man-made pieces refused, `cover_within_m`.

use super::geom::{self, P, Shape};
use super::*;
use crate::build_mode::{Placements, layer};
use crate::kit::catalog::{Catalog, Place};
use crate::kit::expand::{Expansion, expand, placed};
use crate::kit::piece::{KitPiece, export, place};
use crate::kit::{check, fnv};
use std::collections::BTreeMap;

const KIT: &str = include_str!("../../../../../assets/data/kit/kit.ron");

/// A catalog of its own, so these tests (and the snapshot hashes) do not move with the real one.
const GROUP: &str = r#"(pieces: [
    (id: "rock", name: "Rock", group: "nature", size: (default: (1.8, 1.4, 1.2), min: (0.5, 0.5, 0.3), max: (6.0, 5.0, 4.0)),
     parts: [(name: "body", phys: "concrete")], budget_tris: 100),
    (id: "drift", name: "Drift", group: "nature", size: (default: (7.0, 3.0, 0.9), min: (2.0, 1.0, 0.3), max: (30.0, 10.0, 3.0)),
     parts: [(name: "body", phys: "concrete")], budget_tris: 100),
    (id: "pine", name: "Pine", group: "nature", size: (default: (4.0, 4.0, 9.0), min: (2.0, 2.0, 3.0), max: (9.0, 9.0, 20.0)),
     collision: Trunk(radius_m: 0.3), parts: [(name: "trunk", phys: "wood_thick")], budget_tris: 140),
    (id: "scrub", name: "Scrub", group: "nature", size: (default: (1.0, 1.0, 0.4), min: (0.3, 0.3, 0.1), max: (3.0, 3.0, 0.5)),
     collision: None, budget_tris: 40),
    (id: "hedge", name: "Hedge", group: "nature", natural: false, size: (default: (3.0, 1.0, 1.3), min: (1.0, 0.5, 0.5), max: (6.0, 2.0, 3.0)),
     parts: [(name: "body", phys: "concrete")], budget_tris: 100),
    (id: "crate", name: "Crate", group: "yard", size: (default: (1.2, 1.2, 1.2), min: (0.5, 0.5, 0.5), max: (3.0, 3.0, 3.0)),
     settings: [(key: "tarp", kind: Bool(default: false))],
     parts: [(name: "body", phys: "wood_thin")], budget_tris: 60),
    (id: "truck", name: "Truck", group: "vehicles", size: (default: (8.0, 2.5, 3.0), min: (4.0, 1.5, 1.5), max: (14.0, 4.0, 5.0)),
     parts: [(name: "body", phys: "metal_heavy")], budget_tris: 900),
    (id: "tent", name: "Tent", group: "camp", size: (default: (3.0, 2.5, 1.8), min: (2.0, 2.0, 1.0), max: (6.0, 5.0, 3.0)),
     parts: [(name: "body", phys: "wood_thin")], budget_tris: 200),
    (id: "fire", name: "Fire", group: "camp", size: (default: (0.8, 0.8, 0.3), min: (0.4, 0.4, 0.1), max: (2.0, 2.0, 0.5)),
     collision: None, budget_tris: 60),
    (id: "boulder_field", name: "Field stone", group: "ground", natural: true, size: (default: (0.6, 0.6, 0.3), min: (0.2, 0.2, 0.1), max: (2.0, 2.0, 0.5)),
     collision: None, budget_tris: 20),
    (id: "lamp", name: "Lamp", group: "lines", size: (default: (0.3, 0.3, 6.0), min: (0.2, 0.2, 3.0), max: (1.0, 1.0, 12.0)),
     settings: [(key: "fallen", kind: Bool(default: false))],
     collision: Trunk(radius_m: 0.15), parts: [(name: "post", phys: "metal_heavy")], budget_tris: 120),
    (id: "fence", name: "Fence", group: "lines", place: Path, size: (default: (3.0, 0.2, 2.0), min: (1.0, 0.05, 0.5), max: (500.0, 1.0, 4.0)),
     parts: [(name: "mesh", phys: "sheet_metal")], budget_tris: 40),
    (id: "poles", name: "Pole line", group: "lines", place: Path, size: (default: (20.0, 0.3, 7.0), min: (1.0, 0.1, 2.0), max: (900.0, 1.0, 12.0)),
     collision: Trunk(radius_m: 0.15), parts: [(name: "pole", phys: "wood_thick")], budget_tris: 60),
    (id: "wire", name: "Wire", group: "lines", place: Path, size: (default: (20.0, 0.1, 0.1), min: (1.0, 0.05, 0.05), max: (900.0, 1.0, 1.0)),
     collision: None, budget_tris: 12),
    (id: "road", name: "Road", group: "ground", place: Path, size: (default: (10.0, 6.0, 0.1), min: (1.0, 1.0, 0.02), max: (2000.0, 30.0, 0.3)),
     collision: None, budget_tris: 30),
    (id: "gravel", name: "Gravel", group: "ground", place: Area, size: (default: (10.0, 10.0, 0.05), min: (1.0, 1.0, 0.01), max: (500.0, 500.0, 0.3)),
     collision: None, budget_tris: 40),
    (id: "pavement", name: "Pavement", group: "ground", place: Area, size: (default: (10.0, 10.0, 0.2), min: (1.0, 1.0, 0.05), max: (500.0, 500.0, 0.5)),
     parts: [(name: "slab", phys: "concrete")], budget_tris: 40),
])"#;

fn catalog() -> Catalog {
    Catalog::parse(KIT, &[("test.ron".into(), GROUP.into())]).unwrap()
}

fn flat(_: f64, _: f64) -> Option<f64> {
    Some(0.0)
}

/// A hillside: up to the east and a little to the north.
fn hill(x: f64, y: f64) -> Option<f64> {
    Some(0.1 * x + 0.02 * y)
}

fn doc(body: &str) -> Placements {
    Placements::from_ron(&format!("(schema: 2, map_id: \"m\", seed: 4107, {body})")).unwrap()
}

fn run(d: &Placements) -> Expansion {
    expand(d, &catalog(), &Tools::embedded(), &flat)
}

fn codes(ex: &Expansion) -> Vec<(&str, &str)> {
    ex.problems.iter().map(|p| (p.code, p.item_id.as_str())).collect()
}

/// The bytes a machine would compare: every piece of the expansion.
fn bytes(ex: &Expansion) -> Vec<u8> {
    serde_json::to_vec(&ex.pieces).unwrap()
}

/// A piece's footprint as the tools see it.
fn foot(c: &Catalog, p: &KitPiece) -> [P; 4] {
    let size = p.dimensions_m.unwrap_or_else(|| default_size(c, &p.kit, p.fallback.as_deref()));
    geom::footprint([p.position[0], p.position[1]], [size[0] / 2.0, size[1] / 2.0], p.yaw_deg)
}

const WORLD: &str = r#"
    env: (wind_from_deg: 160.0, snow_m: 0.3),
    spawns: [(id: "sp_a", position: [40, 40, 0], yaw_deg: 0.0), (id: "sp_b", position: [150, 90, 0], yaw_deg: 0.0)],
    extracts: [(id: "ex_1", position: [100, 20, 0], radius_m: 6.0, name: "Gate")],
    paths: [
        (id: "traverse", points: [[0, 60, 0], [90, 70, 0], [200, 50, 0]], width_m: 9.0, tags: ["route", "road"]),
        (id: "fence_n", points: [[10, 110, 0], [100, 110, 0], [100, 150, 0]], width_m: 0.0),
        (id: "pole_run", points: [[0, 5, 0], [200, 5, 0]], width_m: 0.0, tags: ["utility"]),
    ],
    areas: [
        (id: "open_snow", outline: [[0, 0], [200, 0], [200, 120], [0, 120]], tags: ["open"]),
        (id: "pad", outline: [[60, 80], [90, 80], [90, 100], [75, 100], [75, 90], [60, 90]], tags: ["pad"]),
        (id: "block_4", outline: [[120, 60], [190, 70], [180, 118], [125, 110]], tags: ["planted"]),
    ],
    pieces: [
        (id: "hut", kit: "tent", position: [30, 20, 0], yaw_deg: 30.0),
        (id: "wreck", kit: "truck", position: [140, 30, 0], yaw_deg: 75.0),
    ],
"#;

const SCATTER: &str = r#"(id: "snow_n", tool: "scatter", area: "open_snow", seed: 11,
    pieces: [(kit: "drift", weight: 5, size: ((4, 2, 0.5), (11, 4, 1.4))), (kit: "rock", weight: 2), (kit: "scrub", weight: 1)],
    spacing_m: 5.0, fill: 0.7, falloff: (from: Edge, over_m: 40.0, to: 0.5), mask: (scale_m: 70.0, cut: 0.3),
    yaw: Wind(spread_deg: 20.0),
    avoid: [Routes(3.0), Spawns(8.0), Extracts(10.0), Pieces(1.0), Tags(["pad"], 2.0)])"#;

const ROWS: &str = r#"(id: "block_4_trees", tool: "scatter", area: "block_4", pieces: [(kit: "pine", size: ((3, 3, 7), (5, 5, 12)))],
    pattern: Rows(row_m: 5.0, along_m: 4.0, bearing_deg: 30.0, missing: 0.1, jitter_m: 0.3, stagger: true),
    fill: 1.0, avoid: [Routes(2.0)])"#;

const CLUSTER: &str = r#"(id: "camp", tool: "cluster", at: [50.0, 95.0], yaw_deg: 20.0, seed: 5, purpose: "cold_camp",
    about: "Two tents and a dead fire where the survey crew waited out the storm.",
    centre: (kit: "fire"),
    parts: [(id: "truck", kit: "truck", at: [9.0, 2.0], yaw_deg: 100.0)],
    ring: [(kit: "tent", count: (2, 3), radius_m: (4.0, 6.5), face: Centre),
           (kit: "crate", count: (2, 4), radius_m: (2.5, 7.0)),
           (kit: "boulder_field", count: (3, 5), radius_m: (1.0, 3.0))],
    radius_m: 12.0, avoid: [Routes(2.0), Pieces(0.5)])"#;

const ALONG: &str = r#"(id: "lamps", tool: "along_path", path: "traverse", piece: (kit: "lamp"), every_m: 25.0, offset_m: 6.5,
    sides: Both, stagger: true, jitter_m: 0.4, yaw: Face(Centre), link: (kit: "wire", lift_m: 5.5),
    each: { 3: { "fallen": true } }, avoid: [Pieces(0.5)]),
   (id: "fence", tool: "along_path", path: "fence_n", span: (kit: "fence"), span_m: 3.0, gaps: [(at_m: 42.0, width_m: 6.0)]),
   (id: "poles", tool: "along_path", path: "pole_run", span: (kit: "poles"), span_m: 40.0)"#;

const GRID: &str = r#"(id: "dump", tool: "grid", origin: [150.0, 100.0], yaw_deg: 15.0, cols: 6, rows: 3, pitch_m: (2.4, 3.0),
    piece: (kit: "crate", settings: { "tarp": true }), missing: 0.15, jitter_m: 0.15, yaw_jitter_deg: 6.0, stack: (1, 2),
    purpose: "supply_dump")"#;

const PATCH: &str = r#"(id: "pad_gravel", tool: "patch", area: "pad", piece: (kit: "gravel"))"#;

fn world(rules: &[&str]) -> Placements {
    doc(&format!("{WORLD} rules: [{}],", rules.join(",\n")))
}

#[test]
fn the_tools_data_is_valid_and_a_rule_is_held_to_its_tool() {
    let tools = Tools::embedded();
    for id in ["scatter", "cluster", "along_path", "grid", "patch", "lee_of"] {
        assert!(tools.get(id).is_some(), "{id}");
    }
    assert!(tools.get("scatter").unwrap().natural_only && tools.get("cluster").unwrap().needs_purpose);
    assert_eq!(tools.get("scatter").unwrap().default("spacing_m"), 9.0);
    // every example of the design doc parses, numbers written whole or not
    let d = world(&[SCATTER, ROWS, CLUSTER, ALONG, GRID, PATCH]);
    assert_eq!(d.rules.len(), 8);
    assert_eq!(d.rules[0].avoid.len(), 5);
    assert_eq!(d.rules[2].ring[0].count, Some((2, 3)));
    // and round-trips through the document's own writer
    let again = Placements::from_ron(&d.to_ron().unwrap()).unwrap();
    assert_eq!(again.rules, d.rules);
    // a field of another tool, a number out of range, an unknown tool: the rule is refused and places nothing
    let bad = world(&[
        r#"(id: "a", tool: "grid", origin: [0.0, 0.0], pitch_m: (2.0, 2.0), piece: (kit: "crate"), spacing_m: 3.0)"#,
        r#"(id: "b", tool: "scatter", area: "open_snow", pieces: [(kit: "rock")], fill: 1.5)"#,
        r#"(id: "c", tool: "facade_street", path: "traverse")"#,
        r#"(id: "d", tool: "scatter", area: "nowhere", pieces: [(kit: "rock")])"#,
    ]);
    let ex = run(&bad);
    assert_eq!(
        codes(&ex),
        [("rule_invalid", "a"), ("rule_invalid", "b"), ("unknown_tool", "c"), ("rule_no_target", "d")]
    );
    assert_eq!(ex.pieces.len(), 2, "only the document's own pieces");
    assert!(ex.problems[0].message.contains("spacing_m") && ex.problems[1].message.contains("fill"));
    // what a document itself refuses: a rule id with #, the same id twice, a rule in a schema 1 file
    let dup = format!("{WORLD} rules: [{PATCH}, {PATCH}],");
    assert!(
        Placements::from_ron(&format!("(schema: 2, map_id: \"m\", {dup})"))
            .unwrap_err()
            .to_string()
            .contains("Duplicate rule")
    );
    assert!(Placements::from_ron(r#"(schema: 2, map_id: "m", rules: [(id: "a#b", tool: "grid")])"#).is_err());
    assert!(Placements::from_ron(r#"(schema: 1, map_id: "m", rules: [(id: "a", tool: "grid")])"#).is_err());
    assert!(Placements::from_ron(r#"(schema: 2, map_id: "m", rules: [(id: "a", tool: "grid", bogus: 1)])"#).is_err());
}

#[test]
fn an_expansion_is_the_same_bytes_on_repeat_and_across_threads() {
    let d = world(&[SCATTER, ROWS, CLUSTER, ALONG, GRID, PATCH]);
    let first = bytes(&expand(&d, &catalog(), &Tools::embedded(), &hill));
    assert!(first.len() > 10_000, "a real document: {} bytes", first.len());
    for _ in 0..3 {
        assert_eq!(bytes(&expand(&d, &catalog(), &Tools::embedded(), &hill)), first);
    }
    let threads: Vec<_> = (0..6)
        .map(|_| {
            let d = d.clone();
            std::thread::spawn(move || bytes(&expand(&d, &catalog(), &Tools::embedded(), &hill)))
        })
        .collect();
    for t in threads {
        assert_eq!(t.join().unwrap(), first);
    }
    // through the file and back, and placed: the same pieces, the same solids
    let again = Placements::from_ron(&d.to_ron().unwrap()).unwrap();
    assert_eq!(bytes(&expand(&again, &catalog(), &Tools::embedded(), &hill)), first);
    let (a, _, _) = placed(&d, &catalog(), &Tools::embedded(), &hill);
    let (b, _, _) = placed(&again, &catalog(), &Tools::embedded(), &hill);
    assert_eq!(a, b);
    // ids are unique and say their rule; another map seed is another scatter
    let ex = expand(&d, &catalog(), &Tools::embedded(), &hill);
    let mut ids: Vec<&str> = ex.pieces.iter().map(|p| p.id.as_str()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), ex.pieces.len());
    assert_eq!(crate::kit::expand::rule_of("snow_n#3_4"), Some("snow_n"));
    let mut other = d.clone();
    other.seed += 1;
    assert_ne!(bytes(&expand(&other, &catalog(), &Tools::embedded(), &hill)), first);
}

/// The hash of each tool's expansion of a fixed document. A change here means maps would look different: if it is
/// meant, bump `kit.ron` `rules_version` and write the new hashes down (the failure prints them).
#[test]
fn snapshots() {
    assert_eq!(catalog().kit.rules_version, 1, "rules_version and these hashes move together");
    let cases: [(&str, &[&str], u64, usize); 6] = [
        ("scatter", &[SCATTER], 0xf97b_7ead_acb0_8c89, 75),
        ("scatter rows", &[ROWS], 0x2de9_9359_a122_102b, 127),
        ("cluster", &[CLUSTER], 0x4ff7_27ab_6012_3353, 12),
        ("along_path", &[ALONG], 0xa7ef_03a8_53b0_7eed, 35),
        ("grid", &[GRID], 0x2313_e4c6_ccec_2b40, 20),
        ("patch", &[PATCH], 0xe773_d573_871e_9b7b, 1),
    ];
    let mut got = Vec::new();
    for (name, rules, _, _) in cases {
        let ex = expand(&world(rules), &catalog(), &Tools::embedded(), &hill);
        assert!(ex.problems.is_empty(), "{name}: {:?}", ex.problems);
        got.push((name, fnv(&bytes(&ex), 9), ex.pieces.len() - 2));
    }
    let want: Vec<(&str, u64, usize)> = cases.iter().map(|c| (c.0, c.2, c.3)).collect();
    assert_eq!(
        got, want,
        "a placement tool's result changed: bump kit.ron `rules_version` and update these hashes\n{got:#x?}"
    );
}

#[test]
fn shrinking_an_area_or_the_fill_moves_no_surviving_piece() {
    let by_id = |ex: &Expansion| -> BTreeMap<String, KitPiece> {
        ex.pieces.iter().filter(|p| p.id.contains('#')).map(|p| (p.id.clone(), p.clone())).collect()
    };
    for rule in [SCATTER, ROWS] {
        let big = world(&[rule]);
        let all = by_id(&run(&big));
        assert!(all.len() > 40, "{}", all.len());
        // the same area with its east third cut off and a corner notched out
        let mut small = big.clone();
        for a in &mut small.areas {
            if a.id == "open_snow" {
                a.outline = vec![[0.0, 0.0], [130.0, 0.0], [130.0, 120.0], [30.0, 120.0], [30.0, 90.0], [0.0, 90.0]];
            }
            if a.id == "block_4" {
                a.outline = vec![[120.0, 60.0], [160.0, 66.0], [155.0, 112.0], [125.0, 110.0]];
            }
        }
        let fewer = by_id(&run(&small));
        assert!(!fewer.is_empty() && fewer.len() < all.len(), "{} of {}", fewer.len(), all.len());
        for (id, p) in &fewer {
            assert_eq!(all.get(id), Some(p), "{id} moved or changed when the area shrank");
        }
        // a lower fill, a wider clearance: fewer pieces, none moved
        let mut thin = big.clone();
        thin.rules[0].fill = Some(0.2);
        thin.rules[0].avoid.push(Avoid::Kits(vec!["tent".into()], 25.0));
        let thinned = by_id(&run(&thin));
        assert!(!thinned.is_empty() && thinned.len() < all.len());
        for (id, p) in &thinned {
            assert_eq!(all.get(id), Some(p), "{id} moved or changed when the fill dropped");
        }
        // a bigger area: the old pieces stay as they are
        let mut grown = big.clone();
        grown.areas[0].outline = vec![[-40.0, -30.0], [200.0, -30.0], [200.0, 120.0], [-40.0, 120.0]];
        if rule == SCATTER {
            // (its thinning toward the edge follows the edge, so compare without it)
            let mut plain = big.clone();
            plain.rules[0].falloff = None;
            grown.rules[0].falloff = None;
            let (was, now) = (by_id(&run(&plain)), by_id(&run(&grown)));
            assert!(now.len() > was.len());
            for (id, p) in &was {
                assert_eq!(now.get(id), Some(p), "{id} moved or changed when the area grew");
            }
        }
    }
}

#[test]
fn avoid_distances_hold_for_200_seeds() {
    let c = catalog();
    let tools = Tools::embedded();
    let base = world(&[SCATTER, CLUSTER, ALONG, GRID]);
    let line = |id: &str| -> (Vec<P>, f64) {
        let p = base.paths.iter().find(|p| p.id == id).unwrap();
        (p.points.iter().map(|q| [q[0], q[1]]).collect(), p.width_m / 2.0)
    };
    let (route, route_half) = line("traverse");
    let pad = base.areas.iter().find(|a| a.id == "pad").unwrap().outline.clone();
    let explicit: Vec<[P; 4]> = base.pieces.iter().map(|p| foot(&c, p)).collect();
    // an independent measure: the nearest of many points of the footprint to the thing
    let samples = |f: &[P; 4]| -> Vec<P> {
        let mut out = Vec::new();
        for i in 0..=8 {
            for j in 0..=8 {
                let (u, v) = (i as f64 / 8.0, j as f64 / 8.0);
                let a = geom::add(geom::scale(f[0], 1.0 - u), geom::scale(f[1], u));
                let b = geom::add(geom::scale(f[3], 1.0 - u), geom::scale(f[2], u));
                out.push(geom::add(geom::scale(a, 1.0 - v), geom::scale(b, v)));
            }
        }
        out
    };
    let near = |f: &[P; 4], to: &dyn Fn(P) -> f64| samples(f).into_iter().map(to).fold(f64::INFINITY, f64::min);
    let slack = 0.005; // pieces are written to the millimetre
    let mut checked = 0usize;
    for seed in 0..200u32 {
        let mut d = base.clone();
        d.seed = 9000 + seed * 7;
        d.rules[0].seed = seed;
        let ex = expand(&d, &c, &tools, &flat);
        // every rule's pieces by the rule, in file order: later rules also keep off earlier ones
        let of = |rule: &str| -> Vec<&KitPiece> {
            ex.pieces.iter().filter(|p| p.id.starts_with(&format!("{rule}#")) && p.points.is_empty()).collect()
        };
        let scatter = of("snow_n");
        assert!(scatter.len() > 20, "seed {seed}: {}", scatter.len());
        for p in &scatter {
            let f = foot(&c, p);
            // Routes(3.0): the route is 9 m wide
            let d_route = near(&f, &|q| geom::dist_point_line(q, &route, false) - route_half);
            assert!(d_route >= 3.0 - slack, "seed {seed} {}: {d_route} m from the route", p.id);
            assert!(Shape::Line(route.clone(), route_half).clearance(&f) >= 3.0 - slack);
            // Spawns(8.0), Extracts(10.0) from the zone's edge (its radius is 6)
            for s in &d.spawns {
                let d_spawn = near(&f, &|q| geom::dist(q, [s.position[0], s.position[1]]));
                assert!(d_spawn >= 8.0 - slack, "seed {seed} {}: {d_spawn} m from {}", p.id, s.id);
            }
            let d_extract = near(&f, &|q| geom::dist(q, [100.0, 20.0]) - 6.0);
            assert!(d_extract >= 10.0 - slack, "seed {seed} {}: {d_extract} m from the extract", p.id);
            // Tags(["pad"], 2.0): not in the pad, nor within 2 m of its edge
            let d_pad =
                near(&f, &|q| if geom::in_polygon(q, &pad) { 0.0 } else { geom::dist_point_line(q, &pad, true) });
            assert!(d_pad >= 2.0 - slack, "seed {seed} {}: {d_pad} m from the pad", p.id);
            // Pieces(1.0): the document's own pieces
            for e in &explicit {
                let gap = Shape::Fill(e.to_vec()).clearance(&f);
                assert!(gap >= 1.0 - slack, "seed {seed} {}: {gap} m from a placed piece", p.id);
                let rough = near(&f, &|q| if geom::in_polygon(q, e) { 0.0 } else { geom::dist_point_line(q, e, true) });
                assert!(rough >= 1.0 - slack);
            }
            checked += 1;
        }
        // the camp's ring: off the route by 2 m, 0.5 m from everything placed before it (the scatter too), and
        // 0.3 m (gap_m) from the camp's own members
        let before_camp: Vec<[P; 4]> = explicit.iter().copied().chain(scatter.iter().map(|p| foot(&c, p))).collect();
        let camp = of("camp");
        let ring: Vec<&&KitPiece> = camp.iter().filter(|p| p.id.contains("#r")).collect();
        for p in &ring {
            let f = foot(&c, p);
            assert!(Shape::Line(route.clone(), route_half).clearance(&f) >= 2.0 - slack, "seed {seed} {}", p.id);
            for e in &before_camp {
                assert!(Shape::Fill(e.to_vec()).clearance(&f) >= 0.5 - slack, "seed {seed} {}", p.id);
            }
            for other in camp.iter().filter(|o| o.id != p.id) {
                let gap = Shape::Fill(foot(&c, other).to_vec()).clearance(&f);
                assert!(gap >= 0.3 - slack, "seed {seed}: {} is {gap} m from {}", p.id, other.id);
            }
            // inside the place's reach
            assert!(geom::dist([p.position[0], p.position[1]], [50.0, 95.0]) <= 7.0 + slack);
            checked += 1;
        }
        // the lamps: Pieces(0.5) of everything before them
        let before_lamps: Vec<[P; 4]> = before_camp.iter().copied().chain(camp.iter().map(|p| foot(&c, p))).collect();
        for p in of("lamps") {
            let f = foot(&c, p);
            for e in &before_lamps {
                assert!(Shape::Fill(e.to_vec()).clearance(&f) >= 0.5 - slack, "seed {seed} {}", p.id);
            }
            checked += 1;
        }
    }
    assert!(checked > 200 * 30, "{checked} pieces measured");
}

#[test]
fn an_explicit_piece_beats_an_expanded_one_and_except_drops_one() {
    let plain = world(&[SCATTER, CLUSTER]);
    let ex = run(&plain);
    let report = &ex.rules[0];
    assert_eq!((report.pinned, report.excepted), (0, 0));
    let (first, second, third) = (report.ids[0].clone(), report.ids[1].clone(), report.ids[2].clone());
    let was = ex.pieces.iter().find(|p| p.id == first).unwrap().clone();
    // pin the first where the author wants it, as another piece; drop the second
    let mut d = plain.clone();
    let mut pin = KitPiece::new(first.clone(), "rock", [was.position[0] + 0.7, was.position[1], 0.0]);
    pin.yaw_deg = 12.0;
    d.pieces.push(pin.clone());
    d.rules[0].except = vec![second.clone(), "snow_n#999_999".into()];
    let ex2 = run(&d);
    let r2 = &ex2.rules[0];
    assert_eq!((r2.pinned, r2.excepted, r2.placed), (1, 1, report.placed - 2));
    assert_eq!(ex2.pieces.iter().filter(|p| p.id == first).count(), 1, "one piece of that id");
    assert_eq!(ex2.pieces.iter().find(|p| p.id == first), Some(&pin), "the document's own");
    assert!(ex2.pieces.iter().all(|p| p.id != second));
    // every other piece is as it was: a pin does not push its own rule's pieces about
    for p in ex.pieces.iter().filter(|p| p.id != first && p.id != second) {
        assert_eq!(ex2.pieces.iter().find(|q| q.id == p.id), Some(p), "{}", p.id);
    }
    assert!(ex2.pieces.iter().any(|p| p.id == third));
    // an except that names nothing is said (a warning in the check)
    assert_eq!(codes(&ex2), [("except_unused", "snow_n")]);
    // a named part of a cluster is pinned the same way
    let mut d3 = plain.clone();
    d3.pieces.push(KitPiece::new("camp#truck", "truck", [70.0, 100.0, 0.0]));
    let ex3 = run(&d3);
    assert_eq!(ex3.rules[1].pinned, 1);
    assert_eq!(ex3.pieces.iter().filter(|p| p.id == "camp#truck").count(), 1);
    assert_eq!(ex3.pieces.iter().find(|p| p.id == "camp#truck").unwrap().position, [70.0, 100.0, 0.0]);
}

#[test]
fn a_scatter_of_man_made_pieces_is_refused() {
    // crates over the open snow: exactly what DIRECTION_LOG 66 rules out
    let d = world(&[
        r#"(id: "junk", tool: "scatter", area: "open_snow", pieces: [(kit: "rock"), (kit: "crate")])"#,
        r#"(id: "hedges", tool: "scatter", area: "open_snow", pieces: [(kit: "hedge")])"#,
        r#"(id: "later", tool: "scatter", area: "open_snow", pieces: [(kit: "not_built_yet")])"#,
        r#"(id: "stones", tool: "scatter", area: "pad", spacing_m: 2.0, fill: 1.0, pieces: [(kit: "boulder_field"), (kit: "later_rock", fallback: "rock")])"#,
    ]);
    let ex = run(&d);
    assert_eq!(
        codes(&ex),
        [("scatter_man_made", "junk"), ("scatter_man_made", "hedges"), ("scatter_man_made", "later")]
    );
    assert!(ex.problems[0].message.contains("crate") && !ex.problems[0].message.contains("\"rock\""));
    assert!(ex.pieces.iter().all(|p| !p.id.starts_with("junk#") && !p.id.starts_with("hedges#")), "nothing is placed");
    // natural by its own flag in a man-made group, and by its fallback while it is not built
    assert!(ex.rules[3].placed > 5, "{:?}", ex.rules[3]);
    // the check calls it an error
    let root = temp_assets("man_made");
    std::fs::write(
        root.join("maps/testmap/dressing.ron"),
        r#"(schema: 2, map_id: "testmap", seed: 1,
            areas: [(id: "yard", outline: [[0, 0], [40, 0], [40, 40], [0, 40]])],
            rules: [(id: "junk", tool: "scatter", area: "yard", pieces: [(kit: "crate")]),
                    (id: "camp", tool: "cluster", at: [20.0, 20.0], centre: (kit: "fire"))])"#,
    )
    .unwrap();
    let report = check::check_map(&root, "testmap").unwrap();
    let found: Vec<(&str, &str, &str)> = report
        .diagnostics
        .iter()
        .map(|d| (d.code.as_str(), d.item_id.as_deref().unwrap_or(""), d.severity.as_str()))
        .filter(|d| d.0 != "no_level")
        .collect();
    assert_eq!(found, [("scatter_man_made", "junk", "error"), ("cluster_no_purpose", "camp", "error")]);
    assert!(!report.ok);
    assert_eq!((report.rules.len(), report.rule_pieces, report.pieces), (2, 1, 1), "the camp's fire still shows");
    let _ = std::fs::remove_dir_all(&root);
}

fn temp_assets(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("vetf_kit_rules_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("maps/testmap/dressing")).unwrap();
    std::fs::create_dir_all(dir.join("data/kit")).unwrap();
    std::fs::write(dir.join("data/kit/kit.ron"), KIT).unwrap();
    std::fs::write(dir.join("data/kit/test.ron"), GROUP).unwrap();
    dir
}

#[test]
fn cover_within_m_reaches_its_target_or_says_it_is_starved() {
    let c = catalog();
    let tools = Tools::embedded();
    let rule = |extra: &str| {
        format!(
            r#"(id: "rocks", tool: "scatter", area: "open_snow", seed: 3, spacing_m: 8.0, fill: 0.03,
                pieces: [(kit: "rock", weight: 1), (kit: "scrub", weight: 6)], cover_within_m: 22.0 {extra})"#
        )
    };
    let without = world(&[&rule("").replace("cover_within_m: 22.0", "")]);
    let with = world(&[&rule("")]);
    let (a, b) = (run(&without), run(&with));
    assert!(b.rules[0].cover_added > 5, "{:?}", b.rules[0]);
    assert_eq!(b.rules[0].cover_open, 0);
    assert!(b.problems.is_empty(), "{:?}", b.problems);
    // the first pass is untouched: the cover pass only adds
    for p in a.pieces.iter() {
        assert!(b.pieces.contains(p), "{}", p.id);
    }
    assert_eq!(b.pieces.len(), a.pieces.len() + b.rules[0].cover_added);
    // the target: every open spot of the area (a 5.5 m lattice here, finer than the tool's own) has cover within
    // 22 m (+ the tool's own lattice step of slack between its samples)
    let covers: Vec<P> = b
        .pieces
        .iter()
        .filter(|p| matches!(p.kit.as_str(), "rock" | "truck" | "tent"))
        .map(|p| [p.position[0], p.position[1]])
        .collect();
    let area = &with.areas[0].outline;
    let mut worst = 0.0f64;
    for i in 0..=36 {
        for j in 0..=21 {
            let spot = [i as f64 * 5.5 + 1.0, j as f64 * 5.5 + 1.0];
            if geom::in_polygon(spot, area) {
                worst = worst.max(covers.iter().map(|c| geom::dist(*c, spot)).fold(f64::INFINITY, f64::min));
            }
        }
    }
    let step = 22.0 * tools.cover.sample_share;
    assert!(worst <= 22.0 + step * std::f64::consts::SQRT_2 / 2.0 + 0.01, "an open spot is {worst} m from cover");
    // added cover is cover: never the scrub
    let added: Vec<&KitPiece> = b.pieces.iter().filter(|p| !a.pieces.contains(p)).collect();
    assert!(added.iter().all(|p| p.kit == "rock"));
    // starved: the clearances leave no candidate near the route, and the rule says how many spots stay open
    let strict = world(&[&rule(r#", avoid: [Routes(40.0)]"#)]);
    let s = expand(&strict, &c, &tools, &flat);
    assert!(s.rules[0].cover_open > 0);
    assert!(
        s.problems.iter().any(|p| p.code == "rule_starved" && p.message.contains("open spots")),
        "{:?}",
        s.problems
    );
    // starved: nothing it places is cover
    let scrub = world(&[
        r#"(id: "scrub", tool: "scatter", area: "pad", spacing_m: 3.0, pieces: [(kit: "scrub")], cover_within_m: 6.0)"#,
    ]);
    let s = run(&scrub);
    assert!(s.problems.iter().any(|p| p.code == "rule_starved" && p.message.contains("none of its pieces is cover")));
    // a rule whose avoid leaves it under a quarter of what it wanted is starved too; one that places nothing is empty
    let choked = world(&[
        r#"(id: "choked", tool: "scatter", area: "open_snow", fill: 1.0, pieces: [(kit: "rock")], avoid: [Routes(45.0)])"#,
        r#"(id: "none", tool: "scatter", area: "pad", fill: 1.0, pieces: [(kit: "rock")], avoid: [Tags(["pad"], 1.0)])"#,
    ]);
    assert_eq!(codes(&run(&choked)), [("rule_starved", "choked"), ("rule_empty", "none")]);
}

#[test]
fn planted_rows_stand_on_their_rows() {
    let d = world(&[ROWS]);
    let ex = run(&d);
    let trees: Vec<&KitPiece> = ex.pieces.iter().filter(|p| p.id.starts_with("block_4_trees#")).collect();
    let r = &ex.rules[0];
    assert!(trees.len() > 60, "{}", trees.len());
    // rows 5 m apart along a bearing of 30 degrees: across them every tree is within its jitter of a row
    let (s, c) = crate::kit::rng::sin_cos_deg(30.0);
    let across = [c, -s];
    for t in &trees {
        let v = geom::dot([t.position[0], t.position[1]], across) / 5.0;
        assert!(
            (v - v.round()).abs() * 5.0 <= 0.3 + 0.002,
            "{} is {} m off its row",
            t.id,
            (v - v.round()).abs() * 5.0
        );
        // and inside the block, off the route
        assert!(geom::in_polygon([t.position[0], t.position[1]], &d.areas[2].outline));
        // its id is its row and its place in the row
        let (row, _) = t.id.split_once('#').unwrap().1.split_once('_').unwrap();
        assert_eq!(row.parse::<i64>().unwrap(), v.round() as i64);
    }
    // about a tenth are missing, as planted blocks lose trees
    let gone = r.rejected.get("missing").copied().unwrap_or(0);
    let share = gone as f64 / r.candidates as f64;
    assert!((0.04..0.18).contains(&share), "{gone} of {} missing", r.candidates);
    // along a row the trees are 4 m apart, give or take their jitter (and gaps where one is missing)
    let mut by_row: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for t in &trees {
        let p = [t.position[0], t.position[1]];
        by_row.entry((geom::dot(p, across) / 5.0).round() as i64).or_default().push(geom::dot(p, [s, c]));
    }
    for along in by_row.values_mut() {
        along.sort_by(f64::total_cmp);
        for w in along.windows(2) {
            let gap = w[1] - w[0];
            let steps = (gap / 4.0).round();
            assert!(steps >= 1.0 && (gap - steps * 4.0).abs() <= 0.6 + 0.002, "{gap}");
        }
    }
    // odd rows are shifted half a step
    let offset_of = |row: i64| by_row.get(&row).map(|a| (a[0] / 4.0).rem_euclid(1.0));
    let rows: Vec<i64> = by_row.keys().copied().collect();
    let (even, odd) =
        (rows.iter().find(|r| r.rem_euclid(2) == 0).unwrap(), rows.iter().find(|r| r.rem_euclid(2) == 1).unwrap());
    let diff = (offset_of(*even).unwrap() - offset_of(*odd).unwrap()).rem_euclid(1.0);
    assert!((diff - 0.5).abs() < 0.2, "{diff}");
}

#[test]
fn a_cluster_stands_round_its_anchor_and_turns_as_one() {
    let d = world(&[CLUSTER]);
    let ex = run(&d);
    assert!(ex.problems.is_empty(), "{:?}", ex.problems);
    let get = |ex: &Expansion, id: &str| ex.pieces.iter().find(|p| p.id == id).unwrap().clone();
    let r = &ex.rules[0];
    assert_eq!((r.tool.as_str(), r.purpose.as_deref()), ("cluster", Some("cold_camp")));
    assert_eq!(r.anchor, Some([50.0, 95.0]));
    assert_eq!(r.outline.len(), 24);
    assert_eq!(get(&ex, "camp#centre").position, [50.0, 95.0, 0.0]);
    // the truck: 9 m ahead and 2 m left of the anchor in the camp's frame, which is turned 20 degrees
    let truck = get(&ex, "camp#truck");
    let at = geom::add([50.0, 95.0], geom::turn([9.0, 2.0], 20.0));
    assert!(geom::dist([truck.position[0], truck.position[1]], at) < 0.002);
    assert_eq!(truck.yaw_deg, 120.0);
    assert!(truck.on_ground && truck.mode == "all");
    // the ring: counts inside their ranges, radii inside theirs, tents facing the fire
    let ring = |entry: usize| -> Vec<KitPiece> {
        ex.pieces.iter().filter(|p| p.id.starts_with(&format!("camp#r{entry}_"))).cloned().collect()
    };
    assert!((2..=3).contains(&ring(0).len()) && (2..=4).contains(&ring(1).len()) && (3..=5).contains(&ring(2).len()));
    for (entry, (lo, hi)) in [(0, (4.0, 6.5)), (1, (2.5, 7.0)), (2, (1.0, 3.0))] {
        for p in ring(entry) {
            let out = geom::dist([p.position[0], p.position[1]], [50.0, 95.0]);
            assert!(out >= lo - 0.002 && out <= hi + 0.002, "{} at {out}", p.id);
        }
    }
    for tent in ring(0) {
        let to_fire = crate::kit::rng::atan2_deg(95.0 - tent.position[1], 50.0 - tent.position[0]);
        let off = crate::kit::rng::wrap_deg(tent.yaw_deg - to_fire + 180.0) - 180.0;
        assert!(off.abs() < 0.01, "{} faces {} not {to_fire}", tent.id, tent.yaw_deg);
    }
    // turn the camp a quarter and every authored part turns round the anchor with it
    let mut turned = d.clone();
    turned.rules[0].yaw_deg = Some(110.0);
    let ex2 = run(&turned);
    let truck2 = get(&ex2, "camp#truck");
    let at2 = geom::add([50.0, 95.0], geom::turn([9.0, 2.0], 110.0));
    assert!(geom::dist([truck2.position[0], truck2.position[1]], at2) < 0.002);
    assert_eq!(truck2.yaw_deg, 210.0);
    // it says what it is for, or the check refuses it; its pieces are placed all the same, so pictures still come
    let mut bare = d.clone();
    bare.rules[0].purpose = None;
    let ex3 = run(&bare);
    assert_eq!(codes(&ex3), [("cluster_no_purpose", "camp")]);
    assert_eq!(ex3.pieces.len(), ex.pieces.len());
    // a part beyond the place's reach is a mistake
    let mut far = d.clone();
    far.rules[0].parts[0].at = Some([30.0, 0.0]);
    assert_eq!(codes(&run(&far)), [("rule_invalid", "camp")]);
    // an arc keeps a ring to one side: the crates only behind the truck (the camp's own +X)
    let mut arc = d.clone();
    arc.rules[0].ring[1].arc_deg = Some((-30.0, 30.0));
    arc.rules[0].parts.clear();
    for p in run(&arc).pieces.iter().filter(|p| p.id.starts_with("camp#r1_")) {
        let local = geom::turn(geom::sub([p.position[0], p.position[1]], [50.0, 95.0]), -20.0);
        let bearing = crate::kit::rng::atan2_deg(local[1], local[0]);
        assert!(bearing.abs() <= 30.01, "{} at {bearing}", p.id);
    }
}

#[test]
fn along_a_path_pieces_links_and_spans() {
    let c = catalog();
    let d = world(&[ALONG]);
    let ex = run(&d);
    assert!(ex.problems.is_empty(), "{:?}", ex.problems);
    let line = geom::Line::new(&d.paths[0].points);
    // lamps every 25 m on both sides, 6.5 m off the line (give or take their 0.4 m slip), facing it
    let lamps: Vec<&KitPiece> = ex.pieces.iter().filter(|p| p.id.starts_with("lamps#") && p.kit == "lamp").collect();
    let (left, right): (Vec<&&KitPiece>, Vec<&&KitPiece>) = lamps.iter().partition(|p| p.id.ends_with("_l"));
    let stations = (line.len() / 25.0).floor() as usize + 1;
    assert!(left.len() <= stations && left.len() >= stations - 2, "{} of {stations}", left.len());
    assert!(right.len() >= stations - 3 && lamps.len() == left.len() + right.len());
    for p in &lamps {
        let pos = [p.position[0], p.position[1]];
        let off = geom::dist(pos, line.nearest(pos));
        assert!((off - 6.5).abs() <= 0.4 + 0.05, "{} is {off} m off the line", p.id);
        let n = line.nearest(pos);
        let facing = crate::kit::rng::atan2_deg(n[1] - pos[1], n[0] - pos[0]);
        assert!((crate::kit::rng::wrap_deg(p.yaw_deg - facing + 180.0) - 180.0).abs() < 8.0, "{}", p.id);
    }
    // the right side is staggered half a step
    let station = |p: &KitPiece| {
        let pos = [p.position[0], p.position[1]];
        (0..=2000)
            .map(|i| i as f64 * line.len() / 2000.0)
            .min_by(|a, b| geom::dist(line.at(*a).0, pos).total_cmp(&geom::dist(line.at(*b).0, pos)))
    };
    let s_left = station(left[1]).unwrap();
    let s_right = station(right[1]).unwrap();
    assert!((s_left - 25.0).abs() < 1.5 && (s_right - 37.5).abs() < 1.5, "{s_left} {s_right}");
    // the fourth lamp of each side has its own settings
    let fourth = ex.pieces.iter().find(|p| p.id == "lamps#3_l").unwrap();
    assert!(fourth.settings.flag("fallen"));
    assert!(!ex.pieces.iter().find(|p| p.id == "lamps#2_l").unwrap().settings.flag("fallen"));
    // a wire from each lamp to the next of its side, 5.5 m up
    let wires: Vec<&KitPiece> = ex.pieces.iter().filter(|p| p.kit == "wire").collect();
    assert_eq!(wires.len(), lamps.len() - 2);
    let w = ex.pieces.iter().find(|p| p.id == "lamps#link_0_l").unwrap();
    let (a, b) = (
        ex.pieces.iter().find(|p| p.id == "lamps#0_l").unwrap(),
        ex.pieces.iter().find(|p| p.id == "lamps#1_l").unwrap(),
    );
    assert_eq!(w.points, vec![[a.position[0], a.position[1], 5.5], [b.position[0], b.position[1], 5.5]]);
    assert!(w.on_ground);
    // the fence: one Path piece each side of the gate gap, a post every 3 m or less and one on the corner
    let spans: Vec<&KitPiece> = ex.pieces.iter().filter(|p| p.id.starts_with("fence#span_")).collect();
    assert_eq!(spans.len(), 2);
    assert_eq!(spans[0].points.first().unwrap()[..2], [10.0, 110.0]);
    assert_eq!(spans[0].points.last().unwrap()[..2], [52.0, 110.0]);
    assert_eq!(spans[1].points.first().unwrap()[..2], [58.0, 110.0]);
    assert_eq!(spans[1].points.last().unwrap()[..2], [100.0, 150.0]);
    assert!(spans[1].points.iter().any(|p| p[..2] == [100.0, 110.0]), "a post on the corner");
    for s in &spans {
        for w in s.points.windows(2) {
            let step = geom::dist([w[0][0], w[0][1]], [w[1][0], w[1][1]]);
            assert!(step > 0.7 && step <= 3.0 + 1e-9, "{step}");
        }
    }
    // on a hillside each post stands on the ground under it, and the fence collides span by span
    let (placed_pieces, problems) = place(&ex.pieces, d.seed, &c, &hill);
    assert!(problems.iter().all(|p| p.code == "setting_unknown" || p.code == "fake_cover"), "{problems:?}");
    let fence = placed_pieces.iter().find(|p| p.id == "fence#span_1").unwrap();
    assert_eq!(fence.place, Place::Path);
    let pivot = fence.pivot();
    for q in &fence.path {
        let (x, y, z) = (pivot[0] + q[0] as f64, pivot[1] + q[1] as f64, pivot[2] + q[2] as f64);
        assert!((z - hill(x, y).unwrap()).abs() < 1e-3, "a post at ({x}, {y}) is at {z}");
    }
    let env = crate::kit::Env::default();
    let solids = export(fence, &c, &env, "m", [0.0; 3]).unwrap();
    assert_eq!(solids.len(), fence.path.len() - 1, "a box per span");
    assert_eq!(solids[0].id, "m/fence#span_1/0");
    assert_eq!(solids[1].id, "m/fence#span_1/0/1");
    assert_eq!(solids[0].volume.phys, "sheet_metal");
    // the first span: 2 m high above the ground at its ends (Bevy y is up), 0.2 m thick
    let b = &solids[0].volume.aabb;
    let ground_here = hill(58.0, 110.0).unwrap();
    assert!((b.min[1] - ground_here).abs() < 0.05 && (b.max[1] - b.min[1] - 2.0).abs() < 0.35, "{b:?}");
    // a pole line collides as its poles
    let poles = placed_pieces.iter().find(|p| p.id == "poles#span_0").unwrap();
    assert_eq!(poles.path.len(), 6);
    let posts = export(poles, &c, &env, "m", [0.0; 3]).unwrap();
    assert_eq!(posts.len(), 6);
    let wide = posts[2].volume.aabb.max[0] - posts[2].volume.aabb.min[0];
    assert!(wide < 0.35 && (posts[2].volume.aabb.min[0] - (80.0 - 0.15)).abs() < 0.02, "{:?}", posts[2].volume.aabb);
    // a wire does not collide; a fence across a route with no gap blocks it, and the check says so
    assert!(
        export(placed_pieces.iter().find(|p| p.kit == "wire").unwrap(), &c, &env, "m", [0.0; 3]).unwrap().is_empty()
    );
    let mut across = world(&[]);
    let mut wall = KitPiece::new("wall", "fence", [0.0; 3]);
    wall.points = vec![[60.0, 40.0, 0.0], [60.0, 90.0, 0.0]];
    let mut beside = KitPiece::new("beside", "fence", [0.0; 3]);
    beside.points = vec![[10.0, 30.0, 0.0], [80.0, 30.0, 0.0]];
    across.pieces = vec![wall, beside];
    let (pl, _) = place(&across.pieces, 0, &c, &flat);
    let mut report = check::KitReport { ok: true, ..Default::default() };
    check::check_placed(&mut report, &across, &pl, &c, &flat);
    let found: Vec<(&str, &str)> =
        report.diagnostics.iter().map(|d| (d.code.as_str(), d.item_id.as_deref().unwrap_or(""))).collect();
    assert_eq!(found, [("route_blocked", "wall")]);
}

#[test]
fn a_grid_sets_out_rows_with_gaps_and_stacks() {
    let d = world(&[GRID]);
    let ex = run(&d);
    assert!(ex.problems.is_empty(), "{:?}", ex.problems);
    let r = &ex.rules[0];
    assert_eq!(r.candidates, 18);
    let gone = r.rejected.get("missing").copied().unwrap_or(0);
    assert_eq!(r.wanted, 18 - gone);
    assert_eq!(r.purpose.as_deref(), Some("supply_dump"));
    let ground: Vec<&KitPiece> =
        ex.pieces.iter().filter(|p| p.id.starts_with("dump#") && p.id.matches('_').count() == 1).collect();
    assert_eq!(ground.len(), r.wanted);
    for p in &ground {
        let (col, row) = p.id.split_once('#').unwrap().1.split_once('_').unwrap();
        let (col, row): (f64, f64) = (col.parse().unwrap(), row.parse().unwrap());
        let cell = geom::add([150.0, 100.0], geom::turn([col * 2.4, row * 3.0], 15.0));
        let off = geom::sub([p.position[0], p.position[1]], cell);
        let local = geom::turn(off, -15.0);
        assert!(local[0].abs() <= 0.152 && local[1].abs() <= 0.152, "{} slipped {local:?}", p.id);
        assert!((crate::kit::rng::wrap_deg(p.yaw_deg - 15.0 + 180.0) - 180.0).abs() <= 6.001, "{}", p.yaw_deg);
        assert!(p.settings.flag("tarp") && p.position[2] == 0.0);
    }
    // a second crate on some: one crate's height up, on the same spot
    let upper: Vec<&KitPiece> =
        ex.pieces.iter().filter(|p| p.id.starts_with("dump#") && p.id.matches('_').count() == 2).collect();
    assert!(!upper.is_empty() && upper.len() < ground.len(), "{}", upper.len());
    for u in &upper {
        let under = ex.pieces.iter().find(|p| Some(p.id.as_str()) == u.id.strip_suffix("_1")).unwrap();
        assert_eq!((u.position[0], u.position[1], u.position[2]), (under.position[0], under.position[1], 1.2));
        assert_eq!(u.yaw_deg, under.yaw_deg);
    }
    assert_eq!(r.outline.len(), 4);
    // a patch is one area piece over its area, and collides as the outline when its piece does
    let p = world(&[PATCH, r#"(id: "pad_slab", tool: "patch", area: "pad", piece: (kit: "pavement"))"#]);
    let ex = expand(&p, &catalog(), &Tools::embedded(), &hill);
    let patch = ex.pieces.iter().find(|p| p.id == "pad_gravel#patch").unwrap();
    assert_eq!(patch.outline.len(), 6);
    let (pl, problems) = place(&ex.pieces, 0, &catalog(), &hill);
    assert!(problems.is_empty(), "{problems:?}");
    let area = pl.iter().find(|p| p.id == "pad_slab#patch").unwrap();
    assert_eq!((area.place, area.size), (Place::Area, [30.0, 20.0, 0.2]));
    // every corner of the outline is on the ground under it
    let pivot = area.pivot();
    for q in &area.path {
        let (x, y) = (pivot[0] + q[0] as f64, pivot[1] + q[1] as f64);
        assert!((pivot[2] + q[2] as f64 - hill(x, y).unwrap()).abs() < 1e-3);
    }
    // the L-shaped pad is not convex: it collides as its triangles
    let slabs = export(area, &catalog(), &crate::kit::Env::default(), "m", [0.0; 3]).unwrap();
    assert_eq!(slabs.len(), 4);
    assert!(
        export(
            pl.iter().find(|p| p.id == "pad_gravel#patch").unwrap(),
            &catalog(),
            &crate::kit::Env::default(),
            "m",
            [0.0; 3]
        )
        .unwrap()
        .is_empty()
    );
}

#[test]
fn pieces_follow_the_ground_its_slope_and_the_wind() {
    let c = catalog();
    let tools = Tools::embedded();
    // a hillside of about 5.8 degrees: drifts lie on it, their length down the wind
    let d =
        world(&[r#"(id: "drifts", tool: "scatter", area: "pad", spacing_m: 4.0, fill: 1.0, pieces: [(kit: "drift")],
        yaw: Wind(spread_deg: 0.0), slope_deg: (0.0, 18.0), align: Slope(max_deg: 12.0))"#]);
    let ex = expand(&d, &c, &tools, &hill);
    assert!(ex.rules[0].placed > 6, "{:?}", ex.rules[0]);
    let (pl, problems) = place(&ex.pieces, d.seed, &c, &hill);
    assert!(problems.is_empty(), "{problems:?}");
    let normal = glam::DVec3::new(-0.1, -0.02, 1.0).normalize();
    for (piece, placed) in ex.pieces.iter().zip(&pl).filter(|(p, _)| p.id.starts_with("drifts#")) {
        // the wind comes from 160 degrees (south-south-east): the drift's length points to 340, which is 110
        // degrees counter-clockwise from east
        assert_eq!(piece.yaw_deg, 110.0);
        assert!(piece.on_ground && piece.position[2] == 0.0);
        let m = placed.design_matrix();
        let up = m.transform_vector3(glam::DVec3::Z);
        assert!(up.distance(normal) < 2e-3, "{} stands {up:?}, the ground is {normal:?}", piece.id);
        assert!((placed.pivot()[2] - hill(piece.position[0], piece.position[1]).unwrap()).abs() < 1e-6);
    }
    // a steeper hill than it leans: it leans its most; steeper than slope_deg allows: it is left out
    let steep = |x: f64, _: f64| Some(0.3 * x);
    let ex = expand(&d, &c, &tools, &steep);
    let (pl, _) = place(&ex.pieces, d.seed, &c, &steep);
    let lean = pl.last().unwrap().design_matrix().transform_vector3(glam::DVec3::Z).angle_between(glam::DVec3::Z);
    assert!((lean.to_degrees() - 12.0).abs() < 0.01, "{}", lean.to_degrees());
    let cliff = |x: f64, _: f64| Some(0.5 * x);
    let ex = expand(&d, &c, &tools, &cliff);
    assert_eq!(ex.rules[0].placed, 0);
    assert_eq!(ex.rules[0].rejected.get("slope"), Some(&ex.rules[0].wanted));
    // no ground (off the map's edge): nothing is placed there, unless the rule does not ask for the ground
    let edge = |x: f64, _: f64| (x < 75.0).then_some(0.0);
    let ex = expand(&d, &c, &tools, &edge);
    assert!(ex.rules[0].placed > 0 && ex.rules[0].rejected.get("no_ground").is_some_and(|n| *n > 0));
    assert!(ex.pieces.iter().filter(|p| p.id.contains('#')).all(|p| p.position[0] < 75.0));
    // steps of 90 degrees; facing a point; facing a path
    let turned = world(&[
        r#"(id: "a", tool: "scatter", area: "pad", spacing_m: 4.0, fill: 1.0, pieces: [(kit: "rock")], yaw: Steps(90.0))"#,
        r#"(id: "b", tool: "scatter", area: "pad", spacing_m: 4.0, fill: 1.0, pieces: [(kit: "rock")], yaw: Face(Point([0.0, 0.0])))"#,
        r#"(id: "c", tool: "scatter", area: "pad", spacing_m: 4.0, fill: 1.0, pieces: [(kit: "rock")], yaw: Face(Path("traverse")))"#,
    ]);
    let ex = run(&turned);
    let road = geom::Line::new(&turned.paths[0].points);
    for p in ex.pieces.iter().filter(|p| p.id.contains('#')) {
        let pos = [p.position[0], p.position[1]];
        let want = |q: P| crate::kit::rng::atan2_deg(q[1] - pos[1], q[0] - pos[0]);
        let off = |a: f64| (crate::kit::rng::wrap_deg(p.yaw_deg - a + 180.0) - 180.0).abs();
        match p.id.as_bytes()[0] {
            b'a' => assert!([0.0, 90.0, 180.0, 270.0].contains(&p.yaw_deg), "{}", p.yaw_deg),
            b'b' => assert!(off(want([0.0, 0.0])) < 0.01),
            _ => assert!(off(want(road.nearest(pos))) < 0.01),
        }
    }
}

#[test]
fn rules_merge_across_dressing_files_and_reach_the_level() {
    let root = temp_assets("level");
    let map = root.join("maps/testmap");
    std::fs::write(
        map.join("dressing.ron"),
        r#"(schema: 2, map_id: "testmap", seed: 7,
            areas: [(id: "yard", outline: [[-40, -40], [40, -40], [40, 40], [-40, 40]])],
            paths: [(id: "road", points: [[-45, 0, 0], [45, 0, 0]], width_m: 6.0, tags: ["route"])],
            pieces: [(id: "rocks#1_1", kit: "rock", position: [9.0, 12.0, 0.0], on_ground: true)],
            rules: [(id: "rocks", tool: "scatter", area: "yard", spacing_m: 6.0, fill: 0.6, pieces: [(kit: "rock")],
                     avoid: [Routes(2.0)])])"#,
    )
    .unwrap();
    std::fs::write(
        map.join("dressing/camp.ron"),
        r#"(schema: 2, map_id: "testmap",
            rules: [(id: "camp", tool: "cluster", at: [20.0, 20.0], purpose: "camp", centre: (kit: "fire"),
                     ring: [(kit: "tent", count: (2, 2), radius_m: (4.0, 6.0), face: Centre)], avoid: [Pieces(0.5)]),
                    (id: "fence", tool: "along_path", path: "road", span: (kit: "fence"), offset_m: 8.0)])"#,
    )
    .unwrap();
    let doc = layer::load_base(&root, "testmap").unwrap().unwrap();
    assert_eq!(doc.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["rocks", "camp", "fence"]);
    let mut level = crate::level::Level::default();
    level.world.push(crate::movement::collision::Brush::cuboid(
        glam::Vec3::new(-60.0, -1.0, -60.0),
        glam::Vec3::new(60.0, 0.5, 60.0),
        crate::movement::collision::BrushKind::Solid,
    ));
    let data = crate::build_mode::BuilderData::embedded();
    let applied = layer::apply_to_level(&mut level, &doc, &data, &root).unwrap();
    assert_eq!(applied.rules.len(), 3);
    assert!(applied.kit_problems.is_empty(), "{:?}", applied.kit_problems);
    let rocks = &applied.rules[0];
    assert!(rocks.placed > 20 && rocks.pinned == 1, "{rocks:?}");
    assert_eq!(applied.kit.len(), 1 + rocks.placed + applied.rules[1].placed + 1);
    // every rock stands on the floor (design z 0.5) and stops a player; the fence is a box per span
    let rock = applied.kit.iter().find(|p| p.id == rocks.ids[0]).unwrap();
    assert!((rock.pivot()[2] - 0.5).abs() < 0.01);
    assert!(applied.kit_solids.iter().any(|s| s.id == format!("testmap/{}/0", rocks.ids[0])));
    let fence = applied.kit_solids.iter().filter(|s| s.piece == "fence#span_0").count();
    assert_eq!(fence, 30, "90 m of fence at 3 m a span");
    let p = glam::Vec3::new(rock.pivot()[0] as f32, 1.0, -rock.pivot()[1] as f32);
    assert!(level.world.solid_at(p));
    // the same again: the same level
    let mut level2 = crate::level::Level::default();
    level2.world.push(level.world.brushes[0].clone());
    let applied2 = layer::apply_to_level(&mut level2, &doc, &data, &root).unwrap();
    assert_eq!(applied2.kit, applied.kit);
    assert_eq!(level2.world.brushes, level.world.brushes);
    // the check: clean, with what each rule did; a rule id in two files is a duplicate
    let report = check::check_map(&root, "testmap").unwrap();
    assert!(report.diagnostics.iter().all(|d| d.code == "no_level"), "{:?}", report.diagnostics);
    assert_eq!(report.rules.len(), 3);
    assert_eq!(report.rule_pieces + 1, report.pieces);
    std::fs::write(
        map.join("dressing/z.ron"),
        r#"(schema: 2, map_id: "testmap", rules: [(id: "camp", tool: "cluster", at: [0.0, 0.0], purpose: "x", centre: (kit: "fire"))])"#,
    )
    .unwrap();
    let report = check::check_map(&root, "testmap").unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "duplicate_id" && d.item_id.as_deref() == Some("camp")));
    // a scatter of a piece the kit does not have yet (with a natural fallback) is one line, not one a piece
    std::fs::remove_file(map.join("dressing/z.ron")).unwrap();
    std::fs::write(
        map.join("dressing/camp.ron"),
        r#"(schema: 2, map_id: "testmap", rules: [(id: "tufts", tool: "scatter", area: "yard", spacing_m: 5.0,
            fill: 1.0, pieces: [(kit: "sastrugi", fallback: "scrub")])])"#,
    )
    .unwrap();
    let report = check::check_map(&root, "testmap").unwrap();
    let unknown: Vec<_> = report.diagnostics.iter().filter(|d| d.code == "unknown_kit_fallback").collect();
    assert_eq!(unknown.len(), 1);
    assert!(unknown[0].message.contains("more pieces of this rule"), "{}", unknown[0].message);
    let _ = std::fs::remove_dir_all(&root);
}

/// A level for the built-thing tests: sloping terrain (or a brush floor), a building 20 x 12 m and 5 m high at
/// design (20..40, 14..26), and a low kerb.
fn built_level(terrain: bool) -> crate::level::Level {
    use crate::movement::collision::{Brush, BrushKind, Heightfield, TerrainRef};
    let mut level = crate::level::Level::default();
    if terrain {
        // design (x, y) from (-10, -10), 1 m cells, rising 5 cm a metre to the east
        let (nx, ny) = (81, 61);
        let heights: Vec<f32> = (0..nx * ny).map(|k| (k % nx) as f32 * 0.05).collect();
        let hf = Heightfield::new([-10.0, -10.0], 1.0, nx, ny, heights, |_| false).unwrap();
        level.world.terrain = Some(TerrainRef(std::sync::Arc::new(hf)));
    } else {
        level.world.push(Brush::cuboid(
            glam::Vec3::new(-10.0, -1.0, -50.0),
            glam::Vec3::new(70.0, 0.0, 10.0),
            BrushKind::Solid,
        ));
    }
    // Bevy (x, y up, -design y)
    level.world.push(Brush::cuboid(
        glam::Vec3::new(20.0, -1.0, -26.0),
        glam::Vec3::new(40.0, 6.0, -14.0),
        BrushKind::Solid,
    ));
    level.world.push(Brush::cuboid(
        glam::Vec3::new(5.0, -1.0, -30.0),
        glam::Vec3::new(6.0, 0.25, -5.0),
        BrushKind::Solid,
    ));
    level
}

#[test]
fn a_scatter_keeps_off_and_clear_of_what_is_built_on_the_level() {
    let c = catalog();
    let tools = Tools::embedded();
    let probe = c.kit.ground_probe_m;
    let building = [[20.0, 14.0], [40.0, 14.0], [40.0, 26.0], [20.0, 26.0]];
    for terrain in [true, false] {
        let level = built_level(terrain);
        let ground = |x: f64, y: f64| layer::ground_z(&level.world, [0.0; 3], x, y, probe);
        let built = |x: f64, y: f64| layer::built_height(&level.world, [0.0; 3], x, y, probe);
        // the roof is built, the ground and the kerb are not, nor is the land off the map
        assert!(built(30.0, 20.0) > 4.0, "{terrain}: {}", built(30.0, 20.0));
        assert!(built(10.0, 20.0) < 0.01 && built(50.0, 5.0) < 0.01, "{terrain}");
        assert!(built(5.5, 20.0) <= tools.built.step_m, "{terrain}: the kerb is {}", built(5.5, 20.0));
        assert_eq!(built(500.0, 500.0), 0.0);
        let site = crate::kit::expand::Site { ground: &ground, built: &built };
        let d = |extra: &str| {
            doc(&format!(
                r#"areas: [(id: "yard", outline: [[0, 0], [60, 0], [60, 40], [0, 40]])],
                   rules: [(id: "rocks", tool: "scatter", area: "yard", spacing_m: 2.5, fill: 1.0, jitter: 0.5,
                            pieces: [(kit: "rock", size: ((1.0, 0.8, 0.5), (3.0, 2.4, 1.4))), (kit: "scrub")] {extra})],"#
            ))
        };
        let ex = crate::kit::expand::expand_on(&d(""), &c, &tools, site);
        let r = &ex.rules[0];
        let refused = r.rejected.get("built").copied().unwrap_or(0);
        assert!(r.placed > 60 && refused > 8, "{terrain}: {r:?}");
        assert_eq!(r.placed + refused, r.wanted, "{terrain}: nothing else refuses here");
        for p in &ex.pieces {
            // the scatter's own clear_m: half a metre from the building's walls
            let gap = Shape::Fill(building.to_vec()).clearance(&foot(&c, p));
            assert!(gap >= 0.5 - 0.005, "{terrain}: {} is {gap} m from the building", p.id);
        }
        // placed in the level: every piece stands on the ground, none on the roof
        let (placed_pieces, problems, _) = crate::kit::expand::placed_on(&d(""), &c, &tools, site);
        assert!(problems.is_empty(), "{problems:?}");
        for p in &placed_pieces {
            let at = p.pivot();
            assert!(
                at[2] < 4.0 && (at[2] - ground(at[0], at[1]).unwrap()).abs() < 1e-6,
                "{terrain}: {} at {at:?}",
                p.id
            );
        }
        // a wider clearance: fewer, and none nearer than it; pieces that stay are where they were
        let wide = crate::kit::expand::expand_on(&d(", clear_m: 4.0"), &c, &tools, site);
        assert!(wide.pieces.len() < ex.pieces.len() && !wide.pieces.is_empty());
        for p in &wide.pieces {
            assert!(Shape::Fill(building.to_vec()).clearance(&foot(&c, p)) >= 4.0 - 0.005, "{}", p.id);
            assert!(ex.pieces.contains(p), "{} moved", p.id);
        }
        // said so, rubble may lie on the roof; and a rule that is not on the ground does not ask
        let roof = crate::kit::expand::expand_on(&d(", on_built: true"), &c, &tools, site);
        assert_eq!(roof.rules[0].placed, roof.rules[0].wanted);
        let on_roof =
            roof.pieces.iter().filter(|p| geom::in_polygon([p.position[0], p.position[1]], &building)).count();
        assert!(on_roof > 4, "{on_roof}");
        let off = crate::kit::expand::expand_on(&d(", on_ground: false"), &c, &tools, site);
        assert_eq!(off.rules[0].placed, off.rules[0].wanted);
        // the other tools keep clear only when asked: a row of crates through the building
        let row = |extra: &str| {
            doc(&format!(
                r#"rules: [(id: "row", tool: "grid", origin: [10.0, 20.0], cols: 12, rows: 1, pitch_m: (4.0, 4.0),
                            piece: (kit: "crate") {extra})],"#
            ))
        };
        assert_eq!(crate::kit::expand::expand_on(&row(""), &c, &tools, site).rules[0].placed, 12);
        let kept = crate::kit::expand::expand_on(&row(", clear_m: 0.5"), &c, &tools, site);
        assert_eq!(kept.rules[0].rejected.get("built"), Some(&5), "{:?}", kept.rules[0]);
        // on bare ground (the plain `expand`) nothing changes: the snapshots stand
        assert_eq!(expand(&d(""), &c, &tools, &ground).rules[0].rejected.get("built"), None);
    }
    // a clearance out of range is refused by the document; another tool's rule may carry one
    assert!(
        Placements::from_ron(r#"(schema: 2, map_id: "m", rules: [(id: "a", tool: "grid", clear_m: -1.0)])"#).is_err()
    );
}

#[test]
fn a_standing_building_is_cover_for_cover_within_m() {
    let c = catalog();
    let tools = Tools::embedded();
    let level = built_level(true);
    let probe = c.kit.ground_probe_m;
    let ground = |x: f64, y: f64| layer::ground_z(&level.world, [0.0; 3], x, y, probe);
    let built = |x: f64, y: f64| layer::built_height(&level.world, [0.0; 3], x, y, probe);
    let d = doc(r#"areas: [(id: "yard", outline: [[0, 0], [60, 0], [60, 40], [0, 40]])],
        rules: [(id: "rocks", tool: "scatter", area: "yard", spacing_m: 4.0, fill: 0.0, pieces: [(kit: "rock")],
                 cover_within_m: 12.0)],"#);
    // on bare ground every open spot needs a rock; with the building standing, only those far from it
    let bare = expand(&d, &c, &tools, &ground);
    let with =
        crate::kit::expand::expand_on(&d, &c, &tools, crate::kit::expand::Site { ground: &ground, built: &built });
    assert!(bare.rules[0].cover_added > 3, "{:?}", bare.rules[0]);
    assert!(
        with.rules[0].cover_added > 0 && with.rules[0].cover_added < bare.rules[0].cover_added,
        "{:?}",
        with.rules[0]
    );
    assert_eq!(with.rules[0].cover_open, 0);
    for p in with.pieces.iter() {
        assert!(
            Shape::Fill(vec![[20.0, 14.0], [40.0, 14.0], [40.0, 26.0], [20.0, 26.0]]).clearance(&foot(&c, p)) >= 0.495
        );
    }
}

#[test]
fn a_lee_drift_lies_downwind_of_its_piece_and_grows_with_its_height() {
    let d = |wind: f64, rule: &str| {
        doc(&format!(
            r#"env: (wind_from_deg: {wind:?}),
               pieces: [(id: "hut", kit: "tent", position: [20, 20, 0]),
                        (id: "wreck", kit: "truck", position: [20, 60, 0], yaw_deg: 90.0),
                        (id: "wall", kit: "fence", points: [[60, 0, 0], [60, 30, 0]]),
                        (id: "embers", kit: "fire", position: [40, 40, 0]),
                        (id: "old", kit: "drift", position: [80, 80, 0])],
               rules: [{rule}],"#
        ))
    };
    let rule = r#"(id: "lee", tool: "lee_of", lee_of: ["hut", "wreck", "wall", "embers"], piece: (kit: "drift"))"#;
    // a west wind blows east (yaw 0)
    let ex = run(&d(270.0, rule));
    assert!(ex.problems.is_empty(), "{:?}", ex.problems);
    let get = |ex: &Expansion, id: &str| ex.pieces.iter().find(|p| p.id == id).unwrap().clone();
    let (hut, wreck, wall) = (get(&ex, "lee#hut"), get(&ex, "lee#wreck"), get(&ex, "lee#wall"));
    // the tent is 3 x 2.5 x 1.8: a tail 3 m long for each metre of height, 0.9 of its width, 0.45 of its height
    assert_eq!(hut.dimensions_m, Some([1.8 * 3.0, 2.5 * 0.9, 1.8 * 0.45]));
    assert_eq!((hut.yaw_deg, hut.on_ground), (0.0, true));
    // it starts 0.3 m in under the tent's east face (x 21.5) and runs east
    assert!(
        (hut.position[0] - (21.5 - 0.3 + 2.7)).abs() < 2e-3 && (hut.position[1] - 20.0).abs() < 2e-3,
        "{:?}",
        hut.position
    );
    // the truck stands 3 m high, side on to the wind: a longer and higher drift behind its 8 m
    let (h, w) = (hut.dimensions_m.unwrap(), wreck.dimensions_m.unwrap());
    assert_eq!(w, [9.0, 8.0 * 0.9, 3.0 * 0.45]);
    assert!(w[0] > h[0] && w[2] > h[2]);
    assert!((wreck.position[0] - (21.25 - 0.3 + 4.5)).abs() < 2e-3 && (wreck.position[1] - 60.0).abs() < 2e-3);
    // the fence is wider across the wind than its drift is long: the drift lies along it, its lee side (+t, the
    // left of its length) downwind
    assert_eq!(wall.dimensions_m, Some([27.0, 6.0, 0.9]));
    assert_eq!(wall.yaw_deg, 270.0);
    let lee_side = geom::turn([0.0, 1.0], wall.yaw_deg);
    assert!(geom::dist(lee_side, [1.0, 0.0]) < 1e-9);
    assert!((wall.position[0] - (60.1 - 0.3 + 3.0)).abs() < 2e-3 && (wall.position[1] - 15.0).abs() < 2e-3);
    // the embers are too low for a drift; a drift gathers none itself; nothing else is placed
    let r = &ex.rules[0];
    assert_eq!((r.candidates, r.placed, r.rejected.get("low")), (4, 3, Some(&1)));
    // every drift is downwind of its piece, whatever the wind: its middle is ahead of the piece's along the wind
    for wind in [0.0, 45.0, 160.0, 180.0, 300.0] {
        let ex = run(&d(wind, rule));
        let (s, c) = crate::kit::rng::sin_cos_deg(270.0 - wind);
        for (id, at) in [("hut", [20.0, 20.0]), ("wreck", [20.0, 60.0]), ("wall", [60.0, 15.0])] {
            let p = get(&ex, &format!("lee#{id}"));
            let off = geom::sub([p.position[0], p.position[1]], at);
            assert!(geom::dot(off, [c, s]) > 1.0, "wind {wind}: {id}'s drift is at {off:?}");
            assert!(geom::dot(off, [-s, c]).abs() < 0.01, "wind {wind}: {id}'s drift is beside it");
            // its length or its lee side points down the wind
            let size = p.dimensions_m.unwrap();
            let ahead =
                if size[0] >= size[1] { geom::turn([1.0, 0.0], p.yaw_deg) } else { geom::turn([0.0, 1.0], p.yaw_deg) };
            assert!(geom::dist(ahead, [c, s]) < 1e-6 || id == "wall", "wind {wind}: {id}");
        }
    }
    // a south wind: the tent's drift is north of it
    let north = get(&run(&d(180.0, rule)), "lee#hut");
    assert!((north.position[1] - (21.25 - 0.3 + 2.7)).abs() < 2e-3 && north.yaw_deg == 90.0, "{north:?}");
    // the factors are the rule's to change, and the tail stays inside its limits
    let long = run(&d(
        270.0,
        r#"(id: "lee", tool: "lee_of", lee_of: ["tent", "truck"], piece: (kit: "drift"), length_per_m: 10.0, max_length_m: 24.0, width_share: 1.0)"#,
    ));
    assert_eq!(get(&long, "lee#hut").dimensions_m.unwrap()[..2], [18.0, 2.5]);
    assert_eq!(get(&long, "lee#wreck").dimensions_m.unwrap()[0], 24.0);
    // by a rule's id: behind every piece of the camp
    let camp = doc(r#"env: (wind_from_deg: 270.0),
        rules: [(id: "camp", tool: "cluster", at: [50.0, 50.0], purpose: "camp", centre: (kit: "fire"),
                 ring: [(kit: "tent", count: (2, 2), radius_m: (5.0, 6.0))]),
                (id: "lee", tool: "lee_of", lee_of: ["camp"], piece: (kit: "drift"))],"#);
    let ex = run(&camp);
    assert_eq!(ex.pieces.iter().filter(|p| p.id.starts_with("lee#camp.r0_")).count(), 2, "{:?}", ex.rules[1]);
    // nothing named stands there: said; a man-made piece as the drift: refused
    assert_eq!(
        codes(&run(&d(270.0, r#"(id: "lee", tool: "lee_of", lee_of: ["nobody"], piece: (kit: "drift"))"#))),
        [("rule_no_target", "lee")]
    );
    assert_eq!(
        codes(&run(&d(270.0, r#"(id: "lee", tool: "lee_of", lee_of: ["hut"], piece: (kit: "crate"))"#))),
        [("scatter_man_made", "lee")]
    );
}
