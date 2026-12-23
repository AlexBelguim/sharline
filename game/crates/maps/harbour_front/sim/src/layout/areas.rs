//! The ground the port grew into for V2 (design/maps/harbour_front/V2.md): the staff district behind the street, the
//! Backreach behind the quay cranes, Berth 0 at the quay's blind end, and what the yard block gained: the Cold Row, the
//! Box Clinic and the gantry's stair tower.
use super::fit::{EAST, Fit, NORTH, SOUTH, WEST};
use super::*;
use FrontRole::*;

// ---------------------------------------------------------------------------------------------- the staff district
pub(crate) const STAFF: Rect = Rect::new(105.0, SOUTH_EDGE, 165.0, -18.0);
pub(crate) const CANTEEN: Rect = Rect::new(108.0, -36.0, 128.0, -24.0);
pub const CANTEEN_H: f32 = 4.2;
pub(crate) const LOCKERS: Rect = Rect::new(108.0, -55.0, 124.0, -43.0);
const CAR_PARK: Rect = Rect::new(131.0, -46.0, 163.0, -20.0);
const SUBSTATION: Rect = Rect::new(144.0, -59.5, 164.5, -48.5);
const SWITCH_HOUSE: Rect = Rect::new(157.5, -59.0, 164.0, -50.0);

