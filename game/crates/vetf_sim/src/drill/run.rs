//! A station's run: what the wire carries ([`StationState`]: who runs it, the setup, the phase, the clock, the tally
//! and the best score) and the host's run ([`RunCore`]): the countdown, the targets it puts up and takes down, the
//! escapes, the hits, the shots, the score, the end. The grenade yard's dummies are [`YardCore`].
//!
//! Phases: `Idle` -> START -> `Countdown` -> `Running` -> `Done` (the results stay) -> START again, or RESET (back to
//! `Idle`, results cleared). STOP ends a run early (`Done { stopped }`: no best score).

use super::data::{Difficulty, DrillDef, DrillKind, MotionSpec, RangeModesFile, ScoreRule};
use super::motion::Motion;
use super::stations::{AreaGeo, StationDef, StationGeo, StationKind};
use super::target::{HitMark, Readout, ReadoutLine, Shape, Source, Target, TargetState, Toughness};
use crate::GameData;
use crate::rng::SplitMix;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ---------------------------------------------------------------------------------------------- setup

/// The distances a Targets drill's bots appear at: a band of `range_modes.ron`, or the player's own min-max (m).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BandPick {
    Band(String),
    Custom { min_m: f32, max_m: f32 },
}

/// What a player picked in a station's menu (ids of `range_modes.ron`; the host checks them).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub drill: String,
    /// Targets drills: where the bots appear.
    pub band: BandPick,
    /// Targets drills: how they move.
    pub behaviour: String,
    pub difficulty: String,
    /// A round's size (0: endless); a timed drill ignores it.
    pub round: u16,
    /// A timed drill's length (s); a round ignores it.
    pub time_s: f32,
    /// A Player-rule drill's armor tier (0: no halo).
    pub armor: u8,
    /// Put the drill's gun on at START (when it has one).
    pub use_gun: bool,
}

/// Why the host refused a setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    UnknownDrill,
    /// Not a drill this station offers.
    NotHere,
    /// The band is not the drill's, or the station's field does not reach it.
    Band,
    Behaviour,
    Difficulty,
    Round,
    Time,
    Armor,
}

/// A setup checked against the data and the station: what a run needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub drill: DrillDef,
    /// Targets drills: the distances (m), clipped to what the station's field reaches.
    pub band: (f32, f32),
    /// Targets drills: the behaviour's motions (a MIXED one: each of its own).
    pub motions: Vec<MotionSpec>,
    pub difficulty: Difficulty,
    /// A round's size (0: endless); 0 for a timed drill.
    pub round: u16,
    /// A timed drill's length (s); 0 for a round.
    pub time_s: f32,
    pub armor: u8,
}

impl Resolved {
    /// How long a target stays up before it escapes (s), if this drill's targets escape.
    pub fn up_s(&self) -> Option<f32> {
        self.drill.escape.then_some(self.difficulty.up_s * self.drill.up_mult)
    }

    /// An orb's radius (m).
    pub fn orb_radius(&self) -> f32 {
        self.drill.orb_m * self.difficulty.orb_mult
    }
}

/// The default difficulty: the one called "normal", else the first.
fn default_difficulty(modes: &RangeModesFile) -> &Difficulty {
    modes.difficulties.iter().find(|d| d.id == "normal").unwrap_or(&modes.difficulties[0])
}

impl Setup {
    /// A drill's defaults at a station: its first band the station's field reaches (else its first), its first
    /// behaviour, round and time, the normal difficulty, its armor, its gun on.
    pub fn for_drill(modes: &RangeModesFile, geo: &StationGeo, drill: &DrillDef) -> Setup {
        let band = drill
            .bands
            .iter()
            .find(|b| modes.band(b).is_some_and(|b| geo.band_fits(b.min_m, b.max_m).is_some()))
            .or(drill.bands.first())
            .map_or_else(
                || BandPick::Custom { min_m: modes.custom.min_m, max_m: modes.custom.max_m },
                |b| BandPick::Band(b.clone()),
            );
        Setup {
            drill: drill.id.clone(),
            band,
            behaviour: drill.behaviours.first().cloned().unwrap_or_default(),
            difficulty: default_difficulty(modes).id.clone(),
            round: drill.rounds.first().copied().unwrap_or(0),
            time_s: drill.times_s.first().copied().unwrap_or(0.0),
            armor: drill.armor,
            use_gun: true,
        }
    }

