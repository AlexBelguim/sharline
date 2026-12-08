//! Hands on guns: where each gun wants hands, measured from its own nodes once it is assembled, and a two-bone IK
//! that puts Rain's hands there. Shared by her third-person body ([`super::rain`]) and the first-person arms
//! ([`super::fp_arms`]).
//!
//! Everything is found by the socket convention (art/WEAPON_MODULAR_SPEC.md), so a gun that lands later with the same
//! sockets works without code: the grip is the gun's origin, the support hand goes on `*_SOCKET_LeftHand` (an
//! attached foregrip's or launcher's before the gun's own: the deepest one), the reload's hand on `*_SOCKET_Mag`, and
//! the stock's butt is the rear face of whatever hangs on `*_SOCKET_Stock` (its `*ButtPad` mesh when it has one). A
//! gun without a stock (a pistol) has no butt: it is held in the hand, not at the shoulder.

use super::rain::PlayerAnimData;
use super::{HeldGun, Viewmodel};
use crate::weapon_models::Assembling;
use bevy::camera::primitives::Aabb;
use bevy::ecs::query::QueryFilter;
use bevy::math::Affine3A;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::f32::consts::PI;

/// Where a gun wants hands, in its own frame (its root node, glTF weapon axes: the grip at the origin, the muzzle
/// along +Z, up +Y, the gun's left +X), and how each hand holds it.
#[derive(Component, Debug, Clone, PartialEq, Default)]
pub struct GunGrips {
    /// The support hand's socket, at rest.
    pub left: Option<Transform>,
    /// Its node, followed while it moves (the Bison's pump rides on its pump).
    pub left_node: Option<Entity>,
    /// The middle of the stock's butt (its rear face). None: no stock, held in the hand.
    pub butt: Option<Vec3>,
    /// The magazine socket.
    pub mag: Option<Vec3>,
    /// The grip kinds (`player_anim.ron` `hands.grips`) of the right hand and of the support hand.
    pub right_kind: String,
    pub support_kind: String,
}

// ---------------------------------------------------------------------------------------------- hand data

/// `player_anim.ron` `hands`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HandsData {
    pub right: Vec<KindRule>,
    pub default_right: String,
    pub support: Vec<KindRule>,
    pub default_support: String,
    pub grips: BTreeMap<String, GripData>,
    pub poses: BTreeMap<String, FingerPose>,
    pub reload_pose: String,
    /// The shares of the wrist's twist the forearm and its twist bone take ([`ArmRoll`]).
    pub forearm_twist: (f32, f32),
}

/// A grip kind for names that contain `text`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct KindRule {
    pub text: String,
    pub kind: String,
}

/// How a hand holds one kind of grip: its finger pose, and its socket's place from the gun's socket.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GripData {
    pub pose: String,
    pub offset: (f32, f32, f32),
    pub turn: (f32, f32, f32),
}

/// Finger curls in degrees (each finger's three joints from the knuckle out; the thumb's base turn toward the palm,
/// then its three joints), the palm's cup, and how far the fingers close their spread (0..1).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct FingerPose {
    pub index: (f32, f32, f32),
    pub middle: (f32, f32, f32),
    pub ring: (f32, f32, f32),
    pub pinky: (f32, f32, f32),
    pub thumb: (f32, f32, f32, f32),
    pub cup: f32,
    pub together: f32,
}

impl FingerPose {
    /// A finger's (0 index .. 3 pinky) joint's (0..3) curl, radians.
    fn curl(&self, finger: usize, joint: usize) -> f32 {
        let f = [self.index, self.middle, self.ring, self.pinky][finger.min(3)];
        [f.0, f.1, f.2][joint.min(2)].to_radians()
    }
}

/// The first rule whose text is in `name`, else `default`.
pub fn kind_of<'a>(rules: &'a [KindRule], default: &'a str, name: &str) -> &'a str {
    rules.iter().find(|r| name.contains(&r.text)).map_or(default, |r| r.kind.as_str())
}

impl HandsData {
    /// A grip kind's data, falling back to the default kinds.
    pub fn grip(&self, kind: &str, right: bool) -> &GripData {
        let fallback = if right { &self.default_right } else { &self.default_support };
        self.grips.get(kind).or_else(|| self.grips.get(fallback)).expect("the default grips are in the data")
    }

    pub fn pose(&self, name: &str) -> Option<&FingerPose> {
        self.poses.get(name)
    }
}

/// Where a hand's socket goes from the gun socket it holds: `offset`, then `turn` (about X, then Y, then Z).
pub fn grip_place(g: &GripData) -> Affine3A {
    let (x, y, z) = g.turn;
    Affine3A::from_rotation_translation(
        Quat::from_rotation_x(x.to_radians())
            * Quat::from_rotation_y(y.to_radians())
            * Quat::from_rotation_z(z.to_radians()),
        Vec3::new(g.offset.0, g.offset.1, g.offset.2),
    )
}

/// The rear face's middle of boxes (`corners` of meshes in the gun's frame): the rearmost depth (-Z), the middle of
/// their width and height.
pub fn butt_of(corners: &[Vec3]) -> Option<Vec3> {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for c in corners {
        lo = lo.min(*c);
        hi = hi.max(*c);
    }
    (!corners.is_empty()).then(|| Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z))
}

/// The product of the local transforms from just below `top` down to `node` (its frame in `top`'s).
pub fn local_to(node: Entity, top: Entity, parents: &Query<&ChildOf>, transforms: &Query<&Transform>) -> Affine3A {
    let mut m = Affine3A::IDENTITY;
    let mut at = node;
    while at != top {
        m = transforms.get(at).map_or(Affine3A::IDENTITY, |t| t.compute_affine()) * m;
        match parents.get(at) {
            Ok(p) => at = p.parent(),
            Err(_) => break,
        }
    }
    m
}

fn depth(node: Entity, top: Entity, parents: &Query<&ChildOf>) -> usize {
    parents.iter_ancestors(node).take_while(|a| *a != top).count()
}

