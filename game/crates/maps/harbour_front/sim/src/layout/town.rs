//! The Town Steps: the colony's lowest street comes down to the port here. Two flights with terraces beside them, a
//! small square with the seamen's cafe, the chandler and the mission round it. The houses are kit buildings
//! (`assets/maps/harbour_front/dressing/town.ron`); the ground, the steps and what stands in the cafe are here.
use super::fit::{EAST, Fit, NORTH, SOUTH, WEST};
use super::*;
use FrontRole::*;

/// The whole neighbourhood, the steps' x span, the heights of the terraces and the square.
pub const SITE: Rect = Rect::new(36.0, -92.0, 72.0, -60.6);
pub const STEPS: (f32, f32) = (49.0, 57.0);
pub const TERRACE_Z: f32 = 1.8;
pub const SQUARE_Z: f32 = 3.6;
/// The houses' row along the square's south side.
pub const HOUSES_Y: f32 = -83.0;
const FOOT: f32 = -60.0;

pub(super) fn build(k: &mut Kit) {
    let (a, b) = STEPS;
    k.with(Steps, |w| {
        w.ramp(Rect::new(a, FOOT - 4.6, b, FOOT - 0.6), 0.0, TERRACE_Z, Dir::South, BrushKind::Solid, L::Concrete)
    });
    k.solid(Ground, Rect::new(a, FOOT - 0.6, b, FOOT), BOTTOM, 0.0, L::Paving);
    k.solid(Ground, Rect::new(a, FOOT - 8.4, b, FOOT - 4.6), BOTTOM, TERRACE_Z, L::Paving);
    k.with(Steps, |w| {
        w.ramp(Rect::new(a, FOOT - 13.4, b, FOOT - 8.4), TERRACE_Z, SQUARE_Z, Dir::South, BrushKind::Solid, L::Concrete)
    });
    let top = FOOT - 13.4;
    for r in [Rect::new(SITE.x0, top, a, SITE.y1), Rect::new(b, top, SITE.x1, SITE.y1)] {
        k.solid(Terrace, r, BOTTOM, TERRACE_Z, L::Paving);
    }
    k.solid(Terrace, Rect::new(SITE.x0, SITE.y0, SITE.x1, top), BOTTOM, SQUARE_Z, L::Paving);
    // the square's parapet over the terraces, open at the steps and at a short flight down to each terrace
    for (x0, x1) in [(SITE.x0, 41.0), (43.0, a), (b, 63.0), (65.0, SITE.x1)] {
        k.solid(Wall(Skin::Garden), Rect::new(x0, top - 0.3, x1, top), SQUARE_Z, SQUARE_Z + 0.9, L::Concrete);
    }
    for x in [41.0, 63.0] {
        k.with(Steps, |w| {
            w.ramp(
                Rect::new(x, top, x + 2.0, top + 4.0),
                TERRACE_Z,
                SQUARE_Z,
                Dir::South,
                BrushKind::Solid,
                L::Concrete,
            )
        });
    }
    // the steps' cheeks
    for x in [a - 0.4, b] {
        k.solid(Wall(Skin::Garden), Rect::new(x, FOOT - 4.6, x + 0.4, FOOT - 0.58), 0.0, TERRACE_Z + 0.9, L::Concrete);
    }
    // garden walls close the sides; behind them stand the neighbours' houses and the hill
    for (x, z0, y0, y1) in [
        (SITE.x0 - 0.4, TERRACE_Z, top, SITE.y1),
        (SITE.x1, TERRACE_Z, top, SITE.y1),
        (SITE.x0 - 0.4, SQUARE_Z, SITE.y0, top),
        (SITE.x1, SQUARE_Z, SITE.y0, top),
    ] {
        let r = Rect::new(x, y0, x + 0.4, y1);
        k.solid(Wall(Skin::Garden), r, 0.0, z0 + 2.2, L::Wall);
        k.clip(r, z0 + 2.2, CEILING);
    }
    // the houses' back line and their roofs are the end of the map
    k.clip(Rect::new(SITE.x0, SITE.y0 - 0.4, SITE.x1, SITE.y0), SQUARE_Z, CEILING);
    k.clip(Rect::new(SITE.x0, SITE.y0, SITE.x1, HOUSES_Y), SQUARE_Z + 4.6, CEILING);
    k.solid(Wall(Skin::Garden), Rect::new(SITE.x0, SITE.y0 - 0.4, SITE.x1, SITE.y0), SQUARE_Z, SQUARE_Z + 2.6, L::Wall);
    furnish(k);
}

