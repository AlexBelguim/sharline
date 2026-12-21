//! HULLFALL's layout tests: the level builds, fits its size, its spawns stand on open ground, and the main routes and
//! every layer change can be walked, climbed or ridden with the real controller.

use super::geom::{Frame, bevy};
use super::hulls::{AFT_S, FORE_S, TAIL_S};
use super::layout::*;
use super::*;
use crate::input::Buttons;
use crate::maps::design_yaw;
use crate::maps::test_util::*;
use crate::movement::{MoveMode, MoveState};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;
use vetf_sim::data::GameData;

/// One built level for the layout tests (the Bow at the start; the Settle's tests build their own).
fn level() -> &'static Level {
    static L: OnceLock<Level> = OnceLock::new();
    L.get_or_init(|| build().expect("hullfall builds"))
}

/// Bevy to design.
fn design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

/// Feet on the first floor under design point `p` (searching down from 1.5 m above it, or higher where that is in
/// the ground or in something).
fn feet_in(l: &Level, p: Vec3) -> Vec3 {
    for lift in [1.5, 4.0, 8.0, 16.0] {
        let from = bevy(p) + Vec3::Y * lift;
        let t = l.world.trace_box(from, from - Vec3::Y * 60.0, Vec3::ZERO);
        if t.hit() && !t.start_solid {
            return Vec3::new(from.x, t.end.y, from.z);
        }
    }
    panic!("no floor under {p}");
}

/// The sim's yaw for a design direction.
fn yaw_of(dir: Vec3) -> f32 {
    design_yaw(dir.y.atan2(dir.x).to_degrees())
}

/// Walks (holding forward, `buttons` per tick) from the floor under design point `from` toward design direction
/// `dir` for `secs`; never inside anything. Returns the design position at the end.
fn go_in(l: &Level, from: Vec3, dir: Vec3, secs: f32, buttons: impl Fn(usize) -> u16) -> Vec3 {
    let data = GameData::embedded();
    let st = MoveState::spawn(feet_in(l, from), data.movement.jetpack.fuel_s);
    let ticks = run(l, st, Vec2::Y, yaw_of(dir), buttons, secs);
    for (i, s) in ticks.iter().enumerate() {
        assert!(!inside_solid(l, s), "from {from} toward {dir}: inside something on tick {i} at {}", design(s.pos));
    }
    design(ticks.last().unwrap().pos)
}

fn go(from: Vec3, dir: Vec3, secs: f32) -> Vec3 {
    go_in(level(), from, dir, secs, |_| 0)
}

/// Asserts `p` (design) is on the floor at local height `z` of `f`, within `x` and `y` (local).
fn assert_on(f: &Frame, p: Vec3, x: (f32, f32), y: (f32, f32), z: f32, what: &str) {
    let l = f.local(p);
    assert!(
        l.x >= x.0 && l.x <= x.1 && l.y >= y.0 && l.y <= y.1 && (l.z - z).abs() < 0.3,
        "{what}: ended at local {l} (design {p}), wanted x {x:?} y {y:?} z {z}"
    );
}

#[test]
fn it_builds_with_its_name_and_fits_its_size() {
    let l = level();
    assert_eq!(l.name, MAP_ID);
    crate::register();
    assert_eq!(crate::maps::by_name("HULLFALL").map(|l| l.name), Some(MAP_ID.to_string()));
    let (x0, y0, x1, y1) = AREA;
    assert_eq!((x1 - x0, y1 - y0), (1000.0, 800.0));
    for b in &l.world.brushes {
        // design x = bevy x, design y = -bevy z; the bounds' clips sit just outside
        assert!(b.min.x >= x0 - 2.01 && b.max.x <= x1 + 2.01, "{:?}..{:?}", b.min, b.max);
        assert!(-b.max.z >= y0 - 2.01 && -b.min.z <= y1 + 2.01, "{:?}..{:?}", b.min, b.max);
        assert!(b.max.y <= CEILING + 1.01);
    }
    let (lo, hi) = l.world.terrain.as_ref().unwrap().0.bounds();
    assert!(lo.x >= x0 && hi.x <= x1 && -hi.z >= y0 && -lo.z <= y1);
    assert!(l.world.brushes.len() > 3000, "the forest is there: {}", l.world.brushes.len());
}

