//! A glass divider split into window-sized panes in a steel frame (DESIGN_DELTAS 106, breakable glass): the Range's
//! and the Fjord Range's aim-drill halls. Sizes: `assets/data/range_glass.ron`.

use super::{Builder, Rect};
use crate::movement::collision::Look;
use serde::Deserialize;
use std::collections::HashMap;

/// How one map's glass dividers are split.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct GlassWall {
    /// The widest a pane may be (m).
    pub pane_m: f32,
    /// A post's width along the divider (m).
    pub post_m: f32,
    /// Rows of panes, one above the other.
    pub rows: u32,
    /// The bar between two rows (m).
    pub transom_m: f32,
}

impl Default for GlassWall {
    /// One pane, no frame: the divider as it was.
    fn default() -> Self {
        GlassWall { pane_m: f32::INFINITY, post_m: 0.0, rows: 1, transom_m: 0.0 }
    }
}

/// `range_glass.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct GlassWalls {
    pub maps: HashMap<String, GlassWall>,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/range_glass.ron");

impl GlassWalls {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/range_glass.ron is valid")
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let f: GlassWalls = ron::from_str(text).map_err(|e| format!("range_glass.ron: {e}"))?;
        for (map, w) in &f.maps {
            if !(w.pane_m > 0.2) || !(0.0..1.0).contains(&w.post_m) || w.rows == 0 || !(0.0..1.0).contains(&w.transom_m)
            {
                return Err(format!(
                    "range_glass.ron: {map}: a pane wider than 0.2 m, posts and bars under 1 m, a row"
                ));
            }
        }
        Ok(f)
    }

    /// Map `map`'s split (a map not listed: one pane per divider).
    pub fn for_map(&self, map: &str) -> GlassWall {
        self.maps.get(map).copied().unwrap_or_default()
    }
}

impl GlassWall {
    /// The spans along a divider `len` long: the panes `(a, b)` and the posts between them, from 0.
    pub fn spans(&self, len: f32) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
        let post = self.post_m.max(0.0);
        let n = (((len + post) / (self.pane_m + post)).ceil().max(1.0)) as usize;
        let n = n.min(1000);
        let w = (len - post * (n - 1) as f32) / n as f32;
        let panes = (0..n).map(|i| i as f32 * (w + post)).map(|a| (a, a + w)).collect();
        let posts = (1..n).map(|i| i as f32 * (w + post) - post).map(|a| (a, a + post)).collect();
        (panes, posts)
    }

    /// The same up a divider `h` tall: the rows `(z0, z1)` and the bars between them, from 0.
    pub fn rows(&self, h: f32) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
        let n = self.rows.max(1) as usize;
        let bar = if n > 1 { self.transom_m.max(0.0) } else { 0.0 };
        let r = (h - bar * (n - 1) as f32) / n as f32;
        let rows = (0..n).map(|i| i as f32 * (r + bar)).map(|a| (a, a + r)).collect();
        let bars = (1..n).map(|i| i as f32 * (r + bar) - bar).map(|a| (a, a + bar)).collect();
        (rows, bars)
    }
}

/// A glass divider over `r` (its long side its length) from `z0` to `z1`, split into panes (each its own glass solid,
/// in order along the divider, row by row) with steel posts and bars between them. The panes come first, so a pane's
/// brush index stays put whatever the frame.
pub fn glass_wall(b: &mut Builder, r: Rect, z0: f32, z1: f32, spec: &GlassWall) {
    let along_y = r.y1 - r.y0 >= r.x1 - r.x0;
    let (start, len) = if along_y { (r.y0, r.y1 - r.y0) } else { (r.x0, r.x1 - r.x0) };
    let piece = |a: f32, c: f32| {
        if along_y { Rect::new(r.x0, start + a, r.x1, start + c) } else { Rect::new(start + a, r.y0, start + c, r.y1) }
    };
    let (panes, posts) = spec.spans(len);
    let (rows, bars) = spec.rows(z1 - z0);
    for &(a, c) in &panes {
        for &(lo, hi) in &rows {
            b.solid(piece(a, c), z0 + lo, z0 + hi, Look::Glass);
        }
    }
    for &(a, c) in &posts {
        b.solid(piece(a, c), z0, z1, Look::Metal);
    }
    for &(lo, hi) in &bars {
        for &(a, c) in &panes {
            b.solid(piece(a, c), z0 + lo, z0 + hi, Look::Metal);
        }
    }
}
