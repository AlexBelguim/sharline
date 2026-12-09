//! A library of props in the harbour's ink-and-cel kit, modelled to the forklift's standard: chunky, bevelled into
//! real edges, one flat paint per part, the small parts that make a thing read (hubs, lamps, rails, hoses, bolts)
//! modelled rather than painted. They are for Harbour Front's sectors and any later map in this style.
//!
//! Every prop is built in its own footprint: `s` along its length (its front at `s = len`), `t` across, `z` up from the
//! ground, inside `size`. [`mesh`] builds one at the origin; a map places it with a transform. Nothing here has
//! collision: a map that uses a prop gives it a brush of its footprint (or a few), as Harbour Yard does.
//!
//! `cargo test -p val_etf --bin val_etf export_props_preview -- --ignored` (with `HARBOUR_PREVIEW=<folder>`) writes them
//! for the browser preview's contact sheet.

use super::Paint;
use super::kit::{Detail, Local, container};
use super::mesh::{ArtMesh, hash01};
use bevy::math::Vec3;

/// What a prop is for (the contact sheet's sections).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Vehicle,
    Port,
    Street,
    Industrial,
    Nature,
}

/// One prop of the library.
pub struct Prop {
    pub id: &'static str,
    pub name: &'static str,
    pub group: Group,
    /// Its footprint's length (s), width (t) and height (z), metres.
    pub size: (f32, f32, f32),
    build: fn(&mut ArtMesh, &Local, f32),
}

/// Builds `p` at the origin: its footprint from (0, 0, 0) to `size`, its front toward +x.
pub fn mesh(p: &Prop) -> ArtMesh {
    let (len, wid, h) = p.size;
    let l = Local::flat(Vec3::ZERO, Vec3::new(len, wid, h), Some(true));
    let mut m = ArtMesh::default();
    (p.build)(&mut m, &l, h);
    // a prop is an object: flat colours whatever its paints, nothing grows on it
    m.set_flat();
    m
}

macro_rules! prop {
    ($id:literal, $name:literal, $group:ident, ($len:expr, $wid:expr, $h:expr), $build:ident) => {
        Prop { id: $id, name: $name, group: Group::$group, size: ($len, $wid, $h), build: $build }
    };
}

/// The library.
pub const CATALOG: &[Prop] = &[
    // vehicles
    prop!("reach_stacker", "Reach stacker", Vehicle, (11.8, 6.4, 6.4), reach_stacker),
    prop!("terminal_tractor", "Terminal tractor", Vehicle, (6.0, 2.6, 3.3), terminal_tractor),
    prop!("service_van", "Port service van", Vehicle, (5.2, 2.1, 2.55), service_van),
    prop!("light_tower", "Mobile light tower", Vehicle, (3.6, 2.4, 8.6), light_tower),
    prop!("scissor_lift", "Scissor lift", Vehicle, (2.5, 1.2, 2.55), scissor_lift),
    prop!("pallet_jack", "Pallet jack", Vehicle, (1.6, 0.6, 1.25), pallet_jack),
    prop!("fuel_bowser", "Fuel bowser", Vehicle, (4.2, 1.9, 2.6), fuel_bowser),
    prop!("flatrack", "Flat rack with a tarped load", Port, (6.06, 2.44, 2.9), flatrack),
    prop!("reefer", "Reefer box with its genset", Port, (6.06, 2.44, 2.6), reefer),
    // quay furniture
    prop!("lashing_cage", "Lashing gear cage", Port, (2.4, 1.2, 1.9), lashing_cage),
    prop!("twistlock_bin", "Twistlock bin", Port, (1.2, 1.0, 0.95), twistlock_bin),
    prop!("tyre_stack", "Old tyres", Port, (1.3, 1.3, 1.05), tyre_stack),
    prop!("life_ring", "Life ring post", Port, (0.6, 0.34, 1.9), life_ring),
    prop!("hydrant", "Fire hydrant", Port, (0.7, 0.7, 1.05), hydrant),
    prop!("hose_cabinet", "Fire hose cabinet", Port, (1.0, 0.45, 1.75), hose_cabinet),
    prop!("water_barrier", "Water-filled barrier", Port, (2.0, 0.55, 1.0), water_barrier),
    prop!("jersey_barrier", "Concrete barrier", Port, (3.0, 0.62, 0.9), jersey_barrier),
    prop!("cones", "Cones and a cone bar", Port, (2.2, 0.8, 0.75), cones),
    prop!("gate_booth", "Gate booth", Street, (2.6, 1.9, 3.05), gate_booth),
    prop!("boom_barrier", "Boom barrier", Street, (4.8, 0.7, 1.2), boom_barrier),
    // street
    prop!("bus_shelter", "Bus shelter", Street, (4.2, 1.7, 2.65), bus_shelter),
    prop!("street_lamp", "Street lamp", Street, (2.0, 0.5, 8.0), street_lamp),
    prop!("traffic_light", "Traffic light", Street, (0.7, 0.55, 3.9), traffic_light),
    prop!("bench", "Bench", Street, (1.8, 0.65, 0.85), bench),
    prop!("litter_bin", "Litter bin", Street, (0.6, 0.6, 1.0), litter_bin),
    prop!("vending", "Vending machine", Street, (0.95, 0.8, 1.9), vending),
    prop!("ev_charger", "Charging post", Street, (0.6, 0.45, 1.55), ev_charger),
    prop!("planter", "Planter with a shrub", Street, (2.0, 1.0, 1.65), planter),
    // industrial
    prop!("pallets", "Stack of pallets", Industrial, (1.25, 1.05, 1.3), pallets),
    prop!("crates", "Wooden crates", Industrial, (2.2, 1.5, 1.65), crates),
    prop!("drums", "Drums on a pallet", Industrial, (1.2, 1.2, 1.05), drums),
    prop!("ibc", "Caged tank (IBC)", Industrial, (1.2, 1.0, 1.18), ibc),
    prop!("cable_reel", "Cable reel", Industrial, (1.0, 1.7, 1.7), cable_reel),
    prop!("gas_cage", "Gas cylinder cage", Industrial, (1.6, 0.9, 1.95), gas_cage),
    prop!("skip", "Skip", Industrial, (4.0, 2.0, 1.75), skip),
    prop!("wheelie_bins", "Wheelie bins", Industrial, (2.3, 0.85, 1.25), wheelie_bins),
    prop!("substation", "Substation kiosk", Industrial, (2.6, 1.6, 2.35), substation),
    prop!("genset", "Generator set", Industrial, (3.2, 1.3, 1.9), genset),
    prop!("site_cabin", "Site cabin", Industrial, (6.0, 3.3, 2.9), site_cabin),
    prop!("compressor", "Towed compressor", Industrial, (3.0, 1.6, 1.45), compressor),
    prop!("pipes", "Steel pipes on timbers", Industrial, (6.2, 1.8, 0.95), pipes),
    prop!("hvac", "Rooftop air handler", Industrial, (2.4, 1.3, 1.45), hvac),
    prop!("toilet", "Portable toilet", Industrial, (1.2, 1.2, 2.35), toilet),
    // nature
    prop!("tree_round", "Round tree", Nature, (5.4, 5.4, 7.4), tree_round),
    prop!("tree_poplar", "Poplar", Nature, (2.8, 2.8, 10.0), tree_poplar),
    prop!("tree_pine", "Pine", Nature, (4.4, 4.4, 9.5), tree_pine),
    prop!("tree_palm", "Palm", Nature, (5.0, 5.0, 7.6), tree_palm),
    prop!("tree_blossom", "Blossom tree", Nature, (5.0, 5.0, 6.0), tree_blossom),
    prop!("tree_young", "Young tree in a grate", Nature, (1.8, 1.8, 4.2), tree_young),
    prop!("bush_round", "Round bush", Nature, (1.8, 1.6, 1.3), bush_round),
    prop!("bush_flowering", "Flowering bush", Nature, (1.8, 1.4, 1.15), bush_flowering),
    prop!("hedge", "Hedge", Nature, (3.0, 0.95, 1.35), hedge),
    prop!("grass", "Grass tufts", Nature, (1.4, 1.4, 0.7), grass),
    prop!("agave", "Coastal agave", Nature, (1.5, 1.5, 1.1), agave),
    prop!("rock", "Rock with moss", Nature, (1.8, 1.4, 0.9), rock),
];

// ---------------------------------------------------------------------------------------------- shared pieces

/// A tyre across `t0..t1` at `s`, radius `r`, with its rim and hub on the outer face (the side away from `mid`).
pub fn tyre(m: &mut ArtMesh, l: &Local, s: f32, r: f32, t0: f32, t1: f32, mid: f32) {
    l.drum(m, Paint::Rubber, s, r, t0, t1, r, 12);
    let (h0, h1) = if t0 < mid { (t0 - 0.01, t0 + 0.03) } else { (t1 - 0.03, t1 + 0.01) };
    l.drum(m, Paint::Steel, s, r, h0, h1, r * 0.56, 10);
    l.drum(m, Paint::SteelDark, s, r, h0 - 0.008, h1 + 0.008, r * 0.2, 6);
}

/// A pair of tyres either side of a body of width `wid`, at `s`.
pub fn axle(m: &mut ArtMesh, l: &Local, s: f32, r: f32, tw: f32) {
    let wid = l.wid;
    tyre(m, l, s, r, 0.02, 0.02 + tw, wid / 2.0);
    tyre(m, l, s, r, wid - 0.02 - tw, wid - 0.02, wid / 2.0);
}

/// A low-poly, faceted ellipsoid: `rings` bands of `seg` facets, each vertex nudged by up to `jitter` of the radius
/// (crowns, bushes, tarps, rocks).
pub fn blob(m: &mut ArtMesh, paint: Paint, c: Vec3, r: Vec3, seg: usize, rings: usize, jitter: f32, salt: u32) {
    let v = |i: usize, j: usize| {
        // i: 0 = bottom pole .. rings = top pole
        let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / rings as f32;
        let lon = std::f32::consts::TAU * (j % seg) as f32 / seg as f32 + if i % 2 == 0 { 0.0 } else { 0.5 / seg as f32 * std::f32::consts::TAU };
        let k = if i == 0 || i == rings { 1.0 } else { 1.0 + jitter * (hash01(i as f32, (j % seg) as f32, salt) * 2.0 - 1.0) };
        c + Vec3::new(lat.cos() * lon.cos() * r.x, lat.cos() * lon.sin() * r.y, lat.sin() * r.z) * k
    };
    for i in 0..rings {
        for j in 0..seg {
            let (a, b, cc, d) = (v(i, j), v(i, j + 1), v(i + 1, j + 1), v(i + 1, j));
            for tri in [[a, b, cc], [a, cc, d]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                if n.length_squared() < 1e-10 {
                    continue;
                }
                let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
                let n = if n.dot(mid - c) < 0.0 { -n } else { n };
                m.poly(paint, &tri, n);
            }
        }
    }
}

/// A rotating beacon on a small base at `p`.
pub fn beacon(m: &mut ArtMesh, p: Vec3) {
    m.prism(Paint::SteelDark, p, p + Vec3::Z * 0.04, 0.08, 8);
    m.prism(Paint::RackOrange, p + Vec3::Z * 0.04, p + Vec3::Z * 0.16, 0.06, 8);
}

/// A railing along `a`-`b` (local s, t at the base height `z`): posts every metre or so, a top rail and a knee rail.
pub fn railing(m: &mut ArtMesh, l: &Local, paint: Paint, a: (f32, f32), b: (f32, f32), z: f32, h: f32) {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let n = (len / 1.0).ceil().max(1.0) as usize;
    for k in 0..=n {
        let f = k as f32 / n as f32;
        let (s, t) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
        l.bar(m, paint, (s, t, z), (s, t, z + h), 0.04);
    }
    for zz in [z + h, z + h * 0.5] {
        l.bar(m, paint, (a.0, a.1, zz), (b.0, b.1, zz), 0.035);
    }
}

// ---------------------------------------------------------------------------------------------- vehicles

/// A reach stacker with a 20 ft box on its spreader: front drive axle with twin tyres, the counterweight at the
/// back, the cab raised in the middle, the telescopic boom from the back up over the cab to the rotating top-lift
/// spreader across the front.
fn reach_stacker(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let (b0, b1) = (c - 1.6, c + 1.6);
    let body = Paint::ForkliftBody;
    // the chassis, frame rails under it
    l.cuboid(m, Paint::SteelDark, 1.0, b0 + 0.3, 0.55, 8.6, b1 - 0.3, 0.95);
    l.cuboid(m, body, 0.2, b0 + 0.2, 0.95, 8.4, b1 - 0.2, 1.5);
    // wheels: twin fronts under the boom's head, singles at the back (it steers on them)
    for t in [(b0 - 0.05, b0 + 0.55), (b0 + 0.6, b0 + 1.1), (b1 - 1.1, b1 - 0.6), (b1 - 0.55, b1 + 0.05)] {
        tyre(m, l, 7.2, 0.82, t.0, t.1, c);
    }
    for t in [(b0 + 0.05, b0 + 0.6), (b1 - 0.6, b1 - 0.05)] {
        tyre(m, l, 1.7, 0.72, t.0, t.1, c);
    }
    // mudguards
    for (t0, t1) in [(b0 - 0.08, b0 + 1.15), (b1 - 1.15, b1 + 0.08)] {
        l.cuboid(m, Paint::SteelDark, 6.2, t0, 1.62, 8.25, t1, 1.7);
    }
    // the counterweight: a deep block at the back, a hazard band and lamps across its tail
    l.cuboid(m, body, 0.0, b0 + 0.1, 0.7, 1.4, b1 - 0.1, 2.5);
    l.cuboid(m, Paint::SteelDark, 0.0, b0 + 0.12, 2.5, 1.4, b1 - 0.12, 2.6);
    for k in 0..6 {
        let t0 = b0 + 0.3 + (b1 - b0 - 0.6) * k as f32 / 6.0;
        let paint = if k % 2 == 0 { Paint::LineYellow } else { Paint::Hazard };
        l.cuboid(m, paint, -0.03, t0, 0.85, 0.0, t0 + (b1 - b0 - 0.6) / 6.0, 1.05);
    }
    for t in [b0 + 0.18, b1 - 0.38] {
        l.cuboid(m, Paint::TailRed, -0.04, t, 1.2, 0.0, t + 0.2, 1.35);
    }
    // the engine housing with its grille, the exhaust
    l.cuboid(m, body, 1.4, b0 + 0.2, 1.5, 3.4, b1 - 0.2, 2.4);
    for k in 0..5 {
        let s = 1.6 + k as f32 * 0.32;
        l.cuboid(m, Paint::SteelDark, s, b0 + 0.18, 1.7, s + 0.16, b0 + 0.2, 2.2);
    }
    m.prism(Paint::SteelDark, l.p(2.0, b1 - 0.45, 2.4), l.p(2.0, b1 - 0.45, 3.2), 0.07, 8);
    // the cab: raised on the chassis's left, glazed all round, a roof with a beacon
    let (cs0, cs1, ct0, ct1) = (4.2, 6.0, b0 + 0.05, b0 + 1.55);
    l.cuboid(m, body, cs0, ct0, 1.5, cs1, ct1, 2.3);
    l.cuboid(m, Paint::Glass, cs0 + 0.05, ct0 + 0.05, 2.3, cs1 - 0.05, ct1 - 0.05, 3.3);
    for (s, t) in [(cs0, ct0), (cs1 - 0.08, ct0), (cs0, ct1 - 0.08), (cs1 - 0.08, ct1 - 0.08)] {
        l.cuboid(m, body, s, t, 2.3, s + 0.08, t + 0.08, 3.3);
    }
    l.cuboid(m, Paint::CabWhite, cs0 - 0.1, ct0 - 0.1, 3.3, cs1 + 0.1, ct1 + 0.1, 3.42);
    beacon(m, l.p((cs0 + cs1) / 2.0, (ct0 + ct1) / 2.0, 3.42));
    l.bar(m, Paint::SteelDark, (cs0 + 0.2, ct0 - 0.05, 0.95), (cs0 + 0.2, ct0 - 0.05, 2.2), 0.05);
    for z in [1.15, 1.45, 1.75, 2.05] {
        l.cuboid(m, Paint::SteelDark, cs0 + 0.05, ct0 - 0.25, z, cs0 + 0.55, ct0 - 0.05, z + 0.04);
    }
    // the boom: from its pivot over the back to the head over the front axle, its lift ram under it
    let pivot = (2.1, c, 2.8);
    // the spreader's middle (s): a 20 ft box on it lies across the front, its far side at the footprint's end
    let hx = len - 1.25;
    let head = (hx, c, h - 1.2);
    for (t, w) in [(-0.25, 0.42), (0.25, 0.42)] {
        l.bar(m, body, (pivot.0, c + t, pivot.2), (head.0 - 1.6, c + t, head.2 - 0.55), w);
    }
    l.bar(m, Paint::Steel, (head.0 - 2.2, c, head.2 - 0.6), (head.0, c, head.2), 0.6);
    l.cuboid(m, Paint::SteelDark, 1.9, c - 0.55, 2.4, 2.4, c + 0.55, 3.0);
    l.bar(m, Paint::Steel, (5.6, c, 1.5), (7.6, c, 4.0), 0.22);
    l.bar(m, Paint::SteelDark, (5.6, c, 1.5), (6.6, c, 2.75), 0.3);
    // the rotator and the spreader across the front, a 20 ft box on it
    m.prism(Paint::SteelDark, l.p(head.0, c, head.2 - 0.1), l.p(head.0, c, head.2 - 0.5), 0.35, 10);
    let (sz0, sz1) = (head.2 - 0.9, head.2 - 0.5);
    l.cuboid(m, Paint::CraneYellow, hx - 0.7, 0.0, sz0, hx + 0.7, wid, sz1);
    l.cuboid(m, Paint::SteelDark, hx - 0.6, c - 0.9, sz1, hx + 0.6, c + 0.9, sz1 + 0.1);
    for t in [0.05, wid - 0.25] {
        l.cuboid(m, Paint::Hazard, hx - 0.7, t, sz0 - 0.11, hx + 0.7, t + 0.2, sz0);
    }
    let mut boxl = Local::flat(l.p(hx - 1.22, 0.17, 0.0), l.p(hx + 1.22, wid - 0.17, 0.0), Some(false));
    boxl.o.z = sz0 - 2.61;
    container(m, &boxl, 2.6, 6, Detail::Near);
}

