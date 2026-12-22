//! What the old port's buildings are for. The west depot sorts freight, with the gate office and the harbour master
//! over it in its north-east corner. The east depot is the bonded store: an inspection room, three mesh cages, the
//! records office. The warehouse in the yard keeps the port running: benches, machine tools, spares.
use super::fit::{EAST, Fit, NORTH, SOUTH, WEST};
use super::*;
use FrontRole::*;

/// The gate office (below) and the harbour master's (above), in the west depot's corner on the gate.
pub(crate) const OFFICE: Rect = Rect::new(37.0, -27.0, 44.85, -18.15);
pub const OFFICE_Z: (f32, f32) = (3.3, 6.2);
/// The bonded store's inspection room, records office and cages.
const INSPECTION: Rect = Rect::new(60.15, -22.7, 68.6, -18.15);
const RECORDS: Rect = Rect::new(89.3, -26.4, 97.85, -18.15);
const CAGES: [Rect; 3] =
    [Rect::new(66.6, -43.6, 72.4, -35.4), Rect::new(73.4, -43.6, 79.2, -35.4), Rect::new(80.2, -43.6, 85.4, -35.4)];
pub const CAGE_H: f32 = 2.8;

/// The depots' street and court openings where an office stands behind them, in place of a roller door.
pub(super) fn office_openings(flip: bool) -> Vec<(Opening, Hole)> {
    if flip {
        vec![
            (Opening::y(-18.0, 61.8, 63.4, 0.0, 2.4), Hole::Door),
            (Opening::y(-18.0, 64.4, 67.8, 1.0, 2.5), Hole::Glass),
            (Opening::y(-18.0, 90.4, 96.6, 1.0, 2.5), Hole::Glass),
        ]
    } else {
        vec![
            (Opening::y(-18.0, 38.4, 40.0, 0.0, 2.4), Hole::Door),
            (Opening::y(-18.0, 41.0, 44.0, 1.0, 2.4), Hole::Glass),
            (Opening::y(-18.0, 38.0, 44.2, 4.2, 5.8), Hole::Glass),
            (Opening::x(45.0, -25.6, -19.4, 4.2, 5.8), Hole::Glass),
            (Opening::x(45.0, -25.0, -20.4, 1.0, 2.4), Hole::Glass),
        ]
    }
}

pub(super) fn build(k: &mut Kit) {
    freight(k);
    offices(k);
    bonded(k);
    maintenance(k);
}

/// The west depot: the sorting line down the shed's middle, its two spurs, the packing tables, the roll cages.
fn freight(k: &mut Kit) {
    let y = -36.2;
    for x in [18.6, 22.6] {
        k.fit(Fit::Conveyor, x, y, 0.0, SOUTH);
    }
    k.fit(Fit::SortHead, 26.6, y - 0.3, 0.0, SOUTH);
    for x in [29.8, 33.8] {
        k.fit(Fit::Conveyor, x, y, 0.0, SOUTH);
    }
    for x in [23.6, 31.6] {
        k.fit(Fit::Conveyor, x, y - 4.1, 0.0, EAST);
    }
    k.fit(Fit::PackTable, 20.4, -40.6, 0.0, SOUTH);
    k.fit(Fit::PackTable, 26.2, -39.4, 0.0, SOUTH);
    k.fit(Fit::PackTable, 34.0, -39.4, 0.0, SOUTH);
    k.fit(Fit::Wrapper, 38.6, -36.6, 0.0, WEST);
    for (x, y) in [(20.6, -43.0), (22.2, -43.2), (37.6, -43.6), (39.2, -43.8), (9.0, -36.0), (9.0, -34.8)] {
        k.fit(Fit::RollCage, x, y, 0.0, SOUTH);
    }
    for (id, x, y) in [
        ("pallets", 7.8, -28.4),
        ("pallets", 7.8, -27.0),
        ("crates", 7.6, -25.0),
        ("pallet_jack", 13.8, -27.8),
        ("pallets", 14.6, -22.6),
        ("wheelie_bins", 24.6, -19.2),
        ("hose_cabinet", 35.6, -18.8),
    ] {
        k.equipment(id, x, y, 0.0);
    }
    k.fit(Fit::Board, 7.2, -31.6, 1.2, EAST);
    k.fit(Fit::Papers, 28.0, -38.0, 0.0, SOUTH);
    k.fit(Fit::Desk, 7.4, -23.0, 0.0, EAST);
    k.fit(Fit::Cabinets, 7.3, -21.0, 0.0, EAST);
    k.show(Sign(Plate::Freight), Rect::new(23.4, -17.85, 28.6, -17.72), 5.4, 7.2);
}

