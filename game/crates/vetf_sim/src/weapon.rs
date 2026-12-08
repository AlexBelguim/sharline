//! Weapon state machine: fire rate, fire modes, reloads, mag checks, ADS, spread and bloom.
//!
//! Timers are counted in fixed ticks so predicted and authoritative copies compare exactly.
//! The player normally never sees an exact round count: the HUD only gets a [`MagEstimate`] from a mag check.
//! The one exception is the [`MagCheckMode::Exact`] option (user direction 2026-10-09): a match setting the host
//! picks in the lobby (team deathmatch, free-for-all) or a personal one in the gun range. Off by default.

use crate::data::{
    AmmoChoice, AmmoSpec, AttachmentCategory, FireMode, GameData, ModifierTotals, RecoilSpec, ShotSignature,
    WeaponClass, WeaponSpec,
};
use crate::input::{Buttons, InputFrame, view_dir};
use crate::movement::MoveMode;
use crate::rng::SplitMix;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub fn secs_to_ticks(s: f32, tick_hz: u32) -> u16 {
    (s * tick_hz as f32).round().max(0.0) as u16
}

/// Ticks between shots: 720 RPM at 60 Hz = 5 ticks; bolt guns use the bolt cycle.
/// Aiming down sights slows automatic fire by `ads_rpm_mult` (720 -> 612 RPM rounds to 6 ticks).
pub fn fire_interval_ticks(w: &WeaponSpec, tick_hz: u32, aimed: bool) -> u16 {
    let rpm = if aimed { w.rpm * w.ads_rpm_mult } else { w.rpm };
    let s = w.bolt_cycle_s.unwrap_or(60.0 / rpm);
    secs_to_ticks(s, tick_hz).max(1)
}

/// The gun counts as aimed for fire rate and accuracy from this ADS progress on.
pub const ADS_AIMED: f32 = 0.9;

/// The player is using the gun: fire or aim held, or a mag check started or under way. Sprinting lowers the
/// gun only while it is not in use (see [`WeaponState::step`]), so a sprinting player can fire, aim and check
/// the magazine without slowing down; the gun comes up from the sprint pose in `sprint_to_fire_s` (user
/// direction 2026-10-08).
pub fn gun_in_use(b: Buttons, action: WeaponAction) -> bool {
    b.held(Buttons::FIRE)
        || b.held(Buttons::ADS)
        || b.held(Buttons::MAG_CHECK)
        || matches!(action, WeaponAction::MagChecking { .. })
}

// ---------------------------------------------------------------------------------------------- loadout

/// Most magazines a loadout can carry. Each has a fixed slot (1..=6) the player learns.
pub const MAX_MAGS: usize = 6;

/// A weapon with its attachments resolved: fixed for one life.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponLoadout {
    pub weapon: u8,
    /// Magazines in slot order, each with its own ammo. Slot 1 (index 0) starts in the gun, and a
    /// magazine always goes back to its own slot, so players learn where their good rounds sit.
    pub mags: Vec<AmmoSpec>,
    pub attachments: Vec<String>,
    pub mag_capacity: u16,
    /// The optic's zoom as it starts (a variable optic's default; 1 without an optic). A variable optic's live
    /// zoom is the aiming player's own (the client's `scope_zoom`) and never goes over the wire.
    pub zoom: f32,
    pub mods: ModTotals,
    /// The gun carries a laser (attachments.ron `laser: true`): the Laser key turns it on and off.
    pub laser: bool,
    /// `mods.hip_spread` with the laser off: the laser's own `hip_spread` counts only while it is on (D2).
    pub hip_spread_laser_off: f32,
    /// 40 mm grenades the gun's underbarrel launcher (attachments.ron `launcher: true`) carries each life, from
    /// `throwables.ron` `grenade.ugl.rounds`; 0 without one.
    #[serde(default)]
    pub ugl_rounds: u8,
    /// Loose rounds, no magazines (the battle royale, DESIGN_DELTAS 98; `battle_royale.ron` `ammo`): the gun has one
    /// magazine of its own (slot 0, always the loaded one) and slot 1 is the loose rounds of its calibre the player
    /// carries. A reload tops the gun's magazine up from them ([`loose_reload`]) in the same reload time; with none,
    /// there is no reload. The loadout builder (the raid inventory, `inventory::gear`) sets it; `resolve` never does.
    #[serde(default)]
    pub loose_rounds: bool,
}

/// Serializable copy of [`ModifierTotals`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ModTotals {
    pub ads_time: f32,
    pub move_mult: f32,
    pub sway: f32,
    pub recoil_v: f32,
    pub recoil_h: f32,
    pub hip_spread: f32,
    pub reload: f32,
    pub sprint_to_fire: f32,
    /// A shotgun's pellet cone (the chokes).
    pub cone: f32,
}

impl From<ModifierTotals> for ModTotals {
    fn from(m: ModifierTotals) -> Self {
        Self {
            ads_time: m.ads_time,
            move_mult: m.move_mult,
            sway: m.sway,
            recoil_v: m.recoil_v,
            recoil_h: m.recoil_h,
            hip_spread: m.hip_spread,
            reload: m.reload,
            sprint_to_fire: m.sprint_to_fire,
            cone: m.cone,
        }
    }
}

impl WeaponLoadout {
    /// Resolve a weapon id, its magazines (in slot order) and attachment ids. Attachments that do not
    /// fit are ignored; missing categories fall back to the weapon's defaults (so every gun always has a
    /// magazine). Ammo the gun cannot load falls back to standard; past [`MAX_MAGS`] are dropped, and
    /// no magazines at all means one standard magazine.
    pub fn resolve(data: &GameData, weapon_id: &str, mags: &[AmmoChoice], attachments: &[String]) -> Option<Self> {
        let weapon = data.weapon_index(weapon_id)?;
        let spec = &data.weapons.weapons[weapon];
        let standard = data.ammo_for(spec, AmmoChoice::STANDARD)?;
        let mut mags: Vec<AmmoSpec> =
            mags.iter().take(MAX_MAGS).map(|c| data.ammo_for(spec, *c).unwrap_or_else(|| standard.clone())).collect();
        if mags.is_empty() {
            mags.push(standard);
        }
        let fits = |id: &str| data.attachment(id).filter(|a| a.fits.iter().any(|f| f == weapon_id));
        let mut chosen: Vec<&crate::data::AttachmentSpec> = Vec::new();
        for id in attachments {
            if let Some(a) = fits(id)
                && !chosen.iter().any(|c| c.cat == a.cat)
            {
                chosen.push(a);
            }
        }
        for a in &data.attachments.attachments {
            if a.default_for.iter().any(|w| w == weapon_id) && !chosen.iter().any(|c| c.cat == a.cat) {
                chosen.push(a);
            }
        }
        let mag_capacity = chosen
            .iter()
            .find(|a| a.cat == AttachmentCategory::Mag)
            .and_then(|a| a.capacity)
            .or_else(|| data.attachment(&spec.mag_default).and_then(|a| a.capacity))?;
        let zoom = chosen.iter().find(|a| a.cat == AttachmentCategory::Optic).map_or(1.0, |a| a.start_zoom());
        let laser = chosen.iter().any(|a| a.laser);
        let ugl_rounds = if chosen.iter().any(|a| a.launcher) { data.throwables.grenade.ugl.rounds } else { 0 };
        let hip_spread_laser_off = ModifierTotals::combine(chosen.iter().copied().filter(|a| !a.laser)).hip_spread;
        Some(Self {
            weapon: weapon as u8,
            mags,
            attachments: chosen.iter().map(|a| a.id.clone()).collect(),
            mag_capacity,
            zoom,
            mods: ModifierTotals::combine(chosen.iter().copied()).into(),
            laser,
            hip_spread_laser_off,
            ugl_rounds,
            loose_rounds: false,
        })
    }

    /// The attachments' hip-spread multiplier with the laser on or off (a gun without a laser: the same either way).
    pub fn hip_spread(&self, laser_on: bool) -> f32 {
        if self.laser && !laser_on { self.hip_spread_laser_off } else { self.mods.hip_spread }
    }

    pub fn spec<'a>(&self, data: &'a GameData) -> &'a WeaponSpec {
        &data.weapons.weapons[self.weapon as usize]
    }

    /// How this gun's shots show and sound to everyone, from its parts (a suppressor, a heavy compensator).
    pub fn signature(&self, data: &GameData) -> ShotSignature {
        let parts = ShotSignature::of(self.attachments.iter().filter_map(|id| data.attachment(id)));
        // A gun with heat shoots a beam (the LF-3 Lanternfish): it draws as one.
        ShotSignature { beam: self.spec(data).heat.is_some(), ..parts }
    }

    /// Resolve the default loadout from rules.ron.
    pub fn default_for(data: &GameData) -> Self {
        let l = &data.rules.default_loadout;
        Self::resolve(data, &l.primary, &l.mags, &l.attachments).expect("valid default loadout")
    }

    /// The ammo in magazine slot `slot` (0-based).
    pub fn ammo(&self, slot: u8) -> &AmmoSpec {
        &self.mags[(slot as usize).min(self.mags.len() - 1)]
    }

    /// Gear-budget points for the ammo: each magazine is priced on its own.
    pub fn ammo_gear_cost(&self) -> u32 {
        self.mags.iter().map(|m| m.gear_cost).sum()
    }
}

/// A reload with loose rounds (no magazines, [`WeaponLoadout::loose_rounds`]): the magazine in slot `mag` takes rounds
/// from the loose ones in slot `from` up to `capacity`. Returns how many went in (0: it was full, or no rounds).
pub fn loose_reload(rounds: &mut [u16], mag: u8, from: u8, capacity: u16) -> u16 {
    let (m, f) = (mag as usize, from as usize);
    if m == f || m >= rounds.len() || f >= rounds.len() {
        return 0;
    }
    let n = capacity.saturating_sub(rounds[m]).min(rounds[f]);
    rounds[m] += n;
    rounds[f] -= n;
    n
}

// ---------------------------------------------------------------------------------------------- mag estimate

/// What a mag check tells the player: an estimate read through the magazine window, never a count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MagEstimate {
    Empty,
    AlmostEmpty,
    LessThanHalf,
    AboutHalf,
    MoreThanHalf,
    NearlyFull,
    Full,
}

impl MagEstimate {
    pub fn from_rounds(rounds: u16, capacity: u16) -> Self {
        if rounds == 0 || capacity == 0 {
            return Self::Empty;
        }
        if rounds >= capacity {
            return Self::Full;
        }
        match rounds as f32 / capacity as f32 {
            f if f < 0.15 => Self::AlmostEmpty,
            f if f < 0.4 => Self::LessThanHalf,
            f if f < 0.6 => Self::AboutHalf,
            f if f < 0.85 => Self::MoreThanHalf,
            _ => Self::NearlyFull,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Empty => "EMPTY",
            Self::AlmostEmpty => "ALMOST EMPTY",
            Self::LessThanHalf => "LESS THAN HALF",
            Self::AboutHalf => "ABOUT HALF",
            Self::MoreThanHalf => "MORE THAN HALF",
            Self::NearlyFull => "NEARLY FULL",
            Self::Full => "FULL",
        }
    }

    /// Which of the six HUD bar segments (0 = empty end .. 5 = full end) lights up.
    pub fn segment(self) -> u8 {
        match self {
            Self::Empty | Self::AlmostEmpty => 0,
            Self::LessThanHalf => 1,
            Self::AboutHalf => 2,
            Self::MoreThanHalf => 3,
            Self::NearlyFull => 4,
            Self::Full => 5,
        }
    }
}

/// How exactly a player reads their rounds (user direction 2026-10-09). [`MagCheckMode::Estimate`], the
/// default everywhere, is the genre rule: no counter, a mag check gives a [`MagEstimate`]. With
/// [`MagCheckMode::Exact`] the HUD keeps a counter of the rounds in the gun's magazine, the mag check card and
/// the reload radial give exact counts too. The gun model's magazine window keeps its coarse level either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum MagCheckMode {
    #[default]
    Estimate,
    Exact,
}

impl MagCheckMode {
    pub const ALL: [MagCheckMode; 2] = [MagCheckMode::Estimate, MagCheckMode::Exact];

    pub fn label(self) -> &'static str {
        match self {
            Self::Estimate => "ESTIMATE",
            Self::Exact => "EXACT",
        }
    }

    pub fn is_exact(self) -> bool {
        self == Self::Exact
    }
}

// ---------------------------------------------------------------------------------------------- state

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReloadKind {
    /// Rounds left in the mag: the partial mag goes back into the pouch.
    Tactical,
    /// Mag ran dry: longer, the bolt has to be released.
    Empty,
    /// A tube magazine (round 5, the Bison): shells go in one by one from the pouch in `slot`; `left` counts down to
    /// the next shell. Pulling the trigger stops it (and fires, with a shell in).
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponAction {
    Ready,
    Equipping {
        left: u16,
    },
    /// Swapping to the magazine in `slot` (0-based).
    Reloading {
        left: u16,
        kind: ReloadKind,
        slot: u8,
    },
    MagChecking {
        left: u16,
    },
    /// Putting the gun away for the one in weapon slot `to` (weapon slots, DIRECTION_LOG 22 round): when `left` runs
    /// out, the player's step swaps the guns ([`WeaponState::draw`]) and the new one is drawn (`Equipping`).
    Holstering {
        left: u16,
        to: WeaponSlot,
    },
}

// ---------------------------------------------------------------------------------------------- weapon slots

/// A weapon slot: PRIMARY, PRIMARY 2 (the extraction mode's second main gun; a mode rule elsewhere) and the SIDEARM.
/// The number keys 1/2/3 pick them in this order (user: "in the extraction shooter you can have 2 main weapons").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum WeaponSlot {
    #[default]
    Primary,
    Primary2,
    Sidearm,
}

impl WeaponSlot {
    pub const ALL: [WeaponSlot; 3] = [WeaponSlot::Primary, WeaponSlot::Primary2, WeaponSlot::Sidearm];

    /// Its number key and its code in [`InputFrame::slot`] (1, 2, 3).
    pub fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The slot of a number key or an input code (1..=3), if any.
    pub fn from_number(n: u8) -> Option<WeaponSlot> {
        Self::ALL.get((n as usize).checked_sub(1)?).copied()
    }

    /// The HUD's and the wheel's word for it.
    pub fn label(self) -> &'static str {
        match self {
            WeaponSlot::Primary => "PRIMARY",
            WeaponSlot::Primary2 => "PRIMARY 2",
            WeaponSlot::Sidearm => "SIDEARM",
        }
    }
}

/// What a gun put away keeps until it is drawn again: its rounds (per magazine, so ammo and the mag check stay per
/// gun), the magazine in it, its fire mode and its laser. Everything else (the bolt, the bloom, the aim) starts fresh
/// when it comes out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StowedGun {
    pub slot: WeaponSlot,
    pub rounds: Vec<u16>,
    pub loaded: u8,
    pub fire_mode: FireMode,
    pub laser_on: bool,
}

/// The result card a mag check leaves on the HUD for a few seconds: an estimate, and which magazine
/// (slot, so its ammo) is in the gun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagCard {
    pub estimate: MagEstimate,
    pub slot: u8,
    pub left: u16,
}

/// Seconds the mag check card stays up (design/ui mockup 02: "card stays 3 s").
pub const MAG_CARD_S: f32 = 3.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponState {
    pub fire_mode: FireMode,
    /// Rounds in each magazine, by slot (see [`WeaponLoadout::mags`]). Internal only: never shown.
    pub rounds: Vec<u16>,
    /// The slot (0-based) of the magazine in the gun. The others sit in the pouch.
    pub loaded: u8,
    pub action: WeaponAction,
    /// Ticks until the next shot is allowed (fire interval / bolt cycle).
    pub cooldown: u16,
    /// Ticks until the gun is up after sprinting (or an item, or a mantle).
    pub sprint_lock: u16,
    /// A trigger pull that came while the gun was still coming up from a sprint: the gun keeps coming up, and
    /// the shot goes off as soon as it is up (so a quick tap on the run is never lost).
    pub fire_queued: bool,
    /// Shots in the current burst (drives the recoil pattern).
    pub burst: u16,
    /// Ticks since the last shot (saturating).
    pub since_shot: u16,
    /// Total shots fired this life: seeds spread and identifies shot claims.
    pub shot_seq: u32,
    pub prev_buttons: Buttons,
    pub bloom_deg: f32,
    /// 0 = hip, 1 = fully aimed down sights.
    pub ads: f32,
    pub card: Option<MagCard>,
    /// The laser is on (the Laser key toggles it; on at spawn). Replicated, so everyone draws a beam only while it
    /// is on, and the laser's `hip_spread` counts only then ([`WeaponLoadout::hip_spread`]). Meaningless on a gun
    /// without a laser.
    pub laser_on: bool,
    /// Ticks this gun state has run: the clock of the hip sway ([`Self::hip_sway_deg`]). Replicated, so the host
    /// and the shooter's prediction put a hip shot in the same place.
    #[serde(default)]
    pub sway_tick: u32,
    /// The weapon slot of the gun in hand (its [`crate::player::Loadout::held`] gun). Replicated, so everyone draws
    /// the gun a player holds.
    #[serde(default)]
    pub slot: WeaponSlot,
    /// The slot held before the last swap: a tap of the weapon wheel swaps back to it.
    #[serde(default)]
    pub last_slot: WeaponSlot,
    /// The other guns' state while they are put away (a slot drawn for the first time this life starts full).
    #[serde(default)]
    pub stowed: Vec<StowedGun>,
    /// A beam's heat in fixed point, 0 (cold) to [`HEAT_FULL`] (overheated) (weapons.ron `heat`; new guns: the LF-3
    /// Lanternfish). Internal like the rounds: the player reads a [`HeatLevel`] off the gun's glow and sound, never this
    /// number. Replicated so everyone sees the gun glow. An integer, not an f32: one byte on the wire for every gun
    /// with no heat (a varint 0; the upload estimate, net.ron `player_bytes`), and exact for prediction.
    #[serde(default)]
    pub heat: u16,
    /// Ticks left of a forced vent after an overheat: the beam cannot fire until it is over.
    #[serde(default)]
    pub vent: u16,
}

/// A full heat bar in [`WeaponState::heat`]'s fixed point. A shot adds `HEAT_FULL / shots_to_overheat` rounded up, so
/// exactly the `shots_to_overheat`th fills it (data validation keeps that at 100 shots or fewer).
pub const HEAT_FULL: u16 = 10_000;

/// How hot a beam reads (the gun's glow, its sound, the HUD's one word): a coarse level, never the heat itself, as the
/// mag check gives an estimate and not a count (CLAUDE.md: no exact counters).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeatLevel {
    Cool,
    Warm,
    Hot,
    /// Overheated: venting, no fire until it is over.
    Venting,
}

impl HeatLevel {
    /// Heat from which the gun reads warm, and hot.
    pub const WARM_FROM: f32 = 0.35;
    pub const HOT_FROM: f32 = 0.7;

    pub fn of(heat: f32, venting: bool) -> Self {
        match heat {
            _ if venting => Self::Venting,
            h if h >= Self::HOT_FROM => Self::Hot,
            h if h >= Self::WARM_FROM => Self::Warm,
            _ => Self::Cool,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cool => "COOL",
            Self::Warm => "WARM",
            Self::Hot => "HOT",
            Self::Venting => "OVERHEATED",
        }
    }
}

/// Movement facts the weapon needs this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponEnv {
    pub mode: MoveMode,
    pub sprinting: bool,
    pub crouched: bool,
    /// Horizontal speed / jog speed.
    pub speed_frac: f32,
    pub broken_arms: bool,
    /// An item is in hand (or was put away this tick, unless a reload put it away): the gun is down like
    /// when sprinting, and no reload.
    pub hands_busy: bool,
    /// A shot of the underbarrel launcher is waiting: the gun comes up for it as for a trigger pull.
    pub raise: bool,
}

