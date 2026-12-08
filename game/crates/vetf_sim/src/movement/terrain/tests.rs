use super::*;
use crate::data::{GameData, WeightClass};
use crate::input::{Buttons, InputFrame};
use crate::level::Level;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use crate::movement::{MoveMode, MoveModifiers, MoveState, step};
use crate::rng::SplitMix;
use std::sync::Arc;

/// A field over design x 0..(n-1)*cell, y 0..(n-1)*cell with heights from `f(x, y)` (design metres).
fn field(n: usize, cell: f32, f: impl Fn(f32, f32) -> f32) -> Heightfield {
    let mut h = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            h.push(f(i as f32 * cell, j as f32 * cell));
        }
    }
    Heightfield::new([0.0, 0.0], cell, n, n, h, |_| false).unwrap()
}

fn world(hf: Heightfield) -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.terrain = Some(TerrainRef(Arc::new(hf)));
    w
}

/// Design (x, y, z) to Bevy.
fn b(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, z, -y)
}

/// Where an axis-aligned box (`half`) centred over design (x, y) rests: its centre height when the highest ground
/// under its footprint is just below its bottom face (on a slope that is the uphill edge, not the centre).
fn rest_y(hf: &Heightfield, x: f32, y: f32, half: Vec3, gap: f32) -> f32 {
    let mut top = f32::NEG_INFINITY;
    for a in 0..=16 {
        for c in 0..=16 {
            let (dx, dy) = (half.x * (a as f32 / 8.0 - 1.0), half.z * (c as f32 / 8.0 - 1.0));
            top = top.max(hf.height_at(b(x + dx, y + dy, 0.0)).unwrap());
        }
    }
    top + half.y + gap
}

fn rolling(x: f32, y: f32) -> f32 {
    1.2 * (x * 0.31).sin() + 0.8 * (y * 0.23 + 0.5).cos() + 0.3 * ((x + y) * 0.9).sin()
}

#[test]
fn rays_hit_a_tilted_plane_exactly() {
    let f = |x: f32, y: f32| 2.0 + 0.1 * x - 0.05 * y;
    let w = world(field(40, 1.0, f));
    let mut rng = SplitMix::new(1);
    for _ in 0..200 {
        let (x, y) = (1.0 + rng.next_f32() * 37.0, 1.0 + rng.next_f32() * 37.0);
        let (d, n) = w.raycast(b(x, y, 20.0), Vec3::NEG_Y, 40.0).expect("hits the ground");
        // The trace stops SKIN short of the surface along its normal, as for brushes.
        assert!((20.0 - d - f(x, y)).abs() < 3e-3, "height at ({x}, {y}): {}", 20.0 - d - f(x, y));
        let want = Vec3::new(-0.1, 1.0, -0.05).normalize();
        assert!(n.abs_diff_eq(want, 1e-4), "{n} vs {want}");
        let hf = w.terrain.as_ref().unwrap();
        assert!((hf.height_at(b(x, y, 0.0)).unwrap() - f(x, y)).abs() < 1e-4);
        assert!(hf.normal_at(b(x, y, 0.0)).unwrap().abs_diff_eq(want, 1e-4));
    }
}

#[test]
fn a_box_lands_on_the_ground_and_starts_inside_below_it() {
    let w = world(field(20, 1.0, |_, _| 3.0));
    let half = Vec3::new(0.32, 0.9, 0.32);
    let t = w.trace_box(b(10.0, 10.0, 8.0), b(10.0, 10.0, 0.0), half);
    assert!(t.hit() && t.walkable && t.normal.abs_diff_eq(Vec3::Y, 1e-5));
    assert!((t.end.y - (3.0 + 0.9)).abs() < 0.01, "{}", t.end);
    let sunk = w.trace_box(b(10.0, 10.0, 3.5), b(10.0, 10.0, 3.5), half);
    assert!(sunk.start_solid, "a box with its feet under the surface is inside the ground");
    let push = w.push_out(b(10.0, 10.0, 3.85), half, 0.35).expect("pushed up out of the ground");
    assert!(push.y > 0.04 && push.y < 0.1 && push.x.abs() < 1e-4 && push.z.abs() < 1e-4, "{push}");
    assert!(w.box_free(b(10.0, 10.0, 3.85) + push, half));
}

