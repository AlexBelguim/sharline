use super::*;
use crate::GameData;

fn heal(id: &str, weight: u16) -> PoolEntry {
    PoolEntry { item: LootItem::Heal(id.into()), weight, count: (1, 1) }
}

fn ammo(weight: u16) -> PoolEntry {
    PoolEntry {
        item: LootItem::Ammo(crate::data::WeaponClass::Pistol, crate::data::AmmoKind::Standard, 1),
        weight,
        count: (10, 20),
    }
}

/// A test file: Meds and Ammo pools at every rarity; a "plain" and a "good" ticket; a 6-ticket box (2 good, 4 plain).
fn file(pulls: (u8, u8)) -> BoxFile {
    let every = |e: fn(u16) -> PoolEntry| -> BTreeMap<Rarity, Vec<PoolEntry>> {
        Rarity::ALL.iter().map(|r| (*r, vec![e(3), e(1)])).collect()
    };
    let meds = |w| heal("gauze", w);
    let chances = Chances { legendary: 0.02, epic: 0.15, rare: 0.25, uncommon: 0.35 };
    let plain = Ticket { types: BTreeMap::from([(ItemType::Meds, 3), (ItemType::Ammo, 1)]), ..Default::default() };
    let good = Ticket {
        types: BTreeMap::from([(ItemType::Meds, 1)]),
        raise: Chances { legendary: 0.10, epic: 0.20, rare: 0.0, uncommon: 0.0 },
        ..Default::default()
    };
    BoxFile {
        types: BTreeMap::from([(ItemType::Meds, chances), (ItemType::Ammo, Chances { legendary: 0.0, ..chances })]),
        pools: BTreeMap::from([(ItemType::Meds, every(meds)), (ItemType::Ammo, every(ammo))]),
        tickets: BTreeMap::from([("plain".to_string(), plain), ("good".to_string(), good)]),
        boxes: BTreeMap::from([(
            "duffel".to_string(),
            BoxType {
                name: "DUFFEL".into(),
                kind: BoxKind::Container,
                prop: String::new(),
                grid: (6, 3),
                pulls,
                bag: vec![("plain".into(), 4), ("good".into(), 2)],
                first: None,
            },
        )]),
        ..Default::default()
    }
}

/// Ticket draws are without replacement: a box that pulls its whole bag gets every ticket (both good ones).
#[test]
fn a_full_pull_contains_every_ticket() {
    let f = file((6, 6));
    for i in 0..500 {
        let mut drawn = f.draw("duffel", 7, &format!("b{i}"));
        assert_eq!(drawn.len(), 6);
        drawn.sort();
        assert_eq!(drawn, ["good", "good", "plain", "plain", "plain", "plain"]);
    }
    // a pull of 3 gets a good ticket about 4/5 of the time: 1 - C(4,3)/C(6,3) = 0.8
    let f3 = file((3, 3));
    let hits = (0..6000).filter(|i| f3.draw("duffel", 2, &format!("x{i}")).contains(&"good")).count();
    assert!((hits as f64 / 6000.0 - 0.8).abs() < 0.02, "{hits}");
    // N follows the range
    let fr = file((2, 5));
    let mut seen = [0u32; 7];
    for i in 0..4000 {
        seen[fr.draw("duffel", 3, &format!("n{i}")).len()] += 1;
    }
    assert!(seen[2..=5].iter().all(|c| (800..1200).contains(c)) && seen[0] + seen[1] + seen[6] == 0, "{seen:?}");
}

