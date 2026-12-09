//! The story layout's own tests (design/maps/ice_station/STORY_LAYOUT.md 3, 4, 7, 14): the places and how far apart
//! they stand, and the level with its dressing (the kit layer of `game/assets/maps/rimewell/dressing/`).

use super::data::Data;
use super::*;
use glam::Vec2;
use std::path::PathBuf;
use std::sync::OnceLock;
use vetf_sim::build_mode::layer::{self, AppliedLayer};

pub(crate) fn assets_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
}

/// The level with its dressing applied, as the game loads it, and what the layer placed.
pub(crate) fn dressed_layer() -> &'static (Level, AppliedLayer) {
    static L: OnceLock<(Level, AppliedLayer)> = OnceLock::new();
    L.get_or_init(|| {
        let root = assets_root();
        let mut level = build().expect("RIMEWELL builds");
        let doc = layer::load_base(&root, MAP_ID).expect("the dressing loads").expect("RIMEWELL has a dressing");
        let data = vetf_sim::build_mode::BuilderData::embedded();
        let applied = layer::apply_to_level(&mut level, &doc, &data, &root).expect("the dressing applies");
        (level, applied)
    })
}

pub(crate) fn dressed() -> &'static Level {
    &dressed_layer().0
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    Vec2::new(a.0, a.1).distance(Vec2::new(b.0, b.1))
}

/// How far `p` is from a place: from its edge for a big place (its half size), from its middle for a small one.
fn to_place(p: (f32, f32), pl: &super::data::Place) -> f32 {
    match pl.half {
        Some((hx, hy)) => {
            let d = Vec2::new((p.0 - pl.at.0).abs() - hx, (p.1 - pl.at.1).abs() - hy).max(Vec2::ZERO);
            d.length()
        }
        None => dist(p, pl.at),
    }
}

