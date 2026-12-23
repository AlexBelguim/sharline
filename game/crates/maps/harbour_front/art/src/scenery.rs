//! HARBOUR FRONT's scenery: a copy of Harbour Yard's surroundings (`harbour::surroundings`, private there), changed
//! where the port became playable. It leaves out the ground, the fence, the masts, the yard stacks and the sheds that
//! now stand in the play space (the street, the depots, the block, the apron), and the berth ship, which the map draws
//! from its own collision (`pieces`). The quay cranes keep their scenery, their sill beams' tops lowered under the
//! walkway gratings the map draws on their collision. Everything else (the far port, the town, the hills, the sea, the
//! far ship, the tug) is as Harbour Yard shows it.

use crate::harbour::Paint;
use crate::harbour::kit::{Detail, Local, bollard, container, quay_wall};
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_harbour_front::layout;
use vetf_sim::maps::Rect;
use vetf_sim::maps::harbour_yard::dims;

/// The port's land beyond the site: x from `PORT_X.0` to `PORT_X.1`, south to `PORT_SOUTH`.
const PORT_X: (f32, f32) = (-170.0, 290.0);
const PORT_SOUTH: f32 = -60.0;
pub const BOX_LEN: f32 = 12.19;
pub const BOX_WID: f32 = 2.44;

/// The container ship at the east quay: its stern corner (south-west), length and beam; its deck's height.
pub const BERTH: (Vec2, f32, f32) = (Vec2::new(125.0, 65.0), 130.0, 30.0);
pub const DECK: f32 = 12.0;
/// A ship's container bays start this far from its stern, every `BAY` metres; its rows are `ROW` metres apart.
const BAY0: f32 = 17.0;
const BAY: f32 = 13.2;
const ROW: f32 = 2.55;

/// The east-west middle of bay `k` of the berth ship's stacks.
pub fn bay_centre(k: usize) -> f32 {
    BERTH.0.x + BAY0 + k as f32 * BAY + 0.3 + BOX_LEN / 2.0
}

/// The north-south middle of row `r` of the berth ship's stacks.
pub fn row_centre(r: usize) -> f32 {
    let (at, _, beam) = BERTH;
    let rows = ((beam - 3.0) / ROW).floor();
    at.y + beam / 2.0 - rows * ROW / 2.0 + r as f32 * ROW + BOX_WID / 2.0
}

/// The quay cranes: each works one bay of the berth ship, two rows of it, which the ship leaves empty for it
/// (`cranes.rs` moves boxes in and out of them).
pub const STS: [(usize, [usize; 2]); 2] = [(1, [4, 5]), (5, [5, 6])];

pub fn build(m: &mut ArtMesh) {
    ground(m);
    quays(m);
    masts(m);
    yards(m);
    straddle_carriers(m);
    ship(m, Vec2::new(380.0, 430.0), 150.0, 32.0, 1, Detail::Far, &[], false);
    tug(m);
    south(m);
    hills(m);
    sea(m);
}

/// The play space's east end on the quay, and the scanner tunnel's on the street.
const PLAY_EAST: f32 = 288.0;
const STREET_END: f32 = 170.0;

fn quad(m: &mut ArtMesh, paint: Paint, x0: f32, y0: f32, x1: f32, y1: f32, z: f32) {
    m.poly(paint, &[Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)], Vec3::Z);
}

/// A convex plan extruded from `z0` to `z1` (hulls, towers); the top capped when `top`.
pub fn plan_prism(m: &mut ArtMesh, paint: Paint, plan: &[Vec2], z0: f32, z1: f32, top: bool) {
    let c = plan.iter().copied().sum::<Vec2>() / plan.len() as f32;
    for i in 0..plan.len() {
        let (a, b) = (plan[i], plan[(i + 1) % plan.len()]);
        let e = b - a;
        let mut n = Vec2::new(e.y, -e.x).normalize_or_zero();
        if n.dot((a + b) * 0.5 - c) < 0.0 {
            n = -n;
        }
        m.poly(
            paint,
            &[Vec3::new(a.x, a.y, z0), Vec3::new(b.x, b.y, z0), Vec3::new(b.x, b.y, z1), Vec3::new(a.x, a.y, z1)],
            Vec3::new(n.x, n.y, 0.0),
        );
    }
    if top {
        let pts: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p.x, p.y, z1)).collect();
        m.poly(paint, &pts, Vec3::Z);
    }
}

// ---------------------------------------------------------------------------------------------- the port's land

fn ground(m: &mut ArtMesh) {
    let (sx0, _, _, _) = dims::SITE;
    let edge = dims::QUAY_EDGE;
    let (px0, px1) = PORT_X;
    // the port's land round the play space
    for (paint, y0, y1) in [(Paint::Asphalt, PORT_SOUTH, 50.0), (Paint::Apron, 50.0, edge)] {
        let mut land = vec![Rect::new(px0, y0, px1, y1)];
        for g in layout::GROUNDS {
            land = land.iter().flat_map(|r| r.subtract(&g)).collect();
        }
        for r in land {
            quad(m, paint, r.x0, r.y0, r.x1, r.y1, 0.0);
        }
    }
    // the port's sides drop into the sea
    for (x0, x1) in [(px0 - 0.6, px0), (px1, px1 + 0.6)] {
        m.cuboid(Paint::Concrete, Vec3::new(x0, PORT_SOUTH, dims::WATER_Z - 2.0), Vec3::new(x1, edge + 0.6, -0.3));
        m.cuboid(Paint::QuayCap, Vec3::new(x0 - 0.1, PORT_SOUTH, -0.3), Vec3::new(x1 + 0.1, edge + 0.75, 0.0));
    }
    // the road along the south fence, the west lane and the east apron's crane rails
    for (x0, x1) in [(px0, -20.0), (STREET_END, px1)] {
        m.mark(Paint::LineWhite, x0, -1.6, x1, -1.45, 0.0);
        m.mark(Paint::LineWhite, x0, -10.55, x1, -10.4, 0.0);
    }
    let mut x = px0;
    while x < px1 {
        m.mark(Paint::LineWhite, x, -6.08, x + 3.0, -5.92, 0.0);
        x += 6.0;
    }
    let mut y = PORT_SOUTH + 2.0;
    while y < 48.0 {
        m.mark(Paint::LineWhite, -5.08, y, -4.92, y + 3.0, 0.0);
        y += 6.0;
    }
    // apron joints beyond the site
    let mut x = px0 + 7.5;
    while x < px1 {
        if !(sx0..=PLAY_EAST).contains(&x) {
            m.mark(Paint::Joint, x - 0.025, 50.1, x + 0.025, edge - 0.5, 0.0);
        }
        x += 7.5;
    }
}

fn quays(m: &mut ArtMesh) {
    let (sx0, _, _, _) = dims::SITE;
    let (px0, px1) = PORT_X;
    let edge = dims::QUAY_EDGE;
    quay_wall(m, px0, sx0);
    quay_wall(m, PLAY_EAST, px1);
    for (x0, x1) in [(px0, sx0), (PLAY_EAST, px1)] {
        m.mark(Paint::LineYellow, x0, edge - 0.45, x1, edge - 0.15, 0.0);
        // bollards on the same 8 m beat as the site's
        let mut x = (x0 / 8.0).floor() * 8.0 + 6.0;
        while x < x1 - 0.5 {
            if x > x0 + 0.5 {
                bollard(m, Vec3::new(x, edge - 0.9, 0.3), 0.0);
            }
            x += 8.0;
        }
    }
}

/// Floodlight masts round the site.
fn masts(m: &mut ArtMesh) {
    // round the play space, outside its fences
    let centre = Vec2::new(dims::AXIS, 0.0);
    for p in [Vec2::new(-3.5, 47.0), Vec2::new(-18.5, -21.0), Vec2::new(168.6, -21.0), Vec2::new(258.6, 37.8)] {
        floodlight(m, p, centre, 24.0);
    }
    for x in [-60.0, -120.0] {
        floodlight(m, Vec2::new(x, 46.0), Vec2::new(x, 0.0), 26.0);
    }
}

fn floodlight(m: &mut ArtMesh, p: Vec2, toward: Vec2, h: f32) {
    if let Some(stands) = &mut m.stands {
        let d = toward - p;
        stands.push(("Mast", p.extend(0.0), h / 24.0, d.y.atan2(d.x)));
        return;
    }
    m.cuboid(Paint::Concrete, Vec3::new(p.x - 0.6, p.y - 0.6, 0.0), Vec3::new(p.x + 0.6, p.y + 0.6, 0.7));
    m.frustum(Paint::Steel, Vec3::new(p.x, p.y, 0.7), Vec3::new(p.x, p.y, h), 0.28, 0.16, 8);
    let d = (toward - p).normalize_or_zero();
    let side = Vec2::new(-d.y, d.x);
    let head = Vec3::new(p.x, p.y, h);
    let a = head + Vec3::new(side.x, side.y, 0.0) * 1.8;
    let b = head - Vec3::new(side.x, side.y, 0.0) * 1.8;
    m.bar(Paint::SteelDark, a, b, 0.2);
    m.bar(Paint::SteelDark, a + Vec3::Z * 1.0, b + Vec3::Z * 1.0, 0.2);
    for k in 0..4 {
        let t = -1.35 + k as f32 * 0.9;
        for z in [0.15, 1.15] {
            let c = head + Vec3::new(side.x, side.y, 0.0) * t + Vec3::Z * z + Vec3::new(d.x, d.y, 0.0) * 0.25;
            m.cuboid(Paint::SteelDark, c - Vec3::new(0.3, 0.3, 0.3), c + Vec3::new(0.3, 0.3, 0.3));
            let f = c + Vec3::new(d.x, d.y, 0.0) * 0.31;
            m.cuboid(Paint::Lamp, f - Vec3::new(0.22, 0.22, 0.22), f + Vec3::new(0.22, 0.22, 0.22));
        }
    }
}

