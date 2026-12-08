//! The worn armor's plates, built in a body model's bind pose (pure: the tests run it).
//!
//! A [`Skeleton`] is the bind pose of the bones the plates ride (from the skin's inverse bind matrices); its
//! [`BodyFrame`] (right, up, front) comes from the bones themselves, so the build does not care how a GLB's axes are
//! turned. Each plate is a slab bent round a bone ([`Arc`]: a forearm guard, a shin guard, a chest plate round the
//! spine) or a cap ([`Dome`]: the crown), sized from the frame's measured body ([`Fit`]) and the tier's look
//! ([`TierLook`]). Every face has its own vertices and normal, so the cel material bands each face on its own and the
//! ink finds every edge.

use bevy::asset::RenderAssetUsages;
use bevy::math::{Affine3A, Mat4, Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::FRAC_PI_2;
use vetf_sim::zone::Zone;

// ---------------------------------------------------------------------------------------------- the pieces

/// One plate (or pair of plates, left and right) of a part of the halo. `armor_look.ron` `unlock` says the tier each
/// comes on at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Piece {
    // HEAD
    Crown,
    Nape,
    Ears,
    Crest,
    // TORSO
    Chest,
    Back,
    Flanks,
    Collar,
    // ARMS (both)
    Forearm,
    Pauldron,
    Bicep,
    Couter,
    // LEGS (both)
    Shin,
    Thigh,
    Knee,
    Tasset,
}

impl Piece {
    pub const ALL: [Piece; 16] = [
        Piece::Crown,
        Piece::Nape,
        Piece::Ears,
        Piece::Crest,
        Piece::Chest,
        Piece::Back,
        Piece::Flanks,
        Piece::Collar,
        Piece::Forearm,
        Piece::Pauldron,
        Piece::Bicep,
        Piece::Couter,
        Piece::Shin,
        Piece::Thigh,
        Piece::Knee,
        Piece::Tasset,
    ];

    /// The part of the halo it shows.
    pub fn zone(self) -> Zone {
        use Piece::*;
        match self {
            Crown | Nape | Ears | Crest => Zone::Head,
            Chest | Back | Flanks | Collar => Zone::Torso,
            Forearm | Pauldron | Bicep | Couter => Zone::Arms,
            Shin | Thigh | Knee | Tasset => Zone::Legs,
        }
    }

    /// Whether our own first-person arms wear it: only what sits on the forearms (a pauldron would fill the edge of
    /// the view).
    pub fn in_first_person(self) -> bool {
        matches!(self, Piece::Forearm | Piece::Couter)
    }
}

/// The pieces a part wears at `tier` (0: none), in [`Piece::ALL`]'s order: every piece whose unlock tier it has reached.
pub fn pieces_for(zone: Zone, tier: u8, unlock: &BTreeMap<Piece, u8>) -> Vec<Piece> {
    Piece::ALL
        .into_iter()
        .filter(|p| p.zone() == zone && tier > 0 && unlock.get(p).is_some_and(|u| *u <= tier))
        .collect()
}

/// A tier's look (`armor_look.ron` `tiers`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TierLook {
    /// How much a plate covers (its reach along a limb and round it).
    pub size: f32,
    /// The plate's thickness.
    pub thick: f32,
    /// The tier strip's width.
    pub accent: f32,
}

// ---------------------------------------------------------------------------------------------- the body's measure

/// The head round the head bone.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HeadFit {
    pub half_w: f32,
    pub top: f32,
    pub front: f32,
    pub back: f32,
}

/// The chest round spine_03.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TorsoFit {
    pub half_w: f32,
    pub front: f32,
    pub back: f32,
    pub top: f32,
    pub bottom: f32,
}

/// A limb's section round its bone: `out` toward the plate's face, `side` across.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LimbFit {
    pub out: f32,
    pub side: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SideFit {
    pub upperarm: LimbFit,
    pub lowerarm: LimbFit,
    pub thigh: LimbFit,
    pub calf: LimbFit,
}

/// Moves a part's plates by hand (right, up, front).
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Nudge {
    pub head: (f32, f32, f32),
    pub torso: (f32, f32, f32),
    pub arms: (f32, f32, f32),
    pub legs: (f32, f32, f32),
}

impl Nudge {
    fn of(&self, zone: Zone) -> (f32, f32, f32) {
        match zone {
            Zone::Head => self.head,
            Zone::Torso => self.torso,
            Zone::Arms => self.arms,
            Zone::Legs => self.legs,
        }
    }
}

