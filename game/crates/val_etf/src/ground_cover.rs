//! 3D ground cover near the camera (DIRECTION_LOG 73, game/DESIGN_DELTAS.md 108): grass blades in clumps, dry
//! tufts, small stones and a few flowers on the ground of every map that draws its own art, wherever the ground's
//! paint names a `cover` in `assets/data/surface_look.ron` (`paints`; the numbers are that file's `cover`).
//!
//! **Art only.** Cover is drawn and nothing else: it has no collision and no place in the simulation (which never
//! sees a render mesh), it is out of the depth prepass (so no ink outline traces it, no decal lands on it and no
//! screen-space effect reads it) and out of the shadow maps, bullet marks do not see it (`impacts` reads the cel
//! material's meshes, and cover has a material of its own), and it is low: blades 0.35 m at most, under a crouched
//! player's knee, and the tufts of tall grass and the weeds among them (DIRECTION_LOG 77) 0.6 m at most
//! (`COVER_TALLEST_M`: under half a crouched player), so it cannot hide one.
//!
//! How it works. The level's art meshes (the cel material's, [`vetf_art::harbour::material`]) are read as they
//! appear: every triangle that faces up goes into a grid of cells ([`CoverField`]), as ground when its paint has a
//! cover and it belongs to no object ([`ArtMesh::object`](vetf_art::harbour::mesh::ArtMesh::object)), else as a
//! face that may lie over the ground (a road painted on the grass, a slab, a pallet: cover does not grow through
//! those). Blend skirts are left out. Each frame the cells within `range_m` of the camera that are not built yet
//! are built, a few a frame, nearest first (all at once after a jump: a spawn, a capture shot), and those out of
//! range are dropped. A cell's cover is one mesh: its items are placed on a jittered grid fixed in the world
//! ([`scatter`]), so a cell is the same whenever it is built.
//!
//! The mesh carries each item's root and each corner's offset from it; the vertex shader
//! (`assets/shaders/ground_cover.wgsl`) sways the tips in the wind on the view's clock and shrinks each item into
//! its root at a distance of its own, so the cover thins out and is gone by `fade_m`'s end (nothing is updated on
//! the CPU per frame). The fragment stage is the cel material's own (`cel.wgsl`), with the level's cel numbers and
//! a normal straight up: cover is lit, banded and tinted exactly as the ground under it.

use crate::AppState;
use crate::render::ViewCamera;
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::{ShaderDefVal, ShaderRef};
use bevy::transform::TransformSystems;
use std::collections::HashMap;
use std::ops::Range;
use vetf_art::capture::states::{CaptureStatesAppExt, EVERY_MAP, MapStates, StateKey};
use vetf_art::harbour::surface::{Cover, CoverData, CoverKind, SurfaceLook, SurfaceUniform, lattice};
use vetf_art::harbour::{CelMaterial, CelUniform};

const SHADER: &str = "shaders/ground_cover.wgsl";
/// The cel material's shader: cover's fragment stage.
const CEL_SHADER: &str = "shaders/cel.wgsl";

pub struct GroundCoverPlugin;

impl Plugin for GroundCoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<CoverMaterial>::default())
            .init_resource::<CoverField>()
            .init_resource::<CoverSwitch>()
            .add_capture_states(MapStates {
                map: EVERY_MAP,
                keys: &[StateKey {
                    key: "ground_cover",
                    values: &["on", "off"],
                    about: "the 3D ground cover near the camera (default: surface_look.ron's cover.enabled)",
                }],
                apply: |world, state| {
                    let want = state.get("ground_cover").map(|v| v == "on");
                    let mut switch = world.resource_mut::<CoverSwitch>();
                    if switch.0 != want {
                        switch.0 = want;
                    }
                },
            })
            .add_systems(PostUpdate, read_ground.after(TransformSystems::Propagate).run_if(in_state(AppState::InGame)))
            .add_systems(Update, grow_cover.run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), clear_cover);
    }
}

/// Cover on or off in place of the data's `enabled` (a capture job's `ground_cover` state); `None`: the data's.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CoverSwitch(pub Option<bool>);

// ---------------------------------------------------------------------------------------------- the material

pub type CoverMaterial = ExtendedMaterial<StandardMaterial, CoverExt>;

/// The vertex shader's `Cover` uniform (ground_cover.wgsl).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct CoverUniform {
    /// xy: the way the wind blows (world x, z; unit), z: a tip's sway (m), w: its speed (rad/s).
    pub wind: Vec4,
    /// x, y: items go between these distances (m), z: over how many metres one shrinks, w: a gust's wave length (m).
    pub fade: Vec4,
}

/// The cel material's two uniforms (its fragment shader draws cover) and cover's own.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct CoverExt {
    #[uniform(100)]
    pub cel: CelUniform,
    #[uniform(101)]
    pub surface: SurfaceUniform,
    #[uniform(102)]
    pub cover: CoverUniform,
}

impl MaterialExtension for CoverExt {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        CEL_SHADER.into()
    }
    /// Out of the depth prepass: the ink outlines, the decals and the screen-space effects never see cover.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    /// Cover lights by its own normal (its ground's), never by the normal prepass ([`own_normals`]).
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            own_normals(&mut fragment.shader_defs);
        }
        Ok(())
    }
}

/// The shader definition by which Bevy's main pass reads a pixel's normal from the normal prepass in place of the
/// mesh's own (a view with a normal prepass and no MSAA; the LOD crossfade keeps one on beside any depth prepass,
/// `crossfade.rs`).
pub const PREPASS_NORMALS: &str = "LOAD_PREPASS_NORMALS";

/// Takes [`PREPASS_NORMALS`] out of a cover pipeline's definitions. Cover is not in the prepass, so the normal there
/// is whatever lies behind the blade: nothing at all in front of the sky or the sea (the blade came out unlit, a dark
/// teal hair on every ridge at MEDIUM and up), a wall's in front of a wall.
pub fn own_normals(defs: &mut Vec<ShaderDefVal>) {
    defs.retain(|d| !matches!(d, ShaderDefVal::Bool(name, _) if name == PREPASS_NORMALS));
}

/// The uniform for the data and a wind direction (world x, z).
pub fn cover_uniform(d: &CoverData, wind: Vec2) -> CoverUniform {
    CoverUniform {
        wind: wind.normalize_or(Vec2::X).extend(d.sway_m).extend(d.sway_speed),
        fade: Vec4::new(d.fade_m.0, d.fade_m.1.max(d.fade_m.0 + 0.1), d.shrink_m.max(0.01), d.wave_m.max(0.1)),
    }
}

/// How much of an item with the number `r` (0..1) shows `dist` metres from the eye (ground_cover.wgsl `shown`): 1
/// near, 0 from its own distance on, which lies between `fade.x` and `fade.y`.
pub fn shown(dist: f32, r: f32, fade: Vec4) -> f32 {
    let gone = fade.x + (fade.y - fade.x) * r;
    let t = ((dist - (gone - fade.z.max(0.01))) / fade.z.max(0.01)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn cover_material(cel: CelUniform, d: &CoverData, wind: Vec2) -> CoverMaterial {
    CoverMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.9,
            reflectance: 0.3,
            // both faces are drawn and neither turns the normal: a blade lights like the ground from either side
            double_sided: false,
            cull_mode: None::<Face>,
            ..default()
        },
        // no pattern and no blend cut: all zero
        extension: CoverExt { cel, surface: SurfaceUniform::default(), cover: cover_uniform(d, wind) },
    }
}

// ---------------------------------------------------------------------------------------------- the ground