pub(super) fn staff(k: &mut Kit) {
    let mut plan = FloorPlan::new(STAFF, L::Concrete);
    plan.patch(CAR_PARK, L::Asphalt);
    plan.patch(Rect::new(137.0, CAR_PARK.y1, 147.0, STAFF.y1), L::Asphalt);
    plan.patch(Rect::new(125.0, -59.9, 143.0, -47.0), L::Gravel);
    plan.patch(Rect::new(109.0, -23.0, 127.0, -18.1), L::Paving);
    plan.patch(SUBSTATION, L::Gravel);
    for r in [SWITCH_HOUSE, CANTEEN, LOCKERS] {
        plan.patch(r, L::Floor);
    }
    k.ground(&plan);

    // the canteen, the Bait Box: tables in front, the kitchen behind its hatch
    let c = CANTEEN;
    let hatch = Opening::y(-32.2, 112.0, 118.0, 1.1, 2.3);
    k.room(
        c,
        (0.0, CANTEEN_H),
        Skin::Block,
        &[
            (Opening::y(c.y1, 116.6, 119.4, 0.0, 2.5), Hole::Door),
            (Opening::y(c.y1, 109.4, 115.2, 0.9, 2.6), Hole::Glass),
            (Opening::y(c.y1, 120.8, 126.6, 0.9, 2.6), Hole::Glass),
            (Opening::x(c.x0, -31.0, -26.0, 0.9, 2.6), Hole::Glass),
            (Opening::x(c.x1, -30.0, -28.4, 0.0, 2.4), Hole::Door),
            (Opening::y(c.y0, 124.6, 126.0, 0.0, 2.4), Hole::Door),
            (Opening::y(c.y0, 110.0, 113.0, 1.4, 2.4), Hole::Glass),
        ],
    );
    k.partition(Line::Y(-32.2), (c.x0, c.x1), (0.0, CANTEEN_H), &[hatch, Opening::y(-32.2, 123.0, 124.4, 0.0, 2.4)]);
    k.roof(c, CANTEEN_H, FrontRole::FlatRoof);
    k.solid(Awning, Rect::new(114.6, c.y1 + 0.15, 121.4, c.y1 + 2.3), 2.9, 3.1, L::Roof);
    k.show(Sign(Plate::Canteen), Rect::new(115.6, c.y1 + 0.16, 120.4, c.y1 + 0.28), 3.2, 4.1);
    for x in [109.2, 113.0, 119.8, 123.6] {
        for y in [-27.2, -30.6] {
            k.fit(Fit::MessTable, x, y, 0.0, SOUTH);
        }
    }
    k.fit(Fit::Counter, 112.0, -32.0, 0.0, NORTH);
    k.fit(Fit::Counter, 115.0, -32.0, 0.0, NORTH);
    k.fit(Fit::Range, 112.4, -35.8, 0.0, NORTH);
    k.fit(Fit::Range, 114.4, -35.8, 0.0, NORTH);
    k.fit(Fit::Sink, 117.2, -35.8, 0.0, NORTH);
    k.fit(Fit::Fridge, 119.8, -35.8, 0.0, NORTH);
    k.fit(Fit::Fridge, 120.8, -35.8, 0.0, NORTH);
    k.fit(Fit::ColdShelf, 108.2, -35.4, 0.0, EAST);
    k.fit(Fit::Board, 120.0, -32.1, 1.1, NORTH);
    k.fit(Fit::CoatRack, 125.8, -24.65, 0.0, SOUTH);
    k.fit(Fit::Papers, 118.0, -27.0, 0.0, EAST);
    k.equipment("vending", 108.4, -25.1, 0.0);

    // the changing rooms: lockers, the shift board nobody wiped, the showers and the drying room
    let w = LOCKERS;
    k.room(
        w,
        (0.0, 3.8),
        Skin::Block,
        &[
            (Opening::y(w.y1, 110.0, 111.6, 0.0, 2.4), Hole::Door),
            (Opening::x(w.x1, -48.4, -46.8, 0.0, 2.4), Hole::Door),
            (Opening::y(w.y1, 113.6, 121.6, 1.7, 2.6), Hole::Glass),
            (Opening::y(w.y0, 110.0, 114.0, 2.0, 2.8), Hole::Glass),
            (Opening::y(w.y0, 118.0, 122.0, 2.0, 2.8), Hole::Glass),
        ],
    );
    k.partition(
        Line::Y(-50.4),
        (w.x0, w.x1),
        (0.0, 3.8),
        &[Opening::y(-50.4, 112.4, 113.8, 0.0, 2.4), Opening::y(-50.4, 121.0, 122.4, 0.0, 2.4)],
    );
    k.partition(Line::X(117.2), (w.y0, -50.4), (0.0, 3.8), &[]);
    k.roof(w, 3.8, FrontRole::FlatRoof);
    k.show(Sign(Plate::Lockers), Rect::new(108.6, w.y1 + 0.16, 109.8, w.y1 + 0.26), 1.4, 2.4);
    for x in [113.4, 115.3, 117.2, 119.1] {
        k.fit(Fit::Lockers, x, -46.9, 0.0, SOUTH);
        k.fit(Fit::Lockers, x, -46.3, 0.0, NORTH);
    }
    for x in [114.0, 117.6] {
        k.equipment("bench", x, -48.9, 0.0);
        k.equipment("bench", x, -44.5, 0.0);
    }
    k.fit(Fit::MapBoard, 108.2, -47.6, 1.0, EAST);
    k.fit(Fit::Board, 108.2, -49.6, 1.1, EAST);
    k.fit(Fit::Kitbag, 115.9, -48.4, 0.0, SOUTH);
    k.fit(Fit::Kitbag, 119.4, -45.2, 0.0, WEST);
    k.fit(Fit::Papers, 109.6, -48.6, 0.0, SOUTH);
    k.fit(Fit::Showers, 108.4, -54.8, 0.0, NORTH);
    k.fit(Fit::Showers, 111.6, -54.8, 0.0, NORTH);
    k.fit(Fit::Sink, 115.0, -54.8, 0.0, NORTH);
    k.fit(Fit::Washer, 117.6, -54.8, 0.0, NORTH);
    k.fit(Fit::Washer, 119.2, -54.8, 0.0, NORTH);
    k.fit(Fit::CoatRack, 121.6, -54.8, 0.0, NORTH);

    // the way in from the depots past the time clock
    for y in [-56.8, -54.4, -52.0] {
        k.fit(Fit::Turnstile, 105.6, y, 0.0, EAST);
    }
    // the port's substation: two transformers behind a fence, the switch house, and one cable no plan shows
    let s = SUBSTATION;
    for r in [
        Rect::new(s.x0, s.y1 - 0.2, 149.0, s.y1),
        Rect::new(153.0, s.y1 - 0.2, s.x1, s.y1),
        Rect::new(s.x0, s.y0, s.x0 + 0.2, s.y1 - 0.2),
    ] {
        k.clip(r, 0.0, edges::PALISADE_H);
        k.show(Pales { mesh: false }, r, 0.0, edges::PALISADE_H);
    }
    k.fit(Fit::Transformer, 145.4, -57.8, 0.0, NORTH);
    k.fit(Fit::Transformer, 150.4, -57.8, 0.0, NORTH);
    let h = SWITCH_HOUSE;
    k.room(
        h,
        (0.0, 3.4),
        Skin::Bunker,
        &[
            (Opening::x(h.x0, -54.4, -52.8, 0.0, 2.4), Hole::Door),
            (Opening::y(h.y1, 159.0, 162.0, 1.6, 2.4), Hole::Glass),
        ],
    );
    k.roof(h, 3.4, FrontRole::FlatRoof);
    k.show(Sign(Plate::Danger), Rect::new(h.x0 - 0.26, -52.4, h.x0 - 0.16, -51.4), 1.3, 2.3);
    for y in [-58.6, -55.3] {
        k.fit(Fit::Switchgear, 163.0, y, 0.0, WEST);
    }
    k.fit(Fit::Batteries, 157.8, -58.6, 0.0, EAST);
    k.fit(Fit::Desk, 158.0, -51.0, 0.0, SOUTH);
    k.fit(Fit::Papers, 159.8, -54.0, 0.0, SOUTH);
    k.fit(Fit::Board, 159.4, -58.78, 1.1, NORTH);
    // the car park's edge and a smokers' corner
    for (id, x, y) in [
        ("ev_charger", 131.2, -30.0),
        ("ev_charger", 131.2, -35.5),
        ("ev_charger", 131.2, -41.0),
        ("street_lamp", 146.0, -33.4),
        ("bus_shelter", 125.8, -21.2),
        ("litter_bin", 124.8, -20.8),
        ("wheelie_bins", 121.2, -38.2),
        ("gas_cage", 118.6, -37.4),
        ("skip", 126.6, -46.0),
        ("pallets", 125.2, -42.0),
        ("tree_round", 127.0, -57.5),
        ("tree_blossom", 134.5, -57.0),
        ("bush_round", 139.8, -51.0),
        ("bench", 133.0, -50.6),
        ("hydrant", 130.2, -19.4),
        ("hedge", 110.0, -19.4),
        ("hedge", 113.0, -19.4),
        ("hedge", 121.6, -19.4),
        ("planter", 106.0, -21.0),
        ("toilet", 141.8, -47.2),
    ] {
        k.equipment(id, x, y, 0.0);
    }
}

