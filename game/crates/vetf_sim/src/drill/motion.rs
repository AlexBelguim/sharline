//! The targets' motion: deterministic curves of the time since a target's spawn and its seed, so the host and every
//! client pose it the same way with nothing streamed (and the host can pose it at any past tick to check a claim).
//!
//! A motion gives an [`Offset`]: how far the target is moved along its sideways axis (`across`: the line across the
//! shooter's view, or a wall's right) and up from its base. Numbers come from `range_modes.ron`'s behaviours, scaled
//! by the difficulty when the target spawns ([`Motion::from_spec`]).

use super::data::MotionSpec;
use crate::rng::SplitMix;
use serde::{Deserialize, Serialize};

/// A target's motion, with its own numbers and seed (it travels on the wire with the target).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Motion {
    Static,
    /// A-D strafing within `room` (offsets from its spot, `room.0` <= 0 <= `room.1`): legs of `leg` length at up to
    /// `speed` (a smoothstep: top speed `speed`, average two thirds of it), pauses of `pause` between.
    Strafe {
        speed: f32,
        leg: (f32, f32),
        pause: (f32, f32),
        room: (f32, f32),
        seed: u64,
    },
    /// Behind a cover panel whose edge is at the base: hidden at `-hide` (behind it), out at `out` past it, on the
    /// `side` (+1 right, -1 left) of the cover; slides at up to `speed`, holds `hold`, waits hidden `wait`.
    Peek {
        out: f32,
        hide: f32,
        speed: f32,
        hold: (f32, f32),
        wait: (f32, f32),
        side: f32,
        seed: u64,
    },
    /// Rises out of the ground in `rise` (s), holds `hold`, sinks `sink` (m) in `rise`, waits down `wait`. Starts rising.
    Popup {
        rise: f32,
        hold: (f32, f32),
        wait: (f32, f32),
        sink: f32,
        seed: u64,
    },
    /// Drifts across a wall within `half` (half its width and height, m) on a smooth path at up to `speed`.
    Track {
        speed: f32,
        half: (f32, f32),
        seed: u64,
    },
}

/// Where a motion has moved its target: along its sideways axis, and up (m), and how far a pop-up has risen (1 =
/// fully up; 1 for the others).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offset {
    pub across: f32,
    pub up: f32,
    pub risen: f32,
}

impl Offset {
    const ZERO: Offset = Offset { across: 0.0, up: 0.0, risen: 1.0 };
}

/// 0 to 1 with zero speed at both ends (its peak slope is 1.5).
pub fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn roll(rng: &mut SplitMix, (a, b): (f32, f32)) -> f32 {
    a + (b - a) * rng.next_f32()
}

/// Segments of a motion are walked from the spawn; past this many the target holds where it is (a target up for
/// minutes stays put rather than costing more each frame).
const MAX_SEGMENTS: u32 = 4000;

impl Motion {
    /// A behaviour's motion for one target: speeds times `speed_mult`, the strafe kept within `room` (the area's
    /// sideways room at its spot, offsets), the peek on `side`.
    pub fn from_spec(spec: &MotionSpec, speed_mult: f32, room: (f32, f32), side: f32, seed: u64) -> Motion {
        match *spec {
            MotionSpec::Static | MotionSpec::Mixed(_) => Motion::Static,
            MotionSpec::Strafe { speed_mps, leg_m, pause_s, max_offset_m } => Motion::Strafe {
                speed: speed_mps * speed_mult,
                leg: leg_m,
                pause: pause_s,
                room: (room.0.max(-max_offset_m).min(0.0), room.1.min(max_offset_m).max(0.0)),
                seed,
            },
            MotionSpec::Peek { out_m, hide_m, speed_mps, hold_s, hide_s, .. } => Motion::Peek {
                out: out_m,
                hide: hide_m,
                speed: speed_mps * speed_mult,
                hold: hold_s,
                wait: hide_s,
                side: if side < 0.0 { -1.0 } else { 1.0 },
                seed,
            },
            MotionSpec::Popup { rise_s, hold_s, hide_s, sink_m } => {
                Motion::Popup { rise: rise_s / speed_mult.max(0.05), hold: hold_s, wait: hide_s, sink: sink_m, seed }
            }
        }
    }

    /// Where it is `t` seconds after its spawn.
    pub fn offset(&self, t: f32) -> Offset {
        let t = t.max(0.0);
        match *self {
            Motion::Static => Offset::ZERO,
            Motion::Strafe { speed, leg, pause, room, seed } => {
                Offset { across: strafe(speed, leg, pause, room, seed, t), ..Offset::ZERO }
            }
            Motion::Peek { out, hide, speed, hold, wait, side, seed } => {
                Offset { across: side * peek(out, hide, speed, hold, wait, seed, t), ..Offset::ZERO }
            }
            Motion::Popup { rise, hold, wait, sink, seed } => {
                let r = popup(rise, hold, wait, seed, t);
                Offset { across: 0.0, up: -(1.0 - r) * sink, risen: r }
            }
            Motion::Track { speed, half, seed } => {
                let (x, y) = track(speed, half, seed, t);
                Offset { across: x, up: y, risen: 1.0 }
            }
        }
    }
}

