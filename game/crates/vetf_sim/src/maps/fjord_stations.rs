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

    /// The fjord's entry passes the range modes' own checks, and has the plan's stations: ONE main range for the
    /// deck's 8 bays and the field (DIRECTION_LOG 37) and the nest, the arena, the four side rooms' 8 booths and the
    /// Recoil Lab's 2, the grenade yard.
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
            (1, 2, 10, 1)
        );
        let main = defs.iter().find(|s| s.id == "main").unwrap();
        assert!(
            matches!(&main.area, Area::Field { min, max, pads } if *min == (-15.0, 8.0) && *max == (15.0, 298.0) && pads.is_empty()),
            "the main range's field is the whole field: {:?}",
            main.area
        );
        assert!(!defs.iter().any(|s| s.id.starts_with("lane_")), "no station per lane any more");
        // The nest reaches the tunnel's 400 and 500 m lines through its pads; the arena's bots rise on its 24 pads.
        let nest = defs.iter().find(|s| s.id == "nest").unwrap();
        let Area::Field { pads, .. } = &nest.area else { panic!("{:?}", nest.area) };
        for line in super::super::TUNNEL_LINES {
            assert!(pads.iter().any(|p| (p.1 - line).abs() < 0.5), "a pad on the {line} m line");
        }
        let arena = defs.iter().find(|s| s.id == "arena").unwrap();
        assert!(matches!(&arena.area, Area::Field { pads, .. } if pads.len() == super::super::ARENA_PADS.len()));
    }

    /// Every console stands just in front of its shooter's mark at bench height (DIRECTION_LOG 37: an angled screen
    /// in front of the shooter), clear of what it stands on, in the open (not inside the map's geometry) and in sight
    /// from the mark; every board but the arena's (the scoreboard frame over its backstop) hangs a few metres ahead
    /// of the mark, over its eye, in sight.
    #[test]
    fn consoles_and_boards_stand_where_the_shooter_sees_them() {
        use glam::Vec3;
        let level = super::super::fjord_range();
        let world = &level.world;
        for s in defs() {
            let g = s.geo();
            let eye = g.stand + Vec3::Y * 1.6;
            let to = g.console - g.stand;
            let flat = to.with_y(0.0);
            assert!((0.6..1.2).contains(&flat.length()), "{}: console {:.2} m from the mark", s.id, flat.length());
            assert!(flat.normalize().dot(g.forward) > 0.9, "{}: the console is ahead of the mark", s.id);
            assert!((0.8..1.3).contains(&to.y), "{}: console {:.2} m over the mark", s.id, to.y);
            let below = world.raycast(g.console, Vec3::NEG_Y, 2.0).map(|(d, _)| d);
            assert!(below.is_some_and(|d| d > 0.1), "{}: the screen stands clear on something: {below:?}", s.id);
            assert!(world.line_of_sight(eye, g.console), "{}: the console is in sight from the mark", s.id);
            if s.id != "arena" {
                let d = (g.board_centre - g.stand).with_y(0.0).length();
                assert!((2.0..9.0).contains(&d), "{}: board {d:.1} m away", s.id);
                assert!(
                    g.board_centre.y - g.board_size.y / 2.0 > eye.y + 0.4,
                    "{}: the board hangs over the eye",
                    s.id
                );
                assert!(world.line_of_sight(eye, g.board_centre), "{}: the board is in sight", s.id);
            }
        }
    }
}
