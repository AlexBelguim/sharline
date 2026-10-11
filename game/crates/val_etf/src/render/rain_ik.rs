//! Hands on guns: where each gun wants hands, measured from its own nodes once it is assembled, and a two-bone IK
//! that puts Rain's hands there. Shared by her third-person body ([`super::rain`]) and the first-person arms
//! ([`super::fp_arms`]).
//!
//! Everything is found by the socket convention (art/WEAPON_MODULAR_SPEC.md), so a gun that lands later with the same
//! sockets works without code: the grip is the gun's origin, the support hand goes on `*_SOCKET_LeftHand` (an
//! attached foregrip's or launcher's before the gun's own: the deepest one), the reload's hand on `*_SOCKET_Mag`, and
//! the stock's butt is the rear face of whatever hangs on `*_SOCKET_Stock` (its `*ButtPad` mesh when it has one). A
//! gun without a stock (a pistol) has no butt: it is held in the hand, not at the shoulder.

use super::{HeldGun, Viewmodel};
use crate::weapon_models::Assembling;
use bevy::camera::primitives::Aabb;
use bevy::ecs::query::QueryFilter;
use bevy::math::Affine3A;
use bevy::prelude::*;

/// Where a gun wants hands, in its own frame (its root node, glTF weapon axes: the grip at the origin, the muzzle
/// along +Z, up +Y, the gun's left +X).
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct GunGrips {
    /// The support hand's socket.
    pub left: Option<Transform>,
    /// The middle of the stock's butt (its rear face). None: no stock, held in the hand.
    pub butt: Option<Vec3>,
    /// The magazine socket.
    pub mag: Option<Vec3>,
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
fn local_to(node: Entity, top: Entity, parents: &Query<&ChildOf>, transforms: &Query<&Transform>) -> Affine3A {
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
#[allow(clippy::type_complexity)]
pub(super) fn measure_guns(
    mut commands: Commands,
    roots: Query<(Entity, &ChildOf), (With<WorldAssetRoot>, Without<GunGrips>, Without<Assembling>)>,
    holders: Query<(), Or<(With<HeldGun>, With<Viewmodel>)>>,
    tree: Query<&Children>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    meshes: Query<Option<&Aabb>, With<Mesh3d>>,
) {
    for (root, child_of) in &roots {
        if !holders.contains(child_of.parent()) || tree.get(root).is_err() {
            continue;
        }
        let (mut left, mut mag, mut stock) = (None::<(usize, Entity)>, None, None);
        for e in tree.iter_descendants(root) {
            let Ok(name) = names.get(e) else { continue };
            let n = name.as_str();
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
        let grips = GunGrips {
            left: left.map(|(_, e)| {
                let (_, r, t) = local_to(e, root, &parents, &transforms).to_scale_rotation_translation();
                Transform::from_translation(t).with_rotation(r)
            }),
            butt,
            mag: mag.map(|e| Vec3::from(local_to(e, root, &parents, &transforms).translation)),
        };
        commands.entity(root).insert(grips);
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

/// One arm's nodes: the upper arm, forearm and hand, and the hand's socket (a child of the hand).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmChain {
    pub upper: Entity,
    pub lower: Entity,
    pub hand: Entity,
    pub socket: Entity,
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
    let want_hand = target * s.compute_affine().inverse();
    let (elbow, wrist) = limb.solve(want_hand.translation.into(), pole);
    let turn_u = Quat::from_rotation_arc(
        (limb.elbow - limb.shoulder).normalize_or_zero(),
        (elbow - limb.shoulder).normalize_or_zero(),
    );
    let new_u = turn_u * rot(&mu);
    let lower_now = (turn_u * (limb.wrist - limb.elbow)).normalize_or_zero();
    let turn_l = Quat::from_rotation_arc(lower_now, (wrist - elbow).normalize_or_zero());
    let new_l = turn_l * turn_u * rot(&ml);
    let lu = (rot(&parent).inverse() * new_u).normalize();
    let ll = (new_u.inverse() * new_l).normalize();
    let lh = (new_l.inverse() * rot(&want_hand)).normalize();
    for (e, from, to) in [(arm.upper, u.rotation, lu), (arm.lower, l.rotation, ll), (arm.hand, h.rotation, lh)] {
        if let Ok(mut t) = transforms.get_mut(e) {
            t.rotation = from.slerp(to, w);
        }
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
        let arm = ArmChain { upper, lower, hand, socket };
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
        world.run_system_once(measure_guns).unwrap();
        world.flush();
        let r = *world.get::<GunGrips>(rifle).unwrap();
        let left = r.left.unwrap().translation;
        assert!(left.abs_diff_eq(Vec3::new(0.0, -0.06, 0.32), 1e-6), "the foregrip's: {left}");
        assert!(r.mag.unwrap().abs_diff_eq(Vec3::new(0.0, 0.01, 0.15), 1e-6));
        let butt = r.butt.unwrap();
        assert!(butt.abs_diff_eq(Vec3::new(0.0, 0.01, -0.28), 1e-5), "the pad's rear face: {butt}");
        assert_eq!(world.get::<GunGrips>(pistol).unwrap().butt, None);
    }
}