// ---------------------------------------------------------------------------------------------- the yards

/// The east terminal's lanes (x of their middles), north-south between its yard blocks: each quay crane's trucks
/// go south down the lane west of it and come back up the lane east of it ([`STS_LANES`]), clear of the crane's
/// legs.
pub const TERMINAL_LANES: [f32; 4] = [140.0, 183.0, 196.5, 236.0];
/// Each quay crane's lanes (west, east), in [`STS`]'s order.
pub const STS_LANES: [(f32, f32); 2] = [(TERMINAL_LANES[0], TERMINAL_LANES[1]), (TERMINAL_LANES[2], TERMINAL_LANES[3])];
/// The yard blocks' rows: where each starts (y) and its boxes' length (two rows of 40 ft, one of 20 ft), between the
/// terminal road to the south and the apron to the north.
const YARD_ROWS: [(f32, f32); 3] = [(12.0, BOX_LEN), (25.09, BOX_LEN), (38.0, 6.06)];

/// One stack in a yard: its footprint's west-south corner, its length (along y), how many high.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YardStack {
    pub x0: f32,
    pub y0: f32,
    pub len: f32,
    pub tiers: usize,
    pub salt: u32,
}

/// The stacks of the container yards west and east of the site: blocks of columns along north-south lanes, the
/// boxes lying north-south.
pub fn yard_stacks() -> Vec<YardStack> {
    let (_, _, sx1, _) = dims::SITE;
    let pitch = BOX_WID + 0.25;
    let mut cols: Vec<(f32, u32)> = Vec::new();
    // west: blocks of six columns from the site's lane outward, 7 m lanes between
    let mut x = -10.5;
    let mut col = 0;
    while x - BOX_WID > PORT_X.0 + 8.0 {
        cols.push((x - BOX_WID, 100));
        col += 1;
        x -= if col % 6 == 0 { BOX_WID + 7.0 } else { pitch };
    }
    // east: blocks filling the room between the terminal's lanes
    let mut edges = vec![sx1 + 8.5];
    for l in TERMINAL_LANES {
        // 9 m lanes: room for a truck each way and for a trailer cutting a corner
        edges.extend([l - 4.5, l + 4.5]);
    }
    edges.push(PORT_X.1 - 8.0);
    for b in edges.chunks(2) {
        let mut x = b[0];
        while x + BOX_WID <= b[1] + 1e-3 {
            cols.push((x, 200));
            x += pitch;
        }
    }
    let mut v = Vec::new();
    for (x0, salt) in cols {
        for (y0, len) in YARD_ROWS {
            if hash01(x0, y0, salt) < 0.07 {
                continue;
            }
            let tiers = 1 + (hash01(x0, y0, salt + 1) * 4.0) as usize;
            v.push(YardStack { x0, y0, len, tiers, salt });
        }
    }
    v
}

fn yards(m: &mut ArtMesh) {
    for s in yard_stacks().into_iter().filter(|s| {
        // the Backreach, its lane and Berth 0 took the terminal's near blocks; their edges have boxes of their own
        let at = Rect::new(s.x0, s.y0, s.x0 + BOX_WID, s.y0 + s.len);
        let taken = [Rect::new(0.0, 0.0, 233.6, 50.0), Rect::new(230.0, 30.8, 290.0, 62.0)];
        s.salt != 200 || !taken.iter().any(|t| t.overlaps(&at))
    }) {
        let near = (s.x0 - dims::AXIS).abs() < 90.0;
        for k in 0..s.tiers {
            let z = k as f32 * dims::BOX_H;
            let colour = (hash01(s.x0 + k as f32, s.y0, s.salt + 2) * 8.0) as u8 % 8;
            let mut l = Local::of(
                Vec3::new(s.x0, s.y0, z),
                Vec3::new(s.x0 + BOX_WID, s.y0 + s.len, z + dims::BOX_H),
                Some(false),
            );
            l.flip = hash01(s.x0, s.y0 + z, s.salt + 3) < 0.5;
            let d = if near && k + 1 == s.tiers { Detail::Near } else { Detail::Far };
            container(m, &l, dims::BOX_H, colour, d);
        }
    }
    // the east terminal's road along its south side and the lanes' centre lines
    let (x0, x1) = (STREET_END + 1.0, PORT_X.1 - 4.0);
    let (re, rw) = crate::harbour::traffic::TERMINAL_ROAD;
    let mid = (re + rw) / 2.0;
    let mut x = x0;
    while x < x1 {
        m.mark(Paint::LineWhite, x, mid - 0.06, x + 3.0, mid + 0.06, 0.0);
        x += 6.0;
    }
    m.mark(Paint::LineWhite, x0, re - 1.8, x1, re - 1.68, 0.0);
    for l in TERMINAL_LANES.into_iter().filter(|l| *l > 234.0) {
        let mut y = 9.5;
        while y < 29.0 {
            m.mark(Paint::LineWhite, l - 0.06, y, l + 0.06, y + 2.0, 0.0);
            y += 4.0;
        }
    }
}

/// Straddle carriers parked in the west yard's lanes.
fn straddle_carriers(m: &mut ArtMesh) {
    for (x, y, paint) in
        [(-32.09, 12.0, Paint::CraneYellow), (-77.97, 24.0, Paint::StsBlue), (-123.75, 30.0, Paint::CraneYellow)]
    {
        straddle_carrier(m, x, y, paint);
    }
}

fn straddle_carrier(m: &mut ArtMesh, x: f32, y: f32, paint: Paint) {
    let (w, l, h) = (4.4, 8.5, 12.0);
    for (dx, dy) in [(0.0, 0.0), (w, 0.0), (0.0, l), (w, l)] {
        m.cuboid(paint, Vec3::new(x + dx - 0.3, y + dy - 0.3, 1.0), Vec3::new(x + dx + 0.3, y + dy + 0.3, h));
        m.prism(
            Paint::Rubber,
            Vec3::new(x + dx - 0.35, y + dy, 0.55),
            Vec3::new(x + dx + 0.35, y + dy, 0.55),
            0.55,
            10,
        );
    }
    for dx in [0.0, w] {
        m.cuboid(paint, Vec3::new(x + dx - 0.45, y - 0.8, 0.6), Vec3::new(x + dx + 0.45, y + l + 0.8, 1.4));
        m.cuboid(paint, Vec3::new(x + dx - 0.4, y - 0.4, h - 1.0), Vec3::new(x + dx + 0.4, y + l + 0.4, h));
    }
    for dy in [0.0, l] {
        m.cuboid(paint, Vec3::new(x - 0.4, y + dy - 0.4, h - 0.9), Vec3::new(x + w + 0.4, y + dy + 0.4, h));
    }
    // the cab up on one side, the spreader hanging inside
    m.cuboid(
        Paint::CabWhite,
        Vec3::new(x + w + 0.3, y + l - 2.0, h - 3.0),
        Vec3::new(x + w + 2.0, y + l + 0.2, h - 0.6),
    );
    m.cuboid(Paint::Glass, Vec3::new(x + w + 1.95, y + l - 1.8, h - 2.3), Vec3::new(x + w + 2.05, y + l, h - 1.0));
    m.cuboid(Paint::SteelDark, Vec3::new(x + 0.6, y + 0.6, h - 4.0), Vec3::new(x + w - 0.6, y + l - 0.6, h - 3.5));
    for (dx, dy) in [(1.0, 1.0), (w - 1.0, 1.0), (1.0, l - 1.0), (w - 1.0, l - 1.0)] {
        m.bar(Paint::SteelDark, Vec3::new(x + dx, y + dy, h - 3.5), Vec3::new(x + dx, y + dy, h - 0.9), 0.05);
    }
}

// ---------------------------------------------------------------------------------------------- the ships

