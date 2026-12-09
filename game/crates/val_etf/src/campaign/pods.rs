//! The campaign's drop pods and cameras, on every client (the host's own included) from the replicated
//! [`CampaignState`]: each squad frame's latest pod falls on the drop's fall (`campaign.ron` `drop.pod`, the battle
//! royale's [`PodFall`] made short) from its launch tick and stays where it landed. The camera ([`RoyaleCam`], which
//! `render::update_camera` takes): your pod's chase cam while you fall, a squad mate over the shoulder while your
//! frame is down or beamed up, your own eyes otherwise.
//!
//! The pod is the campaign's own (original): a squat octagonal can with a scorched heat shield, a crane-yellow band
//! and a hatch on its side. It is the map kit's `drop_pod` (`vetf_art::kit::mission`, KR-101), in the harbour's cel
//! paints, its hatch on its own hinge so it can swing. Pods are scenery: nothing collides.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::royale::{CamPose, RoyaleCam};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use vetf_art::harbour::mesh::ArtMesh;
use vetf_art::harbour::{CelMaterial, HarbourArtData, Paint, material};
use vetf_art::kit::mission;
use vetf_net::*;
use vetf_sim::input::view_dir;
use vetf_sim::kit::solids::mission_m::{POD_HATCH_SWING, POD_HINGE};
use vetf_sim::level::Team;
use vetf_sim::royale::landing::PodFall;

pub(super) fn build(app: &mut App) {
    app.add_systems(OnEnter(AppState::InGame), make_assets).add_systems(
        Update,
        (sync_pods, move_pods, camera.before(crate::render::UpdateCameraSet))
            .chain()
            .run_if(in_state(AppState::InGame)),
    );
}

/// The pod's meshes, one per paint: the shell and the hatch (in its hinge's frame), and the brake flame.
#[derive(Resource)]
struct PodAssets {
    body: Vec<PodPart>,
    hatch: Vec<PodPart>,
    flame: Handle<Mesh>,
    fire: Handle<StandardMaterial>,
}

type PodPart = (Handle<Mesh>, Handle<CelMaterial>, bool);

/// One pod: whose, where it lands, its launch tick.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct CampaignPod {
    player: u64,
    at: Vec3,
    start_tick: u32,
}

#[derive(Component)]
struct PodBurn;

#[derive(Component)]
struct PodHatch;

fn make_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cels: Option<ResMut<Assets<CelMaterial>>>,
) {
    let Some(mut cels) = cels else { return };
    let cel = HarbourArtData::load().cel.uniform();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let mut parts = |mesh: ArtMesh| -> Vec<PodPart> {
        mesh.into_meshes()
            .into_iter()
            .map(|(paint, mesh)| {
                let mat = mats.entry(paint).or_insert_with(|| cels.add(material(paint, cel))).clone();
                (meshes.add(mesh), mat, super::props::glows(paint))
            })
            .collect()
    };
    // The pod's frame here: the shield at the foot (y 0), the hatch on the front (-z). The kit's pod faces the
    // design frame's +x: a quarter turn about the up axis brings its hatch to the front.
    let mut body = ArtMesh::default();
    vetf_art::kit::bake(&mission::pod_body_mesh(), Mat4::from_rotation_z(FRAC_PI_2), &mut body);
    let (body, hatch) = (parts(body), parts(mission::pod_hatch_mesh()));
    commands.insert_resource(PodAssets {
        body,
        hatch,
        flame: meshes.add(Cone::new(0.8, 2.6)),
        fire: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.66, 0.3, 0.85),
            emissive: LinearRgba::rgb(7.0, 3.0, 0.8),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        }),
    });
}

/// The hatch's hinge in the pod's frame, and the hatch's turn on it when it stands `open` (0 shut, 1 open).
fn hinge() -> Vec3 {
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    turn * vetf_art::harbour::mesh::to_bevy(Vec3::new(POD_HINGE.0, POD_HINGE.1, POD_HINGE.2))
}

fn hatch_turn(open: f32) -> Quat {
    Quat::from_rotation_y(FRAC_PI_2 - POD_HATCH_SWING * open)
}

