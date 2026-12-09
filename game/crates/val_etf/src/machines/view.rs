//! The machines drawn on every client (the host's own view included): each machine's pieces (`model`) posed every
//! frame from its replicated pose and status, its legs stepping procedurally over this client's copy of the level
//! (`vetf_sim::machines::gait`, AI_TECH 5: cosmetic, never sent), and every tell the design asks for:
//!
//! - the sensor light: teal idle, amber suspicious or searching, red engaged, a white flicker stunned, dark destroyed,
//!   and a hot white-orange strobe while it winds up an attack (the pod rising, the crouch before a lunge or a leap);
//!   a latched SKITTER's lamp blinks faster and faster until it discharges;
//! - the pod rises before a burst; the body drops before a lunge or a leap (the replicated crouch);
//! - a broken part falls off the body and lies there; a wreck slumps on its legs;
//! - the pod's rounds (tracers, a muzzle flash, an impact), the battery's burst and a SKITTER's pop (a flash ball);
//! - near a wreck, what it left: "HOUND WRECK · SALVAGE: SENSOR BAR · POWER CELL · SCRAP ×3".

use super::MachinesData;
use super::model::{self, Piece, Posed};
use crate::AppState;
use crate::client::Feedback;
use crate::config::CurrentLevel;
use crate::harbour::{Cel, CelMaterial, HarbourArtData, Paint};
use bevy::light::NotShadowCaster;
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::machines::{MachineMove, MachineNews, MachineStatus, MachineTag, MachineWreck};
use vetf_net::{PlayerId, PlayerMove};
use vetf_sim::machines::brain::{Act, Mind};
use vetf_sim::machines::gait::Gait;
use vetf_sim::machines::{Kind, MachinePose, drops};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Flashes>().add_systems(
        Update,
        (add_visuals, pose_machines, debris, machine_news, flash_balls, wreck_readout)
            .chain()
            .run_if(in_state(AppState::InGame)),
    );
}

/// The sensor's look per mind (`Mind` order: idle, suspicious, engaged, searching, stunned, destroyed).
fn sensor_colour(mind: Mind) -> (Color, f32) {
    match mind {
        Mind::Idle => (Color::srgb_u8(80, 230, 214), 6.0),
        Mind::Suspicious | Mind::Searching => (Color::srgb_u8(255, 176, 48), 7.0),
        Mind::Engaged => (Color::srgb_u8(255, 52, 40), 9.0),
        Mind::Stunned => (Color::srgb_u8(240, 244, 255), 10.0),
        Mind::Destroyed => (Color::srgb_u8(30, 32, 36), 0.0),
    }
}

/// The sensor while an attack winds up (the tell: it strobes between this and the engaged red), and its key in
/// the sensor materials.
const TELL: (Color, f32) = (Color::srgb(1.0, 0.86, 0.62), 16.0);
const TELL_KEY: u8 = 6;
/// The strobe's beats per second.
const TELL_HZ: f32 = 9.0;

/// The machines' meshes and materials, built the first time a machine shows.
struct Assets3d {
    pieces: HashMap<Piece, Vec<(Paint, Handle<Mesh>)>>,
    mats: HashMap<Paint, Handle<CelMaterial>>,
    /// The sensor in each mind (`sensor_colour`), and dark for a flicker's off beat.
    sensor: HashMap<u8, Handle<CelMaterial>>,
    ball: Handle<Mesh>,
    ball_mats: [Handle<StandardMaterial>; 2],
}

fn mind_key(m: Mind) -> u8 {
    match m {
        Mind::Idle => 0,
        Mind::Suspicious => 1,
        Mind::Engaged => 2,
        Mind::Searching => 3,
        Mind::Stunned => 4,
        Mind::Destroyed => 5,
    }
}

