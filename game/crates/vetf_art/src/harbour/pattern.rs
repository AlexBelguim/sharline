//! The surface patterns, in Rust: the mirror of `cel.wgsl`'s pattern code (DIRECTION_LOG 73, 75; the numbers and the
//! paint table are [`super::surface`]'s). The shader draws; this is the same arithmetic on the CPU, so the tests can
//! say what a pattern does (its tones are steps, it fades to the flat colour, it does not smear down a cliff) and a
//! preview can be drawn without the game (`export_surface_preview`).
//!
//! A pattern is a **tone**: a number of stops (1 stop: twice as bright) the flat paint is shifted by at a place in
//! the world, built from a few masks that are each 0 or 1 with one antialiased pixel between (brush marks, not
//! gradients): a broad variation across metres in two or three steps, and the kind's fine marks. The tone is scaled
//! by the look's strength and fades to 0 with distance and where a pixel covers more than a mark, so a far or
//! bird's-eye view shows the flat colour.
//!
//! Every function here has the shader's name and argument order; keep the two in step.

use super::surface::{SurfaceUniform, lattice};
use bevy::prelude::*;

/// The kinds' ids in the uniform (`kind.x`).
pub const NONE: f32 = 0.0;
pub const GRASS: f32 = 1.0;
pub const DIRT: f32 = 2.0;
pub const GRAVEL: f32 = 3.0;
pub const SAND: f32 = 4.0;
pub const SNOW: f32 = 5.0;
pub const ROCK: f32 = 6.0;
pub const HARD: f32 = 7.0;
pub const STROKES: f32 = 8.0;
pub const BOARDS: f32 = 9.0;
pub const GRAIN: f32 = 10.0;
pub const ROOF: f32 = 11.0;

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A 0..1 value per integer cell and salt.
pub fn hash2(i: Vec2, salt: i32) -> f32 {
    lattice(IVec3::new(i.x as i32, i.y as i32, salt))
}

/// Value noise over the plane, 0..1, one lobe per unit.
pub fn noise2(p: Vec2, salt: i32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let a = mix(hash2(i, salt), hash2(i + Vec2::new(1.0, 0.0), salt), u.x);
    let b = mix(hash2(i + Vec2::new(0.0, 1.0), salt), hash2(i + Vec2::new(1.0, 1.0), salt), u.x);
    mix(a, b, u.y)
}

/// A step from 0 to 1 at `edge`, one pixel wide (`aa`: half a pixel in `x`'s units).
pub fn step_aa(edge: f32, x: f32, aa: f32) -> f32 {
    let w = aa.clamp(1e-4, 0.5);
    smoothstep(edge - w, edge + w, x)
}

/// `p` turned off the lattice's axes and bent by a slower noise, in units of `cell` metres: what the blobs and the
/// broad variation are read at, so their shapes are neither square nor in rows.
pub fn bent(p: Vec2, cell: Vec2, salt: i32) -> Vec2 {
    let g = p / cell;
    let w = noise2(g / 2.3 + Vec2::splat(17.0), salt + 50) - 0.5;
    Vec2::new(0.94 * g.x + 0.34 * g.y + 1.3 * w, -0.34 * g.x + 0.94 * g.y - 1.1 * w)
}

/// Brush blobs: 1 where the noise over cells of `cell` metres is above `thr`. A long cell gives strokes along x.
/// `fp`: the pixel's footprint (m).
pub fn blobs(p: Vec2, cell: Vec2, thr: f32, salt: i32, fp: f32) -> f32 {
    let n = noise2(bent(p, cell, salt), salt);
    step_aa(thr, n, 1.5 * fp / cell.x.min(cell.y))
}

