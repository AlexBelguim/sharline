//! HULLFALL's places off the wreck (MAP.md 5.8-5.14), blocked out: the bridges over the gorge, the Recovery Camp, the
//! Fire Lookout, the Ridge Mast, Pinewatch, the Sawmill, the Lifeboat, the Ranger Post, First Camp's landing, the
//! Freight Pad and the thrown wreckage; the forest in its stands (STORY_LAYOUT 4); the map's bounds. What dresses them
//! is the kit's (`game/assets/maps/hullfall/dressing/`).

use super::geom::{Frame, Rise};
use super::kit::{Kit, Piece, Role, hole};
use super::layout::*;
use super::story::{P, Story, inside, line, v};
use super::terrain::ground;
use glam::{Vec2, Vec3};

/// A level frame at design point `c` on the ground, its x along `deg` (design yaw: 0 = east, counter-clockwise).
pub fn at(c: Vec2, deg: f32) -> Frame {
    let r = deg.to_radians();
    Frame::level(c.extend(ground(c.x, c.y)), Vec3::new(r.cos(), r.sin(), 0.0))
}

/// A cabin `w` x `d` (local x, y) and `h` high, centred on the frame: a floor a step up, walls with a door in the
/// front (-y) wall and windows in the others, a flat roof.
pub fn cabin(k: &mut Kit, w: f32, d: f32, h: f32, role: Role) {
    let (hw, hd, t) = (w * 0.5, d * 0.5, 0.25);
    let f = 0.2;
    k.bx((-hw, hw), (-hd, hd), (-0.8, f), Role::Floor);
    let door = hole(-0.6, 0.6, f, f + 2.2);
    let win = |a: f32| hole(a - 0.6, a + 0.6, f + 1.0, f + 2.0);
    k.wall_x((-hw, hw), (-hd, -hd + t), (f, h), &[door, win(-hw * 0.55), win(hw * 0.55)], role);
    k.wall_x((-hw, hw), (hd - t, hd), (f, h), &[win(0.0)], role);
    k.wall_y((-hd + t, hd - t), (-hw, -hw + t), (f, h), &[win(0.0)], role);
    k.wall_y((-hd + t, hd - t), (hw - t, hw), (f, h), &[win(0.0)], role);
    k.bx((-hw - 0.3, hw + 0.3), (-hd - 0.3, hd + 0.3), (h, h + 0.3), Role::Roof);
}

/// What a cabin is furnished as (the furniture is cover; the loot spots in `loot_spots.rs` stand clear of it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rooms {
    /// An 8 x 6 home: a thin partition (shoot-through) closing off a back room with a bed, a table by the door.
    Home,
    /// The 12 x 8 clinic: two cots, a counter.
    Clinic,
    /// The 12 x 8 store: two shelf runs, the till counter.
    Store,
    /// A small office or post: a desk.
    Office,
}

/// A [`cabin`]'s floor top over its frame, and a kit building's (`building_shell` stands on the yard's ground).
pub const CABIN_FLOOR: f32 = 0.2;
pub const SHELL_FLOOR: f32 = 0.0;

/// Furniture in a cabin built by [`cabin`], or in a kit building's main block of the same size, in the same frame
/// (floor top `f`).
pub fn furnish(k: &mut Kit, rooms: Rooms, f: f32) {
    match rooms {
        Rooms::Home => {
            k.bx((0.9, 1.02), (0.4, 2.75), (f, 3.0), Role::Floor);
            k.bx((1.3, 3.6), (1.3, 2.6), (f, f + 0.55), Role::Timber);
            k.bx((-1.4, -0.2), (-1.4, -0.6), (f, f + 0.78), Role::Timber);
        }
        Rooms::Clinic => {
            k.bx((-5.2, -3.4), (-3.4, -1.4), (f, f + 0.65), Role::Machinery);
            k.bx((-2.8, -1.0), (-3.4, -1.4), (f, f + 0.65), Role::Machinery);
            k.bx((0.5, 2.5), (-0.4, 0.4), (f, f + 1.0), Role::Timber);
        }
        Rooms::Store => {
            k.bx((-3.0, 3.0), (-0.8, -0.2), (f, f + 1.8), Role::Timber);
            k.bx((-3.0, 3.0), (1.4, 2.0), (f, f + 1.8), Role::Timber);
            k.bx((2.0, 4.0), (-2.6, -2.0), (f, f + 1.0), Role::Timber);
        }
        Rooms::Office => {
            k.bx((-0.9, 0.5), (0.4, 1.1), (f, f + 0.75), Role::Timber);
        }
    }
}

