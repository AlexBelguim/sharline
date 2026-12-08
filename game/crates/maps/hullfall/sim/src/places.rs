//! HULLFALL's places off the wreck (MAP.md 5.8-5.14), blocked out: the bridges over the gorge, the Recovery Camp, the
//! Fire Lookout, the Ridge Mast, Pinewatch, the Sawmill, the Lifeboat, the Ranger Post, the Logging Landing, the
//! Supply Dish and the strays; the forest; the map's bounds.

use super::geom::{Frame, Rise};
use super::kit::{Kit, Piece, Role, hole};
use super::layout::*;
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

/// Furniture in a cabin built by [`cabin`] in the same frame (floor top +0.2).
pub fn furnish(k: &mut Kit, rooms: Rooms) {
    let f = 0.2;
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
    furnish(&mut k, Rooms::Office);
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
    // light towers, gensets, the bowser, cable reels
    for (x, y) in [(-25.0, -10.0), (15.0, 15.0), (20.0, -15.0)] {
        k.bx((x - 0.8, x + 0.8), (y - 0.8, y + 0.8), (0.0, 9.0), Role::Lattice);
    }
    for (x, y) in [(-5.0, -6.0), (8.0, 4.0)] {
        k.bx((x - 1.6, x + 1.6), (y - 0.7, y + 0.7), (-0.3, 1.6), Role::Machinery);
    }
    k.bx((10.0, 18.0), (-6.0, -3.6), (-0.3, 2.8), Role::Vehicle);
    for (x, y) in [(-14.0, 2.0), (2.0, -12.0)] {
        k.bx((x - 1.0, x + 1.0), (y - 1.0, y + 1.0), (-0.3, 1.5), Role::Machinery);
    }
    // the crawler depot: a concrete apron
    k.bx((22.0, 40.0), (-30.0, -14.0), (-0.6, 0.05), Role::Concrete);
}

/// Pinewatch: six timber cabins, the clinic, the store, the water tower and a hull plate through a cabin.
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
        cabin(&mut k, 8.0, 6.0, 3.2, Role::Timber);
        furnish(&mut k, Rooms::Home);
    }
    let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(8.0, -16.0), 10.0));
    cabin(&mut k, 12.0, 8.0, 3.6, Role::Timber);
    furnish(&mut k, Rooms::Clinic);
    let mut k = Kit::new(out, at(PINEWATCH + Vec2::new(14.0, 42.0), -5.0));
    cabin(&mut k, 12.0, 8.0, 3.6, Role::Timber);
    furnish(&mut k, Rooms::Store);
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

fn sawmill(out: &mut Vec<Piece>) {
    let f = at(SAWMILL, 15.0);
    let mut k = Kit::new(out, f);
    k.bx((-10.0, 10.0), (-6.0, 6.0), (-0.5, 0.15), Role::Concrete);
    for (x, y) in [(-10.0, -6.0), (9.6, -6.0), (-10.0, 5.6), (9.6, 5.6), (-0.2, -6.0), (-0.2, 5.6)] {
        k.bx((x, x + 0.4), (y, y + 0.4), (0.15, 6.0), Role::Timber);
    }
    k.bx((-10.5, 10.5), (-6.5, 6.5), (6.0, 6.4), Role::Roof);
    k.bx((-6.0, 6.0), (-1.0, 1.0), (0.15, 1.1), Role::Machinery);
    // log decks: big, bullet-proof cover
    for (x, y) in [(-14.0, 16.0), (2.0, 18.0), (16.0, 14.0)] {
        k.bx((x - 5.0, x + 5.0), (y - 2.0, y + 2.0), (-0.3, 2.8), Role::Logs);
    }
    // the conveyor
    k.bx((10.0, 22.0), (-1.0, 1.0), (0.0, 2.2), Role::Machinery);
}

