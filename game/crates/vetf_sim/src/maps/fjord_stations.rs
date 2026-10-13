//! The fjord range's stations for the range modes (`game/assets/maps/fjord_range/stations.ron`), read here only to
//! check them against the map's collision. The file is in the range modes' schema (`range_stations.ron`'s
//! `StationDef`, `design/systems/RANGE_MODES.md`); this mirror reads the same fields, so a station the modes would
//! refuse is refused here too.

use serde::Deserialize;
use std::collections::BTreeMap;

const STATIONS: &str = include_str!("../../../../assets/maps/fjord_range/stations.ron");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Kind {
    Lane,
    Arena,
    SideRange,
    GrenadeYard,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Board {
    pub centre: (f32, f32, f32),
    pub facing_deg: f32,
    pub width_m: f32,
    pub height_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Area {
    Field { min: (f32, f32), max: (f32, f32) },
    Wall { centre: (f32, f32, f32), width_m: f32, height_m: f32 },
    Yard { min: (f32, f32), max: (f32, f32), dummies: Vec<(f32, f32, f32)> },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StationDef {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub stand: (f32, f32, f32),
    pub facing_deg: f32,
    pub console: (f32, f32, f32),
    pub board: Board,
    pub area: Area,
    #[serde(default)]
    pub drills: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct MapStations {
    stations: Vec<StationDef>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct StationsFile {
    maps: BTreeMap<String, MapStations>,
}

/// A station's anchors: its id, stand and (for the grenade yard) the dummies' feet.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchors {
    pub id: String,
    pub stand: (f32, f32, f32),
    pub dummies: Vec<(f32, f32, f32)>,
}

/// Every station of the fjord range, as written.
pub fn defs() -> Vec<StationDef> {
    let file: StationsFile = ron::from_str(STATIONS).expect("assets/maps/fjord_range/stations.ron parses");
    file.maps.get(super::MAP_ID).expect("the file has the fjord_range entry").stations.clone()
}

/// Every station's anchors.
pub fn stations() -> Vec<Anchors> {
    defs()
        .into_iter()
        .map(|s| Anchors {
            dummies: match &s.area {
                Area::Yard { dummies, .. } => dummies.clone(),
                _ => vec![],
            },
            id: s.id,
            stand: s.stand,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The checks the range modes make (`stations.rs` `validate` and `check_drills` on their branch), here.
    #[test]
    fn the_stations_follow_the_range_modes_rules() {
        let defs = defs();
        let mut ids = std::collections::BTreeSet::new();
        for s in &defs {
            assert!(!s.id.trim().is_empty() && !s.name.trim().is_empty());
            assert!(ids.insert(s.id.clone()), "duplicate {}", s.id);
            assert!(s.board.width_m > 0.0 && s.board.height_m > 0.0, "{}", s.id);
            match (&s.kind, &s.area) {
                (Kind::Lane | Kind::Arena, Area::Field { min, max }) => assert!(min.0 < max.0 && min.1 < max.1),
                (Kind::SideRange, Area::Wall { centre, width_m, height_m }) => {
                    assert!(*width_m > 0.0 && *height_m > 0.0);
                    // The wall faces the stand: its centre must lie away from the stand horizontally.
                    assert!((centre.0 - s.stand.0).hypot(centre.1 - s.stand.1) > 1.0, "{}", s.id);
                }
                (Kind::GrenadeYard, Area::Yard { min, max, dummies }) => {
                    assert!(min.0 < max.0 && min.1 < max.1 && dummies.len() <= 32);
                    assert!((min.0..max.0).contains(&s.stand.0) && (min.1..max.1).contains(&s.stand.1));
                }
                other => panic!("{}: {other:?}", s.id),
            }
            let orb = ["gridshot", "tracking", "flick"];
            for d in &s.drills {
                match s.kind {
                    Kind::SideRange => assert!(orb.contains(&d.as_str()), "{}: {d}", s.id),
                    Kind::Lane | Kind::Arena => assert!(["lane", "ar", "sniper", "round"].contains(&d.as_str())),
                    Kind::GrenadeYard => panic!("{}: a yard has no drills", s.id),
                }
            }
        }
        let count = |k: Kind| defs.iter().filter(|s| s.kind == k).count();
        assert_eq!(
            (count(Kind::Lane), count(Kind::Arena), count(Kind::SideRange), count(Kind::GrenadeYard)),
            (12, 2, 10, 1)
        );
    }
}
