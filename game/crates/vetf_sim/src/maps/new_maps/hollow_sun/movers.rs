//! HOLLOW SUN's movers, each a pure function of the raid's time (tick / hz; tick 0 = the raid's start), so the host
//! and every client pose them alike without replication (as Harbour Yard's crane):
//!
//! - the vent clock's doors ([`super::vent`]): the gallery blast door, the intake tunnel's two doors, the Cask Vault's
//!   door and the Outfall Slot's grille, each sliding up into the rock over it to open;
//! - the crest gantry (M2) and its two stop-log gates;
//! - the Gorge Tram's two cabins (M3);
//! - the Cliff Lift's cage (M4), on its demo cycle until its call buttons are hooked up.
//!
//! Every mover is a set of pieces at a rest pose plus one offset by time; the art draws the pieces once and moves them.

use super::data::{Gantry, HollowSunData};
use super::geo::Prism;
use super::layout::{Piece, Role};
use super::terrain::{self, LIFT_TRACK, LIFT_Y};
use super::vent::{Schedule, VentState};
use crate::movement::collision::Brush;
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

/// A mover: its pieces at rest and where it is at a time (an offset from rest, design metres).
pub struct Mover {
    pub name: &'static str,
    pub parts: Vec<Piece>,
    pub offset: fn(f32) -> Vec3,
}

// ------------------------------------------------------------------------------------------------ the doors
/// The gallery blast door: across the east stair's foot in the Coolant Galleries (shut pose).
pub const GALLERY_DOOR: [f32; 6] = [579.5, 690.0, 580.0, 693.6, -6.0, -3.0];
/// The intake tunnel's doors at the shaft's foot and at the Core Hall.
pub const INTAKE_DOORS: [[f32; 6]; 2] =
    [[646.0, 708.0, 646.5, 712.0, 30.0, 34.0], [699.5, 708.0, 700.0, 712.0, 30.0, 34.0]];
/// The Cask Vault's blast door in the wall between the vault and the hall.
pub const VAULT_DOOR: [f32; 6] = [756.0, 714.5, 756.6, 717.5, 30.0, 33.0];
/// The Outfall Slot's grille at the Core Hall's south wall.
pub const OUTFALL_GRILLE: [f32; 6] = [719.0, 687.4, 725.0, 688.0, 30.0, 36.0];

fn slab(r: [f32; 6], role: Role) -> Piece {
    Piece { prism: Prism::rect(r[0], r[1], r[2], r[3], r[4], r[5]), role, paint: None }
}

/// How far a door rises to open: its height and a little more (into the rock over it).
fn lift(r: [f32; 6], shut: f32) -> Vec3 {
    Vec3::Z * (1.0 - shut) * (r[5] - r[4] + 0.2)
}

fn state(t: f32) -> VentState {
    VentState::at(&Schedule::default(), t)
}

// ------------------------------------------------------------------------------------------------ the gantry
/// The crest's straight middle: the gantry runs along x on y = [`CREST_Y`] between the gates' rack spots.
pub const CREST_Y: f32 = 742.0;
pub const CREST_Z: f32 = 60.0;
/// A gate: 8 m along the crest, 1 m thick, 3 m tall.
pub const GATE: Vec3 = Vec3::new(8.0, 1.0, 3.0);
/// How deep a gate sits in its slot (its top just under the deck).
pub const SLOT_DEPTH: f32 = 3.2;

/// Where a gate can be: standing on its rack spot, in its slot, or hung under the gantry.
fn gate_z(in_slot: bool) -> f32 {
    if in_slot { CREST_Z - SLOT_DEPTH } else { CREST_Z }
}

/// One move of a window: the gate, from (x, in slot) to (x, in slot).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateMove {
    pub gate: usize,
    pub from: (f32, bool),
    pub to: (f32, bool),
    pub start: f32,
}

/// The gantry's moves (in time order) over the raid: before each vent the vent's gate goes from its rack spot into
/// its slot; after each the other gate comes out of its slot onto its rack spot.
pub fn gate_moves(until: f32) -> Vec<GateMove> {
    let g = gantry();
    let mut out = Vec::new();
    for (k, at) in Schedule::default().vents(until + 200.0).into_iter().enumerate() {
        let a = k % 2;
        let b = 1 - a;
        out.push(GateMove { gate: a, from: (g.rack_x[a], false), to: (g.slot_x[a], true), start: at + g.lower.0 });
        out.push(GateMove { gate: b, from: (g.slot_x[b], true), to: (g.rack_x[b], false), start: at + g.lift.0 });
    }
    out
}

