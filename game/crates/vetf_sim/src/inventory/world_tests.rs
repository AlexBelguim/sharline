use super::*;
use crate::data::AmmoKind;

fn spot(id: &str, table: &str, tier: &str, container: Option<&str>) -> LootSpot {
    LootSpot {
        id: id.into(),
        position: [0.0, 0.0, 0.0],
        loot_table: table.into(),
        tier: Some(tier.into()),
        spawn_chance: 1.0,
        max_count: 3,
        container_id: container.map(String::from),
        mode: "all".into(),
        locked: false,
    }
}

/// Rolled items (INVENTORY.md section 9): guns on their default parts with no magazine, magazines part-filled within
/// `mag_fill`, rounds in stacks, keys left to the key pick-ups.
#[test]
fn rolls_become_items() {
    let d = GameData::embedded();
    let mut uids = UidGen::default();
    let mut rng = SplitMix::new(7);
    let rolled = vec![
        Rolled { item: LootItem::Weapon("hx9_hornet".into()), count: 1 },
        Rolled { item: LootItem::Part("mag_30".into()), count: 1 },
        Rolled { item: LootItem::Part("grip_t2".into()), count: 1 },
        Rolled { item: LootItem::Ammo(WeaponClass::AssaultRifle, AmmoKind::Standard, 1), count: 130 },
        Rolled { item: LootItem::Key("key_storage_r1e10".into()), count: 1 },
        Rolled { item: LootItem::Rig("rig_sling".into()), count: 1 },
        Rolled { item: LootItem::Bag("bag_daypack".into()), count: 1 },
    ];
    let items = items_of(&rolled, &d, &mut uids, &mut rng);
    let kinds: Vec<Category> = items.iter().map(Item::category).collect();
    use Category::*;
    assert_eq!(kinds, [Guns, Mags, Parts, Rounds, Rounds, Rounds, Gear, Gear], "no key; 130 rounds in 3 stacks");
    assert!(matches!(&items[0].kind, ItemKind::Gun { mag: None, parts, .. } if !parts.is_empty()));
    let ItemKind::Mag(m) = &items[1].kind else { panic!() };
    let (lo, hi) = d.inventory.mag_fill;
    assert!((30.0 * lo).floor() as u16 <= m.rounds && m.rounds <= (30.0 * hi).ceil() as u16, "{}", m.rounds);
    let counts: Vec<u16> = items[3..6].iter().map(|i| i.count).collect();
    assert_eq!(counts, [60, 60, 10]);
    assert!(matches!(&items[7].kind, ItemKind::Bag { grid, .. } if grid.is_empty() && (grid.w, grid.h) == (5, 4)));
}

/// A loot spot (section 9): the same raid seed and spot roll the same; a spot with a container id fills its container's
/// grid; one without lies on the ground, at most `max_count` stacks; a spawn chance of 0 holds nothing.
#[test]
fn loot_spots_roll_containers_and_ground_loot_the_same_every_time() {
    let d = GameData::embedded();
    let boxed = spot("br_007", "plant_tools", "L3", Some("br_crate_007"));
    let roll = |s: &LootSpot, seed| roll_spot(&d, s, seed, &mut UidGen::default());
    assert_eq!(roll(&boxed, 11), roll(&boxed, 11), "deterministic");
    let SpotLoot::Container { name, grid, tier } = roll(&boxed, 11) else { panic!() };
    assert_eq!((name.as_str(), tier), ("SUPPLY CRATE", Tier::L3));
    assert!(!grid.items.is_empty() && grid.w >= 5);
    let ground = spot("g_1", "plant_common", "L4", None);
    for seed in 0..20 {
        match roll(&ground, seed) {
            SpotLoot::Ground { items, .. } => assert!(!items.is_empty() && items.len() <= 3),
            other => panic!("{other:?}"),
        }
    }
    let never = LootSpot { spawn_chance: 0.0, ..ground.clone() };
    assert_eq!(roll(&never, 3), SpotLoot::Nothing);
    let unknown = LootSpot { loot_table: "no_such_table".into(), ..ground };
    assert_eq!(roll(&unknown, 3), SpotLoot::Nothing);
}

/// Every table every tier can roll fits its container: a container's grid grows rather than lose a roll.
#[test]
fn every_table_packs_into_a_container() {
    let d = GameData::embedded();
    for t in &d.loot.tables {
        for tier in ["L1", "L2", "L3", "L4"] {
            for seed in 0..12 {
                let s = spot(&format!("{}_{seed}", t.id), &t.id, tier, Some("ammo_box_01"));
                let SpotLoot::Container { grid, .. } = roll_spot(&d, &s, seed, &mut UidGen::default()) else {
                    panic!("{}", t.id)
                };
                let mut rng = d.loot.table(&t.id).map(|_| LootFile::spot_rng(seed, &s.id)).unwrap();
                let rolled = d.loot.roll(t, Tier::parse(tier).unwrap(), &mut rng);
                let want: u32 = items_of(&rolled, &d, &mut UidGen::default(), &mut SplitMix::new(0))
                    .iter()
                    .map(|i| i.count as u32)
                    .sum();
                let got: u32 = grid.items.iter().map(|p| p.item.count as u32).sum();
                assert_eq!(got, want, "{} {tier} {seed}: nothing lost (stacks may merge)", t.id);
            }
        }
    }
}