    /// The station's default drill with its defaults.
    pub fn default_for(modes: &RangeModesFile, def: &StationDef, geo: &StationGeo) -> Option<Setup> {
        let id = *def.drill_ids(modes).first()?;
        Some(Setup::for_drill(modes, geo, modes.drill(id)?))
    }

    /// Check it against the data and the station.
    pub fn resolve(&self, modes: &RangeModesFile, def: &StationDef, geo: &StationGeo) -> Result<Resolved, SetupError> {
        let drill = modes.drill(&self.drill).ok_or(SetupError::UnknownDrill)?;
        if !drill.offered_on(def.kind) || !def.drill_ids(modes).contains(&drill.id.as_str()) {
            return Err(SetupError::NotHere);
        }
        let difficulty = modes.difficulty(&self.difficulty).ok_or(SetupError::Difficulty)?.clone();
        if self.armor > 4 {
            return Err(SetupError::Armor);
        }
        let (round, time_s) = if drill.timed() {
            let t = drill.times_s.iter().copied().find(|t| (t - self.time_s).abs() < 0.01).ok_or(SetupError::Time)?;
            (0, t)
        } else {
            (*drill.rounds.iter().find(|r| **r == self.round).ok_or(SetupError::Round)?, 0.0)
        };
        let (band, motions) = if drill.kind == DrillKind::Targets {
            let (lo, hi) = match &self.band {
                BandPick::Band(id) if drill.bands.contains(id) => {
                    let b = modes.band(id).ok_or(SetupError::Band)?;
                    (b.min_m, b.max_m)
                }
                BandPick::Custom { min_m, max_m } if drill.custom_band => {
                    let c = &modes.custom;
                    let ok = min_m.is_finite() && max_m.is_finite() && *min_m >= c.min_m - 1e-3;
                    if !ok || *max_m > c.max_m + 1e-3 || max_m - min_m < c.step_m - 1e-3 {
                        return Err(SetupError::Band);
                    }
                    (*min_m, *max_m)
                }
                _ => return Err(SetupError::Band),
            };
            let band = geo.band_fits(lo, hi).ok_or(SetupError::Band)?;
            if !drill.behaviours.contains(&self.behaviour) {
                return Err(SetupError::Behaviour);
            }
            let b = modes.behaviour(&self.behaviour).ok_or(SetupError::Behaviour)?;
            let motions = match &b.motion {
                MotionSpec::Mixed(ids) => {
                    ids.iter().filter_map(|id| modes.behaviour(id)).map(|b| b.motion.clone()).collect()
                }
                m => vec![m.clone()],
            };
            (band, motions)
        } else {
            ((0.0, 0.0), Vec::new())
        };
        Ok(Resolved { drill: drill.clone(), band, motions, difficulty, round, time_s, armor: self.armor })
    }

    /// The key a best score is kept under: everything that makes two runs comparable (not the station, not the gun
    /// switch).
    pub fn best_key(&self) -> String {
        let band = match &self.band {
            BandPick::Band(b) => b.clone(),
            BandPick::Custom { min_m, max_m } => format!("{min_m:.0}-{max_m:.0}"),
        };
        format!(
            "{}|{band}|{}|{}|{}|{:.0}|{}",
            self.drill, self.behaviour, self.difficulty, self.round, self.time_s, self.armor
        )
    }
}

// ---------------------------------------------------------------------------------------------- the wire's state

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Idle,
    Countdown,
    Running,
    /// Finished (or STOPPED early: no best score); the results stay until a new START or RESET.
    Done {
        stopped: bool,
    },
}

impl Phase {
    /// Counting down or running.
    pub fn live(self) -> bool {
        matches!(self, Phase::Countdown | Phase::Running)
    }
}

/// A run's numbers so far.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Tally {
    /// A round's size (0: endless, or a timed drill).
    pub total: u16,
    pub spawned: u16,
    /// Shots the owner fired during the run (a shotgun shot once).
    pub shots: u32,
    /// Shots that landed on a target (a shotgun shot once), and of them on a head.
    pub hits: u32,
    pub head_hits: u32,
    pub kills: u16,
    /// Kills by a head hit.
    pub head_kills: u16,
    pub escaped: u16,
    /// Points before the accuracy weight.
    pub points: i32,
    /// The score shown: the points, weighted by accuracy when the drill says so.
    pub score: i32,
    /// The kills' spawn-to-down times added up (s).
    pub down_s: f32,
}

