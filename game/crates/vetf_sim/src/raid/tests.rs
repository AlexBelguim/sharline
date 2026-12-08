//! The raid's rules: every extract kind opening and closing, a player leaving at an open extract and not at a shut one,
//! capacity, uses and recharge, the switch log (the host's rules, the holds), and builder markers as extracts. The
//! maps' own plans and gates, the switch log's round trip and the containers that ride movers are tested on the real
//! maps in `vetf_maps` (`raid_tests.rs`).

use super::maps;
use super::switches::{Holder, Holds, Refusal, SwitchDef, SwitchKind, SwitchLog};
use super::*;

const DT: f32 = 1.0 / 60.0;

fn log() -> SwitchLog {
    SwitchLog::default()
}

fn world(log: &SwitchLog) -> World<'_> {
    World { switches: log, seed: 7 }
}

/// A plan of one extract of `kind` at the origin (radius 3, stand 5 s).
fn one(kind: ExtractKind) -> RaidPlan {
    let mut p = RaidPlan::new("test");
    let mut x = ExtractDef::new("X", "TEST", Vec3::ZERO, 3.0);
    x.stand_s = 5.0;
    x.kind = kind;
    p.extracts.push(x);
    p
}

fn player(id: u64, feet: Vec3) -> RaidPlayer {
    RaidPlayer { id, feet, side: None, alive: true, backpack: true, items: vec![], upgrades: vec![] }
}

fn open_at(p: &RaidPlan, t: f32, log: &SwitchLog) -> bool {
    RaidRun::new(p).statuses(p, t, &world(log))[0].open
}

/// Runs `players` from `t0` for `secs`; returns the run and every event.
fn run(p: &RaidPlan, players: &[RaidPlayer], t0: f32, secs: f32, log: &SwitchLog) -> (RaidRun, Vec<RaidEvent>) {
    let mut r = RaidRun::new(p);
    let mut ev = Vec::new();
    let n = (secs / DT).round() as u32;
    for i in 1..=n {
        ev.extend(r.step(p, t0 + i as f32 * DT, DT, players, &world(log)));
    }
    (r, ev)
}

// ---------------------------------------------------------------------------------------------- the kinds

#[test]
fn always_open_extract_takes_a_player_after_the_stand_time() {
    let p = one(ExtractKind::Always);
    let (r, ev) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 4.9, &log());
    assert!(!r.is_out(1), "not before 5 s");
    assert!(matches!(ev[0], RaidEvent::Started { player: 1, extract: 0 }));
    let (r, ev) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 5.1, &log());
    assert!(r.is_out(1), "out after standing 5 s");
    assert!(ev.iter().any(|e| matches!(e, RaidEvent::Extracted { player: 1, extract: 0, item: None })));
    assert_eq!(r.used[0], 1);
}

#[test]
fn a_shut_extract_takes_nobody_and_outside_the_volume_nothing_counts() {
    let mut p = one(ExtractKind::Timed { windows: vec![(100.0, 200.0)] });
    let (r, ev) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 30.0, &log());
    assert!(!r.is_out(1) && ev.is_empty(), "shut before its window");
    let (r, _) = run(&p, &[player(1, Vec3::ZERO)], 100.0, 6.0, &log());
    assert!(r.is_out(1), "open in its window");
    // outside the radius, under or over the volume
    for feet in [Vec3::new(3.5, 0.0, 0.0), Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 4.0)] {
        let (r, _) = run(&p, &[player(1, feet)], 100.0, 6.0, &log());
        assert!(!r.is_out(1), "{feet} is outside");
    }
    // a box volume
    p.extracts[0].half_xy = Some((5.0, 1.0));
    let (r, _) = run(&p, &[player(1, Vec3::new(4.5, 0.0, 0.0))], 100.0, 6.0, &log());
    assert!(r.is_out(1), "inside the box's long side");
    let (r, _) = run(&p, &[player(1, Vec3::new(0.0, 1.5, 0.0))], 100.0, 6.0, &log());
    assert!(!r.is_out(1), "outside its short side");
}

