//! The collision of kit pieces (MAP_KIT.md 1.5), in the piece's own frame (the pivot at the middle of the bottom
//! face, like a blockout piece). Every solid names the part of the piece it belongs to, and so its material
//! (DIRECTION_LOG 65): a wall is one solid, each window pane another.

use super::KitCtx;
use super::catalog::{Collision, PieceSchema};
use crate::build_mode::blockout::{BlockoutPiece, BlockoutShape, Solid};

/// One solid of a piece, and the index of its part in the schema's `parts`.
#[derive(Debug, Clone, PartialEq)]
pub struct PartSolid {
    pub part: usize,
    pub solid: Solid,
}

/// A `Solids` piece's collision from its size and settings (the same settings as its art, so walls have their
/// door holes).
pub type SolidsFn = fn(&KitCtx) -> Vec<PartSolid>;

/// The pieces whose collision is not a box or a trunk, by kit id.
pub static SOLIDS: &[(&str, SolidsFn)] = &[
    ("watchtower", watchtower),
    ("snow_pit", snow_pit),
    ("fence_drift_board", fence_drift_board),
    ("machine_wreck", whole_box),
    ("snow_fence", whole_box),
    ("hut_skid", whole_box),
    ("snowcat", whole_box),
    ("fence_chain_link", fence_chain_link),
    ("log_fallen", log_fallen),
    ("lift_platform", lift_platform),
    ("lift_incline", lift_incline),
    ("hoist_mast", hoist_mast),
    ("pole_line", pole_line),
];

/// The piece's box as its one solid, for a piece whose art also lays flat patches on the ground outside it.
fn whole_box(ctx: &KitCtx) -> Vec<PartSolid> {
    vec![PartSolid { part: 0, solid: box_solid(ctx.size) }]
}

/// A box of a piece as a solid of part `part`, given as the art gives it: from the footprint's corner (`s` 0 to
/// the length, `t` 0 to the width, `z` up from 0). The solid is in the pivot's frame.
pub fn cuboid(ctx: &KitCtx, part: usize, lo: [f32; 3], hi: [f32; 3]) -> PartSolid {
    let mut solid = box_solid([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]);
    let shift = [
        ((lo[0] + hi[0]) / 2.0 - ctx.size[0] / 2.0) as f64,
        ((lo[1] + hi[1]) / 2.0 - ctx.size[1] / 2.0) as f64,
        lo[2] as f64,
    ];
    for v in &mut solid.vertices {
        for k in 0..3 {
            v[k] += shift[k];
        }
    }
    PartSolid { part, solid }
}

/// The watchtower's measures, shared with its art (`vetf_art::kit::drafts`): the cab's height with its roof, the
/// legs' thickness, the walls', the sill's and the window's heights above the cab floor.
pub mod watchtower_m {
    pub const CAB_H: f32 = 2.6;
    pub const LEG: f32 = 0.2;
    pub const WALL: f32 = 0.08;
    pub const FLOOR: f32 = 0.12;
    pub const SILL: f32 = 0.95;
    pub const HEAD: f32 = 1.95;
    pub const ROOF: f32 = 0.14;
}

