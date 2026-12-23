//! The campaign's data shapes (`game/assets/data/campaign/`, `design/systems/CAMPAIGN.md` 7.2): `campaign.ron`,
//! `objectives.ron`, `radio.ron`, `intel.ron` and one `missions/<id>.ron` per mission.
//!
//! Positions are in the design frame (x east, y north, z up, metres), as in every map's layout; the game converts once
//! ([`crate::maps::design`]). Angles in degrees, design yaw (0 faces east, counter-clockwise).

use crate::ai::BotSkill;
use crate::inventory::Grant;
use crate::machines::Kind;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A design-frame point.
pub type P3 = (f32, f32, f32);

/// The point in the level's (Bevy) frame.
pub fn bevy(p: P3) -> Vec3 {
    crate::maps::design(p.0, p.1, p.2)
}

// ---------------------------------------------------------------------------------------------- campaign.ron

/// The three difficulties (DIRECTION_LOG 58: STANDARD, HARD and IRON; CAMPAIGN.md 4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Difficulty {
    #[default]
    Standard,
    Hard,
    Iron,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Standard, Difficulty::Hard, Difficulty::Iron];

    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Standard => "STANDARD",
            Difficulty::Hard => "HARD",
            Difficulty::Iron => "IRON",
        }
    }

    /// The next one round (the lobby's toggle).
    pub fn next(self) -> Self {
        match self {
            Difficulty::Standard => Difficulty::Hard,
            Difficulty::Hard => Difficulty::Iron,
            Difficulty::Iron => Difficulty::Standard,
        }
    }
}

/// One difficulty's numbers (`campaign.ron` `difficulty`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DifficultySpec {
    /// Frames each player may use in a mission (`None`: unlimited).
    pub frames_per_player: Option<u8>,
    /// The wait before a new pod (s; `None`: no respawn, IRON).
    pub respawn_s: Option<f32>,
    /// How long a downed frame's link holds for a squad reboot (s). Reboots come with build step 9.
    pub reboot_window_s: f32,
    /// Enemy damage and enemy count multipliers.
    pub enemy_damage: f32,
    pub enemy_count: f32,
    /// A wipe goes back to the last checkpoint (`false`: the whole mission fails).
    pub fail_to_checkpoint: bool,
    /// Extra reward crates at the debrief.
    pub bonus_crates: u8,
}

/// A squad's size range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Players {
    pub min: u8,
    pub max: u8,
}

/// The enemy wave scaling with the squad (CAMPAIGN.md 3): each spawn's count times `1 + per_extra × (players - 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Scaling {
    pub per_extra_player: f32,
}

/// The drop: every frame comes in by pod (CAMPAIGN.md 2.2, 4.3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DropRules {
    /// From the mission's start (or a respawn) until the frame steps out of its pod (s).
    pub fall_s: f32,
    /// A respawn pod lands this far from the living squad member it drops next to (m).
    pub near_m: f32,
    /// How far apart the squad's pods land in the drop zone (m).
    pub spread_m: f32,
    /// The pod's fall, a short one of the battle royale's (`battle_royale.ron` `drop`).
    pub pod: PodRules,
}

/// A campaign pod's fall: it starts `height_m` up and `slant_m` across from its landing, from the compass bearing
/// `from_deg` (0 north, 90 east); its thrusters brake it over the last `brake_m` to hit at `impact_mps`; the frame
/// steps out `step_out_s` after the impact (within the drop's `fall_s`), `step_out_m` from the pod.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PodRules {
    pub height_m: f32,
    pub slant_m: f32,
    pub from_deg: f32,
    pub brake_m: f32,
    pub impact_mps: f32,
    pub step_out_s: f32,
    pub step_out_m: f32,
}

impl DropRules {
    /// The pod's fall as the battle royale's pods take it ([`crate::royale::landing::PodFall`]): the whole drop is
    /// `fall_s`, the step-out included.
    pub fn pod_spec(&self) -> crate::royale::DropSpec {
        let p = &self.pod;
        crate::royale::DropSpec {
            fall_s: (self.fall_s - p.step_out_s).max(0.1),
            start_height_m: p.height_m,
            slant_m: p.slant_m,
            from_deg: p.from_deg,
            brake_height_m: p.brake_m,
            impact_speed_mps: p.impact_mps,
            step_out_s: p.step_out_s,
            step_out_m: p.step_out_m,
        }
    }
}