/// Measures each gun held by a player or in the viewmodel once it is assembled and its meshes have their bounds (a
/// rebuilt gun is a new root, measured again).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn measure_guns(
    mut commands: Commands,
    data: Res<PlayerAnimData>,
    roots: Query<(Entity, &ChildOf), (With<WorldAssetRoot>, Without<GunGrips>, Without<Assembling>)>,
    holders: Query<(), Or<(With<HeldGun>, With<Viewmodel>)>>,
    tree: Query<&Children>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    meshes: Query<Option<&Aabb>, With<Mesh3d>>,
) {
    let hands = &data.hands;
    for (root, child_of) in &roots {
        if !holders.contains(child_of.parent()) || tree.get(root).is_err() {
            continue;
        }
        let (mut left, mut mag, mut stock, mut prefix) = (None::<(usize, Entity)>, None, None, None);
        for e in tree.iter_descendants(root) {
            let Ok(name) = names.get(e) else { continue };
            let n = name.as_str();
            if let Some(p) = n.strip_suffix("_Root") {
                prefix = prefix.or(Some(p));
            }
            if n.ends_with("_SOCKET_LeftHand") {
                let d = depth(e, root, &parents);
                if left.is_none_or(|(best, _)| d > best) {
                    left = Some((d, e));
                }
            } else if n.ends_with("_SOCKET_Mag") {
                mag = mag.or(Some(e));
            } else if n.ends_with("_SOCKET_Stock") {
                stock = stock.or(Some(e));
            }
        }
        let mut butt = None;
        if let Some(stock) = stock {
            let (mut pads, mut all, mut pending) = (Vec::new(), Vec::new(), false);
            for m in tree.iter_descendants(stock) {
                let Ok(aabb) = meshes.get(m) else { continue };
                let Some(aabb) = aabb else {
                    pending = true;
                    continue;
                };
                let frame = local_to(m, root, &parents, &transforms);
                let (c, h) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
                let pad = std::iter::once(m)
                    .chain(parents.iter_ancestors(m).take_while(|a| *a != stock))
                    .any(|a| names.get(a).is_ok_and(|n| n.as_str().contains("ButtPad")));
                for k in 0..8 {
                    let s = Vec3::new(
                        if k & 1 == 0 { -1.0 } else { 1.0 },
                        if k & 2 == 0 { -1.0 } else { 1.0 },
                        if k & 4 == 0 { -1.0 } else { 1.0 },
                    );
                    let p = frame.transform_point3(c + h * s);
                    all.push(p);
                    if pad {
                        pads.push(p);
                    }
                }
            }
            if pending {
                continue; // its bounds come next frame
            }
            butt = butt_of(if pads.is_empty() { &all } else { &pads });
        }
        let left_name = left.and_then(|(_, e)| names.get(e).ok()).map_or("", |n| n.as_str());
        let grips = GunGrips {
            left: left.map(|(_, e)| {
                let (_, r, t) = local_to(e, root, &parents, &transforms).to_scale_rotation_translation();
                Transform::from_translation(t).with_rotation(r)
            }),
            left_node: left.map(|(_, e)| e),
            butt,
            mag: mag.map(|e| Vec3::from(local_to(e, root, &parents, &transforms).translation)),
            right_kind: kind_of(&hands.right, &hands.default_right, prefix.unwrap_or("")).to_string(),
            support_kind: kind_of(&hands.support, &hands.default_support, left_name).to_string(),
        };
        commands.entity(root).insert(grips);
    }
}

/// The support socket's frame in the gun root's frame as it is now (it can ride a moving part, like the Bison's
/// pump), else at rest, else None.
pub fn support_frame<F: QueryFilter>(
    grips: &GunGrips,
    root: Entity,
    transforms: &Query<&mut Transform, F>,
    parents: &Query<&ChildOf>,
) -> Option<Affine3A> {
    let Some(node) = grips.left_node else { return grips.left.map(|t| t.compute_affine()) };
    let mut m = Affine3A::IDENTITY;
    let mut at = node;
    while at != root {
        m = transforms.get(at).map_or(Affine3A::IDENTITY, |t| t.compute_affine()) * m;
        at = parents.get(at).ok()?.parent();
    }
    Some(m)
}

// ---------------------------------------------------------------------------------------------- fingers

/// One finger bone and what posing it needs from the rest pose: its rest local turn, its curl hinge and the palm's
/// normal in its own frame, the turn that closes its spread, and (the thumb's base) the turn toward the palm.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FingerBone {
    entity: Entity,
    rest: Quat,
    hinge: Vec3,
    normal: Vec3,
    spread: f32,
    oppose: Vec3,
    slot: Slot,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Slot {
    /// A metacarpal, with its share of the cup.
    Cup(f32),
    Finger(usize, usize),
    Thumb(usize),
}

/// One hand's fingers (the four fingers' metacarpals and joints, the thumb's three), posed by [`FingerPose`]s.
#[derive(Debug, Clone, PartialEq)]
pub struct HandRig {
    bones: Vec<FingerBone>,
}

const FINGERS: [&str; 4] = ["index", "middle", "ring", "pinky"];

impl HandRig {
    /// From the rest pose: `side` "r" or "l"; `find` a node by name; `frame` a node's rest frame in one common
    /// frame. The palm's normal is the hand socket's: its X on the right hand, its Y on the left (`RAIN_SOCKET_Hand*`).
    pub fn new(
        side: &str,
        socket: Entity,
        find: impl Fn(&str) -> Option<Entity>,
        frame: impl Fn(Entity) -> Option<Affine3A>,
    ) -> Option<HandRig> {
        let rot = |a: &Affine3A| a.to_scale_rotation_translation().1;
        let pos = |e: Entity| frame(e).map(|a| Vec3::from(a.translation));
        let s = rot(&frame(socket)?);
        let n = (s * if side == "r" { Vec3::X } else { Vec3::Y }).normalize();
        let hand = pos(find(&format!("hand_{side}"))?)?;
        let mid1 = pos(find(&format!("middle_01_{side}"))?)?;
        let along = (mid1 - hand).normalize();
        let mut bones = Vec::new();
        let mut push = |e: Entity, dir: Vec3, spread: f32, oppose: Vec3, slot: Slot| -> Option<()> {
            let r = rot(&frame(e)?).inverse();
            bones.push(FingerBone {
                entity: e,
                rest: Quat::IDENTITY,
                hinge: (r * dir.cross(n).normalize_or(Vec3::X)).normalize(),
                normal: (r * n).normalize(),
                spread,
                oppose: (r * oppose).normalize_or_zero(),
                slot,
            });
            Some(())
        };
        let mid_dir = {
            let m2 = pos(find(&format!("middle_02_{side}"))?)?;
            m2 - mid1
        };
        for (k, f) in FINGERS.iter().enumerate() {
            let meta = find(&format!("{f}_metacarpal_{side}"))?;
            let j: Vec<Entity> = (1..=3).map(|i| find(&format!("{f}_0{i}_{side}"))).collect::<Option<_>>()?;
            let heads: Vec<Vec3> = j.iter().map(|e| pos(*e)).collect::<Option<_>>()?;
            push(meta, heads[0] - pos(meta)?, 0.0, Vec3::ZERO, Slot::Cup([0.0, 0.3, 0.7, 1.0][k]))?;
            let d1 = heads[1] - heads[0];
            // the signed turn about the palm's normal that lines this finger up with the middle one
            let (a, b) = ((d1 - n * d1.dot(n)).normalize_or_zero(), (mid_dir - n * mid_dir.dot(n)).normalize_or_zero());
            let spread = a.cross(b).dot(n).atan2(a.dot(b));
            push(j[0], d1, spread, Vec3::ZERO, Slot::Finger(k, 0))?;
            push(j[1], heads[2] - heads[1], 0.0, Vec3::ZERO, Slot::Finger(k, 1))?;
            push(j[2], heads[2] - heads[1], 0.0, Vec3::ZERO, Slot::Finger(k, 2))?;
        }
        let t: Vec<Entity> = (1..=3).map(|i| find(&format!("thumb_0{i}_{side}"))).collect::<Option<_>>()?;
        let th: Vec<Vec3> = t.iter().map(|e| pos(*e)).collect::<Option<_>>()?;
        let t1 = th[1] - th[0];
        let flat = t1 - along * t1.dot(along);
        let oppose = along * flat.cross(n).dot(along).signum();
        push(t[0], t1, 0.0, oppose, Slot::Thumb(0))?;
        push(t[1], th[2] - th[1], 0.0, Vec3::ZERO, Slot::Thumb(1))?;
        push(t[2], th[2] - th[1], 0.0, Vec3::ZERO, Slot::Thumb(2))?;
        Some(HandRig { bones })
    }

