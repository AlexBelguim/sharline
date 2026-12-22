//! Throwables: smoke grenades and molotovs (item 10b), and the 40 mm grenades launchers fire (playtest round 4,
//! item I; their blast and the launchers are [`crate::grenade`]).
//!
//! - **The hand** ([`ThrowHand`], in the predicted [`crate::items::ItemState`]): a number key equips a grenade;
//!   LMB charges and its release starts an overhand wind-up, RMB throws softly at once. The gun stays down while
//!   selected. The view aims the throw: the grenade leaves the right hand along the view (lifted a little, the same
//!   whatever the charge), so looking up throws high and looking down throws low; the charge sets only how hard
//!   ([`launch_charged`]: a tap is a soft, short lob, a full hold the hardest throw), plus some of the thrower's own
//!   velocity, and the gun comes back up after a recovery. How many each life carries is the loadout's
//!   [`ThrowKit`] (`rules.ron` `throwables`).
//! - **The flight** ([`Projectile`]): a small ball under gravity that bounces off the level (data-driven
//!   restitution and friction) and comes to rest on a floor. A smoke pops after its fuse or once it lies still; a
//!   molotov bursts on its first impact (on a wall, the fire takes the ground below). A 40 mm grenade from a
//!   launcher ([`ThrowStyle::Launched`]) flies a fast arc of its own and goes off on its first impact, a player's
//!   body included ([`ThrowWorld::step_among`]), once armed; before that it is a dud that bounces off.
//! - **The areas** ([`Smoke`], [`Fire`]): a smoke cloud sits on the ground where it popped and grows up and out
//!   from it, holds and thins out, and while dense it hides what is behind it ([`ThrowWorld::sight_blocked`]: bots,
//!   markers), the same ellipsoid its puffs fill on screen. Fire spreads over the ground and burns anyone whose feet
//!   are in it ([`burn`]: the zone's halo arc first, then health). Smoke puts out fire ([`douses`]).
//! - **The EMP and the gas** (throwables round): an EMP canister bounces and rolls like the hand grenade and goes off
//!   on its fuse ([`crate::emp`]: a stun, no damage); a gas canister pops like a smoke and its gas fills the space
//!   around it up to walls and shut doors ([`crate::gas`], [`ThrowWorld::gas_at`]).
//! - **Bullet tunnels** ([`Tunnels`]): a bullet through smoke clears a see-through path for a moment, which then
//!   refills. Visual and local to each client (the host's sight test ignores them); the ring of recent segments
//!   lives here so its ageing is tested with the rest.
//!
//! Everything is deterministic (fixed ticks, no randomness): the host runs the [`ThrowWorld`], and a client flies
//! the same arcs from the host's launch messages (its own throw at once, predicted). Numbers:
//! `game/assets/data/throwables.ron`.

pub mod aim;

use crate::combat::{HaloSpec, HaloState, Health};
use crate::data::SpillToTorso;
use crate::input::{Buttons, MAX_PITCH, view_dir, view_rotation};
use crate::level::Level;
use crate::movement::collision::CollisionWorld;
use crate::weapon::secs_to_ticks;
use crate::zone::Zone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------------------------- kinds and kits

/// What can be thrown (or fired: a 40 mm grenade).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ThrowKind {
    #[default]
    Smoke,
    Molotov,
    /// A grenade that blasts ([`crate::grenade`]) and leaves no area behind: a 40 mm round from a launcher, or the
    /// kill streak's hand grenade (the same blast, on a fuse).
    Grenade,
    /// The throwing knife (sidearms round): thrown fast and flat, end over end ([`KnifeSpec`]); it hurts the first body
    /// it meets, then lies on the ground until someone picks it up ([`crate::interact`]). In hand, RMB slashes.
    Knife,
    /// The EMP grenade (throwables round): on its fuse, a pulse that stuns the robots in reach ([`crate::emp`]).
    Emp,
    /// The corrosive gas grenade (throwables round): nanite gas that fills the space it pops in up to walls and shut
    /// doors and eats the plating of whoever is in it ([`crate::gas`]).
    Gas,
}

impl ThrowKind {
    /// The kinds the hand throws, in the grenade wheel's order (and the enum's: [`Self::index`]).
    pub const ALL: [ThrowKind; 6] =
        [ThrowKind::Smoke, ThrowKind::Molotov, ThrowKind::Grenade, ThrowKind::Knife, ThrowKind::Emp, ThrowKind::Gas];

    /// Its throw key's bit in [`Buttons`] (0 for the knife, the EMP and the gas: the wheels pick them,
    /// [`encode_throw_pick`]).
    pub fn button(self) -> u16 {
        match self {
            ThrowKind::Smoke => Buttons::THROW_SMOKE,
            ThrowKind::Molotov => Buttons::THROW_MOLOTOV,
            ThrowKind::Grenade => Buttons::THROW_GRENADE,
            ThrowKind::Knife | ThrowKind::Emp | ThrowKind::Gas => 0,
        }
    }

    /// The HUD's word for it.
    pub fn label(self) -> &'static str {
        match self {
            ThrowKind::Smoke => "SMOKE",
            ThrowKind::Molotov => "MOLOTOV",
            ThrowKind::Grenade => "GRENADE",
            ThrowKind::Knife => "SPIKE",
            ThrowKind::Emp => "EMP",
            ThrowKind::Gas => "GAS",
        }
    }

    /// Its place in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A throwable picked on a wheel, as [`crate::input::InputFrame::throw_pick`] carries it: 1 + the kind's index, with
/// [`crate::input::THROW_QUICK`] to throw it at once.
pub fn encode_throw_pick(kind: ThrowKind, quick: bool) -> u8 {
    (kind.index() as u8 + 1) | if quick { crate::input::THROW_QUICK } else { 0 }
}

/// The inverse of [`encode_throw_pick`]: the kind and whether to throw it at once (`None`: no pick, or no such kind).
pub fn decode_throw_pick(pick: u8) -> Option<(ThrowKind, bool)> {
    let quick = pick & crate::input::THROW_QUICK != 0;
    let i = (pick & !crate::input::THROW_QUICK).checked_sub(1)?;
    ThrowKind::ALL.get(i as usize).map(|k| (*k, quick))
}

/// Throwables carried: how many of each (a life's share, `rules.ron` `throwables`; hand grenades come from kill
/// streaks; knives are picked up again).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct ThrowKit {
    pub smoke: u8,
    pub molotov: u8,
    #[serde(default)]
    pub grenade: u8,
    #[serde(default)]
    pub knife: u8,
    #[serde(default)]
    pub emp: u8,
    #[serde(default)]
    pub gas: u8,
}

impl ThrowKit {
    pub fn get(&self, kind: ThrowKind) -> u8 {
        match kind {
            ThrowKind::Smoke => self.smoke,
            ThrowKind::Molotov => self.molotov,
            ThrowKind::Grenade => self.grenade,
            ThrowKind::Knife => self.knife,
            ThrowKind::Emp => self.emp,
            ThrowKind::Gas => self.gas,
        }
    }

    fn slot(&mut self, kind: ThrowKind) -> &mut u8 {
        match kind {
            ThrowKind::Smoke => &mut self.smoke,
            ThrowKind::Molotov => &mut self.molotov,
            ThrowKind::Grenade => &mut self.grenade,
            ThrowKind::Knife => &mut self.knife,
            ThrowKind::Emp => &mut self.emp,
            ThrowKind::Gas => &mut self.gas,
        }
    }

    /// One more knife, up to `max` (a pick-up): whether there was room.
    pub fn pick_up_knife(&mut self, max: u8) -> bool {
        if self.knife >= max {
            return false;
        }
        self.knife += 1;
        true
    }

    /// Take one, if any is left.
    pub fn take(&mut self, kind: ThrowKind) -> bool {
        let n = self.slot(kind);
        if *n == 0 {
            return false;
        }
        *n -= 1;
        true
    }

    /// One more (a kill streak's grenade).
    pub fn add(&mut self, kind: ThrowKind) {
        let n = self.slot(kind);
        *n = n.saturating_add(1);
    }

    pub fn total(&self) -> u32 {
        ThrowKind::ALL.iter().map(|k| self.get(*k) as u32).sum()
    }
}

// ---------------------------------------------------------------------------------------------- data

/// `throwables.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThrowablesFile {
    pub throw: ThrowSpec,
    pub projectile: ProjectileSpec,
    pub smoke: SmokeSpec,
    pub molotov: MolotovSpec,
    /// The 40 mm grenade, its blast and the UGL.
    pub grenade: crate::grenade::GrenadeSpec,
    /// The throwing knife: its throw, flight, damage, slash and how many a player carries.
    pub knife: KnifeSpec,
    /// The EMP grenade's pulse and stun.
    pub emp: crate::emp::EmpSpec,
    /// The corrosive gas grenade's volume, life and corrosion.
    pub gas: crate::gas::GasSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThrowSpec {
    pub windup_s: f32,
    pub recover_s: f32,
    pub speed_mps: f32,
    pub lift_deg: f32,
    pub inherit: f32,
    pub charge_s: f32,
    pub charge_tap_s: f32,
    /// A full charge throws this many times as fast as a tap (`speed_mps`); the direction stays the view's.
    pub charged_speed_mult: f32,
    pub underhand_speed_mult: f32,
    pub underhand_lift_deg: f32,
    /// From the eye in view space: right, up, forward (m).
    pub hand: (f32, f32, f32),
    /// A tap of the grenade wheel throws the last-picked kind at once, overhand, at this charge (0 a tap's lob .. 1 a
    /// full charge).
    pub quick_charge: f32,
    /// The worked-out throw ([`aim::solve_throw`]).
    pub aim: aim::AimSpec,
}

/// The throwing knife (`throwables.ron` `knife`; sidearms round, DESIGN_DELTAS.md).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KnifeSpec {
    /// The throw leaves the hand straight along the view lifted by `lift_deg`, this fast, plus the hand's `inherit`
    /// of the thrower's velocity (`throw.inherit`). A knife is never charged.
    pub speed_mps: f32,
    pub lift_deg: f32,
    /// Its own gravity: a fast, flat arc.
    pub gravity: f32,
    pub radius_m: f32,
    /// Stuck in a wall or a floor, its balance point stands this far off the surface (the look).
    pub stuck_m: f32,
    /// From the press to the release, and from the release until the gun is back up (the knife's own, shorter than
    /// a grenade's).
    pub windup_s: f32,
    pub recover_s: f32,
    /// Still flying after this long it is gone.
    pub max_flight_s: f32,
    /// Off a wall it clatters down: the share of its speed into the wall it keeps, and of its speed along it.
    pub restitution: f32,
    pub friction: f32,
    /// Damage of a thrown knife by the zone it lands on, through the halo arc first (like a blast) and then health.
    pub damage: crate::zone::ZoneTable<f32>,
    /// End over end, turns a second (the look; the flight model spins about its balance point).
    pub spin_rps: f32,
    /// Most knives a player carries (picking one up stops there).
    pub carry_max: u8,
    /// The slash (RMB with the knife in hand).
    pub slash: SlashSpec,
    /// What a spike that gets through the shield does to its victim's link.
    pub link_cut: LinkCutSpec,
}

/// The link spike's temporary cut (DESIGN_DELTAS.md section 121): the EMP's stun ([`crate::player::Wounds::jam`], so
/// the jetpack jams, the robot slows, its view sways and its HUD breaks up), shorter, and only when the spike got past
/// the shield and hurt the body. It always wears off.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinkCutSpec {
    /// The stun's strength (0..1, of `emp.slow` and `emp.sway_deg`).
    pub power: f32,
    /// How long a thrown spike cuts the link (it stays in the body that long, then drops), and a stab (s).
    pub thrown_s: f32,
    pub stab_s: f32,
}

/// A knife slash: it takes `total_s`, lands `hit_s` into it on the first enemy within `range_m` of the eye along the
/// view (or `fan_deg` either side of it), for `damage` on the zone it meets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlashSpec {
    pub total_s: f32,
    pub hit_s: f32,
    pub range_m: f32,
    pub fan_deg: f32,
    pub damage: crate::zone::ZoneTable<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProjectileSpec {
    pub radius_m: f32,
    pub gravity: f32,
    pub restitution: f32,
    pub friction: f32,
    pub rest_speed_mps: f32,
    pub max_flight_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SmokeSpec {
    pub fuse_s: f32,
    /// Full-charge fuse; interpolation prevents a longer throw popping prematurely in flight.
    pub charged_fuse_s: f32,
    /// The cloud is a low dome on the ground: this radius across at the ground (at full size).
    pub radius_m: f32,
    /// The dome's height (at full size).
    pub height_m: f32,
    /// A smoke popping in the air settles onto ground up to this far below it; with none, the cloud's base is
    /// this far below where it popped.
    pub lift_m: f32,
    /// The dome reaches this far below its base too (it follows lower ground: a slope, a dip), for sight and look.
    #[serde(default)]
    pub skirt_m: f32,
    /// It spreads out along the ground over `grow_s` and rises (slower) over `rise_s`.
    pub grow_s: f32,
    #[serde(default = "default_rise_s")]
    pub rise_s: f32,
    pub hold_s: f32,
    pub fade_s: f32,
    pub sight_min_density: f32,
    pub sight_chord_m: f32,
    pub douse_overlap_m: f32,
}

fn default_rise_s() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MolotovSpec {
    pub ground_drop_m: f32,
    pub radius_m: f32,
    pub spread_s: f32,
    pub burn_s: f32,
    pub height_m: f32,
    /// The fire follows the ground down to this far below its burst point (a slope, a step down): flames show and
    /// feet burn there; lower ground (a drop) neither. Upward it reaches `height_m` (a ledge, a crate top).
    #[serde(default = "default_follow_m")]
    pub follow_m: f32,
    pub damage: FireDamage,
}

fn default_follow_m() -> f32 {
    0.5
}

/// Burn damage, through the usual halo and health rules.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FireDamage {
    pub dps: f32,
    pub pulse_s: f32,
    pub zone: Zone,
    /// The share of each pulse the zone's halo arc takes while it holds (0..1; 1: all of it, as a bullet's, so the
    /// arc goes first and health after). The rest of a pulse, and every pulse once the arc is empty, burns health.
    pub shield_soak: f32,
}

