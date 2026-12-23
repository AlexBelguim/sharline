//! The bot players' brain (DIRECTION_LOG 52, design/systems/ENEMIES.md part A, AI_TECH.md build step 1). It started as
//! a stationary test bot (user direction 2026-10-09) and now plays like a person: it sees in a cone and needs time to
//! spot you ([`crate::ai::senses`]), hears footsteps and gunfire, remembers where you were ([`crate::ai::memory`]),
//! aims with a human hand: a reaction, a flick that misses a little and settles, tracking that lags a strafing target,
//! partial recoil control, a flinch when hit ([`crate::ai::aim`]); it fires in bursts by distance and gun, shoots
//! through cover only at where it last saw you, and moves like a person in a fight ([`crate::ai::legs`]: mostly holds
//! and shoots, strafes in short uneven bursts in a close duel, breaks for cover when hurt and peeks back, leaves the spot
//! after a kill). The host's BOT SKILL
//! picks one of four blocks of numbers (`bots.ron` `skills`).
//!
//! Its gun is an ordinary [`WeaponState`] stepped by [`crate::player::step`], so fire rate, recoil, magazines and
//! reloads are the normal rules; it acts only through its [`InputFrame`]. The host drives one brain per bot
//! (`val_etf/src/bots.rs`) and turns its inputs into shots like anyone's. Numbers: `game/assets/data/bots.ron`.
//!
//! With a grenade launcher (the LAUNCHERS variant) it lobs instead ([`Lob`]): it aims at the target's feet, so a
//! miss still blasts them, and lifts its view to the launch angle that drops the grenade's arc there. It never fires
//! at a target closer than the grenade's arming distance (it would be a dud).

pub use crate::ai::{BotSkill, aim_angles, view_gap};

use crate::ai::aim::{Aim, AimSpec, Phase};
use crate::ai::legs::{Footwork, FootworkSpec, LegsOut, LegsSpec};
use crate::ai::memory::MemorySpec;
use crate::ai::mind::{Act, Situation, decide};
use crate::ai::nav::{NavSpec, WalkGrid};
use crate::ai::plan::{
    CalloutKind, Ctx, Kit, Lead, Pace, Persona, PersonaSpec, Seen, SkillTactics, Tactics, TacticsSpec,
};
use crate::ai::senses::{Eyes, HearingSpec, Perception, SenseCfg, SightSpec, SkillSenses};
use crate::ai::squad::{Report, SquadSpec, SquadView};
use crate::ai::{Body, CHEST, HEAD, Noise};
use crate::data::FireMode;
use crate::input::{Buttons, InputFrame, MAX_PITCH, view_dir};
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use crate::weapon::{Shot, WeaponSlot, WeaponState};
use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_4, TAU};

/// `bots.ron`: everything a bot does, in numbers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BotTuning {
    /// Callsign before the number ("BOT" makes "BOT 1").
    pub name: String,
    /// The furthest it engages with any gun (m).
    pub range_m: f32,
    /// How fast it turns its view out of a fight: toward a sound, where it walks, looking round (degrees per s).
    pub turn_deg_per_s: f32,
    /// It pulls the trigger once its view is this close to its aim point (degrees).
    pub fire_cone_deg: f32,
    /// Aim down sights while shooting (beyond `fire.hip_m`).
    pub ads: bool,
    /// The guns bots carry in turn (round 5): bot 1 the first, bot 2 the second, and so on (none: the default
    /// loadout's), each engaging no further than its own range.
    #[serde(default)]
    pub guns: Vec<BotGun>,
    /// The bodies bots wear in turn, `frames.ron` ids (hidden ones too: the harbour's dockers; none: the loadout's own
    /// frame). Looks and hitboxes only: a body here must have the baseline's health and speed, and no abilities.
    #[serde(default)]
    pub bodies: Vec<String>,
    /// How far it engages with its sidearm in hand (m; weapon slots round): it draws the sidearm when its main gun
    /// runs dry in a fight, and goes back to the main gun (to reload it) once the fight is over.
    #[serde(default = "sidearm_range")]
    pub sidearm_range_m: f32,
    /// BOT SKILL when the host has not picked one.
    #[serde(default)]
    pub default_skill: BotSkill,
    pub sight: SightSpec,
    pub hearing: HearingSpec,
    pub memory: MemorySpec,
    pub aim_point: AimPointSpec,
    pub fire: FireSpec,
    pub legs: LegsSpec,
    pub idle: IdleSpec,
    /// Out of a fight it tops up a magazine below this share.
    pub calm_reload_frac: f32,
    /// The walk grid bots path on (AI_REWORK 3).
    pub nav: NavSpec,
    /// The tactics every bot shares (AI_REWORK 5), the squads (6), and the temperaments (7) with how often each is
    /// dealt (`mix`: a weight per temperament).
    pub tactics: TacticsSpec,
    pub squads: SquadSpec,
    pub personalities: BTreeMap<Persona, PersonaSpec>,
    pub mix: Vec<(Persona, u32)>,
    /// What bots say (DIRECTION_LOG 52): the lines of each kind of callout.
    pub callouts: BTreeMap<CalloutKind, Vec<String>>,
    /// One block per BOT SKILL level.
    pub skills: BTreeMap<BotSkill, Skill>,
}

fn sidearm_range() -> f32 {
    25.0
}

/// A gun bots carry (`bots.ron` `guns`), with its default parts.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BotGun {
    /// A weapons.ron id.
    pub weapon: String,
    /// It shoots no further than this (m; the bot's `range_m` caps it): a shotgun only close in.
    pub range_m: f32,
    /// Its sidearm (a weapons.ron sidearm id; none: the default loadout's).
    #[serde(default)]
    pub sidearm: Option<String>,
}

/// One BOT SKILL level (`bots.ron` `skills`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Skill {
    pub senses: SkillSenses,
    pub aim: AimSpec,
    pub footwork: FootworkSpec,
    pub tactics: SkillTactics,
}

/// Where on a body it aims (`bots.ron` `aim_point`): the chest, raised toward the head by the skill's `head_bias`
/// times a factor that is larger close in (`near_m` over the distance, between `min_mult` and `max_mult`) and smaller
/// for a moving target (`moving_mult`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AimPointSpec {
    pub near_m: f32,
    pub min_mult: f32,
    pub max_mult: f32,
    pub moving_mult: f32,
    /// A target faster than this counts as moving (m/s).
    pub moving_mps: f32,
}

/// Fire discipline by distance and gun (`bots.ron` `fire`, ENEMIES A5.8).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FireSpec {
    /// Bands by distance, nearest first; the last covers everything beyond.
    pub bands: Vec<FireBand>,
    /// Hip fire only this close (m).
    pub hip_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FireBand {
    /// Up to this distance (m).
    pub to_m: f32,
    /// An automatic gun: rounds per burst, then a pause (s).
    pub auto_burst: (u32, u32),
    pub auto_pause_s: (f32, f32),
    /// A semi-automatic gun: seconds between taps.
    pub tap_s: (f32, f32),
    /// A bolt or pump gun fires only after this long on target (s).
    pub steady_s: f32,
}

impl FireSpec {
    /// The band for a target at `dist`.
    pub fn band(&self, dist: f32) -> &FireBand {
        self.bands.iter().find(|b| dist <= b.to_m).unwrap_or_else(|| self.bands.last().expect("validated"))
    }
}

/// Out of a fight it looks round (`bots.ron` `idle`): every `glance_s` it turns to a new view within `arc_deg` of
/// where it faced at spawn, at `turn_frac` of its turn speed.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IdleSpec {
    pub glance_s: (f32, f32),
    pub arc_deg: f32,
    pub turn_frac: f32,
}

const EMBEDDED: &str = include_str!("../../../assets/data/bots.ron");

