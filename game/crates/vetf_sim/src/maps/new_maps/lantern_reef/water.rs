//! Where LANTERN REEF's water is and what it does to a frame (MAP.md 6, CANON 44).
//!
//! The city is a set of dry rooms in the sea. Each room is a [`Cell`]: a convex footprint between a base and a
//! ceiling, with its water line (none, a fixed line like the Commons pond, the Undercroft's flood loop, or a breach's
//! street). Anything in no cell is sea up to `sea_z`. A frame's depth is the water line minus its feet:
//! dry, wading (slowed, no slide) or under water (the seabed rules: slow, floaty jumps, no jetpack).
//!
//! The simulation does not apply this yet (the movement code is not this map's): [`effect_at`] is the pure function
//! the coordinator wires in (BUILD_NOTES.md, "Requests for the coordinator"); the tests here show what it does to the
//! real controller.

use super::breach::Schedule;
use super::data::{Flood, ReefData};
use super::geom::{Poly, contains};
use glam::Vec3;

/// A room's water line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Surface {
    /// Dry (the air holds the sea out).
    Dry,
    /// A fixed water line (z).
    Fixed(f32),
    /// The Undercroft's flood loop ([`flood_z`]).
    Flood,
    /// A breach site's street (the index into `breach.sites`): dry until it bursts ([`super::breach`]).
    Breach(usize),
}

/// A room: a convex footprint (design frame) from `base` to `ceiling`, and its water line.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub pts: Poly,
    pub base: f32,
    pub ceiling: f32,
    pub surface: Surface,
}

impl Cell {
    pub fn new(pts: Poly, base: f32, ceiling: f32, surface: Surface) -> Self {
        Self { pts, base, ceiling, surface }
    }

    pub fn holds(&self, p: Vec3) -> bool {
        p.z >= self.base - 0.05 && p.z < self.ceiling && contains(&self.pts, p.truncate())
    }
}

/// The Undercroft's water line at `t` seconds into the raid.
pub fn flood_z(f: &Flood, t: f32) -> f32 {
    let u = (t + f.phase_s).rem_euclid(f.period_s);
    let rise = f.full_z - f.floor_z;
    if u < f.dry_s {
        f.floor_z
    } else if u < f.dry_s + f.fill_s {
        f.floor_z + rise * (u - f.dry_s) / f.fill_s
    } else if u < f.dry_s + f.fill_s + f.full_s {
        f.full_z
    } else {
        f.full_z - rise * ((u - f.dry_s - f.fill_s - f.full_s) / f.drain_s).min(1.0)
    }
}

/// Where the Undercroft's flood loop is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloodPhase {
    Dry,
    Filling,
    Full,
    Draining,
}

pub fn flood_phase(f: &Flood, t: f32) -> FloodPhase {
    let u = (t + f.phase_s).rem_euclid(f.period_s);
    if u < f.dry_s {
        FloodPhase::Dry
    } else if u < f.dry_s + f.fill_s {
        FloodPhase::Filling
    } else if u < f.dry_s + f.fill_s + f.full_s {
        FloodPhase::Full
    } else {
        FloodPhase::Draining
    }
}

/// The water line over `p` (design frame) at `t` seconds, in `cells` (first match wins), with the breach `schedule`.
pub fn surface_at(cells: &[Cell], p: Vec3, t: f32, schedule: Option<&Schedule>) -> f32 {
    let d = ReefData::get();
    let Some(c) = cells.iter().find(|c| c.holds(p)) else {
        return d.sea_z;
    };
    match c.surface {
        Surface::Dry => f32::NEG_INFINITY,
        Surface::Fixed(z) => z,
        Surface::Flood => flood_z(&d.flood, t),
        Surface::Breach(i) => match schedule {
            Some(s) if s.site == i => super::breach::sites()[i].floor + s.water_depth(t),
            _ => f32::NEG_INFINITY,
        },
    }
}

/// How deep a frame stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    Dry,
    /// Waist-deep: slowed, no slide.
    Wading,
    /// Under water: the seabed rules.
    Under,
}

pub fn depth_of(water: f32, feet: f32) -> Depth {
    let w = &ReefData::get().water;
    let d = water - feet;
    if d >= w.deep_m {
        Depth::Under
    } else if d >= w.waist_m {
        Depth::Wading
    } else {
        Depth::Dry
    }
}