impl ThrowablesFile {
    /// Every number finite and in range.
    pub fn validate(&self) -> Result<(), String> {
        let (t, p, s, m) = (&self.throw, &self.projectile, &self.smoke, &self.molotov);
        let all = [
            t.windup_s,
            t.recover_s,
            t.speed_mps,
            t.lift_deg,
            t.inherit,
            t.charge_s,
            t.charge_tap_s,
            t.charged_speed_mult,
            t.underhand_speed_mult,
            t.underhand_lift_deg,
            t.hand.0,
            t.hand.1,
            t.hand.2,
            t.aim.max_range_m,
            t.aim.arc_deg,
            t.aim.low_arc_deg,
            t.aim.min_speed_mps,
            t.aim.close_m,
            t.aim.blocked_m,
            p.radius_m,
            p.gravity,
            p.restitution,
            p.friction,
            p.rest_speed_mps,
            p.max_flight_s,
            s.fuse_s,
            s.charged_fuse_s,
            s.radius_m,
            s.height_m,
            s.lift_m,
            s.skirt_m,
            s.rise_s,
            s.grow_s,
            s.hold_s,
            s.fade_s,
            s.sight_min_density,
            s.sight_chord_m,
            s.douse_overlap_m,
            m.ground_drop_m,
            m.radius_m,
            m.spread_s,
            m.burn_s,
            m.height_m,
            m.follow_m,
            m.damage.dps,
            m.damage.pulse_s,
            m.damage.shield_soak,
        ];
        if all.iter().any(|x| !x.is_finite()) {
            return Err("throwables.ron: every number must be finite".into());
        }
        let positive = [
            t.speed_mps,
            t.charge_s,
            t.charged_speed_mult,
            t.underhand_speed_mult,
            p.radius_m,
            p.gravity,
            p.max_flight_s,
            s.fuse_s,
            s.radius_m,
            s.height_m,
            s.grow_s,
            s.rise_s,
            m.radius_m,
            m.burn_s,
            m.height_m,
            m.damage.pulse_s,
        ];
        if positive.iter().any(|x| *x <= 0.0) {
            return Err("throwables.ron: speeds, sizes, gravity, fuse, growth, burn and pulse must be above 0".into());
        }
        let shares = [p.restitution, p.friction, t.inherit, s.sight_min_density, m.damage.shield_soak];
        if shares.iter().any(|x| !(0.0..=1.0).contains(x)) {
            return Err(
                "throwables.ron: restitution, friction, inherit, sight_min_density, shield_soak within 0..1".into()
            );
        }
        if t.charged_speed_mult < 1.0
            || t.underhand_speed_mult > 1.0
            || s.charged_fuse_s < s.fuse_s
            || s.charged_fuse_s > p.max_flight_s
            || t.charge_tap_s < 0.0
            || t.charge_tap_s >= t.charge_s
        {
            return Err(
                "throwables.ron: charged speed >=1, underhand speed <=1, charged fuse within base..max flight".into()
            );
        }
        if !(self.grenade.fuse_s > 0.0 && self.grenade.fuse_s <= p.max_flight_s) {
            return Err("throwables.ron: the hand grenade's fuse_s within (0, projectile max_flight_s]".into());
        }
        if t.windup_s < 0.0 || t.recover_s < 0.0 || s.hold_s < 0.0 || s.fade_s < 0.0 || m.spread_s < 0.0 {
            return Err("throwables.ron: times must not be negative".into());
        }
        if !(0.0..=1.0).contains(&t.quick_charge) {
            return Err("throwables.ron: throw.quick_charge within 0..1".into());
        }
        let k = &self.knife;
        let knife = [
            k.speed_mps,
            k.lift_deg,
            k.gravity,
            k.radius_m,
            k.stuck_m,
            k.windup_s,
            k.recover_s,
            k.max_flight_s,
            k.restitution,
            k.friction,
            k.spin_rps,
            k.slash.total_s,
            k.slash.hit_s,
            k.slash.range_m,
            k.slash.fan_deg,
        ];
        let damage: Vec<f32> = Zone::ALL.iter().flat_map(|z| [k.damage[*z], k.slash.damage[*z]]).collect();
        if knife.iter().any(|x| !x.is_finite()) || damage.iter().any(|d| !(d.is_finite() && *d >= 0.0)) {
            return Err("throwables.ron: every knife number finite, its damage 0 or more".into());
        }
        let cut = &k.link_cut;
        if ![cut.power, cut.thrown_s, cut.stab_s].iter().all(|x| x.is_finite() && *x >= 0.0) || cut.power > 1.0 {
            return Err("throwables.ron: knife.link_cut power within 0..1, its times 0 or more".into());
        }
        let knife_ok = k.speed_mps > 0.0
            && k.gravity >= 0.0
            && k.radius_m > 0.0
            && k.windup_s > 0.0
            && k.recover_s >= 0.0
            && k.max_flight_s > 0.0
            && (0.0..=1.0).contains(&k.restitution)
            && (0.0..=1.0).contains(&k.friction)
            && k.carry_max > 0
            && k.slash.total_s > 0.0
            && (0.0..=k.slash.total_s).contains(&k.slash.hit_s)
            && k.slash.range_m > 0.0
            && (0.0..90.0).contains(&k.slash.fan_deg);
        if !knife_ok {
            return Err(
                "throwables.ron: knife speed, radius, windup, flight, slash time and range above 0; restitution \
                        and friction within 0..1; the slash lands inside it; at least one knife carried"
                    .into(),
            );
        }
        if m.damage.dps < 0.0
            || m.ground_drop_m < 0.0
            || m.follow_m < 0.0
            || s.douse_overlap_m < 0.0
            || s.sight_chord_m < 0.0
            || s.skirt_m < 0.0
        {
            return Err(
                "throwables.ron: dps, ground_drop_m, follow_m, douse_overlap_m, sight_chord_m and skirt_m must be 0 or \
                 more"
                    .into(),
            );
        }
        self.emp.validate()?;
        self.gas.validate()?;
        self.grenade.validate()
    }
}

// ---------------------------------------------------------------------------------------------- the hand

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThrowStyle {
    #[default]
    Overhand,
    Underhand,
    /// Fired from a launcher (a 40 mm grenade): an impact fuse that arms in flight ([`crate::grenade`]).
    Launched,
    /// The robot worked it out: thrown to end up where the view points ([`aim::solve_throw`]).
    Aimed,
}

/// A throw winding up: what, and the ticks until it leaves the hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Windup {
    pub kind: ThrowKind,
    pub left: u16,
    pub style: ThrowStyle,
    /// Normalised charge (0..=u16::MAX), derived from authoritative held ticks.
    pub charge: u16,
}

/// Throwables in hand: how many are left this life, a throw in progress, and the throw counter. Predicted by
/// the owner like the rest of [`crate::items::ItemState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ThrowHand {
    pub left: ThrowKit,
    pub selected: Option<ThrowKind>,
    pub charge_ticks: u16,
    /// A click used for a grenade cannot later fire/aim the restored gun while still held.
    pub block_mouse: bool,
    pub windup: Option<Windup>,
    /// Ticks until the gun comes back up after a throw.
    pub recover: u16,
    /// Throws so far this life: a throw's number (with its thrower) names its grenade on the host and every
    /// client.
    pub seq: u16,
    /// Last tick's buttons: selection and click edges are replayed correctly after prediction rollback.
    pub keys: u16,
    /// Ticks left in a knife slash (RMB with the knife in hand; 0: none). The knife stays in hand through it.
    #[serde(default)]
    pub slash: u16,
}

/// What the hand did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HandEvents {
    pub started: Option<ThrowKind>,
    /// A grenade left the hand: its kind and number.
    pub released: Option<(ThrowKind, u16, ThrowStyle, u16)>,
    /// A knife slash began (its sound and the swing).
    pub slash_started: bool,
    /// A knife slash lands this tick: the host looks for what it meets.
    pub slashed: bool,
}

impl ThrowHand {
    pub fn new(kit: ThrowKit) -> Self {
        Self { left: kit, ..Default::default() }
    }

    /// Winding up, recovering or slashing: the gun is down.
    pub fn busy(&self) -> bool {
        self.selected.is_some() || self.windup.is_some() || self.recover > 0 || self.slash > 0
    }

    pub fn charge_fraction(&self, spec: &ThrowSpec, tick_hz: u32) -> f32 {
        if let Some(w) = self.windup {
            return w.charge as f32 / u16::MAX as f32;
        }
        let tap = secs_to_ticks(spec.charge_tap_s, tick_hz);
        let full = secs_to_ticks(spec.charge_s, tick_hz).max(tap + 1);
        (self.charge_ticks.saturating_sub(tap) as f32 / (full - tap) as f32).min(1.0)
    }

    fn release(
        &mut self,
        kind: ThrowKind,
        style: ThrowStyle,
        charge: u16,
        spec: &ThrowSpec,
        knife: Option<&KnifeSpec>,
        hz: u32,
    ) -> HandEvents {
        self.selected = None;
        self.charge_ticks = 0;
        if !self.left.take(kind) {
            return HandEvents::default();
        }
        self.seq = self.seq.wrapping_add(1);
        let recover = match knife.filter(|_| kind == ThrowKind::Knife) {
            Some(k) => k.recover_s,
            None => spec.recover_s,
        };
        self.recover = secs_to_ticks(recover, hz);
        self.block_mouse = true;
        HandEvents { released: Some((kind, self.seq, style, charge)), ..Default::default() }
    }

    /// Start the overhand wind-up of `kind` at `charge` (the knife's own, shorter wind-up for a knife).
    fn wind_up(&mut self, kind: ThrowKind, charge: u16, spec: &ThrowSpec, knife: Option<&KnifeSpec>, hz: u32) {
        let windup = match knife.filter(|_| kind == ThrowKind::Knife) {
            Some(k) => k.windup_s,
            None => spec.windup_s,
        };
        self.charge_ticks = 0;
        self.selected = None;
        self.windup =
            Some(Windup { kind, style: ThrowStyle::Overhand, charge, left: secs_to_ticks(windup, hz).max(1) });
        self.block_mouse = true;
    }

    /// Advance one tick. `can_start`: the hands are free (the gun idle, no item in use, not mantling).
    pub fn step(&mut self, spec: &ThrowSpec, buttons: Buttons, can_start: bool, tick_hz: u32) -> HandEvents {
        self.step_with(spec, None, buttons, 0, can_start, tick_hz)
    }

    /// [`Self::step`] with the knife's numbers and a throwable picked on a wheel this tick (`pick`, see
    /// [`encode_throw_pick`]): a pick takes that kind in hand (if any is left; it is no toggle), a quick pick throws it
    /// at once, overhand at `quick_charge` (a knife: its own throw).
    ///
    /// With the knife in hand, LMB throws it (a press is enough: a knife is never charged) and RMB slashes
    /// (`knife.slash`): the knife stays in hand, and [`HandEvents::slashed`] comes `hit_s` into the slash.
    pub fn step_with(
        &mut self,
        spec: &ThrowSpec,
        knife: Option<&KnifeSpec>,
        buttons: Buttons,
        pick: u8,
        can_start: bool,
        tick_hz: u32,
    ) -> HandEvents {
        let mut ev = HandEvents::default();
        let keys = buttons.0;
        let pressed = keys & !self.keys;
        self.keys = keys;
        if keys & (Buttons::FIRE | Buttons::ADS) == 0 {
            self.block_mouse = false;
        }
        // A slash plays out (nothing cancels it); it lands `hit_s` in.
        if self.slash > 0 {
            self.slash -= 1;
            if let Some(s) = knife.map(|k| k.slash) {
                let total = secs_to_ticks(s.total_s, tick_hz).max(1);
                let hit = secs_to_ticks(s.hit_s, tick_hz).min(total);
                ev.slashed = self.slash == total - hit;
            }
            return ev;
        }
        if self.windup.is_none() && (buttons.held(Buttons::THROW_CANCEL) || buttons.held(Buttons::RELOAD)) {
            self.selected = None;
            self.charge_ticks = 0;
            // A release already committed to the overhand animation is not cancellable.
            self.block_mouse |= keys & (Buttons::FIRE | Buttons::ADS) != 0;
            self.recover = self.recover.saturating_sub(1);
            return ev;
        }
        if let Some(w) = &mut self.windup {
            w.left = w.left.saturating_sub(1);
            if w.left == 0 {
                let (kind, style, charge) = (w.kind, w.style, w.charge);
                self.windup = None;
                ev = self.release(kind, style, charge, spec, knife, tick_hz);
            }
            return ev;
        }
        if self.recover > 0 {
            self.recover -= 1;
            return ev;
        }
        if !can_start {
            if self.selected.is_some() {
                self.selected = None;
                self.charge_ticks = 0;
                self.block_mouse |= keys & (Buttons::FIRE | Buttons::ADS) != 0;
            }
            return ev;
        }
        // A wheel's pick: take it in hand, or (a tap) throw it at once.
        if let Some((kind, quick)) = decode_throw_pick(pick).filter(|(k, _)| self.left.get(*k) > 0) {
            if quick {
                let charge = (spec.quick_charge.clamp(0.0, 1.0) * u16::MAX as f32).round() as u16;
                self.wind_up(kind, charge, spec, knife, tick_hz);
                ev.started = Some(kind);
            } else {
                self.selected = Some(kind);
                self.charge_ticks = 0;
            }
            return ev;
        }
        if let Some(kind) =
            ThrowKind::ALL.into_iter().find(|k| k.button() != 0 && pressed & k.button() != 0 && self.left.get(*k) > 0)
        {
            self.selected = if self.selected == Some(kind) { None } else { Some(kind) };
            self.charge_ticks = 0;
            self.block_mouse |= self.selected.is_none() && keys & (Buttons::FIRE | Buttons::ADS) != 0;
            return ev; // The number key only equips; a click on that same tick cannot throw.
        }
        // The knife in hand: LMB throws it, RMB slashes.
        if self.selected == Some(ThrowKind::Knife) {
            if pressed & Buttons::FIRE != 0 && !self.block_mouse {
                self.wind_up(ThrowKind::Knife, u16::MAX, spec, knife, tick_hz);
                ev.started = Some(ThrowKind::Knife);
            } else if pressed & Buttons::ADS != 0
                && let Some(k) = knife
            {
                self.slash = secs_to_ticks(k.slash.total_s, tick_hz).max(1);
                self.block_mouse = true;
                ev.slash_started = true;
                // A slash that lands at once.
                if k.slash.hit_s <= 0.0 {
                    ev.slashed = true;
                }
            }
            return ev;
        }
        if let Some(kind) = self.selected {
            if pressed & Buttons::ADS != 0 {
                return self.release(kind, ThrowStyle::Underhand, 0, spec, knife, tick_hz);
            }
            if buttons.held(Buttons::FIRE) && (pressed & Buttons::FIRE != 0 || self.charge_ticks > 0) {
                self.charge_ticks =
                    self.charge_ticks.saturating_add(1).min(secs_to_ticks(spec.charge_s, tick_hz).max(1));
            } else if !buttons.held(Buttons::FIRE) && self.charge_ticks > 0 {
                let charge = (self.charge_fraction(spec, tick_hz) * u16::MAX as f32).round() as u16;
                self.charge_ticks = 0;
                self.selected = None;
                self.windup = Some(Windup {
                    kind,
                    style: ThrowStyle::Aimed,
                    charge,
                    left: secs_to_ticks(spec.windup_s, tick_hz).max(1),
                });
                self.block_mouse = true;
                ev.started = Some(kind);
            }
        }
        ev
    }
}

