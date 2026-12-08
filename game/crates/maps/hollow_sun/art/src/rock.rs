//! HOLLOW SUN's rock: the ground's mesh in strata.
//!
//! The canyon reads as layered rock in ink and cel: flat bands of colour, never smooth ramps.
//! - **Strata:** horizontal beds of cream, buff, salmon, rust, deep red and purple-brown, of varying thickness, that run
//!   through every wall at the same heights (with a gentle dip and swell, so they read as geology, not paint), and a
//!   pale cap rock at the rims.
//! - **Depth tone:** each bed a step cooler and darker toward the floor and in the slots, warmer and lighter at the rim.
//! - **Variation:** desert-varnish streaks (dark vertical marks) running down the faces from the ledges, lighter talus
//!   and scree on the slopes at the feet of the walls, and flat ground coloured by its level (the floor's gravel, the
//!   ledges' dust, the mesas' sand).
//!
//! The bands come from cutting each wall triangle at the bed boundaries, so every bed is its own flat faces (the cel
//! banding then lights them as one). The colours are vertex colours on one white cel material (no new paints needed;
//! BUILD_NOTES lists them should the palette want them).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use vetf_map_hollow_sun::geo::{gorge_point, gorge_pos, smoothstep};
use vetf_map_hollow_sun::terrain::{self, CELL, HOLES, NX, NY, RESERVOIR};

/// Design frame to Bevy.
pub fn to_bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// Faces with a flat colour each (vertex colours, linear), in the design frame.
#[derive(Default, Debug, Clone)]
pub struct ColMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

/// A convex polygon without its repeated corners and the corners lying on a straight edge (clipping leaves both), so
/// it fans into triangles with no zero-area slivers.
pub fn tidy(pts: &[Vec3]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|q| q.distance_squared(p) > 1e-6) {
            out.push(p);
        }
    }
    while out.len() > 1 && out[0].distance_squared(out[out.len() - 1]) <= 1e-6 {
        out.pop();
    }
    // drop corners on a straight line between their neighbours (until none is left)
    let mut k = 0;
    while out.len() >= 3 && k < out.len() {
        let n = out.len();
        let (a, b, c) = (out[(k + n - 1) % n], out[k], out[(k + 1) % n]);
        let (u, v) = (b - a, c - b);
        if u.cross(v).length() <= 1e-5 * u.length() * v.length() {
            out.remove(k);
            k = 0;
        } else {
            k += 1;
        }
    }
    out
}

/// sRGB to linear (the vertex colour attribute is linear).
pub fn linear(c: [u8; 3]) -> [f32; 4] {
    let l = Color::srgb_u8(c[0], c[1], c[2]).to_linear();
    [l.red, l.green, l.blue, 1.0]
}

impl ColMesh {
    /// A convex polygon (design frame) facing `normal`, in colour `c` (sRGB).
    pub fn poly(&mut self, pts: &[Vec3], normal: Vec3, c: [u8; 3]) {
        self.poly_shaded(pts, normal, normal, c);
    }

    /// As [`ColMesh::poly`], lit as if facing `shade` (the ground's faces are lit by its smoothed slope, so the
    /// facets of a cliff on the 2 m grid do not light up one by one).
    pub fn poly_shaded(&mut self, pts: &[Vec3], normal: Vec3, shade: Vec3, c: [u8; 3]) {
        let pts = tidy(pts);
        if pts.len() < 3 {
            return;
        }
        let mut own = Vec3::ZERO;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            own += Vec3::new((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y));
        }
        // (a piece under 10 square millimetres, left by a bed line passing a corner, is invisible: left out)
        if own.length() < 2e-5 {
            return;
        }
        let mut pts = pts.to_vec();
        if own.dot(normal) < 0.0 {
            pts.reverse();
        }
        let base = self.positions.len() as u32;
        let (n, col) = (to_bevy(shade.normalize_or_zero()).to_array(), linear(c));
        for p in &pts {
            self.positions.push(to_bevy(*p).to_array());
            self.normals.push(n);
            self.colors.push(col);
        }
        for i in 1..pts.len() - 1 {
            // (a fan triangle under a square millimetre, between corners that a bed line left nearly in a row on a
            // small face, is invisible: left out rather than drawn as a sliver)
            let (a, b, c) = (pts[0], pts[i], pts[i + 1]);
            let twice = (b - a).cross(c - a).length();
            let long = (b - a).length().max((c - b).length()).max((a - c).length());
            // (and one under a centimetre across: a hairline crack where it was is invisible, a sliver flickers)
            if twice < 2e-6 || twice / long.max(1e-6) < 0.01 {
                continue;
            }
            let i = i as u32;
            self.indices.extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }

