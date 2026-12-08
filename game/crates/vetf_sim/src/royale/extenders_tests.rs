use super::*;
use crate::GameData;
use crate::royale::RoyaleFile;

/// The shipped odds: each box type's chance and the 6 : 3 : 1 pick hold over many spots; a box type with no chance
/// (the MEDICAL BOX) never holds one; the same match and spot always roll the same; another match rolls afresh.
#[test]
fn the_odds_are_the_files() {
    let f = RoyaleFile::embedded();
    let x = &f.extenders;
    f.validate_with(&GameData::embedded()).expect("every pick is a MAG EXTENDER");
    let n = 20_000;
    for (kind, chance) in &x.chance {
        let hits = (0..n).filter(|i| x.roll(7, &format!("spot_{i}"), kind).is_some()).count();
        let share = hits as f32 / n as f32;
        assert!((share - chance).abs() < 0.015, "{kind}: {share} for {chance}");
    }
    assert!((0..n).all(|i| x.roll(7, &format!("spot_{i}"), "br_medical").is_none()), "no chance, none");
    assert!(x.roll(7, "spot_1", "no_such_box").is_none());
    // Which one: 60 % Uncommon, 30 % Rare, 10 % Epic (the HIGH-TIER CASE rolls the most).
    let mut tiers = std::collections::BTreeMap::<&str, u32>::new();
    for i in 0..n {
        if let Some(p) = x.roll(11, &format!("case_{i}"), "br_cache") {
            *tiers.entry(p).or_default() += 1;
        }
    }
    let all: u32 = tiers.values().sum();
    for (id, want) in [("mag_ext_1", 0.6), ("mag_ext_2", 0.3), ("mag_ext_3", 0.1)] {
        let got = tiers.get(id).copied().unwrap_or(0) as f32 / all as f32;
        assert!((got - want).abs() < 0.02, "{id}: {got} for {want}");
    }
    assert_eq!(x.roll(3, "spot_42", "br_cache"), x.roll(3, "spot_42", "br_cache"), "the same match, the same roll");
    let differs = (0..200).any(|i| x.roll(3, &format!("s{i}"), "br_cache") != x.roll(4, &format!("s{i}"), "br_cache"));
    assert!(differs, "a new match rolls afresh");
    // On Landfall Valley's spots this is about 33 over the whole map.
    let expected: f32 =
        crate::royale::loot::SpotsFile::parse(include_str!("../../../../assets/data/br_landfall_loot.ron"))
            .unwrap()
            .spots
            .iter()
            .map(|s| x.chance.get(&s.kind).copied().unwrap_or(0.0))
            .sum();
    assert!((25.0..45.0).contains(&expected), "{expected} extenders a map");
}

/// The checks: chances within 0-1, some weight when any chance is set, every pick a MAG EXTENDER; omitted, none.
#[test]
fn bad_extender_data_is_refused() {
    let d = GameData::embedded();
    let ok = RoyaleFile::embedded().extenders;
    let mut bad = ok.clone();
    bad.chance.insert("br_supply".into(), 1.5);
    assert!(bad.validate().is_err());
    let mut bad = ok.clone();
    bad.pick.iter_mut().for_each(|p| p.1 = 0);
    assert!(bad.validate().is_err());
    let mut bad = ok.clone();
    bad.pick.push(("optic_holo".into(), 1));
    assert!(bad.validate_with(&d).is_err(), "a pick that is no extender");
    let none = ExtenderDrops::default();
    assert!(none.validate().is_ok() && none.roll(1, "a", "br_cache").is_none());
}
