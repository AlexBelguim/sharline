//! What lies beyond SKYFOOT's bounds (never walked, no collision, no shadows): the ochre plateau running on to the
//! horizon, the Rim's escarpment and the lower terrace carrying on south and west with more of Spindle on it, the
//! reservoir stretching north, flat-topped savanna trees, and banded mesas on the skyline.
//!
//! The Rim runs on past the site as the same rock ([`far_rim`], DIRECTION_LOG 74): its lip wanders off from where
//! the site's lip ends, in long bends and the site's own bays and spurs, with the same beds in its face
//! (`relief::beds`) and scree against its foot.

use super::kit::EARTH;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_plumb_line::layout::{LOWER_Z, SITE_BOUNDS, WATER_Z};
use vetf_map_plumb_line::terrain::{self, smoothstep, value_noise};

/// How far the far ground runs out from the site: past the sky dome (2400 m round the camera) from anywhere on it,
/// so the ground never ends inside the view.
const OUT: f32 = 4000.0;

fn ground(m: &mut ArtMesh, paint: Paint, x0: f32, y0: f32, x1: f32, y1: f32, z: f32) {
    m.poly(paint, &[Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)], Vec3::Z);
}

/// How far the far Rim's lip may stand off its straight line (m): the far ground is drawn to this side of it.
const WANDER: f32 = 42.0;

/// How far the far Rim's lip stands off its straight line `d` metres out from the site (towards the low side):
/// nothing where it leaves the site's own lip, then long bends, shorter ones and the site's bays and spurs.
fn off_line(d: f32, seed: u32) -> f32 {
    let n = |wl: f32, k: u32| value_noise(d, 3.3, wl, seed + k);
    smoothstep(0.0, 60.0, d) * (30.0 * n(280.0, 0) + 8.0 * n(75.0, 1) + 3.0 * n(22.0, 2))
}

/// The far Rim's two runs: where each leaves the site (the ends of the site's own lip), its heading away from the
/// site, and its low side.
fn runs() -> [(Vec2, Vec2, Vec2, u32); 2] {
    let lip = &terrain::rim().lip;
    [
        (lip.line[0], Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0), 510),
        (*lip.line.last().expect("the Rim's lip"), Vec2::new(0.0, -1.0), Vec2::new(-1.0, 0.0), 520),
    ]
}

/// The far lip's point `d` metres out along run `k`.
fn far_lip(k: usize, d: f32) -> Vec2 {
    let (start, heading, low, seed) = runs()[k];
    start + heading * d + low * off_line(d, seed)
}

/// How far (x, y) beyond the site lies on the low side of the far Rim's lip (negative: on the plateau).
fn below_rim(x: f32, y: f32) -> f32 {
    let west = far_lip(0, (-x).max(0.0)).y - y;
    let south = far_lip(1, (-y).max(0.0)).x - x;
    if x < 0.0 && y < 0.0 {
        west.max(south)
    } else if x < 0.0 {
        west
    } else if y < 0.0 {
        south
    } else {
        -1e6
    }
}

/// Whether (x, y) beyond the site is on the lower terrace (south of the Rim's line and west of its corner).
fn lower(x: f32, y: f32) -> bool {
    below_rim(x, y) > 0.0
}