    /// Another mesh's faces added to this one, raised `dz` metres (design z).
    pub fn append_raised(&mut self, other: ColMesh, dz: f32) {
        let base = self.positions.len() as u32;
        self.positions.extend(other.positions.into_iter().map(|p| [p[0], p[1] + dz, p[2]]));
        self.normals.extend(other.normals);
        self.colors.extend(other.colors);
        self.indices.extend(other.indices.into_iter().map(|i| i + base));
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn into_mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

// ---------------------------------------------------------------------------------------------- the strata
/// The beds, bottom up: (the top of the bed in geological height, its colour). Thick and thin, so no two walls look
/// ruled. Heights are "geological": the design z plus [`dip`].
pub const BEDS: [(f32, [u8; 3]); 16] = [
    (3.0, [112, 78, 92]),             // purple-brown basement
    (9.5, [148, 66, 54]),             // deep red
    (12.0, [214, 150, 116]),          // salmon (thin)
    (18.5, [178, 90, 60]),            // rust
    (21.0, [232, 210, 172]),          // cream (thin)
    (29.0, [148, 66, 54]),            // deep red
    (33.5, [214, 150, 116]),          // salmon
    (38.5, [178, 90, 60]),            // rust
    (44.0, [218, 182, 132]),          // buff: the ledges' caprock
    (52.0, [214, 150, 116]),          // salmon
    (55.0, [124, 84, 96]),            // purple-brown (thin)
    (63.0, [178, 90, 60]),            // rust
    (66.5, [148, 66, 54]),            // deep red (thin)
    (75.0, [218, 182, 132]),          // buff
    (83.5, [232, 210, 172]),          // cream
    (f32::INFINITY, [240, 228, 204]), // the pale cap rock at the rims
];

/// The beds dip gently east and swell along the gorge (metres added to z before the bed is looked up).
pub fn dip(x: f32, y: f32) -> f32 {
    -0.006 * (x - 600.0) + 1.6 * (x * 0.011 + y * 0.004).sin() + 0.8 * (y * 0.017 - x * 0.006).sin()
}

/// The bed at geological height `g`.
pub fn bed(g: f32) -> usize {
    BEDS.iter().position(|b| g < b.0).unwrap_or(BEDS.len() - 1)
}

fn mix(a: [u8; 3], b: [f32; 3], t: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] - a[i] as f32) * t).round().clamp(0.0, 255.0) as u8)
}

fn scale(a: [u8; 3], k: [f32; 3]) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 * k[i]).round().clamp(0.0, 255.0) as u8)
}

/// The depth tone: by height zone (steps, not a ramp), cooler and darker toward the floor.
pub fn depth_tone(z: f32) -> [f32; 3] {
    match z {
        z if z < 12.0 => [0.80, 0.82, 0.92],
        z if z < 30.0 => [0.88, 0.89, 0.95],
        z if z < 50.0 => [0.95, 0.95, 0.97],
        z if z < 75.0 => [1.0, 0.99, 0.98],
        _ => [1.04, 1.02, 0.98],
    }
}