impl BotTuning {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/bots.ron is valid")
    }

    /// Parse and check `bots.ron`'s text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let t: BotTuning = ron::from_str(text).map_err(|e| format!("bots.ron: {e}"))?;
        t.validate()?;
        Ok(t)
    }

    pub fn validate(&self) -> Result<(), String> {
        let s = &self.sight;
        let finite = [
            self.range_m,
            self.turn_deg_per_s,
            self.fire_cone_deg,
            self.calm_reload_frac,
            s.near_m,
            s.far_m,
            s.far_mult,
            s.max_margin_m,
            s.edge_mult,
            s.sprint_mult,
            s.moving_mult,
            s.still_mult,
            s.crouch_still_mult,
            s.dark_mult,
            s.firing_m,
            s.drain_per_s,
            s.lose_at,
            s.suspect_at,
            s.hit_fill,
            s.update_hz,
            s.idle_hz,
            self.hearing.error_frac,
            self.hearing.loud_m,
            self.hearing.loud_error_mult,
            self.hearing.gun_default_m,
            self.hearing.hit_error_deg,
            self.memory.keep_s,
            self.memory.reacquire_s,
            self.aim_point.near_m,
            self.aim_point.min_mult,
            self.aim_point.max_mult,
            self.aim_point.moving_mult,
            self.aim_point.moving_mps,
            self.fire.hip_m,
            self.idle.glance_s.0,
            self.idle.glance_s.1,
            self.idle.arc_deg,
            self.idle.turn_frac,
        ];
        if finite.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err("bots.ron: every number must be finite and 0 or more".into());
        }
        if self.range_m <= 0.0 || self.turn_deg_per_s <= 0.0 || self.fire_cone_deg <= 0.0 {
            return Err("bots.ron: range_m, turn_deg_per_s and fire_cone_deg must be above 0".into());
        }
        if self.name.trim().is_empty() {
            return Err("bots.ron: name must not be empty".into());
        }
        if self.guns.iter().any(|g| !g.range_m.is_finite() || g.range_m <= 0.0 || g.weapon.trim().is_empty()) {
            return Err("bots.ron: every gun names a weapon and a range above 0".into());
        }
        if !(self.sidearm_range_m.is_finite() && self.sidearm_range_m > 0.0) {
            return Err("bots.ron: sidearm_range_m above 0".into());
        }
        if s.near_m >= s.far_m || s.update_hz <= 0.0 || s.idle_hz <= 0.0 || s.lose_at > 1.0 || s.suspect_at > 1.0 {
            return Err(
                "bots.ron: sight near_m < far_m, update_hz and idle_hz above 0, lose_at and suspect_at <= 1".into()
            );
        }
        if self.fire.bands.is_empty()
            || self.fire.bands.windows(2).any(|w| w[0].to_m >= w[1].to_m)
            || self.fire.bands.iter().any(|b| {
                b.auto_burst.0 == 0
                    || b.auto_burst.0 > b.auto_burst.1
                    || b.auto_pause_s.0 > b.auto_pause_s.1
                    || b.tap_s.0 > b.tap_s.1
                    || [b.to_m, b.auto_pause_s.0, b.tap_s.0, b.steady_s].iter().any(|x| !x.is_finite() || *x < 0.0)
            })
        {
            return Err("bots.ron: fire bands nearest first, bursts of 1 or more, ranges min <= max".into());
        }
        if self.idle.glance_s.0 <= 0.0 || self.idle.glance_s.0 > self.idle.glance_s.1 {
            return Err("bots.ron: idle glance_s above 0, min <= max".into());
        }
        self.legs.validate().map_err(|e| format!("bots.ron: {e}"))?;
        self.nav.validate().map_err(|e| format!("bots.ron: {e}"))?;
        self.tactics.validate().map_err(|e| format!("bots.ron: {e}"))?;
        self.squads.validate().map_err(|e| format!("bots.ron: {e}"))?;
        for p in Persona::ALL {
            let spec = self.personalities.get(&p).ok_or_else(|| format!("bots.ron: personalities has no {p:?}"))?;
            spec.validate().map_err(|e| format!("bots.ron: {p:?} {e}"))?;
        }
        if self.mix.is_empty() || self.mix.iter().all(|(_, w)| *w == 0) {
            return Err("bots.ron: mix deals at least one personality".into());
        }
        for k in CalloutKind::ALL {
            let lines = self.callouts.get(&k).ok_or_else(|| format!("bots.ron: callouts has no {k:?}"))?;
            if lines.is_empty() || lines.len() > 250 || lines.iter().any(|l| l.trim().is_empty()) {
                return Err(format!("bots.ron: callouts {k:?} needs 1 to 250 lines, none empty"));
            }
        }
        for k in BotSkill::ALL {
            let sk = self.skills.get(&k).ok_or_else(|| format!("bots.ron: skills has no {k:?}"))?;
            sk.aim.validate().map_err(|e| format!("bots.ron: {k:?} {e}"))?;
            sk.footwork.validate().map_err(|e| format!("bots.ron: {k:?} {e}"))?;
            sk.tactics.validate().map_err(|e| format!("bots.ron: {k:?} {e}"))?;
            let ss = &sk.senses;
            if [ss.fov_deg, ss.focus_deg, ss.detect_rate, ss.hearing_mult].iter().any(|x| !x.is_finite() || *x <= 0.0)
                || ss.fov_deg > 360.0
                || ss.focus_deg > ss.fov_deg
            {
                return Err(format!("bots.ron: {k:?} senses above 0, focus_deg <= fov_deg <= 360"));
            }
        }
        Ok(())
    }

    /// The numbers of a temperament.
    pub fn persona(&self, p: Persona) -> &PersonaSpec {
        self.personalities.get(&p).expect("validated: every personality")
    }

    /// The temperament dealt to the bot with this seed (its id), by `mix`'s weights.
    pub fn deal_persona(&self, seed: u64) -> Persona {
        let total: u64 = self.mix.iter().map(|(_, w)| *w as u64).sum();
        let mut roll = SplitMix::from_parts(&[seed, 0x5045_5253_4f4e_41]).next_u64() % total.max(1);
        for (p, w) in &self.mix {
            if roll < *w as u64 {
                return *p;
            }
            roll -= *w as u64;
        }
        self.mix[0].0
    }

    /// A callout's line (the client shows and, later, voices it).
    pub fn line(&self, kind: CalloutKind, line: u8) -> Option<&str> {
        self.callouts.get(&kind).and_then(|l| l.get(line as usize)).map(|s| s.as_str())
    }

    /// The numbers for BOT SKILL `k`.
    pub fn skill(&self, k: BotSkill) -> &Skill {
        self.skills.get(&k).expect("validated: every skill")
    }

    /// Bot number `n`'s body ([`BotTuning::bodies`] in turn).
    pub fn body(&self, n: u32) -> Option<&str> {
        (!self.bodies.is_empty()).then(|| self.bodies[(n.max(1) as usize - 1) % self.bodies.len()].as_str())
    }

    /// The gun bot number `n` (1-based) carries, if `guns` names any.
    pub fn gun(&self, n: u32) -> Option<&BotGun> {
        (!self.guns.is_empty()).then(|| &self.guns[(n.max(1) as usize - 1) % self.guns.len()])
    }

    /// How far a bot with `weapon` in hand engages: that gun's range, never past the bot's own.
    pub fn engage_m(&self, weapon: &str) -> f32 {
        self.guns.iter().find(|g| g.weapon == weapon).map_or(self.range_m, |g| g.range_m.min(self.range_m))
    }

    /// The callsign of bot number `n` (1-based): "BOT 1".
    pub fn callsign(&self, n: u32) -> String {
        format!("{} {n}", self.name.trim())
    }
}