/// A chapter: its number, title and missions in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chapter {
    pub number: u8,
    pub title: String,
    /// The maps its missions play on (the mission select's card art).
    pub maps: Vec<String>,
    pub missions: Vec<String>,
}

/// A LOANER kit (CAMPAIGN.md 4.1): the House's kit a frame drops with, like the deathmatch loadout with no points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoanerKit {
    /// The kit's name in the briefing.
    pub name: String,
    pub weapon: String,
    #[serde(default)]
    pub attachments: Vec<String>,
    pub sidearm: Option<String>,
    /// The shield tank's grade (0: none).
    pub tank: u8,
}

/// An enemy role a wave names (ENEMIES.md's units; until its NPC frames exist, a seat bot: CAMPAIGN.md 5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoleSpec {
    /// Its callsign on the kill feed and the scoreboard ("DOCKER", "FOREMAN").
    pub name: String,
    /// A Caretakers' machine (`machines.ron`) in place of a seat bot: it has no gun of its own here.
    #[serde(default)]
    pub machine: Option<Kind>,
    /// A boss or one of his dockers (`bosses.ron`), with the gun, health and shield it has there.
    #[serde(default)]
    pub crew: Option<CrewRole>,
    /// What it carries besides its gear, for whoever searches its wreck.
    #[serde(default)]
    pub carries: Vec<Grant>,
    /// Its gun (`weapons.ron` id) and sidearm.
    #[serde(default)]
    pub weapon: String,
    #[serde(default)]
    pub sidearm: Option<String>,
    /// Health times this (the lead frame's extra toughness).
    #[serde(default = "one")]
    pub health_mult: f32,
    /// Its skill (`None`: the match's BOT SKILL).
    #[serde(default)]
    pub skill: Option<BotSkill>,
    /// A boss or lead frame (its name and health bar show while it fights).
    #[serde(default)]
    pub lead: bool,
}

/// Who of a boss's crew (`bosses.ron` `crews`) a role is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CrewRole {
    /// The boss: he comes down on his wire from `from_above_m` over his spawn point (0: he stands there) and hunts the
    /// squad. `unbeatable`: no part of him drops below his crew's `tutorial_floor`.
    Boss {
        crew: String,
        #[serde(default)]
        from_above_m: f32,
        #[serde(default)]
        unbeatable: bool,
    },
    /// His docker number `n` (from 0).
    Docker { crew: String, n: u8 },
}

impl CrewRole {
    pub fn crew(&self) -> &str {
        match self {
            CrewRole::Boss { crew, .. } | CrewRole::Docker { crew, .. } => crew,
        }
    }
}

fn one() -> f32 {
    1.0
}

/// `campaign.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignFile {
    pub players: Players,
    pub scaling: Scaling,
    pub difficulty: BTreeMap<Difficulty, DifficultySpec>,
    pub drop: DropRules,
    /// At most this many enemies alive at once (seat bots take player seats until NPC frames exist: the host also
    /// keeps it within the free seats). Spawns past it wait their turn.
    pub max_alive: u8,
    /// How long the debrief shows before the lobby (s).
    pub debrief_s: f32,
    /// A dead enemy's frame stays this long before it goes (s).
    pub corpse_s: f32,
    pub chapters: Vec<Chapter>,
    pub loaner_kits: BTreeMap<String, LoanerKit>,
    pub roles: BTreeMap<String, RoleSpec>,
}

impl CampaignFile {
    pub fn difficulty(&self, d: Difficulty) -> DifficultySpec {
        self.difficulty.get(&d).copied().unwrap_or(DifficultySpec {
            frames_per_player: None,
            respawn_s: Some(15.0),
            reboot_window_s: 20.0,
            enemy_damage: 1.0,
            enemy_count: 1.0,
            fail_to_checkpoint: true,
            bonus_crates: 0,
        })
    }

    /// How many of a spawn come for `players` at `d`: the count scaled with the squad and the difficulty, at least 1.
    pub fn scaled_count(&self, count: u16, players: usize, d: Difficulty) -> u16 {
        let squad = 1.0 + self.scaling.per_extra_player * (players.max(1) - 1) as f32;
        ((count as f32 * squad * self.difficulty(d).enemy_count).round() as u16).max(1)
    }

