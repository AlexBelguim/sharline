//! The viewer's inspection: what is under the cursor (left click), which sector file each item comes from, and its
//! screenshots (plain, or a before / after pair with a side-by-side comparison).
use super::Viewer;
use crate::capture::view;
use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::PrimaryWindow;
use std::path::{Path, PathBuf};
use vetf_sim::build_mode::{EditableItem, layer};

/// What a click found.
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    /// Where the ray met the collision (design frame).
    pub hit: Vec3,
    /// The brush hit (its index in the level's collision), its kind and its material.
    pub brush: Option<usize>,
    pub brush_kind: String,
    pub phys: String,
    /// The layer item there, if any: its id, its kind, its sector file, and its RON as placed.
    pub item: Option<ItemInfo>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemInfo {
    pub id: String,
    pub kind: String,
    pub sector: Option<String>,
    pub position: [f64; 3],
    pub yaw_deg: f64,
    pub size: Option<[f64; 3]>,
    pub detail: String,
}

impl Selection {
    /// One line of RON for the clipboard: the item's place, or the hit point.
    pub fn ron_line(&self) -> String {
        match &self.item {
            Some(i) => format!(
                "(id: \"{}\", position: [{:.2}, {:.2}, {:.2}], yaw_deg: {:.1}{}),",
                i.id,
                i.position[0],
                i.position[1],
                i.position[2],
                i.yaw_deg,
                i.size.map(|s| format!(", dimensions_m: [{:.2}, {:.2}, {:.2}]", s[0], s[1], s[2])).unwrap_or_default()
            ),
            None => format!("[{:.2}, {:.2}, {:.2}]", self.hit.x, self.hit.y, self.hit.z),
        }
    }

    /// The panel's lines.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!(
            "hit ({:.2}, {:.2}, {:.2})  brush {}  {}  {}",
            self.hit.x,
            self.hit.y,
            self.hit.z,
            self.brush.map_or("-".into(), |b| b.to_string()),
            self.brush_kind,
            self.phys
        )];
        if let Some(i) = &self.item {
            out.push(format!("{} {}  (sector {})", i.kind, i.id, i.sector.as_deref().unwrap_or("?")));
            out.push(format!(
                "  position ({:.2}, {:.2}, {:.2})  yaw {:.1}{}",
                i.position[0],
                i.position[1],
                i.position[2],
                i.yaw_deg,
                i.size.map(|s| format!("  size {:.2} x {:.2} x {:.2}", s[0], s[1], s[2])).unwrap_or_default()
            ));
            if !i.detail.is_empty() {
                out.push(format!("  {}", i.detail));
            }
        }
        out
    }
}

/// A ray against every brush that stops bullets or players (Bevy frame): the nearest hit's distance and brush.
pub fn pick_brush(
    world: &vetf_sim::movement::collision::CollisionWorld,
    o: Vec3,
    d: Vec3,
    max: f32,
) -> Option<(f32, usize)> {
    let mut best: Option<(f32, usize)> = None;
    for (i, b) in world.brushes.iter().enumerate() {
        // the box first
        let inv = d.recip();
        let t0 = (b.min - o) * inv;
        let t1 = (b.max - o) * inv;
        let tmin = t0.min(t1).max_element().max(0.0);
        let tmax = t0.max(t1).min_element().min(max);
        if tmin > tmax || best.is_some_and(|(bt, _)| tmin >= bt) {
            continue;
        }
        // then the convex planes (Kay-Kajiya)
        let (mut enter, mut exit) = (0.0f32, max);
        let mut inside = true;
        for p in &b.planes {
            let denom = p.normal.dot(d);
            let dist = p.dist - p.normal.dot(o);
            if denom.abs() < 1e-8 {
                if dist < 0.0 {
                    inside = false;
                    break;
                }
                continue;
            }
            let t = dist / denom;
            if denom < 0.0 {
                enter = enter.max(t);
            } else {
                exit = exit.min(t);
            }
            if enter > exit {
                inside = false;
                break;
            }
        }
        if inside && enter <= exit && enter > 1e-4 && best.is_none_or(|(bt, _)| enter < bt) {
            best = Some((enter, i));
        }
    }
    best
}

