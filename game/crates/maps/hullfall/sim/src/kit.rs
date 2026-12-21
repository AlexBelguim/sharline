//! What each of HULLFALL's solids is ([`Role`]: the art draws each role in exactly its solid) and a small builder for
//! them ([`Kit`]): boxes, ramps and stair slabs, walls with openings and floors with holes, all in a local [`Frame`].

use super::geom::{Frame, Rise, Shape, Solid};
use crate::movement::collision::{BrushKind, Look, Phys};
use glam::Vec3;

/// What a solid is, for the art and for bullets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    // the wreck
    /// Outer hull plating: side walls, end walls, roofs.
    Hull,
    /// A deck or a tank top.
    Deck,
    /// Hull frames and ribs across the open spine.
    Rib,
    /// Steel catwalks and landings.
    Catwalk,
    /// Steel stairs.
    Stair,
    /// Machinery blocks, engine casings, pipe banks.
    Machinery,
    /// An inner bulkhead.
    Bulkhead,
    /// A bulkhead's door leaf (shut when jammed).
    Door,
    /// An engine bell's plating.
    Bell,
    /// The shaped hull's skin and the thrown pieces (`skin.rs`): the art for it is the Blender-made mesh, so the
    /// solid itself is not drawn.
    Skin,
    /// The snapped keel spar.
    Spar,
    /// A cargo pod lying loose (cover).
    Pod,
    /// A torn hull plate standing in the ground (cover).
    Plate,
    /// The crew pad (E4) on the Bow's crew deck.
    Pad,
    /// Window frames' sills and mullions.
    Mullion,
    // the Listener's crater
    /// The Listener's spindle and fins.
    Listener,
    /// The crater's glass ridges.
    Glass,
    // the gorge and the recovery crew's kit
    Rock,
    /// Scaffold decks and stairs (the recovery crew's).
    Scaffold,
    /// Lattice towers: the derrick, masts.
    Lattice,
    /// Bridge decks.
    BridgeDeck,
    /// Bridge and stair rails.
    Rail,
    // places
    /// Timber walls (cabins, the ranger post).
    Timber,
    /// Site cabins (steel boxes).
    SiteCabin,
    /// Floors of buildings.
    Floor,
    /// Roofs of buildings.
    Roof,
    /// Concrete pads, plinths and blocks.
    Concrete,
    /// Stacked logs.
    Logs,
    /// The supply dish and beam masts' heads.
    Dish,
    /// Fences.
    Fence,
    /// A vehicle or machine body.
    Vehicle,
    // nature
    /// A pine's trunk.
    Trunk,
    /// A burnt pine's trunk (no crown).
    BurntTrunk,
    /// Low scrub and bushes (cover in the open).
    Scrub,
    // invisible
    Clip,
}

impl Role {
    pub fn look(self) -> Look {
        match self {
            Role::Hull | Role::Skin | Role::Bell | Role::Rib | Role::Spar | Role::Plate | Role::Machinery => {
                Look::Metal
            }
            Role::Deck | Role::Catwalk | Role::Stair | Role::Scaffold | Role::Pad => Look::Floor,
            Role::Bulkhead | Role::Door | Role::Mullion => Look::Wall,
            Role::Pod => Look::ContainerOrange,
            Role::Listener => Look::Accent,
            Role::Glass => Look::Ice,
            Role::Rock => Look::Rock,
            Role::Lattice | Role::Dish | Role::Rail | Role::Fence => Look::Fence,
            Role::BridgeDeck | Role::Floor => Look::Floor,
            Role::Timber | Role::SiteCabin => Look::Wall,
            Role::Roof => Look::Roof,
            Role::Concrete => Look::Concrete,
            Role::Logs | Role::Trunk | Role::BurntTrunk | Role::Scrub => Look::Prop,
            Role::Vehicle => Look::Vehicle,
            Role::Clip => Look::Invisible,
        }
    }

    pub fn kind(self) -> BrushKind {
        match self {
            Role::Clip => BrushKind::PlayerClip,
            _ => BrushKind::Solid,
        }
    }

