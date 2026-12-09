//! The ground's and the big surfaces' look (DIRECTION_LOG 73-75; game/DESIGN_DELTAS.md "Ground and surface look"):
//! what the cel material ([`super::Cel`]) is told about a paint besides its colour. Every number is in
//! `game/assets/data/surface_look.ron`; [`uniform`] packs a paint's share of it for the shader (`cel.wgsl`,
//! `cel_blend_prepass.wgsl`), and [`super::material`] puts it on every cel material, so a map gets it with no code
//! of its own.
//!
//! **The blend between two ground paints** (DIRECTION_LOG 74, "wherever terrain changes happen there are weird
//! triangle artifacts"). The contract a map's art follows:
//!
//! - Where ground paint A meets paint B, A's mesh runs on past the true border as a skirt [`BlendData::width_m`]
//!   wide, laid over B's ground: [`super::mesh::ArtMesh::poly_w`] / `tri_w`, which lift it like a mark.
//! - Each skirt corner carries a weight: 1 on the border, 0 at the skirt's outer edge.
//! - The shader drops every skirt pixel whose weight is under a noise of its place in the world ([`blend_keeps`]),
//!   the same in the main pass, the prepass and the shadow pass. So the two colours meet along a broken, lobed,
//!   still hard edge that stays put in the world, instead of along the triangles' edges.
//!
//! ```ignore
//! let look = SurfaceLook::current();
//! let out = (b_side - border_mid).normalize() * look.blend.width_m;       // from A's border out over B's ground
//! // the border's two corners (weight 1), then the same two pushed out over B (weight 0), on B's ground heights
//! art.poly_w(Paint::Grass, &[p0, p1, on_ground(p1 + out), on_ground(p0 + out)], Vec3::Z, &[1.0, 1.0, 0.0, 0.0]);
//! ```
//!
//! The functions here that mirror the shader ([`lattice`], [`value_noise`], [`blend_edge`]) are the shader's own
//! arithmetic (an integer hash, so the two agree to rounding), tested here.

use super::Paint;
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use serde::Deserialize;
use std::sync::{Arc, RwLock};

/// `surface_look.ron` `blend`: where two ground paints meet.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct BlendData {
    /// How far a skirt runs past the border (m).
    pub width_m: f32,
    /// The edge noise: the size of its big lobes and of its small breaks (m).
    pub lobe_m: f32,
    pub break_m: f32,
    /// The breaks' share of the noise (0..1).
    pub break_share: f32,
    /// How much of the skirt's width the edge wanders over (1: about the middle half; 2: nearly all of it).
    pub gain: f32,
}

impl BlendData {
    /// The shader's `surface.blend`: x: lobe size (m), y: break size (m), z: the breaks' share, w: gain.
    pub fn uniform(&self) -> Vec4 {
        Vec4::new(self.lobe_m.max(0.02), self.break_m.max(0.01), self.break_share.clamp(0.0, 1.0), self.gain.clamp(0.1, 4.0))
    }
}

/// `game/assets/data/surface_look.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SurfaceLook {
    pub blend: BlendData,
}

const LOOK_RON: &str = include_str!("../../../../assets/data/surface_look.ron");

/// The data in use: read on first use, and again by [`SurfaceLook::reload`].
static CURRENT: RwLock<Option<Arc<SurfaceLook>>> = RwLock::new(None);

impl SurfaceLook {
    pub fn embedded() -> Self {
        ron::from_str(LOOK_RON).expect("game/assets/data/surface_look.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("surface_look.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The data in use (read from the data folder the first time).
    pub fn current() -> Arc<SurfaceLook> {
        if let Some(d) = CURRENT.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
            return d.clone();
        }
        Self::reload()
    }

    /// Reads the data folder's file again: materials made from now on take the new numbers.
    pub fn reload() -> Arc<SurfaceLook> {
        let d = Arc::new(Self::load());
        *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(d.clone());
        d
    }
}

/// The shader's `Surface` uniform (binding 101 of the cel material; see cel.wgsl). All zero: nothing but the paint's
/// flat colour, and no blend cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SurfaceUniform {
    /// The blend edge's noise ([`BlendData::uniform`]); x = 0: a mesh's vertex colours cut nothing.
    pub blend: Vec4,
}

/// What the cel material of `paint` is told about its surface.
pub fn uniform(_paint: Paint) -> SurfaceUniform {
    let look = SurfaceLook::current();
    SurfaceUniform { blend: look.blend.uniform() }
}

// ---------------------------------------------------------------------------------------------- the shader's mirrors

/// A 0..1 value on an integer lattice point (cel.wgsl `lattice`): an integer hash, so the shader and this agree.
pub fn lattice(i: IVec3) -> f32 {
    let (x, y, z) = (i.x as u32, i.y as u32, i.z as u32);
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ z.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Value noise over the lattice, 0..1, smooth (cel.wgsl `value_noise`): one lobe per unit.
pub fn value_noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let i = i.as_ivec3();
    let at = |x: i32, y: i32, z: i32| lattice(i + IVec3::new(x, y, z));
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(at(0, 0, 0), at(1, 0, 0), u.x);
    let x10 = lerp(at(0, 1, 0), at(1, 1, 0), u.x);
    let x01 = lerp(at(0, 0, 1), at(1, 0, 1), u.x);
    let x11 = lerp(at(0, 1, 1), at(1, 1, 1), u.x);
    lerp(lerp(x00, x10, u.y), lerp(x01, x11, u.y), u.z)
}

