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
    ("cargo_sledge", cargo_sledge),
    ("tent", tent),
    ("scrap_heap", scrap_heap),
    ("shade_net", shade_net),
    ("goal_post", goal_post),
    ("weighbridge", weighbridge),
    ("pylon_lattice", pylon_lattice),
    ("dune", dune),
    ("sign_board", sign_board),
    ("wall_precast", wall_precast),
    ("rail_track", rail_track),
    ("rail_wagon", rail_wagon),
    ("lifeboat", lifeboat),
    ("furniture_heap", furniture_heap),
    ("lift_bag", lift_bag),
    ("headframe", headframe),
    ("aircraft_tug", aircraft_tug),
    ("air_drop_pallet", air_drop_pallet),
    ("truck", truck),
    ("scanner_arch", scanner_arch),
    ("notice_board", notice_board),
    ("boot_brush_rack", boot_brush_rack),
    ("ropeway_tower", ropeway_tower),
    ("plant_vehicle", plant_vehicle),
    ("tree_snag", tree_snag),
    ("log_pile", log_pile),
    ("fence_deer", fence_deer),
    ("hive_row", hive_row),
    ("culvert", culvert),
    ("luggage_pile", luggage_pile),
    ("hack_console", hack_console),
    ("beam_pad", beam_pad),
    ("drop_pod", drop_pod),
    ("building_shell", super::building::solids),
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
    use super::KitCtx;
    pub const TURNSTILE: f32 = 1.2;
    pub const LEAN: f32 = 0.95;
    /// A gate (KR-025): how far a swing leaf turns when fully open (rad), a slide leaf's offset behind the fence
    /// line (toward +t), a gate post's half side.
    pub const GATE_SWING: f32 = 1.45;
    pub const SLIDE_T: f32 = 0.09;
    pub const GATE_POST: f32 = 0.07;
    /// How high a drift of sand stands against the fence (KR-025 `buried_m`), as a share of the fence's height,
    /// and how far it reaches out each side.
    pub const DRIFT_H: f32 = 0.55;
    pub const DRIFT_OUT: f32 = 1.7;

    /// A standing span's gate: its kind (`swing` or `slide`), where it starts and ends along the span, how far it
    /// is open (0..1). None when the span has no gate, is not standing, has a turnstile, or is too short for it.
    pub fn gate<'a>(ctx: &'a KitCtx) -> Option<(&'a str, f32, f32, f32)> {
        let kind = ctx.settings.text("gate");
        let (len, gm) = (ctx.size[0], ctx.settings.num("gate_m"));
        let turnstile = ctx.settings.flag("turnstile") && len > TURNSTILE + 1.0;
        if kind == "none" || ctx.settings.text("state") != "standing" || turnstile || len < gm + 1.0 {
            return None;
        }
        let g0 = (len * ctx.settings.num("gate_at") - gm / 2.0).clamp(0.5, len - gm - 0.5);
        Some((kind, g0, g0 + gm, ctx.settings.num("gate_open").clamp(0.0, 1.0)))
    }

    /// The buried stretches of a span (KR-025 `buried`): where each starts and ends along it.
    pub fn buried(ctx: &KitCtx) -> Vec<(f32, f32)> {
        super::spans(ctx, "buried")
    }
}

/// Parts: 0 the mesh (a gate's leaves too), 1 the turnstile, 2 a gate's posts, 3 a sand drift. A flat span has no
/// solid (it is walked over); a leaning one a low box. A swing gate's leaves are stepped boxes along where they
/// stand; a slide gate's leaf a thin box behind the fence.
fn fence_chain_link(ctx: &KitCtx) -> Vec<PartSolid> {
    use chain_link_m::*;
    let [l, w, h] = ctx.size;
    let mut drift = Vec::new();
    for (s0, s1) in buried(ctx) {
        let (top, e) = (h * DRIFT_H, (s1 - s0) * 0.18);
        drift.push(cuboid(ctx, 3, [s0, w / 2.0 - DRIFT_OUT * 0.75, 0.0], [s1, w / 2.0 + DRIFT_OUT * 0.75, top * 0.35]));
        drift.push(cuboid(
            ctx,
            3,
            [s0 + e, w / 2.0 - DRIFT_OUT * 0.3, top * 0.35],
            [s1 - e, w / 2.0 + DRIFT_OUT * 0.3, top * 0.8],
        ));
    }
    if let Some((kind, g0, g1, open)) = gate(ctx) {
        let mut out = vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [g0, w, h]), cuboid(ctx, 0, [g1, 0.0, 0.0], [l, w, h])];
        for s in [g0, g1] {
            out.push(cuboid(
                ctx,
                2,
                [s - GATE_POST, w / 2.0 - GATE_POST, 0.0],
                [s + GATE_POST, w / 2.0 + GATE_POST, h],
            ));
        }
        if kind == "slide" {
            let d = open * (g1 - g0);
            out.push(cuboid(
                ctx,
                0,
                [g0 - d - 0.15, w / 2.0 + SLIDE_T - 0.04, 0.0],
                [g1 - d + 0.15, w / 2.0 + SLIDE_T + 0.04, h],
            ));
        } else {
            let (leaf, a) = ((g1 - g0) / 2.0, open * GATE_SWING);
            for (hinge, sign) in [(g0, 1.0f32), (g1, -1.0)] {
                for k in 0..4 {
                    let (u0, u1) = (leaf * k as f32 / 4.0, leaf * (k + 1) as f32 / 4.0);
                    let (sa, sb) = (hinge + sign * u0 * a.cos(), hinge + sign * u1 * a.cos());
                    let (ta, tb) = (w / 2.0 + u0 * a.sin(), w / 2.0 + u1 * a.sin());
                    out.push(cuboid(ctx, 0, [sa.min(sb) - 0.03, ta - 0.03, 0.0], [sa.max(sb) + 0.03, tb + 0.03, h]));
                }
            }
        }
        out.extend(drift);
        return out;
    }
    let mut out = match ctx.settings.text("state") {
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
    };
    out.extend(drift);
    out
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

/// The field pieces' measures, shared with their art (`vetf_art::kit::field`).
pub mod field_m {
    /// The cargo sledge: its deck's top, how far its runners are in from its sides, its tail and its nose (the
    /// upturned tips and the tow bar), how far it rolls when tipped, how far a tipped load lies out past -t.
    pub const SLEDGE_DECK: f32 = 0.52;
    pub const SLEDGE_RUNNER: f32 = 0.25;
    pub const SLEDGE_TAIL: f32 = 0.2;
    pub const SLEDGE_NOSE: f32 = 0.9;
    pub const SLEDGE_TIP: f32 = 1.15;
    pub const SLEDGE_SPILL: f32 = 2.4;
    /// The lifeboat: its cover's rise over the gunwale.
    pub const LIFEBOAT_COVER: f32 = 0.45;
    /// A hung lifeboat's davits: where along the boat they stand (shares of its length), how far past its +t side,
    /// a post's half side and height, the heads' height; swung out, how far the boat hangs past the piece's -t
    /// side and how far it is raised; how far it tips (rad) when one fall is let go.
    pub const DAVIT_S: [f32; 2] = [0.1, 0.88];
    pub const DAVIT_OUT: f32 = 0.45;
    pub const DAVIT_HALF: f32 = 0.14;
    pub const DAVIT_POST: f32 = 2.3;
    pub const DAVIT_H: f32 = 3.6;
    pub const DAVIT_RAIL: f32 = 0.6;
    pub const DAVIT_UP: f32 = 0.5;
    pub const DAVIT_TIP: f32 = 0.95;
    /// The headframe: a lattice leg's side and its chords' thickness, how far the legs' middles are in from the
    /// ends and from the rim's edge (the piece's -t side), the line the cables hang on over the drop (a negative
    /// t), how far the walkway deck is under the frame's top (its handrail's height), the girders' depth under the
    /// deck, and a counterweight's size (along the beam, through, high).
    pub const HEAD_LEG: f32 = 1.6;
    pub const HEAD_CHORD: f32 = 0.24;
    pub const HEAD_LEG_IN: f32 = 1.0;
    pub const HEAD_LEG_T: f32 = 1.0;
    pub const HEAD_OVER: f32 = -1.05;
    pub const HEAD_DECK: f32 = 1.1;
    pub const HEAD_GIRDER: f32 = 1.15;
    pub const HEAD_CW: (f32, f32, f32) = (2.0, 1.0, 5.0);