    pub fn phys(self) -> Option<Phys> {
        Some(match self {
            Role::Hull
            | Role::Skin
            | Role::Bell
            | Role::Rib
            | Role::Spar
            | Role::Machinery
            | Role::Deck
            | Role::Plate => Phys::MetalHeavy,
            Role::Catwalk | Role::Stair | Role::Scaffold | Role::Bulkhead | Role::Door | Role::Pad | Role::Pod => {
                Phys::SheetMetal
            }
            Role::Mullion | Role::Lattice | Role::Dish | Role::Rail | Role::Fence | Role::SiteCabin | Role::Vehicle => {
                Phys::SheetMetal
            }
            Role::Rock | Role::Listener | Role::Glass => Phys::Concrete,
            Role::BridgeDeck | Role::Timber | Role::Logs | Role::Trunk | Role::BurntTrunk => Phys::WoodThick,
            Role::Floor | Role::Roof | Role::Scrub => Phys::WoodThin,
            Role::Concrete => Phys::Concrete,
            Role::Clip => return None,
        })
    }
}

/// HULLFALL's solids.
pub type Piece = Solid<Role>;

/// An opening cut in a wall: along the wall `a0..a1`, height `z0..z1` (local).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    pub a0: f32,
    pub a1: f32,
    pub z0: f32,
    pub z1: f32,
}

pub const fn hole(a0: f32, a1: f32, z0: f32, z1: f32) -> Hole {
    Hole { a0, a1, z0, z1 }
}

/// Collects solids in one frame.
pub struct Kit<'a> {
    pub out: &'a mut Vec<Piece>,
    pub frame: Frame,
}

impl<'a> Kit<'a> {
    pub fn new(out: &'a mut Vec<Piece>, frame: Frame) -> Self {
        Self { out, frame }
    }

    pub fn shape(&mut self, shape: Shape, role: Role) {
        let (lo, hi) = shape.bounds();
        if (hi - lo).min_element() < 1e-3 {
            return;
        }
        self.out.push(Solid {
            role,
            look: role.look(),
            kind: role.kind(),
            phys: role.phys(),
            frame: self.frame,
            shape,
        });
    }

    /// The box `lo..hi`.
    pub fn cuboid(&mut self, lo: Vec3, hi: Vec3, role: Role) {
        self.shape(Shape::cuboid(lo, hi), role);
    }

    /// A box by its ranges.
    pub fn bx(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), role: Role) {
        self.cuboid(Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1), role);
    }

    /// A stair or ramp slab in the box `x, y`, its top rising from `z0` to `z1` toward `rise`.
    pub fn slab(&mut self, x: (f32, f32), y: (f32, f32), z0: f32, z1: f32, rise: Rise, thick: f32, role: Role) {
        let lo = Vec3::new(x.0, y.0, z0 - thick);
        let hi = Vec3::new(x.1, y.1, z1);
        self.shape(Shape::Slab { lo, hi, rise, thick }, role);
    }

    /// A solid ramp (a wedge) rising from `z0` (its bottom too) to `z1` toward `rise`.
    pub fn wedge(&mut self, x: (f32, f32), y: (f32, f32), z0: f32, z1: f32, rise: Rise, role: Role) {
        self.shape(Shape::Wedge { lo: Vec3::new(x.0, y.0, z0), hi: Vec3::new(x.1, y.1, z1), rise }, role);
    }

    /// A wall along local x (`along` its extent, `across` its thickness in y), `z` high, with openings.
    pub fn wall_x(&mut self, along: (f32, f32), across: (f32, f32), z: (f32, f32), holes: &[Hole], role: Role) {
        for (a, zz) in wall_pieces(along, z, holes) {
            self.bx(a, across, zz, role);
        }
    }

    /// A wall along local y (`along` its extent in y, `across` its thickness in x).
    pub fn wall_y(&mut self, along: (f32, f32), across: (f32, f32), z: (f32, f32), holes: &[Hole], role: Role) {
        for (a, zz) in wall_pieces(along, z, holes) {
            self.bx(across, a, zz, role);
        }
    }

    /// A floor slab over `x, y` (`z` its thickness) with rectangular holes (`(x0, x1, y0, y1)`).
    pub fn floor(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), holes: &[(f32, f32, f32, f32)], role: Role) {
        for (xx, yy) in floor_pieces(x, y, holes) {
            self.bx(xx, yy, z, role);
        }
    }

    /// A switchback stair tower centred on the local origin, from `z0` up to a platform at `z1`: flights 8 m long
    /// and 2 m wide on alternate sides (y -3..-1, then 1..3), turning on landings at x = ±4..±6; the platform covers
    /// the 12 x 6 m top but for the last flight. Returns the platform's top.
    pub fn stair_tower(&mut self, z0: f32, z1: f32, role: Role) -> f32 {
        let n = ((z1 - z0) / 5.0).ceil().max(1.0) as usize;
        let rise = (z1 - z0) / n as f32;
        for k in 0..n {
            let (a, b) = (z0 + rise * k as f32, z0 + rise * (k + 1) as f32);
            let y = if k % 2 == 0 { (-3.0, -1.0) } else { (1.0, 3.0) };
            let up = if k % 2 == 0 { Rise::PosX } else { Rise::NegX };
            self.slab((-4.0, 4.0), y, a, b, up, 0.35, role);
            if k + 1 < n {
                // the landing at its top end
                let x = if k % 2 == 0 { (4.0, 6.0) } else { (-6.0, -4.0) };
                self.bx(x, (-3.0, 3.0), (b - 0.3, b), role);
            }
        }
        let last = if (n - 1) % 2 == 0 { (-4.0, 4.0, -3.0, -1.0) } else { (-4.0, 4.0, 1.0, 3.0) };
        self.floor((-6.0, 6.0), (-3.0, 3.0), (z1 - 0.3, z1), &[last], role);
        z1
    }
}

