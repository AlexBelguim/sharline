//! Balance pins from the ammo balance pass (v2; see game/DESIGN_DELTAS.md section 1). These fail when a
//! number in `assets/data` moves a breakpoint the design relies on: the SMG and RIP leg spraying, AP and the
//! gear budget, the Warden's one-shot margins, and Shrapnel bleed timing. All at 10 m and hip fire unless
//! stated. The gun tuning of playtest round 1 (DESIGN_DELTAS.md section 9) adds time-to-kill, range-role and
//! recoil-control pins at the end.

use glam::Vec3;
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::ZoneTable;
use vetf_sim::combat::{HaloSpec, HaloState, Health, PelletLanded, falloff, resolve_hit, resolve_pellets};
use vetf_sim::data::{AmmoChoice, AmmoKind, AmmoSpec, ArmorStats, RecoilSpec, WeaponClass};
use vetf_sim::hitbox::{self, Pose};
use vetf_sim::movement::{MoveMode, Stance};
use vetf_sim::weapon::{
    ADS_AIMED, WeaponAction, WeaponEnv, WeaponLoadout, WeaponState, fire_interval_ticks, shot_direction, shot_seed,
};

const NEVER: f32 = 1.0;
const SKINK: &str = "sk9_skink";
const MAKO: &str = "ar7_mako";
const WARDEN: &str = "vk50_warden";

fn ammo(d: &GameData, class: WeaponClass, kind: AmmoKind, tier: u8) -> AmmoSpec {
    d.ammo.resolve(class, AmmoChoice { kind, tier }).unwrap()
}

fn std(d: &GameData, class: WeaponClass) -> AmmoSpec {
    ammo(d, class, AmmoKind::Standard, 1)
}

/// A former armor preset (`vetf_sim::data::legacy`, with its core's capacity) with the loadout tier caps applied (what
/// a player could actually wear).
fn capped(d: &GameData, armor: &str) -> ArmorStats {
    let caps = d.armor.loadout_tier_caps;
    let tiers = vetf_sim::data::legacy::tiers(armor).unwrap().map(|z, t| (*t).min(caps[z]));
    vetf_sim::data::legacy::with_tiers(d, armor, tiers)
}

fn shots(d: &GameData, weapon: &str, a: &AmmoSpec, armor: &ArmorStats, zone: Zone, range: f32) -> u32 {
    let w = d.weapon(weapon).unwrap();
    let spec = HaloSpec::from_armor(armor);
    let mut halo = HaloState::full(&spec);
    let mut hp = Health::new(d.armor.zone_hp);
    for n in 1..400 {
        if resolve_hit(w, a, range, zone, &d.weapons.spill_to_torso, &spec, &mut halo, &mut hp, NEVER).killed {
            return n;
        }
    }
    panic!("{weapon} never killed through {zone:?}");
}

/// (torso, legs) shots.
fn torso_legs(d: &GameData, weapon: &str, a: &AmmoSpec, armor: &ArmorStats) -> (u32, u32) {
    (shots(d, weapon, a, armor, Zone::Torso, 10.0), shots(d, weapon, a, armor, Zone::Legs, 10.0))
}

#[test]
fn skink_fires_fast_and_slower_aimed() {
    let d = GameData::embedded();
    let s = d.weapon(SKINK).unwrap();
    assert_eq!(s.cls, WeaponClass::Smg);
    assert_eq!(fire_interval_ticks(s, 60, false), 3, "1200 rpm");
    assert_eq!(fire_interval_ticks(s, 60, true), 4, "900 rpm aimed");
}

/// N5: on bare-legged Medium / Heavy halos, RIP to the legs beats every SMG round to the torso, and the
/// SMG's other rounds stay torso-first.
#[test]
fn rip_makes_leg_spraying_the_answer_to_bare_legs() {
    let d = GameData::embedded();
    let smg = WeaponClass::Smg;
    let rounds = [
        ("RIP I", ammo(&d, smg, AmmoKind::Rip, 1)),
        ("RIP II", ammo(&d, smg, AmmoKind::Rip, 2)),
        ("RIP III", ammo(&d, smg, AmmoKind::Rip, 3)),
        ("STD", std(&d, smg)),
        ("AP I", ammo(&d, smg, AmmoKind::ArmorPiercing, 1)),
        ("AP II", ammo(&d, smg, AmmoKind::ArmorPiercing, 2)),
        ("AP III", ammo(&d, smg, AmmoKind::ArmorPiercing, 3)),
    ];
    // (torso, legs) per round, for bulwark_assault, volt_line, bulwark_vanguard, mender_medic. Gun tuning
    // (playtest round 1) raised the Skink's close damage 24 -> 36: every count dropped, the order stayed.
    #[rustfmt::skip]
    let want: [[(u32, u32); 4]; 7] = [
        [(14, 7), (11, 7), (17, 11), (10, 9)],
        [(14, 7), (11, 7), (16, 10), (10, 9)],
        [(14, 6), (11, 6), (16, 9), (10, 8)],
        [(7, 9), (7, 9), (8, 10), (6, 10)],
        [(7, 9), (6, 9), (8, 10), (6, 9)],
        [(6, 9), (5, 9), (7, 9), (5, 9)],
        [(6, 8), (5, 8), (6, 9), (5, 9)],
    ];
    let presets = ["arm_bulwark_assault", "arm_volt_line", "arm_bulwark_vanguard", "arm_mender_medic"];
    for ((name, a), want) in rounds.iter().zip(want) {
        for (armor, want) in presets.iter().zip(want) {
            let got = torso_legs(&d, SKINK, a, &capped(&d, armor));
            assert_eq!(got, want, "{name} vs {armor}");
            let rip = name.starts_with("RIP");
            assert_eq!(got.1 < got.0, rip, "{name} vs {armor}: only RIP is leg-first");
        }
    }
}

