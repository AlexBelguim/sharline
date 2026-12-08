//! LANTERN REEF's kit: every built piece drawn exactly as its prism (so the art is the collision), painted by its
//! role and its district; the seabed's props (kelp, coral, the sea's surface) and the land beyond the bounds.

use crate::harbour::Paint;
use crate::harbour::mesh::ArtMesh;
use bevy::prelude::*;
use vetf_sim::maps::new_maps::lantern_reef::geom::{Prism, ngon};
use vetf_sim::maps::new_maps::lantern_reef::layout::{self, seabed_z};
use vetf_sim::maps::new_maps::lantern_reef::{Dist, Role, movers};

/// A piece's paint (the nearest of the shared palette; new ones are a coordinator request).
pub fn paint(role: Role, dist: Dist) -> Paint {
    use Role::*;
    match role {
        Sand => Paint::Sand,
        Reef => Paint::Shoal,
        Rock => Paint::Rock,
        Coral => Paint::Blossom,
        Plinth => match dist {
            Dist::Commons => Paint::QuayCap,
            Dist::Greenhouse => Paint::Apron,
            // the nodes' and bubbles' floors: the tubes' decks run onto them
            _ => Paint::Deck,
        },
        Glass | GlassRoof | LiftSleeve | WeakPanel => Paint::GlassClear,
        Deck => Paint::Deck,
        Stilt | Turbine | Machinery | SeaGate => Paint::SteelDark,
        Wall => match dist {
            Dist::Undercroft => Paint::Plinth,
            Dist::Archive => Paint::HouseCream,
            Dist::Ventworks | Dist::DryDock => Paint::Cladding,
            _ => Paint::Render,
        },
        Roof => Paint::Roof,
        Floor => match dist {
            Dist::Undercroft => Paint::ShedFloor,
            Dist::Bubbles => Paint::Wood,
            _ => Paint::Deck,
        },
        Ramp | Stair => Paint::Concrete,
        Railing | LiftCage | Gantry | Catwalk | Pipe | LiftCar | LiftRail | Tray => Paint::Steel,
        ShopWall => Paint::HouseCream,
        Promenade | PondRim => Paint::QuayCap,
        PondFloor => Paint::Shoal,
        Island => Paint::Grass,
        Bridge => Paint::Wood,
        Planter | GrowBed => Paint::LeafDark,
        TreeTrunk => Paint::Trunk,
        RackPost => Paint::RackBlue,
        Counter | Bench => Paint::Wood,
        Lockers | StairDoor | MuleHatch => Paint::Door,
        Drawers => Paint::WoodDark,
        Crates => Paint::Cardboard,
        CargoPod => Paint::Box(3),
        MembraneRack => Paint::RackOrange,
        Pelican | Capsule | MuleHold => Paint::ShipWhite,
        Cradle | Valve | Bell | LiftGate | SealDoor => Paint::CraneYellow,
        Saddle | AnchorBlock => Paint::Concrete,
        WreckHull => Paint::HullRed,
        MuleHull | MuleSail => Paint::HullBlue,
        Fill => Paint::Concrete,
    }
}

/// A builder palette paint (`builder.ron`) as the nearest cel paint.
pub fn builder_paint(name: &str) -> Paint {
    match name {
        "white" => Paint::HouseCream,
        "dark" => Paint::SteelDark,
        "brick" => Paint::Render,
        "wood" => Paint::Wood,
        "metal" => Paint::Steel,
        "sheet" => Paint::Cladding,
        "sand" => Paint::Sand,
        "sage" => Paint::LeafDark,
        "teal" => Paint::RackBlue,
        "coral" => Paint::Blossom,
        "accent" => Paint::CraneYellow,
        _ => Paint::Concrete,
    }
}

/// A built piece's paint: its builder paint, or by role and district.
pub fn piece_paint(p: &vetf_sim::maps::new_maps::lantern_reef::Piece) -> Paint {
    p.paint.as_deref().map_or_else(|| paint(p.role, p.dist), builder_paint)
}

/// Whether a flat face at `z` facing down sits on the sand, below the map or on the city's floor at z 4 (walls,
/// stairs, counters standing on it; the tubes' decks under it are thicker): never seen, not drawn.
fn hidden_bottom(z: f32) -> bool {
    z <= 0.01 || (z - layout::FLOOR).abs() < 1e-3
}

