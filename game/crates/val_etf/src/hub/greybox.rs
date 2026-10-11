//! The ship's greybox (`game/assets/maps/ship/ship_greybox.ron`): LAYOUT.md's rooms as boxes of the right size, the
//! furniture, the lights and the named sockets. It stands in for the art's ship (`art.rs`: `ship_interior.glb`,
//! `sockets.json`, `collision.json`) when that is missing. The frame and the socket contract are in the RON's header.

use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_sim::level::{Level, SpawnPoint};
use vetf_sim::movement::collision::{Brush, BrushKind, CollisionWorld, Look};

pub const GREYBOX_PATH: &str = "maps/ship/ship_greybox.ron";
const EMBEDDED: &str = include_str!("../../../../assets/maps/ship/ship_greybox.ron");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Greybox {
    pub wall_thickness: f32,
    /// A solid's `glow: 1.0` is this bright (emissive nits).
    pub glow_nits: f32,
    pub door_height: f32,
    pub rooms: Vec<Room>,
    #[serde(default)]
    pub roofs: Vec<Roof>,
    #[serde(default)]
    pub openings: Vec<Gap>,
    #[serde(default)]
    pub glass: Vec<Gap>,
    #[serde(default)]
    pub windows: Vec<WindowHole>,
    #[serde(default)]
    pub solids: Vec<Solid>,
    #[serde(default)]
    pub discs: Vec<Disc>,
    #[serde(default)]
    pub lights: Vec<RoomLight>,
    pub sockets: Vec<SocketSpec>,
}

/// A room's plan rectangle `(x0, y0, x1, y1)` and its height.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Room {
    pub id: String,
    pub rect: (f32, f32, f32, f32),
    pub height: f32,
    pub floor: u32,
    pub wall: u32,
    /// No ceiling (the cockpit's glass bubble; its panels are a `roofs` entry).
    #[serde(default)]
    pub open_roof: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Roof {
    pub rect: (f32, f32, f32, f32),
    pub z: f32,
    pub color: u32,
}

/// The wall line: x = `at` (X) or y = `at` (Y).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Axis {
    X,
    Y,
}

