//! RIMEWELL's kit: each collision brush's role modelled in exactly its box (Harbour Yard's rule: what you see is what
//! you stand on and shoot at), the frames in its doors and windows, and the props that have no collision of their own
//! (zipline cables and masts, hand lines and their storm lamps, traverse and skiway flags, the turrets' mounts).

use super::{Tone, paint_for};
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, box_corners, design_box, hash01, to_design};
use bevy::math::Vec3;
use vetf_sim::level::Level;
use vetf_sim::maps::new_maps::rimewell::data::Data;
use vetf_sim::maps::new_maps::rimewell::ground as g;
use vetf_sim::maps::new_maps::rimewell::layout::{self, ArtOpening, Bldg, OpeningKind, Piece, RimeArt, Role};
use vetf_sim::movement::collision::Look;

/// How thick the snow caps on roofs are (drawn inside the roof's box).
const CAP: f32 = 0.12;

/// Builds the station: every piece, every opening's frame, and the props.
pub fn build(art: &RimeArt, level: &Level, m: &mut ArtMesh) {
    for p in &art.pieces {
        piece(m, p);
    }
    for o in &art.openings {
        opening(m, o);
    }
    ziplines(m, level);
    hand_lines(m);
    flags(m);
    turrets(m);
}

fn wall_paint(b: Bldg) -> Paint {
    match b {
        Bldg::DrillHouse | Bldg::Doghouse => paint_for(Tone::Derrick),
        Bldg::Module => paint_for(Tone::Module),
        Bldg::Tube => Paint::Steel,
        Bldg::PowerHall => paint_for(Tone::PowerBlue),
        Bldg::CatBarn => paint_for(Tone::BarnGreen),
        Bldg::MetHut => Paint::Box(3),
        Bldg::BalloonShed => Paint::Cladding,
        Bldg::Dome => paint_for(Tone::Radome),
        Bldg::Tower => Paint::Box(7),
        Bldg::Hangar => Paint::Steel,
        Bldg::Plane => paint_for(Tone::PlaneSilver),
        Bldg::Superstructure | Bldg::Bridge => paint_for(Tone::ShipWhite),
        Bldg::Hull => paint_for(Tone::ShipHull),
        Bldg::Platform => Paint::Concrete,
    }
}

fn roof_paint(b: Bldg) -> Paint {
    match b {
        Bldg::PowerHall => Paint::RoofTeal,
        Bldg::Plane => paint_for(Tone::PlaneSilver),
        Bldg::Hull | Bldg::Superstructure => Paint::Deck,
        Bldg::Bridge => paint_for(Tone::ShipWhite),
        _ => Paint::Roof,
    }
}

fn floor_paint(b: Bldg, look: Look) -> Paint {
    match (b, look) {
        (Bldg::Hull, _) => paint_for(Tone::ShipHull),
        (_, Look::Concrete) => Paint::Concrete,
        (_, Look::Metal) => Paint::Deck,
        _ => Paint::ShedFloor,
    }
}

/// A brush's own paint when its role has no better one.
fn look_paint(look: Look) -> Paint {
    match look {
        Look::Concrete => Paint::Concrete,
        Look::Snow => paint_for(Tone::Snow),
        Look::Ice => paint_for(Tone::IceFace),
        Look::Rock => paint_for(Tone::Rock),
        Look::Vehicle => Paint::Box(0),
        Look::Prop => Paint::Wood,
        Look::Roof => Paint::Roof,
        Look::Floor => Paint::ShedFloor,
        _ => Paint::Steel,
    }
}

/// A box whose top face is pulled in by `inset` on every side (blocks and boulders: a chunky bevel, never outside
/// the collision box).
fn tapered(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3, inset: f32) {
    let c = box_corners(a, b);
    let k = inset.min((b.x - a.x) * 0.3).min((b.y - a.y) * 0.3);
    let t = |p: Vec3, sx: f32, sy: f32| Vec3::new(p.x + sx * k, p.y + sy * k, p.z);
    m.hexa(
        paint,
        [c[0], c[1], c[2], c[3], t(c[4], 1.0, 1.0), t(c[5], -1.0, 1.0), t(c[6], -1.0, -1.0), t(c[7], 1.0, -1.0)],
    );
}