/// N6: a T2 leg arc (the loadout cap) is a real counter to RIP leg spraying.
#[test]
fn leg_arcs_blunt_rip() {
    let d = GameData::embedded();
    let assault = capped(&d, "arm_bulwark_assault");
    let jugg = capped(&d, "arm_bulwark_jugg");
    assert_eq!(jugg.tiers.legs, d.armor.loadout_tier_caps.legs);
    let want = [((14, 7), (17, 13)), ((14, 7), (16, 12)), ((14, 6), (16, 12))];
    for (tier, (wa, wj)) in (1..=3).zip(want) {
        let rip = ammo(&d, WeaponClass::Smg, AmmoKind::Rip, tier);
        let (a, j) = (torso_legs(&d, SKINK, &rip, &assault), torso_legs(&d, SKINK, &rip, &jugg));
        assert_eq!((a, j), (wa, wj), "RIP {tier}");
        let (adv_a, adv_j) = (a.0 as i32 - a.1 as i32, j.0 as i32 - j.1 as i32);
        assert!(adv_j * 3 <= adv_a * 2 && adv_a - adv_j >= 3, "RIP {tier}: {adv_a} -> {adv_j}");
    }
}

#[test]
fn skink_breakpoints() {
    let d = GameData::embedded();
    let smg = WeaponClass::Smg;
    let none = capped(&d, "arm_none");
    let (s, rip3) = (std(&d, smg), ammo(&d, smg, AmmoKind::Rip, 3));
    assert_eq!(shots(&d, SKINK, &s, &none, Zone::Torso, 10.0), 4, "36 x 3 = 108 < 120");
    assert_eq!(shots(&d, SKINK, &rip3, &none, Zone::Torso, 10.0), 3, "43.2 x 3 = 129.6");
    assert_eq!(shots(&d, SKINK, &s, &capped(&d, "arm_mender_scout"), Zone::Torso, 10.0), 5, "36 x 5 = 180");
    assert_eq!(shots(&d, MAKO, &std(&d, WeaponClass::AssaultRifle), &none, Zone::Torso, 10.0), 3);
    // N10: the SMG falls off hard; the Mako owns range.
    let volt = capped(&d, "arm_volt_line");
    let mako = std(&d, WeaponClass::AssaultRifle);
    for (range, armor, want_std, want_rip, want_mako) in
        [(30.0, &none, 9, 8, 3), (30.0, &volt, 16, 28, 5), (50.0, &volt, 22, 39, 6)]
    {
        assert_eq!(shots(&d, SKINK, &s, armor, Zone::Torso, range), want_std, "STD at {range}");
        assert_eq!(shots(&d, SKINK, &rip3, armor, Zone::Torso, range), want_rip, "RIP III at {range}");
        assert_eq!(shots(&d, MAKO, &mako, armor, Zone::Torso, range), want_mako, "Mako at {range}");
    }
    // No Skink round one-taps a bare head.
    let w = d.weapon(SKINK).unwrap();
    let best = w.damage * w.zone_mult.head * rip3.flesh_mult * rip3.damage_mult;
    assert!(best < d.armor.zone_hp.head, "{best}");
}

#[test]
fn ap_hits_shields_harder_but_keeps_the_mako_at_three_bare_torso_shots() {
    let d = GameData::embedded();
    let none = capped(&d, "arm_none");
    for tier in 1..=3 {
        let ap = ammo(&d, WeaponClass::AssaultRifle, AmmoKind::ArmorPiercing, tier);
        assert_eq!(shots(&d, MAKO, &ap, &none, Zone::Torso, 10.0), 3, "AP {tier}");
    }
}

/// Playtest round 4: a gentle Mako falloff. Three bare-torso hits kill out to ~75 m (a hit does 40 or more), and
/// even past 90 m it never takes more than four.
#[test]
fn the_mako_keeps_three_bare_torso_shots_to_about_75_m() {
    let d = GameData::embedded();
    let (none, mako) = (capped(&d, "arm_none"), std(&d, WeaponClass::AssaultRifle));
    for range in [10.0, 35.0, 50.0, 60.0, 70.0, 75.0] {
        assert_eq!(shots(&d, MAKO, &mako, &none, Zone::Torso, range), 3, "Mako at {range} m");
    }
    for range in [80.0, 90.0, 200.0] {
        assert_eq!(shots(&d, MAKO, &mako, &none, Zone::Torso, range), 4, "Mako at {range} m");
    }
}

/// Health left after one Warden torso shot at 30 m (None = dead).
fn warden_torso(d: &GameData, a: &AmmoSpec, armor: &ArmorStats) -> Option<f32> {
    let w = d.weapon(WARDEN).unwrap();
    let spec = HaloSpec::from_armor(armor);
    let mut halo = HaloState::full(&spec);
    let mut hp = Health::new(d.armor.zone_hp);
    let r = resolve_hit(w, a, 30.0, Zone::Torso, &d.weapons.spill_to_torso, &spec, &mut halo, &mut hp, NEVER);
    (!r.killed).then_some(hp.hp.torso)
}

#[test]
fn warden_keeps_the_design_breakpoints_and_ap_margins() {
    let d = GameData::embedded();
    let sniper = WeaponClass::BoltSniper;
    // The design's worked example: one torso hit at 30 m on a Volt Line leaves 60 HP and no torso shield.
    let volt = capped(&d, "arm_volt_line");
    let left = warden_torso(&d, &std(&d, sniper), &volt).unwrap();
    assert!((left - 60.0).abs() < 1e-3, "{left}");
    // AP one-shot margins stay at least 5 HP either way.
    let ap = |t| ammo(&d, sniper, AmmoKind::ArmorPiercing, t);
    let near = |got: Option<f32>, want: f32| got.is_some_and(|hp| (hp - want).abs() < 0.05);
    let scout = capped(&d, "arm_mender_scout");
    let medic = capped(&d, "arm_mender_medic");
    assert!(near(warden_torso(&d, &ap(1), &scout), 6.8));
    assert_eq!(warden_torso(&d, &ap(2), &scout), None);
    assert!(near(warden_torso(&d, &ap(2), &medic), 6.9));
    assert_eq!(warden_torso(&d, &ap(3), &medic), None);
    assert!(near(warden_torso(&d, &ap(3), &volt), 6.0));
}

/// The design's single-pool Warden numbers (every arc at full core capacity, uncapped presets).
#[test]
fn warden_matches_the_design_model() {
    let mut d = GameData::embedded();
    d.armor.zone_capacity_share = ZoneTable::splat(1.0);
    let s = std(&d, WeaponClass::BoltSniper);
    #[rustfmt::skip]
    let table: [(&str, [u32; 4]); 7] = [
        ("arm_none", [1, 1, 3, 2]), ("arm_phase_runner", [1, 1, 3, 2]), ("arm_phase_ghost", [1, 1, 3, 2]),
        ("arm_mender_scout", [1, 2, 3, 2]), ("arm_volt_line", [1, 2, 3, 2]),
        ("arm_bulwark_assault", [1, 2, 4, 2]), ("arm_bulwark_jugg", [1, 2, 4, 4]),
    ];
    for (armor, want) in table {
        let a = vetf_sim::data::legacy::halo(&d, armor);
        let got = Zone::ALL.map(|z| shots(&d, WARDEN, &s, &a, z, 10.0));
        assert_eq!(got, want, "{armor}");
    }
}

