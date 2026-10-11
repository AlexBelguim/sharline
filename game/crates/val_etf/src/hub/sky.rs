//! Space outside the ship (LAYOUT.md section 7): the big planet and the four moons as shader spheres
//! (`shaders/hub_sky.wgsl`), the twin suns as glowing cards, and a starfield, all on the sky layer. A sky camera on
//! that layer draws them first, turning with the ship camera but never moving, so they stay at "infinity"; the ship
//! is drawn over it. The bodies have no geometry detail, no physics and no shadows, and the planet turns slowly. The
//! drop pod draws its fall with the same material (`pod.rs`).

use super::data::{BodyLook, HubData, SkyBodySpec, SunSpec, linear, sky_dir};
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::{Material, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

const SHADER: &str = "shaders/hub_sky.wgsl";

/// The sky's render layer (only the sky camera sees it).
pub const SKY_LAYER: usize = 27;

/// What the shader draws (`u.kind.x`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkyKind {
    Body = 0,
    Atmosphere = 1,
    Stars = 2,
    Sun = 3,
    CloudDeck = 4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq, Reflect)]
pub struct SkyUniform {
    pub kind: Vec4,
    pub deep: Vec4,
    pub shallow: Vec4,
    pub land: Vec4,
    pub land2: Vec4,
    pub accent: Vec4,
    pub cloud: Vec4,
    pub rim: Vec4,
    pub sun: Vec4,
    pub sun2: Vec4,
    pub sun2_color: Vec4,
    pub extra: Vec4,
    pub band: Vec4,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Reflect)]
pub enum SkyBlend {
    #[default]
    Opaque,
    Add,
    Blend,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub u: SkyUniform,
    pub blend: SkyBlend,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        match self.blend {
            SkyBlend::Opaque => AlphaMode::Opaque,
            SkyBlend::Add => AlphaMode::Add,
            SkyBlend::Blend => AlphaMode::Blend,
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
}

/// The two suns' light on the bodies: toward each, and how strong (the companion relative to the main sun).
fn sun_terms(suns: &[SunSpec]) -> (Vec4, Vec4, Vec4) {
    let main = suns.first();
    let companion = suns.get(1);
    let sun = main.map_or(Vec4::new(0.0, 1.0, 0.0, 1.0), |s| sky_dir(s.dir).extend(1.0));
    let ratio = |s: &SunSpec| main.map_or(0.0, |m| s.illuminance / m.illuminance.max(1.0));
    let sun2 = companion.map_or(Vec4::new(0.0, 1.0, 0.0, 0.0), |s| sky_dir(s.dir).extend(ratio(s) * 1.6));
    let color = companion.map_or(Vec4::ZERO, |s| linear(s.color).extend(0.0));
    (sun, sun2, color)
}

/// A body's uniform: its look, its spin and the suns.
pub fn body_uniform(look: &BodyLook, spin_deg_s: f32, suns: &[SunSpec]) -> SkyUniform {
    let (sun, sun2, sun2_color) = sun_terms(suns);
    SkyUniform {
        kind: Vec4::new(SkyKind::Body as u8 as f32, look.surface.index(), look.seed, spin_deg_s.to_radians()),
        deep: linear(look.deep).extend(look.sea_level),
        shallow: linear(look.shallow).extend(look.scale),
        land: linear(look.land).extend(look.cloud_cover),
        land2: linear(look.land2).extend(look.cloud_speed),
        accent: linear(look.accent).extend(look.ice_caps),
        cloud: linear(look.cloud).extend(look.detail),
        rim: linear(look.rim).extend(look.rim_strength),
        sun,
        sun2,
        sun2_color,
        extra: Vec4::ZERO,
        band: Vec4::ZERO,
    }
}

/// The atmosphere shell over a body (same look, drawn additively at the limb).
pub fn atmosphere_uniform(look: &BodyLook, suns: &[SunSpec]) -> SkyUniform {
    let mut u = body_uniform(look, 0.0, suns);
    u.kind.x = SkyKind::Atmosphere as u8 as f32;
    u
}

/// The shell's size over the body's radius.
pub const ATMOSPHERE_SCALE: f32 = 1.035;

/// A body's world radius for its angular diameter seen from `distance`.
pub fn radius_for(distance: f32, diameter_deg: f32) -> f32 {
    distance * (diameter_deg.to_radians() * 0.5).sin()
}

/// Meshes shared by every sky (the hub's and the pod's).
#[derive(Resource, Clone)]
pub struct SkyMeshes {
    pub sphere: Handle<Mesh>,
    pub inside_sphere: Handle<Mesh>,
    pub card: Handle<Mesh>,
}

impl SkyMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            sphere: meshes.add(Sphere::new(1.0).mesh().uv(72, 36)),
            inside_sphere: meshes.add(
                Sphere::new(1.0)
                    .mesh()
                    .uv(32, 16)
                    .with_inverted_winding()
                    .expect("a sphere's triangles turn inside out"),
            ),
            card: meshes.add(Rectangle::new(1.0, 1.0)),
        }
    }
}

