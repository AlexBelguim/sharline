//! Loadout gear: the custom halo a player builds (one core, a tier per arc) and the points a whole loadout
//! costs. The host (validation) and the Loadout screen (RESULT panel, cost chips) use the same functions, so
//! they always agree. Team deathmatch and free-for-all price their picks ([`kit_cost`], `rules.ron`
//! `deathmatch_loadout`: the armor tier, the one ammo type once, the magazine type, the optic) against a budget;
//! the gun range shows the arc tiers and every magazine's ammo ([`gear_cost`]) with no limit.

use crate::data::{
    AmmoChoice, ArmorFile, ArmorPreset, ArmorStats, AttachmentCategory, AttachmentSpec, Core, DeathmatchLoadout,
    GameData, Mode, WeaponSpec,
};
use crate::zone::{Zone, ZoneTable};
use serde::{Deserialize, Serialize};

/// A halo as a loadout picks it: one core and a tier per arc (0 = that arc is uncovered). All arcs at 0
/// means no halo; the core is then kept (so the screen remembers it) but does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HaloChoice {
    pub core: Core,
    pub tiers: ZoneTable<u8>,
}

impl Default for HaloChoice {
    fn default() -> Self {
        Self { core: Core::Mender, tiers: ZoneTable::splat(0) }
    }
}

impl HaloChoice {
    /// The halo of an armor preset (a preset without a core keeps the default core, with no arcs).
    pub fn from_preset(p: &ArmorPreset) -> Self {
        match p.core {
            Some(core) => Self { core, tiers: p.tiers },
            None => Self::default(),
        }
    }

    /// Every arc limited to the loadout tier caps (rare-loot tiers are not for loadouts).
    pub fn capped(self, caps: ZoneTable<u8>) -> Self {
        Self { core: self.core, tiers: self.tiers.map(|z, t| (*t).min(caps[z])) }
    }

    /// No arc above its loadout cap.
    pub fn within_caps(&self, caps: ZoneTable<u8>) -> bool {
        Zone::ALL.iter().all(|z| self.tiers[*z] <= caps[*z])
    }

    /// Any arc covered.
    pub fn is_lit(&self) -> bool {
        self.tiers.iter().any(|(_, t)| *t > 0)
    }

    /// Protection score: the sum of the arc tiers (the halo's gear cost and its weight band).
    pub fn score(&self) -> u32 {
        self.tiers.iter().map(|(_, t)| *t as u32).sum()
    }

    /// Lowest and highest tier of the covered arcs (None without a halo).
    pub fn tier_range(&self) -> Option<(u8, u8)> {
        let lit: Vec<u8> = self.tiers.iter().map(|(_, t)| *t).filter(|t| *t > 0).collect();
        Some((*lit.iter().min()?, *lit.iter().max()?))
    }

    /// As an armor preset (id `custom`), for [`ArmorFile::resolve`].
    pub fn preset(&self) -> ArmorPreset {
        let lit = self.is_lit();
        ArmorPreset {
            id: "custom".into(),
            name: if lit { self.core.label().to_string() } else { "No halo".into() },
            core: lit.then_some(self.core),
            tiers: if lit { self.tiers } else { ZoneTable::splat(0) },
        }
    }

    /// The halo of a deathmatch armor tier (1-based; 0 is NO HALO): the mode's one core with that tier's arcs. Out of range:
    /// no halo.
    pub fn of_tier(kit: &DeathmatchLoadout, tier: u8) -> Self {
        Self { core: kit.halo_core, tiers: kit.armor_tier(tier).map_or(ZoneTable::splat(0), |a| a.tiers) }
    }
}

impl ArmorFile {
    /// Resolve a custom halo (no caps applied: check [`HaloChoice::within_caps`] first).
    pub fn resolve_halo(&self, halo: &HaloChoice) -> ArmorStats {
        self.resolve(&halo.preset())
    }
}

/// The points of a loadout, split as the RESULT panel shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GearCost {
    /// The halo: the armor tier's points (team deathmatch, free-for-all), or the sum of the arc tiers (the gun
    /// range).
    pub halo: u32,
    /// The ammo: the one type's points, paid once (team deathmatch, free-for-all), or every magazine's (the
    /// gun range).
    pub ammo: u32,
    /// The magazine type (team deathmatch, free-for-all; nothing in the gun range).
    pub mags: u32,
    /// The optic (team deathmatch, free-for-all: the variable 1-3x has a price; nothing in the gun range).
    pub optic: u32,
    /// The other parts (team deathmatch, free-for-all: tiered stocks, grips and compensators, suppressors; nothing
    /// in the gun range).
    pub parts: u32,
}

