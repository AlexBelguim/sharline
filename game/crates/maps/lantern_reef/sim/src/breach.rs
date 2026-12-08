//! The breach (M13, DIRECTION_LOG 52, the user's idea): a glass street cracks, bursts and floods to chest height, its
//! seal doors shut behind it, and a wave of LAMPREY eels comes in through the hole. A patch rig fitted at the hole
//! drains it. One breach a raid, at one of three sites:
//!
//! - `pipe_road`: the Pipe Gallery (Wet Dock to Ventworks), weak panels in its north wall;
//! - `greenhouse_west`: the Greenhouse's west aisle (behind the partition), weak panels in the dome's west glass;
//! - `bubbles_lane`: the tube from B1 to B3, weak panels in its south wall.
//!
//! What starts it ([`Trigger`]): the raid seed (the site and a time in `scripted_window_s`), a player who breaks a
//! weak panel ([`PanelDamage`]), or the campaign. Then `warn_s` of creaking, the burst (a jet pushes players along
//! the street for `jet_s`), the fill (`fill_s` to `water_z` over the street's floor), the seal doors shut at
//! `seal_after_s` (players cannot work them, DL 52). Patched (`patch_s` of work at the hole), it drains in `drain_s`,
//! the seals open and the salvage locker pops. Every number is in `lantern_reef.ron`'s `breach`.
//!
//! A [`Schedule`] is the whole breach as a pure function of time: the movers ([`super::movers`]) pose the seals and
//! panels from it, and the water ([`super::water`]) reads the street's water line from it. The host sets the raid's
//! schedule with [`set_schedule`] (the seed and the panel-damage events are a coordinator request).

use super::data::ReefData;
use super::geom::{Poly, clip, dir, ngon, offset, orect, panel};
use super::layout::{self, v};
use glam::{Vec2, Vec3};
use std::sync::{OnceLock, RwLock};

/// What started a breach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The raid seed: a site and a time in the scripted window.
    Scripted,
    /// A player broke a weak panel.
    Player,
    /// The campaign set it off.
    Campaign,
}

/// Where a breach is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Quiet,
    /// Creaking, strobes: the street can still be left.
    Warning,
    /// The panel is gone: the jet and the fill.
    Filling,
    /// Full; the seals shut at `seal_after_s`.
    Flooded,
    Draining,
    /// Patched and drained: the seals are open, the salvage has popped.
    Drained,
}

/// One breach site: the street (its floor, its height and its footprint), the two seal doors' footprints, the weak
/// panels (the first is the one that bursts), the burst point and the way the jet goes, and the spots the raid needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub id: &'static str,
    pub floor: f32,
    /// The street's ceiling (the seal doors are this tall).
    pub top: f32,
    pub area: Poly,
    pub seals: [Poly; 2],
    pub weak: Vec<Poly>,
    pub weak_top: f32,
    pub burst: Vec2,
    /// The jet's direction (into the street).
    pub inward: Vec2,
    /// LAMPREY spawn points: outside the hole (they come in through it), then inside the street.
    pub eel_spawns: Vec<Vec3>,
    /// Where the patch rig is fitted (in front of the hole) and the salvage locker that pops when it drains.
    pub patch_at: Vec3,
    pub salvage: Vec3,
}

/// The patch rig's spawn: the Wet Dock's workshop corner (one rig a raid).
pub const PATCH_RIG_SPAWN: Vec3 = Vec3::new(334.0, 98.0, layout::FLOOR);

/// The three sites, in the data's order (`breach.sites`).
pub fn sites() -> &'static [Site] {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    SITES.get_or_init(|| {
        let s = vec![pipe_road(), greenhouse_west(), bubbles_lane()];
        let names = &ReefData::get().breach.sites;
        assert!(s.iter().map(|s| s.id).eq(names.iter().map(String::as_str)), "breach sites match lantern_reef.ron");
        s
    })
}

