use super::super::gear::{gun_view, loadout_of, read_loose};
use super::super::raid::{InvOp, Place, Port, Refusal, Rules};
use super::*;
use crate::loot::boxes::ItemType;
use crate::loot::{LootItem, Rolled};
use crate::weapon::{WeaponSlot, loose_reload};

fn rules(d: &GameData) -> Rules<'_> {
    Rules { data: d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: true }
}

fn rounds(uids: &mut UidGen, class: WeaponClass, n: u16) -> Item {
    Item { uid: uids.fresh(), kind: ItemKind::Rounds { class, ammo: AmmoChoice::STANDARD }, count: n }
}

/// The battle royale's drop (DESIGN_DELTAS 98): the pistol holds one magazine's worth in its own magazine, the rest of
/// its magazines come as loose rounds of its calibre in the bay; no magazine items, nothing in the pouches.
#[test]
fn the_drop_carries_loose_rounds_and_a_full_gun() {
    let d = GameData::embedded();
    let wren = crate::weapon::WeaponLoadout::resolve(&d, "fp57_wren", &[AmmoChoice::STANDARD; 3], &[]).unwrap();
    let cap = wren.mag_capacity;
    let mut l = crate::player::Loadout::default_for(&d, crate::data::Mode::Br);
    l.weapon = wren;
    l.primary2 = None;
    l.sidearm = None;
    let inv = RaidInv::from_loadout(&l, &rules(&d), &mut UidGen(1), (1, 2));
    assert!(inv.loose_rounds);
    // Worn: in the PRIMARY port, or the SIDEARM's on a frame that holds pistols there.
    let port = Port::GUNS.into_iter().find(|p| inv.port(*p).is_some()).expect("the pistol is worn");
    let Some(ItemKind::Gun { mag: Some(m), .. }) = inv.port(port).map(|i| &i.kind) else {
        panic!("the pistol, with its own magazine")
    };
    assert_eq!((m.part.as_str(), m.rounds), (d.weapon("fp57_wren").unwrap().mag_default.as_str(), cap));
    assert!(inv.pouches.iter().all(Option::is_none), "no pouches");
    assert!(inv.items().iter().all(|(_, i)| !matches!(i.kind, ItemKind::Mag(_))), "no magazine items");
    assert_eq!(
        count_rounds(&inv, WeaponClass::Pistol, AmmoChoice::STANDARD),
        2 * cap as u32,
        "two more magazines' worth"
    );
    // The weapon sees the gun's own magazine (loaded) and the loose rounds.
    let v = gun_view(&inv, port, &d).unwrap();
    assert!(v.loadout.loose_rounds);
    assert_eq!((v.rounds.clone(), v.loaded, v.loadout.mag_capacity), (vec![cap, 2 * cap], 0, cap));
    let (lo, map) = loadout_of(&inv, &l, &d);
    assert!(map.armed && lo.weapon.loose_rounds && lo.weapon.mags.len() == 2);
}

/// The reload's rounds come out of the inventory: the weapon tops the magazine up from the loose slot
/// ([`loose_reload`]), and [`read_loose`] writes the magazine back into the gun and takes what the reload used from the
/// stacks (the smallest first), never rounds picked up since the view; with none left there is nothing to take.
#[test]
fn a_reload_takes_its_rounds_from_the_inventory() {
    let d = GameData::embedded();
    let r = rules(&d);
    let mut uids = UidGen(1);
    let mut inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let gun = Item::new(
        uids.fresh(),
        ItemKind::Gun { weapon: "ar7_mako".into(), parts: default_parts(&d, "ar7_mako"), mag: None },
    );
    let mut rng = crate::rng::SplitMix::new(3);
    let mut gun = gun;
    loosen(&mut gun, &d, (0.5, 0.5), &mut rng);
    inv.stow(gun, &r, &mut uids).unwrap();
    inv.stow(rounds(&mut uids, WeaponClass::AssaultRifle, 12), &r, &mut uids).unwrap();
    inv.stow(rounds(&mut uids, WeaponClass::Pistol, 30), &r, &mut uids).unwrap();
    let mut extra = rounds(&mut uids, WeaponClass::AssaultRifle, 5);
    // Kept apart from the first stack (a full grid would merge them): straight into the link pocket.
    extra.uid = uids.fresh();
    inv.link.add(extra, &d.inventory, &d).unwrap();
    assert!(matches!(inv.port(Port::Primary).map(|i| &i.kind), Some(ItemKind::Gun { mag: Some(_), .. })));
    let mut v = gun_view(&inv, Port::Primary, &d).unwrap();
    let cap = v.loadout.mag_capacity;
    let half = (cap as f32 * 0.5).round() as u16;
    assert_eq!(v.rounds, vec![half, 17], "the gun half full (a looted one); its calibre's loose rounds only");
    // Fire 10, reload: 10 + (cap - half)... no: the magazine takes what it lacks, up to the 17 there are.
    let mut w = v.rounds.clone();
    w[0] -= 10;
    let moved = loose_reload(&mut w, 0, 1, cap);
    assert_eq!(moved, (cap - (half - 10)).min(17));
    assert!(read_loose(&mut inv, Port::Primary, &mut v, &w, &d));
    assert_eq!(count_rounds(&inv, WeaponClass::AssaultRifle, AmmoChoice::STANDARD), 17 - moved as u32);
    assert_eq!(count_rounds(&inv, WeaponClass::Pistol, AmmoChoice::STANDARD), 30, "another calibre stays");
    let Some(ItemKind::Gun { mag: Some(m), .. }) = inv.port(Port::Primary).map(|i| &i.kind) else { panic!() };
    assert_eq!(m.rounds, w[0], "the magazine's rounds are the gun's");
    // The same state again takes nothing more; rounds picked up meanwhile stay.
    inv.stow(rounds(&mut uids, WeaponClass::AssaultRifle, 9), &r, &mut uids).unwrap();
    assert!(!read_loose(&mut inv, Port::Primary, &mut v, &w, &d));
    assert_eq!(count_rounds(&inv, WeaponClass::AssaultRifle, AmmoChoice::STANDARD), 17 - moved as u32 + 9);
    // The fresh view sees them: the weapon learns of the pick-up.
    assert_eq!(gun_view(&inv, Port::Primary, &d).unwrap().rounds[1], (17 - moved + 9));
    // No rounds of the calibre: no reload.
    let mut none = vec![0, 0];
    assert_eq!(loose_reload(&mut none, 0, 1, cap), 0);
}

