//! The practice lane in the hold (LAYOUT.md sections 3, 4b and 9): a folding table with a gun at one end
//! (`GUN_practice`), a round target board at the other (`TARGET_range`).
//!
//! - **Pick up, put back:** F at the table (the `range` station of `hub.ron`, F aiming at the gun's rest) takes the
//!   gun into first person and F there again puts it back; so does walking `practice.leave_lane_m` off the lane (the
//!   rest to the target, on the deck), sitting down, or the ship going.
//! - **Shooting:** the gun is the match's own (`vetf_sim::weapon`: equip, fire rate, fire modes, spread and bloom,
//!   recoil kicking the view, hip sway, ADS, reloads), stepped at the match's tick from Fire, ADS and Reload. Its
//!   magazines refill when the last runs dry. Shots are cosmetic: one that reaches the board's face ([`board_hit`])
//!   with nothing of the ship in between leaves a mark there (the newest `practice.max_marks`); the rest go nowhere.
//!   Nothing shows a round count (no exact ammo counters).
//! - **One shooter at a time:** in a lobby the gun is the host's to give (`visitors::granted`); while someone else
//!   holds it the table is empty, F shows nothing there, and they carry it (for the others, at `practice.carry_m`).
//!   The marks are each shooter's own.
//!
//! The ship's own camera draws the gun (a child of it, at the gun's first-person poses), the table's and the carried
//! ones on the ship's layer. Numbers: `hub.ron` `practice`.

use super::data::{HubData, PracticeSpec};
use super::greybox::ShipSockets;
use super::hatch::HatchClimb;
use super::player::{HubPlayer, HubView, ShipLevel};
use super::route::ConsoleState;
use super::ship::ShipCamera;
use super::visitors::{TakenStations, VisitorBody};
use super::{HubSet, SHIP_LAYER, ShipEdge, ShipScene, ship_shown};
use crate::client::BindDevices;
use crate::config::Data;
use crate::render::ViewmodelRig;
use crate::screens::Screens;
use crate::settings::{Action, Settings};
use crate::sound::{Play, Sfx, cue};
use crate::ui_kit::*;
use crate::weapon_models::{GunLook, WeaponModels};
use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::VecDeque;
use vetf_net::ShipPose;
use vetf_sim::GameData;
use vetf_sim::data::AmmoChoice;
use vetf_sim::input::{Buttons, InputFrame, MAX_PITCH};
use vetf_sim::movement::MoveState;
use vetf_sim::weapon::{WeaponEnv, WeaponLoadout, WeaponState, shot_direction, shot_seed};

/// The gun's rest on the table and the board's face (the art's sockets, and the greybox's).
pub const GUN_REST: &str = "GUN_practice";
pub const TARGET: &str = "TARGET_range";

/// The shots' spread seeds (any fixed number: the lane is nobody's in particular).
const LANE_SEED: u64 = 0x4c41_4e45;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Marks>()
        .add_systems(Update, spawn_dot.in_set(super::ShipEdges).after(super::ship::ShipSpawned))
        .add_systems(Update, shoot.after(HubSet::Input).before(HubSet::Camera).run_if(ship_shown))
        .add_systems(Update, (draw_held, draw_table, draw_carried, show_dot).in_set(HubSet::Ui).run_if(ship_shown));
}

/// The practice gun's loadout: `practice.weapon` with its attachments and `practice.mags` standard magazines.
pub fn practice_loadout(data: &GameData, spec: &PracticeSpec) -> Option<WeaponLoadout> {
    let mags = vec![AmmoChoice::STANDARD; spec.mags.max(1)];
    WeaponLoadout::resolve(data, &spec.weapon, &mags, &spec.attachments)
}

/// How far the feet are off the lane: from the segment between the gun's rest and the target, on the deck.
pub fn off_lane(feet: Vec3, rest: Vec3, target: Vec3) -> f32 {
    let (p, a, b) = (feet.xz(), rest.xz(), target.xz());
    let ab = b - a;
    let k = if ab.length_squared() > 1e-6 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * k)
}

/// Where a shot from `eye` along `dir` (unit) lands on the board's face (a disc of `radius` round `center`, facing
/// `normal`), and how far it flew; none if it misses the board or comes from behind it.
pub fn board_hit(eye: Vec3, dir: Vec3, center: Vec3, normal: Vec3, radius: f32) -> Option<(Vec3, f32)> {
    let n = normal.normalize_or_zero();
    let toward = dir.dot(n);
    if toward > -1e-4 {
        return None;
    }
    let t = (center - eye).dot(n) / toward;
    let p = eye + dir * t;
    (t > 0.0 && p.distance(center) <= radius).then_some((p, t))
}

