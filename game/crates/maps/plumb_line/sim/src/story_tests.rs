//! The story layout's own tests (design/maps/tether_base/STORY_LAYOUT.md): the level with its dressing (the kit layer
//! of `game/assets/maps/plumb_line/dressing/`), the dressing's check, and the ground's relief where the dressing
//! stands on it.

use super::*;
use crate::build_mode::layer::{self, AppliedLayer};
use crate::level::Level;
use crate::movement::collision::BrushKind;
use glam::Vec2;
use std::path::PathBuf;
use std::sync::OnceLock;

pub(crate) fn assets_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
}

/// The level with its dressing applied, as the game loads it, and what the layer placed.
pub(crate) fn dressed_layer() -> &'static (Level, AppliedLayer) {
    static L: OnceLock<(Level, AppliedLayer)> = OnceLock::new();
    L.get_or_init(|| {
        let root = assets_root();
        let mut level = build().expect("SKYFOOT builds");
        let doc = layer::load_base(&root, MAP_ID).expect("the dressing loads").expect("SKYFOOT has a dressing");
        let data = crate::build_mode::BuilderData::embedded();
        let applied = layer::apply_to_level(&mut level, &doc, &data, &root).expect("the dressing applies");
        (level, applied)
    })
}

pub(crate) fn dressed() -> &'static Level {
    &dressed_layer().0
}

/// `kit_check plumb_line` is clean: no errors, no warnings, and every piece of the dressing is placed.
#[test]
fn the_dressing_is_clean() {
    crate::maps::registry::register(&DEF);
    let report = vetf_sim::kit::check::check_map(&assets_root(), MAP_ID).expect("the check runs");
    let problems: Vec<String> = report
        .diagnostics
        .iter()
        .map(|d| format!("{} {} {:?}: {}", d.severity, d.code, d.item_id, d.message))
        .collect();
    assert!(report.ok && problems.is_empty(), "{}", problems.join("\n"));
    let (_, applied) = dressed_layer();
    assert!(applied.kit_problems.is_empty(), "{:?}", applied.kit_problems);
}

/// The story pieces (`dressing/story_*.ron`, and the rules' pieces there): id, as the layer names their solids.
fn story_piece_ids() -> Vec<String> {
    let dir = assets_root().join("maps").join(MAP_ID).join("dressing");
    let mut ids = Vec::new();
    for e in std::fs::read_dir(&dir).expect("the dressing folder") {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !(name.starts_with("story_") && name.ends_with(".ron")) {
            continue;
        }
        let doc = layer::load_file(&path, false).expect("the story file loads").expect("it has a document");
        ids.extend(doc.pieces.iter().map(|p| p.id.clone()));
        ids.extend(doc.rules.iter().map(|r| r.id.clone()));
    }
    ids
}

/// No story piece stands inside the map's own buildings (STORY_LAYOUT 3: beside them, on their aprons): none of
/// its solids overlaps a solid of the undressed level that rises more than 0.3 m into it.
#[test]
fn no_story_piece_stands_inside_a_building() {
    use crate::movement::collision::BrushKind;
    let (level, applied) = dressed_layer();
    let ids = story_piece_ids();
    let base = super::build().expect("SKYFOOT builds").world.brushes;
    let mut bad = Vec::new();
    for s in &applied.kit_solids {
        if !ids.iter().any(|id| s.piece == *id || s.piece.starts_with(&format!("{id}#"))) {
            continue;
        }
        let k = &level.world.brushes[s.brush];
        let (lo, hi) = (k.min + glam::Vec3::splat(0.05), k.max - glam::Vec3::splat(0.05));
        // the ground's own slabs under it (a tilted piece dips into them) do not count
        let ground = ground_under((k.min.x + k.max.x) / 2.0, -(k.min.z + k.max.z) / 2.0);
        for b in &base {
            if !matches!(b.kind, BrushKind::Solid | BrushKind::SolidNonWalkable) {
                continue;
            }
            let apart = b.max.x <= lo.x || b.min.x >= hi.x || b.max.z <= lo.z || b.min.z >= hi.z;
            if apart || b.max.y < lo.y + 0.3 || b.min.y >= hi.y || b.max.y <= ground + 0.05 {
                continue;
            }
            let (x0, y0, x1, y1) = (b.min.x, -b.max.z, b.max.x, -b.min.z);
            bad.push(format!(
                "{} ({}) in the level's ({x0:.1}, {y0:.1})-({x1:.1}, {y1:.1}) z {:.1}..{:.1}",
                s.piece, s.part, b.min.y, b.max.y
            ));
            break;
        }
    }
    bad.sort();
    bad.dedup();
    assert!(
        bad.is_empty(),
        "{} story solids inside the level:
{}",
        bad.len(),
        bad.join(
            "
"
        )
    );
}