/// How a bot aims a grenade launcher: its grenade's launch speed, gravity and lift above the view, and the nearest
/// target it fires at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lob {
    pub speed_mps: f32,
    pub gravity: f32,
    pub lift_rad: f32,
    pub min_range_m: f32,
}

/// How far under the head a lobbing bot aims (m): about the feet, so a miss still blasts them.
pub const LOB_BELOW_HEAD_M: f32 = 1.45;

impl Lob {
    /// A grenade thrown by hand at once (the quick throw a bot uses).
    pub fn of_throw(t: &crate::throwable::ThrowablesFile) -> Self {
        let charge = (t.throw.quick_charge.clamp(0.0, 1.0) * u16::MAX as f32) as u16;
        Self {
            speed_mps: crate::throwable::throw_speed(&t.throw, crate::throwable::ThrowStyle::Overhand, charge),
            gravity: t.projectile.gravity,
            lift_rad: t.throw.lift_deg.to_radians(),
            min_range_m: 0.0,
        }
    }

    /// For `throwables.ron`'s 40 mm grenade: nothing nearer than a metre past its arming distance.
    pub fn of(g: &crate::grenade::GrenadeSpec) -> Self {
        Self {
            speed_mps: g.speed_mps,
            gravity: g.gravity,
            lift_rad: g.lift_deg.to_radians(),
            min_range_m: g.arm_m + 1.0,
        }
    }

    /// The view pitch (radians) that lands the grenade's arc from `eye` on `at`: the low arc's launch angle for its
    /// speed and gravity, less the launcher's lift. Out of reach, its farthest throw (45 degrees).
    pub fn pitch(&self, eye: Vec3, at: Vec3) -> f32 {
        let d = at - eye;
        let x = Vec2::new(d.x, d.z).length();
        let (v2, g) = (self.speed_mps * self.speed_mps, self.gravity.max(1e-3));
        let launch = if x < 1e-3 {
            if d.y >= 0.0 { MAX_PITCH } else { -MAX_PITCH }
        } else {
            let disc = v2 * v2 - g * (g * x * x + 2.0 * d.y * v2);
            if disc < 0.0 { FRAC_PI_4 } else { ((v2 - disc.sqrt()) / (g * x)).atan() }
        };
        (launch - self.lift_rad).clamp(-MAX_PITCH, MAX_PITCH)
    }
}

/// A hit the bot took this tick: who shot (their id and where they stood, when the host knows), and whether it hurt
/// (not only the shield).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub from: Option<(u64, Vec3)>,
    pub health: bool,
}

/// What the host tells a bot this tick: where its eyes are, the enemies and their sounds (only what a sense could
/// deliver; the brain decides what it perceives), a hit, and its gun.
#[derive(Debug, Clone, Copy)]
pub struct BotSees<'a> {
    pub eye: Vec3,
    /// The bot itself is moving (its aim wanders more).
    pub moving: bool,
    /// Every living enemy (the senses decide which it sees).
    pub enemies: &'a [Body],
    /// Sounds enemies made (the senses decide which it hears).
    pub noises: &'a [Noise],
    pub hit: Option<Hit>,
    /// It sees and hears nothing (an EMP stun, or shots do not hurt yet: the lobby).
    pub blind: bool,
    /// How far its gun in hand engages (m).
    pub engage_m: f32,
    /// The magazine size of the gun in hand (for the calm top-up).
    pub capacity: u16,
}

/// The world queries a brain may make: `sight(a, b)`, a ray that sees (walls and smoke stop it); `pierce(a, b)`, its
/// bullets get through.
pub struct BotWorld<'a> {
    pub sight: &'a mut dyn FnMut(Vec3, Vec3) -> bool,
    pub pierce: &'a dyn Fn(Vec3, Vec3) -> bool,
}

/// What the host tells a bot about its own body and the place, for its tactics ([`BotBrain::drive`]).
pub struct BotBody<'a> {
    pub feet: Vec3,
    /// Its body box, half extents (m).
    pub half: Vec3,
    pub world: &'a CollisionWorld,
    /// The map's walk grid, once it is built (`None`: straight walks, probed).
    pub nav: Option<&'a WalkGrid>,
    /// It walks itself out of a fight (off where the mode walks it: the battle royale).
    pub roam: bool,
    /// Shares of its health and shield left (0 to 1).
    pub health: f32,
    pub shield: f32,
    pub kit: Kit,
    pub using_item: bool,
    /// A grenade about to go off near it: where.
    pub danger: Option<Vec3>,
    /// Enemies that look weak (shield broken, or hurt): worth a push.
    pub weak: &'a [u64],
    pub squad: Option<&'a SquadView>,
    /// The mode's place to be (FRONTLINE's post) and how close.
    pub goal: Option<(Vec3, f32)>,
    /// The arc of a grenade thrown by hand ([`Lob::of_throw`]).
    pub throw_lob: Option<Lob>,
    /// A door within reach (stuck at it, the bot presses F).
    pub door_near: bool,
}

/// A bot's tick: its input, what it says, and its report to its squad.
#[derive(Debug, Clone, Copy)]
pub struct BotOut {
    pub frame: InputFrame,
    pub say: Option<CalloutKind>,
    pub report: Report,
}

/// What a bot carries that its tactics use, and its health and shield shares: (kit, health, shield).
pub fn kit_of(
    data: &crate::GameData,
    loadout: &crate::player::Loadout,
    items: &crate::items::ItemState,
    health: &crate::combat::Health,
    shield: &crate::shield::ShieldState,
) -> (Kit, f32, f32) {
    use crate::items::{ItemScope, encode_pick, would_help};
    use crate::throwable::ThrowKind;
    use crate::zone::Zone;
    let mut kit = Kit::default();
    for (i, slot) in loadout.kit.iter().enumerate() {
        if items.counts.get(i).copied().unwrap_or(0) == 0 {
            continue;
        }
        let spec = data.items.spec(slot);
        let helps = |z| would_help(spec, z, health, &data.shield, &loadout.tanks(), shield);
        // An item for one region goes on the one that needs it most.
        let zone = match spec.scope {
            ItemScope::Body => None,
            ItemScope::Region => Zone::ALL
                .into_iter()
                .filter(|z| helps(Some(*z)))
                .min_by(|a, b| {
                    let left = |z: Zone| health.hp[z] / health.max[z].max(1.0);
                    left(*a).total_cmp(&left(*b))
                })
                .or(Some(Zone::Torso)),
        };
        if !helps(zone) {
            continue;
        }
        let pick = encode_pick(i as u8, zone);
        if spec.heal_hp > 0.0 {
            kit.heal = kit.heal.or(Some(pick));
        } else if spec.vial > 0 {
            kit.cell = kit.cell.or(Some(pick));
        }
    }
    let left = items.throw.left;
    kit.throwable =
        [ThrowKind::Grenade, ThrowKind::Molotov, ThrowKind::Gas, ThrowKind::Emp].into_iter().find(|k| left.get(*k) > 0);
    let hp: f32 = health.hp.iter().map(|(_, h)| *h).sum();
    let max: f32 = health.max.iter().map(|(_, h)| *h).sum();
    (
        kit,
        if max > 0.0 { hp / max } else { 0.0 },
        if loadout.tank.grade > 0 { shield.level(&loadout.tank) } else { 1.0 },
    )
}

/// The point to aim at on `b` when the ray to `seen` ([`HEAD`], [`CHEST`], [`crate::ai::HIPS`]) got through: the chest
/// raised toward the head by the skill's bias (more close in and on a still target), else what shows.
pub fn aim_point(p: &AimPointSpec, aim: &AimSpec, eye: Vec3, b: &Body, seen: u8) -> Vec3 {
    match seen {
        CHEST => {
            let dist = eye.distance(b.chest).max(0.5);
            let mut k = (p.near_m / dist).clamp(p.min_mult, p.max_mult);
            if b.vel.length() > p.moving_mps {
                k *= p.moving_mult;
            }
            let f = (aim.head_bias * k).clamp(-1.0, 1.0);
            if f >= 0.0 { b.chest.lerp(b.head, f) } else { b.chest.lerp(b.hips, -f) }
        }
        HEAD => b.head,
        _ => b.hips,
    }
}

