use super::*;
use crate::inventory::raid::Rules;
use crate::throwable::ThrowKind;

fn setup() -> (GameData, RaidInv, UidGen) {
    let d = GameData::embedded();
    let inv = RaidInv::new(&d.inventory, (1, 2));
    (d, inv, UidGen(500))
}

fn rules(d: &GameData) -> Rules<'_> {
    Rules { data: d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false }
}

fn gun(d: &GameData, uids: &mut UidGen, weapon: &str) -> Item {
    Item::new(uids.fresh(), ItemKind::Gun { weapon: weapon.into(), parts: default_parts(d, weapon), mag: None })
}

fn mag(d: &GameData, uids: &mut UidGen, part: &str, rounds: u16) -> Item {
    let _ = d;
    Item::new(uids.fresh(), ItemKind::Mag(MagState { part: part.into(), ammo: AmmoChoice::STANDARD, rounds }))
}

/// The pouches are the reload wheel's slots: a gun's slot is a pouch holding one of its magazines (not loaded in
/// another gun), any other pouch an empty slot; the loaded slot is its magazine's.
#[test]
fn each_gun_sees_the_pouches_that_hold_its_magazines() {
    let (d, mut inv, mut u) = setup();
    let r = rules(&d);
    let (mako, wren) = (gun(&d, &mut u, "ar7_mako"), gun(&d, &mut u, "fp57_wren"));
    inv.stow(mako, &r, &mut u).unwrap();
    inv.stow(wren, &r, &mut u).unwrap();
    let (m30, w20) = (mag(&d, &mut u, "mag_30", 21), mag(&d, &mut u, "wren_mag_20", 9));
    inv.stow(m30, &r, &mut u).unwrap();
    inv.stow(w20, &r, &mut u).unwrap();
    inv.loaded = [Some(0), None, Some(1)];
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!((v.rounds.clone(), v.loaded, v.pouch.clone()), (vec![21, 0], 0, vec![Some(0), None]));
    assert_eq!(v.loadout.mags.len(), 2, "a slot per pouch");
    let s = gun_view(&inv, Port::Sidearm, &d).unwrap();
    assert_eq!((s.rounds.clone(), s.loaded), (vec![0, 9], 1));
    assert!(gun_view(&inv, Port::Primary2, &d).is_none());
    // a gun with no magazine has an empty slot loaded
    inv.loaded[0] = None;
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!((v.loaded, v.rounds[v.loaded as usize]), (1, 0));
    // a magazine loaded in one gun is not the other's (two Makos)
    let other = gun(&d, &mut u, "ar7_mako");
    inv.stow(other, &r, &mut u).unwrap();
    inv.loaded = [Some(0), None, Some(1)];
    let p2 = gun_view(&inv, Port::Primary2, &d).unwrap();
    assert_eq!(p2.pouch, vec![None, None], "pouch 1's magazine is in the PRIMARY");
}

/// The life's loadout: the guns from the ports, the halo from the cores, the heal ring from the MED sockets, the
/// throwables from the THROW sockets; with no PRIMARY the first worn gun is the loadout's PRIMARY.
#[test]
fn the_loadout_follows_the_inventory() {
    let (d, mut inv, mut u) = setup();
    let r = rules(&d);
    let base = Loadout::default_for(&d, crate::data::Mode::Range);
    let wren = gun(&d, &mut u, "fp57_wren");
    inv.stow(wren, &r, &mut u).unwrap();
    let w20 = mag(&d, &mut u, "wren_mag_20", 20);
    inv.stow(w20, &r, &mut u).unwrap();
    inv.loaded[2] = Some(0);
    inv.cores = crate::zone::ZoneTable { head: 3, torso: 8, arms: 0, legs: 4 };
    let heal = Item { uid: u.fresh(), kind: ItemKind::Heal("trauma_kit".into()), count: 1 };
    let gauze = Item { uid: u.fresh(), kind: ItemKind::Heal("gauze".into()), count: 3 };
    inv.med = vec![None, Some(heal)];
    inv.stow(gauze, &r, &mut u).unwrap();
    let smoke = Item { uid: u.fresh(), kind: ItemKind::Throw(ThrowKind::Smoke), count: 2 };
    inv.stow(smoke, &r, &mut u).unwrap();
    let (l, map) = loadout_of(&inv, &base, &d);
    assert_eq!(l.weapon.spec(&d).id, "fp57_wren", "the SIDEARM is the PRIMARY with no main gun");
    assert_eq!((l.sidearm.as_ref(), map.slot_of), (None, [None, None, Some(WeaponSlot::Primary)]));
    assert!(map.armed);
    assert_eq!(l.halo.tiers, crate::zone::ZoneTable { head: 2, torso: 4, arms: 0, legs: 4 });
    assert_eq!(l.halo.cores, inv.cores);
    assert_eq!(l.weight, d.armor.weight_class(10));
    let kit: Vec<(String, u8)> = l.kit.iter().map(|k| (d.items.items[k.item as usize].id.clone(), k.count)).collect();
    assert_eq!(kit, [("gauze".to_string(), 3), ("trauma_kit".to_string(), 1)], "heal-ring order = socket order");
    assert_eq!(map.kit_socket, [0, 1]);
    assert_eq!((l.throws.smoke, l.throws.knife), (2, base.throws.knife), "the knives stay the KNIFE's");
    // a main gun goes in: it is the PRIMARY, the pistol the SIDEARM again
    let mako = gun(&d, &mut u, "ar7_mako");
    inv.stow(mako, &r, &mut u).unwrap();
    let (l, map) = loadout_of(&inv, &base, &d);
    assert_eq!(l.weapon.spec(&d).id, "ar7_mako");
    assert_eq!(l.sidearm.as_ref().map(|s| s.spec(&d).id.as_str()), Some("fp57_wren"));
    assert_eq!(map.port_of(WeaponSlot::Sidearm), Some(Port::Sidearm));
    // the backpack in the port is the one others see on their back
    assert_eq!(l.pack, crate::player::NO_PACK);
    let b = d.inventory.bags[0].clone();
    let id = b.id.clone();
    let kind = ItemKind::Bag { id: b.id, grid: Grid::new(b.grid.0, b.grid.1) };
    inv.ports[Port::Bag.index()] = Some(Item::new(u.fresh(), kind));
    assert_eq!(loadout_of(&inv, &base, &d).0.pack, id);
    // no gun at all: unarmed
    let mut empty = RaidInv::new(&d.inventory, (1, 2));
    empty.cores = inv.cores;
    assert!(!loadout_of(&empty, &base, &d).1.armed);
    // in a raid only the sockets limit the halo (the loadout caps are the deathmatch modes'): T4 on every part
    inv.cores = d.armor.sockets;
    let (l, _) = loadout_of(&inv, &base, &d);
    assert_eq!(l.halo.tiers, crate::zone::ZoneTable::splat(4));
    assert_eq!(l.weight, crate::data::WeightClass::Heavy);
    assert!(!crate::gear::HaloChoice::new(inv.cores).within_caps(d.armor.loadout_tier_caps, &d.armor));
}

