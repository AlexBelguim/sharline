//! The drop pods (DIRECTION_LOG 40: "pods fall from the sky (about 10 s) and land with an impact, then the frame steps
//! out"; lore: the ship drops each frame in one, `design/LORE.md`). Every client draws every pod from the replicated
//! landings ([`RoyaleSeat::landing`]) and the drop's clock ([`DropClock`]), on the same fall as the host
//! ([`PodFall`]): in from high above on a slant, the retro thrusters braking it near the ground, a puff of dust at the
//! impact, then the hatch blows open toward the side the frame steps out. Pods are scenery: nothing collides with
//! them. They stay where they landed until the match is over.

use super::{DropClock, royale};
use crate::AppState;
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
struct PodAssets {
    body: Handle<Mesh>,
    shield: Handle<Mesh>,
    fin: Handle<Mesh>,
    band: Handle<Mesh>,
    door: Handle<Mesh>,
    flame: Handle<Mesh>,
    puff: Handle<Mesh>,
    hull: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
    fire: Handle<StandardMaterial>,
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

#[derive(Component)]
struct PodDoor;

/// A puff of dust from an impact: it grows and fades.
#[derive(Component)]
struct Dust {
    age: f32,
    life: f32,
    grow: f32,
}

fn make_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(PodAssets {
        // Local frame: the heat shield at the foot (y 0), the hatch end up (+y), the door on the front (-z).
        body: meshes.add(Capsule3d::new(1.05, 1.7)),
        shield: meshes.add(Cylinder::new(1.25, 0.35)),
        fin: meshes.add(Cuboid::new(0.12, 1.5, 0.85)),
        band: meshes.add(Cylinder::new(1.075, 0.22)),
        door: meshes.add(Cuboid::new(1.0, 1.7, 0.1)),
        flame: meshes.add(Cone::new(0.9, 3.2)),
        puff: meshes.add(Sphere::new(1.0)),
        hull: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.8, 0.83),
            metallic: 0.55,
            perceptual_roughness: 0.42,
            ..default()
        }),
        dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.11, 0.13),
            perceptual_roughness: 0.7,
            ..default()
        }),
        accent: materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 0.85, 0.78),
            emissive: LinearRgba::rgb(0.3, 3.2, 2.8),
            ..default()
        }),
        fire: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.62, 0.25, 0.85),
            emissive: LinearRgba::rgb(8.0, 3.2, 0.8),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        }),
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
            let part = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, t: Transform| {
                (Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), t)
            };
            p.spawn(part(&a.body, &a.hull, Transform::from_xyz(0.0, 1.9, 0.0)));
            p.spawn(part(&a.shield, &a.dark, Transform::from_xyz(0.0, 0.18, 0.0)));
            p.spawn(part(&a.band, &a.accent, Transform::from_xyz(0.0, 2.75, 0.0)));
            for k in 0..3 {
                let yaw = k as f32 / 3.0 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_6;
                let at = Quat::from_rotation_y(yaw) * Vec3::new(0.0, 1.05, 1.15);
                p.spawn(part(
                    &a.fin,
                    &a.dark,
                    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)),
                ));
            }
            // The hatch, hinged at its left edge.
            p.spawn((Transform::from_xyz(-0.5, 1.75, -1.04), Visibility::Inherited, PodDoor)).with_children(|h| {
                h.spawn(part(&a.door, &a.dark, Transform::from_xyz(0.5, 0.0, 0.0)));
            });
            // The thrusters' flame, pointing down under the shield.
            p.spawn((
                part(
                    &a.flame,
                    &a.fire,
                    Transform::from_xyz(0.0, -1.6, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                ),
                PodFlame,
                NotShadowCaster,
                Visibility::Hidden,
            ));
        });
}

/// Every pod on its fall at the drop's clock; down, upright with its hatch toward the step-out side, opening.
#[allow(clippy::type_complexity)]
fn move_pods(
    clock: Res<DropClock>,
    assets: Option<Res<PodAssets>>,
    states: Query<&RoyaleState>,
    mut pods: Query<(&mut Pod, &mut Transform, &Children), (Without<PodFlame>, Without<PodDoor>)>,
    mut flames: Query<(&mut Visibility, &mut Transform), (With<PodFlame>, Without<PodDoor>)>,
    mut doors: Query<&mut Transform, (With<PodDoor>, Without<PodFlame>, Without<Pod>)>,
    mut commands: Commands,
) {
    let r = royale();
    let Some(fall) = PodFall::new(&r.drop) else { return };
    let landed_stage = states.iter().next().is_some_and(|s| matches!(s.stage, RoyaleStage::Fight | RoyaleStage::Over));
    let t = if landed_stage { fall.fall_s() + r.drop.step_out_s } else { clock.t };
    let heading = fall.heading();
    let back = Vec3::new(-heading.x, 0.0, -heading.z).normalize_or(Vec3::Z);
    let upright = Quat::from_rotation_arc(Vec3::NEG_Z, back);
    for (mut pod, mut tf, kids) in &mut pods {
        let down = t >= fall.fall_s();
        tf.translation = fall.position(pod.landing, t);
        tf.rotation = if down { upright } else { Quat::from_rotation_arc(Vec3::NEG_Y, heading) };
        let burn: f32 = if fall.braking(t) {
            1.0
        } else if down {
            0.0
        } else {
            0.4
        };
        for k in kids.iter() {
            if let Ok((mut vis, mut ft)) = flames.get_mut(k) {
                vis.set_if_neq(if burn > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
                ft.scale = Vec3::new(burn.max(0.3), burn, burn.max(0.3));
            }
            if let Ok(mut dt) = doors.get_mut(k) {
                // The hatch blows open halfway through the step-out.
                let open = ((t - fall.fall_s() - r.drop.step_out_s * 0.5) / 0.25).clamp(0.0, 1.0);
                dt.rotation = Quat::from_rotation_y(-1.9 * open);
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
                    let dir = Quat::from_rotation_y(k as f32 / 7.0 * std::f32::consts::TAU) * Vec3::new(1.6, 0.4, 0.0);
                    commands.spawn((
                        Mesh3d(a.puff.clone()),
                        MeshMaterial3d(a.dust.clone()),
                        Transform::from_translation(pod.landing + dir).with_scale(Vec3::splat(0.6)),
                        Dust { age: 0.0, life: 1.6 + k as f32 * 0.08, grow: 2.6 },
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
        t.scale = Vec3::splat(0.6 + d.grow * k.sqrt());
        t.translation.y += dt * 0.8 * (1.0 - k);
    }
}