/// A plain block on the ground (a solid site cabin, a genset, a log deck), sunk a little.
fn block(out: &mut Vec<Piece>, c: Vec2, deg: f32, size: Vec3, role: Role) {
    let mut k = Kit::new(out, at(c, deg));
    k.bx((-size.x * 0.5, size.x * 0.5), (-size.y * 0.5, size.y * 0.5), (-0.5, size.z), role);
}

/// The bridges' deck tops: a step over the rims they rest on.
pub const DECK: f32 = 0.12;

fn bridge_pieces(out: &mut Vec<Piece>) {
    for (i, b) in bridges().iter().enumerate() {
        let f = Frame::level(b.mid.extend(0.0), b.across.extend(0.0));
        let mut k = Kit::new(out, f);
        let (l, w) = (b.half_len, b.half_w);
        if i == 0 {
            // the Gorge Footbridge: a narrow deck with rails
            k.bx((-l, l), (-w, w), (-0.3, DECK), Role::BridgeDeck);
            k.bx((-l + 2.0, l - 2.0), (-w - 0.1, -w), (DECK, 1.1), Role::Rail);
            k.bx((-l + 2.0, l - 2.0), (w, w + 0.1), (DECK, 1.1), Role::Rail);
        } else {
            // the Logging Bridge: a timber road deck with kerbs, and steps down the east cliff to the gravel
            k.bx((-l, l), (-w, w), (-0.6, DECK), Role::BridgeDeck);
            k.bx((-l + 3.0, l - 3.0), (-w, -w + 0.3), (DECK, DECK + 0.3), Role::Rail);
            k.bx((-l + 3.0, l - 3.0), (w - 0.3, w), (DECK, DECK + 0.3), Role::Rail);
            let along = Vec3::new(-b.across.y, b.across.x, 0.0);
            let sf = Frame::level(b.mid.extend(0.0), along);
            let mut s = Kit::new(out, sf);
            // across the river is local -y here (along x the stair runs down the cliff's foot)
            let side = if sf.v.truncate().dot(b.across) > 0.0 { 1.0 } else { -1.0 };
            let y = if side > 0.0 {
                (GORGE_FLOOR_HW - 1.4, GORGE_RIM_HW + 0.4)
            } else {
                (-GORGE_RIM_HW - 0.4, -GORGE_FLOOR_HW + 1.4)
            };
            s.slab((w, w + 17.0), y, GORGE_FLOOR_Z, 0.0, Rise::NegX, 0.4, Role::Scaffold);
        }
    }
}

/// The Fire Lookout's platform height.
pub const LOOKOUT_TOP: f32 = 40.0;

/// The Fire Lookout's frame (its x toward the Recovery Camp).
pub fn lookout_frame() -> Frame {
    let dir = (CAMP - LOOKOUT).normalize();
    at(LOOKOUT, dir.y.atan2(dir.x).to_degrees())
}

fn north_ridge(out: &mut Vec<Piece>) {
    let f = lookout_frame();
    let mut k = Kit::new(out, f);
    let top = LOOKOUT_TOP - f.o.z;
    k.stair_tower(0.0, top, Role::Timber);
    // the cab's posts and roof
    for (x, y) in [(-6.0, -3.0), (5.8, -3.0), (-6.0, 2.8), (5.8, 2.8)] {
        k.bx((x, x + 0.2), (y, y + 0.2), (top, top + 2.6), Role::Timber);
    }
    k.bx((-6.5, 6.5), (-3.5, 3.5), (top + 2.6, top + 2.9), Role::Roof);
    // the storm shutters the lookout bolted the night of the Hush, on three sides; on the fourth, toward the camp,
    // the claim crew opened one (a 2 m slit to the floor, the watch line's (Z1) top just outside it: N1 sees 20
    // degrees, STORY_LAYOUT 4)
    let (lo, hi) = (top + 0.15, top + 2.6);
    k.bx((-6.0, -5.8), (-3.0, 3.0), (lo, hi), Role::Timber);
    k.bx((-5.8, 5.8), (-3.0, -2.8), (lo, hi), Role::Timber);
    k.bx((-5.8, 5.8), (2.8, 3.0), (lo, hi), Role::Timber);
    k.bx((5.8, 6.0), (-3.0, -1.0), (lo, hi), Role::Timber);
    k.bx((5.8, 6.0), (1.0, 3.0), (lo, hi), Role::Timber);
    k.bx((5.8, 6.0), (-1.0, 1.0), (top + 2.25, hi), Role::Timber);
    // the Ridge Mast on its pad
    let mut k = Kit::new(out, at(MAST, 0.0));
    k.bx((-4.0, 4.0), (-4.0, 4.0), (-0.6, 0.2), Role::Concrete);
    k.bx((-0.8, 0.8), (-0.8, 0.8), (0.2, 18.0), Role::Lattice);
    k.bx((-2.0, 2.0), (-0.4, 0.4), (16.0, 19.0), Role::Dish);
}