/// Dabs: one short stroke (or a dot, `len` = 0) per cell of `cell` metres, in `density` of the cells, at any angle
/// within `spread` radians of the x axis. `len` and `wid`: the stroke's half length and half width as shares of the
/// cell (the two together under 0.45, so a stroke never leaves its cell). The cells lie at an angle of their own per
/// `salt`, so two layers of dabs never line up, and none lines up with the built world.
pub fn dabs(p: Vec2, cell: f32, len: f32, wid: f32, spread: f32, density: f32, salt: i32, fp: f32) -> f32 {
    let turn = salt as f32 * 2.399;
    let (ts, tc) = (turn.sin(), turn.cos());
    let g = Vec2::new(tc * p.x + ts * p.y, -ts * p.x + tc * p.y) / cell;
    let id = g.floor();
    if hash2(id, salt) > density {
        return 0.0;
    }
    let r1 = hash2(id, salt + 1);
    let r2 = hash2(id, salt + 2);
    let r3 = hash2(id, salt + 3);
    let r4 = hash2(id, salt + 4);
    let l = len * (0.55 + 0.45 * r3);
    let w = wid * (0.6 + 0.4 * r4);
    // the room the stroke has to move in its cell
    let room = (0.5 - l - w).max(0.0);
    let centre = Vec2::new(0.5 + (r1 - 0.5) * 2.0 * room, 0.5 + (r2 - 0.5) * 2.0 * room);
    let a = (r4 - 0.5) * 2.0 * spread + (r3 - 0.5) * spread;
    let (s, c) = a.sin_cos();
    let q = g - id - centre;
    let q = Vec2::new(c * q.x + s * q.y, -s * q.x + c * q.y);
    // the stroke narrows toward its ends
    let along = (q.x.abs() / l.max(1e-4)).min(1.0);
    let half = w * (1.0 - 0.55 * along * along);
    let d = Vec2::new((q.x.abs() - l).max(0.0), q.y).length();
    1.0 - step_aa(half, d, fp / cell)
}

/// The broad variation: -1, 0 or 1 (three steps) or -0.5 / 0.5 (two), in patches of `broad.x` metres, stretched by
/// `broad.w` along x.
pub fn broad_steps(p: Vec2, broad: Vec4, fp: f32) -> f32 {
    let cell = Vec2::new(broad.x * broad.w, broad.x);
    let m = noise2(bent(p, cell, 11), 11) * 0.65 + noise2(bent(p, cell * 0.37, 12), 12) * 0.35;
    let aa = 1.5 * fp / (broad.x * 0.37);
    if broad.z > 2.5 { step_aa(0.44, m, aa) + step_aa(0.56, m, aa) - 1.0 } else { step_aa(0.5, m, aa) - 0.5 }
}