/// A face that lies over the ground counts when it is this large seen from above (m2): the bolts and trims of props
/// are not worth keeping.
const MIN_COVERING_M2: f32 = 0.02;
/// Two faces within this height of each other (m) lie in one plane: the one drawn on top is the ground there.
const SAME_PLANE_M: f32 = 0.002;

/// An up-facing triangle of the level's art (world space, Bevy frame): ground that cover stands on (`cover`), or a
/// face that may lie over such ground, which cover does not grow through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverTri {
    pub p: [Vec3; 3],
    /// The corners' normals (world space, unit): cover lights by the ground's own, smoothed or not.
    pub n: [Vec3; 3],
    pub cover: Option<Cover>,
    /// The paint's colour (linear).
    pub colour: Vec3,
    /// The paint's depth bias: of two faces in one plane the one with more is drawn.
    pub bias: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Built {
    entity: Option<Entity>,
    /// The ground under it changed: it is built again (in place: the old mesh stays until the new one is there).
    stale: bool,
}

/// The level's up-facing faces in cells, and the cells built so far.
#[derive(Resource, Default)]
pub struct CoverField {
    pub tris: Vec<CoverTri>,
    /// Cell to the triangles that reach into it.
    pub cells: HashMap<IVec2, Vec<u32>>,
    cell_m: f32,
    /// Which triangles came from which mesh entity: they go when it does.
    sources: HashMap<Entity, Range<u32>>,
    /// The level's cel numbers and wind, from its ground's materials.
    look: Option<(CelUniform, Vec2)>,
    material: Option<Handle<CoverMaterial>>,
    built: HashMap<IVec2, Built>,
    last_eye: Option<Vec2>,
}

impl CoverField {
    /// The cells a triangle reaches into (none for one hundreds of metres wide: a far hill is no walked ground, and
    /// not worth thousands of cells).
    fn span(&self, t: &CoverTri) -> Option<(IVec2, IVec2)> {
        let lo = t.p[0].min(t.p[1]).min(t.p[2]);
        let hi = t.p[0].max(t.p[1]).max(t.p[2]);
        let (c0, c1) = (cell_of(Vec2::new(lo.x, lo.z), self.cell_m), cell_of(Vec2::new(hi.x, hi.z), self.cell_m));
        ((c1 - c0).max_element() <= 64).then_some((c0, c1))
    }

    /// Adds triangles to the grid (cells of `cell_m`); the built cells they reach into are built again. Returns
    /// where they are in [`Self::tris`].
    pub fn add(&mut self, tris: impl IntoIterator<Item = CoverTri>, cell_m: f32) -> Range<u32> {
        self.cell_m = cell_m.max(1.0);
        let start = self.tris.len() as u32;
        for t in tris {
            let Some((c0, c1)) = self.span(&t) else { continue };
            let index = self.tris.len() as u32;
            self.tris.push(t);
            for x in c0.x..=c1.x {
                for z in c0.y..=c1.y {
                    let c = IVec2::new(x, z);
                    self.cells.entry(c).or_default().push(index);
                    if let Some(b) = self.built.get_mut(&c) {
                        b.stale = true;
                    }
                }
            }
        }
        start..self.tris.len() as u32
    }

    /// Takes the triangles `range` ([`Self::add`] returned it) out of the grid; the built cells they reached into
    /// are built again.
    pub fn remove(&mut self, range: Range<u32>) {
        let mut touched: Vec<IVec2> = Vec::new();
        for i in range.clone() {
            let Some((c0, c1)) = self.span(&self.tris[i as usize]) else { continue };
            for x in c0.x..=c1.x {
                for z in c0.y..=c1.y {
                    touched.push(IVec2::new(x, z));
                }
            }
        }
        touched.sort_unstable_by_key(|c| (c.x, c.y));
        touched.dedup();
        for c in touched {
            if let Some(list) = self.cells.get_mut(&c) {
                list.retain(|i| !range.contains(i));
                if list.is_empty() {
                    self.cells.remove(&c);
                }
            }
            if let Some(b) = self.built.get_mut(&c) {
                b.stale = true;
            }
        }
    }

    /// The triangles that reach into `cell`.
    pub fn in_cell(&self, cell: IVec2) -> Vec<CoverTri> {
        self.cells.get(&cell).map(|l| l.iter().map(|&i| self.tris[i as usize]).collect()).unwrap_or_default()
    }

    fn drop_cells(&mut self, commands: &mut Commands) {
        for (_, b) in self.built.drain() {
            if let Some(e) = b.entity {
                commands.entity(e).try_despawn();
            }
        }
        self.last_eye = None;
    }
}

/// The cell (of `cell_m`) a point (world x, z) lies in.
pub fn cell_of(p: Vec2, cell_m: f32) -> IVec2 {
    (p / cell_m).floor().as_ivec2()
}

/// The triangles of an art mesh that face up by `min_up` or more, each with whether it is an object's
/// (`ArtMesh::object`: UV (1, 0)), on which nothing grows. A blend skirt's mesh (vertex colours) gives none: a skirt
/// is its ground's own triangles again. With each its corners' normals (the mesh's, or the face's where it has none).
pub fn ground_tris(mesh: &Mesh, transform: &GlobalTransform, min_up: f32) -> Vec<([Vec3; 3], [Vec3; 3], bool)> {
    if mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_some() {
        return Vec::new();
    }
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return Vec::new();
    };
    let flat = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uv)) => Some(uv),
        _ => None,
    };
    let normals = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(VertexAttributeValues::Float32x3(n)) if n.len() == pos.len() => Some(n),
        _ => None,
    };
    // normals turn by the inverse transpose (a mesh scaled unevenly keeps them square to its faces)
    let turn = transform.affine().matrix3.inverse().transpose();
    let indices: Vec<u32> = match mesh.indices() {
        Some(Indices::U32(i)) => i.clone(),
        Some(Indices::U16(i)) => i.iter().map(|&i| i as u32).collect(),
        None => (0..pos.len() as u32).collect(),
    };
    let mut out = Vec::new();
    for t in indices.chunks_exact(3) {
        let p = [t[0], t[1], t[2]].map(|i| transform.transform_point(Vec3::from_array(pos[i as usize])));
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_squared() > 1e-10 && n.normalize().y >= min_up {
            let face = n.normalize();
            let object = flat.is_some_and(|uv| t.iter().any(|&i| uv[i as usize][0] > 0.5));
            let corners = [t[0], t[1], t[2]].map(|i| {
                let own = normals.map(|n| (turn * bevy::math::Vec3A::from_array(n[i as usize])).normalize_or_zero());
                own.map(Vec3::from).filter(|n| n.dot(face) > 0.0).unwrap_or(face)
            });
            out.push((p, corners, object));
        }
    }
    out
}

/// A triangle's area seen from above (m2).
fn area_above(p: &[Vec3; 3]) -> f32 {
    0.5 * Vec2::new(p[1].x - p[0].x, p[1].z - p[0].z).perp_dot(Vec2::new(p[2].x - p[0].x, p[2].z - p[0].z)).abs()
}

