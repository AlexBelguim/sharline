//! OPALINE's ship, drawn from its collision: every tagged brush modelled in exactly its box (what you see is what you
//! stand on). The decks' mass (walls, hull plating, slabs) is painted face by face: a face that looks into a room
//! takes that room's wall, floor or ceiling paint, a face that looks out takes the hull's or the superstructure's,
//! and a face buried in another solid is not drawn at all.

use crate::harbour::Paint;
use crate::harbour::kit::bollard;
use crate::harbour::mesh::{ArtMesh, design_box};
use bevy::math::Vec3;
use std::collections::HashMap;
use vetf_sim::build_mode::{BlockoutPiece, BlockoutShape};
use vetf_sim::maps::new_maps::opaline::layout::{
    ArtOpening, OpalineArt, OpeningKind, PAD_C, PAD_R, Piece, Role, Room, Z_L3, Z_L9, Zone,
};
use vetf_sim::movement::collision::Look;

/// The paints of a room: walls, floor, ceiling.
pub fn zone_paints(z: Zone) -> (Paint, Paint, Paint) {
    use Paint::*;
    match z {
        Zone::Crew => (Plinth, Deck, Concrete),
        Zone::Engine => (Steel, Deck, Steel),
        Zone::Ecr => (RollerDoor, Deck, CabWhite),
        Zone::Office => (HouseCream, Wood, CabWhite),
        Zone::Stores => (Plinth, Deck, Concrete),
        Zone::Citadel => (Olive, Deck, Concrete),
        Zone::TrapRoom => (Steel, Deck, Steel),
        Zone::Lobby => (Render, Apron, CabWhite),
        Zone::Medical => (Ice, Wrap, CabWhite),
        Zone::Gallery => (Concrete, Wood, CabWhite),
        Zone::Theatre => (HullRed, RoofTerracotta, HullBlue),
        Zone::Backstage => (Plinth, Wood, Steel),
        Zone::Dining => (HouseCream, Wood, CabWhite),
        Zone::Arcade => (RoofTeal, StsBlue, CabWhite),
        Zone::Casino => (Mahogany, HullRed, Brass),
        Zone::CardRoom => (Mahogany, Leaf, CabWhite),
        Zone::Corridor => (Render, StsBlue, CabWhite),
        Zone::Cabin => (Render, Bark, CabWhite),
        Zone::Suite => (HouseCream, Wood, CabWhite),
        Zone::Bridge => (CabWhite, Roof, CabWhite),
        Zone::Officers => (HouseCream, Wood, CabWhite),
        Zone::Stair => (Render, Plinth, CabWhite),
        Zone::Funnel => (Roof, Deck, Roof),
        Zone::Lido => (Render, Shoal, CabWhite),
    }
}

/// The paint of a face that looks out of the ship (no room in front of it).
fn outside_paint(centre: Vec3, normal: Vec3) -> Paint {
    if normal.z > 0.5 {
        // open decks: teak above the promenade, steel plating below
        return if centre.z >= Z_L3 - 0.5 { Paint::Wood } else { Paint::Deck };
    }
    if centre.z < -0.4 {
        Paint::HullRed
    } else if centre.z < Z_L3 - 0.3 {
        Paint::HullBlue
    } else {
        Paint::ShipWhite
    }
}

/// Where the rooms are, and which design-frame points are inside a solid piece (a face there is buried).
pub struct Lookup {
    rooms: Vec<(Zone, Vec3, Vec3)>,
    grid: HashMap<(i32, i32, i32), Vec<(Vec3, Vec3)>>,
    /// The fill pieces as `opaline.ron` writes them (what each is and its paint).
    fill: Vec<BlockoutPiece>,
}

const CELL: f32 = 8.0;

impl Lookup {
    pub fn new(art: &OpalineArt) -> Self {
        let rooms = art
            .rooms
            .iter()
            .map(|r: &Room| {
                let (a, b) = design_box(r.min, r.max);
                (r.zone, a, b)
            })
            .collect();
        let mut grid: HashMap<(i32, i32, i32), Vec<(Vec3, Vec3)>> = HashMap::new();
        for p in &art.pieces {
            // only plain boxes that hide what is inside them (not glass, ramps, rails or props)
            if p.ramp.is_some() || p.look == Look::Glass || !buries(p.role) {
                continue;
            }
            let (a, b) = design_box(p.min, p.max);
            let (c0, c1) = ((a / CELL).floor().as_ivec3(), (b / CELL).floor().as_ivec3());
            for x in c0.x..=c1.x {
                for y in c0.y..=c1.y {
                    for z in c0.z..=c1.z {
                        grid.entry((x, y, z)).or_default().push((a, b));
                    }
                }
            }
        }
        Self { rooms, grid, fill: art.fill.clone() }
    }

