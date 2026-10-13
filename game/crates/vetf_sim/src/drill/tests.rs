//! The range modes' rules: the data, the stations' geometry and spawns, the motion curves, the kill rules, the runs'
//! state machine and scores, the grenade yard's dummies, and the host's claim check on a target.

use super::run::{Bests, Live, StationAction, StepCtx, YardCore};
use super::stations::AreaGeo;
use super::target::{Source, TargetAt, halo_of_tier, ray_sphere};
use super::*;
use crate::GameData;
use crate::combat::PelletLanded;
use crate::data::AmmoChoice;
use crate::hitbox::{FiredShot, HitClaim, Verdict, validate_claim};
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use crate::zone::Zone;
use glam::{Vec2, Vec3};

fn modes() -> RangeModesFile {
    RangeModesFile::embedded()
}

fn yard() -> Vec<StationDef> {
    StationsFile::embedded().for_map("range").to_vec()
}

fn station(id: &str) -> StationDef {
    yard().into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no station {id}"))
}

fn flat(_: Vec3) -> f32 {
    0.0
}

fn ctx<'a>(data: &'a GameData, m: &'a RangeModesFile, geo: &'a StationGeo, tick: u32, at: Option<Vec3>) -> StepCtx<'a> {
    StepCtx { data, modes: m, geo, tick, tick_hz: 60, dt: 1.0 / 60.0, owner_at: at, floor: &flat }
}

// ---------------------------------------------------------------------------------------------- data

#[test]
fn the_data_parses_and_the_yard_has_its_stations() {
    let m = modes();
    let s = StationsFile::embedded();
    s.check_drills(&m).unwrap();
    let st = s.for_map("Range");
    let count = |k: StationKind| st.iter().filter(|s| s.kind == k).count();
    assert_eq!(count(StationKind::Lane), 8, "the Range Deck's bays");
    assert_eq!(count(StationKind::Arena), 1, "the field");
    assert_eq!(count(StationKind::SideRange), 10, "the Aim Lab's eight booths and the Recoil Lab's two bays");
    assert_eq!(count(StationKind::GrenadeYard), 1);
    assert!(s.for_map("showhome").is_empty(), "a map without stations has no range modes");
    // The user's asks: strafing and standing bots, an AR and a sniper mode, the round, two or three aim drills.
    for id in ["static", "strafe", "peek", "popup", "mixed"] {
        assert!(m.behaviour(id).is_some(), "{id}");
    }
    for id in ["lane", "ar", "sniper", "round", "gridshot", "tracking", "flick", "reaction"] {
        assert!(m.drill(id).is_some(), "{id}");
    }
    assert_eq!(m.drill("round").unwrap().kill, KillRule::Headshot, "a headshot kills; body shots never do");
    assert_eq!(m.drill("ar").unwrap().gun.as_deref(), Some("ar7_mako"));
    assert_eq!(m.drill("sniper").unwrap().gun.as_deref(), Some("vk50_warden"));
    // The guns the drills hand out are real guns.
    let d = GameData::embedded();
    for dr in &m.drills {
        if let Some(g) = &dr.gun {
            assert!(d.weapon(g).is_some(), "{} names {g}", dr.id);
        }
    }
    // The side ranges host the aim drills, the main range the rest (the user's layout).
    for st in st {
        for id in st.drill_ids(&m) {
            let dr = m.drill(id).unwrap();
            assert_eq!(dr.kind.on_wall(), st.kind == StationKind::SideRange, "{} offers {id}", st.id);
        }
    }
}

#[test]
fn bad_station_files_are_refused() {
    let lane_with_a_wall = r#"(maps: { "x": (stations: [(
        id: "a", name: "A", kind: Lane, stand: (0.0, 0.0, 0.0), facing_deg: 90.0, console: (0.0, 0.0, 1.0),
        board: (centre: (0.0, 5.0, 3.0), facing_deg: -90.0, width_m: 2.0, height_m: 1.0),
        area: Wall(centre: (0.0, 10.0, 1.5), width_m: 4.0, height_m: 2.0),
    )]) })"#;
    assert!(StationsFile::parse(lane_with_a_wall).is_err());
    let twice = r#"(maps: { "x": (stations: [
        (id: "a", name: "A", kind: Lane, stand: (0.0, 0.0, 0.0), facing_deg: 90.0, console: (0.0, 0.0, 1.0),
         board: (centre: (0.0, 5.0, 3.0), facing_deg: -90.0, width_m: 2.0, height_m: 1.0),
         area: Field(min: (-2.0, 5.0), max: (2.0, 50.0))),
        (id: "a", name: "B", kind: Lane, stand: (0.0, 0.0, 0.0), facing_deg: 90.0, console: (0.0, 0.0, 1.0),
         board: (centre: (0.0, 5.0, 3.0), facing_deg: -90.0, width_m: 2.0, height_m: 1.0),
         area: Field(min: (-2.0, 5.0), max: (2.0, 50.0))),
    ]) })"#;
    assert!(StationsFile::parse(twice).is_err());
    // A station naming a drill its kind does not offer.
    let mut s = StationsFile::embedded();
    s.maps.get_mut("range").unwrap().stations[0].drills = vec!["gridshot".into()];
    assert!(s.check_drills(&modes()).is_err());
    // A drill with neither rounds nor times, or an orb drill on a lane.
    let mut m = modes();
    m.drills[0].rounds.clear();
    assert!(m.validate().is_err());
    let mut m = modes();
    let i = m.drills.iter().position(|d| d.id == "gridshot").unwrap();
    m.drills[i].on.push(StationKind::Lane);
    assert!(m.validate().is_err());
}

// ---------------------------------------------------------------------------------------------- geometry and spawns

#[test]
fn the_design_frame_turns_into_the_games() {
    let lane = station("lane_1").geo();
    assert_eq!(lane.stand, Vec3::new(-12.25, 0.0, 1.3));
    assert!(lane.forward.abs_diff_eq(Vec3::NEG_Z, 1e-6), "north is -Z");
    assert!(lane.right.abs_diff_eq(Vec3::X, 1e-6), "the shooter's right is east");
    assert!(lane.board_normal.abs_diff_eq(Vec3::Z, 1e-6), "the board looks back at the deck");
    // A bot faces the stand.
    let yaw = lane.yaw_to_stand(Vec3::new(-12.25, 0.0, -50.0));
    assert!(crate::input::view_dir(yaw, 0.0).abs_diff_eq(Vec3::Z, 1e-5));
    // A side range's wall faces its booth, its right the shooter's right.
    let booth = station("gridshot_a").geo();
    let AreaGeo::Wall { normal, right, .. } = booth.area else { panic!("a wall") };
    assert!(normal.abs_diff_eq(Vec3::Z, 1e-5) && right.abs_diff_eq(Vec3::X, 1e-5));
}

