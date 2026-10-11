//! Rain in her ship (LAYOUT.md sections 3 and 4):
//!
//! - **Boot:** the game opens with Rain in the pilot seat, looking out of the canopy (`BOOT_CAM`), no UI. The mouse
//!   turns her head a little; after `hub.ron` `boot.esc_hint_delay_s` without input a faint ESC hint fades in.
//! - **Walking:** a move key stands her up; she walks and sprints the ship with the match's character controller
//!   (`vetf_sim::movement::step` against the greybox's collision, at `hub.ron` `walk` speeds; no jump, slide or
//!   jetpack, no weapon).
//! - **Stations:** F at a station (its `STATION_<id>` point within the match's F reach and aim cone, `interact.ron`)
//!   opens the console on its tab, or sits (sofa, co-pilot). Sitting at the flight console puts her in the pilot seat.
//! - **The camera** eases over `camera.blend_s` between the boot view, a station's `CAM_<id>` framing and her eye; the
//!   sky camera turns with it.

use super::data::HubData;
use super::greybox::{Fov, ShipSockets, Socket};
use super::route::{ConsoleState, StationUse, aimed_station, ease, esc_hint_alpha};
use super::screens::ShipScreens;
use super::ship::{ShipCamera, SkyCamera};
use super::{HubSet, ShipEdge, ShipEdges, ShipScene, ShipView, ship_shown};
use crate::client::BindDevices;
use crate::config::{Cli, Data};
use crate::net::{Role, Session};
use crate::screens::Screens;
use crate::screens::{CommsTab, Screen, SettingsTab};
use crate::settings::{Action, Settings, rad_per_count};
use crate::ui_kit::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use std::sync::Arc;
use vetf_sim::GameData;
use vetf_sim::input::{Buttons, InputFrame, MAX_PITCH};
use vetf_sim::level::Level;
use vetf_sim::movement::{MoveModifiers, MoveState};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<HubCursor>()
        .init_resource::<CameraBlend>()
        .add_systems(Update, (enter_ship, spawn_overlays, leave_ship).in_set(ShipEdges).after(super::ship::ShipSpawned))
        .add_systems(
            Update,
            (
                control.in_set(HubSet::Input),
                (place_camera, mirror_rain).chain().in_set(HubSet::Camera),
                (esc_hint, interact_prompt).in_set(HubSet::Ui),
            )
                .run_if(ship_shown),
        );
}

/// Where Rain is when the console is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubView {
    /// In a seat station (an index into `hub.ron` `stations`): the boot view in the pilot seat.
    Seated(usize),
    Walking,
}

#[derive(Resource, Debug, Clone)]
pub struct HubPlayer {
    pub view: HubView,
    /// The controller's state (her feet), and her feet a tick ago (the view is drawn between them).
    pub mv: MoveState,
    pub prev: Vec3,
    acc: f32,
    /// Walking: the look (the sim's: yaw 0 looks down -Z, turning left is positive; pitch up is positive).
    pub yaw: f32,
    pub pitch: f32,
    /// Seated: the head turned from the seat's view (yaw, pitch).
    pub head: Vec2,
    /// Seconds without input (the ESC hint).
    pub idle_s: f32,
    /// The station F reaches now.
    pub aimed: Option<usize>,
    /// She holds the practice lane's gun (`practice.rs`).
    pub gun: bool,
}

impl HubPlayer {
    pub fn seated(station: usize) -> Self {
        Self {
            view: HubView::Seated(station),
            mv: MoveState::spawn(Vec3::ZERO, 0.0),
            prev: Vec3::ZERO,
            acc: 0.0,
            yaw: std::f32::consts::PI,
            pitch: 0.0,
            head: Vec2::ZERO,
            idle_s: 0.0,
            aimed: None,
            gun: false,
        }
    }
}

/// The ship as a level for the controller (the greybox's collision).
#[derive(Resource, Clone)]
pub struct ShipLevel(pub Arc<Level>);

/// The match's data with the ship's walk and sprint speeds.
#[derive(Resource, Clone)]
pub struct HubWalkData(pub Arc<GameData>);

/// The hub wants the pointer locked (walking or seated with nothing open); `screens::apply_cursor` reads it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HubCursor(pub bool);

/// The data the controller steps with in the ship: the match's movement at the ship's speeds.
pub fn walk_data(data: &GameData, hub: &HubData) -> GameData {
    let mut d = data.clone();
    d.movement.speed.jog = hub.walk.jog_mps;
    d.movement.speed.sprint = hub.walk.sprint_mps;
    d
}

