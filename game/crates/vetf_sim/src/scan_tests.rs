use super::*;
use crate::GameData;
use crate::Zone;
use crate::combat::{HaloSpec, HaloState};

const DT: f32 = 1.0 / 60.0;

fn spec() -> ScanSpec {
    GameData::embedded().frames.scan
}

/// `frames.ron`'s scan: about 1 s on a 3-degree cone, a 10 s cooldown, the readout for 5 s, and a warning by default.
#[test]
fn the_scan_numbers_are_data() {
    let s = spec();
    assert!(s.validate().is_ok());
    assert!((s.cone_deg - 3.0).abs() < 1e-6 && (s.dwell_s - 1.0).abs() < 1e-6, "{s:?}");
    assert!((s.cooldown_s - 10.0).abs() < 1e-6 && (s.show_s - 5.0).abs() < 1e-6, "{s:?}");
    assert!(s.warns && s.warn_s > 0.0 && s.decay_per_s > 0.0);
    for bad in [
        ScanSpec { cone_deg: 0.0, ..s },
        ScanSpec { dwell_s: 0.0, ..s },
        ScanSpec { cooldown_s: -1.0, ..s },
        ScanSpec { show_s: f32::NAN, ..s },
        ScanSpec { body_points: [0.2, 0.5, 0.8, 1.5], ..s },
    ] {
        assert!(bad.validate().is_err(), "{bad:?}");
    }
}

/// Held on one enemy the dwell adds up tick by tick and completes the scan at `dwell_s` (60 ticks of 1/60 s), on that
/// enemy; the cooldown then starts.
#[test]
fn the_dwell_adds_up_and_completes() {
    let s = spec();
    let mut st = ScanState::default();
    let ticks = (s.dwell_s / DT).round() as u32;
    for i in 1..ticks {
        assert_eq!(st.step(&s, true, Some(7), DT), None, "tick {i}");
        assert_eq!(st.target, Some(7));
    }
    assert!((st.frac(&s) - (ticks - 1) as f32 / ticks as f32).abs() < 1e-3, "{}", st.frac(&s));
    assert_eq!(st.step(&s, true, Some(7), DT), Some(7), "complete on the last tick");
    assert_eq!((st.dwell_s, st.target), (0.0, None));
    assert!((st.cooldown_s - s.cooldown_s).abs() < 1e-6 && !st.ready());
}

/// Off the target the dwell runs back down (it does not start over at once), and back on it picks up where it is; a
/// wobble only costs a little. Not active (dead, or the HOLD KEY not held): it drains the same way.
#[test]
fn the_dwell_decays_off_the_target() {
    let s = spec();
    let mut st = ScanState::default();
    for _ in 0..30 {
        st.step(&s, true, Some(7), DT);
    }
    let half = st.dwell_s;
    assert!((half - 0.5).abs() < 1e-3);
    for _ in 0..6 {
        st.step(&s, true, None, DT);
    }
    let after = st.dwell_s;
    assert!((half - after - s.decay_per_s * 0.1).abs() < 1e-3, "0.1 s off: {half} -> {after}");
    assert_eq!(st.target, Some(7), "still on the same enemy");
    st.step(&s, true, Some(7), DT);
    assert!(st.dwell_s > after, "back on: it goes on from there");
    // Not active: drains too.
    let before = st.dwell_s;
    st.step(&s, false, Some(7), DT);
    assert!(st.dwell_s < before, "the HOLD KEY let go");
    // Long enough off: empty and on nobody.
    for _ in 0..120 {
        st.step(&s, true, None, DT);
    }
    assert_eq!((st.dwell_s, st.target), (0.0, None));
    assert!(st.ready(), "no scan, no cooldown");
}