#[test]
fn random_spawns_stay_in_the_band_and_the_area() {
    let m = modes();
    for id in ["lane_1", "lane_4", "lane_8", "field"] {
        let def = station(id);
        let geo = def.geo();
        let AreaGeo::Field { min, max, .. } = geo.area else { panic!() };
        for band in &m.bands {
            let Some((lo, hi)) = geo.band_fits(band.min_m, band.max_m) else { continue };
            assert!(lo >= band.min_m - 1e-4 && hi <= band.max_m + 1e-4);
            let mut rng = SplitMix::new(7);
            let (mut near, mut far) = (f32::MAX, 0.0_f32);
            for _ in 0..400 {
                let s = geo.field_spot(&mut rng, (band.min_m, band.max_m), 0.8, 1.0).expect("a spot");
                assert_eq!(s.z, None, "no pads: on the floor");
                assert!((lo - 1e-3..=hi + 1e-3).contains(&s.distance), "{id} {}: {}", band.id, s.distance);
                assert!(s.at.x >= min.x - 1e-3 && s.at.x <= max.x + 1e-3, "{id}: x {}", s.at.x);
                assert!(s.at.y >= min.y - 1e-3 && s.at.y <= max.y + 1e-3, "{id}: y {}", s.at.y);
                // The distance along downrange is the band's (the stand is south of the field, facing north).
                assert!((s.at.y - geo.stand2.y - s.distance).abs() < 1e-3);
                assert!(s.room.0 <= 1e-4 && s.room.1 >= -1e-4, "the spot is inside its room");
                near = near.min(s.distance);
                far = far.max(s.distance);
            }
            assert!(far - near > (hi - lo) * 0.8, "{id} {}: spread over the band", band.id);
        }
    }
    // A band the field does not reach is refused; a custom one inside it fits.
    let lane = station("lane_3").geo();
    assert!(lane.band_fits(400.0, 600.0).is_none());
    let (near, far) = lane.band_fits(0.0, 10.0).unwrap();
    assert!((near - 9.3).abs() < 1e-4 && far == 10.0, "the field starts 9.3 m from the stand");
    assert!(station("reaction_a").geo().band_fits(5.0, 20.0).is_none(), "a side range has no field");
}

#[test]
fn a_spot_on_a_tilted_field_respects_both_edges() {
    // A field turned 30 degrees from the stand's facing: every spot is still inside it.
    let mut def = station("lane_1");
    def.facing_deg = 60.0;
    def.area = Area::Field { min: (0.0, 0.0), max: (20.0, 40.0), pads: vec![] };
    def.stand = (0.0, -5.0, 0.0);
    let geo = def.geo();
    let mut rng = SplitMix::new(3);
    for _ in 0..300 {
        let s = geo.field_spot(&mut rng, (5.0, 60.0), 0.0, 1.0).unwrap();
        assert!((-1e-3..=20.001).contains(&s.at.x) && (-1e-3..=40.001).contains(&s.at.y), "{:?}", s.at);
    }
}

// ---------------------------------------------------------------------------------------------- motion

fn samples(m: Motion, secs: f32) -> Vec<(f32, motion::Offset)> {
    (0..=(secs * 120.0) as u32).map(|i| i as f32 / 120.0).map(|t| (t, m.offset(t))).collect()
}

#[test]
fn strafing_stays_in_its_room_moves_smoothly_and_pauses() {
    let m = modes();
    let MotionSpec::Strafe { speed_mps, .. } = m.behaviour("strafe").unwrap().motion else { panic!() };
    for seed in 0..20 {
        let room = (-2.0, 3.0);
        let mo = Motion::from_spec(&m.behaviour("strafe").unwrap().motion, 1.0, room, 1.0, seed);
        let s = samples(mo, 20.0);
        let (mut lo, mut hi, mut still) = (0.0_f32, 0.0_f32, 0);
        for w in s.windows(2) {
            let (a, b) = (w[0].1.across, w[1].1.across);
            assert!((room.0 - 1e-4..=room.1 + 1e-4).contains(&b), "seed {seed}: {b} left the room");
            let v = (b - a).abs() * 120.0;
            assert!(v <= speed_mps * 1.02, "seed {seed}: {v} m/s over the top speed");
            still += (v < 1e-4) as u32;
            lo = lo.min(b);
            hi = hi.max(b);
        }
        assert!(still > 0, "it pauses between legs");
        assert!(hi - lo > 1.5, "seed {seed}: it strafes ({lo}..{hi})");
        assert_eq!(s[0].1.across, 0.0, "it starts on its spot");
        assert_eq!(mo.offset(7.3), mo.offset(7.3), "deterministic");
    }
    // A strafe never leaves the behaviour's max offset, even with a wide room; and a room of nothing keeps it still.
    let wide = Motion::from_spec(&m.behaviour("strafe").unwrap().motion, 1.3, (-50.0, 50.0), 1.0, 9);
    assert!(samples(wide, 30.0).iter().all(|(_, o)| o.across.abs() <= 3.0 + 1e-4));
    let none = Motion::from_spec(&m.behaviour("strafe").unwrap().motion, 1.0, (0.0, 0.0), 1.0, 9);
    assert!(samples(none, 5.0).iter().all(|(_, o)| o.across == 0.0));
}

#[test]
fn faster_difficulties_strafe_faster() {
    let m = modes();
    let spec = &m.behaviour("strafe").unwrap().motion;
    let top = |mult: f32| {
        let s = samples(Motion::from_spec(spec, mult, (-3.0, 3.0), 1.0, 4), 10.0);
        s.windows(2).map(|w| (w[1].1.across - w[0].1.across).abs() * 120.0).fold(0.0, f32::max)
    };
    assert!(top(1.3) > top(1.0) * 1.2 && top(1.0) > top(0.75) * 1.2);
}