    /// The frame's height above its foot: its `height_m` setting.
    pub fn head_h(ctx: &crate::kit::KitCtx) -> f32 {
        ctx.settings.num("height_m").max(4.0)
    }

    /// Where a counterweight's top is: high under the girders (the platform down).
    pub fn head_cw_top(h: f32) -> f32 {
        h - HEAD_DECK - HEAD_GIRDER - 1.0
    }
    /// The aircraft tug: its tow bar's length, its body's top, a wheel's radius, how deep it sits when bogged.
    pub const TUG_BAR: f32 = 1.0;
    pub const TUG_BODY: f32 = 0.9;
    pub const TUG_WHEEL: f32 = 0.4;
    pub const TUG_SINK: f32 = 0.42;
    /// The air drop pallet: its crushed pad's height, where its parachute starts past the -s end and how far it
    /// reaches.
    pub const PAD: f32 = 0.16;
    pub const CHUTE_NEAR: f32 = 0.9;
    pub const CHUTE_REACH: f32 = 4.6;
    /// A tarp shelter (the tent's `kind: tarp`): a pole's thickness, and how far the low edge of a flat one is
    /// under the high one.
    pub const TARP_POLE: f32 = 0.1;
    pub const TARP_DROP: f32 = 0.4;
}

/// Parts: 0 the sledge, 1 its load.
fn cargo_sledge(ctx: &KitCtx) -> Vec<PartSolid> {
    use field_m::*;
    let [l, w, h] = ctx.size;
    let (tail, nose) = (SLEDGE_TAIL, l - SLEDGE_NOSE);
    if ctx.settings.flag("tipped") {
        // on its side: one box as high as the raised runner
        return vec![cuboid(ctx, 0, [tail, 0.0, 0.0], [nose, w * 0.5, (w * SLEDGE_TIP.sin()).min(h + 0.6)])];
    }
    let mut out = vec![cuboid(ctx, 0, [tail, 0.0, 0.0], [nose, w, SLEDGE_DECK])];
    if ctx.settings.text("load") != "none" {
        out.push(cuboid(ctx, 1, [tail + 0.2, 0.2, SLEDGE_DECK], [nose - 0.2, w - 0.2, h]));
    }
    out
}

/// Parts: 0 the tent: a low box and a narrower one up to near the ridge.
fn tent(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    if ctx.settings.text("kind") == "tarp" {
        // a tarp shelter: two poles along +t, and two shorter ones along -t where it is not a lean-to
        use field_m::{TARP_DROP, TARP_POLE};
        let mut out = Vec::new();
        for s in [0.0, l - TARP_POLE] {
            out.push(cuboid(ctx, 0, [s, w - TARP_POLE, 0.0], [s + TARP_POLE, w, h]));
            if !ctx.settings.flag("lean") {
                out.push(cuboid(ctx, 0, [s, 0.0, 0.0], [s + TARP_POLE, TARP_POLE, h - TARP_DROP]));
            }
        }
        return out;
    }
    vec![
        cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, w, h * 0.45]),
        cuboid(ctx, 0, [l * 0.2, w * 0.25, h * 0.45], [l * 0.8, w * 0.75, h * 0.9]),
    ]
}

/// Parts: 0 the heap: a low box and a smaller one on it.
fn scrap_heap(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    // part 1: the heap as masonry rubble (KR-026)
    let part = (ctx.settings.text("kind") == "masonry") as usize;
    vec![
        cuboid(ctx, part, [0.0, 0.0, 0.0], [l, w, h * 0.5]),
        cuboid(ctx, part, [l * 0.2, w * 0.2, h * 0.5], [l * 0.8, w * 0.8, h * 0.85]),
    ]
}

/// Parts: 0 the frame (each lattice leg's four chords, the walkway deck, the girder over the drop), 1 the
/// counterweights in front of the legs.
fn headframe(ctx: &KitCtx) -> Vec<PartSolid> {
    use field_m::*;
    let [l, _, _] = ctx.size;
    let h = head_h(ctx);
    let (deck, half) = (h - HEAD_DECK, HEAD_LEG / 2.0);
    let girder = deck - HEAD_GIRDER;
    let mut out = Vec::new();
    for s in [HEAD_LEG_IN, l - HEAD_LEG_IN] {
        for (a, b) in [(s - half, HEAD_LEG_T - half), (s + half - HEAD_CHORD, HEAD_LEG_T - half)] {
            for t in [b, b + HEAD_LEG - HEAD_CHORD] {
                out.push(cuboid(ctx, 0, [a, t, 0.0], [a + HEAD_CHORD, t + HEAD_CHORD, girder]));
            }
        }
    }
    out.push(cuboid(ctx, 0, [0.0, -0.7, deck - 0.15], [l, HEAD_LEG_T + 1.0, deck]));
    out.push(cuboid(ctx, 0, [0.0, HEAD_OVER - 0.85, girder], [l, HEAD_OVER - 0.35, deck]));
    if ctx.settings.flag("counterweights") {
        let top = head_cw_top(h);
        for s in [HEAD_LEG_IN, l - HEAD_LEG_IN] {
            out.push(cuboid(
                ctx,
                1,
                [s - HEAD_CW.0 / 2.0, HEAD_OVER - HEAD_CW.1 / 2.0, (top - HEAD_CW.2).max(0.0)],
                [s + HEAD_CW.0 / 2.0, HEAD_OVER + HEAD_CW.1 / 2.0, top],
            ));
        }
    }
    out
}

/// Parts: 0 the body (the tow bar does not collide).
fn aircraft_tug(ctx: &KitCtx) -> Vec<PartSolid> {
    use field_m::*;
    let [l, w, _] = ctx.size;
    let sink = if ctx.settings.flag("bogged") { TUG_SINK } else { 0.0 };
    vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [l - TUG_BAR, w, TUG_BODY + 0.2 - sink])]
}

/// Parts: 0 the boxes on their pallet (the parachute does not collide).
fn air_drop_pallet(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    let top = if ctx.settings.flag("burst") { h * 0.6 } else { h };
    vec![cuboid(ctx, 0, [0.1, 0.1, 0.0], [l - 0.1, w - 0.1, top])]
}

/// The truck's measures, shared with its art (`vetf_art::kit::trucks`). A vehicle's front is at +s.
pub mod truck_m {
    /// A wheel's radius; a pickup's.
    pub const R: f32 = 0.5;
    pub const PICKUP_R: f32 = 0.38;
    /// A deck's top; a low-loader's low deck and the length of its neck; a log truck's bunks' top.
    pub const DECK: f32 = 0.95;
    pub const LOW_DECK: f32 = 0.62;
    pub const NECK: f32 = 1.6;
    pub const BUNK: f32 = 1.08;
    /// The cab: its length, its windows' sill, its top at most, its roof's thickness.
    pub const CAB_L: f32 = 2.2;
    pub const SILL: f32 = 1.65;
    pub const CAB_TOP: f32 = 2.9;
    pub const ROOF: f32 = 0.25;
    /// A bus's floor line and its windows' sill; a coach's sill; the height a roof rack's bags take.
    pub const BUS_FLOOR: f32 = 0.35;
    pub const BUS_SILL: f32 = 1.3;
    pub const COACH_SILL: f32 = 1.55;
    pub const ROOF_BAGS: f32 = 0.4;
    /// A pickup's cab along its length (two shares) and its windows' sill.
    pub const PICKUP_CAB: (f32, f32) = (0.36, 0.7);
    pub const PICKUP_SILL: f32 = 1.12;
    /// A flat bed's headboard's top, a bucket truck's lockers' top.
    pub const HEADBOARD: f32 = 2.0;
    pub const LOCKER: f32 = 1.6;
    /// A log's radius on the bed, a bag's height.
    pub const LOG_R: f32 = 0.22;
    pub const BAG_H: f32 = 0.22;