/// A prism as a closed solid: its top, its sides, its bottom (unless it sits on the sand).
pub fn prism(m: &mut ArtMesh, paint: Paint, p: &Prism) {
    let (lo, hi) = p.corners();
    let n = p.pts.len();
    let up = Vec3::new(-p.top.grad.x, -p.top.grad.y, 1.0);
    m.poly(paint, &hi, up);
    if !p.bottom.is_flat() || !hidden_bottom(p.bottom.z) {
        let down = Vec3::new(p.bottom.grad.x, p.bottom.grad.y, -1.0);
        m.poly(paint, &lo, down);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        // a wedge's thin edge has no side
        let (ti, tj) = (hi[i].z - lo[i].z > 1e-3, hi[j].z - lo[j].z > 1e-3);
        if !ti && !tj {
            continue;
        }
        let d = p.pts[j] - p.pts[i];
        let out = Vec3::new(d.y, -d.x, 0.0);
        match (ti, tj) {
            (true, true) => m.poly(paint, &[lo[i], lo[j], hi[j], hi[i]], out),
            (true, false) => m.poly(paint, &[lo[i], lo[j], hi[i]], out),
            _ => m.poly(paint, &[lo[i], lo[j], hi[j]], out),
        }
    }
}

/// A pressure-glass panel's frame: a mullion up each of its two ends (the middles of its short sides), ribs every
/// 4 m between, and a rail along its top.
pub fn glass_frame(m: &mut ArtMesh, p: &Prism) {
    let n = p.pts.len();
    if n < 4 {
        return;
    }
    // the two shortest sides are the panel's ends
    let mut sides: Vec<(f32, usize)> = (0..n).map(|i| (p.pts[i].distance(p.pts[(i + 1) % n]), i)).collect();
    sides.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mid = |i: usize| (p.pts[i] + p.pts[(i + 1) % n]) / 2.0;
    let (a, b) = (mid(sides[0].1), mid(sides[1].1));
    if a.distance(b) < 0.5 {
        return;
    }
    let (za, zb) = (p.top.at(a), p.top.at(b));
    // a long panel (a tube's wall) gets a rib every 4 m too
    let ribs = (a.distance(b) / 4.0).round().max(1.0) as usize;
    for k in 0..=ribs {
        let c = a.lerp(b, k as f32 / ribs as f32);
        m.frustum(Paint::SteelDark, c.extend(p.bottom.at(c)), c.extend(p.top.at(c)), 0.09, 0.09, 6);
    }
    m.frustum(Paint::SteelDark, a.extend(za), b.extend(zb), 0.07, 0.07, 6);
}

/// A tall thin strand of kelp: a tapering stack of octagon frusta, leaning a little.
fn kelp(m: &mut ArtMesh, base: Vec3, h: f32, seed: f32) {
    let lean = Vec3::new((seed * 7.1).sin(), (seed * 3.7).cos(), 0.0) * 0.06 * h;
    let segs = 4;
    for s in 0..segs {
        let (a, b) = (s as f32 / segs as f32, (s + 1) as f32 / segs as f32);
        let p0 = base + Vec3::Z * h * a + lean * a * a;
        let p1 = base + Vec3::Z * h * b + lean * b * b;
        let paint = if s % 2 == 0 { Paint::LeafDark } else { Paint::Leaf };
        m.frustum(paint, p0, p1, 0.35 * (1.0 - a * 0.6), 0.35 * (1.0 - b * 0.6), 5);
    }
}

