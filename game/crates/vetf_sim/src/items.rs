//! Healing items: data, the per-player kit, using one (predicted, like the weapon) and its effect (host).
//!
//! A vial refills the shield tank ([`crate::shield`]). Whole-body items treat every region at once; region items treat one region, picked on a
//! second ring. Using an item lowers the gun for `use_s`; firing, aiming, reloading or sprinting cancels
//! it and keeps the item. The effect lands on the host when the use finishes.
//!
//! In a raid (`Loadout::raid`) a vial takes longer (`raid_use_s`) and a repair wears the part out a little
//! ([`WearRules`]). The switch to a spare shield is timed here too ([`ShieldSwitch`]): it works while running.

use crate::combat::Health;
use crate::data::Mode;
use crate::input::{Buttons, InputFrame};
use crate::shield::{ShieldFile, ShieldState, SpareRules, Tank};
use crate::weapon::secs_to_ticks;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

/// Most items a kit holds (the heal ring has room for this many).
pub const MAX_KIT: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemScope {
    /// Every region at once (a vial: the shield tank).
    Body,
    /// One region, picked on a second ring.
    Region,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemSpec {
    pub id: String,
    /// Short name for the heal ring.
    pub label: String,
    pub scope: ItemScope,
    pub use_s: f32,
    /// How long it takes in a raid (none: `use_s`).
    #[serde(default)]
    pub raid_use_s: Option<f32>,
    #[serde(default)]
    pub heal_hp: f32,
    #[serde(default)]
    pub stop_bleed: bool,
    /// A fuel vial of this grade for the shield tank (0: no vial).
    #[serde(default)]
    pub vial: u8,
}

impl ItemSpec {
    pub fn seconds(&self, raid: bool) -> f32 {
        self.raid_use_s.filter(|_| raid).unwrap_or(self.use_s)
    }
}

/// What a repair costs in a raid: the most a part can hold drops by a share of what was repaired.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WearRules {
    /// The share, by durability upgrade (0: none).
    pub share: Vec<f32>,
    /// No part's most drops below this share of what it starts a life with.
    pub floor: f32,
}

/// A repair's wear for one robot. [`Wear::NONE`] outside raids.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wear {
    pub share: f32,
    pub floor: f32,
}

impl Wear {
    pub const NONE: Wear = Wear { share: 0.0, floor: 0.0 };
}

impl WearRules {
    /// The wear of a robot with `level` durability upgrades (past the last: the last).
    pub fn of(&self, raid: bool, level: u8) -> Wear {
        match self.share.get(level as usize).or(self.share.last()) {
            Some(&share) if raid => Wear { share, floor: self.floor },
            _ => Wear::NONE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KitEntry {
    pub item: String,
    pub count: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kits {
    pub tdm: Vec<KitEntry>,
    pub range: Vec<KitEntry>,
    /// The battle royale: heals come from loot (none to start with).
    #[serde(default)]
    pub br: Vec<KitEntry>,
}

impl Kits {
    pub fn get(&self, mode: Mode) -> &[KitEntry] {
        match mode {
            // Free-for-all and FRONTLINE hand out the deathmatch kit.
            Mode::Tdm | Mode::Ffa | Mode::Frontline | Mode::Campaign => &self.tdm,
            Mode::Range => &self.range,
            Mode::Br => &self.br,
        }
    }
}

/// `items.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemsFile {
    pub use_move_mult: f32,
    pub wear: WearRules,
    pub items: Vec<ItemSpec>,
    pub kits: Kits,
}

impl ItemsFile {
    pub fn index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|i| i.id == id)
    }

    /// The vial of `grade`, by index.
    pub fn vial(&self, grade: u8) -> Option<usize> {
        self.items.iter().position(|i| grade > 0 && i.vial == grade)
    }

    /// The kit a mode hands out to a player with a shield tank of `grade`, resolved to item indices (unknown ids are
    /// skipped; validation refuses them for the shipped data). Its vials come in the tank's grade; none without a tank.
    pub fn kit(&self, mode: Mode, grade: u8) -> Vec<KitSlot> {
        self.kits
            .get(mode)
            .iter()
            .filter_map(|e| {
                let i = self.index(&e.item)?;
                let i = if self.items[i].vial > 0 { self.vial(grade)? } else { i };
                Some(KitSlot { item: i as u8, count: e.count })
            })
            .take(MAX_KIT)
            .collect()
    }

    pub fn spec(&self, slot: &KitSlot) -> &ItemSpec {
        &self.items[slot.item as usize]
    }
}

/// One kit slot as carried: which item and how many at spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KitSlot {
    pub item: u8,
    pub count: u8,
}

