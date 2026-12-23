//! The mission machine (`design/systems/CAMPAIGN.md` 6.1-6.4, 7.3): stages of objectives with triggers and actions,
//! stepped on the host's fixed tick from plain inputs ([`MissionInputs`]) to the replicated state ([`MissionState`]) and
//! a list of things that happened ([`MissionEvent`]: radio lines, banners, spawns, beams) for the game to act on.
//!
//! Every objective lives the same life, `Hidden → Active → (InProgress ↔ Blocked) → Done | Failed` ([`ObjPhase`]), with
//! a meter (0-1, sent as a byte) and a status line ([`ObjStatus`]). Engine-free: everything here is testable without
//! Bevy (`tests.rs`).

use super::CampaignData;
use super::file::*;
use crate::movers::MoverRuns;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------------------------- the wire

/// An objective's life (CAMPAIGN.md 6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ObjPhase {
    #[default]
    Hidden,
    Active,
    /// Someone is on it (a hack held, a hold held, an item carried, a station warming).
    InProgress,
    /// Stopped by something (contested, nobody near the station).
    Blocked,
    Done,
    Failed,
}

impl ObjPhase {
    /// Shown and not over.
    pub fn live(self) -> bool {
        matches!(self, ObjPhase::Active | ObjPhase::InProgress | ObjPhase::Blocked)
    }
}

/// The line under an objective (the tracker, the crosshair): what its meter is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ObjStatus {
    #[default]
    None,
    /// A hold: squad in the zone, no enemy.
    Holding,
    /// A hold: both sides in the zone (the meter freezes).
    Contested,
    /// A hold: nobody in the zone, the meter falling (or the mover waiting).
    Losing,
    /// A station warming up.
    Warming,
    /// A station with nobody near it.
    NoOne,
    /// The beam is ready: step on the pad.
    Ready,
    Carried,
    Dropped,
}

/// One objective on the wire: a few bytes, sent on change.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ObjWire {
    pub phase: ObjPhase,
    /// 0-255 for 0-1.
    pub meter: u8,
    pub status: ObjStatus,
    /// Who holds it (the hacker, the carrier).
    pub holder: Option<u64>,
    /// Where a carry item lies when nobody holds it (the level's frame).
    pub at: Option<[f32; 3]>,
    /// Whole seconds left of a window (the beam's).
    pub left_s: Option<u16>,
}

impl ObjWire {
    pub fn meter(&self) -> f32 {
        self.meter as f32 / 255.0
    }
}

/// The mission's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MissionPhase {
    #[default]
    Running,
    Won,
    Failed,
}

/// What every client is sent (on the match entity, on change: CAMPAIGN.md 7.4).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MissionState {
    pub mission: String,
    pub difficulty: Difficulty,
    pub phase: MissionPhase,
    /// The current stage.
    pub stage: u8,
    /// The raid tick the mission and the stage started on.
    pub start_tick: u32,
    pub stage_tick: u32,
    /// Every objective of the mission, in mission order (stage by stage).
    pub objectives: Vec<ObjWire>,
    pub movers: MoverRuns,
    /// Intel found (`intel.ron` ids).
    pub intel: Vec<String>,
    /// Frames that beamed up (the extract).
    pub beamed: Vec<u64>,
    /// The stage a wipe goes back to.
    pub checkpoint: u8,
    pub flags: Vec<String>,
    /// Squad deaths, and checkpoint restarts.
    pub deaths: u16,
    pub restarts: u16,
    /// The raid tick it ended on.
    pub end_tick: Option<u32>,
}

impl MissionState {
    /// The objectives of the current stage: (mission index, wire).
    pub fn stage_objectives<'a>(&'a self, m: &'a MissionFile) -> impl Iterator<Item = (usize, &'a Objective, ObjWire)> {
        let stage = self.stage as usize;
        m.objectives()
            .enumerate()
            .filter(move |(_, (s, _))| *s == stage)
            .map(|(i, (_, o))| (i, o, self.objectives.get(i).copied().unwrap_or_default()))
    }

    pub fn beamed(&self, id: u64) -> bool {
        self.beamed.contains(&id)
    }

    pub fn over(&self) -> bool {
        self.phase != MissionPhase::Running
    }

    /// Seconds the mission ran (to its end, or to `tick`).
    pub fn elapsed_s(&self, tick: u32, hz: f32) -> f32 {
        self.end_tick.unwrap_or(tick).saturating_sub(self.start_tick) as f32 / hz.max(1.0)
    }
}

// ---------------------------------------------------------------------------------------------- inputs and events

/// A squad frame this tick (the level's frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SquadFrame {
    pub id: u64,
    pub feet: Vec3,
    pub eye: Vec3,
    /// The view's direction (unit).
    pub dir: Vec3,
    pub alive: bool,
    /// It took damage this tick.
    pub hurt: bool,
    /// F went down this tick; F is held.
    pub pressed: bool,
    pub held: bool,
    /// What it does this tick that a tutorial waits for.
    pub deeds: Deeds,
}

/// An enemy this tick: which wave spawned it and its own tag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemyFrame<'a> {
    pub id: u64,
    pub feet: Vec3,
    pub alive: bool,
    /// The share of its health left (0 to 1).
    pub health: f32,
    pub wave: &'a str,
    pub tag: Option<&'a str>,
}

