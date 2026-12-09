//! The quay cranes at work: the two ship-to-shore cranes beyond the fence move boxes between the berth ship and the
//! trucks under them, on a loop. Each crane has two boxes and four places for them: two cells in its bay of the ship
//! (left empty by the ship's stacks, `surroundings::STS`) and two truck lanes on the quay between its legs. One loop
//! is four moves: box A ship to a truck, box B off a truck onto the ship, box A back aboard, box B back ashore; then
//! it starts again, the cranes half a loop apart. A move is the trolley running out empty, the spreader lowering,
//! latching, hoisting, the run back, lowering, letting go and hoisting clear. A box set on a truck leaves on it: the
//! truck drives a loop through the terminal and comes back for the crane's next move at its lane
//! (`traffic.rs`).
//!
//! They are scenery only, beyond the fence: nothing collides with them and they are not networked, so every
//! player's quay cranes run on their own clock.
//!
//! The yard's own gantry crane works too, in play ([`YardPart`]): the whole gantry drives along its rails, and its
//! trolley, cab, spreader and three 20 ft boxes move as `vetf_sim::maps::harbour_yard::crane` says, which is also
//! their collision. Both come from the match's tick, so what you see is what blocks you, on every machine.

use super::kit::{Detail, Local, container};
use super::mesh::{ArtMesh, to_bevy};
use super::surroundings::{BOX_LEN, BOX_WID, DECK, STS, STS_BOOM, STS_LANES, bay_centre, row_centre};
use super::traffic::{self, Truck, TruckPose, placed};
use super::{CelMaterial, CelUniform, Paint, prop_material};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_sim::maps::harbour_yard::{Piece, crane, dims};

/// The spreader's underside when it runs with or without a box: clear of the ship's stacks with one hanging under it.
pub const HOIST_HIGH: f32 = 35.0;
/// The truck lanes on the quay (y) between a crane's legs, where its trucks wait to be loaded or unloaded.
pub const QUAY_SPOTS: [f32; 2] = [51.6, 55.2];
/// Seconds to latch or let go.
const LATCH_S: f32 = 1.2;
/// The trolley's and the hoist's pace: a fixed start-up time plus metres per second.
const TRAVEL: (f32, f32) = (2.5, 5.0);
const HOIST: (f32, f32) = (1.5, 4.0);

/// Where one box can stand: its top's middle.
type Spot = Vec3;

/// One leg of the loop: the trolley's y and the spreader's underside eased from `from` to `to`, a box on the
/// spreader or not, and where each box stands meanwhile (a carried one: wherever the spreader is).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub secs: f32,
    pub trolley: (f32, f32),
    pub hoist: (f32, f32),
    pub carry: Option<usize>,
    pub at: [usize; 2],
}

/// One crane's loop.
#[derive(Debug, Clone, PartialEq)]
pub struct Rig {
    pub cx: f32,
    /// The four places: two ship cells, then two quay spots.
    pub spots: [Spot; 4],
    pub legs: Vec<Leg>,
    pub period: f32,
    /// Where in its loop it starts (s).
    pub offset: f32,
    pub colours: [u8; 2],
    /// The trucks waiting in the two quay lanes, in the quay spots' order.
    pub trucks: [Truck; 2],
}