impl Tally {
    /// Targets gone: down or escaped.
    pub fn gone(&self) -> u16 {
        self.kills.saturating_add(self.escaped)
    }

    /// In a round: the bots still to come or up.
    pub fn left(&self) -> Option<u16> {
        (self.total > 0).then(|| self.total.saturating_sub(self.gone()))
    }

    /// Hits per shot (0..1).
    pub fn accuracy(&self) -> Option<f32> {
        (self.shots > 0).then(|| self.hits.min(self.shots) as f32 / self.shots as f32)
    }

    /// Head hits per hit (0..1).
    pub fn head_share(&self) -> Option<f32> {
        (self.hits > 0).then(|| self.head_hits as f32 / self.hits as f32)
    }

    /// The average spawn-to-down time (s).
    pub fn avg_down_s(&self) -> Option<f32> {
        (self.kills > 0).then(|| self.down_s / self.kills as f32)
    }

    /// The score from the points: x (0.5 + 0.5 x accuracy) when the rule weights by accuracy.
    pub fn rescore(&mut self, rule: &ScoreRule) {
        self.score = if rule.accuracy {
            (self.points as f32 * (0.5 + 0.5 * self.accuracy().unwrap_or(0.0))).round() as i32
        } else {
            self.points
        };
    }
}

/// One station as the host runs it (one replicated entity per station).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StationState {
    /// Its index in the map's station list.
    pub index: u16,
    /// Its id (`range_stations.ron`).
    pub id: String,
    /// Who started its run (`None`: free).
    pub owner: Option<u64>,
    pub owner_name: String,
    /// The setup of its last run (`None`: never ran).
    pub setup: Option<Setup>,
    pub phase: Phase,
    /// The countdown left, a timed drill's time left, or a round's time so far (s, to a tenth).
    pub clock_s: f32,
    pub tally: Tally,
    /// The owner's best score on this setup this session.
    pub best: Option<i32>,
    /// Runs started here (a new run's number).
    pub runs: u32,
    /// The grenade yard: the dummies' armor tier.
    pub yard_armor: u8,
}

impl StationState {
    pub fn new(index: u16, id: &str) -> Self {
        StationState {
            index,
            id: id.to_string(),
            owner: None,
            owner_name: String::new(),
            setup: None,
            phase: Phase::Idle,
            clock_s: 0.0,
            tally: Tally::default(),
            best: None,
            runs: 0,
            yard_armor: 0,
        }
    }

    /// May `player` start a run here (it is free, finished, or theirs)?
    pub fn may_start(&self, player: u64) -> bool {
        !self.phase.live() || self.owner == Some(player)
    }

    /// May `player` stop or reset it (it is not someone else's live run; the host may always)?
    pub fn may_stop(&self, player: u64, host: bool) -> bool {
        host || !self.phase.live() || self.owner == Some(player)
    }

    /// May anyone change its setup (its console's options)? Not while a run counts down or runs: one run at a time,
    /// and the setup on its console and board is that run's.
    pub fn may_configure(&self) -> bool {
        !self.phase.live()
    }
}

/// What a player asks a station for (the menu's buttons).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StationAction {
    Start(Setup),
    Stop,
    Reset,
    /// The station's setup from its console (an option stepped there): shown to everyone on the console and board,
    /// started by the next START. Refused while a run is live.
    Configure(Setup),
    /// The grenade yard: the dummies' armor tier (they stand again, fresh).
    YardArmor(u8),
    /// The grenade yard: every dummy fresh, readouts cleared.
    ResetDummies,
}

// ---------------------------------------------------------------------------------------------- the host's run

/// A target the host has up (or fading): its wire state, what it takes to down it, when it came and went (run s),
/// its gridshot cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Live {
    pub target: Target,
    pub tough: Toughness,
    pub born_s: f32,
    pub gone_s: Option<f32>,
    pub cell: Option<u16>,
}

/// What a step, a hit or a button did to the targets: the game spawns, updates or despawns their entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEvent {
    Spawned(u64),
    Changed(u64),
    Removed(u64),
}