fn gantry() -> &'static Gantry {
    &HollowSunData::get().gantry
}

/// The legs of one move: (duration, gantry x at its end, gate pose at its end as (x, z) or None while the gate does
/// not move with the gantry).
fn legs(m: &GateMove) -> [(f32, f32, (f32, f32)); 5] {
    let g = gantry();
    let hung = CREST_Z + g.hoist_m;
    let (fz, tz) = (gate_z(m.from.1), gate_z(m.to.1));
    [
        ((m.from.0 - g.park_x).abs() / g.speed_mps, m.from.0, (m.from.0, fz)),
        ((hung - fz) / g.hoist_mps + g.latch_s, m.from.0, (m.from.0, hung)),
        ((m.to.0 - m.from.0).abs() / g.speed_mps, m.to.0, (m.to.0, hung)),
        ((hung - tz) / g.hoist_mps + g.latch_s, m.to.0, (m.to.0, tz)),
        ((g.park_x - m.to.0).abs() / g.speed_mps, g.park_x, (m.to.0, tz)),
    ]
}

/// How long a move takes (the tests check it fits its window).
pub fn move_time(m: &GateMove) -> f32 {
    legs(m).iter().map(|l| l.0).sum()
}

/// The gantry's x and both gates' (x, z of their foot) at `t`.
pub fn gantry_at(t: f32) -> (f32, [(f32, f32); 2]) {
    let g = gantry();
    let mut gates = [(g.rack_x[0], gate_z(false)), (g.slot_x[1], gate_z(true))];
    let mut x = g.park_x;
    for m in gate_moves(t) {
        if m.start > t {
            break;
        }
        let mut at = m.start;
        let (mut px, mut pg) = (g.park_x, (m.from.0, gate_z(m.from.1)));
        let mut done = true;
        for (dur, ex, eg) in legs(&m) {
            if t < at + dur {
                let f = ((t - at) / dur.max(1e-3)).clamp(0.0, 1.0);
                x = px + (ex - px) * f;
                gates[m.gate] = (pg.0 + (eg.0 - pg.0) * f, pg.1 + (eg.1 - pg.1) * f);
                done = false;
                break;
            }
            at += dur;
            (px, pg) = (ex, eg);
        }
        if done {
            x = g.park_x;
            gates[m.gate] = (m.to.0, gate_z(m.to.1));
        }
    }
    (x, gates)
}

fn gantry_parts() -> Vec<Piece> {
    let x = gantry().park_x;
    let (y0, y1) = (CREST_Y - 5.0, CREST_Y + 5.0);
    let mut v = Vec::new();
    for (a, b) in [(y0 + 0.5, y0 + 1.5), (y1 - 1.5, y1 - 0.5)] {
        v.push(slab([x - 0.6, a, x + 0.6, b, CREST_Z + 0.1, CREST_Z + 12.0], Role::Steel));
    }
    v.push(slab([x - 0.8, y0, x + 0.8, y1, CREST_Z + 12.0, CREST_Z + 13.4], Role::Steel));
    v
}

fn gate_part() -> Vec<Piece> {
    vec![slab([-GATE.x / 2.0, CREST_Y - GATE.y / 2.0, GATE.x / 2.0, CREST_Y + GATE.y / 2.0, 0.0, GATE.z], Role::Steel)]
}

// ------------------------------------------------------------------------------------------------ the Gorge Tram
/// The tram's ropes (y of each cabin's middle) and its cabins' size (along x, across y, tall).
pub const TRAM_Y: [f32; 2] = [553.0, 559.0];
pub const CABIN: Vec3 = Vec3::new(5.0, 2.6, 2.6);
/// The station platforms' heights (west, east).
pub const TRAM_Z: [f32; 2] = [44.0, 40.0];

/// The docks: the x where each platform's edge stands (west platform's east edge, east platform's west edge), found
/// from the ground: a metre past the last rock at platform height.
pub fn docks() -> (f32, f32) {
    static D: OnceLock<(f32, f32)> = OnceLock::new();
    *D.get_or_init(|| {
        let g = terrain::ground();
        let rock = |x: f32| {
            (TRAM_Y[0] - CABIN.y..=TRAM_Y[1] + CABIN.y)
                .step_by_f(0.5)
                .into_iter()
                .map(|y| g.at(x, y))
                .fold(f32::MIN, f32::max)
        };
        let mut w = 590.0;
        while rock(w) > TRAM_Z[0] - 1.5 {
            w += 0.5;
        }
        let mut e = 800.0;
        while rock(e) > TRAM_Z[1] - 1.5 {
            e -= 0.5;
        }
        (w.ceil() + 1.0, e.floor() - 1.0)
    })
}