/// A coral colony of about radius `r` on the ground at `base`, one of four kinds by `seed` (0..1): staghorn (forking
/// branches), brain (a low dome), table (a flat plate on a stalk), tube sponges (open-topped cylinders).
fn coral(m: &mut ArtMesh, base: Vec3, r: f32, seed: f32, paint: Paint) {
    let kind = (seed * 4.0) as u32 % 4;
    match kind {
        0 => {
            for b in 0..6 {
                let fb = b as f32;
                let a = (fb * 61.0 + seed * 360.0).to_radians();
                let out = Vec3::new(a.cos(), a.sin(), 0.0);
                let mid = base + out * r * 0.45 + Vec3::Z * r * (0.8 + hash(fb, seed) * 0.5);
                m.frustum(paint, base, mid, r * 0.16, r * 0.1, 5);
                for f in [-1.0, 1.0] {
                    let side = Vec3::new(-out.y, out.x, 0.0) * f * 0.35;
                    let tip = mid + (out * 0.5 + side) * r * 0.7 + Vec3::Z * r * 0.6;
                    m.frustum(paint, mid, tip, r * 0.1, r * 0.04, 5);
                }
            }
        }
        1 => {
            let rings = [(0.0, 1.0), (0.3, 0.92), (0.55, 0.72), (0.72, 0.42), (0.8, 0.0)];
            for w in rings.windows(2) {
                let (z0, r0) = w[0];
                let (z1, r1) = w[1];
                m.frustum(paint, base + Vec3::Z * z0 * r, base + Vec3::Z * z1 * r, r0 * r, r1 * r, 9);
            }
        }
        2 => {
            m.frustum(paint, base, base + Vec3::Z * r * 0.8, r * 0.2, r * 0.14, 6);
            m.frustum(paint, base + Vec3::Z * r * 0.8, base + Vec3::Z * r * 0.95, r * 0.9, r * 1.3, 10);
        }
        _ => {
            for t in 0..4 {
                let ft = t as f32;
                let a = (ft * 95.0 + seed * 200.0).to_radians();
                let p = base + Vec3::new(a.cos(), a.sin(), 0.0) * r * 0.45 * (t > 0) as u32 as f32;
                let h = r * (0.9 + hash(ft, seed) * 1.1);
                m.frustum(paint, p, p + Vec3::Z * h, r * 0.24, r * 0.3, 7);
                m.frustum(Paint::SteelDark, p + Vec3::Z * h, p + Vec3::Z * (h + 0.02), r * 0.2, r * 0.2, 7);
            }
        }
    }
}

/// The snorkel bells' dressing (the bell itself is the sim's ring of panels): a domed cap, bands and portholes, a
/// snorkel pipe up to a float near the surface, guy lines to anchor blocks.
fn bells(m: &mut ArtMesh) {
    let sea = vetf_sim::maps::new_maps::lantern_reef::data::ReefData::get().sea_z;
    for (i, &(x, y, z)) in layout::BELLS.iter().enumerate() {
        let c = Vec3::new(x, y, z);
        let r = layout::BELL_R + 0.3;
        let door = if i == 0 { 270.0_f32 } else { 90.0 };
        // the cap: a stepped dome over the roof
        let cap = [(6.3, r), (6.9, r * 0.86), (7.4, r * 0.62), (7.75, r * 0.3)];
        for w in cap.windows(2) {
            m.frustum(Paint::Brass, c + Vec3::Z * w[0].0, c + Vec3::Z * w[1].0, w[0].1, w[1].1, 12);
        }
        // bands round the body
        for bz in [0.9, 3.4, 5.7] {
            m.frustum(Paint::SteelDark, c + Vec3::Z * bz, c + Vec3::Z * (bz + 0.22), r + 0.12, r + 0.12, 12);
        }
        // portholes, lit from the air pocket inside (none over the door)
        for k in 0..6 {
            let a = (k as f32 * 60.0 + 30.0).to_radians();
            let off = ((k as f32 * 60.0 + 30.0) - door + 540.0).rem_euclid(360.0) - 180.0;
            if off.abs() < 40.0 {
                continue;
            }
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let p = c + Vec3::Z * 4.4 + out * (r - 0.05);
            m.frustum(Paint::SteelDark, p, p + out * 0.18, 0.55, 0.55, 8);
            m.frustum(Paint::Lamp, p + out * 0.18, p + out * 0.2, 0.38, 0.38, 8);
        }
        // the snorkel up to its float
        let top = c + Vec3::Z * 7.75;
        let float = Vec3::new(x + 1.0, y + 0.6, sea - 2.0);
        m.frustum(Paint::SteelDark, top, float, 0.22, 0.18, 6);
        m.frustum(Paint::CraneYellow, float, float + Vec3::Z * 1.2, 0.9, 0.7, 10);
        m.frustum(Paint::TailRed, float + Vec3::Z * 1.2, float + Vec3::Z * 1.6, 0.5, 0.2, 10);
        // guy lines to three anchor blocks
        for k in 0..3 {
            let a = (k as f32 * 120.0 + door + 60.0).to_radians();
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let anchor = c + out * (r + 3.2);
            m.frustum(Paint::Concrete, anchor, anchor + Vec3::Z * 0.7, 0.75, 0.6, 4);
            m.frustum(Paint::SteelDark, anchor + Vec3::Z * 0.6, c + out * r + Vec3::Z * 5.8, 0.05, 0.05, 4);
        }
    }
}