/// A ship's outline at one height: a square stern with its corners cut, straight sides, and a bow that narrows in a
/// curve over `bow_len` to its stem at `tip` (x). Convex, anticlockwise from the stern's south corner.
pub fn hull_plan(x0: f32, y0: f32, beam: f32, bow_x: f32, tip: f32, inset: f32) -> Vec<Vec2> {
    let (ya, yb) = (y0 + inset, y0 + beam - inset);
    let mid = y0 + beam / 2.0;
    let half = beam / 2.0 - inset;
    let cut = 2.5;
    let mut v = vec![Vec2::new(x0 + inset, ya + cut), Vec2::new(x0 + inset + cut, ya)];
    let n = 7;
    // south side of the bow: from the shoulder to the stem, the half beam falling off as (1 - u^2)
    for k in 0..=n {
        let u = k as f32 / n as f32;
        v.push(Vec2::new(bow_x + (tip - bow_x) * u, mid - half * (1.0 - u * u).max(0.0)));
    }
    for k in (0..n).rev() {
        let u = k as f32 / n as f32;
        v.push(Vec2::new(bow_x + (tip - bow_x) * u, mid + half * (1.0 - u * u).max(0.0)));
    }
    v.extend([Vec2::new(x0 + inset + cut, yb), Vec2::new(x0 + inset, yb - cut)]);
    // the stem's two neighbours at u = 1 are the same point: drop the repeat
    v.dedup_by(|a, b| a.distance(*b) < 1e-3);
    v
}

/// A band of hull from `z0` to `z1` round `plan`, closed underneath (a flared band overhangs the one below it).
fn hull_band(m: &mut ArtMesh, paint: Paint, plan: &[Vec2], z0: f32, z1: f32) {
    plan_prism(m, paint, plan, z0, z1, false);
    let pts: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p.x, p.y, z0)).collect();
    m.poly(paint, &pts, -Vec3::Z);
}

/// A container ship with its stern at `at` (west end, south side), `len` long and `beam` wide; no boxes in the
/// (bay, row) cells of `empty` (the quay cranes work there). `near`: the berth ship, seen across the terminal, gets
/// its railings, anchors and draft marks.
fn ship(
    m: &mut ArtMesh,
    at: Vec2,
    len: f32,
    beam: f32,
    salt: u32,
    detail: Detail,
    empty: &[(usize, usize)],
    near: bool,
) {
    let (x0, y0) = (at.x, at.y);
    let (x1, y1) = (x0 + len, y0 + beam);
    let mid = y0 + beam / 2.0;
    let water = dims::WATER_Z;
    let deck = DECK;
    // the hull in bands: the stem rakes forward and the bow flares as it rises; the stern overhangs the water a little
    let bow = x1 - 20.0;
    let bands: [(Paint, f32, f32, f32, f32); 5] = [
        (Paint::HullRed, water - 0.5, 0.9, 6.0, 0.9),
        (Paint::SteelDark, 0.9, 1.3, 4.6, 0.75),
        (Paint::HullBlue, 1.3, 5.5, 3.0, 0.5),
        (Paint::HullBlue, 5.5, deck - 0.6, 1.0, 0.15),
        (Paint::ShipWhite, deck - 0.6, deck, 0.0, 0.0),
    ];
    // the sides run flush; the lower bands start further forward at the stern and end further aft at the stem
    for (paint, z0, z1, back, inset) in bands {
        let plan = hull_plan(x0 + inset, y0, beam, bow, x1 - back, 0.0);
        hull_band(m, paint, &plan, z0, z1);
    }
    let plan = hull_plan(x0, y0, beam, bow, x1, 0.0);
    let inner: Vec<Vec2> = plan.iter().map(|p| *p + (Vec2::new(x0 + len * 0.45, mid) - *p) * 0.01).collect();
    plan_prism(m, Paint::Deck, &inner, deck - 0.2, deck, true);
    // the forecastle: raised over the bow, its bulwark running up to the stem (the ship's sheer), a breakwater aft of it
    let fc_x = bow - 8.0;
    let fc: Vec<Vec2> = hull_plan(fc_x, y0, beam, bow, x1, 0.05).into_iter().filter(|p| p.x >= fc_x - 1e-3).collect();
    plan_prism(m, Paint::HullBlue, &fc, deck, deck + 2.6, true);
    let bulwark: Vec<Vec2> = fc.iter().copied().filter(|p| p.x > bow + 4.0).collect();
    for w in bulwark.windows(2) {
        let (a, b) = (w[0], w[1]);
        let lift = |p: Vec2| 1.2 + 1.4 * ((p.x - bow - 4.0) / (x1 - bow - 4.0)).clamp(0.0, 1.0);
        m.poly(
            Paint::HullBlue,
            &[
                Vec3::new(a.x, a.y, deck + 2.6),
                Vec3::new(b.x, b.y, deck + 2.6),
                Vec3::new(b.x, b.y, deck + 2.6 + lift(b)),
                Vec3::new(a.x, a.y, deck + 2.6 + lift(a)),
            ],
            Vec3::new(0.0, (a.y + b.y) * 0.5 - mid, 0.0),
        );
    }
    let bw = fc_x - 0.6;
    m.wedge(Paint::ShipWhite, Vec3::new(bw - 2.0, y0 + 1.5, deck), Vec3::new(fc_x, y1 - 1.5, deck + 4.2), Vec3::X);
    // the foremast with its yard and masthead lamp; mooring winches and bitts on the forecastle
    let fm = bow - 2.0;
    m.bar(Paint::SteelDark, Vec3::new(fm, mid, deck + 2.6), Vec3::new(fm, mid, deck + 15.0), 0.4);
    m.bar(Paint::SteelDark, Vec3::new(fm, mid - 2.2, deck + 12.5), Vec3::new(fm, mid + 2.2, deck + 12.5), 0.18);
    m.cuboid(Paint::Lamp, Vec3::new(fm - 0.3, mid - 0.3, deck + 15.0), Vec3::new(fm + 0.3, mid + 0.3, deck + 15.6));
    for y in [mid - 5.0, mid + 5.0] {
        m.prism(
            Paint::SteelDark,
            Vec3::new(bow - 5.0, y - 1.2, deck + 3.3),
            Vec3::new(bow - 5.0, y + 1.2, deck + 3.3),
            0.7,
            10,
        );
        m.cuboid(Paint::Steel, Vec3::new(bow - 5.6, y - 1.5, deck + 2.6), Vec3::new(bow - 4.4, y + 1.5, deck + 2.8));
    }
    // hatch covers, lashing bridges and the stacks
    let bays = ((bow - 12.0 - (x0 + BAY0)) / BAY).floor() as usize;
    let rows = ((beam - 3.0) / ROW).floor() as usize;
    let row0 = mid - rows as f32 * ROW / 2.0;
    for k in 0..bays {
        let bx = x0 + BAY0 + k as f32 * BAY;
        m.cuboid(Paint::SteelDark, Vec3::new(bx, y0 + 1.5, deck), Vec3::new(bx + 12.8, y1 - 1.5, deck + 0.7));
        for y in [y0 + 1.2, y1 - 1.2, mid] {
            m.bar(Paint::SteelDark, Vec3::new(bx - 0.25, y, deck), Vec3::new(bx - 0.25, y, deck + 4.0), 0.35);
        }
        m.bar(
            Paint::SteelDark,
            Vec3::new(bx - 0.25, y0 + 1.2, deck + 4.0),
            Vec3::new(bx - 0.25, y1 - 1.2, deck + 4.0),
            0.35,
        );
        // the stacks rise toward the middle of the ship
        let along = k as f32 / bays.max(1) as f32;
        let crown = 1.0 - (along - 0.45).abs() * 1.4;
        for r in 0..rows {
            if empty.contains(&(k, r)) {
                continue;
            }
            let ry = row0 + r as f32 * ROW;
            let edge = 1.0 - ((r as f32 + 0.5) / rows as f32 - 0.5).abs() * 0.8;
            let tiers = (2.0 + 4.0 * crown * edge + hash01(bx, ry, salt + 7) * 1.5).floor().max(1.0) as usize;
            for t in 0..tiers {
                let z = deck + 0.7 + t as f32 * dims::BOX_H;
                let colour = (hash01(bx + t as f32, ry, salt + 9) * 8.0) as u8 % 8;
                let l = Local::of(
                    Vec3::new(bx + 0.3, ry, z),
                    Vec3::new(bx + 0.3 + BOX_LEN, ry + BOX_WID, z + dims::BOX_H),
                    Some(true),
                );
                container(m, &l, dims::BOX_H, colour, detail);
            }
        }
    }
    // the accommodation block aft, its bridge with wings, the funnel and a lifeboat
    let (hx0, hx1) = (x0 + 3.0, x0 + 15.0);
    let (hy0, hy1) = (y0 + 5.0, y1 - 5.0);
    let top = deck + 21.0;
    m.cuboid(Paint::ShipWhite, Vec3::new(hx0, hy0, deck), Vec3::new(hx1, hy1, top));
    let mut z = deck + 1.2;
    while z < top - 3.5 {
        m.cuboid(Paint::Glass, Vec3::new(hx1, hy0 + 0.8, z), Vec3::new(hx1 + 0.06, hy1 - 0.8, z + 0.9));
        m.cuboid(Paint::Glass, Vec3::new(hx0 + 0.8, hy0 - 0.06, z), Vec3::new(hx1 - 0.8, hy0, z + 0.9));
        m.cuboid(Paint::Glass, Vec3::new(hx0 + 0.8, hy1, z), Vec3::new(hx1 - 0.8, hy1 + 0.06, z + 0.9));
        // a deck's walkway round the front and sides, with its rail
        m.cuboid(Paint::ShipWhite, Vec3::new(hx1, hy0, z + 1.9), Vec3::new(hx1 + 0.8, hy1, z + 2.05));
        m.cuboid(Paint::ShipWhite, Vec3::new(hx1 + 0.72, hy0, z + 2.05), Vec3::new(hx1 + 0.8, hy1, z + 3.0));
        z += 2.8;
    }
    // the bridge: wider than the block, its wings out to the ship's sides, windows all round its front, sloped
    m.cuboid(Paint::ShipWhite, Vec3::new(hx1 - 6.0, y0 + 0.5, top), Vec3::new(hx1 + 0.5, y1 - 0.5, top + 3.0));
    m.cuboid(Paint::Glass, Vec3::new(hx1 + 0.5, y0 + 1.0, top + 1.0), Vec3::new(hx1 + 0.56, y1 - 1.0, top + 2.4));
    for y in [y0 + 0.5, y1 - 0.5] {
        let (g0, g1) = if y < mid { (y - 0.06, y) } else { (y, y + 0.06) };
        m.cuboid(Paint::Glass, Vec3::new(hx1 - 5.0, g0, top + 1.0), Vec3::new(hx1 - 0.5, g1, top + 2.4));
    }
    m.cuboid(Paint::SteelDark, Vec3::new(hx1 - 6.2, y0 + 0.3, top + 3.0), Vec3::new(hx1 + 0.7, y1 - 0.3, top + 3.25));
    // the radar mast on the bridge roof: its pole, yard, two scanners and the horn
    let rm = hx1 - 3.0;
    m.bar(Paint::ShipWhite, Vec3::new(rm, mid, top + 3.25), Vec3::new(rm, mid, top + 9.0), 0.35);
    m.bar(Paint::ShipWhite, Vec3::new(rm, mid - 2.5, top + 7.0), Vec3::new(rm, mid + 2.5, top + 7.0), 0.2);
    for (y, w) in [(mid - 1.8, 2.2), (mid + 1.8, 1.6)] {
        m.cuboid(Paint::SteelDark, Vec3::new(rm - w, y - 0.12, top + 7.15), Vec3::new(rm + w, y + 0.12, top + 7.35));
    }
    m.cuboid(Paint::Lamp, Vec3::new(rm - 0.2, mid - 0.2, top + 9.0), Vec3::new(rm + 0.2, mid + 0.2, top + 9.4));
    // the funnel: its casing, the company band, the cap and two exhaust pipes out of it
    let (fx0, fx1) = (x0 + 0.8, x0 + 6.0);
    m.cuboid(Paint::Funnel, Vec3::new(fx0, mid - 3.5, top - 2.0), Vec3::new(fx1, mid + 3.5, top + 6.0));
    m.cuboid(Paint::Hazard, Vec3::new(fx0 - 0.05, mid - 3.55, top + 4.0), Vec3::new(fx1 + 0.05, mid + 3.55, top + 5.0));
    m.cuboid(Paint::SteelDark, Vec3::new(fx0 - 0.1, mid - 3.6, top + 6.0), Vec3::new(fx1 + 0.1, mid + 3.6, top + 6.4));
    for y in [mid - 1.2, mid + 1.2] {
        m.prism(Paint::SteelDark, Vec3::new(fx0 + 2.6, y, top + 6.4), Vec3::new(fx0 + 2.6, y, top + 8.0), 0.45, 8);
    }
    // the lifeboat on its davits over the north side
    m.cuboid(Paint::Funnel, Vec3::new(hx0 + 2.0, y1 - 0.2, deck + 8.0), Vec3::new(hx0 + 9.0, y1 + 2.2, deck + 10.6));
    m.cuboid(
        Paint::ShipWhite,
        Vec3::new(hx0 + 2.0, y1 - 0.2, deck + 10.6),
        Vec3::new(hx0 + 9.0, y1 + 2.2, deck + 11.0),
    );
    for x in [hx0 + 2.5, hx0 + 8.5] {
        m.bar(Paint::SteelDark, Vec3::new(x, y1 - 1.0, deck + 7.0), Vec3::new(x, y1 + 1.0, deck + 12.0), 0.2);
    }
    // the stern: its rail round the poop deck and the mooring bitts
    for y in [y0 + 3.0, y1 - 3.0] {
        m.prism(Paint::SteelDark, Vec3::new(x0 + 1.6, y, deck), Vec3::new(x0 + 1.6, y, deck + 0.8), 0.25, 8);
        m.prism(Paint::SteelDark, Vec3::new(x0 + 2.4, y, deck), Vec3::new(x0 + 2.4, y, deck + 0.8), 0.25, 8);
    }
    if !near {
        return;
    }
    // railings: posts every 2.5 m round the deck's edge from the stern to the forecastle, a top and a middle rail
    let rail_plan: Vec<Vec2> =
        hull_plan(x0, y0, beam, bow, x1, 0.25).into_iter().filter(|p| p.x <= fc_x + 1e-3).collect();
    for side in [true, false] {
        let along: Vec<Vec2> = if side {
            vec![rail_plan[0], rail_plan[1], Vec2::new(fc_x, y0 + 0.25)]
        } else {
            vec![rail_plan[rail_plan.len() - 1], rail_plan[rail_plan.len() - 2], Vec2::new(fc_x, y1 - 0.25)]
        };
        for w in along.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = (a.distance(b) / 2.5).ceil().max(1.0) as usize;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                m.bar(Paint::ShipWhite, Vec3::new(p.x, p.y, deck), Vec3::new(p.x, p.y, deck + 1.1), 0.06);
            }
            for h in [0.55, 1.1] {
                m.bar(Paint::ShipWhite, Vec3::new(a.x, a.y, deck + h), Vec3::new(b.x, b.y, deck + h), 0.05);
            }
        }
    }
    // the anchors in their pockets either side of the bow, their hawse pipes; draft marks at the stem and stern
    for side in [-1.0f32, 1.0] {
        let ax = bow + 7.0;
        let half = beam / 2.0 * (1.0 - ((ax - bow) / 20.0).powi(2));
        let ay = mid + side * (half + 0.05);
        let out = side * 0.35;
        m.prism(
            Paint::SteelDark,
            Vec3::new(ax, ay - out, deck - 2.4),
            Vec3::new(ax, ay + out * 0.3, deck - 2.4),
            0.75,
            10,
        );
        m.cuboid(
            Paint::SteelDark,
            Vec3::new(ax - 0.25, ay.min(ay + out), deck - 5.2),
            Vec3::new(ax + 0.25, ay.max(ay + out), deck - 2.6),
        );
        m.cuboid(
            Paint::SteelDark,
            Vec3::new(ax - 1.2, ay.min(ay + out), deck - 5.7),
            Vec3::new(ax + 1.2, ay.max(ay + out), deck - 5.2),
        );
        // the chain running in at the deck
        m.bar(
            Paint::SteelDark,
            Vec3::new(ax, ay - side * 0.3, deck - 1.7),
            Vec3::new(bow - 4.0, mid + side * 5.0, deck + 3.0),
            0.15,
        );
    }
    for x in [bow - 1.5, x0 + 4.0] {
        let y = y0 - 0.005;
        let mut z = water + 0.2;
        while z < 6.0 {
            m.cuboid(Paint::ShipWhite, Vec3::new(x, y - 0.04, z), Vec3::new(x + 0.45, y, z + 0.1));
            z += 1.0;
        }
    }
}