/// The West Road's culvert (STORY_LAYOUT 4, 8): the kit piece stands where the relief has its hole, on the wash's
/// floor, as high as the road's hump.
#[test]
fn the_culvert_piece_fills_the_reliefs_hole() {
    let doc = layer::load_base(&assets_root(), MAP_ID).unwrap().unwrap();
    let p = doc.pieces.iter().find(|p| p.id == "west_road_culvert").expect("the culvert is placed");
    let c = data::PlumbData::embedded().terrain.culvert;
    let (x0, y0, x1, y1) = terrain::culvert_rect();
    assert_eq!(p.kit, "culvert");
    assert!(!p.on_ground, "it stands at the wash's floor, not on whatever is over it");
    let [x, y, z] = p.position;
    assert!((x as f32 - (x0 + x1) / 2.0).abs() < 1e-3 && (y as f32 - (y0 + y1) / 2.0).abs() < 1e-3);
    assert!((z as f32 - terrain::culvert_floor()).abs() < 1e-3, "on the wash's floor: {z}");
    let [l, w, h] = p.dimensions_m.expect("its size is given");
    assert!((l as f32 - c.length_m).abs() < 1e-3 && (w as f32 - c.width_m).abs() < 1e-3);
    assert!((terrain::culvert_floor() + h as f32 - c.hump_m).abs() < 1e-3, "its headwalls reach the road");
    assert_eq!(p.yaw_deg, 0.0, "the pipe runs north-south, the field's grid");
}

/// The road goes over the culvert's hump, and a frame walks down the wash through its pipe.
#[test]
fn the_west_road_crosses_the_wash_and_the_wash_runs_under_it() {
    let l = dressed();
    let end = super::tests::walk_route_on(l, (80.0, 500.0, 0.0), &[(108.0, 500.0), (140.0, 503.0)], 20.0);
    assert!((end.2 - terrain::height(140.0, 503.0)).abs() < 0.15, "over the hump: ended at {end:?}");
    let (sx, sy) = (108.0, 470.0);
    let start = (sx, sy, terrain::height(sx, sy));
    let end = super::tests::walk_route_on(l, start, &[(108.0, 490.0), (108.0, 512.0), (110.0, 530.0)], 20.0);
    assert!(
        (end.2 - terrain::height(110.0, 530.0)).abs() < 0.15 && end.2 < -1.0,
        "down the wash and through the pipe: ended at {end:?}"
    );
}

/// Writes the code-built level's solids (design x0 y0 z0 x1 y1 z1, one a line) to `$SKYFOOT_BRUSHES`, for
/// `gen_dressing.py` to place story pieces beside the buildings and not in them. Run by hand.
#[test]
#[ignore = "a tool for gen_dressing.py, not a check"]
fn dump_the_solids() {
    let Ok(out) = std::env::var("SKYFOOT_BRUSHES") else { return };
    let mut s = String::new();
    for b in &super::build().expect("SKYFOOT builds").world.brushes {
        if matches!(b.kind, crate::movement::collision::BrushKind::BulletOnly) {
            continue;
        }
        let (x0, y0, z0) = (b.min.x, -b.max.z, b.min.y);
        let (x1, y1, z1) = (b.max.x, -b.min.z, b.max.y);
        s.push_str(&format!("{x0:.2} {y0:.2} {z0:.2} {x1:.2} {y1:.2} {z1:.2}\n"));
    }
    std::fs::write(out, s).expect("the dump is written");
}

// ---------------------------------------------------------------------------------------------- the spacing rule