/// A shot fired this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shot {
    pub seq: u32,
    /// The magazine slot it came from: its ammo decides the damage.
    pub ammo_slot: u8,
    /// Spread cone half-angle at the moment of firing (degrees).
    pub spread_deg: f32,
    /// Recoil kick to apply to the view after this shot (degrees, pitch up +, yaw right +).
    pub kick_pitch: f32,
    pub kick_yaw: f32,
    /// The hip sway at the shot (degrees, yaw right +, pitch up +): the shot leaves this far off the view.
    pub sway_yaw_deg: f32,
    pub sway_pitch_deg: f32,
    /// The weapon slot of the gun that fired it (its damage, ammo, look and sound are that gun's).
    pub slot: WeaponSlot,
}

impl Shot {
    /// The view angles (radians) the shot actually leaves along: the view plus the hip sway.
    pub fn aim(&self, yaw: f32, pitch: f32) -> (f32, f32) {
        (yaw - self.sway_yaw_deg.to_radians(), pitch + self.sway_pitch_deg.to_radians())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeaponEvents {
    pub shot: Option<Shot>,
    pub dry_fire: bool,
    pub reload_started: Option<ReloadKind>,
    pub reload_finished: bool,
    pub mag_check_started: bool,
    pub mag_checked: Option<MagEstimate>,
    pub fire_mode_changed: bool,
    pub laser_toggled: bool,
    /// A pump-action's pump was worked (round 5): `pump.delay_s` after the shot. Its sound and animation follow it.
    pub pumped: bool,
    /// A shell went into the tube (round 5: a shell-by-shell reload).
    pub shell_loaded: bool,
    /// The beam's shot filled its heat: it vents now (new guns: the Lanternfish's overheat sound and vents).
    pub overheated: bool,
    /// The vent is over: the beam can fire again.
    pub vented: bool,
    /// The trigger was pulled on a venting beam (its locked-out buzz).
    pub vent_blocked: bool,
    /// The gun started going away for the one in this slot (weapon slots).
    pub holster_started: Option<WeaponSlot>,
    /// The gun is put away: the player's step swaps in the one in this slot now ([`WeaponState::draw`]).
    pub holstered: Option<WeaponSlot>,
    /// The gun of this slot came out (the swap happened; it is being drawn).
    pub drawn: Option<WeaponSlot>,
}

impl WeaponState {
    /// Fill `count` magazines back to `capacity`: the emptiest spare in the pouch first, the one in the gun
    /// last. Full magazines are skipped. Returns how many were topped up.
    pub fn refill_mags(&mut self, count: u8, capacity: u16) -> u8 {
        let mut done = 0;
        while done < count {
            let loaded = self.loaded as usize;
            let pick = (0..self.rounds.len())
                .filter(|&i| self.rounds[i] < capacity)
                .min_by_key(|&i| (i == loaded, self.rounds[i], i));
            let Some(i) = pick else { break };
            self.rounds[i] = capacity;
            done += 1;
        }
        done
    }

    pub fn new(data: &GameData, loadout: &WeaponLoadout) -> Self {
        let spec = loadout.spec(data);
        let hz = data.net.tick_hz;
        // Loose rounds: the gun's own magazine full, the loose rounds unknown until the inventory says (none).
        let mut rounds = vec![loadout.mag_capacity; loadout.mags.len()];
        if loadout.loose_rounds {
            rounds.iter_mut().skip(1).for_each(|r| *r = 0);
        }
        Self {
            fire_mode: spec.fire_modes.first().copied().unwrap_or(FireMode::Semi),
            rounds,
            loaded: 0,
            action: WeaponAction::Equipping { left: secs_to_ticks(spec.equip_s, hz) },
            cooldown: 0,
            sprint_lock: 0,
            fire_queued: false,
            burst: 0,
            since_shot: u16::MAX,
            shot_seq: 0,
            prev_buttons: Buttons::default(),
            bloom_deg: 0.0,
            ads: 0.0,
            card: None,
            laser_on: true,
            sway_tick: 0,
            slot: WeaponSlot::Primary,
            last_slot: WeaponSlot::Primary,
            stowed: Vec::new(),
            heat: 0,
            vent: 0,
        }
    }

    /// Start putting the gun away for the one in slot `to` (the player's step checks that the loadout carries it).
    /// It takes the held gun's `holster_s`; the new gun then comes out in its `equip_s` ([`Self::draw`]). A pick
    /// while one is going away only changes where it goes; picking the held gun's slot then brings it back up (as
    /// long as it had been going away). Aiming, a reload, a mag check and a waiting trigger pull stop. Returns
    /// whether anything changed.
    pub fn request_switch(&mut self, data: &GameData, held: &WeaponLoadout, to: WeaponSlot) -> bool {
        let hz = data.net.tick_hz;
        let holster = secs_to_ticks(held.spec(data).holster_s, hz).max(1);
        if let WeaponAction::Holstering { left, to: going } = &mut self.action {
            if to == self.slot {
                // Changed our mind: the gun comes back up as far as it went down.
                self.action = WeaponAction::Equipping { left: holster.saturating_sub(*left).max(1) };
            } else {
                *going = to;
            }
            return true;
        }
        if to == self.slot {
            return false;
        }
        self.action = WeaponAction::Holstering { left: holster, to };
        self.ads = 0.0;
        self.fire_queued = false;
        self.card = None;
        true
    }

    /// Swap in the gun of slot `to` (its loadout `gun`), once the one in hand is put away: the held gun's rounds,
    /// magazine, fire mode and laser are stowed with its slot, the new one's come back (full magazines the first time
    /// this life), and it is drawn in its `equip_s`. The shot counter (it names shot claims), the trigger's last state
    /// and the sway clock carry on.
    pub fn draw(&mut self, data: &GameData, gun: &WeaponLoadout, to: WeaponSlot) {
        let away = StowedGun {
            slot: self.slot,
            rounds: std::mem::take(&mut self.rounds),
            loaded: self.loaded,
            fire_mode: self.fire_mode,
            laser_on: self.laser_on,
        };
        let mut stowed = std::mem::take(&mut self.stowed);
        stowed.retain(|s| s.slot != away.slot);
        let back = stowed.iter().position(|s| s.slot == to).map(|i| stowed.remove(i));
        stowed.push(away);
        stowed.sort_by_key(|s| s.slot);
        let fresh = WeaponState::new(data, gun);
        let last = self.slot;
        *self = WeaponState {
            shot_seq: self.shot_seq,
            prev_buttons: self.prev_buttons,
            sway_tick: self.sway_tick,
            slot: to,
            last_slot: last,
            stowed,
            ..fresh
        };
        if let Some(b) = back {
            let n = gun.mags.len();
            self.rounds = b.rounds;
            self.rounds.resize(n, gun.mag_capacity);
            self.loaded = b.loaded.min(n.saturating_sub(1) as u8);
            if gun.spec(data).fire_modes.contains(&b.fire_mode) {
                self.fire_mode = b.fire_mode;
            }
            self.laser_on = b.laser_on;
        }
    }

    /// A put-away gun's rounds by magazine (`None`: not drawn yet this life, so full).
    pub fn stowed(&self, slot: WeaponSlot) -> Option<&StowedGun> {
        self.stowed.iter().find(|s| s.slot == slot)
    }

    /// Going away or coming out after a swap (the viewmodel lowers it, nothing fires).
    pub fn swapping(&self) -> bool {
        matches!(self.action, WeaponAction::Holstering { .. })
    }

    pub fn is_ready(&self) -> bool {
        self.action == WeaponAction::Ready
    }

    /// The beam is venting after an overheat (no fire).
    pub fn venting(&self) -> bool {
        self.vent > 0
    }

    /// How hot the gun reads ([`HeatLevel`]); a gun with no heat is always cool.
    pub fn heat_level(&self) -> HeatLevel {
        HeatLevel::of(self.heat_frac(), self.venting())
    }

    /// The beam's heat, 0 (cold) to 1 (overheated).
    pub fn heat_frac(&self) -> f32 {
        f32::from(self.heat) / f32::from(HEAT_FULL)
    }

    /// The gun is down (sprint, mantle or an item in hand) or still coming up: the viewmodel's sprint pose.
    pub fn lowered(&self) -> bool {
        self.sprint_lock > 0
    }

    /// Rounds in the magazine in the gun. Internal only: never shown.
    pub fn mag(&self) -> u16 {
        self.rounds.get(self.loaded as usize).copied().unwrap_or(0)
    }

    fn mag_mut(&mut self) -> &mut u16 {
        let i = self.loaded as usize;
        &mut self.rounds[i]
    }

    /// Whether the magazine in `slot` still holds rounds. The reload radial may dim spent magazines
    /// (you emptied them yourself); it never shows how many rounds are left.
    pub fn slot_has_rounds(&self, slot: u8) -> bool {
        self.rounds.get(slot as usize).is_some_and(|r| *r > 0)
    }

    /// The magazine a tap of reload takes: the next slot after the one in the gun, in slot order
    /// (wrapping), that still holds rounds.
    pub fn next_slot(&self) -> Option<u8> {
        let n = self.rounds.len();
        (1..n).map(|k| ((self.loaded as usize + k) % n) as u8).find(|s| self.slot_has_rounds(*s))
    }

    /// Advance one tick.
    pub fn step(
        &mut self,
        data: &GameData,
        loadout: &WeaponLoadout,
        input: &InputFrame,
        env: &WeaponEnv,
    ) -> WeaponEvents {
        let spec = loadout.spec(data);
        let hz = data.net.tick_hz;
        let dt = 1.0 / hz as f32;
        let b = input.buttons;
        let prev = self.prev_buttons;
        self.prev_buttons = b;
        let mut ev = WeaponEvents::default();

        // The laser toggles at any time, whatever the gun is doing.
        if loadout.laser && b.pressed(prev, Buttons::LASER) {
            self.laser_on = !self.laser_on;
            ev.laser_toggled = true;
        }

        let was = self.cooldown;
        self.cooldown = self.cooldown.saturating_sub(1);
        // A pump-action works its pump `pump.delay_s` into the cycle (a whole number of ticks, so the host and the
        // shooter's prediction agree): once per shot, as the cycle's countdown passes that point.
        if let Some(mark) = pump_mark(spec, hz)
            && was > mark
            && self.cooldown <= mark
        {
            ev.pumped = true;
        }
        self.since_shot = self.since_shot.saturating_add(1);
        self.sway_tick = self.sway_tick.wrapping_add(1);
        // A beam's heat: a vent drains it to nothing over `vent_s`; otherwise it falls `cool_per_s` once the trigger
        // has been off `cool_delay_s`. Whatever the gun is doing (a reload, a swap away does not stop it cooling).
        if let Some(h) = spec.heat {
            if self.vent > 0 {
                let vent = secs_to_ticks(h.vent_s, hz).max(1);
                self.heat = self.heat.saturating_sub(HEAT_FULL.div_ceil(vent));
                self.vent -= 1;
                if self.vent == 0 {
                    self.heat = 0;
                    ev.vented = true;
                }
            } else if self.since_shot as f32 * dt >= h.cool_delay_s {
                let cool = (h.cool_per_s * f32::from(HEAT_FULL) * dt).round() as u16;
                self.heat = self.heat.saturating_sub(cool.max(1));
            }
        }
        if let Some(card) = &mut self.card {
            card.left = card.left.saturating_sub(1);
            if card.left == 0 && !b.held(Buttons::MAG_CHECK) {
                self.card = None;
            }
        }

        // Sprinting lowers the gun unless it is in use (firing, aiming, a mag check), still coming down from the
        // eye, or fired a moment ago; a mantle or an item in hand always does. It takes `sprint_to_fire_s` to bring
        // it back up, and the sprint goes on meanwhile.
        let up = gun_in_use(b, self.action)
            || env.raise
            || self.fire_queued
            || self.ads > 0.0
            || (self.since_shot as f32 * dt) < data.movement.speed.sprint_gun_hold_s;
        let lowered = (env.sprinting && !up) || env.mode == MoveMode::Mantle || env.hands_busy;
        if lowered {
            self.fire_queued = false;
            self.sprint_lock = secs_to_ticks(spec.sprint_to_fire_s * loadout.mods.sprint_to_fire, hz);
        } else {
            self.sprint_lock = self.sprint_lock.saturating_sub(1);
        }

        // Timed actions. A tube's shell-by-shell reload first (it reads and moves rounds).
        if let WeaponAction::Reloading { left, slot, kind: ReloadKind::Shell } = self.action {
            // The trigger stops it (a shell in: the shot goes off below, this tick, or as soon as the pump is done), as
            // does a mantle or an item in hand; a sprint does not.
            let pull = b.pressed(prev, Buttons::FIRE) && self.mag() > 0;
            let stop = pull || env.hands_busy || env.mode == MoveMode::Mantle;
            let tick = left.saturating_sub(1);
            if stop {
                self.action = WeaponAction::Ready;
                ev.reload_finished = true;
                self.fire_queued = pull;
            } else if tick > 0 {
                self.action = WeaponAction::Reloading { left: tick, kind: ReloadKind::Shell, slot };
            } else {
                let tube = self.loaded as usize;
                let from = Some(slot).filter(|p| self.slot_has_rounds(*p)).or_else(|| self.next_slot());
                if let Some(p) = from {
                    self.rounds[p as usize] -= 1;
                    self.rounds[tube] += 1;
                    ev.shell_loaded = true;
                }
                let full = self.rounds[tube] >= loadout.mag_capacity;
                let next = from.filter(|p| self.slot_has_rounds(*p)).or_else(|| self.next_slot());
                match next.filter(|_| !full) {
                    Some(pouch) => {
                        let shell = spec.tube.map_or(0.5, |t| t.shell_s) * loadout.mods.reload;
                        let left = secs_to_ticks(shell, hz).max(1);
                        self.action = WeaponAction::Reloading { left, kind: ReloadKind::Shell, slot: pouch };
                    }
                    None => {
                        self.action = WeaponAction::Ready;
                        ev.reload_finished = true;
                    }
                }
            }
        }
        match &mut self.action {
            WeaponAction::Ready => {}
            WeaponAction::Equipping { left } => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    self.action = WeaponAction::Ready;
                }
            }
            // The player's step swaps the guns when it is away (it holds the whole loadout).
            WeaponAction::Holstering { left, to } => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    ev.holstered = Some(*to);
                }
            }
            // Handled above.
            WeaponAction::Reloading { kind: ReloadKind::Shell, .. } => {}
            WeaponAction::Reloading { left, slot, .. } => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    if loadout.loose_rounds {
                        // Loose rounds: the gun's own magazine is topped up from them.
                        loose_reload(&mut self.rounds, self.loaded, *slot, loadout.mag_capacity);
                    } else {
                        // The old magazine goes back to its own slot, rounds and all.
                        self.loaded = *slot;
                    }
                    self.action = WeaponAction::Ready;
                    ev.reload_finished = true;
                }
            }
            WeaponAction::MagChecking { left } => {
                // Firing, aiming, a mantle or using an item cancels a mag check (a sprint does not).
                if b.held(Buttons::FIRE) || b.held(Buttons::ADS) || lowered {
                    self.action = WeaponAction::Ready;
                } else {
                    *left = left.saturating_sub(1);
                    if *left == 0 {
                        let est = MagEstimate::from_rounds(self.mag(), loadout.mag_capacity);
                        let left = secs_to_ticks(MAG_CARD_S, hz);
                        self.card = Some(MagCard { estimate: est, slot: self.loaded, left });
                        self.action = WeaponAction::Ready;
                        ev.mag_checked = Some(est);
                    }
                }
            }
        }

        // ADS: in every movement state but a mantle or an item in hand (and the jetpack, if the data says so).
        let can_ads =
            self.is_ready() && !lowered && !(env.mode == MoveMode::Jetpack && !data.movement.jetpack.ads_allowed);
        let mut ads_time = spec.ads_s * loadout.mods.ads_time;
        if env.broken_arms {
            ads_time *= data.combat.broken_arms.ads_time_mult;
        }
        let ads_rate = dt / ads_time.max(dt);
        let aiming = can_ads && b.held(Buttons::ADS);
        if aiming {
            self.ads = (self.ads + ads_rate).min(1.0);
            // Aim held brings the gun up no slower than the sight: an aimed shot never waits on the raise from the
            // sprint pose once the gun is aimed, whatever this build's ADS time.
            let to_aimed = ((ADS_AIMED - self.ads).max(0.0) / ads_rate - 1e-3).ceil().max(0.0) as u16;
            self.sprint_lock = self.sprint_lock.min(to_aimed);
        } else {
            self.ads = (self.ads - ads_rate).max(0.0);
        }

        // Bloom settles after a short delay.
        let sp = &spec.spread_deg;
        if self.since_shot as f32 * dt >= sp.bloom_decay_delay_s {
            self.bloom_deg = (self.bloom_deg - sp.bloom_decay_deg_per_s * dt).max(0.0);
        }
        // The recoil pattern rewinds during a pause; `burst` keeps the place of the last shot, and the next shot
        // continues from `pattern_pos` (see there).
        if !matches!(spec.recoil, RecoilSpec::Pattern(_)) {
            self.burst = 0;
        }

        if !self.is_ready() || env.hands_busy {
            self.fire_queued = false;
            return ev;
        }

        // Fire mode toggle.
        if b.pressed(prev, Buttons::FIRE_MODE) && spec.fire_modes.len() > 1 {
            let i = spec.fire_modes.iter().position(|m| *m == self.fire_mode).unwrap_or(0);
            self.fire_mode = spec.fire_modes[(i + 1) % spec.fire_modes.len()];
            ev.fire_mode_changed = true;
        }

        // A tube (the Bison): a tap of reload loads shells until the tube is full; a picked slot (reload radial) loads
        // from that pouch first. Nothing to do with a full tube or empty pouches.
        if let Some(tube) = spec.tube {
            let pouch = match input.reload_slot {
                0 if b.pressed(prev, Buttons::RELOAD) => self.next_slot(),
                0 => None,
                k => Some(k - 1).filter(|s| *s != self.loaded && self.slot_has_rounds(*s)),
            };
            if let Some(slot) = pouch.filter(|_| self.mag() < loadout.mag_capacity) {
                let s = (tube.open_s + tube.shell_s) * loadout.mods.reload;
                self.action =
                    WeaponAction::Reloading { left: secs_to_ticks(s, hz).max(1), kind: ReloadKind::Shell, slot };
                self.ads = 0.0;
                self.fire_queued = false;
                ev.reload_started = Some(ReloadKind::Shell);
                return ev;
            }
        }
        // Reload: a picked slot (reload radial) swaps to that magazine even from a full one; a tap of
        // reload takes the next slot in order, unless the magazine in the gun is full.
        let target = match input.reload_slot {
            _ if spec.tube.is_some() => None,
            0 if b.pressed(prev, Buttons::RELOAD) && self.mag() < loadout.mag_capacity => self.next_slot(),
            0 => None,
            k => Some(k - 1).filter(|s| *s != self.loaded && self.slot_has_rounds(*s)),
        };
        // Loose rounds: a full magazine takes nothing, so no reload (a radial pick included).
        let target = target.filter(|_| !loadout.loose_rounds || self.mag() < loadout.mag_capacity);
        if let Some(slot) = target {
            let kind = if self.mag() == 0 { ReloadKind::Empty } else { ReloadKind::Tactical };
            let s = match kind {
                ReloadKind::Tactical | ReloadKind::Shell => spec.reload_tactical_s,
                ReloadKind::Empty => spec.reload_empty_s,
            } * loadout.mods.reload;
            self.action = WeaponAction::Reloading { left: secs_to_ticks(s, hz).max(1), kind, slot };
            self.ads = 0.0;
            self.fire_queued = false;
            ev.reload_started = Some(kind);
            return ev;
        }
        if b.pressed(prev, Buttons::MAG_CHECK) && !lowered {
            self.action = WeaponAction::MagChecking { left: secs_to_ticks(spec.mag_check_s, hz).max(1) };
            self.fire_queued = false;
            ev.mag_check_started = true;
            return ev;
        }

        // Fire. A pull while the gun is still coming up from a sprint waits for it, but only when the raise is the
        // last thing in the way: a pull during a bolt cycle is dropped, as it is standing still. An empty gun clicks
        // on the pull itself (a tap is over long before the gun is up).
        let wants_fire = self.fire_queued
            || match self.fire_mode {
                FireMode::Auto => b.held(Buttons::FIRE),
                FireMode::Semi | FireMode::Bolt | FireMode::Pump => b.pressed(prev, Buttons::FIRE),
            };
        if wants_fire && !lowered && self.sprint_lock > 0 && self.cooldown <= self.sprint_lock {
            if self.mag() == 0 {
                ev.dry_fire |= b.pressed(prev, Buttons::FIRE);
            } else {
                self.fire_queued = true;
            }
        }
        if !wants_fire || self.cooldown > 0 || self.sprint_lock > 0 || lowered {
            return ev;
        }
        self.fire_queued = false;
        if self.mag() == 0 {
            if b.pressed(prev, Buttons::FIRE) {
                ev.dry_fire = true;
            }
            return ev;
        }
        // A venting beam does not fire: the trigger only buzzes (holding it through the vent fires as it ends).
        if self.venting() {
            ev.vent_blocked = b.pressed(prev, Buttons::FIRE);
            return ev;
        }
        let spread_deg = self.spread_deg(data, spec, loadout, env);
        *self.mag_mut() -= 1;
        self.cooldown = fire_interval_ticks(spec, hz, self.ads >= ADS_AIMED);
        self.burst = self.pattern_pos(spec, hz).saturating_add(1);
        self.since_shot = 0;
        self.shot_seq = self.shot_seq.wrapping_add(1);
        // The pulse heats the beam; the one that fills it overheats it (it still fires) and the vent starts.
        if let Some(h) = spec.heat {
            self.heat = (self.heat + HEAT_FULL.div_ceil(h.shots_to_overheat.max(1))).min(HEAT_FULL);
            if self.heat >= HEAT_FULL {
                self.vent = secs_to_ticks(h.vent_s, hz).max(1);
                ev.overheated = true;
            }
        }
        // Sustained fire blooms only while moving, by how much the player moves: standing still, the fixed pattern
        // is the whole story.
        let bloom_add = sp.bloom_per_shot_hip * move_level(spec, env);
        self.bloom_deg = (self.bloom_deg + bloom_add).min(sp.bloom_max_hip.max(self.bloom_deg));
        let (kick_pitch, kick_yaw) = self.recoil_kick(data, spec, loadout, env);
        let (sway_yaw_deg, sway_pitch_deg) = self.hip_sway_deg(spec, hz);
        ev.shot = Some(Shot {
            seq: self.shot_seq,
            ammo_slot: self.loaded,
            spread_deg,
            kick_pitch,
            kick_yaw,
            sway_yaw_deg,
            sway_pitch_deg,
            slot: self.slot,
        });
        ev
    }

    /// Where in its recoil pattern a shot fired now continues from: 0 = the next shot is bullet 1 (item 9c,
    /// DESIGN_DELTAS.md section 15). A pause rewinds the pattern gradually, not all or nothing:
    ///
    /// - Within the gun's aimed fire interval of the last shot nothing rewinds, so a held spray (or taps as fast as
    ///   one) follows the pattern exactly.
    /// - After that the pattern rewinds in proportion to the pause, reaching bullet 1 `reset_after_s` after the last
    ///   shot whatever the place: a pause of half the rewind takes the place about halfway back (rounded up, so
    ///   never further back than earned). Slow taps (`reset_after_s` or more apart) are therefore always bullet 1,
    ///   faster taps settle near the start, and a short pause mid-spray rewinds part of it.
    ///
    /// All in whole ticks and integers, so the predicting client and the host agree exactly. Kick guns have no
    /// pattern (always 0).
    pub fn pattern_pos(&self, spec: &WeaponSpec, tick_hz: u32) -> u16 {
        let RecoilSpec::Pattern(p) = &spec.recoil else {
            return 0;
        };
        let hold = u32::from(fire_interval_ticks(spec, tick_hz, true));
        let full = u32::from(secs_to_ticks(p.reset_after_s, tick_hz)).max(hold + 1);
        let window = full - hold;
        let idle = u32::from(self.since_shot).saturating_sub(hold);
        if idle >= window {
            return 0;
        }
        let b = u32::from(self.burst);
        (b * (window - idle)).div_ceil(window) as u16
    }

    /// The random spread cone (half-angle, degrees) a shot fired now gets: the bloom on top of the fixed recoil
    /// pattern (user direction 2026-10-08, DIRECTION_LOG 17).
    ///
    /// - Standing still ([`is_still`]: on the ground under `move_threshold_frac` of jog speed, any stance) it is 0,
    ///   hip or aimed, whatever bloom is left over: the shot goes exactly where the view points.
    /// - Moving, hip fire opens with speed and state ([`move_cone_deg`]: walk < jog < sprint, slide, air, zipline,
    ///   jetpack; the gun's hip attachments scale it) plus the sustained-fire bloom.
    /// - Aimed (from [`ADS_AIMED`] on) the same movement cone counts `ads_move_mult` and the bloom
    ///   `bloom_max_ads / bloom_max_hip`, so aimed shots stay accurate on the move (item 16). The spread blends from
    ///   hip to aimed as the gun comes up.
    /// - Crouched, both are `crouch_mult` tighter.
    ///
    /// Moving is never more accurate than standing still: every term is 0 or more, and the recoil pattern is never
    /// lighter on the move ([`Self::recoil_kick`]). This is also what the crosshair opens by, so it shows the plain
    /// cross for every gun at rest and opens by the real cone on the move.
    pub fn spread_deg(&self, data: &GameData, spec: &WeaponSpec, loadout: &WeaponLoadout, env: &WeaponEnv) -> f32 {
        let sp = &spec.spread_deg;
        let crouch = if env.crouched { sp.crouch_mult } else { 1.0 };
        let aimed = (self.ads / ADS_AIMED).clamp(0.0, 1.0);
        // A gun with a standing hip cone (`hip_still`, the Warden) is never exact from the hip.
        let still_hip = sp.hip_still.max(0.0);
        if is_still(spec, env) {
            return lerp(still_hip, 0.0, aimed) * crouch;
        }
        let cone = move_cone_deg(data, spec, env);
        let hip = still_hip + cone * loadout.hip_spread(self.laser_on) + self.bloom_deg;
        let ads = cone * sp.ads_move_mult + self.bloom_deg * aimed_bloom_frac(spec);
        lerp(hip, ads, aimed).max(0.0) * crouch
    }

    /// Where a hip shot leaves relative to the view (degrees, yaw right +, pitch up +): the gun's fixed figure-eight
    /// sway (`weapons.ron` `hip_sway`, only the Warden has one), driven by [`Self::sway_tick`], so it is the same on
    /// the host and in prediction and never random. Aiming takes it away (none from [`ADS_AIMED`] on). The
    /// crosshair is drawn here, so the player can read it and time the shot.
    pub fn hip_sway_deg(&self, spec: &WeaponSpec, tick_hz: u32) -> (f32, f32) {
        let Some(sw) = spec.hip_sway else { return (0.0, 0.0) };
        let hip = 1.0 - (self.ads / ADS_AIMED).clamp(0.0, 1.0);
        if hip <= 0.0 || sw.period_s <= 0.0 {
            return (0.0, 0.0);
        }
        let period_ticks = (sw.period_s * tick_hz as f32).round().max(1.0) as u32;
        let wt = (self.sway_tick % period_ticks) as f32 / period_ticks as f32 * std::f32::consts::TAU;
        (sw.amp_yaw_deg * wt.sin() * hip, sw.amp_pitch_deg * (2.0 * wt).sin() * hip)
    }

    /// The view kick of the shot just fired (degrees, pitch up +, yaw right +). Fixed, with no randomness: pattern
    /// guns follow their pattern (`recoil_patterns.ron`) by the shot's place in the burst, kick guns kick the same
    /// every shot. Aiming lightens it (`ads_mult`), and crouching does too, but only standing still, so a pattern
    /// on the move is never lighter than the one standing still.
    fn recoil_kick(&self, data: &GameData, spec: &WeaponSpec, loadout: &WeaponLoadout, env: &WeaponEnv) -> (f32, f32) {
        let arms = if env.broken_arms { data.combat.broken_arms.recoil_mult } else { 1.0 };
        match &spec.recoil {
            RecoilSpec::Pattern(p) => {
                let Some(pattern) = data.recoil_pattern(spec) else {
                    return (0.0, 0.0);
                };
                let (kp, ky) = pattern.kick(self.burst as u32);
                let mut m = lerp(p.hip_mult, p.ads_mult, self.ads) * arms;
                if env.crouched && is_still(spec, env) {
                    m *= p.crouch_mult;
                }
                (kp * m * loadout.mods.recoil_v, ky * m * loadout.mods.recoil_h)
            }
            RecoilSpec::Kick(k) => {
                (k.kick_pitch_deg * arms * loadout.mods.recoil_v, k.kick_yaw_deg * arms * loadout.mods.recoil_h)
            }
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Standing still for the gun: on the ground, under `move_threshold_frac` of jog speed, in any stance. No random
/// spread then, only the fixed recoil pattern.
pub fn is_still(spec: &WeaponSpec, env: &WeaponEnv) -> bool {
    env.mode == MoveMode::Ground && env.speed_frac < spec.spread_deg.move_threshold_frac
}

/// The hip-fire movement cone (degrees, before attachments, crouch and bloom): 0 at the still threshold, then
/// linear through `walk_hip` at walking speed, `move_full_hip` at jog speed and `sprint_hip` at sprint speed (and
/// faster), and never under the floor of the air, a slide, a zipline or the jetpack. Speeds are the movement
/// data's, as fractions of jog speed like [`WeaponEnv::speed_frac`]. 0 standing still.
pub fn move_cone_deg(data: &GameData, spec: &WeaponSpec, env: &WeaponEnv) -> f32 {
    if is_still(spec, env) {
        return 0.0;
    }
    let sp = &spec.spread_deg;
    let speed = &data.movement.speed;
    let curve = [
        (sp.move_threshold_frac, 0.0),
        (speed.walk / speed.jog, sp.walk_hip),
        (1.0, sp.move_full_hip),
        (speed.sprint / speed.jog, sp.sprint_hip),
    ];
    let s = env.speed_frac;
    let mut cone = sp.sprint_hip;
    for w in curve.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if s <= x1 {
            cone = lerp(y0, y1, ((s - x0) / (x1 - x0).max(1e-6)).clamp(0.0, 1.0));
            break;
        }
    }
    match env.mode {
        MoveMode::Air => cone.max(sp.air),
        MoveMode::Slide => cone.max(sp.slide),
        MoveMode::Zipline => cone.max(sp.zipline),
        MoveMode::Jetpack => cone.max(sp.jetpack),
        _ => cone,
    }
}

/// How much the player moves, for the sustained-fire bloom: 0 standing still, 1 at jog speed or faster, and off
/// the ground.
pub fn move_level(spec: &WeaponSpec, env: &WeaponEnv) -> f32 {
    if is_still(spec, env) {
        return 0.0;
    }
    if env.mode != MoveMode::Ground {
        return 1.0;
    }
    let th = spec.spread_deg.move_threshold_frac;
    ((env.speed_frac - th) / (1.0 - th).max(1e-6)).clamp(0.0, 1.0)
}

/// Aimed, the sustained-fire bloom (kept in hip degrees) counts this much: `bloom_max_ads / bloom_max_hip`.
fn aimed_bloom_frac(spec: &WeaponSpec) -> f32 {
    let sp = &spec.spread_deg;
    if sp.bloom_max_hip > 0.0 { sp.bloom_max_ads / sp.bloom_max_hip } else { 0.0 }
}

/// The direction a shot actually travels: the view direction, deflected inside the spread cone by a
/// deterministic random offset (same seed on client and host).
pub fn shot_direction(yaw: f32, pitch: f32, spread_deg: f32, seed: u64) -> Vec3 {
    let forward = view_dir(yaw, pitch);
    if spread_deg <= 0.0 {
        return forward;
    }
    let mut rng = SplitMix::new(seed);
    let r = spread_deg.to_radians() * rng.next_f32().sqrt();
    let theta = rng.next_f32() * std::f32::consts::TAU;
    let right = view_dir(yaw - std::f32::consts::FRAC_PI_2, 0.0);
    let up = right.cross(forward).normalize();
    let tan = r.tan();
    (forward + right * (theta.cos() * tan) + up * (theta.sin() * tan)).normalize()
}

/// Seed for a player's shot (player id and shot number).
pub fn shot_seed(player: u64, seq: u32) -> u64 {
    SplitMix::from_parts(&[player, seq as u64, 0x5348_4f54]).next_u64()
}

/// Where in a pump-action's cycle the pump is worked: the cooldown (ticks) left when it is, `pump.delay_s` after the
/// shot. None for other guns.
pub fn pump_mark(spec: &WeaponSpec, tick_hz: u32) -> Option<u16> {
    let p = spec.pump?;
    let cycle = fire_interval_ticks(spec, tick_hz, false);
    Some(cycle.saturating_sub(secs_to_ticks(p.delay_s, tick_hz).max(1)))
}

/// A shot's pellets: how many, and the cone they fly in (degrees, half-angle). The round may change the count (a slug
/// is one) and the muzzle the cone (the chokes). `None` for a gun that fires bullets.
pub fn pellet_pattern(data: &GameData, loadout: &WeaponLoadout, ammo_slot: u8) -> Option<(u8, f32)> {
    let p = loadout.spec(data).pellets?;
    let count = loadout.ammo(ammo_slot).pellets.unwrap_or(p.count).clamp(1, crate::data::MAX_PELLETS);
    Some((count, p.cone_deg * loadout.mods.cone))
}

/// The direction of pellet `i` of `count` (round 5, the shotgun): around the shot's own direction `base` (the view
/// with its spread), laid out from the shot's `seed`, so the shooter's client and the host place every pellet the same
/// way. Pellet 0 flies near the middle; the others share the ring out to `cone_deg` evenly by angle, each jittered
/// within its own sector and radius band, so a shot is a full, even pattern (no clumps, no holes) that still differs
/// from shot to shot. One pellet (a slug) flies straight along `base`.
pub fn pellet_dir(base: Vec3, cone_deg: f32, count: u8, seed: u64, i: u8) -> Vec3 {
    let base = base.normalize_or_zero();
    if count <= 1 || cone_deg <= 0.0 || base == Vec3::ZERO {
        return base;
    }
    let mut rng = SplitMix::from_parts(&[seed, i as u64, 0x5045_4c4c_4554]);
    let (r_frac, theta) = if i == 0 {
        (0.25 * rng.next_f32(), rng.next_f32() * std::f32::consts::TAU)
    } else {
        let ring = (count - 1) as f32;
        let sector = std::f32::consts::TAU / ring;
        // The ring's turn comes from the shot's seed, the same for every pellet of the shot.
        let turn = SplitMix::from_parts(&[seed, 0x5455_524e]).next_f32() * std::f32::consts::TAU;
        let theta = turn + sector * ((i - 1) as f32 + 0.15 + 0.7 * rng.next_f32());
        (0.55 + 0.45 * rng.next_f32(), theta)
    };
    let r = (cone_deg * r_frac).to_radians();
    let right = base.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let up = right.cross(base).normalize();
    let tan = r.tan();
    (base + right * (theta.cos() * tan) + up * (theta.sin() * tan)).normalize()
}

/// Every pellet's direction of a shot (see [`pellet_dir`]).
pub fn pellet_dirs(base: Vec3, cone_deg: f32, count: u8, seed: u64) -> Vec<Vec3> {
    (0..count.max(1)).map(|i| pellet_dir(base, cone_deg, count, seed, i)).collect()
}

/// Everything a shot sends flying, from its own direction `base` (the view with its spread) and its seed: one
/// direction for a bullet or a slug, every pellet's for a shotgun shot. The shooter's client, the host and a bot's
/// claim all use this.
pub fn shot_dirs(data: &GameData, loadout: &WeaponLoadout, ammo_slot: u8, base: Vec3, seed: u64) -> Vec<Vec3> {
    match pellet_pattern(data, loadout, ammo_slot) {
        Some((count, cone)) if count > 1 => pellet_dirs(base, cone, count, seed),
        _ => vec![base],
    }
}

pub fn is_sniper(spec: &WeaponSpec) -> bool {
    spec.cls == WeaponClass::BoltSniper
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    fn setup(weapon: &str) -> (GameData, WeaponLoadout, WeaponState) {
        let d = GameData::embedded();
        let l = WeaponLoadout::resolve(&d, weapon, &[AmmoChoice::STANDARD; 4], &[]).unwrap();
        let mut s = WeaponState::new(&d, &l);
        s.action = WeaponAction::Ready;
        (d, l, s)
    }

    fn still() -> WeaponEnv {
        WeaponEnv {
            mode: MoveMode::Ground,
            sprinting: false,
            crouched: false,
            speed_frac: 0.0,
            broken_arms: false,
            hands_busy: false,
            raise: false,
        }
    }

    fn input(bits: u16) -> InputFrame {
        InputFrame { movement: Vec2::ZERO, yaw: 0.0, pitch: 0.0, buttons: Buttons(bits), ..Default::default() }
    }

    fn pick(slot: u8) -> InputFrame {
        InputFrame { reload_slot: slot, ..input(0) }
    }

    /// `secs` in ticks of the data's rate. The tests count time in seconds, so they hold at 60 and at 120 Hz.
    fn ticks(d: &GameData, secs: f32) -> u16 {
        secs_to_ticks(secs, d.net.tick_hz)
    }

    fn run_reload(d: &GameData, l: &WeaponLoadout, s: &mut WeaponState) -> u16 {
        let mut done = 0;
        for t in 1..=ticks(d, 7.0) {
            if s.step(d, l, &input(0), &still()).reload_finished {
                done = t;
                break;
            }
        }
        done
    }

    #[test]
    fn fire_interval_from_rpm() {
        let d = GameData::embedded();
        assert_eq!(fire_interval_ticks(d.weapon("ar7_mako").unwrap(), 60, false), 5);
        assert_eq!(fire_interval_ticks(d.weapon("ar7_mako").unwrap(), 60, true), 6);
        assert_eq!(fire_interval_ticks(d.weapon("vk50_warden").unwrap(), 60, false), 75);
        assert_eq!(fire_interval_ticks(d.weapon("vk50_warden").unwrap(), 60, true), 75);
    }

    #[test]
    fn default_loadout_fills_categories() {
        let d = GameData::embedded();
        let l =
            WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD; 2], &["mag_45".into(), "optic_3x".into()])
                .unwrap();
        assert_eq!(l.ammo(0).label, "STD");
        assert_eq!(l.mags.len(), 2);
        assert_eq!(l.mag_capacity, 45);
        assert_eq!(l.zoom, 3.0);
        assert!(l.attachments.contains(&"mako_stock_standard".to_string()));
        assert!(!l.attachments.contains(&"mag_30".to_string()));
        // optics that do not fit are ignored
        let slug = AmmoChoice { kind: crate::data::AmmoKind::Slug, tier: 1 };
        let l = WeaponLoadout::resolve(&d, "ar7_mako", &[slug], &["optic_sniper".into()]).unwrap();
        assert_eq!(l.zoom, 1.25);
        // a variable optic starts at its default zoom (the sniper scope at 6x, the 1-3x at 1x)
        let warden = |optic: &str| WeaponLoadout::resolve(&d, "vk50_warden", &[], &[optic.into()]).unwrap().zoom;
        assert_eq!((warden("optic_sniper"), warden("optic_1_3x"), warden("optic_3x")), (6.0, 1.0, 3.0));
        assert_eq!(l.ammo(0).choice, AmmoChoice::STANDARD, "ammo the gun cannot load falls back to standard");
        let l = WeaponLoadout::resolve(&d, "ar7_mako", &[], &[]).unwrap();
        assert_eq!(l.mags.len(), 1, "a gun always has a magazine");
        let l = WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD; 9], &[]).unwrap();
        assert_eq!(l.mags.len(), MAX_MAGS);
        WeaponLoadout::default_for(&d);
    }

    #[test]
    fn auto_fire_rate_and_mag() {
        let (d, l, mut s) = setup("ar7_mako");
        let mut shots = 0;
        let mut first = None;
        for t in 0..300 {
            let ev = s.step(&d, &l, &input(Buttons::FIRE), &still());
            if ev.shot.is_some() {
                shots += 1;
                first.get_or_insert(t);
            }
        }
        assert_eq!(shots, 30, "one magazine, then dry");
        assert_eq!(s.mag(), 0);
        // 30 shots at 720 RPM (5 ticks at 60 Hz, 10 at 120) take 2.4 s after the first, inside the 300 ticks
        assert_eq!(first, Some(0));
    }

    #[test]
    fn semi_needs_trigger_release() {
        let (d, l, mut s) = setup("ar7_mako");
        s.fire_mode = FireMode::Semi;
        let shots = (0..ticks(&d, 1.0)).filter(|_| s.step(&d, &l, &input(Buttons::FIRE), &still()).shot.is_some());
        assert_eq!(shots.count(), 1);
    }

    #[test]
    fn tactical_reload_keeps_partial_mag() {
        let (d, l, mut s) = setup("ar7_mako");
        for _ in 0..ticks(&d, 0.83) {
            s.step(&d, &l, &input(Buttons::FIRE), &still());
        }
        let left = s.mag();
        assert!(left > 0 && left < 30);
        s.step(&d, &l, &input(0), &still());
        let ev = s.step(&d, &l, &input(Buttons::RELOAD), &still());
        assert_eq!(ev.reload_started, Some(ReloadKind::Tactical));
        assert_eq!(run_reload(&d, &l, &mut s), ticks(&d, 2.1));
        assert_eq!((s.loaded, s.mag()), (1, 30), "a tap takes the next slot");
        assert_eq!(s.rounds[0], left, "the partial magazine goes back to slot 1");
    }

    /// The reload maths with loose rounds (DESIGN_DELTAS 98): the magazine takes what it lacks, never more than the
    /// loose rounds hold, and nothing when full or with none left.
    #[test]
    fn a_loose_reload_tops_the_magazine_up_from_the_loose_rounds() {
        let mut r = vec![7, 100];
        assert_eq!(loose_reload(&mut r, 0, 1, 30), 23);
        assert_eq!(r, vec![30, 77], "topped up to the capacity");
        assert_eq!(loose_reload(&mut r, 0, 1, 30), 0, "full: nothing moves");
        let mut r = vec![0, 12];
        assert_eq!(loose_reload(&mut r, 0, 1, 30), 12);
        assert_eq!(r, vec![12, 0], "the last loose rounds: a part-filled magazine");
        assert_eq!(loose_reload(&mut r, 0, 1, 30), 0, "none left");
        let mut r = vec![5];
        assert_eq!(loose_reload(&mut r, 0, 1, 30), 0, "no loose slot");
        assert_eq!(loose_reload(&mut [5, 9], 1, 1, 30), 0, "not from itself");
    }

    /// A gun with loose rounds: a tap of reload (empty or tactical, in the gun's usual reload times) tops its own
    /// magazine up from the loose rounds and keeps it loaded; with no loose rounds there is no reload; firing empties
    /// the gun's own magazine; a radial pick is a tap.
    #[test]
    fn a_loose_rounds_gun_reloads_from_the_loose_rounds() {
        let d = GameData::embedded();
        let mut l = WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD; 2], &[]).unwrap();
        l.loose_rounds = true;
        let cap = l.mag_capacity;
        let mut s = WeaponState::new(&d, &l);
        assert_eq!(s.rounds, vec![cap, 0], "a fresh gun: its magazine full, the loose rounds unknown (none)");
        s.action = WeaponAction::Ready;
        s.rounds = vec![cap, 40];
        for _ in 0..ticks(&d, 0.83) {
            s.step(&d, &l, &input(Buttons::FIRE), &still());
        }
        let left = s.mag();
        assert!(left > 0 && left < cap && s.rounds[1] == 40, "firing empties the gun's own magazine");
        s.step(&d, &l, &input(0), &still());
        let ev = s.step(&d, &l, &input(Buttons::RELOAD), &still());
        assert_eq!(ev.reload_started, Some(ReloadKind::Tactical));
        assert_eq!(run_reload(&d, &l, &mut s), ticks(&d, d.weapon("ar7_mako").unwrap().reload_tactical_s));
        assert_eq!((s.loaded, s.mag(), s.rounds[1]), (0, cap, 40 - (cap - left)), "topped up, still slot 0");
        // Empty: the longer reload, then whatever is left.
        s.rounds = vec![0, 4];
        s.step(&d, &l, &input(0), &still());
        let ev = s.step(&d, &l, &input(Buttons::RELOAD), &still());
        assert_eq!(ev.reload_started, Some(ReloadKind::Empty));
        assert_eq!(run_reload(&d, &l, &mut s), ticks(&d, d.weapon("ar7_mako").unwrap().reload_empty_s));
        assert_eq!(s.rounds, vec![4, 0]);
        // No loose rounds: no reload (a tap and a radial pick alike).
        s.step(&d, &l, &input(0), &still());
        assert_eq!(s.step(&d, &l, &input(Buttons::RELOAD), &still()).reload_started, None);
        assert_eq!(s.step(&d, &l, &pick(2), &still()).reload_started, None);
        // A full gun: no reload, a tap or a radial pick of the loose slot.
        s.rounds = vec![cap, 50];
        s.step(&d, &l, &input(0), &still());
        assert_eq!(s.step(&d, &l, &input(Buttons::RELOAD), &still()).reload_started, None);
        s.step(&d, &l, &input(0), &still());
        assert_eq!(s.step(&d, &l, &pick(2), &still()).reload_started, None);
    }

    #[test]
    fn tap_reload_walks_the_slots_in_order_and_skips_spent_ones() {
        let (d, l, mut s) = setup("ar7_mako");
        s.rounds = vec![5, 0, 30, 30];
        s.step(&d, &l, &input(Buttons::RELOAD), &still());
        run_reload(&d, &l, &mut s);
        assert_eq!(s.loaded, 2, "slot 2 is spent, so slot 3");
        s.rounds[2] = 1;
        s.step(&d, &l, &input(Buttons::RELOAD), &still());
        run_reload(&d, &l, &mut s);
        s.step(&d, &l, &input(0), &still());
        assert_eq!(s.loaded, 3);
        s.rounds[3] = 0;
        let ev = s.step(&d, &l, &input(Buttons::RELOAD), &still());
        assert_eq!(ev.reload_started, Some(ReloadKind::Empty));
        run_reload(&d, &l, &mut s);
        assert_eq!((s.loaded, s.mag()), (0, 5), "wraps round to slot 1 and its partial magazine");
        // a full magazine ignores a tap
        s.rounds[0] = 30;
        s.step(&d, &l, &input(0), &still());
        assert_eq!(s.step(&d, &l, &input(Buttons::RELOAD), &still()).reload_started, None);
    }

    #[test]
    fn picking_a_slot_swaps_even_from_a_full_magazine() {
        let d = GameData::embedded();
        let ap = AmmoChoice { kind: crate::data::AmmoKind::ArmorPiercing, tier: 2 };
        let l = WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD, AmmoChoice::STANDARD, ap], &[]).unwrap();
        let mut s = WeaponState::new(&d, &l);
        s.action = WeaponAction::Ready;
        assert_eq!(s.step(&d, &l, &pick(1), &still()).reload_started, None, "already in the gun");
        assert_eq!(s.step(&d, &l, &pick(9), &still()).reload_started, None, "no such slot");
        assert_eq!(s.step(&d, &l, &pick(3), &still()).reload_started, Some(ReloadKind::Tactical));
        run_reload(&d, &l, &mut s);
        assert_eq!(s.loaded, 2);
        let shot = s.step(&d, &l, &input(Buttons::FIRE), &still()).shot.unwrap();
        assert_eq!(shot.ammo_slot, 2);
        assert_eq!(l.ammo(shot.ammo_slot).label, "AP II");
        assert_eq!(s.rounds, vec![30, 30, 29]);
        s.rounds[0] = 0;
        assert_eq!(s.step(&d, &l, &pick(1), &still()).reload_started, None, "a spent magazine");
    }

    #[test]
    fn mag_check_reports_estimate_only() {
        let (d, l, mut s) = setup("ar7_mako");
        s.rounds[0] = 14;
        s.step(&d, &l, &input(Buttons::MAG_CHECK), &still());
        let mut est = None;
        for _ in 0..ticks(&d, 1.17) {
            if let Some(e) = s.step(&d, &l, &input(0), &still()).mag_checked {
                est = Some(e);
            }
        }
        assert_eq!(est, Some(MagEstimate::AboutHalf));
        assert_eq!(s.card.map(|c| (c.estimate, c.slot)), Some((MagEstimate::AboutHalf, 0)));
    }

    #[test]
    fn mag_check_is_cancelled_by_fire() {
        let (d, l, mut s) = setup("ar7_mako");
        s.step(&d, &l, &input(Buttons::MAG_CHECK), &still());
        s.step(&d, &l, &input(Buttons::FIRE), &still());
        assert!(s.is_ready());
        assert!(s.card.is_none());
    }

    #[test]
    fn estimates() {
        assert_eq!(MagEstimate::from_rounds(0, 30), MagEstimate::Empty);
        assert_eq!(MagEstimate::from_rounds(3, 30), MagEstimate::AlmostEmpty);
        assert_eq!(MagEstimate::from_rounds(15, 30), MagEstimate::AboutHalf);
        assert_eq!(MagEstimate::from_rounds(29, 30), MagEstimate::NearlyFull);
        assert_eq!(MagEstimate::from_rounds(30, 30), MagEstimate::Full);
        assert_eq!(MagEstimate::from_rounds(1, 5), MagEstimate::LessThanHalf);
    }

    /// The exact count is an option: the estimate is the default everywhere (user direction 2026-10-09).
    #[test]
    fn the_estimate_is_the_default_mag_check() {
        assert_eq!(MagCheckMode::default(), MagCheckMode::Estimate);
        assert!(!MagCheckMode::default().is_exact());
        assert!(MagCheckMode::Exact.is_exact());
        assert_eq!(MagCheckMode::ALL.map(MagCheckMode::label), ["ESTIMATE", "EXACT"]);
    }

    /// The gun comes up `sprint_to_fire_s` after it was lowered, and the sprint itself no longer has to end: firing
    /// while sprinting waits for the gun, then shoots (user direction 2026-10-08).
    #[test]
    fn sprint_blocks_fire_until_gun_is_up() {
        let (d, l, mut s) = setup("ar7_mako");
        let wait = ticks(&d, l.spec(&d).sprint_to_fire_s * l.mods.sprint_to_fire) as i32;
        assert!(wait > 1);
        let mut sprint = still();
        sprint.sprinting = true;
        for (env, why) in [(still(), "the sprint ends"), (sprint, "still sprinting")] {
            for _ in 0..5 {
                assert!(s.step(&d, &l, &input(0), &sprint).shot.is_none());
            }
            assert!(s.lowered(), "a sprint lowers an idle gun");
            let second = ticks(&d, 1.0) as i32;
            let first = (1..second).find(|_| s.step(&d, &l, &input(Buttons::FIRE), &env).shot.is_some());
            assert_eq!(first, Some(wait), "{why}");
            assert!(!s.lowered());
            for _ in 0..ticks(&d, d.movement.speed.sprint_gun_hold_s) + 1 {
                s.step(&d, &l, &input(0), &sprint);
            }
        }
    }

    /// A one-tick trigger pull on the run is not lost: the gun comes up and the shot goes off when it is up, for
    /// every fire mode. A reload in between drops it.
    #[test]
    fn a_tap_on_the_run_fires_once_the_gun_is_up() {
        for (gun, mode) in [("ar7_mako", FireMode::Semi), ("ar7_mako", FireMode::Auto), ("vk50_warden", FireMode::Bolt)]
        {
            let (d, l, mut s) = setup(gun);
            s.fire_mode = mode;
            let mut sprint = still();
            sprint.sprinting = true;
            s.step(&d, &l, &input(0), &sprint);
            let wait = ticks(&d, l.spec(&d).sprint_to_fire_s * l.mods.sprint_to_fire) as usize;
            assert!(s.step(&d, &l, &input(Buttons::FIRE), &sprint).shot.is_none());
            let second = ticks(&d, 1.0) as usize;
            let shots: Vec<usize> = (1..second).filter(|_| s.step(&d, &l, &input(0), &sprint).shot.is_some()).collect();
            // the pull's own tick counts: the shot goes off `sprint_to_fire_s` after it
            assert_eq!(shots, vec![wait - 1], "{gun} {mode:?}: one shot, when the gun is up");
        }
        let (d, l, mut s) = setup("ar7_mako");
        s.rounds[0] = 10;
        let mut sprint = still();
        sprint.sprinting = true;
        s.step(&d, &l, &input(0), &sprint);
        s.step(&d, &l, &input(Buttons::FIRE), &sprint);
        assert!(s.fire_queued);
        assert!(s.step(&d, &l, &input(Buttons::RELOAD), &sprint).reload_started.is_some());
        assert!(!s.fire_queued, "a reload drops the queued shot");
    }

    /// Semi-auto taps on the run keep the gun up between shots; it goes down once it has been idle a while.
    #[test]
    fn the_gun_stays_up_between_taps_on_the_run() {
        let (d, l, mut s) = setup("ar7_mako");
        s.fire_mode = FireMode::Semi;
        let mut sprint = still();
        sprint.sprinting = true;
        let hold = ticks(&d, d.movement.speed.sprint_gun_hold_s) as usize;
        let mut shots = vec![];
        let every = ticks(&d, 0.25) as usize;
        for t in 0..ticks(&d, 2.0) as usize {
            // a tap every 0.25 s (4 per second)
            let bits = if t % every == 0 { Buttons::FIRE } else { 0 };
            if s.step(&d, &l, &input(bits), &sprint).shot.is_some() {
                shots.push(t);
            }
        }
        assert_eq!(shots.len(), 8, "every tap fires: {shots:?}");
        assert!(!s.lowered());
        for _ in 0..hold {
            s.step(&d, &l, &input(0), &sprint);
        }
        assert!(s.lowered(), "idle on the run: down again");
    }

    #[test]
    fn aiming_and_mag_checks_work_while_sprinting() {
        let (d, l, mut s) = setup("ar7_mako");
        let mut sprint = still();
        sprint.sprinting = true;
        s.step(&d, &l, &input(0), &sprint);
        // Aiming in (ads_s) can be quicker than bringing the gun up from the sprint pose (sprint_to_fire_s):
        // hold until both are done.
        let spec = l.spec(&d);
        for _ in 0..=ticks(&d, spec.ads_s.max(spec.sprint_to_fire_s * l.mods.sprint_to_fire)) {
            s.step(&d, &l, &input(Buttons::ADS), &sprint);
        }
        assert_eq!(s.ads, 1.0, "the gun comes up to the eye on the run");
        assert!(!s.lowered(), "and it is up");
        s.step(&d, &l, &input(0), &sprint);
        assert!(s.ads < 1.0 && !s.lowered(), "aim let go: the gun comes down from the eye first");
        // a tap of mag check while sprinting runs to the end
        for _ in 0..ticks(&d, 0.5) {
            s.step(&d, &l, &input(0), &sprint);
        }
        s.step(&d, &l, &input(Buttons::MAG_CHECK), &sprint);
        assert!(matches!(s.action, WeaponAction::MagChecking { .. }));
        let checked = (0..ticks(&d, 2.0)).any(|_| s.step(&d, &l, &input(0), &sprint).mag_checked.is_some());
        assert!(checked, "a sprint does not cancel the mag check");
    }

    #[test]
    fn a_mantle_or_an_item_still_lowers_the_gun() {
        let (d, l, mut s) = setup("ar7_mako");
        let mut env = still();
        env.mode = MoveMode::Mantle;
        for _ in 0..30 {
            assert!(s.step(&d, &l, &input(Buttons::FIRE | Buttons::ADS), &env).shot.is_none());
        }
        assert_eq!(s.ads, 0.0);
        let mut env = still();
        env.hands_busy = true;
        assert!(s.step(&d, &l, &input(Buttons::FIRE), &env).shot.is_none());
    }

    #[test]
    fn the_jetpack_allows_aiming() {
        let (d, l, mut s) = setup("vk50_warden");
        assert!(d.movement.jetpack.ads_allowed);
        let mut env = still();
        env.mode = MoveMode::Jetpack;
        for _ in 0..60 {
            s.step(&d, &l, &input(Buttons::ADS), &env);
        }
        assert_eq!(s.ads, 1.0);
    }

    /// The Mako's hip cone: none standing still, then 1.2 deg walking, 2.6 jogging, 3.0 sprinting and 4.0 in the air
    /// (playtest round 2: no randomness standing still, Apex-style bloom on the move).
    #[test]
    fn spread_grows_with_movement_and_air() {
        let (d, l, s) = setup("ar7_mako");
        let spec = l.spec(&d);
        let speed = &d.movement.speed;
        let at =
            |speed_frac: f32, mode: MoveMode| s.spread_deg(&d, spec, &l, &WeaponEnv { speed_frac, mode, ..still() });
        assert_eq!(at(0.0, MoveMode::Ground), 0.0);
        assert_eq!(at(0.09, MoveMode::Ground), 0.0, "drifting under the threshold is standing still");
        assert!((at(speed.walk / speed.jog, MoveMode::Ground) - 1.2).abs() < 1e-5);
        assert!((at(1.0, MoveMode::Ground) - 2.6).abs() < 1e-5);
        assert!((at(speed.sprint / speed.jog, MoveMode::Ground) - 3.0).abs() < 1e-5);
        assert!((at(3.0, MoveMode::Ground) - 3.0).abs() < 1e-5, "no more past a sprint");
        assert!((at(0.0, MoveMode::Air) - 4.0).abs() < 1e-5, "in the air, even hanging still at the apex");
    }

    /// Aimed and standing still, the first shot goes exactly where the view points; on the move, aimed spread is a
    /// small fraction of the hip cone.
    #[test]
    fn ads_tightens_spread() {
        let (d, l, mut s) = setup("ar7_mako");
        for _ in 0..30 {
            s.step(&d, &l, &input(Buttons::ADS), &still());
        }
        assert_eq!(s.ads, 1.0);
        let spec = l.spec(&d);
        assert_eq!(s.spread_deg(&d, spec, &l, &still()), 0.0);
        let shot = s.step(&d, &l, &input(Buttons::ADS | Buttons::FIRE), &still()).shot.unwrap();
        assert_eq!(shot.spread_deg, 0.0, "the first aimed shot standing still is exact");
        assert_eq!(shot_direction(0.3, -0.1, shot.spread_deg, shot_seed(4, shot.seq)), view_dir(0.3, -0.1));
        let jog = WeaponEnv { speed_frac: 1.0, ..still() };
        s.bloom_deg = 0.0;
        assert!((s.spread_deg(&d, spec, &l, &jog) - 2.6 * spec.spread_deg.ads_move_mult).abs() < 1e-5);
    }

    #[test]
    fn recoil_follows_pattern() {
        let (d, l, mut s) = setup("ar7_mako");
        let mut kicks = vec![];
        while kicks.len() < 16 {
            if let Some(shot) = s.step(&d, &l, &input(Buttons::FIRE), &still()).shot {
                kicks.push((shot.kick_pitch, shot.kick_yaw));
            }
        }
        assert_eq!(kicks[0], (0.95, 0.0));
        assert_eq!(kicks[1], (1.05, 0.0));
        assert_eq!(kicks[13], (0.8, 0.0), "the stem: rounds 1-15 straight up");
        assert_eq!(kicks[14], (0.45, 0.48), "the T's bar starts after round 15");
    }

    /// Tap the trigger `taps` times, `gap` ticks apart (one tick of fire, then nothing), standing still, hip or fully
    /// aimed. Returns the pattern place (bullet number) of every shot.
    fn tap_places(weapon: &str, gap: u16, taps: usize, aimed: bool) -> Vec<u16> {
        let (d, l, mut s) = setup(weapon);
        let ads = if aimed {
            s.ads = 1.0;
            Buttons::ADS
        } else {
            0
        };
        let mut places = vec![];
        for _ in 0..taps {
            let shot = s.step(&d, &l, &input(Buttons::FIRE | ads), &still()).shot;
            assert!(shot.is_some(), "{weapon}: a tap {gap} ticks apart fires");
            places.push(s.burst);
            for _ in 1..gap {
                assert!(s.step(&d, &l, &input(ads), &still()).shot.is_none());
            }
        }
        places
    }

    /// The gun's full rewind and its hold (the aimed fire interval), in ticks.
    fn rewind_ticks(d: &GameData, weapon: &str) -> (u16, u16) {
        let spec = d.weapon(weapon).unwrap();
        let RecoilSpec::Pattern(p) = &spec.recoil else { panic!("{weapon} has a pattern") };
        let hz = d.net.tick_hz;
        (secs_to_ticks(p.reset_after_s, hz), fire_interval_ticks(spec, hz, true))
    }

    /// Item 9c: a pause rewinds the pattern by the time since the last shot, not all or nothing. Nothing rewinds
    /// within the aimed fire interval, then the place falls steadily to 0 (bullet 1 next) at `reset_after_s`.
    #[test]
    fn the_pattern_rewinds_by_elapsed_time() {
        for weapon in ["ar7_mako", "sk9_skink"] {
            let (d, _, mut s) = setup(weapon);
            let spec = d.weapon(weapon).unwrap();
            let hz = d.net.tick_hz;
            let (full, hold) = rewind_ticks(&d, weapon);
            s.burst = 15;
            let mut last = u16::MAX;
            for t in 0..=full + 5 {
                s.since_shot = t;
                let pos = s.pattern_pos(spec, hz);
                assert!(pos <= last, "{weapon}: never winds forward ({t} ticks)");
                if t <= hold {
                    assert_eq!(pos, 15, "{weapon}: no rewind within the aimed fire interval ({t} ticks)");
                }
                if t >= full {
                    assert_eq!(pos, 0, "{weapon}: back at bullet 1 after reset_after_s ({t} ticks)");
                }
                last = pos;
            }
            // Halfway through the rewind, about halfway back (rounded up: never further back than earned).
            s.since_shot = hold + (full - hold) / 2;
            let pos = s.pattern_pos(spec, hz);
            assert!((7..=10).contains(&pos), "{weapon}: halfway: {pos}");
        }
        // The pinned Mako numbers: it rewinds after 0.1 s (6 ticks) and is at bullet 1 again after 0.25 s (15 ticks).
        let (d, _, mut s) = setup("ar7_mako");
        let spec = d.weapon("ar7_mako").unwrap();
        s.burst = 15;
        let places: Vec<u16> = [6, 7, 9, 12, 14, 15]
            .iter()
            .map(|t| {
                s.since_shot = *t;
                s.pattern_pos(spec, 60)
            })
            .collect();
        assert_eq!(places, [15, 14, 10, 5, 2, 0]);
        // A kick gun has no pattern to rewind.
        let (d, _, s) = setup("vk50_warden");
        assert_eq!(s.pattern_pos(d.weapon("vk50_warden").unwrap(), 60), 0);
    }

    /// Item 9c: taps `reset_after_s` or more apart always fire bullet 1.
    #[test]
    fn slow_taps_are_always_bullet_1() {
        let d = GameData::embedded();
        for weapon in ["ar7_mako", "sk9_skink"] {
            let (full, _) = rewind_ticks(&d, weapon);
            for gap in [full, full + 1, full + 7, 60] {
                for aimed in [false, true] {
                    assert!(tap_places(weapon, gap, 12, aimed).iter().all(|b| *b == 1), "{weapon} {gap} {aimed}");
                }
            }
        }
        // The Warden's bolt is slower than any rewind anyway.
        let bolt = d.weapon("vk50_warden").unwrap().bolt_cycle_s.unwrap();
        assert!(["ar7_mako", "sk9_skink"].iter().all(|w| rewind_ticks(&d, w).0 < secs_to_ticks(bolt, 60)));
    }

    /// Item 9c: tapping never gets further into the pattern than a held spray of as many shots, and taps a little
    /// slower than the fire rate settle near the start instead of climbing the whole pattern.
    #[test]
    fn fast_taps_never_get_further_than_a_held_spray() {
        let d = GameData::embedded();
        for weapon in ["ar7_mako", "sk9_skink"] {
            let spec = d.weapon(weapon).unwrap();
            let (full, hold) = rewind_ticks(&d, weapon);
            for aimed in [false, true] {
                let fastest = fire_interval_ticks(spec, d.net.tick_hz, aimed);
                for gap in fastest..full {
                    let places = tap_places(weapon, gap, 30, aimed);
                    for (k, b) in places.iter().enumerate() {
                        assert!(*b as usize <= k + 1, "{weapon} gap {gap}: tap {} at bullet {b}", k + 1);
                    }
                    if gap <= hold {
                        // As fast as the aimed fire rate: exactly the spray.
                        assert_eq!(places, (1..=30).collect::<Vec<u16>>(), "{weapon} gap {gap}");
                    } else {
                        // Any slower and the place settles: it stops climbing.
                        assert_eq!(places[28], places[29], "{weapon} gap {gap}: {places:?}");
                    }
                    // Halfway into the rewind or slower: never past the first two bullets.
                    if gap > hold && 2 * (gap - hold) >= full - hold {
                        assert!(places.iter().all(|b| *b <= 2), "{weapon} gap {gap}: {places:?}");
                    }
                }
            }
        }
        // The Mako settles at bullet 3 tapping 0.15 s apart and at bullet 2 at 0.2 s.
        assert_eq!(tap_places("ar7_mako", ticks(&d, 0.15), 10, true).last(), Some(&3));
        assert_eq!(tap_places("ar7_mako", ticks(&d, 0.2), 10, true).last(), Some(&2));
    }

    /// Item 9c: a pause mid-spray rewinds part of the pattern, not all or nothing.
    #[test]
    fn a_pause_mid_spray_rewinds_part_of_the_pattern() {
        let (d, l, mut s) = setup("ar7_mako");
        let mut fired = 0;
        while fired < 15 {
            fired += s.step(&d, &l, &input(Buttons::FIRE), &still()).shot.is_some() as usize;
        }
        assert_eq!(s.burst, 15);
        // 0.15 s after the 15th shot: a third of the way into the rewind.
        for _ in 1..ticks(&d, 0.15) {
            s.step(&d, &l, &input(0), &still());
        }
        assert!(s.step(&d, &l, &input(Buttons::FIRE), &still()).shot.is_some());
        assert_eq!(s.burst, 11, "continues at bullet 11, not 16 and not 1");
    }

    /// Item 9c: the rewind is a pure function of the weapon state, so the predicting client and the host (or a
    /// rollback replay from a restored copy) land on the same bullet from the same inputs.
    #[test]
    fn the_rewind_is_deterministic() {
        let (d, l, s0) = setup("ar7_mako");
        // A messy trigger: bursts, pauses and taps, hip and aimed (written in 60 Hz steps, each held for as many
        // ticks as one lasts at the data's rate).
        let per = d.net.tick_hz / 60;
        let script: Vec<u16> = (0..400 * per)
            .map(|t| {
                let t = t / per;
                let fire = (t % 37 < 11) || (t % 53 == 0) || (t / 90 == 2 && t % 9 == 0);
                let ads = t / 120 % 2 == 1;
                (fire as u16 * Buttons::FIRE) | (ads as u16 * Buttons::ADS)
            })
            .collect();
        let run = |mut s: WeaponState, from: usize| {
            let mut out = vec![];
            for bits in &script[from..] {
                let shot = s.step(&d, &l, &input(*bits), &still()).shot;
                out.push((shot.map(|x| (x.seq, x.kick_pitch.to_bits(), x.kick_yaw.to_bits())), s.burst));
            }
            (out, s)
        };
        let (a, sa) = run(s0.clone(), 0);
        let (b, sb) = run(s0.clone(), 0);
        assert_eq!(a, b);
        assert_eq!(sa, sb);
        // The whole magazine goes, and some shot lands mid-rewind (neither the next bullet nor bullet 1).
        let places: Vec<u16> = a.iter().filter(|(x, _)| x.is_some()).map(|(_, b)| *b).collect();
        assert_eq!(places.len(), 30);
        assert!(places.windows(2).any(|w| w[1] > 1 && w[1] <= w[0]), "{places:?}");
        // A copy taken mid-run (as a rollback restores one) continues exactly like the original.
        let mut s = s0;
        let mid = 200 * per as usize;
        for bits in &script[..mid] {
            s.step(&d, &l, &input(*bits), &still());
        }
        let restored: WeaponState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        let (tail, end) = run(restored, mid);
        assert_eq!(tail, a[mid..].to_vec());
        assert_eq!(end, sa);
    }

    /// Fire `shots` rounds from a standstill (hip, or fully aimed) and add up the view kick (pitch, yaw).
    fn spray_kick(weapon: &str, shots: usize, aimed: bool) -> (f32, f32) {
        let (d, l, mut s) = setup(weapon);
        let bits = if aimed {
            s.ads = 1.0;
            Buttons::FIRE | Buttons::ADS
        } else {
            Buttons::FIRE
        };
        let (mut kick, mut n) = ((0.0, 0.0), 0);
        for _ in 0..600 {
            if n == shots {
                break;
            }
            if let Some(shot) = s.step(&d, &l, &input(bits), &still()).shot {
                kick.0 += shot.kick_pitch;
                kick.1 += shot.kick_yaw;
                n += 1;
            }
        }
        assert_eq!(n, shots, "{weapon}");
        kick
    }

    /// Playtest round 1, "the recoil is way too low on the AR": the Mako's climb after 10 rounds is about twice the
    /// design's (4.37 deg). Round 3 made the pattern a T (DESIGN_DELTAS.md section 15) and the user tuned it: a
    /// 15-round stem, about 70 % more climb and a 60 % wider bar. After 10 rounds it has climbed 11.9 deg straight
    /// up; after 20 it has climbed 16.9 deg and swung 4.16 deg right into the bar. Aimed, every kick is x0.7.
    #[test]
    fn the_mako_climb_is_pinned() {
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        for (shots, hip) in [(10, (11.9, 0.0)), (20, (16.9, 4.16))] {
            let got = spray_kick("ar7_mako", shots, false);
            assert!(near(got, hip), "hip {shots}: {got:?}");
            let got = spray_kick("ar7_mako", shots, true);
            assert!(near(got, (hip.0 * 0.7, hip.1 * 0.7)), "aimed {shots}: {got:?}");
        }
        // The Skink's first second (20 rounds at 1200 rpm): the round-2 Mako column x0.6, unchanged.
        let got = spray_kick("sk9_skink", 20, false);
        assert!(near(got, (7.584, -0.222)), "skink: {got:?}");
    }

    /// Round 5, DIRECTION_LOG 17: standing still the new guns' patterns are fixed. The DM-4 Heron kicks hard and
    /// nearly straight up on every shot (1.6-1.9 deg, a small fixed nudge that alternates sides), the same at every
    /// tap rate up to its 300 rpm cap; the HX-9 Hornet climbs gently (under 80 % of the Skink's first second) and
    /// stays within 0.3 deg of its column.
    #[test]
    fn the_dmr_and_smg_patterns_are_fixed_standing() {
        let d = GameData::embedded();
        // The Heron: semi-automatic, a fresh pull per shot (fire held and let go every other tick).
        let heron_taps = |gap: u16| {
            let (d, l, mut s) = setup("dm4_heron");
            assert_eq!(s.fire_mode, FireMode::Semi);
            let mut kicks = vec![];
            for t in 0..ticks(&d, 6.0) {
                let bits = if t % gap == 0 { Buttons::FIRE } else { 0 };
                if let Some(shot) = s.step(&d, &l, &input(bits), &still()).shot {
                    kicks.push((shot.kick_pitch, shot.kick_yaw));
                }
            }
            kicks
        };
        let cap = fire_interval_ticks(d.weapon("dm4_heron").unwrap(), d.net.tick_hz, false);
        assert!((cap as f32 / d.net.tick_hz as f32 - 0.2).abs() < 1e-6, "300 rpm at most");
        let fast = heron_taps(2);
        assert_eq!(fast.len(), 10, "a 10-round magazine");
        assert_eq!(fast, heron_taps(2), "the same every time");
        for (n, (p, y)) in fast.iter().enumerate() {
            assert!((1.6..=1.9).contains(p) && y.abs() <= 0.25, "shot {}: ({p}, {y})", n + 1);
        }
        assert!(fast.windows(2).all(|w| w[0].1.signum() != w[1].1.signum()), "the nudge alternates: {fast:?}");
        let drift: f32 = fast.iter().map(|k| k.1).sum();
        assert!(drift.abs() < 0.3, "nearly straight up: {drift}");
        // Slow taps (more than reset_after_s apart) are always the first kick.
        let slow = heron_taps(ticks(&d, 0.5));
        assert!(slow.iter().all(|k| *k == fast[0]), "{slow:?}");
        // The Hornet: low recoil, fixed.
        let (hp, hy) = spray_kick("hx9_hornet", 20, false);
        let (sp, _) = spray_kick("sk9_skink", 20, false);
        assert!(hp < 0.8 * sp && hp > 4.0, "the Hornet climbs {hp} deg in a second (the Skink {sp})");
        assert!(hy.abs() < 0.3, "{hy}");
        let pattern = &d.recoil_patterns["hornet_recoil_pattern"];
        let mut yaw = 0.0_f32;
        for shot in 1..60 {
            yaw += pattern.kick(shot).1;
            assert!(yaw.abs() <= 0.3, "shot {shot}: {yaw} deg off the column");
        }
        let hornet = |aimed| {
            let (d, l, mut s) = setup("hx9_hornet");
            let shots = spray(&d, &l, &mut s, &still(), aimed, 30);
            assert!(shots.iter().all(|x| x.spread_deg == 0.0), "exact standing still");
            shots.iter().map(|x| (x.kick_pitch, x.kick_yaw)).collect::<Vec<_>>()
        };
        for aimed in [false, true] {
            assert_eq!(hornet(aimed), hornet(aimed), "aimed {aimed}: a standing spray is the same every time");
        }
    }

    /// Every kick of a standing Mako spray (pitch, yaw), fully aimed or from the hip, with `parts` fitted.
    fn mako_spray(parts: &[&str], aimed: bool) -> Vec<(f32, f32)> {
        let d = GameData::embedded();
        let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        let l = WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD; 4], &parts).unwrap();
        let mut s = WeaponState::new(&d, &l);
        s.action = WeaponAction::Ready;
        spray(&d, &l, &mut s, &still(), aimed, l.mag_capacity as usize)
            .iter()
            .map(|s| (s.kick_pitch, s.kick_yaw))
            .collect()
    }

    /// Playtest round 3 (DIRECTION_LOG 18): with the standard stock and no grip the Mako sprays the plain T from
    /// its pattern, the same every time, for every magazine. Attachments change its size per axis, never its shape:
    /// a stock scales every round's climb by its `recoil_v` and leaves the sweep alone, a front grip scales every
    /// round's sweep by its `recoil_h` and leaves the climb alone, and the two stack.
    #[test]
    fn mako_attachments_scale_the_t_per_axis() {
        let d = GameData::embedded();
        let pattern = &d.recoil_patterns["mako_recoil_pattern"];
        let RecoilSpec::Pattern(p) = &d.weapon("ar7_mako").unwrap().recoil else { panic!("the Mako has a pattern") };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        for mag in ["mag_30", "mag_45", "mag_drum60"] {
            for aimed in [false, true] {
                let plain = mako_spray(&[mag], aimed);
                assert_eq!(
                    plain,
                    mako_spray(&[mag, "mako_stock_standard"], aimed),
                    "{mag}: the standard stock is plain"
                );
                assert_eq!(plain, mako_spray(&[mag], aimed), "{mag}: deterministic");
                let m = if aimed { p.ads_mult } else { p.hip_mult };
                for (n, k) in plain.iter().enumerate() {
                    let (kp, ky) = pattern.kick(n as u32 + 1);
                    assert!(near(k.0, kp * m) && near(k.1, ky * m), "{mag} aimed {aimed} round {}: {k:?}", n + 1);
                }
                for parts in [
                    &["mako_stock_precision"][..],
                    &["mako_stock_light"],
                    &["stock_tube_t3"],
                    &["grip_t3"],
                    &["grip_t2"],
                    &["grip_t1"],
                    &["comp_556_t3"],
                    &["mako_stock_precision", "grip_t3"],
                    &["stock_tube_t3", "grip_t3", "comp_556_t3"],
                ] {
                    let (v, h) = parts
                        .iter()
                        .map(|id| d.attachment(id).unwrap())
                        .fold((1.0, 1.0), |(v, h), a| (v * a.recoil_v.unwrap_or(1.0), h * a.recoil_h.unwrap_or(1.0)));
                    assert!(v < 1.0 || h < 1.0, "{parts:?} lowers some recoil");
                    let mut with: Vec<&str> = parts.to_vec();
                    with.push(mag);
                    for (n, (k, b)) in mako_spray(&with, aimed).iter().zip(&plain).enumerate() {
                        assert!(
                            near(k.0, b.0 * v) && near(k.1, b.1 * h),
                            "{parts:?} {mag} round {}: {k:?} vs {b:?}",
                            n + 1
                        );
                    }
                }
            }
        }
    }

    /// Round 5: a full T3 Mako (T3 tube stock, T3 rail grip, T3 compensator) is near a laser at mid range. Aimed,
    /// its 30-round spray climbs and sweeps 35-45 % as far as the plain gun's; the sideways wander never leaves a
    /// body's width (torso and arms, about 0.31 m either side) at 15 m, so only the climb needs a pull, where the plain
    /// gun's sweep carries it off. Standing still it is the same every time (no randomness).
    #[test]
    fn a_full_t3_mako_is_near_a_laser_at_mid_range() {
        let walk = |kicks: &[(f32, f32)]| {
            let (mut pitch, mut yaw, mut wander) = (0.0_f32, 0.0_f32, 0.0_f32);
            for (p, y) in kicks.iter().take(29) {
                pitch += p;
                yaw += y;
                wander = wander.max(yaw.abs());
            }
            (pitch, wander)
        };
        let plain = mako_spray(&["mag_30"], true);
        let full = ["mag_30", "stock_tube_t3", "grip_t3", "comp_556_t3"];
        let t3 = mako_spray(&full, true);
        assert_eq!(t3, mako_spray(&full, true), "the same spray every time");
        let ((p0, w0), (p3, w3)) = (walk(&plain), walk(&t3));
        assert!((0.35..=0.45).contains(&(p3 / p0)), "climb {p0} -> {p3}");
        assert!((0.35..=0.45).contains(&(w3 / w0)), "sweep {w0} -> {w3}");
        // A body's half-width: the torso and arm boxes' outer edge (hitboxes.ron).
        let d = GameData::embedded();
        let half = d.hitboxes.boxes.iter().filter(|b| b.zone != crate::Zone::Legs).map(|b| b.center.0.abs() + b.half.0);
        let body = (half.fold(0.0_f32, f32::max) / 15.0).atan().to_degrees();
        assert!(w3 < body && w0 > body, "sideways at 15 m: plain {w0} deg, T3 {w3} deg, a body {body} deg");
        assert!(p3 < 5.0, "the whole climb of a 30-round magazine is under 5 deg: {p3}");
    }

    /// Item B, recoil penalties: the laser widens every round of the Mako's sweep by its `recoil_h` and leaves the
    /// climb alone; on top of a grip the two multiply. The thermal optic raises the Warden's kick by its `recoil_v`.
    #[test]
    fn the_laser_and_the_thermal_add_recoil() {
        let d = GameData::embedded();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let h = d.attachment("laser").and_then(|a| a.recoil_h).unwrap();
        assert!(h > 1.0);
        for aimed in [false, true] {
            let plain = mako_spray(&["mag_30"], aimed);
            let lit = mako_spray(&["mag_30", "laser"], aimed);
            assert_eq!(plain.len(), lit.len());
            for (n, (k, b)) in lit.iter().zip(&plain).enumerate() {
                assert!(near(k.0, b.0) && near(k.1, b.1 * h), "round {}: {k:?} vs {b:?}", n + 1);
            }
            let grip = d.attachment("grip_t2").and_then(|a| a.recoil_h).unwrap();
            let both = mako_spray(&["mag_30", "laser", "grip_t2"], aimed);
            assert!(both.iter().zip(&plain).all(|(k, b)| near(k.1, b.1 * h * grip)), "they stack");
        }
        let first_kick = |parts: &[&str]| {
            let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
            let l = WeaponLoadout::resolve(&d, "vk50_warden", &[AmmoChoice::STANDARD; 4], &parts).unwrap();
            let mut s = WeaponState::new(&d, &l);
            s.action = WeaponAction::Ready;
            (0..60)
                .find_map(|_| s.step(&d, &l, &input(Buttons::FIRE), &still()).shot)
                .map(|x| (x.kick_pitch, x.kick_yaw))
        };
        let v = d.attachment("optic_thermal").and_then(|a| a.recoil_v).unwrap();
        let (plain, thermal) = (first_kick(&["optic_sniper"]).unwrap(), first_kick(&["optic_thermal"]).unwrap());
        assert!(v > 1.0 && near(thermal.0, plain.0 * v) && near(thermal.1, plain.1), "{plain:?} -> {thermal:?}");
    }

    /// Aiming down sights is fast (playtest round 1): the ADS blend is full after `ads_s`, to the tick.
    #[test]
    fn ads_takes_ads_s() {
        for weapon in ["ar7_mako", "sk9_skink", "vk50_warden"] {
            let (d, l, mut s) = setup(weapon);
            let spec = l.spec(&d);
            let want = (spec.ads_s * l.mods.ads_time * d.net.tick_hz as f32).ceil() as u32;
            let mut ticks = 0;
            while s.ads < 1.0 {
                s.step(&d, &l, &input(Buttons::ADS), &still());
                ticks += 1;
                assert!(ticks <= 60, "{weapon}");
            }
            assert_eq!(ticks, want, "{weapon}");
        }
        let (d, l, _) = setup("ar7_mako");
        assert_eq!(l.spec(&d).ads_s, 0.13);
    }

    #[test]
    fn standing_still_has_no_bloom_moving_does() {
        let (d, l, mut s) = setup("ar7_mako");
        for _ in 0..30 {
            s.step(&d, &l, &input(Buttons::FIRE), &still());
        }
        assert_eq!(s.bloom_deg, 0.0, "pattern only when still");
        let (d, l, mut s) = setup("ar7_mako");
        let mut moving = still();
        moving.speed_frac = 1.0;
        for _ in 0..30 {
            s.step(&d, &l, &input(Buttons::FIRE), &moving);
        }
        assert!(s.bloom_deg > 0.3, "{}", s.bloom_deg);
    }

    const GUNS: [&str; 3] = ["ar7_mako", "sk9_skink", "vk50_warden"];

    /// Every movement state a player can be in with the gun up that counts as moving for `spec`, crouched walks
    /// included.
    fn moving_envs(d: &GameData, spec: &WeaponSpec) -> Vec<WeaponEnv> {
        let speed = &d.movement.speed;
        let mut out = vec![];
        for mode in [MoveMode::Ground, MoveMode::Air, MoveMode::Slide, MoveMode::Zipline, MoveMode::Jetpack] {
            for speed_frac in [0.0, 0.15, 0.3, speed.walk / speed.jog, 1.0, speed.sprint / speed.jog, 2.5] {
                for crouched in [false, true] {
                    let sprinting = mode == MoveMode::Ground && speed_frac > 1.0 && !crouched;
                    let env = WeaponEnv { mode, sprinting, crouched, speed_frac, ..still() };
                    if (!crouched || mode == MoveMode::Ground) && !is_still(spec, &env) {
                        out.push(env);
                    }
                }
            }
        }
        out
    }

    /// Aimed shots stay accurate on the move (DIRECTION_LOG 16 and 17): aimed (from `ADS_AIMED`), with the most
    /// sustained-fire bloom the gun can build, every moving state keeps the cone inside a head width (0.2 m across)
    /// at 25 m for the Mako and the Skink, and at 50 m for the Warden. Hip fire on the move is far wider.
    #[test]
    fn aimed_moving_shots_stay_inside_a_head_width() {
        for (gun, range) in [("ar7_mako", 25.0_f32), ("sk9_skink", 25.0), ("vk50_warden", 50.0)] {
            let (d, l, mut s) = setup(gun);
            let spec = l.spec(&d);
            let max = (0.1 / range).atan().to_degrees();
            s.bloom_deg = spec.spread_deg.bloom_max_hip;
            for env in moving_envs(&d, spec) {
                s.ads = 0.0;
                let hip = s.spread_deg(&d, spec, &l, &env);
                for ads in [ADS_AIMED, 1.0] {
                    s.ads = ads;
                    let got = s.spread_deg(&d, spec, &l, &env);
                    assert!(got > 0.0 && got <= max, "{gun} ads {ads} {env:?}: {got} deg (at most {max})");
                    assert!(hip > 4.0 * got, "{gun} {env:?}: hip {hip} against aimed {got}");
                }
            }
        }
    }

    /// Hip fire keeps every movement penalty, Apex-style: none standing still, then it opens with speed and state
    /// (walk < jog < sprint, and a slide, the air, a zipline and the jetpack at least as wide as a sprint). The spread
    /// blends from hip to aimed as the gun comes up.
    #[test]
    fn hip_fire_keeps_its_movement_penalties() {
        for gun in GUNS {
            let (d, l, mut s) = setup(gun);
            let spec = l.spec(&d);
            let sp = &spec.spread_deg;
            let speed = &d.movement.speed;
            let at = |s: &WeaponState, env: WeaponEnv| s.spread_deg(&d, spec, &l, &env);
            let k = l.mods.hip_spread;
            let ground = |speed_frac: f32| WeaponEnv { speed_frac, ..still() };
            let walk = at(&s, ground(speed.walk / speed.jog));
            let jog = at(&s, ground(1.0));
            let sprint = at(&s, WeaponEnv { sprinting: true, ..ground(speed.sprint / speed.jog) });
            let h = sp.hip_still;
            assert!(
                (walk - h - sp.walk_hip * k).abs() < 1e-5 && (jog - h - sp.move_full_hip * k).abs() < 1e-5,
                "{gun}"
            );
            assert!(0.0 < walk && walk < jog && jog < sprint, "{gun}: walk {walk}, jog {jog}, sprint {sprint}");
            let crouch_walk = at(&s, WeaponEnv { crouched: true, ..ground(speed.crouch / speed.jog) });
            assert!(crouch_walk > 0.0 && crouch_walk < walk, "{gun}: a crouch walk is moving, a bit tighter");
            for mode in [MoveMode::Air, MoveMode::Slide, MoveMode::Zipline, MoveMode::Jetpack] {
                for speed_frac in [0.0, 0.5, 1.0, 2.0] {
                    let got = at(&s, WeaponEnv { mode, speed_frac, ..still() });
                    assert!(got >= sprint - 1e-6, "{gun} {mode:?} at {speed_frac}: {got} against a sprint's {sprint}");
                }
            }
            // half way up: half way between hip and aimed
            s.ads = ADS_AIMED / 2.0;
            let air = WeaponEnv { mode: MoveMode::Air, ..still() };
            let half = at(&s, air);
            let (hip, aimed) = (sp.hip_still + sp.air * k, sp.air * sp.ads_move_mult);
            assert!((half - (hip + aimed) / 2.0).abs() < 1e-5, "{gun}: {half}");
        }
    }

    /// The laser's stat still means something since standing still went exact (playtest round 2): it tightens the
    /// moving hip cone by its `hip_spread`, leaves the sustained-fire bloom and aimed fire alone, and standing still
    /// stays exact with or without it.
    #[test]
    fn the_laser_tightens_moving_hip_fire_only() {
        let d = GameData::embedded();
        let laser = d.attachment("laser").and_then(|a| a.hip_spread).expect("the laser has a hip_spread");
        assert!(laser < 1.0, "a laser tightens hip fire: {laser}");
        for gun in GUNS {
            let plain = WeaponLoadout::resolve(&d, gun, &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let lit = WeaponLoadout::resolve(&d, gun, &[AmmoChoice::STANDARD; 4], &["laser".into()]).unwrap();
            let (spec, mut s) = (plain.spec(&d), WeaponState::new(&d, &plain));
            let at = |l: &WeaponLoadout, s: &WeaponState, env: WeaponEnv| s.spread_deg(&d, spec, l, &env);
            // Standing still: the gun's own standing cone (0 for all but the Warden); the laser does not change it.
            let h = spec.spread_deg.hip_still;
            assert_eq!((at(&plain, &s, still()), at(&lit, &s, still())), (h, h), "{gun}: still is the standing cone");
            let jog = WeaponEnv { speed_frac: 1.0, ..still() };
            let (a, b) = (at(&plain, &s, jog), at(&lit, &s, jog));
            assert!(b > 0.0 && (b - h - (a - h) * laser).abs() < 1e-5, "{gun}: jogging hip {a} -> {b} with the laser");
            s.bloom_deg = 0.5;
            assert!((at(&lit, &s, jog) - (b + 0.5)).abs() < 1e-5, "{gun}: the bloom is not scaled");
            s.ads = 1.0;
            assert!((at(&plain, &s, jog) - at(&lit, &s, jog)).abs() < 1e-6, "{gun}: aimed, no difference");
        }
    }

    /// D2: V toggles the laser on a press (not while held), at any time, starting on; a gun without a laser
    /// ignores it.
    #[test]
    fn the_laser_key_toggles_the_laser() {
        let d = GameData::embedded();
        let lit = WeaponLoadout::resolve(&d, "ar7_mako", &[AmmoChoice::STANDARD; 4], &["laser".into()]).unwrap();
        assert!(lit.laser);
        let mut s = WeaponState::new(&d, &lit);
        assert!(s.laser_on, "on at spawn");
        let press = InputFrame { buttons: Buttons(Buttons::LASER), ..Default::default() };
        let none = InputFrame::default();
        // while it is still equipping, too
        let ev = s.step(&d, &lit, &press, &still());
        assert!(!s.laser_on && ev.laser_toggled, "a press turns it off");
        let ev = s.step(&d, &lit, &press, &still());
        assert!(!s.laser_on && !ev.laser_toggled, "held, nothing more");
        s.step(&d, &lit, &none, &still());
        s.step(&d, &lit, &press, &WeaponEnv { sprinting: true, hands_busy: true, ..still() });
        assert!(s.laser_on, "pressed again (even with the gun down), back on");
        let (d, plain, mut s) = setup("ar7_mako");
        assert!(!plain.laser);
        let ev = s.step(&d, &plain, &press, &still());
        assert!(s.laser_on && !ev.laser_toggled, "no laser: nothing to switch");
    }

    /// D2: the laser's `hip_spread` counts only while it is on; its weight (ADS time, the sweep) always counts.
    #[test]
    fn the_laser_tightens_hip_fire_only_while_on() {
        let d = GameData::embedded();
        let k = d.attachment("laser").and_then(|a| a.hip_spread).unwrap();
        for gun in GUNS {
            let plain = WeaponLoadout::resolve(&d, gun, &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let lit = WeaponLoadout::resolve(&d, gun, &[AmmoChoice::STANDARD; 4], &["laser".into()]).unwrap();
            assert!((lit.hip_spread(true) - plain.mods.hip_spread * k).abs() < 1e-6, "{gun}");
            assert!((lit.hip_spread(false) - plain.mods.hip_spread).abs() < 1e-6, "{gun}");
            assert_eq!(
                (plain.hip_spread(true), plain.hip_spread(false)),
                (plain.mods.hip_spread, plain.mods.hip_spread)
            );
            let (spec, mut s) = (lit.spec(&d), WeaponState::new(&d, &lit));
            let jog = WeaponEnv { speed_frac: 1.0, ..still() };
            let on = s.spread_deg(&d, spec, &lit, &jog);
            s.laser_on = false;
            let off = s.spread_deg(&d, spec, &lit, &jog);
            let bare = s.spread_deg(&d, spec, &plain, &jog);
            let h = spec.spread_deg.hip_still;
            assert!((off - bare).abs() < 1e-6 && (on - h - (off - h) * k).abs() < 1e-5, "{gun}: on {on}, off {off}");
            let a = d.attachment("laser").unwrap();
            let (t, h) = (a.ads_time.unwrap_or(1.0), a.recoil_h.unwrap_or(1.0));
            assert!((lit.mods.ads_time - plain.mods.ads_time * t).abs() < 1e-6, "{gun}: its weight always counts");
            assert!((lit.mods.recoil_h - plain.mods.recoil_h * h).abs() < 1e-6, "{gun}: its sweep always counts");
        }
    }

    /// The crosshair shows the live random cone: the plain cross for every gun standing still, the Warden too (its hip
    /// shot standing still is exact now), whatever bloom is left from a run, and on the move it opens by the real
    /// cone, by far the most for the Warden's hip fire (review: the crosshair hid the Warden's hip spread).
    #[test]
    fn the_crosshair_shows_the_random_cone() {
        let mut jog = vec![];
        for gun in GUNS {
            let (d, l, mut s) = setup(gun);
            let spec = l.spec(&d);
            let at = |s: &WeaponState, env: WeaponEnv| s.spread_deg(&d, spec, &l, &env);
            s.bloom_deg = 1.0;
            // At rest: the plain cross, or the gun's standing cone (the Warden's, tighter crouched).
            let h = spec.spread_deg.hip_still;
            assert_eq!(at(&s, still()), h, "{gun}: at rest");
            assert_eq!(at(&s, WeaponEnv { crouched: true, ..still() }), h * spec.spread_deg.crouch_mult, "{gun}");
            let run = WeaponEnv { speed_frac: 1.0, ..still() };
            s.bloom_deg = 0.0;
            let open = at(&s, run);
            assert!((open - h - move_cone_deg(&d, spec, &run) * l.mods.hip_spread).abs() < 1e-5, "{gun}");
            s.bloom_deg = 0.5;
            assert!((at(&s, run) - (open + 0.5)).abs() < 1e-5, "{gun}: bloom opens it more");
            s.ads = 1.0;
            assert!(at(&s, run) < 0.25, "{gun}: aimed, barely");
            jog.push(open);
        }
        assert!(jog[2] > 2.0 * jog[0], "the Warden's hip cone on the move dwarfs the Mako's: {jog:?}");
    }

    /// Sustained fire on the move blooms a little aimed too, never past `bloom_max_ads`.
    #[test]
    fn moving_aimed_shots_still_bloom_a_little() {
        let (d, l, mut s) = setup("ar7_mako");
        let spec = l.spec(&d);
        let sp = &spec.spread_deg;
        s.ads = 1.0;
        let run = WeaponEnv { speed_frac: 1.0, ..still() };
        let first = s.spread_deg(&d, spec, &l, &run);
        let both = input(Buttons::FIRE | Buttons::ADS);
        let shots = (0..ticks(&d, 1.5)).filter(|_| s.step(&d, &l, &both, &run).shot.is_some()).count();
        assert!(shots >= 14, "{shots}");
        assert!((s.bloom_deg - sp.bloom_max_hip).abs() < 1e-5, "a long spray on the run reaches the cap");
        let spread = s.spread_deg(&d, spec, &l, &run);
        assert!(spread > first, "{spread} vs {first}");
        assert!((spread - (sp.move_full_hip * sp.ads_move_mult + sp.bloom_max_ads)).abs() < 1e-5, "{spread}");
    }

    /// One spray from `s` in `env`: aimed in first if `aimed`, then FIRE held (pressed every other tick for guns that
    /// fire once per pull) until `shots` rounds went off.
    fn spray(
        d: &GameData,
        l: &WeaponLoadout,
        s: &mut WeaponState,
        env: &WeaponEnv,
        aimed: bool,
        shots: usize,
    ) -> Vec<Shot> {
        let ads = if aimed { Buttons::ADS } else { 0 };
        for _ in 0..30 {
            s.step(d, l, &input(ads), env);
        }
        let mut out = vec![];
        for t in 0..3000 {
            if out.len() == shots {
                break;
            }
            let fire = if s.fire_mode == FireMode::Auto || t % 2 == 0 { Buttons::FIRE } else { 0 };
            if let Some(shot) = s.step(d, l, &input(fire | ads), env).shot {
                out.push(shot);
            }
        }
        assert_eq!(out.len(), shots, "{env:?}");
        out
    }

    /// Where the shots of a spray go when nobody pulls down: the view climbs by every kick (as the client applies
    /// it), and each shot leaves inside its cone around the view, seeded for `player`. (shot direction, view
    /// direction) per shot.
    fn spray_dirs(shots: &[Shot], player: u64) -> Vec<(Vec3, Vec3)> {
        let (mut yaw, mut pitch) = (0.0_f32, 0.0_f32);
        shots
            .iter()
            .map(|s| {
                let dir = shot_direction(yaw, pitch, s.spread_deg, shot_seed(player, s.seq));
                let view = view_dir(yaw, pitch);
                pitch += s.kick_pitch.to_radians();
                yaw -= s.kick_yaw.to_radians();
                (dir, view)
            })
            .collect()
    }

    fn kicks(shots: &[Shot]) -> Vec<(f32, f32, f32)> {
        shots.iter().map(|s| (s.spread_deg, s.kick_pitch, s.kick_yaw)).collect()
    }

    /// Standing still, every gun follows its fixed pattern with no randomness at all (DIRECTION_LOG 17): two sprays
    /// give the same shots, hip or aimed, standing or crouched, whoever fires them, whatever their shot numbers, and
    /// whenever they start. Every shot, the first aimed one included, goes exactly where the view points.
    #[test]
    fn standing_sprays_are_identical() {
        for gun in GUNS {
            for aimed in [false, true] {
                for crouched in [false, true] {
                    let env = WeaponEnv { crouched, ..still() };
                    let (d, l, mut s) = setup(gun);
                    if !aimed && l.spec(&d).spread_deg.hip_still > 0.0 {
                        continue; // the Warden's hip fire is a random cone on purpose (its own test below)
                    }
                    let n = l.mag_capacity as usize;
                    let first = spray(&d, &l, &mut s, &env, aimed, n);
                    assert!(first.iter().all(|s| s.spread_deg == 0.0), "{gun}: no random cone standing still");
                    let path = spray_dirs(&first, 1);
                    assert!(path.iter().all(|(dir, view)| dir == view), "{gun}: every shot on the view");
                    // The same player after a refill and a pause, and another player late in a life: same shots.
                    for _ in 0..secs_to_ticks(1.0, d.net.tick_hz) {
                        s.step(&d, &l, &input(0), &env);
                    }
                    let slot = s.loaded as usize;
                    s.rounds[slot] = l.mag_capacity;
                    let again = spray(&d, &l, &mut s, &env, aimed, n);
                    let (_, _, mut other) = setup(gun);
                    other.shot_seq = 977;
                    for _ in 0..37 {
                        other.step(&d, &l, &input(0), &env);
                    }
                    let late = spray(&d, &l, &mut other, &env, aimed, n);
                    assert_eq!(kicks(&again), kicks(&first), "{gun} aimed {aimed} crouched {crouched}");
                    assert_eq!(kicks(&late), kicks(&first), "{gun} aimed {aimed} crouched {crouched}");
                    assert_eq!(spray_dirs(&again, 1), path, "{gun}");
                    assert_eq!(spray_dirs(&late, 4242), path, "{gun}");
                }
            }
        }
    }

    /// Moving adds random bloom on top of the same pattern and is never better than standing still (DIRECTION_LOG
    /// 17). For every gun, hip and aimed, standing and crouched, in every moving state and for many shooters
    /// (seeds): each shot kicks at least as hard as the same shot standing still (the same pattern; only standing
    /// still does a crouch lighten it), and has a random cone where standing still has none. Hip fire on the move
    /// really scatters.
    #[test]
    fn moving_never_beats_standing_still() {
        for gun in GUNS {
            let (d, l, _) = setup(gun);
            let spec = l.spec(&d);
            let n = (l.mag_capacity as usize).min(20);
            for aimed in [false, true] {
                for crouched in [false, true] {
                    let rest = spray(&d, &l, &mut setup(gun).2, &WeaponEnv { crouched, ..still() }, aimed, n);
                    for env in moving_envs(&d, spec).into_iter().filter(|e| e.crouched == crouched) {
                        let moving = spray(&d, &l, &mut setup(gun).2, &env, aimed, n);
                        for (m, r) in moving.iter().zip(&rest) {
                            let same_way = m.kick_pitch * r.kick_pitch >= 0.0 && m.kick_yaw * r.kick_yaw >= 0.0;
                            let harder = m.kick_pitch.abs() >= r.kick_pitch.abs() - 1e-6
                                && m.kick_yaw.abs() >= r.kick_yaw.abs() - 1e-6;
                            assert!(same_way && harder, "{gun} aimed {aimed} {env:?}: {m:?} vs {r:?}");
                            if !crouched {
                                assert_eq!((m.kick_pitch, m.kick_yaw), (r.kick_pitch, r.kick_yaw), "{gun} {env:?}");
                            }
                            assert!(m.spread_deg > r.spread_deg, "{gun} aimed {aimed} {env:?}: moving blooms");
                        }
                        let (mut off, mut cone) = (0.0_f32, f32::MAX);
                        for player in 0..24 {
                            for ((dir, view), s) in spray_dirs(&moving, player).into_iter().zip(&moving) {
                                let a = dir.angle_between(view).to_degrees();
                                // (`angle_between` is coarse for tiny angles in f32)
                                assert!(a <= s.spread_deg + 0.05, "{gun} {env:?}: inside its cone");
                                off = off.max(a);
                                cone = cone.min(s.spread_deg);
                            }
                        }
                        if !aimed {
                            assert!(off > 0.3 * cone, "{gun} {env:?}: hip fire on the move scatters ({off} deg)");
                        }
                    }
                }
            }
        }
    }

    /// Stopping brings the fixed pattern back: hip fire on the run blooms, and from the first tick under the still
    /// threshold every shot is exact again and kicks like the same shot of a spray that stood still all along. The
    /// left-over bloom settles before the next run.
    #[test]
    fn stopping_recovers_the_fixed_pattern() {
        let (d, l, mut s) = setup("ar7_mako");
        let (_, _, mut rest) = setup("ar7_mako");
        let run = WeaponEnv { speed_frac: 1.0, ..still() };
        let (mut ran, mut stood) = (0, 0);
        let stop = ticks(&d, 0.67);
        for t in 0..ticks(&d, 2.0) {
            let env = if t < stop { run } else { still() };
            if t == stop {
                assert!(s.bloom_deg > 0.5, "the bloom is still there, it just does not count standing still");
            }
            let a = s.step(&d, &l, &input(Buttons::FIRE), &env).shot;
            let b = rest.step(&d, &l, &input(Buttons::FIRE), &still()).shot;
            assert_eq!(a.is_some(), b.is_some(), "the same fire rate");
            let (Some(a), Some(b)) = (a, b) else { continue };
            assert_eq!((a.kick_pitch, a.kick_yaw), (b.kick_pitch, b.kick_yaw), "the same pattern, shot {}", a.seq);
            if t < stop {
                assert!(a.spread_deg > b.spread_deg, "running: bloom");
                ran += 1;
            } else {
                assert_eq!(a.spread_deg, 0.0, "stopped: exact again");
                stood += 1;
            }
        }
        assert!(ran >= 7 && stood >= 15, "{ran} {stood}");
        for _ in 0..ticks(&d, 1.0) {
            s.step(&d, &l, &input(0), &still());
        }
        assert_eq!(s.bloom_deg, 0.0, "a second later it has settled");
        assert!((s.spread_deg(&d, l.spec(&d), &l, &run) - 2.6).abs() < 1e-5, "the next run starts fresh");
    }

    /// On the run, hip fire opens with every shot of a spray (the first one has only the movement cone) and closes
    /// back to the movement cone once the trigger is let go, while still running.
    #[test]
    fn hip_bloom_grows_through_a_spray_and_settles_after() {
        for gun in ["ar7_mako", "sk9_skink"] {
            let (d, l, mut s) = setup(gun);
            let spec = l.spec(&d);
            let run = WeaponEnv { speed_frac: 1.0, ..still() };
            let base = s.spread_deg(&d, spec, &l, &run);
            let cones: Vec<f32> = (0..ticks(&d, 1.0))
                .filter_map(|_| s.step(&d, &l, &input(Buttons::FIRE), &run).shot.map(|s| s.spread_deg))
                .collect();
            assert!(cones.len() >= 10, "{gun}");
            assert_eq!(cones[0], base, "{gun}: the first shot has the movement cone alone");
            assert!(cones.windows(2).all(|w| w[1] > w[0]), "{gun}: every shot opens it more: {cones:?}");
            let after: Vec<f32> = (0..ticks(&d, 1.0))
                .map(|_| {
                    s.step(&d, &l, &input(0), &run);
                    s.spread_deg(&d, spec, &l, &run)
                })
                .collect();
            assert!(after.windows(2).all(|w| w[1] <= w[0]), "{gun}: it only closes: {after:?}");
            let last = after[after.len() - 1];
            assert!((last - base).abs() < 1e-5, "{gun}: back to the movement cone: {last}");
        }
    }

    /// From a sprint, aim and trigger held: the shot goes off no later than the first tick the gun is aimed, for
    /// every gun, with its default parts and with its fastest-aiming build (review: the faster ADS of playtest round
    /// 1 waited on the raise from the sprint pose, so a run gained nothing from it).
    #[test]
    fn from_a_sprint_an_aimed_shot_never_waits_on_the_raise() {
        let d = GameData::embedded();
        let fastest: [(&str, &[&str]); 3] = [
            ("ar7_mako", &["optic_reddot", "grip_t1", "mako_stock_light"]),
            ("sk9_skink", &["optic_reddot"]),
            ("vk50_warden", &["optic_reddot", "warden_stock_folding"]),
        ];
        for (gun, fast) in fastest {
            for parts in [&[][..], fast] {
                let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
                let l = WeaponLoadout::resolve(&d, gun, &[AmmoChoice::STANDARD], &parts).unwrap();
                let mut s = WeaponState::new(&d, &l);
                s.action = WeaponAction::Ready;
                let sprint = WeaponEnv { sprinting: true, speed_frac: 7.0 / 4.8, ..still() };
                s.step(&d, &l, &input(0), &sprint);
                assert!(s.lowered(), "{gun}");
                let (mut aimed, mut shot) = (None, None);
                for t in 1..ticks(&d, 1.0) as i32 {
                    let ev = s.step(&d, &l, &input(Buttons::ADS | Buttons::FIRE), &sprint);
                    if s.ads >= ADS_AIMED {
                        aimed.get_or_insert(t);
                    }
                    if ev.shot.is_some() {
                        shot.get_or_insert(t);
                    }
                }
                let (aimed, shot) = (aimed.unwrap(), shot.expect("it fires"));
                let raise = ticks(&d, l.spec(&d).sprint_to_fire_s * l.mods.sprint_to_fire) as i32;
                assert!(shot <= aimed, "{gun} {parts:?}: aimed at tick {aimed}, shot at {shot}");
                assert_eq!(shot, raise.min(aimed), "{gun} {parts:?}: no sooner than the raise or the sight");
            }
        }
    }

    /// An empty gun clicks on the trigger pull itself, on the run too while the gun comes up: a one-tick tap gives
    /// exactly one click, on the tap (the sound plays while FIRE is held), and so does FIRE held through the raise
    /// (review: a tap on the run clicked 0.2-0.3 s later, after it was let go, so it never played).
    #[test]
    fn an_empty_tap_on_the_run_clicks_once_on_the_pull() {
        let modes = [
            ("ar7_mako", FireMode::Semi),
            ("ar7_mako", FireMode::Auto),
            ("sk9_skink", FireMode::Auto),
            ("vk50_warden", FireMode::Bolt),
        ];
        for (gun, mode) in modes {
            for hold in [1, 30] {
                let (d, l, mut s) = setup(gun);
                s.fire_mode = mode;
                s.rounds[0] = 0;
                let sprint = WeaponEnv { sprinting: true, ..still() };
                s.step(&d, &l, &input(0), &sprint);
                assert!(s.lowered());
                let clicks: Vec<usize> = (0..90)
                    .filter(|t| {
                        let fire = if *t < hold { Buttons::FIRE } else { 0 };
                        s.step(&d, &l, &input(fire), &sprint).dry_fire
                    })
                    .collect();
                assert_eq!(clicks, vec![0], "{gun} {mode:?} held {hold}: one click, on the pull");
                assert!(!s.fire_queued, "{gun}: nothing waits on an empty gun");
            }
        }
    }

    /// A trigger pull during a bolt cycle is dropped on the run as it is standing still; only a pull that waits on
    /// nothing but the raise from the sprint pose is kept (review: a Warden tap mid-bolt fired on its own later).
    #[test]
    fn a_tap_mid_bolt_fires_nothing_on_the_run_either() {
        for sprinting in [false, true] {
            let (d, l, mut s) = setup("vk50_warden");
            let env = WeaponEnv { sprinting, ..still() };
            // a tap 0.8 s in, mid-bolt (the bolt cycles in 1.25 s)
            let mid = ticks(&d, 0.8) as i32;
            let shots: Vec<i32> = (0..ticks(&d, 3.3) as i32)
                .filter(|t| {
                    let fire = if *t == 0 || (mid..mid + 4).contains(t) { Buttons::FIRE } else { 0 };
                    s.step(&d, &l, &input(fire), &env).shot.is_some()
                })
                .collect();
            assert_eq!(shots, vec![0], "sprinting {sprinting}: the mid-bolt tap is dropped");
        }
        // Late in the bolt cycle, only the raise is in the way: that tap fires when the gun is up.
        let (d, l, mut s) = setup("vk50_warden");
        let env = WeaponEnv { sprinting: true, ..still() };
        let raise = ticks(&d, l.spec(&d).sprint_to_fire_s * l.mods.sprint_to_fire) as i32;
        let cycle = fire_interval_ticks(l.spec(&d), d.net.tick_hz, false) as i32;
        let tap = cycle - raise + 2;
        let shots: Vec<i32> = (0..ticks(&d, 3.3) as i32)
            .filter(|t| {
                let fire = if *t == 0 || *t == tap { Buttons::FIRE } else { 0 };
                s.step(&d, &l, &input(fire), &env).shot.is_some()
            })
            .collect();
        assert_eq!(shots, vec![0, tap + raise - 1]);
    }

    #[test]
    fn aiming_slows_auto_fire() {
        let (d, l, mut s) = setup("ar7_mako");
        let both = Buttons::FIRE | Buttons::ADS;
        let mut at = vec![];
        for t in 0..ticks(&d, 1.0) {
            if s.step(&d, &l, &input(both), &still()).shot.is_some() {
                at.push(t);
            }
        }
        let gaps: Vec<_> = at.windows(2).map(|w| w[1] - w[0]).collect();
        // 612 RPM aimed rounds to 0.1 s: 6 ticks at 60 Hz, 12 at 120 (720 RPM hip: 5 and 10)
        assert!(gaps.iter().skip(3).all(|g| *g == ticks(&d, 0.1)), "{gaps:?}");
    }

    /// Playtest round 4: the Warden's hip fire drifts on a fixed figure-eight (no dice roll), every other gun and
    /// aimed fire go exactly where the view points.
    #[test]
    fn the_warden_hip_sway_is_fixed_bounded_and_only_from_the_hip() {
        let d = with_test_sway();
        let hz = d.net.tick_hz;
        let warden = WeaponLoadout::resolve(&d, "vk50_warden", &[], &[]).unwrap();
        let spec = warden.spec(&d);
        let sw = spec.hip_sway.expect("the Warden has a hip sway");
        let mut s = WeaponState::new(&d, &warden);
        let mut seen = (0f32, 0f32);
        for t in 0..(sw.period_s * hz as f32) as u32 * 2 {
            s.sway_tick = t;
            let (y, p) = s.hip_sway_deg(spec, hz);
            assert!(y.abs() <= sw.amp_yaw_deg + 1e-4 && p.abs() <= sw.amp_pitch_deg + 1e-4, "tick {t}: ({y}, {p})");
            let again = s.clone().hip_sway_deg(spec, hz);
            assert_eq!((y, p), again, "same tick, same offset");
            seen = (seen.0.max(y.abs()), seen.1.max(p.abs()));
        }
        assert!(seen.0 > sw.amp_yaw_deg * 0.95 && seen.1 > sw.amp_pitch_deg * 0.95, "it sweeps its range: {seen:?}");
        // It repeats every period.
        s.sway_tick = 17;
        let a = s.hip_sway_deg(spec, hz);
        s.sway_tick = 17 + (sw.period_s * hz as f32).round() as u32;
        assert_eq!(a, s.hip_sway_deg(spec, hz));
        // Aimed: none; half way up: half.
        s.ads = ADS_AIMED;
        assert_eq!(s.hip_sway_deg(spec, hz), (0.0, 0.0));
        s.ads = ADS_AIMED * 0.5;
        let half = s.hip_sway_deg(spec, hz);
        assert!((half.0 - a.0 * 0.5).abs() < 1e-4 && (half.1 - a.1 * 0.5).abs() < 1e-4);
        // The shipped data gives no gun a sway (playtest round 4: the crosshair must not move).
        assert!(GameData::embedded().weapons.weapons.iter().all(|g| g.hip_sway.is_none()));
    }

    /// The Warden with the old hip sway and no standing cone, to test the sway mechanism on its own.
    fn with_test_sway() -> GameData {
        let mut d = GameData::embedded();
        let w = d.weapons.weapons.iter_mut().find(|w| w.id == "vk50_warden").unwrap();
        w.hip_sway = Some(crate::data::HipSwaySpec { amp_yaw_deg: 2.0, amp_pitch_deg: 1.0, period_s: 2.4 });
        w.spread_deg.hip_still = 0.0;
        d
    }

    /// Playtest round 4, second take: the Warden's hip fire is a random cone, a little standing still and a lot on
    /// the move, never better moving; aimed it is gone. A no-scope always hits a torso at 1 m and is a coin flip at
    /// 5 m.
    #[test]
    fn the_warden_hip_fire_is_a_random_cone_easy_at_1_m_unreliable_at_5_m() {
        let d = GameData::embedded();
        let warden = WeaponLoadout::resolve(&d, "vk50_warden", &[], &[]).unwrap();
        let spec = warden.spec(&d);
        let mut s = WeaponState::new(&d, &warden);
        let h = spec.spread_deg.hip_still;
        assert!(h > 0.0, "the Warden has a standing hip cone");
        let at = |s: &WeaponState, env: WeaponEnv| s.spread_deg(&d, spec, &warden, &env);
        assert_eq!(at(&s, still()), h);
        let walk = at(&s, WeaponEnv { speed_frac: d.movement.speed.walk / d.movement.speed.jog, ..still() });
        assert!(walk > h * 1.5, "a lot more on the move: {walk}");
        s.ads = ADS_AIMED;
        assert_eq!(at(&s, still()), 0.0, "aimed it is exact");
        // How often a standing no-scope lands on a torso (0.44 m wide, 0.6 m tall) at 1 m and at 5 m.
        let hits = |range: f32| {
            (0..2000u32)
                .filter(|i| {
                    let dir = shot_direction(0.0, 0.0, h, shot_seed(11, *i));
                    let t = range / -dir.z;
                    (dir.x * t).abs() < 0.22 && (dir.y * t).abs() < 0.30
                })
                .count() as f32
                / 2000.0
        };
        let (near, far) = (hits(1.0), hits(5.0));
        assert!(near > 0.99, "1 m: {near}");
        assert!((0.3..0.7).contains(&far), "5 m: {far}");
    }

    /// A hip shot from the Warden leaves along the swayed aim, at the place the crosshair shows.
    #[test]
    fn a_warden_hip_shot_leaves_where_the_sway_points() {
        let d = with_test_sway();
        let warden = WeaponLoadout::resolve(&d, "vk50_warden", &[], &[]).unwrap();
        let mut s = WeaponState::new(&d, &warden);
        let env = still();
        s.sway_tick = 40;
        let fire = InputFrame { buttons: Buttons(Buttons::FIRE), ..Default::default() };
        let mut shot = None;
        for _ in 0..240 {
            let ev = s.step(&d, &warden, &fire, &env);
            if ev.shot.is_some() {
                shot = ev.shot;
                break;
            }
            s.step(&d, &warden, &InputFrame::default(), &env);
        }
        let shot = shot.expect("the Warden fired");
        let want = s.hip_sway_deg(warden.spec(&d), d.net.tick_hz);
        assert_eq!((shot.sway_yaw_deg, shot.sway_pitch_deg), want);
        assert!(shot.sway_yaw_deg.abs() > 0.0 || shot.sway_pitch_deg.abs() > 0.0);
        assert_eq!(shot.spread_deg, 0.0, "standing still there is still no random spread");
        let (yaw, pitch) = shot.aim(0.0, 0.0);
        assert!((yaw + shot.sway_yaw_deg.to_radians()).abs() < 1e-6, "right is a smaller yaw");
        assert!((pitch - shot.sway_pitch_deg.to_radians()).abs() < 1e-6);
    }

    #[test]
    fn shot_direction_stays_in_cone() {
        let fwd = view_dir(0.4, 0.1);
        for seq in 0..500 {
            let d = shot_direction(0.4, 0.1, 2.0, shot_seed(9, seq));
            let ang = fwd.angle_between(d).to_degrees();
            assert!(ang <= 2.0 + 1e-3, "{ang}");
        }
        assert_eq!(shot_direction(0.4, 0.1, 1.0, 5), shot_direction(0.4, 0.1, 1.0, 5));
    }

    #[test]
    fn a_kill_refills_the_emptiest_spare_first() {
        let (_, l, mut s) = setup("ar7_mako");
        let cap = l.mag_capacity;
        s.rounds = vec![3, 0, cap, 10];
        s.loaded = 0;
        assert_eq!(s.refill_mags(1, cap), 1);
        assert_eq!(s.rounds, vec![3, cap, cap, 10], "the empty spare, not the gun's 3");
        assert_eq!(s.refill_mags(1, cap), 1);
        assert_eq!(s.rounds, vec![3, cap, cap, cap], "then the next emptiest spare");
        assert_eq!(s.refill_mags(1, cap), 1);
        assert_eq!(s.rounds, vec![cap; 4], "the gun's own magazine last");
        assert_eq!(s.refill_mags(1, cap), 0, "nothing to fill");
    }

    // ------------------------------------------------------------------------------------------ round 5: the Bison

    /// Fire `n` shots (a fresh pull every other tick), however long the pump takes.
    fn fire_n(d: &GameData, l: &WeaponLoadout, s: &mut WeaponState, n: usize) {
        let mut fired = 0;
        for t in 0..5000 {
            if fired == n {
                return;
            }
            let bits = if t % 2 == 0 { Buttons::FIRE } else { 0 };
            fired += s.step(d, l, &input(bits), &still()).shot.is_some() as usize;
        }
        panic!("only {fired} of {n} shots");
    }

    /// The Bison's pump: one shot per pull, a whole cycle (`bolt_cycle_s`) apart however fast the trigger is pulled
    /// or whether aimed, and the pump worked once per shot `pump.delay_s` after it, to the tick, at 60 and 120 Hz.
    #[test]
    fn the_bison_pumps_between_shots() {
        for hz in [60, 120] {
            let mut d = GameData::embedded();
            d.net.tick_hz = hz;
            let l = WeaponLoadout::resolve(&d, "bk12_bison", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let mut s = WeaponState::new(&d, &l);
            s.action = WeaponAction::Ready;
            assert_eq!(s.fire_mode, FireMode::Pump);
            let spec = l.spec(&d);
            let cycle = fire_interval_ticks(spec, hz, false);
            assert_eq!(cycle, fire_interval_ticks(spec, hz, true), "aiming does not pump faster");
            assert!((cycle as f32 / hz as f32 - spec.bolt_cycle_s.unwrap()).abs() < 1e-6, "{hz} Hz: whole ticks");
            let delay = secs_to_ticks(spec.pump.unwrap().delay_s, hz) as u32;
            let (mut shots, mut pumps) = (vec![], vec![]);
            for t in 0..(cycle as u32 * 6) {
                let bits = if t % 2 == 0 { Buttons::FIRE } else { 0 };
                let ev = s.step(&d, &l, &input(bits), &still());
                if ev.shot.is_some() {
                    shots.push(t);
                }
                if ev.pumped {
                    pumps.push(t);
                }
            }
            assert_eq!(shots.len(), l.mag_capacity as usize, "{hz} Hz: the tube empties");
            assert!(shots.windows(2).all(|w| w[1] - w[0] == cycle as u32), "{hz} Hz: {shots:?}");
            assert_eq!(pumps, shots.iter().map(|t| t + delay).collect::<Vec<_>>(), "{hz} Hz: one pump per shot");
        }
    }

    /// The Bison's tube: a tap of reload opens the gate and loads shell by shell from the pouches (the first after
    /// `open_s + shell_s`, then one every `shell_s`) until the tube is full. A pull of the trigger with a shell in
    /// stops it and fires as soon as the pump is done; with the tube empty it does not stop it. No shell is lost or
    /// made.
    #[test]
    fn the_tube_loads_shell_by_shell_and_the_trigger_stops_it() {
        let (d, l, mut s) = setup("bk12_bison");
        let (tube, m, cap) = (l.spec(&d).tube.unwrap(), l.mods.reload, l.mag_capacity);
        let total = |s: &WeaponState| s.rounds.iter().sum::<u16>();
        let before = total(&s);
        fire_n(&d, &l, &mut s, 3);
        assert_eq!((s.mag(), total(&s)), (cap - 3, before - 3));
        assert_eq!(s.step(&d, &l, &input(Buttons::RELOAD), &still()).reload_started, Some(ReloadKind::Shell));
        let (mut loaded, mut finished) = (vec![], None);
        for t in 1..2000u16 {
            let ev = s.step(&d, &l, &input(0), &still());
            if ev.shell_loaded {
                loaded.push(t);
            }
            if ev.reload_finished {
                finished = Some(t);
                break;
            }
        }
        let (first, each) = (ticks(&d, (tube.open_s + tube.shell_s) * m), ticks(&d, tube.shell_s * m));
        assert_eq!(loaded, vec![first, first + each, first + 2 * each], "the gate, then a shell at a time");
        assert_eq!(finished, Some(first + 2 * each), "done with the shell that fills it");
        assert!(s.is_ready());
        assert_eq!((s.mag(), total(&s)), (cap, before - 3), "the shells came from the pouches");

        // Fire two and reload at once: the first shell is in before the pump is done (0.8 s of 1.2 s). A pull then
        // stops the reload, and the shot goes off as the pump finishes, without another pull.
        fire_n(&d, &l, &mut s, 2);
        s.step(&d, &l, &input(Buttons::RELOAD), &still());
        while !s.step(&d, &l, &input(0), &still()).shell_loaded {}
        assert!(s.cooldown > 0, "still pumping");
        let ev = s.step(&d, &l, &input(Buttons::FIRE), &still());
        assert!(ev.reload_finished && ev.shot.is_none() && s.is_ready());
        let shot = (0..200).find_map(|t| s.step(&d, &l, &input(0), &still()).shot.map(|_| t));
        assert!(shot.is_some(), "the pull waits for the pump");
        assert_eq!((s.mag(), total(&s)), (cap - 2, before - 6));

        // Empty: the trigger clicks and the reload goes on.
        while s.mag() > 0 {
            fire_n(&d, &l, &mut s, 1);
        }
        for _ in 0..200 {
            s.step(&d, &l, &input(0), &still());
        }
        s.step(&d, &l, &input(Buttons::RELOAD), &still());
        let ev = s.step(&d, &l, &input(Buttons::FIRE), &still());
        assert!(!ev.reload_finished && matches!(s.action, WeaponAction::Reloading { kind: ReloadKind::Shell, .. }));
    }

    /// A shotgun shot's pellets: the same pattern for the same seed (the shooter's client and the host agree), a new
    /// one for the next shot, all inside the cone, the first near the middle and the rest spread round the ring
    /// one per sector (no clumps, no holes). One pellet (a slug) flies straight.
    #[test]
    fn pellets_are_deterministic_and_fill_the_cone() {
        let base = view_dir(0.7, -0.2);
        let (cone, n) = (3.4_f32, 8u8);
        for seq in 0..200 {
            let seed = shot_seed(4, seq);
            let dirs = pellet_dirs(base, cone, n, seed);
            assert_eq!(dirs, pellet_dirs(base, cone, n, seed), "deterministic");
            assert_ne!(dirs, pellet_dirs(base, cone, n, shot_seed(4, seq + 1)), "each shot its own");
            assert_eq!(dirs[3], pellet_dir(base, cone, n, seed, 3));
            let off: Vec<f32> = dirs.iter().map(|d| d.angle_between(base).to_degrees()).collect();
            assert!(off.iter().all(|a| *a <= cone + 1e-3), "{off:?}");
            assert!(off[0] <= 0.25 * cone + 1e-3, "the first near the middle: {}", off[0]);
            assert!(off[1..].iter().all(|a| *a >= 0.55 * cone - 1e-3), "the rest on the ring: {off:?}");
            // one per sector round the ring: sorted by their angle round the middle, neighbours at least a few deg
            // apart and no gap wider than two sectors
            let right = base.cross(Vec3::Y).normalize();
            let up = right.cross(base);
            let mut around: Vec<f32> =
                dirs[1..].iter().map(|d| d.dot(up).atan2(d.dot(right)).rem_euclid(std::f32::consts::TAU)).collect();
            around.sort_by(f32::total_cmp);
            let sector = std::f32::consts::TAU / (n - 1) as f32;
            let gaps: Vec<f32> =
                around.windows(2).map(|w| w[1] - w[0]).chain([around[0] + std::f32::consts::TAU - around[6]]).collect();
            assert!(gaps.iter().all(|g| *g > 0.25 * sector && *g < 2.0 * sector), "{gaps:?}");
        }
        assert_eq!(pellet_dirs(base, cone, 1, 9), vec![base], "a slug flies straight");
    }

    /// The chokes change the cone (`cone`), the slug makes one projectile (`pellets: Some(1)`), and only the
    /// shotgun has pellets.
    #[test]
    fn the_chokes_and_the_slug_change_the_pattern() {
        let d = GameData::embedded();
        let cone = d.weapon("bk12_bison").and_then(|w| w.pellets).unwrap().cone_deg;
        let with = |parts: &[&str], ammo: AmmoChoice| {
            let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
            let l = WeaponLoadout::resolve(&d, "bk12_bison", &[ammo; 4], &parts).unwrap();
            pellet_pattern(&d, &l, 0).unwrap()
        };
        assert_eq!(with(&[], AmmoChoice::STANDARD), (8, cone));
        let tight = with(&["choke_tight"], AmmoChoice::STANDARD);
        let wide = with(&["choke_wide"], AmmoChoice::STANDARD);
        assert!(tight.1 < cone && wide.1 > cone && tight.0 == 8 && wide.0 == 8, "{tight:?} {wide:?}");
        let slug = AmmoChoice { kind: crate::data::AmmoKind::Slug, tier: 1 };
        assert_eq!(with(&[], slug).0, 1);
        let l = WeaponLoadout::resolve(&d, "bk12_bison", &[slug; 4], &[]).unwrap();
        let base = view_dir(0.1, 0.0);
        assert_eq!(shot_dirs(&d, &l, 0, base, 77), vec![base], "a slug is one bullet");
        let (_, mako, _) = setup("ar7_mako");
        assert_eq!(pellet_pattern(&d, &mako, 0), None);
        assert_eq!(shot_dirs(&d, &mako, 0, base, 77), vec![base]);
    }

    /// New guns (design/systems/NEW_GUNS.md): the LF-3 Lanternfish holds its 1200 RPM pulses (one every 0.05 s, whole
    /// ticks at 60 and 120 Hz) until the 28th, which still fires and overheats it. Then it vents for `vent_s`: no
    /// pulse while FIRE is held, a buzz on a fresh pull, and the heat drains to nothing; the tick the vent ends it fires
    /// again, cool.
    #[test]
    fn the_lanternfish_overheats_on_its_28th_pulse_and_vents() {
        for hz in [60, 120] {
            let mut d = GameData::embedded();
            d.net.tick_hz = hz;
            let l = WeaponLoadout::resolve(&d, "lf3_lanternfish", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let mut s = WeaponState::new(&d, &l);
            s.action = WeaponAction::Ready;
            let (spec, h) = (l.spec(&d), l.spec(&d).heat.unwrap());
            let gap = fire_interval_ticks(spec, hz, true);
            assert_eq!(gap as f32 / hz as f32, 0.05, "{hz} Hz: a pulse every 0.05 s");
            assert_eq!(gap, fire_interval_ticks(spec, hz, false), "aiming does not slow the beam");
            assert_eq!(h.shots_to_overheat, 28);
            let (mut shots, mut over) = (vec![], None);
            for t in 0..400u32 {
                let ev = s.step(&d, &l, &input(Buttons::FIRE), &still());
                if ev.shot.is_some() {
                    shots.push(t);
                    assert!(s.heat > 0 && s.heat <= HEAT_FULL);
                }
                if ev.overheated {
                    over = Some(t);
                    break;
                }
            }
            assert_eq!(shots.len(), 28, "{hz} Hz: the 28th pulse overheats it");
            assert_eq!(over, shots.last().copied(), "the overheating pulse still fires");
            assert!(shots.windows(2).all(|w| w[1] - w[0] == gap as u32), "{hz} Hz: steady pulses, no cooling between");
            assert!(s.venting() && s.heat == HEAT_FULL && s.heat_level() == HeatLevel::Venting);
            let vent = ticks(&d, h.vent_s) as u32;
            let mut vented = None;
            for t in 1..=vent + 1 {
                // FIRE held through the vent, let go for one tick halfway through (the next tick is a fresh pull).
                let bits = if t == vent / 2 { 0 } else { Buttons::FIRE };
                let ev = s.step(&d, &l, &input(bits), &still());
                if ev.vented {
                    vented = Some(t);
                    // Cool when the vent ends: the pulse that goes off on the same tick is the first heat again.
                    assert!(ev.shot.is_some(), "{hz} Hz: FIRE held through the vent fires as it ends");
                    assert!((s.heat_frac() - h.per_shot()).abs() < 1e-3 && !s.venting(), "{hz} Hz: {}", s.heat);
                    break;
                }
                assert!(ev.shot.is_none(), "{hz} Hz: no pulse while venting (tick {t})");
                assert_eq!(ev.vent_blocked, t == vent / 2 + 1, "{hz} Hz: a fresh pull buzzes (tick {t})");
            }
            assert_eq!(vented, Some(vent), "{hz} Hz: the vent lasts vent_s");
            assert_eq!(s.mag(), l.mag_capacity - 29, "28 before the vent, one as it ends");
        }
    }

    /// The beam cools only once the trigger has been off `cool_delay_s`, then at `cool_per_s`; between the pulses of a
    /// held trigger it never cools. Its look is one of four words, never the number.
    #[test]
    fn the_beam_cools_after_a_pause_and_reads_as_a_word() {
        for hz in [60, 120] {
            let mut d = GameData::embedded();
            d.net.tick_hz = hz;
            let l = WeaponLoadout::resolve(&d, "lf3_lanternfish", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let mut s = WeaponState::new(&d, &l);
            s.action = WeaponAction::Ready;
            let h = l.spec(&d).heat.unwrap();
            assert_eq!(s.heat_level(), HeatLevel::Cool);
            let mut n = 0;
            while n < 14 {
                n += s.step(&d, &l, &input(Buttons::FIRE), &still()).shot.is_some() as usize;
            }
            let hot = s.heat_frac();
            assert!((hot - 0.5).abs() < 0.01, "{hz} Hz: 14 of 28 pulses is half: {hot}");
            assert_eq!(s.heat_level(), HeatLevel::Warm);
            // Off the trigger: it holds its heat until the delay, then falls at cool_per_s.
            let delay = ticks(&d, h.cool_delay_s);
            for _ in 1..delay {
                s.step(&d, &l, &input(0), &still());
            }
            assert_eq!(s.heat_frac(), hot, "{hz} Hz: no cooling before the delay");
            let fall = ticks(&d, 0.5);
            for _ in 0..=fall {
                s.step(&d, &l, &input(0), &still());
            }
            let cooled = hot - s.heat_frac();
            assert!((cooled - h.cool_per_s * (fall + 1) as f32 / hz as f32).abs() < 0.02, "{hz} Hz: {cooled}");
            for _ in 0..ticks(&d, 2.0) {
                s.step(&d, &l, &input(0), &still());
            }
            assert_eq!((s.heat, s.heat_level()), (0, HeatLevel::Cool), "cold again");
        }
        assert_eq!(HeatLevel::of(0.2, false), HeatLevel::Cool);
        assert_eq!(HeatLevel::of(0.5, false), HeatLevel::Warm);
        assert_eq!(HeatLevel::of(0.8, false), HeatLevel::Hot);
        assert_eq!(HeatLevel::of(0.1, true), HeatLevel::Venting);
        // A gun with no heat never heats.
        let (d, l, mut s) = setup("ar7_mako");
        fire_n(&d, &l, &mut s, 20);
        assert_eq!((s.heat, s.heat_level()), (0, HeatLevel::Cool));
    }

    /// The WR-8 Walrus pumps like the Bison but slower: one shot every 1.6 s whatever the trigger does, the pump worked
    /// 0.4 s after each shot, to the tick at 60 and 120 Hz; its 5-shell tube loads shell by shell, slower than the
    /// Bison's (the gate 0.4 s, then 0.55 s a shell).
    #[test]
    fn the_walrus_pumps_slower_than_the_bison() {
        for hz in [60, 120] {
            let mut d = GameData::embedded();
            d.net.tick_hz = hz;
            let l = WeaponLoadout::resolve(&d, "wr8_walrus", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let bison = WeaponLoadout::resolve(&d, "bk12_bison", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
            let mut s = WeaponState::new(&d, &l);
            s.action = WeaponAction::Ready;
            assert_eq!((s.fire_mode, l.mag_capacity), (FireMode::Pump, 5));
            let spec = l.spec(&d);
            let cycle = fire_interval_ticks(spec, hz, false);
            assert_eq!(cycle as f32 / hz as f32, 1.6, "{hz} Hz");
            assert!(cycle > fire_interval_ticks(bison.spec(&d), hz, false), "slower than the Bison");
            let delay = secs_to_ticks(spec.pump.unwrap().delay_s, hz) as u32;
            assert_eq!(delay as f32 / hz as f32, 0.4);
            let (mut shots, mut pumps) = (vec![], vec![]);
            for t in 0..(cycle as u32 * 6) {
                let bits = if t % 2 == 0 { Buttons::FIRE } else { 0 };
                let ev = s.step(&d, &l, &input(bits), &still());
                if ev.shot.is_some() {
                    shots.push(t);
                }
                if ev.pumped {
                    pumps.push(t);
                }
            }
            assert_eq!(shots.len(), 5, "{hz} Hz: the tube empties");
            assert!(shots.windows(2).all(|w| w[1] - w[0] == cycle as u32), "{hz} Hz: {shots:?}");
            assert_eq!(pumps, shots.iter().map(|t| t + delay).collect::<Vec<_>>(), "{hz} Hz: one pump per shot");
            // Shell by shell, from empty.
            let tube = spec.tube.unwrap();
            let m = l.mods.reload;
            for _ in 0..cycle {
                s.step(&d, &l, &input(0), &still());
            }
            assert_eq!(s.step(&d, &l, &input(Buttons::RELOAD), &still()).reload_started, Some(ReloadKind::Shell));
            let mut loaded = vec![];
            for t in 1..4000u16 {
                let ev = s.step(&d, &l, &input(0), &still());
                if ev.shell_loaded {
                    loaded.push(t);
                }
                if ev.reload_finished {
                    break;
                }
            }
            let (first, each) = (ticks(&d, (tube.open_s + tube.shell_s) * m), ticks(&d, tube.shell_s * m));
            assert_eq!(loaded, (0..5).map(|i| first + i * each).collect::<Vec<_>>(), "{hz} Hz: a shell at a time");
            assert_eq!(s.mag(), 5);
        }
    }
}
