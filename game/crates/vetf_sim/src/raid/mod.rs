//! Extraction raids on the code-built maps: the shared plumbing every map's raid stands on (DIRECTION_LOG 58-60; the
//! maps' BUILD_NOTES "requests for the coordinator").
//!
//! A raid is a match on a map with a [`RaidPlan`]: players drop in at its spawns, loot, and leave through an open
//! extract; leaving ends that player's raid. Everything here is engine-free and deterministic, so the host runs it and
//! the tests check it; the game (`val_etf::raid`) wires it to the match.
//!
//! - **The plan** ([`plan_for`]): a map's raid spawns ([`RaidSpawn`]: drop pods or insertion points, by side), its
//!   extracts ([`ExtractDef`]: where, how big, how long to stand, how many at once, how many uses, which side, and its
//!   [`ExtractKind`]), its switches ([`switches::SwitchDef`]) and its two hooks: [`RaidPlan::gate`] answers the kinds
//!   that only the map knows (power, a ride, a timetable, the water, a state like the Bow's settles) and
//!   [`RaidPlan::accepts`] adds a map's own rule to a switch press. Each map's adapter is in [`maps`]; what its data
//!   leaves out is in `game/assets/data/raid.ron` ([`data::RaidData`]).
//! - **The raid's state** ([`RaidRun`]): who stands in which extract and for how long, the uses spent, the key items
//!   fed, who is out. [`RaidRun::step`] advances it a tick from the players ([`RaidPlayer`]) and returns what happened
//!   ([`RaidEvent`]: a countdown started or broke off, an item was fed, a player extracted).
//! - **When each extract is open** ([`RaidPlan::status`]): the generic kinds here, the map's through its gate, at a
//!   raid time `t` (seconds since the raid started: `crate::raid_clock`) with the switch log and the raid's seed.
//! - **Switches** ([`switches`]): the log the host keeps and replicates, and the holds that make presses.
//! - **Containers on movers** ([`riders`]): a loot spot carried by a mover (SKYFOOT's climber pods, HULLFALL's Bow).
//!
//! Positions are in the design frame (x east, y north, z up; [`to_design`] / [`crate::maps::design`] convert).

pub mod data;
pub mod maps;
pub mod riders;
pub mod switches;

#[cfg(test)]
mod tests;

use crate::level::Team;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use switches::{SwitchDef, SwitchLog};

/// A Bevy-frame point in the design frame (the inverse of [`crate::maps::design`]).
pub fn to_design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

/// A design-frame point in the Bevy frame.
pub fn to_bevy(p: Vec3) -> Vec3 {
    crate::maps::design(p.x, p.y, p.z)
}

/// Where a player can drop in: a pod or insertion point (Bevy frame, feet), facing `yaw` (the sim's radians), the side
/// it belongs to (`None`: anyone's) and its drop zone (spawns of a squad share one).
#[derive(Debug, Clone, PartialEq)]
pub struct RaidSpawn {
    pub pos: Vec3,
    pub yaw: f32,
    pub side: Option<Team>,
    pub zone: String,
}