#[test]
fn stepping_out_or_the_extract_shutting_cancels_the_countdown() {
    let p = one(ExtractKind::Timed { windows: vec![(0.0, 3.0)] });
    let (r, ev) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 6.0, &log());
    assert!(!r.is_out(1), "it shut at 3 s, before the 5 s stand");
    assert!(ev.iter().any(|e| matches!(e, RaidEvent::Cancelled { player: 1, .. })));
    // the dead stop counting down
    let mut r = RaidRun::new(&p);
    let l = log();
    r.step(&p, DT, DT, &[player(1, Vec3::ZERO)], &world(&l));
    let mut dead = player(1, Vec3::ZERO);
    dead.alive = false;
    let ev = r.step(&p, 2.0 * DT, DT, &[dead], &world(&l));
    assert_eq!(ev, vec![RaidEvent::Cancelled { player: 1, extract: 0 }]);
    assert!(r.standing.is_empty());
}

#[test]
fn once_per_raid_and_no_backpack_extracts_spend_their_uses() {
    let p = one(ExtractKind::OncePerRaid);
    let (r, _) = run(&p, &[player(1, Vec3::ZERO), player(2, Vec3::new(1.0, 0.0, 0.0))], 0.0, 6.0, &log());
    assert_eq!(r.out.len(), 1, "one use: the first by id leaves (both started together, capacity any)");
    let l = log();
    assert!(!p.status(0, &r, 6.0, &world(&l), &|_| false).open, "spent");
    assert_eq!(p.status(0, &r, 6.0, &world(&l), &|_| false).uses_left, Some(0));

    let mut p = one(ExtractKind::NoBackpack);
    p.extracts[0].uses = 2;
    let (r, _) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 6.0, &log());
    assert!(!r.is_out(1), "a backpack keeps them out");
    let mut light = player(1, Vec3::ZERO);
    light.backpack = false;
    let (r, _) = run(&p, &[light], 0.0, 6.0, &log());
    assert!(r.is_out(1), "without one they leave");
    assert_eq!(p.status(0, &r, 6.0, &world(&l), &|_| false).uses_left, Some(1));
}

#[test]
fn capacity_keeps_the_next_player_waiting_and_recharge_shuts_it_after_a_use() {
    let mut p = one(ExtractKind::Always);
    p.extracts[0].capacity = 1;
    let players = [player(1, Vec3::ZERO), player(2, Vec3::new(1.0, 0.0, 0.0))];
    let (r, ev) = run(&p, &players, 0.0, 5.5, &log());
    assert!(r.is_out(1) && !r.is_out(2));
    assert_eq!(ev.iter().filter(|e| matches!(e, RaidEvent::Full { player: 2, .. })).count(), 1, "said once");
    let (r, _) = run(&p, &players, 0.0, 11.0, &log());
    assert!(r.is_out(2), "player 2 counts down once player 1 is out");

    let mut p = one(ExtractKind::Always);
    p.extracts[0].recharge_s = 30.0;
    let (r, _) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 5.5, &log());
    let l = log();
    assert!(!p.status(0, &r, 20.0, &world(&l), &|_| false).open, "recharging");
    assert!(p.status(0, &r, 40.0, &world(&l), &|_| false).open, "recharged");
}

#[test]
fn a_side_extract_serves_only_its_side() {
    let mut p = one(ExtractKind::Always);
    p.extracts[0].for_side = Some(Team::A);
    let mut b = player(1, Vec3::ZERO);
    b.side = Some(Team::B);
    assert!(!run(&p, &[b.clone()], 0.0, 6.0, &log()).0.is_out(1));
    b.side = Some(Team::A);
    assert!(run(&p, &[b], 0.0, 6.0, &log()).0.is_out(1));
}

/// DIRECTION_LOG 61: an extract that needs a frame upgrade refuses a player without it (said once, naming it) and
/// takes one with it; the zone stays usable for the one who has it while the other stands there too.
#[test]
fn an_upgrade_extract_refuses_frames_without_it() {
    let mut p = one(ExtractKind::Always);
    p.extracts[0].requires_upgrade = Some("deep_seal".into());
    let (r, ev) = run(&p, &[player(1, Vec3::ZERO)], 0.0, 6.0, &log());
    assert!(!r.is_out(1), "no upgrade, no way out");
    let said: Vec<_> = ev.iter().filter(|e| matches!(e, RaidEvent::NeedsUpgrade { .. })).collect();
    assert_eq!(said, vec![&RaidEvent::NeedsUpgrade { player: 1, extract: 0, upgrade: "deep_seal".into() }], "once");
    let mut sealed = player(2, Vec3::new(1.0, 0.0, 0.0));
    sealed.upgrades.push("deep_seal".into());
    let (r, _) = run(&p, &[player(1, Vec3::ZERO), sealed], 0.0, 6.0, &log());
    assert!(r.is_out(2) && !r.is_out(1), "the upgraded frame leaves, the other stays");
    // raid.ron can set (or clear) it
    let mut x = p.extracts[0].clone();
    x.apply(&super::data::ExtractOverride { requires_upgrade: Some(String::new()), ..Default::default() });
    assert_eq!(x.requires_upgrade, None);
}