/// The gate office and, up the stair, the harbour master's: windows over the gate, the street and the court.
fn offices(k: &mut Kit) {
    let o = OFFICE;
    let (z0, z1) = OFFICE_Z;
    let door = Opening::x(o.x0, -25.8, -24.4, 0.0, 2.4);
    let up = Opening::y(o.y0, 43.2, 44.5, z0, z0 + 2.3);
    let glass = Opening::x(o.x0, -23.6, -19.4, 1.0, 2.3);
    let over = Opening::x(o.x0, -25.0, -20.0, z0 + 0.9, z0 + 2.3);
    k.partition(Line::X(o.x0), (o.y0, o.y1), (0.0, z1), &[door, glass, over]);
    k.partition(Line::Y(o.y0), (o.x0, o.x1), (0.0, z1), &[up]);
    for g in [glass, over] {
        k.pane(&g, 0.1);
    }
    k.solid(Plating, Rect::new(o.x0 + 0.08, o.y0 + 0.08, o.x1, o.y1), z0 - 0.3, z0, L::Floor);
    k.solid(FlatRoof, Rect::new(o.x0 - 0.1, o.y0 - 0.1, o.x1, o.y1), z1, z1 + 0.2, L::Roof);
    k.with(Stair, |b| stair(b, Rect::new(37.3, -28.5, 43.1, -27.2), 0.0, z0, Dir::East));
    k.solid(Landing, Rect::new(43.1, -28.5, 44.85, o.y0 - 0.08), z0 - 0.3, z0, L::Metal);
    k.solid(StoreRail, Rect::new(43.1, -28.6, 44.85, -28.5), z0, z0 + 1.0, L::Metal);
    // below: the counter drivers signed at, the keys, the week's passes all over the floor
    k.fit(Fit::Counter, 38.6, -21.6, 0.0, NORTH);
    k.fit(Fit::Desk, 43.0, -23.6, 0.0, WEST);
    k.fit(Fit::Chair, 42.2, -23.1, 0.0, EAST);
    k.fit(Fit::Cabinets, 41.0, -26.7, 0.0, NORTH);
    k.fit(Fit::Lockers, 38.8, -26.7, 0.0, NORTH);
    k.fit(Fit::Sofa, 42.6, -19.2, 0.0, SOUTH);
    k.fit(Fit::Papers, 40.2, -24.4, 0.0, SOUTH);
    k.fit(Fit::Plant, 37.3, -18.9, 0.0, SOUTH);
    // above: the harbour master's desk on the window, the chart of the berths, the radio, the empty safe
    k.fit(Fit::ChartTable, 39.6, -23.4, z0, SOUTH);
    k.fit(Fit::Desk, 42.4, -20.4, z0, SOUTH);
    k.fit(Fit::Chair, 42.9, -19.4, z0, SOUTH);
    k.fit(Fit::RadioRack, 37.2, -26.8, z0, NORTH);
    k.fit(Fit::Cabinets, 38.8, -26.8, z0, NORTH);
    k.fit(Fit::Safe, 40.4, -26.8, z0, NORTH);
    k.fit(Fit::MapBoard, 37.2, -19.95, z0 + 0.9, EAST);
    k.fit(Fit::Papers, 41.0, -25.0, z0, EAST);
    k.fit(Fit::Plant, 44.1, -26.0, z0, SOUTH);
    k.show(Sign(Plate::HarbourMaster), Rect::new(38.4, -17.85, 43.8, -17.74), 2.9, 3.9);
}

