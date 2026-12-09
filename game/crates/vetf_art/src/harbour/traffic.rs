//! The port's trucks, beyond the fence: tractor units pulling skeletal 40 ft trailers. The quay cranes' trucks
//! (`cranes.rs`) run loops through the east terminal, timed to the crane they serve: one turns up empty, waits under
//! the crane, takes a box off the ship and drives off with it; the other brings a box round for the crane to load
//! aboard and leaves empty. Each truck keeps to its own side of the terminal's lanes and road, so none drive
//! through each other. More trucks run along the public road south of the fence, some loaded, some empty.
//!
//! Scenery only: nothing collides with them and they are not networked.

use super::kit::{Detail, Local, container};
use super::mesh::{ArtMesh, to_bevy};
use super::{CelMaterial, CelUniform, Paint, prop_material};
use bevy::light::NotShadowCaster;
use bevy::math::{Vec2, Vec3};
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_sim::maps::harbour_yard::dims;

/// The container on a trailer stands on its twistlocks this high (its bottom).
pub const DECK: f32 = 1.44;
/// Half the trailer's length (its middle is the truck's origin).
const TRAILER_HALF: f32 = 6.25;
/// The terminal's internal road: the middles of its two lanes (y), both run eastward by the quay cranes' trucks.
pub const TERMINAL_ROAD: (f32, f32) = (2.5, 6.0);
/// How far a truck keeps right of a lane's middle.
const KEEP_RIGHT: f32 = 1.6;
/// The radius trucks turn on.
const TURN: f32 = 5.5;
/// The kingpin (the trailer's pivot on the tractor's fifth wheel) ahead of the trailer's middle.
pub const KINGPIN: f32 = TRAILER_HALF - 1.25;
/// The trailer's back axle (the middle of its group) behind the kingpin, and the tractor's front axle ahead of it:
/// what each part's heading is steered by.
const TRAILER_WHEELBASE: f32 = KINGPIN + 3.85;
const TRACTOR_WHEELBASE: f32 = 5.0;
/// How far the cab stands forward of the kingpin, clear of the trailer's front corners when it swings.
const CAB_SET: f32 = 0.9;

// ---------------------------------------------------------------------------------------------- the truck

/// A tractor unit and its skeletal trailer in line, facing +x, the trailer's middle at the origin on the ground; with
/// a 40 ft box of `load` on it (`Some(colour)`) or empty.
pub fn truck_mesh(colour: u8, load: Option<u8>) -> ArtMesh {
    let mut m = trailer_mesh(load);
    let tractor = tractor_mesh(colour);
    for (paint, part) in tractor.parts {
        let into = m.parts.entry(paint).or_default();
        let base = into.positions.len() as u32;
        into.positions.extend(part.positions.iter().map(|p| [p[0] + KINGPIN, p[1], p[2]]));
        into.normals.extend(part.normals);
        into.indices.extend(part.indices.iter().map(|i| i + base));
    }
    m
}