#[test]
fn a_switch_extract_opens_after_its_delay_for_its_time() {
    let mut p = one(ExtractKind::Switch { switch: "S".into(), delay_s: 10.0, open_s: Some(20.0) });
    p.switches.push(SwitchDef::new("S", "S", "Press", (50.0, 0.0, 0.0), 2.0, 1.0, SwitchKind::Button));
    let mut l = log();
    assert!(!open_at(&p, 5.0, &l), "shut before any press");
    l.press(&p.switches[0], 5.0, 1, false, true).unwrap();
    assert!(!open_at(&p, 14.0, &l), "draining");
    assert!(open_at(&p, 16.0, &l), "open 10 s after the press");
    assert!(!open_at(&p, 36.0, &l), "shut 20 s later");
    // a toggle with no open_s: open while on
    let mut p = one(ExtractKind::Switch { switch: "T".into(), delay_s: 0.0, open_s: None });
    p.switches.push(SwitchDef::new("T", "T", "Throw", (50.0, 0.0, 0.0), 2.0, 1.0, SwitchKind::Toggle));
    let mut l = log();
    l.press(&p.switches[0], 5.0, 1, false, true).unwrap();
    assert!(open_at(&p, 100.0, &l), "on");
    l.press(&p.switches[0], 110.0, 1, false, true).unwrap();
    assert!(!open_at(&p, 120.0, &l), "thrown off");
}

#[test]
fn an_item_extract_is_fed_then_opens_for_everyone_and_an_each_one_only_for_carriers() {
    let p = one(ExtractKind::Item { item: "cell".into(), warm_up_s: 10.0, open_s: 30.0, each: false });
    let mut carrier = player(1, Vec3::ZERO);
    carrier.items.push("cell".into());
    let l = log();
    let mut r = RaidRun::new(&p);
    let ev = r.step(&p, 1.0, DT, &[carrier.clone()], &world(&l));
    assert!(ev.contains(&RaidEvent::Fed { player: 1, extract: 0, item: "cell".into() }));
    assert_eq!(r.fed[0], Some(1.0));
    assert!(!p.status(0, &r, 5.0, &world(&l), &|_| false).open, "warming up");
    assert!(p.status(0, &r, 12.0, &world(&l), &|_| false).open, "open for anyone");
    assert!(!p.status(0, &r, 42.0, &world(&l), &|_| false).open, "shut after open_s");

    let p = one(ExtractKind::Item { item: "fuse".into(), warm_up_s: 0.0, open_s: 0.0, each: true });
    assert!(!run(&p, &[player(2, Vec3::ZERO)], 0.0, 6.0, &l).0.is_out(2), "no fuse, no way out");
    let mut fused = player(2, Vec3::ZERO);
    fused.items.push("fuse".into());
    let (r, ev) = run(&p, &[fused], 0.0, 6.0, &l);
    assert!(r.is_out(2));
    assert!(ev.contains(&RaidEvent::Extracted { player: 2, extract: 0, item: Some("fuse".into()) }), "used up");
}

#[test]
fn a_seeded_extract_is_open_in_its_share_of_raids_the_same_for_everyone() {
    let p = one(ExtractKind::Seeded { chance: 0.5 });
    let l = log();
    let open =
        (0..400u64).filter(|&seed| RaidRun::new(&p).statuses(&p, 0.0, &World { switches: &l, seed })[0].open).count();
    assert!((140..260).contains(&open), "about half: {open}");
    let a = RaidRun::new(&p).statuses(&p, 0.0, &World { switches: &l, seed: 99 })[0].open;
    let b = RaidRun::new(&p).statuses(&p, 500.0, &World { switches: &l, seed: 99 })[0].open;
    assert_eq!(a, b, "a raid's answer holds all raid");
}