/// (armor tier, gun class, ammo (type, tier), magazine type, expected points)
type GearRow<'a> = (u8, WeaponClass, (AmmoKind, u8), &'a str, u32);

/// Team deathmatch and free-for-all points (DIRECTION_LOG 17, `rules.ron` `deathmatch_loadout`): the armor
/// tier, the one ammo type paid once and the magazine type, against `gear_budget`. T4 and the best ammo
/// never fit together; the middles do.
#[test]
fn deathmatch_points() {
    let d = GameData::embedded();
    let kit = &d.rules.deathmatch_loadout;
    let budget = d.rules.tdm.gear_budget;
    assert_eq!((budget, d.rules.ffa.gear_budget), (8, 8));
    assert_eq!(kit.armor.iter().map(|a| a.points).collect::<Vec<_>>(), [1, 2, 3, 5]);
    let ar = WeaponClass::AssaultRifle;
    let cost = |armor: u8, class: WeaponClass, (k, t): (AmmoKind, u8), mag: &str| {
        kit.armor_tier(armor).unwrap().points + ammo(&d, class, k, t).gear_cost + kit.mag_points(mag)
    };
    use AmmoKind::{ArmorPiercing as Ap, Rip, Standard as Std};
    #[rustfmt::skip]
    let table: &[GearRow] = &[
        (1, ar, (Std, 1), "mag_30", 1),
        (2, ar, (Std, 1), "mag_30", 2),
        (4, ar, (Std, 1), "mag_drum60", 7),
        (4, ar, (Ap, 1), "mag_drum60", 8),
        (4, ar, (Ap, 2), "mag_45", 8),
        (4, ar, (Ap, 2), "mag_drum60", 9),
        (4, ar, (Ap, 3), "mag_30", 9),
        (3, ar, (Ap, 3), "mag_45", 8),
        (3, ar, (Ap, 3), "mag_drum60", 9),
        (2, ar, (Ap, 3), "mag_drum60", 8),
        (1, ar, (Ap, 3), "mag_drum60", 7),
        (4, WeaponClass::Smg, (Rip, 3), "skink_mag_40", 9),
        (3, WeaponClass::Smg, (Rip, 3), "skink_mag_60", 8),
        (4, WeaponClass::BoltSniper, (Ap, 3), "mag_5", 9),
        (3, WeaponClass::BoltSniper, (Ap, 3), "mag_8", 8),
    ];
    for (armor, class, round, mag, want) in table {
        assert_eq!(cost(*armor, *class, *round, mag), *want, "T{armor} {round:?} {mag}");
    }
    // T4 with any tier III round never fits; every tier fits with standard ammo and any magazine.
    for class in [ar, WeaponClass::Smg, WeaponClass::BoltSniper] {
        assert!(cost(4, class, (Ap, 3), "") > budget, "{class:?}");
        for armor in 1..=4 {
            assert!(cost(armor, class, (Std, 1), "mag_drum60") <= budget, "{class:?} T{armor}");
        }
    }
}

/// N9: Shrapnel bleed at max stacks is slow enough to treat; the treated residual is a 0.1 HP/s trickle.
#[test]
fn shrapnel_bleed_timing() {
    let d = GameData::embedded();
    let spill = &d.weapons.spill_to_torso;
    for (tier, lo, hi) in [(1, 26.6, 26.7), (2, 19.95, 20.05), (3, 15.95, 16.05)] {
        let b = ammo(&d, WeaponClass::AssaultRifle, AmmoKind::Shrapnel, tier).bleed.unwrap();
        assert_eq!(b.residual_hp_per_s, 0.1, "SHR {tier}");
        let mut hp = Health::new(d.armor.zone_hp);
        for _ in 0..b.max_stacks {
            hp.bleeding.add_stack(Zone::Torso, &b);
        }
        let mut ticks = 0;
        while !hp.dead && ticks < 60 * 1000 {
            if hp.tick_bleeding(spill, 1.0 / 60.0).died {
                hp.dead = true;
            }
            ticks += 1;
        }
        let s = ticks as f32 / 60.0;
        assert!((lo..=hi).contains(&s) && s >= 10.0, "SHR {tier}: {s} s");
        // Treated: only the residual keeps ticking.
        let mut hp = Health::new(d.armor.zone_hp);
        for _ in 0..b.max_stacks {
            hp.bleeding.add_stack(Zone::Torso, &b);
        }
        hp.bleeding.treat(Zone::Torso);
        assert!((hp.bleeding.active.torso - 0.1 * b.max_stacks as f32).abs() < 1e-5);
    }
}

// ---------------------------------------------------------------------------------------------- gun tuning
// Playtest round 1 (DESIGN_DELTAS.md section 9): "time to kill seems pretty high with the AR", "the SMG does the
// same damage at long range?", "the recoil is way too low on the AR".

/// Hit mixes: where a spray's rounds land, in turn.
const ALL_TORSO: &[Zone] = &[Zone::Torso];
/// A body spray: 60 % torso, 20 % arms, 20 % legs.
const BODY_SPRAY: &[Zone] = &[Zone::Torso, Zone::Arms, Zone::Torso, Zone::Legs, Zone::Torso];
/// A spray that climbs into the head: every third round.
const HEAD_AND_TORSO: &[Zone] = &[Zone::Torso, Zone::Torso, Zone::Head];
const ALL_HEAD: &[Zone] = &[Zone::Head];

/// The halo every player spawns with (rules.ron default loadout's cores), loadout-capped.
fn default_halo(d: &GameData) -> ArmorStats {
    let h = vetf_sim::gear::HaloChoice::new(d.rules.default_loadout.halo).capped(d.armor.loadout_tier_caps, &d.armor);
    d.armor.resolve_halo(&h)
}

