//! Static mesh merging for a map's performance profile (`map_perf`): many kit and prop meshes that share a material
//! become one mesh, baked into the world exactly as each was drawn.
//!
//! Each member is baked the way Bevy's mesh shader places it: positions through its world transform; normals
//! through the inverse transpose, normalized (a zero normal stays zero); tangents through the transform's 3x3,
//! normalized, their handedness times the sign of its determinant (`mesh_tangent_local_to_world`). The triangles
//! keep their index order, so a mirrored member keeps the winding (and the culling) it had on screen. Every other
//! attribute (UVs, vertex colours) is copied as it is. The merged mesh sits at `origin`, so its vertices stay small.

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{
    Indices, MeshVertexAttribute, MeshVertexAttributeId, PrimitiveTopology, VertexAttributeValues, VertexFormat,
};
use bevy::prelude::*;

/// The vertex layout a mesh merges under: its attributes (id and format), sorted. Meshes merge only with meshes of
/// the same layout (the same pipeline and vertex buffer slab).
pub type Layout = Vec<(MeshVertexAttributeId, VertexFormat)>;

/// The layout a mesh merges under, or `None` when it cannot be merged: not a triangle list, skinned or morphed, an
/// attribute of a format this does not copy, attributes of different lengths, or no positions.
pub fn layout(mesh: &Mesh) -> Option<Layout> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList || mesh.has_morph_targets() {
        return None;
    }
    let attributes: Vec<_> = mesh.try_attributes().ok()?.collect();
    let vertices = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?.len();
    let mut out = Vec::with_capacity(attributes.len());
    for (attribute, values) in attributes {
        if attribute.id == Mesh::ATTRIBUTE_JOINT_INDEX.id || attribute.id == Mesh::ATTRIBUTE_JOINT_WEIGHT.id {
            return None;
        }
        let transformed = [Mesh::ATTRIBUTE_POSITION.id, Mesh::ATTRIBUTE_NORMAL.id, Mesh::ATTRIBUTE_TANGENT.id];
        let ok = if attribute.id == Mesh::ATTRIBUTE_POSITION.id || attribute.id == Mesh::ATTRIBUTE_NORMAL.id {
            matches!(values, VertexAttributeValues::Float32x3(_))
        } else if attribute.id == Mesh::ATTRIBUTE_TANGENT.id {
            matches!(values, VertexAttributeValues::Float32x4(_))
        } else {
            !transformed.contains(&attribute.id) && empty_like(values).is_some()
        };
        if !ok || values.len() != vertices {
            return None;
        }
        out.push((attribute.id, attribute.format));
    }
    out.sort_by_key(|(id, _)| *id);
    Some(out)
}

/// An empty list of the same kind, for the kinds the merge copies.
fn empty_like(values: &VertexAttributeValues) -> Option<VertexAttributeValues> {
    use VertexAttributeValues as V;
    Some(match values {
        V::Float32(_) => V::Float32(vec![]),
        V::Float32x2(_) => V::Float32x2(vec![]),
        V::Float32x3(_) => V::Float32x3(vec![]),
        V::Float32x4(_) => V::Float32x4(vec![]),
        V::Uint32(_) => V::Uint32(vec![]),
        V::Uint32x2(_) => V::Uint32x2(vec![]),
        V::Uint32x4(_) => V::Uint32x4(vec![]),
        V::Uint16x2(_) => V::Uint16x2(vec![]),
        V::Uint16x4(_) => V::Uint16x4(vec![]),
        V::Unorm16x2(_) => V::Unorm16x2(vec![]),
        V::Unorm16x4(_) => V::Unorm16x4(vec![]),
        V::Snorm16x2(_) => V::Snorm16x2(vec![]),
        V::Snorm16x4(_) => V::Snorm16x4(vec![]),
        V::Uint8x4(_) => V::Uint8x4(vec![]),
        V::Unorm8x4(_) => V::Unorm8x4(vec![]),
        V::Snorm8x4(_) => V::Snorm8x4(vec![]),
        _ => return None,
    })
}

