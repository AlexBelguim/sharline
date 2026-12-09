//! The mission's props drawn, and Harbour Yard's crane following the mission.
//!
//! - **The props** (CAMPAIGN.md 7.1): the crane console and the beam pad, in the harbour's ink-and-cel kit
//!   (`vetf_art::harbour`: flat cel paint per part, chunky edges). Each is drawn on its collision boxes
//!   (`vetf_sim::campaign::props`), so the art and the collision cannot drift apart, with the small parts that make
//!   it read: the console's screen, key strip and yellow trim; the pad's hazard ring, emitter post and lamp. Stand-ins
//!   in the kit's style for the art session to replace with modelled ones (noted in the playtest notes).
//! - **The yard crane and its trucks** (`vetf_art::harbour::YardMovers`): the match's raid clock and the mission's
//!   mover runs, so the crane runs the script the mission calls (and rests while its cycle is off) and the trucks stay
//!   away meanwhile; outside a mission the crane's loop on the raid clock, as its collision does.

use crate::AppState;
use crate::config::CurrentLevel;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_art::harbour::mesh::{ArtMesh, design_box};
use vetf_art::harbour::{CelMaterial, HarbourArtData, Paint, YardMovers, material};
use vetf_net::*;
use vetf_sim::campaign::props::{CONSOLE, CONSOLE_SCREEN, PAD_H, PAD_POST, PAD_R, boxes};
use vetf_sim::campaign::{MissionFile, Prop, PropKind};

pub(super) fn build(app: &mut App) {
    app.add_systems(Update, (follow_yard, sync_props).run_if(in_state(AppState::InGame)));
}

/// The drawn props of one mission (despawned when the mission goes).
#[derive(Component)]
struct PropArt(String);

/// The yard crane and trucks follow the raid clock and the mission's movers.
fn follow_yard(clocks: Query<&MatchClock>, states: Query<&CampaignState>, yard: Option<ResMut<YardMovers>>) {
    let Some(mut yard) = yard else { return };
    let want = YardMovers {
        start_tick: clocks.iter().next().map_or(0, |c| c.0.start_tick),
        runs: states.iter().next().map(|s| s.run.movers.clone()).unwrap_or_default(),
    };
    if *yard != want {
        *yard = want;
    }
}

