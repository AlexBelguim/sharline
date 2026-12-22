//! A bot's tactics (design/systems/AI_REWORK.md sections 2 and 5): a state machine of plans with commitment timers,
//! whose choices are scored. The gun hand ([`crate::bot::BotBrain::think`]) aims and pulls the trigger; this layer
//! owns the legs and decides what the fight is: stand and shoot, break for cover, peek, push, flank, fall back and
//! heal, search, or (out of a fight) patrol, pause, and go and look at a sound.
//!
//! - A plan runs until it ends, its commitment runs out, or an interrupt arrives (hurt on its health, its target down
//!   or out of sight, a grenade near, the plan impossible). Only then is the next one chosen, so a bot does not
//!   flicker between plans tick by tick.
//! - A choice scores every plan that is possible now (`bots.ron` `tactics.scores`), times the bot's personality
//!   (`personalities`), with a little seeded noise.
//! - Everything it walks is a path on the walk grid ([`super::nav::WalkGrid`]) when the map has one, else a straight
//!   line probed for walls and ledges.
//!
//! Engine-free; a pure function of its inputs and the bot's seed.

use super::legs::{self, Footwork, FootworkSpec, LegsSpec};
use super::nav::{CoverQuery, CoverSpot, WalkGrid};
use super::squad::{Role, SquadView};
use super::{aim_angles, between};
use crate::bot::Hit;
use crate::input::view_dir;
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use crate::throwable::ThrowKind;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// A bot's temperament (`bots.ron` `personalities`; dealt by `mix`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Persona {
    /// Fights from cover, falls back early, checks a sound slowly.
    #[default]
    Cautious,
    /// Pushes, flanks, goes to every sound.
    Aggressive,
    /// Walks quietly, waits in corners, lets you come to it.
    Rat,
}

impl Persona {
    pub const ALL: [Persona; 3] = [Persona::Cautious, Persona::Aggressive, Persona::Rat];
}

/// `bots.ron` `personalities.*`: what a temperament multiplies. 1 is neutral.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PersonaSpec {
    /// Standing and shooting; fighting from cover; closing in; going round; falling back.
    pub hold: f32,
    pub cover: f32,
    pub push: f32,
    pub flank: f32,
    pub retreat: f32,
    /// Going to a sound; watching toward it from where it is.
    pub investigate: f32,
    pub watch: f32,
    /// The chance a patrol leg is walked (silent) and not jogged.
    pub quiet: f32,
    /// How long it stops between legs and waits in cover.
    pub pause: f32,
    /// How readily it throws.
    pub throws: f32,
}

/// `bots.ron` `tactics.scores`: the base score of each choice and what raises it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Scores {
    /// Stand and shoot; times `stand_close` inside the skill's duel distance.
    pub stand: f32,
    pub stand_close: f32,
    /// Fight from cover; plus `cover_hurt` times the health lost, `cover_hit` when just hit on its health,
    /// `cover_reload` with a low magazine, `cover_shield` with a low shield. All of it falls with the walk to the
    /// cover: times `cover_far` at the full search radius.
    pub cover: f32,
    pub cover_far: f32,
    pub cover_hit: f32,
    pub cover_hurt: f32,
    pub cover_reload: f32,
    pub cover_shield: f32,
    /// Close in; times `push_weak` on a weakened target, `push_far` beyond the gun's range, plus `push_numbers` for
    /// each squadmate in the fight; times its own health.
    pub push: f32,
    pub push_weak: f32,
    pub push_far: f32,
    pub push_numbers: f32,
    /// Go round (the squad's flanker only).
    pub flank: f32,
    /// Fall back and heal, times how far its health is under `retreat_health`.
    pub retreat: f32,
    /// The target out of sight: hold the angle and wait.
    pub wait: f32,
    /// A sound: go and look (times `investigate_seen` when it is an enemy it has seen before); watch from here.
    pub investigate: f32,
    pub investigate_seen: f32,
    pub watch: f32,
}

/// `bots.ron` `tactics`: what every skill and personality shares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TacticsSpec {
    /// A patrol leg's length (m) and the stop at its end (s); the chance the stop is crouched (a rummage).
    pub patrol_m: (f32, f32),
    pub pause_s: (f32, f32),
    pub crouch_pause_chance: f32,
    /// Arrived within this of a goal (m); squadmates stop this far apart round the squad's goal (m).
    pub arrive_m: f32,
    pub spacing_m: f32,
    /// Walking, it looks this far along its path (m); every `glance_s` it looks `glance_deg` aside for
    /// `glance_hold_s`.
    pub lookahead_m: f32,
    pub glance_s: (f32, f32),
    pub glance_deg: f32,
    pub glance_hold_s: f32,
    /// A path to a moving goal is renewed no more often than this (s), once the goal moved `repath_goal_m`.
    pub repath_s: f32,
    pub repath_goal_m: f32,
    /// Less than `stuck_m` in `stuck_s`: stuck (a new path once, then the walk fails). A leg gives up after
    /// `leg_timeout_s`.
    pub stuck_s: f32,
    pub stuck_m: f32,
    pub leg_timeout_s: f32,
    /// A sound: it reacts after this long (s), goes to look when it is within `investigate_max_m`, walks (silent)
    /// the last `careful_m`, looks round for `look_s` there; or watches toward it for `watch_s`.
    pub notice_s: (f32, f32),
    pub investigate_max_m: f32,
    pub careful_m: f32,
    pub look_s: (f32, f32),
    pub watch_s: (f32, f32),
    /// Its target out of sight this long: the fight is no longer a shoot-out (s).
    pub lost_s: f32,
    /// A fight plan is kept at least this long (s) unless an interrupt ends it.
    pub commit_s: (f32, f32),
    /// A walk to cover longer than this is sprinted with the back turned (m); shorter, it backs in still shooting.
    pub sprint_m: f32,
    /// Cover: no further than this walk (m; falling back: `retreat_radius_m`), with this many sight rays, not within
    /// `cover_apart_m` of a squadmate's, not within `cover_min_threat_m` of the threat; a body's chest height
    /// standing and crouched (m).
    pub cover_radius_m: f32,
    pub retreat_radius_m: f32,
    pub cover_rays: u32,
    pub cover_apart_m: f32,
    pub cover_min_threat_m: f32,
    pub stand_h: f32,
    pub crouch_h: f32,
    /// A cover spot is hidden with `cover_margin_m` to spare either side; it is reached within `cover_arrive_m`; its
    /// peek is within `cover_peek_m` of it.
    pub cover_margin_m: f32,
    pub cover_arrive_m: f32,
    pub cover_peek_m: f32,
    /// In cover and its target sees it for this long (s): the spot is no cover.
    pub cover_exposed_s: f32,
    /// In cover it waits this long (s), peeks for `peek_s`, and after `peeks` peeks from one spot finds another. A
    /// peek that shows nobody for `peek_blind_s` ends.
    pub cover_wait_s: (f32, f32),
    pub peek_s: (f32, f32),
    pub peek_blind_s: f32,
    pub peeks: (u32, u32),
    /// Holding an angle on a lost target (s).
    pub hold_angle_s: (f32, f32),
    /// A push stops sprinting this close to where the target was (m).
    pub push_stop_m: f32,
    /// A flank goes round at this distance from the target (m); a target closer than `flank_min_m` is not flanked.
    pub flank_m: (f32, f32),
    pub flank_min_m: f32,
    /// A search lasts this long (s), checks up to `search_spots` hiding places within `search_radius_m` of where the
    /// target was last seen.
    pub search_s: (f32, f32),
    pub search_spots: u32,
    pub search_radius_m: f32,
    /// Under this share of its health it may fall back; under `heal_health` it heals when it is safe; under
    /// `shield_low` of its shield it takes a vial if it has one; under `reload_frac` of a magazine it reloads in cover.
    pub retreat_health: f32,
    pub heal_health: f32,
    pub shield_low: f32,
    pub reload_frac: f32,
    /// Panic: hurt within this distance (m) it may backpedal spraying for this long (s) (the skill's chance).
    pub panic_m: f32,
    pub panic_s: (f32, f32),
    /// A grenade within `dodge_m`: it runs for `dodge_s`.
    pub dodge_m: f32,
    pub dodge_s: f32,
    /// A throw at a target in cover: between these distances (m), once the target has been out of sight between
    /// these times (s), no more often than `throw_cooldown_s`; the view needs `throw_aim_s` to come up.
    pub throw_m: (f32, f32),
    pub throw_after_s: (f32, f32),
    pub throw_cooldown_s: (f32, f32),
    pub throw_aim_s: f32,
    /// "Contact!" only after this long without one (s).
    pub spot_quiet_s: f32,
    /// How much chance is in a choice: each score times 1 +- this.
    pub noise: f32,
    pub scores: Scores,
}

