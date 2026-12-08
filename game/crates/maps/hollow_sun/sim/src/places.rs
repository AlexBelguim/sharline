//! HOLLOW SUN's places (MAP.md section 4), first pass: the hot zone (the dam, the Turbine Hall and its galleries, the
//! Riser, the Core Hall with its control gallery and the Cask Vault, the intake shaft, the Crest Stair), the Overlook
//! and the Abutment Stair, Swallow Row, the two tram stations, the Shelf with Haul Camp, the Cliff Lift's stops and
//! the Overland Terminal, the Uplink, the Swing Bridge, the Drain Adit, the floor's cover, and the ziplines; then the
//! fill pass's pieces from the RON ([`fill_prisms`]): the mesa places, furniture, cover on the routes.
//!
//! Positions on the gorge's walls are found from the ground (the ledges' real edges), so a change to the terrain's
//! numbers moves them with it; the tests walk them.

use super::geo::{Prism, gorge_point};
use super::layout::{Kit, Role};
use super::movers::{self, GALLERY_DOOR, TRAM_Y, VAULT_DOOR};
use super::terrain::{self, LEDGE_E, LEDGE_W, LIFT_TRACK, LIFT_Y};
use crate::maps::Rect;
use glam::{Vec2, Vec3};

/// The dam's crest line (its middle), west to east; the crest is [`CREST_W`] wide at z [`CREST_Z`].
pub const DAM_CREST: [Vec2; 4] =
    [Vec2::new(462.0, 724.0), Vec2::new(500.0, 742.0), Vec2::new(590.0, 742.0), Vec2::new(632.0, 726.0)];
pub const CREST_W: f32 = 10.0;
pub const CREST_Z: f32 = 60.0;
/// The dam's downstream face falls 1.5 m a metre (56 degrees: not walkable).
pub const FACE_SLOPE: f32 = 1.5;

/// The Turbine Hall (plan) and its floor; the stairwells down to the galleries (west, east).
pub const HALL: [f32; 4] = [504.0, 672.0, 600.0, 700.0];
pub const HALL_FLOOR: f32 = 2.0;
pub const HALL_ROOF: f32 = 20.0;
pub const WELLS: [[f32; 4]; 2] = [[510.0, 678.0, 522.0, 681.0], [580.0, 690.0, 592.0, 693.6]];
pub const GALLERY_FLOOR: f32 = -6.0;

/// The Core Hall's control gallery (the balcony at 40) and the fusion ring's middle.
pub const BALCONY: [f32; 4] = [700.0, 709.5, 712.0, 744.0];
pub const RING: Vec2 = Vec2::new(738.0, 720.0);

/// The ziplines (MAP.md 5.4): the high end (design x, y), the launch deck's height there, the low end, and the low
/// end's floor (None: the ground there). A rider hangs 2 m under the cable and the ride ends where the body touches
/// anything, so a line off a rim starts on a deck at the lip: the ends come from a clearance search over the built
/// map (BUILD_NOTES, step 1), which keeps every line at least 0.6 m clear of the ground and the pieces under it.
const ZIPS: [((f32, f32), f32, (f32, f32), Option<f32>); 5] = [
    // Z1: the West Rim above the Chimney down to Swallow Row's south end, by Tram West
    ((502.0, 601.0), 2.0, (606.0, 544.0), None),
    // Z2: the Anvil's east lip down to Haul Camp
    ((724.0, 380.0), 1.0, (851.0, 458.0), None),
    // Z3: Signal Edge down to the crest's east part
    ((692.0, 816.0), 1.5, (600.0, 735.0), Some(CREST_Z)),
    // Z4: the Overlook (over Swallow Row) down to the Strand
    ((464.0, 712.0), 1.5, (633.0, 650.0), None),
    // Z5: the Saddleback's lip down to the Bone Bar's east end
    ((564.0, 337.0), 2.0, (776.0, 306.0), None),
];

/// The ziplines: (from, to) cable ends (design metres), Z1-Z5 of MAP.md 5.4; each 2.5 m over the floor at its end
/// (the high end's floor is its launch deck).
pub fn ziplines() -> Vec<(Vec3, Vec3)> {
    let g = terrain::ground();
    ZIPS.iter()
        .map(|&((ax, ay), deck, (bx, by), bz)| {
            (Vec3::new(ax, ay, g.at(ax, ay) + deck + 2.5), Vec3::new(bx, by, bz.unwrap_or_else(|| g.at(bx, by)) + 2.5))
        })
        .collect()
}

/// Whether `p` is within `margin` of any cut in the ground (its half width included).
fn near_cut(p: Vec2, margin: f32) -> bool {
    terrain::cuts().iter().any(|c| {
        c.pts.windows(2).any(|w| {
            let ((a, _, ha), (b, _, hb)) = (w[0], w[1]);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
            p.distance(a + ab * t) < ha.max(hb) + margin
        })
    })
}

/// A convex polygon cut to its part with y >= `y0`.
fn clip_y_min(poly: &[Vec2], y0: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if a.y >= y0 {
            out.push(a);
        }
        if (a.y >= y0) != (b.y >= y0) {
            out.push(a + (b - a) * ((y0 - a.y) / (b.y - a.y)));
        }
    }
    out
}

/// The first and last x along `y` (scanning from `x0` toward `x1`) where the ground is at `z`: a ledge's span.
fn span_x(y: f32, x0: f32, x1: f32, z: f32) -> Option<(f32, f32)> {
    let g = terrain::ground();
    let step = if x1 > x0 { 0.5 } else { -0.5 };
    let n = ((x1 - x0) / step) as i32;
    let xs: Vec<f32> = (0..=n).map(|i| x0 + i as f32 * step).filter(|&x| (g.at(x, y) - z).abs() < 0.05).collect();
    Some((*xs.first()?, *xs.last()?))
}

