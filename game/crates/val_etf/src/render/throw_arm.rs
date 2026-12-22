//! The palm launch (DESIGN_DELTAS.md section 121): how a robot throws. The thrown thing hovers before the open right
//! palm, held by a magnet; holding the throw draws the arm back while the ring in the palm brightens, and the release
//! thrusts the palm out and fires it. A link spike's stab is the same arm: drawn back, then driven out with the spike's
//! point ahead. First person (our own arms, `fp_arms`) and everyone else's bodies (`rain`) alike, for every throwable.
//!
//! The picture only: the simulation's hand ([`ThrowHand`]: what is in it, its charge, its wind-up and recovery) decides
//! when anything leaves it. Poses are data (`player_anim.ron` `palm_throw`).

use super::fp_arms::{FpArms, FpRig};
use super::rain::{PlayerAnimData, RainRig};
use super::rain_ik::{ArmChain, Limb, reach};
use super::throw_fx::{SPIKE_FLIGHT, knife_rotation};
use super::{PlayerVisual, Viewmodel};
use crate::AppState;
use crate::config::Data;
use bevy::ecs::query::QueryFilter;
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::Deserialize;
use vetf_net::{PlayerItems, Vitals};
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::throwable::{ThrowHand, ThrowKind, ThrowStyle, ThrowablesFile};
use vetf_sim::weapon::secs_to_ticks;

pub struct ThrowArmPlugin;

impl Plugin for ThrowArmPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (step_throw_arms.before(super::fp_arms::pose_fp_arms), sync_palms.after(step_throw_arms))
                .run_if(in_state(AppState::InGame)),
        );
    }
}

// ---------------------------------------------------------------------------------------------- data

/// `player_anim.ron` `palm_throw`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PalmThrowData {
    /// The open hand (`hands.poses`).
    pub fingers: String,
    /// The arm comes up over this, and the pose eases toward its goal with this time constant (s).
    pub rise_s: f32,
    pub smooth_s: f32,
    /// The end of the recovery: the arm kicks back over `kick_s`, then sinks away over the last `lower_s`.
    pub kick_s: f32,
    pub lower_s: f32,
    /// How far off the palm a grenade's middle and a link spike's balance point hover (m).
    pub hover_m: f32,
    pub spike_hover_m: f32,
    /// The ring in the palm: its radius and thickness, how far off the palm, its colour (linear), and its glow at
    /// rest, at a full charge and at the release.
    pub ring_m: (f32, f32, f32),
    pub ring_color: (f32, f32, f32),
    pub ring_glow: (f32, f32, f32),
    /// First person: in view axes (+X right, +Y up, -Z ahead) from the eye. Everyone else: the player's axes from the
    /// right shoulder, turned by the look's pitch.
    pub first_person: ArmPoses,
    pub third_person: ArmPoses,
}

/// The arm's poses.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ArmPoses {
    /// Out of the way (it comes up from here and sinks back).
    pub away: PalmData,
    /// In hand; drawn back at a full charge; the thrust, overhand and underhand; the kick after it.
    pub hold: PalmData,
    pub charge: PalmData,
    pub fire: PalmData,
    pub fire_low: PalmData,
    pub kick: PalmData,
    /// A stab: drawn back, driven out.
    pub stab_back: PalmData,
    pub stab_out: PalmData,
    /// The elbow bends toward itself (first person: the shoulder) plus this.
    pub pole: (f32, f32, f32),
}

/// Where the palm is, the way it faces and the way its fingers point.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PalmData {
    pub at: (f32, f32, f32),
    pub faces: (f32, f32, f32),
    pub fingers: (f32, f32, f32),
}

fn v3(t: (f32, f32, f32)) -> Vec3 {
    Vec3::new(t.0, t.1, t.2)
}

// ---------------------------------------------------------------------------------------------- the pose

/// The right hand's socket frame (the same in every body): the palm faces its +X, the fingers point this way, and the
/// palm's middle is here (m, at the arm's own size).
const FINGERS: Vec3 = Vec3::new(0.0, -0.6, 0.8);
const PALM: Vec3 = Vec3::new(0.012, -0.012, -0.012);

/// A palm's place: where, which way it faces, which way its fingers point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palm {
    pub at: Vec3,
    pub faces: Vec3,
    pub fingers: Vec3,
}

