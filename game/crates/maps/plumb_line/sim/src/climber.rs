//! SKYFOOT's signature system: **the climber on its timetable** (MAP.md 5, 8 M1-M2, 9.1).
//!
//! Every `period_s` the climber car comes down out of the sky, docks in the anchor's cradle, waits while its four
//! boarding gates open and close, and departs; 50 seconds later (32 when the Lamp House is powered: express) it
//! reaches the lock altitude, where the beam takes everyone aboard. The counterweight sledges in the Tension Hall run
//! north as the car docks and back as it leaves. Everything here is a **pure function of the time and the switch
//! log** ([`SwitchLog`]: the lamp power and the slack lever, host-authoritative events): the host and every client
//! pose the same car on the same tick, prediction and rollback included, and nothing is sent for the movers.
//!
//! The car, the gates and the sledges are the level's scripted movers ([`brushes_at`], through
//! `maps::scripted_at`): a player standing on the deck or the roof is lifted by the controller's unstick (one tick's
//! rise at a time, so the climb is capped below `step_height` a tick) and carried sideways by
//! [`crate::movement::collision::CollisionWorld::carry`]. The numbers are `assets/data/new_maps/plumb_line.ron`.

use super::data::{Car, PlumbData};
use super::layout::{CRADLE, FENCE_H, FENCE_HALF, GATE_W, PLATFORM_Z, SLEDGES};
use crate::maps::{Dir, Rect};
use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::Vec3;

// ---------------------------------------------------------------------------------------------- curves

/// A monotone cubic through `(t, z)` points (Fritsch-Carlson): it never overshoots, so a climbing curve never
/// sinks. Clamped to the first and last points outside them.
pub fn monotone(points: &[(f32, f32)], t: f32) -> f32 {
    let n = points.len();
    if n == 0 {
        return 0.0;
    }
    if n == 1 || t <= points[0].0 {
        return points[0].1;
    }
    if t >= points[n - 1].0 {
        return points[n - 1].1;
    }
    let slopes: Vec<f32> = points.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0).max(1e-6)).collect();
    let mut m = vec![0.0f32; n];
    m[0] = slopes[0];
    m[n - 1] = slopes[n - 2];
    for i in 1..n - 1 {
        let (a, b) = (slopes[i - 1], slopes[i]);
        m[i] = if a * b <= 0.0 { 0.0 } else { (a + b) / 2.0 };
    }
    for i in 0..n - 1 {
        let d = slopes[i];
        if d.abs() < 1e-9 {
            m[i] = 0.0;
            m[i + 1] = 0.0;
            continue;
        }
        let (a, b) = (m[i] / d, m[i + 1] / d);
        let s = a * a + b * b;
        if s > 9.0 {
            let k = 3.0 / s.sqrt();
            m[i] = k * a * d;
            m[i + 1] = k * b * d;
        }
    }
    let i = points.windows(2).position(|w| t < w[1].0).unwrap_or(n - 2);
    let (t0, z0) = points[i];
    let (t1, z1) = points[i + 1];
    let h = t1 - t0;
    let u = (t - t0) / h;
    let (u2, u3) = (u * u, u * u * u);
    z0 * (2.0 * u3 - 3.0 * u2 + 1.0)
        + m[i] * h * (u3 - 2.0 * u2 + u)
        + z1 * (-2.0 * u3 + 3.0 * u2)
        + m[i + 1] * h * (u3 - u2)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 0 before `a`, 1 after `b`, eased between.
fn ramp(t: f64, a: f64, b: f64) -> f32 {
    if b <= a {
        return if t >= a { 1.0 } else { 0.0 };
    }
    ease(((t - a) / (b - a)) as f32)
}

// ---------------------------------------------------------------------------------------------- the switch log

/// What a switch did (MAP.md 8: I1 the lamp power, I2 the slack lever).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchKind {
    LampOn,
    LampOff,
    SlackPulled,
}

/// One switch event, at match time `at_s` (seconds from tick 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchEvent {
    pub at_s: f64,
    pub kind: SwitchKind,
}

/// The host's switch log, in time order. A late joiner gets it whole; with it the movers are a pure function of the
/// tick again. Empty: no switch ever thrown (what `maps::scripted_at` uses until the coordinator hooks it up).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SwitchLog {
    pub events: Vec<SwitchEvent>,
}