/// A grenade leaving the hand.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Launch {
    pub kind: ThrowKind,
    pub seq: u16,
    pub origin: Vec3,
    pub vel: Vec3,
    pub style: ThrowStyle,
    pub charge: u16,
    pub team: Option<crate::level::Team>,
}

/// A throw from the hand. The view aims it: it leaves along the view lifted by `lift_deg`, whatever the charge, so
/// looking up throws high and looking down throws low. The charge (normalised, from the ticks LMB was held) sets
/// only how hard: a tap is the soft, short lob at `speed_mps`, a full charge `charged_speed_mult` times as fast, in
/// between in proportion. The underhand toss (RMB) is softer still and flatter. The host and the thrower's
/// prediction derive the same velocity from the same held ticks, never from a client-supplied strength. (A
/// launcher's 40 mm grenade has its own fixed muzzle speed: [`crate::grenade::launch`].)
#[allow(clippy::too_many_arguments)]
pub fn launch_charged(
    spec: &ThrowSpec,
    world: &CollisionWorld,
    eye: Vec3,
    body_vel: Vec3,
    yaw: f32,
    pitch: f32,
    style: ThrowStyle,
    charge: u16,
) -> (Vec3, Vec3) {
    let mut tuned = *spec;
    tuned.speed_mps = throw_speed(spec, style, charge);
    if style == ThrowStyle::Underhand {
        tuned.lift_deg = spec.underhand_lift_deg;
    }
    launch(&tuned, world, eye, body_vel, yaw, pitch)
}

/// A knife's throw: from the hand like a grenade, but straight along the view lifted by the knife's `lift_deg`, at
/// the knife's own `speed_mps` (never charged), plus the hand's `inherit` of the thrower's velocity.
pub fn launch_knife(
    t: &ThrowablesFile,
    world: &CollisionWorld,
    eye: Vec3,
    body_vel: Vec3,
    yaw: f32,
    pitch: f32,
) -> (Vec3, Vec3) {
    let tuned = ThrowSpec { speed_mps: t.knife.speed_mps, lift_deg: t.knife.lift_deg, ..t.throw };
    launch(&tuned, world, eye, body_vel, yaw, pitch)
}

/// What a knife slash from `eye` along the view (`yaw`, `pitch`) meets: the nearest hitbox of `targets` (each a player
/// and their pose) within the slash's `range_m` on the view ray or `fan_deg` either side of it, not behind a wall.
/// (player, zone, distance). The host's check (it sees everyone where they are now).
pub fn slash_target(
    data: &crate::GameData,
    level: &Level,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    targets: &[(u64, crate::hitbox::Pose)],
) -> Option<(u64, Zone, f32)> {
    let s = &data.throwables.knife.slash;
    let fan = s.fan_deg.to_radians();
    [0.0, -fan, fan]
        .iter()
        .filter_map(|dy| {
            let dir = view_dir(yaw + dy, pitch);
            let wall = level.world.raycast(eye, dir, s.range_m).map_or(s.range_m, |(d, _)| d);
            targets
                .iter()
                .filter_map(|(id, pose)| {
                    crate::hitbox::raycast(data, pose, eye, dir, wall).map(|(zone, t)| (*id, zone, t))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// How fast a throw leaves the hand: a tap's `speed_mps` up to a full charge's `charged_speed_mult` times it; an
/// underhand toss `underhand_speed_mult` of a tap.
pub fn throw_speed(spec: &ThrowSpec, style: ThrowStyle, charge: u16) -> f32 {
    let c = charge as f32 / u16::MAX as f32;
    match style {
        ThrowStyle::Underhand => spec.speed_mps * spec.underhand_speed_mult,
        ThrowStyle::Overhand | ThrowStyle::Launched | ThrowStyle::Aimed => {
            spec.speed_mps * (1.0 + (spec.charged_speed_mult - 1.0) * c)
        }
    }
}

/// Where a throw leaves from and how fast: from the hand (in view space from the `eye`; from the eye itself when
/// the hand is inside a wall), along the view lifted by `lift_deg`, plus `inherit` of the thrower's velocity.
pub fn launch(
    spec: &ThrowSpec,
    world: &CollisionWorld,
    eye: Vec3,
    body_vel: Vec3,
    yaw: f32,
    pitch: f32,
) -> (Vec3, Vec3) {
    let (r, u, f) = spec.hand;
    let hand = eye + view_rotation(yaw, pitch) * Vec3::new(r, u, -f);
    let origin = if world.trace_throwable(eye, hand, Vec3::ZERO).hit() { eye } else { hand };
    let aim = view_dir(yaw, (pitch + spec.lift_deg.to_radians()).clamp(-MAX_PITCH, MAX_PITCH));
    (origin, aim * spec.speed_mps + body_vel * spec.inherit)
}

// ---------------------------------------------------------------------------------------------- the flight

/// Names a grenade (and the area it makes) on the host and on every client: the thrower and their throw number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ThrowId {
    pub owner: u64,
    pub seq: u16,
}

/// A grenade in the air (or lying on the ground, a smoke waiting for its fuse).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    pub id: ThrowId,
    pub kind: ThrowKind,
    pub pos: Vec3,
    pub vel: Vec3,
    /// Ticks since the throw.
    pub age: u32,
    pub resting: bool,
    pub charge: u16,
    /// Fired from a launcher: a 40 mm round's flight and impact fuse (`grenade` in `throwables.ron`).
    pub launched: bool,
    /// How far it has flown (m): a launched grenade arms at `grenade.arm_m`.
    pub travelled: f32,
    /// A launched grenade that met something before it armed: it never goes off.
    pub dud: bool,
    /// The player whose body it met, if any.
    pub struck: Option<u64>,
    /// A link spike standing in the body it met ([`ThrowWorld::stick`]): the ticks until it drops, and where it is
    /// from their feet.
    pub held: Option<(u32, Vec3)>,
    /// The way a link spike's point went into the wall or floor it stands in (zero: it lies loose).
    pub tip: Vec3,
}

/// What a grenade did this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Flight {
    Flying,
    /// It bounced off something, hitting it at `speed` (m/s into the surface).
    Bounced {
        at: Vec3,
        speed: f32,
    },
    /// It went off: a smoke pops, a molotov bursts. `at` is the ground point the area grows from. A knife has come to
    /// rest at `at` (where its pick-up lies).
    Burst {
        at: Vec3,
    },
    /// A knife met `body` (a player's) at `at`: it hurts them once and drops off.
    Hit {
        at: Vec3,
        body: u64,
    },
    /// It fell out of the map.
    Lost,
}

/// A bounce this soft makes no sound.
const QUIET_BOUNCE_MPS: f32 = 1.0;

/// A 40 mm grenade goes off this far off the surface it hit (m), so its blast's sight lines start in the open.
const BLAST_OFF_SURFACE_M: f32 = 0.05;

/// A link spike that meets a surface at least this squarely (the cosine to its normal, about 70 degrees off it) sticks.
const STICK_COS: f32 = 0.34;

/// The spacing of the points a launched grenade's move is tested against bodies at (m).
const BODY_TEST_STEP_M: f32 = 0.1;

/// The first body (not `owner`'s) a ball of radius `r` meets moving from `a` to `b`: the share of the move at the
/// contact and the body's player.
fn first_body(owner: u64, a: Vec3, b: Vec3, r: f32, bodies: &[crate::grenade::Body]) -> Option<(f32, u64)> {
    if bodies.is_empty() {
        return None;
    }
    let n = ((a.distance(b) / BODY_TEST_STEP_M).ceil() as usize).clamp(1, 256);
    (0..=n).find_map(|i| {
        let t = i as f32 / n as f32;
        let p = a.lerp(b, t);
        bodies.iter().find(|body| body.id != owner && body.distance(p) <= r).map(|body| (t, body.id))
    })
}

impl Projectile {
    pub fn new(id: ThrowId, l: &Launch) -> Self {
        Self {
            id,
            kind: l.kind,
            pos: l.origin,
            vel: l.vel,
            age: 0,
            resting: false,
            charge: l.charge,
            launched: l.style == ThrowStyle::Launched,
            travelled: 0.0,
            dud: false,
            struck: None,
            held: None,
            tip: Vec3::ZERO,
        }
    }

    /// Advance one tick of `dt` seconds through the level alone (no bodies).
    pub fn step(&mut self, data: &ThrowablesFile, level: &Level, dt: f32) -> Flight {
        self.step_among(data, level, &[], dt)
    }

    /// Advance one tick of `dt` seconds; a launched grenade also meets the players' `bodies` (never its shooter's).
    pub fn step_among(
        &mut self,
        data: &ThrowablesFile,
        level: &Level,
        bodies: &[crate::grenade::Body],
        dt: f32,
    ) -> Flight {
        let p = &data.projectile;
        self.age += 1;
        if self.pos.y < level.kill_y {
            return Flight::Lost;
        }
        if self.launched {
            return self.step_launched(data, level, bodies, dt);
        }
        if self.kind == ThrowKind::Knife {
            return self.step_knife(&data.knife, level, bodies, dt);
        }
        let flight_s = self.age as f32 * dt;
        let mut out = Flight::Flying;
        if !self.resting {
            let half = Vec3::splat(p.radius_m);
            self.vel.y -= p.gravity * dt;
            let mut left = 1.0f32;
            for _ in 0..4 {
                let end = self.pos + self.vel * dt * left;
                let tr = level.world.trace_throwable(self.pos, end, half);
                if !tr.hit() {
                    self.pos = end;
                    break;
                }
                self.pos = tr.end;
                left *= 1.0 - tr.fraction;
                let n = tr.normal;
                if self.kind == ThrowKind::Molotov || n == Vec3::ZERO {
                    // A molotov bursts on its first impact; a grenade stuck inside a wall goes off there.
                    return Flight::Burst { at: self.burst_point(data, level, n) };
                }
                let into = self.vel.dot(n);
                if into < 0.0 {
                    let along = self.vel - n * into;
                    self.vel = along * p.friction - n * into * p.restitution;
                    if -into >= QUIET_BOUNCE_MPS {
                        out = Flight::Bounced { at: self.pos, speed: -into };
                    }
                }
                if n.y > 0.7 && self.vel.length() < p.rest_speed_mps {
                    self.vel = Vec3::ZERO;
                    self.resting = true;
                    break;
                }
                if left <= 1e-4 {
                    break;
                }
            }
        }
        let fuse = data.smoke.fuse_s
            + (data.smoke.charged_fuse_s - data.smoke.fuse_s) * (self.charge as f32 / u16::MAX as f32);
        let fused = match self.kind {
            ThrowKind::Smoke => self.resting || flight_s >= fuse,
            // A hand grenade bounces and rolls and goes off on its fuse, wherever it is; so does an EMP.
            ThrowKind::Grenade => flight_s >= data.grenade.fuse_s,
            ThrowKind::Emp => flight_s >= data.emp.fuse_s,
            // A gas canister pops once it lies still, or on its fuse.
            ThrowKind::Gas => self.resting || flight_s >= data.gas.fuse_s,
            ThrowKind::Molotov | ThrowKind::Knife => false,
        };
        if fused || flight_s >= p.max_flight_s {
            return Flight::Burst { at: self.burst_point(data, level, Vec3::ZERO) };
        }
        out
    }

    /// Where it goes off: a grenade's blast where it is, a smoke's or molotov's area on the ground under it.
    fn burst_point(&self, data: &ThrowablesFile, level: &Level, hit: Vec3) -> Vec3 {
        match self.kind {
            ThrowKind::Grenade | ThrowKind::Emp => self.pos,
            ThrowKind::Smoke | ThrowKind::Molotov | ThrowKind::Gas => self.ground_point(data, level, hit),
            ThrowKind::Knife => self.pos - Vec3::Y * data.knife.radius_m,
        }
    }

    /// A link spike's tick: a fast, flat arc under its own gravity, point first. The first living body it meets (never
    /// its thrower's) takes it ([`Flight::Hit`], once): it drops off and falls, or stands in them for a while first
    /// ([`ThrowWorld::stick`]). A wall or a floor it flies into holds it by the point ([`Flight::Burst`] where it
    /// stands: the pick-up, `tip` the way it points); one that dropped off a body only lies there. Still in the air
    /// after `max_flight_s` it is gone.
    fn step_knife(&mut self, k: &KnifeSpec, level: &Level, bodies: &[crate::grenade::Body], dt: f32) -> Flight {
        if let Some((left, off)) = self.held {
            match bodies.iter().find(|b| Some(b.id) == self.struck) {
                Some(b) if left > 0 => {
                    self.pos = b.feet + off;
                    self.held = Some((left - 1, off));
                    return Flight::Flying;
                }
                // Its time is up, or they are gone: it falls from here, with a fresh clock.
                _ => {
                    self.held = None;
                    self.vel = Vec3::ZERO;
                    self.age = 0;
                }
            }
        }
        let mut out = Flight::Flying;
        let half = Vec3::splat(k.radius_m);
        self.vel.y -= k.gravity * dt;
        let mut left = 1.0f32;
        for _ in 0..4 {
            let end = self.pos + self.vel * dt * left;
            let tr = level.world.trace_throwable(self.pos, end, half);
            let reach = if tr.hit() { tr.end } else { end };
            if self.struck.is_none()
                && let Some((t, body)) = first_body(self.id.owner, self.pos, reach, k.radius_m, bodies)
            {
                let at = self.pos.lerp(reach, t);
                self.pos = at;
                self.struck = Some(body);
                // It drops off the body: a little of its speed back the way it came, then it falls.
                self.vel = Vec3::new(-self.vel.x, 0.0, -self.vel.z) * 0.02;
                return Flight::Hit { at, body };
            }
            self.pos = reach;
            if !tr.hit() {
                break;
            }
            left *= 1.0 - tr.fraction;
            let n = tr.normal;
            // Point first into a wall, a floor or a ceiling: it stands there. Too shallow, it glances off.
            let into_it = -self.vel.normalize_or_zero().dot(n);
            let sticks = self.struck.is_none() && n != Vec3::ZERO && into_it >= STICK_COS;
            if n == Vec3::ZERO || n.y > 0.7 || sticks {
                let dir = self.vel.normalize_or_zero();
                self.vel = Vec3::ZERO;
                self.resting = true;
                if sticks {
                    // Its balance point, `stuck_m` back along its flight from where it met the surface.
                    self.tip = dir;
                    self.pos += dir * (k.radius_m / into_it - k.stuck_m);
                    return Flight::Burst { at: self.pos };
                }
                return Flight::Burst { at: self.pos - Vec3::Y * k.radius_m };
            }
            let into = self.vel.dot(n);
            if into < 0.0 {
                let along = self.vel - n * into;
                self.vel = along * k.friction - n * into * k.restitution;
                if -into >= QUIET_BOUNCE_MPS {
                    out = Flight::Bounced { at: self.pos, speed: -into };
                }
            }
            if left <= 1e-4 {
                break;
            }
        }
        if self.age as f32 * dt >= k.max_flight_s {
            return Flight::Lost;
        }
        out
    }

    /// The link spike's spin (radians about its balance point) after `age` ticks of `dt`: the look only.
    pub fn knife_spin(&self, k: &KnifeSpec, dt: f32) -> f32 {
        (self.age as f32 * dt * k.spin_rps * std::f32::consts::TAU).rem_euclid(std::f32::consts::TAU)
    }

    /// A 40 mm grenade's tick: its own arc; the first impact (the level or a body) once it has flown `arm_m` sets it
    /// off where it hit, an earlier one makes it a dud that bounces on (off a body it only drops) and never goes off.
    /// Still flying after `max_flight_s`, it goes off in the air; a dud is gone then.
    fn step_launched(
        &mut self,
        data: &ThrowablesFile,
        level: &Level,
        bodies: &[crate::grenade::Body],
        dt: f32,
    ) -> Flight {
        let g = &data.grenade;
        let mut out = Flight::Flying;
        if !self.resting {
            let half = Vec3::splat(g.radius_m);
            self.vel.y -= g.gravity * dt;
            let mut left = 1.0f32;
            for _ in 0..4 {
                let end = self.pos + self.vel * dt * left;
                let tr = level.world.trace_throwable(self.pos, end, half);
                let reach = if tr.hit() { tr.end } else { end };
                if !self.dud
                    && let Some((t, body)) = first_body(self.id.owner, self.pos, reach, g.radius_m, bodies)
                {
                    let at = self.pos.lerp(reach, t);
                    self.travelled += self.pos.distance(at);
                    self.pos = at;
                    self.struck = Some(body);
                    if self.travelled >= g.arm_m {
                        return Flight::Burst { at };
                    }
                    // A dud thuds off the body and drops.
                    let speed = self.vel.length();
                    self.dud = true;
                    self.vel = -self.vel * g.dud_restitution * 0.25;
                    return Flight::Bounced { at, speed };
                }
                self.travelled += self.pos.distance(reach);
                self.pos = reach;
                if !tr.hit() {
                    break;
                }
                left *= 1.0 - tr.fraction;
                let n = tr.normal;
                if !self.dud && self.travelled >= g.arm_m {
                    return Flight::Burst { at: self.pos + n * BLAST_OFF_SURFACE_M };
                }
                self.dud = true;
                if n == Vec3::ZERO {
                    // Stuck inside a wall: it stays there.
                    self.vel = Vec3::ZERO;
                    self.resting = true;
                    break;
                }
                let into = self.vel.dot(n);
                if into < 0.0 {
                    let along = self.vel - n * into;
                    self.vel = along * g.dud_friction - n * into * g.dud_restitution;
                    if -into >= QUIET_BOUNCE_MPS {
                        out = Flight::Bounced { at: self.pos, speed: -into };
                    }
                }
                if n.y > 0.7 && self.vel.length() < data.projectile.rest_speed_mps {
                    self.vel = Vec3::ZERO;
                    self.resting = true;
                    break;
                }
                if left <= 1e-4 {
                    break;
                }
            }
        }
        if self.age as f32 * dt >= g.max_flight_s {
            return if self.dud { Flight::Lost } else { Flight::Burst { at: self.pos } };
        }
        out
    }

    /// The ground point an area grows from, where the grenade is now (`hit`: the normal it just met). On a floor:
    /// the floor under it. Else the ground below, up to the molotov's `ground_drop_m` (a smoke: its `lift_m`, so a
    /// smoke popping higher keeps its centre where it popped); with none there, the point itself.
    fn ground_point(&self, data: &ThrowablesFile, level: &Level, hit: Vec3) -> Vec3 {
        let r = data.projectile.radius_m;
        let below = self.pos - Vec3::Y * r;
        if hit.y > 0.7 || self.resting {
            return below;
        }
        let drop = match self.kind {
            ThrowKind::Molotov => data.molotov.ground_drop_m,
            ThrowKind::Smoke => data.smoke.lift_m,
            ThrowKind::Gas => data.gas.lift_m,
            ThrowKind::Grenade | ThrowKind::Knife | ThrowKind::Emp => 0.0,
        };
        let start = self.pos + hit * 0.02;
        let tr = level.world.trace_throwable(start, start - Vec3::Y * drop, Vec3::splat(r));
        if tr.hit() && tr.normal.y > 0.5 {
            tr.end - Vec3::Y * r
        } else if self.kind == ThrowKind::Smoke {
            self.pos - Vec3::Y * data.smoke.lift_m
        } else if self.kind == ThrowKind::Gas {
            self.pos - Vec3::Y * data.gas.lift_m
        } else {
            below
        }
    }
}

// ---------------------------------------------------------------------------------------------- the throw line

/// A bounce of a predicted flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kick {
    pub at: Vec3,
    /// Off what: the surface's normal.
    pub normal: Vec3,
    /// The way it came in and the way it went out (m/s).
    pub came: Vec3,
    pub went: Vec3,
    /// How many of the path's points come before it.
    pub point: usize,
}

impl Kick {
    /// Off a wall, not off a floor.
    pub fn wall(&self) -> bool {
        self.normal.y.abs() < 0.5
    }
}

/// Where a throw would go (the THROW LINE, Settings > Gameplay): the flight a [`Projectile`] would take, ticked
/// exactly as the host flies it, so the line ends where the grenade really goes off. Nothing in it is random.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PredictedPath {
    /// The grenade's centre from the hand onward, one point per tick (the first is the launch point).
    pub points: Vec<Vec3>,
    /// Where it bounced.
    pub bounces: Vec<Vec3>,
    /// The ground point its smoke or fire grows from; `None` if it fell out of the map or flew past `max_ticks`.
    pub burst: Option<Vec3>,
    /// Each bounce that can be heard, in order.
    pub kicks: Vec<Kick>,
}

