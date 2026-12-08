//! LANTERN REEF's scripted movers, a pure function of the match clock (`maps::scripted_at`), so host and clients
//! agree without replication:
//!
//! - M1 the Glass Lift's car (its rails and its gate, open only while boarding);
//! - M2 the Mule (hull, sail, hold and hatch), rising up the moon pool's well on its timetable;
//! - M5 the Greenhouse carousels (48 trays on six racks);
//! - M4 the Undercroft's stair-head doors (shut while the water moves) and sea gates (open only while it is full);
//! - M13 the breach's seal doors (they drop from the roof) and weak panels (out from the burst until patched).
//!
//! Every piece is always in the list, in the same order (one not in use is stowed far below the map), so how far
//! each moved over a tick is the difference of two poses.

use super::breach::{self, Schedule};
use super::data::ReefData;
use super::geom::{Prism, rect};
use super::layout;
use super::water::{FloodPhase, flood_phase};
use super::{Dist, Role, city};
use crate::movement::collision::{Brush, BrushKind, Look};
use crate::penetration::Phys;
use glam::Vec3;

/// Where a mover not in use waits.
const STOW: Vec3 = Vec3::new(0.0, 0.0, -500.0);

/// One posed mover piece (design frame).
#[derive(Debug, Clone, PartialEq)]
pub struct MoverPiece {
    pub role: Role,
    pub dist: Dist,
    pub look: Look,
    pub prism: Prism,
    /// Not in use (stowed below the map): not drawn.
    pub stowed: bool,
}

impl MoverPiece {
    fn new(role: Role, dist: Dist, look: Look, prism: Prism, present: bool) -> Self {
        let prism = if present { prism } else { prism.moved(STOW) };
        Self { role, dist, look, prism, stowed: !present }
    }