impl GearCost {
    pub fn total(&self) -> u32 {
        self.halo + self.ammo + self.mags + self.optic + self.parts
    }
}

/// The gear cost of a loadout with ammo picked per magazine (the gun range): halo arc tiers + each
/// magazine's ammo `gear_cost`. Ammo the gun cannot load costs nothing here (the host refuses it separately).
pub fn gear_cost(data: &GameData, weapon: &WeaponSpec, halo: &HaloChoice, mags: &[AmmoChoice]) -> GearCost {
    GearCost {
        halo: halo.score(),
        ammo: mags.iter().filter_map(|m| data.ammo_for(weapon, *m)).map(|a| a.gear_cost).sum(),
        ..GearCost::default()
    }
}

/// The magazine type of a gun with these attachments: the first magazine part that fits it, else its
/// default magazine.
pub fn mag_type<'a>(data: &GameData, weapon: &'a WeaponSpec, attachments: &'a [String]) -> &'a str {
    attachments
        .iter()
        .find(|id| data.attachment(id).is_some_and(|a| a.cat == AttachmentCategory::Mag && a.fits.contains(&weapon.id)))
        .map_or(weapon.mag_default.as_str(), |id| id.as_str())
}

/// The optic of a gun with these attachments: the first optic part that fits it, else its default optic (none
/// if it has neither).
pub fn optic_type<'a>(data: &'a GameData, weapon: &WeaponSpec, attachments: &'a [String]) -> Option<&'a str> {
    let fits = |a: &crate::data::AttachmentSpec| a.cat == AttachmentCategory::Optic && a.fits.contains(&weapon.id);
    attachments.iter().find(|id| data.attachment(id).is_some_and(fits)).map(String::as_str).or_else(|| {
        data.attachments
            .attachments
            .iter()
            .find(|a| fits(a) && a.default_for.contains(&weapon.id))
            .map(|a| a.id.as_str())
    })
}

/// The parts of a gun with these attachments, one per category: the first of each that fits it (what
/// `WeaponLoadout::resolve` fits), then its defaults for the categories left out.
pub fn fitted_parts<'a>(data: &'a GameData, weapon: &WeaponSpec, attachments: &[String]) -> Vec<&'a AttachmentSpec> {
    let mut out: Vec<&AttachmentSpec> = Vec::new();
    let fits = |a: &&AttachmentSpec| a.fits.contains(&weapon.id);
    for a in attachments.iter().filter_map(|id| data.attachment(id)).filter(fits) {
        if !out.iter().any(|o| o.cat == a.cat) {
            out.push(a);
        }
    }
    for a in data.attachments.attachments.iter().filter(fits) {
        if a.default_for.contains(&weapon.id) && !out.iter().any(|o| o.cat == a.cat) {
            out.push(a);
        }
    }
    out
}

/// The points of a deathmatch loadout's picks: armor tier `armor` (1-based, 0 NO HALO; out of range: none), the one
/// ammo type (paid once: every magazine carries it; ammo the gun cannot load costs nothing here, the host
/// refuses it separately), and the gun's parts: the magazine type, the optic and the rest (tiered parts and
/// suppressors, `DeathmatchLoadout::part_points`).
pub fn kit_cost(
    data: &GameData,
    kit: &DeathmatchLoadout,
    weapon: &WeaponSpec,
    armor: u8,
    ammo: AmmoChoice,
    attachments: &[String],
) -> GearCost {
    let mut cost = GearCost {
        halo: kit.armor_tier(armor).map_or(0, |a| a.points),
        ammo: data.ammo_for(weapon, ammo).map_or(0, |a| a.gear_cost),
        ..GearCost::default()
    };
    for part in fitted_parts(data, weapon, attachments) {
        let points = kit.part_points(part);
        match part.cat {
            AttachmentCategory::Mag => cost.mags += points,
            AttachmentCategory::Optic => cost.optic += points,
            _ => cost.parts += points,
        }
    }
    cost
}

