//! Friends in the host's ship (LAYOUT.md section 4b, DIRECTION_LOG 23): a match's lobby is the host's ship. Every
//! player of the lobby walks it; everyone sees the others there as Rain.
//!
//! - **Whose ship:** while the match is in `MatchPhase::Lobby` the ship shows ([`super::ShipView`]) instead of the
//!   map (which is loaded underneath, on its own layer): every ship is Rain's, so it is the same greybox or glb for
//!   everyone. LEAVE puts you back in your own ship's pilot seat (the boot view).
//! - **Boarding:** the host sits in the pilot seat; each guest stands on a guest pad, `SPAWN_PAD_<n>` by the guests'
//!   order ([`visitor_pad`]: eight pads, then a second wave on the same pads). The host's bots stand on the pads no
//!   guest has ([`bot_pads`]).
//! - **Walking:** everyone walks with the hub's controller (walk and sprint) against the ship's collision; players do
//!   not collide. Stations open the match's own screens (`player::use_station_in_lobby`): the pilot console the lobby
//!   (START MATCH is the host's; guests READY), comms FRIENDS, the log HISTORY, the locker the Loadout, the bunk
//!   Settings; ESC opens the lobby. The pilot seat is `host_only`.
//! - **One player per sit spot, one shooter on the practice lane:** the host gives a seat or the lane's gun to the
//!   first who claims it ([`granted`]); a spot or gun someone holds shows no F prompt ([`TakenStations`]), and a player
//!   who took it at the same moment as someone the host served first gives it up again.
//! - **Netcode, on the lobby's own connection:** each client sends its [`ShipPoseUpdate`] (feet, facing, seat) at
//!   `visitors.send_hz` on the unreliable [`PoseChannel`] (and whether it holds the lane's gun); the host puts it on that player as [`ShipPose`], replicated
//!   to everyone; each client eases the others' bodies toward it.
//! - **Drawn:** Rain (a capsule without her model) playing one clip of hers at a time ([`visitor_clip`]): standing,
//!   walking, sprinting, and at a sit spot her crouch (rain.glb has no sit clip yet) a little in front of the seat.
//!   Over each one floats her callsign tag, while the ship hides nothing of it.
//! - **START MATCH:** the ship goes and everyone launches together, each in their own pod (`pod.rs`), the map already
//!   loaded.
//! - While the ship shows in a lobby, the match's own UI (HUD, minimap, scoreboard) is hidden and the match takes no
//!   input (`client::gather_input`).

use super::data::{HubData, VisitorSpec};
use super::greybox::ShipSockets;
use super::player::{HubPlayer, HubView, ShipLevel};
use super::ship::ShipCamera;
use super::{SHIP_LAYER, ShipScene, ShipView};
use crate::AppState;
use crate::config::Data;
use crate::render::rain::{BodyModels, Clip, LODS, PlayerAnimData, RIG_ROOT, frame_model, rig_key};
use crate::screens::{ScreenRoot, Screens};
use crate::ui_kit::*;
use bevy::animation::transition::AnimationTransitions;
use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use lightyear::prelude::client::Client;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::{Controlled, MessageReceiver, MessageSender};
use std::time::Duration;
use vetf_net::{MatchPhase, MatchState, PlayerId, PlayerInfo, PlayerLoadout, PoseChannel, ShipPose, ShipPoseUpdate};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<TakenStations>()
        .add_systems(Update, take_seats.in_set(super::HubSet::Scene).after(super::ShipEdges))
        .add_systems(
            Update,
            (send_pose, (draw_visitors, animate_visitors, place_tags).chain(), hide_match_ui)
                .after(super::HubSet::Camera)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(Update, (receive_poses, place_bots).run_if(crate::server::is_hosting));
}

/// Where guest `k` (0-based, in the guests' order) appears: (pad index, delay in seconds). `None` without pads.
pub fn visitor_pad(k: usize, pads: usize, second_wave_s: f32) -> Option<(usize, f32)> {
    (pads > 0).then(|| (k % pads, (k / pads) as f32 * second_wave_s))
}

