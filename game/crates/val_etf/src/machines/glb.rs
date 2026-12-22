//! The machines' parts as modelled in Blender (`assets/machines/build_machine.py`, DIRECTION_LOG 85): one file per machine,
//! `hound.glb` and `skitter.glb`, one node per [`Piece`], named as the piece, its pivot at the origin. A limb carries the
//! length it was built for in its extras (`len`), so a change of `machines.ron` stretches it to fit.
//!
//! A piece's `shell` lies on the machine's one atlas, whose maps are beside the file (`<machine>_base.jpg`, `_orm`,
//! `_normal`); its `sensor` faces are apart. Each piece has a lighter shell and a larger light for the distance
//! (`<Piece>_far`), and the legs are the left ones: [`Modelled::mirrored`] makes the right.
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

/// The files, as built.
const FILES: [&[u8]; 2] = [
    include_bytes!("../../../../assets/models/machines/hound.glb"),
    include_bytes!("../../../../assets/models/machines/skitter.glb"),
];

/// What a piece's faces are drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skin {
    /// A flat colour of the machines' palette (or the sensor's light).
    Paint(Paint),
    /// The machine's painted atlas, near and from a distance.
    Shell,
    FarShell,
    /// The sensor's light from a distance: grown, so its colour still reads.
    FarLight,
}

impl Skin {
    /// Whether it only shows from a distance.
    pub fn far(self) -> bool {
        matches!(self, Skin::FarShell | Skin::FarLight)
    }
}

/// One material's faces of a piece.
#[derive(Clone)]
pub struct Faces {
    pub skin: Skin,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    /// A shell's place on its atlas and its tangents (nothing for a flat colour).
    pub uvs: Vec<[f32; 2]>,
    pub tangents: Vec<Vec4>,
    pub indices: Vec<u32>,
}

/// A piece as modelled: its faces per material (Bevy frame, about its pivot) and the length a limb was built for.
#[derive(Clone)]
pub struct Modelled {
    pub faces: Vec<Faces>,
    pub len: Option<f32>,
}

impl Modelled {
    #[cfg(test)]
    pub fn triangles(&self) -> usize {
        self.faces.iter().filter(|f| !f.skin.far()).map(|f| f.indices.len() / 3).sum()
    }

    /// The piece's box (Bevy frame).
    #[cfg(test)]
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.faces.iter().flat_map(|f| f.positions.iter().copied());
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }

    /// The same piece for the machine's other side (mirrored across x).
    pub fn mirrored(&self) -> Modelled {
        let flip = |v: &Vec3| Vec3::new(-v.x, v.y, v.z);
        let faces = self.faces.iter().map(|f| Faces {
            skin: f.skin,
            positions: f.positions.iter().map(flip).collect(),
            normals: f.normals.iter().map(flip).collect(),
            uvs: f.uvs.clone(),
            // the mirror turns the bitangent round too
            tangents: f.tangents.iter().map(|t| Vec4::new(-t.x, t.y, t.z, -t.w)).collect(),
            indices: f.indices.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect(),
        });
        Modelled { faces: faces.collect(), len: self.len }
    }

    /// The piece's meshes, a limb stretched along its length to `want` metres.
    pub fn into_meshes(self, want: Option<f32>) -> Vec<(Skin, Mesh)> {
        let stretch = match (self.len, want) {
            (Some(built), Some(want)) if built > 1e-4 => want / built,
            _ => 1.0,
        };
        self.faces
            .into_iter()
            .map(|f| {
                let positions: Vec<[f32; 3]> = f.positions.iter().map(|p| [p.x, p.y * stretch, p.z]).collect();
                let normals: Vec<[f32; 3]> = f.normals.iter().map(|n| n.to_array()).collect();
                // a flat colour's faces are all flat (the cel shader's mark for a flat vertex: u = 1)
                let uvs = if f.uvs.is_empty() { vec![[1.0f32, 0.0]; positions.len()] } else { f.uvs };
                let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                    .with_inserted_indices(Indices::U32(f.indices));
                if !f.tangents.is_empty() {
                    let tangents: Vec<[f32; 4]> = f.tangents.iter().map(|t| t.to_array()).collect();
                    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
                }
                (f.skin, mesh)
            })
            .collect()
    }
}