/// The ship shows: in your own ship (the menu) you are back in the pilot seat with the boot view (the console stays
/// as the menu left it: closed, or open on PLAY to show why a session ended). In a lobby the host sits in the pilot
/// seat; a guest boards and stands on a guest pad (`SPAWN_PAD_*`, by the guests' order: [`super::visitors`]).
#[allow(clippy::too_many_arguments)]
fn enter_ship(
    mut edges: MessageReader<ShipEdge>,
    mut commands: Commands,
    hub: Res<HubData>,
    data: Res<Data>,
    session: Res<Session>,
    sockets: Res<ShipSockets>,
    players: Query<(&vetf_net::PlayerId, &vetf_net::PlayerInfo, Has<lightyear::prelude::Controlled>)>,
    mut blend: ResMut<CameraBlend>,
) {
    let read: Vec<ShipEdge> = edges.read().copied().collect();
    let Some(lobby) = read.iter().find_map(|e| match e {
        ShipEdge::Shown { lobby } => Some(*lobby),
        ShipEdge::Hidden { .. } => None,
    }) else {
        return;
    };
    // One showing straight after another (CREATE LOBBY, LEAVE): the camera moves on from where it was.
    let reshow = read.iter().any(|e| matches!(e, ShipEdge::Hidden { .. }));
    let boot = hub.station(&hub.boot.station).unwrap_or(0);
    let mut player = HubPlayer::seated(boot);
    if lobby && session.role != Role::Host {
        let mut ids: Vec<(u64, bool)> =
            players.iter().filter(|(_, i, _)| !i.bot).map(|(id, _, me)| (id.0, me)).collect();
        ids.sort_by_key(|(id, _)| *id);
        // The guests' order: by player id (the host's own place in it is never a pad's).
        let mine = ids.iter().position(|(_, me)| *me).unwrap_or(ids.len());
        let pads = sockets.spawn_pads();
        if let Some((pad, _)) = super::visitors::visitor_pad(mine, pads.len(), hub.visitors.second_wave_s)
            && let Some(at) = pads.get(pad)
        {
            let feet = Vec3::new(at.pos.x, 0.0, at.pos.z);
            player.view = HubView::Walking;
            player.mv = MoveState::spawn(feet, 0.0);
            player.prev = feet;
            player.yaw = at.yaw();
        }
    }
    commands.insert_resource(player);
    commands.insert_resource(HubWalkData(Arc::new(walk_data(&data, &hub))));
    if !reshow {
        *blend = CameraBlend::default();
    }
}

/// The ship goes: the pointer is the match's again.
fn leave_ship(mut edges: MessageReader<ShipEdge>, mut cursor: ResMut<HubCursor>) {
    if edges.read().any(|e| matches!(e, ShipEdge::Hidden { .. })) {
        cursor.0 = false;
    }
}

/// In a lobby (the host's ship) a station opens the match's own screen for its tab: the pilot console the lobby,
/// comms FRIENDS, the log HISTORY, the locker the Loadout, the bunk Settings.
pub fn lobby_screen(tab: super::route::ConsoleTab) -> Option<Screen> {
    use super::route::ConsoleTab as T;
    match tab {
        T::Play => Some(Screen::Lobby),
        T::Loadout => Some(Screen::Loadout),
        T::Friends => Some(Screen::Comms(CommsTab::Friends)),
        T::History => Some(Screen::Comms(CommsTab::History)),
        T::Settings => Some(Screen::Settings(SettingsTab::Gameplay)),
        T::Quit => None,
    }
}

/// F at a station in a lobby: its screen, and its seat while it is `free` (the pilot seat is the host's: a guest gets
/// the lobby without sitting; one player per sit spot).
pub fn use_station_in_lobby(
    hub: &HubData,
    i: usize,
    player: &mut HubPlayer,
    screens: &mut Screens,
    host: bool,
    free: bool,
) {
    let Some(st) = hub.stations.get(i) else { return };
    if st.gun {
        // One shooter at a time: a gun someone else holds is not on the table.
        player.gun = !player.gun && free;
        return;
    }
    if st.sit && free && (host || !st.host_only) {
        player.view = HubView::Seated(i);
        player.head = Vec2::ZERO;
    }
    if let Some(s) = st.tab.and_then(lobby_screen) {
        screens.push(s);
    }
}

/// The boot view: `BOOT_CAM`, a little more up, at `camera.boot_fov_h_deg` across.
fn boot_view(hub: &HubData, sockets: &ShipSockets) -> Option<Socket> {
    let mut boot = sockets.get("BOOT_CAM")?;
    let right = boot.forward.cross(Vec3::Y).normalize_or(Vec3::X);
    boot.forward = Quat::from_axis_angle(right, hub.camera.boot_pitch_up_deg.to_radians()) * boot.forward;
    boot.fov = Some(Fov::Horizontal(hub.camera.boot_fov_h_deg));
    Some(boot)
}

/// The station's view while Rain sits there with the console closed: the boot view for the boot seat; first person
/// from a `seat_eye` seat; else its `CAM_<id>`.
fn seat_view(hub: &HubData, sockets: &ShipSockets, station: usize) -> Option<Socket> {
    let st = hub.stations.get(station)?;
    if st.id == hub.boot.station {
        return boot_view(hub, sockets).or(sockets.cam(&st.id));
    }
    if st.seat_eye {
        let seat = sockets.station(&st.id)?;
        let forward = Vec3::new(seat.forward.x, 0.0, seat.forward.z).normalize_or(Vec3::Z);
        return Some(Socket { pos: seat.pos + Vec3::Y * hub.walk.seated_eye_m, forward, fov: None, interact: None });
    }
    sockets.cam(&st.id)
}

/// The station points F can reach: (station index, where F aims at it: the practice gun's rest for the gun). A sit
/// spot or the gun another player holds (`taken`) shows no prompt, unless it also opens a screen (the bunk: Settings,
/// without sitting).
fn station_points(hub: &HubData, sockets: &ShipSockets, taken: &[usize]) -> Vec<(usize, Vec3)> {
    hub.stations
        .iter()
        .enumerate()
        .filter(|(i, s)| s.tab.is_some() || !taken.contains(i))
        .filter_map(|(i, s)| {
            let rest = if s.gun { sockets.get(super::practice::GUN_REST) } else { None };
            rest.or_else(|| sockets.station(&s.id)).map(|p| (i, p.aim_point()))
        })
        .collect()
}

