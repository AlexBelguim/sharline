//! The extraction map's terrain meshes, built at load from the height field the simulation collides with.
//!
//! The grid is cut into 64 m chunks. Each chunk has four LODs (1, 2, 4 and 8 m quads) shown by distance from its
//! centre (`VisibilityRange`, crossfaded over view_distance.ron's fade bands, scaled by a scope's zoom), and each LOD is split into one sub-mesh per material slot: a land-cover
//! family (meadow, wheat, maize, ploughed, forest floor, dirt, rock, yard) and, for the crop families, the row
//! direction. Quads are split along their south-west to north-east diagonal, exactly as the collision does, so at
//! LOD0 what you see is what you stand on. Vertex colours carry the land-cover class tint (several classes share one
//! texture), UVs are planar in metres per the family's repeat (rotated along the crop rows), tangents are analytic.
//! Chunk borders get short skirts that hide the cracks between neighbouring LODs.

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use vetf_sim::maps::extraction::TerrainHeader;
use vetf_sim::movement::collision::Heightfield;

/// Quads per chunk side at LOD0 (1 m).
pub const CHUNK: usize = 64;
/// Quad size (samples) of each LOD.
pub const LOD_STEP: [usize; 4] = [1, 2, 4, 8];
/// Distance (m, from a chunk's centre) where each LOD ends; the next starts there.
pub const LOD_END: [f32; 4] = [150.0, 330.0, 720.0, f32::INFINITY];
/// The terrain under the Showhome v3 kit is drawn this much lower than its collision (which sits at the kit's own
/// ground level), so the kit's greybox ground never z-fights with it.
const UNDER_KIT_DROP: f32 = 0.03;

/// A material slot: a land-cover family, and for crop families whether the rows run at -60 degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Slot {
    pub family: usize,
    pub rows_minus: bool,
}

/// Every material slot the header can produce, in a stable order.
pub fn slots(header: &TerrainHeader) -> Vec<Slot> {
    let mut out = Vec::new();
    for (family, f) in header.families.iter().enumerate() {
        out.push(Slot { family, rows_minus: false });
        if f.rows {
            out.push(Slot { family, rows_minus: true });
        }
    }
    out
}

/// Per cover byte: the slot index and the class tint (`None` for bytes no class uses).
pub struct CoverTable {
    slot: [Option<u8>; 256],
    tint: [[f32; 3]; 256],
}

impl CoverTable {
    pub fn new(header: &TerrainHeader, slots: &[Slot]) -> Self {
        let mut slot = [None; 256];
        let mut tint = [[1.0; 3]; 256];
        for byte in 0..256usize {
            let Some(class) = header.class(byte as u8) else { continue };
            let Some(family) = header.family_index(&class.family) else { continue };
            let rows_minus = header.families[family].rows && byte as u8 & TerrainHeader::ROW_BIT != 0;
            slot[byte] = slots.iter().position(|s| *s == Slot { family, rows_minus }).map(|i| i as u8);
            tint[byte] = class.tint;
        }
        Self { slot, tint }
    }
}

/// The plain data of one sub-mesh: positions relative to the chunk's centre.
#[derive(Debug, Default, Clone)]
pub struct Part {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub tangents: Vec<[f32; 4]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u16>,
}

impl Part {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn into_mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U16(self.indices))
    }
}

/// One LOD of one chunk: its centre (Bevy) and a part per material slot that has quads here.
#[derive(Debug, Clone)]
pub struct ChunkLod {
    pub lod: usize,
    pub centre: Vec3,
    pub parts: Vec<(usize, Part)>,
}

/// What the meshes are built from.
pub struct Source<'a> {
    pub hf: &'a Heightfield,
    pub cover: &'a [u8],
    pub header: &'a TerrainHeader,
    pub slots: &'a [Slot],
    pub table: &'a CoverTable,
    /// Design rects (x0, y0, x1, y1) where the terrain is drawn a little lower (under the Showhome v3 kit).
    pub under_kit: &'a [[f32; 4]],
}