impl SwitchLog {
    /// Whether the Lamp House is powered at `t`.
    pub fn lamp_on(&self, t: f64) -> bool {
        self.events
            .iter()
            .filter(|e| e.at_s <= t && matches!(e.kind, SwitchKind::LampOn | SwitchKind::LampOff))
            .last()
            .is_some_and(|e| e.kind == SwitchKind::LampOn)
    }

    /// Whether the host should accept a slack pull at `t` (inside the cycle's window, the first one this cycle).
    pub fn slack_allowed(&self, d: &PlumbData, t: f64) -> bool {
        let k = cycle_of(d, t);
        let n = nominal_departure(d, k);
        let (w0, w1) = d.switches.slack_window;
        let inside = t >= n + w0 as f64 && t <= n + w1 as f64;
        inside && !self.slack_in(d, k)
    }

    fn slack_in(&self, d: &PlumbData, k: i64) -> bool {
        let n = nominal_departure(d, k);
        let (w0, w1) = d.switches.slack_window;
        self.events
            .iter()
            .any(|e| e.kind == SwitchKind::SlackPulled && e.at_s >= n + w0 as f64 && e.at_s <= n + w1 as f64)
    }
}

// ---------------------------------------------------------------------------------------------- the timetable

/// The time at `tick` (plus `frac` of a tick, for drawing between ticks) at `hz` ticks a second.
pub fn secs(tick: u32, frac: f32, hz: f32) -> f64 {
    (tick as f64 + frac as f64) / hz.max(1.0) as f64
}

/// The nominal departure of cycle `k` (0 = the one at `first_departure_s`).
pub fn nominal_departure(d: &PlumbData, k: i64) -> f64 {
    d.timetable.first_departure_s as f64 + k as f64 * d.timetable.period_s as f64
}

/// The cycle whose nominal departure is nearest `t` (each cycle owns half a period either side of it).
pub fn cycle_of(d: &PlumbData, t: f64) -> i64 {
    let p = d.timetable.period_s as f64;
    ((t - d.timetable.first_departure_s as f64 + p / 2.0) / p).floor() as i64
}

/// One cycle's departure as the switch log has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Departure {
    pub cycle: i64,
    /// The timetable's time and the real one (later by the slack delay if the lever was pulled).
    pub nominal_s: f64,
    pub at_s: f64,
    pub delayed: bool,
    /// The Lamp House was powered at departure: the express ascent.
    pub express: bool,
}

impl Departure {
    pub fn of(d: &PlumbData, k: i64, log: &SwitchLog) -> Departure {
        let nominal_s = nominal_departure(d, k);
        let delayed = log.slack_in(d, k);
        let at_s = nominal_s + if delayed { d.switches.slack_delay_s as f64 } else { 0.0 };
        Departure { cycle: k, nominal_s, at_s, delayed, express: log.lamp_on(at_s) }
    }

    /// The ascent this departure climbs.
    pub fn ascent<'a>(&self, d: &'a PlumbData) -> &'a [(f32, f32)] {
        if self.express { &d.climber.ascent_express } else { &d.climber.ascent }
    }

    /// When the car reaches the lock altitude and the beam takes the riders (MAP.md 9.1).
    pub fn lock_s(&self, d: &PlumbData) -> f64 {
        self.at_s + self.ascent(d).last().map_or(0.0, |p| p.0) as f64
    }
}

/// Where the car is in its cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Out of sight, above the sky (no collision).
    Gone,
    Descending,
    Docked,
    /// Departed, climbing to the lock.
    Ascending,
    /// Past the lock, climbing out of sight.
    Leaving,
}

/// The whole timetable at one moment: the car, its gates, the sledges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    pub departure: Departure,
    pub phase: Phase,
    /// The car's deck height (design z), also while it is out of sight (for the art).
    pub deck_z: f32,
    /// Whether the car has collision now (not while out of sight, nor `release_s` after the lock).
    pub collides: bool,
    /// The boarding gates: 0 closed, 1 open.
    pub gates_open: f32,
    /// The counterweight sledges' run north (m, 0 at rest).
    pub sledge_y: f32,
    /// Seconds since this cycle's departure (negative before it).
    pub since_departure: f32,
    /// How far up the Shift Incline's car is (0 the foot, 1 the head; [`super::incline::along`]).
    pub incline: f32,
}

