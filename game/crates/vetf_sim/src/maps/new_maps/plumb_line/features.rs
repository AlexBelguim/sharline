//! SKYFOOT's extraction features as data (MAP.md 8, 9, 10): drop zones, extracts, the Dispatcher's spawns and
//! patrol, the machine groups and the switches. Positions are design metres (x east, y north, z up; the plateau is
//! z 0), each on the floor it stands on (the tests check it). The numbers that time or weigh them (chances, countdowns,
//! the switches' holds) are in `assets/data/new_maps/plumb_line.ron` ([`super::data`]); the extraction code reads
//! both when it is hooked up (BUILD_NOTES.md, requests for the coordinator).
//!
//! Container and loose-loot spots are not here: they live in `game/assets/maps/plumb_line/loot.ron`
//! (design/systems/LOOT_SPAWNS.md).

/// A point on the map: design metres, and a facing (degrees, 0 = east, counter-clockwise) where it matters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
}

const fn at(x: f32, y: f32, z: f32, yaw: f32) -> Spot {
    Spot { x, y, z, yaw }
}

/// A drop zone (MAP.md 10.1): where a squad's pods land (two or three frames, spread round the centre).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropZone {
    pub id: &'static str,
    pub name: &'static str,
    pub centre: Spot,
    /// The landing points round the centre (a squad of up to three).
    pub pods: [Spot; 3],
}

const fn zone(id: &'static str, name: &'static str, x: f32, y: f32, z: f32, yaw: f32) -> DropZone {
    DropZone {
        id,
        name,
        centre: at(x, y, z, yaw),
        pods: [at(x - 6.0, y - 4.0, z, yaw), at(x + 6.0, y - 4.0, z, yaw), at(x, y + 6.0, z, yaw)],
    }
}

/// D1-D8, each facing roughly toward the anchor.
pub const DROP_ZONES: [DropZone; 8] = [
    zone("D1", "West plateau", 30.0, 560.0, 0.0, -10.0),
    zone("D2", "North-west shore", 300.0, 805.0, 0.0, -40.0),
    zone("D3", "North shore", 590.0, 795.0, 0.0, -105.0),
    zone("D4", "North-east", 965.0, 782.0, 0.0, -145.0),
    zone("D5", "East edge", 972.0, 300.0, 0.0, 160.0),
    zone("D6", "South plateau", 720.0, 34.0, 0.0, 120.0),
    zone("D7", "South, lower terrace", 470.0, 36.0, super::layout::LOWER_Z, 90.0),
    zone("D8", "West, lower terrace", 28.0, 300.0, super::layout::LOWER_Z, 20.0),
];

/// What opens an extract (MAP.md 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractRule {
    /// X1: board the climber in its window (or leap aboard); the ride ends at the lock ([`super::climber`]).
    Climber,
    /// X2: open while the Lamp House has power (switch I1).
    LampPower,
    /// X3: always open.
    Always,
    /// X4: fed one LINE CELL (a HALO CORE until keys exist), then open `balloon_open_s` for anyone.
    FedCell,
    /// X5: open in about half the raids, from the seed (`clinic_open_chance`).
    Seeded,
}

/// An extract: where, how big its zone is (a box, design metres), what opens it, how many at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extract {
    pub id: &'static str,
    pub name: &'static str,
    pub at: Spot,
    /// The zone's half size (x, y) and height.
    pub half: (f32, f32),
    pub height: f32,
    pub rule: ExtractRule,
    /// How many may count down at once (0: everyone aboard).
    pub capacity: u8,
}

/// X1-X5. The countdowns are `extracts` in the RON.
pub const EXTRACTS: [Extract; 5] = [
    Extract {
        id: "X1",
        name: "THE CLIMBER",
        at: at(500.0, 470.0, 12.0, 0.0),
        half: (8.0, 8.0),
        height: 5.0,
        rule: ExtractRule::Climber,
        capacity: 0,
    },
    Extract {
        id: "X2",
        name: "LAMP HOUSE",
        at: at(830.0, 730.0, 16.0, 0.0),
        half: (5.0, 5.0),
        height: 3.0,
        rule: ExtractRule::LampPower,
        capacity: 2,
    },
    Extract {
        id: "X3",
        name: "FREIGHT GATE RELAY",
        at: at(962.0, 88.0, 0.3, 0.0),
        half: (5.0, 5.0),
        height: 3.0,
        rule: ExtractRule::Always,
        capacity: 1,
    },
    Extract {
        id: "X4",
        name: "BALLOON UPLINK",
        at: at(92.0, 822.0, 0.0, 0.0),
        half: (4.0, 4.0),
        height: 3.0,
        rule: ExtractRule::FedCell,
        capacity: 0,
    },
    Extract {
        id: "X5",
        name: "CLINIC ROOF DISH",
        at: at(337.0, 173.0, super::layout::CLINIC_ROOF, 0.0),
        half: (4.0, 3.0),
        height: 3.0,
        rule: ExtractRule::Seeded,
        capacity: 1,
    },
];

/// The Dispatcher's spawn points (MAP.md 10.4): the tower's ops deck (`tower_spawn_chance`) or the Tension Bay's
/// control booth.
pub const BOSS_SPAWNS: [Spot; 2] = [at(338.0, 512.0, 30.0, 0.0), at(485.5, 696.0, -6.0, 270.0)];

