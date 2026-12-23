//! The mission's props drawn, and Harbour Yard's crane following the mission.
//!
//! - **The props** (CAMPAIGN.md 7.1): the kit console and the House spindle.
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
use vetf_sim::campaign::{Prop, PropKind};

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
    server: Res<AssetServer>,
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
    let mut consoles = ArtMesh::default();
    for p in &m.props {
        match p.prop {
            PropKind::Console | PropKind::TallyBoard => prop_art(&mut consoles, p),
            PropKind::BeamPad => {
                let yaw = ((p.yaw / 90.).round() * 90.).to_radians();
                let base = Mat4::from_translation(Vec3::new(p.at.0, p.at.1, p.at.2)) * Mat4::from_rotation_z(yaw);
                commands
                    .spawn((uplink(&server, base, p.at.0.to_bits().rotate_left(7) ^ p.at.1.to_bits()), ChildOf(root)));
            }
        }
    }
    for (paint, mesh) in consoles.into_meshes() {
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

/// Yaw the impact with the receiver. Only the porcelain tilts and sinks.
/// The exported shell faces -Y, so its local X is the hinge axis after the quarter turn.
fn impact_pose(base: Mat4, seed: u32) -> (Transform, Transform) {
    let h = seed.wrapping_mul(0x9e3779b9).rotate_left(11);
    let offset = |n: u32| ((h >> n) & 255) as f32 / 255.0 - 0.5;
    let m = base
        * Mat4::from_translation(Vec3::X * (1.20 - vetf_sim::campaign::props::LOCK_X))
        * Mat4::from_rotation_z(offset(0) * 0.17 + std::f32::consts::FRAC_PI_2);
    let shell =
        Transform::from_xyz(0., -0.032 * offset(16), 0.).with_rotation(Quat::from_rotation_x(offset(8) * 0.095));
    (Transform::from_matrix(vetf_art::kit::design_to_bevy_transform(m)), shell)
}

/// Both the raid kit and the campaign supply the extraction centre in design axes.
pub(crate) fn uplink(server: &AssetServer, base: Mat4, seed: u32) -> impl Bundle {
    let (ground, shell) = impact_pose(base, seed);
    let scene = |i| WorldAssetRoot(server.load(GltfAssetLabel::Scene(i).from_asset("models/house/uplink.glb")));
    (
        Name::new("Lisle return spindle"),
        ground,
        Visibility::Inherited,
        // Filtered from six faces at Berth 1. Share the maps between receivers,
        // fade to the level light outside the shell, keep the horizon world-aligned.
        children![
            (Name::new("Lisle porcelain"), scene(0), shell),
            (Name::new("Lisle impact"), scene(1), Transform::default()),
            (
                Name::new("Lisle quay reflections"),
                LightProbe { falloff: Vec3::splat(0.27) },
                EnvironmentMapLight {
                    diffuse_map: server.load("models/house/quay_diffuse.ktx2"),
                    specular_map: server.load("models/house/quay_specular.ktx2"),
                    intensity: 1650.0,
                    ..default()
                },
                bevy::light::ParallaxCorrection::None,
                Transform::from_xyz(0., 1.58, -0.82).with_scale(Vec3::new(3.2, 5.1, 5.4)),
            )
        ],
    )
}

/// One prop: the kit's mission prop (`vetf_art::kit::mission`, built on the same collision boxes), stood at the
/// prop's place and turned to its facing (its yaw in quarter turns: 0 east, 90 north).
pub fn prop_art(a: &mut ArtMesh, p: &Prop) {
    let mesh = match p.prop {
        PropKind::Console => mission::console_mesh(),
        PropKind::TallyBoard => mission::tally_mesh(),
        PropKind::BeamPad => mission::receiver_mesh(p.at.0.to_bits().rotate_left(7) ^ p.at.1.to_bits()),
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

    #[test]
    fn impact_stays_on_the_deck_as_the_shell_tilts() {
        for i in 1..=4 {
            let id = format!("pad_x{i}");
            let seed = vetf_sim::kit::fnv(id.as_bytes(), 0) as u32;
            let base = Mat4::from_translation(Vec3::new(22., 58., -4.2)) * Mat4::from_rotation_z(1.37);
            let (ground, shell) = impact_pose(base, seed);
            assert!((ground.translation.y + 4.2).abs() < 1e-5);
            assert!((ground.rotation * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-5));
            let h = seed.wrapping_mul(0x9e3779b9).rotate_left(11);
            let offset = |n: u32| ((h >> n) & 255) as f32 / 255.0 - 0.5;
            let original = base
                * Mat4::from_translation(Vec3::new(1.20 - vetf_sim::campaign::props::LOCK_X, 0., -0.032 * offset(16)))
                * Mat4::from_rotation_z(offset(0) * 0.17)
                * Mat4::from_rotation_y(offset(8) * 0.095)
                * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
            let expected = vetf_art::kit::design_to_bevy_transform(original);
            assert!((ground.to_matrix() * shell.to_matrix()).abs_diff_eq(expected, 1e-5));
        }
    }

    /// The props' art stays on their collision: every vertex within the boxes, give or take the trim's lip. And
    /// each fills its boxes: the art reaches every side of them (so a prop turned the wrong way is caught).
    #[test]
    fn the_props_are_drawn_on_their_collision() {
        let d = super::super::data();
        let (c1, q3) = (d.mission("c1_night_shift").unwrap(), d.mission("q3_dead_weight").unwrap());
        assert!(q3.props.iter().any(|p| p.prop == PropKind::TallyBoard));
        for p in c1.props.iter().chain(&q3.props) {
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