/// What the host gives the machine each tick.
#[derive(Debug, Clone, Copy)]
pub struct MissionInputs<'a> {
    /// The raid tick and its rate.
    pub tick: u32,
    pub hz: f32,
    pub squad: &'a [SquadFrame],
    pub enemies: &'a [EnemyFrame<'a>],
    /// The mission's loot boxes a squad frame has open.
    pub open_boxes: &'a [String],
    /// The key items in the squad's link pockets.
    pub pocketed: &'a [String],
    /// How many more enemies may stand now (the seats left, within `campaign.ron` `max_alive`).
    pub spawn_room: usize,
}

impl MissionInputs<'_> {
    fn dt(&self) -> f32 {
        1.0 / self.hz.max(1.0)
    }
}

/// An enemy for the host to put in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct EnemyOrder {
    pub role: String,
    /// Feet, the level's frame.
    pub at: Vec3,
    pub behaviour: Behaviour,
    pub wave: String,
    pub tag: Option<String>,
}

/// What happened this tick.
#[derive(Debug, Clone, PartialEq)]
pub enum MissionEvent {
    StageStarted(u8),
    ObjectiveActive(usize),
    ObjectiveDone(usize),
    ObjectiveFailed(usize),
    Radio(String),
    Banner(String),
    SpawnEnemy(EnemyOrder),
    /// Enemies with this tag (wave id or own tag) go.
    Despawn(String),
    /// Every enemy goes (a checkpoint restart).
    DespawnAll,
    MoverStarted(String, String),
    Intel {
        id: String,
        by: Option<u64>,
    },
    PickedUp {
        objective: usize,
        by: u64,
    },
    Dropped {
        objective: usize,
        at: Vec3,
    },
    Delivered {
        objective: usize,
        by: u64,
    },
    /// A frame beamed up from the pad (the game takes it out of play).
    Beamed(u64),
    /// The boss with this tag takes a squad frame with his finishing hook.
    Finish(String),
    Checkpoint(u8),
    /// The squad wiped: back to the checkpoint's stage (the game brings everyone back in by pod).
    Restarted(u8),
    Ended(Ending),
}

// ---------------------------------------------------------------------------------------------- the machine

/// A spawn waiting for its delay or for room.
#[derive(Debug, Clone, PartialEq)]
struct Pending {
    due_s: f32,
    order: EnemyOrder,
}

/// Where the mission goes back to on a wipe.
#[derive(Debug, Clone, PartialEq, Default)]
struct Saved {
    stage: u8,
    movers: MoverRuns,
    flags: Vec<String>,
}

/// The host's whole mission: the replicated [`MissionState`] and what only the host keeps.
#[derive(Debug, Clone)]
pub struct MissionRun {
    pub state: MissionState,
    /// Each objective's meter as a float.
    meters: Vec<f32>,
    /// A hold's seconds with nobody in its zone; a carry's seconds on the ground; a beam window's seconds open.
    clocks: Vec<f32>,
    /// A carried item's carrier's feet last tick.
    carried_at: Vec<Option<Vec3>>,
    /// The current stage's triggers that fired.
    fired: Vec<bool>,
    stage_started: bool,
    /// Seconds into the mission and into the stage.
    time_s: f32,
    stage_s: f32,
    pending: Vec<Pending>,
    /// Every enemy seen: its wave and tag, and whether it is down.
    seen: BTreeMap<u64, (String, Option<String>, bool)>,
    /// The mission's loot boxes opened so far.
    searched: Vec<String>,
    /// Waves started (their ids), for SURVIVE.
    waves_started: Vec<String>,
    /// Squad frames alive last tick, and each one's frames used.
    alive_before: BTreeMap<u64, bool>,
    pub frames_used: BTreeMap<u64, u8>,
    saved: Saved,
    /// A spawn point list's next point (spawns take them in turn).
    turn: BTreeMap<String, usize>,
    /// The mission's map (for mover lengths).
    map: String,
    /// Scaled spawns' counts times this ([`Self::set_scaling`]).
    count_mult: f32,
}

/// The meter a byte stands for.
fn quantise(m: f32) -> u8 {
    (m.clamp(0.0, 1.0) * 255.0).round() as u8
}

impl MissionRun {
    /// The mission `m` starting on raid tick `tick` at difficulty `d`. Its first stage starts on the first tick.
    pub fn new(m: &MissionFile, d: Difficulty, tick: u32) -> Self {
        let n = m.objectives().count();
        let movers = MoverRuns {
            runs: Vec::new(),
            cycles_off: m.movers.iter().filter(|(_, s)| !s.cycle).map(|(k, _)| k.clone()).collect(),
        };
        let state = MissionState {
            mission: m.id.clone(),
            difficulty: d,
            start_tick: tick,
            stage_tick: tick,
            objectives: vec![ObjWire::default(); n],
            movers: movers.clone(),
            ..Default::default()
        };
        Self {
            state,
            meters: vec![0.0; n],
            clocks: vec![0.0; n],
            carried_at: vec![None; n],
            fired: Vec::new(),
            stage_started: false,
            time_s: 0.0,
            stage_s: 0.0,
            pending: Vec::new(),
            seen: BTreeMap::new(),
            searched: Vec::new(),
            waves_started: Vec::new(),
            alive_before: BTreeMap::new(),
            frames_used: BTreeMap::new(),
            saved: Saved { stage: 0, movers, flags: Vec::new() },
            turn: BTreeMap::new(),
            map: m.map.clone(),
            count_mult: 1.0,
        }
    }

    /// Seconds into the mission.
    pub fn time_s(&self) -> f32 {
        self.time_s
    }

    /// Spawns waiting for their delay or for room.
    pub fn pending_spawns(&self) -> usize {
        self.pending.len()
    }