/// The named open zones (STORY_LAYOUT 4.1 rule 3: they may run to 120 m clear), the Processional (the one killzone)
/// and Spindle (a town fills itself), as design rects.
const OPEN_ZONES: [(f32, f32, f32, f32); 6] = [
    (36.0, 412.0, 290.0, 486.0),
    (384.0, 748.0, 670.0, 832.0),
    (912.0, 330.0, 982.0, 600.0),
    (560.0, 22.0, 930.0, 100.0),
    (310.0, 6.0, 520.0, 86.0),
    // the Pad Field: the camp's pads, west of its cabins
    (150.0, 570.0, 226.0, 735.0),
];
const EXEMPT: [(f32, f32, f32, f32); 2] = [(486.0, 290.0, 514.0, 403.5), (170.0, 96.0, 440.0, 330.0)];

/// How far off a route a thing still reads as passed (m).
const READ_M: f32 = 30.0;

/// STORY_LAYOUT 4.1 rules 1 and 3, in place of the fill's 25 m cover test: along every path tagged `route`, a frame
/// passes something to read (a small place, a building, a vehicle, a fence, a pole line: anything over 1 m tall
/// within [`READ_M`] of the path, or the spoil bank) at least every 90 m; in a named open zone at least every 120 m.
#[test]
fn every_route_passes_something_every_90_m() {
    let doc = layer::load_base(&assets_root(), MAP_ID).unwrap().unwrap();
    let (l, applied) = dressed_layer();
    let kit: std::collections::HashSet<usize> = applied.kit_solids.iter().map(|s| s.brush).collect();
    let tall: Vec<(f32, f32, f32, f32, f32, f32)> = l
        .world
        .brushes
        .iter()
        .enumerate()
        .filter(|(i, b)| kit.contains(i) || matches!(b.kind, BrushKind::Solid | BrushKind::SolidNonWalkable))
        .map(|(_, b)| b)
        .map(|b| (b.min.x, -b.max.z, b.max.x, -b.min.z, b.min.y, b.max.y))
        .collect();
    let inside = |r: &(f32, f32, f32, f32), x: f32, y: f32| x >= r.0 && x <= r.2 && y >= r.1 && y <= r.3;
    let mut bad = Vec::new();
    let mut walked = 0.0;
    for p in doc.paths.iter().filter(|p| p.tags.iter().any(|t| t == "route")) {
        let pts: Vec<Vec2> = p.points.iter().map(|q| Vec2::new(q[0] as f32, q[1] as f32)).collect();
        let (mut gap, mut open, mut from) = (0.0f32, false, pts[0]);
        for leg in pts.windows(2) {
            let len = leg[0].distance(leg[1]);
            let n = (len / 4.0).ceil().max(1.0) as usize;
            for i in 0..n {
                let c = leg[0] + (leg[1] - leg[0]) * (i as f32 / n as f32);
                let step = len / n as f32;
                walked += step;
                if EXEMPT.iter().any(|r| inside(r, c.x, c.y)) {
                    (gap, from) = (0.0, c);
                    continue;
                }
                let z = ground_under(c.x, c.y);
                let near = terrain::bank(c.x, c.y) > 1.0
                    || tall.iter().any(|&(x0, y0, x1, y1, z0, z1)| {
                        if z1 < z + 1.0 || z0 > z + 2.0 {
                            return false;
                        }
                        let dx = (x0 - c.x).max(0.0).max(c.x - x1);
                        let dy = (y0 - c.y).max(0.0).max(c.y - y1);
                        dx * dx + dy * dy <= READ_M * READ_M
                    });
                if near {
                    let limit = if open { 120.0 } else { 90.0 };
                    if gap > limit {
                        bad.push(format!(
                            "{}: {gap:.0} m bare from ({:.0}, {:.0}) to ({:.0}, {:.0})",
                            p.id, from.x, from.y, c.x, c.y
                        ));
                    }
                    (gap, open, from) = (0.0, false, c);
                } else {
                    gap += step;
                    open |= OPEN_ZONES.iter().any(|r| inside(r, c.x, c.y));
                }
            }
        }
        if gap > if open { 120.0 } else { 90.0 } {
            bad.push(format!("{}: {gap:.0} m bare from ({:.0}, {:.0}) to its end", p.id, from.x, from.y));
        }
    }
    assert!(walked > 3000.0, "the routes are there: {walked} m");
    assert!(bad.is_empty(), "{} bare stretches:\n{}", bad.len(), bad.join("\n"));
}

