//! The story layout's own tests (design/maps/tether_base/STORY_LAYOUT.md): the level with its dressing (the kit layer
//! of `game/assets/maps/plumb_line/dressing/`), the dressing's check, and the ground's relief where the dressing
//! stands on it.

use super::*;
use crate::build_mode::layer::{self, AppliedLayer};
use crate::level::Level;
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