/// A rounded snow mound along the box's long axis (drifts and berms).
fn mound(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let (w, c) = if along_x { (b.y - a.y, (a.y + b.y) / 2.0) } else { (b.x - a.x, (a.x + b.x) / 2.0) };
    let h = w / 2.0;
    let profile = [
        (-h, a.z),
        (h, a.z),
        (h * 0.8, b.z - (b.z - a.z) * 0.35),
        (h * 0.35, b.z),
        (-h * 0.35, b.z),
        (-h * 0.8, b.z - (b.z - a.z) * 0.35),
    ];
    if along_x { m.extrude(paint, &profile, true, c, a.x, b.x) } else { m.extrude(paint, &profile, false, c, a.y, b.y) }
}

/// A slab with a snow cap: the roof's paint below, the cap's top `CAP` in snow.
fn capped(m: &mut ArtMesh, paint: Paint, a: Vec3, b: Vec3) {
    if b.z - a.z <= CAP * 1.5 {
        m.cuboid(paint_for(Tone::SnowCrest), a, b);
        return;
    }
    m.cuboid(paint, a, Vec3::new(b.x, b.y, b.z - CAP));
    m.cuboid(paint_for(Tone::SnowCrest), Vec3::new(a.x, a.y, b.z - CAP), b);
}