/// Another enemy in the cone does not inherit the dwell: the first one's drains, then the new one starts from 0, so
/// flicking between two never adds up to a scan.
#[test]
fn a_new_target_starts_from_nothing() {
    let s = spec();
    let mut st = ScanState::default();
    for _ in 0..50 {
        st.step(&s, true, Some(7), DT);
    }
    let mut flicked = 0;
    for i in 0..600 {
        let who = if (i / 20) % 2 == 0 { 8 } else { 7 };
        if st.step(&s, true, Some(who), DT).is_some() {
            flicked += 1;
        }
    }
    assert_eq!(flicked, 0, "flicking every 1/3 s between two enemies never scans");
    let mut st = ScanState::default();
    for _ in 0..50 {
        st.step(&s, true, Some(7), DT);
    }
    let mut ticks = 0;
    while st.target != Some(8) {
        st.step(&s, true, Some(8), DT);
        ticks += 1;
        assert!(ticks < 600);
    }
    assert!(st.dwell_s <= DT + 1e-6, "the new enemy starts from nothing: {}", st.dwell_s);
}

/// The cooldown: no dwell while it runs (even on a target), it counts down to ready, then a new scan can start.
#[test]
fn the_cooldown_blocks_the_next_scan() {
    let s = spec();
    let mut st = ScanState { cooldown_s: s.cooldown_s, ..default_state() };
    let ticks = (s.cooldown_s / DT).round() as u32;
    for _ in 0..ticks - 1 {
        assert_eq!(st.step(&s, true, Some(7), DT), None);
        assert_eq!((st.dwell_s, st.target), (0.0, None), "no dwell while it cools down");
    }
    st.step(&s, true, Some(7), DT);
    assert!(st.ready(), "{}", st.cooldown_s);
    st.step(&s, true, Some(7), DT);
    assert_eq!(st.target, Some(7), "ready: the next dwell starts");
    // The HUD's steps: whole seconds of cooldown, the dwell in DWELL_STEPS.
    let p = ScanState { dwell_s: 0.5, target: Some(3), cooldown_s: 0.0 }.progress(&s);
    assert_eq!((p.target, p.dwell, p.cooldown_s), (Some(3), DWELL_STEPS / 2, 0));
    assert!((p.frac() - 0.5).abs() < 1e-6);
    assert_eq!(ScanState { cooldown_s: 9.2, ..default_state() }.progress(&s).cooldown_s, 10);
    // A death drops the dwell; the cooldown keeps running.
    let mut dead = ScanState { dwell_s: 0.7, target: Some(3), cooldown_s: 0.0 };
    dead.drop_dwell();
    assert_eq!((dead.dwell_s, dead.target), (0.0, None));
}

fn default_state() -> ScanState {
    ScanState::default()
}

/// The cone: a body point within `cone_deg` of the aim (its radius allowed for) counts, at any range; one outside, or
/// behind, does not.
#[test]
fn the_cone_is_a_few_degrees_round_the_aim() {
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let dir = Vec3::NEG_Z;
    assert_eq!(off_aim_deg(eye, dir, Vec3::new(0.0, 1.6, -50.0), 0.0), 0.0, "dead on");
    let off = |deg: f32, dist: f32| eye + Vec3::new((deg.to_radians()).tan() * dist, 0.0, -dist);
    assert!((off_aim_deg(eye, dir, off(2.0, 200.0), 0.0) - 2.0).abs() < 1e-3, "2 degrees off at 200 m");
    assert!(off_aim_deg(eye, dir, off(5.0, 10.0), 0.3) < 5.0 - 1.0, "the body's radius counts up close");
    assert!(off_aim_deg(eye, dir, eye + Vec3::Z * 10.0, 0.3) > 170.0, "behind");
    let s = spec();
    let body = |id: u64, at: Vec3| Candidate {
        id,
        points: [0.2, 0.5, 0.75, 0.94].map(|h| at + Vec3::Y * 1.7 * h),
        radius: 0.0,
    };
    // An enemy's feet: their top body point (0.94 of 1.7 m) sits at eye height, `deg` off the aim.
    let feet = |deg: f32, dist: f32| off(deg, dist) - Vec3::Y * 1.6;
    let all = |_: Vec3, _: Vec3| true;
    // An enemy 400 m out, 1 degree off: scanned (any range).
    assert_eq!(pick_target(eye, dir, s.cone_deg, &[body(1, feet(1.0, 400.0))], all), Some(1));
    // 6 degrees off: not in the cone.
    assert_eq!(pick_target(eye, dir, s.cone_deg, &[body(1, feet(6.0, 40.0))], all), None);
    // Of two in the cone, the one nearer the crosshair.
    let two = [body(1, feet(2.5, 40.0)), body(2, feet(0.5, 90.0))];
    assert_eq!(pick_target(eye, dir, s.cone_deg, &two, all), Some(2));
}