    /// Whether the stage it is in is one the squad may fall in for good ([`super::file::Stage::last_stand`]).
    pub fn last_stand(&self, m: &MissionFile) -> bool {
        m.stages.get(self.state.stage as usize).is_some_and(|s| s.last_stand)
    }

    /// Whether player `id` may drop again after a death (its frames at this difficulty).
    pub fn may_respawn(&self, data: &CampaignData, id: u64) -> bool {
        if data.mission(&self.state.mission).is_some_and(|m| self.last_stand(m)) {
            return false;
        }
        let d = data.campaign.difficulty(self.state.difficulty);
        d.respawn_s.is_some() && d.frames_per_player.is_none_or(|f| self.frames_used.get(&id).copied().unwrap_or(0) < f)
    }

    /// How many `tag` enemies are down (by wave id or own tag).
    pub fn killed(&self, tag: &str) -> u16 {
        self.seen.values().filter(|(w, t, down)| *down && (w == tag || t.as_deref() == Some(tag))).count() as u16
    }

    /// How many enemies of `wave` stand or wait.
    fn wave_left(&self, wave: &str) -> usize {
        self.seen.values().filter(|(w, _, down)| !*down && w == wave).count()
            + self.pending.iter().filter(|p| p.order.wave == wave).count()
    }

    fn mover_progress(&self, mover: &str, tick: u32, hz: f32) -> Option<f32> {
        let run = self.state.movers.run(mover)?;
        let len = crate::movers::script_secs(&self.map, mover, &run.script)?;
        Some((run.played_s(tick, 0.0, hz) / len.max(1e-3)).clamp(0.0, 1.0))
    }

    /// One tick. Returns what happened.
    pub fn tick(&mut self, data: &CampaignData, inputs: &MissionInputs) -> Vec<MissionEvent> {
        let mut ev = self.step(data, inputs);
        // Spawns whose time came, as room allows (those asked for this tick too).
        let mut room = inputs.spawn_room;
        let now = self.time_s;
        let mut keep = Vec::new();
        for p in std::mem::take(&mut self.pending) {
            if p.due_s <= now && room > 0 {
                room -= 1;
                ev.push(MissionEvent::SpawnEnemy(p.order));
            } else {
                keep.push(p);
            }
        }
        if !self.state.over() {
            self.pending = keep;
        }
        ev
    }

    fn step(&mut self, data: &CampaignData, inputs: &MissionInputs) -> Vec<MissionEvent> {
        let mut ev = Vec::new();
        let Some(m) = data.mission(&self.state.mission) else { return ev };
        if self.state.over() {
            return ev;
        }
        let dt = inputs.dt();
        self.time_s += dt;
        self.stage_s += dt;
        // The enemies: who went down.
        for e in inputs.enemies {
            let entry = self.seen.entry(e.id).or_insert_with(|| (e.wave.to_string(), e.tag.map(String::from), false));
            if !e.alive {
                entry.2 = true;
            }
        }
        let present: Vec<u64> = inputs.enemies.iter().map(|e| e.id).collect();
        for (id, entry) in self.seen.iter_mut() {
            if !present.contains(id) {
                entry.2 = true;
            }
        }
        for b in inputs.open_boxes {
            if !self.searched.contains(b) {
                self.searched.push(b.clone());
            }
        }
        // The squad: who fell this tick (a frame used).
        for f in inputs.squad {
            if self.state.beamed(f.id) {
                continue;
            }
            let was = self.alive_before.insert(f.id, f.alive).unwrap_or(f.alive);
            if was && !f.alive {
                *self.frames_used.entry(f.id).or_insert(0) += 1;
                self.state.deaths = self.state.deaths.saturating_add(1);
            }
        }
        // Stages: start, step, triggers, done (a stage that ends at once lets the next start this tick).
        for _ in 0..4 {
            let stage = self.state.stage as usize;
            let Some(st) = m.stages.get(stage) else { break };
            if !self.stage_started {
                self.start_stage(m, inputs.tick, &mut ev);
            }
            self.activate_ready(m, &mut ev);
            self.step_objectives(data, m, inputs, &mut ev);
            self.activate_ready(m, &mut ev);
            self.fire_triggers(data, m, inputs, &mut ev);
            if self.state.over() {
                return ev;
            }
            let required: Vec<ObjPhase> =
                self.state.stage_objectives(m).filter(|(_, o, _)| !o.optional).map(|(_, _, w)| w.phase).collect();
            let done =
                if st.any { required.contains(&ObjPhase::Done) } else { required.iter().all(|p| *p == ObjPhase::Done) };
            if !done {
                break;
            }
            // OnStageDone, then the next stage (or the mission is won).
            let on_done: Vec<Vec<Action>> =
                st.on.iter().filter(|(t, _)| *t == Trigger::OnStageDone).map(|(_, a)| a.clone()).collect();
            for actions in on_done {
                self.run_actions(data, m, &actions, inputs, true, &mut ev);
            }
            if self.state.over() {
                return ev;
            }
            if stage + 1 >= m.stages.len() {
                self.end(Ending::Won, inputs.tick, &mut ev);
                return ev;
            }
            self.state.stage += 1;
            self.stage_started = false;
        }
        // A wipe: everyone in play down and nobody may drop again.
        let in_play: Vec<&SquadFrame> = inputs.squad.iter().filter(|f| !self.state.beamed(f.id)).collect();
        if !in_play.is_empty()
            && !self.last_stand(m)
            && in_play.iter().all(|f| !f.alive)
            && in_play.iter().all(|f| !self.may_respawn(data, f.id))
        {
            if data.campaign.difficulty(self.state.difficulty).fail_to_checkpoint {
                self.restart(m, inputs.tick, &mut ev);
            } else {
                self.end(Ending::Failed, inputs.tick, &mut ev);
            }
        }
        ev
    }

