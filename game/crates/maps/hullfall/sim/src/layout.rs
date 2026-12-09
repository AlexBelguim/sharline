//! HULLFALL's layout numbers (design/maps/colony_wreck/MAP.md and `src/layout.py`), in the design frame: metres,
//! x east, y north, z up, origin at the play area's south-west corner.
//!
//! The impact scar runs from its first touch at [`S0`] toward the south-west: `s` is metres along its bearing, `t`
//! metres across from its middle, positive to its south-east side ([`q`], [`st`]). Its middle is not a straight line
//! (DIRECTION_LOG 73): it swings out between the hull sections ([`BENDS`], [`bend`]), where what slid on slewed, and
//! is straight along each section, so the sections' own frames are the straight one's ([`scar`]). Everything on the
//! wreck is placed in (s, t); what lies between the sections takes its frame from [`scar_at`].

use super::geom::Frame;
use glam::{Vec2, Vec3};

/// The play area (x0, y0, x1, y1).
pub const AREA: (f32, f32, f32, f32) = (0.0, 0.0, 1000.0, 800.0);
/// Players cannot jet above this (a clip).
pub const CEILING: f32 = 60.0;
/// Falling below this kills (the river bed is at -12.5).
pub const KILL_Z: f32 = -40.0;

/// The scar's first touch.
pub const S0: Vec2 = Vec2::new(870.0, 640.0);
/// Along the scar (toward the south-west), unnormalised as `layout.py` has it.
const D_RAW: Vec2 = Vec2::new(-0.829, -0.559);

/// The unit vector along the scar.
pub fn d() -> Vec2 {
    D_RAW.normalize()
}

/// The unit vector across the scar (toward its south-east side).
pub fn n() -> Vec2 {
    let d = d();
    Vec2::new(-d.y, d.x)
}

/// The straight frame along the scar's bearing: `u` along s, `v` along t, `w` up, origin at the first touch at
/// height 0. The scar's own frame wherever it does not bend: along every hull section.
pub fn scar() -> Frame {
    let (d, n) = (d(), n());
    Frame { o: Vec3::new(S0.x, S0.y, 0.0), u: Vec3::new(d.x, d.y, 0.0), v: Vec3::new(n.x, n.y, 0.0), w: Vec3::Z }
}

/// The scar's bends: from s, to s, and how far its middle swings to the south-east at the bend's middle (m). One in
/// the Ember Field, where the holds slewed south-east as the waist tore; one the other way in the Furrow, where the
/// Bow ran on alone. None along a hull section.
pub const BENDS: [(f32, f32, f32); 2] = [(110.0, 247.0, 13.0), (436.0, 552.0, -10.0)];

/// How far the scar's middle is off its straight bearing at `s` (m, positive to the south-east).
pub fn bend(s: f32) -> f32 {
    BENDS
        .iter()
        .filter(|b| s > b.0 && s < b.1)
        .map(|&(a, b, out)| out * (std::f32::consts::PI * (s - a) / (b - a)).sin().powi(2))
        .sum()
}

/// The slope of [`bend`] (m per m along s).
pub fn bend_slope(s: f32) -> f32 {
    use std::f32::consts::PI;
    BENDS
        .iter()
        .filter(|b| s > b.0 && s < b.1)
        .map(|&(a, b, out)| out * PI / (b - a) * (2.0 * PI * (s - a) / (b - a)).sin())
        .sum()
}

/// Which side is the outside of the scar's curve at `s`: 1 where it curves away from the south-east side (the earth
/// was ploughed out that way), -1 the other way, 0 where it runs straight; and in between.
pub fn bend_outside(s: f32) -> f32 {
    use std::f32::consts::PI;
    BENDS
        .iter()
        .filter(|b| s > b.0 && s < b.1)
        .map(|&(a, b, out)| -out.signum() * (2.0 * PI * (s - a) / (b - a)).cos())
        .sum()
}

