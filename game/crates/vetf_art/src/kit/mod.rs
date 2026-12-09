//! The map kit's art half (DIRECTION_LOG 63; `design/systems/MAP_KIT.md`): every kit piece's build function, by kit
//! id. The schemas (sizes, settings, materials, budgets) are data (`assets/data/kit/`, `vetf_sim::kit::Catalog`);
//! a map places pieces in its data and [`draw`] turns them into one mesh per paint per chunk.
//!
//! A piece builds in its own footprint, like Harbour's props: `s` along its length from 0 to `size[0]`, `t` across
//! from 0 to `size[1]`, `z` up from 0, through the [`Local`] it is given. [`build_local`] then moves it so its pivot
//! (the middle of the bottom face) is the origin, the frame a placement turns and moves.

pub mod draw;
pub mod drafts;
pub mod forest;
pub mod paints;
pub mod props;
pub mod site;
pub mod snowfield;
pub mod field;
pub mod trucks;
pub mod civil;
pub mod gate;
pub mod rails;
pub mod ship;
pub mod small;
mod detail;
pub mod mission;
mod building;
pub mod woods;
pub mod works;

use crate::harbour::kit::Local;
use crate::harbour::mesh::ArtMesh;
use crate::harbour::props::Prop;
use crate::harbour::{Paint, PaintDef};
use bevy::math::{Mat3, Mat4, Vec3};
use vetf_sim::kit::KitCtx;
use vetf_sim::kit::catalog::RequestLook;

/// What kind of lamp a piece's light is (the map's light pass turns the nearest few into real lights).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind {
    Street,
    Wall,
    HighBay,
    Beacon,
}

/// A light a piece gives: where (the piece's frame, then the world's once baked), a colour token and a range.
#[derive(Debug, Clone, PartialEq)]
pub struct LightSpot {
    pub pos: Vec3,
    pub color: &'static str,
    pub range_m: f32,
    pub kind: LightKind,
}

/// A named point on a piece (`"wire_l"` on a pylon, `"door"` on a cabin): path rules hang wires between them.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub name: &'static str,
    pub pos: Vec3,
}

/// What a piece's build fills. Positions are design frame (the mesh keeps them as Bevy's, as every `ArtMesh`).
#[derive(Debug, Clone, Default)]
pub struct KitOut {
    pub mesh: ArtMesh,
    pub lights: Vec<LightSpot>,
    pub anchors: Vec<Anchor>,
}

/// How a piece is built: its own function, or one of Harbour's props as it is.
#[derive(Clone, Copy)]
pub enum KitBuild {
    Code(fn(&mut KitOut, &KitCtx, &Local)),
    /// A prop of `harbour::props::CATALOG`, built at its own size and scaled to the piece's box.
    Prop(&'static Prop),
}

/// One piece's art.
#[derive(Clone, Copy)]
pub struct KitArt {
    pub id: &'static str,
    pub build: KitBuild,
}

/// The shared kit: Harbour's props, then the pieces written for the kit.
pub fn shared() -> Vec<KitArt> {
    let mut all = props::pieces();
    all.extend(drafts::pieces());
    all.extend(snowfield::pieces());
    all.extend(site::pieces());
    all.extend(forest::pieces());
    all.extend(works::pieces());
    all.extend(field::pieces());
    all.extend(trucks::pieces());
    all.extend(gate::pieces());
    all.extend(ship::pieces());
    all.extend(rails::pieces());
    all.extend(civil::pieces());
    all.extend(small::pieces());
    all.extend(woods::pieces());
    all.extend(mission::pieces());
    all.extend(building::pieces());
    all
}

pub fn find<'a>(kit: &'a [KitArt], id: &str) -> Option<&'a KitArt> {
    kit.iter().find(|k| k.id == id)
}

/// The two paints of the request box (a kit id that does not exist yet): hazard stripes, so it shows in every
/// picture.
pub const REQUEST_LIGHT: Paint =
    Paint::Own(&PaintDef { name: "kit.request_light", srgb: [238, 196, 48], ..PaintDef::BASE });
pub const REQUEST_DARK: Paint =
    Paint::Own(&PaintDef { name: "kit.request_dark", srgb: [58, 60, 68], ..PaintDef::BASE });

/// The request box: the piece's box in stripes `stripe_m` wide along its length.
pub fn request_box(out: &mut KitOut, size: [f32; 3], look: &RequestLook) {
    let l = Local::flat(Vec3::ZERO, Vec3::from_array(size), Some(true));
    let n = (size[0] / look.stripe_m as f32).round().max(1.0) as usize;
    let step = size[0] / n as f32;
    for i in 0..n {
        let paint = if i % 2 == 0 { REQUEST_LIGHT } else { REQUEST_DARK };
        l.cuboid(&mut out.mesh, paint, i as f32 * step, 0.0, 0.0, (i + 1) as f32 * step, size[1], size[2]);
    }
}

