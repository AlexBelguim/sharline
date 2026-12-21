//! The machines' parts as modelled in Blender (`assets/machines/build_machines.py` writes
//! `assets/models/machines/machines.glb`): one node per [`Piece`], named as the piece, its pivot at the origin, one
//! primitive per paint slot (the material's name: `bone`, `orange`, `graphite`, `rubber`, `sensor`). A limb carries
//! the length it was built for in its extras (`len`), so a change of `machines.ron` stretches it to fit.
//!
//! The file is read by hand (a GLB is a JSON chunk and a binary chunk), since the view needs plain meshes per paint
//! and nothing else of a scene. When the file is no GLB (a Git LFS pointer in a checkout without LFS), [`load`]
//! gives nothing and the view draws the code-built pieces (`model::build`).

use super::model::{self, Piece};
use crate::harbour::Paint;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use serde_json::Value;
use std::collections::HashMap;
use vetf_sim::machines::AnimSpec;

/// The file, as built.
const FILE: &[u8] = include_bytes!("../../../../assets/models/machines/machines.glb");

/// One paint's faces of a piece.
pub struct Faces {
    pub paint: Paint,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// A piece as modelled: its faces per paint (Bevy frame, about its pivot) and the length a limb was built for.
pub struct Modelled {
    pub faces: Vec<Faces>,
    pub len: Option<f32>,
}

impl Modelled {
    #[cfg(test)]
    pub fn triangles(&self) -> usize {
        self.faces.iter().map(|f| f.indices.len() / 3).sum()
    }

    /// The piece's box (Bevy frame).
    #[cfg(test)]
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.faces.iter().flat_map(|f| f.positions.iter().copied());
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }

    /// The piece's meshes, a limb stretched along its length to `want` metres.
    pub fn into_meshes(self, want: Option<f32>) -> Vec<(Paint, Mesh)> {
        let stretch = match (self.len, want) {
            (Some(built), Some(want)) if built > 1e-4 => want / built,
            _ => 1.0,
        };
        self.faces
            .into_iter()
            .map(|f| {
                let positions: Vec<[f32; 3]> = f.positions.iter().map(|p| [p.x, p.y * stretch, p.z]).collect();
                let normals: Vec<[f32; 3]> = f.normals.iter().map(|n| n.to_array()).collect();
                // every face is flat (the cel shader's mark for a flat vertex: u = 1)
                let uvs = vec![[1.0f32, 0.0]; positions.len()];
                let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                    .with_inserted_indices(Indices::U32(f.indices));
                (f.paint, mesh)
            })
            .collect()
    }
}

/// The length a limb piece is drawn at.
pub fn limb_len(piece: Piece, anim: &AnimSpec) -> Option<f32> {
    match piece {
        Piece::HoundThigh | Piece::SkitterThigh => Some(anim.thigh_m),
        Piece::HoundShin | Piece::SkitterShin => Some(anim.shin_m),
        _ => None,
    }
}

fn piece_named(name: &str) -> Option<Piece> {
    Piece::ALL.into_iter().find(|p| format!("{p:?}") == name)
}

fn paint_named(name: &str) -> Option<Paint> {
    // Blender numbers a second material of a name ("bone.001")
    match name.split('.').next().unwrap_or(name) {
        "bone" => Some(model::BONE),
        "orange" => Some(model::ORANGE),
        "graphite" => Some(model::GRAPHITE),
        "rubber" => Some(model::RUBBER),
        "sensor" => Some(model::SENSOR),
        _ => None,
    }
}

/// Every piece of the built file, or nothing when the file is no GLB or lacks a piece.
pub fn load() -> Option<HashMap<Piece, Modelled>> {
    match parse(FILE) {
        Ok(p) if Piece::ALL.iter().all(|k| p.contains_key(k)) => Some(p),
        Ok(_) => {
            warn!("machines.glb lacks a piece: the machines are drawn from their code-built parts");
            None
        }
        Err(e) => {
            if FILE.starts_with(b"glTF") {
                warn!("machines.glb: {e}: the machines are drawn from their code-built parts");
            }
            None
        }
    }
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| "cut short".to_string())
}

/// A view over one accessor's bytes.
struct Accessor<'a> {
    data: &'a [u8],
    stride: usize,
    count: usize,
    component: u64,
    width: usize,
}

