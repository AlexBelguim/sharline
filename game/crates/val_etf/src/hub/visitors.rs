//! Friends in the host's ship (LAYOUT.md section 4b, DIRECTION_LOG 23): a match's lobby is the host's ship. Every
//! player of the lobby walks it; everyone sees the others there as Rain.
//!
//! - **Whose ship:** while the match is in `MatchPhase::Lobby` the ship shows ([`super::ShipView`]) instead of the
//!   map (which is loaded underneath, on its own layer): every ship is Rain's, so it is the same greybox or glb for
//!   everyone. LEAVE puts you back in your own ship's pilot seat (the boot view).
//! - **Boarding:** the host sits in the pilot seat; each guest stands on a guest pad, `SPAWN_PAD_<n>` by the guests'
//!   order ([`visitor_pad`]: eight pads, then a second wave on the same pads).
//! - **Walking:** everyone walks with the hub's controller (walk and sprint) against the ship's collision; players do
//!   not collide. Stations open the match's own screens (`player::use_station_in_lobby`): the pilot console the lobby
//!   (START MATCH is the host's; guests READY), comms FRIENDS, the log HISTORY, the locker the Loadout, the bunk
//!   Settings; ESC opens the lobby. The pilot seat is `host_only`.
//! - **Netcode, on the lobby's own connection:** each client sends its [`ShipPoseUpdate`] (feet, facing, seat) at
//!   `visitors.send_hz` on the unreliable [`PoseChannel`]; the host puts it on that player as [`ShipPose`], replicated
//!   to everyone; each client eases the others' bodies toward it.
//! - **START MATCH:** the ship goes and everyone launches together, each in their own pod (`pod.rs`), the map already
//!   loaded.
//! - While the ship shows in a lobby, the match's own UI (HUD, minimap, scoreboard) is hidden and the match takes no
//!   input (`client::gather_input`).
//!
//! Not yet: the hatch climb and its sound, callsign tags over the guests, one player per sit spot.

use super::data::HubData;
use super::player::{HubPlayer, HubView};
use super::{SHIP_LAYER, ShipScene, ShipView};
use crate::AppState;
use crate::screens::ScreenRoot;
use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use lightyear::prelude::client::Client;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::{Controlled, MessageReceiver, MessageSender};
use vetf_net::{MatchPhase, MatchState, PlayerId, PlayerInfo, PoseChannel, ShipPose, ShipPoseUpdate};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (send_pose, draw_visitors, hide_match_ui).after(super::HubSet::Camera).run_if(in_state(AppState::InGame)),
    )
    .add_systems(Update, receive_poses.run_if(crate::server::is_hosting));
}

/// Where guest `k` (0-based, in the guests' order) appears: (pad index, delay in seconds). `None` without pads.
pub fn visitor_pad(k: usize, pads: usize, second_wave_s: f32) -> Option<(usize, f32)> {
    (pads > 0).then(|| (k % pads, (k / pads) as f32 * second_wave_s))
}

/// This player's pose in the ship, for the others.
pub fn my_pose(player: &HubPlayer) -> ShipPose {
    let seat = match player.view {
        HubView::Seated(s) => u8::try_from(s).ok(),
        HubView::Walking => None,
    };
    ShipPose { pos: player.mv.pos, yaw: player.yaw, seat }
}

