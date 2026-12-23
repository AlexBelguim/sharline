//! Damage pipeline (design/systems/diagrams/damage_flow.png): raw damage -> shield -> zone HP -> result.
//!
//! Shield rule (DIRECTION_LOG 83): while there is fuel in the shield tank ([`crate::shield`]) a hit anywhere burns fuel,
//! scaled by the ammo's shield-damage multiplier (`pen`) for the tank's grade, and zone HP takes nothing; the bullet
//! that empties the tank carries its leftover on to HP. Runs on the host only.

use crate::data::{AmmoSpec, BleedSpec, SpillToTorso, WeaponSpec};
use crate::shield::{ShieldState, Tank};
use crate::zone::{Zone, ZoneSet, ZoneTable};
use serde::{Deserialize, Serialize};

/// Damage after range falloff, before zone multipliers. Linear between falloff points; past the last
/// point the weapon does `min_damage`.
pub fn falloff(weapon: &WeaponSpec, range_m: f32) -> f32 {
    let pts = &weapon.falloff;
    let Some(&(r0, d0)) = pts.first() else {
        return weapon.damage;
    };
    if range_m <= r0 {
        return d0;
    }
    for w in pts.windows(2) {
        let ((ra, da), (rb, db)) = (w[0], w[1]);
        if range_m <= rb {
            return da + (db - da) * (range_m - ra) / (rb - ra);
        }
    }
    weapon.min_damage
}

/// Bullet damage at a range on a zone, before the shield and the ammo's shield / flesh multipliers.
pub fn raw_damage(weapon: &WeaponSpec, range_m: f32, zone: Zone) -> f32 {
    falloff(weapon, range_m) * weapon.zone_mult[zone]
}

// ---------------------------------------------------------------------------------------------- health

/// Per-zone HP. Head or torso at 0 kills; arms or legs at 0 break and pass further damage to the torso.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Health {
    pub hp: ZoneTable<f32>,
    /// The most each zone can hold now: repairs in a raid wear it down ([`Health::repair`]).
    pub max: ZoneTable<f32>,
    /// What each zone started the life with.
    pub full: ZoneTable<f32>,
    pub dead: bool,
    pub bleeding: Bleeding,
    /// No zone drops below this share of its max (0: no floor): a quest's boss who cannot be beaten.
    #[serde(default)]
    pub floor: f32,
}

/// Fragment bleeding per zone (Shrapnel). Each fragment adds a stack; untreated zones lose `active` HP/s.
/// Treatment (a future medkit) drops a zone to its `residual`, which stays until respawn: fragments
/// "cannot be removed fully".
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Bleeding {
    pub stacks: ZoneTable<u8>,
    /// HP per second the zone is losing now.
    pub active: ZoneTable<f32>,
    /// What treatment cannot remove (HP per second).
    pub residual: ZoneTable<f32>,
}

impl Bleeding {
    /// A fragment lodged in `zone`. Stacks past the round's maximum do nothing.
    pub fn add_stack(&mut self, zone: Zone, spec: &BleedSpec) -> bool {
        if self.stacks[zone] >= spec.max_stacks {
            return false;
        }
        self.stacks[zone] += 1;
        self.active[zone] += spec.hp_per_s;
        self.residual[zone] += spec.residual_hp_per_s;
        true
    }

    /// Stop what can be stopped in `zone`.
    pub fn treat(&mut self, zone: Zone) {
        self.active[zone] = self.residual[zone];
    }

    pub fn is_bleeding(&self) -> bool {
        self.active.iter().any(|(_, r)| *r > 0.0)
    }

    pub fn zones(&self) -> ZoneSet {
        let mut s = ZoneSet::EMPTY;
        for (z, r) in self.active.iter() {
            if *r > 0.0 {
                s.insert(z);
            }
        }
        s
    }
}

/// What a call to [`Health::apply`] did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HpOutcome {
    /// HP removed per zone (spill included), clamped to what the zone had left.
    pub removed: ZoneTable<f32>,
    pub newly_broken: ZoneSet,
    pub died: bool,
}