/// The ship's fenders and mooring lines at the east quay: big floating fenders between the quay's face and the
/// ship's side, chained to the coping; the lines run from the ship's ends down to the quay's bollards.
fn moorings(m: &mut ArtMesh) {
    let edge = dims::QUAY_EDGE;
    // from the quay's rubber facing (edge + 1.0) to the ship's side
    let r = (BERTH.0.y - (edge + 1.0)) / 2.0;
    let y = edge + 1.0 + r;
    let z = dims::WATER_Z + 0.35;
    for x in [140.0, 170.0, 200.0, 230.0] {
        m.prism(Paint::Rubber, Vec3::new(x - 1.8, y, z), Vec3::new(x + 1.8, y, z), r, 12);
        for dx in [-1.9, 1.9] {
            m.prism(Paint::SteelDark, Vec3::new(x + dx - 0.12, y, z), Vec3::new(x + dx + 0.12, y, z), 0.25, 8);
            m.bar(Paint::SteelDark, Vec3::new(x + dx, y, z), Vec3::new(x + dx, edge + 0.4, 0.0), 0.06);
        }
    }
    for (sx, bx) in [(127.0, 118.0), (133.0, 126.0), (247.0, 254.0), (252.0, 262.0)] {
        m.bar(Paint::Sand, Vec3::new(sx, BERTH.0.y + 0.2, DECK - 0.4), Vec3::new(bx, edge - 0.9, 0.55), 0.09);
    }
}

