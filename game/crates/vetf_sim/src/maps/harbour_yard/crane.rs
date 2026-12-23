//! The yard crane's loop. The whole gantry drives east and west on its rails between three stops (the middle and
//! 12 m either side of it). At each stop it shifts that stop's 20 ft box between two spots, or (DIRECTION_LOG 54) it
//! works a truck in the lane south of it: it loads the stop's box onto an empty truck, which drives off with it, and
//! later takes the box back off a loaded truck onto the other spot. The trolley runs north-south along the beams
//! (which run on past the south legs as a cantilever over the truck lane) with the cab under its west end and the
//! spreader on four ropes under its middle; it lowers the spreader onto the box, latches, lifts it clear of heads,
//! runs to where it goes, lowers it, lets go and hoists clear. So the cover in the yard's middle alleys changes all
//! match long. Where everything is depends only on the time into the loop, which comes from the match's tick
//! ([`secs`]), so the host and every client agree without sending anything; the legs, beams, trolley, cab, spreader
//! and boxes are the level's scripted movers ([`crate::level::Level::pose_scripted`]), and a player standing on one
//! rides it ([`crate::movement::collision::CollisionWorld::carry`]). The trucks are [`super::trucks`].
//!
//! Harbour Front embeds the yard without its truck lane: it runs the [`CLASSIC`] loop (`classic_*`).

use super::{AXIS, BOX_H, BOX_W, CRANE_LEG, CRANE_TOP, CRANE_X, CRANE_Y, L, Rect, Role, TWENTY};
use crate::maps::truck_route::truck::DECK;
use crate::movement::collision::{Brush, BrushKind};
use glam::Vec3;
use std::sync::OnceLock;

/// The gantry's stops (its middle, x), in the order west, middle, east. At rest (time 0) it stands at the middle,
/// where [`CRANE_X`] puts it.
pub const STOPS: [f32; 3] = [AXIS - 12.0, AXIS, AXIS + 12.0];
/// Each stop's box: the two spots (y of its middle) it is shifted between, the box lying along x under the
/// gantry's middle. Every box starts on its first spot.
pub const SPOTS: [[f32; 2]; 3] = [[29.0, 38.0], [39.6, 46.2], [29.0, 38.0]];
/// The truck lane's middle (y): the yard's south corridor, between the warehouse's north wall (y 17.15) and the
/// crane's south legs (from [`CRANE_Y`]`.0`). A truck stands here with its trailer's middle under a stop. Its
/// spreader (2.5 m wide) over the lane just clears the warehouse roof's eaves (to y 17.55) when it runs with a box.
pub const LANE_Y: f32 = 18.8;
/// The beams' south end: they run on past the south legs as a cantilever over the truck lane, high over the
/// warehouse's eaves.
pub const BEAM_SOUTH: f32 = 16.9;
/// The spreader's underside on a truck's box (the trailer's deck plus a box).
pub const TRUCK_TOP: f32 = DECK + BOX_H;

/// One job of the loop: shift a stop's box to its other spot; load it onto an empty truck in the lane (the truck
/// drives off with it); or take it back off a loaded truck onto the spot it did not leave from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Shift(usize),
    Load(usize),
    Unload(usize),
}