/// The Recovery Camp's cabin stack: lower cabins' roofs at +2.9, upper at +5.8.
fn camp(out: &mut Vec<Piece>) {
    let f = at(CAMP, 0.0);
    // the site office (enterable)
    let mut k = Kit::new(out, f.at(Vec3::new(-10.0, 12.0, 0.0)));
    cabin(&mut k, 6.0, 3.0, 2.9, Role::SiteCabin);
    furnish(&mut k, Rooms::Office, CABIN_FLOOR);
    let mut k = Kit::new(out, f);
    // the stack: three below, two above
    for i in 0..3 {
        let x0 = -20.0 + 6.0 * i as f32;
        k.bx((x0, x0 + 6.0), (18.0, 20.5), (-0.5, 2.9), Role::SiteCabin);
    }
    for i in 0..2 {
        let x0 = -20.0 + 6.0 * i as f32;
        k.bx((x0, x0 + 6.0), (18.0, 20.5), (2.9, 5.8), Role::SiteCabin);
    }
    k.slab((-2.0, 3.0), (19.0, 20.5), 0.0, 2.9, Rise::NegX, 0.35, Role::Stair);
    k.slab((-8.0, -2.3), (18.2, 19.6), 2.9, 5.8, Rise::NegX, 0.35, Role::Stair);
    // (the fence, the plant, the lights and the sort yard are the kit's: dressing/camp.ron)
    // the crawler depot: a concrete apron
    k.bx((22.0, 40.0), (-30.0, -14.0), (-0.6, 0.05), Role::Concrete);
}

/// Pinewatch: the furniture of its six houses, the clinic and the store (the buildings are the kit's
/// `building_shell`, dressing/district.ron: DIRECTION_LOG 77), the water tower and a hull plate through a house.
fn pinewatch(out: &mut Vec<Piece>) {
    let cabins = [
        (-25.0, 10.0, 15.0),
        (-20.0, 35.0, -10.0),
        (20.0, 25.0, 25.0),
        (30.0, -15.0, 5.0),
        (-5.0, -30.0, 35.0),
        (-35.0, -15.0, -20.0),
    ];
    for (x, y, deg) in cabins {
        let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(x, y), deg));
        furnish(&mut k, Rooms::Home, SHELL_FLOOR);
    }
    let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(8.0, -16.0), 10.0));
    furnish(&mut k, Rooms::Clinic, SHELL_FLOOR);
    let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(14.0, 42.0), -5.0));
    furnish(&mut k, Rooms::Store, SHELL_FLOOR);
    // the water tower
    let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(-18.0, -2.0), 0.0));
    for (x, y) in [(-2.0, -2.0), (1.6, -2.0), (-2.0, 1.6), (1.6, 1.6)] {
        k.bx((x, x + 0.4), (y, y + 0.4), (-0.5, 10.0), Role::Timber);
    }
    k.bx((-2.6, 2.6), (-2.6, 2.6), (10.0, 14.0), Role::Timber);
    // the hull plate standing through the north-east cabin
    let f = at(PINEWATCH + Vec2::new(20.0, 25.0), 60.0).rolled(8.0);
    Kit::new(out, f).bx((-5.0, 5.0), (-0.3, 0.3), (-1.0, 9.0), Role::Plate);
}

