//! Gameplay data loaded from `game/assets/data/*.ron`.
//!
//! The structs mirror the design data in `design/systems/data/*.json` (field names and nesting), so the
//! sync test in `tests/design_sync.rs` can compare every design number against what the game loads.

use crate::zone::{Zone, ZoneTable};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------- errors

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("cannot read {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("cannot parse {file}: {source}")]
    Parse { file: String, source: Box<ron::error::SpannedError> },
    #[error("invalid data: {0}")]
    Invalid(String),
}

// ---------------------------------------------------------------------------------------------- weapons

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponsFile {
    pub weapons: Vec<WeaponSpec>,
    pub spill_to_torso: SpillToTorso,
}

/// Damage hitting an already-broken limb flows on to the torso, scaled by these factors.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpillToTorso {
    pub arms: f32,
    pub legs: f32,
}

impl SpillToTorso {
    pub fn factor(&self, zone: Zone) -> Option<f32> {
        match zone {
            Zone::Arms => Some(self.arms),
            Zone::Legs => Some(self.legs),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponClass {
    Smg,
    LightAssault,
    AssaultRifle,
    HeavyAssault,
    Shotgun,
    /// A semi-automatic marksman rifle (round 5: the DM-4 Heron).
    Dmr,
    BoltSniper,
    /// A grenade launcher (the LAUNCHERS variant's GL-6).
    Launcher,
    /// A light, fast pistol (the sidearms round: the FP-57 Wren).
    Pistol,
    /// A big-bore hand cannon (the HC-50 Mastiff).
    HandCannon,
    /// An energy beam (the LF-3 Lanternfish, design/systems/NEW_GUNS.md): its pulses come from a cell, it builds
    /// heat (`WeaponSpec::heat`), and its class pen makes shields take far more than flesh.
    Energy,
}

impl WeaponClass {
    /// Fired with one hand (a frame with one hand for guns, SCRAP CLAW, holds these only): the pistols and the hand
    /// cannons. (No machine pistol exists yet; one would join them here.)
    pub fn one_handed(self) -> bool {
        matches!(self, WeaponClass::Pistol | WeaponClass::HandCannon)
    }
}

/// What the loadout calls the one-handed guns ([`WeaponClass::one_handed`]).
pub const ONE_HANDED_GUNS: &str = "pistols and hand cannons";

/// Which weapon slot a gun goes in (weapon slots round): a main gun (PRIMARY, and PRIMARY 2 where a mode allows a
/// second) or the SIDEARM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    #[default]
    Primary,
    Sidearm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ballistics {
    Hitscan,
    /// Each shot is a 40 mm grenade (`throwables.ron` `grenade`) flown by the host, not a hitscan bullet.
    Grenade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FireMode {
    Auto,
    Semi,
    Bolt,
    /// A pump-action: one pull, one shot, then the pump (`WeaponSpec::pump`) inside the cycle (`bolt_cycle_s`).
    Pump,
}

/// A shotgun's pellets (round 5): `count` pellets a shot, in a cone of `cone_deg` (half-angle) around the shot's
/// direction, laid out deterministically from the shot's seed ([`crate::weapon::pellet_dir`]). The damage numbers
/// are per pellet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PelletSpec {
    pub count: u8,
    pub cone_deg: f32,
}

/// A pump-action's cycle: the pump is worked `delay_s` after the shot (the event its sound and animation follow);
/// the next shot waits for the whole cycle (`bolt_cycle_s`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PumpSpec {
    pub delay_s: f32,
}

/// A tube magazine loaded shell by shell (round 5): a reload opens the gate (`open_s`), then loads a shell every
/// `shell_s` from the pouches until the tube is full, the pouches are empty, or the trigger is pulled (the shot
/// goes off at once if a shell is in).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TubeSpec {
    pub open_s: f32,
    pub shell_s: f32,
}

/// A beam's heat (the LF-3 Lanternfish, design/systems/NEW_GUNS.md): every shot (a beam pulse) adds
/// `1 / shots_to_overheat`; the shot that fills it overheats the gun, which then vents for `vent_s` (no fire, the heat
/// draining to nothing over the vent). Off the trigger the heat waits `cool_delay_s`, then falls `cool_per_s` (a full
/// gun in `1 / cool_per_s` s). The player never sees a number: the gun's glow and sound give a coarse level
/// ([`crate::weapon::HeatLevel`]), like the mag check's estimate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatSpec {
    pub shots_to_overheat: u16,
    pub cool_delay_s: f32,
    pub cool_per_s: f32,
    pub vent_s: f32,
}

