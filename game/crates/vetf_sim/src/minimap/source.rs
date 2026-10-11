//! What each kind of map is drawn from, and [`generate`], which draws it and writes its bounds: the generator
//! (`examples/make_minimaps.rs`) for the cached images, and the game for a map that has none yet ([`fallback`]).

use super::raster::{self, Ground, Path, Picture, Scene, Style, Terrain};
use super::{BOUNDS_SCHEMA, MinimapBounds, Poi};
use crate::level::Level;
use crate::maps::extraction::ExtractionMap;
use crate::movement::collision::{BrushKind, Look};
use glam::Vec2;

/// A drawn minimap: its bounds file and its picture.
#[derive(Debug, Clone)]
pub struct Generated {
    pub bounds: MinimapBounds,
    pub picture: Picture,
}

/// The footprint (Bevy x, z min and max) of everything a level draws: every brush but player clips and invisible
/// ones, and its terrain.
pub fn visible_rect(level: &Level) -> Option<(Vec2, Vec2)> {
    let mut rect: Option<(Vec2, Vec2)> = None;
    let mut grow = |a: Vec2, b: Vec2| {
        rect = Some(match rect {
            Some((lo, hi)) => (lo.min(a), hi.max(b)),
            None => (a, b),
        });
    };
    for b in level.world.brushes.iter().filter(|b| b.kind != BrushKind::PlayerClip && b.look != Look::Invisible) {
        grow(Vec2::new(b.min.x, b.min.z), Vec2::new(b.max.x, b.max.z));
    }
    if let Some(t) = &level.world.terrain {
        let (lo, hi) = t.0.bounds();
        grow(Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z));
    }
    rect.filter(|(lo, hi)| hi.x > lo.x && hi.y > lo.y)
}

/// A design-frame rectangle `[x0, y0, x1, y1]` (x east, y north) as a Bevy playable area `[x0, z0, x1, z1]`, after
/// taking `origin` (design x, y) off.
pub fn design_rect(r: [f64; 4], origin: [f64; 2]) -> [f32; 4] {
    let (x0, x1) = ((r[0] - origin[0]) as f32, (r[2] - origin[0]) as f32);
    let (z0, z1) = (-(r[3] - origin[1]) as f32, -(r[1] - origin[1]) as f32);
    [x0.min(x1), z0.min(z1), x0.max(x1), z0.max(z1)]
}

/// A design point (x east, y north) in Bevy (x, z), after taking `origin` off.
pub fn design_point(x: f64, y: f64, origin: [f64; 2]) -> [f32; 2] {
    [(x - origin[0]) as f32, -(y - origin[1]) as f32]
}

/// `playable` grown by `margin` metres on every side, as an image rectangle (min, max).
pub fn around(playable: [f32; 4], margin: f32) -> (Vec2, Vec2) {
    (Vec2::new(playable[0], playable[1]) - margin, Vec2::new(playable[2], playable[3]) + margin)
}

/// Draws `scene` over `min..max` at `px_per_m` (less if a side would pass `max_px`), with the bounds file that goes
/// with it. The rectangle's far edges move to whole pixels, so the pixels stay square.
pub fn generate(
    map_id: &str,
    scene: &Scene,
    style: &Style,
    (min, max): (Vec2, Vec2),
    px_per_m: f32,
    max_px: u32,
    generator: &str,
) -> Generated {
    let ext = max - min;
    let ppm = px_per_m.min(max_px.max(1) as f32 / ext.x.max(ext.y).max(1e-3)).max(1e-3);
    let size = raster::image_size(min, max, ppm);
    let max = min + Vec2::new(size[0] as f32, size[1] as f32) / ppm;
    let picture = raster::render(scene, style, min, max, size);
    let (_, stem) = super::files_for(map_id);
    let bounds = MinimapBounds {
        schema: BOUNDS_SCHEMA,
        map_id: map_id.to_ascii_lowercase(),
        image: format!("{stem}.png"),
        size,
        min: min.to_array(),
        max: max.to_array(),
        playable: scene.playable,
        pois: scene.pois.clone(),
        generator: generator.into(),
    };
    Generated { bounds, picture }
}

