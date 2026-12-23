//! Sanderling's paired hatches, machinery, stores and crew spaces.
use super::fit::{EAST, Fit, NORTH, SOUTH, WEST};
use super::*;
use FrontRole::*;

pub const HOLD_Z: f32 = 7.8;
/// The hold's own floor, under the old one: the engine room and the cargo hold.
pub const LOWER_Z: f32 = 3.6;
pub const PASSAGE: (f32, f32) = (208.6, 211.0);
pub(crate) const HOLD: Rect = Rect::new(172.0, 67.5, 209.0, 92.5);
/// The wells through the 'tween deck, over the main engine and over the cargo.
const WELLS: [Rect; 2] = [Rect::new(176.0, 73.5, 190.0, 86.5), Rect::new(198.0, 73.5, 206.0, 86.5)];
/// The wall between the engine room and the cargo hold (x).
const BULKHEAD: (f32, f32) = (193.8, 194.2);

pub(super) fn build(k: &mut Kit) {
    k.solid(Hull, HULL, BOTTOM - 1.0, LOWER_Z, L::Metal);
    for r in HULL.subtract(&HOLD) {
        k.solid(Bulkhead, r, LOWER_Z, DECK_Z - DECK_SLAB, L::Metal);
    }
    // the 'tween deck, its rails round the wells open at the stairs' heads
    let mut slabs = vec![HOLD];
    for w in WELLS {
        slabs = slabs.iter().flat_map(|r| r.subtract(&w)).collect();
    }
    for r in slabs {
        k.solid(Plating, r, HOLD_Z - DECK_SLAB, HOLD_Z, L::Metal);
    }
    let [a, b] = WELLS;
    for (r, rise) in [
        (Rect::new(a.x0, a.y1 - 1.6, a.x0 + 8.0, a.y1), Dir::West),
        (Rect::new(b.x0, b.y0, b.x1, b.y0 + 1.6), Dir::East),
    ] {
        k.with(Stair, |w| stair(w, r, LOWER_Z, HOLD_Z, rise));
    }
    let t = 0.1;
    for r in [
        Rect::new(a.x0 - t, a.y0, a.x0, a.y1 - 1.6),
        Rect::new(a.x1, a.y0, a.x1 + t, a.y1),
        Rect::new(a.x0, a.y0 - t, a.x1, a.y0),
        Rect::new(a.x0, a.y1, a.x1, a.y1 + t),
        Rect::new(b.x0 - t, b.y0, b.x0, b.y1),
        Rect::new(b.x1, b.y0 + 1.6, b.x1 + t, b.y1),
        Rect::new(b.x0, b.y0 - t, b.x1, b.y0),
        Rect::new(b.x0, b.y1, b.x1, b.y1 + t),
    ] {
        k.solid(StoreRail, r, HOLD_Z, HOLD_Z + 1.0, L::Metal);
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
    let (x0, x1) = BULKHEAD;
    for (lo, hi) in [(67.5, 72.5), (76.0, 83.0), (86.5, 92.5)] {
        k.solid(Bulkhead, Rect::new(x0, lo, x1, hi), HOLD_Z, 11.7, L::Metal);
    }
    // A second watertight passage gives the lower hold a return route behind
    // the engine. Keep a full-height jamb and overhead lintel on each side.
    for (lo, hi) in [(67.5, 79.0), (81.4, 86.9), (89.2, 92.5)] {
        k.solid(Bulkhead, Rect::new(x0, lo, x1, hi), LOWER_Z, HOLD_Z - DECK_SLAB, L::Metal);
    }
    k.solid(Bulkhead, Rect::new(x0, 79.0, x1, 81.4), LOWER_Z + 2.5, HOLD_Z - DECK_SLAB, L::Metal);
    k.solid(Bulkhead, Rect::new(x0, 86.9, x1, 89.2), LOWER_Z + 2.55, HOLD_Z - DECK_SLAB, L::Metal);
    ends(k);
    engine_room(k);
    cargo_hold(k);
    upper_deck(k);
    transfer_station(k);
    let (x0, x1) = PASSAGE;
    let r = Rect::new(x0, STS_RAILS.1 + STS_WALK, x1, HULL.y0);
    k.with(Stair, |b| stair(b, r, DECK_Z, STS_SILL.1, Dir::South));
    quarters(k);
}

/// How far the bow reaches past the forecastle's rail at its deck.
const BOW: f32 = 25.04;

/// Half the ship's breadth `x` metres ahead of the rails at the bow's deck, and abaft them at the stern's (the curves
/// `bow` and `stern` in assets/maps/harbour_front/ship.py at those heights).
fn bow_half(x: f32) -> f32 {
    15.0 * (1.0 - (x / BOW).clamp(0.0, 1.0).powf(2.7))
}

fn stern_half(x: f32) -> f32 {
    15.0 * (1.0 - (x / 5.4).clamp(0.0, 1.0).powf(2.5)).powf(1.0 / 6.0)
}

/// The bow and the stern past the rails: a landing for whoever jets over them, with the bulwark round it.
fn ends(k: &mut Kit) {
    let mid = (HULL.y0 + HULL.y1) / 2.0;
    let mut step = |x0: f32, x1: f32, wide: f32, next: f32, z: (f32, f32), wall: f32| {
        let at = |a: f32, b: f32| Rect::new(x0, mid + a, x1, mid + b);
        k.solid(ShipEnd, at(-wide, wide), z.0, z.1, L::Metal);
        if x0 < HULL.x0 {
            // the water beside the rounded stern, closed along its steps up to the clips round the ship
            let half = HULL.y1 - mid;
            for r in [at(-half, -wide - 0.1), at(wide + 0.1, half + 0.3)] {
                if r.y1 > r.y0 {
                    k.clip(r, BOTTOM - 1.0, CEILING);
                }
            }
        }
        let lip = next.min(wide - 0.2).max(0.0);
        if lip == 0.0 && wide > 2.0 {
            // the stern's last step: its bulwark runs across, as thin as it is drawn, not the step's metre deep
            let (a, b) = if x0 < HULL.x0 { (x0, x0 + 0.25) } else { (x1 - 0.25, x1) };
            k.solid(ShipEnd, Rect::new(a, mid - wide, b, mid + wide), z.1, z.1 + wall, L::Metal);
            for r in [at(-wide, -wide + 0.25), at(wide - 0.25, wide)] {
                k.solid(ShipEnd, r, z.1, z.1 + wall, L::Metal);
            }
            return;
        }
        for r in [at(-wide, -lip), at(lip, wide)] {
            k.solid(ShipEnd, r, z.1, z.1 + wall, L::Metal);
        }
    };
    for i in 0..17 {
        let (d, x) = (BOW / 17.0, BOW / 17.0 * i as f32);
        step(HULL.x1 + x, HULL.x1 + x + d, bow_half(x + d * 0.5), bow_half(x + d * 1.5), (9.0, FORECASTLE.1), 1.1);
    }
    for i in 0..5 {
        let x = i as f32 * 1.08;
        let half = |x: f32| if x < 5.4 { stern_half(x) } else { 0.0 };
        step(HULL.x0 - x - 1.08, HULL.x0 - x, half(x + 0.54), half(x + 1.62), (8.0, DECK_Z), 1.0);
    }
}

/// The main engine stands up through the well; its pumps, boiler and generators round it, the control room over it.
fn engine_room(k: &mut Kit) {
    let z = LOWER_Z;
    k.fit(Fit::MainEngine, 178.6, 77.0, z, SOUTH);
    k.fit(Fit::Boiler, 172.6, 68.2, z, EAST);
    k.fit(Fit::Boiler, 172.6, 71.2, z, EAST);
    for (x, y) in [(176.4, 67.9), (179.0, 67.9), (181.6, 67.9)] {
        k.fit(Fit::Pump, x, y, z, NORTH);
    }
    k.fit(Fit::Switchgear, 185.0, 67.8, z, NORTH);
    k.fit(Fit::SparesRack, 189.6, 67.8, z, NORTH);
    k.fit(Fit::Workbench, 190.0, 91.4, z, SOUTH);
    k.fit(Fit::ToolTrolley, 188.6, 89.8, z, SOUTH);
    k.fit(Fit::Papers, 187.0, 84.0, z, SOUTH);
    for (id, x, y) in
        [("genset", 176.0, 90.4), ("genset", 180.4, 90.4), ("compressor", 184.6, 90.4), ("ibc", 172.6, 88.6)]
    {
        k.equipment(id, x, y, z);
    }
    // the control room on the 'tween deck's north side, its window over the engine
    let r = Rect::new(180.0, 88.2, 189.0, 92.4);
    let top = HOLD_Z + 2.9;
    let (door, glass) = (
        Opening::x(r.x1, 89.2, 90.6, HOLD_Z, HOLD_Z + 2.3),
        Opening::y(r.y0, 181.0, 188.2, HOLD_Z + 1.0, HOLD_Z + 2.3),
    );
    k.partition(Line::Y(r.y0), (r.x0, r.x1), (HOLD_Z, top), &[glass]);
    k.partition(Line::X(r.x0), (r.y0, r.y1), (HOLD_Z, top), &[]);
    k.partition(Line::X(r.x1), (r.y0, r.y1), (HOLD_Z, top), &[door]);
    k.pane(&glass, 0.1);
    k.solid(Plating, Rect::new(r.x0 - 0.08, r.y0 - 0.08, r.x1 + 0.08, r.y1), top, top + 0.15, L::Metal);
    for x in [181.2, 184.6] {
        k.fit(Fit::ControlDesk, x, 88.5, HOLD_Z, NORTH);
    }
    k.fit(Fit::Lockers, 181.0, 91.8, HOLD_Z, SOUTH);
    k.fit(Fit::Board, 184.0, 92.3, HOLD_Z + 1.1, SOUTH);
    k.equipment("substation", 172.4, 78.0, HOLD_Z);
    k.equipment("hose_cabinet", 190.8, 67.6, HOLD_Z);
}

/// The boxes in the hold's well are on no list: one has been opened, and somebody was living beside it.
fn cargo_hold(k: &mut Kit) {
    let (l, w, h) = (6.06, super::super::port::BOX_W, super::super::port::BOX_H);
    let z = LOWER_Z;
    for (x, y, z) in [(199.0, 82.6, z), (199.0, 79.9, z), (199.2, 82.6, z + h)] {
        k.solid(BlankBox, Rect::new(x, y, x + l, y + w), z, z + h, L::ContainerBlue);
    }
    for (x, y, t) in [(195.0, 69.0, NORTH), (195.2, 71.0, NORTH), (200.6, 68.2, NORTH), (204.4, 88.6, SOUTH)] {
        k.fit(Fit::Unmarked, x, y, z, t);
    }
    k.fit(Fit::ControlDesk, 207.4, 76.6, z, WEST);
    k.fit(Fit::RadioRack, 207.8, 73.6, z, WEST);
    k.fit(Fit::Bed, 206.6, 91.2, z, SOUTH);
    k.fit(Fit::Kitbag, 205.4, 91.0, z, SOUTH);
    k.fit(Fit::Papers, 205.6, 76.8, z, WEST);
    k.fit(Fit::MedCrates, 194.8, 86.0, z, EAST);
    k.equipment("crates", 196.0, 90.4, z);
    k.equipment("lashing_cage", 200.0, 91.0, z);
    k.equipment("reefer", 200.0, 67.7, HOLD_Z);
    k.equipment("crates", 206.4, 78.6, HOLD_Z);
    k.equipment("pallets", 194.8, 80.4, HOLD_Z);
    k.equipment("ibc", 195.0, 91.0, HOLD_Z);
}

/// The open deck: what the boxes made room for.
fn upper_deck(k: &mut Kit) {
    for (id, x, y, z) in [
        ("lashing_cage", 144., 75., COVER_Z),
        ("twistlock_bin", 151., 81., COVER_Z),
        ("cable_reel", 147., 84., COVER_Z),
        ("hvac", 185., 76., DECK_Z),
        ("pipes", 183.1, 85., DECK_Z),
        ("lashing_cage", 201., 73., DECK_Z),
        ("cable_reel", 204., 79., DECK_Z),
        ("twistlock_bin", 199., 82., DECK_Z),
        ("hose_cabinet", 190., 78.1, DECK_Z),
        ("hvac", 191., 79.3, 15.4),
    ] {
        k.equipment(id, x, y, z);
    }
    // the bosun's store, its doors on the working deck's two sides
    let s = Rect::new(189.6, 78.75, 195.0, 85.4);
    k.room(
        s,
        (DECK_Z, 15.1),
        Skin::Insulated,
        &[
            (Opening::x(s.x0, 79.4, 80.8, DECK_Z, DECK_Z + 2.3), Hole::Door),
            (Opening::x(s.x0, 82.2, 84.4, DECK_Z + 1.1, DECK_Z + 2.1), Hole::Glass),
            (Opening::y(s.y1, 192.2, 193.5, DECK_Z, DECK_Z + 2.3), Hole::Door),
            (Opening::y(s.y0, 191.4, 194.2, DECK_Z + 1.1, DECK_Z + 2.1), Hole::Glass),
        ],
    );
    k.roof(s, 15.1, FrontRole::FlatRoof);
    k.fit(Fit::SparesRack, 194.0, 79.0, DECK_Z, WEST);
    k.fit(Fit::Workbench, 194.0, 81.9, DECK_Z, WEST);
    k.fit(Fit::Shelves, 189.9, 84.7, DECK_Z, SOUTH);
    k.fit(Fit::Kitbag, 191.2, 81.2, DECK_Z, EAST);
    for (x, y, t) in [(181.6, 79.0, EAST), (206.0, 84.6, WEST), (198.4, 68.4, SOUTH)] {
        k.fit(Fit::Winch, x, y, DECK_Z, t);
    }
    for (x, y) in [(181.4, 74.4), (186.4, 87.6), (196.4, 74.6), (207.0, 70.4), (196.6, 90.0)] {
        k.fit(Fit::Vent, x, y, DECK_Z, SOUTH);
    }
    for x in [142.0, 170.2, 190.0, 219.4] {
        for y in [65.3, 94.1] {
            k.fit(Fit::Bitts, x, y, DECK_Z, SOUTH);
        }
    }
    // the bow: windlasses, reels, a store
    let z = FORECASTLE.1;
    k.fit(Fit::Windlass, 246.0, 73.6, z, WEST);
    k.fit(Fit::Windlass, 246.0, 83.2, z, WEST);
    for (x, y) in [(230., 76.), (230., 83.)] {
        k.equipment("cable_reel", x, y, z);
    }
    for y in [66.4, 93.0] {
        k.fit(Fit::Bitts, 243.0, y, z, SOUTH);
        k.fit(Fit::Bitts, 250.0, y, z, SOUTH);
    }
    k.fit(Fit::Vent, 251.0, 79.6, z, SOUTH);
}

/// The diversion to Berth 0 ran as refrigerated freight. The portable
/// sampling room replaces three rows of cargo and has three walk-through exits.
fn transfer_station(k: &mut Kit) {
    let z = COVER_Z;
    let r = Rect::new(170., 70., 179.4, 76.4);
    let top = z + 2.99;
    k.room(
        r,
        (z, top),
        Skin::Insulated,
        &[
            (Opening::x(r.x0, 72.25, 74.15, z, z + 2.36), Hole::Door),
            (Opening::x(r.x1, 72.25, 74.15, z, z + 2.36), Hole::Door),
            (Opening::y(r.y1, 175.45, 177.15, z, z + 2.36), Hole::Door),
            (Opening::y(r.y1, 171.45, 174.35, z + 1.05, z + 2.13), Hole::Glass),
            (Opening::y(r.y0, 174.6, 178.4, z + 1.22, z + 2.14), Hole::Glass),
        ],
    );
    k.roof(r, top, FlatRoof);
    k.fit(Fit::ColdShelf, 170.38, 70.28, z, NORTH);
    k.fit(Fit::Fridge, 172.94, 70.27, z, NORTH);
    k.fit(Fit::Sink, 175.5, 70.24, z, NORTH);
    k.fit(Fit::MedCrates, 177.45, 70.4, z, NORTH);
    k.fit(Fit::ControlDesk, 171.45, 75.2, z, SOUTH);
    k.fit(Fit::RadioRack, 178.18, 74.62, z, WEST);
    k.fit(Fit::Papers, 173.7, 74.1, z, SOUTH);
    k.fit(Fit::Condenser, 171.2, 73.6, top + 0.3, SOUTH);
    k.show(Sign(Plate::Cold), Rect::new(171.0, 69.70, 173.4, 69.83), z + 1.19, z + 2.36);
    // Bridge the 1 m expansion seams. Leave the old fore-and-aft
    // service lane and its loose loot clear to the south.
    for x in [154.5, 167.7] {
        for y in [72.15, 84.34] {
            k.solid(Plating, Rect::new(x, y, x + 1., y + 2.2), z - 0.155, z, L::Metal);
        }
    }
    for (r, dir) in [
        (Rect::new(140.5, 72.15, 142.3, 74.35), Dir::East),
        (Rect::new(180.9, 72.55, 182.6, 74.35), Dir::West),
        (Rect::new(180.9, 84.34, 182.6, 86.54), Dir::West),
        (Rect::new(206.6, 72.15, 208.3, 74.35), Dir::East),
        (Rect::new(220.5, 72.15, 222.2, 74.35), Dir::West),
    ] {
        k.with(Stair, |b| stair(b, r, DECK_Z, z, dir));
    }
    // A dismantled reefer at the aft end, its machinery on the cover.
    k.frame_box(Rect::new(144.0, 70.16, 150.06, 72.60), z);
    k.fit(Fit::Condenser, 144.42, 70.55, z, NORTH);
    k.fit(Fit::ToolTrolley, 151.6, 70.66, z, WEST);
    k.fit(Fit::Welder, 152.85, 71.62, z, WEST);
    k.fit(Fit::SparesRack, 157.5, 70.04, z, NORTH);
    k.fit(Fit::Pump, 162.6, 74.95, z, SOUTH);
    k.fit(Fit::Unmarked, 157.45, 85.27, z, SOUTH);
    k.fit(Fit::Batteries, 173.2, 86.0, z, SOUTH);
    // The bow's open rescue station breaks up the empty approach to the stairs.
    k.fit(Fit::Winch, 212.1, 69.08, z, NORTH);
    k.fit(Fit::MedCrates, 216.84, 70.32, z, NORTH);
    k.fit(Fit::Winch, 215.4, 84.6, z, SOUTH);
    k.fit(Fit::Vent, 211.45, 85.17, z, SOUTH);
    k.fit(Fit::Kitbag, 212.9, 84.42, z, SOUTH);
}

/// The stores gangway, aft of the east crane: the way aboard nobody watches.
pub(super) fn stores_gangway(k: &mut Kit) {
    let (g, f, h) = (STORES_WAY, STORES_FOOT, STORES_HEAD);
    k.solid(Landing, f, -DECK_SLAB, 0.0, L::Metal);
    k.with(Gangway, |b| stair(b, g, 0.0, DECK_Z, Dir::West));
    k.solid(Landing, h, DECK_Z - DECK_SLAB, DECK_Z, L::Metal);
    let low = BOTTOM - 1.0;
    k.stair_rail(g, Dir::West, h);
    k.solid(StoreRail, Rect::new(h.x0, h.y0, g.x0, h.y0 + 0.1), DECK_Z, DECK_Z + 1.0, L::Metal);
    k.solid(StoreRail, Rect::new(h.x0 - 0.1, h.y0, h.x0, HULL.y0), DECK_Z, DECK_Z + 1.0, L::Metal);
    k.clip(Rect::new(f.x1, QUAY_EDGE + 0.6, f.x1 + 0.3, f.y1), low, QUAY_CLIP_H);
    k.solid(StoreRail, Rect::new(f.x1 - 0.1, QUAY_EDGE + 0.6, f.x1, f.y1), 0.0, 1.0, L::Metal);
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
    galley(k);
    cabins(k);
    bridge(k);
}

/// The mess and the galley: the last meal is still on the tables.
fn galley(k: &mut Kit) {
    let z = DECK_Z;
    let hatch = Opening::y(84.0, 130.0, 134.0, z + 1.05, z + 2.1);
    k.partition(Line::Y(84.0), (127.2, 136.8), (z, 14.5), &[hatch, Opening::y(84.0, 127.8, 129.2, z, z + 2.25)]);
    for y in [71.4, 75.0] {
        k.solid(MessTable, Rect::new(130.2, y, 133.8, y + 1.35), z, z + 0.9, L::Metal);
    }
    k.fit(Fit::Sofa, 134.4, 70.5, z, NORTH);
    k.fit(Fit::CoatRack, 127.4, 73.0, z, EAST);
    k.equipment("vending", 127.5, 76.4, z);
    k.fit(Fit::Papers, 130.0, 77.4, z, SOUTH);
    k.fit(Fit::Range, 130.0, 88.8, z, SOUTH);
    k.fit(Fit::Range, 131.9, 88.8, z, SOUTH);
    k.fit(Fit::Sink, 134.0, 88.9, z, SOUTH);
    k.fit(Fit::Fridge, 127.4, 88.8, z, EAST);
    k.fit(Fit::Fridge, 127.4, 87.8, z, EAST);
    k.fit(Fit::Counter, 130.6, 84.2, z, NORTH);
    k.fit(Fit::Shelves, 136.2, 84.6, z, WEST);
}

/// Four cabins, left in a hurry: the captain's is the one with a desk.
fn cabins(k: &mut Kit) {
    let z = 14.8;
    let top = 17.3;
    for y in [78.0, 81.75] {
        for x in [127.25, 133.0] {
            k.solid(Bulkhead, Rect::new(x, y, x + 3.75, y + 0.25), z, top, L::Wall);
        }
    }
    for (x, gaps) in [(131.0, [(72.6, 74.0), (84.6, 86.0)]), (133.0, [(76.0, 77.4), (87.2, 88.6)])] {
        for (g, (y0, y1)) in gaps.into_iter().zip([(70.25, 78.0), (82.0, 89.75)]) {
            k.partition(Line::X(x), (y0, y1), (z, top), &[Opening::x(x, g.0, g.1, z, z + 2.2)]);
        }
    }
    for (x, y) in [(127.4, 75.6), (135.6, 70.6), (127.4, 87.4)] {
        k.solid(Bunk, Rect::new(x, y, x + 1.0, y + 2.2), z, 16.65, L::Metal);
    }
    k.fit(Fit::Lockers, 127.4, 71.0, z, EAST);
    k.fit(Fit::Lockers, 136.2, 73.2, z, WEST);
    k.fit(Fit::Lockers, 127.4, 82.2, z, EAST);
    k.fit(Fit::Desk, 133.4, 70.4, z, NORTH);
    k.fit(Fit::Desk, 128.8, 88.9, z, SOUTH);
    k.fit(Fit::Kitbag, 129.4, 76.8, z, EAST);
    k.fit(Fit::Kitbag, 134.4, 75.2, z, SOUTH);
    k.fit(Fit::Papers, 128.9, 74.2, z, SOUTH);
    // the captain's
    k.fit(Fit::Bed, 134.5, 82.2, z, NORTH);
    k.fit(Fit::Desk, 135.8, 85.4, z, WEST);
    k.fit(Fit::Chair, 135.0, 85.9, z, EAST);
    k.fit(Fit::Safe, 135.9, 89.0, z, SOUTH);
    k.fit(Fit::Papers, 133.8, 84.4, z, SOUTH);
    k.fit(Fit::Plant, 133.3, 89.0, z, SOUTH);
}

/// The bridge, and behind its back wall the communications room: the set is still keyed.
fn bridge(k: &mut Kit) {
    let z = 17.6;
    for y in [72.0, 85.4] {
        k.solid(Console, Rect::new(134.7, y, 135.8, y + 3.2), z, 18.9, L::Metal);
    }
    k.fit(Fit::ControlDesk, 134.6, 76.0, z, WEST);
    k.fit(Fit::Radar, 134.8, 82.2, z, WEST);
    k.fit(Fit::Radar, 134.8, 83.4, z, WEST);
    k.fit(Fit::ChartTable, 130.6, 74.6, z, EAST);
    k.fit(Fit::Cabinets, 127.4, 72.0, z, EAST);
    k.fit(Fit::MapBoard, 127.4, 74.4, z + 0.9, EAST);
    k.fit(Fit::Papers, 132.4, 78.0, z, SOUTH);
    k.partition(Line::Y(83.2), (127.2, 131.6), (z, 20.7), &[Opening::y(83.2, 129.6, 131.0, z, z + 2.3)]);
    k.partition(Line::X(131.6), (83.2, 89.8), (z, 20.7), &[]);
    k.fit(Fit::RadioRack, 127.4, 84.0, z, EAST);
    k.fit(Fit::RadioRack, 127.4, 88.2, z, EAST);
    k.fit(Fit::ControlDesk, 128.4, 88.8, z, SOUTH);
    k.fit(Fit::Chair, 129.4, 87.9, z, NORTH);
    k.fit(Fit::Papers, 129.8, 85.8, z, SOUTH);
}