/// Rounds and seconds to kill with Standard rounds landing on `mix` in turn at `range`, hip fire or aimed (the
/// aimed fire rate). The seconds run from the first round to the killing one.
fn ttk(d: &GameData, weapon: &str, armor: &ArmorStats, mix: &[Zone], range: f32, aimed: bool) -> (u32, f32) {
    let w = d.weapon(weapon).unwrap();
    let a = std(d, w.cls);
    let spec = HaloSpec::from_armor(armor);
    let mut halo = HaloState::full(&spec);
    let mut hp = Health::new(d.armor.zone_hp);
    let hz = d.net.tick_hz;
    for (n, zone) in mix.iter().cycle().take(400).enumerate() {
        if resolve_hit(w, &a, range, *zone, &d.weapons.spill_to_torso, &spec, &mut halo, &mut hp, NEVER).killed {
            let interval = fire_interval_ticks(w, hz, aimed) as f32 / hz as f32;
            return (n as u32 + 1, n as f32 * interval);
        }
    }
    panic!("{weapon} never killed");
}

/// The Mako with the design's damage numbers (what the slice shipped with before playtest round 1).
fn with_design_mako(d: &GameData) -> GameData {
    let mut old = d.clone();
    let w = old.weapons.weapons.iter_mut().find(|w| w.id == MAKO).unwrap();
    w.damage = 37.0;
    w.falloff = vec![(0.0, 37.0), (25.0, 37.0), (50.0, 31.0), (80.0, 27.0)];
    w.min_damage = 27.0;
    w.zone_mult = ZoneTable { head: 1.3, torso: 1.0, arms: 0.8, legs: 0.85 };
    old
}

/// The Mako's time to kill through the default halo (Mender Scout: 60 shield + 120 torso HP, 36 + 45 head) at
/// 10 m: (rounds, hip seconds, aimed seconds) per mix. Before, with the design's 37 damage: torso 5 (0.33 / 0.40 s),
/// body spray 8 (0.58 / 0.70 s), head and torso 6 (0.42 / 0.50 s), head 2.
#[test]
fn the_mako_kills_faster_through_the_default_halo() {
    let d = GameData::embedded();
    let old = with_design_mako(&d);
    let halo = default_halo(&d);
    assert_eq!(halo.tiers, ZoneTable { head: 2, torso: 2, arms: 0, legs: 0 }, "H2 T2 (4 + 4 cores)");
    #[rustfmt::skip]
    let want: [(&[Zone], u32, f32, f32); 4] = [
        (ALL_TORSO, 4, 0.25, 0.3),
        (BODY_SPRAY, 6, 5.0 / 12.0, 0.5),
        (HEAD_AND_TORSO, 5, 4.0 / 12.0, 0.4),
        (ALL_HEAD, 2, 1.0 / 12.0, 0.1),
    ];
    for range in [10.0, 25.0] {
        for (mix, rounds, hip, aimed) in want {
            let (n, h) = ttk(&d, MAKO, &halo, mix, range, false);
            let (_, a) = ttk(&d, MAKO, &halo, mix, range, true);
            assert_eq!(n, rounds, "{mix:?} at {range} m");
            assert!((h - hip).abs() < 1e-4 && (a - aimed).abs() < 1e-4, "{mix:?} at {range} m: {h} / {a}");
        }
    }
    // The aim of the change: a body spray kills 25-35 % faster, hip and aimed, out to 25 m.
    for range in [10.0, 25.0] {
        for aimed in [false, true] {
            let before = ttk(&old, MAKO, &halo, BODY_SPRAY, range, aimed).1;
            let after = ttk(&d, MAKO, &halo, BODY_SPRAY, range, aimed).1;
            let faster = 1.0 - after / before;
            assert!((0.25..=0.35).contains(&faster), "{range} m aimed {aimed}: {before} -> {after} s");
        }
    }
    // Headshots pay: two kill within 25 m through the biggest T3 head arc (Bulwark; three before) and a T4 Phase
    // one, and one kills a bare head at any range (before: not past 70 m).
    for armor in ["arm_mender_scout", "arm_bulwark_assault", "arm_phase_ghost"] {
        assert_eq!(ttk(&d, MAKO, &capped(&d, armor), ALL_HEAD, 25.0, false).0, 2, "{armor}");
    }
    assert_eq!(ttk(&old, MAKO, &capped(&d, "arm_bulwark_assault"), ALL_HEAD, 25.0, false).0, 3);
    assert_eq!(ttk(&d, MAKO, &capped(&d, "arm_none"), ALL_HEAD, 300.0, false).0, 1);
}

/// SMG wins close, the AR owns mid range: the Skink kills faster at 5-10 m (strictly through the default halo), the
/// Mako from 15 m, and past 25 m the Skink takes at least half as long again, hip or aimed, sprayed or all torso.
#[test]
fn the_skink_wins_close_and_the_mako_owns_mid_range() {
    let d = GameData::embedded();
    let halos = [default_halo(&d), capped(&d, "arm_none")];
    for (i, halo) in halos.iter().enumerate() {
        for mix in [ALL_TORSO, BODY_SPRAY] {
            for aimed in [false, true] {
                let t = |w: &str, r: f32| ttk(&d, w, halo, mix, r, aimed).1;
                let at = |r: f32| format!("{} {mix:?} aimed {aimed} at {r} m", halo.id);
                for r in [5.0, 10.0] {
                    let (s, m) = (t(SKINK, r), t(MAKO, r));
                    assert!(if i == 0 { s < m } else { s <= m + 1e-6 }, "{}: skink {s} mako {m}", at(r));
                }
                for r in [15.0, 25.0, 40.0] {
                    let (s, m) = (t(SKINK, r), t(MAKO, r));
                    assert!(m < s, "{}: skink {s} mako {m}", at(r));
                    if r >= 25.0 {
                        assert!(s >= 1.5 * m, "{}: skink {s} mako {m}", at(r));
                    }
                }
            }
        }
    }
}

/// Damage per second by range (hip fire rate): the Skink leads up close and falls under 60 % of the Mako's from
/// 25 m; the Warden's is low on paper, it is the one-shot pick.
#[test]
fn damage_per_second_by_range() {
    let d = GameData::embedded();
    let dps = |w: &str, r: f32| {
        let w = d.weapon(w).unwrap();
        falloff(w, r) / w.bolt_cycle_s.unwrap_or(60.0 / w.rpm)
    };
    #[rustfmt::skip]
    let want = [
        (5.0, 552.0, 720.0), (15.0, 552.0, 586.7), (25.0, 552.0, 320.0), (40.0, 542.4, 200.0), (60.0, 504.0, 200.0),
    ];
    for (r, mako, skink) in want {
        assert!((dps(MAKO, r) - mako).abs() < 0.5, "mako at {r} m: {}", dps(MAKO, r));
        assert!((dps(SKINK, r) - skink).abs() < 0.5, "skink at {r} m: {}", dps(SKINK, r));
        assert!((dps(WARDEN, r) - 128.0).abs() < 0.5, "warden at {r} m");
        if r >= 25.0 {
            assert!(dps(SKINK, r) < 0.6 * dps(MAKO, r), "{r} m");
        }
    }
}

