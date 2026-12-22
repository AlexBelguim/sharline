//! Putting machines in the world (`machines.ron` `groups`, `third_side`, `test_spawn`).
//!
//! - The gun range's test spawn (the host only, for playtests): F10 a HOUND pack, F11 a SKITTER swarm, both
//!   `test_spawn.distance_m` ahead of where the host looks; Ctrl+F10 clears every machine.
//! - The third side in TDM / FFA (DIRECTION_LOG 52; the host's MACHINES lobby setting, off by default): while the
//!   match is live, that many groups (taking turns through `third_side.groups`) roam the map from the spawn points
//!   furthest from the players, the first `first_s` into the match and each one again `respawn_s` after it is gone.
//!   They hunt both teams.
//! - Machines go when the match leaves its live phase or the map changes (the replicated entities despawn with the
//!   game state as well).

use super::MachinesData;
use super::host::HostMachine;
use crate::AppState;
use crate::config::CurrentLevel;
use crate::server::is_hosting;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::machines::{MachineMove, MachineStatus, MachineTag};
use vetf_net::*;
use vetf_sim::machines::brain::Machine;
use vetf_sim::machines::{Kind, MachinesFile, machine_id};
use vetf_sim::movement::collision::CollisionWorld;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Spawner>()
        .add_systems(Update, test_spawn_keys.run_if(is_hosting).run_if(in_state(AppState::InGame)))
        .add_systems(FixedUpdate, third_side.run_if(is_hosting))
        .add_systems(OnExit(AppState::InGame), |mut s: ResMut<Spawner>| *s = Spawner::default());
}

/// The host's spawner: the next machine serial and group number, and the third side's clocks.
#[derive(Resource, Default)]
pub struct Spawner {
    pub serial: u32,
    pub group: u32,
    /// The match the third side is running for (the map and phase), so a new one starts it afresh.
    key: Option<(String, MatchPhase)>,
    /// Seconds of the live match so far, and each third-side slot's group and time until it may come (back).
    live_s: f32,
    slots: Vec<(Option<u32>, f32)>,
    turn: usize,
}

/// How many groups the third side keeps on the map in this match: the lobby's MACHINES setting, TDM and FFA only.
pub fn third_side_groups(m: &MatchState) -> u8 {
    match m.mode {
        MatchMode::Tdm | MatchMode::Ffa => m.settings.machines,
        _ => 0,
    }
}

/// Where a group of `count` machines stands around `at`: a ring with `spacing` metres between them, each on the
/// ground below its spot and out of the level (spots inside walls are skipped; at least the centre is tried).
pub fn group_spots(world: &CollisionWorld, file: &MachinesFile, kind: Kind, at: Vec3, count: u32, spacing: f32) -> Vec<Vec3> {
    let mv = &file.kind(kind).moves;
    let half = Vec3::new(mv.half.0, mv.half.1, mv.half.2);
    let mut out = Vec::new();
    let mut tries = 0u32;
    while out.len() < count as usize && tries < count * 4 + 4 {
        let i = tries as f32;
        tries += 1;
        let ring = if tries == 1 { 0.0 } else { spacing * (1.0 + (i / 7.0).floor()) };
        let a = i * 2.39996; // the golden angle: no two land on one line
        let spot = at + Vec3::new(a.cos(), 0.0, a.sin()) * ring;
        let Some(feet) = ground(world, spot, half) else { continue };
        if out.iter().any(|o: &Vec3| o.distance(feet) < spacing * 0.6) {
            continue;
        }
        out.push(feet);
    }
    out
}

/// The ground under `spot` for a box of `half` (looking from 3 m above to 12 m below), if the box fits there.
fn ground(world: &CollisionWorld, spot: Vec3, half: Vec3) -> Option<Vec3> {
    let top = spot + Vec3::Y * 3.0;
    let c = top + Vec3::Y * half.y;
    let t = world.trace_box(c, c - Vec3::Y * 15.0, half);
    if t.start_solid || !t.hit() || t.normal.y < 0.5 {
        return None;
    }
    let feet = t.end - Vec3::Y * (half.y + 0.02);
    world.box_free(feet + Vec3::Y * (half.y + 0.06), half).then_some(feet)
}

/// Spawns one group (`machines.ron` `groups`) around `at`, facing `yaw`; returns how many came.
#[allow(clippy::too_many_arguments)]
pub fn spawn_group(
    commands: &mut Commands,
    spawner: &mut Spawner,
    file: &MachinesFile,
    world: &CollisionWorld,
    group_id: &str,
    at: Vec3,
    yaw: f32,
    seed: u64,
) -> Option<(u32, usize)> {
    let g = file.group(group_id)?;
    let spec = file.kind(g.kind);
    let (lo, hi) = g.count;
    let (lo, hi) = (lo as u32, hi.max(lo) as u32);
    let count = lo + (seed % (hi - lo + 1) as u64) as u32;
    let spots = group_spots(world, file, g.kind, at, count, g.spacing_m);
    spawner.group += 1;
    let group = spawner.group;
    for (pack, feet) in spots.iter().enumerate() {
        spawner.serial += 1;
        let id = machine_id(spawner.serial);
        let mut m = Machine::new(id, g.kind, spec, *feet, yaw, seed ^ id);
        m.pack = pack as u8;
        m.group = group;
        put(commands, m, group);
    }
    Some((group, spots.len()))
}