/// The props of the mission being played, drawn once it starts (and gone with it).
fn sync_props(
    level: Option<Res<CurrentLevel>>,
    states: Query<&CampaignState>,
    drawn: Query<(Entity, &PropArt)>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Option<ResMut<Assets<CelMaterial>>>,
    mut commands: Commands,
) {
    let want = states
        .iter()
        .next()
        .map(|s| s.run.mission.clone())
        .filter(|id| !id.is_empty())
        .and_then(|id| super::data().mission(&id).map(|m| (id, m)))
        .filter(|(_, m)| level.as_ref().is_some_and(|l| l.name.to_ascii_lowercase() == m.map));
    for (e, p) in &drawn {
        if want.as_ref().is_none_or(|(id, _)| *id != p.0) {
            commands.entity(e).despawn();
        }
    }
    let Some((id, m)) = want else { return };
    if drawn.iter().any(|(_, p)| p.0 == id) {
        return;
    }
    let Some(mut materials) = materials else { return };
    let cel = HarbourArtData::load().cel.uniform();
    let root = commands
        .spawn((
            Name::new(format!("Campaign props {id}")),
            PropArt(id),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    for (paint, mesh) in art(m).into_meshes() {
        let mat = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
        let mut e = commands.spawn((
            Name::new(format!("Campaign prop {paint:?}")),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(mat),
            Transform::default(),
            ChildOf(root),
        ));
        if matches!(paint, Paint::Lamp | Paint::SignTeal) {
            e.insert(NotShadowCaster);
        }
    }
}

/// Every prop of the mission, in the design frame.
pub fn art(m: &MissionFile) -> ArtMesh {
    let mut a = ArtMesh::default();
    for p in &m.props {
        prop_art(&mut a, p);
    }
    a
}

/// One prop on its collision boxes.
pub fn prop_art(a: &mut ArtMesh, p: &Prop) {
    let b: Vec<(Vec3, Vec3)> = boxes(p).into_iter().map(|(lo, hi)| design_box(lo, hi)).collect();
    match p.prop {
        PropKind::Console => {
            let (desk, screen) = (b[0], b[1]);
            // the desk: dark steel with a yellow lip round the top and a kick plate
            a.cuboid(Paint::SteelDark, desk.0, desk.1 - Vec3::Z * 0.06);
            a.cuboid(Paint::CraneYellow, Vec3::new(desk.0.x, desk.0.y, desk.1.z - 0.06), desk.1);
            a.cuboid(
                Paint::Rubber,
                desk.0 - Vec3::new(0.02, 0.02, 0.0),
                Vec3::new(desk.1.x + 0.02, desk.1.y + 0.02, 0.12),
            );
            // the screen block, its face lit teal toward the front (away from the block's back edge)
            a.cuboid(Paint::Steel, screen.0, screen.1);
            let front = facing_design(p.yaw);
            let (c, h) = ((screen.0 + screen.1) / 2.0, (screen.1 - screen.0) / 2.0);
            let face_c = c + front * (front.abs().dot(h) + 0.01);
            let inset = Vec3::new(
                if front.x == 0.0 { h.x - 0.08 } else { 0.005 },
                if front.y == 0.0 { h.y - 0.08 } else { 0.005 },
                h.z - 0.09,
            );
            a.cuboid(Paint::SignTeal, face_c - inset, face_c + inset);
            // the key strip on the desk in front of the screen
            let strip_c = Vec3::new(c.x, c.y, desk.1.z + 0.02) + front * (CONSOLE.1 * 0.18);
            let across = Vec3::new(front.y.abs(), front.x.abs(), 0.0);
            let half = across * (CONSOLE.0 * 0.35) + front.abs() * 0.07 + Vec3::Z * 0.02;
            a.cuboid(Paint::Hazard, strip_c - half, strip_c + half);
            let _ = CONSOLE_SCREEN;
        }
        PropKind::BeamPad => {
            let (slab, post) = (b[0], b[1]);
            let c = (slab.0 + slab.1) / 2.0;
            let top = slab.1.z;
            // the round pad on its square step: a concrete step, a steel disc, a hazard ring and the lit core
            a.cuboid(Paint::Concrete, slab.0, Vec3::new(slab.1.x, slab.1.y, top - 0.04));
            a.prism(Paint::Steel, Vec3::new(c.x, c.y, top - 0.05), Vec3::new(c.x, c.y, top), PAD_R * 0.96, 24);
            for k in 0..12 {
                let ang = k as f32 / 12.0 * std::f32::consts::TAU;
                let d = Vec3::new(ang.cos(), ang.sin(), 0.0);
                let paint = if k % 2 == 0 { Paint::Hazard } else { Paint::SteelDark };
                a.bar(
                    paint,
                    Vec3::new(c.x, c.y, top + 0.01) + d * (PAD_R * 0.8),
                    Vec3::new(c.x, c.y, top + 0.01) + d * (PAD_R * 0.93),
                    0.5,
                );
            }
            a.prism(Paint::Lamp, Vec3::new(c.x, c.y, top), Vec3::new(c.x, c.y, top + 0.02), PAD_R * 0.45, 20);
            // the emitter post: steel, a yellow band, an arm over the pad, the lamp head
            a.cuboid(Paint::Steel, post.0, post.1);
            let pc = (post.0 + post.1) / 2.0;
            a.cuboid(
                Paint::CraneYellow,
                Vec3::new(post.0.x - 0.02, post.0.y - 0.02, 1.1),
                Vec3::new(post.1.x + 0.02, post.1.y + 0.02, 1.4),
            );
            let head = Vec3::new(pc.x, pc.y, post.1.z);
            let toward = (Vec3::new(c.x, c.y, 0.0) - Vec3::new(pc.x, pc.y, 0.0)).normalize_or_zero();
            let reach = PAD_POST.2 * 0.6;
            a.bar(Paint::SteelDark, head - Vec3::Z * 0.15, head - Vec3::Z * 0.15 + toward * reach, 0.18);
            let lamp = head - Vec3::Z * 0.3 + toward * reach;
            a.cuboid(Paint::Lamp, lamp - Vec3::new(0.16, 0.16, 0.08), lamp + Vec3::new(0.16, 0.16, 0.08));
            let _ = PAD_H;
        }
    }
}

/// A prop's facing in the design frame (its yaw in quarter turns: 0 east, 90 north).
fn facing_design(yaw: f32) -> Vec3 {
    let a = ((yaw / 90.0).round() * 90.0).to_radians();
    Vec3::new(a.cos().round(), a.sin().round(), 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The props' art stays on their collision: every vertex within the boxes, give or take the trim's lip.
    #[test]
    fn the_props_are_drawn_on_their_collision() {
        let d = super::super::data();
        let m = d.mission("c1_night_shift").unwrap();
        for p in &m.props {
            let mut a = ArtMesh::default();
            prop_art(&mut a, p);
            assert!(a.triangles() > 12, "{} has art", p.id);
            // the mesh is in the Bevy frame, as the boxes are
            let bx = boxes(p);
            let (lo, hi) = bx
                .iter()
                .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), b| (lo.min(b.0), hi.max(b.1)));
            for part in a.parts.values() {
                for v in &part.positions {
                    let v = Vec3::from_array(*v);
                    assert!(
                        v.cmpge(lo - Vec3::splat(0.25)).all() && v.cmple(hi + Vec3::splat(0.25)).all(),
                        "{}: {v} outside {lo}..{hi}",
                        p.id
                    );
                }
            }
        }
        assert_eq!(facing_design(-90.0), Vec3::new(0.0, -1.0, 0.0));
    }
}