/// A body model's measure (`armor_look.ron` `fits`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Fit {
    pub head: HeadFit,
    pub torso: TorsoFit,
    pub l: SideFit,
    pub r: SideFit,
    #[serde(default)]
    pub nudge: Nudge,
}

// ---------------------------------------------------------------------------------------------- the skeleton

/// The bones the plates ride and the ones that set the body's frame.
pub const BONES: [&str; 16] = [
    "pelvis",
    "spine_03",
    "neck_01",
    "head",
    "upperarm_l",
    "lowerarm_l",
    "hand_l",
    "upperarm_r",
    "lowerarm_r",
    "hand_r",
    "thigh_l",
    "calf_l",
    "foot_l",
    "thigh_r",
    "calf_r",
    "foot_r",
];

/// A body's sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    L,
    R,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::L, Side::R];

    /// The bone of a limb on this side (`"upperarm"` -> `"upperarm_l"`), as one of [`BONES`].
    pub fn bone(self, limb: &str) -> &'static str {
        let name = format!("{limb}_{}", if self == Side::L { "l" } else { "r" });
        BONES.iter().copied().find(|b| *b == name).unwrap_or("pelvis")
    }

    /// Away from the body's middle: the body's right on the right side.
    fn outward(self, f: &BodyFrame) -> Vec3 {
        if self == Side::R { f.right } else { -f.right }
    }
}

/// Which way a body faces in its bind pose, from its bones: up from the pelvis to the neck, right from the left
/// shoulder to the right one (made square to up), front square to both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyFrame {
    pub right: Vec3,
    pub up: Vec3,
    pub front: Vec3,
}

/// The bind pose of [`BONES`]: each bone's place in the skin's model space.
#[derive(Debug, Clone, Default)]
pub struct Skeleton {
    pub bind: HashMap<&'static str, Affine3A>,
}

impl Skeleton {
    /// From the skin's joints: each joint's name (rig keys, `rain::rig_key`) and inverse bind matrix. Joints that are
    /// not in [`BONES`] are left out.
    pub fn from_inverse_binds<'a>(joints: impl IntoIterator<Item = (&'a str, Mat4)>) -> Skeleton {
        let mut bind = HashMap::new();
        for (name, ibm) in joints {
            if let Some(b) = BONES.iter().copied().find(|b| *b == name) {
                bind.insert(b, Affine3A::from_mat4(ibm.inverse()));
            }
        }
        Skeleton { bind }
    }

    pub fn at(&self, bone: &str) -> Option<Vec3> {
        self.bind.get(bone).map(|a| Vec3::from(a.translation))
    }

    /// Whether every bone is there.
    pub fn complete(&self) -> bool {
        BONES.iter().all(|b| self.bind.contains_key(b))
    }

    pub fn frame(&self) -> Option<BodyFrame> {
        let up = (self.at("neck_01")? - self.at("pelvis")?).try_normalize()?;
        let across = self.at("upperarm_r")? - self.at("upperarm_l")?;
        let right = (across - up * across.dot(up)).try_normalize()?;
        Some(BodyFrame { right, up, front: up.cross(right) })
    }

    /// From the bind pose into `bone`'s own space: where a plate built in the bind pose sits on that bone, so it
    /// moves with it exactly as the skin does.
    pub fn to_bone(&self, bone: &str) -> Option<Affine3A> {
        self.bind.get(bone).map(|a| a.inverse())
    }
}

// ---------------------------------------------------------------------------------------------- geometry

/// The plate's paint and the tier strip's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Paint {
    Shell,
    Accent,
}

/// Flat-shaded triangles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geo {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