    pub struct Layout {
        /// Where the bed ends, behind the cab.
        pub bed_end: f32,
        /// The bed a load lies on: `s0, s1, t0, t1` and its top; none for a kind that carries no load.
        pub bed: Option<[f32; 5]>,
    }

    pub fn layout(kind: &str, [len, wid, _]: [f32; 3]) -> Layout {
        let bed_end = len - CAB_L - 0.15;
        let bed = match kind {
            "flat" => Some([0.2, bed_end - 0.3, 0.15, wid - 0.15, DECK]),
            "log" => Some([0.2, bed_end - 0.3, 0.15, wid - 0.15, BUNK]),
            "lowloader" => Some([0.3, bed_end - NECK - 0.3, 0.2, wid - 0.2, LOW_DECK]),
            "pickup" => Some([0.15, len * PICKUP_CAB.0 - 0.15, 0.15, wid - 0.15, 0.8]),
            _ => None,
        };
        Layout { bed_end, bed }
    }

    /// Rows of logs for a load of `amt` on a bed at `z` under `h`.
    pub fn log_rows(amt: f32, z: f32, h: f32) -> u32 {
        let fit = (((h - z) / LOG_R - 2.0) / 1.75).floor().max(0.0) as u32 + 1;
        ((amt * 4.0).ceil() as u32).clamp(1, fit)
    }

    /// Layers of bags for a load of `amt`.
    pub fn bag_layers(amt: f32) -> u32 {
        ((amt * 4.0).ceil() as u32).max(1)
    }
}

/// Parts: 0 the body, 1 the windows (glass), 2 a load of logs, 3 a load of hull ribs, 4 a load of bags.
fn truck(ctx: &KitCtx) -> Vec<PartSolid> {
    use truck_m::*;
    let [l, w, h] = ctx.size;
    let kind = ctx.settings.text("kind");
    let lay = layout(kind, ctx.size);
    let mut out = Vec::new();
    let cabin = |out: &mut Vec<PartSolid>, s0: f32, s1: f32, z0: f32, sill: f32, top: f32| {
        out.push(cuboid(ctx, 0, [s0, 0.0, z0], [s1, w, sill]));
        out.push(cuboid(ctx, 1, [s0, 0.0, sill], [s1, w, top - ROOF]));
        out.push(cuboid(ctx, 0, [s0, 0.0, top - ROOF], [s1, w, top]));
    };
    match kind {
        "bus" | "coach" => {
            let top = if ctx.settings.flag("roof_bags") { h - ROOF_BAGS } else { h };
            cabin(&mut out, 0.0, l, BUS_FLOOR, if kind == "coach" { COACH_SILL } else { BUS_SILL }, top);
        }
        "pickup" => {
            out.push(cuboid(ctx, 0, [0.0, 0.0, 0.2], [l, w, PICKUP_SILL]));
            cabin(&mut out, l * PICKUP_CAB.0, l * PICKUP_CAB.1, PICKUP_SILL, PICKUP_SILL + 0.01, h);
        }
        _ => {
            cabin(&mut out, l - CAB_L, l, 0.3, SILL, h.min(CAB_TOP));
            let be = lay.bed_end;
            match kind {
                "lowloader" => {
                    out.push(cuboid(ctx, 0, [0.0, 0.0, 0.2], [be - NECK, w, LOW_DECK]));
                    out.push(cuboid(ctx, 0, [be - NECK, 0.0, 0.3], [l - CAB_L, w, DECK]));
                }
                "mixer" => {
                    let r0 = (w / 2.0 - 0.1).min(1.15);
                    out.push(cuboid(ctx, 0, [0.0, 0.0, 0.3], [l - CAB_L, w, DECK]));
                    out.push(cuboid(ctx, 0, [0.7, w / 2.0 - r0, DECK], [be - 0.3, w / 2.0 + r0, h.min(3.3)]));
                }
                "bucket" => out.push(cuboid(ctx, 0, [0.0, 0.0, 0.3], [l - CAB_L, w, LOCKER])),
                _ => {
                    out.push(cuboid(ctx, 0, [0.0, 0.0, 0.3], [l - CAB_L, w, DECK]));
                    out.push(cuboid(ctx, 0, [be - 0.1, 0.05, DECK], [be, w - 0.05, HEADBOARD]));
                }
            }
        }
    }
    if let Some([s0, s1, t0, t1, z]) = lay.bed {
        let amt = ctx.settings.num("load_amt").clamp(0.0, 1.0);
        match ctx.settings.text("load") {
            "logs" => {
                let top = z + LOG_R * (2.0 + 1.75 * (log_rows(amt, z, h) - 1) as f32);
                out.push(cuboid(ctx, 2, [s0, t0, z], [s1, t1, top]));
            }
            "hull_ribs" => out.push(cuboid(ctx, 3, [s0, t0, z], [s1, t1, z + 0.3])),
            "bags" | "spilled" => {
                let layers = bag_layers(amt).saturating_sub(1).max(1);
                out.push(cuboid(ctx, 4, [s0, t0, z], [s1, t1, z + BAG_H * layers as f32]));
            }
            _ => {}
        }
    }
    out
}

/// Parts: 0 the hull, 1 the davits' posts. On its chocks or stowed under its davits the hull is the piece's box;
/// swung out it hangs past the -t side; hanging by one fall only its upper half, by the bow, is solid.
fn lifeboat(ctx: &KitCtx) -> Vec<PartSolid> {
    use field_m::*;
    let [l, w, h] = ctx.size;
    let hang = ctx.settings.text("hang");
    let mut out = Vec::new();
    match hang {
        "at_rail" => out.push(cuboid(ctx, 0, [0.0, -(w + DAVIT_RAIL), DAVIT_UP], [l, -DAVIT_RAIL, DAVIT_UP + h])),
        "one_fall" => out.push(cuboid(ctx, 0, [l * 0.5, -(w + DAVIT_RAIL), 0.0], [l, -DAVIT_RAIL, DAVIT_H * 0.8])),
        _ => out.push(PartSolid { part: 0, solid: box_solid(ctx.size) }),
    }
    if hang != "none" {
        let t = w + DAVIT_OUT;
        for u in DAVIT_S {
            let s = l * u;
            out.push(cuboid(
                ctx,
                1,
                [s - DAVIT_HALF, t - DAVIT_HALF, 0.0],
                [s + DAVIT_HALF, t + DAVIT_HALF, DAVIT_POST],
            ));
        }
    }
    out
}

/// The ship pieces' measures, shared with their art (`vetf_art::kit::ship`): a cargo net's mesh; a lift bag let
/// down (its heap's height), floating (how far up its neck is, a share of the height) and staked (its top, a
/// share of the height).
pub mod ship_m {
    pub const NET_MESH: f32 = 0.6;
    pub const BAG_FLAT: f32 = 0.4;
    pub const BAG_FLOAT: f32 = 0.3;
    pub const BAG_STAKED: f32 = 0.85;
}

/// Parts: 0 the heap, as stepped boxes: a low one over the footprint, a higher one against the wall at +t when it
/// leans there, else over the middle.
fn furniture_heap(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    let low = cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, w, h * 0.4]);
    if ctx.settings.flag("lean") {
        vec![low, cuboid(ctx, 0, [l * 0.1, w * 0.45, h * 0.4], [l * 0.9, w, h * 0.85])]
    } else {
        vec![low, cuboid(ctx, 0, [l * 0.2, w * 0.2, h * 0.4], [l * 0.8, w * 0.8, h * 0.8])]
    }
}

/// Parts: 0 the bag: let down a low heap, staked a box on the ground, floating a box over head height on its
/// tether (the tether and the anchor do not collide).
fn lift_bag(ctx: &KitCtx) -> Vec<PartSolid> {
    use ship_m::*;
    let [l, w, h] = ctx.size;
    match ctx.settings.text("state") {
        "flat" => vec![cuboid(ctx, 0, [l * 0.05, w * 0.05, 0.0], [l * 0.95, w * 0.95, BAG_FLAT * 0.7])],
        "staked" => vec![cuboid(ctx, 0, [l * 0.12, w * 0.12, 0.0], [l * 0.88, w * 0.88, h * BAG_STAKED])],
        _ => vec![cuboid(ctx, 0, [l * 0.12, w * 0.12, h * (BAG_FLOAT + 0.1)], [l * 0.88, w * 0.88, h])],
    }
}

