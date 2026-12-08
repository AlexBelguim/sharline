//! The whiteout (MAP.md 7.1): a map-wide storm on a schedule drawn from the raid seed.
//!
//! One pure function decides the weather: [`at`] (seed, tick, tick rate, data). The host and every client call it
//! and agree, so nothing about the weather is sent. The schedule is a run of cycles, each CLEAR (its last
//! `warning_s` is the WARNING), BUILD-UP, WHITEOUT and CLEARING; every length is drawn per cycle from the seed and the
//! cycle's index alone ([`cycle`]), so a late joiner computes the same storms without replaying anything.
//!
//! What reads it (requests for the coordinator, `design/maps/ice_station/BUILD_NOTES.md`): the renderer's fog lerp
//! ([`Weather::fog`]), the ink fade, the HUD's WHITEOUT IN 60, footstep noise ([`Weather::footstep_mult`]), bots' sight
//! ([`Weather::sees`]), drones landing ([`Weather::drones_grounded`]) and the host's fog-cheat culling ([`relevant`]).

use super::data::WhiteoutData;
use crate::rng::SplitMix;

/// Where in the cycle the weather is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Clear,
    /// The last part of CLEAR: the siren, WHITEOUT IN 60.
    Warning,
    BuildUp,
    Whiteout,
    Clearing,
}

/// One storm cycle's lengths (whole seconds) and where it starts in the raid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    pub index: u32,
    /// Seconds into the raid the cycle's CLEAR starts.
    pub start_s: u32,
    /// CLEAR's whole length, the WARNING included.
    pub clear_s: u32,
    pub warning_s: u32,
    pub build_up_s: u32,
    pub whiteout_s: u32,
    pub clearing_s: u32,
}

impl Cycle {
    pub fn len_s(&self) -> u32 {
        self.clear_s + self.build_up_s + self.whiteout_s + self.clearing_s
    }

    /// When BUILD-UP starts (seconds into the raid): the storm's onset.
    pub fn storm_s(&self) -> u32 {
        self.start_s + self.clear_s
    }

    /// When the full WHITEOUT starts and ends.
    pub fn whiteout_span_s(&self) -> (u32, u32) {
        let s = self.storm_s() + self.build_up_s;
        (s, s + self.whiteout_s)
    }
}

/// A uniform whole number in `lo..=hi`, from the seed, the cycle and a salt only.
fn roll(seed: u64, index: u32, salt: u64, (lo, hi): (u32, u32)) -> u32 {
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let span = (hi - lo) as u64 + 1;
    lo + (SplitMix::from_parts(&[seed, 0x52_49_4D_45, index as u64, salt]).next_u64() % span) as u32
}

/// Cycle `index` of the raid with `seed`'s schedule (each one starts where the one before ends).
pub fn cycle(seed: u64, index: u32, d: &WhiteoutData) -> Cycle {
    let mut start_s = 0;
    for k in 0..index {
        start_s += lengths(seed, k, d).len_s();
    }
    Cycle { start_s, ..lengths(seed, index, d) }
}

fn lengths(seed: u64, index: u32, d: &WhiteoutData) -> Cycle {
    let clear = if index == 0 { d.first_clear_s } else { d.clear_s };
    let clear_s = roll(seed, index, 1, clear).max(1);
    Cycle {
        index,
        start_s: 0,
        clear_s,
        warning_s: d.warning_s.min(clear_s),
        build_up_s: d.build_up_s.max(1),
        whiteout_s: roll(seed, index, 2, d.whiteout_s).max(1),
        clearing_s: d.clearing_s.max(1),
    }
}

/// Every cycle that starts before `until_s` seconds.
pub fn schedule(seed: u64, until_s: u32, d: &WhiteoutData) -> Vec<Cycle> {
    let mut v: Vec<Cycle> = Vec::new();
    let mut start_s = 0;
    let mut k = 0;
    while start_s < until_s {
        let c = Cycle { start_s, ..lengths(seed, k, d) };
        start_s += c.len_s();
        v.push(c);
        k += 1;
    }
    v
}

/// The weather at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weather {
    pub phase: Phase,
    /// 0..1 through the phase.
    pub phase_t: f32,
    /// Seconds left in the phase (the WARNING's countdown: WHITEOUT IN n).
    pub left_s: f32,
    /// 0 in clear weather, 1 in the full whiteout; eased through BUILD-UP and CLEARING.
    pub storm: f32,
    /// How far anyone sees (the fog is fully opaque here).
    pub visibility_m: f32,
    /// The cycle it is in.
    pub cycle: u32,
    /// The direction the wind blows from (design degrees, 0 = east, counter-clockwise), per cycle from the seed.
    pub wind_from_deg: f32,
}