/// Where a lured Dispatcher arrives late in the raid (`lure_spawn_s`): the line maintenance bay north of the tower,
/// behind a baffle wall, so no player sees him appear (the tests check no route has a line of sight to it). Not on
/// any map or HUD.
pub const BOSS_LATE_SPAWN: Spot = at(321.0, 527.0, 0.0, 0.0);

/// His patrol between departures: tower, skybridge, platform, the north cutting, the Tension Hall, and back (in
/// order, then reversed). Each point is on a floor he can walk.
pub const BOSS_PATROL: [Spot; 9] = [
    at(338.0, 512.0, 30.0, 0.0),
    at(311.0, 518.0, 30.0, 0.0),
    at(340.0, 500.0, 12.0, 0.0),
    at(400.0, 500.0, 12.0, 0.0),
    at(470.0, 500.0, 12.0, 0.0),
    at(488.0, 470.0, 12.0, 0.0),
    at(500.0, 524.0, 0.0, 90.0),
    at(500.0, 620.0, -6.0, 90.0),
    at(492.0, 690.0, -6.0, 90.0),
];

/// Where he stands from T-120 (`to_platform_s`): the west gate.
pub const BOSS_GATE: Spot = at(486.0, 470.0, 12.0, 0.0);

/// A machine group (MAP.md 10.3): its spawn point and the ground it keeps to (a centre and radius); the members and
/// chance are in the RON (`machines`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MachineGroup {
    pub id: &'static str,
    pub name: &'static str,
    pub spawn: Spot,
    pub roam_m: f32,
}

pub const MACHINES: [MachineGroup; 8] = [
    MachineGroup { id: "E1", name: "Yard pack west", spawn: at(720.0, 470.0, 0.0, 180.0), roam_m: 80.0 },
    MachineGroup { id: "E2", name: "Yard pack east", spawn: at(880.0, 400.0, 0.0, 180.0), roam_m: 80.0 },
    MachineGroup { id: "E3", name: "Spindle pack", spawn: at(260.0, 180.0, super::layout::LOWER_Z, 0.0), roam_m: 80.0 },
    MachineGroup { id: "E4", name: "Camp pack", spawn: at(220.0, 640.0, 0.0, 0.0), roam_m: 60.0 },
    MachineGroup { id: "E5", name: "Collar drones", spawn: at(500.0, 470.0, 30.0, 0.0), roam_m: 20.0 },
    MachineGroup { id: "E6", name: "The hauler", spawn: at(680.0, 230.0, 0.0, 0.0), roam_m: 90.0 },
    MachineGroup { id: "E7", name: "Lamp guard", spawn: at(830.0, 730.0, 16.0, 270.0), roam_m: 60.0 },
    MachineGroup { id: "E8", name: "Hall linemen", spawn: at(474.0, 620.0, 0.0, 90.0), roam_m: 70.0 },
];

/// The four platform sentries' posts: the winch drums' tops.
pub fn sentry_posts() -> [Spot; 4] {
    super::layout::DRUMS.map(|(x, y)| at(x, y, super::layout::DRUM_TOP, 0.0))
}

/// The containers this map's loot.ron uses: CONTAINERS.md id, (length along its front, width, height), for the
/// tests that stand them on the floor. `val_etf`'s `harbour/containers.rs` is the source; a test there checks they
/// agree.
pub const CONTAINER_SIZES: [(&str, (f32, f32, f32)); 17] = [
    ("supply_crate", (1.0, 1.2, 1.55)),
    ("ammo_box", (0.55, 0.8, 0.85)),
    ("med_case", (0.56, 0.66, 0.6)),
    ("weapon_case", (0.62, 1.3, 0.6)),
    ("secure_safe", (1.4, 0.8, 1.0)),
    ("gang_box", (0.9, 1.3, 1.45)),
    ("duffel", (0.55, 1.0, 0.45)),
    ("filing_cabinet", (1.15, 0.52, 1.36)),
    ("locker", (0.98, 0.86, 1.92)),
    ("cooler", (0.62, 0.95, 1.0)),
    ("ewaste_cage", (1.65, 1.25, 1.78)),
    ("backpack", (0.8, 0.56, 0.38)),
    ("frame_canister", (1.05, 1.2, 1.3)),
    ("drop_cache", (1.45, 1.3, 1.9)),
    ("climber_pod", (1.65, 1.15, 1.65)),
    ("tether_kit", (0.95, 1.35, 0.95)),
    ("cell_locker", (0.85, 1.2, 1.45)),
];

/// A switch (MAP.md 8): where its F prompt is (the floor in front of it) and what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Switch {
    pub id: &'static str,
    pub name: &'static str,
    pub at: Spot,
}

/// I1 at the power plant's switch house (by the turbine hall's west wall), I2 in the Tension Bay's booth, I3 at the
/// ops deck's console, I4 at the Spool Room's door (the vault is left for later: the door stands at the platform's
/// south-east corner).
pub const SWITCHES: [Switch; 4] = [
    Switch { id: "I1", name: "LAMP POWER", at: at(698.0, 660.0, 0.0, 0.0) },
    Switch { id: "I2", name: "SLACK LEVER", at: at(481.0, 696.5, -6.0, 90.0) },
    Switch { id: "I3", name: "DISPATCH CONSOLE", at: at(339.0, 513.5, 30.0, 90.0) },
    Switch { id: "I4", name: "SPOOL ROOM DOOR", at: at(532.0, 438.0, 12.0, 0.0) },
];
