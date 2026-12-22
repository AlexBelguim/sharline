//! F to interact in a match (weapon slots round, DESIGN_DELTAS.md section 66; the rules are `vetf_sim::interact`).
//!
//! - **The host** ([`host_interact`], in its resolve chain after the throwables): one replicated [`LevelDoor`] per door
//!   of the level, each player's F press ([`InteractPressed`], from the authoritative step) on what it reaches (a door
//!   swings, a pick-up is taken), walking over pick-ups, the knives that came to rest ([`HostPickups::landed`]) as
//!   replicated [`WorldPickup`]s, their ageing out, and the doors turning (never into a player). First come, first
//!   served: the presses are taken in the order they came in, then everyone else standing on something.
//! - **Every client** (the host's own too): the doors' collision posed from the replicated states (so prediction moves
//!   against the doors where the host has them), the doors' drawn leaves turned with them, the knives lying around
//!   drawn, and the HUD's prompt ([`InteractPrompt`]: "F  Open door", "F  Pick up link spike").
//! - **Locked roll-up doors and keys** (DESIGN_DELTAS.md section 76): on the extraction map the host lays the raid's
//!   keys on their containers (`loot.ron`: the storage office's key cabinet and floor safe) as pick-ups that never age
//!   out; a player who takes one holds it ([`vetf_sim::items::ItemState::keys`]) until they die, then it drops where
//!   they fell. F on a locked door moves it only for its key's holder. A roll-up door's drawn curtain (its
//!   `DOOR-<unit>_*` kit nodes) rolls up into its drum with the door's state, as its collision does.

use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::is_hosting;
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::interact::{
    DoorMotion, DoorState, GroundItem, PickupKind, Seeker, Target, age_pickups, box_cuts, may_operate, prompt,
    room_for, take_pickups, target,
};
use vetf_sim::loot::LootFile;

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
                (
                    pose_doors,
                    turn_door_leaves,
                    tag_door_leaves,
                    tag_rollup_leaves,
                    raise_rollup_leaves,
                    draw_pickups,
                    find_prompt,
                )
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
    /// Link spikes that came to rest this tick (`throwables::host_step`): kind, point, heading and tip.
    pub landed: Vec<(PickupKind, Vec3, f32, Vec3)>,
    next: u32,
    entities: HashMap<u32, Entity>,
    /// The level and match phase they belong to: a new map or phase clears them (and puts the doors back).
    key: Option<(String, Option<MatchPhase>)>,
    /// How many times the level's loot was laid out (the seed of its rolls).
    raids: u64,
}