/// Left click: the brush and the layer item under the cursor.
pub fn click(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<ViewCamera>>,
    level: Option<Res<CurrentLevel>>,
    layer: Option<Res<crate::build_layer::MapLayer>>,
    time: Res<Time<Real>>,
    mut viewer: ResMut<Viewer>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (Ok(window), Some(level)) = (windows.single(), level) else { return };
    let Some(cursor) = window.cursor_position() else { return };
    let Some((cam, gt)) = cameras.iter().next() else { return };
    let Ok(ray) = cam.viewport_to_world(gt, cursor) else { return };
    let world = &level.0.world;
    let Some((t, b)) = pick_brush(world, ray.origin, *ray.direction, 2000.0) else {
        viewer.selection = None;
        return;
    };
    let hit = ray.origin + *ray.direction * t;
    let brush = &world.brushes[b];
    let hit_d = view::bevy_to_design(hit);
    let inward = view::bevy_to_design(hit + *ray.direction * 0.05);
    let item = layer.as_deref().and_then(|l| item_at(l, inward, b));
    let sel = Selection {
        hit: hit_d,
        brush: Some(b),
        brush_kind: format!("{:?}", brush.kind),
        phys: brush.phys.map(|p| format!("{p:?}")).unwrap_or_else(|| format!("look {:?}", brush.look)),
        item,
    };
    let now = time.elapsed_secs_f64();
    let line = sel.item.as_ref().map_or_else(|| format!("hit brush {b}"), |i| format!("selected {} {}", i.kind, i.id));
    viewer.selection = Some(sel);
    viewer.say(now, line);
}

/// The layer item at a point (design frame): a kit solid's piece first (exact, by the brush), else the smallest item
/// box holding the point.
fn item_at(layer: &crate::build_layer::MapLayer, p: Vec3, brush: usize) -> Option<ItemInfo> {
    let root = crate::config::assets_root();
    let sectors = item_sectors(root, &layer.map);
    let sector_of = |id: &str| {
        let top = id.split(['/', '#']).next().unwrap_or(id);
        sectors.iter().find(|(i, _)| i == id || i == top).map(|(_, s)| s.clone())
    };
    if let Some(k) = layer.kit_solids.iter().find(|k| k.brush == brush)
        && let Some(pc) = layer.kit.iter().find(|x| x.id == k.piece)
    {
        // the piece as written (position, yaw), else as placed (its matrix's pivot)
        let written = [layer.base.as_ref(), layer.doc.as_ref()]
            .into_iter()
            .flatten()
            .flat_map(|d| d.pieces.iter())
            .find(|w| w.id == pc.id);
        let m = pc.matrix;
        let position = written.map_or([m[12], m[13], m[14]], |w| w.position);
        let yaw_deg = written.map_or(m[1].atan2(m[0]).to_degrees(), |w| w.yaw_deg);
        return Some(ItemInfo {
            id: pc.id.clone(),
            kind: format!("kit:{}", pc.kit),
            sector: sector_of(&pc.id),
            position,
            yaw_deg,
            size: Some(pc.size.map(f64::from)),
            detail: format!("part {} ({})", k.part, k.phys),
        });
    }
    let mut best: Option<(f64, ItemInfo)> = None;
    for doc in [layer.base.as_ref(), layer.doc.as_ref()].into_iter().flatten() {
        for item in doc.items() {
            let Some((pos, yaw, size, kind)) = item_box(&item) else { continue };
            let (s, c) = (-yaw.to_radians()).sin_cos();
            let (dx, dy) = (p.x as f64 - pos[0], p.y as f64 - pos[1]);
            let (lx, ly) = (dx * c - dy * s, dx * s + dy * c);
            let lz = p.z as f64 - pos[2];
            let m = 0.06;
            let inside =
                lx.abs() <= size[0] * 0.5 + m && ly.abs() <= size[1] * 0.5 + m && lz >= -m && lz <= size[2] + m;
            let vol = size[0] * size[1] * size[2];
            if inside && best.as_ref().is_none_or(|(v, _)| vol < *v) {
                let id = item.id().to_string();
                best = Some((
                    vol,
                    ItemInfo {
                        sector: sector_of(&id),
                        id,
                        kind,
                        position: pos,
                        yaw_deg: yaw,
                        size: Some(size),
                        detail: String::new(),
                    },
                ));
            }
        }
    }
    best.map(|(_, i)| i)
}