fn build_assets(
    data: &MachinesData,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<CelMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
) -> Assets3d {
    let cel = HarbourArtData::load().cel.uniform();
    let make = |c: Color, e: LinearRgba| ExtendedMaterial {
        base: StandardMaterial {
            base_color: c,
            emissive: e,
            perceptual_roughness: 0.55,
            reflectance: 0.3,
            ..default()
        },
        extension: Cel { cel, ..default() },
    };
    let mut pieces = HashMap::new();
    let mut paint_mats = HashMap::new();
    for piece in Piece::ALL {
        let art = model::build(piece, &data.kind(piece.kind()).anim);
        let list: Vec<(Paint, Handle<Mesh>)> = art.into_meshes().into_iter().map(|(p, m)| (p, meshes.add(m))).collect();
        for (p, _) in &list {
            paint_mats.entry(*p).or_insert_with(|| {
                let [r, g, b] = model::colour(*p);
                mats.add(make(Color::srgb_u8(r, g, b), LinearRgba::BLACK))
            });
        }
        pieces.insert(piece, list);
    }
    let mut sensor = HashMap::new();
    for m in [Mind::Idle, Mind::Suspicious, Mind::Engaged, Mind::Searching, Mind::Stunned, Mind::Destroyed] {
        let (c, glow) = sensor_colour(m);
        sensor.insert(mind_key(m), mats.add(make(c, LinearRgba::from(c) * glow)));
    }
    sensor.insert(TELL_KEY, mats.add(make(TELL.0, LinearRgba::from(TELL.0) * TELL.1)));
    let ball_mat = |c: Color, glow: f32| StandardMaterial {
        base_color: c.with_alpha(0.55),
        emissive: LinearRgba::from(c) * glow,
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    };
    Assets3d {
        pieces,
        mats: paint_mats,
        sensor,
        ball: meshes.add(Sphere::new(1.0).mesh().ico(2).expect("a sphere")),
        ball_mats: [
            std_mats.add(ball_mat(Color::srgb_u8(120, 220, 255), 12.0)),
            std_mats.add(ball_mat(Color::srgb_u8(255, 150, 60), 10.0)),
        ],
    }
}

/// A machine's drawing state on this client.
#[derive(Component)]
pub struct MachineVisual {
    gait: Option<Gait>,
    last: Option<Vec3>,
    /// Each posed piece's entity, in `model::pose_pieces` order.
    pieces: Vec<Entity>,
    /// Each piece's sensor meshes (their material follows the mind).
    sensors: Vec<Entity>,
    broken: u16,
    pod_up: f32,
    slump: f32,
    clock: f32,
    /// Seconds a SKITTER has held on (its lamp blinks faster).
    latch_s: f32,
}

/// A falling part (it drops and tumbles, then lies still for the wreck's time).
#[derive(Component)]
struct Debris {
    vel: Vec3,
    spin: Vec3,
    life: f32,
}

/// A flash ball growing and fading (a burst, a pop).
#[derive(Component)]
struct FlashBall {
    age: f32,
    life: f32,
    radius: f32,
}

#[derive(Resource, Default)]
struct Flashes(Vec<(Vec3, f32, usize)>);

#[allow(clippy::too_many_arguments)]
fn add_visuals(
    data: Res<MachinesData>,
    new: Query<(Entity, &MachineTag), Without<MachineVisual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<CelMaterial>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut assets: Local<Option<Assets3d>>,
    mut commands: Commands,
) {
    if new.is_empty() {
        return;
    }
    let a = assets.get_or_insert_with(|| build_assets(&data, &mut meshes, &mut mats, &mut std_mats));
    for (e, tag) in &new {
        let spec = data.kind(tag.kind);
        // the pieces in `pose_pieces` order: the body, its rigid parts, then each leg's thigh and shin
        let mut order: Vec<Piece> = Vec::new();
        match tag.kind {
            Kind::Hound => order.extend([Piece::HoundBody, Piece::HoundHead, Piece::HoundBattery, Piece::HoundPod]),
            Kind::Skitter => order.push(Piece::SkitterBody),
        }
        let (thigh, shin) = match tag.kind {
            Kind::Hound => (Piece::HoundThigh, Piece::HoundShin),
            Kind::Skitter => (Piece::SkitterThigh, Piece::SkitterShin),
        };
        for _ in &spec.anim.legs {
            order.extend([thigh, shin]);
        }
        let mut pieces = Vec::new();
        let mut sensors = Vec::new();
        for piece in order {
            let pe = commands
                .spawn((Name::new(format!("{piece:?}")), Transform::default(), Visibility::default(), ChildOf(e)))
                .id();
            for (paint, mesh) in &a.pieces[&piece] {
                let mat = if *paint == model::SENSOR { a.sensor[&0].clone() } else { a.mats[paint].clone() };
                let me =
                    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat), Transform::default(), ChildOf(pe))).id();
                if *paint == model::SENSOR {
                    commands.entity(me).insert(NotShadowCaster);
                    sensors.push(me);
                }
            }
            pieces.push(pe);
        }
        commands.entity(e).insert((
            Transform::IDENTITY,
            Visibility::default(),
            MachineVisual {
                gait: None,
                last: None,
                pieces,
                sensors,
                broken: 0,
                pod_up: 0.0,
                slump: 0.0,
                clock: 0.0,
                latch_s: 0.0,
            },
            SensorMats(a.sensor.clone()),
            DebrisLook { ball: a.ball.clone(), ball_mats: a.ball_mats.clone() },
        ));
    }
}