fn power_after_ten(x: &ExtractDef, t: f32, _: &World) -> Gate {
    match x.kind {
        ExtractKind::PowerGated | ExtractKind::WaterGated | ExtractKind::DeadAfter => Gate::open(t >= 10.0),
        ExtractKind::Ride => {
            Gate { open: t < 20.0, at: Some(x.at + Vec3::Z * t), fires_in: (t < 20.0).then_some(20.0 - t) }
        }
        _ => Gate::SHUT,
    }
}

#[test]
fn map_gated_kinds_ask_the_map_and_a_ride_leaves_when_it_arrives() {
    for kind in [ExtractKind::PowerGated, ExtractKind::WaterGated, ExtractKind::DeadAfter] {
        let mut p = one(kind.clone());
        assert!(!open_at(&p, 15.0, &log()), "{kind:?}: a plan with no gate keeps it shut");
        p.gate = power_after_ten;
        assert!(!open_at(&p, 5.0, &log()) && open_at(&p, 15.0, &log()), "{kind:?}");
    }
    let mut p = one(ExtractKind::Condition);
    assert!(!open_at(&p, 15.0, &log()));
    p.gate = power_after_ten;
    assert!(!open_at(&p, 15.0, &log()), "an unknown condition stays shut");

    // the ride: its volume moves with the car (z = t), and it leaves at 20 s with whoever is aboard
    let mut p = one(ExtractKind::Ride);
    p.gate = power_after_ten;
    let mut r = RaidRun::new(&p);
    let l = log();
    let mut out_at = None;
    for i in 1..=(25.0 / DT) as u32 {
        let t = i as f32 * DT;
        let rider = player(1, Vec3::Z * t);
        for e in r.step(&p, t, DT, &[rider], &world(&l)) {
            if matches!(e, RaidEvent::Extracted { .. }) {
                out_at = Some(t);
            }
        }
    }
    let out_at = out_at.expect("the ride took them");
    assert!((out_at - 20.0).abs() < 0.05, "at its arrival, not after the 5 s stand: {out_at}");
    // the countdown is the ride's
    let mut r = RaidRun::new(&p);
    r.step(&p, 10.0, DT, &[player(1, Vec3::Z * 10.0)], &world(&l));
    let st = r.statuses(&p, 10.0, &world(&l));
    let (_, left, _) = r.countdown(&p, 1, &st).unwrap();
    assert!((left - 10.0).abs() < 1e-3);
}

#[test]
fn spawns_spread_from_players_already_down() {
    let mut p = RaidPlan::new("test");
    for (i, x) in [0.0, 100.0, 200.0].into_iter().enumerate() {
        p.spawns.push(RaidSpawn {
            pos: Vec3::new(x, 0.0, 0.0),
            yaw: 0.0,
            side: Some(if i < 2 { Team::A } else { Team::B }),
            zone: format!("Z{i}"),
        });
    }
    let s = p.pick_spawn(Some(Team::A), &[Vec3::ZERO], 0.0, 0.0).unwrap();
    assert_eq!(s.zone, "Z1", "its side's farthest");
    let s = p.pick_spawn(None, &[Vec3::ZERO], 0.5, 0.0).unwrap();
    assert_eq!(s.zone, "Z2");
    assert_eq!(p.pick_spawn(Some(Team::B), &[], 0.99, 0.0).unwrap().zone, "Z2");
}

// ---------------------------------------------------------------------------------------------- the switch log

