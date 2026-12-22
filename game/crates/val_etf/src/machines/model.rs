//! The machines' parts, built in code in the ink-and-cel kit (`harbour::mesh::ArtMesh`, flat faces the cel shading
//! bands and the ink pass outlines). Original designs (DIRECTION_LOG 52): working machines of the Caretakers, bone
//! shells over graphite frames, safety-orange service parts, one sensor light.
//!
//! - **HOUND**: a quadruped the size of a large dog. A deep bulldog chest over a narrow graphite waist, a low wedge
//!   head with a sensor bar across its face, a battery hump on its back with a whip antenna, a twin-barrel pod on a
//!   turret ring between the shoulders, padded feet.
//! - **SKITTER**: a seed pod on six thin legs, blunt spikes on its back, an orange belly plate and a lamp at the front.
//!
//! Each part is its own mesh with its pivot at the origin, so the view poses it on its own (the head turns, the pod
//! rises, legs follow the IK, a broken part falls off). The paint slots are the harbour kit's; the machines colour
//! them with their own palette ([`colour`]) and the sensor's colour follows the machine's mind.
//!
//! The design frame: x to the machine's right, y forward, z up (`to_bevy` turns it into Bevy's: forward is -Z).

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use vetf_sim::machines::{AnimSpec, BoxSpec, Kind, KindSpec, Knee, LegSpec, MachinePose, PartEffect, local};

/// The paint slots a machine uses.
pub const BONE: Paint = Paint::CabWhite;
pub const ORANGE: Paint = Paint::RackOrange;
pub const GRAPHITE: Paint = Paint::SteelDark;
pub const RUBBER: Paint = Paint::Rubber;
/// The sensor light (its colour follows the mind: `view`).
pub const SENSOR: Paint = Paint::Lamp;

/// The machines' palette (sRGB) for a paint slot.
pub fn colour(paint: Paint) -> [u8; 3] {
    match paint {
        BONE => [226, 220, 204],
        ORANGE => [238, 124, 46],
        GRAPHITE => [62, 66, 78],
        RUBBER => [40, 42, 50],
        SENSOR => [80, 230, 214],
        other => other.srgb(),
    }
}

/// One of the machines' meshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    HoundBody,
    HoundHead,
    HoundBattery,
    HoundPod,
    HoundThigh,
    HoundShin,
    /// The hind legs' upper and lower segments.
    HoundHaunch,
    HoundHock,
    SkitterBody,
    SkitterThigh,
    SkitterShin,
}

impl Piece {
    pub const ALL: [Piece; 11] = [
        Piece::HoundBody,
        Piece::HoundHead,
        Piece::HoundBattery,
        Piece::HoundPod,
        Piece::HoundThigh,
        Piece::HoundShin,
        Piece::HoundHaunch,
        Piece::HoundHock,
        Piece::SkitterBody,
        Piece::SkitterThigh,
        Piece::SkitterShin,
    ];

    pub fn kind(self) -> Kind {
        match self {
            Piece::SkitterBody | Piece::SkitterThigh | Piece::SkitterShin => Kind::Skitter,
            _ => Kind::Hound,
        }
    }

    /// A leg's upper and lower segment: a HOUND's hind legs have their own.
    pub fn of_leg(kind: Kind, leg: &LegSpec) -> [Piece; 2] {
        match kind {
            // the data's hips are (right, up, forward)
            Kind::Hound if leg.hip.2 < 0.0 => [Piece::HoundHaunch, Piece::HoundHock],
            Kind::Hound => [Piece::HoundThigh, Piece::HoundShin],
            Kind::Skitter => [Piece::SkitterThigh, Piece::SkitterShin],
        }
    }

    /// The part a rigid piece stands for (its effect), for placing and breaking it.
    pub fn effect(self) -> Option<PartEffect> {
        match self {
            Piece::HoundHead => Some(PartEffect::Blind),
            Piece::HoundBattery => Some(PartEffect::Overload),
            Piece::HoundPod => Some(PartEffect::Gun),
            _ => None,
        }
    }