/// The pads the host's bots stand on in the lobby's ship: the pads no guest stands on (in pad order), then round the
/// pads again (players do not collide, so a shared pad never blocks).
pub fn bot_pads(guest_pads: &[usize], bots: usize, pads: usize) -> Vec<usize> {
    if pads == 0 {
        return Vec::new();
    }
    let free: Vec<usize> = (0..pads).filter(|p| !guest_pads.contains(p)).collect();
    (0..bots).map(|j| free.get(j).copied().unwrap_or_else(|| (j - free.len()) % pads)).collect()
}

/// This player's pose in the ship, for the others.
pub fn my_pose(player: &HubPlayer) -> ShipPose {
    let seat = match player.view {
        HubView::Seated(s) => u8::try_from(s).ok(),
        HubView::Walking => None,
    };
    ShipPose { pos: player.mv.pos, yaw: player.yaw, seat, gun: player.gun }
}

/// The host keeps one player per sit spot (and one on the lane's gun): `me` gets the spot it claims unless another
/// player holds it (`held`: player and spot).
pub fn granted<T: PartialEq, S: PartialEq>(claim: Option<S>, me: &T, held: &[(T, S)]) -> Option<S> {
    claim.filter(|s| !held.iter().any(|(who, h)| who != me && h == s))
}

/// A visitor's body moves toward its pose: `rate` per second (a smooth follow between the updates).
pub fn follow(shown: Vec3, target: Vec3, rate: f32, dt: f32) -> Vec3 {
    let k = 1.0 - (-rate * dt).exp();
    if shown.distance(target) > 4.0 { target } else { shown.lerp(target, k) }
}

/// The clip a visitor plays and how fast (its own rate times this): her crouch at a sit spot, else by how fast her
/// body moves.
pub fn visitor_clip(seated: bool, speed: f32, spec: &VisitorSpec, anim: &PlayerAnimData) -> (Clip, f32) {
    let rate = |own: f32| (speed / own.max(0.1)).clamp(0.5, 1.6);
    if seated {
        (Clip::CrouchIdle, 1.0)
    } else if speed > spec.sprint_anim_mps {
        (Clip::SprintF, rate(anim.loops.sprint_mps))
    } else if speed > spec.move_anim_mps {
        (Clip::JogF, rate(anim.loops.jog_mps))
    } else {
        (Clip::Idle, 1.0)
    }
}

/// Where a visitor's body goes: its feet and facing, or at a sit spot in front of the seat's point, facing its way.
pub fn body_target(pose: &ShipPose, hub: &HubData, sockets: &ShipSockets) -> (Vec3, f32, bool) {
    let seat = pose.seat.and_then(|s| hub.stations.get(s as usize)).and_then(|st| sockets.station(&st.id));
    match seat {
        Some(s) => {
            let f = Vec3::new(s.forward.x, 0.0, s.forward.z).normalize_or(Vec3::Z);
            (Vec3::new(s.pos.x, 0.0, s.pos.z) + f * hub.visitors.seated_forward_m, s.yaw(), true)
        }
        None => (pose.pos, pose.yaw, false),
    }
}

/// Stations other players hold in the lobby's ship (indices into `hub.ron` `stations`): sit spots, and the practice
/// gun's station while someone else holds the gun. No F prompt there.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TakenStations(pub Vec<usize>);