/// The quay cranes' land-side and water-side legs (y), the top of the legs and the boom (bottom, top).
pub const STS_LEGS: (f32, f32) = (47.0, 59.5);
pub const STS_LEG_TOP: f32 = 40.0;
/// The scenery sill beams' tops, under the map's walkway gratings (13.45 to 13.6).
pub const SILL_TOP: f32 = 13.45;
pub const STS_BOOM: (f32, f32) = (STS_LEG_TOP + 0.5, STS_LEG_TOP + 4.0);
/// The stretch of boom the trolley runs on (y): from over the quay to over the ship's far rows.
pub const TROLLEY_RUN: (f32, f32) = (49.0, 92.0);

/// A ship-to-shore crane at `cx` on the east apron, its boom out over the ship.
pub(super) fn sts_crane(m: &mut ArtMesh, cx: f32) {
    let (yl, yw) = STS_LEGS;
    let leg_top = STS_LEG_TOP;
    let blue = Paint::StsBlue;
    for dx in [-9.0, 9.0] {
        let x = cx + dx;
        for y in [yl, yw] {
            m.cuboid(blue, Vec3::new(x - 0.8, y - 0.8, 2.2), Vec3::new(x + 0.8, y + 0.8, leg_top));
            // the bogie runs along the rail (the crane travels along the quay, east-west): its frame, four wheels
            // in a row on the rail, their axles across it, and buffers at its ends
            m.cuboid(Paint::SteelDark, Vec3::new(x - 2.4, y - 0.55, 1.15), Vec3::new(x + 2.4, y + 0.55, 2.2));
            for side in [-1.0, 1.0] {
                let (a, b) = ((y + side * 0.3).min(y + side * 0.52), (y + side * 0.3).max(y + side * 0.52));
                m.cuboid(Paint::SteelDark, Vec3::new(x - 2.3, a, 0.5), Vec3::new(x + 2.3, b, 1.15));
            }
            for wx in [-1.65, -0.55, 0.55, 1.65] {
                m.prism(Paint::Steel, Vec3::new(x + wx, y - 0.14, 0.5), Vec3::new(x + wx, y + 0.14, 0.5), 0.43, 12);
                m.prism(Paint::SteelDark, Vec3::new(x + wx, y - 0.3, 0.5), Vec3::new(x + wx, y + 0.3, 0.5), 0.1, 8);
            }
            for bx in [-2.55, 2.4] {
                m.cuboid(Paint::Hazard, Vec3::new(x + bx, y - 0.3, 1.3), Vec3::new(x + bx + 0.15, y + 0.3, 1.9));
            }
            m.cuboid(Paint::Hazard, Vec3::new(x - 0.85, y - 0.85, 2.25), Vec3::new(x + 0.85, y + 0.85, 3.0));
            m.cuboid(Paint::LineYellow, Vec3::new(x - 0.85, y - 0.85, 3.0), Vec3::new(x + 0.85, y + 0.85, 3.6));
        }
        // The leg's inner gusset used to cross the walk at ankle height.
        // Leave the full standing clearance before the diagonal starts.
        for y in [yl, yw] {
            m.cuboid(Paint::SteelDark, Vec3::new(x - 0.825, y - 0.825, 16.18), Vec3::new(x + 0.825, y + 0.825, 16.46));
            for sign in [-1., 1.] {
                let xx = x + sign * 0.812;
                m.bar(Paint::LineYellow, Vec3::new(xx, y - 0.52, 4.0), Vec3::new(xx, y + 0.52, 4.76), 0.142);
                m.bar(Paint::LineYellow, Vec3::new(xx, y - 0.52, 4.54), Vec3::new(xx, y + 0.52, 5.30), 0.142);
            }
        }
        // the sill beams and the portal ties along y
        m.cuboid(blue, Vec3::new(x - 0.7, yl, 12.0), Vec3::new(x + 0.7, yw, SILL_TOP));
        m.cuboid(blue, Vec3::new(x - 0.8, yl - 0.8, leg_top - 2.0), Vec3::new(x + 0.8, yw + 0.8, leg_top));
        m.bar(blue, Vec3::new(x, yl, 16.35), Vec3::new(x, yw, leg_top - 2.0), 0.6);
    }
    for y in [yl, yw] {
        m.cuboid(blue, Vec3::new(cx - 9.0, y - 0.7, 12.0), Vec3::new(cx + 9.0, y + 0.7, SILL_TOP));
        // the portal beams stop short of the middle: the hoist ropes run down between the boom's girders
        for (x0, x1) in [(cx - 9.8, cx - 3.4), (cx + 3.4, cx + 9.8)] {
            m.cuboid(blue, Vec3::new(x0, y - 0.8, leg_top - 2.0), Vec3::new(x1, y + 0.8, leg_top));
        }
    }
    // the boom: two girders from the back-reach out over the water, ties between them
    let (by0, by1) = (26.0, 116.0);
    let (bz0, bz1) = STS_BOOM;
    for dx in [-4.6, 3.4] {
        m.cuboid(blue, Vec3::new(cx + dx, by0, bz0), Vec3::new(cx + dx + 1.2, by1, bz1));
        m.cuboid(Paint::SteelDark, Vec3::new(cx + dx - 0.1, by0, bz0 - 0.3), Vec3::new(cx + dx + 1.3, by1, bz0));
    }
    // saddles carry the girders on the portal beams
    for y in [yl, yw] {
        for dx in [-4.7, 3.3] {
            m.cuboid(
                Paint::Steel,
                Vec3::new(cx + dx, y - 0.6, leg_top - 0.02),
                Vec3::new(cx + dx + 1.4, y + 0.6, bz0 - 0.28),
            );
        }
    }
    // ties between the girders, but not over the trolley's run (its ropes pass between them)
    let (run0, run1) = TROLLEY_RUN;
    let mut y = by0 + 3.0;
    while y < by1 {
        if y + 6.0 < run0 - 2.0 || y > run1 + 2.0 {
            m.bar(blue, Vec3::new(cx - 3.4, y, bz1 - 0.3), Vec3::new(cx + 3.4, y, bz1 - 0.3), 0.4);
            m.bar(blue, Vec3::new(cx - 3.4, y, bz1 - 0.3), Vec3::new(cx + 3.4, y + 6.0, bz1 - 0.3), 0.25);
        }
        y += 6.0;
    }
    // the A-frame and its stays
    let apex = 66.0;
    for dx in [-1.0, 1.0] {
        let foot = Vec3::new(cx + dx * 9.0, yw - 3.0, leg_top);
        let top = Vec3::new(cx + dx * 3.2, yw - 3.0, apex);
        m.bar(blue, foot, top, 1.2);
        m.bar(blue, Vec3::new(cx + dx * 9.0, yl, leg_top), top, 0.9);
        m.bar(Paint::SteelDark, top, Vec3::new(cx + dx * 4.0, by1 - 1.0, bz1), 0.45);
        m.bar(Paint::SteelDark, top, Vec3::new(cx + dx * 4.0, by0 + 1.0, bz1), 0.45);
    }
    m.cuboid(blue, Vec3::new(cx - 4.0, yw - 3.8, apex - 0.6), Vec3::new(cx + 4.0, yw - 2.2, apex + 0.8));
    m.cuboid(Paint::Lamp, Vec3::new(cx - 0.3, yw - 3.3, apex + 0.8), Vec3::new(cx + 0.3, yw - 2.7, apex + 1.4));
    // the machinery house on the back-reach
    m.cuboid(Paint::ShipWhite, Vec3::new(cx - 6.0, by0, bz1), Vec3::new(cx + 6.0, by0 + 11.0, bz1 + 4.6));
    m.cuboid(Paint::SteelDark, Vec3::new(cx - 6.2, by0 - 0.2, bz1 + 4.6), Vec3::new(cx + 6.2, by0 + 11.2, bz1 + 4.9));
    m.cuboid(blue, Vec3::new(cx - 6.05, by0 + 2.0, bz1 + 2.6), Vec3::new(cx + 6.05, by0 + 9.0, bz1 + 3.4));
    // the trolley, its cab, the ropes, the spreader and the boxes it moves are cranes.rs's (they move)
}

