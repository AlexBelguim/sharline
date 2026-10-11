//! F to interact in a match (weapon slots round, DESIGN_DELTAS.md section 66; the rules are `vetf_sim::interact`).
//!
//! - **The host** ([`host_interact`], in its resolve chain after the throwables): one replicated [`LevelDoor`] per door
//!   of the level, each player's F press ([`InteractPressed`], from the authoritative step) on what it reaches (a door
//!   swings, a pick-up is taken), walking over pick-ups, the knives that came to rest ([`HostPickups::landed`]) as
//!   replicated [`WorldPickup`]s, their ageing out, and the doors turning (never into a player). First come, first
//!   served: the presses are taken in the order they came in, then everyone else standing on something.
//! - **Every client** (the host's own too): the doors' collision posed from the replicated states (so prediction moves
//!   against the doors where the host has them), the doors' drawn leaves turned with them, the knives lying around
//!   drawn, and the HUD's prompt ([`InteractPrompt`]: "F  Open door", "F  Pick up knife").

use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::is_hosting;
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::interact::{
    DoorState, GroundItem, PickupKind, Seeker, Target, age_pickups, box_cuts, prompt, take_pickups, target,
};

pub struct InteractPlugin;

impl Plugin for InteractPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HostPickups>()
            .init_resource::<InteractPrompt>()
            .add_message::<InteractPressed>()
            .add_systems(
                FixedUpdate,
                host_interact.after(crate::throwables::host_step).in_set(SimSystems::Resolve).run_if(is_hosting),
            )
            .add_systems(
                Update,
                (pose_doors, turn_door_leaves, tag_door_leaves, draw_pickups, find_prompt)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), forget_host_pickups);
    }
}

/// A player pressed F this tick on the host (`server::simulate_authoritative`).
#[derive(Message, Debug, Clone, Copy)]
pub struct InteractPressed {
    pub player: Entity,
}

/// The host's pick-ups: what lies in the world, its replicated entities, and what came to rest this tick.
#[derive(Resource, Default)]
pub struct HostPickups {
    pub items: Vec<GroundItem>,
    /// Knives that came to rest this tick (`throwables::host_step`): kind, point and heading.
    pub landed: Vec<(PickupKind, Vec3, f32)>,
    next: u32,
    entities: HashMap<u32, Entity>,
    /// The level and match phase they belong to: a new map or phase clears them (and puts the doors back).
    key: Option<(String, Option<MatchPhase>)>,
}

fn forget_host_pickups(mut pickups: ResMut<HostPickups>) {
    *pickups = HostPickups::default();
}

/// The F prompt this frame ("Open door", "Pick up knife"), `None` for nothing in reach. The HUD draws it with the
/// Interact key.
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct InteractPrompt(pub Option<String>);

/// Room for one more knife.
fn knife_room(data: &vetf_sim::GameData, items: &PlayerItems) -> bool {
    items.0.throw.left.knife < data.throwables.knife.carry_max
}

