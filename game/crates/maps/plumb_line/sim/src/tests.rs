//! SKYFOOT's tests: the layout (bounds, spawns, routes walked with the real controller, every layer change, the
//! ziplines), the features and loot spots (each on a floor, none inside anything), and the climber on its timetable
//! (a pure function of the tick, smooth, riders carried to the lock at 60 and 120 Hz, the gates, the late leap, the
//! switches).

use super::climber::{self, Departure, Phase, State, SwitchEvent, SwitchKind, SwitchLog};
use super::data::PlumbData;
use super::layout::*;
use super::{MAP_ID, ZIPLINES, features};
use crate::input::{Buttons, InputFrame};
use crate::level::{Level, Team};
use crate::maps::test_util::{self, HALF, inside_solid};
use crate::maps::{Rect, design, design_yaw};
use crate::movement::collision::BrushKind;
use crate::movement::{MoveMode, MoveModifiers, MoveState, step};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;
use vetf_sim::data::GameData;

/// The level for tests that never pose the movers (it stays at tick 0).
fn level() -> &'static Level {
    static L: OnceLock<Level> = OnceLock::new();
    L.get_or_init(|| super::build().expect("SKYFOOT builds"))
}

/// A level of its own, for a test that poses the movers.
fn fresh() -> Level {
    super::build().expect("SKYFOOT builds")
}

fn d() -> &'static PlumbData {
    PlumbData::embedded()
}

/// Design (x, y, z) of a Bevy point.
fn back(p: Vec3) -> (f32, f32, f32) {
    (p.x, -p.z, p.y)
}

/// The yaw that faces from `a` to `b` (Bevy points).
fn yaw_to(a: Vec3, b: Vec3) -> f32 {
    let dx = b.x - a.x;
    let dz = b.z - a.z;
    (-dx).atan2(-dz)
}

/// A walker on the real controller at `hz`, posing the movers each tick from `tick0` when `pose` is set.
struct Walker<'a> {
    level: &'a Level,
    st: MoveState,
    hz: f32,
    tick: u32,
    pose: bool,
}

impl<'a> Walker<'a> {
    fn new(level: &'a Level, x: f32, y: f32, z: f32) -> Self {
        let data = GameData::embedded();
        Walker {
            level,
            st: MoveState::spawn(design(x, y, z), data.movement.jetpack.fuel_s),
            hz: 60.0,
            tick: 0,
            pose: false,
        }
    }

    fn posed(mut self, tick: u32, hz: f32) -> Self {
        self.pose = true;
        self.tick = tick;
        self.hz = hz;
        self.level.pose_scripted(tick, hz);
        self
    }

    fn tick(&mut self, movement: Vec2, yaw: f32, buttons: u16) {
        let data = GameData::embedded();
        let mods = MoveModifiers::unarmored(&data);
        if self.pose {
            self.tick += 1;
            self.level.pose_scripted(self.tick, self.hz);
        }
        let input = InputFrame { movement, yaw, pitch: 0.0, buttons: Buttons(buttons), ..Default::default() };
        step(&data, self.level, &mut self.st, &input, &mods, 1.0 / self.hz);
        assert!(
            !inside_solid(self.level, &self.st),
            "inside something at {:?} (tick {})",
            back(self.st.pos),
            self.tick
        );
    }

    /// Walk (sprinting) toward design (x, y) until within 0.4 m; false if `secs` run out first.
    fn go(&mut self, x: f32, y: f32, secs: f32) -> bool {
        let target = design(x, y, 0.0);
        for _ in 0..(secs * self.hz) as usize {
            let p = self.st.pos;
            if Vec2::new(target.x - p.x, target.z - p.z).length() < 0.4 {
                return true;
            }
            let yaw = yaw_to(p, target);
            self.tick(Vec2::Y, yaw, Buttons::SPRINT);
        }
        false
    }

    fn idle(&mut self, secs: f32) {
        for _ in 0..(secs * self.hz).round() as usize {
            self.tick(Vec2::ZERO, 0.0, 0);
        }
    }

    fn at(&self) -> (f32, f32, f32) {
        back(self.st.pos)
    }
}

/// Walks `route` from `start` (each leg within `secs`) and returns where it ended.
fn walk_route(start: (f32, f32, f32), route: &[(f32, f32)], secs: f32) -> (f32, f32, f32) {
    walk_route_on(level(), start, route, secs)
}

/// [`walk_route`] on `level` (the dressed level, say).
pub(crate) fn walk_route_on(level: &Level, start: (f32, f32, f32), route: &[(f32, f32)], secs: f32) -> (f32, f32, f32) {
    let mut w = Walker::new(level, start.0, start.1, start.2);
    w.idle(0.2);
    for (i, &(x, y)) in route.iter().enumerate() {
        assert!(w.go(x, y, secs), "leg {i} to ({x}, {y}) from {start:?}: stuck at {:?}", w.at());
    }
    w.idle(0.5);
    w.at()
}

fn assert_reaches(start: (f32, f32, f32), route: &[(f32, f32)], z: f32, what: &str) {
    let end = walk_route(start, route, 30.0);
    assert!((end.2 - z).abs() < 0.15, "{what}: ended at {end:?}, wanted the floor at {z}");
}

// ---------------------------------------------------------------------------------------------- the layout

#[test]
fn it_is_built_by_name_and_fits_its_bounds() {
    let l = level();
    assert_eq!(l.name, MAP_ID);
    crate::register();
    assert_eq!(crate::maps::by_name(MAP_ID).map(|l| l.name), Some(MAP_ID.to_string()));
    assert_eq!(SITE, Rect::new(0.0, 0.0, 1000.0, 880.0), "MAP.md 4: 1000 x 880 m");
    for b in &l.world.brushes {
        assert!(b.min.x >= -1.01 && b.max.x <= 1001.01, "{:?}..{:?} leaves the site east-west", b.min, b.max);
        assert!(b.min.z >= -881.01 && b.max.z <= 1.01, "{:?}..{:?} leaves the site north-south", b.min, b.max);
        assert!(b.min.y >= KILL_Z - 0.01 && b.max.y <= SHAFT_CEILING + 1.01, "{:?}..{:?} out of height", b.min, b.max);
    }
    // the bounds are closed: nobody walks off the site
    for (from, yaw) in [
        ((5.0, 500.0, 0.0), 180.0),
        ((995.0, 500.0, 0.0), 0.0),
        ((500.0, 5.0, LOWER_Z), 270.0),
        ((200.0, 875.0, 0.0), 90.0),
    ] {
        let end = test_util::walk(l, design(from.0, from.1, from.2), design_yaw(yaw), 4.0);
        let (x, y, _) = back(end);
        assert!((0.0..=1000.0).contains(&x) && (0.0..=880.0).contains(&y), "walked out of the site to ({x}, {y})");
    }
}

#[test]
fn team_spawns_are_grounded_and_walk_away() {
    let l = level();
    test_util::assert_spawns_grounded(l);
    for team in [Team::A, Team::B] {
        let n = l.spawns.iter().filter(|s| s.team == Some(team)).count();
        assert!(n >= 10, "{team:?} has {n} spawns");
    }
    let data = GameData::embedded();
    for s in &l.spawns {
        test_util::assert_walks_away(l, MoveState::spawn(s.pos, data.movement.jetpack.fuel_s), s.yaw);
    }
}