impl From<PalmData> for Palm {
    fn from(p: PalmData) -> Palm {
        Palm {
            at: v3(p.at),
            faces: v3(p.faces).normalize_or(Vec3::NEG_Z),
            fingers: v3(p.fingers).normalize_or(Vec3::Y),
        }
    }
}

impl Palm {
    pub fn lerp(self, to: Palm, t: f32) -> Palm {
        let t = t.clamp(0.0, 1.0);
        Palm {
            at: self.at.lerp(to.at, t),
            faces: self.faces.lerp(to.faces, t).normalize_or(to.faces),
            fingers: self.fingers.lerp(to.fingers, t).normalize_or(to.fingers),
        }
    }

    /// Where the right hand's socket goes to put the palm here (`scale`: the arm's size).
    pub fn socket(&self, scale: f32) -> Affine3A {
        let basis = |n: Vec3, along: Vec3| {
            let f = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
            Quat::from_mat3(&Mat3::from_cols(n, f, n.cross(f)))
        };
        let rot = basis(self.faces, self.fingers) * basis(Vec3::X, FINGERS).inverse();
        Affine3A::from_rotation_translation(rot, self.at - rot * PALM * scale)
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The arm's goal for what the hand is doing (None: nothing, the arm is free).
pub fn goal(
    poses: &ArmPoses,
    d: &PalmThrowData,
    hand: &ThrowHand,
    data: &ThrowablesFile,
    tick_hz: u32,
) -> Option<Palm> {
    let p = |x: PalmData| Palm::from(x);
    let hz = tick_hz.max(1) as f32;
    if hand.slash > 0 {
        let s = &data.knife.slash;
        let t = s.total_s - hand.slash as f32 / hz;
        // Drawn back over the first half of the wind-up, out by the hit, and back to the hold.
        let half = s.hit_s * 0.5;
        return Some(if t < half {
            p(poses.hold).lerp(p(poses.stab_back), ease(t / half.max(1e-3)))
        } else if t < s.hit_s {
            p(poses.stab_back).lerp(p(poses.stab_out), ease((t - half) / (s.hit_s - half).max(1e-3)))
        } else {
            p(poses.stab_out).lerp(p(poses.hold), ease((t - s.hit_s) / (s.total_s - s.hit_s).max(1e-3)))
        });
    }
    let drawn = p(poses.hold).lerp(p(poses.charge), ease(hand.charge_fraction(&data.throw, tick_hz)));
    if let Some(w) = hand.windup {
        let total = if w.kind == ThrowKind::Knife { data.knife.windup_s } else { data.throw.windup_s };
        let u = 1.0 - w.left as f32 / secs_to_ticks(total, tick_hz).max(1) as f32;
        let out = if w.style == ThrowStyle::Underhand { poses.fire_low } else { poses.fire };
        // It gathers a little further back first, then thrusts: out as the thing leaves.
        let back = drawn.lerp(p(poses.charge), 0.5);
        return Some(if u < 0.4 {
            drawn.lerp(back, ease(u / 0.4))
        } else {
            back.lerp(p(out), ((u - 0.4) / 0.6).powi(2))
        });
    }
    if hand.recover > 0 {
        let left = hand.recover as f32 / hz;
        return Some(if left > d.lower_s {
            p(poses.kick).lerp(p(poses.fire), ease((left - d.lower_s) / d.kick_s.max(1e-3)))
        } else {
            p(poses.away).lerp(p(poses.kick), ease(left / d.lower_s.max(1e-3)))
        });
    }
    hand.selected.map(|_| drawn)
}

/// What is in the palm now: the picked thing until it leaves (a spike through its stab too).
pub fn in_palm(hand: &ThrowHand) -> Option<ThrowKind> {
    hand.selected.or(hand.windup.map(|w| w.kind)).or((hand.slash > 0).then_some(ThrowKind::Knife))
}

/// A player's launching arm, drawn: eased toward its goals each frame.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ThrowArm {
    /// How far the arm is up (0 free .. 1 on the pose).
    pub w: f32,
    pub palm: Palm,
    /// The ring's glow now.
    pub glow: f32,
    pub kind: Option<ThrowKind>,
}

/// One frame of `dt` toward `goal` (None: the arm goes free).
pub fn step_arm(was: Option<ThrowArm>, goal: Option<Palm>, away: Palm, d: &PalmThrowData, dt: f32) -> Option<ThrowArm> {
    let mut arm = was.unwrap_or(ThrowArm { w: 0.0, palm: away, glow: 0.0, kind: None });
    let step = dt / d.rise_s.max(1e-3);
    arm.w = (arm.w + if goal.is_some() { step } else { -step }).clamp(0.0, 1.0);
    let Some(goal) = goal else { return (arm.w > 0.0).then_some(arm) };
    arm.palm = arm.palm.lerp(goal, 1.0 - (-dt / d.smooth_s.max(1e-4)).exp());
    Some(arm)
}

#[allow(clippy::type_complexity)]
fn step_throw_arms(
    mut commands: Commands,
    time: Res<Time>,
    anim: Res<PlayerAnimData>,
    data: Res<Data>,
    players: Query<
        (Entity, &PlayerItems, &Vitals, Option<&ThrowArm>, Has<Controlled>),
        Or<(With<Controlled>, With<PlayerVisual>)>,
    >,
) {
    let d = &anim.palm_throw;
    let hz = data.net.tick_hz;
    for (e, items, vitals, was, own) in &players {
        let hand = &items.0.throw;
        let poses = if own { &d.first_person } else { &d.third_person };
        let goal = if vitals.health.dead { None } else { goal(poses, d, hand, &data.throwables, hz) };
        // Dead: the arm is the body's at once.
        let was = was.copied().filter(|_| !vitals.health.dead);
        let next = step_arm(was, goal, poses.away.into(), d, time.delta_secs()).map(|mut a| {
            let (rest, full, shot) = d.ring_glow;
            a.glow = if hand.recover > 0 {
                shot * (hand.recover as f32 / hz.max(1) as f32 / d.lower_s.max(1e-3)).min(1.0)
            } else {
                rest + (full - rest) * hand.charge_fraction(&data.throwables.throw, hz)
            };
            a.kind = goal.and(in_palm(hand));
            a
        });
        match next {
            Some(a) => {
                commands.entity(e).try_insert(a);
            }
            None if was.is_some() || vitals.health.dead => {
                commands.entity(e).try_remove::<ThrowArm>();
            }
            None => {}
        }
    }
}

/// Everyone else's right arm onto its throwing pose, over whatever the clips and the gun did with it: the pose hangs
/// from the shoulder and turns with the look's `pitch`.
pub fn reach_throw<F: QueryFilter>(
    transforms: &mut Query<&mut Transform, F>,
    parent: Affine3A,
    right: &ArmChain,
    limb: &Limb,
    pitch: f32,
    arm: &ThrowArm,
    d: &PalmThrowData,
) {
    let turn = Quat::from_rotation_x(pitch);
    let palm =
        Palm { at: limb.shoulder + turn * arm.palm.at, faces: turn * arm.palm.faces, fingers: turn * arm.palm.fingers };
    let pole = limb.elbow + v3(d.third_person.pole);
    reach(transforms, parent, right, palm.socket(1.0), pole, ease(arm.w), None);
}

// ---------------------------------------------------------------------------------------------- what is in the palm

/// The ring and the thing hovering before a palm, under its hand socket.
#[derive(Component)]
struct PalmFx {
    player: Entity,
    socket: Entity,
    kind: Option<ThrowKind>,
    ring: Handle<StandardMaterial>,
}

/// The thing itself, under [`PalmFx`].
#[derive(Component)]
struct PalmItem;

/// Where a thing hovers in the hand socket's frame: a grenade stands off the palm along its own length; a link spike
/// points away from it.
pub fn hover(kind: ThrowKind, d: &PalmThrowData) -> Transform {
    if kind == ThrowKind::Knife {
        Transform::from_translation(PALM + Vec3::X * d.spike_hover_m).with_rotation(knife_rotation(Vec3::X, 0.0))
    } else {
        Transform::from_translation(PALM + Vec3::X * d.hover_m).with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::X))
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_palms(
    mut commands: Commands,
    anim: Res<PlayerAnimData>,
    server: Res<AssetServer>,
    players: Query<(Entity, &ThrowArm, Has<Controlled>, Option<&Children>)>,
    own: Query<&FpRig, With<FpArms>>,
    viewmodel: Query<&Visibility, With<Viewmodel>>,
    bodies: Query<&RainRig>,
    mut palms: Query<(Entity, &mut PalmFx, Option<&Children>)>,
    items: Query<(), With<PalmItem>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ring_mesh: Local<Option<Handle<Mesh>>>,
) {
    let d = &anim.palm_throw;
    // Our own shows once the gun is away (before that the hand is still on it).
    let gun_out = viewmodel.iter().next().is_some_and(|v| *v != Visibility::Hidden);
    let socket_of = |own_player: bool, children: Option<&Children>| {
        if own_player {
            own.iter().next().filter(|_| !gun_out).map(FpRig::right_socket)
        } else {
            children.into_iter().flatten().find_map(|c| bodies.get(*c).ok()).map(RainRig::right_socket)
        }
    };
    let (r, g, b) = d.ring_color;
    let glow = |a: &ThrowArm| LinearRgba::rgb(r, g, b) * a.glow;
    for (e, mut fx, children) in &mut palms {
        let now = players.get(fx.player).ok().and_then(|(_, a, o, c)| Some((a, socket_of(o, c)?)));
        let Some((arm, _)) = now.filter(|(_, s)| *s == fx.socket) else {
            commands.entity(e).despawn();
            continue;
        };
        if let Some(mut m) = materials.get_mut(&fx.ring) {
            m.emissive = glow(arm);
        }
        if fx.kind != arm.kind {
            fx.kind = arm.kind;
            for c in children.into_iter().flatten().filter(|c| items.contains(**c)) {
                commands.entity(*c).despawn();
            }
            spawn_item(&mut commands, &server, e, arm.kind, d);
        }
    }
    for (player, arm, o, children) in &players {
        let Some(socket) = socket_of(o, children) else { continue };
        if palms.iter().any(|(_, fx, _)| fx.player == player) {
            continue;
        }
        let (radius, thick, off) = d.ring_m;
        let mesh = ring_mesh
            .get_or_insert_with(|| {
                meshes.add(Torus { minor_radius: thick, major_radius: radius }.mesh().minor_resolution(8))
            })
            .clone();
        let ring = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(r * 0.3, g * 0.3, b * 0.3),
            emissive: glow(arm),
            ..default()
        });
        let palm = commands
            .spawn((
                Name::new("Palm launcher"),
                PalmFx { player, socket, kind: arm.kind, ring: ring.clone() },
                Transform::default(),
                Visibility::Inherited,
                ChildOf(socket),
            ))
            .with_child((
                Mesh3d(mesh),
                MeshMaterial3d(ring),
                Transform::from_translation(PALM + Vec3::X * off)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::X)),
                NotShadowCaster,
            ))
            .id();
        spawn_item(&mut commands, &server, palm, arm.kind, d);
    }
}