/// The precast wall's measures, shared with its art: a post's side, a panel's thickness, how high a broken
/// panel's stub and rubble collide.
pub mod wall_m {
    pub const POST: f32 = 0.3;
    pub const PANEL_T: f32 = 0.14;
    pub const STUB: f32 = 0.45;

    /// How many panels a wall `len` long has, at about `panel_m` each.
    pub fn panels(len: f32, panel_m: f32) -> u32 {
        (len / panel_m.max(1.0)).round().max(1.0) as u32
    }

    /// Which of the wall's `n` panels are broken: those a breach (a stretch `from..to` along the wall) touches.
    pub fn broken(len: f32, n: u32, breaches: &[(f32, f32)]) -> Vec<bool> {
        let pitch = len / n as f32;
        (0..n)
            .map(|k| breaches.iter().any(|&(a, b)| a < (k + 1) as f32 * pitch - 0.05 && b > k as f32 * pitch + 0.05))
            .collect()
    }
}

/// A list setting of stretches along the piece, each `(from_m, to_m)`: those at least half a metre long, inside the
/// piece's length.
pub fn spans(ctx: &KitCtx, key: &str) -> Vec<(f32, f32)> {
    use super::Value;
    let len = ctx.size[0];
    ctx.settings
        .list(key)
        .iter()
        .filter_map(|v| match v {
            Value::List(l) => match l.as_slice() {
                [Value::Num(a), Value::Num(b)] => Some(((*a as f32).clamp(0.0, len), (*b as f32).clamp(0.0, len))),
                _ => None,
            },
            _ => None,
        })
        .map(|(a, b)| (a.min(b), a.max(b)))
        .filter(|(a, b)| b - a >= 0.5)
        .collect()
}

/// Parts: 0 the wall. Whole panels stand to the piece's height; a breach's broken panels are a low stub.
fn wall_precast(ctx: &KitCtx) -> Vec<PartSolid> {
    use wall_m::*;
    let [l, w, h] = ctx.size;
    let n = panels(l, ctx.settings.num("panel_m"));
    let gone = broken(l, n, &spans(ctx, "breach"));
    if !gone.contains(&true) {
        return whole_box(ctx);
    }
    // one box for each run of whole panels and each run of broken ones
    let mut out = Vec::new();
    let mut from = 0;
    for k in 1..=n as usize {
        if k == n as usize || gone[k] != gone[from] {
            let (s0, s1) = (l * from as f32 / n as f32, l * k as f32 / n as f32);
            out.push(cuboid(ctx, 0, [s0, 0.0, 0.0], [s1, w, if gone[from] { STUB } else { h }]));
            from = k;
        }
    }
    out
}

/// The rail set's measures, shared with its art: the ballast bed's height, a rail's height over it, a wagon
/// wheel's radius, a wagon's deck height over the rail, how far a wagon rolls over when fully derailed (rad), a
/// muck car's tub foot over the rail, where a buffer stop's block starts (a share of its length).
pub mod rail_m {
    pub const BED: f32 = 0.16;
    pub const RAIL: f32 = 0.15;
    pub const WHEEL: f32 = 0.42;
    pub const DECK: f32 = 1.15;
    pub const TIP: f32 = 1.2;
    pub const MUCK_DECK: f32 = 0.44;
    pub const STOP_BLOCK: f32 = 0.6;

    pub fn gauge(kind: &str) -> f32 {
        if kind == "narrow" { 0.75 } else { 1.435 }
    }

    /// A wagon's own frame for `derailed` d (0..1): its shift along t, its foot's height, its roll about s (rad).
    /// On the rails it stands on the rail's top; off them it lies beside the track, dug in a little.
    pub fn wagon_frame(d: f32) -> (f32, f32, f32) {
        (-0.3 * d, (BED + RAIL) * (1.0 - d) - 0.12 * d, TIP * d)
    }
}

/// Parts: 0 the ballast bed (a low step; the rails and sleepers on it do not collide).
fn rail_track(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, _] = ctx.size;
    vec![cuboid(ctx, 0, [0.0, 0.28, 0.0], [l, w - 0.28, rail_m::BED])]
}

/// Parts: 0 the underframe with its bogies, 1 the body over the deck (a ballast box, a pod, a muck car's tub),
/// 2 a flat's plank deck. Each is the box round where that part stands, also when the wagon lies derailed.
fn rail_wagon(ctx: &KitCtx) -> Vec<PartSolid> {
    use rail_m::*;
    let [l, w, h] = ctx.size;
    let kind = ctx.settings.text("kind");
    let (dt, z0, a) = wagon_frame(ctx.settings.num("derailed").clamp(0.0, 1.0));
    // the box round the wagon's slice t0..t1, z0..z1 once it is rolled by `a` about its -t foot
    let rolled = |part: usize, t0: f32, t1: f32, lo: f32, hi: f32| {
        let (c, s) = (a.cos(), a.sin());
        let pts = [(t0, lo), (t1, lo), (t1, hi), (t0, hi)].map(|(t, z)| (t * c - z * s, t * s + z * c));
        let (ta, tb) =
            (pts.iter().map(|p| p.0).fold(f32::MAX, f32::min), pts.iter().map(|p| p.0).fold(f32::MIN, f32::max));
        let (za, zb) =
            (pts.iter().map(|p| p.1).fold(f32::MAX, f32::min), pts.iter().map(|p| p.1).fold(f32::MIN, f32::max));
        cuboid(ctx, part, [0.0, ta + dt, (za + z0).max(0.0)], [l, tb + dt, zb + z0])
    };
    match kind {
        "muck" => vec![rolled(0, w * 0.15, w * 0.85, 0.0, MUCK_DECK), rolled(1, 0.0, w, MUCK_DECK, h)],
        "flat" => vec![rolled(0, 0.0, w, 0.0, DECK - 0.13), rolled(2, 0.0, w, DECK - 0.13, DECK)],
        _ => vec![rolled(0, 0.0, w, 0.0, DECK), rolled(1, w * 0.08, w * 0.92, DECK, h)],
    }
}

/// The lattice pylon's measures, shared with its art: where its taper ends (a share of its height), the body's
/// half side above that, where a fallen one breaks, where the body ends under the peak, the three cross-arm
/// levels (a share of the height, the arm's reach as a share of the width), an arm's rise, a string's length.
pub mod pylon_m {
    pub const WAIST: f32 = 0.5;
    pub const TOP_HALF: f32 = 0.7;
    pub const HINGE: f32 = 0.2;
    pub const BODY_TOP: f32 = 0.95;
    pub const ARMS: [(f32, f32); 3] = [(0.66, 0.62), (0.79, 0.8), (0.92, 0.58)];
    pub const ARM_RISE: f32 = 1.5;
    pub const STRING: f32 = 1.5;

    /// The tower's half sides (s, t) at height `z`.
    pub fn half(size: [f32; 3], z: f32) -> (f32, f32) {
        let k = (z / (size[2] * WAIST)).clamp(0.0, 1.0);
        (size[0] / 2.0 + (TOP_HALF - size[0] / 2.0) * k, size[1] / 2.0 + (TOP_HALF - size[1] / 2.0) * k)
    }

    /// How far over a fallen tower's upper part lies (rad, about t, toward +s): its peak about a metre up.
    pub fn fall(h: f32) -> f32 {
        ((1.0 - h * HINGE) / (h - h * HINGE)).clamp(-1.0, 1.0).acos()
    }
}

