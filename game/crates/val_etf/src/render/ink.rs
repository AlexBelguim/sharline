//! INK OUTLINES (Settings > VIDEO, the STYLIZED OUTLINES switch; a style test after the ink-and-cel mocks in
//! `art/mocks/vibes`): a fullscreen pass on the view camera that draws dark lines where the depth bends (silhouettes and
//! creases) and, close to the camera, where the colour jumps. Lines thin out with distance.
//!
//! It reads the depth prepass (the switch asks `video.rs` for one) and runs in early post-processing, before TAA, so
//! TAA smooths the lines with the rest of the frame. The shader is `assets/shaders/ink.wgsl`; the numbers are
//! `game/assets/data/ink.ron` (visual only).

use crate::render::ViewCamera;
use crate::settings::Settings;
use bevy::anti_alias::taa::temporal_anti_alias;
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::ecs::error::BevyError;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{
    sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, Canonical,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, ShaderType, Specializer, SpecializerKey, TextureFormat, TextureSampleType, Variants,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, Msaa, ViewTarget};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use serde::Deserialize;

const SHADER: &str = "shaders/ink.wgsl";
const EMBEDDED: &str = include_str!("../../../../assets/data/ink.ron");

/// `game/assets/data/ink.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct InkData {
    pub colour: (f32, f32, f32),
    pub strength: f32,
    pub width_px: f32,
    pub depth_edge: (f32, f32),
    pub colour_edge: (f32, f32),
    pub colour_strength: f32,
    pub colour_fade_m: (f32, f32),
    pub fade_m: (f32, f32),
    pub far_strength: f32,
    pub viewmodel_m: f32,
    pub viewmodel_width: f32,
}

impl InkData {
    fn embedded() -> InkData {
        ron::from_str(EMBEDDED).expect("game/assets/data/ink.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> InkData {
        let path = crate::config::assets_root().join("data").join("ink.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The shader's uniform for a camera whose near plane is `near` (m).
    pub fn uniform(&self, near: f32) -> InkOutline {
        let (r, g, b) = self.colour;
        InkOutline {
            colour: Vec4::new(r, g, b, self.strength.clamp(0.0, 1.0)),
            depth: Vec4::new(near.max(1e-4), self.width_px.max(0.5), self.depth_edge.0, self.depth_edge.1),
            tint: Vec4::new(self.colour_edge.0, self.colour_edge.1, self.colour_strength.max(0.0), self.colour_fade_m.1),
            fade: Vec4::new(self.fade_m.0, self.fade_m.1, self.far_strength.clamp(0.0, 1.0), self.colour_fade_m.0),
            near_view: Vec4::new(self.viewmodel_m, self.viewmodel_width.max(0.1), 0.0, 0.0),
        }
    }
}

/// On the view camera while INK OUTLINES is on: the pass's uniform (see `ink.wgsl` for the fields).
#[derive(Component, ExtractComponent, Clone, Copy, Debug, PartialEq, ShaderType, Default)]
pub struct InkOutline {
    pub colour: Vec4,
    pub depth: Vec4,
    pub tint: Vec4,
    pub fade: Vec4,
    pub near_view: Vec4,
}

/// The ink pass, for what draws over it (`scan_glow.rs`).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InkSet;

pub struct InkPlugin;

impl Plugin for InkPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InkData::load())
            .add_plugins((ExtractComponentPlugin::<InkOutline>::default(), UniformComponentPlugin::<InkOutline>::default()))
            .add_systems(PostUpdate, sync_ink);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
            .add_systems(
                Core3d,
                ink_pass.in_set(InkSet).in_set(Core3dSystems::EarlyPostProcess).before(temporal_anti_alias),
            );
    }
}

