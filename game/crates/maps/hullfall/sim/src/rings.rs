//! The Long Patience's cross-sections (design/maps/colony_wreck/SHIP.md 2-3): the ship's shape along its length,
//! which both the art (the shaped hull) and the collision (the skin's panels, [`super::skin`]) are built from. The
//! Blender build reads [`RINGS`] from this file too (`art/blender/build_wreck.py`).

use glam::Vec2;

/// One cross-section: the keel's half width and height, the half beam and height at the chine and at the shoulder
/// (a shoulder narrower than the chine is tumblehome), the top's half width and height.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub x: f32,
    pub kh: f32,
    pub zk: f32,
    pub bc: f32,
    pub zc: f32,
    pub bs: f32,
    pub zs: f32,
    pub th: f32,
    pub zt: f32,
}

#[allow(clippy::too_many_arguments)]
const fn ring(x: f32, kh: f32, zk: f32, bc: f32, zc: f32, bs: f32, zs: f32, th: f32, zt: f32) -> Ring {
    Ring { x, kh, zk, bc, zc, bs, zs, th, zt }
}

impl Ring {
    /// The widest half beam.
    pub fn half_beam(&self) -> f32 {
        self.bc.max(self.bs)
    }
    /// The point on the side a share `k` of the way from the chine up to the shoulder: (y, z).
    pub fn side(&self, k: f32) -> Vec2 {
        Vec2::new(self.bc + (self.bs - self.bc) * k, self.zc + (self.zs - self.zc) * k)
    }
    /// The half beam of the side at height `z`.
    pub fn side_at(&self, z: f32) -> f32 {
        self.side(((z - self.zc) / (self.zs - self.zc).max(0.1)).clamp(0.0, 1.0)).x
    }
}

/// Where the ship's parts start and end along X (SHIP.md 3).
pub const NOZZLES: (f32, f32) = (0.0, 20.0);
pub const ENGINE: (f32, f32) = (20.0, 95.0);
pub const WAIST: (f32, f32) = (108.0, 136.0);
pub const HOLD_AFT: (f32, f32) = (150.0, 235.0);
pub const COUPLING: (f32, f32) = (235.0, 249.0);
pub const HOLD_FORE: (f32, f32) = (249.0, 334.0);
pub const NECK: (f32, f32) = (346.0, 362.0);
pub const FOREBODY: (f32, f32) = (372.0, 462.0);
pub const NOSE: f32 = 480.0;

/// The ship's cross-sections from stern to nose. Between two of them the section eases from one to the other
/// ([`ring_at`]), so a shoulder is a fairing and not a cone.
pub const RINGS: [Ring; 26] = [
    // the boat-tail drawn in hard round the bells, then the engine block: a barrel, widest and tallest a third of
    // the way along, its flanks leaning in
    ring(8.0, 11.0, -4.0, 20.0, 1.0, 18.0, 22.0, 9.0, 26.0),
    ring(20.0, 14.0, -9.0, 25.5, 0.5, 22.6, 28.4, 13.0, 31.0),
    ring(52.0, 14.5, -9.5, 26.5, 1.0, 23.2, 28.8, 13.5, 32.5),
    ring(95.0, 13.0, -9.5, 25.0, 0.5, 22.6, 28.4, 12.0, 31.5),
    // the waist: a deep backbone under a dorsal housing that falls from the block's back to the holds' deck (the
    // tanks hang outside it), so from the side the hull does not break
    ring(108.0, 6.0, -10.5, 12.0, -3.0, 10.5, 15.0, 6.0, 29.0),
    ring(136.0, 6.0, -11.5, 12.0, -3.0, 10.5, 15.0, 6.0, 24.0),
    // Hold Aft: the midbody swells to the coupling ring, the widest and deepest-keeled place of the ship
    ring(150.0, 8.0, -12.5, 25.0, 0.5, 22.5, 14.5, 11.5, 22.5),
    ring(195.0, 8.5, -14.0, 29.0, 1.0, 25.5, 14.5, 11.5, 22.5),
    ring(235.0, 9.0, -15.0, 30.0, 1.0, 26.5, 14.5, 11.5, 22.5),
    // the coupling ring between the holds, proud of them
    ring(235.5, 10.0, -15.5, 31.5, 1.0, 28.0, 15.0, 12.5, 23.5),
    ring(248.5, 10.0, -15.5, 31.5, 1.0, 28.0, 15.0, 12.5, 23.5),
    // Hold Fore: the same swell run out forward, the deck line three metres lower
    ring(249.0, 9.0, -15.0, 30.0, 1.0, 26.5, 12.0, 11.5, 19.5),
    ring(290.0, 8.5, -14.0, 28.5, 1.0, 25.0, 12.0, 11.5, 19.5),
    ring(334.0, 8.0, -11.5, 24.0, 0.5, 21.5, 12.0, 11.5, 19.5),
    // the neck: short and stout
    ring(346.0, 6.0, -9.5, 14.0, -2.0, 12.5, 11.0, 6.5, 18.0),
    ring(362.0, 6.0, -9.0, 14.0, -2.0, 12.5, 11.0, 6.5, 18.0),
    // the forebody, with the crew decks and the bridge: full for its first half, then drawn in to the brow
    ring(372.0, 9.0, -8.0, 21.0, -1.0, 19.0, 14.5, 11.0, 20.5),
    ring(425.0, 9.0, -7.5, 21.0, -1.0, 19.0, 14.5, 11.0, 20.5),
    ring(440.0, 8.6, -7.0, 20.0, -0.8, 18.2, 14.5, 10.8, 20.5),
    ring(452.0, 8.0, -5.8, 17.6, -0.4, 16.0, 14.5, 10.2, 20.5),
    // the bridge's brow: from here the top falls away as the windscreen and the prow
    ring(462.0, 6.5, -3.6, 14.5, 0.2, 13.4, 14.2, 9.0, 20.5),
    ring(467.0, 5.6, -2.2, 12.4, 0.8, 11.6, 12.4, 7.4, 17.3),
    ring(472.0, 4.6, -1.0, 10.0, 1.4, 9.4, 10.4, 5.8, 14.0),
    ring(476.0, 3.6, 0.0, 7.6, 2.0, 7.2, 8.4, 4.4, 11.4),
    ring(479.0, 2.6, 1.0, 5.2, 2.8, 5.0, 7.0, 3.0, 9.4),
    ring(480.0, 1.6, 2.2, 3.2, 3.4, 3.1, 6.2, 1.8, 8.2),
];