/// A terminal tractor (a yard truck): a one-seat cab offset to the left, the engine under a short hood beside it, the
/// lifting fifth wheel behind, twin tyres on the drive axle.
fn terminal_tractor(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let body = Paint::Box(6);
    // the frame and bumpers
    l.cuboid(m, Paint::SteelDark, 0.3, c - 0.55, 0.45, len - 0.25, c + 0.55, 0.8);
    l.cuboid(m, Paint::SteelDark, len - 0.25, 0.25, 0.4, len, wid - 0.25, 0.8);
    l.cuboid(m, Paint::Hazard, len - 0.03, 0.35, 0.5, len + 0.01, wid - 0.35, 0.7);
    // wheels: singles at the front, twins at the back
    axle(m, l, len - 1.2, 0.55, 0.38);
    for (t0, t1) in [(0.02, 0.36), (0.38, 0.72), (wid - 0.72, wid - 0.38), (wid - 0.36, wid - 0.02)] {
        tyre(m, l, 1.3, 0.55, t0, t1, c);
    }
    for (t0, t1) in [(0.0, 0.75), (wid - 0.75, wid)] {
        l.cuboid(m, Paint::SteelDark, 0.6, t0, 1.12, 2.0, t1, 1.18);
        l.cuboid(m, Paint::SteelDark, len - 1.75, t0, 1.12, len - 0.65, t1, 1.18);
    }
    // the cab on the left, the hood on the right
    let (cs0, cs1) = (len - 2.6, len - 0.35);
    l.cuboid(m, body, cs0, 0.1, 0.8, cs1, 1.35, 1.55);
    l.cuboid(m, Paint::Glass, cs0 + 0.05, 0.14, 1.55, cs1 - 0.05, 1.31, 2.75);
    for (s, t) in [(cs0, 0.1), (cs1 - 0.1, 0.1), (cs0, 1.25), (cs1 - 0.1, 1.25)] {
        l.cuboid(m, body, s, t, 1.55, s + 0.1, t + 0.1, 2.75);
    }
    l.cuboid(m, body, cs0 - 0.05, 0.05, 2.75, cs1 + 0.05, 1.4, 2.95);
    beacon(m, l.p(cs0 + 0.4, 0.7, 2.95));
    for t in [0.25, 1.15] {
        l.cuboid(m, Paint::Lamp, cs1 + 0.02, t - 0.1, 2.6, cs1 + 0.06, t + 0.1, 2.7);
    }
    l.cuboid(m, body, cs0 + 0.3, 1.35, 0.8, cs1, wid - 0.1, 1.5);
    for k in 0..4 {
        let s = cs0 + 0.5 + k as f32 * 0.35;
        l.cuboid(m, Paint::SteelDark, s, 1.5, 1.5, s + 0.18, wid - 0.2, 1.52);
    }
    m.prism(Paint::SteelDark, l.p(cs0 + 0.2, wid - 0.25, 1.5), l.p(cs0 + 0.2, wid - 0.25, 3.0), 0.06, 8);
    // a grab step and handles at the door
    for z in [0.55, 0.95] {
        l.cuboid(m, Paint::SteelDark, cs0 + 0.3, -0.1, z, cs0 + 0.9, 0.1, z + 0.04);
    }
    // the fifth wheel on its lifting boom, air lines coiled to the cab's back
    l.cuboid(m, Paint::SteelDark, 0.4, c - 0.45, 0.8, 2.2, c + 0.45, 1.05);
    m.prism(Paint::Steel, l.p(1.2, c, 1.05), l.p(1.2, c, 1.15), 0.55, 12);
    l.cuboid(m, Paint::SteelDark, 0.6, c - 0.07, 1.15, 1.2, c + 0.07, 1.17);
    for (t, paint) in [(c - 0.25, Paint::SignCoral), (c + 0.25, Paint::SignTeal)] {
        l.bar(m, paint, (cs0 - 0.05, t, 2.2), (2.3, t, 1.25), 0.04);
    }
    for t in [0.12, wid - 0.32] {
        l.cuboid(m, Paint::TailRed, -0.02, t, 0.55, 0.3, t + 0.2, 0.7);
    }
}

/// The port's service van: a long-wheelbase panel van, raked windscreen, a light bar and a ladder on the roof rack,
/// a hazard stripe along its sides.
fn service_van(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Render;
    let (w0, w1) = (0.08, wid - 0.08);
    axle(m, l, 0.95, 0.36, 0.26);
    axle(m, l, len - 1.0, 0.36, 0.26);
    // the body: the load box, the cab with its raked screen, the bonnet
    l.cuboid(m, body, 0.05, w0, 0.32, len - 1.45, w1, 2.25);
    let nose = len - 0.05;
    let (sf, st) = (len - 1.45, len - 0.75);
    m.hexa(
        body,
        [
            l.p(sf, w0, 0.32),
            l.p(nose, w0, 0.32),
            l.p(nose, w1, 0.32),
            l.p(sf, w1, 0.32),
            l.p(sf, w0, 2.25),
            l.p(st, w0, 1.15),
            l.p(st, w1, 1.15),
            l.p(sf, w1, 2.25),
        ],
    );
    l.cuboid(m, body, st, w0, 0.32, nose, w1, 1.1);
    // the windscreen and side windows (glass set on the faces)
    // the screen lies 1 cm off the raked face (its normal: up and forward)
    let rake = Vec3::new(2.25 - 1.15, 0.0, st - sf).normalize();
    let off = rake * 0.01;
    m.poly(
        Paint::Glass,
        &[l.p(sf + 0.08, w0 + 0.12, 2.15) + off, l.p(st - 0.04, w0 + 0.12, 1.2) + off, l.p(st - 0.04, w1 - 0.12, 1.2) + off, l.p(sf + 0.08, w1 - 0.12, 2.15) + off],
        rake,
    );
    for (t0, t1) in [(w0 - 0.012, w0), (w1, w1 + 0.012)] {
        l.cuboid(m, Paint::Glass, sf - 0.5, t0, 1.3, sf + 0.1, t1, 2.0);
    }
    // bumpers, grille, lamps
    l.cuboid(m, Paint::SteelDark, nose, w0 - 0.02, 0.3, nose + 0.08, w1 + 0.02, 0.55);
    l.cuboid(m, Paint::SteelDark, -0.06, w0 - 0.02, 0.3, 0.05, w1 + 0.02, 0.55);
    l.cuboid(m, Paint::SteelDark, nose, wid / 2.0 - 0.45, 0.65, nose + 0.02, wid / 2.0 + 0.45, 0.95);
    for t in [w0 + 0.1, w1 - 0.35] {
        l.cuboid(m, Paint::Lamp, nose, t, 0.75, nose + 0.03, t + 0.25, 0.92);
        l.cuboid(m, Paint::TailRed, -0.03, t, 1.3, 0.05, t + 0.25, 1.75);
    }
    // the hazard stripe along both sides, the rear doors' split, the side door's line
    for (t0, t1) in [(w0 - 0.01, w0), (w1, w1 + 0.01)] {
        for k in 0..5 {
            let s0 = 0.2 + k as f32 * 0.8;
            l.cuboid(m, Paint::RackOrange, s0, t0, 0.95, s0 + 0.4, t1, 1.15);
        }
        l.cuboid(m, Paint::SteelDark, 2.3, t0, 0.4, 2.34, t1, 2.1);
    }
    l.cuboid(m, Paint::SteelDark, -0.005, wid / 2.0 - 0.02, 0.35, 0.05, wid / 2.0 + 0.02, 2.2);
    // the mirrors
    for (t0, t1) in [(w0 - 0.18, w0), (w1, w1 + 0.18)] {
        l.cuboid(m, Paint::SteelDark, sf + 0.1, t0, 1.55, sf + 0.2, t1, 1.85);
    }
    // the roof rack, the ladder on it, the light bar over the cab
    for s in [0.3, 1.5, 2.7] {
        l.cuboid(m, Paint::SteelDark, s, w0 + 0.1, 2.25, s + 0.06, w1 - 0.1, 2.32);
    }
    for t in [w0 + 0.12, w1 - 0.18] {
        l.cuboid(m, Paint::SteelDark, 0.2, t, 2.32, 3.0, t + 0.06, 2.36);
    }
    for t in [w0 + 0.35, w0 + 0.75] {
        l.cuboid(m, Paint::Steel, 0.1, t, 2.36, 3.1, t + 0.05, 2.42);
    }
    for k in 0..9 {
        let s = 0.25 + k as f32 * 0.33;
        l.cuboid(m, Paint::Steel, s, w0 + 0.35, 2.37, s + 0.04, w0 + 0.8, 2.41);
    }
    l.cuboid(m, Paint::SteelDark, sf - 0.4, w0 + 0.2, 2.25, sf - 0.2, w1 - 0.2, 2.32);
    for (k, t) in [w0 + 0.25, wid / 2.0 - 0.2, w1 - 0.6].into_iter().enumerate() {
        let paint = if k == 1 { Paint::Lamp } else { Paint::RackOrange };
        l.cuboid(m, paint, sf - 0.38, t, 2.32, sf - 0.22, t + 0.38, 2.45);
    }
}

/// A mobile light tower: a generator housing on a single-axle trailer, the drawbar, four outrigger legs, the mast
/// raised with a frame of four floodlights on top.
fn light_tower(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let (h0, h1) = (c - 0.65, c + 0.65);
    axle(m, l, 1.4, 0.33, 0.2);
    l.cuboid(m, Paint::SteelDark, 0.25, h0 - 0.15, 0.4, 2.7, h1 + 0.15, 0.55);
    for (t0, t1) in [(h0 - 0.38, h0 - 0.12), (h1 + 0.12, h1 + 0.38)] {
        l.cuboid(m, Paint::SteelDark, 0.95, t0, 0.72, 1.85, t1, 0.78);
    }
    // the housing: canopy, louvres, a door, the hazard corners
    let body = Paint::CraneYellow;
    l.cuboid(m, body, 0.3, h0, 0.55, 2.6, h1, 1.85);
    m.wedge(body, l.p(0.3, h0, 1.85), l.p(2.6, c, 2.0), Vec3::Y);
    m.wedge(body, l.p(0.3, c, 1.85), l.p(2.6, h1, 2.0), Vec3::NEG_Y);
    for k in 0..6 {
        let s = 0.55 + k as f32 * 0.3;
        l.cuboid(m, Paint::SteelDark, s, h0 - 0.02, 1.2, s + 0.16, h0, 1.6);
        l.cuboid(m, Paint::SteelDark, s, h1, 1.2, s + 0.16, h1 + 0.02, 1.6);
    }
    l.cuboid(m, Paint::SteelDark, 0.28, h0 + 0.2, 0.7, 0.3, h1 - 0.2, 1.7);
    // the drawbar, its jockey wheel and hitch
    l.bar(m, Paint::SteelDark, (2.6, h0 + 0.1, 0.5), (len - 0.2, c, 0.5), 0.1);
    l.bar(m, Paint::SteelDark, (2.6, h1 - 0.1, 0.5), (len - 0.2, c, 0.5), 0.1);
    l.cuboid(m, Paint::SteelDark, len - 0.25, c - 0.08, 0.42, len, c + 0.08, 0.58);
    m.prism(Paint::SteelDark, l.p(len - 0.7, c, 0.1), l.p(len - 0.7, c, 0.7), 0.04, 6);
    l.drum(m, Paint::Rubber, len - 0.7, 0.1, c - 0.04, c + 0.04, 0.1, 8);
    // the outrigger legs, out and down onto pads
    for (s, t, dt) in [(0.4, h0, -0.75), (0.4, h1, 0.75), (2.5, h0, -0.75), (2.5, h1, 0.75)] {
        let tip = (t + dt).clamp(0.05, wid - 0.05);
        l.bar(m, Paint::SteelDark, (s, t, 0.5), (s, tip, 0.5), 0.09);
        l.bar(m, Paint::Steel, (s, tip, 0.5), (s, tip, 0.06), 0.06);
        l.cuboid(m, Paint::SteelDark, s - 0.14, tip - 0.14, 0.0, s + 0.14, tip + 0.14, 0.05);
    }
    // the mast in three telescoping sections, the lamp frame square across its top
    let top = h;
    let ms = 0.6;
    for (k, (z0, z1, w)) in [(1.6, 4.0, 0.2), (4.0, 6.3, 0.16), (6.3, top - 0.9, 0.12)].into_iter().enumerate() {
        let _ = k;
        l.cuboid(m, Paint::Steel, ms - w / 2.0, c - w / 2.0, z0, ms + w / 2.0, c + w / 2.0, z1);
        l.cuboid(m, Paint::SteelDark, ms - w / 2.0 - 0.02, c - w / 2.0 - 0.02, z1 - 0.12, ms + w / 2.0 + 0.02, c + w / 2.0 + 0.02, z1);
    }
    let fz = top - 0.9;
    l.cuboid(m, Paint::SteelDark, ms - 0.05, c - 0.95, fz, ms + 0.05, c + 0.95, fz + 0.1);
    for t in [c - 0.55, c + 0.55] {
        for z in [fz + 0.1, fz + 0.5] {
            let lz = z;
            l.cuboid(m, Paint::SteelDark, ms - 0.05, t - 0.3, lz, ms + 0.25, t + 0.3, lz + 0.35);
            l.cuboid(m, Paint::Lamp, ms + 0.25, t - 0.25, lz + 0.04, ms + 0.28, t + 0.25, lz + 0.31);
        }
    }
}