// ---------------------------------------------------------------------------------------------- the Backreach
pub(crate) const WORKSHOP: Rect = Rect::new(172.0, 11.0, 196.0, 27.0);
pub const WORKSHOP_H: f32 = 8.0;
const LASHERS: Rect = Rect::new(215.0, 11.0, 226.0, 18.0);
/// The spare boom section, set down on trestles: its footprint and heights.
const BOOM: (Rect, f32, f32) = (Rect::new(200.0, 29.4, 224.0, 31.8), 0.7, 3.1);

pub(super) fn backreach(k: &mut Kit) {
    let mut plan = FloorPlan::new(BACKREACH, L::Asphalt);
    plan.patch(WORKSHOP, L::Floor);
    plan.patch(LASHERS, L::Floor);
    plan.patch(Rect::new(198.0, 26.0, 227.0, 35.0), L::Concrete);
    k.ground(&plan);
    k.ground(&FloorPlan::new(BACK_LANE, L::Asphalt));

    // the crane workshop: machine tools along the walls, a spreader and a bogie on the floor, the foreman's deck
    let w = WORKSHOP;
    let holes = [
        (Opening::x(w.x0, 16.0, 21.0, 0.0, 4.8), Hole::Roller),
        (Opening::y(w.y1, 176.0, 181.0, 0.0, 4.8), Hole::Roller),
        (Opening::y(w.y1, 186.0, 191.0, 0.0, 4.8), Hole::Roller),
        (Opening::x(w.x1, 19.6, 21.2, 0.0, 2.4), Hole::Door),
        (Opening::x(w.x1, 12.0, 17.0, 4.6, 6.2), Hole::Glass),
        (Opening::y(w.y0, 175.0, 185.0, 5.0, 6.6), Hole::Glass),
        (Opening::x(w.x0, 12.6, 14.0, 0.0, 2.4), Hole::Door),
    ];
    k.room(w, (0.0, WORKSHOP_H), Skin::Sheet, &holes);
    k.solid(DepotRoof, w.grow(0.5), WORKSHOP_H, WORKSHOP_H + ROOF_T, L::Roof);
    k.clip(w.grow(0.5), WORKSHOP_H + ROOF_T, CEILING);
    k.show(Sign(Plate::Workshop), Rect::new(w.x0 - 0.28, 22.0, w.x0 - 0.16, 25.0), 2.2, 3.6);
    let deck = Rect::new(186.0, 11.2, 195.8, 15.4);
    k.solid(StoreDeck, deck, 3.0, 3.3, L::Metal);
    for (x, y) in [(186.0, 15.2), (190.8, 15.2)] {
        k.solid(StorePost, Rect::new(x, y, x + 0.2, y + 0.2), 0.0, 3.0, L::Metal);
    }
    k.solid(StoreRail, Rect::new(186.0, 15.3, 195.8, 15.4), 3.3, 4.3, L::Metal);
    k.with(Stair, |b| stair(b, Rect::new(180.2, 11.2, 186.0, 12.6), 0.0, 3.3, Dir::East));
    k.solid(StoreRail, Rect::new(186.0, 12.6, 186.1, 15.3), 3.3, 4.3, L::Metal);
    k.fit(Fit::Desk, 193.2, 11.4, 3.3, NORTH);
    k.fit(Fit::Chair, 193.7, 12.5, 3.3, SOUTH);
    k.fit(Fit::Cabinets, 190.6, 11.3, 3.3, NORTH);
    k.fit(Fit::MapBoard, 187.6, 11.2, 4.3, NORTH);
    k.fit(Fit::Papers, 189.0, 13.0, 3.3, SOUTH);
    k.fit(Fit::Workbench, 172.3, 22.0, 0.0, EAST);
    k.fit(Fit::Workbench, 172.3, 24.4, 0.0, EAST);
    k.fit(Fit::Lathe, 187.4, 11.4, 0.0, NORTH);
    k.fit(Fit::Press, 190.8, 11.4, 0.0, NORTH);
    k.fit(Fit::Drill, 192.8, 11.4, 0.0, NORTH);
    k.fit(Fit::SparesRack, 174.2, 11.3, 0.0, NORTH);
    k.fit(Fit::SparesRack, 176.8, 11.3, 0.0, NORTH);
    k.fit(Fit::SpareSpreader, 177.0, 17.2, 0.0, SOUTH);
    k.fit(Fit::CraneBogie, 187.0, 18.4, 0.0, SOUTH);
    k.fit(Fit::HookBlock, 184.4, 24.8, 0.0, SOUTH);
    k.fit(Fit::Engine, 192.6, 23.4, 0.0, WEST);
    k.fit(Fit::ToolTrolley, 183.8, 17.4, 0.0, EAST);
    k.fit(Fit::ToolTrolley, 190.6, 21.4, 0.0, SOUTH);
    k.fit(Fit::Welder, 185.2, 21.6, 0.0, WEST);
    k.fit(Fit::Lockers, 195.3, 17.2, 0.0, WEST);

    // the lashers' hut: a card game, their lockers, the rota
    let h = LASHERS;
    k.room(
        h,
        (0.0, 3.4),
        Skin::Block,
        &[
            (Opening::y(h.y1, 217.0, 218.6, 0.0, 2.4), Hole::Door),
            (Opening::x(h.x0, 12.6, 14.0, 0.0, 2.4), Hole::Door),
            (Opening::y(h.y1, 220.0, 225.0, 1.0, 2.3), Hole::Glass),
        ],
    );
    k.roof(h, 3.4, FrontRole::FlatRoof);
    k.show(Sign(Plate::Lashers), Rect::new(218.9, h.y1 + 0.16, 219.9, h.y1 + 0.26), 1.4, 2.4);
    k.fit(Fit::MessTable, 221.4, 13.6, 0.0, SOUTH);
    for x in [216.2, 218.1, 220.0] {
        k.fit(Fit::Lockers, x, 11.2, 0.0, NORTH);
    }
    k.fit(Fit::Sink, 224.2, 11.2, 0.0, NORTH);
    k.fit(Fit::CoatRack, 225.4, 14.0, 0.0, WEST);
    k.fit(Fit::Board, 219.0, 17.8, 1.2, SOUTH);
    k.fit(Fit::Kitbag, 219.6, 15.6, 0.0, EAST);

    // the yard behind the cranes
    let (b, z0, z1) = BOOM;
    k.solid(BoomSection, b, z0, z1, L::Accent);
    for x in [202.0, 211.5, 221.0] {
        k.solid(Trestle, Rect::new(x, b.y0 + 0.2, x + 0.8, b.y1 - 0.2), 0.0, z0, L::Wall);
    }
    for (i, r) in [Rect::new(178.0, 34.0, 190.0, 38.0), Rect::new(178.4, 34.2, 190.4, 38.2)].into_iter().enumerate() {
        let z = COVER_H * i as f32;
        k.solid(HatchCover, r, z, z + COVER_H, L::Metal);
    }
    k.fit(Fit::SpareSpreader, 199.0, 37.0, 0.0, SOUTH);
    k.fit(Fit::SpareSpreader, 207.0, 37.4, 0.0, SOUTH);
    k.fit(Fit::HookBlock, 216.0, 36.0, 0.0, SOUTH);
    for (id, x, y) in [
        ("reach_stacker", 199.2, 18.6),
        ("substation", 203.0, 9.0),
        ("substation", 206.4, 9.0),
        ("genset", 210.0, 9.2),
        ("cable_reel", 227.2, 12.0),
        ("cable_reel", 227.2, 14.2),
        ("light_tower", 225.6, 24.0),
        ("tyre_stack", 197.4, 25.6),
        ("tyre_stack", 197.4, 27.2),
        ("gas_cage", 169.6, 10.0),
        ("ibc", 167.6, 9.0),
        ("fuel_bowser", 166.8, 29.6),
        ("service_van", 167.0, 36.6),
        ("pallets", 192.6, 29.0),
        ("pallets", 194.2, 29.0),
        ("crates", 193.0, 31.0),
        ("lashing_cage", 214.4, 21.0),
        ("twistlock_bin", 217.4, 21.0),
        ("twistlock_bin", 219.0, 21.0),
        ("compressor", 183.0, 29.0),
        ("toilet", 228.4, 20.0),
        ("flatrack", 237.0, 35.0),
        ("drums", 246.0, 35.0),
        ("drums", 247.6, 35.2),
        ("jersey_barrier", 250.0, 41.0),
        ("skip", 221.0, 39.6),
    ] {
        k.equipment(id, x, y, 0.0);
    }
}