/// Harbour Yard's loop: the middle box is shifted twice; the west and east boxes each leave on a truck, come back
/// on another onto their other spot, and are shifted home, so the loop comes back to where it started.
pub const ROUND: [Job; 8] = [
    Job::Shift(1),
    Job::Load(0),
    Job::Load(2),
    Job::Shift(1),
    Job::Unload(0),
    Job::Unload(2),
    Job::Shift(0),
    Job::Shift(2),
];
/// The loop without trucks (Harbour Front): the stops middle, west, middle, east, twice round.
pub const CLASSIC: [Job; 8] = [
    Job::Shift(1),
    Job::Shift(0),
    Job::Shift(1),
    Job::Shift(2),
    Job::Shift(1),
    Job::Shift(0),
    Job::Shift(1),
    Job::Shift(2),
];
/// [`Leg::at`] for a box that is away on a truck; its collision is parked under the world, at [`AWAY_Z`] (its top).
pub const AWAY: usize = 2;
pub const AWAY_Z: f32 = -50.0;
/// The spreader's underside when it runs with a box (a hung box clears heads and a truck's box under it) and when
/// it runs empty or the gantry drives (clear of the tower's top and every stack).
pub const HOIST_CARRY: f32 = 7.0;
pub const HOIST_HIGH: f32 = 9.0;
/// The spreader's frame (its collision) and the headblock the ropes hang it from, above its underside.
pub const SPREADER_H: f32 = 0.35;
pub const HEADBLOCK: f32 = 0.7;
/// The trolley beam's half width (y) and the cab: its x span at rest, half width and height under the beams.
pub const TROLLEY_HALF: f32 = 0.6;
pub const CAB_X: (f32, f32) = (47.3, 49.3);
pub const CAB_HALF: f32 = 1.2;
pub const CAB_Z: (f32, f32) = (8.2, 10.0);
/// The boxes' looks (each one container, one colour), west to east.
pub const LOOKS: [L; 3] = [L::ContainerTeal, L::ContainerOrange, L::ContainerBlue];
/// Paces: a start-up time (s) plus metres a second for the gantry, the trolley and the hoist; a pause at a stop,
/// and the time to latch or let go.
const GANTRY: (f32, f32) = (3.0, 1.2);
const TROLLEY: (f32, f32) = (1.5, 1.6);
const HOIST: (f32, f32) = (1.0, 2.0);
const REST: f32 = 6.0;
const LATCH: f32 = 1.0;
/// How many moving pieces there are ([`pieces`]).
pub const PIECES: usize = 14;

/// One step of the loop: seconds; the gantry's middle (x), the trolley's y and the spreader's underside eased from
/// the first to the second; the box hanging on the spreader, if any; and which spot each box stands on ([`AWAY`]:
/// on a truck).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub secs: f32,
    pub gantry: (f32, f32),
    pub trolley: (f32, f32),
    pub hoist: (f32, f32),
    pub carry: Option<usize>,
    pub at: [usize; 3],
}

/// A truck job of the loop, in seconds into it: the spreader starts down to the truck at `down`, the box changes
/// hands at `latch` (a loaded truck has it until then, an empty one from then on), and the spreader (or the box it
/// lifted) is clear of the truck from `up`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TruckJob {
    pub stop: usize,
    pub load: bool,
    pub down: f32,
    pub latch: f32,
    pub up: f32,
}

/// A loop, worked out once: its legs, when each starts, its length and its truck jobs.
#[derive(Debug, Clone)]
pub struct Script {
    pub legs: Vec<Leg>,
    starts: Vec<f32>,
    pub period: f32,
    pub trucks: Vec<TruckJob>,
}

fn pace(p: (f32, f32), d: f32) -> f32 {
    p.0 + d.abs() / p.1
}