/// A cheap stable hash to 0..1.
pub fn hash01(x: f32, y: f32, salt: u32) -> f32 {
    let mut h = (x.to_bits().wrapping_mul(0x9E37_79B1))
        ^ (y.to_bits().wrapping_mul(0x85EB_CA77))
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// A bed's middle (geological height): its depth tone is taken there, so the tone steps exactly where the beds do
/// (a tone taken per face would change along the faces' edges and leave saw teeth on the walls).
fn bed_middle(b: usize) -> f32 {
    let lo = if b == 0 { 0.0 } else { BEDS[b - 1].0 };
    let hi = if BEDS[b].0.is_finite() { BEDS[b].0 } else { lo + 8.0 };
    (lo + hi) / 2.0
}

/// The faces of the talus aprons at the walls' feet (terrain.rs `wall`: 22 degrees) and other scree slopes.
const TALUS_DEG: (f32, f32) = (14.0, 34.0);
/// Faces this steep are cliff and carry desert varnish.
const VARNISH_DEG: f32 = 60.0;

/// A rock face's colour in bed `b`: the bed's colour, its depth tone, lighter on the talus.
pub fn rock_colour(b: usize, talus: bool) -> [u8; 3] {
    let col = scale(BEDS[b].1, depth_tone(bed_middle(b)));
    // talus and scree: paler, the colour of the beds above it washed down
    if talus { mix(col, [226.0, 196.0, 160.0], 0.45) } else { col }
}

/// Desert varnish on a cliff: faint dark streaks in columns about 4 m wide, about one in seven, each hanging its own
/// length down from its bed's top. The streak's length in column `col`, if it has one.
fn varnish(col: i32) -> Option<f32> {
    let col_id = col as f32;
    (hash01(col_id, 0.0, 7) < 0.15).then(|| 2.0 + 10.0 * hash01(col_id, 1.0, 9))
}

/// The varnish columns' width (metres of x + 0.7 y).
const VARNISH_W: f32 = 5.0;

/// Flat ground's colour by its level: the river's gravel, the floor's sand and gravel, the ledges' dust, the mesas.
pub fn ground_colour(x: f32, y: f32, z: f32) -> [u8; 3] {
    let col = match z {
        z if z < 3.0 => [196, 178, 152],
        z if z < 36.0 => [206, 176, 140],
        z if z < 50.0 => [214, 184, 142],
        z if z < 58.0 => [222, 196, 156],
        _ => [226, 184, 134],
    };
    // the sand in patches: broad drifts a shade paler, hollows of a darker, redder dust (three flat tones, not a
    // ramp, so they read as cel patches; low frequencies only, metres across, so they never flicker per quad)
    let inside = (0.0..=terrain::SIZE.0).contains(&x) && (0.0..=terrain::SIZE.1).contains(&y);
    let col = if inside && z >= MESA_Z {
        let v = 0.5 * (x * 0.021 + y * 0.013).sin()
            + 0.3 * (x * 0.047 - y * 0.039 + 1.3).sin()
            + 0.2 * (-x * 0.083 + y * 0.071 + 0.4).sin();
        if v > 0.42 {
            mix(col, [240.0, 214.0, 170.0], 0.45)
        } else if v < -0.42 {
            mix(col, [196.0, 140.0, 100.0], 0.35)
        } else {
            col
        }
    } else {
        col
    };
    // the mesas' sand in one tone at every level (a tone step at 75 drew pale rings round the bowls from above)
    scale(col, depth_tone(if z >= MESA_Z { 80.0 } else { z }))
}

/// Ground this high is the mesas' sand.
const MESA_Z: f32 = 58.0;
/// On the mesas, slopes up to this are sand (the swells between the mesa levels and the bowls' sides).
const MESA_GROUND_DEG: f32 = 28.0;

/// Cut a convex polygon to geological heights [g0, g1) (geological height of a point: z + dip). Linear along edges.
fn clip_band(pts: &[Vec3], g0: f32, g1: f32) -> Vec<Vec3> {
    let geo = |p: Vec3| p.z + dip(p.x, p.y);
    let mut poly = pts.to_vec();
    for (lim, keep_above) in [(g0, true), (g1, false)] {
        if !lim.is_finite() || poly.len() < 3 {
            continue;
        }
        let inside = |p: Vec3| if keep_above { geo(p) >= lim } else { geo(p) <= lim };
        let mut out = Vec::new();
        for k in 0..poly.len() {
            let (s, e) = (poly[k], poly[(k + 1) % poly.len()]);
            let cut = || {
                let (gs, ge) = (geo(s), geo(e));
                s + (e - s) * ((lim - gs) / (ge - gs))
            };
            match (inside(s), inside(e)) {
                (true, true) => out.push(e),
                (true, false) => out.push(cut()),
                (false, true) => {
                    out.push(cut());
                    out.push(e);
                }
                _ => {}
            }
        }
        poly = out;
    }
    poly
}

/// A rock face (convex, design frame) cut into its beds.
pub fn strata_face(m: &mut ColMesh, pts: &[Vec3], normal: Vec3) {
    strata_face_shaded(m, pts, normal, normal);
}

/// As [`strata_face`], lit (and classed as cliff or talus) by `shade`, the smoothed slope round the face.
pub fn strata_face_shaded(m: &mut ColMesh, pts: &[Vec3], normal: Vec3, shade: Vec3) {
    let n = normal.normalize_or_zero();
    let s = shade.normalize_or_zero();
    let deg = |v: Vec3| v.z.clamp(-1.0, 1.0).acos().to_degrees();
    let (own, steep) = (deg(n), deg(s));
    // talus where both the face and the slope round it lie at scree angles (one alone flips from face to face)
    let talus = own > TALUS_DEG.0 && own <= TALUS_DEG.1 && steep <= TALUS_DEG.1;
    let g: Vec<f32> = pts.iter().map(|p| p.z + dip(p.x, p.y)).collect();
    let (glo, ghi) = g.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    let (b0, b1) = (bed(glo), bed(ghi));
    for b in b0..=b1 {
        let lo = if b == 0 { f32::NEG_INFINITY } else { BEDS[b - 1].0 };
        let hi = BEDS[b].0;
        let piece = if b0 == b1 { pts.to_vec() } else { clip_band(pts, lo, hi) };
        if piece.len() < 3 {
            continue;
        }
        let col = rock_colour(b, talus);
        // (none on the land beyond the map: a far, flat-lit wall, where its cuts would only cost triangles)
        let c = piece.iter().copied().sum::<Vec3>() / piece.len() as f32;
        let inside = (0.0..=terrain::SIZE.0).contains(&c.x) && (0.0..=terrain::SIZE.1).contains(&c.y);
        if !(steep > VARNISH_DEG && hi.is_finite() && inside) {
            m.poly_shaded(&piece, n, s, col);
            continue;
        }
        // the varnish: cut on its columns' own lines (not along the faces' edges, which left ragged barcode
        // streaks), and it ends on a level line
        let q = |p: Vec3| p.x + p.y * 0.7;
        let (qlo, qhi) = piece.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(q(*p)), b.max(q(*p))));
        let (k0, k1) = ((qlo / VARNISH_W).floor() as i32, (qhi / VARNISH_W).ceil() as i32);
        for k in k0..k1 {
            let part = if k1 - k0 == 1 {
                piece.clone()
            } else {
                super::dam::clip(&piece, q, k as f32 * VARNISH_W, (k + 1) as f32 * VARNISH_W)
            };
            if part.len() < 3 {
                continue;
            }
            match varnish(k) {
                Some(len) => {
                    let foot = (hi - len).max(lo);
                    m.poly_shaded(&clip_band(&part, lo, foot), n, s, col);
                    m.poly_shaded(&clip_band(&part, foot, hi), n, s, scale(col, [0.86, 0.82, 0.85]));
                }
                None => m.poly_shaded(&part, n, s, col),
            }
        }
    }
}