fn spawn_item(commands: &mut Commands, server: &AssetServer, palm: Entity, kind: Option<ThrowKind>, d: &PalmThrowData) {
    let Some(kind) = kind else { return };
    let (path, centre) = match kind {
        ThrowKind::Knife => (SPIKE_FLIGHT.to_string(), 0.0),
        _ => match ItemVisuals::embedded().throw_model(kind, false) {
            Some((path, centre)) => (path.to_string(), centre),
            None => return,
        },
    };
    commands.spawn((PalmItem, hover(kind, d), Visibility::Inherited, ChildOf(palm))).with_child((
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
        Transform::from_xyz(0.0, -centre, 0.0),
        Visibility::Inherited,
    ));
}

#[cfg(test)]
mod tests {
    use super::super::rain::SOCKET_HAND_R;
    use super::*;
    use vetf_sim::GameData;
    use vetf_sim::throwable::{ThrowKit, Windup};

    fn hand(kind: ThrowKind) -> ThrowHand {
        ThrowHand { selected: Some(kind), ..ThrowHand::new(ThrowKit::default()) }
    }

    /// The socket puts the palm where the pose says, facing its way, fingers along theirs, without mirroring the hand.
    #[test]
    fn the_socket_puts_the_palm_on_its_pose() {
        for scale in [1.0, 1.1] {
            let p = Palm { at: Vec3::new(0.1, 0.2, -0.5), faces: Vec3::NEG_Z, fingers: Vec3::Y };
            let s = p.socket(scale);
            let (_, rot, at) = s.to_scale_rotation_translation();
            assert!((at + rot * PALM * scale).abs_diff_eq(p.at, 1e-5));
            assert!((rot * Vec3::X).abs_diff_eq(Vec3::NEG_Z, 1e-5) && (rot * FINGERS).abs_diff_eq(Vec3::Y, 1e-5));
            assert!((s.matrix3.determinant() - 1.0).abs() < 1e-4);
        }
    }