/// What a run step needs from the world.
pub struct StepCtx<'a> {
    pub data: &'a GameData,
    pub modes: &'a RangeModesFile,
    pub geo: &'a StationGeo,
    /// This host tick, the tick rate and its length (s).
    pub tick: u32,
    pub tick_hz: u32,
    pub dt: f32,
    /// The owner's feet (`None`: they left the game).
    pub owner_at: Option<Vec3>,
    /// The floor's height under a point (game frame; its y is a guess from above).
    pub floor: &'a dyn Fn(Vec3) -> f32,
}

/// A station's run on the host.
#[derive(Debug, Clone)]
pub struct RunCore {
    seed: u64,
    rng: SplitMix,
    serial: u32,
    pub live: Vec<Live>,
    pub resolved: Option<Resolved>,
    /// Run time (s, from the end of the countdown) and the countdown left.
    t: f32,
    countdown: f32,
    next_spawn: f32,
    /// Gridshot: the cell of the orb hit last (the next orb goes elsewhere).
    last_cell: Option<u16>,
    away_s: f32,
}

impl RunCore {
    pub fn new(seed: u64) -> Self {
        RunCore {
            seed,
            rng: SplitMix::new(seed),
            serial: 0,
            live: Vec::new(),
            resolved: None,
            t: 0.0,
            countdown: 0.0,
            next_spawn: 0.0,
            last_cell: None,
            away_s: 0.0,
        }
    }

    /// Run time (s).
    pub fn time_s(&self) -> f32 {
        self.t
    }

    fn clear(&mut self) -> Vec<RunEvent> {
        self.live.drain(..).map(|l| RunEvent::Removed(l.target.id)).collect()
    }

    /// START: a new run of `resolved` for `owner`, after the countdown.
    pub fn start(
        &mut self,
        st: &mut StationState,
        setup: Setup,
        resolved: Resolved,
        owner: (u64, &str),
        countdown_s: f32,
    ) -> Vec<RunEvent> {
        let out = self.clear();
        st.runs = st.runs.wrapping_add(1);
        self.rng = SplitMix::from_parts(&[self.seed, st.runs as u64, owner.0]);
        self.t = 0.0;
        self.countdown = countdown_s.max(0.0);
        self.next_spawn = resolved.drill.delay_s.map_or(0.0, |d| roll(&mut self.rng, d));
        self.last_cell = None;
        self.away_s = 0.0;
        st.tally = Tally { total: resolved.round, ..Tally::default() };
        st.tally.rescore(&resolved.drill.score);
        st.owner = Some(owner.0);
        st.owner_name = owner.1.to_string();
        st.setup = Some(setup);
        st.phase = if self.countdown > 0.0 { Phase::Countdown } else { Phase::Running };
        st.clock_s = round_tenth(if self.countdown > 0.0 { self.countdown } else { resolved.time_s });
        self.resolved = Some(resolved);
        out
    }

    /// STOP: a countdown goes back to idle; a running run ends early (no best). Its targets go.
    pub fn stop(&mut self, st: &mut StationState) -> Vec<RunEvent> {
        match st.phase {
            Phase::Countdown => {
                st.phase = Phase::Idle;
                st.clock_s = 0.0;
            }
            Phase::Running => st.phase = Phase::Done { stopped: true },
            _ => {}
        }
        self.clear()
    }

    /// A new setup from the console (not while a run is live): a finished run's results give way to it.
    pub fn configure(&mut self, st: &mut StationState, setup: Setup) -> Vec<RunEvent> {
        if st.phase.live() {
            return Vec::new();
        }
        if matches!(st.phase, Phase::Done { .. }) {
            st.phase = Phase::Idle;
            st.tally = Tally::default();
            st.clock_s = 0.0;
        }
        st.setup = Some(setup);
        self.clear()
    }

    /// RESET: back to idle and free, results cleared (the last setup stays for the menu).
    pub fn reset(&mut self, st: &mut StationState) -> Vec<RunEvent> {
        st.phase = Phase::Idle;
        st.owner = None;
        st.owner_name.clear();
        st.tally = Tally::default();
        st.best = None;
        st.clock_s = 0.0;
        self.resolved = None;
        self.clear()
    }