/// Spawns one machine with `health` (a share of its kind's) at `at`, a group of its own.
pub fn spawn_one(
    commands: &mut Commands,
    spawner: &mut Spawner,
    file: &MachinesFile,
    kind: Kind,
    health: f32,
    at: Vec3,
    yaw: f32,
) -> Entity {
    spawner.group += 1;
    spawner.serial += 1;
    let id = machine_id(spawner.serial);
    let mut m = Machine::new(id, kind, file.kind(kind), at, yaw, id);
    m.group = spawner.group;
    let health = health.max(0.01);
    m.hp.body *= health;
    m.hp.parts.iter_mut().for_each(|h| *h *= health);
    put(commands, m, spawner.group)
}

fn put(commands: &mut Commands, m: Machine, group: u32) -> Entity {
    let (id, kind) = (m.id, m.kind);
    commands
        .spawn((
            Name::new(format!("{} {:x}", kind.label(), id)),
            MachineTag { id, kind },
            MachineMove { pos: m.pose.pos, yaw: m.pose.yaw, ..default() },
            MachineStatus(m.status(0)),
            HostMachine::new(m, group),
            Replicate::to_clients(NetworkTarget::All),
            InterpolationTarget::to_clients(NetworkTarget::All),
            DespawnOnExit(AppState::InGame),
        ))
        .id()
}

/// The gun range's test keys (host only): F10 a HOUND pack, F11 a SKITTER swarm ahead of the host, Ctrl+F10 clears.
#[allow(clippy::too_many_arguments)]
fn test_spawn_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mdata: Res<MachinesData>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    me: Query<(&PlayerMove, &PlayerLook), With<Controlled>>,
    machines: Query<Entity, With<HostMachine>>,
    mut spawner: ResMut<Spawner>,
    mut commands: Commands,
) {
    let (f10, f11) = (keys.just_pressed(KeyCode::F10), keys.just_pressed(KeyCode::F11));
    if !f10 && !f11 {
        return;
    }
    if matches.iter().next().is_none_or(|m| m.mode != MatchMode::Range) {
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if ctrl && f10 {
        for e in &machines {
            commands.entity(e).try_despawn();
        }
        info!("machines: cleared");
        return;
    }
    let (Some(level), Ok((mv, look))) = (level, me.single()) else { return };
    let file: &MachinesFile = &mdata;
    let ts = &file.test_spawn;
    let fwd = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
    let at = mv.0.pos + fwd * ts.distance_m;
    // they face the host
    let yaw = look.yaw + std::f32::consts::PI;
    let group = if f10 { &ts.hound } else { &ts.skitter };
    let seed = (spawner.serial as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5EED;
    match spawn_group(&mut commands, &mut spawner, file, &level.world, group, at, yaw, seed) {
        Some((_, n)) => info!("machines: {group} x{n} at {at:.1}"),
        None => warn!("machines: no group {group} in machines.ron"),
    }
}

/// The third side: keeps `third_side_groups` groups on the map while a TDM / FFA match is live.
#[allow(clippy::too_many_arguments)]
fn third_side(
    time: Res<Time<Fixed>>,
    mdata: Res<MachinesData>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    players: Query<(&PlayerMove, &Vitals), With<PlayerId>>,
    machines: Query<(Entity, &HostMachine)>,
    mut spawner: ResMut<Spawner>,
    mut commands: Commands,
) {
    let Some(m) = matches.iter().next() else { return };
    let Some(level) = level else { return };
    let key = (m.map.clone(), m.phase);
    if spawner.key.as_ref() != Some(&key) {
        // a new map or phase: the third side's machines go (a range's test machines stay on the range)
        if m.mode != MatchMode::Range {
            for (e, _) in &machines {
                commands.entity(e).try_despawn();
            }
        }
        spawner.key = Some(key);
        spawner.live_s = 0.0;
        spawner.slots.clear();
        spawner.turn = 0;
    }
    let want = third_side_groups(m) as usize;
    if want == 0 || m.phase != MatchPhase::Live {
        return;
    }
    let file: &MachinesFile = &mdata;
    let ts = &file.third_side;
    if ts.groups.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    spawner.live_s += dt;
    if spawner.slots.len() != want {
        spawner.slots.resize(want, (None, ts.first_s));
    }
    let alive = |g: u32| machines.iter().any(|(_, h)| h.group == g && h.m.alive());
    let players: Vec<Vec3> = players.iter().filter(|(_, v)| !v.health.dead).map(|(p, _)| p.0.pos).collect();
    for i in 0..want {
        let (group, wait) = spawner.slots[i];
        if let Some(g) = group {
            if alive(g) {
                continue;
            }
            spawner.slots[i] = (None, ts.respawn_s);
            continue;
        }
        let wait = wait - dt;
        spawner.slots[i].1 = wait;
        if wait > 0.0 || spawner.live_s < ts.first_s {
            continue;
        }
        let roll = ((spawner.serial as f32 * 0.618_034) + i as f32 * 0.31).fract();
        let spot = crate::server::pick_ffa_spawn(&level, &players, 4.0, roll);
        if players.iter().any(|p| p.distance(spot.pos) < ts.min_player_m) {
            // nowhere far enough from everyone yet: try again in a few seconds
            spawner.slots[i].1 = 3.0;
            continue;
        }
        let gid = ts.groups[spawner.turn % ts.groups.len()].clone();
        spawner.turn += 1;
        let seed = (spawner.serial as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407) ^ i as u64;
        if let Some((g, n)) = spawn_group(&mut commands, &mut spawner, file, &level.world, &gid, spot.pos, spot.yaw, seed) {
            info!("machines: the third side sends {gid} x{n}");
            spawner.slots[i] = (Some(g), 0.0);
        } else {
            spawner.slots[i].1 = ts.respawn_s;
        }
    }
}
