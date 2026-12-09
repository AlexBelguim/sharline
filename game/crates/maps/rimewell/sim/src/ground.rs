//! RIMEWELL's ground: one height field over the whole map (MAP.md sections 4-5).
//!
//! The shelf (z 11-14) ends in the 12 m ice cliff along y ~600; north of it lies the sea ice (z 0). The nunatak ridge
//! closes the south (up to z 44, with the saddle at z 22 for X1), the Radar Knoll rises to z 32 with a road spiralling
//! up its steep cone, and five crevasses cut the shelf's west (their floors at z 6, ramping out at their ends, with
//! snow bridges). Buildings stand on flat pads.
//!
//! The story layout's shapes (design/maps/ice_station/STORY_LAYOUT.md 10, 14) are numbers in `rimewell.ron`
//! `terrain` ([`Terrain`]): the ways through the cliff (the Cut, the Gully, the East Slump, the Pier Lift's bay), the
//! rim's snow lip, the swales, the drift banks and berms, the knoll's shoulders, the roads and the blowout fan.
//!
//! [`height`] is the designed surface; [`field`] samples it every [`CELL`] metres into the collision height field,
//! and the art meshes the same samples, so what you see is what you stand on. [`surface`] says what the ground is
//! made of (snow, packed road, rock, sea ice, blue ice, brine) for the art and, later, the slide friction.

use super::data::{Data, Terrain};
use crate::movement::collision::Heightfield;

/// The map's bounds (design frame): x 0-960, y 0-800.
pub const BOUNDS: (f32, f32, f32, f32) = (0.0, 0.0, 960.0, 800.0);
/// The field's sample spacing (m) and its south-west sample (a margin past the bounds, under the clips).
pub const CELL: f32 = 2.0;
pub const ORIGIN: [f32; 2] = [-8.0, -8.0];
pub const NX: usize = 489;
pub const NY: usize = 409;
/// The shelf's mean height, the sea ice's, and the crevasses' floor.
pub const SHELF: f32 = 12.0;
pub const SEA_ICE: f32 = 0.0;
pub const CREVASSE_FLOOR: f32 = 6.0;
/// The Radar Knoll: its centre, its flat top's radius and height, and where its steep cone meets the shelf.
pub const KNOLL: (f32, f32) = (585.0, 135.0);
pub const KNOLL_TOP_R: f32 = 22.0;
pub const KNOLL_TOP_Z: f32 = 32.0;
pub const KNOLL_FOOT_R: f32 = 36.0;
pub const KNOLL_FOOT_Z: f32 = 14.0;
pub const KNOLL_BASE_R: f32 = 48.0;
/// The knoll road: it leaves the foot at `ROAD_START_DEG` (design degrees) and spirals clockwise `ROAD_SWEEP_DEG`
/// up to the top, cut into the cone (a wall on its inside, a drop on its outside); half its width.
pub const ROAD_START_DEG: f32 = 95.0;
pub const ROAD_SWEEP_DEG: f32 = 300.0;
pub const ROAD_HALF: f32 = 3.5;
/// How wide the knoll road's cut and bank are (from the road's edge to the cone).
pub const ROAD_BANK: f32 = 2.5;
/// How far (degrees round the knoll) the road's ends ease into the cone.
pub const ROAD_END_DEG: f32 = 14.0;
/// A crevasse: its centre line, its width, and its snow bridges (points where it is filled).
pub struct Crevasse {
    pub line: &'static [(f32, f32)],
    pub width: f32,
    pub bridges: &'static [(f32, f32)],
}

/// The crevasse field (MAP.md 5): 3.5, 4, 6 and 9 m wide. Each floor ramps up to the shelf over [`CREVASSE_TAPER`]
/// at both ends, so whoever falls in walks out.
pub const CREVASSES: [Crevasse; 5] = [
    Crevasse {
        line: &[(55.0, 405.0), (78.0, 470.0), (66.0, 560.0), (80.0, 588.0)],
        width: 4.0,
        bridges: &[(72.0, 520.0)],
    },
    Crevasse {
        line: &[(112.0, 398.0), (138.0, 468.0), (124.0, 540.0), (130.0, 586.0)],
        width: 9.0,
        bridges: &[(131.5, 505.0)],
    },
    Crevasse { line: &[(176.0, 415.0), (198.0, 495.0), (188.0, 578.0)], width: 3.5, bridges: &[(192.6, 455.0)] },
    Crevasse { line: &[(215.0, 440.0), (236.0, 515.0), (228.0, 560.0)], width: 6.0, bridges: &[(226.0, 480.0)] },
    Crevasse { line: &[(60.0, 430.0), (120.0, 455.0)], width: 3.5, bridges: &[] },
];
pub const CREVASSE_TAPER: f32 = 14.0;
/// A snow bridge's half length along its crevasse.
pub const BRIDGE_HALF: f32 = 3.0;