/// Flies a would-be throw (`kind` from `origin` at `vel`, with its normalised `charge`) for at most `max_ticks`
/// ticks of `dt`, without touching any world state.
#[allow(clippy::too_many_arguments)]
pub fn predict_path(
    data: &ThrowablesFile,
    level: &Level,
    kind: ThrowKind,
    origin: Vec3,
    vel: Vec3,
    charge: u16,
    dt: f32,
    max_ticks: u32,
) -> PredictedPath {
    predict_launch(data, level, &Launch { kind, origin, vel, charge, ..Default::default() }, dt, max_ticks)
}

/// [`predict_path`] for a whole launch (its style too: a launcher's grenade flies its own arc).
pub fn predict_launch(data: &ThrowablesFile, level: &Level, launch: &Launch, dt: f32, max_ticks: u32) -> PredictedPath {
    let origin = launch.origin;
    let mut p = Projectile::new(ThrowId { owner: u64::MAX, seq: 0 }, launch);
    let mut out = PredictedPath { points: vec![origin], ..Default::default() };
    for _ in 0..max_ticks {
        let came = p.vel - Vec3::Y * data.projectile.gravity * dt;
        match p.step(data, level, dt) {
            Flight::Flying | Flight::Hit { .. } => {}
            Flight::Bounced { at, .. } => {
                out.bounces.push(at);
                // What the bounce took off the speed along the surface is `friction`'s; the rest is the surface's push.
                let normal = (p.vel - came * data.projectile.friction).normalize_or(Vec3::Y);
                out.kicks.push(Kick { at, normal, came, went: p.vel, point: out.points.len() });
            }
            Flight::Burst { at } => {
                out.points.push(p.pos);
                out.burst = Some(at);
                break;
            }
            Flight::Lost => break,
        }
        if out.points.last() != Some(&p.pos) {
            out.points.push(p.pos);
        }
    }
    out
}

/// When and where a grenade launched now goes off, flown through the level alone (as the host flies it, short of
/// the bodies it cannot know of): the number of world steps until it does (counting the one on its launch tick) and
/// the blast's centre. `None` if it never does (a dud, lost off the map).
pub fn predict_blast(data: &ThrowablesFile, level: &Level, launch: &Launch, dt: f32) -> Option<(u16, Vec3)> {
    let flight_s =
        if launch.style == ThrowStyle::Launched { data.grenade.max_flight_s } else { data.projectile.max_flight_s };
    let max = (flight_s / dt.max(1e-6)).ceil() as u32 + 2;
    let mut p = Projectile::new(ThrowId { owner: u64::MAX, seq: launch.seq }, launch);
    for k in 1..=max.min(u16::MAX as u32) {
        match p.step(data, level, dt) {
            Flight::Burst { at } => return Some((k as u16, at)),
            Flight::Lost => return None,
            Flight::Flying | Flight::Bounced { .. } | Flight::Hit { .. } => {}
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------- the areas

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

/// A smoke cloud: it grows over the place it popped, holds, and thins out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Smoke {
    pub id: ThrowId,
    /// The ground point it popped over.
    pub at: Vec3,
    /// Ticks since it popped.
    pub age: u32,
}

impl Smoke {
    pub fn new(id: ThrowId, at: Vec3) -> Self {
        Self { id, at, age: 0 }
    }

    /// The middle of the cloud now: half way up the dome that sits on its ground point (`at`).
    pub fn centre(&self, s: &SmokeSpec, dt: f32) -> Vec3 {
        self.at + Vec3::Y * self.height(s, dt) * 0.5
    }

    /// How far it has spread (0..1 of `radius_m`): it creeps out along the ground, easing out, over `grow_s`.
    pub fn growth(&self, s: &SmokeSpec, dt: f32) -> f32 {
        ease_out(self.age as f32 * dt / s.grow_s)
    }

    /// How far it has risen (0..1 of `height_m`): slower than it spreads, over `rise_s`, so it starts as a low
    /// blanket and then rises a little.
    pub fn rise(&self, s: &SmokeSpec, dt: f32) -> f32 {
        ease_out(self.age as f32 * dt / s.rise_s.max(1e-3))
    }

    /// The radius across at the ground (m).
    pub fn radius(&self, s: &SmokeSpec, dt: f32) -> f32 {
        s.radius_m * self.growth(s, dt)
    }

    /// The dome's height now (m).
    pub fn height(&self, s: &SmokeSpec, dt: f32) -> f32 {
        s.height_m * self.rise(s, dt)
    }

    /// How thick it is (0..1): full while it grows and holds, then thinning out to nothing over `fade_s`.
    pub fn density(&self, s: &SmokeSpec, dt: f32) -> f32 {
        let t = self.age as f32 * dt - s.grow_s - s.hold_s;
        if t <= 0.0 { 1.0 } else { (1.0 - t / s.fade_s.max(1e-3)).max(0.0) }
    }

    pub fn done(&self, s: &SmokeSpec, dt: f32) -> bool {
        self.age as f32 * dt >= s.grow_s + s.hold_s + s.fade_s
    }

    /// The (s0, s1) stretch of the segment `a..b` (as shares of it) inside the cloud at `scale` times its size now
    /// (1: as it is), if any. The cloud is the dome its puffs fill on screen: half an ellipsoid standing on its ground
    /// point, `radius` across and `height` tall, reaching `skirt_m` below its base (lower ground around it).
    pub fn clip(&self, s: &SmokeSpec, dt: f32, a: Vec3, b: Vec3, scale: f32) -> Option<(f32, f32)> {
        let radii = Vec3::new(self.radius(s, dt), self.height(s, dt), self.radius(s, dt)) * scale;
        if radii.min_element() <= 1e-4 {
            return None;
        }
        segment_in_dome(a, b, self.at, radii, self.at.y - s.skirt_m.max(0.0) * self.growth(s, dt))
    }

    /// Whether it hides `b` from `a`: dense enough, with the line running at least `sight_chord_m` through it.
    pub fn hides(&self, s: &SmokeSpec, dt: f32, a: Vec3, b: Vec3) -> bool {
        if self.density(s, dt) < s.sight_min_density.max(1e-3) {
            return false;
        }
        self.clip(s, dt, a, b, 1.0).is_some_and(|(s0, s1)| (s1 - s0) * a.distance(b) >= s.sight_chord_m)
    }
}

/// The stretch (s0, s1), as shares of `a..b`, inside a dome: the ellipsoid at `base` with `radii`, above `floor_y`
/// (the base's height, or a little below it for a dome that follows lower ground).
pub fn segment_in_dome(a: Vec3, b: Vec3, base: Vec3, radii: Vec3, floor_y: f32) -> Option<(f32, f32)> {
    let (mut s0, mut s1) = segment_in_ellipsoid(a, b, base, radii)?;
    let (ya, yb) = (a.y - floor_y, b.y - floor_y);
    if ya < 0.0 && yb < 0.0 {
        return None;
    }
    if ya < 0.0 {
        s0 = s0.max(ya / (ya - yb));
    } else if yb < 0.0 {
        s1 = s1.min(ya / (ya - yb));
    }
    (s1 > s0).then_some((s0, s1))
}

/// The stretch (s0, s1), as shares of `a..b`, inside the axis-aligned ellipsoid at `c` with `radii`.
pub fn segment_in_ellipsoid(a: Vec3, b: Vec3, c: Vec3, radii: Vec3) -> Option<(f32, f32)> {
    let p = (a - c) / radii;
    let d = (b - a) / radii;
    let qa = d.dot(d);
    let qb = 2.0 * p.dot(d);
    let qc = p.dot(p) - 1.0;
    if qa <= 1e-12 {
        return (qc <= 0.0).then_some((0.0, 1.0));
    }
    let disc = qb * qb - 4.0 * qa * qc;
    if disc <= 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let s0 = ((-qb - root) / (2.0 * qa)).max(0.0);
    let s1 = ((-qb + root) / (2.0 * qa)).min(1.0);
    (s1 > s0).then_some((s0, s1))
}

/// A burning area: fire spreading over the ground where a molotov burst.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fire {
    pub id: ThrowId,
    /// The ground point it burst on.
    pub at: Vec3,
    pub age: u32,
}

impl Fire {
    pub fn new(id: ThrowId, at: Vec3) -> Self {
        Self { id, at, age: 0 }
    }

    /// Its radius now: it spreads, easing out, over `spread_s`.
    pub fn radius(&self, m: &MolotovSpec, dt: f32) -> f32 {
        if m.spread_s <= 0.0 {
            return m.radius_m;
        }
        m.radius_m * ease_out(self.age as f32 * dt / m.spread_s)
    }

    pub fn done(&self, m: &MolotovSpec, dt: f32) -> bool {
        self.age as f32 * dt >= m.burn_s
    }

    /// Whether feet at `feet` stand in it: within its radius now, and from `follow_m` below its burst point (the
    /// ground it follows down) to `height_m` above it. The flames on screen cover the same ground (val_etf
    /// `render::throw_fx::fire_ground`).
    pub fn burns(&self, m: &MolotovSpec, dt: f32, feet: Vec3) -> bool {
        let d = Vec3::new(feet.x - self.at.x, 0.0, feet.z - self.at.z).length();
        d <= self.radius(m, dt) && feet.y >= self.at.y - m.follow_m && feet.y <= self.at.y + m.height_m
    }
}

/// Whether `smoke` puts out `fire`: the cloud reaches `douse_overlap_m` past the fire's edge, at its height.
pub fn douses(data: &ThrowablesFile, dt: f32, smoke: &Smoke, fire: &Fire) -> bool {
    let s = &data.smoke;
    if smoke.density(s, dt) <= 0.0 {
        return false;
    }
    // The dome's footprint on the ground (its base, down its skirt, up its height).
    let base = smoke.at;
    if fire.at.y < base.y - s.skirt_m - 0.5 || fire.at.y > base.y + smoke.height(s, dt) {
        return false;
    }
    let d = Vec3::new(base.x - fire.at.x, 0.0, base.z - fire.at.z).length();
    d <= smoke.radius(s, dt) + fire.radius(&data.molotov, dt) - s.douse_overlap_m
}

// ---------------------------------------------------------------------------------------------- the world

/// What happened to the throwables this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorldEvent {
    Bounced {
        id: ThrowId,
        kind: ThrowKind,
        at: Vec3,
        speed: f32,
    },
    /// A grenade went off: its smoke cloud or fire is now in the world.
    Burst {
        id: ThrowId,
        kind: ThrowKind,
        at: Vec3,
    },
    /// A 40 mm grenade went off at `at` (on the body of `struck`, if it met one): the host deals the blast.
    Blast {
        id: ThrowId,
        at: Vec3,
        struck: Option<u64>,
    },
    /// A 40 mm grenade met `body` before it armed: a dud from now on.
    Struck {
        id: ThrowId,
        body: u64,
    },
    /// Smoke put this fire out.
    Doused {
        id: ThrowId,
        at: Vec3,
    },
    Lost {
        id: ThrowId,
    },
    /// A link spike came to rest at `at`, standing by its point in a surface (`tip`: the way it points) or lying loose
    /// (`tip` zero).
    SpikeLanded {
        id: ThrowId,
        at: Vec3,
        tip: Vec3,
    },
    /// A thrown knife met `body` at `at`: the host hurts them (it drops off and comes to rest later, `SpikeLanded`).
    KnifeHit {
        id: ThrowId,
        body: u64,
        at: Vec3,
    },
}