/// The points of a loadout in `mode`. Team deathmatch and free-for-all: [`kit_cost`] of the armor tier the
/// halo makes ([`DeathmatchLoadout::tier_for`]), slot 1's ammo, the magazine type and the optic. The gun range:
/// [`gear_cost`].
pub fn loadout_cost(
    data: &GameData,
    mode: Mode,
    weapon: &WeaponSpec,
    halo: &HaloChoice,
    mags: &[AmmoChoice],
    attachments: &[String],
) -> GearCost {
    match data.rules.fixed_loadout(mode) {
        Some(kit) => {
            let ammo = mags.first().copied().unwrap_or(AmmoChoice::STANDARD);
            kit_cost(data, kit, weapon, kit.tier_for(halo.tiers), ammo, attachments)
        }
        None => gear_cost(data, weapon, halo, mags),
    }
}

impl std::ops::Add for GearCost {
    type Output = GearCost;
    fn add(self, o: GearCost) -> GearCost {
        GearCost {
            halo: self.halo + o.halo,
            ammo: self.ammo + o.ammo,
            mags: self.mags + o.mags,
            optic: self.optic + o.optic,
            parts: self.parts + o.parts,
        }
    }
}

/// The points of a loadout's extra guns (weapon slots round: PRIMARY 2, the SIDEARM) in a mode with picks: each gun's
/// parts priced as the PRIMARY's are (its magazine type, its optic, its other parts); the guns themselves and their
/// ammo (the loadout's one type, paid once) cost nothing more. Nothing in the gun range.
pub fn arms_cost(data: &GameData, mode: Mode, arms: &[(&WeaponSpec, &[String])]) -> GearCost {
    data.rules.fixed_loadout(mode).map(|kit| kit_arms_cost(data, kit, arms)).unwrap_or_default()
}

/// [`arms_cost`] with the mode's picks (the Loadout screen's draft holds them).
pub fn kit_arms_cost(data: &GameData, kit: &DeathmatchLoadout, arms: &[(&WeaponSpec, &[String])]) -> GearCost {
    let mut cost = GearCost::default();
    for (weapon, attachments) in arms {
        for part in fitted_parts(data, weapon, attachments) {
            let points = kit.part_points(part);
            match part.cat {
                AttachmentCategory::Mag => cost.mags += points,
                AttachmentCategory::Optic => cost.optic += points,
                _ => cost.parts += points,
            }
        }
    }
    cost
}