/// Parts: 0 legs, 1 floor, 2 walls, 3 windows, 4 roof. Each window pane is its own solid.
fn watchtower(ctx: &KitCtx) -> Vec<PartSolid> {
    use watchtower_m::*;
    let [l, w, h] = ctx.size;
    let f = (h - CAB_H).max(1.0);
    let mut out = Vec::new();
    for (s, t) in [(0.0, 0.0), (l - LEG, 0.0), (0.0, w - LEG), (l - LEG, w - LEG)] {
        out.push(cuboid(ctx, 0, [s, t, 0.0], [s + LEG, t + LEG, f]));
    }
    out.push(cuboid(ctx, 1, [0.0, 0.0, f], [l, w, f + FLOOR]));
    let (z0, top) = (f + FLOOR, h - ROOF);
    let blind = ctx.settings.text("blind_sides").to_ascii_lowercase();
    let glass = ctx.settings.flag("windows");
    // each side: (its letter, the wall's box from..to in s and t)
    let sides = [
        ('s', [0.0, 0.0], [l, WALL]),
        ('n', [0.0, w - WALL], [l, w]),
        ('w', [0.0, WALL], [WALL, w - WALL]),
        ('e', [l - WALL, WALL], [l, w - WALL]),
    ];
    for (letter, a, b) in sides {
        if blind.contains(letter) {
            out.push(cuboid(ctx, 2, [a[0], a[1], z0], [b[0], b[1], top]));
        } else {
            out.push(cuboid(ctx, 2, [a[0], a[1], z0], [b[0], b[1], f + SILL]));
            out.push(cuboid(ctx, 2, [a[0], a[1], f + HEAD], [b[0], b[1], top]));
            if glass {
                out.push(cuboid(ctx, 3, [a[0], a[1], f + SILL], [b[0], b[1], f + HEAD]));
            }
        }
    }
    out.push(cuboid(ctx, 4, [-0.15, -0.15, top], [l + 0.15, w + 0.15, h]));
    out
}

/// The snow pit's block wall's height and thickness, shared with its art.
pub mod snow_pit_m {
    pub const BLOCKS: f32 = 0.6;
    pub const THICK: f32 = 0.4;
}

/// Parts: 0 the block wall round three sides, 1 the tarp windbreak on the fourth (the +t side).
fn snow_pit(ctx: &KitCtx) -> Vec<PartSolid> {
    use snow_pit_m::*;
    let [l, w, h] = ctx.size;
    vec![
        cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, THICK, BLOCKS]),
        cuboid(ctx, 0, [0.0, THICK, 0.0], [THICK, w - 0.1, BLOCKS]),
        cuboid(ctx, 0, [l - THICK, THICK, 0.0], [l, w - 0.1, BLOCKS]),
        cuboid(ctx, 1, [0.0, w - 0.1, 0.0], [l, w, h]),
    ]
}

pub fn solids_fn(id: &str) -> Option<SolidsFn> {
    SOLIDS.iter().find(|(k, _)| *k == id).map(|(_, f)| *f)
}

/// The box `size` as a solid: exactly a blockout box's.
pub fn box_solid(size: [f32; 3]) -> Solid {
    let dims = size.map(|v| v as f64);
    BlockoutPiece::new("kit", BlockoutShape::Box, [0.0; 3], dims).solids().remove(0)
}

/// The sides of a trunk's prism.
pub const TRUNK_SIDES: u32 = 8;

/// A piece's solids in its own frame. An unknown piece (`None`) is its box.
pub fn of(schema: Option<&PieceSchema>, ctx: &KitCtx) -> Vec<PartSolid> {
    match schema.map(|s| (s, s.collision)) {
        None | Some((_, Collision::Box)) => vec![PartSolid { part: 0, solid: box_solid(ctx.size) }],
        Some((_, Collision::None)) => Vec::new(),
        Some((_, Collision::Trunk { radius_m })) => {
            let d = (radius_m * 2.0) as f64;
            let mut p = BlockoutPiece::new("kit", BlockoutShape::Cylinder, [0.0; 3], [d, d, ctx.size[2] as f64]);
            p.sides = Some(TRUNK_SIDES);
            vec![PartSolid { part: 0, solid: p.solids().remove(0) }]
        }
        Some((s, Collision::Solids)) => solids_fn(&s.id).map(|f| f(ctx)).unwrap_or_default(),
    }
}

/// The drift-board fence's measures, shared with its art: the boards' thickness with their posts, and the share
/// of the fence's height the bank reaches at `bank` 1.
pub mod drift_board_m {
    pub const BOARDS: f32 = 0.3;
    pub const BANK_UP: f32 = 0.75;
}