/// The east depot: what customs took, and the papers that say whose it was.
fn bonded(k: &mut Kit) {
    let (i, r) = (INSPECTION, RECORDS);
    let h = 3.2;
    // the inspection room on the gate side
    let (door, glass) = (Opening::y(i.y0, 66.2, 67.6, 0.0, 2.4), Opening::y(i.y0, 61.2, 65.2, 1.0, 2.3));
    k.partition(Line::Y(i.y0), (i.x0, i.x1), (0.0, h), &[door, glass]);
    k.partition(Line::X(i.x1), (i.y0, i.y1), (0.0, h), &[]);
    k.pane(&glass, 0.1);
    k.solid(FlatRoof, Rect::new(i.x0, i.y0 - 0.1, i.x1 + 0.1, i.y1), h, h + 0.2, L::Roof);
    k.fit(Fit::XRay, 64.4, -20.2, 0.0, SOUTH);
    k.fit(Fit::PackTable, 60.6, -22.5, 0.0, NORTH);
    k.fit(Fit::Desk, 60.4, -20.8, 0.0, EAST);
    k.fit(Fit::Papers, 63.4, -21.4, 0.0, SOUTH);
    k.fit(Fit::Board, 68.38, -22.0, 1.1, WEST);
    k.show(Sign(Plate::Customs), Rect::new(76.2, -17.85, 81.8, -17.72), 5.4, 7.2);
    // the records office in the far corner: the manifest's drawer stands empty
    let (door, glass) = (Opening::x(r.x0, -21.4, -20.0, 0.0, 2.4), Opening::y(r.y0, 91.0, 96.0, 1.0, 2.3));
    k.partition(Line::X(r.x0), (r.y0, r.y1), (0.0, h), &[door]);
    k.partition(Line::Y(r.y0), (r.x0, r.x1), (0.0, h), &[glass]);
    k.pane(&glass, 0.1);
    k.solid(FlatRoof, Rect::new(r.x0 - 0.1, r.y0 - 0.1, r.x1, r.y1), h, h + 0.2, L::Roof);
    for x in [89.6, 91.1, 92.6] {
        k.fit(Fit::Cabinets, x, -26.2, 0.0, NORTH);
    }
    for y in [-25.8, -23.6, -21.4] {
        k.fit(Fit::Shelves, 97.3, y, 0.0, WEST);
    }
    k.fit(Fit::Desk, 93.0, -21.4, 0.0, SOUTH);
    k.fit(Fit::Desk, 93.0, -20.6, 0.0, NORTH);
    k.fit(Fit::Chair, 93.5, -22.2, 0.0, NORTH);
    k.fit(Fit::Papers, 91.2, -23.8, 0.0, SOUTH);
    k.fit(Fit::Papers, 94.6, -24.2, 0.0, EAST);
    k.fit(Fit::Safe, 96.9, -19.0, 0.0, SOUTH);
    // the cages: seen and shot into, walked into by their gates on the aisle
    for c in CAGES {
        let gate = (c.x0 + 0.4, c.x0 + 1.9);
        for s in [
            Rect::new(c.x0, c.y0, c.x1, c.y0 + 0.08),
            Rect::new(c.x0, c.y0, c.x0 + 0.08, c.y1),
            Rect::new(c.x1 - 0.08, c.y0, c.x1, c.y1),
            Rect::new(c.x0, c.y1 - 0.08, gate.0, c.y1),
            Rect::new(gate.1, c.y1 - 0.08, c.x1, c.y1),
        ] {
            k.clip(s, 0.0, CAGE_H);
            k.show(Cage, s, 0.0, CAGE_H);
        }
    }
    // Separate holds for broken cold seals, impounded comms and unidentified freight.
    for (fit, x, y, t) in [
        (Fit::MedCrates, 67.0, -43.2, NORTH),
        (Fit::Fridge, 68.9, -43.2, NORTH),
        (Fit::ColdShelf, 71.2, -42.1, WEST),
        (Fit::Seized, 70.9, -38.4, WEST),
        (Fit::Batteries, 73.8, -43.2, NORTH),
        (Fit::RadioRack, 77.3, -43.2, NORTH),
        (Fit::Seized, 77.8, -40.2, WEST),
        (Fit::Seized, 81.0, -43.2, NORTH),
        (Fit::Seized, 83.8, -41.0, WEST),
    ] {
        k.fit(fit, x, y, 0.0, t);
    }
    k.fit(Fit::Shelves, 67.0, -40.6, 0.0, EAST);
    k.fit(Fit::Shelves, 73.6, -39.6, 0.0, EAST);
    k.fit(Fit::Unmarked, 82.7, -38.1, 0.0, EAST);
    k.fit(Fit::Safe, 84.4, -38.2, 0.0, WEST);
    // the seal bench, scales and trolleys on the aisle
    k.fit(Fit::PackTable, 86.6, -33.6, 0.0, WEST);
    k.fit(Fit::RollCage, 87.0, -37.0, 0.0, SOUTH);
    k.fit(Fit::RollCage, 71.0, -33.4, 0.0, SOUTH);
    k.equipment("pallet_jack", 76.0, -33.2, 0.0);
    k.equipment("crates", 95.4, -30.4, 0.0);
    k.equipment("pallets", 96.2, -32.8, 0.0);
    k.fit(Fit::Turnstile, 80.0, -20.4, 0.0, SOUTH);
}

/// The yard's warehouse: the port's own workshop, along its walls (its racks, crates and lanes stay the yard's).
fn maintenance(k: &mut Kit) {
    for x in [40.2, 42.8] {
        k.fit(Fit::Workbench, x, 16.0, 0.0, SOUTH);
    }
    k.fit(Fit::Lathe, 46.0, 15.8, 0.0, SOUTH);
    k.fit(Fit::Drill, 49.6, 16.0, 0.0, SOUTH);
    k.fit(Fit::Press, 55.6, 15.8, 0.0, SOUTH);
    for x in [58.0, 60.6] {
        k.fit(Fit::SparesRack, x, 16.0, 0.0, SOUTH);
    }
    k.fit(Fit::ToolTrolley, 63.6, 16.2, 0.0, SOUTH);
    for x in [40.4, 42.3, 44.2] {
        k.fit(Fit::Lockers, x, 4.2, 0.0, NORTH);
    }
    k.fit(Fit::CoatRack, 59.4, 4.2, 0.0, NORTH);
    k.fit(Fit::Batteries, 61.4, 4.2, 0.0, NORTH);
    k.fit(Fit::Sink, 63.6, 4.2, 0.0, NORTH);
    k.fit(Fit::Board, 50.0, 4.2, 1.2, NORTH);
    k.fit(Fit::MapBoard, 52.0, 4.2, 1.1, NORTH);
    k.fit(Fit::Papers, 48.0, 7.0, 0.0, SOUTH);
    k.show(Sign(Plate::Workshop), Rect::new(48.4, 17.16, 52.4, 17.28), 6.75, 7.85);
}