// ---------------------------------------------------------------------------------------------- Berth 0
/// The blockhouse nobody signs for, and the pit inside it that the boxes go down into.
pub(crate) const BLOCKHOUSE: Rect = Rect::new(263.0, 42.0, 286.0, 58.0);
pub const BLOCKHOUSE_H: f32 = 6.4;
pub(crate) const PIT: Rect = Rect::new(267.6, 43.8, 285.7, 55.6);
pub const PIT_Z: f32 = -4.2;
/// The pit for the art (the sea is cut open round it).
pub const PIT_BOX: [f32; 4] = [PIT.x0, PIT.y0, PIT.x1, PIT.y1];

pub(super) fn berth0(k: &mut Kit) {
    for r in BERTH0.subtract(&PIT) {
        let look = if r.x0 < BLOCKHOUSE.x0 { L::Concrete } else { L::Floor };
        k.solid(Ground, r, PIT_Z - 0.6, 0.0, look);
    }
    k.solid(Ground, PIT, PIT_Z - 0.6, PIT_Z, L::Floor);
    // the pit's sides, as the ground round it shows them
    for (r, along_x) in [
        (Rect::new(PIT.x0, PIT.y0 - 0.02, PIT.x1, PIT.y0), true),
        (Rect::new(PIT.x0, PIT.y1, PIT.x1, PIT.y1 + 0.02), true),
        (Rect::new(PIT.x0 - 0.02, PIT.y0, PIT.x0, PIT.y1), false),
        (Rect::new(PIT.x1, PIT.y0, PIT.x1 + 0.02, PIT.y1), false),
    ] {
        k.show(PitSide { along_x }, r, PIT_Z, 0.0);
    }
    let b = BLOCKHOUSE;
    k.room(
        b,
        (0.0, BLOCKHOUSE_H),
        Skin::Bunker,
        &[
            (Opening::x(b.x0, 50.0, 51.6, 0.0, 2.4), Hole::Door),
            (Opening::x(b.x0, 44.0, 48.0, 0.0, 4.4), Hole::Roller),
            (Opening::y(b.y1, 279.0, 280.6, 0.0, 2.4), Hole::Door),
            (Opening::y(b.y1, 268.0, 274.0, 4.4, 5.4), Hole::Glass),
            (Opening::x(b.x1, 46.0, 52.0, 4.4, 5.4), Hole::Glass),
        ],
    );
    k.roof(b, BLOCKHOUSE_H, FrontRole::FlatRoof);
    k.show(Sign(Plate::Zero), Rect::new(b.x0 - 0.28, 52.6, b.x0 - 0.16, 54.6), 1.4, 3.0);
    // down: a stair along the south wall, a second one at the north-east; a rail round the edge
    let run = Rect::new(267.6, 43.8, 275.2, 45.4);
    k.with(Stair, |w| stair(w, run, PIT_Z, 0.0, Dir::West));
    let back = Rect::new(276.6, 54.0, 284.2, 55.6);
    k.with(Stair, |w| stair(w, back, PIT_Z, 0.0, Dir::East));
    k.solid(Landing, Rect::new(284.2, 54.0, 285.7, 55.6), -0.3, 0.0, L::Metal);
    for r in [Rect::new(PIT.x0 - 0.1, 45.4, PIT.x0, PIT.y1), Rect::new(PIT.x0, PIT.y1, 284.2, PIT.y1 + 0.1)] {
        k.solid(StoreRail, r, 0.0, 1.0, L::Metal);
    }
    // the shipments: three boxes with no marks on them, one open, and the doors the rails run on through
    let (l, w, h) = (6.06, super::super::port::BOX_W, super::super::port::BOX_H);
    k.solid(BlankBox, Rect::new(277.4, 46.6, 277.4 + l, 46.6 + w), PIT_Z, PIT_Z + h, L::ContainerBlue);
    k.solid(BlankBox, Rect::new(277.4, 49.6, 277.4 + l, 49.6 + w), PIT_Z, PIT_Z + h, L::ContainerBlue);
    k.solid(BlankBox, Rect::new(277.8, 46.6, 277.8 + l, 46.6 + w), PIT_Z + h, PIT_Z + 2.0 * h, L::ContainerBlue);
    k.show(TunnelDoor, Rect::new(277.2, 43.8, 282.2, 43.95), PIT_Z, PIT_Z + 3.6);
    k.fit(Fit::Unmarked, 269.0, 50.4, PIT_Z, EAST);
    k.fit(Fit::Unmarked, 271.0, 51.8, PIT_Z, SOUTH);
    k.fit(Fit::Unmarked, 271.4, 53.6, PIT_Z, SOUTH);
    k.fit(Fit::ControlDesk, 268.0, 47.0, PIT_Z, EAST);
    k.fit(Fit::Batteries, 268.0, 53.6, PIT_Z, SOUTH);
    k.fit(Fit::Papers, 270.2, 47.6, PIT_Z, EAST);
    // the gallery above: who was let in, and what they took out
    k.fit(Fit::Desk, 263.6, 56.8, 0.0, SOUTH);
    k.fit(Fit::RadioRack, 265.6, 57.2, 0.0, SOUTH);
    k.fit(Fit::Switchgear, 270.0, 57.0, 0.0, SOUTH);
    k.fit(Fit::Safe, 263.3, 53.0, 0.0, EAST);
    k.fit(Fit::Seized, 274.4, 56.4, 0.0, SOUTH);
    // the quay in front of it
    for (id, x, y) in [
        ("jersey_barrier", 258.4, 45.0),
        ("jersey_barrier", 258.4, 53.6),
        ("light_tower", 257.4, 57.6),
        ("cable_reel", 261.0, 55.4),
        ("crates", 268.0, 59.0),
        ("life_ring", 276.0, 60.8),
        ("genset", 282.0, 59.4),
    ] {
        k.equipment(id, x, y, 0.0);
    }
    for x in [259.0, 266.0, 274.0, 282.0] {
        k.solid(Bollard, Rect::new(x - 0.3, QUAY_EDGE - 1.2, x + 0.3, QUAY_EDGE - 0.6), 0.0, 0.6, L::Metal);
    }
}