#[test]
fn the_anchor_climbs_from_the_ground_to_the_gallery() {
    // every skirt ramp from the ground onto the terrace
    for (landing, ramp, rise) in SKIRT_RAMPS {
        let (lx, ly) = ((landing.x0 + landing.x1) / 2.0, (landing.y0 + landing.y1) / 2.0);
        let foot = match rise {
            crate::maps::Dir::West => (ramp.x1 + 3.0, ly),
            crate::maps::Dir::East => (ramp.x0 - 3.0, ly),
            crate::maps::Dir::South => (lx, ramp.y1 + 3.0),
            crate::maps::Dir::North => (lx, ramp.y0 - 3.0),
        };
        // off the landing, through the parapet's gap onto the terrace
        let inward = (
            lx + (CRADLE.0 - lx).signum() * 6.0 * ((lx - CRADLE.0).abs() > 55.0) as u8 as f32,
            ly + (CRADLE.1 - ly).signum() * 6.0 * ((ly - CRADLE.1).abs() > 55.0) as u8 as f32,
        );
        assert_reaches((foot.0, foot.1, 0.0), &[(lx, ly), inward], TERRACE_Z, "a skirt ramp");
    }
    // every terrace stair up onto the platform
    for (r, rise) in TERRACE_STAIRS {
        let (mx, my) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
        let (foot, top) = match rise {
            crate::maps::Dir::North => ((mx, r.y0 - 2.0), (mx, r.y1 + 2.0)),
            crate::maps::Dir::South => ((mx, r.y1 + 2.0), (mx, r.y0 - 2.0)),
            crate::maps::Dir::East => ((r.x0 - 2.0, my), (r.x1 + 2.0, my)),
            crate::maps::Dir::West => ((r.x1 + 2.0, my), (r.x0 - 2.0, my)),
        };
        assert_reaches((foot.0, foot.1, TERRACE_Z), &[top], PLATFORM_Z, "a terrace stair");
    }
    // both stairs from the platform up to the collar's gallery
    assert_reaches((463.0, 479.5, PLATFORM_Z), &[(488.0, 479.5)], GALLERY_Z, "the west gallery stair");
    assert_reaches((537.0, 460.5, PLATFORM_Z), &[(512.0, 460.5)], GALLERY_Z, "the east gallery stair");
    // the tunnel from the pit out to the south terrace
    assert_reaches((500.0, 458.0, PIT_Z), &[(500.0, 425.0)], TERRACE_Z, "the pit's tunnel");
    // the ring hall's portals: in from the west, out through the north cutting down to the hall floor
    assert_reaches(
        (430.0, 470.0, 0.0),
        // (the lanes at 445 and 525 run clear of the pillars, which stand on 450 and 520)
        &[(445.0, 470.0), (445.0, 525.0), (500.0, 525.0), (500.0, 560.0)],
        HALL_FLOOR,
        "the ring hall to the hall",
    );
}

#[test]
fn the_tension_hall_is_walked_end_to_end() {
    // in by the north cutting, along the floor, out up the bay's ramp to the plateau
    assert_reaches((500.0, 520.0, 0.0), &[(500.0, 550.0), (500.0, 690.0), (500.0, 735.0)], 0.0, "the hall end to end");
    // from the floor up the west gallery's stair and along the gallery
    assert_reaches(
        (477.7, 566.0, HALL_FLOOR),
        &[(477.7, 546.6), (474.2, 546.6), (474.2, 640.0)],
        0.0,
        "the west gallery",
    );
    // and the east one, mirrored
    assert_reaches(
        (522.3, 566.0, HALL_FLOOR),
        &[(522.3, 546.6), (525.8, 546.6), (525.8, 640.0)],
        0.0,
        "the east gallery",
    );
    // the outside stair onto the roof
    assert_reaches((469.0, 586.0, 0.0), &[(469.0, 601.5), (485.0, 601.5)], HALL_ROOF + 0.4, "the hall roof");
    // into the booth through its door
    assert_reaches((492.0, 690.0, HALL_FLOOR), &[(492.0, 696.1), (486.0, 696.1)], HALL_FLOOR, "the booth");
}

#[test]
fn the_tower_stair_goes_to_every_floor() {
    let mut w = Walker::new(level(), 313.4, 489.0, 0.0);
    w.idle(0.2);
    let lanes = [(313.4, 518.5), (310.5, 518.5), (310.5, 491.5), (313.4, 491.5)];
    // (the roof is closed: the_dispatch_towers_roof_is_closed)
    for (i, lvl) in TOWER_LEVELS[1..].iter().copied().enumerate() {
        let (a, b) = if i % 2 == 0 { (lanes[0], lanes[1]) } else { (lanes[2], lanes[3]) };
        assert!(w.go(a.0, a.1, 20.0), "flight {i}: stuck at {:?}", w.at());
        assert!((w.at().2 - lvl).abs() < 0.2, "flight {i} tops out at {:?}, wanted {lvl}", w.at());
        if i + 1 < TOWER_LEVELS.len() - 1 {
            assert!(w.go(b.0, b.1, 20.0), "landing {i}: stuck at {:?}", w.at());
        }
    }
    // every floor's landing door leads inside
    for &lvl in &TOWER_LEVELS[1..] {
        let north = ((lvl / 6.0).round() as i32) % 2 == 1;
        let y = if north { 518.4 } else { 491.6 };
        assert_reaches((311.5, y, lvl), &[(318.0, y), (322.0, 512.0)], lvl, "a tower floor's door");
    }
}

#[test]
fn the_skybridge_and_the_ops_balcony_connect() {
    // from the tower's +12 floor across the bridge to the platform
    assert_reaches(
        (338.0, 500.0, 12.0),
        &[(350.0, 500.0), (455.0, 500.0), (468.0, 500.0)],
        PLATFORM_Z,
        "the skybridge",
    );
    // the ops deck out to the balcony
    assert_reaches((340.0, 508.0, 30.0), &[(347.0, 508.0)], 30.0, "the balcony");
}

#[test]
fn the_visitor_centre_climbs_to_its_roof_and_terrace() {
    assert_reaches((533.0, 222.0, 0.0), &[(533.0, 230.0), (496.0, 229.0), (496.0, 252.0)], VC_FLOOR, "the first stair");
    assert_reaches(
        (496.0, 252.0, VC_FLOOR),
        &[(500.0, 286.0), (575.0, 286.0), (575.0, 262.0)],
        VC_ROOF,
        "the roof stair",
    );
    assert_reaches((496.0, 252.0, VC_FLOOR), &[(491.5, 251.2), (482.0, 251.2)], VC_FLOOR, "the viewing terrace");
    // in through the south door, out the north one onto the Processional
    assert_reaches(
        (533.0, 220.0, 0.0),
        &[
            (533.0, 230.0),
            (510.0, 240.0),
            (510.0, 284.0),
            (533.0, 286.0),
            (533.0, 296.0),
            (506.5, 340.0),
            (506.5, 365.0),
            (500.0, 400.0),
        ],
        0.0,
        "through the Visitor Centre",
    );
}

#[test]
fn the_yards_gantry_the_rim_and_the_outlying_stairs_climb() {
    assert_reaches((657.0, 308.0, 0.0), &[(657.0, 345.0)], GANTRY_Z, "the gantry stair");
    assert_reaches((401.5, 285.0, LOWER_Z), &[(401.5, 336.0)], 0.0, "the Shift Incline's stair");
    assert_reaches((151.5, 355.0, LOWER_Z), &[(151.5, 406.0)], 0.0, "the Camp Hoist's stair");
    assert_reaches((536.0, 24.0, LOWER_Z), &[(536.0, 165.0), (550.0, 165.0)], 0.0, "the Rim Road");
    assert_reaches((326.0, 163.0, LOWER_Z), &[(326.0, 178.5), (337.0, 173.0)], CLINIC_ROOF, "the clinic stair");
    assert_reaches((827.5, 686.0, 0.0), &[(827.5, 712.0)], LAMP_HOUSE.3, "the Lamp House stair");
}

