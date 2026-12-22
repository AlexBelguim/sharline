//! The INVENTORY screen's item pictures (`assets/ui/inventory/`, made by `tools/inventory_icons.py` from Blender
//! renders of the game's own models, with flat stand-ins where no model exists): guns on their default parts
//! (`guns/<weapon id>.png`), parts and magazines (`parts/<attachment id>.png`), the frames' full bodies
//! (`frames/<frame id>.png`), healing items (`items/<item id>.png`), throwables (`throws/<kind>.png`) and gear
//! (`gear/rig.png`, `gear/backpack.png`).
//!
//! Only the files that exist are loaded, each with its pixel size (read from the PNG header) so it can be fitted
//! into a box without stretching ([`Pic::fit`]). A missing picture is `None` and the screen shows a stand-in (an
//! icon or the name), so a new gun or part never breaks the screen.

use bevy::prelude::*;
use std::collections::HashMap;
use std::path::Path;
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::throwable::ThrowKind;

/// Folders under `ui/inventory/`.
const FOLDERS: [&str; 6] = ["guns", "parts", "frames", "items", "throws", "gear"];

/// A picture and its size in pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Pic {
    pub handle: Handle<Image>,
    pub size: Vec2,
}

impl Pic {
    /// The largest size with the picture's aspect that fits a `w` x `h` box ("contain").
    pub fn fit(&self, w: f32, h: f32) -> Vec2 {
        fit(self.size, w, h)
    }

    /// The picture fitted into a box (its node sized, not stretched; centre it with the parent's alignment).
    pub fn node(&self, w: f32, h: f32) -> impl Bundle {
        let s = self.fit(w, h);
        (
            ImageNode::new(self.handle.clone()),
            Node { width: Val::Px(s.x), height: Val::Px(s.y), flex_shrink: 0.0, ..default() },
            Pickable::IGNORE,
        )
    }

    /// The picture fitted and centred in an absolute box at (`left`, `top`).
    pub fn placed(&self, left: f32, top: f32, w: f32, h: f32) -> impl Bundle {
        let s = self.fit(w, h);
        (
            ImageNode::new(self.handle.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left + (w - s.x) / 2.0),
                top: Val::Px(top + (h - s.y) / 2.0),
                width: Val::Px(s.x),
                height: Val::Px(s.y),
                ..default()
            },
            Pickable::IGNORE,
        )
    }
}

/// "Contain": the largest `size`-shaped box inside `w` x `h`.
pub fn fit(size: Vec2, w: f32, h: f32) -> Vec2 {
    if size.x <= 0.0 || size.y <= 0.0 {
        return Vec2::new(w, h);
    }
    let k = (w / size.x).min(h / size.y);
    size * k
}

/// A PNG's width and height from its header (None if it is no PNG).
pub fn png_size(bytes: &[u8]) -> Option<Vec2> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some(Vec2::new(w as f32, h as f32))
}

#[derive(Resource, Debug, Default, Clone)]
pub struct InvImages(HashMap<String, Pic>);