    /// Records each bone's rest local turn (`local` gives it).
    pub fn with_rest(mut self, local: impl Fn(Entity) -> Option<Quat>) -> HandRig {
        for b in &mut self.bones {
            b.rest = local(b.entity).unwrap_or(Quat::IDENTITY);
        }
        self
    }

    /// Each bone's local turn in `pose`.
    fn posed(&self, b: &FingerBone, p: &FingerPose) -> Quat {
        let turn = match b.slot {
            Slot::Cup(share) => Quat::from_axis_angle(b.hinge, p.cup.to_radians() * share),
            Slot::Finger(f, j) => {
                let close =
                    if j == 0 { Quat::from_axis_angle(b.normal, b.spread * p.together) } else { Quat::IDENTITY };
                close * Quat::from_axis_angle(b.hinge, p.curl(f, j))
            }
            Slot::Thumb(0) => {
                Quat::from_axis_angle(b.oppose, p.thumb.0.to_radians())
                    * Quat::from_axis_angle(b.hinge, p.thumb.1.to_radians())
            }
            Slot::Thumb(j) => Quat::from_axis_angle(b.hinge, if j == 1 { p.thumb.2 } else { p.thumb.3 }.to_radians()),
        };
        (b.rest * turn).normalize()
    }

    /// Poses the fingers `weight` of the way from how they are now.
    pub fn apply<F: QueryFilter>(&self, transforms: &mut Query<&mut Transform, F>, pose: &FingerPose, weight: f32) {
        let w = weight.clamp(0.0, 1.0);
        if w <= 0.0 {
            return;
        }
        for b in &self.bones {
            if let Ok(mut t) = transforms.get_mut(b.entity) {
                t.rotation = t.rotation.slerp(self.posed(b, pose), w);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- IK

/// A two-bone limb's joints, in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limb {
    pub shoulder: Vec3,
    pub elbow: Vec3,
    pub wrist: Vec3,
}

impl Limb {
    /// The elbow and wrist that put the wrist on `target`, or as near as the limb reaches along the line to it, the
    /// elbow bending toward `pole`. The bones keep their lengths.
    pub fn solve(&self, target: Vec3, pole: Vec3) -> (Vec3, Vec3) {
        let a = (self.elbow - self.shoulder).length();
        let b = (self.wrist - self.elbow).length();
        let to = target - self.shoulder;
        let dir = to.normalize_or(Vec3::NEG_Z);
        let d = to.length().clamp((a - b).abs() + 1e-4, a + b - 1e-4);
        let cos = ((a * a + d * d - b * b) / (2.0 * a * d).max(1e-6)).clamp(-1.0, 1.0);
        let sin = (1.0 - cos * cos).max(0.0).sqrt();
        let side = pole - self.shoulder;
        let perp = (side - dir * side.dot(dir)).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
        (self.shoulder + dir * (a * cos) + perp * (a * sin), self.shoulder + dir * d)
    }

    /// The limb's full reach (upper + lower bone).
    pub fn reach(&self) -> f32 {
        (self.elbow - self.shoulder).length() + (self.wrist - self.elbow).length()
    }
}

/// One arm's nodes: the upper arm, forearm and hand, and the hand's socket (a child of the hand), and how the arm
/// rolls (None: the bones turn by the shortest arcs from where they are).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmChain {
    pub upper: Entity,
    pub lower: Entity,
    pub hand: Entity,
    pub socket: Entity,
    pub roll: Option<ArmRoll>,
}

/// How an arm's bones roll about their length. The elbow bends as a hinge (across the arm's bend, as at rest where
/// it bends toward the body's front), and the hand's turn about the forearm (the wrist's twist) is spread along the
/// forearm: the forearm bone rolls a share of it and its twist bone (halfway to the wrist) a larger share, so no
/// joint between them wrings thin (blended skin shrinks with the turn between its bones). From the rest pose: each
/// bone's direction and the hinge in its own frame, the hand's rest turn in the forearm, the twist bone with its
/// rest turn, and the two shares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmRoll {
    along_u: Vec3,
    hinge_u: Vec3,
    along_l: Vec3,
    hinge_l: Vec3,
    hand_rest: Quat,
    twist: Option<(Entity, Quat)>,
    shares: (f32, f32),
}

impl ArmRoll {
    /// `frame` gives a node's rest frame in one frame where the body faces `forward`, `local` its rest local turn.
    pub fn new(
        arm: &ArmChain,
        twist: Option<Entity>,
        forward: Vec3,
        shares: (f32, f32),
        frame: impl Fn(Entity) -> Option<Affine3A>,
        local: impl Fn(Entity) -> Option<Quat>,
    ) -> Option<ArmRoll> {
        let (u, l, h) = (frame(arm.upper)?, frame(arm.lower)?, frame(arm.hand)?);
        let du = Vec3::from(l.translation - u.translation).try_normalize()?;
        let dl = Vec3::from(h.translation - l.translation).try_normalize()?;
        let hinge = du.cross(forward).try_normalize()?;
        let (ru, rl) = (rot(&u).inverse(), rot(&l).inverse());
        Some(ArmRoll {
            along_u: ru * du,
            hinge_u: ru * hinge,
            along_l: rl * dl,
            hinge_l: rl * (hinge - dl * hinge.dot(dl)).try_normalize()?,
            hand_rest: local(arm.hand)?,
            twist: twist.and_then(|t| Some((t, local(t)?))),
            shares: (shares.0.clamp(0.0, 1.0), shares.1.clamp(0.0, 1.0)),
        })
    }