/// Parts: 0 the tower. Standing: each leg as stepped boxes up to the waist (bullets and players pass between
/// them), the body above as one box; the arms and wires do not collide. Down: the stub's legs, and stepped boxes
/// along where the rest lies toward +s.
fn pylon_lattice(ctx: &KitCtx) -> Vec<PartSolid> {
    use pylon_m::*;
    let [l, w, h] = ctx.size;
    let (cs, ct) = (l / 2.0, w / 2.0);
    let down = ctx.settings.text("state") == "down";
    let (waist, hinge) = (h * WAIST, h * HINGE);
    let mut out = Vec::new();
    let steps = if down { 2 } else { 5 };
    let top = if down { hinge } else { waist };
    for b in 0..steps {
        let (za, zb) = (top * b as f32 / steps as f32, top * (b + 1) as f32 / steps as f32);
        let ((ax, ay), (bx, by)) = (half(ctx.size, za), half(ctx.size, zb));
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let (x0, x1) = (cs + sx * ax.min(bx) - 0.14, cs + sx * ax.max(bx) + 0.14);
            let (y0, y1) = (ct + sy * ay.min(by) - 0.14, ct + sy * ay.max(by) + 0.14);
            out.push(cuboid(ctx, 0, [x0.min(x1), y0.min(y1), za], [x0.max(x1), y0.max(y1), zb]));
        }
    }
    if down {
        let reach = (h - hinge) * fall(h).sin();
        for k in 0..4 {
            let (u0, u1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let zc = hinge * (1.0 - (u0 + u1) / 2.0) + 0.5;
            let wide = half(ctx.size, hinge + (h - hinge) * u0).1 + 0.2;
            out.push(cuboid(
                ctx,
                0,
                [cs + reach * u0, ct - wide, (zc - wide).max(0.0)],
                [cs + reach * u1, ct + wide, zc + wide],
            ));
        }
    } else {
        out.push(cuboid(
            ctx,
            0,
            [cs - TOP_HALF - 0.1, ct - TOP_HALF - 0.1, waist],
            [cs + TOP_HALF + 0.1, ct + TOP_HALF + 0.1, h * BODY_TOP],
        ));
    }
    out
}

/// The dune's shape, shared with its art.
pub mod dune_m {
    /// The sand's height at (s, t) of a dune of this size. A barchan: the wind from -s, a gentle windward slope up
    /// to a crest that bends forward into two horns, a steep slip face in its lee. A drift: piled against a wall
    /// on its +t side, tailing off toward -t and both ends.
    pub fn height(kind: &str, size: [f32; 3], s: f32, t: f32) -> f32 {
        let [len, wid, h] = size;
        let u = (s / len).clamp(0.0, 1.0);
        if kind == "drift" {
            let v = (t / wid).clamp(0.0, 1.0);
            return h * v.powf(1.3) * (u * std::f32::consts::PI).sin().max(0.0).powf(0.6);
        }
        let v = (2.0 * t / wid - 1.0).clamp(-1.0, 1.0);
        let crest = 0.6 + 0.3 * v * v;
        let rise = if u < crest {
            let x = u / crest;
            x * x * (3.0 - 2.0 * x)
        } else {
            (1.0 - (u - crest) / 0.12).max(0.0)
        };
        h * (1.0 - v * v).max(0.0).powf(0.8) * rise
    }
}

/// Parts: 0 the sand, as columns under its surface (steps a player walks up on the windward side; the slip face
/// is a drop).
fn dune(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, _] = ctx.size;
    let kind = ctx.settings.text("kind");
    let (nx, ny) = (10, 6);
    let mut out = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (s0, s1) = (l * i as f32 / nx as f32, l * (i + 1) as f32 / nx as f32);
            let (t0, t1) = (w * j as f32 / ny as f32, w * (j + 1) as f32 / ny as f32);
            let z = dune_m::height(kind, ctx.size, (s0 + s1) / 2.0, (t0 + t1) / 2.0) * 0.94;
            if z > 0.1 {
                out.push(cuboid(ctx, 0, [s0, t0, 0.0], [s1, t1, z]));
            }
        }
    }
    out
}

/// The sign's measures, shared with its art: a post's half side; by kind, where the board's foot and top are
/// (shares of the height) and how many posts carry it.
pub mod sign_m {
    pub const POST: f32 = 0.05;

    pub fn board(kind: &str) -> (f32, f32, u32) {
        match kind {
            "map_board" => (0.3, 1.0, 2),
            "direction" => (0.5, 0.98, 2),
            _ => (0.74, 0.98, 1),
        }
    }
}

/// Parts: 0 the board, 1 its posts.
fn sign_board(ctx: &KitCtx) -> Vec<PartSolid> {
    use sign_m::*;
    let [l, w, h] = ctx.size;
    let (z0, z1, posts) = board(ctx.settings.text("kind"));
    let mut out = vec![cuboid(ctx, 0, [0.0, w / 2.0 - 0.06, h * z0], [l, w / 2.0 + 0.06, h * z1])];
    let at = if posts == 1 { vec![l / 2.0] } else { vec![POST + 0.02, l - POST - 0.02] };
    for s in at {
        out.push(cuboid(ctx, 1, [s - POST, w / 2.0 - POST, 0.0], [s + POST, w / 2.0 + POST + 0.03, h * z0]));
    }
    out
}

/// The small props' measures, shared with their art (`vetf_art::kit::small`): a shade net's post (its half side)
/// and how many pairs a net of a length has; a weighbridge's ramp length, deck height, kerb width and height.
pub mod small_m {
    pub const SHADE_POST: f32 = 0.05;
    /// A goal: its posts and crossbar, half as thick as this.
    pub const GOAL_BAR: f32 = 0.06;
    pub const WEIGH_RAMP: f32 = 1.6;
    pub const WEIGH_DECK: f32 = 0.22;
    pub const WEIGH_KERB: f32 = 0.3;
    pub const WEIGH_KERB_H: f32 = 0.42;

    pub fn shade_posts(len: f32) -> u32 {
        ((len / 3.5).round() as u32 + 1).max(2)
    }
}

/// Parts: 0 the posts (the net and its guys do not collide).
fn shade_net(ctx: &KitCtx) -> Vec<PartSolid> {
    use small_m::*;
    let [l, w, h] = ctx.size;
    let n = shade_posts(l);
    let mut out = Vec::new();
    for k in 0..n {
        let s = SHADE_POST + (l - 2.0 * SHADE_POST) * k as f32 / (n - 1) as f32;
        for t in [SHADE_POST, w - SHADE_POST] {
            out.push(cuboid(ctx, 0, [s - SHADE_POST, t - SHADE_POST, 0.0], [s + SHADE_POST, t + SHADE_POST, h]));
        }
    }
    out
}

/// Parts: 0 the posts and the crossbar. The stays, the ground bar and the net stop nothing.
fn goal_post(ctx: &KitCtx) -> Vec<PartSolid> {
    use small_m::GOAL_BAR as B;
    let [l, _, h] = ctx.size;
    vec![
        cuboid(ctx, 0, [0.0, 0.0, 0.0], [2.0 * B, 2.0 * B, h]),
        cuboid(ctx, 0, [l - 2.0 * B, 0.0, 0.0], [l, 2.0 * B, h]),
        cuboid(ctx, 0, [2.0 * B, 0.0, h - 2.0 * B], [l - 2.0 * B, 2.0 * B, h]),
    ]
}

/// Parts: 0 the kerbs, 1 the deck (a low step, with a half-height step for each ramp).
fn weighbridge(ctx: &KitCtx) -> Vec<PartSolid> {
    use small_m::*;
    let [l, w, _] = ctx.size;
    vec![
        cuboid(ctx, 0, [WEIGH_RAMP * 0.5, 0.0, 0.0], [l - WEIGH_RAMP * 0.5, WEIGH_KERB, WEIGH_KERB_H]),
        cuboid(ctx, 0, [WEIGH_RAMP * 0.5, w - WEIGH_KERB, 0.0], [l - WEIGH_RAMP * 0.5, w, WEIGH_KERB_H]),
        cuboid(ctx, 1, [WEIGH_RAMP * 0.5, WEIGH_KERB, 0.0], [l - WEIGH_RAMP * 0.5, w - WEIGH_KERB, WEIGH_DECK * 0.5]),
        cuboid(ctx, 1, [WEIGH_RAMP, WEIGH_KERB, WEIGH_DECK * 0.5], [l - WEIGH_RAMP, w - WEIGH_KERB, WEIGH_DECK]),
    ]
}