/// Reads the level's art as it appears: the ground with a cover, and what lies over it. What a mesh gave goes when
/// the mesh does (a level rebuilt in place, a prop taken away).
#[allow(clippy::type_complexity)]
fn read_ground(
    mut field: ResMut<CoverField>,
    meshes: Res<Assets<Mesh>>,
    cels: Res<Assets<CelMaterial>>,
    added: Query<(Entity, &Mesh3d, &MeshMaterial3d<CelMaterial>, &GlobalTransform), Added<MeshMaterial3d<CelMaterial>>>,
    mut removed: RemovedComponents<MeshMaterial3d<CelMaterial>>,
) {
    for e in removed.read() {
        if let Some(range) = field.sources.remove(&e) {
            field.remove(range);
        }
    }
    if added.is_empty() {
        return;
    }
    let look = SurfaceLook::current();
    let data = &look.cover;
    for (e, mesh, material, transform) in &added {
        let (Some(material), Some(mesh)) = (cels.get(&material.0), meshes.get(&mesh.0)) else { continue };
        let surface = &material.extension.surface;
        let cover = Cover::from_id(surface.swell.z);
        let colour = material.base.base_color.to_linear();
        let colour = Vec3::new(colour.red, colour.green, colour.blue);
        let bias = material.base.depth_bias;
        if cover.is_some() && field.look.is_none() {
            field.look = Some((material.extension.cel, Vec2::new(surface.kind.z, surface.kind.w)));
        }
        let tris: Vec<CoverTri> = ground_tris(mesh, transform, data.min_up)
            .into_iter()
            .map(|(p, n, object)| CoverTri { p, n, cover: cover.filter(|_| !object), colour, bias })
            .filter(|t| t.cover.is_some() || area_above(&t.p) >= MIN_COVERING_M2)
            .collect();
        if let Some(old) = field.sources.remove(&e) {
            field.remove(old);
        }
        let range = field.add(tris, data.cell_m);
        if !range.is_empty() {
            field.sources.insert(e, range);
        }
    }
}

fn clear_cover(mut commands: Commands, mut field: ResMut<CoverField>) {
    field.drop_cells(&mut commands);
    *field = CoverField::default();
}

// ---------------------------------------------------------------------------------------------- the cover

/// One piece of cover: a clump of blades, a stone or a flower, on the ground at `at`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub at: Vec3,
    /// The ground's normal there (unit): the item is lit by it, as its ground is.
    pub normal: Vec3,
    pub cover: Cover,
    pub colour: Vec3,
    /// Its own numbers come from this.
    pub seed: IVec2,
}

fn hash(seed: IVec2, salt: i32) -> f32 {
    lattice(IVec3::new(seed.x, seed.y, salt))
}

/// The densest kind's items per m2: the grid the items are picked from.
fn densest(d: &CoverData) -> f32 {
    d.kinds.values().map(|k| k.per_m2).fold(0.0, f32::max).clamp(0.05, 16.0)
}

/// The cover of one cell: items on a jittered grid that is fixed in the world (one candidate per grid square of the
/// densest kind's spacing, kept by each kind's share of that density), each on the ground triangle it lies over,
/// unless another face lies over the ground there (within `clear_m` above it, or in its plane and drawn on top).
/// The same whenever the cell is built, and no item is in two cells.
pub fn scatter(cell: IVec2, tris: &[CoverTri], d: &CoverData) -> Vec<Item> {
    let mut out = Vec::new();
    if !tris.iter().any(|t| t.cover.is_some()) {
        return out;
    }
    let cell_m = d.cell_m.max(1.0);
    let most = densest(d);
    let step = 1.0 / most.sqrt();
    let lo = cell.as_vec2() * cell_m;
    let hi = lo + Vec2::splat(cell_m);
    let (g0, g1) = ((lo / step).floor().as_ivec2() - IVec2::ONE, (hi / step).floor().as_ivec2() + IVec2::ONE);
    let boxes: Vec<(Vec2, Vec2)> = tris
        .iter()
        .map(|t| {
            let xz = t.p.map(|p| Vec2::new(p.x, p.z));
            (xz[0].min(xz[1]).min(xz[2]), xz[0].max(xz[1]).max(xz[2]))
        })
        .collect();
    // the faces over one point: (index, the point on it, the face's normal there)
    let mut hits: Vec<(usize, Vec3, Vec3)> = Vec::new();
    for gx in g0.x..=g1.x {
        for gz in g0.y..=g1.y {
            let seed = IVec2::new(gx, gz);
            let p = (seed.as_vec2() + Vec2::new(hash(seed, 1), hash(seed, 2))) * step;
            if p.x < lo.x || p.y < lo.y || p.x >= hi.x || p.y >= hi.y {
                continue;
            }
            hits.clear();
            for (i, (t, (b0, b1))) in tris.iter().zip(&boxes).enumerate() {
                if p.x < b0.x || p.y < b0.y || p.x > b1.x || p.y > b1.y {
                    continue;
                }
                // where on the triangle (seen from above)
                let (a, b, c) = (t.p[0], t.p[1], t.p[2]);
                let (v0, v1, v2) =
                    (Vec2::new(b.x - a.x, b.z - a.z), Vec2::new(c.x - a.x, c.z - a.z), p - Vec2::new(a.x, a.z));
                let den = v0.perp_dot(v1);
                if den.abs() < 1e-9 {
                    continue;
                }
                let (u, v) = (v2.perp_dot(v1) / den, v0.perp_dot(v2) / den);
                if u < 0.0 || v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let n = t.n[0] * (1.0 - u - v) + t.n[1] * u + t.n[2] * v;
                hits.push((i, a + (b - a) * u + (c - a) * v, n.normalize_or(Vec3::Y)));
            }
            let pick = hash(seed, 3);
            for &(i, at, normal) in &hits {
                let t = &tris[i];
                let Some(cover) = t.cover else { continue };
                let Some(k) = d.kinds.get(&cover) else { continue };
                if pick >= k.per_m2 / most {
                    continue;
                }
                let covered = hits.iter().any(|&(j, over, _)| {
                    let up = over.y - at.y;
                    if j == i {
                        false
                    } else if up.abs() <= SAME_PLANE_M {
                        // one plane: the face drawn on top is the ground here (and of two alike, the first)
                        tris[j].bias > t.bias || (tris[j].bias == t.bias && j < i)
                    } else {
                        up > 0.0 && up <= d.clear_m
                    }
                });
                if !covered {
                    out.push(Item { at, normal, cover, colour: t.colour, seed });
                }
            }
        }
    }
    out
}

/// A cell's cover as vertex arrays (ground_cover.wgsl has the layout).
#[derive(Default, Debug, Clone)]
pub struct CoverMesh {
    /// The item's root, relative to the mesh's origin.
    pub roots: Vec<[f32; 3]>,
    /// The ground's normal under the item, on each of its corners: the whole item is lit as its ground.
    pub normals: Vec<[f32; 3]>,
    /// The normal the next corners get ([`cover_mesh`] sets it per item).
    normal: Vec3,
    /// xyz: the corner's offset from the root (m), w: how much it sways (0..1).
    pub offsets: Vec<[f32; 4]>,
    /// The corner's colour's red and green; its blue and the item's own number.
    pub rg: Vec<[f32; 2]>,
    pub b_r: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl CoverMesh {
    fn corner(&mut self, root: Vec3, offset: Vec3, sway: f32, colour: Vec3, r: f32) -> u32 {
        self.roots.push(root.to_array());
        self.normals.push(self.normal.to_array());
        self.offsets.push([offset.x, offset.y, offset.z, sway]);
        self.rg.push([colour.x, colour.y]);
        self.b_r.push([colour.z, r]);
        self.roots.len() as u32 - 1
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    /// The tallest corner (m over its root).
    pub fn tallest(&self) -> f32 {
        self.offsets.iter().map(|o| o[1]).fold(0.0, f32::max)
    }

    pub fn into_mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.roots)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.rg)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.b_r)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.offsets)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

fn tone(colour: Vec3, stops: f32) -> Vec3 {
    colour * 2f32.powf(stops)
}

