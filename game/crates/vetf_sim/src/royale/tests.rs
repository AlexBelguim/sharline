use super::*;
use crate::GameData;
use crate::data::Mode;

/// `battle_royale.ron` loads and checks out against the game's data; broken numbers are refused.
#[test]
fn battle_royale_ron_loads_and_validates() {
    let f = RoyaleFile::embedded();
    f.validate_with(&GameData::embedded()).expect("the start pistol is a sidearm");
    assert!(f.pick_s > 5.0 && (8.0..=12.0).contains(&f.drop.fall_s), "a short pick, about 10 s in the pod");
    assert!(f.circle.bypass_shield, "decided and documented: the circle skips the shield");
    let first = f.circle.phases[0].damage_per_s;
    let last = f.circle.phases.last().unwrap().damage_per_s;
    assert!(first >= 5.0 && last >= first * 4.0, "heavy from the start, growing: {first} to {last}");
    let normal = f.circle.total_s(CircleSpeed::Normal) + f.pick_s + f.drop.total_s();
    assert!((13.0 * 60.0..=17.0 * 60.0).contains(&normal), "about fifteen minutes: {normal} s");
    assert!(f.circle.total_s(CircleSpeed::Fast) < f.circle.total_s(CircleSpeed::Normal));
    assert!(f.circle.total_s(CircleSpeed::Slow) > f.circle.total_s(CircleSpeed::Normal));
    assert_eq!(f.circle.label(CircleSpeed::Fast), "FAST");
    let bad = |edit: &dyn Fn(&mut RoyaleFile)| {
        let mut g = f.clone();
        edit(&mut g);
        g.validate().is_err()
    };
    assert!(bad(&|g| g.pick_s = 0.0));
    assert!(bad(&|g| g.circle.phases.clear()));
    assert!(bad(&|g| g.circle.phases[1].radius_m = 900.0), "a circle bigger than the one before");
    assert!(bad(&|g| g.circle.phases[2].damage_per_s = 1.0), "less damage later");
    assert!(bad(&|g| g.circle.speeds.retain(|s| s.speed != CircleSpeed::Fast)));
    assert!(bad(&|g| g.drop.fall_s = 500.0), "a pod that cannot brake");
    assert!(bad(&|g| g.landing.max_slope_deg = 80.0));
    assert!(bad(&|g| g.lobby.default_bots = g.lobby.max_bots + 1));
    let mut g = f.clone();
    g.start.sidearm = "ar7_mako".into();
    assert!(g.validate_with(&GameData::embedded()).is_err(), "a rifle is no start pistol");
}

/// The mode is registered in the game's rules: a lobby, kills that count, no teams, no loadout points, its own seats,
/// rules, slots, kit and minimap profile.
#[test]
fn the_mode_has_its_rules() {
    let d = GameData::embedded();
    assert!(Mode::ALL.contains(&Mode::Br));
    assert!(Mode::Br.has_lobby() && Mode::Br.is_royale() && Mode::Br.scores_kills());
    assert!(!Mode::Br.has_teams() && !Mode::Br.is_deathmatch());
    assert!(!Mode::Range.has_lobby() && !Mode::Tdm.is_royale());
    assert_eq!(crate::gear::gear_budget(&d, Mode::Br), None, "no points: a frame and a pistol");
    let rules = d.rules.deathmatch(Mode::Br);
    assert!(rules.max_players >= 16, "a battle royale seats more than a deathmatch: {}", rules.max_players);
    assert_eq!(rules.kill_refill_mags, 0, "ammo comes from loot");
    assert_eq!(d.rules.throw_kit(Mode::Br), crate::throwable::ThrowKit::default(), "throwables come from loot");
    assert!(d.items.kit(Mode::Br, 2).is_empty(), "heals come from loot");
    assert!(d.rules.weapon_slots.get(Mode::Br).sidearm);
    assert_eq!(
        crate::minimap::Profile::of(Mode::Br, crate::maps::extraction::MAP_ID),
        crate::minimap::Profile::Br,
        "the extraction map shows the battle royale's minimap, not the raid's"
    );
    assert!(!d.rules.minimap.get(crate::minimap::Profile::Br).extracts, "no extracts in a battle royale");
}

/// The battle royale's boxes roll as their odds say (DIRECTION_LOG 40, 41): many rolls of each `br_*` box; every pull
/// is a real item of its type; no box ever gives gauze (no SEALANT in the battle royale); the medical box gives each
/// heal near its listed share; the high-tier case rolls Epic or better far more often than the supply crate; every box
/// the plan places exists.
#[test]
fn the_battle_royale_boxes_roll_as_their_odds_say() {
    use crate::loot::LootItem;
    use crate::loot::boxes::{ItemType, Rarity};
    let d = GameData::embedded();
    let f = RoyaleFile::embedded();
    for kind in f.loot.box_types() {
        assert!(d.boxes.boxes.contains_key(kind), "the plan places {kind}, a box loot_boxes.ron has");
    }
    let n = 4000;
    let mut heals = std::collections::BTreeMap::<String, u32>::new();
    for id in d.boxes.boxes.keys().filter(|k| k.starts_with("br_")) {
        let b = &d.boxes.boxes[id];
        for i in 0..n {
            let pulls = d.boxes.roll(id, 40, &format!("{id}_{i}"), 0.0);
            assert!((b.pulls.0 as usize..=b.pulls.1 as usize).contains(&pulls.len()), "{id}: {} pulls", pulls.len());
            for p in &pulls {
                assert_eq!(ItemType::of(&p.rolled.item, &d), Some(p.kind), "{id}");
                assert!(p.rolled.item != LootItem::Heal("gauze".into()), "{id} gave gauze");
                if id == "br_medical"
                    && let LootItem::Heal(h) = &p.rolled.item
                {
                    *heals.entry(h.clone()).or_default() += 1;
                }
            }
        }
    }
    // The medical box: Uncommon 47.0 % (half REPAIR PATCH, half VIAL I), Rare 33.9 % (two in three VIAL II, else
    // VIAL III), Epic 13.9 % (half REPAIR KIT, half VIAL III), Legendary 5.25 % (VIAL IV).
    let total: u32 = heals.values().sum();
    let share = |h: &str| heals.get(h).copied().unwrap_or(0) as f64 / total as f64;
    for (h, want) in [
        ("field_dressing", 0.235),
        ("vial_1", 0.235),
        ("vial_2", 0.226),
        ("vial_3", 0.1825),
        ("trauma_kit", 0.0695),
        ("vial_4", 0.0525),
    ] {
        assert!((share(h) - want).abs() < 0.03, "{h}: {:.3} vs {want}", share(h));
    }
    let good = |id: &str| {
        let (mut hits, mut all) = (0, 0);
        for i in 0..n {
            for p in d.boxes.roll(id, 41, &format!("g{i}"), 0.0) {
                all += 1;
                if p.rarity >= Rarity::Epic {
                    hits += 1;
                }
            }
        }
        hits as f64 / all as f64
    };
    let (cache, supply) = (good("br_cache"), good("br_supply"));
    assert!(cache > supply * 2.5, "high-tier {cache:.3} vs supply {supply:.3}");
}
