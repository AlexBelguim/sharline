//! Loadout gear: the shield tank a player picks ([`TankChoice`], DIRECTION_LOG 83) and the points a whole loadout
//! costs. The host (validation) and the Loadout screen (RESULT panel, cost chips) use the same functions, so
//! they always agree. Team deathmatch and free-for-all price their picks ([`kit_cost`], `rules.ron`
//! `deathmatch_loadout`: the tank, the one ammo type once, the magazine type, the optic) against a budget;
//! the gun range prices the same picks with no limit.

use crate::data::{AmmoChoice, AttachmentCategory, AttachmentSpec, DeathmatchLoadout, GameData, Mode, WeaponSpec};
use crate::shield::{GRADES, ShieldFile, Tank};
use serde::{Deserialize, Serialize};

/// The shield tank a loadout picks: its grade, 1 to 4 (0: none, so no shield).
///
/// Saved files from before the tanks still read: a halo of cores per body part (`(cores: (head: 4, ..))`) or of tiers
/// per arc (`(tiers: (head: 2, ..))`) becomes a tank of its best head or torso tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
pub struct TankChoice {
    pub grade: u8,
}

impl<'de> Deserialize<'de> for TankChoice {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Now {
            grade: u8,
        }
        #[derive(Deserialize)]
        struct Parts {
            head: u8,
            torso: u8,
            arms: u8,
            legs: u8,
        }
        #[derive(Deserialize)]
        struct Saved {
            #[serde(default, deserialize_with = "bare")]
            grade: Option<u8>,
            #[serde(default, deserialize_with = "bare")]
            cores: Option<Parts>,
            #[serde(default, deserialize_with = "bare")]
            tiers: Option<Parts>,
        }
        /// A field that is there, without RON's `Some(..)` round it.
        fn bare<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
            T::deserialize(d).map(Some)
        }
        // The wire (postcard) is not self-describing: only the current shape goes over it.
        if !d.is_human_readable() {
            return Now::deserialize(d).map(|n| TankChoice { grade: n.grade });
        }
        let s = Saved::deserialize(d)?;
        // The old head and torso took two cores a tier.
        let old = |p: Parts, per_tier: u8| match p.head.max(p.torso).div_ceil(per_tier) {
            0 if p.arms.max(p.legs) > 0 => 1,
            t => t.min(GRADES),
        };
        let grade = s.grade.or(s.cores.map(|p| old(p, 2))).or(s.tiers.map(|p| old(p, 1)));
        Ok(TankChoice { grade: grade.unwrap_or(0) })
    }
}

impl TankChoice {
    pub const NONE: TankChoice = TankChoice { grade: 0 };

    /// A tank of `grade` (past the best: the best).
    pub fn new(grade: u8) -> Self {
        Self { grade: grade.min(GRADES) }
    }

    pub fn tank(&self, shield: &ShieldFile) -> Tank {
        shield.tank(self.grade)
    }
}

/// The points of a loadout, split as the RESULT panel shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GearCost {
    /// The shield tank.
    pub tank: u32,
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
        self.tank + self.ammo + self.mags + self.optic + self.parts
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