#[test]
fn spawns_stand_on_open_ground_and_walk_away() {
    let l = level();
    let a = l.spawns.iter().filter(|s| s.team == Some(crate::level::Team::A)).count();
    let b = l.spawns.iter().filter(|s| s.team == Some(crate::level::Team::B)).count();
    assert!(a >= 10 && b >= 10, "{a} west, {b} east");
    assert_spawns_grounded(l);
    let data = GameData::embedded();
    for s in &l.spawns {
        let st = MoveState::spawn(s.pos, data.movement.jetpack.fuel_s);
        assert_walks_away(l, st, s.yaw);
    }
    // the west team spawns west of the river, the east team east of it
    let r = river();
    for s in &l.spawns {
        let p = design(s.pos).truncate();
        assert_eq!(west_bank(&r, p), s.team == Some(crate::level::Team::A), "{p}");
    }
}

#[test]
fn the_ground_is_walkable_where_the_routes_cross_it() {
    // scar floor to berm, up the wall (about 33-39 degrees)
    for s in [170.0, 200.0, 480.0, 530.0] {
        let w = scar_w(s);
        for side in [-1.0, 1.0] {
            let from = q3(s, side * (scar_floor_hw(s) - 2.0), 0.0);
            let end = go(from, (scar().v * side).normalize(), 6.0);
            let (_, t) = st(end.truncate());
            assert!(t.abs() > w, "s {s}: up the scar's wall to the berm, got t {t}");
        }
    }
    // into the crater over its rim and down to the glass, and out by the cut
    let c = crater();
    let end = go((c + Vec2::new(0.0, 50.0)).extend(0.0), -Vec3::Y, 12.0);
    assert!((end.z - CRATER_FLOOR_Z).abs() < 0.3, "down into the crater: {end}");
    let end = go(c.extend(0.0), -Vec3::Y, 12.0);
    assert!(end.distance(c.extend(0.0)) > CRATER_OUT_R, "out by the cut: {end}");
}

#[test]
fn the_bridges_and_the_gravel_route() {
    for b in bridges() {
        let from = (b.mid - b.across * (b.half_len + 4.0)).extend(0.0);
        let end = go(from, b.across.extend(0.0), (2.0 * b.half_len + 8.0) / 4.0);
        assert!((end.truncate() - b.mid).dot(b.across) > b.half_len, "across the bridge at {}: {end}", b.mid);
        assert!(end.z > -0.5, "{end}");
    }
    // down the Logging Bridge's steps to the gravel
    let b = bridges()[1];
    let along = Vec2::new(-b.across.y, b.across.x);
    let side = 15.4;
    let start = b.mid + b.across * side;
    let mut ok = false;
    for dir in [along, -along] {
        let end = go(start.extend(0.0) - Vec3::Z * 0.0, dir.extend(0.0), 6.0);
        if end.z < GORGE_FLOOR_Z + 0.3 {
            ok = true;
        }
    }
    assert!(ok, "the steps go down to the gravel");
}

/// Walks a stair: from the floor under local `from` along local `dir` of frame `f` for `secs`; ends at local
/// height `z`.
fn climb(f: &Frame, from: Vec3, dir: Vec3, secs: f32, z: f32, what: &str) -> Vec3 {
    let end = go(f.p(from), f.dir(dir), secs);
    let l = f.local(end);
    assert!((l.z - z).abs() < 0.35, "{what}: ended at local {l}, wanted height {z}");
    end
}

#[test]
fn the_tail_from_the_scar_floor_to_its_roof() {
    let f = TAIL_S.frame();
    // in through both flanks' breaches, by their tunnels through the skin
    through_the_skin("tail", &f, 21.0);
    // up its stairs, deck by deck
    climb(&f, Vec3::new(38.0, 15.5, 0.0), Vec3::X, 4.0, 7.0, "deck 0 to 7");
    climb(&f, Vec3::new(38.0, -15.5, 7.0), Vec3::X, 4.0, 14.0, "deck 7 to 14");
    climb(&f, Vec3::new(48.0, 15.5, 14.0), Vec3::X, 2.9, 21.0, "deck 14 to the landing");
    climb(&f, Vec3::new(62.0, 19.5, 21.0), -Vec3::X, 4.0, 28.0, "landing to the roof");
    // up an engine bell's throat into the drive room
    for y in hulls::BELLS {
        let mouth = f.p(Vec3::new(-24.0, y, 0.0));
        let end = go(mouth, f.u, 8.0);
        assert_on(&f, end, (0.5, 20.0), (y - 5.0, y + 5.0), 7.0, "up a bell's throat");
    }
}

