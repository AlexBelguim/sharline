//! Test-only: writes art as Wavefront OBJ (one material per paint) so a shape can be looked at in Blender before the
//! capture server has it (`design/maps/colony_wreck/src/render_obj.py`). Bevy's frame (y up), as OBJ expects.

use crate::harbour::mesh::ArtMesh;
use std::fmt::Write;
use std::path::Path;

/// Writes `mesh` as `<dir>/<name>.obj` with `<name>.mtl`.
pub fn write_obj(dir: &Path, name: &str, mesh: &ArtMesh) {
    std::fs::create_dir_all(dir).unwrap();
    let (mut obj, mut mtl) = (format!("mtllib {name}.mtl\n"), String::new());
    let mut base = 1usize;
    for (k, (paint, p)) in mesh.parts.iter().enumerate() {
        let [r, g, b] = paint.srgb().map(|c| (c as f32 / 255.0).powf(2.2));
        let m = format!(
            "m{k}_{}",
            format!("{paint:?}").chars().filter(|c| c.is_ascii_alphanumeric()).take(24).collect::<String>()
        );
        writeln!(
            mtl,
            "newmtl {m}\nKd {r:.4} {g:.4} {b:.4}\nKe {0} {0} {0}",
            if paint.emissive().red > 0.0 { 1 } else { 0 }
        )
        .unwrap();
        writeln!(obj, "o {m}\nusemtl {m}").unwrap();
        for v in &p.positions {
            writeln!(obj, "v {:.4} {:.4} {:.4}", v[0], v[1], v[2]).unwrap();
        }
        for n in &p.normals {
            writeln!(obj, "vn {:.4} {:.4} {:.4}", n[0], n[1], n[2]).unwrap();
        }
        for t in p.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize + base);
            writeln!(obj, "f {a}//{a} {b}//{b} {c}//{c}").unwrap();
        }
        base += p.positions.len();
    }
    std::fs::write(dir.join(format!("{name}.obj")), obj).unwrap();
    std::fs::write(dir.join(format!("{name}.mtl")), mtl).unwrap();
}

/// Writes raw triangles (positions and normals in Bevy's frame) as `<dir>/<name>.obj`, one grey material.
pub fn write_raw_obj(dir: &Path, name: &str, parts: &[(&str, [f32; 3], &[[f32; 3]], &[[f32; 3]], &[u32])]) {
    std::fs::create_dir_all(dir).unwrap();
    let (mut obj, mut mtl) = (format!("mtllib {name}.mtl\n"), String::new());
    let mut base = 1usize;
    for (m, rgb, pos, nor, idx) in parts {
        writeln!(mtl, "newmtl {m}\nKd {:.4} {:.4} {:.4}", rgb[0], rgb[1], rgb[2]).unwrap();
        writeln!(obj, "o {m}\nusemtl {m}").unwrap();
        for v in *pos {
            writeln!(obj, "v {:.4} {:.4} {:.4}", v[0], v[1], v[2]).unwrap();
        }
        for n in *nor {
            writeln!(obj, "vn {:.4} {:.4} {:.4}", n[0], n[1], n[2]).unwrap();
        }
        for t in idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize + base);
            writeln!(obj, "f {a}//{a} {b}//{b} {c}//{c}").unwrap();
        }
        base += pos.len();
    }
    std::fs::write(dir.join(format!("{name}.obj")), obj).unwrap();
    std::fs::write(dir.join(format!("{name}.mtl")), mtl).unwrap();
}