/// The skeletal trailer, facing +x, its middle at the origin on the ground, with a 40 ft box of `load` on it or empty.
pub fn trailer_mesh(load: Option<u8>) -> ArtMesh {
    let mut m = ArtMesh::default();
    let dark = Paint::SteelDark;
    let c = |m: &mut ArtMesh, p: Paint, a: (f32, f32, f32), b: (f32, f32, f32)| {
        m.cuboid(p, Vec3::new(a.0, a.1, a.2), Vec3::new(b.0, b.1, b.2));
    };
    // ----- the trailer: two main beams, bolsters at the ends, cross members, twistlocks, the gooseneck over the
    // fifth wheel, three axles of twin wheels under the back, mudguards, lights, the underrun bar, landing legs
    let h = TRAILER_HALF;
    for y in [-0.5, 0.5] {
        c(&mut m, dark, (-h + 0.05, y - 0.08, 1.12), (h - 0.1, y + 0.08, 1.36));
        c(&mut m, dark, (-h + 0.05, y - 0.12, 1.08), (h - 0.1, y + 0.12, 1.12));
    }
    for x in [-h, h - 0.55] {
        c(&mut m, dark, (x, -1.24, 1.12), (x + 0.5, 1.24, 1.4));
    }
    let mut x = -h + 1.6;
    while x < h - 1.0 {
        c(&mut m, dark, (x - 0.07, -1.18, 1.24), (x + 0.07, 1.18, 1.36));
        x += 2.0;
    }
    for x in [-h + 0.1, h - 0.3] {
        for y in [-1.1, 0.92] {
            c(&mut m, Paint::Steel, (x, y, 1.4), (x + 0.2, y + 0.18, 1.44));
        }
    }
    for (i, ax) in [-5.15, -3.85, -2.55].into_iter().enumerate() {
        wheels(&mut m, ax, true);
        c(&mut m, dark, (ax - 0.1, -0.95, 0.42), (ax + 0.1, 0.95, 0.58));
        if i == 0 {
            // springs and hangers: one long box over the group
            for y in [-0.55, 0.55] {
                c(&mut m, dark, (-5.6, y - 0.08, 0.58), (-2.1, y + 0.08, 1.08));
            }
        }
    }
    for side in [-1.0, 1.0] {
        let (t0, t1) = sorted(side * 0.7, side * 1.26);
        c(&mut m, dark, (-5.85, t0, 1.02), (-1.9, t1, 1.07));
        c(&mut m, Paint::Rubber, (-5.95, t0, 0.32), (-5.88, t1, 1.02));
        c(&mut m, Paint::Rubber, (-2.0, t0, 0.32), (-1.93, t1, 1.02));
        // tail lights and a side marker
        let (l0, l1) = sorted(side * 0.75, side * 1.15);
        c(&mut m, Paint::TailRed, (-h - 0.04, l0, 1.14), (-h + 0.02, l1, 1.32));
        c(&mut m, Paint::Lamp, (0.0, side * 1.24 - 0.02, 1.2), (0.16, side * 1.24 + 0.02, 1.3));
        // side underrun rails between the wheels and the landing legs
        let rail_t = side * 1.12;
        for z in [0.55, 0.85] {
            m.bar(Paint::Steel, Vec3::new(-1.7, rail_t, z), Vec3::new(2.4, rail_t, z), 0.06);
        }
        // the landing leg and its foot
        let (f0, f1) = sorted(side * 0.62, side * 0.82);
        c(&mut m, dark, (2.75, f0, 0.35), (2.95, f1, 1.12));
        c(&mut m, dark, (2.6, f0 - 0.05, 0.2), (3.1, f1 + 0.05, 0.27));
    }
    // the underrun bar at the tail, hazard striped, on two struts
    c(&mut m, Paint::Hazard, (-h - 0.1, -1.1, 0.45), (-h + 0.04, 1.1, 0.62));
    for y in [-0.6, 0.6] {
        c(&mut m, dark, (-h, y - 0.05, 0.62), (-h + 0.12, y + 0.05, 1.1));
    }
    // the crank handle on the landing gear
    m.bar(dark, Vec3::new(2.85, -0.82, 0.8), Vec3::new(2.85, -1.2, 0.8), 0.05);
    if let Some(box_colour) = load {
        let l = Local::of(Vec3::new(-6.095, -1.22, DECK), Vec3::new(6.095, 1.22, DECK + dims::BOX_H), Some(true));
        container(&mut m, &l, dims::BOX_H, box_colour, Detail::Near);
    }
    m
}

