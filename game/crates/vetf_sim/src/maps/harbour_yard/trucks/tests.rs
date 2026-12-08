//! Harbour Yard's trucks: each stands under the crane while the crane works it, none ever meets the yard, another
//! truck, the crane or a spawn, they are a pure function of the tick, and they push players without trapping them.

use super::*;
use crate::level::Level;
use crate::maps::design;
use crate::maps::harbour_yard::{AXIS, ffa_spawns, harbour_yard};
use crate::maps::test_util::inside_solid;
use crate::movement::MoveState;

/// A design-frame box in plan: middle, its two axes, half sizes, and its z span.
#[derive(Debug, Clone, Copy)]
struct Obb {
    mid: Vec2,
    d: Vec2,
    half: Vec2,
    z: (f32, f32),
}

impl Obb {
    fn of(s: &Shape) -> Option<Obb> {
        match *s {
            Shape::Aabb(a, b) => Some(Obb::aabb(a, b)),
            Shape::Oriented { mid, yaw, half_len, half_wid, z0, z1 } => {
                Some(Obb { mid, d: Vec2::new(yaw.cos(), yaw.sin()), half: Vec2::new(half_len, half_wid), z: (z0, z1) })
            }
            Shape::Parked => None,
        }
    }

    fn aabb(a: Vec3, b: Vec3) -> Obb {
        Obb {
            mid: Vec2::new(a.x + b.x, a.y + b.y) / 2.0,
            d: Vec2::X,
            half: Vec2::new(b.x - a.x, b.y - a.y) / 2.0,
            z: (a.z, b.z),
        }
    }

    fn radius(&self, axis: Vec2) -> f32 {
        self.half.x * self.d.dot(axis).abs() + self.half.y * self.d.perp().dot(axis).abs()
    }

    /// Whether the two overlap by more than `slack` (touching does not count).
    fn hits(&self, o: &Obb, slack: f32) -> bool {
        if self.z.1 <= o.z.0 + slack || o.z.1 <= self.z.0 + slack {
            return false;
        }
        let gap = o.mid - self.mid;
        [self.d, self.d.perp(), o.d, o.d.perp()]
            .iter()
            .all(|&a| gap.dot(a).abs() < self.radius(a) + o.radius(a) - slack)
    }
}

/// The yard's drawn, solid static brushes as design boxes.
fn statics(l: &Level) -> Vec<Obb> {
    l.world
        .brushes
        .iter()
        .filter(|b| b.blocks_players() && b.look != L::Invisible)
        .map(|b| Obb::aabb(Vec3::new(b.min.x, -b.max.z, b.min.y), Vec3::new(b.max.x, -b.min.z, b.max.y)))
        .collect()
}

fn period() -> f32 {
    trucks().period
}

#[test]
fn the_data_parses_and_every_truck_job_has_a_trip() {
    let t = trucks();
    assert_eq!(t.trips.len(), crane::script().trucks.len());
    assert_eq!(t.trips.len(), 4, "the west and east boxes each leave and come back once a loop");
    assert!(t.trips.iter().filter(|tr| tr.job.load).count() == 2);
    // the gates are mirrored about the yard's axis, and the lane runs south of the crane's south legs
    assert!((t.data.gate_x.0 + t.data.gate_x.1 - 2.0 * AXIS).abs() < 1e-3);
    assert!(LANE_Y + truck::HALF_W < super::super::CRANE_Y.0 - 0.1);
    for tr in &t.trips {
        assert!(tr.trip.duration() < t.period / 2.0, "a trip takes {} s", tr.trip.duration());
    }
}

#[test]
fn each_truck_stands_under_the_crane_while_the_crane_works_it() {
    let t = trucks();
    let m = t.data.margin_s;
    for (i, tr) in t.trips.iter().enumerate() {
        let job = tr.job;
        let want = Vec2::new(STOPS[job.stop], LANE_Y);
        let mut s = job.down - m * 0.9;
        while s <= job.up + m * 0.9 {
            let tau = tr.tau(s, t.period).unwrap_or_else(|| panic!("trip {i} is not on the map at {s}"));
            let p = tr.trip.pose(tau);
            assert!(p.trailer.0.distance(want) < 0.05, "trip {i} at {s}: its trailer is at {} not {want}", p.trailer.0);
            assert!(p.trailer.1.abs() < 1e-3, "trip {i}: it stands along the lane, heading east");
            s += 0.1;
        }
        // its box changes hands at the latch
        let tau = job.latch - tr.start;
        assert_eq!(tr.has_box(tau - 0.05), !job.load, "trip {i} before the latch");
        assert_eq!(tr.has_box(tau + 0.05), job.load, "trip {i} after the latch");
        // and the crane is down on it while it latches or lets go: the spreader at a truck's box top, over the
        // trailer's middle (a loaded truck's latch ends the latch leg, an empty one's starts it)
        let pose = crane::pose(if job.load { job.latch + 0.3 } else { job.latch - 0.3 });
        assert!((pose.hoist - crane::TRUCK_TOP).abs() < 1e-3, "trip {i}: the spreader at {}", pose.hoist);
        assert!((pose.gantry_x - want.x).abs() < 1e-3 && (pose.trolley_y - want.y).abs() < 1e-3, "trip {i}: {pose:?}");
    }
}