/// An item's box: ground-centre position, yaw, size and a kind word. `None` for items without a box.
fn item_box(item: &EditableItem) -> Option<([f64; 3], f64, [f64; 3], String)> {
    match item {
        EditableItem::Blockout(b) => {
            Some((b.position, b.yaw_deg, b.dimensions_m, format!("blockout:{}", b.shape.as_str())))
        }
        EditableItem::Kit(k) => k.dimensions_m.map(|d| (k.position, k.yaw_deg, d, format!("kit:{}", k.kit))),
        EditableItem::Prop(p) => Some((p.position, p.yaw_deg, [1.0, 1.0, 1.0], format!("prop:{}", p.prop_id))),
        _ => None,
    }
}

/// Every item id of a map's base layer with the stem of the sector file it is written in (a prefab instance's
/// children go by the instance).
pub fn item_sectors(root: &Path, map: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for f in layer::base_files(root, map) {
        let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let Ok(doc) = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str::<vetf_sim::build_mode::Placements>(&text)
        else {
            continue;
        };
        for id in doc.items().iter().map(|i| i.id().to_string()).chain(doc.prefabs.iter().map(|p| p.id.clone())) {
            out.push((id, stem.clone()));
        }
        for id in doc.lights.iter().map(|x| x.id.clone()).chain(doc.markers.iter().map(|x| x.id.clone())) {
            out.push((id, stem.clone()));
        }
        for r in &doc.rules {
            out.push((r.id.clone(), stem.clone()));
        }
    }
    out
}

/// Each sector file's box (design frame), from the positions of its items after its prefabs are expanded.
pub fn sector_boxes(root: &Path, map: &str) -> Vec<(String, Vec3, Vec3)> {
    let lib = vetf_sim::build_mode::prefab::PrefabLibrary::load(root, Some(map)).unwrap_or_default();
    let mut out = Vec::new();
    for f in layer::base_files(root, map) {
        let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let Ok(mut doc) = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str::<vetf_sim::build_mode::Placements>(&text)
        else {
            continue;
        };
        let _ = vetf_sim::build_mode::prefab::expand(&mut doc, &lib);
        let mut pts: Vec<Vec3> = Vec::new();
        let v = |p: [f64; 3]| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        for item in doc.items() {
            if let Some((pos, _, size, _)) = item_box(&item) {
                let r = (size[0].max(size[1]) * 0.5) as f32;
                pts.push(v(pos) - Vec3::new(r, r, 0.0));
                pts.push(v(pos) + Vec3::new(r, r, size[2] as f32));
            } else if let Some(p) = item_point(&item) {
                pts.push(v(p));
            }
        }
        pts.extend(doc.lights.iter().map(|l| v(l.position)));
        pts.extend(doc.markers.iter().map(|m| v(m.position)));
        pts.extend(doc.pieces.iter().map(|p| v(p.position)));
        if pts.is_empty() {
            continue;
        }
        let lo = pts.iter().fold(Vec3::splat(f32::MAX), |a, p| a.min(*p));
        let hi = pts.iter().fold(Vec3::splat(f32::MIN), |a, p| a.max(*p));
        out.push((stem, lo, hi));
    }
    out
}

