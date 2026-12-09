//! The campaign's drop pods and cameras, on every client (the host's own included) from the replicated
//! [`CampaignState`]: each squad frame's latest pod falls on the drop's fall (`campaign.ron` `drop.pod`, the battle
//! royale's [`PodFall`] made short) from its launch tick and stays where it landed. The camera ([`RoyaleCam`], which
//! `render::update_camera` takes): your pod's chase cam while you fall, a squad mate over the shoulder while your
//! frame is down or beamed up, your own eyes otherwise.
//!
//! The pod is the campaign's own (original): a squat octagonal can with a dark heat shield, a crane-yellow band and
//! a hatch on its side, drawn from Bevy shapes in the harbour's flat colours. Pods are scenery: nothing collides.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::royale::{CamPose, RoyaleCam};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::input::view_dir;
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

#[derive(Resource)]
struct PodAssets {
    body: Handle<Mesh>,
    shield: Handle<Mesh>,
    band: Handle<Mesh>,
    hatch: Handle<Mesh>,
    flame: Handle<Mesh>,
    hull: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    band_mat: Handle<StandardMaterial>,
    fire: Handle<StandardMaterial>,
}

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
) {
    let flat = |c: Color| StandardMaterial { base_color: c, perceptual_roughness: 0.9, metallic: 0.0, ..default() };
    commands.insert_resource(PodAssets {
        // Local frame: the shield at the foot (y 0), the hatch on the front (-z).
        body: meshes.add(Extrusion::new(RegularPolygon::new(1.0, 8), 2.3)),
        shield: meshes.add(Cylinder::new(1.15, 0.3)),
        band: meshes.add(Extrusion::new(RegularPolygon::new(1.04, 8), 0.28)),
        hatch: meshes.add(Cuboid::new(0.9, 1.5, 0.08)),
        flame: meshes.add(Cone::new(0.8, 2.6)),
        hull: materials.add(flat(Color::srgb(0.66, 0.68, 0.70))),
        dark: materials.add(flat(Color::srgb(0.13, 0.13, 0.17))),
        band_mat: materials.add(flat(crate::ui_kit::CRANE)),
        fire: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.66, 0.3, 0.85),
            emissive: LinearRgba::rgb(7.0, 3.0, 0.8),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        }),
    });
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
        let part = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, t: Transform| {
            (Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), t)
        };
        // The extrusions run along their local z: stood up.
        let up = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        commands
            .spawn((
                Name::new(format!("Campaign pod {:x}", p.player)),
                p,
                Transform::from_translation(p.at + Vec3::Y * 2000.0),
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .with_children(|c| {
                c.spawn(part(&a.shield, &a.dark, Transform::from_xyz(0.0, 0.15, 0.0)));
                c.spawn(part(&a.body, &a.hull, Transform::from_xyz(0.0, 1.45, 0.0).with_rotation(up)));
                c.spawn(part(&a.band, &a.band_mat, Transform::from_xyz(0.0, 2.35, 0.0).with_rotation(up)));
                // The cap: the body squashed flat, dark.
                c.spawn(part(
                    &a.body,
                    &a.dark,
                    Transform::from_xyz(0.0, 2.75, 0.0).with_rotation(up).with_scale(Vec3::new(0.7, 0.7, 0.12)),
                ));
                c.spawn((Transform::from_xyz(-0.45, 1.35, -0.95), Visibility::Inherited, PodHatch)).with_children(
                    |h| {
                        h.spawn(part(&a.hatch, &a.dark, Transform::from_xyz(0.45, 0.0, 0.0)));
                    },
                );
                c.spawn((
                    part(
                        &a.flame,
                        &a.fire,
                        Transform::from_xyz(0.0, -1.3, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                    ),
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
                ht.rotation = Quat::from_rotation_y(-1.9 * open);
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
}