/// What the water does to a frame this tick (multiply into its movement; MAP.md 6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    pub depth: Depth,
    pub speed_mult: f32,
    pub gravity_mult: f32,
    pub no_jetpack: bool,
    pub no_slide: bool,
    /// The fastest a frame sinks (m/s), if the water caps it.
    pub terminal_mps: Option<f32>,
    pub fall_damage: bool,
    /// Damage a second to the frame's health once its seal is spent (`water.deep`; the seal itself is
    /// `crate::map_env`'s, through `super::env_hooks`).
    pub shorts_hp_per_s: f32,
}

impl Effect {
    pub fn for_depth(depth: Depth) -> Self {
        let w = &ReefData::get().water;
        match depth {
            Depth::Dry => Self {
                depth,
                speed_mult: 1.0,
                gravity_mult: 1.0,
                no_jetpack: false,
                no_slide: false,
                terminal_mps: None,
                fall_damage: true,
                shorts_hp_per_s: 0.0,
            },
            Depth::Wading => Self {
                depth,
                speed_mult: w.waist.speed_mult,
                gravity_mult: 1.0,
                no_jetpack: false,
                no_slide: !w.waist.slide,
                terminal_mps: None,
                fall_damage: true,
                shorts_hp_per_s: 0.0,
            },
            Depth::Under => Self {
                depth,
                speed_mult: w.deep.speed_mult,
                gravity_mult: w.deep.gravity_mult,
                no_jetpack: !w.deep.jetpack,
                no_slide: !w.deep.slide,
                terminal_mps: Some(w.deep.terminal_mps),
                fall_damage: w.deep.fall_damage,
                shorts_hp_per_s: w.deep.deep_shorts_hp_per_s,
            },
        }
    }

    /// The frame's movement modifiers with the water's applied.
    pub fn apply(&self, mut m: crate::movement::MoveModifiers) -> crate::movement::MoveModifiers {
        m.speed_mult *= self.speed_mult;
        m.no_jetpack |= self.no_jetpack;
        m
    }
}

/// The water's effect on a frame whose feet are at `feet` (design frame) at `t` seconds into the raid.
pub fn effect_at(feet: Vec3, t: f32, schedule: Option<&Schedule>) -> Effect {
    let w = surface_at(super::cells(), feet + Vec3::Z * 0.05, t, schedule);
    Effect::for_depth(depth_of(w, feet.z))
}

/// The design point of a Bevy-frame position.
pub fn design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flood_loop_rises_holds_and_drains() {
        let f = ReefData::get().flood;
        assert_eq!(flood_z(&f, 10.0), f.floor_z);
        assert_eq!(flood_phase(&f, 10.0), FloodPhase::Dry);
        let mid = f.dry_s + f.fill_s / 2.0;
        assert!((flood_z(&f, mid) - (f.floor_z + f.full_z) / 2.0).abs() < 1e-3);
        assert_eq!(flood_z(&f, f.dry_s + f.fill_s + 1.0), f.full_z);
        assert_eq!(flood_phase(&f, f.dry_s + f.fill_s + 1.0), FloodPhase::Full);
        assert!((flood_z(&f, f.period_s - 0.01) - f.floor_z).abs() < 0.01);
        assert_eq!(flood_z(&f, f.period_s + 10.0), f.floor_z);
    }

    #[test]
    fn depth_bands_follow_the_data() {
        let w = ReefData::get().water;
        assert_eq!(depth_of(0.0, 0.0), Depth::Dry);
        assert_eq!(depth_of(w.waist_m + 0.01, 0.0), Depth::Wading);
        assert_eq!(depth_of(w.deep_m + 0.01, 0.0), Depth::Under);
        assert_eq!(depth_of(f32::NEG_INFINITY, 0.0), Depth::Dry);
        let under = Effect::for_depth(Depth::Under);
        assert!(under.no_jetpack && under.no_slide && under.speed_mult < 1.0 && under.gravity_mult < 1.0);
        assert!(!under.fall_damage, "the seabed's slow fall does not hurt");
        let wade = Effect::for_depth(Depth::Wading);
        assert!(wade.speed_mult < 1.0 && wade.no_slide && !wade.no_jetpack);
    }
}