impl InvImages {
    /// Load every picture found under `<root>/ui/inventory/`.
    pub fn load(server: &AssetServer, root: &Path) -> Self {
        let mut map = HashMap::new();
        for folder in FOLDERS {
            let Ok(dir) = std::fs::read_dir(root.join("ui").join("inventory").join(folder)) else { continue };
            for entry in dir.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let Some(id) = name.strip_suffix(".png") else { continue };
                let Some(size) = std::fs::read(entry.path()).ok().and_then(|b| png_size(&b[..b.len().min(32)])) else {
                    continue;
                };
                let handle = server.load(format!("ui/inventory/{folder}/{name}"));
                map.insert(format!("{folder}/{id}"), Pic { handle, size });
            }
        }
        // The shield tanks' and vials' pictures are their item icons (`tools`: `assets/items/src/registry.py`).
        for grade in 1..=vetf_sim::shield::GRADES {
            for (key, name) in [(format!("tanks/{grade}"), "port"), (format!("items/vial_{grade}"), "vial")] {
                let file = format!("ui/items/{name}_{grade}.png");
                if let Some(size) = std::fs::read(root.join(&file)).ok().and_then(|b| png_size(&b[..b.len().min(32)])) {
                    map.insert(key, Pic { handle: server.load(file), size });
                }
            }
        }
        // The ship materials' pictures are the item icons themselves (item_visuals.ron).
        for (id, v) in &ItemVisuals::embedded().materials {
            let Some(size) = std::fs::read(root.join(&v.icon)).ok().and_then(|b| png_size(&b)) else { continue };
            map.insert(format!("materials/{id}"), Pic { handle: server.load(v.icon.clone()), size });
        }
        Self(map)
    }

    fn get(&self, key: String) -> Option<&Pic> {
        self.0.get(&key)
    }

    pub fn gun(&self, weapon: &str) -> Option<&Pic> {
        self.get(format!("guns/{weapon}"))
    }

    pub fn part(&self, attachment: &str) -> Option<&Pic> {
        self.get(format!("parts/{attachment}"))
    }

    pub fn frame(&self, frame: &str) -> Option<&Pic> {
        self.get(format!("frames/{frame}"))
    }

    pub fn item(&self, item: &str) -> Option<&Pic> {
        self.get(format!("items/{item}"))
    }

    /// The shield tank of `grade` (none for no tank).
    pub fn tank(&self, grade: u8) -> Option<&Pic> {
        self.get(format!("tanks/{grade}"))
    }

    pub fn throw(&self, kind: ThrowKind) -> Option<&Pic> {
        self.get(format!("throws/{}", throw_file(kind)))
    }

    pub fn gear(&self, name: &str) -> Option<&Pic> {
        self.get(format!("gear/{name}"))
    }

    pub fn material(&self, id: &str) -> Option<&Pic> {
        self.get(format!("materials/{id}"))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// A throwable's picture file name.
pub fn throw_file(kind: ThrowKind) -> &'static str {
    match kind {
        ThrowKind::Smoke => "smoke",
        ThrowKind::Molotov => "molotov",
        ThrowKind::Grenade => "grenade",
        ThrowKind::Knife => "knife",
        ThrowKind::Emp => "emp",
        ThrowKind::Gas => "gas",
    }
}

pub(super) fn load_images(mut commands: Commands, server: Option<Res<AssetServer>>) {
    let Some(server) = server else { return };
    commands.insert_resource(InvImages::load(&server, crate::config::assets_root()));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every gun players can pick, every frame and every healing item and throwable has its picture in the
    /// repository (a missing one only shows a stand-in, but the shipped game should have them all), and every
    /// picture is a PNG whose size the screen can read.
    #[test]
    fn the_shipped_pictures_cover_the_offered_guns_frames_items_and_throwables() {
        let data = vetf_sim::GameData::embedded();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui/inventory");
        let size = |p: String| std::fs::read(root.join(&p)).ok().and_then(|b| png_size(&b));
        for w in data.weapons.weapons.iter().filter(|w| !w.hidden) {
            assert!(size(format!("guns/{}.png", w.id)).is_some(), "gun {}", w.id);
        }
        for f in data.frames.frames.iter().filter(|f| !f.hidden) {
            assert!(size(format!("frames/{}.png", f.id)).is_some(), "frame {}", f.id);
        }
        for i in &data.items.items {
            let own = if i.vial > 0 { "../items" } else { "items" };
            assert!(size(format!("{own}/{}.png", i.id)).is_some(), "item {}", i.id);
        }
        for k in ThrowKind::ALL {
            assert!(size(format!("throws/{}.png", throw_file(k))).is_some(), "throwable {k:?}");
        }
    }

    #[test]
    fn every_shield_tank_has_its_picture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui/items");
        for grade in 1..=vetf_sim::shield::GRADES {
            let png = std::fs::read(root.join(format!("port_{grade}.png"))).unwrap_or_default();
            assert!(png_size(&png).is_some(), "tank {grade}");
        }
    }

    #[test]
    fn pictures_fit_their_boxes_without_stretching() {
        assert_eq!(fit(Vec2::new(480.0, 160.0), 240.0, 100.0), Vec2::new(240.0, 80.0), "width-bound");
        assert_eq!(fit(Vec2::new(100.0, 200.0), 240.0, 100.0), Vec2::new(50.0, 100.0), "height-bound");
        assert_eq!(fit(Vec2::ZERO, 10.0, 20.0), Vec2::new(10.0, 20.0));
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(300u32.to_be_bytes());
        png.extend(120u32.to_be_bytes());
        assert_eq!(png_size(&png), Some(Vec2::new(300.0, 120.0)));
        assert_eq!(png_size(b"GIF89a................."), None);
    }
}