/// Where a crane is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub trolley_y: f32,
    /// The spreader's underside.
    pub hoist: f32,
    /// Each box's top middle, and which way it faces (0: along x, as the crane hangs it).
    pub boxes: [Vec3; 2],
    pub box_yaw: [f32; 2],
    /// Each truck's trailer and tractor.
    pub trucks: [TruckPose; 2],
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Rig {
    /// The loop of the crane working bay `bay`, rows `rows` of the berth ship, its trucks coming and going by the
    /// terminal lanes `lanes` (west, east of it).
    pub fn new(bay: usize, rows: [usize; 2], offset: f32, colours: [u8; 2], lanes: (f32, f32)) -> Self {
        let cx = bay_centre(bay);
        let ship_top = DECK + 0.7 + dims::BOX_H;
        let truck_top = traffic::DECK + dims::BOX_H;
        let spots = [
            Vec3::new(cx, row_centre(rows[0]), ship_top),
            Vec3::new(cx, row_centre(rows[1]), ship_top),
            Vec3::new(cx, QUAY_SPOTS[0], truck_top),
            Vec3::new(cx, QUAY_SPOTS[1], truck_top),
        ];
        // box 0 starts in ship cell 0, box 1 on quay spot 0; the four moves bring them back there
        let moves = [(0usize, 3usize), (1, 1), (0, 0), (1, 2)];
        let mut at = [0usize, 2];
        let mut y = spots[2].y;
        let mut legs = Vec::new();
        let leg = |legs: &mut Vec<Leg>, secs: f32, trolley, hoist, carry, at: [usize; 2]| {
            legs.push(Leg { secs, trolley, hoist, carry, at });
        };
        for (b, to) in moves {
            let src = spots[at[b]];
            let dst = spots[to];
            let run = |a: f32, b: f32| TRAVEL.0 + (a - b).abs() / TRAVEL.1;
            let lift = |a: f32, b: f32| HOIST.0 + (a - b).abs() / HOIST.1;
            leg(&mut legs, run(y, src.y), (y, src.y), (HOIST_HIGH, HOIST_HIGH), None, at);
            leg(&mut legs, lift(HOIST_HIGH, src.z), (src.y, src.y), (HOIST_HIGH, src.z), None, at);
            leg(&mut legs, LATCH_S, (src.y, src.y), (src.z, src.z), None, at);
            leg(&mut legs, lift(src.z, HOIST_HIGH), (src.y, src.y), (src.z, HOIST_HIGH), Some(b), at);
            leg(&mut legs, run(src.y, dst.y), (src.y, dst.y), (HOIST_HIGH, HOIST_HIGH), Some(b), at);
            leg(&mut legs, lift(HOIST_HIGH, dst.z), (dst.y, dst.y), (HOIST_HIGH, dst.z), Some(b), at);
            at[b] = to;
            leg(&mut legs, LATCH_S, (dst.y, dst.y), (dst.z, dst.z), None, at);
            leg(&mut legs, lift(dst.z, HOIST_HIGH), (dst.y, dst.y), (dst.z, HOIST_HIGH), None, at);
            y = dst.y;
        }
        let period: f32 = legs.iter().map(|l| l.secs).sum();
        // each truck waits in its lane while the spreader is down over it (lowering, latching, lifting), and a moment
        // either side; between those it drives its round
        let routes = traffic::crane_routes(cx, QUAY_SPOTS, lanes.0, lanes.1);
        let trucks = [0usize, 1].map(|k| {
            let spot = spots[2 + k];
            let mut windows: Vec<(f32, f32)> = Vec::new();
            let mut t = 0.0;
            for l in &legs {
                let over = (l.trolley.0 - spot.y).abs() < 1e-3 && (l.trolley.1 - spot.y).abs() < 1e-3;
                if over && l.hoist.0.min(l.hoist.1) < HOIST_HIGH - 1.0 {
                    let (a, b) = (t - 2.0, t + l.secs + 2.0);
                    match windows.last_mut() {
                        Some(w) if a <= w.1 => w.1 = b,
                        _ => windows.push((a, b)),
                    }
                }
                t += l.secs;
            }
            // a window over the loop's start is moved to lie inside it
            for w in &mut windows {
                if w.0 < 0.0 {
                    *w = (w.0 + period, w.1 + period);
                }
            }
            windows.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (route, park, park_yaw) = routes[k].clone();
            Truck { route, park, park_yaw, windows, period, colour: [2, 5, 6, 0][k + 2 * (bay % 2)] }
        });
        Rig { cx, spots, legs, period, offset, colours, trucks }
    }

    /// The crane at `t` seconds.
    pub fn pose(&self, t: f32) -> Pose {
        let t_loop = t;
        let mut t = (t + self.offset).rem_euclid(self.period);
        let mut leg = self.legs[self.legs.len() - 1];
        let mut k = 1.0;
        for l in &self.legs {
            if t < l.secs {
                leg = *l;
                k = ease(t / l.secs);
                break;
            }
            t -= l.secs;
        }
        let trolley_y = leg.trolley.0 + (leg.trolley.1 - leg.trolley.0) * k;
        let hoist = leg.hoist.0 + (leg.hoist.1 - leg.hoist.0) * k;
        let tt = (t_loop + self.offset).rem_euclid(self.period);
        let trucks = [0, 1].map(|i| self.trucks[i].at(tt));
        let mut box_yaw = [0.0; 2];
        let boxes = [0, 1].map(|b| {
            if leg.carry == Some(b) {
                return Vec3::new(self.cx, trolley_y, hoist);
            }
            let at = leg.at[b];
            if at >= 2 {
                // on its truck, wherever that is
                let (p, yaw) = trucks[at - 2].trailer;
                box_yaw[b] = yaw - self.trucks[at - 2].park_yaw;
                return Vec3::new(p.x, p.y, self.spots[at].z);
            }
            self.spots[at]
        });
        Pose { trolley_y, hoist, boxes, box_yaw, trucks }
    }
}