/// Flat pads: (x0, y0, x1, y1), height, blend margin. Buildings, spawn zones and the brine pits.
pub const PADS: [((f32, f32, f32, f32), f32, f32); 15] = [
    ((420.0, 368.0, 585.0, 472.0), SHELF, 12.0), // the drill pad
    ((312.0, 472.0, 442.0, 562.0), SHELF, 10.0), // the Stilts
    ((160.0, 280.0, 276.0, 380.0), SHELF, 10.0), // the Power Plant and fuel farm
    ((566.0, 292.0, 654.0, 358.0), SHELF, 10.0), // the Cat Barn
    ((305.0, 196.0, 355.0, 238.0), SHELF, 8.0),  // the Met Garden
    ((822.0, 254.0, 902.0, 312.0), SHELF, 8.0),  // the hangar and the bladders
    ((798.0, 484.0, 872.0, 548.0), SHELF, 8.0),  // the plane
    ((718.0, 390.0, 746.0, 410.0), SHELF, 6.0),  // the skiway tower
    ((760.0, 130.0, 800.0, 590.0), SHELF, 6.0),  // the skiway
    ((318.0, 578.0, 342.0, 594.0), SHELF, 3.0),  // the Z3 mast on the cliff top
    ((36.0, 100.0, 144.0, 124.0), SHELF, 6.0),   // S4 Ridge West
    ((930.0, 326.0, 958.0, 474.0), SHELF, 6.0),  // S6 East Plain
    ((696.0, 26.0, 794.0, 50.0), 30.0, 8.0),     // S5 Ridge East: a bench on the ridge
    ((532.0, 420.0, 552.0, 440.0), 11.0, 0.0),   // brine pit 1 (slush, a metre down)
    ((556.0, 420.0, 576.0, 440.0), 11.0, 0.0),   // brine pit 2
];

/// The ice cliff's line: shelf south of it, sea ice north.
pub fn cliff_y(x: f32) -> f32 {
    600.0 + 5.0 * (x / 41.0).sin() + 3.0 * (x / 97.0 + 1.3).sin()
}

/// The ridge at `x`: the line where it leaves the shelf (its foot), the line where it reaches its crest, and the
/// crest's height. South of the crest line it stays at the crest height to the bounds (its back falls away beyond).
pub fn ridge(x: f32) -> (f32, f32, f32) {
    const FOOT: [(f32, f32); 10] = [
        (-20.0, 96.0),
        (150.0, 82.0),
        (260.0, 72.0),
        (300.0, 70.0),
        (340.0, 72.0),
        (450.0, 86.0),
        (600.0, 76.0),
        (700.0, 64.0),
        (800.0, 66.0),
        (980.0, 88.0),
    ];
    let foot = polyline_y(&FOOT, x);
    // the saddle (X1): a low col with a gentle path up from the Met Garden
    let s = 1.0 - smoothstep(28.0, 90.0, (x - 300.0).abs());
    let crest_z = 44.0 - 22.0 * s;
    let run = 46.0 - 24.0 * s;
    (foot, foot - run, crest_z)
}

