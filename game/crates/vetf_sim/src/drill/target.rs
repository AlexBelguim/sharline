//! A drill target: a bot standing on the ground (the standard body's zone hitboxes) or an orb on a side range's wall.
//! [`Target`] is what the wire carries (one replicated entity each); its pose at any tick follows from its spawn tick
//! and [`Motion`]. The client casts its shots at it ([`Target::ray`]); the host checks a claim with the same rewind as
//! a player's ([`TargetAt`], a [`Rewind`]) and then applies the drill's kill rule ([`Toughness`]).

use super::data::KillRule;
use super::motion::Motion;
use crate::GameData;
use crate::combat::{HaloSpec, HaloState, Health, PelletLanded, resolve_pellets};
use crate::data::{AmmoSpec, WeaponSpec};
use crate::gear::HaloChoice;
use crate::hitbox::{Pose, Rewind, ZoneBox, raycast, zone_boxes};
use crate::movement::Stance;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What a target is shaped like.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    /// A bot: the standard body's zone hitboxes (`hitboxes.ron`), standing at its feet.
    Body,
    /// An orb of this radius (m), centred on its position. Any hit is a precise one (it counts as the head).
    Orb { radius: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetState {
    Up,
    /// Downed at this tick (by a head hit or not); it fades, then goes.
    Down {
        tick: u32,
        head: bool,
    },
    /// Up too long: it left at this tick.
    Escaped {
        tick: u32,
    },
}

/// What a grenade-yard dummy took lately, for the readout over it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Readout {
    /// The latest hits, newest first.
    pub lines: Vec<ReadoutLine>,
    /// What it has left: halo shield (all arcs) and health (all zones).
    pub shield: f32,
    pub hp: f32,
    /// [`Readout::IN_SMOKE`], [`Readout::IN_GAS`], [`Readout::BURNING`], [`Readout::STUNNED`].
    pub flags: u8,
}

impl Readout {
    pub const IN_SMOKE: u8 = 1;
    pub const IN_GAS: u8 = 2;
    pub const BURNING: u8 = 4;
    pub const STUNNED: u8 = 8;

    /// Put a hit on top, keeping `max` lines.
    pub fn push(&mut self, line: ReadoutLine, max: usize) {
        self.lines.insert(0, line);
        self.lines.truncate(max.max(1));
    }
}

/// One hit on a dummy: what did it, where, and what it took off the halo and the health.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReadoutLine {
    pub source: Source,
    pub zone: Zone,
    pub shield: f32,
    pub hp: f32,
}

/// What hurt a dummy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Bullet,
    Blast,
    Fire,
    Gas,
    Knife,
    Emp,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Bullet => "BULLET",
            Source::Blast => "FRAG",
            Source::Fire => "FIRE",
            Source::Gas => "GAS",
            Source::Knife => "KNIFE",
            Source::Emp => "EMP",
        }
    }
}

/// A drill target (or a grenade-yard dummy), as the host put it up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// Its claim id ([`super::target_id`]).
    pub id: u64,
    /// The station it belongs to (its index in the map's list).
    pub station: u16,
    /// Who may hit it: the run's owner (everyone else's shots pass through); `None`: anyone (the yard's dummies).
    pub owner: Option<u64>,
    pub shape: Shape,
    /// Its spot: a bot's feet on the floor (the cover's edge for a peeker), an orb's centre.
    pub base: Vec3,
    /// A bot's facing (the sim's yaw: toward the station).
    pub yaw: f32,
    /// Its sideways axis (level, unit): across the shooter's view, or the wall's right.
    pub across: Vec3,
    pub motion: Motion,
    /// The host tick it went up at.
    pub spawn_tick: u32,
    pub state: TargetState,
    /// The halo it wears (0: none; a Player-rule bot's or a dummy's tier), for its look.
    pub armor: u8,
    /// A peeker's cover panel: width and height (m); (0, 0) for none.
    pub cover: (f32, f32),
    /// A dummy's readout.
    pub readout: Option<Readout>,
}

/// Where a target is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetPose {
    /// A bot's feet, an orb's centre.
    pub pos: Vec3,
    pub yaw: f32,
    /// How far a pop-up has risen (1: fully up; 1 for every other motion).
    pub risen: f32,
}

impl Target {
    /// Seconds since its spawn at (fractional) host tick `tick`.
    pub fn age_s(&self, tick: f32, tick_hz: u32) -> f32 {
        (tick - self.spawn_tick as f32) / tick_hz.max(1) as f32
    }

    /// Where it is at (fractional) host tick `tick`.
    pub fn pose_at(&self, tick: f32, tick_hz: u32) -> TargetPose {
        let off = self.motion.offset(self.age_s(tick, tick_hz));
        TargetPose { pos: self.base + self.across * off.across + Vec3::Y * off.up, yaw: self.yaw, risen: off.risen }
    }