/// Flat enough to be ground rather than a face.
const GROUND_DEG: f32 = 12.0;

/// One triangle of the ground; a face is lit by `shade` (the smoothed slope there) if given, else by its own normal.
fn ground_tri(m: &mut ColMesh, p: [Vec3; 3], shade: Option<Vec3>) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    let n = if n.z < 0.0 { -n } else { n };
    let c = (p[0] + p[1] + p[2]) / 3.0;
    let deg = n.z.acos().to_degrees();
    if c.z >= MESA_Z && deg < MESA_GROUND_DEG {
        // the mesas' sand, lit as level ground: the long gentle swells between the mesa levels and the bowls' sides
        // lit by their own slope read from above as wide pale bands and rings
        m.poly_shaded(&p, n, Vec3::Z, ground_colour(c.x, c.y, c.z));
    } else if deg < GROUND_DEG {
        m.poly(&p, n, ground_colour(c.x, c.y, c.z));
    } else {
        strata_face_shaded(m, &p, n, shade.unwrap_or(n));
    }
}

/// The ground's mesh over quads `i0..i1` x `j0..j1` (one chunk): flat runs merged into rectangles, the rest as
/// triangles (split as the height field's) cut into beds, and the rock walls round the holes.
pub fn ground_chunk(i0: usize, i1: usize, j0: usize, j1: usize) -> ColMesh {
    let g = terrain::ground();
    let h = |i: usize, j: usize| g.sample(i, j);
    let p = |i: usize, j: usize| Vec3::new(i as f32 * CELL, j as f32 * CELL, h(i, j));
    let (w, d) = (i1 - i0, j1 - j0);
    // the slope round quad (i, j), over the quads either side of it (6 m): the light on its faces
    let slope = |i: usize, j: usize| {
        let (a, b) = (i.saturating_sub(1), (i + 2).min(NX - 1));
        let (c, e) = (j.saturating_sub(1), (j + 2).min(NY - 1));
        let dx = (h(b, j) + h(b, j + 1) - h(a, j) - h(a, j + 1)) / (2.0 * (b - a) as f32 * CELL);
        let dy = (h(i, e) + h(i + 1, e) - h(i, c) - h(i + 1, c)) / (2.0 * (e - c) as f32 * CELL);
        Vec3::new(-dx, -dy, 1.0).normalize()
    };
    let flat = |i: usize, j: usize| {
        let z = h(i, j);
        !g.quad_holed(i, j) && h(i + 1, j) == z && h(i, j + 1) == z && h(i + 1, j + 1) == z
    };
    let mut used = vec![false; w * d];
    let mut m = ColMesh::default();
    for j in j0..j1 {
        for i in i0..i1 {
            let k = (j - j0) * w + (i - i0);
            if used[k] {
                continue;
            }
            if g.quad_holed(i, j) {
                used[k] = true;
                continue;
            }
            if flat(i, j) {
                // grow a rectangle of quads at this height
                let z = h(i, j);
                let same =
                    |a: usize, b: usize, used: &Vec<bool>| !used[(b - j0) * w + (a - i0)] && flat(a, b) && h(a, b) == z;
                let mut ie = i + 1;
                while ie < i1 && same(ie, j, &used) {
                    ie += 1;
                }
                let mut je = j + 1;
                while je < j1 && (i..ie).all(|a| same(a, je, &used)) {
                    je += 1;
                }
                for b in j..je {
                    for a in i..ie {
                        used[(b - j0) * w + (a - i0)] = true;
                    }
                }
                let (x0, y0, x1, y1) = (i as f32 * CELL, j as f32 * CELL, ie as f32 * CELL, je as f32 * CELL);
                let pts = [Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)];
                m.poly(&pts, Vec3::Z, ground_colour((x0 + x1) / 2.0, (y0 + y1) / 2.0, z));
                continue;
            }
            used[k] = true;
            let s = Some(slope(i, j));
            if steep(i, j) {
                fine_quad(&mut m, i, j);
                continue;
            }
            ground_tri(&mut m, [p(i, j), p(i + 1, j), p(i + 1, j + 1)], s);
            ground_tri(&mut m, [p(i, j), p(i + 1, j + 1), p(i, j + 1)], s);
        }
    }
    hole_walls(&mut m, i0, i1, j0, j1);
    skirt(&mut m, i0, i1, j0, j1);
    m
}