fn accessor<'a>(doc: &Value, bin: &'a [u8], index: u64) -> Result<Accessor<'a>, String> {
    let a = &doc["accessors"][index as usize];
    let view = &doc["bufferViews"][a["bufferView"].as_u64().ok_or("an accessor without a view")? as usize];
    let component = a["componentType"].as_u64().ok_or("no component type")?;
    let width = match a["type"].as_str() {
        Some("SCALAR") => 1,
        Some("VEC2") => 2,
        Some("VEC3") => 3,
        Some("VEC4") => 4,
        t => return Err(format!("accessor type {t:?}")),
    };
    let size = match component {
        5121 => 1,
        5123 => 2,
        5125 | 5126 => 4,
        c => return Err(format!("component type {c}")),
    };
    let count = a["count"].as_u64().ok_or("no count")? as usize;
    let stride = view["byteStride"].as_u64().map_or(size * width, |s| s as usize);
    let start = view["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
    let end = start + if count == 0 { 0 } else { stride * (count - 1) + size * width };
    let data = bin.get(start..end).ok_or("an accessor past the end of the file")?;
    Ok(Accessor { data, stride, count, component, width })
}

fn vec3s(a: &Accessor) -> Result<Vec<Vec3>, String> {
    if a.component != 5126 || a.width != 3 {
        return Err("positions and normals are float triples".into());
    }
    Ok((0..a.count)
        .map(|i| {
            let f = |k: usize| {
                let o = i * a.stride + k * 4;
                f32::from_le_bytes([a.data[o], a.data[o + 1], a.data[o + 2], a.data[o + 3]])
            };
            Vec3::new(f(0), f(1), f(2))
        })
        .collect())
}

fn indices(a: &Accessor) -> Result<Vec<u32>, String> {
    if a.width != 1 {
        return Err("indices are scalars".into());
    }
    Ok((0..a.count)
        .map(|i| {
            let o = i * a.stride;
            match a.component {
                5121 => a.data[o] as u32,
                5123 => u16::from_le_bytes([a.data[o], a.data[o + 1]]) as u32,
                _ => u32::from_le_bytes([a.data[o], a.data[o + 1], a.data[o + 2], a.data[o + 3]]),
            }
        })
        .collect())
}

fn floats<const N: usize>(v: &Value) -> Option<[f32; N]> {
    let a = v.as_array()?;
    let mut out = [0.0; N];
    (a.len() == N).then_some(())?;
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64()? as f32;
    }
    Some(out)
}

