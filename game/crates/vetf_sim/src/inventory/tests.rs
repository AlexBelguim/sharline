use super::*;

fn setup() -> (GameData, InventoryFile) {
    let d = GameData::embedded();
    let inv = d.inventory.clone();
    (d, inv)
}

fn rounds(uid: Uid, count: u16) -> Item {
    Item { uid, kind: ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: AmmoChoice::STANDARD }, count }
}

fn mako(uid: Uid, d: &GameData) -> Item {
    Item::new(uid, ItemKind::Gun { weapon: "ar7_mako".into(), parts: default_parts(d, "ar7_mako"), mag: None })
}

#[test]
fn the_shipped_inventory_data_is_valid() {
    let (d, inv) = setup();
    inv.validate(&d).unwrap();
    assert_eq!(inv.guns["ar7_mako"], (5, 2));
}

/// Sizes (INVENTORY.md section 6): a gun grows with a suppressor (long) and a tall magazine (high); parts take their
/// category's size unless they have their own; rotation swaps them.
#[test]
fn guns_grow_with_suppressors_and_tall_magazines() {
    let (d, inv) = setup();
    let mut gun = mako(1, &d);
    assert_eq!(gun.size(&inv, &d), (5, 2));
    let ItemKind::Gun { parts, mag, .. } = &mut gun.kind else { unreachable!() };
    parts.push("supp_556".into());
    *mag = Some(full_mag(&d, "mag_drum60", AmmoChoice::STANDARD));
    assert_eq!(gun.size(&inv, &d), (6, 3), "+1 long, +1 high");
    assert_eq!(Item::new(2, ItemKind::Part("optic_sniper".into())).size(&inv, &d), (3, 1), "its own size");
    assert_eq!(Item::new(3, ItemKind::Part("optic_holo".into())).size(&inv, &d), (1, 1), "the optics' size");
    assert_eq!(Item::new(4, ItemKind::Part("stock_tube_t1".into())).size(&inv, &d), (2, 1));
    assert_eq!(Item::new(5, ItemKind::Mag(full_mag(&d, "mag_30", AmmoChoice::STANDARD))).size(&inv, &d), (1, 2));
    assert_eq!(turned((5, 2), true), (2, 5));
    assert_eq!(full_mag(&d, "mag_30", AmmoChoice::STANDARD).rounds, 30, "a full magazine");
}

/// Grids: items never overlap or leave the grid; the first free spot goes row by row and turns an item that only
/// fits turned; taking frees the cells.
#[test]
fn grids_place_without_overlap_and_find_the_first_free_spot() {
    let (d, inv) = setup();
    let mut g = Grid::new(6, 3);
    assert!(g.place(mako(1, &d), 0, 0, false, &inv, &d).is_ok());
    assert!(g.place(rounds(2, 10), 4, 1, false, &inv, &d).is_err(), "inside the gun");
    assert!(g.place(rounds(2, 10), 5, 0, false, &inv, &d).is_ok());
    assert!(g.place(mako(3, &d), 2, 2, false, &inv, &d).is_err(), "out of the grid");
    assert_eq!(g.first_fit((1, 1), &inv, &d), Some((5, 1, false)));
    assert_eq!(g.first_fit((2, 1), &inv, &d), Some((0, 2, false)));
    assert_eq!(g.first_fit((1, 6), &inv, &d), Some((0, 2, true)), "a 1 × 6 lies down in the free row");
    assert_eq!(g.first_fit((1, 7), &inv, &d), None);
    // only turned: a 3-wide, 1-high part in a 1-wide column
    let mut col = Grid::new(1, 4);
    assert_eq!(col.first_fit((3, 1), &inv, &d), Some((0, 0, true)));
    assert!(col.add(Item::new(9, ItemKind::Part("optic_sniper".into())), &inv, &d).is_ok());
    assert!(col.find(9).unwrap().rotated);
    assert_eq!(g.at(3, 1, &inv, &d).map(|p| p.item.uid), Some(1));
    assert!(g.take(1).is_some());
    assert!(g.at(3, 1, &inv, &d).is_none());
    assert_eq!(g.used_cells(&inv, &d), 1);
    // the same uid twice never goes in
    assert!(g.place(rounds(2, 1), 0, 0, false, &inv, &d).is_err());
}