/// The cross-section at `x`: eased between the two rings either side of it (level at each ring, steepest half way).
pub fn ring_at(x: f32) -> Ring {
    let r = &RINGS;
    if x <= r[0].x {
        return Ring { x, ..r[0] };
    }
    for w in r.windows(2) {
        let (a, b) = (w[0], w[1]);
        if x <= b.x {
            let k = (x - a.x) / (b.x - a.x).max(1e-4);
            // (the prow's rings are close together and already a curve: straight runs there)
            let k = if a.x >= FOREBODY.1 { k } else { k * k * (3.0 - 2.0 * k) };
            let l = |p: f32, q: f32| p + (q - p) * k;
            return ring(
                x,
                l(a.kh, b.kh),
                l(a.zk, b.zk),
                l(a.bc, b.bc),
                l(a.zc, b.zc),
                l(a.bs, b.bs),
                l(a.zs, b.zs),
                l(a.th, b.th),
                l(a.zt, b.zt),
            );
        }
    }
    Ring { x, ..r[r.len() - 1] }
}

/// The points round each section the skin is lofted through.
pub const GIRTH: usize = 24;
/// How round the bilge and the shoulder are: 0 a straight chamfer, 1 a curve that reaches for the square corner.
const BILGE: f32 = 0.6;
const SHOULDER: f32 = 0.55;

/// A section's outline, (y, z) from the keel's starboard edge up the starboard side, over the top and down to port:
/// the keel (0), the bilge's curve (1-3), the chine (4), the side (5), the shoulder (6), its curve (7-9), the top's
/// edge (10), the top's middle (11), and the same down the port side (12-22), the keel's middle (23).
pub fn outline(r: &Ring) -> [Vec2; GIRTH] {
    let (k, c, s, t) = (Vec2::new(r.kh, r.zk), Vec2::new(r.bc, r.zc), Vec2::new(r.bs, r.zs), Vec2::new(r.th, r.zt));
    let arc = |a: Vec2, b: Vec2, corner: Vec2, round: f32, u: f32| {
        let ctrl = (a + b) * 0.5 + (corner - (a + b) * 0.5) * round;
        a * (1.0 - u) * (1.0 - u) + ctrl * 2.0 * u * (1.0 - u) + b * u * u
    };
    let bilge = |u: f32| arc(k, c, Vec2::new(c.x, k.y), BILGE, u);
    let shoulder = |u: f32| arc(s, t, Vec2::new(s.x, t.y), SHOULDER, u);
    let half = [
        k,
        bilge(0.25),
        bilge(0.5),
        bilge(0.75),
        c,
        (c + s) * 0.5,
        s,
        shoulder(0.25),
        shoulder(0.5),
        shoulder(0.75),
        t,
    ];
    std::array::from_fn(|i| match i {
        0..=10 => half[i],
        11 => Vec2::new(0.0, r.zt),
        12..=22 => Vec2::new(-half[22 - i].x, half[22 - i].y),
        _ => Vec2::new(0.0, r.zk),
    })
}