impl Script {
    /// The loop of `round`, starting at rest at the middle stop with the spreader high over the middle box.
    pub fn build(round: &[Job]) -> Script {
        let mut v: Vec<Leg> = Vec::new();
        let mut trucks = Vec::new();
        let mut at = [0usize; 3];
        // the spot each box left from when it went away on a truck
        let mut left = [0usize; 3];
        let (mut gx, mut ty) = (STOPS[1], SPOTS[1][0]);
        let hi = HOIST_HIGH;
        let t_now = |v: &Vec<Leg>| v.iter().map(|l| l.secs).sum::<f32>();
        let drive = |v: &mut Vec<Leg>, gx: &mut f32, ty: &mut f32, x: f32, y: f32, at: [usize; 3]| {
            if (x - *gx).abs() > 1e-3 {
                v.push(Leg {
                    secs: pace(GANTRY, x - *gx),
                    gantry: (*gx, x),
                    trolley: (*ty, *ty),
                    hoist: (hi, hi),
                    carry: None,
                    at,
                });
                *gx = x;
            }
            if (y - *ty).abs() > 1e-3 {
                v.push(Leg {
                    secs: pace(TROLLEY, y - *ty),
                    gantry: (x, x),
                    trolley: (*ty, y),
                    hoist: (hi, hi),
                    carry: None,
                    at,
                });
                *ty = y;
            }
        };
        for &job in round {
            let s = match job {
                Job::Shift(s) | Job::Load(s) | Job::Unload(s) => s,
            };
            let x = STOPS[s];
            let leg = |secs, trolley, hoist, carry, at| Leg { secs, gantry: (x, x), trolley, hoist, carry, at };
            // where the box is picked up and where it goes: (y, the spreader's underside there)
            let (from, to) = match job {
                Job::Shift(_) => ((SPOTS[s][at[s]], BOX_H), (SPOTS[s][1 - at[s]], BOX_H)),
                Job::Load(_) => ((SPOTS[s][at[s]], BOX_H), (LANE_Y, TRUCK_TOP)),
                Job::Unload(_) => ((LANE_Y, TRUCK_TOP), (SPOTS[s][1 - left[s]], BOX_H)),
            };
            drive(&mut v, &mut gx, &mut ty, x, from.0, at);
            let mut job_down = 0.0;
            if matches!(job, Job::Unload(_)) {
                job_down = t_now(&v);
            }
            v.push(leg(pace(HOIST, hi - from.1), (from.0, from.0), (hi, from.1), None, at));
            v.push(leg(LATCH, (from.0, from.0), (from.1, from.1), None, at));
            let picked = t_now(&v);
            if let Job::Load(_) = job {
                left[s] = at[s];
            }
            v.push(leg(pace(HOIST, HOIST_CARRY - from.1), (from.0, from.0), (from.1, HOIST_CARRY), Some(s), at));
            if let Job::Unload(_) = job {
                trucks.push(TruckJob { stop: s, load: false, down: job_down, latch: picked, up: t_now(&v) });
            }
            v.push(leg(pace(TROLLEY, to.0 - from.0), (from.0, to.0), (HOIST_CARRY, HOIST_CARRY), Some(s), at));
            if let Job::Load(_) = job {
                job_down = t_now(&v);
            }
            v.push(leg(pace(HOIST, HOIST_CARRY - to.1), (to.0, to.0), (HOIST_CARRY, to.1), Some(s), at));
            at[s] = match job {
                Job::Shift(_) => 1 - at[s],
                Job::Load(_) => AWAY,
                Job::Unload(_) => 1 - left[s],
            };
            let let_go = t_now(&v);
            v.push(leg(LATCH, (to.0, to.0), (to.1, to.1), None, at));
            v.push(leg(pace(HOIST, hi - to.1), (to.0, to.0), (to.1, hi), None, at));
            if let Job::Load(_) = job {
                trucks.push(TruckJob { stop: s, load: true, down: job_down, latch: let_go, up: t_now(&v) });
            }
            v.push(leg(REST, (to.0, to.0), (hi, hi), None, at));
            ty = to.0;
        }
        // home to where the loop starts
        drive(&mut v, &mut gx, &mut ty, STOPS[1], SPOTS[1][0], at);
        let mut starts = Vec::with_capacity(v.len());
        let mut t = 0.0;
        for l in &v {
            starts.push(t);
            t += l.secs;
        }
        Script { legs: v, starts, period: t, trucks }
    }

    /// The crane `t` seconds into its loop (any value: the loop repeats).
    pub fn pose(&self, t: f32) -> Pose {
        let t = t.rem_euclid(self.period);
        let i = self.starts.partition_point(|s| *s <= t).saturating_sub(1).min(self.legs.len() - 1);
        let leg = self.legs[i];
        let k = ease((t - self.starts[i]) / leg.secs.max(1e-6));
        let lerp = |a: (f32, f32)| a.0 + (a.1 - a.0) * k;
        let (gantry_x, trolley_y, hoist) = (lerp(leg.gantry), lerp(leg.trolley), lerp(leg.hoist));
        let boxes = [0, 1, 2].map(|b| {
            if leg.carry == Some(b) {
                Vec3::new(gantry_x, trolley_y, hoist)
            } else if leg.at[b] == AWAY {
                Vec3::new(STOPS[b], SPOTS[b][0], AWAY_Z)
            } else {
                Vec3::new(STOPS[b], SPOTS[b][leg.at[b]], BOX_H)
            }
        });
        Pose { gantry_x, trolley_y, hoist, boxes }
    }