/// The gate pieces' measures, shared with their art (`vetf_art::kit::gate`): the scanner arch's columns' width
/// and its lintel's depth, the notice board's foot and half thickness, the boot-brush rack's brushes' height.
pub mod gate_m {
    pub const ARCH_COL: f32 = 0.22;
    pub const ARCH_LINTEL: f32 = 0.26;
    pub const BOARD_Z0: f32 = 0.85;
    pub const BOARD_HALF: f32 = 0.025;
    pub const BRUSH_BASE: f32 = 0.3;
}

/// Parts: 0 the frame (two columns and the lintel); a player walks through between them.
fn scanner_arch(ctx: &KitCtx) -> Vec<PartSolid> {
    use gate_m::*;
    let [l, w, h] = ctx.size;
    vec![
        cuboid(ctx, 0, [0.0, 0.0, 0.0], [ARCH_COL, w, h]),
        cuboid(ctx, 0, [l - ARCH_COL, 0.0, 0.0], [l, w, h]),
        cuboid(ctx, 0, [ARCH_COL, 0.0, h - ARCH_LINTEL], [l - ARCH_COL, w, h]),
    ]
}

/// Parts: 0 the board and its two legs.
fn notice_board(ctx: &KitCtx) -> Vec<PartSolid> {
    use gate_m::*;
    let [l, w, h] = ctx.size;
    let ct = w / 2.0;
    vec![
        cuboid(ctx, 0, [0.14, ct - BOARD_HALF - 0.02, BOARD_Z0], [l - 0.14, ct + BOARD_HALF + 0.02, h - 0.14]),
        cuboid(ctx, 0, [0.07, ct - 0.05, 0.0], [0.17, ct + 0.05, h - 0.1]),
        cuboid(ctx, 0, [l - 0.17, ct - 0.05, 0.0], [l - 0.07, ct + 0.05, h - 0.1]),
    ]
}

/// Parts: 0 the tray with its brushes, as one low box.
fn boot_brush_rack(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, _] = ctx.size;
    vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, w, gate_m::BRUSH_BASE + 0.12])]
}

/// The woods pieces' measures, shared with their art (`vetf_art::kit::woods`).
pub mod woods_m {
    /// A ropeway span's hand car: its length, its width, how far its floor hangs under the rope.
    pub const CAR_LEN: f32 = 1.6;
    pub const CAR_WID: f32 = 1.2;
    pub const CAR_DROP: f32 = 1.8;
    /// The ropeway tower: where its A-frame stands along the piece (a share of its length), a leg's thickness,
    /// the winch hut along s and its half width.
    pub const ROPE_AT: f32 = 0.55;
    pub const ROPE_LEG: f32 = 0.4;
    pub const ROPE_HUT: (f32, f32) = (0.3, 2.3);
    pub const ROPE_HUT_HALF: f32 = 0.9;
    /// The topped tree: its trunk's place along the piece and its radius at the foot.
    pub const SNAG_AT: f32 = 1.0;
    pub const SNAG_R: f32 = 0.45;
    /// A cribbing timber's side; a stacked log's radius at most.
    pub const CRIB: f32 = 0.25;
    pub const LOG_PILE_R: f32 = 0.3;
    /// The deer fence: a bay's length at most, a post's radius, the stile's half length along the fence and how
    /// far its ladders stand out from the fence.
    pub const DEER_BAY: f32 = 3.0;
    pub const DEER_POST: f32 = 0.08;
    pub const STILE_HALF: f32 = 0.36;
    pub const STILE_OUT: f32 = 1.0;
    /// The hives' stand's height; a culvert's headwall's thickness.
    pub const HIVE_STAND: f32 = 0.3;
    pub const CULV_WALL: f32 = 0.5;

    /// A log pile's logs: their radius, how many lie in the bottom row, how many rows.
    pub fn log_rows([_, wid, h]: [f32; 3]) -> (f32, u32, u32) {
        let r = LOG_PILE_R.min(wid / 4.0);
        let n0 = (wid / (2.0 * r)).floor().max(1.0) as u32;
        let rows = (((h / r - 2.0) / 1.75).floor().max(0.0) as u32 + 1).min(n0);
        (r, n0, rows)
    }

    /// The culvert's pipe's inner radius: its `r` setting, kept inside the headwalls.
    pub fn culvert_r(ctx: &crate::kit::KitCtx) -> f32 {
        let [len, _, h] = ctx.size;
        ctx.settings.num("r").clamp(0.6, ((h - 0.3) / 2.0).min(len / 2.0 - 0.5).max(0.6))
    }
}

/// Parts: 0 timber legs, 1 steel legs, 2 the winch hut, 3 the anchor block.
fn ropeway_tower(ctx: &KitCtx) -> Vec<PartSolid> {
    use woods_m::*;
    let [l, w, h] = ctx.size;
    let part = if ctx.settings.text("style") == "steel" { 1 } else { 0 };
    let (cs, ct, apex) = (l * ROPE_AT, w / 2.0, h - 0.6);
    let mut out = Vec::new();
    // each leaning leg as three stepped boxes
    for foot in [0.2, w - 0.2] {
        for k in 0..3 {
            let (u0, u1) = (k as f32 / 3.0, (k + 1) as f32 / 3.0);
            let (a, b) = (foot + (ct - foot) * u0, foot + (ct - foot) * u1);
            let half = ROPE_LEG / 2.0;
            out.push(cuboid(
                ctx,
                part,
                [cs - half, a.min(b) - half, apex * u0],
                [cs + half, a.max(b) + half, apex * u1],
            ));
        }
    }
    out.push(cuboid(ctx, part, [cs - 0.5, ct - 0.35, h - 0.78], [cs + 0.95, ct + 0.35, h]));
    if ctx.settings.text("end") == "anchor" {
        out.push(cuboid(ctx, 3, [0.2, ct - 0.7, 0.0], [1.5, ct + 0.7, 0.9]));
    } else if ctx.settings.flag("winch") {
        out.push(cuboid(ctx, 2, [ROPE_HUT.0, ct - ROPE_HUT_HALF, 0.0], [ROPE_HUT.1, ct + ROPE_HUT_HALF, 2.14]));
        out.push(cuboid(ctx, part.max(1), [ROPE_HUT.1 + 0.2, ct - 0.6, 0.0], [ROPE_HUT.1 + 0.95, ct + 0.6, 1.04]));
    }
    out
}