/// One bot's state between ticks.
#[derive(Debug, Clone)]
pub struct BotBrain {
    pub aim: Aim,
    pub senses: Perception,
    pub legs: Footwork,
    /// The legs moved it this tick (a fight, or a walk to cover or a new spot): the host's own walking waits.
    pub legs_on: bool,
    /// The enemy it is on (or lost a moment ago, while it may still shoot where it was).
    pub target: Option<u64>,
    /// What it did this tick.
    pub act: Act,
    /// Where it believes its target is (the legs keep their distance from it).
    pub target_at: Option<Vec3>,
    /// Its own clock (s).
    pub now: f32,
    /// Last tick's buttons (a semi-automatic or bolt gun needs the trigger released between shots).
    pub prev: Buttons,
    home_yaw: f32,
    glance_s: f32,
    glance_yaw: f32,
    walking_s: f32,
    seen_last: f32,
    burst_left: u32,
    pause_s: f32,
    shot_mode: Option<(FireMode, f32)>,
    prev_fire: bool,
    prev_reload: bool,
    /// Hurt on its health since the legs last ran: from where.
    hurt_by: Option<Vec3>,
    /// Its target dropped since the legs last ran.
    dropped: bool,
    /// Its plan: what the fight is, and where its legs go ([`Self::drive`]).
    pub tactics: Tactics,
    /// Out of a shoot-out, the point its tactics want it to look at (set each tick by [`Self::drive`]).
    gaze: Option<Vec3>,
    /// Its tactics turned its back on its target (a sprint): the gun hand lets go meanwhile.
    break_off: bool,
    rng: SplitMix,
}

impl BotBrain {
    /// A brain looking along (`yaw`, `pitch`), seeded by `seed` (the bot's id).
    pub fn new(yaw: f32, pitch: f32, seed: u64) -> Self {
        let mut rng = SplitMix::from_parts(&[seed, 0x424f_5442_5241_494e]);
        let phase = rng.next_f32();
        Self {
            aim: Aim::new(yaw, pitch, seed),
            senses: Perception::new(seed, phase),
            legs: Footwork::new(seed),
            legs_on: false,
            hurt_by: None,
            dropped: false,
            tactics: Tactics::new(seed, Persona::default()),
            gaze: None,
            break_off: false,
            target: None,
            act: Act::Look,
            target_at: None,
            now: 0.0,
            prev: Buttons::default(),
            home_yaw: yaw,
            glance_s: 1.0 + rng.next_f32(),
            glance_yaw: yaw,
            walking_s: 0.0,
            seen_last: f32::NEG_INFINITY,
            burst_left: 0,
            pause_s: 0.0,
            shot_mode: None,
            prev_fire: false,
            prev_reload: false,
            rng,
        }
    }

    /// With this temperament ([`BotTuning::deal_persona`]).
    pub fn with_persona(mut self, p: Persona) -> Self {
        self.tactics.persona = p;
        self
    }

    /// Its view (radians).
    pub fn view(&self) -> (f32, f32) {
        self.aim.view()
    }

    /// The shot it fired last tick: the recoil kicks its view (as it kicks a player's camera), the hand counters part
    /// of it, and the burst or tap counts it.
    pub fn on_shot(&mut self, t: &BotTuning, skill: BotSkill, shot: &Shot) {
        self.aim.on_shot(&t.skill(skill).aim, shot.kick_pitch, shot.kick_yaw);
        let Some((mode, dist)) = self.shot_mode else { return };
        let band = t.fire.band(dist);
        match mode {
            FireMode::Auto => {
                self.burst_left = self.burst_left.saturating_sub(1);
                if self.burst_left == 0 {
                    self.pause_s = self.aim.roll(band.auto_pause_s);
                }
            }
            FireMode::Semi => self.pause_s = self.aim.roll(band.tap_s),
            FireMode::Bolt | FireMode::Pump => {}
        }
    }

    /// Out of a fight, the way to `goal` (FRONTLINE's live post) for a bot whose feet are at `feet`: the view turns
    /// toward it, level, at the bot's turn rate, and the walk follows (across, unit). `None` while it fights (or is
    /// about to) or within `stop_m` of the goal (across). Straight there: no paths round walls yet.
    pub fn head_for(&mut self, t: &BotTuning, feet: Vec3, goal: Vec3, stop_m: f32, dt: f32) -> Option<Vec3> {
        let d = Vec3::new(goal.x - feet.x, 0.0, goal.z - feet.z);
        if self.target.is_some() || d.length() <= stop_m {
            return None;
        }
        let dir = d.normalize();
        let (yaw, _) = aim_angles(feet, feet + dir);
        self.look_along(t, yaw, dt);
        Some(dir)
    }

    /// Walking somewhere out of a fight: the view turns toward `yaw` (level) at its turn rate, and it does not look
    /// round meanwhile.
    pub fn look_along(&mut self, t: &BotTuning, yaw: f32, dt: f32) {
        self.aim.turn_to(yaw, 0.0, t.turn_deg_per_s.to_radians() * dt);
        self.home_yaw = yaw;
        self.walking_s = 0.3;
    }

    /// Its legs (after [`Self::think`]): in a fight it holds or strafes round where it believes its target is (`keep_m`
    /// away); hurt it may break for cover and peek back, after a kill it may leave the spot; with a local probe against
    /// walls and ledges. `None`: nothing for the legs (the host may walk it somewhere).
    #[allow(clippy::too_many_arguments)]
    pub fn fight_legs(
        &mut self,
        t: &BotTuning,
        skill: BotSkill,
        world: &CollisionWorld,
        feet: Vec3,
        half: Vec3,
        keep_m: f32,
        dt: f32,
    ) -> Option<LegsOut> {
        let f = &t.skill(skill).footwork;
        if let Some(threat) = self.hurt_by.take() {
            self.legs.on_hurt(&t.legs, f, world, feet, half, threat);
        }
        if std::mem::take(&mut self.dropped) {
            self.legs.on_kill(&t.legs, f, world, feet, half);
        }
        let fighting = matches!(self.act, Act::Fight { .. } | Act::Suppress { .. });
        let target = if fighting { self.target_at } else { None };
        let out = self.legs.step(&t.legs, f, world, feet, half, target, keep_m, fighting, dt);
        self.legs_on = out.is_some();
        out
    }