#[test]
fn the_main_routes_walk_across_the_map() {
    // team A's spawn to the anchor and up its west ramp onto the terrace
    assert_reaches(
        (284.0, 500.0, 0.0),
        &[(425.0, 431.0), (436.5, 431.0), (436.5, 461.0)],
        TERRACE_Z,
        "spawn A to the anchor",
    );
    // team B's spawn along the east road into the ring hall
    assert_reaches((620.0, 470.0, 0.0), &[(565.0, 470.0), (548.0, 470.0)], 0.0, "spawn B to the ring hall");
    // the anchor's south portal down the Processional
    // (round the Splice's plinth on its east side)
    assert_reaches(
        (500.0, 420.0, 0.0),
        &[(500.0, 405.0), (506.5, 365.0), (506.5, 340.0), (500.0, 300.0)],
        0.0,
        "down the Processional",
    );
    // the yards to the camp along the north road
    assert_reaches(
        (640.0, 560.0, 0.0),
        // (legs under ~180 m: each has 30 s)
        &[(600.0, 660.0), (560.0, 760.0), (430.0, 760.0), (300.0, 760.0), (230.0, 630.0)],
        0.0,
        "the north road to the camp",
    );
    // Spindle's streets: the market square to the clinic
    assert_reaches((260.0, 180.0, LOWER_Z), &[(260.0, 159.0), (323.0, 159.0)], LOWER_Z, "Spindle");
}

#[test]
fn every_zipline_is_ridden_end_to_end() {
    let l = level();
    let data = GameData::embedded();
    let hang = 2.0;
    for (name, a, b) in ZIPLINES {
        // from the end a rider would grab at: its floor (the low end of Z5, the high end of the others)
        let (from, to) = if name == "Z5" { (a, b) } else { (a, b) };
        let floor = super::ground_under(from.0, from.1);
        assert!(
            from.2 - hang - floor < 1.0 && from.2 - hang - floor > -0.01,
            "{name}: grab height {} over the floor {floor}",
            from.2
        );
        let yaw = yaw_to(design(from.0, from.1, 0.0), design(to.0, to.1, 0.0));
        let (ticks, off) = test_util::ride_zipline(l, design(from.0, from.1, floor), MoveMode::Ground, yaw, None, 30.0);
        let end = ticks[off].pos;
        let (ex, ey, _) = back(end);
        let left = Vec2::new(ex - to.0, ey - to.1).length();
        assert!(left < 3.0, "{name} ends {left} m short of its far end at {:?}", back(end));
        // and the rider comes down on the far end's floor
        let mut st = ticks[off];
        let mods = MoveModifiers::unarmored(&data);
        for _ in 0..120 {
            step(&data, l, &mut st, &InputFrame::default(), &mods, 1.0 / 60.0);
        }
        let far = super::ground_under(to.0, to.1);
        assert!((back(st.pos).2 - far).abs() < 0.2, "{name}: landed at {:?}, the far floor is {far}", back(st.pos));
    }
}

#[test]
fn the_movers_and_static_brushes_are_tagged_for_the_art() {
    let (l, art) = super::build_art();
    // (the fill's brushes are drawn from its pieces: PlumbArt::fill)
    let drawn = l
        .world
        .brushes
        .iter()
        .enumerate()
        .filter(|(i, b)| !art.fill_brushes.contains(i) && b.look != crate::movement::collision::Look::Invisible)
        .count();
    assert_eq!(art.pieces.len(), drawn, "every drawn brush has a piece");
    assert_eq!(art.fill.len(), d().fill.pieces.len());
    assert!(!art.fill_brushes.is_empty());
    assert!(l.world.brushes.iter().filter(|b| b.kind == BrushKind::PlayerClip).all(|b| is_clip(b)));
    assert!(
        spindle_blocks().iter().any(|(r, h, _)| *r == CLINIC && (LOWER_Z + h - CLINIC_ROOF).abs() < 1e-4),
        "the clinic is a Spindle block"
    );
    assert_eq!(art.octagons.len(), DRUMS.len() + STACKS.len() + 1);
}

// ---------------------------------------------------------------------------------------------- features

/// The floor straight under design (x, y) from just above `z` (a point trace), if any.
fn floor_at(l: &Level, x: f32, y: f32, z: f32) -> Option<f32> {
    let from = design(x, y, z + 0.5);
    let t = l.world.trace_box(from, from - Vec3::Y * 3.0, Vec3::ZERO);
    (t.hit() && !t.start_solid).then_some(t.end.y)
}

fn assert_stands(l: &Level, what: &str, x: f32, y: f32, z: f32) {
    let f = floor_at(l, x, y, z).unwrap_or_else(|| panic!("{what} at ({x}, {y}, {z}): no floor under it"));
    assert!((f - z).abs() < 0.12, "{what} at ({x}, {y}, {z}): the floor is at {f}");
    let c = design(x, y, z) + Vec3::Y * (HALF.y + 0.03);
    assert!(l.world.box_free(c, HALF), "{what} at ({x}, {y}, {z}): a player there is inside something");
}

#[test]
fn every_feature_stands_on_a_floor() {
    let l = level();
    for z in &features::DROP_ZONES {
        assert_stands(l, z.id, z.centre.x, z.centre.y, z.centre.z);
        for p in z.pods {
            assert_stands(l, z.id, p.x, p.y, p.z);
        }
    }
    for e in features::EXTRACTS.iter().filter(|e| e.rule != features::ExtractRule::Climber) {
        assert_stands(l, e.id, e.at.x, e.at.y, e.at.z);
    }
    // X1 is the docked car: its zone holds the car's deck (posed at T-60), clear of the drive block in the middle
    let x1 = features::EXTRACTS.iter().find(|e| e.rule == features::ExtractRule::Climber).expect("X1");
    let docked = fresh();
    docked.pose_scripted(((t0() - 60.0) * 60.0) as u32, 60.0);
    for (dx, dy) in [(5.0f32, 0.0f32), (-5.0, 0.0), (0.0, 5.0), (0.0, -5.0)] {
        assert!(dx.abs() <= x1.half.0 && dy.abs() <= x1.half.1);
        assert_stands(&docked, x1.id, x1.at.x + dx, x1.at.y + dy, x1.at.z);
    }
    for (i, s) in features::BOSS_SPAWNS.iter().chain(&features::BOSS_PATROL).chain([&features::BOSS_GATE]).enumerate() {
        assert_stands(l, &format!("the Dispatcher's point {i}"), s.x, s.y, s.z);
    }
    let late = features::BOSS_LATE_SPAWN;
    assert_stands(l, "the Dispatcher's late spawn", late.x, late.y, late.z);
    for m in features::MACHINES.iter().filter(|m| m.id != "E5") {
        assert_stands(l, m.id, m.spawn.x, m.spawn.y, m.spawn.z);
    }
    for s in features::sentry_posts() {
        assert_stands(l, "a sentry post", s.x, s.y, s.z);
    }
    for s in &features::SWITCHES {
        assert_stands(l, s.id, s.at.x, s.at.y, s.at.z);
    }
    // every machine group has its chance in the RON
    for m in &features::MACHINES {
        let c = d().machines.iter().find(|c| c.id == m.id).unwrap_or_else(|| panic!("{} has no chance", m.id));
        assert!((0.0..=1.0).contains(&c.chance));
    }
}

// ---------------------------------------------------------------------------------------------- loot spots

/// `game/assets/maps/plumb_line/loot.ron` as LOOT_SPAWNS.md has it, read with the build mode's shared types.
pub(crate) mod loot {
    use crate::build_mode::Placements;

    pub const TEXT: &str = include_str!("../../../../../assets/maps/plumb_line/loot.ron");

    pub fn doc() -> Placements {
        Placements::from_ron(TEXT).expect("loot.ron parses")
    }

    pub const LOOSE: [&str; 3] = ["shelf", "desk", "ground"];

