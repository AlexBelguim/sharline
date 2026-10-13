//! The fjord range's kit props (DIRECTION_LOG 37: the art pass): every box the art kit builds a detailed mesh in,
//! in the design frame. `collide` props are new collision this list adds to the level (columns, roof units, counters,
//! crates, sandbags, pines' trunks...); the others tag a box the level already has (benches, partitions, masts, the
//! arena's cover...) so the kit replaces its plain dressing with the detailed piece. The `export_brushes` example
//! writes the list beside the brushes; `assets/maps/fjord_range/src/build_kit.py` builds each by its kind.

use super::*;
use crate::movement::collision::Look as L;

/// One kit prop: its kind (the art builder's), its box (design frame: x east, y north, z up) and whether this list adds
/// its collision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitProp {
    pub kind: &'static str,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub collide: bool,
    /// The collision's look (its bullet marks and footsteps), for `collide` props.
    pub look: L,
}

fn prop(kind: &'static str, r: Rect, z0: f32, z1: f32, collide: bool, look: L) -> KitProp {
    KitProp { kind, min: [r.x0, r.y0, z0], max: [r.x1, r.y1, z1], collide, look }
}

/// A collision prop centred at `(x, y)`, `(w, d)` wide and deep, from `z.0` to `z.1`.
fn at(kind: &'static str, (x, y): (f32, f32), (w, d): (f32, f32), z: (f32, f32), look: L) -> KitProp {
    prop(kind, centred(x, y, w, d), z.0, z.1, true, look)
}

/// The deck's front columns (at the partition lines between bays B2/B3, B4/B5... every 7 m, never at x 0 where the
/// gallery's middle dummy stands): they hold the roof's front edge.
pub const DECK_COLUMNS_X: [f32; 4] = [-14.0, -7.0, 7.0, 14.0];
const DECK_COLUMN_Y: (f32, f32) = (1.45, 1.85);

/// Pines on open snow at the cliff foot and by the shore (trunk collision; their crowns are art only).
const PINES: [(f32, f32, f32); 24] = [
    (-85.0, -95.0, 7.0),
    (-84.0, -86.0, 5.5),
    (-85.5, -76.0, 8.0),
    (-84.5, -70.0, 6.0),
    (-85.0, -15.0, 6.5),
    (-84.0, -5.0, 7.5),
    (-85.5, 8.0, 5.5),
    (-84.0, 20.0, 7.0),
    (-82.0, 34.0, 6.0),
    (-74.0, 47.0, 7.5),
    (-66.0, 58.0, 6.0),
    (-55.0, 70.0, 7.0),
    (-45.0, 85.0, 6.5),
    (-38.0, 100.0, 7.5),
    (-33.0, 116.0, 6.0),
    (-28.0, 132.0, 7.0),
    (60.0, -95.0, 6.0),
    (72.0, -90.0, 7.5),
    (110.0, -96.0, 6.5),
    (124.0, -92.0, 5.5),
    (140.0, -98.0, 7.0),
    (105.0, 46.0, 6.0),
    (112.0, 58.0, 7.0),
    (98.0, 66.0, 5.5),
];