impl HostPickups {
    /// Lay a pick-up in the world: the host's list and a replicated entity.
    fn lay(&mut self, commands: &mut Commands, kind: PickupKind, pos: Vec3, yaw: f32, tip: Vec3) {
        self.next = self.next.wrapping_add(1);
        let item = GroundItem { id: self.next, kind, pos, yaw, tip, age_s: 0.0 };
        self.items.push(item);
        let e = commands
            .spawn((
                Name::new(format!("Pick-up {}", item.id)),
                WorldPickup(item),
                Replicate::to_clients(NetworkTarget::All),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        self.entities.insert(item.id, e);
    }

    /// Lay key `k` (a `loot.ron` key's index) at `pos` (the raid's key items: `crate::raid`).
    pub(crate) fn lay_key(&mut self, commands: &mut Commands, k: u8, pos: Vec3, yaw: f32) {
        self.lay(commands, PickupKind::Key(k), pos, yaw, Vec3::ZERO);
    }

    /// How many times the pick-ups were laid out afresh (a new map or phase).
    pub(crate) fn generation(&self) -> u64 {
        self.raids
    }
}

/// The raid's keys on the extraction map: where the level's loot spots' containers hold one (`loot.ron`), each laid
/// on its container ([`LootFile::rest_point`]).
fn level_keys(
    data: &vetf_sim::GameData,
    level: &vetf_sim::level::Level,
    map: &vetf_sim::maps::extraction::ExtractionMap,
    seed: u64,
) -> Vec<(u8, Vec3)> {
    let p = &map.placements;
    let spots: Vec<vetf_sim::build_mode::LootSpot> =
        p.loot_spots.iter().filter(|s| s.mode == "all" || s.mode == "extraction").cloned().collect();
    data.loot
        .keys_in(&spots, seed)
        .into_iter()
        .map(|(k, i)| {
            let at = vetf_sim::build_mode::collision::design_to_bevy(spots[i].position, p.origin);
            (k, LootFile::rest_point(&level.world, Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32)))
        })
        .collect()
}

fn forget_host_pickups(mut pickups: ResMut<HostPickups>) {
    *pickups = HostPickups::default();
}

/// The F prompt this frame ("Open door", "Pick up knife"), `None` for nothing in reach. The HUD draws it with the
/// Interact key.
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct InteractPrompt(pub Option<String>);

/// What F reaches among the doors and pick-ups for a player at `eye` looking along `dir`, and how far: the loot
/// (`world_loot`) weighs its own targets against it.
pub(crate) fn door_or_pickup_reach(
    data: &vetf_sim::GameData,
    level: &vetf_sim::level::Level,
    doors: &[LevelDoor],
    pickups: &[GroundItem],
    items: &PlayerItems,
    eye: Vec3,
    dir: Vec3,
) -> Option<f32> {
    let states = door_states(level, doors);
    let pairs: Vec<(&vetf_sim::interact::DoorSpec, DoorState)> = level.doors.iter().zip(states).collect();
    let (room, keys) = (knife_room(data, items), items.0.keys);
    let t = target(&data.interact, &pairs, pickups, eye, dir, |k| room_for(k, room, keys))?;
    vetf_sim::interact::target_distance(&data.interact, t, &pairs, pickups, eye, dir)
}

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
    extraction: Option<Res<crate::extraction::CurrentExtraction>>,
    loot_claims: Res<crate::world_loot::host::LootClaims>,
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
        let raids = pickups.raids.wrapping_add(1);
        *pickups = HostPickups { key: Some(key), raids, ..default() };
        pickups.landed = keep_landed;
        for (_, mut d) in &mut doors {
            if let Some(spec) = level.doors.get(d.index as usize) {
                d.state = DoorState::authored(spec);
            }
        }
        // The raid's keys, on their containers.
        if let Some(map) = extraction.as_ref().filter(|_| crate::extraction::is_extraction(&level.name)) {
            for (k, pos) in level_keys(&data, &level, &map.0, raids) {
                pickups.lay(&mut commands, PickupKind::Key(k), pos, k as f32 * 1.7, Vec3::ZERO);
            }
        }
        for (_, _, _, _, _, mut items) in &mut players {
            items.0.keys = 0;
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
        // A press the loot took (a container or an item nearer than any door or pick-up).
        if v.health.dead || pressed.contains(&e) || loot_claims.0.contains(&e) {
            continue;
        }
        pressed.push(e);
        let (eye, dir) = (mv.0.eye_pos(), vetf_sim::input::view_dir(look.yaw, look.pitch));
        let pairs: Vec<(&vetf_sim::interact::DoorSpec, DoorState)> =
            states.iter().filter_map(|(_, d)| Some((level.doors.get(d.index as usize)?, d.state))).collect();
        let (room, keys) = (knife_room(&data, items), items.0.keys);
        match target(spec, &pairs, &pickups.items, eye, dir, |k| room_for(k, room, keys)) {
            Some(Target::Door(i)) => {
                let index = states[i].1.index as usize;
                // A locked door moves only for the holder of its key.
                if may_operate(&level.doors[index], keys, &data.loot.keys) {
                    states[i].1.state.toggle(&level.doors[index]);
                }
            }
            Some(Target::Pickup(..)) => {
                seekers.push(Seeker { player: id.0, feet: mv.0.pos, eye, dir, pressed: true, knife_room: room, keys })
            }
            None => {}
        }
    }
    // The dead let go of their keys: they drop where they fell.
    let mut dropped: Vec<(PickupKind, Vec3, f32)> = Vec::new();
    for (_, _, mv, look, v, mut items) in &mut players {
        if v.health.dead && items.0.keys != 0 {
            for (n, k) in items.0.take_keys().into_iter().enumerate() {
                let at = mv.0.pos + Quat::from_rotation_y(look.yaw + n as f32 * 1.3) * Vec3::new(0.0, 0.0, -0.35);
                dropped.push((PickupKind::Key(k), at, look.yaw + n as f32));
            }
        }
    }
    for (kind, pos, yaw) in dropped {
        pickups.lay(&mut commands, kind, LootFile::rest_point(&level.world, pos + Vec3::Y * 0.3), yaw, Vec3::ZERO);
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
            keys: items.0.keys,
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
                PickupKind::Key(k) => it.0.give_key(k),
            }
        }
    }
    // The knives that came to rest this tick lie there now.
    for (kind, pos, yaw, tip) in std::mem::take(&mut pickups.landed) {
        pickups.lay(&mut commands, kind, pos, yaw, tip);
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
    mut fresh: crate::new_names::NewNames,
) {
    if !fresh.any() {
        return;
    }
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

/// A roll-up door's drawn curtain: one `DOOR-<unit>_+00_+00_<material>` node of the extraction kit (curtain, rail,
/// handle, lock), its exported place, the door it belongs to.
#[derive(Component, Debug, Clone, Copy)]
pub struct RollupLeaf {
    pub index: usize,
    pub rest: Transform,
}

/// Find each roll-up door's nodes in the drawn kit once its scene is in: a node named `<door node>_...` whose parent
/// is not one (the mesh primitives under it carry the same name).
fn tag_rollup_leaves(
    level: Option<Res<CurrentLevel>>,
    nodes: Query<(Entity, &Name, &Transform, Option<&ChildOf>), (Added<Name>, Without<RollupLeaf>)>,
    names: Query<&Name>,
    mut commands: Commands,
    mut fresh: crate::new_names::NewNames,
) {
    if !fresh.any() {
        return;
    }
    let Some(level) = level else { return };
    if !level.doors.iter().any(|d| d.motion == DoorMotion::Lift) {
        return;
    }
    let door_of = |name: &str| {
        level.doors.iter().position(|d| {
            d.motion == DoorMotion::Lift && name.strip_prefix(d.node.as_str()).is_some_and(|rest| rest.starts_with('_'))
        })
    };
    for (e, name, t, parent) in &nodes {
        if !name.as_str().starts_with("DOOR-") {
            continue;
        }
        let Some(index) = door_of(name.as_str()) else { continue };
        let parent_is_part =
            parent.and_then(|p| names.get(p.parent()).ok()).is_some_and(|n| door_of(n.as_str()).is_some());
        if !parent_is_part {
            commands.entity(e).insert(RollupLeaf { index, rest: *t });
        }
    }
}

/// Roll each drawn curtain up into its drum with its door: scaled toward the drum by the same fraction its collision
/// keeps ([`vetf_sim::interact::DoorSpec::lift_scale`]).
fn raise_rollup_leaves(
    level: Option<Res<CurrentLevel>>,
    doors: Query<&LevelDoor>,
    mut leaves: Query<(&RollupLeaf, &mut Transform)>,
) {
    let Some(level) = level else { return };
    for (leaf, mut t) in &mut leaves {
        let Some(spec) = level.doors.get(leaf.index) else { continue };
        let at = doors.iter().find(|d| d.index as usize == leaf.index).map_or(spec.ajar_deg, |d| d.state.angle_deg);
        let (top, s) = spec.lift_scale(at);
        let m = Mat4::from_translation(Vec3::Y * top * (1.0 - s))
            * Mat4::from_scale(Vec3::new(1.0, s, 1.0))
            * leaf.rest.to_matrix();
        let want = Transform::from_matrix(m);
        if !t.translation.abs_diff_eq(want.translation, 1e-4) || !t.scale.abs_diff_eq(want.scale, 1e-5) {
            *t = want;
        }
    }
}

/// The knife models lying in the world: one drawn per pick-up, gone with it.
#[derive(Component)]
struct PickupLook(Entity);

/// A key lying in the world: a bright fob on a ring with the key, made here (no model yet).
#[derive(Default)]
struct KeyLook {
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)>,
}