impl Geo {
    /// A flat face through its corners in order (3 or 4; a quad that is not quite flat takes its diagonals' normal),
    /// wound to face `hint`'s side.
    fn face(&mut self, corners: &[Vec3], hint: Vec3) {
        let n = match corners {
            [a, b, c] => (*b - *a).cross(*c - *a),
            [a, b, c, d] => (*c - *a).cross(*d - *b),
            _ => return,
        };
        let Some(mut n) = n.try_normalize() else { return };
        let mut pts = corners.to_vec();
        if n.dot(hint) < 0.0 {
            n = -n;
            pts.reverse();
        }
        let base = self.positions.len() as u32;
        for p in &pts {
            self.positions.push(*p);
            self.normals.push(n);
        }
        for i in 1..pts.len() as u32 - 1 {
            self.indices.extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    /// Moved by `to` (a rigid move with at most a uniform scale).
    pub fn moved(&self, to: Affine3A) -> Geo {
        Geo {
            positions: self.positions.iter().map(|p| to.transform_point3(*p)).collect(),
            normals: self.normals.iter().map(|n| to.transform_vector3(*n).normalize_or_zero()).collect(),
            indices: self.indices.clone(),
        }
    }

    pub fn mesh(&self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                self.positions.iter().map(|p| p.to_array()).collect::<Vec<_>>(),
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                self.normals.iter().map(|n| n.to_array()).collect::<Vec<_>>(),
            )
            .with_inserted_indices(Indices::U32(self.indices.clone()))
    }
}

/// A slab bent round an axis: the points `origin + axis * y + p * rp * cos(a) + q * rq * sin(a)` for `y` in `y0..y1`
/// and `a` in `a0..a1` (the inner face; the outer is `thick` further out). The radii go from `r0` at `y0` to `r1` at
/// `y1` (a flare). `p`, `q` and `axis` are square to each other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub origin: Vec3,
    pub axis: Vec3,
    pub p: Vec3,
    pub q: Vec3,
    pub r0: Vec2,
    pub r1: Vec2,
    pub y0: f32,
    pub y1: f32,
    pub a0: f32,
    pub a1: f32,
    pub thick: f32,
}

impl Arc {
    /// Round `axis` through `origin`, facing `face` (made square to the axis), radii `r` all along.
    pub fn round(origin: Vec3, axis: Vec3, face: Vec3, r: Vec2, y: (f32, f32), half_angle: f32, thick: f32) -> Arc {
        let axis = axis.normalize();
        let p = (face - axis * face.dot(axis)).normalize();
        Arc {
            origin,
            axis,
            p,
            q: axis.cross(p),
            r0: r,
            r1: r,
            y0: y.0,
            y1: y.1,
            a0: -half_angle,
            a1: half_angle,
            thick,
        }
    }

    fn radii(&self, y: f32) -> Vec2 {
        let t = if (self.y1 - self.y0).abs() < 1e-6 { 0.0 } else { (y - self.y0) / (self.y1 - self.y0) };
        self.r0.lerp(self.r1, t)
    }

    /// The point at height `y`, angle `a`, `lift` out from the inner face.
    pub fn at(&self, y: f32, a: f32, lift: f32) -> Vec3 {
        let r = self.radii(y) + Vec2::splat(lift);
        self.origin + self.axis * y + self.p * r.x * a.cos() + self.q * r.y * a.sin()
    }

    /// Out of the slab at angle `a`.
    fn outward(&self, y: f32, a: f32) -> Vec3 {
        let r = self.radii(y).max(Vec2::splat(1e-4));
        (self.p * a.cos() / r.x + self.q * a.sin() / r.y).normalize_or_zero()
    }

    /// A strip on its outer face: heights `y0..y1`, angles `a0..a1`, `thick` proud of it.
    pub fn strip(&self, y: (f32, f32), a: (f32, f32), thick: f32) -> Arc {
        let r0 = self.radii(y.0) + Vec2::splat(self.thick + 0.0015);
        let r1 = self.radii(y.1) + Vec2::splat(self.thick + 0.0015);
        Arc { r0, r1, y0: y.0, y1: y.1, a0: a.0, a1: a.1, thick, ..*self }
    }

    pub fn span(&self) -> f32 {
        self.a1 - self.a0
    }
}

/// A cap: an ellipsoid's top half over a base ellipse (`rx` along `right`, `rf` along `front`), `h` high.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dome {
    pub base: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub front: Vec3,
    pub rx: f32,
    pub rf: f32,
    pub h: f32,
}

/// Plates collected per bone and paint, in the bind pose.
#[derive(Debug, Clone, Default)]
pub struct Plates {
    pub parts: BTreeMap<(&'static str, Paint), Geo>,
}

/// Segments round an arc: one per 15 degrees, at least 3.
fn segments(span: f32) -> u32 {
    ((span / 15f32.to_radians()).ceil() as u32).max(3)
}

impl Plates {
    fn geo(&mut self, bone: &'static str, paint: Paint) -> &mut Geo {
        self.parts.entry((bone, paint)).or_default()
    }