/// What the gun needs of her movement this tick: she only walks and sprints in the ship.
pub fn weapon_env(mv: &MoveState, jog_mps: f32) -> WeaponEnv {
    WeaponEnv {
        mode: mv.mode,
        sprinting: mv.sprinting,
        crouched: false,
        speed_frac: mv.vel.xz().length() / jog_mps.max(0.1),
        broken_arms: false,
        hands_busy: false,
        raise: false,
    }
}

/// The gun in hand: its loadout, its state, the time not yet stepped.
#[derive(Resource)]
pub struct PracticeGun {
    loadout: WeaponLoadout,
    state: WeaponState,
    acc: f32,
}

/// The marks on the board (oldest first), and their look.
#[derive(Resource, Default)]
struct Marks {
    list: VecDeque<Entity>,
    look: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

/// Picking up and putting back, then the gun's ticks: Fire, ADS and Reload into the match's weapon, the kick onto
/// her view, each shot onto the board.
#[allow(clippy::too_many_arguments)]
fn shoot(
    mut devices: BindDevices,
    settings: Res<Settings>,
    time: Res<Time>,
    (hub, data, sockets, level): (Res<HubData>, Res<Data>, Res<ShipSockets>, Res<ShipLevel>),
    (console, screens, climb): (Res<ConsoleState>, Res<Screens>, Option<Res<HatchClimb>>),
    player: Option<ResMut<HubPlayer>>,
    gun: Option<ResMut<PracticeGun>>,
    mut marks: ResMut<Marks>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
    mut sfx: Sfx,
) {
    let Some(mut player) = player else { return };
    let spec = &hub.practice;
    let lane = sockets.get(GUN_REST).zip(sockets.get(TARGET));
    if player.gun {
        // Off the lane, sitting down, or climbing down the hatch for a launch: back on the table.
        let off = lane.map_or(f32::MAX, |(r, t)| off_lane(player.mv.pos, r.pos, t.pos));
        if player.view != HubView::Walking || off > spec.leave_lane_m || climb.is_some() {
            player.gun = false;
        }
    }
    let mut g = match (player.gun, gun) {
        (true, Some(g)) => g,
        (true, None) => {
            match practice_loadout(&data, spec) {
                Some(loadout) => {
                    let state = WeaponState::new(&data, &loadout);
                    commands.insert_resource(PracticeGun { loadout, state, acc: 0.0 });
                }
                None => {
                    warn!("hub.ron practice.weapon \"{}\" is not a gun of weapons.ron", spec.weapon);
                    player.gun = false;
                }
            }
            return;
        }
        (false, Some(_)) => {
            commands.remove_resource::<PracticeGun>();
            return;
        }
        (false, None) => return,
    };
    let blocked = console.open || !screens.is_empty() || climb.is_some();
    let input = devices.read();
    let kb = &settings.keybinds;
    let held = |a: Action| !blocked && kb.pressed(a, &input);
    let mut buttons = Buttons::default();
    buttons.set(Buttons::FIRE, held(Action::Fire));
    buttons.set(Buttons::ADS, held(Action::Ads));
    buttons.set(Buttons::RELOAD, held(Action::Reload));
    let env = weapon_env(&player.mv, hub.walk.jog_mps);
    let tick = data.tick_dt();
    let weapon_id = g.loadout.spec(&data).id.clone();
    let g = &mut *g;
    g.acc = (g.acc + time.delta_secs()).min(0.25);
    while g.acc >= tick {
        g.acc -= tick;
        let frame = InputFrame { yaw: player.yaw, pitch: player.pitch, buttons, ..default() };
        let ev = g.state.step(&data, &g.loadout, &frame, &env);
        if ev.dry_fire {
            sfx.play(Play::new(cue::DRY_FIRE));
        }
        if ev.reload_started.is_some() {
            sfx.play(Play::new(cue::MAG_OUT));
        }
        if ev.reload_finished {
            sfx.play(Play::new(cue::MAG_IN));
        }
        let Some(shot) = ev.shot else { continue };
        let sound = sfx.data().weapon(&weapon_id).shot.clone();
        sfx.play(Play::new(&sound));
        let (yaw, pitch) = shot.aim(frame.yaw, frame.pitch);
        let dir = shot_direction(yaw, pitch, shot.spread_deg, shot_seed(LANE_SEED, shot.seq));
        let eye = player.mv.eye_pos();
        if let Some((_, target)) = lane
            && let Some((at, d)) = board_hit(eye, dir, target.pos, target.forward, spec.board_radius_m)
            && level.0.world.raycast(eye, dir, d).is_none_or(|(hit, _)| hit >= d - 0.05)
        {
            let (mesh, mat) = marks.look.get_or_insert_with(|| {
                let mat = StandardMaterial { base_color: Color::srgb(0.05, 0.05, 0.06), unlit: true, ..default() };
                (meshes.add(Circle::new(spec.mark_m)), materials.add(mat))
            });
            let n = target.forward.normalize_or(Vec3::Z);
            let mark = commands
                .spawn((
                    Name::new("practice mark"),
                    ShipScene,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(at + n * 0.004).looking_to(-n, Vec3::Y),
                    NotShadowCaster,
                    RenderLayers::layer(SHIP_LAYER),
                ))
                .id();
            marks.list.push_back(mark);
            while marks.list.len() > spec.max_marks {
                if let Some(old) = marks.list.pop_front() {
                    commands.entity(old).try_despawn();
                }
            }
        }
        // The recoil kicks her view (yaw right is a smaller yaw).
        player.pitch = (player.pitch + shot.kick_pitch.to_radians()).clamp(-MAX_PITCH, MAX_PITCH);
        player.yaw = (player.yaw - shot.kick_yaw.to_radians()).rem_euclid(std::f32::consts::TAU);
    }
    // Practice: when the last magazine runs dry, every one is full again.
    if g.state.rounds.iter().all(|r| *r == 0) {
        let n = u8::try_from(g.state.rounds.len()).unwrap_or(u8::MAX);
        g.state.refill_mags(n, g.loadout.mag_capacity);
    }
}

/// The gun's look and first-person poses (placeholder boxes until its model is in).
fn look_and_rig(models: &WeaponModels, data: &GameData, loadout: &WeaponLoadout) -> (GunLook, ViewmodelRig) {
    let look = models.look(data, loadout);
    let rig = match &look {
        GunLook::Model(key) => models.rig(key).unwrap_or_default(),
        GunLook::Boxes(class) => ViewmodelRig::placeholder(*class),
    };
    (look, rig)
}

/// A gun drawn: its model under `parent` (first person or not), or a plain box while it has none.
fn spawn_gun(
    commands: &mut Commands,
    models: &WeaponModels,
    look: &GunLook,
    parent: Entity,
    first_person: bool,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    match look {
        GunLook::Model(key) => {
            models.spawn(commands, parent, key, Transform::IDENTITY, first_person);
        }
        GunLook::Boxes(_) => {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.06, 0.12, 0.7))),
                MeshMaterial3d(materials.add(StandardMaterial::from(Color::srgb(0.12, 0.12, 0.14)))),
                Transform::from_xyz(0.0, 0.0, -0.2),
                ChildOf(parent),
            ));
        }
    }
}