/// The mesh of `items`, roots relative to `origin`: per item a clump of blades (each one triangle, root to tip,
/// leaning out, in one of three tones of the ground's colour), a stone (a low four-sided mound, lighter on top) or a
/// flower (a stem with a small head), by the kind's shares.
pub fn cover_mesh(items: &[Item], origin: Vec3, d: &CoverData) -> CoverMesh {
    let mut m = CoverMesh::default();
    let tau = std::f32::consts::TAU;
    for it in items {
        let Some(k) = d.kinds.get(&it.cover) else { continue };
        let root = it.at - origin;
        m.normal = it.normal;
        let h = |salt: i32| hash(it.seed, salt);
        let (what, r) = (h(10), h(11));
        // the grass is long in patches and short between them; tufts and weeds stand in the long
        let long = d.long_at(it.at.x, it.at.z);
        let tint = Vec3::new(k.tint.0, k.tint.1, k.tint.2);
        if what < k.stones {
            stone(&mut m, root, it, d, r);
        } else if what < k.stones + k.flowers {
            flower(&mut m, root, it, d, k, r);
        } else if what < k.stones + k.flowers + k.weeds * (0.3 + 1.4 * long) {
            weed(&mut m, root, it, d, k, r);
        } else if h(12) < k.tufts * 2.0 * long {
            tuft(&mut m, root, it, d, k, r);
        } else {
            let grown = d.patch_low + (1.0 - d.patch_low) * long;
            for b in 0..k.blades.max(1) as i32 {
                let s = 20 + b * 6;
                let a = h(s) * tau;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-out.z, 0.0, out.x) * d.blade_width_m * (0.7 + 0.6 * h(s + 1)) * 0.5;
                let foot = out * k.spread_m * h(s + 2);
                let height = (k.height_m.0 + (k.height_m.1 - k.height_m.0) * h(s + 3)) * grown;
                let tip = foot + Vec3::Y * height + out * height * d.lean * (0.4 + 0.6 * h(s + 4));
                let stops = [d.tones.0, d.tones.1, d.tones.2][(h(s + 5) * 3.0).min(2.0) as usize];
                let colour = tone(it.colour * tint, stops);
                let i0 = m.corner(root, foot - side, 0.0, colour, r);
                m.corner(root, foot + side, 0.0, colour, r);
                m.corner(root, tip, 1.0, colour, r);
                m.indices.extend([i0, i0 + 1, i0 + 2]);
            }
        }
    }
    m
}

/// A tuft of tall grass: long blades from one root, each bent over half way up (two triangles), the longest
/// with a pale seed head, in the grass's three tones a little dried.
fn tuft(m: &mut CoverMesh, root: Vec3, it: &Item, d: &CoverData, k: &CoverKind, r: f32) {
    let h = |salt: i32| hash(it.seed, salt);
    let tint = Vec3::new(k.tint.0, k.tint.1, k.tint.2);
    let blades = k.tuft_blades.max(2) as i32;
    let reach = k.tuft_height_m.0 + (k.tuft_height_m.1 - k.tuft_height_m.0) * h(60);
    for b in 0..blades {
        let s = 61 + b * 7;
        let a = (b as f32 + h(s)) / blades as f32 * std::f32::consts::TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-out.z, 0.0, out.x) * d.blade_width_m * (0.9 + 0.7 * h(s + 1)) * 0.5;
        let foot = out * k.spread_m * (0.5 + h(s + 2));
        // the first blade is the tuft's tallest; the others are shorter, to a little over half of it
        let height = reach * if b == 0 { 1.0 } else { 0.55 + 0.4 * h(s + 3) };
        let lean = d.lean * (0.25 + 0.5 * h(s + 4));
        let knee = foot + Vec3::Y * height * 0.6 + out * height * lean * 0.25;
        let tip = foot + Vec3::Y * height + out * height * lean;
        let stops = [d.tones.0, d.tones.1, d.tones.2][(h(s + 5) * 3.0).min(2.0) as usize];
        let colour = tone(it.colour * tint * Vec3::new(1.06, 1.0, 0.82), stops);
        let i0 = m.corner(root, foot - side, 0.0, colour, r);
        m.corner(root, foot + side, 0.0, colour, r);
        m.corner(root, knee + side * 0.7, 0.45, colour, r);
        m.corner(root, knee - side * 0.7, 0.45, colour, r);
        m.corner(root, tip, 1.0, tone(colour, 0.12), r);
        m.indices.extend([i0, i0 + 1, i0 + 2, i0, i0 + 2, i0 + 3, i0 + 3, i0 + 2, i0 + 4]);
        if b == 0 && h(59) < 0.45 {
            // the seed head: a pale ear below the tip
            let ear = tone(it.colour * Vec3::new(1.35, 1.2, 0.75), 0.3);
            let at = knee + (tip - knee) * 0.7;
            let i1 = m.corner(root, at - side * 1.3, 0.85, ear, r);
            m.corner(root, at + side * 1.3, 0.85, ear, r);
            m.corner(root, tip - Vec3::Y * 0.004, 1.0, ear, r);
            m.indices.extend([i1, i1 + 1, i1 + 2]);
        }
    }
}

/// A weed: a stalk with broad leaves round it, the low ones the biggest, and on some a head in one of the flowers'
/// colours. Darker and bluer than the grass, so it reads as another plant.
fn weed(m: &mut CoverMesh, root: Vec3, it: &Item, d: &CoverData, k: &CoverKind, r: f32) {
    let h = |salt: i32| hash(it.seed, salt);
    let head = d.flower_m.max(0.01) * 1.5;
    let headed = h(80) < 0.4;
    let reach = k.weed_height_m.0 + (k.weed_height_m.1 - k.weed_height_m.0) * h(81);
    let height = (reach - if headed { head * 0.45 } else { 0.0 }).max(0.08);
    let green = it.colour * Vec3::new(k.tint.0, k.tint.1, k.tint.2) * Vec3::new(0.78, 0.96, 0.86);
    let a0 = h(82) * std::f32::consts::TAU;
    let bend = Vec3::new(a0.cos(), 0.0, a0.sin()) * height * 0.12;
    let side = Vec3::new(-a0.sin(), 0.0, a0.cos()) * d.blade_width_m * 0.3;
    let top = Vec3::Y * height + bend;
    let stem = tone(green, d.tones.0);
    let i0 = m.corner(root, -side, 0.0, stem, r);
    m.corner(root, side, 0.0, stem, r);
    m.corner(root, top, 1.0, stem, r);
    m.indices.extend([i0, i0 + 1, i0 + 2]);
    let leaves = 3 + (h(83) * 3.0) as i32;
    for l in 0..leaves {
        let s = 84 + l * 5;
        let up = ((0.12 + 0.6 * l as f32 / leaves as f32) * height).max(0.03);
        let a = a0 + l as f32 * 2.4 + h(s) * 0.8;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let across = Vec3::new(-out.z, 0.0, out.x);
        let len = height * (0.55 - 0.3 * l as f32 / leaves as f32) * (0.8 + 0.4 * h(s + 1));
        let wide = len * 0.24;
        let base = Vec3::Y * up + bend * (up / height);
        let mid = base + out * len * 0.5 + Vec3::Y * len * 0.22;
        let mut tip = base + out * len + Vec3::Y * len * (0.25 - 0.4 * h(s + 2));
        // (a drooping leaf's tip stays off the ground)
        tip.y = tip.y.max(0.03);
        let sway = 0.25 + 0.6 * up / height;
        let colour = tone(green, if h(s + 3) < 0.5 { d.tones.0 * 0.5 } else { d.tones.1 });
        let i1 = m.corner(root, base, sway * 0.6, colour, r);
        m.corner(root, mid - across * wide, sway, colour, r);
        m.corner(root, mid + across * wide, sway, tone(colour, 0.14), r);
        m.corner(root, tip, sway, tone(colour, 0.14), r);
        m.indices.extend([i1, i1 + 1, i1 + 2, i1 + 1, i1 + 3, i1 + 2]);
    }
    if headed {
        let n = d.flower_colours.len().max(1);
        let (cr, cg, cb) = d.flower_colours.get((h(79) * n as f32) as usize % n).copied().unwrap_or((1.0, 1.0, 1.0));
        let petal = Vec3::new(cr, cg, cb);
        mound(m, root, top - Vec3::Y * head * 0.1, head, a0, tone(petal, -0.2), petal, 1.0, r);
    }
}