/// One brush, modelled in its box.
pub fn piece(m: &mut ArtMesh, p: &Piece) {
    let (a, b) = design_box(p.min, p.max);
    if let Some(rise) = p.ramp {
        let rise = to_design(rise);
        let paint = match p.role {
            Role::Roof(bl) => roof_paint(bl),
            Role::Wing => paint_for(Tone::PlaneSilver),
            Role::IceBlock => paint_for(Tone::IceFace),
            _ => Paint::Steel,
        };
        m.wedge(paint, a, b, rise);
        return;
    }
    let size = b - a;
    let mid = (a + b) / 2.0;
    match p.role {
        Role::Wall(bl) => m.cuboid(wall_paint(bl), a, b),
        Role::Roof(bl) => match bl {
            // the decks people walk on stay bare
            Bldg::Hull | Bldg::Superstructure | Bldg::Plane => m.cuboid(roof_paint(bl), a, b),
            _ => capped(m, roof_paint(bl), a, b),
        },
        Role::Floor(bl) => m.cuboid(floor_paint(bl, p.look), a, b),
        Role::Stair(_) => m.cuboid(Paint::Steel, a, b),
        Role::Landing(Bldg::Platform) => m.cuboid(Paint::Concrete, a, b),
        Role::Landing(_) => m.cuboid(Paint::Steel, a, b),
        Role::DrillBase => m.cuboid(Paint::Concrete, a, b),
        Role::DerrickLeg => m.cuboid(paint_for(Tone::Derrick), a, b),
        Role::Crown => {
            m.cuboid(paint_for(Tone::Derrick), a, b);
            derrick_braces(m, a, b);
            // the red beacon on the crown: art above the box, small
            m.prism(paint_for(Tone::Beacon), Vec3::new(mid.x, mid.y, b.z), Vec3::new(mid.x, mid.y, b.z + 0.8), 0.35, 8);
        }
        Role::MonkeyBoard => m.cuboid(Paint::Deck, a, b),
        Role::Drawworks => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 1.0));
            m.prism(
                Paint::Steel,
                Vec3::new(a.x + 0.6, mid.y, b.z - 0.5),
                Vec3::new(b.x - 0.6, mid.y, b.z - 0.5),
                0.48,
                12,
            );
        }
        Role::WellCap | Role::Console => m.cuboid(Paint::SteelDark, a, b),
        Role::PipeRack | Role::Catwalk | Role::Stilt => m.cuboid(Paint::Steel, a, b),
        Role::Berm | Role::Drift => mound(m, paint_for(Tone::Snow), a, b),
        Role::Generator => {
            m.cuboid(Paint::Olive, a, Vec3::new(b.x, b.y, b.z - 0.5));
            m.cuboid(Paint::OliveDark, Vec3::new(a.x, a.y, b.z - 0.5), b);
        }
        Role::Breaker => {
            m.cuboid(Paint::SteelDark, a, b);
            // the big lever on its face, toward the room
            let z = a.z + size.z * 0.6;
            m.bar(paint_for(Tone::Derrick), Vec3::new(b.x, mid.y, z), Vec3::new(b.x + 0.35, mid.y, z + 0.3), 0.08);
        }
        Role::Stack => {
            let r = size.x.min(size.y) / 2.0;
            m.prism(Paint::SteelDark, Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, b.z - 1.5), r, 10);
            m.prism(paint_for(Tone::Beacon), Vec3::new(mid.x, mid.y, b.z - 1.5), Vec3::new(mid.x, mid.y, b.z), r, 10);
        }
        Role::Tank(true) => {
            m.prism(Paint::Box(4), Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, b.z - 0.5), 5.6, 16);
            m.frustum(
                paint_for(Tone::SnowCrest),
                Vec3::new(mid.x, mid.y, b.z - 0.5),
                Vec3::new(mid.x, mid.y, b.z),
                5.6,
                4.6,
                16,
            );
        }
        Role::Tank(false) => {}
        Role::Snowcat => snowcat(m, a, b),
        Role::Workbench => {
            m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, b.y, b.z - 0.08));
            m.cuboid(Paint::Wood, Vec3::new(a.x, a.y, b.z - 0.08), b);
        }
        Role::Pallets => {
            m.cuboid(Paint::Wood, a, Vec3::new(b.x, b.y, a.z + 0.15));
            m.cuboid(Paint::Cardboard, Vec3::new(a.x, a.y, a.z + 0.15), b);
        }
        Role::Rack => m.cuboid(Paint::RackBlue, a, b),
        Role::Furniture => m.cuboid(Paint::WoodDark, a, b),
        Role::Railing => {
            m.cuboid(Paint::Steel, Vec3::new(a.x, a.y, b.z - 0.08), b);
            let along_x = size.x > size.y;
            let n = ((if along_x { size.x } else { size.y }) / 1.5).ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let (x, y) = if along_x {
                    (a.x + 0.04 + (size.x - 0.08) * t, mid.y)
                } else {
                    (mid.x, a.y + 0.04 + (size.y - 0.08) * t)
                };
                m.cuboid(Paint::Steel, Vec3::new(x - 0.04, y - 0.04, a.z), Vec3::new(x + 0.04, y + 0.04, b.z - 0.08));
            }
            m.cuboid(
                Paint::Steel,
                Vec3::new(a.x, a.y, a.z + size.z * 0.45),
                Vec3::new(b.x, b.y, a.z + size.z * 0.45 + 0.05),
            );
        }
        Role::Mast => {
            m.cuboid(Paint::Steel, a, b);
            m.prism(paint_for(Tone::Lamp), Vec3::new(mid.x, mid.y, b.z), Vec3::new(mid.x, mid.y, b.z + 0.5), 0.3, 8);
        }
        Role::Dish => {
            m.prism(Paint::SteelDark, Vec3::new(mid.x, mid.y, a.z), Vec3::new(mid.x, mid.y, a.z + 0.5), 0.4, 8);
            m.frustum(
                paint_for(Tone::Radome),
                Vec3::new(mid.x, mid.y, a.z + 0.5),
                Vec3::new(mid.x, mid.y, b.z),
                0.3,
                size.x.min(size.y) / 2.0,
                16,
            );
        }
        Role::DomeShell => {
            // the round shell is drawn once, round the widest of its three stepped boxes
            if size.x > 14.0 {
                radome(m, a, b);
            }
        }
        Role::Hut => {
            m.cuboid(Paint::Box(3), a, Vec3::new(b.x, b.y, b.z - 0.3));
            capped(m, Paint::Roof, Vec3::new(a.x, a.y, b.z - 0.3), b);
        }
        Role::HangarDoor => {
            m.cuboid(Paint::RollerDoor, a, b);
        }
        Role::Tug => {
            m.cuboid(paint_for(Tone::Derrick), a, Vec3::new(b.x, b.y, a.z + size.z * 0.6));
            m.cuboid(Paint::SteelDark, Vec3::new(a.x + size.x * 0.5, a.y, a.z + size.z * 0.6), b);
        }
        Role::Bladder => {
            let profile =
                [(-size.y / 2.0, a.z), (size.y / 2.0, a.z), (size.y / 2.0 - 0.3, b.z), (-size.y / 2.0 + 0.3, b.z)];
            m.extrude(Paint::OliveDark, &profile, true, mid.y, a.x, b.x);
        }
        Role::Wing => {
            // the orange tip on the free end
            let tip = 2.0f32.min(size.y * 0.3);
            m.cuboid(paint_for(Tone::PlaneSilver), a, Vec3::new(b.x, b.y - tip, b.z));
            m.cuboid(paint_for(Tone::PlaneOrange), Vec3::new(a.x, b.y - tip, a.z), b);
        }
        Role::Engine => {
            let r = size.y.min(size.z) / 2.0;
            m.prism(Paint::SteelDark, Vec3::new(a.x, mid.y, mid.z), Vec3::new(b.x, mid.y, mid.z), r, 12);
        }
        Role::Nose => {
            // narrowing toward the east, its windscreen dark
            let c = box_corners(a, b);
            let k = size.y * 0.25;
            let tz = size.z * 0.3;
            let top =
                [c[4], Vec3::new(c[5].x, c[5].y + k, c[5].z - tz), Vec3::new(c[6].x, c[6].y - k, c[6].z - tz), c[7]];
            let low = [c[0], Vec3::new(c[1].x, c[1].y + k, c[1].z), Vec3::new(c[2].x, c[2].y - k, c[2].z), c[3]];
            m.hexa(paint_for(Tone::PlaneSilver), [low[0], low[1], low[2], low[3], top[0], top[1], top[2], top[3]]);
        }
        Role::TailCone => m.cuboid(paint_for(Tone::PlaneSilver), a, b),
        Role::Fin => m.cuboid(paint_for(Tone::PlaneOrange), a, b),
        Role::HatchCover => capped(m, Paint::Box(7), a, b),
        Role::Bulwark => m.cuboid(paint_for(Tone::ShipHull), a, b),
        Role::Bow => {
            let c = box_corners(a, b);
            let k = size.y * 0.38;
            let pull = |p: Vec3| Vec3::new(p.x, if p.y > mid.y { p.y - k } else { p.y + k }, p.z);
            m.hexa(paint_for(Tone::ShipHull), [c[0], pull(c[1]), pull(c[2]), c[3], c[4], pull(c[5]), pull(c[6]), c[7]]);
        }
        Role::DeckCrane => {
            m.cuboid(Paint::CraneYellow, a, b);
            m.bar(
                Paint::CraneYellow,
                Vec3::new(mid.x, mid.y, b.z - 0.3),
                Vec3::new(mid.x + 6.0, mid.y, b.z + 2.0),
                0.3,
            );
        }
        Role::IceBlock => {
            let j = 0.25 + 0.35 * hash01(a.x, a.y, 3);
            tapered(m, paint_for(Tone::IceFace), a, b, j);
        }
        Role::Boulder => tapered(m, paint_for(Tone::Rock), a, b, 0.4 + 0.3 * hash01(a.x, a.y, 5)),
        #[allow(unreachable_patterns)]
        _ => m.cuboid(look_paint(p.look), a, b),
    }
}