#[test]
fn peeks_hide_then_show_and_pop_ups_rise_then_sink() {
    let m = modes();
    let peek = Motion::from_spec(&m.behaviour("peek").unwrap().motion, 1.0, (-5.0, 5.0), -1.0, 11);
    let s = samples(peek, 12.0);
    assert_eq!(s[0].1.across, 0.5, "it starts hidden behind the edge (on the left side: +0.5)");
    let out = s.iter().filter(|(_, o)| (o.across + 0.9).abs() < 1e-3).count();
    assert!(out > 0, "it peeks fully out");
    assert!(s.iter().all(|(_, o)| (-0.9 - 1e-4..=0.5 + 1e-4).contains(&o.across)));
    let pop = Motion::from_spec(&m.behaviour("popup").unwrap().motion, 1.0, (0.0, 0.0), 1.0, 5);
    let s = samples(pop, 12.0);
    assert!(s[0].1.risen < 0.01 && (s[0].1.up + 2.0).abs() < 1e-3, "it starts down in the ground");
    assert!((pop.offset(0.3).risen - 1.0).abs() < 1e-4, "up within its rise time");
    assert!(s.iter().any(|(t, o)| *t > 1.0 && o.risen == 0.0), "and down again later");
    assert!(s.iter().all(|(_, o)| (0.0..=1.0).contains(&o.risen) && (o.up - -(1.0 - o.risen) * 2.0).abs() < 1e-4));
}

#[test]
fn tracking_drifts_inside_the_wall_under_its_speed() {
    let mo = Motion::Track { speed: 2.4, half: (2.2, 0.9), seed: 3 };
    let s = samples(mo, 30.0);
    let mut moved = 0.0;
    for w in s.windows(2) {
        let (a, b) = (w[0].1, w[1].1);
        assert!(b.across.abs() <= 2.2 + 1e-4 && b.up.abs() <= 0.9 + 1e-4);
        let v = Vec2::new(b.across - a.across, b.up - a.up).length() * 120.0;
        assert!(v <= 2.4 * 1.01, "{v}");
        moved += v / 120.0;
    }
    assert!(moved > 2.4 * 30.0 * 0.4, "it keeps moving ({moved} m in 30 s)");
}

// ---------------------------------------------------------------------------------------------- kill rules

fn mako(d: &GameData) -> (crate::data::WeaponSpec, crate::data::AmmoSpec) {
    let w = d.weapon("ar7_mako").unwrap().clone();
    let a = d.ammo.resolve(w.cls, AmmoChoice::STANDARD).unwrap();
    (w, a)
}

fn landed(zone: Zone, range: f32) -> PelletLanded {
    PelletLanded::open(zone, range, 0.5)
}

#[test]
fn a_headshot_kills_in_one_and_body_shots_never_do() {
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    let mut t = Toughness::new(&d, KillRule::Headshot, 0);
    for zone in [Zone::Torso, Zone::Arms, Zone::Legs] {
        for _ in 0..20 {
            assert!(!t.shot(&d, &w, &a, &[landed(zone, 30.0)]).down, "{zone:?} never kills");
        }
    }
    let mark = t.shot(&d, &w, &a, &[landed(Zone::Head, 300.0)]);
    assert!(mark.down && mark.zone == Zone::Head, "a head hit at any range does");
    // A shotgun shot with one pellet on the head is a headshot.
    let mut t = Toughness::new(&d, KillRule::Headshot, 0);
    assert!(t.shot(&d, &w, &a, &[landed(Zone::Torso, 5.0), landed(Zone::Head, 5.0)]).down);
    assert!(Toughness::new(&d, KillRule::AnyHit, 0).shot(&d, &w, &a, &[landed(Zone::Legs, 9.0)]).down);
    let mut t = Toughness::new(&d, KillRule::Hits(3), 0);
    assert!(!t.shot(&d, &w, &a, &[landed(Zone::Head, 9.0)]).down);
    assert!(!t.shot(&d, &w, &a, &[landed(Zone::Legs, 9.0)]).down);
    assert!(t.shot(&d, &w, &a, &[landed(Zone::Torso, 9.0)]).down, "the third hit");
}

#[test]
fn player_rule_targets_take_a_players_damage_through_their_armor() {
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    // No halo: a Mako headshot (46 x 1.5) beats the head's 45; the torso (120) takes three body shots.
    let mut t = Toughness::new(&d, KillRule::Player, 0);
    assert!(t.shot(&d, &w, &a, &[landed(Zone::Head, 20.0)]).down);
    let mut t = Toughness::new(&d, KillRule::Player, 0);
    assert!(!t.shot(&d, &w, &a, &[landed(Zone::Torso, 20.0)]).down);
    assert!(!t.shot(&d, &w, &a, &[landed(Zone::Torso, 20.0)]).down);
    assert!(t.shot(&d, &w, &a, &[landed(Zone::Torso, 20.0)]).down);
    // T2 armor soaks the first hits: more shots to down it, and the halo shows the soak.
    let shots = |armor: u8| {
        let mut t = Toughness::new(&d, KillRule::Player, armor);
        (1..100).find(|_| t.shot(&d, &w, &a, &[landed(Zone::Torso, 20.0)]).down).unwrap()
    };
    assert_eq!(shots(0), 3);
    assert!(shots(2) > 3 && shots(4) >= shots(2), "{} {}", shots(2), shots(4));
    let mut t = Toughness::new(&d, KillRule::Player, 2);
    let first = t.shot(&d, &w, &a, &[landed(Zone::Torso, 20.0)]);
    assert!(first.shield > 0.0, "the halo soaked some");
    assert!(halo_of_tier(&d, 2).tiers.torso > 0 && halo_of_tier(&d, 0).tiers.torso == 0);
    // Throwables: a blast through the halo, fire, gas straight to health.
    let mut t = Toughness::new(&d, KillRule::Player, 2);
    let (s0, h0) = t.left();
    let b = t.blast(&d, Zone::Torso, 40.0);
    assert!(b.shield + b.hp > 39.0);
    let g = t.corrode(&d);
    assert!(g.shield == 0.0 && g.hp > 0.0);
    let (s1, h1) = t.left();
    assert!(s1 < s0 && h1 < h0);
}

// ---------------------------------------------------------------------------------------------- targets

fn body_at(z: f32, motion: Motion, cover: (f32, f32)) -> Target {
    Target {
        id: target_id(1, 1),
        station: 1,
        owner: Some(5),
        shape: Shape::Body,
        base: Vec3::new(0.0, 0.0, z),
        yaw: 0.0,
        across: Vec3::X,
        motion,
        spawn_tick: 100,
        state: TargetState::Up,
        armor: 0,
        cover,
        readout: None,
    }
}