/// The doors of the level with their states, in the level's order (a door with no state yet as authored).
fn door_states(level: &vetf_sim::level::Level, doors: &[LevelDoor]) -> Vec<DoorState> {
    level
        .doors
        .iter()
        .enumerate()
        .map(|(i, d)| doors.iter().find(|x| x.index as usize == i).map_or(DoorState::authored(d), |x| x.state))
        .collect()
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn host_interact(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    mut pickups: ResMut<HostPickups>,
    mut presses: MessageReader<InteractPressed>,
    mut players: Query<(Entity, &PlayerId, &PlayerMove, &PlayerLook, &Vitals, &mut PlayerItems)>,
    mut doors: Query<(Entity, &mut LevelDoor)>,
    mut commands: Commands,
) {
    let Some(level) = level else {
        presses.clear();
        return;
    };
    let spec = &data.interact;
    let dt = data.tick_dt();
    let key = (level.name.clone(), matches.iter().next().map(|m| m.phase));
    if pickups.key.as_ref() != Some(&key) {
        // A new map or phase: no pick-ups, and every door back as the map was authored.
        for e in pickups.entities.values() {
            commands.entity(*e).try_despawn();
        }
        let keep_landed = std::mem::take(&mut pickups.landed);
        *pickups = HostPickups { key: Some(key), ..default() };
        pickups.landed = keep_landed;
        for (_, mut d) in &mut doors {
            if let Some(spec) = level.doors.get(d.index as usize) {
                d.state = DoorState::authored(spec);
            }
        }
    }
    // One replicated entity per door of the level.
    if doors.iter().count() != level.doors.len() {
        for (e, _) in &doors {
            commands.entity(e).try_despawn();
        }
        for (i, d) in level.doors.iter().enumerate() {
            commands.spawn((
                Name::new(format!("Door {}", d.key)),
                LevelDoor { index: i as u16, state: DoorState::authored(d) },
                Replicate::to_clients(NetworkTarget::All),
                DespawnOnExit(AppState::InGame),
            ));
        }
        presses.clear();
        return;
    }
    let mut states: Vec<(Entity, LevelDoor)> = doors.iter().map(|(e, d)| (e, *d)).collect();
    states.sort_by_key(|(_, d)| d.index);
    // The F presses, in the order they came in: a door swings; a pick-up is a seeker's claim.
    let mut seekers: Vec<Seeker> = Vec::new();
    let mut pressed: Vec<Entity> = Vec::new();
    for p in presses.read() {
        let Ok((e, id, mv, look, v, items)) = players.get(p.player) else { continue };
        if v.health.dead || pressed.contains(&e) {
            continue;
        }
        pressed.push(e);
        let (eye, dir) = (mv.0.eye_pos(), vetf_sim::input::view_dir(look.yaw, look.pitch));
        let pairs: Vec<(&vetf_sim::interact::DoorSpec, DoorState)> =
            states.iter().filter_map(|(_, d)| Some((level.doors.get(d.index as usize)?, d.state))).collect();
        let room = knife_room(&data, items);
        match target(spec, &pairs, &pickups.items, eye, dir, |_| room) {
            Some(Target::Door(i)) => {
                let index = states[i].1.index as usize;
                states[i].1.state.toggle(&level.doors[index]);
            }
            Some(Target::Pickup(..)) => {
                seekers.push(Seeker { player: id.0, feet: mv.0.pos, eye, dir, pressed: true, knife_room: room })
            }
            None => {}
        }
    }
    // Then everyone (alive) walking over something.
    for (e, id, mv, look, v, items) in &players {
        if v.health.dead || seekers.iter().any(|s| s.player == id.0) {
            continue;
        }
        let _ = e;
        let dir = vetf_sim::input::view_dir(look.yaw, look.pitch);
        let room = knife_room(&data, items);
        seekers.push(Seeker {
            player: id.0,
            feet: mv.0.pos,
            eye: mv.0.eye_pos(),
            dir,
            pressed: false,
            knife_room: room,
        });
    }
    let HostPickups { items, entities, .. } = &mut *pickups;
    for t in take_pickups(spec, items, &seekers) {
        if let Some(e) = entities.remove(&t.item.id) {
            commands.entity(e).try_despawn();
        }
        if let Some((.., mut it)) = players.iter_mut().find(|p| p.1.0 == t.player) {
            match t.item.kind {
                PickupKind::Knife => {
                    it.0.throw.left.pick_up_knife(data.throwables.knife.carry_max);
                }
            }
        }
    }
    // The knives that came to rest this tick lie there now.
    for (kind, pos, yaw) in std::mem::take(&mut pickups.landed) {
        pickups.next = pickups.next.wrapping_add(1);
        let item = GroundItem { id: pickups.next, kind, pos, yaw, age_s: 0.0 };
        pickups.items.push(item);
        let e = commands
            .spawn((
                Name::new(format!("Pick-up {}", item.id)),
                WorldPickup(item),
                Replicate::to_clients(NetworkTarget::All),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        pickups.entities.insert(item.id, e);
    }
    let HostPickups { items, entities, .. } = &mut *pickups;
    for gone in age_pickups(spec, items, dt) {
        if let Some(e) = entities.remove(&gone.id) {
            commands.entity(e).try_despawn();
        }
    }
    // The doors turn, never into a living player.
    let half = Vec3::new(data.movement.capsule.radius, 0.0, data.movement.capsule.radius);
    let bodies: Vec<(Vec3, Vec3)> = players
        .iter()
        .filter(|p| !p.4.health.dead)
        .map(|(.., mv, _, _, _)| {
            let h = vetf_sim::movement::body_height(&data.movement, mv.0.stance);
            (mv.0.pos + Vec3::Y * h * 0.5, half.with_y(h * 0.5))
        })
        .collect();
    for (_, d) in &mut states {
        let Some(spec_d) = level.doors.get(d.index as usize) else { continue };
        d.state.step(spec_d, &spec.doors, dt, |b| bodies.iter().any(|(c, h)| box_cuts(b, *c, *h)));
    }
    for (e, d) in &states {
        if let Ok((_, mut live)) = doors.get_mut(*e)
            && *live != *d
        {
            *live = *d;
        }
    }
    let lone: Vec<LevelDoor> = states.iter().map(|(_, d)| *d).collect();
    level.pose_doors(&door_states(&level, &lone));
}

/// Every client poses the doors' collision from the replicated states (the host's own client sees the host's).
fn pose_doors(level: Option<Res<CurrentLevel>>, doors: Query<&LevelDoor, Changed<LevelDoor>>, all: Query<&LevelDoor>) {
    let Some(level) = level else { return };
    if doors.is_empty() || level.doors.is_empty() {
        return;
    }
    let all: Vec<LevelDoor> = all.iter().copied().collect();
    level.pose_doors(&door_states(&level, &all));
}

/// A door's drawn leaf: the prop's `OPEN_DOOR_*` node, its exported place and the authored angle it holds there.
#[derive(Component, Debug, Clone, Copy)]
pub struct DoorLeaf {
    pub index: usize,
    pub rest: Transform,
    pub ajar_deg: f32,
}

/// Find each door's leaf in the drawn props once their scenes are in: a node named like the door's under the prop
/// instance it belongs to.
fn tag_door_leaves(
    level: Option<Res<CurrentLevel>>,
    nodes: Query<(Entity, &Name, &Transform), (Added<Name>, Without<DoorLeaf>)>,
    parents: Query<&ChildOf>,
    instances: Query<&crate::showhome_kit::PreviewInstanceId>,
    mut commands: Commands,
) {
    let Some(level) = level else { return };
    if level.doors.is_empty() {
        return;
    }
    for (e, name, t) in &nodes {
        if !name.as_str().starts_with("OPEN_DOOR_") {
            continue;
        }
        let instance = parents.iter_ancestors(e).find_map(|a| instances.get(a).ok());
        let Some(instance) = instance else { continue };
        if let Some(index) = level.doors.iter().position(|d| d.instance == instance.0 && d.node == name.as_str()) {
            commands.entity(e).insert(DoorLeaf { index, rest: *t, ajar_deg: level.doors[index].ajar_deg });
        }
    }
}

/// Turn each drawn leaf to its door's angle: about the prop's up axis through the node's pivot, by how far the door
/// is from its authored pose.
fn turn_door_leaves(doors: Query<&LevelDoor>, mut leaves: Query<(&DoorLeaf, &mut Transform)>) {
    if doors.is_empty() {
        return;
    }
    for (leaf, mut t) in &mut leaves {
        let Some(d) = doors.iter().find(|d| d.index as usize == leaf.index) else { continue };
        let turn = Quat::from_rotation_y((d.state.angle_deg - leaf.ajar_deg).to_radians());
        let want = Transform { rotation: turn * leaf.rest.rotation, ..leaf.rest };
        if *t != want {
            *t = want;
        }
    }
}

/// The knife models lying in the world: one drawn per pick-up, gone with it.
#[derive(Component)]
struct PickupLook(Entity);

fn draw_pickups(
    mut commands: Commands,
    server: Res<AssetServer>,
    added: Query<(Entity, &WorldPickup), Added<WorldPickup>>,
    live: Query<(), With<WorldPickup>>,
    looks: Query<(Entity, &PickupLook)>,
) {
    for (e, p) in &added {
        let path = match p.0.kind {
            PickupKind::Knife => "models/weapons/knife/knife_throw_ground.glb",
        };
        commands.spawn((
            Name::new("Knife on the ground"),
            PickupLook(e),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_translation(p.0.pos).with_rotation(Quat::from_rotation_y(p.0.yaw)),
            Visibility::Inherited,
            DespawnOnExit(AppState::InGame),
        ));
    }
    for (look, of) in &looks {
        if !live.contains(of.0) {
            commands.entity(look).despawn();
        }
    }
}

/// What F would do for our player now, for the HUD.
#[allow(clippy::type_complexity)]
fn find_prompt(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    control: Res<crate::client::LocalControl>,
    me: Query<(&PlayerMove, &PlayerItems, Option<&Vitals>), With<Controlled>>,
    doors: Query<&LevelDoor>,
    pickups: Query<&WorldPickup>,
    mut out: ResMut<InteractPrompt>,
) {
    let want = (|| {
        let level = level.as_ref()?;
        let (mv, items, v) = me.iter().next()?;
        if v.is_some_and(|v| v.health.dead) {
            return None;
        }
        let all: Vec<LevelDoor> = doors.iter().copied().collect();
        let states = door_states(level, &all);
        let pairs: Vec<(&vetf_sim::interact::DoorSpec, DoorState)> = level.doors.iter().zip(states).collect();
        let items_on_ground: Vec<GroundItem> = pickups.iter().map(|p| p.0).collect();
        let room = knife_room(&data, items);
        let eye = mv.0.eye_pos();
        let dir = vetf_sim::input::view_dir(control.yaw, control.pitch);
        let t = target(&data.interact, &pairs, &items_on_ground, eye, dir, |_| room)?;
        Some(prompt(t, &pairs))
    })();
    if out.0 != want {
        out.0 = want;
    }
}