/// A low mound on four corners: its top lighter than its foot, so it reads as a stone under the ground's flat light.
fn mound(m: &mut CoverMesh, root: Vec3, centre: Vec3, size: f32, turn: f32, foot: Vec3, top: Vec3, sway: f32, r: f32) {
    let i0 = m.roots.len() as u32;
    for c in 0..4 {
        let a = turn + c as f32 * std::f32::consts::FRAC_PI_2;
        let reach = size * 0.5 * if c % 2 == 0 { 1.0 } else { 0.72 };
        m.corner(root, centre + Vec3::new(a.cos() * reach, 0.0, a.sin() * reach), sway, foot, r);
    }
    m.corner(root, centre + Vec3::Y * size * 0.45, sway, top, r);
    for c in 0..4 {
        m.indices.extend([i0 + c, i0 + (c + 1) % 4, i0 + 4]);
    }
}

fn stone(m: &mut CoverMesh, root: Vec3, it: &Item, d: &CoverData, r: f32) {
    let h = |salt: i32| hash(it.seed, salt);
    let size = d.stone_m.0 + (d.stone_m.1 - d.stone_m.0) * h(40) * h(41);
    let grey = Vec3::new(d.stone.0, d.stone.1, d.stone.2);
    let colour = grey.lerp(it.colour, d.stone_ground.clamp(0.0, 1.0)) * (0.85 + 0.3 * h(42));
    mound(m, root, Vec3::ZERO, size, h(43) * std::f32::consts::TAU, tone(colour, -0.25), tone(colour, 0.15), 0.0, r);
}

fn flower(m: &mut CoverMesh, root: Vec3, it: &Item, d: &CoverData, k: &CoverKind, r: f32) {
    let h = |salt: i32| hash(it.seed, salt);
    // the head's top stays under the kind's tallest blade
    let head = d.flower_m.max(0.01);
    let height = (k.height_m.0 + (k.height_m.1 - k.height_m.0) * h(50) - head * 0.45).max(0.05);
    let a = h(51) * std::f32::consts::TAU;
    let side = Vec3::new(a.cos(), 0.0, a.sin()) * d.blade_width_m * 0.3;
    let top = Vec3::Y * height + Vec3::new(-side.z, 0.0, side.x) * 2.0;
    let stem = tone(it.colour * Vec3::new(k.tint.0, k.tint.1, k.tint.2), d.tones.0);
    let i0 = m.corner(root, -side, 0.0, stem, r);
    m.corner(root, side, 0.0, stem, r);
    m.corner(root, top, 1.0, stem, r);
    m.indices.extend([i0, i0 + 1, i0 + 2]);
    let n = d.flower_colours.len().max(1);
    let (cr, cg, cb) = d.flower_colours.get((h(52) * n as f32) as usize % n).copied().unwrap_or((1.0, 1.0, 1.0));
    let petal = Vec3::new(cr, cg, cb);
    mound(m, root, top - Vec3::Y * head * 0.1, head, a, tone(petal, -0.2), petal, 1.0, r);
}