/// A scissor lift, lowered: a low chassis on four solid wheels, the crossed arms folded down, the railed platform on
/// top and its control box.
fn scissor_lift(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    for s in [0.38, len - 0.38] {
        for (t0, t1) in [(0.02, 0.2), (wid - 0.2, wid - 0.02)] {
            l.drum(m, Paint::Rubber, s, 0.18, t0, t1, 0.18, 10);
            let (h0, h1) = if t0 < c { (t0 - 0.01, t0 + 0.02) } else { (t1 - 0.02, t1 + 0.01) };
            l.drum(m, Paint::SteelDark, s, 0.18, h0, h1, 0.09, 6);
        }
    }
    let body = Paint::SignTeal;
    l.cuboid(m, body, 0.05, 0.22, 0.12, len - 0.05, wid - 0.22, 0.55);
    l.cuboid(m, Paint::SteelDark, 0.6, 0.2, 0.2, len - 0.6, 0.22, 0.48);
    l.cuboid(m, Paint::SteelDark, 0.6, wid - 0.22, 0.2, len - 0.6, wid - 0.2, 0.48);
    // the scissor arms: three stages of crossed bars each side
    let (a0, a1) = (0.3, len - 0.3);
    for t in [0.28, wid - 0.28] {
        for k in 0..3 {
            let z0 = 0.6 + k as f32 * 0.32;
            l.bar(m, Paint::SteelDark, (a0, t, z0), (a1, t, z0 + 0.3), 0.07);
            l.bar(m, Paint::SteelDark, (a0, t, z0 + 0.3), (a1, t, z0), 0.07);
        }
    }
    // the platform, its kick plates, the rails and the gate
    let pz = 1.6;
    l.cuboid(m, Paint::SteelDark, 0.0, 0.0, pz, len, wid, pz + 0.12);
    l.cuboid(m, body, 0.0, 0.0, pz + 0.12, len, 0.04, pz + 0.27);
    l.cuboid(m, body, 0.0, wid - 0.04, pz + 0.12, len, wid, pz + 0.27);
    railing(m, l, Paint::CraneYellow, (0.03, 0.03), (len - 0.03, 0.03), pz + 0.13, 0.92);
    railing(m, l, Paint::CraneYellow, (0.03, wid - 0.03), (len - 0.03, wid - 0.03), pz + 0.13, 0.92);
    railing(m, l, Paint::CraneYellow, (len - 0.03, 0.03), (len - 0.03, wid - 0.03), pz + 0.13, 0.92);
    l.bar(m, Paint::CraneYellow, (0.03, 0.03, pz + 1.04), (0.03, wid - 0.03, pz + 1.04), 0.035);
    // the control box on the front rail
    l.cuboid(m, Paint::SteelDark, len - 0.32, c - 0.2, pz + 0.75, len - 0.05, c + 0.2, pz + 0.95);
    l.cuboid(m, Paint::SignCoral, len - 0.25, c - 0.04, pz + 0.95, len - 0.17, c + 0.04, pz + 1.0);
}

/// A hand pallet jack: two forks with their load wheels, the hydraulic unit, the steering wheels and the long handle.
fn pallet_jack(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    for t in [0.02, wid - 0.18] {
        l.cuboid(m, Paint::SteelDark, 0.4, t, 0.04, len, t + 0.16, 0.085);
        l.cuboid(m, Paint::SteelDark, 0.4, t, 0.085, len - 0.05, t + 0.02, 0.1);
        l.cuboid(m, Paint::SteelDark, 0.4, t + 0.14, 0.085, len - 0.05, t + 0.16, 0.1);
        l.drum(m, Paint::Rubber, len - 0.12, 0.04, t + 0.03, t + 0.13, 0.04, 8);
    }
    let body = Paint::SignCoral;
    l.cuboid(m, body, 0.22, 0.02, 0.06, 0.45, wid - 0.02, 0.2);
    m.prism(body, l.p(0.3, c, 0.2), l.p(0.3, c, 0.5), 0.07, 10);
    m.prism(Paint::Steel, l.p(0.3, c, 0.5), l.p(0.3, c, 0.56), 0.04, 8);
    for t in [c - 0.1, c + 0.04] {
        l.drum(m, Paint::Rubber, 0.2, 0.09, t, t + 0.06, 0.09, 10);
    }
    // the handle: a tall loop with its lever
    l.bar(m, body, (0.32, c, 0.5), (0.05, c, 1.1), 0.05);
    l.bar(m, body, (0.05, c - 0.17, 1.12), (0.05, c + 0.17, 1.12), 0.05);
    for t in [c - 0.17, c + 0.17] {
        l.bar(m, body, (0.07, c, 1.02), (0.05, t, 1.12), 0.04);
        l.bar(m, Paint::Rubber, (0.05, t, 1.12), (0.03, t, 1.24), 0.05);
    }
    l.bar(m, Paint::Rubber, (0.03, c - 0.17, 1.24), (0.03, c + 0.17, 1.24), 0.05);
    l.bar(m, Paint::SteelDark, (0.07, c, 1.1), (0.14, c, 0.96), 0.02);
}

/// A fuel bowser: an oval tank on a two-axle chassis, the drawbar, a walkway and manhole on top, the hose reel and
/// pump cabinet at the back.
fn fuel_bowser(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    for s in [0.9, 1.75] {
        axle(m, l, s, 0.32, 0.2);
    }
    l.cuboid(m, Paint::SteelDark, 0.4, c - 0.5, 0.42, 2.3, c + 0.5, 0.58);
    for (t0, t1) in [(0.0, 0.24), (wid - 0.24, wid)] {
        l.cuboid(m, Paint::SteelDark, 0.5, t0, 0.68, 2.15, t1, 0.73);
    }
    // the tank: an octagonal section along s, banded, end caps proud
    let (r, zc) = (0.62, 1.3);
    let k = r * 0.42;
    let prof = [(-r, -k), (-k, -r), (k, -r), (r, -k), (r, k), (k, r), (-k, r), (-r, k)];
    let shape: Vec<(f32, f32)> = prof.iter().map(|&(a, b)| (a * 1.25, zc + b)).collect();
    m.extrude(Paint::Render, &shape, true, c, 0.2, 3.1);
    for s in [0.15, 3.1] {
        let cap: Vec<(f32, f32)> = prof.iter().map(|&(a, b)| (a * 1.2, zc + b * 0.96)).collect();
        m.extrude(Paint::Steel, &cap, true, c, s, s + 0.05);
    }
    for s in [0.9, 1.65, 2.4] {
        let band: Vec<(f32, f32)> = prof.iter().map(|&(a, b)| (a * 1.27, zc + b * 1.02)).collect();
        m.extrude(Paint::RackOrange, &band, true, c, s, s + 0.12);
    }
    // a walkway with its rail and the manhole on top, the ladder at the back
    l.cuboid(m, Paint::SteelDark, 0.6, c - 0.3, zc + r, 2.8, c + 0.3, zc + r + 0.05);
    m.prism(Paint::Steel, l.p(1.7, c, zc + r + 0.05), l.p(1.7, c, zc + r + 0.18), 0.22, 10);
    railing(m, l, Paint::SteelDark, (0.6, c + 0.28), (2.8, c + 0.28), zc + r + 0.05, 0.6);
    for z in [0.3, 0.6, 0.9, 1.2, 1.5, 1.8] {
        l.cuboid(m, Paint::SteelDark, 0.02, c + 0.2, z, 0.1, c + 0.55, z + 0.03);
    }
    for t in [c + 0.2, c + 0.55] {
        l.bar(m, Paint::SteelDark, (0.06, t, 0.25), (0.06, t, 1.95), 0.035);
    }
    // the pump cabinet and the hose reel behind the tank
    l.cuboid(m, Paint::SteelDark, 0.0, c - 0.75, 0.6, 0.2, c + 0.1, 1.4);
    l.drum(m, Paint::Steel, 0.12, 1.75, c - 0.72, c - 0.42, 0.2, 10);
    l.drum(m, Paint::Rubber, 0.12, 1.75, c - 0.69, c - 0.45, 0.24, 10);
    // the drawbar to the front
    l.bar(m, Paint::SteelDark, (3.0, c - 0.45, 0.5), (len - 0.1, c, 0.45), 0.08);
    l.bar(m, Paint::SteelDark, (3.0, c + 0.45, 0.5), (len - 0.1, c, 0.45), 0.08);
    m.prism(Paint::SteelDark, l.p(len - 0.1, c, 0.38), l.p(len - 0.1, c, 0.52), 0.07, 8);
    for t in [0.1, wid - 0.3] {
        l.cuboid(m, Paint::TailRed, -0.02, t, 0.5, 0.05, t + 0.2, 0.62);
    }
}

// ---------------------------------------------------------------------------------------------- port

/// A 20 ft flat rack: a steel deck with corner posts and folding end walls, a machine under a tarp lashed to it.
fn flatrack(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let colour = Paint::Box(1);
    let frame = Paint::BoxFrame(1);
    // the deck: side rails, cross members under it, the floor boards
    l.cuboid(m, frame, 0.0, 0.0, 0.0, len, 0.18, 0.4);
    l.cuboid(m, frame, 0.0, wid - 0.18, 0.0, len, wid, 0.4);
    l.cuboid(m, Paint::WoodDark, 0.15, 0.18, 0.3, len - 0.15, wid - 0.18, 0.38);
    for k in 0..12 {
        let s = 0.4 + k as f32 * 0.45;
        l.cuboid(m, Paint::Wood, s, 0.18, 0.38, s + 0.4, wid - 0.18, 0.4);
    }
    // the end walls with their ribs, the corner posts with castings
    for (s0, s1) in [(0.0, 0.2), (len - 0.2, len)] {
        l.cuboid(m, colour, s0, 0.18, 0.4, s1, wid - 0.18, h - 0.15);
        for k in 0..5 {
            let t = 0.25 + k as f32 * (wid - 0.5) / 4.0;
            let (r0, r1) = if s0 < 0.1 { (s0 - 0.03, s0) } else { (s1, s1 + 0.03) };
            l.cuboid(m, frame, r0, t - 0.04, 0.5, r1, t + 0.04, h - 0.25);
        }
        for t in [0.0, wid - 0.18] {
            l.cuboid(m, frame, s0, t, 0.0, s1, t + 0.18, h);
            l.cuboid(m, Paint::SteelDark, s0 - 0.01, t - 0.01, h - 0.15, s1 + 0.01, t + 0.19, h);
        }
    }
    // the load: a crate-like machine under a grey tarp, its skids, the straps over it
    l.cuboid(m, Paint::WoodDark, 0.9, 0.5, 0.4, len - 0.9, 0.7, 0.55);
    l.cuboid(m, Paint::WoodDark, 0.9, wid - 0.7, 0.4, len - 0.9, wid - 0.5, 0.55);
    blob(m, Paint::Roof, l.p(len / 2.0, c, 1.3), Vec3::new(2.15, 0.95, 0.98), 10, 6, 0.06, 41);
    l.cuboid(m, Paint::Roof, 1.0, 0.25, 0.55, len - 1.0, wid - 0.25, 0.85);
    for s in [1.5, 3.0, 4.5] {
        l.bar(m, Paint::RackOrange, (s, 0.12, 0.42), (s, 0.4, 1.6), 0.05);
        l.bar(m, Paint::RackOrange, (s, 0.4, 1.6), (s, c, 2.27), 0.05);
        l.bar(m, Paint::RackOrange, (s, c, 2.27), (s, wid - 0.4, 1.6), 0.05);
        l.bar(m, Paint::RackOrange, (s, wid - 0.4, 1.6), (s, wid - 0.12, 0.42), 0.05);
    }
}

/// A refrigerated 20 ft box: the container itself, its machinery end (the condenser's grille and fans, the control
/// panel), and a clip-on generator set hung on the end with its fuel tank.
fn reefer(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    // the box, doors at the far end, the machinery end at s = 0 set in by the genset's depth
    let set = 0.45;
    let bl = Local::flat(l.p(set, 0.0, 0.0), l.p(len, wid, 0.0), Some(true));
    container(m, &bl, h, 4, Detail::Full);
    // the machinery panel: a frame, the condenser grille, two fans, the controller
    let s0 = set;
    l.cuboid(m, Paint::SteelDark, s0 - 0.04, 0.12, 0.2, s0, wid - 0.12, h - 0.2);
    for k in 0..10 {
        let z = 0.35 + k as f32 * 0.09;
        l.cuboid(m, Paint::Steel, s0 - 0.07, 0.2, z, s0 - 0.04, c - 0.05, z + 0.05);
    }
    for t in [c + 0.3, c + 0.85] {
        m.prism(Paint::Steel, l.p(s0 - 0.04, t, 1.55), l.p(s0 - 0.08, t, 1.55), 0.27, 12);
        for a in 0..4 {
            let ang = a as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
            let p = |r: f32| (s0 - 0.085, t + ang.cos() * r, 1.55 + ang.sin() * r);
            l.bar(m, Paint::SteelDark, p(0.03), p(0.24), 0.04);
        }
    }
    l.cuboid(m, Paint::SteelDark, s0 - 0.08, c + 0.15, 0.45, s0 - 0.04, c + 0.95, 1.05);
    l.cuboid(m, Paint::GlassClear, s0 - 0.09, c + 0.3, 0.75, s0 - 0.08, c + 0.6, 0.95);
    l.cuboid(m, Paint::SignTeal, s0 - 0.09, c + 0.65, 0.75, s0 - 0.08, c + 0.85, 0.95);
    // the clip-on genset: its housing hung on the lower corner castings, louvres, exhaust, the power cable
    l.cuboid(m, Paint::SignTeal, 0.0, 0.25, 0.15, set - 0.08, c - 0.1, 1.1);
    for k in 0..5 {
        let z = 0.3 + k as f32 * 0.15;
        l.cuboid(m, Paint::SteelDark, -0.02, 0.35, z, 0.0, c - 0.25, z + 0.07);
    }
    l.cuboid(m, Paint::Steel, 0.05, 0.25, 1.1, set - 0.1, c - 0.1, 1.15);
    m.prism(Paint::SteelDark, l.p(0.2, c - 0.3, 1.15), l.p(0.2, c - 0.3, 1.45), 0.04, 6);
    l.cuboid(m, Paint::SteelDark, 0.02, c - 0.05, 0.15, set - 0.1, wid - 0.3, 0.45);
    l.bar(m, Paint::Rubber, (0.2, c - 0.1, 0.9), (s0 - 0.08, c + 1.0, 1.2), 0.04);
}

/// A ring of `seg` short bars round `c` in the plane of `a` and `b` (unit vectors), radius `rr`, the bar `w` thick
/// (life rings, coiled hoses and cables).
pub fn torus(m: &mut ArtMesh, paint: Paint, c: Vec3, a: Vec3, b: Vec3, rr: f32, w: f32, seg: usize) {
    let at = |i: usize| {
        let ang = std::f32::consts::TAU * i as f32 / seg as f32;
        c + (a * ang.cos() + b * ang.sin()) * rr
    };
    for i in 0..seg {
        // each bar runs a little past its ends so the joints close
        let (p, q) = (at(i), at(i + 1));
        let d = (q - p) * 0.08;
        m.bar(paint, p - d, q + d, w);
    }
}

/// The lashing gear's cage: a yellow frame on fork pockets, steel mesh sides, and inside it the lashing bars in a heap
/// with the orange turnbuckles on top.
fn lashing_cage(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let frame = Paint::CraneYellow;
    for (s0, s1) in [(0.35, 0.7), (len - 0.7, len - 0.35)] {
        l.cuboid(m, Paint::SteelDark, s0, 0.0, 0.0, s1, wid, 0.12);
    }
    l.cuboid(m, frame, 0.0, 0.0, 0.12, len, wid, 0.24);
    for (s, t) in [(0.0, 0.0), (len - 0.08, 0.0), (0.0, wid - 0.08), (len - 0.08, wid - 0.08)] {
        l.cuboid(m, frame, s, t, 0.24, s + 0.08, t + 0.08, h);
    }
    for (a, b) in [((0.0, 0.04), (len, 0.04)), ((0.0, wid - 0.04), (len, wid - 0.04)), ((0.04, 0.0), (0.04, wid)), ((len - 0.04, 0.0), (len - 0.04, wid))] {
        l.bar(m, frame, (a.0, a.1, h - 0.04), (b.0, b.1, h - 0.04), 0.08);
        l.bar(m, frame, (a.0, a.1, 1.05), (b.0, b.1, 1.05), 0.06);
    }
    // the mesh: thin uprights on every side
    let n = 15;
    for k in 1..n {
        let s = len * k as f32 / n as f32;
        for t in [0.02, wid - 0.02] {
            l.bar(m, Paint::Steel, (s, t, 0.24), (s, t, h - 0.08), 0.02);
        }
    }
    for k in 1..7 {
        let t = wid * k as f32 / 7.0;
        for s in [0.02, len - 0.02] {
            l.bar(m, Paint::Steel, (s, t, 0.24), (s, t, h - 0.08), 0.02);
        }
    }
    // the bars in layers, the turnbuckles on top
    for layer in 0..4 {
        let z = 0.3 + layer as f32 * 0.07;
        for k in 0..9 {
            let t = 0.15 + k as f32 * 0.11 + if layer % 2 == 0 { 0.0 } else { 0.05 };
            let j = hash01(k as f32, layer as f32, 7) * 0.2;
            l.bar(m, Paint::SteelDark, (0.12 + j, t, z), (len - 0.15 - j, t, z), 0.045);
        }
    }
    for k in 0..7 {
        let s = 0.3 + k as f32 * 0.28;
        let t = 0.25 + hash01(s, 1.0, 9) * (wid - 0.5);
        l.drum(m, Paint::RackOrange, s, 0.65, t - 0.05, t + 0.05, 0.06, 6);
        l.bar(m, Paint::SteelDark, (s - 0.18, t, 0.62), (s + 0.18, t, 0.62), 0.04);
    }
}