/// Whether the ground under a rectangle is at `z` everywhere (checked at its corners and middle).
fn flat_at(r: [f32; 4], z: f32) -> bool {
    let g = terrain::ground();
    let [x0, y0, x1, y1] = r;
    [(x0, y0), (x1, y0), (x0, y1), (x1, y1), ((x0 + x1) / 2.0, (y0 + y1) / 2.0)]
        .iter()
        .all(|&(x, y)| (g.at(x, y) - z).abs() < 0.05)
}

pub fn build(k: &mut Kit) {
    dam(k);
    reservoir(k);
    turbine_hall(k);
    core_hall(k);
    abutment(k);
    overlook(k);
    swallow_row(k);
    tram_stations(k);
    shelf(k);
    cliff_lift(k);
    floor(k);
    uplink(k);
    for (a, b) in ziplines() {
        zip_posts(k, a, b);
    }
    haul_trucks(k);
    purge_button(k);
    fill(k);
}

/// M8's haul trucks (DIRECTION_LOG 58), standing at their stops on the Shelf for now: a bed and a cab (at the front,
/// the way the stop faces), the size of `hollow_sun.ron` `haul_trucks`.
fn haul_trucks(k: &mut Kit) {
    let Some(h) = &super::data::HollowSunData::get().haul_trucks else { return };
    let g = terrain::ground();
    let (len, wid, tall) = h.size_m;
    for s in &h.stops {
        let c = Vec2::new(s.at.0, s.at.1);
        let dir = Vec2::from_angle(s.yaw_deg.to_radians());
        let z = g.at(c.x, c.y);
        let cab = 2.6;
        k.put(Prism::oriented(c - dir * cab / 2.0, dir, len - cab, wid, z + 0.3, z + tall * 0.7), Role::Steel);
        k.put(Prism::oriented(c + dir * (len - cab) / 2.0, dir, cab, wid, z + 0.3, z + tall), Role::Machine);
        // the wheels' skirt under the body (the body rides 0.3 over the road)
        k.put(Prism::oriented(c, dir, len - 1.0, wid - 0.6, z, z + 0.3), Role::Steel);
    }
}

/// PURGE's red button on the control gallery's middle console (`hollow_sun.ron` `vent.purge.console`).
fn purge_button(k: &mut Kit) {
    let Some((x, y, z)) = super::data::HollowSunData::get().vent.purge.console else { return };
    k.put_painted(Prism::round(Vec2::new(x, y), 0.22, 8, z, z + 0.14), Role::Machine, "coral", true);
}

// ---------------------------------------------------------------------------------------------- the fill
/// The role a fill piece's paint stands for (its look for bullets and the art's fallback): sand is rock (drawn in
/// strata), wood timber, metal and dark steel, the plastics machines, the claddings walls, the rest concrete.
pub fn fill_role(paint: &str) -> Role {
    match paint {
        "sand" => Role::Rock,
        "wood" => Role::Timber,
        "metal" | "dark" => Role::Steel,
        "sheet" | "sage" | "white" | "brick" => Role::Wall,
        "teal" | "coral" | "accent" => Role::Machine,
        _ => Role::Concrete,
    }
}

/// One fill piece (the builder's blockout piece) as prisms in the design frame: boxes, walls and cylinders upright;
/// a ramp's top rising along its local +x; stairs as one box per step; a wedge as its two slopes. Tilts are not built
/// (the tests refuse them).
pub fn fill_prisms(p: &crate::build_mode::BlockoutPiece) -> Vec<Prism> {
    use super::geo::ZPlane;
    use crate::build_mode::BlockoutShape as S;
    let [w, d, h] = p.dimensions_m.map(|v| v as f32);
    let c = Vec2::new(p.position[0] as f32, p.position[1] as f32);
    let z0 = p.position[2] as f32;
    let (cos, sin) = ((p.yaw_deg as f32).to_radians().cos(), (p.yaw_deg as f32).to_radians().sin());
    let ax = Vec2::new(cos, sin);
    let to_world = |lx: f32, ly: f32| c + Vec2::new(lx * cos - ly * sin, lx * sin + ly * cos);
    let rect = |x0: f32, x1: f32, y0: f32, y1: f32| {
        vec![to_world(x0, y0), to_world(x1, y0), to_world(x1, y1), to_world(x0, y1)]
    };
    let (rx, ry) = (w / 2.0, d / 2.0);
    match p.shape {
        S::Box | S::Wall => vec![Prism::new(rect(-rx, rx, -ry, ry), z0, z0 + h)],
        S::Cylinder => {
            let n = p.sides.unwrap_or(crate::build_mode::blockout::DEFAULT_SIDES).max(3);
            let poly = (0..n)
                .map(|k| {
                    let a = std::f32::consts::TAU * (k as f32 + 0.5) / n as f32;
                    to_world(rx * a.cos(), ry * a.sin())
                })
                .collect();
            vec![Prism::new(poly, z0, z0 + h)]
        }
        S::Ramp => vec![Prism::sloped(
            rect(-rx, rx, -ry, ry),
            ZPlane::flat(z0),
            ZPlane::sloped(to_world(-rx, 0.0).extend(z0), ax, h / w),
        )],
        S::Wedge => vec![
            Prism::sloped(
                rect(-rx, 0.0, -ry, ry),
                ZPlane::flat(z0),
                ZPlane::sloped(to_world(-rx, 0.0).extend(z0), ax, h / rx),
            ),
            Prism::sloped(
                rect(0.0, rx, -ry, ry),
                ZPlane::flat(z0),
                ZPlane::sloped(to_world(rx, 0.0).extend(z0), -ax, h / rx),
            ),
        ],
        S::Stairs => {
            let n = p.steps.unwrap_or(2).max(1);
            (0..n)
                .map(|i| {
                    let x0 = -rx + w * i as f32 / n as f32;
                    let x1 = -rx + w * (i + 1) as f32 / n as f32;
                    Prism::new(rect(x0, x1, -ry, ry), z0, z0 + h * (i + 1) as f32 / n as f32)
                })
                .collect()
        }
    }
}