/// The Rim beyond the site: each run's lip from the site's edge out (short steps near, long ones far), the
/// plateau's earth from it back to the far ground's straight edge, bare rock along the lip, the face in the Rim's
/// beds, and scree from the face's foot down to the terrace.
fn far_rim(m: &mut ArtMesh) {
    let model = terrain::rim();
    let tan = vetf_map_plumb_line::data::PlumbData::embedded().terrain.rim.talus_deg.to_radians().tan();
    for (k, (_, _, low, seed)) in runs().into_iter().enumerate() {
        let mut ds = vec![];
        let mut d = 0.0f32;
        while d < OUT {
            ds.push(d);
            d += if d < 240.0 {
                8.0
            } else if d < 1000.0 {
                24.0
            } else {
                120.0
            };
        }
        ds.push(OUT);
        let pts: Vec<Vec2> = ds.iter().map(|&d| far_lip(k, d)).collect();
        // the scree's height against the face: the site's own where the run leaves it, then its own wander
        let own = if k == 0 { model.talus_top(0.0) } else { model.talus_top(*model.lip.s.last().unwrap_or(&0.0)) };
        let talus: Vec<f32> = ds
            .iter()
            .map(|&d| {
                let far = 5.5 + 1.8 * value_noise(d, 9.1, 90.0, seed + 5);
                own + (far - own) * smoothstep(0.0, 80.0, d)
            })
            .collect();
        // (the face wants the rock on its line's left: the west run is walked towards the site)
        let order: Vec<usize> = if k == 0 { (0..pts.len()).rev().collect() } else { (0..pts.len()).collect() };
        let line: Vec<Vec2> = order.iter().map(|&i| pts[i]).collect();
        let n = line.len();
        for w in 0..n - 1 {
            let (a, b) = (line[w], line[w + 1]);
            let (ia, ib) = (order[w], order[w + 1]);
            // the plateau behind the lip, a little past the far ground's edge (the same earth in the same plane)
            let back = |p: Vec2| p - low * (low.dot(p - runs()[k].0) + WANDER + 2.0);
            m.poly(EARTH, &[a.extend(0.0), b.extend(0.0), back(b).extend(0.0), back(a).extend(0.0)], Vec3::Z);
            // the bare rock along the lip
            let (qa, qb) = (a - low * 1.6, b - low * 1.6);
            m.poly(super::relief::CAPROCK, &[a.extend(0.0), b.extend(0.0), qb.extend(0.0), qa.extend(0.0)], Vec3::Z);
            // the scree, from the face's foot down to the terrace
            let (ta, tb) = (talus[ia], talus[ib]);
            let (fa, fb) = (a + low * (ta / tan), b + low * (tb / tan));
            let slope = (low * tan).extend(1.0);
            m.poly(
                super::relief::SCREE,
                &[a.extend(LOWER_Z + ta), b.extend(LOWER_Z + tb), fb.extend(LOWER_Z), fa.extend(LOWER_Z)],
                slope,
            );
        }
        let along = |i: usize| ds[order[i]] + 1000.0 * (k as f32 + 1.0);
        super::ground::face(m, &line, 0.0, &super::relief::beds(), &|i| LOWER_Z + talus[order[i]], &|bed, i| {
            super::relief::bed_wander(bed, along(i))
        });
    }
}

/// Whether (x, y) is on the far reservoir.
fn water(x: f32, y: f32) -> bool {
    (380.0..1600.0).contains(&x) && (838.0..1300.0).contains(&y)
}