/// The mill's saw hall in the Sawmill's frame: its middle (north of the Haul Road's edge) and its half size. The hall
/// is the kit's (`mill_hall`, dressing/district.ron); the floor, the saw and the conveyor are here.
pub const MILL_HALL: (Vec2, Vec2) = (Vec2::new(0.0, 5.0), Vec2::new(10.0, 5.2));

/// The saw hall's frame.
pub fn mill_frame() -> Frame {
    at(SAWMILL, 15.0).at(MILL_HALL.0.extend(0.0))
}

fn sawmill(out: &mut Vec<Piece>) {
    let f = at(SAWMILL, 15.0);
    let (hx, hy) = (MILL_HALL.1.x - 0.3, MILL_HALL.1.y - 0.3);
    let mut k = Kit::new(out, mill_frame());
    k.bx((-hx, hx), (-hy, hy), (-0.5, 0.15), Role::Concrete);
    k.bx((-6.0, 6.0), (-1.0, 1.0), (0.15, 1.1), Role::Machinery);
    // the conveyor, out through the east door
    k.bx((6.0, 22.0), (-0.6, 0.6), (0.6, 1.5), Role::Machinery);
    let mut k = Kit::new(out, f);
    // log decks: big, bullet-proof cover
    for (x, y) in [(-14.0, 16.0), (2.0, 18.0), (16.0, 14.0)] {
        k.bx((x - 5.0, x + 5.0), (y - 2.0, y + 2.0), (-0.3, 2.8), Role::Logs);
    }
}

/// The Ranger Post's house (the kit's `ranger_post`): north of the West Bank Track's end, its door to the track.
pub fn ranger_post() -> Frame {
    at(RANGER, 20.0).at(Vec3::new(-3.5, 8.5, 0.0))
}

fn west_bank(out: &mut Vec<Piece>) {
    // the Ranger Post: the house's desk, a radio mast and a lookout deck at +4 with its stair
    let f = at(RANGER, 20.0);
    let mut k = Kit::new(out, ranger_post());
    furnish(&mut k, Rooms::Office, SHELL_FLOOR);
    let mut k = Kit::new(out, f);
    k.bx((6.0, 6.8), (-0.4, 0.4), (-0.5, 15.0), Role::Lattice);
    k.bx((-16.0, -12.0), (-2.0, 2.0), (3.7, 4.0), Role::Timber);
    for (x, y) in [(-16.0, -2.0), (-12.3, -2.0), (-16.0, 1.7), (-12.3, 1.7)] {
        k.bx((x, x + 0.3), (y, y + 0.3), (-0.5, 3.7), Role::Timber);
    }
    k.slab((-12.0, -6.0), (-1.0, 0.4), 0.0, 4.0, Rise::NegX, 0.3, Role::Stair);
    // the Logging Landing: timber stacks, the survey mast, the felled-timber barrier at the map's edge
    for (x, y) in [(70.0, 215.0), (80.0, 185.0), (45.0, 230.0)] {
        block(out, Vec2::new(x, y), 30.0, Vec3::new(10.0, 4.0, 2.6), Role::Logs);
    }
    let mut k = Kit::new(out, at(LANDING + Vec2::new(-8.0, -12.0), 0.0));
    k.bx((-0.5, 0.5), (-0.5, 0.5), (-0.5, 12.0), Role::Lattice);
    // the logging crew's hut (the kit's `landing_hut`): its desk, a woodpile on its back wall, fuel drums and a
    // chopping block beside it
    let mut k = Kit::new(out, at(LANDING + Vec2::new(-20.0, 15.0), 60.0));
    furnish(&mut k, Rooms::Office, SHELL_FLOOR);
    k.bx((-3.0, 3.0), (3.3, 4.3), (-0.3, 1.2), Role::Logs);
    k.bx((3.9, 4.6), (-1.6, -0.9), (-0.3, 1.0), Role::Machinery);
    k.bx((3.9, 4.6), (-0.7, 0.0), (-0.3, 1.0), Role::Machinery);
    k.bx((5.0, 5.6), (-3.5, -2.9), (-0.3, 0.5), Role::Timber);
    let mut k = Kit::new(out, Frame::WORLD);
    for y in [165.0, 185.0, 205.0, 225.0] {
        let z = ground(3.0, y + 10.0);
        k.bx((1.0, 3.5), (y, y + 20.0), (z - 0.5, z + 1.5), Role::Logs);
    }
    // the drive fin standing in the woods on the gorge's west edge
    let f = at(FIN_STRAY, 70.0).rolled(-6.0);
    Kit::new(out, f).bx((-5.0, 5.0), (-0.5, 0.5), (-1.0, 10.0), Role::Plate);
}