/// Walks in through every breach tunnel of hull `name` (frame `f`, inside half width `iw`): from outside the skin,
/// through the wing space and the wall's breach, onto the floor inside.
fn through_the_skin(name: &str, f: &Frame, iw: f32) {
    let tunnels = skin::tunnels();
    let mine: Vec<_> = tunnels.iter().filter(|t| t.0 == name).collect();
    assert!(!mine.is_empty());
    for (_, t) in mine {
        let from = t.frame.p(Vec3::new(0.0, t.len + 2.0, 0.0));
        let end = go(from, -t.frame.v, (t.len + 7.0) / 5.0);
        let what = format!("{name}: in through the breach at {:?} on side {}", t.x, t.side);
        assert_on(f, end, (t.x.0 - 3.0, t.x.1 + 3.0), (-iw, iw), 0.0, &what);
    }
}

/// The holds' stairs: tank top to the galleries, to the catwalks, to the top deck.
fn hold_stairs(f: &Frame, mezz: f32, catwalk: f32, top: f32, south: bool, what: &str) {
    climb(f, Vec3::new(8.0, -4.4, 0.0), Vec3::X, 3.5, mezz, &format!("{what}: tank top to the north gallery"));
    climb(f, Vec3::new(58.0, 4.4, 0.0), Vec3::X, 3.5, mezz, &format!("{what}: tank top to the south gallery"));
    climb(f, Vec3::new(1.5, -13.4, mezz), Vec3::X, 3.5, catwalk, &format!("{what}: gallery to the north catwalk"));
    climb(f, Vec3::new(74.0, -13.4, catwalk), Vec3::X, 3.5, top, &format!("{what}: north catwalk to the top deck"));
    if south {
        climb(f, Vec3::new(84.0, 13.4, mezz), -Vec3::X, 3.5, catwalk, &format!("{what}: gallery to the south catwalk"));
        climb(f, Vec3::new(12.0, 13.4, catwalk), -Vec3::X, 3.5, top, &format!("{what}: south catwalk to the top deck"));
    }
}

#[test]
fn hold_aft_from_its_broken_end_to_its_top_deck() {
    let f = AFT_S.frame();
    let end = go(f.p(Vec3::new(-12.0, 0.0, 0.0)), f.u, 4.0);
    assert_on(&f, end, (2.0, 30.0), (-10.0, 10.0), 0.0, "in through the broken aft end");
    through_the_skin("hold_aft", &f, 14.0);
    hold_stairs(&f, 6.0, 11.0, AFT_S.top, true, "Hold Aft");
}

#[test]
fn hold_fore_from_its_breaches_and_its_torn_end() {
    let f = FORE_S.frame();
    // the low side's breaches, from the trough along the hull
    through_the_skin("hold_fore", &f, 14.0);
    // in from the Furrow through the torn fore end
    let end = go(f.p(Vec3::new(FORE_S.len + 12.0, 0.0, 0.0)), -f.u, 5.0);
    assert_on(&f, end, (50.0, 84.0), (-12.0, 14.0), 0.0, "in from the Furrow");
    hold_stairs(&f, 6.0, 10.0, FORE_S.top, false, "Hold Fore");
}

#[test]
fn the_spine_ramp_joins_the_holds_mezzanines() {
    let (a, b) = hulls::ramp_ends();
    let from = AFT_S.frame().p(Vec3::new(78.0, 0.0, 6.0));
    let end = go(from, (b - a).normalize(), 6.0);
    assert_on(&FORE_S.frame(), end, (0.5, 12.0), (-8.0, 8.0), 6.0, "across the spine ramp");
    let end = go(b + (b - a).with_z(0.0).normalize() * 4.0, (a - b).normalize(), 6.0);
    assert_on(&AFT_S.frame(), end, (70.0, 84.5), (-6.0, 6.0), 6.0, "back across");
}