    /// The chapter and mission number of `mission` ("1-1"), if a chapter lists it.
    pub fn number_of(&self, mission: &str) -> Option<(u8, u8)> {
        self.chapters.iter().find_map(|c| c.missions.iter().position(|m| m == mission).map(|i| (c.number, i as u8 + 1)))
    }
}

// ---------------------------------------------------------------------------------------------- objectives.ron

/// `objectives.ron`: every objective type's defaults (a mission may override some per objective).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveDefaults {
    pub zone: ZoneRules,
    pub interact: InteractRules,
    pub hold: HoldRules,
    pub carry: CarryRules,
    pub defend: DefendRules,
    pub intel: IntelRules,
    pub watch: WatchRules,
}

/// A zone is a cylinder (or box) from its point's height `below_m` down to `above_m` up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ZoneRules {
    pub below_m: f32,
    pub above_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InteractRules {
    /// F reaches an objective's thing within this of the eye (m) ...
    pub reach_m: f32,
    /// ... and within this angle of the view (degrees).
    pub aim_cone_deg: f32,
    /// A hold with no `hold_s` of its own (s; 0 is a press).
    pub hold_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HoldRules {
    /// One frame takes the meter from 0 to full in this long (s; a HOLD that drives a mover follows the mover).
    pub full_s: f32,
    /// Speed-ups for 1, 2, 3 and 4 frames in the zone.
    pub rate_by_players: [f32; 4],
    /// The meter falls this long after the zone empties, this much of the full meter a second.
    pub decay_delay_s: f32,
    pub decay_per_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CarryRules {
    /// The carrier moves at this share of its speed ...
    pub move_mult: f32,
    /// ... with or without its jetpack, and with its sidearm only (both hands on the item).
    pub jetpack: bool,
    pub sidearm_only: bool,
    /// A dropped item goes back to where it was taken from after this long (s).
    pub reset_s: f32,
    /// F takes the item within this of the eye (m).
    pub reach_m: f32,
    /// It is delivered when its carrier's feet are within this of the place it goes (m), when that is a point.
    pub deliver_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DefendRules {
    /// The warm-up (s) and the beam window after it (s).
    pub warm_s: f32,
    pub window_s: f32,
    /// The warm-up runs while a squad frame is within this of the station (m), and pauses when none is.
    pub radius_m: f32,
    /// A frame standing within this of the pad's middle when the beam is ready beams up (m).
    pub pad_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IntelRules {
    /// F takes an intel item within this of the eye (m).
    pub reach_m: f32,
}

/// Watching a machine ([`Deed::Watch`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WatchRules {
    /// Its middle is within this of the eye (m) ...
    pub range_m: f32,
    /// ... and within this angle of the view (degrees), with nothing in between.
    pub cone_deg: f32,
}

impl WatchRules {
    /// Whether a frame looking along `dir` from `eye` has `at` in view, walls aside.
    pub fn in_view(&self, eye: Vec3, dir: Vec3, at: Vec3) -> bool {
        let to = at - eye;
        to.length() <= self.range_m && to.angle_between(dir) <= self.cone_deg.to_radians()
    }
}

// ---------------------------------------------------------------------------------------------- radio.ron, intel.ron

/// Who speaks on the radio (CAMPAIGN_LORE_BIBLE.md 9): the glyph and the blip are theirs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Speaker {
    /// The _Small Hours_' ship mind.
    Pell,
    /// The scratchy voice on the colony's maintenance band.
    Spare,
    /// The colony's caretaker.
    Cairn,
}

impl Speaker {
    pub fn name(self) -> &'static str {
        match self {
            Speaker::Pell => "PELL",
            Speaker::Spare => "SPARE",
            Speaker::Cairn => "CAIRN",
        }
    }
}

/// One radio line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadioLine {
    pub speaker: Speaker,
    pub text: String,
    /// Higher plays first; a combat bark (0) never cuts a story line (CAMPAIGN.md 6.7).
    #[serde(default = "story")]
    pub priority: u8,
    /// How long the subtitle stays (s; `None`: from its length).
    #[serde(default)]
    pub hold_s: Option<f32>,
}