/// The tractor unit, facing +x, its fifth wheel's kingpin at the origin on the ground.
pub fn tractor_mesh(colour: u8) -> ArtMesh {
    let mut m = ArtMesh::default();
    let cab = Paint::Box(colour % 8);
    let dark = Paint::SteelDark;
    let c = |m: &mut ArtMesh, p: Paint, a: (f32, f32, f32), b: (f32, f32, f32)| {
        m.cuboid(p, Vec3::new(a.0 - KINGPIN, a.1, a.2), Vec3::new(b.0 - KINGPIN, b.1, b.2));
    };
    // built in the trailer's frame (`h`: the trailer's half length), then moved back to the kingpin; everything from
    // the cab forward stands `CAB_SET` further on, clear of the trailer's front when it swings
    let h = TRAILER_HALF;
    let k = Vec3::new(KINGPIN, 0.0, 0.0);

    // ----- the tractor: chassis rails, the fifth wheel under the trailer's front, two axles of twin wheels at the back
    // and the steering axle, fuel tanks, air tanks, the cab with its sleeper, windscreen, grille, lamps, mirrors,
    // steps, bumper, exhaust stacks and roof deflector
    let fw = KINGPIN;
    let h = h + CAB_SET;
    for y in [-0.45, 0.45] {
        c(&mut m, dark, (fw - 1.9, y - 0.09, 0.72), (h + 3.35, y + 0.09, 1.0));
    }
    c(&mut m, dark, (fw - 0.65, -0.95, 1.0), (fw + 0.65, 0.95, 1.1));
    c(&mut m, Paint::Steel, (fw - 0.5, -0.8, 1.1), (fw + 0.5, 0.8, 1.12));
    for ax in [fw - 0.7, fw + 0.65] {
        wheels(&mut m, ax - KINGPIN, true);
        c(&mut m, dark, (ax - 0.1, -0.95, 0.42), (ax + 0.1, 0.95, 0.58));
    }
    let front_axle = h + 2.85;
    wheels(&mut m, front_axle - KINGPIN, false);
    c(&mut m, dark, (front_axle - 0.1, -0.95, 0.42), (front_axle + 0.1, 0.95, 0.58));
    for side in [-1.0, 1.0] {
        // quarter fenders over the back wheels
        let (t0, t1) = sorted(side * 0.7, side * 1.26);
        c(&mut m, dark, (fw - 1.35, t0, 1.08), (fw + 1.3, t1, 1.12));
        c(&mut m, Paint::Rubber, (fw - 1.42, t0, 0.35), (fw - 1.36, t1, 1.08));
        // fuel tank (one side), air and battery boxes (the other)
        let (q0, q1) = sorted(side * 0.62, side * 1.2);
        if side > 0.0 {
            m.prism(Paint::Steel, Vec3::new(fw + 1.15 + CAB_SET, side * 0.92, 0.82) - k, Vec3::new(fw + 2.35 + CAB_SET, side * 0.92, 0.82) - k, 0.3, 10);
            for x in [fw + 1.25 + CAB_SET, fw + 2.25 + CAB_SET] {
                c(&mut m, dark, (x - 0.04, q0, 0.48), (x + 0.04, q1, 1.14));
            }
        } else {
            c(&mut m, dark, (fw + 1.15 + CAB_SET, q0, 0.5), (fw + 2.3 + CAB_SET, q1, 1.05));
            c(&mut m, Paint::Steel, (fw + 1.25 + CAB_SET, q0 - 0.02, 0.6), (fw + 2.2 + CAB_SET, q0, 0.95));
        }
        // the exhaust stack behind the cab, its heat shield
        let ex = side * 1.0;
        m.prism(Paint::Steel, Vec3::new(h + 0.95, ex, 1.15) - k, Vec3::new(h + 0.95, ex, 4.05) - k, 0.08, 8);
        c(&mut m, dark, (h + 0.82, ex - 0.12, 2.4), (h + 1.06, ex + 0.12, 3.5));
    }
    // the cab: body, the sleeper behind it, the roof deflector over both
    let (cx0, cx1) = (h + 0.85, h + 3.55);
    c(&mut m, cab, (cx0, -1.22, 1.1), (cx1, 1.22, 2.25));
    c(&mut m, cab, (cx0, -1.22, 2.25), (cx1 - 0.08, 1.22, 3.25));
    c(&mut m, cab, (cx0 + 0.05, -1.18, 3.25), (cx1 - 0.25, 1.18, 3.4));
    m.wedge(cab, Vec3::new(cx0 + 0.05, -1.15, 3.4) - k, Vec3::new(cx1 - 0.6, 1.15, 3.95) - k, -Vec3::X);
    // windscreen (in two panes) with a pillar, the side windows, the door seams and handles
    for (t0, t1) in [(-1.06, -0.04), (0.04, 1.06)] {
        c(&mut m, Paint::Glass, (cx1 - 0.08, t0, 2.3), (cx1 - 0.04, t1, 3.15));
    }
    for side in [-1.0, 1.0] {
        let (g0, g1) = sorted(side * 1.22, side * 1.25);
        c(&mut m, Paint::Glass, (cx1 - 1.15, g0, 2.3), (cx1 - 0.2, g1, 3.1));
        c(&mut m, Paint::Glass, (cx0 + 0.25, g0, 2.6), (cx0 + 0.7, g1, 3.0));
        let (s0, s1) = sorted(side * 1.22, side * 1.235);
        c(&mut m, dark, (cx1 - 1.3, s0, 1.2), (cx1 - 1.25, s1, 3.15));
        c(&mut m, dark, (cx1 - 1.2, s0, 1.95), (cx1 - 0.95, s1 + side * 0.02, 2.02));
        // steps under the door
        let (p0, p1) = sorted(side * 1.0, side * 1.24);
        for z in [0.55, 0.85] {
            c(&mut m, Paint::Steel, (cx1 - 1.1, p0, z), (cx1 - 0.3, p1, z + 0.05));
        }
        // the mirror on its arm
        let my = side * 1.45;
        m.bar(dark, Vec3::new(cx1 - 0.2, side * 1.22, 2.9) - k, Vec3::new(cx1 - 0.1, my, 2.9) - k, 0.05);
        let (m0, m1) = sorted(my - side * 0.05, my + side * 0.07);
        c(&mut m, dark, (cx1 - 0.2, m0, 2.25), (cx1 - 0.08, m1, 2.95));
        // headlamp and indicator
        let (l0, l1) = sorted(side * 0.72, side * 1.1);
        c(&mut m, Paint::Lamp, (cx1, l0, 1.28), (cx1 + 0.05, l1, 1.5));
        let (i0, i1) = sorted(side * 1.0, side * 1.18);
        c(&mut m, Paint::Hazard, (cx1 - 0.1, i0, 1.55), (cx1 + 0.04, i1, 1.65));
    }
    // the grille and its bars, the bumper with its step, the visor and the roof lamps
    c(&mut m, dark, (cx1, -0.66, 1.2), (cx1 + 0.04, 0.66, 2.1));
    for k in 0..5 {
        let z = 1.3 + k as f32 * 0.16;
        c(&mut m, Paint::Steel, (cx1 + 0.04, -0.62, z), (cx1 + 0.07, 0.62, z + 0.05));
    }
    c(&mut m, Paint::Steel, (cx1, -1.25, 0.55), (cx1 + 0.22, 1.25, 1.0));
    c(&mut m, dark, (cx1 + 0.05, -0.5, 0.48), (cx1 + 0.24, 0.5, 0.55));
    c(&mut m, cab, (cx1 - 0.3, -1.15, 3.2), (cx1 + 0.12, 1.15, 3.3));
    for k in 0..4 {
        let y = -0.6 + k as f32 * 0.4;
        c(&mut m, Paint::Hazard, (cx1 - 0.25, y - 0.06, 3.3), (cx1 - 0.13, y + 0.06, 3.38));
    }
    // the hoses and cables from the cab's back to the trailer
    let front = TRAILER_HALF - 0.3;
    m.bar(Paint::Hazard, Vec3::new(cx0 - 0.02, -0.2, 1.9) - k, Vec3::new(front, -0.2, 1.4) - k, 0.04);
    m.bar(Paint::TailRed, Vec3::new(cx0 - 0.02, 0.0, 1.95) - k, Vec3::new(front, 0.0, 1.42) - k, 0.04);
    m
}