/// The scar's own frame at `s`: origin on its middle at height 0, `u` along it there, `v` across, `w` up. What lies
/// between the hull sections (thrown pieces, debris) is placed in it, so it lies with the scar's line.
pub fn scar_at(s: f32) -> Frame {
    let u = (d() + n() * bend_slope(s)).normalize();
    Frame { o: q(s, 0.0).extend(0.0), u: u.extend(0.0), v: Vec2::new(-u.y, u.x).extend(0.0), w: Vec3::Z }
}

/// The point `s` metres along the scar and `t` across from its middle.
pub fn q(s: f32, t: f32) -> Vec2 {
    S0 + d() * s + n() * (t + bend(s))
}

/// The point at (s, t) at height z.
pub fn q3(s: f32, t: f32, z: f32) -> Vec3 {
    q(s, t).extend(z)
}

/// The inverse of [`q`].
pub fn st(p: Vec2) -> (f32, f32) {
    let r = p - S0;
    let s = r.dot(d());
    (s, r.dot(n()) - bend(s))
}

// ---------------------------------------------------------------- the scar

/// The scar's half width (to the crest of its berm) along s.
pub const SCAR_W: [(f32, f32); 7] =
    [(0.0, 10.0), (40.0, 26.0), (110.0, 30.0), (250.0, 28.0), (440.0, 34.0), (560.0, 32.0), (650.0, 32.0)];
/// The scar floor's height along s: shallow at the first touch, -4 along the holds, -6 in the Furrow, rising to the
/// rim lip under the Bow. Deeper where a section struck: the pit the waist's tanks blew in the Ember Field, with the
/// earth the holds pushed up ahead of it; the Furrow deepest where the neck dug in.
pub const SCAR_FLOOR: [(f32, f32); 14] = [
    (0.0, 0.0),
    (40.0, -4.0),
    (118.0, -4.0),
    (160.0, -5.2),
    (196.0, -4.6),
    (226.0, -3.4),
    (247.0, -4.0),
    (430.0, -4.0),
    (450.0, -6.0),
    (482.0, -7.2),
    (520.0, -6.0),
    (560.0, -6.0),
    (600.0, -4.4),
    (640.0, -2.4),
];
/// The berms either side of the scar.
pub const BERM_Z: f32 = 3.0;
/// The run of the scar's walls (floor to berm crest).
pub const WALL_RUN: f32 = 11.0;
/// The berm's fall outside the crest.
pub const BERM_FALL: f32 = 12.0;

fn lerp_table(table: &[(f32, f32)], x: f32) -> f32 {
    if x <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    table[table.len() - 1].1
}

/// The scar's half width as drawn in the plan (to the crest of its berm); each side's own edge is ragged about it
/// ([`scar_edge`]).
pub fn scar_w(s: f32) -> f32 {
    lerp_table(&SCAR_W, s)
}

/// A steady 0..1 wander along a line (a few crossed waves), for edges and crests that must not run ruler-straight.
pub fn wander(x: f32, salt: f32) -> f32 {
    let a = (x / 19.0 + salt * 3.1).sin();
    let b = (x / 7.3 + salt * 5.7 + 1.3 * (x / 31.0 + salt).sin()).sin();
    let c = (x / 43.0 - salt * 2.3).sin();
    (0.5 + 0.22 * a + 0.13 * b + 0.15 * c).clamp(0.0, 1.0)
}

/// One side's own half width to the crest of its berm at `s` (`side`: -1 north-west, 1 south-east): the plan's,
/// torn ragged (a little in here, some metres out there), and narrow where the scar starts.
pub fn scar_edge(s: f32, side: f32) -> f32 {
    let rag = -1.5 + 6.5 * wander(s, if side < 0.0 { 0.37 } else { 1.91 });
    scar_w(s) + rag * ((s - 8.0) / 40.0).clamp(0.0, 1.0)
}

pub fn scar_floor(s: f32) -> f32 {
    lerp_table(&SCAR_FLOOR, s)
}

/// The scar floor's half width.
pub fn scar_floor_hw(s: f32) -> f32 {
    (scar_w(s) - WALL_RUN).max(2.0)
}

// ---------------------------------------------------------------- the wreck's sections