/// What opens an extract. The first group is the extract's own rule; the second asks the map ([`RaidPlan::gate`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExtractKind {
    /// Open the whole raid.
    Always,
    /// Open until its `uses` are spent (at least one): HULLFALL's Listener counts as one extract.
    OncePerRaid,
    /// Only a player without a backpack; open until its `uses` are spent (LANTERN REEF's capsules).
    NoBackpack,
    /// Opened by a switch: `delay_s` after a press (a button) or after it was turned on (a toggle), for `open_s`
    /// (`None`: for as long as the toggle stays on; a button's then never shuts).
    Switch { switch: String, delay_s: f32, open_s: Option<f32> },
    /// Opened by a key item brought into it (used up): `warm_up_s` later it opens for anyone for `open_s`. `each`: every
    /// player brings their own (used up as they leave), and it is open only for one who carries it.
    Item { item: String, warm_up_s: f32, open_s: f32, each: bool },
    /// Open in a share of raids (from the raid's seed and its id).
    Seeded { chance: f32 },
    /// Open in windows of the raid clock `[(from_s, to_s)]`; with none, the map's timetable (a tram's calls, the
    /// Mule's dockings) through its gate, which also says when it leaves.
    Timed { windows: Vec<(f32, f32)> },
    /// Open while the map's power is on (HOLLOW SUN's BLACK START, RIMEWELL's FULL grid): the map's gate.
    PowerGated,
    /// The volume rides a mover; a player inside it while it carries leaves when the ride arrives (the map's gate gives
    /// where the volume is and when it arrives).
    Ride,
    /// Shut while the map's water is high (the map's gate).
    WaterGated,
    /// Open until the map reaches a state (HULLFALL's crew pad after the Bow's third settle): the map's gate.
    DeadAfter,
    /// A condition only the map knows (a builder marker's "conditional" extract): the map's gate, shut until a map
    /// answers it.
    Condition,
}

impl ExtractKind {
    /// Whether the map answers it ([`RaidPlan::gate`]).
    pub fn asks_map(&self) -> bool {
        match self {
            ExtractKind::Timed { windows } => windows.is_empty(),
            k => matches!(
                k,
                ExtractKind::PowerGated
                    | ExtractKind::Ride
                    | ExtractKind::WaterGated
                    | ExtractKind::DeadAfter
                    | ExtractKind::Condition
            ),
        }
    }

    /// How the full map's side panel names it.
    pub fn label(&self) -> &'static str {
        match self {
            ExtractKind::Always => "ALWAYS OPEN",
            ExtractKind::OncePerRaid => "ONCE A RAID",
            ExtractKind::NoBackpack => "NO BACKPACK",
            ExtractKind::Switch { .. } => "SWITCH",
            ExtractKind::Item { .. } => "KEY ITEM",
            ExtractKind::Seeded { .. } => "SOME RAIDS",
            ExtractKind::Timed { .. } => "TIMED",
            ExtractKind::PowerGated => "NEEDS POWER",
            ExtractKind::Ride => "RIDE",
            ExtractKind::WaterGated => "LOW WATER",
            ExtractKind::DeadAfter => "UNTIL IT FAILS",
            ExtractKind::Condition => "CONDITIONAL",
        }
    }
}

/// An extract.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractDef {
    pub id: String,
    pub name: String,
    /// Design frame: its point (the floor where a player stands in it). A ride's gate moves it.
    pub at: Vec3,
    /// Its volume: a cylinder of `radius_m` round `at`, or a box of `half_xy` (half sizes along x and y) if given; from
    /// `below_m` under `at` to `above_m` over it.
    pub radius_m: f32,
    pub half_xy: Option<(f32, f32)>,
    pub below_m: f32,
    pub above_m: f32,
    /// How long a player stands in it while it is open (s). A gate that says when it leaves (a ride) overrides it.
    pub stand_s: f32,
    /// How many count down at once (0: any).
    pub capacity: u32,
    /// How many players can leave through it a raid (0: any).
    pub uses: u32,
    /// Shut this long after each use (s).
    pub recharge_s: f32,
    /// Only for a player without a backpack.
    pub no_backpack: bool,
    /// Only for a player whose frame has this upgrade (DIRECTION_LOG 61; design/systems/FRAME_UPGRADES.md): others
    /// can stand in the zone but cannot leave through it. A map keeps ordinary extracts for everyone.
    pub requires_upgrade: Option<String>,
    /// The side it serves (`None`: everyone).
    pub for_side: Option<Team>,
    pub kind: ExtractKind,
}