/// Parts: 0 the body, 1 the cab's windows (glass), 2 a trunk in a harvester's head. Booms, jibs and outriggers do
/// not collide.
fn plant_vehicle(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    let ct = w / 2.0;
    let roof = truck_m::ROOF;
    let mut out = Vec::new();
    let cabin = |out: &mut Vec<PartSolid>, s: (f32, f32), t: (f32, f32), z0: f32, sill: f32, top: f32| {
        out.push(cuboid(ctx, 0, [s.0, t.0, z0], [s.1, t.1, sill]));
        out.push(cuboid(ctx, 1, [s.0, t.0, sill], [s.1, t.1, top - roof]));
        out.push(cuboid(ctx, 0, [s.0, t.0, top - roof], [s.1, t.1, top]));
    };
    match ctx.settings.text("kind") {
        "dozer" => {
            out.push(cuboid(ctx, 0, [0.0, 0.0, 0.0], [l - 1.0, w, 1.7]));
            cabin(&mut out, (0.5, 2.3), (0.62, w - 0.62), 1.7, 2.25, h);
            out.push(cuboid(ctx, 0, [l - 0.3, 0.0, 0.1], [l, w, 1.5]));
        }
        "excavator" => {
            let house = l * 0.5;
            out.push(cuboid(ctx, 0, [0.2, 0.0, 0.0], [house, w, 0.9]));
            out.push(cuboid(ctx, 0, [0.0, 0.2, 0.9], [house + 0.4, w - 0.2, 1.95]));
            cabin(&mut out, (house * 0.45, house + 0.3), (0.25, 1.4), 1.1, 1.95, h);
            out.push(cuboid(ctx, 0, [l - 1.2, ct, 0.3], [l - 0.3, ct + 0.9, 1.05]));
        }
        "mobile_crane" => {
            out.push(cuboid(ctx, 0, [0.0, 0.0, 0.3], [l, w, 1.5]));
            cabin(&mut out, (l - 2.2, l), (0.12, w - 0.12), 1.5, 1.65, 2.5);
            out.push(cuboid(ctx, 0, [2.1, ct - 0.3, 1.5], [4.2, ct + 0.9, 2.5]));
            out.push(cuboid(ctx, 0, [1.5, ct - 1.2, 1.9], [2.1, ct + 1.2, 2.7]));
            cabin(&mut out, (3.2, 4.6), (ct - 1.25, ct - 0.35), 1.9, 2.35, 3.2);
        }
        "roller" => {
            out.push(cuboid(ctx, 0, [l - 1.9, 0.0, 0.0], [l - 0.3, w, 1.6]));
            out.push(cuboid(ctx, 0, [0.0, 0.0, 0.2], [l - 2.1, w, 1.8]));
            out.push(cuboid(ctx, 0, [0.3, 0.25, h - 0.1], [l - 2.2, w - 0.25, h]));
        }
        _ => {
            let body = l * 0.6;
            out.push(cuboid(ctx, 0, [0.0, 0.0, 0.0], [body, w, 1.7]));
            cabin(&mut out, (body * 0.45, body * 0.9), (0.6, w - 0.6), 1.7, 2.1, h);
            out.push(cuboid(ctx, 0, [l - 0.95, ct - 0.4, 0.6], [l - 0.3, ct + 0.4, 1.5]));
            if ctx.settings.flag("trunk_in_head") {
                out.push(cuboid(ctx, 2, [l - 0.44, ct - 3.2, 0.78], [l + 0.04, ct + 3.2, 1.28]));
            }
        }
    }
    out
}

/// Parts: 0 the standing trunk, 1 the top's stem lying beside it. The crown does not collide.
fn tree_snag(ctx: &KitCtx) -> Vec<PartSolid> {
    use woods_m::*;
    let [l, w, h] = ctx.size;
    let (ct, r) = (w / 2.0, SNAG_R * 0.75);
    let mut out = vec![cuboid(ctx, 0, [SNAG_AT - r, ct - r, 0.0], [SNAG_AT + r, ct + r, h])];
    if ctx.settings.flag("top") && l > 3.5 {
        out.push(cuboid(
            ctx,
            1,
            [SNAG_AT + 1.2, ct - 0.25, 0.0],
            [SNAG_AT + 1.2 + (l - SNAG_AT - 1.4) * 0.5, ct + 0.4, 0.55],
        ));
    }
    out
}

/// Parts: 0 logs (a box a row), 1 cribbing (one box). Slash does not collide.
fn log_pile(ctx: &KitCtx) -> Vec<PartSolid> {
    use woods_m::*;
    let [l, w, h] = ctx.size;
    match ctx.settings.text("kind") {
        "slash" => Vec::new(),
        "cribbing" => {
            let layers = (h / CRIB).floor().max(1.0);
            vec![cuboid(ctx, 1, [0.0, 0.0, 0.0], [l, w, layers * CRIB])]
        }
        _ => {
            let (r, n0, rows) = log_rows(ctx.size);
            (0..rows)
                .map(|row| {
                    let half = (n0 - row) as f32 * r;
                    let z = row as f32 * r * 1.75;
                    cuboid(ctx, 0, [0.0, w / 2.0 - half, z], [l, w / 2.0 + half, z + r * 1.95])
                })
                .collect()
        }
    }
}

/// Parts: 0 the posts, 1 the mesh (a player clip: bullets and sight pass), 2 the stile (steps up and over).
fn fence_deer(ctx: &KitCtx) -> Vec<PartSolid> {
    use woods_m::*;
    let [l, w, h] = ctx.size;
    let ct = w / 2.0;
    let n = (l / DEER_BAY).ceil().max(1.0) as u32;
    let mut out: Vec<PartSolid> = (0..=n)
        .map(|k| {
            let s = (l * k as f32 / n as f32).clamp(DEER_POST, l - DEER_POST);
            cuboid(ctx, 0, [s - DEER_POST, ct - DEER_POST, 0.0], [s + DEER_POST, ct + DEER_POST, h])
        })
        .collect();
    if ctx.settings.flag("stile") {
        let sm = l / 2.0;
        out.push(cuboid(ctx, 1, [0.0, ct - 0.05, 0.0], [sm - STILE_HALF, ct + 0.05, h]));
        out.push(cuboid(ctx, 1, [sm + STILE_HALF, ct - 0.05, 0.0], [l, ct + 0.05, h]));
        let top = h + 0.11;
        for k in 1..=5 {
            let half = 0.2 + (STILE_OUT - 0.2) * (5 - k) as f32 / 4.0;
            let (z0, z1) = (top * (k - 1) as f32 / 5.0, top * k as f32 / 5.0);
            out.push(cuboid(ctx, 2, [sm - STILE_HALF, ct - half, z0], [sm + STILE_HALF, ct + half, z1]));
        }
    } else {
        out.push(cuboid(ctx, 1, [0.0, ct - 0.05, 0.0], [l, ct + 0.05, h]));
    }
    out
}

/// Parts: 0 the hives on their stand, as one box.
fn hive_row(ctx: &KitCtx) -> Vec<PartSolid> {
    vec![PartSolid { part: 0, solid: box_solid(ctx.size) }]
}

/// Parts: 0 the two headwalls (two piers and a lintel each), 1 the pipe (its sides and its top).
fn culvert(ctx: &KitCtx) -> Vec<PartSolid> {
    use woods_m::*;
    let [l, w, h] = ctx.size;
    let (r, cs) = (culvert_r(ctx), l / 2.0);
    let mut out = Vec::new();
    for (t0, t1) in [(0.0, CULV_WALL), (w - CULV_WALL, w)] {
        out.push(cuboid(ctx, 0, [0.0, t0, 0.0], [cs - r, t1, h]));
        out.push(cuboid(ctx, 0, [cs + r, t0, 0.0], [l, t1, h]));
        out.push(cuboid(ctx, 0, [cs - r, t0, 2.0 * r], [cs + r, t1, h]));
    }
    let (ta, tb) = (CULV_WALL, w - CULV_WALL);
    out.push(cuboid(ctx, 1, [cs - r - 0.1, ta, 0.0], [cs - r, tb, 2.0 * r]));
    out.push(cuboid(ctx, 1, [cs + r, ta, 0.0], [cs + r + 0.1, tb, 2.0 * r]));
    out.push(cuboid(ctx, 1, [cs - r - 0.1, ta, 2.0 * r], [cs + r + 0.1, tb, 2.0 * r + 0.1]));
    out
}

/// The luggage pile's measures, shared with its art: a layer's height, a row's pitch along and across, and how
/// high its collision reaches at most (a low box a player vaults).
pub mod luggage_m {
    pub const LAYER: f32 = 0.24;
    pub const ROW_PITCH: f32 = 0.5;
    pub const LINE_PITCH: f32 = 0.36;
    pub const SOLID_MAX: f32 = 0.6;
}

/// Parts: 0 the pile, a low box.
fn luggage_pile(ctx: &KitCtx) -> Vec<PartSolid> {
    let [l, w, h] = ctx.size;
    vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [l, w, h.min(luggage_m::SOLID_MAX)])]
}