    /// Idle: no arm. In hand: the hold; charging draws it back; the palm is right out as the thing leaves, faces ahead,
    /// and ends the recovery out of the way. A stab is out as it lands. Both views.
    #[test]
    fn the_arm_follows_the_hand() {
        let game = GameData::embedded();
        let (t, hz) = (&game.throwables, game.net.tick_hz);
        let d = &PlayerAnimData::embedded().palm_throw;
        for poses in [&d.first_person, &d.third_person] {
            let at = |h: &ThrowHand| goal(poses, d, h, t, hz).map(|p| p.at);
            let near = |a: Option<Vec3>, p: PalmData| a.is_some_and(|a| a.distance(v3(p.at)) < 0.03);
            assert_eq!(at(&ThrowHand::new(ThrowKit::default())), None);
            assert!(near(at(&hand(ThrowKind::Smoke)), poses.hold));
            let full = ThrowHand { charge_ticks: 10_000, ..hand(ThrowKind::Smoke) };
            assert!(near(at(&full), poses.charge));
            for kind in [ThrowKind::Smoke, ThrowKind::Knife] {
                let windup = Windup { kind, left: 0, style: ThrowStyle::Overhand, charge: 0 };
                let h = ThrowHand { windup: Some(windup), selected: None, ..hand(kind) };
                assert!(near(at(&h), poses.fire), "{kind:?}");
                assert_eq!(in_palm(&h), Some(kind));
                let low = Windup { style: ThrowStyle::Underhand, ..windup };
                assert!(near(at(&ThrowHand { windup: Some(low), ..h }), poses.fire_low));
            }
            let after = ThrowHand { selected: None, recover: 1, ..hand(ThrowKind::Smoke) };
            assert_eq!(in_palm(&after), None);
            assert!(at(&after).unwrap().distance(v3(poses.away.at)) < 0.06);
            let k = &t.knife.slash;
            let slash = secs_to_ticks(k.total_s - k.hit_s, hz);
            let stab = ThrowHand { slash, ..hand(ThrowKind::Knife) };
            assert!(near(at(&stab), poses.stab_out) || at(&stab).unwrap().z < v3(poses.hold.at).z - 0.1);
            // The palm faces ahead as it fires, and reaches further than the hold.
            assert!(Palm::from(poses.fire).faces.z < -0.9 && poses.fire.at.2 < poses.hold.at.2);
            assert!(poses.charge.at.2 > poses.hold.at.2, "drawn back");
        }
    }

