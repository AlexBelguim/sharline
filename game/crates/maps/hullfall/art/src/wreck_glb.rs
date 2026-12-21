//! The wreck's pieces as modelled in Blender (`blender/build_wreck.py` writes `assets/maps/hullfall/wreck.glb`):
//! the hybrid workflow's first asset. The mesh is made in Blender, where a torn end is a real cut through a thick
//! shell; where each piece lies stays code ([`ship::piece_frames`]), and so does all collision.
//!
//! The file is a glTF binary with one node per piece, each in its piece's own frame, and one material per paint
//! (a material's name is the paint's: "HullBlue" is [`Paint::HullBlue`]). Only positions and indices are read:
//! every triangle gets its own vertices and its own normal, as all the kit's art has, so the cel shading and the ink
//! treat it like the rest. glTF's frame (y up, -z forward) is the art mesh's own, so a position goes in as it is.
//!
//! `.glb` files are in Git LFS. A checkout without LFS has a pointer file there: [`load`] then returns `None` and
//! the map draws the code-built pieces ([`ship::pieces`]) instead.

use super::dress::bake;
use super::ship;
use crate::harbour::Paint;
use crate::harbour::mesh::{ArtMesh, Part};
use bevy::math::Vec3;
use serde_json::Value;
use std::path::PathBuf;

/// The file, under the game's asset folder.
pub const FILE: &str = "maps/hullfall/wreck.glb";