    /// The peeker's side of its cover (+1 right along `across`, -1 left).
    pub fn cover_side(&self) -> Option<f32> {
        match self.motion {
            Motion::Peek { side, .. } if self.cover.0 > 0.0 => Some(side),
            _ => None,
        }
    }

    /// A bot's hitbox pose (the standard body, standing).
    pub fn body_pose(&self, pose: &TargetPose) -> Pose {
        Pose::new(pose.pos, pose.yaw, Stance::Stand)
    }

    /// Its zone boxes at a pose (an orb: one cube around it, counted as the head; the host's check inflates it).
    pub fn boxes(&self, data: &GameData, pose: &TargetPose) -> Vec<ZoneBox> {
        match self.shape {
            Shape::Body => zone_boxes(data, &self.body_pose(pose)).collect(),
            Shape::Orb { radius } => {
                vec![ZoneBox { zone: Zone::Head, center: pose.pos, half: Vec3::splat(radius), yaw: 0.0, guard: false }]
            }
        }
    }

    /// Whether a point on it is hidden: below the ground it rises from (a pop-up), or behind its cover panel (a
    /// peeker: on the cover's side of the edge, below the panel's top). Shots there meet the ground or the panel.
    pub fn covered(&self, point: Vec3) -> bool {
        if matches!(self.motion, Motion::Popup { .. }) && point.y < self.base.y {
            return true;
        }
        match self.cover_side() {
            Some(side) => (point - self.base).dot(self.across * side) < 0.0 && point.y < self.base.y + self.cover.1,
            None => false,
        }
    }

    /// Whether `shooter` may hit it.
    pub fn hittable_by(&self, shooter: u64) -> bool {
        self.state == TargetState::Up && self.owner.is_none_or(|o| o == shooter)
    }

    /// The first zone a ray meets on it at (fractional) tick `tick`, within `max` (m), and how far; nothing for a part
    /// it hides ([`Target::covered`]) or once it is no longer up. An orb is a sphere here.
    pub fn ray(
        &self,
        data: &GameData,
        tick: f32,
        tick_hz: u32,
        origin: Vec3,
        dir: Vec3,
        max: f32,
    ) -> Option<(Zone, f32)> {
        if self.state != TargetState::Up {
            return None;
        }
        let pose = self.pose_at(tick, tick_hz);
        let hit = match self.shape {
            Shape::Body => raycast(data, &self.body_pose(&pose), origin, dir, max),
            Shape::Orb { radius } => {
                ray_sphere(origin, dir, pose.pos, radius).filter(|t| *t <= max).map(|t| (Zone::Head, t))
            }
        }?;
        (!self.covered(origin + dir * hit.1)).then_some(hit)
    }
}

/// Where a ray from `origin` along unit `dir` enters a sphere (its distance; 0 from inside).
pub fn ray_sphere(origin: Vec3, dir: Vec3, centre: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - centre;
    let b = oc.dot(dir);
    let c = oc.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    let disc = b * b - c;
    if disc < 0.0 || b > 0.0 {
        return None;
    }
    Some(-b - disc.sqrt())
}

/// A target posed for the host's claim check: its boxes at any past tick from its motion (no history needed).
pub struct TargetAt<'a> {
    pub target: &'a Target,
    pub tick_hz: u32,
}

impl Rewind for TargetAt<'_> {
    fn boxes_at(&self, data: &GameData, tick: f32) -> Option<Vec<ZoneBox>> {
        // Not up yet at that tick (a claim from before it spawned).
        if tick < self.target.spawn_tick as f32 - 1.0 {
            return None;
        }
        Some(self.target.boxes(data, &self.target.pose_at(tick, self.tick_hz)))
    }

    fn speed_at(&self, tick: f32, tick_hz: u32) -> f32 {
        let (a, b) = (self.target.pose_at(tick - 1.0, self.tick_hz), self.target.pose_at(tick + 1.0, self.tick_hz));
        a.pos.distance(b.pos) * tick_hz as f32 / 2.0
    }
}

/// What a hit did to a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitMark {
    /// The zone it landed on (a shotgun shot: the zone that took the most).
    pub zone: Zone,
    /// It went down.
    pub down: bool,
    /// What the halo soaked, and what reached health (Player-rule targets; 0 otherwise).
    pub shield: f32,
    pub hp: f32,
    pub shield_broke: bool,
}

impl HitMark {
    fn plain(zone: Zone, down: bool) -> Self {
        Self { zone, down, shield: 0.0, hp: 0.0, shield_broke: false }
    }
}

/// A Player-rule target's halo and health.
#[derive(Debug, Clone, PartialEq)]
pub struct Vit {
    pub spec: HaloSpec,
    pub halo: HaloState,
    pub health: Health,
}

