use super::*;
use crate::GameData;
use crate::build_mode::Placements;
use std::path::{Path, PathBuf};

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// Every placements document under `game/assets/maps` (RON, or JSON with loot spots), with its path.
fn placements() -> Vec<(PathBuf, Placements)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("placements")) {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(&assets().join("maps"), &mut files);
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let doc = match f.extension().and_then(|e| e.to_str()) {
            Some("ron") => Placements::load(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display())),
            Some("json") => {
                let text = std::fs::read_to_string(&f).unwrap();
                if !text.contains("\"loot_spots\"") {
                    continue;
                }
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", f.display()))
            }
            _ => continue,
        };
        out.push((f, doc));
    }
    out
}

#[test]
fn tiers_parse_as_the_spots_name_them() {
    assert_eq!(Tier::parse("L1"), Some(Tier::L1));
    assert_eq!(Tier::parse(" l4 "), Some(Tier::L4));
    assert_eq!(Tier::parse("L5"), None);
    assert!(Tier::L1 < Tier::L2 && Tier::L3 < Tier::L4);
    assert_eq!(Tier::L3.index(), 2);
}

/// The acceptance check: every loot table a map's placements name is in `loot.ron`, and rolling it at that spot's tier
/// (many raids over) gives only real items of the game, never one above the spot's tier, and never nothing.
#[test]
fn every_table_a_placement_names_exists_and_rolls_only_real_items() {
    let d = GameData::embedded();
    let docs = placements();
    let spots: Vec<(String, &LootSpot)> =
        docs.iter().flat_map(|(f, p)| p.loot_spots.iter().map(move |s| (f.display().to_string(), s))).collect();
    assert!(spots.len() >= 60, "the extraction map's spots (plant, container park, storage): {}", spots.len());
    for (file, spot) in &spots {
        let table = d
            .loot
            .table(&spot.loot_table)
            .unwrap_or_else(|| panic!("{file}: {} names table {} that loot.ron lacks", spot.id, spot.loot_table));
        let tier = Tier::of_spot(spot);
        assert!(spot.tier.as_deref().is_none_or(|t| Tier::parse(t).is_some()), "{}: tier {:?}", spot.id, spot.tier);
        for seed in 0..64u64 {
            let rolled = d.loot.roll(table, tier, &mut LootFile::spot_rng(seed, &spot.id));
            assert!(!rolled.is_empty(), "{}: an {tier:?} roll of {} found nothing", spot.id, table.id);
            for r in &rolled {
                assert_eq!(d.loot.problem_with(&r.item, &d), None, "{}: {:?}", spot.id, r.item);
                assert!(r.count >= 1);
                let entry = table.entries.iter().find(|e| e.item == r.item);
                assert!(
                    entry.is_none_or(|e| e.tier <= tier) || table.always.contains(&r.item),
                    "{}: {:?} is above the spot's {tier:?}",
                    spot.id,
                    r.item
                );
            }
        }
    }
    // Every table the shipped data defines is named by some spot (no dead tables), except the open map's `ground_*`
    // and `crate_*` tables, which the battle royale's own loot points name.
    for t in d.loot.tables.iter().filter(|t| !t.id.starts_with("ground_") && !t.id.starts_with("crate_")) {
        assert!(spots.iter().any(|(_, s)| s.loot_table == t.id), "table {} is named by no spot", t.id);
    }
}