pub fn build(m: &mut ArtMesh) {
    let (x0, y0, x1, y1) = SITE_BOUNDS;
    // the plateau
    ground(m, EARTH, -OUT, y1, 380.0, y1 + OUT, 0.0);
    ground(m, EARTH, 380.0, 1300.0, 1600.0, y1 + OUT, 0.0);
    ground(m, EARTH, 1600.0, 836.0, x1 + OUT, y1 + OUT, 0.0);
    ground(m, EARTH, x1, 0.0, 1600.0, 836.0, 0.0);
    ground(m, EARTH, 1600.0, 0.0, x1 + OUT, 836.0, 0.0);
    // (south and west of the site the plateau's straight edge lies behind the far Rim's lip: `far_rim` draws the
    // earth from the lip back to it)
    let [(west, ..), (south, ..)] = runs();
    ground(m, EARTH, south.x + WANDER, y0 - OUT, x1 + OUT, 0.0, 0.0);
    ground(m, EARTH, -OUT, west.y + WANDER, x0, y1, 0.0);
    // the reservoir carries on north and east, a concrete bank on its south shore past the site
    ground(m, Paint::Water, 380.0, y1, 1600.0, 1300.0, WATER_Z);
    ground(m, Paint::Water, x1, 838.0, 1600.0, y1, WATER_Z);
    m.cuboid(Paint::Concrete, Vec3::new(x1, 836.0, WATER_Z - 3.5), Vec3::new(1600.0, 838.0, -0.2));
    m.cuboid(Paint::QuayCap, Vec3::new(x1, 836.0, -0.2), Vec3::new(1600.0, 838.0, 0.0));
    m.cuboid(Paint::Rock, Vec3::new(1600.0, 838.0, WATER_Z - 3.5), Vec3::new(1602.0, 1300.0, 0.0));
    // the lower terrace and the escarpment carrying on south and west
    // (the terrace runs on under the plateau's edge as far as the far Rim's lip may wander)
    ground(m, super::kit::GRAVEL, -OUT, y0 - OUT, south.x + WANDER, 0.0, LOWER_Z);
    ground(m, super::kit::GRAVEL, -OUT, 0.0, x0, west.y + WANDER, LOWER_Z);
    far_rim(m);
    // more of Spindle, beyond the site's south-west corner
    // (in the town's own soft colours, as on the site)
    let colours = super::town::SPINDLE;
    for i in 0..6 {
        for j in 0..12 {
            let (x, y) = (-170.0 + 28.0 * i as f32, -200.0 + 28.0 * j as f32);
            if x + 18.0 > 0.0 && y + 14.0 > 0.0 {
                continue;
            }
            let h = [7.0, 10.5, 12.5, 7.0][((i * 3 + j * 5) % 4) as usize];
            let paint = colours[(i + j) % 4];
            m.cuboid(paint, Vec3::new(x, y, LOWER_Z), Vec3::new(x + 18.0, y + 14.0, LOWER_Z + h - 0.4));
            m.cuboid(Paint::Roof, Vec3::new(x, y, LOWER_Z + h - 0.4), Vec3::new(x + 18.0, y + 14.0, LOWER_Z + h));
            let mut z = LOWER_Z + 1.2;
            while z + 1.4 < LOWER_Z + h - 0.6 {
                m.cuboid(Paint::Glass, Vec3::new(x + 1.0, y - 0.03, z), Vec3::new(x + 17.0, y, z + 1.2));
                m.cuboid(Paint::Glass, Vec3::new(x + 18.0, y + 1.0, z), Vec3::new(x + 18.03, y + 13.0, z + 1.2));
                z += 3.5;
            }
        }
    }
    // savanna trees: flat crowns on thin trunks, scattered round the site
    let mut n = 0;
    let mut k = 0u32;
    while n < 220 && k < 4000 {
        k += 1;
        let x = -700.0 + hash01(k as f32, 1.0, 31) * 2400.0;
        let y = -700.0 + hash01(k as f32, 2.0, 37) * 2300.0;
        let inside = x > x0 - 15.0 && x < x1 + 15.0 && y > y0 - 15.0 && y < y1 + 15.0;
        let on_mesa = MESAS.iter().any(|&(mx, my, r, _, n)| (x - mx).hypot(y - my) < mesa_reach(r, n) + 10.0);
        if inside || on_mesa || water(x, y) || (x > 375.0 && x < 1605.0 && y > 830.0 && y < 1305.0) {
            continue;
        }
        let z = if lower(x, y) { LOWER_Z } else { 0.0 };
        // keep off the escarpment's faces and its scree
        if (-6.0..16.0).contains(&below_rim(x, y)) {
            continue;
        }
        let s = 0.7 + hash01(x, y, 41) * 0.8;
        let trunk = 3.5 * s;
        m.bar(Paint::Trunk, Vec3::new(x, y, z - 0.05), Vec3::new(x, y, z + trunk + 0.3), 0.35 * s);
        let crown = if hash01(x, y, 43) < 0.5 { Paint::Olive } else { Paint::LeafDark };
        m.frustum(crown, Vec3::new(x, y, z + trunk), Vec3::new(x, y, z + trunk + 1.4 * s), 3.2 * s, 4.2 * s, 7);
        n += 1;
    }
}