// ---------------------------------------------------------------------------------------------- the yard block's
/// The Cold Row: an insulated store with reefers racked on its roof, a stair up at its south end.
pub(crate) const COLD: Rect = Rect::new(146.6, 25.8, 153.6, 42.0);
pub const COLD_H: f32 = 3.6;
/// The Box Clinic: an open shed over two repair bays.
pub(crate) const CLINIC: Rect = Rect::new(144.8, 3.0, 154.4, 18.6);
pub const CLINIC_Z: (f32, f32) = (6.6, 6.9);
/// The gantry's stair tower: its west side, its strips, how far a flight rises.
const GANTRY_TOWER: (f32, f32, f32) = (142.7, 19.4, 2.8);

pub(super) fn block_extras(k: &mut Kit) {
    cold_row(k);
    clinic(k);
    gantry_tower(k);
}

fn cold_row(k: &mut Kit) {
    let c = COLD;
    k.room(
        c,
        (0.0, COLD_H),
        Skin::Insulated,
        &[
            (Opening::y(c.y0, 150.6, 152.6, 0.0, 2.6), Hole::Cold),
            (Opening::y(c.y1, 147.4, 149.4, 0.0, 2.6), Hole::Cold),
            (Opening::x(c.x1, 32.0, 35.0, 0.0, 2.8), Hole::Roller),
        ],
    );
    k.partition(Line::Y(36.6), (c.x0, c.x1), (0.0, COLD_H), &[Opening::y(36.6, 149.8, 151.4, 0.0, 2.4)]);
    k.solid(Landing, c.grow(0.15), COLD_H, COLD_H + 0.3, L::Metal);
    let top = COLD_H + 0.3;
    // the rack above: two reefers, the gap between them a way across
    for (x, y) in [(146.8, 36.2), (147.2, 29.0)] {
        k.solid(Equipment("reefer"), Rect::new(x, y, x + 6.06, y + 2.44), top, top + 2.6, L::Metal);
    }
    k.fit(Fit::Condenser, 151.0, 39.8, top, SOUTH);
    k.fit(Fit::Condenser, 147.0, 33.0, top, EAST);
    k.fit(Fit::Condenser, 148.6, 33.0, top, EAST);
    for r in [
        Rect::new(c.x0 - 0.15, 27.4, c.x0 - 0.05, c.y1 + 0.15),
        Rect::new(c.x1 + 0.05, c.y0 - 0.15, c.x1 + 0.15, c.y1 + 0.15),
        Rect::new(c.x0 - 0.05, c.y1 + 0.05, c.x1 + 0.05, c.y1 + 0.15),
        Rect::new(c.x0 - 0.15, c.y0 - 0.15, c.x1 + 0.05, c.y0 - 0.05),
    ] {
        k.solid(StoreRail, r, top, top + 1.0, L::Metal);
    }
    k.with(Stair, |b| stair(b, Rect::new(145.2, 27.0 + 0.4, 146.4, 33.8), 0.0, top, Dir::South));
    k.solid(Landing, Rect::new(145.2, c.y0 - 0.15, c.x0 - 0.15, 27.4), top - 0.3, top, L::Metal);
    k.solid(StoreRail, Rect::new(145.1, c.y0 - 0.15, 145.2, 27.4), top, top + 1.0, L::Metal);
    k.solid(StoreRail, Rect::new(145.2, c.y0 - 0.25, c.x0 - 0.15, c.y0 - 0.15), top, top + 1.0, L::Metal);
    k.show(Sign(Plate::Cold), Rect::new(148.0, c.y0 - 0.28, 150.0, c.y0 - 0.16), 1.2, 2.6);
    // inside: the vaccine shelves, one bay stripped; the medical crates still on their pallets
    for y in [27.0, 29.6, 32.2] {
        k.fit(Fit::ColdShelf, 146.9, y, 0.0, EAST);
    }
    k.fit(Fit::ColdShelf, 152.7, 27.4, 0.0, WEST);
    k.fit(Fit::MedCrates, 151.4, 30.0, 0.0, WEST);
    k.fit(Fit::MedCrates, 147.2, 34.8, 0.0, SOUTH);
    k.fit(Fit::MedCrates, 151.6, 38.0, 0.0, WEST);
    k.fit(Fit::ColdShelf, 146.9, 37.4, 0.0, EAST);
    k.fit(Fit::Desk, 152.6, 39.8, 0.0, WEST);
    k.fit(Fit::Board, 153.36, 37.4, 1.1, WEST);
    k.fit(Fit::Papers, 149.8, 38.4, 0.0, SOUTH);
}