/// A steel bin of twistlocks: slatted sides on feet, the heap of locks with their cones up.
fn twistlock_bin(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::SignTeal;
    for (s, t) in [(0.0, 0.0), (len - 0.12, 0.0), (0.0, wid - 0.12), (len - 0.12, wid - 0.12)] {
        l.cuboid(m, Paint::SteelDark, s, t, 0.0, s + 0.12, t + 0.12, h);
    }
    l.cuboid(m, body, 0.04, 0.04, 0.1, len - 0.04, wid - 0.04, 0.16);
    for k in 0..4 {
        let z = 0.22 + k as f32 * 0.17;
        l.cuboid(m, body, 0.12, 0.0, z, len - 0.12, 0.04, z + 0.12);
        l.cuboid(m, body, 0.12, wid - 0.04, z, len - 0.12, wid, z + 0.12);
        l.cuboid(m, body, 0.0, 0.12, z, 0.04, wid - 0.12, z + 0.12);
        l.cuboid(m, body, len - 0.04, 0.12, z, len, wid - 0.12, z + 0.12);
    }
    // the heap, and the locks on it
    blob(m, Paint::SteelDark, l.p(len / 2.0, wid / 2.0, 0.45), Vec3::new(0.5, 0.42, 0.32), 8, 4, 0.08, 13);
    for i in 0..5 {
        for j in 0..4 {
            let s = 0.22 + i as f32 * 0.19 + hash01(i as f32, j as f32, 3) * 0.05;
            let t = 0.2 + j as f32 * 0.2 + hash01(j as f32, i as f32, 4) * 0.05;
            let r2 = ((s - len / 2.0) / 0.5).powi(2) + ((t - wid / 2.0) / 0.42).powi(2);
            let z = 0.45 + 0.3 * (1.0 - r2).max(0.0).sqrt();
            l.cuboid(m, Paint::Steel, s - 0.06, t - 0.05, z - 0.02, s + 0.06, t + 0.05, z + 0.06);
            m.frustum(Paint::SteelDark, l.p(s, t, z + 0.06), l.p(s, t, z + 0.13), 0.04, 0.015, 6);
        }
    }
}

/// Old tyres: a stack of four with one leaning against it.
fn tyre_stack(m: &mut ArtMesh, l: &Local, _h: f32) {
    let r = 0.5;
    for k in 0..4 {
        let (ds, dt) = (hash01(k as f32, 0.0, 5) * 0.08, hash01(k as f32, 1.0, 5) * 0.08);
        let (s, t, z) = (0.55 + ds, 0.55 + dt, k as f32 * 0.24);
        m.prism(Paint::Rubber, l.p(s, t, z), l.p(s, t, z + 0.23), r, 14);
        m.prism(Paint::Hazard, l.p(s, t, z + 0.23), l.p(s, t, z + 0.236), r * 0.6, 14);
        m.prism(Paint::Hazard, l.p(s, t, z - 0.006), l.p(s, t, z), r * 0.6, 14);
    }
    // the leaning one, its axis tilted toward the stack
    let c = l.p(l.len - 0.14, 0.62, 0.48);
    let ax = Vec3::new(0.97, 0.0, 0.24).normalize() * 0.22;
    m.prism(Paint::Rubber, c - ax * 0.5, c + ax * 0.5, 0.47, 14);
}

/// A life ring station: a post with a backboard, the orange ring with white bands on it, its line coiled below.
fn life_ring(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = len / 2.0;
    l.cuboid(m, Paint::SteelDark, c - 0.04, wid - 0.12, 0.0, c + 0.04, wid - 0.04, h);
    l.cuboid(m, Paint::Render, c - 0.28, wid - 0.16, 0.85, c + 0.28, wid - 0.12, 1.62);
    l.cuboid(m, Paint::SignTeal, c - 0.22, wid - 0.165, 1.66, c + 0.22, wid - 0.12, 1.84);
    l.cuboid(m, Paint::SteelDark, c - 0.24, wid - 0.16, 1.62, c + 0.24, wid - 0.12, 1.66);
    let ring_c = l.p(c, wid - 0.24, 1.25);
    let (a, b) = (l.s_dir(), Vec3::Z);
    torus(m, Paint::RackOrange, ring_c, a, b, 0.24, 0.08, 14);
    for k in 0..4 {
        let ang = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        let p = ring_c + (a * ang.cos() + b * ang.sin()) * 0.24;
        let along = (b * ang.cos() - a * ang.sin()) * 0.045;
        m.bar(Paint::Render, p - along, p + along, 0.095);
    }
    // the hook it hangs on, the coiled line
    l.bar(m, Paint::SteelDark, (c, wid - 0.12, 1.5), (c, wid - 0.3, 1.52), 0.03);
    torus(m, Paint::Sand, l.p(c, wid - 0.22, 0.6), a, b, 0.13, 0.035, 10);
    torus(m, Paint::Sand, l.p(c, wid - 0.25, 0.58), a, b, 0.11, 0.035, 10);
}

/// A pillar fire hydrant: a flanged foot, the barrel, a domed bonnet with its nut, two hose outlets and the pumper
/// outlet, their caps on chains.
fn hydrant(m: &mut ArtMesh, l: &Local, _h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    let red = Paint::SignCoral;
    m.prism(Paint::SteelDark, c, c + Vec3::Z * 0.07, 0.24, 12);
    m.prism(red, c + Vec3::Z * 0.07, c + Vec3::Z * 0.12, 0.2, 12);
    m.frustum(red, c + Vec3::Z * 0.12, c + Vec3::Z * 0.74, 0.16, 0.145, 12);
    m.prism(red, c + Vec3::Z * 0.7, c + Vec3::Z * 0.76, 0.19, 12);
    m.frustum(red, c + Vec3::Z * 0.76, c + Vec3::Z * 0.94, 0.17, 0.07, 12);
    m.prism(Paint::SteelDark, c + Vec3::Z * 0.94, c + Vec3::Z * 1.0, 0.04, 5);
    let (sd, td) = (l.s_dir(), l.t_dir());
    for d in [sd, -sd] {
        m.prism(red, c + Vec3::Z * 0.55 + d * 0.13, c + Vec3::Z * 0.55 + d * 0.26, 0.06, 8);
        m.prism(Paint::SteelDark, c + Vec3::Z * 0.55 + d * 0.26, c + Vec3::Z * 0.55 + d * 0.31, 0.07, 6);
        m.bar(Paint::SteelDark, c + Vec3::Z * 0.75 + d * 0.15, c + Vec3::Z * 0.6 + d * 0.3, 0.012);
    }
    m.prism(red, c + Vec3::Z * 0.45 + td * 0.13, c + Vec3::Z * 0.45 + td * 0.3, 0.09, 10);
    m.prism(Paint::SteelDark, c + Vec3::Z * 0.45 + td * 0.3, c + Vec3::Z * 0.45 + td * 0.34, 0.1, 6);
}

/// A fire hose cabinet on legs: its red box, a glazed door showing the hose reel, the label and a beacon.
fn hose_cabinet(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let red = Paint::SignCoral;
    for s in [0.08, len - 0.14] {
        l.cuboid(m, Paint::SteelDark, s, wid / 2.0 - 0.03, 0.0, s + 0.06, wid / 2.0 + 0.03, 0.4);
    }
    // the box: its back and the rim round its open front (t = 0.04), the reel in it behind the glass
    let (z0, z1) = (0.4, h - 0.15);
    let back = 0.24;
    l.cuboid(m, red, 0.0, back, z0, len, wid, z1);
    for (s0, s1, a, b) in [(0.0, 0.08, z0, z1), (len - 0.08, len, z0, z1), (0.08, len - 0.08, z0, z0 + 0.1), (0.08, len - 0.08, z1 - 0.1, z1)] {
        l.cuboid(m, red, s0, 0.04, a, s1, back, b);
    }
    l.cuboid(m, Paint::SteelDark, -0.02, 0.02, z1, len + 0.02, wid + 0.02, z1 + 0.05);
    let c = len / 2.0;
    let zc = (z0 + z1) / 2.0;
    l.drum(m, Paint::Rubber, c, zc, 0.1, back, 0.3, 14);
    l.drum(m, Paint::Steel, c, zc, 0.09, 0.1, 0.12, 8);
    l.cuboid(m, Paint::GlassClear, 0.08, 0.05, z0 + 0.1, len - 0.08, 0.06, z1 - 0.1);
    l.cuboid(m, Paint::SteelDark, len - 0.2, 0.0, zc - 0.1, len - 0.14, 0.04, zc + 0.1);
    l.cuboid(m, Paint::Render, 0.15, 0.035, z0 + 0.02, len - 0.15, 0.04, z0 + 0.08);
    beacon(m, l.p(c, wid / 2.0, z1 + 0.05));
}

/// A water-filled plastic barrier: a broad foot and a narrow wall, the fill cap on top, a reflective band, the lugs
/// that join it to the next.
fn water_barrier(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let body = Paint::RackOrange;
    let foot = [(-0.27, 0.0), (0.27, 0.0), (0.27, 0.2), (0.15, 0.45), (-0.15, 0.45), (-0.27, 0.2)];
    let wall = [(-0.15, 0.45), (0.15, 0.45), (0.15, h - 0.12), (0.11, h), (-0.11, h), (-0.15, h - 0.12)];
    m.extrude(body, &foot, true, c, 0.1, len - 0.1);
    m.extrude(body, &wall, true, c, 0.1, len - 0.1);
    // the fork slots through the foot, the lugs at the ends
    for s in [0.5, len - 0.8] {
        for t in [c - 0.276, c + 0.271] {
            l.cuboid(m, Paint::Hazard, s, t, 0.03, s + 0.3, t + 0.005, 0.15);
        }
    }
    for (s0, s1) in [(0.0, 0.1), (len - 0.1, len)] {
        for z in [0.15, 0.6] {
            l.cuboid(m, body, s0, c - 0.1, z, s1, c + 0.1, z + 0.2);
        }
    }
    // the reflective band along both faces, the fill cap and drain plug
    for (t0, t1) in [(c - 0.155, c - 0.15), (c + 0.15, c + 0.155)] {
        l.cuboid(m, Paint::Render, 0.2, t0, h - 0.35, len - 0.2, t1, h - 0.25);
    }
    m.prism(Paint::Render, l.p(len / 2.0, c, h), l.p(len / 2.0, c, h + 0.03), 0.07, 8);
    l.cuboid(m, Paint::Render, 0.25, c - 0.271, 0.06, 0.37, c - 0.268, 0.14);
}

/// A precast concrete barrier: the safety-shape profile, lifting loops on top, joint slots and a reflector each side.
fn jersey_barrier(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let foot = [(-0.31, 0.0), (0.31, 0.0), (0.31, 0.08), (0.2, 0.33), (-0.2, 0.33), (-0.31, 0.08)];
    let wall = [(-0.2, 0.33), (0.2, 0.33), (0.1, h), (-0.1, h)];
    m.extrude(Paint::Concrete, &foot, true, c, 0.0, len);
    m.extrude(Paint::Concrete, &wall, true, c, 0.0, len);
    // a drain slot through the foot, its shadow on both faces
    for t in [c - 0.311, c + 0.306] {
        l.cuboid(m, Paint::Joint, len / 2.0 - 0.3, t, 0.0, len / 2.0 + 0.3, t + 0.005, 0.07);
    }
    for s in [0.5, len - 0.5] {
        l.bar(m, Paint::SteelDark, (s - 0.12, c, h - 0.02), (s, c, h + 0.08), 0.03);
        l.bar(m, Paint::SteelDark, (s, c, h + 0.08), (s + 0.12, c, h - 0.02), 0.03);
    }
    // reflectors on the sloped faces (a plate set just off the face, its normal out and up)
    for side in [-1.0f32, 1.0] {
        let n = Vec3::new(0.0, side * (h - 0.33), 0.1).normalize();
        let n = l.t_dir() * n.y + Vec3::Z * n.z;
        let at = |s: f32, z: f32| {
            let t = c + side * (0.2 - (0.1 * (z - 0.33) / (h - 0.33)));
            l.p(s, t, z) + n * 0.006
        };
        m.poly(Paint::LineYellow, &[at(len / 2.0 - 0.12, 0.6), at(len / 2.0 + 0.12, 0.6), at(len / 2.0 + 0.12, 0.7), at(len / 2.0 - 0.12, 0.7)], n);
    }
}

/// Three traffic cones with a striped cone bar resting on them.
fn cones(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let ss = [0.22, len / 2.0, len - 0.22];
    for (k, s) in ss.iter().copied().enumerate() {
        let t = c + (k as f32 - 1.0) * 0.12;
        l.cuboid(m, Paint::Rubber, s - 0.19, t - 0.19, 0.0, s + 0.19, t + 0.19, 0.04);
        let top = h - 0.06;
        m.frustum(Paint::RackOrange, l.p(s, t, 0.04), l.p(s, t, top), 0.15, 0.025, 10);
        // white sleeves: just proud of the cone where they sit
        for (z0, z1) in [(0.32, 0.42), (0.5, 0.56)] {
            let r = |z: f32| 0.15 + (0.025 - 0.15) * (z - 0.04) / (top - 0.04) + 0.006;
            m.frustum(Paint::Render, l.p(s, t, z0), l.p(s, t, z1), r(z0), r(z1), 10);
        }
    }
    // the bar from cone to cone, in red and white quarters
    for w in ss.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = 4;
        for k in 0..n {
            let (s0, s1) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32);
            let paint = if k % 2 == 0 { Paint::SignCoral } else { Paint::Render };
            l.bar(m, paint, (s0, c, h - 0.02), (s1, c, h - 0.02), 0.05);
        }
    }
}

/// A gate booth: a concrete plinth, low panels, glazing all round under a teal band, a broad flat roof with an air
/// conditioner on it, the door at one end and a serving sill at the side window.
fn gate_booth(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let (s0, s1, t0, t1) = (0.25, len - 0.25, 0.25, wid - 0.25);
    l.cuboid(m, Paint::Concrete, s0 - 0.1, t0 - 0.1, 0.0, s1 + 0.1, t1 + 0.1, 0.15);
    l.cuboid(m, Paint::Render, s0, t0, 0.15, s1, t1, 1.0);
    l.cuboid(m, Paint::Glass, s0 + 0.03, t0 + 0.03, 1.0, s1 - 0.03, t1 - 0.03, 2.3);
    for (s, t) in [(s0, t0), (s1 - 0.08, t0), (s0, t1 - 0.08), (s1 - 0.08, t1 - 0.08)] {
        l.cuboid(m, Paint::SteelDark, s, t, 1.0, s + 0.08, t + 0.08, 2.3);
    }
    for (a, b) in [(t0 + (t1 - t0) / 2.0 - 0.03, t0 + (t1 - t0) / 2.0 + 0.03)] {
        l.cuboid(m, Paint::SteelDark, s0 - 0.01, a, 1.0, s0 + 0.03, b, 2.3);
        l.cuboid(m, Paint::SteelDark, s1 - 0.03, a, 1.0, s1 + 0.01, b, 2.3);
    }
    l.cuboid(m, Paint::SignTeal, s0, t0, 2.3, s1, t1, 2.62);
    l.cuboid(m, Paint::Render, 0.0, 0.0, 2.62, len, wid, 2.78);
    l.cuboid(m, Paint::SteelDark, -0.02, -0.02, 2.78, len + 0.02, wid + 0.02, 2.82);
    // the door at the back end (s = 0): frame, panel, handle
    l.cuboid(m, Paint::Door, s0 - 0.02, t0 + 0.35, 0.15, s0, t1 - 0.35, 2.2);
    l.cuboid(m, Paint::SteelDark, s0 - 0.04, t1 - 0.5, 1.0, s0 - 0.02, t1 - 0.42, 1.1);
    // the serving sill under the side window, a sign on the band
    l.cuboid(m, Paint::Steel, s0 + 0.5, t0 - 0.3, 1.0, s1 - 0.5, t0, 1.05);
    l.cuboid(m, Paint::LineWhite, s0 + 0.4, t0 - 0.005, 2.38, s1 - 0.4, t0, 2.54);
    // the air conditioner on the roof, a lamp at the front corner
    l.cuboid(m, Paint::Render, 0.6, 0.6, 2.82, 1.5, 1.3, h - 0.03);
    m.prism(Paint::SteelDark, l.p(1.05, 0.95, h - 0.03), l.p(1.05, 0.95, h), 0.25, 12);
    l.cuboid(m, Paint::Lamp, len - 0.12, 0.05, 2.5, len - 0.04, 0.13, 2.62);
}