/// Rain stands up from seat `i`: by the seat (a spot a standing body fits), facing `yaw`.
pub fn stand_up(hub: &HubData, sockets: &ShipSockets, level: &Level, player: &mut HubPlayer, i: usize, yaw: f32) {
    let view = seat_view(hub, sockets, i);
    let seat = hub.stations.get(i).and_then(|st| sockets.station(&st.id)).or(view);
    let feet = seat.map_or(Vec3::ZERO, |s| stand_spot(level, s.pos, s.forward));
    player.mv = MoveState::spawn(feet, 0.0);
    player.prev = feet;
    player.acc = 0.0;
    player.yaw = yaw;
    player.pitch = 0.0;
    player.head = Vec2::ZERO;
    player.view = HubView::Walking;
}

/// The facing Rain stands up with from seat `i`: as she looked from it.
pub fn seat_look_yaw(hub: &HubData, sockets: &ShipSockets, player: &HubPlayer, i: usize) -> f32 {
    seat_view(hub, sockets, i).map_or(0.0, |v| v.yaw()) + player.head.x
}

/// F in the ship: the station nearest across the deck within reach and within the aim cone of where she faces
/// (heights left out: a seat's point is on the floor, a screen's at eye height).
fn aimed_on_deck(eye: Vec3, view: Vec3, points: &[(usize, Vec3)], reach: f32, cone_deg: f32) -> Option<usize> {
    let flat: Vec<(usize, Vec3)> = points.iter().map(|(i, p)| (*i, Vec3::new(p.x, eye.y, p.z))).collect();
    aimed_station(eye, Vec3::new(view.x, 0.0, view.z), &flat, reach, cone_deg)
}

/// Where Rain stands up from a seat: the seat's own spot if a standing body fits there, else the first that fits
/// round it (in front, behind, to the sides, up to about a metre and a half).
pub fn stand_spot(level: &Level, seat: Vec3, facing: Vec3) -> Vec3 {
    let half = Vec3::new(0.3, 0.85, 0.3);
    let fits = |p: Vec3| {
        let base = Vec3::new(p.x, 0.0, p.z);
        // Lowered from above the head to just over the deck: clear all the way if nothing is in the body's space.
        !level.world.trace_box(base + Vec3::Y * 2.2, base + Vec3::Y * (half.y + 0.06), half).hit()
    };
    let f = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    let r = f.cross(Vec3::Y);
    let floor = Vec3::new(seat.x, 0.0, seat.z);
    for d in [0.0, 0.5, 0.8, 1.1, 1.5] {
        for dir in [f, -f, r, -r] {
            let p = floor + dir * d;
            if fits(p) {
                return p;
            }
        }
    }
    floor
}

/// Use station `i`: the console on its tab, or a seat.
pub fn use_station(hub: &HubData, i: usize, player: &mut HubPlayer, console: &mut ConsoleState) {
    let Some(st) = hub.stations.get(i) else { return };
    if st.sit {
        player.view = HubView::Seated(i);
        player.head = Vec2::ZERO;
    }
    match st.usage() {
        StationUse::Console(tab) => console.open_at_station(i, tab),
        StationUse::Gun => player.gun = !player.gun,
        StationUse::Sit => {}
    }
}

/// Mouse look, the move keys, F, and the controller's fixed steps.
#[allow(clippy::too_many_arguments)]
fn control(
    mut devices: BindDevices,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    cli: Res<Cli>,
    settings: Res<Settings>,
    hub: Res<HubData>,
    data: Res<Data>,
    sockets: Res<ShipSockets>,
    mut screens: ResMut<Screens>,
    level: Option<Res<ShipLevel>>,
    walk: Option<Res<HubWalkData>>,
    mut console: ResMut<ConsoleState>,
    mut cursor: ResMut<HubCursor>,
    player: Option<ResMut<HubPlayer>>,
    (mouse, keys): (Res<ButtonInput<MouseButton>>, Res<ButtonInput<KeyCode>>),
    (view, session, taken, climb): (
        Res<ShipView>,
        Res<Session>,
        Res<super::visitors::TakenStations>,
        Option<Res<super::hatch::HatchClimb>>,
    ),
) {
    let host = session.role == Role::Host;
    let (Some(mut player), Some(level), Some(walk)) = (player, level, walk) else { return };
    let dt = time.delta_secs();
    let blocked = console.open || !screens.is_empty() || climb.is_some();
    if cursor.0 == blocked {
        cursor.0 = !blocked;
    }
    let input = devices.read();
    let kb = &settings.keybinds;
    let mouse_delta = if cli.ignores_desktop_input() || blocked { Vec2::ZERO } else { motion.delta };
    let busy = mouse_delta != Vec2::ZERO || keys.get_pressed().next().is_some() || mouse.get_pressed().next().is_some();
    player.idle_s = if busy || blocked { 0.0 } else { player.idle_s + dt };
    if blocked {
        player.aimed = None;
        return;
    }
    let m = &settings.mouse;
    let s = rad_per_count(m.cm_per_360, m.dpi);
    let dy = if m.invert_y { -mouse_delta.y } else { mouse_delta.y };
    let held = |a: Action| kb.pressed(a, &input);
    let axis = |neg: Action, pos: Action| (held(pos) as i32 - held(neg) as i32) as f32;
    let wish = Vec2::new(axis(Action::MoveLeft, Action::MoveRight), axis(Action::MoveBack, Action::MoveForward));
    let interact = kb.just_pressed(Action::Interact, &input);
    match player.view {
        HubView::Seated(i) => {
            let (yl, pl) = (hub.boot.seat_look_yaw_deg.to_radians(), hub.boot.seat_look_pitch_deg.to_radians());
            player.head.x = (player.head.x - mouse_delta.x * s).clamp(-yl, yl);
            player.head.y = (player.head.y - dy * s).clamp(-pl, pl);
            player.aimed = None;
            if wish != Vec2::ZERO {
                // Stand up by the seat, facing as she looked.
                let yaw = seat_look_yaw(&hub, &sockets, &player, i);
                stand_up(&hub, &sockets, &level.0, &mut player, i, yaw);
            } else if interact && hub.stations.get(i).is_some_and(|st| st.tab.is_some()) {
                // F looking at the seat's console (the flight console): the same as ESC (in a lobby: the lobby).
                let tab = hub.stations[i].tab.unwrap_or_default();
                if view.lobby {
                    if let Some(s) = lobby_screen(tab) {
                        screens.push(s);
                    }
                } else {
                    console.open_at_station(i, tab);
                }
            }
        }
        HubView::Walking => {
            player.yaw = (player.yaw - mouse_delta.x * s).rem_euclid(std::f32::consts::TAU);
            player.pitch = (player.pitch - dy * s).clamp(-MAX_PITCH, MAX_PITCH);
            let mut buttons = Buttons::default();
            buttons.set(Buttons::SPRINT, held(Action::Sprint) && wish.y > 0.0);
            let frame = InputFrame { movement: wish, yaw: player.yaw, pitch: player.pitch, buttons, ..default() };
            let tick = 1.0 / hub.walk.tick_hz.max(1.0);
            let mods = MoveModifiers::unarmored(&data);
            player.acc = (player.acc + dt).min(0.25);
            while player.acc >= tick {
                player.acc -= tick;
                player.prev = player.mv.pos;
                let mut mv = player.mv;
                vetf_sim::movement::step(&walk.0, &level.0, &mut mv, &frame, &mods, tick);
                player.mv = mv;
            }
            let eye = player.mv.eye_pos();
            let look = frame.view_dir();
            let reach = &data.interact;
            let points = station_points(&hub, &sockets, &taken.0);
            player.aimed = aimed_on_deck(eye, look, &points, reach.reach_m, reach.aim_cone_deg);
            if interact && let Some(i) = player.aimed {
                if view.lobby {
                    let free = !taken.0.contains(&i);
                    use_station_in_lobby(&hub, i, &mut player, &mut screens, host, free);
                } else {
                    use_station(&hub, i, &mut player, &mut console);
                }
            }
        }
    }
}