/// STORY_LAYOUT 4.1 rule 4, 12: nothing over 1 m tall stands alone. A piece that tall is a story file's (a place,
/// `spindle`, `camp`, `yards`), on a road's verge or a line (`roads`, `perimeter`, `utilities`), or an outcrop of
/// `nature`; the rest of `nature` is under 1 m.
#[test]
fn nothing_over_a_metre_stands_alone() {
    let dir = assets_root().join("maps").join(MAP_ID).join("dressing");
    let placed = ["roads", "perimeter", "utilities", "spindle", "camp", "yards"];
    let mut low_only: Vec<String> = Vec::new();
    for e in std::fs::read_dir(&dir).expect("the dressing folder") {
        let path = e.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        if name.starts_with("story_") || placed.contains(&name.as_str()) {
            continue;
        }
        let doc = layer::load_file(&path, false).expect("it loads").expect("it has a document");
        low_only.extend(doc.pieces.iter().map(|p| p.id.clone()));
        low_only.extend(doc.rules.iter().filter(|r| r.tool != "cluster").map(|r| r.id.clone()));
        assert!(
            doc.rules.iter().filter(|r| r.tool == "cluster").all(|r| r.id.starts_with("nat_outcrop_")),
            "{name}: a cluster that is not an outcrop"
        );
    }
    let (level, applied) = dressed_layer();
    let mut bad = Vec::new();
    for s in &applied.kit_solids {
        if !low_only.iter().any(|id| s.piece == *id || s.piece.starts_with(&format!("{id}#"))) {
            continue;
        }
        let b = &level.world.brushes[s.brush];
        if b.max.y - b.min.y > 1.05 {
            bad.push(format!("{} {:.2} m", s.piece, b.max.y - b.min.y));
        }
    }
    assert!(!low_only.is_empty(), "nature's rules are there");
    assert!(bad.is_empty(), "{} pieces over 1 m outside a story:\n{}", bad.len(), bad.join("\n"));
}

/// STORY_LAYOUT 7, N7, the rim hide: from the tarp it sees the bus depot's yard and the street x 226-236 down the
/// town, and not Main Street.
#[test]
fn the_rim_hide_sees_its_street_and_not_main_street() {
    let l = dressed();
    // a marksman standing at the tarp, just back from the Rim's lip
    let eye = crate::maps::design(231.0, 403.0, 1.6);
    let clear = |x: f32, y: f32, z: f32| {
        let to = crate::maps::design(x, y, z);
        let d = to - eye;
        l.world.raycast(eye, d.normalize(), d.length() - 0.5).is_none()
    };
    assert!(clear(231.0, 345.0, layout::LOWER_Z + 1.0), "the depot's yard, 60 m");
    assert!(clear(231.0, 200.0, layout::LOWER_Z + 1.0), "the street, 200 m down");
    assert!(!clear(291.0, 200.0, layout::LOWER_Z + 1.0), "Main Street is hidden");
}

/// Writes the floor under each of the small places' loot spots (`pl_p..`: "id z", one a line) to
/// `$SKYFOOT_LOOT_HEIGHTS`, for `gen_story.py` to set their z on the relief. Run by hand.
#[test]
#[ignore = "a tool for gen_story.py, not a check"]
fn dump_the_loot_heights() {
    let Ok(out) = std::env::var("SKYFOOT_LOOT_HEIGHTS") else { return };
    let l = super::build().expect("SKYFOOT builds");
    let mut s = String::new();
    for spot in &super::tests::loot::doc().loot_spots {
        if !spot.id.starts_with("pl_p") {
            continue;
        }
        let [x, y, z] = spot.position.map(|v| v as f32);
        let from = crate::maps::design(x, y, z + 3.0);
        let t = l.world.trace_box(from, from - glam::Vec3::Y * 8.0, glam::Vec3::ZERO);
        if t.hit() && !t.start_solid {
            s.push_str(&format!("{} {:.3}\n", spot.id, t.end.y));
        }
    }
    std::fs::write(out, s).expect("the heights are written");
}