    fn start_stage(&mut self, m: &MissionFile, tick: u32, ev: &mut Vec<MissionEvent>) {
        self.stage_started = true;
        self.stage_s = 0.0;
        self.state.stage_tick = tick;
        self.fired = vec![false; m.stages[self.state.stage as usize].on.len()];
        ev.push(MissionEvent::StageStarted(self.state.stage));
    }

    /// Hidden objectives of the stage whose `needs` are done become active.
    fn activate_ready(&mut self, m: &MissionFile, ev: &mut Vec<MissionEvent>) {
        let stage = self.state.stage as usize;
        let all: Vec<(usize, usize, &Objective)> = m.objectives().enumerate().map(|(i, (s, o))| (i, s, o)).collect();
        for &(i, s, o) in &all {
            if s != stage || self.state.objectives[i].phase != ObjPhase::Hidden {
                continue;
            }
            let ready = o.needs.iter().all(|n| {
                all.iter().any(|(j, _, other)| other.id == *n && self.state.objectives[*j].phase == ObjPhase::Done)
            });
            if ready {
                self.activate(m, i, ev);
            }
        }
    }

    fn activate(&mut self, m: &MissionFile, i: usize, ev: &mut Vec<MissionEvent>) {
        if self.state.objectives[i].phase != ObjPhase::Hidden {
            return;
        }
        self.state.objectives[i] = ObjWire { phase: ObjPhase::Active, ..Default::default() };
        self.meters[i] = 0.0;
        self.clocks[i] = 0.0;
        self.carried_at[i] = None;
        let Some((_, o)) = m.objectives().nth(i) else { return };
        match &o.kind {
            ObjectiveKind::Carry { from, .. } => {
                self.state.objectives[i].at = m.point(from).map(|p| bevy(p).to_array());
            }
            ObjectiveKind::Survive { waves, .. } => {
                for w in waves.clone() {
                    self.spawn_wave(m, &w, ev);
                }
            }
            _ => {}
        }
        ev.push(MissionEvent::ObjectiveActive(i));
    }

    fn complete(&mut self, i: usize, ev: &mut Vec<MissionEvent>) {
        let o = &mut self.state.objectives[i];
        if matches!(o.phase, ObjPhase::Done | ObjPhase::Failed) {
            return;
        }
        *o = ObjWire { phase: ObjPhase::Done, meter: 255, ..Default::default() };
        self.meters[i] = 1.0;
        ev.push(MissionEvent::ObjectiveDone(i));
    }

    fn fail(&mut self, m: &MissionFile, i: usize, tick: u32, ev: &mut Vec<MissionEvent>) {
        let o = &mut self.state.objectives[i];
        if matches!(o.phase, ObjPhase::Done | ObjPhase::Failed) {
            return;
        }
        o.phase = ObjPhase::Failed;
        o.holder = None;
        ev.push(MissionEvent::ObjectiveFailed(i));
        let optional = m.objectives().nth(i).is_some_and(|(_, o)| o.optional);
        if !optional {
            self.end(Ending::Failed, tick, ev);
        }
    }

    fn end(&mut self, how: Ending, tick: u32, ev: &mut Vec<MissionEvent>) {
        if self.state.over() {
            return;
        }
        self.state.phase = match how {
            Ending::Won => MissionPhase::Won,
            Ending::Failed => MissionPhase::Failed,
        };
        self.state.end_tick = Some(tick);
        self.pending.clear();
        ev.push(MissionEvent::Ended(how));
    }

    /// The squad wiped: back to the checkpoint's stage, everything from it on as it was when the mission got there.
    fn restart(&mut self, m: &MissionFile, tick: u32, ev: &mut Vec<MissionEvent>) {
        let stage = self.saved.stage.min(m.stages.len().saturating_sub(1) as u8);
        for (i, (s, _)) in m.objectives().enumerate() {
            if s >= stage as usize {
                self.state.objectives[i] = ObjWire::default();
                self.meters[i] = 0.0;
                self.clocks[i] = 0.0;
                self.carried_at[i] = None;
            }
        }
        self.state.stage = stage;
        self.state.movers = self.saved.movers.clone();
        self.state.flags = self.saved.flags.clone();
        self.state.restarts = self.state.restarts.saturating_add(1);
        self.stage_started = false;
        self.pending.clear();
        self.waves_started.clear();
        self.frames_used.clear();
        self.alive_before.clear();
        let _ = tick;
        ev.push(MissionEvent::DespawnAll);
        ev.push(MissionEvent::Banner("MISSION FAILED · BACK TO CHECKPOINT".into()));
        ev.push(MissionEvent::Restarted(stage));
    }

    fn spawn_wave(&mut self, m: &MissionFile, wave: &str, _ev: &mut Vec<MissionEvent>) {
        let Some(w) = m.waves.get(wave) else { return };
        if !self.waves_started.iter().any(|x| x == wave) {
            self.waves_started.push(wave.to_string());
        }
        for s in &w.spawns {
            let count = if s.fixed { s.count } else { self.scale(s.count) };
            for k in 0..count {
                let list = &s.at[k as usize % s.at.len().max(1)];
                let points = m.spawn_points.get(list).map(Vec::as_slice).unwrap_or(&[]);
                if points.is_empty() {
                    continue;
                }
                let turn = self.turn.entry(list.clone()).or_insert(0);
                let at = bevy(points[*turn % points.len()]);
                *turn += 1;
                self.pending.push(Pending {
                    due_s: self.time_s + s.delay_s,
                    order: EnemyOrder {
                        role: s.role.clone(),
                        at,
                        behaviour: s.behaviour.clone(),
                        wave: wave.to_string(),
                        tag: s.tag.clone(),
                    },
                });
            }
        }
    }

