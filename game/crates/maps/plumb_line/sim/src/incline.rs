//! The Rim's inclined lifts (STORY_LAYOUT.md 8): each a 3 m stair beside a 3 m track in an old ramp's footprint, a
//! level car on the track. The Shift Incline's car is a scripted mover (one of [`super::climber::pieces`]): up, a
//! wait at the top, down, a wait at the foot, a pure function of the raid's time like the climber. The Camp Hoist's
//! car is stuck two thirds of the way up, a still ledge (the level's own brushes, [`car_boxes`]).
//!
//! The track lies in a bed of ballast on a scree rib up the Rim's face (the height field's, `terrain`): the moving
//! car's bed is a brush no one can stand on, so no one is under the car where it comes down.

use super::climber::{MoverPiece, Part};
use super::data::Incline;
use crate::maps::Rect;
use crate::movement::collision::{BrushKind, Look};

/// How far up the track (0 the foot, 1 the head) its middle is at `t` seconds
/// of the raid. Each run eases in and out (a smoothstep), so riders are carried without a jolt.
pub fn along(i: &Incline, t: f64) -> f32 {
    if let Some(f) = i.stuck_at {
        return f.clamp(0.0, 1.0);
    }
    let period = (i.up_s + i.top_s + i.down_s + i.bottom_s) as f64;
    if period <= 0.0 {
        return 0.0;
    }
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let s = t.rem_euclid(period) as f32;
    if s < i.up_s {
        ease(s / i.up_s)
    } else if s < i.up_s + i.top_s {
        1.0
    } else if s < i.up_s + i.top_s + i.down_s {
        1.0 - ease((s - i.up_s - i.top_s) / i.down_s)
    } else {
        0.0
    }
}

/// The car's deck height (design z) at `f` of the way up.
pub fn deck_z(i: &Incline, f: f32) -> f32 {
    i.foot_z + (i.head_z - i.foot_z) * f
}

/// The car's footprint at `f` of the way up: at the foot it fills the track's first `car_len_m`, at the head its
/// last, flush with the Rim's edge.
pub fn car_rect(i: &Incline, f: f32) -> Rect {
    let y0 = i.foot_y + (i.head_y - i.foot_y - i.car_len_m) * f;
    Rect::new(i.track_x.0, y0, i.track_x.1, y0 + i.car_len_m)
}

/// The car's solids at `f` (design rect, z0, z1, whether it is a rail): its deck, and a rail along each side (the
/// ends are open: riders step on at the foot from the lower terrace and off at the head onto the plateau).
pub fn car_boxes(i: &Incline, f: f32) -> Vec<(Rect, f32, f32, bool)> {
    let r = car_rect(i, f);
    let z = deck_z(i, f);
    let t = 0.1;
    vec![
        (r, z - i.deck_t, z, false),
        (Rect::new(r.x0, r.y0, r.x0 + t, r.y1), z, z + i.rail_h, true),
        (Rect::new(r.x1 - t, r.y0, r.x1, r.y1), z, z + i.rail_h, true),
    ]
}

/// The Shift Incline's car as scripted movers at `f` of the way up: deck, then the west and east rails.
pub fn pieces(i: &Incline, f: f32) -> Vec<MoverPiece> {
    car_boxes(i, f)
        .into_iter()
        .enumerate()
        .map(|(k, (rect, z0, z1, rail))| MoverPiece {
            part: if rail { Part::InclineRail((k - 1) as u8) } else { Part::InclineDeck },
            rect,
            z0,
            z1,
            rise: None,
            kind: BrushKind::Solid,
            look: if rail { Look::Metal } else { Look::Floor },
        })
        .collect()
}

/// How far the deck rises per metre the car moves along the track.
pub fn slope(i: &Incline) -> f32 {
    (i.head_z - i.foot_z) / (i.head_y - i.foot_y - i.car_len_m)
}