/// The four hull sections (s0, s1, t0, t1) and the zones along the scar.
pub const TAIL: (f32, f32, f32, f32) = (30.0, 105.0, -22.0, 22.0);
pub const AFT: (f32, f32, f32, f32) = (250.0, 335.0, -15.0, 15.0);
pub const FORE: (f32, f32, f32, f32) = (349.0, 434.0, -13.0, 17.0);
pub const BOW: (f32, f32, f32, f32) = (560.0, 649.0, -16.0, 16.0);
pub const EMBER: (f32, f32) = (110.0, 245.0);
pub const FURROW: (f32, f32) = (434.0, 560.0);

// ---------------------------------------------------------------- the river gorge

/// The gorge's half width to the foot of its cliffs and to their top.
pub const GORGE_FLOOR_HW: f32 = 16.0;
pub const GORGE_RIM_HW: f32 = 17.0;
pub const GORGE_FLOOR_Z: f32 = -12.0;
pub const RIVER_BED_Z: f32 = -12.5;
/// The water's surface (a visual layer over the gravel: waded, as loud as a sprint).
pub const WATER_Z: f32 = -11.8;
/// The river's bed half width.
pub const RIVER_HW: f32 = 5.0;
/// Where the river crosses the scar: the Anvil stands in it, and the gorge runs square to the scar there.
pub const ANVIL_S: f32 = 663.0;

/// The river's centre line, north to south (`layout.py`'s, bent square to the scar where the Bow hangs over it).
pub fn river() -> Vec<Vec2> {
    let mut v = vec![Vec2::new(200.0, 800.0), Vec2::new(235.0, 640.0), Vec2::new(265.0, 470.0)];
    v.extend([q(ANVIL_S, -35.0), q(ANVIL_S, 0.0), q(ANVIL_S, 35.0)]);
    v.extend([Vec2::new(360.0, 190.0), Vec2::new(420.0, 100.0), Vec2::new(455.0, 0.0)]);
    // the ends run on past the play area
    let (a, b) = (v[0], v[1]);
    v.insert(0, a + (a - b).normalize() * 60.0);
    let (a, b) = (v[v.len() - 1], v[v.len() - 2]);
    v.push(a + (a - b).normalize() * 60.0);
    v
}

/// Distance from `p` to the river's centre line, and the nearest point on it.
pub fn river_dist(river: &[Vec2], p: Vec2) -> (f32, Vec2) {
    let mut best = (f32::INFINITY, p);
    for w in river.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let k = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let c = a + ab * k;
        let d = p.distance(c);
        if d < best.0 {
            best = (d, c);
        }
    }
    best
}

/// The river's x at height `y` (north-south), for "which bank" questions.
pub fn river_x(river: &[Vec2], y: f32) -> f32 {
    for w in river.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (b.y..=a.y).contains(&y) {
            return a.x + (b.x - a.x) * (a.y - y) / (a.y - b.y);
        }
    }
    river[river.len() - 1].x
}

/// Whether `p` is on the west bank.
pub fn west_bank(river: &[Vec2], p: Vec2) -> bool {
    p.x < river_x(river, p.y)
}

/// A crossing of the gorge: its middle over the river, the unit direction across, its half length and half width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    pub mid: Vec2,
    pub across: Vec2,
    pub half_len: f32,
    pub half_w: f32,
}

/// The two bridges: the Gorge Footbridge (north) and the Logging Bridge (south).
pub fn bridges() -> [Crossing; 2] {
    let r = river();
    let make = |y: f32, half_w: f32| {
        let x = river_x(&r, y);
        let mid = Vec2::new(x, y);
        let (_, c) = river_dist(&r, mid + Vec2::new(0.0, 1.0));
        let (_, c2) = river_dist(&r, mid - Vec2::new(0.0, 1.0));
        let along = (c - c2).normalize();
        let across = Vec2::new(-along.y, along.x);
        let across = if across.x < 0.0 { -across } else { across };
        Crossing { mid, across, half_len: GORGE_RIM_HW + 3.0, half_w }
    };
    [make(610.0, 1.2), make(108.0, 3.2)]
}

// ---------------------------------------------------------------- the Listener's crater