/// Append `src` to `dst` (the same kind, as [`layout`] checked).
fn extend(dst: &mut VertexAttributeValues, src: &VertexAttributeValues) -> bool {
    use VertexAttributeValues as V;
    match (dst, src) {
        (V::Float32(a), V::Float32(b)) => a.extend_from_slice(b),
        (V::Float32x2(a), V::Float32x2(b)) => a.extend_from_slice(b),
        (V::Float32x3(a), V::Float32x3(b)) => a.extend_from_slice(b),
        (V::Float32x4(a), V::Float32x4(b)) => a.extend_from_slice(b),
        (V::Uint32(a), V::Uint32(b)) => a.extend_from_slice(b),
        (V::Uint32x2(a), V::Uint32x2(b)) => a.extend_from_slice(b),
        (V::Uint32x4(a), V::Uint32x4(b)) => a.extend_from_slice(b),
        (V::Uint16x2(a), V::Uint16x2(b)) => a.extend_from_slice(b),
        (V::Uint16x4(a), V::Uint16x4(b)) => a.extend_from_slice(b),
        (V::Unorm16x2(a), V::Unorm16x2(b)) => a.extend_from_slice(b),
        (V::Unorm16x4(a), V::Unorm16x4(b)) => a.extend_from_slice(b),
        (V::Snorm16x2(a), V::Snorm16x2(b)) => a.extend_from_slice(b),
        (V::Snorm16x4(a), V::Snorm16x4(b)) => a.extend_from_slice(b),
        (V::Uint8x4(a), V::Uint8x4(b)) => a.extend_from_slice(b),
        (V::Unorm8x4(a), V::Unorm8x4(b)) => a.extend_from_slice(b),
        (V::Snorm8x4(a), V::Snorm8x4(b)) => a.extend_from_slice(b),
        _ => return false,
    }
    true
}

/// One merged mesh in the making: its attributes in layout order, its indices, and where it sits.
pub struct MergedMesh {
    origin: Vec3,
    attributes: Vec<(MeshVertexAttribute, VertexAttributeValues)>,
    indices: Vec<u32>,
    vertices: u32,
}

impl MergedMesh {
    /// An empty merged mesh with `first`'s layout (attribute descriptions), placed at `origin`.
    pub fn new(first: &Mesh, origin: Vec3) -> Option<Self> {
        let mut attributes = Vec::new();
        for (attribute, values) in first.try_attributes().ok()? {
            attributes.push((*attribute, empty_like(values)?));
        }
        attributes.sort_by_key(|(a, _)| a.id);
        Some(Self { origin, attributes, indices: Vec::new(), vertices: 0 })
    }