/// The scene of a level made of brushes only (Showhome, the range, Showhome v3, any new map): its playable area is
/// `playable`, or everything it draws.
pub fn level_scene<'a>(level: &'a Level, playable: Option<[f32; 4]>, pois: Vec<Poi>) -> Scene<'a> {
    let playable = playable
        .or_else(|| visible_rect(level).map(|(a, b)| [a.x, a.y, b.x, b.y]))
        .unwrap_or([-50.0, -50.0, 50.0, 50.0]);
    Scene { brushes: &level.world.brushes, terrain: None, canopies: vec![], paths: vec![], playable, pois }
}

/// The extraction map's scene: its terrain (heights and land cover), every brush (the POIs' greyboxes, Showhome
/// v3 in its slot, the tree trunks and canopies), every plant's canopy, and `paths` (its tracks) and `pois`.
pub fn extraction_scene<'a>(map: &'a ExtractionMap, paths: Vec<Path>, pois: Vec<Poi>) -> Scene<'a> {
    let h = &map.terrain_header;
    let classes: Vec<Ground> =
        (0u8..32).map(|id| h.class(id).map_or(Ground::Grass, |c| Ground::of_cover(&c.name, &c.family))).collect();
    let (nx, ny) = (h.nx - 1, h.ny - 1);
    let (origin, cell) = (h.origin, h.cell_m);
    let cover = map.cover.clone();
    let cover_at = move |p: Vec2| -> Option<Ground> {
        // Bevy (x, z) to design (x, y = -z), then the quad under it
        let (i, j) = (((p.x - origin[0]) / cell).floor(), ((-p.y - origin[1]) / cell).floor());
        if i < 0.0 || j < 0.0 || i as usize >= nx || j as usize >= ny {
            return None;
        }
        Some(classes[(cover[j as usize * nx + i as usize] & 0x1F) as usize])
    };
    let canopies = map
        .plants
        .iter()
        .filter_map(|p| {
            let v = map.species.variants.get(p.variant as usize)?;
            let r = v.collision.canopy_r * p.scale;
            (r > 0.3).then_some((Vec2::new(p.pos[0], -p.pos[1]), r))
        })
        .collect();
    let b = map.manifest.play_bounds_design;
    Scene {
        brushes: &map.level.world.brushes,
        terrain: Some(Terrain { height: &map.terrain, cover: Box::new(cover_at) }),
        canopies,
        paths,
        playable: design_rect([b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64], [0.0, 0.0]),
        pois,
    }
}

/// The picture for a level with no cached image, drawn when the match starts: everything it draws, a 10 m
/// border, at most `max_px` on a side. Plainer than the generator's (2x supersampling, no points of interest).
pub fn fallback(level: &Level, style: &Style, max_px: u32) -> Generated {
    let scene = level_scene(level, None, vec![]);
    let style = Style { supersample: style.supersample.min(2), ..style.clone() };
    generate(&level.name, &scene, &style, around(scene.playable, 10.0), 4.0, max_px, "fallback (drawn in game)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn design_rects_turn_into_bevy_areas() {
        // the v3 core's play bounds, origin (330, 620): x 0..80, north (y 670.35) is z -50.35
        let r = design_rect([330.0, 620.0, 410.0, 670.35], [330.0, 620.0]);
        assert_eq!(r[0], 0.0);
        assert_eq!(r[2], 80.0);
        assert!((r[1] + 50.35).abs() < 1e-3 && r[3] == 0.0, "{r:?}");
        assert_eq!(design_point(340.0, 630.0, [330.0, 620.0]), [10.0, -10.0]);
    }

    #[test]
    fn every_builtin_level_draws_a_fallback() {
        let style = super::super::MinimapData::embedded().style;
        for level in [crate::maps::showhome(), crate::maps::range()] {
            let g = fallback(&level, &style, 256);
            g.bounds.validate().unwrap_or_else(|e| panic!("{}: {e}", level.name));
            assert!(g.bounds.size[0] <= 256 && g.bounds.size[1] <= 256, "{:?}", g.bounds.size);
            assert_eq!(g.picture.rgba.len() as u32, g.bounds.size[0] * g.bounds.size[1] * 4);
            // not one flat colour
            let first = g.picture.pixel(0, 0);
            let (w, h) = (g.picture.width, g.picture.height);
            assert!(
                (0..h).step_by(7).any(|y| (0..w).step_by(7).any(|x| g.picture.pixel(x, y) != first)),
                "{}: blank",
                level.name
            );
        }
    }
}