/// The weight under which a skirt pixel at `world` (Bevy frame, metres) is dropped (cel.wgsl `blend_edge`), for the
/// uniform's `blend`: big lobes with smaller breaks, kept off 0 and 1 so a weight of 1 always stays and a weight of 0
/// always goes.
pub fn blend_edge(world: Vec3, blend: Vec4) -> f32 {
    let a = value_noise(world / blend.x);
    let b = value_noise(world / blend.y + Vec3::new(19.7, 7.3, 31.1));
    let n = a + (b - a) * blend.z;
    ((n - 0.5) * blend.w + 0.5).clamp(0.03, 0.97)
}

/// Whether a skirt pixel of weight `w` at `world` (Bevy frame) is drawn.
pub fn blend_keeps(w: f32, world: Vec3, blend: Vec4) -> bool {
    w >= blend_edge(world, blend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_loads_and_the_blend_is_a_narrow_skirt() {
        let d = SurfaceLook::embedded();
        assert!((0.5..=1.0).contains(&d.blend.width_m), "{:?}", d.blend);
        assert!(d.blend.lobe_m > d.blend.break_m && d.blend.break_m > 0.05, "{:?}", d.blend);
        let u = uniform(Paint::Grass);
        assert!(u.blend.x > 0.0, "every paint's material can cut a skirt");
        assert_eq!(SurfaceUniform::default().blend, Vec4::ZERO, "the default cuts nothing");
    }

    #[test]
    fn the_noise_is_steady_smooth_and_spread() {
        assert_eq!(lattice(IVec3::new(3, -4, 5)), lattice(IVec3::new(3, -4, 5)));
        assert_ne!(lattice(IVec3::new(3, -4, 5)), lattice(IVec3::new(3, -4, 6)));
        // on a lattice point the noise is that point's value
        let p = IVec3::new(-7, 2, 11);
        assert!((value_noise(p.as_vec3()) - lattice(p)).abs() < 1e-6);
        // smooth: a millimetre's step moves it by little, also across a cell's border and through zero
        let (mut lo, mut hi, mut sum) = (1.0f32, 0.0f32, 0.0f32);
        let n = 4000;
        for k in 0..n {
            let p = Vec3::new(k as f32 * 0.137 - 200.0, (k % 37) as f32 * 0.41 - 3.0, k as f32 * 0.071 - 150.0);
            let v = value_noise(p);
            assert!((0.0..=1.0).contains(&v));
            assert!((value_noise(p + Vec3::splat(0.001)) - v).abs() < 0.01, "a jump at {p}");
            lo = lo.min(v);
            hi = hi.max(v);
            sum += v;
        }
        assert!(lo < 0.15 && hi > 0.85, "{lo}..{hi}");
        assert!((sum / n as f32 - 0.5).abs() < 0.03, "mean {}", sum / n as f32);
    }

    /// The blend edge: the border (weight 1) is never cut and the outer edge (weight 0) always is; in between about
    /// half stays, in runs (lobes), not as single-pixel dither; and it is the same wherever the camera is (a function
    /// of the place alone).
    #[test]
    fn the_blend_edge_is_broken_hard_and_fixed_in_the_world() {
        let blend = SurfaceLook::embedded().blend.uniform();
        let (mut kept, mut flips, n) = (0, 0, 20_000);
        let mut last = false;
        for k in 0..n {
            // along a border, a centimetre a step, in the skirt's middle
            let p = Vec3::new(k as f32 * 0.01 - 60.0, 3.2, 41.5);
            assert!(blend_keeps(1.0, p, blend) && !blend_keeps(0.0, p, blend));
            let e = blend_edge(p, blend);
            assert!((0.03..=0.97).contains(&e));
            let keep = blend_keeps(0.5, p, blend);
            kept += keep as u32;
            flips += (k > 0 && keep != last) as u32;
            last = keep;
        }
        let share = kept as f32 / n as f32;
        assert!((0.35..=0.65).contains(&share), "{share} of the skirt's middle is kept");
        // 200 m of border: the edge crosses the middle some hundreds of times (lobes of decimetres), not thousands
        assert!((60..1500).contains(&flips), "{flips} crossings in 200 m");
        // the edge wanders over most of the width: some places keep a weight of 0.2, some drop one of 0.8
        let far = (0..n).filter(|&k| blend_keeps(0.2, Vec3::new(k as f32 * 0.01, 0.0, 7.0), blend)).count();
        let near = (0..n).filter(|&k| !blend_keeps(0.8, Vec3::new(k as f32 * 0.01, 0.0, 7.0), blend)).count();
        assert!(far > 0 && near > 0 && far < n as usize / 4 && near < n as usize / 4, "{far} {near}");
    }
}