/// The Pipe Gallery's inner half width, floor and wall top.
pub const PIPE_GALLERY: (f32, f32) = (2.0, 7.5);
pub const PIPE_GALLERY_Y: f32 = 90.0;
/// The Pipe Gallery's seal doors (x) and its weak span (x) in the north wall.
pub const PIPE_SEALS_X: [f32; 2] = [346.0, 414.0];
pub const PIPE_WEAK_X: (f32, f32) = (370.0, 377.5);

fn pipe_road() -> Site {
    let (half, top) = PIPE_GALLERY;
    let y = PIPE_GALLERY_Y;
    let f = layout::FLOOR;
    let t = layout::GLASS_T;
    let (x0, x1) = PIPE_WEAK_X;
    let w = (x1 - x0) / 3.0;
    let weak =
        (0..3).map(|i| super::geom::rect(x0 + w * i as f32, y + half, x0 + w * (i + 1) as f32, y + half + t)).collect();
    let burst = v((x0 + x1) / 2.0, y + half + t / 2.0);
    Site {
        id: "pipe_road",
        floor: f,
        top,
        area: super::geom::rect(PIPE_SEALS_X[0] + 0.4, y - half, PIPE_SEALS_X[1] - 0.4, y + half),
        seals: PIPE_SEALS_X.map(|x| super::geom::rect(x, y - half, x + 0.4, y + half)),
        weak,
        weak_top: top,
        burst,
        inward: Vec2::NEG_Y,
        eel_spawns: vec![
            burst.extend(0.0) + Vec3::new(0.0, 5.0, 1.0),
            burst.extend(0.0) + Vec3::new(-3.0, 7.0, 1.0),
            Vec3::new(360.0, y, f),
            Vec3::new(390.0, y, f),
        ],
        patch_at: Vec3::new(burst.x, y + 0.6, f),
        salvage: Vec3::new(PIPE_SEALS_X[0] + 3.0, y + 1.2, f),
    }
}

/// The Greenhouse's tier-0 glass (inner corners) and its west aisle (x < the partition).
pub fn greenhouse_ring() -> Poly {
    let g = layout::GREENHOUSE;
    ngon(g.c, g.tiers[0].0, g.n, g.phase)
}

/// The partition's faces (x) and the weak panels' edges (tier-0 edges 14 and 15) and the part of each that is weak.
pub const PARTITION: (f32, f32) = (layout::AISLE_X - 0.15, layout::AISLE_X + 0.15);
pub const GREENHOUSE_WEAK_EDGES: [usize; 2] = [14, 15];
pub const GREENHOUSE_WEAK_INSET: f32 = 1.5;
pub const GREENHOUSE_WEAK_TOP: f32 = 8.5;

fn greenhouse_west() -> Site {
    let g = layout::GREENHOUSE;
    let ring = greenhouse_ring();
    let outer = offset(&ring, layout::GLASS_T);
    let n = ring.len();
    let weak: Vec<Poly> = GREENHOUSE_WEAK_EDGES
        .iter()
        .map(|&k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let l = a.distance(b);
            panel(a, b, outer[k], outer[(k + 1) % n], GREENHOUSE_WEAK_INSET, l - GREENHOUSE_WEAK_INSET)
        })
        .collect();
    let k = GREENHOUSE_WEAK_EDGES[1];
    let mid = (ring[k] + ring[(k + 1) % n]) / 2.0;
    let inward = (g.c - mid).normalize();
    let f = layout::FLOOR;
    let area = clip(&ring, v(PARTITION.0, 0.0), Vec2::X);
    let seals = layout::AISLE_DOORS.map(|(y0, y1)| super::geom::rect(PARTITION.0, y0, PARTITION.1, y1));
    Site {
        id: "greenhouse_west",
        floor: f,
        top: 6.6,
        area,
        seals,
        weak,
        weak_top: GREENHOUSE_WEAK_TOP,
        burst: mid,
        inward,
        eel_spawns: vec![
            (mid - inward * 4.0).extend(1.0),
            (mid - inward * 6.0 + inward.perp() * 3.0).extend(1.0),
            Vec3::new(128.0, 290.0, f),
            Vec3::new(128.0, 310.0, f),
        ],
        patch_at: (mid + inward * 0.8).extend(f),
        salvage: Vec3::new(129.5, 300.0, f),
    }
}

