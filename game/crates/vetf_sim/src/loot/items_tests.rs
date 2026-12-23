use super::*;
use crate::build_mode::LootSpot;
use crate::data::{AmmoChoice, AmmoKind};
use crate::inventory::UidGen;
use crate::inventory::world::{LootSource, SpotPlan, plan_spot, roll_source};

fn data() -> GameData {
    GameData::embedded()
}

const N: usize = 40_000;

/// How often ticket `t` gives each tier at `place`, out of [`N`].
fn tiers(d: &GameData, t: &str, place: Option<&Place>) -> BTreeMap<Rarity, f32> {
    let mut rng = SplitMix::new(11);
    let mut out = BTreeMap::new();
    for _ in 0..N {
        *out.entry(d.roll_slot(t, place, 0.0, &mut rng).expect("a slot is never empty").rarity).or_insert(0.0) +=
            1.0 / N as f32;
    }
    out
}

fn near(a: &BTreeMap<Rarity, f32>, b: &BTreeMap<Rarity, f32>, by: f32) -> bool {
    Rarity::ALL.iter().all(|r| (a.get(r).unwrap_or(&0.0) - b.get(r).unwrap_or(&0.0)).abs() < by)
}

/// Every item a player can hold has exactly one line (one tier, one value).
#[test]
fn every_item_has_one_tier_and_one_value() {
    let d = data();
    let mut want: Vec<LootItem> = Vec::new();
    want.extend(d.weapons.weapons.iter().filter(|w| !w.hidden).map(|w| LootItem::Weapon(w.id.clone())));
    want.extend(d.attachments.attachments.iter().map(|a| LootItem::Part(a.id.clone())));
    want.extend(d.items.items.iter().map(|i| LootItem::Heal(i.id.clone())));
    want.extend((1..=crate::shield::GRADES).map(LootItem::Tank));
    want.extend(d.inventory.rigs.iter().map(|r| LootItem::Rig(r.id.clone())));
    want.extend(d.inventory.bags.iter().map(|b| LootItem::Bag(b.id.clone())));
    want.extend(d.inventory.materials.iter().map(|m| LootItem::Material(m.id.clone())));
    want.extend(d.inventory.throws.keys().map(|k| LootItem::Throwable(*k)));
    for class in d.ammo.classes.keys() {
        for (kind, ty) in &d.ammo.types {
            for tier in 1..=ty.tiers.len() as u8 {
                let choice = AmmoChoice { kind: *kind, tier };
                if d.ammo.resolve(*class, choice).is_some_and(|a| a.player_loadout) {
                    want.push(LootItem::Ammo(*class, *kind, tier));
                }
            }
        }
    }
    let missing: Vec<_> = want.iter().filter(|i| d.loot_items.row(i).is_none()).collect();
    assert!(missing.is_empty(), "no line in loot_items.ron: {missing:?}");

    let mut twice = d.loot_items.clone();
    twice.items.push(twice.items[0].clone());
    assert!(twice.validate(&d).is_err(), "a second tier for one item is refused");
}

/// Growing or shrinking the list never changes the chance of a tier.
#[test]
fn the_item_list_never_moves_the_tier_odds() {
    let d = data();
    let before = tiers(&d, "plain", None);
    let mut more = d.clone();
    for r in &mut more.loot_items.items {
        if r.tier == Rarity::Epic {
            r.weight *= 50;
        }
    }
    let mut fewer = d.clone();
    let mut kept = 0;
    fewer.loot_items.items.retain(|r| {
        kept += (r.tier == Rarity::Common && r.weight > 0) as u32;
        r.tier != Rarity::Common || kept <= 3
    });
    assert!(near(&before, &tiers(&more, "plain", None), 0.012));
    assert!(near(&before, &tiers(&fewer, "plain", None), 0.012));
    assert!((before[&Rarity::Epic] - 0.012).abs() < 0.004, "{before:?}");
}

/// A more dangerous place gives more of every good tier, and a guaranteed slot never gives less than its tier.
#[test]
fn places_raise_the_odds_and_guarantees_hold() {
    let d = data();
    let good = |danger: u8| {
        let mut p = d.loot_place("hf_yard").expect("the yard").clone();
        p.danger = danger;
        let t = tiers(&d, "good", Some(&p));
        t.get(&Rarity::Epic).unwrap_or(&0.0) + t.get(&Rarity::Legendary).unwrap_or(&0.0)
    };
    let by: Vec<f32> = (1..=4).map(good).collect();
    assert!(by.windows(2).all(|w| w[1] > w[0] * 1.2), "{by:?}");
    let mut rng = SplitMix::new(3);
    for (ticket, least) in [("safe_first", Rarity::Rare), ("case_first", Rarity::Uncommon)] {
        for _ in 0..3000 {
            assert!(d.roll_slot(ticket, None, 0.0, &mut rng).expect("a slot").rarity >= least);
        }
    }
    for i in 0..200 {
        for (kind, first) in [("secure_safe", "safe_first"), ("weapon_case", "case_first")] {
            assert!(d.boxes.draw(kind, i, "box").contains(&first), "{kind} always has its guaranteed slot");
        }
    }
}

