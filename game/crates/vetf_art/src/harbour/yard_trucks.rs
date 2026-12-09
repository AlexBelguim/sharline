//! Harbour Yard's trucks in the lane under the yellow crane (DIRECTION_LOG 54): tractors, trailers and the boxes
//! the crane loads onto them and takes off them, posed from the match's tick like their collision
//! (`vetf_sim::maps::harbour_yard::trucks`), and the lane's markings. A box on a truck is the yard crane's own box
//! mesh for that stop (`cranes::yard_part_mesh`), so it looks the same on the truck as on the spreader.

use super::cranes;
use super::mesh::{ArtMesh, to_bevy};
use super::{CelMaterial, HarbourArtData, Paint, is_harbour, prop_material, traffic};
use crate::AppState;
use crate::config::CurrentLevel;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_sim::maps::harbour_yard::crane::{self, LANE_Y, SPOTS, STOPS};
use vetf_sim::maps::harbour_yard::trucks::{self, YardTrucks};
use vetf_sim::maps::truck_route::truck;

pub struct YardTrucksArt;

impl Plugin for YardTrucksArt {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn)
            .add_systems(Update, animate.run_if(in_state(AppState::InGame)));
    }
}

/// A part of a yard truck: trip `trip`'s trailer, tractor or box.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum YardTruckPart {
    Trailer(usize),
    Tractor(usize),
    Box(usize),
}

/// The yard crane's box mesh for `stop`, about the middle of its bottom.
fn box_mesh(stop: usize) -> ArtMesh {
    let mut m = cranes::yard_part_mesh(crane::PIECES - 3 + stop);
    let rest = to_bevy(Vec3::new(STOPS[stop], SPOTS[stop][0], 0.0));
    for p in m.parts.values_mut() {
        for v in &mut p.positions {
            *v = (Vec3::from_array(*v) - rest).to_array();
        }
    }
    m
}

/// The lane's markings: its edges along the south corridor, dashed, in the crane's yellow.
pub fn lane_marks() -> ArtMesh {
    let mut m = ArtMesh::default();
    let (gx0, gx1) = trucks::trucks().data.gate_x;
    let corner = trucks::trucks().data.trucks.corner_m;
    for y in [LANE_Y - 1.35, LANE_Y + 1.35] {
        let mut x = gx0 + corner;
        while x + 1.5 < gx1 - corner {
            m.mark(Paint::LineYellow, x, y - 0.06, x + 1.5, y + 0.06, 0.0);
            x += 3.0;
        }
    }
    m
}

/// Where each part goes at loop time `t`, and whether it shows.
pub fn place(tr: &YardTrucks, t: f32, part: YardTruckPart) -> (Transform, bool) {
    let poses = tr.poses(t);
    let hidden = (Transform::default(), false);
    match part {
        YardTruckPart::Trailer(i) => match poses[i] {
            Some((p, _)) => (traffic::placed(p.trailer.0, p.trailer.1, 0.0), true),
            None => hidden,
        },
        YardTruckPart::Tractor(i) => match poses[i] {
            Some((p, _)) => (traffic::placed(p.tractor.0, p.tractor.1, 0.0), true),
            None => hidden,
        },
        YardTruckPart::Box(i) => match poses[i] {
            Some((p, true)) => (traffic::placed(p.trailer.0, p.trailer.1, truck::DECK), true),
            _ => hidden,
        },
    }
}

fn spawn(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
) {
    if !is_harbour(&level.name) {
        return;
    }
    let cel = HarbourArtData::load().cel.uniform();
    let tr = trucks::trucks();
    let root = commands
        .spawn((
            Name::new("Harbour Yard trucks"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let mut add = |commands: &mut Commands, art: ArtMesh, parent: Entity, shadows: bool| {
        for (paint, mesh) in art.into_meshes() {
            let m = mats.entry(paint).or_insert_with(|| materials.add(prop_material(paint, cel))).clone();
            let mut e = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), ChildOf(parent)));
            if !shadows || paint.emissive() != LinearRgba::BLACK || matches!(paint, Paint::Glass | Paint::GlassClear) {
                e.insert(NotShadowCaster);
            }
        }
    };
    add(&mut commands, lane_marks(), root, false);
    for (i, trip) in tr.trips.iter().enumerate() {
        for (part, art) in [
            (YardTruckPart::Trailer(i), traffic::trailer_mesh(None)),
            (YardTruckPart::Tractor(i), traffic::tractor_mesh(trip.colour)),
            (YardTruckPart::Box(i), box_mesh(trip.job.stop)),
        ] {
            let (tf, shown) = place(tr, 0.0, part);
            let vis = if shown { Visibility::Inherited } else { Visibility::Hidden };
            let parent = commands.spawn((Name::new(format!("{part:?}")), part, tf, vis, ChildOf(root))).id();
            add(&mut commands, art, parent, true);
        }
    }
}

/// Moves the trucks to where the match's tick has them (and their collision): the current tick plus the time since
/// it, at the simulation's rate.
pub fn animate(
    level: Option<Res<CurrentLevel>>,
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    movers: Option<Res<super::YardMovers>>,
    mut q: Query<(&YardTruckPart, &mut Transform, &mut Visibility)>,
) {
    let (Some(level), Some(timeline)) = (level, timeline) else { return };
    if !is_harbour(&level.name) {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    // On the raid's ticks, as their collision; away while a mission has the crane (`YardMovers`).
    let movers = movers.as_deref().cloned().unwrap_or_default();
    let run = crane::trucks_run(&movers.runs);
    let t = crane::secs(movers.raid_tick(timeline.tick().0), fixed.overstep_fraction(), hz);
    let tr = trucks::trucks();
    for (part, mut tf, mut vis) in &mut q {
        let (want, shown) = place(tr, t, *part);
        let shown = shown && run;
        if *tf != want {
            *tf = want;
        }
        let v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::mesh::to_design;

    /// Every truck part shows where its collision is: a trailer and a tractor while its trip is on the map, a box
    /// exactly while the truck has it, at the box brush's place.
    #[test]
    fn the_trucks_follow_their_collision() {
        let tr = trucks::trucks();
        for k in 0..96 {
            let t = tr.period * k as f32 / 96.0;
            let pieces = tr.pieces(t);
            for i in 0..tr.trips.len() {
                let (tf, shown) = place(tr, t, YardTruckPart::Box(i));
                let shape = pieces[i * trucks::PIECES_PER + 2].0;
                assert_eq!(shown, shape.mid().is_some(), "trip {i} box at {t}");
                if let Some(mid) = shape.mid() {
                    let at = to_design(tf.translation);
                    assert!(
                        (at.x - mid.x).abs() < 1e-3 && (at.y - mid.y).abs() < 1e-3,
                        "trip {i} at {t}: {at} vs {mid}"
                    );
                }
                let (_, trailer) = place(tr, t, YardTruckPart::Trailer(i));
                assert_eq!(trailer, pieces[i * trucks::PIECES_PER].0.mid().is_some(), "trip {i} trailer at {t}");
            }
        }
    }

    #[test]
    fn a_box_on_a_truck_is_the_crane_box_about_its_bottom() {
        for stop in 0..3 {
            let m = box_mesh(stop);
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for p in m.parts.values() {
                for v in &p.positions {
                    lo = lo.min(Vec3::from_array(*v));
                    hi = hi.max(Vec3::from_array(*v));
                }
            }
            assert!(lo.y.abs() < 0.05 && (hi.x + lo.x).abs() < 0.1 && (hi.z + lo.z).abs() < 0.1, "{stop}: {lo} {hi}");
        }
    }
}