/// The stations the others hold, from their poses: their seats, and the gun's while one holds it.
pub fn taken_stations<'a>(hub: &HubData, others: impl Iterator<Item = &'a ShipPose>) -> Vec<usize> {
    let gun = hub.stations.iter().position(|s| s.gun);
    let mut out: Vec<usize> = Vec::new();
    for p in others {
        out.extend(p.seat.map(usize::from));
        out.extend(gun.filter(|_| p.gun));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The stations the others hold; if the host gave someone else our seat or the gun, we stand up or put it back.
fn take_seats(
    view: Res<ShipView>,
    hub: Res<HubData>,
    sockets: Res<ShipSockets>,
    level: Res<ShipLevel>,
    others: Query<&ShipPose, (With<PlayerId>, Without<Controlled>)>,
    player: Option<ResMut<HubPlayer>>,
    mut taken: ResMut<TakenStations>,
) {
    let now = if view.lobby { taken_stations(&hub, others.iter()) } else { Vec::new() };
    if taken.0 != now {
        taken.0 = now;
    }
    let Some(mut p) = player else { return };
    if let HubView::Seated(s) = p.view
        && taken.0.contains(&s)
    {
        let yaw = super::player::seat_look_yaw(&hub, &sockets, &p, s);
        super::player::stand_up(&hub, &sockets, &level.0, &mut p, s, yaw);
    }
    let gun = hub.stations.iter().position(|s| s.gun);
    if p.gun && gun.is_some_and(|g| taken.0.contains(&g)) {
        p.gun = false;
    }
}

/// Send our pose to the host while the lobby is in the ship (also the host's own, through its local link).
fn send_pose(
    view: Res<ShipView>,
    hub: Res<HubData>,
    time: Res<Time>,
    player: Option<Res<HubPlayer>>,
    mut senders: Query<&mut MessageSender<ShipPoseUpdate>, With<Client>>,
    mut since: Local<f32>,
) {
    let Some(player) = player.filter(|_| view.lobby) else { return };
    *since += time.delta_secs();
    if *since < 1.0 / hub.visitors.send_hz.max(1.0) {
        return;
    }
    *since = 0.0;
    let pose = ShipPoseUpdate(my_pose(&player));
    for mut s in &mut senders {
        s.send::<PoseChannel>(pose);
    }
}

/// The host: each player's newest pose on their player, for everyone (in the lobby only). A seat, or the lane's gun,
/// someone else holds is not given.
fn receive_poses(
    mut links: Query<(Entity, &mut MessageReceiver<ShipPoseUpdate>), With<ClientOf>>,
    players: Query<(Entity, &crate::server::ServerPlayer, Option<&ShipPose>)>,
    matches: Query<&MatchState>,
    mut commands: Commands,
) {
    let lobby = matches.iter().any(|m| m.phase == MatchPhase::Lobby);
    let mut held: Vec<(Entity, u8)> =
        players.iter().filter_map(|(e, _, p)| p.and_then(|p| p.seat).map(|s| (e, s))).collect();
    let mut gun: Vec<(Entity, ())> =
        players.iter().filter(|(.., p)| p.is_some_and(|p| p.gun)).map(|(e, ..)| (e, ())).collect();
    for (link, mut rx) in &mut links {
        let Some(ShipPoseUpdate(mut pose)) = rx.receive().last() else { continue };
        if !lobby || !pose.pos.is_finite() || !pose.yaw.is_finite() {
            continue;
        }
        if let Some((player, ..)) = players.iter().find(|(_, p, _)| p.link == link) {
            pose.seat = granted(pose.seat, &player, &held);
            held.retain(|(e, _)| *e != player);
            held.extend(pose.seat.map(|s| (player, s)));
            pose.gun = granted(pose.gun.then_some(()), &player, &gun).is_some();
            gun.retain(|(e, _)| *e != player);
            if pose.gun {
                gun.push((player, ()));
            }
            commands.entity(player).insert(pose);
        }
    }
}

/// The host: its bots stand on the free guest pads while the lobby is in the ship, facing the nose like the guests.
#[allow(clippy::type_complexity)]
fn place_bots(
    view: Res<ShipView>,
    sockets: Res<ShipSockets>,
    players: Query<(Entity, &PlayerId, &PlayerInfo, Has<Controlled>, Option<&ShipPose>)>,
    mut commands: Commands,
) {
    if !view.lobby {
        return;
    }
    let pads = sockets.spawn_pads();
    let mut humans: Vec<(u64, bool)> =
        players.iter().filter(|(_, _, i, ..)| !i.bot).map(|(_, id, _, me, _)| (id.0, me)).collect();
    humans.sort_by_key(|(id, _)| *id);
    // The guests' pads as each guest picks its own (`player::enter_ship`: by player id, the host's place skipped).
    let guest_pads: Vec<usize> = humans
        .iter()
        .enumerate()
        .filter(|(_, (_, host))| !host)
        .filter_map(|(k, _)| visitor_pad(k, pads.len(), 0.0).map(|(p, _)| p))
        .collect();
    let mut bots: Vec<(Entity, u64, Option<&ShipPose>)> =
        players.iter().filter(|(_, _, i, ..)| i.bot).map(|(e, id, _, _, p)| (e, id.0, p)).collect();
    bots.sort_by_key(|(_, id, _)| *id);
    for ((e, _, old), pad) in bots.iter().zip(bot_pads(&guest_pads, bots.len(), pads.len())) {
        let at = pads[pad];
        let pose = ShipPose { pos: Vec3::new(at.pos.x, 0.0, at.pos.z), yaw: at.yaw(), seat: None, gun: false };
        if *old != Some(&pose) {
            commands.entity(*e).insert(pose);
        }
    }
}

/// A visitor drawn in the ship: its player's entity, its tag, how fast it moves, whether it sits.
#[derive(Component)]
pub(super) struct VisitorBody {
    pub(super) player: Entity,
    tag: Entity,
    speed: f32,
    seated: bool,
}

/// The body under a visitor (their frame's, else Rain): the model, its animation player once its scene is in, and
/// the clip it plays.
#[derive(Component, Default)]
struct VisitorRig {
    model: String,
    anim: Option<Entity>,
    graph: bool,
    clip: Option<Clip>,
}

/// A visitor's callsign tag (screen UI over the ship's view).
#[derive(Component)]
struct VisitorTag;

/// The others in the ship: Rain (a capsule without her model) at their pose, eased between updates, with a tag.
#[allow(clippy::too_many_arguments)]
fn draw_visitors(
    view: Res<ShipView>,
    time: Res<Time>,
    hub: Res<HubData>,
    sockets: Res<ShipSockets>,
    fonts: Res<UiFonts>,
    others: Query<(Entity, &ShipPose, &PlayerInfo, Option<&PlayerLoadout>), (With<PlayerId>, Without<Controlled>)>,
    mut bodies: Query<(Entity, &mut VisitorBody, &mut Transform)>,
    models: Option<Res<BodyModels>>,
    game: Res<Data>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if !view.lobby {
        for (e, body, _) in &bodies {
            commands.entity(e).try_despawn();
            commands.entity(body.tag).try_despawn();
        }
        return;
    }
    let dt = time.delta_secs();
    for (e, mut body, mut t) in &mut bodies {
        let Ok((_, pose, ..)) = others.get(body.player) else {
            commands.entity(e).try_despawn();
            commands.entity(body.tag).try_despawn();
            continue;
        };
        let (to, yaw, seated) = body_target(pose, &hub, &sockets);
        let was = t.translation;
        t.translation = follow(was, to, hub.visitors.follow_rate, dt);
        t.rotation = t.rotation.slerp(Quat::from_rotation_y(yaw), (hub.visitors.follow_rate * dt).min(1.0));
        // How fast she moves on the deck (a snap is not a run), smoothed over a few frames.
        let moved = Vec3::new(t.translation.x - was.x, 0.0, t.translation.z - was.z).length();
        let now = if dt > 0.0 && moved < 1.0 { moved / dt } else { 0.0 };
        body.speed += (now - body.speed) * (1.0 - (-10.0 * dt).exp());
        body.seated = seated;
    }
    for (player, pose, info, loadout) in &others {
        if bodies.iter().any(|(_, b, _)| b.player == player) {
            continue;
        }
        let (pos, yaw, seated) = body_target(pose, &hub, &sockets);
        let tag = spawn_tag(&mut commands, &fonts, &info.name);
        let body = commands
            .spawn((
                Name::new(format!("visitor {}", info.name)),
                VisitorBody { player, tag, speed: 0.0, seated },
                ShipScene,
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
                Propagate(RenderLayers::layer(SHIP_LAYER)),
            ))
            .id();
        match models.as_deref().and_then(|m| m.get(frame_model(&game, loadout))) {
            // The frame's body (else Rain's) faces -Z under the body (the sim's yaw 0), like every other body.
            Some((id, m)) => {
                commands
                    .spawn((
                        VisitorRig { model: id.to_string(), ..default() },
                        WorldAssetRoot(m.scene()),
                        Transform::from_rotation(crate::weapon_models::face_ahead()),
                        Visibility::default(),
                        ChildOf(body),
                    ))
                    .observe(rig_ready);
            }
            None => {
                commands.spawn((
                    Mesh3d(meshes.add(Capsule3d::new(0.3, 1.1))),
                    MeshMaterial3d(materials.add(StandardMaterial::from(Color::srgb(0.85, 0.8, 0.72)))),
                    Transform::from_xyz(0.0, 0.85, 0.0),
                    ChildOf(body),
                ));
            }
        }
    }
}

/// A callsign tag: the name on a dark plate, hidden until placed.
fn spawn_tag(commands: &mut Commands, fonts: &UiFonts, name: &str) -> Entity {
    commands
        .spawn((
            Name::new(format!("tag {name}")),
            VisitorTag,
            ShipScene,
            Pickable::IGNORE,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: px(TAG_W),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(
                Node { padding: UiRect::axes(px(8), px(3)), border_radius: BorderRadius::all(px(3)), ..default() },
                BackgroundColor(black(0.5)),
                children![fonts.text(name.to_string(), Face::Display, 700, 13.0, TEXT_HI, 0.08)],
            )],
        ))
        .id()
}

/// The tag's box width (its plate is centred in it) and height above its point.
const TAG_W: f32 = 240.0;
const TAG_LIFT: f32 = 24.0;

/// Her scene is in: her animation player, and only her full mesh (the lighter one is for far away in a match).
fn rig_ready(
    ready: On<WorldInstanceReady>,
    tree: Query<&Children>,
    names: Query<&Name>,
    mut rigs: Query<&mut VisitorRig>,
    mut commands: Commands,
) {
    let root = ready.entity;
    let Ok(mut rig) = rigs.get_mut(root) else { return };
    for e in tree.iter_descendants(root) {
        match names.get(e).map(|n| rig_key(n.as_str())) {
            Ok(RIG_ROOT) => rig.anim = Some(e),
            Ok(n) if n == LODS[1] => {
                commands.entity(e).insert(Visibility::Hidden);
            }
            _ => {}
        }
    }
}

/// Each visitor plays one clip of hers: her crouch at a sit spot, else standing, walking or sprinting as her body
/// moves (a short cross-fade between).
fn animate_visitors(
    hub: Res<HubData>,
    anim_data: Res<PlayerAnimData>,
    models: Option<Res<BodyModels>>,
    bodies: Query<&VisitorBody>,
    mut rigs: Query<(&mut VisitorRig, &ChildOf)>,
    mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut commands: Commands,
) {
    let Some(models) = models else { return };
    for (mut rig, child_of) in &mut rigs {
        let (Some(anim), Ok(body)) = (rig.anim, bodies.get(child_of.parent())) else { continue };
        let (clip, rate) = visitor_clip(body.seated, body.speed, &hub.visitors, &anim_data);
        // The clip from the visitor's own body (its clips target its own rig).
        let Some((graph, node)) = models.get(&rig.model).and_then(|(_, m)| m.clip(clip)) else { continue };
        if !rig.graph {
            commands.entity(anim).insert((AnimationGraphHandle(graph), AnimationTransitions::new()));
            rig.graph = true;
            continue;
        }
        let Ok((mut player, Some(mut transitions))) = players.get_mut(anim) else { continue };
        if rig.clip != Some(clip) {
            transitions.play(&mut player, node, Duration::from_millis(200)).repeat();
            rig.clip = Some(clip);
        }
        if let Some(a) = player.animation_mut(node)
            && (a.speed() - rate).abs() > 1e-3
        {
            a.set_speed(rate);
        }
    }
}

/// Each visitor's tag over her head on the view: within `tag_max_m`, in front of the camera, nothing of the ship in
/// between, and no screen open over the ship.
#[allow(clippy::too_many_arguments)]
fn place_tags(
    hub: Res<HubData>,
    level: Res<ShipLevel>,
    screens: Res<Screens>,
    ui_scale: Res<UiScale>,
    cams: Query<(&Camera, &Transform), With<ShipCamera>>,
    bodies: Query<(&VisitorBody, &Transform), Without<ShipCamera>>,
    mut tags: Query<(&mut Node, &mut Visibility), With<VisitorTag>>,
) {
    let Ok((cam, cam_t)) = cams.single() else { return };
    let cam_g = GlobalTransform::from(*cam_t);
    let spec = &hub.visitors;
    for (body, t) in &bodies {
        let Ok((mut node, mut vis)) = tags.get_mut(body.tag) else { continue };
        let head = t.translation + Vec3::Y * spec.tag_height_m;
        let to = head - cam_t.translation;
        let d = to.length();
        let clear =
            d > 1e-3 && level.0.world.raycast(cam_t.translation, to / d, d).is_none_or(|(hit, _)| hit >= d - 0.3);
        let at = (screens.is_empty() && d <= spec.tag_max_m && clear)
            .then(|| cam.world_to_viewport(&cam_g, head).ok())
            .flatten();
        let Some(at) = at else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let s = ui_scale.0.max(0.1);
        let (left, top) = (px(at.x / s - TAG_W * 0.5), px(at.y / s - TAG_LIFT));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

/// The match's own UI hidden while the ship is on screen in a match (its lobby, or the hatch climb before the launch),
/// put back as it was when the ship goes.
#[derive(Component)]
struct HiddenForShip(Visibility);

#[allow(clippy::type_complexity)]
fn hide_match_ui(
    view: Res<ShipView>,
    mut roots: Query<
        (Entity, &DespawnOnExit<AppState>, &mut Visibility, Option<&HiddenForShip>),
        (With<Node>, Without<ChildOf>, Without<ScreenRoot>, Without<ShipScene>),
    >,
    mut commands: Commands,
) {
    for (e, scope, mut vis, hidden) in &mut roots {
        if scope.0 != AppState::InGame {
            continue;
        }
        match (view.shown, hidden) {
            (true, None) => {
                commands.entity(e).insert(HiddenForShip(*vis));
                *vis = Visibility::Hidden;
            }
            (true, Some(_)) if *vis != Visibility::Hidden => *vis = Visibility::Hidden,
            (false, Some(h)) => {
                *vis = h.0;
                commands.entity(e).remove::<HiddenForShip>();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::greybox::Greybox;
    use vetf_sim::movement::MoveState;

    /// Eight pads in the aisle; the 16-player raids take them twice, the second wave a second later.
    #[test]
    fn guests_take_the_pads_in_waves() {
        let hub = HubData::embedded();
        let pads = Greybox::embedded().sockets().spawn_pads();
        assert_eq!(pads.len(), hub.visitors.pads);
        let v = &hub.visitors;
        assert_eq!(visitor_pad(0, v.pads, v.second_wave_s), Some((0, 0.0)));
        assert_eq!(visitor_pad(7, v.pads, v.second_wave_s), Some((7, 0.0)));
        assert_eq!(visitor_pad(8, v.pads, v.second_wave_s), Some((0, v.second_wave_s)));
        assert_eq!(visitor_pad(15, v.pads, v.second_wave_s), Some((7, v.second_wave_s)));
        assert_eq!(visitor_pad(0, 0, 1.0), None);
    }

    /// Bots take the pads no guest stands on, in order, then go round the pads again.
    #[test]
    fn bots_stand_on_the_free_pads() {
        assert_eq!(bot_pads(&[1, 2], 3, 8), vec![0, 3, 4], "the host's own place (pad 0) is free");
        assert_eq!(bot_pads(&[], 2, 8), vec![0, 1]);
        assert_eq!(bot_pads(&[0, 1, 2, 3, 4, 5, 6], 3, 8), vec![7, 0, 1], "full: a second wave");
        assert!(bot_pads(&[], 3, 0).is_empty(), "no pads, no places");
    }

    /// Our pose: the feet and facing walking; the seat when sitting.
    #[test]
    fn my_pose_carries_the_seat() {
        let mut p = HubPlayer::seated(3);
        assert_eq!(my_pose(&p).seat, Some(3));
        p.view = HubView::Walking;
        p.mv = MoveState::spawn(Vec3::new(1.0, 0.0, -9.0), 0.0);
        p.yaw = 1.5;
        assert_eq!(my_pose(&p), ShipPose { pos: Vec3::new(1.0, 0.0, -9.0), yaw: 1.5, seat: None, gun: false });
        p.gun = true;
        assert!(my_pose(&p).gun, "holding the lane's gun");
    }

    /// One player per sit spot: the first claim holds; a player keeps its own seat; a free seat is given. The lane's
    /// gun the same way.
    #[test]
    fn the_host_seats_one_player_per_spot() {
        let held = [(1, 6u8), (2, 7)];
        assert_eq!(granted(Some(6), &3, &held), None, "someone sits there");
        assert_eq!(granted(Some(6), &1, &held), Some(6), "still sitting there");
        assert_eq!(granted(Some(8), &3, &held), Some(8));
        assert_eq!(granted(None, &3, &held), None);
        assert_eq!(granted(Some(()), &3, &[(1, ())]), None, "one shooter at a time");
        assert_eq!(granted(Some(()), &1, &[(1, ())]), Some(()));
    }

    /// The stations the others hold: their seats, and the gun's while one of them holds it.
    #[test]
    fn the_others_hold_seats_and_the_gun() {
        let hub = HubData::embedded();
        let gun = hub.station("range").unwrap();
        let sofa = hub.station("sofa_1").unwrap() as u8;
        let a = ShipPose { seat: Some(sofa), ..default() };
        let b = ShipPose { gun: true, ..default() };
        assert_eq!(taken_stations(&hub, [a, a].iter()), vec![sofa as usize]);
        let mut both = vec![sofa as usize, gun];
        both.sort_unstable();
        assert_eq!(taken_stations(&hub, [a, b].iter()), both);
        assert!(taken_stations(&hub, [ShipPose::default()].iter()).is_empty());
    }

    /// A body eases toward its pose and snaps across a jump (a teleport, a sit).
    #[test]
    fn bodies_follow_their_poses() {
        let a = follow(Vec3::ZERO, Vec3::X, 12.0, 1.0 / 60.0);
        assert!(a.x > 0.1 && a.x < 0.3, "{a}");
        assert_eq!(follow(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), 12.0, 1.0 / 60.0).x, 10.0);
    }

    /// Seated, a visitor is drawn at the seat (a little in front of it), facing its way, whatever her last feet.
    #[test]
    fn a_seated_visitor_is_drawn_at_the_seat() {
        let hub = HubData::embedded();
        let sockets = Greybox::embedded().sockets();
        let sofa = hub.station("sofa_1").unwrap();
        let seat = sockets.station("sofa_1").unwrap();
        let pose = ShipPose { pos: Vec3::new(9.0, 0.0, 9.0), yaw: 0.3, seat: Some(sofa as u8), gun: false };
        let (at, yaw, seated) = body_target(&pose, &hub, &sockets);
        assert!(seated);
        assert!((yaw - seat.yaw()).abs() < 1e-5);
        let floor = Vec3::new(seat.pos.x, 0.0, seat.pos.z);
        assert!((at.distance(floor) - hub.visitors.seated_forward_m).abs() < 1e-4, "{at} by {floor}");
        let walking = ShipPose { seat: None, ..pose };
        assert_eq!(body_target(&walking, &hub, &sockets), (walking.pos, 0.3, false));
    }

    /// Her clip: the crouch at a sit spot, standing still, the jog walking, the sprint past the sprint speed.
    #[test]
    fn visitors_play_the_clip_of_what_they_do() {
        let hub = HubData::embedded();
        let anim = PlayerAnimData::embedded();
        let v = &hub.visitors;
        assert_eq!(visitor_clip(true, 3.0, v, anim).0, Clip::CrouchIdle);
        assert_eq!(visitor_clip(false, 0.1, v, anim).0, Clip::Idle);
        let (clip, rate) = visitor_clip(false, hub.walk.jog_mps, v, anim);
        assert_eq!(clip, Clip::JogF);
        assert!((rate - hub.walk.jog_mps / anim.loops.jog_mps).abs() < 1e-4, "her feet keep pace: {rate}");
        assert_eq!(visitor_clip(false, hub.walk.sprint_mps, v, anim).0, Clip::SprintF);
    }
}
