use super::*;

fn file() -> FrontlineFile {
    FrontlineFile::embedded()
}

fn map(f: &FrontlineFile) -> FrontMap {
    f.map("harbour_front").expect("harbour_front's chain").clone()
}

/// Feet in the middle of post `i`'s zone.
fn on(m: &FrontMap, i: usize) -> Vec3 {
    m.posts[i].centre()
}

/// Runs `secs` at 60 Hz with the same players; returns every capture.
fn run(s: &mut FrontState, m: &FrontMap, f: &FrontlineFile, secs: f32, players: &[(Team, Vec3)]) -> Vec<Capture> {
    let dt = 1.0 / 60.0;
    (0..(secs / dt).round() as usize).filter_map(|_| s.tick(m, f, dt, players.iter().copied())).collect()
}

/// A started match with the opening lock already over.
fn unlocked(m: &FrontMap, f: &FrontlineFile) -> FrontState {
    let mut s = FrontState::start(m, f, 900.0);
    s.lock_s = 0.0;
    s
}

#[test]
fn frontline_ron_loads_and_validates() {
    let f = file();
    let d = crate::GameData::embedded();
    assert_eq!(d.rules.frontline.time_limit_s, 900.0, "a 15-minute match");
    assert_eq!(d.rules.frontline.respawn_s, 6.0, "longer than team deathmatch's, so a won fight can capture");
    assert!((f.capture.full_s - 20.0).abs() < 1e-3);
    let m = map(&f);
    assert_eq!(m.posts.len(), 5);
    assert_eq!(m.start, 2, "the match opens at P3, the yard");
    assert_eq!(m.posts[0].id, "depots");
    assert_eq!(m.posts[4].id, "ship");
    let bad = |edit: &dyn Fn(&mut FrontlineFile)| {
        let mut g = f.clone();
        edit(&mut g);
        g.validate().is_err()
    };
    assert!(bad(&|g| g.capture.full_s = 0.0));
    assert!(bad(&|g| g.capture.rate_by_players = [1.0, 0.5, 2.0]), "more players never capture slower");
    assert!(bad(&|g| g.active_area.tick_s = 0.0));
    let hf = |g: &mut FrontlineFile| g.maps.get_mut("harbour_front").unwrap().clone();
    let set = |g: &mut FrontlineFile, m: FrontMap| {
        g.maps.insert("harbour_front".into(), m);
    };
    assert!(
        bad(&|g| {
            let mut m = hf(g);
            m.start = 1;
            set(g, m)
        }),
        "the match starts in the middle"
    );
    assert!(
        bad(&|g| {
            let mut m = hf(g);
            m.fronts.pop();
            set(g, m)
        }),
        "a front per post"
    );
    assert!(
        bad(&|g| {
            let mut m = hf(g);
            m.fronts[2].a[0] = (500.0, 500.0, 510.0, 510.0, 0.0);
            set(g, m)
        }),
        "a spawn outside the active area"
    );
    assert!(
        bad(&|g| {
            let mut m = hf(g);
            m.fronts[0].area = vec![(200.0, 200.0, 210.0, 210.0)];
            m.fronts[0].a = vec![(201.0, 201.0, 202.0, 202.0, 0.0)];
            m.fronts[0].b = vec![(203.0, 203.0, 204.0, 204.0, 0.0)];
            set(g, m)
        }),
        "the live post outside its own area"
    );
}

#[test]
fn capture_times_are_20_15_12_seconds() {
    let f = file();
    let m = map(&f);
    let p = on(&m, 2);
    for (n, want) in [(1, 20.0), (2, 15.0), (3, 12.0), (5, 12.0)] {
        let mut s = unlocked(&m, &f);
        let players = vec![(Team::A, p); n];
        let caps = run(&mut s, &m, &f, want - 0.2, &players);
        assert!(caps.is_empty(), "{n} players: not yet at {} s", want - 0.2);
        let caps = run(&mut s, &m, &f, 0.4, &players);
        assert_eq!(caps, vec![Capture { post: 2, team: Team::A }], "{n} players capture in about {want} s");
    }
}

#[test]
fn a_capture_moves_the_front_toward_the_loser_and_locks_it() {
    let f = file();
    let m = map(&f);
    let mut s = unlocked(&m, &f);
    run(&mut s, &m, &f, 21.0, &[(Team::A, on(&m, 2))]);
    assert_eq!(s.live(), 3, "A took the yard: the block is live");
    assert_eq!((s.owner(2), s.owner(3), s.owner(4)), (Some(Team::A), None, Some(Team::B)));
    assert_eq!(s.meter, 0.0, "the new post opens neutral");
    assert!(s.lock_s > 14.0, "and locked");
    // nothing moves while it is locked
    run(&mut s, &m, &f, 10.0, &[(Team::B, on(&m, 3))]);
    assert_eq!(s.meter, 0.0);
    assert!(s.zone_line(Team::B).starts_with("LOCKED "), "{}", s.zone_line(Team::B));
    // B takes it back: the front moves both ways
    let caps = run(&mut s, &m, &f, 26.0, &[(Team::B, on(&m, 3))]);
    assert_eq!(caps, vec![Capture { post: 3, team: Team::B }]);
    assert_eq!(s.live(), 2);
    assert_eq!(s.captures, 2);
}

