//! HULLFALL's weather (STORY_LAYOUT 4): the clear day's view and the smoke-down, an event inside a raid when the wind
//! turns and lays the Tail's and the Ember Field's smoke down along the scar. Once or twice a raid (the raid's seed
//! picks how many and when), a tell (the smoke columns lean over), then a few minutes when the scar floor between the
//! Tail and Hold Fore sees `view_m` and the nests lose it: the window to cross the Ember Field. A pure function of the
//! raid moment, like the Settle, so the host and every client agree. The numbers are `hullfall.ron`'s `weather`.
//!
//! The game has no weather hookup yet: the lighting's fog (`lighting.ron`, "hullfall") is the clear day's, and nothing
//! draws or applies the smoke-down's short view. This is the schedule and the view for when it does.

use super::data::HullfallData;
use super::layout::{scar_floor_hw, st};
use crate::raid_clock::RaidTime;
use crate::rng::SplitMix;
use glam::Vec2;
use serde::Deserialize;

/// `hullfall.ron`'s `weather`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Weather {
    /// How far one sees on a clear day (the fog's end in `lighting.ron`).
    pub clear_view_m: f32,
    /// Where the prevailing wind comes from (degrees, 0 from the north, 90 from the east): the fires' smoke leans
    /// away from it. The dressing's `env.wind_from_deg` (gen_dressing.py) is the same.
    pub wind_from_deg: f32,
    pub smoke_down: SmokeDown,
}

impl Weather {
    /// The horizontal unit vector the prevailing wind blows toward (design frame).
    pub fn wind_to(&self) -> glam::Vec2 {
        let a = (self.wind_from_deg + 180.0).to_radians();
        glam::Vec2::new(a.sin(), a.cos())
    }
}

/// The smoke-down's numbers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SmokeDown {
    /// How many a raid (the seed picks, both ends included).
    pub count: (u32, u32),
    /// The tell before each: the smoke columns lean over.
    pub tell_s: f32,
    /// How long the smoke lies down.
    pub length_s: f32,
    /// None starts (its tell included) before this.
    pub earliest_s: f32,
    /// None ends later than this before the raid's end.
    pub ends_before_end_s: f32,
    /// At least this between one's end and the next one's tell.
    pub gap_s: f32,
    /// How far one sees in it.
    pub view_m: f32,
    /// Where it lies: the scar floor from the Tail to Hold Fore (the scar's s, metres), and this far up its walls.
    pub from_s: f32,
    pub to_s: f32,
    pub over_floor_m: f32,
}

/// What the smoke is doing at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Smoke {
    /// Standing up from the Tail and the pools.
    Up,
    /// Leaning over: it lies down in `left_s`.
    Tell { left_s: f32 },
    /// Lying along the scar, for `left_s` more.
    Down { left_s: f32 },
}

fn data() -> &'static SmokeDown {
    &HullfallData::get().weather.smoke_down
}

/// The raid's smoke-downs: when each lies down (seconds into the raid). Each has its tell `tell_s` before it.
pub fn schedule(seed: u64) -> Vec<f32> {
    let d = data();
    let raid_s = HullfallData::get().raid_s;
    let mut rng = SplitMix::from_parts(&[seed, 0x534d_4f4b]);
    let n = d.count.0 + (rng.next_u64() % (d.count.1 - d.count.0 + 1) as u64) as u32;
    // the raid's open stretch in `n` equal slots, one in each (a window: its tell, the smoke, the gap after)
    let (lo, hi) = (d.earliest_s, raid_s - d.ends_before_end_s);
    let slot = (hi - lo) / n as f32;
    let window = d.tell_s + d.length_s + d.gap_s;
    (0..n)
        .map(|k| {
            let room = (slot - window).max(0.0);
            lo + slot * k as f32 + rng.next_f32() * room + d.tell_s
        })
        .collect()
}

/// The smoke at a raid moment.
pub fn smoke_at(raid: &RaidTime) -> Smoke {
    let d = data();
    let t = raid.seconds();
    for at in schedule(raid.seed) {
        if t >= at - d.tell_s && t < at {
            return Smoke::Tell { left_s: at - t };
        }
        if t >= at && t < at + d.length_s {
            return Smoke::Down { left_s: at + d.length_s - t };
        }
    }
    Smoke::Up
}

/// Whether a design point is where the smoke lies: on the scar floor between `from_s` and `to_s`, or a little up its
/// walls.
pub fn in_smoke(p: Vec2) -> bool {
    let d = data();
    let (s, t) = st(p);
    (d.from_s..=d.to_s).contains(&s) && t.abs() <= scar_floor_hw(s) + d.over_floor_m
}

/// How far one sees from a design point at a raid moment.
pub fn view_m(p: Vec2, raid: &RaidTime) -> f32 {
    let w = &HullfallData::get().weather;
    match smoke_at(raid) {
        Smoke::Down { .. } if in_smoke(p) => w.smoke_down.view_m,
        _ => w.clear_view_m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seed: u64, s: f32) -> RaidTime {
        RaidTime::new((s * 60.0).round() as u32, 60.0).with_seed(seed)
    }

    /// One or two a raid, each whole inside the raid's open stretch, apart by the gap, and not every raid the same.
    #[test]
    fn a_raid_has_one_or_two_smoke_downs_apart_and_inside_it() {
        let d = data();
        let raid_s = HullfallData::get().raid_s;
        let mut counts = [0; 3];
        let mut firsts = std::collections::BTreeSet::new();
        for seed in 0..200u64 {
            let s = schedule(seed);
            assert!((d.count.0 as usize..=d.count.1 as usize).contains(&s.len()), "{s:?}");
            counts[s.len()] += 1;
            firsts.insert((s[0] / 10.0) as i32);
            for w in s.windows(2) {
                assert!(w[1] - d.tell_s >= w[0] + d.length_s + d.gap_s - 1e-3, "{s:?}");
            }
            for &x in &s {
                assert!(x - d.tell_s >= d.earliest_s - 1e-3 && x + d.length_s <= raid_s - d.ends_before_end_s + 1e-3);
            }
            assert_eq!(schedule(seed), s, "the same seed, the same raid");
        }
        assert!(counts[1] > 20 && counts[2] > 20, "{counts:?}");
        assert!(firsts.len() > 10, "{firsts:?}");
    }

    /// The tell, then the smoke for its length, then clear; the scar floor sees `view_m` only while it lies down, and
    /// the woods never lose the clear day.
    #[test]
    fn the_smoke_leans_lies_down_and_lifts() {
        let d = data();
        let w = &HullfallData::get().weather;
        let seed = 7;
        let start = schedule(seed)[0];
        let floor = super::super::layout::q((d.from_s + d.to_s) * 0.5, 0.0);
        let woods = super::super::layout::q((d.from_s + d.to_s) * 0.5, 150.0);
        assert!(in_smoke(floor) && !in_smoke(woods));
        assert_eq!(smoke_at(&at(seed, start - d.tell_s - 2.0)), Smoke::Up);
        assert!(matches!(smoke_at(&at(seed, start - 10.0)), Smoke::Tell { left_s } if (left_s - 10.0).abs() < 0.05));
        assert!(matches!(smoke_at(&at(seed, start + 5.0)), Smoke::Down { .. }));
        assert_eq!(view_m(floor, &at(seed, start + 5.0)), d.view_m);
        assert_eq!(view_m(woods, &at(seed, start + 5.0)), w.clear_view_m);
        assert_eq!(view_m(floor, &at(seed, start - 10.0)), w.clear_view_m);
        assert_eq!(smoke_at(&at(seed, start + d.length_s + 1.0)), Smoke::Up);
    }
}