/// The crater's middle: q(391.5, 120).
pub fn crater() -> Vec2 {
    q(391.5, 120.0)
}
pub const CRATER_FLOOR_R: f32 = 20.0;
pub const CRATER_RIM_R: f32 = 35.0;
pub const CRATER_OUT_R: f32 = 46.0;
pub const CRATER_FLOOR_Z: f32 = -6.0;
/// The crest of the rim: the inner slope rises at 28 degrees from the floor's edge.
pub fn crater_rim_z() -> f32 {
    CRATER_FLOOR_Z + (CRATER_RIM_R - CRATER_FLOOR_R) * 28f32.to_radians().tan()
}
/// The recovery crew's cut through the rim on the south side: its half width.
pub const CRATER_CUT_HW: f32 = 4.0;

// ---------------------------------------------------------------- the ridge

/// The north ridge's crest height and where it rises (y).
pub const RIDGE_Z: f32 = 24.0;
pub const RIDGE_Y: (f32, f32) = (615.0, 745.0);

// ---------------------------------------------------------------- places (design x, y)

pub const CAMP: Vec2 = Vec2::new(540.0, 600.0);
pub const LOOKOUT: Vec2 = Vec2::new(430.0, 735.0);
pub const MAST: Vec2 = Vec2::new(700.0, 762.0);
pub const Z4_SPUR: Vec2 = Vec2::new(652.0, 702.0);
pub const PINEWATCH: Vec2 = Vec2::new(905.0, 430.0);
pub const SAWMILL: Vec2 = Vec2::new(485.0, 135.0);
pub const LIFEBOAT: Vec2 = Vec2::new(742.0, 196.0);
pub const RANGER: Vec2 = Vec2::new(118.0, 520.0);
pub const LANDING: Vec2 = Vec2::new(58.0, 198.0);
pub const DISH: Vec2 = Vec2::new(976.0, 118.0);
pub const POD_STRAY: Vec2 = Vec2::new(660.0, 690.0);
pub const FIN_STRAY: Vec2 = Vec2::new(300.0, 470.0);

/// The roads and tracks (STORY_LAYOUT 8.1; `story.ron`): name, points. The claim's in use, the district's old ones
/// eleven winters unused ([`crate::story::Road::used`]).
pub fn roads() -> Vec<(&'static str, Vec<Vec2>)> {
    crate::story::Story::get().roads.iter().map(|r| (r.name.as_str(), crate::story::line(&r.line))).collect()
}

/// The half width of a road in use (m); each road's own is its `width_m`.
pub const ROAD_HW: f32 = 3.0;

/// Distance from `p` to a polyline.
pub fn polyline_dist(pts: &[Vec2], p: Vec2) -> f32 {
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let k = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
            p.distance(a + ab * k)
        })
        .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scar_frame_matches_layout_py() {
        // layout.py's q(663, 0) and the Lantern (now the Listener) at q(391.5, 120)
        let a = q(663.0, 0.0);
        assert!(a.distance(Vec2::new(320.3, 269.3)) < 0.5, "{a}");
        let c = crater();
        assert!(c.distance(Vec2::new(612.5, 321.6)) < 0.5, "{c}");
        let (s, t) = st(q(123.0, -45.0));
        assert!((s - 123.0).abs() < 1e-3 && (t + 45.0).abs() < 1e-3);
        let f = scar();
        assert!((f.u.cross(f.v) - f.w).length() < 1e-5, "right-handed");
    }

    #[test]
    fn the_gorge_crosses_the_scar_square_at_the_anvil() {
        let r = river();
        let (d, _) = river_dist(&r, q(ANVIL_S, 0.0));
        assert!(d < 0.01);
        // the east rim is just past the Bow's pivot (s 645)
        let (d, _) = river_dist(&r, q(646.0, 0.0));
        assert!((d - GORGE_RIM_HW).abs() < 0.1, "{d}");
        for t in [-16.0, 16.0] {
            let (d, _) = river_dist(&r, q(646.0, t));
            assert!((d - GORGE_RIM_HW).abs() < 0.3, "{t}: {d}");
        }
        assert!(west_bank(&r, Vec2::new(58.0, 198.0)) && !west_bank(&r, Vec2::new(976.0, 118.0)));
    }
}