/// `bots.ron` `skills.*.tactics`: what a BOT SKILL changes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SkillTactics {
    /// Hurt close in: the chance it panics (backpedals, sprays).
    pub panic_chance: f32,
    /// Hurt on its health: the chance it reacts with its legs at all (else it stands and shoots back).
    pub react_chance: f32,
    /// A search checks the hiding places in the wrong order at this chance.
    pub wrong_side_chance: f32,
    /// The chance it throws when a throw is possible.
    pub throw_chance: f32,
    /// Its reaction to a sound, times this.
    pub notice_mult: f32,
}

fn chance(x: f32) -> bool {
    (0.0..=1.0).contains(&x)
}

fn span((lo, hi): (f32, f32)) -> bool {
    lo.is_finite() && hi.is_finite() && lo >= 0.0 && lo <= hi
}

impl PersonaSpec {
    pub fn validate(&self) -> Result<(), String> {
        let all = [
            self.hold,
            self.cover,
            self.push,
            self.flank,
            self.retreat,
            self.investigate,
            self.watch,
            self.pause,
            self.throws,
        ];
        if all.iter().all(|x| x.is_finite() && *x >= 0.0 && *x <= 10.0) && chance(self.quiet) {
            Ok(())
        } else {
            Err("personalities: every weight 0 to 10, quiet a chance".into())
        }
    }
}

impl SkillTactics {
    pub fn validate(&self) -> Result<(), String> {
        let c = [self.panic_chance, self.react_chance, self.wrong_side_chance, self.throw_chance];
        if c.iter().all(|x| chance(*x)) && self.notice_mult.is_finite() && self.notice_mult > 0.0 {
            Ok(())
        } else {
            Err("skill tactics: chances 0 to 1, notice_mult above 0".into())
        }
    }
}

impl TacticsSpec {
    pub fn validate(&self) -> Result<(), String> {
        let spans = [
            self.patrol_m,
            self.pause_s,
            self.glance_s,
            self.notice_s,
            self.look_s,
            self.watch_s,
            self.commit_s,
            self.cover_wait_s,
            self.peek_s,
            self.hold_angle_s,
            self.flank_m,
            self.search_s,
            self.panic_s,
            self.throw_m,
            self.throw_after_s,
            self.throw_cooldown_s,
        ];
        if !spans.iter().all(|s| span(*s)) || self.peeks.0 > self.peeks.1 || self.peeks.0 == 0 {
            return Err("tactics: each (min, max) finite with 0 <= min <= max; peeks at least 1".into());
        }
        let pos = [
            self.patrol_m.0,
            self.arrive_m,
            self.spacing_m,
            self.lookahead_m,
            self.glance_s.0,
            self.repath_s,
            self.repath_goal_m,
            self.stuck_s,
            self.stuck_m,
            self.leg_timeout_s,
            self.investigate_max_m,
            self.lost_s,
            self.commit_s.0,
            self.cover_radius_m,
            self.retreat_radius_m,
            self.stand_h,
            self.crouch_h,
            self.peek_s.0,
            self.peek_blind_s,
            self.search_s.0,
            self.search_radius_m,
            self.dodge_m,
            self.dodge_s,
            self.throw_aim_s,
            self.cover_arrive_m,
            self.cover_peek_m,
            self.cover_exposed_s,
            self.flank_min_m,
        ];
        if !pos.iter().all(|x| x.is_finite() && *x > 0.0) {
            return Err("tactics: distances and times above 0".into());
        }
        let shares = [
            self.crouch_pause_chance,
            self.retreat_health,
            self.heal_health,
            self.shield_low,
            self.reload_frac,
            self.noise,
        ];
        let margin = self.cover_margin_m.is_finite() && self.cover_margin_m >= 0.0;
        if !shares.iter().all(|x| chance(*x)) || self.crouch_h >= self.stand_h || self.cover_rays == 0 || !margin {
            return Err("tactics: chances and shares 0 to 1, crouch_h under stand_h, cover_rays above 0".into());
        }
        let s = &self.scores;
        let scores = [
            s.stand,
            s.stand_close,
            s.cover,
            s.cover_far,
            s.cover_hit,
            s.cover_hurt,
            s.cover_reload,
            s.cover_shield,
            s.push,
            s.push_weak,
            s.push_far,
            s.push_numbers,
            s.flank,
            s.retreat,
            s.wait,
            s.investigate,
            s.investigate_seen,
            s.watch,
        ];
        if !scores.iter().all(|x| x.is_finite() && *x >= 0.0) {
            return Err("tactics.scores: every score finite and 0 or more".into());
        }
        Ok(())
    }
}

/// What a bot says (`bots.ron` `callouts`: the lines; the squad lets one voice speak at a time).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CalloutKind {
    /// It sees an enemy.
    Spotted,
    /// It heard something and goes to look.
    Heard,
    Reloading,
    /// Hurt, going to cover.
    Hurt,
    Pushing,
    Flanking,
    /// A grenade landed near.
    Grenade,
    /// It throws one.
    Throwing,
    /// It lost its target.
    Lost,
    /// Its target is down.
    Down,
    Healing,
}

impl CalloutKind {
    pub const ALL: [CalloutKind; 11] = [
        CalloutKind::Spotted,
        CalloutKind::Heard,
        CalloutKind::Reloading,
        CalloutKind::Hurt,
        CalloutKind::Pushing,
        CalloutKind::Flanking,
        CalloutKind::Grenade,
        CalloutKind::Throwing,
        CalloutKind::Lost,
        CalloutKind::Down,
        CalloutKind::Healing,
    ];

    /// Its number on the wire.
    pub fn index(self) -> u8 {
        Self::ALL.iter().position(|k| *k == self).unwrap_or(0) as u8
    }

    pub fn from_index(i: u8) -> Option<Self> {
        Self::ALL.get(i as usize).copied()
    }
}

/// How it moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pace {
    /// Silent.
    Walk,
    #[default]
    Jog,
    Sprint,
}

