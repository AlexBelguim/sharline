//! OPALINE's moving collision, posed from the raid clock and the power log (through `scripted_at`, like Harbour
//! Yard's crane, so prediction and rollback stay exact):
//! - the four glass lifts in the atrium, on the HOTEL clock (they stop where they are when the power goes off HOTEL);
//! - the theatre's stage lift and its four fly flats (the show, on the HOTEL clock);
//! - the big props that slide toward starboard at each lurch (the piano in the lobby, the loungers and the drinks
//!   cart on the pool deck);
//! - the sea's surface round the hull, which follows the list and the tide. It is drawn and posed (the art's water),
//!   but it is not collision: falling overboard kills (DIRECTION_LOG 58), so a frame that leaves the ship falls
//!   through the water to the level's kill height.
//!
//! The ship itself stays level in the sim; see [`super::ship`] and BUILD_NOTES.md for why.

use super::data::OpalineData;
use super::layout::{
    BOUNDS, CL, FLAT_H, FLAT_Y, FLATS_X, LIFT_CAR, STAGE_LIFT, VOID, X_AFT, X_FWD, X_TAPER, Y_N, Y_S, Z_STAGE,
    hull_half,
};
use super::ship::{PowerLog, ease, power_log, raid_secs, sea_z_at};
use crate::movement::collision::{Brush, BrushKind, Look};
use glam::Vec3;

/// The lift car's floor plate, walls and roof.
pub const CAR_FLOOR: f32 = 0.25;
pub const CAR_H: f32 = 2.5;
pub const CAR_GLASS: f32 = 0.08;
/// The car's door (on its ring side) closes over this long before it leaves a stop and opens as it arrives.
pub const CAR_DOOR_S: f32 = 1.0;
/// The stage lift's platform thickness, and the flats' thickness.
pub const STAGE_SLAB: f32 = 0.4;
pub const FLAT_T: f32 = 0.2;
/// The flats' bottom when flown in (above the stage floor) and flown out.
pub const FLAT_IN_Z: f32 = Z_STAGE + 0.3;
pub const FLAT_OUT_Z: f32 = Z_STAGE + 8.5;
/// How far below its lowest edge the sea's swim floor goes.
const SEA_THICK: f32 = 2.0;
const BOW_STEP: f32 = 3.0;

/// Where every mover is at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    /// Each lift car's floor height and how shut its door is (0 open, 1 shut).
    pub lifts: Vec<(f32, f32)>,
    /// The stage lift's top.
    pub stage: f32,
    /// Each flat's bottom.
    pub flats: [f32; 4],
    /// Each sliding prop's centre (design x, y).
    pub props: Vec<(f32, f32)>,
    pub tide: f32,
    pub list_deg: f32,
}

/// What a moving brush is, for the art and the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    LiftFloor(usize),
    LiftGlass(usize),
    LiftRoof(usize),
    LiftDoor(usize),
    StageLift,
    Flat(usize),
    Prop(usize),
    Sea,
}

// ------------------------------------------------------------------------------------------------ the lifts

/// A car's floor height and door at loop time `h` (seconds along its loop): it waits at the bottom, climbs stopping
/// at each stop, waits longer at the top, then runs express back down.
pub fn lift_at(h: f32) -> (f32, f32) {
    let l = &OpalineData::get().lifts;
    let s = &l.stops;
    let mut legs: Vec<(f32, f32, f32)> = vec![]; // (from z, to z, seconds): a wait when from == to
    legs.push((s[0], s[0], l.end_dwell_s));
    for w in s.windows(2) {
        legs.push((w[0], w[1], (w[1] - w[0]) / l.mps));
        let wait = if w[1] == *s.last().unwrap() { l.end_dwell_s } else { l.dwell_s };
        legs.push((w[1], w[1], wait));
    }
    let top = *s.last().unwrap();
    legs.push((top, s[0], (top - s[0]) / l.mps));
    let period: f32 = legs.iter().map(|g| g.2).sum();
    let mut u = h.rem_euclid(period);
    for (i, &(a, b, secs)) in legs.iter().enumerate() {
        if u < secs || i == legs.len() - 1 {
            if a == b {
                // waiting: the door opens after arriving and shuts before leaving
                let door = 1.0 - ease(u / CAR_DOOR_S).min(ease((secs - u) / CAR_DOOR_S));
                return (a, door);
            }
            return (a + (b - a) * ease(u / secs), 1.0);
        }
        u -= secs;
    }
    unreachable!()
}

/// A car's footprint (design rect): inside the void on its north or south edge.
pub fn car_rect(x: f32, north: bool) -> (f32, f32, f32, f32) {
    let (y0, y1) = if north { (VOID.3 - LIFT_CAR, VOID.3) } else { (VOID.1, VOID.1 + LIFT_CAR) };
    (x - LIFT_CAR / 2.0, y0, x + LIFT_CAR / 2.0, y1)
}