#[test]
fn only_the_exposed_part_of_a_target_can_be_hit() {
    let d = GameData::embedded();
    let eye = Vec3::new(0.0, 1.6, 10.0);
    // A peeker on the right of its cover, still hidden at its start: the head behind the panel is covered.
    let peek = Motion::Peek { out: 0.9, hide: 0.5, speed: 4.5, hold: (1.0, 1.0), wait: (3.0, 3.0), side: 1.0, seed: 1 };
    let t = body_at(-10.0, peek, (1.3, 2.0));
    let head = t.pose_at(100.0, 60).pos + Vec3::Y * 1.6;
    assert!(t.ray(&d, 100.0, 60, eye, (head - eye).normalize(), 100.0).is_none(), "hidden behind the panel");
    // Out (after its first wait of a second and its slide): the head shows past the edge.
    let late = 100.0 + 60.0 * 1.6;
    let head = t.pose_at(late, 60).pos + Vec3::Y * 1.6;
    assert!(head.x > 0.5);
    assert_eq!(t.ray(&d, late, 60, eye, (head - eye).normalize(), 100.0).map(|h| h.0), Some(Zone::Head));
    // A pop-up still in the ground cannot be hit; once up it can.
    let pop = Motion::Popup { rise: 0.25, hold: (1.0, 1.0), wait: (1.0, 1.0), sink: 2.0, seed: 1 };
    let t = body_at(-10.0, pop, (0.0, 0.0));
    let at = |tick: f32| t.ray(&d, tick, 60, eye, (Vec3::new(0.0, 1.0, -10.0) - eye).normalize(), 100.0);
    assert!(at(100.0).is_none(), "down in the ground");
    assert!(at(100.0 + 60.0 * 0.5).is_some(), "risen");
    // Downed or escaped: nothing.
    let mut gone = body_at(-10.0, Motion::Static, (0.0, 0.0));
    gone.state = TargetState::Down { tick: 1, head: true };
    assert!(gone.ray(&d, 100.0, 60, eye, Vec3::NEG_Z, 100.0).is_none());
    // Only its owner's shots count.
    let mine = body_at(-10.0, Motion::Static, (0.0, 0.0));
    assert!(mine.hittable_by(5) && !mine.hittable_by(6));
    // An orb is a sphere.
    assert!((ray_sphere(Vec3::ZERO, Vec3::NEG_Z, Vec3::new(0.0, 0.0, -10.0), 0.2).unwrap() - 9.8).abs() < 1e-4);
    assert!(ray_sphere(Vec3::ZERO, Vec3::NEG_Z, Vec3::new(0.25, 0.0, -10.0), 0.2).is_none());
    assert!(ray_sphere(Vec3::ZERO, Vec3::Z, Vec3::new(0.0, 0.0, -10.0), 0.2).is_none(), "behind the eye");
}

#[test]
fn the_host_checks_a_target_claim_at_the_tick_the_shooter_saw() {
    let d = GameData::embedded();
    let world = CollisionWorld::default();
    let hz = d.net.tick_hz;
    // A strafer 20 m out; the shooter saw it 6 ticks before the host's tick.
    let m = modes();
    let spec = &m.behaviour("strafe").unwrap().motion;
    let t = body_at(-20.0, Motion::from_spec(spec, 1.0, (-3.0, 3.0), 1.0, 2), (0.0, 0.0));
    let (now, view) = (100 + hz, (100 + hz - 6) as f32);
    let chest = t.pose_at(view, hz).pos + Vec3::Y * 1.15;
    let origin = Vec3::new(0.0, 1.6, 0.0);
    let dir = (chest - origin).normalize();
    let shot = FiredShot::bullet(1, now, origin, dir, 0.3, 0);
    let rewind = TargetAt { target: &t, tick_hz: hz };
    let claim = HitClaim { origin, dir, view_tick: view, zone: Zone::Torso, point: chest };
    assert!(matches!(
        validate_claim(&d, &world, &shot, &claim, &rewind, now, 300.0),
        Verdict::Hit { zone: Zone::Torso, .. }
    ));
    // A point a metre off it is refused.
    let off = chest + Vec3::X * 1.0;
    let dir = (off - origin).normalize();
    let claim = HitClaim { origin, dir, view_tick: view, zone: Zone::Torso, point: off };
    let shot = FiredShot::bullet(1, now, origin, dir, 0.3, 0);
    assert!(matches!(validate_claim(&d, &world, &shot, &claim, &rewind, now, 300.0), Verdict::Rejected(_)));
    // Before it spawned it was not there.
    let early = HitClaim { view_tick: 90.0, ..claim };
    assert!(matches!(validate_claim(&d, &world, &shot, &early, &rewind, 95, 300.0), Verdict::Rejected(_)));
}

// ---------------------------------------------------------------------------------------------- runs

fn started(id: &str, setup_of: impl FnOnce(&mut Setup)) -> (StationDef, StationGeo, StationState, RunCore) {
    let m = modes();
    let def = station(id);
    let geo = def.geo();
    let mut setup = Setup::default_for(&m, &def, &geo).unwrap();
    setup_of(&mut setup);
    let resolved = setup.resolve(&m, &def, &geo).unwrap();
    let mut st = StationState::new(3, &def.id);
    let mut run = RunCore::new(42);
    run.start(&mut st, setup, resolved, (5, "WREN"), m.run.countdown_s);
    (def, geo, st, run)
}

/// Step until `until` says stop (or `max` ticks), counting ticks; events collected.
fn steps(
    run: &mut RunCore,
    st: &mut StationState,
    geo: &StationGeo,
    tick: &mut u32,
    max: u32,
    mut until: impl FnMut(&RunCore, &StationState) -> bool,
) -> Vec<RunEvent> {
    let (d, m) = (GameData::embedded(), modes());
    let mut out = Vec::new();
    for _ in 0..max {
        *tick += 1;
        out.extend(run.step(st, &ctx(&d, &m, geo, *tick, Some(geo.stand))));
        if until(run, st) {
            break;
        }
    }
    out
}