/// The gun in her hands (a child of the ship's camera) and which look it was built with.
#[derive(Component)]
struct HeldGun(GunLook);

/// In her hands at the gun's first-person pose (hip to aimed), hidden while the console is open.
#[allow(clippy::too_many_arguments)]
fn draw_held(
    data: Res<Data>,
    models: Res<WeaponModels>,
    gun: Option<Res<PracticeGun>>,
    console: Res<ConsoleState>,
    cams: Query<Entity, With<ShipCamera>>,
    mut held: Query<(Entity, &HeldGun, &mut Transform, &mut Visibility)>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
) {
    let Some(g) = gun else {
        for (e, ..) in &held {
            commands.entity(e).try_despawn();
        }
        return;
    };
    let (look, rig) = look_and_rig(&models, &data, &g.loadout);
    let pose = rig.pose(g.state.ads);
    let want = if console.open { Visibility::Hidden } else { Visibility::Inherited };
    let mut have = false;
    for (e, h, mut t, mut v) in &mut held {
        if h.0 != look {
            commands.entity(e).try_despawn();
            continue;
        }
        have = true;
        if *t != pose {
            *t = pose;
        }
        v.set_if_neq(want);
    }
    if have {
        return;
    }
    let Ok(cam) = cams.single() else { return };
    let e = commands
        .spawn((
            Name::new("practice gun (held)"),
            HeldGun(look.clone()),
            pose,
            Visibility::default(),
            Propagate(RenderLayers::layer(SHIP_LAYER)),
            ChildOf(cam),
        ))
        .id();
    spawn_gun(&mut commands, &models, &look, e, true, &mut meshes, &mut materials);
}