/// Recoil is the skill check now, and it must stay learnable. The Mako's pattern is a T (playtest round 3,
/// DESIGN_DELTAS.md section 15): a player who learned it (pull down hard to the 8th round and on to the 15th, then
/// against the sideways sweep: right to its turn at the 21st round, then back left to the 24th) keeps a 24-round
/// aimed spray on the torso of a target 15 m away. The learned pull only knows the turning points and pulls in
/// straight lines between them. Without pulling down, the climb leaves the torso within four rounds; pulling down
/// but not sideways, the sweep carries it off the torso: the bar needs real horizontal control.
#[test]
fn a_learned_pull_keeps_an_aimed_mako_spray_on_a_torso_at_15_m() {
    let d = GameData::embedded();
    let w = d.weapon(MAKO).unwrap();
    let RecoilSpec::Pattern(p) = &w.recoil else { panic!("the Mako has a pattern") };
    let pattern = d.recoil_pattern(w).unwrap();
    const ROUNDS: usize = 24;
    // Rounds (0-based) the learned pull aims through: the knee of the climb, the top of the stem, the sweep's turn.
    const KNOTS: [usize; 5] = [0, 7, 14, 20, ROUNDS - 1];
    // The view climb (pitch, yaw right; degrees) each round leaves with: the aimed kicks of the rounds before it.
    let mut climb = vec![(0.0_f32, 0.0_f32)];
    for n in 1..ROUNDS as u32 {
        let (kp, ky) = pattern.kick(n);
        let last = climb[climb.len() - 1];
        climb.push((last.0 + kp * p.ads_mult, last.1 + ky * p.ads_mult));
    }
    // The learned pull (pitch, yaw): straight lines through where the knot rounds would go.
    let pull = |i: usize| {
        let k = KNOTS.windows(2).find(|k| i <= k[1]).unwrap();
        let t = (i - k[0]) as f32 / (k[1] - k[0]) as f32;
        let (a, b) = (climb[k[0]], climb[k[1]]);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    };
    let eye = Vec3::Y * d.movement.eye_height.stand;
    let target = Pose::new(Vec3::new(0.0, 0.0, -15.0), 0.0, Stance::Stand);
    let torso = d.hitboxes.boxes.iter().find(|b| b.zone == Zone::Torso).unwrap();
    let aim = (target.pos + Vec3::new(torso.center.0, torso.center.1, torso.center.2) - eye).normalize();
    let (yaw0, pitch0) = ((-aim.x).atan2(-aim.z), aim.y.asin());
    // Standing still and aimed there is no random spread at all now (DESIGN_DELTAS.md section 12; this pin used the
    // old 0.08 deg `ads_still` cone), so the learned pull puts every round exactly where it aims.
    let spread = cone(&d, MAKO, &still(), 1.0, 0.0);
    assert_eq!(spread, 0.0);
    let zones = |down: bool, side: bool| -> Vec<Option<Zone>> {
        (0..ROUNDS)
            .map(|i| {
                let (pd, ps) = pull(i);
                let pitch = pitch0 + (climb[i].0 - if down { pd } else { 0.0 }).to_radians();
                // Yaw right turns the view to negative yaw (as the client applies the kick).
                let yaw = yaw0 - (climb[i].1 - if side { ps } else { 0.0 }).to_radians();
                let dir = shot_direction(yaw, pitch, spread, shot_seed(7, i as u32 + 1));
                hitbox::raycast(&d, &target, eye, dir, 100.0).map(|(z, _)| z)
            })
            .collect()
    };
    let pulled = zones(true, true);
    assert!(pulled.iter().all(|z| *z == Some(Zone::Torso)), "pulled: {pulled:?}");
    let free = zones(false, false);
    let left = free.iter().position(|z| *z != Some(Zone::Torso)).expect("the climb leaves the torso");
    assert!(left < 4, "without pulling down the spray leaves the torso at round {}: {free:?}", left + 1);
    let only_down = zones(true, false);
    let off = only_down.iter().position(|z| *z != Some(Zone::Torso)).expect("the sweep leaves the torso");
    assert!(off >= 15, "the stem needs no sideways pull: round {}: {only_down:?}", off + 1);
}

fn still() -> WeaponEnv {
    WeaponEnv {
        mode: MoveMode::Ground,
        sprinting: false,
        crouched: false,
        speed_frac: 0.0,
        broken_arms: false,
        hands_busy: false,
        raise: false,
    }
}

/// The random cone (degrees) of `weapon`'s next shot in `env` (default parts), `ads` of the way aimed, with `bloom`
/// (hip degrees) of sustained-fire bloom built up.
fn cone(d: &GameData, weapon: &str, env: &WeaponEnv, ads: f32, bloom: f32) -> f32 {
    let l = WeaponLoadout::resolve(d, weapon, &[AmmoChoice::STANDARD], &[]).unwrap();
    let mut s = WeaponState::new(d, &l);
    s.action = WeaponAction::Ready;
    (s.ads, s.bloom_deg) = (ads, bloom);
    s.spread_deg(d, l.spec(d), &l, env)
}