fn sorted(a: f32, b: f32) -> (f32, f32) {
    (a.min(b), a.max(b))
}

/// The wheels of one axle at `x`: twin tyres a side (`twin`) or one, each with its hub.
fn wheels(m: &mut ArtMesh, x: f32, twin: bool) {
    let r = 0.5;
    for side in [-1.0, 1.0] {
        let tyres: &[(f32, f32)] = if twin { &[(0.7, 0.96), (0.98, 1.24)] } else { &[(0.92, 1.22)] };
        for &(a, b) in tyres {
            m.prism(Paint::Rubber, Vec3::new(x, side * a, r), Vec3::new(x, side * b, r), r, 12);
        }
        let out = tyres.last().map(|t| t.1).unwrap_or(1.2);
        m.prism(Paint::Steel, Vec3::new(x, side * (out - 0.02), r), Vec3::new(x, side * (out + 0.02), r), 0.25, 10);
        m.prism(Paint::SteelDark, Vec3::new(x, side * (out + 0.02), r), Vec3::new(x, side * (out + 0.06), r), 0.09, 6);
    }
}

// ---------------------------------------------------------------------------------------------- routes

/// A closed route for a truck's middle, its corners rounded: points along it, every metre or so.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pts: Vec<Vec2>,
    cum: Vec<f32>,
}