/// The fill of `hollow_sun.ron` (`fill`): cover on the routes, furniture in the buildings, the mesa places.
fn fill(k: &mut Kit) {
    for p in &super::data::HollowSunData::get().fill {
        let role = fill_role(&p.paint);
        for prism in fill_prisms(p) {
            k.put_painted(prism, role, &p.paint, p.collides);
        }
    }
}

// ---------------------------------------------------------------------------------------------- the dam
fn dam(k: &mut Kit) {
    for (i, w) in DAM_CREST.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let dir = (b - a).normalize();
        let down = Vec2::new(dir.y, -dir.x);
        let half = CREST_W / 2.0;
        // the crest block
        k.put(Prism::bar(a, b, CREST_W, -8.0, CREST_Z), Role::Dam);
        // the downstream face: to z 20 over the Turbine Hall (the middle), to the ground at the ends
        let low = if i == 1 { HALL_ROOF } else { -8.0 };
        let run = (CREST_Z - low) / FACE_SLOPE;
        let (e0, e1) = (a + down * half, b + down * half);
        let mut poly = vec![e0, e1, e1 + down * run, e0 + down * run];
        if i == 2 {
            // the east part's face runs down into the Turbine Hall's corner and the Riser's yard: south of the hall's
            // north wall it would only be buried in the abutment's rock, so it stops there
            poly = clip_y_min(&poly, HALL[3]);
        }
        let top = super::geo::ZPlane::sloped(e0.extend(CREST_Z), down, -FACE_SLOPE);
        k.put(Prism::sloped(poly, super::geo::ZPlane::flat(low.min(-8.0)), top), Role::Dam);
        // parapets on both edges
        for side in [-1.0, 1.0] {
            let o = down * (half - 0.25) * side;
            if i == 1 && side < 0.0 {
                // the upstream parapet of the straight middle, open where the intake towers' catwalks leave
                for (x0, x1) in [(a.x, 524.0), (526.0, 564.0), (566.0, b.x)] {
                    k.put(
                        Prism::bar(Vec2::new(x0, a.y) + o, Vec2::new(x1, a.y) + o, 0.5, CREST_Z, CREST_Z + 1.1),
                        Role::Concrete,
                    );
                }
                continue;
            }
            k.put(Prism::bar(a + o, b + o, 0.5, CREST_Z, CREST_Z + 1.1), Role::Concrete);
        }
    }
    // the joints
    for c in &DAM_CREST[1..3] {
        k.put(Prism::round(*c, CREST_W / 2.0, 8, -8.0, CREST_Z), Role::Dam);
    }
    // the mass under the face's foot, between the Turbine Hall and the face (its top is the hall's roof level)
    k.boxr(500.0, HALL[3], 590.0, 742.0 - CREST_W / 2.0, -8.0, HALL_ROOF, Role::Dam);
    // the intake towers in the reservoir and their catwalks from the crest
    for x in [525.0, 565.0] {
        let (y0, y1) = (757.0, 769.0);
        k.boxr(x - 6.0, y0, x + 6.0, y1, terrain::RESERVOIR_BED, CREST_Z, Role::Dam);
        k.building(
            [x - 5.5, y0 + 0.5, x + 5.5, y1 - 0.5],
            CREST_Z,
            3.0,
            &[('s', x - 1.0, x + 1.0)],
            &[('n', x - 3.0, x + 3.0)],
        );
        // the roof's parapet
        for (a, b) in [
            ((x - 5.9, y0 + 0.1), (x + 5.9, y0 + 0.1)),
            ((x - 5.9, y1 - 0.1), (x + 5.9, y1 - 0.1)),
            ((x - 5.9, y0 + 0.1), (x - 5.9, y1 - 0.1)),
            ((x + 5.9, y0 + 0.1), (x + 5.9, y1 - 0.1)),
        ] {
            k.put(
                Prism::bar(Vec2::new(a.0, a.1), Vec2::new(b.0, b.1), 0.3, CREST_Z + 3.3, CREST_Z + 4.2),
                Role::Concrete,
            );
        }
        // catwalk, over the upstream parapet (a gap is cut in it below)
        k.boxr(x - 1.0, 742.0 + CREST_W / 2.0, x + 1.0, y0, CREST_Z - 0.3, CREST_Z, Role::Grate);
        k.rail(Vec2::new(x - 1.0, 747.0), Vec2::new(x - 1.0, y0), CREST_Z);
        k.rail(Vec2::new(x + 1.0, 747.0), Vec2::new(x + 1.0, y0), CREST_Z);
    }
}

/// The reservoir: out of bounds above the water for now (an invisible floor at the surface, till water is hooked up).
fn reservoir(k: &mut Kit) {
    let p = &terrain::RESERVOIR;
    let c = p.iter().copied().sum::<Vec2>() / p.len() as f32;
    for i in 0..p.len() {
        let tri = vec![c, p[i], p[(i + 1) % p.len()]];
        k.put(Prism::new(tri, terrain::RESERVOIR_WATER - 0.8, terrain::RESERVOIR_WATER - 0.4), Role::Clip);
    }
}