/// The mesas and buttes on the skyline, drawn without fog in the haze's own paints (see [`skyline`]).
/// (centre x, y, radius, height, sides): near enough that from anywhere on the site they stand whole inside the sky
/// dome (2,400 m round the camera: `the_mesas_stand_inside_the_dome`), clear of the far reservoir.
pub const MESAS: [(f32, f32, f32, f32, u32); 12] = [
    (-850.0, 250.0, 210.0, 95.0, 11),
    (-700.0, 1000.0, 220.0, 125.0, 12),
    (-260.0, 1520.0, 120.0, 150.0, 8),
    (300.0, 1720.0, 200.0, 110.0, 11),
    (1250.0, 1500.0, 100.0, 120.0, 8),
    (1900.0, 600.0, 220.0, 135.0, 12),
    (1820.0, 180.0, 110.0, 160.0, 8),
    (1600.0, -380.0, 190.0, 100.0, 11),
    (900.0, -900.0, 220.0, 120.0, 11),
    (300.0, -1000.0, 100.0, 140.0, 8),
    (-420.0, -560.0, 180.0, 90.0, 11),
    (-900.0, -100.0, 90.0, 130.0, 8),
];

/// How far a mesa's foot reaches from its centre at most (the talus's spread and the rings' jitter).
pub fn mesa_reach(r: f32, sides: u32) -> f32 {
    r * if sides <= 8 { 1.5 } else { 1.35 } * 1.18
}

/// A ring of `n` points round (x, y) at radius `r` (jittered per mesa, the same jitter on every ring so the cliffs
/// stand straight), at height `z`.
fn ring(x: f32, y: f32, r: f32, n: u32, z: f32, seed: f32) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = 0.78 + 0.4 * hash01(seed, i as f32, 53);
            Vec3::new(x + r * k * t.cos(), y + r * k * t.sin(), z)
        })
        .collect()
}

/// The sides between two rings of the same count (bottom, top), each facing out.
fn loft(m: &mut ArtMesh, paint: Paint, lo: &[Vec3], hi: &[Vec3], c: Vec3) {
    for i in 0..lo.len() {
        let j = (i + 1) % lo.len();
        let mid = (lo[i] + lo[j] + hi[i] + hi[j]) * 0.25;
        let e = lo[j] - lo[i];
        let up = hi[i] - lo[i];
        let mut n = e.cross(up).normalize_or_zero();
        if n.dot(mid - Vec3::new(c.x, c.y, mid.z)) < 0.0 {
            n = -n;
        }
        m.poly(paint, &[lo[i], lo[j], hi[j], hi[i]], n);
    }
}