/// The derrick's lattice: X braces on its four faces from the drill house's roof to the crown.
fn derrick_braces(m: &mut ArtMesh, a: Vec3, _b: Vec3) {
    let d = layout::DRILL_ROOF.1;
    let top = layout::DERRICK_TOP;
    let (x0, y0, x1, y1) = (a.x + 0.4, a.y + 0.4, _b.x - 0.4, _b.y - 0.4);
    let bays = 4;
    let paint = paint_for(Tone::Derrick);
    for k in 0..bays {
        let z0 = d + (top - d) * k as f32 / bays as f32;
        let z1 = d + (top - d) * (k + 1) as f32 / bays as f32;
        for (p, q) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
            let (p0, q0) = (Vec3::new(p.0, p.1, z0), Vec3::new(q.0, q.1, z1));
            m.bar(paint, p0, q0, 0.22);
            m.bar(paint, Vec3::new(q.0, q.1, z0 + 0.4), Vec3::new(p.0, p.1, z1 - 0.4), 0.22);
            m.bar(paint, Vec3::new(p.0, p.1, z1 - 0.2), Vec3::new(q.0, q.1, z1 - 0.2), 0.18);
        }
    }
}

/// The radome: a cream sphere's cap with a coral band, over the stepped boxes.
fn radome(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let c = Vec3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, a.z);
    let r = (b.x - a.x) / 2.0 + 0.4;
    let h = b.z + 5.5 - a.z;
    let rings = 6;
    let mut prev = (a.z, r);
    for i in 1..=rings {
        let t = i as f32 / rings as f32;
        let ang = t * std::f32::consts::FRAC_PI_2;
        let (z, rr) = (a.z + h * ang.sin(), r * ang.cos());
        let paint = if i == 1 { paint_for(Tone::RadomeBand) } else { paint_for(Tone::Radome) };
        m.frustum(paint, Vec3::new(c.x, c.y, prev.0), Vec3::new(c.x, c.y, z), prev.1, rr.max(0.0), 20);
        prev = (z, rr);
    }
}