/// The switch puts the pass on the view camera, or takes it off.
fn sync_ink(
    settings: Option<Res<Settings>>,
    data: Res<InkData>,
    mut cameras: Query<(Entity, &Projection, Option<&mut InkOutline>), With<ViewCamera>>,
    mut commands: Commands,
) {
    let on = settings.is_some_and(|s| s.video.outlines);
    for (e, projection, current) in &mut cameras {
        if !on {
            if current.is_some() {
                commands.entity(e).remove::<InkOutline>();
            }
            continue;
        }
        let near = match projection {
            Projection::Perspective(p) => p.near,
            _ => 0.1,
        };
        let want = data.uniform(near);
        match current {
            Some(mut c) if *c != want => *c = want,
            Some(_) => {}
            None => {
                commands.entity(e).insert(want);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- render world

#[derive(Resource)]
struct InkPipeline {
    layout: BindGroupLayoutDescriptor,
    layout_ms: BindGroupLayoutDescriptor,
    sampler: Sampler,
    variants: Variants<RenderPipeline, InkSpecializer>,
}

struct InkSpecializer {
    layout: BindGroupLayoutDescriptor,
    layout_ms: BindGroupLayoutDescriptor,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy, SpecializerKey)]
struct InkKey {
    target_format: TextureFormat,
    multisampled: bool,
}

impl Specializer<RenderPipeline> for InkSpecializer {
    type Key = InkKey;

    fn specialize(&self, key: InkKey, descriptor: &mut RenderPipelineDescriptor) -> Result<Canonical<InkKey>, BevyError> {
        descriptor.layout = vec![if key.multisampled { self.layout_ms.clone() } else { self.layout.clone() }];
        let fragment = descriptor.fragment_mut()?;
        if key.multisampled {
            fragment.shader_defs.push("MULTISAMPLED".into());
        }
        fragment.set_target(0, ColorTargetState { format: key.target_format, blend: None, write_mask: ColorWrites::ALL });
        Ok(key)
    }
}

fn bind_layout(label: &'static str, multisampled: bool) -> BindGroupLayoutDescriptor {
    let screen = texture_2d(TextureSampleType::Float { filterable: true });
    let filter = sampler(SamplerBindingType::Filtering);
    let uniform = uniform_buffer::<InkOutline>(true);
    let entries = if multisampled {
        BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (screen, filter, uniform, texture_depth_2d_multisampled()))
    } else {
        BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (screen, filter, uniform, texture_depth_2d()))
    };
    BindGroupLayoutDescriptor::new(label, &entries)
}

fn init_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
) {
    let layout = bind_layout("ink_bind_group_layout", false);
    let layout_ms = bind_layout("ink_bind_group_layout_ms", true);
    let desc = RenderPipelineDescriptor {
        label: Some("ink_pipeline".into()),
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
    let specializer = InkSpecializer { layout: layout.clone(), layout_ms: layout_ms.clone() };
    commands.insert_resource(InkPipeline {
        layout,
        layout_ms,
        sampler: render_device.create_sampler(&SamplerDescriptor::default()),
        variants: Variants::new(specializer, desc),
    });
}

#[derive(Component)]
struct InkPipelineId(CachedRenderPipelineId, bool);

fn prepare_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<InkPipeline>,
    views: Query<(Entity, &ExtractedView, Option<&Msaa>, Has<InkOutline>)>,
) -> Result<(), BevyError> {
    for (entity, view, msaa, on) in &views {
        if !on {
            commands.entity(entity).remove::<InkPipelineId>();
            continue;
        }
        let multisampled = msaa.is_some_and(|m| m.samples() > 1);
        let key = InkKey { target_format: view.target_format, multisampled };
        let id = pipeline.variants.specialize(&pipeline_cache, key)?;
        commands.entity(entity).insert(InkPipelineId(id, multisampled));
    }
    Ok(())
}

fn ink_pass(
    view: ViewQuery<(&ViewTarget, &ViewPrepassTextures, &DynamicUniformIndex<InkOutline>, &InkPipelineId)>,
    pipeline: Res<InkPipeline>,
    pipeline_cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<InkOutline>>,
    render_device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let (target, prepass, index, id) = view.into_inner();
    let Some(render_pipeline) = pipeline_cache.get_render_pipeline(id.0) else {
        return;
    };
    let (Some(depth), Some(uniform)) = (prepass.depth_view(), uniforms.uniforms().binding()) else {
        return;
    };
    // The depth texture changes from frame to frame, so the bind group is made each frame (one per view).
    let post = target.post_process_write();
    let layout = if id.1 { &pipeline.layout_ms } else { &pipeline.layout };
    let bind_group = render_device.create_bind_group(
        "ink_bind_group",
        &pipeline_cache.get_bind_group_layout(layout),
        &BindGroupEntries::sequential((post.source, &pipeline.sampler, uniform, depth)),
    );
    let pass = RenderPassDescriptor {
        label: Some("ink_pass"),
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
    fn the_data_file_parses_and_keeps_lines_off_pure_black() {
        let d = InkData::embedded();
        let (r, g, b) = d.colour;
        assert!(r + g + b > 0.0, "DIRECTION_LOG 46: no black");
        assert!(d.depth_edge.0 < d.depth_edge.1 && d.colour_edge.0 < d.colour_edge.1);
        assert!(d.fade_m.0 < d.fade_m.1 && d.colour_fade_m.0 < d.colour_fade_m.1);
    }

    /// The shader compiles and validates (naga, as Bevy builds it), with and without MSAA, against a stand-in for
    /// Bevy's fullscreen vertex output.
    #[test]
    fn the_ink_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        use std::collections::HashMap;
        const STUB: &str = "#define_import_path bevy_core_pipeline::fullscreen_vertex_shader
            struct FullscreenVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }";
        let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/ink.wgsl"))
            .expect("ink.wgsl");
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
                    file_path: "shaders/ink.wgsl",
                    shader_type: ShaderType::Wgsl,
                    shader_defs: defs,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
            let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("multisampled {multisampled}: {e:?}"));
        }
    }

    #[test]
    fn the_uniform_carries_the_near_plane_and_clamps_odd_values() {
        let mut d = InkData::embedded();
        d.strength = 3.0;
        d.width_px = 0.0;
        let u = d.uniform(0.05);
        assert_eq!(u.depth.x, 0.05);
        assert_eq!(u.colour.w, 1.0);
        assert!(u.depth.y >= 0.5);
    }
}