/// The paint a material is named for.
pub fn paint_named(name: &str) -> Option<Paint> {
    Some(match name {
        "CabWhite" => Paint::CabWhite,
        "HullBlue" => Paint::HullBlue,
        "HullSeam" => Paint::HullSeam,
        "HullSoot" => Paint::HullSoot,
        "HullScorch" => Paint::HullScorch,
        "HullRust" => Paint::HullRust,
        "Steel" => Paint::Steel,
        "SteelDark" => Paint::SteelDark,
        "Funnel" => Paint::Funnel,
        "Deck" => Paint::Deck,
        "Glass" => Paint::Glass,
        "Soot" => Paint::Soot,
        "CraneYellow" => Paint::CraneYellow,
        _ => return None,
    })
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A glTF binary's JSON and its binary chunk.
fn chunks(bytes: &[u8]) -> Result<(Value, &[u8]), String> {
    if bytes.get(..4) != Some(b"glTF") {
        return Err("not a glTF binary (a Git LFS pointer?)".into());
    }
    let (mut at, mut json, mut bin) = (12usize, None, None);
    while let (Some(len), Some(kind)) = (u32_at(bytes, at), u32_at(bytes, at + 4)) {
        let data = bytes.get(at + 8..at + 8 + len as usize).ok_or("a chunk runs past the file's end")?;
        match kind {
            0x4E4F_534A => json = Some(serde_json::from_slice::<Value>(data).map_err(|e| e.to_string())?),
            0x004E_4942 => bin = Some(data),
            _ => {}
        }
        at += 8 + len as usize;
    }
    Ok((json.ok_or("no JSON chunk")?, bin.ok_or("no binary chunk")?))
}

/// An accessor's elements, each `width` numbers read by `read` from `size` bytes.
fn accessor<T>(
    doc: &Value,
    bin: &[u8],
    index: u64,
    kinds: &[(u64, usize)],
    width: usize,
    read: impl Fn(u64, &[u8]) -> T,
) -> Result<Vec<T>, String> {
    let a = &doc["accessors"][index as usize];
    let view = &doc["bufferViews"][a["bufferView"].as_u64().ok_or("an accessor with no buffer view")? as usize];
    let kind = a["componentType"].as_u64().unwrap_or(0);
    let size = kinds.iter().find(|k| k.0 == kind).ok_or(format!("component type {kind} is not read"))?.1;
    let count = a["count"].as_u64().unwrap_or(0) as usize;
    let start = (view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let stride = view["byteStride"].as_u64().map_or(size * width, |s| s as usize);
    let mut out = Vec::with_capacity(count * width);
    for i in 0..count {
        for k in 0..width {
            let at = start + i * stride + k * size;
            out.push(read(kind, bin.get(at..at + size).ok_or("an accessor runs past the buffer's end")?));
        }
    }
    Ok(out)
}

/// The pieces in a wreck file: each node's name and its mesh, in the piece's own frame.
pub fn parse(bytes: &[u8]) -> Result<Vec<(String, ArtMesh)>, String> {
    let (doc, bin) = chunks(bytes)?;
    let mut out = Vec::new();
    for node in doc["nodes"].as_array().ok_or("no nodes")? {
        let Some(mesh) = node["mesh"].as_u64() else { continue };
        let name = node["name"].as_str().unwrap_or("").to_string();
        if ["translation", "rotation", "scale", "matrix"].iter().any(|k| !node[*k].is_null()) {
            return Err(format!("{name}: the node is moved; pieces are exported in their own frames, unmoved"));
        }
        let mut art = ArtMesh::default();
        for prim in doc["meshes"][mesh as usize]["primitives"].as_array().ok_or("a mesh with no primitives")? {
            if prim["mode"].as_u64().unwrap_or(4) != 4 {
                return Err(format!("{name}: only triangles are read"));
            }
            let material =
                prim["material"].as_u64().map(|m| doc["materials"][m as usize]["name"].as_str().unwrap_or(""));
            let paint = material
                .and_then(paint_named)
                .ok_or(format!("{name}: the material {material:?} is not one of the kit's paints"))?;
            let pos = prim["attributes"]["POSITION"].as_u64().ok_or(format!("{name}: no positions"))?;
            let pos = accessor(&doc, bin, pos, &[(5126, 4)], 3, |_, b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))?;
            let at = |i: u32| -> Result<Vec3, String> {
                let p =
                    pos.get(i as usize * 3..i as usize * 3 + 3).ok_or(format!("{name}: an index past the vertices"))?;
                Ok(Vec3::new(p[0], p[1], p[2]))
            };
            let idx: Vec<u32> = match prim["indices"].as_u64() {
                Some(i) => accessor(&doc, bin, i, &[(5121, 1), (5123, 2), (5125, 4)], 1, |kind, b| match kind {
                    5121 => b[0] as u32,
                    5123 => u16::from_le_bytes([b[0], b[1]]) as u32,
                    _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                })?,
                None => (0..pos.len() as u32 / 3).collect(),
            };
            let part: &mut Part = art.parts.entry(paint).or_default();
            for t in idx.chunks_exact(3) {
                let (a, b, c) = (at(t[0])?, at(t[1])?, at(t[2])?);
                let n = (b - a).cross(c - a);
                if n.length_squared() < 1e-12 {
                    continue;
                }
                let n = n.normalize().to_array();
                let base = part.positions.len() as u32;
                part.positions.extend([a.to_array(), b.to_array(), c.to_array()]);
                part.normals.extend([n, n, n]);
                part.indices.extend([base, base + 1, base + 2]);
            }
        }
        out.push((name, art));
    }
    Ok(out)
}

/// Where the file is: under the running game's asset folder, or (the tests, the tools) the source tree's.
pub fn path() -> PathBuf {
    let root = crate::config::assets_root().join(FILE);
    if root.is_file() { root } else { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets").join(FILE) }
}

/// The file's pieces, or why they could not be read.
pub fn read() -> Result<Vec<(String, ArtMesh)>, String> {
    parse(&std::fs::read(path()).map_err(|e| format!("{}: {e}", path().display()))?)
}

/// The pieces laid where they lie ([`ship::piece_frames`]), each in the design frame under its name.
pub fn place(pieces: Vec<(String, ArtMesh)>) -> Result<Vec<(String, ArtMesh)>, String> {
    let frames = ship::piece_frames();
    let mut out = Vec::new();
    for (name, mesh) in pieces {
        let (_, frame) =
            frames.iter().find(|(n, _)| *n == name).ok_or(format!("no place is known for the piece {name:?}"))?;
        let mut baked = ArtMesh::default();
        bake(&mut baked, mesh, frame);
        out.push((name, baked));
    }
    Ok(out)
}

/// The shaped hull's pieces as they lie, by name: the Blender-made ones, or (with the reason on the log) the
/// code-built ones where the file is not there to read. The code-built ones have the hull's shape but not the
/// openings its collision has (`skin.rs`): a stand-in for a checkout without the LFS file, not for a raid.
pub fn load() -> Vec<(String, ArtMesh)> {
    match read().and_then(place) {
        Ok(m) => m,
        Err(e) => {
            bevy::log::warn!("HULLFALL: the wreck's Blender mesh was not read ({e}); drawing the code-built pieces");
            ship::pieces_named().into_iter().map(|(n, m)| (n.to_string(), m)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-triangle glTF binary, built here so the reader is tested without the LFS file.
    fn tiny(material: &str, moved: bool) -> Vec<u8> {
        let mut bin: Vec<u8> = [[0.0f32, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, -2.0]]
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        bin.extend([0u16, 1, 2].iter().flat_map(|v| v.to_le_bytes()));
        bin.extend([0u8, 0]);
        let node =
            if moved { r#"{"name":"tail","mesh":0,"translation":[1,0,0]}"# } else { r#"{"name":"tail","mesh":0}"# };
        let mut json = format!(
            r#"{{"asset":{{"version":"2.0"}},"nodes":[{node}],"materials":[{{"name":"{material}"}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1,"material":0}}]}}],
            "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},
                         {{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}}],
            "bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":6}}],
            "buffers":[{{"byteLength":44}}]}}"#
        )
        .into_bytes();
        while json.len() % 4 != 0 {
            json.push(b' ');
        }
        let mut out = b"glTF".to_vec();
        out.extend(2u32.to_le_bytes());
        out.extend((12 + 8 + json.len() as u32 + 8 + bin.len() as u32).to_le_bytes());
        out.extend((json.len() as u32).to_le_bytes());
        out.extend(0x4E4F_534Au32.to_le_bytes());
        out.extend(json);
        out.extend((bin.len() as u32).to_le_bytes());
        out.extend(0x004E_4942u32.to_le_bytes());
        out.extend(bin);
        out
    }

    #[test]
    fn a_glb_is_read_as_flat_faces_in_its_paint() {
        let pieces = parse(&tiny("HullBlue", false)).unwrap();
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].0, "tail");
        let part = &pieces[0].1.parts[&Paint::HullBlue];
        assert_eq!(part.positions, vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, -2.0]]);
        // counter-clockwise seen from above: the face looks up (glTF's y, the art mesh's own up)
        assert_eq!(part.normals, vec![[0.0, 1.0, 0.0]; 3]);
        assert_eq!(part.indices, vec![0, 1, 2]);
    }

    #[test]
    fn what_cannot_be_drawn_is_refused() {
        assert!(parse(&tiny("Chrome", false)).unwrap_err().contains("not one of the kit's paints"));
        assert!(parse(&tiny("HullBlue", true)).unwrap_err().contains("moved"));
        assert!(parse(b"version https://git-lfs.github.com/spec/v1\n").unwrap_err().contains("LFS"));
    }

    /// The Blender file (where the checkout has it: LFS) has every piece the map places and nothing else, each
    /// inside the room its place allows, and the whole of it within the budget.
    #[test]
    fn the_wreck_file_has_the_pieces_the_map_places() {
        let Ok(pieces) = read() else {
            eprintln!("wreck.glb is not here to read (no LFS?): skipped");
            return;
        };
        let frames = ship::piece_frames();
        let mut names: Vec<&str> = pieces.iter().map(|p| p.0.as_str()).collect();
        let mut want: Vec<&str> = frames.iter().map(|f| f.0).collect();
        names.sort();
        want.sort();
        assert_eq!(names, want);
        let mut total = 0;
        for (name, mesh) in &pieces {
            total += mesh.triangles();
            // art-frame (x, z up as y, -y as z): the piece's own length runs along x
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for p in mesh.parts.values().flat_map(|p| p.positions.iter()) {
                lo = lo.min(Vec3::from_array(*p));
                hi = hi.max(Vec3::from_array(*p));
            }
            let size = hi - lo;
            assert!(size.max_element() < 140.0, "{name} is {size:?}: a cutter left in it?");
            assert!(mesh.triangles() > 200, "{name} has {} triangles", mesh.triangles());
        }
        assert!(total < 200_000, "the wreck's mesh has {total} triangles");
        // the big pieces are the ship's: as long as their parts of it (SHIP.md 5), give or take the torn ends
        let len = |n: &str| {
            let m = &pieces.iter().find(|p| p.0 == n).unwrap().1;
            let xs: Vec<f32> = m.parts.values().flat_map(|p| p.positions.iter().map(|v| v[0])).collect();
            xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min)
        };
        for (n, l) in [("tail", 106.0), ("hold_aft", 103.0), ("hold_fore", 97.0), ("bow", 116.0)] {
            assert!((len(n) - l).abs() < 20.0, "{n} is {} m long, its part of the ship {l}", len(n));
        }
        assert!(place(pieces).is_ok());
    }

    /// Writes the placed Blender pieces as OBJ, with the ground under them, for a look render
    /// (`WRECK_PREVIEW=<folder>`).
    #[test]
    #[ignore = "WRECK_PREVIEW=<folder> cargo test -p vetf_map_hullfall_art export_wreck_preview -- --ignored"]
    fn export_wreck_preview() {
        let dir = PathBuf::from(std::env::var("WRECK_PREVIEW").expect("WRECK_PREVIEW=<folder>"));
        let mut all = ArtMesh::default();
        for (_, m) in place(read().unwrap()).unwrap() {
            crate::merge(&mut all, m);
        }
        crate::preview::write_obj(&dir, "wreck_pieces", &all);
        crate::preview::write_obj(&dir, "wreck_code_pieces", &ship::pieces());
        // where each piece lies (its frame's origin and its long axis, design frame), for the render's cameras
        let frames: String = ship::piece_frames()
            .iter()
            .map(|(n, f)| format!("{n} {} {} {} {} {} {}\n", f.o.x, f.o.y, f.o.z, f.u.x, f.u.y, f.u.z))
            .collect();
        std::fs::write(dir.join("wreck_frames.txt"), frames).unwrap();
        let art = crate::build_art();
        let mut ground = ArtMesh::default();
        for c in art.ground {
            crate::harbour::kit::merge(&mut ground, c.mesh);
        }
        crate::harbour::kit::merge(&mut ground, art.water);
        crate::preview::write_obj(&dir, "ground", &ground);
        let mut site = ArtMesh::default();
        for ((i, _), m) in art.site {
            if i < crate::HULL_GROUP {
                crate::harbour::kit::merge(&mut site, m);
            }
        }
        crate::preview::write_obj(&dir, "site", &site);
    }
}