/// A built cell (which one: for the inspector).
#[derive(Component)]
pub struct CoverCell(#[allow(dead_code)] pub IVec2);

/// The parts of a cell's entity besides its mesh and material: drawn, casting no shadow, and nothing else (no
/// collider, no name the bullet marks look for).
pub fn cell_bundle(cell: IVec2, origin: Vec3, aabb: Aabb) -> impl Bundle {
    (CoverCell(cell), Transform::from_translation(origin), aabb, NotShadowCaster, Name::new("ground cover"))
}

/// Builds the cells near the camera, a few a frame (and again those whose ground changed), and drops those out of
/// range.
#[allow(clippy::too_many_arguments)]
fn grow_cover(
    mut commands: Commands,
    mut field: ResMut<CoverField>,
    switch: Res<CoverSwitch>,
    camera: Query<&GlobalTransform, With<ViewCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CoverMaterial>>,
) {
    let look = SurfaceLook::current();
    let d = &look.cover;
    if !switch.0.unwrap_or(d.enabled) || field.look.is_none() {
        if !field.built.is_empty() {
            field.drop_cells(&mut commands);
        }
        return;
    }
    let Some(eye) = camera.iter().next().map(|c| c.translation()) else { return };
    let eye = Vec2::new(eye.x, eye.z);
    let cell_m = field.cell_m.max(1.0);
    let reach = d.range_m.max(cell_m);
    let centre = |c: IVec2| (c.as_vec2() + 0.5) * cell_m;
    // out of range (and two cells more, so a step back and forth builds nothing)
    let gone: Vec<IVec2> =
        field.built.keys().copied().filter(|&c| centre(c).distance(eye) > reach + 2.0 * cell_m).collect();
    for c in gone {
        if let Some(Built { entity: Some(e), .. }) = field.built.remove(&c) {
            commands.entity(e).try_despawn();
        }
    }
    // the cells in range that are not built or whose ground changed, nearest first
    let (c0, c1) = (cell_of(eye - reach, cell_m), cell_of(eye + reach, cell_m));
    let mut todo: Vec<(f32, IVec2)> = Vec::new();
    for x in c0.x..=c1.x {
        for z in c0.y..=c1.y {
            let c = IVec2::new(x, z);
            let dist = centre(c).distance(eye);
            let wanted = match field.built.get(&c) {
                Some(b) => b.stale,
                None => field.cells.contains_key(&c),
            };
            if wanted && dist <= reach + 0.71 * cell_m {
                todo.push((dist, c));
            }
        }
    }
    // after a jump (a spawn, a capture shot) everything at once; else a few a frame
    let jumped = field.last_eye.is_none_or(|l| l.distance(eye) > 2.0 * cell_m);
    field.last_eye = Some(eye);
    if todo.is_empty() {
        return;
    }
    todo.sort_by(|a, b| a.0.total_cmp(&b.0));
    let most = if jumped { usize::MAX } else { d.builds_per_frame.max(1) as usize };
    let Some((cel, wind)) = field.look else { return };
    let material = match field.material.clone() {
        Some(m) => m,
        None => {
            let wind = if wind.length_squared() > 0.5 { wind } else { look.wind_dir() };
            let m = materials.add(cover_material(cel, d, wind));
            field.material = Some(m.clone());
            m
        }
    };
    for (_, cell) in todo.into_iter().take(most) {
        let old = field.built.get(&cell).and_then(|b| b.entity);
        let items = scatter(cell, &field.in_cell(cell), d);
        let entity = (!items.is_empty()).then(|| {
            let lo = items.iter().fold(Vec3::MAX, |m, i| m.min(i.at));
            let hi = items.iter().fold(Vec3::MIN, |m, i| m.max(i.at));
            let origin = Vec3::new((cell.x as f32 + 0.5) * cell_m, lo.y, (cell.y as f32 + 0.5) * cell_m);
            let mesh = cover_mesh(&items, origin, d);
            // the box holds the roots; the blades reach up and out of it, and sway
            let pad = Vec3::splat(d.tallest_m() + d.sway_m + 0.3);
            let aabb = Aabb::from_min_max(lo - origin - pad, hi - origin + pad);
            commands
                .spawn((
                    Mesh3d(meshes.add(mesh.into_mesh())),
                    MeshMaterial3d(material.clone()),
                    cell_bundle(cell, origin, aabb),
                ))
                .id()
        });
        if let Some(old) = old {
            commands.entity(old).try_despawn();
        }
        field.built.insert(cell, Built { entity, stale: false });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_art::harbour::surface::COVER_TALLEST_M;

    fn data() -> CoverData {
        SurfaceLook::embedded().cover
    }

    /// A flat square of ground, `size` metres from the origin, as two triangles.
    fn ground(size: f32, y: f32, cover: Cover) -> Vec<CoverTri> {
        let (a, b, c, e) =
            (Vec3::new(0.0, y, 0.0), Vec3::new(size, y, 0.0), Vec3::new(size, y, size), Vec3::new(0.0, y, size));
        let colour = Vec3::new(0.2, 0.5, 0.2);
        let cover = Some(cover);
        let n = [Vec3::Y; 3];
        vec![
            CoverTri { p: [a, c, b], n, cover, colour, bias: 0.0 },
            CoverTri { p: [a, e, c], n, cover, colour, bias: 0.0 },
        ]
    }

    /// Density: a cell of grass holds about `per_m2` items a square metre, a dry one its own fewer; every item lies
    /// on its ground inside its cell; a cell is the same whenever it is built; no item is in two cells.
    #[test]
    fn cover_follows_its_kinds_density_and_stays_on_its_ground() {
        let d = data();
        let cell_m = d.cell_m;
        let mut field = CoverField::default();
        field.add(ground(4.0 * cell_m, 2.5, Cover::Grass), cell_m);
        let mut all = Vec::new();
        for x in 0..4 {
            for z in 0..4 {
                let cell = IVec2::new(x, z);
                let items = scatter(cell, &field.in_cell(cell), &d);
                assert_eq!(items, scatter(cell, &field.in_cell(cell), &d), "a cell is the same whenever it is built");
                let want = d.kinds[&Cover::Grass].per_m2 * cell_m * cell_m;
                assert!(
                    (items.len() as f32 - want).abs() < 0.2 * want,
                    "{} items in a cell, about {want} wanted",
                    items.len()
                );
                for i in &items {
                    assert!((i.at.y - 2.5).abs() < 1e-4 && cell_of(Vec2::new(i.at.x, i.at.z), cell_m) == cell, "{i:?}");
                }
                all.extend(items);
            }
        }
        let mut seeds: Vec<(i32, i32)> = all.iter().map(|i| (i.seed.x, i.seed.y)).collect();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds.len(), all.len(), "no item is in two cells, or twice on the seam between two triangles");
        // off the ground: nothing
        assert!(scatter(IVec2::new(9, 9), &field.in_cell(IVec2::new(9, 9)), &d).is_empty());
        // a sparser kind
        let dry = scatter(IVec2::ZERO, &ground(cell_m, 0.0, Cover::Dry), &d);
        let share = d.kinds[&Cover::Dry].per_m2 / d.kinds[&Cover::Grass].per_m2;
        let grass = d.kinds[&Cover::Grass].per_m2 * cell_m * cell_m;
        assert!(!dry.is_empty() && (dry.len() as f32) < grass * share * 1.5, "{} dry items", dry.len());
        // on a slope the items lie on it
        let slope = [CoverTri {
            p: [Vec3::ZERO, Vec3::new(0.0, 0.0, cell_m), Vec3::new(cell_m, 2.0, 0.0)],
            n: [Vec3::new(-2.0, cell_m, 0.0).normalize(); 3],
            cover: Some(Cover::Grass),
            colour: Vec3::ONE,
            bias: 0.0,
        }];
        for i in scatter(IVec2::ZERO, &slope, &d) {
            assert!((i.at.y - i.at.x * 2.0 / cell_m).abs() < 1e-3, "{i:?}");
            // and are lit by the slope's normal, not straight up
            assert!((i.normal - slope[0].n[0]).length() < 1e-4 && i.normal.y < 0.99, "{i:?}");
        }
        let mesh = cover_mesh(&scatter(IVec2::ZERO, &slope, &d), Vec3::ZERO, &d);
        assert!(!mesh.normals.is_empty() && mesh.normals.len() == mesh.roots.len());
        assert!(mesh.normals.iter().all(|n| (Vec3::from_array(*n) - slope[0].n[0]).length() < 1e-4));
    }

    /// Cover is low and light: blades stand 0.35 m at most and nothing over 0.6 m (it cannot hide a player), blades are at least a hand
    /// high, an item is a few triangles, and the whole of it in range stays inside the budget.
    #[test]
    fn cover_is_low_and_inside_its_budget() {
        let d = data();
        for cover in Cover::ALL {
            let items = scatter(IVec2::ZERO, &ground(d.cell_m, 0.0, cover), &d);
            let mesh = cover_mesh(&items, Vec3::ZERO, &d);
            // ordinary blades stay under a knee; tufts and weeds stand taller, never over COVER_TALLEST_M
            let k = &d.kinds[&cover];
            assert!(k.height_m.1 <= 0.35 + 1e-4 && k.tallest_m() <= COVER_TALLEST_M + 1e-4, "{cover:?}: {k:?}");
            assert!(mesh.tallest() <= k.tallest_m() + 1e-4, "{cover:?}: {} m tall", mesh.tallest());
            assert!(mesh.tallest() >= 0.1 || d.kinds[&cover].stones > 0.8, "{cover:?}: {} m", mesh.tallest());
            assert!(
                mesh.triangles() <= items.len() * 8,
                "{cover:?}: {} triangles for {} items",
                mesh.triangles(),
                items.len()
            );
            assert_eq!(mesh.roots.len(), mesh.offsets.len());
            assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.roots.len()));
            // every corner of an item carries the item's number, and only what stands up sways
            assert!(mesh.offsets.iter().all(|o| (0.0..=1.0).contains(&o[3]) && (o[3] == 0.0 || o[1] > 0.02)));
            assert!(mesh.b_r.iter().all(|b| (0.0..1.0).contains(&b[1])));
        }
        // the budget (DESIGN_DELTAS 108): everything in range on open grass, before the shader thins it
        let k = &d.kinds[&Cover::Grass];
        let items = std::f32::consts::PI * (d.range_m + d.cell_m).powi(2) * k.per_m2;
        let cell = scatter(IVec2::ZERO, &ground(d.cell_m, 0.0, Cover::Grass), &d);
        let per_item = cover_mesh(&cell, Vec3::ZERO, &d).triangles() as f32 / cell.len().max(1) as f32;
        let tris = items * per_item;
        assert!(items < 90_000.0 && tris < 420_000.0, "{items} items, {tris} triangles in range");
        // tall grass and weeds are there, and they are the few (DIRECTION_LOG 77)
        let mesh = cover_mesh(&cell, Vec3::ZERO, &d);
        assert!(mesh.tallest() > 0.4, "no tall grass in a cell of grass: {} m", mesh.tallest());
        let tall = mesh.offsets.iter().filter(|o| o[1] > 0.36).count() as f32 / mesh.offsets.len() as f32;
        assert!(tall > 0.002 && tall < 0.12, "{tall} of the corners stand over the blades");
    }

    /// The fade: all of it near, each item gone at a distance of its own inside the fade range (the cover thins
    /// out), all of it gone at the range's end, never growing with distance; and cells are built a little further
    /// than cover shows, so none appears in view.
    #[test]
    fn cover_thins_out_and_is_gone_by_fifty_metres() {
        let d = data();
        let fade = cover_uniform(&d, Vec2::X).fade;
        assert!((40.0..=60.0).contains(&fade.y) && d.range_m >= fade.y);
        for r in [0.0, 0.25, 0.5, 0.99] {
            assert_eq!(shown(1.0, r, fade), 1.0);
            assert_eq!(shown(fade.y, r, fade), 0.0);
            assert_eq!(shown(fade.y + 30.0, r, fade), 0.0);
            let mut last = 1.0;
            for step in 0..700 {
                let s = shown(step as f32 * 0.1, r, fade);
                assert!(s <= last + 1e-6, "cover grows with distance at {} m", step as f32 * 0.1);
                last = s;
            }
        }
        // half way through the fade range some items show and some are gone
        let mid = (fade.x + fade.y) / 2.0;
        assert_eq!((shown(mid, 0.05, fade), shown(mid, 0.95, fade)), (0.0, 1.0));
        // before the fade range everything shows
        assert_eq!(shown(fade.x - fade.z - 0.1, 0.0, fade), 1.0);
        let u = cover_uniform(&d, Vec2::new(0.0, 3.0));
        assert_eq!((u.wind.x, u.wind.y, u.wind.z), (0.0, 1.0, d.sway_m));
    }

    /// Only ground: triangles that face up, of meshes that are no blend skirt, and not an object's.
    #[test]
    fn cover_stands_on_ground_only() {
        use vetf_art::harbour::Paint;
        use vetf_art::harbour::mesh::ArtMesh;
        let mut art = ArtMesh::default();
        // a floor (two triangles up), a box on it (its top faces up too, but it is an object), a wall
        art.poly(
            Paint::Grass,
            &[Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 4.0, 0.0), Vec3::new(0.0, 4.0, 0.0)],
            Vec3::Z,
        );
        art.object(|m| m.cuboid(Paint::Grass, Vec3::new(1.0, 1.0, 0.0), Vec3::new(2.0, 2.0, 1.0)));
        art.poly(
            Paint::Grass,
            &[Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 3.0), Vec3::new(0.0, 0.0, 3.0)],
            Vec3::NEG_Y,
        );
        art.tri_w(
            Paint::Grass,
            [Vec3::new(4.0, 0.0, 0.0), Vec3::new(8.0, 0.0, 0.0), Vec3::new(4.0, 4.0, 0.0)],
            Vec3::Z,
            [1.0, -4.0, 1.0],
        );
        let meshes = art.into_meshes();
        assert_eq!(meshes.len(), 2, "the grass and its skirt");
        let at = GlobalTransform::from_translation(Vec3::new(100.0, 5.0, 0.0));
        let up: Vec<([Vec3; 3], [Vec3; 3], bool)> = meshes.iter().flat_map(|(_, m)| ground_tris(m, &at, 0.8)).collect();
        let ground: Vec<[Vec3; 3]> = up.iter().filter(|(_, _, object)| !object).map(|(p, _, _)| *p).collect();
        assert_eq!(ground.len(), 2, "the floor's two triangles: not the box's top, the wall or the skirt");
        assert!(ground.iter().flatten().all(|p| (p.y - 5.0).abs() < 1e-5 && p.x >= 100.0));
        assert_eq!(up.len(), 4, "and the box's top, as an object's: it lies over the ground");
        assert!(up.iter().filter(|(_, _, object)| *object).flat_map(|(p, _, _)| p).all(|p| (p.y - 6.0).abs() < 1e-5));
        // each corner carries the mesh's normal (the floor's: straight up)
        assert!(up.iter().flat_map(|(_, n, _)| n).all(|n| (*n - Vec3::Y).length() < 1e-5));
        // a slope steeper than the data allows grows nothing
        let mut steep = ArtMesh::default();
        steep.poly(
            Paint::Grass,
            &[Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 1.5), Vec3::new(0.0, 1.0, 1.5)],
            Vec3::new(0.0, -1.5, 1.0),
        );
        assert!(ground_tris(&steep.into_meshes()[0].1, &GlobalTransform::IDENTITY, 0.8).is_empty());
    }

    /// Art only: out of the depth prepass (ink, decals) and the shadow maps; a cell's entity is a mesh that casts no
    /// shadow and carries nothing the simulation or the bullet marks look for; and building cover leaves the
    /// level's collision as it was.
    #[test]
    fn cover_adds_no_collision_and_nothing_sees_it() {
        assert!(!CoverExt::enable_prepass() && !CoverExt::enable_shadows());
        let mut world = World::new();
        let aabb = Aabb::from_min_max(Vec3::ZERO, Vec3::ONE);
        let e = world.spawn(cell_bundle(IVec2::new(1, 2), Vec3::ZERO, aabb)).id();
        let cell = world.entity(e);
        assert!(cell.contains::<NotShadowCaster>() && cell.contains::<CoverCell>());
        assert!(!cell.contains::<MeshMaterial3d<CelMaterial>>(), "bullet marks read the cel material's meshes only");
        let parts = cell.archetype().components().len();
        assert!(parts <= 12, "a cover cell is a drawn mesh and nothing else ({parts} components)");
        // the mesh lives in the render world only: nothing on the CPU can ask it anything after it is built
        let d = data();
        let items = scatter(IVec2::ZERO, &ground(d.cell_m, 0.0, Cover::Grass), &d);
        let mesh = cover_mesh(&items, Vec3::ZERO, &d).into_mesh();
        assert_eq!(mesh.asset_usage, RenderAssetUsages::RENDER_WORLD);
    }

    /// Cover does not grow through what lies over its ground: a road painted on the grass (a few millimetres up), a
    /// patch of another paint in the grass's plane that is drawn on top, a pallet; a roof far above is no matter.
    /// And what a mesh gave goes when the mesh does, the cells it reached into built again.
    #[test]
    fn cover_does_not_grow_through_what_lies_on_its_ground() {
        let d = data();
        let cell_m = d.cell_m;
        let grass = ground(cell_m, 0.0, Cover::Grass);
        let all = scatter(IVec2::ZERO, &grass, &d).len();
        let over = |x0: f32, x1: f32, y: f32, bias: f32| {
            let (a, b, c, e) =
                (Vec3::new(x0, y, 0.0), Vec3::new(x1, y, 0.0), Vec3::new(x1, y, cell_m), Vec3::new(x0, y, cell_m));
            let t = |p| CoverTri { p, n: [Vec3::Y; 3], cover: None, colour: Vec3::ONE, bias };
            vec![t([a, c, b]), t([a, e, c])]
        };
        let with = |extra: Vec<CoverTri>| {
            let mut tris = grass.clone();
            tris.extend(extra);
            scatter(IVec2::ZERO, &tris, &d)
        };
        // a road over the cell's first half, 3 mm up
        let road = with(over(0.0, cell_m / 2.0, 0.003, 0.0));
        assert!(
            road.iter().all(|i| i.at.x >= cell_m / 2.0)
                && (road.len() as f32 - all as f32 / 2.0).abs() < 0.15 * all as f32
        );
        // a pallet's top
        assert!(with(over(0.0, cell_m / 2.0, 0.15, 0.0)).iter().all(|i| i.at.x >= cell_m / 2.0));
        // in the grass's plane: the one drawn on top wins, and one under it changes nothing
        assert!(with(over(0.0, cell_m / 2.0, 0.0, 32.0)).iter().all(|i| i.at.x >= cell_m / 2.0));
        let mut under = grass.clone();
        under.iter_mut().for_each(|t| t.bias = 32.0);
        under.extend(over(0.0, cell_m, 0.0, 0.0));
        assert_eq!(scatter(IVec2::ZERO, &under, &d).len(), all);
        // a roof, and a floor below
        assert_eq!(with(over(0.0, cell_m, 3.0, 0.0)).len(), all);
        assert_eq!(with(over(0.0, cell_m, -0.2, 0.0)).len(), all);
        // only what lies over ground: nothing to scatter
        assert!(scatter(IVec2::ZERO, &over(0.0, cell_m, 0.0, 0.0), &d).is_empty());

        let mut field = CoverField::default();
        let ground_range = field.add(grass.clone(), cell_m);
        field.built.insert(IVec2::ZERO, Built { entity: None, stale: false });
        let pallet = field.add(over(0.0, cell_m / 2.0, 0.15, 0.0), cell_m);
        assert!(field.built[&IVec2::ZERO].stale, "a cell is built again when something is put on its ground");
        let covered = scatter(IVec2::ZERO, &field.in_cell(IVec2::ZERO), &d).len();
        assert!(covered < all);
        field.built.get_mut(&IVec2::ZERO).unwrap().stale = false;
        field.remove(pallet);
        assert!(field.built[&IVec2::ZERO].stale);
        assert_eq!(scatter(IVec2::ZERO, &field.in_cell(IVec2::ZERO), &d).len(), all);
        field.remove(ground_range);
        assert!(field.cells.is_empty(), "a mesh that goes leaves nothing in the grid");
    }

    /// A cover pipeline never reads its normals from the normal prepass (cover is not in it: in front of the sky a
    /// blade got no normal at all and came out unlit); every other definition stays, and Bevy still names it so.
    #[test]
    fn cover_lights_by_its_own_normal() {
        let count = ShaderDefVal::UInt("MAX_CASCADES_PER_LIGHT".to_string(), 4);
        let mut defs: Vec<ShaderDefVal> =
            vec!["VERTEX_COLORS".into(), PREPASS_NORMALS.into(), "DEPTH_PREPASS".into(), count.clone()];
        own_normals(&mut defs);
        assert_eq!(defs, vec!["VERTEX_COLORS".into(), "DEPTH_PREPASS".into(), count]);
        // Bevy 0.19.1's main pass: `LOAD_PREPASS_NORMALS` (bevy_pbr render/mesh.rs, pbr_fragment.wgsl)
        assert_eq!(PREPASS_NORMALS, "LOAD_PREPASS_NORMALS");
        assert!(!<CoverExt as MaterialExtension>::enable_prepass());
    }

    /// ground_cover.wgsl compiles (naga, as Bevy builds it; Bevy's modules as stubs with Bevy 0.19.1's signatures)
    /// with the attributes a cover mesh has, and its fade is the Rust one.
    #[test]
    fn the_cover_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        const STUBS: &[&str] = &[
            "#define_import_path bevy_pbr::forward_io
            struct Vertex {
                @builtin(instance_index) instance_index: u32,
                @location(0) position: vec3<f32>,
                @location(1) normal: vec3<f32>,
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            #ifdef VERTEX_UVS_B
                @location(3) uv_b: vec2<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(5) color: vec4<f32>,
            #endif
            }
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) world_normal: vec3<f32>,
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            #ifdef VERTEX_UVS_B
                @location(3) uv_b: vec2<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(5) color: vec4<f32>,
            #endif
            #ifdef VERTEX_OUTPUT_INSTANCE_INDEX
                @location(6) @interpolate(flat) instance_index: u32,
            #endif
            }",
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { world_position: vec3<f32>, clip_from_world: mat4x4<f32>, }
            struct Globals { time: f32, delta_time: f32, frame_count: u32, }
            @group(0) @binding(0) var<uniform> view: View;
            @group(0) @binding(1) var<uniform> globals: Globals;",
            "#define_import_path bevy_pbr::mesh_functions
            fn get_world_from_local(instance_index: u32) -> mat4x4<f32> {
                let s = f32(instance_index);
                return mat4x4<f32>(vec4(1.0, 0.0, 0.0, 0.0), vec4(0.0, 1.0, 0.0, 0.0), vec4(0.0, 0.0, 1.0, 0.0), vec4(s, 0.0, 0.0, 1.0));
            }
            fn mesh_position_local_to_world(world_from_local: mat4x4<f32>, vertex_position: vec4<f32>) -> vec4<f32> {
                return world_from_local * vertex_position;
            }
            fn mesh_normal_local_to_world(vertex_normal: vec3<f32>, instance_index: u32) -> vec3<f32> {
                return normalize((get_world_from_local(instance_index) * vec4(vertex_normal, 0.0)).xyz);
            }",
            "#define_import_path bevy_pbr::view_transformations
            #import bevy_pbr::mesh_view_bindings as view_bindings
            fn position_world_to_clip(world_pos: vec3<f32>) -> vec4<f32> {
                return view_bindings::view.clip_from_world * vec4(world_pos, 1.0);
            }",
        ];
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let source = std::fs::read_to_string(&path).expect("ground_cover.wgsl exists");
        for defs in [
            &["VERTEX_UVS_A", "VERTEX_UVS_B", "VERTEX_COLORS"][..],
            &["VERTEX_UVS_A", "VERTEX_UVS_B", "VERTEX_COLORS", "VERTEX_OUTPUT_INSTANCE_INDEX"][..],
            &[][..],
        ] {
            let mut all: HashMap<String, ShaderDefValue> =
                [("MATERIAL_BIND_GROUP".to_string(), ShaderDefValue::UInt(3))].into_iter().collect();
            all.extend(defs.iter().map(|d| (d.to_string(), ShaderDefValue::Bool(true))));
            let mut composer = Composer::default();
            for (i, stub) in STUBS.iter().enumerate() {
                composer
                    .add_composable_module(ComposableModuleDescriptor {
                        source: stub,
                        file_path: &format!("stub_{i}.wgsl"),
                        language: ShaderLanguage::Wgsl,
                        shader_defs: all.clone(),
                        ..Default::default()
                    })
                    .unwrap_or_else(|e| panic!("stub {i}: {e:?}"));
            }
            let module = composer
                .make_naga_module(NagaModuleDescriptor {
                    source: &source,
                    file_path: SHADER,
                    shader_type: ShaderType::Wgsl,
                    shader_defs: all,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("{SHADER} with {defs:?}: {}", e.emit_to_string(&composer)));
            let mut v =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("{SHADER} with {defs:?}: {e:?}"));
            assert!(module.entry_points.iter().any(|e| e.name == "vertex"));
        }
        // the fade's arithmetic is the Rust mirror's, and the uniform sits beside the cel material's two
        let fade =
            "let gone = mix(fade.x, fade.y, r);\n    return 1.0 - smoothstep(gone - max(fade.z, 0.01), gone, dist);";
        assert!(source.replace("\r\n", "\n").contains(fade));
        assert!(source.contains("@binding(102) var<uniform> cover: Cover"));
        let cel = std::fs::read_to_string(path.with_file_name("cel.wgsl")).unwrap();
        assert!(
            cel.contains("@binding(100) var<uniform> cel: Cel")
                && cel.contains("@binding(101) var<uniform> surface: Surface")
        );
    }
}