impl ExtractDef {
    /// An always-open cylinder extract with the raid.ron volume and stand time.
    pub fn new(id: &str, name: &str, at: Vec3, radius_m: f32) -> Self {
        let d = data::RaidData::get();
        ExtractDef {
            id: id.into(),
            name: name.into(),
            at,
            radius_m,
            half_xy: None,
            below_m: d.below_m,
            above_m: d.above_m,
            stand_s: d.stand_s,
            capacity: 0,
            uses: 0,
            recharge_s: 0.0,
            no_backpack: false,
            requires_upgrade: None,
            for_side: None,
            kind: ExtractKind::Always,
        }
    }

    /// Whether design point `p` (a player's feet) is inside the volume when its point is `at`.
    pub fn contains_at(&self, at: Vec3, p: Vec3) -> bool {
        let dz = p.z - at.z;
        if dz < -self.below_m || dz > self.above_m {
            return false;
        }
        match self.half_xy {
            Some((hx, hy)) => (p.x - at.x).abs() <= hx && (p.y - at.y).abs() <= hy,
            None => (p.truncate() - at.truncate()).length() <= self.radius_m,
        }
    }

    /// Applies a raid.ron override.
    pub fn apply(&mut self, o: &data::ExtractOverride) {
        if let Some(k) = &o.kind {
            self.kind = k.clone();
        }
        if let Some(v) = o.uses {
            self.uses = v;
        }
        if let Some(v) = o.capacity {
            self.capacity = v;
        }
        if let Some(v) = o.stand_s {
            self.stand_s = v;
        }
        if let Some(v) = o.no_backpack {
            self.no_backpack = v;
        }
        if let Some(v) = o.recharge_s {
            self.recharge_s = v;
        }
        if let Some(v) = &o.requires_upgrade {
            self.requires_upgrade = Some(v.clone()).filter(|u| !u.is_empty());
        }
    }

    /// The uses it has a raid, the kind's minimum counted (a once-a-raid extract has one).
    pub fn uses_limit(&self) -> u32 {
        match self.kind {
            ExtractKind::OncePerRaid | ExtractKind::NoBackpack => self.uses.max(1),
            _ => self.uses,
        }
    }

    /// Whether a player of `side` with or without a backpack may use it.
    /// Whether a player whose frame has `upgrades` may leave through it (its `requires_upgrade`).
    pub fn allows(&self, upgrades: &[String]) -> bool {
        self.requires_upgrade.as_ref().is_none_or(|u| upgrades.iter().any(|h| h == u))
    }

    pub fn serves(&self, side: Option<Team>, backpack: bool) -> bool {
        let pack_ok = !(self.no_backpack || self.kind == ExtractKind::NoBackpack) || !backpack;
        pack_ok && (self.for_side.is_none() || self.for_side == side)
    }
}

/// What the map's gate says about one of its extracts at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gate {
    pub open: bool,
    /// Where the volume's point is now (a ride's car), if it moved.
    pub at: Option<Vec3>,
    /// Seconds until it leaves with whoever is inside (a ride arriving, the Mule diving), if it does.
    pub fires_in: Option<f32>,
}

impl Gate {
    pub const SHUT: Gate = Gate { open: false, at: None, fires_in: None };
    pub const OPEN: Gate = Gate { open: true, at: None, fires_in: None };

    pub fn open(open: bool) -> Gate {
        Gate { open, ..Gate::SHUT }
    }
}

/// What a gate and a switch rule can read: the switch log and the raid's seed.
#[derive(Debug, Clone, Copy)]
pub struct World<'a> {
    pub switches: &'a SwitchLog,
    pub seed: u64,
}

/// A map's answer for an extract whose kind asks it, at raid time `t`.
pub type GateFn = fn(&ExtractDef, f32, &World) -> Gate;
/// A map's own rule for a switch press at raid time `t` (true: the generic rules decide).
pub type AcceptFn = fn(&SwitchDef, f32, &World) -> bool;

fn shut_gate(_: &ExtractDef, _: f32, _: &World) -> Gate {
    Gate::SHUT
}