#[test]
fn layer_changes_off_the_wreck() {
    // the Fire Lookout's stair to its platform, the derrick's to its top
    let lf = places::lookout_frame();
    let top = places::LOOKOUT_TOP - lf.o.z;
    let mut p = Vec3::new(-6.0, -2.0, 0.0);
    let n = ((top / 5.0).ceil()) as usize;
    let rise = top / n as f32;
    for k in 0..n {
        let dir = if k % 2 == 0 { Vec3::X } else { -Vec3::X };
        let y = if k % 2 == 0 { -2.0 } else { 2.0 };
        let x = if k % 2 == 0 { -5.0 } else { 5.0 };
        p = Vec3::new(x, y, rise * k as f32);
        climb(&lf, p, dir, 2.0, rise * (k + 1) as f32, &format!("the Lookout's flight {k}"));
    }
    let _ = p;
    // the Ranger Post's deck stair and the camp's two stairs
    let rf = places::at(RANGER, 20.0);
    climb(&rf, Vec3::new(-5.0, -0.3, 0.0), -Vec3::X, 2.0, 4.0, "up to the Ranger Post's deck");
    let cf = places::at(CAMP, 0.0);
    climb(&cf, Vec3::new(4.0, 20.2, 0.0), -Vec3::X, 3.0, 2.9, "up to the camp cabins' roofs");
    climb(&cf, Vec3::new(-2.6, 18.9, 2.9), -Vec3::X, 3.0, 5.8, "up to the upper cabins' roofs");
}

/// The zipline rides: every line can be grabbed at its top end and ridden down without touching anything.
#[test]
fn every_zipline_rides_from_its_top_to_its_bottom() {
    let l = level();
    let half = 2.0;
    for (name, a, b) in raid::zipline_ends() {
        // standing on the top end's platform, just short of the anchor
        let flat = (b - a).with_z(0.0).normalize();
        let from = feet_in(l, a - Vec3::Z * half - flat * 0.6);
        let dir = b - a;
        let (ticks, off) = ride_zipline(l, from, MoveMode::Ground, yaw_of(dir), None, 40.0);
        let end = design(ticks[off].pos);
        assert!(end.truncate().distance(b.truncate()) < 4.0, "{name}: got off at {end}, the bottom is {b}");
    }
}

#[test]
fn the_spine_gap_by_jet_from_hold_aft_top_deck() {
    // MAP.md 6.3: 14 m across, 4 m down; Light and Medium make it
    let l = level();
    let from = AFT_S.frame().p(Vec3::new(AFT_S.len - 9.0, -11.5, AFT_S.top));
    // toward the middle of Hold Fore's north deck strip
    let to = FORE_S.frame().p(Vec3::new(12.0, -11.7, FORE_S.top));
    let dir = (to - from).with_z(0.0).normalize();
    let data = GameData::embedded();
    let st = MoveState::spawn(feet_in(l, from), data.movement.jetpack.fuel_s);
    // sprint up to the edge, jump at it, then jet
    let edge = (8.0 / 7.0 * 60.0) as usize;
    let ticks = run(
        l,
        st,
        Vec2::Y,
        yaw_of(dir),
        |i| if i < edge { Buttons::SPRINT } else { jump_then_jet(i - edge) | Buttons::SPRINT },
        4.0,
    );
    let end = design(ticks.last().unwrap().pos);
    assert_on(&FORE_S.frame(), end, (0.5, 30.0), (-15.0, -8.5), FORE_S.top, "the jet across the Spine Gap");
}

// ------------------------------------------------------------------------------------------------ the Settle (MV1)

#[test]
fn the_settle_runs_three_times_a_raid_on_its_table() {
    let s = &data::HullfallData::get().settle;
    assert_eq!(s.times_s.len(), 3);
    assert_eq!(s.pitch_deg.len(), 4);
    let a = bow::settle_at(0.0);
    assert_eq!((a.stage, a.moving, a.warning), (0, false, None));
    assert_eq!(a.pose, bow::stage_pose(0));
    for (i, &t) in s.times_s.iter().enumerate() {
        let w = bow::settle_at(t - 5.0);
        assert_eq!(w.stage, i as u32);
        assert!(w.warning.is_some_and(|x| (x - 5.0).abs() < 1e-3), "the warning before settle {i}: {w:?}");
        let m = bow::settle_at(t + s.move_s * 0.5);
        assert!(m.moving && m.stage == i as u32, "{m:?}");
        assert!(m.pose.pitch_deg > s.pitch_deg[i] && m.pose.pitch_deg < s.pitch_deg[i + 1], "{m:?}");
        let e = bow::settle_at(t + s.move_s + 0.1);
        assert!(!e.moving && e.stage == i as u32 + 1, "{e:?}");
        let want = bow::stage_pose(i as u32 + 1);
        assert!((e.pose.pitch_deg - want.pitch_deg).abs() < 1e-4 && (e.pose.slide_m - want.slide_m).abs() < 1e-4);
    }
    // the crew pad (E4) works until the third settle
    assert!(bow::pad_works(0) && bow::pad_works(1) && bow::pad_works(2) && !bow::pad_works(3));
    // a raid's clock wraps to the start
    let hz = 60.0;
    let wrap = (data::HullfallData::get().raid_s * hz) as u32;
    assert_eq!(bow::settle_at(bow::raid_time(wrap + 30, hz)).stage, 0);
}

