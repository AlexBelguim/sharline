//! Sanderling's paired hatches, machinery, stores and crew spaces.
use super::*;
use FrontRole::*;

pub const HOLD_Z: f32 = 7.8;
pub const PASSAGE: (f32, f32) = (208.6, 211.0);

pub(super) fn build(k: &mut Kit) {
    k.solid(Hull, HULL, BOTTOM - 1.0, HOLD_Z, L::Metal);
    let hold = Rect::new(179.0, 67.5, 209.0, 92.5);
    for r in HULL.subtract(&hold) {
        k.solid(Bulkhead, r, HOLD_Z, DECK_Z - DECK_SLAB, L::Metal);
    }
    let aft = Rect::new(182.0, 70.0, 190.0, 72.4);
    let fore = Rect::new(198.0, 87.0, 206.0, 89.4);
    for strip in HULL.subtract(&aft) {
        for r in strip.subtract(&fore) {
            k.solid(Plating, r, DECK_Z - DECK_SLAB, DECK_Z, L::Metal);
        }
    }
    for (r, rise) in [(aft, Dir::West), (fore, Dir::East)] {
        k.with(Stair, |b| stair(b, r, HOLD_Z, DECK_Z, rise));
        for y in [r.y0 - 0.1, r.y1] {
            k.solid(StoreRail, Rect::new(r.x0, y, r.x1, y + 0.1), DECK_Z, DECK_Z + 1.0, L::Metal);
        }
    }
    for (lo, hi) in [(67.5, 72.5), (76.0, 83.0), (86.5, 92.5)] {
        k.solid(Bulkhead, Rect::new(193.8, lo, 194.2, hi), HOLD_Z, 11.7, L::Metal);
    }
    for (id, x, y, z) in [
        ("genset", 182., 76., HOLD_Z),
        ("genset", 186., 81., HOLD_Z),
        ("substation", 180., 89., HOLD_Z),
        ("compressor", 189., 87., HOLD_Z),
        ("reefer", 197., 70., HOLD_Z),
        ("crates", 203., 77., HOLD_Z),
        ("pallets", 198., 82., HOLD_Z),
        ("ibc", 205., 82., HOLD_Z),
        ("lashing_cage", 144., 75., COVER_Z),
        ("twistlock_bin", 151., 81., COVER_Z),
        ("cable_reel", 147., 84., COVER_Z),
        ("hvac", 185., 76., DECK_Z),
        ("pipes", 183.5, 85., DECK_Z),
        ("lashing_cage", 201., 73., DECK_Z),
        ("cable_reel", 204., 79., DECK_Z),
        ("twistlock_bin", 199., 82., DECK_Z),
        ("hose_cabinet", 190., 78.1, DECK_Z),
        ("hvac", 191., 79.1, 15.4),
        ("vending", 127.5, 76.4, DECK_Z),
        ("bench", 130.5, 87.4, DECK_Z),
    ] {
        k.equipment(id, x, y, z);
    }
    k.solid(Bulkhead, Rect::new(189.5, 78.6, 195.0, 81.3), DECK_Z, 15.4, L::Metal);
    k.solid(Bulkhead, Rect::new(192.0, 81.3, 195.0, 85.4), DECK_Z, 15.4, L::Metal);
    for (x, y) in [(230., 76.), (230., 83.), (248., 72.), (248., 86.)] {
        k.equipment("cable_reel", x, y, 14.4);
    }
    let (x0, x1) = PASSAGE;
    let r = Rect::new(x0, STS_RAILS.1 + STS_WALK, x1, HULL.y0);
    k.with(Stair, |b| stair(b, r, DECK_Z, STS_SILL.1, Dir::South));
    quarters(k);
}

fn quarters(k: &mut Kit) {
    for (z, top) in [(DECK_Z, 14.8), (14.8, 17.6), (17.6, ACCOM_TOP)] {
        let ceiling = top - DECK_SLAB;
        k.solid(Plating, ACCOM, ceiling, top, L::Metal);
        for y in [70.0, 89.75] {
            let r = Rect::new(127.0, y, 137.0, y + 0.25);
            k.solid(Bulkhead, r, z, z + 1.0, L::Wall);
            k.solid(Window, r, z + 1.0, z + 2.1, L::Glass);
            k.solid(Bulkhead, r, z + 2.1, ceiling, L::Wall);
        }
        for x in [127.0, 136.75] {
            for (lo, hi) in [(70.25, 79.0), (81.0, 89.75)] {
                let r = Rect::new(x, lo, x + 0.25, hi);
                if z == 17.6 && x > 130.0 {
                    k.solid(Bulkhead, r, z, z + 1.0, L::Wall);
                    k.solid(Window, r, z + 1.0, ceiling - 0.35, L::Glass);
                    k.solid(Bulkhead, r, ceiling - 0.35, ceiling, L::Wall);
                } else {
                    k.solid(Bulkhead, r, z, ceiling, L::Wall);
                }
            }
            let sill = if x < 130.0 && z > DECK_Z { z } else { z + 2.25 };
            k.solid(Bulkhead, Rect::new(x, 79.0, x + 0.25, 81.0), sill, ceiling, L::Wall);
        }
    }
    for y in [78.0, 81.75] {
        for x in [127.25, 133.0] {
            k.solid(Bulkhead, Rect::new(x, y, x + 3.75, y + 0.25), 14.8, 17.3, L::Wall);
        }
    }
    for y in [72.0, 84.0] {
        for x in [127.6, 135.4] {
            k.solid(Bunk, Rect::new(x, y, x + 1.0, y + 2.2), 14.8, 16.65, L::Metal);
        }
        k.solid(MessTable, Rect::new(130.2, y + 1.0, 133.8, y + 2.35), DECK_Z, 12.9, L::Metal);
        k.solid(Console, Rect::new(134.7, y, 135.8, y + 3.2), 17.6, 18.9, L::Metal);
    }
}