fn any_press(_: &SwitchDef, _: f32, _: &World) -> bool {
    true
}

/// A map's raid: where players drop in, its extracts, its switches and its hooks.
#[derive(Debug, Clone)]
pub struct RaidPlan {
    pub map: String,
    pub spawns: Vec<RaidSpawn>,
    pub extracts: Vec<ExtractDef>,
    pub switches: Vec<SwitchDef>,
    /// Key items laid each raid (raid.ron).
    pub keys: Vec<data::KeyDrop>,
    pub gate: GateFn,
    pub accepts: AcceptFn,
}

/// An extract's state at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtractStatus {
    pub open: bool,
    /// Its point now (design frame).
    pub at: Vec3,
    /// Seconds until it leaves with whoever is inside, if it does.
    pub fires_in: Option<f32>,
    /// Uses left (`None`: any).
    pub uses_left: Option<u32>,
}

impl RaidPlan {
    /// A plan with no hooks (every map-gated extract shut, every press taken by the generic rules).
    pub fn new(map: &str) -> Self {
        RaidPlan {
            map: map.into(),
            spawns: vec![],
            extracts: vec![],
            switches: vec![],
            keys: vec![],
            gate: shut_gate,
            accepts: any_press,
        }
    }

    /// Applies raid.ron's entry for the map: extract overrides, extra switches, prompts and holds, keys.
    pub fn with_data(mut self, d: &data::RaidData) -> Self {
        let m = d.map(&self.map);
        for x in &mut self.extracts {
            if let Some(o) = m.extracts.get(&x.id) {
                x.apply(o);
            }
        }
        for s in &mut self.switches {
            if let Some(p) = m.prompts.get(&s.id) {
                s.prompt = p.clone();
            }
            if let Some(h) = m.holds.get(&s.id) {
                s.hold_s = *h;
            }
        }
        for s in &m.switches {
            match self.switches.iter_mut().find(|o| o.id == s.id) {
                Some(o) => *o = s.clone(),
                None => self.switches.push(s.clone()),
            }
        }
        self.keys = m.keys.clone();
        self
    }

    pub fn extract(&self, id: &str) -> Option<(usize, &ExtractDef)> {
        self.extracts.iter().enumerate().find(|(_, x)| x.id == id)
    }

    pub fn switch(&self, id: &str) -> Option<&SwitchDef> {
        self.switches.iter().find(|s| s.id == id)
    }

    /// Whether the map takes a press of `def` at `t` (its own rule only).
    pub fn accepts(&self, def: &SwitchDef, t: f32, w: &World) -> bool {
        (self.accepts)(def, t, w)
    }

    /// Extract `i`'s state at raid time `t` in `run` (its uses, its fed item, its recharge), with the log and seed, for a
    /// player who carries `carries` (an `each` item extract is open only for one who carries its item).
    pub fn status(&self, i: usize, run: &RaidRun, t: f32, w: &World, carries: &dyn Fn(&str) -> bool) -> ExtractStatus {
        let x = &self.extracts[i];
        let used = run.used.get(i).copied().unwrap_or(0);
        let limit = x.uses_limit();
        let uses_left = (limit > 0).then(|| limit.saturating_sub(used));
        let mut s = ExtractStatus { open: false, at: x.at, fires_in: None, uses_left };
        let gate = match &x.kind {
            ExtractKind::Always | ExtractKind::OncePerRaid | ExtractKind::NoBackpack => Gate::OPEN,
            ExtractKind::Switch { switch, delay_s, open_s } => {
                let start_on = self.switch(switch).is_some_and(|d| d.start_on);
                let toggle = self.switch(switch).is_none_or(|d| d.kind == switches::SwitchKind::Toggle);
                let since = if toggle {
                    w.switches.on_since(switch, start_on, t)
                } else {
                    w.switches.last(switch, t).map(|e| e.at_s)
                };
                Gate::open(since.is_some_and(|s| {
                    let from = s + delay_s;
                    t >= from && open_s.is_none_or(|o| t < from + o)
                }))
            }
            ExtractKind::Item { item, warm_up_s, open_s, each } => {
                if *each {
                    Gate::open(carries(item))
                } else {
                    let fed = run.fed.get(i).copied().flatten();
                    Gate::open(fed.is_some_and(|f| t >= f + warm_up_s && t < f + warm_up_s + open_s))
                }
            }
            ExtractKind::Seeded { chance } => Gate::open(seeded(w.seed, &x.id) < *chance),
            ExtractKind::Timed { windows } if !windows.is_empty() => {
                let w = windows.iter().find(|(a, b)| t >= *a && t < *b);
                Gate { open: w.is_some(), at: None, fires_in: None }
            }
            _ => (self.gate)(x, t, w),
        };
        s.at = gate.at.unwrap_or(x.at);
        s.fires_in = gate.fires_in;
        let recharging =
            x.recharge_s > 0.0 && run.last_use.get(i).copied().flatten().is_some_and(|u| t < u + x.recharge_s);
        s.open = gate.open && uses_left != Some(0) && !recharging;
        s
    }