#[test]
fn the_settle_is_a_pure_function_of_the_tick() {
    let hz = 60.0;
    let s = &data::HullfallData::get().settle;
    let t0 = (s.times_s[0] * hz) as u32;
    for tick in [0, t0 - 1, t0 + 1, t0 + 100, t0 + (s.move_s * hz) as u32 + 5, (s.times_s[2] * hz) as u32 + 200] {
        let (a, ma) = bow::brushes_at(tick, hz);
        let (b, mb) = bow::brushes_at(tick, hz);
        assert_eq!(a, b, "tick {tick}");
        assert_eq!(ma, mb, "tick {tick}");
        assert_eq!(a.len(), ma.len());
    }
    // carriers only while it moves, and they move what stands on them as far as the hull moved
    let (_, still) = bow::brushes_at(t0 - 10, hz);
    assert!(still.iter().all(|d| *d == Vec3::ZERO));
    let (_, moving) = bow::brushes_at(t0 + 120, hz);
    assert!(moving.iter().any(|d| d.x != 0.0 || d.z != 0.0));
}

#[test]
fn the_bows_frame_reads_back_from_its_brushes_at_every_stage() {
    for stage in 0..=3 {
        let f = bow::frame(bow::stage_pose(stage));
        let g = bow::frame_of(&bow::rest(stage)).unwrap();
        assert!(
            g.o.distance(f.o) < 1e-3 && g.u.distance(f.u) < 1e-4 && g.w.distance(f.w) < 1e-4,
            "stage {stage}: {g:?} vs {f:?}"
        );
        assert_eq!(bow::stage_of(&g), stage);
        assert_eq!(bow::doors_jammed(&bow::rest(stage)), stage >= 2);
    }
}

/// From the second settle the crew bulkheads' doors are jammed shut (the bridge's stays open).
#[test]
fn the_second_settle_jams_the_crew_doors() {
    use crate::movement::collision::CollisionWorld;
    let world = |stage: u32| {
        let mut w = CollisionWorld::default();
        for b in bow::rest(stage) {
            w.push(b);
        }
        w.build_index();
        w
    };
    for stage in 0..=3 {
        let w = world(stage);
        let f = bow::frame(bow::stage_pose(stage));
        for (name, a, _) in bow::BULKHEADS {
            let door = bevy(f.p(Vec3::new(a + 0.15, 0.0, bow::CREW_DECK + 1.1)));
            let shut = !w.box_free(door, Vec3::splat(0.05));
            let want = stage >= 2 && name != "bridge";
            assert_eq!(shut, want, "stage {stage}: the {name} door shut {shut}");
        }
    }
}

