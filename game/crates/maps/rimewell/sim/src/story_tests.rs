//! The story layout's own tests (design/maps/ice_station/STORY_LAYOUT.md 3, 4, 7, 14): the places and how far apart
//! they stand, and the level with its dressing (the kit layer of `game/assets/maps/rimewell/dressing/`).

use super::data::Data;
use super::*;
use glam::Vec2;
use std::path::PathBuf;
use std::sync::OnceLock;
use vetf_sim::build_mode::layer::{self, AppliedLayer};

pub(crate) fn assets_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
}

/// The level with its dressing applied, as the game loads it, and what the layer placed.
pub(crate) fn dressed_layer() -> &'static (Level, AppliedLayer) {
    static L: OnceLock<(Level, AppliedLayer)> = OnceLock::new();
    L.get_or_init(|| {
        let root = assets_root();
        let mut level = build().expect("RIMEWELL builds");
        let doc = layer::load_base(&root, MAP_ID).expect("the dressing loads").expect("RIMEWELL has a dressing");
        let data = vetf_sim::build_mode::BuilderData::embedded();
        let applied = layer::apply_to_level(&mut level, &doc, &data, &root).expect("the dressing applies");
        (level, applied)
    })
}

pub(crate) fn dressed() -> &'static Level {
    &dressed_layer().0
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    Vec2::new(a.0, a.1).distance(Vec2::new(b.0, b.1))
}

/// How far `p` is from a place: from its edge for a big place (its half size), from its middle for a small one.
fn to_place(p: (f32, f32), pl: &super::data::Place) -> f32 {
    match pl.half {
        Some((hx, hy)) => {
            let d = Vec2::new((p.0 - pl.at.0).abs() - hx, (p.1 - pl.at.1).abs() - hy).max(Vec2::ZERO);
            d.length()
        }
        None => dist(p, pl.at),
    }
}

/// STORY_LAYOUT 3: every in-use road and every drifted track passes a place every 150 m; nowhere on the map is
/// further than `nowhere_further_m` from one.
#[test]
fn every_route_passes_a_place_and_nowhere_is_empty() {
    let d = Data::embedded();
    let s = &d.story;
    let mut bad = Vec::new();
    for r in &d.terrain.roads {
        for w in r.line.windows(2) {
            let n = dist(w[0], w[1]).ceil() as usize;
            for k in 0..=n {
                let f = k as f32 / n as f32;
                let p = (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
                let near = s.places.iter().map(|pl| to_place(p, pl)).fold(f32::INFINITY, f32::min);
                if near > s.route_place_within_m {
                    bad.push(format!("{} at ({:.0}, {:.0}): {near:.0} m from any place", r.name, p.0, p.1));
                    break;
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let (mut far, mut at) = (0.0f32, (0.0, 0.0));
    let mut y = 110.0;
    while y < 790.0 {
        let mut x = 20.0;
        while x < 950.0 {
            let near = s.places.iter().map(|pl| dist((x, y), pl.at)).fold(f32::INFINITY, f32::min);
            if near > far {
                (far, at) = (near, (x, y));
            }
            x += 10.0;
        }
        y += 10.0;
    }
    eprintln!("the emptiest spot: {at:?}, {far:.0} m from the nearest place");
    assert!(far <= s.nowhere_further_m, "{at:?} is {far:.0} m from any place");
}

/// STORY_LAYOUT 3: the small places stand apart (60 m between two of them, but the pairs the layout puts together
/// on purpose), none stands in a deliberate long lane, and no kind of place comes more than three times.
#[test]
fn the_small_places_stand_apart_and_clear_of_the_lanes() {
    let d = Data::embedded();
    let s = &d.story;
    let small: Vec<_> = s.places.iter().filter(|p| p.half.is_none()).collect();
    assert_eq!(small.len(), 21);
    let mut bad = Vec::new();
    for a in &small {
        for b in &s.places {
            // between two small places (a small place may stand at a big one: the valve hut by the Stilts)
            if b.half.is_some() || b.id <= a.id {
                continue;
            }
            let pair = s.close_pairs.iter().any(|(p, q)| (*p == a.id && *q == b.id) || (*p == b.id && *q == a.id));
            let gap = to_place(a.at, b);
            if gap < s.small_apart_m && !pair {
                bad.push(format!("{} is {gap:.0} m from {}", a.name, b.name));
            }
        }
        for (p, q) in &s.lanes {
            let (p, q, v) = (Vec2::from(*p), Vec2::from(*q), Vec2::from(a.at));
            let t = ((v - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0);
            let off = v.distance(p + (q - p) * t);
            if off < s.lane_clear_m {
                bad.push(format!("{} stands {off:.0} m off the lane {p} to {q}", a.name));
            }
        }
        // on its own ground: the shelf or the sea ice, not the cliff's face
        let g = ground::height(a.at.0, a.at.1);
        if g > 0.5 && g < ground::SHELF - 2.0 {
            bad.push(format!("{} stands on the cliff's face (z {g:.1})", a.name));
        }
    }
    let mut kinds = std::collections::BTreeMap::new();
    for p in &small {
        *kinds.entry(p.kind.as_str()).or_insert(0usize) += 1;
    }
    for (k, n) in kinds {
        if n > s.max_per_kind {
            bad.push(format!("{n} places of the kind \"{k}\""));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A tool for placing things by hand: `RW_POINTS="x,y;x,y" cargo test -p vetf_map_rimewell heights_of -- --ignored
/// --nocapture` prints the ground's height at each point.
#[test]
#[ignore]
fn heights_of() {
    let a = &dressed_layer().1;
    eprintln!("{} kit pieces, {} solids, problems: {:?}", a.kit.len(), a.kit_solids.len(), a.kit_problems);
    for s in a.kit_solids.iter().take(12) {
        let b = &dressed().world.brushes[s.brush];
        eprintln!("  {}: {:?} to {:?}", s.id, b.min, b.max);
    }
    for p in std::env::var("RW_POINTS").unwrap_or_default().split(';').filter(|p| !p.is_empty()) {
        let mut v = p.split(',').map(|n| n.trim().parse::<f32>().expect("a number"));
        let (x, y) = (v.next().unwrap(), v.next().unwrap());
        eprintln!(
            "({x}, {y}): ground {:.2}, top {:.2}",
            ground::height(x, y),
            crate::maps::test_util::surface_below(dressed(), design(x, y, ground::height(x, y) + 9.0))
        );
    }
}