/// Without magazines, the inventory refuses what magazines did: nothing goes in a pouch, rounds do not load or unload a
/// magazine, and a magazine does not fit a gun. A gun moved into a port keeps its own magazine.
#[test]
fn no_magazines_no_pouches_no_loading() {
    let d = GameData::embedded();
    let r = rules(&d);
    let mut uids = UidGen(1);
    let mut inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let mut gun = Item::new(
        uids.fresh(),
        ItemKind::Gun { weapon: "fp57_wren".into(), parts: default_parts(&d, "fp57_wren"), mag: None },
    );
    loosen(&mut gun, &d, (1.0, 1.0), &mut crate::rng::SplitMix::new(1));
    let gun_uid = gun.uid;
    inv.stow(gun, &r, &mut uids).unwrap();
    let port = Port::GUNS.into_iter().find(|p| inv.port(*p).is_some()).expect("the pistol is worn");
    let Some(ItemKind::Gun { mag: Some(m), .. }) = inv.port(port).map(|i| &i.kind) else {
        panic!("the gun keeps its magazine in the port")
    };
    assert_eq!(m.rounds, crate::inventory::raid::mag_capacity(&d, &m.part), "fill 1: full");
    assert!(inv.pouches.iter().all(Option::is_none) && inv.loaded == [None; 3]);
    let shells = rounds(&mut uids, WeaponClass::Shotgun, 6);
    let su = shells.uid;
    inv.stow(shells, &r, &mut uids).unwrap();
    assert!(inv.pouches.iter().all(Option::is_none), "even shells stay out of the pouches");
    let to_pouch = inv.apply(InvOp::Move { uid: su, to: Place::Pouch(0) }, &r, &mut uids, None);
    assert_eq!(to_pouch, Err(Refusal::WrongPlace));
    let mag = Item::new(
        uids.fresh(),
        ItemKind::Mag(MagState { part: "wren_mag_20".into(), ammo: AmmoChoice::STANDARD, rounds: 0 }),
    );
    let mu = mag.uid;
    inv.bay.add(mag, &d.inventory, &d).unwrap();
    let pr = rounds(&mut uids, WeaponClass::Pistol, 10);
    let pu = pr.uid;
    inv.bay.add(pr, &d.inventory, &d).unwrap();
    assert_eq!(inv.apply(InvOp::Load { rounds: pu, mag: mu }, &r, &mut uids, None), Err(Refusal::WrongPlace));
    assert_eq!(inv.apply(InvOp::Unload { mag: mu }, &r, &mut uids, None), Err(Refusal::WrongPlace));
    assert_eq!(inv.apply(InvOp::Fit { part: mu, gun: gun_uid }, &r, &mut uids, None), Err(Refusal::WrongPlace));
    // Out of the port and back: the magazine stays in the gun.
    let out = inv.apply(InvOp::Drop { uid: gun_uid }, &r, &mut uids, None).unwrap();
    assert!(matches!(&out.dropped[0].kind, ItemKind::Gun { mag: Some(_), .. }), "it leaves with its rounds");
    inv.stow(out.dropped[0].clone(), &r, &mut uids).unwrap();
    assert!(matches!(inv.port(port).map(|i| &i.kind), Some(ItemKind::Gun { mag: Some(_), .. })));
    // Magazines as before when the mode has them.
    let mut mags = RaidInv::new(&d.inventory, (1, 2));
    let r2 = Rules { loose: false, ..r };
    let ar = rounds(&mut uids, WeaponClass::Shotgun, 6);
    mags.stow(ar, &r2, &mut uids).unwrap();
    assert!(mags.pouches[0].is_some(), "shells in a pouch with magazines");
    let _ = WeaponSlot::Primary;
}