fn story() -> u8 {
    2
}

impl RadioLine {
    /// How long its subtitle shows: its own hold, else a reading time from its length.
    pub fn show_s(&self) -> f32 {
        self.hold_s.unwrap_or_else(|| (1.6 + self.text.chars().count() as f32 * 0.055).clamp(2.5, 9.0))
    }
}

/// `radio.ron`: every line by id.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RadioFile {
    pub lines: BTreeMap<String, RadioLine>,
}

/// One intel item: the ship's log entry it fills.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelItem {
    pub title: String,
    pub text: String,
}

/// `intel.ron`: every intel item by id.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct IntelFile {
    pub items: BTreeMap<String, IntelItem>,
}

// ---------------------------------------------------------------------------------------------- missions/<id>.ron

/// A zone: a cylinder of radius `r` round `at`, or a box of half sizes `half` (x, y) round it; from `at`'s height
/// `objectives.ron` `zone.below_m` down to `zone.above_m` up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub at: P3,
    #[serde(default)]
    pub r: f32,
    #[serde(default)]
    pub half: Option<(f32, f32)>,
}

impl Zone {
    /// Whether `feet` (Bevy frame) is inside.
    pub fn contains(&self, rules: &ZoneRules, feet: Vec3) -> bool {
        let c = bevy(self.at);
        let dy = feet.y - c.y;
        if dy < -rules.below_m || dy > rules.above_m {
            return false;
        }
        match self.half {
            // design x is Bevy x, design y is Bevy -z
            Some((hx, hy)) => (feet.x - c.x).abs() <= hx && (feet.z - c.z).abs() <= hy,
            None => (feet.x - c.x).powi(2) + (feet.z - c.z).powi(2) <= self.r * self.r,
        }
    }

    /// Its middle (Bevy frame).
    pub fn centre(&self) -> Vec3 {
        bevy(self.at)
    }

    /// Its radius across (the box's half diagonal).
    pub fn radius(&self) -> f32 {
        self.half.map_or(self.r, |(x, y)| (x * x + y * y).sqrt())
    }
}

/// A mission-only prop (CAMPAIGN.md 7.1), placed like build mode's placements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropKind {
    /// A beam station's pad and its post (the extract).
    BeamPad,
    /// A control console (INTERACT).
    Console,
    /// A steel sheet leaning on a wall, its face full of chalked shifts (quest 3).
    TallyBoard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prop {
    pub id: String,
    pub prop: PropKind,
    pub at: P3,
    /// Design yaw (degrees): the way its front faces.
    #[serde(default)]
    pub yaw: f32,
}

/// A mover the mission plays (CAMPAIGN.md 6.2): its own cycle on or off.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MoverSetup {
    pub cycle: bool,
}

/// Where the squad's pods land: a design rect `(x0, y0, x1, y1)` at height `z`, the way they face.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DropZone {
    pub rect: (f32, f32, f32, f32),
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
}

impl DropZone {
    /// `n` landing points spread over the zone (Bevy frame), `spread_m` apart where it fits: a row along the zone's
    /// longer side, from its middle out.
    pub fn points(&self, n: usize, spread_m: f32) -> Vec<Vec3> {
        let (x0, y0, x1, y1) = self.rect;
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let along_y = (y1 - y0) >= (x1 - x0);
        let len = if along_y { y1 - y0 } else { x1 - x0 };
        let step = spread_m.min(len / n.max(1) as f32);
        (0..n)
            .map(|i| {
                // 0, +1, -1, +2, -2 ... steps from the middle
                let k = (i as f32 / 2.0).ceil() * if i % 2 == 1 { 1.0 } else { -1.0 };
                let off = k * step;
                let (x, y) = if along_y { (cx, cy + off) } else { (cx + off, cy) };
                bevy((x.clamp(x0, x1), y.clamp(y0, y1), self.z))
            })
            .collect()
    }
}

/// When a hold-to-interact stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Interrupt {
    /// Damage to the holder stops it (CAMPAIGN.md 7.7: "damage interrupts").
    #[default]
    Damage,
    /// Only letting go of F or leaving reach.
    Release,
}