// ---------------------------------------------------------------------------------------------- using

/// An item being applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemUse {
    /// Kit slot (0-based).
    pub slot: u8,
    /// The region, for region items.
    pub zone: Option<Zone>,
    pub left: u16,
    pub total: u16,
}

/// The switch to a spare shield, in ticks: what is left of one under way, else of the cooldown after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ShieldSwitch {
    pub left: u16,
    pub total: u16,
    pub wait: u16,
}

/// What a switch did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SwitchEvents {
    pub started: bool,
    pub cancelled: bool,
    /// The host turns the next shield on.
    pub finished: bool,
}

impl ShieldSwitch {
    pub fn busy(&self) -> bool {
        self.left > 0
    }

    /// Advance one tick. `can`: there is a spare and the hands are free. Running does not matter; firing, aiming and
    /// reloading keep it from starting and break it off.
    pub fn step(&mut self, rules: &SpareRules, input: &InputFrame, can: bool, tick_hz: u32) -> SwitchEvents {
        let mut ev = SwitchEvents::default();
        let b = input.buttons;
        let gun = b.held(Buttons::FIRE) || b.held(Buttons::ADS) || b.held(Buttons::RELOAD) || input.reload_slot != 0;
        if self.busy() {
            if gun {
                *self = Self::default();
                ev.cancelled = true;
                return ev;
            }
            self.left -= 1;
            if self.left == 0 {
                *self = Self { wait: secs_to_ticks(rules.cooldown_s, tick_hz), ..Self::default() };
                ev.finished = true;
            }
            return ev;
        }
        self.wait = self.wait.saturating_sub(1);
        if input.switch_shield && can && !gun && self.wait == 0 {
            self.total = secs_to_ticks(rules.switch_s, tick_hz).max(1);
            self.left = self.total;
            ev.started = true;
        }
        ev
    }
}

/// Item counts and the item in use, and the throwables in hand. Predicted by the owner, authoritative on the
/// host.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ItemState {
    /// Items left per kit slot.
    pub counts: Vec<u8>,
    pub using: Option<ItemUse>,
    /// Smoke grenades and molotovs left this life, and a throw in progress.
    #[serde(default)]
    pub throw: crate::throwable::ThrowHand,
    /// The UGL's grenades and loading, and the player's own 40 mm blasts to come (their knock is predicted).
    #[serde(default)]
    pub gl: crate::grenade::Launcher,
    /// The keys held (a bit per `loot.ron` key, DESIGN_DELTAS 76): picked up in the world, dropped where the holder
    /// dies. Only the host changes them.
    #[serde(default)]
    pub keys: u64,
    /// SCRAP CLAW's claw (`crate::claw`): the swipe in progress and its cooldown, stepped by the player's tick (the
    /// owner predicts it; every client sees it replicated with the rest of this state). Default on other frames.
    #[serde(default)]
    pub claw: crate::claw::ClawState,
    /// The switch to a spare shield.
    #[serde(default)]
    pub switch: ShieldSwitch,
}

/// What happened this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ItemEvents {
    pub started: Option<ItemUse>,
    pub cancelled: bool,
    /// (kit slot, region): the host applies the item's effect.
    pub finished: Option<(u8, Option<Zone>)>,
}

/// An item pick from the heal ring: kit slot 1..=8 (0 = none) and region 1..=4 in `Zone::ALL` order
/// (0 = none, for whole-body items).
pub fn decode_pick(item: u8, zone: u8) -> Option<(u8, Option<Zone>)> {
    let slot = item.checked_sub(1)?;
    let zone = match zone {
        0 => None,
        z => Some(*Zone::ALL.get(z as usize - 1)?),
    };
    Some((slot, zone))
}

/// The inverse of [`decode_pick`].
pub fn encode_pick(slot: u8, zone: Option<Zone>) -> (u8, u8) {
    (slot + 1, zone.map_or(0, |z| z.index() as u8 + 1))
}

impl ItemState {
    /// A kit's items, and no throwables.
    pub fn new(kit: &[KitSlot]) -> Self {
        Self {
            counts: kit.iter().map(|k| k.count).collect(),
            using: None,
            throw: Default::default(),
            gl: Default::default(),
            keys: 0,
            claw: Default::default(),
            switch: Default::default(),
        }
    }