fn south_woods(out: &mut Vec<Piece>) {
    // the Lifeboat: a sealed capsule half sunk in the ground
    let f = at(LIFEBOAT, 20.0).rolled(-12.0);
    Kit::new(out, f).bx((-4.0, 4.0), (-2.0, 2.0), (-1.0, 3.2), Role::Hull);
    // the Supply Dish on its pad
    let mut k = Kit::new(out, at(DISH, 200.0));
    k.bx((-5.0, 5.0), (-5.0, 5.0), (-0.6, 0.2), Role::Concrete);
    k.bx((-0.5, 0.5), (-0.5, 0.5), (0.2, 4.0), Role::Lattice);
    let dish = at(DISH, 200.0).at(Vec3::new(0.0, 0.0, 5.5)).rolled(-35.0);
    Kit::new(out, dish).bx((-2.5, 2.5), (-0.3, 0.3), (-2.5, 2.5), Role::Dish);
    wreckage(out);
}

/// What the fall threw (STORY_LAYOUT 3, 7; `story.ron` `wreckage`): the pod hanging in the pines, the sunk pod, the
/// Spill's three pods, the torn plates beside the Ember Field. The fin is [`west_bank`]'s; the Hot Spot's tank is the
/// kit's.
fn wreckage(out: &mut Vec<Piece>) {
    for w in &Story::get().wreckage {
        let c = v(w.at);
        match w.kind.as_str() {
            "pod" => {
                // a pod in the crowns hangs at its lift; one on the ground is sunk a little
                let f =
                    at(c, w.yaw_deg).at(Vec3::new(0.0, 0.0, w.lift_m)).rolled(if w.lift_m > 0.0 { 8.0 } else { 4.0 });
                let sink = if w.lift_m > 0.0 { 0.0 } else { -0.5 };
                Kit::new(out, f).bx((-3.0, 3.0), (-1.2, 1.2), (sink, 2.6), Role::Pod);
            }
            "plate" => {
                let f = at(c, w.yaw_deg).rolled(-18.0);
                Kit::new(out, f).bx((-3.5, 3.5), (-0.25, 0.25), (-0.8, 3.2), Role::Plate);
            }
            _ => {}
        }
    }
}

fn hash(i: i32, j: i32, k: u32) -> f32 {
    let mut h =
        (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77) ^ k.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// What a tree is, by its stand (STORY_LAYOUT 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind {
    /// The old stand: mature pines 8-10 m apart, crowns above head height.
    Old,
    /// The district's planting: 4 m apart in straight rows, lower branches dead.
    Row,
    /// The Burn: a snag, no crown.
    Snag,
}

/// A tree: where it stands (design x, y, ground z), what it is, and whether it burnt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub at: Vec3,
    pub burnt: bool,
    pub kind: TreeKind,
    /// 0..1, for the art's size and shade.
    pub seed: f32,
    /// The way its row runs (design radians; rows only).
    pub row_deg: f32,
    /// Snapped off this high by the ship's passing (m above the ground; 0: it stands whole).
    pub snap_m: f32,
}

/// A slow noise (0..1) over `cell`-metre cells: clumps and glades in the old stand.
pub fn patches(p: Vec2, cell: f32, k: u32) -> f32 {
    let g = p / cell;
    let (i, j) = (g.x.floor() as i32, g.y.floor() as i32);
    let (fx, fy) = (g.x - i as f32, g.y - j as f32);
    let s = |x: f32| x * x * (3.0 - 2.0 * x);
    let (a, b) = (hash(i, j, k) + (hash(i + 1, j, k) - hash(i, j, k)) * s(fx), {
        hash(i, j + 1, k) + (hash(i + 1, j + 1, k) - hash(i, j + 1, k)) * s(fx)
    });
    a + (b - a) * s(fy)
}