fn snowcat(m: &mut ArtMesh, a: Vec3, b: Vec3) {
    let along_x = b.x - a.x >= b.y - a.y;
    let tw = 0.7;
    let red = Paint::Box(0);
    if along_x {
        m.cuboid(Paint::SteelDark, a, Vec3::new(b.x, a.y + tw, a.z + 1.0));
        m.cuboid(Paint::SteelDark, Vec3::new(a.x, b.y - tw, a.z), Vec3::new(b.x, b.y, a.z + 1.0));
        m.cuboid(red, Vec3::new(a.x, a.y + tw, a.z + 0.4), Vec3::new(b.x, b.y - tw, a.z + 1.8));
        m.cuboid(red, Vec3::new(a.x + (b.x - a.x) * 0.45, a.y + tw, a.z + 1.8), Vec3::new(b.x, b.y - tw, b.z));
    } else {
        m.cuboid(Paint::SteelDark, a, Vec3::new(a.x + tw, b.y, a.z + 1.0));
        m.cuboid(Paint::SteelDark, Vec3::new(b.x - tw, a.y, a.z), Vec3::new(b.x, b.y, a.z + 1.0));
        m.cuboid(red, Vec3::new(a.x + tw, a.y, a.z + 0.4), Vec3::new(b.x - tw, b.y, a.z + 1.8));
        m.cuboid(red, Vec3::new(a.x + tw, a.y + (b.y - a.y) * 0.45, a.z + 1.8), Vec3::new(b.x - tw, b.y, b.z));
    }
}

/// A door's or window's frame in its hole (and a window's glass).
pub fn opening(m: &mut ArtMesh, o: &ArtOpening) {
    let (a, b) = design_box(o.min, o.max);
    let wall_along_y = b.x - a.x < b.y - a.y;
    let f = 0.08;
    let out = 0.03;
    // the frame's bars, as boxes in the wall's own axes: `s` along the wall, `t` across it
    let (s0, s1, t0, t1) =
        if wall_along_y { (a.y, b.y, a.x - out, b.x + out) } else { (a.x, b.x, a.y - out, b.y + out) };
    let bx = |s0: f32, s1: f32, z0: f32, z1: f32, t0: f32, t1: f32| {
        if wall_along_y {
            (Vec3::new(t0, s0, z0), Vec3::new(t1, s1, z1))
        } else {
            (Vec3::new(s0, t0, z0), Vec3::new(s1, t1, z1))
        }
    };
    let frame = Paint::WindowFrame;
    let mut bar = |s0: f32, s1: f32, z0: f32, z1: f32| {
        let (p, q) = bx(s0, s1, z0, z1, t0, t1);
        m.cuboid(frame, p, q);
    };
    bar(s0, s0 + f, a.z, b.z);
    bar(s1 - f, s1, a.z, b.z);
    bar(s0 + f, s1 - f, b.z - f, b.z);
    if o.kind == OpeningKind::Window {
        bar(s0 + f, s1 - f, a.z, a.z + f);
        let tm = if wall_along_y { (a.x + b.x) / 2.0 } else { (a.y + b.y) / 2.0 };
        let (p, q) = bx(s0 + f, s1 - f, a.z + f, b.z - f, tm - 0.02, tm + 0.02);
        m.cuboid(Paint::GlassClear, p, q);
    }
}