/// A ground kind's fine marks at `p` (metres, in the plane the surface is seen in), in stops. `q` is `p` turned so
/// its x runs along the wind. `fine`: x: the marks' size (m), y: the first marks' tone, z: the second marks' tone,
/// w: how many there are (0..1). `height`: the world height (rock's strata).
pub fn ground_marks(kind: f32, p: Vec2, q: Vec2, height: f32, fine: Vec4, fp: f32) -> f32 {
    let s = fine.x;
    let (t1, t2, dens) = (fine.y, fine.z, fine.w);
    if kind == GRASS {
        // stroke tufts either way up, and mottling
        let dark = dabs(p, s, 0.3, 0.07, 1.2, dens, 100, fp);
        let pr = Vec2::new(0.8 * p.x + 0.6 * p.y, -0.6 * p.x + 0.8 * p.y) + Vec2::splat(7.3);
        let light = dabs(pr, s * 1.37, 0.3, 0.06, 1.2, dens * 0.8, 110, fp);
        let mottle = blobs(p, Vec2::splat(s * 4.0), 0.6, 120, fp);
        return t1 * (dark.max(0.6 * mottle)) + t2 * light * (1.0 - dark);
    }
    if kind == DIRT {
        // speckle, clods, a few pale stones
        let speck = dabs(p, s, 0.0, 0.16, 0.0, dens, 200, fp);
        let clods = blobs(p, Vec2::splat(s * 3.5), 0.63, 210, fp);
        let pale = dabs(p + Vec2::splat(3.1), s * 1.9, 0.06, 0.13, 3.0, dens * 0.5, 220, fp);
        return t1 * (speck.max(0.7 * clods)) + t2 * pale * (1.0 - speck);
    }
    if kind == GRAVEL {
        // pebble dots in three sizes
        let a = dabs(p, s, 0.05, 0.16, 3.0, dens, 300, fp);
        let b = dabs(p + Vec2::splat(1.7), s * 1.31, 0.06, 0.15, 3.0, dens, 310, fp);
        let c = dabs(p + Vec2::splat(5.9), s * 0.73, 0.0, 0.14, 0.0, dens * 0.7, 320, fp);
        return t1 * a.max(0.6 * c * (1.0 - b)) + t2 * b * (1.0 - a);
    }
    if kind == SAND {
        // ripples across the wind, in patches: a dark trough with a light crest beside it
        let v = q.x / s + (noise2(q / (s * 6.0), 400) - 0.5) * 2.4;
        let aa = fp / s;
        let trough = 1.0 - step_aa(0.14, (fract(v) - 0.5).abs(), aa);
        let crest = 1.0 - step_aa(0.11, (fract(v + 0.27) - 0.5).abs(), aa);
        let ripples = blobs(q, Vec2::new(s * 5.0, s * 11.0), 1.0 - dens, 410, fp);
        return (t1 * trough + t2 * crest) * ripples;
    }
    if kind == SNOW {
        // wind streaks (light, long) and slightly darker hollows between drifts
        let streak = blobs(q, Vec2::new(s * 9.0, s), 1.0 - 0.5 * dens, 500, fp);
        let hollow = blobs(q + Vec2::splat(13.7), Vec2::new(s * 6.0, s * 2.4), 1.0 - 0.55 * dens, 510, fp);
        return t1 * hollow * (1.0 - streak) + t2 * streak;
    }
    if kind == ROCK {
        // strata by height: beds of three tones with a dark line between, and cracks
        let h = height / s + (noise2(p / (s * 8.0), 600) - 0.5) * 1.3;
        let bed = h.floor();
        let tone = (hash2(Vec2::new(bed, 0.0), 610) * 3.0).floor() - 1.0;
        let aa = fp / s;
        let fh = fract(h);
        let seam = 1.0 - step_aa(0.04, fh.min(1.0 - fh), aa);
        let c = (noise2(p / (s * 3.0), 620) - 0.5).abs();
        let crack =
            (1.0 - step_aa(0.014, c, 0.5 * fp / (s * 3.0))) * step_aa(1.0 - dens, noise2(p / (s * 7.0), 630), 0.05);
        return t2 * tone * (1.0 - seam) + t1 * seam.max(crack);
    }
    if kind == HARD {
        // a faint grain: fine specks, pale flecks and blotches
        let speck = dabs(p, s, 0.0, 0.2, 0.0, dens, 700, fp);
        let fleck = dabs(p + Vec2::splat(2.3), s * 1.6, 0.05, 0.16, 3.0, dens * 0.6, 710, fp);
        let blotch = blobs(p, Vec2::splat(s * 9.0), 0.62, 720, fp);
        return t1 * speck.max(0.6 * blotch) + t2 * fleck * (1.0 - speck);
    }
    0.0
}