/// The bubble lane: the tube from B1 to B3 (half width, wall top), the seal doors' and weak span's distances along it.
pub const BUBBLE_TUBE: (f32, f32) = (2.0, 7.5);
pub const LANE_SEALS_S: [f32; 2] = [14.5, 43.5];
pub const LANE_WEAK_S: (f32, f32) = (25.5, 33.0);

/// The bubble lane's axis: from B1's centre toward B3's (unit).
pub fn lane_axis() -> (Vec2, Vec2) {
    let (a, b) = (layout::BUBBLES[0].c, layout::BUBBLES[2].c);
    (a, (b - a).normalize())
}

fn bubbles_lane() -> Site {
    let (half, top) = BUBBLE_TUBE;
    let (o, d) = lane_axis();
    let at = |s: f32| o + d * s;
    let right = -d.perp();
    let t = layout::GLASS_T;
    let (w0, w1) = LANE_WEAK_S;
    let w = (w1 - w0) / 3.0;
    let weak = (0..3)
        .map(|i| {
            let (s0, s1) = (w0 + w * i as f32, w0 + w * (i + 1) as f32);
            super::geom::ccw(vec![
                at(s0) + right * half,
                at(s1) + right * half,
                at(s1) + right * (half + t),
                at(s0) + right * (half + t),
            ])
        })
        .collect();
    let burst = at((w0 + w1) / 2.0) + right * (half + t / 2.0);
    let f = layout::FLOOR;
    Site {
        id: "bubbles_lane",
        floor: f,
        top,
        area: orect(at(LANE_SEALS_S[0] + 0.4), at(LANE_SEALS_S[1] - 0.4), half),
        seals: LANE_SEALS_S.map(|s| orect(at(s - 0.2), at(s + 0.2), half)),
        weak,
        weak_top: top,
        burst,
        inward: -right,
        eel_spawns: vec![
            (burst + right * 5.0).extend(1.0),
            (burst + right * 7.0 + d * 3.0).extend(1.0),
            at(20.0).extend(f),
            at(38.0).extend(f),
        ],
        patch_at: (burst - right * 0.8).extend(f),
        salvage: (at(LANE_SEALS_S[0] + 2.0) + d.perp() * 1.2).extend(f),
    }
}

/// The whole breach as a pure function of time (seconds into the raid).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Schedule {
    /// The site (index into [`sites`]).
    pub site: usize,
    /// When the warning starts (the burst is `warn_s` later).
    pub warn_at: f32,
    pub trigger: Trigger,
    /// When the patch rig's work at the hole finished, if it has.
    pub patched_at: Option<f32>,
}