/// The zipline cables (no collision) and a mast at each anchor.
fn ziplines(m: &mut ArtMesh, level: &Level) {
    for z in &level.ziplines {
        let (a, b) = (to_design(z.a), to_design(z.b));
        m.bar(Paint::SteelDark, a, b, 0.05);
        for p in [a, b] {
            let dir = (b - a).normalize();
            let dir = if p == b { -dir } else { dir };
            // the mast stands just behind the anchor, its arm over the cable's end
            let base = Vec3::new(p.x - dir.x * 0.6, p.y - dir.y * 0.6, p.z - 2.8);
            m.cuboid(
                Paint::Steel,
                base - Vec3::new(0.12, 0.12, 0.0),
                Vec3::new(base.x + 0.12, base.y + 0.12, p.z + 0.7),
            );
            m.bar(Paint::Steel, Vec3::new(base.x, base.y, p.z + 0.5), p + Vec3::Z * 0.05, 0.1);
        }
    }
}

/// The hand lines between the buildings (MAP.md 7.1): posts every 10 m, a rope at chest height, a storm lamp on
/// every second post.
fn hand_lines(m: &mut ArtMesh) {
    for line in layout::HAND_LINES {
        let mut prev: Option<Vec3> = None;
        for w in line.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let len = (x1 - x0).hypot(y1 - y0);
            let n = (len / 10.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                if i == 0 && prev.is_some() {
                    continue;
                }
                let t = i as f32 / n as f32;
                let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                let z = g::height(x, y);
                let top = Vec3::new(x, y, z + 1.5);
                m.cuboid(Paint::Wood, Vec3::new(x - 0.05, y - 0.05, z - 0.2), Vec3::new(x + 0.05, y + 0.05, z + 1.5));
                if (i + (prev.is_some() as usize)) % 2 == 0 {
                    m.prism(paint_for(Tone::Lamp), top, top + Vec3::Z * 0.25, 0.1, 6);
                }
                let rope = Vec3::new(x, y, z + 1.2);
                if let Some(p) = prev {
                    m.bar(Paint::CraneYellow, p, rope, 0.03);
                }
                prev = Some(rope);
            }
        }
    }
}

/// Red flags along the traverse road and the skiway.
fn flags(m: &mut ArtMesh) {
    let flag = |m: &mut ArtMesh, x: f32, y: f32| {
        let z = g::height(x, y);
        m.cuboid(Paint::Bark, Vec3::new(x - 0.03, y - 0.03, z - 0.2), Vec3::new(x + 0.03, y + 0.03, z + 2.4));
        m.cuboid(
            paint_for(Tone::Beacon),
            Vec3::new(x + 0.03, y - 0.01, z + 1.9),
            Vec3::new(x + 0.6, y + 0.01, z + 2.35),
        );
    };
    let road = &g::ROAD;
    for w in road.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let len = (x1 - x0).hypot(y1 - y0);
        let (nx, ny) = (-(y1 - y0) / len, (x1 - x0) / len);
        let n = (len / 30.0).floor() as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (fx, fy) = (x + nx * (g::ROAD_W / 2.0 + 1.5) * side, y + ny * (g::ROAD_W / 2.0 + 1.5) * side);
            if g::crevasse_depth(fx, fy).is_none() {
                flag(m, fx, fy);
            }
        }
    }
    let mut y = 150.0;
    while y < 630.0 {
        flag(m, 757.0, y);
        flag(m, 803.0, y);
        y += 40.0;
    }
}

/// The station turrets' mounts (PICKET), facing their arcs. Asleep, they look the same: the turret entities that
/// read station power are a request for the coordinator.
fn turrets(m: &mut ArtMesh) {
    for t in &Data::embedded().features.turrets {
        let (x, y, z) = t.at;
        let base = Vec3::new(x, y, z);
        m.prism(Paint::SteelDark, base, base + Vec3::Z * 1.1, 0.3, 8);
        let head = base + Vec3::Z * 1.1;
        m.cuboid(Paint::Olive, head + Vec3::new(-0.4, -0.4, 0.0), head + Vec3::new(0.4, 0.4, 0.5));
        let yaw = t.yaw_deg.to_radians();
        let f = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let muzzle = head + Vec3::Z * 0.25 + f * 1.2;
        m.bar(Paint::SteelDark, head + Vec3::Z * 0.25 + f * 0.35, muzzle, 0.12);
        m.prism(paint_for(Tone::Beacon), head + Vec3::Z * 0.5, head + Vec3::Z * 0.62, 0.1, 6);
    }
}