/// The halo of a deathmatch armor tier (0: no halo; 1-4: `rules.ron`'s tiers on its one core).
pub fn halo_of_tier(data: &GameData, tier: u8) -> HaloSpec {
    if tier == 0 {
        return HaloSpec::NONE;
    }
    let choice = HaloChoice::of_tier(&data.rules.deathmatch_loadout, tier, &data.armor);
    HaloSpec::from_armor(&data.armor.resolve_halo(&choice))
}

/// What it takes to down a target (the host's; never on the wire): its kill rule, the hits so far, and a Player-rule
/// target's halo and health.
#[derive(Debug, Clone, PartialEq)]
pub struct Toughness {
    pub rule: KillRule,
    pub hits: u16,
    pub vit: Option<Vit>,
}

impl Toughness {
    pub fn new(data: &GameData, rule: KillRule, armor: u8) -> Self {
        let vit = (rule == KillRule::Player).then(|| {
            let spec = halo_of_tier(data, armor);
            Vit { spec, halo: HaloState::full(&spec), health: Health::new(data.armor.zone_hp) }
        });
        Self { rule, hits: 0, vit }
    }

    /// A shot's pellets that landed on it (one for a bullet), fired by `weapon` with `ammo`: the drill's kill rule.
    /// `Headshot`: a head pellet downs it, anything else never does. `Player`: the gun's own damage (falloff, zone,
    /// ammo, what walls on the way left of it) through its halo into its health, as on a player.
    pub fn shot(&mut self, data: &GameData, weapon: &WeaponSpec, ammo: &AmmoSpec, pellets: &[PelletLanded]) -> HitMark {
        let head = pellets.iter().any(|p| p.zone == Zone::Head);
        let first = pellets.first().map_or(Zone::Torso, |p| p.zone);
        match self.rule {
            KillRule::AnyHit => HitMark::plain(first, !pellets.is_empty()),
            KillRule::Headshot => HitMark::plain(if head { Zone::Head } else { first }, head),
            KillRule::Hits(n) => {
                self.hits = self.hits.saturating_add(pellets.len() as u16);
                HitMark::plain(first, self.hits >= n)
            }
            KillRule::Player => {
                let Some(v) = self.vit.as_mut() else { return HitMark::plain(first, false) };
                if v.health.dead {
                    return HitMark::plain(first, false);
                }
                let spill = &data.weapons.spill_to_torso;
                let r = resolve_pellets(weapon, ammo, pellets, spill, &v.spec, &mut v.halo, &mut v.health);
                HitMark {
                    zone: r.zone.unwrap_or(first),
                    down: r.killed || v.health.dead,
                    shield: r.absorbed,
                    hp: r.to_hp,
                    shield_broke: r.shield_broke,
                }
            }
        }
    }

    /// Damage on `zone` through the halo first (a grenade's blast, a knife), as on a player.
    pub fn blast(&mut self, data: &GameData, zone: Zone, damage: f32) -> HitMark {
        let Some(v) = self.vit.as_mut() else { return HitMark::plain(zone, self.rule == KillRule::AnyHit) };
        let out =
            crate::grenade::blast_hit(zone, damage, &data.weapons.spill_to_torso, &v.spec, &mut v.halo, &mut v.health);
        HitMark { zone, down: out.died, shield: out.absorbed, hp: out.to_hp, shield_broke: out.shield_broke }
    }

    /// A pulse of fire, as on a player.
    pub fn burn(&mut self, data: &GameData) -> HitMark {
        let fd = &data.throwables.molotov.damage;
        let Some(v) = self.vit.as_mut() else { return HitMark::plain(fd.zone, false) };
        let b = crate::throwable::burn(fd, &data.weapons.spill_to_torso, &v.spec, &mut v.halo, &mut v.health);
        HitMark { zone: fd.zone, down: b.died, shield: b.absorbed, hp: b.to_hp, shield_broke: b.shield_broke }
    }

    /// A pulse of corrosive gas (straight to health), as on a player.
    pub fn corrode(&mut self, data: &GameData) -> HitMark {
        let gd = &data.throwables.gas.damage;
        let Some(v) = self.vit.as_mut() else { return HitMark::plain(gd.zone, false) };
        let b = crate::gas::corrode(gd, &data.weapons.spill_to_torso, &mut v.health);
        HitMark { zone: gd.zone, down: b.died, shield: b.absorbed, hp: b.to_hp, shield_broke: b.shield_broke }
    }

    /// One tick of halo regen (`dt` s).
    pub fn tick(&mut self, dt: f32) {
        if let Some(v) = self.vit.as_mut()
            && !v.health.dead
        {
            v.halo.tick(&v.spec, dt);
        }
    }

    /// Halo shield and health left (all arcs, all zones); zeros without a Player rule.
    pub fn left(&self) -> (f32, f32) {
        self.vit.as_ref().map_or((0.0, 0.0), |v| (v.halo.total(), v.health.hp.iter().map(|(_, h)| h.max(0.0)).sum()))
    }

    pub fn dead(&self) -> bool {
        self.vit.as_ref().is_some_and(|v| v.health.dead)
    }
}