    /// The room a point is in (the smallest that holds it).
    pub fn zone(&self, p: Vec3) -> Option<Zone> {
        self.rooms
            .iter()
            .filter(|(_, a, b)| p.cmpgt(*a).all() && p.cmplt(*b).all())
            .min_by(|x, y| ((x.2 - x.1).element_product()).total_cmp(&(y.2 - y.1).element_product()))
            .map(|r| r.0)
    }

    /// Where the rooms and the solid boxes that touch the face box `a..b` (flat on its axis) end along axis `k`,
    /// inside it: a face is cut there too, so no piece of it is half in a room and half buried.
    pub fn edges(&self, a: Vec3, b: Vec3, k: usize, out: &mut Vec<f32>) {
        let eps = 0.06;
        let (lo, hi) = (a - Vec3::splat(eps), b + Vec3::splat(eps));
        let mut take = |p: Vec3, q: Vec3| {
            if p.cmplt(hi).all() && q.cmpgt(lo).all() {
                for e in [p[k], q[k]] {
                    if e > a[k] + 1e-3 && e < b[k] - 1e-3 {
                        out.push(e);
                    }
                }
            }
        };
        for (_, p, q) in &self.rooms {
            take(*p, *q);
        }
        let (c0, c1) = ((lo / CELL).floor().as_ivec3(), (hi / CELL).floor().as_ivec3());
        for x in c0.x..=c1.x {
            for y in c0.y..=c1.y {
                for z in c0.z..=c1.z {
                    if let Some(v) = self.grid.get(&(x, y, z)) {
                        for (p, q) in v {
                            take(*p, *q);
                        }
                    }
                }
            }
        }
    }

    /// Whether a point is inside a solid box.
    pub fn buried(&self, p: Vec3) -> bool {
        let c = (p / CELL).floor().as_ivec3();
        self.grid.get(&(c.x, c.y, c.z)).is_some_and(|v| v.iter().any(|(a, b)| p.cmpgt(*a).all() && p.cmplt(*b).all()))
    }
}

fn buries(r: Role) -> bool {
    matches!(r, Role::Keel | Role::Mass | Role::Slab | Role::TowerWall | Role::Landing | Role::Circle | Role::Stage)
}

/// A structural box drawn face by face: each face cut into pieces of at most `SEG` along its length, each piece
/// painted for what it looks into and left out where it is buried.
const SEG: f32 = 6.0;

fn structural(m: &mut ArtMesh, look: &Lookup, a: Vec3, b: Vec3, inside: Option<Paint>) {
    let eps = 0.05;
    for axis in 0..3 {
        for side in [-1.0f32, 1.0] {
            let mut n = Vec3::ZERO;
            n[axis] = side;
            let w = if side < 0.0 { a[axis] } else { b[axis] };
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            // cut on a world grid (every SEG m across, and in height where the hull's paint changes), so two boxes
            // whose faces share a plane are cut alike and paint each piece alike
            let cuts = |k: usize| {
                let mut c = vec![a[k]];
                if k == 2 {
                    for z in [-0.4, Z_L3 - 0.3] {
                        if z > a[k] + 1e-3 && z < b[k] - 1e-3 {
                            c.push(z);
                        }
                    }
                } else {
                    let mut g = (a[k] / SEG).floor() * SEG + SEG;
                    while g < b[k] - 1e-3 {
                        if g > a[k] + 1e-3 {
                            c.push(g);
                        }
                        g += SEG;
                    }
                }
                // and where a room or a solid box that touches this face ends
                let (mut fa, mut fb) = (a, b);
                fa[axis] = w;
                fb[axis] = w;
                look.edges(fa, fb, k, &mut c);
                c.push(b[k]);
                c.sort_by(f32::total_cmp);
                c.dedup_by(|x, y| (*x - *y).abs() < 1e-3);
                c
            };
            let (us, vs) = (cuts(u), cuts(v));
            for i in 0..us.len() - 1 {
                for j in 0..vs.len() - 1 {
                    let corner = |uu: f32, vv: f32| {
                        let mut p = Vec3::ZERO;
                        p[axis] = w;
                        p[u] = uu;
                        p[v] = vv;
                        p
                    };
                    let q = [
                        corner(us[i], vs[j]),
                        corner(us[i + 1], vs[j]),
                        corner(us[i + 1], vs[j + 1]),
                        corner(us[i], vs[j + 1]),
                    ];
                    let centre = (q[0] + q[2]) / 2.0;
                    let probe = centre + n * eps;
                    if look.buried(probe) {
                        continue;
                    }
                    let paint = match look.zone(probe) {
                        Some(z) => {
                            let (wall, floor, ceil) = zone_paints(z);
                            if n.z > 0.5 {
                                floor
                            } else if n.z < -0.5 {
                                ceil
                            } else {
                                wall
                            }
                        }
                        None => inside.unwrap_or_else(|| outside_paint(centre, n)),
                    };
                    m.poly(paint, &q, n);
                }
            }
        }
    }
}