/// A long, shallow ray (a bullet across the map) walks the grid; it must find exactly what testing every quad does.
#[test]
fn long_rays_match_testing_every_quad() {
    let hf = field(160, 2.0, rolling);
    let w = world(hf.clone());
    let mut rng = SplitMix::new(7);
    let mut hits = 0;
    for _ in 0..150 {
        let a = b(4.0 + rng.next_f32() * 310.0, 4.0 + rng.next_f32() * 310.0, 2.5 + rng.next_f32() * 3.0);
        let to = b(4.0 + rng.next_f32() * 310.0, 4.0 + rng.next_f32() * 310.0, -1.0 + rng.next_f32() * 4.0);
        let fast = w.trace_box(a, to, Vec3::ZERO);
        let mut slow = Trace { fraction: 1.0, end: to, normal: Vec3::ZERO, start_solid: false, walkable: true };
        for j in 0..hf.ny - 1 {
            for i in 0..hf.nx - 1 {
                hf.clip_quad(i, j, a, to, Vec3::ZERO, false, &mut slow);
            }
        }
        assert_eq!(fast.start_solid, slow.start_solid);
        assert!((fast.fraction - slow.fraction).abs() < 1e-6, "{} vs {}", fast.fraction, slow.fraction);
        if fast.hit() {
            hits += 1;
            assert!(fast.normal.abs_diff_eq(slow.normal, 1e-6));
        }
    }
    assert!(hits > 20 && hits < 150, "the sample mixes hits and misses: {hits}");
}

/// A box sliding up a slope and over its crest must not snag on the far side's prisms, the classic ghost-edge bug
/// of expanded planes. The ridge runs along a quad edge (x = 10) and along the diagonals (x = y).
#[test]
fn a_box_slides_over_crests_without_snagging() {
    let half = Vec3::new(0.32, 0.9, 0.32);
    let ridge_f = field(24, 1.0, |x, _| 5.0 - 0.3 * (x - 10.0).abs());
    let ridge = world(ridge_f.clone());
    // Up the west slope, parallel to it and 1 cm clear of it, until the centre is over the crest.
    let start = b(6.0, 12.0, rest_y(&ridge_f, 6.0, 12.0, half, 0.01));
    let crest = b(10.0, 12.0, rest_y(&ridge_f, 10.0, 12.0, half, 0.01));
    let up = b(9.0, 12.0, rest_y(&ridge_f, 9.0, 12.0, half, 0.01));
    let t = ridge.trace_box(start, up, half);
    assert!(!t.hit(), "snagged on the slope at {} with normal {}", t.end, t.normal);
    let t = ridge.trace_box(up.with_y(crest.y), crest, half);
    assert!(!t.hit(), "snagged on the crest at {} with normal {}", t.end, t.normal);
    // And on over it, level: the far slope falls away, nothing to hit.
    let t = ridge.trace_box(crest, crest + Vec3::X * 4.0, half);
    assert!(!t.hit(), "snagged past the crest at {} ({})", t.end, t.normal);
    let diag_f = field(24, 1.0, |x, y| 5.0 - 0.25 * (x - y).abs());
    let diag = world(diag_f.clone());
    let top = b(12.0, 12.0, rest_y(&diag_f, 12.0, 12.0, half, 0.01));
    let t = diag.trace_box(b(11.0, 12.0, top.y), top, half);
    assert!(!t.hit(), "snagged on the diagonal crest at {} ({})", t.end, t.normal);
    let t = diag.trace_box(top, top + Vec3::X * 3.0, half);
    assert!(!t.hit(), "snagged past the diagonal crest at {} ({})", t.end, t.normal);
    // A real bump is still a bump: level across the crest from lower down hits the slope.
    let t = ridge.trace_box(b(6.0, 12.0, 4.0 + half.y), b(14.0, 12.0, 4.0 + half.y), half);
    assert!(t.hit() && t.normal.x < 0.0 && t.normal.y > 0.5, "{}", t.normal);
}

/// The movement controller on rolling ground: sprinting keeps nearly full speed, stays on the ground and never
/// sinks into it or floats above it.
#[test]
fn a_player_sprints_across_rolling_ground() {
    let d = GameData::embedded();
    let hf = field(120, 1.0, |x, y| 0.5 * rolling(x * 0.5, y * 0.5));
    let mut level = Level { name: "terrain".into(), kill_y: -50.0, ..Default::default() };
    level.world = world(hf.clone());
    let m = MoveModifiers {
        env: crate::map_env::MoveEffect::NONE,
        weight: WeightClass::None,
        fx: d.armor.effects(WeightClass::None),
        speed_mult: 1.0,
        gear_mult: 1.0,
        legs_broken: false,
        no_jetpack: false,
    };
    for (yaw, from) in
        [(0.0, b(30.0, 10.0, 0.0)), (-0.8, b(15.0, 20.0, 0.0)), (std::f32::consts::PI * 0.6, b(80.0, 60.0, 0.0))]
    {
        let ground = hf.height_at(from).unwrap();
        let mut st = MoveState::spawn(from.with_y(ground + 0.01), d.movement.jetpack.fuel_s);
        let inp = InputFrame {
            movement: glam::Vec2::Y,
            yaw,
            pitch: 0.0,
            buttons: Buttons(Buttons::SPRINT),
            ..Default::default()
        };
        let start = st.pos;
        let mut grounded = 0;
        let half = Vec3::new(0.32, 0.9, 0.32);
        for _ in 0..180 {
            step(&d, &level, &mut st, &inp, &m, 1.0 / 60.0);
            let under = hf.height_at(st.pos).unwrap();
            assert!(st.pos.y > under - 0.01, "sank into the ground: {} under {under}", st.pos);
            if st.mode == MoveMode::Ground {
                grounded += 1;
                // The feet box rests on the highest ground under its footprint (the uphill edge on a slope).
                let rest = rest_y(&hf, st.pos.x, -st.pos.z, half, 0.0) - half.y;
                assert!(st.pos.y < rest + 0.03, "floating on the ground: {} over {rest}", st.pos);
            }
        }
        let run = (st.pos - start).with_y(0.0).length();
        assert!(run > 0.9 * 7.0 * 3.0, "sprinted only {run} m in 3 s from {start}");
        assert!(grounded > 150, "left the ground too often: {grounded} of 180 ticks");
    }
}