#[allow(clippy::too_many_arguments)]
fn draw_pickups(
    mut commands: Commands,
    server: Res<AssetServer>,
    added: Query<(Entity, &WorldPickup), Added<WorldPickup>>,
    live: Query<(), With<WorldPickup>>,
    looks: Query<(Entity, &PickupLook)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut key_look: Local<KeyLook>,
) {
    for (e, p) in &added {
        let place = Transform::from_translation(p.0.pos).with_rotation(Quat::from_rotation_y(p.0.yaw));
        match p.0.kind {
            PickupKind::Knife => {
                // Standing in a wall or a floor by its point, or lying on its side.
                let (model, place) = match p.0.tip.try_normalize() {
                    Some(tip) => (
                        crate::render::throw_fx::SPIKE_FLIGHT,
                        place.with_rotation(crate::render::throw_fx::knife_rotation(tip, 0.0)),
                    ),
                    None => (crate::render::throw_fx::SPIKE_GROUND, place),
                };
                commands.spawn((
                    Name::new("Link spike on the ground"),
                    PickupLook(e),
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(model))),
                    place,
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
            }
            PickupKind::Key(_) => {
                if key_look.parts.is_empty() {
                    let fob = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.95, 0.42, 0.08),
                        emissive: LinearRgba::rgb(0.9, 0.3, 0.04) * 1.5,
                        perceptual_roughness: 0.6,
                        ..default()
                    });
                    let steel = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.78, 0.76, 0.7),
                        metallic: 0.9,
                        perceptual_roughness: 0.35,
                        ..default()
                    });
                    key_look.parts = vec![
                        (meshes.add(Cuboid::new(0.08, 0.014, 0.045)), fob, Transform::from_xyz(0.0, 0.007, 0.0)),
                        (meshes.add(Torus::new(0.012, 0.018)), steel.clone(), Transform::from_xyz(0.055, 0.004, 0.0)),
                        (meshes.add(Cuboid::new(0.06, 0.004, 0.015)), steel, Transform::from_xyz(0.1, 0.002, 0.01)),
                    ];
                }
                commands
                    .spawn((
                        Name::new("Key on the ground"),
                        PickupLook(e),
                        place,
                        Visibility::Inherited,
                        DespawnOnExit(AppState::InGame),
                    ))
                    .with_children(|c| {
                        for (mesh, material, t) in &key_look.parts {
                            c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), *t));
                        }
                    });
            }
        }
    }
    for (look, of) in &looks {
        if !live.contains(of.0) {
            commands.entity(look).despawn();
        }
    }
}