fn rise(p: &Piece) -> Option<Vec3> {
    p.ramp.map(crate::harbour::mesh::to_design)
}

pub fn piece(m: &mut ArtMesh, look: &Lookup, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    match p.role {
        Role::Keel => m.cuboid(Paint::HullRed, a, b),
        Role::Mass | Role::Slab | Role::TowerWall | Role::Landing | Role::Circle => structural(m, look, a, b, None),
        Role::Flight => flight(m, a, b, rise(p)),
        Role::Steps | Role::Stalls => match rise(p) {
            // the stage's steps stand a hair off the floor they share with the stalls (no shared bottom faces)
            Some(r) if p.role == Role::Steps => steps(m, a + Vec3::Z * 0.003, b, r, Paint::Plinth),
            Some(r) => steps(m, a, b, r, Paint::RoofTerracotta),
            None => structural(
                m,
                look,
                a,
                b,
                Some(if p.role == Role::Stalls { Paint::RoofTerracotta } else { Paint::Plinth }),
            ),
        },
        Role::Stage => {
            m.cuboid(Paint::WoodDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Role::Rail => rail(m, a, b),
        Role::Parapet => {
            m.cuboid(Paint::Render, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Role::GlassWall => glass(m, a, b),
        Role::DomeRoof => {
            m.cuboid(Paint::GlassClear, a, b);
            frame_box(m, a, b);
        }
        Role::Proscenium => {
            m.cuboid(Paint::HullRed, a, b);
            m.cuboid(Paint::Brass, Vec3::new(a.x - 0.04, a.y, a.z), Vec3::new(a.x, b.y, b.z));
        }
        Role::Catwalk => m.cuboid(Paint::Deck, a, b),
        Role::Genset => genset(m, a, b),
        Role::Switchboard => panel(m, a, b, Paint::StsBlue),
        Role::Console => panel(m, a, b, Paint::Steel),
        Role::Counter | Role::Table => {
            m.cuboid(Paint::Mahogany, a, Vec3::new(b.x, b.y, b.z - 0.06));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.06), b);
        }
        Role::SlotRow | Role::CardTable => m.cuboid(Paint::Mahogany, a, b),
        Role::Bed => {
            m.cuboid(Paint::Wood, a, Vec3::new(b.x, b.y, a.z + 0.3));
            m.cuboid(Paint::Wrap, Vec3::new(a.x, a.y, a.z + 0.3), b);
        }
        Role::Shelf => shelf(m, a, b),
        Role::Planter => {
            m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.35));
            m.cuboid(Paint::LeafDark, Vec3::new(a.x, a.y, b.z - 0.35), b);
        }
        Role::Lifeboat => lifeboat(m, a, b),
        Role::Davit => m.cuboid(Paint::Steel, a, b),
        Role::WinchHouse => {
            m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, b.z - 0.15));
            m.cuboid(Paint::CraneYellow, Vec3::new(a.x, a.y, b.z - 0.15), b);
        }
        Role::Pontoon => {
            m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, b.z - 0.06));
            m.cuboid(Paint::Deck, Vec3::new(a.x, a.y, b.z - 0.06), b);
        }
        Role::Bollard => bollard(m, (a + b) * 0.5, a.z),
        Role::Windlass => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, a.z + 0.4));
            let c = (a + b) * 0.5;
            m.prism(
                Paint::Steel,
                Vec3::new(a.x, c.y, a.z + 1.0),
                Vec3::new(b.x, c.y, a.z + 1.0),
                ((b.z - a.z) - 1.0).min((b.y - a.y) / 2.0) - 0.02,
                10,
            );
        }
        Role::Helipad => m.cuboid(Paint::Deck, a, b),
        // set a hair inside its box: the struts pass through its edges
        Role::Net => m.cuboid(Paint::Fence, a + Vec3::new(0.01, 0.01, 0.0), b - Vec3::new(0.01, 0.01, 0.0)),
        Role::Strut => m.cuboid(Paint::Steel, a, b),
        Role::Receiver => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.1));
            m.cuboid(Paint::LinkGlow, Vec3::new(a.x, a.y, b.z - 0.1), b);
        }
        Role::PadLocker => {
            m.cuboid(Paint::Olive, a, b);
            m.cuboid(
                Paint::OliveDark,
                Vec3::new(a.x - 0.02, (a.y + b.y) / 2.0 - 0.02, a.z + 0.1),
                Vec3::new(a.x, (a.y + b.y) / 2.0 + 0.02, b.z - 0.1),
            );
        }
        Role::PoolBasin => {
            m.cuboid(Paint::Shoal, a, b);
            // the water's surface, a little under the deck
            let z = Z_L9 - 0.3;
            m.poly(
                Paint::Water,
                &[Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)],
                Vec3::Z,
            );
        }
        Role::SlideTower => {
            m.cuboid(Paint::Render, a, b);
            // teal bands round it
            let mut z = a.z + 2.5;
            while z + 0.6 < b.z {
                m.cuboid(
                    Paint::RoofTeal,
                    Vec3::new(a.x - 0.03, a.y - 0.03, z),
                    Vec3::new(b.x + 0.03, b.y + 0.03, z + 0.6),
                );
                z += 3.0;
            }
        }
        Role::FunnelCasing => {
            let band = 40.5;
            if a.z < band {
                m.cuboid(Paint::Funnel, a, Vec3::new(b.x, b.y, b.z.min(band)));
            }
            if b.z > band {
                m.cuboid(Paint::HullBlue, Vec3::new(a.x, a.y, a.z.max(band)), b);
            }
        }
        Role::Uplink => {
            m.cuboid(Paint::Deck, a, b);
            m.cuboid(Paint::Hazard, Vec3::new(a.x, a.y, a.z), Vec3::new(b.x, b.y, a.z + 0.08));
        }
        Role::Mast => {
            m.cuboid(Paint::Steel, a, b);
            m.cuboid(Paint::Lamp, Vec3::new(a.x - 0.05, a.y - 0.05, b.z - 0.3), Vec3::new(b.x + 0.05, b.y + 0.05, b.z));
        }
        Role::VaultDoor => {
            m.cuboid(Paint::Steel, a, b);
            let c = (a + b) * 0.5;
            m.prism(Paint::Brass, Vec3::new(c.x, a.y - 0.06, c.z), Vec3::new(c.x, a.y, c.z), 0.4, 8);
        }
        Role::Fill => match p.fill.and_then(|i| look.fill.get(i as usize)) {
            Some(f) => fill(m, f, a, b),
            None => m.cuboid(Paint::Concrete, a, b),
        },
    }
}