    /// A container's size (`features::CONTAINER_SIZES`, as val_etf's `harbour/containers.rs` has it).
    pub fn size(id: &str) -> Option<(f32, f32, f32)> {
        super::features::CONTAINER_SIZES.iter().find(|(i, _)| *i == id).map(|(_, s)| *s)
    }
}

#[test]
fn loot_spots_are_well_formed() {
    let doc = loot::doc();
    assert_eq!((doc.schema, doc.map_id.as_str()), (1, MAP_ID));
    assert_eq!(doc.origin, [0.0; 3]);
    let mut ids = std::collections::BTreeSet::new();
    for s in &doc.loot_spots {
        assert!(ids.insert(s.id.as_str()), "{} twice", s.id);
        assert!(s.id.starts_with("pl_"), "{}: ids start with the map's prefix", s.id);
        match (!s.choices.is_empty()).then_some(&s.choices) {
            Some(c) => {
                assert!(s.loot_table.is_empty(), "{}: choices and a table", s.id);
                assert!(!c.is_empty() && c.values().all(|w| *w > 0.0), "{}", s.id);
                for k in c.keys() {
                    assert!(k == "none" || loot::size(k).is_some(), "{}: unknown container {k}", s.id);
                }
                assert!(s.yaw_deg.is_some(), "{}: a container spot faces somewhere", s.id);
            }
            None => assert!(
                loot::LOOSE.contains(&s.loot_table.as_str()) || loot::size(&s.loot_table).is_some(),
                "{}: {}",
                s.id,
                s.loot_table
            ),
        }
        if let Some(g) = &s.group {
            assert!(doc.loot_groups.iter().any(|x| &x.id == g), "{}: no group {g}", s.id);
        }
        for p in [Some(s.spawn_chance), s.part_empty_chance].into_iter().flatten() {
            assert!((0.0..=1.0).contains(&p), "{}", s.id);
        }
        if let Some((a, b)) = s.count {
            assert!(a <= b && b <= 4, "{}", s.id);
        }
        assert!(s.spread_m.is_none_or(|r| r > 0.0 && r <= 1.0));
        assert!(["all", "extraction", "br", "tdm"].contains(&s.mode.as_str()), "{}", s.id);
    }
    for g in &doc.loot_groups {
        let n = doc.loot_spots.iter().filter(|s| s.group.as_deref() == Some(g.id.as_str())).count() as u32;
        assert!(g.min <= g.max && g.max <= n && g.min >= 1, "group {}: {}..{} of {n}", g.id, g.min, g.max);
    }
    // the map's own three containers are all used
    for own in ["climber_pod", "tether_kit", "cell_locker"] {
        assert!(doc.loot_spots.iter().any(|s| s.choices.contains_key(own)), "{own} unused");
    }
    // (the fill pass: loot in every POI and building, MAP.md 11's table)
    assert!(doc.loot_spots.len() >= 300, "{} spots", doc.loot_spots.len());
    assert!(doc.loot_groups.len() >= 15, "{} groups", doc.loot_groups.len());
}