trait StepBy {
    fn step_by_f(self, s: f32) -> Vec<f32>;
}

impl StepBy for std::ops::RangeInclusive<f32> {
    fn step_by_f(self, s: f32) -> Vec<f32> {
        let (a, b) = (*self.start(), *self.end());
        (0..=((b - a) / s) as usize).map(|i| a + i as f32 * s).collect()
    }
}

/// One crossing's time, and the place along it (0 west .. 1 east) at `t` seconds into it: easing in and out.
fn crossing(t: f32) -> (f32, f32) {
    let d = &HollowSunData::get().gorge_tram;
    let (w, e) = docks();
    let len = e - w - CABIN.x;
    let (v, ease) = (d.speed_mps, d.ease_s);
    let total = len / v + ease;
    let t = t.clamp(0.0, total);
    // trapezoid speed: accelerate over `ease`, cruise, decelerate over `ease`
    let a = v / ease;
    let s = if t < ease {
        0.5 * a * t * t
    } else if t < total - ease {
        0.5 * v * ease + v * (t - ease)
    } else {
        let r = total - t;
        len - 0.5 * a * r * r
    };
    (total, (s / len).clamp(0.0, 1.0))
}

/// Cabin `i`'s place (0 at the west dock .. 1 at the east dock) at `t`: cabin 0 leaves the west station at 0 while
/// cabin 1 leaves the east; they dwell, then cross back.
pub fn cabin_at(i: usize, t: f32) -> f32 {
    let d = &HollowSunData::get().gorge_tram;
    let (cross, _) = crossing(0.0);
    let period = 2.0 * (cross + d.dwell_s);
    let m = t.rem_euclid(period);
    let out = if m < cross {
        crossing(m).1
    } else if m < cross + d.dwell_s {
        1.0
    } else if m < 2.0 * cross + d.dwell_s {
        1.0 - crossing(m - cross - d.dwell_s).1
    } else {
        0.0
    };
    if i == 0 { out } else { 1.0 - out }
}

/// Cabin `i`'s offset from its rest pose (at the west dock, its floor at the west platform's height).
fn cabin_offset(i: usize, t: f32) -> Vec3 {
    let (w, e) = docks();
    let f = cabin_at(i, t);
    Vec3::new((e - w - CABIN.x) * f, 0.0, (TRAM_Z[1] - TRAM_Z[0]) * f)
}

fn cabin_parts(i: usize) -> Vec<Piece> {
    let (w, _) = docks();
    let (x0, x1, y0, y1, z) = (w, w + CABIN.x, TRAM_Y[i] - CABIN.y / 2.0, TRAM_Y[i] + CABIN.y / 2.0, TRAM_Z[0]);
    vec![
        slab([x0, y0, x1, y1, z - 0.3, z], Role::Steel),
        slab([x0, y0, x1, y0 + 0.1, z, z + CABIN.z], Role::Glass),
        slab([x0, y1 - 0.1, x1, y1, z, z + CABIN.z], Role::Glass),
        slab([x0, y0, x1, y1, z + CABIN.z, z + CABIN.z + 0.3], Role::Steel),
        slab([x0, y0, x0 + 0.15, y0 + 0.4, z, z + CABIN.z], Role::Steel),
        slab([x1 - 0.15, y0, x1, y0 + 0.4, z, z + CABIN.z], Role::Steel),
        slab([x0, y1 - 0.4, x0 + 0.15, y1, z, z + CABIN.z], Role::Steel),
        slab([x1 - 0.15, y1 - 0.4, x1, y1, z, z + CABIN.z], Role::Steel),
    ]
}

// ------------------------------------------------------------------------------------------------ the Cliff Lift
/// The cage: along x, across y, its skirt's height (crouch behind it), and its roof.
pub const CAGE: Vec3 = Vec3::new(4.0, 3.0, 2.8);
pub const SKIRT: f32 = 1.1;