/// The gear budget of a mode: the deathmatches have one, the gun range has no limit.
pub fn gear_budget(data: &GameData, mode: Mode) -> Option<u32> {
    match mode {
        Mode::Tdm => Some(data.rules.tdm.gear_budget),
        Mode::Ffa => Some(data.rules.ffa.gear_budget),
        Mode::Range | Mode::Br => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{AmmoKind, WeaponClass, WeightClass};

    fn halo(core: Core, h: u8, t: u8, a: u8, l: u8) -> HaloChoice {
        HaloChoice { core, tiers: ZoneTable { head: h, torso: t, arms: a, legs: l } }
    }

    #[test]
    fn a_custom_halo_resolves_like_the_preset_with_the_same_arcs() {
        let d = GameData::embedded();
        let scout = d.armor.resolve_id("arm_mender_scout").unwrap();
        let custom = d.armor.resolve_halo(&halo(Core::Mender, 2, 2, 0, 0));
        assert_eq!(custom.capacity, scout.capacity);
        assert_eq!(custom.weight_class, scout.weight_class);
        assert_eq!(custom.gear_cost, 4);
        assert_eq!(custom.id, "custom");
        // Mender T2 on head, torso and arms: 36 + 60 + 36 (the Loadout spec's example).
        let three = d.armor.resolve_halo(&halo(Core::Mender, 2, 2, 2, 0));
        assert!((three.capacity - 132.0).abs() < 1e-3, "{}", three.capacity);
        assert_eq!(three.weight_class, WeightClass::Medium);
    }

    #[test]
    fn no_arcs_is_no_halo_but_keeps_the_core() {
        let d = GameData::embedded();
        let h = halo(Core::Volt, 0, 0, 0, 0);
        assert!(!h.is_lit());
        assert_eq!(h.tier_range(), None);
        let a = d.armor.resolve_halo(&h);
        assert_eq!((a.core, a.weight_class, a.capacity, a.gear_cost), (None, WeightClass::None, 0.0, 0));
        assert_eq!(HaloChoice::from_preset(d.armor.preset("arm_none").unwrap()).tiers, ZoneTable::splat(0));
    }

    #[test]
    fn caps_limit_each_arc() {
        let d = GameData::embedded();
        let caps = d.armor.loadout_tier_caps;
        let jugg = HaloChoice::from_preset(d.armor.preset("arm_bulwark_jugg").unwrap());
        assert!(!jugg.within_caps(caps), "T4 legs and arms are rare loot");
        let capped = jugg.capped(caps);
        assert!(capped.within_caps(caps));
        assert_eq!(capped.tiers, ZoneTable { head: 4, torso: 4, arms: 3, legs: 2 });
        assert_eq!(capped.score(), 13);
        assert_eq!(capped.tier_range(), Some((2, 4)));
    }

    /// The full builder's pricing (`gear_cost`: a custom halo's arc tiers plus every magazine's ammo). No mode uses it
    /// since the gun range takes the deathmatch picks (2026-10-12): the range prices those, with no limit.
    #[test]
    fn gear_cost_prices_halo_tiers_plus_every_magazine() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let ap2 = d.ammo.resolve(WeaponClass::AssaultRifle, ap(2)).unwrap().gear_cost;
        let h = halo(Core::Mender, 2, 2, 0, 0);
        let c = gear_cost(&d, mako, &h, &[AmmoChoice::STANDARD, ap(2), ap(2)]);
        assert_eq!(c, GearCost { halo: 4, ammo: 2 * ap2, ..GearCost::default() });
        assert_eq!(c.total(), 4 + 2 * ap2);
        // RIP does not fit a rifle: it is not priced (the host refuses the loadout instead)
        let rip = AmmoChoice { kind: AmmoKind::Rip, tier: 3 };
        assert_eq!(gear_cost(&d, mako, &h, &[rip]).ammo, 0);
        let drum = ["mag_drum60".to_string()];
        let range = loadout_cost(&d, Mode::Range, mako, &h, &[ap(2); 4], &drum);
        assert_eq!(range, loadout_cost(&d, Mode::Tdm, mako, &h, &[ap(2); 4], &drum), "the range prices the picks");
        assert_eq!(gear_budget(&d, Mode::Tdm), Some(d.rules.tdm.gear_budget));
        assert_eq!(gear_budget(&d, Mode::Range), None);
        assert_eq!(gear_budget(&d, Mode::Ffa), Some(d.rules.ffa.gear_budget));
    }

    #[test]
    fn the_magazine_type_is_the_fitting_mag_part_or_the_default() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(mag_type(&d, mako, &ids(&["optic_holo", "mag_45"])), "mag_45");
        assert_eq!(mag_type(&d, mako, &ids(&["optic_holo"])), "mag_30", "the default");
        assert_eq!(mag_type(&d, mako, &ids(&["skink_mag_60"])), "mag_30", "another gun's magazine");
    }

    /// Team deathmatch and free-for-all: the armor tier's points, the one ammo type once (whatever the
    /// magazine count) and the magazine type.
    #[test]
    fn a_deathmatch_loadout_pays_for_its_picks() {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        let mako = d.weapon("ar7_mako").unwrap();
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let drum = ["optic_holo".to_string(), "mag_drum60".to_string()];
        for mode in [Mode::Tdm, Mode::Ffa] {
            assert_eq!(d.rules.fixed_loadout(mode), Some(kit), "{mode:?}: one loadout for both");
            let t3 = HaloChoice::of_tier(kit, 3);
            let six = vec![ap(2); kit.mags as usize];
            assert_eq!(
                loadout_cost(&d, mode, mako, &t3, &six, &drum),
                GearCost { halo: 3, ammo: 2, mags: 2, ..GearCost::default() }
            );
            assert_eq!(
                loadout_cost(&d, mode, mako, &t3, &[ap(2)], &[]),
                GearCost { halo: 3, ammo: 2, ..GearCost::default() }
            );
        }
        assert_eq!(kit_cost(&d, kit, mako, 4, AmmoChoice::STANDARD, &[]).total(), 5);
        assert_eq!(kit_cost(&d, kit, mako, 9, AmmoChoice::STANDARD, &[]).halo, 0, "no such tier");
        assert_eq!(HaloChoice::of_tier(kit, 4), HaloChoice { core: Core::Mender, tiers: d.armor.loadout_tier_caps });
        assert!(!HaloChoice::of_tier(kit, 0).is_lit());
    }

    /// The variable 1-3x optic costs a point where the fixed 3x and every other optic are free (item 8d), the gun
    /// range too (it shows the points, with no limit). With no optic named, a gun's default optic is free.
    #[test]
    fn the_variable_optic_costs_more_than_the_fixed_3x() {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let t2 = HaloChoice::of_tier(kit, 2);
        let std = [AmmoChoice::STANDARD];
        for gun in ["ar7_mako", "vk50_warden"] {
            let w = d.weapon(gun).unwrap();
            let cost = |mode, parts: &[&str]| loadout_cost(&d, mode, w, &t2, &std, &ids(parts));
            for mode in Mode::ALL {
                assert_eq!(cost(mode, &["optic_1_3x"]).optic, 1, "{gun}: the variable optic");
                assert_eq!(cost(mode, &["optic_3x"]).optic, 0, "{gun}: the fixed 3x is free");
                assert_eq!(cost(mode, &[]).optic, 0, "{gun}: its default optic");
                assert_eq!(cost(mode, &["optic_1_3x"]).total(), cost(mode, &["optic_3x"]).total() + 1);
            }
        }
        assert!(kit.optic_points("optic_1_3x") > kit.optic_points("optic_3x"));
        let skink = d.weapon("sk9_skink").unwrap();
        assert_eq!(optic_type(&d, skink, &ids(&["optic_1_3x"])), Some("optic_reddot"), "does not fit: the default");
        assert_eq!(optic_type(&d, d.weapon("ar7_mako").unwrap(), &ids(&["mag_45", "optic_1_3x"])), Some("optic_1_3x"));
    }

    /// The deathmatch point table makes a trade-off (DIRECTION_LOG 17): T4 armor and the best ammo never fit
    /// together, with any gun and magazine; the sensible middles do.
    #[test]
    fn the_deathmatch_points_make_a_trade_off() {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let rip = |tier| AmmoChoice { kind: AmmoKind::Rip, tier };
        for mode in [Mode::Tdm, Mode::Ffa] {
            let budget = gear_budget(&d, mode).unwrap();
            assert_eq!(budget, 8, "{mode:?}");
            for w in &d.weapons.weapons {
                let mags: Vec<&str> = d
                    .attachments
                    .attachments
                    .iter()
                    .filter(|a| a.cat == AttachmentCategory::Mag && a.fits.contains(&w.id))
                    .map(|a| a.id.as_str())
                    .collect();
                let rounds: Vec<AmmoChoice> = d
                    .ammo
                    .types
                    .iter()
                    .flat_map(|(k, t)| (1..=t.tiers.len() as u8).map(|tier| AmmoChoice { kind: *k, tier }))
                    .filter(|c| d.ammo_for(w, *c).is_some_and(|a| a.player_loadout))
                    .collect();
                let cost = |armor, ammo, mag: &str| kit_cost(&d, kit, w, armor, ammo, &[mag.to_string()]).total();
                let best = rounds.iter().map(|c| d.ammo_for(w, *c).unwrap().gear_cost).max().unwrap();
                assert_eq!(best, 4, "{}: tier III is the best round", w.id);
                for mag in &mags {
                    for round in &rounds {
                        let pts = d.ammo_for(w, *round).unwrap().gear_cost;
                        if pts == best {
                            assert!(cost(4, *round, mag) > budget, "{}: T4 + {round:?} + {mag}", w.id);
                        }
                    }
                    // T4 with standard ammo fits any magazine
                    assert!(cost(4, AmmoChoice::STANDARD, mag) <= budget, "{}: T4 + STD + {mag}", w.id);
                }
                // every tier with standard ammo and the standard magazine
                for armor in 1..=kit.armor.len() as u8 {
                    assert!(cost(armor, AmmoChoice::STANDARD, &w.mag_default) <= budget, "{} T{armor}", w.id);
                }
            }
            let mako = d.weapon("ar7_mako").unwrap();
            let skink = d.weapon("sk9_skink").unwrap();
            let warden = d.weapon("vk50_warden").unwrap();
            let fits =
                |w, armor, ammo, mag: &str| kit_cost(&d, kit, w, armor, ammo, &[mag.to_string()]).total() <= budget;
            // the middles
            assert!(fits(mako, 3, ap(3), "mag_45"), "T3 + AP III + extended");
            assert!(fits(warden, 3, ap(3), "mag_8"));
            assert!(fits(skink, 3, rip(3), "skink_mag_60"));
            assert!(fits(mako, 2, ap(3), "mag_drum60"), "T2 + the best ammo + the drum");
            assert!(fits(mako, 4, ap(2), "mag_45"), "T4 + AP II + extended");
            assert!(fits(mako, 1, ap(3), "mag_drum60"));
            // the trade-offs
            assert!(!fits(mako, 3, ap(3), "mag_drum60"), "T3 + AP III + the drum");
            assert!(!fits(mako, 4, ap(2), "mag_drum60"), "T4 + AP II + the drum");
            assert!(!fits(skink, 4, rip(3), "skink_mag_40"), "T4 + RIP III");
        }
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// Round 5: tiered parts cost their tier's points (T1 free, T2 1, T3 2), a suppressor its own price, every
    /// gun's default part nothing; a full T3 Mako (stock, grip, compensator) is 6 points, so with it T4 armour and
    /// the best ammo never fit, and only the cheapest armour and ammo do.
    #[test]
    fn tiered_parts_pay_their_tier_and_a_full_t3_build_is_a_trade_off() {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        let mako = d.weapon("ar7_mako").unwrap();
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        assert_eq!(kit.tier_points, [0, 1, 2], "T1 free, T2 1, T3 2");
        for (id, tier, points) in [
            ("stock_tube_t1", 1, 0),
            ("stock_tube_t2", 2, 1),
            ("stock_tube_t3", 3, 2),
            ("grip_t1", 1, 0),
            ("grip_t2", 2, 1),
            ("grip_t3", 3, 2),
            ("comp_556_t1", 1, 0),
            ("comp_556_t2", 2, 1),
            ("comp_556_t3", 3, 2),
            ("mako_stock_light", 2, 1),
            ("mako_stock_precision", 3, 2),
        ] {
            let a = d.attachment(id).unwrap();
            assert_eq!((a.tier, kit.part_points(a)), (Some(tier), points), "{id}");
        }
        assert_eq!(kit.part_points(d.attachment("supp_556").unwrap()), 1, "a suppressor has its own price");
        assert_eq!(kit.part_points(d.attachment("mako_stock_standard").unwrap()), 0);
        let t3 = ids(&["stock_tube_t3", "grip_t3", "comp_556_t3"]);
        let c = kit_cost(&d, kit, mako, 0, AmmoChoice::STANDARD, &t3);
        assert_eq!((c.parts, c.total()), (6, 6));
        let budget = d.rules.tdm.gear_budget;
        let fits = |armor, ammo| kit_cost(&d, kit, mako, armor, ammo, &t3).total() <= budget;
        assert!(!fits(4, AmmoChoice::STANDARD), "T4 never sits with a full T3 Mako");
        assert!(!fits(4, ap(3)) && !fits(3, ap(1)), "nor T3 armour with any AP");
        assert!(fits(2, AmmoChoice::STANDARD) && fits(0, ap(2)) && fits(1, ap(1)), "the cheap halves do");
        // the gun range prices them too (its points show, with no limit)
        let h = HaloChoice::of_tier(kit, 2);
        assert_eq!(loadout_cost(&d, Mode::Range, mako, &h, &[AmmoChoice::STANDARD], &t3).parts, 6);
        // each category is counted once, first part that fits first (the host refuses doubles separately)
        let doubled = ids(&["grip_t3", "grip_t2", "comp_556_t3"]);
        assert_eq!(kit_cost(&d, kit, mako, 0, AmmoChoice::STANDARD, &doubled).parts, 4);
        // an old id opens as its new part, and is priced as one
        assert_eq!(kit_cost(&d, kit, mako, 0, AmmoChoice::STANDARD, &ids(&["grip_vertical"])).parts, 2);
    }

    /// Round 5: the families fit some guns, not all; the front shield is gone, its slot is the muzzle; the old
    /// grips are the shared rail grips.
    #[test]
    fn families_fit_some_guns_and_the_shield_is_gone() {
        let d = GameData::embedded();
        assert!(d.attachment("shield_front").is_none(), "the front shield is gone");
        assert!(AttachmentCategory::ALL.contains(&AttachmentCategory::Muzzle));
        assert!(d.attachments.is_optional(AttachmentCategory::Muzzle), "a bare muzzle is a pick");
        for (old, new) in [("grip_stub", "grip_t1"), ("grip_angled", "grip_t2"), ("grip_vertical", "grip_t3")] {
            assert_eq!(d.attachment(old).map(|a| a.id.as_str()), Some(new), "{old}");
        }
        let fits = |id: &str, gun: &str| d.attachment(id).is_some_and(|a| a.fits.iter().any(|f| f == gun));
        assert!(fits("supp_556", "ar7_mako") && !fits("supp_556", "vk50_warden"), "a suppressor per caliber");
        assert!(fits("supp_338", "vk50_warden") && !fits("supp_338", "ar7_mako"));
        assert!(
            fits("comp_556_t3", "ar7_mako") && !fits("comp_556_t3", "vk50_warden"),
            "no compensator on the bolt gun"
        );
        assert!(fits("grip_t2", "ar7_mako") && !fits("grip_t2", "vk50_warden"), "the Warden takes a bipod, not a grip");
        // The round 5 guns: the Hornet (9mm) and the Heron (5.56).
        assert!(fits("supp_9mm", "hx9_hornet") && !fits("supp_9mm", "ar7_mako"), "a 9mm suppressor");
        assert!(fits("supp_556", "dm4_heron") && fits("comp_556_t3", "dm4_heron"), "the Heron shares the 5.56 muzzles");
        assert!(fits("comp_9mm_t2", "hx9_hornet") && !fits("comp_556_t2", "hx9_hornet"));
        assert!(fits("stock_tube_t3", "hx9_hornet") && !fits("stock_tube_t3", "dm4_heron"), "the tube stocks");
        assert!(["grip_t1", "grip_t2", "grip_t3"].iter().all(|g| fits(g, "hx9_hornet") && fits(g, "dm4_heron")));
        assert!(fits("bipod", "dm4_heron") && fits("optic_thermal", "dm4_heron") && fits("optic_4x", "dm4_heron"));
        assert!(!fits("optic_3x", "hx9_hornet") && fits("optic_1_3x", "hx9_hornet"), "the Hornet: close-range optics");
        // The Bison (12 gauge): its own suppressor and the chokes, the shared tube stocks and rail grips, a red dot
        // or a holo and nothing magnified; no compensator.
        let b = "bk12_bison";
        assert!(fits("supp_12g", b) && !fits("supp_12g", "ar7_mako") && !fits("supp_556", b), "a 12-gauge can");
        assert!(fits("choke_tight", b) && fits("choke_wide", b) && !fits("choke_tight", "ar7_mako"), "the chokes");
        assert!(d.attachments.attachments.iter().filter(|a| a.id.starts_with("comp_")).all(|a| !fits(&a.id, b)));
        assert!(["stock_tube_t1", "grip_t1", "grip_t3", "laser", "flashlight"].iter().all(|p| fits(p, b)));
        assert!(fits("optic_reddot", b) && fits("optic_holo", b));
        assert!(["optic_1_3x", "optic_3x", "optic_4x", "optic_sniper", "optic_thermal"].iter().all(|o| !fits(o, b)));
        let default_mag = d
            .attachments
            .attachments
            .iter()
            .find(|a| a.cat == AttachmentCategory::Mag && a.default_for.iter().any(|g| g == b));
        assert_eq!(default_mag.map(|a| a.id.as_str()), Some("bison_tube_6"));
        for a in &d.attachments.attachments {
            if a.cat == AttachmentCategory::Muzzle {
                assert!(a.default_for.is_empty(), "{}: a bare muzzle is every gun's default", a.id);
            }
        }
        // the data check holds the families
        let mut bad = d.clone();
        bad.attachments.attachments.iter_mut().find(|a| a.id == "grip_t1").unwrap().fits.push("nope".into());
        assert!(bad.validate().is_err(), "a part that fits an unknown gun");
        let mut bad = d.clone();
        bad.attachments.attachments.iter_mut().find(|a| a.id == "supp_556").unwrap().cat = AttachmentCategory::Side;
        assert!(bad.validate().is_err(), "a suppressor off the muzzle");
        let mut bad = d.clone();
        bad.attachments.attachments.iter_mut().find(|a| a.id == "grip_t1").unwrap().tier = Some(4);
        assert!(bad.validate().is_err(), "a fourth tier");
        let mut bad = d.clone();
        bad.rules.deathmatch_loadout.tier_points = vec![1, 0, 2];
        assert!(bad.validate().is_err(), "a cheaper higher tier");
        let mut bad = d.clone();
        bad.attachments.renamed.insert("grip_t1".into(), "grip_t2".into());
        assert!(bad.validate().is_err(), "a live id renamed away");
    }
}