    /// The time into the loop at `tick` (plus `frac` of a tick) at `hz` ticks a second. Taken modulo a whole number of
    /// ticks before going to floats, so it stays exact however long the session runs.
    pub fn secs(&self, tick: u32, frac: f32, hz: f32) -> f32 {
        let hz = hz.max(1.0);
        let period_ticks = ((self.period * hz).round() as u32).max(1);
        ((tick % period_ticks) as f32 + frac) / hz
    }

    /// The tick before `tick`, inside the loop (at tick 0, the loop's last tick).
    pub fn prev_tick(&self, tick: u32, hz: f32) -> u32 {
        let period_ticks = ((self.period * hz.max(1.0)).round() as u32).max(1);
        (tick % period_ticks + period_ticks - 1) % period_ticks
    }

    /// The crane's collision at `tick`, and how far each piece moved since the tick before (Bevy frame): what a
    /// player standing on one rides with. A box that goes to or comes from a truck does not carry anyone along.
    pub fn brushes_at(&self, tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
        self.brushes_between(self.secs(tick, 0.0, hz), self.secs(self.prev_tick(tick, hz), 0.0, hz))
    }

    /// The crane's collision at `now` seconds into the loop, and how far each piece moved since `before`.
    pub fn brushes_between(&self, now: f32, before: f32) -> (Vec<Brush>, Vec<Vec3>) {
        let (now, before) = (brushes(&self.pose(now)), brushes(&self.pose(before)));
        let moved = now
            .iter()
            .zip(&before)
            .map(|(a, b)| {
                // (min - min) + (max - max): exactly zero for a piece that did not move
                let d = ((a.min - b.min) + (a.max - b.max)) / 2.0;
                if d.length() < 1.0 { d } else { Vec3::ZERO }
            })
            .collect();
        (now, moved)
    }
}

/// Harbour Yard's loop (with its trucks), worked out once.
pub fn script() -> &'static Script {
    static S: OnceLock<Script> = OnceLock::new();
    S.get_or_init(|| Script::build(&ROUND))
}

/// Harbour Front's loop (no trucks), worked out once.
pub fn classic() -> &'static Script {
    static S: OnceLock<Script> = OnceLock::new();
    S.get_or_init(|| Script::build(&CLASSIC))
}

/// Harbour Yard's loop's legs.
pub fn legs() -> Vec<Leg> {
    script().legs.clone()
}

/// The loop's length (s).
pub fn period() -> f32 {
    script().period
}

/// The time into Harbour Yard's loop at `tick` (plus `frac` of a tick, for drawing between ticks) at `hz` ticks a
/// second.
pub fn secs(tick: u32, frac: f32, hz: f32) -> f32 {
    script().secs(tick, frac, hz)
}

/// Where the crane is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The gantry's middle (x).
    pub gantry_x: f32,
    pub trolley_y: f32,
    /// The spreader's underside.
    pub hoist: f32,
    /// Each box's top middle, west to east (at [`AWAY_Z`] while it is away on a truck).
    pub boxes: [Vec3; 3],
}