/// A builder paint as the kit's.
fn fill_paint(name: &str) -> Paint {
    match name {
        "white" => Paint::ShipWhite,
        "dark" => Paint::SteelDark,
        "brick" => Paint::HullRed,
        "wood" => Paint::Wood,
        "metal" | "sheet" => Paint::Steel,
        "sand" => Paint::Apron,
        "sage" => Paint::Leaf,
        "teal" => Paint::RoofTeal,
        "coral" => Paint::SignCoral,
        "accent" => Paint::Brass,
        _ => Paint::Concrete,
    }
}

/// A fill piece in its box (design frame), drawn for what its id says it is: slot rows, card and dining tables,
/// seat rows, planters, pumps and pipes, consoles, lockers, cabanas, loungers; anything else a painted box with a trim.
fn fill(m: &mut ArtMesh, f: &BlockoutPiece, a: Vec3, b: Vec3) {
    let paint = fill_paint(&f.paint);
    let id = f.id.as_str();
    let has = |k: &str| id.contains(k);
    let h = b.z - a.z;
    let at = |z: f32| a.z + z;
    let c = (a + b) * 0.5;
    if f.shape == BlockoutShape::Cylinder {
        let r = ((b.x - a.x).min(b.y - a.y)) / 2.0 - 0.01;
        let sides = f.sides.unwrap_or(12);
        if has("table") {
            // a pedestal under a round top
            m.prism(Paint::WoodDark, Vec3::new(c.x, c.y, a.z), Vec3::new(c.x, c.y, b.z - 0.06), r * 0.25, 8);
            m.prism(paint, Vec3::new(c.x, c.y, b.z - 0.06), Vec3::new(c.x, c.y, b.z), r, sides);
        } else if has("pump") {
            m.prism(paint, Vec3::new(c.x, c.y, a.z), Vec3::new(c.x, c.y, b.z - 0.25), r, sides);
            m.prism(Paint::SteelDark, Vec3::new(c.x, c.y, b.z - 0.25), Vec3::new(c.x, c.y, b.z), r * 0.6, sides);
        } else {
            m.prism(paint, Vec3::new(c.x, c.y, a.z), Vec3::new(c.x, c.y, b.z), r, sides);
        }
        return;
    }
    if has("slots") {
        // cabinets with a lit band of screens and a brass top
        m.cuboid(Paint::Mahogany, a, Vec3::new(b.x, b.y, at(0.9)));
        m.cuboid(Paint::SignTeal, Vec3::new(a.x, a.y, at(0.9)), Vec3::new(b.x, b.y, b.z - 0.15));
        m.cuboid(paint, Vec3::new(a.x, a.y, b.z - 0.15), b);
    } else if has("table") || has("chart") {
        // a top on a plinth set in from its edges
        let i = 0.25f32.min((b.x - a.x) * 0.3).min((b.y - a.y) * 0.3);
        m.cuboid(Paint::WoodDark, Vec3::new(a.x + i, a.y + i, a.z), Vec3::new(b.x - i, b.y - i, b.z - 0.08));
        m.cuboid(paint, Vec3::new(a.x, a.y, b.z - 0.08), b);
    } else if has("seats") {
        // a row of seats: the seat a step under the backs
        m.cuboid(paint, a, b);
        m.cuboid(Paint::Brass, Vec3::new(a.x, a.y - 0.02, a.z + 0.1), Vec3::new(b.x, a.y, b.z - 0.1));
        m.cuboid(Paint::Brass, Vec3::new(a.x, b.y, a.z + 0.1), Vec3::new(b.x, b.y + 0.02, b.z - 0.1));
    } else if has("planter") {
        let soil = (h - 0.45).max(h * 0.5);
        m.cuboid(Paint::Concrete, a, Vec3::new(b.x, b.y, at(soil)));
        m.cuboid(Paint::LeafDark, Vec3::new(a.x, a.y, at(soil)), b);
    } else if has("console") || has("desk") || has("manifold") {
        panel(m, a, b, paint);
    } else if has("cabana") || has("lifeguard") {
        m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - 0.3));
        m.cuboid(if has("cabana") { Paint::RoofTeal } else { Paint::ShipWhite }, Vec3::new(a.x, a.y, b.z - 0.3), b);
    } else if has("lounger") {
        m.cuboid(Paint::Steel, a, Vec3::new(b.x, b.y, at(0.25)));
        m.cuboid(paint, Vec3::new(a.x, a.y, at(0.25)), b);
    } else if has("crate") {
        m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - 0.08));
        m.cuboid(Paint::WoodDark, Vec3::new(a.x, a.y, b.z - 0.08), b);
    } else {
        m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - 0.06));
        m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.06), b);
    }
}

