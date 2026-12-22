use super::*;
use std::collections::BTreeMap;

fn spot(id: &str, table: &str) -> LootSpot {
    LootSpot::new(id, [0.0, 0.0, 0.0], table)
}

fn chosen(id: &str, choices: &[(&str, f64)]) -> LootSpot {
    LootSpot { choices: choices.iter().map(|(k, w)| (k.to_string(), *w)).collect(), ..spot(id, "") }
}

fn grouped(id: &str, group: &str, chance: f64) -> LootSpot {
    LootSpot {
        group: Some(group.into()),
        spawn_chance: chance,
        ..chosen(id, &[("locker", 3.0), ("filing_cabinet", 2.0)])
    }
}

/// A seed always lays the same spots with the same picks; other seeds differ.
#[test]
fn the_roll_is_the_same_for_a_seed() {
    let spots: Vec<LootSpot> = (0..12)
        .map(|i| LootSpot { spawn_chance: 0.5, ..chosen(&format!("s{i}"), &[("a", 1.0), ("b", 1.0), (NONE, 1.0)]) })
        .chain((0..6).map(|i| grouped(&format!("g{i}"), "g", 1.0)))
        .collect();
    let groups = [LootGroup { id: "g".into(), min: 2, max: 4 }];
    let a = roll_spots(&spots, &groups, &[], 77);
    assert_eq!(a, roll_spots(&spots, &groups, &[], 77));
    let differs = (0..20).any(|seed| roll_spots(&spots, &groups, &[], seed) != a);
    assert!(differs, "the seed changes the roll");
    for s in &a {
        assert_eq!(s.spawn_chance, 1.0);
        assert!(s.choices.is_empty() && !s.loot_table.is_empty() && s.loot_table != NONE);
    }
}

/// A group always lays between its min and max spots (never more than it has in play), and its spots never roll
/// "none".
#[test]
fn a_group_lays_its_count() {
    let mut spots: Vec<LootSpot> = (0..5).map(|i| grouped(&format!("m{i}"), "mezz", 0.5 + i as f64 * 0.1)).collect();
    spots.push(LootSpot {
        choices: BTreeMap::from([("locker".into(), 1.0), (NONE.into(), 50.0)]),
        ..grouped("m_none", "mezz", 1.0)
    });
    spots.push(LootSpot { mode: "br".into(), ..grouped("m_br", "mezz", 1.0) });
    let groups = [LootGroup { id: "mezz".into(), min: 2, max: 3 }, LootGroup { id: "big".into(), min: 4, max: 9 }];
    spots.extend((0..3).map(|i| grouped(&format!("b{i}"), "big", 1.0)));
    let mut counts = BTreeMap::new();
    for seed in 0..2000 {
        let laid = roll_spots(&spots, &groups, &["extraction"], seed);
        let mezz = laid.iter().filter(|s| s.group.as_deref() == Some("mezz")).count();
        let big = laid.iter().filter(|s| s.group.as_deref() == Some("big")).count();
        assert!((2..=3).contains(&mezz), "seed {seed}: {mezz}");
        assert_eq!(big, 3, "a group lays at most the spots it has");
        assert!(laid.iter().all(|s| s.id != "m_br"), "a spot of a mode not in play is not a member");
        *counts.entry(mezz).or_insert(0) += 1;
    }
    assert!(counts.len() == 2, "both counts come up: {counts:?}");
}

/// The odds hold: a spot's chance, the choices' weights (with "none"), and a group's pick weighted by chance.
#[test]
fn the_odds_hold() {
    let n = 20_000;
    let reefer = LootSpot {
        spawn_chance: 0.66,
        ..chosen("hy_yard_reefer", &[("reefer_locker", 4.0), ("stores_drum", 2.0), (NONE, 1.0)])
    };
    let heavy = grouped("heavy", "pair", 0.9);
    let light = grouped("light", "pair", 0.1);
    let groups = [LootGroup { id: "pair".into(), min: 1, max: 1 }];
    let spots = [reefer, heavy, light];
    let (mut there, mut locker, mut drum, mut heavy_n) = (0, 0, 0, 0);
    for seed in 0..n {
        for s in roll_spots(&spots, &groups, &[], seed) {
            match s.id.as_str() {
                "hy_yard_reefer" => {
                    there += 1;
                    locker += (s.loot_table == "reefer_locker") as u32;
                    drum += (s.loot_table == "stores_drum") as u32;
                }
                "heavy" => heavy_n += 1,
                _ => {}
            }
        }
    }
    let close = |got: f64, want: f64| (got - want).abs() < 0.015;
    // there at 0.66, then 4 : 2 : 1 with nothing
    assert!(close(locker as f64 / n as f64, 0.66 * 4.0 / 7.0), "{locker}");
    assert!(close(drum as f64 / n as f64, 0.66 * 2.0 / 7.0), "{drum}");
    assert!(close(there as f64 / n as f64, 0.66 * 6.0 / 7.0), "{there}");
    assert!(close(heavy_n as f64 / n as f64, 0.9), "{heavy_n}");
}