// ---------------------------------------------------------------------------------------------- the Turbine Hall
fn turbine_hall(k: &mut Kit) {
    let [x0, y0, x1, y1] = HALL;
    // the floor, with its two stairwells
    let mut floor = vec![Rect::new(x0, y0, x1, y1)];
    for w in WELLS {
        let hole = Rect::new(w[0], w[1], w[2], w[3]);
        floor = floor.iter().flat_map(|r| r.subtract(&hole)).collect();
    }
    for r in floor {
        k.boxr(r.x0, r.y0, r.x1, r.y1, 0.0, HALL_FLOOR, Role::Concrete);
    }
    // the walls: the dam's mass is the north side; doors to the tailrace yard and to the Riser
    let f = HALL_FLOOR;
    k.wall(
        Vec2::new(x0, y0 + 0.25),
        Vec2::new(x1, y0 + 0.25),
        f,
        HALL_ROOF,
        0.5,
        Role::Wall,
        &[
            (516.0, 522.0, f, f + 4.5),
            (536.0, 540.0, f + 3.0, f + 5.0),
            (568.0, 572.0, f + 3.0, f + 5.0),
            (580.0, 586.0, f, f + 4.5),
        ],
    );
    // (the side walls stop at the dam's mass, which is the north wall)
    k.wall(Vec2::new(x0 + 0.25, y0), Vec2::new(x0 + 0.25, y1 - 0.25), f, HALL_ROOF, 0.5, Role::Wall, &[]);
    k.wall(
        Vec2::new(x1 - 0.25, y0),
        Vec2::new(x1 - 0.25, y1 - 0.25),
        f,
        HALL_ROOF,
        0.5,
        Role::Wall,
        &[(676.0, 682.0, f, f + 2.6)],
    );
    k.boxr(x0 - 0.5, y0 - 0.5, x1 + 0.5, y1, HALL_ROOF, HALL_ROOF + 0.6, Role::Roof);
    // ramps from the yard up to the doors
    let g = terrain::ground();
    for x in [519.0, 583.0] {
        let a = Vec2::new(x, y0 - 7.0);
        k.ramp(a, Vec2::new(x, y0), 6.0, g.at(a.x, a.y), f, Role::Concrete);
    }
    // the turbine sets: a plinth each, the round generator housing with its stator band, the shaft cap and the
    // exciter on top (cover the height of the hall's floor fights)
    for x in [522.0, 546.0, 570.0] {
        let c = Vec2::new(x, 687.0);
        k.boxr(x - 6.0, 682.0, x + 6.0, 692.0, f, f + 1.2, Role::Concrete);
        k.put_painted(Prism::round(c, 4.0, 20, f + 1.2, f + 5.0), Role::Machine, "teal", true);
        k.put_painted(Prism::round(c, 4.3, 20, f + 3.6, f + 4.2), Role::Machine, "metal", true);
        k.put_painted(Prism::round(c, 1.6, 12, f + 5.0, f + 6.0), Role::Machine, "metal", true);
        k.put_painted(Prism::round(c, 0.9, 10, f + 6.0, f + 7.2), Role::Machine, "accent", true);
    }
    // the gantry crane: a rail on corbels along the south wall and one on the dam's face, the bridge across them, its trolley and hook block
    let rail_z = 14.0;
    k.put_painted(Prism::rect(x0 + 0.5, y0 + 0.5, x1 - 0.5, y0 + 1.3, rail_z, rail_z + 0.8), Role::Steel, "dark", true);
    k.put_painted(Prism::rect(x0 + 0.5, y1 - 0.8, x1 - 0.5, y1, rail_z, rail_z + 0.8), Role::Steel, "dark", true);
    k.put_painted(
        Prism::rect(538.5, y0 + 0.6, 541.5, y1 - 0.1, rail_z + 0.8, rail_z + 2.0),
        Role::Steel,
        "accent",
        true,
    );
    k.put_painted(Prism::rect(538.8, 684.5, 541.2, 688.5, rail_z + 2.0, rail_z + 3.0), Role::Machine, "dark", true);
    k.put_painted(Prism::rect(539.85, 686.35, 540.15, 686.65, 9.5, rail_z + 0.8), Role::Steel, "dark", true);
    k.put_painted(Prism::rect(539.4, 686.0, 540.6, 687.0, 8.5, 9.5), Role::Machine, "accent", true);
    // the control gallery: a grated deck at the west end on two columns, consoles along its back, rails, and a
    // ramp up to it along the dam's face
    let gz = f + 4.3;
    k.boxr(x0 + 0.5, 683.0, 512.5, y1 - 0.5, gz - 0.3, gz, Role::Grate);
    for y in [683.2, 699.3] {
        k.boxr(512.0, y - 0.2, 512.4, y + 0.2, f, gz - 0.3, Role::Steel);
    }
    k.put_painted(Prism::rect(x0 + 1.0, 686.0, x0 + 2.2, 696.0, gz, gz + 1.0), Role::Machine, "dark", true);
    k.put_painted(Prism::rect(x0 + 1.0, 686.0, x0 + 1.4, 696.0, gz + 1.0, gz + 1.8), Role::Machine, "white", true);
    k.rail(Vec2::new(x0 + 0.5, 682.9), Vec2::new(512.5, 682.9), gz);
    k.rail(Vec2::new(512.6, 683.0), Vec2::new(512.6, 696.0), gz);
    k.ramp(Vec2::new(520.0, 697.5), Vec2::new(512.5, 697.5), 2.5, f, gz, Role::Steel);
    // the stairwells: rails round them, a flight down each
    for w in WELLS {
        k.rail(Vec2::new(w[0], w[1] - 0.1), Vec2::new(w[2], w[1] - 0.1), f);
        k.rail(Vec2::new(w[0], w[3] + 0.1), Vec2::new(w[2], w[3] + 0.1), f);
        k.rail(Vec2::new(w[0] - 0.1, w[1]), Vec2::new(w[0] - 0.1, w[3]), f);
        let y = (w[1] + w[3]) / 2.0;
        k.ramp(Vec2::new(w[0], y), Vec2::new(w[2], y), w[3] - w[1], GALLERY_FLOOR, f, Role::Steel);
    }
    // the Coolant Galleries: the blast-door wall at the east stair's foot, pipe runs and pump housings for cover
    let d = GALLERY_DOOR;
    k.wall(
        Vec2::new((d[0] + d[2]) / 2.0, 676.0),
        Vec2::new((d[0] + d[2]) / 2.0, 696.0),
        GALLERY_FLOOR,
        0.0,
        d[2] - d[0],
        Role::Concrete,
        &[(d[1], d[3], d[4], d[5])],
    );
    for y in [676.5, 694.5] {
        k.boxr(509.0, y, 578.0, y + 1.0, GALLERY_FLOOR, GALLERY_FLOOR + 1.0, Role::Steel);
    }
    for x in [532.0, 552.0, 568.0] {
        k.boxr(x - 1.5, 684.0, x + 1.5, 687.5, GALLERY_FLOOR, GALLERY_FLOOR + 2.0, Role::Machine);
    }
    // the Riser: a stair tower in its notch, from the hall's east door up to the portal yard (40)
    k.stair([607.0, 668.0, 612.0, 686.0], 1.0, 40.0, true, true);
    // its head bridged over the drop to the yard, rails along the bridge and the yard's edge
    k.boxr(607.0, 685.6, 612.0, 688.4, 39.7, 40.0, Role::Grate);
    k.rail(Vec2::new(607.0, 686.0), Vec2::new(607.0, 688.0), 40.0);
    k.rail(Vec2::new(612.0, 686.0), Vec2::new(612.0, 688.0), 40.0);
    k.rail(Vec2::new(600.0, 688.2), Vec2::new(607.0, 688.2), 40.0);
    k.rail(Vec2::new(612.0, 688.2), Vec2::new(614.0, 688.2), 40.0);
}