/// A player standing on the crew deck when the first settle comes rides it: never inside anything, and at the end
/// standing where the same deck point went.
#[test]
fn a_player_on_the_crew_deck_rides_the_first_settle() {
    use crate::input::InputFrame;
    use crate::movement::{MoveModifiers, step};
    let l = build().unwrap();
    let hz = 60.0;
    let s = &data::HullfallData::get().settle;
    let t0 = (s.times_s[0] * hz) as u32;
    let start = t0 - 30;
    l.pose_scripted(start, hz);
    let local = Vec3::new(40.0, -8.0, bow::CREW_DECK);
    let f0 = bow::frame(bow::settle_at(bow::raid_time(start, hz)).pose);
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(feet_in(&l, f0.p(local)), data.movement.jetpack.fuel_s);
    let n = ((s.move_s + 2.0) * hz) as u32 + 30;
    for i in 0..n {
        l.pose_scripted(start + i, hz);
        step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / hz);
        assert!(!inside_solid(&l, &st), "tick {i}: inside the Bow at {}", design(st.pos));
    }
    // still standing on the crew deck between the same bulkheads, never inside anything (above); how far they
    // lagged the deck (the carry's slide barely moves a player on a deck that rises and slides at once: BUILD_NOTES,
    // requests) is at most the slide
    let f1 = bow::frame(bow::stage_pose(1));
    let got = f1.local(design(st.pos));
    assert!(got.x > 24.3 && got.x < 46.0 && (got.y - local.y).abs() < 1.0, "rode to local {got}");
    assert!((got.z - bow::CREW_DECK).abs() < 0.3, "on the crew deck: local {got}");
    assert!(local.x - got.x < s.slide_m + 1.0, "lagged the deck by {}", local.x - got.x);
}

/// Writes the blockout for the step 1 picture (`HULLFALL_BLOCKOUT=<folder>`): `pieces.csv` (role, top z, then the
/// design x, y of each corner), `heights.csv` (the ground every 4 m) and `marks.csv` (spawns, ziplines, extracts).
#[test]
#[ignore = "HULLFALL_BLOCKOUT=<folder> cargo test -p vetf_sim export_hullfall_blockout -- --ignored"]
fn export_hullfall_blockout() {
    let dir = std::path::PathBuf::from(std::env::var("HULLFALL_BLOCKOUT").expect("HULLFALL_BLOCKOUT=<folder>"));
    let mut out = String::new();
    let bow0 = bow::posed(bow::stage_pose(0), 0);
    for p in static_pieces().iter().chain(bow0.iter()) {
        if p.role == kit::Role::Clip {
            continue;
        }
        let v: Vec<Vec3> = p.shape.verts().into_iter().map(|v| p.frame.p(v)).collect();
        let top = v.iter().map(|v| v.z).fold(f32::MIN, f32::max);
        out += &format!("{:?},{top:.2}", p.role);
        for q in v {
            out += &format!(",{:.2},{:.2}", q.x, q.y);
        }
        out += "\n";
    }
    std::fs::write(dir.join("pieces.csv"), out).unwrap();
    let mut h = String::new();
    for j in (0..=800).step_by(4) {
        let row: Vec<String> =
            (0..=1000).step_by(4).map(|i| format!("{:.2}", terrain::ground(i as f32, j as f32))).collect();
        h += &row.join(",");
        h += "\n";
    }
    std::fs::write(dir.join("heights.csv"), h).unwrap();
    let mut m = String::new();
    for s in raid::spawns() {
        let p = design(s.pos);
        m += &format!("spawn,{:?},{:.1},{:.1}\n", s.team, p.x, p.y);
    }
    for (n, a, b) in raid::zipline_ends() {
        m += &format!("zip,{n},{:.1},{:.1},{:.1},{:.1}\n", a.x, a.y, b.x, b.y);
    }
    for id in ["E1", "E2", "E3", "E4", "E5"] {
        if let Some(p) = raid::extract_at(id) {
            m += &format!("extract,{id},{:.1},{:.1}\n", p.x, p.y);
        }
    }
    std::fs::write(dir.join("marks.csv"), m).unwrap();
}