/// Both cranes' loops, half a loop apart.
pub fn rigs() -> Vec<Rig> {
    let mut v: Vec<Rig> = STS
        .iter()
        .enumerate()
        .map(|(i, &(bay, rows))| Rig::new(bay, rows, 0.0, [[0, 3], [1, 6]][i % 2], STS_LANES[i]))
        .collect();
    let half = v[0].period / 2.0;
    if let Some(r) = v.get_mut(1) {
        r.offset = half;
    }
    v
}

// ---------------------------------------------------------------------------------------------- the moving parts

/// The trolley on top of the boom's girders, its machinery and its cab hung beside the east girder. Origin: the
/// middle of the girders' top under it.
fn trolley_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    let blue = Paint::StsBlue;
    m.cuboid(blue, Vec3::new(-4.8, -2.2, 0.15), Vec3::new(4.8, 2.2, 1.2));
    for x in [-4.0, 4.0] {
        for y in [-1.5, 1.5] {
            m.prism(Paint::Steel, Vec3::new(x - 0.35, y, 0.2), Vec3::new(x + 0.35, y, 0.2), 0.2, 8);
        }
    }
    m.cuboid(Paint::CabWhite, Vec3::new(-2.2, -1.7, 1.2), Vec3::new(2.2, 1.7, 2.5));
    m.cuboid(Paint::SteelDark, Vec3::new(-2.3, -1.8, 2.5), Vec3::new(2.3, 1.8, 2.65));
    m.cuboid(Paint::Lamp, Vec3::new(-0.2, -0.2, 2.65), Vec3::new(0.2, 0.2, 2.95));
    // the cab: out beside the east girder, level with the boom (clear of the portal beams below it)
    m.cuboid(Paint::Steel, Vec3::new(4.6, -0.4, -0.9), Vec3::new(5.0, 0.4, 0.3));
    m.cuboid(Paint::CabWhite, Vec3::new(4.9, -1.4, -3.3), Vec3::new(7.0, 1.4, -0.8));
    m.cuboid(Paint::Glass, Vec3::new(5.1, -1.46, -2.7), Vec3::new(6.8, 1.46, -1.5));
    m.cuboid(Paint::Glass, Vec3::new(5.1, -1.2, -3.36), Vec3::new(6.8, 1.2, -3.3));
    m
}

/// The four hoist ropes, one metre long downward from the origin: scaled to length.
fn ropes_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    for (x, y) in [(-2.5, -1.0), (2.5, -1.0), (-2.5, 1.0), (2.5, 1.0)] {
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.05, y - 0.05, -1.0), Vec3::new(x + 0.05, y + 0.05, 0.0));
    }
    m
}

/// The rope ends' height above the spreader's underside.
const HEADBLOCK: f32 = 1.1;

/// The spreader: its frame and the headblock the ropes hang it from. Origin: its underside's middle.
fn spreader_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    m.cuboid(Paint::CraneYellow, Vec3::new(-BOX_LEN / 2.0 - 0.05, -1.3, 0.0), Vec3::new(BOX_LEN / 2.0 + 0.05, 1.3, 0.6));
    for x in [-BOX_LEN / 2.0, BOX_LEN / 2.0 - 0.5] {
        m.cuboid(Paint::Hazard, Vec3::new(x, -1.32, 0.1), Vec3::new(x + 0.5, 1.32, 0.5));
    }
    m.cuboid(Paint::SteelDark, Vec3::new(-1.6, -1.0, 0.6), Vec3::new(1.6, 1.0, HEADBLOCK));
    m
}