/// A tug moored at the west quay.
fn tug(m: &mut ArtMesh) {
    let y0 = dims::QUAY_EDGE + 1.3;
    let (x0, x1) = (-46.0, -30.0);
    let mid = y0 + 2.8;
    let plan = [
        Vec2::new(x1, y0),
        Vec2::new(x0 + 4.0, y0),
        Vec2::new(x0, mid),
        Vec2::new(x0 + 4.0, y0 + 5.6),
        Vec2::new(x1, y0 + 5.6),
    ];
    plan_prism(m, Paint::HullRed, &plan, dims::WATER_Z - 0.5, -0.6, false);
    plan_prism(m, Paint::Rubber, &plan, -0.6, 1.4, false);
    let inner: Vec<Vec2> = plan.iter().map(|p| *p + (Vec2::new((x0 + x1) / 2.0, mid) - *p) * 0.04).collect();
    plan_prism(m, Paint::Deck, &inner, 1.2, 1.4, true);
    m.cuboid(Paint::ShipWhite, Vec3::new(x0 + 6.0, y0 + 1.0, 1.4), Vec3::new(x0 + 11.0, y0 + 4.6, 3.6));
    m.cuboid(Paint::ShipWhite, Vec3::new(x0 + 6.5, y0 + 1.3, 3.6), Vec3::new(x0 + 10.0, y0 + 4.3, 5.6));
    m.cuboid(Paint::Glass, Vec3::new(x0 + 6.45, y0 + 1.25, 4.3), Vec3::new(x0 + 10.05, y0 + 4.35, 5.2));
    m.cuboid(Paint::SteelDark, Vec3::new(x0 + 6.2, y0 + 1.1, 5.6), Vec3::new(x0 + 10.3, y0 + 4.5, 5.75));
    m.cuboid(Paint::Funnel, Vec3::new(x0 + 11.2, mid - 0.6, 1.4), Vec3::new(x0 + 12.4, mid + 0.6, 5.2));
    m.cuboid(Paint::Hazard, Vec3::new(x0 + 11.15, mid - 0.65, 5.2), Vec3::new(x0 + 12.45, mid + 0.65, 5.6));
    for x in [x0 + 5.0, x0 + 8.0, x0 + 11.0, x0 + 14.0] {
        for y in [y0 - 0.15, y0 + 5.75] {
            m.prism(
                Paint::Rubber,
                Vec3::new(x, y, 0.2),
                Vec3::new(x, y + (if y < mid { 0.3 } else { -0.3 }), 0.2),
                0.45,
                10,
            );
        }
    }
    m.bar(Paint::Sand, Vec3::new(x1 - 1.0, y0, 1.4), Vec3::new(-26.0, dims::QUAY_EDGE - 0.9, 0.55), 0.07);
    m.bar(Paint::Sand, Vec3::new(x0 + 3.0, y0, 1.4), Vec3::new(-50.0, dims::QUAY_EDGE - 0.9, 0.55), 0.07);
}

// ---------------------------------------------------------------------------------------------- south of the fence

fn south(m: &mut ArtMesh) {
    // the sheds along the road
    for (k, (x0, paint)) in [(173.0, Paint::Render), (217.0, Paint::Cladding)].into_iter().enumerate() {
        sawtooth_shed(m, Vec2::new(x0, -48.0), Vec2::new(x0 + 38.0, -18.0), 9.0, paint, k as u32);
    }
    office(m, Vec2::new(-62.0, -46.0), Vec2::new(-30.0, -24.0), 4);
    // the trucks on the road drive (traffic.rs)
    // a verge with trees between the sheds and the hill
    quad(m, Paint::Grass, PORT_X.0, PORT_SOUTH, -1.0, -52.0, 0.01);
    quad(m, Paint::Grass, 166.0, PORT_SOUTH, PORT_X.1, -52.0, 0.01);
    let mut x = PORT_X.0 + 6.0;
    while x < PORT_X.1 {
        if (-6.0..167.0).contains(&x) {
            x += 11.0;
            continue;
        }
        tree(
            m,
            Vec3::new(x + hash01(x, 1.0, 3) * 3.0, -55.0 + hash01(x, 2.0, 4) * 3.0, 0.0),
            0.8 + hash01(x, 3.0, 5) * 0.5,
        );
        x += 11.0;
    }
    // the port's perimeter fence on the map's south edge, the berm behind it (`hill_height`) and trees along its top
    // (along the play space stands the retaining wall)
    perimeter_fence(m, PORT_X.0, -1.0, PERIMETER_Y);
    perimeter_fence(m, 166.0, PORT_X.1, PERIMETER_Y);
    let mut x = PORT_X.0 + 4.0;
    while x < PORT_X.1 {
        let (tx, ty) = (x + hash01(x, 7.0, 11) * 4.0, BERM_TREES_Y - hash01(x, 8.0, 12) * 6.0);
        if !(26.0..82.0).contains(&tx) {
            tree(m, Vec3::new(tx, ty, hill_height(tx, ty) - 0.3), 0.9 + hash01(x, 9.0, 13) * 0.6);
        }
        x += 9.0;
    }
}

/// A straight chain-link fence along y: posts every 3 m, the mesh panel, two rails (inside the posts, so no faces
/// meet).
fn perimeter_fence(m: &mut ArtMesh, x0: f32, x1: f32, y: f32) {
    let n = ((x1 - x0) / 3.0).ceil().max(1.0) as usize;
    let step = (x1 - x0) / n as f32;
    for i in 0..=n {
        let x = x0 + step * i as f32;
        m.cuboid(Paint::FencePost, Vec3::new(x - 0.06, y - 0.06, 0.0), Vec3::new(x + 0.06, y + 0.06, 2.55));
    }
    m.cuboid(Paint::Fence, Vec3::new(x0, y - 0.02, 0.1), Vec3::new(x1, y + 0.02, 2.4));
    for z in [0.6, 2.0] {
        m.cuboid(Paint::FencePost, Vec3::new(x0, y - 0.05, z), Vec3::new(x1, y + 0.05, z + 0.08));
    }
}

pub fn sawtooth_shed(m: &mut ArtMesh, a: Vec2, b: Vec2, h: f32, wall: Paint, salt: u32) {
    m.cuboid(Paint::Plinth, Vec3::new(a.x - 0.05, a.y - 0.05, 0.0), Vec3::new(b.x + 0.05, b.y + 0.05, 0.8));
    m.cuboid(wall, Vec3::new(a.x, a.y, 0.8), Vec3::new(b.x, b.y, h));
    m.cuboid(Paint::Trim, Vec3::new(a.x - 0.1, a.y - 0.1, h - 0.5), Vec3::new(b.x + 0.1, b.y + 0.1, h));
    // three sawtooth bays rising to the north, their glazing facing north
    let bays = 3;
    let depth = (b.y - a.y) / bays as f32;
    for i in 0..bays {
        let y0 = a.y + depth * i as f32;
        m.wedge(Paint::Roof, Vec3::new(a.x, y0, h), Vec3::new(b.x, y0 + depth, h + 3.0), Vec3::Y);
        m.cuboid(
            Paint::Skylight,
            Vec3::new(a.x + 0.5, y0 + depth - 0.06, h + 0.4),
            Vec3::new(b.x - 0.5, y0 + depth + 0.02, h + 2.7),
        );
    }
    // loading doors and dock bumpers on the road side
    let n = 4;
    for k in 0..n {
        let x = a.x + (b.x - a.x) * (k as f32 + 0.5) / n as f32;
        m.cuboid(Paint::RollerDoor, Vec3::new(x - 2.4, b.y, 0.8), Vec3::new(x + 2.4, b.y + 0.06, 5.4));
        m.cuboid(Paint::Trim, Vec3::new(x - 2.6, b.y, 5.4), Vec3::new(x + 2.6, b.y + 0.12, 5.6));
        for dx in [-2.6, 2.4] {
            m.cuboid(Paint::Trim, Vec3::new(x + dx, b.y, 0.8), Vec3::new(x + dx + 0.2, b.y + 0.12, 5.4));
        }
        for dx in [-1.6, 1.3] {
            m.cuboid(Paint::Rubber, Vec3::new(x + dx, b.y + 0.06, 0.8), Vec3::new(x + dx + 0.3, b.y + 0.4, 1.4));
        }
    }
    // a band of colour and the shed's number board
    let c = Paint::Box((salt % 8) as u8);
    m.cuboid(c, Vec3::new(a.x - 0.08, b.y, h - 1.5), Vec3::new(b.x + 0.08, b.y + 0.1, h - 0.5));
    m.cuboid(Paint::LineWhite, Vec3::new(a.x + 2.0, b.y + 0.1, h - 1.35), Vec3::new(a.x + 5.0, b.y + 0.14, h - 0.65));
}

fn office(m: &mut ArtMesh, a: Vec2, b: Vec2, storeys: usize) {
    let fh = 3.6;
    let h = fh * storeys as f32;
    m.cuboid(Paint::Render, Vec3::new(a.x, a.y, 0.0), Vec3::new(b.x, b.y, h));
    for s in 0..storeys {
        let z = s as f32 * fh + 1.0;
        m.cuboid(Paint::Glass, Vec3::new(a.x + 0.8, b.y, z), Vec3::new(b.x - 0.8, b.y + 0.06, z + 1.8));
        m.cuboid(Paint::Glass, Vec3::new(b.x, a.y + 0.8, z), Vec3::new(b.x + 0.06, b.y - 0.8, z + 1.8));
        m.cuboid(Paint::Glass, Vec3::new(a.x - 0.06, a.y + 0.8, z), Vec3::new(a.x, b.y - 0.8, z + 1.8));
        m.cuboid(Paint::Trim, Vec3::new(a.x - 0.15, a.y - 0.15, z + 2.4), Vec3::new(b.x + 0.15, b.y + 0.15, z + 2.6));
    }
    m.cuboid(Paint::SignTeal, Vec3::new(a.x - 0.1, a.y - 0.1, h), Vec3::new(b.x + 0.1, b.y + 0.1, h + 1.0));
    m.cuboid(Paint::SteelDark, Vec3::new(a.x + 4.0, a.y + 4.0, h), Vec3::new(a.x + 9.0, a.y + 8.0, h + 2.2));
    m.cuboid(Paint::SteelDark, Vec3::new(b.x - 9.0, a.y + 5.0, h), Vec3::new(b.x - 5.0, a.y + 9.0, h + 1.6));
    // the entrance canopy
    let cx = (a.x + b.x) / 2.0;
    m.cuboid(Paint::Trim, Vec3::new(cx - 3.0, b.y, 3.0), Vec3::new(cx + 3.0, b.y + 2.5, 3.3));
    for dx in [-2.8, 2.8] {
        m.bar(Paint::Steel, Vec3::new(cx + dx, b.y + 2.3, 0.0), Vec3::new(cx + dx, b.y + 2.3, 3.0), 0.15);
    }
    m.cuboid(Paint::Door, Vec3::new(cx - 1.2, b.y, 0.0), Vec3::new(cx + 1.2, b.y + 0.06, 2.6));
}