#[test]
#[ignore]
fn probe() {
    let l = level();
    let at = AFT_S.frame().p(Vec3::new(80.0, 4.0, 0.9));
    for (i, p) in static_pieces().iter().enumerate() {
        let b = p.brush();
        let q = bevy(at);
        if b.planes
            .iter()
            .all(|pl| q.dot(pl.normal) - pl.normal.abs().dot(Vec3::new(0.32, 0.9, 0.32)) <= pl.dist + 0.02)
        {
            println!("piece {i}: {:?} {:?} local {} frame o {}", p.role, p.shape, p.frame.local(at), p.frame.o);
        }
    }
    println!("aft local {}", AFT_S.frame().local(at));
    for (y, wait) in [(-11.5, 8), (-11.5, 16), (-11.5, 24), (-11.5, 32), (-11.5, 40), (-13.5, 24), (-13.5, 32)] {
        let from = AFT_S.frame().p(Vec3::new(AFT_S.len - 9.0, y, AFT_S.top));
        let to = FORE_S.frame().p(Vec3::new(12.0, -11.7, FORE_S.top));
        let dir = (to - from).with_z(0.0).normalize();
        let data = GameData::embedded();
        let st = MoveState::spawn(feet_in(l, from), data.movement.jetpack.fuel_s);
        let edge = (8.0 / 7.0 * 60.0) as usize;
        let ticks = run(
            l,
            st,
            Vec2::Y,
            yaw_of(dir),
            |i| {
                if i < edge {
                    Buttons::SPRINT
                } else if i == edge || i >= edge + wait {
                    Buttons::JUMP | Buttons::SPRINT
                } else {
                    Buttons::SPRINT
                }
            },
            4.0,
        );
        let end = design(ticks.last().unwrap().pos);
        let top = ticks.iter().map(|s| design(s.pos).z).fold(f32::MIN, f32::max);
        println!(
            "jet from aft y {y} wait {wait}: ends fore local {} (aft local {}), highest {top:.2}, start z {:.2}",
            FORE_S.frame().local(end),
            AFT_S.frame().local(end),
            design(ticks[0].pos).z
        );
    }
    for y in [-11.5, 0.0, 11.5] {
        let a = AFT_S.frame().p(Vec3::new(AFT_S.len, y, AFT_S.top));
        let b = FORE_S.frame().local(a);
        println!("aft end y {y}: world {a} is fore local {b}; fore top deck there is {} lower", b.z - FORE_S.top);
    }
    for (name, t) in skin::tunnels() {
        println!("{name} side {} x {:?} len {}", t.side, t.x, t.len);
        for k in 0..14 {
            let y = -4.0 + 2.5 * k as f32;
            let p = t.frame.p(Vec3::new(0.0, y, 0.0));
            let g = terrain::ground(p.x, p.y);
            let from = bevy(p) + Vec3::Y * 3.0;
            let tr = l.world.trace_box(from, from - Vec3::Y * 12.0, Vec3::ZERO);
            let up = l.world.trace_box(bevy(p.with_z(g + 0.3)), bevy(p.with_z(g + 30.0)), Vec3::ZERO);
            println!(
                "  y {y:5.1}: ground {:.2} (tunnel z {:.2}); from 3 m up: floor at tunnel z {:.2} solid {}; roof over the ground at {:.2}",
                g,
                g - p.z,
                design(tr.end).z - p.z,
                tr.start_solid,
                design(up.end).z - g
            );
        }
    }
}

#[test]
#[ignore]
fn probe_settle() {
    // the settle ride, tick by tick
    use crate::input::InputFrame;
    use crate::movement::{MoveModifiers, step};
    let l = build().unwrap();
    let hz = 60.0;
    let s = &data::HullfallData::get().settle;
    let t0 = (s.times_s[0] * hz) as u32;
    let start = t0 - 30;
    l.pose_scripted(start, hz);
    let local = Vec3::new(40.0, -8.0, bow::CREW_DECK);
    let f0 = bow::frame(bow::settle_at(bow::raid_time(start, hz)).pose);
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let mut st = MoveState::spawn(feet_in(&l, f0.p(local)), data.movement.jetpack.fuel_s);
    for i in 0..420u32 {
        l.pose_scripted(start + i, hz);
        let c = l.world.carry(st.pos, HALF);
        let n = l.world.scripted().len();
        step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / hz);
        if i % 20 == 0 {
            println!("tick {i}: {:?} {:?} at {} carry {c:?} scripted {n}", st.mode, st.stance, design(st.pos));
        }
    }
}

/// Prints the ground's height at design points: `GROUND_AT="x,y x,y ..." cargo test -p vetf_map_hullfall
/// print_ground -- --include-ignored --nocapture` (for the dressing generator, which has no terrain of its own).
#[test]
#[ignore]
fn print_ground() {
    let at = std::env::var("GROUND_AT").expect("GROUND_AT=\"x,y x,y ...\"");
    for p in at.split_whitespace() {
        let (x, y) = p.split_once(',').expect("x,y");
        let (x, y): (f32, f32) = (x.parse().unwrap(), y.parse().unwrap());
        println!("ground {x},{y}: {:.2}", terrain::ground(x, y));
    }
}