/// The line of sight: an enemy in the cone behind a wall is not scanned; one whose head shows over it is (any body
/// point in the cone and in sight will do), and the one in sight wins over a nearer-to-the-crosshair one behind the
/// wall.
#[test]
fn the_scan_needs_a_line_of_sight() {
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let s = spec();
    let at = |x: f32, z: f32, id| Candidate {
        id,
        points: [0.2, 0.5, 0.75, 0.94].map(|h| Vec3::new(x, 1.7 * h, z)),
        radius: 0.25,
    };
    // A wall up to 1.5 m high, 20 m out, across the whole view.
    let wall = |a: Vec3, b: Vec3| {
        let t = (-20.0 - a.z) / (b.z - a.z);
        if !(0.0..=1.0).contains(&t) {
            return true;
        }
        a.y + (b.y - a.y) * t > 1.5
    };
    let hidden =
        Candidate { points: [0.1, 0.2, 0.3, 0.4].map(|h| Vec3::new(0.0, 1.7 * h, -60.0)), ..at(0.0, -60.0, 1) };
    // Looking at its hidden body from straight on: its points are under the wall's top.
    let low = (Vec3::new(0.0, 0.5, -60.0) - eye).normalize();
    assert_eq!(pick_target(eye, low, s.cone_deg, &[hidden], wall), None, "behind the wall");
    // A standing enemy's head clears the wall: scanned.
    let head = (Vec3::new(0.0, 1.6, -60.0) - eye).normalize();
    assert_eq!(pick_target(eye, head, s.cone_deg, &[at(0.0, -60.0, 2)], wall), Some(2));
    // The one in sight wins even off-centre.
    let both = [hidden, at(1.0, -60.0, 2)];
    assert_eq!(pick_target(eye, head, s.cone_deg, &both, wall), Some(2));
}

/// The readout: each part's HALO CORES and tier (DIRECTION_LOG 41), its shield left in percent, and the weight class
/// (the sum of the tiers), from `Loadout::halo_readout`.
#[test]
fn the_readout_shows_each_parts_cores_shield_and_the_weight_class() {
    let d = GameData::embedded();
    let mut l = crate::player::Loadout::default_for(&d, crate::data::Mode::Range);
    // H3 (T2) T8 (T4) A1 (T1) L0: an odd head core, a full torso, one arm core, bare legs
    let cores = crate::ZoneTable { head: 3, torso: 8, arms: 1, legs: 0 };
    let armor = d.armor.resolve(&cores);
    l.halo = HaloSpec::from_armor(&armor);
    l.weight = armor.weight_class;
    let mut state = HaloState::full(&l.halo);
    let torso_cap = l.halo.capacity[Zone::Torso];
    state.shield.torso = torso_cap * 0.25;
    state.shield.head = 0.0;
    let r = readout(&l.halo_readout(&state));
    assert_eq!(r.weight, armor.weight_class);
    assert_eq!(r.weight, d.armor.weight_class(2 + 4 + 1), "the sum of the tiers");
    for z in Zone::ALL {
        assert_eq!(r.parts[z].tier, l.halo.tiers[z], "{z:?}");
        assert_eq!(r.parts[z].cores, cores[z], "{z:?}");
    }
    assert_eq!((r.parts.head.tier, r.parts.torso.tier, r.parts.arms.tier, r.parts.legs.tier), (2, 4, 1, 0));
    assert!(torso_cap > 0.0);
    assert_eq!(r.parts.torso.left_pct, 25);
    assert_eq!(r.parts.head.left_pct, 0, "a broken head");
    assert_eq!(r.parts.arms.left_pct, 100);
    assert_eq!(r.parts.legs, ScanPart::default(), "no cores: nothing on the legs");
    let none = crate::player::Loadout { halo: HaloSpec::NONE, weight: WeightClass::None, ..l };
    let none = readout(&none.halo_readout(&HaloState::full(&HaloSpec::NONE)));
    assert!(Zone::ALL.iter().all(|z| none.parts[*z] == ScanPart::default()), "no halo: nothing on any part");
}