    /// The box a piece must stay in (Bevy frame, about its pivot): a rigid part's hitbox, a body's, a limb's
    /// segment (from its pivot down `len`), with a little give for the joints that overhang.
    pub fn footprint(self, spec: &KindSpec) -> (Vec3, Vec3) {
        let slack = Vec3::splat(0.08);
        let boxed = |b: &BoxSpec| {
            let h = Vec3::new(b.half.0, b.half.1, b.half.2) + slack;
            (-h, h)
        };
        let limb = |len: f32, r: f32| (Vec3::new(-r, -len - 0.06, -r), Vec3::new(r, r, r));
        // a HOUND's leg is as deep as its hit box
        let leg = |len: f32| (Vec3::new(-0.1, -len - 0.06, -0.14), Vec3::new(0.1, 0.1, 0.14));
        match self {
            Piece::HoundBody | Piece::SkitterBody => boxed(&BoxSpec { at: spec.body.at, half: spec.body.half }),
            Piece::HoundThigh | Piece::HoundHaunch => leg(spec.anim.thigh_m),
            Piece::HoundShin | Piece::HoundHock => leg(spec.anim.shin_m),
            Piece::SkitterThigh => limb(spec.anim.thigh_m, 0.1),
            Piece::SkitterShin => limb(spec.anim.shin_m, 0.1),
            p => spec.part_with(p.effect().expect("a rigid part")).map_or((Vec3::ZERO, Vec3::ZERO), |i| {
                let s = &spec.parts[i];
                let (lo, hi) = boxed(&BoxSpec { at: s.at, half: s.half });
                // the battery's whip antenna stands above its box
                (lo, if p == Piece::HoundBattery { hi + Vec3::Y * 0.3 } else { hi })
            }),
        }
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A cross-section across y: bottom half-width, top half-width, bottom and top heights.
fn ring(y: f32, wb: f32, wt: f32, zb: f32, zt: f32) -> [Vec3; 4] {
    [v(-wb, y, zb), v(wb, y, zb), v(wt, y, zt), v(-wt, y, zt)]
}

/// A tapered block between two sections.
fn block(m: &mut ArtMesh, paint: Paint, a: [Vec3; 4], b: [Vec3; 4]) {
    m.hexa(paint, [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]);
}

/// Builds one piece (`anim` gives the limbs their length).
pub fn build(piece: Piece, anim: &AnimSpec) -> ArtMesh {
    let mut m = ArtMesh::default();
    match piece {
        Piece::HoundBody => hound_body(&mut m),
        Piece::HoundHead => hound_head(&mut m),
        Piece::HoundBattery => hound_battery(&mut m),
        Piece::HoundPod => hound_pod(&mut m),
        Piece::HoundThigh | Piece::HoundHaunch => {
            let l = anim.thigh_m;
            m.frustum(BONE, v(0.0, 0.0, 0.0), v(0.0, 0.0, -l + 0.03), 0.062, 0.046, 6);
            // an orange service band, and the knee's rubber joint across it
            m.frustum(ORANGE, v(0.0, 0.0, -l * 0.42), v(0.0, 0.0, -l * 0.58), 0.06, 0.056, 6);
            m.prism(RUBBER, v(-0.055, 0.0, -l), v(0.055, 0.0, -l), 0.042, 8);
            m.prism(RUBBER, v(-0.07, 0.0, 0.0), v(0.07, 0.0, 0.0), 0.058, 8);
        }
        Piece::HoundShin | Piece::HoundHock => {
            let l = anim.shin_m;
            m.bar(GRAPHITE, v(0.0, 0.0, -0.02), v(0.0, 0.0, -l + 0.05), 0.05);
            // a piston along the back of the shin
            m.bar(BONE, v(0.0, -0.035, -0.04), v(0.0, -0.03, -l * 0.6), 0.025);
            // the padded foot
            m.frustum(RUBBER, v(0.0, 0.0, -l + 0.06), v(0.0, 0.0, -l), 0.035, 0.058, 8);
        }
        Piece::SkitterBody => skitter_body(&mut m),
        Piece::SkitterThigh => {
            let l = anim.thigh_m;
            m.bar(GRAPHITE, v(0.0, 0.0, 0.0), v(0.0, 0.0, -l), 0.026);
            m.prism(ORANGE, v(-0.02, 0.0, -l), v(0.02, 0.0, -l), 0.018, 6);
        }
        Piece::SkitterShin => {
            let l = anim.shin_m;
            m.bar(BONE, v(0.0, 0.0, -0.01), v(0.0, 0.0, -l + 0.035), 0.02);
            m.frustum(ORANGE, v(0.0, 0.0, -l + 0.04), v(0.0, 0.0, -l), 0.016, 0.0, 5);
        }
    }
    m
}

/// The HOUND's body, its pivot the body box's centre (0.5 m up): the chest forward, the waist, the hips behind.
fn hound_body(m: &mut ArtMesh) {
    // the deep chest, its front sloping back
    block(m, BONE, ring(0.43, 0.17, 0.21, -0.11, 0.14), ring(0.06, 0.22, 0.27, -0.17, 0.18));
    // the narrow graphite waist
    block(m, GRAPHITE, ring(0.08, 0.12, 0.15, -0.07, 0.12), ring(-0.24, 0.12, 0.15, -0.06, 0.11));
    // the hips
    block(m, BONE, ring(-0.22, 0.17, 0.2, -0.12, 0.14), ring(-0.44, 0.13, 0.16, -0.08, 0.1));
    // a safety-orange stripe down the spine, and a grille under the chest
    m.bar(ORANGE, v(0.0, 0.1, 0.19), v(0.0, 0.38, 0.156), 0.07);
    m.cuboid(GRAPHITE, v(-0.15, 0.08, -0.2), v(0.15, 0.36, -0.14));
    // hip and shoulder joints (rubber drums across the body where the legs hang)
    for (x, y) in [(-1.0f32, 0.36f32), (1.0, 0.36), (-1.0, -0.36), (1.0, -0.36)] {
        m.prism(RUBBER, v(x * 0.13, y, -0.04), v(x * 0.27, y, -0.04), 0.075, 8);
    }
    // the tail stub
    m.bar(GRAPHITE, v(0.0, -0.42, 0.06), v(0.0, -0.48, 0.11), 0.05);
}

/// The HOUND's head, its pivot the head box's centre: a low wedge, a sensor bar across the face, a graphite jaw and
/// the neck that reaches back into the chest.
fn hound_head(m: &mut ArtMesh) {
    block(m, BONE, ring(-0.12, 0.1, 0.1, -0.07, 0.08), ring(0.11, 0.09, 0.065, -0.05, 0.025));
    m.bar(SENSOR, v(-0.1, 0.118, -0.005), v(0.1, 0.118, -0.005), 0.042);
    m.cuboid(GRAPHITE, v(-0.07, -0.02, -0.1), v(0.07, 0.1, -0.052));
    m.bar(GRAPHITE, v(0.0, -0.18, -0.02), v(0.0, -0.1, 0.0), 0.08);
    // ear fins
    for x in [-1.0f32, 1.0] {
        m.wedge(ORANGE, v(x * 0.06 - 0.012, -0.1, 0.07), v(x * 0.06 + 0.012, -0.02, 0.13), v(0.0, -1.0, 0.0));
    }
}

/// The battery hump, its pivot the battery box's centre: an orange cell under a graphite cap, a whip antenna.
fn hound_battery(m: &mut ArtMesh) {
    block(m, ORANGE, ring(-0.15, 0.13, 0.1, -0.07, 0.05), ring(0.15, 0.13, 0.1, -0.07, 0.05));
    m.cuboid(GRAPHITE, v(-0.08, -0.1, 0.045), v(0.08, 0.1, 0.075));
    // warning ribs
    for y in [-0.1f32, 0.0, 0.1] {
        m.bar(GRAPHITE, v(-0.135, y, -0.05), v(0.135, y, -0.05), 0.022);
    }
    m.bar(GRAPHITE, v(0.07, -0.08, 0.07), v(0.09, -0.14, 0.4), 0.014);
    m.prism(ORANGE, v(0.09, -0.14, 0.38), v(0.09, -0.14, 0.42), 0.016, 5);
}

/// The shoulder pod, its pivot the pod box's centre: a turret ring, a housing and twin barrels.
fn hound_pod(m: &mut ArtMesh) {
    m.prism(GRAPHITE, v(0.0, 0.0, -0.08), v(0.0, 0.0, -0.04), 0.1, 10);
    block(m, BONE, ring(-0.09, 0.1, 0.085, -0.045, 0.06), ring(0.09, 0.1, 0.08, -0.045, 0.04));
    for x in [-0.045f32, 0.045] {
        m.prism(GRAPHITE, v(x, 0.05, 0.0), v(x, 0.17, 0.0), 0.022, 6);
        m.frustum(ORANGE, v(x, 0.15, 0.0), v(x, 0.19, 0.0), 0.03, 0.026, 6);
    }
}

/// The SKITTER's body, its pivot the body box's centre (0.21 m up): a seed pod, spikes along its back, a lamp.
fn skitter_body(m: &mut ArtMesh) {
    m.frustum(GRAPHITE, v(0.0, -0.17, 0.0), v(0.0, 0.0, 0.0), 0.08, 0.14, 8);
    m.frustum(GRAPHITE, v(0.0, -0.01, 0.0), v(0.0, 0.15, 0.0), 0.14, 0.07, 8);
    m.cuboid(ORANGE, v(-0.08, -0.09, -0.15), v(0.08, 0.09, -0.1));
    for (x, y) in [(0.0f32, -0.1f32), (-0.06, -0.02), (0.06, -0.02), (0.0, 0.05), (-0.07, 0.08), (0.07, 0.08)] {
        let base = v(x, y, 0.09);
        let tip = v(x * 1.6, y, 0.185);
        m.frustum(BONE, base, tip, 0.028, 0.006, 5);
    }
    m.prism(SENSOR, v(0.0, 0.13, 0.02), v(0.0, 0.19, 0.02), 0.035, 8);
    // the six leg sockets
    for (x, y) in [(-1.0f32, 0.09f32), (1.0, 0.09), (-1.0, 0.0), (1.0, 0.0), (-1.0, -0.09), (1.0, -0.09)] {
        m.prism(RUBBER, v(x * 0.08, y, -0.02), v(x * 0.15, y, -0.02), 0.03, 6);
    }
}

/// Where each piece of a machine is, in the world, for a pose: the rigid parts on the body, each leg's thigh and
/// shin from its hip to the knee and the foot the IK found. `body` is the body's transform (`body_transform`);
/// `feet` one per leg; `look` the head's turn; `pod_up` how far the pod has risen (0..1, a burst's tell).
pub struct Posed {
    pub piece: Piece,
    /// The part it belongs to (its index in the kind's `parts`), if it can break off.
    pub part: Option<usize>,
    pub at: Transform,
}

/// The body's transform: over its box's place, raised by `lift`, dropped by the crouch, pitched nose up by `pitch`.
pub fn body_transform(spec: &KindSpec, pose: &MachinePose, lift: f32, pitch: f32) -> Transform {
    let at = local(spec.body.at) + Vec3::Y * (lift - pose.crouch * spec.anim.crouch_m);
    Transform::from_translation(pose.at(at)).with_rotation(pose.rot() * Quat::from_rotation_x(pitch))
}

/// The world transform of a limb from `a` to `b` (its mesh hangs from its pivot down -Y), turned so its x axis
/// lies across the machine (`across`).
pub fn limb(a: Vec3, b: Vec3, across: Vec3) -> Transform {
    let down = (b - a).normalize_or(Vec3::NEG_Y);
    let y = -down;
    let x = (across - y * across.dot(y)).normalize_or(y.any_orthonormal_vector());
    let z = x.cross(y);
    Transform::from_translation(a).with_rotation(Quat::from_mat3(&Mat3::from_cols(x, y, z)))
}

/// The same for a leg whose knee bends outward: it hinges along the machine (`back`, its rear), so its x axis is the limb's
/// inner or outer side whichever way it points.
pub fn splayed_limb(a: Vec3, b: Vec3, back: Vec3) -> Transform {
    let y = -(b - a).normalize_or(Vec3::NEG_Y);
    let z = (back - y * back.dot(y)).normalize_or(y.any_orthonormal_vector());
    Transform::from_translation(a).with_rotation(Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)))
}