/// A rounded, low-poly tree: a trunk and two crowns.
fn tree(m: &mut ArtMesh, at: Vec3, s: f32) {
    if let Some(stands) = &mut m.stands {
        let (kind, turn) = (hash01(at.x, at.y, 71), hash01(at.y, at.x, 72) * std::f32::consts::TAU);
        // blossom only by the town, the tall ones up the hill and along the fences
        let name = match kind {
            k if k < 0.36 => "TreeBroad",
            k if k < 0.70 => "TreeWide",
            k if k > 0.90 && s < 1.55 => "TreeBlossom",
            _ => "TreeTall",
        };
        stands.push((name, at, s, turn));
        return;
    }
    m.frustum(Paint::Trunk, at, at + Vec3::Z * 2.2 * s, 0.22 * s, 0.16 * s, 6);
    m.frustum(Paint::Leaf, at + Vec3::Z * 1.8 * s, at + Vec3::Z * 4.2 * s, 1.9 * s, 1.1 * s, 7);
    m.frustum(Paint::Leaf, at + Vec3::Z * 4.2 * s, at + Vec3::Z * 5.9 * s, 1.1 * s, 0.0, 7);
}

// ---------------------------------------------------------------------------------------------- the hill and the town

/// The hill's height above the sea at (x, y), south of the port.
pub fn hill_height(x: f32, y: f32) -> f32 {
    let d = (PORT_SOUTH - y).max(0.0);
    let rise = 58.0 * smooth(d / 460.0);
    let waves = 7.0 * (x * 0.011 + 1.3).sin() * (y * 0.015 + 0.4).sin() + 3.0 * (x * 0.029 + y * 0.021).sin();
    let port = x > PORT_X.0 - 30.0 && x < PORT_X.1 + 30.0;
    // beside the port the hill runs down to beaches; behind it, it starts at the verge
    let shore = if port { 0.0 } else { -2.2 + d * 0.05 };
    let near = smooth((d / 40.0).min(1.0));
    // behind the port a grassed berm rises right past the perimeter fence, so the land beyond reads as out of bounds
    // (it was a bare strip of beach at sea level)
    let berm = if port { BERM.0 * smooth(d / BERM.1) } else { 0.0 };
    // along the play space it starts at the top of the retaining wall
    let held = if (-0.5..160.5).contains(&x) { WALL_TOP } else { 0.0 };
    (shore + (rise + waves * near).max(0.0) * near).max(shore).max(berm).max(held)
}

/// The hill's foot behind the retaining wall.
const WALL_TOP: f32 = 2.95;

/// The berm behind the port's perimeter fence: its height (m) and how far back it reaches it (m, one hill cell).
const BERM: (f32, f32) = (4.0, 20.0);
/// The perimeter fence along the port's south edge, a hair outside the map's south bound, and the berm's tree row.
const PERIMETER_Y: f32 = PORT_SOUTH - 0.3;
const BERM_TREES_Y: f32 = PORT_SOUTH - 22.0;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hills(m: &mut ArtMesh) {
    let cell = 20.0;
    let (x0, x1) = (-760.0, 860.0);
    let (y0, y1) = (-760.0, PORT_SOUTH);
    let nx = ((x1 - x0) / cell) as usize;
    let ny = ((y1 - y0) / cell) as usize;
    let p = |i: usize, j: usize| {
        let x = x0 + i as f32 * cell;
        let y = y0 + j as f32 * cell;
        Vec3::new(x, y, hill_height(x, y))
    };
    for i in 0..nx {
        for j in 0..ny {
            let (cx, cy) = (x0 + i as f32 * cell, y0 + j as f32 * cell);
            if cx >= TOWN.x0 && cx < TOWN.x1 && cy >= TOWN.y0 && cy < TOWN.y1 {
                continue;
            }
            let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
            for tri in [[a, b, c], [a, c, d]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                let n = if n.z < 0.0 { -n } else { n };
                let h = (tri[0].z + tri[1].z + tri[2].z) / 3.0;
                let paint = if h < 0.8 {
                    Paint::Sand
                } else if h > 46.0 || n.z < 0.72 {
                    Paint::Rock
                } else {
                    Paint::Grass
                };
                m.poly(paint, &tri, n);
            }
        }
    }
    town_ground(m);
    // the town: printed homes on the slope, facing the port, and trees among them
    let mut k = 0u32;
    let mut placed: Vec<Vec2> = Vec::new();
    while placed.len() < 46 && k < 600 {
        k += 1;
        let x = -260.0 + hash01(k as f32, 1.0, 31) * 620.0;
        let y = -100.0 - hash01(k as f32, 2.0, 32) * 230.0;
        let c = Vec2::new(x, y);
        if placed.iter().any(|q| q.distance(c) < 22.0) || ((22.0..86.0).contains(&x) && y > -112.0) {
            continue;
        }
        let h = hill_height(x, y);
        let slope = (hill_height(x + 6.0, y) - hill_height(x - 6.0, y)).abs()
            + (hill_height(x, y + 6.0) - hill_height(x, y - 6.0)).abs();
        if !(2.0..44.0).contains(&h) || slope > 6.0 {
            continue;
        }
        placed.push(c);
        home(m, Vec3::new(x, y, h - 1.0), k);
        for t in 0..2 {
            let tx = x + (hash01(x, y, t + 40) - 0.5) * 20.0;
            let ty = y - 8.0 - hash01(x, y, t + 50) * 6.0;
            tree(m, Vec3::new(tx, ty, hill_height(tx, ty) - 0.3), 1.0 + hash01(tx, ty, 9) * 0.6);
        }
    }
    // scattered trees on the upper slopes
    for i in 0..140u32 {
        let x = -700.0 + hash01(i as f32, 5.0, 61) * 1500.0;
        let y = -120.0 - hash01(i as f32, 6.0, 62) * 600.0;
        let h = hill_height(x, y);
        if h > 1.5 && h < 50.0 {
            tree(m, Vec3::new(x, y, h - 0.3), 1.4 + hash01(x, y, 63) * 1.2);
        }
    }
}

/// The hill's cells the Town Steps are cut into.
const TOWN: Rect = Rect::new(20.0, -100.0, 80.0, -60.0);

/// The hill round the Town Steps on a finer grid: level with its neighbours at the cells' edge, down to the garden
/// walls' tops at the site's.
fn town_ground(m: &mut ArtMesh) {
    let (cell, big) = (4.0, 20.0);
    let site = layout::town::SITE;
    let coarse = |x: f32, y: f32| {
        // the coarse grid's own two triangles, so the edges meet
        let (gx, gy) = ((x / big).floor().min(3.0) * big, (y / big).floor().min(-4.0) * big);
        let (u, v) = ((x - gx) / big, (y - gy) / big);
        let h = |i: f32, j: f32| hill_height(gx + i * big, gy + j * big);
        let (a, b, c, d) = (h(0.0, 0.0), h(1.0, 0.0), h(1.0, 1.0), h(0.0, 1.0));
        if u >= v { a + (b - a) * u + (c - b) * v } else { a + (c - d) * u + (d - a) * v }
    };
    let height = |x: f32, y: f32| {
        let h = coarse(x, y);
        let off = (site.x0 - x).max(x - site.x1).max(site.y0 - y).max(0.0);
        if off > 7.0 {
            return h;
        }
        // the garden walls' tops: lower beside the terraces, higher beside the square
        let wall = if y > -73.0 { layout::town::TERRACE_Z + 1.9 } else { layout::town::SQUARE_Z + 1.9 };
        h + (wall - h) * (1.0 - off / 8.0)
    };
    let (nx, ny) = ((TOWN.x1 - TOWN.x0) / cell, (TOWN.y1 - TOWN.y0) / cell);
    for i in 0..nx as usize {
        for j in 0..ny as usize {
            let (x, y) = (TOWN.x0 + i as f32 * cell, TOWN.y0 + j as f32 * cell);
            if x >= site.x0 - 0.1 && x < site.x1 - 0.1 && y >= site.y0 - 0.1 {
                continue;
            }
            let p = |dx: f32, dy: f32| {
                let (x, y) = (x + dx * cell, y + dy * cell);
                Vec3::new(x, y, height(x, y))
            };
            let (a, b, c, d) = (p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0));
            for tri in [[a, b, c], [a, c, d]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                m.poly(Paint::Grass, &tri, if n.z < 0.0 { -n } else { n });
            }
        }
    }
    for (x, y, s) in
        [(26.0, -70.0, 1.1), (30.0, -84.0, 1.4), (77.0, -72.0, 1.2), (76.0, -88.0, 1.3), (50.0, -97.0, 1.5)]
    {
        tree(m, Vec3::new(x, y, height(x, y) - 0.2), s);
    }
}