/// A sloped slab (a stair flight): its slope from `a.z` at the low edge to `b.z` at the high edge, `FLIGHT_T` thick
/// under it and cut off at the floor, with a nosing line every tread.
const FLIGHT_T: f32 = 0.4;

fn flight(m: &mut ArtMesh, a: Vec3, b: Vec3, rise: Option<Vec3>) {
    let Some(r) = rise else {
        m.cuboid(Paint::Steel, a, b);
        return;
    };
    let along_x = r.x.abs() > 0.5;
    let up = r.x > 0.5 || r.y > 0.5;
    let (s_lo, s_hi) = match (along_x, up) {
        (true, true) => (a.x, b.x),
        (true, false) => (b.x, a.x),
        (false, true) => (a.y, b.y),
        (false, false) => (b.y, a.y),
    };
    let rise_h = b.z - a.z;
    let sf = (FLIGHT_T / rise_h.max(1e-3)).min(1.0);
    let s_f = s_lo + (s_hi - s_lo) * sf;
    let mut profile = vec![(s_lo, a.z), (s_hi, b.z), (s_hi, (b.z - FLIGHT_T).max(a.z))];
    if sf < 1.0 {
        profile.push((s_f, a.z));
    }
    // extrude across the rise: a profile in (s, z) along the other horizontal axis
    if along_x {
        m.extrude(Paint::Steel, &profile, false, 0.0, a.y, b.y);
    } else {
        m.extrude(Paint::Steel, &profile, true, 0.0, a.x, b.x);
    }
    let treads = (rise_h / 0.18).round().max(1.0) as usize;
    for k in 1..treads {
        let f = k as f32 / treads as f32;
        let s = s_lo + (s_hi - s_lo) * f;
        let z = a.z + rise_h * f + 0.012;
        let d = 0.04 * (s_hi - s_lo).signum();
        let slope = rise_h / (s_hi - s_lo).abs().max(1e-3) * 0.04;
        let q = if along_x {
            [
                Vec3::new(s - d, a.y, z - slope),
                Vec3::new(s + d, a.y, z + slope),
                Vec3::new(s + d, b.y, z + slope),
                Vec3::new(s - d, b.y, z - slope),
            ]
        } else {
            [
                Vec3::new(a.x, s - d, z - slope),
                Vec3::new(a.x, s + d, z + slope),
                Vec3::new(b.x, s + d, z + slope),
                Vec3::new(b.x, s - d, z - slope),
            ]
        };
        m.poly(Paint::Hazard, &q, Vec3::Z);
    }
}