    /// Bake `mesh`, drawn with `world`, into the merged mesh. False (and nothing added) if its layout differs.
    pub fn push(&mut self, mesh: &Mesh, world: &Affine3A) -> bool {
        let Some(layout) = layout(mesh) else { return false };
        if layout.len() != self.attributes.len()
            || layout.iter().zip(&self.attributes).any(|((id, format), (a, _))| *id != a.id || *format != a.format)
        {
            return false;
        }
        let Ok(count) = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).map(|p| p.len()) else { return false };
        let Ok(base) = u32::try_from(self.vertices as usize) else { return false };
        if base as usize + count > u32::MAX as usize {
            return false;
        }
        let m3 = Mat3::from(world.matrix3);
        let normal_matrix = m3.inverse().transpose();
        let handedness = if m3.determinant() < 0.0 { -1.0 } else { 1.0 };
        for (attribute, dst) in &mut self.attributes {
            let Ok(src) = mesh.try_attribute(attribute.id) else { return false };
            if attribute.id == Mesh::ATTRIBUTE_POSITION.id {
                let (VertexAttributeValues::Float32x3(out), VertexAttributeValues::Float32x3(p)) = (dst, src) else {
                    return false;
                };
                out.extend(p.iter().map(|v| (world.transform_point3(Vec3::from_array(*v)) - self.origin).to_array()));
            } else if attribute.id == Mesh::ATTRIBUTE_NORMAL.id {
                let (VertexAttributeValues::Float32x3(out), VertexAttributeValues::Float32x3(n)) = (dst, src) else {
                    return false;
                };
                out.extend(n.iter().map(|v| {
                    let v = Vec3::from_array(*v);
                    if v == Vec3::ZERO { [0.0; 3] } else { (normal_matrix * v).normalize_or_zero().to_array() }
                }));
            } else if attribute.id == Mesh::ATTRIBUTE_TANGENT.id {
                let (VertexAttributeValues::Float32x4(out), VertexAttributeValues::Float32x4(t)) = (dst, src) else {
                    return false;
                };
                out.extend(t.iter().map(|v| {
                    if *v == [0.0; 4] {
                        return [0.0; 4];
                    }
                    let xyz = (m3 * Vec3::new(v[0], v[1], v[2])).normalize_or_zero();
                    [xyz.x, xyz.y, xyz.z, v[3] * handedness]
                }));
            } else if !extend(dst, src) {
                return false;
            }
        }
        match mesh.try_indices_option() {
            Ok(Some(indices)) => self.indices.extend(indices.iter().map(|i| base + i as u32)),
            Ok(None) => self.indices.extend(base..base + count as u32),
            Err(_) => return false,
        }
        self.vertices += count as u32;
        true
    }

    /// The finished mesh: u32 indices, kept in both worlds (the bullet marks' kit surfaces and the perf probe read
    /// meshes in the main world, as they read the kit's own).
    pub fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        for (attribute, values) in self.attributes {
            mesh.insert_attribute(attribute, values);
        }
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// The cell (x/z) a point lies in, for cells `size` metres across.
pub fn cell_of(p: Vec3, size: f32) -> (i32, i32) {
    let size = size.max(1.0);
    ((p.x / size).floor() as i32, (p.z / size).floor() as i32)
}