#[test]
fn contested_freezes_and_an_empty_zone_decays_after_a_delay() {
    let f = file();
    let m = map(&f);
    let p = on(&m, 2);
    let mut s = unlocked(&m, &f);
    run(&mut s, &m, &f, 10.0, &[(Team::A, p)]);
    let half = s.meter;
    assert!((half - 50.0).abs() < 1.0, "{half}");
    // three of B against one of A: still frozen, numbers do not matter
    run(&mut s, &m, &f, 5.0, &[(Team::A, p), (Team::B, p), (Team::B, p), (Team::B, p)]);
    assert_eq!(s.meter, half);
    assert_eq!(s.zone_line(Team::A), "CONTESTED");
    // empty: holds for the delay, then falls 4 a second
    run(&mut s, &m, &f, 4.9, &[]);
    assert_eq!(s.meter, half);
    run(&mut s, &m, &f, 5.1, &[]);
    assert!((s.meter - (half - 4.0 * 5.0)).abs() < 0.6, "{}", s.meter);
    run(&mut s, &m, &f, 60.0, &[]);
    assert_eq!(s.meter, 0.0, "it stops at neutral");
}

#[test]
fn draining_the_enemy_side_comes_first_and_players_outside_do_not_count() {
    let f = file();
    let m = map(&f);
    let p = on(&m, 2);
    let mut s = unlocked(&m, &f);
    run(&mut s, &m, &f, 10.0, &[(Team::B, p)]);
    assert!(s.meter < -49.0);
    assert_eq!(s.zone_line(Team::A), "LOSING");
    // A needs 10 s to drain it, then 20 s to fill
    let caps = run(&mut s, &m, &f, 29.0, &[(Team::A, p)]);
    assert!(caps.is_empty() && s.meter > 90.0, "{}", s.meter);
    // beside the zone, above its height, or on the wrong post: nothing
    let mut s = unlocked(&m, &f);
    let r = m.posts[2].radius;
    let beside = p + Vec3::new(r + 0.3, 0.0, 0.0);
    let above = p + Vec3::Y * (f.capture.zone_height_m + 0.5);
    run(&mut s, &m, &f, 5.0, &[(Team::A, beside), (Team::A, above), (Team::A, on(&m, 1))]);
    assert_eq!(s.meter, 0.0);
}

#[test]
fn taking_the_enemy_last_post_wins_on_the_spot() {
    let f = file();
    let m = map(&f);
    let mut s = unlocked(&m, &f);
    s.live = 4;
    let caps = run(&mut s, &m, &f, 21.0, &[(Team::A, on(&m, 4))]);
    assert_eq!(caps.len(), 1);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::A)));
    assert_eq!(s.live(), 4, "the front stays where it ended");
    // after the end nothing changes
    assert!(run(&mut s, &m, &f, 30.0, &[(Team::B, on(&m, 4))]).is_empty());
    let mut s = unlocked(&m, &f);
    s.live = 0;
    run(&mut s, &m, &f, 21.0, &[(Team::B, on(&m, 0))]);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::B)));
}

#[test]
fn the_clock_decides_or_runs_overtime() {
    let f = file();
    let m = map(&f);
    // A pushed the front to the block: A wins on time
    let mut s = unlocked(&m, &f);
    s.live = 3;
    s.clock_s = 1.0;
    run(&mut s, &m, &f, 1.1, &[]);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::A)));
    // ... unless B is pushing the meter its way: overtime, and B's capture wins it
    let mut s = unlocked(&m, &f);
    s.live = 3;
    s.clock_s = 1.0;
    run(&mut s, &m, &f, 2.0, &[(Team::B, on(&m, 3))]);
    assert!(s.end.is_none() && s.overtime.is_some(), "{s:?}");
    run(&mut s, &m, &f, 20.0, &[(Team::B, on(&m, 3))]);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::B)), "the next capture wins in overtime");
    // in overtime, a leader whose enemy stops pushing (the meter back at 0) wins
    let mut s = unlocked(&m, &f);
    s.live = 3;
    s.clock_s = 0.5;
    run(&mut s, &m, &f, 1.0, &[(Team::B, on(&m, 3))]);
    assert!(s.overtime.is_some());
    run(&mut s, &m, &f, 30.0, &[]);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::A)), "{s:?}");
    // at the middle: overtime; when it runs out the meter's side wins, exactly 0 is a draw
    let mut s = unlocked(&m, &f);
    s.clock_s = 0.5;
    run(&mut s, &m, &f, 1.0, &[]);
    assert!(s.overtime.is_some() && s.end.is_none());
    run(&mut s, &m, &f, f.overtime_max_s + 1.0, &[]);
    assert_eq!(s.end, Some(FrontEnd::Draw));
    let mut s = unlocked(&m, &f);
    s.clock_s = 0.5;
    s.overtime = None;
    run(&mut s, &m, &f, 1.0, &[]);
    // A stands in it alone for a while, then both: contested time does not move the meter
    run(&mut s, &m, &f, 3.0, &[(Team::A, on(&m, 2))]);
    run(&mut s, &m, &f, f.overtime_max_s, &[(Team::A, on(&m, 2)), (Team::B, on(&m, 2))]);
    assert_eq!(s.end, Some(FrontEnd::Won(Team::A)), "{s:?}");
}