/// A place leans toward its own types; an item with `maps` turns up only there.
#[test]
fn places_favor_types_and_maps_have_their_own_items() {
    let d = data();
    let share = |place: Option<&Place>| {
        let mut rng = SplitMix::new(5);
        let n = (0..N).filter(|_| d.roll_slot("plain", place, 0.0, &mut rng).unwrap().kind == ItemType::Meds).count();
        n as f32 / N as f32
    };
    let mut p = d.loot_place("hf_yard").unwrap().clone();
    p.danger = 2;
    p.favor = [(ItemType::Meds, 3)].into();
    assert!(share(Some(&p)) > share(None) * 1.5);

    let mut d = d;
    let gauze = LootItem::Heal("gauze".into());
    d.loot_items.items.iter_mut().find(|r| r.item == gauze).unwrap().maps = vec!["elsewhere".into()];
    let mut rng = SplitMix::new(6);
    assert!((0..5000).all(|_| d.roll_slot("meds", Some(&p), 0.0, &mut rng).unwrap().rolled.item != gauze));
}

/// HULLFALL's own containers all roll something, and a sealed pod always holds something rare or better.
#[test]
fn hullfalls_containers_roll() {
    let d = data();
    let mut uids = UidGen::default();
    for kind in ["pod", "pod_sealed", "luggage", "case", "toolbox", "drawers", "cabinet", "locker", "desk", "shelf"] {
        for seed in 0..200 {
            let items = roll_source(&d, &LootSource::Box { kind: kind.into() }, seed, "spot", 0.0, &mut uids);
            assert!(!items.is_empty(), "{kind}");
            let best = items.iter().filter_map(|i| d.item_tier(i)).max();
            assert!(kind != "pod_sealed" || best >= Some(Rarity::Rare), "{best:?}");
        }
    }
}

/// Bigger things lie openly only where they have room, at any seed; a spot too small for all of them stays empty.
#[test]
fn an_open_spot_holds_one_thing_that_fits() {
    let d = data();
    let mut uids = UidGen::default();
    let sizes: &[(u8, u8)] = &[(1, 1), (2, 1), (1, 2), (2, 2), (3, 2), (6, 3)];
    for kind in ["open_gun", "open_gear", "open_part"] {
        for &(a, b) in sizes {
            let mut found = 0;
            for seed in 0..300 {
                let mut s = LootSpot::new("spot", [0.0; 3], kind);
                (s.fits, s.place) = (Some((a, b)), Some("hf_berth_0".into()));
                let SpotPlan::Ground { items } = plan_spot(&d, &s, seed, &mut uids) else { panic!("{kind}") };
                assert!(items.len() <= 1);
                for i in &items {
                    let (w, h) = i.size(&d.inventory, &d);
                    assert!((w <= a && h <= b) || (h <= a && w <= b), "{i:?} on {a} x {b}");
                }
                found += items.len();
            }
            // every type has something of 3 x 2, and nothing of one square
            let want = match (a, b) {
                (1, 1) => 0,
                (3, 2) | (6, 3) => 300,
                _ => continue,
            };
            assert_eq!(found, want, "{kind} {a} x {b}");
        }
    }
}

/// A shelf box's items lie in its small grid without growing it.
#[test]
fn a_shelf_box_holds_what_fits_in_it() {
    let d = data();
    let mut uids = UidGen::default();
    for kind in ["shelf_box", "shelf_box_parts", "shelf_box_meds"] {
        let size = d.boxes.boxes[kind].grid;
        for seed in 0..500 {
            let items = roll_source(&d, &LootSource::Box { kind: kind.into() }, seed, "box", 0.0, &mut uids);
            assert!(!items.is_empty(), "{kind}");
            let g = crate::inventory::world::pack(size, items, &d);
            assert_eq!((g.w, g.h), size, "{kind} {seed}");
        }
    }
}

/// The battle royale's tickets keep their own roll.
#[test]
fn the_battle_royale_rolls_as_before() {
    let d = data();
    for (name, t) in d.boxes.tickets.iter().filter(|(n, _)| n.starts_with("br_") || n.starts_with("salvage_")) {
        assert!(t.tiers.is_none(), "{name}");
        let (mut a, mut b) = (SplitMix::new(9), SplitMix::new(9));
        for _ in 0..50 {
            assert_eq!(d.roll_slot(name, None, 0.3, &mut a), d.boxes.roll_ticket(name, 0.3, &mut b));
        }
    }
}