/// A tiny hash in 0..1 (stable: the same map every time).
fn hash(x: f32, y: f32) -> f32 {
    ((x * 12.9898 + y * 78.233).sin() * 43_758.547).fract().abs()
}

/// Whether a seabed point is clear of the city (the props do not grow through it).
fn clear(p: Vec2) -> bool {
    let c = layout::COMMONS.c;
    if p.distance(c) < 92.0 {
        return false;
    }
    let boxes = [layout::ARCHIVE, layout::WET_DOCK, layout::DRY_DOCK, layout::VENTWORKS, layout::CAPSULE_BAY];
    if boxes.iter().any(|b| p.x > b.r.0 - 4.0 && p.x < b.r.2 + 4.0 && p.y > b.r.1 - 4.0 && p.y < b.r.3 + 4.0) {
        return false;
    }
    let domes = [layout::GREENHOUSE].into_iter().chain(layout::BUBBLES).chain([layout::GALLERY_NODE]);
    let mut domes = domes;
    if domes.any(|d| p.distance(d.c) < d.tiers[0].0 + 4.0) {
        return false;
    }
    // the tubes' lines and the Pipe Road: kept clear by a margin round the city's main corridors
    let corridor = |a: Vec2, b: Vec2, w: f32| {
        let u = (b - a).normalize();
        let s = (p - a).dot(u).clamp(0.0, a.distance(b));
        (a + u * s).distance(p) < w
    };
    let lines = [
        (Vec2::new(300.0, 80.0), Vec2::new(300.0, 430.0)),
        (Vec2::new(160.0, 300.0), Vec2::new(238.0, 240.0)),
        (Vec2::new(362.0, 240.0), Vec2::new(420.0, 298.0)),
        (Vec2::new(335.0, 410.0), Vec2::new(446.0, 372.0)),
        (Vec2::new(200.0, 86.0), Vec2::new(420.0, 90.0)),
        (Vec2::new(420.0, 135.0), Vec2::new(215.0, 135.0)),
        (Vec2::new(215.0, 135.0), Vec2::new(200.5, 102.5)),
        (Vec2::new(420.0, 298.0), Vec2::new(530.0, 345.0)),
    ];
    let wreck = Vec2::new(layout::WRECK.0, layout::WRECK.1);
    !lines.iter().any(|(a, b)| corridor(*a, *b, 8.0)) && p.distance(wreck) > 34.0
}