// ---------------------------------------------------------------------------------------------- the Core Hall
fn core_hall(k: &mut Kit) {
    let [bx0, by0, bx1, by1] = BALCONY;
    let (f, top) = (30.0, 40.0);
    k.boxr(bx0, by0, bx1, by1, top - 0.4, top, Role::Grate);
    // stair A along the balcony's east edge rising north; stair B along its south edge rising west
    k.ramp(Vec2::new(713.25, 722.0), Vec2::new(713.25, 736.0), 2.5, f, top, Role::Steel);
    k.boxr(712.0, 736.0, 714.5, 738.0, top - 0.4, top, Role::Grate);
    k.ramp(Vec2::new(726.0, 710.75), Vec2::new(712.0, 710.75), 2.5, f, top, Role::Steel);
    // the glass along the balcony's edges (bullets pass), open at the stairs' heads
    k.boxr(bx1 - 0.1, 712.0, bx1 + 0.1, 736.0, top, top + 2.2, Role::Glass);
    k.boxr(bx1 - 0.1, 738.0, bx1 + 0.1, by1, top, top + 2.2, Role::Glass);
    k.boxr(bx0, by0 - 0.1, bx1, by0 + 0.1, top, top + 2.2, Role::Glass);
    // the consoles (BLACK START's panel at the north end, PURGE in the middle)
    // (along the glass, facing the ring: the crest tunnel comes in at the gallery's west side)
    for y in [714.0, 726.0, 739.0] {
        k.boxr(710.4, y, 711.6, y + 4.0, top, top + 1.1, Role::Machine);
    }
    // the reactor: a round plinth; the fusion ring's eight coil housings (cover at the floor's fights), each with its
    // cap; the core vessel up the middle, banded, its cap and dome; a catwalk ring over the coils on four columns
    k.put_painted(Prism::round(RING, 10.5, 24, f, f + 0.3), Role::Concrete, "grey", true);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let d = Vec2::new(a.cos(), a.sin());
        let along = Vec2::new(-d.y, d.x);
        k.put_painted(Prism::oriented(RING + d * 8.0, along, 5.5, 2.4, f, f + 3.5), Role::Machine, "teal", true);
        k.put_painted(Prism::oriented(RING + d * 8.0, along, 4.5, 1.6, f + 3.5, f + 4.3), Role::Machine, "metal", true);
    }
    k.put_painted(Prism::round(RING, 2.5, 16, f, f + 12.0), Role::Steel, "white", true);
    for z in [f + 3.0, f + 6.5, f + 10.0] {
        k.put_painted(Prism::round(RING, 2.8, 16, z, z + 0.6), Role::Steel, "coral", true);
    }
    k.put_painted(Prism::round(RING, 3.4, 16, f + 12.0, f + 13.0), Role::Steel, "metal", true);
    k.put_painted(Prism::round(RING, 2.0, 12, f + 13.0, f + 14.2), Role::Machine, "accent", true);
    let walk = |i: usize| {
        let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        RING + Vec2::new(a.cos(), a.sin()) * 8.0
    };
    for i in 0..8 {
        k.put(Prism::bar(walk(i), walk((i + 1) % 8), 1.2, f + 7.7, f + 8.0), Role::Grate);
        if i % 2 == 0 {
            let c = walk(i);
            k.boxr(c.x - 0.15, c.y - 0.15, c.x + 0.15, c.y + 0.15, f + 0.3, f + 7.7, Role::Steel);
        }
    }
    // coolant: the headers along the north wall, risers up it, and the feed from the core to the headers
    k.boxr(716.0, 741.0, 754.0, 742.6, f, f + 1.6, Role::Steel);
    for x in [720.0, 726.0, 732.0, 744.0, 750.0] {
        k.put_painted(Prism::round(Vec2::new(x, 743.2), 0.45, 8, f, f + 18.0), Role::Steel, "metal", true);
    }
    k.put_painted(Prism::rect(737.4, 722.0, 738.6, 743.9, f + 5.0, f + 6.0), Role::Steel, "teal", true);
    // the floor's control desks (a screen at the back of each): on the south wall, and on the east wall
    k.put_painted(Prism::rect(728.0, 689.4, 734.0, 690.6, f, f + 1.0), Role::Machine, "dark", true);
    k.put_painted(Prism::rect(728.1, 689.0, 733.9, 689.4, f, f + 1.8), Role::Machine, "white", true);
    k.put_painted(Prism::rect(754.0, 712.0, 755.2, 718.0, f, f + 1.0), Role::Machine, "dark", true);
    k.put_painted(Prism::rect(755.2, 712.1, 755.6, 717.9, f, f + 1.8), Role::Machine, "white", true);
    // the Cask Vault's wall and door frame
    let d = VAULT_DOOR;
    k.wall(
        Vec2::new((d[0] + d[2]) / 2.0, 708.0),
        Vec2::new((d[0] + d[2]) / 2.0, 724.0),
        f,
        f + 4.5,
        d[2] - d[0],
        Role::Concrete,
        &[(d[1], d[3], d[4], d[5])],
    );
    for y in [711.0, 720.0] {
        k.boxr(762.0, y, 766.0, y + 1.8, f, f + 0.9, Role::Steel);
    }
}