/// A boom barrier: the yellow drive cabinet, the striped arm across the lane and the post it rests on.
fn boom_barrier(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    l.cuboid(m, Paint::Concrete, 0.0, c - 0.35, 0.0, 0.7, c + 0.35, 0.1);
    l.cuboid(m, Paint::CraneYellow, 0.1, c - 0.25, 0.1, 0.6, c + 0.25, 1.05);
    l.cuboid(m, Paint::SteelDark, 0.08, c - 0.27, 1.05, 0.62, c + 0.27, 1.1);
    l.cuboid(m, Paint::SteelDark, 0.15, c - 0.255, 0.3, 0.55, c - 0.25, 0.85);
    l.drum(m, Paint::SteelDark, 0.45, 0.95, c + 0.25, c + 0.35, 0.12, 10);
    // the arm: red and white, a lamp at its tip
    let z = 0.95;
    let n = 8;
    for k in 0..n {
        let s0 = 0.5 + (len - 0.7) * k as f32 / n as f32;
        let s1 = 0.5 + (len - 0.7) * (k + 1) as f32 / n as f32;
        let paint = if k % 2 == 0 { Paint::SignCoral } else { Paint::Render };
        l.cuboid(m, paint, s0, c + 0.26, z - 0.05, s1, c + 0.34, z + 0.05);
    }
    l.cuboid(m, Paint::TailRed, len - 0.22, c + 0.24, z + 0.05, len - 0.16, c + 0.36, z + 0.1);
    // the rest post at its tip
    l.cuboid(m, Paint::CraneYellow, len - 0.2, c + 0.25, 0.0, len - 0.12, c + 0.35, z - 0.15);
    for t in [c + 0.22, c + 0.36] {
        l.cuboid(m, Paint::CraneYellow, len - 0.2, t - 0.02, z - 0.15, len - 0.12, t + 0.02, z - 0.02);
    }
}

/// A bus shelter: four posts, glass back and ends, a flat roof with a teal fascia, a perch bench and an advert panel.
fn bus_shelter(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let (tb, tf) = (wid - 0.15, 0.55);
    for s in [0.1, len - 0.18] {
        for t in [tf, tb - 0.08] {
            l.cuboid(m, Paint::SteelDark, s, t, 0.0, s + 0.08, t + 0.08, h - 0.2);
        }
    }
    // the glass back in three panels, the end panels
    for k in 0..3 {
        let s0 = 0.18 + (len - 0.36) * k as f32 / 3.0;
        let s1 = 0.18 + (len - 0.36) * (k + 1) as f32 / 3.0;
        l.cuboid(m, Paint::GlassClear, s0 + 0.02, tb - 0.05, 0.15, s1 - 0.02, tb - 0.03, h - 0.3);
        l.cuboid(m, Paint::SteelDark, s1 - 0.02, tb - 0.06, 0.1, s1 + 0.02, tb - 0.02, h - 0.25);
        l.cuboid(m, Paint::SteelDark, s0, tb - 0.06, 0.1, s1, tb - 0.02, 0.15);
    }
    l.cuboid(m, Paint::GlassClear, 0.12, tf + 0.1, 0.15, 0.16, tb - 0.1, h - 0.3);
    // the advert panel at the far end, lit from inside
    l.cuboid(m, Paint::SteelDark, len - 0.26, tf + 0.1, 0.1, len - 0.1, tb - 0.1, h - 0.3);
    l.cuboid(m, Paint::SignCoral, len - 0.27, tf + 0.2, 0.3, len - 0.26, tb - 0.2, h - 0.45);
    // the roof
    l.cuboid(m, Paint::Render, 0.0, 0.0, h - 0.2, len, wid, h - 0.08);
    l.cuboid(m, Paint::SignTeal, -0.02, -0.02, h - 0.08, len + 0.02, 0.1, h);
    l.cuboid(m, Paint::SteelDark, -0.01, 0.1, h - 0.08, len + 0.01, wid + 0.01, h - 0.04);
    // the perch bench on the back posts, a timetable on a post
    l.cuboid(m, Paint::Wood, 0.4, tb - 0.4, 0.55, len - 0.4, tb - 0.08, 0.6);
    for s in [0.6, len - 0.6] {
        l.cuboid(m, Paint::SteelDark, s - 0.03, tb - 0.38, 0.0, s + 0.03, tb - 0.08, 0.55);
    }
    l.cuboid(m, Paint::LineWhite, 0.1, tf - 0.04, 1.2, 0.18, tf, 1.7);
}

/// A street lamp: a concrete foot, the tapered pole with its service hatch, an arm out to the flat lantern.
fn street_lamp(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let s = 0.25;
    m.prism(Paint::Concrete, l.p(s, c, 0.0), l.p(s, c, 0.35), 0.22, 8);
    m.frustum(Paint::Steel, l.p(s, c, 0.35), l.p(s, c, h - 0.35), 0.1, 0.06, 10);
    l.cuboid(m, Paint::SteelDark, s - 0.02, c - 0.1, 0.8, s + 0.02, c - 0.098, 1.1);
    let arm0 = (s, c, h - 0.6);
    let elbow = (s + 0.5, c, h - 0.25);
    let tip = (len - 0.55, c, h - 0.2);
    l.bar(m, Paint::Steel, arm0, elbow, 0.08);
    l.bar(m, Paint::Steel, elbow, tip, 0.07);
    l.bar(m, Paint::Steel, (s, c, h - 0.95), (s + 0.9, c, h - 0.24), 0.04);
    l.cuboid(m, Paint::SteelDark, len - 0.7, c - 0.2, h - 0.3, len - 0.02, c + 0.2, h - 0.12);
    l.cuboid(m, Paint::SteelDark, len - 0.65, c - 0.15, h - 0.12, len - 0.1, c + 0.15, h - 0.05);
    l.cuboid(m, Paint::Lamp, len - 0.66, c - 0.16, h - 0.32, len - 0.06, c + 0.16, h - 0.3);
}

/// A traffic light: the pole, the head with its backboard and three lamps under visors, a push-button box.
fn traffic_light(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let (s, t) = (0.2, wid / 2.0);
    m.prism(Paint::SteelDark, l.p(s, t, 0.0), l.p(s, t, h - 0.3), 0.06, 8);
    // the head facing +s: backboard, housing, three lamps with visors
    let (z0, z1) = (h - 1.15, h - 0.05);
    l.cuboid(m, Paint::Render, s + 0.06, t - 0.24, z0 - 0.05, s + 0.09, t + 0.24, z1 + 0.05);
    l.cuboid(m, Paint::SteelDark, s + 0.09, t - 0.16, z0, s + 0.33, t + 0.16, z1);
    for (k, paint) in [Paint::TailRed, Paint::RackOrange, Paint::SignTeal].into_iter().enumerate() {
        let z = z1 - 0.18 - k as f32 * 0.35;
        m.prism(paint, l.p(s + 0.33, t, z), l.p(s + 0.35, t, z), 0.11, 12);
        l.cuboid(m, Paint::SteelDark, s + 0.33, t - 0.14, z + 0.12, len, t + 0.14, z + 0.15);
    }
    l.cuboid(m, Paint::CraneYellow, s - 0.08, t + 0.06, 1.0, s + 0.08, t + 0.2, 1.3);
    l.cuboid(m, Paint::SteelDark, s - 0.04, t + 0.2, 1.12, s + 0.04, t + 0.21, 1.2);
}

/// A park bench: two cast frames, slatted seat and back, armrests.
fn bench(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    for s in [0.12, len - 0.18] {
        l.bar(m, Paint::SteelDark, (s + 0.03, 0.05, 0.0), (s + 0.03, 0.1, 0.42), 0.06);
        l.bar(m, Paint::SteelDark, (s + 0.03, wid - 0.12, 0.0), (s + 0.03, wid - 0.1, 0.42), 0.06);
        l.bar(m, Paint::SteelDark, (s + 0.03, 0.05, 0.42), (s + 0.03, wid - 0.08, 0.42), 0.06);
        l.bar(m, Paint::SteelDark, (s + 0.03, wid - 0.1, 0.42), (s + 0.03, wid - 0.04, h - 0.02), 0.06);
        l.bar(m, Paint::SteelDark, (s + 0.03, 0.04, 0.62), (s + 0.03, wid - 0.1, 0.62), 0.05);
        l.bar(m, Paint::SteelDark, (s + 0.03, 0.06, 0.42), (s + 0.03, 0.04, 0.62), 0.05);
    }
    for k in 0..4 {
        let t = 0.08 + k as f32 * 0.12;
        l.cuboid(m, Paint::Wood, 0.04, t, 0.44, len - 0.04, t + 0.1, 0.48);
    }
    for k in 0..3 {
        let z = 0.55 + k as f32 * 0.1;
        let t = wid - 0.1 + (z - 0.42) / (h - 0.42) * 0.06 - 0.05;
        l.cuboid(m, Paint::Wood, 0.04, t, z, len - 0.04, t + 0.035, z + 0.08);
    }
}

/// A litter bin: the teal barrel on a foot, its steel rim and the domed lid with the slot.
fn litter_bin(m: &mut ArtMesh, l: &Local, h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    m.prism(Paint::SteelDark, c, c + Vec3::Z * 0.06, 0.2, 10);
    m.prism(Paint::SignTeal, c + Vec3::Z * 0.06, c + Vec3::Z * (h - 0.16), 0.26, 12);
    for z in [0.25, h - 0.4] {
        m.prism(Paint::Steel, c + Vec3::Z * z, c + Vec3::Z * (z + 0.04), 0.265, 12);
    }
    m.prism(Paint::Steel, c + Vec3::Z * (h - 0.16), c + Vec3::Z * (h - 0.12), 0.28, 12);
    m.frustum(Paint::SteelDark, c + Vec3::Z * (h - 0.12), c + Vec3::Z * h, 0.27, 0.12, 12);
    let d = l.s_dir();
    m.cuboid(Paint::Hazard, c + Vec3::Z * (h - 0.1) + d * 0.18 - l.t_dir() * 0.1, c + Vec3::Z * (h - 0.05) + d * 0.255 + l.t_dir() * 0.1);
}

/// A vending machine: the red cabinet, its glazed front with shelves of cans, the keypad and the delivery flap, a lit
/// header.
fn vending(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::SignCoral;
    // the cabinet built round the display's recess (front at s = len)
    let (r0, r1, z0, z1) = (0.06, 0.6, 0.55, h - 0.3);
    l.cuboid(m, body, 0.0, 0.0, 0.0, len - 0.25, wid, h);
    l.cuboid(m, body, len - 0.25, 0.0, 0.0, len, r0, h);
    l.cuboid(m, body, len - 0.25, r1, 0.0, len, wid, h);
    l.cuboid(m, body, len - 0.25, r0, 0.0, len, r1, z0);
    l.cuboid(m, body, len - 0.25, r0, z1, len, r1, h);
    // the shelves and what is on them
    for k in 0..5 {
        let z = z0 + 0.05 + k as f32 * 0.2;
        l.cuboid(m, Paint::Steel, len - 0.25, r0, z, len - 0.05, r1, z + 0.02);
        for j in 0..6 {
            let t = r0 + 0.03 + j as f32 * 0.085;
            let colour = Paint::Box(((k * 3 + j) % 8) as u8);
            m.prism(colour, l.p(len - 0.15, t + 0.035, z + 0.02), l.p(len - 0.15, t + 0.035, z + 0.15), 0.03, 8);
        }
    }
    l.cuboid(m, Paint::GlassClear, len - 0.03, r0, z0, len - 0.02, r1, z1);
    // the keypad column, the coin slot, the flap, the header sign
    l.cuboid(m, Paint::SteelDark, len, r1 + 0.04, 1.0, len + 0.01, wid - 0.05, 1.5);
    for i in 0..3 {
        for j in 0..4 {
            let (t, z) = (r1 + 0.07 + i as f32 * 0.035, 1.1 + j as f32 * 0.08);
            l.cuboid(m, Paint::Steel, len + 0.01, t, z, len + 0.02, t + 0.022, z + 0.05);
        }
    }
    l.cuboid(m, Paint::SteelDark, len, r0 + 0.08, 0.15, len + 0.01, r1 - 0.08, 0.42);
    l.cuboid(m, Paint::Lamp, len, r0, h - 0.25, len + 0.01, wid - 0.06, h - 0.08);
}

/// A charging post: the plinth, the white post with teal sides, a screen, the cable coiled on its hook, a lamp ring.
fn ev_charger(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    l.cuboid(m, Paint::Concrete, 0.0, 0.0, 0.0, len, wid, 0.08);
    let (s0, s1) = (0.15, 0.45);
    l.cuboid(m, Paint::Render, s0, c - 0.12, 0.08, s1, c + 0.12, h - 0.1);
    for (t0, t1) in [(c - 0.13, c - 0.12), (c + 0.12, c + 0.13)] {
        l.cuboid(m, Paint::SignTeal, s0 + 0.05, t0, 0.2, s1 - 0.05, t1, h - 0.2);
    }
    l.cuboid(m, Paint::SignTeal, s0 - 0.01, c - 0.13, h - 0.1, s1 + 0.01, c + 0.13, h);
    l.cuboid(m, Paint::Glass, s1, c - 0.08, h - 0.5, s1 + 0.01, c + 0.08, h - 0.3);
    l.cuboid(m, Paint::SteelDark, s1, c - 0.05, 0.9, len - 0.04, c + 0.05, 1.0);
    torus(m, Paint::Rubber, l.p(len - 0.08, c, 0.72), l.t_dir(), Vec3::Z, 0.16, 0.035, 10);
    l.cuboid(m, Paint::SteelDark, s1, c - 0.04, 1.02, len - 0.02, c + 0.04, 1.12);
}

/// A concrete planter with a shrub in it.
fn planter(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    l.cuboid(m, Paint::Concrete, 0.0, 0.0, 0.0, len, wid, 0.5);
    l.cuboid(m, Paint::QuayCap, -0.03, -0.03, 0.5, len + 0.03, wid + 0.03, 0.58);
    l.cuboid(m, Paint::Trunk, 0.08, 0.08, 0.58, len - 0.08, wid - 0.08, 0.6);
    for (k, (s, t, r, z, paint)) in [
        (0.6, 0.5, 0.45, 1.0, Paint::LeafDark),
        (1.35, 0.48, 0.5, 1.05, Paint::Leaf),
        (1.0, 0.55, 0.42, 1.25, Paint::LeafLight),
    ]
    .into_iter()
    .enumerate()
    {
        let top = (h - z).min(r);
        blob(m, paint, l.p(s, t, z), Vec3::new(r, r * 0.9, top), 9, 5, 0.12, 60 + k as u32);
    }
}

// ---------------------------------------------------------------------------------------------- industrial

/// One pallet with its bottom at `z`: bottom boards, three rows of blocks, the top deck boards.
pub fn pallet(m: &mut ArtMesh, l: &Local, s0: f32, t0: f32, z: f32, wood: Paint) {
    let (len, wid) = (1.2, 1.0);
    let dark = Paint::WoodDark;
    for t in [0.0, wid / 2.0 - 0.07, wid - 0.14] {
        l.cuboid(m, wood, s0, t0 + t, z, s0 + len, t0 + t + 0.14, z + 0.022);
        for s in [0.0, len / 2.0 - 0.07, len - 0.14] {
            l.cuboid(m, dark, s0 + s, t0 + t + 0.01, z + 0.022, s0 + s + 0.14, t0 + t + 0.13, z + 0.12);
        }
    }
    for k in 0..7 {
        let s = k as f32 * (len - 0.12) / 6.0;
        l.cuboid(m, wood, s0 + s, t0, z + 0.12, s0 + s + 0.12, t0 + wid, z + 0.144);
    }
}

/// A stack of eight empty pallets, a little out of line.
fn pallets(m: &mut ArtMesh, l: &Local, _h: f32) {
    for k in 0..8 {
        let (ds, dt) = (hash01(k as f32, 2.0, 11) * 0.05, hash01(k as f32, 3.0, 11) * 0.05);
        let wood = if hash01(k as f32, 4.0, 11) < 0.3 { Paint::Bark } else { Paint::Wood };
        pallet(m, l, ds, dt, k as f32 * 0.144, wood);
    }
}