    /// The upper arm's and the forearm's turns (in `reach`'s frame) for the solved joints, the elbow a hinge across
    /// the bend; `arc_u` is the upper arm's turn by the shortest arc, whose hinge holds while the arm is nearly
    /// straight (its bend has no direction).
    fn turns(&self, shoulder: Vec3, elbow: Vec3, wrist: Vec3, arc_u: Quat) -> (Quat, Quat) {
        let (du, dl) = ((elbow - shoulder).normalize_or_zero(), (wrist - elbow).normalize_or_zero());
        let arc = arc_u * self.hinge_u;
        let bend = du.cross(dl);
        let t = ((bend.length() - 0.02) / 0.1).clamp(0.0, 1.0);
        let hinge = arc.lerp(bend.normalize_or(arc), t);
        (frame_turn(self.along_u, self.hinge_u, du, hinge), frame_turn(self.along_l, self.hinge_l, dl, hinge))
    }

    /// The wrist's twist (radians): the hand's turn `hand` (in the forearm) about the forearm from its rest, the
    /// turn nearest `near` of those that give it (a held palm-up grip twists close to half a turn: taking the turn
    /// nearest the last frame's keeps the forearm from flipping when it passes there).
    pub fn wrist_twist(&self, hand: Quat, near: f32) -> f32 {
        let d = hand * self.hand_rest.inverse();
        let a = 2.0 * d.xyz().dot(self.along_l).atan2(d.w);
        let t = a + 2.0 * PI * ((near - a) / (2.0 * PI)).round();
        // past a turn and a sixth (no wrist goes there) it takes the short way back
        if t.abs() > PI * 7.0 / 6.0 { t - 2.0 * PI * t.signum() } else { t }
    }