impl Route {
    /// The closed loop through `corners` (in order; the first is where it starts), corners rounded to `TURN`.
    pub fn new(corners: &[Vec2]) -> Self {
        let n = corners.len();
        let mut pts = Vec::new();
        for i in 0..n {
            let (prev, c, next) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let (a, b) = ((c - prev).normalize_or_zero(), (next - c).normalize_or_zero());
            let turn = a.perp_dot(b).abs() > 1e-3;
            if !turn || i == 0 {
                pts.push(c);
                continue;
            }
            // a quarter (or any) turn: from TURN before the corner to TURN after it
            let r = TURN.min(c.distance(prev) / 2.0).min(c.distance(next) / 2.0);
            let (p0, p1) = (c - a * r, c + b * r);
            for k in 0..=8 {
                let t = k as f32 / 8.0;
                // a quadratic Bézier through the corner
                pts.push(p0 * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + p1 * t * t);
            }
        }
        pts.push(corners[0]);
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum.last().copied().unwrap_or(0.0) + w[0].distance(w[1]));
        }
        Route { pts, cum }
    }

    pub fn len(&self) -> f32 {
        self.cum.last().copied().unwrap_or(0.0)
    }

    /// The point `s` metres along, and the heading there (radians from +x toward +y).
    #[cfg(test)]
    pub fn at(&self, s: f32) -> (Vec2, f32) {
        let len = self.len().max(1e-3);
        let s = s.rem_euclid(len);
        let i = self.cum.partition_point(|c| *c <= s).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let seg = (self.cum[i] - self.cum[i - 1]).max(1e-6);
        let p = a.lerp(b, (s - self.cum[i - 1]) / seg);
        // the heading from a little behind to a little ahead, so it turns smoothly through the corners
        let ahead = self.point(s + 1.5);
        let behind = self.point(s - 1.5);
        let d = ahead - behind;
        (p, d.y.atan2(d.x))
    }

    /// A truck whose kingpin is `s` metres along: the tractor's front axle runs ahead on the route and the trailer's
    /// back axle trails behind on it, so the trailer cuts the corners inside the tractor as a real one does.
    pub fn truck(&self, s: f32) -> TruckPose {
        let pin = self.point(s);
        let head = |d: Vec2| d.y.atan2(d.x);
        let back = (pin - self.point(s - TRAILER_WHEELBASE)).normalize_or(Vec2::X);
        TruckPose { trailer: (pin - back * KINGPIN, head(back)), tractor: (pin, head(self.point(s + TRACTOR_WHEELBASE) - pin)) }
    }

    fn point(&self, s: f32) -> Vec2 {
        let len = self.len().max(1e-3);
        let s = s.rem_euclid(len);
        let i = self.cum.partition_point(|c| *c <= s).clamp(1, self.pts.len() - 1);
        let seg = (self.cum[i] - self.cum[i - 1]).max(1e-6);
        self.pts[i - 1].lerp(self.pts[i], (s - self.cum[i - 1]) / seg)
    }
}

/// Where a truck is: its trailer's middle and heading, its tractor's kingpin and heading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TruckPose {
    pub trailer: (Vec2, f32),
    pub tractor: (Vec2, f32),
}

impl TruckPose {
    /// A truck standing straight, its trailer's middle at `p`, facing `yaw`.
    pub fn straight(p: Vec2, yaw: f32) -> Self {
        let d = Vec2::new(yaw.cos(), yaw.sin());
        TruckPose { trailer: (p, yaw), tractor: (p + d * KINGPIN, yaw) }
    }
}

/// A truck serving a quay crane: its loop (starting where it waits under the crane), and the times in the crane's
/// loop it must be waiting there; between them it drives the loop once, easing off and in.
#[derive(Debug, Clone, PartialEq)]
pub struct Truck {
    pub route: Route,
    /// Where it waits (its middle), and which way it faces there.
    pub park: Vec2,
    pub park_yaw: f32,
    /// (from, to) seconds of the crane's loop, in order, inside one loop.
    pub windows: Vec<(f32, f32)>,
    pub period: f32,
    pub colour: u8,
}