/// A stretch `from..to` along a wall line.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Gap {
    pub axis: Axis,
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct WindowHole {
    pub axis: Axis,
    pub at: f32,
    pub from: f32,
    pub to: f32,
    pub bottom: f32,
    pub top: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Solid {
    pub id: String,
    pub min: (f32, f32, f32),
    pub max: (f32, f32, f32),
    pub color: u32,
    #[serde(default = "yes")]
    pub collide: bool,
    /// A screen's glow (emissive strength).
    #[serde(default)]
    pub glow: f32,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Disc {
    pub at: (f32, f32),
    pub radius: f32,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RoomLight {
    pub at: (f32, f32, f32),
    pub color: u32,
    pub lumens: f32,
    pub range: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SocketSpec {
    pub name: String,
    pub at: (f32, f32, f32),
    pub look_at: (f32, f32, f32),
    /// Where F aims, when not the socket itself (the locker: Rain stands on the mirror pad).
    #[serde(default)]
    pub interact: Option<(f32, f32, f32)>,
}

/// A layout point (x toward the tail, y to starboard, z up) in Bevy (the nose down +Z, starboard -X).
pub fn to_bevy(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(-y, z, -x)
}

/// A layout box in Bevy, as (min, max).
pub fn box_to_bevy(min: (f32, f32, f32), max: (f32, f32, f32)) -> (Vec3, Vec3) {
    let (a, b) = (to_bevy(min.0, min.1, min.2), to_bevy(max.0, max.1, max.2));
    (a.min(b), a.max(b))
}

/// A camera socket's suggested field of view (degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fov {
    Vertical(f32),
    Horizontal(f32),
}

impl Fov {
    /// The vertical field of view (radians) at `aspect` (width / height).
    pub fn vertical_rad(self, aspect: f32) -> f32 {
        match self {
            Fov::Vertical(v) => v.to_radians(),
            Fov::Horizontal(h) => 2.0 * ((h.to_radians() * 0.5).tan() / aspect.max(0.1)).atan(),
        }
    }
}

/// A named place in the ship, in Bevy: where it is and where it looks (a camera socket's view direction), the field
/// of view it suggests, and where F aims at it if not at the socket itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Socket {
    pub pos: Vec3,
    pub forward: Vec3,
    pub fov: Option<Fov>,
    pub interact: Option<Vec3>,
}

impl Socket {
    /// A camera (or a body) here: looking along `forward`.
    pub fn transform(&self) -> Transform {
        let up = if self.forward.cross(Vec3::Y).length_squared() < 1e-6 { Vec3::Z } else { Vec3::Y };
        Transform::from_translation(self.pos).looking_to(self.forward, up)
    }

    /// Facing yaw on the ground (the sim's: 0 looks down -Z, turning left is positive).
    pub fn yaw(&self) -> f32 {
        let f = Vec3::new(self.forward.x, 0.0, self.forward.z).normalize_or(Vec3::NEG_Z);
        (-f.x).atan2(-f.z)
    }

    /// Where F aims at it.
    pub fn aim_point(&self) -> Vec3 {
        self.interact.unwrap_or(self.pos)
    }
}

/// The ship's sockets by name: the art's (`sockets.json`) or the greybox's.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ShipSockets {
    pub by_name: HashMap<String, Socket>,
}

impl ShipSockets {
    pub fn get(&self, name: &str) -> Option<Socket> {
        self.by_name.get(name).copied()
    }

    pub fn station(&self, id: &str) -> Option<Socket> {
        self.get(&format!("STATION_{id}"))
    }

    pub fn cam(&self, id: &str) -> Option<Socket> {
        self.get(&format!("CAM_{id}"))
    }

    /// `SPAWN_PAD_0` .. in order, pad 0 nearest the hatch (the guests' pads: visiting friends, a later step).
    #[allow(dead_code)]
    pub fn spawn_pads(&self) -> Vec<Socket> {
        (0..).map_while(|i| self.get(&format!("SPAWN_PAD_{i}"))).collect()
    }
}

/// A node name the socket contract knows.
#[cfg(test)]
pub fn is_socket_name(name: &str) -> bool {
    name == "BOOT_CAM"
        || name == "HATCH_drop_pod"
        || ["STATION_", "CAM_", "SPAWN_PAD_", "GUN_", "TARGET_"]
            .iter()
            .any(|p| name.starts_with(p) && name.len() > p.len())
}

/// One wall piece: on its line, from..to, up to `height`; `glass` stretches collide but are not drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSeg {
    pub axis: Axis,
    pub at: f32,
    pub from: f32,
    pub to: f32,
    pub height: f32,
    pub glass: bool,
    /// A lintel over a doorway (drawn and solid from the door height up).
    pub lintel: bool,
}