/// The weapon's rounds and loaded slot go back into the magazine items; heals and throwables used come off their
/// stacks.
#[test]
fn rounds_heals_and_throws_come_back_to_the_items() {
    let (d, mut inv, mut u) = setup();
    let r = rules(&d);
    let mako = gun(&d, &mut u, "ar7_mako");
    inv.stow(mako, &r, &mut u).unwrap();
    let (a, b) = (mag(&d, &mut u, "mag_30", 30), mag(&d, &mut u, "mag_30", 12));
    inv.stow(a, &r, &mut u).unwrap();
    inv.stow(b, &r, &mut u).unwrap();
    inv.loaded[0] = Some(0);
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    // seven shots from slot 0, then a reload to slot 1
    assert!(read_rounds(&mut inv, Port::Primary, &v, &[23, 12], 1));
    let rounds: Vec<u16> = inv
        .pouches
        .iter()
        .map(|s| match s.as_ref().map(|i| &i.kind) {
            Some(ItemKind::Mag(m)) => m.rounds,
            _ => 99,
        })
        .collect();
    assert_eq!(rounds, [23, 12]);
    assert_eq!(inv.loaded[0], Some(1));
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert!(!read_rounds(&mut inv, Port::Primary, &v, &[23, 12], 1));
    // a magazine a move took out of its pouch since keeps its rounds (another one in that pouch gets none of them)
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    let other = mag(&d, &mut u, "mag_30", 5);
    let other_uid = other.uid;
    let old = inv.pouches[0].replace(other).unwrap();
    assert!(!read_rounds(&mut inv, Port::Primary, &v, &[1, 12], 0), "pouch 1 holds another magazine now");
    assert_eq!(
        inv.pouches[0].as_ref().map(|i| (i.uid, &i.kind)),
        Some((other_uid, &ItemKind::Mag(MagState { part: "mag_30".into(), ammo: AmmoChoice::STANDARD, rounds: 5 })))
    );
    assert_eq!(inv.loaded[0], Some(1), "the loaded magazine stays");
    inv.pouches[0] = Some(old);
    // heals and throwables
    let heal = Item { uid: u.fresh(), kind: ItemKind::Heal("gauze".into()), count: 2 };
    inv.stow(heal, &r, &mut u).unwrap();
    let base = Loadout::default_for(&d, crate::data::Mode::Range);
    let (_, map) = loadout_of(&inv, &base, &d);
    assert!(use_heal(&mut inv, &map, 0, 1));
    assert_eq!(inv.med[0].as_ref().map(|i| i.count), Some(1));
    assert!(use_heal(&mut inv, &map, 0, 1));
    assert!(inv.med[0].is_none(), "the last one used: the socket is empty");
    let smoke = Item { uid: u.fresh(), kind: ItemKind::Throw(ThrowKind::Smoke), count: 2 };
    inv.stow(smoke, &r, &mut u).unwrap();
    assert!(use_throw(&mut inv, ThrowKind::Smoke, 1));
    assert_eq!(throws_of(&inv, 0).smoke, 1);
    assert!(!use_throw(&mut inv, ThrowKind::Gas, 1));
}