    /// An item in use or a shield switch keeps the hands busy.
    pub fn hands_busy(&self) -> bool {
        self.using.is_some() || self.switch.busy()
    }

    /// A fresh life of `loadout`: its kit's items, its throwables and its UGL's grenades.
    pub fn for_loadout(loadout: &crate::player::Loadout) -> Self {
        Self {
            throw: crate::throwable::ThrowHand::new(loadout.throws),
            gl: crate::grenade::Launcher::new(loadout.weapon.ugl_rounds),
            ..Self::new(&loadout.kit)
        }
    }

    /// Whether key `index` (`loot.ron` keys) is held.
    pub fn holds_key(&self, index: u8) -> bool {
        (index as usize) < crate::loot::MAX_KEYS && self.keys & (1u64 << index) != 0
    }

    /// Hold key `index` (one of each: a second is no gain).
    pub fn give_key(&mut self, index: u8) {
        if (index as usize) < crate::loot::MAX_KEYS {
            self.keys |= 1u64 << index;
        }
    }

    /// Let go of every key held (the holder died): their indices, lowest first.
    pub fn take_keys(&mut self) -> Vec<u8> {
        let out = (0..crate::loot::MAX_KEYS as u8).filter(|i| self.holds_key(*i)).collect();
        self.keys = 0;
        out
    }

    pub fn count(&self, slot: u8) -> u8 {
        self.counts.get(slot as usize).copied().unwrap_or(0)
    }

    /// Advance one tick. `hands_free`: the gun is up and idle (not reloading, equipping or lowered).
    /// `lowered`: sprinting or mantling, which cancels a use. `raid`: the raid's use times.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        items: &ItemsFile,
        kit: &[KitSlot],
        input: &InputFrame,
        hands_free: bool,
        lowered: bool,
        raid: bool,
        tick_hz: u32,
    ) -> ItemEvents {
        let mut ev = ItemEvents::default();
        let b = input.buttons;
        if let Some(u) = &mut self.using {
            let reload = b.held(Buttons::RELOAD) || input.reload_slot != 0;
            if b.held(Buttons::FIRE) || b.held(Buttons::ADS) || reload || lowered {
                self.using = None;
                ev.cancelled = true;
                return ev;
            }
            u.left = u.left.saturating_sub(1);
            if u.left == 0 {
                let (slot, zone) = (u.slot, u.zone);
                self.using = None;
                if let Some(c) = self.counts.get_mut(slot as usize) {
                    *c = c.saturating_sub(1);
                }
                ev.finished = Some((slot, zone));
            }
            return ev;
        }
        let Some((slot, zone)) = decode_pick(input.use_item, input.use_zone) else { return ev };
        let Some(k) = kit.get(slot as usize) else { return ev };
        let spec = items.spec(k);
        // A whole-body item takes no region; a region item needs one.
        let fits = (spec.scope == ItemScope::Body) == zone.is_none();
        if !fits || self.count(slot) == 0 || !hands_free || lowered {
            return ev;
        }
        let total = secs_to_ticks(spec.seconds(raid), tick_hz).max(1);
        let u = ItemUse { slot, zone, left: total, total };
        self.using = Some(u);
        ev.started = Some(u);
        ev
    }
}

// ---------------------------------------------------------------------------------------------- effect

fn zones(spec: &ItemSpec, zone: Option<Zone>) -> Vec<Zone> {
    match (spec.scope, zone) {
        (ItemScope::Body, _) => Zone::ALL.to_vec(),
        (ItemScope::Region, Some(z)) => vec![z],
        (ItemScope::Region, None) => Vec::new(),
    }
}

/// Whether using `spec` on `zone` would change anything right now (the heal ring dims useless options).
pub fn would_help(
    spec: &ItemSpec,
    zone: Option<Zone>,
    health: &Health,
    file: &ShieldFile,
    tanks: &[Tank],
    shield: &ShieldState,
) -> bool {
    if health.dead {
        return false;
    }
    (spec.vial > 0 && shield.can_refill(file, tanks, spec.vial).is_ok())
        || zones(spec, zone).into_iter().any(|z| {
            (spec.heal_hp > 0.0 && health.hp[z] < health.max[z])
                || (spec.stop_bleed && health.bleeding.active[z] > health.bleeding.residual[z])
        })
}