/// A solid stair or ramp to the floor: a wedge, with nosing lines.
fn steps(m: &mut ArtMesh, a: Vec3, b: Vec3, r: Vec3, paint: Paint) {
    m.wedge(paint, a, b, r);
    let rise_h = b.z - a.z;
    let along_x = r.x.abs() > 0.5;
    let run = if along_x { b.x - a.x } else { b.y - a.y };
    if rise_h / run.max(1e-3) < 0.15 {
        return;
    }
    let treads = (rise_h / 0.18).round().max(1.0) as usize;
    for k in 1..treads {
        let s = k as f32 / treads as f32;
        let z = a.z + rise_h * s + 0.012;
        let pos = |s: f32| {
            let s = if r.x < -0.5 || r.y < -0.5 { 1.0 - s } else { s };
            if along_x { a.x + (b.x - a.x) * s } else { a.y + (b.y - a.y) * s }
        };
        let (p, d) = (pos(s), 0.04);
        let slope = rise_h / run;
        let (z0, z1) = (z - d * slope, z + d * slope);
        let (lo, hi) = if r.x > 0.5 || r.y > 0.5 { (z0, z1) } else { (z1, z0) };
        let q = if along_x {
            [Vec3::new(p - d, a.y, lo), Vec3::new(p + d, a.y, hi), Vec3::new(p + d, b.y, hi), Vec3::new(p - d, b.y, lo)]
        } else {
            [Vec3::new(a.x, p - d, lo), Vec3::new(a.x, p + d, hi), Vec3::new(b.x, p + d, hi), Vec3::new(b.x, p - d, lo)]
        };
        m.poly(Paint::Hazard, &q, Vec3::Z);
    }
}

/// A ship's rail in its box: a teak cap, white posts, a glass panel between them.
fn rail(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let len = if along_x { b.x - a.x } else { b.y - a.y };
    let cap = 0.08;
    m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - cap), b);
    if len < 0.4 {
        m.cuboid(Paint::CabWhite, a, Vec3::new(b.x, b.y, b.z - cap));
        return;
    }
    let n = (len / 1.6).ceil().max(1.0) as usize;
    let post = 0.08;
    for k in 0..=n {
        let s = (len - post) * k as f32 / n as f32;
        let (p0, p1) = if along_x {
            (Vec3::new(a.x + s, a.y, a.z), Vec3::new(a.x + s + post, b.y, b.z - cap))
        } else {
            (Vec3::new(a.x, a.y + s, a.z), Vec3::new(b.x, a.y + s + post, b.z - cap))
        };
        m.cuboid(Paint::CabWhite, p0, p1);
    }
    // the glass, set in from the faces, between the posts
    let inset = (if along_x { b.y - a.y } else { b.x - a.x }) * 0.35;
    let (g0, g1) = if along_x {
        (Vec3::new(a.x + post, a.y + inset, a.z + 0.06), Vec3::new(b.x - post, b.y - inset, b.z - cap))
    } else {
        (Vec3::new(a.x + inset, a.y + post, a.z + 0.06), Vec3::new(b.x - inset, b.y - post, b.z - cap))
    };
    m.cuboid(Paint::GlassClear, g0, g1);
}