impl Greybox {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("the built-in ship_greybox.ron is valid")
    }

    pub fn load() -> Self {
        let path = crate::config::assets_root().join(GREYBOX_PATH);
        match std::fs::read_to_string(&path).map(|t| ron::from_str::<Greybox>(&t)) {
            Ok(Ok(g)) => g,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in greybox", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The walls: every room edge on its line, merged (the taller room's height where rooms meet), with the doorways
    /// cut out (a lintel over each where the wall is taller than the door) and the glass marked.
    pub fn walls(&self) -> Vec<WallSeg> {
        const EPS: f32 = 1e-4;
        // Every room edge: (axis, at) -> [(from, to, height)].
        let mut lines: Vec<((Axis, f32), Vec<(f32, f32, f32)>)> = Vec::new();
        let mut add = |axis: Axis, at: f32, from: f32, to: f32, h: f32| match lines
            .iter_mut()
            .find(|((a, x), _)| *a == axis && (*x - at).abs() < EPS)
        {
            Some((_, v)) => v.push((from, to, h)),
            None => lines.push(((axis, at), vec![(from, to, h)])),
        };
        for r in &self.rooms {
            let (x0, y0, x1, y1) = r.rect;
            add(Axis::X, x0, y0, y1, r.height);
            add(Axis::X, x1, y0, y1, r.height);
            add(Axis::Y, y0, x0, x1, r.height);
            add(Axis::Y, y1, x0, x1, r.height);
        }
        let on = |g: &Gap, axis: Axis, at: f32, a: f32, b: f32| {
            g.axis == axis && (g.at - at).abs() < EPS && g.from <= a + EPS && g.to >= b - EPS
        };
        let mut out = Vec::new();
        for ((axis, at), spans) in lines {
            // Elementary pieces between every span end and gap end on this line.
            let mut cuts: Vec<f32> = spans.iter().flat_map(|s| [s.0, s.1]).collect();
            for g in self.openings.iter().chain(&self.glass).filter(|g| g.axis == axis && (g.at - at).abs() < EPS) {
                cuts.extend([g.from, g.to]);
            }
            cuts.sort_by(f32::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < EPS);
            let mut pieces: Vec<WallSeg> = Vec::new();
            for w in cuts.windows(2) {
                let (a, b) = (w[0], w[1]);
                if b - a < EPS {
                    continue;
                }
                let mid = (a + b) * 0.5;
                let height = spans.iter().filter(|s| s.0 <= mid && mid <= s.1).map(|s| s.2).fold(0.0, f32::max);
                if height <= 0.0 {
                    continue;
                }
                let door = self.openings.iter().any(|g| on(g, axis, at, a, b));
                if door && height <= self.door_height + EPS {
                    continue;
                }
                let glass = self.glass.iter().any(|g| on(g, axis, at, a, b));
                let seg = WallSeg { axis, at, from: a, to: b, height, glass, lintel: door };
                match pieces.last_mut() {
                    Some(p) if (p.to - a).abs() < EPS && p.height == height && p.glass == glass && p.lintel == door => {
                        p.to = b;
                    }
                    _ => pieces.push(seg),
                }
            }
            out.extend(pieces);
        }
        out
    }

    /// A wall piece's box (layout frame): `t` thick about its line, ends overlapping their neighbours by half of it.
    pub fn wall_box(&self, w: &WallSeg) -> ((f32, f32, f32), (f32, f32, f32)) {
        let h = self.wall_thickness * 0.5;
        let z0 = if w.lintel { self.door_height } else { 0.0 };
        match w.axis {
            Axis::X => ((w.at - h, w.from - h, z0), (w.at + h, w.to + h, w.height)),
            Axis::Y => ((w.from - h, w.at - h, z0), (w.to + h, w.at + h, w.height)),
        }
    }

    /// The parts of a wall piece that are drawn: below and above each window, and between windows.
    pub fn drawn_parts(&self, w: &WallSeg) -> Vec<((f32, f32, f32), (f32, f32, f32))> {
        if w.glass {
            return Vec::new();
        }
        let (min, max) = self.wall_box(w);
        let holes: Vec<&WindowHole> = self
            .windows
            .iter()
            .filter(|h| h.axis == w.axis && (h.at - w.at).abs() < 1e-4 && h.from < w.to && h.to > w.from)
            .collect();
        if holes.is_empty() {
            return vec![(min, max)];
        }
        // Along the wall: solid between holes, and the sill / head pieces over each hole.
        let along = |v: (f32, f32, f32)| if w.axis == Axis::X { v.1 } else { v.0 };
        let with = |v: (f32, f32, f32), s: f32, z: Option<f32>| {
            let mut v = if w.axis == Axis::X { (v.0, s, v.2) } else { (s, v.1, v.2) };
            if let Some(z) = z {
                v.2 = z;
            }
            v
        };
        let mut parts = Vec::new();
        let mut cursor = along(min);
        let mut sorted = holes;
        sorted.sort_by(|a, b| a.from.total_cmp(&b.from));
        for h in sorted {
            let (a, b) = (h.from.max(w.from), h.to.min(w.to));
            if a > cursor {
                parts.push((with(min, cursor, None), with(max, a, None)));
            }
            parts.push((with(min, a, None), with(max, b, Some(h.bottom))));
            parts.push((with(min, a, Some(h.top)), with(max, b, None)));
            cursor = b;
        }
        if along(max) > cursor {
            parts.push((with(min, cursor, None), with(max, along(max), None)));
        }
        parts
    }

    /// The sockets in Bevy's frame.
    pub fn sockets(&self) -> ShipSockets {
        let by_name = self
            .sockets
            .iter()
            .map(|s| {
                let pos = to_bevy(s.at.0, s.at.1, s.at.2);
                let target = to_bevy(s.look_at.0, s.look_at.1, s.look_at.2);
                let interact = s.interact.map(|p| to_bevy(p.0, p.1, p.2));
                (s.name.clone(), Socket { pos, forward: (target - pos).normalize_or(Vec3::Z), fov: None, interact })
            })
            .collect();
        ShipSockets { by_name }
    }

    /// The ship as a level for the character controller: floors, walls (glass too), ceilings and the furniture that
    /// collides. Rain starts at the pilot seat.
    pub fn level(&self) -> Level {
        let mut world = CollisionWorld::default();
        let solid = |min: (f32, f32, f32), max: (f32, f32, f32), look: Look| {
            let (a, b) = box_to_bevy(min, max);
            Brush::cuboid(a, b, BrushKind::Solid).with_look(look)
        };
        for r in &self.rooms {
            let (x0, y0, x1, y1) = r.rect;
            world.push(solid((x0, y0, -0.3), (x1, y1, 0.0), Look::Floor));
            if !r.open_roof {
                world.push(solid((x0, y0, r.height), (x1, y1, r.height + 0.2), Look::Roof));
            }
        }
        for roof in &self.roofs {
            let (x0, y0, x1, y1) = roof.rect;
            world.push(solid((x0, y0, roof.z), (x1, y1, roof.z + 0.2), Look::Roof));
        }
        for w in self.walls() {
            let (min, max) = self.wall_box(&w);
            world.push(solid(min, max, if w.glass { Look::Glass } else { Look::Wall }));
        }
        for s in self.solids.iter().filter(|s| s.collide) {
            world.push(solid(s.min, s.max, Look::Prop));
        }
        world.build_index();
        let start = self.sockets().get("STATION_pilot_seat").map_or(Vec3::ZERO, |s| Vec3::new(s.pos.x, 0.0, s.pos.z));
        Level {
            name: "ship".into(),
            world,
            spawns: vec![SpawnPoint { pos: start, yaw: std::f32::consts::PI, team: None }],
            kill_y: -10.0,
            ..default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(walls: &[WallSeg], axis: Axis, at: f32, inside: f32) -> Option<&WallSeg> {
        walls.iter().find(|w| w.axis == axis && (w.at - at).abs() < 1e-4 && w.from <= inside && inside <= w.to)
    }

    #[test]
    fn the_greybox_parses_and_matches_the_built_in_copy() {
        assert_eq!(Greybox::load(), Greybox::embedded());
    }

    /// Every socket the hub needs is there: the boot view, each station's interact point and camera, the mirror pad,
    /// the eight guest pads and the hatch.
    #[test]
    fn the_greybox_loads_every_socket() {
        let s = Greybox::embedded().sockets();
        assert!(s.get("BOOT_CAM").is_some() && s.get("HATCH_drop_pod").is_some());
        let locker = s.station("locker").unwrap();
        assert!(locker.aim_point().distance(locker.pos) > 0.5, "F aims at the locker, Rain stands on the pad");
        let hub = super::super::data::HubData::embedded();
        for st in &hub.stations {
            assert!(s.station(&st.id).is_some(), "STATION_{}", st.id);
            assert!(s.cam(&st.id).is_some(), "CAM_{}", st.id);
        }
        assert_eq!(s.spawn_pads().len(), hub.visitors.pads, "SPAWN_PAD_1..8");
        // The boot view looks out of the canopy (+Z), a little up; the eye sits about 1.15 m up.
        let boot = s.get("BOOT_CAM").unwrap();
        assert!(boot.forward.z > 0.95 && boot.forward.y > 0.0, "{boot:?}");
        assert!((boot.pos.y - 1.15).abs() < 0.01);
        assert!(s.cam("pilot_seat").unwrap().forward.y < -0.3, "the console view tilts down onto the flight console");
        assert!(s.by_name.keys().all(|n| is_socket_name(n)));
    }

    #[test]
    fn layout_points_turn_into_the_ship_frame() {
        assert_eq!(to_bevy(2.0, 0.0, 1.0), Vec3::new(0.0, 1.0, -2.0), "toward the tail is -Z");
        assert_eq!(to_bevy(0.0, 1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), "starboard is -X");
        let s = Socket { pos: Vec3::ZERO, forward: Vec3::Z, fov: None, interact: None };
        assert!((s.yaw().abs() - std::f32::consts::PI).abs() < 1e-5, "facing the nose");
        assert!(s.transform().forward().abs_diff_eq(Vec3::Z, 1e-5), "a socket's forward is its camera's");
        let h = Fov::Horizontal(90.0).vertical_rad(16.0 / 9.0).to_degrees();
        assert!((h - 58.7).abs() < 0.2, "90 degrees across at 16:9 is about 58.7 up and down: {h}");
        assert_eq!(Fov::Vertical(50.0).vertical_rad(2.0), 50f32.to_radians());
    }

    /// The doorways are open, the head and the reserved bays closed, the canopy glass.
    #[test]
    fn walls_have_their_doorways() {
        let g = Greybox::embedded();
        let w = g.walls();
        assert!(seg(&w, Axis::X, 6.0, 0.0).is_none_or(|s| s.lintel), "cockpit to aisle is open");
        assert!(seg(&w, Axis::X, 6.0, -3.0).is_some_and(|s| !s.lintel), "beside it the wall stands");
        assert!(seg(&w, Axis::Y, -1.0, 7.7).is_none_or(|s| s.lintel), "the lounge's archway");
        assert!(seg(&w, Axis::Y, 1.0, 14.9).is_some_and(|s| !s.lintel), "the head's door stays shut");
        assert!(seg(&w, Axis::Y, -1.0, 19.0).is_some_and(|s| !s.lintel), "the workbench bay is closed");
        assert!(seg(&w, Axis::X, 0.0, 0.0).is_some_and(|s| s.glass), "the canopy is glass");
        let hold = seg(&w, Axis::X, 22.0, -3.0).unwrap();
        assert_eq!(hold.height, 5.0, "the hold's wall is the taller one");
        let over = seg(&w, Axis::X, 22.0, 0.0).expect("a lintel over the hold's archway");
        assert!(over.lintel && over.height == 5.0);
        // The porthole is a hole in the drawn wall only.
        let lounge = seg(&w, Axis::Y, -5.0, 9.0).unwrap();
        assert!(g.drawn_parts(lounge).len() >= 3, "below, above and beside the porthole");
    }

    /// Rain can walk from the pilot seat down the aisle to the hold, and not through the head's door.
    #[test]
    fn the_level_lets_rain_walk_the_aisle() {
        let level = Greybox::embedded().level();
        let half = Vec3::new(0.3, 0.8, 0.3);
        let at = |x: f32, y: f32| to_bevy(x, y, 0.9);
        let free = |a: Vec3, b: Vec3| !level.world.trace_box(a, b, half).hit();
        assert!(free(at(2.4, 0.0), at(5.5, 0.0)), "around the pilot seat");
        assert!(free(at(5.0, 0.0), at(21.5, 0.0)), "down the aisle");
        assert!(free(at(21.0, 0.0), at(22.7, 0.0)), "into the hold, up to the practice table");
        assert!(free(at(22.9, -1.05), at(30.5, -1.05)), "beside the lane");
        assert!(free(at(7.7, 0.0), at(7.7, -2.0)), "into the lounge");
        assert!(!free(at(14.9, 0.0), at(14.9, 2.0)), "the head stays shut");
        assert!(!free(at(2.4, 0.0), at(-1.0, 0.0)), "the canopy holds");
        assert!(level.spawns[0].pos.z < 0.0, "Rain starts behind the canopy");
    }
}