#[test]
fn trucks_come_and_go_off_the_site() {
    let t = trucks();
    for (i, tr) in t.trips.iter().enumerate() {
        for tau in [0.0, tr.trip.duration()] {
            let x = tr.trip.pose(tau).trailer.0.x;
            assert!(!(-25.0..130.0).contains(&x), "trip {i} shows up or goes at x {x}");
        }
    }
}

#[test]
fn no_truck_ever_meets_the_yard_another_truck_or_the_crane() {
    let l = harbour_yard();
    let walls = statics(&l);
    let t = trucks();
    let mut s = 0.0;
    while s < t.period {
        let pieces: Vec<(usize, Obb)> = t
            .pieces(s)
            .iter()
            .enumerate()
            .filter_map(|(i, (sh, _))| Obb::of(sh).map(|o| (i / PIECES_PER, o)))
            .collect();
        let crane: Vec<Obb> = crane::pieces(&crane::pose(s)).iter().map(|(_, a, b)| Obb::aabb(*a, *b)).collect();
        for (k, (trip, a)) in pieces.iter().enumerate() {
            for w in &walls {
                assert!(!a.hits(w, 0.02), "at {s} truck {trip} runs into the yard at {:?}: {a:?}", w.mid);
            }
            for (other, b) in &pieces[k + 1..] {
                assert!(other == trip || !a.hits(b, 0.0), "at {s} trucks {trip} and {other} meet at {:?}", a.mid);
            }
            for (j, c) in crane.iter().enumerate() {
                assert!(!a.hits(c, 0.02), "at {s} truck {trip} runs into the crane's piece {j}");
            }
        }
        s += 0.1;
    }
}

#[test]
fn no_spawn_is_ever_in_a_truck_path() {
    let l = harbour_yard();
    let mut spawns: Vec<Vec3> = l.spawns.iter().map(|s| s.pos).collect();
    spawns.extend(ffa_spawns().iter().map(|s| s.pos));
    let boxes: Vec<Obb> = spawns
        .iter()
        .map(|p| {
            let (x, y) = (p.x, -p.z);
            Obb::aabb(Vec3::new(x - 0.5, y - 0.5, p.y), Vec3::new(x + 0.5, y + 0.5, p.y + 1.8))
        })
        .collect();
    let t = trucks();
    let mut s = 0.0;
    while s < t.period {
        for (sh, _) in t.pieces(s) {
            let Some(o) = Obb::of(&sh) else { continue };
            for b in &boxes {
                assert!(!o.hits(b, 0.0), "at {s} a truck runs through the spawn at {:?}", b.mid);
            }
        }
        s += 0.25;
    }
}

#[test]
fn the_trucks_are_a_pure_function_of_the_tick_and_never_jump() {
    let hz = 60.0;
    let (a, _) = brushes_at(12_345, hz);
    let (b, _) = brushes_at(12_345, hz);
    assert_eq!(a, b);
    assert_eq!(a.len(), trucks().trips.len() * PIECES_PER);
    let period_ticks = (period() * hz).round() as u32;
    assert_eq!(brushes_at(7 + period_ticks, hz).0, brushes_at(7, hz).0);
    for tick in (0..period_ticks).step_by(13) {
        for m in brushes_at(tick, hz).1 {
            assert!(m.length() < 0.25, "tick {tick}: a truck jumps {m}");
        }
    }
    // the whole yard's movers: the crane's pieces, then the trucks'
    assert_eq!(crane::brushes_at(0, hz).0.len(), crane::PIECES + a.len());
}

/// Players standing in the lane as the trucks come by (and in the yard's south-west, where they turn in) are pushed
/// along, never left inside a truck, and never hurt (nothing here can).
#[test]
fn players_in_the_lane_are_pushed_never_trapped() {
    use crate::GameData;
    use crate::input::InputFrame;
    use crate::movement::{MoveModifiers, step};
    let l = harbour_yard();
    let data = GameData::embedded();
    let mods = MoveModifiers::unarmored(&data);
    let hz = 60.0;
    let t = trucks();
    let s = crane::script();
    // the first trip on its way: from a little before it sets off until it is gone
    let tr = &t.trips[0];
    let from = (tr.start.rem_euclid(t.period) * hz) as u32;
    let ticks = ((tr.trip.duration() + 2.0) * hz) as u32;
    for &(x, y) in &[(30.0, LANE_Y), (STOPS[0] + 6.0, LANE_Y - 0.8), (16.0, 6.0)] {
        let mut st = MoveState::spawn(design(x, y, 0.0), data.movement.jetpack.fuel_s);
        for k in 0..ticks {
            let tick = from + k;
            l.pose_scripted(tick, hz);
            step(&data, &l, &mut st, &InputFrame::default(), &mods, 1.0 / hz);
            assert!(
                !inside_solid(&l, &st),
                "from ({x}, {y}), {} s into the loop: inside something at {}",
                s.secs(tick, 0.0, hz),
                st.pos
            );
        }
    }
    l.pose_scripted(0, hz);
}