fn furnish(k: &mut Kit) {
    // the square: a well-head of planters and benches, the terraces' cafe tables and beds
    for (id, x, y) in [
        ("planter", 45.5, -79.4),
        ("bench", 47.8, -79.2),
        ("planter", 58.0, -79.4),
        ("bench", 60.3, -79.2),
        ("litter_bin", 50.0, -79.2),
        ("life_ring", 48.0, -74.4),
        ("street_lamp", 38.0, -75.2),
        ("street_lamp", 66.5, -75.2),
        ("planter", 52.0, -79.4),
    ] {
        k.equipment(id, x, y, SQUARE_Z);
    }
    for (id, x, y) in [
        ("planter", 37.0, -62.4),
        ("planter", 44.0, -62.4),
        ("agave", 46.4, -72.2),
        ("bench", 38.0, -72.0),
        ("planter", 58.5, -62.4),
        ("planter", 66.0, -62.4),
        ("agave", 58.4, -72.2),
        ("wheelie_bins", 68.6, -72.0),
    ] {
        k.equipment(id, x, y, TERRACE_Z);
    }
    for (x, y) in [(39.0, -67.5), (43.0, -66.0), (60.0, -67.0), (65.5, -68.0)] {
        k.fit(Fit::MessTable, x, y, TERRACE_Z, SOUTH);
    }
    // inside the cafe (x 38 to 48): its counter, its stove, tables laid for people who never came back
    let z = SQUARE_Z;
    k.fit(Fit::Counter, 43.6, -87.4, z, NORTH);
    k.fit(Fit::Sink, 42.6, -90.9, z, NORTH);
    k.fit(Fit::Range, 44.6, -90.9, z, NORTH);
    k.fit(Fit::Fridge, 46.6, -90.9, z, NORTH);
    k.fit(Fit::MessTable, 45.2, -85.5, z, SOUTH);
    k.fit(Fit::MessTable, 38.7, -89.4, z, EAST);
    k.fit(Fit::Papers, 41.5, -85.6, z, SOUTH);
    k.fit(Fit::CoatRack, 41.0, -90.9, z, NORTH);
    // next door (x 49.4 to 59): a family's one room, the bed not made
    k.fit(Fit::Plant, 50.3, -90.7, z, NORTH);
    k.fit(Fit::Bed, 50.6, -90.0, z, EAST);
    k.fit(Fit::Cabinets, 52.6, -90.4, z, NORTH);
    k.fit(Fit::Range, 55.0, -90.2, z, NORTH);
    k.fit(Fit::Sink, 57.0, -90.2, z, NORTH);
    k.fit(Fit::MessTable, 56.6, -87.0, z, EAST);
    k.fit(Fit::Sofa, 50.2, -86.0, z, EAST);
    k.fit(Fit::Kitbag, 53.0, -85.4, z, SOUTH);
    k.fit(Fit::Papers, 53.6, -87.6, z, SOUTH);
    // the chandler's (x 60.4 to 70.4): shelves of rope and lamps, the counter by the door
    k.fit(Fit::SparesRack, 61.2, -90.4, z, NORTH);
    k.fit(Fit::SparesRack, 64.0, -90.4, z, NORTH);
    k.fit(Fit::Shelves, 67.0, -90.2, z, NORTH);
    k.fit(Fit::Counter, 62.0, -86.8, z, NORTH);
    k.fit(Fit::Shelves, 69.2, -88.6, z, WEST);
    k.fit(Fit::CoatRack, 61.0, -84.6, z, EAST);
}