fn polyline_y(pts: &[(f32, f32)], x: f32) -> f32 {
    for w in pts.windows(2) {
        if x <= w[1].0 {
            let t = ((x - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    pts[pts.len() - 1].1
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shelf's gentle swell (about a metre either way).
fn swell(x: f32, y: f32) -> f32 {
    0.8 * (x / 47.0 + 0.3).sin() * (y / 39.0).sin() + 0.45 * ((x + y) / 83.0).sin()
}

/// Distance from `(x, y)` to a polyline, and how far along it (m) the nearest point is, and its length.
pub fn along(line: &[(f32, f32)], x: f32, y: f32) -> (f32, f32, f32) {
    let (mut best, mut at, mut s) = (f32::INFINITY, 0.0, 0.0);
    for w in line.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let t = (((x - x0) * dx + (y - y0) * dy) / (len * len)).clamp(0.0, 1.0);
        let (px, py) = (x0 + dx * t, y0 + dy * t);
        let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        if d < best {
            best = d;
            at = s + t * len;
        }
        s += len;
    }
    (best, at, s)
}

/// Where the knoll road is at `s` (0 = the foot, 1 = the top): its centre (design x, y), radius and height.
pub fn knoll_road(s: f32) -> (f32, f32, f32, f32) {
    let s = s.clamp(0.0, 1.0);
    let a = (ROAD_START_DEG - ROAD_SWEEP_DEG * s).to_radians();
    let z = KNOLL_FOOT_Z + (KNOLL_TOP_Z - KNOLL_FOOT_Z) * s;
    // where the cone stands at the road's height, a metre further out (the road is cut into it)
    let r = KNOLL_TOP_R + (KNOLL_TOP_Z - z) * (KNOLL_FOOT_R - KNOLL_TOP_R) / (KNOLL_TOP_Z - KNOLL_FOOT_Z) + 1.0;
    (KNOLL.0 + r * a.cos(), KNOLL.1 + r * a.sin(), r, z)
}

/// The knoll's height at `(x, y)` without the shelf (`None` off it), and whether the point is on its road.
fn knoll(x: f32, y: f32, base: f32) -> Option<(f32, bool)> {
    let (dx, dy) = (x - KNOLL.0, y - KNOLL.1);
    let r = (dx * dx + dy * dy).sqrt();
    if r > KNOLL_BASE_R {
        return None;
    }
    let cone = if r <= KNOLL_TOP_R {
        KNOLL_TOP_Z
    } else if r <= KNOLL_FOOT_R {
        KNOLL_TOP_Z + (KNOLL_FOOT_Z - KNOLL_TOP_Z) * (r - KNOLL_TOP_R) / (KNOLL_FOOT_R - KNOLL_TOP_R)
    } else {
        KNOLL_FOOT_Z + (base - KNOLL_FOOT_Z) * smoothstep(KNOLL_FOOT_R, KNOLL_BASE_R, r)
    };
    // the road: the angle measured clockwise from its start gives how far up it is
    let ang = dy.atan2(dx).to_degrees();
    let mut back = (ROAD_START_DEG - ang).rem_euclid(360.0);
    if back > 360.0 - ROAD_END_DEG {
        back -= 360.0;
    }
    // past the road's ends its bed and banks ease back into the cone over `ROAD_END_DEG` (no sheer ends)
    let fade =
        smoothstep(-ROAD_END_DEG, 0.0, back) * (1.0 - smoothstep(ROAD_SWEEP_DEG, ROAD_SWEEP_DEG + ROAD_END_DEG, back));
    // no inner radius cut-off: the inner bank eases into the summit too (a cut-off there was a 2 m step)
    if fade > 0.0 && r > 1.0 {
        let s = (back / ROAD_SWEEP_DEG).clamp(0.0, 1.0);
        let (_, _, rr, z) = knoll_road(s);
        let off = (r - rr).abs();
        let here = cone.max(base);
        // the bed, then the cut above it and the bank below it: steep (far too steep to walk) but not a sheer step,
        // so the ground has no edge the 2 m grid or the art could draw as teeth
        let road = if off <= ROAD_HALF {
            Some(z)
        } else if off < ROAD_HALF + ROAD_BANK {
            Some(z + (here - z) * smoothstep(ROAD_HALF, ROAD_HALF + ROAD_BANK, off))
        } else {
            None
        };
        if let Some(v) = road {
            return Some((here + (v - here) * fade, off <= ROAD_HALF && fade >= 1.0));
        }
    }
    Some((cone.max(base), false))
}

/// The rim at `x`: the ice cliff's edge as the story layout leaves it (the East Slump's notch steps it back).
pub fn rim_y(t: &Terrain, x: f32) -> f32 {
    let s = &t.slump;
    let ease = smoothstep(s.x0, s.x0 + CELL, x) * (1.0 - smoothstep(s.x1 - CELL, s.x1, x));
    cliff_y(x) - s.notch_m * ease
}

/// Whether `(x, y)` is inside the outline `poly`.
pub fn in_outline(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = poly.len().wrapping_sub(1);
    for i in 0..poly.len() {
        let ((xi, yi), (xj, yj)) = (poly[i], poly[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The designed surface height at `(x, y)` (design frame).
pub fn height(x: f32, y: f32) -> f32 {
    height_in(&Data::shared().terrain, x, y)
}

/// [`height`] with the terrain numbers in hand (the field samples 200 000 points).
pub fn height_in(t: &Terrain, x: f32, y: f32) -> f32 {
    let cy = rim_y(t, x);
    let shelf = SHELF + swell(x, y);
    let on_shelf = y <= cy;
    let mut h = if on_shelf { shelf } else { SEA_ICE };
    if on_shelf {
        // the rim's snow lip
        let lip = &t.rim_lip;
        let open = lip.gaps.iter().fold(1.0f32, |k, &(x0, x1)| {
            k.min(1.0 - smoothstep(x0 - lip.gap_ease_m, x0, x) * (1.0 - smoothstep(x1, x1 + lip.gap_ease_m, x)))
        });
        h += lip.height_m * open * (1.0 - smoothstep(lip.full_m, lip.width_m, cy - y));
        // the swales (folds to walk in) and the banks (drifts behind the snow fences, berms)
        for f in &t.swales {
            let d = along_v(&f.line, x, y).0;
            h -= f.height_m * (1.0 - smoothstep(f.width_m * 0.15, f.width_m * 0.5, d));
        }
        for f in &t.banks {
            let d = along_v(&f.line, x, y).0;
            h += f.height_m * (1.0 - smoothstep(f.width_m * 0.2, f.width_m * 0.5, d));
        }
    }
    // the ridge
    let (foot, crest_y, crest_z) = ridge(x);
    if y < foot {
        let t = ((foot - y) / (foot - crest_y)).clamp(0.0, 1.0);
        h = h.max(shelf + (crest_z - shelf) * t);
    }
    // the knoll and its road, its ledge and its two rock shoulders
    if let Some((k, _)) = knoll(x, y, h) {
        h = k;
    }
    for k in &t.ledges {
        let d = ((x - k.at.0).powi(2) + (y - k.at.1).powi(2)).sqrt();
        h += (k.z - h) * (1.0 - smoothstep(k.r, k.r + CELL, d));
    }
    for k in &t.shoulders {
        let d = ((x - k.at.0).powi(2) + (y - k.at.1).powi(2)).sqrt();
        h += (k.z - h).max(0.0) * (1.0 - smoothstep(k.r * 0.5, k.r, d));
    }
    // the flat pads
    for &((x0, y0, x1, y1), z, margin) in PADS.iter().chain(&t.pads) {
        let dx = (x0 - x).max(x - x1).max(0.0);
        let dy = (y0 - y).max(y - y1).max(0.0);
        let d = (dx * dx + dy * dy).sqrt();
        if d <= 0.0 {
            h = z;
        } else if d < margin {
            h += (z - h) * (1.0 - smoothstep(0.0, margin, d));
        }
    }
    // the crevasses (on the shelf only)
    if on_shelf {
        if let Some(depth) = crevasse_depth(x, y) {
            h += (CREVASSE_FLOOR - h) * depth;
        }
    }
    // the ways through the cliff: a trench in the shelf, a banked ramp on the sea ice
    for w in &t.ways {
        let (d, s, len) = along_v(&w.line, x, y);
        let half = w.width_m * 0.5;
        let floor = w.z_top * (1.0 - ((s - w.flat_m) / (len - w.flat_m).max(1.0)).clamp(0.0, 1.0));
        if on_shelf {
            if d < half + w.wall_m {
                let k = 1.0 - smoothstep(half, half + w.wall_m, d);
                h += (h.min(floor) - h) * k;
            }
        } else if floor > 0.0 {
            if d <= half {
                h = h.max(floor);
            } else if d < half + w.bank_w_m {
                let u = (d - half) / w.bank_w_m;
                let bank = if w.bank_m > 0.0 { w.bank_m * (std::f32::consts::PI * u).sin() } else { 0.0 };
                h = h.max(floor * (1.0 - smoothstep(0.5, 1.0, u)) + bank);
            }
        }
    }
    // the East Slump's fallen blocks under the notch
    let sl = &t.slump;
    if !on_shelf && x >= sl.x0 + CELL && x <= sl.x1 - CELL {
        let mut d = y - cy;
        for &(z, run) in &sl.steps {
            if d < run {
                h = h.max(z);
                break;
            }
            d -= run;
        }
    }
    // the Pier Lift's bay
    let (x0, y0, x1, y1) = t.lift_bay;
    if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
        h = SEA_ICE;
    }
    h
}

/// [`along`] for a line held in data.
pub fn along_v(line: &[(f32, f32)], x: f32, y: f32) -> (f32, f32, f32) {
    along(line, x, y)
}

/// How far down a crevasse `(x, y)` lies (0 = not in one, 1 = on its full-depth floor).
pub fn crevasse_depth(x: f32, y: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for c in &CREVASSES {
        let (d, s, len) = along(c.line, x, y);
        if d > c.width * 0.5 {
            continue;
        }
        let mut k = smoothstep(0.0, CREVASSE_TAPER, s.min(len - s));
        for &(bx, by) in c.bridges {
            let (_, bs, _) = along(c.line, bx, by);
            if (s - bs).abs() <= BRIDGE_HALF {
                k = 0.0;
            }
        }
        best = Some(best.map_or(k, |b: f32| b.max(k)));
    }
    best.filter(|k| *k > 0.0)
}

/// The collision height field: [`height`] sampled every [`CELL`] metres from [`ORIGIN`].
pub fn field() -> Heightfield {
    let data = Data::shared();
    let mut h = Vec::with_capacity(NX * NY);
    for j in 0..NY {
        for i in 0..NX {
            h.push(height_in(&data.terrain, ORIGIN[0] + i as f32 * CELL, ORIGIN[1] + j as f32 * CELL));
        }
    }
    Heightfield::new(ORIGIN, CELL, NX, NY, h, |_| false).expect("RIMEWELL's height field")
}

/// What the ground is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Surface {
    Snow,
    /// The traverse road and the graded drill pad.
    Packed,
    /// The ridge's and the knoll's bare rock (steep).
    Rock,
    SeaIce,
    /// Glare ice: long slides.
    BlueIce,
    /// Brine-stained slush round the drill.
    Brine,
    /// A crevasse's walls and floor.
    Throat,
}

/// The roads and tracks (the story layout's, `rimewell.ron` `terrain.roads`).
pub fn roads() -> Vec<super::data::Road> {
    Data::shared().terrain.roads.clone()
}

/// How far `(x, y)` is from the nearest road in use, less that road's half width (negative: on it).
pub fn off_road(t: &Terrain, x: f32, y: f32) -> f32 {
    t.roads.iter().filter(|r| r.in_use).map(|r| along(&r.line, x, y).0 - r.width_m * 0.5).fold(f32::INFINITY, f32::min)
}

/// What the ground at `(x, y)` is made of, given the local slope (degrees) of the quad there.
pub fn surface(x: f32, y: f32, slope_deg: f32) -> Surface {
    let data = Data::shared();
    let t = &data.terrain;
    let in_way = t.ways.iter().any(|w| {
        let (d, s, len) = along(&w.line, x, y);
        d <= w.width_m * 0.5 && s < len
    });
    if y > rim_y(t, x) {
        return if in_way && slope_deg < 40.0 {
            Surface::Packed
        } else if slope_deg > 40.0 {
            Surface::BlueIce
        } else {
            Surface::SeaIce
        };
    }
    if in_way && slope_deg < 40.0 {
        return Surface::Packed;
    }
    if crevasse_depth(x, y).is_some() || slope_deg > 60.0 && y > 380.0 && x < 250.0 {
        return Surface::Throat;
    }
    if let Some((_, true)) = knoll(x, y, SHELF) {
        return Surface::Packed;
    }
    if slope_deg > 30.0 {
        return Surface::Rock;
    }
    if (532.0..=576.0).contains(&x) && (420.0..=440.0).contains(&y) {
        return Surface::Brine;
    }
    if in_outline(&t.fan, x, y) {
        return Surface::BlueIce;
    }
    if (420.0..=585.0).contains(&x) && (368.0..=472.0).contains(&y) {
        return Surface::Packed;
    }
    if off_road(t, x, y) <= 0.0 {
        return Surface::Packed;
    }
    if t.blue_ice.iter().any(|&(cx, cy, rx, ry)| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0) {
        return Surface::BlueIce;
    }
    Surface::Snow
}