/// What it is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Plan {
    /// Nothing of its own (the host may walk it).
    Idle,
    /// Walking a leg to `to`.
    Patrol { to: Vec3, quiet: bool, since: f32 },
    /// A stop: looking round (crouched: a rummage).
    Pause { until: f32, crouch: bool },
    /// Going to look at `at` (from `from_s` on: first it turns to it).
    Investigate { at: Vec3, from_s: f32, stamp: f32 },
    /// Watching toward `at` from where it is.
    Watch { at: Vec3, until: f32 },
    /// Checking hiding places for a lost target.
    Search { until: f32 },
    /// Standing (or strafing in bursts, close in) and shooting.
    Stand,
    /// On the way to its cover.
    ToCover { sprint: bool, heal: bool },
    /// In cover until `until`.
    InCover { until: f32, exposed_s: f32 },
    /// Out of cover, shooting, until `until`.
    Peek { until: f32, blind_s: f32 },
    /// Closing on where its target was.
    Push,
    /// Going round by `via`.
    Flank { via: Vec3 },
    /// Holding an angle on where its target went.
    HoldAngle { until: f32 },
    /// Backpedalling and spraying.
    Panic { until: f32 },
    /// Running from a grenade at `from`.
    Dodge { from: Vec3, until: f32 },
}

impl Plan {
    /// A plan of a fight.
    pub fn fight(&self) -> bool {
        matches!(
            self,
            Plan::Stand
                | Plan::ToCover { .. }
                | Plan::InCover { .. }
                | Plan::Peek { .. }
                | Plan::Push
                | Plan::Flank { .. }
                | Plan::HoldAngle { .. }
                | Plan::Panic { .. }
        )
    }

    /// A short name (the bench and debug views).
    pub fn label(&self) -> &'static str {
        match self {
            Plan::Idle => "idle",
            Plan::Patrol { .. } => "patrol",
            Plan::Pause { .. } => "pause",
            Plan::Investigate { .. } => "investigate",
            Plan::Watch { .. } => "watch",
            Plan::Search { .. } => "search",
            Plan::Stand => "stand",
            Plan::ToCover { .. } => "to_cover",
            Plan::InCover { .. } => "in_cover",
            Plan::Peek { .. } => "peek",
            Plan::Push => "push",
            Plan::Flank { .. } => "flank",
            Plan::HoldAngle { .. } => "hold_angle",
            Plan::Panic { .. } => "panic",
            Plan::Dodge { .. } => "dodge",
        }
    }
}

/// The enemy it sees and fights this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub id: u64,
    /// Its chest.
    pub at: Vec3,
    pub vel: Vec3,
}

/// Something it cannot see: a sound, a squadmate's call, where an enemy was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lead {
    pub id: u64,
    pub at: Vec3,
    /// When it was seen or heard last (the bot's clock).
    pub stamp: f32,
    /// It has seen this enemy.
    pub seen_before: bool,
}

/// What it carries that the tactics use (the host reads it off the loadout: [`crate::bot::kit_of`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Kit {
    /// The `use_item` and `use_zone` that heal its health now, and that refills its shield (`None`: nothing left,
    /// or nothing to mend).
    pub heal: Option<(u8, u8)>,
    pub cell: Option<(u8, u8)>,
    /// A throwable for a target in cover.
    pub throwable: Option<ThrowKind>,
}

/// This tick's facts.
pub struct Ctx<'a> {
    pub t: &'a TacticsSpec,
    pub sk: &'a SkillTactics,
    pub p: &'a PersonaSpec,
    pub legs: &'a LegsSpec,
    pub foot: &'a FootworkSpec,
    pub now: f32,
    pub dt: f32,
    pub eye: Vec3,
    pub feet: Vec3,
    pub half: Vec3,
    pub world: &'a CollisionWorld,
    pub nav: Option<&'a WalkGrid>,
    /// It walks itself out of a fight (off: the host does, as in the battle royale).
    pub roam: bool,
    pub seen: Option<Seen>,
    /// It is shooting at where its target was (through cover).
    pub suppress: bool,
    pub lead: Option<Lead>,
    pub hit: Option<Hit>,
    /// Its target went down.
    pub dropped: bool,
    /// Shares of its health and shield left (0 to 1).
    pub health: f32,
    pub shield: f32,
    pub mag_frac: f32,
    pub can_reload: bool,
    pub gun_ready: bool,
    pub engage_m: f32,
    pub keep_m: f32,
    pub kit: Kit,
    pub using_item: bool,
    /// A grenade about to go off near it.
    pub danger: Option<Vec3>,
    /// Its target looks weak (its shield broke, it is hurt).
    pub weak: bool,
    pub squad: Option<&'a SquadView>,
    /// The mode's place to be (FRONTLINE's post) and how close.
    pub goal: Option<(Vec3, f32)>,
    /// A door within reach (stuck at it, the bot presses F).
    pub door_near: bool,
}

/// This tick's orders.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Orders {
    /// The way to walk (across, unit, or zero).
    pub dir: Vec3,
    pub pace: Pace,
    pub crouch: bool,
    /// Out of a shoot-out, the point to look at (`None`: the brain's own looking round).
    pub gaze: Option<Vec3>,
    /// It turns its back on its target (a sprint): the gun hand lets go until this ends.
    pub break_off: bool,
    /// No trigger this tick.
    pub hold_fire: bool,
    /// The trigger stays down while it can shoot (panic).
    pub spray: bool,
    pub reload: bool,
    /// `use_item`, `use_zone`.
    pub use_item: Option<(u8, u8)>,
    pub throw: Option<ThrowKind>,
    pub say: Option<CalloutKind>,
    /// The tactics own the legs this tick (the host's own walking waits).
    pub owns_legs: bool,
    /// Press F (a door in the way).
    pub interact: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Foe {
    id: u64,
    at: Vec3,
    vel: Vec3,
    seen_at: f32,
}

#[derive(Debug, Clone, Default)]
struct Route {
    goal: Vec3,
    pts: Vec<Vec3>,
    i: usize,
    made_at: f32,
    /// No path on the grid: a straight walk, probed.
    blind: bool,
    mark_at: f32,
    mark: Vec3,
    fails: u8,
    renew: bool,
}

enum Go {
    Moving(Vec3),
    Arrived,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Throwing {
    kind: ThrowKind,
    at: Vec3,
    /// When the pick is pressed, and when the view lets go.
    press_at: f32,
    until: f32,
    pressed: bool,
}

/// One bot's tactics between ticks.
#[derive(Debug, Clone)]
pub struct Tactics {
    pub plan: Plan,
    pub persona: Persona,
    /// When the plan began, and until when it is kept.
    pub since: f32,
    pub commit_until: f32,
    foe: Option<Foe>,
    last_foe_at: f32,
    /// Where the last hit came from, while it has nobody to fight.
    threat: Option<Vec3>,
    route: Route,
    cover: Option<CoverSpot>,
    /// Covers that turned out to be none in this fight (seen or hit there).
    bad: Vec<Vec3>,
    peeks: u32,
    peeks_max: u32,
    spots: Vec<Vec3>,
    spot_i: usize,
    lead_stamp: f32,
    glance_at: f32,
    glance_until: f32,
    glance_side: f32,
    throw_ready_at: f32,
    throwing: Option<Throwing>,
    healing: bool,
    said_reload: bool,
    /// Its walk got stuck this tick.
    bumped: bool,
    rng: SplitMix,
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    flat(a - b).length()
}

impl Tactics {
    pub fn new(seed: u64, persona: Persona) -> Self {
        Self {
            plan: Plan::Idle,
            persona,
            since: 0.0,
            commit_until: 0.0,
            foe: None,
            last_foe_at: f32::NEG_INFINITY,
            threat: None,
            route: Route::default(),
            cover: None,
            bad: Vec::new(),
            peeks: 0,
            peeks_max: 2,
            spots: Vec::new(),
            spot_i: 0,
            lead_stamp: f32::NEG_INFINITY,
            glance_at: 0.0,
            glance_until: 0.0,
            glance_side: 1.0,
            throw_ready_at: 0.0,
            throwing: None,
            healing: false,
            said_reload: false,
            bumped: false,
            rng: SplitMix::from_parts(&[seed, 0x5441_4354_4943_53]),
        }
    }

