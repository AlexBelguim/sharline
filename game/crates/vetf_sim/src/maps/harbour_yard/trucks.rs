//! Harbour Yard's trucks (DIRECTION_LOG 54): they drive in under the yellow crane, which loads and unloads them.
//!
//! The lane runs one way through the play space: in off the public road through a gate in the south fence, north up
//! the yard's south-west corner, east along the south corridor (between the warehouse and the yard, [`LANE_Y`])
//! under the crane's cantilever, south through the east gate and out. Each truck job of the crane's loop
//! ([`crane::Script::trucks`]) gets one trip: an empty truck comes for a box the crane loads onto it and drives off
//! with it; a loaded one brings it back. Each trip is timed so the truck stands under the crane's stop from
//! `margin_s` before the spreader starts down until `margin_s` after it is clear.
//!
//! Like the crane, a truck is collision that moves (trailer, cab and box, as oriented boxes), a pure function of the
//! match's tick, so prediction and rollback stay exact. Players can stand on a trailer or its box and ride it; a
//! truck that drives into a player pushes them (`movement::mover_push`) and never hurts them. The numbers are in
//! `game/assets/data/harbour_yard_trucks.ron`.

use super::crane::{self, LANE_Y, LOOKS, STOPS, TruckJob};
use super::{BOX_H, BOX_W, L, TWENTY};
use crate::maps::new_maps::harbour_front::data::{StopKind, TruckPace};
use crate::maps::new_maps::harbour_front::port::{Shape, Trip, TruckPose, drive_route, truck};
use crate::movement::collision::Brush;
use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

const RON: &str = include_str!("../../../../../assets/data/harbour_yard_trucks.ron");

/// The trucks' numbers (`harbour_yard_trucks.ron`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct YardTruckData {
    pub trucks: TruckPace,
    pub road_y: f32,
    pub road_x: (f32, f32),
    pub gate_x: (f32, f32),
    pub margin_s: f32,
    pub cab_colours: Vec<u8>,
}

impl YardTruckData {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| format!("harbour_yard_trucks.ron: {e}"))
    }

    /// The lead axle's route, corner to corner.
    pub fn route(&self) -> Vec<Vec2> {
        let (rx0, rx1) = self.road_x;
        let (gx0, gx1) = self.gate_x;
        let ry = self.road_y;
        [(rx0, ry), (gx0, ry), (gx0, LANE_Y), (gx1, LANE_Y), (gx1, ry), (rx1, ry)]
            .map(|(x, y)| Vec2::new(x, y))
            .to_vec()
    }
}

/// One trip: the crane job it serves, its drive, when it sets off (seconds into the crane's loop; it may be negative,
/// the loop repeats) and its cab's colour.
#[derive(Debug, Clone)]
pub struct YardTrip {
    pub job: TruckJob,
    pub trip: Trip,
    pub start: f32,
    pub colour: u8,
}

impl YardTrip {
    /// Seconds since it set off at loop time `t`, if it is on the map then.
    pub fn tau(&self, t: f32, period: f32) -> Option<f32> {
        let tau = (t - self.start).rem_euclid(period);
        (tau <= self.trip.duration()).then_some(tau)
    }

    /// Whether it carries its box `tau` seconds after it set off: a truck that is loaded has it from the latch on, one
    /// that is unloaded until the latch.
    pub fn has_box(&self, tau: f32) -> bool {
        let latch = self.job.latch - self.start;
        if self.job.load { tau >= latch } else { tau < latch }
    }
}

/// All of the trucks, worked out once.
#[derive(Debug, Clone)]
pub struct YardTrucks {
    pub data: YardTruckData,
    pub trips: Vec<YardTrip>,
    pub period: f32,
}

impl YardTrucks {
    pub fn build(data: YardTruckData, script: &crane::Script) -> YardTrucks {
        let route = data.route();
        let trips = script
            .trucks
            .iter()
            .enumerate()
            .map(|(i, job)| {
                let stand = job.up - job.down + 2.0 * data.margin_s;
                let at = Vec2::new(STOPS[job.stop], LANE_Y);
                let trip = drive_route(&route, &[(at, stand, StopKind::YardCrane)], &data.trucks);
                let start = job.down - data.margin_s - trip.stops[0].from;
                let colour = data.cab_colours.get(i).copied().unwrap_or(i as u8 % 8);
                YardTrip { job: *job, trip, start, colour }
            })
            .collect();
        YardTrucks { data, trips, period: script.period }
    }

    /// Each trip at loop time `t`: where its truck is and whether it carries its box, if it is on the map.
    pub fn poses(&self, t: f32) -> Vec<Option<(TruckPose, bool)>> {
        self.trips.iter().map(|tr| tr.tau(t, self.period).map(|tau| (tr.trip.pose(tau), tr.has_box(tau)))).collect()
    }

    /// The trucks' pieces at loop time `t`, [`PIECES_PER`] a trip (trailer, cab, box), and the look each is hit in.
    pub fn pieces(&self, t: f32) -> Vec<(Shape, L)> {
        let mut v = Vec::with_capacity(self.trips.len() * PIECES_PER);
        for (tr, pose) in self.trips.iter().zip(self.poses(t)) {
            let look = LOOKS[tr.job.stop];
            match pose {
                Some((p, has_box)) => {
                    let [trailer, cab] = p.parts();
                    let o = |(mid, yaw, half_len, half_wid): (Vec2, f32, f32, f32), z0, z1| Shape::Oriented {
                        mid,
                        yaw,
                        half_len,
                        half_wid,
                        z0,
                        z1,
                    };
                    v.push((o(trailer, 0.0, truck::DECK), L::Vehicle));
                    v.push((o(cab, 0.0, truck::CAB_H), L::Vehicle));
                    let b = (p.trailer.0, p.trailer.1, TWENTY / 2.0, BOX_W / 2.0);
                    v.push((if has_box { o(b, truck::DECK, truck::DECK + BOX_H) } else { Shape::Parked }, look));
                }
                None => v.extend([(Shape::Parked, L::Vehicle), (Shape::Parked, L::Vehicle), (Shape::Parked, look)]),
            }
        }
        v
    }
}

/// Pieces a truck has: trailer, cab, box.
pub const PIECES_PER: usize = 3;

/// Harbour Yard's trucks (embedded numbers, the crane's loop).
pub fn trucks() -> &'static YardTrucks {
    static T: OnceLock<YardTrucks> = OnceLock::new();
    T.get_or_init(|| {
        let data = YardTruckData::parse(RON).expect("harbour_yard_trucks.ron is valid");
        YardTrucks::build(data, crane::script())
    })
}

/// The trucks' collision at `tick` (after the crane's in [`crane::brushes_at`]), and how far each piece moved since
/// the tick before (Bevy frame): what a player standing on a trailer or a box rides with.
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let s = crane::script();
    let tr = trucks();
    let now = tr.pieces(s.secs(tick, 0.0, hz));
    let before = tr.pieces(s.secs(s.prev_tick(tick, hz), 0.0, hz));
    let moved = now
        .iter()
        .zip(&before)
        .map(|((a, _), (b, _))| match (a.mid(), b.mid()) {
            (Some(p), Some(q)) if p.distance(q) < 1.0 => {
                let d = p - q;
                Vec3::new(d.x, d.z, -d.y)
            }
            _ => Vec3::ZERO,
        })
        .collect();
    (now.into_iter().map(|(s, look)| s.brush(look)).collect(), moved)
}

#[cfg(test)]
mod tests;
