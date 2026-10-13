//! The launcher's icon, drawn in code: the mark (a leaning shard cut through by a line, SHARD/LINE) in an ember
//! ramp on a graphite rounded square. The same geometry draws the mark in the window ([`MARK_UPPER`],
//! [`MARK_LOWER`]); here it is rasterised for the window icon and written as `SHARDLINE.ico` (PNG images inside) for
//! the Start Menu and Desktop shortcuts.

/// The shard's upper piece, corners in a unit square (x right, y down).
pub const MARK_UPPER: [[f32; 2]; 4] = [[0.36, 0.0], [0.98, 0.0], [0.80, 0.40], [0.20, 0.62]];
/// The lower piece, below the cut.
pub const MARK_LOWER: [[f32; 2]; 4] = [[0.14, 0.74], [0.74, 0.52], [0.62, 1.0], [0.02, 1.0]];

const EMBER_HI: [f32; 3] = [255.0, 135.0, 82.0];
const EMBER_LO: [f32; 3] = [219.0, 82.0, 24.0];
const PLATE: [f32; 3] = [22.0, 25.0, 30.0];
const PLATE_EDGE: [f32; 3] = [53.0, 60.0, 71.0];

fn inside(poly: &[[f32; 2]; 4], x: f32, y: f32) -> bool {
    // Convex, clockwise in screen space: inside when every edge has the point on the same side.
    let mut sign = 0.0f32;
    for i in 0..4 {
        let [ax, ay] = poly[i];
        let [bx, by] = poly[(i + 1) % 4];
        let c = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
        if c != 0.0 {
            if sign == 0.0 {
                sign = c.signum();
            } else if c.signum() != sign {
                return false;
            }
        }
    }
    true
}

fn inside_rounded(x: f32, y: f32, r: f32) -> bool {
    let cx = x.clamp(r, 1.0 - r);
    let cy = y.clamp(r, 1.0 - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

/// The icon at `size`×`size` as straight (not premultiplied) RGBA bytes.
pub fn rgba(size: u32) -> Vec<u8> {
    const SS: u32 = 4;
    let n = size as usize;
    let mut out = vec![0u8; n * n * 4];
    // The mark sits in the plate's middle 70 %.
    let (inset, scale) = (0.15f32, 0.70f32);
    for py in 0..size {
        for px in 0..size {
            let (mut plate, mut edge, mut mark) = (0u32, 0u32, 0u32);
            let mut mark_col = [0.0f32; 3];
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                    if !inside_rounded(x, y, 0.22) {
                        continue;
                    }
                    plate += 1;
                    if !inside_rounded((x - 0.04) / 0.92, (y - 0.04) / 0.92, 0.2) {
                        edge += 1;
                    }
                    let (mx, my) = ((x - inset) / scale, (y - inset) / scale);
                    if inside(&MARK_UPPER, mx, my) || inside(&MARK_LOWER, mx, my) {
                        mark += 1;
                        let t = my.clamp(0.0, 1.0);
                        for (c, (hi, lo)) in mark_col.iter_mut().zip(EMBER_HI.iter().zip(EMBER_LO)) {
                            *c += hi + (lo - hi) * t;
                        }
                    }
                }
            }
            if plate == 0 {
                continue;
            }
            let total = (SS * SS) as f32;
            let base: Vec<f32> = (0..3)
                .map(|i| {
                    let e = edge as f32 / plate as f32;
                    PLATE[i] * (1.0 - e) + PLATE_EDGE[i] * e
                })
                .collect();
            let m = mark as f32 / plate as f32;
            let i = (py as usize * n + px as usize) * 4;
            for c in 0..3 {
                let mark_c = if mark > 0 { mark_col[c] / mark as f32 } else { 0.0 };
                out[i + c] = (base[c] * (1.0 - m) + mark_c * m).round().clamp(0.0, 255.0) as u8;
            }
            out[i + 3] = (plate as f32 / total * 255.0).round() as u8;
        }
    }
    out
}

fn png(size: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut bytes, size, size);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().expect("png header into memory");
    w.write_image_data(&rgba(size)).expect("png data into memory");
    w.finish().expect("png end");
    bytes
}

/// The sizes inside `SHARDLINE.ico`.
pub const ICO_SIZES: [u32; 5] = [16, 24, 32, 48, 256];

/// An `.ico` file with PNG images (Windows Vista and later read those at every size).
pub fn ico() -> Vec<u8> {
    let images: Vec<(u32, Vec<u8>)> = ICO_SIZES.iter().map(|s| (*s, png(*s))).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, data) in &images {
        let dim = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in images {
        out.extend_from_slice(&data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_the_mark_on_a_plate() {
        let px = rgba(64);
        let at = |x: usize, y: usize| &px[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        assert_eq!(at(0, 0)[3], 0, "the corners are clear");
        assert_eq!(at(32, 3)[3], 255, "the plate is solid");
        let mid = at(36, 18);
        assert!(mid[0] > 200 && mid[1] < 160, "ember inside the shard: {mid:?}");
        let ico = ico();
        assert_eq!(&ico[..6], &[0, 0, 1, 0, ICO_SIZES.len() as u8, 0]);
        // The 256 px entry says 0 (meaning 256), and every image is a PNG where its entry points.
        for i in 0..ICO_SIZES.len() {
            let e = &ico[6 + 16 * i..6 + 16 * (i + 1)];
            let off = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
            assert_eq!(&ico[off..off + 4], b"\x89PNG");
        }
        assert_eq!(ico[6 + 16 * 4], 0);
    }
}