    /// The twist the twist bone's turn `local` carries (what the last frame gave it).
    fn last_twist(&self, local: Quat) -> f32 {
        let Some((_, rest)) = self.twist else { return 0.0 };
        let share = self.shares.1 - self.shares.0;
        if share.abs() < 1e-3 {
            return 0.0;
        }
        let d = local * rest.inverse();
        let a = 2.0 * d.xyz().dot(self.along_l).atan2(d.w);
        ((a + PI).rem_euclid(2.0 * PI) - PI) / share
    }
}

/// The turn that takes the frame (`along`, `hinge`) to (`to_along`, `to_hinge`) (each hinge squared to its along).
fn frame_turn(along: Vec3, hinge: Vec3, to_along: Vec3, to_hinge: Vec3) -> Quat {
    let basis = |a: Vec3, h: Vec3| {
        let a = a.normalize_or(Vec3::Y);
        let h = (h - a * h.dot(a)).normalize_or(a.any_orthonormal_vector());
        Mat3::from_cols(a, h, a.cross(h))
    };
    Quat::from_mat3(&(basis(to_along, to_hinge) * basis(along, hinge).transpose())).normalize()
}

fn rot(a: &Affine3A) -> Quat {
    a.to_scale_rotation_translation().1
}

/// The arm's joints in the frame `parent` (the upper arm's parent, as a product of local transforms) is in, with the
/// upper arm's head moved to `shoulder` if given.
pub fn arm_limb<F: QueryFilter>(
    transforms: &Query<&mut Transform, F>,
    parent: Affine3A,
    arm: &ArmChain,
    shoulder: Option<Vec3>,
) -> Option<Limb> {
    let mut u = *transforms.get(arm.upper).ok()?;
    if let Some(s) = shoulder {
        u.translation = parent.inverse().transform_point3(s);
    }
    let mu = parent * u.compute_affine();
    let ml = mu * transforms.get(arm.lower).ok()?.compute_affine();
    let mh = ml * transforms.get(arm.hand).ok()?.compute_affine();
    Some(Limb { shoulder: mu.translation.into(), elbow: ml.translation.into(), wrist: mh.translation.into() })
}

/// Poses an arm so its hand's socket lands on `target` (a frame in `parent`'s space), the elbow bending toward `pole`,
/// `weight` of the way from the pose it has (0: untouched). `shoulder` first moves the upper arm's head there (the
/// first-person arms hang from points by the camera). Returns how far the socket stays from the target (out of
/// reach), or None if the arm's nodes are missing.
pub fn reach<F: QueryFilter>(
    transforms: &mut Query<&mut Transform, F>,
    parent: Affine3A,
    arm: &ArmChain,
    target: Affine3A,
    pole: Vec3,
    weight: f32,
    shoulder: Option<Vec3>,
) -> Option<f32> {
    let w = weight.clamp(0.0, 1.0);
    if w <= 0.0 {
        return Some(0.0);
    }
    if let Some(s) = shoulder
        && let Ok(mut u) = transforms.get_mut(arm.upper)
    {
        u.translation = parent.inverse().transform_point3(s);
    }
    let u = *transforms.get(arm.upper).ok()?;
    let l = *transforms.get(arm.lower).ok()?;
    let h = *transforms.get(arm.hand).ok()?;
    let s = *transforms.get(arm.socket).ok()?;
    let mu = parent * u.compute_affine();
    let ml = mu * l.compute_affine();
    let mh = ml * h.compute_affine();
    let limb = Limb { shoulder: mu.translation.into(), elbow: ml.translation.into(), wrist: mh.translation.into() };
    // The socket's offset from the hand at the arm's scale (the first-person arms are scaled), so it lands exactly.
    let scale = mh.to_scale_rotation_translation().0;
    let want_hand = target * Affine3A::from_rotation_translation(s.rotation, s.translation * scale).inverse();
    let (elbow, wrist) = limb.solve(want_hand.translation.into(), pole);
    let turn_u = Quat::from_rotation_arc(
        (limb.elbow - limb.shoulder).normalize_or_zero(),
        (elbow - limb.shoulder).normalize_or_zero(),
    );
    let mut new_u = turn_u * rot(&mu);
    let lower_now = (turn_u * (limb.wrist - limb.elbow)).normalize_or_zero();
    let turn_l = Quat::from_rotation_arc(lower_now, (wrist - elbow).normalize_or_zero());
    let mut new_l = turn_l * turn_u * rot(&ml);
    // With a roll: the elbow a hinge, then the forearm rolls its share of the wrist's twist about its length.
    let mut twist = 0.0;
    if let Some(roll) = &arm.roll {
        (new_u, new_l) = roll.turns(limb.shoulder, elbow, wrist, new_u);
        let last = roll.twist.and_then(|(b, _)| transforms.get(b).ok()).map_or(0.0, |t| roll.last_twist(t.rotation));
        twist = roll.wrist_twist((new_l.inverse() * rot(&want_hand)).normalize(), last);
        new_l *= Quat::from_axis_angle(roll.along_l, twist * roll.shares.0);
    }
    let lu = (rot(&parent).inverse() * new_u).normalize();
    let ll = (new_u.inverse() * new_l).normalize();
    let lh = (new_l.inverse() * rot(&want_hand)).normalize();
    for (e, from, to) in [(arm.upper, u.rotation, lu), (arm.lower, l.rotation, ll), (arm.hand, h.rotation, lh)] {
        if let Ok(mut t) = transforms.get_mut(e) {
            t.rotation = from.slerp(to, w);
        }
    }
    // The forearm's twist bone rolls to its share (the hand keeps its turn).
    if let Some(roll) = &arm.roll
        && let Some((bone, rest)) = roll.twist
        && let Ok(mut t) = transforms.get_mut(bone)
    {
        let to = Quat::from_axis_angle(roll.along_l, twist * (roll.shares.1 - roll.shares.0)) * rest;
        t.rotation = t.rotation.slerp(to.normalize(), w);
    }
    Some((want_hand.translation - Vec3A::from(wrist)).length() * w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// Reachable targets are reached exactly with the bones' lengths kept and the elbow on the pole's side; one out
    /// of reach gets the straight arm pointing at it.
    #[test]
    fn two_bones_reach_and_bend_toward_the_pole() {
        let limb = Limb { shoulder: Vec3::ZERO, elbow: Vec3::new(0.25, 0.0, 0.0), wrist: Vec3::new(0.48, 0.0, 0.0) };
        let (a, b) = (0.25, 0.23);
        for target in [Vec3::new(0.2, -0.1, -0.25), Vec3::new(0.0, 0.3, -0.1), Vec3::new(0.1, 0.0, 0.05)] {
            let pole = Vec3::new(0.2, -1.0, 0.0);
            let (e, w) = limb.solve(target, pole);
            assert!(w.abs_diff_eq(target, 1e-4), "{target}: wrist {w}");
            assert!(((e - limb.shoulder).length() - a).abs() < 1e-4 && ((w - e).length() - b).abs() < 1e-4);
            // the elbow bends toward the pole
            let dir = target.normalize();
            let side = (pole - dir * pole.dot(dir)).normalize();
            assert!((e - dir * e.dot(dir)).dot(side) > 0.0, "{target}: elbow {e}");
        }
        let far = Vec3::new(0.0, 0.0, -2.0);
        let (e, w) = limb.solve(far, Vec3::NEG_Y);
        assert!((w.length() - (a + b)).abs() < 1e-3 && w.normalize().abs_diff_eq(Vec3::NEG_Z, 1e-3));
        assert!(e.normalize().abs_diff_eq(Vec3::NEG_Z, 0.05), "straight: {e}");
        assert!((limb.reach() - (a + b)).abs() < 1e-6);
    }

    /// An arm of nodes reaches a target frame: its hand's socket lands on the target's place and turn, at any
    /// parent rotation and with a socket offset from the hand; at weight 0 nothing moves.
    #[test]
    fn an_arm_of_nodes_puts_its_socket_on_the_target() {
        let mut world = World::new();
        let upper = world.spawn(Transform::from_xyz(0.1, 0.0, 0.0)).id();
        let lower = world.spawn((Transform::from_xyz(0.0, 0.26, 0.0), ChildOf(upper))).id();
        let hand = world.spawn((Transform::from_xyz(0.0, 0.24, 0.0), ChildOf(lower))).id();
        let socket = world
            .spawn((Transform::from_xyz(0.01, 0.05, 0.02).with_rotation(Quat::from_rotation_z(0.4)), ChildOf(hand)))
            .id();
        let arm = ArmChain { upper, lower, hand, socket, roll: None };
        let parent = Affine3A::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.6, -0.2, 0.1), Vec3::Y);
        let target = Affine3A::from_rotation_translation(Quat::from_rotation_y(2.0), Vec3::new(0.15, 1.1, -0.3));
        let missed = world
            .run_system_once(move |mut q: Query<&mut Transform>| {
                reach(&mut q, parent, &arm, target, Vec3::new(0.5, 0.0, 0.0), 1.0, None).unwrap()
            })
            .unwrap();
        assert!(missed < 1e-4, "{missed}");
        let chain = [upper, lower, hand, socket]
            .iter()
            .fold(parent, |acc, e| acc * world.get::<Transform>(*e).unwrap().compute_affine());
        assert!(
            chain.translation.abs_diff_eq(target.translation, 1e-4),
            "{} vs {}",
            chain.translation,
            target.translation
        );
        assert!(rot(&chain).abs_diff_eq(rot(&target), 1e-4) || rot(&chain).abs_diff_eq(-rot(&target), 1e-4));
        let before: Vec<Transform> =
            [upper, lower, hand].iter().map(|e| *world.get::<Transform>(*e).unwrap()).collect();
        world
            .run_system_once(move |mut q: Query<&mut Transform>| {
                reach(&mut q, parent, &arm, Affine3A::IDENTITY, Vec3::X, 0.0, None);
            })
            .unwrap();
        let after: Vec<Transform> = [upper, lower, hand].iter().map(|e| *world.get::<Transform>(*e).unwrap()).collect();
        assert_eq!(before, after);
    }