// ------------------------------------------------------------------------------------------------ the theatre

/// The stage lift's top and the flats' bottoms at HOTEL time `h`.
pub fn theatre_at(h: f32) -> (f32, [f32; 4]) {
    let th = OpalineData::get().theatre;
    let rest = Z_STAGE;
    let mut flats = [FLAT_OUT_Z; 4];
    if h < th.first_s {
        return (rest, flats);
    }
    let u = (h - th.first_s).rem_euclid(th.period_s);
    if u >= th.show_s {
        return (rest, flats);
    }
    let travel = |a: f32, b: f32| (a - b).abs() / th.lift_mps;
    let (low, high) = (th.lift_low_z, th.lift_high_z);
    let d_down = travel(rest, low);
    let d_up = travel(rest, high);
    let seg = |u: f32, t0: f32, dur: f32, a: f32, b: f32| a + (b - a) * ease((u - t0) / dur);
    let up_at = d_down + th.lift_low_hold_s;
    let stage = if u < up_at {
        seg(u, 0.0, d_down, rest, low)
    } else if u < th.lift_high_at_s {
        seg(u, up_at, d_down, low, rest)
    } else if u < th.lift_high_at_s + d_up + th.lift_high_hold_s {
        seg(u, th.lift_high_at_s, d_up, rest, high)
    } else {
        seg(u, th.lift_high_at_s + d_up + th.lift_high_hold_s, d_up, high, rest)
    };
    for (i, f) in flats.iter_mut().enumerate() {
        let t_in = th.flat_step_s * i as f32;
        let t_out = th.show_s - th.flat_fly_s;
        let k = ease((u - t_in) / th.flat_fly_s) * (1.0 - ease((u - t_out) / th.flat_fly_s));
        *f = FLAT_OUT_Z + (FLAT_IN_Z - FLAT_OUT_Z) * k;
    }
    (stage, flats)
}

// ------------------------------------------------------------------------------------------------ the props

/// Where sliding prop `i` stands at raid time `t` (design centre).
pub fn prop_at(i: usize, t: f32) -> (f32, f32) {
    let d = OpalineData::get();
    let p = &d.sliding_props[i];
    // like `lurches_passed`, but over the prop's own slide time (a heavy thing keeps sliding after the lurch)
    let ls = &d.list.lurches;
    let done = ls.iter().filter(|z| t >= z.at_s + p.slide_s).count();
    let now = ls.get(done).map_or(0.0, |z| ease((t - z.at_s) / p.slide_s.max(1e-3)));
    let at = |k: usize| if k == 0 { 0.0 } else { p.after_lurch.get(k - 1).copied().unwrap_or(1.0) };
    let f = at(done) + (at(done + 1) - at(done)) * now;
    (p.from.0 + (p.to.0 - p.from.0) * f, p.from.1 + (p.to.1 - p.from.1) * f)
}

// ------------------------------------------------------------------------------------------------ the sea

/// The sea's swim-floor pieces (design rects) round the hull: the four bands to the bounds and the water beside the
/// narrowing bow.
pub fn sea_rects() -> Vec<(f32, f32, f32, f32)> {
    let (bx0, by0, bx1, by1) = BOUNDS;
    let mut v = vec![(bx0, by0, bx1, Y_S), (bx0, Y_N, bx1, by1), (bx0, Y_S, X_AFT, Y_N), (X_FWD, Y_S, bx1, Y_N)];
    let mut x = X_TAPER;
    while x < X_FWD - 1e-3 {
        let x1 = (x + BOW_STEP).min(X_FWD);
        let hw = hull_half(x);
        if 18.0 - hw > 0.01 {
            v.push((x, Y_S, x1, CL - hw));
            v.push((x, CL + hw, x1, Y_N));
        }
        x = x1;
    }
    v
}

/// The swim floor's height at `y` (the sea's surface less the swim depth).
pub fn swim_z(tide: f32, list_deg: f32, y: f32) -> f32 {
    sea_z_at(tide, list_deg, y) - OpalineData::get().sea.swim_depth_m
}

// ------------------------------------------------------------------------------------------------ posing

pub fn pose(t: f32, log: &PowerLog) -> Pose {
    let d = OpalineData::get();
    let h = log.hotel_secs(t);
    let lifts = d.lifts.cars.iter().map(|c| lift_at(h + c.offset_s)).collect();
    let (stage, flats) = theatre_at(h);
    let props = (0..d.sliding_props.len()).map(|i| prop_at(i, t)).collect();
    Pose { lifts, stage, flats, props, tide: super::ship::tide(t), list_deg: super::ship::list_deg(t, log) }
}