/// The track's length and the point (x, floor z) at a distance along it from the foot.
pub fn track_point(s: f32) -> (f32, f32) {
    let mut s = s.max(0.0);
    for w in LIFT_TRACK.windows(2) {
        let l = Vec2::new(w[1].0 - w[0].0, w[1].1 - w[0].1).length();
        if s <= l {
            let f = s / l;
            return (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
        }
        s -= l;
    }
    let e = LIFT_TRACK[LIFT_TRACK.len() - 1];
    (e.0, e.1)
}

pub fn track_len() -> f32 {
    LIFT_TRACK.windows(2).map(|w| Vec2::new(w[1].0 - w[0].0, w[1].1 - w[0].1).length()).sum()
}

/// The distance of the Shelf stop along the track (the middle of the level part).
pub fn shelf_stop() -> f32 {
    let l0 = Vec2::new(LIFT_TRACK[1].0 - LIFT_TRACK[0].0, LIFT_TRACK[1].1 - LIFT_TRACK[0].1).length();
    l0 + (LIFT_TRACK[2].0 - LIFT_TRACK[1].0) / 2.0
}

/// The cage's distance along the track at `t` on the demo cycle: it waits at the head, comes down (stopping at the
/// Shelf), opens at the foot, climbs (stopping at the Shelf) and waits at the head again.
pub fn cage_at(t: f32) -> f32 {
    let d = &HollowSunData::get().cliff_lift;
    let (len, stop, v, open) = (track_len(), shelf_stop(), d.speed_mps, d.open_s);
    // (duration, from, to)
    let legs = [
        (d.demo_wait_s, len, len),
        ((len - stop) / v, len, stop),
        (open, stop, stop),
        (stop / v, stop, 0.0),
        (open, 0.0, 0.0),
        (stop / v, 0.0, stop),
        (open, stop, stop),
        ((len - stop) / v, stop, len),
    ];
    let period: f32 = legs.iter().map(|l| l.0).sum();
    let mut m = t.rem_euclid(period);
    for (dur, a, b) in legs {
        if m < dur {
            return a + (b - a) * (m / dur);
        }
        m -= dur;
    }
    len
}

fn cage_offset(t: f32) -> Vec3 {
    let (x, z) = track_point(cage_at(t));
    Vec3::new(x, LIFT_Y, z)
}

fn cage_parts() -> Vec<Piece> {
    let (hx, hy) = (CAGE.x / 2.0, CAGE.y / 2.0);
    vec![
        slab([-hx, -hy, hx, hy, -0.3, 0.0], Role::Steel),
        slab([-hx, -hy, hx, -hy + 0.1, 0.0, CAGE.z], Role::Steel),
        slab([-hx, hy - 0.1, hx, hy, 0.0, CAGE.z], Role::Steel),
        slab([-hx, -hy, -hx + 0.1, hy, 0.0, SKIRT], Role::Rail),
        slab([hx - 0.1, -hy, hx, hy, 0.0, SKIRT], Role::Rail),
        slab([-hx, -hy, hx, hy, CAGE.z, CAGE.z + 0.2], Role::Steel),
    ]
}

// ------------------------------------------------------------------------------------------------ all of them
/// Every mover.
pub fn movers() -> &'static [Mover] {
    static M: OnceLock<Vec<Mover>> = OnceLock::new();
    M.get_or_init(|| {
        vec![
            Mover {
                name: "gallery_door",
                parts: vec![slab(GALLERY_DOOR, Role::Steel)],
                offset: |t| lift(GALLERY_DOOR, state(t).gallery_doors()),
            },
            Mover {
                name: "intake_door_w",
                parts: vec![slab(INTAKE_DOORS[0], Role::Steel)],
                offset: |t| lift(INTAKE_DOORS[0], state(t).intake_doors()),
            },
            Mover {
                name: "intake_door_e",
                parts: vec![slab(INTAKE_DOORS[1], Role::Steel)],
                offset: |t| lift(INTAKE_DOORS[1], state(t).intake_doors()),
            },
            Mover {
                name: "vault_door",
                parts: vec![slab(VAULT_DOOR, Role::Steel)],
                offset: |t| lift(VAULT_DOOR, state(t).vault_door()),
            },
            Mover {
                name: "outfall_grille",
                parts: vec![slab(OUTFALL_GRILLE, Role::Rail)],
                offset: |t| lift(OUTFALL_GRILLE, state(t).outfall_grille()),
            },
            Mover { name: "gantry", parts: gantry_parts(), offset: |t| Vec3::X * (gantry_at(t).0 - gantry().park_x) },
            Mover {
                name: "gate_0",
                parts: gate_part(),
                offset: |t| {
                    let g = gantry_at(t).1[0];
                    Vec3::new(g.0, 0.0, g.1)
                },
            },
            Mover {
                name: "gate_1",
                parts: gate_part(),
                offset: |t| {
                    let g = gantry_at(t).1[1];
                    Vec3::new(g.0, 0.0, g.1)
                },
            },
            Mover { name: "tram_0", parts: cabin_parts(0), offset: |t| cabin_offset(0, t) },
            Mover { name: "tram_1", parts: cabin_parts(1), offset: |t| cabin_offset(1, t) },
            Mover { name: "cliff_lift", parts: cage_parts(), offset: cage_offset },
        ]
    })
}