    /// The spawn for a player of `side` (`None`: any side's) dropping in now: of that side's spawns (all of them if it
    /// has none), the one farthest from every point in `taken` (players already down, Bevy frame); `roll` in [0, 1)
    /// picks among those within `slack_m` of the farthest.
    pub fn pick_spawn(&self, side: Option<Team>, taken: &[Vec3], roll: f32, slack_m: f32) -> Option<&RaidSpawn> {
        let mine: Vec<&RaidSpawn> = self.spawns.iter().filter(|s| side.is_none() || s.side == side).collect();
        let pool = if mine.is_empty() { self.spawns.iter().collect() } else { mine };
        let room = |s: &RaidSpawn| taken.iter().map(|p| p.distance(s.pos)).fold(f32::INFINITY, f32::min);
        let best = pool.iter().map(|s| room(s)).fold(f32::NEG_INFINITY, f32::max);
        let near_best: Vec<&RaidSpawn> =
            pool.into_iter().filter(|s| taken.is_empty() || room(s) >= best - slack_m.max(0.0)).collect();
        if near_best.is_empty() {
            return None;
        }
        let i = ((roll.clamp(0.0, 0.999_999) * near_best.len() as f32) as usize).min(near_best.len() - 1);
        Some(near_best[i])
    }
}

/// A raid's seeded number in [0, 1) for a key (an extract's id, a key's drop).
pub fn seeded(seed: u64, key: &str) -> f32 {
    let h = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    crate::rng::SplitMix::from_parts(&[seed, h, 0x4558_5452_4143_54]).next_f32()
}

/// A player in a raid as [`RaidRun::step`] sees them.
#[derive(Debug, Clone, PartialEq)]
pub struct RaidPlayer {
    pub id: u64,
    /// Feet, design frame.
    pub feet: Vec3,
    pub side: Option<Team>,
    pub alive: bool,
    pub backpack: bool,
    /// The key items they carry (loot.ron `keys` ids).
    pub items: Vec<String>,
    /// Their frame's upgrades (ids; an extract's `requires_upgrade`).
    pub upgrades: Vec<String>,
}

/// A player counting down in an extract.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub extract: usize,
    /// Seconds stood there.
    pub stood_s: f32,
}

/// What happened in a tick.
#[derive(Debug, Clone, PartialEq)]
pub enum RaidEvent {
    /// A countdown began.
    Started { player: u64, extract: usize },
    /// A countdown broke off (they stepped out, it shut, they died).
    Cancelled { player: u64, extract: usize },
    /// A capacity-full extract kept them waiting (once, as they came in).
    Full { player: u64, extract: usize },
    /// They stand in an extract their frame lacks the upgrade for (once, as they came in): the prompt says what.
    NeedsUpgrade { player: u64, extract: usize, upgrade: String },
    /// They brought a key item to it (used up).
    Fed { player: u64, extract: usize, item: String },
    /// They left: their raid is over.
    Extracted { player: u64, extract: usize, item: Option<String> },
}