// ---------------------------------------------------------------------------------------------- the east abutment
fn abutment(k: &mut Kit) {
    // the intake shaft: a stair tower down its west half, its wall, and a house over it on the terrace
    k.stair([634.1, 706.0, 639.0, 718.0], 30.0, CREST_Z, true, true);
    k.boxr(639.0, 706.0, 639.3, 718.0, 33.0, CREST_Z, Role::Steel);
    let t = 0.3;
    let (hx0, hy0, hx1, hy1) = (634.0 - t / 2.0, 706.0 - t / 2.0, 646.0 + t / 2.0, 718.0 + t / 2.0);
    let (z, h) = (CREST_Z, 3.5);
    k.wall(Vec2::new(hx0, hy1), Vec2::new(hx1, hy1), z, z + h, t, Role::Wall, &[(634.0, 637.0, z, z + 2.4)]);
    k.wall(Vec2::new(hx0, hy0), Vec2::new(hx1, hy0), z, z + h, t, Role::Wall, &[]);
    k.wall(Vec2::new(hx0, hy0), Vec2::new(hx0, hy1), z, z + h, t, Role::Wall, &[]);
    k.wall(Vec2::new(hx1, hy0), Vec2::new(hx1, hy1), z, z + h, t, Role::Wall, &[]);
    k.boxr(hx0 - 0.3, hy0 - 0.3, hx1 + 0.3, hy1 + 0.3, z + h, z + h + 0.3, Role::Roof);
    // the Crest Stair: up the abutment from the terrace to Signal Edge, its head bridged onto the rock
    k.stair([646.5, 722.0, 657.5, 727.0], CREST_Z, 92.0, false, true);
    k.boxr(655.5, 722.0, 661.0, 727.0, 91.6, 92.0, Role::Grate);
    // rails on the terrace's drop to the gorge
    k.rail(Vec2::new(628.2, 706.0), Vec2::new(628.2, 721.0), CREST_Z);
    // the portal yard: the gate booth and jersey barriers
    k.building([618.0, 699.0, 622.0, 701.6], 40.0, 2.6, &[('w', 699.6, 700.8)], &[('n', 619.0, 621.0)]);
    for (x, y) in [(626.0, 689.0), (630.0, 699.5), (612.0, 696.0)] {
        k.boxr(x, y, x + 3.0, y + 0.6, 40.0, 40.9, Role::Barrier);
    }
}

// ---------------------------------------------------------------------------------------------- the west side
fn overlook(k: &mut Kit) {
    // the visitor centre and its glass viewing rail
    k.building(
        [436.0, 712.0, 456.0, 726.0],
        CREST_Z,
        4.0,
        &[('e', 717.0, 720.0), ('s', 444.0, 447.0)],
        &[('n', 440.0, 452.0), ('w', 716.0, 722.0), ('e', 721.5, 724.5)],
    );
    // (open where Z4 leaves over it)
    for (y0, y1) in [(695.0, 709.0), (714.0, 719.0)] {
        k.boxr(465.6, y0, 465.9, y1, CREST_Z, CREST_Z + 1.1, Role::Glass);
    }
    // the Abutment Stair: a tower on Swallow Row's ledge, bridged onto the terrace
    if let Some((x0, _)) = span_x(688.0, 440.0, 520.0, LEDGE_W.z) {
        let tx = x0.max(466.5) + 0.5;
        k.stair([tx, 682.0, tx + 5.0, 696.0], LEDGE_W.z, CREST_Z, true, true);
        if tx > 466.0 {
            k.boxr(465.0, 694.0, tx + 0.1, 696.0, CREST_Z - 0.3, CREST_Z, Role::Grate);
        }
    }
}

fn swallow_row(k: &mut Kit) {
    let mut n = 0;
    for i in 0..12 {
        if n >= 9 {
            break;
        }
        let u = 1.35 + i as f32 * 0.13;
        let (c, _) = gorge_point(u, LEDGE_W.offset - 3.0);
        let r = [c.x - 4.0, c.y - 3.0, c.x + 4.0, c.y + 3.0];
        if !flat_at(r, LEDGE_W.z) {
            continue;
        }
        n += 1;
        let tall = if n % 3 == 0 { 3.0 } else { 3.0 + (n % 2) as f32 * 1.5 };
        k.building(
            r,
            LEDGE_W.z,
            tall,
            &[('e', c.y - 0.6, c.y + 0.6), ('n', c.x - 2.5, c.x - 1.3)],
            &[('s', c.x - 2.0, c.x + 2.0), ('w', c.y - 1.5, c.y + 1.5)],
        );
        // a partition (two rooms)
        k.boxr(c.x - 0.1, c.y - 3.0, c.x + 0.1, c.y + 0.8, LEDGE_W.z, LEDGE_W.z + tall, Role::Wall);
        // a water tank on stilts beside every other home
        if n % 2 == 0 {
            k.put(Prism::round(Vec2::new(c.x - 5.5, c.y + 3.5), 1.2, 8, LEDGE_W.z, LEDGE_W.z + 2.6), Role::Machine);
        }
    }
    // the walkway rail along the ledge's drop
    let g = terrain::ground();
    let edge = LEDGE_W.offset + LEDGE_W.half - 0.8;
    let mut u = 0.9;
    while u < 3.8 {
        let (a, _) = gorge_point(u, edge);
        let (b, _) = gorge_point(u + 0.08, edge);
        if (g.at(a.x, a.y) - LEDGE_W.z).abs() < 0.05
            && (g.at(b.x, b.y) - LEDGE_W.z).abs() < 0.05
            && a.distance(Vec2::new(598.0, 556.0)) > 20.0
        {
            k.rail(a, b, LEDGE_W.z);
        }
        u += 0.08;
    }
}