/// The length a limb piece is drawn at.
pub fn limb_len(piece: Piece, anim: &AnimSpec) -> Option<f32> {
    match piece {
        Piece::HoundThigh | Piece::HoundHaunch | Piece::SkitterThigh => Some(anim.thigh_m),
        Piece::HoundShin | Piece::HoundHock | Piece::SkitterShin => Some(anim.shin_m),
        _ => None,
    }
}

fn piece_named(name: &str) -> Option<Piece> {
    Piece::ALL.into_iter().find(|p| format!("{p:?}") == name)
}

fn skin_named(name: &str) -> Option<Skin> {
    // Blender numbers a second material of a name ("shell.001")
    match name.split('.').next().unwrap_or(name) {
        "sensor" => Some(Skin::Paint(model::SENSOR)),
        "shell" => Some(Skin::Shell),
        _ => None,
    }
}

/// Every piece of the built files, or nothing when a file is no GLB or a piece is missing.
pub fn load() -> Option<HashMap<Piece, Modelled>> {
    let all: Result<Vec<_>, String> = FILES.iter().map(|f| parse(f)).collect();
    match all.map(|files| files.into_iter().flatten().collect::<HashMap<_, _>>()) {
        Ok(p) if Piece::ALL.iter().all(|k| p.contains_key(k)) => Some(p),
        Ok(_) => {
            warn!("the machines' files lack a piece: the machines are drawn from their code-built parts");
            None
        }
        Err(e) => {
            if FILES.iter().all(|f| f.starts_with(b"glTF")) {
                warn!("the machines' files: {e}: the machines are drawn from their code-built parts");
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

/// An accessor's float vectors of `N` numbers.
fn vectors<const N: usize>(a: &Accessor) -> Result<Vec<[f32; N]>, String> {
    if a.component != 5126 || a.width != N {
        return Err(format!("expected vectors of {N} floats"));
    }
    Ok((0..a.count)
        .map(|i| {
            std::array::from_fn(|k| {
                let o = i * a.stride + k * 4;
                f32::from_le_bytes([a.data[o], a.data[o + 1], a.data[o + 2], a.data[o + 3]])
            })
        })
        .collect())
}

fn vec3s(a: &Accessor) -> Result<Vec<Vec3>, String> {
    Ok(vectors::<3>(a)?.into_iter().map(Vec3::from).collect())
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
    let mut out: HashMap<Piece, Modelled> = HashMap::new();
    for node in doc["nodes"].as_array().ok_or("no nodes")? {
        let Some(name) = node["name"].as_str() else { continue };
        let far = name.strip_suffix("_far");
        let Some(piece) = piece_named(far.unwrap_or(name)) else { continue };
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
            let skin = name.and_then(skin_named).ok_or_else(|| format!("{piece:?}: material {name:?}"))?;
            let skin = match skin {
                Skin::Shell if far.is_some() => Skin::FarShell,
                _ if far.is_some() => Skin::FarLight,
                s => s,
            };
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
            let (mut uvs, mut tangents) = (Vec::new(), Vec::new());
            if matches!(skin, Skin::Shell | Skin::FarShell) {
                let uv = prim["attributes"]["TEXCOORD_0"].as_u64().ok_or("a shell without its atlas")?;
                let tan = prim["attributes"]["TANGENT"].as_u64().ok_or("a shell without tangents")?;
                uvs = vectors::<2>(&accessor(&doc, bin, uv)?)?;
                tangents = vectors::<4>(&accessor(&doc, bin, tan)?)?
                    .into_iter()
                    .map(|t| (tf.rotation * Vec3::new(t[0], t[1], t[2])).normalize_or(Vec3::X).extend(t[3]))
                    .collect();
                if uvs.len() != positions.len() || tangents.len() != positions.len() {
                    return Err(format!("{piece:?}: its atlas does not fit its vertices"));
                }
            }
            faces.push(Faces { skin, positions, normals, uvs, tangents, indices });
        }
        let len = node["extras"]["len"].as_f64().map(|l| l as f32);
        // a piece and its distant shell are two nodes, in either order
        let m = out.entry(piece).or_insert(Modelled { faces: Vec::new(), len });
        m.faces.extend(faces);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::machines::{Kind, MachinesFile};

    /// The built files' pieces (nothing in a checkout without Git LFS, where the tests have nothing to check).
    fn pieces() -> Option<HashMap<Piece, Modelled>> {
        if !FILES.iter().all(|f| f.starts_with(b"glTF")) {
            return None;
        }
        Some(load().expect("the machines' files read"))
    }

    #[test]
    fn the_files_hold_every_piece_within_its_budget() {
        let Some(p) = pieces() else { return };
        for piece in Piece::ALL {
            let m = p.get(&piece).unwrap_or_else(|| panic!("{piece:?} is in the file"));
            assert!(m.triangles() > 100, "{piece:?} is modelled ({} triangles)", m.triangles());
            // SKITTERs come in swarms
            let most = if piece.kind() == Kind::Skitter { 10_000 } else { 16_000 };
            assert!(m.triangles() < most, "{piece:?} is within its budget ({} triangles)", m.triangles());
            assert_eq!(m.len.is_some(), limb_len(piece, &MachinesFile::embedded().kind(piece.kind()).anim).is_some());
        }
        // one sensor light per machine, on the piece that carries it
        for piece in [Piece::HoundHead, Piece::SkitterBody] {
            let lit = p[&piece].faces.iter().any(|f| f.skin == Skin::Paint(model::SENSOR));
            assert!(lit, "{piece:?} carries the sensor");
        }
        // the HOUND's shows from behind and from the side too
        assert!(p[&Piece::HoundBody].faces.iter().any(|f| f.skin == Skin::Paint(model::SENSOR)));
    }

    #[test]
    fn a_piece_has_a_lighter_shell_for_the_distance() {
        let Some(p) = pieces() else { return };
        for piece in Piece::ALL {
            let count = |skin: Skin| -> usize {
                p[&piece].faces.iter().filter(|f| f.skin == skin).map(|f| f.indices.len() / 3).sum()
            };
            let (near, far) = (count(Skin::Shell), count(Skin::FarShell));
            assert!(far > 50 && far * 3 < near, "{piece:?}: {near} triangles near, {far} far");
        }
    }

    #[test]
    fn a_mirrored_leg_still_faces_outward() {
        let Some(p) = pieces() else { return };
        // how well the faces' winding agrees with their normals, before and after
        let agree = |m: &Modelled| -> f32 {
            let (mut good, mut all) = (0.0, 0.0);
            for f in &m.faces {
                for t in f.indices.chunks_exact(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| f.positions[i as usize]);
                    let n = f.normals[t[0] as usize] + f.normals[t[1] as usize] + f.normals[t[2] as usize];
                    let area = (b - a).cross(c - a);
                    all += area.length();
                    good += if area.dot(n) > 0.0 { area.length() } else { 0.0 };
                }
            }
            good / all
        };
        let leg = &p[&Piece::HoundThigh];
        let right = leg.mirrored();
        assert!(agree(leg) > 0.98 && agree(&right) > 0.98, "{} {}", agree(leg), agree(&right));
        let ((lo, _), (_, hi)) = (leg.bounds().unwrap(), right.bounds().unwrap());
        assert!((lo.x + hi.x).abs() < 1e-5, "mirrored across x");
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
        for piece in [
            Piece::HoundThigh,
            Piece::HoundShin,
            Piece::HoundHaunch,
            Piece::HoundHock,
            Piece::SkitterThigh,
            Piece::SkitterShin,
        ] {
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