/// `m` (a design-frame transform) as it acts on Bevy-frame positions: design (x, y, z) is Bevy (x, z, -y).
pub fn design_to_bevy_transform(m: Mat4) -> Mat4 {
    let b = Mat4::from_cols_array(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
    b * m * b.inverse()
}

/// The pieces that are surfaces and not things (DIRECTION_LOG 75; `harbour::surface`): ground, heaps, rock,
/// fences, walls, sheds and buildings. They take their paints' surface patterns (boards on a fence's wood, strata on
/// rock, ripples on sand, grain on concrete) and ground cover may grow on them. Every other piece is an object (a
/// prop, a vehicle, a crate, furniture, a tree's or a pole's wood) and is built flat ([`ArtMesh::set_flat`]): its
/// paints keep their plain colours whatever the surface look. The harbour's props (`yard.ron`: its cabins, its
/// rock, its trees) are objects by the harbour's own rule, so none of them is listed here.
pub const SURFACES: &[&str] = &[
    // ground and what lies on it
    "dune",
    "snow_drift",
    "sheet_snow",
    "snow_pit",
    "brine_hummock",
    "ice_block",
    "rock_bare",
    "scrap_heap",
    "road_ribbon",
    "rail_track",
    "weighbridge",
    "culvert",
    // fences and walls
    "fence_chain_link",
    "fence_deer",
    "fence_drift_board",
    "snow_fence",
    "wall_precast",
    // sheds and buildings
    "hut_skid",
    "watchtower",
    "headframe",
    "chute_canopy",
    "building_shell",
];

/// Whether a piece is built as an object: every piece that is not one of [`SURFACES`].
pub fn is_object(id: &str) -> bool {
    !SURFACES.contains(&id)
}

/// `src` under the design-frame transform `m`, added to `dst`: positions moved, each face's normal turned with it
/// (flat shading survives a rotation and a stretch), an object's vertices still an object's.
pub fn bake(src: &ArtMesh, m: Mat4, dst: &mut ArtMesh) {
    let mb = design_to_bevy_transform(m);
    let normal = Mat3::from_mat4(mb).inverse().transpose();
    for (&paint, part) in &src.parts {
        let to = dst.parts.entry(paint).or_default();
        let base = to.positions.len() as u32;
        if !part.flat.is_empty() || !to.flat.is_empty() {
            to.flat.resize(base as usize, false);
            to.flat.extend((0..part.positions.len()).map(|i| part.is_flat(i)));
        }
        to.positions.extend(part.positions.iter().map(|p| mb.transform_point3(Vec3::from_array(*p)).to_array()));
        to.normals.extend(part.normals.iter().map(|n| (normal * Vec3::from_array(*n)).normalize_or_zero().to_array()));
        to.indices.extend(part.indices.iter().map(|i| i + base));
    }
}

/// Build a piece in its own frame, its pivot (the middle of the bottom face) at the origin. `art` is the piece's
/// (`None`: the kit id is not there yet, so the request box).
pub fn build_local(art: Option<&KitArt>, ctx: &KitCtx, request: &RequestLook) -> KitOut {
    let size = Vec3::from_array(ctx.size);
    let mut raw = KitOut::default();
    let mut scale = Vec3::ONE;
    match art.map(|a| a.build) {
        None => request_box(&mut raw, ctx.size, request),
        Some(KitBuild::Code(f)) => f(&mut raw, ctx, &Local::flat(Vec3::ZERO, size, Some(true))),
        Some(KitBuild::Prop(p)) => {
            raw.mesh = crate::harbour::props::mesh(p);
            scale = size / Vec3::new(p.size.0, p.size.1, p.size.2);
        }
    }
    // from the footprint's corner to the pivot, stretched to the box; a piece placed along a path or over an area
    // is drawn from its points, whose first is the pivot already
    let m = if ctx.path.is_empty() {
        Mat4::from_translation(Vec3::new(-size.x / 2.0, -size.y / 2.0, 0.0)) * Mat4::from_scale(scale)
    } else {
        Mat4::IDENTITY
    };
    let mut out = KitOut::default();
    bake(&raw.mesh, m, &mut out.mesh);
    if art.is_some_and(|a| is_object(a.id)) {
        out.mesh.set_flat();
    }
    out.lights = raw.lights.into_iter().map(|l| LightSpot { pos: m.transform_point3(l.pos), ..l }).collect();
    out.anchors = raw.anchors.into_iter().map(|a| Anchor { pos: m.transform_point3(a.pos), ..a }).collect();
    out
}

#[cfg(test)]
mod tests;