    /// This tick's input: its view, and the trigger, aim, reload and weapon-slot buttons (the host adds the legs).
    /// `lob`: a grenade launcher's arc; `sidearm`: it carries one.
    #[allow(clippy::too_many_arguments)]
    pub fn think(
        &mut self,
        t: &BotTuning,
        skill: BotSkill,
        s: &BotSees,
        w: &mut BotWorld,
        weapon: &WeaponState,
        lob: Option<Lob>,
        sidearm: bool,
        dt: f32,
    ) -> InputFrame {
        let sk = t.skill(skill);
        self.now += dt;
        let now = self.now;
        self.pause_s = (self.pause_s - dt).max(0.0);
        self.walking_s = (self.walking_s - dt).max(0.0);
        let cfg = SenseCfg {
            sight: &t.sight,
            hearing: &t.hearing,
            memory: &t.memory,
            skill: &sk.senses,
            max_m: s.engage_m + t.sight.max_margin_m,
        };
        if s.blind {
            self.senses.blind();
        } else {
            let eyes = Eyes { at: s.eye, dir: view_dir(self.aim.yaw, self.aim.pitch) };
            self.senses.tick(&cfg, eyes, s.enemies, s.noises, w.sight, now, dt);
        }
        // Its target dropped (gone from the living): the legs may leave the spot.
        if let Act::Fight { target } = self.act
            && !s.enemies.iter().any(|b| b.id == target)
        {
            self.dropped = true;
        }
        if let Some(h) = s.hit {
            if !s.blind {
                self.senses.on_hit(&cfg, s.eye, h.from, now);
            }
            if h.health {
                let ahead = s.eye + view_dir(self.aim.yaw, 0.0) * 10.0;
                self.hurt_by = Some(h.from.map(|(_, at)| at).or(self.target_at).unwrap_or(ahead));
            }
            self.aim.flinch(&sk.aim, h.health);
        }

        // The enemy to fight: known, in sight (checked again this tick), in range.
        let mut fight: Option<(u64, Vec3, Vec3, f32, Body)> = None;
        if !s.blind {
            let mut skip: Option<u64> = None;
            for _ in 0..2 {
                let pick = self
                    .senses
                    .memory
                    .target(self.target, s.eye, s.engage_m)
                    .map(|c| c.id)
                    .filter(|id| Some(*id) != skip);
                let Some(id) = pick else { break };
                let Some(b) = s.enemies.iter().find(|b| b.id == id) else {
                    skip = Some(id);
                    continue;
                };
                match self.senses.track(s.eye, b, CHEST, w.sight, now) {
                    Some(bit) => {
                        let p = aim_point(&t.aim_point, &sk.aim, s.eye, b, bit);
                        fight = Some((id, p, b.vel, s.eye.distance(b.chest), *b));
                        break;
                    }
                    None => skip = Some(id),
                }
            }
        }
        // Its back turned on purpose (a sprint to cover): the gun hand lets go.
        if self.break_off {
            fight = None;
        }
        // Its last target behind cover its bullets pierce: where it was last seen (plus how it moved), briefly.
        let wallbang = self
            .target
            .filter(|_| fight.is_none() && !s.blind && !self.break_off)
            .and_then(|id| self.senses.memory.get(id).copied())
            .filter(|c| c.since_seen(now) <= sk.aim.wallbang_s)
            .map(|c| (c.id, c.predicted(now)))
            .filter(|(_, at)| at.distance(s.eye) <= s.engage_m && (w.pierce)(s.eye, *at));
        if fight.is_none() && wallbang.is_none() {
            let gone = self
                .target
                .and_then(|id| self.senses.memory.get(id))
                .is_none_or(|c| c.since_seen(now) > sk.aim.wallbang_s);
            if gone {
                self.target = None;
            }
        }
        // Something to look at: a known enemy beyond its range, a half-spotted shape, a sound, a last known spot.
        let lead = if s.blind {
            None
        } else {
            self.senses
                .memory
                .iter()
                .filter(|c| c.known && c.visible)
                .min_by(|a, b| a.pos.distance(s.eye).total_cmp(&b.pos.distance(s.eye)))
                .or_else(|| self.senses.memory.lead(now, t.memory.keep_s, t.sight.suspect_at))
                .map(|c| c.pos)
        };
        let mag = weapon.mag();
        let situation = Situation {
            target: fight.map(|f| f.0),
            wallbang,
            lead,
            empty: mag == 0,
            can_reload: weapon.next_slot().is_some(),
            mag_frac: if s.capacity > 0 { mag as f32 / s.capacity as f32 } else { 1.0 },
            calm_reload_frac: t.calm_reload_frac,
        };
        self.act = decide(&situation);

        let mut b = Buttons::default();
        let cone = t.fire_cone_deg.to_radians();
        match self.act {
            Act::Fight { target } => {
                let (id, point, vel, dist, body) = fight.expect("a fight has a target");
                debug_assert_eq!(id, target);
                let (aim_at, lift, in_range) = match lob {
                    Some(l) => {
                        let feet = body.head - Vec3::Y * LOB_BELOW_HEAD_M;
                        let lift = l.pitch(s.eye, feet) - aim_angles(s.eye, feet).1;
                        (feet, lift, s.eye.distance(body.head) >= l.min_range_m)
                    }
                    None => (point, 0.0, true),
                };
                if self.aim.target != Some(id) || self.aim.phase == Phase::Idle {
                    let reacquire = self.target == Some(id) && now - self.seen_last <= t.memory.reacquire_s;
                    self.aim.engage(&sk.aim, id, s.eye, aim_at, reacquire);
                }
                self.aim.observe(now, aim_at, vel);
                let out = self.aim.step(&sk.aim, s.eye, now, dt, s.moving, lift);
                self.target = Some(id);
                self.target_at = Some(body.chest);
                self.seen_last = now;
                b.set(Buttons::ADS, t.ads && dist > t.fire.hip_m);
                let can = out.ready && out.gap <= cone && in_range && weapon.is_ready() && mag > 0;
                b.set(Buttons::FIRE, self.pull(t, weapon.fire_mode, dist, can, out.steady_s));
            }
            Act::Suppress { target, at } => {
                if self.aim.target != Some(target) {
                    self.aim.engage(&sk.aim, target, s.eye, at, true);
                }
                self.aim.observe(now, at, Vec3::ZERO);
                let out = self.aim.step(&sk.aim, s.eye, now, dt, s.moving, 0.0);
                let dist = s.eye.distance(at);
                self.target_at = Some(at);
                b.set(Buttons::ADS, t.ads && dist > t.fire.hip_m);
                let can = out.ready && out.gap <= cone && weapon.is_ready() && mag > 0;
                b.set(Buttons::FIRE, self.pull(t, weapon.fire_mode, dist, can, out.steady_s));
            }
            Act::Reload => {
                self.calm();
                self.look_at_gaze(t, s.eye, dt);
            }
            Act::Turn { to } => {
                self.calm();
                // A shape half-spotted in view holds the eye; else what the tactics look at; else the lead.
                let shape = self.senses.memory.iter().any(|c| c.visible && !c.known && c.meter >= t.sight.suspect_at);
                if shape || !self.look_at_gaze(t, s.eye, dt) {
                    let (yaw, pitch) = aim_angles(s.eye, to);
                    self.aim.turn_to(yaw, pitch.clamp(-0.35, 0.35), t.turn_deg_per_s.to_radians() * dt);
                }
            }
            Act::Look => {
                self.calm();
                if self.look_at_gaze(t, s.eye, dt) {
                    self.home_yaw = self.aim.yaw;
                } else if self.walking_s <= 0.0 {
                    self.glance_s -= dt;
                    if self.glance_s <= 0.0 {
                        self.glance_s = self.aim.roll(t.idle.glance_s);
                        let half = t.idle.arc_deg.to_radians() * 0.5;
                        self.glance_yaw = (self.home_yaw + self.rng.next_signed() * half).rem_euclid(TAU);
                    }
                    let step = t.turn_deg_per_s.to_radians() * t.idle.turn_frac * dt;
                    self.aim.turn_to(self.glance_yaw, 0.0, step);
                }
            }
        }

        // The sidearm: out when the main gun runs dry in a fight, put away once the fight is over.
        let fighting = matches!(self.act, Act::Fight { .. } | Act::Suppress { .. });
        let mut slot = 0;
        if sidearm && weapon.is_ready() {
            match weapon.slot {
                WeaponSlot::Primary if mag == 0 && fighting => slot = WeaponSlot::Sidearm.number(),
                WeaponSlot::Sidearm if self.target.is_none() => slot = WeaponSlot::Primary.number(),
                _ => {}
            }
        }
        // Reload when the magazine in the gun is empty and another one holds rounds, or as a calm top-up (a tap).
        let reload = mag == 0 || self.act == Act::Reload;
        if slot == 0 && weapon.is_ready() && reload && weapon.next_slot().is_some() {
            b.set(Buttons::RELOAD, !self.prev.held(Buttons::RELOAD));
        }
        self.prev = b;
        InputFrame { yaw: self.aim.yaw, pitch: self.aim.pitch, buttons: b, slot, ..Default::default() }
    }

