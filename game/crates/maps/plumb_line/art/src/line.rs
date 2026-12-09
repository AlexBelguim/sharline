//! The Line and the climber's moving parts: the ribbon from the pit up into the sky (orange and white bands near the
//! ground, red lamps, a hairline above), the car (built at deck 0 and lifted to its deck each frame), the four boarding
//! gates' leaves and the four counterweight sledges, posed from the match tick exactly as the sim poses their collision
//! ([`vetf_map_plumb_line::climber`]).

use super::kit::{self, LINE_BLUE, RIBBON, SIGNAL};
use crate::harbour::Paint;
use crate::harbour::containers;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use vetf_map_plumb_line::climber::{self, MoverPiece, Part, State, SwitchLog};
use vetf_map_plumb_line::data::PlumbData;
use vetf_map_plumb_line::layout::{CRADLE, RIBBON_TOP};

/// `plumb_line.rs` `art.line`: how the ribbon is drawn.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
pub struct LineArt {
    /// Where the drawn ribbon ends (m above the plateau): it runs on into the sky dome.
    pub top_m: f32,
    /// The aviation bands near the ground: up to this height, each this long.
    pub bands_to_m: f32,
    pub band_m: f32,
    /// The red warning lamps' spacing.
    pub lamp_every_m: f32,
}

/// The three ribbons' centres across x from the cradle, and their width and thickness: inside the car's drive block,
/// which grips them.
const RIBBONS: [f32; 3] = [-1.2, 0.0, 1.2];
const RIBBON_W: f32 = 0.9;
const RIBBON_T: f32 = 0.25;

/// The ribbon: (near, far). The near part (to `bands_to_m`) casts shadows; the far one is a hairline into the zenith.
pub fn ribbon(a: &LineArt) -> (ArtMesh, ArtMesh) {
    let (cx, cy) = CRADLE;
    let base = RIBBON_TOP;
    let mut near = ArtMesh::default();
    let mut far = ArtMesh::default();
    let n = ((a.bands_to_m - base) / a.band_m).ceil().max(1.0) as usize;
    for &dx in &RIBBONS {
        let (x0, x1) = (cx + dx - RIBBON_W / 2.0, cx + dx + RIBBON_W / 2.0);
        let (y0, y1) = (cy - RIBBON_T / 2.0, cy + RIBBON_T / 2.0);
        for i in 0..n {
            let z0 = base + a.band_m * i as f32;
            let z1 = (z0 + a.band_m).min(a.bands_to_m);
            let paint = if i % 2 == 0 { SIGNAL } else { RIBBON };
            near.cuboid(paint, Vec3::new(x0 + 0.06, y0, z0), Vec3::new(x1 - 0.06, y1, z1));
        }
        // Line-blue edges the whole way up the near part
        for (e0, e1) in [(x0, x0 + 0.06), (x1 - 0.06, x1)] {
            near.cuboid(LINE_BLUE, Vec3::new(e0, y0, base), Vec3::new(e1, y1, a.bands_to_m));
        }
    }
    // the red warning lamps, on the bundle's south and north faces
    let mut z = base + a.lamp_every_m;
    while z < a.bands_to_m {
        for (y0, y1) in
            [(cy - RIBBON_T / 2.0 - 0.12, cy - RIBBON_T / 2.0), (cy + RIBBON_T / 2.0, cy + RIBBON_T / 2.0 + 0.12)]
        {
            near.cuboid(Paint::TailRed, Vec3::new(cx - 0.3, y0, z), Vec3::new(cx + 0.3, y1, z + 0.6));
        }
        z += a.lamp_every_m;
    }
    // the far Line: one ribbon narrowing to a hairline, a glint high up
    far.frustum(RIBBON, Vec3::new(cx, cy, a.bands_to_m), Vec3::new(cx, cy, a.top_m), 1.8, 0.5, 4);
    far.cuboid(
        Paint::Lamp,
        Vec3::new(cx - 3.0, cy - 3.0, a.top_m * 0.8),
        Vec3::new(cx + 3.0, cy + 3.0, a.top_m * 0.8 + 4.0),
    );
    (near, far)
}

/// The car with its deck at 0: the orange cage, its floor, the drive block round the ribbon, the roof and its rails,
/// the stair, the two CARGO PODs.
pub fn car_mesh(d: &PlumbData) -> ArtMesh {
    let mut m = ArtMesh::default();
    for p in climber::car_pieces(&d.climber.car, 0.0) {
        car_piece(&mut m, &p);
    }
    m
}

fn bounds(p: &MoverPiece) -> (Vec3, Vec3) {
    p.design_box()
}

fn car_piece(m: &mut ArtMesh, p: &MoverPiece) {
    let (a, b) = bounds(p);
    match p.part {
        Part::CarFloor => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Part::CarDrive => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 1.0));
            m.cuboid(SIGNAL, Vec3::new(a.x, a.y, b.z - 1.0), b);
            // the drive's lamps, white, on each face near the top
            for (p0, p1) in [
                (Vec3::new(a.x + 0.4, a.y - 0.05, b.z - 0.7), Vec3::new(b.x - 0.4, a.y, b.z - 0.4)),
                (Vec3::new(a.x + 0.4, b.y, b.z - 0.7), Vec3::new(b.x - 0.4, b.y + 0.05, b.z - 0.4)),
            ] {
                m.cuboid(Paint::Lamp, p0, p1);
            }
        }
        Part::CarPost => m.cuboid(SIGNAL, a, b),
        Part::CarPanel => {
            m.cuboid(SIGNAL, a, Vec3::new(b.x, b.y, b.z - 0.1));
            m.cuboid(Paint::Trim, Vec3::new(a.x, a.y, b.z - 0.1), b);
        }
        Part::CarRoof => {
            m.cuboid(Paint::CabWhite, a, Vec3::new(b.x, b.y, b.z - 0.05));
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.05), b);
        }
        Part::CarRail => kit::rail(m, a, b),
        Part::CarStair => kit::stair(m, a, b, Vec3::Y),
        Part::CarPod(_) => match containers::by_id("climber_pod") {
            Some(c) => kit::place(m, containers::mesh(c, containers::State::Closed), a, b),
            None => m.cuboid(Paint::ShipWhite, a, b),
        },
        Part::Gate(_) | Part::Sledge(_) | Part::InclineDeck | Part::InclineRail(_) => {}
    }
}