impl Truck {
    /// Where it is at `t` seconds of the crane's loop. The route leads the kingpin, which is `KINGPIN` along it when
    /// the truck waits (the route starts at the trailer's middle there).
    pub fn at(&self, t: f32) -> TruckPose {
        let p = self.period;
        let t = t.rem_euclid(p);
        let n = self.windows.len();
        let parked = TruckPose::straight(self.park, self.park_yaw);
        // the windows are in order, each starting inside the loop (one may run past its end)
        for i in 0..n {
            let (a, b) = self.windows[i];
            let next = if i + 1 < n { self.windows[i + 1].0 } else { self.windows[0].0 + p };
            for tt in [t, t + p] {
                if tt >= a && tt <= b {
                    return parked;
                }
                if tt > b && tt < next {
                    let k = ease((tt - b) / (next - b));
                    return self.route.truck(KINGPIN + k * self.route.len());
                }
            }
        }
        parked
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The two trucks serving a quay crane at `cx`, parking in the quay lanes `lanes` (y, south one first): both loop the
/// same way round (west along their lane, south down the terminal lane `west` of the crane, east along the terminal
/// road, north up the lane `east`), one inside the other, so they never cross: the truck of the northern quay lane
/// keeps to the outside of every lane and of the road.
pub fn crane_routes(cx: f32, lanes: [f32; 2], west: f32, east: f32) -> [(Route, Vec2, f32); 2] {
    let (road_out, road_in) = TERMINAL_ROAD;
    let k = KEEP_RIGHT;
    [(lanes[0], k, road_in), (lanes[1], -k, road_out)].map(|(lane, inset, road)| {
        let route = Route::new(&[
            Vec2::new(cx, lane),
            Vec2::new(west + inset, lane),
            Vec2::new(west + inset, road),
            Vec2::new(east - inset, road),
            Vec2::new(east - inset, lane),
        ]);
        (route, Vec2::new(cx, lane), std::f32::consts::PI)
    })
}

/// The transform that puts a truck (or what rides on it) at `p` facing `yaw` (design frame), raised by `z`.
pub fn placed(p: Vec2, yaw: f32, z: f32) -> Transform {
    Transform::from_translation(to_bevy(Vec3::new(p.x, p.y, z))).with_rotation(Quat::from_rotation_y(yaw))
}

// ---------------------------------------------------------------------------------------------- the public road

/// The road south of the fence: x from `ROAD_X.0` to `.1`, eastbound and westbound lanes (y).
const ROAD_X: (f32, f32) = (-165.0, 270.0);
const ROAD_LANES: (f32, f32) = (-8.3, -3.7);
/// The trucks on the road: start x, eastbound or not, speed (m/s), cab colour, load (box colour) if any.
const ROAD_TRUCKS: [(f32, bool, f32, u8, Option<u8>); 6] = [
    (18.0, true, 11.0, 3, Some(1)),
    (66.0, false, 12.5, 0, Some(4)),
    (132.0, true, 10.0, 1, None),
    (-40.0, false, 11.5, 2, Some(6)),
    (236.0, false, 9.5, 5, None),
    (-120.0, true, 12.0, 6, Some(2)),
];

/// A truck on the public road.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct RoadTruck(pub usize);

/// Where road truck `i` is at `t` seconds: its middle and heading. It runs the length of the road and comes round
/// again from the far end (out of sight of the yard, beyond the port's sheds).
pub fn road_truck_at(i: usize, t: f32) -> (Vec2, f32) {
    let (x0, east, speed, _, _) = ROAD_TRUCKS[i];
    let len = ROAD_X.1 - ROAD_X.0;
    let s = (x0 - ROAD_X.0 + speed * t).rem_euclid(len);
    if east {
        (Vec2::new(ROAD_X.0 + s, ROAD_LANES.0), 0.0)
    } else {
        (Vec2::new(ROAD_X.1 - s, ROAD_LANES.1), std::f32::consts::PI)
    }
}

/// Spawns the road's trucks under `root`.
pub fn spawn_road(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    cel: CelUniform,
    root: Entity,
) {
    for (i, &(_, _, _, colour, load)) in ROAD_TRUCKS.iter().enumerate() {
        let (p, yaw) = road_truck_at(i, 0.0);
        let parent = commands
            .spawn((Name::new(format!("Road truck {i}")), RoadTruck(i), placed(p, yaw, 0.0), Visibility::default(), ChildOf(root)))
            .id();
        for (paint, mesh) in truck_mesh(colour, load).into_meshes() {
            let m = mats.entry(paint).or_insert_with(|| materials.add(prop_material(paint, cel))).clone();
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), NotShadowCaster, ChildOf(parent)));
        }
    }
}