/// Parts: 0 the boards (at the box's +t side), 1 the snow bank in front of them (a box half as high as the bank's
/// crest: the crest is thin).
fn fence_drift_board(ctx: &KitCtx) -> Vec<PartSolid> {
    use drift_board_m::*;
    let [l, w, h] = ctx.size;
    let boards = BOARDS.min(w);
    let mut out = vec![cuboid(ctx, 0, [0.0, w - boards, 0.0], [l, w, h])];
    let bank = ctx.settings.num("bank") * h * BANK_UP * 0.5;
    if bank > 0.15 && w > BOARDS + 0.2 {
        out.push(cuboid(ctx, 1, [0.0, (w - boards) * 0.4, 0.0], [l, w - boards, bank]));
    }
    out
}

/// The chain-link fence's measures, shared with its art: the turnstile's side, and how far a leaning span leans
/// from upright (radians).
pub mod chain_link_m {
    pub const TURNSTILE: f32 = 1.2;
    pub const LEAN: f32 = 0.95;
}

/// Parts: 0 the mesh, 1 the turnstile. A flat span has no solid (it is walked over); a leaning one a low box.
fn fence_chain_link(ctx: &KitCtx) -> Vec<PartSolid> {
    use chain_link_m::*;
    let [l, w, h] = ctx.size;
    match ctx.settings.text("state") {
        "flat" => Vec::new(),
        "leaning" => vec![cuboid(ctx, 0, [0.0, w / 2.0, 0.0], [l, w / 2.0 + h * LEAN.sin(), h * LEAN.cos()])],
        _ if ctx.settings.flag("turnstile") && l > TURNSTILE + 1.0 => {
            let (g0, g1) = (l / 2.0 - TURNSTILE / 2.0, l / 2.0 + TURNSTILE / 2.0);
            vec![
                cuboid(ctx, 0, [0.0, 0.0, 0.0], [g0, w, h]),
                cuboid(ctx, 0, [g1, 0.0, 0.0], [l, w, h]),
                cuboid(ctx, 1, [g0, w / 2.0 - TURNSTILE / 2.0, 0.0], [g1, w / 2.0 + TURNSTILE / 2.0, h]),
            ]
        }
        _ => vec![PartSolid { part: 0, solid: box_solid(ctx.size) }],
    }
}

/// The fallen tree's measures, shared with its art: the trunk's radius at its foot and the root plate's thickness.
pub mod log_fallen_m {
    pub const TRUNK_R: f32 = 0.5;
    pub const PLATE: f32 = 0.8;
}

/// Parts: 0 the trunk (a low box along the piece), 1 the root plate (the box's whole end at s = 0).
fn log_fallen(ctx: &KitCtx) -> Vec<PartSolid> {
    use log_fallen_m::*;
    let [l, w, h] = ctx.size;
    let r = TRUNK_R.min(h * 0.4);
    let plate = ctx.settings.flag("root_plate");
    let s0 = if plate { PLATE } else { 0.0 };
    let mut out = vec![cuboid(ctx, 0, [s0, w / 2.0 - r, 0.0], [l, w / 2.0 + r, r * 1.6])];
    if plate {
        out.push(cuboid(ctx, 1, [0.0, 0.0, 0.0], [PLATE, w, h]));
    }
    out
}

/// The lift parts' measures, shared with their art: the deck's thickness, the guards' height over it, a cage's
/// roof, the inclined hoist's winch house (its length and height).
pub mod lift_m {
    pub const DECK: f32 = 0.25;
    pub const RAIL: f32 = 1.1;
    pub const ROOF: f32 = 0.08;
    pub const HOUSE: f32 = 3.2;
    pub const HOUSE_H: f32 = 2.6;
}