/// A wooden crate in the box `s0..s1`, `t0..t1`, `z0..z1`: planked sides, darker battens round its edges, a
/// diagonal brace on the long faces and a stencilled plate.
pub fn crate_box(m: &mut ArtMesh, l: &Local, s0: f32, t0: f32, z0: f32, s1: f32, t1: f32, z1: f32) {
    let d = 0.015;
    let dark = Paint::WoodDark;
    l.cuboid(m, Paint::Wood, s0, t0, z0, s1, t1, z1);
    for (a, b) in [(z0 + 0.01, z0 + 0.08), (z1 - 0.08, z1 - 0.005)] {
        l.cuboid(m, dark, s0 - d, t0 - d, a, s1 + d, t1 + d, b);
    }
    for (s, t) in [(s0, t0), (s1 - 0.07, t0), (s0, t1 - 0.07), (s1 - 0.07, t1 - 0.07)] {
        l.cuboid(m, dark, s - d, t - d, z0 + 0.08, s + 0.07 + d, t + 0.07 + d, z1 - 0.08);
    }
    for t in [t0 - d * 0.7, t1 + d * 0.7] {
        l.bar(m, dark, (s0 + 0.1, t, z0 + 0.12), (s1 - 0.1, t, z1 - 0.12), 0.06);
    }
    // plank seams on the long faces
    let n = ((z1 - z0) / 0.2).floor() as usize;
    for k in 1..n {
        let z = z0 + (z1 - z0) * k as f32 / n as f32;
        for (a, b) in [(t0 - 0.004, t0), (t1, t1 + 0.004)] {
            l.cuboid(m, dark, s0 + 0.08, a, z - 0.008, s1 - 0.08, b, z + 0.008);
        }
    }
    let (sm, zm) = ((s0 + s1) / 2.0, (z0 + z1) / 2.0);
    l.cuboid(m, Paint::SignTeal, s1 + d, (t0 + t1) / 2.0 - 0.15, zm - 0.08, s1 + d + 0.005, (t0 + t1) / 2.0 + 0.15, zm + 0.08);
    let _ = sm;
}

/// Three crates: two side by side, one on the big one.
fn crates(m: &mut ArtMesh, l: &Local, _h: f32) {
    crate_box(m, l, 0.05, 0.05, 0.0, 1.25, 1.05, 1.0);
    crate_box(m, l, 1.33, 0.15, 0.0, 2.15, 0.95, 0.8);
    crate_box(m, l, 0.2, 0.2, 1.0, 1.05, 0.95, 1.6);
}

/// Four drums on a pallet: rolling hoops, the lid's rim and bungs.
fn drums(m: &mut ArtMesh, l: &Local, h: f32) {
    pallet(m, l, 0.0, 0.1, 0.0, Paint::Wood);
    let z0 = 0.144;
    for (k, (s, t)) in [(0.3, 0.3), (0.9, 0.3), (0.3, 0.9), (0.9, 0.9)].into_iter().enumerate() {
        let paint = [Paint::Box(1), Paint::Box(0), Paint::SignTeal, Paint::Box(1)][k];
        let c = l.p(s, t, z0);
        let top = h - 0.02;
        m.prism(paint, c, c.with_z(top), 0.28, 14);
        for z in [z0 + 0.28, z0 + 0.58] {
            m.prism(paint, c.with_z(z), c.with_z(z + 0.03), 0.29, 14);
        }
        m.prism(Paint::Steel, c.with_z(top), c.with_z(top + 0.02), 0.285, 14);
        m.prism(paint, c.with_z(top - 0.005), c.with_z(top + 0.015), 0.25, 14);
        for (ds, dt) in [(0.12, 0.08), (-0.1, -0.1)] {
            let b = l.p(s + ds, t + dt, top + 0.015);
            m.prism(Paint::SteelDark, b, b + Vec3::Z * 0.02, 0.03, 6);
        }
    }
}

/// An intermediate bulk container: a steel pallet, the white tank, its cage of tubes, the filler cap and the valve.
fn ibc(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    l.cuboid(m, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.04);
    for s in [0.0, len / 2.0 - 0.07, len - 0.14] {
        l.cuboid(m, Paint::SteelDark, s, 0.0, 0.04, s + 0.14, wid, 0.13);
    }
    l.cuboid(m, Paint::SteelDark, 0.0, 0.0, 0.13, len, wid, 0.16);
    l.cuboid(m, Paint::Render, 0.05, 0.05, 0.16, len - 0.05, wid - 0.05, h - 0.1);
    // the cage
    let tube = Paint::Steel;
    for k in 0..=5 {
        let s = 0.02 + (len - 0.04) * k as f32 / 5.0;
        for t in [0.02, wid - 0.02] {
            l.bar(m, tube, (s, t, 0.16), (s, t, h - 0.02), 0.03);
        }
    }
    for k in 1..4 {
        let t = 0.02 + (wid - 0.04) * k as f32 / 4.0;
        for s in [0.02, len - 0.02] {
            l.bar(m, tube, (s, t, 0.16), (s, t, h - 0.02), 0.03);
        }
    }
    for z in [0.55, h - 0.02] {
        for (a, b) in [((0.0, 0.02), (len, 0.02)), ((0.0, wid - 0.02), (len, wid - 0.02)), ((0.02, 0.0), (0.02, wid)), ((len - 0.02, 0.0), (len - 0.02, wid))] {
            l.bar(m, tube, (a.0, a.1, z), (b.0, b.1, z), 0.035);
        }
    }
    m.prism(Paint::SignTeal, l.p(len / 2.0, wid / 2.0, h - 0.1), l.p(len / 2.0, wid / 2.0, h - 0.02), 0.11, 10);
    m.prism(Paint::SteelDark, l.p(len - 0.02, wid / 2.0, 0.26), l.p(len + 0.08, wid / 2.0, 0.26), 0.06, 8);
    l.cuboid(m, Paint::RackOrange, len + 0.03, wid / 2.0 - 0.02, 0.3, len + 0.06, wid / 2.0 + 0.02, 0.42);
}

/// A cable reel standing on its flanges: plank flanges, the core and the cable wound on it, the axle hole.
fn cable_reel(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let (c, zc, r) = (wid / 2.0, h / 2.0, h / 2.0 - 0.01);
    let at = |s: f32| l.p(s, c, zc);
    for (s0, s1) in [(0.0, 0.07), (len - 0.07, len)] {
        m.prism(Paint::Wood, at(s0), at(s1), r, 16);
        let out = if s0 < 0.01 { s0 - 0.005 } else { s1 + 0.005 };
        let inn = if s0 < 0.01 { s0 } else { s1 };
        // the planks' joints and the bolts round the hub
        for k in 0..4 {
            let dt = -r * 0.72 + k as f32 * r * 0.48;
            l.cuboid(m, Paint::WoodDark, out.min(inn), c + dt - 0.01, zc - r * 0.65, out.max(inn), c + dt + 0.01, zc + r * 0.65);
        }
        m.prism(Paint::SteelDark, at(out.min(inn)), at(out.max(inn)), 0.12, 8);
    }
    m.prism(Paint::Wood, at(0.07), at(len - 0.07), 0.38, 12);
    m.prism(Paint::Rubber, at(0.07), at(len - 0.07), r - 0.14, 16);
    // the loose end of the cable down to the ground
    l.bar(m, Paint::Rubber, (len * 0.6, c + 0.5, zc + 0.45), (len * 0.6, wid - 0.05, 0.05), 0.06);
}

/// A gas cylinder cage: a steel frame with mesh sides and a sloped roof, cylinders in two rows inside, a chain across.
fn gas_cage(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    l.cuboid(m, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.06);
    for (s, t) in [(0.0, 0.0), (len - 0.06, 0.0), (0.0, wid - 0.06), (len - 0.06, wid - 0.06)] {
        l.cuboid(m, Paint::SteelDark, s, t, 0.06, s + 0.06, t + 0.06, h - 0.2);
    }
    m.wedge(Paint::Steel, l.p(-0.03, -0.03, h - 0.2), l.p(len + 0.03, wid + 0.03, h), Vec3::Y);
    // mesh on the back and the ends; the front is a gate of bars
    for k in 1..16 {
        let s = len * k as f32 / 16.0;
        l.bar(m, Paint::Steel, (s, wid - 0.03, 0.06), (s, wid - 0.03, h - 0.2), 0.018);
    }
    for k in 1..7 {
        let t = wid * k as f32 / 7.0;
        for s in [0.03, len - 0.03] {
            l.bar(m, Paint::Steel, (s, t, 0.06), (s, t, h - 0.2), 0.018);
        }
    }
    for k in 1..6 {
        let s = len * k as f32 / 6.0;
        l.bar(m, Paint::SteelDark, (s, 0.03, 0.06), (s, 0.03, h - 0.2), 0.03);
    }
    for z in [0.7, h - 0.22] {
        l.bar(m, Paint::SteelDark, (0.0, 0.03, z), (len, 0.03, z), 0.04);
    }
    let colours = [Paint::Box(5), Paint::Render, Paint::Box(1), Paint::Box(5), Paint::SignCoral];
    for row in 0..2 {
        for k in 0..5 {
            let (s, t) = (0.2 + k as f32 * 0.29, 0.25 + row as f32 * 0.38);
            let paint = colours[(k + row * 2) % 5];
            let c = l.p(s, t, 0.06);
            m.prism(paint, c, c.with_z(1.3), 0.11, 10);
            m.frustum(paint, c.with_z(1.3), c.with_z(1.42), 0.11, 0.05, 10);
            m.prism(Paint::SteelDark, c.with_z(1.42), c.with_z(1.52), 0.035, 6);
        }
    }
    l.bar(m, Paint::CraneYellow, (0.03, 0.03, 1.0), (len - 0.03, 0.08, 0.95), 0.03);
}

/// A roll-off skip: sloped ends, ribbed sides, a top rail, runners under it, lifting lugs, rubble heaped in it.
fn skip(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Box(6);
    let rim = h - 0.2;
    let prof = [(0.45, 0.12), (len - 0.45, 0.12), (len, rim), (0.0, rim)];
    m.extrude(body, &prof, false, 0.0, 0.0, wid);
    for (t0, t1) in [(0.0, 0.07), (wid - 0.07, wid)] {
        l.cuboid(m, body, 0.0, t0, rim, len, t1, h - 0.05);
    }
    for (s0, s1) in [(0.0, 0.07), (len - 0.07, len)] {
        l.cuboid(m, body, s0, 0.07, rim, s1, wid - 0.07, h - 0.05);
    }
    l.cuboid(m, Paint::SteelDark, -0.03, -0.03, h - 0.09, len + 0.03, wid + 0.03, h);
    for s in [1.0, 2.0, 3.0] {
        for (t0, t1) in [(-0.04, 0.0), (wid, wid + 0.04)] {
            l.cuboid(m, Paint::BoxFrame(6), s - 0.05, t0, 0.2, s + 0.05, t1, h - 0.1);
        }
    }
    for t in [0.35, wid - 0.5] {
        l.cuboid(m, Paint::SteelDark, 0.5, t, 0.0, len - 0.5, t + 0.15, 0.12);
    }
    for s in [0.25, len - 0.25] {
        l.drum(m, Paint::SteelDark, s, h - 0.45, -0.1, 0.0, 0.07, 8);
        l.drum(m, Paint::SteelDark, s, h - 0.45, wid, wid + 0.1, 0.07, 8);
    }
    // the rubble
    l.cuboid(m, Paint::Concrete, 0.07, 0.07, rim - 0.05, len - 0.07, wid - 0.07, rim + 0.03);
    for (k, (s, t, r, paint)) in [(1.0, 0.7, 0.55, Paint::Concrete), (2.2, 1.2, 0.6, Paint::Rock), (3.1, 0.8, 0.45, Paint::Plinth)].into_iter().enumerate() {
        blob(m, paint, l.p(s, t, rim), Vec3::new(r, r * 0.8, 0.22), 7, 4, 0.2, 80 + k as u32);
    }
    l.bar(m, Paint::Wood, (0.6, 0.4, rim + 0.05), (2.4, 1.5, rim + 0.18), 0.08);
    l.bar(m, Paint::Bark, (2.8, 0.3, rim + 0.1), (3.7, 1.4, rim + 0.02), 0.07);
}

/// Three wheelie bins in a row: tapered bodies, overhanging lids hinged at the back, wheels and handles.
fn wheelie_bins(m: &mut ArtMesh, l: &Local, h: f32) {
    let wid = l.wid;
    for (k, paint) in [Paint::Box(5), Paint::Box(1), Paint::Roof].into_iter().enumerate() {
        let s0 = 0.05 + k as f32 * 0.76;
        let (s1, t0, t1) = (s0 + 0.62, 0.02, wid - 0.1);
        let lid = h - 0.12;
        m.hexa(
            paint,
            [
                l.p(s0 + 0.04, t0 + 0.05, 0.08),
                l.p(s1 - 0.04, t0 + 0.05, 0.08),
                l.p(s1 - 0.04, t1 - 0.03, 0.08),
                l.p(s0 + 0.04, t1 - 0.03, 0.08),
                l.p(s0, t0, lid),
                l.p(s1, t0, lid),
                l.p(s1, t1, lid),
                l.p(s0, t1, lid),
            ],
        );
        l.cuboid(m, paint, s0 - 0.02, t0 - 0.04, lid, s1 + 0.02, t1 + 0.03, lid + 0.06);
        l.cuboid(m, Paint::SteelDark, s0 + 0.05, t1, lid - 0.04, s1 - 0.05, wid - 0.02, lid + 0.02);
        l.bar(m, Paint::SteelDark, (s0 + 0.05, wid - 0.04, lid - 0.1), (s1 - 0.05, wid - 0.04, lid - 0.1), 0.035);
        for s in [s0 + 0.08, s1 - 0.13] {
            m.prism(Paint::Rubber, l.p(s, t1 - 0.05, 0.11), l.p(s + 0.05, t1 - 0.05, 0.11), 0.11, 10);
        }
        l.cuboid(m, Paint::LineWhite, (s0 + s1) / 2.0 - 0.1, t0 - 0.005, lid - 0.3, (s0 + s1) / 2.0 + 0.1, t0 + 0.01, lid - 0.15);
    }
}

/// A substation kiosk: a plinth, the green housing with double doors and louvres, a hipped roof, the warning sign.
fn substation(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Box(5);
    l.cuboid(m, Paint::Concrete, 0.0, 0.0, 0.0, len, wid, 0.2);
    let (s0, s1, t0, t1) = (0.1, len - 0.1, 0.1, wid - 0.1);
    l.cuboid(m, body, s0, t0, 0.2, s1, t1, h - 0.3);
    // the roof: a lid with a ridge along its length
    l.cuboid(m, Paint::BoxFrame(5), s0 - 0.08, t0 - 0.08, h - 0.3, s1 + 0.08, t1 + 0.08, h - 0.22);
    let c = wid / 2.0;
    m.wedge(body, l.p(s0 - 0.08, t0 - 0.08, h - 0.22), l.p(s1 + 0.08, c, h), Vec3::Y);
    m.wedge(body, l.p(s0 - 0.08, c, h - 0.22), l.p(s1 + 0.08, t1 + 0.08, h), Vec3::NEG_Y);
    // three door leaves on the front (t = t0), louvres in each, handles, the sign on the middle one
    let n = 3;
    for k in 0..n {
        let a = s0 + 0.08 + (s1 - s0 - 0.16) * k as f32 / n as f32;
        let b = s0 + 0.08 + (s1 - s0 - 0.16) * (k + 1) as f32 / n as f32;
        l.cuboid(m, Paint::BoxFrame(5), a + 0.02, t0 - 0.02, 0.3, b - 0.02, t0, h - 0.45);
        for z in [0.45, 0.6, 0.75, h - 0.85, h - 0.7] {
            l.cuboid(m, Paint::BoxGroove(5), a + 0.12, t0 - 0.035, z, b - 0.12, t0 - 0.02, z + 0.06);
        }
        l.cuboid(m, Paint::SteelDark, b - 0.12, t0 - 0.05, 1.1, b - 0.08, t0 - 0.02, 1.3);
    }
    let sm = (s0 + s1) / 2.0;
    l.cuboid(m, Paint::LineYellow, sm - 0.15, t0 - 0.045, 1.25, sm + 0.15, t0 - 0.035, 1.5);
    l.cuboid(m, Paint::Hazard, sm - 0.02, t0 - 0.05, 1.3, sm + 0.02, t0 - 0.045, 1.45);
    for s in [s0 - 0.02, s1] {
        for z in [0.8, 1.0, 1.2] {
            l.cuboid(m, Paint::BoxGroove(5), s, c - 0.3, z, s + 0.02, c + 0.3, z + 0.08);
        }
    }
}