#[test]
fn a_round_counts_down_spawns_and_ends_when_every_bot_is_gone() {
    let (_, geo, mut st, mut run) = started("field", |s| s.round = 15);
    assert_eq!(st.setup.as_ref().unwrap().drill, "round", "the field's default drill");
    assert_eq!(st.phase, Phase::Countdown);
    assert_eq!(st.clock_s, 3.0);
    assert_eq!((st.owner, st.owner_name.as_str()), (Some(5), "WREN"));
    let mut tick = 1000;
    let ev = steps(&mut run, &mut st, &geo, &mut tick, 400, |_, st| st.phase == Phase::Running);
    assert!((tick - 1000) as f32 >= 3.0 * 60.0 - 1.0, "the countdown");
    let spawned = ev.iter().filter(|e| matches!(e, RunEvent::Spawned(_))).count();
    assert_eq!(spawned, 2, "two at a time, as the countdown ends");
    let ev = steps(&mut run, &mut st, &geo, &mut tick, 2, |_, _| false);
    assert!(ev.is_empty());
    assert_eq!(st.tally.left(), Some(15));
    // Kill one with a headshot: the counter drops; a body shot never kills.
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    let first = run.live[0].target.id;
    let (mark, _) =
        run.shot_landed(&mut st, first, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Torso, 40.0)])).unwrap();
    assert!(!mark.down);
    assert_eq!(st.tally.left(), Some(15));
    let (mark, ev) =
        run.shot_landed(&mut st, first, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 40.0)])).unwrap();
    assert!(mark.down && ev == vec![RunEvent::Changed(first)]);
    assert_eq!((st.tally.kills, st.tally.head_kills, st.tally.hits, st.tally.head_hits), (1, 1, 2, 1));
    assert_eq!(st.tally.left(), Some(14));
    assert!(
        run.shot_landed(&mut st, first, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 40.0)])).is_none(),
        "once"
    );
    // The rest escape (nobody shoots): the round ends once all 15 are gone, and every target goes.
    let ev = steps(&mut run, &mut st, &geo, &mut tick, 60 * 120, |_, st| !st.phase.live());
    assert_eq!(st.phase, Phase::Done { stopped: false });
    assert_eq!((st.tally.kills, st.tally.escaped, st.tally.spawned), (1, 14, 15));
    assert_eq!(st.tally.left(), Some(0));
    assert!(run.live.is_empty());
    let spawned = ev.iter().filter(|e| matches!(e, RunEvent::Spawned(_))).count();
    let removed = ev.iter().filter(|e| matches!(e, RunEvent::Removed(_))).count();
    assert_eq!(spawned + 2, removed, "every target put up went");
}

#[test]
fn escapes_follow_the_difficulty() {
    let up_for = |difficulty: &str| {
        let (_, geo, mut st, mut run) = started("lane_2", |s| {
            *s = Setup::for_drill(&modes(), &station("lane_2").geo(), modes().drill("ar").unwrap());
            s.difficulty = difficulty.into();
        });
        let mut tick = 0;
        steps(&mut run, &mut st, &geo, &mut tick, 60 * 10, |_, st| st.tally.spawned > 0);
        let first = run.live[0].target.id;
        let born = tick;
        steps(&mut run, &mut st, &geo, &mut tick, 60 * 20, |run, _| run.up(first).is_none());
        (tick - born) as f32 / 60.0
    };
    let (easy, hard) = (up_for("easy"), up_for("hard"));
    assert!((easy - 4.0).abs() < 0.05 && (hard - 1.7).abs() < 0.05, "{easy} {hard}");
}

#[test]
fn stop_reset_and_walking_away() {
    let (_, geo, mut st, mut run) = started("lane_5", |_| {});
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 400, |_, st| st.tally.spawned > 0);
    assert!(!run.live.is_empty());
    let ev = run.stop(&mut st);
    assert_eq!(st.phase, Phase::Done { stopped: true });
    assert!(run.live.is_empty() && ev.iter().all(|e| matches!(e, RunEvent::Removed(_))));
    // Others cannot stop a live run of someone else's; once done anyone may start.
    assert!(st.may_start(9) && st.may_stop(9, false));
    run.reset(&mut st);
    assert_eq!((st.phase, st.owner, st.tally), (Phase::Idle, None, Tally::default()));
    // A countdown stopped goes back to idle.
    let (_, geo, mut st, mut run) = started("lane_5", |_| {});
    assert!(!st.may_start(9) && !st.may_stop(9, false) && st.may_stop(9, true), "the host may");
    run.stop(&mut st);
    assert_eq!(st.phase, Phase::Idle);
    // The owner walking far away for long ends it; the owner leaving the game ends it at once.
    let (_, geo2, mut st2, mut run2) = started("lane_5", |_| {});
    let (d, m) = (GameData::embedded(), modes());
    let far = geo2.stand + Vec3::new(0.0, 0.0, 100.0);
    let mut stopped_at = None;
    for i in 0..(60 * 10) {
        run2.step(&mut st2, &ctx(&d, &m, &geo2, i, Some(far)));
        if !st2.phase.live() {
            stopped_at = Some(i);
            break;
        }
    }
    let s = stopped_at.expect("abandoned") as f32 / 60.0;
    assert!((s - m.run.abandon_s).abs() < 0.1, "{s}");
    let (_, _, mut st3, mut run3) = started("lane_5", |_| {});
    run3.step(&mut st3, &ctx(&d, &m, &geo, 1, None));
    assert!(!st3.phase.live());
}

#[test]
fn an_endless_lane_keeps_one_bot_up_until_it_goes_down() {
    let (_, geo, mut st, mut run) = started("lane_4", |s| {
        s.round = 0;
        s.behaviour = "strafe".into();
        s.band = BandPick::Band("near".into());
    });
    assert_eq!(st.setup.as_ref().unwrap().drill, "lane");
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 60 * 30, |_, _| false);
    assert_eq!(run.live.len(), 1, "it stays up: no escapes in a free lane");
    assert_eq!(st.tally.left(), None, "endless");
    let t = &run.live[0].target;
    let dist = (t.base - geo.stand).dot(geo.forward);
    assert!((9.3..=16.0).contains(&dist), "near: {dist}");
    assert!(matches!(t.motion, Motion::Strafe { .. }));
    assert_eq!(t.owner, Some(5));
}

#[test]
fn gridshot_keeps_three_orbs_in_different_cells_and_replaces_a_hit_at_once() {
    let (_, geo, mut st, mut run) = started("gridshot_a", |_| {});
    assert_eq!(st.setup.as_ref().unwrap().drill, "gridshot");
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 400, |run, _| run.live.len() == 3);
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    for round in 0..40 {
        let up: Vec<&Live> = run.live.iter().filter(|l| l.target.state == TargetState::Up).collect();
        assert_eq!(up.len(), 3, "round {round}");
        let mut cells: Vec<u16> = up.iter().map(|l| l.cell.unwrap()).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), 3, "three different cells");
        assert!(up.iter().all(|l| matches!(l.target.shape, Shape::Orb { .. })));
        let hit = up[0].target.id;
        let old_cell = up[0].cell;
        run.shot_landed(&mut st, hit, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 10.0)])).unwrap();
        let ev = steps(&mut run, &mut st, &geo, &mut tick, 1, |_, _| false);
        let new = ev.iter().find_map(|e| if let RunEvent::Spawned(id) = e { Some(*id) } else { None });
        let new = run.live.iter().find(|l| Some(l.target.id) == new).expect("replaced on the next tick");
        assert_ne!(new.cell, old_cell, "never the cell just hit");
    }
    assert_eq!(st.tally.kills, 40);
    // Timed: it ends at its time.
    steps(&mut run, &mut st, &geo, &mut tick, 60 * 40, |_, st| !st.phase.live());
    assert_eq!(st.phase, Phase::Done { stopped: false });
    assert_eq!(st.clock_s, 0.0);
}