/// The rarity cascade: top down, a fresh roll at each step; the effective odds are the formula's (the top step's chance,
/// then each step's chance times every miss above it), and the rolls match them.
#[test]
fn the_cascade_order_and_effective_odds_match_the_formula() {
    let c = Chances { legendary: 0.02, epic: 0.15, rare: 0.25, uncommon: 0.35 };
    let eff = c.effective(0.0);
    let want = [0.02, 0.98 * 0.15, 0.98 * 0.85 * 0.25, 0.98 * 0.85 * 0.75 * 0.35, 0.98 * 0.85 * 0.75 * 0.65];
    for (i, (_, p)) in eff.iter().enumerate() {
        assert!((p - want[i]).abs() < 1e-6, "{i}: {p} vs {}", want[i]);
    }
    assert!((eff.iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs() < 1e-9);
    assert_eq!(eff.map(|(r, _)| r), [Rarity::Legendary, Rarity::Epic, Rarity::Rare, Rarity::Uncommon, Rarity::Common]);
    // the rolls follow them
    let mut rng = SplitMix::new(11);
    let n = 200_000;
    let mut counts = BTreeMap::new();
    for _ in 0..n {
        *counts.entry(BoxFile::roll_rarity(&c, 0.0, &mut rng)).or_insert(0u32) += 1;
    }
    for (r, p) in eff {
        let got = *counts.get(&r).unwrap_or(&0) as f64 / n as f64;
        assert!((got - p).abs() < 0.004, "{r:?}: {got} vs {p}");
    }
    // a step of 1 always hits, a step of 0 never
    let sure = Chances { epic: 1.0, ..Default::default() };
    assert_eq!(BoxFile::roll_rarity(&sure, 0.0, &mut rng), Rarity::Epic);
    assert_eq!(BoxFile::roll_rarity(&Chances::default(), 0.0, &mut rng), Rarity::Common);
}

/// Type first, then rarity at that type's own chances: the ticket's type weights decide the type, and each type rolls
/// its own table (Ammo here never rolls Legendary); a good ticket raises them; `set` replaces a type's table.
#[test]
fn type_then_rarity_with_per_type_tables_and_ticket_overrides() {
    let mut f = file((1, 1));
    let mut rng = SplitMix::new(3);
    let n = 40_000;
    let (mut meds, mut legendary_ammo) = (0, 0);
    for _ in 0..n {
        let p = f.roll_ticket("plain", 0.0, &mut rng).unwrap();
        meds += usize::from(p.kind == ItemType::Meds);
        legendary_ammo += usize::from(p.kind == ItemType::Ammo && p.rarity == Rarity::Legendary);
    }
    assert!((meds as f64 / n as f64 - 0.75).abs() < 0.01, "3 : 1 by the type weights");
    assert_eq!(legendary_ammo, 0, "Ammo's own table has no Legendary");
    let good = f.chances(&f.tickets["good"], ItemType::Meds);
    assert!((good.legendary - 0.12).abs() < 1e-6 && (good.epic - 0.35).abs() < 1e-6, "raised: {good:?}");
    // set: the plain ticket rolls Meds at Epic always
    f.tickets.get_mut("plain").unwrap().set.insert(ItemType::Meds, Chances { epic: 1.0, ..Default::default() });
    for _ in 0..200 {
        let p = f.roll_ticket("plain", 0.0, &mut rng).unwrap();
        if p.kind == ItemType::Meds {
            assert_eq!(p.rarity, Rarity::Epic);
        }
    }
    // the odds helper agrees: the plain tickets' Meds are 4/6 * 3/4 of the pulls, the good ones' 2/6
    let odds = file((1, 1)).odds("duffel", 0.0);
    let m = odds.iter().find(|(k, ..)| *k == ItemType::Meds).unwrap();
    assert!((m.1 - (4.0 / 6.0 * 0.75 + 2.0 / 6.0)).abs() < 1e-9, "{}", m.1);
}

/// A pool that grows never changes the type or rarity odds: the same seed rolls the same types and rarities.
#[test]
fn a_growing_pool_does_not_change_the_odds() {
    let small = file((2, 6));
    let mut big = small.clone();
    for pool in big.pools.values_mut() {
        for (r, entries) in pool.iter_mut() {
            entries.push(heal("vial_1", 9));
            if *r == Rarity::Legendary {
                entries.push(heal("vial_4", 40));
            }
        }
    }
    for i in 0..500 {
        let id = format!("box_{i}");
        let key = |f: &BoxFile| f.roll("duffel", 42, &id, 0.0).iter().map(|p| (p.kind, p.rarity)).collect::<Vec<_>>();
        assert_eq!(key(&small), key(&big), "{id}");
    }
}

/// Luck: 0 changes nothing; otherwise each check is 1 - (1 - p)^(1 + luck), never past 1, and the odds helper takes it.
#[test]
fn luck_adds_tries_with_diminishing_returns() {
    for p in [0.0, 0.02, 0.15, 0.35, 0.9, 1.0] {
        assert_eq!(lucky(p, 0.0), p);
        assert!((lucky(p, 1.0) - (1.0 - (1.0 - p) * (1.0 - p))).abs() < 1e-6);
        assert!(lucky(p, 50.0) <= 1.0);
    }
    assert!((lucky(0.02, 1.0) - 0.0396).abs() < 1e-5);
    assert!((lucky(0.35, 1.0) - 0.5775).abs() < 1e-5);
    let f = file((2, 6));
    for i in 0..200 {
        let id = format!("l{i}");
        assert_eq!(f.roll("duffel", 5, &id, 0.0), f.roll("duffel", 5, &id, 0.0));
    }
    let c = Chances { legendary: 0.02, epic: 0.15, rare: 0.25, uncommon: 0.35 };
    let lucky_eff = c.effective(1.0);
    assert!((lucky_eff[0].1 - 0.0396).abs() < 1e-5);
    let odds0 = f.odds("duffel", 0.0);
    let odds1 = f.odds("duffel", 1.0);
    assert_eq!(
        odds0.iter().map(|o| o.1).collect::<Vec<_>>(),
        odds1.iter().map(|o| o.1).collect::<Vec<_>>(),
        "type shares stay"
    );
    let meds = |o: &[TypeOdds]| o.iter().find(|x| x.0 == ItemType::Meds).unwrap().2[0].1;
    assert!(meds(&odds1) > meds(&odds0), "more Legendary");
}

/// The same match seed and box id give the same box.
#[test]
fn boxes_are_reproducible_from_the_match_seed() {
    let f = file((2, 5));
    let a = f.roll("duffel", 1, "box_a", 0.0);
    assert_eq!(a, f.roll("duffel", 1, "box_a", 0.0));
    assert!((2..40).filter(|s| f.roll("duffel", *s, "box_a", 0.0) != a).count() > 30);
    assert!(f.roll("no_such_box", 1, "x", 0.0).is_empty());
}

/// An empty rarity falls to the next lower one with entries, then the next higher.
#[test]
fn an_empty_rarity_falls_back() {
    let mut f = file((1, 1));
    let pool = f.pools.get_mut(&ItemType::Meds).unwrap();
    pool.clear();
    pool.insert(Rarity::Uncommon, vec![heal("gauze", 1)]);
    pool.insert(Rarity::Epic, vec![heal("vial_4", 1)]);
    let mut rng = SplitMix::new(1);
    let r = |f: &BoxFile, r, rng: &mut SplitMix| f.pick(ItemType::Meds, r, rng).map(|(r, _)| r);
    assert_eq!(r(&f, Rarity::Rare, &mut rng), Some(Rarity::Uncommon));
    assert_eq!(r(&f, Rarity::Legendary, &mut rng), Some(Rarity::Epic));
    assert_eq!(r(&f, Rarity::Common, &mut rng), Some(Rarity::Uncommon), "then higher");
    assert!(f.pick(ItemType::Gear, Rarity::Common, &mut rng).is_none());
}

/// The shipped boxes validate, roll items of the game within their pulls, and print their real odds (for tuning:
/// `cargo test -p vetf_sim loot_box_odds -- --nocapture`).
#[test]
fn loot_box_odds_report() {
    let d = GameData::embedded();
    assert!(!d.boxes.boxes.is_empty());
    for (id, b) in &d.boxes.boxes {
        for i in 0..40 {
            let pulls = d.boxes.roll(id, 5, &format!("{id}_{i}"), 0.0);
            assert!((b.pulls.0 as usize..=b.pulls.1 as usize).contains(&pulls.len()), "{id}");
            for p in &pulls {
                assert_eq!(d.loot.problem_with(&p.rolled.item, &d), None);
                assert_eq!(ItemType::of(&p.rolled.item, &d), Some(p.kind));
            }
        }
        let shares: f64 = d.boxes.odds(id, 0.0).iter().map(|o| o.1).sum();
        assert!((shares - 1.0).abs() < 1e-9, "{id}: {shares}");
    }
    println!("{}", d.boxes.odds_report(0.0));
}

/// A container with compartments (DIRECTION_LOG 53) deals every ticket its box draws among them: none lost, none made
/// up, from the seed alone; a compartment is empty at the chance given, and at least one always holds the tickets.
#[test]
fn compartments_share_the_boxs_tickets() {
    let f = file((3, 6));
    let mut empties = 0;
    let n = 4000;
    for i in 0..n {
        let id = format!("cab_{i}");
        let dealt = f.deal("duffel", 9, &id, 4, 0.3);
        assert_eq!(dealt.len(), 4);
        assert_eq!(dealt, f.deal("duffel", 9, &id, 4, 0.3), "the same seed deals the same");
        let mut all: Vec<&str> = dealt.iter().flatten().map(String::as_str).collect();
        let mut drawn = f.draw("duffel", 9, &id);
        all.sort();
        drawn.sort();
        assert_eq!(all, drawn, "every drawn ticket goes to one compartment");
        assert!(dealt.iter().any(|d| !d.is_empty()));
        empties += dealt.iter().filter(|d| d.is_empty()).count();
    }
    // three to six tickets over the full compartments: an empty one is (nearly always) one that rolled empty
    let share = empties as f64 / (4 * n) as f64;
    assert!((0.25..0.36).contains(&share), "{share}");
    // one compartment never rolls empty, whatever the chance
    assert!((0..200).all(|i| !f.deal("duffel", 1, &format!("x{i}"), 1, 1.0)[0].is_empty()));
}

/// Loose loot's own count draws that many tickets, from as many fresh bags as it takes; without one, the box's pulls.
#[test]
fn a_count_draws_that_many_tickets() {
    let f = file((1, 2));
    for i in 0..300 {
        let id = format!("shelf_{i}");
        let n = f.draw_count("duffel", 3, &id, Some((2, 9))).len();
        assert!((2..=9).contains(&n), "{n}");
        assert_eq!(f.draw_count("duffel", 3, &id, None), f.draw("duffel", 3, &id));
    }
    assert!(f.draw_count("nothing", 3, "a", Some((1, 2))).is_empty());
}

/// The ship's materials (design/systems/SHIP_WORKSHOP.md): each area tier's salvage gives its own material and those
/// below it, never one from a better guarded area, and no other box or ticket gives any.
#[test]
fn salvage_gives_no_better_than_its_area() {
    let d = GameData::embedded();
    let order = ["scrap", "machine_part", "control_core", "beam_coil"];
    for (tier, kind) in ["salvage_l1", "salvage_l2", "salvage_l3", "salvage_l4"].iter().enumerate() {
        let mut got = [0usize; 4];
        for i in 0..2000 {
            for p in d.boxes.roll(kind, 5, &format!("s{i}"), 0.0) {
                let LootItem::Material(id) = &p.rolled.item else { panic!("{kind} gave {:?}", p.rolled.item) };
                got[order.iter().position(|o| o == id).unwrap_or_else(|| panic!("{id}"))] += 1;
            }
        }
        assert!(got[tier] > 0, "{kind} never gives a {}", order[tier]);
        assert!(got[tier + 1..].iter().all(|n| *n == 0), "{kind}: {got:?}");
    }
    for (name, t) in &d.boxes.tickets {
        assert_eq!(
            t.types.contains_key(&ItemType::Material),
            name.starts_with("salvage_") || name == "open_part",
            "{name}"
        );
    }
}