/// The kinds of objective of the first slice (CAMPAIGN.md 6.3: REACH, INTERACT, HOLD, CARRY, DEFEND STATION, SURVIVE),
/// and INTEL for the optional pick-ups.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveKind {
    /// Any living squad frame inside the zone (`all`: every living one).
    Reach {
        zone: Zone,
        #[serde(default)]
        all: bool,
    },
    /// F on a prop or place, held for `hold_s` (0: a press; `None`: `objectives.ron`'s).
    Interact {
        target: String,
        #[serde(default)]
        hold_s: Option<f32>,
        #[serde(default)]
        interrupt: Interrupt,
        /// The F prompt ("Hack crane console").
        prompt: String,
    },
    /// Squad frames in the zone and no enemy: the meter fills; contested, it freezes; empty, it falls. With `mover`,
    /// the meter is that mover's run: it runs only while the zone is held and the hold is done when it arrives.
    Hold {
        zone: Zone,
        #[serde(default)]
        full_s: Option<f32>,
        #[serde(default)]
        mover: Option<String>,
    },
    /// Take the item (F) from the place `from` to `to` (a prop or a place): slow, sidearm only, dropped on death.
    Carry { item: String, from: String, to: String },
    /// A beam station warms up while a squad frame is near, then a beam window: every frame on the pad beams up.
    DefendStation {
        station: String,
        #[serde(default)]
        warm_s: Option<f32>,
        #[serde(default)]
        window_s: Option<f32>,
    },
    /// The waves come; done when they are all spawned and down, or after `seconds` if given.
    Survive {
        waves: Vec<String>,
        #[serde(default)]
        seconds: Option<f32>,
    },
    /// Find the mission's intel items (optional objectives: CAMPAIGN.md 4.2).
    Intel { ids: Vec<String> },
    /// Any living squad frame does this once (the tutorial quests).
    Do(Deed),
}

/// Something a frame does, that a tutorial waits for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Jump,
    Sprint,
    Slide,
    Jet,
    /// Open the mission's loot box with this id (once is enough, also before the objective shows).
    Search(String),
    /// Hold a gun with a round in it (it counts for as long as it is so).
    Arm,
    Reload,
    MagCheck,
    /// Look at a machine that has not noticed anyone (`objectives.ron` `watch`).
    Watch,
    /// Have the shield tank full: a vial pours it up, and a tank nobody hit counts as it is.
    FillShield,
    /// Have the key item with this id in the link pocket, which a death does not take.
    Pocket(String),
}

/// A set of deeds a frame does in one tick (every [`Deed`] but SEARCH and POCKET), a bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Deeds(pub u16);

impl Deeds {
    pub const JUMP: Deeds = Deeds(1);
    pub const SPRINT: Deeds = Deeds(1 << 1);
    pub const SLIDE: Deeds = Deeds(1 << 2);
    pub const JET: Deeds = Deeds(1 << 3);
    pub const ARM: Deeds = Deeds(1 << 4);
    pub const RELOAD: Deeds = Deeds(1 << 5);
    pub const MAG_CHECK: Deeds = Deeds(1 << 6);
    pub const WATCH: Deeds = Deeds(1 << 7);
    pub const FILL_SHIELD: Deeds = Deeds(1 << 8);

    pub fn set(&mut self, d: Deeds, on: bool) {
        if on {
            self.0 |= d.0;
        }
    }

    /// Whether `d` is among them (never for a SEARCH or a POCKET: [`super::run::MissionInputs`] tells those).
    pub fn has(self, d: &Deed) -> bool {
        let bit = match d {
            Deed::Jump => Self::JUMP,
            Deed::Sprint => Self::SPRINT,
            Deed::Slide => Self::SLIDE,
            Deed::Jet => Self::JET,
            Deed::Arm => Self::ARM,
            Deed::Reload => Self::RELOAD,
            Deed::MagCheck => Self::MAG_CHECK,
            Deed::Watch => Self::WATCH,
            Deed::FillShield => Self::FILL_SHIELD,
            Deed::Search(_) | Deed::Pocket(_) => return false,
        };
        self.0 & bit.0 != 0
    }
}