/// How far a patch of ground (the Burn, a cut block, a planted block) reaches past its surveyed outline at `p` (m;
/// negative: it stops short of it). Fire, saws and planters do not follow a ruler (DIRECTION_LOG 73).
pub fn stray(p: Vec2) -> f32 {
    26.0 * (patches(p, 64.0, 31) - 0.5) + 10.0 * (patches(p, 21.0, 32) - 0.5)
}

/// The signed distance from `p` to an outline's edge: negative inside.
pub fn edge(p: Vec2, outline: &[P]) -> f32 {
    let n = outline.len();
    let d = (0..n).map(|i| polyline_dist(&[v(outline[i]), v(outline[(i + 1) % n])], p)).fold(f32::INFINITY, f32::min);
    if inside(p, outline) { -d } else { d }
}

/// How far the Burn's ash stops short of its surveyed edge on the whole, and how far the Screen the fire missed
/// reaches past its own (m): the nests' view budgets were set with crowns standing there.
pub const BURN_SHORT: (f32, f32) = (6.0, 4.0);

/// Whether the fire burnt the ground at `p`: in the Burn, out of the Screen, each by its straying edge.
pub fn in_burn(p: Vec2) -> bool {
    let (s, k) = (Story::get(), stray(p));
    edge(p, &s.burn) < k - BURN_SHORT.0 && edge(p, &s.screen) >= k + BURN_SHORT.1
}

/// Whether `p` is in the patch surveyed as `outline`: inside its straying edge.
pub fn in_patch(p: Vec2, outline: &[P]) -> bool {
    edge(p, outline) < stray(p)
}

/// How far from the middle of a clearing `r` metres across its trees stand back at `p`: never nearer than `r`, and
/// no circle.
pub fn clearing(p: Vec2, r: f32) -> f32 {
    r * (1.0 + 0.2 * patches(p, 13.0, 33))
}

/// The crater's blowdown: no tree stands this near its middle at `p`.
pub fn blowdown(p: Vec2) -> f32 {
    96.0 + 24.0 * patches(p, 34.0, 34)
}

/// How far past the scar's edge the ship's passing snapped trees (m), and the share of them it snapped right at
/// the edge.
pub const SNAP: (f32, f32) = (20.0, 0.7);

/// How high a tree at `p` was snapped off (0: it stands whole): the nearer the scar's edge, the likelier.
fn snapped(p: Vec2, h: (f32, f32)) -> f32 {
    let (s, t) = st(p);
    if !(-30.0..665.0).contains(&s) {
        return 0.0;
    }
    let off = t.abs() - scar_w(s.clamp(0.0, 650.0)) - 3.0;
    if off > SNAP.0 || h.0 > SNAP.1 * (1.0 - off / SNAP.0) {
        return 0.0;
    }
    1.2 + 4.8 * h.1 * h.1
}

/// Where no tree stands: the scar, the gorge, the crater and its blowdown ring, the roads, the yards, the thickets
/// (one piece each, the kit's), the cut blocks, the small places, the claim's patrol path, the drop zones.
fn tree_free(p: Vec2, keep_clear: &[(Vec2, Vec2)], roads: &[(f32, Vec<Vec2>)], patrol: &[Vec2]) -> bool {
    let s = Story::get();
    // the deadman's cable, as the Bow lies at the start (it moves a few metres by the third settle)
    static CABLE: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
    let cable = CABLE.get_or_init(|| {
        deadman_cable(&super::bow::frame(super::bow::stage_pose(0))).iter().map(|q| q.truncate()).collect()
    });
    if polyline_dist(cable, p) < DEADMAN_CABLE_CLEAR {
        return true;
    }
    let (sa, ta) = st(p);
    if sa > -30.0 && sa < 665.0 && ta.abs() < scar_w(sa.clamp(0.0, 650.0)) + 3.0 {
        return true;
    }
    if river_dist(&river(), p).0 < GORGE_RIM_HW + super::terrain::RIM_STRAY + 2.0 || p.distance(crater()) < blowdown(p)
    {
        return true;
    }
    if roads.iter().any(|(hw, pts)| polyline_dist(pts, p) < hw + 2.0) || polyline_dist(patrol, p) < 2.5 {
        return true;
    }
    if s.yards.iter().any(|y| y.outside(p) < 2.0) {
        return true;
    }
    if s.thickets.iter().any(|b| inside(p, &b.outline))
        || s.cuts.iter().any(|b| inside(p, &b.outline) || in_patch(p, &b.outline))
    {
        return true;
    }
    if s.small.iter().any(|q| p.distance(v(q.at)) < clearing(p, q.clear_m)) {
        return true;
    }
    if s.wreckage.iter().any(|w| p.distance(v(w.at)) < 7.0) || s.fin_gouges.iter().any(|g| p.distance(v(*g)) < 7.0) {
        return true;
    }
    keep_clear.iter().any(|(a, b)| p.x > a.x - 3.0 && p.x < b.x + 3.0 && p.y > a.y - 3.0 && p.y < b.y + 3.0)
}