/// The camera between framings: what it eases toward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CamKey {
    Seat(usize),
    Station(usize),
    Walk,
}

#[derive(Resource, Debug, Default)]
pub struct CameraBlend {
    key: Option<CamKey>,
    from: Transform,
    from_fov: f32,
    t: f32,
    /// This move is a fade through black (too far to fly).
    fade: bool,
    /// The view last drawn and its field of view: a move starts there (also across a new showing's new camera).
    last: Option<(Transform, f32)>,
}

/// The camera's move `t` seconds in: how far toward the target (0..1) and how black the view is (0..1). A move
/// eases over `blend_s`; a long one (`fade`) holds, goes black, cuts at the darkest and clears again over `fade_s`.
pub fn camera_move(t: f32, blend_s: f32, fade: bool, fade_s: f32) -> (f32, f32) {
    if !fade {
        return (ease(t, blend_s), 0.0);
    }
    let half = (fade_s * 0.5).max(1e-3);
    if t < half { (0.0, t / half) } else { (1.0, (1.0 - (t - half) / half).clamp(0.0, 1.0)) }
}

/// Where the camera wants to be now, and its field of view (a socket's suggestion, else `camera.fov_deg`).
///
/// With the console open at a station: on the art's ship, the camera reads the station's screen (in front of it,
/// leaning toward the art's camera, the screen across `console.screen_fill` of the view); at the locker (third person)
/// and on the greybox, the station's `CAM_<id>`.
fn camera_target(
    hub: &HubData,
    sockets: &ShipSockets,
    screens: &ShipScreens,
    console: &ConsoleState,
    player: &HubPlayer,
    aspect: f32,
) -> (CamKey, Transform, Option<Fov>) {
    if console.open
        && let Some(s) = console.station
    {
        let st = &hub.stations[s];
        if !st.third_person
            && let Some(rect) = st.tab.and_then(|t| screens.for_tab(t))
        {
            let hint = sockets.cam(&st.id).map(|c| c.pos);
            let vfov = hub.camera.fov_deg.to_radians();
            let view = rect.view(hint, vfov, aspect, hub.console.screen_fill);
            return (CamKey::Station(s), view, Some(Fov::Vertical(hub.camera.fov_deg)));
        }
        // The pilot seat's console view tilts down from the boot view.
        if let Some(cam) = sockets.cam(&st.id) {
            return (CamKey::Station(s), cam.transform(), cam.fov);
        }
    }
    match player.view {
        HubView::Seated(s) => {
            let view = seat_view(hub, sockets, s);
            let base = view.map_or(Transform::from_xyz(0.0, 1.2, -2.0), |v| v.transform());
            let head = Quat::from_euler(EulerRot::YXZ, player.head.x, player.head.y, 0.0);
            (CamKey::Seat(s), base.with_rotation(base.rotation * head), view.and_then(|v| v.fov))
        }
        HubView::Walking => {
            let tick = 1.0 / hub.walk.tick_hz.max(1.0);
            let k = (player.acc / tick).clamp(0.0, 1.0);
            let feet = player.prev.lerp(player.mv.pos, k);
            let eye = feet + Vec3::Y * player.mv.eye;
            let rot = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
            (CamKey::Walk, Transform::from_translation(eye).with_rotation(rot), None)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn place_camera(
    time: Res<Time>,
    hub: Res<HubData>,
    sockets: Res<ShipSockets>,
    screens: Res<ShipScreens>,
    console: Res<ConsoleState>,
    player: Option<Res<HubPlayer>>,
    mut blend: ResMut<CameraBlend>,
    mut cams: Query<(&mut Transform, &mut Projection), (With<ShipCamera>, Without<SkyCamera>)>,
    mut skies: Query<(&mut Transform, &mut Projection), (With<SkyCamera>, Without<ShipCamera>)>,
    mut fades: Query<&mut BackgroundColor, With<ScreenFade>>,
    climb: Option<Res<super::hatch::HatchClimb>>,
) {
    let Some(player) = player else { return };
    let Ok((mut cam, mut projection)) = cams.single_mut() else { return };
    let Projection::Perspective(lens) = &mut *projection else { return };
    // Climbing down the hatch: the view holds while it fades, then goes down the well (`hatch.rs`).
    let (climb_view, climb_black) =
        climb.as_deref().map_or((None, 0.0), |c| super::hatch::climb_camera(&hub, &sockets, c));
    if let Some(view) = climb_view {
        let fov = hub.camera.fov_deg.to_radians();
        *cam = view;
        lens.fov = fov;
        for mut bg in &mut fades {
            bg.0 = Color::BLACK.with_alpha(climb_black);
        }
        for (mut sky, mut p) in &mut skies {
            sky.rotation = view.rotation;
            if let Projection::Perspective(s) = &mut *p {
                s.fov = fov;
            }
        }
        return;
    }
    let (key, target, fov) = camera_target(&hub, &sockets, &screens, &console, &player, lens.aspect_ratio);
    let fov = fov.map_or(hub.camera.fov_deg.to_radians(), |f| f.vertical_rad(lens.aspect_ratio));
    if blend.key != Some(key) {
        // The first framing is a cut; every later change eases from wherever the camera is (or fades, if far).
        let first = blend.key.is_none();
        let (was, was_fov) = blend.last.unwrap_or((*cam, lens.fov));
        blend.fade = !first && was.translation.distance(target.translation) > hub.camera.fade_travel_m;
        blend.from = if first { target } else { was };
        blend.from_fov = if first { fov } else { was_fov };
        blend.key = Some(key);
        blend.t = if first { f32::MAX } else { 0.0 };
    }
    blend.t = (blend.t + time.delta_secs()).min(1e6);
    let (k, black) = camera_move(blend.t, hub.camera.blend_s, blend.fade, hub.camera.fade_s);
    for mut bg in &mut fades {
        let want = Color::BLACK.with_alpha(black.max(climb_black));
        if bg.0 != want {
            bg.0 = want;
        }
    }
    let next = Transform {
        translation: blend.from.translation.lerp(target.translation, k),
        rotation: blend.from.rotation.slerp(target.rotation, k),
        scale: Vec3::ONE,
    };
    if *cam != next {
        *cam = next;
    }
    let next_fov = blend.from_fov + (fov - blend.from_fov) * k;
    if (lens.fov - next_fov).abs() > 1e-5 {
        lens.fov = next_fov;
    }
    blend.last = Some((next, next_fov));
    for (mut sky, mut p) in &mut skies {
        sky.rotation = next.rotation;
        if let Projection::Perspective(s) = &mut *p
            && (s.fov - next_fov).abs() > 1e-5
        {
            s.fov = next_fov;
        }
    }
}

/// Our body (our frame's, else Rain) on the mirror pad while the locker's console is open (third person).
#[derive(Component)]
struct MirrorRain;

fn mirror_rain(
    hub: Res<HubData>,
    sockets: Res<ShipSockets>,
    console: Res<ConsoleState>,
    models: Option<Res<crate::render::rain::BodyModels>>,
    game: Res<crate::config::Data>,
    me: Query<&vetf_net::PlayerLoadout, With<lightyear::prelude::Controlled>>,
    existing: Query<Entity, With<MirrorRain>>,
    roots: Query<Entity, With<super::ship::ShipRoot>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let want = console.open && console.station.and_then(|s| hub.stations.get(s)).is_some_and(|s| s.third_person);
    match (want, existing.iter().next()) {
        (false, Some(e)) => commands.entity(e).despawn(),
        (true, None) => {
            // The third-person station's socket is Rain's spot on the mirror pad, facing the camera.
            let station = console.station.and_then(|s| hub.stations.get(s)).and_then(|s| sockets.station(&s.id));
            let (Some(pad), Ok(root)) = (station, roots.single()) else { return };
            let at = Transform::from_translation(pad.pos)
                .looking_to(Vec3::new(pad.forward.x, 0.0, pad.forward.z).normalize_or(Vec3::Z), Vec3::Y);
            let body =
                commands.spawn((Name::new("mirror Rain"), MirrorRain, at, Visibility::default(), ChildOf(root))).id();
            let worn = crate::render::rain::frame_model(&game, me.iter().next());
            match models.as_deref().and_then(|m| m.get(worn)) {
                // The body's scene turned to face the pad's facing (-Z of the pad, like every other body).
                Some((_, m)) => {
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
        _ => {}
    }
}

// ---------------------------------------------------------------------------------------------- overlays

/// The faint ESC hint at the bottom edge.
#[derive(Component)]
struct EscHint;

/// Black over the view while the camera fades across the ship.
#[derive(Component)]
struct ScreenFade;

/// The F prompt under the crosshair's place.
#[derive(Component)]
struct Prompt;

#[derive(Component)]
struct PromptKey;

#[derive(Component)]
struct PromptLabel;

/// The bits of an overlay whose opacity follows it: (text colour or border, full colour).
#[derive(Component, Clone, Copy)]
struct Fade(Color);

fn spawn_overlays(mut edges: MessageReader<ShipEdge>, mut commands: Commands, fonts: Res<UiFonts>) {
    if !edges.read().any(|e| matches!(e, ShipEdge::Shown { .. })) {
        return;
    }
    commands.spawn((
        ScreenFade,
        ShipScene,
        Pickable::IGNORE,
        GlobalZIndex(800),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        BackgroundColor(Color::NONE),
    ));
    let cap = |text: &str| {
        (
            Node {
                min_width: px(30),
                height: px(26),
                padding: UiRect::horizontal(px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor::all(Color::NONE),
            Fade(TEXT_HI),
            children![(fonts.text(text.to_string(), Face::Display, 700, 14.0, Color::NONE, 0.08), Fade(TEXT_HI))],
        )
    };
    commands.spawn((
        EscHint,
        ShipScene,
        Pickable::IGNORE,
        Node {
            column_gap: px(8),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..abs(Some(0.0), Some(0.0), None, Some(34.0))
        },
        children![
            cap("Esc"),
            (fonts.text("Ship console".to_string(), Face::Display, 600, 14.0, Color::NONE, 0.12), Fade(TEXT_MID)),
        ],
    ));
    commands.spawn((
        Prompt,
        ShipScene,
        Pickable::IGNORE,
        Visibility::Hidden,
        Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..abs(Some(0.0), Some(0.0), None, Some(300.0))
        },
        children![
            (
                PromptKey,
                Node {
                    min_width: px(30),
                    height: px(28),
                    padding: UiRect::horizontal(px(8)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(TEXT_HI),
                BackgroundColor(black(0.45)),
                children![fonts.text("F".to_string(), Face::Display, 700, 15.0, TEXT_HI, 0.08)],
            ),
            (PromptLabel, fonts.text(String::new(), Face::Display, 600, 18.0, TEXT_HI, 0.1)),
        ],
    ));
}

fn with_alpha(c: Color, a: f32) -> Color {
    c.with_alpha(c.alpha() * a)
}

/// The ESC hint fades in after the idle delay (`hub.ron`, 0 = never) and out on any input or once the console opens.
fn esc_hint(
    hub: Res<HubData>,
    player: Option<Res<HubPlayer>>,
    console: Res<ConsoleState>,
    screens: Res<Screens>,
    hints: Query<Entity, With<EscHint>>,
    tree: Query<&Children>,
    mut texts: Query<(&mut TextColor, &Fade)>,
    mut borders: Query<(&mut BorderColor, &Fade), Without<TextColor>>,
    mut shown: Local<f32>,
) {
    let b = &hub.boot;
    let want = if console.open || !screens.is_empty() {
        0.0
    } else {
        player.map_or(0.0, |p| esc_hint_alpha(p.idle_s, b.esc_hint_delay_s, b.esc_hint_fade_s, b.esc_hint_alpha))
    };
    if (want - *shown).abs() < 1e-3 {
        return;
    }
    *shown = want;
    for root in &hints {
        for e in tree.iter_descendants(root) {
            if let Ok((mut c, f)) = texts.get_mut(e) {
                c.0 = with_alpha(f.0, want);
            }
            if let Ok((mut c, f)) = borders.get_mut(e) {
                *c = BorderColor::all(with_alpha(f.0, want * 0.6));
            }
        }
    }
}

/// "F  Comms console" while F reaches a station; the key is the player's Interact binding.
fn interact_prompt(
    hub: Res<HubData>,
    settings: Res<Settings>,
    player: Option<Res<HubPlayer>>,
    mut prompts: Query<&mut Visibility, With<Prompt>>,
    mut labels: Query<&mut Text, With<PromptLabel>>,
    keys: Query<&Children, With<PromptKey>>,
    mut key_texts: Query<&mut Text, Without<PromptLabel>>,
) {
    let holding = player.as_ref().is_some_and(|p| p.gun);
    let aimed = player.and_then(|p| p.aimed).and_then(|i| hub.stations.get(i));
    for mut v in &mut prompts {
        let want = if aimed.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let Some(st) = aimed else { return };
    let label = match st.usage() {
        StationUse::Console(tab) => format!("{} · {}", st.label, tab.label()).to_uppercase(),
        StationUse::Gun if holding => format!("{} · Put back", st.label).to_uppercase(),
        StationUse::Gun => format!("{} · Pick up", st.label).to_uppercase(),
        StationUse::Sit => format!("{} · Sit", st.label).to_uppercase(),
    };
    for mut t in &mut labels {
        if t.0 != label {
            t.0.clone_from(&label);
        }
    }
    let key = settings.keybinds.get(Action::Interact).iter().flatten().next().map_or("F".to_string(), |b| b.label());
    for kids in &keys {
        for k in kids.iter() {
            if let Ok(mut t) = key_texts.get_mut(k)
                && t.0 != key
            {
                t.0.clone_from(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::greybox::Greybox;
    use crate::hub::route::ConsoleTab;

    fn setup() -> (HubData, ShipSockets) {
        (HubData::embedded(), Greybox::embedded().sockets())
    }

    /// F at the flight console sits Rain in the pilot seat with the console on PLAY; F at the comms console opens
    /// FRIENDS where she stands; the sofa only sits.
    #[test]
    fn stations_open_their_tab_or_sit() {
        let (hub, _) = setup();
        let mut console = ConsoleState::default();
        let mut p = HubPlayer::seated(0);
        p.view = HubView::Walking;
        let pilot = hub.station("pilot_seat").unwrap();
        use_station(&hub, pilot, &mut p, &mut console);
        assert_eq!((p.view, console.open, console.tab), (HubView::Seated(pilot), true, ConsoleTab::Play));
        console.close();
        p.view = HubView::Walking;
        use_station(&hub, hub.station("comms").unwrap(), &mut p, &mut console);
        assert_eq!((p.view, console.tab), (HubView::Walking, ConsoleTab::Friends), "she stays standing");
        console.close();
        let sofa = hub.station("sofa_0").unwrap();
        use_station(&hub, sofa, &mut p, &mut console);
        assert_eq!((p.view, console.open), (HubView::Seated(sofa), false));
    }

    /// The boot view is the pilot seat's; ESC from it frames the flight console (tilted down); walking, the camera
    /// stays at her eye.
    #[test]
    fn the_camera_follows_the_console_and_the_seat() {
        let (hub, sockets) = setup();
        let none = ShipScreens::default();
        let pilot = hub.station(&hub.boot.station).unwrap();
        let mut p = HubPlayer::seated(pilot);
        let mut console = ConsoleState::default();
        let (key, boot, fov) = camera_target(&hub, &sockets, &none, &console, &p, 16.0 / 9.0);
        assert_eq!(fov, Some(Fov::Horizontal(hub.camera.boot_fov_h_deg)));
        assert_eq!(key, CamKey::Seat(pilot));
        assert!(boot.forward().z > 0.9, "looking out of the canopy");
        console.open_on_esc(Some(pilot));
        let (key, tilt, _) = camera_target(&hub, &sockets, &none, &console, &p, 16.0 / 9.0);
        assert_eq!(key, CamKey::Station(pilot));
        assert!(tilt.forward().y < -0.3, "tilted onto the console");
        console.close();
        p.view = HubView::Walking;
        p.mv = MoveState::spawn(Vec3::new(0.0, 0.0, -10.0), 0.0);
        p.prev = p.mv.pos;
        console.open_on_esc(None);
        let (key, eye, fov) = camera_target(&hub, &sockets, &none, &console, &p, 16.0 / 9.0);
        assert_eq!(fov, None, "walking: hub.ron's field of view");
        assert_eq!(key, CamKey::Walk, "ESC away from a station: the console over her own view");
        assert!((eye.translation.y - p.mv.eye).abs() < 1e-5);
    }

    /// On the art's ship the open console's camera reads the station's screen; at the locker it stays third person.
    #[test]
    fn the_camera_reads_the_screen_the_console_is_on() {
        let hub = HubData::embedded();
        let root = crate::config::assets_root();
        let (sockets, _, _) = crate::hub::art::load(root).expect("the art's ship");
        let json = crate::hub::screens::glb_json(&root.join(crate::hub::art::SHIP_GLB)).unwrap();
        let screens = ShipScreens(crate::hub::screens::screens_from_gltf(&json));
        let p = HubPlayer::seated(hub.station("pilot_seat").unwrap());
        for (id, screen) in [("pilot_seat", "SCREEN_pilot"), ("comms", "SCREEN_comms"), ("bunk", "SCREEN_bunk")] {
            let mut console = ConsoleState::default();
            let s = hub.station(id).unwrap();
            console.open_at(hub.stations[s].tab.unwrap(), Some(s));
            let (key, view, _) = camera_target(&hub, &sockets, &screens, &console, &p, 16.0 / 9.0);
            assert_eq!(key, CamKey::Station(s));
            let rect = screens.0.iter().find(|r| r.name == screen).unwrap();
            assert!(view.forward().dot((rect.centre - view.translation).normalize()) > 0.999, "{id} looks at {screen}");
            assert!(rect.hit(view.translation, view.forward().into()).is_some());
        }
        let locker = hub.station("locker").unwrap();
        let mut console = ConsoleState::default();
        console.open_at(crate::hub::route::ConsoleTab::Loadout, Some(locker));
        let (_, view, _) = camera_target(&hub, &sockets, &screens, &console, &p, 16.0 / 9.0);
        assert_eq!(view.translation, sockets.cam("locker").unwrap().pos, "third person at the locker");
    }

    #[test]
    fn far_moves_fade_through_black() {
        assert_eq!(camera_move(0.2, 0.4, false, 0.35), (0.5, 0.0), "a near move eases");
        let (k, black) = camera_move(0.1, 0.4, true, 0.4);
        assert_eq!(k, 0.0, "holds while it darkens");
        assert!((black - 0.5).abs() < 1e-5);
        let (k, black) = camera_move(0.3, 0.4, true, 0.4);
        assert_eq!(k, 1.0, "cut at the darkest");
        assert!((black - 0.5).abs() < 1e-5);
        assert_eq!(camera_move(1.0, 0.4, true, 0.4), (1.0, 0.0));
    }

    /// Standing up from the pilot seat (and the sofa) puts Rain where a standing body fits, next to the seat; the art's
    /// ship and the greybox alike.
    #[test]
    fn rain_stands_up_beside_her_seat() {
        let hub = HubData::embedded();
        let mut ships = vec![(Greybox::embedded().sockets(), Greybox::embedded().level())];
        if let Some((s, _, level)) = crate::hub::art::load(crate::config::assets_root()) {
            ships.push((s, level));
        }
        for (sockets, level) in &ships {
            for id in ["pilot_seat", "sofa_0", "copilot_seat", "bunk"] {
                let seat = sockets.station(id).unwrap();
                let spot = stand_spot(level, seat.pos, seat.forward);
                assert!(spot.distance(Vec3::new(seat.pos.x, 0.0, seat.pos.z)) <= 1.6, "{id}: {spot}");
                let half = Vec3::new(0.3, 0.85, 0.3);
                let at = spot + Vec3::Y * (half.y + 0.06);
                assert!(!level.world.trace_box(at + Vec3::Y * 1.0, at, half).hit(), "{id}: room to stand at {spot}");
            }
        }
        assert!(hub.stations.iter().all(|s| !s.seat_eye || s.sit), "first-person seats are seats");
    }

    /// F across the deck: a seat's point is on the floor, so only where she faces counts, not how far she looks down.
    #[test]
    fn f_aims_across_the_deck() {
        let points = [(0, Vec3::new(0.0, 0.0, -1.5)), (1, Vec3::new(1.5, 1.4, 0.0))];
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert_eq!(aimed_on_deck(eye, Vec3::new(0.0, 0.3, -1.0), &points, 2.2, 25.0), Some(0), "the seat ahead");
        assert_eq!(aimed_on_deck(eye, Vec3::X, &points, 2.2, 25.0), Some(1));
    }

    /// In a lobby the stations open the match's screens; the pilot seat seats only the host.
    #[test]
    fn lobby_stations_open_the_matchs_screens() {
        let (hub, _) = setup();
        let mut screens = Screens::default();
        let mut p = HubPlayer::seated(0);
        p.view = HubView::Walking;
        let pilot = hub.station("pilot_seat").unwrap();
        use_station_in_lobby(&hub, pilot, &mut p, &mut screens, false, true);
        assert_eq!((p.view, screens.top()), (HubView::Walking, Some(Screen::Lobby)), "a guest stands; the lobby opens");
        screens.clear();
        use_station_in_lobby(&hub, pilot, &mut p, &mut screens, true, true);
        assert_eq!(p.view, HubView::Seated(pilot), "the host sits");
        screens.clear();
        p.view = HubView::Walking;
        use_station_in_lobby(&hub, hub.station("comms").unwrap(), &mut p, &mut screens, false, true);
        assert_eq!(screens.top(), Some(Screen::Comms(CommsTab::Friends)));
        assert_eq!(lobby_screen(crate::hub::route::ConsoleTab::Loadout), Some(Screen::Loadout));
        assert_eq!(lobby_screen(crate::hub::route::ConsoleTab::Quit), None);
        let sofa = hub.station("sofa_1").unwrap();
        screens.clear();
        use_station_in_lobby(&hub, sofa, &mut p, &mut screens, false, false);
        assert_eq!(p.view, HubView::Walking, "someone else is on that sofa spot");
        use_station_in_lobby(&hub, sofa, &mut p, &mut screens, false, true);
        assert_eq!((p.view, screens.top()), (HubView::Seated(sofa), None), "anyone sits on the sofa");
        let bunk = hub.station("bunk").unwrap();
        p.view = HubView::Walking;
        use_station_in_lobby(&hub, bunk, &mut p, &mut screens, false, false);
        assert_eq!((p.view, screens.top()), (HubView::Walking, Some(Screen::Settings(SettingsTab::Gameplay))));
    }

    /// One player per sit spot: a sofa someone holds shows no prompt; the bunk still opens Settings.
    #[test]
    fn a_taken_sit_spot_shows_no_prompt() {
        let (hub, sockets) = setup();
        let sofa = hub.station("sofa_1").unwrap();
        let bunk = hub.station("bunk").unwrap();
        let all = station_points(&hub, &sockets, &[]);
        let taken = station_points(&hub, &sockets, &[sofa, bunk]);
        assert!(all.iter().any(|(i, _)| *i == sofa) && !taken.iter().any(|(i, _)| *i == sofa));
        assert!(taken.iter().any(|(i, _)| *i == bunk), "the bunk opens Settings even when someone sits there");
        assert_eq!(all.len(), taken.len() + 1);
    }

    /// Standing up from a seat puts her feet by it, walking, facing as asked.
    #[test]
    fn standing_up_leaves_the_seat() {
        let (hub, sockets) = setup();
        let level = Greybox::embedded().level();
        let sofa = hub.station("sofa_1").unwrap();
        let mut p = HubPlayer::seated(sofa);
        stand_up(&hub, &sockets, &level, &mut p, sofa, 1.0);
        let seat = sockets.station("sofa_1").unwrap().pos;
        assert_eq!((p.view, p.yaw), (HubView::Walking, 1.0));
        assert!(Vec3::new(seat.x, 0.0, seat.z).distance(p.mv.pos) < 1.6, "{} by {seat}", p.mv.pos);
    }

    /// The controller walks the ship at the hub's speed, not the match's jog.
    #[test]
    fn rain_walks_the_aisle_at_the_ship_speed() {
        let hub = HubData::embedded();
        let data = walk_data(&GameData::embedded(), &hub);
        assert_eq!(data.movement.speed.jog, hub.walk.jog_mps);
        let level = Greybox::embedded().level();
        let start = crate::hub::greybox::to_bevy(8.0, 0.0, 0.0);
        let mut mv = MoveState::spawn(start, 0.0);
        let mods = MoveModifiers::unarmored(&data);
        // Facing the tail (-Z is the sim's yaw 0), walking forward for two seconds.
        let frame = InputFrame { movement: Vec2::Y, yaw: 0.0, ..default() };
        let dt = 1.0 / hub.walk.tick_hz;
        for _ in 0..(2.0 / dt) as usize {
            vetf_sim::movement::step(&data, &level, &mut mv, &frame, &mods, dt);
        }
        let walked = start.distance(mv.pos);
        assert!(walked > hub.walk.jog_mps * 1.6 && walked < hub.walk.jog_mps * 2.05, "{walked} m in 2 s");
        assert!(mv.pos.y.abs() < 0.05, "on the deck");
    }
}