/// A glass wall: the pane and a frame round it, mullions every two metres.
fn glass(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let thin = if along_x { b.y - a.y } else { b.x - a.x };
    let inset = thin * 0.3;
    let (g0, g1) = if along_x {
        (Vec3::new(a.x, a.y + inset, a.z), Vec3::new(b.x, b.y - inset, b.z))
    } else {
        (Vec3::new(a.x + inset, a.y, a.z), Vec3::new(b.x - inset, b.y, b.z))
    };
    m.cuboid(Paint::GlassClear, g0, g1);
    frame_box(m, a, b);
}

/// Frame bars along a glass box's long edges and across it every two metres.
fn frame_box(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    // the frame stands a hair proud of the glass on every side, so no face of it shares the glass's plane
    let (f, e) = (0.06, 0.01);
    let along_x = b.x - a.x >= b.y - a.y;
    let (ax, bx) = if along_x { (0, 1) } else { (1, 0) };
    let len = b[ax] - a[ax];
    let n = (len / 2.0).ceil().max(1.0) as usize;
    let bar = |m: &mut ArtMesh, s0: f32, s1: f32, z0: f32, z1: f32| {
        let (mut p, mut q) = (Vec3::ZERO, Vec3::ZERO);
        p[ax] = s0;
        q[ax] = s1;
        p[bx] = a[bx] - e;
        q[bx] = b[bx] + e;
        p.z = z0;
        q.z = z1;
        m.cuboid(Paint::WindowFrame, p, q);
    };
    for k in 0..=n {
        let s = a[ax] + (len - f) * k as f32 / n as f32;
        let (s0, s1) = (if k == 0 { s - e } else { s }, if k == n { s + f + e } else { s + f });
        bar(m, s0, s1, a.z - e, b.z + e);
    }
    bar(m, a[ax] - e, b[ax] + e, b.z - f, b.z + e);
    bar(m, a[ax] - e, b[ax] + e, a.z - e, a.z + f);
}

fn genset(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    m.cuboid(Paint::CraneYellow, a, Vec3::new(b.x, b.y, b.z - 0.5));
    m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, b.z - 0.5), b);
    let mut x = a.x + 1.5;
    while x < b.x - 1.0 {
        m.cuboid(Paint::SteelDark, Vec3::new(x, a.y - 0.04, a.z + 0.3), Vec3::new(x + 0.2, b.y + 0.04, b.z - 0.5));
        x += 2.5;
    }
}

fn panel(m: &mut ArtMesh, a: Vec3, b: Vec3, face: Paint) {
    m.cuboid(face, a, Vec3::new(b.x, b.y, b.z - 0.05));
    m.cuboid(Paint::SteelDark, Vec3::new(a.x, a.y, b.z - 0.05), b);
    // a row of indicator lamps along its top
    let along_x = b.x - a.x >= b.y - a.y;
    let len = if along_x { b.x - a.x } else { b.y - a.y };
    let n = (len / 0.8).floor() as usize;
    for k in 0..n {
        let s = 0.4 + k as f32 * 0.8;
        let (p0, p1) = if along_x {
            (Vec3::new(a.x + s, a.y + 0.2, b.z), Vec3::new(a.x + s + 0.12, a.y + 0.32, b.z + 0.02))
        } else {
            (Vec3::new(a.x + 0.2, a.y + s, b.z), Vec3::new(a.x + 0.32, a.y + s + 0.12, b.z + 0.02))
        };
        m.cuboid(Paint::Lamp, p0, p1);
    }
}

fn shelf(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    m.cuboid(Paint::Steel, a, b);
    // boxes on the shelf levels, a hair proud of its faces
    let h = (b.z - a.z) / 3.0;
    for k in 0..3 {
        let z = a.z + h * k as f32 + 0.1;
        m.cuboid(Paint::Cardboard, Vec3::new(a.x + 0.2, a.y - 0.02, z), Vec3::new(b.x - 0.2, b.y + 0.02, z + h * 0.6));
    }
}