/// Playtest round 2 (DIRECTION_LOG 16 and 17): aimed shots stay accurate on the move. Aimed at the head of a target
/// 25 m away (the Warden: 50 m), with the most sustained-fire bloom built up, every shot hits the head (real
/// hitboxes, 512 shooters each) whatever the shooter does: walking, crouch walking, jogging, sprinting, sliding, in
/// the air, on a zipline or the jetpack. From the hip the same shots miss the head most of the time: hip fire keeps
/// its movement penalty.
#[test]
fn aimed_shots_on_the_move_hit_a_head() {
    let d = GameData::embedded();
    let speed = &d.movement.speed;
    let sprint = speed.sprint / speed.jog;
    let ground =
        |speed_frac: f32, crouched: bool| WeaponEnv { speed_frac, crouched, sprinting: speed_frac > 1.0, ..still() };
    let states = [
        ("walk", ground(speed.walk / speed.jog, false)),
        ("crouch walk", ground(speed.crouch / speed.jog, true)),
        ("jog", ground(1.0, false)),
        ("sprint", ground(sprint, false)),
        ("slide", WeaponEnv { mode: MoveMode::Slide, speed_frac: 2.0, ..still() }),
        ("air", WeaponEnv { mode: MoveMode::Air, speed_frac: sprint, ..still() }),
        ("zipline", WeaponEnv { mode: MoveMode::Zipline, speed_frac: 11.0 / speed.jog, ..still() }),
        ("jetpack", WeaponEnv { mode: MoveMode::Jetpack, speed_frac: 1.0, ..still() }),
    ];
    let head = d.hitboxes.boxes.iter().find(|b| b.zone == Zone::Head).unwrap();
    let eye = Vec3::Y * d.movement.eye_height.stand;
    for (weapon, range) in [(MAKO, 25.0), (SKINK, 25.0), (WARDEN, 50.0)] {
        let target = Pose::new(Vec3::new(0.0, 0.0, -range), 0.0, Stance::Stand);
        let aim = (target.pos + Vec3::new(head.center.0, head.center.1, head.center.2) - eye).normalize();
        let (yaw, pitch) = ((-aim.x).atan2(-aim.z), aim.y.asin());
        let heads = |spread: f32| {
            (0..512)
                .filter(|i| {
                    let dir = shot_direction(yaw, pitch, spread, shot_seed(3, *i));
                    hitbox::raycast(&d, &target, eye, dir, 200.0).map(|(z, _)| z) == Some(Zone::Head)
                })
                .count()
        };
        let bloom = d.weapon(weapon).unwrap().spread_deg.bloom_max_hip;
        let mut hip_heads = 0;
        for (name, env) in states {
            let aimed = cone(&d, weapon, &env, ADS_AIMED, bloom);
            assert_eq!(heads(aimed), 512, "{weapon} {name}: aimed cone {aimed} deg");
            hip_heads += heads(cone(&d, weapon, &env, 0.0, bloom));
        }
        assert!(hip_heads < 512 * states.len() / 4, "{weapon}: hip fire on the move hits the head {hip_heads} times");
    }
}

// ---------------------------------------------------------------------------------------------- round 5 guns
// design/systems/ROUND5_GUNS.md: the HX-9 Hornet (an SMG that wins up close and fades after 18 m) and the DM-4 Heron
// (a semi-automatic marksman rifle between the Mako and the Warden: two body shots kill a bare target to ~40 m).

const HORNET: &str = "hx9_hornet";
const HERON: &str = "dm4_heron";

/// The Heron: two bare-torso hits kill to about 40 m and three past 45 m; three through the default halo; one head
/// hit kills a bare head at any range and through a T3 head arc, never through a T4 one. Slower than the Mako up
/// close, the Warden's one-shot stays the Warden's.
#[test]
fn two_heron_body_shots_kill_a_bare_target_to_about_40_m() {
    let d = GameData::embedded();
    let bare = capped(&d, "arm_none");
    let std_dmr = std(&d, WeaponClass::Dmr);
    for range in [5.0, 25.0, 40.0] {
        assert_eq!(shots(&d, HERON, &std_dmr, &bare, Zone::Torso, range), 2, "{range} m");
    }
    for range in [45.0, 80.0, 200.0] {
        assert_eq!(shots(&d, HERON, &std_dmr, &bare, Zone::Torso, range), 3, "{range} m");
    }
    assert_eq!(ttk(&d, HERON, &default_halo(&d), ALL_TORSO, 25.0, true).0, 3, "three through a Mender Scout");
    for range in [10.0, 150.0, 300.0] {
        assert_eq!(shots(&d, HERON, &std_dmr, &bare, Zone::Head, range), 1, "a bare head at {range} m");
    }
    // The deathmatch armor tiers (one Mender halo for everyone).
    let tier = |t| d.armor.resolve_halo(&vetf_sim::gear::HaloChoice::of_tier(&d.rules.deathmatch_loadout, t, &d.armor));
    assert_eq!(ttk(&d, HERON, &tier(3), ALL_HEAD, 25.0, true).0, 1, "through a T3 head");
    assert_eq!(ttk(&d, HERON, &tier(4), ALL_HEAD, 25.0, true).0, 2, "not through a T4 head");
    // Between the Mako and the Warden: slower than the Mako at 10 m through the default halo, faster than the
    // Warden's bolt.
    let halo = default_halo(&d);
    let (heron, mako) = (ttk(&d, HERON, &halo, ALL_TORSO, 10.0, true).1, ttk(&d, MAKO, &halo, ALL_TORSO, 10.0, true).1);
    assert!(heron > mako, "heron {heron} s, mako {mako} s");
    assert!(ttk(&d, WARDEN, &halo, ALL_TORSO, 10.0, true).1 > heron);
}

/// The Hornet wins up close and fades after 18 m: it kills at least as fast as the Mako at 5-10 m (aimed on a bare
/// torso they tie at 0.2 s), and the Hornet takes at least 1.25x the Mako's time at 25 m and 1.5x at 40 m, through
/// the default halo or bare.
#[test]
fn the_hornet_wins_close_and_fades_after_18_m() {
    let d = GameData::embedded();
    let hornet = d.weapon(HORNET).unwrap();
    assert_eq!(falloff(hornet, 18.0), hornet.damage, "full damage to 18 m");
    assert!(falloff(hornet, 26.0) <= 0.5 * hornet.damage, "then a steep drop");
    for halo in [default_halo(&d), capped(&d, "arm_none")] {
        for mix in [ALL_TORSO, BODY_SPRAY] {
            for aimed in [false, true] {
                let t = |w: &str, r: f32| ttk(&d, w, &halo, mix, r, aimed).1;
                for r in [5.0, 10.0] {
                    assert!(t(HORNET, r) <= t(MAKO, r) + 1e-4, "{} {mix:?} aimed {aimed} at {r} m", halo.id);
                }
                for (r, slower) in [(25.0, 1.25), (40.0, 1.5)] {
                    assert!(t(MAKO, r) * slower <= t(HORNET, r), "{} {mix:?} aimed {aimed} at {r} m", halo.id);
                }
            }
        }
    }
    // A spray gun: no Hornet round one-taps a bare head (RIP III's flesh x1.2 included).
    let rip3 = ammo(&d, WeaponClass::Smg, AmmoKind::Rip, 3);
    assert!(shots(&d, HORNET, &rip3, &capped(&d, "arm_none"), Zone::Head, 1.0) >= 2);
}