/// SplitMix64: the seed's hash (the same on every machine).
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Schedule {
    /// The raid seed's breach: the site and a warning time in the scripted window.
    pub fn from_seed(seed: u64) -> Self {
        let b = &ReefData::get().breach;
        let h = mix(seed ^ 0x4C41_4E54_4552_4E21);
        let site = (h % b.sites.len() as u64) as usize;
        let u = (mix(h) >> 11) as f32 / (1u64 << 53) as f32;
        let (w0, w1) = b.scripted_window_s;
        Self { site, warn_at: w0 + (w1 - w0) * u, trigger: Trigger::Scripted, patched_at: None }
    }

    /// A player broke `site`'s weak panel at `t`: it creaks for the warning, then bursts.
    pub fn player_made(site: usize, t: f32) -> Self {
        Self { site, warn_at: t, trigger: Trigger::Player, patched_at: None }
    }

    pub fn campaign(site: usize, warn_at: f32) -> Self {
        Self { site, warn_at, trigger: Trigger::Campaign, patched_at: None }
    }

    /// The patch rig's work started at `t`: done `patch_s` later (at the earliest at the burst).
    pub fn patch_started(self, t: f32) -> Self {
        let b = &ReefData::get().breach;
        Self { patched_at: Some(t.max(self.burst_at()) + b.patch_s), ..self }
    }

    pub fn site(&self) -> &'static Site {
        &sites()[self.site]
    }

    pub fn burst_at(&self) -> f32 {
        self.warn_at + ReefData::get().breach.warn_s
    }

    /// When the water is gone again (patched), if it will be.
    pub fn drained_at(&self) -> Option<f32> {
        self.patched_at.map(|p| p + ReefData::get().breach.drain_s)
    }

    pub fn phase(&self, t: f32) -> Phase {
        let b = &ReefData::get().breach;
        let burst = self.burst_at();
        if t < self.warn_at {
            Phase::Quiet
        } else if t < burst {
            Phase::Warning
        } else if t < burst + b.fill_s && self.patched_at.is_none_or(|p| t < p) {
            Phase::Filling
        } else {
            match (self.patched_at, self.drained_at()) {
                (Some(p), Some(d)) if t >= p => {
                    if t < d {
                        Phase::Draining
                    } else {
                        Phase::Drained
                    }
                }
                _ => Phase::Flooded,
            }
        }
    }

    /// The water over the street's floor at `t`.
    pub fn water_depth(&self, t: f32) -> f32 {
        let b = &ReefData::get().breach;
        let burst = self.burst_at();
        if t < burst {
            return 0.0;
        }
        let full = b.water_z * ((t - burst) / b.fill_s).min(1.0);
        match self.patched_at {
            Some(p) if t >= p => {
                // drains from where it was when the patch went on
                let at_patch = b.water_z * ((p - burst) / b.fill_s).min(1.0);
                (at_patch * (1.0 - (t - p) / b.drain_s)).max(0.0)
            }
            // unpatched: it stays (`stays_flooded_if_unpatched`; a falling line would need a leak rate in the data)
            _ => full,
        }
    }

    /// How far shut the seal doors are (0 open, 1 shut).
    pub fn seal_closed(&self, t: f32) -> f32 {
        let b = &ReefData::get().breach;
        let shut_at = self.burst_at() + b.seal_after_s;
        let closing = ((t - shut_at) / b.seal_close_s).clamp(0.0, 1.0);
        let open_at = match self.drained_at() {
            Some(d) => d.max(shut_at + b.seal_close_s),
            None => shut_at + b.unpatched_reopen_s,
        };
        let opening = ((t - open_at) / b.seal_close_s).clamp(0.0, 1.0);
        (closing - opening).max(0.0)
    }

    /// Whether the burst panel is out (from the burst until the patch is on).
    pub fn hole_open(&self, t: f32) -> bool {
        t >= self.burst_at() && self.patched_at.is_none_or(|p| t < p)
    }

    /// The jet's push on a player at `p` (design plan) at `t`, m/s: along the street, near the hole, for `jet_s`.
    pub fn jet_push(&self, t: f32, p: Vec2) -> Vec2 {
        let b = &ReefData::get().breach;
        let s = self.site();
        let burst = self.burst_at();
        if t < burst || t >= burst + b.jet_s {
            return Vec2::ZERO;
        }
        let along = (p - s.burst).dot(s.inward);
        let side = (p - s.burst).perp_dot(s.inward).abs();
        if (0.0..=b.jet_len_m).contains(&along) && side <= b.jet_half_width_m {
            s.inward * b.jet_push_mps
        } else {
            Vec2::ZERO
        }
    }

    /// The eel wave: (when, where) for each LAMPREY. PvP: one pulse of `eels_pvp`; PvE: two pulses, the second
    /// `pve_second_pulse_s` after the first (counts from `eels_pve`, drawn from the seed).
    pub fn eels(&self, pve: bool, seed: u64) -> Vec<(f32, Vec3)> {
        let b = &ReefData::get().breach;
        let s = self.site();
        let at = self.burst_at() + b.jet_s;
        let pick = |i: usize| s.eel_spawns[i % s.eel_spawns.len()];
        if !pve {
            return (0..b.eels_pvp as usize).map(|i| (at, pick(i))).collect();
        }
        let (lo, hi) = b.eels_pve;
        let n = lo + (mix(seed ^ 0xEE15) % (hi - lo + 1) as u64) as u32;
        let first = n.div_ceil(2) as usize;
        (0..n as usize).map(|i| (if i < first { at } else { at + b.pve_second_pulse_s }, pick(i))).collect()
    }

    /// Whether the salvage locker has popped (the street drained).
    pub fn salvage_open(&self, t: f32) -> bool {
        self.drained_at().is_some_and(|d| t >= d)
    }
}

