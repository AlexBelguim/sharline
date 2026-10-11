//! The ship's in-world screens (`SCREEN_*` mesh nodes of `ship_interior.glb`, `assets/maps/ship/README.md`): the
//! console is drawn onto them (`menu/surface.rs`), not over the view. Each screen's glTF extras give its centre, its
//! size and its axes (right, up and the normal it faces out along), and the console tab it belongs to: PLAY on
//! `SCREEN_pilot`, FRIENDS on `SCREEN_comms`, HISTORY on `SCREEN_log`, LOADOUT on `SCREEN_locker`, SETTINGS on
//! `SCREEN_bunk`.
//!
//! Plain geometry here (a ray onto a screen, the camera that reads one, the console texture's size), so it is tested
//! without a window.

use super::route::ConsoleTab;
use bevy::prelude::*;
use serde_json::Value;
use std::io::Read;
use std::path::Path;

/// One in-world screen, in Bevy's frame. `right`, `up` and `normal` are unit and right-handed (normal = right × up).
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenRect {
    pub name: String,
    pub tab: Option<ConsoleTab>,
    pub centre: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub normal: Vec3,
    /// Width and height (metres).
    pub size: Vec2,
}

/// The ship's screens (none with the greybox: the console then draws over the view).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ShipScreens(pub Vec<ScreenRect>);

impl ShipScreens {
    /// The screen a tab lives on.
    pub fn for_tab(&self, tab: ConsoleTab) -> Option<&ScreenRect> {
        self.0.iter().find(|s| s.tab == Some(tab))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The console texture's layout size (UI px) on a screen: 1840 px across a landscape screen (PLAY's three columns fit),
/// 1200 across a portrait one (the locker door: LOADOUT and the navbar fit), the height from the screen's aspect.
pub const LANDSCAPE_WIDTH: f32 = 1840.0;
pub const PORTRAIT_WIDTH: f32 = 1200.0;

impl ScreenRect {
    pub fn aspect(&self) -> f32 {
        self.size.x / self.size.y.max(1e-4)
    }

    pub fn logical_size(&self) -> Vec2 {
        let w = if self.aspect() >= 1.0 { LANDSCAPE_WIDTH } else { PORTRAIT_WIDTH };
        Vec2::new(w, (w / self.aspect()).round())
    }

    /// Where a ray (from `origin` along `dir`) meets the screen's front: (u, v), (0, 0) top-left, (1, 1) bottom-right.
    pub fn hit(&self, origin: Vec3, dir: Vec3) -> Option<Vec2> {
        let facing = dir.dot(self.normal);
        if facing >= -1e-5 {
            return None;
        }
        let t = (self.centre - origin).dot(self.normal) / facing;
        if t <= 0.0 {
            return None;
        }
        let local = origin + dir * t - self.centre;
        let uv = Vec2::new(local.dot(self.right) / self.size.x + 0.5, 0.5 - local.dot(self.up) / self.size.y);
        (uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all()).then_some(uv)
    }

    /// The quad that shows the console: a unit `Rectangle` (its UV (0, 0) at the top-left) on the screen, `lift`
    /// metres out along its normal.
    pub fn quad_transform(&self, lift: f32) -> Transform {
        let rotation = Quat::from_mat3(&Mat3::from_cols(self.right, self.up, self.normal));
        Transform { translation: self.centre + self.normal * lift, rotation, scale: self.size.extend(1.0) }
    }