/// A quad whose corners span this much height is cliff: drawn finer (see [`fine_quad`]).
const STEEP_RANGE: f32 = 2.5;
/// A quad beside a cliff quad whose corners span this much is its fringe (the lip and the foot): drawn finer too.
const FRINGE_RANGE: f32 = 0.25;
/// Its sub-quads a side (2 m / 3: about 0.67 m).
const FINE: usize = 3;

/// Whether quad (i, j) is drawn finer: inside the grid, not holed, and a cliff quad (its corners spanning
/// [`STEEP_RANGE`]) or a not-level quad within two quads of one (the rim's lip and the wall's foot). Built once.
pub fn steep(i: usize, j: usize) -> bool {
    use std::sync::OnceLock;
    static GRID: OnceLock<Vec<bool>> = OnceLock::new();
    let grid = GRID.get_or_init(|| {
        let g = terrain::ground();
        let (w, d) = (NX - 1, NY - 1);
        let range = |i: usize, j: usize| {
            let c = [g.sample(i, j), g.sample(i + 1, j), g.sample(i, j + 1), g.sample(i + 1, j + 1)];
            let (lo, hi) = c.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            hi - lo
        };
        let r: Vec<f32> = (0..d).flat_map(|j| (0..w).map(move |i| (i, j))).map(|(i, j)| range(i, j)).collect();
        let core = |i: usize, j: usize| r[j * w + i] > STEEP_RANGE && !g.quad_holed(i, j);
        let mut out = vec![false; w * d];
        for j in 0..d {
            for i in 0..w {
                if g.quad_holed(i, j) {
                    continue;
                }
                out[j * w + i] = core(i, j)
                    || (r[j * w + i] > FRINGE_RANGE
                        && (j.saturating_sub(2)..(j + 3).min(d))
                            .any(|b| (i.saturating_sub(2)..(i + 3).min(w)).any(|a| core(a, b))));
            }
        }
        out
    });
    i + 1 < NX && j + 1 < NY && grid[j * (NX - 1) + i]
}

/// A fine quad's points ((FINE + 1)^2, row by row from its south-west corner): the ground's own function inside and
/// on edges shared with another fine quad; on an edge shared with a coarse quad, the 2 m grid's straight line (no
/// cracks).
fn fine_points(i: usize, j: usize) -> Vec<Vec3> {
    let g = terrain::ground();
    let corner = |a: usize, b: usize| g.sample(a, b);
    // fine on each side: left, right, bottom, top
    let nb_fine = [i > 0 && steep(i - 1, j), steep(i + 1, j), j > 0 && steep(i, j - 1), steep(i, j + 1)];
    let (x0, y0) = (i as f32 * CELL, j as f32 * CELL);
    let step = CELL / FINE as f32;
    let at = |a: usize, b: usize| -> Vec3 {
        let (x, y) = (x0 + a as f32 * step, y0 + b as f32 * step);
        let (u, v) = (a as f32 / FINE as f32, b as f32 / FINE as f32);
        let z = if (a == 0 || a == FINE) && (b == 0 || b == FINE) {
            corner(i + a / FINE, j + b / FINE)
        } else if a == 0 && !nb_fine[0] {
            corner(i, j) + (corner(i, j + 1) - corner(i, j)) * v
        } else if a == FINE && !nb_fine[1] {
            corner(i + 1, j) + (corner(i + 1, j + 1) - corner(i + 1, j)) * v
        } else if b == 0 && !nb_fine[2] {
            corner(i, j) + (corner(i + 1, j) - corner(i, j)) * u
        } else if b == FINE && !nb_fine[3] {
            corner(i, j + 1) + (corner(i + 1, j + 1) - corner(i, j + 1)) * u
        } else {
            terrain::height(Vec2::new(x, y))
        };
        Vec3::new(x, y, z)
    };
    (0..=FINE).flat_map(|b| (0..=FINE).map(move |a| (a, b))).map(|(a, b)| at(a, b)).collect()
}