    /// A closed bent slab.
    pub fn arc(&mut self, bone: &'static str, paint: Paint, a: &Arc) {
        if a.span() <= 1e-4 || (a.y1 - a.y0).abs() < 1e-4 {
            return;
        }
        let n = segments(a.span());
        let g = self.geo(bone, paint);
        let ang = |i: u32| a.a0 + a.span() * i as f32 / n as f32;
        let up = if a.y1 > a.y0 { a.axis } else { -a.axis };
        for i in 0..n {
            let (s, e) = (ang(i), ang(i + 1));
            let mid = (s + e) * 0.5;
            let out = a.outward((a.y0 + a.y1) * 0.5, mid);
            // outer and inner faces
            g.face(
                &[a.at(a.y0, s, a.thick), a.at(a.y0, e, a.thick), a.at(a.y1, e, a.thick), a.at(a.y1, s, a.thick)],
                out,
            );
            g.face(&[a.at(a.y0, s, 0.0), a.at(a.y0, e, 0.0), a.at(a.y1, e, 0.0), a.at(a.y1, s, 0.0)], -out);
            // the two ends
            g.face(&[a.at(a.y0, s, 0.0), a.at(a.y0, e, 0.0), a.at(a.y0, e, a.thick), a.at(a.y0, s, a.thick)], -up);
            g.face(&[a.at(a.y1, s, 0.0), a.at(a.y1, e, 0.0), a.at(a.y1, e, a.thick), a.at(a.y1, s, a.thick)], up);
        }
        // the two edges along the axis
        for (edge, sign) in [(a.a0, -1.0), (a.a1, 1.0)] {
            let tangent = -a.p * edge.sin() + a.q * edge.cos();
            g.face(
                &[a.at(a.y0, edge, 0.0), a.at(a.y0, edge, a.thick), a.at(a.y1, edge, a.thick), a.at(a.y1, edge, 0.0)],
                tangent * sign,
            );
        }
    }

    /// A closed cap.
    pub fn dome(&mut self, bone: &'static str, paint: Paint, d: &Dome) {
        const AROUND: u32 = 12;
        const RINGS: u32 = 3;
        let g = self.geo(bone, paint);
        let pt = |i: u32, k: u32| {
            let t = std::f32::consts::TAU * i as f32 / AROUND as f32;
            let e = FRAC_PI_2 * k as f32 / RINGS as f32;
            d.base + d.right * d.rx * e.cos() * t.cos() + d.front * d.rf * e.cos() * t.sin() + d.up * d.h * e.sin()
        };
        let centre = d.base + d.up * d.h * 0.4;
        for k in 0..RINGS {
            for i in 0..AROUND {
                let j = (i + 1) % AROUND;
                let quad = if k + 1 == RINGS {
                    vec![pt(i, k), pt(j, k), pt(0, RINGS)]
                } else {
                    vec![pt(i, k), pt(j, k), pt(j, k + 1), pt(i, k + 1)]
                };
                let mid = quad.iter().copied().sum::<Vec3>() / quad.len() as f32;
                g.face(&quad, mid - centre);
            }
        }
        // the base, under the cap
        for i in 0..AROUND {
            g.face(&[d.base, pt((i + 1) % AROUND, 0), pt(i, 0)], -d.up);
        }
    }

    pub fn triangles(&self) -> usize {
        self.parts.values().map(Geo::triangles).sum()
    }

    /// The bounding box of every plate (None when empty).
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.parts.values().flat_map(|g| g.positions.iter().copied());
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }
}

// ---------------------------------------------------------------------------------------------- the plates

/// What a build needs: the body, its measure and the look.
pub struct Build<'a> {
    pub skel: &'a Skeleton,
    pub frame: BodyFrame,
    pub fit: &'a Fit,
    pub gap: f32,
}

fn deg(d: f32) -> f32 {
    d.to_radians()
}

