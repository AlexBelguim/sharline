//! Thin ice over the leads (MAP.md 7.6; DIRECTION_LOG 52): slush you wade out of, never lethal.
//!
//! The two leads are refrozen cracks on the sea ice, cut into square panels ([`panels`]). An explosion near a thin
//! panel breaks it into slush; after `refreeze_s` it is new ice (paler, cracked), which breaks to any explosion
//! within the wider radius; after `new_ice_s` more it is thin ice again. Each panel's state is a pure function of the
//! ticks it broke at ([`IceLog`]), so the host sends a break once (`IceBreak { panel, tick }`, a request for the
//! coordinator) and every client agrees.

use super::data::ThinIceData;

/// The leads' centre lines (design frame): Lead A along the sea ice's middle, Lead B in the west.
pub const LEADS: [&[(f32, f32)]; 2] = [
    &[(420.0, 705.0), (470.0, 690.0), (540.0, 712.0), (610.0, 698.0), (690.0, 716.0), (760.0, 700.0)],
    &[(40.0, 640.0), (90.0, 655.0), (150.0, 640.0), (230.0, 652.0)],
];

/// One square panel of a lead: its centre (design x, y) and half its side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub x: f32,
    pub y: f32,
    pub half: f32,
}

/// The panels, one every `panel_m` along each lead (snapped to the panel grid, no two on one square).
pub fn panels(d: &ThinIceData) -> Vec<Panel> {
    let p = d.panel_m.max(1.0);
    let mut out: Vec<Panel> = Vec::new();
    for lead in LEADS {
        for w in lead.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
            let n = (len / (p * 0.5)).ceil() as usize;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                // snapped to the grid of squares
                let (gx, gy) = ((x / p).floor() * p + p * 0.5, (y / p).floor() * p + p * 0.5);
                if !out.iter().any(|q| (q.x - gx).abs() < 1e-3 && (q.y - gy).abs() < 1e-3) {
                    out.push(Panel { x: gx, y: gy, half: p * 0.5 });
                }
            }
        }
    }
    out
}

/// A panel's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ice {
    Thin,
    /// Broken: water `slush_depth_m` deep that a frame wades through at crouch speed and climbs out of.
    Slush,
    /// Refrozen: paler, cracked, breaks more easily.
    NewIce,
}

/// Every panel's breaks in a raid, in tick order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IceLog {
    pub breaks: Vec<(usize, u32)>,
}

impl IceLog {
    /// Panel `i`'s state at `tick`.
    pub fn state(&self, i: usize, tick: u32, hz: f32, d: &ThinIceData) -> Ice {
        let Some(&(_, at)) = self.breaks.iter().rev().find(|(p, t)| *p == i && *t <= tick) else { return Ice::Thin };
        let s = (tick - at) as f32 / hz.max(1.0);
        if s < d.refreeze_s {
            Ice::Slush
        } else if s < d.refreeze_s + d.new_ice_s {
            Ice::NewIce
        } else {
            Ice::Thin
        }
    }

    /// An explosion at `(x, y)` on the sea ice at `tick`: every thin panel within the break radius and every new-ice
    /// panel within the wider one breaks. Returns the panels that broke (the host sends each once).
    pub fn explode(&mut self, panels: &[Panel], x: f32, y: f32, tick: u32, hz: f32, d: &ThinIceData) -> Vec<usize> {
        let mut broke = Vec::new();
        for (i, p) in panels.iter().enumerate() {
            // distance from the blast to the panel's square
            let dx = ((x - p.x).abs() - p.half).max(0.0);
            let dy = ((y - p.y).abs() - p.half).max(0.0);
            let dist = (dx * dx + dy * dy).sqrt();
            let reach = match self.state(i, tick, hz, d) {
                Ice::Thin => d.break_radius_m,
                Ice::NewIce => d.new_ice_break_radius_m,
                Ice::Slush => continue,
            };
            if dist <= reach {
                broke.push(i);
            }
        }
        for &i in &broke {
            self.breaks.push((i, tick));
        }
        broke
    }
}