/// Every grenade, smoke cloud, fire and gas cloud in a match.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThrowWorld {
    pub projectiles: Vec<Projectile>,
    pub smokes: Vec<Smoke>,
    pub fires: Vec<Fire>,
    /// Corrosive gas ([`crate::gas`]): filled once, where it popped, with the level as it was then.
    pub gases: Vec<crate::gas::GasCloud>,
}

impl ThrowWorld {
    pub fn throw(&mut self, owner: u64, l: &Launch) -> ThrowId {
        let id = ThrowId { owner, seq: l.seq };
        self.projectiles.push(Projectile::new(id, l));
        id
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The link spike `id`, which met a body whose feet are at `feet`, stands in it for `ticks` (it rides along), then
    /// drops.
    pub fn stick(&mut self, id: ThrowId, feet: Vec3, ticks: u32) {
        if let Some(p) = self.projectiles.iter_mut().find(|p| p.id == id && p.struck.is_some()) {
            p.held = Some((ticks, p.pos - feet));
        }
    }

    /// Advance one tick: areas age (and end), grenades fly and go off, smoke puts out fire.
    pub fn step(&mut self, data: &ThrowablesFile, level: &Level, dt: f32) -> Vec<WorldEvent> {
        self.step_among(data, level, dt, &[])
    }

    /// [`Self::step`] with the players' `bodies` for the 40 mm grenades and the knives to meet.
    pub fn step_among(
        &mut self,
        data: &ThrowablesFile,
        level: &Level,
        dt: f32,
        bodies: &[crate::grenade::Body],
    ) -> Vec<WorldEvent> {
        let mut out = Vec::new();
        for s in &mut self.smokes {
            s.age += 1;
        }
        for f in &mut self.fires {
            f.age += 1;
        }
        for g in &mut self.gases {
            g.age += 1;
        }
        self.smokes.retain(|s| !s.done(&data.smoke, dt));
        self.fires.retain(|f| !f.done(&data.molotov, dt));
        self.gases.retain(|g| !g.done(&data.gas, dt));
        let mut i = 0;
        while i < self.projectiles.len() {
            let p = &mut self.projectiles[i];
            let (id, kind) = (p.id, p.kind);
            let struck_before = p.struck;
            let flight = p.step_among(data, level, bodies, dt);
            let struck = p.struck;
            match flight {
                Flight::Flying => i += 1,
                Flight::Bounced { at, speed } => {
                    if let (None, Some(body)) = (struck_before, struck) {
                        out.push(WorldEvent::Struck { id, body });
                    }
                    out.push(WorldEvent::Bounced { id, kind, at, speed });
                    i += 1;
                }
                Flight::Hit { at, body } => {
                    out.push(WorldEvent::KnifeHit { id, body, at });
                    i += 1;
                }
                Flight::Burst { at } => {
                    let tip = p.tip;
                    self.projectiles.remove(i);
                    match kind {
                        ThrowKind::Smoke => self.smokes.push(Smoke::new(id, at)),
                        ThrowKind::Molotov => self.fires.push(Fire::new(id, at)),
                        ThrowKind::Gas => {
                            let cells = crate::gas::flood_fill(&data.gas, &level.world, at);
                            self.gases.push(crate::gas::GasCloud::new(&data.gas, id, at, cells));
                        }
                        ThrowKind::Grenade | ThrowKind::Knife | ThrowKind::Emp => {}
                    }
                    out.push(match kind {
                        ThrowKind::Grenade => WorldEvent::Blast { id, at, struck },
                        ThrowKind::Knife => WorldEvent::SpikeLanded { id, at, tip },
                        _ => WorldEvent::Burst { id, kind, at },
                    });
                }

                Flight::Lost => {
                    self.projectiles.remove(i);
                    out.push(WorldEvent::Lost { id });
                }
            }
        }
        let smokes = &self.smokes;
        self.fires.retain(|f| {
            let out_now = smokes.iter().any(|s| douses(data, dt, s, f));
            if out_now {
                out.push(WorldEvent::Doused { id: f.id, at: f.at });
            }
            !out_now
        });
        out
    }

    /// Whether smoke hides `b` from `a` (bullet tunnels are not counted: they are each client's own).
    pub fn sight_blocked(&self, data: &ThrowablesFile, dt: f32, a: Vec3, b: Vec3) -> bool {
        sight_blocked(&self.smokes, data, dt, a, b)
    }

    /// The fire burning feet at `feet`, if any (the first one: standing in two burns no faster).
    pub fn fire_under(&self, data: &ThrowablesFile, dt: f32, feet: Vec3) -> Option<&Fire> {
        self.fires.iter().find(|f| f.burns(&data.molotov, dt, feet))
    }

    /// The gas cloud `p` is in, if any (the first one: standing in two corrodes no faster).
    pub fn gas_at(&self, data: &ThrowablesFile, dt: f32, p: Vec3) -> Option<&crate::gas::GasCloud> {
        self.gases.iter().find(|g| g.contains(&data.gas, dt, p))
    }
}

/// Whether any of `smokes` hides `b` from `a`.
pub fn sight_blocked(smokes: &[Smoke], data: &ThrowablesFile, dt: f32, a: Vec3, b: Vec3) -> bool {
    smokes.iter().any(|s| s.hides(&data.smoke, dt, a, b))
}

// ---------------------------------------------------------------------------------------------- burning

/// What one burn pulse did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Burn {
    /// Damage the halo arc soaked.
    pub absorbed: f32,
    /// Damage that went on to health.
    pub to_hp: f32,
    pub shield_broke: bool,
    pub died: bool,
}

/// One burn pulse (`dps x pulse_s`) on the data's zone: its halo arc soaks `shield_soak` of it while it holds,
/// the rest goes to health (a broken limb spills into the torso as usual). Any of it delays the halo's regen.
pub fn burn(
    d: &FireDamage,
    spill: &SpillToTorso,
    halo_spec: &HaloSpec,
    halo: &mut HaloState,
    health: &mut Health,
) -> Burn {
    let dmg = d.dps * d.pulse_s;
    if dmg <= 0.0 || health.dead {
        return Burn::default();
    }
    let z = d.zone;
    let mut out = Burn::default();
    if halo_spec.tiers[z] > 0 && halo.shield[z] > 0.0 {
        out.absorbed = (dmg * d.shield_soak).min(halo.shield[z]);
        halo.shield[z] -= out.absorbed;
        if halo.shield[z] <= 1e-6 {
            halo.shield[z] = 0.0;
            out.shield_broke = true;
        }
    }
    out.to_hp = dmg - out.absorbed;
    halo.on_damaged(halo_spec, out.shield_broke);
    out.died = health.apply(z, out.to_hp, spill).died;
    out
}

/// A player's burn clock (seconds to the next pulse): whether a pulse is due this tick. Stepping into fire burns at
/// once, then every `pulse_s`; out of it the clock resets, so the next step in burns at once again.
pub fn pulse_due(clock: &mut f32, in_fire: bool, pulse_s: f32, dt: f32) -> bool {
    if !in_fire {
        *clock = 0.0;
        return false;
    }
    let due = *clock <= 1e-5;
    if due {
        *clock += pulse_s;
    }
    *clock -= dt;
    due
}

// ---------------------------------------------------------------------------------------------- bullet tunnels

/// Bullet lines kept per smoke cloud.
pub const TUNNELS: usize = 8;

/// A bullet's path through a cloud, and when it was fired (the client's clock, s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tunnel {
    pub a: Vec3,
    pub b: Vec3,
    pub at_s: f32,
}

/// The recent bullet lines through one cloud: a small ring, the oldest overwritten first.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tunnels {
    pub slots: [Option<Tunnel>; TUNNELS],
    next: usize,
}

impl Tunnels {
    pub fn push(&mut self, a: Vec3, b: Vec3, now_s: f32) {
        self.slots[self.next] = Some(Tunnel { a, b, at_s: now_s });
        self.next = (self.next + 1) % TUNNELS;
    }

    /// Drop the lines that have refilled (older than `life_s`).
    pub fn prune(&mut self, now_s: f32, life_s: f32) {
        for s in &mut self.slots {
            if s.is_some_and(|t| now_s - t.at_s >= life_s) {
                *s = None;
            }
        }
    }

    /// Every live line and how open it is (1 = clear, 0 = refilled).
    pub fn live(&self, now_s: f32, life_s: f32, refill_s: f32) -> impl Iterator<Item = (Tunnel, f32)> + '_ {
        self.slots.iter().flatten().filter_map(move |t| {
            let open = tunnel_open(now_s - t.at_s, life_s, refill_s);
            (open > 0.0).then_some((*t, open))
        })
    }
}

/// How open a tunnel is `age_s` after the bullet: clear at once, clear until `life_s - refill_s`, then filling
/// back in to nothing at `life_s`.
pub fn tunnel_open(age_s: f32, life_s: f32, refill_s: f32) -> f32 {
    if age_s < 0.0 || age_s >= life_s {
        return 0.0;
    }
    let start = (life_s - refill_s).max(0.0);
    if age_s <= start { 1.0 } else { 1.0 - (age_s - start) / (life_s - start).max(1e-4) }
}