impl HeatSpec {
    /// Heat one shot adds (a full gun is 1).
    pub fn per_shot(&self) -> f32 {
        1.0 / self.shots_to_overheat.max(1) as f32
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponSpec {
    pub id: String,
    pub name: String,
    pub cls: WeaponClass,
    pub ballistics: Ballistics,
    pub damage: f32,
    /// (range m, damage) points, linearly interpolated; beyond the last point damage is `min_damage`.
    pub falloff: Vec<(f32, f32)>,
    pub min_damage: f32,
    pub max_range_m: f32,
    pub zone_mult: ZoneTable<f32>,
    pub rpm: f32,
    /// Fire rate multiplier while aiming down sights.
    #[serde(default = "one")]
    pub ads_rpm_mult: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bolt_cycle_s: Option<f32>,
    pub fire_modes: Vec<FireMode>,
    pub mag_default: String,
    pub reload_tactical_s: f32,
    pub reload_empty_s: f32,
    pub reload_fast_drop_s: f32,
    pub mag_check_s: f32,
    pub equip_s: f32,
    pub holster_s: f32,
    pub ads_s: f32,
    pub sprint_to_fire_s: f32,
    /// Speed multiplier for carrying the gun. Aiming and firing never slow you (user direction 2026-10-08).
    pub move_mult_held: f32,
    pub spread_deg: SpreadSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sway: Option<SwaySpec>,
    /// A fixed, non-random hip-fire sway (playtest round 4: "warden can have penalty"). None: hip fire goes exactly
    /// where the crosshair is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hip_sway: Option<HipSwaySpec>,
    pub recoil: RecoilSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<ScopeSpec>,
    /// A shotgun's pellets (round 5); none: one bullet a shot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pellets: Option<PelletSpec>,
    /// A pump-action's pump (round 5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pump: Option<PumpSpec>,
    /// A tube magazine loaded shell by shell (round 5); none: magazines swap whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tube: Option<TubeSpec>,
    /// A beam's heat (new guns: the LF-3 Lanternfish); none: the gun never overheats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heat: Option<HeatSpec>,
    /// Out of the game for now (DIRECTION_LOG: the SMG is removed for now): no loadout screen, preset, bot or
    /// default offers it and the host refuses it, but its tuning stays so it can come back by clearing this.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// The weapon slot it goes in: a main gun (the default) or a sidearm.
    #[serde(default)]
    pub slot: SlotKind,
    /// How far its shot is heard (m; bots' hearing, ENEMIES A4). None: `bots.ron` `hearing.gun_default_m`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_m: Option<f32>,
    /// Part slots this gun may leave empty besides `attachments.ron` `optional` (a pistol's optic: it aims down its
    /// iron sights).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_parts: Vec<AttachmentCategory>,
}

impl WeaponSpec {
    pub fn is_sidearm(&self) -> bool {
        self.slot == SlotKind::Sidearm
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Most pellets a shot can fire (the host's claim keeps one bit per pellet).
pub const MAX_PELLETS: u8 = 16;

fn one() -> f32 {
    1.0
}

/// Ammo is picked per loadout as a type and a tier; the weapon class sets the baseline.
///
/// `pen` is a shield-damage multiplier per shield grade (user direction): a covered arc takes
/// `damage x pen[tier]`, zone HP takes nothing until the arc is down, and the bullet that breaks an arc
/// carries its leftover (converted back by `/ pen`) on to HP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmmoFile {
    /// Upper limit on the broken-limb -> torso spill factor after `spill_mult`.
    pub spill_cap: f32,
    pub classes: BTreeMap<WeaponClass, AmmoClassSpec>,
    pub types: BTreeMap<AmmoKind, AmmoTypeSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmmoClassSpec {
    /// Baseline shield-damage multiplier against a shield of tier 1..4 (1.0 = normal).
    pub pen: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AmmoKind {
    Standard,
    ArmorPiercing,
    Shrapnel,
    Rip,
    Slug,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmmoTypeSpec {
    /// Short label (chips, the reload wheel): `STD`, `AP`; the tier numeral is added for multi-tier types.
    pub label: String,
    /// Long name for the Loadout screen (`STANDARD`, `AP`); empty = the label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// One line for the Loadout screen's ammo picker.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub blurb: String,
    /// Weapon classes that can load this type (empty = all).
    #[serde(default)]
    pub only: Vec<WeaponClass>,
    /// Weapon classes that can never load it (new guns: an energy cell is not a cartridge, so no AP or Shrapnel).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<WeaponClass>,
    /// False for NPC-only rounds (Shrapnel is meant for bots and bosses in the extraction mode).
    #[serde(default = "yes")]
    pub player_loadout: bool,
    /// Ammo tiers I, II, III (some types have fewer).
    pub tiers: Vec<AmmoTierSpec>,
}

fn yes() -> bool {
    true
}

impl AmmoTypeSpec {
    /// A gun of `class` can load this type (`only`, `except`).
    pub fn loads(&self, class: WeaponClass) -> bool {
        (self.only.is_empty() || self.only.contains(&class)) && !self.except.contains(&class)
    }
}

/// Bleeding from fragments: per stack on the hit zone, until treated; treatment leaves a residual
/// trickle that lasts until respawn ("cannot be removed fully").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BleedSpec {
    pub hp_per_s: f32,
    pub max_stacks: u8,
    pub residual_hp_per_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AmmoTierSpec {
    /// Multiplies the class shield-damage multiplier.
    pub pen_mult: f32,
    /// Multiplies the bullet's damage (shield and HP).
    pub damage_mult: f32,
    /// Multiplies damage that reaches zone HP.
    pub flesh_mult: f32,
    /// Multiplies the broken-limb -> torso spill factors (capped by `spill_cap`).
    pub spill_mult: f32,
    /// Chance that a hit on a covered arc ignores the shield entirely.
    pub bypass_chance: f32,
    pub bleed: Option<BleedSpec>,
    /// Points against the deathmatch loadout budget, paid once for the loadout's one ammo type.
    pub gear_cost: u32,
    /// A shotgun round's pellets, in place of the gun's (a slug: one); none: the gun's.
    pub pellets: Option<u8>,
    /// Stretches the gun's falloff ranges (a slug carries its damage further); 1: as the gun's.
    pub range_mult: f32,
}

impl Default for AmmoTierSpec {
    fn default() -> Self {
        Self {
            pen_mult: 1.0,
            damage_mult: 1.0,
            flesh_mult: 1.0,
            spill_mult: 1.0,
            bypass_chance: 0.0,
            bleed: None,
            gear_cost: 0,
            pellets: None,
            range_mult: 1.0,
        }
    }
}

/// What a loadout loads: e.g. `AmmoChoice { kind: ArmorPiercing, tier: 2 }` = AP II.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AmmoChoice {
    pub kind: AmmoKind,
    pub tier: u8,
}

impl AmmoChoice {
    pub const STANDARD: AmmoChoice = AmmoChoice { kind: AmmoKind::Standard, tier: 1 };
}

/// A resolved round for one weapon class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmmoSpec {
    pub choice: AmmoChoice,
    pub label: String,
    /// Shield-damage multiplier against a shield of tier 1..4.
    pub pen: [f32; 4],
    pub damage_mult: f32,
    pub flesh_mult: f32,
    /// Broken-limb -> torso spill multiplier, and the cap on the result.
    pub spill_mult: f32,
    pub spill_cap: f32,
    pub bypass_chance: f32,
    pub bleed: Option<BleedSpec>,
    pub gear_cost: u32,
    pub player_loadout: bool,
    /// Pellets a shot of this round fires, in place of the gun's (a slug: one).
    pub pellets: Option<u8>,
    /// Falloff ranges stretched by this (a slug: further).
    pub range_mult: f32,
}

impl AmmoSpec {
    /// Shield-damage multiplier against an arc of `tier` (tier 0 = no arc).
    pub fn pen_for_tier(&self, tier: u8) -> f32 {
        match tier {
            0 => 1.0,
            t => self.pen[(t.min(4) - 1) as usize],
        }
    }

    /// The spill factors this round uses for broken limbs.
    pub fn spill(&self, base: &SpillToTorso) -> SpillToTorso {
        SpillToTorso {
            arms: (base.arms * self.spill_mult).min(self.spill_cap),
            legs: (base.legs * self.spill_mult).min(self.spill_cap),
        }
    }
}

const ROMAN: [&str; 4] = ["I", "II", "III", "IV"];

/// A tier as a roman numeral (1 = I).
pub fn roman(tier: u8) -> &'static str {
    ROMAN[(tier.clamp(1, 4) - 1) as usize]
}

impl AmmoFile {
    /// The long name of an ammo choice: `STANDARD`, `AP II`, `SLUG I` (the numeral only for types with more
    /// than one tier).
    pub fn long_name(&self, choice: AmmoChoice) -> Option<String> {
        let ty = self.types.get(&choice.kind)?;
        let base = if ty.name.is_empty() { &ty.label } else { &ty.name };
        Some(if ty.tiers.len() > 1 { format!("{base} {}", roman(choice.tier)) } else { base.clone() })
    }

    pub fn resolve(&self, class: WeaponClass, choice: AmmoChoice) -> Option<AmmoSpec> {
        let base = self.classes.get(&class)?;
        let ty = self.types.get(&choice.kind)?;
        if !ty.loads(class) {
            return None;
        }
        let tier = ty.tiers.get((choice.tier as usize).checked_sub(1)?)?;
        let pen = base.pen.map(|p| (p * tier.pen_mult).max(0.0));
        let label = if ty.tiers.len() > 1 { format!("{} {}", ty.label, roman(choice.tier)) } else { ty.label.clone() };
        Some(AmmoSpec {
            choice,
            label,
            pen,
            damage_mult: tier.damage_mult,
            flesh_mult: tier.flesh_mult,
            spill_mult: tier.spill_mult,
            spill_cap: self.spill_cap,
            bypass_chance: tier.bypass_chance,
            bleed: tier.bleed,
            gear_cost: tier.gear_cost,
            player_loadout: ty.player_loadout,
            pellets: tier.pellets,
            range_mult: tier.range_mult,
        })
    }
}

/// Random spread (cone half-angles, degrees) while moving: the bloom on top of the fixed recoil pattern (user
/// direction 2026-10-08, DIRECTION_LOG 17). Standing still (on the ground, under `move_threshold_frac` of jog
/// speed, any stance) a gun has no random spread at all, hip or aimed: the pattern is the whole story. Moving, hip
/// fire opens with speed and state (walk < jog < sprint, and the slide, air, zipline and jetpack floors) and with
/// sustained fire; aimed, the same cone is scaled down to `ads_move_mult`, so aimed shots stay accurate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpreadSpec {
    /// On the ground below this fraction of jog speed counts as standing still: no random spread.
    pub move_threshold_frac: f32,
    /// Crouched (on the ground), the moving cone and its bloom are this much tighter.
    pub crouch_mult: f32,
    /// Hip-fire cone at walking speed, at jog speed (`move_full_hip`) and at sprint speed or faster; linear in
    /// between (from 0 at `move_threshold_frac`).
    pub walk_hip: f32,
    pub move_full_hip: f32,
    pub sprint_hip: f32,
    /// Hip-fire floors in the air, in a slide, on a zipline and on the jetpack.
    pub air: f32,
    pub slide: f32,
    pub zipline: f32,
    pub jetpack: f32,
    /// Aimed (from [`crate::weapon::ADS_AIMED`]), the movement cone is the hip cone (before hip attachments) times
    /// this.
    pub ads_move_mult: f32,
    /// A random hip-fire cone even standing still (degrees; 0 for most guns, so they are exact standing still).
    /// Moving adds the movement cone on top, so moving is never better. Aimed it is gone. Playtest round 4: the
    /// Warden's no-scope is easy at 1 m and unreliable from about 5 m.
    #[serde(default)]
    pub hip_still: f32,
    /// Sustained fire while moving: each shot adds `bloom_per_shot_hip` (times how much the player moves) up to
    /// `bloom_max_hip`. Aimed, the same bloom counts at `bloom_max_ads / bloom_max_hip`.
    #[serde(default)]
    pub bloom_max_ads: f32,
    #[serde(default)]
    pub bloom_per_shot_hip: f32,
    #[serde(default)]
    pub bloom_max_hip: f32,
    /// The bloom settles at `bloom_decay_deg_per_s` (hip degrees) once no shot came for `bloom_decay_delay_s`.
    #[serde(default)]
    pub bloom_decay_delay_s: f32,
    #[serde(default)]
    pub bloom_decay_deg_per_s: f32,
}

/// From the hip the barrel drifts on a slow figure-eight that the sim clock drives (no randomness): the shot goes
/// `amp_yaw_deg * sin(wt)` right and `amp_pitch_deg * sin(2wt)` up of the view, `w = 2 pi / period_s`. Aiming
/// takes it away; the crosshair shows it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HipSwaySpec {
    pub amp_yaw_deg: f32,
    pub amp_pitch_deg: f32,
    pub period_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwaySpec {
    pub idle_amp_deg: f32,
    pub period_s: f32,
    pub hold_breath_s: f32,
    pub exhausted_mult: f32,
    pub exhausted_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeSpec {
    pub zoom_levels: Vec<f32>,
    pub glint_min_range_m: f32,
    pub glint_cone_deg: f32,
}

/// Automatic weapons follow a learnable pattern; bolt guns get one big kick per shot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RecoilSpec {
    Pattern(PatternRecoilSpec),
    Kick(KickRecoilSpec),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatternRecoilSpec {
    /// Key into `recoil_patterns.ron`.
    pub pattern: String,
    pub ads_mult: f32,
    pub hip_mult: f32,
    pub crouch_mult: f32,
    /// The pattern rewinds gradually during a pause and is back at bullet 1 this long after the last shot
    /// (`WeaponState::pattern_pos`): taps this far apart always fire bullet 1. Longer than the aimed fire interval.
    pub reset_after_s: f32,
    /// Fraction of the un-compensated climb that recovers on its own.
    pub recover_frac: f32,
    pub recover_delay_s: f32,
    pub recover_deg_per_s: f32,
    /// Purely visual camera punch per shot (does not move the aim).
    pub view_punch_visual_deg: f32,
    /// Seconds the visual punch takes to settle back (linearly). Shorter than the fire interval, so every shot
    /// reads as its own kick and the screen centre is back on the aim before the next one.
    pub view_punch_return_s: f32,
}

/// One fixed kick per shot (no randomness: the same every shot, so it can be learned).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KickRecoilSpec {
    pub kick_pitch_deg: f32,
    /// Yaw right (+) per shot.
    pub kick_yaw_deg: f32,
    pub recover_frac: f32,
    pub recover_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecoilPattern {
    pub loop_from_index: usize,
    pub kicks: Vec<PatternKick>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PatternKick {
    pub after_shot: u32,
    pub pitch: f32,
    pub yaw: f32,
}

impl RecoilPattern {
    /// Kick applied after the `shot`-th shot of a burst (1-based). Loops for long magazines.
    pub fn kick(&self, shot: u32) -> (f32, f32) {
        let n = self.kicks.len();
        if n == 0 || shot == 0 {
            return (0.0, 0.0);
        }
        let i = (shot - 1) as usize;
        let idx = if i < n {
            i
        } else {
            let lf = self.loop_from_index.min(n - 1);
            lf + (i - n) % (n - lf)
        };
        let k = self.kicks[idx];
        (k.pitch, k.yaw)
    }
}

// ---------------------------------------------------------------------------------------------- armor

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WeightClass {
    None,
    Light,
    Medium,
    Heavy,
}

impl WeightClass {
    pub fn label(self) -> &'static str {
        match self {
            WeightClass::None => "NONE",
            WeightClass::Light => "LIGHT",
            WeightClass::Medium => "MEDIUM",
            WeightClass::Heavy => "HEAVY",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeightEffects {
    #[serde(rename = "move")]
    pub move_mult: f32,
    pub accel: f32,
    pub fuel: f32,
    pub slide_boost: f32,
    pub mantle: f32,
    pub energy_per_min: f32,
    pub cells: u8,
}

/// Health zones and what a weight class does to movement (`armor.ron`). The shield is `shield.ron`
/// ([`crate::shield`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArmorFile {
    pub zone_hp: ZoneTable<f32>,
    pub weight_effects: BTreeMap<WeightClass, WeightEffects>,
}

impl ArmorFile {
    pub fn effects(&self, wc: WeightClass) -> WeightEffects {
        self.weight_effects[&wc]
    }
}

// ---------------------------------------------------------------------------------------------- attachments

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentCategory {
    Optic,
    Stock,
    Mag,
    Under,
    Side,
    /// The muzzle (round 5): suppressors, compensators and the shotgun's chokes. It took the front shield's slot
    /// (the shield is gone: "it makes no sense").
    Muzzle,
}

impl AttachmentCategory {
    /// Slot order on the Loadout screen.
    pub const ALL: [AttachmentCategory; 6] = [
        AttachmentCategory::Optic,
        AttachmentCategory::Stock,
        AttachmentCategory::Mag,
        AttachmentCategory::Under,
        AttachmentCategory::Side,
        AttachmentCategory::Muzzle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AttachmentCategory::Optic => "OPTIC",
            AttachmentCategory::Stock => "STOCK",
            AttachmentCategory::Mag => "MAG",
            AttachmentCategory::Under => "UNDER",
            AttachmentCategory::Side => "SIDE",
            AttachmentCategory::Muzzle => "MUZZLE",
        }
    }
}

/// An optic's magnification: one fixed zoom (`3.0`), or a variable optic's range (`[6.0, 12.0]`, min and
/// max) that the player scrolls through smoothly while aiming (the client's `scope_zoom`; the zoom is local
/// only, so it never reaches the wire or the simulation).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Zoom {
    Fixed(f32),
    Variable([f32; 2]),
}

impl Zoom {
    /// The lowest and highest zoom (the same for a fixed optic).
    pub fn range(self) -> (f32, f32) {
        match self {
            Zoom::Fixed(v) => (v, v),
            Zoom::Variable([lo, hi]) => (lo, hi),
        }
    }

    /// A scroll-to-zoom optic.
    pub fn is_variable(self) -> bool {
        matches!(self, Zoom::Variable(_))
    }

    /// `z` held inside the optic's range.
    pub fn clamp(self, z: f32) -> f32 {
        let (lo, hi) = self.range();
        if z.is_finite() { z.clamp(lo, hi) } else { lo }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachmentsFile {
    pub attachments: Vec<AttachmentSpec>,
    /// Categories a loadout may leave empty (the Loadout screen offers NONE); the others always hold a part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional: Vec<AttachmentCategory>,
    /// Old ids that now name another part (round 5: the brace, angled and stub grips became the shared T3, T2 and
    /// T1 rail grips): a saved loadout or preset with an old id opens with the new part.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub renamed: BTreeMap<String, String>,
    /// Guns that take no MAG EXTENDER (besides every gun with heat): their magazine is no box to extend.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extender_never: Vec<String>,
}

impl AttachmentsFile {
    pub fn is_optional(&self, cat: AttachmentCategory) -> bool {
        self.optional.contains(&cat)
    }
}

/// Every modifier is a multiplier on the base weapon stat; `None` means 1.0.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Modifiers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_time: Option<f32>,
    #[serde(rename = "move", skip_serializing_if = "Option::is_none")]
    pub move_mult: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sway: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recoil_v: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recoil_h: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hip_spread: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reload: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprint_to_fire: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cone: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachmentSpec {
    pub id: String,
    pub cat: AttachmentCategory,
    pub fits: Vec<String>,
    /// Display name (`ANGLED GRIP`, `30-RND STANAG`); empty = the id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Short name for tight spots (the preview hotspot tags); empty = the name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub short: String,
    /// One line for the Loadout screen's attachment list.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub blurb: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<Zoom>,
    /// A variable optic's zoom for a player who has never scrolled it (none: its lowest). Each player's own
    /// last zoom per optic is kept in their settings file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom_default: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_for: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    /// What the part does besides its stat multipliers (a beam others see, a deploy, a glint), as the Loadout
    /// screen lists it. The zoom is listed from `zoom`, not here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<PartEffect>,
    /// A laser (D2): the Laser key (V) turns it on and off, and its `hip_spread` counts only while it is on. Its
    /// other stats are the part's weight and always count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub laser: bool,
    /// An underbarrel grenade launcher (the UGL-40): the Underbarrel key fires 40 mm grenades, `throwables.ron`
    /// `grenade.ugl` of them per life. Its stats are the part's weight.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub launcher: bool,
    /// The gear tier (round 5): 1 a small step, 2 a clear one, 3 a dramatic one. A tiered part costs
    /// `rules.ron` `deathmatch_loadout.tier_points` in team deathmatch and free-for-all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<u8>,
    /// A suppressor (round 5): no muzzle flash, a quieter shot heard over a shorter range (`sounds.ron` per gun
    /// `suppressed`), a dimmer tracer (`tracer`). It never hides the hit sound or the kill feed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suppressor: bool,
    /// How the shot shows to everyone, as multipliers (none: 1): the muzzle flash's size (a suppressor's is 0, a heavy
    /// compensator's bigger), the tracer's brightness and the shot's loudness. Visual and audio only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flash: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracer: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loudness: Option<f32>,
    /// A MAG EXTENDER (the battle royale's magazine-size upgrade; design/systems/BR_MAG_UPGRADE.md): the gun's own
    /// magazine holds this share of its default magazine more (rounded, at least one round). It fits no gun in a
    /// loadout (`fits` is empty): only a loose-rounds inventory fits it (`inventory::extender`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extender: Option<f32>,
    // Not `#[serde(flatten)]`: RON cannot deserialise flattened structs reliably.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ads_time: Option<f32>,
    #[serde(default, rename = "move", skip_serializing_if = "Option::is_none")]
    pub move_mult: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sway: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recoil_v: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recoil_h: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hip_spread: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reload: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprint_to_fire: Option<f32>,
    /// A shotgun's pellet cone (the chokes): a multiplier on the gun's `pellets.cone_deg`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cone: Option<f32>,
}

/// Something an attachment does that is not a stat multiplier: display copy for the Loadout screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartEffect {
    pub text: String,
    /// Promised by the part but not in the game yet: the Loadout screen says so instead of hiding it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_yet: bool,
}

impl AttachmentSpec {
    /// The display name (the id when the data has none).
    pub fn display_name(&self) -> &str {
        if self.name.is_empty() { &self.id } else { &self.name }
    }

    /// The short display name.
    pub fn short_name(&self) -> &str {
        if self.short.is_empty() { self.display_name() } else { &self.short }
    }

    /// The zoom the optic starts at: a fixed optic's zoom, a variable one's `zoom_default` (inside its range)
    /// or its lowest; 1 for a part with no zoom.
    pub fn start_zoom(&self) -> f32 {
        match self.zoom {
            Some(z) => z.clamp(self.zoom_default.unwrap_or(z.range().0)),
            None => 1.0,
        }
    }

    /// A scroll-to-zoom optic's range (min, max).
    pub fn zoom_range(&self) -> Option<(f32, f32)> {
        self.zoom.filter(|z| z.is_variable()).map(Zoom::range)
    }

    pub fn modifiers(&self) -> Modifiers {
        Modifiers {
            ads_time: self.ads_time,
            move_mult: self.move_mult,
            sway: self.sway,
            recoil_v: self.recoil_v,
            recoil_h: self.recoil_h,
            hip_spread: self.hip_spread,
            reload: self.reload,
            sprint_to_fire: self.sprint_to_fire,
            cone: self.cone,
        }
    }

    /// How a shot through this part shows and sounds (see [`ShotSignature`]).
    pub fn signature(&self) -> ShotSignature {
        ShotSignature {
            suppressed: self.suppressor,
            flash: if self.suppressor { 0.0 } else { self.flash.unwrap_or(1.0) },
            tracer: self.tracer.unwrap_or(1.0),
            loudness: self.loudness.unwrap_or(1.0),
            beam: false,
        }
    }
}

/// How a gun's shots show and sound to everyone, from its parts (round 5): a suppressor hides the flash, quiets the
/// shot and dims the tracer; a heavy compensator flashes bigger and is louder. Visual and audio only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShotSignature {
    pub suppressed: bool,
    /// The muzzle flash's size (0: none).
    pub flash: f32,
    /// The tracer's brightness.
    pub tracer: f32,
    /// The shot's volume.
    pub loudness: f32,
    /// An energy beam's pulse (a gun with `heat`, NEW_GUNS.md): it draws as a beam from muzzle to hit, not a
    /// flying streak, with a spark where it lands.
    pub beam: bool,
}

impl Default for ShotSignature {
    fn default() -> Self {
        Self { suppressed: false, flash: 1.0, tracer: 1.0, loudness: 1.0, beam: false }
    }
}

impl ShotSignature {
    /// The signature of a gun with these parts: every part's multipliers; any suppressor suppresses.
    pub fn of<'a>(parts: impl IntoIterator<Item = &'a AttachmentSpec>) -> Self {
        parts.into_iter().map(AttachmentSpec::signature).fold(Self::default(), |a, b| ShotSignature {
            suppressed: a.suppressed || b.suppressed,
            flash: a.flash * b.flash,
            tracer: a.tracer * b.tracer,
            loudness: a.loudness * b.loudness,
            beam: a.beam || b.beam,
        })
    }
}

/// Product of all attachment multipliers on one weapon (1.0 = unchanged).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModifierTotals {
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

impl Default for ModifierTotals {
    fn default() -> Self {
        Self {
            ads_time: 1.0,
            move_mult: 1.0,
            sway: 1.0,
            recoil_v: 1.0,
            recoil_h: 1.0,
            hip_spread: 1.0,
            reload: 1.0,
            sprint_to_fire: 1.0,
            cone: 1.0,
        }
    }
}

impl ModifierTotals {
    pub fn combine<'a>(mods: impl IntoIterator<Item = &'a AttachmentSpec>) -> Self {
        let mut t = Self::default();
        for a in mods {
            let m = a.modifiers();
            t.ads_time *= m.ads_time.unwrap_or(1.0);
            t.move_mult *= m.move_mult.unwrap_or(1.0);
            t.sway *= m.sway.unwrap_or(1.0);
            t.recoil_v *= m.recoil_v.unwrap_or(1.0);
            t.recoil_h *= m.recoil_h.unwrap_or(1.0);
            t.hip_spread *= m.hip_spread.unwrap_or(1.0);
            t.reload *= m.reload.unwrap_or(1.0);
            t.sprint_to_fire *= m.sprint_to_fire.unwrap_or(1.0);
            t.cone *= m.cone.unwrap_or(1.0);
        }
        t
    }
}

// ---------------------------------------------------------------------------------------------- movement

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MovementSpec {
    pub capsule: CapsuleSpec,
    pub eye_height: EyeHeightSpec,
    pub speed: SpeedSpec,
    pub ground: GroundSpec,
    pub air: AirSpec,
    pub fall_damage: FallDamageSpec,
    pub slide: SlideSpec,
    pub mantle: MantleSpec,
    pub jetpack: JetpackSpec,
    pub zipline: ZiplineSpec,
    pub noise_radius_m: NoiseSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapsuleSpec {
    pub radius: f32,
    pub height_stand: f32,
    pub height_crouch: f32,
    pub height_slide: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EyeHeightSpec {
    pub stand: f32,
    pub crouch: f32,
    pub slide: f32,
    pub transition_s: f32,
    /// How far (metres) the eye stays from any wall, ceiling or floor: the eye's height is held down under a
    /// low ceiling (a slide under a garage roller eases the eye down slower than the head goes under), so the
    /// view and the shots never start inside a wall. At least the camera's near-plane corner distance.
    pub clearance: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedSpec {
    pub walk: f32,
    pub jog: f32,
    pub sprint: f32,
    pub crouch: f32,
    pub backpedal_mult: f32,
    pub sprint_max_angle_deg: f32,
    /// A sprint lowers the gun only once it has been idle this long after its last shot (fire, aim and mag checks
    /// keep it up while they last), so semi-auto taps on the run do not bounce it up and down.
    pub sprint_gun_hold_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundSpec {
    pub accel: f32,
    pub decel: f32,
    pub counter_strafe_extra_decel: f32,
    pub step_height: f32,
    pub max_slope_deg: f32,
    pub ground_snap: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirSpec {
    pub gravity: f32,
    pub jump_height: f32,
    pub jump_v0: f32,
    pub coyote_s: f32,
    pub jump_buffer_s: f32,
    pub air_accel: f32,
    pub air_wish_speed: f32,
    /// Strafe jumping builds speed up to this (m/s); past it, air control only turns the speed.
    pub air_strafe_max_speed: f32,
    pub terminal_speed: f32,
    pub max_horizontal_speed: f32,
    pub max_horizontal_speed_boosted: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallDamageSpec {
    pub free_drop_m: f32,
    pub legs_hp_per_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlideSpec {
    pub min_entry_speed: f32,
    /// A slide starts only while moving within this angle of where the player faces (no backward or
    /// sideways slides from a crouch-strafe).
    pub entry_max_angle_deg: f32,
    pub boost: f32,
    pub boost_cooldown_s: f32,
    pub friction: f32,
    pub end_speed: f32,
    pub downhill_min_deg: f32,
    pub max_speed: f32,
    pub jump_keep_frac: f32,
    pub steer_deg_per_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MantleSpec {
    pub min_ledge: f32,
    pub max_ledge: f32,
    pub low_max: f32,
    pub time_low_s: f32,
    pub time_high_s: f32,
    pub probe_forward: f32,
    pub min_ledge_depth: f32,
    pub min_headroom: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JetpackSpec {
    pub fuel_s: f32,
    pub kick_up_mps: f32,
    pub kick_cost_s: f32,
    pub min_fuel_frac: f32,
    pub thrust: f32,
    pub climb_cap: f32,
    pub air_accel: f32,
    pub horizontal_cap: f32,
    pub regen_delay_s: f32,
    pub regen_full_s: f32,
    pub fade_band_m: BTreeMap<WeightClass, (f32, f32)>,
    pub max_rise_m: BTreeMap<WeightClass, f32>,
    pub fire_spread_add_deg: f32,
    pub ads_allowed: bool,
}

impl JetpackSpec {
    /// Fade band for a weight class (no shield tank uses the Light band).
    pub fn fade_band(&self, wc: WeightClass) -> (f32, f32) {
        let wc = if wc == WeightClass::None { WeightClass::Light } else { wc };
        self.fade_band_m.get(&wc).copied().unwrap_or((4.0, 5.0))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZiplineSpec {
    pub attach_radius: f32,
    pub snap_s: f32,
    pub speed_flat: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub accel_s: f32,
    pub detach_keep_frac: f32,
    pub detach_up: f32,
    pub end_hop_up: f32,
    pub reattach_block_s: f32,
    /// A ride ends this far plus the capsule radius short of each anchor (and short of anything solid on the line).
    pub end_clearance: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoiseSpec {
    pub walk: f32,
    pub crouch: f32,
    pub jog: f32,
    pub sprint: f32,
    pub slide: f32,
    pub land: f32,
    pub jet_start: f32,
    pub jet_loop: f32,
    pub zipline: f32,
    pub mantle: f32,
    pub reload: f32,
    pub mag_check: f32,
    pub heavy_mult: f32,
    pub kestrel_mult: f32,
}

// ---------------------------------------------------------------------------------------------- combat, hitboxes, rules, net

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatSpec {
    pub wounded: WoundedSpec,
    pub broken_arms: BrokenArmsSpec,
    pub broken_legs: BrokenLegsSpec,
    pub shot_validation: ShotValidationSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WoundedSpec {
    pub tag_slow_frac: f32,
    pub tag_slow_s: f32,
    pub aim_punch_hp_deg: f32,
    pub aim_punch_shield_deg: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokenArmsSpec {
    pub sway_mult: f32,
    pub ads_time_mult: f32,
    pub recoil_mult: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokenLegsSpec {
    pub move_mult: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotValidationSpec {
    pub history_s: f32,
    pub max_rewind_s: f32,
    pub hitbox_inflate_m: f32,
    pub hitbox_inflate_per_speed_s: f32,
    pub aim_tolerance_deg: f32,
    /// How long a claim waits for the host to simulate the shot it names before it is dropped.
    pub claim_wait_s: f32,
    /// A shooter who died still lands the shots they fired this long before their death.
    pub dead_shooter_grace_s: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HitboxFile {
    /// The standard body's boxes (profile `standard`).
    pub boxes: Vec<HitboxSpec>,
    /// Other bodies' hitboxes (a frame's `hitbox`, `frames.ron`): profile `i` here is body `i + 1`
    /// ([`crate::hitbox::Pose::body`]).
    #[serde(default)]
    pub profiles: Vec<HitboxProfile>,
}

/// A body's hitbox profile: the standard boxes scaled about the feet, or boxes of its own (scaled too).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HitboxProfile {
    pub id: String,
    /// Width (x), height (y) and depth (z) scale of every box's centre and half size.
    pub scale: (f32, f32, f32),
    /// Boxes of its own (a body shaped differently); empty: the standard boxes.
    #[serde(default)]
    pub boxes: Vec<HitboxSpec>,
    /// Its boxes crouched and sliding, fitted to the model in that stance; empty: `boxes`, their height scaled.
    #[serde(default)]
    pub crouch: Vec<HitboxSpec>,
    #[serde(default)]
    pub slide: Vec<HitboxSpec>,
    /// More room the host allows a claimed hit (the arms out on a gun, up or down with the look), standing.
    #[serde(default)]
    pub reach: Vec<HitboxSpec>,
    /// Its boxes on the bones of the drawn body, which the shooter's own game tests (`render/hit_bones.rs`).
    #[serde(default)]
    pub bones: Vec<BoneBox>,
}

/// A hitbox carried by a bone, in the bone's own space (metres).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoneBox {
    pub zone: Zone,
    pub bone: String,
    pub center: (f32, f32, f32),
    pub half: (f32, f32, f32),
}

/// The standard hitbox profile's id (`hitboxes.ron` `boxes`).
pub const STANDARD_HITBOX: &str = "standard";

impl HitboxFile {
    /// Body number of profile `id` (0: `standard`).
    pub fn body_index(&self, id: &str) -> Option<u8> {
        if id == STANDARD_HITBOX {
            return Some(0);
        }
        let i = self.profiles.iter().position(|p| p.id == id)?;
        u8::try_from(i + 1).ok()
    }

    /// Body `body`'s boxes and their scale (an unknown body: the standard boxes).
    pub fn body(&self, body: u8) -> (&[HitboxSpec], (f32, f32, f32)) {
        match body.checked_sub(1).and_then(|i| self.profiles.get(i as usize)) {
            Some(p) if p.boxes.is_empty() => (&self.boxes, p.scale),
            Some(p) => (&p.boxes, p.scale),
            None => (&self.boxes, (1.0, 1.0, 1.0)),
        }
    }

    fn profile(&self, body: u8) -> Option<&HitboxProfile> {
        self.profiles.get(body.checked_sub(1)? as usize)
    }

    /// Body `body`'s own boxes for a stance, when it has them (they are not scaled by the stance's height).
    pub fn stance(&self, body: u8, stance: crate::movement::Stance) -> Option<&[HitboxSpec]> {
        let p = self.profile(body)?;
        let own = match stance {
            crate::movement::Stance::Stand => return None,
            crate::movement::Stance::Crouch => &p.crouch,
            crate::movement::Stance::Slide => &p.slide,
        };
        (!own.is_empty()).then_some(own)
    }

    /// Body `body`'s boxes on the drawn body's bones (none: a profile without them).
    pub fn bones(&self, body: u8) -> &[BoneBox] {
        self.profile(body).map_or(&[], |p| &p.bones)
    }

    /// The extra room the host allows a claimed hit on body `body`.
    pub fn reach(&self, body: u8) -> &[HitboxSpec] {
        self.profile(body).map_or(&[], |p| &p.reach)
    }

    /// Profile ids once each (none `standard`), positive finite scales, and own boxes with a head and a torso.
    pub fn validate(&self) -> Result<(), String> {
        let has = |boxes: &[HitboxSpec], z: Zone| boxes.iter().any(|b| b.zone == z);
        if !has(&self.boxes, Zone::Head) || !has(&self.boxes, Zone::Torso) {
            return Err("hitboxes.ron: the standard boxes need a head and a torso".into());
        }
        if self.profiles.len() >= u8::MAX as usize {
            return Err("hitboxes.ron: too many profiles".into());
        }
        for (i, p) in self.profiles.iter().enumerate() {
            let named = !p.id.is_empty() && p.id != STANDARD_HITBOX && !self.profiles[..i].iter().any(|o| o.id == p.id);
            let (x, y, z) = p.scale;
            let scaled = [x, y, z].iter().all(|s| s.is_finite() && *s > 0.0 && *s <= 2.0);
            let shaped = p.boxes.is_empty() || (has(&p.boxes, Zone::Head) && has(&p.boxes, Zone::Torso));
            if !named || !scaled || !shaped {
                return Err(format!(
                    "hitboxes.ron profile {}: an id of its own (not standard), scales within (0, 2], and own boxes \
                     with a head and a torso",
                    p.id
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HitboxSpec {
    pub zone: Zone,
    pub center: (f32, f32, f32),
    pub half: (f32, f32, f32),
    /// A raised claw guard's box (SCRAP CLAW's `claw_guard` profile): a bullet from the front that meets it first is
    /// blocked ([`crate::hitbox::guard_blocks`]); from the side or behind it is its zone.
    #[serde(default)]
    pub guard: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulesFile {
    pub tdm: TdmRules,
    /// Free-for-all deathmatch on Showhome: everyone against everyone (user direction 2026-10-08).
    pub ffa: FfaRules,
    /// The battle royale (DIRECTION_LOG 40): its seats and assists; no respawns, no score limit, no clock (the circle
    /// is its clock; `battle_royale.ron` has the rest).
    pub br: TdmRules,
    /// FRONTLINE (DIRECTION_LOG 50): the tug of war's seats, respawn, protection, kill refill and throwables; no score
    /// limit (the posts decide it; `frontline.ron` has the rest).
    pub frontline: TdmRules,
    /// The loadout of team deathmatch and free-for-all (see [`RulesFile::fixed_loadout`]).
    pub deathmatch_loadout: DeathmatchLoadout,
    /// Kill streaks in team deathmatch and free-for-all (item 9c2, see [`crate::streak`]).
    pub streaks: crate::streak::StreakRules,
    pub rulesets: Rulesets,
    pub default_loadout: LoadoutSpec,
    /// Throwables every life starts with in the gun range (practice).
    #[serde(default)]
    pub range_throwables: crate::throwable::ThrowKit,
    /// The ranges of the match settings the host edits in a deathmatch lobby (item C, see [`MatchSettings`]).
    pub lobby_settings: LobbySettingRanges,
    /// What each deathmatch variant changes (the host's VARIANT in the lobby; Standard changes nothing).
    #[serde(default)]
    pub variants: BTreeMap<Variant, VariantRules>,
    /// Which weapon slots each mode carries, and the extra guns' magazines (weapon slots round).
    pub weapon_slots: WeaponSlotRules,
    /// Which modes have the minimap and what it may show: teammates, extracts, spawn areas, enemy gunfire pings
    /// (see [`crate::minimap`]).
    #[serde(default)]
    pub minimap: crate::minimap::MinimapRules,
    /// Where players (re)spawn in free-for-all and team deathmatch: the line-of-sight check, the distances and weights,
    /// and how a map without its own free-for-all points gets them (see [`crate::spawn_pick`]).
    #[serde(default)]
    pub spawn_pick: crate::spawn_pick::SpawnPickRules,
}

/// The weapon slots a mode lets a loadout fill besides the PRIMARY.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotRule {
    /// A second main gun (PRIMARY 2).
    pub primary2: bool,
    /// A SIDEARM.
    pub sidearm: bool,
}

/// `rules.ron` `weapon_slots`: per mode, and for the extraction mode to come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponSlotRules {
    pub tdm: SlotRule,
    pub ffa: SlotRule,
    pub range: SlotRule,
    /// The extraction mode (not playable yet): two main guns and a sidearm.
    pub extraction: SlotRule,
    /// The battle royale: what a frame finds goes in two main gun slots and the sidearm.
    pub br: SlotRule,
    pub frontline: SlotRule,
    /// Magazines a sidearm carries (all with the loadout's ammo where the pistol can load it, else standard).
    pub sidearm_mags: u8,
    /// Magazines a second main gun carries (the same rule).
    pub primary2_mags: u8,
}

impl WeaponSlotRules {
    /// The slots of a match in `mode`; an extraction raid (whatever mode it is hosted in) has its own.
    pub fn carried(&self, mode: Mode, raid: bool) -> SlotRule {
        if raid { self.extraction } else { self.get(mode) }
    }

    pub fn get(&self, mode: Mode) -> SlotRule {
        match mode {
            // The campaign takes team deathmatch's.
            Mode::Tdm | Mode::Campaign => self.tdm,
            Mode::Ffa => self.ffa,
            Mode::Range => self.range,
            Mode::Br => self.br,
            Mode::Frontline => self.frontline,
        }
    }
}

/// What a mode switches on. Team deathmatch is the gunplay and netcode test bed: per-region shields and
/// health, but no status effects, and only the high-end items that heal every region or every arc at once.
/// The gun range runs the full extraction rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ruleset {
    /// Bleeds (from Shrapnel) tick until treated.
    pub bleeding: bool,
    /// A limb at 0 HP is broken: broken legs slow you, broken arms hurt aim and recoil. Off, a limb at 0 HP
    /// still spills damage into the torso; it just carries no penalty.
    pub injuries: bool,
    /// Items that treat one region can be used. Off, only whole-body items.
    pub regional_items: bool,
}

impl Ruleset {
    /// The full rules (extraction mode).
    pub const FULL: Ruleset = Ruleset { bleeding: true, injuries: true, regional_items: true };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rulesets {
    pub tdm: Ruleset,
    pub ffa: Ruleset,
    pub range: Ruleset,
    pub br: Ruleset,
    pub frontline: Ruleset,
}

impl Rulesets {
    pub fn get(&self, mode: Mode) -> Ruleset {
        match mode {
            // The campaign takes team deathmatch's.
            Mode::Tdm | Mode::Campaign => self.tdm,
            Mode::Ffa => self.ffa,
            Mode::Range => self.range,
            Mode::Br => self.br,
            Mode::Frontline => self.frontline,
        }
    }
}

/// The game modes of the slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mode {
    /// Team deathmatch on Showhome.
    Tdm,
    /// Gun range: free practice, no score, full rules.
    Range,
    /// Free-for-all deathmatch on Showhome: no teams, every other player is an enemy, most kills wins.
    Ffa,
    /// Battle royale (DIRECTION_LOG 40): solo, a drop pod, loot, a closing circle; last robot standing wins, no
    /// respawns (`battle_royale.ron`, [`crate::royale`]).
    Br,
    /// FRONTLINE (DIRECTION_LOG 50): two teams in a tug of war over a chain of posts, one live at a time; capturing it
    /// pushes the front toward the other team's end (`frontline.ron`, [`crate::frontline`]).
    Frontline,
    /// The campaign (DIRECTION_LOG 58, `design/systems/CAMPAIGN.md`): a co-op squad (team A) plays a mission from data
    /// against the mission's enemies (team B, seat bots for now; [`crate::campaign`]).
    Campaign,
}

impl Mode {
    pub const ALL: [Mode; 6] = [Mode::Tdm, Mode::Ffa, Mode::Range, Mode::Br, Mode::Frontline, Mode::Campaign];

    /// Players are split into two teams (team deathmatch and FRONTLINE; the campaign's squad is team A, its enemies
    /// team B).
    pub fn has_teams(self) -> bool {
        matches!(self, Mode::Tdm | Mode::Frontline | Mode::Campaign)
    }

    /// A scored match with a clock, a lobby, the deathmatch loadout priced in points, random agents, streaks and the
    /// variants (team deathmatch, free-for-all and FRONTLINE; FRONTLINE's posts decide it, not a score limit).
    pub fn is_deathmatch(self) -> bool {
        matches!(self, Mode::Tdm | Mode::Ffa | Mode::Frontline)
    }

    /// The match opens in a lobby the host starts (every mode but the gun range).
    pub fn has_lobby(self) -> bool {
        matches!(self, Mode::Tdm | Mode::Ffa | Mode::Br | Mode::Frontline | Mode::Campaign)
    }

    /// The campaign: a mission from data, co-op.
    pub fn is_campaign(self) -> bool {
        self == Mode::Campaign
    }

    /// FRONTLINE, the tug of war over posts.
    pub fn is_frontline(self) -> bool {
        self == Mode::Frontline
    }

    /// The battle royale.
    pub fn is_royale(self) -> bool {
        self == Mode::Br
    }

    /// Kills, deaths and assists count on the scoreboard in a live match (not in the gun range).
    pub fn scores_kills(self) -> bool {
        matches!(self, Mode::Tdm | Mode::Ffa | Mode::Br | Mode::Frontline | Mode::Campaign)
    }
}

impl RulesFile {
    /// A mode's match rules (limits, respawn, spawn protection, kill refill). The gun range respawns and
    /// protects like team deathmatch.
    pub fn deathmatch(&self, mode: Mode) -> &TdmRules {
        match mode {
            Mode::Ffa => &self.ffa,
            Mode::Br => &self.br,
            Mode::Frontline => &self.frontline,
            // The campaign spawns, respawns and protects like team deathmatch; its mission and difficulty
            // (`campaign/campaign.ron`) decide the rest.
            Mode::Tdm | Mode::Range | Mode::Campaign => &self.tdm,
        }
    }

    /// The throwables each life starts with in `mode` (team deathmatch and free-for-all: their `throwables`).
    /// A variant's rules (`None`: Standard, or a variant `rules.ron` leaves out).
    pub fn variant(&self, v: Variant) -> Option<&VariantRules> {
        self.variants.get(&v)
    }

    pub fn throw_kit(&self, mode: Mode) -> crate::throwable::ThrowKit {
        match mode {
            Mode::Tdm | Mode::Campaign => self.tdm.throwables,
            Mode::Ffa => self.ffa.throwables,
            Mode::Range => self.range_throwables,
            Mode::Br => self.br.throwables,
            Mode::Frontline => self.frontline.throwables,
        }
    }

    /// The loadout rules of a mode: every mode sells the same picks ([`DeathmatchLoadout`]: a shield tank,
    /// one ammo type in all its magazines). The gun range takes them too (user, 2026-10-12: the range's
    /// loadout is the deathmatch one), with no points limit (`gear::gear_budget`). `Option` for a mode without picks.
    pub fn fixed_loadout(&self, mode: Mode) -> Option<&DeathmatchLoadout> {
        match mode {
            // The battle royale shapes the lobby's loadout the same way; its drop takes only the frame and the
            // pistol (`val_etf::royale::host::royale_loadout`).
            // The campaign's LOANER kits are worn as deathmatch picks.
            Mode::Tdm | Mode::Ffa | Mode::Range | Mode::Br | Mode::Frontline | Mode::Campaign => {
                Some(&self.deathmatch_loadout)
            }
        }
    }
}

/// The team deathmatch and free-for-all loadout (user direction 2026-10-08, DIRECTION_LOG 17). A player
/// picks a gun and its parts (the magazine type among them), ONE shield tank and ONE ammo type; everything
/// else is fixed: no agent pick (the host deals agents at random), and
/// [`DeathmatchLoadout::mags`] magazines of the picked type, all loaded with the picked ammo. The tank,
/// the ammo type (its `gear_cost`, paid once) and the magazine type cost points against the mode's
/// `gear_budget`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeathmatchLoadout {
    /// Magazines every loadout carries, all of the picked type and ammo (slot 1 starts in the gun).
    pub mags: u8,
    /// Points of the shield tanks, grade 1 up ([`crate::shield`]). No tank (grade 0) costs nothing.
    pub tank_points: [u32; crate::shield::GRADES as usize],
    /// Points of a magazine type (an attachment id of category `mag`); a type left out costs nothing (each
    /// gun's standard magazine).
    #[serde(default)]
    pub mag_points: BTreeMap<String, u32>,
    /// Points of an optic (an attachment id of category `optic`); one left out costs nothing.
    #[serde(default)]
    pub optic_points: BTreeMap<String, u32>,
    /// Points of a tiered part (round 5: stocks, grips, compensators) by its tier: `tier_points[0]` for T1, and on.
    #[serde(default)]
    pub tier_points: Vec<u32>,
    /// Points of any other part by id (a suppressor); a part named here pays this instead of its tier's points.
    #[serde(default)]
    pub part_points: BTreeMap<String, u32>,
}

impl DeathmatchLoadout {
    /// Points of a tank of `grade` (0 or past the best: nothing).
    pub fn tank_points(&self, grade: u8) -> u32 {
        (grade as usize).checked_sub(1).and_then(|i| self.tank_points.get(i)).copied().unwrap_or(0)
    }

    /// Points of a magazine type.
    pub fn mag_points(&self, mag: &str) -> u32 {
        self.mag_points.get(mag).copied().unwrap_or(0)
    }

    /// Points of an optic.
    pub fn optic_points(&self, optic: &str) -> u32 {
        self.optic_points.get(optic).copied().unwrap_or(0)
    }

    /// Points of a tier (1-based; 0 or past the list: free).
    pub fn tier_points(&self, tier: u8) -> u32 {
        (tier as usize).checked_sub(1).and_then(|i| self.tier_points.get(i)).copied().unwrap_or(0)
    }

    /// Points of a part: a magazine type (`mag_points`) or an optic (`optic_points`) by id; any other part its own
    /// price (`part_points`), else its tier's (`tier_points`), else nothing.
    pub fn part_points(&self, part: &AttachmentSpec) -> u32 {
        match part.cat {
            AttachmentCategory::Mag => self.mag_points(&part.id),
            AttachmentCategory::Optic => self.optic_points(&part.id),
            _ => {
                self.part_points.get(&part.id).copied().unwrap_or_else(|| part.tier.map_or(0, |t| self.tier_points(t)))
            }
        }
    }
}

/// Free-for-all has the same match rules as team deathmatch (`max_players` need not be even, and
/// `spawn_slack_m` adds a little randomness to the spawn pick).
pub type FfaRules = TdmRules;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TdmRules {
    /// The loadout's points (armor tier + ammo type + magazine type, see [`DeathmatchLoadout`]) must fit this.
    pub gear_budget: u32,
    pub score_limit: u32,
    pub time_limit_s: f32,
    /// Seconds after a death before the death screen's RESPAWN can be pressed.
    pub respawn_s: f32,
    /// A player who has not pressed RESPAWN is respawned anyway this many seconds after `respawn_s` ran out
    /// (0: at once, as before the death screen).
    #[serde(default)]
    pub auto_respawn_s: f32,
    pub spawn_protection_s: f32,
    pub max_players: u32,
    /// Magazines a kill tops back up (the killer's emptiest spare first, see `WeaponState::refill_mags`).
    #[serde(default)]
    pub kill_refill_mags: u8,
    /// Spawn pick: any spawn within this many metres of the farthest one from living enemies may be picked
    /// at random (0: always the farthest).
    #[serde(default)]
    pub spawn_slack_m: f32,
    /// An assist: a player other than the killer who dealt at least this much damage (shield and health) to the
    /// victim within `assist_window_s` before the kill (team deathmatch: enemies of the victim only).
    pub assist_min_damage: f32,
    pub assist_window_s: f32,
    /// Throwables every life starts with (item 10b: smoke grenades and molotovs).
    #[serde(default)]
    pub throwables: crate::throwable::ThrowKit,
}

impl TdmRules {
    /// The match settings a lobby of this mode opens with (the host may change them, see [`MatchSettings`]).
    pub fn settings(&self) -> MatchSettings {
        MatchSettings {
            time_limit_s: self.time_limit_s,
            respawn_s: self.respawn_s,
            kill_refill_mags: self.kill_refill_mags,
            gear_budget: self.gear_budget,
            variant: Variant::Standard,
            circle_speed: crate::royale::CircleSpeed::Normal,
            bots: 0,
            bot_skill: crate::ai::BotSkill::Regular,
            machines: 0,
            campaign: crate::campaign::CampaignPick::default(),
            raid: false,
        }
    }
}

/// A deathmatch variant the host picks in the lobby next to the mode (TDM or FFA): Standard, SKYSHOT (low gravity,
/// Warden only, one shot kills) or LAUNCHERS (grenade launchers only, no jetpack, faster; playtest round 4). Its
/// rules are `rules.ron` `variants`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Variant {
    #[default]
    Standard,
    Skyshot,
    Launchers,
}

impl Variant {
    pub const ALL: [Variant; 3] = [Variant::Standard, Variant::Skyshot, Variant::Launchers];

    pub fn label(self) -> &'static str {
        match self {
            Variant::Standard => "STANDARD",
            Variant::Skyshot => "SKYSHOT",
            Variant::Launchers => "LAUNCHERS",
        }
    }
}

fn yes_rule() -> bool {
    true
}

/// What a variant changes. Movement changes go into the match's copy of the data ([`GameData::with_variant`]),
/// so the host and every client's prediction move the same way. Every field left out changes nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariantRules {
    /// Gravity times this (air, jumps, falls and slides downhill).
    #[serde(default = "one")]
    pub gravity_mult: f32,
    /// A standing jump reaches this high under the variant's gravity (`None`: the loaded jump height).
    #[serde(default)]
    pub jump_height_m: Option<f32>,
    /// Air control (`air_accel`) times this.
    #[serde(default = "one")]
    pub air_accel_mult: f32,
    /// Walking, jogging, sprinting and crouching speeds times this.
    #[serde(default = "one")]
    pub move_speed_mult: f32,
    /// The jetpack works (off: no fuel at all).
    #[serde(default = "yes_rule")]
    pub jetpack: bool,
    /// Long falls hurt the legs (off: no fall damage).
    #[serde(default = "yes_rule")]
    pub fall_damage: bool,
    /// Everyone carries this loadout and there is no Loadout screen (`None`: the mode's own picks). It may be a
    /// gun players cannot pick (`hidden`, like the LAUNCHERS GL-6).
    #[serde(default)]
    pub fixed_loadout: Option<VariantLoadout>,
    /// Any hit kills, on every zone.
    #[serde(default)]
    pub one_shot_kill: bool,
    /// Throwables every life starts with.
    #[serde(default)]
    pub throwables: crate::throwable::ThrowKit,
}

/// A variant's fixed loadout: the gun with its default parts plus these, standard ammo in the deathmatch
/// magazine count, and a shield tank or none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariantLoadout {
    pub weapon: String,
    #[serde(default)]
    pub attachments: Vec<String>,
    /// false: no tank, so no shield.
    pub shield: bool,
    /// The slots each player picks for themselves on the Loadout screen (SKYSHOT: the optic); everything else is
    /// the variant's. Empty: no Loadout screen in this variant.
    #[serde(default)]
    pub choose: Vec<AttachmentCategory>,
}

impl VariantLoadout {
    /// The variant's parts with a player's picks in the slots it lets them choose: a picked part counts only when it
    /// exists, fits the variant's gun and sits in one of `choose`'s slots (the host's check); anything else is the
    /// variant's own.
    pub fn attachments_with(&self, data: &GameData, picked: &[String]) -> Vec<String> {
        let mut out: Vec<String> = self.attachments.clone();
        for a in picked.iter().filter_map(|id| data.attachment(id)) {
            if !self.choose.contains(&a.cat) || !a.fits.contains(&self.weapon) {
                continue;
            }
            out.retain(|id| data.attachment(id).is_none_or(|o| o.cat != a.cat));
            out.push(a.id.clone());
        }
        out
    }
}

impl VariantRules {
    /// The Loadout screen opens in this variant: it has no loadout of its own, or its own lets players choose
    /// some parts (SKYSHOT's optic).
    pub fn loadout_screen(&self) -> bool {
        self.fixed_loadout.as_ref().is_none_or(|l| !l.choose.is_empty())
    }
}

impl RulesFile {
    /// The Loadout screen opens in a match of variant `v` (see [`VariantRules::loadout_screen`]).
    pub fn loadout_screen(&self, v: Variant) -> bool {
        self.variant(v).is_none_or(VariantRules::loadout_screen)
    }
}

/// The match settings the host edits in a deathmatch lobby, beside the score limit and MAX PLAYERS (which the
/// match state carries on their own): they ride on the match to every player. Defaults: the mode's
/// `rules.ron` values ([`TdmRules::settings`]); ranges: `rules.ron` `lobby_settings`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MatchSettings {
    /// The match clock.
    pub time_limit_s: f32,
    /// Seconds after a death before RESPAWN can be pressed.
    pub respawn_s: f32,
    /// Magazines each kill refills (0, 1 or 2).
    pub kill_refill_mags: u8,
    /// The loadout's points must fit this (the Loadout screen and the host's check).
    pub gear_budget: u32,
    /// The host's VARIANT (Standard or SKYSHOT): it stays across a mode switch.
    #[serde(default)]
    pub variant: Variant,
    /// The battle royale's CIRCLE SPEED (`battle_royale.ron` `circle.speeds`).
    #[serde(default)]
    pub circle_speed: crate::royale::CircleSpeed,
    /// The battle royale's BOTS: the host keeps this many bots in the lobby (seats allowing).
    #[serde(default)]
    pub bots: u8,
    /// BOT SKILL (`bots.ron` `skills`): how well every bot in the match sees, hears and aims.
    #[serde(default)]
    pub bot_skill: crate::ai::BotSkill,
    /// MACHINES (DIRECTION_LOG 52): how many groups of Caretaker machines roam a TDM / FFA match as a third side,
    /// hunting both teams (`machines.ron` `third_side`). 0, the default, is off.
    #[serde(default)]
    pub machines: u8,
    /// The campaign's pick: the mission and its difficulty (`campaign/`).
    #[serde(default)]
    pub campaign: crate::campaign::CampaignPick,
    /// An extraction raid (DIRECTION_LOG 84: the menu's START A RAID): world loot, the map's drops and extracts, one
    /// life, no score limit (`raid.ron` `setup`). It stays across a mode switch.
    #[serde(default)]
    pub raid: bool,
}

/// One lobby setting the host steps (`LobbyAction::SetSetting`). Values are in the stepper's units: points,
/// whole minutes, players, whole seconds, magazines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatchSetting {
    ScoreLimit,
    TimeLimitMin,
    MaxPlayers,
    RespawnS,
    KillRefillMags,
    GearBudget,
    /// The battle royale's bot count.
    Bots,
    /// MACHINES: the Caretaker groups roaming a deathmatch as a third side (DIRECTION_LOG 52).
    Machines,
}

impl MatchSetting {
    pub const ALL: [MatchSetting; 8] = [
        MatchSetting::ScoreLimit,
        MatchSetting::TimeLimitMin,
        MatchSetting::MaxPlayers,
        MatchSetting::RespawnS,
        MatchSetting::KillRefillMags,
        MatchSetting::GearBudget,
        MatchSetting::Bots,
        MatchSetting::Machines,
    ];

    /// The settings a mode's lobby offers: a deathmatch all but BOTS (it has ADD BOT), the battle royale MAX PLAYERS
    /// and BOTS (the circle is its clock), the gun range none.
    pub fn offered(self, mode: Mode) -> bool {
        match mode {
            Mode::Tdm | Mode::Ffa => self != MatchSetting::Bots,
            // FRONTLINE: no score limit (the posts decide it); bots come with ADD BOT as in team deathmatch
            Mode::Frontline => !matches!(self, MatchSetting::ScoreLimit | MatchSetting::Bots | MatchSetting::Machines),
            Mode::Br => matches!(self, MatchSetting::MaxPlayers | MatchSetting::Bots),
            // The campaign: the squad's size; the mission and its difficulty decide the rest.
            Mode::Campaign => self == MatchSetting::MaxPlayers,
            Mode::Range => false,
        }
    }
}

/// One stepper's range, in its units (`rules.ron` `lobby_settings`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingRange {
    pub min: u32,
    pub max: u32,
    pub step: u32,
}

impl SettingRange {
    /// MACHINES' range when `rules.ron` names none.
    pub fn machines() -> Self {
        Self { min: 0, max: 4, step: 1 }
    }

    pub fn clamp(&self, v: u32) -> u32 {
        v.clamp(self.min, self.max)
    }

    pub fn contains(&self, v: u32) -> bool {
        (self.min..=self.max).contains(&v)
    }
}

/// The ranges of the host's lobby steppers (MAX PLAYERS has none here: the mode's seats and HOST GAME's slots
/// bound it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbySettingRanges {
    pub score_limit: SettingRange,
    pub time_limit_min: SettingRange,
    pub respawn_s: SettingRange,
    pub kill_refill_mags: SettingRange,
    pub gear_budget: SettingRange,
    /// The battle royale's BOTS (the most is also capped by the free seats).
    pub bots: SettingRange,
    /// MACHINES: groups of machines in a deathmatch (0: off).
    #[serde(default = "SettingRange::machines")]
    pub machines: SettingRange,
}

impl LobbySettingRanges {
    /// The range of a setting with a fixed range (`None`: MAX PLAYERS).
    pub fn get(&self, s: MatchSetting) -> Option<SettingRange> {
        match s {
            MatchSetting::ScoreLimit => Some(self.score_limit),
            MatchSetting::TimeLimitMin => Some(self.time_limit_min),
            MatchSetting::RespawnS => Some(self.respawn_s),
            MatchSetting::KillRefillMags => Some(self.kill_refill_mags),
            MatchSetting::GearBudget => Some(self.gear_budget),
            MatchSetting::Bots => Some(self.bots),
            MatchSetting::Machines => Some(self.machines),
            MatchSetting::MaxPlayers => None,
        }
    }

    /// The first problem with the ranges, or with a mode's defaults outside them.
    pub fn problem(&self, modes: &[(&str, &TdmRules)]) -> Option<String> {
        for s in MatchSetting::ALL {
            let Some(r) = self.get(s) else { continue };
            if r.min > r.max || r.step == 0 {
                return Some(format!("lobby_settings: {s:?} needs min <= max and a step above 0"));
            }
        }
        if self.kill_refill_mags.max > 2 {
            return Some("lobby_settings: a kill refills at most 2 magazines".into());
        }
        if self.respawn_s.min == 0 {
            return Some("lobby_settings: respawn needs at least 1 s".into());
        }
        if self.time_limit_min.min == 0 {
            return Some("lobby_settings: a match needs at least a minute".into());
        }
        for (name, r) in modes {
            let defaults = [
                (MatchSetting::ScoreLimit, r.score_limit),
                (MatchSetting::TimeLimitMin, (r.time_limit_s / 60.0).round() as u32),
                (MatchSetting::RespawnS, r.respawn_s.round() as u32),
                (MatchSetting::KillRefillMags, r.kill_refill_mags as u32),
                (MatchSetting::GearBudget, r.gear_budget),
            ];
            for (s, v) in defaults {
                if self.get(s).is_some_and(|range| !range.contains(v)) {
                    return Some(format!("lobby_settings: {name}'s default {s:?} ({v}) is outside its range"));
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadoutSpec {
    pub primary: String,
    /// Magazines in slot order (at most six), each with its own ammo. Slot 1 starts in the gun.
    pub mags: Vec<AmmoChoice>,
    pub attachments: Vec<String>,
    /// The shield tank's grade (0: none).
    pub tank: u8,
    /// The sidearm a new player carries (on its default parts), where the mode allows one.
    #[serde(default)]
    pub sidearm: Option<String>,
}

/// `net.ron`. The tick rate and the snapshot rate are host settings: `tick_hz` and `snapshot_hz` are their
/// defaults until the game puts the session's rate in `tick_hz` ([`GameData::with_tick_hz`]); the simulation
/// reads the rate in play from there. Durations are in seconds, so they hold at every tick rate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetSpec {
    /// The simulation rate in play (ticks per second); in `net.ron`, HOST GAME's default.
    pub tick_hz: u32,
    /// The rates HOST GAME offers.
    pub tick_rates: Vec<u32>,
    pub port: u16,
    pub lan_beacon_port: u16,
    /// HOST GAME's default snapshot (replication) rate.
    pub snapshot_hz: u32,
    /// The snapshot rates a host may pick (only those up to the tick rate: [`NetSpec::snapshot_rates_for`]).
    pub snapshot_rates: Vec<u32>,
    pub max_remote_clients: u32,
    /// Seconds of inputs each input packet repeats ([`NetSpec::input_redundancy_ticks`]).
    pub input_redundancy_s: f32,
    /// Remote players are drawn this many snapshot intervals behind the newest snapshot.
    pub interpolation_snapshots: f32,
    /// ... and never less than this (ms).
    pub interpolation_min_ms: u32,
    /// Seconds a misprediction may roll the client back ([`NetSpec::max_rollback_ticks`]).
    pub max_rollback_s: f32,
    pub upnp_lease_s: u32,
    /// The host's upload estimate ([`NetSpec::host_upload_mbit`]).
    pub upload: UploadEstimate,
}

/// What one snapshot costs on the wire, for the lobby's estimate of the host's upload.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UploadEstimate {
    /// UDP/IP, netcode and replication headers of one snapshot packet.
    pub packet_overhead_bytes: u32,
    /// One moving player's state in a snapshot.
    pub player_bytes: u32,
    /// The lobby warns the host above this (Mbit/s).
    pub warn_mbit: f32,
}

impl NetSpec {
    /// `s` seconds in whole ticks of the rate in play (at least 1).
    pub fn ticks(&self, s: f32) -> u32 {
        ((s * self.tick_hz as f32).round() as u32).max(1)
    }

    /// Ticks of inputs each input packet repeats (10 at 60 Hz, 20 at 120 Hz).
    pub fn input_redundancy_ticks(&self) -> u16 {
        self.ticks(self.input_redundancy_s).min(u16::MAX as u32) as u16
    }

    /// The deepest rollback, in ticks (20 at 60 Hz, 40 at 120 Hz).
    pub fn max_rollback_ticks(&self) -> u16 {
        self.ticks(self.max_rollback_s).min(u16::MAX as u32) as u16
    }

    /// The snapshot rates a host running at `tick_hz` may pick: no more snapshots than ticks.
    pub fn snapshot_rates_for(&self, tick_hz: u32) -> Vec<u32> {
        self.snapshot_rates.iter().copied().filter(|r| *r <= tick_hz).collect()
    }

    /// `wanted` if a host at `tick_hz` may send that many snapshots a second, else the fastest it may.
    pub fn snapshot_hz_for(&self, tick_hz: u32, wanted: u32) -> u32 {
        let rates = self.snapshot_rates_for(tick_hz);
        if rates.contains(&wanted) { wanted } else { rates.iter().copied().max().unwrap_or(tick_hz.max(1)) }
    }

    /// How far behind the newest snapshot remote players are drawn (seconds, before lightyear's jitter margin):
    /// `interpolation_snapshots` snapshot intervals, at least `interpolation_min_ms`.
    pub fn interpolation_delay_s(&self, snapshot_hz: u32) -> f32 {
        (self.interpolation_snapshots / snapshot_hz.max(1) as f32).max(self.interpolation_min_ms as f32 / 1000.0)
    }

    /// The host's upload (Mbit/s) at `snapshot_hz` with `players` in the match (bots included: their state is
    /// in every snapshot) of whom `remote` play over the network (the host's own player and bots do not).
    pub fn host_upload_mbit(&self, snapshot_hz: u32, players: u32, remote: u32) -> f32 {
        let u = &self.upload;
        let packet = u.packet_overhead_bytes as f32 + players as f32 * u.player_bytes as f32;
        packet * 8.0 * snapshot_hz as f32 * remote as f32 / 1_000_000.0
    }

    /// The host's upload is high enough to warn about.
    pub fn upload_is_high(&self, mbit: f32) -> bool {
        mbit > self.upload.warn_mbit
    }
}

// ---------------------------------------------------------------------------------------------- all data

/// Every gameplay number the simulation uses.
#[derive(Debug, Clone, PartialEq)]
pub struct GameData {
    pub weapons: WeaponsFile,
    pub ammo: AmmoFile,
    pub recoil_patterns: BTreeMap<String, RecoilPattern>,
    pub armor: ArmorFile,
    /// The fuel-run body shield (`shield.ron`, see [`crate::shield`]).
    pub shield: crate::shield::ShieldFile,
    pub attachments: AttachmentsFile,
    pub movement: MovementSpec,
    pub combat: CombatSpec,
    pub hitboxes: HitboxFile,
    pub rules: RulesFile,
    pub net: NetSpec,
    pub items: crate::items::ItemsFile,
    /// Smoke grenades and molotovs (`throwables.ron`, see [`crate::throwable`]).
    pub throwables: crate::throwable::ThrowablesFile,
    /// F to interact: reach, pick-ups and doors (`interact.ron`, see [`crate::interact`]).
    pub interact: crate::interact::InteractFile,
    /// Bullet penetration by material (`penetration.ron`, see [`crate::penetration`]).
    pub penetration: crate::penetration::PenetrationFile,
    /// The bodies players pick, with their passives and ultimates (`frames.ron`, see [`crate::frame`]).
    pub frames: crate::frame::FramesFile,
    /// Loot tables and keys (`loot.ron`, see [`crate::loot`]).
    pub loot: crate::loot::LootFile,
    /// Item sizes and stacks, rigs, backpacks, containers and the raid inventory's rules (`inventory.ron`, see
    /// [`crate::inventory`]).
    pub inventory: crate::inventory::InventoryFile,
    /// Rarity loot boxes: box types, their bags of rarity tickets and the item pools (`loot_boxes.ron`, see
    /// [`crate::loot::boxes`]).
    pub boxes: crate::loot::boxes::BoxFile,
    /// The loot scanner (`loot_scanner.ron`, see [`crate::loot::scanner`]).
    pub scanner: crate::loot::scanner::ScannerFile,
    /// Every item's tier and value, and the maps' places (`loot_items.ron`, see [`crate::loot::items`]).
    pub loot_items: crate::loot::items::ItemTable,
    /// FNV-1a hash of the source text, so host and clients can check they run the same numbers.
    pub fingerprint: u64,
    /// The match's variant whose movement this copy carries ([`GameData::with_variant`]); Standard as loaded.
    pub variant: Variant,
    /// The movement as loaded, kept while a variant changes `movement`, so the next switch starts from it.
    pub standard_movement: Option<Box<MovementSpec>>,
}

const FILES: [&str; 21] = [
    "weapons.ron",
    "ammo.ron",
    "recoil_patterns.ron",
    "armor.ron",
    "attachments.ron",
    "movement.ron",
    "combat.ron",
    "hitboxes.ron",
    "rules.ron",
    "net.ron",
    "items.ron",
    "throwables.ron",
    "interact.ron",
    "penetration.ron",
    "frames.ron",
    "loot.ron",
    "inventory.ron",
    "loot_boxes.ron",
    "shield.ron",
    "loot_scanner.ron",
    "loot_items.ron",
];

macro_rules! embedded {
    ($name:literal) => {
        ($name, include_str!(concat!("../../../assets/data/", $name)))
    };
}

const EMBEDDED: [(&str, &str); 21] = [
    embedded!("weapons.ron"),
    embedded!("ammo.ron"),
    embedded!("recoil_patterns.ron"),
    embedded!("armor.ron"),
    embedded!("attachments.ron"),
    embedded!("movement.ron"),
    embedded!("combat.ron"),
    embedded!("hitboxes.ron"),
    embedded!("rules.ron"),
    embedded!("net.ron"),
    embedded!("items.ron"),
    embedded!("throwables.ron"),
    embedded!("interact.ron"),
    embedded!("penetration.ron"),
    embedded!("frames.ron"),
    embedded!("loot.ron"),
    embedded!("inventory.ron"),
    embedded!("loot_boxes.ron"),
    embedded!("shield.ron"),
    embedded!("loot_scanner.ron"),
    embedded!("loot_items.ron"),
];

fn parse<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> Result<T, DataError> {
    ron::from_str(text).map_err(|source| DataError::Parse { file: file.to_owned(), source: Box::new(source) })
}

fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3))
}

impl GameData {
    /// The data compiled into the binary (always valid; checked by tests).
    pub fn embedded() -> Self {
        Self::from_sources(|name| {
            Ok(EMBEDDED.iter().find(|(n, _)| *n == name).map(|(_, t)| t.to_string()).unwrap_or_default())
        })
        .expect("embedded game data is valid")
    }

    /// Load the `.ron` files from a directory (for tuning without a rebuild).
    pub fn load_dir(dir: &Path) -> Result<Self, DataError> {
        Self::from_sources(|name| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).map_err(|source| DataError::Io { path, source })
        })
    }

    pub fn from_sources(mut read: impl FnMut(&str) -> Result<String, DataError>) -> Result<Self, DataError> {
        let mut texts = Vec::with_capacity(FILES.len());
        let mut fingerprint = 0xcbf2_9ce4_8422_2325_u64;
        for name in FILES {
            let text = read(name)?;
            fingerprint = fnv1a(fingerprint, text.as_bytes());
            texts.push(text);
        }
        let data = GameData {
            weapons: parse(FILES[0], &texts[0])?,
            ammo: parse(FILES[1], &texts[1])?,
            recoil_patterns: parse(FILES[2], &texts[2])?,
            armor: parse(FILES[3], &texts[3])?,
            attachments: parse(FILES[4], &texts[4])?,
            movement: parse(FILES[5], &texts[5])?,
            combat: parse(FILES[6], &texts[6])?,
            hitboxes: parse(FILES[7], &texts[7])?,
            rules: parse(FILES[8], &texts[8])?,
            net: parse(FILES[9], &texts[9])?,
            items: parse(FILES[10], &texts[10])?,
            throwables: parse(FILES[11], &texts[11])?,
            interact: parse(FILES[12], &texts[12])?,
            penetration: parse(FILES[13], &texts[13])?,
            frames: parse(FILES[14], &texts[14])?,
            loot: parse(FILES[15], &texts[15])?,
            inventory: parse(FILES[16], &texts[16])?,
            boxes: parse(FILES[17], &texts[17])?,
            shield: parse(FILES[18], &texts[18])?,
            scanner: parse(FILES[19], &texts[19])?,
            loot_items: parse(FILES[20], &texts[20])?,
            fingerprint,
            variant: Variant::Standard,
            standard_movement: None,
        };
        data.validate()?;
        Ok(data)
    }

    /// Cross-reference checks the type system cannot express.
    pub fn validate(&self) -> Result<(), DataError> {
        let bad = |m: String| Err(DataError::Invalid(m));
        // Every stance's eye sits inside its own box, `clearance` from its top and sides: a settled view never
        // starts inside a wall or a ceiling the body fits under.
        let (cap, eye) = (&self.movement.capsule, &self.movement.eye_height);
        let eye_ok = [(eye.stand, cap.height_stand), (eye.crouch, cap.height_crouch), (eye.slide, cap.height_slide)]
            .iter()
            .all(|(e, h)| *e >= eye.clearance && *e + eye.clearance <= *h)
            && eye.clearance > 0.0
            && eye.clearance < cap.radius;
        if !eye_ok {
            return bad("movement: each eye height must sit `clearance` inside its stance's box".into());
        }
        if !(self.movement.zipline.end_clearance >= 0.0 && self.movement.zipline.end_clearance.is_finite()) {
            return bad("movement: zipline.end_clearance must be a finite distance of 0 or more".into());
        }
        for w in &self.weapons.weapons {
            if w.falloff.is_empty() || w.falloff.windows(2).any(|p| p[1].0 <= p[0].0) {
                return bad(format!("{}: falloff ranges must be strictly increasing", w.id));
            }
            if w.rpm <= 0.0 {
                return bad(format!("{}: rpm must be positive", w.id));
            }
            // Moving is never more accurate than standing still (no random spread there), and faster is never
            // tighter (DIRECTION_LOG 17): hip cones 0 < walk <= jog <= sprint <= every air / slide / zipline / jetpack
            // floor, aimed fire no wider than hip, and the still threshold under the slowest gait, so a crouch walk
            // counts as moving.
            let (sp, speed) = (&w.spread_deg, &self.movement.speed);
            let floors = [sp.air, sp.slide, sp.zipline, sp.jetpack];
            let blooms = [sp.bloom_max_ads, sp.bloom_per_shot_hip, sp.bloom_max_hip];
            let cones_ok = sp.walk_hip > 0.0
                && sp.walk_hip <= sp.move_full_hip
                && sp.move_full_hip <= sp.sprint_hip
                && floors.iter().all(|f| *f >= sp.sprint_hip)
                && (0.0..=1.0).contains(&sp.ads_move_mult)
                && blooms.iter().all(|b| *b >= 0.0)
                && sp.bloom_max_ads <= sp.bloom_max_hip;
            let threshold_ok =
                sp.move_threshold_frac > 0.0 && sp.move_threshold_frac * speed.jog < speed.walk.min(speed.crouch);
            let gaits_ok = speed.walk < speed.jog && speed.jog < speed.sprint;
            if !cones_ok || !(sp.crouch_mult > 0.0 && sp.crouch_mult <= 1.0) || !threshold_ok || !gaits_ok {
                return bad(format!(
                    "{}: hip cones must rise 0 < walk <= jog <= sprint <= air / slide / zipline / jetpack, aimed \
                     (ads_move_mult in [0, 1], bloom_max_ads <= bloom_max_hip) no wider than hip, crouch_mult in \
                     (0, 1], and the still threshold under walk and crouch speed",
                    w.id
                ));
            }
            if let RecoilSpec::Pattern(p) = &w.recoil
                && !self.recoil_patterns.contains_key(&p.pattern)
            {
                return bad(format!("{}: unknown recoil pattern {}", w.id, p.pattern));
            }
            // The gradual rewind (item 9c) starts after the aimed fire interval, so a held spray never rewinds: the
            // full rewind must be longer than that.
            // At every tick rate a host may pick.
            if let RecoilSpec::Pattern(p) = &w.recoil {
                for &hz in &self.net.tick_rates {
                    let hold = crate::weapon::fire_interval_ticks(w, hz, true);
                    if crate::weapon::secs_to_ticks(p.reset_after_s, hz) <= hold {
                        return bad(format!(
                            "{}: recoil.reset_after_s must be longer than the aimed fire interval ({hz} Hz)",
                            w.id
                        ));
                    }
                }
            }
            if self.ammo.resolve(w.cls, AmmoChoice::STANDARD).is_none() {
                return bad(format!("{}: no ammo class entry for {:?}", w.id, w.cls));
            }
            // Round 5: pellets, the pump and the tube.
            if w.pellets
                .is_some_and(|p| !(1..=MAX_PELLETS).contains(&p.count) || !(p.cone_deg > 0.0 && p.cone_deg < 30.0))
            {
                return bad(format!("{}: 1 to {MAX_PELLETS} pellets in a cone of 0-30 deg", w.id));
            }
            let pump_mode = w.fire_modes.contains(&FireMode::Pump);
            let pump_ok = match (w.pump, w.bolt_cycle_s) {
                (Some(p), Some(cycle)) => pump_mode && p.delay_s > 0.0 && p.delay_s < cycle,
                (Some(_), None) => false,
                (None, _) => !pump_mode,
            };
            if !pump_ok {
                return bad(format!("{}: a pump fires in pump mode and is worked inside its cycle", w.id));
            }
            if w.tube.is_some_and(|t| !(t.shell_s > 0.0 && t.open_s >= 0.0)) {
                return bad(format!("{}: a tube loads a shell in more than 0 s", w.id));
            }
            // New guns: a beam's heat. It overheats after 2 to 100 shots (the fixed-point heat, weapon::HEAT_FULL, counts
            // exactly that far), cools, and vents for a while.
            if w.heat.is_some_and(|h| {
                !((2..=100).contains(&h.shots_to_overheat)
                    && h.cool_delay_s >= 0.0
                    && h.cool_per_s > 0.0
                    && h.vent_s > 0.0)
            }) {
                return bad(format!("{}: heat needs 2-100 shots to overheat, a cooling rate and a vent time", w.id));
            }
            match self.attachment(&w.mag_default) {
                Some(m) if m.cat == AttachmentCategory::Mag && m.capacity.is_some() => {}
                _ => {
                    return bad(format!("{}: mag_default {} is not a magazine", w.id, w.mag_default));
                }
            }
        }
        if let Some(problem) = self.penetration.problem(&self.weapons, &self.ammo) {
            return bad(problem);
        }
        for p in self.recoil_patterns.values() {
            if p.kicks.is_empty() || p.loop_from_index >= p.kicks.len() {
                return bad("recoil pattern loop_from_index out of range".into());
            }
        }
        // Recoil roles (DESIGN_DELTAS.md section 15): a stock scales only the climb, an under-rail part (the front
        // grips) only the sideways sweep, so neither changes the shape of a pattern on the other axis.
        for a in &self.attachments.attachments {
            let wrong_axis = match a.cat {
                AttachmentCategory::Stock => a.recoil_h.is_some(),
                AttachmentCategory::Under => a.recoil_v.is_some(),
                _ => false,
            };
            if wrong_axis {
                return bad(format!("{}: stocks may only set recoil_v and under-rail parts only recoil_h", a.id));
            }
            // Zoom: only optics have one, at least 1x; a variable range rises, and its default sits inside it.
            if let Some(z) = a.zoom {
                let (lo, hi) = z.range();
                let rising = !z.is_variable() || hi > lo;
                if a.cat != AttachmentCategory::Optic || !(lo >= 1.0 && rising && hi.is_finite()) {
                    return bad(format!("{}: an optic's zoom is >= 1 and a variable range rises", a.id));
                }
            }
            if let Some(d) = a.zoom_default
                && a.zoom_range().is_none_or(|(lo, hi)| !(lo..=hi).contains(&d))
            {
                return bad(format!("{}: zoom_default needs a variable zoom range around it", a.id));
            }
            // Round 5: tiers 1-3; suppressors and chokes are muzzle parts; the signature multipliers are sane.
            if a.tier.is_some_and(|t| !(1..=3).contains(&t)) {
                return bad(format!("{}: a tier is 1, 2 or 3", a.id));
            }
            if (a.suppressor || a.cone.is_some()) && a.cat != AttachmentCategory::Muzzle {
                return bad(format!("{}: suppressors and chokes are muzzle parts", a.id));
            }
            let sig = [a.flash, a.tracer, a.loudness, a.cone];
            if sig.iter().flatten().any(|m| !(m.is_finite() && *m >= 0.0 && *m <= 4.0)) {
                return bad(format!("{}: flash, tracer, loudness and cone are multipliers within 0..4", a.id));
            }
            if let Some(w) = a.fits.iter().chain(&a.default_for).find(|w| self.weapon(w).is_none()) {
                return bad(format!("{}: fits an unknown weapon {w}", a.id));
            }
            if a.default_for.iter().any(|w| !a.fits.contains(w)) {
                return bad(format!("{}: a gun's default part must fit it", a.id));
            }
            // A MAG EXTENDER (design/systems/BR_MAG_UPGRADE.md): a share of a magazine, on no loadout's gun.
            if let Some(share) = a.extender
                && !(share.is_finite()
                    && share > 0.0
                    && share <= 2.0
                    && a.cat == AttachmentCategory::Mag
                    && a.fits.is_empty()
                    && a.default_for.is_empty()
                    && a.capacity.is_none())
            {
                return bad(format!(
                    "{}: a MAG EXTENDER is a mag part with a share in (0, 2], no fits, no defaults, no capacity",
                    a.id
                ));
            }
        }
        if let Some(w) = self.attachments.extender_never.iter().find(|w| self.weapon(w).is_none()) {
            return bad(format!("attachments extender_never: unknown weapon {w}"));
        }
        for (old, new) in &self.attachments.renamed {
            let live = self.attachments.attachments.iter().any(|a| &a.id == old);
            if live || !self.attachments.attachments.iter().any(|a| &a.id == new) {
                return bad(format!("attachments renamed: {old} -> {new} must lead from a retired id to a part"));
            }
        }
        for wc in [WeightClass::None, WeightClass::Light, WeightClass::Medium, WeightClass::Heavy] {
            if !self.armor.weight_effects.contains_key(&wc) {
                return bad(format!("armor: missing weight_effects for {wc:?}"));
            }
        }
        self.shield.check().map_err(DataError::Invalid)?;
        for (class, c) in &self.ammo.classes {
            if c.pen.iter().any(|p| !(0.05..=5.0).contains(p)) {
                return bad(format!("ammo class {class:?}: shield multiplier (pen) must be within 0.05..5"));
            }
        }
        for (kind, t) in &self.ammo.types {
            if t.tiers.is_empty() || t.tiers.len() > 3 {
                return bad(format!("ammo type {kind:?}: needs 1 to 3 tiers"));
            }
            for tier in &t.tiers {
                let ok = tier.pen_mult > 0.0
                    && tier.damage_mult > 0.0
                    && tier.flesh_mult > 0.0
                    && tier.spill_mult > 0.0
                    && (0.0..=1.0).contains(&tier.bypass_chance)
                    && tier.bleed.is_none_or(|b| b.hp_per_s >= 0.0 && b.residual_hp_per_s <= b.hp_per_s)
                    && tier.range_mult > 0.0
                    && tier.pellets.is_none_or(|p| (1..=MAX_PELLETS).contains(&p));
                if !ok {
                    return bad(format!("ammo type {kind:?}: invalid tier {tier:?}"));
                }
            }
        }
        if !(0.0..=1.0).contains(&self.ammo.spill_cap) {
            return bad("ammo spill_cap must be within 0..1".into());
        }
        let l = &self.rules.default_loadout;
        let Some(w) = self.weapon(&l.primary) else {
            return bad(format!("default loadout: unknown weapon {}", l.primary));
        };
        if w.hidden {
            return bad(format!("default loadout: {} is hidden (out of the game for now)", l.primary));
        }
        if l.mags.is_empty() || l.mags.len() > crate::weapon::MAX_MAGS {
            return bad(format!("default loadout: 1..={} magazines", crate::weapon::MAX_MAGS));
        }
        for m in &l.mags {
            if self.ammo.resolve(w.cls, *m).is_none_or(|a| !a.player_loadout) {
                return bad(format!("default loadout: {} cannot load {m:?}", l.primary));
            }
        }
        for a in &l.attachments {
            match self.attachment(a) {
                Some(spec) if spec.fits.iter().any(|f| f == &l.primary) => {}
                _ => return bad(format!("default loadout: {a} does not fit {}", l.primary)),
            }
        }
        if l.tank > crate::shield::GRADES {
            return bad("default loadout: no such tank grade".into());
        }
        if let Some(p) = self.rules.streaks.problem() {
            return bad(p);
        }
        if let Some(p) = self.rules.minimap.problem() {
            return bad(p);
        }
        if let Some(p) = self.rules.lobby_settings.problem(&[
            ("tdm", &self.rules.tdm),
            ("ffa", &self.rules.ffa),
            ("frontline", &self.rules.frontline),
        ]) {
            return bad(p);
        }
        for (v, r) in &self.rules.variants {
            let jump_ok = r.jump_height_m.is_none_or(|h| h > 0.0);
            if r.gravity_mult <= 0.0 || !jump_ok || r.air_accel_mult <= 0.0 || r.move_speed_mult <= 0.0 {
                return bad(format!("variant {v:?}: gravity, jump height, air control and move speed must be above 0"));
            }
            if let Some(l) = &r.fixed_loadout {
                let Some(gun) = self.weapon(&l.weapon) else {
                    return bad(format!("variant {v:?}: unknown weapon {}", l.weapon));
                };
                if let Some(a) =
                    l.attachments.iter().find(|a| !self.attachment(a).is_some_and(|a| a.fits.contains(&gun.id)))
                {
                    return bad(format!("variant {v:?}: {a} does not fit {}", gun.id));
                }
                // A slot players choose has something to choose from.
                let parts = |c: &AttachmentCategory| {
                    self.attachments.attachments.iter().filter(|a| a.cat == *c && a.fits.contains(&gun.id)).count()
                };
                if let Some(c) = l.choose.iter().find(|c| parts(c) < 2) {
                    return bad(format!("variant {v:?}: players choose {c:?}, but {} has no choice there", gun.id));
                }
            }
        }
        let kit = &self.rules.deathmatch_loadout;
        if !(1..=crate::weapon::MAX_MAGS).contains(&(kit.mags as usize)) {
            return bad(format!("deathmatch loadout: 1..={} magazines", crate::weapon::MAX_MAGS));
        }
        if kit.tank_points.windows(2).any(|w| w[1] < w[0]) {
            return bad("deathmatch tank_points: a better tank never costs less".into());
        }
        for id in kit.mag_points.keys() {
            if self.attachment(id).is_none_or(|a| a.cat != AttachmentCategory::Mag) {
                return bad(format!("deathmatch mag_points: {id} is not a magazine"));
            }
        }
        for id in kit.optic_points.keys() {
            let Some(a) = self.attachment(id).filter(|a| a.cat == AttachmentCategory::Optic) else {
                return bad(format!("deathmatch optic_points: {id} is not an optic"));
            };
            // A gun's own optic is always affordable: every loadout starts with it.
            if !a.default_for.is_empty() {
                return bad(format!("deathmatch optic_points: {id} is a gun's default optic and stays free"));
            }
        }
        for id in kit.part_points.keys() {
            let Some(a) =
                self.attachment(id).filter(|a| !matches!(a.cat, AttachmentCategory::Mag | AttachmentCategory::Optic))
            else {
                return bad(format!(
                    "deathmatch part_points: {id} is no part (magazines and optics have their own lists)"
                ));
            };
            if a.tier.is_some() {
                return bad(format!("deathmatch part_points: {id} is tiered and pays its tier's points"));
            }
        }
        if kit.tier_points.windows(2).any(|w| w[1] < w[0]) {
            return bad("deathmatch tier_points: a higher tier never costs less".into());
        }
        // Every gun's default parts are free: every loadout starts with them.
        if let Some(a) =
            self.attachments.attachments.iter().find(|a| !a.default_for.is_empty() && kit.part_points(a) > 0)
        {
            return bad(format!("{}: a gun's default part stays free", a.id));
        }
        for mode in Mode::ALL {
            let kit = self.items.kits.get(mode);
            if kit.len() > crate::items::MAX_KIT {
                return bad(format!("{mode:?} kit: at most {} items", crate::items::MAX_KIT));
            }
            let rules = self.rules.rulesets.get(mode);
            for e in kit {
                let Some(i) = self.items.index(&e.item) else {
                    return bad(format!("{mode:?} kit: unknown item {}", e.item));
                };
                if e.count == 0 {
                    return bad(format!("{mode:?} kit: {} has a count of 0", e.item));
                }
                if self.items.items[i].scope == crate::items::ItemScope::Region && !rules.regional_items {
                    return bad(format!("{mode:?} kit: {} treats one region, which this mode's rules forbid", e.item));
                }
            }
        }
        if !(self.items.use_move_mult > 0.0 && self.items.use_move_mult <= 1.0) {
            return bad("items use_move_mult must be within (0, 1]".into());
        }
        for (n, i) in self.items.items.iter().enumerate() {
            if self.items.items[..n].iter().any(|o| o.id == i.id) {
                return bad(format!("item {}: duplicate id", i.id));
            }
            if i.use_s <= 0.0 || i.heal_hp < 0.0 {
                return bad(format!("item {}: use_s > 0, heal_hp >= 0", i.id));
            }
            if i.vial > crate::shield::GRADES || (i.vial > 0 && i.scope != crate::items::ItemScope::Body) {
                return bad(format!("item {}: a vial is grade 1-4 and fills the one tank (scope Body)", i.id));
            }
        }
        for grade in 1..=crate::shield::GRADES {
            if self.items.items.iter().filter(|i| i.vial == grade).count() != 1 {
                return bad(format!("items: exactly one vial of grade {grade}"));
            }
        }
        self.throwables.validate().map_err(DataError::Invalid)?;
        self.interact.validate().map_err(DataError::Invalid)?;
        self.hitboxes.validate().map_err(DataError::Invalid)?;
        self.frames.validate(&self.hitboxes).map_err(DataError::Invalid)?;
        self.frames.validate_guns(&self.weapons).map_err(DataError::Invalid)?;
        self.loot.validate(self).map_err(DataError::Invalid)?;
        self.inventory.validate(self).map_err(DataError::Invalid)?;
        self.boxes.validate(self).map_err(DataError::Invalid)?;
        self.loot_items.validate(self).map_err(DataError::Invalid)?;
        self.scanner.validate(self.interact.reach_m).map_err(DataError::Invalid)?;
        self.validate_slots()?;
        self.validate_net()?;
        Ok(())
    }

    /// The weapon slots: a sidearm is a pistol class (and a pistol a sidearm); a gun always carries a magazine; the
    /// default sidearm is an offered sidearm and the default primary no sidearm; the slots' magazines are 1..=6.
    fn validate_slots(&self) -> Result<(), DataError> {
        let bad = |m: String| Err(DataError::Invalid(m));
        let r = &self.rules.weapon_slots;
        let mags = [r.sidearm_mags, r.primary2_mags];
        if mags.iter().any(|m| !(1..=crate::weapon::MAX_MAGS as u8).contains(m)) {
            return bad(format!("weapon_slots: sidearm_mags and primary2_mags 1..={}", crate::weapon::MAX_MAGS));
        }
        if let Some(id) = &self.rules.default_loadout.sidearm
            && self.offered_weapon(id).is_none_or(|w| !w.is_sidearm())
        {
            return bad(format!("default loadout: sidearm {id} is no offered sidearm"));
        }
        if self.weapon(&self.rules.default_loadout.primary).is_some_and(|w| w.is_sidearm()) {
            return bad("default loadout: the primary is a sidearm".into());
        }
        for w in &self.weapons.weapons {
            let pistol = matches!(w.cls, WeaponClass::Pistol | WeaponClass::HandCannon);
            if pistol != w.is_sidearm() {
                return bad(format!("{}: pistols (and only they) go in the sidearm slot", w.id));
            }
            if w.optional_parts.contains(&AttachmentCategory::Mag) {
                return bad(format!("{}: a gun always carries a magazine", w.id));
            }
        }
        Ok(())
    }

    /// The guns of a slot players may pick: main guns or sidearms, offered ones, with their index in `weapons.ron`.
    pub fn offered_for(&self, slot: SlotKind) -> impl Iterator<Item = (usize, &WeaponSpec)> {
        self.offered_weapons().filter(move |(_, w)| w.slot == slot)
    }

    /// Whether gun `weapon`'s part slot `cat` may be empty (`attachments.ron` `optional`, or the gun's own
    /// `optional_parts`: a pistol's optic).
    pub fn part_optional(&self, weapon: &str, cat: AttachmentCategory) -> bool {
        self.attachments.is_optional(cat) || self.weapon(weapon).is_some_and(|w| w.optional_parts.contains(&cat))
    }

    /// `net.ron`: the offered tick rates hold the default and fit the client id's rate byte
    /// (`vetf_net::client_id`), the default snapshot rate is one a host at the default tick rate may pick, and
    /// every duration is positive.
    fn validate_net(&self) -> Result<(), DataError> {
        let n = &self.net;
        let rates_ok = !n.tick_rates.is_empty()
            && n.tick_rates.contains(&n.tick_hz)
            && n.tick_rates.iter().all(|r| (1..=255).contains(r));
        let snapshots_ok =
            n.snapshot_rates.iter().all(|r| *r > 0) && n.snapshot_rates_for(n.tick_hz).contains(&n.snapshot_hz);
        let times_ok = [n.input_redundancy_s, n.max_rollback_s, n.interpolation_snapshots].iter().all(|t| *t > 0.0);
        let upload_ok = n.upload.player_bytes > 0 && n.upload.warn_mbit > 0.0;
        if rates_ok && snapshots_ok && times_ok && upload_ok {
            Ok(())
        } else {
            Err(DataError::Invalid(
                "net: tick_rates (1-255 Hz) must hold tick_hz, snapshot_hz must be one of snapshot_rates up to                  tick_hz, and the redundancy, rollback, interpolation and upload numbers must be positive"
                    .into(),
            ))
        }
    }

    /// The same data with the simulation at `tick_hz` (a host's pick, or the host's rate a client joined at).
    /// Everything that counts ticks reads the rate from `net.tick_hz`, so this is the only switch. The
    /// fingerprint stays that of the files: host and client compare the numbers, not the session's rate.
    pub fn with_tick_hz(&self, tick_hz: u32) -> GameData {
        let mut d = self.clone();
        d.net.tick_hz = tick_hz.max(1);
        d
    }

    /// This data for a match of variant `v`: its gravity, jump, air control, jetpack and fall damage
    /// (`rules.ron` `variants`), always from the movement as loaded. Standard gives the loaded movement back.
    pub fn with_variant(&self, v: Variant) -> GameData {
        let mut d = self.clone();
        let standard = self.standard_movement.as_deref().cloned().unwrap_or_else(|| self.movement.clone());
        d.movement = standard.clone();
        d.standard_movement = None;
        d.variant = v;
        if let Some(r) = self.rules.variant(v) {
            let air = &mut d.movement.air;
            if r.gravity_mult != 1.0 || r.jump_height_m.is_some() {
                air.gravity *= r.gravity_mult;
                air.jump_height = r.jump_height_m.unwrap_or(air.jump_height);
                air.jump_v0 = (2.0 * air.gravity * air.jump_height).sqrt();
            }
            air.air_accel *= r.air_accel_mult;
            let speed = &mut d.movement.speed;
            for s in [&mut speed.walk, &mut speed.jog, &mut speed.sprint, &mut speed.crouch] {
                *s *= r.move_speed_mult;
            }
            if !r.jetpack {
                d.movement.jetpack.fuel_s = 0.0;
            }
            if !r.fall_damage {
                d.movement.fall_damage.free_drop_m = f32::INFINITY;
            }
            d.standard_movement = Some(Box::new(standard));
        }
        d
    }

    pub fn tick_dt(&self) -> f32 {
        1.0 / self.net.tick_hz as f32
    }

    pub fn weapon(&self, id: &str) -> Option<&WeaponSpec> {
        self.weapons.weapons.iter().find(|w| w.id == id)
    }

    pub fn weapon_index(&self, id: &str) -> Option<usize> {
        self.weapons.weapons.iter().position(|w| w.id == id)
    }

    /// A gun players may pick: it exists and is not hidden (see [`WeaponSpec::hidden`]).
    pub fn offered_weapon(&self, id: &str) -> Option<&WeaponSpec> {
        self.weapon(id).filter(|w| !w.hidden)
    }

    /// The guns players may pick, with their index in `weapons.ron` (indices stay those of the full list).
    pub fn offered_weapons(&self) -> impl Iterator<Item = (usize, &WeaponSpec)> {
        self.weapons.weapons.iter().enumerate().filter(|(_, w)| !w.hidden)
    }

    /// `id` if players may pick it as a main gun, else the default loadout's gun (an old save or preset with a hidden
    /// gun, or a sidearm).
    pub fn offered_weapon_or_default<'a>(&'a self, id: &'a str) -> &'a str {
        if self.offered_weapon(id).is_some_and(|w| !w.is_sidearm()) { id } else { &self.rules.default_loadout.primary }
    }

    /// Resolve an ammo choice for a weapon (None if that gun cannot load it).
    pub fn ammo_for(&self, weapon: &WeaponSpec, choice: AmmoChoice) -> Option<AmmoSpec> {
        self.ammo.resolve(weapon.cls, choice)
    }

    /// What a gun's bullet brings to a wall with this ammo (`penetration.ron`): its calibre's power, scaled by the
    /// ammo's tier.
    pub fn round(&self, weapon: &WeaponSpec, ammo: &AmmoSpec) -> crate::penetration::Round {
        self.penetration.round(&weapon.id, ammo.choice)
    }

    /// A part by id; an old id that now names another part (`attachments.ron` `renamed`) gives that part.
    pub fn attachment(&self, id: &str) -> Option<&AttachmentSpec> {
        let id = self.attachments.renamed.get(id).map_or(id, String::as_str);
        self.attachments.attachments.iter().find(|a| a.id == id)
    }

    pub fn recoil_pattern(&self, weapon: &WeaponSpec) -> Option<&RecoilPattern> {
        match &weapon.recoil {
            RecoilSpec::Pattern(p) => self.recoil_patterns.get(&p.pattern),
            RecoilSpec::Kick(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_data_loads_and_validates() {
        let d = GameData::embedded();
        assert_eq!(d.weapons.weapons.len(), 12);
        // New guns (design/systems/NEW_GUNS.md): the LF-3 Lanternfish energy beam and the WR-8 Walrus pump shotgun.
        let beam = d.weapon("lf3_lanternfish").expect("the Lanternfish");
        assert_eq!((beam.cls, &beam.fire_modes[..], beam.hidden), (WeaponClass::Energy, &[FireMode::Auto][..], false));
        assert!(beam.heat.is_some() && beam.pellets.is_none());
        let walrus = d.weapon("wr8_walrus").expect("the Walrus");
        assert_eq!((walrus.cls, &walrus.fire_modes[..]), (WeaponClass::Shotgun, &[FireMode::Pump][..]));
        assert!(walrus.pump.is_some() && walrus.tube.is_some() && walrus.heat.is_none());
        assert!(d.weapon("ar7_mako").is_some());
        // Round 5: the HX-9 Hornet SMG and the DM-4 Heron marksman rifle.
        assert_eq!(d.weapon("hx9_hornet").map(|w| (w.cls, w.hidden)), Some((WeaponClass::Smg, false)));
        assert_eq!(
            d.weapon("dm4_heron").map(|w| (w.cls, &w.fire_modes[..])),
            Some((WeaponClass::Dmr, &[FireMode::Semi][..]))
        );
        assert_eq!(d.weapon("sk9_skink").map(|w| w.cls), Some(WeaponClass::Smg));
        // ... and the BK-12 Bison pump shotgun: eight pellets, a pump, a tube loaded shell by shell.
        let bison = d.weapon("bk12_bison").expect("the Bison");
        assert_eq!(
            (bison.cls, &bison.fire_modes[..], bison.hidden),
            (WeaponClass::Shotgun, &[FireMode::Pump][..], false)
        );
        assert_eq!(bison.pellets.map(|p| p.count), Some(8));
        assert!(bison.pump.is_some() && bison.tube.is_some() && bison.bolt_cycle_s.is_some());
        let pumps = [bison.id.as_str(), walrus.id.as_str()];
        assert!(
            d.weapons
                .weapons
                .iter()
                .filter(|w| !pumps.contains(&w.id.as_str()))
                .all(|w| w.pellets.is_none() && w.tube.is_none())
        );
        assert!(d.weapons.weapons.iter().filter(|w| w.id != beam.id).all(|w| w.heat.is_none()), "only the beam heats");
        // The LAUNCHERS gun: a grenade launcher no loadout offers.
        let gl = d.weapon("gl6_bullfrog").expect("the GL-6");
        assert_eq!((gl.cls, gl.ballistics, gl.hidden), (WeaponClass::Launcher, Ballistics::Grenade, true));
        assert_ne!(d.fingerprint, 0);
    }

    #[test]
    fn disk_data_matches_embedded() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
        let disk = GameData::load_dir(&dir).expect("load assets/data");
        assert_eq!(disk, GameData::embedded());
    }

    #[test]
    fn recoil_pattern_loops_for_long_mags() {
        let d = GameData::embedded();
        let p = &d.recoil_patterns["mako_recoil_pattern"];
        assert_eq!(p.kick(1), (0.95, 0.0));
        assert_eq!(p.kick(36), (0.08, 0.56));
        // shot 37 continues from index 20 (shot 21): the two full sweeps of the T's bar, period 16
        assert_eq!(p.kick(37), p.kick(21));
        assert_eq!(p.kick(52), p.kick(36));
        assert_eq!(p.kick(53), p.kick(21));
        assert_eq!(p.kick(59), p.kick(27));
    }

    #[test]
    fn attachment_modifiers_multiply() {
        let d = GameData::embedded();
        let t =
            ModifierTotals::combine([d.attachment("mako_stock_precision").unwrap(), d.attachment("grip_t2").unwrap()]);
        assert!((t.recoil_v - 0.55).abs() < 1e-6);
        assert!((t.recoil_h - 0.76).abs() < 1e-6);
        assert!((t.ads_time - 1.1 * 1.03).abs() < 1e-6);
        assert!((t.sway - 0.8 * 0.97).abs() < 1e-6);
        assert_eq!((t.hip_spread, t.cone), (1.0, 1.0));
        // a compensator lowers both axes, and stacks with the stock and the grip
        let t =
            ModifierTotals::combine(["stock_tube_t3", "grip_t3", "comp_556_t3"].map(|id| d.attachment(id).unwrap()));
        assert!((t.recoil_v - 0.5 * 0.8).abs() < 1e-6 && (t.recoil_h - 0.5 * 0.8).abs() < 1e-6);
        assert!(t.hip_spread < 0.8, "a T3 build is tighter on the move: {}", t.hip_spread);
    }

    /// Round 5: a full T3 Mako (T3 stock, grip and compensator) sprays 35-45 % of the plain pattern on both axes,
    /// near a laser at mid range (about -55 to -65 %, ROUND5_GUNS.md), and every tier is a bigger step than the one
    /// below, paid for in aim time, move speed or sway.
    #[test]
    fn t3_is_dramatic_and_every_tier_has_a_weight() {
        let d = GameData::embedded();
        let a = |id: &str| d.attachment(id).unwrap_or_else(|| panic!("{id}"));
        let full = ModifierTotals::combine(["stock_tube_t3", "grip_t3", "comp_556_t3"].map(a));
        for (axis, v) in [("climb", full.recoil_v), ("sweep", full.recoil_h)] {
            assert!((0.35..=0.45).contains(&v), "a full T3 Mako keeps {v} of the {axis}");
        }
        for family in [["stock_tube_t1", "stock_tube_t2", "stock_tube_t3"], ["grip_t1", "grip_t2", "grip_t3"]] {
            let [t1, t2, t3] = family.map(|id| {
                let p = a(id);
                p.recoil_v.or(p.recoil_h).unwrap()
            });
            assert!(t1 < 1.0 && t2 < t1 && t3 < t2, "{family:?}: {t1} {t2} {t3}");
            assert!((t1 - t2) < (t2 - t3), "{family:?}: T3 is the dramatic step");
        }
        let comps = ["comp_556_t1", "comp_556_t2", "comp_556_t3"].map(|id| a(id).recoil_v.unwrap());
        assert!(comps[0] < 1.0 && comps[1] < comps[0] && comps[2] < comps[1], "{comps:?}");
        for p in &d.attachments.attachments {
            let lowers = p.recoil_v.is_some_and(|v| v < 1.0) || p.recoil_h.is_some_and(|h| h < 1.0);
            if lowers && p.tier.unwrap_or(1) > 1 {
                let weight = p.ads_time.is_some_and(|x| x > 1.0)
                    || p.move_mult.is_some_and(|x| x < 1.0)
                    || p.sway.is_some_and(|x| x > 1.0);
                assert!(weight, "{}: a T2 or T3 bonus has a weight", p.id);
            }
        }
    }

    /// Playtest round 3 (DIRECTION_LOG 18): stocks lower only the vertical recoil (the climb), front grips only the
    /// horizontal (the sweep), each by its own amount. A gun's default stock is its plain pattern.
    #[test]
    fn stocks_lower_the_climb_and_grips_the_sweep() {
        let d = GameData::embedded();
        let (mut stocks, mut grips) = (0, 0);
        for w in &d.weapons.weapons {
            let fits = |cat| d.attachments.attachments.iter().filter(move |a| a.cat == cat && a.fits.contains(&w.id));
            let mut amounts = vec![];
            for a in fits(AttachmentCategory::Stock) {
                assert_eq!(a.recoil_h, None, "{}: a stock never touches the sweep", a.id);
                if a.default_for.contains(&w.id) {
                    assert_eq!(a.recoil_v, None, "{}: the default stock is the plain pattern", a.id);
                } else {
                    let v = a.recoil_v.unwrap_or_else(|| panic!("{}: a stock lowers the climb", a.id));
                    assert!((0.45..1.0).contains(&v), "{}: {v}", a.id);
                    amounts.push(v);
                    stocks += 1;
                }
            }
            for a in fits(AttachmentCategory::Under) {
                assert_eq!(a.recoil_v, None, "{}: an under-rail part never touches the climb", a.id);
                if a.id.starts_with("grip_") {
                    let h = a.recoil_h.unwrap_or_else(|| panic!("{}: a front grip lowers the sweep", a.id));
                    assert!((0.45..1.0).contains(&h), "{}: {h}", a.id);
                    assert!(!a.display_name().contains("VERTICAL"), "{}: its name promised vertical recoil", a.id);
                    amounts.push(10.0 + h);
                    grips += 1;
                }
            }
            let n = amounts.len();
            amounts.sort_by(f32::total_cmp);
            amounts.dedup();
            assert_eq!(amounts.len(), n, "{}: every stock and every grip has its own amount", w.id);
        }
        // Per gun: the Mako's tube T1-T3, light and precision, the Warden's folding, the Hornet's tube T1-T3, the
        // Heron's cheek riser, the Bison's tube T1-T3; the three rail grips on the Mako, the Hornet, the Heron and the
        // Bison; new guns (NEW_GUNS.md): the Walrus's tube T1-T3 and the three rail grips on the Walrus and the Lanternfish.
        assert_eq!((stocks, grips), (16, 18), "stocks and grips per gun");
        // Item B: other parts may RAISE recoil. The laser adds a little sweep, the thermal optic a little climb; a
        // part that raises either is never a stock or a grip, and the drum and the UGL stay recoil-neutral.
        let a = |id: &str| d.attachment(id).unwrap();
        assert_eq!((a("laser").recoil_v, a("laser").recoil_h), (None, Some(1.05)));
        assert_eq!((a("optic_thermal").recoil_v, a("optic_thermal").recoil_h), (Some(1.08), None));
        for p in &d.attachments.attachments {
            let raises = p.recoil_v.is_some_and(|v| v > 1.0) || p.recoil_h.is_some_and(|h| h > 1.0);
            let role = p.cat == AttachmentCategory::Stock || p.id.starts_with("grip_");
            assert!(!(raises && role), "{}: a stock or a grip never raises recoil", p.id);
            assert!(
                p.recoil_v.into_iter().chain(p.recoil_h).all(|r| (0.45..1.2).contains(&r)),
                "{}: small steps",
                p.id
            );
        }
        for id in ["mag_drum60", "ugl_launcher"] {
            assert_eq!((a(id).recoil_v, a(id).recoil_h), (None, None), "{id}");
        }
        // The data check holds the roles.
        let mut bad = GameData::embedded();
        bad.attachments.attachments.iter_mut().find(|a| a.id == "mako_stock_light").unwrap().recoil_h = Some(0.9);
        assert!(bad.validate().is_err(), "a stock on the sweep");
        let mut bad = GameData::embedded();
        bad.attachments.attachments.iter_mut().find(|a| a.id == "grip_t2").unwrap().recoil_v = Some(0.9);
        assert!(bad.validate().is_err(), "a grip on the climb");
    }

    #[test]
    fn smg_standard_only_slightly_beats_t1() {
        let d = GameData::embedded();
        let smg = d.ammo.resolve(WeaponClass::Smg, AmmoChoice::STANDARD).unwrap();
        assert!(smg.pen_for_tier(1) >= 1.0 && smg.pen_for_tier(1) <= 1.2);
        assert!(smg.pen[1..].iter().all(|p| *p <= 1.0));
        assert_eq!(smg.pen_for_tier(0), 1.0);
        assert_eq!(smg.label, "STD");
        assert!(smg.player_loadout);
    }

    #[test]
    fn ap_tiers_shred_more() {
        let d = GameData::embedded();
        let ap = |t| {
            d.ammo.resolve(WeaponClass::AssaultRifle, AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: t }).unwrap()
        };
        assert!(ap(1).pen[2] < ap(2).pen[2] && ap(2).pen[2] < ap(3).pen[2]);
        assert!(ap(1).pen.iter().all(|p| *p > 1.0) && ap(1).damage_mult > 1.0);
        assert!(ap(1).gear_cost > 0 && ap(1).gear_cost < ap(3).gear_cost);
        assert_eq!(ap(2).label, "AP II");
        assert!(
            d.ammo.resolve(WeaponClass::AssaultRifle, AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 4 }).is_none()
        );
    }

    #[test]
    fn rip_is_smg_only_and_slugs_shotgun_only() {
        let d = GameData::embedded();
        let rip = AmmoChoice { kind: AmmoKind::Rip, tier: 2 };
        assert!(d.ammo.resolve(WeaponClass::Smg, rip).is_some());
        assert!(d.ammo.resolve(WeaponClass::AssaultRifle, rip).is_none());
        let slug = AmmoChoice { kind: AmmoKind::Slug, tier: 1 };
        assert!(d.ammo.resolve(WeaponClass::Shotgun, slug).is_some());
        assert!(d.ammo.resolve(WeaponClass::AssaultRifle, slug).is_none());
    }

    #[test]
    fn shrapnel_is_npc_only() {
        let d = GameData::embedded();
        let shr = d.ammo.resolve(WeaponClass::AssaultRifle, AmmoChoice { kind: AmmoKind::Shrapnel, tier: 1 }).unwrap();
        assert!(!shr.player_loadout);
        assert!(shr.bypass_chance > 0.0 && shr.bleed.is_some());
    }

    #[test]
    fn mako_standard_is_neutral_against_every_tier() {
        // Keeps the Mako on the design's numbers: nothing pierced in the design, nothing is multiplied here.
        let d = GameData::embedded();
        let a = d.ammo_for(d.weapon("ar7_mako").unwrap(), AmmoChoice::STANDARD).unwrap();
        assert_eq!(a.pen, [1.0; 4]);
        assert_eq!((a.damage_mult, a.flesh_mult, a.spill_mult), (1.0, 1.0, 1.0));
    }

    /// Free-for-all: its own limits in rules.ron, team deathmatch's switches, no teams.
    #[test]
    fn free_for_all_rules() {
        let d = GameData::embedded();
        let ffa = d.rules.deathmatch(Mode::Ffa);
        assert_eq!(ffa, &d.rules.ffa);
        assert_eq!(d.rules.deathmatch(Mode::Tdm), &d.rules.tdm);
        assert_eq!(d.rules.deathmatch(Mode::Range), &d.rules.tdm, "the range respawns like team deathmatch");
        assert_eq!(ffa.score_limit, 25);
        assert_eq!(ffa.max_players, 8);
        assert_eq!(ffa.kill_refill_mags, d.rules.tdm.kill_refill_mags);
        assert!(ffa.spawn_slack_m > 0.0 && d.rules.tdm.spawn_slack_m == 0.0);
        assert_eq!(d.rules.rulesets.get(Mode::Ffa), d.rules.rulesets.tdm, "same switches as team deathmatch");
        assert_eq!(d.items.kits.get(Mode::Ffa), d.items.kits.get(Mode::Tdm), "the deathmatch kit");
        assert!(Mode::Tdm.has_teams() && !Mode::Ffa.has_teams() && !Mode::Range.has_teams());
        assert!(Mode::Tdm.is_deathmatch() && Mode::Ffa.is_deathmatch() && !Mode::Range.is_deathmatch());
        // The death screen: RESPAWN after the timer, and a fallback respawn for players who never press it.
        for mode in Mode::ALL {
            let r = d.rules.deathmatch(mode);
            assert!(r.respawn_s > 0.0, "{mode:?}: a respawn timer");
            assert!(r.auto_respawn_s > 0.0, "{mode:?}: time to read the death screen before the fallback");
            // Assists: some real damage, recently (not a single graze, not a fight long over).
            assert!(r.assist_min_damage > 0.0 && r.assist_window_s > 0.0, "{mode:?}: an assist rule");
        }
        assert_eq!((d.rules.tdm.assist_min_damage, d.rules.tdm.assist_window_s), (40.0, 10.0));
    }

    /// Item C: the host's lobby settings open with each mode's rules.ron values, inside the steppers' ranges;
    /// a range that cannot hold its defaults, refills more than 2 magazines or allows a 0 s respawn is refused.
    #[test]
    fn lobby_setting_ranges_hold_the_defaults() {
        let d = GameData::embedded();
        let r = d.rules.lobby_settings;
        let modes = [("tdm", &d.rules.tdm), ("ffa", &d.rules.ffa)];
        assert_eq!(r.problem(&modes), None);
        for (_, rules) in modes {
            let m = rules.settings();
            assert_eq!((m.time_limit_s, m.respawn_s), (rules.time_limit_s, rules.respawn_s));
            assert_eq!((m.kill_refill_mags, m.gear_budget), (rules.kill_refill_mags, rules.gear_budget));
        }
        assert_eq!((r.kill_refill_mags.min, r.kill_refill_mags.max), (0, 2), "0, 1 or 2 magazines");
        assert_eq!(r.get(MatchSetting::MaxPlayers), None, "the mode's seats bound MAX PLAYERS");
        assert_eq!((r.score_limit.clamp(0), r.score_limit.clamp(u32::MAX)), (r.score_limit.min, r.score_limit.max));
        let bad = |f: fn(&mut LobbySettingRanges)| {
            let mut x = r;
            f(&mut x);
            x.problem(&modes)
        };
        assert!(bad(|x| x.kill_refill_mags.max = 3).is_some());
        assert!(bad(|x| x.respawn_s.min = 0).is_some());
        assert!(bad(|x| x.gear_budget.step = 0).is_some());
        assert!(bad(|x| x.score_limit = SettingRange { min: 60, max: 100, step: 5 }).is_some(), "50 is outside");
        assert!(bad(|x| x.time_limit_min.max = 5).is_some(), "10 minutes is outside");
    }

    /// The SMG is out for now (DIRECTION_LOG: "remove the smg for now"): its data stays, hidden, so the
    /// players' guns are the Mako and the Warden, and a hidden gun falls back to the default loadout's.
    #[test]
    fn the_skink_is_hidden_but_kept() {
        let d = GameData::embedded();
        let skink = d.weapon("sk9_skink").expect("its tuning stays in weapons.ron");
        assert!(skink.hidden);
        assert!(d.offered_weapon("sk9_skink").is_none());
        let offered: Vec<(usize, &str)> = d.offered_for(SlotKind::Primary).map(|(i, w)| (i, w.id.as_str())).collect();
        // Round 5: the HX-9 Hornet takes the Skink's place in the loadout; the Skink stays hidden.
        assert_eq!(
            offered,
            [
                (0, "ar7_mako"),
                (1, "vk50_warden"),
                (4, "hx9_hornet"),
                (5, "dm4_heron"),
                (6, "bk12_bison"),
                (9, "lf3_lanternfish"),
                (10, "wr8_walrus")
            ],
            "indices of the full list"
        );
        // The sidearms (weapon slots round) go in their own slot, after them.
        let sidearms: Vec<(usize, &str)> = d.offered_for(SlotKind::Sidearm).map(|(i, w)| (i, w.id.as_str())).collect();
        assert_eq!(sidearms, [(7, "hc50_mastiff"), (8, "fp57_wren")]);
        assert_eq!(d.offered_weapons().count(), 9, "with the new guns' two primaries");
        assert_eq!(d.offered_weapon_or_default("fp57_wren"), "ar7_mako", "a sidearm is no primary");
        assert_eq!(d.offered_weapon_or_default("sk9_skink"), "ar7_mako");
        assert_eq!(d.offered_weapon_or_default("nope"), "ar7_mako");
        assert_eq!(d.offered_weapon_or_default("vk50_warden"), "vk50_warden");
        // A hidden gun cannot be the default loadout's.
        let mut bad = d.clone();
        bad.rules.default_loadout.primary = "sk9_skink".into();
        bad.rules.default_loadout.attachments.clear();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn broken_data_is_rejected() {
        let mut d = GameData::embedded();
        d.weapons.weapons[0].mag_default = "optic_holo".into();
        assert!(d.validate().is_err());
        // the deathmatch picks
        let broken = |f: &dyn Fn(&mut DeathmatchLoadout)| {
            let mut d = GameData::embedded();
            f(&mut d.rules.deathmatch_loadout);
            d.validate().is_err()
        };
        assert!(broken(&|k| k.tank_points[0] = 9), "grade I dearer than II");
        assert!(broken(&|k| k.mags = 7));
        assert!(broken(&|k| _ = k.mag_points.insert("optic_holo".into(), 1)), "not a magazine");
        assert!(broken(&|k| _ = k.optic_points.insert("mag_45".into(), 1)), "not an optic");
        assert!(broken(&|k| _ = k.optic_points.insert("optic_holo".into(), 1)), "a gun's default optic");
        assert!(broken(&|k| _ = k.part_points.insert("mag_45".into(), 1)), "a magazine in part_points");
        assert!(broken(&|k| _ = k.part_points.insert("grip_t2".into(), 3)), "a tiered part pays its tier");
        assert!(broken(&|k| _ = k.part_points.insert("mako_stock_standard".into(), 1)), "a gun's default part");
    }

    /// Item 8d: the Warden's sniper scope zooms 6x-12x and the new 1-3x variable optic (an extra, dearer choice
    /// next to the fixed 3x, which stays) zooms 1x-3x, on the same guns as the 3x. Zoom ranges live in the data
    /// and the data check holds them.
    #[test]
    fn variable_optics_have_a_zoom_range() {
        let d = GameData::embedded();
        let a = |id: &str| d.attachment(id).unwrap_or_else(|| panic!("{id}"));
        let (sniper, var, fixed) = (a("optic_sniper"), a("optic_1_3x"), a("optic_3x"));
        assert_eq!(sniper.zoom, Some(Zoom::Variable([6.0, 12.0])));
        assert_eq!((sniper.zoom_range(), sniper.start_zoom()), (Some((6.0, 12.0)), 6.0));
        assert_eq!(var.cat, AttachmentCategory::Optic);
        assert_eq!((var.zoom_range(), var.start_zoom()), (Some((1.0, 3.0)), 1.0));
        // The 1-3x fits the guns the 3x fits, and the Hornet too (round 5: the SMG takes no fixed 3x).
        let mut fits = fixed.fits.clone();
        fits.push("hx9_hornet".into());
        fits.sort();
        let mut var_fits = var.fits.clone();
        var_fits.sort();
        assert_eq!(var_fits, fits, "the 1-3x fits the 3x's guns and the Hornet");
        assert!(var.default_for.is_empty(), "an extra pick, never a gun's default");
        assert!(!var.display_name().is_empty() && !var.blurb.is_empty());
        assert_eq!(fixed.zoom, Some(Zoom::Fixed(3.0)), "the fixed 3x stays");
        assert_eq!(fixed.zoom_range(), None);
        let k = &d.rules.deathmatch_loadout;
        assert_eq!((k.optic_points("optic_1_3x"), k.optic_points("optic_3x")), (1, 0), "dearer than the 3x");
        assert_eq!(k.part_points(var), 1);
        assert_eq!(k.part_points(a("mag_drum60")), 2);
        assert_eq!(k.part_points(a("mako_stock_standard")), 0);
        // clamping
        assert_eq!(Zoom::Variable([6.0, 12.0]).clamp(20.0), 12.0);
        assert_eq!(Zoom::Variable([6.0, 12.0]).clamp(2.0), 6.0);
        assert_eq!(Zoom::Variable([6.0, 12.0]).clamp(f32::NAN), 6.0);
        assert_eq!(Zoom::Fixed(3.0).clamp(9.0), 3.0);
        // the data check
        let broken = |f: &dyn Fn(&mut AttachmentSpec)| {
            let mut d = GameData::embedded();
            f(d.attachments.attachments.iter_mut().find(|a| a.id == "optic_1_3x").unwrap());
            d.validate().is_err()
        };
        assert!(!broken(&|_| ()));
        assert!(broken(&|a| a.zoom = Some(Zoom::Variable([3.0, 1.0]))), "a falling range");
        assert!(broken(&|a| a.zoom = Some(Zoom::Variable([0.5, 3.0]))), "below 1x");
        assert!(broken(&|a| a.zoom_default = Some(4.0)), "a default outside the range");
        assert!(broken(&|a| a.cat = AttachmentCategory::Side), "a zoom on a non-optic");
        let mut d3 = GameData::embedded();
        d3.attachments.attachments.iter_mut().find(|a| a.id == "optic_3x").unwrap().zoom_default = Some(3.0);
        assert!(d3.validate().is_err(), "a default needs a variable range");
        // RON: a fixed zoom is a number, a variable one a [min, max] pair
        let z: Option<Zoom> = ron::from_str("Some([1.0, 3.0])").unwrap();
        assert_eq!(z, Some(Zoom::Variable([1.0, 3.0])));
        assert_eq!(ron::from_str::<Option<Zoom>>("Some(3.0)").unwrap(), Some(Zoom::Fixed(3.0)));
    }

    /// The tanks' points, and their weight: a better one costs more, and none is the lightest and free.
    #[test]
    fn deathmatch_tanks() {
        let d = GameData::embedded();
        let k = &d.rules.deathmatch_loadout;
        assert_eq!(k.mags, 6, "everyone carries six magazines");
        let points: Vec<u32> = (0..=5).map(|g| k.tank_points(g)).collect();
        assert_eq!(points, [0, 1, 2, 3, 5, 0]);
        let speed: Vec<f32> = (0..=4).map(|g| d.armor.effects(d.shield.weight(g)).move_mult).collect();
        assert!(speed.windows(2).all(|w| w[1] <= w[0]), "a better tank never makes you faster: {speed:?}");
        assert_eq!(k.mag_points("mag_30"), 0);
        assert_eq!(k.mag_points("mag_drum60"), 2);
    }

    /// SKYSHOT lets each player choose the Warden's optic and nothing else (user: "flying scoutsman should allow you
    /// to choose a visor"); LAUNCHERS has no choice and so no Loadout screen; Standard keeps the full one.
    #[test]
    fn skyshot_players_choose_the_optic_only() {
        let d = GameData::embedded();
        let sky = d.rules.variant(Variant::Skyshot).and_then(|r| r.fixed_loadout.as_ref()).unwrap();
        assert_eq!(sky.choose, [AttachmentCategory::Optic]);
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(sky.attachments_with(&d, &[]), ids(&["optic_sniper"]), "the 6-12x until they pick");
        assert_eq!(sky.attachments_with(&d, &ids(&["optic_3x"])), ids(&["optic_3x"]));
        // Only the optic: a stock, a magazine, a suppressor or a part of another gun stay the variant's.
        let picked = ids(&["warden_stock_folding", "mag_8", "supp_338", "optic_thermal"]);
        assert_eq!(sky.attachments_with(&d, &picked), ids(&["optic_thermal"]));
        assert_eq!(sky.attachments_with(&d, &ids(&["optic_holo", "nope"])), ids(&["optic_holo"]));
        assert_eq!(sky.attachments_with(&d, &ids(&["comp_556_t3"])), ids(&["optic_sniper"]), "not a Warden part");
        assert!(d.rules.loadout_screen(Variant::Standard) && d.rules.loadout_screen(Variant::Skyshot));
        assert!(!d.rules.loadout_screen(Variant::Launchers), "LAUNCHERS has nothing to choose");
        // The data check: a chosen slot must offer a choice.
        let mut bad = d.clone();
        let l = bad.rules.variants.get_mut(&Variant::Launchers).unwrap().fixed_loadout.as_mut().unwrap();
        l.choose = vec![AttachmentCategory::Stock];
        assert!(bad.validate().is_err(), "the GL-6 has one stock at most");
    }

    /// Spread tuning can never make moving as accurate as standing still, a faster state tighter than a slower one,
    /// or aimed fire wider than hip fire (DIRECTION_LOG 17).
    #[test]
    fn spread_that_rewards_moving_is_rejected() {
        let ok = GameData::embedded();
        assert!(ok.validate().is_ok());
        type Break = fn(&mut SpreadSpec);
        let broken: [(&str, Break); 9] = [
            ("no cone at a walk", |s| s.walk_hip = 0.0),
            ("a jog tighter than a walk", |s| s.move_full_hip = s.walk_hip * 0.5),
            ("a sprint tighter than a jog", |s| s.sprint_hip = s.move_full_hip * 0.5),
            ("a slide tighter than a sprint", |s| s.slide = s.sprint_hip * 0.5),
            ("the air tighter than a sprint", |s| s.air = s.sprint_hip * 0.5),
            ("aimed wider than hip", |s| s.ads_move_mult = 1.5),
            ("aimed bloom past hip bloom", |s| s.bloom_max_ads = s.bloom_max_hip + 1.0),
            ("no still threshold", |s| s.move_threshold_frac = 0.0),
            ("a NaN cone", |s| s.zipline = f32::NAN),
        ];
        for (why, f) in broken {
            let mut d = ok.clone();
            f(&mut d.weapons.weapons[0].spread_deg);
            assert!(d.validate().is_err(), "{why}");
        }
    }
}