/// A box hung or stood by its top's middle.
fn box_mesh(colour: u8) -> ArtMesh {
    let mut m = ArtMesh::default();
    let l = Local::of(
        Vec3::new(-BOX_LEN / 2.0, -BOX_WID / 2.0, -dims::BOX_H),
        Vec3::new(BOX_LEN / 2.0, BOX_WID / 2.0, 0.0),
        Some(true),
    );
    container(&mut m, &l, dims::BOX_H, colour, Detail::Near);
    m
}

/// A part's art, about its origin.
pub fn part_mesh(rig: &Rig, part: Part) -> ArtMesh {
    match part {
        Part::Trolley => trolley_mesh(),
        Part::Ropes => ropes_mesh(),
        Part::Spreader => spreader_mesh(),
        Part::Box(b) => box_mesh(rig.colours[b]),
        Part::Tractor(k) => traffic::tractor_mesh(rig.trucks[k].colour),
        Part::Trailer(_) => traffic::trailer_mesh(None),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Trolley,
    Ropes,
    Spreader,
    Box(usize),
    Tractor(usize),
    Trailer(usize),
}

impl Part {
    pub const ALL: [Part; 9] = [
        Part::Trolley,
        Part::Ropes,
        Part::Spreader,
        Part::Box(0),
        Part::Box(1),
        Part::Tractor(0),
        Part::Tractor(1),
        Part::Trailer(0),
        Part::Trailer(1),
    ];
}

/// A moving part of crane `rig`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CranePart {
    pub rig: usize,
    pub part: Part,
}

#[derive(Resource, Debug, Clone)]
pub struct CraneRigs(pub Vec<Rig>);

/// The parts' places for a pose (Bevy frame): translation and the ropes' length.
pub fn place(rig: &Rig, pose: &Pose, part: Part) -> Transform {
    let top = STS_BOOM.1;
    match part {
        Part::Trolley => Transform::from_translation(to_bevy(Vec3::new(rig.cx, pose.trolley_y, top))),
        Part::Ropes => {
            let len = (top - (pose.hoist + HEADBLOCK)).max(0.1);
            Transform::from_translation(to_bevy(Vec3::new(rig.cx, pose.trolley_y, top)))
                .with_scale(Vec3::new(1.0, len, 1.0))
        }
        Part::Spreader => Transform::from_translation(to_bevy(Vec3::new(rig.cx, pose.trolley_y, pose.hoist))),
        Part::Box(b) => Transform::from_translation(to_bevy(pose.boxes[b])).with_rotation(Quat::from_rotation_y(pose.box_yaw[b])),
        Part::Tractor(k) => placed(pose.trucks[k].tractor.0, pose.trucks[k].tractor.1, 0.0),
        Part::Trailer(k) => placed(pose.trucks[k].trailer.0, pose.trucks[k].trailer.1, 0.0),
    }
}

/// Spawns both cranes' moving parts under `root`, each part one entity with a mesh per paint under it.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    cel: CelUniform,
    root: Entity,
) {
    let rigs = rigs();
    for (i, rig) in rigs.iter().enumerate() {
        let pose = rig.pose(0.0);
        for part in Part::ALL {
            let art = part_mesh(rig, part);
            let parent = commands
                .spawn((
                    Name::new(format!("Quay crane {i}: {part:?}")),
                    CranePart { rig: i, part },
                    place(rig, &pose, part),
                    Visibility::default(),
                    ChildOf(root),
                ))
                .id();
            for (paint, mesh) in art.into_meshes() {
                let m = mats.entry(paint).or_insert_with(|| materials.add(prop_material(paint, cel))).clone();
                commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), NotShadowCaster, ChildOf(parent)));
            }
        }
    }
    commands.insert_resource(CraneRigs(rigs));
    spawn_yard(commands, meshes, materials, mats, cel, root);
    traffic::spawn_road(commands, meshes, materials, mats, cel, root);
}

// ---------------------------------------------------------------------------------------------- the yard crane

