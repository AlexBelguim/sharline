//! Where a shot's camera goes: the design frame (x east, y north, z up) to Bevy's (`(x, z, -y)`), compass bearings to
//! directions, the horizontal field of view to Bevy's vertical one, and the bird's-eye framing of a whole map.

use super::job::{CaptureSettings, Shot};
use bevy::prelude::*;

/// A design-frame point (or direction) in Bevy's frame.
pub fn design_to_bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// A Bevy-frame point (or direction) in the design frame.
pub fn bevy_to_design(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}

/// The design-frame unit direction of a compass bearing (`yaw_deg`: 0 north, 90 east) and a pitch (up from level).
pub fn design_dir(yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let (y, p) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    Vec3::new(y.sin() * p.cos(), y.cos() * p.cos(), p.sin())
}

/// Bevy's vertical field of view (radians) for a horizontal one (degrees) on a picture `aspect` wide.
pub fn vertical_fov(h_deg: f32, aspect: f32) -> f32 {
    2.0 * ((h_deg.to_radians() * 0.5).tan() / aspect.max(1e-3)).atan()
}

/// A camera at `eye` looking at `target` (Bevy frame), upright; straight down it keeps north at the top.
pub fn look(eye: Vec3, target: Vec3) -> Transform {
    let dir = (target - eye).normalize_or_zero();
    let up = if dir.y.abs() > 0.999 { Vec3::NEG_Z } else { Vec3::Y };
    Transform::from_translation(eye).looking_at(target, up)
}

/// An axis-aligned box in Bevy's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn radius(&self) -> f32 {
        (self.max - self.min).length() * 0.5
    }

    /// The box around design-frame corners.
    pub fn from_design(a: Vec3, b: Vec3) -> Bounds {
        let (a, b) = (design_to_bevy(a), design_to_bevy(b));
        Bounds { min: a.min(b), max: a.max(b) }
    }

    /// The box around every drawn brush of a level (invisible clip brushes left out), if it has any.
    pub fn of_level(level: &vetf_sim::level::Level) -> Option<Bounds> {
        use vetf_sim::movement::collision::Look;
        let mut it = level.world.brushes.iter().filter(|b| b.look != Look::Invisible);
        let first = it.next()?;
        let mut b = Bounds { min: first.min, max: first.max };
        for br in it {
            b.min = b.min.min(br.min);
            b.max = b.max.max(br.max);
        }
        Some(b)
    }
}

/// The bird's-eye camera: looking along `yaw_deg` (compass) `pitch_down_deg` below level at the box's middle, back
/// just far enough that all eight corners of the box are in the picture, with `margin` to spare (1.0: the box
/// touches the frame's edge). Returns the eye and the point looked at (Bevy frame).
pub fn bird_eye(
    bounds: Bounds,
    yaw_deg: f32,
    pitch_down_deg: f32,
    vfov: f32,
    aspect: f32,
    margin: f32,
) -> (Vec3, Vec3) {
    let center = bounds.center();
    let fwd = design_to_bevy(design_dir(yaw_deg, -pitch_down_deg.abs()));
    let (right, up) = {
        let t = Transform::IDENTITY.looking_to(fwd, if fwd.y.abs() > 0.999 { Vec3::NEG_Z } else { Vec3::Y });
        (*t.right(), *t.up())
    };
    let tan_v = (vfov * 0.5).tan().max(1e-3) / margin.max(1e-3);
    let tan_h = tan_v * aspect;
    // Eye = center - fwd * d. A corner at offset c sits at depth d + c·fwd, and is in the picture when
    // |c·right| <= depth * tan_h and |c·up| <= depth * tan_v.
    let mut dist: f32 = 1.0;
    for i in 0..8 {
        let corner = Vec3::new(
            if i & 1 == 0 { bounds.min.x } else { bounds.max.x },
            if i & 2 == 0 { bounds.min.y } else { bounds.max.y },
            if i & 4 == 0 { bounds.min.z } else { bounds.max.z },
        );
        let c = corner - center;
        let along = c.dot(fwd);
        dist = dist.max(c.dot(right).abs() / tan_h - along).max(c.dot(up).abs() / tan_v - along).max(1.0 - along);
    }
    (center - fwd * dist, center)
}