impl Pose {
    /// Whether box `b` is away on a truck.
    pub fn away(&self, b: usize) -> bool {
        self.boxes[b].z < AWAY_Z + 1.0
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Harbour Yard's crane `t` seconds into its loop.
pub fn pose(t: f32) -> Pose {
    script().pose(t)
}

/// The moving pieces at `p`: what each is and its box's corners in the design frame. Always [`PIECES`] of them
/// in the same order: four legs, four beams, the trolley, the cab, the spreader, the three boxes.
pub fn pieces(p: &Pose) -> Vec<(Role, Vec3, Vec3)> {
    footprints(p)
        .into_iter()
        .map(|(role, r, z0, z1)| (role, Vec3::new(r.x0, r.y0, z0), Vec3::new(r.x1, r.y1, z1)))
        .collect()
}

fn footprints(p: &Pose) -> Vec<(Role, Rect, f32, f32)> {
    let dx = p.gantry_x - AXIS;
    let (x0, x1) = (CRANE_X.0 + dx, CRANE_X.1 + dx);
    let (y0, y1) = CRANE_Y;
    let (z0, z1) = CRANE_TOP;
    let l = CRANE_LEG;
    let ys = BEAM_SOUTH;
    let mut v = Vec::with_capacity(PIECES);
    for (x, y) in [(x0, y0), (x1 - l, y0), (x0, y1 - l), (x1 - l, y1 - l)] {
        v.push((Role::CraneLeg, Rect::new(x, y, x + l, y + l), 0.0, z0));
    }
    for r in [
        Rect::new(x0, ys, x0 + l, y1),
        Rect::new(x1 - l, ys, x1, y1),
        Rect::new(x0 + l, ys, x1 - l, ys + l),
        Rect::new(x0 + l, y1 - l, x1 - l, y1),
    ] {
        v.push((Role::CraneBeam, r, z0, z1));
    }
    let y = p.trolley_y;
    let half_len = TWENTY / 2.0;
    let gx = p.gantry_x;
    v.push((Role::CraneTrolley, Rect::new(x0 + l, y - TROLLEY_HALF, x1 - l, y + TROLLEY_HALF), z0, z1));
    v.push((Role::CraneCab, Rect::new(CAB_X.0 + dx, y - CAB_HALF, CAB_X.1 + dx, y + CAB_HALF), CAB_Z.0, CAB_Z.1));
    v.push((
        Role::Spreader,
        Rect::new(gx - half_len - 0.05, y - BOX_W / 2.0 - 0.03, gx + half_len + 0.05, y + BOX_W / 2.0 + 0.03),
        p.hoist,
        p.hoist + SPREADER_H,
    ));
    for b in p.boxes {
        v.push((
            Role::Containers { along_x: true },
            Rect::new(b.x - half_len, b.y - BOX_W / 2.0, b.x + half_len, b.y + BOX_W / 2.0),
            b.z - BOX_H,
            b.z,
        ));
    }
    v
}

/// The look a moving piece is drawn and hit in: piece `i` of [`pieces`].
pub fn look(i: usize, role: Role) -> L {
    match role {
        Role::Containers { .. } => LOOKS[(i + 3).saturating_sub(PIECES).min(2)],
        Role::CraneCab => L::Metal,
        _ => L::Accent,
    }
}

/// The moving pieces' collision at `p` (Bevy frame), in [`pieces`]' order.
pub fn brushes(p: &Pose) -> Vec<Brush> {
    footprints(p)
        .into_iter()
        .enumerate()
        .map(|(i, (role, r, z0, z1))| {
            let (min, max) = r.bevy_box(z0, z1);
            Brush::cuboid(min, max, BrushKind::Solid).with_look(look(i, role))
        })
        .collect()
}

/// Harbour Yard's scripted movers at `tick`: the crane's [`PIECES`] pieces, then its trucks'
/// ([`super::trucks::brushes_at`]), and how far each moved since the tick before (Bevy frame).
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let (mut brushes, mut moved) = script().brushes_at(tick, hz);
    let (tb, tm) = super::trucks::brushes_at(tick, hz);
    brushes.extend(tb);
    moved.extend(tm);
    (brushes, moved)
}

/// The crane alone on the [`CLASSIC`] loop at `tick` (Harbour Front).
pub fn classic_brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    classic().brushes_at(tick, hz)
}

// ---------------------------------------------------------------- the campaign: a crane that waits until called

/// The crane's id as a mission names it (`design/systems/CAMPAIGN.md` 6.2, `crate::movers`).
pub const MOVER_ID: &str = "yard_crane";