/// The pieces of a wall `along` x `z` with openings: full-height columns between the openings, and the parts above
/// and below each.
pub fn wall_pieces(along: (f32, f32), z: (f32, f32), holes: &[Hole]) -> Vec<((f32, f32), (f32, f32))> {
    let mut cuts: Vec<f32> = vec![along.0, along.1];
    for h in holes {
        cuts.push(h.a0.clamp(along.0, along.1));
        cuts.push(h.a1.clamp(along.0, along.1));
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let mut out = Vec::new();
    for w in cuts.windows(2) {
        let (a0, a1) = (w[0], w[1]);
        let mid = (a0 + a1) * 0.5;
        // the z ranges of the openings over this column, merged
        let mut gaps: Vec<(f32, f32)> =
            holes.iter().filter(|h| h.a0 < mid && h.a1 > mid).map(|h| (h.z0.max(z.0), h.z1.min(z.1))).collect();
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut zc = z.0;
        for (g0, g1) in gaps {
            if g0 > zc {
                out.push(((a0, a1), (zc, g0)));
            }
            zc = zc.max(g1);
        }
        if zc < z.1 {
            out.push(((a0, a1), (zc, z.1)));
        }
    }
    out
}

/// The pieces of a floor with holes: strips across x between the holes' edges, each cut along y.
pub fn floor_pieces(x: (f32, f32), y: (f32, f32), holes: &[(f32, f32, f32, f32)]) -> Vec<((f32, f32), (f32, f32))> {
    let mut cuts: Vec<f32> = vec![x.0, x.1];
    for h in holes {
        cuts.push(h.0.clamp(x.0, x.1));
        cuts.push(h.1.clamp(x.0, x.1));
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let mut out = Vec::new();
    for w in cuts.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let mid = (x0 + x1) * 0.5;
        let mut gaps: Vec<(f32, f32)> =
            holes.iter().filter(|h| h.0 < mid && h.1 > mid).map(|h| (h.2.max(y.0), h.3.min(y.1))).collect();
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut yc = y.0;
        for (g0, g1) in gaps {
            if g0 > yc {
                out.push(((x0, x1), (yc, g0)));
            }
            yc = yc.max(g1);
        }
        if yc < y.1 {
            out.push(((x0, x1), (yc, y.1)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_and_floors_leave_their_openings() {
        let p = wall_pieces((0.0, 10.0), (0.0, 5.0), &[hole(2.0, 4.0, 0.0, 3.0), hole(6.0, 8.0, 1.0, 2.0)]);
        let area: f32 = p.iter().map(|(a, z)| (a.1 - a.0) * (z.1 - z.0)).sum();
        assert!((area - (50.0 - 6.0 - 2.0)).abs() < 1e-4, "{area}");
        let f = floor_pieces((0.0, 10.0), (0.0, 10.0), &[(2.0, 4.0, 2.0, 4.0)]);
        let area: f32 = f.iter().map(|(a, b)| (a.1 - a.0) * (b.1 - b.0)).sum();
        assert!((area - 96.0).abs() < 1e-4, "{area}");
    }
}