#[test]
fn tracking_takes_its_hits_and_flicks_escape() {
    let (_, geo, mut st, mut run) = started("tracking_a", |_| {});
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 400, |run, _| !run.live.is_empty());
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    let id = run.live[0].target.id;
    for i in 1..=8 {
        let (mark, _) =
            run.shot_landed(&mut st, id, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 10.0)])).unwrap();
        assert_eq!(mark.down, i == 8);
    }
    let AreaGeo::Wall { centre, .. } = geo.area else { panic!() };
    assert_eq!(run.live[0].target.base, centre);
    // Microflick: one small orb at a time, each up briefly.
    let (_, geo, mut st, mut run) = started("precision_a", |_| {});
    assert_eq!(st.setup.as_ref().unwrap().drill, "flick");
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 60 * 10, |run, _| !run.live.is_empty());
    assert_eq!(run.live.len(), 1);
    let Shape::Orb { radius } = run.live[0].target.shape else { panic!() };
    assert!((radius - 0.1).abs() < 1e-4);
    steps(&mut run, &mut st, &geo, &mut tick, 60 * 5, |_, st| st.tally.escaped > 0);
    assert_eq!(st.tally.escaped, 1, "it escaped after 2.6 x 0.5 s");
}

/// The fjord arena's pop-up pads (DIRECTION_LOG 36): with pads a field's bots appear only on them, on the pads within
/// the band, standing on the pad's surface, strafing no further than `pad_room_m`.
#[test]
fn a_field_with_pads_puts_bots_only_on_its_pads() {
    let m = modes();
    let mut def = station("field");
    // Pads at 10, 20 and 40 m (one on a 4 m platform) and a tower top at 50 m, the stand at y -1.3.
    let pads = vec![(-4.0, 8.7, 0.0), (4.0, 18.7, 0.0), (0.0, 38.7, 4.0), (6.0, 48.7, 9.0)];
    def.area = Area::Field { min: (-20.0, 5.0), max: (20.0, 60.0), pads: pads.clone() };
    let geo = def.geo();
    assert_eq!(geo.pads().len(), 4);
    let (a, b) = geo.band_fits(8.0, 16.0).unwrap();
    assert!((a - 10.0).abs() < 1e-3 && (b - 10.0).abs() < 1e-3, "only the 10 m pad is NEAR");
    assert!(geo.band_fits(60.0, 300.0).is_none(), "no pad that far");
    let mut rng = SplitMix::new(5);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        let s = geo.field_spot(&mut rng, (8.0, 56.0), 0.8, 1.0).unwrap();
        let pad = pads.iter().find(|p| (p.0 - s.at.x).abs() < 1e-4 && (p.1 - s.at.y).abs() < 1e-4).expect("on a pad");
        assert_eq!(s.z, Some(pad.2));
        assert!(s.room.0 >= -1.0 - 1e-4 && s.room.1 <= 1.0 + 1e-4, "{:?}", s.room);
        seen.insert(s.at.x.to_bits());
    }
    assert_eq!(seen.len(), 4, "every pad gets bots");
    // A run puts its bots on the pads' surfaces (a flat world: the pad's own height).
    let mut setup = Setup::default_for(&m, &def, &geo).unwrap();
    setup.band = BandPick::Custom { min_m: 35.0, max_m: 45.0 };
    let resolved = setup.resolve(&m, &def, &geo).unwrap();
    let mut st = StationState::new(0, &def.id);
    let mut run = RunCore::new(1);
    run.start(&mut st, setup, resolved, (5, "WREN"), 0.0);
    let d = GameData::embedded();
    let no_floor = |p: Vec3| p.y - 100.0;
    let ctx = StepCtx {
        data: &d,
        modes: &m,
        geo: &geo,
        tick: 1,
        tick_hz: 60,
        dt: 1.0 / 60.0,
        owner_at: Some(geo.stand),
        floor: &no_floor,
    };
    run.step(&mut st, &ctx);
    let t = &run.live[0].target;
    assert_eq!(t.base, Vec3::new(0.0, 4.0, -38.7), "35-45 m: the platform pad at 40 m, on it");
}

/// The reaction drill: a random wait before each orb (the first too), orbs near the wall's middle.
#[test]
fn the_reaction_drill_waits_a_random_while_and_lights_up_near_the_middle() {
    let m = modes();
    let r = m.drill("reaction").unwrap();
    let (lo, hi) = r.delay_s.unwrap();
    let (_, geo, mut st, mut run) = started("reaction_a", |_| {});
    assert_eq!(st.setup.as_ref().unwrap().drill, "reaction", "the reaction booths' default");
    let AreaGeo::Wall { centre, half, .. } = geo.area else { panic!() };
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 400, |_, st| st.phase == Phase::Running);
    let mut waits = Vec::new();
    for _ in 0..8 {
        let before = tick;
        steps(&mut run, &mut st, &geo, &mut tick, 600, |run, _| {
            run.live.iter().any(|l| l.target.state == TargetState::Up)
        });
        waits.push((tick - before) as f32 / 60.0);
        let l = run.live.iter().find(|l| l.target.state == TargetState::Up).unwrap();
        let off = l.target.base - centre;
        assert!(off.x.abs() <= half.x * r.wall_share + 1e-3 && off.y.abs() <= half.y * r.wall_share + 1e-3, "{off}");
        let id = l.target.id;
        let d = GameData::embedded();
        let (w, a) = mako(&d);
        run.shot_landed(&mut st, id, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 8.0)])).unwrap();
    }
    assert!(waits.iter().skip(1).all(|w| *w >= lo - 0.05 && *w <= hi + 0.05), "{waits:?}");
    let spread =
        waits.iter().skip(1).fold(0.0_f32, |m, w| m.max(*w)) - waits.iter().skip(1).fold(9.0_f32, |m, w| m.min(*w));
    assert!(spread > 0.2, "no rhythm: {waits:?}");
    assert!(st.tally.avg_down_s().is_some());
}