    /// A spawn's count for the squad and the difficulty (set by [`Self::set_scaling`]).
    fn scale(&self, count: u16) -> u16 {
        ((count as f32 * self.count_mult).round() as u16).max(1)
    }
}

impl MissionRun {
    /// The squad's size and difficulty scale every scaled spawn's count: `campaign.ron`'s scaling and the difficulty's
    /// `enemy_count` (CAMPAIGN.md 3, 4.4). The host sets it when the mission starts and when the squad changes.
    pub fn set_scaling(&mut self, data: &CampaignData, players: usize) {
        let squad = 1.0 + data.campaign.scaling.per_extra_player * (players.max(1) - 1) as f32;
        self.count_mult = squad * data.campaign.difficulty(self.state.difficulty).enemy_count;
    }
}

// Objectives, triggers and actions.
impl MissionRun {
    fn step_objectives(
        &mut self,
        data: &CampaignData,
        m: &MissionFile,
        inputs: &MissionInputs,
        ev: &mut Vec<MissionEvent>,
    ) {
        let rules = &data.objectives;
        let dt = inputs.dt();
        let stage = self.state.stage as usize;
        let in_play: Vec<SquadFrame> =
            inputs.squad.iter().filter(|f| f.alive && !self.state.beamed(f.id)).copied().collect();
        // Intel lying in the world: F near it takes it, for the squad.
        for spot in &m.intel {
            if self.state.intel.contains(&spot.id) {
                continue;
            }
            let at = bevy(spot.at) + Vec3::Y * 0.5;
            if let Some(f) = in_play.iter().find(|f| f.pressed && f.eye.distance(at) <= rules.intel.reach_m) {
                self.state.intel.push(spot.id.clone());
                ev.push(MissionEvent::Intel { id: spot.id.clone(), by: Some(f.id) });
            }
        }
        let objectives: Vec<(usize, Objective)> =
            m.objectives().enumerate().filter(|(_, (s, _))| *s == stage).map(|(i, (_, o))| (i, o.clone())).collect();
        for (i, o) in objectives {
            if !self.state.objectives[i].phase.live() {
                continue;
            }
            match &o.kind {
                ObjectiveKind::Reach { zone, all } => {
                    let inside = in_play.iter().filter(|f| zone.contains(&rules.zone, f.feet)).count();
                    if inside > 0 && (!*all || inside == in_play.len()) {
                        self.complete(i, ev);
                    }
                }
                ObjectiveKind::Interact { target, hold_s, interrupt, .. } => {
                    let Some(at) = m.use_point(target) else { continue };
                    let hold = hold_s.unwrap_or(rules.interact.hold_s);
                    let w = self.state.objectives[i];
                    let holder = w.holder.and_then(|h| in_play.iter().find(|f| f.id == h));
                    let keeps = holder.is_some_and(|f| {
                        f.held
                            && f.eye.distance(at) <= rules.interact.reach_m * 1.4
                            && !(f.hurt && *interrupt == Interrupt::Damage)
                    });
                    let holder = if keeps {
                        holder.copied()
                    } else {
                        in_play
                            .iter()
                            .find(|f| f.pressed && aims_at(rules.interact.reach_m, rules.interact.aim_cone_deg, f, at))
                            .copied()
                    };
                    match holder {
                        Some(f) => {
                            self.meters[i] = if hold <= 0.0 { 1.0 } else { (self.meters[i] + dt / hold).min(1.0) };
                            let wire = &mut self.state.objectives[i];
                            wire.phase = ObjPhase::InProgress;
                            wire.holder = Some(f.id);
                            wire.meter = quantise(self.meters[i]);
                            if self.meters[i] >= 1.0 {
                                self.complete(i, ev);
                            }
                        }
                        None => {
                            // Let go, hurt or out of reach: it stops where it got to.
                            let wire = &mut self.state.objectives[i];
                            wire.phase = ObjPhase::Active;
                            wire.holder = None;
                            wire.meter = quantise(self.meters[i]);
                        }
                    }
                }
                ObjectiveKind::Hold { zone, full_s, mover } => {
                    let n = in_play.iter().filter(|f| zone.contains(&rules.zone, f.feet)).count();
                    let foes = inputs.enemies.iter().filter(|e| e.alive && zone.contains(&rules.zone, e.feet)).count();
                    let status = match (n, foes) {
                        (0, _) => ObjStatus::Losing,
                        (_, 0) => ObjStatus::Holding,
                        _ => ObjStatus::Contested,
                    };
                    match mover {
                        Some(mv) => {
                            // The mover runs only while the zone is held; its run is the meter.
                            if status == ObjStatus::Holding {
                                self.state.movers.resume(mv, inputs.tick);
                            } else {
                                self.state.movers.pause(mv, inputs.tick);
                            }
                            self.meters[i] = self.mover_progress(mv, inputs.tick, inputs.hz).unwrap_or(0.0);
                        }
                        None => {
                            let full = full_s.unwrap_or(rules.hold.full_s).max(1e-3);
                            match status {
                                ObjStatus::Holding => {
                                    self.clocks[i] = 0.0;
                                    let rate = rules.hold.rate_by_players[n.clamp(1, 4) - 1];
                                    self.meters[i] = (self.meters[i] + dt / full * rate).min(1.0);
                                }
                                ObjStatus::Contested => self.clocks[i] = 0.0,
                                _ => {
                                    self.clocks[i] += dt;
                                    if self.clocks[i] > rules.hold.decay_delay_s {
                                        self.meters[i] = (self.meters[i] - rules.hold.decay_per_s * dt).max(0.0);
                                    }
                                }
                            }
                        }
                    }
                    let wire = &mut self.state.objectives[i];
                    wire.status = status;
                    wire.phase = if status == ObjStatus::Holding { ObjPhase::InProgress } else { ObjPhase::Blocked };
                    wire.meter = quantise(self.meters[i]);
                    if self.meters[i] >= 1.0 {
                        self.complete(i, ev);
                    }
                }
                ObjectiveKind::Carry { from, to, .. } => {
                    let spawn = m.point(from).map(bevy).unwrap_or_default();
                    let goal = m.point(to).map(bevy).unwrap_or_default();
                    let deliver = match m.prop(to) {
                        Some(p) if p.prop == PropKind::BeamPad => rules.defend.pad_m.max(rules.carry.deliver_m),
                        _ => rules.carry.deliver_m,
                    };
                    let w = self.state.objectives[i];
                    match w.holder {
                        Some(h) => match in_play.iter().find(|f| f.id == h) {
                            Some(f) => {
                                self.carried_at[i] = Some(f.feet);
                                let d = Vec3::new(f.feet.x - goal.x, 0.0, f.feet.z - goal.z).length();
                                if d <= deliver && (f.feet.y - goal.y).abs() < 2.5 {
                                    ev.push(MissionEvent::Delivered { objective: i, by: f.id });
                                    self.complete(i, ev);
                                }
                            }
                            None => {
                                // Its carrier fell (or left): it drops where they were.
                                let at = self.carried_at[i].unwrap_or(spawn);
                                let wire = &mut self.state.objectives[i];
                                wire.holder = None;
                                wire.at = Some(at.to_array());
                                wire.status = ObjStatus::Dropped;
                                wire.phase = ObjPhase::Active;
                                self.clocks[i] = 0.0;
                                ev.push(MissionEvent::Dropped { objective: i, at });
                            }
                        },
                        None => {
                            let at = w.at.map(Vec3::from_array).unwrap_or(spawn);
                            if w.status == ObjStatus::Dropped {
                                self.clocks[i] += dt;
                                if self.clocks[i] >= rules.carry.reset_s {
                                    let wire = &mut self.state.objectives[i];
                                    wire.at = Some(spawn.to_array());
                                    wire.status = ObjStatus::None;
                                }
                            }
                            let item = at + Vec3::Y * 0.6;
                            if let Some(f) =
                                in_play.iter().find(|f| f.pressed && f.eye.distance(item) <= rules.carry.reach_m)
                            {
                                let wire = &mut self.state.objectives[i];
                                wire.holder = Some(f.id);
                                wire.at = None;
                                wire.status = ObjStatus::Carried;
                                wire.phase = ObjPhase::InProgress;
                                self.carried_at[i] = Some(f.feet);
                                ev.push(MissionEvent::PickedUp { objective: i, by: f.id });
                            }
                        }
                    }
                }
                ObjectiveKind::DefendStation { station, warm_s, window_s } => {
                    let pad = m.point(station).map(bevy).unwrap_or_default();
                    let warm = warm_s.unwrap_or(rules.defend.warm_s).max(1e-3);
                    let window = window_s.unwrap_or(rules.defend.window_s).max(1.0);
                    let flat = |f: &SquadFrame| Vec3::new(f.feet.x - pad.x, 0.0, f.feet.z - pad.z).length();
                    if self.meters[i] < 1.0 {
                        let near = in_play.iter().any(|f| flat(f) <= rules.defend.radius_m);
                        if near {
                            self.meters[i] = (self.meters[i] + dt / warm).min(1.0);
                        }
                        let wire = &mut self.state.objectives[i];
                        wire.status = if near { ObjStatus::Warming } else { ObjStatus::NoOne };
                        wire.phase = if near { ObjPhase::InProgress } else { ObjPhase::Blocked };
                        wire.meter = quantise(self.meters[i]);
                        if self.meters[i] >= 1.0 {
                            self.clocks[i] = 0.0;
                        }
                    } else {
                        self.clocks[i] += dt;
                        for f in
                            in_play.iter().filter(|f| flat(f) <= rules.defend.pad_m && (f.feet.y - pad.y).abs() < 2.0)
                        {
                            self.state.beamed.push(f.id);
                            ev.push(MissionEvent::Beamed(f.id));
                        }
                        let left_in_play = inputs.squad.iter().any(|f| f.alive && !self.state.beamed(f.id));
                        let any_beamed = !self.state.beamed.is_empty();
                        if any_beamed && (!left_in_play || self.clocks[i] >= window) {
                            self.complete(i, ev);
                            continue;
                        }
                        if self.clocks[i] >= window {
                            // Nobody made it in time: the beam holds for another window.
                            self.clocks[i] = 0.0;
                        }
                        let wire = &mut self.state.objectives[i];
                        wire.status = ObjStatus::Ready;
                        wire.phase = ObjPhase::InProgress;
                        wire.meter = 255;
                        wire.left_s = Some((window - self.clocks[i]).ceil().max(0.0) as u16);
                    }
                }
                ObjectiveKind::Survive { waves, seconds } => {
                    let left: usize = waves.iter().map(|w| self.wave_left(w)).sum();
                    let started = waves.iter().all(|w| self.waves_started.contains(w));
                    let timed = seconds.is_some_and(|s| self.stage_s >= s);
                    if let Some(s) = seconds {
                        self.meters[i] = (self.stage_s / s.max(1e-3)).min(1.0);
                    }
                    self.state.objectives[i].meter = quantise(self.meters[i]);
                    if timed || (seconds.is_none() && started && left == 0) {
                        self.complete(i, ev);
                    }
                }
                ObjectiveKind::Do(deed) => {
                    let done = match deed {
                        Deed::Search(id) => self.searched.contains(id),
                        Deed::Pocket(key) => inputs.pocketed.contains(key),
                        d => in_play.iter().any(|f| f.deeds.has(d)),
                    };
                    if done {
                        self.complete(i, ev);
                    }
                }
                ObjectiveKind::Intel { ids } => {
                    let found = ids.iter().filter(|id| self.state.intel.contains(id)).count();
                    self.meters[i] = found as f32 / ids.len().max(1) as f32;
                    self.state.objectives[i].meter = quantise(self.meters[i]);
                    if found >= ids.len() {
                        self.complete(i, ev);
                    }
                }
            }
        }
    }