impl State {
    pub fn at(d: &PlumbData, t: f64, log: &SwitchLog) -> State {
        let k = cycle_of(d, t);
        let dep = Departure::of(d, k, log);
        let c = &d.climber;
        let rel = (t - dep.nominal_s) as f32;
        let s = (t - dep.at_s) as f32;
        let lock = dep.ascent(d).last().map_or(0.0, |p| p.0);
        let after_end = c.after_lock.last().map_or(0.0, |p| p.0);
        let (first, last) = (c.descent.first().map_or(0.0, |p| p.0), c.descent.last().map_or(0.0, |p| p.0));
        let (phase, deck_z, collides) = if rel < first {
            (Phase::Gone, c.gone_z, false)
        } else if rel < last {
            (Phase::Descending, monotone(&c.descent, rel), true)
        } else if s < 0.0 {
            (Phase::Docked, c.dock_z, true)
        } else if s < lock {
            (Phase::Ascending, monotone(dep.ascent(d), s), true)
        } else if s - lock < after_end {
            (Phase::Leaving, monotone(&c.after_lock, s - lock), s - lock < c.release_s)
        } else {
            (Phase::Gone, c.gone_z, false)
        };
        let g = &c.gates;
        let open_at = dep.nominal_s + g.open_s as f64;
        let close_at = dep.at_s + g.close_s as f64;
        let slide = g.slide_s as f64;
        let gates_open = ramp(t, open_at, open_at + slide) * (1.0 - ramp(t, close_at - slide, close_at));
        let sl = &d.sledges;
        let up = ramp(t, dep.nominal_s + sl.up.0 as f64, dep.nominal_s + sl.up.1 as f64);
        let down = ramp(t, dep.at_s + sl.down.0 as f64, dep.at_s + sl.down.1 as f64);
        let sledge_y = sl.travel_m * (up - down).max(0.0);
        let incline = super::incline::along(&d.incline, t);
        State { departure: dep, phase, deck_z, collides, gates_open, sledge_y, since_departure: s, incline }
    }

    /// Whether a player can still get aboard by the late ways (a jet from the platform, the collar leap).
    pub fn late_boarding(&self, d: &PlumbData) -> bool {
        self.phase == Phase::Ascending && self.since_departure <= d.climber.leap_until_s
    }

    /// Whether the car's CARGO PODs can be opened (MAP.md 9.1: only after departure, until the lock).
    pub fn pods_open(&self, d: &PlumbData) -> bool {
        self.phase == Phase::Ascending && self.since_departure >= d.climber.pods_open_from_s
    }
}

// ---------------------------------------------------------------------------------------------- the moving pieces

/// What a moving piece is, for the art.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    CarFloor,
    /// The drive block in the middle: it grips the ribbon and is the riders' hard cover.
    CarDrive,
    CarPost,
    CarPanel,
    CarRoof,
    CarRail,
    CarStair,
    /// A CARGO POD (CONTAINERS.md `climber_pod`), 0 or 1.
    CarPod(u8),
    /// A boarding gate's leaf, 0..4 (south, east, north, west).
    Gate(u8),
    /// A counterweight sledge, 0..4.
    Sledge(u8),
    /// The Shift Incline's car (STORY_LAYOUT.md 8, [`super::incline`]): its deck, its west and east rails.
    InclineDeck,
    InclineRail(u8),
}

/// One moving piece in the design frame: its footprint, heights, and (the car's stair) the way it rises.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoverPiece {
    pub part: Part,
    pub(crate) rect: Rect,
    pub z0: f32,
    pub z1: f32,
    pub(crate) rise: Option<Dir>,
    pub kind: BrushKind,
    pub look: Look,
}

/// Where the car's collision waits while it has none (far below the kill plane: nothing can reach it there).
pub const PARKED_Z: f32 = -2000.0;

/// The car's stair (in car coordinates: across x, along y from its foot to its head) and the roof hatch over it.
const STAIR: (f32, f32, f32, f32) = (3.0, -4.5, 4.4, 3.0);
const HATCH_FROM: f32 = -1.5;
/// The two CARGO PODs (CONTAINERS.md `climber_pod`, 1.65 x 1.15 x 1.65): their centres in car coordinates.
pub const POD_SIZE: (f32, f32, f32) = (1.65, 1.15, 1.65);
pub const PODS: [(f32, f32); 2] = [(-5.0, -4.0), (-5.0, 4.0)];
/// The stair slab's thickness under its slope.
const STAIR_SLAB: f32 = 0.35;