    /// Its target's id, if it has one.
    pub fn foe_id(&self) -> Option<u64> {
        self.foe.map(|f| f.id)
    }

    /// Where it believes its target is (its chest), if it has one.
    pub fn foe_at(&self) -> Option<Vec3> {
        self.foe.map(|f| f.at)
    }

    /// The cover it holds or heads for (squadmates keep off it).
    pub fn cover_at(&self) -> Option<Vec3> {
        match self.plan {
            Plan::ToCover { .. } | Plan::InCover { .. } | Plan::Peek { .. } => self.cover.map(|c| c.pos),
            _ => None,
        }
    }

    /// It reached the end of a patrol leg (the squad picks the next when enough have).
    pub fn arrived(&self) -> bool {
        matches!(self.plan, Plan::Pause { .. } | Plan::Idle)
    }

    fn set(&mut self, c: &Ctx, plan: Plan) {
        self.plan = plan;
        self.since = c.now;
        self.commit_until = c.now + between(&mut self.rng, c.t.commit_s);
        self.route.pts.clear();
        self.route.fails = 0;
    }

    fn noisy(&mut self, c: &Ctx, score: f32) -> f32 {
        score * (1.0 + c.t.noise * self.rng.next_signed())
    }

    /// One tick.
    pub fn step(&mut self, c: &Ctx, foot: &mut Footwork, sight: &mut dyn FnMut(Vec3, Vec3) -> bool) -> Orders {
        let mut o = Orders::default();
        // Its target.
        if let Some(s) = c.seen {
            if c.now - self.last_foe_at > c.t.spot_quiet_s {
                o.say = Some(CalloutKind::Spotted);
            }
            self.foe = Some(Foe { id: s.id, at: s.at, vel: s.vel, seen_at: c.now });
            self.last_foe_at = c.now;
            self.threat = None;
        }
        if c.dropped {
            o.say = Some(CalloutKind::Down);
            self.foe = None;
            self.threat = None;
            if self.plan.fight() {
                self.after_fight(c);
            }
        }
        // In a fight nothing heard is news afterwards.
        if self.plan.fight() {
            self.lead_stamp = c.now;
        }
        // Interrupts: a grenade, a hit on its health.
        if let Some(from) = c.danger
            && !matches!(self.plan, Plan::Dodge { .. })
        {
            self.set(c, Plan::Dodge { from, until: c.now + c.t.dodge_s });
            self.throwing = None;
            o.say = Some(CalloutKind::Grenade);
        }
        if let Some(h) = c.hit
            && h.health
        {
            self.on_hurt(c, h, sight, &mut o);
        }
        // A fight begins, or a sound.
        if !self.plan.fight() && !matches!(self.plan, Plan::Dodge { .. }) {
            if c.seen.is_some() || c.suppress {
                self.choose_fight(c, sight, false, &mut o);
            } else if let Some(l) = c.lead
                && l.stamp > self.lead_stamp + 0.25
            {
                self.on_lead(c, l, &mut o);
            }
        }
        self.run(c, foot, sight, &mut o);
        self.hands(c, &mut o);
        o.interact = std::mem::take(&mut self.bumped) && c.door_near;
        o
    }

    /// A hit on its health: panic, or think again about the fight (to cover, most of the time).
    fn on_hurt(&mut self, c: &Ctx, h: Hit, sight: &mut dyn FnMut(Vec3, Vec3) -> bool, o: &mut Orders) {
        let from = h.from.map(|(_, at)| at).or(self.foe.map(|f| f.at));
        if self.foe.is_none() {
            self.threat = from.or(self.threat);
        }
        if c.health < c.t.heal_health {
            o.say = Some(CalloutKind::Hurt);
        }
        // Already getting out of it.
        if matches!(self.plan, Plan::ToCover { .. } | Plan::Dodge { .. } | Plan::Panic { .. }) {
            return;
        }
        if let Plan::InCover { .. } = self.plan {
            // Hit in cover: the cover is no good. Another one.
            self.drop_cover();
        }
        if self.rng.next_f32() >= c.sk.react_chance {
            return;
        }
        let near = from.is_some_and(|f| f.distance(c.eye) <= c.t.panic_m);
        if near && self.rng.next_f32() < c.sk.panic_chance {
            let until = c.now + between(&mut self.rng, c.t.panic_s);
            self.set(c, Plan::Panic { until });
            return;
        }
        self.choose_fight(c, sight, true, o);
    }

    /// Its cover was none: it is not chosen again in this fight.
    fn drop_cover(&mut self) {
        if let Some(k) = self.cover.take() {
            if self.bad.len() >= 4 {
                self.bad.remove(0);
            }
            self.bad.push(k.pos);
        }
    }

    /// Where the danger is: its target, else where the last hit came from.
    fn danger_at(&self) -> Option<Vec3> {
        self.foe.map(|f| f.at).or(self.threat)
    }

    fn find_cover(
        &mut self,
        c: &Ctx,
        threat: Vec3,
        radius: f32,
        avoid: Option<Vec3>,
        sight: &mut dyn FnMut(Vec3, Vec3) -> bool,
    ) -> Option<CoverSpot> {
        let Some(nav) = c.nav else {
            return legs::find_cover(c.legs, c.world, c.feet, c.half, threat, &mut self.rng).map(|pos| CoverSpot {
                pos,
                low: false,
                peek: None,
                walk_m: flat_dist(pos, c.feet),
            });
        };
        let mut taken: Vec<Vec3> =
            c.squad.map(|s| s.mates.iter().filter_map(|m| m.cover).collect()).unwrap_or_default();
        taken.extend(avoid);
        taken.extend(self.bad.iter().copied());
        nav.find_cover(
            &CoverQuery {
                from: c.feet,
                threat: threat + Vec3::Y * 0.3,
                radius_m: radius,
                max_rays: c.t.cover_rays,
                stand_h: c.t.stand_h,
                crouch_h: c.t.crouch_h,
                taken: &taken,
                apart_m: c.t.cover_apart_m,
                min_threat_m: c.t.cover_min_threat_m,
                margin_m: c.t.cover_margin_m,
                peek_m: c.t.cover_peek_m,
            },
            sight,
        )
    }