#[test]
fn every_loot_spot_sits_on_a_floor_and_inside_nothing() {
    let l = level();
    let doc = loot::doc();
    let mut bad = vec![];
    for s in &doc.loot_spots {
        let [x, y, z] = s.position.map(|v| v as f32);
        match floor_at(l, x, y, z) {
            None => {
                bad.push(format!("{} at {:?}: nothing under it", s.id, s.position));
                continue;
            }
            Some(f) if (f - z).abs() >= 0.06 => {
                bad.push(format!("{} at {:?}: the surface is at {f}", s.id, s.position));
                continue;
            }
            _ => {}
        }
        let container = (!s.choices.is_empty())
            .then(|| s.choices.keys().filter(|k| *k != "none").filter_map(|k| loot::size(k)).collect::<Vec<_>>());
        match container {
            Some(sizes) => {
                let yaw = s.yaw_deg.unwrap_or(0.0).rem_euclid(360.0);
                let along_x = !(45.0..135.0).contains(&yaw) && !(225.0..315.0).contains(&yaw);
                for (len, wid, h) in sizes {
                    let (hx, hy) = if along_x { (len / 2.0, wid / 2.0) } else { (wid / 2.0, len / 2.0) };
                    // the whole footprint stands on the floor: every corner has it under it
                    for (cx, cy) in [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)] {
                        let (px, py) = (x + cx * 0.9, y + cy * 0.9);
                        let g = floor_at(l, px, py, z);
                        if !g.is_some_and(|g| (g - z).abs() < 0.06) {
                            bad.push(format!("{}: the corner ({px}, {py}) is not on the floor ({g:?})", s.id));
                        }
                    }
                    let (min, max) = Rect::new(x - hx, y - hy, x + hx, y + hy).bevy_box(z + 0.03, z + h);
                    let c = (min + max) / 2.0;
                    let half = (max - min) / 2.0 - Vec3::splat(0.01);
                    if !l.world.box_free(c, half) {
                        bad.push(format!(
                            "{} at {:?}: a {len} x {wid} x {h} box is inside something",
                            s.id, s.position
                        ));
                    }
                }
            }
            None => {
                let p = design(x, y, z + 0.05);
                if l.world.solid_at(p) || !l.world.box_free(p + Vec3::Y * 0.12, Vec3::splat(0.1)) {
                    bad.push(format!("{} at {:?}: no room for an item", s.id, s.position));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} problems:
{}",
        bad.len(),
        bad.join(
            "
"
        )
    );
}

// ---------------------------------------------------------------------------------------------- the climber

fn t0() -> f64 {
    climber::nominal_departure(d(), 0)
}

#[test]
fn the_timetable_is_a_pure_function_of_the_tick() {
    let a = climber::brushes_at(36_000, 60.0);
    let b = climber::brushes_at(36_000, 60.0);
    assert_eq!(a.0, b.0);
    assert_eq!(a.1, b.1);
    // the same moment at 60 and 120 Hz
    assert_eq!(climber::brushes_at(36_000, 60.0).0, climber::brushes_at(72_000, 120.0).0);
    // one period later, the same pose (no switches); the Shift Incline's car keeps its own 54 s cycle (the last three)
    let p = (d().timetable.period_s * 60.0) as u32;
    let (x, y) = (climber::brushes_at(30_000, 60.0).0, climber::brushes_at(30_000 + p, 60.0).0);
    assert_eq!(x[..x.len() - 3], y[..y.len() - 3]);
    let k = (d().incline.up_s + d().incline.top_s + d().incline.down_s + d().incline.bottom_s) as u32 * 60;
    let (x, y) = (climber::brushes_at(30_000, 60.0).0, climber::brushes_at(30_000 + k, 60.0).0);
    assert_eq!(x[x.len() - 3..], y[y.len() - 3..]);
    // always the same pieces in the same order (the climber's, the incline car's deck and two rails)
    let n = climber::car_piece_count() + 4 + SLEDGES.len() + 3;
    for tick in (0..80_000).step_by(997) {
        let (b, m) = climber::brushes_at(tick, 60.0);
        assert_eq!((b.len(), m.len()), (n, n));
    }
    assert!(super::scripted_at(&crate::raid_clock::RaidTime::new(0, 60.0)).is_some());
}

#[test]
fn the_cycle_runs_in_its_order() {
    let d = d();
    let t = t0();
    let log = SwitchLog::default();
    let at = |s: f64| State::at(d, t + s, &log);
    assert_eq!(at(-250.0).phase, Phase::Gone);
    assert_eq!(at(-150.0).phase, Phase::Descending);
    assert_eq!(at(-60.0).phase, Phase::Docked);
    assert_eq!(at(-60.0).deck_z, d.climber.dock_z);
    assert_eq!(at(10.0).phase, Phase::Ascending);
    assert_eq!(at(55.0).phase, Phase::Leaving);
    assert_eq!(at(200.0).phase, Phase::Gone);
    // the gates: shut, open through the boarding window, shut five seconds before departure
    assert_eq!(at(-80.0).gates_open, 0.0);
    assert_eq!(at(-60.0).gates_open, 1.0);
    assert_eq!(at(-4.0).gates_open, 0.0);
    assert_eq!(at(30.0).gates_open, 0.0);
    // the sledges: north as it docks, back south as it leaves
    assert_eq!(at(-100.0).sledge_y, 0.0);
    assert_eq!(at(-30.0).sledge_y, d.sledges.travel_m);
    assert_eq!(at(45.0).sledge_y, 0.0);
    // the pods open only after departure, the late ways on only to T+8
    assert!(!at(-10.0).pods_open(d) && at(5.0).pods_open(d));
    assert!(at(5.0).late_boarding(d) && !at(12.0).late_boarding(d));
    // the departure at tick 0 is a cycle too
    assert_eq!(State::at(d, 0.0, &log).phase, Phase::Ascending);
    // the timetable: 10:00, 20:00, 30:00 in a 35-minute raid
    let deps: Vec<f64> = (0..d.timetable.departures as i64).map(|k| climber::nominal_departure(d, k)).collect();
    assert_eq!(deps, vec![600.0, 1200.0, 1800.0]);
    assert!(deps.iter().all(|&s| s + 60.0 < d.timetable.raid_s as f64));
}

#[test]
fn the_car_moves_smoothly_and_climbs_slower_than_a_step_a_tick() {
    let d = d();
    let step_h = GameData::embedded().movement.ground.step_height;
    for (express, lock) in [(false, 50.0), (true, 32.0)] {
        let log = if express {
            SwitchLog { events: vec![SwitchEvent { at_s: 0.0, kind: SwitchKind::LampOn }] }
        } else {
            SwitchLog::default()
        };
        let dep = Departure::of(d, 0, &log);
        assert_eq!(dep.express, express);
        assert!((dep.lock_s(d) - (t0() + lock)).abs() < 1e-6, "lock at T+{lock}");
        for hz in [60.0f32, 120.0] {
            let start = ((t0() - 200.0) * hz as f64) as u32;
            let end = ((t0() + 120.0) * hz as f64) as u32;
            let mut prev = State::at(d, climber::secs(start, 0.0, hz), &log);
            for tick in start + 1..end {
                let s = State::at(d, climber::secs(tick, 0.0, hz), &log);
                let dz = s.deck_z - prev.deck_z;
                match (prev.phase, s.phase) {
                    (Phase::Descending, Phase::Descending) => assert!(dz <= 1e-4, "it rises on the way down at {tick}"),
                    (Phase::Ascending, Phase::Ascending) => {
                        assert!(dz >= -1e-4, "it sinks on the way up at {tick}");
                        assert!(
                            dz < step_h - 0.03,
                            "{hz} Hz{}: {dz} m in one tick at T+{}",
                            if express { " express" } else { "" },
                            s.since_departure
                        );
                    }
                    (Phase::Leaving, Phase::Leaving) if s.collides => {
                        assert!(dz < step_h - 0.03, "leaving: {dz} m a tick")
                    }
                    _ => {}
                }
                // no jumps while it can be stood on
                if prev.collides && s.collides {
                    assert!(dz.abs() < 30.0 / hz, "a jump of {dz} m at {tick}");
                }
                prev = s;
            }
        }
    }
}

#[test]
fn the_switches_delay_and_speed_the_departure() {
    let d = d();
    let t = t0();
    let pull = SwitchEvent { at_s: t - 30.0, kind: SwitchKind::SlackPulled };
    let log = SwitchLog { events: vec![pull] };
    let dep = Departure::of(d, 0, &log);
    assert!(dep.delayed);
    assert_eq!(dep.at_s, t + d.switches.slack_delay_s as f64);
    assert_eq!(dep.lock_s(d), t + 45.0 + 50.0);
    // the gates stay open until five seconds before the late departure, the car stays docked
    assert_eq!(State::at(d, t + 10.0, &log).gates_open, 1.0);
    assert_eq!(State::at(d, t + 10.0, &log).phase, Phase::Docked);
    assert_eq!(State::at(d, t + 41.0, &log).gates_open, 0.0);
    // once a cycle, only while docked
    assert!(!log.slack_allowed(d, t - 20.0), "a second pull");
    assert!(SwitchLog::default().slack_allowed(d, t - 20.0));
    assert!(!SwitchLog::default().slack_allowed(d, t - 100.0), "before the car docks");
    assert!(!SwitchLog::default().slack_allowed(d, t - 5.0), "after the window");
    // the next cycle is not delayed
    assert!(!Departure::of(d, 1, &log).delayed);
    // the lamp: powered at departure means express; switched off before it, not
    let on = SwitchLog { events: vec![SwitchEvent { at_s: 100.0, kind: SwitchKind::LampOn }] };
    assert!(Departure::of(d, 0, &on).express);
    let off = SwitchLog {
        events: vec![
            SwitchEvent { at_s: 100.0, kind: SwitchKind::LampOn },
            SwitchEvent { at_s: 500.0, kind: SwitchKind::LampOff },
        ],
    };
    assert!(!Departure::of(d, 0, &off).express);
}

#[test]
fn the_car_docks_flush_and_never_crushes_the_pit() {
    let d = d();
    let car = &d.climber.car;
    assert_eq!(d.climber.dock_z, PLATFORM_Z);
    let floor_bottom = d.climber.dock_z - car.floor_t;
    let player = GameData::embedded().movement.capsule.height_stand;
    assert!(floor_bottom - PIT_Z > player + 0.3, "{} m over the pit floor", floor_bottom - PIT_Z);
    assert!(floor_bottom > RIBBON_ANCHOR.1 + 0.05);
    // the car fits the pit, the shaft and the gallery's hole, and its deck meets the platform
    let w = car.half_w;
    let (cx, cy) = CRADLE;
    let deck = Rect::new(cx - w, cy - w, cx + w, cy + w);
    for hole in [PIT, SHAFT, Rect::new(cx - GALLERY_HOLE, cy - GALLERY_HOLE, cx + GALLERY_HOLE, cy + GALLERY_HOLE)] {
        assert!(hole.x0 < deck.x0 && hole.x1 > deck.x1 && hole.y0 < deck.y0 && hole.y1 > deck.y1);
    }
    assert!(deck.x0 - PIT.x0 < 0.5, "a step across onto the deck");
}

#[test]
fn the_car_never_runs_into_the_anchor() {
    let d = d();
    let l = level();
    // the static brushes round the shaft's column
    let column = Rect::new(CRADLE.0 - 12.0, CRADLE.1 - 12.0, CRADLE.0 + 12.0, CRADLE.1 + 12.0);
    let (cmin, cmax) = column.bevy_box(-100.0, 1000.0);
    let near: Vec<_> = l
        .world
        .brushes
        .iter()
        .filter(|b| {
            b.min.x < cmax.x
                && b.max.x > cmin.x
                && b.min.z < cmax.z
                && b.max.z > cmin.z
                && b.kind != BrushKind::PlayerClip
        })
        .collect();
    assert!(!near.is_empty());
    let log = SwitchLog::default();
    let mut s = t0() - 200.0;
    while s < t0() + 120.0 {
        let st = State::at(d, s, &log);
        for p in climber::pieces(d, &st).iter().filter(|p| {
            matches!(
                p.part,
                climber::Part::CarFloor
                    | climber::Part::CarDrive
                    | climber::Part::CarPost
                    | climber::Part::CarPanel
                    | climber::Part::CarRoof
                    | climber::Part::CarRail
                    | climber::Part::CarStair
                    | climber::Part::CarPod(_)
            )
        }) {
            let (min, max) = p.rect.bevy_box(p.z0, p.z1);
            for b in &near {
                let overlap = (max.x.min(b.max.x) - min.x.max(b.min.x))
                    .min(max.y.min(b.max.y) - min.y.max(b.min.y))
                    .min(max.z.min(b.max.z) - min.z.max(b.min.z));
                assert!(
                    overlap < 0.01,
                    "at T{:+.1} the car's {:?} runs into a brush {:?}..{:?}",
                    s - t0(),
                    p.part,
                    b.min,
                    b.max
                );
            }
        }
        s += 0.1;
    }
    // the gates and the sledges never meet the static ones either
    for open in [0.0, 0.5, 1.0] {
        for p in climber::gate_pieces(open) {
            let (min, max) = p.rect.bevy_box(p.z0, p.z1);
            let c = (min + max) / 2.0;
            assert!(
                l.world.brushes.iter().filter(|b| b.blocks_players()).all(|b| {
                    let o = (max.x.min(b.max.x) - min.x.max(b.min.x))
                        .min(max.y.min(b.max.y) - min.y.max(b.min.y))
                        .min(max.z.min(b.max.z) - min.z.max(b.min.z));
                    o < 0.01
                }),
                "a gate leaf at {open} meets the fence or the platform at {c}"
            );
        }
    }
    for y in [0.0, d.sledges.travel_m / 2.0, d.sledges.travel_m] {
        for p in climber::sledge_pieces(y) {
            let (min, max) = p.rect.bevy_box(p.z0 + 0.01, p.z1);
            let c = (min + max) / 2.0;
            assert!(
                l.world.box_free(c, (max - min) / 2.0 - Vec3::splat(0.01))
                    || !l.world.brushes.iter().any(|b| b.kind == BrushKind::Solid && b.min.y > HALL_FLOOR - 0.01 && {
                        let o = (max.x.min(b.max.x) - min.x.max(b.min.x))
                            .min(max.y.min(b.max.y) - min.y.max(b.min.y))
                            .min(max.z.min(b.max.z) - min.z.max(b.min.z));
                        o > 0.01
                    }),
                "a sledge {y} m north runs into something"
            );
        }
    }
}

/// Stand a rider on the docked car at T-2 and hold still; returns the walker after the lock (at `hz`).
fn ride(hz: f32, log_express: bool) -> (Level, f32) {
    let level = fresh();
    let d = d();
    let t = t0();
    let log = if log_express {
        SwitchLog { events: vec![SwitchEvent { at_s: 0.0, kind: SwitchKind::LampOn }] }
    } else {
        SwitchLog::default()
    };
    let dep = Departure::of(d, 0, &log);
    let start = ((t - 2.0) * hz as f64).round() as u32;
    let lock = (dep.lock_s(d) * hz as f64).floor() as u32;
    let (cx, cy) = CRADLE;
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let pose = |tick: u32| {
        let (b, m) = climber::brushes_at_with(tick, hz, &log);
        level.world.set_scripted(b, m);
    };
    pose(start);
    let mut st = MoveState::spawn(design(cx + 6.0, cy - 7.0, d.climber.dock_z), data.movement.jetpack.fuel_s);
    let mut worst = 0.0f32;
    for tick in start + 1..=lock {
        pose(tick);
        step(&data, &level, &mut st, &InputFrame::default(), &mods, 1.0 / hz);
        let s = State::at(d, climber::secs(tick, 0.0, hz), &log);
        let off = (st.pos.y - s.deck_z).abs();
        worst = worst.max(off);
        assert!(
            off < 0.4,
            "{hz} Hz: at T{:+.2} the rider is {off} m off the deck ({} vs {})",
            s.since_departure,
            st.pos.y,
            s.deck_z
        );
        assert!(climber::aboard(d, &s, st.pos), "{hz} Hz: fell off at T{:+.2}", s.since_departure);
        assert!(!inside_solid(&level, &st), "{hz} Hz: inside the car at T{:+.2}", s.since_departure);
    }
    let _ = st;
    (level, worst)
}

#[test]
fn a_rider_is_carried_to_the_lock_at_60_hz() {
    let (_, worst) = ride(60.0, false);
    assert!(worst < 0.4);
}

#[test]
fn a_rider_is_carried_to_the_lock_at_120_hz() {
    let (_, worst) = ride(120.0, false);
    assert!(worst < 0.4);
}

#[test]
fn a_rider_is_carried_on_the_express() {
    let (_, worst) = ride(60.0, true);
    assert!(worst < 0.4);
}

#[test]
fn the_gates_let_riders_on_only_in_the_window() {
    let d = d();
    let hz = 60.0;
    let (cx, cy) = CRADLE;
    // open (T-40): in through the west gate and onto the deck
    let level = fresh();
    let mut w = Walker::new(&level, cx - 14.0, cy, PLATFORM_Z).posed(((t0() - 40.0) * hz as f64) as u32, hz);
    assert!(w.go(cx - 5.5, cy, 6.0), "blocked at {:?}", w.at());
    w.idle(0.3);
    let s = State::at(d, climber::secs(w.tick, 0.0, hz), &SwitchLog::default());
    assert!(climber::aboard(d, &s, w.st.pos), "not aboard at {:?}", w.at());
    // shut (T-3): the leaf stops them at the fence
    let level = fresh();
    let mut w = Walker::new(&level, cx - 14.0, cy, PLATFORM_Z).posed(((t0() - 3.0) * hz as f64) as u32, hz);
    assert!(!w.go(cx - 5.5, cy, 2.5), "walked through a shut gate to {:?}", w.at());
    assert!(w.at().0 < cx - FENCE_HALF - climber::GATE_OUT, "{:?}", w.at());
}

#[test]
fn the_collar_leap_gets_a_late_rider_aboard() {
    let d = d();
    let hz = 60.0;
    let (cx, cy) = CRADLE;
    let level = fresh();
    // on the gallery at the west leap gap at T+6.5, the car rising toward it
    let mut w =
        Walker::new(&level, cx - GALLERY_HOLE - 2.0, cy, GALLERY_Z).posed(((t0() + 6.5) * hz as f64) as u32, hz);
    w.idle(0.2);
    for _ in 0..(1.2 * hz) as usize {
        w.tick(Vec2::Y, design_yaw(0.0), Buttons::SPRINT);
    }
    w.idle(4.0);
    let s = State::at(d, climber::secs(w.tick, 0.0, hz), &SwitchLog::default());
    assert_eq!(s.phase, Phase::Ascending);
    assert!(climber::aboard(d, &s, w.st.pos), "the leap missed: {:?}, the deck at {}", w.at(), s.deck_z);
}

// ---------------------------------------------------------------------------------------------- the fill pass

/// Every fill piece is valid in the builder's own terms, with a unique `pl_` id and a builder paint.
#[test]
fn the_fill_pieces_are_valid_builder_pieces() {
    let fill = &d().fill;
    assert!(fill.pieces.len() > 1000, "{} pieces", fill.pieces.len());
    let builder = crate::build_mode::data::BuilderData::embedded();
    let mut ids = std::collections::BTreeSet::new();
    for p in &fill.pieces {
        assert!(ids.insert(p.id.as_str()), "{} twice", p.id);
        assert!(p.id.starts_with("pl_"), "{}", p.id);
        assert!(builder.paints.iter().any(|q| q.name == p.paint), "{}: no paint {}", p.id, p.paint);
        let [x, y, _] = p.position;
        assert!((0.0..=1000.0).contains(&x) && (0.0..=880.0).contains(&y), "{} is off the site", p.id);
        crate::build_mode::blockout::export_piece(p, [0.0; 3], &builder).unwrap_or_else(|e| panic!("{}: {e:?}", p.id));
    }
    // every hollowed block's interior is open (no massing left inside)
    let l = level();
    for &(x0, y0, x1, y1) in &fill.hollow {
        let z = if x1 < 540.0 && y1 < 400.0 { LOWER_Z } else { 0.0 };
        let c = design((x0 + x1) / 2.0, (y0 + y1) / 2.0, z + 3.0);
        let massing = l.world.brushes.iter().any(|b| {
            b.kind != BrushKind::PlayerClip
                && b.min.x <= x0 + 0.01
                && b.max.x >= x1 - 0.01
                && b.min.z <= -y1 + 0.01
                && b.max.z >= -y0 - 0.01
                && b.min.y < c.y
                && b.max.y > c.y
        });
        assert!(!massing, "massing still fills ({x0}, {y0}, {x1}, {y1})");
    }
}

/// The raid's markers (the RON, builder format) agree with the features' drop zones and extracts.
#[test]
fn the_raid_markers_agree_with_the_features() {
    let fill = &d().fill;
    for z in &features::DROP_ZONES {
        let pods: Vec<_> = fill.spawns.iter().filter(|s| s.group.as_deref() == Some(z.id)).collect();
        assert_eq!(pods.len(), 3, "{}: three pods", z.id);
        for (s, p) in pods.iter().zip(z.pods) {
            let [x, y, h] = s.position.map(|v| v as f32);
            assert!((x - p.x).abs() < 0.01 && (y - p.y).abs() < 0.01 && (h - p.z).abs() < 0.01, "{}", s.id);
            assert_eq!(s.mode, "extraction");
        }
    }
    assert_eq!(fill.spawns.len(), 3 * features::DROP_ZONES.len());
    for e in &features::EXTRACTS {
        let m = fill.extracts.iter().find(|m| m.id == e.id).unwrap_or_else(|| panic!("{} has no marker", e.id));
        let [x, y, z] = m.position.map(|v| v as f32);
        assert!((x - e.at.x).abs() < 0.01 && (y - e.at.y).abs() < 0.01 && (z - e.at.z).abs() < 0.01, "{}", e.id);
        assert_eq!(m.name, e.name);
        let size = m.size_m.expect("a box zone");
        assert!((size[0] as f32 - 2.0 * e.half.0).abs() < 0.01 && (size[1] as f32 - 2.0 * e.half.1).abs() < 0.01);
    }
    assert_eq!(fill.extracts.len(), features::EXTRACTS.len());
    let nav = &fill.nav;
    for z in &features::DROP_ZONES {
        assert!(nav.nodes.iter().any(|n| n.id == z.id && n.kind == "spawn"), "{} is not a nav spawn", z.id);
    }
    for e in &features::EXTRACTS {
        assert!(nav.nodes.iter().any(|n| n.id == e.id && n.kind == "extract"), "{} is not a nav extract", e.id);
    }
}

/// One nav edge walked with the real controller, `from` to `to` or back: None, or where it got stuck.
fn walk_edge(nav: &super::data::Nav, e: &super::data::NavEdge, back: bool) -> Option<String> {
    let node = |id: &str| nav.nodes.iter().find(|n| n.id == id).unwrap_or_else(|| panic!("no nav node {id}"));
    let (a, b) = if back { (node(&e.to), node(&e.from)) } else { (node(&e.from), node(&e.to)) };
    let mut pts: Vec<(f32, f32)> = e.via.clone();
    if back {
        pts.reverse();
    }
    pts.push((b.at.0, b.at.1));
    // (5 cm up: a node on a raised pad starts clear of its top)
    let mut w = Walker::new(level(), a.at.0, a.at.1, a.at.2 + 0.05);
    w.idle(0.2);
    let mut from = (a.at.0, a.at.1);
    for (i, &(x, y)) in pts.iter().enumerate() {
        let secs = Vec2::new(x - from.0, y - from.1).length() / 2.5 + 8.0;
        if !w.go(x, y, secs) {
            return Some(format!("{} -> {}: leg {i} to ({x}, {y}): stuck at {:?}", a.id, b.id, w.at()));
        }
        from = (x, y);
    }
    w.idle(0.5);
    let end = w.at();
    ((end.2 - b.at.2).abs() > 0.2)
        .then(|| format!("{} -> {}: ended at {end:?}, wanted the floor at {}", a.id, b.id, b.at.2))
}

/// MAP.md 10: every extract is reached from every drop zone and team spawn, on foot, with the real controller: each
/// edge of the nav graph is walked both ways (stairs down as well as up), then every spawn must reach every extract
/// on the edges that walked.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow: cargo test -p vetf_map_plumb_line --features slow-tests")]
fn every_extract_is_reached_from_every_spawn() {
    let nav = &d().fill.nav;
    let mut fails = vec![];
    let mut walked: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
    for e in &nav.edges {
        for back in [false, true] {
            match walk_edge(nav, e, back) {
                Some(f) => fails.push(f),
                None => {
                    let (a, b) = if back { (&e.to, &e.from) } else { (&e.from, &e.to) };
                    walked.entry(a.as_str()).or_default().push(b.as_str());
                }
            }
        }
    }
    let mut unreached = vec![];
    for s in nav.nodes.iter().filter(|n| n.kind == "spawn") {
        let mut seen = std::collections::BTreeSet::from([s.id.as_str()]);
        let mut todo = vec![s.id.as_str()];
        while let Some(n) = todo.pop() {
            for &m in walked.get(n).into_iter().flatten() {
                if seen.insert(m) {
                    todo.push(m);
                }
            }
        }
        for x in nav.nodes.iter().filter(|n| n.kind == "extract") {
            if !seen.contains(x.id.as_str()) {
                unreached.push(format!("{} -> {}", s.id, x.id));
            }
        }
    }
    assert!(
        fails.is_empty() && unreached.is_empty(),
        "unreached: {unreached:?}\n{} edges failed:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

// (The fill's cover rule, "something solid within 12.5 m of every point of a main route", is replaced by the story
// layout's spacing rule, STORY_LAYOUT.md 4.1: `story_tests::every_route_passes_something_every_90_m`.)

/// Every loot spot can be reached: a player stands within 2.5 m of it, on a floor no more than 2 m below it.
#[test]
fn every_loot_spot_has_standing_room_next_to_it() {
    let l = level();
    let mut bad = vec![];
    for s in &loot::doc().loot_spots {
        let [x, y, z] = s.position.map(|v| v as f32);
        let room = (0..16).any(|k| {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            [0.9f32, 1.5, 2.2].iter().any(|&r| {
                let (px, py) = (x + r * a.cos(), y + r * a.sin());
                let from = design(px, py, z + 0.4);
                let t = l.world.trace_box(from, from - Vec3::Y * 2.4, Vec3::ZERO);
                if !t.hit() || t.start_solid {
                    return false;
                }
                let c = t.end + Vec3::Y * (HALF.y + 0.03);
                l.world.box_free(c, HALF)
            })
        });
        if !room {
            bad.push(format!("{} at {:?}", s.id, s.position));
        }
    }
    assert!(bad.is_empty(), "{} spots nobody can stand next to:\n{}", bad.len(), bad.join("\n"));
}

/// The Dispatcher (the user's decisions): about a third of raids; a lure brings him late, from a point nobody sees
/// (no line of sight from any outdoor route to his head), before the second boarding window; never aboard in PvP.
#[test]
fn the_dispatchers_late_spawn_is_hidden() {
    let disp = &d().dispatcher;
    assert!((0.3..=0.36).contains(&disp.chance), "about a third of raids: {}", disp.chance);
    assert!(!disp.boards_car_in_raids, "PvP climber rides are player against player");
    let t2 = d().timetable.first_departure_s + d().timetable.period_s;
    assert!(disp.lure_spawn_s > d().timetable.first_departure_s && disp.lure_spawn_s < t2 + disp.to_platform_s);
    let l = level();
    let p = features::BOSS_LATE_SPAWN;
    let nav = &d().fill.nav;
    let node = |id: &str| nav.nodes.iter().find(|n| n.id == id).expect("a nav node");
    let mut seen = vec![];
    let mut looked = 0;
    for e in nav.edges.iter().filter(|e| e.cover) {
        let (a, b) = (node(&e.from), node(&e.to));
        let mut pts = vec![(a.at.0, a.at.1, a.at.2)];
        pts.extend(e.via.iter().map(|v| (v.0, v.1, a.at.2)));
        pts.push((b.at.0, b.at.1, b.at.2));
        for leg in pts.windows(2) {
            let (q, r) = (Vec2::new(leg[0].0, leg[0].1), Vec2::new(leg[1].0, leg[1].1));
            let len = (r - q).length();
            let mut s = 0.0;
            while s <= len {
                let c = q + (r - q) * (s / len.max(1e-3));
                s += 5.0;
                if c.distance(Vec2::new(p.x, p.y)) > 150.0 {
                    continue;
                }
                let Some(f) = floor_at(l, c.x, c.y, leg[0].2) else { continue };
                looked += 1;
                let eye = design(c.x, c.y, f + 1.6);
                for h in [1.6, 2.6] {
                    let head = design(p.x, p.y, p.z + h);
                    let t = l.world.trace_box(eye, head, Vec3::ZERO);
                    if !t.hit() {
                        seen.push(format!("{} -> {} at ({:.0}, {:.0})", e.from, e.to, c.x, c.y));
                    }
                }
            }
        }
    }
    assert!(looked > 20, "only {looked} route points near it");
    assert!(seen.is_empty(), "the late spawn is seen from {seen:?}");
}

// ---------------------------------------------------------------------------------------------- the story's set pieces

/// STORY_LAYOUT 8: a rider who steps aboard the Shift Incline's car at its foot during the wait there is carried up
/// with the car and steps off onto the plateau at the head, at 60 and at 120 Hz.
#[test]
fn the_shift_incline_carries_a_rider_up_the_rim() {
    let i = d().incline;
    for hz in [60.0, 120.0] {
        let level = fresh();
        // the foot's wait: 39..54 s of each cycle; board at 41 s
        let t0 = (41.0 * hz) as u32;
        let mut w = Walker::new(&level, 404.5, 286.0, LOWER_Z).posed(t0, hz);
        w.idle(0.3);
        assert!(w.go(404.5, 292.5, 4.0), "aboard at the foot: {:?}", w.at());
        // ride: the car leaves at 54 s and is at the head at 66 s
        w.idle(66.5 - 41.0 - (w.tick - t0) as f32 / hz);
        let at = w.at();
        assert!(
            (at.2 - i.head_z).abs() < 0.2 && at.1 > i.head_y - i.car_len_m,
            "carried to the head: {at:?} ({hz} Hz)"
        );
        assert!(w.go(404.5, 336.0, 4.0), "off onto the plateau: {:?}", w.at());
        assert!(w.at().2.abs() < 0.15, "on the plateau: {:?}", w.at());
    }
}

/// The car's collision is a pure function of the tick: the same at a tick whatever came before.
#[test]
fn the_shift_incline_car_is_a_function_of_the_tick() {
    let (a, _) = super::scripted_at(&crate::raid_clock::RaidTime { tick: 3000, hz: 60.0, seed: 0 }).unwrap();
    let (b, _) = super::scripted_at(&crate::raid_clock::RaidTime { tick: 3000, hz: 60.0, seed: 0 }).unwrap();
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((x.min, x.max), (y.min, y.max));
    }
}

/// The fallen ribbon's chute is walkable: from the plateau by the memorial, down over the Rim onto the lower
/// terrace.
#[test]
fn the_fallen_ribbon_chute_goes_down_the_rim() {
    let ((ax, ay, _), (bx, by, _)) = RIBBON_CHUTE;
    // (in along the chute's line from the plateau, onto it 1.5 m down)
    let (dx, dy) = ((bx - ax) / (bx - ax).hypot(by - ay), (by - ay) / (bx - ax).hypot(by - ay));
    let on = (ax + dx * 1.5, ay + dy * 1.5);
    let end = walk_route((ax - dx * 4.0, ay - dy * 4.0, 0.0), &[on, (bx, by), (bx, by - 5.0)], 20.0);
    assert!((end.2 - LOWER_Z).abs() < 0.15, "down on the lower terrace: {end:?}");
    let end = walk_route((bx, by - 5.0, LOWER_Z), &[(bx, by), on, (ax - dx * 4.0, ay - dy * 4.0)], 20.0);
    assert!(end.2.abs() < 0.15, "and back up: {end:?}");
}

/// STORY_LAYOUT 3.3: the tower's roof is closed. The fire stair climbs to the ops deck (+30) and stops at the chained
/// gate; nobody stands on the roof.
#[test]
fn the_dispatch_towers_roof_is_closed() {
    let level = level();
    let (x0, x1) = STAIR_LANES[1];
    let mid = (x0 + x1) / 2.0;
    let mut w = Walker::new(level, mid, 519.0, TOWER_LEVELS[5]);
    w.idle(0.3);
    let reached = w.go(mid, 494.0, 8.0);
    assert!(!reached && w.at().2 < TOWER_LEVELS[5] + 0.5, "the gate stops the last flight: {:?}", w.at());
    // no frame fits on the roof: the clip over the tower fills the room above it
    for (x, y) in [(330.0, 512.0), (318.0, 492.0), (343.0, 518.0)] {
        assert!(
            !level.world.box_free(design(x, y, TOWER_ROOF + HALF.y + 0.05), HALF),
            "room on the roof at ({x}, {y})"
        );
    }
}

/// STORY_LAYOUT 7, N1: the ops deck sees east and south through its glass; its west and north shutters are down.
#[test]
fn the_ops_decks_shutters_are_down_west_and_north() {
    let level = level();
    // from the deck's north-east quarter, clear of the core (326-334, 501-509), through the glass's middles
    let eye = design(338.0, 512.0, TOWER_LEVELS[5] + 1.6);
    let sees = |x: f32, y: f32| {
        let to = design(x, y, TOWER_LEVELS[5] + 1.6);
        let d = to - eye;
        let len = d.length();
        // past its own wall (the deck is 15 m to a face) and 20 m beyond
        level.world.raycast(eye + d / len * 7.0, d / len, 30.0).is_none()
    };
    assert!(sees(368.0, 512.0), "east, over the skybridge");
    assert!(sees(338.0, 470.0), "south");
    assert!(!sees(300.0, 512.0), "west: shuttered");
    assert!(!sees(338.0, 545.0), "north: shuttered");
}

/// STORY_LAYOUT 3.7: the crushed lots are open ground (rubble is the dressing's), and the terraces' joins close
/// their side streets at the rows they join.
#[test]
fn spindles_crushed_lots_are_gone_and_its_terraces_are_joined() {
    let crushed = crushed_lots();
    assert_eq!(crushed.len(), 4, "the lots the fall line crosses that are not enterable");
    for r in &crushed {
        assert!(!in_spindle_block((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0), "{r:?} still stands");
        assert!(ribbon_fall_dist((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0) < CRUSH_M);
    }
    // a join: (180, 110) to (208, 110) closes the side street x 198..208 at that row
    assert!(in_spindle_block(203.0, 117.0));
    // the market square stays open
    assert!(!in_spindle_block(259.0, 187.0));
}