#[cfg(test)]
#[path = "throwable_knife_tests.rs"]
mod knife_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameData;
    use crate::movement::collision::{Brush, BrushKind};

    const DT: f32 = 1.0 / 60.0;

    fn data() -> ThrowablesFile {
        GameData::embedded().throwables
    }

    /// A floor at y = 0 and a wall facing -x at x = 10.
    fn yard() -> Level {
        let mut level = Level { kill_y: -20.0, ..Default::default() };
        level.world.push(Brush::cuboid(
            Vec3::new(-100.0, -1.0, -100.0),
            Vec3::new(100.0, 0.0, 100.0),
            BrushKind::Solid,
        ));
        level.world.push(Brush::cuboid(Vec3::new(10.0, 0.0, -20.0), Vec3::new(11.0, 6.0, 20.0), BrushKind::Solid));
        level
    }

    fn id(seq: u16) -> ThrowId {
        ThrowId { owner: 7, seq }
    }

    fn fly(d: &ThrowablesFile, level: &Level, l: Launch, ticks: u32) -> (Projectile, Vec<Flight>) {
        let mut p = Projectile::new(id(l.seq), &l);
        let mut seen = Vec::new();
        for _ in 0..ticks {
            let f = p.step(d, level, DT);
            seen.push(f);
            if matches!(f, Flight::Burst { .. } | Flight::Lost) {
                break;
            }
        }
        (p, seen)
    }

    /// The throw line ends exactly where the host's flight of the same throw goes off, for a molotov (first impact,
    /// on the wall) and a smoke (bounces, rolls, pops on its fuse), tap and fully charged; the path starts at the
    /// hand and never goes through the floor.
    #[test]
    fn the_throw_line_ends_where_the_grenade_goes_off() {
        let d = GameData::embedded();
        let level = yard();
        let eye = Vec3::new(0.0, 1.6, 0.0);
        // Facing +x (yaw -90 degrees), toward the wall at x = 10.
        let yaw = -std::f32::consts::FRAC_PI_2;
        for kind in [ThrowKind::Smoke, ThrowKind::Molotov] {
            for (style, charge, pitch) in [
                (ThrowStyle::Overhand, 0, 0.1),
                (ThrowStyle::Overhand, u16::MAX, 0.0),
                (ThrowStyle::Underhand, 0, -0.2),
            ] {
                let spec = &d.throwables.throw;
                let (origin, vel) = launch_charged(spec, &level.world, eye, Vec3::ZERO, yaw, pitch, style, charge);
                let line = predict_path(&d.throwables, &level, kind, origin, vel, charge, DT, 2000);
                assert_eq!(line.points[0], origin);
                let low = line.points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(
                    low > -0.01,
                    "{kind:?} {style:?} {charge}: never under the floor ({low}, {:?})",
                    line.points.iter().find(|p| p.y <= -0.01)
                );
                let mut world = ThrowWorld::default();
                world.throw(7, &Launch { kind, seq: 1, origin, vel, style, charge, team: None });
                let mut burst = None;
                for _ in 0..2000 {
                    for e in world.step(&d.throwables, &level, DT) {
                        if let WorldEvent::Burst { at, .. } = e {
                            burst = Some(at);
                        }
                    }
                    if burst.is_some() {
                        break;
                    }
                }
                assert!(burst.is_some(), "{kind:?} {style:?} went off");
                assert_eq!(line.burst, burst, "{kind:?} {style:?} charge {charge}");
            }
        }
        // A smoke bounces before it pops; a molotov never does.
        let spec = &d.throwables.throw;
        let (o, v) = launch_charged(spec, &level.world, eye, Vec3::ZERO, yaw, -0.3, ThrowStyle::Overhand, 0);
        assert!(!predict_path(&d.throwables, &level, ThrowKind::Smoke, o, v, 0, DT, 2000).bounces.is_empty());
        let molotov = predict_path(&d.throwables, &level, ThrowKind::Molotov, o, v, 0, DT, 2000);
        assert!(molotov.bounces.is_empty() && molotov.burst.is_some());
        // Too few ticks: no burst point, no panic.
        assert_eq!(predict_path(&d.throwables, &level, ThrowKind::Smoke, o, v, 0, DT, 3).burst, None);
    }

    #[test]
    fn the_data_file_parses_and_validates() {
        let d = data();
        d.validate().unwrap();
        // A low dome (playtest round 4): about 7.5 m across at the ground and 3.5 m tall, spreading out first.
        assert!((7.0..=8.0).contains(&d.smoke.radius_m), "about 7.5 m");
        assert!((3.0..=4.0).contains(&d.smoke.height_m), "about 3.5 m");
        assert!((1.0..=3.0).contains(&d.smoke.grow_s) && d.smoke.rise_s > d.smoke.grow_s, "creeps out, then rises");
        assert!((12.0..=18.0).contains(&d.smoke.hold_s), "about 15 s");
        assert!((2.5..=3.5).contains(&d.molotov.radius_m), "about 3 m");
        assert!((6.0..=8.0).contains(&d.molotov.burn_s), "about 7 s");
        let mut bad = d.clone();
        bad.projectile.restitution = 1.5;
        assert!(bad.validate().is_err());
        bad = d.clone();
        bad.smoke.grow_s = 0.0;
        assert!(bad.validate().is_err());
        bad = d;
        bad.molotov.damage.dps = f32::NAN;
        assert!(bad.validate().is_err());
    }

    /// In the open, a grenade follows the gravity arc; the same throw flies the same path every time.
    #[test]
    fn the_arc_is_ballistic_and_deterministic() {
        let d = data();
        let level = yard();
        let l = Launch {
            kind: ThrowKind::Smoke,
            seq: 1,
            origin: Vec3::new(0.0, 1.6, 0.0),
            vel: Vec3::new(3.0, 8.0, -2.0),
            ..Default::default()
        };
        let mut p = Projectile::new(id(1), &l);
        for k in 1..=30u32 {
            p.step(&d, &level, DT);
            let t = k as f32 * DT;
            // Semi-implicit Euler: the exact sum of the per-tick moves.
            let fall = d.projectile.gravity * DT * DT * (k * (k + 1)) as f32 / 2.0;
            let want = l.origin + l.vel * t - Vec3::Y * fall;
            assert!((p.pos - want).length() < 1e-3, "tick {k}: {} vs {want}", p.pos);
        }
        let a = fly(&d, &level, l, 600);
        let b = fly(&d, &level, l, 600);
        assert_eq!(a, b, "deterministic");
    }

    /// A smoke bounces off the wall and the floor, loses speed each bounce, comes to rest on the floor and pops
    /// there; the same throw does exactly the same.
    #[test]
    fn a_smoke_bounces_rests_and_pops_where_it_lies() {
        let mut d = data();
        d.smoke.fuse_s = 30.0; // only resting pops it
        d.projectile.max_flight_s = 60.0;
        let level = yard();
        let l = Launch {
            kind: ThrowKind::Smoke,
            seq: 2,
            origin: Vec3::new(0.0, 3.0, 0.0),
            vel: Vec3::new(14.0, 3.0, 0.0),
            ..Default::default()
        };
        let (p, seen) = fly(&d, &level, l, 3000);
        let bounces: Vec<f32> = seen
            .iter()
            .filter_map(|f| if let Flight::Bounced { speed, .. } = f { Some(*speed) } else { None })
            .collect();
        assert!(bounces.len() >= 2, "off the wall and the floor: {bounces:?}");
        let Some(Flight::Burst { at }) = seen.last() else { panic!("never popped: {:?}", seen.last()) };
        assert!(p.resting);
        assert!(at.y.abs() < 0.01, "on the floor: {at}");
        assert!(at.x < 10.0 - d.projectile.radius_m + 0.01, "came back off the wall: {at}");
        let wall_hit = bounces[0];
        assert!(wall_hit > 10.0, "hit the wall fast: {wall_hit}");
        assert_eq!(fly(&d, &level, l, 3000), (p, seen), "deterministic");
    }

    /// The fuse: a smoke thrown high pops when its fuse runs out, still in the air; resting pops it earlier.
    #[test]
    fn the_smoke_fuse_pops_it_in_flight() {
        let d = data();
        let level = yard();
        let l = Launch {
            kind: ThrowKind::Smoke,
            seq: 3,
            origin: Vec3::new(0.0, 1.6, 0.0),
            vel: Vec3::new(0.0, 30.0, 0.0),
            ..Default::default()
        };
        let (p, seen) = fly(&d, &level, l, 1000);
        assert!(matches!(seen.last(), Some(Flight::Burst { .. })));
        assert_eq!(p.age, secs_to_ticks(d.smoke.fuse_s, 60) as u32, "on the fuse");
        assert!(!p.resting);
        // High up: the cloud centres where it popped (no ground within reach under it).
        let Some(Flight::Burst { at }) = seen.last() else { unreachable!() };
        assert!((at.y + d.smoke.lift_m - p.pos.y).abs() < 1e-3, "{at} vs {}", p.pos);
    }

    /// A molotov bursts on its first impact: on the floor where it lands; on a wall, the fire takes the ground
    /// under the hit.
    #[test]
    fn a_molotov_bursts_on_impact() {
        let d = data();
        let level = yard();
        let lob = Launch {
            kind: ThrowKind::Molotov,
            seq: 4,
            origin: Vec3::new(0.0, 1.6, 0.0),
            vel: Vec3::new(4.0, 5.0, 0.0),
            ..Default::default()
        };
        let (p, seen) = fly(&d, &level, lob, 600);
        assert!(!seen.iter().any(|f| matches!(f, Flight::Bounced { .. })), "no bounce first");
        let Some(Flight::Burst { at }) = seen.last() else { panic!() };
        assert!(at.y.abs() < 0.01 && (at.x - p.pos.x).abs() < 1e-4, "on the floor: {at}");
        let wall = Launch {
            kind: ThrowKind::Molotov,
            seq: 5,
            origin: Vec3::new(0.0, 2.0, 0.0),
            vel: Vec3::new(20.0, 2.0, 0.0),
            ..Default::default()
        };
        let (p, seen) = fly(&d, &level, wall, 600);
        let Some(Flight::Burst { at }) = seen.last() else { panic!() };
        assert!(p.pos.y > 1.0 && p.pos.x > 9.8, "hit the wall up high: {}", p.pos);
        assert!(at.y.abs() < 0.01 && at.x < 10.0, "fire on the ground under it: {at}");
    }

    /// Out of the map: lost, no burst.
    #[test]
    fn a_grenade_off_the_map_is_lost() {
        let d = data();
        let level = Level { kill_y: -5.0, ..Default::default() };
        let l = Launch {
            kind: ThrowKind::Molotov,
            seq: 6,
            origin: Vec3::ZERO,
            vel: Vec3::new(1.0, 0.0, 0.0),
            ..Default::default()
        };
        let (_, seen) = fly(&d, &level, l, 600);
        assert_eq!(seen.last(), Some(&Flight::Lost));
    }

    /// The cloud grows to about 4.5 m over about 1.5 s, holds, thins out, and is gone after grow + hold + fade.
    #[test]
    fn smoke_grows_holds_and_thins_out() {
        let d = data();
        let s = &d.smoke;
        let mut c = Smoke::new(id(1), Vec3::ZERO);
        assert_eq!(c.radius(s, DT), 0.0);
        let ticks = |secs: f32| (secs / DT).round() as u32;
        c.age = ticks(s.grow_s * 0.5);
        let half = c.radius(s, DT);
        assert!(half > s.radius_m * 0.5 && half < s.radius_m, "eases out: {half}");
        c.age = ticks(s.grow_s);
        assert!((c.radius(s, DT) - s.radius_m).abs() < 1e-3);
        assert_eq!(c.density(s, DT), 1.0);
        c.age = ticks(s.grow_s + s.hold_s);
        assert_eq!(c.density(s, DT), 1.0, "holds");
        assert!((c.radius(s, DT) - s.radius_m).abs() < 1e-3);
        c.age = ticks(s.grow_s + s.hold_s + s.fade_s * 0.5);
        assert!((c.density(s, DT) - 0.5).abs() < 0.02, "thinning");
        assert!(!c.done(s, DT));
        c.age = ticks(s.grow_s + s.hold_s + s.fade_s);
        assert!(c.done(s, DT));
        // The world drops it then.
        let mut w = ThrowWorld::default();
        w.smokes.push(Smoke::new(id(1), Vec3::ZERO));
        let level = yard();
        let mut steps = 0;
        while !w.smokes.is_empty() {
            w.step(&d, &level, DT);
            steps += 1;
        }
        assert_eq!(steps, ticks(s.grow_s + s.hold_s + s.fade_s));
    }

    /// Smoke hides what is behind it: a line through the cloud is blocked, one past it or grazing its rim is not,
    /// nor one through a thinned-out cloud.
    #[test]
    fn smoke_blocks_sight() {
        let d = data();
        let s = &d.smoke;
        let mut w = ThrowWorld::default();
        w.smokes.push(Smoke { id: id(1), at: Vec3::new(0.0, 0.0, -15.0), age: (s.rise_s / DT) as u32 + 1 });
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert!(w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -30.0)), "straight through");
        assert!(w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -15.0)), "into the middle");
        assert!(!w.sight_blocked(&d, DT, eye, Vec3::new(12.0, 1.6, -15.0)), "beside it");
        assert!(!w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -6.0)), "short of it");
        // The rim: a line clipping the edge for less than sight_chord_m.
        let r = s.radius_m;
        let rim = Vec3::new(r - 0.01, 0.05, -15.0);
        assert!(!w.sight_blocked(&d, DT, rim + Vec3::Z * 10.0, rim - Vec3::Z * 10.0), "the rim is not enough");
        // Just popped: too small to hide anything yet.
        w.smokes[0].age = 1;
        assert!(!w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -20.0)));
        // Thinned out.
        w.smokes[0].age = ((s.grow_s + s.hold_s + s.fade_s * 0.9) / DT) as u32;
        assert!(!w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -20.0)));
        // Thinning: it hides while its density is at least sight_min_density (DIRECTION_LOG 32: the denser look stays
        // a wall longer as it thins, so the rule holds on to a quarter, was a third), not below it.
        let at = |density: f32| ((s.grow_s + s.hold_s + s.fade_s * (1.0 - density)) / DT).round() as u32;
        w.smokes[0].age = at(s.sight_min_density + 0.05);
        assert!(w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -20.0)), "still thick enough");
        w.smokes[0].age = at(s.sight_min_density - 0.05);
        assert!(!w.sight_blocked(&d, DT, eye, Vec3::new(0.0, 1.6, -20.0)), "thin enough");
        assert!((0.2..=0.3).contains(&s.sight_min_density), "{}", s.sight_min_density);
    }

    /// Playtest round 4 ("down on the ground, not an orb floating above it"): the sight blocker is the low dome the
    /// puffs fill, standing on its ground point: wide at the base (a line just over the ground near its edge is
    /// hidden), narrow at the top (the same distance out but high up is not), nothing over its top, and it reaches
    /// its skirt below the base (lower ground around it) but no deeper. It spreads out before it rises.
    #[test]
    fn the_blocker_is_a_low_dome_on_the_ground() {
        let d = data();
        let s = &d.smoke;
        let base = Vec3::new(4.0, 2.0, -3.0);
        let full = Smoke { id: id(1), at: base, age: (s.rise_s / DT) as u32 + 1 };
        let (r, h) = (s.radius_m, s.height_m);
        assert!((full.radius(s, DT) - r).abs() < 1e-3 && (full.height(s, DT) - h).abs() < 1e-3);
        // A line along x at height `y` over the base, `z` out from the middle.
        let line = |y: f32, z: f32| (base + Vec3::new(-20.0, y, z), base + Vec3::new(20.0, y, z));
        let hides = |(a, b): (Vec3, Vec3)| full.hides(s, DT, a, b);
        assert!(hides(line(0.3, r * 0.85)), "wide at the base");
        assert!(!hides(line(h * 0.85, r * 0.85)), "narrow at the top");
        assert!(hides(line(h * 0.85, 0.0)), "tall in the middle");
        assert!(!hides(line(h + 0.3, 0.0)), "nothing over the top");
        assert!(hides(line(-s.skirt_m * 0.6, r * 0.4)), "down its skirt, over lower ground");
        assert!(!hides(line(-s.skirt_m - 0.5, 0.0)), "no deeper");
        // A puff of the low blanket it starts as: wide before it is tall.
        let young = Smoke { age: (s.grow_s * 0.5 / DT) as u32, ..full };
        assert!(young.radius(s, DT) / r > young.height(s, DT) / h + 0.15, "it spreads before it rises");
        let c = young.centre(s, DT);
        assert!((c.y - base.y - young.height(s, DT) * 0.5).abs() < 1e-4 && c.y < base.y + h * 0.5);
        // The dome clip itself: the part of a segment above the floor only.
        let (s0, s1) =
            segment_in_dome(Vec3::new(0.0, -2.0, 0.0), Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO, Vec3::ONE * 3.0, 0.0)
                .unwrap();
        assert!((s0 - 0.5).abs() < 1e-5 && (s1 - 1.0).abs() < 1e-5, "{s0} {s1}");
        assert!(
            segment_in_dome(Vec3::new(-5.0, -1.0, 0.0), Vec3::new(5.0, -1.0, 0.0), Vec3::ZERO, Vec3::ONE * 3.0, 0.0)
                .is_none()
        );
    }

    /// Playtest round 4: a smoke's cloud (and a molotov's fire) starts on the ground, also on a map's height-field
    /// terrain (the extraction map): wherever a smoke lands, rolls and pops, or pops in the air within reach of the
    /// ground, its base is within 0.2 m of the terrain under it; a molotov's fire the same.
    #[test]
    fn smoke_and_fire_start_on_height_field_terrain() {
        use crate::movement::collision::{Heightfield, TerrainRef};
        let d = data();
        // Rolling ground over design x, y 0..120 m (Bevy x 0..120, z 0..-120), 1 m samples.
        let ground =
            |x: f32, y: f32| 3.0 + 1.4 * (x * 0.11).sin() + 0.9 * (y * 0.07 + 0.4).cos() + 0.2 * (x * 0.6).sin();
        let n = 121;
        let heights = (0..n * n).map(|k| ground((k % n) as f32, (k / n) as f32)).collect();
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, heights, |_| false).unwrap();
        let mut level = Level { kill_y: -50.0, ..Default::default() };
        level.world.terrain = Some(TerrainRef(std::sync::Arc::new(hf.clone())));
        let mut rng = crate::rng::SplitMix::new(5);
        let mut checked = 0;
        for k in 0..40u16 {
            let start = Vec3::new(20.0 + rng.next_f32() * 80.0, 0.0, -20.0 - rng.next_f32() * 80.0);
            let top = hf.height_at(start).unwrap();
            let kind = if k % 4 == 3 { ThrowKind::Molotov } else { ThrowKind::Smoke };
            // Thrown from head height in some direction, or (every fifth) straight up, to pop in the air.
            let a = rng.next_f32() * std::f32::consts::TAU;
            let speed = 4.0 + rng.next_f32() * 14.0;
            let vel =
                if k % 5 == 4 { Vec3::new(0.0, 9.0, 0.0) } else { Vec3::new(a.cos() * speed, 3.0, a.sin() * speed) };
            let l = Launch { kind, seq: k, origin: start.with_y(top + 1.6), vel, ..Default::default() };
            let (p, seen) = fly(&d, &level, l, 3000);
            let Some(Flight::Burst { at }) = seen.last() else { panic!("{k}: {:?}", seen.last()) };
            let under = hf.height_at(*at).expect("over the terrain");
            assert!((at.y - under).abs() < 0.2, "{k} {kind:?}: base {} vs terrain {under} (canister {})", at.y, p.pos);
            checked += 1;
        }
        assert_eq!(checked, 40);
    }

    /// The ellipsoid clip: through the middle, a miss, and a segment that starts inside.
    #[test]
    fn segments_clip_to_the_cloud() {
        let c = Vec3::ZERO;
        let radii = Vec3::new(2.0, 1.0, 2.0);
        let (s0, s1) = segment_in_ellipsoid(Vec3::new(-4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0), c, radii).unwrap();
        assert!((s0 - 0.25).abs() < 1e-5 && (s1 - 0.75).abs() < 1e-5);
        assert!(segment_in_ellipsoid(Vec3::new(-4.0, 1.5, 0.0), Vec3::new(4.0, 1.5, 0.0), c, radii).is_none());
        let (s0, s1) = segment_in_ellipsoid(Vec3::ZERO, Vec3::new(0.0, 4.0, 0.0), c, radii).unwrap();
        assert!(s0 == 0.0 && (s1 - 0.25).abs() < 1e-5);
    }

    /// Fire spreads to its radius, burns feet in it (not above it, not beside it) and dies out after burn_s.
    #[test]
    fn fire_spreads_and_burns_out() {
        let d = data();
        let m = &d.molotov;
        let mut f = Fire::new(id(2), Vec3::new(5.0, 0.0, 5.0));
        f.age = (m.spread_s / DT).ceil() as u32;
        assert!((f.radius(m, DT) - m.radius_m).abs() < 1e-3);
        assert!(f.burns(m, DT, Vec3::new(5.0 + m.radius_m - 0.1, 0.0, 5.0)));
        assert!(!f.burns(m, DT, Vec3::new(5.0 + m.radius_m + 0.1, 0.0, 5.0)), "beside it");
        assert!(!f.burns(m, DT, Vec3::new(5.0, 3.0, 5.0)), "on a roof above it");
        // Down a slope or a step as far as the flames follow the ground, not off a drop.
        assert!(f.burns(m, DT, Vec3::new(6.0, -m.follow_m + 0.02, 5.0)), "down the slope it follows");
        assert!(!f.burns(m, DT, Vec3::new(6.0, -m.follow_m - 0.3, 5.0)), "off a drop");
        assert!(f.burns(m, DT, Vec3::new(6.0, m.height_m - 0.1, 5.0)), "on a low ledge in it");
        f.age = 1;
        assert!(!f.burns(m, DT, Vec3::new(5.0 + m.radius_m - 0.1, 0.0, 5.0)), "not spread that far yet");
        let mut w = ThrowWorld { fires: vec![Fire::new(id(2), Vec3::ZERO)], ..Default::default() };
        let level = yard();
        let mut steps = 0;
        while !w.fires.is_empty() {
            w.step(&d, &level, DT);
            steps += 1;
        }
        assert_eq!(steps, (m.burn_s / DT).round() as u32);
    }

    /// Burn damage over time: dps in pulses, half soaked by a holding arc, the rest to health; an uncovered zone
    /// takes it all; enough of it kills.
    #[test]
    fn fire_damage_over_time_goes_through_shield_and_health() {
        let g = GameData::embedded();
        let d = &g.throwables;
        let fd = d.molotov.damage;
        let armor = g.armor.resolve(&g.rules.default_loadout.halo);
        let mut spec = HaloSpec::from_armor(&armor);
        // An arc on the burning zone (the deathmatch armor tiers all cover the legs).
        spec.tiers[fd.zone] = spec.tiers[fd.zone].max(1);
        spec.capacity[fd.zone] = spec.capacity[fd.zone].max(30.0);
        let mut halo = HaloState::full(&spec);
        let mut health = Health::new(g.armor.zone_hp);
        let pulse = fd.dps * fd.pulse_s;
        let shield0 = halo.shield[fd.zone];
        assert!(spec.tiers[fd.zone] > 0 && shield0 > 0.0, "the default halo covers {:?}", fd.zone);
        let b = burn(&fd, &g.weapons.spill_to_torso, &spec, &mut halo, &mut health);
        assert!((b.absorbed - pulse * fd.shield_soak).abs() < 1e-4);
        assert!((b.to_hp - pulse * (1.0 - fd.shield_soak)).abs() < 1e-4);
        assert!((health.hp[fd.zone] - (health.max[fd.zone] - b.to_hp)).abs() < 1e-4);
        assert!(halo.regen_wait_s > 0.0, "burning delays the regen");
        // No halo: all of it to health.
        let mut bare = HaloState::full(&HaloSpec::NONE);
        let mut h2 = Health::new(g.armor.zone_hp);
        let b = burn(&fd, &g.weapons.spill_to_torso, &HaloSpec::NONE, &mut bare, &mut h2);
        assert_eq!((b.absorbed, b.to_hp), (0.0, pulse));
        // Standing in it long enough kills (the legs break and spill into the torso).
        let mut clock = 0.0;
        let mut pulses = 0;
        let mut died_at = None;
        for t in 0..60 * 60 {
            if pulse_due(&mut clock, true, fd.pulse_s, DT) {
                pulses += 1;
                if burn(&fd, &g.weapons.spill_to_torso, &spec, &mut halo, &mut health).died {
                    died_at = Some(t as f32 * DT);
                    break;
                }
            }
        }
        let died_at = died_at.expect("burning kills");
        assert!(died_at > 2.0, "not at once: {died_at} s");
        assert!(pulses as f32 * fd.pulse_s >= died_at - fd.pulse_s, "a pulse every {} s", fd.pulse_s);
        assert!(halo.shield[fd.zone] == 0.0, "the arc went first");
    }

    /// Playtest round 4 ("it only breaks shield, it doesn't do damage"): standing in the fire with no halo, health
    /// falls with every pulse from the first; with a halo arc on the burning zone, the arc goes first (health
    /// untouched while it holds), the pulse that empties it carries the rest on, and from then on health falls by a
    /// whole pulse each time, until the burn kills.
    #[test]
    fn fire_burns_the_arc_first_then_health() {
        let g = GameData::embedded();
        let fd = g.throwables.molotov.damage;
        let spill = &g.weapons.spill_to_torso;
        let pulse = fd.dps * fd.pulse_s;
        let z = fd.zone;
        // No halo: health from the first pulse.
        let (mut halo, mut health) = (HaloState::full(&HaloSpec::NONE), Health::new(g.armor.zone_hp));
        for k in 1..=4 {
            let b = burn(&fd, spill, &HaloSpec::NONE, &mut halo, &mut health);
            assert_eq!((b.absorbed, b.to_hp), (0.0, pulse));
            assert!((health.hp[z] - (health.max[z] - pulse * k as f32)).abs() < 1e-3, "pulse {k}: {:?}", health.hp);
        }
        // A deathmatch halo (T2: every arc tier 2, the legs too).
        let tiers = g.rules.deathmatch_loadout.armor_tier(2).unwrap().tiers;
        let spec = HaloSpec::from_armor(&g.armor.resolve_halo(&crate::gear::HaloChoice::of_tiers(tiers, &g.armor)));
        let arc = spec.capacity[z];
        assert!(arc > pulse, "the legs arc holds more than a pulse: {arc}");
        let (mut halo, mut health) = (HaloState::full(&spec), Health::new(g.armor.zone_hp));
        let mut pulses = 0;
        while halo.shield[z] > 0.0 {
            let before = health.hp[z];
            let b = burn(&fd, spill, &spec, &mut halo, &mut health);
            pulses += 1;
            if halo.shield[z] > 0.0 {
                assert_eq!((b.absorbed, health.hp[z]), (pulse, before), "the arc takes it all while it holds");
            } else {
                assert!(b.shield_broke && (b.absorbed + b.to_hp - pulse).abs() < 1e-3, "the rest carries on");
            }
        }
        assert_eq!(pulses, (arc / pulse).ceil() as u32);
        for _ in 0..3 {
            let before = health.hp[z];
            let b = burn(&fd, spill, &spec, &mut halo, &mut health);
            assert_eq!((b.absorbed, b.to_hp), (0.0, pulse), "the arc is empty");
            assert!((before - health.hp[z] - pulse).abs() < 1e-3, "health takes the whole pulse");
        }
        let mut died = false;
        for _ in 0..200 {
            died |= burn(&fd, spill, &spec, &mut halo, &mut health).died;
        }
        assert!(died && health.dead, "and it kills");
    }

    /// The burn clock: the first pulse on stepping in, then one every pulse_s; stepping out resets it.
    #[test]
    fn burn_pulses_come_every_pulse_s() {
        let pulse_s = 0.25;
        let mut clock = 0.0;
        assert!(!pulse_due(&mut clock, false, pulse_s, DT));
        assert!(pulse_due(&mut clock, true, pulse_s, DT), "at once");
        let mut n = 1;
        for _ in 1..60 {
            n += pulse_due(&mut clock, true, pulse_s, DT) as u32;
        }
        assert_eq!(n, 4, "four pulses in a second");
        pulse_due(&mut clock, false, pulse_s, DT);
        assert!(pulse_due(&mut clock, true, pulse_s, DT), "stepping back in burns at once");
    }

    /// Smoke puts out fire: a smoke popping on a fire, and a fire spreading under a cloud. A cloud nearby that
    /// does not reach the flames leaves them burning.
    #[test]
    fn smoke_puts_out_fire() {
        let d = data();
        let level = yard();
        // A smoke landing in a fire.
        let mut w = ThrowWorld { fires: vec![Fire::new(id(1), Vec3::new(0.0, 0.0, 0.0))], ..Default::default() };
        let l = Launch {
            kind: ThrowKind::Smoke,
            seq: 2,
            origin: Vec3::new(0.0, 0.3, 0.0),
            vel: Vec3::new(0.0, -1.0, 0.0),
            ..Default::default()
        };
        w.throw(7, &l);
        let mut doused = None;
        for t in 0..300 {
            for e in w.step(&d, &level, DT) {
                if let WorldEvent::Doused { id, .. } = e {
                    doused = Some((t, id));
                }
            }
            if doused.is_some() {
                break;
            }
        }
        assert_eq!(doused.map(|d| d.1), Some(id(1)), "the fire went out");
        assert!(w.fires.is_empty() && w.smokes.len() == 1);
        // A fire bursting under a cloud goes out at once.
        let mut w = ThrowWorld {
            smokes: vec![Smoke { id: id(3), at: Vec3::new(0.0, 0.0, -2.0), age: 200 }],
            ..Default::default()
        };
        let m = Launch {
            kind: ThrowKind::Molotov,
            seq: 4,
            origin: Vec3::new(0.0, 0.5, 0.0),
            vel: Vec3::new(0.0, -2.0, 0.0),
            ..Default::default()
        };
        w.throw(7, &m);
        let mut events = Vec::new();
        for _ in 0..60 {
            events.extend(w.step(&d, &level, DT));
        }
        assert!(events.iter().any(|e| matches!(e, WorldEvent::Burst { kind: ThrowKind::Molotov, .. })));
        assert!(events.iter().any(|e| matches!(e, WorldEvent::Doused { .. })));
        assert!(w.fires.is_empty());
        // A cloud 12 m away leaves the fire alone.
        let mut w = ThrowWorld {
            smokes: vec![Smoke { id: id(5), at: Vec3::new(12.0, 0.0, 0.0), age: 200 }],
            fires: vec![Fire { id: id(6), at: Vec3::ZERO, age: 60 }],
            ..Default::default()
        };
        assert!(!w.step(&d, &level, DT).iter().any(|e| matches!(e, WorldEvent::Doused { .. })));
        assert_eq!(w.fires.len(), 1);
        // A thinned-out cloud does not douse either.
        let gone = Smoke {
            id: id(5),
            at: Vec3::ZERO,
            age: ((d.smoke.grow_s + d.smoke.hold_s + d.smoke.fade_s) / DT).ceil() as u32,
        };
        assert!(!douses(&d, DT, &gone, &Fire { id: id(6), at: Vec3::ZERO, age: 60 }));
    }

    #[test]
    fn the_hand_equips_charges_releases_and_counts() {
        let d = data();
        let t = &d.throw;
        let mut h = ThrowHand::new(ThrowKit { smoke: 1, molotov: 2, grenade: 0, knife: 0, ..Default::default() });
        let none = Buttons(0);
        let select = Buttons(Buttons::THROW_SMOKE);
        let fire = Buttons(Buttons::FIRE);
        assert_eq!(h.step(t, select, false, 60), HandEvents::default());
        h.step(t, none, true, 60);
        assert_eq!(h.step(t, select, true, 60), HandEvents::default());
        assert_eq!(h.selected, Some(ThrowKind::Smoke));
        assert_eq!(h.left.smoke, 1);
        for _ in 0..10 {
            assert_eq!(h.step(t, none, true, 60).released, None);
        }
        for _ in 0..200 {
            assert_eq!(h.step(t, fire, true, 60).released, None);
        }
        assert_eq!(h.charge_fraction(t, 60), 1.0);
        assert_eq!(h.step(t, none, true, 60).started, Some(ThrowKind::Smoke));
        assert_eq!(h.left.smoke, 1, "not consumed before launch");
        let mut launched = None;
        for _ in 0..secs_to_ticks(t.windup_s, 60) {
            launched = h.step(t, none, true, 60).released.or(launched);
        }
        assert_eq!(launched, Some((ThrowKind::Smoke, 1, ThrowStyle::Aimed, u16::MAX)));
        assert_eq!(h.left.smoke, 0);
        for _ in 0..secs_to_ticks(t.recover_s, 60) {
            h.step(t, none, true, 60);
        }
        assert!(!h.busy());
        h.step(t, Buttons(Buttons::THROW_MOLOTOV), true, 60);
        assert_eq!(
            h.step(t, Buttons(Buttons::ADS), true, 60).released,
            Some((ThrowKind::Molotov, 2, ThrowStyle::Underhand, 0))
        );
        assert_eq!(h.left.molotov, 1);
        for _ in 0..120 {
            assert_eq!(h.step(t, Buttons(Buttons::ADS), true, 60).released, None);
        }
    }

    #[test]
    fn cancel_or_switch_keeps_inventory_and_blocks_the_used_click() {
        let d = data();
        let mut h = ThrowHand::new(ThrowKit { smoke: 1, molotov: 1, grenade: 0, knife: 0, ..Default::default() });
        h.step(&d.throw, Buttons(Buttons::THROW_SMOKE), true, 60);
        h.step(&d.throw, Buttons(Buttons::FIRE), true, 60);
        h.step(&d.throw, Buttons(Buttons::THROW_CANCEL | Buttons::FIRE), true, 60);
        assert_eq!(h.selected, None);
        assert_eq!(h.left.total(), 2);
        assert!(h.block_mouse);
        assert!(!h.busy());
        h.step(&d.throw, Buttons(Buttons::FIRE), true, 60);
        assert!(h.block_mouse);
        h.step(&d.throw, Buttons(0), true, 60);
        assert!(!h.block_mouse);
        h.step(&d.throw, Buttons(Buttons::THROW_SMOKE), true, 60);
        h.step(&d.throw, Buttons(Buttons::THROW_MOLOTOV), true, 60);
        assert_eq!(h.selected, Some(ThrowKind::Molotov));
        h.step(&d.throw, Buttons(0), true, 60);
        h.step(&d.throw, Buttons(Buttons::THROW_MOLOTOV), true, 60);
        assert_eq!(h.selected, None);
        assert_eq!(h.left.total(), 2);
    }

    #[test]
    fn taps_keep_baseline_and_full_charge_is_capped_at_both_tick_rates() {
        let d = data();
        for hz in [60, 120] {
            let mut h = ThrowHand::new(ThrowKit { smoke: 1, molotov: 1, grenade: 0, knife: 0, ..Default::default() });
            h.step(&d.throw, Buttons(Buttons::THROW_SMOKE), true, hz);
            for _ in 0..secs_to_ticks(d.throw.charge_tap_s, hz) {
                h.step(&d.throw, Buttons(Buttons::FIRE), true, hz);
            }
            h.step(&d.throw, Buttons(0), true, hz);
            assert_eq!(h.windup.unwrap().charge, 0, "tap at {hz} Hz");
            let mut h = ThrowHand::new(ThrowKit { smoke: 1, molotov: 1, grenade: 0, knife: 0, ..Default::default() });
            h.step(&d.throw, Buttons(Buttons::THROW_SMOKE), true, hz);
            for _ in 0..secs_to_ticks(d.throw.charge_s + 1.0, hz) {
                h.step(&d.throw, Buttons(Buttons::FIRE), true, hz);
            }
            h.step(&d.throw, Buttons(0), true, hz);
            assert_eq!(h.windup.unwrap().charge, u16::MAX, "full at {hz} Hz");
        }
    }

    /// Playtest round 4 ("the trajectory should change at what angle you look; the holding is just for how hard,
    /// and short should be a lob"): the throw leaves along the view (lifted the same little bit at any charge), so
    /// at any charge a higher look lands farther (up to a high lob) and a lower one nearer; the charge changes only
    /// the speed, from the tap's soft lob to the full hold's hardest throw, in proportion.
    #[test]
    fn the_view_aims_the_throw_and_the_hold_sets_its_strength() {
        let d = data();
        let t = &d.throw;
        let mut level = Level { kill_y: -100.0, ..Default::default() };
        level.world.push(Brush::cuboid(Vec3::new(-1000., -1., -1000.), Vec3::new(1000., 0., 1000.), BrushKind::Solid));
        let eye = Vec3::new(0., 1.6, 0.);
        // Where a molotov thrown so lands (its first impact), and how far from the thrower.
        let land = |pitch: f32, style, charge| {
            let (origin, vel) = launch_charged(t, &level.world, eye, Vec3::ZERO, 0., pitch, style, charge);
            let l = Launch { kind: ThrowKind::Molotov, origin, vel, style, charge, ..Default::default() };
            let path = predict_launch(&d, &level, &l, DT, 2000);
            path.burst.expect("it lands").with_y(0.0).length()
        };
        for charge in [0, u16::MAX / 2, u16::MAX] {
            // The aim decides where it goes: from looking at the floor nearby up to a high lob.
            let pitches = [-0.5, -0.2, 0.0, 0.2, 0.45];
            let ranges: Vec<f32> = pitches.iter().map(|p| land(*p, ThrowStyle::Overhand, charge)).collect();
            assert!(
                ranges.windows(2).all(|w| w[1] > w[0] + 0.2),
                "charge {charge}: farther as you look up: {ranges:?}"
            );
            // ... and the direction it leaves in is the view's at any charge.
            for pitch in pitches {
                let (_, vel) =
                    launch_charged(t, &level.world, eye, Vec3::ZERO, 0.4, pitch, ThrowStyle::Overhand, charge);
                let want = view_dir(0.4, pitch + t.lift_deg.to_radians());
                assert!((vel.normalize() - want).length() < 1e-5, "charge {charge}, pitch {pitch}");
            }
        }
        // The hold sets only the speed: a tap is the soft lob, a full hold the hardest throw, in proportion.
        let speed =
            |charge| launch_charged(t, &level.world, eye, Vec3::ZERO, 0., 0.1, ThrowStyle::Overhand, charge).1.length();
        assert!((speed(0) - t.speed_mps).abs() < 1e-3);
        assert!((speed(u16::MAX) - t.speed_mps * t.charged_speed_mult).abs() < 1e-3);
        let half = speed(u16::MAX / 2);
        assert!((half - (speed(0) + speed(u16::MAX)) * 0.5).abs() < 0.01, "in proportion: {half}");
        assert!(t.speed_mps <= 11.0 && t.charged_speed_mult >= 2.5, "a soft tap, a hard full throw");
        // A tap at a level look is a short lob; a full one goes several times as far; the RMB toss is softest.
        let (tap, full) = (land(0.0, ThrowStyle::Overhand, 0), land(0.0, ThrowStyle::Overhand, u16::MAX));
        assert!(tap < 8.0 && full > tap * 3.0, "tap {tap} m, full {full} m");
        assert!(land(0.0, ThrowStyle::Underhand, 0) < tap);
        // A launcher's 40 mm grenade keeps its own muzzle speed (no charge).
        let (_, round) = crate::grenade::launch(&d.grenade, &level.world, eye, Vec3::ZERO, 0.0, 0.3);
        assert!((round.length() - d.grenade.speed_mps).abs() < 1e-3);
        // A full smoke throw still lands before its fuse, as high as it is aimed.
        let (origin, vel) = launch_charged(t, &level.world, eye, Vec3::ZERO, 0., 0.6, ThrowStyle::Overhand, u16::MAX);
        let l = Launch { kind: ThrowKind::Smoke, origin, vel, charge: u16::MAX, ..Default::default() };
        let mut p = Projectile::new(id(1), &l);
        let mut landed_s = None;
        for _ in 0..2000 {
            if let Flight::Bounced { .. } = p.step(&d, &level, DT) {
                landed_s = Some(p.age as f32 * DT);
                break;
            }
        }
        assert!(landed_s.expect("it lands") < d.smoke.charged_fuse_s, "{landed_s:?}");
    }

    /// A throw leaves from the right hand ahead of the eye, along the aim lifted a little, faster when running
    /// forward; with the hand in a wall it leaves from the eye.
    #[test]
    fn a_throw_leaves_the_right_hand_along_the_aim() {
        let d = data();
        let t = &d.throw;
        let w = CollisionWorld::default();
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let (origin, vel) = launch(t, &w, eye, Vec3::ZERO, 0.0, 0.0);
        // Yaw 0 looks down -Z: right is +X.
        assert!(origin.x > 0.0 && origin.z < 0.0 && origin.y < eye.y, "{origin}");
        assert!((vel.length() - t.speed_mps).abs() < 1e-3);
        assert!(vel.z < 0.0 && vel.y > 0.0, "forward and a little up: {vel}");
        let (_, running) = launch(t, &w, eye, Vec3::new(0.0, 0.0, -6.0), 0.0, 0.0);
        assert!(running.length() > vel.length());
        let mut walled = CollisionWorld::default();
        walled.push(Brush::cuboid(Vec3::new(-2.0, 0.0, -0.6), Vec3::new(2.0, 3.0, -0.2), BrushKind::Solid));
        let (origin, _) = launch(t, &walled, eye, Vec3::ZERO, 0.0, 0.0);
        assert_eq!(origin, eye, "the hand is in the wall");
    }

    /// Bullet tunnels: clear at once, refill at the end of their life and age out of the ring; the ring keeps the
    /// newest TUNNELS lines.
    #[test]
    fn tunnels_age_out() {
        let (life, refill) = (2.0, 0.8);
        assert_eq!(tunnel_open(0.0, life, refill), 1.0);
        assert_eq!(tunnel_open(1.0, life, refill), 1.0);
        assert!((tunnel_open(1.6, life, refill) - 0.5).abs() < 1e-5, "refilling");
        assert_eq!(tunnel_open(2.0, life, refill), 0.0);
        let mut r = Tunnels::default();
        r.push(Vec3::ZERO, Vec3::X, 0.0);
        r.push(Vec3::ZERO, Vec3::Y, 1.5);
        assert_eq!(r.live(1.6, life, refill).count(), 2);
        assert_eq!(r.live(2.5, life, refill).count(), 1, "the first refilled");
        r.prune(2.5, life);
        assert_eq!(r.slots.iter().flatten().count(), 1);
        r.prune(4.0, life);
        assert_eq!(r.slots.iter().flatten().count(), 0, "all aged out");
        for k in 0..(TUNNELS + 3) {
            r.push(Vec3::ZERO, Vec3::X * k as f32, 5.0 + k as f32 * 0.01);
        }
        let kept: Vec<f32> = r.slots.iter().flatten().map(|t| t.b.x).collect();
        assert_eq!(kept.len(), TUNNELS);
        assert!(!kept.contains(&0.0) && kept.contains(&((TUNNELS + 2) as f32)), "the oldest overwritten: {kept:?}");
    }
}