    /// Choose how to fight: stand, cover, push, flank, fall back. `hurt`: just hit on its health.
    fn choose_fight(&mut self, c: &Ctx, sight: &mut dyn FnMut(Vec3, Vec3) -> bool, hurt: bool, o: &mut Orders) {
        let Some(threat) = self.danger_at() else {
            // Hit from nowhere it knows: stand and look (the senses turn it toward the shot).
            if !self.plan.fight() {
                self.set(c, Plan::Stand);
            }
            return;
        };
        let (s, p) = (&c.t.scores, c.p);
        let dist = threat.distance(c.eye);
        let lost = 1.0 - c.health;
        let falling_back = c.health < c.t.retreat_health;
        let radius = if falling_back { c.t.retreat_radius_m } else { c.t.cover_radius_m };
        let avoid = self.cover.filter(|_| self.peeks >= self.peeks_max).map(|k| k.pos);
        let cover = self.find_cover(c, threat, radius, avoid, sight);
        let mates = c.squad.map_or(0, |q| q.mates.iter().filter(|m| m.fighting).count()) as f32;

        let stand = s.stand * p.hold * if dist <= c.foot.duel_m { s.stand_close } else { 1.0 };
        let mut in_cover = 0.0;
        if let Some(k) = &cover {
            // A long walk to cover is worth less than cover at hand: in the open it fights where it stands.
            let far = (k.walk_m / radius.max(1.0)).clamp(0.0, 1.0);
            let near = 1.0 - (1.0 - s.cover_far) * far;
            in_cover = near
                * (s.cover * p.cover
                    + s.cover_hurt * lost * p.cover
                    + if hurt { s.cover_hit } else { 0.0 }
                    + if c.mag_frac < c.t.reload_frac { s.cover_reload } else { 0.0 }
                    + if c.shield < c.t.shield_low && c.kit.cell.is_some() { s.cover_shield } else { 0.0 });
            if falling_back {
                in_cover += s.retreat * p.retreat * (1.0 - c.health / c.t.retreat_health.max(0.01));
            }
        }
        let mut push = s.push * p.push * c.health.max(0.1);
        if c.weak {
            push *= s.push_weak;
        }
        if dist > c.engage_m {
            push *= s.push_far;
        }
        push += s.push_numbers * mates * p.push;
        // Nobody to close on (shot from somewhere it has not seen), or no grid to walk and the target in range.
        if self.foe.is_none() || (c.nav.is_none() && dist <= c.engage_m) {
            push = 0.0;
        }
        let role = c.squad.map_or(Role::Free, |q| q.role);
        let via = (role == Role::Flank && c.seen.is_none()).then(|| self.flank_point(c, threat)).flatten();
        let flank = if via.is_some() { s.flank * p.flank } else { 0.0 };

        let scored = [
            (self.noisy(c, stand), 0),
            (self.noisy(c, in_cover), 1),
            (self.noisy(c, push), 2),
            (self.noisy(c, flank), 3),
        ];
        let best = scored.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |b| b.1);
        match best {
            1 => {
                let spot = cover.expect("scored with cover");
                let sprint = spot.walk_m > c.t.sprint_m || c.seen.is_none();
                self.cover = Some(spot);
                self.peeks = 0;
                let (lo, hi) = c.t.peeks;
                self.peeks_max = lo + (self.rng.next_f32() * (hi - lo + 1) as f32) as u32;
                self.set(c, Plan::ToCover { sprint, heal: falling_back });
            }
            2 => {
                self.set(c, Plan::Push);
                o.say = o.say.or(Some(CalloutKind::Pushing));
            }
            3 => {
                self.set(c, Plan::Flank { via: via.expect("scored with a way round") });
                o.say = o.say.or(Some(CalloutKind::Flanking));
            }
            _ => self.set(c, Plan::Stand),
        }
    }

    /// A point to the side of `threat`, on the grid, hidden from it if one is found.
    fn flank_point(&mut self, c: &Ctx, threat: Vec3) -> Option<Vec3> {
        let nav = c.nav?;
        let to = flat(threat - c.feet);
        let d = to.length();
        if d < c.t.flank_min_m {
            return None;
        }
        let fwd = to / d;
        let side = Vec3::new(-fwd.z, 0.0, fwd.x) * if self.rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
        let r = between(&mut self.rng, c.t.flank_m);
        for sign in [1.0, -1.0] {
            let p = threat - Vec3::Y * c.t.stand_h + side * sign * r;
            if let Some(cell) = nav.cell_at(p, 4) {
                return Some(nav.point(cell));
            }
        }
        None
    }

    /// Its target is out of sight for good: go after it, hold the angle, or mend.
    fn on_lost(&mut self, c: &Ctx, o: &mut Orders) {
        let (s, p) = (&c.t.scores, c.p);
        let mut push = s.push * p.push * c.health.max(0.1);
        if c.weak {
            push *= s.push_weak;
        }
        if c.nav.is_none() {
            push = 0.0;
        }
        let wait = s.wait * p.watch;
        if self.noisy(c, push) >= self.noisy(c, wait) {
            self.set(c, Plan::Push);
            o.say = o.say.or(Some(CalloutKind::Pushing));
        } else {
            let until = c.now + between(&mut self.rng, c.t.hold_angle_s) * p.pause;
            self.set(c, Plan::HoldAngle { until });
        }
    }

    /// The fight is over (its target down): back to the calm, by way of a look round.
    fn after_fight(&mut self, c: &Ctx) {
        self.foe = None;
        self.threat = None;
        self.cover = None;
        self.bad.clear();
        self.throwing = None;
        self.lead_stamp = c.now;
        let until = c.now + between(&mut self.rng, c.t.look_s);
        self.set(c, Plan::Pause { until, crouch: false });
    }

    /// Something heard (or a squadmate's call): go and look, watch from here, or carry on.
    fn on_lead(&mut self, c: &Ctx, l: Lead, o: &mut Orders) {
        self.lead_stamp = l.stamp;
        if let Plan::Investigate { at, from_s, .. } = self.plan {
            // The same business, a newer fix: follow it.
            if flat_dist(at, l.at) > c.t.repath_goal_m {
                self.plan = Plan::Investigate { at: l.at, from_s, stamp: l.stamp };
            }
            return;
        }
        if let Plan::Watch { until, .. } = self.plan {
            self.plan = Plan::Watch { at: l.at, until };
            return;
        }
        if matches!(self.plan, Plan::Search { .. }) {
            self.set(c, Plan::Investigate { at: l.at, from_s: c.now, stamp: l.stamp });
            return;
        }
        if !c.roam || flat_dist(l.at, c.feet) > c.t.investigate_max_m {
            return;
        }
        let (s, p) = (&c.t.scores, c.p);
        let go = s.investigate * p.investigate * if l.seen_before { s.investigate_seen } else { 1.0 };
        let watch = s.watch * p.watch;
        let wait = between(&mut self.rng, c.t.notice_s) * c.sk.notice_mult;
        if self.noisy(c, go) >= self.noisy(c, watch) {
            self.set(c, Plan::Investigate { at: l.at, from_s: c.now + wait, stamp: l.stamp });
            o.say = o.say.or(Some(CalloutKind::Heard));
        } else {
            let until = c.now + wait + between(&mut self.rng, c.t.watch_s) * p.pause;
            self.set(c, Plan::Watch { at: l.at, until });
        }
    }

    /// Walk toward `goal` along a path. `Arrived` within `arrive_m`.
    fn go(&mut self, c: &Ctx, goal: Vec3, arrive_m: f32) -> Go {
        if flat_dist(goal, c.feet) <= arrive_m && (goal.y - c.feet.y).abs() < 2.0 {
            return Go::Arrived;
        }
        let r = &mut self.route;
        let moved = flat_dist(r.goal, goal) > c.t.repath_goal_m && c.now - r.made_at >= c.t.repath_s;
        if r.pts.is_empty() || moved || r.renew {
            r.goal = goal;
            r.made_at = c.now;
            r.i = 0;
            r.renew = false;
            r.blind = false;
            r.pts = c.nav.and_then(|n| n.path(c.feet, goal)).unwrap_or_default();
            if r.pts.is_empty() {
                if c.nav.is_some() && r.fails > 0 {
                    return Go::Failed;
                }
                r.pts = vec![goal];
                r.blind = true;
            }
            r.mark_at = c.now;
            r.mark = c.feet;
        }
        // A waypoint is passed within 0.4 m; the last one is reached as closely as the goal asks.
        while let Some(wp) = r.pts.get(r.i) {
            let within = if r.i + 1 < r.pts.len() { 0.4 } else { arrive_m.min(0.4) };
            if flat_dist(*wp, c.feet) >= within {
                break;
            }
            r.i += 1;
        }
        let Some(wp) = r.pts.get(r.i).copied() else {
            r.pts.clear();
            return Go::Arrived;
        };
        if c.now - r.mark_at > c.t.stuck_s {
            if flat_dist(c.feet, r.mark) < c.t.stuck_m {
                r.fails += 1;
                r.renew = true;
                self.bumped = true;
                if r.fails >= 2 {
                    r.pts.clear();
                    return Go::Failed;
                }
            }
            r.mark_at = c.now;
            r.mark = c.feet;
        }
        let dir = flat(wp - c.feet).normalize_or_zero();
        if dir == Vec3::ZERO || (r.blind && !legs::clear(c.legs, c.world, c.feet, c.half, dir)) {
            r.pts.clear();
            return Go::Failed;
        }
        Go::Moving(dir)
    }