impl Health {
    pub fn new(max: ZoneTable<f32>) -> Self {
        Self { hp: max, max, full: max, dead: false, bleeding: Bleeding::default(), floor: 0.0 }
    }

    /// Lose this tick's bleeding (broken limbs keep spilling into the torso).
    pub fn tick_bleeding(&mut self, spill: &SpillToTorso, dt: f32) -> HpOutcome {
        let mut out = HpOutcome::default();
        for zone in Zone::ALL {
            let rate = self.bleeding.active[zone];
            if rate > 0.0 {
                self.apply_inner(zone, rate * dt, spill, &mut out);
            }
        }
        out
    }

    pub fn is_broken(&self, zone: Zone) -> bool {
        !zone.is_vital() && self.hp[zone] <= 0.0
    }

    pub fn broken(&self) -> ZoneSet {
        let mut s = ZoneSet::EMPTY;
        for z in [Zone::Arms, Zone::Legs] {
            if self.is_broken(z) {
                s.insert(z);
            }
        }
        s
    }

    /// Apply `dmg` to `zone`, spilling to the torso for broken limbs.
    pub fn apply(&mut self, zone: Zone, dmg: f32, spill: &SpillToTorso) -> HpOutcome {
        let mut out = HpOutcome::default();
        self.apply_inner(zone, dmg, spill, &mut out);
        out
    }

    fn apply_inner(&mut self, zone: Zone, dmg: f32, spill: &SpillToTorso, out: &mut HpOutcome) {
        if dmg <= 0.0 || self.dead {
            return;
        }
        if let Some(f) = spill.factor(zone)
            && self.hp[zone] <= 0.0
        {
            self.apply_inner(Zone::Torso, dmg * f, spill, out);
            return;
        }
        let before = self.hp[zone];
        let dmg = if self.floor > 0.0 { dmg.min((before - self.max[zone] * self.floor).max(0.0)) } else { dmg };
        self.hp[zone] = before - dmg;
        out.removed[zone] += dmg.min(before.max(0.0));
        if self.hp[zone] <= 0.0 {
            if zone.is_vital() {
                self.dead = true;
                out.died = true;
            } else {
                let over = -self.hp[zone];
                self.hp[zone] = 0.0;
                out.newly_broken.insert(zone);
                if let Some(f) = spill.factor(zone) {
                    self.apply_inner(Zone::Torso, over * f, spill, out);
                }
            }
        }
    }

    /// Repair a zone with an item: `wear.share` of what it gains comes off the most it can hold, down to `wear.floor`
    /// of what it started with.
    pub fn repair(&mut self, zone: Zone, amount: f32, wear: crate::items::Wear) {
        let before = self.hp[zone].max(0.0);
        self.heal(zone, amount);
        let gained = self.hp[zone] - before;
        if !self.dead && gained > 0.0 && wear.share > 0.0 {
            let most = (self.max[zone] - gained * wear.share).max(self.full[zone] * wear.floor).min(self.max[zone]);
            self.max[zone] = most;
            self.hp[zone] = self.hp[zone].min(most);
        }
    }

    /// Heal a zone (items, Solace). Does nothing to the dead.
    pub fn heal(&mut self, zone: Zone, amount: f32) {
        if !self.dead {
            self.hp[zone] = (self.hp[zone].max(0.0) + amount).min(self.max[zone]);
        }
    }
}

// ---------------------------------------------------------------------------------------------- one hit

/// What the shield did with one hit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Absorb {
    /// Damage that goes on to zone HP: the leftover of the bullet that emptied the tank, or everything when
    /// the shield is down or the round slipped past it.
    pub to_hp: f32,
    pub absorbed: f32,
    pub broke: bool,
    pub bypassed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HitReport {
    pub zone: Option<Zone>,
    /// Bullet damage after falloff, zone and ammo damage multipliers.
    pub raw: f32,
    pub absorbed: f32,
    /// Damage that reached zone HP before spill.
    pub to_hp: f32,
    pub shield_broke: bool,
    /// The round slipped past a holding shield (Shrapnel).
    pub bypassed: bool,
    /// A fragment started (or deepened) a bleed.
    pub bleed_added: bool,
    pub newly_broken: ZoneSet,
    pub killed: bool,
}