/// Its per-stop scripts a mission can call (each starts from the loop's rest: the gantry at the middle stop, the
/// spreader high over the middle box's first spot, every box on its first spot), and the job each plays: shift that
/// stop's box to its other spot, then drive home. The middle one moves the orange box (NIGHT SHIFT, CAMPAIGN.md 7.7).
pub const STOP_SCRIPTS: [&str; 3] = ["west_shift", "middle_shift", "east_shift"];

/// A per-stop script, worked out once ([`STOP_SCRIPTS`]).
pub fn stop_script(name: &str) -> Option<&'static Script> {
    static S: OnceLock<[Script; 3]> = OnceLock::new();
    let all = S.get_or_init(|| [0, 1, 2].map(|s| Script::build(&[Job::Shift(s)])));
    STOP_SCRIPTS.iter().position(|n| *n == name).map(|i| &all[i])
}

impl Script {
    /// The script played once, `t` seconds after it was called: before 0 at its start, after its end held there.
    pub fn pose_once(&self, t: f32) -> Pose {
        let t = t.clamp(0.0, self.period);
        if t >= self.period {
            // the last leg's end (not the wrap back to the start)
            let i = self.legs.len() - 1;
            let leg = self.legs[i];
            let boxes = [0, 1, 2].map(|b| {
                if leg.at[b] == AWAY {
                    Vec3::new(STOPS[b], SPOTS[b][0], AWAY_Z)
                } else {
                    Vec3::new(STOPS[b], SPOTS[b][leg.at[b]], BOX_H)
                }
            });
            return Pose { gantry_x: leg.gantry.1, trolley_y: leg.trolley.1, hoist: leg.hoist.1, boxes };
        }
        self.pose(t)
    }
}

/// Where the crane is for a mission's movers at raid tick `tick` (plus `frac` of a tick): with its cycle on and no run,
/// the loop as always; with a run, its script played once; with its cycle off and no run, at rest (the loop's start).
pub fn pose_with_runs(runs: &crate::movers::MoverRuns, tick: u32, frac: f32, hz: f32) -> Pose {
    if let Some(run) = runs.run(MOVER_ID)
        && let Some(s) = stop_script(&run.script)
    {
        return s.pose_once(run.played_s(tick, frac, hz));
    }
    if runs.cycle_off(MOVER_ID) {
        return script().pose(0.0);
    }
    pose(secs(tick, frac, hz))
}

/// Whether the yard's trucks run: they work with the crane's loop, so not while a mission has its cycle off.
pub fn trucks_run(runs: &crate::movers::MoverRuns) -> bool {
    !runs.cycle_off(MOVER_ID) && runs.run(MOVER_ID).is_none()
}

/// Harbour Yard's scripted movers at raid tick `tick` with a mission's movers ([`brushes_at`] when there are none):
/// the crane posed by [`pose_with_runs`], and the trucks only while the crane's loop runs.
pub fn brushes_at_runs(tick: u32, hz: f32, runs: &crate::movers::MoverRuns) -> (Vec<Brush>, Vec<Vec3>) {
    if runs.is_empty() {
        return brushes_at(tick, hz);
    }
    let now = brushes(&pose_with_runs(runs, tick, 0.0, hz));
    let before = brushes(&pose_with_runs(runs, tick.saturating_sub(1), 0.0, hz));
    let mut moved: Vec<Vec3> = now
        .iter()
        .zip(&before)
        .map(|(a, b)| {
            // (min - min) + (max - max): exactly zero for a piece that did not move
            let d = ((a.min - b.min) + (a.max - b.max)) / 2.0;
            if d.length() < 1.0 { d } else { Vec3::ZERO }
        })
        .collect();
    let mut brushes = now;
    if trucks_run(runs) {
        let (tb, tm) = super::trucks::brushes_at(tick, hz);
        brushes.extend(tb);
        moved.extend(tm);
    }
    (brushes, moved)
}

#[cfg(test)]
mod campaign_tests {
    use super::*;
    use crate::movers::MoverRuns;