/// The points of a deathmatch loadout's picks: a tank of grade `tank` (0: none), the one
/// ammo type (paid once: every magazine carries it; ammo the gun cannot load costs nothing here, the host
/// refuses it separately), and the gun's parts: the magazine type, the optic and the rest (tiered parts and
/// suppressors, `DeathmatchLoadout::part_points`).
pub fn kit_cost(
    data: &GameData,
    kit: &DeathmatchLoadout,
    weapon: &WeaponSpec,
    tank: u8,
    ammo: AmmoChoice,
    attachments: &[String],
) -> GearCost {
    let mut cost = GearCost {
        tank: kit.tank_points(tank),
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

/// The points of a loadout in `mode`: [`kit_cost`] of its tank, slot 1's ammo and the gun's parts (nothing in a mode
/// without picks).
pub fn loadout_cost(
    data: &GameData,
    mode: Mode,
    weapon: &WeaponSpec,
    tank: &TankChoice,
    mags: &[AmmoChoice],
    attachments: &[String],
) -> GearCost {
    let ammo = mags.first().copied().unwrap_or(AmmoChoice::STANDARD);
    data.rules
        .fixed_loadout(mode)
        .map(|kit| kit_cost(data, kit, weapon, tank.grade, ammo, attachments))
        .unwrap_or_default()
}

impl std::ops::Add for GearCost {
    type Output = GearCost;
    fn add(self, o: GearCost) -> GearCost {
        GearCost {
            tank: self.tank + o.tank,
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
        // FRONTLINE's base budget; the pushed-back team's catch-up points come on top (`frontline::FrontState::catch_up`)
        Mode::Frontline => Some(data.rules.frontline.gear_budget),
        // The campaign wears its mission's LOANER kit: no points.
        Mode::Range | Mode::Br | Mode::Campaign => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::AmmoKind;

    /// Halos saved before the tanks read as a tank of their best head or torso tier; the current shape as itself.
    #[test]
    fn old_saved_halos_become_a_tank() {
        let read = |s: &str| ron::from_str::<TankChoice>(s).unwrap().grade;
        assert_eq!(read("(core: Bulwark, tiers: (head: 2, torso: 3, arms: 1, legs: 0))"), 3);
        assert_eq!(read("(cores: (head: 4, torso: 4, arms: 0, legs: 0))"), 2);
        assert_eq!(read("(cores: (head: 3, torso: 8, arms: 0, legs: 0))"), 4);
        assert_eq!(read("(cores: (head: 0, torso: 0, arms: 2, legs: 1))"), 1);
        assert_eq!(read("(cores: (head: 0, torso: 0, arms: 0, legs: 0))"), 0);
        let now = TankChoice::new(3);
        assert_eq!(read(&ron::to_string(&now).unwrap()), 3, "(the wire: vetf_net's roundtrip tests)");
    }

    /// The gun range prices the same picks as team deathmatch, with no limit.
    #[test]
    fn the_range_prices_the_picks_with_no_limit() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let ap2 = [AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 2 }; 4];
        let drum = ["mag_drum60".to_string()];
        let t = TankChoice::new(2);
        let range = loadout_cost(&d, Mode::Range, mako, &t, &ap2, &drum);
        assert_eq!(range, loadout_cost(&d, Mode::Tdm, mako, &t, &ap2, &drum));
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

    /// Team deathmatch and free-for-all: the tank's points, the one ammo type once (whatever the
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
            let t3 = TankChoice::new(3);
            let six = vec![ap(2); kit.mags as usize];
            assert_eq!(
                loadout_cost(&d, mode, mako, &t3, &six, &drum),
                GearCost { tank: 3, ammo: 2, mags: 2, ..GearCost::default() }
            );
            assert_eq!(
                loadout_cost(&d, mode, mako, &t3, &[ap(2)], &[]),
                GearCost { tank: 3, ammo: 2, ..GearCost::default() }
            );
        }
        assert_eq!(kit_cost(&d, kit, mako, 4, AmmoChoice::STANDARD, &[]).total(), 5);
        assert_eq!(kit_cost(&d, kit, mako, 9, AmmoChoice::STANDARD, &[]).tank, 0, "no such tier");
    }

    /// The variable 1-3x optic costs a point where the fixed 3x and every other optic are free (item 8d), the gun
    /// range too (it shows the points, with no limit). With no optic named, a gun's default optic is free.
    #[test]
    fn the_variable_optic_costs_more_than_the_fixed_3x() {
        let d = GameData::embedded();
        let kit = &d.rules.deathmatch_loadout;
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let t2 = TankChoice::new(2);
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
                // A beam's cell loads standard cells only (new guns, NEW_GUNS.md): nothing to trade off.
                if w.cls == crate::data::WeaponClass::Energy {
                    assert_eq!(best, 0, "{}: standard cells only", w.id);
                    continue;
                }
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
                for armor in 1..=GRADES {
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
        let h = TankChoice::new(2);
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
        assert!(fits("optic_2x", "hx9_hornet") && !fits("optic_2x", "sk9_skink"), "the plain 2x");
        assert!(!fits("optic_3x", "hx9_hornet") && fits("optic_1_3x", "hx9_hornet"), "the Hornet: close-range optics");
        // The Bison (12 gauge): its own suppressor and the chokes, the shared tube stocks and rail grips, a red dot
        // or a holo and nothing magnified; no compensator.
        let b = "bk12_bison";
        assert!(fits("supp_12g", b) && !fits("supp_12g", "ar7_mako") && !fits("supp_556", b), "a 12-gauge can");
        assert!(fits("choke_tight", b) && fits("choke_wide", b) && !fits("choke_tight", "ar7_mako"), "the chokes");
        assert!(d.attachments.attachments.iter().filter(|a| a.id.starts_with("comp_")).all(|a| !fits(&a.id, b)));
        assert!(["stock_tube_t1", "grip_t1", "grip_t3", "laser", "flashlight"].iter().all(|p| fits(p, b)));
        assert!(fits("optic_reddot", b) && fits("optic_holo", b));
        assert!(["optic_1_3x", "optic_2x", "optic_3x", "optic_4x", "optic_sniper", "optic_thermal"].iter().all(|o| !fits(o, b)));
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