/// A stack counts whole, a gun with its parts and magazine, and rounds by their fill word, never their count.
#[test]
fn worth_adds_up_and_never_counts_rounds() {
    let d = data();
    let mut uids = UidGen::default();
    let mut item = |kind, count| Item { count, ..Item::new(uids.fresh(), kind) };
    let marks = |m| Worth { marks: m, premium: 0 };
    assert_eq!(d.item_worth(&item(ItemKind::Material("scrap".into()), 4)), marks(60));
    let gun = item(ItemKind::Gun { weapon: "ar7_mako".into(), parts: vec!["optic_holo".into()], mag: None }, 1);
    assert_eq!((d.item_worth(&gun), d.item_tier(&gun)), (marks(2550), Some(Rarity::Rare)));
    let heron = item(ItemKind::Gun { weapon: "dm4_heron".into(), parts: vec!["grip_t1".into()], mag: None }, 1);
    assert_eq!(d.item_worth(&heron), Worth { marks: 90, premium: 2 });

    let class = crate::data::WeaponClass::AssaultRifle;
    let full = d.inventory.rounds_stack[&class];
    let mut rounds = |n| d.item_worth(&item(ItemKind::Rounds { class, ammo: AmmoChoice::STANDARD }, n));
    assert_eq!(rounds(full), marks(60));
    assert_eq!(rounds(full / 2), rounds(full / 2 + 1), "two counts with one word have one price");
    let mut mag = |n| {
        let m = MagState { part: "mag_30".into(), ammo: AmmoChoice::STANDARD, rounds: n };
        d.item_worth(&item(ItemKind::Mag(m), 1)).marks
    };
    assert_eq!(mag(14), mag(16));
    assert!(mag(0) == 60 && mag(30) > mag(15) && mag(15) > mag(0));
    assert_eq!(d.item_tier(&item(ItemKind::Key("key".into()), 1)), None);
    assert!(d.loot_items.row(&LootItem::Ammo(class, AmmoKind::ArmorPiercing, 3)).unwrap().tier >= Rarity::Epic);
}

/// A source in a place survives the trip to a client.
#[test]
fn a_placed_source_serializes() {
    let s = LootSource::At { place: "hf_berth_0".into(), source: Box::new(LootSource::Box { kind: "crate".into() }) };
    assert_eq!(ron::from_str::<LootSource>(&ron::to_string(&s).unwrap()).unwrap(), s);
}

fn harbour() -> crate::build_mode::Placements {
    let text = include_str!("../../../../assets/maps/harbour_front/loot.ron");
    crate::build_mode::Placements::from_ron(text).expect("harbour_front/loot.ron")
}

/// Every place Harbour Front's spots name exists, is on that map and is used.
#[test]
fn harbour_fronts_spots_name_its_places() {
    let d = data();
    let spots = harbour().loot_spots;
    for s in &spots {
        let id = s.place.as_deref().unwrap_or_else(|| panic!("{} names no place", s.id));
        assert_eq!(d.loot_place(id).unwrap_or_else(|| panic!("{}: no place {id}", s.id)).map, "harbour_front");
    }
    for id in d.loot_items.places.keys() {
        assert!(spots.iter().any(|s| s.place.as_ref() == Some(id)), "{id} has no loot");
    }
}

/// Epics and legendaries are rare on Harbour Front but not capped: a few a raid, more in Berth 0 than anywhere safe.
/// Run with `--nocapture` for the table.
#[test]
fn harbour_front_holds_a_few_epics_a_raid() {
    let d = data();
    let map = harbour();
    let raids = 150;
    let (mut top, mut by): (Vec<u32>, BTreeMap<(u8, Rarity), u32>) = (Vec::new(), BTreeMap::new());
    for seed in 0..raids {
        let mut uids = UidGen::default();
        let mut n = 0;
        for s in &super::super::spawns::roll_spots(&map.loot_spots, &map.loot_groups, &["extraction"], seed) {
            let items = match plan_spot(&d, s, seed, &mut uids) {
                SpotPlan::Nothing => continue,
                SpotPlan::Ground { items } => items,
                SpotPlan::Container { source, .. } => roll_source(&d, &source, seed, &s.id, 0.0, &mut uids),
            };
            let danger = s.place.as_deref().and_then(|p| d.loot_place(p)).map_or(2, |p| p.danger);
            for t in items.iter().filter_map(|i| d.item_tier(i)) {
                *by.entry((danger, t)).or_default() += 1;
                n += (t >= Rarity::Epic) as u32;
            }
        }
        top.push(n);
    }
    top.sort_unstable();
    let mean = top.iter().sum::<u32>() as f32 / raids as f32;
    println!(
        "epic and legendary a raid: {mean:.1}, lowest {}, tenth {}, ninth tenth {}, most {}",
        top[0], top[15], top[135], top[149]
    );
    for k in 1..=4u8 {
        let all: u32 = Rarity::ALL.iter().map(|r| by.get(&(k, *r)).copied().unwrap_or(0)).sum();
        let line = Rarity::ALL.map(|r| {
            let n = by.get(&(k, r)).copied().unwrap_or(0) as f32;
            format!("{r:?} {:.1} ({:.1} %)", n / raids as f32, n * 100.0 / all.max(1) as f32)
        });
        println!("danger {k}: {}", line.join(", "));
    }
    assert!((3.0..14.0).contains(&mean), "{mean}");
    assert!(top[149] > top[75] + 2, "a lucky raid holds more: no cap");
}