/// The gun on the table, and which look it was built with.
#[derive(Component)]
struct TableGun(GunLook);

/// The gun lies on the table while nobody holds it.
#[allow(clippy::too_many_arguments)]
fn draw_table(
    hub: Res<HubData>,
    data: Res<Data>,
    models: Res<WeaponModels>,
    sockets: Res<ShipSockets>,
    taken: Res<TakenStations>,
    player: Option<Res<HubPlayer>>,
    mut tables: Query<(Entity, &TableGun, &mut Visibility)>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
    mut loadout: Local<Option<WeaponLoadout>>,
) {
    let spec = &hub.practice;
    let Some(rest) = sockets.get(GUN_REST) else { return };
    if loadout.is_none() {
        *loadout = practice_loadout(&data, spec);
    }
    let Some(kit) = loadout.as_ref() else { return };
    let gun_station = hub.stations.iter().position(|s| s.gun);
    let held = player.is_some_and(|p| p.gun) || gun_station.is_some_and(|g| taken.0.contains(&g));
    let want = if held { Visibility::Hidden } else { Visibility::Inherited };
    let look = models.look(&data, kit);
    let mut have = false;
    for (e, t, mut v) in &mut tables {
        if t.0 != look {
            commands.entity(e).try_despawn();
            continue;
        }
        have = true;
        v.set_if_neq(want);
    }
    if have {
        return;
    }
    let ahead = Vec3::new(rest.forward.x, 0.0, rest.forward.z).normalize_or(Vec3::NEG_Z);
    // Muzzle down the lane, lying on its side (turned about its barrel).
    let facing = Transform::IDENTITY.looking_to(ahead, Vec3::Y).rotation;
    let place = Transform::from_translation(rest.pos + Vec3::Y * spec.rest_lift_m)
        .with_rotation(facing * Quat::from_rotation_z(spec.rest_roll_deg.to_radians()));
    let e = commands
        .spawn((
            Name::new("practice gun (table)"),
            TableGun(look.clone()),
            ShipScene,
            place,
            want,
            Propagate(RenderLayers::layer(SHIP_LAYER)),
        ))
        .id();
    spawn_gun(&mut commands, &models, &look, e, false, &mut meshes, &mut materials);
}

/// A gun another player carries (a child of their body).
#[derive(Component)]
struct CarriedGun(Entity);

/// The others' bodies carry the gun while they hold it.
#[allow(clippy::too_many_arguments)]
fn draw_carried(
    hub: Res<HubData>,
    data: Res<Data>,
    models: Res<WeaponModels>,
    bodies: Query<(Entity, &VisitorBody)>,
    poses: Query<&ShipPose>,
    carried: Query<(Entity, &CarriedGun)>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
    mut loadout: Local<Option<WeaponLoadout>>,
) {
    let spec = &hub.practice;
    if loadout.is_none() {
        *loadout = practice_loadout(&data, spec);
    }
    let Some(kit) = loadout.as_ref() else { return };
    let holds = |body: Entity| bodies.get(body).ok().and_then(|(_, b)| poses.get(b.player).ok()).is_some_and(|p| p.gun);
    for (e, c) in &carried {
        if !holds(c.0) {
            commands.entity(e).try_despawn();
        }
    }
    for (body, _) in &bodies {
        if !holds(body) || carried.iter().any(|(_, c)| c.0 == body) {
            continue;
        }
        let (r, u, a) = spec.carry_m;
        let e = commands
            .spawn((
                Name::new("practice gun (carried)"),
                CarriedGun(body),
                Transform::from_xyz(r, u, -a),
                Visibility::default(),
                ChildOf(body),
            ))
            .id();
        let look = models.look(&data, kit);
        spawn_gun(&mut commands, &models, &look, e, false, &mut meshes, &mut materials);
    }
}

/// The aim dot while the gun is held from the hip.
#[derive(Component)]
struct PracticeDot;

fn spawn_dot(mut edges: MessageReader<ShipEdge>, hub: Res<HubData>, mut commands: Commands) {
    if !edges.read().any(|e| matches!(e, ShipEdge::Shown { .. })) {
        return;
    }
    let d = hub.practice.dot_px;
    commands.spawn((
        PracticeDot,
        ShipScene,
        Pickable::IGNORE,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(d),
            height: px(d),
            margin: UiRect { left: px(-d * 0.5), top: px(-d * 0.5), ..default() },
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(TEXT_HI.with_alpha(0.85)),
    ));
}