/// Stacks: rounds of the same class, type and tier merge up to the stack (the rest stays in hand); another tier
/// does not merge; a split takes some off as a new item.
#[test]
fn stacks_merge_up_to_their_maximum_and_split() {
    let (d, inv) = setup();
    let max = inv.rounds_stack[&WeaponClass::AssaultRifle];
    let mut g = Grid::new(4, 1);
    g.place(rounds(1, max - 10), 0, 0, false, &inv, &d).unwrap();
    let left = g.merge(1, rounds(2, 25), &inv).unwrap();
    assert_eq!((g.find(1).unwrap().item.count, left.count), (max, 15), "full, 15 left in hand");
    let ap = Item {
        uid: 3,
        kind: ItemKind::Rounds {
            class: WeaponClass::AssaultRifle,
            ammo: AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 1 },
        },
        count: 5,
    };
    assert!(!g.find(1).unwrap().item.stacks_with(&ap, &inv), "another ammo type");
    assert!(g.merge(1, ap.clone(), &inv).is_some());
    // add: into the stacks it joins, then a free spot
    g.add(left, &inv, &d).unwrap();
    assert_eq!(g.items.len(), 2, "a new stack of 15");
    g.add(rounds(4, 5), &inv, &d).unwrap();
    assert_eq!(g.items.len(), 2, "it joined the stack of 15");
    let part = g.split(1, 20, 50).unwrap();
    assert_eq!((part.count, part.uid, g.find(1).unwrap().item.count), (20, 50, max - 20));
    assert!(g.split(1, 0, 51).is_none() && g.split(1, max, 52).is_none(), "nothing, or the whole stack");
    // guns and magazines never stack
    assert_eq!(mako(5, &d).stack_max(&inv), 1);
}

/// TIDY: stacks merge and everything packs from the top left by category; it never loses an item.
#[test]
fn tidy_packs_by_category_and_never_loses_anything() {
    let (d, inv) = setup();
    let mut g = Grid::new(10, 6);
    g.place(rounds(1, 20), 9, 5, false, &inv, &d).unwrap();
    g.place(rounds(2, 20), 0, 5, false, &inv, &d).unwrap();
    g.place(mako(3, &d), 4, 3, false, &inv, &d).unwrap();
    g.place(Item::new(4, ItemKind::Heal("gauze".into())), 0, 0, false, &inv, &d).unwrap();
    let before = g.used_cells(&inv, &d);
    assert!(g.tidy(&inv, &d));
    assert_eq!(g.find(3).map(|p| (p.x, p.y)), Some((0, 0)), "the gun first, top left");
    assert_eq!(g.items.iter().filter(|p| p.item.category() == Category::Rounds).count(), 1, "the two stacks merged");
    assert_eq!(g.items.iter().find(|p| p.item.category() == Category::Rounds).unwrap().item.count, 40);
    assert!(g.used_cells(&inv, &d) < before);
    // a grid that cannot be packed in that order stays as it was
    let mut tight = Grid::new(3, 2);
    tight.place(Item::new(1, ItemKind::Part("optic_sniper".into())), 0, 0, false, &inv, &d).unwrap();
    tight.place(Item::new(2, ItemKind::Heal("trauma_kit".into())), 0, 1, false, &inv, &d).unwrap();
    tight.place(Item::new(3, ItemKind::Heal("gauze".into())), 2, 1, false, &inv, &d).unwrap();
    let was = tight.clone();
    let _ = tight.tidy(&inv, &d);
    assert_eq!(tight.items.len(), was.items.len());
}