    /// The owner fired `n` shots (counted only while running).
    pub fn shots_fired(&mut self, st: &mut StationState, n: u32) {
        if st.phase == Phase::Running && n > 0 {
            st.tally.shots = st.tally.shots.saturating_add(n);
            if let Some(r) = &self.resolved {
                st.tally.rescore(&r.drill.score);
            }
        }
    }

    /// A target of this run that is up.
    pub fn up(&self, id: u64) -> Option<&Live> {
        self.live.iter().find(|l| l.target.id == id && l.target.state == TargetState::Up)
    }

    /// A shot landed on target `id` at host `tick`: `land` works out what it did (the drill's kill rule on the
    /// target's [`Toughness`]); the tally counts it (a hit, a head hit, a kill with its points and fast bonus).
    /// `None` when that target is not up (or the run is not running).
    pub fn shot_landed(
        &mut self,
        st: &mut StationState,
        id: u64,
        tick: u32,
        land: impl FnOnce(&mut Toughness) -> HitMark,
    ) -> Option<(HitMark, Vec<RunEvent>)> {
        if st.phase != Phase::Running {
            return None;
        }
        let r = self.resolved.as_ref()?;
        let wait = wait_after(&r.drill, r.difficulty.gap_s, &mut self.rng);
        let rule = r.drill.score;
        let t = self.t;
        let l = self.live.iter_mut().find(|l| l.target.id == id && l.target.state == TargetState::Up)?;
        let mark = land(&mut l.tough);
        let head = mark.zone == Zone::Head;
        let tl = &mut st.tally;
        tl.hits = tl.hits.saturating_add(1);
        tl.head_hits += head as u32;
        tl.points += rule.hit;
        let mut out = Vec::new();
        if mark.down {
            l.target.state = TargetState::Down { tick, head };
            l.gone_s = Some(t);
            tl.kills = tl.kills.saturating_add(1);
            tl.head_kills += head as u16;
            tl.points += rule.kill + if head { rule.head_kill } else { 0 };
            let alive = (t - l.born_s).max(0.0);
            tl.down_s += alive;
            if let Some((within, pts)) = rule.fast
                && alive <= within
            {
                tl.points += pts;
            }
            // Gridshot puts the next orb up at once (never in the cell just hit); everything else after the
            // difficulty's gap (or the drill's random delay).
            if l.cell.is_some() {
                self.last_cell = l.cell;
            }
            self.next_spawn = self.next_spawn.max(t + wait);
            out.push(RunEvent::Changed(id));
        }
        tl.rescore(&rule);
        Some((mark, out))
    }

    /// One host tick.
    pub fn step(&mut self, st: &mut StationState, ctx: &StepCtx) -> Vec<RunEvent> {
        let mut out = Vec::new();
        if !st.phase.live() {
            return out;
        }
        let Some(r) = self.resolved.clone() else {
            st.phase = Phase::Idle;
            return out;
        };
        // The owner gone, or away from the station too long: the run ends.
        let away =
            ctx.owner_at.is_none_or(|p| p.with_y(0.0).distance(ctx.geo.stand.with_y(0.0)) > ctx.modes.run.abandon_m);
        self.away_s = if away { self.away_s + ctx.dt } else { 0.0 };
        if ctx.owner_at.is_none() || self.away_s > ctx.modes.run.abandon_s {
            out.extend(self.stop(st));
            return out;
        }
        if st.phase == Phase::Countdown {
            self.countdown -= ctx.dt;
            if self.countdown > 0.0 {
                st.clock_s = round_tenth(self.countdown);
                return out;
            }
            st.phase = Phase::Running;
            self.t = 0.0;
        } else {
            self.t += ctx.dt;
        }
        let t = self.t;
        for l in &mut self.live {
            l.tough.tick(ctx.dt);
        }
        // Escapes, then the faded ones go.
        if let Some(up) = r.up_s() {
            for l in &mut self.live {
                if l.target.state == TargetState::Up && t - l.born_s >= up {
                    l.target.state = TargetState::Escaped { tick: ctx.tick };
                    l.gone_s = Some(t);
                    st.tally.escaped = st.tally.escaped.saturating_add(1);
                    st.tally.points += r.drill.score.escape;
                    let wait = wait_after(&r.drill, r.difficulty.gap_s, &mut self.rng);
                    self.next_spawn = self.next_spawn.max(t + wait);
                    out.push(RunEvent::Changed(l.target.id));
                }
            }
        }
        let down_s = ctx.modes.run.down_s;
        self.live.retain(|l| {
            let keep = l.gone_s.is_none_or(|g| t - g < down_s);
            if !keep {
                out.push(RunEvent::Removed(l.target.id));
            }
            keep
        });
        st.tally.rescore(&r.drill.score);
        // The end: a timed drill's time, a round's last target gone.
        let done = if r.drill.timed() { t >= r.time_s } else { r.round > 0 && st.tally.gone() >= r.round };
        if done {
            st.clock_s = round_tenth(if r.drill.timed() { 0.0 } else { t });
            st.phase = Phase::Done { stopped: false };
            out.extend(self.clear());
            return out;
        }
        st.clock_s = round_tenth(if r.drill.timed() { (r.time_s - t).max(0.0) } else { t });
        // Spawns: up to `at_once`, once the gap since the last one gone is over, while the round has bots to come.
        let cap = r.drill.at_once.min(ctx.modes.run.max_targets) as usize;
        let mut up = self.live.iter().filter(|l| l.target.state == TargetState::Up).count();
        while up < cap && t >= self.next_spawn && (r.round == 0 || st.tally.spawned < r.round) {
            let Some(live) = self.spawn(st, &r, ctx) else {
                // Nowhere to put one now: try again a little later.
                self.next_spawn = t + RETRY_S;
                break;
            };
            out.push(RunEvent::Spawned(live.target.id));
            self.live.push(live);
            st.tally.spawned = st.tally.spawned.saturating_add(1);
            up += 1;
        }
        out
    }