fn cube(x0: f32, y0: f32, x1: f32, y1: f32, z0: f32, z1: f32, kind: BrushKind, look: Look) -> Brush {
    Brush::cuboid(Vec3::new(x0, z0, -y1), Vec3::new(x1, z1, -y0), kind).with_look(look)
}

/// Every moving brush at `p`, with what it is.
pub fn parts(p: &Pose) -> Vec<(Part, Brush)> {
    let d = OpalineData::get();
    let mut v = vec![];
    let solid = BrushKind::Solid;
    let glass = BrushKind::PlayerClip;
    for (i, car) in d.lifts.cars.iter().enumerate() {
        let (z, door) = p.lifts[i];
        let (x0, y0, x1, y1) = car_rect(car.x, car.north);
        let g = CAR_GLASS;
        v.push((Part::LiftFloor(i), cube(x0, y0, x1, y1, z - CAR_FLOOR, z, solid, Look::Metal)));
        v.push((Part::LiftRoof(i), cube(x0, y0, x1, y1, z + CAR_H - 0.1, z + CAR_H, solid, Look::Metal)));
        // glass on the x sides and the void side; the door on the ring side
        let (void_side, ring_side) =
            if car.north { ((y0, y0 + g), (y1 - g, y1)) } else { ((y1 - g, y1), (y0, y0 + g)) };
        v.push((Part::LiftGlass(i), cube(x0, y0, x0 + g, y1, z, z + CAR_H - 0.1, glass, Look::Glass)));
        v.push((Part::LiftGlass(i), cube(x1 - g, y0, x1, y1, z, z + CAR_H - 0.1, glass, Look::Glass)));
        v.push((
            Part::LiftGlass(i),
            cube(x0 + g, void_side.0, x1 - g, void_side.1, z, z + CAR_H - 0.1, glass, Look::Glass),
        ));
        let door_bottom = z + (CAR_H - 0.1) * (1.0 - door);
        v.push((
            Part::LiftDoor(i),
            cube(
                x0 + g,
                ring_side.0,
                x1 - g,
                ring_side.1,
                door_bottom.min(z + CAR_H - 0.15),
                z + CAR_H - 0.1,
                glass,
                Look::Glass,
            ),
        ));
    }
    let (sx0, sy0, sx1, sy1) = STAGE_LIFT;
    v.push((Part::StageLift, cube(sx0, sy0, sx1, sy1, p.stage - STAGE_SLAB, p.stage, solid, Look::Floor)));
    for (i, &x) in FLATS_X.iter().enumerate() {
        let b = p.flats[i];
        v.push((Part::Flat(i), cube(x, FLAT_Y.0, x + FLAT_T, FLAT_Y.1, b, b + FLAT_H, solid, Look::Wall)));
    }
    for (i, sp) in d.sliding_props.iter().enumerate() {
        let (cx, cy) = p.props[i];
        let (hx, hy) = (sp.size.0 / 2.0, sp.size.1 / 2.0);
        v.push((Part::Prop(i), cube(cx - hx, cy - hy, cx + hx, cy + hy, sp.z, sp.z + sp.size.2, solid, Look::Prop)));
    }
    for (x0, y0, x1, y1) in sea_rects() {
        // a wedge rising to the south (the sea is higher on the low side), as deep as SEA_THICK under its low edge
        let (z_hi, z_lo) = (swim_z(p.tide, p.list_deg, y0), swim_z(p.tide, p.list_deg, y1));
        let mut b = Brush::ramp(Vec3::new(x0, z_lo, -y1), Vec3::new(x1, z_hi.max(z_lo + 0.01), -y0), Vec3::Z, glass)
            .with_look(Look::Water);
        b.min.y = z_lo - SEA_THICK;
        b.planes[3].dist = -(z_lo - SEA_THICK);
        v.push((Part::Sea, b));
    }
    v
}

/// Every moving brush at raid time `t` with power history `log` (the sea's surface is not one: overboard kills).
pub fn brushes(t: f32, log: &PowerLog) -> Vec<Brush> {
    parts(&pose(t, log)).into_iter().filter(|(part, _)| *part != Part::Sea).map(|(_, b)| b).collect()
}

/// The movers at `tick` and how far each moved since the tick before (the carry).
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let log = power_log();
    let now = brushes(raid_secs(tick, hz), &log);
    let before = brushes(raid_secs(tick.saturating_sub(1), hz), &log);
    let moved = now.iter().zip(&before).map(|(a, b)| (a.min + a.max - b.min - b.max) / 2.0).collect();
    (now, moved)
}