#[test]
fn holes_let_everything_through() {
    let hf = Heightfield::new([0.0, 0.0], 1.0, 10, 10, vec![1.0; 100], |k| k == 4 * 10 + 4).unwrap();
    assert!(hf.is_hole(3, 3) && hf.is_hole(4, 4) && !hf.is_hole(5, 5));
    let w = world(hf);
    assert!(w.raycast(b(4.5, 4.5, 5.0), Vec3::NEG_Y, 10.0).is_none(), "over a hole");
    assert!(w.raycast(b(6.5, 6.5, 5.0), Vec3::NEG_Y, 10.0).is_some(), "next to it");
    assert_eq!(w.terrain.as_ref().unwrap().height_at(b(4.5, 4.5, 0.0)), None);
}

#[test]
fn u16_encoding_and_serde_round_trip() {
    let raw: Vec<u16> = (0..16u16).map(|v| if v == 5 { HOLE_U16 } else { 32_000 + v * 100 }).collect();
    let hf = Heightfield::from_u16([10.0, -5.0], 2.0, 4, 4, &raw, -32.0, 0.001).unwrap();
    assert!((hf.sample(1, 0) - 0.1).abs() < 1e-5);
    assert!(hf.is_hole(0, 0) && hf.is_hole(1, 1) && !hf.is_hole(2, 2));
    let w = world(hf);
    let json = serde_json::to_string(&w).unwrap();
    let back: CollisionWorld = serde_json::from_str(&json).unwrap();
    assert_eq!(back, w);
}

/// The grid broad phase must give exactly the plain scan's answer for rays, short sweeps and long sweeps.
#[test]
fn indexed_traces_match_the_plain_scan() {
    let mut rng = SplitMix::new(99);
    let mut plain = CollisionWorld::default();
    for k in 0..900 {
        let c = Vec3::new(rng.next_signed() * 400.0, rng.next_f32() * 6.0, rng.next_signed() * 400.0);
        let s = Vec3::new(0.2 + rng.next_f32() * 6.0, 0.2 + rng.next_f32() * 4.0, 0.2 + rng.next_f32() * 6.0);
        let kind = [BrushKind::Solid, BrushKind::PlayerClip, BrushKind::BulletOnly][k % 3];
        plain.push(Brush::cuboid(c - s, c + s, kind));
    }
    plain.push(Brush::cuboid(
        Vec3::new(-2000.0, 40.0, -2000.0),
        Vec3::new(2000.0, 41.0, 2000.0),
        BrushKind::PlayerClip,
    ));
    let mut indexed = plain.clone();
    indexed.build_index();
    assert!(indexed.indexed() && !plain.indexed());
    assert_eq!(indexed, plain, "the index is not part of the geometry");
    for k in 0..600 {
        let a = Vec3::new(rng.next_signed() * 420.0, rng.next_f32() * 8.0, rng.next_signed() * 420.0);
        let len = [0.3, 4.0, 60.0, 600.0][k % 4];
        let dir = Vec3::new(rng.next_signed(), rng.next_signed() * 0.1, rng.next_signed()).normalize_or(Vec3::X);
        let half = [Vec3::ZERO, Vec3::new(0.32, 0.9, 0.32), Vec3::splat(0.06)][k % 3];
        let (p, q) = (plain.trace_box(a, a + dir * len, half), indexed.trace_box(a, a + dir * len, half));
        assert_eq!((p.fraction, p.normal, p.start_solid), (q.fraction, q.normal, q.start_solid), "box sweep {k}");
        let (p, q) = (plain.raycast(a, dir, len), indexed.raycast(a, dir, len));
        assert_eq!(p, q, "ray {k}");
        let (p, q) = (plain.trace_throwable(a, a + dir * len, half), indexed.trace_throwable(a, a + dir * len, half));
        assert_eq!((p.fraction, p.normal), (q.fraction, q.normal), "throwable {k}");
        assert_eq!(plain.push_out(a, half, 0.35), indexed.push_out(a, half, 0.35), "push out {k}");
    }
    indexed.push(Brush::cuboid(Vec3::ZERO, Vec3::ONE, BrushKind::Solid));
    assert!(!indexed.indexed(), "a later push drops the stale index");
}