    /// Each stop's script starts at the loop's rest, moves only its own box to the other spot, and ends there.
    #[test]
    fn a_stop_script_shifts_its_box_and_holds_at_the_end() {
        let rest = script().pose(0.0);
        for (s, name) in STOP_SCRIPTS.iter().enumerate() {
            let sc = stop_script(name).unwrap();
            assert!(sc.period > 15.0 && sc.period < 90.0, "{name}: {}", sc.period);
            assert_eq!(sc.pose_once(0.0), rest, "{name} starts at rest");
            assert_eq!(sc.pose_once(-3.0), rest);
            let end = sc.pose_once(sc.period + 50.0);
            for b in 0..3 {
                let want = if b == s { SPOTS[b][1] } else { SPOTS[b][0] };
                assert!((end.boxes[b].y - want).abs() < 1e-3, "{name}: box {b} at {}", end.boxes[b].y);
                assert!((end.boxes[b].z - BOX_H).abs() < 1e-3, "{name}: box {b} on the ground");
            }
            assert!((end.gantry_x - STOPS[1]).abs() < 1e-3, "{name} drives home");
            // nothing jumps on the way
            let mut prev = sc.pose_once(0.0);
            let mut t = 0.0;
            while t <= sc.period + 0.1 {
                let p = sc.pose_once(t);
                assert!(
                    (p.gantry_x - prev.gantry_x).abs() < 0.5 && (p.hoist - prev.hoist).abs() < 0.5,
                    "{name} at {t}"
                );
                for b in 0..3 {
                    assert!(p.boxes[b].distance(prev.boxes[b]) < 0.5, "{name}: box {b} jumps at {t}");
                }
                prev = p;
                t += 0.05;
            }
        }
        assert!(stop_script("nowhere").is_none());
    }

    /// The host and a client pose the crane from the same run record and tick alike, pauses included; with its cycle
    /// off and no run it rests; without a mission it runs its loop.
    #[test]
    fn host_and_client_agree_on_a_called_crane() {
        let hz = 60.0;
        let mut host = MoverRuns { cycles_off: vec![MOVER_ID.into()], ..Default::default() };
        let sc_at = |ticks: u32| stop_script("middle_shift").unwrap().pose_once(ticks as f32 / hz);
        for tick in [0, 100, 5000] {
            assert_eq!(pose_with_runs(&host, tick, 0.0, hz), script().pose(0.0), "it waits at rest");
            assert!(brushes_at_runs(tick, hz, &host).1.iter().all(|m| *m == Vec3::ZERO));
        }
        assert_eq!(brushes_at_runs(0, hz, &host).0.len(), PIECES, "no trucks while it waits");
        host.start(MOVER_ID, "middle_shift", 600);
        host.pause(MOVER_ID, 900);
        // paused from 900: the same pose all the while (a record answers for its present, not its past)
        assert_eq!(pose_with_runs(&host, 950, 0.0, hz), pose_with_runs(&host, 1490, 0.0, hz));
        assert_eq!(pose_with_runs(&host, 1490, 0.5, hz), sc_at(300));
        host.resume(MOVER_ID, 1500);
        // the client got the record over the wire
        let client: MoverRuns = ron::from_str(&ron::to_string(&host).unwrap()).unwrap();
        let sc = stop_script("middle_shift").unwrap();
        for tick in (0..4000).step_by(7) {
            let (a, b) = (brushes_at_runs(tick, hz, &host), brushes_at_runs(tick, hz, &client));
            assert_eq!(a.0, b.0, "tick {tick}");
            assert_eq!(a.1, b.1, "tick {tick}");
        }
        // after the pause the run is 600 ticks late
        assert_eq!(pose_with_runs(&host, 1600, 0.0, hz), sc.pose_once(400.0 / hz));
        // the middle box ends on its other spot
        let end = pose_with_runs(&host, 600 + 600 + (sc.period * hz) as u32 + 10, 0.0, hz);
        assert!((end.boxes[1].y - SPOTS[1][1]).abs() < 1e-3);
        // no mission: the loop
        assert_eq!(brushes_at_runs(321, hz, &MoverRuns::default()), brushes_at(321, hz));
    }
}
