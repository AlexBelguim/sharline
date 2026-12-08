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
        m.frustum(paint, p.extend(z - 0.2), p.extend(z + r * 1.4), r, r * 0.4, 6);
    }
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
            m.frustum([Paint::Blossom, Paint::Brass][k % 2], p.extend(z - 0.2), p.extend(z + 1.2), 0.7, 0.3, 6);
        }
    }
}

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
    // the sand beyond (west, south), past the map's own sand
    let sand = |m: &mut ArtMesh, a: Vec2, b: Vec2, z: f32| {
        m.poly(
            Paint::Sand,
            &[Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)],
            Vec3::Z,
        );
    };
    sand(m, Vec2::new(x0, y0), Vec2::new(0.0, 430.0), 0.0);
    sand(m, Vec2::new(0.0, y0), Vec2::new(600.0, 0.0), 0.0);
    // the drop-off: from the map's east edge (x 600) down to the deep
    m.poly(
        Paint::Rock,
        &[
            Vec3::new(600.0, y0, 0.0),
            Vec3::new(700.0, y0, -80.0),
            Vec3::new(700.0, 480.0, -80.0),
            Vec3::new(600.0, 480.0, 0.0),
        ],
        Vec3::new(-0.6, 0.0, 0.8),
    );
    // the reef's crest north of the bounds
    m.poly(
        Paint::Shoal,
        &[
            Vec3::new(x0, 480.0, layout::REEF_TOP),
            Vec3::new(600.0, 480.0, layout::REEF_TOP),
            Vec3::new(600.0, 520.0, 18.0),
            Vec3::new(x0, 520.0, 18.0),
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
    // the west's reef ends where the map's sand starts
    m.poly(
        Paint::Shoal,
        &[
            Vec3::new(x0, 430.0, 0.0),
            Vec3::new(0.0, 430.0, 0.0),
            Vec3::new(0.0, 480.0, layout::REEF_TOP),
            Vec3::new(x0, 480.0, layout::REEF_TOP),
        ],
        Vec3::new(0.0, -0.3, 1.0),
    );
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
            m.poly(Paint::Rock, &[a.extend(0.0), b.extend(0.0), b.extend(h), a.extend(h)], Vec3::new(d.y, -d.x, 0.0));
        }
    }
}