    /// A camera that reads the screen: in front of it, between its normal and `hint` (the art's camera for the
    /// station, when it looks at the screen's face), at the distance where the screen fills `fill` of the view
    /// (`vfov` radians up and down, `aspect` the view's width over height); upright on the screen's up.
    pub fn view(&self, hint: Option<Vec3>, vfov: f32, aspect: f32, fill: f32) -> Transform {
        let mut from = self.normal;
        if let Some(h) = hint {
            let to_hint = (h - self.centre).normalize_or_zero();
            if to_hint.dot(self.normal) > 0.2 {
                from = (self.normal + to_hint).normalize();
            }
        }
        let half_v = (vfov * 0.5).tan();
        let half_h = half_v * aspect.max(0.1);
        let d = (self.size.y * 0.5 / half_v).max(self.size.x * 0.5 / half_h) / fill.clamp(0.2, 1.0);
        Transform::from_translation(self.centre + from * d).looking_at(self.centre, self.up)
    }
}

/// A design-frame vector (Blender, Z up) in Bevy.
fn design(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    let f = |i: usize| a.get(i).and_then(Value::as_f64).map(|x| x as f32);
    Some(Vec3::new(f(0)?, f(2)?, -f(1)?))
}

fn tab_named(name: &str) -> Option<ConsoleTab> {
    ConsoleTab::ALL.into_iter().find(|t| t.label().eq_ignore_ascii_case(name.trim()))
}

/// The `SCREEN_*` nodes of a glTF document's JSON.
pub fn screens_from_gltf(json: &Value) -> Vec<ScreenRect> {
    let Some(nodes) = json.get("nodes").and_then(Value::as_array) else { return Vec::new() };
    let mut out = Vec::new();
    for n in nodes {
        let Some(name) = n.get("name").and_then(Value::as_str).filter(|s| s.starts_with("SCREEN_")) else { continue };
        let Some(x) = n.get("extras") else { continue };
        let num = |k: &str| x.get(k).and_then(Value::as_f64).map(|v| v as f32);
        let (Some(w), Some(h), Some(centre), Some(right), Some(up)) = (
            num("width_m"),
            num("height_m"),
            x.get("centre_design").and_then(design),
            x.get("right_design").and_then(design),
            x.get("up_design").and_then(design),
        ) else {
            warn!("ship: {name} lacks its screen extras");
            continue;
        };
        let (right, up) = (right.normalize_or(Vec3::X), up.normalize_or(Vec3::Y));
        out.push(ScreenRect {
            name: name.to_string(),
            tab: x.get("tab").and_then(Value::as_str).and_then(tab_named),
            centre,
            right,
            up,
            normal: right.cross(up).normalize_or(Vec3::Z),
            size: Vec2::new(w, h),
        });
    }
    out
}

/// The JSON chunk of a `.glb` (only the header and the JSON are read).
pub fn glb_json(path: &Path) -> Result<Value, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut head = [0u8; 20];
    f.read_exact(&mut head).map_err(|e| e.to_string())?;
    if &head[0..4] != b"glTF" || &head[16..20] != b"JSON" {
        return Err(format!("{} is not a binary glTF", path.display()));
    }
    let len = u32::from_le_bytes([head[12], head[13], head[14], head[15]]) as usize;
    let mut json = vec![0u8; len];
    f.read_exact(&mut json).map_err(|e| e.to_string())?;
    serde_json::from_slice(&json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pilot() -> ScreenRect {
        // SCREEN_pilot's extras: lying back on the flight console, facing up and toward the seat.
        let right = Vec3::NEG_X;
        let up = Vec3::new(0.0, 0.342, 0.9397).normalize();
        ScreenRect {
            name: "SCREEN_pilot".into(),
            tab: Some(ConsoleTab::Play),
            centre: Vec3::new(0.0, 0.5, -1.35),
            right,
            up,
            normal: right.cross(up),
            size: Vec2::new(0.96, 0.54),
        }
    }

    #[test]
    fn a_ray_lands_on_the_screen_in_uv() {
        let s = pilot();
        assert!(s.normal.y > 0.9 && s.normal.z < 0.0, "faces up and back toward the seat: {}", s.normal);
        let eye = s.centre + s.normal * 0.6;
        let at = |p: Vec3| s.hit(eye, (p - eye).normalize());
        assert!(at(s.centre).unwrap().abs_diff_eq(Vec2::splat(0.5), 1e-4));
        // Just inside the top-left corner (exactly on it, rounding may land a hair outside).
        let top_left = s.centre - s.right * 0.479 + s.up * 0.269;
        assert!(at(top_left).unwrap().abs_diff_eq(Vec2::ZERO, 3e-3), "{:?}", at(top_left));
        let near_bottom_right = s.centre + s.right * 0.47 - s.up * 0.26;
        assert!(at(near_bottom_right).unwrap().cmpgt(Vec2::splat(0.95)).all());
        assert_eq!(at(s.centre + s.right * 0.6), None, "off the edge");
        assert_eq!(s.hit(s.centre - s.normal, s.normal), None, "from behind");
    }

    #[test]
    fn the_quad_matches_the_screen() {
        let s = pilot();
        let t = s.quad_transform(0.004);
        // A unit Rectangle's top-left corner (-0.5, 0.5) lands on the screen's top-left.
        let corner = t.transform_point(Vec3::new(-0.5, 0.5, 0.0));
        assert!(corner.abs_diff_eq(s.centre - s.right * 0.48 + s.up * 0.27 + s.normal * 0.004, 1e-4), "{corner}");
        assert!((t.rotation * Vec3::Z).abs_diff_eq(s.normal, 1e-5));
    }

    /// The reading camera faces the screen and fills the view with it, upright.
    #[test]
    fn the_reading_view_fills_the_view() {
        let s = pilot();
        let vfov = 62f32.to_radians();
        let seat_cam = Vec3::new(0.0, 1.13, -2.38);
        let v = s.view(Some(seat_cam), vfov, 16.0 / 9.0, 0.92);
        let to_screen = (s.centre - v.translation).normalize();
        assert!(v.forward().dot(to_screen) > 0.999, "looks at the screen");
        assert!(to_screen.dot(-s.normal) > 0.9, "nearly square on");
        assert!(v.up().dot(s.up) > 0.9, "upright");
        let d = v.translation.distance(s.centre);
        assert!(d > 0.4 && d < 0.6, "close enough to read: {d}");
        let plain = s.view(None, vfov, 16.0 / 9.0, 0.92);
        assert!((plain.translation - s.centre).normalize().abs_diff_eq(s.normal, 1e-4));
    }

    #[test]
    fn console_textures_follow_the_screen_shape() {
        let mut s = pilot();
        assert_eq!(s.logical_size(), Vec2::new(1840.0, 1035.0));
        s.size = Vec2::new(0.5, 0.75);
        assert_eq!(s.logical_size(), Vec2::new(1200.0, 1800.0), "the locker door is portrait");
    }

    /// The art's screens: one per tab but QUIT, each with a sane size and a right-handed frame.
    #[test]
    fn the_art_has_a_screen_per_tab() {
        let path = crate::config::assets_root().join(super::super::art::SHIP_GLB);
        let json = glb_json(&path).expect("ship_interior.glb");
        let screens = ShipScreens(screens_from_gltf(&json));
        for tab in
            [ConsoleTab::Play, ConsoleTab::Friends, ConsoleTab::History, ConsoleTab::Loadout, ConsoleTab::Settings]
        {
            let s = screens.for_tab(tab).unwrap_or_else(|| panic!("a screen for {tab:?}"));
            assert!(s.size.min_element() > 0.1 && s.size.max_element() < 2.0, "{}: {}", s.name, s.size);
            assert!(s.right.cross(s.up).abs_diff_eq(s.normal, 1e-3), "{}", s.name);
        }
        assert_eq!(screens.for_tab(ConsoleTab::Play).unwrap().name, "SCREEN_pilot");
        assert!(screens.for_tab(ConsoleTab::Quit).is_none());
    }
}