/// The skyline: each mesa a talus skirt, three cliff bands of the strata (red, sand, cream, as on the Rim) and a
/// flat cap, in the haze-tinted paints; buttes (the narrow ones) the same, steeper. Fogless (`mod.rs`): drawn in fog
/// they sat past the fog's end and came out as flat fog-coloured ghosts; here their colours are the haze's.
pub fn skyline(m: &mut ArtMesh) {
    for (x, y, r, h, n) in MESAS {
        let base = if lower(x, y) { LOWER_Z } else { 0.0 };
        let seed = x * 0.37 + y * 0.11;
        let c = Vec3::new(x, y, base);
        let butte = n <= 8;
        let talus = if butte { 0.25 } else { 0.32 };
        let levels = [
            (0.0, if butte { 1.5 } else { 1.35 }, Paint::HazeSand),
            (talus, 1.0, Paint::HazeRed),
            (talus + (1.0 - talus) * 0.38, 0.985, Paint::HazeSand),
            (talus + (1.0 - talus) * 0.58, 0.97, Paint::HazeRed),
            (talus + (1.0 - talus) * 0.86, 0.96, Paint::HazeCream),
            (1.0, 0.95, Paint::HazeCream),
        ];
        let rings: Vec<Vec<Vec3>> = levels.iter().map(|&(k, s, _)| ring(x, y, r * s, n, base + h * k, seed)).collect();
        for i in 0..levels.len() - 1 {
            loft(m, levels[i].2, &rings[i], &rings[i + 1], c);
        }
        // the cap, fanned from its middle (the jittered ring is not convex)
        let top = rings.last().unwrap();
        let mid = Vec3::new(x, y, top[0].z);
        for i in 0..top.len() {
            m.poly(Paint::HazeSand, &[mid, top[i], top[(i + 1) % top.len()]], Vec3::Z);
        }
    }
    // Every face is lit as level ground is (its normal points up): fogless, a face turned from the sun had only the
    // blue sky light and came out as a navy slab hanging over the haze, from whichever side the sun was not. Lit
    // alike all round, a mesa is its haze paints' pale bands from every side.
    for part in m.parts.values_mut() {
        for n in &mut part.normals {
            *n = [0.0, 1.0, 0.0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The far Rim leaves the site where the site's own lip ends, never strays past the far ground's edge, and is
    /// drawn in the Rim's beds with scree at its foot.
    #[test]
    fn the_far_rim_carries_the_sites_rim_on() {
        let lip = &terrain::rim().lip;
        assert_eq!(far_lip(0, 0.0), lip.line[0]);
        assert_eq!(far_lip(1, 0.0), *lip.line.last().unwrap());
        for k in 0..2 {
            let (mut lo, mut hi) = (0.0f32, 0.0f32);
            for i in 0..400 {
                let w = off_line(i as f32 * 10.0, runs()[k].3);
                (lo, hi) = (lo.min(w), hi.max(w));
            }
            assert!(lo > -WANDER + 1.0 && hi < WANDER - 1.0 && hi - lo > 25.0, "run {k} wanders {lo}..{hi}");
        }
        let mut m = ArtMesh::default();
        far_rim(&mut m);
        for p in [Paint::StrataRed, Paint::StrataSand, Paint::StrataCream, crate::relief::SCREE, EARTH] {
            assert!(m.parts.get(&p).is_some_and(|part| part.indices.len() > 300), "{p:?}");
        }
        assert!(lower(-300.0, 300.0) && !lower(-300.0, 500.0) && lower(300.0, -300.0) && !lower(700.0, -300.0));
    }

    /// From every corner of the site each mesa stands whole inside the sky dome, off the far reservoir, and far enough
    /// out to read as the skyline.
    /// The skyline is lit alike from every side.
    #[test]
    fn the_mesas_are_lit_as_level_ground() {
        let mut m = ArtMesh::default();
        skyline(&mut m);
        assert!(m.triangles() > 500);
        assert!(m.parts.values().all(|p| p.normals.iter().all(|n| *n == [0.0, 1.0, 0.0])));
    }

    #[test]
    fn the_mesas_stand_inside_the_dome() {
        let (x0, y0, x1, y1) = SITE_BOUNDS;
        for (x, y, r, _, n) in MESAS {
            let reach = mesa_reach(r, n);
            for (cx, cy) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                let d = (x - cx).hypot(y - cy);
                assert!(d + reach < crate::harbour::sky::RADIUS - 40.0, "mesa at ({x}, {y}) from ({cx}, {cy})");
                assert!(d - reach > 300.0, "mesa at ({x}, {y}) too near ({cx}, {cy})");
            }
            let (wx, wy) = (x.clamp(380.0, 1600.0), y.clamp(838.0, 1300.0));
            assert!((x - wx).hypot(y - wy) > reach, "mesa at ({x}, {y}) stands in the reservoir");
        }
    }
}