/// Spawn a body (and its atmosphere shell) on `layer` at `dir`, `distance` away, `diameter_deg` wide.
#[allow(clippy::too_many_arguments)]
pub fn spawn_body(
    commands: &mut Commands,
    m: &SkyMeshes,
    materials: &mut Assets<SkyMaterial>,
    body: &SkyBodySpec,
    suns: &[SunSpec],
    distance: f32,
    layer: &RenderLayers,
    parent: Entity,
) -> Entity {
    let r = radius_for(distance, body.diameter_deg);
    let at = sky_dir(body.dir) * distance;
    let mat =
        materials.add(SkyMaterial { u: body_uniform(&body.look, body.spin_deg_s, suns), blend: SkyBlend::Opaque });
    let e = commands
        .spawn((
            Name::new(format!("sky body {}", body.body)),
            Mesh3d(m.sphere.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(at).with_scale(Vec3::splat(r)),
            NotShadowCaster,
            NotShadowReceiver,
            layer.clone(),
            ChildOf(parent),
        ))
        .id();
    if body.look.rim_strength > 0.2 {
        let shell = materials.add(SkyMaterial { u: atmosphere_uniform(&body.look, suns), blend: SkyBlend::Add });
        commands.spawn((
            Mesh3d(m.sphere.clone()),
            MeshMaterial3d(shell),
            Transform::from_translation(at).with_scale(Vec3::splat(r * ATMOSPHERE_SCALE)),
            NotShadowCaster,
            NotShadowReceiver,
            layer.clone(),
            ChildOf(parent),
        ));
    }
    e
}

/// The whole sky on `layer` under `parent`: bodies, suns and stars.
pub fn spawn_sky(
    commands: &mut Commands,
    m: &SkyMeshes,
    materials: &mut Assets<SkyMaterial>,
    hub: &HubData,
    layer: &RenderLayers,
    parent: Entity,
) {
    let sky = &hub.sky;
    let d = sky.distance_m;
    for body in &sky.bodies {
        spawn_body(commands, m, materials, body, &sky.suns, d, layer, parent);
    }
    for sun in &sky.suns {
        let dir = sky_dir(sun.dir);
        let disc = 2.0 * d * (sun.diameter_deg.to_radians() * 0.5).tan();
        let side = disc * (1.0 + sun.glow);
        let u = SkyUniform {
            kind: Vec4::new(SkyKind::Sun as u8 as f32, 0.0, 0.0, 0.0),
            extra: Vec4::new(sun.glow, 0.0, 0.0, 0.0),
            band: linear(sun.color).extend(1.0),
            ..default()
        };
        // The card faces the sky camera at the origin (+Z toward it): it never moves, so this holds.
        let at = dir * d * 1.2;
        commands.spawn((
            Name::new("sky sun"),
            Mesh3d(m.card.clone()),
            MeshMaterial3d(materials.add(SkyMaterial { u, blend: SkyBlend::Add })),
            Transform::from_translation(at).looking_at(at * 2.0, Vec3::Y).with_scale(Vec3::new(side, side, 1.0)),
            NotShadowCaster,
            NotShadowReceiver,
            layer.clone(),
            ChildOf(parent),
        ));
    }
    let s = &sky.stars;
    let u = SkyUniform {
        kind: Vec4::new(SkyKind::Stars as u8 as f32, 0.0, 0.0, 0.0),
        extra: Vec4::new(s.density, s.coverage, s.brightness, s.band_strength),
        band: linear(s.band).extend(1.0),
        ..default()
    };
    commands.spawn((
        Name::new("sky stars"),
        Mesh3d(m.inside_sphere.clone()),
        MeshMaterial3d(materials.add(SkyMaterial { u, blend: SkyBlend::Opaque })),
        Transform::from_scale(Vec3::splat(d * 1.8)),
        NotShadowCaster,
        NotShadowReceiver,
        layer.clone(),
        ChildOf(parent),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_are_sized_by_their_angular_diameter() {
        assert!((radius_for(500.0, 60.0) - 250.0).abs() < 1e-3);
        let hub = HubData::embedded();
        let planet = &hub.sky.bodies[0];
        assert_eq!(planet.body, "planet");
        let r = radius_for(hub.sky.distance_m, planet.diameter_deg);
        assert!(r < hub.sky.distance_m, "the camera stays outside the planet");
        // Everything sits inside the star sphere.
        for b in &hub.sky.bodies {
            let r = radius_for(hub.sky.distance_m, b.diameter_deg) * ATMOSPHERE_SCALE;
            assert!(hub.sky.distance_m + r < hub.sky.distance_m * 1.8 * 1.2, "{}", b.body);
        }
        // Every sky body is a body of the map registry.
        let maps = super::super::maps::MapRegistry::embedded();
        for b in &hub.sky.bodies {
            assert!(maps.body(&b.body).is_some(), "{}", b.body);
        }
    }

    #[test]
    fn a_body_uniform_carries_its_look() {
        let hub = HubData::embedded();
        let b = &hub.sky.bodies[1];
        let u = body_uniform(&b.look, b.spin_deg_s, &hub.sky.suns);
        assert_eq!(u.kind.x, 0.0);
        assert_eq!(u.kind.y, b.look.surface.index());
        assert!((u.kind.w - b.spin_deg_s.to_radians()).abs() < 1e-6);
        assert_eq!(u.shallow.w, b.look.scale);
        assert!(u.sun.truncate().is_normalized() && u.sun2.w > 0.0 && u.sun2.w < u.sun.w);
        assert_eq!(atmosphere_uniform(&b.look, &hub.sky.suns).kind.x, 1.0);
    }

    /// The shader compiles and validates (naga, as Bevy builds it), with stand-ins for Bevy's view bindings.
    #[test]
    fn the_sky_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        use std::collections::HashMap;
        const STUBS: &[&str] = &[
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { world_position: vec3<f32>, clip_from_world: mat4x4<f32> }
            struct Globals { time: f32, delta_time: f32, frame_count: u32 }
            @group(0) @binding(0) var<uniform> view: View;
            @group(0) @binding(11) var<uniform> globals: Globals;",
            "#define_import_path bevy_pbr::forward_io
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) world_normal: vec3<f32>,
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            }",
        ];
        let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/hub_sky.wgsl"))
            .expect("hub_sky.wgsl");
        let mut defs: HashMap<String, ShaderDefValue> = HashMap::new();
        defs.insert("VERTEX_UVS_A".into(), ShaderDefValue::Bool(true));
        defs.insert("MATERIAL_BIND_GROUP".into(), ShaderDefValue::UInt(3));
        let mut composer = Composer::default();
        for (i, stub) in STUBS.iter().enumerate() {
            composer
                .add_composable_module(ComposableModuleDescriptor {
                    source: stub,
                    file_path: &format!("stub_{i}.wgsl"),
                    language: ShaderLanguage::Wgsl,
                    shader_defs: defs.clone(),
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("stub {i}: {e:?}"));
        }
        let module = composer
            .make_naga_module(NagaModuleDescriptor {
                source: &source,
                file_path: "shaders/hub_sky.wgsl",
                shader_type: ShaderType::Wgsl,
                shader_defs: defs,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
        let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
        v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(module.entry_points.iter().any(|e| e.name == "fragment"));
    }
}