    fn fire_triggers(
        &mut self,
        data: &CampaignData,
        m: &MissionFile,
        inputs: &MissionInputs,
        ev: &mut Vec<MissionEvent>,
    ) {
        let stage = self.state.stage as usize;
        let Some(st) = m.stages.get(stage) else { return };
        let squad_down = {
            let in_play: Vec<&SquadFrame> = inputs.squad.iter().filter(|f| !self.state.beamed(f.id)).collect();
            !in_play.is_empty() && in_play.iter().all(|f| !f.alive)
        };
        for (k, (trigger, actions)) in st.on.iter().enumerate() {
            if self.fired.get(k).copied().unwrap_or(true) {
                continue;
            }
            let obj = |id: &str| m.objective_index(id).map(|(i, _)| (self.state.objectives[i], self.meters[i]));
            let now = match trigger {
                Trigger::OnStageStart => true,
                Trigger::OnStageDone => false,
                Trigger::OnObjective(id, what) => obj(id).is_some_and(|(w, meter)| match what {
                    ObjEvent::Active => w.phase != ObjPhase::Hidden,
                    ObjEvent::Done => w.phase == ObjPhase::Done,
                    ObjEvent::Failed => w.phase == ObjPhase::Failed,
                    ObjEvent::Progress(p) => w.phase != ObjPhase::Hidden && meter >= *p,
                }),
                Trigger::OnMover(id, what) => match what {
                    MoverEvent::Started => self.state.movers.run(id).is_some(),
                    MoverEvent::Arrived => self.mover_progress(id, inputs.tick, inputs.hz).is_some_and(|p| p >= 1.0),
                    MoverEvent::Progress(p) => self.mover_progress(id, inputs.tick, inputs.hz).is_some_and(|q| q >= *p),
                },
                Trigger::OnTimer(s) => self.stage_s >= *s,
                Trigger::OnKilled(tag, n) => self.killed(tag) >= *n,
                Trigger::OnWorn(tag, share) => inputs
                    .enemies
                    .iter()
                    .any(|e| e.alive && e.health <= *share && (e.wave == tag || e.tag == Some(tag.as_str()))),
                Trigger::OnSquadDown => squad_down,
                Trigger::OnFlag(f) => self.state.flags.contains(f),
            };
            if now {
                self.fired[k] = true;
                self.run_actions(data, m, actions, inputs, false, ev);
                if self.state.over() || self.state.stage as usize != stage {
                    return;
                }
            }
        }
    }