fn tram_stations(k: &mut Kit) {
    let (w, e) = movers::docks();
    let (yc, half) = ((TRAM_Y[0] + TRAM_Y[1]) / 2.0, 12.0);
    let gap = (TRAM_Y[0] - movers::CABIN.y / 2.0 - 0.3, TRAM_Y[1] + movers::CABIN.y / 2.0 + 0.3);
    // west: a raised platform (44) on the ledge, steps up to it, the bullwheel house behind
    let zw = movers::TRAM_Z[0];
    k.boxr(w - 14.0, yc - half, w, yc + half, LEDGE_W.z - 0.5, zw, Role::Concrete);
    k.ramp(Vec2::new(w - 20.0, yc), Vec2::new(w - 14.0, yc), 4.0, LEDGE_W.z, zw, Role::Concrete);
    k.building(
        [w - 13.0, yc + half - 5.0, w - 5.0, yc + half - 0.5],
        zw,
        3.2,
        &[('s', w - 10.0, w - 8.0)],
        &[('e', yc + half - 4.0, yc + half - 1.5)],
    );
    k.rail(Vec2::new(w - 0.2, yc - half), Vec2::new(w - 0.2, gap.0), zw);
    k.rail(Vec2::new(w - 0.2, gap.1), Vec2::new(w - 0.2, yc + half - 5.0), zw);
    k.put(Prism::round(Vec2::new(w - 9.0, yc), 1.0, 8, zw, zw + 4.0), Role::Steel);
    // east: the platform at the Shelf's level, the station house on the pad
    let ze = movers::TRAM_Z[1];
    k.boxr(e, yc - half, e + 12.0, yc + half, LEDGE_E.z - 2.0, ze, Role::Concrete);
    k.building(
        [e + 13.0, yc - 6.0, e + 21.0, yc + 2.0],
        ze,
        3.2,
        &[('w', yc - 3.0, yc - 1.0)],
        &[('n', e + 15.0, e + 19.0)],
    );
    k.rail(Vec2::new(e + 0.2, yc - half), Vec2::new(e + 0.2, gap.0), ze);
    k.rail(Vec2::new(e + 0.2, gap.1), Vec2::new(e + 0.2, yc + half), ze);
}

// ---------------------------------------------------------------------------------------------- the east side
fn shelf(k: &mut Kit) {
    let g = terrain::ground();
    // jersey barriers along the Shelf's drop, every so often (not at the stations, the lift or the camp)
    let keep_off = [
        Vec2::new(788.0, 556.0),
        Vec2::new(845.0, 402.0),
        Vec2::new(850.0, 443.0),
        Vec2::new(836.0, 345.0),
        Vec2::new(620.0, 694.0),
    ];
    let mut u = LEDGE_E.u0 + 0.1;
    let mut i = 0;
    while u < LEDGE_E.u1 - 0.05 {
        let (p, dir) = gorge_point(u, LEDGE_E.offset - LEDGE_E.half + 1.2);
        i += 1;
        if i % 3 != 0 && (g.at(p.x, p.y) - LEDGE_E.z).abs() < 0.05 && keep_off.iter().all(|c| c.distance(p) > 22.0) {
            k.put(Prism::oriented(p, dir, 3.0, 0.6, LEDGE_E.z, LEDGE_E.z + 0.9), Role::Barrier);
        }
        u += 0.06;
    }
    // Haul Camp: three prefab dorms and a workshop, a fuel bowser
    for r in [[838.0, 428.0, 846.0, 434.0], [838.0, 438.0, 846.0, 444.0], [854.0, 446.0, 864.0, 456.0]] {
        if flat_at(r, LEDGE_E.z) {
            k.building(
                r,
                LEDGE_E.z,
                2.8,
                &[('w', (r[1] + r[3]) / 2.0 - 0.6, (r[1] + r[3]) / 2.0 + 0.6)],
                &[('e', r[1] + 1.0, r[3] - 1.0)],
            );
        }
    }
    k.boxr(850.0, 432.0, 856.0, 434.4, LEDGE_E.z, LEDGE_E.z + 2.4, Role::Machine);
    // the Slot Bridge: the Shelf's crossing of the Corkscrew where the slot cuts it
    k.boxr(828.5, 466.0, 831.5, 482.0, LEDGE_E.z - 0.3, LEDGE_E.z, Role::Timber);
    for x in [828.6, 831.4] {
        k.rail(Vec2::new(x, 466.5), Vec2::new(x, 481.5), LEDGE_E.z);
    }
    // the Overland Terminal: the ticket hall and the platform's canopy posts
    k.building(
        [836.0, 336.0, 848.0, 350.0],
        LEDGE_E.z,
        4.0,
        &[('w', 342.0, 344.0), ('e', 341.0, 345.0)],
        &[('n', 839.0, 845.0), ('s', 839.0, 845.0)],
    );
    for y in [330.0, 354.0, 360.0] {
        k.put(Prism::round(Vec2::new(826.0, y), 0.3, 6, LEDGE_E.z, LEDGE_E.z + 4.0), Role::Steel);
    }
}

fn cliff_lift(k: &mut Kit) {
    // the track's rails under the cage's sides
    for w in LIFT_TRACK.windows(2) {
        for dy in [-1.65, 1.65] {
            let (a, b) = (Vec2::new(w[0].0, LIFT_Y + dy), Vec2::new(w[1].0, LIFT_Y + dy));
            if a.distance(b) > 0.5 {
                k.ramp(a, b, 0.2, w[0].1 - 0.4, w[1].1 - 0.4, Role::Steel);
            }
        }
    }
    // the head: a winch house beside the cage's stop
    let (hx, hz) = LIFT_TRACK[3];
    k.building([hx + 4.0, LIFT_Y + 3.0, hx + 10.0, LIFT_Y + 8.0], hz, 3.0, &[('s', hx + 6.0, hx + 7.5)], &[]);
}