/// Prints capture shots (design/systems/CAPTURE_MODE.md) of the shaped hull, each given in a hull's own frame, for
/// a job file: `cargo test -p vetf_map_hullfall print_hull_shots -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_hull_shots() {
    let (t, a, f) = (TAIL_S.frame(), AFT_S.frame(), FORE_S.frame());
    let e = layout::scar_at(180.0);
    let n = layout::scar_at(482.0);
    // (an eye height under 0 is that far over the ground there)
    let shots: [(&str, &Frame, [f32; 3], [f32; 3], u32); 14] = [
        ("tail_stern", &t, [-60.0, -34.0, 20.0], [-10.0, 0.0, 8.0], 60),
        ("tail_bell_mouth", &t, [-30.0, 4.0, -1.7], [-6.0, 0.0, 6.0], 75),
        ("tail_roof", &t, [80.0, 30.0, 46.0], [30.0, 0.0, 28.0], 70),
        ("tail_roof_walk", &t, [66.0, -12.0, 29.7], [20.0, 2.0, 31.0], 80),
        ("aft_north", &a, [20.0, -62.0, 14.0], [45.0, -20.0, 8.0], 70),
        ("aft_south", &a, [60.0, 60.0, -6.0], [48.0, 16.0, 4.0], 70),
        ("aft_south_breach", &a, [49.5, 40.0, -1.7], [49.5, 15.0, 1.0], 70),
        ("spine_gap", &a, [94.0, 70.0, -10.0], [92.0, 0.0, 10.0], 70),
        ("spine_gap_jump", &a, [80.0, -11.5, 18.7], [110.0, -11.0, 15.0], 80),
        ("fore_low_side", &f, [34.0, 60.0, -9.0], [42.0, 16.0, 2.0], 70),
        ("fore_breach", &f, [42.5, 36.0, -1.7], [42.5, 15.0, 1.5], 70),
        ("fore_north", &f, [40.0, -64.0, -8.0], [42.0, -16.0, 8.0], 70),
        ("ember_thrown", &e, [-55.0, -30.0, -14.0], [0.0, 0.0, 0.0], 70),
        ("neck", &n, [-30.0, -26.0, -6.0], [0.0, 6.0, 2.0], 70),
    ];
    for (name, fr, eye, at, fov) in shots {
        let (mut e, l) = (fr.p(Vec3::from_array(eye)), fr.p(Vec3::from_array(at)));
        if eye[2] < 0.0 {
            e.z = terrain::ground(e.x, e.y) - eye[2];
        }
        println!(
            "        (name: \"{name}\", eye: ({:.1}, {:.1}, {:.1}), look_at: ({:.1}, {:.1}, {:.1}), fov: {fov}),",
            e.x, e.y, e.z, l.x, l.y, l.z
        );
    }
}

/// Prints capture shots of the Bow (eye and look-at in the Bow's own frame at the start).
#[test]
#[ignore]
fn print_bow_shots() {
    let f = bow::frame(bow::stage_pose(0));
    for (name, eye, look, fov) in [
        ("bow_north", (60.0, -70.0, 30.0), (60.0, 0.0, 8.0), 65),
        ("bow_south", (40.0, 75.0, 25.0), (50.0, 0.0, 8.0), 65),
        ("bow_stern", (-45.0, -14.0, 14.0), (10.0, 0.0, 8.0), 65),
        ("bow_breach", (72.0, -34.0, 4.0), (70.0, -10.0, 3.0), 75),
        ("bow_keel_walk", (20.0, 0.0, 3.2), (60.0, 0.0, 3.2), 80),
        ("bow_crew_deck", (50.0, -6.0, 9.2), (75.0, 4.0, 9.2), 85),
        ("bow_bridge", (72.0, -9.0, 16.2), (90.0, 3.0, 17.0), 90),
        ("bow_nose", (135.0, -30.0, 20.0), (95.0, 0.0, 10.0), 60),
        ("bow_top", (30.0, 0.0, 26.0), (80.0, 0.0, 22.0), 80),
    ] {
        let (e, l) = (f.p(Vec3::from(eye)), f.p(Vec3::from(look)));
        println!(
            "        (name: \"{name}\", eye: ({:.1}, {:.1}, {:.1}), look_at: ({:.1}, {:.1}, {:.1}), fov: {fov}),",
            e.x, e.y, e.z, l.x, l.y, l.z
        );
    }
}