/// Every kit prop.
pub fn kit_props() -> Vec<KitProp> {
    let mut v = vec![];
    // --- the deck: benches, partitions, the lanes' readouts (existing boxes), the front columns (new)
    for i in 0..BAY_COUNT {
        let xc = bay_centre(i);
        let f = FIRING_BENCH;
        v.push(prop("bench", Rect::new(xc + f.x0, f.y0, xc + f.x1, f.y1), 0.0, BENCH_H, false, L::Prop));
        let (dx, y) = LANE_READOUT;
        v.push(prop("readout", centred(xc + dx, y, 1.2, 0.3), 0.0, LANE_READOUT_TOP, false, L::Accent));
    }
    let (t, y0, y1, h) = PARTITION;
    for k in 0..=BAY_COUNT {
        let x = BAY_X0 + BAY_WIDTH * k as f32;
        v.push(prop("partition", Rect::new(x - t / 2.0, y0, x + t / 2.0, y1), 0.0, h, false, L::Wall));
    }
    for x in DECK_COLUMNS_X {
        v.push(prop(
            "deck_column",
            Rect::new(x - 0.15, DECK_COLUMN_Y.0, x + 0.15, DECK_COLUMN_Y.1),
            0.0,
            DECK_ROOF_Z,
            true,
            L::Metal,
        ));
    }
    for xc in RECOIL_BAY_CENTRES {
        v.push(prop("bench_small", Rect::new(xc - 0.4, -0.8, xc + 0.4, 0.0), 0.0, BENCH_H, false, L::Prop));
    }
    // --- the field: flood masts and distance posts (existing)
    for y in FLOOD_MASTS_Y {
        for x in FLOOD_MASTS_X {
            v.push(prop("flood_mast", centred(x, y, 0.4, 0.4), BERM_HEIGHT, FLOOD_MAST_TOP, false, L::Metal));
        }
    }
    let (w, ph) = MARKER_POST;
    for d in DISTANCE_LINES {
        for x in MARKER_POST_X {
            v.push(prop("distance_post", centred(x, d, w, w), 0.0, ph, false, L::Accent));
        }
    }
    for d in TUNNEL_LINES {
        for x in [TUNNEL.0 + 0.5, TUNNEL.2 - 0.5] {
            v.push(prop("distance_post", centred(x, d, w, w), 0.0, ph, false, L::Accent));
        }
        // the target frame over each tunnel line: two posts at the walls (a beam joins them in the art, high up)
        for x in [TUNNEL.0 + 0.45, TUNNEL.2 - 0.45] {
            v.push(at("tunnel_gantry_post", (x, d + 1.5), (0.5, 0.5), (0.0, TUNNEL_H - 0.6), L::Metal));
        }
    }
    // --- the Ready Room's furniture (existing)
    let (x, y, r) = OPS_TABLE;
    v.push(prop("ops_table", centred(x, y, 2.0 * r, 2.0 * r), 0.0, 1.0, false, L::Prop));
    v.push(prop("weapon_wall", WEAPON_WALL, 0.0, RACK_H, false, L::Metal));
    v.push(prop("halo_wall", HALO_WALL, 0.0, RACK_H, false, L::Metal));
    for r in LOADOUT_BENCHES {
        v.push(prop("loadout_bench", r, 0.0, BENCH_H, false, L::Prop));
    }
    for (x, y) in MANNEQUINS {
        v.push(prop("mannequin", centred(x, y, 1.2, 1.2), 0.0, 0.4, false, L::Prop));
    }
    for r in HALL_BOARDS {
        v.push(prop("hall_board", r, 2.0, 4.0, false, L::Accent));
    }
    // --- the HQ's roof: a parapet round it, two plant units and four vents (new)
    let hq = HQ_BLOCK;
    let p = 0.3;
    for r in [
        Rect::new(hq.x0, hq.y0, hq.x1, hq.y0 + p),
        Rect::new(hq.x0, hq.y1 - p, hq.x1, hq.y1),
        Rect::new(hq.x0, hq.y0 + p, hq.x0 + p, hq.y1 - p),
        Rect::new(hq.x1 - p, hq.y0 + p, hq.x1, hq.y1 - p),
    ] {
        v.push(prop("hq_parapet", r, HQ_H, HQ_H + 0.7, true, L::Wall));
    }
    v.push(at("hq_unit", (-3.0, -50.0), (6.0, 3.6), (HQ_H, HQ_H + 1.8), L::Metal));
    v.push(at("hq_unit", (18.0, -46.0), (4.5, 3.2), (HQ_H, HQ_H + 1.6), L::Metal));
    for (x, y) in [(-12.0, -30.0), (8.0, -22.0), (24.0, -30.0), (-18.0, -48.0)] {
        v.push(at("hq_vent", (x, y), (1.4, 1.4), (HQ_H, HQ_H + 1.1), L::Metal));
    }
    // canopies over the east hall's door and the side hall's south door (new)
    v.push(prop("canopy", Rect::new(30.0, -21.5, 33.5, -13.5), 3.4, 3.65, true, L::Roof));
    v.push(prop("canopy", Rect::new(-37.0, -21.2, -31.0, -18.2), 3.4, 3.65, true, L::Roof));
    // --- the side rooms: a counter either side of each booth's stand (the console's place in front stays open), and
    // lockers in the corridor (new); the old consoles' pedestals (existing)
    for i in 0..4 {
        let x0 = SIDE_ROOM_X0 + SIDE_ROOM_W * i as f32;
        for xb in [x0 + 3.0, x0 + 9.0] {
            for (a, b) in [(xb - 2.4, xb - 0.7), (xb + 0.7, xb + 2.4)] {
                v.push(prop("booth_counter", Rect::new(a, -9.0, b, -8.6), 0.0, 1.0, true, L::Prop));
            }
            v.push(prop("console_pedestal", centred(xb + 1.3, SIDE_PAD_Y, 0.5, 0.5), 0.0, 1.1, false, L::Prop));
        }
    }
    v.push(prop("lockers", Rect::new(-70.0, -17.75, -62.0, -17.15), 0.0, 2.2, true, L::Metal));
    v.push(prop("lockers", Rect::new(-56.0, -17.75, -48.0, -17.15), 0.0, 2.2, true, L::Metal));
    // --- the arena: its cover, the platform and the tower (existing)
    for r in ARENA_COVER {
        v.push(prop("cover_wall", r, 0.0, ARENA_COVER_H, false, L::Concrete));
    }
    let (x0, y0, x1, y1, z) = ARENA_PLATFORM;
    v.push(prop("arena_platform", Rect::new(x0, y0, x1, y1), 0.0, z, false, L::Concrete));
    let (x0, y0, x1, y1, z) = ARENA_TOWER;
    v.push(prop("arena_tower", Rect::new(x0, y0, x1, y1), 0.0, z, false, L::Concrete));
    // --- the grenade yard: sandbag walls and barriers (new), the launcher plates' posts (existing)
    v.push(prop("sandbags", Rect::new(-44.0, -50.2, -40.5, -49.4), 0.0, 0.9, true, L::Gravel));
    v.push(prop("sandbags", Rect::new(-71.0, -60.2, -66.5, -59.4), 0.0, 0.9, true, L::Gravel));
    v.push(prop("sandbags", Rect::new(-44.6, -58.0, -43.8, -54.5), 0.0, 0.9, true, L::Gravel));
    v.push(prop("jersey", Rect::new(-71.0, -29.6, -66.0, -29.0), 0.0, 1.0, true, L::Concrete));
    v.push(prop("jersey", Rect::new(-78.0, -48.0, -77.4, -43.0), 0.0, 1.0, true, L::Concrete));
    for (x, y) in LAUNCHER_PLATES {
        v.push(prop("plate_post", centred(x, y, 0.2, 0.2), 0.0, 1.0, false, L::Metal));
    }
    // --- crates and cases where people pass but never in a walkway (new)
    for (kind, x, y, w, d, h) in [
        ("crate", 31.6, -24.0, 1.4, 1.4, 1.2),
        ("crate", 31.6, -26.0, 1.4, 1.4, 1.2),
        ("case", 31.4, -28.2, 0.9, 1.6, 0.6),
        ("crate", -39.4, -23.4, 1.4, 1.4, 1.2),
        ("case", -41.2, -23.2, 0.9, 1.6, 0.6),
        ("crate", 98.6, -51.3, 1.4, 1.4, 1.2),
        ("case", 100.4, -51.5, 1.6, 0.9, 0.6),
        ("crate", 39.6, -13.5, 1.4, 1.4, 1.2),
        ("crate", 66.4, -13.5, 1.4, 1.4, 1.2),
        ("case", 75.0, -2.5, 1.6, 0.9, 0.6),
        ("crate", -26.3, -63.5, 1.4, 1.4, 1.2),
        ("case", 24.0, -64.0, 1.6, 0.9, 0.6),
    ] {
        v.push(at(kind, (x, y), (w, d), (0.0, h), L::Metal));
    }
    // --- pines (trunk collision)
    for (x, y, h) in PINES {
        v.push(at("pine", (x, y), (0.5, 0.5), (0.0, h), L::Prop));
    }
    v
}