/// Parts: 0 the deck, 1 the freight car's side guards, 2 a cage's mesh sides (player clips), 3 a cage's roof.
fn lift_platform(ctx: &KitCtx) -> Vec<PartSolid> {
    use lift_m::*;
    let [l, w, h] = ctx.size;
    let mut out = vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, w, DECK])];
    if ctx.settings.text("kind") == "cage" {
        out.push(cuboid(ctx, 2, [0.0, 0.0, DECK], [l, 0.1, h - ROOF]));
        out.push(cuboid(ctx, 2, [0.0, w - 0.1, DECK], [l, w, h - ROOF]));
        out.push(cuboid(ctx, 2, [l - 0.1, 0.1, DECK], [l, w - 0.1, h - ROOF]));
        out.push(cuboid(ctx, 3, [0.0, 0.0, h - ROOF], [l, w, h]));
    } else {
        out.push(cuboid(ctx, 1, [0.3, 0.0, DECK], [l - 0.3, 0.12, DECK + RAIL]));
        out.push(cuboid(ctx, 1, [0.3, w - 0.12, DECK], [l - 0.3, w, DECK + RAIL]));
    }
    out
}

/// Parts: 0 the rails (steps of boxes up the slope), 1 the winch house (its floor and three walls).
fn lift_incline(ctx: &KitCtx) -> Vec<PartSolid> {
    use lift_m::*;
    let [l, w, h] = ctx.size;
    let (house, rise) = (HOUSE.min(l * 0.4), (h - HOUSE_H).max(0.5));
    let run = l - house;
    let gauge = (w * 0.5).min(1.6);
    let steps = (rise / 0.4).ceil().max(1.0) as usize;
    let mut out: Vec<PartSolid> = (0..steps)
        .map(|i| {
            let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let z = rise * u1;
            cuboid(
                ctx,
                0,
                [run * u0, w / 2.0 - gauge / 2.0 - 0.1, (z - 0.4).max(0.0)],
                [run * u1, w / 2.0 + gauge / 2.0 + 0.1, z + 0.2],
            )
        })
        .collect();
    out.push(cuboid(ctx, 1, [run, 0.0, rise], [l, w, rise + 0.14]));
    out.push(cuboid(ctx, 1, [run + 0.9, 0.03, rise + 0.14], [l - 0.03, 0.1, h]));
    out.push(cuboid(ctx, 1, [run + 0.9, w - 0.1, rise + 0.14], [l - 0.03, w - 0.03, h]));
    out.push(cuboid(ctx, 1, [l - 0.1, 0.1, rise + 0.14], [l - 0.03, w - 0.1, h]));
    out
}

/// The hoist mast's measures, shared with its art: a leg's thickness, the gantry's reach and width and how far
/// under the mast's top its floor is, the caged platform's side and height.
pub mod hoist_m {
    pub const LEG: f32 = 0.12;
    pub const GANTRY: f32 = 2.0;
    pub const GANTRY_W: f32 = 1.8;
    pub const GANTRY_DROP: f32 = 1.3;
    pub const CAGE: f32 = 1.4;
    pub const CAGE_H: f32 = 2.2;
}

/// Parts: 0 the lattice (its four legs: bullets pass between them), 1 the gantry floor.
fn hoist_mast(ctx: &KitCtx) -> Vec<PartSolid> {
    use hoist_m::*;
    let [l, w, h] = ctx.size;
    let mut out: Vec<PartSolid> = [(0.0, 0.0), (l - LEG, 0.0), (l - LEG, w - LEG), (0.0, w - LEG)]
        .into_iter()
        .map(|(s, t)| cuboid(ctx, 0, [s, t, 0.0], [s + LEG, t + LEG, h]))
        .collect();
    let z = h - GANTRY_DROP;
    let half = GANTRY_W / 2.0;
    let (lo, hi) = match ctx.settings.text("landing_side") {
        "n" => ([l / 2.0 - half, w + 0.12], [l / 2.0 + half, w + 0.12 + GANTRY]),
        "e" => ([l + 0.12, w / 2.0 - half], [l + 0.12 + GANTRY, w / 2.0 + half]),
        "w" => ([-0.12 - GANTRY, w / 2.0 - half], [-0.12, w / 2.0 + half]),
        _ => ([l / 2.0 - half, -0.12 - GANTRY], [l / 2.0 + half, -0.12]),
    };
    out.push(cuboid(ctx, 1, [lo[0], lo[1], z - 0.12], [hi[0], hi[1], z]));
    out
}