impl HitReport {
    pub fn hit_shield(&self) -> bool {
        self.absorbed > 0.0
    }
}

/// Resolve one bullet against a target's shield and health (steps 4-6 of the damage flow).
/// `spill` is the base limb -> torso spill; the ammo scales it. `bypass_roll` is a deterministic [0, 1)
/// roll for rounds with a bypass chance (pass 1.0 for "never").
#[allow(clippy::too_many_arguments)]
pub fn resolve_hit(
    weapon: &WeaponSpec,
    ammo: &AmmoSpec,
    range_m: f32,
    zone: Zone,
    spill: &SpillToTorso,
    tank: &Tank,
    shield: &mut ShieldState,
    health: &mut Health,
    bypass_roll: f32,
) -> HitReport {
    let raw = bullet_damage(weapon, ammo, range_m, zone);
    resolve_damage(raw, ammo, zone, spill, tank, shield, health, bypass_roll)
}

/// A bullet's damage on `zone` at `range_m` with this ammo, before the shield. A slug carries its damage further: the
/// gun's falloff, stretched by the round's `range_mult`.
fn bullet_damage(weapon: &WeaponSpec, ammo: &AmmoSpec, range_m: f32, zone: Zone) -> f32 {
    raw_damage(weapon, range_m / ammo.range_mult.max(1e-3), zone) * ammo.damage_mult
}

/// `raw` damage (falloff, zone, ammo and walls applied) through the shield, then to health.
#[allow(clippy::too_many_arguments)]
fn resolve_damage(
    raw: f32,
    ammo: &AmmoSpec,
    zone: Zone,
    spill: &SpillToTorso,
    tank: &Tank,
    shield: &mut ShieldState,
    health: &mut Health,
    bypass_roll: f32,
) -> HitReport {
    let a = shield.absorb(tank, raw, ammo, bypass_roll);
    let hp = health.apply(zone, a.to_hp, &ammo.spill(spill));
    let bleed_added = match ammo.bleed {
        Some(b) if a.to_hp > 0.0 && !health.dead => health.bleeding.add_stack(zone, &b),
        _ => false,
    };
    HitReport {
        zone: Some(zone),
        raw,
        absorbed: a.absorbed,
        to_hp: a.to_hp,
        shield_broke: a.broke,
        bypassed: a.bypassed,
        bleed_added,
        newly_broken: hp.newly_broken,
        killed: hp.died,
    }
}

/// One pellet of a shot that landed (round 5): its zone, range and shield-bypass roll, and the share of its damage the
/// walls it went through left it (bullet penetration, DESIGN_DELTAS 69; 1 in the open).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PelletLanded {
    pub zone: Zone,
    pub range_m: f32,
    pub bypass_roll: f32,
    pub wall_mult: f32,
}

impl PelletLanded {
    /// A pellet (or bullet) that met nothing on the way.
    pub fn open(zone: Zone, range_m: f32, bypass_roll: f32) -> Self {
        Self { zone, range_m, bypass_roll, wall_mult: 1.0 }
    }
}