/// An enclosed lifeboat: an orange hull narrowing to its keel, a white canopy.
fn lifeboat(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let mid = a.z + (b.z - a.z) * 0.5;
    let (w, l) = (b.y - a.y, b.x - a.x);
    let k = w * 0.3;
    let e = l * 0.12;
    m.hexa(
        Paint::Funnel,
        [
            Vec3::new(a.x + e, a.y + k, a.z),
            Vec3::new(b.x - e, a.y + k, a.z),
            Vec3::new(b.x - e, b.y - k, a.z),
            Vec3::new(a.x + e, b.y - k, a.z),
            Vec3::new(a.x, a.y, mid),
            Vec3::new(b.x, a.y, mid),
            Vec3::new(b.x, b.y, mid),
            Vec3::new(a.x, b.y, mid),
        ],
    );
    m.hexa(
        Paint::ShipWhite,
        [
            Vec3::new(a.x, a.y, mid),
            Vec3::new(b.x, a.y, mid),
            Vec3::new(b.x, b.y, mid),
            Vec3::new(a.x, b.y, mid),
            Vec3::new(a.x + e, a.y + k * 0.6, b.z),
            Vec3::new(b.x - e, a.y + k * 0.6, b.z),
            Vec3::new(b.x - e, b.y - k * 0.6, b.z),
            Vec3::new(a.x + e, b.y - k * 0.6, b.z),
        ],
    );
}

/// A door's or window's frame, proud of both faces of its wall; a window's glass in the middle of the wall.
pub fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let size = b - a;
    // the wall's thickness runs along the box's thinnest horizontal side
    let across_x = size.x < size.y;
    let f = if o.kind == OpeningKind::Watertight { 0.14 } else { 0.08 };
    let proud = 0.03;
    let paint = match o.kind {
        OpeningKind::Watertight | OpeningKind::ShellDoor => Paint::SteelDark,
        _ => Paint::WindowFrame,
    };
    for (w0, w1) in
        if across_x { [(a.x - proud, a.x), (b.x, b.x + proud)] } else { [(a.y - proud, a.y), (b.y, b.y + proud)] }
    {
        let bx = |s0: f32, s1: f32, z0: f32, z1: f32| {
            if across_x {
                (Vec3::new(w0, s0, z0), Vec3::new(w1, s1, z1))
            } else {
                (Vec3::new(s0, w0, z0), Vec3::new(s1, w1, z1))
            }
        };
        let (s0, s1) = if across_x { (a.y, b.y) } else { (a.x, b.x) };
        for (p, q) in [bx(s0 - f, s0, a.z, b.z + f), bx(s1, s1 + f, a.z, b.z + f), bx(s0, s1, b.z, b.z + f)] {
            m.cuboid(paint, p, q);
        }
        if o.kind == OpeningKind::Window {
            let (p, q) = bx(s0, s1, a.z - f, a.z);
            m.cuboid(paint, p, q);
        }
    }
    if o.kind == OpeningKind::Window {
        let c = if across_x { (a.x + b.x) / 2.0 } else { (a.y + b.y) / 2.0 };
        // set a hair inside the frame all round, so its edges never share a plane with a frame or a neighbour's
        let g = 0.005;
        let (p, q) = if across_x {
            (Vec3::new(c - 0.01, a.y + g, a.z + g), Vec3::new(c + 0.01, b.y - g, b.z - g))
        } else {
            (Vec3::new(a.x + g, c - 0.01, a.z + g), Vec3::new(b.x - g, c + 0.01, b.z - g))
        };
        m.cuboid(Paint::GlassClear, p, q);
    }
}

/// The helipad's markings: a yellow ring near its rim and a white H.
pub fn helipad_marks(m: &mut ArtMesh) {
    let (cx, cy) = PAD_C;
    let z = vetf_sim::maps::new_maps::opaline::layout::Z_PAD;
    let r = PAD_R - 1.4;
    let n = 36;
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32 * std::f32::consts::TAU, (k + 1) as f32 / n as f32 * std::f32::consts::TAU);
        let p = |t: f32, rr: f32| Vec3::new(cx + rr * t.cos(), cy + rr * t.sin(), z + 0.005);
        m.poly(Paint::LineYellow, &[p(t0, r - 0.3), p(t1, r - 0.3), p(t1, r), p(t0, r)], Vec3::Z);
    }
    // the H, across the pad's long axis, clear of the receiver ring in the middle
    for (x0, y0, x1, y1) in [
        (cx - 6.0, cy - 4.5, cx - 5.2, cy + 4.5),
        (cx + 5.2, cy - 4.5, cx + 6.0, cy + 4.5),
        (cx - 5.2, cy - 0.4, cx - 2.6, cy + 0.4),
        (cx + 2.6, cy - 0.4, cx + 5.2, cy + 0.4),
    ] {
        m.mark(Paint::LineWhite, x0, y0, x1, y1, z);
    }
}