/// The pole line's measures, shared with its art: a pole's radius at its foot.
pub mod pole_m {
    pub const POLE_R: f32 = 0.16;
}

/// Parts: 0 the poles, each a box (none where the line is down).
fn pole_line(ctx: &KitCtx) -> Vec<PartSolid> {
    use pole_m::*;
    let [l, w, h] = ctx.size;
    if ctx.settings.text("state") == "down" {
        return Vec::new();
    }
    let n = (l / ctx.settings.num("every_m").max(5.0)).round().max(1.0) as u32;
    (0..=n)
        .map(|k| {
            let s = POLE_R + (l - 2.0 * POLE_R) * k as f32 / n as f32;
            cuboid(ctx, 0, [s - POLE_R, w / 2.0 - POLE_R, 0.0], [s + POLE_R, w / 2.0 + POLE_R, h])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::build_mode::{BuilderData, Placements, layer};
    use crate::maps::registry::{self, KitMoverPose, MapDef};
    use crate::raid_clock::RaidTime;
    use glam::Vec3;

    #[test]
    fn a_piece_with_a_mover_id_gives_a_level_no_solids() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let doc = |mover: &str| -> Placements {
            ron::from_str(&format!(
                r#"(schema: 2, map_id: "testmap", pieces: [
                    (id: "car", kit: "lift_platform", position: [0, 0, 0], settings: {{ "mover": "{mover}" }}),
                    (id: "mast", kit: "hoist_mast", position: [20, 0, 0]),
                ])"#
            ))
            .unwrap()
        };
        let solids = |mover: &str| {
            let mut level = crate::level::Level::default();
            let applied = layer::apply_to_level(&mut level, &doc(mover), &BuilderData::embedded(), &root).unwrap();
            assert_eq!(applied.kit.len(), 2, "both pieces are placed and drawn");
            assert_eq!(applied.kit[0].mover(), (!mover.is_empty()).then_some(mover));
            (applied.kit_solids.iter().filter(|s| s.piece == "car").count(), applied.kit_solids.len())
        };
        let (car, all) = solids("");
        assert!(car > 0 && all > car, "with no mover id the car collides where it stands");
        let (moving, rest) = solids("pier_lift");
        assert_eq!(moving, 0, "a moving part: the map's scripted movers are its collision");
        assert_eq!(rest, all - car, "the other pieces collide as before");
    }

    fn pose(mover: &str, raid: &RaidTime) -> Option<KitMoverPose> {
        (mover == "pier_lift").then(|| KitMoverPose::moved(Vec3::Y * raid.tick as f32 * 0.01))
    }

    static MOVING: MapDef = MapDef { id: "kit_mover_test_map", kit_mover_pose: pose, ..MapDef::NONE };

    #[test]
    fn a_map_gives_a_mover_pieces_pose_by_the_tick() {
        registry::register(&MOVING);
        let at = |mover: &str, tick: u32| {
            crate::maps::kit_mover_pose("kit_mover_test_map", mover, &RaidTime::new(tick, 60.0))
        };
        assert_eq!(at("pier_lift", 300), Some(KitMoverPose::moved(Vec3::Y * 3.0)));
        assert_eq!(at("other", 300), None, "an id the map does not drive stays where it was placed");
        assert_eq!(crate::maps::kit_mover_pose("no_such_map", "pier_lift", &RaidTime::default()), None);
        // a turn is about the piece's pivot
        let turned = KitMoverPose { offset: Vec3::Y, turn: glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) };
        let p = turned.apply(Vec3::new(10.0, 0.0, 5.0), Vec3::new(11.0, 0.0, 5.0));
        assert!((p - Vec3::new(10.0, 1.0, 4.0)).length() < 1e-4, "{p}");
    }
}