/// STORY_LAYOUT 3: every in-use road and every drifted track passes a place every 150 m; nowhere on the map is
/// further than `nowhere_further_m` from one.
#[test]
fn every_route_passes_a_place_and_nowhere_is_empty() {
    let d = Data::embedded();
    let s = &d.story;
    let mut bad = Vec::new();
    for r in &d.terrain.roads {
        for w in r.line.windows(2) {
            let n = dist(w[0], w[1]).ceil() as usize;
            for k in 0..=n {
                let f = k as f32 / n as f32;
                let p = (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
                let near = s.places.iter().map(|pl| to_place(p, pl)).fold(f32::INFINITY, f32::min);
                if near > s.route_place_within_m {
                    bad.push(format!("{} at ({:.0}, {:.0}): {near:.0} m from any place", r.name, p.0, p.1));
                    break;
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let (mut far, mut at) = (0.0f32, (0.0, 0.0));
    let mut y = 110.0;
    while y < 790.0 {
        let mut x = 20.0;
        while x < 950.0 {
            let near = s.places.iter().map(|pl| dist((x, y), pl.at)).fold(f32::INFINITY, f32::min);
            if near > far {
                (far, at) = (near, (x, y));
            }
            x += 10.0;
        }
        y += 10.0;
    }
    eprintln!("the emptiest spot: {at:?}, {far:.0} m from the nearest place");
    assert!(far <= s.nowhere_further_m, "{at:?} is {far:.0} m from any place");
}

/// STORY_LAYOUT 3: the small places stand apart (60 m between two of them, but the pairs the layout puts together
/// on purpose), none stands in a deliberate long lane, and no kind of place comes more than three times.
#[test]
fn the_small_places_stand_apart_and_clear_of_the_lanes() {
    let d = Data::embedded();
    let s = &d.story;
    let small: Vec<_> = s.places.iter().filter(|p| p.half.is_none()).collect();
    assert_eq!(small.len(), 21);
    let mut bad = Vec::new();
    for a in &small {
        for b in &s.places {
            // between two small places (a small place may stand at a big one: the valve hut by the Stilts)
            if b.half.is_some() || b.id <= a.id {
                continue;
            }
            let pair = s.close_pairs.iter().any(|(p, q)| (*p == a.id && *q == b.id) || (*p == b.id && *q == a.id));
            let gap = to_place(a.at, b);
            if gap < s.small_apart_m && !pair {
                bad.push(format!("{} is {gap:.0} m from {}", a.name, b.name));
            }
        }
        for (p, q) in &s.lanes {
            let (p, q, v) = (Vec2::from(*p), Vec2::from(*q), Vec2::from(a.at));
            let t = ((v - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0);
            let off = v.distance(p + (q - p) * t);
            if off < s.lane_clear_m {
                bad.push(format!("{} stands {off:.0} m off the lane {p} to {q}", a.name));
            }
        }
        // on its own ground: the shelf or the sea ice, not the cliff's face
        let g = ground::height(a.at.0, a.at.1);
        if g > 0.5 && g < ground::SHELF - 2.0 {
            bad.push(format!("{} stands on the cliff's face (z {g:.1})", a.name));
        }
    }
    let mut kinds = std::collections::BTreeMap::new();
    for p in &small {
        *kinds.entry(p.kind.as_str()).or_insert(0usize) += 1;
    }
    for (k, n) in kinds {
        if n > s.max_per_kind {
            bad.push(format!("{n} places of the kind \"{k}\""));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A tool for placing things by hand: `RW_POINTS="x,y;x,y" cargo test -p vetf_map_rimewell heights_of -- --ignored
/// --nocapture` prints the ground's height at each point.
#[test]
#[ignore]
fn heights_of() {
    let a = &dressed_layer().1;
    eprintln!("{} kit pieces, {} solids, problems: {:?}", a.kit.len(), a.kit_solids.len(), a.kit_problems);
    for s in a.kit_solids.iter().take(12) {
        let b = &dressed().world.brushes[s.brush];
        eprintln!("  {}: {:?} to {:?}", s.id, b.min, b.max);
    }
    for p in std::env::var("RW_POINTS").unwrap_or_default().split(';').filter(|p| !p.is_empty()) {
        let mut v = p.split(',').map(|n| n.trim().parse::<f32>().expect("a number"));
        let (x, y) = (v.next().unwrap(), v.next().unwrap());
        eprintln!(
            "({x}, {y}): ground {:.2}, top {:.2}",
            ground::height(x, y),
            crate::maps::test_util::surface_below(dressed(), design(x, y, ground::height(x, y) + 9.0))
        );
    }
}

// ---------------------------------------------------------------------------------------------- the lifts

mod lifts {
    use super::super::data::{Breaker, Data};
    use super::super::movers::{self, End, lift_at, lift_brushes};
    use super::super::power::{PowerLog, Throw};
    use crate::raid_clock::RaidTime;

    const HZ: f32 = 60.0;
    /// The tests that set the lifts' shared power log take turns.
    static LOG: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn log(throws: &[(f32, Breaker)]) -> PowerLog {
        PowerLog { throws: throws.iter().map(|&(s, to)| Throw { tick: (s * HZ) as u32, to }).collect() }
    }

    /// STORY_LAYOUT 6.1: with no power both lifts stand where the raid finds them, the Pier Lift at the bottom with
    /// its load, the Slump Hoist at the top.
    #[test]
    fn without_power_the_lifts_stand_where_they_start() {
        let d = Data::embedded();
        assert_eq!(d.power.start, Breaker::Off, "the raid starts dark");
        let none = PowerLog::default();
        for t in [0.0, 30.0, 600.0, 1800.0] {
            let pier = lift_at(&d.lifts[0], t, &none, HZ, &d.power);
            let hoist = lift_at(&d.lifts[1], t, &none, HZ, &d.power);
            assert_eq!((pier.z, pier.at, pier.powered), (d.lifts[0].bottom_z, Some(End::Bottom), false));
            assert_eq!((hoist.z, hoist.at, hoist.powered), (d.lifts[1].top_z, Some(End::Top), false));
        }
    }

    /// The cycles: the Pier Lift 60 s (18 s open, 12 s travel), the Slump Hoist 30 s (7 s open, 8 s travel), counted
    /// from the moment the power reaches FULL; the horn sounds before each leg.
    #[test]
    fn on_full_power_the_lifts_cycle_from_the_moment_it_is_full() {
        let d = Data::embedded();
        let on = log(&[(100.0, Breaker::Full)]);
        let t0 = 100.0 + d.power.spin_up_s;
        for (l, cycle) in [(&d.lifts[0], 60.0), (&d.lifts[1], 30.0)] {
            let travel = (l.top_z - l.bottom_z) / l.speed_mps;
            assert!((2.0 * (l.open_s + travel) - cycle).abs() < 1e-3, "{}: a {cycle} s cycle", l.name);
            let at = |s: f32| lift_at(l, t0 + s, &on, HZ, &d.power);
            let start = at(-0.5);
            assert!(!start.powered && start.at.is_some(), "{}: nothing moves while the grid spins up", l.name);
            let (z0, z1) = (start.z, if start.z == l.bottom_z { l.top_z } else { l.bottom_z });
            assert_eq!(at(0.1).open_at, start.at);
            assert!(
                !at(l.open_s - l.horn_lead_s - 0.2).horn && at(l.open_s - l.horn_lead_s + 0.2).horn,
                "{}: the horn",
                l.name
            );
            let mid = at(l.open_s + travel / 2.0);
            assert!(
                (mid.z - (z0 + z1) / 2.0).abs() < 0.05 && mid.open_at.is_none(),
                "{}: half way at {}",
                l.name,
                mid.z
            );
            assert!((at(l.open_s + travel + 1.0).z - z1).abs() < 1e-3);
            assert!(at(l.open_s + travel + 1.0).open_at.is_some());
            assert!((at(cycle + 1.0).z - z0).abs() < 1e-3, "{}: back after a cycle", l.name);
            assert!((at(cycle * 7.0 + l.open_s + travel + 1.0).z - z1).abs() < 1e-3);
            // its speed never exceeds the data's
            let mut last = at(0.0).z;
            for k in 1..(cycle * 60.0) as u32 {
                let z = at(k as f32 / 60.0).z;
                assert!((z - last).abs() <= l.speed_mps / 60.0 + 1e-3, "{}: a jump of {} m", l.name, z - last);
                last = z;
            }
        }
    }

    /// A throw to OFF: the car finishes its leg and stays; with power again it goes on from there.
    #[test]
    fn a_power_cut_lets_the_leg_finish_and_the_car_stay() {
        let d = Data::embedded();
        let l = &d.lifts[0];
        let t0 = 10.0 + d.power.spin_up_s;
        // cut 5 s into the first leg up
        let cut = t0 + l.open_s + 5.0;
        let off = log(&[(10.0, Breaker::Full), (cut, Breaker::Off)]);
        let at = |t: f32| lift_at(l, t, &off, HZ, &d.power);
        assert!((at(cut + 2.0).z - 7.0).abs() < 0.05, "it goes on up: {}", at(cut + 2.0).z);
        assert!(!at(cut + 2.0).powered);
        for t in [cut + 8.0, cut + 60.0, cut + 900.0] {
            assert_eq!((at(t).z, at(t).at), (l.top_z, Some(End::Top)), "it stays at the top");
        }
        // cut while it stands open at the bottom: it never leaves
        let early = log(&[(10.0, Breaker::Full), (t0 + 4.0, Breaker::Off)]);
        assert_eq!(lift_at(l, t0 + 300.0, &early, HZ, &d.power).at, Some(End::Bottom));
        // power again later: the cycle starts from the top
        let again = cut + 200.0;
        let back = log(&[(10.0, Breaker::Full), (cut, Breaker::Off), (again, Breaker::Full)]);
        let t1 = again + d.power.spin_up_s;
        let p = lift_at(l, t1 + 1.0, &back, HZ, &d.power);
        assert_eq!((p.z, p.open_at, p.powered), (l.top_z, Some(End::Top), true));
        let p = lift_at(l, t1 + l.open_s + 6.0, &back, HZ, &d.power);
        assert!((p.z - 6.0).abs() < 0.05, "on its way down: {}", p.z);
    }

    /// The pieces: always the same number in the same order; a landing's gate is shut whenever the car is away, so
    /// nobody walks into the shaft or under the car; the kit car is drawn where the deck is.
    #[test]
    fn the_gates_are_shut_while_the_car_is_away() {
        let d = Data::embedded();
        let on = log(&[(0.0, Breaker::Full)]);
        for l in &d.lifts {
            let travel = (l.top_z - l.bottom_z) / l.speed_mps;
            let n = lift_brushes(l, &lift_at(l, 0.0, &on, HZ, &d.power)).len();
            let mut t = 0.0;
            while t < 200.0 {
                let pose = lift_at(l, t, &on, HZ, &d.power);
                let b = lift_brushes(l, &pose);
                assert_eq!(b.len(), n, "{} at {t}", l.name);
                let (top_gate, bottom_gate) = (&b[n - 2], &b[n - 1]);
                assert_eq!(
                    top_gate.min.y > -100.0,
                    pose.at != Some(End::Top) || pose.open_at.is_none(),
                    "{} top gate at {t}",
                    l.name
                );
                assert_eq!(bottom_gate.min.y > -100.0, pose.at != Some(End::Bottom), "{} bottom gate at {t}", l.name);
                assert!((b[0].max.y - pose.z).abs() < 1e-4, "the deck's top is the pose");
                t += 0.25;
            }
            let _ = travel;
        }
        // the kit car's pose and the collision agree, tick by tick
        let _turn = LOG.lock().unwrap_or_else(|e| e.into_inner());
        movers::set_power_log(on.clone());
        let l = &d.lifts[0];
        for tick in [0u32, 600, 1200, 1500, 1800, 2400] {
            let raid = RaidTime { tick, hz: 60.0, seed: 0 };
            let pose = movers::kit_pose(&l.id, &raid).expect("the Pier Lift's car");
            let z = lift_at(l, tick as f32 / 60.0, &on, HZ, &d.power).z;
            assert!((pose.offset.y - (z - l.bottom_z)).abs() < 1e-4);
            let (b, moved) = movers::scripted_at(&raid).expect("movers");
            assert_eq!(b.len(), moved.len());
            assert!((b[0].max.y - z).abs() < 1e-4);
            assert!(moved[0].y.abs() <= l.speed_mps / 60.0 + 1e-4);
        }
        movers::set_power_log(PowerLog::default());
        assert!(movers::kit_pose("nothing", &RaidTime::default()).is_none());
    }

    /// A rider is carried: standing on the Pier Lift's deck through a whole leg, the real controller ends on the
    /// apron's level.
    #[test]
    fn the_pier_lift_carries_a_rider_to_the_apron() {
        use crate::movement::MoveState;
        let d = Data::embedded();
        let l = &d.lifts[0];
        let data = vetf_sim::data::GameData::embedded();
        let mods = crate::movement::MoveModifiers::unarmored(&data);
        let on = log(&[(0.0, Breaker::Full)]);
        let _turn = LOG.lock().unwrap_or_else(|e| e.into_inner());
        movers::set_power_log(on);
        let mut level = super::super::build().expect("RIMEWELL builds");
        let base = level.world.brushes.len();
        let spin = d.power.spin_up_s;
        let mut st = MoveState::spawn(
            crate::maps::design(l.at.0 + 2.5, l.at.1, l.bottom_z + 0.01),
            data.movement.jetpack.fuel_s,
        );
        let ticks = ((spin + l.open_s + (l.top_z - l.bottom_z) / l.speed_mps + 2.0) * 60.0) as u32;
        for tick in 0..ticks {
            let (brushes, moved) = movers::scripted_at(&RaidTime { tick, hz: 60.0, seed: 0 }).unwrap();
            level.world.brushes.truncate(base);
            // carried by what it stands on: the deck's own movement
            let on_deck = (st.pos.y - brushes[0].max.y).abs() < 0.1;
            level.world.brushes.extend(brushes);
            if on_deck {
                st.pos += moved[0];
            }
            let input = crate::input::InputFrame::default();
            crate::movement::step(&data, &level, &mut st, &input, &mods, 1.0 / 60.0);
        }
        movers::set_power_log(PowerLog::default());
        assert!((st.pos.y - l.top_z).abs() < 0.1, "the rider is at {}", st.pos);
    }
}

// ---------------------------------------------------------------------------------------------- nests and drifts

/// STORY_LAYOUT 4: every nest is a place to stand; its cone (the way it faces, its half angle, its reach) holds at
/// most two big places; and no nest sees an always-open extract (X1, X2): nobody camps the way out from a perch.
#[test]
fn the_nests_see_a_slice_and_never_an_open_extract() {
    let d = Data::embedded();
    let s = &d.story;
    let l = dressed();
    assert_eq!(s.nests.len(), 9);
    let mut bad = Vec::new();
    for n in &s.nests {
        let eye = design(n.eye.0, n.eye.1, n.eye.2);
        let t = l.world.trace_box(eye, eye - glam::Vec3::Y * 4.0, glam::Vec3::ZERO);
        let under = eye.y - t.end.y;
        if !t.hit() || t.start_solid || !(1.2..=2.2).contains(&under) {
            bad.push(format!("{} {}: its eye is {under:.2} m over what is under it", n.id, n.name));
        }
        let facing = Vec2::from_angle(n.facing_deg.to_radians());
        let in_cone = |p: (f32, f32)| {
            let v = Vec2::new(p.0 - n.eye.0, p.1 - n.eye.1);
            v.length() <= n.range_m && v.normalize_or_zero().dot(facing) >= n.half_deg.to_radians().cos()
        };
        // (the place the nest itself stands in is not one it looks at)
        let stands_in = |p: &super::data::Place| {
            p.half.is_some_and(|h| (n.eye.0 - p.at.0).abs() <= h.0 && (n.eye.1 - p.at.1).abs() <= h.1)
        };
        let held: Vec<&str> = s
            .places
            .iter()
            .filter(|p| p.half.is_some() && !stands_in(p) && in_cone(p.at))
            .map(|p| p.name.as_str())
            .collect();
        if held.len() > s.nest_max_places {
            bad.push(format!("{} {} holds {} big places: {held:?}", n.id, n.name, held.len()));
        }
        for x in d.features.extracts.iter().filter(|x| x.id == "X1" || x.id == "X2") {
            // inside the nest's own cone and reach (the layout's measure of what a nest covers)
            if !in_cone((x.at.0, x.at.1)) {
                continue;
            }
            let to = design(x.at.0, x.at.1, x.at.2 + 1.2);
            let far = eye.distance(to);
            let t = l.world.trace_box(eye, to, glam::Vec3::ZERO);
            if !t.hit() || t.fraction > 0.995 {
                bad.push(format!("{} {} sees {} at {far:.0} m", n.id, n.name, x.id));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// STORY_LAYOUT 9: no free-standing drift. Every snow drift is a lee drift (a `lee_of` rule's, behind a kit piece)
/// or lies in the lee of something the level has built: within 26 m upwind of it there is something to drift behind.
#[test]
fn no_drift_stands_free() {
    let d = Data::embedded();
    let (l, applied) = dressed_layer();
    // the way the wind comes from, as a design direction
    let upwind = Vec2::from_angle((270.0 - d.story.wind_from_deg + 180.0).to_radians());
    let mut n = 0;
    let mut bad = Vec::new();
    for p in applied.kit.iter().filter(|p| p.kit == "snow_drift") {
        n += 1;
        if applied.rules.iter().any(|r| r.tool == "lee_of" && p.id.starts_with(&format!("{}#", r.id))) {
            continue;
        }
        let at = p.pivot();
        let from = design(at[0] as f32, at[1] as f32, at[2] as f32 + 1.6);
        let to = from + glam::Vec3::new(upwind.x, 0.0, -upwind.y) * 26.0;
        // (the level without the drift's own box: start past it)
        let start = from + (to - from).normalize() * (p.size[0].max(p.size[1]) * 0.5 + 0.3);
        // (at head height and at a floor's height: the Stilts' modules stand clear of the ground)
        let hit = [0.0, 3.5].iter().any(|up| {
            let lift = glam::Vec3::Y * *up;
            build_level().world.trace_box(start + lift, to + lift, glam::Vec3::new(0.2, 0.2, 0.2)).hit()
        });
        if !hit {
            bad.push(format!("{} at ({:.0}, {:.0}) has nothing upwind of it", p.id, at[0], at[1]));
        }
    }
    let _ = l;
    assert!(n >= 10, "{n} drifts");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // and no rule scatters drifts
    for r in &applied.rules {
        if r.tool == "scatter" {
            let drifts =
                applied.kit.iter().filter(|p| p.id.starts_with(&format!("{}#", r.id)) && p.kit == "snow_drift").count();
            assert_eq!(drifts, 0, "the scatter {} places drifts", r.id);
        }
    }
}

/// The level as built, without its dressing.
fn build_level() -> &'static Level {
    static L: OnceLock<Level> = OnceLock::new();
    L.get_or_init(|| build().expect("RIMEWELL builds"))
}

/// The dressing itself: nothing the check refuses (no man-made scatter, no draft piece, no blocked route), no piece
/// the placing had a problem with, and every small place of the layout has its cluster with a purpose and a story.
#[test]
fn the_dressing_is_clean_and_every_small_place_is_built() {
    vetf_sim::maps::registry::register(&DEF);
    let report = vetf_sim::kit::check::check_map(&assets_root(), MAP_ID).expect("the check runs");
    let errors: Vec<String> =
        report.diagnostics.iter().map(|d| format!("{} {:?}: {}", d.code, d.item_id, d.message)).collect();
    assert!(report.ok && errors.is_empty(), "{}", errors.join("\n"));
    let (_, applied) = dressed_layer();
    assert!(applied.kit_problems.is_empty(), "{:?}", applied.kit_problems);
    let d = Data::embedded();
    for p in d.story.places.iter().filter(|p| p.half.is_none() && p.id != "p18") {
        let r = applied
            .rules
            .iter()
            .find(|r| r.id.starts_with(&format!("{}_", p.id)))
            .unwrap_or_else(|| panic!("{} ({}) has no cluster", p.name, p.id));
        assert!(r.tool == "cluster" && r.purpose.is_some() && r.placed >= 2, "{}: {r:?}", p.name);
    }
    // the Cargo Lines are grids with gaps
    for k in 1..=4 {
        let r = applied.rules.iter().find(|r| r.id == format!("cargo_line_{k}")).expect("a cargo line");
        assert!(r.tool == "grid" && r.placed >= 3 && r.placed < r.candidates, "{r:?}");
    }
}

// ---------------------------------------------------------------------------------------------- the train

mod train {
    use super::*;
    use crate::raid_clock::RaidTime;
    use movers::train as tr;

    /// The round is the haul loop at the train's speed plus its two waits; it waits at each stop for its time and
    /// never jumps.
    #[test]
    fn the_train_goes_round_the_haul_loop_and_waits_at_its_stops() {
        let d = Data::embedded();
        let t = &d.train;
        let (len, round) = (tr::loop_m(t), tr::round_s(t));
        assert!((1300.0..1420.0).contains(&len), "{len}");
        assert!((round - (len / t.speed_mps + 40.0)).abs() < 0.01, "{round}");
        assert_eq!(tr::nose_at(t, 0.0), (0.0, true));
        assert!(tr::nose_at(t, 24.9).1 && !tr::nose_at(t, 25.1).1);
        let (mut waited, mut prev) = (0.0, tr::nose_at(t, 0.0).0);
        let dt = 0.05;
        for k in 1..(round / dt) as u32 {
            let (s, waiting) = tr::nose_at(t, k as f32 * dt);
            assert!(s >= prev - 1e-3 && s - prev <= t.speed_mps * dt + 1e-3, "{prev} to {s}");
            waited += if waiting { dt } else { 0.0 };
            prev = s;
        }
        assert!((waited - 40.0).abs() < 0.5, "{waited}");
        // a round later it is where it was
        let (a, b) = (tr::car_pose(t, 2, tr::nose_at(t, 100.0).0), tr::car_pose(t, 2, tr::nose_at(t, 100.0 + round).0));
        assert!(a.0.distance(b.0) < 0.05, "{a:?} {b:?}");
    }

    /// The dressing holds one kit piece a car, by its mover id, placed where the movers think it is placed.
    #[test]
    fn the_trains_pieces_stand_on_the_siding_the_movers_count_from() {
        let d = Data::embedded();
        let (_, applied) = dressed_layer();
        for k in 0..d.train.cars.len() {
            let p = applied.kit.iter().find(|p| p.id == format!("train_{k}")).expect("the car's piece");
            let (at, yaw) = tr::placed(&d.train, k);
            let pv = p.pivot();
            assert!(
                Vec2::new(pv[0] as f32, pv[1] as f32).distance(at.truncate()) < 0.05,
                "train_{k} at {pv:?}, not {at}"
            );
            // its length (+X) points the way the movers count its heading from
            let x = p.design_matrix().transform_vector3(glam::DVec3::X).truncate().normalize();
            assert!(x.as_vec2().distance(Vec2::from_angle(yaw)) < 0.01, "train_{k} points {x}");
            assert!(movers::kit_pose(&format!("rw_train_{k}"), &RaidTime { tick: 0, hz: 60.0, seed: 0 }).is_some());
        }
        assert!(movers::kit_pose("rw_train_9", &RaidTime { tick: 0, hz: 60.0, seed: 0 }).is_none());
    }

    /// Nothing of the level or its dressing stands in the train's way anywhere on its round.
    #[test]
    fn the_haul_loop_is_clear_for_the_train() {
        let d = Data::embedded();
        let t = &d.train;
        let l = dressed();
        let mut bad: Vec<String> = Vec::new();
        let mut s = 0.0;
        while s < tr::loop_m(t) {
            for b in tr::brushes(t, s) {
                let (c, half) = ((b.min + b.max) * 0.5, (b.max - b.min) * 0.5);
                // (over the ground's own rise under a box)
                let lift = glam::Vec3::Y * 0.45;
                let tag = format!("near ({:.0}, {:.0})", (c.x / 10.0).round() * 10.0, (-c.z / 10.0).round() * 10.0);
                if !l.world.box_free(c + lift, half - lift) && !bad.contains(&tag) {
                    bad.push(tag);
                }
            }
            s += 1.0;
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// A player standing on the road when the train comes is pushed out of its way, never run through; and one
    /// standing on a sledge's load rides it.
    #[test]
    fn the_train_pushes_a_player_off_the_road_and_carries_a_rider() {
        vetf_sim::maps::registry::register(&DEF);
        let d = Data::embedded();
        let t = &d.train;
        let data = vetf_sim::data::GameData::embedded();
        let mods = crate::movement::MoveModifiers::unarmored(&data);
        let level = build().expect("RIMEWELL builds");
        // 30 m down the road from the first stop: the train leaves at 25 s and is there 6 s later
        let (stand, _) = tr::on_loop(t, 30.0);
        let start = crate::maps::design(stand.x, stand.y, ground::height(stand.x, stand.y) + 0.05);
        let mut walker = crate::movement::MoveState::spawn(start, data.movement.jetpack.fuel_s);
        // the rider starts on the third car's load, at the stop
        let (car, _) = tr::car_pose(t, 2, 0.0);
        let mut rider = crate::movement::MoveState::spawn(
            crate::maps::design(car.x, car.y, car.z + t.cars[2].2 + 0.05),
            data.movement.jetpack.fuel_s,
        );
        let input = crate::input::InputFrame::default();
        let half = glam::Vec3::new(0.3, 0.9, 0.3);
        for tick in 0..(45 * 60) {
            level.pose_raid(RaidTime { tick, hz: 60.0, seed: 0 });
            crate::movement::step(&data, &level, &mut walker, &input, &mods, 1.0 / 60.0);
            crate::movement::step(&data, &level, &mut rider, &input, &mods, 1.0 / 60.0);
            if tick % 6 == 0 {
                let c = walker.pos + glam::Vec3::Y * 1.0;
                for b in movers::brushes_at(&RaidTime { tick, hz: 60.0, seed: 0 }).iter().rev().take(20) {
                    let deep = (c - half * 0.5).cmplt(b.max).all() && (c + half * 0.5).cmpgt(b.min).all();
                    assert!(!deep, "the train runs through the walker at tick {tick}: {}", walker.pos);
                }
            }
        }
        assert!(walker.pos.distance(start) > 1.0, "the walker was not moved: {}", walker.pos);
        let nose = tr::nose_at(t, 45.0).0;
        let (car_now, _) = tr::car_pose(t, 2, nose);
        let rode = Vec2::new(rider.pos.x, -rider.pos.z).distance(car_now.truncate());
        assert!(nose > 90.0 && rode < 4.0, "the rider is {rode} m from its sledge ({})", rider.pos);
    }
}

/// The Assay Gate's scanner arch is the foot lane through the yard's east fence: a player walks through it, and
/// cannot pass the fence a few metres to either side of the gate.
#[test]
fn the_scanner_arch_is_the_way_through_the_assay_gate() {
    let l = dressed();
    let data = vetf_sim::data::GameData::embedded();
    let mods = crate::movement::MoveModifiers::unarmored(&data);
    let walk = |y: f32| {
        let mut st = crate::movement::MoveState::spawn(
            design(596.0, y, ground::height(596.0, y) + 0.05),
            data.movement.jetpack.fuel_s,
        );
        // west, for six seconds
        let input =
            crate::input::InputFrame { movement: Vec2::Y, yaw: std::f32::consts::FRAC_PI_2, ..Default::default() };
        for _ in 0..360 {
            crate::movement::step(&data, l, &mut st, &input, &mods, 1.0 / 60.0);
        }
        st.pos.x
    };
    assert!(walk(387.65) < 586.0, "through the arch: stopped at x {}", walk(387.65));
    assert!(walk(398.0) > 590.0, "the fence north of the gate lets a walker through");
    assert!(walk(372.0) > 590.0, "the fence south of the gate lets a walker through");
}
