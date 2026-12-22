//! THE LOOT SCANNER's look (DIRECTION_LOG 88; the numbers are `loot_scanner.ron` `look`): a fullscreen pass on the view
//! camera that draws the ring and what the scan found (`assets/shaders/scan_glow.wgsl`). What to draw comes from
//! `crate::world_loot::scanner`, as a [`ScanGlow`] on the camera.
//!
//! It reads the depth of the frame just drawn, not a prepass: a prepass switched on for a scan would rebuild every
//! material's pipelines and hitch. For that the camera's depth texture must be readable, which it is from the moment
//! the camera has a [`ScanGlow`]; the camera carries one all through a match with the scanner, and the pass does nothing
//! while its `on` is 0. It runs in early post-processing, before TAA (as `ink.rs`).

use bevy::anti_alias::taa::temporal_anti_alias;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::ecs::error::BevyError;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{
    texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, Canonical,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderStages, ShaderType, Specializer,
    SpecializerKey, TextureFormat, TextureSampleType, TextureUsages, Variants,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, Msaa, ViewDepthTexture, ViewTarget};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};

const SHADER: &str = "shaders/scan_glow.wgsl";

/// The most things a scan lights at once, the nearest first (`MOST` in the shader).
pub const MOST: usize = 48;

/// One thing the scan found, as the shader reads it (see `scan_glow.wgsl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct Found {
    pub mid: Vec4,
    pub x: Vec4,
    pub y: Vec4,
    pub z: Vec4,
    pub colour: Vec4,
    pub rect: Vec4,
}

/// On the view camera through a match with the loot scanner: the pass's uniform (see `scan_glow.wgsl` for the fields).
#[derive(Component, ExtractComponent, Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct ScanGlow {
    pub world_from_clip: Mat4,
    pub eye: Vec4,
    pub from: Vec4,
    pub ring: Vec4,
    pub shape: Vec4,
    pub look: Vec4,
    pub found: [Found; MOST],
}

impl Default for ScanGlow {
    fn default() -> Self {
        Self {
            world_from_clip: Mat4::IDENTITY,
            eye: Vec4::ZERO,
            from: Vec4::ZERO,
            ring: Vec4::ZERO,
            shape: Vec4::ZERO,
            look: Vec4::ZERO,
            found: [Found::default(); MOST],
        }
    }
}

/// Whether the camera's [`ScanGlow`] has anything to draw (a component of its own: the pass skips without reading the
/// uniform).
#[derive(Component, ExtractComponent, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanShows(pub bool);

/// Where the box with the corners `corners` is on the screen (min x, min y, max x, max y, uv), a little wider; the
/// whole screen when it reaches behind the eye.
pub fn screen_rect(clip_from_world: Mat4, corners: [Vec3; 8]) -> Vec4 {
    let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for c in corners {
        let q = clip_from_world * c.extend(1.0);
        if q.w <= 0.05 {
            return Vec4::new(0.0, 0.0, 1.0, 1.0);
        }
        let uv = Vec2::new(q.x / q.w * 0.5 + 0.5, 0.5 - q.y / q.w * 0.5);
        lo = lo.min(uv);
        hi = hi.max(uv);
    }
    let pad = 0.004;
    Vec4::new(lo.x - pad, lo.y - pad, hi.x + pad, hi.y + pad)
}

pub struct ScanGlowPlugin;

impl Plugin for ScanGlowPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<ScanGlow>::default(),
            ExtractComponentPlugin::<ScanShows>::default(),
            UniformComponentPlugin::<ScanGlow>::default(),
        ))
        .add_systems(PostUpdate, readable_depth);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
            .add_systems(
                Core3d,
                scan_pass.in_set(Core3dSystems::EarlyPostProcess).after(super::sketch::SketchPass).before(temporal_anti_alias),
            );
    }
}

/// The pass reads the main pass's depth.
fn readable_depth(mut cameras: Query<&mut Camera3d, Added<ScanGlow>>) {
    for mut c in &mut cameras {
        c.depth_texture_usages.0 |= TextureUsages::TEXTURE_BINDING.bits();
    }
}

// ---------------------------------------------------------------------------------------------- render world

#[derive(Resource)]
struct ScanPipeline {
    layout: BindGroupLayoutDescriptor,
    layout_ms: BindGroupLayoutDescriptor,
    variants: Variants<RenderPipeline, ScanSpecializer>,
}

struct ScanSpecializer {
    layout: BindGroupLayoutDescriptor,
    layout_ms: BindGroupLayoutDescriptor,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy, SpecializerKey)]
struct ScanKey {
    target_format: TextureFormat,
    multisampled: bool,
}

impl Specializer<RenderPipeline> for ScanSpecializer {
    type Key = ScanKey;

    fn specialize(
        &self,
        key: ScanKey,
        descriptor: &mut RenderPipelineDescriptor,
    ) -> Result<Canonical<ScanKey>, BevyError> {
        descriptor.layout = vec![if key.multisampled { self.layout_ms.clone() } else { self.layout.clone() }];
        let fragment = descriptor.fragment_mut()?;
        if key.multisampled {
            fragment.shader_defs.push("MULTISAMPLED".into());
        }
        fragment
            .set_target(0, ColorTargetState { format: key.target_format, blend: None, write_mask: ColorWrites::ALL });
        Ok(key)
    }
}

fn bind_layout(label: &'static str, multisampled: bool) -> BindGroupLayoutDescriptor {
    let screen = texture_2d(TextureSampleType::Float { filterable: true });
    let uniform = uniform_buffer::<ScanGlow>(true);
    let entries = if multisampled {
        BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (screen, uniform, texture_depth_2d_multisampled()))
    } else {
        BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (screen, uniform, texture_depth_2d()))
    };
    BindGroupLayoutDescriptor::new(label, &entries)
}