/// A built surface's fine marks at `p` (metres on the surface; x along the grain or the wall's length, y across it
/// or up it), in stops.
pub fn built_marks(kind: f32, p: Vec2, fine: Vec4, fp: f32) -> f32 {
    let s = fine.x;
    let (t1, t2, dens) = (fine.y, fine.z, fine.w);
    if kind == STROKES {
        // long brush strokes along the surface, darker and lighter
        let dark = blobs(p, Vec2::new(s * 7.0, s), 1.0 - 0.45 * dens, 800, fp);
        let light = blobs(p + Vec2::splat(9.1), Vec2::new(s * 5.0, s * 1.3), 1.0 - 0.4 * dens, 810, fp);
        return t1 * dark + t2 * light * (1.0 - dark);
    }
    if kind == BOARDS {
        // boards `s` wide along x: a seam between two, each board its own tone of three, grain streaks along it
        let b = p.y / s;
        let aa = fp / s;
        let f = fract(b);
        let seam = 1.0 - step_aa(0.05, f.min(1.0 - f), aa);
        let tone = (hash2(Vec2::new(b.floor(), 0.0), 900) * 3.0).floor() - 1.0;
        let grain = blobs(p + Vec2::new(b.floor() * 3.7, 0.0), Vec2::new(s * 9.0, s * 0.3), 1.0 - 0.4 * dens, 910, fp);
        return t2 * tone * (1.0 - seam) + t1 * seam.max(0.35 * grain);
    }
    if kind == GRAIN {
        // concrete and decks: specks, pale flecks, and faint streaks across x (down a wall)
        let speck = dabs(p, s, 0.0, 0.2, 0.0, dens, 1000, fp);
        let fleck = dabs(p + Vec2::splat(4.3), s * 1.7, 0.05, 0.16, 3.0, dens * 0.6, 1010, fp);
        let streak = blobs(p, Vec2::new(s * 3.0, s * 30.0), 0.66, 1020, fp);
        return t1 * speck.max(0.5 * streak) + t2 * fleck * (1.0 - speck);
    }
    if kind == ROOF {
        // courses `s` deep up the slope, each sheet (3.5 s long, laid half a sheet off the course below) a tone of three
        let row = (p.y / s).floor();
        let aa = fp / s;
        let fy = fract(p.y / s);
        let u = p.x / (s * 3.5) + 0.5 * row;
        let fx = fract(u);
        let seam = 1.0 - step_aa(0.04, fy.min(1.0 - fy), aa) * step_aa(0.012, fx.min(1.0 - fx), aa / 3.5);
        // most sheets the roof's own tone, some a step lighter or darker
        let r = hash2(Vec2::new(u.floor(), row), 1100);
        let tone = step_aa(1.0 - 0.2 * dens, r, 0.0) - (1.0 - step_aa(0.2 * dens, r, 0.0));
        return t2 * tone * (1.0 - seam) + t1 * seam;
    }
    0.0
}

/// How much of the fine marks and of the broad variation shows `dist` metres away where a pixel covers `fp` metres:
/// (fine, broad), each 0..1. `fade`: x, y: the fine marks fade out from x to y metres, z: the broad variation is gone
/// at z metres, w: the fine marks are gone where a pixel covers this share of their size.
pub fn fades(dist: f32, fp: f32, fine: Vec4, broad: Vec4, fade: Vec4) -> Vec2 {
    let near = 1.0 - smoothstep(fade.x, fade.y, dist);
    let sharp = 1.0 - smoothstep(0.4 * fade.w, fade.w, fp / fine.x);
    let far = 1.0 - smoothstep(0.5 * fade.z, fade.z, dist);
    let wide = 1.0 - smoothstep(0.12, 0.3, fp / broad.x);
    Vec2::new(near * sharp, far * wide)
}

/// The pattern's tone (stops, before the strength) of the surface at `world` (Bevy frame, metres) facing `normal`,
/// seen from `dist` metres with a pixel covering `fp` metres.
pub fn tone(u: &SurfaceUniform, world: Vec3, normal: Vec3, dist: f32, fp: f32) -> f32 {
    let kind = u.kind.x;
    if kind < 0.5 || u.kind.y <= 0.0 {
        return 0.0;
    }
    let f = fades(dist, fp, u.fine, u.broad, u.fade);
    if f.x <= 0.0 && f.y <= 0.0 {
        return 0.0;
    }
    let n = normal.normalize_or_zero();
    let dir = Vec2::new(u.kind.z, u.kind.w);
    let turn = |p: Vec2| Vec2::new(dir.x * p.x + dir.y * p.y, -dir.y * p.x + dir.x * p.y);
    if kind < 7.5 {
        // the ground: seen from above on flat ground, from the side on steep ground (so nothing smears down a
        // cliff), and a mix of the two between
        let top = smoothstep(0.55, 0.75, n.y.abs());
        let mut t = 0.0;
        if top > 0.0 {
            let p = Vec2::new(world.x, world.z);
            let q = turn(p);
            t += top
                * (f.y * u.broad.y * broad_steps(q, u.broad, fp) + f.x * ground_marks(kind, p, q, world.y, u.fine, fp));
        }
        if top < 1.0 {
            let p = if n.x.abs() > n.z.abs() { Vec2::new(world.z, world.y) } else { Vec2::new(world.x, world.y) };
            t += (1.0 - top)
                * (f.y * u.broad.y * broad_steps(p, u.broad, fp) + f.x * ground_marks(kind, p, p, world.y, u.fine, fp));
        }
        return t;
    }
    // a built surface: along the wall and up it (or up a roof's slope); a flat top along the look's direction
    let flat = n.y.abs() > 0.92;
    let mut p = if flat {
        turn(Vec2::new(world.x, world.z))
    } else {
        let h = Vec2::new(n.x, n.z).length().max(1e-4);
        let along = Vec2::new(-n.z, n.x) / h;
        Vec2::new(along.x * world.x + along.y * world.z, world.y / h)
    };
    if u.shade.w > 0.5 {
        p = Vec2::new(p.y, -p.x);
    }
    f.y * u.broad.y * broad_steps(p, u.broad, fp) + f.x * built_marks(kind, p, u.fine, fp)
}