/// The seabed's props: kelp forests in the west, coral heads on the reef, sea grass tufts on the sand.
pub fn props(m: &mut ArtMesh) {
    // kelp: dense in the west strip (the Kelp zones), thinner elsewhere
    let mut y = 6.0;
    while y < 476.0 {
        let mut x = 4.0;
        while x < layout::PLAY_X1 - 4.0 {
            let h = hash(x, y);
            let west = x < 90.0;
            let keep = if west { h < 0.55 } else { h < 0.035 };
            let p = Vec2::new(x + (hash(y, x) - 0.5) * 5.0, y + (hash(x + 1.0, y) - 0.5) * 5.0);
            if keep
                && clear(p)
                && !(p.x < 60.0 && ((p.y > 26.0 && p.y < 94.0) || (p.y > 386.0 && p.y < 448.0)) && hash(p.x, p.y) < 0.3)
            {
                let z = seabed_z(p.y);
                if p.y < layout::REEF_SLOPE.0 || p.y > layout::REEF_SLOPE.1 {
                    kelp(m, p.extend(z), 6.0 + h * 40.0 % 9.0, h);
                }
            }
            x += 6.0;
        }
        y += 6.0;
    }
    // coral heads on the reef's plateau and round the bommies
    for i in 0..140 {
        let fi = i as f32;
        let p = Vec2::new(8.0 + hash(fi, 1.0) * 560.0, layout::REEF_SLOPE.1 + 2.0 + hash(fi, 2.0) * 20.0);
        if !clear(p) {
            continue;
        }
        let z = layout::REEF_TOP;
        let r = 0.6 + hash(fi, 3.0) * 1.2;
        let paint = [Paint::Blossom, Paint::Brass, Paint::SignCoral, Paint::LinkGlow][i % 4];
        coral(m, p.extend(z - 0.1), r, hash(fi, 4.0), paint);
    }
    // kelp clusters over the whole field (the west strip is a forest; elsewhere stands of 6-14 strands every 30 m or
    // so), so the sand never runs bare to the fog
    let mut cy = 15.0;
    while cy < 470.0 {
        let mut cx = 95.0;
        while cx < layout::PLAY_X1 - 6.0 {
            let h = hash(cx * 0.37, cy * 0.91);
            let c = Vec2::new(cx + (hash(cy, cx) - 0.5) * 18.0, cy + (hash(cx + 3.0, cy) - 0.5) * 18.0);
            if h < 0.6 && clear(c) && (c.y < layout::REEF_SLOPE.0 || c.y > layout::REEF_SLOPE.1) {
                let n = 6 + (h * 100.0) as usize % 9;
                for k in 0..n {
                    let fk = k as f32;
                    let a = hash(c.x + fk, c.y) * std::f32::consts::TAU;
                    let r = 0.6 + hash(c.y + fk, c.x) * 4.5;
                    let p = c + Vec2::from_angle(a) * r;
                    if clear(p) {
                        kelp(m, p.extend(seabed_z(p.y)), 5.0 + hash(p.x, fk) * 11.0, hash(fk, p.y));
                    }
                }
            }
            cx += 30.0;
        }
        cy += 30.0;
    }
    // the edge: a ring of kelp and boulders over the map's west, south and east bounds and down the slopes, so the
    // square's edge is lost in it
    let edge_z = |d: f32| if d <= 0.0 { 0.0 } else { -5.0 * (d / 35.0).min(1.0) };
    let mut t = 0.0;
    while t < 480.0 + 600.0 + 480.0 {
        for band in 0..4 {
            let off = -8.0 + band as f32 * 8.0 + (hash(t, band as f32) - 0.5) * 6.0; // -11..+27 m outside
            let (p, side) = if t < 480.0 {
                (Vec2::new(-off, t), 0)
            } else if t < 1080.0 {
                (Vec2::new(t - 480.0, -off), 1)
            } else {
                (Vec2::new(layout::PLAY_X1 + 2.0 + off.max(-6.0) * 0.6, t - 1080.0), 2)
            };
            if side == 2 && off > 12.0 {
                continue;
            }
            let d = if side == 2 { 0.0 } else { off };
            let z =
                if d <= 0.0 { seabed_z(p.y) } else { edge_z(d) + if side == 0 { seabed_z(p.y) * 0.3 } else { 0.0 } };
            let h = hash(p.x, p.y);
            if (d <= 0.0 && !clear(p)) || (p.y > layout::REEF_SLOPE.0 && p.y < layout::REEF_SLOPE.1) {
                continue;
            }
            if h < 0.62 {
                kelp(m, p.extend(z), 7.0 + h * 14.0, h);
            } else if h < 0.8 {
                let r = 1.2 + hash(p.y, p.x) * 2.4;
                m.frustum(Paint::Rock, p.extend(z - 0.5), p.extend(z + r * 1.1), r, r * 0.5, 7);
            }
        }
        t += 3.2;
    }
    bells(m);
    // the carousels' frames, so the trays read as shelves on a paternoster: a chain loop either side of the trays,
    // the trays' path, and an axle beam between the posts at each turn
    let len = movers::tray_loop_len();
    for &(cx, cy) in &layout::RACKS {
        for sy in [-1.0, 1.0] {
            let y = cy + sy * 1.4;
            let n = 48;
            for i in 0..n {
                let (x0, z0) = movers::tray_point(len * i as f32 / n as f32);
                let (x1, z1) = movers::tray_point(len * (i + 1) as f32 / n as f32);
                let (a, b) = (Vec3::new(cx + x0, y, z0 - 0.1), Vec3::new(cx + x1, y, z1 - 0.1));
                m.frustum(Paint::SteelDark, a, b, 0.06, 0.06, 4);
            }
            for z in [movers::TRAY_LOW, movers::TRAY_HIGH] {
                m.frustum(Paint::Steel, Vec3::new(cx - 4.2, y, z - 0.1), Vec3::new(cx + 4.2, y, z - 0.1), 0.1, 0.1, 6);
            }
        }
    }
    for &(x, y, r) in &layout::BOMMIES {
        for k in 0..5 {
            let a = k as f32 * 72.0 + x;
            let p = Vec2::new(x, y) + Vec2::from_angle(a.to_radians()) * (r * 0.55 + 1.0);
            let z = seabed_z(p.y);
            coral(m, p.extend(z - 0.1), 0.9, hash(x + k as f32, y), [Paint::Blossom, Paint::Brass][k % 2]);
        }
    }
}