    fn run_actions(
        &mut self,
        _data: &CampaignData,
        m: &MissionFile,
        actions: &[Action],
        inputs: &MissionInputs,
        stage_done: bool,
        ev: &mut Vec<MissionEvent>,
    ) {
        for a in actions {
            match a {
                Action::Radio(line) => ev.push(MissionEvent::Radio(line.clone())),
                Action::Banner(text) => ev.push(MissionEvent::Banner(text.clone())),
                Action::Spawn(wave) => self.spawn_wave(m, wave, ev),
                Action::Despawn(tag) => {
                    self.pending.retain(|p| p.order.wave != *tag && p.order.tag.as_deref() != Some(tag));
                    ev.push(MissionEvent::Despawn(tag.clone()));
                }
                Action::StartMover(mover, script) => {
                    self.state.movers.start(mover, script, inputs.tick);
                    ev.push(MissionEvent::MoverStarted(mover.clone(), script.clone()));
                }
                Action::PauseMover(mover) => self.state.movers.pause(mover, inputs.tick),
                Action::ResumeMover(mover) => self.state.movers.resume(mover, inputs.tick),
                Action::Objective(id, what) => {
                    let Some((i, _)) = m.objective_index(id) else { continue };
                    match what {
                        ObjAction::Activate => self.activate(m, i, ev),
                        ObjAction::Complete => self.complete(i, ev),
                        ObjAction::Fail => self.fail(m, i, inputs.tick, ev),
                    }
                }
                Action::Checkpoint => {
                    let stage = if stage_done { self.state.stage + 1 } else { self.state.stage };
                    let stage = stage.min(m.stages.len().saturating_sub(1) as u8);
                    self.state.checkpoint = stage;
                    self.saved = Saved { stage, movers: self.state.movers.clone(), flags: self.state.flags.clone() };
                    ev.push(MissionEvent::Checkpoint(stage));
                }
                Action::Intel(id) => {
                    if !self.state.intel.contains(id) {
                        self.state.intel.push(id.clone());
                        ev.push(MissionEvent::Intel { id: id.clone(), by: None });
                    }
                }
                Action::SetFlag(f) => {
                    if !self.state.flags.contains(f) {
                        self.state.flags.push(f.clone());
                    }
                }
                Action::EndMission(how) => self.end(*how, inputs.tick, ev),
                Action::Finish(tag) => ev.push(MissionEvent::Finish(tag.clone())),
            }
            if self.state.over() {
                return;
            }
        }
    }
}