/// The loot swap (DESIGN_DELTAS 98): the battle royale's boxes roll no magazines (their tickets' Magazine weight went to
/// Ammo; the rarity and ticket system is as it was), every other box still can, and [`loosen`] turns any magazine
/// into loose rounds of its calibre and gives a looted gun its own part-filled magazine.
#[test]
fn the_battle_royale_loot_has_no_magazines() {
    let d = GameData::embedded();
    let br: Vec<&String> = d.boxes.boxes.keys().filter(|k| k.starts_with("br_")).collect();
    assert!(br.len() >= 6, "{br:?}");
    for t in d.boxes.tickets.iter().filter(|(k, _)| k.starts_with("br_")).map(|(_, t)| t) {
        assert!(!t.types.contains_key(&ItemType::Magazine), "a br_ ticket weighs no magazines");
    }
    let mut ammo_rolls = 0;
    for id in &br {
        for i in 0..300 {
            for p in d.boxes.roll(id, 77, &format!("{id}_{i}"), 0.0) {
                assert_ne!(p.kind, ItemType::Magazine, "{id}: a magazine");
                if let LootItem::Part(part) = &p.rolled.item {
                    assert!(d.attachment(part).is_some_and(|a| a.cat != crate::data::AttachmentCategory::Mag), "{id}");
                }
                ammo_rolls += usize::from(p.kind == ItemType::Ammo);
            }
        }
    }
    assert!(ammo_rolls > 500, "rounds instead: {ammo_rolls}");
    let mags_elsewhere = (0..300)
        .any(|i| d.boxes.roll("weapon_case", 77, &format!("w{i}"), 0.0).iter().any(|p| p.kind == ItemType::Magazine));
    assert!(mags_elsewhere, "extraction's boxes keep magazines");
    // Any magazine that still turns up becomes loose rounds; a gun comes part-filled; twice changes nothing.
    let rolled = [
        Rolled { item: LootItem::Part("mag_30".into()), count: 1 },
        Rolled { item: LootItem::Weapon("ar7_mako".into()), count: 1 },
        Rolled { item: LootItem::Ammo(WeaponClass::Pistol, crate::data::AmmoKind::Standard, 1), count: 20 },
    ];
    let mut uids = UidGen(1);
    let mut rng = crate::rng::SplitMix::new(9);
    let mut items = super::super::world::items_of(&rolled, &d, &mut uids, &mut rng);
    let mag_rounds = match &items[0].kind {
        ItemKind::Mag(m) => m.rounds,
        k => panic!("{k:?}"),
    };
    let fill = (0.4, 0.7);
    loosen_all(items.iter_mut(), &d, fill, 5);
    assert_eq!(
        (&items[0].kind, items[0].count),
        (&ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: AmmoChoice::STANDARD }, mag_rounds.max(1))
    );
    let ItemKind::Gun { mag: Some(m), .. } = &items[1].kind else { panic!("a gun with rounds in it") };
    let cap = crate::inventory::raid::mag_capacity(&d, &m.part) as f32;
    assert_eq!(m.part, d.weapon("ar7_mako").unwrap().mag_default);
    assert!(m.rounds as f32 >= (cap * fill.0).floor() && m.rounds as f32 <= (cap * fill.1).ceil(), "{}", m.rounds);
    assert!(m.rounds > 0);
    assert_eq!(items[2].count, 20, "rounds stay rounds");
    let again = items.clone();
    loosen_all(items.iter_mut(), &d, fill, 99);
    assert_eq!(items, again, "loosening twice changes nothing");
}

/// The empty magazine takes up whatever rounds the gun can load; a part-full one waits for its own ammo.
#[test]
fn an_empty_magazine_takes_up_another_ammo() {
    let d = GameData::embedded();
    let r = rules(&d);
    let mut uids = UidGen(1);
    let mut inv = RaidInv { loose_rounds: true, ..RaidInv::new(&d.inventory, (1, 2)) };
    let ap = AmmoChoice { kind: crate::data::AmmoKind::ArmorPiercing, tier: 1 };
    assert!(d.ammo.resolve(WeaponClass::AssaultRifle, ap).is_some(), "the rifle loads AP");
    let own = MagState { part: "mag_30".into(), ammo: AmmoChoice::STANDARD, rounds: 4 };
    let gun = ItemKind::Gun { weapon: "ar7_mako".into(), parts: default_parts(&d, "ar7_mako"), mag: Some(own) };
    inv.stow(Item::new(uids.fresh(), gun), &r, &mut uids).unwrap();
    let aps =
        Item { uid: uids.fresh(), kind: ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: ap }, count: 40 };
    inv.stow(aps, &r, &mut uids).unwrap();
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!(v.rounds, vec![4, 0], "standard in the magazine: the AP waits");
    if let Some(Item { kind: ItemKind::Gun { mag: Some(m), .. }, .. }) = inv.ports[Port::Primary.index()].as_mut() {
        m.rounds = 0;
    }
    let v = gun_view(&inv, Port::Primary, &d).unwrap();
    assert_eq!(v.rounds, vec![0, 40], "empty: it takes up the AP");
    assert_eq!(v.loadout.mags[0].choice, ap, "and fires it");
}