/// A top-down orthographic view: centred on `center` (design x, y), the picture's top toward the bearing `yaw_deg`,
/// `width_m` wide (0: just wide enough for every corner of `bounds`, times `margin`). Returns the camera transform
/// (Bevy frame), the picture's width in metres and how far it must see.
pub fn ortho_view(
    bounds: Bounds,
    center: Option<Vec2>,
    yaw_deg: f32,
    width_m: f32,
    aspect: f32,
    margin: f32,
) -> (Transform, f32, f32) {
    let (lo, hi) = (bevy_to_design(bounds.min), bevy_to_design(bounds.max));
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let c = center.unwrap_or(((lo + hi) * 0.5).truncate());
    let y = yaw_deg.to_radians();
    let (up, right) = (Vec2::new(y.sin(), y.cos()), Vec2::new(y.cos(), -y.sin()));
    let width = if width_m > 0.0 {
        width_m
    } else {
        let mut w: f32 = 1.0;
        for corner in [Vec2::new(lo.x, lo.y), Vec2::new(hi.x, lo.y), Vec2::new(lo.x, hi.y), Vec2::new(hi.x, hi.y)] {
            let d = corner - c;
            w = w.max(2.0 * d.dot(right).abs()).max(2.0 * d.dot(up).abs() * aspect.max(1e-3));
        }
        w * margin.max(1e-3)
    };
    let eye_z = hi.z + 20.0;
    let eye = design_to_bevy(Vec3::new(c.x, c.y, eye_z));
    let transform = Transform::from_translation(eye).looking_to(Vec3::NEG_Y, design_to_bevy(up.extend(0.0)));
    (transform, width, eye_z - lo.z + 20.0)
}

/// Where a shot's camera goes: its transform, its vertical field of view (radians), and how far it must see.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub transform: Transform,
    pub vfov: f32,
    pub far: f32,
    /// The eye and the point looked at, design frame (for the sidecar).
    pub eye: Vec3,
    pub target: Vec3,
    /// An orthographic view's width in metres (`None`: perspective).
    pub ortho: Option<f32>,
}

/// Resolve a checked shot (`job::check_view`) on a picture `aspect` wide, with the level's bounds for a bird or
/// ortho view.
pub fn resolve(shot: &Shot, fov_h: f32, aspect: f32, settings: &CaptureSettings, level: Option<Bounds>) -> View {
    let vfov = vertical_fov(fov_h, aspect);
    let v = |p: (f32, f32, f32)| Vec3::new(p.0, p.1, p.2);
    if let Some(w) = shot.ortho {
        let bounds = level.unwrap_or(Bounds { min: Vec3::splat(-50.0), max: Vec3::splat(50.0) });
        let center = shot.look_at.map(|p| Vec2::new(p.0, p.1));
        let (transform, width, far) =
            ortho_view(bounds, center, shot.yaw_deg.unwrap_or(0.0), w, aspect, settings.bird.margin);
        let eye = bevy_to_design(transform.translation);
        let target = Vec3::new(eye.x, eye.y, bevy_to_design(bounds.min).z.min(bevy_to_design(bounds.max).z));
        return View { transform, vfov, far, eye, target, ortho: Some(width) };
    }
    let (eye, target, far) = match (&shot.bird, shot.eye) {
        (Some(b), _) => {
            let bounds = b
                .bounds
                .map(|(a, c)| Bounds::from_design(v(a), v(c)))
                .or(level)
                .unwrap_or(Bounds { min: Vec3::splat(-50.0), max: Vec3::splat(50.0) });
            let yaw = b.yaw_deg.unwrap_or(settings.bird.yaw_deg);
            let pitch = b.pitch_deg.unwrap_or(settings.bird.pitch_deg);
            let margin = b.margin.unwrap_or(settings.bird.margin);
            let (eye, target) = bird_eye(bounds, yaw, pitch, vfov, aspect, margin);
            let far = eye.distance(target) + bounds.radius() * 2.0;
            (eye, target, far)
        }
        (None, Some(e)) => {
            let eye = design_to_bevy(v(e));
            let target = match shot.look_at {
                Some(at) => design_to_bevy(v(at)),
                None => eye + design_to_bevy(design_dir(shot.yaw_deg.unwrap_or(0.0), shot.pitch_deg.unwrap_or(0.0))),
            };
            (eye, target, 0.0)
        }
        // check_view refuses these; look north from the origin rather than panic
        (None, None) => (Vec3::Y * 1.7, Vec3::new(0.0, 1.7, -1.0), 0.0),
    };
    View {
        transform: look(eye, target),
        vfov,
        far,
        eye: bevy_to_design(eye),
        target: bevy_to_design(target),
        ortho: None,
    }
}