/// A generator set: a skid, the canopy with doors and louvres along its sides, the radiator grille at one end, the
/// silencer and stack on the roof, a control window.
fn genset(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Box(6);
    l.cuboid(m, Paint::SteelDark, 0.0, 0.05, 0.0, len, wid - 0.05, 0.15);
    for s in [0.3, len - 0.5] {
        l.cuboid(m, Paint::Hazard, s, 0.04, 0.03, s + 0.2, 0.05, 0.12);
    }
    let top = h - 0.3;
    l.cuboid(m, body, 0.05, 0.05, 0.15, len - 0.05, wid - 0.05, top);
    l.cuboid(m, Paint::BoxFrame(6), 0.0, 0.0, top, len, wid, top + 0.06);
    // doors along both sides: outlines, handles, louvres
    for (t0, t1) in [(0.035, 0.05), (wid - 0.05, wid - 0.035)] {
        for k in 0..3 {
            let a = 0.25 + k as f32 * 0.95;
            l.cuboid(m, Paint::BoxFrame(6), a, t0, 0.25, a + 0.02, t1, top - 0.1);
            l.cuboid(m, Paint::BoxFrame(6), a + 0.88, t0, 0.25, a + 0.9, t1, top - 0.1);
            l.cuboid(m, Paint::SteelDark, a + 0.7, t0 - 0.02, 0.9, a + 0.74, t1 + 0.02, 1.05);
            for z in [0.35, 0.47, 0.59] {
                l.cuboid(m, Paint::BoxGroove(6), a + 0.15, t0 - 0.01, z, a + 0.75, t1 + 0.01, z + 0.06);
            }
        }
    }
    l.cuboid(m, Paint::Glass, 0.4, 0.03, top - 0.55, 0.85, 0.05, top - 0.25);
    // the radiator end: a grille of slats
    for k in 0..9 {
        let z = 0.3 + k as f32 * 0.13;
        l.cuboid(m, Paint::SteelDark, len - 0.06, 0.15, z, len - 0.03, wid - 0.15, z + 0.07);
    }
    // the silencer along the roof, the stack, lifting eyes
    m.prism(Paint::Steel, l.p(0.6, wid / 2.0, top + 0.22), l.p(2.0, wid / 2.0, top + 0.22), 0.16, 10);
    for s in [0.8, 1.8] {
        l.cuboid(m, Paint::SteelDark, s, wid / 2.0 - 0.12, top + 0.06, s + 0.08, wid / 2.0 + 0.12, top + 0.1);
    }
    m.prism(Paint::SteelDark, l.p(2.0, wid / 2.0, top + 0.22), l.p(2.15, wid / 2.0, top + 0.22), 0.07, 8);
    m.prism(Paint::SteelDark, l.p(2.2, wid / 2.0, top + 0.06), l.p(2.2, wid / 2.0, h), 0.07, 8);
    for (s, t) in [(0.15, 0.15), (len - 0.25, wid - 0.25)] {
        torus(m, Paint::SteelDark, l.p(s, t, top + 0.13), l.s_dir(), Vec3::Z, 0.06, 0.025, 8);
    }
}

/// A site cabin on skids: white walls in a blue frame, windows with grilles, the door with steps and handrails up to it,
/// an air conditioner on the side and gutters.
fn site_cabin(m: &mut ArtMesh, l: &Local, h: f32) {
    let len = l.len;
    let (t0, t1) = (0.0, 2.4);
    let frame = Paint::Box(1);
    for s in [0.4, len - 0.6] {
        l.cuboid(m, Paint::SteelDark, s, t0 + 0.1, 0.0, s + 0.2, t1 - 0.1, 0.2);
    }
    l.cuboid(m, Paint::Render, 0.05, t0 + 0.05, 0.35, len - 0.05, t1 - 0.05, h - 0.15);
    for (s, t) in [(0.0, t0), (len - 0.1, t0), (0.0, t1 - 0.1), (len - 0.1, t1 - 0.1)] {
        l.cuboid(m, frame, s, t, 0.2, s + 0.1, t + 0.1, h - 0.1);
    }
    l.cuboid(m, frame, 0.0, t0, 0.2, len, t1, 0.35);
    l.cuboid(m, frame, -0.03, t0 - 0.03, h - 0.15, len + 0.03, t1 + 0.03, h);
    l.cuboid(m, Paint::SteelDark, -0.06, t0 - 0.08, h - 0.1, len + 0.06, t0 - 0.03, h - 0.02);
    // windows on the front (t1) and back, with grilles
    // (frame, glass, grille) spans across the wall, front then back
    for (fr, gl, gr) in [((t1 - 0.08, t1 - 0.03), (t1 - 0.07, t1 - 0.028), (t1 - 0.05, t1)), ((t0 + 0.03, t0 + 0.08), (t0 + 0.028, t0 + 0.07), (t0, t0 + 0.05))] {
        for s in [0.8, 2.4] {
            l.cuboid(m, Paint::WindowFrame, s - 0.06, fr.0, 1.0, s + 1.06, fr.1, 2.06);
            l.cuboid(m, Paint::Glass, s, gl.0, 1.06, s + 1.0, gl.1, 2.0);
            for k in 0..6 {
                let ss = s + 0.08 + k as f32 * 0.17;
                l.cuboid(m, Paint::SteelDark, ss, gr.0, 1.0, ss + 0.025, gr.1, 2.06);
            }
        }
    }
    // the door, its landing and steps, handrails
    let (d0, d1) = (len - 1.6, len - 0.7);
    l.cuboid(m, Paint::Door, d0, t1 - 0.05, 0.35, d1, t1 - 0.03, 2.4);
    l.cuboid(m, Paint::SteelDark, d1 - 0.15, t1 - 0.03, 1.2, d1 - 0.1, t1 + 0.03, 1.3);
    l.cuboid(m, Paint::SteelDark, d0 - 0.3, t1, 0.0, d1 + 0.3, t1 + 0.9, 0.3);
    l.cuboid(m, Paint::Steel, d0 - 0.3, t1, 0.3, d1 + 0.3, t1 + 0.9, 0.34);
    for (k, s) in [(0, d0 - 0.65), (1, d0 - 1.0)] {
        let z = 0.22 - k as f32 * 0.11;
        l.cuboid(m, Paint::Steel, s, t1 + 0.1, z - 0.04, s + 0.35, t1 + 0.85, z);
    }
    for t in [t1 + 0.1, t1 + 0.85] {
        l.bar(m, Paint::CraneYellow, (d0 - 1.0, t, 0.9), (d0 - 0.3, t, 1.24), 0.04);
        l.bar(m, Paint::CraneYellow, (d0 - 0.3, t, 1.24), (d1 + 0.3, t, 1.24), 0.04);
        for s in [d0 - 1.0, d0 - 0.3, d1 + 0.3] {
            let z0 = if s < d0 - 0.5 { 0.0 } else { 0.34 };
            l.bar(m, Paint::CraneYellow, (s, t, z0), (s, t, if s < d0 - 0.5 { 0.9 } else { 1.24 }), 0.04);
        }
    }
    // the air conditioner on the end wall, a lamp over the door
    l.cuboid(m, Paint::Render, 0.15, t1 - 0.05, 1.6, 0.7, t1 + 0.3, 2.2);
    m.prism(Paint::SteelDark, l.p(0.42, t1 + 0.3, 1.9), l.p(0.42, t1 + 0.32, 1.9), 0.22, 12);
    l.cuboid(m, Paint::Lamp, (d0 + d1) / 2.0 - 0.12, t1 - 0.05, 2.5, (d0 + d1) / 2.0 + 0.12, t1 + 0.08, 2.6);
}

/// A towed compressor: the yellow canopy on a single axle, the drawbar and its jockey wheel, outlets at the back.
fn compressor(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    axle(m, l, 1.2, 0.33, 0.2);
    l.cuboid(m, Paint::SteelDark, 0.2, 0.28, 0.35, 2.3, wid - 0.28, 0.48);
    for (t0, t1) in [(0.0, 0.26), (wid - 0.26, wid)] {
        l.cuboid(m, Paint::SteelDark, 0.75, t0, 0.72, 1.65, t1, 0.77);
    }
    let body = Paint::CraneYellow;
    let (b0, b1) = (0.25, wid - 0.25);
    l.cuboid(m, body, 0.15, b0, 0.48, 2.35, b1, h - 0.2);
    m.wedge(body, l.p(0.15, b0, h - 0.2), l.p(2.35, c, h), Vec3::Y);
    m.wedge(body, l.p(0.15, c, h - 0.2), l.p(2.35, b1, h), Vec3::NEG_Y);
    for (t0, t1) in [(b0 - 0.015, b0), (b1, b1 + 0.015)] {
        for k in 0..6 {
            let z = 0.62 + k as f32 * 0.09;
            l.cuboid(m, Paint::SteelDark, 1.3, t0, z, 2.1, t1, z + 0.045);
        }
        l.cuboid(m, Paint::Hazard, 0.3, t0, h - 0.4, 1.1, t1, h - 0.3);
    }
    for t in [c - 0.25, c, c + 0.25] {
        m.prism(Paint::SteelDark, l.p(0.15, t, 0.8), l.p(0.05, t, 0.8), 0.04, 6);
        m.prism(Paint::RackOrange, l.p(0.05, t, 0.8), l.p(0.0, t, 0.8), 0.05, 6);
    }
    l.bar(m, Paint::SteelDark, (2.35, b0 + 0.1, 0.45), (len - 0.1, c, 0.45), 0.08);
    l.bar(m, Paint::SteelDark, (2.35, b1 - 0.1, 0.45), (len - 0.1, c, 0.45), 0.08);
    m.prism(Paint::SteelDark, l.p(len - 0.08, c, 0.38), l.p(len - 0.08, c, 0.52), 0.07, 8);
    m.prism(Paint::SteelDark, l.p(len - 0.5, c, 0.1), l.p(len - 0.5, c, 0.6), 0.035, 6);
    l.drum(m, Paint::Rubber, len - 0.5, 0.1, c - 0.04, c + 0.04, 0.1, 8);
}

/// Steel pipes stacked on three timbers, chocked at the sides: four below, three in the gaps above.
fn pipes(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    for s in [0.5, len / 2.0 - 0.08, len - 0.66] {
        l.cuboid(m, Paint::Wood, s, 0.0, 0.0, s + 0.16, wid, 0.15);
    }
    let r = 0.2;
    let rows: [(f32, &[f32]); 2] = [(0.15 + r, &[0.3, 0.7, 1.1, 1.5]), (0.15 + r + 0.346, &[0.5, 0.9, 1.3])];
    for (z, ts) in rows {
        for (k, &t) in ts.iter().enumerate() {
            let paint = if (k + (z > 0.5) as usize) % 3 == 1 { Paint::Box(0) } else { Paint::Steel };
            let off = hash01(t, z, 21) * 0.2;
            m.prism(paint, l.p(0.02 + off, t, z), l.p(len - 0.22 + off, t, z), r, 12);
            for s in [0.015 + off, len - 0.22 + off] {
                m.prism(Paint::Hazard, l.p(s, t, z), l.p(s + 0.01, t, z), r * 0.8, 12);
            }
        }
    }
    for s in [0.5, len / 2.0 - 0.08, len - 0.66] {
        m.wedge(Paint::WoodDark, l.p(s, 0.0, 0.15), l.p(s + 0.16, 0.12, 0.3), Vec3::NEG_Y);
        m.wedge(Paint::WoodDark, l.p(s, wid - 0.12, 0.15), l.p(s + 0.16, wid, 0.3), Vec3::Y);
    }
}

/// A rooftop air handler on its rails: the casing with access panels and coil louvres, two fans in guards on top, a
/// duct stub at one end.
fn hvac(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    for t in [0.15, wid - 0.3] {
        l.cuboid(m, Paint::SteelDark, 0.0, t, 0.0, len, t + 0.15, 0.15);
    }
    let top = h - 0.25;
    l.cuboid(m, Paint::Render, 0.05, 0.05, 0.15, len - 0.25, wid - 0.05, top);
    l.cuboid(m, Paint::SteelDark, len - 0.25, 0.3, 0.4, len, wid - 0.3, 0.95);
    for (t0, t1) in [(0.035, 0.05), (wid - 0.05, wid - 0.035)] {
        for s in [0.15, 0.95] {
            l.cuboid(m, Paint::Trim, s, t0, 0.25, s + 0.7, t1, top - 0.1);
        }
        for k in 0..8 {
            let s = 0.2 + k as f32 * 0.07;
            l.cuboid(m, Paint::SteelDark, s, t0 - 0.01, 0.35, s + 0.03, t1 + 0.01, top - 0.2);
        }
    }
    for s in [0.55, 1.45] {
        let c = l.p(s, wid / 2.0, top);
        m.prism(Paint::SteelDark, c, c + Vec3::Z * 0.18, 0.42, 14);
        m.prism(Paint::Steel, c + Vec3::Z * 0.18, c + Vec3::Z * 0.2, 0.43, 14);
        for k in 0..4 {
            let ang = k as f32 * std::f32::consts::FRAC_PI_4;
            let d = l.s_dir() * ang.cos() + l.t_dir() * ang.sin();
            m.bar(Paint::Steel, c + Vec3::Z * 0.21 - d * 0.42, c + Vec3::Z * 0.21 + d * 0.42, 0.02);
        }
        m.prism(Paint::SteelDark, c + Vec3::Z * 0.2, c + Vec3::Z * 0.24, 0.08, 8);
    }
}

/// A portable toilet: the blue cabin, its translucent white roof, the door with vents and the latch, the vent pipe.
fn toilet(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let body = Paint::Box(1);
    l.cuboid(m, Paint::SteelDark, 0.0, 0.0, 0.0, len, wid, 0.1);
    l.cuboid(m, body, 0.03, 0.03, 0.1, len - 0.03, wid - 0.03, h - 0.22);
    for (s, t) in [(0.0, 0.0), (len - 0.08, 0.0), (0.0, wid - 0.08), (len - 0.08, wid - 0.08)] {
        l.cuboid(m, Paint::BoxFrame(1), s, t, 0.1, s + 0.08, t + 0.08, h - 0.22);
    }
    l.cuboid(m, Paint::Render, -0.02, -0.02, h - 0.22, len + 0.02, wid + 0.02, h - 0.12);
    m.wedge(Paint::Render, l.p(0.0, 0.0, h - 0.12), l.p(len, wid, h), Vec3::X);
    // the door on the front (s = len)
    l.cuboid(m, Paint::BoxFrame(1), len - 0.03, 0.12, 0.15, len - 0.01, wid - 0.12, h - 0.3);
    for k in 0..5 {
        let z = h - 0.65 + k as f32 * 0.06;
        l.cuboid(m, Paint::BoxGroove(1), len - 0.01, 0.25, z, len, wid - 0.25, z + 0.03);
    }
    l.cuboid(m, Paint::SteelDark, len - 0.01, wid - 0.28, 1.0, len + 0.02, wid - 0.2, 1.15);
    l.cuboid(m, Paint::SignTeal, len - 0.01, wid - 0.28, 1.2, len + 0.01, wid - 0.2, 1.25);
    m.prism(Paint::SteelDark, l.p(0.1, wid - 0.15, h - 0.22), l.p(0.1, wid - 0.15, h + 0.0), 0.04, 6);
}

// ---------------------------------------------------------------------------------------------- nature

/// A trunk from `a` to `b` tapering from `r0` to `r1`, in bark segments.
pub fn trunk(m: &mut ArtMesh, a: Vec3, b: Vec3, r0: f32, r1: f32, paint: Paint) {
    m.frustum(paint, a, b, r0, r1, 7);
}

/// A round broadleaf tree: the trunk forking into three limbs, a crown of five faceted lumps, darker underneath.
fn tree_round(m: &mut ArtMesh, l: &Local, _h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    trunk(m, c, c + Vec3::Z * 3.4, 0.26, 0.16, Paint::Trunk);
    for d in [Vec3::new(0.8, 0.3, 1.6), Vec3::new(-0.7, 0.6, 1.8), Vec3::new(0.1, -0.9, 1.7)] {
        m.frustum(Paint::Trunk, c + Vec3::Z * 3.2, c + Vec3::Z * 3.2 + d, 0.13, 0.06, 6);
    }
    for (k, (d, r, paint)) in [
        (Vec3::new(0.0, 0.0, 4.6), Vec3::new(2.0, 2.0, 1.6), Paint::Leaf),
        (Vec3::new(1.0, -0.4, 4.3), Vec3::new(1.5, 1.4, 1.2), Paint::LeafDark),
        (Vec3::new(-0.7, -0.9, 4.2), Vec3::new(1.3, 1.3, 1.1), Paint::LeafDark),
        (Vec3::new(-0.8, 0.6, 5.4), Vec3::new(1.4, 1.3, 1.2), Paint::LeafLight),
        (Vec3::new(0.4, 0.8, 6.0), Vec3::new(1.2, 1.2, 1.2), Paint::LeafLight),
    ]
    .into_iter()
    .enumerate()
    {
        blob(m, paint, c + d, r, 9, 5, 0.12, 100 + k as u32);
    }
}