/// Raid seconds at `tick` (`hz` ticks a second), exact in whole milliseconds however long the raid runs.
pub fn raid_ms(tick: u32, hz: f32) -> u64 {
    let hz = (hz.round() as u64).max(1);
    tick as u64 * 1000 / hz
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The weather at `tick` of the raid whose seed is `seed`.
pub fn at(seed: u64, tick: u32, hz: f32, d: &WhiteoutData) -> Weather {
    at_ms(seed, raid_ms(tick, hz), d)
}

/// The weather `ms` milliseconds into the raid.
pub fn at_ms(seed: u64, ms: u64, d: &WhiteoutData) -> Weather {
    // walk the cycles (a 25-minute raid has three or four)
    let mut start_ms = 0u64;
    let mut k = 0u32;
    let c = loop {
        let c = Cycle { start_s: (start_ms / 1000) as u32, ..lengths(seed, k, d) };
        let end = start_ms + c.len_s() as u64 * 1000;
        if ms < end {
            break c;
        }
        start_ms = end;
        k += 1;
    };
    let into = (ms - start_ms) as f32 / 1000.0;
    let (cl, bu, wo, cr) = (c.clear_s as f32, c.build_up_s as f32, c.whiteout_s as f32, c.clearing_s as f32);
    let (phase, t0, len) = if into < cl - c.warning_s as f32 {
        (Phase::Clear, 0.0, cl - c.warning_s as f32)
    } else if into < cl {
        (Phase::Warning, cl - c.warning_s as f32, c.warning_s as f32)
    } else if into < cl + bu {
        (Phase::BuildUp, cl, bu)
    } else if into < cl + bu + wo {
        (Phase::Whiteout, cl + bu, wo)
    } else {
        (Phase::Clearing, cl + bu + wo, cr)
    };
    let phase_t = ((into - t0) / len.max(1e-3)).clamp(0.0, 1.0);
    let storm = match phase {
        Phase::Clear | Phase::Warning => 0.0,
        Phase::BuildUp => smooth(phase_t),
        Phase::Whiteout => 1.0,
        Phase::Clearing => 1.0 - smooth(phase_t),
    };
    let wind = SplitMix::from_parts(&[seed, 0x57_49_4E_44, k as u64]).next_f32() * 360.0;
    Weather {
        phase,
        phase_t,
        left_s: (len - (into - t0)).max(0.0),
        storm,
        visibility_m: visibility(storm, d),
        cycle: k,
        wind_from_deg: wind,
    }
}

/// How far anyone sees at storm strength `storm` (0..1): a geometric blend, so the view closes in evenly.
pub fn visibility(storm: f32, d: &WhiteoutData) -> f32 {
    let (a, b) = (d.clear_visibility_m.max(1.0), d.storm_visibility_m.max(1.0));
    (a.ln() + (b.ln() - a.ln()) * storm.clamp(0.0, 1.0)).exp()
}

impl Weather {
    /// Whether the storm is on for gameplay (BUILD-UP and WHITEOUT: the fog-cheat culling and the drones).
    pub fn stormy(&self) -> bool {
        matches!(self.phase, Phase::BuildUp | Phase::Whiteout)
    }

    /// The fog's start and end (metres) blended from the map's clear fog toward the storm's: the renderer's lerp.
    /// The fog carries the gameplay, the same at every quality setting.
    pub fn fog(&self, clear: (f32, f32), d: &WhiteoutData) -> (f32, f32) {
        let s = self.storm.clamp(0.0, 1.0);
        let start = clear.0 + (d.storm_fog_start_m - clear.0) * s;
        let end = self.visibility_m.min(clear.1.max(d.storm_visibility_m));
        (start.min(end), end)
    }

    /// Whether something `dist_m` away can be seen at all: inside the visibility, or a glowing thing (lamps,
    /// beacons, headlights, extracts) inside the glow-through range.
    pub fn sees(&self, dist_m: f32, glows: bool, d: &WhiteoutData) -> bool {
        dist_m <= self.visibility_m || (glows && dist_m <= d.glow_through_m)
    }

    /// Footstep noise radii scale by this (1 in clear weather, `footstep_noise_mult` in the full storm).
    pub fn footstep_mult(&self, d: &WhiteoutData) -> f32 {
        1.0 + (d.footstep_noise_mult - 1.0) * self.storm
    }

    /// Survey drones land and switch off during BUILD-UP and WHITEOUT (if the data says so).
    pub fn drones_grounded(&self, d: &WhiteoutData) -> bool {
        d.drones_grounded && self.stormy()
    }

    /// The extract countdown's multiplier for an open-sky extract (1: DIRECTION_LOG 52 dropped the slower beams).
    pub fn extract_mult(&self, sheltered: bool, d: &WhiteoutData) -> f32 {
        if sheltered || !self.stormy() { 1.0 } else { d.extract_time_mult.max(1.0) }
    }
}

/// The host's fog-cheat rule: whether an enemy `dist_m` away is sent to a client now. Always outside the storm, and
/// for teammates; in BUILD-UP and WHITEOUT only inside the visibility plus the margin, unless the enemy fired within
/// the muzzle-glow range in the last `shot_reveal_s` seconds (`since_shot_s`, `None` if never).
pub fn relevant(w: &Weather, dist_m: f32, teammate: bool, since_shot_s: Option<f32>, d: &WhiteoutData) -> bool {
    if teammate || !w.stormy() {
        return true;
    }
    if dist_m <= w.visibility_m + d.net_cull_margin_m {
        return true;
    }
    since_shot_s.is_some_and(|s| s <= d.shot_reveal_s) && dist_m <= d.muzzle_glow_m
}