    /// The recovery has room for the kick and the sinking arm, for a grenade and for a spike.
    #[test]
    fn the_palm_data_is_sane() {
        let t = &GameData::embedded().throwables;
        let anim = PlayerAnimData::embedded();
        let d = &anim.palm_throw;
        assert!(d.lower_s + d.kick_s <= t.throw.recover_s + 1e-4 && d.lower_s + d.kick_s <= t.knife.recover_s + 1e-4);
        assert!(d.rise_s > 0.0 && d.smooth_s > 0.0 && d.smooth_s < t.knife.windup_s * 0.25);
        assert!(anim.hands.pose(&d.fingers).is_some(), "the open hand's fingers");
        assert!(d.ring_glow.0 < d.ring_glow.1 && d.ring_glow.1 <= d.ring_glow.2, "brighter as it charges");
        assert!(SOCKET_HAND_R.ends_with("HandR"));
    }

    /// The arm comes up, holds, and goes free again; the thing hovers on the palm's side, a spike's point away from it.
    #[test]
    fn the_arm_rises_and_goes_free() {
        let d = &PlayerAnimData::embedded().palm_throw;
        let (away, hold) = (Palm::from(d.first_person.away), Palm::from(d.first_person.hold));
        let mut arm = None;
        for _ in 0..60 {
            arm = step_arm(arm, Some(hold), away, d, 1.0 / 60.0);
        }
        let up = arm.unwrap();
        assert!(up.w == 1.0 && up.palm.at.distance(hold.at) < 1e-2);
        for _ in 0..60 {
            arm = step_arm(arm, None, away, d, 1.0 / 60.0);
        }
        assert_eq!(arm, None);
        for kind in ThrowKind::ALL {
            assert!(hover(kind, d).translation.x > PALM.x + 0.03, "{kind:?}");
        }
        let tip = hover(ThrowKind::Knife, d).rotation * Vec3::NEG_Y;
        assert!(tip.abs_diff_eq(Vec3::X, 1e-4), "{tip}");
    }
}