/// The car's pieces with its deck at `deck_z`, always in the same order.
pub fn car_pieces(car: &Car, deck_z: f32) -> Vec<MoverPiece> {
    let (cx, cy) = CRADLE;
    let at = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::new(cx + x0, cy + y0, cx + x1, cy + y1);
    let z = deck_z;
    let w = car.half_w;
    let p = |part, rect, z0, z1, look| MoverPiece { part, rect, z0, z1, rise: None, kind: BrushKind::Solid, look };
    let mut v = Vec::with_capacity(28);
    v.push(p(Part::CarFloor, at(-w, -w, w, w), z - car.floor_t, z, Look::Floor));
    let dh = car.drive_half;
    v.push(p(Part::CarDrive, at(-dh, -dh, dh, dh), z, z + car.drive_top, Look::Metal));
    let post = 0.4;
    let roof = z + car.roof_z;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x0, y0) = (if sx < 0.0 { -w } else { w - post }, if sy < 0.0 { -w } else { w - post });
        v.push(p(Part::CarPost, at(x0, y0, x0 + post, y0 + post), z, roof, Look::Metal));
    }
    // waist panels: two per side, the boarding gap in the middle
    let (t, g) = (0.15, car.gap_w / 2.0);
    let ph = z + car.panel_h;
    for side in 0..4 {
        for (a0, a1) in [(-w + post, -g), (g, w - post)] {
            let r = match side {
                0 => at(a0, -w, a1, -w + t),
                1 => at(w - t, a0, w, a1),
                2 => at(a0, w - t, a1, w),
                _ => at(-w, a0, -w + t, a1),
            };
            v.push(p(Part::CarPanel, r, z, ph, Look::Accent));
        }
    }
    // the roof round the drive block and the stair's hatch
    let (sx0, sy0, sx1, sy1) = STAIR;
    let hatch = at(sx0, HATCH_FROM, sx1, sy1);
    for r in at(-w, -w, w, w).subtract(&at(-dh, -dh, dh, dh)) {
        for q in r.subtract(&hatch) {
            v.push(p(Part::CarRoof, q, roof, roof + car.roof_t, Look::Roof));
        }
    }
    let top = roof + car.roof_t;
    let rt = 0.1;
    for r in
        [at(-w, -w, w, -w + rt), at(-w, w - rt, w, w), at(-w, -w + rt, -w + rt, w - rt), at(w - rt, -w + rt, w, w - rt)]
    {
        v.push(p(Part::CarRail, r, top, top + car.rail_h, Look::Metal));
    }
    v.push(MoverPiece {
        part: Part::CarStair,
        rect: at(sx0, sy0, sx1, sy1),
        z0: z,
        z1: top,
        rise: Some(Dir::North),
        kind: BrushKind::Solid,
        look: Look::Metal,
    });
    let (pl, pw, phh) = POD_SIZE;
    for (i, (u, w2)) in PODS.into_iter().enumerate() {
        v.push(p(
            Part::CarPod(i as u8),
            at(u - pl / 2.0, w2 - pw / 2.0, u + pl / 2.0, w2 + pw / 2.0),
            z,
            z + phh,
            Look::Prop,
        ));
    }
    v
}

/// How many pieces the car has ([`car_pieces`]).
pub fn car_piece_count() -> usize {
    car_pieces(&PlumbData::embedded().climber.car, 0.0).len()
}

/// The gate leaves' thickness and how far outside the fence they run.
pub const GATE_T: f32 = 0.15;
pub const GATE_OUT: f32 = 0.3;

/// The four gate leaves, `open` 0 (across their gaps) to 1 (slid clear along the fence).
pub fn gate_pieces(open: f32) -> Vec<MoverPiece> {
    let (cx, cy) = CRADLE;
    let h = FENCE_HALF;
    let (g, o, t) = (GATE_W / 2.0 + 0.2, GATE_OUT, GATE_T);
    let slide = open.clamp(0.0, 1.0) * (GATE_W + 0.4);
    let z0 = PLATFORM_Z;
    (0..4u8)
        .map(|i| {
            let r = match i {
                0 => Rect::new(cx - g + slide, cy - h - o - t, cx + g + slide, cy - h - o),
                1 => Rect::new(cx + h + o, cy - g + slide, cx + h + o + t, cy + g + slide),
                2 => Rect::new(cx - g - slide, cy + h + o, cx + g - slide, cy + h + o + t),
                _ => Rect::new(cx - h - o - t, cy - g - slide, cx - h - o, cy + g - slide),
            };
            MoverPiece {
                part: Part::Gate(i),
                rect: r,
                z0,
                z1: z0 + FENCE_H,
                rise: None,
                kind: BrushKind::PlayerClip,
                look: Look::Fence,
            }
        })
        .collect()
}