/// A fine quad's small quad (a, b): its corners (south-west, south-east, north-west, north-east), its middle, and
/// whether it splits along the south-west to north-east diagonal (the one that follows the true surface).
fn fine_cell(pts: &[Vec3], i: usize, j: usize, a: usize, b: usize) -> ([Vec3; 4], Vec2, bool) {
    let q = |a: usize, b: usize| pts[b * (FINE + 1) + a];
    let (p00, p10, p01, p11) = (q(a, b), q(a + 1, b), q(a, b + 1), q(a + 1, b + 1));
    let step = CELL / FINE as f32;
    let c = Vec2::new(i as f32 * CELL + (a as f32 + 0.5) * step, j as f32 * CELL + (b as f32 + 0.5) * step);
    let mid = terrain::height(c);
    let sw_ne = ((p00.z + p11.z) / 2.0 - mid).abs() <= ((p10.z + p01.z) / 2.0 - mid).abs();
    ([p00, p10, p01, p11], c, sw_ne)
}

/// A cliff quad on a finer grid from the ground's own function (`fine_points`), each small quad split along the
/// diagonal that follows the true surface and lit by the true slope there (the 2 m grid's fixed split drew a wall
/// running across the grid as a saw blade, its rim and its beds as teeth, and its one light per quad stepped the light
/// quad by quad). The collision keeps the 2 m grid: on the faces the art can stand up to a metre or so off it.
fn fine_quad(m: &mut ColMesh, i: usize, j: usize) {
    let lit = |c: Vec2| {
        let f = |dx: f32, dy: f32| terrain::height(c + Vec2::new(dx, dy));
        Some(Vec3::new(-(f(1.0, 0.0) - f(-1.0, 0.0)) / 2.0, -(f(0.0, 1.0) - f(0.0, -1.0)) / 2.0, 1.0).normalize())
    };
    let pts = fine_points(i, j);
    for b in 0..FINE {
        for a in 0..FINE {
            let ([p00, p10, p01, p11], c, sw_ne) = fine_cell(&pts, i, j, a, b);
            let shade = lit(c);
            if sw_ne {
                ground_tri(m, [p00, p10, p11], shade);
                ground_tri(m, [p00, p11, p01], shade);
            } else {
                ground_tri(m, [p00, p10, p01], shade);
                ground_tri(m, [p10, p11, p01], shade);
            }
        }
    }
}

/// The drawn ground's height at a design point (the rock mesh's surface, holes aside): the fine quads' small
/// triangles where they are, else the 2 m grid's.
pub fn art_height(x: f32, y: f32) -> f32 {
    let g = terrain::ground();
    let gx = (x / CELL).clamp(0.0, (NX - 1) as f32 - 1e-3);
    let gy = (y / CELL).clamp(0.0, (NY - 1) as f32 - 1e-3);
    let (i, j) = (gx.floor() as usize, gy.floor() as usize);
    if !steep(i, j) {
        return g.at(x, y);
    }
    let sx = ((gx - i as f32) * FINE as f32).min(FINE as f32 - 1e-3);
    let sy = ((gy - j as f32) * FINE as f32).min(FINE as f32 - 1e-3);
    let (a, b) = (sx.floor() as usize, sy.floor() as usize);
    let (u, v) = (sx - a as f32, sy - b as f32);
    let pts = fine_points(i, j);
    let ([p00, p10, p01, p11], _, sw_ne) = fine_cell(&pts, i, j, a, b);
    let (h00, h10, h01, h11) = (p00.z, p10.z, p01.z, p11.z);
    if sw_ne {
        if u >= v { h00 + (h10 - h00) * u + (h11 - h10) * v } else { h00 + (h11 - h01) * u + (h01 - h00) * v }
    } else if u + v <= 1.0 {
        h00 + (h10 - h00) * u + (h01 - h00) * v
    } else {
        h11 + (h01 - h11) * (1.0 - u) + (h10 - h11) * (1.0 - v)
    }
}