/// Moves the road's trucks along.
pub fn animate_road(time: Res<Time>, mut trucks: Query<(&RoadTruck, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (r, mut tf) in &mut trucks {
        let (p, yaw) = road_truck_at(r.0, t);
        *tf = placed(p, yaw, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_comes_round_smoothly() {
        let r = Route::new(&[Vec2::new(0.0, 0.0), Vec2::new(-30.0, 0.0), Vec2::new(-30.0, -40.0), Vec2::new(20.0, -40.0), Vec2::new(20.0, 0.0)]);
        // shorter than the corners' sum by the rounding, and closed
        assert!(r.len() > 150.0 && r.len() < 200.0, "{}", r.len());
        assert!(r.at(0.0).0.distance(r.at(r.len() - 1e-3).0) < 0.01);
        let mut prev = r.at(0.0);
        let mut s = 0.25;
        while s < r.len() {
            let now = r.at(s);
            assert!(now.0.distance(prev.0) < 0.3, "jumps at {s}");
            let turn = (now.1 - prev.1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            assert!(turn.abs() < 0.2, "swings {turn} at {s}");
            prev = now;
            s += 0.25;
        }
        // it sets off west from the first corner
        assert!((r.at(0.5).1.abs() - std::f32::consts::PI).abs() < 0.05);
    }

    #[test]
    fn a_truck_stands_still_in_its_windows_and_drives_round_between() {
        let (route, park, park_yaw) = crane_routes(160.0, [51.6, 55.2], 140.0, 183.0)[0].clone();
        let truck = Truck { route, park, park_yaw, windows: vec![(10.0, 20.0), (60.0, 70.0)], period: 100.0, colour: 0 };
        assert_eq!(truck.at(15.0), TruckPose::straight(park, park_yaw));
        assert_eq!(truck.at(65.0), TruckPose::straight(park, park_yaw));
        let mid = truck.at(40.0).trailer.0;
        assert!(mid.distance(park) > 20.0, "out on its round: {mid}");
        // nothing jumps at the windows' edges or round the end of the loop
        let mut prev = truck.at(0.0);
        let mut t = 0.05;
        while t < 200.0 {
            let p = truck.at(t);
            for (a, b) in [(prev.trailer, p.trailer), (prev.tractor, p.tractor)] {
                assert!(a.0.distance(b.0) < 1.0 && (b.1 - a.1).sin().abs() < 0.2, "jumps at {t}: {prev:?} -> {p:?}");
            }
            // the kingpin stays on the fifth wheel
            let d = Vec2::new(p.trailer.1.cos(), p.trailer.1.sin());
            assert!((p.trailer.0 + d * KINGPIN).distance(p.tractor.0) < 1e-3, "{p:?}");
            prev = p;
            t += 0.05;
        }
    }

    #[test]
    fn the_truck_is_a_truck_sized_thing_and_carries_its_box_on_the_deck() {
        let m = truck_mesh(2, Some(4));
        let (a, b) = m.bounds().unwrap();
        assert!(a.x > -6.5 && b.x < 11.0, "{a} {b}");
        // the trailer's front, swung round the kingpin to a right angle, clears the cab
        let cab_back = tractor_mesh(2).parts.iter().filter(|(p, _)| matches!(p, Paint::Box(_))).flat_map(|(_, q)| q.positions.iter().map(|v| v[0])).fold(f32::MAX, f32::min);
        let swing = Vec2::new(TRAILER_HALF - KINGPIN, 1.25).length();
        assert!(cab_back > swing, "the cab's back {cab_back} vs the trailer's swing {swing}");
        assert!(a.y > -1.6 && b.y < 1.6, "{a} {b}");
        assert!(b.z > DECK + dims::BOX_H - 0.05 && b.z < 4.2, "{b}");
        assert!(a.z > -0.01);
        let empty = truck_mesh(2, None);
        assert!(empty.triangles() > 400 && empty.triangles() < m.triangles());
    }
}