/// A colony home: rounded printed walls (a soft octagon in plan), a flat roof with a coloured lip, a terrace.
fn home(m: &mut ArtMesh, base: Vec3, salt: u32) {
    let (w, d) = (7.0 + hash01(base.x, base.y, salt) * 4.0, 6.0 + hash01(base.y, base.x, salt) * 3.0);
    let storeys = if hash01(base.x, base.y, salt + 1) < 0.5 { 1.0 } else { 2.0 };
    let h = 1.0 + 3.1 * storeys;
    let cut = 1.2;
    let (x0, x1, y0, y1) = (base.x - w / 2.0, base.x + w / 2.0, base.y - d / 2.0, base.y + d / 2.0);
    let plan = [
        Vec2::new(x0 + cut, y0),
        Vec2::new(x1 - cut, y0),
        Vec2::new(x1, y0 + cut),
        Vec2::new(x1, y1 - cut),
        Vec2::new(x1 - cut, y1),
        Vec2::new(x0 + cut, y1),
        Vec2::new(x0, y1 - cut),
        Vec2::new(x0, y0 + cut),
    ];
    plan_prism(m, Paint::HouseCream, &plan, base.z, base.z + h, true);
    let roof = if hash01(base.x, base.y, salt + 2) < 0.5 { Paint::RoofTeal } else { Paint::RoofTerracotta };
    let lip: Vec<Vec2> = plan.iter().map(|p| *p + (*p - Vec2::new(base.x, base.y)).normalize_or_zero() * 0.3).collect();
    plan_prism(m, roof, &lip, base.z + h, base.z + h + 0.45, true);
    // windows on the north face (toward the port) and a door
    for s in 0..storeys as usize {
        let z = base.z + 1.0 + s as f32 * 3.1 + 0.9;
        for k in [0.3, 0.7] {
            let x = x0 + w * k;
            m.cuboid(Paint::Glass, Vec3::new(x - 0.8, y1, z), Vec3::new(x + 0.8, y1 + 0.06, z + 1.3));
        }
    }
    m.cuboid(Paint::Door, Vec3::new(base.x - 0.5, y1, base.z + 1.0), Vec3::new(base.x + 0.5, y1 + 0.06, base.z + 3.1));
    m.cuboid(Paint::Plinth, Vec3::new(x0 - 0.5, y1, base.z), Vec3::new(x1 + 0.5, y1 + 2.5, base.z + 1.0));
}

// ---------------------------------------------------------------------------------------------- the sea

fn sea(m: &mut ArtMesh) {
    let w = dims::WATER_Z;
    let r = 4500.0;
    // open over Berth 0's pit
    let [x0, y0, x1, y1] = layout::areas::PIT_BOX;
    for s in Rect::new(-r, -r, r, r).subtract(&Rect::new(x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0)) {
        quad(m, Paint::Water, s.x0, s.y0, s.x1, s.y1, w);
    }
    moorings(m);
    // breakwaters with a lighthouse and a beacon at the harbour mouth
    for (a, b) in
        [(Vec2::new(-360.0, 150.0), Vec2::new(-120.0, 270.0)), (Vec2::new(420.0, 170.0), Vec2::new(190.0, 275.0))]
    {
        let n = 14;
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            let p0 = a.lerp(b, t0);
            let p1 = a.lerp(b, t1);
            let k = hash01(p0.x, p0.y, 70);
            m.bar(Paint::Rock, Vec3::new(p0.x, p0.y, w - 3.0), Vec3::new(p1.x, p1.y, w - 3.0 + k * 0.8), 9.0 + k * 2.0);
            m.bar(Paint::Concrete, Vec3::new(p0.x, p0.y, w + 2.6), Vec3::new(p1.x, p1.y, w + 2.6), 3.2);
        }
    }
    lighthouse(m, Vec3::new(-120.0, 270.0, w + 4.2), 24.0);
    m.frustum(Paint::SignTeal, Vec3::new(190.0, 275.0, w + 4.2), Vec3::new(190.0, 275.0, w + 13.0), 1.6, 1.1, 8);
    m.frustum(Paint::Lamp, Vec3::new(190.0, 275.0, w + 13.0), Vec3::new(190.0, 275.0, w + 14.0), 0.8, 0.8, 8);
    // buoys marking the channel
    for (x, y, paint) in [
        (-40.0, 140.0, Paint::HullRed),
        (-10.0, 210.0, Paint::HullRed),
        (110.0, 150.0, Paint::SignTeal),
        (140.0, 215.0, Paint::SignTeal),
    ] {
        m.frustum(paint, Vec3::new(x, y, w - 0.3), Vec3::new(x, y, w + 1.6), 1.0, 0.7, 8);
        m.frustum(paint, Vec3::new(x, y, w + 1.6), Vec3::new(x, y, w + 3.4), 0.45, 0.0, 6);
    }
    // islands on the horizon, each with a beach and a shoal round it
    for (i, (x, y, r, h)) in [
        (-430.0, 470.0, 110.0, 24.0),
        (240.0, 640.0, 170.0, 38.0),
        (690.0, 400.0, 90.0, 16.0),
        (-640.0, 520.0, 200.0, 58.0),
        (-90.0, 820.0, 210.0, 34.0),
        (560.0, 700.0, 140.0, 46.0),
    ]
    .into_iter()
    .enumerate()
    {
        island(m, Vec3::new(x, y, w), r, h, i as u32);
    }
}

fn lighthouse(m: &mut ArtMesh, base: Vec3, h: f32) {
    m.frustum(Paint::Concrete, base - Vec3::Z * 0.5, base + Vec3::Z * 1.2, 4.2, 4.0, 10);
    let bands = 6;
    for k in 0..bands {
        let z0 = base.z + 1.2 + (h - 1.2) * k as f32 / bands as f32;
        let z1 = base.z + 1.2 + (h - 1.2) * (k + 1) as f32 / bands as f32;
        let r0 = 3.0 - 1.0 * k as f32 / bands as f32;
        let r1 = 3.0 - 1.0 * (k + 1) as f32 / bands as f32;
        let paint = if k % 2 == 0 { Paint::ShipWhite } else { Paint::HullRed };
        m.frustum(paint, Vec3::new(base.x, base.y, z0), Vec3::new(base.x, base.y, z1), r0, r1, 10);
    }
    let top = base.z + h;
    m.frustum(Paint::SteelDark, Vec3::new(base.x, base.y, top), Vec3::new(base.x, base.y, top + 0.4), 2.7, 2.7, 10);
    m.frustum(Paint::Lamp, Vec3::new(base.x, base.y, top + 0.4), Vec3::new(base.x, base.y, top + 2.6), 1.5, 1.5, 10);
    m.frustum(Paint::HullRed, Vec3::new(base.x, base.y, top + 2.6), Vec3::new(base.x, base.y, top + 4.4), 2.0, 0.2, 10);
}

fn island(m: &mut ArtMesh, c: Vec3, r: f32, h: f32, salt: u32) {
    m.frustum(Paint::Shoal, c - Vec3::Z * 0.4, c + Vec3::Z * 0.02, r * 1.45, r * 1.4, 14);
    m.frustum(Paint::Sand, c - Vec3::Z * 0.4, c + Vec3::Z * 1.6, r * 1.02, r * 0.94, 12);
    let z1 = c.z + 1.6;
    m.frustum(Paint::Grass, Vec3::new(c.x, c.y, z1), Vec3::new(c.x, c.y, z1 + h * 0.6), r * 0.9, r * 0.5, 11);
    m.frustum(Paint::Grass, Vec3::new(c.x, c.y, z1 + h * 0.6), Vec3::new(c.x, c.y, z1 + h), r * 0.5, r * 0.16, 9);
    let off = Vec2::new(hash01(c.x, c.y, salt) - 0.5, hash01(c.y, c.x, salt) - 0.5) * r * 0.5;
    m.frustum(
        Paint::Rock,
        Vec3::new(c.x + off.x, c.y + off.y, z1),
        Vec3::new(c.x + off.x, c.y + off.y, z1 + h * 0.75),
        r * 0.32,
        r * 0.08,
        7,
    );
    // a few trees round the shoulder
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU + salt as f32;
        let p = Vec2::new(c.x, c.y) + Vec2::new(a.cos(), a.sin()) * r * 0.7;
        tree(m, Vec3::new(p.x, p.y, z1 + h * 0.25), 2.0 + hash01(p.x, p.y, 3));
    }
}