    pub fn brush(&self) -> Brush {
        let b = self.prism.brush(BrushKind::Solid, self.look);
        if self.look == Look::Glass { b.with_phys(Phys::MetalHeavy) } else { b }
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The Glass Lift's car floor height at `t` and whether its gate is open.
pub fn lift_at(t: f32) -> (f32, bool) {
    let l = ReefData::get().lift;
    if t < l.opens_at_s {
        return (l.z_bottom, false);
    }
    let u = (t - l.opens_at_s) % l.period();
    let rise = l.z_top - l.z_bottom;
    if u < l.board_s {
        (l.z_bottom, true)
    } else if u < l.board_s + l.up_s {
        (l.z_bottom + rise * smooth((u - l.board_s) / l.up_s), false)
    } else if u < l.board_s + l.up_s + l.top_s {
        (l.z_top, false)
    } else {
        (l.z_top - rise * smooth((u - l.board_s - l.up_s - l.top_s) / l.down_s), false)
    }
}

/// The Mule at `t`: its deck height and whether the hold's hatch is shut, or `None` while it is away.
pub fn mule_at(t: f32) -> Option<(f32, bool)> {
    let m = &ReefData::get().mule;
    let low = m.well_floor_z + layout::MULE_HULL_H;
    for &d in &m.docks_at_s {
        let u = t - d;
        if u < 0.0 {
            continue;
        }
        if u < m.surface_s {
            return Some((low + (m.deck_z - low) * smooth(u / m.surface_s), true));
        }
        let u = u - m.surface_s;
        if u < m.docked_s {
            return Some((m.deck_z, u > m.docked_s - m.hatch_shuts_before_s));
        }
        let u = u - m.docked_s;
        if u < m.dive_s {
            return Some((m.deck_z - (m.deck_z - low) * smooth(u / m.dive_s), true));
        }
    }
    None
}

/// A carousel's tray loop: the low and high centres of its turns, and the loop's length.
pub const TRAY_LOW: f32 = 6.3;
pub const TRAY_HIGH: f32 = layout::GANTRY_Z;

pub fn tray_loop_len() -> f32 {
    2.0 * (TRAY_HIGH - TRAY_LOW) + std::f32::consts::TAU * layout::RACK_R
}

/// A point `p` metres round a rack's loop (x offset from the rack's centre, z of the tray's top): up the west run,
/// over the top, down the east run, under the bottom.
pub fn tray_point(p: f32) -> (f32, f32) {
    let r = layout::RACK_R;
    let h = TRAY_HIGH - TRAY_LOW;
    let half = std::f32::consts::PI * r;
    let p = p.rem_euclid(tray_loop_len());
    if p < h {
        (-r, TRAY_LOW + p)
    } else if p < h + half {
        let a = (p - h) / r;
        (-r * a.cos(), TRAY_HIGH + r * a.sin())
    } else if p < 2.0 * h + half {
        (r, TRAY_HIGH - (p - h - half))
    } else {
        let a = (p - 2.0 * h - half) / r;
        (r * a.cos(), TRAY_LOW - r * a.sin())
    }
}

/// Every tray's (rack, x, y, top z) at `t`.
pub fn trays_at(t: f32) -> Vec<(usize, f32, f32, f32)> {
    let c = ReefData::get().carousels;
    let len = tray_loop_len();
    let mut out = Vec::new();
    for (j, &(cx, cy)) in layout::RACKS.iter().enumerate() {
        let sign = if c.alternate && j % 2 == 1 { -1.0 } else { 1.0 };
        for i in 0..c.trays {
            let p = sign * len * t / c.lap_s + len * i as f32 / c.trays as f32;
            let (x, z) = tray_point(p);
            out.push((j, cx + x, cy, z));
        }
    }
    out
}

/// Every mover piece at `t` seconds, with the breach `schedule`.
pub fn pieces_at(t: f32, schedule: Option<&Schedule>) -> Vec<MoverPiece> {
    let mut out = Vec::with_capacity(96);
    // M1 the Glass Lift
    let (h, gate_open) = lift_at(t);
    let (cx, cy) = (layout::COMMONS.c.x, layout::COMMONS.c.y);
    let k = layout::CAR_HALF;
    let r = 0.15;
    let c = Dist::Commons;
    out.push(MoverPiece::new(
        Role::LiftCar,
        c,
        Look::Metal,
        Prism::flat(rect(cx - k, cy - k, cx + k, cy + k), h - 0.4, h),
        true,
    ));
    for p in [
        rect(cx - k, cy - k + r, cx - k + r, cy + k),
        rect(cx + k - r, cy - k + r, cx + k, cy + k),
        rect(cx - k + r, cy + k - r, cx + k - r, cy + k),
    ] {
        out.push(MoverPiece::new(Role::LiftRail, c, Look::Metal, Prism::flat(p, h, h + 1.1), true));
    }
    out.push(MoverPiece::new(
        Role::LiftGate,
        c,
        Look::Metal,
        Prism::flat(rect(cx - k, cy - k, cx + k, cy - k + r), h, h + 1.1),
        !gate_open,
    ));

    // M2 the Mule
    let mule = mule_at(t);
    let (deck, hatch) = mule.unwrap_or((ReefData::get().mule.deck_z, true));
    let here = mule.is_some();
    let w = Dist::WetDock;
    let (x0, y0, x1, y1) = layout::MULE_HULL;
    out.push(MoverPiece::new(
        Role::MuleHull,
        w,
        Look::Vehicle,
        Prism::flat(rect(x0, y0, x1, y1), deck - layout::MULE_HULL_H, deck),
        here,
    ));
    let (x0, y0, x1, y1) = layout::MULE_SAIL;
    out.push(MoverPiece::new(
        Role::MuleSail,
        w,
        Look::Vehicle,
        Prism::flat(rect(x0, y0, x1, y1), deck, deck + layout::MULE_SAIL_H),
        here,
    ));
    let (x0, y0, x1, y1) = layout::MULE_HOLD;
    let (d0, d1) = layout::MULE_DOOR;
    let wt = 0.2;
    let top = deck + layout::MULE_HOLD_H;
    for p in [
        rect(x0, y0, x0 + wt, y1),
        rect(x1 - wt, y0, x1, y1),
        rect(x0 + wt, y0, x1 - wt, y0 + wt),
        rect(x0 + wt, y1 - wt, d0, y1),
        rect(d1, y1 - wt, x1 - wt, y1),
    ] {
        out.push(MoverPiece::new(Role::MuleHold, w, Look::Vehicle, Prism::flat(p, deck, top), here));
    }
    out.push(MoverPiece::new(
        Role::MuleHold,
        w,
        Look::Vehicle,
        Prism::flat(rect(x0, y0, x1, y1), top, top + 0.3),
        here,
    ));
    out.push(MoverPiece::new(
        Role::MuleHatch,
        w,
        Look::Metal,
        Prism::flat(rect(d0, y1 - wt, d1, y1), deck, top),
        here && hatch,
    ));

    // M5 the carousels
    let (hx, hy) = layout::TRAY_HALF;
    for (_, x, y, z) in trays_at(t) {
        let p = Prism::flat(rect(x - hx, y - hy, x + hx, y + hy), z - layout::TRAY_T, z);
        out.push(MoverPiece::new(Role::Tray, Dist::Greenhouse, Look::Metal, p, true));
    }

    // M4 the Undercroft: stair-head doors shut while the water moves, sea gates open only while it is full
    let phase = flood_phase(&ReefData::get().flood, t);
    let moving = matches!(phase, FloodPhase::Filling | FloodPhase::Draining);
    for s in city::junction_stairs() {
        out.push(MoverPiece::new(Role::StairDoor, Dist::Undercroft, Look::Metal, s.door(), moving));
    }
    for g in city::sea_gates() {
        out.push(MoverPiece::new(Role::SeaGate, Dist::Undercroft, Look::Metal, g, phase != FloodPhase::Full));
    }

    // M13 the breach
    for (i, site) in breach::sites().iter().enumerate() {
        let s = schedule.filter(|s| s.site == i);
        let shut = s.map_or(0.0, |s| s.seal_closed(t));
        for seal in &site.seals {
            let full = Prism::flat(seal.clone(), site.floor, site.top);
            let p = if shut > 0.0 {
                Prism::flat(seal.clone(), site.top - shut * (site.top - site.floor), site.top)
            } else {
                full
            };
            out.push(MoverPiece::new(Role::SealDoor, Dist::Tubes, Look::Metal, p, shut > 0.0));
        }
        let hole = s.is_some_and(|s| s.hole_open(t));
        for w in &site.weak {
            out.push(MoverPiece::new(
                Role::WeakPanel,
                Dist::Tubes,
                Look::Glass,
                Prism::flat(w.clone(), site.floor, site.weak_top),
                !hole,
            ));
        }
    }
    out
}

/// The movers' brushes at `tick`, with how far each moved since the tick before (Bevy frame).
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    brushes_at_with(tick, hz, breach::schedule().as_ref())
}

/// [`brushes_at`] with a given breach.
pub fn brushes_at_with(tick: u32, hz: f32, schedule: Option<&Schedule>) -> (Vec<Brush>, Vec<Vec3>) {
    let now = pieces_at(tick as f32 / hz, schedule);
    let before = pieces_at(tick.saturating_sub(1) as f32 / hz, schedule);
    let moved = now
        .iter()
        .zip(before.iter())
        .map(|(a, b)| {
            // the top's move (a seal that drops from the roof changes shape, its top stays: no carry)
            let d = a.prism.bounds().1 - b.prism.bounds().1;
            if d.length() > 3.0 { Vec3::ZERO } else { Vec3::new(d.x, d.z, -d.y) }
        })
        .collect();
    (now.iter().map(MoverPiece::brush).collect(), moved)
}