impl ObjectiveKind {
    pub fn name(&self) -> &'static str {
        match self {
            ObjectiveKind::Reach { .. } => "REACH",
            ObjectiveKind::Interact { .. } => "INTERACT",
            ObjectiveKind::Hold { .. } => "HOLD",
            ObjectiveKind::Carry { .. } => "CARRY",
            ObjectiveKind::DefendStation { .. } => "DEFEND STATION",
            ObjectiveKind::Survive { .. } => "SURVIVE",
            ObjectiveKind::Intel { .. } => "INTEL",
            ObjectiveKind::Do(_) => "DO",
        }
    }
}

/// One objective of a stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub id: String,
    /// The tracker's line ("HACK THE CRANE CONSOLE").
    pub label: String,
    pub kind: ObjectiveKind,
    /// Optional: grey in the tracker, never fails the mission, pays a crate.
    #[serde(default)]
    pub optional: bool,
    /// Objectives (of this stage) that must be done before this one activates.
    #[serde(default)]
    pub needs: Vec<String>,
    /// The world marker's short label (`None`: the tracker's line).
    #[serde(default)]
    pub marker: Option<String>,
    /// How to do it, under the crosshair until it is done (a tutorial). `{Jump}` and the like (a keybind's name in the
    /// settings) become the player's own key.
    #[serde(default)]
    pub hint: Option<String>,
}

/// What an objective did (a trigger's condition).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ObjEvent {
    Active,
    Done,
    Failed,
    /// Its meter reached this share (0 to 1).
    Progress(f32),
}

/// What a mover did.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MoverEvent {
    Started,
    Arrived,
    /// Its script reached this share (0 to 1).
    Progress(f32),
}

/// When a stage's actions run (CAMPAIGN.md 6.4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    OnStageStart,
    OnStageDone,
    OnObjective(String, ObjEvent),
    OnMover(String, MoverEvent),
    /// Seconds since the stage started.
    OnTimer(f32),
    /// `count` enemies with this tag (their wave's id, or the spawn's own tag) are down.
    OnKilled(String, u16),
    /// An enemy with this tag still stands, with at most this share of its health left (0 to 1).
    OnWorn(String, f32),
    /// Every squad frame is down at once.
    OnSquadDown,
    /// A flag was set.
    OnFlag(String),
}

/// What an objective action does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjAction {
    Activate,
    Complete,
    Fail,
}

/// How a mission ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ending {
    Won,
    Failed,
}

/// What a trigger does (CAMPAIGN.md 6.4; the slice's part of the vocabulary).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    /// A `radio.ron` line.
    Radio(String),
    /// A banner across the screen.
    Banner(String),
    /// A wave from the mission's `waves`.
    Spawn(String),
    /// Enemies with this tag go (out of sight: they are simply removed).
    Despawn(String),
    StartMover(String, String),
    PauseMover(String),
    ResumeMover(String),
    Objective(String, ObjAction),
    /// The mission goes back to here if the squad wipes (CAMPAIGN.md 4.3).
    Checkpoint,
    /// An `intel.ron` item found by the whole squad.
    Intel(String),
    SetFlag(String),
    EndMission(Ending),
    /// The boss with this tag ends it: his next hook takes a squad frame, whatever its health (`boss::host`).
    Finish(String),
}

/// One stage: objectives, and when-then pairs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    pub id: String,
    pub objectives: Vec<Objective>,
    #[serde(default)]
    pub on: Vec<(Trigger, Vec<Action>)>,
    /// The stage is done when any one required objective is (`false`: all of them).
    #[serde(default)]
    pub any: bool,
    /// A fall here is part of the story: nobody drops again and the squad down is no wipe (`OnSquadDown` goes on).
    #[serde(default)]
    pub last_stand: bool,
}

/// How a wave enemy behaves (CAMPAIGN.md 7.3): it guards where it spawned, guards a tagged enemy (a lead's guards
/// follow it), or goes for an objective and fights there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Behaviour {
    Guard,
    GuardTag(String),
    Attack(String),
}