/// A raid's state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RaidRun {
    /// Per extract: players out through it.
    pub used: Vec<u32>,
    /// Per extract: when its key item was brought (an `Item` extract that is not `each`).
    pub fed: Vec<Option<f32>>,
    /// Per extract: its last use (for its recharge).
    pub last_use: Vec<Option<f32>>,
    /// Players counting down, by id.
    pub standing: BTreeMap<u64, Standing>,
    /// Players kept waiting at a full extract, by id (so it is said once).
    pub waiting: BTreeMap<u64, usize>,
    /// Players out of the raid, with the extract they left through.
    pub out: BTreeMap<u64, usize>,
    /// Players standing in an extract their frame lacks the upgrade for, by id (so it is said once).
    #[serde(default)]
    pub refused: BTreeMap<u64, usize>,
}

impl RaidRun {
    /// A fresh raid for `plan`.
    pub fn new(plan: &RaidPlan) -> Self {
        let n = plan.extracts.len();
        RaidRun { used: vec![0; n], fed: vec![None; n], last_use: vec![None; n], ..Default::default() }
    }

    /// Whether a player has left.
    pub fn is_out(&self, player: u64) -> bool {
        self.out.contains_key(&player)
    }

    /// A player's countdown: the extract, seconds left and the whole (a ride's: until it arrives).
    pub fn countdown(&self, plan: &RaidPlan, player: u64, status: &[ExtractStatus]) -> Option<(usize, f32, f32)> {
        let s = self.standing.get(&player)?;
        let x = plan.extracts.get(s.extract)?;
        let st = status.get(s.extract)?;
        Some(match st.fires_in {
            Some(f) => (s.extract, f.max(0.0), (f + s.stood_s).max(1e-3)),
            None => (s.extract, (x.stand_s - s.stood_s).max(0.0), x.stand_s),
        })
    }

    /// Every extract's state at `t` for a player carrying nothing (what the map and the HUD show).
    pub fn statuses(&self, plan: &RaidPlan, t: f32, w: &World) -> Vec<ExtractStatus> {
        (0..plan.extracts.len()).map(|i| plan.status(i, self, t, w, &|_| false)).collect()
    }