    /// A new target for the run (not yet in `live`).
    fn spawn(&mut self, st: &StationState, r: &Resolved, ctx: &StepCtx) -> Option<Live> {
        let geo = ctx.geo;
        let seed = self.rng.next_u64();
        let speed = r.difficulty.speed_mult;
        let (shape, base, yaw, across, motion, cover, cell) = match r.drill.kind {
            DrillKind::Targets => {
                let spec = r.motions.get((self.rng.next_u64() % r.motions.len().max(1) as u64) as usize)?;
                let margin = ctx.modes.run.spawn_margin_m;
                let spot = geo.field_spot(&mut self.rng, r.band, margin, ctx.modes.run.pad_room_m)?;
                // On the floor under the spot; a pad's surface (traced from just over it; its height if nothing is there).
                let y = match spot.z {
                    Some(z) => Some((ctx.floor)(Vec3::new(spot.at.x, z + 1.0, -spot.at.y)))
                        .filter(|f| (f - z).abs() < 1.5)
                        .unwrap_or(z),
                    None => (ctx.floor)(Vec3::new(spot.at.x, geo.stand.y + 30.0, -spot.at.y)),
                };
                let base = Vec3::new(spot.at.x, y, -spot.at.y);
                let (motion, cover) = match *spec {
                    MotionSpec::Peek { out_m, cover_w_m, cover_h_m, .. } => {
                        let need = out_m + margin * 0.5;
                        let sides: Vec<f32> = [(1.0, spot.room.1), (-1.0, -spot.room.0)]
                            .into_iter()
                            .filter(|(_, room)| *room >= need)
                            .map(|(s, _)| s)
                            .collect();
                        match sides.get((self.rng.next_u64() % sides.len().max(1) as u64) as usize) {
                            Some(&side) => {
                                (Motion::from_spec(spec, speed, spot.room, side, seed), (cover_w_m, cover_h_m))
                            }
                            None => (Motion::Static, (0.0, 0.0)),
                        }
                    }
                    _ => (Motion::from_spec(spec, speed, spot.room, 1.0, seed), (0.0, 0.0)),
                };
                (Shape::Body, base, geo.yaw_to_stand(base), geo.right, motion, cover, None)
            }
            DrillKind::Grid | DrillKind::Track | DrillKind::Flick => {
                let AreaGeo::Wall { centre, right, half, .. } = geo.area else { return None };
                let radius = r.orb_radius();
                let room = (half.x - radius).max(0.0);
                let room_y = (half.y - radius).max(0.0);
                match r.drill.kind {
                    DrillKind::Grid => {
                        let (cols, rows) = (r.drill.grid.0.max(1) as u16, r.drill.grid.1.max(1) as u16);
                        let taken: Vec<u16> = self
                            .live
                            .iter()
                            .filter(|l| l.target.state == TargetState::Up)
                            .filter_map(|l| l.cell)
                            .chain(self.last_cell)
                            .collect();
                        let free: Vec<u16> = (0..cols * rows).filter(|c| !taken.contains(c)).collect();
                        let cell = *free.get((self.rng.next_u64() % free.len().max(1) as u64) as usize)?;
                        let (i, j) = ((cell % cols) as f32, (cell / cols) as f32);
                        let x = -half.x + 2.0 * half.x * (i + 0.5) / cols as f32;
                        let y = -half.y + 2.0 * half.y * (j + 0.5) / rows as f32;
                        let at = centre + right * x + Vec3::Y * y;
                        (Shape::Orb { radius }, at, 0.0, right, Motion::Static, (0.0, 0.0), Some(cell))
                    }
                    DrillKind::Track => {
                        let motion = Motion::Track { speed: r.drill.track_mps * speed, half: (room, room_y), seed };
                        (Shape::Orb { radius }, centre, 0.0, right, motion, (0.0, 0.0), None)
                    }
                    _ => {
                        let share = r.drill.wall_share;
                        let x = self.rng.next_signed() * room * share;
                        let y = self.rng.next_signed() * room_y * share;
                        let at = centre + right * x + Vec3::Y * y;
                        (Shape::Orb { radius }, at, 0.0, right, Motion::Static, (0.0, 0.0), None)
                    }
                }
            }
        };
        self.serial = self.serial.wrapping_add(1);
        let target = Target {
            id: super::target_id(st.index, self.serial),
            station: st.index,
            owner: st.owner,
            shape,
            base,
            yaw,
            across,
            motion,
            spawn_tick: ctx.tick,
            state: TargetState::Up,
            armor: if r.drill.kill == super::KillRule::Player { r.armor } else { 0 },
            cover,
            readout: None,
        };
        Some(Live {
            target,
            tough: Toughness::new(ctx.data, r.drill.kill, r.armor),
            born_s: self.t,
            gone_s: None,
            cell,
        })
    }
}