/// A poplar: a short trunk under a tall, narrow crown in three lumps.
fn tree_poplar(m: &mut ArtMesh, l: &Local, _h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    trunk(m, c, c + Vec3::Z * 3.2, 0.2, 0.12, Paint::Trunk);
    for (k, (d, r, paint)) in [
        (Vec3::new(0.0, 0.0, 4.5), Vec3::new(1.2, 1.15, 2.2), Paint::LeafDark),
        (Vec3::new(0.1, -0.05, 6.5), Vec3::new(1.05, 1.05, 2.1), Paint::Leaf),
        (Vec3::new(0.15, 0.1, 8.4), Vec3::new(0.75, 0.75, 1.4), Paint::LeafLight),
    ]
    .into_iter()
    .enumerate()
    {
        blob(m, paint, c + d, r, 8, 6, 0.1, 120 + k as u32);
    }
}

/// A pine: a straight trunk through four tiers of cones.
fn tree_pine(m: &mut ArtMesh, l: &Local, h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    trunk(m, c, c + Vec3::Z * (h - 1.0), 0.22, 0.08, Paint::Trunk);
    for (z0, z1, r0, r1, paint) in [
        (1.6, 4.2, 2.15, 0.9, Paint::LeafDark),
        (3.6, 6.0, 1.75, 0.6, Paint::LeafDark),
        (5.4, 7.7, 1.35, 0.35, Paint::Leaf),
        (7.1, h - 0.05, 0.95, 0.0, Paint::Leaf),
    ] {
        m.frustum(paint, c + Vec3::Z * z0, c + Vec3::Z * z1, r0, r1, 8);
    }
}

/// A palm: a leaning, ringed trunk, a cluster of nuts, and eight drooping fronds of leaflets.
fn tree_palm(m: &mut ArtMesh, l: &Local, h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    let top_z = h - 1.0;
    let pt = |k: f32| c + Vec3::new(-0.5 + 0.9 * k * k, 0.15 * k, top_z * k);
    let n = 7;
    for i in 0..n {
        let (a, b) = (pt(i as f32 / n as f32), pt((i + 1) as f32 / n as f32));
        let r = 0.24 - 0.08 * i as f32 / n as f32;
        m.frustum(Paint::Trunk, a, b, r, r - 0.01, 7);
        m.frustum(Paint::Bark, b - (b - a) * 0.12, b - (b - a) * 0.02, r + 0.03, r + 0.005, 7);
    }
    let top = pt(1.0);
    for k in 0..3 {
        let ang = k as f32 * 2.1;
        blob(m, Paint::Trunk, top + Vec3::new(ang.cos() * 0.2, ang.sin() * 0.2, -0.25), Vec3::splat(0.13), 6, 4, 0.0, 140);
    }
    blob(m, Paint::LeafDark, top, Vec3::new(0.35, 0.35, 0.3), 7, 4, 0.1, 141);
    for f in 0..8 {
        let ang = f as f32 * std::f32::consts::TAU / 8.0 + 0.2;
        let dir = Vec3::new(ang.cos(), ang.sin(), 0.0);
        let side = Vec3::new(-ang.sin(), ang.cos(), 0.0);
        let rise = 0.55 + hash01(f as f32, 0.0, 142) * 0.25;
        let spine = |k: f32| top + dir * (k * 2.1) + Vec3::Z * (rise * k - 1.5 * k * k);
        let segs = 5;
        for i in 0..segs {
            let (a, b) = (spine(i as f32 / segs as f32), spine((i + 1) as f32 / segs as f32));
            m.bar(Paint::Leaf, a, b, 0.07);
            let mid = (a + b) * 0.5;
            let len = 0.55 - 0.08 * i as f32;
            for sgn in [-1.0f32, 1.0] {
                for off in [0.0, 0.5] {
                    let p = a.lerp(b, off + 0.25);
                    let tip = p + side * sgn * len - Vec3::Z * 0.25 + (b - a).normalize_or_zero() * 0.15;
                    m.bar(if (i + f) % 2 == 0 { Paint::Leaf } else { Paint::LeafLight }, p, tip, 0.06);
                }
            }
            let _ = mid;
        }
    }
}

/// A blossom tree: a crooked trunk and a broad crown, mostly pink with green through it.
fn tree_blossom(m: &mut ArtMesh, l: &Local, _h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.0);
    let knee = c + Vec3::new(0.3, 0.1, 1.6);
    trunk(m, c, knee, 0.22, 0.17, Paint::Trunk);
    trunk(m, knee, knee + Vec3::new(-0.4, 0.0, 1.4), 0.17, 0.1, Paint::Trunk);
    m.frustum(Paint::Trunk, knee + Vec3::Z * 0.6, knee + Vec3::new(1.1, -0.6, 1.6), 0.1, 0.05, 6);
    for (k, (d, r, paint)) in [
        (Vec3::new(0.0, 0.0, 4.0), Vec3::new(1.9, 1.9, 1.3), Paint::Blossom),
        (Vec3::new(-1.0, 0.5, 4.5), Vec3::new(1.2, 1.2, 1.0), Paint::Blossom),
        (Vec3::new(0.9, -0.6, 4.6), Vec3::new(1.1, 1.1, 1.0), Paint::LeafLight),
        (Vec3::new(0.5, 0.8, 3.6), Vec3::new(1.1, 1.0, 0.8), Paint::Leaf),
        (Vec3::new(-0.2, -0.3, 4.9), Vec3::new(0.9, 0.9, 0.8), Paint::Blossom),
    ]
    .into_iter()
    .enumerate()
    {
        blob(m, paint, c + d, r, 9, 5, 0.12, 150 + k as u32);
    }
}

/// A young street tree: a steel grate, the thin trunk tied to its stake, a small crown.
fn tree_young(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = l.p(len / 2.0, wid / 2.0, 0.0);
    let (g0, g1) = (len / 2.0 - 0.6, len / 2.0 + 0.6);
    l.cuboid(m, Paint::Trunk, g0, g0, -0.02, g1, g1, 0.0);
    for k in 0..7 {
        let a = g0 + 0.05 + k as f32 * 0.18;
        if (a - len / 2.0).abs() < 0.2 {
            continue;
        }
        l.cuboid(m, Paint::SteelDark, a, g0, 0.0, a + 0.04, g1, 0.03);
    }
    for (s0, t0, s1, t1) in [(g0, g0, g1, g0 + 0.06), (g0, g1 - 0.06, g1, g1), (g0, g0, g0 + 0.06, g1), (g1 - 0.06, g0, g1, g1)] {
        l.cuboid(m, Paint::SteelDark, s0, t0, 0.0, s1, t1, 0.035);
    }
    trunk(m, c, c + Vec3::Z * 3.0, 0.08, 0.05, Paint::Bark);
    let stake = c + l.t_dir() * 0.2;
    m.prism(Paint::Wood, stake, stake + Vec3::Z * 1.8, 0.035, 6);
    m.bar(Paint::Rubber, c + Vec3::Z * 1.5, stake + Vec3::Z * 1.5, 0.04);
    for (k, (d, r, paint)) in [(Vec3::new(0.0, 0.0, 3.2), Vec3::new(0.85, 0.85, 0.9), Paint::Leaf), (Vec3::new(0.15, -0.1, 3.6), Vec3::new(0.6, 0.6, 0.6), Paint::LeafLight)]
        .into_iter()
        .enumerate()
    {
        blob(m, paint, c + d, r, 8, 5, 0.1, 160 + k as u32);
    }
}

/// A round bush in three lumps.
fn bush_round(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    for (k, (s, t, z, r, paint)) in [
        (len / 2.0 - 0.25, wid / 2.0, 0.45, Vec3::new(0.65, 0.6, 0.55), Paint::LeafDark),
        (len / 2.0 + 0.35, wid / 2.0 - 0.1, 0.4, Vec3::new(0.5, 0.5, 0.45), Paint::Leaf),
        (len / 2.0, wid / 2.0 + 0.05, 0.75, Vec3::new(0.55, 0.5, 0.5), Paint::LeafLight),
    ]
    .into_iter()
    .enumerate()
    {
        blob(m, paint, l.p(s, t, z), r, 9, 5, 0.12, 170 + k as u32);
    }
}

/// A flowering bush: green lumps with flowers dotted over them.
fn bush_flowering(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    let lumps = [
        (Vec3::new(len / 2.0 - 0.3, wid / 2.0, 0.4), Vec3::new(0.6, 0.55, 0.5), Paint::LeafDark),
        (Vec3::new(len / 2.0 + 0.3, wid / 2.0, 0.45), Vec3::new(0.55, 0.5, 0.55), Paint::Leaf),
    ];
    for (k, (c, r, paint)) in lumps.into_iter().enumerate() {
        blob(m, paint, l.p(c.x, c.y, c.z), r, 9, 5, 0.1, 180 + k as u32);
        for i in 0..14 {
            let (a, b) = (hash01(i as f32, k as f32, 181) * std::f32::consts::TAU, hash01(i as f32, k as f32, 182) * 1.2);
            let n = Vec3::new(b.cos() * a.cos(), b.cos() * a.sin(), b.sin());
            let p = l.p(c.x, c.y, c.z) + Vec3::new(n.x * r.x, n.y * r.y, n.z * r.z) * 0.98;
            let paint = if i % 3 == 0 { Paint::Render } else { Paint::Blossom };
            blob(m, paint, p, Vec3::splat(0.07), 5, 3, 0.0, 183);
        }
    }
}

/// A clipped hedge: a bevelled block with softer lumps along its top.
fn hedge(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let c = wid / 2.0;
    let half = wid / 2.0 - 0.02;
    let body = [(-half + 0.04, 0.0), (half - 0.04, 0.0), (half, 0.85), (half - 0.08, h - 0.2), (-half + 0.08, h - 0.2), (-half, 0.85)];
    m.extrude(Paint::LeafDark, &body, true, c, 0.05, len - 0.05);
    let n = 5;
    for k in 0..n {
        let s = 0.35 + (len - 0.7) * k as f32 / (n - 1) as f32;
        let paint = if k % 2 == 0 { Paint::Leaf } else { Paint::LeafLight };
        blob(m, paint, l.p(s, c, h - 0.22), Vec3::new(0.42, half - 0.05, 0.2), 8, 4, 0.1, 190 + k as u32);
    }
}

/// Grass tufts: clumps of thin blades leaning out.
fn grass(m: &mut ArtMesh, l: &Local, h: f32) {
    let (len, wid) = (l.len, l.wid);
    let spots = [(0.22, 0.25), (len - 0.25, 0.22), (0.25, wid - 0.22), (len - 0.22, wid - 0.28), (len / 2.0, wid / 2.0), (len / 2.0 + 0.1, 0.35)];
    for (k, (s, t)) in spots.into_iter().enumerate() {
        let base = l.p(s, t, 0.0);
        for b in 0..8 {
            let ang = b as f32 * 0.8 + k as f32;
            let lean = 0.1 + hash01(b as f32, k as f32, 201) * 0.25;
            let tall = h * (0.5 + hash01(b as f32, k as f32, 202) * 0.5);
            let tip = base + Vec3::new(ang.cos() * lean, ang.sin() * lean, tall);
            let paint = [Paint::Grass, Paint::LeafLight, Paint::Leaf][(b + k) % 3];
            m.frustum(paint, base, tip, 0.035, 0.0, 3);
        }
    }
}

/// A coastal agave: a rosette of thick pointed leaves.
fn agave(m: &mut ArtMesh, l: &Local, h: f32) {
    let c = l.p(l.len / 2.0, l.wid / 2.0, 0.05);
    for k in 0..16 {
        let ring = (k / 4) as f32;
        let ang = (k % 4) as f32 * std::f32::consts::FRAC_PI_2 + ring * 0.4;
        let up = 0.35 + ring * 0.3;
        let reach = 0.7 - ring * 0.1;
        let tip = c + Vec3::new(ang.cos() * reach * up.cos(), ang.sin() * reach * up.cos(), (h - 0.1) * up.sin().min(1.0));
        let paint = if k % 3 == 0 { Paint::Leaf } else { Paint::LeafDark };
        m.frustum(paint, c, tip, 0.09, 0.0, 4);
    }
}

/// A rock half in the ground, a smaller one beside it, moss on the top.
fn rock(m: &mut ArtMesh, l: &Local, _h: f32) {
    let (len, wid) = (l.len, l.wid);
    blob(m, Paint::Rock, l.p(len / 2.0 - 0.15, wid / 2.0, 0.15), Vec3::new(0.68, 0.58, 0.65), 8, 5, 0.14, 210);
    blob(m, Paint::Rock, l.p(len - 0.4, wid / 2.0 + 0.25, 0.05), Vec3::new(0.32, 0.3, 0.3), 7, 4, 0.18, 211);
    blob(m, Paint::LeafDark, l.p(len / 2.0 - 0.25, wid / 2.0 + 0.05, 0.62), Vec3::new(0.45, 0.35, 0.16), 8, 4, 0.1, 212);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prop_is_built_inside_its_footprint() {
        let mut ids = std::collections::BTreeSet::new();
        let mut bad = Vec::new();
        for p in CATALOG {
            assert!(ids.insert(p.id), "{} twice", p.id);
            let m = mesh(p);
            let (lo, hi) = m.bounds().unwrap_or_else(|| panic!("{} is empty", p.id));
            let (len, wid, h) = p.size;
            // trim (mirrors, lamps, hubs) may stand a little proud of the footprint
            let slack = 0.12;
            // plants and rocks sit a little into the ground, so they never float
            let floor = if p.group == Group::Nature { -0.6 } else { -0.01 };
            if !(lo.x > -slack && lo.y > -slack && lo.z > floor && hi.x < len + slack && hi.y < wid + slack && hi.z < h + slack) {
                bad.push(format!("{}: {lo} .. {hi} leaves its footprint {:?}", p.id, p.size));
            }
            // and fills it (a footprint that is far too big misplaces the prop's collision)
            if !(hi.x - lo.x > len * 0.8 && hi.y - lo.y > wid * 0.7 && hi.z > h * 0.85) {
                bad.push(format!("{}: {lo} .. {hi} does not fill {:?}", p.id, p.size));
            }
            if m.triangles() >= 12_000 {
                bad.push(format!("{}: {} triangles", p.id, m.triangles()));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("
"));
    }

    #[test]
    fn no_prop_has_faces_that_flicker() {
        let mut all = Vec::new();
        for p in CATALOG {
            let bad = mesh(p).fighting_faces(20);
            if !bad.is_empty() {
                all.push(format!("{}: {} fights, e.g. {:?}", p.id, bad.len(), &bad[..bad.len().min(3)]));
            }
        }
        assert!(all.is_empty(), "{}", all.join("
"));
    }

    /// Writes every prop for the browser preview's contact sheet (`props.bin` and `props.json` in the folder
    /// `HARBOUR_PREVIEW` names).
    #[test]
    #[ignore = "HARBOUR_PREVIEW=<folder> cargo test -p val_etf --bin val_etf export_props_preview -- --ignored"]
    fn export_props_preview() {
        let dir = std::path::PathBuf::from(std::env::var("HARBOUR_PREVIEW").expect("HARBOUR_PREVIEW=<folder>"));
        let mut bin: Vec<u8> = Vec::new();
        let mut props = Vec::new();
        for p in CATALOG {
            let mut parts = Vec::new();
            let m = mesh(p);
            let tris = m.triangles();
            for (paint, part) in m.parts {
                let (vo, vn) = (bin.len(), part.positions.len());
                bin.extend(part.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let no = bin.len();
                bin.extend(part.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let io = bin.len();
                bin.extend(part.indices.iter().flat_map(|i| i.to_le_bytes()));
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "emissive": paint.emissive().red > 0.0,
                    "pos": vo, "nrm": no, "idx": io, "verts": vn, "count": part.indices.len(),
                }));
            }
            props.push(serde_json::json!({
                "id": p.id, "name": p.name, "group": format!("{:?}", p.group), "size": [p.size.0, p.size.1, p.size.2],
                "tris": tris, "parts": parts,
            }));
        }
        let u = super::super::HarbourArtData::embedded().cel.uniform();
        let v = |v: bevy::math::Vec4| v.to_array();
        let index = serde_json::json!({ "props": props, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("props.bin"), bin).unwrap();
        std::fs::write(dir.join("props.json"), index.to_string()).unwrap();
    }
}