/// A moving part of the yard crane: an index into `crane::pieces` (legs, beams, trolley, cab, spreader, boxes), or
/// [`YARD_ROPES`].
/// Its meshes are built where the part stands at the start of the loop; its transform moves them from there.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct YardPart(pub usize);

pub const YARD_ROPES: usize = crane::PIECES;

/// The yard crane's ropes, one metre long downward from the trolley's underside over the spreader: scaled to length.
fn yard_ropes_mesh() -> ArtMesh {
    let mut m = ArtMesh::default();
    for (x, y) in [(-2.0, -0.5), (2.0, -0.5), (-2.0, 0.5), (2.0, 0.5)] {
        m.cuboid(Paint::SteelDark, Vec3::new(x - 0.035, y - 0.035, -1.0), Vec3::new(x + 0.035, y + 0.035, 0.0));
    }
    m
}

/// A yard crane part's art: the kit's model of its piece where it stands at the start of the loop.
pub fn yard_part_mesh(part: usize) -> ArtMesh {
    if part == YARD_ROPES {
        return yard_ropes_mesh();
    }
    let mut m = ArtMesh::default();
    if let Some(&(role, lo, hi)) = crane::pieces(&crane::pose(0.0)).get(part) {
        let look = crane::look(part, role);
        let (a, b) = (to_bevy(lo), to_bevy(hi));
        super::kit::piece(&mut m, &Piece { role, look, min: a.min(b), max: a.max(b), ramp: None });
    }
    m
}

/// Where a yard crane part goes for pose `p` (Bevy frame): moved from its place at the start of the loop, or (the
/// ropes) hung from the trolley down to the spreader's headblock.
pub fn yard_place(part: usize, p: &crane::Pose) -> Transform {
    if part == YARD_ROPES {
        let top = dims::CRANE_TOP.0;
        let len = (top - (p.hoist + crane::HEADBLOCK)).max(0.05);
        return Transform::from_translation(to_bevy(Vec3::new(p.gantry_x, p.trolley_y, top)))
            .with_scale(Vec3::new(1.0, len, 1.0));
    }
    let (now, rest) = (crane::pieces(p), crane::pieces(&crane::pose(0.0)));
    match (now.get(part), rest.get(part)) {
        (Some(n), Some(r)) => Transform::from_translation(to_bevy(n.1 - r.1)),
        _ => Transform::default(),
    }
}

/// The yard crane's parts: trolley, cab, spreader, box and ropes.
pub fn yard_parts() -> impl Iterator<Item = usize> {
    0..=YARD_ROPES
}

/// Spawns the yard crane's moving parts under `root`.
fn spawn_yard(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    cel: CelUniform,
    root: Entity,
) {
    let rest = crane::pose(0.0);
    for part in yard_parts() {
        let parent = commands
            .spawn((
                Name::new(format!("Yard crane part {part}")),
                YardPart(part),
                yard_place(part, &rest),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        for (paint, mesh) in yard_part_mesh(part).into_meshes() {
            let m = mats.entry(paint).or_insert_with(|| materials.add(prop_material(paint, cel))).clone();
            let mut e = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), ChildOf(parent)));
            if paint.emissive() != LinearRgba::BLACK || matches!(paint, Paint::Glass) {
                e.insert(NotShadowCaster);
            }
        }
    }
}

/// Moves the yard crane to where the match's tick has it (and its collision): the current tick plus the time
/// since it, at the simulation's rate.
pub fn animate_yard_crane(
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    movers: Option<Res<super::YardMovers>>,
    mut parts: Query<(&YardPart, &mut Transform)>,
) {
    let Some(timeline) = timeline else { return };
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    // On the raid's ticks, as its collision; a mission's runs drive it (`YardMovers`).
    let movers = movers.as_deref().cloned().unwrap_or_default();
    let pose = crane::pose_with_runs(&movers.runs, movers.raid_tick(timeline.tick().0), fixed.overstep_fraction(), hz);
    for (p, mut tf) in &mut parts {
        let want = yard_place(p.0, &pose);
        if *tf != want {
            *tf = want;
        }
    }
}