fn item_point(item: &EditableItem) -> Option<[f64; 3]> {
    match item {
        EditableItem::Spawn(s) => Some(s.position),
        EditableItem::Extract(e) => Some(e.position),
        EditableItem::Loot(l) => Some(l.position),
        EditableItem::Decal(d) => Some(d.position),
        EditableItem::Clip(c) => Some(std::array::from_fn(|i| (c.min[i] + c.max[i]) * 0.5)),
        _ => None,
    }
}

/// Which picture a screenshot is.
#[derive(Debug, Clone, PartialEq)]
pub enum Shot {
    Plain,
    Before,
    /// The "after" of a pair: written with `compare.png` (before | after | difference).
    After,
    /// `--shot <name>`; `true`: exit afterwards.
    Named(String, bool),
}

/// The viewer's picture folder: `art/mocks/capture/<map>/viewer/` in the checkout.
pub fn shot_dir(map: &str) -> PathBuf {
    crate::capture::repo_root().join("art/mocks/capture").join(map).join("viewer")
}

/// Ask for a screenshot of the window; it is written when it comes back.
pub fn screenshot(commands: &mut Commands, map: &str, tag: Shot) {
    let dir = shot_dir(map);
    commands.spawn(Screenshot::primary_window()).observe(
        move |ev: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default();
            let name = match &tag {
                Shot::Plain => format!("view_{stamp}.png"),
                Shot::Before => "before.png".into(),
                Shot::After => "after.png".into(),
                Shot::Named(n, _) => format!("{n}.png"),
            };
            let path = dir.join(name);
            match crate::capture::run::save_png(&ev.image, &path) {
                Ok(_) => info!("viewer: wrote {}", path.display()),
                Err(e) => error!("viewer: {e}"),
            }
            if tag == Shot::After {
                match compare(&dir.join("before.png"), &path, &dir.join("compare.png")) {
                    Ok(share) => info!(
                        "viewer: wrote {} ({:.1}% of pixels changed)",
                        dir.join("compare.png").display(),
                        share * 100.0
                    ),
                    Err(e) => error!("viewer: no comparison: {e}"),
                }
            }
            if let Shot::Named(_, true) = tag {
                exit.write(AppExit::Success);
            }
        },
    );
}

/// Write the difference picture (the after picture in grey, red where it changed); returns the share of pixels that
/// changed noticeably. `before.png` and `after.png` stay beside it.
pub fn compare(before: &Path, after: &Path, out: &Path) -> Result<f32, String> {
    use bevy::asset::RenderAssetUsages;
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let read = |p: &Path| {
        let bytes = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let img = Image::from_buffer(
            &bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::default(),
        )
        .map_err(|e| format!("{}: {e}", p.display()))?;
        img.try_into_dynamic().map(|d| d.to_rgb8()).map_err(|e| format!("{}: {e:?}", p.display()))
    };
    let (a, b) = (read(before)?, read(after)?);
    let (w, h) = (a.width().min(b.width()), a.height().min(b.height()));
    let mut diff = b.clone();
    let mut changed = 0u64;
    for y in 0..h {
        for x in 0..w {
            let (pa, pb) = (a.get_pixel(x, y).0, b.get_pixel(x, y).0);
            let d: u32 = (0..3).map(|i| (pa[i] as i32 - pb[i] as i32).unsigned_abs()).sum();
            if d > 24 {
                changed += 1;
            }
            let g = ((pb[0] as u32 + pb[1] as u32 + pb[2] as u32) / 9) as u8;
            let red = (d.min(255 * 3) / 3).max(if d > 24 { 96 } else { 0 }) as u8;
            diff.get_pixel_mut(x, y).0 = [g.saturating_add(red), g, g];
        }
    }
    diff.save(out).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(changed as f32 / (w as f32 * h as f32).max(1.0))
}