    /// Where to look while walking a path: a little way along it, and now and then aside.
    fn look_ahead(&mut self, c: &Ctx, dir: Vec3) -> Vec3 {
        let r = &self.route;
        let mut at = r.pts.get(r.i).copied().unwrap_or(c.feet + dir * c.t.lookahead_m);
        // Close to a corner: look round it, at the next stretch.
        if flat_dist(at, c.feet) < c.t.lookahead_m * 0.5
            && let Some(next) = r.pts.get(r.i + 1)
        {
            at = *next;
        }
        let mut to = flat(at - c.feet).normalize_or_zero();
        if to == Vec3::ZERO {
            to = dir;
        }
        if c.now >= self.glance_at {
            self.glance_until = c.now + c.t.glance_hold_s;
            self.glance_at = c.now + between(&mut self.rng, c.t.glance_s);
            self.glance_side = if self.rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
        }
        if c.now < self.glance_until {
            let a = c.t.glance_deg.to_radians() * self.glance_side;
            let (sin, cos) = a.sin_cos();
            to = Vec3::new(to.x * cos - to.z * sin, 0.0, to.x * sin + to.z * cos);
        }
        c.eye + to * c.t.lookahead_m
    }

    fn walk(&mut self, _c: &Ctx, dir: Vec3, pace: Pace, o: &mut Orders) {
        o.dir = dir;
        o.pace = pace;
        o.owns_legs = true;
    }

    /// The next patrol leg: the squad's goal (spread round it), the mode's place, else a walk of its own.
    fn next_leg(&mut self, c: &Ctx) {
        if !c.roam {
            self.plan = Plan::Idle;
            return;
        }
        let quiet = self.rng.next_f32() < c.p.quiet;
        let own = |rng: &mut SplitMix| {
            c.nav.and_then(|n| n.random_near(c.feet, c.t.patrol_m.0, c.t.patrol_m.1, rng)).or_else(|| {
                // No grid: a short straight walk that is clear.
                let a0 = rng.next_f32() * std::f32::consts::TAU;
                (0..8).map(|k| a0 + k as f32 * std::f32::consts::FRAC_PI_4).find_map(|a| {
                    let dir = Vec3::new(a.cos(), 0.0, a.sin());
                    legs::clear(c.legs, c.world, c.feet, c.half, dir).then(|| c.feet + dir * c.t.patrol_m.0.min(6.0))
                })
            })
        };
        let to = match (c.goal, c.squad.and_then(|s| s.goal.map(|g| (g, s.slot)))) {
            (Some((g, _)), _) => Some(g),
            (None, Some((g, slot))) => {
                let a = slot as f32 * 2.4;
                Some(g + Vec3::new(a.cos(), 0.0, a.sin()) * c.t.spacing_m * (slot as f32).min(1.0))
            }
            (None, None) => own(&mut self.rng),
        };
        match to {
            Some(to) => {
                self.plan = Plan::Patrol { to, quiet, since: c.now };
                self.since = c.now;
                self.route.pts.clear();
                self.route.fails = 0;
            }
            None => self.plan = Plan::Idle,
        }
    }

    fn pause(&mut self, c: &Ctx) {
        let until = c.now + between(&mut self.rng, c.t.pause_s) * c.p.pause;
        let crouch = self.rng.next_f32() < c.t.crouch_pause_chance;
        self.plan = Plan::Pause { until, crouch };
        self.since = c.now;
    }