fn clinic(k: &mut Kit) {
    let c = CLINIC;
    for x in [c.x0, c.x1 - 0.3] {
        for y in [c.y0, 10.6, c.y1 - 0.3] {
            k.solid(Post, Rect::new(x, y, x + 0.3, y + 0.3), 0.0, CLINIC_Z.0, L::Metal);
        }
    }
    k.solid(ShedRoof, c.grow(0.4), CLINIC_Z.0, CLINIC_Z.1, L::Roof);
    // its back wall toward the road, with a window's worth of daylight over the benches
    k.with(Wall(Skin::Sheet), |b| {
        b.wall(&WallDef::seg(c.x1 - 0.15, c.y0 + 0.4, c.x1 - 0.15, 10.5, 0.0, 3.2, 0.2).look(L::Metal), &[])
    });
    k.show(Sign(Plate::Clinic), Rect::new(146.6, c.y0 - 0.56, 152.6, c.y0 - 0.42), 5.4, 6.5);
    // one box stripped to its frame, one half clad, its panels hung from the runway above
    k.frame_box(Rect::new(146.0, 12.4, 152.06, 14.84), 0.0);
    k.solid(
        Stack { along_x: true },
        Rect::new(146.0, 5.2, 152.06, 7.64),
        0.0,
        super::super::port::BOX_H,
        L::ContainerOrange,
    );
    k.show(Runway, Rect::new(c.x0, 9.6, c.x1, 10.0), CLINIC_Z.0 - 0.5, CLINIC_Z.0);
    for (x, paint) in [(146.4, 0), (149.2, 2)] {
        k.show(HungPanel(paint), Rect::new(x, 9.75, x + 2.3, 9.85), 2.5, 5.0);
    }
    k.fit(Fit::Workbench, 153.2, 3.6, 0.0, WEST);
    k.fit(Fit::Workbench, 153.2, 6.2, 0.0, WEST);
    k.fit(Fit::Welder, 152.6, 11.2, 0.0, WEST);
    k.fit(Fit::ToolTrolley, 145.4, 11.2, 0.0, EAST);
    k.fit(Fit::ToolTrolley, 152.2, 9.2, 0.0, SOUTH);
    for (id, x, y) in [("gas_cage", 145.2, 3.6), ("pallets", 152.8, 15.4), ("scissor_lift", 148.6, 16.0)] {
        k.equipment(id, x, y, 0.0);
    }
}