    /// Turn the view toward what the tactics look at, if anything. True when they do.
    fn look_at_gaze(&mut self, t: &BotTuning, eye: Vec3, dt: f32) -> bool {
        let Some(at) = self.gaze else { return false };
        let (yaw, pitch) = aim_angles(eye, at);
        self.aim.turn_to(yaw, pitch, t.turn_deg_per_s.to_radians() * dt);
        true
    }

    /// One whole tick (the host calls this, not [`Self::think`]): the senses and the gun hand, then the tactics
    /// ([`crate::ai::plan`]) that own the legs: this tick's input, what it says, and its report to its squad.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(
        &mut self,
        t: &BotTuning,
        skill: BotSkill,
        s: &BotSees,
        w: &mut BotWorld,
        weapon: &WeaponState,
        lob: Option<Lob>,
        sidearm: bool,
        body: &BotBody,
        dt: f32,
    ) -> BotOut {
        // What the squad called out: a place to go and look, as if heard.
        if let Some(q) = body.squad.filter(|_| !s.blind) {
            for (c, age, err) in &q.shared {
                let stale = self.senses.memory.get(c.id).is_none_or(|m| !m.visible && m.since(self.now) > age + 0.5);
                if stale {
                    let off = Vec3::new(self.rng.next_signed(), 0.0, self.rng.next_signed()) * *err;
                    self.senses.memory.heard(c.id, c.at + off, *err, self.now - age);
                }
            }
        }
        let mut frame = self.think(t, skill, s, w, weapon, lob, sidearm, dt);
        let sk = t.skill(skill);
        let now = self.now;
        let seen = match self.act {
            Act::Fight { target } => {
                s.enemies.iter().find(|b| b.id == target).map(|b| Seen { id: target, at: b.chest, vel: b.vel })
            }
            _ => None,
        };
        let lead = self
            .senses
            .memory
            .iter()
            .filter(|c| !c.visible && c.since(now) < t.memory.keep_s && s.enemies.iter().any(|b| b.id == c.id))
            .min_by(|a, b| a.since(now).total_cmp(&b.since(now)))
            .map(|c| Lead {
                id: c.id,
                at: c.pos,
                stamp: c.seen_at.max(c.heard_at),
                seen_before: c.seen_at.is_finite(),
            });
        let foe = self.tactics.foe_id();
        let dropped = foe.is_some_and(|id| !s.enemies.iter().any(|b| b.id == id));
        self.dropped = false;
        self.hurt_by = None;
        let mag = weapon.mag();
        let ctx = Ctx {
            t: &t.tactics,
            sk: &sk.tactics,
            p: t.persona(self.tactics.persona),
            legs: &t.legs,
            foot: &sk.footwork,
            now,
            dt,
            eye: s.eye,
            feet: body.feet,
            half: body.half,
            world: body.world,
            nav: body.nav,
            roam: body.roam,
            seen,
            suppress: matches!(self.act, Act::Suppress { .. }),
            lead,
            hit: s.hit,
            dropped,
            health: body.health,
            shield: body.shield,
            mag_frac: if s.capacity > 0 { mag as f32 / s.capacity as f32 } else { 1.0 },
            can_reload: weapon.next_slot().is_some(),
            gun_ready: weapon.is_ready(),
            engage_m: s.engage_m,
            keep_m: t.legs.keep_for(s.engage_m),
            kit: body.kit,
            using_item: body.using_item,
            danger: body.danger,
            weak: foe.is_some_and(|id| body.weak.contains(&id)),
            squad: body.squad,
            goal: body.goal,
            door_near: body.door_near,
        };
        let o = self.tactics.step(&ctx, &mut self.legs, &mut *w.sight);
        self.legs_on = o.owns_legs;
        let b = &mut frame.buttons;
        if o.owns_legs {
            frame.movement = crate::ai::view_move(frame.yaw, o.dir);
            b.set(Buttons::CROUCH, o.crouch);
            b.set(Buttons::SPRINT, o.pace == Pace::Sprint && o.dir != Vec3::ZERO);
            b.set(Buttons::WALK, o.pace == Pace::Walk);
        }
        // Panic: the trigger stays down whether the aim has settled or not.
        if o.spray && matches!(self.act, Act::Fight { .. }) && weapon.is_ready() && mag > 0 {
            let auto = weapon.fire_mode == FireMode::Auto;
            b.set(Buttons::FIRE, auto || !self.prev_fire);
        }
        if o.hold_fire || body.using_item {
            b.set(Buttons::FIRE, false);
            b.set(Buttons::ADS, false);
        }
        if body.using_item {
            b.set(Buttons::RELOAD, false);
        } else if o.reload && frame.slot == 0 && weapon.is_ready() && weapon.next_slot().is_some() {
            b.set(Buttons::RELOAD, !self.prev_reload);
        }
        if let Some((item, zone)) = o.use_item {
            frame.use_item = item;
            frame.use_zone = zone;
        }
        b.set(Buttons::INTERACT, o.interact);
        if let Some(kind) = o.throw {
            frame.throw_pick = crate::throwable::encode_throw_pick(kind, true);
        }
        self.prev_fire = b.held(Buttons::FIRE);
        self.prev_reload = b.held(Buttons::RELOAD);
        self.prev = *b;
        // Next tick's view out of a shoot-out: the arc of a throw in hand, else what the tactics look at.
        self.break_off = o.break_off;
        self.gaze = match (self.tactics.throw_at(), body.throw_lob) {
            (Some(at), Some(l)) => {
                let yaw = aim_angles(s.eye, Vec3::new(at.x, s.eye.y, at.z)).0;
                Some(s.eye + view_dir(yaw, l.pitch(s.eye, at)) * 10.0)
            }
            _ => o.gaze,
        };
        let report = Report {
            pos: body.feet,
            fighting: self.tactics.plan.fight(),
            cover: self.tactics.cover_at(),
            sees: seen.map(|x| (x.id, x.at)),
            arrived: self.tactics.arrived(),
            say: o.say,
        };
        BotOut { frame, say: o.say, report }
    }

    /// Out of a fight: the hand lets go of its target.
    fn calm(&mut self) {
        if self.aim.target.is_some() && self.target.is_none() {
            self.aim.disengage();
        }
        self.target_at = None;
        self.burst_left = 0;
    }

    /// Whether to hold the trigger this tick (`can`: on target with a ready gun): automatic guns in bursts by
    /// distance, semi-automatics in taps, bolts and pumps once steady.
    fn pull(&mut self, t: &BotTuning, mode: FireMode, dist: f32, can: bool, steady_s: f32) -> bool {
        if !can || self.pause_s > 0.0 {
            return false;
        }
        let band = t.fire.band(dist);
        self.shot_mode = Some((mode, dist));
        match mode {
            FireMode::Auto => {
                if self.burst_left == 0 {
                    let (lo, hi) = band.auto_burst;
                    self.burst_left = lo + ((hi - lo + 1) as f32 * self.rng.next_f32()) as u32;
                    self.burst_left = self.burst_left.min(hi);
                }
                true
            }
            FireMode::Semi => !self.prev.held(Buttons::FIRE),
            FireMode::Bolt | FireMode::Pump => steady_s >= band.steady_s && !self.prev.held(Buttons::FIRE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameData;
    use crate::ai::Gait;
    use crate::movement::collision::{Brush, BrushKind};
    use crate::weapon::{WeaponAction, WeaponLoadout};

    fn gun(d: &GameData) -> WeaponState {
        let mut w = WeaponState::new(d, &WeaponLoadout::default_for(d));
        w.action = WeaponAction::Ready;
        w
    }

    const DT: f32 = 1.0 / 60.0;

    fn body(id: u64, feet: Vec3) -> Body {
        Body {
            id,
            head: feet + Vec3::Y * 1.65,
            chest: feet + Vec3::Y * 1.25,
            hips: feet + Vec3::Y * 0.9,
            vel: Vec3::ZERO,
            gait: Gait::Moving,
            firing: false,
            dark: false,
        }
    }

    /// One tick of a bot on open ground (`world`: nothing in the way unless given).
    #[allow(clippy::too_many_arguments)]
    fn tick(
        brain: &mut BotBrain,
        t: &BotTuning,
        k: BotSkill,
        enemies: &[Body],
        w: &WeaponState,
        lob: Option<Lob>,
        sidearm: bool,
        world: &CollisionWorld,
    ) -> InputFrame {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let s =
            BotSees { eye, moving: false, enemies, noises: &[], hit: None, blind: false, engage_m: 60.0, capacity: 30 };
        let mut sight = |a: Vec3, b: Vec3| world.line_of_sight(a, b);
        let pierce = |_: Vec3, _: Vec3| false;
        let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
        brain.think(t, k, &s, &mut bw, w, lob, sidearm, DT)
    }

    /// The data file loads, its numbers make sense, and a bad number is refused.
    #[test]
    fn bots_ron_loads_and_validates() {
        let t = BotTuning::embedded();
        assert_eq!(t.callsign(1), "BOT 1");
        assert_eq!(t.default_skill, BotSkill::Regular);
        assert!(t.range_m > 10.0);
        let bad = BotTuning { turn_deg_per_s: 0.0, ..t.clone() };
        assert!(bad.validate().is_err());
        let bad = BotTuning { name: " ".into(), ..t.clone() };
        assert!(bad.validate().is_err());
        let bad =
            BotTuning { guns: vec![BotGun { weapon: "ar7_mako".into(), range_m: 0.0, sidearm: None }], ..t.clone() };
        assert!(bad.validate().is_err());
        let mut bad = t.clone();
        bad.skills.remove(&BotSkill::Elite);
        assert!(bad.validate().unwrap_err().contains("Elite"));
        let mut bad = t.clone();
        bad.skills.get_mut(&BotSkill::Recruit).unwrap().aim.reaction_s = f32::NAN;
        assert!(bad.validate().is_err());
        let mut bad = t.clone();
        bad.fire.bands.reverse();
        assert!(bad.validate().is_err(), "bands nearest first");
        // The levels climb: quicker, steadier, better recoil control, a wider cone.
        let ks: Vec<&Skill> = BotSkill::ALL.iter().map(|k| t.skill(*k)).collect();
        for w in ks.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            assert!(b.aim.reaction_s < a.aim.reaction_s && b.aim.flick_error_frac < a.aim.flick_error_frac);
            assert!(b.aim.recoil_comp > a.aim.recoil_comp && b.aim.track_noise_deg < a.aim.track_noise_deg);
            assert!(b.senses.detect_rate > a.senses.detect_rate && b.senses.fov_deg >= a.senses.fov_deg);
        }
    }

    /// Round 5: bots carry the guns in turn, every one a gun the players can pick, the Bison among them; each
    /// engages no further than its own range (the Bison only close in), never past the bot's.
    #[test]
    fn bots_carry_the_guns_in_turn() {
        let d = GameData::embedded();
        let t = BotTuning::embedded();
        assert!(t.guns.len() >= 4, "{:?}", t.guns);
        for g in &t.guns {
            assert!(d.offered_weapon(&g.weapon).is_some(), "{}: a gun players can pick", g.weapon);
        }
        let ids: Vec<&str> = (1..=t.guns.len() as u32).map(|n| t.gun(n).unwrap().weapon.as_str()).collect();
        for gun in ["ar7_mako", "bk12_bison", "hx9_hornet", "dm4_heron"] {
            assert!(ids.contains(&gun), "{gun} in {ids:?}");
        }
        assert_eq!(ids[0], "ar7_mako", "bot 1 keeps the default rifle");
        assert_eq!(t.gun(t.guns.len() as u32 + 1), t.gun(1), "then round again");
        assert!(t.engage_m("bk12_bison") <= 15.0, "the Bison only close in");
        assert_eq!(t.engage_m("ar7_mako"), t.range_m);
        assert_eq!(t.engage_m("sk9_skink"), t.range_m, "a gun not on the list: the bot's own range");
        assert_eq!(BotTuning { guns: vec![], ..t }.gun(3), None);
    }

    /// Ticks until it fires at `enemies` (none: never within `max`).
    fn ticks_to_fire(
        brain: &mut BotBrain,
        t: &BotTuning,
        k: BotSkill,
        e: &[Body],
        w: &WeaponState,
        max: usize,
    ) -> Option<usize> {
        let world = CollisionWorld::default();
        (0..max).find(|_| tick(brain, t, k, e, w, None, false, &world).buttons.held(Buttons::FIRE))
    }

    /// Weapon slots round: a bot with a sidearm draws it when its main gun runs dry in a fight (no reload), keeps it
    /// while the fight goes on, and goes back to the main gun once it has lost the target; without a sidearm it reloads.
    #[test]
    fn a_bot_draws_its_sidearm_when_the_rifle_runs_dry() {
        let d = GameData::embedded();
        let t = BotTuning::embedded();
        let k = BotSkill::Elite;
        let world = CollisionWorld::default();
        let e = [body(7, Vec3::new(0.0, 0.0, -15.0))];
        let mut w = gun(&d);
        let mut b = BotBrain::new(0.0, 0.0, 1);
        assert!(ticks_to_fire(&mut b, &t, k, &e, &w, 600).is_some(), "it fights");
        w.rounds[0] = 0;
        let f = tick(&mut b, &t, k, &e, &w, None, true, &world);
        assert_eq!(f.slot, WeaponSlot::Sidearm.number(), "dry in a fight: the sidearm");
        assert!(!f.buttons.held(Buttons::RELOAD), "no reload of the rifle");
        let mut plain = BotBrain::new(0.0, 0.0, 1);
        let mut full = gun(&d);
        ticks_to_fire(&mut plain, &t, k, &e, &full, 600).unwrap();
        full.rounds[0] = 0;
        let f = tick(&mut plain, &t, k, &e, &full, None, false, &world);
        assert_eq!(f.slot, 0);
        assert!(f.buttons.held(Buttons::RELOAD) || plain.prev.held(Buttons::RELOAD), "no sidearm: it reloads");
        // The sidearm in hand: it stays out while the target is there, then goes back once it is lost.
        w.slot = WeaponSlot::Sidearm;
        w.rounds[0] = 10;
        assert_eq!(tick(&mut b, &t, k, &e, &w, None, true, &world).slot, 0);
        let mut back = 0;
        for _ in 0..((t.skill(k).aim.wallbang_s + 1.0) / DT) as u32 {
            back = back.max(tick(&mut b, &t, k, &[], &w, None, true, &world).slot);
        }
        assert_eq!(back, WeaponSlot::Primary.number(), "the fight is over: the main gun");
        assert!(t.sidearm_range_m > 5.0 && t.sidearm_range_m < t.range_m);
    }

    #[test]
    fn aim_angles_look_at_the_point() {
        let eye = Vec3::new(1.0, 1.6, 2.0);
        for at in [Vec3::new(1.0, 1.6, -8.0), Vec3::new(-5.0, 3.0, 7.0), Vec3::new(9.0, 0.2, 2.5)] {
            let (yaw, pitch) = aim_angles(eye, at);
            let d = view_dir(yaw, pitch);
            assert!((d - (at - eye).normalize()).length() < 1e-5, "{at}: {d}");
        }
        assert_eq!(aim_angles(eye, Vec3::new(1.0, 1.6, -8.0)), (0.0, 0.0), "north is yaw 0");
    }

    /// A semi-automatic gun gets taps with pauses, an automatic one bursts; an empty magazine is reloaded (a tap), and
    /// a gun that is not ready does not fire.
    #[test]
    fn it_taps_semi_triggers_and_reloads_when_empty() {
        let d = GameData::embedded();
        let t = BotTuning::embedded();
        let k = BotSkill::Elite;
        let world = CollisionWorld::default();
        let e = [body(7, Vec3::new(0.0, 0.0, -15.0))];
        let mut brain = BotBrain::new(0.0, 0.0, 1);
        let mut w = gun(&d);
        w.fire_mode = FireMode::Semi;
        ticks_to_fire(&mut brain, &t, k, &e, &w, 600).unwrap();
        brain.on_shot(&t, k, &Shot::default());
        let pulls: Vec<bool> =
            (0..60).map(|_| tick(&mut brain, &t, k, &e, &w, None, false, &world).buttons.held(Buttons::FIRE)).collect();
        let taps = pulls.windows(2).filter(|p| !p[0] && p[1]).count();
        assert!(pulls.iter().filter(|p| **p).count() <= taps + 1, "never held two ticks in a row: {pulls:?}");
        let band = t.fire.band(15.0);
        let first = pulls.iter().position(|p| *p).unwrap_or(60);
        assert!(first as f32 * DT >= band.tap_s.0 - DT * 2.0, "a pause between taps ({first} ticks)");
        // Empty: no trigger, a reload tap (also out of sight).
        let loaded = w.loaded as usize;
        w.rounds[loaded] = 0;
        let f = tick(&mut brain, &t, k, &[], &w, None, false, &world);
        assert!(f.buttons.held(Buttons::RELOAD) && !f.buttons.held(Buttons::FIRE));
        assert!(!tick(&mut brain, &t, k, &[], &w, None, false, &world).buttons.held(Buttons::RELOAD), "released");
        // Nothing left anywhere: no reload.
        w.rounds.iter_mut().for_each(|r| *r = 0);
        assert!((0..3).all(|_| !tick(&mut brain, &t, k, &e, &w, None, false, &world).buttons.held(Buttons::RELOAD)));
        // Equipping: hands off the trigger.
        let mut w = gun(&d);
        w.action = WeaponAction::Equipping { left: 5 };
        assert!((0..30).all(|_| !tick(&mut brain, &t, k, &e, &w, None, false, &world).buttons.held(Buttons::FIRE)));
    }

    /// An automatic gun fires in bursts whose length depends on the distance: longer close in, shorter far out.
    #[test]
    fn automatic_bursts_shorten_with_distance() {
        let t = BotTuning::embedded();
        let (near, far) = (t.fire.band(5.0), t.fire.band(50.0));
        assert!(near.auto_burst.0 > far.auto_burst.1, "close: long bursts; far: short ones");
        assert!(near.auto_pause_s.1 <= far.auto_pause_s.0, "and shorter pauses close in");
        assert!(t.fire.band(1e6).to_m >= t.range_m, "the last band covers the furthest fight");
    }

    /// With a launcher a bot lobs: once on target its view is lifted to the arc that drops its grenade near the
    /// target's feet (the host's own flight of that very launch goes off within a few metres of them), and it never
    /// fires at a target too close for the grenade to arm.
    #[test]
    fn a_launcher_bot_lobs_its_grenades_onto_your_feet() {
        use crate::level::Level;
        use crate::throwable::{Launch, ThrowKind, ThrowStyle, predict_launch};
        let d = GameData::embedded();
        let g = &d.throwables.grenade;
        let t = BotTuning::embedded();
        let lob = Lob::of(g);
        let mut level = Level { kill_y: -50.0, ..Default::default() };
        level.world.push(Brush::cuboid(
            Vec3::new(-200.0, -1.0, -200.0),
            Vec3::new(200.0, 0.0, 200.0),
            BrushKind::Solid,
        ));
        let open = CollisionWorld::default();
        let eye = Vec3::new(0.0, 1.6, 0.0);
        for (feet, label) in [(Vec3::new(0.0, 0.0, -15.0), "15 m"), (Vec3::new(-25.0, 0.0, -25.0), "35 m")] {
            let e = [body(7, feet + Vec3::Y * (LOB_BELOW_HEAD_M + 0.2 - 1.65))];
            let mut brain = BotBrain::new(aim_angles(eye, feet).0, 0.0, 1);
            let w = gun(&d);
            let mut fired = None;
            for _ in 0..900 {
                let f = tick(&mut brain, &t, BotSkill::Elite, &e, &w, Some(lob), false, &open);
                if f.buttons.held(Buttons::FIRE) {
                    fired = Some((f.yaw, f.pitch));
                    break;
                }
            }
            let (yaw, pitch) = fired.unwrap_or_else(|| panic!("{label}: it fires"));
            assert!(pitch > aim_angles(eye, feet).1, "{label}: lifted above the line to the feet");
            let (origin, vel) = crate::grenade::launch(g, &CollisionWorld::default(), eye, Vec3::ZERO, yaw, pitch);
            let l = Launch { kind: ThrowKind::Grenade, origin, vel, style: ThrowStyle::Launched, ..Default::default() };
            let path = predict_launch(&d.throwables, &level, &l, DT, 2000);
            let at = path.burst.unwrap_or_else(|| panic!("{label}: it goes off"));
            let miss = Vec2::new(at.x - feet.x, at.z - feet.z).length();
            assert!(miss < 4.0, "{label}: {miss} m from the feet");
        }
        // Too close to arm: it aims but holds fire.
        let e = [body(7, Vec3::new(0.0, 0.0, -(g.arm_m * 0.5)))];
        let mut brain = BotBrain::new(0.0, 0.0, 1);
        let w = gun(&d);
        assert!((0..300).all(|_| {
            !tick(&mut brain, &t, BotSkill::Elite, &e, &w, Some(lob), false, &open).buttons.held(Buttons::FIRE)
        }));
        // The arc itself lands on the feet (no hand in the way): out of reach it throws as far as it can.
        let far = lob.pitch(eye, Vec3::new(0.0, 0.0, -10_000.0));
        assert!((far - (FRAC_PI_4 - lob.lift_rad)).abs() < 1e-5);
    }

    #[test]
    fn out_of_a_fight_it_turns_and_walks_to_the_goal() {
        let t = BotTuning::embedded();
        // Facing north (-Z), the goal 20 m east (+X): it turns right, toward yaw 3/2 pi, and walks east.
        let mut b = BotBrain::new(0.0, 0.2, 1);
        let goal = Vec3::new(20.0, 0.0, 0.0);
        for _ in 0..240 {
            let dir = b.head_for(&t, Vec3::ZERO, goal, 3.0, 1.0 / 60.0).unwrap();
            assert!((dir - Vec3::X).length() < 1e-5);
        }
        assert!((b.view().0 - aim_angles(Vec3::ZERO, Vec3::X).0).abs() < 1e-4, "{}", b.view().0);
        assert!(b.view().1.abs() < 1e-4, "level");
        // Near the goal it stops, and in a fight it leaves the walking to the fight.
        assert_eq!(b.head_for(&t, Vec3::new(18.0, 0.0, 0.0), goal, 3.0, 1.0 / 60.0), None);
        b.target = Some(7);
        assert_eq!(b.head_for(&t, Vec3::ZERO, goal, 3.0, 1.0 / 60.0), None);
    }
}