/// The track's bed (rect, z0, z1 rising north): from 2 m past the car's foot position up to the Rim's edge, its
/// top always at least half a metre under the car's deck as it passes (the deck is level, the track is not: the
/// car's front end is the low point over the bed). The ballast the sleepers lie in, on a scree rib of the height
/// field (`terrain`); no one can stand on it.
pub fn bed(i: &Incline) -> (Rect, f32, f32) {
    let y0 = i.foot_y + i.car_len_m + 2.0;
    let len = i.head_y - y0;
    (Rect::new(i.track_x.0, y0, i.track_x.1, y0 + len), i.foot_z, i.foot_z + slope(i) * len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::PlumbData;

    fn inc() -> Incline {
        PlumbData::embedded().incline
    }

    /// STORY_LAYOUT 8: 12 s up, 15 s at the top, 12 s down, 15 s at the foot, a 54 s cycle that repeats exactly.
    #[test]
    fn the_shift_incline_runs_a_54_second_cycle() {
        let i = inc();
        assert_eq!(i.up_s + i.top_s + i.down_s + i.bottom_s, 54.0);
        assert_eq!((i.up_s, i.top_s, i.down_s, i.bottom_s), (12.0, 15.0, 12.0, 15.0));
        assert_eq!(along(&i, 0.0), 0.0, "the foot at the raid's start");
        assert!((along(&i, 6.0) - 0.5).abs() < 1e-4, "halfway up after 6 s");
        for t in [12.0, 20.0, 26.9] {
            assert_eq!(along(&i, t), 1.0, "at the top at {t} s");
        }
        assert!((along(&i, 33.0) - 0.5).abs() < 1e-4, "halfway down at 33 s");
        for t in [39.0, 45.0, 53.9] {
            assert_eq!(along(&i, t), 0.0, "at the foot at {t} s");
        }
        for t in [3.3, 17.0, 30.5, 50.0] {
            assert_eq!(along(&i, t), along(&i, t + 54.0 * 7.0), "periodic at {t}");
        }
    }

    /// The car's deck meets the lower terrace at the foot and the plateau at the head, flush with the Rim's edge.
    #[test]
    fn the_car_docks_flush_at_both_ends() {
        let i = inc();
        assert_eq!(deck_z(&i, 0.0), i.foot_z);
        assert_eq!(deck_z(&i, 1.0), i.head_z);
        assert_eq!(car_rect(&i, 0.0).y0, i.foot_y);
        assert_eq!(car_rect(&i, 1.0).y1, i.head_y);
    }

    /// Smooth: the car never moves more than a metre and a half a tick at 60 Hz along the track, nor jumps.
    #[test]
    fn the_car_moves_smoothly() {
        let i = inc();
        let mut last = along(&i, 0.0);
        for k in 1..(54 * 60 * 2) {
            let f = along(&i, k as f64 / 60.0);
            let step = (f - last).abs() * (i.head_y - i.foot_y - i.car_len_m).hypot(i.head_z - i.foot_z);
            assert!(step < 0.1, "{step} m in one tick at {k}");
            last = f;
        }
    }

    /// The bed under the car's low end stays under the car's deck wherever the car passes over it.
    #[test]
    fn the_bed_stays_under_the_car() {
        let i = inc();
        let (bed, z0, z1) = bed(&i);
        let k = (z1 - z0) / (bed.y1 - bed.y0);
        for n in 0..=1000 {
            let f = n as f32 / 1000.0;
            let car = car_rect(&i, f);
            let (a, b) = (car.y0.max(bed.y0), car.y1.min(bed.y1));
            if a >= b {
                continue;
            }
            let top = z0 + k * (b - bed.y0);
            assert!(top <= deck_z(&i, f) - i.deck_t - 0.2, "at {f}: bed {top} under a deck at {}", deck_z(&i, f));
        }
    }

    /// The Camp Hoist does not move.
    #[test]
    fn the_camp_hoist_is_stuck_two_thirds_up() {
        let h = PlumbData::embedded().hoist;
        let f = along(&h, 0.0);
        assert!((f - 2.0 / 3.0).abs() < 0.01);
        for t in [1.0, 33.0, 600.0, 1800.0] {
            assert_eq!(along(&h, t), f);
        }
    }
}