/// The sensor's materials, on each machine (so posing needs no shared state).
#[derive(Component, Clone)]
struct SensorMats(HashMap<u8, Handle<CelMaterial>>);

#[derive(Component, Clone)]
struct DebrisLook {
    ball: Handle<Mesh>,
    ball_mats: [Handle<StandardMaterial>; 2],
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pose_machines(
    time: Res<Time>,
    data: Res<MachinesData>,
    level: Option<Res<CurrentLevel>>,
    mut machines: Query<(&MachineTag, &MachineMove, &MachineStatus, &mut MachineVisual, &SensorMats)>,
    mut tfs: Query<(&mut Transform, &mut Visibility, &GlobalTransform), Without<MachineVisual>>,
    mut sensor_mats: Query<&mut MeshMaterial3d<CelMaterial>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs().clamp(1e-4, 0.1);
    let Some(level) = level else { return };
    let world = &level.world;
    let ground = |p: Vec3| world.raycast(p + Vec3::Y * 0.8, Vec3::NEG_Y, 2.4).map_or(p.y, |(t, _)| p.y + 0.8 - t);
    for (tag, mv, st, mut vis, sensors) in &mut machines {
        let vis = &mut *vis;
        let spec = data.kind(tag.kind);
        let anim = &spec.anim;
        let status = st.0;
        vis.clock += dt;
        let pose = MachinePose { pos: mv.pos, yaw: mv.yaw, crouch: mv.crouch };
        let vel = vis.last.map_or(Vec3::ZERO, |l| (mv.pos - l) / dt);
        vis.last = Some(mv.pos);
        let dead = status.mind == Mind::Destroyed;
        let airborne = tag.kind == Kind::Skitter && status.act == Act::Melee;
        let latched = status.latch.is_some();
        vis.latch_s = if latched { vis.latch_s + dt } else { 0.0 };
        // the legs step over the ground (a leaping or latched SKITTER tucks them; a wreck's stop where they were)
        let gait = vis.gait.get_or_insert_with(|| Gait::new(&pose, anim, &ground));
        if !dead && !airborne && !latched {
            gait.step(anim, &pose, Vec3::new(vel.x, 0.0, vel.z), dt, &ground);
        }
        let moving = Vec3::new(vel.x, 0.0, vel.z).length() > 0.3;
        let (mut lift, mut pitch) = gait.body_lift(anim, &pose, moving);
        if airborne || latched {
            lift = 0.0;
            pitch = 0.0;
        }
        vis.slump = if dead { (vis.slump + dt * 2.5).min(1.0) } else { 0.0 };
        lift -= vis.slump * anim.body_h * 0.55;
        pitch += vis.slump * 0.12;
        let want_pod = if matches!(status.act, Act::BurstWindup | Act::Burst) { 1.0 } else { 0.0 };
        vis.pod_up += (want_pod - vis.pod_up) * (dt * 10.0).min(1.0);
        let body = model::body_transform(spec, &pose, lift, pitch);
        let feet: Vec<Vec3> = if airborne || latched {
            anim.legs
                .iter()
                .map(|l| {
                    let r = vetf_sim::machines::gait::rest(&pose, anim, l);
                    let h = body.translation.y - anim.body_h * 0.45;
                    pose.pos + (r - pose.pos) * 0.7 + Vec3::Y * (h - pose.pos.y)
                })
                .collect()
        } else {
            gait.feet.iter().map(|f| f.at).collect()
        };
        let posed: Vec<Posed> = model::pose_pieces(tag.kind, spec, &body, &feet, mv.look, vis.pod_up);
        let newly = status.broken & !vis.broken;
        vis.broken = status.broken;
        for (p, &e) in posed.iter().zip(&vis.pieces) {
            let Ok((mut tf, mut v, gt)) = tfs.get_mut(e) else { continue };
            let broken = p.part.is_some_and(|i| status.broken & (1 << i) != 0) && p.piece.kind() == Kind::Hound;
            if broken {
                if p.part.is_some_and(|i| newly & (1 << i) != 0) && *v != Visibility::Hidden {
                    // it falls off: its meshes move to a debris entity where it was
                    let away = (gt.translation() - body.translation).normalize_or(Vec3::Y);
                    let falling = commands
                        .spawn((
                            Name::new("Machine debris"),
                            Transform::from_matrix(gt.to_matrix()),
                            Visibility::default(),
                            Debris { vel: away * 1.6 + Vec3::Y * 2.2, spin: away.cross(Vec3::Y) * 6.0, life: 30.0 },
                            DespawnOnExit(AppState::InGame),
                        ))
                        .id();
                    commands.entity(e).insert(MovePiece(falling));
                }
                *v = Visibility::Hidden;
                continue;
            }
            *tf = p.at;
        }
        // the sensor light
        let key = match status.mind {
            Mind::Stunned if (vis.clock * 13.0).sin() < -0.2 => 5,
            _ if latched => {
                // faster and faster toward the discharge
                let rate = 5.0 + vis.latch_s * 14.0;
                if (vis.latch_s * rate).sin() > 0.0 { 2 } else { 5 }
            }
            // an attack winding up: the tell
            Mind::Engaged if matches!(status.act, Act::BurstWindup | Act::MeleeWindup) => {
                if (vis.clock * TELL_HZ).fract() < 0.5 { TELL_KEY } else { mind_key(Mind::Engaged) }
            }
            m => mind_key(m),
        };
        let want = &sensors.0[&key];
        for &s in &vis.sensors {
            if let Ok(mut m) = sensor_mats.get_mut(s)
                && m.0 != *want
            {
                m.0 = want.clone();
            }
        }
    }
}

/// Moves a broken piece's meshes to its debris entity.
#[derive(Component)]
struct MovePiece(Entity);

fn debris(
    time: Res<Time>,
    level: Option<Res<CurrentLevel>>,
    moving: Query<(Entity, &MovePiece, &Children)>,
    mut parts: Query<(Entity, &mut Transform, &mut Debris)>,
    mut commands: Commands,
) {
    for (e, mv, children) in &moving {
        for c in children.iter() {
            commands.entity(c).insert(ChildOf(mv.0));
        }
        commands.entity(e).remove::<MovePiece>();
    }
    let dt = time.delta_secs().clamp(1e-4, 0.1);
    for (e, mut tf, mut d) in &mut parts {
        d.life -= dt;
        if d.life <= 0.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        if d.vel == Vec3::ZERO {
            continue;
        }
        d.vel.y -= 18.0 * dt;
        let next = tf.translation + d.vel * dt;
        let floor = level
            .as_ref()
            .and_then(|l| l.world.raycast(tf.translation + Vec3::Y * 0.3, Vec3::NEG_Y, 3.0))
            .map(|(t, _)| tf.translation.y + 0.3 - t);
        if let Some(f) = floor
            && next.y <= f + 0.04
            && d.vel.y < 0.0
        {
            tf.translation.y = f + 0.04;
            d.vel = Vec3::ZERO;
            continue;
        }
        tf.translation = next;
        let s = d.spin * dt;
        tf.rotate(Quat::from_scaled_axis(s));
    }
}

#[allow(clippy::too_many_arguments)]
fn machine_news(
    mut news: Query<&mut MessageReceiver<MachineNews>, With<Client>>,
    mut feedback: ResMut<Feedback>,
    mut flashes: ResMut<Flashes>,
) {
    for mut r in &mut news {
        for n in r.receive() {
            match n {
                MachineNews::Shot { from, to } => {
                    let dir = (to - from).normalize_or(Vec3::NEG_Z);
                    feedback.tracers.push((from, to, 0.0, false, 1.0, false));
                    feedback.flashes.push(crate::render::muzzle_flash::MuzzleFlash {
                        at: from,
                        dir,
                        size: 0.7,
                        own: false,
                    });
                    feedback.impacts.push((to, -dir));
                }
                MachineNews::Burst { at, radius } => flashes.0.push((at, radius, 1)),
                MachineNews::Pop { at } => flashes.0.push((at, 0.9, 0)),
                MachineNews::Broke { .. } | MachineNews::Chirp { .. } => {}
            }
        }
    }
}

fn flash_balls(
    time: Res<Time>,
    mut flashes: ResMut<Flashes>,
    looks: Query<&DebrisLook>,
    mut balls: Query<(Entity, &mut Transform, &mut FlashBall)>,
    mut commands: Commands,
) {
    if let Some(look) = looks.iter().next() {
        for (at, radius, kind) in flashes.0.drain(..) {
            commands.spawn((
                Name::new("Machine flash"),
                Mesh3d(look.ball.clone()),
                MeshMaterial3d(look.ball_mats[kind.min(1)].clone()),
                Transform::from_translation(at).with_scale(Vec3::splat(0.1)),
                FlashBall { age: 0.0, life: 0.35, radius },
                NotShadowCaster,
                DespawnOnExit(AppState::InGame),
            ));
        }
    } else {
        flashes.0.clear();
    }
    let dt = time.delta_secs();
    for (e, mut tf, mut b) in &mut balls {
        b.age += dt;
        let k = (b.age / b.life).min(1.0);
        tf.scale = Vec3::splat((b.radius * (0.25 + 0.75 * k.sqrt())).max(0.05) * (1.0 - k * k).max(0.05));
        if b.age >= b.life {
            commands.entity(e).try_despawn();
        }
    }
}

/// The salvage readout over the bottom of the screen while the local player stands by a wreck.
#[derive(Component)]
struct WreckReadout;

#[allow(clippy::type_complexity)]
fn wreck_readout(
    data: Res<MachinesData>,
    me: Query<&PlayerMove, (With<PlayerId>, With<Controlled>)>,
    wrecks: Query<(&MachineTag, &MachineMove, &MachineWreck)>,
    mut readout: Query<(&mut Text, &mut Visibility), With<WreckReadout>>,
    mut commands: Commands,
) {
    let near = me.iter().next().and_then(|m| {
        wrecks
            .iter()
            .filter(|(_, w, _)| w.pos.distance(m.0.pos) < 3.0)
            .min_by(|a, b| a.1.pos.distance(m.0.pos).total_cmp(&b.1.pos.distance(m.0.pos)))
    });
    let text = near.map(|(tag, _, w)| {
        let name = &data.kind(tag.kind).name;
        if w.0.is_empty() {
            format!("{name} WRECK · NOTHING LEFT")
        } else {
            format!("{name} WRECK · {}", drops::describe(&w.0))
        }
    });
    match (readout.single_mut(), text) {
        (Ok((mut t, mut v)), Some(s)) => {
            if t.0 != s {
                t.0 = s;
            }
            *v = Visibility::Inherited;
        }
        (Ok((_, mut v)), None) => *v = Visibility::Hidden,
        (Err(_), Some(s)) => {
            commands.spawn((
                Name::new("Wreck readout"),
                WreckReadout,
                Text::new(s),
                TextFont::from_font_size(18.0),
                TextColor(Color::srgb_u8(236, 230, 214)),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Percent(24.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::justify(Justify::Center),
                DespawnOnExit(AppState::InGame),
            ));
        }
        (Err(_), None) => {}
    }
}