/// What F would do for our player now, for the HUD: the door or pick-up in reach, or the loot (`world_loot::draw`) when
/// that is nearer.
#[allow(clippy::type_complexity)]
pub(crate) fn find_prompt(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    control: Res<crate::client::LocalControl>,
    me: Query<(&PlayerMove, &PlayerItems, Option<&Vitals>), With<Controlled>>,
    doors: Query<&LevelDoor>,
    pickups: Query<&WorldPickup>,
    mut out: ResMut<InteractPrompt>,
    loot: Res<crate::world_loot::draw::LootPrompt>,
) {
    let mut dist = None;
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
        let (room, keys) = (knife_room(&data, items), items.0.keys);
        let eye = mv.0.eye_pos();
        let dir = vetf_sim::input::view_dir(control.yaw, control.pitch);
        let t = target(&data.interact, &pairs, &items_on_ground, eye, dir, |k| room_for(k, room, keys))?;
        dist = vetf_sim::interact::target_distance(&data.interact, t, &pairs, &items_on_ground, eye, dir);
        Some(prompt(t, &pairs, keys, &data.loot.keys))
    })();
    let want = match &loot.0 {
        Some((text, d)) if dist.is_none_or(|o| *d <= o) => Some(text.clone()),
        _ => want,
    };
    if out.0 != want {
        out.0 = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The extraction map's raid keys (DESIGN_DELTAS 76): the four locked storage units' keys, laid on the office's key
    /// cabinet and floor safe in the manager's office, whatever the raid's seed.
    #[test]
    fn the_extraction_map_lays_the_four_unit_keys_on_their_containers() {
        let data = vetf_sim::GameData::embedded();
        let map = vetf_sim::maps::extraction::load(crate::config::assets_root()).expect("the extraction map loads");
        for seed in [1, 2, 77] {
            let keys = level_keys(&data, &map.level, &map, seed);
            let mut ids: Vec<u8> = keys.iter().map(|(k, _)| *k).collect();
            ids.sort();
            assert_eq!(ids, vec![0, 1, 2, 3]);
            for (_, p) in keys {
                // the manager's office: design x 1119..1125, y 768.6..774 (Bevy z = -y), above its floor (+3.65)
                assert!((1119.0..1125.5).contains(&p.x) && (-774.0..-768.0).contains(&p.z), "{p}");
                assert!(p.y > 4.0, "on its container: {p}");
            }
        }
    }
}