    /// One tick of `dt` at raid time `t` (the tick's end). Players are taken in id order, so the host's result does
    /// not hang on the order it lists them in. Returns what happened; an `Extracted` player is out (the caller ends
    /// their raid and takes the item an `each` extract used up).
    pub fn step(&mut self, plan: &RaidPlan, t: f32, dt: f32, players: &[RaidPlayer], w: &World) -> Vec<RaidEvent> {
        let n = plan.extracts.len();
        self.used.resize(n, 0);
        self.fed.resize(n, None);
        self.last_use.resize(n, None);
        let mut events = Vec::new();
        let mut order: Vec<&RaidPlayer> = players.iter().collect();
        order.sort_by_key(|p| p.id);
        // the dead and the gone stop counting down
        let present: Vec<u64> = order.iter().filter(|p| p.alive && !self.is_out(p.id)).map(|p| p.id).collect();
        for (id, s) in std::mem::take(&mut self.standing) {
            if present.contains(&id) {
                self.standing.insert(id, s);
            } else {
                events.push(RaidEvent::Cancelled { player: id, extract: s.extract });
            }
        }
        self.waiting.retain(|id, _| present.contains(id));
        self.refused.retain(|id, _| present.contains(id));
        let todo: Vec<&RaidPlayer> = order.into_iter().filter(|p| present.contains(&p.id)).collect();
        for p in todo {
            let carries = |item: &str| p.items.iter().any(|i| i == item);
            // the extract they are in: one that serves them, whose volume holds them (the nearest if several)
            let mut inside: Option<(usize, ExtractStatus)> = None;
            let mut lacking: Option<usize> = None;
            for (i, x) in plan.extracts.iter().enumerate() {
                if !x.serves(p.side, p.backpack) {
                    continue;
                }
                let st = plan.status(i, self, t, w, &carries);
                if !x.contains_at(st.at, p.feet) {
                    continue;
                }
                if !x.allows(&p.upgrades) {
                    lacking = lacking.or(Some(i));
                    continue;
                }
                let nearer = inside.is_none_or(|(_, o)| st.at.distance(p.feet) < o.at.distance(p.feet));
                if nearer {
                    inside = Some((i, st));
                }
            }
            // a key item brought to an extract that waits for it
            if let Some((i, _)) = inside
                && let ExtractKind::Item { item, each: false, .. } = &plan.extracts[i].kind
                && self.fed[i].is_none()
                && carries(item)
            {
                self.fed[i] = Some(t);
                events.push(RaidEvent::Fed { player: p.id, extract: i, item: item.clone() });
            }
            // an upgrade-only extract they cannot use (and no other they can): said once
            match lacking.filter(|_| inside.is_none()) {
                Some(i) => {
                    if self.refused.insert(p.id, i) != Some(i) {
                        let upgrade = plan.extracts[i].requires_upgrade.clone().unwrap_or_default();
                        events.push(RaidEvent::NeedsUpgrade { player: p.id, extract: i, upgrade });
                    }
                }
                None => {
                    self.refused.remove(&p.id);
                }
            }
            let was = self.standing.get(&p.id).copied();
            let Some((i, st)) = inside.filter(|(_, st)| st.open) else {
                if let Some(s) = self.standing.remove(&p.id) {
                    events.push(RaidEvent::Cancelled { player: p.id, extract: s.extract });
                }
                self.waiting.remove(&p.id);
                continue;
            };
            let mut stood = match was {
                Some(s) if s.extract == i => s.stood_s,
                Some(s) => {
                    events.push(RaidEvent::Cancelled { player: p.id, extract: s.extract });
                    self.standing.remove(&p.id);
                    0.0
                }
                None => 0.0,
            };
            if !self.standing.contains_key(&p.id) {
                let x = &plan.extracts[i];
                let busy = self.standing.values().filter(|s| s.extract == i).count() as u32;
                if x.capacity > 0 && busy >= x.capacity {
                    if self.waiting.insert(p.id, i) != Some(i) {
                        events.push(RaidEvent::Full { player: p.id, extract: i });
                    }
                    continue;
                }
                self.waiting.remove(&p.id);
                events.push(RaidEvent::Started { player: p.id, extract: i });
                stood = 0.0;
            } else {
                stood += dt;
            }
            self.standing.insert(p.id, Standing { extract: i, stood_s: stood });
            let x = &plan.extracts[i];
            let done = match st.fires_in {
                // a ride leaves before the next tick: take whoever is aboard now (its gate may shut on that tick)
                Some(f) => f <= dt + 1e-4,
                None => stood + 1e-4 >= x.stand_s,
            };
            if done {
                self.standing.remove(&p.id);
                self.out.insert(p.id, i);
                self.used[i] += 1;
                self.last_use[i] = Some(t);
                let item = match &x.kind {
                    ExtractKind::Item { item, each: true, .. } => Some(item.clone()),
                    _ => None,
                };
                events.push(RaidEvent::Extracted { player: p.id, extract: i, item });
            }
        }
        events
    }
}

/// The raid plan of map `map` built on `level`, if the map has one (the five extraction maps and Landfall Valley).
pub fn plan_for(map: &str, level: &crate::level::Level) -> Option<RaidPlan> {
    maps::plan(map, level).map(|p| p.with_data(data::RaidData::get()))
}
