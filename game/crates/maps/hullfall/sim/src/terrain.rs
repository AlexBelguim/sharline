//! HULLFALL's ground: one height field over the play area (1 m cells), built from the layout's numbers: the forest
//! floor with its gentle rolls, the north ridge, the impact scar with its berms, the river gorge, the Listener's crater
//! and the earth banked against the hull sections ([`Apron`]).

use super::layout::*;
use crate::movement::collision::Heightfield;
use glam::{Vec2, Vec3};
use std::sync::{Arc, OnceLock};

/// The field's cell (m).
pub const CELL: f32 = 1.0;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let k = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// A hull section's floor, for the earth around it: the frame of its floor's top (local z = 0), the floor's extent
/// in that frame and how deep its bottom reaches under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apron {
    pub frame: super::geom::Frame,
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub depth: f32,
}

impl Apron {
    /// The floor-top height over design point (x, y), and the local (x, y) there.
    fn floor_at(&self, p: Vec2) -> (f32, Vec2) {
        let f = &self.frame;
        let w = f.w;
        let z = f.o.z - (w.x * (p.x - f.o.x) + w.y * (p.y - f.o.y)) / w.z;
        let l = f.local(p.extend(z));
        (z, Vec2::new(l.x, l.y))
    }

    /// The ground at `p` given the ground `h` there without the hull: under the hull, just below its bottom; beside
    /// it, banked or dug so the floor's edge is level with the ground and the bank is walkable.
    fn shape(&self, p: Vec2, h: f32) -> f32 {
        let (z, l) = self.floor_at(p);
        let inside = l.x >= self.x.0 && l.x <= self.x.1 && l.y >= self.y.0 && l.y <= self.y.1;
        if inside {
            // inside the bottom plate, just under the floor, so the ground meets the floor's edge (the field's 1 m
            // triangles span the edge)
            return z - 0.05;
        }
        let c = Vec2::new(l.x.clamp(self.x.0, self.x.1), l.y.clamp(self.y.0, self.y.1));
        let d = l.distance(c);
        if d > 16.0 {
            return h;
        }
        let e = self.frame.p(c.extend(0.0)).z - 0.05;
        // a metre-wide shelf level with the floor's edge, then the bank
        h.clamp(e - 0.7 * (d - 1.0).max(0.0), e + 0.65 * (d - 1.0).max(0.0))
    }
}

/// Everything the ground is shaped by, beyond the layout's constants.
pub struct Shaping {
    pub aprons: Vec<Apron>,
    river: Vec<Vec2>,
}

impl Shaping {
    pub fn new(aprons: Vec<Apron>) -> Self {
        Self { aprons, river: river() }
    }

    /// The places whose ground is flat (no rolls): middle and radius.
    fn flats() -> [(Vec2, f32); 12] {
        [
            (CAMP, 50.0),
            (PINEWATCH, 55.0),
            (SAWMILL, 45.0),
            (LIFEBOAT, 16.0),
            (RANGER, 22.0),
            (LANDING, 34.0),
            (DISH, 26.0),
            (LOOKOUT, 14.0),
            (MAST, 14.0),
            (Z4_SPUR, 10.0),
            (POD_STRAY, 10.0),
            (FIN_STRAY, 10.0),
        ]
    }

    /// The forest floor: the ridge and the rolls, before the scar, the gorge and the crater cut into it.
    pub fn natural(&self, p: Vec2) -> f32 {
        let fx = smoothstep(250.0, 330.0, p.x);
        let ridge = RIDGE_Z * smoothstep(RIDGE_Y.0, RIDGE_Y.1, p.y) * fx;
        let spur = 4.5 * (-(p.distance(Z4_SPUR) / 22.0).powi(2)).exp();
        let mast = 2.0 * (-(p.distance(MAST) / 20.0).powi(2)).exp();
        let rolls = 0.8 * (p.x / 47.0 + 0.7).sin() * (p.y / 39.0).cos() + 0.5 * ((p.x + 1.7 * p.y) / 31.0).sin();
        let mut mask: f32 = 1.0;
        for (c, r) in Self::flats() {
            mask = mask.min(smoothstep(r, r + 20.0, p.distance(c)));
        }
        let (dr, _) = river_dist(&self.river, p);
        mask = mask.min(smoothstep(GORGE_RIM_HW + 6.0, GORGE_RIM_HW + 40.0, dr));
        let (s, t) = st(p);
        if s > -40.0 && s < 700.0 {
            mask = mask.min(smoothstep(scar_w(s.max(0.0)) + 6.0, scar_w(s.max(0.0)) + 30.0, t.abs()));
        }
        mask = mask.min(smoothstep(CRATER_OUT_R, CRATER_OUT_R + 25.0, p.distance(crater())));
        // the roads stay gentle
        ridge + spur + mast + rolls * mask
    }