/// The rock round each hole: a wall on every edge between a holed quad and ground, facing into the hole, from the
/// hole's floor up to its ceiling (or the ground, where the hole is open above).
fn hole_walls(m: &mut ColMesh, i0: usize, i1: usize, j0: usize, j1: usize) {
    let g = terrain::ground();
    let field = |i: usize, j: usize| g.sample(i, j);
    for j in j0..j1 {
        for i in i0..i1 {
            if !g.quad_holed(i, j) {
                continue;
            }
            let c = Vec2::new((i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL);
            let Some(hole) = HOLES.iter().find(|h| h.contains(c.x, c.y)) else { continue };
            // (neighbour quad, the shared edge's ends as sample indices, the wall's normal into the hole)
            let edges: [(Option<(usize, usize)>, (usize, usize), (usize, usize), Vec3); 4] = [
                (i.checked_sub(1).map(|a| (a, j)), (i, j), (i, j + 1), Vec3::X),
                ((i + 1 < NX - 1).then_some((i + 1, j)), (i + 1, j), (i + 1, j + 1), Vec3::NEG_X),
                (j.checked_sub(1).map(|b| (i, b)), (i, j), (i + 1, j), Vec3::Y),
                ((j + 1 < NY - 1).then_some((i, j + 1)), (i, j + 1), (i + 1, j + 1), Vec3::NEG_Y),
            ];
            for (nb, a, b, n) in edges {
                let Some((ni, nj)) = nb else { continue };
                if g.quad_holed(ni, nj) {
                    continue;
                }
                let end = |s: (usize, usize)| {
                    let (x, y) = (s.0 as f32 * CELL, s.1 as f32 * CELL);
                    let floor = hole.floor(x.clamp(hole.r[0], hole.r[2]), y.clamp(hole.r[1], hole.r[3]));
                    let top = field(s.0, s.1).min(floor + hole.height);
                    (Vec3::new(x, y, floor), Vec3::new(x, y, top))
                };
                let ((pa, ta), (pb, tb)) = (end(a), end(b));
                if ta.z - pa.z < 0.01 && tb.z - pb.z < 0.01 {
                    continue;
                }
                strata_face(m, &[pa, pb, tb, ta], n);
            }
        }
    }
}

/// A skirt down the map's edge (the surroundings' coarser ground meets it below).
fn skirt(m: &mut ColMesh, i0: usize, i1: usize, j0: usize, j1: usize) {
    let g = terrain::ground();
    let p = |i: usize, j: usize| Vec3::new(i as f32 * CELL, j as f32 * CELL, g.sample(i, j));
    let drop = Vec3::Z * 25.0;
    let mut side = |a: Vec3, b: Vec3, n: Vec3| strata_face(m, &[a, b, b - drop, a - drop], n);
    if i0 == 0 {
        for j in j0..j1 {
            side(p(0, j), p(0, j + 1), Vec3::NEG_X);
        }
    }
    if i1 == NX - 1 {
        for j in j0..j1 {
            side(p(i1, j), p(i1, j + 1), Vec3::X);
        }
    }
    if j0 == 0 {
        for i in i0..i1 {
            side(p(i, 0), p(i + 1, 0), Vec3::NEG_Y);
        }
    }
    if j1 == NY - 1 {
        for i in i0..i1 {
            side(p(i, j1), p(i + 1, j1), Vec3::Y);
        }
    }
}

/// The chunk size (quads a side).
pub const CHUNK: usize = 100;

/// The ground in chunks: (chunk's south-west corner in quads, its mesh).
pub fn ground_chunks() -> Vec<((usize, usize), ColMesh)> {
    let mut out = Vec::new();
    for j0 in (0..NY - 1).step_by(CHUNK) {
        for i0 in (0..NX - 1).step_by(CHUNK) {
            let (i1, j1) = ((i0 + CHUNK).min(NX - 1), (j0 + CHUNK).min(NY - 1));
            out.push(((i0, j0), ground_chunk(i0, i1, j0, j1)));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------- beyond the bounds
/// The land beyond the map: the same ground function, coarser (8 m), out to `REACH` metres past every edge; the
/// gorge runs on south, the reservoir north, the mesas east and west. Flat on the water.
pub const REACH: f32 = 900.0;
pub const FAR_CELL: f32 = 8.0;

pub fn far_ground() -> ColMesh {
    let (w, h) = terrain::SIZE;
    let n = ((w + 2.0 * REACH) / FAR_CELL) as usize;
    let k = ((h + 2.0 * REACH) / FAR_CELL) as usize;
    let at = |i: usize, j: usize| {
        let (x, y) = (-REACH + i as f32 * FAR_CELL, -REACH + j as f32 * FAR_CELL);
        Vec3::new(x, y, far_height(x, y))
    };
    let heights: Vec<Vec3> = (0..=k).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| at(i, j)).collect();
    let p = |i: usize, j: usize| heights[j * (n + 1) + i];
    let mut m = ColMesh::default();
    for j in 0..k {
        for i in 0..n {
            let (a, b) = (p(i, j), p(i + 1, j + 1));
            // inside the map: the map's own ground; the land beyond runs one cell in under the map's edge (sloping
            // down under it), so no crack opens along the seam (from above it drew a pale line round the map)
            if a.x >= FAR_CELL && b.x <= w - FAR_CELL && a.y >= FAR_CELL && b.y <= h - FAR_CELL {
                continue;
            }
            ground_tri(&mut m, [p(i, j), p(i + 1, j), p(i + 1, j + 1)], None);
            ground_tri(&mut m, [p(i, j), p(i + 1, j + 1), p(i, j + 1)], None);
        }
    }
    m
}

/// The ground's height outside the map: the gorge carries on south (its last bend straightened), everything else as
/// inside, and the map's height kept a few metres below the edge so the skirt hides the seam.
pub fn far_height(x: f32, y: f32) -> f32 {
    let p = Vec2::new(x, y);
    if y < 0.0 {
        // south of the map: the gorge goes on along its last heading
        let (end, dir) = gorge_point(13.0, 0.0);
        let along = (p - end).dot(dir);
        let back = p - dir * along.max(0.0);
        let z = terrain::height(back) - 2.4 * along.max(0.0) / 100.0;
        return z.min(terrain::height(back));
    }
    let z = terrain::height(p);
    if y > terrain::SIZE.1 {
        // the reservoir runs on north between its shores
        let d = (x - LAKE.0).min(LAKE.1 - x);
        return terrain::RESERVOIR_BED + (z - terrain::RESERVOIR_BED) * (1.0 - smoothstep(-6.0, 0.0, d));
    }
    // (strictly inside: the edge's own vertices stay at the ground's height, so the land beyond meets the map's edge
    // level; at 3 m under it the last 8 m cell sloped down into the seam and drew a pale line round the map from above)
    let inside = x > 0.0 && x < terrain::SIZE.0 && y > 0.0 && y < terrain::SIZE.1;
    if inside { z - 3.0 } else { z }
}

// ---------------------------------------------------------------------------------------------- water
/// The river (from the tailrace south, at its water's height, over its banks' feet) and the reservoir (55), as flat
/// polygons for the water material.
pub fn water_polys() -> Vec<Vec<Vec3>> {
    let mut out = river_polys();
    out.extend(reservoir_polys());
    out
}

/// The river from the tailrace south, on past the map (the part the vent clock raises).
pub fn river_polys() -> Vec<Vec<Vec3>> {
    let mut out = Vec::new();
    let half = terrain::RIVER_HALF + 1.0;
    let start = gorge_pos(Vec2::new(560.0, terrain::TAILRACE_Y)).u;
    let steps = ((13.0 - start) / 0.05) as usize;
    for s in 0..steps {
        let (u0, u1) = (start + s as f32 * 0.05, start + (s + 1) as f32 * 0.05);
        let (z0, z1) = (terrain::water_z(u0), terrain::water_z(u1));
        let (a0, _) = gorge_point(u0, -half);
        let (b0, _) = gorge_point(u0, half);
        let (a1, _) = gorge_point(u1, -half);
        let (b1, _) = gorge_point(u1, half);
        out.push(vec![a0.extend(z0), b0.extend(z0), b1.extend(z1), a1.extend(z1)]);
    }
    // on south past the map
    let (end, dir) = gorge_point(13.0, 0.0);
    let side = Vec2::new(-dir.y, dir.x) * half;
    let z = terrain::water_z(13.0);
    let far = end + dir * REACH;
    out.push(vec![
        (end - side).extend(z),
        (end + side).extend(z),
        (far + side).extend(z - 20.0),
        (far - side).extend(z - 20.0),
    ]);
    out
}

/// The reservoir: its polygon (fanned from its middle) and the lake beyond the map's north edge.
pub fn reservoir_polys() -> Vec<Vec<Vec3>> {
    let mut out = Vec::new();
    let c = RESERVOIR.iter().copied().sum::<Vec2>() / RESERVOIR.len() as f32;
    for i in 0..RESERVOIR.len() {
        let (a, b) = (RESERVOIR[i], RESERVOIR[(i + 1) % RESERVOIR.len()]);
        out.push(vec![
            c.extend(terrain::RESERVOIR_WATER),
            a.extend(terrain::RESERVOIR_WATER),
            b.extend(terrain::RESERVOIR_WATER),
        ]);
    }
    let lake = |x: f32| Vec2::new(x, terrain::SIZE.1);
    out.push(vec![
        lake(LAKE.0).extend(terrain::RESERVOIR_WATER),
        lake(LAKE.1).extend(terrain::RESERVOIR_WATER),
        (lake(LAKE.1) + Vec2::Y * REACH).extend(terrain::RESERVOIR_WATER),
        (lake(LAKE.0) + Vec2::Y * REACH).extend(terrain::RESERVOIR_WATER),
    ]);
    out
}

/// The reservoir north of the map: between these x (its polygon's north edge).
pub const LAKE: (f32, f32) = (412.0, 710.0);