/// Moves every crane part to where its loop has it now.
pub fn animate_cranes(time: Res<Time>, rigs: Option<Res<CraneRigs>>, mut parts: Query<(&CranePart, &mut Transform)>) {
    let Some(rigs) = rigs else { return };
    let t = time.elapsed_secs();
    let poses: Vec<Pose> = rigs.0.iter().map(|r| r.pose(t)).collect();
    for (p, mut tf) in &mut parts {
        let (Some(rig), Some(pose)) = (rigs.0.get(p.rig), poses.get(p.rig)) else { continue };
        let want = place(rig, pose, p.part);
        if *tf != want {
            *tf = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::maps::harbour_yard::Role;

    #[test]
    fn the_loop_comes_back_to_where_it_started() {
        for rig in rigs() {
            let a = rig.pose(0.0);
            let b = rig.pose(rig.period - 1e-3);
            assert!((a.trolley_y - b.trolley_y).abs() < 0.05 && (a.hoist - b.hoist).abs() < 0.05, "{a:?} {b:?}");
            for k in 0..2 {
                assert!(a.boxes[k].distance(b.boxes[k]) < 0.05, "box {k}: {a:?} {b:?}");
            }
            assert!(rig.period > 60.0 && rig.period < 400.0, "{}", rig.period);
        }
    }

    #[test]
    fn nothing_jumps_and_the_boxes_ride_the_spreader() {
        for rig in rigs() {
            let dt = 0.05;
            let mut prev = rig.pose(0.0);
            let mut t = dt;
            while t < rig.period * 1.2 {
                let p = rig.pose(t);
                assert!((p.trolley_y - prev.trolley_y).abs() < 1.0 && (p.hoist - prev.hoist).abs() < 1.0, "t {t}");
                for k in 0..2 {
                    assert!(p.boxes[k].distance(prev.boxes[k]) < 1.0, "box {k} jumps at {t}: {prev:?} -> {p:?}");
                    // a box is in the ship, on a truck, or hanging under the spreader
                    let in_ship = rig.spots[..2].iter().any(|s| s.distance(p.boxes[k]) < 1e-3);
                    let on_truck = p.trucks.iter().any(|t| {
                        let at = t.trailer.0;
                        at.distance(p.boxes[k].truncate()) < 1e-3 && (p.boxes[k].z - traffic::DECK - dims::BOX_H).abs() < 1e-3
                    });
                    let hung = (p.boxes[k] - Vec3::new(rig.cx, p.trolley_y, p.hoist)).length() < 1e-3;
                    assert!(in_ship || on_truck || hung, "box {k} floats at {t}: {:?}", p.boxes[k]);
                    // a truck waits under the crane whenever the spreader is down over its lane
                    for (i, spot) in rig.spots[2..].iter().enumerate() {
                        if (p.trolley_y - spot.y).abs() < 1e-3 && p.hoist < HOIST_HIGH - 1.0 {
                            assert_eq!(p.trucks[i].trailer.0, rig.trucks[i].park, "truck {i} is away while the crane works its lane at {t}");
                        }
                    }
                }
                assert!(p.boxes[0].distance(p.boxes[1]) > 2.0, "the boxes meet at {t}");
                // the spreader never goes below the box it lands on or the ground
                assert!(p.hoist >= dims::BOX_H - 1e-3 && p.hoist <= HOIST_HIGH + 1e-3);
                prev = p;
                t += dt;
            }
        }
    }

    #[test]
    fn the_yard_crane_is_drawn_where_it_collides() {
        let period = crane::period();
        for k in 0..40 {
            let t = period * k as f32 / 40.0;
            let p = crane::pose(t);
            for (i, (role, lo, hi)) in crane::pieces(&p).into_iter().enumerate() {
                let tf = yard_place(i, &p);
                let mut m = yard_part_mesh(i);
                for part in m.parts.values_mut() {
                    for v in &mut part.positions {
                        *v = tf.transform_point(Vec3::from_array(*v)).to_array();
                    }
                }
                let (a, b) = m.bounds().expect("every part draws something");
                // trim may stand out (the trolley's end trucks over the beams, the spreader's headblock and arms)
                let slack = match role {
                    // the bogies run along the rails past the leg; the beams' hand rails stand on them
                    Role::CraneLeg => 3.5,
                    Role::CraneBeam => 1.3,
                    Role::CraneTrolley => 1.0,
                    Role::Spreader => 0.45,
                    // the beacon under the cab
                    Role::CraneCab => 0.25,
                    _ => 0.12,
                };
                assert!(
                    a.cmpge(lo - Vec3::splat(slack)).all() && b.cmple(hi + Vec3::splat(slack)).all(),
                    "{role:?} at {t}: drawn {a}..{b}, collides {lo}..{hi}"
                );
                // and it fills its box: no invisible wall
                assert!(a.distance(lo) < slack + 0.3 || matches!(role, Role::Spreader | Role::CraneLeg), "{role:?} at {t}: {a} vs {lo}");
            }
        }
    }

    /// The trucks never run into each other, a crane's legs, the yard's stacks, the site or the water.
    #[test]
    fn the_trucks_keep_clear_of_everything() {
        use super::super::surroundings::{STS_LEGS, yard_stacks};
        let rigs = rigs();
        let stacks = yard_stacks();
        // a truck's footprint as discs along its trailer (tail to front) and its tractor (fifth wheel to bumper)
        let discs = |t: TruckPose| {
            let along = |(p, yaw): (Vec2, f32), s: f32| p + Vec2::new(yaw.cos(), yaw.sin()) * s;
            [
                along(t.trailer, -5.6),
                along(t.trailer, -3.2),
                along(t.trailer, -0.8),
                along(t.trailer, 1.6),
                along(t.trailer, 4.0),
                along(t.trailer, 5.4),
                along(t.tractor, 1.6),
                along(t.tractor, 3.8),
            ]
        };
        let r = 1.3;
        let mut bogies: Vec<(Vec2, Vec2)> = Vec::new();
        for rig in &rigs {
            for dx in [-9.0, 9.0] {
                for y in [STS_LEGS.0, STS_LEGS.1] {
                    bogies.push((Vec2::new(rig.cx + dx - 2.6, y - 0.6), Vec2::new(rig.cx + dx + 2.6, y + 0.6)));
                }
            }
        }
        let inside = |q: Vec2, (a, b): (Vec2, Vec2)| q.x > a.x - r && q.x < b.x + r && q.y > a.y - r && q.y < b.y + r;
        let period = rigs[0].period;
        let mut t = 0.0;
        let mut moved = 0.0f32;
        while t < period * 2.0 {
            let mut all: Vec<[Vec2; 8]> = Vec::new();
            for rig in &rigs {
                let p = rig.pose(t);
                for truck in p.trucks {
                    let at = truck.trailer.0;
                    moved = moved.max(at.distance(rig.trucks[0].park).min(at.distance(rig.trucks[1].park)));
                    let ds = discs(truck);
                    for q in ds {
                        for b in &bogies {
                            assert!(!inside(q, *b), "a truck at {at} hits a crane's bogie at {t}");
                        }
                        for s in &stacks {
                            let fp = (Vec2::new(s.x0, s.y0), Vec2::new(s.x0 + BOX_WID, s.y0 + s.len));
                            assert!(!inside(q, fp), "a truck at {at} drives into a yard stack at {:?} at {t}", fp);
                        }
                        assert!(q.x > dims::SITE.2 + 1.0 && q.y < dims::QUAY_EDGE - 1.0 && q.y > 0.0, "a truck at {at} leaves the terminal at {t}");
                    }
                    all.push(ds);
                }
            }
            for i in 0..all.len() {
                for j in i + 1..all.len() {
                    let near = all[i].iter().flat_map(|a| all[j].iter().map(move |b| a.distance(*b))).fold(f32::MAX, f32::min);
                    assert!(near > 2.0 * r, "trucks {i} and {j} meet at {t}: {:?} / {:?}", all[i][0], all[j][0]);
                }
            }
            t += 0.2;
        }
        assert!(moved > 30.0, "the trucks drive off: {moved}");
    }

    #[test]
    fn the_cranes_work_inside_their_reach() {
        for rig in rigs() {
            for s in rig.spots {
                assert!(s.y > super::super::surroundings::TROLLEY_RUN.0 && s.y < super::super::surroundings::TROLLEY_RUN.1);
            }
            // a hung box clears the tallest stack the ship can carry (seven high)
            assert!(HOIST_HIGH - dims::BOX_H > DECK + 0.7 + 7.0 * dims::BOX_H);
        }
    }
}