#[test]
fn spawns_face_the_live_post_from_inside_the_area() {
    let f = file();
    let m = map(&f);
    for live in 0..m.posts.len() {
        for t in [Team::A, Team::B] {
            let sp = m.spawns(t, live);
            assert_eq!(sp.len(), SPAWNS_PER_TEAM, "post {live} team {t:?}");
            let post = m.posts[live].centre();
            for (p, yaw) in sp {
                assert!(m.in_area(p, live), "post {live} {t:?}: spawn {p} outside the active area");
                let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
                let to = (post - p).with_y(0.0).normalize();
                assert!(fwd.dot(to) > 0.999, "post {live} {t:?}: spawn {p} faces {fwd}, the post is {to}");
                // far enough from the zone not to spawn into the fight
                assert!((post - p).with_y(0.0).length() > 25.0, "post {live} {t:?}: spawn {p} too near");
            }
        }
    }
    assert!(!m.in_area(Vec3::new(500.0, 0.0, -500.0), 2));
    assert!(m.spawns(Team::A, 99).is_empty());
}

#[test]
fn the_pushed_back_team_gets_gear_points() {
    let f = file();
    let m = map(&f);
    let mut s = FrontState::start(&m, &f, 900.0);
    assert_eq!((s.catch_up(Team::A, &m, &f), s.catch_up(Team::B, &m, &f)), (0, 0));
    s.live = 1;
    assert_eq!((s.catch_up(Team::A, &m, &f), s.catch_up(Team::B, &m, &f)), (1, 0));
    s.live = 0;
    assert_eq!(s.catch_up(Team::A, &m, &f), 2);
    s.live = 4;
    assert_eq!((s.catch_up(Team::A, &m, &f), s.catch_up(Team::B, &m, &f)), (0, 2));
}

#[test]
fn clock_text() {
    assert_eq!(clock(900.0), "15:00");
    assert_eq!(clock(61.2), "1:02");
    assert_eq!(clock(-3.0), "0:00");
}

/// The mode is registered in the game's rules: teams, a lobby, kills on the scoreboard, a gear budget, its own rules,
/// slots, kit and minimap profile.
#[test]
fn the_mode_has_its_rules() {
    use crate::data::{MatchSetting, Mode};
    let d = crate::GameData::embedded();
    let m = Mode::Frontline;
    assert!(Mode::ALL.contains(&m));
    assert!(m.has_teams() && m.has_lobby() && m.scores_kills() && m.is_frontline());
    assert!(m.is_deathmatch() && !m.is_royale(), "the deathmatch loadout, streaks and lobby");
    assert_eq!(crate::gear::gear_budget(&d, m), Some(d.rules.frontline.gear_budget));
    let r = d.rules.deathmatch(m);
    assert!(r.respawn_s > d.rules.tdm.respawn_s);
    assert_eq!(r.max_players, 10, "5 v 5");
    let k = d.rules.throw_kit(m);
    assert_eq!((k.smoke, k.molotov, k.knife, k.emp, k.gas), (2, 1, 1, 1, 1));
    assert_eq!(d.items.kit(m, 2), d.items.kit(Mode::Tdm, 2), "the deathmatch kit");
    assert_eq!(d.rules.rulesets.get(m), d.rules.rulesets.tdm);
    assert!(d.rules.weapon_slots.get(m).sidearm);
    assert!(
        !MatchSetting::ScoreLimit.offered(m) && MatchSetting::TimeLimitMin.offered(m) && !MatchSetting::Bots.offered(m)
    );
    let p = crate::minimap::Profile::of(m, "harbour_front");
    assert_eq!(p, crate::minimap::Profile::Frontline);
    assert!(!d.rules.minimap.get(p).spawn_zones, "the spawns move with the front");
}