/// Damage to the weak panels, per site: when one reaches `panel_hp` it cracks and the breach starts there.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelDamage {
    pub hp: [f32; 3],
}

impl PanelDamage {
    /// A hit on `site`'s weak panels; explosives count `explosive_mult` times. Returns whether it just cracked.
    pub fn hit(&mut self, site: usize, damage: f32, explosive: bool) -> bool {
        let b = &ReefData::get().breach;
        let before = self.hp[site];
        self.hp[site] += damage * if explosive { b.explosive_mult } else { 1.0 };
        before < b.panel_hp && self.hp[site] >= b.panel_hp
    }

    /// Which site's weak panel a design point (on a panel) belongs to.
    pub fn site_at(p: Vec3) -> Option<usize> {
        sites().iter().position(|s| {
            p.z >= s.floor - 0.1
                && p.z <= s.weak_top + 0.1
                && s.weak.iter().any(|w| super::geom::contains(&offset(w, 0.15), p.truncate()))
        })
    }
}

static SCHEDULE: RwLock<Option<Schedule>> = RwLock::new(None);

/// Set (or clear) this raid's breach. The host calls it at the raid's start with [`Schedule::from_seed`] and again
/// when a player cracks a panel first or the patch goes on (a coordinator request: the seed and the events).
pub fn set_schedule(s: Option<Schedule>) {
    if let Ok(mut g) = SCHEDULE.write() {
        *g = s;
    }
}

/// This raid's breach, if one is set.
pub fn schedule() -> Option<Schedule> {
    SCHEDULE.read().ok().and_then(|g| *g)
}

