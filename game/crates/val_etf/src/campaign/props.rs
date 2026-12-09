//! The mission's props drawn, and Harbour Yard's crane following the mission.
//!
//! - **The props** (CAMPAIGN.md 7.1): the crane console and the beam pad, the map kit's mission props
//!   (`vetf_art::kit::mission`, KR-099 and KR-100: flat cel paint per part, chunky edges). The kit builds each on its
//!   collision boxes (`vetf_sim::campaign::props`), so the art and the collision cannot drift apart.
//! - **The yard crane and its trucks** (`vetf_art::harbour::YardMovers`): the match's raid clock and the mission's
//!   mover runs, so the crane runs the script the mission calls (and rests while its cycle is off) and the trucks stay
//!   away meanwhile; outside a mission the crane's loop on the raid clock, as its collision does.

use crate::AppState;
use crate::config::CurrentLevel;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_art::harbour::mesh::ArtMesh;
use vetf_art::harbour::{CelMaterial, HarbourArtData, Paint, YardMovers, material};
use vetf_art::kit::mission;
use vetf_net::*;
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
        if glows(paint) {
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

/// One prop: the kit's mission prop (`vetf_art::kit::mission`, built on the same collision boxes), stood at the
/// prop's place and turned to its facing (its yaw in quarter turns: 0 east, 90 north).
pub fn prop_art(a: &mut ArtMesh, p: &Prop) {
    let mesh = match p.prop {
        PropKind::Console => mission::console_mesh(),
        PropKind::BeamPad => mission::beam_pad_mesh(),
    };
    let yaw = ((p.yaw / 90.0).round() * 90.0).to_radians();
    let at = Vec3::new(p.at.0, p.at.1, p.at.2);
    vetf_art::kit::bake(&mesh, Mat4::from_translation(at) * Mat4::from_rotation_z(yaw), a);
}

/// A paint that gives light (a lamp, a lit screen): it casts no shadow.
pub(super) fn glows(paint: Paint) -> bool {
    matches!(paint, Paint::Lamp | Paint::SignTeal) || matches!(paint, Paint::Own(d) if d.glow > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::campaign::props::boxes;

    /// The props' art stays on their collision: every vertex within the boxes, give or take the trim's lip. And
    /// each fills its boxes: the art reaches every side of them (so a prop turned the wrong way is caught).
    #[test]
    fn the_props_are_drawn_on_their_collision() {
        let d = super::super::data();
        let m = d.mission("c1_night_shift").unwrap();
        for p in &m.props {
            let mut a = ArtMesh::default();
            prop_art(&mut a, p);
            assert!(a.triangles() > 300, "{} has art", p.id);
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
            let (alo, ahi) = a
                .parts
                .values()
                .flat_map(|part| &part.positions)
                .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), v| {
                    (lo.min(Vec3::from_array(*v)), hi.max(Vec3::from_array(*v)))
                });
            assert!(
                (alo - lo).abs().max_element() < 0.25 && (ahi - hi).abs().max_element() < 0.25,
                "{}: the art spans {alo}..{ahi}, its boxes {lo}..{hi}",
                p.id
            );
        }
    }
}