/// A cell's centre on the ground (y 0): where a merged mesh of that cell sits.
pub fn cell_centre(cell: (i32, i32), size: f32) -> Vec3 {
    let size = size.max(1.0);
    Vec3::new((cell.0 as f32 + 0.5) * size, 0.0, (cell.1 as f32 + 0.5) * size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-triangle mesh with every attribute the kit uses.
    fn triangle() -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]])
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0, 0.0, 0.0, 1.0]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 0.5, 0.25, 1.0]; 3])
            .with_inserted_indices(Indices::U16(vec![0, 1, 2]))
    }

    fn positions(m: &Mesh) -> Vec<Vec3> {
        m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| Vec3::from(*p)).collect()
    }

    fn float3(m: &Mesh, a: MeshVertexAttribute) -> Vec<Vec3> {
        match m.attribute(a).unwrap() {
            VertexAttributeValues::Float32x3(v) => v.iter().map(|p| Vec3::from(*p)).collect(),
            _ => panic!(),
        }
    }

    fn float4(m: &Mesh, a: MeshVertexAttribute) -> Vec<Vec4> {
        match m.attribute(a).unwrap() {
            VertexAttributeValues::Float32x4(v) => v.iter().map(|p| Vec4::from(*p)).collect(),
            _ => panic!(),
        }
    }

    /// Baked members land where their transforms drew them, relative to the merged mesh's origin; normals follow
    /// the inverse transpose (a non-uniform scale tilts them), tangents the 3x3, both normalized; indices follow
    /// each member's vertices; UVs and colours are copied.
    #[test]
    fn members_bake_as_the_mesh_shader_places_them() {
        let tri = triangle();
        let origin = Vec3::new(10.0, 0.0, -10.0);
        let mut merged = MergedMesh::new(&tri, origin).unwrap();
        let a = Affine3A::from_translation(Vec3::new(12.0, 1.0, -9.0));
        let b = Affine3A::from_scale_rotation_translation(
            Vec3::new(2.0, 1.0, 1.0),
            Quat::from_rotation_y(0.7),
            Vec3::new(5.0, 0.0, 3.0),
        );
        assert!(merged.push(&tri, &a) && merged.push(&tri, &b));
        let mesh = merged.finish();
        let p = positions(&mesh);
        for (k, local) in positions(&tri).iter().enumerate() {
            assert!((p[k] + origin).abs_diff_eq(a.transform_point3(*local), 1e-5));
            assert!((p[k + 3] + origin).abs_diff_eq(b.transform_point3(*local), 1e-5));
        }
        let Some(Indices::U32(i)) = mesh.indices() else { panic!("u32 indices") };
        assert_eq!(i, &[0, 1, 2, 3, 4, 5]);
        let n = float3(&mesh, Mesh::ATTRIBUTE_NORMAL);
        let expect = (Mat3::from(b.matrix3).inverse().transpose() * Vec3::Z).normalize();
        assert!(n[3].abs_diff_eq(expect, 1e-5) && (n[3].length() - 1.0).abs() < 1e-5);
        assert_eq!(n[5], Vec3::ZERO, "a zero normal stays zero, as the shader leaves it");
        let t = float4(&mesh, Mesh::ATTRIBUTE_TANGENT);
        assert!(t[3].truncate().abs_diff_eq((Mat3::from(b.matrix3) * Vec3::X).normalize(), 1e-5));
        assert_eq!(t[3].w, 1.0);
        assert_eq!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap().len(), 6);
        assert_eq!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(), 6);
    }

    /// A mirrored member keeps its triangles' index order (the same screen winding as before) and flips its
    /// tangents' handedness, as the mesh shader does for a negative determinant.
    #[test]
    fn a_mirrored_member_keeps_its_winding_and_flips_its_handedness() {
        let tri = triangle();
        let mut merged = MergedMesh::new(&tri, Vec3::ZERO).unwrap();
        let mirror = Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        assert!(merged.push(&tri, &mirror));
        let mesh = merged.finish();
        let Some(Indices::U32(i)) = mesh.indices() else { panic!() };
        assert_eq!(i, &[0, 1, 2]);
        assert_eq!(positions(&mesh)[1], Vec3::new(-1.0, 0.0, 0.0));
        assert_eq!(float4(&mesh, Mesh::ATTRIBUTE_TANGENT)[0], Vec4::new(-1.0, 0.0, 0.0, -1.0));
    }

    /// Only meshes of one layout merge; skinned meshes, other topologies and odd attribute formats never do.
    #[test]
    fn only_matching_plain_triangle_meshes_merge() {
        let tri = triangle();
        let mut merged = MergedMesh::new(&tri, Vec3::ZERO).unwrap();
        let mut no_colour = triangle();
        no_colour.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        assert!(!merged.push(&no_colour, &Affine3A::IDENTITY), "another layout");
        assert_ne!(layout(&no_colour), layout(&tri));
        let lines = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3], [1.0; 3]]);
        assert!(layout(&lines).is_none());
        let skinned = triangle().with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1.0, 0.0, 0.0, 0.0]; 3]);
        assert!(layout(&skinned).is_none());
        let wide = MeshVertexAttribute::new("Wide", 0x5EED_0001, VertexFormat::Float64x2);
        let odd = triangle().with_inserted_attribute(wide, VertexAttributeValues::Float64x2(vec![[0.0, 0.0]; 3]));
        assert!(layout(&odd).is_none(), "a format the merge does not copy");
        // An unindexed member gets its own sequential indices after the first.
        let mut plain = triangle();
        plain.remove_indices();
        assert!(merged.push(&tri, &Affine3A::IDENTITY) && merged.push(&plain, &Affine3A::IDENTITY));
        let Some(Indices::U32(i)) = merged.finish().indices().cloned() else { panic!() };
        assert_eq!(i, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn cells_cover_the_map_in_squares() {
        assert_eq!(cell_of(Vec3::new(31.9, 5.0, -0.1), 32.0), (0, -1));
        assert_eq!(cell_of(Vec3::new(-0.1, 0.0, 64.0), 32.0), (-1, 2));
        assert_eq!(cell_centre((0, -1), 32.0), Vec3::new(16.0, 0.0, -16.0));
    }
}