/// The small places' loot (STORY_LAYOUT 9.3) stands clear of the dressing: no container spot's box is inside a
/// story piece, and a loose spot has room to stand beside it.
#[test]
fn the_small_places_loot_is_clear_of_the_dressing() {
    let l = dressed();
    let mut bad = Vec::new();
    for s in super::tests::loot::doc().loot_spots.iter().filter(|s| s.id.starts_with("pl_p")) {
        let [x, y, z] = s.position.map(|v| v as f32);
        let sizes: Vec<(f32, f32, f32)> =
            s.choices.keys().filter(|k| *k != "none").filter_map(|k| super::tests::loot::size(k)).collect();
        let yaw = s.yaw_deg.unwrap_or(0.0).rem_euclid(360.0);
        let along_x = !(45.0..135.0).contains(&yaw) && !(225.0..315.0).contains(&yaw);
        for (len, wid, h) in sizes {
            let (hx, hy) = if along_x { (len / 2.0, wid / 2.0) } else { (wid / 2.0, len / 2.0) };
            let (min, max) = crate::maps::Rect::new(x - hx, y - hy, x + hx, y + hy).bevy_box(z + 0.03, z + h);
            if !l.world.box_free((min + max) / 2.0, (max - min) / 2.0 - glam::Vec3::splat(0.01)) {
                bad.push(format!("{} at {:?}: its {len} x {wid} box is inside a piece", s.id, s.position));
            }
        }
        if s.choices.is_empty() {
            let p = crate::maps::design(x, y, z + 0.05);
            if !l.world.box_free(p + glam::Vec3::Y * 0.1, glam::Vec3::splat(0.08)) {
                bad.push(format!("{} at {:?}: inside a piece", s.id, s.position));
            }
        }
    }
    assert!(bad.is_empty(), "{} spots:\n{}", bad.len(), bad.join("\n"));
}

/// The first number in `s` (after spaces).
fn first_number(s: &str) -> f32 {
    let s = s.trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse().unwrap_or_else(|_| panic!("a number at {:?}", &s[..s.len().min(20)]))
}

/// SKYFOOT's fly-through (`data/capture/plumb_line.ron`) runs 45-75 s with its keys in order, its keys' eyes fly a
/// metre or more over the ground, and no eye of a key or of a shot stands inside a solid of the dressed level.
#[test]
fn the_flythrough_runs_45_to_75_s_and_its_eyes_are_clear() {
    let text = std::fs::read_to_string(assets_root().join("data/capture/plumb_line.ron")).expect("the capture file");
    let fly_at = text.find("flythrough: (").expect("SKYFOOT has a fly-through");
    let fly = &text[fly_at..];
    let ats: Vec<f32> = fly.match_indices(", at: ").map(|(i, _)| first_number(&fly[i + 6..])).collect();
    assert!(ats.len() >= 6, "{} keys", ats.len());
    assert_eq!(ats[0], 0.0, "the first key is at 0 s");
    assert!(ats.windows(2).all(|w| w[1] > w[0]), "the keys' times go up: {ats:?}");
    let secs = *ats.last().unwrap();
    assert!((45.0..=75.0).contains(&secs), "the fly-through is {secs} s (45..75)");

    let level = dressed();
    let mut bad = Vec::new();
    for (i, _) in text.match_indices("eye: (") {
        let mut rest = &text[i + 6..];
        let mut p = [0.0f32; 3];
        for v in &mut p {
            *v = first_number(rest);
            rest = &rest[rest.find([',', ')']).unwrap() + 1..];
        }
        let eye = glam::Vec3::from(p);
        // (a shot may stand in a sunk hall; the fly-through's camera flies over the ground)
        if i > fly_at && (0.0..=1000.0).contains(&eye.x) && (0.0..=880.0).contains(&eye.y) {
            let ground = crate::ground_under(eye.x, eye.y);
            if eye.z < ground + 1.0 {
                bad.push(format!("{eye}: {:.1} m over the ground ({ground:.2})", eye.z - ground));
            }
        }
        let w = crate::maps::design(eye.x, eye.y, eye.z);
        let inside = level.world.brushes.iter().find(|b| {
            b.kind == BrushKind::Solid
                && w.cmpge(b.min).all()
                && w.cmple(b.max).all()
                && b.planes.iter().all(|q| q.normal.dot(w) <= q.dist)
        });
        if let Some(b) = inside {
            bad.push(format!("{eye}: inside the solid {}..{}", b.min, b.max));
        }
    }
    assert!(bad.is_empty(), "{} eyes:\n{}", bad.len(), bad.join("\n"));
}
