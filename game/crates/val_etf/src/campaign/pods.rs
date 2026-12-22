//! The campaign's drop pods and cameras, on every client (the host's own included) from the replicated
//! [`CampaignState`]: each squad frame's latest pod falls on the drop's fall (`campaign.ron` `drop.pod`, the battle
//! royale's [`PodFall`] made short) from its launch tick and stays where it landed. The camera ([`RoyaleCam`], which
//! `render::update_camera` takes): your pod's chase cam while you fall, a squad mate over the shoulder while your
//! frame is down or beamed up, your own eyes otherwise.
//!
//! House descent shell with one outboard hatch shared with battle royale.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::royale::{CamPose, RoyaleCam};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::f32::consts::FRAC_PI_2;
use vetf_net::*;
use vetf_sim::input::view_dir;
use vetf_sim::kit::solids::mission_m::POD_HATCH_SWING;
use vetf_sim::level::Team;
use vetf_sim::royale::landing::PodFall;

pub(super) fn build(app: &mut App) {
    app.add_systems(FixedFirst, sync_solids.run_if(in_state(AppState::InGame)))
        .add_systems(OnExit(AppState::InGame), clear_solids)
        .add_systems(OnEnter(AppState::InGame), make_assets)
        .add_systems(
            Update,
            (sync_pods, move_pods, camera.before(crate::render::UpdateCameraSet))
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
}

fn clear_solids(level: Option<Res<CurrentLevel>>) {
    if let Some(level) = level {
        level.world.set_pods(vec![]);
    }
}

/// Derive collision from the replicated simulation, independent of render entities or available materials.
#[allow(clippy::too_many_arguments)]
fn sync_solids(
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    clocks: Query<&MatchClock>,
    campaign: Query<&CampaignState>,
    royale: Query<&RoyaleState>,
    matches: Query<&MatchState>,
    seats: Query<&RoyaleSeat>,
    mut last: Local<Vec<(Vec3, Vec3)>>,
) {
    let Some(level) = level else { return };
    let mut next = Vec::new();
    if matches.iter().any(|m| m.mode.is_campaign() && m.phase != MatchPhase::Lobby)
        && let Some(state) = campaign.iter().next()
        && !state.drops.is_empty()
        && let Some(f) = fall()
    {
        let (now, hz) = raid_now(&timeline, clocks.iter().next(), &time);
        for d in &state.drops {
            if since(now, d.start_tick, hz) >= f.fall_s() {
                next.push((Vec3::from_array(d.at), f.door_dir()));
            }
        }
    }
    if matches.iter().any(|m| m.mode.is_royale() && m.phase != MatchPhase::Lobby)
        && let Some(state) = royale.iter().next()
    {
        let d = &crate::royale::royale().drop;
        if matches!(state.stage, RoyaleStage::Fight | RoyaleStage::Over)
            || (state.stage == RoyaleStage::Drop && state.stage_left_s <= d.step_out_s)
        {
            if let Some(f) = PodFall::new(d) {
                for seat in seats.iter().filter(|s| s.entrant) {
                    if let Some(at) = seat.landing {
                        next.push((at, f.door_dir()));
                    }
                }
            }
        }
    }
    if level.is_changed() || *last != next {
        level
            .world
            .set_pods(next.iter().flat_map(|&(at, dir)| vetf_sim::royale::landing::pod_solids(at, dir)).collect());
        *last = next;
    }
}

/// Both scenes reference the same textures. The shell's origin is at the foot,
/// the door's is on the knuckle (assets/props/house_pods/build_house_pods.py).
#[derive(Resource)]
pub(crate) struct PodAssets {
    scenes: [Handle<WorldAsset>; 2],
    flame: Handle<Mesh>,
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
pub(crate) struct PodHatch;

fn make_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Res<AssetServer>,
) {
    commands.insert_resource(PodAssets {
        scenes: [0, 1].map(|i| server.load(GltfAssetLabel::Scene(i).from_asset("models/house/descent.glb"))),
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

// The exported Blender front is -Y (+Z in glTF). Landing poses face Bevy -Z.
const HINGE: Vec3 = Vec3::new(0.87, 0.52, -0.90);

pub(crate) fn hatch_turn(open: f32) -> Quat {
    Quat::from_rotation_y(std::f32::consts::PI - POD_HATCH_SWING * open.clamp(0., 1.))
}

fn spawn_shell(c: &mut ChildSpawnerCommands, a: &PodAssets, open: f32) {
    c.spawn((WorldAssetRoot(a.scenes[0].clone()), Transform::from_rotation(hatch_turn(0.)), Visibility::Inherited));
    c.spawn((
        WorldAssetRoot(a.scenes[1].clone()),
        Transform::from_translation(HINGE).with_rotation(hatch_turn(open)),
        Visibility::Inherited,
        PodHatch,
    ));
}

/// Kit pieces face design +X. Use the same meshes and hinge as moving pods.
pub(crate) fn placed_pod(commands: &mut Commands, assets: &PodAssets, base: Mat4, open: f32) -> Entity {
    let pose = vetf_art::kit::design_to_bevy_transform(base) * Mat4::from_rotation_y(-FRAC_PI_2);
    commands
        .spawn((
            Name::new("House descent pod"),
            Transform::from_matrix(pose),
            Visibility::Inherited,
            DespawnOnExit(AppState::InGame),
        ))
        .with_children(|c| spawn_shell(c, assets, open))
        .id()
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
    states: Query<(&CampaignState, &MatchState)>,
    pods: Query<(Entity, &CampaignPod)>,
    mut commands: Commands,
) {
    let Some(a) = assets else { return };
    let want: Vec<CampaignPod> = states
        .iter()
        .next()
        .filter(|(_, m)| m.mode.is_campaign() && m.phase != MatchPhase::Lobby)
        .map(|(s, _)| {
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
        commands
            .spawn((
                Name::new(format!("Campaign pod {:x}", p.player)),
                p,
                Transform::from_translation(p.at + Vec3::Y * 2000.0),
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .with_children(|c| spawn_parts(c, &a, PodBurn));
    }
}

pub(crate) fn spawn_parts(c: &mut ChildSpawnerCommands, a: &PodAssets, burn: impl Component) {
    spawn_shell(c, a, 0.);
    c.spawn((
        Mesh3d(a.flame.clone()),
        MeshMaterial3d(a.fire.clone()),
        Transform::from_xyz(0.0, -1.3, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
        burn,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// Brake into the final bearing, compress the suspension once and release the hatch.
pub(crate) fn pose(tf: &mut Transform, fall: &PodFall, at: Vec3, t: f32, step: f32) -> (f32, f32) {
    use crate::royale::view::ease;
    let dt = t - fall.fall_s();
    let upright = Quat::from_rotation_arc(Vec3::NEG_Z, fall.door_dir());
    let pitch = Quat::from_rotation_arc(Vec3::NEG_Y, fall.heading());
    tf.rotation = pitch.slerp(Quat::IDENTITY, ease(1.0 + dt / 1.15)) * upright;
    tf.translation = fall.position(at, t);
    let load = ease(dt / 0.065) - ease((dt - 0.065) / 0.22);
    tf.scale.y = 1.0 - 0.055 * load;
    let burn = (if fall.braking(t) { 1.0 } else { 0.35 }) * ease(-dt / 0.19);
    let open = ease((dt / step.max(0.01) - 0.16) / 0.44);
    (burn, open)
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
    for (pod, mut tf, kids) in &mut pods {
        let t = since(now, pod.start_tick, hz);
        let (burn, open) = pose(&mut tf, &fall, pod.at, t, step_out);
        for k in kids.iter() {
            if let Ok((mut vis, mut ft)) = burns.get_mut(k) {
                vis.set_if_neq(if burn > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
                ft.translation.y = -1.3 * burn;
                ft.scale = Vec3::new(burn.max(0.3), burn.max(0.001), burn.max(0.3));
            }
            if let Ok(mut ht) = hatches.get_mut(k) {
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
                    super::data().campaign.drop.pod.step_out_s,
                    Vec3::from_array(d.at),
                    t,
                    view_dir(d.yaw, 0.0),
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

    #[test]
    fn pod_settles_before_step_out() {
        let f = fall().unwrap();
        let step = super::super::data().campaign.drop.pod.step_out_s;
        let mut tf = Transform::default();
        for (dt, expected) in [(0.0, 0.0), (step, 1.0)] {
            let (burn, open) = pose(&mut tf, &f, Vec3::ZERO, f.fall_s() + dt, step);
            assert_eq!((burn, open), (0.0, expected));
            assert!((tf.rotation * Vec3::NEG_Z).distance(f.door_dir()) < 0.001);
            assert!(tf.translation.length() < 0.001);
            assert_eq!(tf.scale, Vec3::ONE);
        }
    }

    #[test]
    fn hatch_spans_the_opening_then_clears_the_exit() {
        // Outer face of the exported pressure plug at the widest section, in glTF axes.
        let mut closed = Vec::new();
        for j in -10..=10 {
            let a = j as f32 * 0.0716;
            let v = Vec3::new(1.131 * a.sin() + 0.87, 1.05, 1.131 * a.cos() - 0.90);
            closed.push(HINGE + hatch_turn(0.) * v);
            assert!((HINGE + hatch_turn(1.) * v).x > 0.65);
        }
        assert!(closed[0].x > 0.73 && closed[20].x < -0.73);
        assert!(closed[10].x.abs() < 0.001 && closed[10].z < -1.12);
    }
}