/// Uniform in (from, to).
fn roll(rng: &mut SplitMix, (a, b): (f32, f32)) -> f32 {
    a + (b - a) * rng.next_f32()
}

/// The wait after a target goes before the next: none in gridshot, the drill's random delay, else the difficulty's
/// gap.
fn wait_after(drill: &DrillDef, gap_s: f32, rng: &mut SplitMix) -> f32 {
    match (drill.kind, drill.delay_s) {
        (DrillKind::Grid, _) => 0.0,
        (_, Some(d)) => roll(rng, d),
        _ => gap_s,
    }
}

/// A spawn that found no spot tries again this much later (s).
const RETRY_S: f32 = 0.5;

/// To a tenth (the clock on the wire changes ten times a second at most).
fn round_tenth(s: f32) -> f32 {
    (s * 10.0).round() / 10.0
}

/// Every player's best score per setup ([`Setup::best_key`]) this session, on the host.
#[derive(Debug, Clone, Default)]
pub struct Bests(HashMap<(u64, String), i32>);

impl Bests {
    pub fn get(&self, player: u64, setup: &Setup) -> Option<i32> {
        self.0.get(&(player, setup.best_key())).copied()
    }

    /// A finished run's score: kept if it beats the best. The best after it.
    pub fn offer(&mut self, player: u64, setup: &Setup, score: i32) -> i32 {
        let best = self.0.entry((player, setup.best_key())).or_insert(score);
        *best = (*best).max(score);
        *best
    }
}

// ---------------------------------------------------------------------------------------------- the grenade yard

/// The grenade yard's dummies on the host: one per spot, the yard's armor, standing again `reset_s` after they go
/// down.
#[derive(Debug, Clone, Default)]
pub struct YardCore {
    pub dummies: Vec<Live>,
    t: f32,
    serial: u32,
}