fn init_pipeline(mut commands: Commands, asset_server: Res<AssetServer>, fullscreen_shader: Res<FullscreenShader>) {
    let layout = bind_layout("scan_glow_bind_group_layout", false);
    let layout_ms = bind_layout("scan_glow_bind_group_layout_ms", true);
    let desc = RenderPipelineDescriptor {
        label: Some("scan_glow_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: asset_server.load(SHADER),
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba16Float,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    };
    let specializer = ScanSpecializer { layout: layout.clone(), layout_ms: layout_ms.clone() };
    commands.insert_resource(ScanPipeline { layout, layout_ms, variants: Variants::new(specializer, desc) });
}

#[derive(Component)]
struct ScanPipelineId(CachedRenderPipelineId, bool);

/// The pipeline is made as soon as the match has the scanner, so the first scan does not wait for it.
fn prepare_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<ScanPipeline>,
    views: Query<(Entity, &ExtractedView, Option<&Msaa>, Has<ScanGlow>)>,
) -> Result<(), BevyError> {
    for (entity, view, msaa, on) in &views {
        if !on {
            commands.entity(entity).remove::<ScanPipelineId>();
            continue;
        }
        let multisampled = msaa.is_some_and(|m| m.samples() > 1);
        let key = ScanKey { target_format: view.target_format, multisampled };
        let id = pipeline.variants.specialize(&pipeline_cache, key)?;
        commands.entity(entity).insert(ScanPipelineId(id, multisampled));
    }
    Ok(())
}

fn scan_pass(
    view: ViewQuery<(&ViewTarget, &ViewDepthTexture, &ScanShows, &DynamicUniformIndex<ScanGlow>, &ScanPipelineId)>,
    pipeline: Res<ScanPipeline>,
    pipeline_cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<ScanGlow>>,
    render_device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let (target, depth, shows, index, id) = view.into_inner();
    if !shows.0 || !depth.texture.usage().contains(TextureUsages::TEXTURE_BINDING) {
        return;
    }
    let (Some(render_pipeline), Some(uniform)) =
        (pipeline_cache.get_render_pipeline(id.0), uniforms.uniforms().binding())
    else {
        return;
    };
    let post = target.post_process_write();
    let layout = if id.1 { &pipeline.layout_ms } else { &pipeline.layout };
    let bind_group = render_device.create_bind_group(
        "scan_glow_bind_group",
        &pipeline_cache.get_bind_group_layout(layout),
        &BindGroupEntries::sequential((post.source, uniform, depth.view())),
    );
    let pass = RenderPassDescriptor {
        label: Some("scan_glow_pass"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: post.destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    };
    let mut render_pass = ctx.command_encoder().begin_render_pass(&pass);
    render_pass.set_pipeline(render_pipeline);
    render_pass.set_bind_group(0, &bind_group, &[index.index()]);
    render_pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_ahead_has_its_place_on_the_screen() {
        let clip = Mat4::perspective_infinite_reverse_rh(1.2, 16.0 / 9.0, 0.1);
        let corners = |z: f32| {
            std::array::from_fn(|i| {
                let s = |b: usize| if i & b != 0 { 0.2 } else { -0.2 };
                Vec3::new(s(1), s(2), z + s(4))
            })
        };
        let r = screen_rect(clip, corners(-5.0));
        assert!(r.x > 0.4 && r.y > 0.4 && r.z < 0.6 && r.w < 0.6, "small, in the middle: {r}");
        assert!((r.x + r.z - 1.0).abs() < 1e-4 && (r.y + r.w - 1.0).abs() < 1e-4);
        assert_eq!(screen_rect(clip, corners(0.0)), Vec4::new(0.0, 0.0, 1.0, 1.0), "the eye is in it");
    }

    /// The shader compiles and validates (naga, as Bevy builds it), with and without MSAA, and its uniform is the size
    /// the game fills.
    #[test]
    fn the_scan_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage,
            ShaderType as St,
        };
        use std::collections::HashMap;
        const STUB: &str = "#define_import_path bevy_core_pipeline::fullscreen_vertex_shader
            struct FullscreenVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }";
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/scan_glow.wgsl");
        let source = std::fs::read_to_string(path).expect("scan_glow.wgsl");
        assert!(source.contains(&format!("const MOST: u32 = {MOST}u;")));
        for multisampled in [false, true] {
            let mut defs: HashMap<String, ShaderDefValue> = HashMap::new();
            if multisampled {
                defs.insert("MULTISAMPLED".into(), ShaderDefValue::Bool(true));
            }
            let mut composer = Composer::default();
            composer
                .add_composable_module(ComposableModuleDescriptor {
                    source: STUB,
                    file_path: "stub.wgsl",
                    language: ShaderLanguage::Wgsl,
                    shader_defs: defs.clone(),
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("stub: {e:?}"));
            let module = composer
                .make_naga_module(NagaModuleDescriptor {
                    source: &source,
                    file_path: "shaders/scan_glow.wgsl",
                    shader_type: St::Wgsl,
                    shader_defs: defs,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
            let mut v =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("multisampled {multisampled}: {e:?}"));
            let size = module.types.iter().find_map(|(_, t)| match &t.inner {
                naga::TypeInner::Struct { span, .. } if t.name.as_deref().is_some_and(|n| n.starts_with("Scan")) => {
                    Some(*span)
                }
                _ => None,
            });
            assert_eq!(size.map(u64::from), Some(ScanGlow::min_size().get()));
        }
    }
}