fn west_bank(out: &mut Vec<Piece>) {
    // the Ranger Post: a cabin, a radio mast and a lookout deck at +4 with its stair
    let f = at(RANGER, 20.0);
    let mut k = Kit::new(out, f);
    cabin(&mut k, 8.0, 6.0, 3.0, Role::Timber);
    furnish(&mut k, Rooms::Office);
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
    // the logging crew's hut: a gabled cabin with a porch facing the landing, a woodpile on its back wall, fuel
    // drums and a chopping block beside it
    let mut k = Kit::new(out, at(LANDING + Vec2::new(-20.0, 15.0), 60.0));
    cabin(&mut k, 7.0, 5.0, 3.0, Role::Timber);
    furnish(&mut k, Rooms::Office);
    k.wedge((-3.8, 3.8), (-2.8, 0.0), 3.3, 4.6, Rise::PosY, Role::Roof);
    k.wedge((-3.8, 3.8), (0.0, 2.8), 3.3, 4.6, Rise::NegY, Role::Roof);
    k.bx((-3.5, 3.5), (-4.7, -2.5), (-0.8, 0.2), Role::Floor);
    for x in [-3.3, 3.0] {
        k.bx((x, x + 0.3), (-4.65, -4.35), (0.2, 2.85), Role::Timber);
    }
    k.bx((-3.8, 3.8), (-5.0, -2.5), (2.85, 3.0), Role::Roof);
    k.bx((-2.5, -0.5), (-4.3, -3.9), (0.2, 0.65), Role::Timber);
    k.bx((-3.0, 3.0), (2.9, 3.9), (-0.3, 1.2), Role::Logs);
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
    // the cargo pod in the pines north of the scar
    block(out, POD_STRAY, 35.0, Vec3::new(6.0, 2.4, 2.6), Role::Pod);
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

/// A tree: where it stands (design x, y, ground z), and whether it burnt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub at: Vec3,
    pub burnt: bool,
    /// 0..1, for the art's size and shade.
    pub seed: f32,
}

/// The forest: a jittered grid, kept off the scar, the gorge, the crater, the roads, the places and the drop zones.
pub fn trees(keep_clear: &[(Vec2, Vec2)]) -> Vec<Tree> {
    let cell = 9.0;
    let r = river();
    let roads = roads();
    let c = crater();
    let flats = [
        (CAMP, 48.0),
        (PINEWATCH, 52.0),
        (SAWMILL, 34.0),
        (LIFEBOAT, 9.0),
        (RANGER, 18.0),
        (LANDING, 34.0),
        (DISH, 10.0),
        (LOOKOUT, 10.0),
        (MAST, 8.0),
        (Z4_SPUR, 6.0),
        (POD_STRAY, 5.0),
        (FIN_STRAY, 7.0),
    ];
    let mut out = Vec::new();
    let (x0, y0, x1, y1) = AREA;
    let (nx, ny) = (((x1 - x0) / cell) as i32, ((y1 - y0) / cell) as i32);
    for j in 0..ny {
        for i in 0..nx {
            let p = Vec2::new(
                x0 + (i as f32 + 0.15 + 0.7 * hash(i, j, 1)) * cell,
                y0 + (j as f32 + 0.15 + 0.7 * hash(i, j, 2)) * cell,
            );
            if p.x < 3.0 || p.y < 3.0 || p.x > x1 - 3.0 || p.y > y1 - 3.0 || hash(i, j, 3) < 0.22 {
                continue;
            }
            let (s, t) = st(p);
            if s > -30.0 && s < 665.0 && t.abs() < scar_w(s.clamp(0.0, 650.0)) + 3.0 {
                continue;
            }
            if river_dist(&r, p).0 < GORGE_RIM_HW + 2.5 || p.distance(c) < CRATER_OUT_R + 2.0 {
                continue;
            }
            if roads.iter().any(|(_, pts)| polyline_dist(pts, p) < ROAD_HW + 2.0) {
                continue;
            }
            if flats.iter().any(|(q, rr)| p.distance(*q) < *rr) {
                continue;
            }
            if keep_clear.iter().any(|(a, b)| p.x > a.x - 3.0 && p.x < b.x + 3.0 && p.y > a.y - 3.0 && p.y < b.y + 3.0)
            {
                continue;
            }
            let burnt = s > 95.0 && s < 260.0 && t.abs() < scar_w(s) + 45.0;
            out.push(Tree { at: p.extend(ground(p.x, p.y)), burnt, seed: hash(i, j, 4) });
        }
    }
    out
}

/// The trunks' half widths and heights (live, burnt).
pub const TRUNK: (f32, f32) = (0.25, 11.0);
pub const BURNT_TRUNK: (f32, f32) = (0.22, 7.0);

fn forest(out: &mut Vec<Piece>, trees: &[Tree]) {
    let mut k = Kit::new(out, Frame::WORLD);
    for t in trees {
        let (r, h) = if t.burnt { BURNT_TRUNK } else { TRUNK };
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