/// The drop's fall (the same on every machine).
pub fn fall() -> Option<PodFall> {
    PodFall::new(&super::data().campaign.drop.pod_spec())
}

/// Seconds since the launch at `start_tick`, at raid tick `now`.
pub fn since(now: u32, start_tick: u32, hz: f32) -> f32 {
    now.saturating_sub(start_tick) as f32 / hz.max(1.0)
}

/// This client's raid tick and tick rate.
fn raid_now(timeline: &LocalTimeline, clock: Option<&MatchClock>, time: &Time<Fixed>) -> (u32, f32) {
    let hz = (1.0 / time.timestep().as_secs_f32().max(1e-4)).round();
    (clock.map_or(0, |c| c.0.raid_tick(timeline.tick().0)), hz)
}

fn sync_pods(
    assets: Option<Res<PodAssets>>,
    states: Query<&CampaignState>,
    pods: Query<(Entity, &CampaignPod)>,
    mut commands: Commands,
) {
    let Some(a) = assets else { return };
    let want: Vec<CampaignPod> = states
        .iter()
        .next()
        .map(|s| {
            s.drops
                .iter()
                .map(|d| CampaignPod { player: d.player, at: Vec3::from_array(d.at), start_tick: d.start_tick })
                .collect()
        })
        .unwrap_or_default();
    for (e, p) in &pods {
        if !want.contains(p) {
            commands.entity(e).despawn();
        }
    }
    for p in want {
        if pods.iter().any(|(_, q)| *q == p) {
            continue;
        }
        let part = |c: &mut ChildSpawnerCommands, (mesh, mat, glows): &PodPart| {
            let mut e = c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::default()));
            if *glows {
                e.insert(NotShadowCaster);
            }
        };
        commands
            .spawn((
                Name::new(format!("Campaign pod {:x}", p.player)),
                p,
                Transform::from_translation(p.at + Vec3::Y * 2000.0),
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .with_children(|c| {
                for b in &a.body {
                    part(c, b);
                }
                c.spawn((
                    Transform::from_translation(hinge()).with_rotation(hatch_turn(0.0)),
                    Visibility::Inherited,
                    PodHatch,
                ))
                .with_children(|h| {
                    for b in &a.hatch {
                        part(h, b);
                    }
                });
                c.spawn((
                    Mesh3d(a.flame.clone()),
                    MeshMaterial3d(a.fire.clone()),
                    Transform::from_xyz(0.0, -1.3, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                    PodBurn,
                    NotShadowCaster,
                    Visibility::Hidden,
                ));
            });
    }
}

#[allow(clippy::type_complexity)]
fn move_pods(
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    clocks: Query<&MatchClock>,
    mut pods: Query<(&CampaignPod, &mut Transform, &Children), (Without<PodBurn>, Without<PodHatch>)>,
    mut burns: Query<(&mut Visibility, &mut Transform), (With<PodBurn>, Without<PodHatch>)>,
    mut hatches: Query<&mut Transform, (With<PodHatch>, Without<PodBurn>, Without<CampaignPod>)>,
) {
    let Some(fall) = fall() else { return };
    let step_out = super::data().campaign.drop.pod.step_out_s;
    let (now, hz) = raid_now(&timeline, clocks.iter().next(), &time);
    let heading = fall.heading();
    let back = Vec3::new(-heading.x, 0.0, -heading.z).normalize_or(Vec3::Z);
    let upright = Quat::from_rotation_arc(Vec3::NEG_Z, back);
    for (pod, mut tf, kids) in &mut pods {
        let t = since(now, pod.start_tick, hz);
        let down = t >= fall.fall_s();
        tf.translation = fall.position(pod.at, t);
        tf.rotation = if down { upright } else { Quat::from_rotation_arc(Vec3::NEG_Y, heading) };
        let burn: f32 = if fall.braking(t) {
            1.0
        } else if down {
            0.0
        } else {
            0.35
        };
        for k in kids.iter() {
            if let Ok((mut vis, mut ft)) = burns.get_mut(k) {
                vis.set_if_neq(if burn > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
                ft.scale = Vec3::new(burn.max(0.3), burn, burn.max(0.3));
            }
            if let Ok(mut ht) = hatches.get_mut(k) {
                let open = ((t - fall.fall_s() - step_out * 0.5) / 0.25).clamp(0.0, 1.0);
                ht.rotation = hatch_turn(open);
            }
        }
    }
}

/// Your pod's chase cam while it falls, a squad mate's shoulder while your frame is down or beamed up.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn camera(
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    matches: Query<(&MatchState, Option<&MatchClock>, Option<&CampaignState>)>,
    me: Query<(&PlayerId, &Vitals), With<Controlled>>,
    others: Query<(&PlayerId, &PlayerInfo, &PlayerMove, &PlayerLook, &Vitals), Without<Controlled>>,
    mut cam: ResMut<RoyaleCam>,
) {
    let Some((m, clock, state)) = matches.iter().next() else { return };
    if !m.mode.is_campaign() {
        return;
    }
    let want = (|| {
        let s = state?;
        if m.phase == MatchPhase::Lobby {
            return None;
        }
        let (id, v) = me.iter().next()?;
        let fov = 80.0;
        let (now, hz) = raid_now(&timeline, clock, &time);
        if let Some(d) = s.drop_of(id.0) {
            let fall = fall()?;
            let t = since(now, d.start_tick, hz);
            let total = fall.fall_s() + super::data().campaign.drop.pod.step_out_s;
            if v.health.dead && t < total + 0.5 {
                let (from, at) = crate::royale::view::pod_cam(
                    &fall,
                    super::data().campaign.drop.pod.step_out_m,
                    Vec3::from_array(d.at),
                    t,
                );
                return Some(CamPose {
                    transform: Transform::from_translation(from).looking_at(at, Vec3::Y),
                    fov_deg: fov,
                });
            }
        }
        if !v.health.dead {
            return None;
        }
        // Down or beamed up: over a squad mate's shoulder (the first living one).
        let (_, _, mv, l, _) = others
            .iter()
            .filter(|(o, i, _, _, ov)| o.0 != id.0 && i.team == Some(Team::A) && !ov.health.dead && !s.run.beamed(o.0))
            .min_by_key(|(o, ..)| o.0)?;
        let eye = mv.0.eye_pos();
        let dir = view_dir(l.yaw, l.pitch);
        let (_, right) = vetf_sim::input::yaw_basis(l.yaw);
        let want = eye - dir * 3.2 + Vec3::Y * 0.5 + right * 0.6;
        let at = match &level {
            Some(level) => crate::render::clear_view_eye(&level.world, eye, want, 0.18),
            None => want,
        };
        let rotation = Quat::from_euler(EulerRot::YXZ, l.yaw, l.pitch, 0.0);
        Some(CamPose { transform: Transform { translation: at, rotation, ..default() }, fov_deg: fov })
    })();
    if cam.0 != want {
        cam.0 = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_campaign_pod_falls_in_the_drop_time() {
        let f = fall().expect("campaign.ron's pod can fall");
        let d = &super::super::data().campaign.drop;
        assert!(
            (f.fall_s() + d.pod.step_out_s - d.fall_s).abs() < 0.05,
            "{} + {} vs {}",
            f.fall_s(),
            d.pod.step_out_s,
            d.fall_s
        );
        assert_eq!(since(130, 70, 60.0), 1.0);
        assert_eq!(since(10, 70, 60.0), 0.0, "before the launch");
    }

    /// The hatch hangs on the pod's front (-z) and swings outward from it.
    #[test]
    fn the_hatch_hangs_on_the_front_and_swings_out() {
        let h = hinge();
        assert!(h.z < -0.9 && h.y > 0.5, "the hinge is on the front face: {h}");
        // the door's free edge: along the hatch's own +y (design), which is -z here before the turn
        let edge = |open: f32| h + hatch_turn(open) * Vec3::new(0.0, 0.0, -0.62);
        assert!((edge(0.0).z - h.z).abs() < 1e-4 && (edge(0.0).x + h.x).abs() < 0.02, "shut: across the face");
        assert!(edge(1.0).z < h.z - 0.5, "open: out in front of the pod, {}", edge(1.0));
    }
}
