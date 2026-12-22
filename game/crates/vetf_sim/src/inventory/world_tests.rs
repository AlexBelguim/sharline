use super::*;
use crate::data::AmmoKind;

fn spot(id: &str, table: &str, tier: &str, container: Option<&str>) -> LootSpot {
    LootSpot {
        tier: Some(tier.into()),
        max_count: 3,
        container_id: container.map(String::from),
        ..LootSpot::new(id, [0.0, 0.0, 0.0], table)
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

/// Opens a planned container (rolls it) and gives its grid.
fn opened(d: &GameData, plan: SpotPlan, seed: u64, key: &str) -> Grid {
    let SpotPlan::Container { name, grid, source, .. } = plan else { panic!("{plan:?}") };
    let mut c = Container::new(1, name, ContainerLook::Crate, Vec3::ZERO, 0.0, Grid::new(grid.0, grid.1));
    c.pending = Some((source, key.into()));
    assert!(c.grid.items.is_empty(), "nothing until it is opened");
    c.open_roll(d, seed, 0.0, &mut UidGen::default());
    assert!(c.pending.is_none());
    let again = c.grid.clone();
    c.open_roll(d, seed, 0.0, &mut UidGen::default());
    assert_eq!(c.grid, again, "rolled once");
    again
}

/// A loot spot (section 9): a tier table with a container id plans a container (rolled when opened, the same for the
/// same seed); without one, loose items now (at most `max_count` stacks); a spawn chance of 0 or an unknown table
/// holds nothing.
#[test]
fn loot_spots_plan_containers_and_ground_loot() {
    let d = GameData::embedded();
    let boxed = spot("br_007", "plant_tools", "L3", Some("br_crate_007"));
    let plan = |s: &LootSpot, seed| plan_spot(&d, s, seed, &mut UidGen::default());
    let SpotPlan::Container { name, tier, prop, .. } = plan(&boxed, 11) else { panic!() };
    assert_eq!((name.as_str(), tier, prop.as_deref()), ("SUPPLY CRATE", Some(Tier::L3), Some("metal_crate")));
    let a = opened(&d, plan(&boxed, 11), 11, "br_007");
    assert_eq!(a, opened(&d, plan(&boxed, 11), 11, "br_007"), "deterministic");
    assert!(!a.items.is_empty());
    let ground = spot("g_1", "plant_common", "L4", None);
    for seed in 0..20 {
        match plan(&ground, seed) {
            SpotPlan::Ground { items } => assert!(!items.is_empty() && items.len() <= 3),
            other => panic!("{other:?}"),
        }
    }
    let never = LootSpot { spawn_chance: 0.0, ..ground.clone() };
    assert_eq!(plan(&never, 3), SpotPlan::Nothing);
    let unknown = LootSpot { loot_table: "no_such_table".into(), ..ground };
    assert_eq!(plan(&unknown, 3), SpotPlan::Nothing);
}

/// Rarity boxes (DIRECTION_LOG 40): a spot naming a Container box type plans that box (its name, grid and prop); a
/// Ground box rolls loose items now; both from the match seed.
#[test]
fn loot_spots_naming_a_box_type_use_the_rarity_engine() {
    let d = GameData::embedded();
    let plan = |s: &LootSpot, seed| plan_spot(&d, s, seed, &mut UidGen::default());
    let case = spot("br_case_1", "weapon_case", "L1", None);
    let SpotPlan::Container { name, grid, prop, source, .. } = plan(&case, 4) else { panic!() };
    assert_eq!((name.as_str(), grid, prop.as_deref()), ("WEAPON CASE", (6, 3), Some("weapon_case")));
    assert_eq!(source, LootSource::Box { kind: "weapon_case".into() });
    let g = opened(&d, plan(&case, 4), 4, "br_case_1");
    let (_, hi) = d.boxes.boxes["weapon_case"].pulls;
    assert!(!g.items.is_empty() && g.items.len() <= hi as usize, "{} items (stacks may merge)", g.items.len());
    let floor = spot("br_floor_1", "ground", "L1", None);
    let SpotPlan::Ground { items } = plan(&floor, 4) else { panic!() };
    assert!((1..=2).contains(&items.len()));
    assert_eq!(plan(&floor, 4), plan(&floor, 4));
}

/// Every table every tier can roll fits its container: a container's grid grows rather than lose a roll.
#[test]
fn every_table_packs_into_a_container() {
    let d = GameData::embedded();
    for t in &d.loot.tables {
        for tier in ["L1", "L2", "L3", "L4"] {
            for seed in 0..12 {
                let id = format!("{}_{seed}", t.id);
                let s = spot(&id, &t.id, tier, Some("ammo_box_01"));
                let plan = plan_spot(&d, &s, seed, &mut UidGen::default());
                let grid = opened(&d, plan, seed, &id);
                let mut rng = LootFile::spot_rng(seed, &s.id);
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
    let mut filled = 0;
    for s in &map.placements.loot_spots {
        let plan = plan_spot(&d, s, 1, &mut UidGen::default());
        if matches!(plan, SpotPlan::Container { .. }) {
            filled += usize::from(!opened(&d, plan, 1, &s.id).items.is_empty());
        }
    }
    assert!(filled > 20, "{filled}");
}

/// Harbour Front's ship materials: they lie loose in raids only, in stacks no bigger than a stack, and the beam coils
/// are in Berth 0 alone.
#[test]
fn harbour_fronts_materials_lie_in_raids_only() {
    let d = GameData::embedded();
    let text = include_str!("../../../../assets/maps/harbour_front/loot.ron");
    let map = crate::build_mode::Placements::from_ron(text).unwrap();
    let mut uids = UidGen::default();
    let (mut coils, mut most) = (0, 0);
    let spots: Vec<_> = map.loot_spots.iter().filter(|s| s.loot_table.starts_with("salvage_")).collect();
    assert!(spots.len() >= 20, "{}", spots.len());
    for s in spots {
        assert!(!spot_in_play(s, &["br"]) && !spot_in_play(s, &[]) && spot_in_play(s, &["extraction"]), "{}", s.id);
        for seed in 0..60 {
            let items = match plan_spot(&d, s, seed, &mut uids) {
                SpotPlan::Ground { items } => items,
                SpotPlan::Nothing if s.spawn_chance < 1.0 => continue,
                _ => panic!("{} is no loose loot", s.id),
            };
            most = most.max(items.len());
            assert!(!items.is_empty(), "{}", s.id);
            for i in items {
                let ItemKind::Material(id) = &i.kind else { panic!("{}: {:?}", s.id, i.kind) };
                assert!(i.count <= i.stack_max(&d.inventory), "{id} x{}", i.count);
                if id == "beam_coil" {
                    assert!(s.id.starts_with("hf_mat_zero"), "a beam coil at {}", s.id);
                    coils += 1;
                }
            }
        }
    }
    assert!(coils > 0);
    assert_eq!(most, 2, "a place holds one or two stacks");
}

/// The link pocket a new player has takes scrap and a machine part; a control core and a beam coil need a backpack.
#[test]
fn the_rare_materials_do_not_fit_the_first_pocket() {
    let d = GameData::embedded();
    let inv = &d.inventory;
    let (w, h) = inv.link_levels[0].pocket;
    let fits = |id: &str| {
        let item = Item::new(1, ItemKind::Material(id.into()));
        Grid::new(w, h).add(item, inv, &d).is_ok()
    };
    assert!(fits("scrap") && fits("machine_part"));
    assert!(!fits("control_core") && !fits("beam_coil"));
}