/// One spawn of a wave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spawn {
    /// A `campaign.ron` role.
    pub role: String,
    pub count: u16,
    /// Spawn point lists (the mission's `spawn_points`), used in turn.
    pub at: Vec<String>,
    pub behaviour: Behaviour,
    /// Its own tag beside the wave's id (a lead: `"lead"`).
    #[serde(default)]
    pub tag: Option<String>,
    /// Seconds after the wave starts.
    #[serde(default)]
    pub delay_s: f32,
    /// The count does not scale with the squad or the difficulty (a boss, a lead).
    #[serde(default)]
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wave {
    pub spawns: Vec<Spawn>,
}

/// An intel pick-up in the world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelSpot {
    pub id: String,
    pub at: P3,
}

/// Looting in a mission: the map's own loot spots and these boxes.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MissionLoot {
    /// The squad drops with nothing but the frame, and finds its gear (else: with the LOANER kit).
    #[serde(default)]
    pub empty_start: bool,
    #[serde(default)]
    pub boxes: Vec<LootBox>,
}

/// A container the mission lays, with the same things in it every time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootBox {
    pub id: String,
    pub at: P3,
    /// Design yaw (degrees): the way its front faces.
    #[serde(default)]
    pub yaw: f32,
    /// Its look (a container prop such as `duffel_bag`); its size comes from the `inventory.ron` `containers` kind in
    /// that name.
    pub kind: String,
    pub items: Vec<Grant>,
}

/// The debrief's rewards (paid once the stash exists: CAMPAIGN.md 7.5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rewards {
    pub crates_per_objective: u8,
    #[serde(default)]
    pub first_clear: Vec<(String, u16)>,
}

/// `missions/<id>.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionFile {
    pub id: String,
    pub map: String,
    pub title: String,
    /// The briefing card's text (PELL over the map card, CAMPAIGN.md 2.2).
    pub brief: String,
    /// The enemies the briefing names.
    #[serde(default)]
    pub enemies: Vec<String>,
    /// `lighting.ron`'s entry for its time of day.
    #[serde(default)]
    pub lighting: Option<String>,
    pub players: Players,
    /// The LOANER kit (`campaign.ron` `loaner_kits`).
    pub kit: String,
    pub drop: DropZone,
    #[serde(default)]
    pub props: Vec<Prop>,
    /// Named points: carry spawns, marker spots, respawn points.
    #[serde(default)]
    pub places: BTreeMap<String, P3>,
    /// Named lists of enemy spawn points.
    #[serde(default)]
    pub spawn_points: BTreeMap<String, Vec<P3>>,
    /// Spawn point lists the landing may see: whoever uses them comes long after it (a boss off his crane).
    #[serde(default)]
    pub in_plain_sight: Vec<String>,
    #[serde(default)]
    pub movers: BTreeMap<String, MoverSetup>,
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub waves: BTreeMap<String, Wave>,
    #[serde(default)]
    pub intel: Vec<IntelSpot>,
    /// The mission loots (`None`: no looting, the squad fights with its LOANER kit).
    #[serde(default)]
    pub loot: Option<MissionLoot>,
    pub rewards: Rewards,
}

impl MissionFile {
    /// Every objective in mission order (stage by stage), with its stage's index.
    pub fn objectives(&self) -> impl Iterator<Item = (usize, &Objective)> {
        self.stages.iter().enumerate().flat_map(|(s, st)| st.objectives.iter().map(move |o| (s, o)))
    }

    /// The index (mission order) of objective `id` and its stage.
    pub fn objective_index(&self, id: &str) -> Option<(usize, usize)> {
        self.objectives().enumerate().find(|(_, (_, o))| o.id == id).map(|(i, (s, _))| (i, s))
    }

    pub fn prop(&self, id: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.id == id)
    }

    /// Where a frame uses a prop or place (the level's frame): a prop's [`super::props::use_point`], a place's point a
    /// metre up.
    pub fn use_point(&self, id: &str) -> Option<Vec3> {
        match self.prop(id) {
            Some(p) => Some(super::props::use_point(p)),
            None => self.places.get(id).map(|p| bevy(*p) + Vec3::Y),
        }
    }

    pub fn loot_box(&self, id: &str) -> Option<&LootBox> {
        self.loot.as_ref()?.boxes.iter().find(|b| b.id == id)
    }

    /// Where a prop or place is (design frame).
    pub fn point(&self, id: &str) -> Option<P3> {
        self.prop(id).map(|p| p.at).or_else(|| self.places.get(id).copied())
    }
}