/// The pellets of one shotgun shot that hit one player, landed one after another ([`resolve_hit`] each, so the
/// first pellets break the shield and the rest reach flesh) and reported as one hit: the damage summed, the zone the
/// head if any pellet found it (else the first pellet's), the shield broken or a bleed started by any. Pellets after
/// the one that kills do nothing. A bullet is a shot of one pellet. A pellet that came through a wall does the share
/// of its damage the wall left it (`wall_mult`), shield and flesh alike.
#[allow(clippy::too_many_arguments)]
pub fn resolve_pellets(
    weapon: &WeaponSpec,
    ammo: &AmmoSpec,
    pellets: &[PelletLanded],
    spill: &SpillToTorso,
    tank: &Tank,
    shield: &mut ShieldState,
    health: &mut Health,
) -> HitReport {
    let mut total = HitReport::default();
    for p in pellets {
        if health.dead {
            break;
        }
        let raw = bullet_damage(weapon, ammo, p.range_m, p.zone) * p.wall_mult;
        let r = resolve_damage(raw, ammo, p.zone, spill, tank, shield, health, p.bypass_roll);
        if total.zone.is_none() || p.zone == Zone::Head {
            total.zone = Some(p.zone);
        }
        total.raw += r.raw;
        total.absorbed += r.absorbed;
        total.to_hp += r.to_hp;
        total.shield_broke |= r.shield_broke;
        total.bypassed |= r.bypassed;
        total.bleed_added |= r.bleed_added;
        total.newly_broken.0 |= r.newly_broken.0;
        total.killed |= r.killed;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{AmmoChoice, AmmoKind, GameData, WeaponClass};

    const NEVER: f32 = 1.0;

    fn ammo(d: &GameData, weapon: &str, kind: AmmoKind, tier: u8) -> AmmoSpec {
        d.ammo_for(d.weapon(weapon).unwrap(), AmmoChoice { kind, tier }).unwrap()
    }

    fn class_ammo(d: &GameData, class: WeaponClass, kind: AmmoKind, tier: u8) -> AmmoSpec {
        d.ammo.resolve(class, AmmoChoice { kind, tier }).unwrap()
    }

    fn hit(
        d: &GameData,
        w: &WeaponSpec,
        a: &AmmoSpec,
        z: Zone,
        spec: &Tank,
        shield: &mut ShieldState,
        hp: &mut Health,
    ) -> HitReport {
        resolve_hit(w, a, 10.0, z, &d.weapons.spill_to_torso, spec, shield, hp, NEVER)
    }

    /// The Mako with the design's damage numbers (design/systems/data/weapons.slice.json). The live Mako hits harder
    /// since playtest round 1 (game/DESIGN_DELTAS.md section 9; pinned in tests/balance.rs); the damage model is
    /// still checked against the design's Python model with the numbers that model uses.
    fn design_mako(d: &GameData) -> WeaponSpec {
        let mut w = d.weapon("ar7_mako").unwrap().clone();
        w.damage = 37.0;
        w.falloff = vec![(0.0, 37.0), (25.0, 37.0), (50.0, 31.0), (80.0, 27.0)];
        w.min_damage = 27.0;
        w.zone_mult = ZoneTable { head: 1.3, torso: 1.0, arms: 0.8, legs: 0.85 };
        w
    }

    /// The design's model (design/systems/tools/slice_data.py) with no shield: shots to kill for the Mako per zone
    /// (head, torso, arms, legs) at 10 / 40 / 80 m, Standard rounds.
    #[test]
    fn mako_shots_to_kill_match_design_model() {
        let d = GameData::embedded();
        let w = design_mako(&d);
        let std = ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        for (range, expect) in [(10.0, [1, 4, 10, 9]), (40.0, [2, 4, 11, 10]), (80.0, [2, 5, 13, 12])] {
            let got = Zone::ALL.map(|z| shots_to_kill(&d, &w, &std, 0, z, range));
            assert_eq!(got, expect, "{range} m");
        }
    }

    fn shots_to_kill(d: &GameData, w: &WeaponSpec, ammo: &AmmoSpec, grade: u8, zone: Zone, range: f32) -> u32 {
        let tank = d.shield.tank(grade);
        let (mut shield, mut hp) = (ShieldState::full(&tank), Health::new(d.armor.zone_hp));
        for n in 1..400 {
            if resolve_hit(w, ammo, range, zone, &d.weapons.spill_to_torso, &tank, &mut shield, &mut hp, NEVER).killed {
                return n;
            }
        }
        panic!("never died");
    }

    /// A better tank never dies sooner, on any zone, and the best one buys time on every zone.
    #[test]
    fn a_better_tank_lasts_longer() {
        let d = GameData::embedded();
        let w = d.weapon("ar7_mako").unwrap();
        let std = ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        for z in Zone::ALL {
            let n: Vec<u32> = (0..=4).map(|g| shots_to_kill(&d, w, &std, g, z, 10.0)).collect();
            assert!(n.windows(2).all(|p| p[1] >= p[0]) && n[4] > n[0], "{z:?}: {n:?}");
        }
    }

    #[test]
    fn falloff_curve() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let warden = d.weapon("vk50_warden").unwrap();
        for (r, want) in
            [(0.0, 46.0), (35.0, 46.0), (47.5, 44.0), (60.0, 42.0), (75.0, 40.0), (90.0, 38.0), (300.0, 38.0)]
        {
            assert!((falloff(mako, r) - want).abs() < 1e-4, "mako {r}");
        }
        let skink = d.weapon("sk9_skink").unwrap();
        for (r, want) in [(5.0, 36.0), (10.0, 36.0), (15.0, 29.333), (25.0, 16.0), (32.5, 13.0), (60.0, 10.0)] {
            assert!((falloff(skink, r) - want).abs() < 1e-3, "skink {r}");
        }
        for (r, want) in [(60.0, 160.0), (90.0, 155.0), (135.0, 145.0), (400.0, 140.0)] {
            assert!((falloff(warden, r) - want).abs() < 1e-4, "warden {r}");
        }
    }

    /// One shield for the whole body: hits on different zones burn the same fuel, and HP takes nothing until it is gone.
    #[test]
    fn every_zone_burns_the_same_fuel() {
        let d = GameData::embedded();
        let w = &design_mako(&d);
        let std = ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        let tank = d.shield.tank(4);
        let (mut shield, mut hp) = (ShieldState::full(&tank), Health::new(d.armor.zone_hp));
        let legs = hit(&d, w, &std, Zone::Legs, &tank, &mut shield, &mut hp);
        let head = hit(&d, w, &std, Zone::Head, &tank, &mut shield, &mut hp);
        assert_eq!((legs.to_hp, head.to_hp), (0.0, 0.0));
        assert_eq!(hp.hp, hp.max);
        assert!((shield.fuel - (tank.capacity - legs.absorbed - head.absorbed)).abs() < 1e-3);
        let mut broke = 0;
        while !hp.dead {
            broke += hit(&d, w, &std, Zone::Torso, &tank, &mut shield, &mut hp).shield_broke as u32;
        }
        assert_eq!(broke, 1, "the shield breaks once");
    }

    #[test]
    fn pen_scales_shield_damage_and_converts_leftover_back() {
        let d = GameData::embedded();
        let w = &design_mako(&d);
        let ap = ammo(&d, "ar7_mako", AmmoKind::ArmorPiercing, 3);
        let tank = d.shield.tank(1);
        let (mut shield, mut hp) =
            (ShieldState { fuel: 20.0, grade: 1, ..Default::default() }, Health::new(d.armor.zone_hp));
        let r = hit(&d, w, &ap, Zone::Torso, &tank, &mut shield, &mut hp);
        let (dmg, pen) = (37.0 * ap.damage_mult, ap.pen[0]);
        let leftover = (dmg * pen - 20.0) / pen * ap.flesh_mult;
        assert!(r.shield_broke && (r.to_hp - leftover).abs() < 1e-3, "{} vs {leftover}", r.to_hp);
    }

    #[test]
    fn broken_legs_spill_to_torso() {
        let d = GameData::embedded();
        let w = &design_mako(&d);
        let ammo = &ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        let spec = Tank::NONE;
        let mut shield = ShieldState::full(&spec);
        let mut hp = Health::new(d.armor.zone_hp);
        let mut broke = ZoneSet::EMPTY;
        for _ in 0..3 {
            broke.0 |= hit(&d, w, ammo, Zone::Legs, &spec, &mut shield, &mut hp).newly_broken.0;
        }
        // 3 x 31.45 = 94.35 on 85 HP legs: 9.35 over, x0.7 into the torso (design oracle: 113.455)
        assert!(broke.contains(Zone::Legs));
        assert_eq!(hp.hp.legs, 0.0);
        assert!((hp.hp.torso - 113.455).abs() < 1e-3);
        assert!(hp.is_broken(Zone::Legs));
    }

    /// AP breaks a shield in fewer shots; RIP kills an unshielded target faster than Standard (SMG).
    #[test]
    fn ammo_types_trade_shield_against_flesh() {
        let d = GameData::embedded();
        let spill = &d.weapons.spill_to_torso;
        let shots_to_break = |w: &WeaponSpec, a: &AmmoSpec| {
            let spec = d.shield.tank(4);
            let (mut shield, mut hp) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
            (1..50)
                .find(|_| resolve_hit(w, a, 10.0, Zone::Torso, spill, &spec, &mut shield, &mut hp, NEVER).shield_broke)
                .unwrap()
        };
        let mako = d.weapon("ar7_mako").unwrap();
        let std = ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        assert!(shots_to_break(mako, &ammo(&d, "ar7_mako", AmmoKind::ArmorPiercing, 3)) < shots_to_break(mako, &std));
        // RIP vs flesh, using the Mako's numbers with SMG-class rounds (only the multipliers matter here)
        let kill_bare = |a: &AmmoSpec| {
            let spec = Tank::NONE;
            let (mut shield, mut hp) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
            (1..50)
                .find(|_| resolve_hit(mako, a, 10.0, Zone::Legs, spill, &spec, &mut shield, &mut hp, NEVER).killed)
                .unwrap()
        };
        let smg_std = class_ammo(&d, WeaponClass::Smg, AmmoKind::Standard, 1);
        let rip3 = class_ammo(&d, WeaponClass::Smg, AmmoKind::Rip, 3);
        assert!(kill_bare(&rip3) < kill_bare(&smg_std));
        assert!(rip3.pen.iter().all(|p| *p < 1.0), "RIP is bad into shields");
    }

    /// Shrapnel (NPC-only): a lucky fragment slips past a holding shield and starts a bleed that
    /// treatment can only reduce to a residual.
    #[test]
    fn shrapnel_bypass_and_bleed() {
        let d = GameData::embedded();
        let w = d.weapon("ar7_mako").unwrap();
        let shr = ammo(&d, "ar7_mako", AmmoKind::Shrapnel, 3);
        let bleed = shr.bleed.unwrap();
        let spec = d.shield.tank(4);
        let (mut shield, mut hp) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
        // a roll above the chance: the shield takes it, no bleed
        let r = resolve_hit(w, &shr, 10.0, Zone::Torso, &d.weapons.spill_to_torso, &spec, &mut shield, &mut hp, 0.99);
        assert!(!r.bypassed && !r.bleed_added && r.to_hp == 0.0);
        // a roll under the chance: straight to HP, shield untouched, one stack of bleeding
        let shield_before = shield.fuel;
        let r = resolve_hit(w, &shr, 10.0, Zone::Torso, &d.weapons.spill_to_torso, &spec, &mut shield, &mut hp, 0.0);
        assert!(r.bypassed && r.bleed_added && r.to_hp > 0.0);
        assert_eq!(shield.fuel, shield_before);
        assert_eq!(hp.bleeding.stacks.torso, 1);
        let before = hp.hp.torso;
        hp.tick_bleeding(&d.weapons.spill_to_torso, 1.0);
        assert!((before - hp.hp.torso - bleed.hp_per_s).abs() < 1e-4);
        // treatment leaves the residual, which never goes away
        hp.bleeding.treat(Zone::Torso);
        let before = hp.hp.torso;
        hp.tick_bleeding(&d.weapons.spill_to_torso, 1.0);
        assert!((before - hp.hp.torso - bleed.residual_hp_per_s).abs() < 1e-4);
        assert!(hp.bleeding.is_bleeding());
        // stacks cap
        for _ in 0..10 {
            hp.bleeding.add_stack(Zone::Torso, &bleed);
        }
        assert_eq!(hp.bleeding.stacks.torso, bleed.max_stacks);
    }

    /// The pellets of one shot land one after another as one hit (round 5): the same damage as landing each on its
    /// own, the head named if any pellet found it, the shield broken by any, and nothing after the kill.
    #[test]
    fn the_pellets_of_a_shot_land_as_one_hit() {
        let d = GameData::embedded();
        let w = d.weapon("bk12_bison").unwrap();
        let std = ammo(&d, "bk12_bison", AmmoKind::Standard, 1);
        let spec = d.shield.tank(2);
        let landed = |zone, range_m| PelletLanded::open(zone, range_m, NEVER);
        let pellets =
            [landed(Zone::Torso, 9.0), landed(Zone::Torso, 9.0), landed(Zone::Head, 9.0), landed(Zone::Legs, 9.0)];
        let spill = &d.weapons.spill_to_torso;
        let (mut shield, mut hp) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
        let one = resolve_pellets(w, &std, &pellets, spill, &spec, &mut shield, &mut hp);
        // the same, one pellet at a time
        let (mut shield2, mut hp2) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
        let each: Vec<HitReport> = pellets
            .iter()
            .map(|p| resolve_hit(w, &std, p.range_m, p.zone, spill, &spec, &mut shield2, &mut hp2, NEVER))
            .collect();
        assert_eq!((shield, hp.hp), (shield2, hp2.hp));
        assert!((one.raw - each.iter().map(|r| r.raw).sum::<f32>()).abs() < 1e-3);
        assert!((one.absorbed - each.iter().map(|r| r.absorbed).sum::<f32>()).abs() < 1e-3);
        assert!((one.to_hp - each.iter().map(|r| r.to_hp).sum::<f32>()).abs() < 1e-3);
        assert_eq!(one.shield_broke, each.iter().any(|r| r.shield_broke));
        assert_eq!(one.zone, Some(Zone::Head), "a pellet in the head makes it a head hit");
        // a full shot close in kills a bare target; the pellets after the kill do nothing
        let bare = Tank::NONE;
        let (mut shield, mut hp) = (ShieldState::full(&bare), Health::new(d.armor.zone_hp));
        let all = [landed(Zone::Torso, 4.0); 8];
        let r = resolve_pellets(w, &std, &all, spill, &bare, &mut shield, &mut hp);
        assert!(r.killed && hp.dead);
        assert!(r.to_hp < 8.0 * w.damage, "the pellets past the kill are not counted: {}", r.to_hp);
        // the single slug is one pellet that carries 2.5x as far
        let slug = ammo(&d, "bk12_bison", AmmoKind::Slug, 1);
        let (mut shield, mut hp) = (ShieldState::full(&bare), Health::new(d.armor.zone_hp));
        let r = resolve_pellets(w, &slug, &[landed(Zone::Torso, 25.0)], spill, &bare, &mut shield, &mut hp);
        let close = raw_damage(w, 10.0, Zone::Torso) * slug.damage_mult;
        assert!((r.raw - close).abs() < 1e-3, "a slug at 25 m hits like pellets at 10 m, x{}", slug.damage_mult);
    }

    /// A bullet through a wall (DESIGN_DELTAS 69) does the share of its damage the wall left it, to the shield and to
    /// flesh alike: the shield keeps its own rules on what arrives.
    #[test]
    fn a_hit_through_a_wall_does_the_share_the_wall_left() {
        let d = GameData::embedded();
        let w = d.weapon("ar7_mako").unwrap();
        let std = ammo(&d, "ar7_mako", AmmoKind::Standard, 1);
        let spill = &d.weapons.spill_to_torso;
        let bare = Tank::NONE;
        let open = PelletLanded::open(Zone::Torso, 10.0, NEVER);
        let through = PelletLanded { wall_mult: 0.6, ..open };
        let (mut shield, mut hp) = (ShieldState::full(&bare), Health::new(d.armor.zone_hp));
        let full = resolve_pellets(w, &std, &[open], spill, &bare, &mut shield, &mut hp);
        let (mut shield, mut hp) = (ShieldState::full(&bare), Health::new(d.armor.zone_hp));
        let walled = resolve_pellets(w, &std, &[through], spill, &bare, &mut shield, &mut hp);
        assert!((walled.raw - full.raw * 0.6).abs() < 1e-3 && (walled.to_hp - full.to_hp * 0.6).abs() < 1e-3);
        let spec = d.shield.tank(2);
        let (mut shield, mut hp) = (ShieldState::full(&spec), Health::new(d.armor.zone_hp));
        let shielded = resolve_pellets(w, &std, &[through], spill, &spec, &mut shield, &mut hp);
        assert!((shielded.absorbed + shielded.to_hp - full.raw * 0.6).abs() < 1e-3, "{shielded:?}");
    }
}