fn show_dot(
    gun: Option<Res<PracticeGun>>,
    console: Res<ConsoleState>,
    screens: Res<Screens>,
    climb: Option<Res<HatchClimb>>,
    mut dots: Query<&mut Visibility, With<PracticeDot>>,
) {
    let free = !console.open && screens.is_empty() && climb.is_none();
    let show = free && gun.is_some_and(|g| g.state.ads < 0.5);
    for mut v in &mut dots {
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::greybox::Greybox;

    /// The practice gun is a gun of `weapons.ron`, with its magazines.
    #[test]
    fn the_practice_gun_is_a_real_gun() {
        let hub = HubData::embedded();
        let data = &GameData::embedded();
        let l = practice_loadout(data, &hub.practice).expect("practice.weapon is in weapons.ron");
        assert_eq!(l.mags.len(), hub.practice.mags);
        assert!(l.mag_capacity > 0);
        assert!(hub.stations.iter().filter(|s| s.gun).count() == 1, "one practice gun station");
    }

    /// Held down, the trigger fires once the gun is up, with spread and a kick, as in a match.
    #[test]
    fn the_practice_gun_fires_as_in_a_match() {
        let hub = HubData::embedded();
        let data = &GameData::embedded();
        let l = practice_loadout(data, &hub.practice).unwrap();
        let mut w = WeaponState::new(data, &l);
        let mv = MoveState::spawn(Vec3::ZERO, 0.0);
        let env = weapon_env(&mv, hub.walk.jog_mps);
        let mut frame = InputFrame::default();
        frame.buttons.set(Buttons::FIRE, true);
        let shots: Vec<_> = (0..data.net.tick_hz * 3).filter_map(|_| w.step(data, &l, &frame, &env).shot).collect();
        assert!(shots.len() > 3, "it fires: {}", shots.len());
        assert!(shots.iter().any(|s| s.kick_pitch > 0.0), "and kicks");
    }

    /// Off the lane: beside it, behind the table, past the target.
    #[test]
    fn walking_off_the_lane() {
        let (rest, target) = (Vec3::new(0.0, 0.8, -23.8), Vec3::new(0.0, 1.3, -31.0));
        assert!(off_lane(Vec3::new(0.0, 0.0, -27.0), rest, target) < 1e-4, "on it");
        assert!((off_lane(Vec3::new(1.5, 0.0, -27.0), rest, target) - 1.5).abs() < 1e-4);
        assert!((off_lane(Vec3::new(0.0, 0.0, -21.8), rest, target) - 2.0).abs() < 1e-4, "behind the table");
    }

    /// A shot lands on the board's face within its radius, and only from in front.
    #[test]
    fn shots_land_on_the_board() {
        let (center, normal) = (Vec3::new(0.0, 1.3, -31.0), Vec3::Z);
        let eye = Vec3::new(0.0, 1.6, -23.15);
        let dir = (center - eye).normalize();
        let (at, d) = board_hit(eye, dir, center, normal, 0.4).unwrap();
        assert!(at.distance(center) < 1e-3 && (d - eye.distance(center)).abs() < 1e-3);
        let wide = (center + Vec3::X * 0.5 - eye).normalize();
        assert!(board_hit(eye, wide, center, normal, 0.4).is_none(), "past its edge");
        let behind = Vec3::new(0.0, 1.3, -35.0);
        assert!(board_hit(behind, Vec3::Z, center, normal, 0.4).is_none(), "from behind");
        assert!(board_hit(eye, -dir, center, normal, 0.4).is_none(), "away from it");
    }

    /// Down the greybox's lane, from the table to the board: on the lane, and nothing of the ship in the way.
    #[test]
    fn the_lane_is_clear_from_the_table() {
        let g = Greybox::embedded();
        let (s, level) = (g.sockets(), g.level());
        let hub = HubData::embedded();
        let (rest, target) = (s.get(GUN_REST).unwrap(), s.get(TARGET).unwrap());
        let shooter = s.station("range").unwrap().pos;
        assert!(off_lane(shooter, rest.pos, target.pos) < hub.practice.leave_lane_m, "the shooter's spot is on it");
        let eye = Vec3::new(shooter.x, 1.6, shooter.z);
        let dir = (target.pos - eye).normalize();
        let (_, d) = board_hit(eye, dir, target.pos, target.forward, hub.practice.board_radius_m).expect("facing it");
        assert!(level.world.raycast(eye, dir, d).is_none_or(|(hit, _)| hit >= d - 0.05), "a clear lane");
    }
}
