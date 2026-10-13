//! The fjord range's stations for the range modes (`game/assets/data/range_stations.ron`, its "fjord_range" entry,
//! written by `design/maps/range/diagrams/make_fjord_stations.py`): their anchors, for the map's tests to check
//! against its collision.

use crate::drill::stations::{Area, StationDef, StationKind, StationsFile};

/// A station's anchors: its id, stand, and where its targets stand (the grenade yard's dummies, a field's pads).
#[derive(Debug, Clone, PartialEq)]
pub struct Anchors {
    pub id: String,
    pub kind: StationKind,
    pub stand: (f32, f32, f32),
    pub dummies: Vec<(f32, f32, f32)>,
    pub pads: Vec<(f32, f32, f32)>,
}

/// The fjord range's stations, as the range modes read them.
pub fn defs() -> Vec<StationDef> {
    StationsFile::embedded().for_map(super::MAP_ID).to_vec()
}

/// Every station's anchors.
pub fn stations() -> Vec<Anchors> {
    defs()
        .into_iter()
        .map(|s| {
            let (dummies, pads) = match &s.area {
                Area::Yard { dummies, .. } => (dummies.clone(), vec![]),
                Area::Field { pads, .. } => (vec![], pads.clone()),
                Area::Wall { .. } => (vec![], vec![]),
            };
            Anchors { id: s.id, kind: s.kind, stand: s.stand, dummies, pads }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drill::data::RangeModesFile;

    /// The fjord's entry passes the range modes' own checks, and has the plan's stations: the deck's 8 lanes and
    /// the nest's 4, the field and the arena, the four side rooms' 8 booths and the Recoil Lab's 2, the grenade yard.
    #[test]
    fn the_fjord_stations_pass_the_range_modes_checks() {
        let file = StationsFile::embedded();
        file.validate().unwrap();
        file.check_drills(&RangeModesFile::embedded()).unwrap();
        let defs = defs();
        let count = |k: StationKind| defs.iter().filter(|s| s.kind == k).count();
        assert_eq!(
            (
                count(StationKind::Lane),
                count(StationKind::Arena),
                count(StationKind::SideRange),
                count(StationKind::GrenadeYard)
            ),
            (12, 2, 10, 1)
        );
        // The nest reaches the tunnel's 400 and 500 m lines through its pads; the arena's bots rise on its 24 pads.
        let nest = defs.iter().find(|s| s.id == "nest_1").unwrap();
        let Area::Field { pads, .. } = &nest.area else { panic!("{:?}", nest.area) };
        for line in super::super::TUNNEL_LINES {
            assert!(pads.iter().any(|p| (p.1 - line).abs() < 0.5), "a pad on the {line} m line");
        }
        let arena = defs.iter().find(|s| s.id == "arena").unwrap();
        assert!(matches!(&arena.area, Area::Field { pads, .. } if pads.len() == super::super::ARENA_PADS.len()));
    }
}