impl YardCore {
    /// Put up every dummy fresh, wearing `armor` (the old ones go).
    pub fn setup(&mut self, st: &StationState, ctx: &StepCtx, armor: u8) -> Vec<RunEvent> {
        let mut out: Vec<RunEvent> = self.dummies.drain(..).map(|l| RunEvent::Removed(l.target.id)).collect();
        let AreaGeo::Yard { dummies, .. } = &ctx.geo.area else { return out };
        for &spot in dummies {
            self.serial = self.serial.wrapping_add(1);
            let base = Vec3::new(spot.x, (ctx.floor)(spot + Vec3::Y * 30.0), spot.z);
            let tough = Toughness::new(ctx.data, super::KillRule::Player, armor);
            let (shield, hp) = tough.left();
            let target = Target {
                id: super::target_id(st.index, self.serial),
                station: st.index,
                owner: None,
                shape: Shape::Body,
                base,
                yaw: ctx.geo.yaw_to_stand(base),
                across: ctx.geo.right,
                motion: Motion::Static,
                spawn_tick: ctx.tick,
                state: TargetState::Up,
                armor,
                cover: (0.0, 0.0),
                readout: Some(Readout { lines: Vec::new(), shield, hp, flags: 0 }),
            };
            out.push(RunEvent::Spawned(target.id));
            self.dummies.push(Live { target, tough, born_s: self.t, gone_s: None, cell: None });
        }
        out
    }

    /// One host tick: halo regen; a downed dummy stands again, fresh, after `reset_s`.
    pub fn step(&mut self, ctx: &StepCtx) -> Vec<RunEvent> {
        self.t += ctx.dt;
        let mut out = Vec::new();
        let reset = ctx.modes.yard.reset_s;
        for l in &mut self.dummies {
            l.tough.tick(ctx.dt);
            if l.gone_s.is_some_and(|g| self.t - g >= reset) {
                l.tough = Toughness::new(ctx.data, super::KillRule::Player, l.target.armor);
                l.gone_s = None;
                l.target.state = TargetState::Up;
                if let Some(r) = l.target.readout.as_mut() {
                    (r.shield, r.hp) = l.tough.left();
                }
                out.push(RunEvent::Changed(l.target.id));
            } else if l.gone_s.is_none()
                && let Some(r) = l.target.readout.as_mut()
            {
                // The halo's regen shows (to a whole point, so the wire is not busy with it).
                let (shield, _) = l.tough.left();
                if (shield - r.shield).abs() >= 1.0 {
                    r.shield = shield;
                    out.push(RunEvent::Changed(l.target.id));
                }
            }
        }
        out
    }

    /// Something hurt dummy `id` (`hurt` works it out on its [`Toughness`]): its readout gets the line; a dummy
    /// downed goes down. `None` for a dummy that is not up.
    pub fn hurt(
        &mut self,
        id: u64,
        tick: u32,
        source: Source,
        lines: u8,
        hurt: impl FnOnce(&mut Toughness) -> HitMark,
    ) -> Option<(HitMark, RunEvent)> {
        let t = self.t;
        let l = self.dummies.iter_mut().find(|l| l.target.id == id && l.target.state == TargetState::Up)?;
        let mark = hurt(&mut l.tough);
        let (shield, hp) = l.tough.left();
        if let Some(r) = l.target.readout.as_mut() {
            r.push(ReadoutLine { source, zone: mark.zone, shield: mark.shield, hp: mark.hp }, lines as usize);
            (r.shield, r.hp) = (shield, hp);
        }
        if mark.down {
            l.target.state = TargetState::Down { tick, head: mark.zone == Zone::Head };
            l.gone_s = Some(t);
        }
        Some((mark, RunEvent::Changed(id)))
    }

    /// A dummy's state flags (in smoke, in gas, burning, stunned): a change is an event.
    pub fn set_flags(&mut self, id: u64, flags: u8) -> Option<RunEvent> {
        let l = self.dummies.iter_mut().find(|l| l.target.id == id)?;
        let r = l.target.readout.as_mut()?;
        (r.flags != flags).then(|| {
            r.flags = flags;
            RunEvent::Changed(id)
        })
    }

    /// Every dummy fresh, its readout cleared.
    pub fn refresh(&mut self, st: &StationState, ctx: &StepCtx) -> Vec<RunEvent> {
        let armor = st.yard_armor;
        self.setup(st, ctx, armor)
    }
}

/// Whether a kind of station has drills (the yard has none).
pub fn has_drills(kind: StationKind) -> bool {
    kind != StationKind::GrenadeYard
}
