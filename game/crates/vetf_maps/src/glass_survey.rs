//! Breakable glass on every map (DESIGN_DELTAS 106): which glass each map has and which of it breaks. Builds every
//! map, so it is ignored by default; run it with
//! `cargo test -p vetf_maps glass_survey -- --ignored --nocapture`.

use vetf_sim::movement::collision::Look;
use vetf_sim::penetration::Phys;

/// Every map's glass: solids drawn as glass or made of glass, the panes among them that one hit breaks, the tough
/// glass that never does, and the glass that lies flat or steeply sloped (a floor, a roof light: never breaks).
#[test]
#[ignore = "builds every map; run by hand for the survey"]
fn glass_survey() {
    let mut names: Vec<&str> = vec!["showhome", "range", "fjord_range", vetf_sim::maps::harbour_yard::MAP_ID];
    names.extend(crate::IDS);
    for name in names {
        let Some(level) = crate::by_name(name) else {
            println!("{name}: does not build");
            continue;
        };
        let w = &level.world;
        let (mut glass, mut panes, mut tough, mut flat, mut area) = (0, 0, 0, 0, 0.0);
        for (i, b) in w.brushes.iter().enumerate() {
            let m = b.material();
            if !(b.look == Look::Glass || m == Phys::Glass || m == Phys::GlassTough) || !b.blocks_bullets() {
                continue;
            }
            glass += 1;
            if m == Phys::GlassTough {
                tough += 1;
            }
            if w.breakable(i) {
                panes += 1;
                let s = b.max - b.min;
                area += glam::Vec2::new(s.x, s.z).length() * s.y;
                if name != "lantern_reef" {
                    println!("  pane {i}: {:?} .. {:?}, look {:?}, phys {:?}", b.min, b.max, b.look, b.phys);
                }
                // a pane is upright: nobody stands on it
                assert!(b.thin_side().0.y.abs() < 0.5, "{name}: brush {i} breaks but lies flat");
            } else if m == Phys::Glass && b.thin_side().0.y.abs() >= 0.5 {
                flat += 1;
            }
        }
        println!(
            "{name}: {glass} glass solids, {panes} breakable panes ({area:.0} m2), {tough} tough, {flat} flat or sloped"
        );
    }
}