/// Apply a finished item (host); `wear` is what its repairs cost. Returns whether it changed anything.
pub fn apply(
    spec: &ItemSpec,
    zone: Option<Zone>,
    health: &mut Health,
    file: &ShieldFile,
    tanks: &[Tank],
    shield: &mut ShieldState,
    wear: Wear,
) -> bool {
    let helped = would_help(spec, zone, health, file, tanks, shield);
    if health.dead {
        return false;
    }
    for z in zones(spec, zone) {
        if spec.heal_hp > 0.0 {
            health.repair(z, spec.heal_hp, wear);
        }
        if spec.stop_bleed {
            health.bleeding.treat(z);
        }
    }
    if spec.vial > 0 {
        let _ = shield.refill(file, tanks, spec.vial);
    }
    helped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameData;
    use crate::data::Ruleset;

    fn frame(bits: u16, item: u8, zone: u8) -> InputFrame {
        InputFrame { buttons: Buttons(bits), use_item: item, use_zone: zone, ..Default::default() }
    }

    fn slot_of(d: &GameData, mode: Mode, id: &str) -> u8 {
        d.items.kit(mode, 2).iter().position(|k| d.items.items[k.item as usize].id == id).unwrap() as u8
    }

    #[test]
    fn team_deathmatch_only_hands_out_whole_body_items() {
        let d = GameData::embedded();
        let tdm = d.items.kit(Mode::Tdm, 2);
        assert!(!tdm.is_empty());
        assert!(tdm.iter().all(|k| d.items.spec(k).scope == ItemScope::Body));
        assert!(!d.rules.rulesets.get(Mode::Tdm).regional_items);
        let range = d.items.kit(Mode::Range, 2);
        assert!(range.iter().any(|k| d.items.spec(k).scope == ItemScope::Region));
        assert_eq!(d.rules.rulesets.get(Mode::Range), Ruleset::FULL);
    }

    #[test]
    fn picks_roundtrip() {
        for slot in 0..MAX_KIT as u8 {
            for zone in [None, Some(Zone::Head), Some(Zone::Legs)] {
                let (i, z) = encode_pick(slot, zone);
                assert_eq!(decode_pick(i, z), Some((slot, zone)));
            }
        }
        assert_eq!(decode_pick(0, 0), None);
        assert_eq!(decode_pick(1, 9), None);
    }

    #[test]
    fn using_takes_use_time_then_spends_one() {
        let d = GameData::embedded();
        let kit = d.items.kit(Mode::Tdm, 2);
        let mut s = ItemState::new(&kit);
        let slot = slot_of(&d, Mode::Tdm, "trauma_kit");
        let (i, z) = encode_pick(slot, None);
        let before = s.count(slot);
        let ev = s.step(&d.items, &kit, &frame(0, i, z), true, false, false, 60);
        let total = ev.started.unwrap().total;
        assert_eq!(total, secs_to_ticks(4.5, 60));
        let mut done = 0;
        for t in 1..=total {
            if let Some(f) = s.step(&d.items, &kit, &frame(0, 0, 0), true, false, false, 60).finished {
                assert_eq!(f, (slot, None));
                done = t;
            }
        }
        assert_eq!(done, total);
        assert_eq!(s.count(slot), before - 1);
        assert!(s.using.is_none());
    }

    #[test]
    fn firing_or_sprinting_cancels_and_keeps_the_item() {
        let d = GameData::embedded();
        let kit = d.items.kit(Mode::Tdm, 2);
        let slot = slot_of(&d, Mode::Tdm, "vial_2");
        let (i, z) = encode_pick(slot, None);
        for (bits, lowered) in [(Buttons::FIRE, false), (Buttons::ADS, false), (Buttons::RELOAD, false), (0, true)] {
            let mut s = ItemState::new(&kit);
            let before = s.count(slot);
            s.step(&d.items, &kit, &frame(0, i, z), true, false, false, 60);
            for _ in 0..10 {
                s.step(&d.items, &kit, &frame(0, 0, 0), true, false, false, 60);
            }
            let ev = s.step(&d.items, &kit, &frame(bits, 0, 0), true, lowered, false, 60);
            assert!(ev.cancelled && s.using.is_none());
            assert_eq!(s.count(slot), before);
        }
    }

    #[test]
    fn region_items_need_a_region_and_body_items_refuse_one() {
        let d = GameData::embedded();
        let kit = d.items.kit(Mode::Range, 2);
        let gauze = slot_of(&d, Mode::Range, "gauze");
        let trauma = slot_of(&d, Mode::Range, "trauma_kit");
        let mut s = ItemState::new(&kit);
        let (i, _) = encode_pick(gauze, None);
        assert!(s.step(&d.items, &kit, &frame(0, i, 0), true, false, false, 60).started.is_none());
        let (i, z) = encode_pick(trauma, Some(Zone::Head));
        assert!(s.step(&d.items, &kit, &frame(0, i, z), true, false, false, 60).started.is_none());
        let (i, z) = encode_pick(gauze, Some(Zone::Legs));
        assert!(s.step(&d.items, &kit, &frame(0, i, z), false, false, false, 60).started.is_none(), "hands busy");
        assert_eq!(
            s.step(&d.items, &kit, &frame(0, i, z), true, false, false, 60).started.unwrap().zone,
            Some(Zone::Legs)
        );
        // nothing left: nothing starts
        let mut s = ItemState::new(&kit);
        s.counts[gauze as usize] = 0;
        assert!(s.step(&d.items, &kit, &frame(0, i, z), true, false, false, 60).started.is_none());
    }

    #[test]
    fn whole_body_items_treat_every_region() {
        let d = GameData::embedded();
        let tank = d.shield.tank(4);
        let mut shield = ShieldState::full(&tank);
        let mut hp = Health::new(d.armor.zone_hp);
        let trauma = &d.items.items[d.items.index("trauma_kit").unwrap()];
        assert!(!would_help(trauma, None, &hp, &d.shield, &[tank], &shield), "full health");
        hp.apply(Zone::Legs, 200.0, &d.weapons.spill_to_torso);
        hp.apply(Zone::Head, 20.0, &d.weapons.spill_to_torso);
        assert!(hp.is_broken(Zone::Legs));
        assert!(apply(trauma, None, &mut hp, &d.shield, &[tank], &mut shield, Wear::NONE));
        assert!(!hp.is_broken(Zone::Legs), "a healed limb is no longer broken");
        assert_eq!(hp.hp[Zone::Head], hp.max[Zone::Head]);
    }

    #[test]
    fn region_items_treat_one_region() {
        let d = GameData::embedded();
        let tank = d.shield.tank(4);
        let mut shield = ShieldState::full(&tank);
        let mut hp = Health::new(d.armor.zone_hp);
        let shr = d
            .ammo
            .resolve(
                crate::data::WeaponClass::AssaultRifle,
                crate::data::AmmoChoice { kind: crate::data::AmmoKind::Shrapnel, tier: 1 },
            )
            .unwrap();
        let bleed = shr.bleed.unwrap();
        hp.bleeding.add_stack(Zone::Arms, &bleed);
        hp.bleeding.add_stack(Zone::Legs, &bleed);
        let gauze = &d.items.items[d.items.index("gauze").unwrap()];
        assert!(!would_help(gauze, Some(Zone::Head), &hp, &d.shield, &[tank], &shield));
        apply(gauze, Some(Zone::Arms), &mut hp, &d.shield, &[tank], &mut shield, Wear::NONE);
        assert_eq!(hp.bleeding.active[Zone::Arms], bleed.residual_hp_per_s, "only the residual stays");
        assert_eq!(hp.bleeding.active[Zone::Legs], bleed.hp_per_s, "other regions untouched");
    }

    /// A vial refills the tank and nothing else, and the kit hands out the ones the tank takes.
    #[test]
    fn a_vial_refills_the_tank() {
        let d = GameData::embedded();
        let vials = |grade| -> Vec<u8> {
            d.items.kit(Mode::Tdm, grade).iter().map(|k| d.items.spec(k).vial).filter(|v| *v > 0).collect()
        };
        assert_eq!((vials(0), vials(1), vials(4)), (vec![], vec![1], vec![4]));
        let tank = d.shield.tank(3);
        let (mut shield, mut hp) = (ShieldState::full(&tank), Health::new(d.armor.zone_hp));
        hp.apply(Zone::Legs, 20.0, &d.weapons.spill_to_torso);
        let vial = |grade| &d.items.items[d.items.vial(grade).unwrap()];
        assert!(!apply(vial(3), None, &mut hp, &d.shield, &[tank], &mut shield, Wear::NONE), "a full tank");
        shield = ShieldState::default();
        assert!(!apply(vial(4), None, &mut hp, &d.shield, &[tank], &mut shield, Wear::NONE), "too dense for the tank");
        assert!(!shield.is_up());
        assert!(apply(vial(2), None, &mut hp, &d.shield, &[tank], &mut shield, Wear::NONE));
        assert_eq!((shield.fuel, shield.grade), (d.shield.capacity(2), 2));
        assert!(hp.hp.legs < hp.max.legs, "it heals nothing");
    }

    /// A raid's repair leaves the part a little weaker, less so with durability upgrades, and never below the floor. A
    /// repair elsewhere, and a repair of nothing, cost nothing.
    #[test]
    fn a_raids_repair_wears_the_part() {
        let d = GameData::embedded();
        let patch = &d.items.items[d.items.index("field_dressing").unwrap()];
        let after = |raid: bool, level: u8, times: usize| {
            let (mut hp, mut shield) = (Health::new(d.armor.zone_hp), ShieldState::default());
            for _ in 0..times {
                hp.apply(Zone::Torso, 40.0, &d.weapons.spill_to_torso);
                apply(patch, Some(Zone::Torso), &mut hp, &d.shield, &[], &mut shield, d.items.wear.of(raid, level));
            }
            assert!(hp.hp.torso <= hp.max.torso && hp.max.torso <= hp.full.torso);
            hp.full.torso - hp.max.torso
        };
        assert_eq!(after(false, 0, 3), 0.0, "deathmatch: as it was");
        let lost: Vec<f32> = (0..4).map(|l| after(true, l, 1)).collect();
        assert!((lost[0] - 40.0 * d.items.wear.share[0]).abs() < 1e-3, "{lost:?}");
        assert!(lost.windows(2).all(|w| w[1] < w[0]) && lost[3] > 0.0, "every upgrade helps: {lost:?}");
        assert_eq!(after(true, 9, 1), lost[3], "past the last upgrade: the last");
        assert_eq!(after(true, 0, 0), 0.0);
        let floor = d.armor.zone_hp.torso * (1.0 - d.items.wear.floor);
        assert!((after(true, 0, 60) - floor).abs() < 1e-3, "it stops at the floor");
    }

    /// The switch: `switch_s` with the hands busy, running or not, then the cooldown. The gun's keys keep it from
    /// starting and break it off, which costs no cooldown.
    #[test]
    fn a_shield_switch_takes_its_time_and_the_gun_breaks_it_off() {
        let rules = &GameData::embedded().shield.spare;
        let press = |bits: u16| InputFrame { buttons: Buttons(bits), switch_shield: true, ..Default::default() };
        let (n, wait) = (secs_to_ticks(rules.switch_s, 60), secs_to_ticks(rules.cooldown_s, 60));
        let mut s = ShieldSwitch::default();
        assert!(!s.step(rules, &press(0), false, 60).started, "no spare, or the hands are not free");
        for b in [Buttons::FIRE, Buttons::ADS, Buttons::RELOAD] {
            assert!(!s.step(rules, &press(b), true, 60).started);
            assert!(s.step(rules, &press(Buttons::SPRINT), true, 60).started, "running is fine");
            assert!(s.step(rules, &frame(b, 0, 0), true, 60).cancelled && !s.busy() && s.wait == 0);
        }
        assert!(s.step(rules, &press(0), true, 60).started);
        for k in 1..=n {
            let ev = s.step(rules, &frame(Buttons::SPRINT, 0, 0), true, 60);
            assert_eq!(ev.finished, k == n, "tick {k}");
        }
        for _ in 1..wait {
            assert!(!s.step(rules, &press(0), true, 60).started, "cooling down");
        }
        assert!(s.step(rules, &press(0), true, 60).started);
    }

    /// Every vial takes the raid's longer time there, and its own everywhere else.
    #[test]
    fn vials_take_longer_in_a_raid() {
        let d = GameData::embedded();
        for g in 1..=crate::shield::GRADES {
            let v = &d.items.items[d.items.vial(g).unwrap()];
            assert!(v.seconds(true) > v.seconds(false) && v.seconds(false) == v.use_s, "{}", v.id);
        }
        let kit = &d.items.items[d.items.index("trauma_kit").unwrap()];
        assert_eq!(kit.seconds(true), kit.use_s);
    }
}