/// What the lit colour is multiplied by for a pattern tone `t` (stops): the tone times the strength, and the darker
/// tones tinted toward `shade` (snow's hollows a little blue).
pub fn tint(u: &SurfaceUniform, t: f32) -> Vec3 {
    let stops = t * u.kind.y;
    let shade = Vec3::new(u.shade.x, u.shade.y, u.shade.z);
    Vec3::splat(2f32.powf(stops)) * Vec3::ONE.lerp(shade, (-stops * 4.0).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::Paint;
    use crate::harbour::surface::{Kind, Strength, SurfaceLook};

    fn sample(kind: Kind) -> (Paint, Vec3) {
        // (a paint of the kind, the normal the kind is usually seen on: Bevy frame)
        match kind {
            Kind::Grass => (Paint::Grass, Vec3::Y),
            Kind::Dirt => (Paint::ScarEarth, Vec3::Y),
            Kind::Gravel => (Paint::Grass, Vec3::Y),
            Kind::Sand => (Paint::Sand, Vec3::Y),
            Kind::Snow => (Paint::Snow, Vec3::Y),
            Kind::Rock => (Paint::Slate, Vec3::Z),
            Kind::Hard => (Paint::Asphalt, Vec3::Y),
            Kind::Strokes => (Paint::Cladding, Vec3::Z),
            Kind::Boards => (Paint::WoodDark, Vec3::Z),
            Kind::Grain => (Paint::Concrete, Vec3::Z),
            Kind::Roof => (Paint::RoofTerracotta, Vec3::new(0.0, 0.8, 0.6)),
        }
    }

    /// The kind's uniform at `strength` (gravel has no paint of its own yet: it borrows one).
    fn uniform(look: &SurfaceLook, kind: Kind, strength: Strength) -> SurfaceUniform {
        let mut look = look.clone();
        let (paint, _) = sample(kind);
        look.paints.insert(
            crate::harbour::surface::paint_name(paint),
            crate::harbour::surface::PaintLook { kind, amount: 1.0, grain: Default::default(), cover: None },
        );
        look.uniform_at(paint, look.level(strength))
    }

    /// A point on the surface the kind is seen on: `a` along it, `b` across or up it.
    fn place(n: Vec3, a: f32, b: f32) -> Vec3 {
        if n.y > 0.9 {
            Vec3::new(a, 2.0, b)
        } else if n.y > 0.1 {
            // a roof: up the slope
            Vec3::new(a, 6.0 + b * 0.6, -b * 0.8)
        } else {
            Vec3::new(a, b, 3.0)
        }
    }

    /// Every kind's pattern is tone steps: near the eye most of a surface sits on a few flat tones (marks with hard
    /// edges), it has both darker and lighter places, and no tone is further from the flat colour than the data's
    /// tones add up to.
    #[test]
    fn every_pattern_is_a_few_flat_tones() {
        let look = SurfaceLook::embedded();
        for kind in Kind::ALL {
            let u = uniform(&look, kind, Strength::Subtle);
            let (_, n) = sample(kind);
            let most = u.fine.y.abs() + u.fine.z.abs() + u.broad.y.abs();
            let mut tones: std::collections::BTreeMap<i32, u32> = Default::default();
            let (mut lo, mut hi) = (0.0f32, 0.0f32);
            let count = 160 * 160;
            for i in 0..160 {
                for j in 0..160 {
                    // 40 m x 40 m, a pixel 2 mm wide (right before the eye)
                    let t = tone(&u, place(n, i as f32 * 0.251 + 31.0, j as f32 * 0.251 - 12.0), n, 3.0, 0.002);
                    assert!(t.abs() <= most + 1e-4, "{kind:?}: a tone of {t} stops (at most {most})");
                    lo = lo.min(t);
                    hi = hi.max(t);
                    *tones.entry((t * 500.0).round() as i32).or_default() += 1;
                }
            }
            assert!(lo < -0.02 && hi > 0.02, "{kind:?}: tones {lo}..{hi}");
            let mut by_count: Vec<u32> = tones.values().copied().collect();
            by_count.sort_unstable_by(|a, b| b.cmp(a));
            let flat: u32 = by_count.iter().take(18).sum();
            assert!(flat as f32 > 0.85 * count as f32, "{kind:?}: {flat} of {count} samples on its 18 commonest tones");
            // off: the flat colour
            let off = uniform(&look, kind, Strength::Off);
            assert_eq!(tone(&off, place(n, 3.0, 4.0), n, 3.0, 0.002), 0.0);
            assert_eq!(tint(&off, -0.3), Vec3::ONE);
        }
        // a paint that is not in the table is flat whatever the strength
        let flat = look.uniform_at(Paint::Steel, 1.0);
        assert_eq!(tone(&flat, Vec3::new(3.0, 1.0, 4.0), Vec3::Y, 3.0, 0.002), 0.0);
    }

    /// The fade: full near the eye, gone past the fade distance and where a pixel covers a mark (a bird's-eye view),
    /// never growing with distance; the broad variation outlasts the fine marks.
    #[test]
    fn the_patterns_fade_to_the_flat_colour() {
        let look = SurfaceLook::embedded();
        for kind in Kind::ALL {
            let u = uniform(&look, kind, Strength::Strong);
            let near = fades(2.0, 0.002, u.fine, u.broad, u.fade);
            assert!(near.x > 0.99 && near.y > 0.99, "{kind:?}: {near}");
            let mut last = near;
            for d in 1..400 {
                let dist = d as f32 * 2.0;
                // a 1600 px wide, 80 degree view: a pixel covers about a thousandth of the distance
                let f = fades(dist, dist * 0.001, u.fine, u.broad, u.fade);
                assert!(f.x <= last.x + 1e-6 && f.y <= last.y + 1e-6, "{kind:?}: the fade grows at {dist} m");
                assert!(f.y >= f.x - 1e-6, "{kind:?}: the broad variation outlasts the fine marks ({dist} m)");
                last = f;
            }
            assert_eq!(last, Vec2::ZERO, "{kind:?}: flat at 800 m");
            assert_eq!(fades(u.fade.y + 1.0, 0.002, u.fine, u.broad, u.fade).x, 0.0);
            // a bird's-eye view from 300 m: a pixel covers 0.3 m or more, the fine marks are gone
            assert_eq!(fades(20.0, 0.6 * u.fine.x * u.fade.w.max(1.0) + 0.3, u.fine, u.broad, u.fade).x, 0.0);
            let (_, n) = sample(kind);
            assert_eq!(tone(&u, place(n, 5.0, 5.0), n, 900.0, 0.9), 0.0);
        }
    }

    /// Steady: the pattern is a function of the place (the same wherever the eye is, as long as it is near), and one
    /// pixel's step never jumps the tone by more than one mark's worth when a pixel is as big as the mark's edge
    /// (the antialiasing), so nothing crawls as the camera moves.
    #[test]
    fn the_patterns_are_fixed_in_the_world_and_antialiased() {
        let look = SurfaceLook::embedded();
        for kind in Kind::ALL {
            let u = uniform(&look, kind, Strength::Subtle);
            let (_, n) = sample(kind);
            let p = place(n, 17.3, 5.1);
            assert_eq!(tone(&u, p, n, 2.0, 0.004), tone(&u, p, n, 9.0, 0.004), "{kind:?}");
            // across 20 m in steps of a pixel (2 cm): the tone moves by less than its whole range per pixel
            let range = u.fine.y.abs() + u.fine.z.abs() + u.broad.y.abs();
            let mut big = 0;
            let n_steps = 1000;
            for i in 0..n_steps {
                let a = tone(&u, place(n, i as f32 * 0.02, 2.0), n, 6.0, 0.02);
                let b = tone(&u, place(n, (i + 1) as f32 * 0.02, 2.0), n, 6.0, 0.02);
                big += ((a - b).abs() > 0.75 * range) as u32;
            }
            assert!(big < n_steps / 50, "{kind:?}: {big} hard jumps in {n_steps} pixels");
        }
    }

    /// Nothing smears down a cliff: on a steep face a ground pattern is drawn from the side, so it changes with
    /// height as much as it changes along the ground on the flat; and rock's beds lie level.
    #[test]
    fn steep_ground_is_drawn_from_the_side() {
        let look = SurfaceLook::embedded();
        for kind in [Kind::Grass, Kind::Dirt, Kind::Snow, Kind::Rock] {
            let u = uniform(&look, kind, Strength::Subtle);
            let cliff = Vec3::new(0.0, 0.2, 0.98).normalize();
            let changes = |step: Vec3| {
                (0..600)
                    .filter(|&i| {
                        let p = Vec3::new(4.0, 3.0, 9.0) + step * i as f32;
                        (tone(&u, p, cliff, 4.0, 0.002) - tone(&u, p + step, cliff, 4.0, 0.002)).abs() > 1e-4
                    })
                    .count()
            };
            let (up, along) = (changes(Vec3::Y * 0.02), changes(Vec3::X * 0.02));
            assert!(up > 10 && along > 3, "{kind:?}: {up} changes up the cliff, {along} along it");
            assert!(up * 8 > along, "{kind:?}: smeared down the cliff ({up} changes up it, {along} along it)");
        }
        // rock: along a level line on a cliff the bed's tone holds for metres; up the cliff it changes every bed
        let u = uniform(&look, Kind::Rock, Strength::Subtle);
        let mut beds = std::collections::BTreeSet::new();
        for i in 0..200 {
            let h = i as f32 * 0.05;
            beds.insert((tone(&u, Vec3::new(2.0, h, 1.0), Vec3::Z, 4.0, 0.002) * 1000.0).round() as i32);
        }
        assert!(beds.len() >= 3, "strata show up a 10 m cliff");
    }

    /// The numbers of a piece of code, in order of size: every numeric literal outside comments (not the digits in
    /// names, as `Vec2`, `t1`, `f32`).
    fn numbers(code: &str) -> Vec<String> {
        let mut out = Vec::new();
        for line in code.lines() {
            let line = line.split("//").next().unwrap_or("");
            let c: Vec<char> = line.chars().collect();
            let mut i = 0;
            while i < c.len() {
                let named = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
                if c[i].is_ascii_digit() && !named {
                    let from = i;
                    while i < c.len()
                        && (c[i].is_ascii_digit() || (c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
                    {
                        i += 1;
                    }
                    let n: String = c[from..i].iter().collect();
                    out.push(format!("{}", n.parse::<f64>().unwrap()));
                } else {
                    i += 1;
                }
            }
        }
        out.sort();
        out
    }

    /// cel.wgsl draws what this module says: the same functions, the same kind ids and the same numbers in the marks
    /// (the shader's block between SURFACE-PATTERN-BEGIN and -END against this file's functions).
    #[test]
    fn the_shader_draws_the_same_marks() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let wgsl = std::fs::read_to_string(assets.join("shaders/cel.wgsl")).unwrap().replace(
            "
", "
",
        );
        let rust = include_str!("pattern.rs").replace(
            "
", "
",
        );
        let cut = |s: &str, from: &str, to: &str| {
            let a = s.find(from).unwrap_or_else(|| panic!("{from}"));
            let b = a + s[a..].find(to).unwrap_or_else(|| panic!("{to}"));
            s[a..b].to_string()
        };
        for f in [
            "hash2",
            "noise2",
            "step_aa",
            "bent",
            "blobs",
            "dabs",
            "broad_steps",
            "ground_marks",
            "built_marks",
            "fades",
        ] {
            assert!(
                wgsl.contains(&format!(
                    "
fn {f}("
                )),
                "cel.wgsl has {f}"
            );
            assert!(
                rust.contains(&format!(
                    "
pub fn {f}("
                )),
                "pattern.rs has {f}"
            );
        }
        // the marks, function by function
        let pairs = [
            ("fn hash2(", "fn dabs(", "pub fn hash2(", "pub fn dabs("),
            ("fn dabs(", "fn broad_steps(", "pub fn dabs(", "pub fn broad_steps("),
            ("fn broad_steps(", "fn ground_marks(", "pub fn broad_steps(", "pub fn ground_marks("),
            ("fn ground_marks(", "fn built_marks(", "pub fn ground_marks(", "pub fn built_marks("),
            ("fn built_marks(", "fn fades(", "pub fn built_marks(", "pub fn fades("),
            ("fn fades(", "fn wind_turn(", "pub fn fades(", "pub fn tone("),
        ];
        for (wa, wb, ra, rb) in pairs {
            assert_eq!(numbers(&cut(&wgsl, wa, wb)), numbers(&cut(&rust, ra, rb)), "{wa} and {ra} differ");
        }
        // the projections' thresholds and the tint
        let (w, r) =
            (cut(&wgsl, "fn pattern_tone(", "// SURFACE-PATTERN-END"), cut(&rust, "pub fn tone(", "#[cfg(test)]"));
        for n in ["0.55, 0.75", "0.92", "7.5", "4.0"] {
            assert!(w.contains(n) && r.contains(n), "{n}");
        }
        for (kind, name) in Kind::ALL
            .iter()
            .zip(["GRASS", "DIRT", "GRAVEL", "SAND", "SNOW", "ROCK", "HARD", "STROKES", "BOARDS", "GRAIN", "ROOF"])
        {
            assert!(wgsl.contains(&format!("const K_{name}: f32 = {:.1};", kind.id())), "K_{name}");
        }
    }

    /// Draws every kind for a look without the game: `<folder>/<kind>.ppm`, three panels each: 5 m seen near at the
    /// data's subtle strength, the same at strong, and 40 m seen from 40 m (subtle).
    #[test]
    #[ignore = "SURFACE_PREVIEW=<folder> cargo test -p vetf_art export_surface_preview -- --ignored"]
    fn export_surface_preview() {
        let dir = std::path::PathBuf::from(std::env::var("SURFACE_PREVIEW").expect("SURFACE_PREVIEW=<folder>"));
        let look = SurfaceLook::embedded();
        let size = 384usize;
        for kind in Kind::ALL {
            let (paint, n) = sample(kind);
            let paint = if kind == Kind::Gravel { Paint::Plinth } else { paint };
            let base = paint.srgb().map(|c| (c as f32 / 255.0).powf(2.2));
            let mut img = vec![0u8; size * 3 * size * 3];
            let panels = [(Strength::Subtle, 5.0, 3.0), (Strength::Strong, 5.0, 3.0), (Strength::Subtle, 40.0, 40.0)];
            for (k, (strength, span, dist)) in panels.into_iter().enumerate() {
                let u = uniform(&look, kind, strength);
                let fp = span / size as f32;
                for y in 0..size {
                    for x in 0..size {
                        let p = place(n, x as f32 * fp + 100.0, (size - y) as f32 * fp + 40.0);
                        let c = tint(&u, tone(&u, p, n, dist, fp));
                        let at = (y * size * 3 + k * size + x) * 3;
                        for ch in 0..3 {
                            img[at + ch] = ((base[ch] * c[ch]).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
                        }
                    }
                }
            }
            let mut out = format!("P6\n{} {}\n255\n", size * 3, size).into_bytes();
            out.extend(img);
            std::fs::write(dir.join(format!("{kind:?}.ppm").to_lowercase()), out).unwrap();
        }
    }
}