// The BK-12 Bison (round 5): eight pellets in a 3.4 deg cone, 25 each to 7 m.
const BISON: &str = "bk12_bison";

/// One aimed Bison shot at the middle of a standing target's torso `range` m away, over 256 shots (each its own
/// pellet pattern from its seed), into a bare target: the share of shots that kill, and the mean damage dealt.
fn bison_shot(d: &GameData, ammo: &AmmoSpec, cone_mult: f32, range: f32) -> (f32, f32) {
    let w = d.weapon(BISON).unwrap();
    let p = w.pellets.unwrap();
    let count = ammo.pellets.unwrap_or(p.count);
    let torso = d.hitboxes.boxes.iter().find(|b| b.zone == Zone::Torso).unwrap();
    let eye = Vec3::Y * d.movement.eye_height.stand;
    let target = Pose::new(Vec3::new(0.0, 0.0, -range), 0.0, Stance::Stand);
    let aim = (target.pos + Vec3::new(torso.center.0, torso.center.1, torso.center.2) - eye).normalize();
    let bare = HaloSpec::from_armor(&capped(d, "arm_none"));
    let (mut kills, mut dealt) = (0, 0.0);
    const N: u32 = 256;
    for seq in 0..N {
        let dirs = vetf_sim::weapon::pellet_dirs(aim, p.cone_deg * cone_mult, count, shot_seed(5, seq));
        let landed: Vec<PelletLanded> = dirs
            .iter()
            .filter_map(|dir| hitbox::raycast(d, &target, eye, *dir, 200.0))
            .map(|(zone, range_m)| PelletLanded::open(zone, range_m, NEVER))
            .collect();
        let (mut halo, mut hp) = (HaloState::full(&bare), Health::new(d.armor.zone_hp));
        let r = resolve_pellets(w, ammo, &landed, &d.weapons.spill_to_torso, &bare, &mut halo, &mut hp);
        kills += r.killed as u32;
        dealt += r.to_hp;
    }
    (kills as f32 / N as f32, dealt / N as f32)
}

/// The Bison is lethal up close and poor past 15 m: aimed at a bare torso one shot kills (almost) every time to 6 m
/// and about half the time at 8 m; at 10 m it rarely kills, at 15 m never, dealing about a fifth of a torso, at 25 m
/// a scratch. The tight choke carries further, the wide one less; a slug hits one heavy blow that carries 2.5x as far.
#[test]
fn the_bison_is_lethal_close_and_poor_past_15_m() {
    let d = GameData::embedded();
    let std_sg = std(&d, WeaponClass::Shotgun);
    let at = |r: f32| bison_shot(&d, &std_sg, 1.0, r);
    for r in [2.0, 4.0, 6.0] {
        assert!(at(r).0 >= 0.95, "{r} m: {:?}", at(r));
    }
    assert!(at(8.0).0 >= 0.4, "8 m: {:?}", at(8.0));
    assert!(at(10.0).0 <= 0.1, "10 m: {:?}", at(10.0));
    let (k15, d15) = at(15.0);
    assert!(k15 == 0.0 && d15 < 40.0, "15 m: kills {k15}, damage {d15}");
    assert!(at(25.0).1 < 25.0, "25 m: {:?}", at(25.0));
    // the chokes (attachments.ron `cone`)
    let cone = |id: &str| d.attachment(id).and_then(|a| a.cone).unwrap();
    let tight = bison_shot(&d, &std_sg, cone("choke_tight"), 12.0);
    let wide = bison_shot(&d, &std_sg, cone("choke_wide"), 12.0);
    let plain = at(12.0);
    assert!(tight.1 > plain.1 && plain.1 > wide.1, "12 m: tight {tight:?}, plain {plain:?}, wide {wide:?}");
    // the slug: one projectile, x4 a pellet, 2.5x the reach
    let slug = ammo(&d, WeaponClass::Shotgun, AmmoKind::Slug, 1);
    let (_, slug25) = bison_shot(&d, &slug, 1.0, 25.0);
    assert!(slug25 > 3.0 * at(25.0).1, "25 m: slug {slug25}, pellets {}", at(25.0).1);
    assert_eq!(bison_shot(&d, &slug, 1.0, 5.0).0, 0.0, "a slug alone does not kill a bare torso");
}

// New guns (design/systems/NEW_GUNS.md): the LF-3 Lanternfish energy beam and the WR-8 Walrus heavy pump.
const LANTERN: &str = "lf3_lanternfish";
const WALRUS: &str = "wr8_walrus";

/// A halo with only a torso arc of tier `t` (0: bare): torso shield 40 / 60 / 80 / 100.
fn torso_tier(d: &GameData, t: u8) -> ArmorStats {
    let tiers = ZoneTable { head: 0, torso: t, arms: 0, legs: 0 };
    d.armor.resolve_halo(&vetf_sim::gear::HaloChoice::of_tiers(tiers, &d.armor))
}