    /// Run the plan: the legs and where to look.
    fn run(&mut self, c: &Ctx, foot: &mut Footwork, sight: &mut dyn FnMut(Vec3, Vec3) -> bool, o: &mut Orders) {
        match self.plan {
            Plan::Idle => {
                if c.roam {
                    self.next_leg(c);
                }
            }
            Plan::Patrol { to, quiet, since } => {
                // The squad moved on, or the mode's place did.
                let squad_goal = c.goal.map(|g| g.0).or(c.squad.and_then(|s| s.goal));
                if let Some(g) = squad_goal
                    && flat_dist(g, to) > c.t.spacing_m * 2.0 + c.t.repath_goal_m
                {
                    self.next_leg(c);
                    return;
                }
                let arrive = c.goal.map_or(c.t.arrive_m, |g| g.1.max(c.t.arrive_m));
                match self.go(c, to, arrive) {
                    Go::Moving(dir) if c.now - since < c.t.leg_timeout_s => {
                        o.gaze = Some(self.look_ahead(c, dir));
                        self.walk(c, dir, if quiet { Pace::Walk } else { Pace::Jog }, o);
                    }
                    _ => self.pause(c),
                }
            }
            Plan::Pause { until, crouch } => {
                o.crouch = crouch;
                o.owns_legs = c.roam;
                if c.now >= until {
                    self.next_leg(c);
                }
            }
            Plan::Watch { at, until } => {
                o.gaze = Some(at);
                o.crouch = true;
                o.owns_legs = true;
                if c.now >= until {
                    self.next_leg(c);
                }
            }
            Plan::Investigate { at, from_s, stamp } => {
                o.owns_legs = true;
                o.gaze = Some(at);
                if c.now < from_s {
                    return;
                }
                let feet_at = at - Vec3::Y * c.t.stand_h;
                // There, or close with the spot in plain view: nothing here. Look round, then check where one could hide.
                let near = flat_dist(feet_at, c.feet);
                let in_view = near < c.t.careful_m && sight(c.eye, at);
                let timed_out = c.now - self.since > c.t.leg_timeout_s;
                let go = if in_view || timed_out { Go::Arrived } else { self.go(c, feet_at, c.t.arrive_m * 2.0) };
                match go {
                    Go::Moving(dir) => {
                        let pace = if near < c.t.careful_m { Pace::Walk } else { Pace::Jog };
                        // Close in it watches the spot; on the way, the path.
                        if near >= c.t.careful_m {
                            o.gaze = Some(self.look_ahead(c, dir));
                        }
                        self.walk(c, dir, pace, o);
                    }
                    Go::Arrived | Go::Failed => {
                        let _ = stamp;
                        self.begin_search(c, at, sight, o);
                    }
                }
            }
            Plan::Search { until } => {
                o.owns_legs = true;
                let Some(spot) = self.spots.get(self.spot_i).copied() else {
                    self.pause(c);
                    return;
                };
                if c.now >= until {
                    self.spots.clear();
                    self.pause(c);
                    return;
                }
                let look = spot + Vec3::Y * c.t.stand_h;
                o.gaze = Some(look);
                // A hiding place is checked once it is in plain view from near by.
                let seen = flat_dist(spot, c.feet) < c.t.careful_m * 0.5 && sight(c.eye, look);
                let go = if seen { Go::Arrived } else { self.go(c, spot, c.t.arrive_m) };
                match go {
                    Go::Moving(dir) => self.walk(c, dir, Pace::Walk, o),
                    Go::Arrived | Go::Failed => {
                        self.spot_i += 1;
                        self.route.pts.clear();
                        self.route.fails = 0;
                    }
                }
            }
            Plan::Stand => self.run_stand(c, foot, sight, o),
            Plan::ToCover { sprint, heal } => {
                let Some(spot) = self.cover else {
                    self.set(c, Plan::Stand);
                    return;
                };
                match self.go(c, spot.pos, c.t.cover_arrive_m) {
                    Go::Moving(dir) if c.now - self.since < c.t.leg_timeout_s => {
                        if sprint {
                            o.break_off = true;
                            o.hold_fire = true;
                            o.gaze = Some(c.eye + dir * c.t.lookahead_m);
                        } else {
                            o.gaze = self.danger_at();
                        }
                        self.walk(c, dir, if sprint { Pace::Sprint } else { Pace::Jog }, o);
                    }
                    Go::Failed => {
                        self.cover = None;
                        self.set(c, Plan::Stand);
                    }
                    _ => {
                        let mut wait = between(&mut self.rng, c.t.cover_wait_s) * c.p.pause;
                        if heal {
                            wait = wait.max(c.t.cover_wait_s.1);
                        }
                        self.plan = Plan::InCover { until: c.now + wait, exposed_s: 0.0 };
                        self.since = c.now;
                    }
                }
            }
            Plan::InCover { until, exposed_s } => {
                let Some(spot) = self.cover else {
                    self.set(c, Plan::Stand);
                    return;
                };
                o.owns_legs = true;
                o.crouch = spot.low;
                o.gaze = self.danger_at();
                // Seen here after all: this is no cover. Another, or fight from where it is.
                let exposed_s = if c.seen.is_some() { exposed_s + c.dt } else { 0.0 };
                if exposed_s > c.t.cover_exposed_s {
                    self.drop_cover();
                    self.choose_fight(c, sight, false, o);
                    return;
                }
                self.plan = Plan::InCover { until, exposed_s };
                // Mend and reload first.
                if self.mend(c, o) || c.now < until || !c.gun_ready {
                    return;
                }
                self.maybe_throw(c, o);
                if self.throwing.is_some() {
                    return;
                }
                let lost = self.foe.is_none_or(|f| c.now - f.seen_at > c.t.throw_after_s.1);
                if self.peeks >= self.peeks_max || (lost && self.foe.is_some()) {
                    // Enough from here: after it, or hold.
                    self.on_lost(c, o);
                } else if spot.peek.is_some() {
                    let until = c.now + between(&mut self.rng, c.t.peek_s);
                    self.plan = Plan::Peek { until, blind_s: 0.0 };
                    self.since = c.now;
                    self.route.pts.clear();
                } else if self.foe.is_some() {
                    self.on_lost(c, o);
                } else {
                    // Shot from somewhere it never saw, and nothing came: go and look.
                    let at = self.threat.unwrap_or(c.eye);
                    self.threat = None;
                    self.set(c, Plan::Investigate { at, from_s: c.now, stamp: c.now });
                }
            }
            Plan::Peek { until, blind_s } => {
                let Some(spot) = self.cover else {
                    self.set(c, Plan::Stand);
                    return;
                };
                o.owns_legs = true;
                o.gaze = self.danger_at();
                let out = spot.peek.unwrap_or(spot.pos);
                if let Go::Moving(dir) = self.go(c, out, 0.25) {
                    self.walk(c, dir, Pace::Jog, o);
                }
                let blind_s = if c.seen.is_some() || c.suppress { 0.0 } else { blind_s + c.dt };
                self.plan = Plan::Peek { until, blind_s };
                let dry = c.mag_frac <= 0.0;
                if c.now >= until || dry || blind_s > c.t.peek_blind_s {
                    self.peeks += 1;
                    if blind_s > c.t.peek_blind_s && self.foe.is_some() {
                        self.on_lost(c, o);
                    } else {
                        self.plan = Plan::ToCover { sprint: false, heal: false };
                        self.since = c.now;
                        self.route.pts.clear();
                    }
                }
            }
            Plan::Push => {
                let Some(f) = self.foe else {
                    self.after_fight(c);
                    return;
                };
                o.owns_legs = true;
                let dist = f.at.distance(c.eye);
                if c.seen.is_some() && (dist <= c.keep_m.max(c.foot.duel_m) || c.now >= self.commit_until) {
                    self.set(c, Plan::Stand);
                    return;
                }
                let feet_at = f.at - Vec3::Y * c.t.stand_h;
                match self.go(c, feet_at, c.t.arrive_m * 2.0) {
                    Go::Moving(dir) if c.now - self.since < c.t.leg_timeout_s => {
                        let sprint = c.seen.is_none() && flat_dist(feet_at, c.feet) > c.t.push_stop_m;
                        if sprint {
                            o.gaze = Some(c.eye + dir * c.t.lookahead_m);
                            o.hold_fire = true;
                        } else {
                            o.gaze = Some(f.at);
                        }
                        self.walk(c, dir, if sprint { Pace::Sprint } else { Pace::Jog }, o);
                    }
                    _ => {
                        if c.seen.is_some() {
                            self.set(c, Plan::Stand);
                        } else {
                            // Where it was, and it is not: look for it.
                            o.say = o.say.or(Some(CalloutKind::Lost));
                            self.begin_search(c, f.at, sight, o);
                        }
                    }
                }
            }
            Plan::Flank { via } => {
                o.owns_legs = true;
                if c.seen.is_some() && c.now >= self.commit_until {
                    self.set(c, Plan::Stand);
                    return;
                }
                match self.go(c, via, c.t.arrive_m * 2.0) {
                    Go::Moving(dir) if c.now - self.since < c.t.leg_timeout_s => {
                        let sprint = c.seen.is_none();
                        if sprint {
                            o.gaze = Some(c.eye + dir * c.t.lookahead_m);
                            o.hold_fire = true;
                        }
                        self.walk(c, dir, if sprint { Pace::Sprint } else { Pace::Jog }, o);
                    }
                    _ => self.set(c, Plan::Push),
                }
            }
            Plan::HoldAngle { until } => {
                o.owns_legs = true;
                o.gaze = self.danger_at();
                o.crouch = self.cover.is_some_and(|k| k.low && flat_dist(k.pos, c.feet) < 1.0);
                if c.seen.is_some() {
                    self.set(c, Plan::Stand);
                    return;
                }
                if self.mend(c, o) {
                    return;
                }
                self.maybe_throw(c, o);
                if c.now >= until && self.throwing.is_none() {
                    match self.foe {
                        Some(f) if c.roam => {
                            o.say = o.say.or(Some(CalloutKind::Lost));
                            self.begin_search(c, f.at, sight, o);
                        }
                        _ => self.after_fight(c),
                    }
                }
            }
            Plan::Panic { until } => {
                o.owns_legs = true;
                o.spray = true;
                if let Some(at) = self.danger_at() {
                    let away = flat(c.feet - at).normalize_or_zero();
                    if away != Vec3::ZERO && legs::clear(c.legs, c.world, c.feet, c.half, away) {
                        o.dir = away;
                    }
                }
                if c.now >= until {
                    self.choose_fight(c, sight, true, o);
                }
            }
            Plan::Dodge { from, until } => {
                o.owns_legs = true;
                o.hold_fire = true;
                o.break_off = true;
                let mut away = flat(c.feet - from).normalize_or_zero();
                if away == Vec3::ZERO {
                    away = flat(view_dir(self.rng.next_f32() * std::f32::consts::TAU, 0.0));
                }
                // Straight away from it; a wall in the way: along it, either side.
                let side = Vec3::new(-away.z, 0.0, away.x);
                let dir = [away, (away + side).normalize(), (away - side).normalize(), side, -side]
                    .into_iter()
                    .find(|d| legs::clear(c.legs, c.world, c.feet, c.half, *d));
                if let Some(dir) = dir {
                    o.gaze = Some(c.eye + dir * c.t.lookahead_m);
                    self.walk(c, dir, Pace::Sprint, o);
                }
                if c.now >= until {
                    if self.danger_at().is_some() {
                        self.choose_fight(c, sight, false, o);
                    } else {
                        self.pause(c);
                    }
                }
            }
        }
    }