#[test]
fn the_host_refuses_presses_against_the_rules() {
    let mut s = SwitchDef::new("S", "S", "Press", (0.0, 0.0, 0.0), 2.0, 1.0, SwitchKind::Toggle);
    s.cooldown_s = 30.0;
    s.max_presses = 2;
    s.not_before_s = 5.0;
    let mut l = log();
    assert_eq!(l.press(&s, 1.0, 1, false, true), Err(Refusal::TooEarly(4.0)));
    assert!(l.press(&s, 10.0, 1, false, true).unwrap().on, "a toggle's first press turns it on");
    assert!(matches!(l.press(&s, 20.0, 1, false, true), Err(Refusal::Cooldown(_))));
    assert_eq!(l.press(&s, 45.0, 1, false, false), Err(Refusal::Rule), "the map's rule");
    assert!(!l.press(&s, 50.0, 2, false, true).unwrap().on, "the second turns it off");
    assert_eq!(l.press(&s, 90.0, 1, false, true), Err(Refusal::Spent));
    assert_eq!(l.press(&s, 5.0, 1, false, true), Err(Refusal::OutOfOrder));
    assert!(l.is_on("S", false, 15.0) && !l.is_on("S", false, 55.0));
    assert_eq!(l.on_since("S", false, 15.0), Some(10.0));
    assert_eq!(l.on_since("S", false, 55.0), None);
    assert_eq!(SwitchLog::default().on_since("S", true, 5.0), Some(0.0), "started on");

    let mut k = SwitchDef::new("K", "K", "Open", (0.0, 0.0, 0.0), 2.0, 1.0, SwitchKind::Button);
    k.needs_item = Some("keycard".into());
    k.after = Some(("S".into(), 60.0));
    assert_eq!(l.press(&k, 90.0, 1, false, true), Err(Refusal::NeedsItem("keycard".into())));
    assert_eq!(l.press(&k, 120.0, 1, true, true), Err(Refusal::NotAfter("S".into())), "70 s after S");
    assert!(l.press(&k, 100.0, 1, true, true).is_ok(), "within 60 s of S, with the keycard");
}

#[test]
fn holds_turn_into_presses_and_wait_for_release() {
    let defs = vec![
        SwitchDef::new("A", "A", "Throw", (0.0, 0.0, 0.0), 2.0, 1.0, SwitchKind::Toggle),
        SwitchDef::new("B", "B", "Pull", (3.0, 0.0, 0.0), 2.0, 0.0, SwitchKind::Button),
    ];
    let mut h = Holds::default();
    let at_a = Holder { id: 1, feet: Vec3::new(0.5, 0.0, 0.0), interact: true, alive: true };
    let mut done = Vec::new();
    for _ in 0..90 {
        done.extend(h.step(&defs, &[at_a], DT));
    }
    assert_eq!(done, vec![(1, "A".to_string())], "one press for one hold, the nearest switch");
    assert_eq!(h.progress(1), Some(("A", 1.0)));
    // let go, then a tap on B (hold 0)
    h.step(&defs, &[Holder { interact: false, ..at_a }], DT);
    assert_eq!(h.progress(1), None);
    let at_b = Holder { feet: Vec3::new(3.5, 0.0, 0.0), ..at_a };
    assert_eq!(h.step(&defs, &[at_b], DT), vec![(1, "B".to_string())]);
    // out of reach (too high) or dead: nothing
    let high = Holder { feet: Vec3::new(0.0, 0.0, 3.0), id: 2, ..at_a };
    let dead = Holder { id: 3, alive: false, ..at_a };
    for _ in 0..90 {
        assert!(h.step(&defs, &[high, dead], DT).is_empty());
    }
}


#[test]
fn builder_markers_become_extracts() {
    use crate::build_mode::{ExtractMarker, ExtractParameters};
    let m = |kind: &str, params: ExtractParameters| ExtractMarker {
        id: "M".into(),
        name: "M".into(),
        position: [110.0, 20.0, 5.0],
        yaw_deg: 0.0,
        shape: "box".into(),
        radius_m: 4.0,
        size_m: Some([8.0, 4.0, 3.0]),
        kind: kind.into(),
        parameters: params,
        mode: "extraction".into(),
        locked: false,
    };
    let x = maps::from_marker(&m("always", Default::default()), [100.0, 0.0, 0.0]);
    assert_eq!(x.at, Vec3::new(10.0, 20.0, 5.0));
    assert_eq!(x.half_xy, Some((4.0, 2.0)));
    assert_eq!(x.kind, ExtractKind::Always);
    let x = maps::from_marker(
        &m(
            "timed",
            ExtractParameters { opens_at_seconds: Some(60.0), duration_seconds: Some(30.0), ..Default::default() },
        ),
        [0.0; 3],
    );
    assert_eq!(x.kind, ExtractKind::Timed { windows: vec![(60.0, 90.0)] });
    let x = maps::from_marker(
        &m("conditional", ExtractParameters { condition: Some("No backpack".into()), ..Default::default() }),
        [0.0; 3],
    );
    assert!(x.no_backpack && x.kind == ExtractKind::Always);
    let x = maps::from_marker(&m("conditional", Default::default()), [0.0; 3]);
    assert_eq!(x.kind, ExtractKind::Condition);
}