/// Every mover's brushes at `tick`, with how far each moved since the tick before (Bevy frame).
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let t = tick as f32 / hz;
    let t0 = tick.saturating_sub(1) as f32 / hz;
    let (mut brushes, mut moved) = (Vec::new(), Vec::new());
    for m in movers() {
        let (now, before) = ((m.offset)(t), (m.offset)(t0));
        let d = now - before;
        for p in &m.parts {
            brushes.push(p.prism.moved(now).brush(p.role.kind(), p.role.look()));
            moved.push(Vec3::new(d.x, d.z, -d.y));
        }
    }
    (brushes, moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gantry_moves_fit_their_windows_and_loop_every_two_vents() {
        let g = gantry();
        let moves = gate_moves(2100.0);
        for m in &moves {
            let window = if m.to.1 { g.lower.1 - g.lower.0 } else { g.lift.1 - g.lift.0 };
            assert!(move_time(m) <= window, "{m:?} takes {} s", move_time(m));
        }
        // before the first vent: gate 0 on its rack, gate 1 in its slot; after two vents' moves, the same again
        let vents = Schedule::default().vents(2100.0);
        let (_, a) = gantry_at(0.0);
        let (x, b) = gantry_at(vents[1] + g.lift.1 + 1.0);
        assert_eq!(a, b);
        assert_eq!(x, g.park_x);
        // after a vent's lower window both gates are in their slots (the crest's cover is gone)
        let (_, c) = gantry_at(vents[0] + 5.0);
        assert!(c.iter().all(|g| g.1 < CREST_Z), "{c:?}");
        // pure: the same time gives the same pose
        assert_eq!(gantry_at(vents[0] - 40.0), gantry_at(vents[0] - 40.0));
    }

    #[test]
    fn the_tram_cabins_pass_each_other_and_dwell() {
        let d = &HollowSunData::get().gorge_tram;
        let (cross, _) = crossing(0.0);
        assert!((25.0..40.0).contains(&cross), "a crossing takes {cross} s");
        assert_eq!(cabin_at(0, 0.0), 0.0);
        assert_eq!(cabin_at(1, 0.0), 1.0);
        assert_eq!(cabin_at(0, cross + d.dwell_s / 2.0), 1.0);
        // mid-crossing they pass (both near the middle, on their own ropes)
        let m = cabin_at(0, cross / 2.0);
        assert!((m - 0.5).abs() < 0.05);
        assert!(TRAM_Y[1] - TRAM_Y[0] > CABIN.y);
        // smooth: no tick moves a cabin more than speed / hz (plus a little)
        for k in 1..(120 * 60) {
            let (a, b) = (cabin_offset(0, (k - 1) as f32 / 60.0), cabin_offset(0, k as f32 / 60.0));
            assert!((b - a).length() <= d.speed_mps / 60.0 * 1.05, "tick {k}");
        }
    }

    #[test]
    fn the_lift_runs_its_track() {
        assert!((cage_at(0.0) - track_len()).abs() < 1e-3);
        let (x, z) = track_point(0.0);
        assert_eq!((x, z), LIFT_TRACK[0]);
        let (x, z) = track_point(shelf_stop());
        assert!(z == 40.0 && x > LIFT_TRACK[1].0 && x < LIFT_TRACK[2].0);
        let lowest = (0..4000).map(|k| cage_at(k as f32 * 0.1)).fold(f32::MAX, f32::min);
        assert!(lowest < 0.01, "the demo cycle reaches the foot");
    }

    #[test]
    fn movers_are_pure_and_report_their_motion() {
        let (a, ma) = brushes_at(15_000, 60.0);
        let (b, mb) = brushes_at(15_000, 60.0);
        assert_eq!(a.len(), b.len());
        assert_eq!(ma, mb);
        assert_eq!(a.len(), ma.len());
    }
}