    /// Standing and shooting; the footwork strafes in short bursts close in. When its target stays out of sight, or
    /// the commitment runs out, it chooses again.
    fn run_stand(&mut self, c: &Ctx, foot: &mut Footwork, sight: &mut dyn FnMut(Vec3, Vec3) -> bool, o: &mut Orders) {
        o.owns_legs = true;
        let shooting = c.seen.is_some() || c.suppress;
        match self.foe {
            Some(f) if shooting => {
                if let Some(l) = foot.step(c.legs, c.foot, c.world, c.feet, c.half, Some(f.at), c.keep_m, true, c.dt) {
                    o.dir = l.dir;
                    o.crouch = l.crouch;
                }
                if c.now >= self.commit_until {
                    self.choose_fight(c, sight, false, o);
                }
            }
            Some(f) => {
                o.gaze = Some(f.at);
                if c.now - f.seen_at > c.t.lost_s {
                    // A magazine to change or a wound to mend, and cover near: there first.
                    let needs = c.mag_frac < c.t.reload_frac || c.health < c.t.heal_health;
                    if needs && let Some(spot) = self.find_cover(c, f.at, c.t.cover_radius_m, None, sight) {
                        self.cover = Some(spot);
                        self.peeks = 0;
                        self.set(c, Plan::ToCover { sprint: spot.walk_m > c.t.sprint_m, heal: true });
                    } else {
                        self.on_lost(c, o);
                    }
                }
            }
            None => {
                o.gaze = self.threat;
                // Hit, and nobody shows: it waits a moment, then goes to look where it came from.
                if c.now >= self.commit_until {
                    match self.threat.take() {
                        Some(at) if c.roam => self.set(c, Plan::Investigate { at, from_s: c.now, stamp: c.now }),
                        _ => self.after_fight(c),
                    }
                }
            }
        }
    }

    /// The hiding places round `at` (where its target was), and the search of them.
    fn begin_search(&mut self, c: &Ctx, at: Vec3, sight: &mut dyn FnMut(Vec3, Vec3) -> bool, o: &mut Orders) {
        self.spots.clear();
        self.spot_i = 0;
        self.cover = None;
        self.bad.clear();
        if !c.roam {
            self.after_fight(c);
            return;
        }
        if let Some(nav) = c.nav {
            let from = at - Vec3::Y * c.t.stand_h;
            self.spots = nav.hiding_spots(
                from,
                c.eye,
                c.t.search_radius_m,
                c.t.search_spots as usize,
                c.t.cover_apart_m * 2.0,
                c.t.cover_rays,
                sight,
            );
            // The likeliest first: the way it was going. A bot that guesses wrong starts at the other end.
            let heading = self.foe.map(|f| flat(f.vel)).filter(|v| v.length() > 0.5);
            if let Some(h) = heading {
                let h = h.normalize();
                self.spots.sort_by(|a, b| flat(*b - from).dot(h).total_cmp(&flat(*a - from).dot(h)));
            }
            if self.rng.next_f32() < c.sk.wrong_side_chance {
                self.spots.reverse();
            }
        }
        self.foe = None;
        self.threat = None;
        self.lead_stamp = c.now;
        let _ = o;
        if self.spots.is_empty() {
            let until = c.now + between(&mut self.rng, c.t.look_s);
            self.plan = Plan::Pause { until, crouch: false };
            self.since = c.now;
            return;
        }
        let until = c.now + between(&mut self.rng, c.t.search_s);
        self.set(c, Plan::Search { until });
    }

    /// In a quiet moment of a fight: reload, heal, recharge. True while it is busy with one.
    fn mend(&mut self, c: &Ctx, o: &mut Orders) -> bool {
        if c.seen.is_some() {
            self.healing = false;
            return false;
        }
        if c.using_item {
            o.hold_fire = true;
            return true;
        }
        self.healing = false;
        if c.gun_ready && c.can_reload && c.mag_frac < c.t.reload_frac {
            o.reload = true;
            if !self.said_reload {
                self.said_reload = true;
                o.say = o.say.or(Some(CalloutKind::Reloading));
            }
            return true;
        }
        if !c.gun_ready {
            return true;
        }
        self.said_reload = false;
        let item = if c.health < c.t.heal_health { c.kit.heal } else { None }.or(if c.shield < c.t.shield_low {
            c.kit.cell
        } else {
            None
        });
        if let Some(item) = item {
            o.use_item = Some(item);
            o.hold_fire = true;
            self.healing = true;
            o.say = o.say.or(Some(CalloutKind::Healing));
            return true;
        }
        false
    }

    /// A throw at a target that sits in cover.
    fn maybe_throw(&mut self, c: &Ctx, o: &mut Orders) {
        if self.throwing.is_some() || c.now < self.throw_ready_at {
            return;
        }
        let (Some(kind), Some(f)) = (c.kit.throwable, self.foe) else { return };
        let gone = c.now - f.seen_at;
        let dist = f.at.distance(c.eye);
        if gone < c.t.throw_after_s.0 || gone > c.t.throw_after_s.1 || dist < c.t.throw_m.0 || dist > c.t.throw_m.1 {
            return;
        }
        // One roll per chance to throw, not one a tick.
        self.throw_ready_at = c.now + between(&mut self.rng, c.t.throw_cooldown_s);
        if self.rng.next_f32() >= (c.sk.throw_chance * c.p.throws).min(1.0) {
            return;
        }
        let at = f.at - Vec3::Y * c.t.stand_h;
        self.throwing = Some(Throwing {
            kind,
            at,
            press_at: c.now + c.t.throw_aim_s,
            until: c.now + c.t.throw_aim_s * 2.5,
            pressed: false,
        });
        o.say = o.say.or(Some(CalloutKind::Throwing));
    }

    /// What the hands do apart from the gun: a throw in progress keeps the view on its arc.
    fn hands(&mut self, c: &Ctx, o: &mut Orders) {
        let Some(mut th) = self.throwing else { return };
        if c.seen.is_some() && !th.pressed {
            self.throwing = None;
            return;
        }
        o.hold_fire = true;
        o.gaze = Some(th.at);
        if !th.pressed && c.now >= th.press_at {
            th.pressed = true;
            o.throw = Some(th.kind);
        }
        self.throwing = (c.now < th.until).then_some(th);
    }

    /// The point a throw in progress is for (the brain lifts the view onto the arc).
    pub fn throw_at(&self) -> Option<Vec3> {
        self.throwing.map(|t| t.at)
    }
}

/// The view yaw that looks from `from` toward `to`.
pub fn yaw_to(from: Vec3, to: Vec3) -> f32 {
    aim_angles(from, Vec3::new(to.x, from.y, to.z)).0
}