/// Whether frame `f` presses on a thing at `at`: within `reach` of its eye and `cone_deg` of its view.
fn aims_at(reach: f32, cone_deg: f32, f: &SquadFrame, at: Vec3) -> bool {
    reaches(reach, cone_deg, f.eye, f.dir, at)
}

/// The F rule for an eye and its view direction (the host's [`aims_at`], and the HUD's prompt, which shows exactly
/// when a press would take): `at` within `reach` of the eye and `cone_deg` of the view (anything closer than 0.6 m
/// counts whatever the view).
pub fn reaches(reach: f32, cone_deg: f32, eye: Vec3, dir: Vec3, at: Vec3) -> bool {
    let to = at - eye;
    let d = to.length();
    if d > reach {
        return false;
    }
    if d < 0.6 {
        return true;
    }
    dir.dot(to / d) >= cone_deg.to_radians().cos()
}

// Where things are, for the enemies' legs and the HUD's markers.
impl MissionState {
    /// Where objective `i` of `m` is now (the level's frame): its zone, its thing, its item (on the ground, or on its
    /// carrier from `squad`).
    pub fn objective_point(&self, m: &MissionFile, i: usize, squad: &dyn Fn(u64) -> Option<Vec3>) -> Option<Vec3> {
        let (_, o) = m.objectives().nth(i)?;
        let w = self.objectives.get(i)?;
        match &o.kind {
            ObjectiveKind::Reach { zone, .. } | ObjectiveKind::Hold { zone, .. } => Some(zone.centre()),
            ObjectiveKind::Interact { target, .. } => m.point(target).map(bevy),
            ObjectiveKind::Carry { from, to, .. } => match (w.holder, w.at) {
                (Some(h), _) => squad(h).or_else(|| m.point(to).map(bevy)),
                (None, Some(at)) => Some(Vec3::from_array(at)),
                (None, None) => m.point(from).map(bevy),
            },
            ObjectiveKind::DefendStation { station, .. } => m.point(station).map(bevy),
            ObjectiveKind::Do(Deed::Search(id)) => m.loot_box(id).map(|b| bevy(b.at)),
            // the nearest thing to find is the first one not found
            ObjectiveKind::Intel { ids } if !o.optional => {
                let left = ids.iter().find(|id| !self.intel.contains(id))?;
                m.intel.iter().find(|s| s.id == *left).map(|s| bevy(s.at))
            }
            ObjectiveKind::Survive { .. } | ObjectiveKind::Intel { .. } | ObjectiveKind::Do(_) => None,
        }
    }

    /// Where a carry item's carrier takes it (its `to`), for the carrier's own marker.
    pub fn carry_goal(&self, m: &MissionFile, i: usize) -> Option<Vec3> {
        match &m.objectives().nth(i)?.1.kind {
            ObjectiveKind::Carry { to, .. } => m.point(to).map(bevy),
            _ => None,
        }
    }

    /// The objective (mission index) frame `id` carries, if any.
    pub fn carrying(&self, m: &MissionFile, id: u64) -> Option<usize> {
        m.objectives().enumerate().find_map(|(i, (_, o))| {
            (matches!(o.kind, ObjectiveKind::Carry { .. })
                && self.objectives.get(i).is_some_and(|w| w.phase.live() && w.holder == Some(id)))
            .then_some(i)
        })
    }

    /// Where an enemy with `behaviour` goes and how close it keeps (CAMPAIGN.md 7.3): its spawn point (`home`) for
    /// GUARD, the tagged enemy for GUARD a tag, the objective for ATTACK (once that objective is over, the stage's
    /// first live one).
    pub fn enemy_goal(
        &self,
        m: &MissionFile,
        behaviour: &Behaviour,
        home: Vec3,
        tagged: &dyn Fn(&str) -> Option<Vec3>,
        squad: &dyn Fn(u64) -> Option<Vec3>,
    ) -> Option<(Vec3, f32)> {
        match behaviour {
            Behaviour::Guard => Some((home, 5.0)),
            Behaviour::GuardTag(t) => Some(tagged(t).map_or((home, 5.0), |p| (p, 4.0))),
            Behaviour::Attack(id) => {
                let named = m
                    .objective_index(id)
                    .filter(|(i, _)| self.objectives.get(*i).is_some_and(|w| w.phase.live()))
                    .map(|(i, _)| i);
                let i = named.or_else(|| {
                    self.stage_objectives(m).find(|(_, o, w)| w.phase.live() && !o.optional).map(|(i, ..)| i)
                })?;
                let r = match &m.objectives().nth(i)?.1.kind {
                    ObjectiveKind::Hold { zone, .. } | ObjectiveKind::Reach { zone, .. } => zone.radius() * 0.6,
                    ObjectiveKind::DefendStation { .. } => 6.0,
                    _ => 4.0,
                };
                self.objective_point(m, i, squad).map(|p| (p, r))
            }
        }
    }
}