    /// With a roll, the socket still lands on its target, the elbow bends as a hinge (the rest hinge stays across
    /// the bend in the upper arm), and the hand's turn about the forearm is spread: the forearm rolls its share, the
    /// twist bone its own, the wrist the rest.
    #[test]
    fn a_rolled_arm_hinges_its_elbow_and_shares_the_twist() {
        let mut world = World::new();
        // A right arm straight out along -X at rest, the body facing +Z: every rest turn is the identity.
        let upper = world.spawn(Transform::from_xyz(-0.1, 0.0, 0.0)).id();
        let lower = world.spawn((Transform::from_xyz(-0.26, 0.0, 0.0), ChildOf(upper))).id();
        let twist = world.spawn((Transform::from_xyz(-0.12, 0.0, 0.0), ChildOf(lower))).id();
        let hand = world.spawn((Transform::from_xyz(-0.24, 0.0, 0.0), ChildOf(lower))).id();
        let socket = world.spawn((Transform::from_xyz(-0.05, 0.0, 0.0), ChildOf(hand))).id();
        let rest: std::collections::HashMap<Entity, Affine3A> = [(upper, -0.1), (lower, -0.36), (hand, -0.6)]
            .into_iter()
            .map(|(e, x)| (e, Affine3A::from_translation(Vec3::new(x, 0.0, 0.0))))
            .collect();
        let mut arm = ArmChain { upper, lower, hand, socket, roll: None };
        arm.roll =
            ArmRoll::new(&arm, Some(twist), Vec3::Z, (0.3, 0.7), |e| rest.get(&e).copied(), |_| Some(Quat::IDENTITY));
        let roll = arm.roll.expect("a roll from the rest pose");
        let target = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(-1.3) * Quat::from_rotation_x(1.1),
            Vec3::new(-0.25, -0.12, 0.3),
        );
        let missed = world
            .run_system_once(move |mut q: Query<&mut Transform>| {
                reach(&mut q, Affine3A::IDENTITY, &arm, target, Vec3::new(-0.4, -0.5, 0.0), 1.0, None).unwrap()
            })
            .unwrap();
        assert!(missed < 1e-4, "{missed}");
        let t = |e: Entity| world.get::<Transform>(e).unwrap().compute_affine();
        let (mu, ml) = (t(upper), t(upper) * t(lower));
        let at = ml * t(hand) * t(socket);
        assert!(at.translation.abs_diff_eq(target.translation, 1e-4), "{}", at.translation);
        let (du, dl) = (
            Vec3::from(ml.translation - mu.translation).normalize(),
            Vec3::from((ml * t(hand)).translation - ml.translation).normalize(),
        );
        let bend = du.cross(dl).normalize();
        assert!((rot(&mu) * Vec3::Y).dot(bend) > 0.999, "the upper arm's hinge across the bend");
        // The forearm's own hinge, rolled about the forearm by its share of the whole twist.
        let rolled = (rot(&ml) * Vec3::Y).dot(bend).clamp(-1.0, 1.0).acos();
        let lh = world.get::<Transform>(hand).unwrap().rotation;
        let rest_twist = roll.wrist_twist(lh, 0.0); // what is left at the wrist
        let whole = rest_twist / 0.7;
        assert!(whole.abs() > 0.3, "the target twists the wrist: {whole}");
        assert!((rolled - (whole * 0.3).abs()).abs() < 1e-3, "the forearm rolls its share: {rolled} of {whole}");
        let want = Quat::from_axis_angle(Vec3::NEG_X, whole * 0.4);
        let got = world.get::<Transform>(twist).unwrap().rotation;
        assert!(got.abs_diff_eq(want, 1e-4) || got.abs_diff_eq(-want, 1e-4), "{got} vs {want}");
    }

    /// The wrist's twist takes the turn nearest the last frame's: past half a turn it goes on rather than flip.
    #[test]
    fn the_wrist_twist_goes_on_past_half_a_turn() {
        let mut world = World::new();
        let [upper, lower, hand, socket] = [(); 4].map(|_| world.spawn_empty().id());
        let rest: std::collections::HashMap<Entity, Affine3A> = [(upper, -0.1), (lower, -0.36), (hand, -0.6)]
            .into_iter()
            .map(|(e, x)| (e, Affine3A::from_translation(Vec3::new(x, 0.0, 0.0))))
            .collect();
        let arm = ArmChain { upper, lower, hand, socket, roll: None };
        let roll =
            ArmRoll::new(&arm, None, Vec3::Z, (0.3, 0.7), |e| rest.get(&e).copied(), |_| Some(Quat::IDENTITY)).unwrap();
        // the forearm runs along -X at rest
        let turned = Quat::from_axis_angle(Vec3::NEG_X, 175f32.to_radians());
        assert!((roll.wrist_twist(turned, 0.0) - 175f32.to_radians()).abs() < 1e-4);
        assert!((roll.wrist_twist(turned, -150f32.to_radians()) + 185f32.to_radians()).abs() < 1e-4);
    }

    /// The butt is the rear face's middle of the stock's boxes.
    #[test]
    fn the_butt_is_the_stocks_rear_face() {
        let corners = [Vec3::new(-0.02, -0.06, -0.28), Vec3::new(0.02, 0.08, -0.26), Vec3::new(0.0, 0.0, -0.1)];
        let b = butt_of(&corners).unwrap();
        assert!(b.abs_diff_eq(Vec3::new(0.0, 0.01, -0.28), 1e-6), "{b}");
        assert_eq!(butt_of(&[]), None);
    }

    /// A gun assembled under a holder is measured by its sockets: a foregrip's LeftHand socket beats the gun's own,
    /// the butt comes from the ButtPad mesh under the stock, and a gun without a stock has none.
    #[test]
    fn guns_are_measured_by_their_sockets() {
        let mut world = World::new();
        let held = world.spawn((HeldGun { look: None, hand: Vec3::ZERO, inspect: 0.0 }, Transform::default())).id();
        let gun = |world: &mut World, stock: bool| {
            let root = world.spawn((WorldAssetRoot(Handle::default()), Transform::default(), ChildOf(held))).id();
            let base = world.spawn((Name::new("GUN_Root"), Transform::default(), ChildOf(root))).id();
            let at = |w: &mut World, name: &str, p: Vec3, parent: Entity| {
                w.spawn((Name::new(name.to_string()), Transform::from_translation(p), ChildOf(parent))).id()
            };
            at(world, "GUN_SOCKET_LeftHand", Vec3::new(0.0, 0.01, 0.33), base);
            at(world, "GUN_SOCKET_Mag", Vec3::new(0.0, 0.01, 0.15), base);
            let under = at(world, "GUN_SOCKET_Under", Vec3::new(0.0, 0.0, 0.3), base);
            let grip = at(world, "ATT_grip", Vec3::ZERO, under);
            at(world, "ATT_grip_SOCKET_LeftHand", Vec3::new(0.0, -0.06, 0.02), grip);
            if stock {
                let s = at(world, "GUN_SOCKET_Stock", Vec3::new(0.0, 0.05, -0.2), base);
                let part = at(world, "GUN_stock", Vec3::ZERO, s);
                let pad = at(world, "GUN_stock_ButtPad", Vec3::new(0.0, -0.05, 0.0), part);
                world.spawn((
                    Mesh3d(Handle::default()),
                    Aabb::from_min_max(Vec3::new(-0.02, -0.06, -0.08), Vec3::new(0.02, 0.08, -0.06)),
                    Transform::default(),
                    ChildOf(pad),
                ));
                world.spawn((
                    Mesh3d(Handle::default()),
                    Aabb::from_min_max(Vec3::new(-0.02, -0.1, -0.05), Vec3::new(0.02, 0.03, 0.1)),
                    Transform::default(),
                    ChildOf(part),
                ));
            }
            root
        };
        let rifle = gun(&mut world, true);
        let pistol = gun(&mut world, false);
        world.insert_resource(PlayerAnimData::embedded().clone());
        world.run_system_once(measure_guns).unwrap();
        world.flush();
        let r = world.get::<GunGrips>(rifle).unwrap().clone();
        assert_eq!((r.right_kind.as_str(), r.support_kind.as_str()), ("rifle", "vertical"), "by the grip's name");
        let left = r.left.unwrap().translation;
        assert!(left.abs_diff_eq(Vec3::new(0.0, -0.06, 0.32), 1e-6), "the foregrip's: {left}");
        assert!(r.mag.unwrap().abs_diff_eq(Vec3::new(0.0, 0.01, 0.15), 1e-6));
        let butt = r.butt.unwrap();
        assert!(butt.abs_diff_eq(Vec3::new(0.0, 0.01, -0.28), 1e-5), "the pad's rear face: {butt}");
        assert_eq!(world.get::<GunGrips>(pistol).unwrap().butt, None);
    }

    /// A GLB's nodes (name, local transform, children), None for an unfetched Git LFS pointer.
    fn glb_nodes(rel: &str) -> Option<Vec<(String, Transform, Vec<usize>)>> {
        let path = crate::config::assets_root().join(rel);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        if super::super::rain::is_lfs_pointer(&bytes) {
            eprintln!("{} is a Git LFS pointer; skipped", path.display());
            return None;
        }
        assert_eq!(&bytes[0..4], b"glTF", "{rel}");
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
        let f = |n: &serde_json::Value, key: &str, d: &[f32]| -> Vec<f32> {
            n.get(key)
                .and_then(|v| v.as_array())
                .map_or(d.to_vec(), |a| a.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect())
        };
        let nodes = json["nodes"].as_array()?;
        Some(
            nodes
                .iter()
                .map(|n| {
                    let (t, r, s) = (
                        f(n, "translation", &[0.0; 3]),
                        f(n, "rotation", &[0.0, 0.0, 0.0, 1.0]),
                        f(n, "scale", &[1.0; 3]),
                    );
                    let children = n["children"]
                        .as_array()
                        .map_or(Vec::new(), |c| c.iter().filter_map(|i| i.as_u64()).map(|i| i as usize).collect());
                    let place = Transform {
                        translation: Vec3::new(t[0], t[1], t[2]),
                        rotation: Quat::from_xyzw(r[0], r[1], r[2], r[3]),
                        scale: Vec3::new(s[0], s[1], s[2]),
                    };
                    (n["name"].as_str().unwrap_or_default().to_string(), place, children)
                })
                .collect(),
        )
    }

    /// Spawns a GLB's node tree under `parent` (as a scene puts it in the world); its nodes by name.
    fn spawn_nodes(
        world: &mut World,
        nodes: &[(String, Transform, Vec<usize>)],
        parent: Entity,
    ) -> std::collections::HashMap<String, Entity> {
        let children: std::collections::HashSet<usize> = nodes.iter().flat_map(|n| n.2.iter().copied()).collect();
        let mut stack: Vec<(usize, Entity)> =
            (0..nodes.len()).filter(|i| !children.contains(i)).map(|i| (i, parent)).collect();
        let mut out = std::collections::HashMap::new();
        while let Some((i, parent)) = stack.pop() {
            let (name, place, kids) = &nodes[i];
            let e = world.spawn((Name::new(name.clone()), *place, ChildOf(parent))).id();
            out.insert(name.clone(), e);
            stack.extend(kids.iter().map(|&c| (c, e)));
        }
        out
    }

    /// The hand data is whole: every grip kind's pose is there, every rule's kind and the default kinds are grips
    /// (the pistols' too, for the guns still to come), and the curls are hand-like.
    #[test]
    fn the_hand_data_is_whole() {
        let hands = &PlayerAnimData::embedded().hands;
        for (kind, g) in &hands.grips {
            assert!(hands.pose(&g.pose).is_some(), "{kind}: no pose {}", g.pose);
            assert!(Vec3::new(g.offset.0, g.offset.1, g.offset.2).length() < 0.05, "{kind}: offset is a nudge");
        }
        let rules = hands.right.iter().chain(&hands.support).map(|r| r.kind.as_str());
        for kind in rules.chain([hands.default_right.as_str(), hands.default_support.as_str(), "pistol", "pistol_cup"])
        {
            assert!(hands.grips.contains_key(kind), "no grip {kind}");
        }
        assert!(hands.pose(&hands.reload_pose).is_some());
        for (name, p) in &hands.poses {
            for f in 0..4 {
                for j in 0..3 {
                    assert!((-0.2..=2.2).contains(&p.curl(f, j)), "{name}: finger {f} joint {j}");
                }
            }
            assert!((0.0..=1.0).contains(&p.together) && (0.0..=30.0).contains(&p.cup), "{name}");
        }
    }

    /// Every modelled gun, bare and with each underbarrel part that fits it, assembled from its GLBs as the game puts
    /// it together (a part's scene under its socket node) and measured: each hand has a grip kind in the data, the
    /// support hand's socket is the deepest LeftHand (a foregrip's or the launcher's before the gun's own; the
    /// Bison's rides its pump), and its target is under the bore and behind the muzzle: ahead of the grip on a
    /// long gun, by the grip on a sidearm (the left hand cups the right).
    #[test]
    fn every_gun_and_grip_has_hands_on_its_sockets() {
        let anim = PlayerAnimData::embedded();
        let hands = &anim.hands;
        let models = crate::weapon_models::ModelData::embedded();
        let game = vetf_sim::GameData::embedded();
        let mut checked = 0;
        for gun in &models.guns {
            let Some(base) = glb_nodes(&gun.base) else { continue };
            let fits = |p: &&crate::weapon_models::PartRow| {
                p.socket == "Under" && game.attachment(&p.id).is_some_and(|a| a.fits.contains(&gun.weapon))
            };
            for part in std::iter::once(None).chain(models.parts.iter().filter(fits).map(Some)) {
                let label = format!("{} + {}", gun.weapon, part.map_or("nothing", |p| p.id.as_str()));
                let mut world = World::new();
                let held =
                    world.spawn((HeldGun { look: None, hand: Vec3::ZERO, inspect: 0.0 }, Transform::default())).id();
                let root = world.spawn((WorldAssetRoot(Handle::default()), Transform::default(), ChildOf(held))).id();
                let nodes = spawn_nodes(&mut world, &base, root);
                let mut part_left = None;
                if let Some(p) = part {
                    let Some(part_nodes) = glb_nodes(&p.file) else { continue };
                    let socket = nodes[&format!("{}_SOCKET_Under", gun.prefix)];
                    let on = spawn_nodes(&mut world, &part_nodes, socket);
                    part_left = on.keys().find(|n| n.ends_with("_SOCKET_LeftHand")).cloned();
                    if p.id.starts_with("grip_") || p.id.starts_with("ugl") {
                        assert!(part_left.is_some(), "{label}: the part has a LeftHand socket");
                    }
                }
                world.insert_resource(anim.clone());
                world.run_system_once(measure_guns).unwrap();
                world.flush();
                let g = world.get::<GunGrips>(root).unwrap_or_else(|| panic!("{label}: measured")).clone();
                for (kind, right) in [(&g.right_kind, true), (&g.support_kind, false)] {
                    assert!(hands.grips.contains_key(kind.as_str()), "{label}: no grip {kind}");
                    assert!(hands.pose(&hands.grip(kind, right).pose).is_some(), "{label}: {kind}'s pose");
                }
                let sidearm = matches!(gun.prefix.as_str(), "MASTIFF" | "WREN");
                let want_right = match gun.prefix.as_str() {
                    "MAKO" => "rifle_raked",
                    "WARDEN" => "rifle_forward",
                    _ if sidearm => "pistol",
                    _ => "rifle",
                };
                assert_eq!(g.right_kind, want_right, "{label}");
                let want_kind = match part.map(|p| p.id.as_str()) {
                    Some(id) if id.starts_with("grip_") => "vertical",
                    Some(id) if id.starts_with("ugl") => "ugl",
                    _ if matches!(gun.prefix.as_str(), "BISON" | "WALRUS") => "pump",
                    _ if sidearm => "pistol_cup",
                    _ => "handguard",
                };
                assert_eq!(g.support_kind, want_kind, "{label}");
                let left = g.left_node.unwrap_or_else(|| panic!("{label}: a support socket"));
                let name = world.get::<Name>(left).unwrap().as_str().to_string();
                assert_eq!(name, part_left.unwrap_or(format!("{}_SOCKET_LeftHand", gun.prefix)), "{label}");
                if matches!(gun.prefix.as_str(), "BISON" | "WALRUS") {
                    let pump = nodes[&format!("{}_Pump", gun.prefix)];
                    let rides =
                        world.run_system_once(move |p: Query<&ChildOf>| p.iter_ancestors(left).any(|a| a == pump));
                    assert!(rides.unwrap(), "{label}: the support rides the pump");
                }
                let muzzle = nodes[&format!("{}_SOCKET_Muzzle", gun.prefix)];
                let frame = world
                    .run_system_once(move |t: Query<&mut Transform>, p: Query<&ChildOf>| {
                        support_frame(&g, root, &t, &p)
                    })
                    .unwrap();
                let muzzle = world
                    .run_system_once(move |p: Query<&ChildOf>, t: Query<&Transform>| local_to(muzzle, root, &p, &t))
                    .unwrap()
                    .translation;
                let frame = frame.unwrap_or_else(|| panic!("{label}: the support socket resolves"));
                let target = (frame * grip_place(hands.grip(want_kind, false))).translation;
                assert!(target.y < muzzle.y && target.x.abs() < 0.06, "{label}: under the bore: {target}");
                if sidearm {
                    assert!(target.z.abs() < 0.06 && target.y < 0.0, "{label}: cupping the grip: {target}");
                } else {
                    assert!(target.z > 0.08 && target.z < muzzle.z, "{label}: ahead of the grip: {target}");
                }
                checked += 1;
            }
        }
        eprintln!("{checked} guns and grips checked");
    }

    /// On every body's real arms (Rain's `rain_arms.glb`, each robot frame's `<model>_arms.glb`), each hand's fingers
    /// posed round a grip close toward the palm (the side its socket's normal points to), the thumb too.
    #[test]
    fn the_fingers_close_toward_the_palm() {
        let anim = PlayerAnimData::embedded();
        for (_, file) in super::super::fp_arms::arms_files(anim, &vetf_sim::GameData::embedded().frames) {
            if crate::config::assets_root().join(&file).exists() {
                fingers_close_toward_the_palm(anim, &file);
            }
        }
    }

    fn fingers_close_toward_the_palm(anim: &PlayerAnimData, file: &str) {
        use super::super::rain::{SOCKET_HAND_L, SOCKET_HAND_R, rig_key};
        let Some(nodes) = glb_nodes(file) else { return };
        let mut world = World::new();
        let root = world.spawn(Transform::default()).id();
        let found = spawn_nodes(&mut world, &nodes, root);
        for (side, socket, pose) in [("r", SOCKET_HAND_R, "rifle_grip"), ("l", SOCKET_HAND_L, "vertical_wrap")] {
            let socket =
                *found.iter().find(|(n, _)| rig_key(n) == socket).unwrap_or_else(|| panic!("{file}: {socket}")).1;
            let tips: Vec<Entity> = ["index", "middle", "ring", "pinky", "thumb"]
                .iter()
                .map(|f| found[&format!("{f}_03_{side}")])
                .collect();
            let p = *anim.hands.pose(pose).unwrap();
            let f2 = found.clone();
            let (before, after, normal) = world
                .run_system_once(move |mut t: Query<&mut Transform>, p_: Query<&ChildOf>| {
                    let frame = |e: Entity, t: &Query<&mut Transform>| {
                        let mut m = Affine3A::IDENTITY;
                        let mut at = e;
                        while at != root {
                            m = t.get(at).map_or(Affine3A::IDENTITY, |t| t.compute_affine()) * m;
                            at = p_.get(at).unwrap().parent();
                        }
                        m
                    };
                    let rig = HandRig::new(side, socket, |n| f2.get(n).copied(), |e| Some(frame(e, &t)))
                        .unwrap()
                        .with_rest(|e| t.get(e).ok().map(|t| t.rotation));
                    let normal = rot(&frame(socket, &t)) * if side == "r" { Vec3::X } else { Vec3::Y };
                    let at = |t: &Query<&mut Transform>| -> Vec<Vec3> {
                        tips.iter().map(|e| Vec3::from(frame(*e, t).translation)).collect()
                    };
                    let before = at(&t);
                    rig.apply(&mut t, &p, 1.0);
                    (before, at(&t), normal)
                })
                .unwrap();
            for (k, (b, a)) in before.iter().zip(&after).enumerate() {
                let toward = (*a - *b).dot(normal);
                assert!(toward > 0.004, "{file}: {side} finger {k}: {toward} toward the palm");
            }
        }
    }
}