/// The strafe: from 0, legs alternate direction (a leg that would leave the room turns back), each a smoothstep of
/// its length at up to `speed`, a pause after each.
fn strafe(speed: f32, leg: (f32, f32), pause: (f32, f32), room: (f32, f32), seed: u64, t: f32) -> f32 {
    if speed <= 0.0 || room.1 - room.0 < 1e-3 {
        return 0.0;
    }
    let mut rng = SplitMix::from_parts(&[seed, 0x57AF]);
    let mut x = 0.0_f32;
    let mut dir = if rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
    let mut clock = 0.0_f32;
    for _ in 0..MAX_SEGMENTS {
        let len = roll(&mut rng, leg);
        let mut to = x + dir * len;
        if to < room.0 || to > room.1 {
            dir = -dir;
            to = (x + dir * len).clamp(room.0, room.1);
        }
        let d = to - x;
        // A smoothstep's peak speed is 1.5 x its average: this leg's time makes the peak `speed`.
        let dur = (d.abs() * 1.5 / speed).max(1e-3);
        if t < clock + dur {
            return x + d * smoothstep((t - clock) / dur);
        }
        clock += dur;
        x = to;
        let rest = roll(&mut rng, pause);
        if t < clock + rest {
            return x;
        }
        clock += rest;
        dir = -dir;
    }
    x
}

/// The peek, along the cover's side (-`hide` behind the edge .. `out` past it): wait hidden, slide out, hold, slide
/// back, and again. The first wait is a short one (a third of a roll), so it shows soon after it spawns.
fn peek(out: f32, hide: f32, speed: f32, hold: (f32, f32), wait: (f32, f32), seed: u64, t: f32) -> f32 {
    if speed <= 0.0 {
        return -hide;
    }
    let mut rng = SplitMix::from_parts(&[seed, 0x9EE6]);
    let slide = ((out + hide) * 1.5 / speed).max(1e-3);
    let mut clock = 0.0_f32;
    for k in 0..MAX_SEGMENTS {
        let w = roll(&mut rng, wait) * if k == 0 { 1.0 / 3.0 } else { 1.0 };
        let h = roll(&mut rng, hold);
        if t < clock + w {
            return -hide;
        }
        clock += w;
        if t < clock + slide {
            return -hide + (out + hide) * smoothstep((t - clock) / slide);
        }
        clock += slide;
        if t < clock + h {
            return out;
        }
        clock += h;
        if t < clock + slide {
            return out - (out + hide) * smoothstep((t - clock) / slide);
        }
        clock += slide;
    }
    -hide
}

/// The pop-up's rise (0 down .. 1 up): rise, hold, sink, wait down, and again.
fn popup(rise: f32, hold: (f32, f32), wait: (f32, f32), seed: u64, t: f32) -> f32 {
    let rise = rise.max(1e-3);
    let mut rng = SplitMix::from_parts(&[seed, 0x909A]);
    let mut clock = 0.0_f32;
    for _ in 0..MAX_SEGMENTS {
        let h = roll(&mut rng, hold);
        let w = roll(&mut rng, wait);
        if t < clock + rise {
            return smoothstep((t - clock) / rise);
        }
        clock += rise;
        if t < clock + h {
            return 1.0;
        }
        clock += h;
        if t < clock + rise {
            return 1.0 - smoothstep((t - clock) / rise);
        }
        clock += rise;
        if t < clock + w {
            return 0.0;
        }
        clock += w;
    }
    0.0
}

/// The tracking path: on each axis two sines of the seed's phases (the second faster, at an odd ratio, so the path
/// never quite repeats), within `half`; the frequencies hold the speed under `speed` (80 % of it across, 60 % up).
fn track(speed: f32, half: (f32, f32), seed: u64, t: f32) -> (f32, f32) {
    let mut rng = SplitMix::from_parts(&[seed, 0x7EAC]);
    let mut phase = || rng.next_f32() * std::f32::consts::TAU;
    let (p1, p2, p3, p4) = (phase(), phase(), phase(), phase());
    // |d/dt (0.62 sin(kt) + 0.38 sin(1.73 kt))| <= 1.2774 k.
    let axis = |h: f32, share: f32, ratio: f32, a: f32, b: f32| {
        if h <= 1e-4 {
            return 0.0;
        }
        let k = speed * share / (h * (0.62 + 0.38 * ratio));
        h * (0.62 * (k * t + a).sin() + 0.38 * (ratio * k * t + b).sin())
    };
    (axis(half.0, 0.8, 1.73, p1, p2), axis(half.1, 0.6, 1.41, p3, p4))
}