/// Reads the pieces of a GLB.
pub fn parse(file: &[u8]) -> Result<HashMap<Piece, Modelled>, String> {
    if !file.starts_with(b"glTF") {
        return Err("no GLB".into());
    }
    let json_len = u32_at(file, 12)? as usize;
    if u32_at(file, 16)? != 0x4E4F_534A {
        return Err("the first chunk is no JSON".into());
    }
    let json = file.get(20..20 + json_len).ok_or("cut short")?;
    let doc: Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let bin_at = 20 + json_len;
    let bin_len = u32_at(file, bin_at)? as usize;
    let bin = file.get(bin_at + 8..bin_at + 8 + bin_len).ok_or("cut short")?;
    let mut out = HashMap::new();
    for node in doc["nodes"].as_array().ok_or("no nodes")? {
        let Some(piece) = node["name"].as_str().and_then(piece_named) else { continue };
        let Some(mesh) = node["mesh"].as_u64() else { continue };
        // the pieces are exported with their pivots at the origin; a node's own placing is applied all the same
        let tf = Transform {
            translation: floats::<3>(&node["translation"]).map_or(Vec3::ZERO, Vec3::from),
            rotation: floats::<4>(&node["rotation"]).map_or(Quat::IDENTITY, Quat::from_array),
            scale: floats::<3>(&node["scale"]).map_or(Vec3::ONE, Vec3::from),
        };
        let mut faces = Vec::new();
        for prim in doc["meshes"][mesh as usize]["primitives"].as_array().ok_or("a mesh without primitives")? {
            let name = prim["material"].as_u64().and_then(|m| doc["materials"][m as usize]["name"].as_str());
            let paint = name.and_then(paint_named).ok_or_else(|| format!("{piece:?}: material {name:?}"))?;
            let at = prim["attributes"]["POSITION"].as_u64().ok_or("no positions")?;
            let nor = prim["attributes"]["NORMAL"].as_u64().ok_or("no normals")?;
            let positions: Vec<Vec3> =
                vec3s(&accessor(&doc, bin, at)?)?.into_iter().map(|p| tf.transform_point(p)).collect();
            let normals: Vec<Vec3> = vec3s(&accessor(&doc, bin, nor)?)?
                .into_iter()
                .map(|n| (tf.rotation * n).normalize_or(Vec3::Y))
                .collect();
            let indices = match prim["indices"].as_u64() {
                Some(i) => indices(&accessor(&doc, bin, i)?)?,
                None => (0..positions.len() as u32).collect(),
            };
            if normals.len() != positions.len() || indices.iter().any(|&i| i as usize >= positions.len()) {
                return Err(format!("{piece:?}: its faces do not fit its vertices"));
            }
            faces.push(Faces { paint, positions, normals, indices });
        }
        let len = node["extras"]["len"].as_f64().map(|l| l as f32);
        out.insert(piece, Modelled { faces, len });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::machines::MachinesFile;

    /// The built file's pieces (nothing in a checkout without Git LFS, where the tests have nothing to check).
    fn pieces() -> Option<HashMap<Piece, Modelled>> {
        if !FILE.starts_with(b"glTF") {
            return None;
        }
        Some(parse(FILE).expect("machines.glb reads"))
    }

    #[test]
    fn the_file_holds_every_piece_in_the_machines_palette() {
        let Some(p) = pieces() else { return };
        for piece in Piece::ALL {
            let m = p.get(&piece).unwrap_or_else(|| panic!("{piece:?} is in the file"));
            assert!(m.triangles() > 100, "{piece:?} is modelled ({} triangles)", m.triangles());
            assert!(m.triangles() < 16_000, "{piece:?} is within its budget ({} triangles)", m.triangles());
            assert_eq!(m.len.is_some(), limb_len(piece, &MachinesFile::embedded().kind(piece.kind()).anim).is_some());
        }
        // one sensor light per machine, on the piece that carries it
        for piece in [Piece::HoundHead, Piece::SkitterBody] {
            assert!(p[&piece].faces.iter().any(|f| f.paint == model::SENSOR), "{piece:?} carries the sensor");
        }
    }

    #[test]
    fn every_modelled_piece_stays_inside_its_footprint() {
        let Some(p) = pieces() else { return };
        let f = MachinesFile::embedded();
        for piece in Piece::ALL {
            let spec = f.kind(piece.kind());
            let (lo, hi) = p[&piece].bounds().expect("faces");
            let (fl, fh) = piece.footprint(spec);
            let (fl, fh) = (fl - Vec3::splat(1e-3), fh + Vec3::splat(1e-3));
            assert!(
                lo.cmpge(fl).all() && hi.cmple(fh).all(),
                "{piece:?} spans {lo:.3}..{hi:.3}, outside its footprint {fl:.3}..{fh:.3}"
            );
        }
    }

    #[test]
    fn a_limb_is_built_to_the_data_and_stretches_with_it() {
        let Some(mut p) = pieces() else { return };
        let f = MachinesFile::embedded();
        for piece in [Piece::HoundThigh, Piece::HoundShin, Piece::SkitterThigh, Piece::SkitterShin] {
            let want = limb_len(piece, &f.kind(piece.kind()).anim).unwrap();
            let m = p.remove(&piece).unwrap();
            assert!((m.len.unwrap() - want).abs() < 1e-3, "{piece:?} is built for {want} m");
            let low = m.bounds().unwrap().0.y;
            let meshes = m.into_meshes(Some(want * 2.0));
            let stretched = meshes
                .iter()
                .filter_map(|(_, mesh)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
                .flatten()
                .map(|p| p[1])
                .fold(f32::MAX, f32::min);
            assert!((stretched - low * 2.0).abs() < 1e-4, "{piece:?} stretches along its length");
        }
    }

    #[test]
    fn a_file_that_is_no_glb_gives_nothing() {
        assert!(parse(b"version https://git-lfs.github.com/spec/v1\n").is_err());
        assert!(parse(b"glTF").is_err());
    }
}