/// A spot with none of the new fields rolls as it always did: there at its chance, its own table.
#[test]
fn an_old_spot_rolls_as_before() {
    let old = LootSpot { spawn_chance: 0.4, ..spot("old_1", "residential_common") };
    for seed in 0..300 {
        let laid = roll_spots(std::slice::from_ref(&old), &[], &[], seed);
        let mut chance = LootFile::spot_rng(seed ^ 0xC4A2CE, &old.id);
        let was = (chance.next_f32() as f64) < old.spawn_chance;
        assert_eq!(laid.len(), was as usize, "seed {seed}");
        if let Some(s) = laid.first() {
            assert_eq!(s.loot_table, "residential_common");
        }
    }
    // a spot with no table and no choices is nothing
    assert!(roll_spots(&[spot("blank", "")], &[], &[], 1).is_empty());
}

/// The placements file keeps loading: an old spot, and the new fields written as LOOT_SPAWNS.md shows them (whole
/// numbers for weights and yaws too).
#[test]
fn the_ron_reads_old_and_new_spots() {
    let text = r#"(
        schema: 1,
        map_id: "harbour_yard",
        loot_spots: [
            (id: "a", position: [1, 2, 3], loot_table: "crate"),
            (id: "b", position: [28.9, 4.7, 3.3], yaw_deg: 90, loot_table: "",
             choices: {"locker": 3, "filing_cabinet": 2.5}, group: "g", part_empty_chance: 0.4),
            (id: "c", position: [40.0, 7.9, 1.2], loot_table: "shelf", count: (1, 2), spread_m: 0.2),
        ],
        loot_groups: [(id: "g", min: 2, max: 3)],
    )"#;
    let p = crate::build_mode::Placements::from_ron(text).unwrap();
    assert_eq!(p.loot_spots[0], LootSpot { position: [1.0, 2.0, 3.0], ..spot("a", "crate") });
    assert_eq!(p.loot_spots[1].yaw_deg, Some(90.0));
    assert_eq!(p.loot_spots[1].choices["filing_cabinet"], 2.5);
    assert_eq!(p.loot_spots[2].count, Some((1, 2)));
    assert_eq!(p.loot_groups[0].max, 3);
    // what it writes reads back the same, and an old spot writes none of the new fields
    let back = crate::build_mode::Placements::from_ron(&p.to_ron().unwrap()).unwrap();
    assert_eq!(back, p);
    let one = ron::to_string(&p.loot_spots[0]).unwrap();
    assert!(!one.contains("choices") && !one.contains("yaw_deg"), "{one}");
    // a spot naming a group the file does not have, or odds out of range, does not load
    let bad_group = text.replace("group: \"g\"", "group: \"nope\"");
    assert!(crate::build_mode::Placements::from_ron(&bad_group).is_err());
    let bad_odds = text.replace("part_empty_chance: 0.4", "part_empty_chance: 1.4");
    assert!(crate::build_mode::Placements::from_ron(&bad_odds).is_err());
}

/// With the loot scanner every container stands in every match, in play as often as it used to be there; loose loot
/// is there only when it is in play.
#[test]
fn with_the_scanner_the_furniture_always_stands() {
    let spots = vec![
        LootSpot { spawn_chance: 0.6, ..chosen("desk", &[("locker", 1.0), ("filing_cabinet", 1.0), (NONE, 2.0)]) },
        grouped("g0", "g", 1.0),
        grouped("g1", "g", 1.0),
        grouped("g2", "g", 1.0),
        LootSpot { spawn_chance: 0.5, ..spot("loose", "shelf") },
        LootSpot { mode: "br".into(), ..spot("br", "locker") },
    ];
    let groups = [LootGroup { id: "g".into(), min: 1, max: 1 }];
    let is_container = |s: &LootSpot| s.loot_table != "shelf";
    let n = 20_000;
    let (mut desk, mut loose, mut lockers) = (0, 0, [0, 0]);
    for seed in 0..n {
        let laid = roll_standing(&spots, &groups, &["extraction"], seed, is_container);
        let old: Vec<String> =
            roll_spots(&spots, &groups, &["extraction"], seed).into_iter().map(|s| s.id).collect();
        let live: Vec<String> = laid.iter().filter(|(_, on)| *on).map(|(s, _)| s.id.clone()).collect();
        assert_eq!(live, old, "seed {seed}: in play is what used to be there");
        for id in ["desk", "g0", "g1", "g2"] {
            assert!(laid.iter().any(|(s, _)| s.id == id), "seed {seed}: {id} stands");
        }
        assert!(laid.iter().all(|(s, on)| s.id != "br" && (*on || s.id != "loose") && s.loot_table != NONE));
        let (d, on) = laid.iter().find(|(s, _)| s.id == "desk").unwrap();
        desk += *on as u64;
        lockers[*on as usize] += (d.loot_table == "locker") as u64;
        loose += live.iter().any(|i| i == "loose") as u64;
    }
    let share = |k: u64, of: u64| k as f64 / of as f64;
    assert!((share(desk, n) - 0.3).abs() < 0.02, "0.6 of the matches, half of them not \"none\"");
    assert!((share(loose, n) - 0.5).abs() < 0.02);
    // What stands there says nothing about whether it is in play.
    let (off, on) = (share(lockers[0], n - desk), share(lockers[1], desk));
    assert!((off - 0.5).abs() < 0.03 && (on - 0.5).abs() < 0.03, "lockers: {off} out of play, {on} in play");
}