/// The deep floor round the map, past its slopes.
const DEEP: f32 = -14.0;

/// The sea's surface over the map (seen from below) and the land beyond the bounds: the sand running out, the
/// drop-off in the east, the reef's crest in the north.
pub fn beyond(m: &mut ArtMesh) {
    let sea = vetf_sim::maps::new_maps::lantern_reef::data::ReefData::get().sea_z;
    let (x0, y0, x1, y1) = (-400.0, -400.0, 1000.0, 880.0);
    m.poly(
        Paint::Water,
        &[Vec3::new(x0, y0, sea), Vec3::new(x1, y0, sea), Vec3::new(x1, y1, sea), Vec3::new(x0, y1, sea)],
        Vec3::NEG_Z,
    );
    // past the map's sand to the west and south the seabed falls away: a darkening sand slope (35 m, 5 m down), a rock
    // slope (35 m more, to 14 m down), then the deep floor; the east drops off its lip to 80 m down. No hard edge.
    let quad = |m: &mut ArtMesh, paint: Paint, q: [Vec3; 4]| {
        let n = (q[1] - q[0]).cross(q[3] - q[0]);
        let n = if n.z < 0.0 { -n } else { n };
        m.poly(paint, &q, n);
    };
    let bands = [(0.0, 0.0, 35.0, -5.0, Paint::Bark), (35.0, -5.0, 70.0, DEEP, Paint::Rock)];
    // west (following the reef's rise in the north-west) and south edges, in 10 m strips
    for &(d0, z0, d1, z1, paint) in &bands {
        let mut y = 0.0;
        while y < 480.0 {
            let (ya, yb) = (y, (y + 10.0_f32).min(480.0));
            let (sa, sb) = (seabed_z(ya), seabed_z(yb));
            let k = |s: f32, z: f32| if z == 0.0 { s } else { z + s * 0.3 };
            quad(
                m,
                paint,
                [
                    Vec3::new(-d0, ya, k(sa, z0)),
                    Vec3::new(-d0, yb, k(sb, z0)),
                    Vec3::new(-d1, yb, k(sb, z1)),
                    Vec3::new(-d1, ya, k(sa, z1)),
                ],
            );
            y += 10.0;
        }
        quad(
            m,
            paint,
            [Vec3::new(0.0, -d0, z0), Vec3::new(600.0, -d0, z0), Vec3::new(600.0, -d1, z1), Vec3::new(0.0, -d1, z1)],
        );
        // the south-west corner: a fan between the two
        for k in 0..6 {
            let (a0, a1) = ((180.0 + k as f32 * 15.0).to_radians(), (180.0 + (k + 1) as f32 * 15.0).to_radians());
            let p = |a: f32, d: f32, z: f32| Vec3::new(a.cos() * d, a.sin() * d, z);
            quad(m, paint, [p(a0, d0, z0), p(a1, d0, z0), p(a1, d1, z1), p(a0, d1, z1)]);
        }
    }
    let floor = |m: &mut ArtMesh, a: Vec2, b: Vec2, z: f32| {
        m.poly(
            Paint::Glass,
            &[Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)],
            Vec3::Z,
        );
    };
    floor(m, Vec2::new(x0, y0), Vec2::new(-70.0, 530.0), DEEP);
    floor(m, Vec2::new(-70.0, y0), Vec2::new(700.0, -70.0), DEEP);
    floor(m, Vec2::new(700.0, y0), Vec2::new(x1, y1), -80.0);
    // the drop-off: from the map's east edge (x 600) down to the deep, and its south-east corner
    quad(
        m,
        Paint::Rock,
        [
            Vec3::new(600.0, 0.0, 0.0),
            Vec3::new(700.0, 0.0, -80.0),
            Vec3::new(700.0, 480.0, -80.0),
            Vec3::new(600.0, 480.0, 0.0),
        ],
    );
    quad(
        m,
        Paint::Rock,
        [
            Vec3::new(600.0, 0.0, 0.0),
            Vec3::new(600.0, -70.0, DEEP),
            Vec3::new(700.0, -70.0, -80.0),
            Vec3::new(700.0, 0.0, -80.0),
        ],
    );
    // the reef's crest north of the bounds
    m.poly(
        Paint::Shoal,
        &[
            Vec3::new(-70.0, 480.0, layout::REEF_TOP),
            Vec3::new(600.0, 480.0, layout::REEF_TOP),
            Vec3::new(600.0, 520.0, 18.0),
            Vec3::new(-70.0, 520.0, 18.0),
        ],
        Vec3::new(0.0, -0.4, 1.0),
    );
    m.poly(
        Paint::Shoal,
        &[
            Vec3::new(x0, 520.0, 18.0),
            Vec3::new(600.0, 520.0, 18.0),
            Vec3::new(600.0, y1, 18.0),
            Vec3::new(x0, y1, 18.0),
        ],
        Vec3::Z,
    );
    // the reef wall: a ragged rise of rock stacks behind the crest in the north and past the kelp in the west, almost
    // to the surface, coral on their tops; from the city a silhouette in the water
    let mut stacks: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut x = -120.0;
    while x < 680.0 {
        let h = hash(x, 7.0);
        stacks.push((x + (h - 0.5) * 14.0, 528.0 + hash(x, 3.0) * 26.0, 12.0 + h * 10.0, 26.0 + hash(x, 5.0) * 16.0));
        x += 22.0;
    }
    let mut y = -60.0;
    while y < 520.0 {
        let h = hash(11.0, y);
        stacks.push((-70.0 - hash(y, 2.0) * 30.0, y + (h - 0.5) * 12.0, 11.0 + h * 9.0, 20.0 + hash(y, 9.0) * 18.0));
        y += 24.0;
    }
    for (i, &(x, y, r, h)) in stacks.iter().enumerate() {
        let c = Vec2::new(x, y);
        let base = if y > 480.0 { 18.0 } else { DEEP };
        let pts = ngon(c, r, 7, hash(x, y) * 50.0);
        let ring = |z: f32, k: f32| pts.iter().map(|p| (c + (*p - c) * k).extend(z)).collect::<Vec<Vec3>>();
        let (lo, mid, top) = (ring(base - 2.0, 1.0), ring(base + h * 0.6, 0.85), ring(base + h, 0.55));
        m.poly(Paint::Rock, &top, Vec3::Z);
        for (a, b) in [(&lo, &mid), (&mid, &top)] {
            for j in 0..pts.len() {
                let k = (j + 1) % pts.len();
                let d = pts[k] - pts[j];
                m.poly(Paint::Rock, &[a[j], a[k], b[k], b[j]], Vec3::new(d.y, -d.x, 0.4));
            }
        }
        for k in 0..3 {
            let a = (k as f32 * 120.0 + x).to_radians();
            let p = c + Vec2::from_angle(a) * r * 0.3;
            let paint = [Paint::Blossom, Paint::Brass, Paint::SignCoral, Paint::LinkGlow][(i + k) % 4];
            coral(m, p.extend(base + h - 0.2), 2.2, hash(x, k as f32), paint);
        }
    }
    // a few far rock stacks on the sand
    for (x, y, r, h) in [
        (-120.0, 120.0, 14.0, 22.0),
        (-90.0, 330.0, 10.0, 16.0),
        (180.0, -140.0, 16.0, 20.0),
        (460.0, -110.0, 12.0, 26.0),
    ] {
        let c = Vec2::new(x, y);
        let pts = ngon(c, r, 7, 10.0);
        let top: Vec<Vec3> = pts.iter().map(|p| p.extend(h)).collect();
        m.poly(Paint::Rock, &top, Vec3::Z);
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let d = b - a;
            m.poly(Paint::Rock, &[a.extend(DEEP), b.extend(DEEP), b.extend(h), a.extend(h)], Vec3::new(d.y, -d.x, 0.0));
        }
    }
}