#[test]
fn scores_weight_accuracy_and_reward_fast_kills() {
    let m = modes();
    let rule = m.drill("round").unwrap().score;
    let mut t = Tally { points: 1000, shots: 10, hits: 10, ..Tally::default() };
    t.rescore(&rule);
    assert_eq!(t.score, 1000, "every shot hit");
    t.shots = 20;
    t.rescore(&rule);
    assert_eq!(t.score, 750, "half the shots: x 0.75");
    assert_eq!(t.accuracy(), Some(0.5));
    t.head_hits = 4;
    assert_eq!(t.head_share(), Some(0.4));
    // A quick kill earns the fast bonus.
    let (_, geo, mut st, mut run) = started("field", |_| {});
    let mut tick = 0;
    steps(&mut run, &mut st, &geo, &mut tick, 400, |run, _| !run.live.is_empty());
    let d = GameData::embedded();
    let (w, a) = mako(&d);
    let id = run.live[0].target.id;
    run.shots_fired(&mut st, 1);
    run.shot_landed(&mut st, id, tick, |t| t.shot(&d, &w, &a, &[landed(Zone::Head, 30.0)])).unwrap();
    assert_eq!(st.tally.points, rule.kill + rule.fast.unwrap().1);
    assert_eq!(st.tally.score, st.tally.points, "one shot, one hit");
    assert!(st.tally.avg_down_s().unwrap() < 0.1);
    // Bests are per player and setup.
    let mut bests = Bests::default();
    let setup = st.setup.clone().unwrap();
    assert_eq!(bests.offer(5, &setup, 900), 900);
    assert_eq!(bests.offer(5, &setup, 700), 900);
    assert_eq!(bests.get(6, &setup), None);
    let mut other = setup.clone();
    other.difficulty = "hard".into();
    assert_eq!(bests.get(5, &other), None, "another difficulty is another best");
}

#[test]
fn setups_are_checked_against_the_station() {
    let m = modes();
    let lane = station("lane_3");
    let geo = lane.geo();
    let good = Setup::default_for(&m, &lane, &geo).unwrap();
    assert!(good.resolve(&m, &lane, &geo).is_ok());
    let bad = |f: &dyn Fn(&mut Setup)| {
        let mut s = good.clone();
        f(&mut s);
        s.resolve(&m, &lane, &geo).unwrap_err()
    };
    assert_eq!(bad(&|s| s.drill = "nope".into()), SetupError::UnknownDrill);
    assert_eq!(bad(&|s| s.drill = "gridshot".into()), SetupError::NotHere);
    assert_eq!(bad(&|s| s.band = BandPick::Band("field".into())), SetupError::Band, "the free lane has no WHOLE FIELD");
    assert_eq!(bad(&|s| s.band = BandPick::Custom { min_m: 400.0, max_m: 500.0 }), SetupError::Band);
    assert_eq!(
        bad(&|s| s.band = BandPick::Custom { min_m: 30.0, max_m: 31.0 }),
        SetupError::Band,
        "narrower than a step"
    );
    assert_eq!(bad(&|s| s.behaviour = "dance".into()), SetupError::Behaviour);
    assert_eq!(bad(&|s| s.difficulty = "insane".into()), SetupError::Difficulty);
    assert_eq!(bad(&|s| s.round = 7), SetupError::Round);
    assert_eq!(bad(&|s| s.armor = 5), SetupError::Armor);
    let mut custom = good.clone();
    custom.band = BandPick::Custom { min_m: 40.0, max_m: 80.0 };
    assert_eq!(custom.resolve(&m, &lane, &geo).unwrap().band, (40.0, 80.0));
    // MIXED expands to its behaviours.
    let mut mixed = good.clone();
    mixed.behaviour = "mixed".into();
    assert_eq!(mixed.resolve(&m, &lane, &geo).unwrap().motions.len(), 4);
    // The action on the wire carries the setup.
    assert!(matches!(StationAction::Start(good.clone()), StationAction::Start(s) if s == good));
}

// ---------------------------------------------------------------------------------------------- the yard

#[test]
fn the_yards_dummies_show_what_hurt_them_and_stand_again() {
    let (d, m) = (GameData::embedded(), modes());
    let def = station("yard");
    let geo = def.geo();
    let mut st = StationState::new(19, &def.id);
    st.yard_armor = m.yard.armor;
    let mut yard = YardCore::default();
    let ev = yard.setup(&st, &ctx(&d, &m, &geo, 1, None), st.yard_armor);
    assert_eq!(ev.len(), 7, "seven dummies");
    assert!(yard.dummies.iter().all(|l| l.target.owner.is_none() && l.target.armor == 2));
    assert!(geo.in_yard(geo.stand), "the throwing pad is in the yard");
    assert!(!geo.in_yard(Vec3::ZERO));
    let id = yard.dummies[0].target.id;
    let (mark, _) = yard.hurt(id, 5, Source::Blast, m.yard.lines, |t| t.blast(&d, Zone::Torso, 60.0)).unwrap();
    assert!(mark.shield > 0.0, "the T2 halo soaked some of it");
    let r = yard.dummies[0].target.readout.clone().unwrap();
    assert_eq!(r.lines[0].source, Source::Blast);
    assert!(r.shield < halo_of_tier(&d, 2).capacity.iter().map(|(_, c)| *c).sum::<f32>());
    for _ in 0..10 {
        yard.hurt(id, 6, Source::Gas, m.yard.lines, |t| t.corrode(&d));
    }
    assert_eq!(yard.dummies[0].target.readout.as_ref().unwrap().lines.len(), m.yard.lines as usize);
    assert_eq!(yard.set_flags(id, Readout::IN_SMOKE), Some(RunEvent::Changed(id)));
    assert_eq!(yard.set_flags(id, Readout::IN_SMOKE), None, "no change, no event");
    // Down it, and it stands again after reset_s.
    while yard
        .hurt(id, 7, Source::Bullet, m.yard.lines, |t| t.blast(&d, Zone::Head, 200.0))
        .is_some_and(|(m, _)| !m.down)
    {}
    assert!(matches!(yard.dummies[0].target.state, TargetState::Down { .. }));
    for i in 0..((m.yard.reset_s * 60.0) as u32 + 2) {
        yard.step(&ctx(&d, &m, &geo, 10 + i, None));
    }
    assert_eq!(yard.dummies[0].target.state, TargetState::Up);
    let (shield, hp) = yard.dummies[0].tough.left();
    assert!(shield > 0.0 && hp > 0.0, "fresh");
}

#[test]
fn target_ids_are_tagged() {
    let id = target_id(19, 77);
    assert!(is_target_id(id));
    assert!(!is_target_id(0) && !is_target_id(0xB070_0000_0000_0001), "not the host, not a test bot");
    assert_ne!(target_id(1, 2), target_id(2, 1));
}