/// The four sledges, `y` metres north of where they rest.
pub fn sledge_pieces(y: f32) -> Vec<MoverPiece> {
    SLEDGES
        .iter()
        .enumerate()
        .map(|(i, &(r, z0, z1))| MoverPiece {
            part: Part::Sledge(i as u8),
            rect: Rect::new(r.x0, r.y0 + y, r.x1, r.y1 + y),
            z0,
            z1,
            rise: None,
            kind: BrushKind::Solid,
            look: Look::Concrete,
        })
        .collect()
}

/// Every moving piece at `s`, in a fixed order: the car (parked far below while it has no collision), the gates,
/// the sledges, the Shift Incline's car.
pub fn pieces(d: &PlumbData, s: &State) -> Vec<MoverPiece> {
    let deck = if s.collides { s.deck_z } else { PARKED_Z };
    let mut v = car_pieces(&d.climber.car, deck);
    v.extend(gate_pieces(s.gates_open));
    v.extend(sledge_pieces(s.sledge_y));
    v.extend(super::incline::pieces(&d.incline, s.incline));
    v
}

/// A sloped stair slab: the ramp over `r` from `z0` up to `z1` toward `rise`, cut off [`STAIR_SLAB`] under its
/// slope (so there is head room under its high end). After Harbour Yard's `stair_slab` (maps/harbour_yard.rs).
pub(crate) fn stair_slab(r: Rect, z0: f32, z1: f32, rise: Dir, kind: BrushKind, look: Look) -> Brush {
    let (min, max) = r.bevy_box(z0, z1);
    let mut br = Brush::ramp(min, max, rise.bevy(), kind).with_look(look);
    let slope = *br.planes.last().expect("a ramp has its slope plane");
    br.planes.push(Plane { normal: -slope.normal, dist: -(slope.dist - STAIR_SLAB * slope.normal.y) });
    br
}

impl MoverPiece {
    /// Its box in the design frame (min and max corners), for the art crate.
    pub fn design_box(&self) -> (Vec3, Vec3) {
        (Vec3::new(self.rect.x0, self.rect.y0, self.z0), Vec3::new(self.rect.x1, self.rect.y1, self.z1))
    }

    pub fn brush(&self) -> Brush {
        match self.rise {
            Some(dir) => stair_slab(self.rect, self.z0, self.z1, dir, self.kind, self.look),
            None => {
                let (min, max) = self.rect.bevy_box(self.z0, self.z1);
                Brush::cuboid(min, max, self.kind).with_look(self.look)
            }
        }
    }
}

/// The movers' collision at `t` with `log`, in [`pieces`]' order.
pub fn brushes(d: &PlumbData, t: f64, log: &SwitchLog) -> Vec<Brush> {
    pieces(d, &State::at(d, t, log)).iter().map(MoverPiece::brush).collect()
}

/// The movers' collision at `tick`, and how far each moved since the tick before (Bevy frame): what a player standing
/// on one rides with. No switches thrown (the switch log is not hooked up yet: BUILD_NOTES "Requests").
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    brushes_at_with(tick, hz, &SwitchLog::default())
}

/// [`brushes_at`] with a switch log.
pub fn brushes_at_with(tick: u32, hz: f32, log: &SwitchLog) -> (Vec<Brush>, Vec<Vec3>) {
    let d = PlumbData::embedded();
    let now = brushes(d, secs(tick, 0.0, hz), log);
    let before = brushes(d, secs(tick.saturating_sub(1), 0.0, hz), log);
    let moved = now.iter().zip(&before).map(|(a, b)| (a.min + a.max - b.min - b.max) / 2.0).collect();
    (now, moved)
}

/// Whether a player whose feet are at `feet` (Bevy frame) is aboard the car in state `s`: over its deck, between
/// the deck and a little above its roof rails.
pub fn aboard(d: &PlumbData, s: &State, feet: Vec3) -> bool {
    if !s.collides {
        return false;
    }
    let c = &d.climber.car;
    let (cx, cy) = CRADLE;
    let (x, y, z) = (feet.x, -feet.z, feet.y);
    (x - cx).abs() <= c.half_w
        && (y - cy).abs() <= c.half_w
        && z >= s.deck_z - 0.1
        && z <= s.deck_z + c.roof_z + c.roof_t + c.rail_h + 2.0
}