/// A roll is a pure function of the raid's seed and the spot: the same on every machine, different from raid to raid;
/// its size follows the tier's `rolls`, and the stack sizes stay in their ranges.
#[test]
fn rolls_are_deterministic_and_follow_the_tier() {
    let d = GameData::embedded();
    let table = d.loot.table("storage_locked").unwrap();
    let a = d.loot.roll(table, Tier::L4, &mut LootFile::spot_rng(7, "storage_loot_R1E10"));
    let b = d.loot.roll(table, Tier::L4, &mut LootFile::spot_rng(7, "storage_loot_R1E10"));
    assert_eq!(a, b);
    let different =
        (8..40u64).any(|seed| d.loot.roll(table, Tier::L4, &mut LootFile::spot_rng(seed, "storage_loot_R1E10")) != a);
    assert!(different, "another raid rolls something else");
    for seed in 0..200u64 {
        for tier in Tier::ALL {
            let rolled = d.loot.roll(table, tier, &mut LootFile::spot_rng(seed, "x"));
            let (lo, hi) = d.loot.rolls.get(tier);
            let pool = table.entries.iter().any(|e| e.tier <= tier);
            if pool {
                assert!((lo as usize..=hi as usize).contains(&rolled.len()), "{tier:?}: {}", rolled.len());
            }
            for r in rolled {
                let e = table.entries.iter().find(|e| e.item == r.item).unwrap();
                assert!(e.tier <= tier && (e.count.0..=e.count.1).contains(&r.count));
            }
        }
    }
    // An L1 roll of a table with nothing below L2 holds only its `always` items (here: nothing at all).
    let empty = d.loot.roll(table, Tier::L1, &mut LootFile::spot_rng(1, "x"));
    assert!(empty.is_empty(), "{empty:?}");
}

/// Data checks: a missing item, a hidden gun, an unknown key or a table that holds nothing is refused.
#[test]
fn the_data_refuses_items_the_game_does_not_have() {
    let d = GameData::embedded();
    assert!(d.loot.validate(&d).is_ok());
    let entry = |item| LootEntry { item, tier: Tier::L1, weight: 1, count: (1, 1) };
    for bad in [
        LootItem::Heal("bandage".into()),
        LootItem::Weapon("sk9_skink".into()),
        LootItem::Armor("arm_none".into()),
        LootItem::Part("optic_x99".into()),
        LootItem::Ammo(WeaponClass::AssaultRifle, AmmoKind::Slug, 1),
        LootItem::Ammo(WeaponClass::AssaultRifle, AmmoKind::Shrapnel, 1),
        LootItem::Key("key_nowhere".into()),
    ] {
        let mut loot = d.loot.clone();
        loot.tables[0].entries.push(entry(bad.clone()));
        assert!(loot.validate(&d).is_err(), "{bad:?} must be refused");
    }
    let mut loot = d.loot.clone();
    loot.tables.push(LootTable { id: "empty".into(), entries: vec![], always: vec![] });
    assert!(loot.validate(&d).is_err());
    let mut loot = d.loot.clone();
    loot.keys.push(loot.keys[0].clone());
    assert!(loot.validate(&d).is_err(), "a key twice");
}

/// The storage office's key cabinet and floor safe hold the four locked units' keys every raid, and nothing else on
/// the map holds a key.
#[test]
fn the_storage_office_holds_the_four_unit_keys() {
    let d = GameData::embedded();
    let (_, p) = placements().into_iter().find(|(f, _)| f.ends_with("extraction/placements.ron")).unwrap();
    for seed in [0, 1, 99, 12345] {
        let keys = d.loot.keys_in(&p.loot_spots, seed);
        let mut ids: Vec<&str> = keys.iter().map(|(k, _)| d.loot.key(*k).unwrap().id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["key_storage_h1_lock", "key_storage_r1e10", "key_storage_r3e05", "key_storage_r4w18"]);
        for (k, spot) in keys {
            let s = &p.loot_spots[spot];
            let want = if d.loot.key(k).unwrap().id == "key_storage_h1_lock" { "storage_safe" } else { "storage_keys" };
            assert_eq!(s.loot_table, want, "{}", s.id);
        }
    }
    // Every key's door is one of the four locked units, and each locked unit's loot spot has a key.
    for k in &d.loot.keys {
        let unit = k.door.strip_prefix("storage_").unwrap();
        assert!(
            p.loot_spots.iter().any(|s| s.id == format!("storage_loot_{unit}") && s.locked),
            "{}: no locked spot for {unit}",
            k.id
        );
    }
}