/// The deadman's winch (small place 20) over the ground at the tractor, its cable's end on the Bow (Bow-local: at the
/// stern, on the keel), and how far the trees stand off the cable.
pub const DEADMAN_WINCH: (f32, f32) = (2.6, 1.8);
pub const DEADMAN_STERN: Vec3 = Vec3::new(1.0, 0.0, 3.0);
pub const DEADMAN_CABLE_CLEAR: f32 = 3.5;

/// The deadman's winch cable (STORY_LAYOUT 7, small place 20): from the tractor's winch, toward the Bow, to the
/// stern's eye with the Bow in frame `bow`. Points every 2 m or so, the cable taut, but over the ground's rises (it
/// rides the Furrow's berm) at least 2.6 m up: nobody walks into it. (Art only: the cable does not collide.)
pub fn deadman_cable(bow: &Frame) -> Vec<Vec3> {
    let s = Story::get();
    let end = bow.p(DEADMAN_STERN);
    let d0 = v(s.deadman);
    let dir = (end.truncate() - d0).normalize_or_zero();
    let w = d0 + dir * DEADMAN_WINCH.0;
    let a = w.extend(ground(w.x, w.y) + DEADMAN_WINCH.1);
    let n = (a.truncate().distance(end.truncate()) / 2.0).ceil().max(1.0) as usize;
    (0..=n)
        .map(|k| {
            let q = a.lerp(end, k as f32 / n as f32);
            // (the ends as they are; between them over the ground's rises)
            if k == 0 || k == n { q } else { q.truncate().extend(q.z.max(ground(q.x, q.y) + 2.6)) }
        })
        .collect()
}