// ---------------------------------------------------------------------------------------------- the floor
fn floor(k: &mut Kit) {
    let g = terrain::ground();
    // the Swing Bridge: a cable footbridge over the river south of the Anvil, deck at 8, ramps down at its ends
    let u = 7.55;
    let (a, dir) = gorge_point(u, -34.0);
    let (b, _) = gorge_point(u, 34.0);
    let _ = dir;
    k.put(Prism::bar(a, b, 1.6, 7.7, 8.0), Role::Timber);
    let side = (b - a).normalize();
    let across = Vec2::new(-side.y, side.x) * 0.85;
    k.put(Prism::bar(a + across, b + across, 0.1, 8.0, 9.1), Role::Rail);
    k.put(Prism::bar(a - across, b - across, 0.1, 8.0, 9.1), Role::Rail);
    for (end, out) in [(a, -side), (b, side)] {
        let foot = end + out * 16.0;
        k.ramp(foot, end, 1.6, g.at(foot.x, foot.y), 8.0, Role::Timber);
        for s in [-1.0, 1.0] {
            k.put(Prism::round(end + across * 1.3 * s, 0.25, 6, g.at(end.x, end.y) - 1.0, 12.0), Role::Steel);
        }
    }
    // the Drain Adit's portal and its roofed first stretch
    k.boxr(500.0, 267.0, 520.0, 277.0, 7.5, 11.0, Role::Rock);
    k.boxr(520.0, 267.0, 521.5, 268.5, 2.0, 8.0, Role::Concrete);
    k.boxr(520.0, 275.5, 521.5, 277.0, 2.0, 8.0, Role::Concrete);
    k.boxr(519.5, 267.0, 521.5, 277.0, 7.5, 8.5, Role::Concrete);
    k.boxr(500.0, 268.0, 501.0, 276.0, 2.0, 7.5, Role::Concrete);
    // the Bone Bar's abandoned machines
    for (u, off, l, w, h) in [(6.7, -28.0, 7.0, 3.6, 3.2), (6.9, -40.0, 6.0, 3.0, 2.8), (7.15, -24.0, 4.0, 3.0, 6.0)] {
        let (p, dir) = gorge_point(u, off);
        let z = g.at(p.x, p.y);
        k.put(Prism::oriented(p, dir, l, w, z - 0.5, z + h), Role::Machine);
    }
    // boulders on the Strand, the Bone Bar and along the floor: cover, fallen from the walls
    let mut placed = 0;
    for i in 0..160 {
        let u = 1.6 + i as f32 * 0.07;
        let off = (super::geo::smoothstep(0.0, 1.0, ((i * 37 % 17) as f32) / 17.0) - 0.5) * 70.0;
        let off = if off.abs() < terrain::RIVER_HALF + 4.0 { off.signum() * (terrain::RIVER_HALF + 6.0) } else { off };
        let (p, dir) = gorge_point(u, off);
        let z = g.at(p.x, p.y);
        if z > 4.0 || i % 2 == 1 {
            continue;
        }
        let r = 1.2 + ((i * 13) % 7) as f32 * 0.25;
        // never on a connector (a stair's or a chute's foot) or in a slot's mouth
        if near_cut(p, r * 1.2 + 2.0) {
            continue;
        }
        k.put(Prism::oriented(p, dir, r * 2.2, r * 1.6, z - 0.6, z + r * 1.1), Role::Rock);
        placed += 1;
    }
    let _ = placed;
}

fn uplink(k: &mut Kit) {
    let z = 86.0;
    let c = Vec2::new(282.0, 692.0);
    // the emitter ring's posts and the tower
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        k.put(Prism::round(c + Vec2::new(a.cos(), a.sin()) * 8.0, 0.4, 6, z, z + 5.0), Role::Steel);
    }
    k.boxr(294.0, 704.0, 297.0, 707.0, z, 112.0, Role::Steel);
    // the crew building and the transformer bays
    k.building(
        [264.0, 674.0, 278.0, 682.0],
        z,
        3.2,
        &[('n', 270.0, 272.0), ('w', 677.0, 679.0)],
        &[('s', 267.0, 275.0), ('e', 676.0, 680.0)],
    );
    for x in [288.0, 294.0] {
        k.boxr(x, 675.0, x + 3.0, 679.0, z, z + 2.4, Role::Machine);
    }
    // the berm on its east side (hides the pad from Signal Edge; it stops short of the Mesa Road)
    k.put(
        Prism::sloped(
            vec![Vec2::new(306.0, 668.0), Vec2::new(312.0, 668.0), Vec2::new(312.0, 704.0), Vec2::new(306.0, 704.0)],
            super::geo::ZPlane::flat(z - 1.0),
            super::geo::ZPlane::flat(z + 2.6),
        ),
        Role::Rock,
    );
}

/// A zipline's two masts, a little past each end of its cable.
fn zip_posts(k: &mut Kit, a: Vec3, b: Vec3) {
    let g = terrain::ground();
    let d = (b - a).truncate().normalize();
    let side = Vec2::new(-d.y, d.x);
    // the launch deck at the high end: from 1.8 m behind the end to 0.2 m past it, a ramp up to it from behind
    let deck = a.z - 2.5;
    let ground = g.at(a.x, a.y);
    if deck > ground + 0.3 {
        let mid = a.truncate() - d * 0.8;
        k.put(Prism::oriented(mid, d, 2.0, 2.4, ground - 0.5, deck), Role::Steel);
        let (top, run) = (a.truncate() - d * 1.8, (deck - ground) / 0.6);
        let foot = top - d * run;
        k.ramp(foot, top, 1.6, g.at(foot.x, foot.y), deck, Role::Steel);
    }
    // two masts at each end, either side of the line, a beam across their tops (the cable hangs from it)
    for (end, out) in [(a, -d), (b, d)] {
        let c = end.truncate() + out * 0.9;
        for s in [-1.1, 1.1] {
            let p = c + side * s;
            k.boxr(p.x - 0.15, p.y - 0.15, p.x + 0.15, p.y + 0.15, g.at(p.x, p.y) - 0.5, end.z + 0.8, Role::Steel);
        }
        k.put(Prism::bar(c - side * 1.25, c + side * 1.25, 0.3, end.z + 0.5, end.z + 0.8), Role::Steel);
    }
}
