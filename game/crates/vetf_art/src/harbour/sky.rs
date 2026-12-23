//! Harbour Yard's sky (`assets/shaders/harbour_sky.wgsl`, numbers in `assets/data/harbour_art.ron` `sky`): a painted
//! dome round the view in the ink-and-cel look, instead of the flat clear colour. Overhead it is `zenith`, down to the
//! fog's colour on the horizon (so the fogged sea runs into it without a seam) in a few soft steps; the sun is a disc
//! with a stepped halo where the level's sun is; flat two-tone clouds with a darker outline drift on the view's clock.
//!
//! The dome follows the view camera (it never comes closer), is unlit, casts and takes no shadows and is not in the
//! depth prepass (the ink pass draws no lines on it). Each frame [`follow_view`] moves it and gives it the current
//! fog colour and sun direction, so the LIGHTING STYLE switch still changes it.

use crate::config::CurrentLevel;
use crate::lighting::{Lighting, StyleChoice, player_style};
use crate::render::ViewCamera;
use crate::render::interior::LevelSun;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::Material;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use serde::Deserialize;

use super::water::linear;

pub const SHADER: &str = "shaders/harbour_sky.wgsl";

/// The dome's radius (m): past the fog's end, so everything at its foot is already fog-coloured.
pub const RADIUS: f32 = 2400.0;

/// `harbour_art.ron` `sky` (colours sRGB 0-255).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SkyData {
    pub zenith: (u8, u8, u8),
    pub steps: f32,
    pub sun_deg: f32,
    pub halo_deg: f32,
    pub sun_brightness: f32,
    pub cloud: (u8, u8, u8),
    pub cloud_shade: (u8, u8, u8),
    pub cloud_rim: (u8, u8, u8),
    pub cloud_cover: f32,
    pub cloud_scale: f32,
    pub cloud_drift: f32,
}

/// The shader's `Sky` uniform (see harbour_sky.wgsl). Colours are linear, in the view's units after exposure (as
/// the fog's are): scaled by the fog's intensity.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SkyUniform {
    /// rgb overhead, w: the gradient's steps.
    pub zenith: Vec4,
    /// rgb on the horizon (the fog's), w: unused.
    pub horizon: Vec4,
    /// xyz toward the sun (Bevy frame), w: cos of the disc's radius.
    pub sun: Vec4,
    /// rgb the sun's colour times its brightness, w: cos of the halo's radius.
    pub sun_color: Vec4,
    /// rgb lit cloud, w: cover.
    pub cloud: Vec4,
    /// rgb shaded cloud, w: scale.
    pub cloud_shade: Vec4,
    /// rgb outline, w: drift per second.
    pub cloud_rim: Vec4,
}