/// Every piece of a machine posed (see [`Posed`]).
pub fn pose_pieces(kind: Kind, spec: &KindSpec, body: &Transform, feet: &[Vec3], look: f32, pod_up: f32) -> Vec<Posed> {
    let mut out = Vec::new();
    let body_c = local(spec.body.at);
    let on_body = |p: Vec3| body.transform_point(p - body_c);
    let body_piece = match kind {
        Kind::Hound => Piece::HoundBody,
        Kind::Skitter => Piece::SkitterBody,
    };
    out.push(Posed { piece: body_piece, part: None, at: *body });
    for piece in [Piece::HoundHead, Piece::HoundBattery, Piece::HoundPod] {
        if piece.kind() != kind {
            continue;
        }
        let Some(i) = spec.part_with(piece.effect().expect("rigid")) else { continue };
        let s = &spec.parts[i];
        let mut place = local(s.at);
        let mut rot = body.rotation;
        match piece {
            Piece::HoundHead => rot *= Quat::from_rotation_y(look.clamp(-1.2, 1.2)),
            Piece::HoundPod => place += Vec3::Y * 0.06 * pod_up.clamp(0.0, 1.0),
            _ => {}
        }
        out.push(Posed { piece, part: Some(i), at: Transform::from_translation(on_body(place)).with_rotation(rot) });
    }
    // legs: the leg parts in order (a SKITTER's legs are one part that never breaks)
    let leg_parts: Vec<usize> =
        spec.parts.iter().enumerate().filter(|(_, p)| p.effect == PartEffect::Leg).map(|(i, _)| i).collect();
    let (across, back) = (body.rotation * Vec3::X, body.rotation * Vec3::Z);
    for (li, leg) in spec.anim.legs.iter().enumerate() {
        let Some(&foot) = feet.get(li) else { continue };
        let hip = on_body(local(leg.hip));
        let bend = leg_bend(body, leg);
        let (knee, reached) = vetf_sim::machines::gait::two_bone(hip, foot, spec.anim.thigh_m, spec.anim.shin_m, bend);
        let part = leg_parts.get(li).copied();
        let [thigh, shin] = Piece::of_leg(kind, leg);
        let place = |from: Vec3, to: Vec3| match leg.knee {
            Knee::Out => splayed_limb(from, to, back),
            Knee::Forward | Knee::Back => limb(from, to, across),
        };
        out.push(Posed { piece: thigh, part, at: place(hip, knee) });
        out.push(Posed { piece: shin, part, at: place(knee, reached) });
    }
    out
}

