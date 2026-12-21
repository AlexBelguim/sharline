//! The drop pods (DIRECTION_LOG 40: "pods fall from the sky (about 10 s) and land with an impact, then the frame steps
//! out"; lore: the ship drops each frame in one, `design/LORE.md`). Every client draws every pod from the replicated
//! landings ([`RoyaleSeat::landing`]) and the drop's clock ([`DropClock`]), on the same fall as the host
//! ([`PodFall`]): in from high above on a slant, the retro thrusters braking it near the ground, a puff of dust at the
//! impact, then the hatch blows open toward the side the frame steps out. The landed hull is solid. They stay where they landed until the match is over.

use super::{DropClock, royale};
use crate::AppState;
use crate::campaign::pods::{PodAssets, PodHatch, hatch_turn, pose, spawn_parts};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::royale::landing::PodFall;

pub(super) fn build(app: &mut App) {
    app.add_systems(OnEnter(AppState::InGame), make_assets)
        .add_systems(Update, (sync_pods, move_pods, puff_dust).chain().run_if(in_state(AppState::InGame)));
}

#[derive(Resource)]
struct DustAssets {
    puff: Handle<Mesh>,
    dust: Handle<StandardMaterial>,
}

/// One pod: whose, where it lands, and whether its impact has shown.
#[derive(Component)]
struct Pod {
    id: u64,
    landing: Vec3,
    landed: bool,
}

#[derive(Component)]
struct PodFlame;

/// A puff of dust from an impact: it grows and fades.
#[derive(Component)]
struct Dust {
    age: f32,
    life: f32,
    drift: Vec3,
}

fn make_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(DustAssets {
        puff: meshes.add(Sphere::new(1.0)),
        dust: materials.add(StandardMaterial {
            base_color: Color::srgba(0.62, 0.57, 0.5, 0.55),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
    });
}

/// A pod for every landing of the match (and none outside a battle royale's drop and fight).
fn sync_pods(
    assets: Option<Res<PodAssets>>,
    matches: Query<&MatchState>,
    states: Query<&RoyaleState>,
    seats: Query<(&PlayerId, &RoyaleSeat)>,
    pods: Query<(Entity, &Pod)>,
    mut commands: Commands,
) {
    let Some(assets) = assets else { return };
    let on = matches.iter().next().is_some_and(|m| m.mode.is_royale() && m.phase != MatchPhase::Lobby)
        && states
            .iter()
            .next()
            .is_some_and(|s| matches!(s.stage, RoyaleStage::Drop | RoyaleStage::Fight | RoyaleStage::Over));
    let want: HashMap<u64, Vec3> = if on {
        seats.iter().filter_map(|(id, s)| Some((id.0, s.landing.filter(|_| s.entrant)?))).collect()
    } else {
        HashMap::new()
    };
    for (e, pod) in &pods {
        if want.get(&pod.id) != Some(&pod.landing) {
            commands.entity(e).despawn();
        }
    }
    for (id, landing) in want {
        if pods.iter().any(|(_, p)| p.id == id && p.landing == landing) {
            continue;
        }
        spawn_pod(&mut commands, &assets, id, landing);
    }
}

fn spawn_pod(commands: &mut Commands, a: &PodAssets, id: u64, landing: Vec3) {
    commands
        .spawn((
            Name::new(format!("Drop pod {id:x}")),
            Pod { id, landing, landed: false },
            Transform::from_translation(landing + Vec3::Y * 2000.0),
            Visibility::Inherited,
            DespawnOnExit(AppState::InGame),
        ))
        .with_children(|p| {
            spawn_parts(p, a, PodFlame);
        });
}

/// Every pod on its fall at the drop's clock; down, upright with its hatch toward the step-out side, opening.
#[allow(clippy::type_complexity)]
fn move_pods(
    clock: Res<DropClock>,
    assets: Option<Res<DustAssets>>,
    states: Query<&RoyaleState>,
    mut pods: Query<(&mut Pod, &mut Transform, &Children), (Without<PodFlame>, Without<PodHatch>)>,
    mut flames: Query<(&mut Visibility, &mut Transform), (With<PodFlame>, Without<PodHatch>)>,
    mut doors: Query<&mut Transform, (With<PodHatch>, Without<PodFlame>, Without<Pod>)>,
    mut commands: Commands,
) {
    let r = royale();
    let Some(fall) = PodFall::new(&r.drop) else { return };
    let landed_stage = states.iter().next().is_some_and(|s| matches!(s.stage, RoyaleStage::Fight | RoyaleStage::Over));
    let t = if landed_stage { fall.fall_s() + r.drop.step_out_s } else { clock.t };
    for (mut pod, mut tf, kids) in &mut pods {
        let down = t >= fall.fall_s();
        let (burn, open) = pose(&mut tf, &fall, pod.landing, t, r.drop.step_out_s);
        for k in kids.iter() {
            if let Ok((mut vis, mut ft)) = flames.get_mut(k) {
                vis.set_if_neq(if burn > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
                ft.translation.y = -1.3 * burn;
                ft.scale = Vec3::new(burn.max(0.3), burn.max(0.001), burn.max(0.3));
            }
            if let Ok(mut dt) = doors.get_mut(k) {
                dt.rotation = hatch_turn(open);
            }
        }
        if down && !pod.landed {
            pod.landed = true;
            // A fresh impact (not a pod that was down before this client saw it).
            if !landed_stage
                && t < fall.fall_s() + 1.0
                && let Some(a) = &assets
            {
                for k in 0..7 {
                    let dir =
                        Quat::from_rotation_y(k as f32 / 7.0 * std::f32::consts::TAU) * Vec3::new(1.25, 0.15, 0.0);
                    commands.spawn((
                        Mesh3d(a.puff.clone()),
                        MeshMaterial3d(a.dust.clone()),
                        Transform::from_translation(pod.landing + dir).with_scale(Vec3::splat(0.15)),
                        Dust { age: 0.0, life: 0.75 + k as f32 * 0.05, drift: dir * 3.0 },
                        NotShadowCaster,
                        DespawnOnExit(AppState::InGame),
                    ));
                }
            }
        } else if !down {
            pod.landed = false;
        }
    }
}

fn puff_dust(time: Res<Time>, mut puffs: Query<(Entity, &mut Dust, &mut Transform)>, mut commands: Commands) {
    let dt = time.delta_secs();
    for (e, mut d, mut t) in &mut puffs {
        d.age += dt;
        if d.age >= d.life {
            commands.entity(e).despawn();
            continue;
        }
        let k = d.age / d.life;
        let size = (0.15 + 1.25 * k.sqrt()) * (1.0 - k * k);
        t.scale = Vec3::new(size, size * 0.42, size);
        t.translation += dt * d.drift * (1.0 - k);
    }
}