/// The mission props' measures (KR-099 to KR-101), shared with their art (`vetf_art::kit::mission`). The console
/// and the beam pad take theirs from the campaign's own collision (`crate::campaign::props`); the pod's are here.
pub mod mission_m {
    /// The pod: the heat shield's radius (half the piece's box), the can's, its height.
    pub const POD_R: f32 = 1.15;
    pub const POD_BODY_R: f32 = 1.0;
    pub const POD_H: f32 = 2.9;
    /// The shield's height, where the can's shoulder starts, the yellow band's bottom and top.
    pub const POD_SHIELD_H: f32 = 0.3;
    pub const POD_SHOULDER: f32 = 2.6;
    pub const POD_BAND: (f32, f32) = (2.21, 2.49);
    /// The hatch: its width and height; its hinge from the pod's foot (out along the hatch's face, along the face,
    /// up); how far it swings open (radians).
    pub const POD_HATCH: (f32, f32) = (0.62, 1.5);
    pub const POD_HINGE: (f32, f32, f32) = (0.93, -0.31, 0.62);
    pub const POD_HATCH_SWING: f32 = 1.9;
}

/// Parts: 0 the desk, 1 the screen block on its back half. The campaign's console boxes
/// (`crate::campaign::props::local_boxes`) in the piece's frame: its depth along s, the user's side at +s.
fn hack_console(ctx: &KitCtx) -> Vec<PartSolid> {
    use crate::campaign::props::{CONSOLE, CONSOLE_SCREEN};
    let (w, d, h) = CONSOLE;
    let (sd, sh) = CONSOLE_SCREEN;
    vec![cuboid(ctx, 0, [0.0, 0.0, 0.0], [d, w, h]), cuboid(ctx, 1, [0.0, 0.05, h], [sd, w - 0.05, h + sh])]
}

/// Parts: 0 the step under the pad, 1 the post behind it. The campaign's beam pad boxes in the piece's frame: the
/// post at the -s end, the pad in front of it.
fn beam_pad(ctx: &KitCtx) -> Vec<PartSolid> {
    use crate::campaign::props::{PAD_H, PAD_POST, PAD_R};
    let (side, h, back) = PAD_POST;
    let cs = back + side / 2.0;
    vec![
        cuboid(ctx, 0, [cs - PAD_R, 0.0, 0.0], [cs + PAD_R, 2.0 * PAD_R, PAD_H]),
        cuboid(ctx, 1, [0.0, PAD_R - side / 2.0, 0.0], [side, PAD_R + side / 2.0, h]),
    ]
}

/// Parts: 0 the heat shield, 1 the can on it, up to its cap (the square inside its eight flats).
fn drop_pod(ctx: &KitCtx) -> Vec<PartSolid> {
    use mission_m::{POD_BODY_R, POD_H, POD_R, POD_SHIELD_H};
    let flat = |r: f32| r * (std::f32::consts::PI / 8.0).cos();
    let (s, c) = (flat(POD_R), flat(POD_BODY_R));
    vec![
        cuboid(ctx, 0, [POD_R - s, POD_R - s, 0.0], [POD_R + s, POD_R + s, POD_SHIELD_H]),
        cuboid(ctx, 1, [POD_R - c, POD_R - c, POD_SHIELD_H], [POD_R + c, POD_R + c, POD_H]),
    ]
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

    #[test]
    fn a_piece_its_map_moves_blocks_no_route() {
        use crate::kit::Value;
        use crate::kit::catalog::Catalog;
        use crate::kit::check::{KitReport, check_placed};
        use crate::kit::piece::{KitPiece, place};
        let c = Catalog::embedded();
        let flat = |_: f64, _: f64| Some(0.0);
        let mut doc = Placements::empty("m");
        doc.schema = 2;
        doc.paths.push(crate::build_mode::MapPath {
            id: "haul".into(),
            points: vec![[0.0, 0.0, 0.0], [60.0, 0.0, 0.0]],
            width_m: 6.0,
            tags: vec!["route".into()],
        });
        let parked = KitPiece::new("parked", "snowcat", [20.0, 0.0, 0.0]);
        let mut train = KitPiece::new("train", "snowcat", [40.0, 0.0, 0.0]);
        train.settings.0.insert("mover".into(), Value::Text("train_cat".into()));
        doc.pieces = vec![parked, train];
        let (placed, problems) = place(&doc.pieces, 0, &c, &flat);
        assert!(problems.is_empty(), "{problems:?}");
        let mut report = KitReport { ok: true, ..Default::default() };
        check_placed(&mut report, &doc, &placed, &c, &flat);
        let blocked: Vec<&str> = report
            .diagnostics
            .iter()
            .filter(|d| d.code == "route_blocked")
            .map(|d| d.item_id.as_deref().unwrap_or(""))
            .collect();
        assert_eq!(blocked, ["parked"], "the parked cat blocks the haul road, the train's cat does not");
    }

    #[test]
    fn markers_and_foliage_are_not_fake_cover_and_a_thin_piece_is_thin_at_the_limit() {
        use crate::kit::catalog::Catalog;
        use crate::kit::check::{KitReport, check_placed};
        use crate::kit::piece::{KitPiece, place};
        let c = Catalog::embedded();
        let flat = |_: f64, _: f64| Some(0.0);
        let mut doc = Placements::empty("m");
        doc.schema = 2;
        // a flag line 0.3 m wide and 1.8 m high, a road with its poles, a thicket: none collides, none is a fault
        let mut road = KitPiece::new("road", "road_ribbon", [0.0, 40.0, 0.0]);
        road.dimensions_m = Some([40.0, 7.0, 1.6]);
        let mut wood = KitPiece::new("wood", "thicket", [60.0, 0.0, 0.0]);
        wood.dimensions_m = Some([20.0, 20.0, 5.0]);
        // any other art-only piece exactly at the thickness limit (a 0.3 m post) is thin enough; a thicker one is
        // fake cover
        assert_eq!(c.kit.art_only.max_thick_m, 0.3);
        let mut thin = KitPiece::new("thin", "call_post", [0.0, 80.0, 0.0]);
        thin.collides = false;
        let mut thick = KitPiece::new("thick", "container", [0.0, 90.0, 0.0]);
        thick.collides = false;
        doc.pieces = vec![KitPiece::new("flags", "flag_line", [0.0, 0.0, 0.0]), road, wood, thin, thick];
        let (placed, _) = place(&doc.pieces, 0, &c, &flat);
        assert_eq!(placed.len(), 5);
        let mut report = KitReport { ok: true, ..Default::default() };
        check_placed(&mut report, &doc, &placed, &c, &flat);
        let fake: Vec<&str> =
            report.diagnostics.iter().filter(|d| d.code == "fake_cover").filter_map(|d| d.item_id.as_deref()).collect();
        assert_eq!(fake, ["thick"], "{:?}", report.diagnostics);
    }

    /// Every approved piece that does not collide passes the `fake_cover` check on flat ground at its smallest and
    /// its default size (or says it is see-through or sight cover): else no map could place it. A piece made to hang
    /// overhead is placed there.
    #[test]
    fn no_approved_piece_is_fake_cover_at_its_smallest_or_default_size() {
        use crate::kit::catalog::{Catalog, Collision};
        use crate::kit::check::{KitReport, check_placed};
        use crate::kit::piece::{KitPiece, place};
        let c = Catalog::embedded();
        let flat = |_: f64, _: f64| Some(0.0);
        let mut doc = Placements::empty("m");
        doc.schema = 2;
        let mut n = 0;
        for s in c.pieces.values().filter(|s| !s.draft && s.collision == Collision::None) {
            for (tag, size) in [("smallest", s.size.min), ("default", s.size.default)] {
                let up = if ["chute_canopy"].contains(&s.id.as_str()) { c.kit.art_only.head_clear_m } else { 0.0 };
                let mut p = KitPiece::new(&format!("{} at its {tag} size", s.id), &s.id, [n as f64 * 100.0, 0.0, up]);
                p.dimensions_m = Some([size.0, size.1, size.2]);
                doc.pieces.push(p);
                n += 1;
            }
        }
        assert!(n > 20, "{n} pieces");
        let (placed, _) = place(&doc.pieces, 0, &c, &flat);
        assert_eq!(placed.len(), n);
        let mut report = KitReport { ok: true, ..Default::default() };
        check_placed(&mut report, &doc, &placed, &c, &flat);
        let fake: Vec<&str> =
            report.diagnostics.iter().filter(|d| d.code == "fake_cover").filter_map(|d| d.item_id.as_deref()).collect();
        assert!(fake.is_empty(), "fake cover: {fake:#?}");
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