/// Grants: the starter stash's stackables come in full stacks, guns on their default parts with no magazine,
/// magazines full; it all fits the starting stash.
#[test]
fn the_starter_stash_fits_and_stacks() {
    let (d, inv) = setup();
    let mut uids = UidGen::default();
    let items = inv.starter_items(&d, &mut uids);
    let ar: Vec<u16> = items
        .iter()
        .filter(|i| matches!(i.kind, ItemKind::Rounds { class: WeaponClass::AssaultRifle, .. }))
        .map(|i| i.count)
        .collect();
    assert_eq!(ar, [60, 60, 60], "180 rifle rounds in three stacks of 60");
    let gauze: Vec<u16> = items.iter().filter(|i| i.kind == ItemKind::Heal("gauze".into())).map(|i| i.count).collect();
    assert_eq!(gauze, [4, 4]);
    let guns = items.iter().filter(|i| i.category() == Category::Guns).count();
    assert_eq!(guns, 4);
    assert!(items.iter().any(
        |i| matches!(&i.kind, ItemKind::Gun { mag: None, parts, .. } if parts.contains(&"optic_holo".to_string()))
    ));
    let mut ids: Vec<Uid> = items.iter().map(|i| i.uid).collect();
    ids.dedup();
    assert_eq!(ids.len(), items.len(), "every item its own id");
    let mut stash = Grid::new(inv.stash.cols, inv.stash.rows);
    for i in items {
        stash.add(i, &inv, &d).unwrap();
    }
    assert!(stash.used_cells(&inv, &d) < inv.stash.cols as u32 * inv.stash.rows as u32 / 2);
}

/// The link pocket grows with extracts and takes small things only; the stash grows to its maximum; a loot spot's
/// container takes its type's grid.
#[test]
fn link_levels_stash_growth_and_container_grids() {
    let (d, inv) = setup();
    assert_eq!(inv.link_pocket(0, 0), (1, 2));
    assert_eq!(inv.link_pocket(4, 0), (1, 2));
    assert_eq!(inv.link_pocket(5, 0), (2, 2));
    assert_eq!(inv.link_pocket(1000, 0), (3, 3));
    assert_eq!(inv.link_pocket(0, 1), (2, 2), "a scrap robot's pocket is one size bigger");
    assert_eq!(inv.link_pocket(1000, 1), (3, 3), "never past the top level");
    assert_eq!(inv.stash_rows(0), inv.stash.rows);
    assert_eq!(inv.stash_rows(inv.stash.extracts_per_level), inv.stash.rows + inv.stash.rows_per_level);
    assert_eq!(inv.stash_rows(100_000), inv.stash.max_rows);
    assert!(!mako(1, &d).fits_link() && rounds(2, 5).fits_link());
    assert!(Item { uid: 3, kind: ItemKind::Core, count: 4 }.fits_link(), "cores are small");
    assert_eq!(inv.container_grid("weapon_case_03"), inv.containers["weapon_case"].grid);
    assert_eq!(inv.container_grid("something_else"), inv.container.grid);
    // the longest key wins: a first-aid cabinet is a first-aid box, not a cabinet; an ammo box not a loot box
    assert_eq!(inv.container_spec("plant_first_aid_cabinet_00").name, "FIRST AID CABINET");
    assert_eq!(inv.container_spec("fill_ammo_box_3").name, "AMMO BOX");
    assert_eq!(inv.container_spec("br_crate_017").name, "SUPPLY CRATE");
    // a backpack with something in it never goes inside another container
    let mut uids = UidGen::default();
    let mut bag =
        inv.grant_items(&Grant { item: ItemDef::Bag("bag_satchel".into()), count: 1 }, &d, &mut uids).remove(0);
    assert!(!bag.is_full_container());
    let ItemKind::Bag { grid, .. } = &mut bag.kind else { unreachable!() };
    assert_eq!((grid.w, grid.h), (4, 3));
    grid.add(rounds(99, 3), &inv, &d).unwrap();
    assert!(bag.is_full_container());
}

#[test]
fn items_round_trip_through_ron() {
    let (d, inv) = setup();
    let mut g = Grid::new(10, 8);
    let mut uids = UidGen::default();
    for i in inv.starter_items(&d, &mut uids).into_iter().take(12) {
        g.add(i, &inv, &d).unwrap();
    }
    let text = ron::to_string(&g).unwrap();
    let back: Grid = ron::from_str(&text).unwrap();
    assert_eq!(back, g);
}