/// A visitor's body moves toward its pose: `rate` per second (a smooth follow between the updates).
pub fn follow(shown: Vec3, target: Vec3, rate: f32, dt: f32) -> Vec3 {
    let k = 1.0 - (-rate * dt).exp();
    if shown.distance(target) > 4.0 { target } else { shown.lerp(target, k) }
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

/// The host: each player's newest pose on their player, for everyone (in the lobby only).
fn receive_poses(
    mut links: Query<(Entity, &mut MessageReceiver<ShipPoseUpdate>), With<ClientOf>>,
    players: Query<(Entity, &crate::server::ServerPlayer)>,
    matches: Query<&MatchState>,
    mut commands: Commands,
) {
    let lobby = matches.iter().any(|m| m.phase == MatchPhase::Lobby);
    for (link, mut rx) in &mut links {
        let Some(ShipPoseUpdate(pose)) = rx.receive().last() else { continue };
        if !lobby || !pose.pos.is_finite() || !pose.yaw.is_finite() {
            continue;
        }
        if let Some((player, _)) = players.iter().find(|(_, p)| p.link == link) {
            commands.entity(player).insert(pose);
        }
    }
}

/// A visitor drawn in the ship (its player's entity).
#[derive(Component)]
struct VisitorBody(Entity);

/// The others in the ship: Rain (a capsule without her model) at their pose, eased between updates.
#[allow(clippy::too_many_arguments)]
fn draw_visitors(
    view: Res<ShipView>,
    time: Res<Time>,
    hub: Res<HubData>,
    others: Query<(Entity, &ShipPose, &PlayerInfo), (With<PlayerId>, Without<Controlled>)>,
    mut bodies: Query<(Entity, &VisitorBody, &mut Transform)>,
    model: Option<Res<crate::render::rain::RainModel>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if !view.lobby {
        for (e, ..) in &bodies {
            commands.entity(e).try_despawn();
        }
        return;
    }
    let dt = time.delta_secs();
    for (e, body, mut t) in &mut bodies {
        let Ok((_, pose, _)) = others.get(body.0) else {
            commands.entity(e).try_despawn();
            continue;
        };
        t.translation = follow(t.translation, pose.pos, hub.visitors.follow_rate, dt);
        t.rotation = t.rotation.slerp(Quat::from_rotation_y(pose.yaw), (hub.visitors.follow_rate * dt).min(1.0));
    }
    for (player, pose, info) in &others {
        if info.bot || bodies.iter().any(|(_, b, _)| b.0 == player) {
            continue;
        }
        let at = Transform::from_translation(pose.pos).with_rotation(Quat::from_rotation_y(pose.yaw));
        let body = commands
            .spawn((
                Name::new(format!("visitor {}", info.name)),
                VisitorBody(player),
                ShipScene,
                at,
                Visibility::default(),
                Propagate(RenderLayers::layer(SHIP_LAYER)),
            ))
            .id();
        match model.as_deref().filter(|m| m.usable()) {
            // Her scene faces -Z under the body (the sim's yaw 0), like every other body.
            Some(m) => {
                commands.spawn((
                    WorldAssetRoot(m.scene()),
                    Transform::from_rotation(crate::weapon_models::face_ahead()),
                    Visibility::default(),
                    ChildOf(body),
                ));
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

/// The match's own UI hidden while the lobby is in the ship (put back as it was when the ship goes).
#[derive(Component)]
struct HiddenForShip(Visibility);

#[allow(clippy::type_complexity)]
fn hide_match_ui(
    view: Res<ShipView>,
    mut roots: Query<
        (Entity, &DespawnOnExit<AppState>, &mut Visibility, Option<&HiddenForShip>),
        (With<Node>, Without<ChildOf>, Without<ScreenRoot>),
    >,
    mut commands: Commands,
) {
    for (e, scope, mut vis, hidden) in &mut roots {
        if scope.0 != AppState::InGame {
            continue;
        }
        match (view.lobby, hidden) {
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

    /// Our pose: the feet and facing walking; the seat when sitting.
    #[test]
    fn my_pose_carries_the_seat() {
        let mut p = HubPlayer::seated(3);
        assert_eq!(my_pose(&p).seat, Some(3));
        p.view = HubView::Walking;
        p.mv = MoveState::spawn(Vec3::new(1.0, 0.0, -9.0), 0.0);
        p.yaw = 1.5;
        assert_eq!(my_pose(&p), ShipPose { pos: Vec3::new(1.0, 0.0, -9.0), yaw: 1.5, seat: None });
    }

    /// A body eases toward its pose and snaps across a jump (a teleport, a sit).
    #[test]
    fn bodies_follow_their_poses() {
        let a = follow(Vec3::ZERO, Vec3::X, 12.0, 1.0 / 60.0);
        assert!(a.x > 0.1 && a.x < 0.3, "{a}");
        assert_eq!(follow(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), 12.0, 1.0 / 60.0).x, 10.0);
    }
}