    /// The ground height at design point `p`.
    pub fn height(&self, p: Vec2) -> f32 {
        let nat = self.natural(p);
        let mut z = nat;

        // the scar: its floor, its walls and the berms thrown up either side
        let (s, t) = st(p);
        if s > -40.0 && s < 670.0 {
            let sc = s.clamp(0.0, 650.0);
            let (w, zf, fw) = (scar_w(sc), scar_floor(sc), scar_floor_hw(sc));
            let tt = if s < 0.0 {
                (t * t + (s * 3.0) * (s * 3.0)).sqrt()
            } else if s > 650.0 {
                (t * t + ((s - 650.0) * 3.0).powi(2)).sqrt()
            } else {
                t.abs()
            };
            let crest = nat + BERM_Z * smoothstep(0.0, 40.0, s);
            z = if tt <= fw {
                zf
            } else if tt <= w {
                lerp(zf, crest, (tt - fw) / (w - fw))
            } else if tt <= w + BERM_FALL {
                lerp(crest, nat, smoothstep(0.0, 1.0, (tt - w) / BERM_FALL)).max(nat)
            } else {
                nat
            };
        }

        // the Listener's crater, with the recovery crew's cut through its south rim
        let c = crater();
        let r = p.distance(c);
        if r < CRATER_OUT_R + 2.0 {
            let rim = crater_rim_z();
            let slope = 28f32.to_radians().tan();
            let bowl = if r <= CRATER_FLOOR_R {
                CRATER_FLOOR_Z
            } else if r <= CRATER_RIM_R {
                CRATER_FLOOR_Z + (r - CRATER_FLOOR_R) * slope
            } else {
                lerp(rim, nat, smoothstep(CRATER_RIM_R, CRATER_OUT_R, r))
            };
            z = bowl;
        }
        if p.y < c.y && r < CRATER_OUT_R + 14.0 {
            let dx = (p.x - c.x).abs();
            let k = ((r - CRATER_FLOOR_R) / (CRATER_OUT_R + 10.0 - CRATER_FLOOR_R)).clamp(0.0, 1.0);
            let cut = lerp(CRATER_FLOOR_Z, nat, k) + (dx - CRATER_CUT_HW).max(0.0);
            if r > CRATER_FLOOR_R - 1.0 {
                z = z.min(cut);
            }
        }

        // the earth banked against the hulls (after the scar, before the gorge)
        for a in &self.aprons {
            z = a.shape(p, z);
        }

        // the lip breach's mound, north of the Bow where it rides the rim
        let (lo_s, hi_s, lo_t, hi_t) = (628.0, 645.0, -20.5, -16.4);
        if s > lo_s - 8.0 && s < hi_s + 4.0 && t > lo_t - 8.0 && t < -16.0 {
            let ds = (lo_s - s).max(s - hi_s).max(0.0);
            let dt = (lo_t - t).max(t - hi_t).max(0.0);
            let mound = -0.3 - 0.6 * (ds * ds + dt * dt).sqrt();
            z = z.max(mound);
        }

        // the gorge: cliffs to a gravel floor, the river bed in the middle
        let (d, _) = river_dist(&self.river, p);
        if d < GORGE_RIM_HW {
            let g = if d < RIVER_HW - 1.0 {
                RIVER_BED_Z
            } else if d < RIVER_HW {
                lerp(RIVER_BED_Z, GORGE_FLOOR_Z, d - (RIVER_HW - 1.0))
            } else if d < GORGE_FLOOR_HW {
                GORGE_FLOOR_Z
            } else {
                lerp(GORGE_FLOOR_Z, z.min(0.0), (d - GORGE_FLOOR_HW) / (GORGE_RIM_HW - GORGE_FLOOR_HW))
            };
            z = z.min(g);
        }
        z
    }

    /// The height field over the play area.
    pub fn field(&self) -> Heightfield {
        let (x0, y0, x1, y1) = AREA;
        let nx = ((x1 - x0) / CELL).round() as usize + 1;
        let ny = ((y1 - y0) / CELL).round() as usize + 1;
        let mut h = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                h.push(self.height(Vec2::new(x0 + i as f32 * CELL, y0 + j as f32 * CELL)));
            }
        }
        Heightfield::new([x0, y0], CELL, nx, ny, h, |_| false).expect("a valid height field")
    }
}

/// The map's height field, built once.
pub fn field() -> Arc<Heightfield> {
    static FIELD: OnceLock<Arc<Heightfield>> = OnceLock::new();
    FIELD.get_or_init(|| Arc::new(Shaping::new(super::hulls::aprons()).field())).clone()
}

/// The ground height at design (x, y), from the field.
pub fn ground(x: f32, y: f32) -> f32 {
    field().height_at(Vec3::new(x, 0.0, -y)).unwrap_or(0.0)
}