/// The forest in its five stands (STORY_LAYOUT 4): the old stand everywhere else (a jittered 9 m grid, thinned, with
/// clumps and glades), the planted rows of Blocks 4, 8 and 11, the Burn's snags. The thickets are the kit's pieces;
/// the cut blocks hold only stumps (art).
pub fn trees(keep_clear: &[(Vec2, Vec2)]) -> Vec<Tree> {
    let s = Story::get();
    let roads: Vec<(f32, Vec<Vec2>)> = s.roads.iter().map(|r| (r.width_m * 0.5, line(&r.line))).collect();
    let patrol = line(&s.patrol);
    let (x0, y0, x1, y1) = AREA;
    let on_map = |p: Vec2| p.x > x0 + 3.0 && p.y > y0 + 3.0 && p.x < x1 - 3.0 && p.y < y1 - 3.0;
    let row_of = |p: Vec2| s.rows.iter().position(|r| in_patch(p, &r.outline));
    let burnt = in_burn;
    let mut out = Vec::new();
    // the old stand and the Burn: a jittered grid
    let cell = s.old_cell_m;
    let (nx, ny) = (((x1 - x0) / cell) as i32, ((y1 - y0) / cell) as i32);
    for j in 0..ny {
        for i in 0..nx {
            let p = Vec2::new(
                x0 + (i as f32 + 0.15 + 0.7 * hash(i, j, 1)) * cell,
                y0 + (j as f32 + 0.15 + 0.7 * hash(i, j, 2)) * cell,
            );
            if !on_map(p) || row_of(p).is_some() || tree_free(p, keep_clear, &roads, &patrol) {
                continue;
            }
            let snag = burnt(p);
            // the Burn's snags stand thinner; the old stand has its clumps and glades
            let thin = if snag { 0.3 } else { 0.22 };
            if hash(i, j, 3) < thin || (!snag && patches(p, 46.0, 7) < 0.24) {
                continue;
            }
            let kind = if snag { TreeKind::Snag } else { TreeKind::Old };
            let snap_m = if snag { 0.0 } else { snapped(p, (hash(i, j, 5), hash(i, j, 6))) };
            out.push(Tree {
                at: p.extend(ground(p.x, p.y)),
                burnt: snag,
                kind,
                seed: hash(i, j, 4),
                row_deg: 0.0,
                snap_m,
            });
        }
    }
    // the rows: straight lines along each block's bearing, a few missing
    for (b, r) in s.rows.iter().enumerate() {
        let a = r.bearing_deg.to_radians();
        let (along, across) = (Vec2::from_angle(a), Vec2::from_angle(a + std::f32::consts::FRAC_PI_2));
        let (lo, hi) = r
            .outline
            .iter()
            .fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), &q| (lo.min(v(q)), hi.max(v(q))));
        let c = (lo + hi) * 0.5;
        let reach = (hi - lo).length() * 0.5 + 30.0;
        let (n_along, n_across) = ((reach / s.row_along_m) as i32, (reach / s.row_across_m) as i32);
        for k in -n_across..=n_across {
            for m in -n_along..=n_along {
                let h = |salt: u32| hash(k + 1000 * b as i32, m, salt);
                let p = c
                    + along * (m as f32 * s.row_along_m + 0.3 * (h(11) - 0.5))
                    + across * (k as f32 * s.row_across_m + 0.3 * (h(12) - 0.5));
                if !on_map(p) || row_of(p) != Some(b) || h(13) < 0.12 {
                    continue;
                }
                if burnt(p) || tree_free(p, keep_clear, &roads, &patrol) {
                    continue;
                }
                out.push(Tree {
                    at: p.extend(ground(p.x, p.y)),
                    burnt: false,
                    kind: TreeKind::Row,
                    seed: h(14),
                    row_deg: r.bearing_deg,
                    snap_m: snapped(p, (h(15), h(16))),
                });
            }
        }
    }
    out
}

/// The trunks' half widths and heights (old stand, burnt, planted row).
pub const TRUNK: (f32, f32) = (0.25, 11.0);
pub const BURNT_TRUNK: (f32, f32) = (0.22, 7.0);
pub const ROW_TRUNK: (f32, f32) = (0.14, 8.0);

fn forest(out: &mut Vec<Piece>, trees: &[Tree]) {
    let mut k = Kit::new(out, Frame::WORLD);
    for t in trees {
        let (r, h) = match t.kind {
            TreeKind::Old => TRUNK,
            TreeKind::Snag => BURNT_TRUNK,
            TreeKind::Row => ROW_TRUNK,
        };
        let h = if t.snap_m > 0.0 { t.snap_m } else { h };
        let role = if t.burnt { Role::BurntTrunk } else { Role::Trunk };
        k.bx((t.at.x - r, t.at.x + r), (t.at.y - r, t.at.y + r), (t.at.z - 0.6, t.at.z + h), role);
    }
}

/// The map's bounds: invisible walls round the play area and a ceiling.
fn bounds(out: &mut Vec<Piece>) {
    let (x0, y0, x1, y1) = AREA;
    let (lo, hi) = (KILL_Z - 10.0, CEILING + 1.0);
    let mut k = Kit::new(out, Frame::WORLD);
    k.bx((x0 - 2.0, x0), (y0 - 2.0, y1 + 2.0), (lo, hi), Role::Clip);
    k.bx((x1, x1 + 2.0), (y0 - 2.0, y1 + 2.0), (lo, hi), Role::Clip);
    k.bx((x0, x1), (y0 - 2.0, y0), (lo, hi), Role::Clip);
    k.bx((x0, x1), (y1, y1 + 2.0), (lo, hi), Role::Clip);
    k.bx((x0, x1), (y0, y1), (CEILING, CEILING + 1.0), Role::Clip);
}

/// Every piece off the wreck, the forest given.
pub fn pieces(out: &mut Vec<Piece>, trees: &[Tree]) {
    bridge_pieces(out);
    north_ridge(out);
    camp(out);
    pinewatch(out);
    sawmill(out);
    west_bank(out);
    south_woods(out);
    forest(out, trees);
    bounds(out);
}