/// Searching (section 9): items show one by one in reading order, each after `search_s` + `search_per_cell_s` a cell;
/// per player; SCRAP CLAW pries faster.
#[test]
fn searching_reveals_items_in_reading_order_per_player() {
    let d = GameData::embedded();
    let inv = &d.inventory;
    let mut uids = UidGen::default();
    let mut grid = Grid::new(6, 3);
    let gauze = Item::new(uids.fresh(), ItemKind::Heal("gauze".into()));
    let gun = Item::new(
        uids.fresh(),
        ItemKind::Gun { weapon: "ar7_mako".into(), parts: default_parts(&d, "ar7_mako"), mag: None },
    );
    let (g, m) = (gauze.uid, gun.uid);
    grid.place(gun, 0, 1, false, inv, &d).unwrap();
    grid.place(gauze, 5, 0, false, inv, &d).unwrap();
    let mut c = Container::new(1, "TEST", ContainerLook::Crate, Vec3::ZERO, 0.0, grid);
    let standard = d.frame("standard");
    let mut s = Search::default();
    let t_gauze = search_time(&c.grid.find(g).unwrap().item, inv, &d, standard);
    assert!((t_gauze - (inv.timing.search_s + inv.timing.search_per_cell_s)).abs() < 1e-5);
    assert_eq!(c.step_search(1, &mut s, t_gauze * 0.5, inv, &d, standard), None);
    assert_eq!(s.item, Some(g), "the top row first, though it is to the right");
    assert_eq!(c.step_search(1, &mut s, t_gauze * 0.6, inv, &d, standard), Some(g));
    assert_eq!(c.seen(1), [g]);
    assert!(c.seen(2).is_empty(), "per player");
    let mut found = None;
    for _ in 0..100 {
        found = found.or(c.step_search(1, &mut s, 0.05, inv, &d, standard));
    }
    assert_eq!(found, Some(m));
    assert!(c.searched(1) && !c.searched(2));
    // SCRAP CLAW: faster
    let claw = d.frame("scrap_claw");
    assert!(
        search_time(&c.grid.find(m).unwrap().item, inv, &d, claw)
            < search_time(&c.grid.find(m).unwrap().item, inv, &d, standard)
    );
    // taking an item forgets it
    c.grid.take(g);
    c.forget_gone();
    assert_eq!(c.seen(1), [m]);
}

#[test]
fn packing_grows_rows_and_spread_rings_the_spot() {
    let d = GameData::embedded();
    let mut uids = UidGen::default();
    let guns: Vec<Item> = (0..3)
        .map(|_| Item::new(uids.fresh(), ItemKind::Gun { weapon: "ar7_mako".into(), parts: vec![], mag: None }))
        .collect();
    let g = pack((3, 2), guns, &d);
    assert_eq!(g.items.len(), 3, "nothing lost");
    assert!(g.w >= 2 && g.h > 2, "it grew: {} × {}", g.w, g.h);
    let pts = spread(Vec3::new(1.0, 2.0, 3.0), 5, 0.6);
    assert_eq!(pts[0], Vec3::new(1.0, 2.0, 3.0));
    assert!(pts.iter().all(|p| p.y == 2.0 && (*p - pts[0]).length() <= 0.61));
    for (i, a) in pts.iter().enumerate() {
        for b in &pts[i + 1..] {
            assert!((*a - *b).length() > 0.05);
        }
    }
    let s = spot("x", "plant_common", "L1", None);
    assert!(spot_in_play(&s, &["extraction"]));
    let br = LootSpot { mode: "br".into(), ..s };
    assert!(spot_in_play(&br, &["br"]) && !spot_in_play(&br, &["extraction"]));
}

/// The extraction map's loot spots all roll (Landfall Valley's containers and any ground loot).
#[test]
fn the_extraction_maps_spots_roll() {
    let d = GameData::embedded();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let Ok(map) = crate::maps::extraction::load(&root) else { return };
    let mut uids = UidGen::default();
    let mut filled = 0;
    for s in &map.placements.loot_spots {
        if let SpotLoot::Container { grid, .. } = roll_spot(&d, s, 1, &mut uids) {
            filled += usize::from(!grid.items.is_empty());
        }
    }
    assert!(filled > 20, "{filled}");
}