/// The maintenance stair up to the resting gantry's east end beam: five flights, ending beside the beam.
fn gantry_tower(k: &mut Kit) {
    let (x0, y0, rise) = GANTRY_TOWER;
    let (run0, run1) = (x0 + LANDING, x0 + LANDING + FLIGHT_RUN);
    let x1 = run1 + LANDING;
    let (ym, y1) = (y0 + 1.05, y0 + 2.1);
    for f in 0..5 {
        let (z0, z1) = (rise * f as f32, rise * (f + 1) as f32);
        let (strip, dir, land) = if f % 2 == 0 {
            (Rect::new(run0, y0, run1, ym), Dir::West, Rect::new(x0, y0, run0, y1))
        } else {
            (Rect::new(run0, ym, run1, y1), Dir::East, Rect::new(run1, y0, x1, y1))
        };
        k.with(Stair, |b| stair(b, strip, z0, z1, dir));
        k.solid(Landing, land, z1 - DECK_SLAB, z1, L::Metal);
        // the far side of each landing has a rail (the top one is open toward the beam)
        let r = if f % 2 == 0 { Rect::new(x0, y1, run0, y1 + 0.1) } else { Rect::new(x1, y0, x1 + 0.1, y1) };
        k.solid(StoreRail, r, z1, z1 + 1.0, L::Metal);
    }
    for (x, y) in [(x0, y0 - 0.2), (x1 - 0.2, y0 - 0.2), (x0, y1 + 0.1), (x1 - 0.2, y1 + 0.1)] {
        k.solid(Post, Rect::new(x, y, x + 0.2, y + 0.2), 0.0, 5.0 * rise - DECK_SLAB, L::Metal);
    }
}