impl Source<'_> {
    /// Chunks along x and y.
    pub fn chunks(&self) -> (usize, usize) {
        ((self.hf.nx - 1).div_ceil(CHUNK), (self.hf.ny - 1).div_ceil(CHUNK))
    }

    fn cover_at(&self, i: usize, j: usize) -> u8 {
        let (qx, qy) = (self.hf.nx - 1, self.hf.ny - 1);
        self.cover[j.min(qy - 1) * qx + i.min(qx - 1)]
    }

    fn design(&self, i: usize, j: usize) -> (f32, f32) {
        (self.hf.origin[0] + i as f32 * self.hf.cell, self.hf.origin[1] + j as f32 * self.hf.cell)
    }

    /// The upward normal at sample (i, j) from the 1 m samples around it (Bevy).
    fn normal(&self, i: usize, j: usize) -> Vec3 {
        let (nx, ny) = (self.hf.nx, self.hf.ny);
        let h = |a: usize, b: usize| self.hf.sample(a.min(nx - 1), b.min(ny - 1));
        let (i0, i1) = (i.saturating_sub(1), (i + 1).min(nx - 1));
        let (j0, j1) = (j.saturating_sub(1), (j + 1).min(ny - 1));
        let dx = (h(i1, j) - h(i0, j)) / ((i1 - i0).max(1) as f32 * self.hf.cell);
        let dy = (h(i, j1) - h(i, j0)) / ((j1 - j0).max(1) as f32 * self.hf.cell);
        // design normal (-dh/dx, -dh/dy, 1) in Bevy = (x, z, -y)
        Vec3::new(-dx, 1.0, dy).normalize()
    }

    /// Whether the LOD quad with south-west sample (i, j) and size `s` has ground (no hole at its corners).
    fn has_ground(&self, i: usize, j: usize, s: usize) -> bool {
        let (qx, qy) = (self.hf.nx - 1, self.hf.ny - 1);
        let last = s.saturating_sub(1);
        [(i, j), (i + last, j), (i, j + last), (i + last, j + last)]
            .into_iter()
            .all(|(a, b)| !self.hf.is_hole(a.min(qx - 1), b.min(qy - 1)))
    }

    fn under_kit(&self, x: f32, y: f32) -> bool {
        self.under_kit.iter().any(|r| x > r[0] && x < r[2] && y > r[1] && y < r[3])
    }

    /// Builds one LOD of chunk (ci, cj).
    pub fn build(&self, ci: usize, cj: usize, lod: usize) -> ChunkLod {
        let s = LOD_STEP[lod];
        let (nx, ny) = (self.hf.nx, self.hf.ny);
        let i0 = ci * CHUNK;
        let j0 = cj * CHUNK;
        let i1 = ((ci + 1) * CHUNK).min(nx - 1);
        let j1 = ((cj + 1) * CHUNK).min(ny - 1);
        let (cx, cy) = self.design((i0 + i1) / 2, (j0 + j1) / 2);
        let centre = Vec3::new(cx, 0.0, -cy);
        let n = (i1 - i0) / s + 1;
        let mut parts: Vec<Option<(Part, Vec<u16>)>> = vec![None; self.slots.len()];
        for qj in 0..(j1 - j0) / s {
            for qi in 0..(i1 - i0) / s {
                let (i, j) = (i0 + qi * s, j0 + qj * s);
                if !self.has_ground(i, j, s) {
                    continue;
                }
                let cover = self.cover_at(i + s / 2, j + s / 2);
                let Some(slot) = self.table.slot[cover as usize] else { continue };
                let slot = slot as usize;
                let (part, map) = parts[slot].get_or_insert_with(|| (Part::default(), vec![u16::MAX; n * n]));
                let mut vertex = |a: usize, b: usize| -> u16 {
                    let k = ((b - j0) / s) * n + (a - i0) / s;
                    if map[k] == u16::MAX {
                        map[k] = self.vertex(part, a, b, cover, centre, slot);
                    }
                    map[k]
                };
                let (v00, v10, v01, v11) = (vertex(i, j), vertex(i + s, j), vertex(i, j + s), vertex(i + s, j + s));
                part.indices.extend_from_slice(&[v00, v10, v11, v00, v11, v01]);
                // skirts along the chunk's border, down by a little more than this LOD's error
                let depth = 0.25 + 0.35 * s as f32;
                if qi == 0 {
                    self.skirt(part, v01, v00, depth);
                }
                if i + s >= i1 {
                    self.skirt(part, v10, v11, depth);
                }
                if qj == 0 {
                    self.skirt(part, v00, v10, depth);
                }
                if j + s >= j1 {
                    self.skirt(part, v11, v01, depth);
                }
            }
        }
        let parts = parts.into_iter().enumerate().filter_map(|(k, p)| p.map(|(part, _)| (k, part))).collect();
        ChunkLod { lod, centre, parts }
    }

    fn vertex(&self, part: &mut Part, i: usize, j: usize, cover: u8, centre: Vec3, slot: usize) -> u16 {
        let (x, y) = self.design(i, j);
        let mut h = self.hf.sample(i, j);
        if self.under_kit(x, y) {
            h -= UNDER_KIT_DROP;
        }
        let n = self.normal(i, j);
        let family = &self.header.families[self.slots[slot].family];
        let angle: f32 = if family.rows { if self.slots[slot].rows_minus { -60f32 } else { 60f32 } } else { 0.0 };
        let (sa, ca) = angle.to_radians().sin_cos();
        let rep = family.repeat_m.max(0.01);
        // the Blender renders' planar mapping, with v flipped for Bevy's top-down texture rows
        let u = (x * ca + y * sa) / rep;
        let v = -(-x * sa + y * ca) / rep;
        // dP/du along the surface: design (cos a, sin a) -> Bevy (cos a, 0, -sin a), made tangent to the normal
        let t = Vec3::new(ca, 0.0, -sa);
        let t = (t - n * n.dot(t)).normalize_or(Vec3::X);
        let tint = self.table.tint[cover as usize];
        let macro_var = 0.92 + 0.08 * (x * 0.05 + (y * 0.043).cos() * 3.0).sin();
        let p = Vec3::new(x, h, -y) - centre;
        part.positions.push(p.to_array());
        part.normals.push(n.to_array());
        part.tangents.push([t.x, t.y, t.z, -1.0]);
        part.uvs.push([u, v]);
        part.colors.push([tint[0] * macro_var, tint[1] * macro_var, tint[2] * macro_var, 1.0]);
        (part.positions.len() - 1) as u16
    }

    /// A vertical strip hanging under the edge a -> b (both faces, so it hides the crack from either side).
    fn skirt(&self, part: &mut Part, a: u16, b: u16, depth: f32) {
        let base = part.positions.len() as u16;
        for &k in &[a, b] {
            let k = k as usize;
            let mut p = part.positions[k];
            p[1] -= depth;
            part.positions.push(p);
            part.normals.push(part.normals[k]);
            part.tangents.push(part.tangents[k]);
            part.uvs.push(part.uvs[k]);
            let c = part.colors[k];
            part.colors.push([c[0] * 0.8, c[1] * 0.8, c[2] * 0.8, 1.0]);
        }
        let (a2, b2) = (base, base + 1);
        part.indices.extend_from_slice(&[a, b2, b, a, a2, b2, a, b, b2, a, b2, a2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::maps::extraction::{CoverClass, CoverFile, Family, HeightFile, Water};

    fn header(nx: usize, ny: usize) -> TerrainHeader {
        TerrainHeader {
            origin: [0.0, 0.0],
            cell_m: 1.0,
            nx,
            ny,
            height: HeightFile {
                file: String::new(),
                offset_m: 0.0,
                scale_m: 0.001,
                hole: u16::MAX,
                sha256: String::new(),
            },
            cover: CoverFile { file: String::new(), sha256: String::new() },
            playable: [0.0, 0.0, 100.0, 100.0],
            showhome_flat: [0.0; 4],
            water: Water { bank_top: 0.0, upstream: -2.0, downstream: -3.0, weir_s: 0.0 },
            dike_crest: 5.0,
            crossings: Default::default(),
            families: vec![
                Family { id: "grass".into(), texture: "meadow".into(), repeat_m: 3.0, roughness: 0.9, rows: false },
                Family { id: "wheat".into(), texture: "wheat_rows".into(), repeat_m: 2.4, roughness: 0.9, rows: true },
            ],
            classes: vec![
                CoverClass {
                    id: 0,
                    name: "meadow".into(),
                    family: "grass".into(),
                    tint: [0.8, 0.9, 0.6],
                    phys: "grass".into(),
                },
                CoverClass {
                    id: 10,
                    name: "wheat".into(),
                    family: "wheat".into(),
                    tint: [1.0; 3],
                    phys: "soil".into(),
                },
            ],
        }
    }

    fn field(nx: usize, ny: usize, f: impl Fn(f32, f32) -> f32) -> Heightfield {
        let h = (0..ny).flat_map(|j| (0..nx).map(move |i| (i, j))).map(|(i, j)| f(i as f32, j as f32)).collect();
        Heightfield::new([0.0, 0.0], 1.0, nx, ny, h, |_| false).unwrap()
    }

    /// LOD0 vertices sit exactly on the collision surface, every LOD covers its chunk, the slots split by cover,
    /// and each sub-mesh stays within u16 indices.
    #[test]
    fn chunks_match_the_collision_and_split_by_material() {
        let (nx, ny) = (129, 129);
        let hf = field(nx, ny, |x, y| 0.3 * (x * 0.2).sin() + 0.2 * (y * 0.13).cos() + 0.01 * x);
        let header = header(nx, ny);
        // wheat (rows at -60 deg) on the east half, meadow on the west
        let cover: Vec<u8> = (0..(ny - 1) * (nx - 1)).map(|k| if k % (nx - 1) >= 64 { 10 | 0x80 } else { 0 }).collect();
        let slots = slots(&header);
        assert_eq!(slots.len(), 3, "grass, wheat +60, wheat -60");
        let table = CoverTable::new(&header, &slots);
        let src = Source { hf: &hf, cover: &cover, header: &header, slots: &slots, table: &table, under_kit: &[] };
        assert_eq!(src.chunks(), (2, 2));
        let east = src.build(1, 0, 0);
        assert_eq!(east.parts.len(), 1);
        assert_eq!(east.parts[0].0, 2, "the wheat slot with rows at -60 deg");
        let west = src.build(0, 1, 0);
        assert_eq!(west.parts[0].0, 0);
        for (lod, step) in LOD_STEP.iter().enumerate() {
            let c = src.build(1, 1, lod);
            let tris: usize = c.parts.iter().map(|(_, p)| p.triangles()).sum();
            let quads = (CHUNK / step).pow(2);
            // two triangles a quad, plus four (two-faced) per border edge segment
            assert_eq!(tris, quads * 2 + 4 * 4 * (CHUNK / step), "LOD {lod}");
            for (_, p) in &c.parts {
                assert!(p.positions.len() < u16::MAX as usize);
                assert_eq!(p.positions.len(), p.normals.len());
                assert_eq!(p.positions.len(), p.tangents.len());
            }
        }
        // LOD0 vertices on the surface the simulation collides with
        let c = src.build(0, 0, 0);
        for p in c.parts[0].1.positions.iter().step_by(37) {
            let world = Vec3::from_array(*p) + c.centre;
            if let Some(h) = hf.height_at(world) {
                assert!((world.y - h).abs() < 1e-4 || world.y < h - 0.2, "vertex {world} vs ground {h}");
            }
        }
        // normals point up, tangents lie in the surface
        for (n, t) in c.parts[0].1.normals.iter().zip(&c.parts[0].1.tangents) {
            let (n, t) = (Vec3::from_array(*n), Vec3::new(t[0], t[1], t[2]));
            assert!(n.y > 0.8 && n.dot(t).abs() < 1e-4);
        }
    }

    /// Holes (the Showhome v3 basement) are left open, and the terrain is drawn a little lower under the kit.
    #[test]
    fn holes_stay_open_and_the_kit_area_sits_lower() {
        let (nx, ny) = (65, 65);
        let h = vec![1.0; nx * ny];
        let hf = Heightfield::new([0.0, 0.0], 1.0, nx, ny, h, |k| {
            (20..30).contains(&(k % nx)) && (20..30).contains(&(k / nx))
        })
        .unwrap();
        let header = header(nx, ny);
        let cover = vec![0u8; (nx - 1) * (ny - 1)];
        let slots = slots(&header);
        let table = CoverTable::new(&header, &slots);
        let kit = [[0.0, 0.0, 10.0, 10.0]];
        let src = Source { hf: &hf, cover: &cover, header: &header, slots: &slots, table: &table, under_kit: &kit };
        let c = src.build(0, 0, 0);
        let tris: usize = c.parts.iter().map(|(_, p)| p.triangles()).sum();
        assert!(tris < 64 * 64 * 2 + 4 * 4 * 64, "the hole's quads are gone");
        let p = &c.parts[0].1;
        let low = p
            .positions
            .iter()
            .map(|q| Vec3::from_array(*q) + c.centre)
            .filter(|w| w.x > 1.0 && w.x < 9.0 && -w.z > 1.0 && -w.z < 9.0);
        assert!(low.clone().count() > 10 && low.into_iter().all(|w| (w.y - (1.0 - UNDER_KIT_DROP)).abs() < 1e-5));
    }
}