/// The way a leg's knee bends with the body as it stands (pitched): forward, back, or out and up.
fn leg_bend(body: &Transform, leg: &LegSpec) -> Vec3 {
    let fwd = body.rotation * Vec3::NEG_Z;
    match leg.knee {
        Knee::Forward => fwd,
        Knee::Back => -fwd,
        Knee::Out => {
            let side = body.rotation * Vec3::new(leg.hip.0, 0.0, 0.0).normalize_or(Vec3::X);
            (side + Vec3::Y * 0.8).normalize()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::machines::MachinesFile;

    fn file() -> MachinesFile {
        MachinesFile::embedded()
    }

    #[test]
    fn every_piece_is_built_inside_its_footprint() {
        let f = file();
        for piece in Piece::ALL {
            let spec = f.kind(piece.kind());
            let m = build(piece, &spec.anim);
            assert!(m.triangles() > 10, "{piece:?} has a shape");
            // `bounds` is in the design frame; the footprint in Bevy's
            let (dl, dh) = m.bounds().expect("faces");
            let (a, b) = (crate::harbour::mesh::to_bevy(dl), crate::harbour::mesh::to_bevy(dh));
            let (lo, hi) = (a.min(b), a.max(b));
            let (fl, fh) = piece.footprint(spec);
            let (fl, fh) = (fl - Vec3::splat(1e-3), fh + Vec3::splat(1e-3));
            assert!(
                lo.cmpge(fl).all() && hi.cmple(fh).all(),
                "{piece:?} spans {lo:.3}..{hi:.3}, outside its footprint {fl:.3}..{fh:.3}"
            );
        }
    }

    #[test]
    fn no_piece_has_faces_that_flicker() {
        let f = file();
        for piece in Piece::ALL {
            let m = build(piece, &f.kind(piece.kind()).anim);
            let fights = m.fighting_faces(5);
            assert!(fights.is_empty(), "{piece:?}: {fights:#?}");
        }
    }

    #[test]
    fn the_machines_keep_to_their_palette() {
        let f = file();
        for piece in Piece::ALL {
            for paint in build(piece, &f.kind(piece.kind()).anim).parts.keys() {
                assert!([BONE, ORANGE, GRAPHITE, RUBBER, SENSOR].contains(paint), "{piece:?} paints {paint:?}");
                let c = colour(*paint);
                assert!(c.iter().any(|&x| x > 30), "{paint:?} is not black");
            }
        }
    }

    #[test]
    fn a_standing_pose_puts_every_piece_where_its_part_is() {
        let f = file();
        for kind in Kind::ALL {
            let spec = f.kind(kind);
            let pose = MachinePose { pos: Vec3::new(3.0, 1.0, -2.0), yaw: 0.7, crouch: 0.0 };
            let body = body_transform(spec, &pose, 0.0, 0.0);
            let feet: Vec<Vec3> =
                spec.anim.legs.iter().map(|l| vetf_sim::machines::gait::rest(&pose, &spec.anim, l)).collect();
            let posed = pose_pieces(kind, spec, &body, &feet, 0.0, 0.0);
            assert_eq!(posed.len(), 1 + spec.anim.legs.len() * 2 + if kind == Kind::Hound { 3 } else { 0 });
            for p in &posed {
                if let Some(i) = p.part
                    && p.piece.effect().is_some()
                {
                    let want = pose.at(local(spec.parts[i].at));
                    assert!(p.at.translation.distance(want) < 1e-3, "{:?} at its hitbox", p.piece);
                }
            }
            // each shin ends on its foot (they are all in reach standing)
            for (li, foot) in feet.iter().enumerate() {
                let shin = &posed[posed.len() - spec.anim.legs.len() * 2 + li * 2 + 1];
                let end = shin.at.transform_point(Vec3::NEG_Y * spec.anim.shin_m);
                assert!(end.distance(*foot) < 0.05, "{kind:?} leg {li}: shin ends at {end}, foot at {foot}");
            }
        }
    }

    #[test]
    fn a_splayed_leg_keeps_its_upper_side_up() {
        // the left leg's outer side (its -x) through a whole swing, from raised to hanging
        for deg in [40.0f32, 10.0, 0.5, -0.5, -10.0, -60.0] {
            let to = Vec3::new(-deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
            let t = splayed_limb(Vec3::ZERO, to, Vec3::Z);
            assert!((t.rotation * Vec3::NEG_Y).distance(to) < 1e-5, "{deg}: it reaches its end");
            let outer = t.rotation * Vec3::NEG_X;
            assert!(outer.y > 0.0, "{deg}: its upper side is {outer}");
        }
    }

    /// Writes the machines, posed, for the contact sheet (`art/mocks/machines/`), in the props preview's format
    /// (`machines.bin` and `machines.json` in the folder `MACHINES_PREVIEW` names).
    #[test]
    #[ignore = "MACHINES_PREVIEW=<folder> cargo test -p val_etf --bin val_etf export_machines_preview -- --ignored"]
    fn export_machines_preview() {
        let dir = std::path::PathBuf::from(std::env::var("MACHINES_PREVIEW").expect("MACHINES_PREVIEW=<folder>"));
        let f = file();
        let mut bin: Vec<u8> = Vec::new();
        let mut props = Vec::new();
        // (kind, heading, crouch, head turn, pod up, broken parts, id, name)
        let shots: [(Kind, f32, f32, f32, f32, u16, &str, &str); 6] = [
            (Kind::Hound, 0.0, 0.0, 0.0, 0.0, 0, "hound", "HOUND"),
            (Kind::Hound, -0.9, 0.0, 0.5, 1.0, 0, "hound_burst", "HOUND: pod up (burst tell)"),
            (Kind::Hound, 0.6, 1.0, 0.0, 0.0, 0, "hound_lunge", "HOUND: crouched (lunge tell)"),
            (Kind::Hound, 2.6, 0.0, -0.3, 0.0, 0b0000_0011, "hound_broken", "HOUND: head and a leg shot off"),
            (Kind::Skitter, 0.4, 0.0, 0.0, 0.0, 0, "skitter", "SKITTER"),
            (Kind::Skitter, -2.4, 1.0, 0.0, 0.0, 0, "skitter_leap", "SKITTER: crouched (leap tell)"),
        ];
        for (kind, yaw, crouch, look, pod_up, broken, id, name) in shots {
            let spec = f.kind(kind);
            let pose = MachinePose { pos: Vec3::ZERO, yaw, crouch };
            let body = body_transform(spec, &pose, 0.0, if crouch > 0.5 { -0.08 } else { 0.0 });
            let feet: Vec<Vec3> =
                spec.anim.legs.iter().map(|l| vetf_sim::machines::gait::rest(&pose, &spec.anim, l)).collect();
            // every piece in the world, one mesh per paint
            let mut all: std::collections::BTreeMap<Paint, (Vec<Vec3>, Vec<Vec3>, Vec<u32>)> = Default::default();
            for p in pose_pieces(kind, spec, &body, &feet, look, pod_up) {
                if p.part.is_some_and(|i| broken & (1 << i) != 0) {
                    continue;
                }
                let mat = p.at.to_matrix();
                for (paint, part) in build(p.piece, &spec.anim).parts {
                    let e = all.entry(paint).or_default();
                    let base = e.0.len() as u32;
                    e.0.extend(part.positions.iter().map(|q| mat.transform_point3(Vec3::from_array(*q))));
                    e.1.extend(part.normals.iter().map(|n| mat.transform_vector3(Vec3::from_array(*n)).normalize()));
                    e.2.extend(part.indices.iter().map(|i| i + base));
                }
            }
            // the sheet frames a prop from its corner (design x and y from 0): shift it there
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for (pos, _, _) in all.values() {
                for q in pos {
                    lo = lo.min(*q);
                    hi = hi.max(*q);
                }
            }
            let shift = Vec3::new(-lo.x, 0.0, -hi.z);
            let mut parts = Vec::new();
            let mut tris = 0;
            for (paint, (pos, nrm, idx)) in all {
                let (vo, vn) = (bin.len(), pos.len());
                bin.extend(pos.iter().flat_map(|q| (*q + shift).to_array()).flat_map(|x| x.to_le_bytes()));
                let no = bin.len();
                bin.extend(nrm.iter().flat_map(|n| n.to_array()).flat_map(|x| x.to_le_bytes()));
                let io = bin.len();
                bin.extend(idx.iter().flat_map(|i| i.to_le_bytes()));
                tris += idx.len() / 3;
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": colour(paint), "emissive": paint == SENSOR,
                    "pos": vo, "nrm": no, "idx": io, "verts": vn, "count": idx.len(),
                }));
            }
            let size = hi - lo;
            props.push(serde_json::json!({
                "id": id, "name": name, "group": spec.name, "size": [size.x, size.z, size.y], "tris": tris, "parts": parts,
            }));
        }
        let u = crate::harbour::HarbourArtData::embedded().cel.uniform();
        let v = |v: bevy::math::Vec4| v.to_array();
        let index = serde_json::json!({ "props": props, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("machines.bin"), bin).unwrap();
        std::fs::write(dir.join("machines.json"), index.to_string()).unwrap();
    }
}