impl Build<'_> {
    fn nudge(&self, zone: Zone) -> Vec3 {
        let (r, u, f) = self.fit.nudge.of(zone);
        self.frame.right * r + self.frame.up * u + self.frame.front * f
    }

    fn at(&self, bone: &str, zone: Zone) -> Vec3 {
        self.skel.at(bone).unwrap_or_default() + self.nudge(zone)
    }

    /// A limb bone's axis (to the next bone down the limb) and length.
    fn limb(&self, bone: &str, child: &str) -> (Vec3, f32) {
        let d = self.skel.at(child).unwrap_or_default() - self.skel.at(bone).unwrap_or_default();
        (d.normalize_or(-self.frame.up), d.length())
    }

    fn side_fit(&self, side: Side) -> &SideFit {
        if side == Side::L { &self.fit.l } else { &self.fit.r }
    }

    /// The plates of `pieces` (all of one part) at the tier `look`, in the bind pose.
    pub fn plates(&self, pieces: &[Piece], look: &TierLook) -> Plates {
        let mut out = Plates::default();
        for piece in pieces {
            match piece.zone() {
                Zone::Head => self.head(&mut out, *piece, pieces, look),
                Zone::Torso => self.torso(&mut out, *piece, look),
                Zone::Arms | Zone::Legs => {
                    for side in Side::BOTH {
                        self.limb_piece(&mut out, *piece, side, look);
                    }
                }
            }
        }
        out
    }

    fn head(&self, out: &mut Plates, piece: Piece, all: &[Piece], look: &TierLook) {
        let (f, h, g) = (self.frame, self.fit.head, self.gap);
        let (s, t) = (look.size, look.thick);
        let centre = self.at("head", Zone::Head) + f.front * (h.front - h.back) * 0.5;
        let depth = (h.front + h.back) * 0.5;
        // the crown's base, inside the head; the cap rises clear of the top, so even a flat head shows it
        let base_y = h.top - (0.07 + 0.05 * s);
        let rx = h.half_w * 1.05 + g;
        let rf = depth * 1.05 + g;
        let dome_h = (h.top - base_y) * 1.3 + g + t;
        let base = centre + f.up * base_y;
        // the meridian over the crown (right to left across it): the crest and the strip follow it
        let meridian = |r: Vec2, half: f32, thick: f32| Arc {
            origin: base,
            axis: f.right,
            p: f.up,
            q: f.front,
            r0: r,
            r1: r,
            y0: -half,
            y1: half,
            a0: deg(-70.0),
            a1: deg(70.0),
            thick,
        };
        match piece {
            Piece::Crown => {
                out.dome(
                    "head",
                    Paint::Shell,
                    &Dome { base, right: f.right, up: f.up, front: f.front, rx, rf, h: dome_h },
                );
                // the tier strip, fore and aft over the top (on the crest when there is one)
                let lift = if all.contains(&Piece::Crest) { 0.03 * s } else { 0.0 };
                let r = Vec2::new(dome_h + 0.0015 + lift, rf + 0.0015 + lift);
                out.arc("head", Paint::Accent, &meridian(r, look.accent * 0.5, 0.004));
            }
            Piece::Crest => {
                out.arc(
                    "head",
                    Paint::Shell,
                    &meridian(Vec2::new(dome_h - 0.004, rf - 0.004), 0.012, 0.03 * s + 0.004),
                );
            }
            Piece::Nape => {
                let y = (base_y - 0.10 * s, base_y + 0.02);
                let a =
                    Arc::round(centre, f.up, -f.front, Vec2::new(depth + g, h.half_w + g), y, deg(55.0 + 25.0 * s), t);
                out.arc("head", Paint::Shell, &a);
                out.arc("head", Paint::Accent, &a.strip((y.0, y.0 + look.accent), (a.a0 * 0.8, a.a1 * 0.8), 0.004));
            }
            Piece::Ears => {
                let y = (base_y - 0.09 * s, base_y + 0.01);
                for side in [f.right, -f.right] {
                    let a =
                        Arc::round(centre, f.up, side, Vec2::new(h.half_w + g, depth + g), y, deg(22.0 + 10.0 * s), t);
                    out.arc("head", Paint::Shell, &a);
                    let w = look.accent * 0.5 / (h.half_w + g);
                    out.arc("head", Paint::Accent, &a.strip((y.0 + 0.01, y.1 - 0.01), (-w, w), 0.004));
                }
            }
            _ => {}
        }
    }

    fn torso(&self, out: &mut Plates, piece: Piece, look: &TierLook) {
        let (f, b, g) = (self.frame, self.fit.torso, self.gap);
        let (s, t) = (look.size, look.thick);
        let spine = self.at("spine_03", Zone::Torso);
        let y1 = b.top * 0.85;
        let y0 = y1 - (b.top + b.bottom) * (0.2 + 0.4 * s);
        // the chest and back plates: shallow curves round an axis well inside the body
        let curve = (b.half_w * 1.6).max(0.22);
        let half = ((b.half_w * (0.55 + 0.45 * s)) / curve).min(0.95).asin();
        let plate = |dir: Vec3, reach: f32| {
            let origin = spine + dir * (reach + g - curve);
            Arc::round(origin, f.up, dir, Vec2::splat(curve), (y0, y1), half, t)
        };
        let mid = spine + f.front * (b.front - b.back) * 0.5;
        match piece {
            Piece::Chest | Piece::Back => {
                let a = if piece == Piece::Chest { plate(f.front, b.front) } else { plate(-f.front, b.back) };
                out.arc("spine_03", Paint::Shell, &a);
                let top = y1 - 0.035;
                out.arc(
                    "spine_03",
                    Paint::Accent,
                    &a.strip((top - look.accent, top), (a.a0 * 0.75, a.a1 * 0.75), 0.004),
                );
            }
            Piece::Flanks => {
                for side in [f.right, -f.right] {
                    let r = Vec2::new(b.half_w + g, (b.front + b.back) * 0.5 + g);
                    let a = Arc::round(mid, f.up, side, r, (y0 + 0.03, y1 - 0.06), deg(25.0 + 10.0 * s), t);
                    out.arc("spine_03", Paint::Shell, &a);
                    let w = look.accent * 0.5 / r.x;
                    out.arc("spine_03", Paint::Accent, &a.strip((a.y0 + 0.02, a.y1 - 0.02), (-w, w), 0.004));
                }
            }
            Piece::Collar => {
                let r = Vec2::new(b.front * 0.85 + g + t, b.half_w * 0.75 + g);
                let a = Arc::round(spine, f.up, f.front, r, (y1, y1 + 0.045 * s + 0.01), deg(105.0), t * 1.2);
                out.arc("spine_03", Paint::Shell, &a);
                out.arc(
                    "spine_03",
                    Paint::Accent,
                    &a.strip((a.y1 - look.accent * 0.7, a.y1), (a.a0 * 0.6, a.a1 * 0.6), 0.004),
                );
            }
            _ => {}
        }
    }

    fn limb_piece(&self, out: &mut Plates, piece: Piece, side: Side, look: &TierLook) {
        let (f, g) = (self.frame, self.gap);
        let (s, t) = (look.size, look.thick);
        let fit = *self.side_fit(side);
        // a strip along a plate, down its middle
        let along = |out: &mut Plates, bone: &'static str, a: &Arc, r: f32| {
            let w = look.accent * 0.5 / r.max(0.01);
            let inset = (a.y1 - a.y0) * 0.08;
            out.arc(bone, Paint::Accent, &a.strip((a.y0 + inset, a.y1 - inset), (-w, w), 0.004));
        };
        match piece {
            // ARMS: their outside is up in the T-pose (the back of the forearm, palms down)
            Piece::Forearm => {
                let (bone, child) = (side.bone("lowerarm"), side.bone("hand"));
                let (axis, len) = self.limb(bone, child);
                let r = Vec2::new(fit.lowerarm.out + g, fit.lowerarm.side + g);
                let y1 = 0.92 * len;
                let mut a = Arc::round(
                    self.at(bone, Zone::Arms),
                    axis,
                    f.up,
                    r,
                    (y1 - len * (0.35 + 0.35 * s), y1),
                    deg(50.0 + 35.0 * s),
                    t,
                );
                // narrower at the far end, but never into the limb
                a.r1 = r - Vec2::splat(g * 0.4);
                out.arc(bone, Paint::Shell, &a);
                along(out, bone, &a, r.x + t);
            }
            Piece::Pauldron => {
                let (bone, child) = (side.bone("upperarm"), side.bone("lowerarm"));
                let (axis, len) = self.limb(bone, child);
                let r1 = Vec2::new(fit.upperarm.out + g, fit.upperarm.side + g);
                let r0 = r1 * 1.25 + Vec2::splat(0.01 + 0.01 * s);
                let mut a = Arc::round(
                    self.at(bone, Zone::Arms),
                    axis,
                    f.up,
                    r1,
                    (-0.03 - 0.02 * s, len * (0.25 + 0.2 * s)),
                    deg(70.0 + 30.0 * s),
                    t,
                );
                a.r0 = r0;
                out.arc(bone, Paint::Shell, &a);
                out.arc(bone, Paint::Accent, &a.strip((a.y1 - look.accent, a.y1), (a.a0 * 0.85, a.a1 * 0.85), 0.004));
            }
            Piece::Bicep => {
                let (bone, child) = (side.bone("upperarm"), side.bone("lowerarm"));
                let (axis, len) = self.limb(bone, child);
                let r = Vec2::new(fit.upperarm.out + g, fit.upperarm.side + g);
                let a = Arc::round(
                    self.at(bone, Zone::Arms),
                    axis,
                    f.up,
                    r,
                    (len * 0.47, len * 0.88),
                    deg(40.0 + 15.0 * s),
                    t,
                );
                out.arc(bone, Paint::Shell, &a);
                along(out, bone, &a, r.x + t);
            }
            Piece::Couter => {
                // the elbow points back in the T-pose
                let (bone, child) = (side.bone("lowerarm"), side.bone("hand"));
                let (axis, _) = self.limb(bone, child);
                let r = Vec2::splat(fit.lowerarm.out.max(fit.lowerarm.side) + g + 0.008);
                let a = Arc::round(
                    self.at(bone, Zone::Arms),
                    axis,
                    -f.front,
                    r,
                    (-0.045 * s, 0.04 * s + 0.01),
                    deg(50.0),
                    t,
                );
                out.arc(bone, Paint::Shell, &a);
            }
            // LEGS: their front
            Piece::Shin => {
                let (bone, child) = (side.bone("calf"), side.bone("foot"));
                let (axis, len) = self.limb(bone, child);
                let r = Vec2::new(fit.calf.out + g, fit.calf.side + g);
                let y1 = 0.88 * len;
                let mut a = Arc::round(
                    self.at(bone, Zone::Legs),
                    axis,
                    f.front,
                    r,
                    (y1 - len * (0.35 + 0.4 * s), y1),
                    deg(45.0 + 30.0 * s),
                    t,
                );
                // narrower at the far end, but never into the limb
                a.r1 = r - Vec2::splat(g * 0.4);
                out.arc(bone, Paint::Shell, &a);
                along(out, bone, &a, r.x + t);
            }
            Piece::Thigh => {
                let (bone, child) = (side.bone("thigh"), side.bone("calf"));
                let (axis, len) = self.limb(bone, child);
                let r = Vec2::new(fit.thigh.out + g, fit.thigh.side + g);
                let y1 = 0.85 * len;
                let a = Arc::round(
                    self.at(bone, Zone::Legs),
                    axis,
                    f.front,
                    r,
                    (y1 - len * (0.3 + 0.35 * s), y1),
                    deg(40.0 + 30.0 * s),
                    t,
                );
                out.arc(bone, Paint::Shell, &a);
                along(out, bone, &a, r.x + t);
            }
            Piece::Knee => {
                let (bone, child) = (side.bone("calf"), side.bone("foot"));
                let (axis, _) = self.limb(bone, child);
                let r = Vec2::new(
                    fit.calf.out.max(fit.thigh.out * 0.7) + g + 0.008,
                    fit.calf.side.max(fit.thigh.side * 0.8) + g + 0.008,
                );
                let a = Arc::round(self.at(bone, Zone::Legs), axis, f.front, r, (-0.05 * s, 0.05 * s), deg(50.0), t);
                out.arc(bone, Paint::Shell, &a);
            }
            Piece::Tasset => {
                let (bone, child) = (side.bone("thigh"), side.bone("calf"));
                let (axis, len) = self.limb(bone, child);
                // across the outside the thigh is `side` wide, front to back about `out`
                let r = Vec2::new(fit.thigh.side + g + t, fit.thigh.out + g);
                let a = Arc::round(
                    self.at(bone, Zone::Legs),
                    axis,
                    side.outward(&f),
                    r,
                    (len * 0.02, len * (0.3 + 0.2 * s)),
                    deg(30.0 + 15.0 * s),
                    t,
                );
                out.arc(bone, Paint::Shell, &a);
                along(out, bone, &a, r.x + t);
            }
            _ => {}
        }
    }
}

/// Every bone each part's plates may ride.
pub fn zone_bones(zone: Zone) -> &'static [&'static str] {
    match zone {
        Zone::Head => &["head"],
        Zone::Torso => &["spine_03"],
        Zone::Arms => &["upperarm_l", "lowerarm_l", "upperarm_r", "lowerarm_r"],
        Zone::Legs => &["thigh_l", "calf_l", "thigh_r", "calf_r"],
    }
}