/// A gate leaf, shut (its mover's offset slides it open).
pub fn gate_mesh(i: u8) -> ArtMesh {
    let mut m = ArtMesh::default();
    if let Some(p) = climber::gate_pieces(0.0).into_iter().find(|p| p.part == Part::Gate(i)) {
        let (a, b) = bounds(&p);
        // a hazard-striped frame round a mesh leaf
        let along_x = b.x - a.x >= b.y - a.y;
        let f = 0.12;
        m.cuboid(Paint::Hazard, Vec3::new(a.x, a.y, b.z - f), b);
        m.cuboid(Paint::Hazard, a, Vec3::new(b.x, b.y, a.z + f));
        if along_x {
            m.cuboid(SIGNAL, Vec3::new(a.x, a.y, a.z + f), Vec3::new(a.x + f, b.y, b.z - f));
            m.cuboid(SIGNAL, Vec3::new(b.x - f, a.y, a.z + f), Vec3::new(b.x, b.y, b.z - f));
            m.cuboid(Paint::Fence, Vec3::new(a.x + f, a.y + 0.03, a.z + f), Vec3::new(b.x - f, b.y - 0.03, b.z - f));
        } else {
            m.cuboid(SIGNAL, Vec3::new(a.x, a.y, a.z + f), Vec3::new(b.x, a.y + f, b.z - f));
            m.cuboid(SIGNAL, Vec3::new(a.x, b.y - f, a.z + f), Vec3::new(b.x, b.y, b.z - f));
            m.cuboid(Paint::Fence, Vec3::new(a.x + 0.03, a.y + f, a.z + f), Vec3::new(b.x - 0.03, b.y - f, b.z - f));
        }
    }
    m
}

/// A counterweight sledge at rest: a concrete block in a steel frame, hazard stripes on its ends.
pub fn sledge_mesh(i: u8) -> ArtMesh {
    let mut m = ArtMesh::default();
    if let Some(p) = climber::sledge_pieces(0.0).into_iter().find(|p| p.part == Part::Sledge(i)) {
        let (a, b) = bounds(&p);
        m.cuboid(Paint::Concrete, a + Vec3::new(0.2, 0.2, 0.0), Vec3::new(b.x - 0.2, b.y - 0.2, b.z - 0.3));
        m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, b.z - 0.3), b);
        for (x0, x1) in [(a.x, a.x + 0.2), (b.x - 0.2, b.x)] {
            m.cuboid(Paint::SteelDark, Vec3::new(x0, a.y, a.z), Vec3::new(x1, b.y, b.z - 0.3));
        }
        for (y0, y1) in [(a.y, a.y + 0.2), (b.y - 0.2, b.y)] {
            m.cuboid(Paint::Hazard, Vec3::new(a.x + 0.2, y0, a.z), Vec3::new(b.x - 0.2, y1, b.z - 0.3));
        }
    }
    m
}

/// A moving part of the climber.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mover {
    Car,
    Gate(u8),
    Sledge,
    /// The Shift Incline's car (STORY_LAYOUT.md 8; [`super::incline`]).
    Incline,
}

impl Mover {
    /// Its offset (Bevy frame) from where its mesh was built, in `s`.
    pub fn offset(self, d: &PlumbData, s: &State) -> Vec3 {
        let design = match self {
            Mover::Car => Vec3::new(0.0, 0.0, s.deck_z),
            Mover::Gate(i) => {
                let slide = s.gates_open.clamp(0.0, 1.0) * (vetf_map_plumb_line::layout::GATE_W + 0.4);
                match i {
                    0 => Vec3::new(slide, 0.0, 0.0),
                    1 => Vec3::new(0.0, slide, 0.0),
                    2 => Vec3::new(-slide, 0.0, 0.0),
                    _ => Vec3::new(0.0, -slide, 0.0),
                }
            }
            Mover::Sledge => Vec3::new(0.0, s.sledge_y, 0.0),
            Mover::Incline => super::incline::offset(&d.incline, s.incline),
        };
        crate::harbour::mesh::to_bevy(design)
    }
}

/// Poses the climber's parts where the match tick has them (the tick plus the time since it, at the sim's rate). No
/// switches yet: the switch log is not replicated (BUILD_NOTES.md, requests).
pub fn animate(
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    mut parts: Query<(&Mover, &mut Transform)>,
) {
    let Some(timeline) = timeline else { return };
    if parts.is_empty() {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let t = climber::secs(timeline.tick().0, fixed.overstep_fraction(), hz);
    let d = PlumbData::embedded();
    let s = State::at(d, t, &SwitchLog::default());
    for (m, mut tf) in &mut parts {
        let want = m.offset(d, &s);
        if tf.translation != want {
            tf.translation = want;
        }
    }
}