/// A unit direction in the plan (re-exported for the art: the jet's spray).
pub fn heading(deg: f32) -> Vec2 {
    dir(deg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b() -> &'static super::super::data::Breach {
        &ReefData::get().breach
    }

    #[test]
    fn the_seed_draws_every_site_inside_the_window() {
        let mut seen = [false; 3];
        for seed in 0..200u64 {
            let s = Schedule::from_seed(seed);
            seen[s.site] = true;
            let (w0, w1) = b().scripted_window_s;
            assert!(s.warn_at >= w0 && s.warn_at <= w1, "{s:?}");
            assert_eq!(s, Schedule::from_seed(seed), "the same seed, the same breach");
        }
        assert!(seen.iter().all(|s| *s), "all three sites come up: {seen:?}");
    }

    #[test]
    fn a_breach_warns_bursts_fills_and_seals() {
        let s = Schedule::campaign(0, 600.0);
        let burst = 600.0 + b().warn_s;
        assert_eq!(s.phase(599.0), Phase::Quiet);
        assert_eq!(s.phase(605.0), Phase::Warning);
        assert_eq!(s.water_depth(605.0), 0.0);
        assert!(!s.hole_open(605.0));
        assert!(s.hole_open(burst + 0.1));
        assert_eq!(s.phase(burst + 1.0), Phase::Filling);
        // 20 s to chest height
        assert!((s.water_depth(burst + b().fill_s / 2.0) - b().water_z / 2.0).abs() < 1e-3);
        assert!((s.water_depth(burst + b().fill_s) - b().water_z).abs() < 1e-3);
        assert_eq!(s.phase(burst + b().fill_s + 1.0), Phase::Flooded);
        // the seals: open until 25 s after the burst, then shut over seal_close_s
        assert_eq!(s.seal_closed(burst + b().seal_after_s - 0.1), 0.0);
        assert_eq!(s.seal_closed(burst + b().seal_after_s + b().seal_close_s), 1.0);
        // the jet pushes along the street for jet_s only
        let site = s.site();
        let p = site.burst + site.inward * 2.0;
        assert!(s.jet_push(burst + 0.5, p).length() > 1.0);
        assert_eq!(s.jet_push(burst + b().jet_s + 0.1, p), Vec2::ZERO);
        assert_eq!(s.jet_push(burst + 0.5, site.burst - site.inward * 2.0), Vec2::ZERO, "nothing outside the hole");
        // unpatched it stays flooded; the seals open again later and the salvage stays shut
        let late = burst + 400.0;
        assert!((s.water_depth(late) - b().water_z).abs() < 1e-3);
        assert_eq!(s.seal_closed(late), 0.0);
        assert!(!s.salvage_open(late));
    }

    #[test]
    fn the_patch_drains_it_and_opens_the_seals() {
        let s = Schedule::campaign(2, 600.0);
        let burst = s.burst_at();
        let fixing = burst + 40.0;
        let s = s.patch_started(fixing);
        let done = fixing + b().patch_s;
        assert_eq!(s.patched_at, Some(done));
        assert!(s.hole_open(done - 0.1) && !s.hole_open(done));
        assert_eq!(s.phase(done + 1.0), Phase::Draining);
        assert_eq!(s.seal_closed(done + 1.0), 1.0, "shut while it drains");
        assert!((s.water_depth(done + b().drain_s / 2.0) - b().water_z / 2.0).abs() < 1e-3);
        let dry = done + b().drain_s;
        assert_eq!(s.water_depth(dry), 0.0);
        assert_eq!(s.phase(dry), Phase::Drained);
        assert_eq!(s.seal_closed(dry + b().seal_close_s), 0.0);
        assert!(s.salvage_open(dry));
    }

    #[test]
    fn breaking_a_panel_starts_a_player_made_breach() {
        let mut dmg = PanelDamage::default();
        let hp = b().panel_hp;
        assert!(!dmg.hit(1, hp * 0.4, false));
        assert!(dmg.hit(1, hp * 0.4, true), "an explosive counts double");
        assert!(!dmg.hit(1, hp, false), "it cracks once");
        let site = &sites()[1];
        let on_panel = super::super::geom::centre(&site.weak[0]).extend(site.floor + 1.0);
        assert_eq!(PanelDamage::site_at(on_panel), Some(1));
        let s = Schedule::player_made(1, 300.0);
        assert_eq!(s.trigger, Trigger::Player);
        assert_eq!(s.phase(305.0), Phase::Warning, "a cracked panel still warns before it bursts");
    }

    #[test]
    fn the_eel_wave_follows_the_data() {
        let s = Schedule::campaign(0, 600.0);
        let pvp = s.eels(false, 7);
        assert_eq!(pvp.len(), b().eels_pvp as usize);
        let (lo, hi) = b().eels_pve;
        for seed in 0..20 {
            let pve = s.eels(true, seed);
            assert!(pve.len() >= lo as usize && pve.len() <= hi as usize);
            assert!(pve.iter().any(|(t, _)| *t > s.burst_at() + b().pve_second_pulse_s), "a second pulse");
        }
    }

    #[test]
    fn every_site_has_its_parts() {
        for s in sites() {
            assert!(super::super::geom::area(&s.area) > 50.0, "{}: a street", s.id);
            assert!(!s.weak.is_empty() && s.eel_spawns.len() >= 3);
            assert!(super::super::geom::contains(&s.area, s.patch_at.truncate()) || s.id == "greenhouse_west");
        }
    }
}