// ---------------------------------------------------------------------------------------------- one big range, consoles

fn fjord(id: &str) -> StationDef {
    StationsFile::embedded()
        .for_map("fjord_range")
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .unwrap_or_else(|| panic!("{id}"))
}

/// DIRECTION_LOG 37: the main range is ONE station. One run at a time: whoever starts it owns it; while it counts
/// down or runs nobody else can start it or change its setup (its console's options); the owner (or the host) stops
/// it; once it is over anyone can set it up and start it. No queue.
#[test]
fn the_main_range_runs_one_players_drill_at_a_time() {
    let m = modes();
    let def = fjord("main");
    let geo = def.geo();
    let setup = Setup::default_for(&m, &def, &geo).unwrap();
    assert_eq!(setup.drill, "lane", "the main range opens on the free lane");
    let other = console::step(&m, &def, &geo, &setup, console::ConsoleRow::Difficulty, 1);
    assert_ne!(other, setup);
    let mut st = StationState::new(0, "main");
    let mut run = RunCore::new(3);
    assert!(st.may_configure() && st.may_start(1) && st.may_start(2));
    run.start(&mut st, setup.clone(), setup.resolve(&m, &def, &geo).unwrap(), (1, "WREN"), 3.0);
    assert!(!st.may_start(2), "B waits for A's run");
    assert!(st.may_start(1), "A may start again");
    assert!(!st.may_configure(), "the console's options are locked while it runs");
    assert!(run.configure(&mut st, other.clone()).is_empty());
    assert_eq!(st.setup.as_ref(), Some(&setup), "a locked setup stays");
    assert!(!st.may_stop(2, false) && st.may_stop(2, true) && st.may_stop(1, false), "the owner or the host");
    run.stop(&mut st);
    assert!(st.may_start(2) && st.may_configure(), "free again");
    run.configure(&mut st, other.clone());
    assert_eq!(st.setup.as_ref(), Some(&other));
    // B's run; when it is over its results give way to the next setup.
    run.start(&mut st, other.clone(), other.resolve(&m, &def, &geo).unwrap(), (2, "KITE"), 0.0);
    assert_eq!((st.owner, st.phase), (Some(2), Phase::Running));
    run.stop(&mut st);
    st.tally.kills = 3;
    assert!(st.may_configure() && st.may_start(1));
    run.configure(&mut st, setup.clone());
    assert_eq!((st.phase, st.tally, st.setup.as_ref()), (Phase::Idle, Tally::default(), Some(&setup)));
}

/// The consoles' options (DIRECTION_LOG 37): each station's rows, stepping wraps round, skips the bands a station
/// does not reach, gives a new drill its defaults, and always makes a setup the host takes.
#[test]
fn console_options_step_round_and_stay_valid() {
    use console::{ConsoleRow as R, console_rows, row_value, step, step_armor};
    let m = modes();
    for s in StationsFile::embedded().for_map("fjord_range") {
        let geo = s.geo();
        let setup = Setup::default_for(&m, s, &geo);
        let rows = console_rows(&m, s, setup.as_ref());
        if s.kind == StationKind::GrenadeYard {
            assert_eq!(rows, [R::YardArmor]);
            continue;
        }
        let mut x = setup.unwrap();
        for row in &rows {
            for dir in [1, -1] {
                for _ in 0..12 {
                    x = step(&m, s, &geo, &x, *row, dir);
                    assert!(x.resolve(&m, s, &geo).is_ok(), "{}: {row:?} -> {x:?}", s.id);
                }
            }
        }
    }
    let main = fjord("main");
    let geo = main.geo();
    let s0 = Setup::default_for(&m, &main, &geo).unwrap();
    assert_eq!(console_rows(&m, &main, Some(&s0)), [R::Drill, R::Distance, R::Behaviour, R::Difficulty]);
    // Distances: every band the free lane offers that the field reaches, round and back (no TUNNEL from the deck).
    let mut seen = vec![row_value(&m, R::Distance, Some(&s0), 0)];
    let mut x = s0.clone();
    loop {
        x = step(&m, &main, &geo, &x, R::Distance, 1);
        let v = row_value(&m, R::Distance, Some(&x), 0);
        if v == seen[0] {
            break;
        }
        seen.push(v);
        assert!(seen.len() < 10);
    }
    assert_eq!(seen, ["MID", "NEAR", "FAR", "LONG", "EXTREME"]);
    assert_eq!(step(&m, &main, &geo, &s0, R::Distance, -1).band, BandPick::Band("extreme".into()), "back wraps");
    let nest = fjord("nest");
    let ng = nest.geo();
    let ns = Setup::default_for(&m, &nest, &ng).unwrap();
    let mut x = ns.clone();
    let mut nest_bands = vec![];
    for _ in 0..4 {
        x = step(&m, &nest, &ng, &x, R::Distance, 1);
        nest_bands.push(row_value(&m, R::Distance, Some(&x), 0));
    }
    assert!(nest_bands.contains(&"TUNNEL".to_string()), "the nest reaches the tunnel: {nest_bands:?}");
    // The drill row: the next drill on its defaults, the difficulty kept.
    let hard = step(&m, &main, &geo, &s0, R::Difficulty, 1);
    let ar = step(&m, &main, &geo, &hard, R::Drill, 1);
    assert_eq!((ar.drill.as_str(), ar.difficulty.as_str(), ar.use_gun), ("ar", "hard", true));
    assert_eq!(row_value(&m, R::Drill, Some(&ar), 0), "ASSAULT RIFLE");
    // Orb drills show TIME or ORBS.
    let booth = fjord("reaction_a");
    let bs = Setup::default_for(&m, &booth, &booth.geo()).unwrap();
    assert_eq!(console_rows(&m, &booth, Some(&bs)), [R::Drill, R::Round, R::Difficulty]);
    assert_eq!(R::Round.label(&m, Some(&bs)), "ORBS");
    let grid = fjord("gridshot_a");
    let gs = Setup::default_for(&m, &grid, &grid.geo()).unwrap();
    assert_eq!(console_rows(&m, &grid, Some(&gs)), [R::Drill, R::Time, R::Difficulty]);
    assert_eq!(row_value(&m, R::Time, Some(&gs), 0), "30 S");
    assert_eq!((step_armor(4, 1), step_armor(0, -1), step_armor(2, 1)), (0, 4, 3));
    assert_eq!(row_value(&m, R::YardArmor, None, 0), "NONE");
}