/// The beam's TTK is flat across the halo tiers (NEW_GUNS.md "TTK per halo tier"): 7 pulses (0.30 s) on a bare torso,
/// 8 (0.35 s) through T1 to T4 up to 40 m, because a halo arc drinks x2.6-x3.2 of every pulse. So it is the best primary
/// into T3 and T4 (faster than the Mako, up close and at 60 m) and the worst into a bare frame, and it has no head
/// bonus.
#[test]
fn the_lanternfish_is_flat_across_the_halo_tiers() {
    let d = GameData::embedded();
    let beam = |t: u8, r: f32| ttk(&d, LANTERN, &torso_tier(&d, t), ALL_TORSO, r, true);
    let mako = |t: u8, r: f32| ttk(&d, MAKO, &torso_tier(&d, t), ALL_TORSO, r, true);
    let want = [(7, 0.30), (8, 0.35), (8, 0.35), (8, 0.35), (8, 0.35)];
    for (t, (n, s)) in want.into_iter().enumerate() {
        let got = beam(t as u8, 15.0);
        assert!(got.0 == n && (got.1 - s).abs() < 1e-4, "T{t}: {got:?}, want {n} in {s} s");
    }
    // A T4 arc costs the beam two pulses (19 x 3.2 = 60.8 a pulse into a 100 arc).
    assert_eq!(beam(4, 15.0).0 - beam(0, 15.0).0, 1, "{:?}", beam(4, 15.0));
    for t in [3, 4] {
        assert!(beam(t, 15.0).1 < mako(t, 15.0).1, "T{t} close: beam {:?} vs Mako {:?}", beam(t, 15.0), mako(t, 15.0));
        assert!(beam(t, 60.0).1 <= mako(t, 60.0).1, "T{t} 60 m: beam {:?} vs Mako {:?}", beam(t, 60.0), mako(t, 60.0));
    }
    // At 60 m it ties the Mako into T3 (0.40 s) and beats it into T4 (0.40 s against 0.50 s).
    assert!(beam(4, 60.0).1 < mako(4, 60.0).1);
    assert!(beam(0, 15.0).1 > mako(0, 15.0).1, "bare: the Mako wins");
    for gun in ["hx9_hornet", "dm4_heron"] {
        let other = ttk(&d, gun, &torso_tier(&d, 0), ALL_TORSO, 15.0, true);
        assert!(beam(0, 15.0).1 > other.1, "bare: the {gun} wins ({other:?})");
    }
    // Flat: within one pulse from T1 to T4 at every range it is meant for.
    for r in [15.0, 60.0, 100.0] {
        assert!(beam(4, r).0 - beam(1, r).0 <= 1, "{r} m: T1 {:?}, T4 {:?}", beam(1, r), beam(4, r));
    }
    // No head bonus: a head pulse is a torso pulse.
    let w = d.weapon(LANTERN).unwrap();
    assert_eq!((w.zone_mult.head, w.zone_mult.torso), (1.0, 1.0));
    // Standard cells only: AP and Shrapnel do not load into a cell.
    assert!(d.ammo.resolve(WeaponClass::Energy, AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 1 }).is_none());
    assert!(d.ammo.resolve(WeaponClass::Energy, AmmoChoice::STANDARD).is_some());
}

/// One aimed shot of a pellet gun at the middle of a standing target's torso `range` m away, over 256 shots (each its
/// own pellet pattern), into `armor`: the share that kill and the mean damage to HP (as `bison_shot`, any gun).
fn pattern_shot(d: &GameData, weapon: &str, armor: &ArmorStats, range: f32) -> (f32, f32) {
    let w = d.weapon(weapon).unwrap();
    let ammo = std(d, w.cls);
    let p = w.pellets.unwrap();
    let torso = d.hitboxes.boxes.iter().find(|b| b.zone == Zone::Torso).unwrap();
    let eye = Vec3::Y * d.movement.eye_height.stand;
    let target = Pose::new(Vec3::new(0.0, 0.0, -range), 0.0, Stance::Stand);
    let aim = (target.pos + Vec3::new(torso.center.0, torso.center.1, torso.center.2) - eye).normalize();
    let spec = HaloSpec::from_armor(armor);
    let (mut kills, mut dealt) = (0, 0.0);
    const N: u32 = 256;
    for seq in 0..N {
        let dirs = vetf_sim::weapon::pellet_dirs(aim, p.cone_deg, p.count, shot_seed(5, seq));
        let landed: Vec<PelletLanded> = dirs
            .iter()
            .filter_map(|dir| hitbox::raycast(d, &target, eye, *dir, 200.0))
            .map(|(zone, range_m)| PelletLanded::open(zone, range_m, NEVER))
            .collect();
        let (mut halo, mut hp) = (HaloState::full(&spec), Health::new(d.armor.zone_hp));
        let r = resolve_pellets(w, &ammo, &landed, &d.weapons.spill_to_torso, &spec, &mut halo, &mut hp);
        kills += r.killed as u32;
        dealt += r.to_hp;
    }
    (kills as f32 / N as f32, dealt / N as f32)
}

/// The Walrus hits harder and carries further than the Bison (NEW_GUNS.md "TTK per halo tier"): every pellet on a
/// torso point blank is 224, through a full T4 torso (100 + 120) where the Bison's 200 stops at T3; at 15 m its
/// pellets still make 189, one shot through T2. Its tight cone keeps them on a body where the Bison's spread: aimed at a
/// bare torso it kills (almost) every time to 10 m and still deals more than twice the Bison's damage at 15 m.
#[test]
fn the_walrus_hits_harder_and_carries_further_than_the_bison() {
    let d = GameData::embedded();
    let all_pellets = |gun: &str, t: u8, range: f32| {
        let w = d.weapon(gun).unwrap();
        let spec = HaloSpec::from_armor(&torso_tier(&d, t));
        let landed = vec![PelletLanded::open(Zone::Torso, range, NEVER); w.pellets.unwrap().count as usize];
        let (mut halo, mut hp) = (HaloState::full(&spec), Health::new(d.armor.zone_hp));
        resolve_pellets(w, &std(&d, w.cls), &landed, &d.weapons.spill_to_torso, &spec, &mut halo, &mut hp).killed
    };
    assert!(all_pellets(WALRUS, 4, 3.0), "the Walrus kills through T4 point blank");
    assert!(all_pellets(BISON, 3, 3.0) && !all_pellets(BISON, 4, 3.0), "the Bison stops at T3");
    assert!(all_pellets(WALRUS, 2, 15.0) && !all_pellets(WALRUS, 3, 15.0), "15 m: one shot through T2, not T3");
    assert!(!all_pellets(BISON, 0, 15.0), "15 m: the Bison needs two");
    let bare = torso_tier(&d, 0);
    for r in [4.0, 8.0, 10.0] {
        let k = pattern_shot(&d, WALRUS, &bare, r).0;
        assert!(k >= 0.9, "{r} m: the Walrus kills {k}");
    }
    let (walrus15, bison15) = (pattern_shot(&d, WALRUS, &bare, 15.0).1, pattern_shot(&d, BISON, &bare, 15.0).1);
    assert!(walrus15 > 2.0 * bison15, "15 m: Walrus {walrus15} vs Bison {bison15}");
    // Slower: a 1.6 s pump against the Bison's 1.2 s, one shell fewer.
    let (w, b) = (d.weapon(WALRUS).unwrap(), d.weapon(BISON).unwrap());
    assert!(w.bolt_cycle_s.unwrap() > b.bolt_cycle_s.unwrap() && w.pellets.unwrap().cone_deg < b.pellets.unwrap().cone_deg);
}