impl SkyData {
    /// The uniform for a fog (linear colour times intensity) and the direction toward the sun.
    pub fn uniform(&self, fog: Vec3, intensity: f32, toward_sun: Vec3) -> SkyUniform {
        let k = intensity.max(0.0);
        let sun = toward_sun.normalize_or(Vec3::Y);
        SkyUniform {
            zenith: (linear(self.zenith) * k).extend(self.steps.max(0.0)),
            horizon: fog.extend(0.0),
            sun: sun.extend(self.sun_deg.clamp(0.05, 20.0).to_radians().cos()),
            sun_color: (fog.max(Vec3::splat(0.05)) * self.sun_brightness.max(0.0))
                .extend(self.halo_deg.clamp(0.1, 60.0).to_radians().cos()),
            cloud: (linear(self.cloud) * k).extend(self.cloud_cover.clamp(0.0, 1.0)),
            cloud_shade: (linear(self.cloud_shade) * k).extend(self.cloud_scale.max(0.01)),
            cloud_rim: (linear(self.cloud_rim) * k).extend(self.cloud_drift),
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub u: SkyUniform,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// The dome, with its data, so [`follow_view`] can refresh the uniform.
#[derive(Component, Debug, Clone, Copy)]
pub struct HarbourSky(pub SkyData);

/// A sky that takes its horizon from another entry of `lighting.ron` than its level's.
#[derive(Component, Debug, Clone)]
pub struct SkyOf(pub String);

/// A sphere seen from inside: its faces wind inward, so the default back-face culling keeps the inside.
pub fn dome_mesh(radius: f32) -> Mesh {
    let (rings, segments) = (24u32, 48u32);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for r in 0..=rings {
        let phi = std::f32::consts::PI * r as f32 / rings as f32;
        for s in 0..=segments {
            let theta = std::f32::consts::TAU * s as f32 / segments as f32;
            let d = Vec3::new(phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin());
            positions.push((d * radius).to_array());
            normals.push((-d).to_array());
        }
    }
    let mut indices = Vec::new();
    let row = segments + 1;
    for r in 0..rings {
        for s in 0..segments {
            let (a, b, c, d) = (r * row + s, r * row + s + 1, (r + 1) * row + s, (r + 1) * row + s + 1);
            // counter-clockwise seen from the centre
            indices.extend([a, c, b, b, c, d]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices))
}

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SkyMaterial>,
    data: &SkyData,
    root: Entity,
) {
    let fog = Vec3::new(0.7, 0.85, 1.0);
    let material = materials.add(SkyMaterial { u: data.uniform(fog, 1.0, Vec3::new(0.0, 0.8, 0.6)) });
    commands.spawn((
        Name::new("Harbour sky"),
        HarbourSky(*data),
        Mesh3d(meshes.add(dome_mesh(RADIUS))),
        MeshMaterial3d(material),
        Transform::default(),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(root),
    ));
}

/// Keeps the dome round the view camera, its horizon on the fog's colour and its sun on the level's sun.
pub fn follow_view(
    lighting: Res<Lighting>,
    level: Option<Res<CurrentLevel>>,
    style: Option<Res<StyleChoice>>,
    cameras: Query<&GlobalTransform, With<ViewCamera>>,
    suns: Query<&GlobalTransform, With<LevelSun>>,
    mut skies: Query<(&HarbourSky, Option<&SkyOf>, &mut Transform, &MeshMaterial3d<SkyMaterial>)>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let Some(cam) = cameras.iter().next() else { return };
    let name = level.as_ref().map_or("", |l| l.name.as_str());
    let toward_sun = suns.iter().next().map_or(Vec3::new(0.0, 0.8, 0.6), |t| -t.forward().as_vec3());
    for (sky, of, mut t, handle) in &mut skies {
        let fog = &lighting.get(of.map_or(name, |o| o.0.as_str()), player_style(style.as_deref())).fog;
        let c = Color::srgb(fog.color.0, fog.color.1, fog.color.2).to_linear();
        let fog_rgb = Vec3::new(c.red, c.green, c.blue) * fog.intensity;
        let at = cam.translation();
        if t.translation != at {
            t.translation = at;
        }
        let want = sky.0.uniform(fog_rgb, fog.intensity, toward_sun);
        if materials.get(&handle.0).is_some_and(|m| m.u != want)
            && let Some(mut m) = materials.get_mut(&handle.0)
        {
            m.u = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::HarbourArtData;

    #[test]
    fn the_dome_faces_in() {
        let mesh = dome_mesh(10.0);
        let pos = match mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            bevy::mesh::VertexAttributeValues::Float32x3(v) => v.clone(),
            _ => unreachable!(),
        };
        let Some(Indices::U32(idx)) = mesh.indices() else { unreachable!() };
        let mut checked = 0;
        for t in idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(pos[i as usize]));
            let n = (b - a).cross(c - a);
            if n.length() < 1e-6 {
                continue; // the poles' slivers
            }
            // the face's front points at the centre
            assert!(n.dot((a + b + c) / 3.0) < 0.0, "a face of the dome faces out");
            checked += 1;
        }
        assert!(checked > 1000);
    }

    #[test]
    fn the_sky_is_deeper_overhead_than_on_the_horizon() {
        let data = HarbourArtData::embedded().sky;
        let fog = Vec3::new(0.48, 0.71, 1.0) * 1.6;
        let u = data.uniform(fog, 1.6, Vec3::new(0.0, 1.0, 1.0));
        let lum = |v: Vec4| v.x * 0.2126 + v.y * 0.7152 + v.z * 0.0722;
        assert!(lum(u.zenith) < lum(u.horizon), "{u:?}");
        assert!(u.zenith.z > u.zenith.x, "a blue sky");
        assert!((u.sun.truncate().length() - 1.0).abs() < 1e-5);
        assert!(u.sun.w > u.sun_color.w, "the disc is inside the halo");
        assert!(lum(u.cloud) > lum(u.cloud_shade) && lum(u.cloud_shade) > lum(u.cloud_rim));
    }

    #[test]
    fn the_sky_shader_is_where_the_material_looks() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(SHADER);
        let src = std::fs::read_to_string(&path).expect("harbour_sky.wgsl exists");
        assert!(src.contains("@binding(0) var<uniform> sky: Sky"));
    }
}
