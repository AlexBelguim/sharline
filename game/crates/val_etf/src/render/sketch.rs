//! The sketch paper: while the robot works a throw out ([`super::throw_line`]) the view camera's picture turns into a
//! cheap, tinted one, as if the processing went to the sums, and the sums drawn on it stay sharp. One fullscreen pass on
//! the view camera, before TAA, and none at all otherwise. The shader is `assets/shaders/sketch.wgsl`, the numbers are
//! `game/assets/data/sketch.ron` (visual only).

use crate::AppState;
use crate::render::ViewCamera;
use bevy::anti_alias::taa::temporal_anti_alias;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::ecs::error::BevyError;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, Canonical,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderStages, ShaderType, Specializer,
    SpecializerKey, TextureFormat, TextureSampleType, Variants,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use serde::Deserialize;

const SHADER: &str = "shaders/sketch.wgsl";
const EMBEDDED: &str = include_str!("../../../../assets/data/sketch.ron");

/// How much brighter than its colour a pen line is drawn: nothing in the world is, so the pass knows it and gives it
/// its own colour back.
pub const PEN: f32 = 64.0;

/// A pen line's colour (linear), for a line that is only drawn while the page is up.
pub fn pen(r: f32, g: f32, b: f32) -> Color {
    Color::linear_rgb(r * PEN, g * PEN, b * PEN)
}

/// `game/assets/data/sketch.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct SketchData {
    pub fade_s: f32,
    pub strength: f32,
    pub block_px: f32,
    pub steps: f32,
    pub colour: f32,
    pub dark: (f32, f32, f32),
    pub light: (f32, f32, f32),
    pub edge: (f32, f32),
    pub edge_strength: f32,
    pub body: f32,
}

impl SketchData {
    fn embedded() -> SketchData {
        ron::from_str(EMBEDDED).expect("game/assets/data/sketch.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    fn load() -> SketchData {
        let path = crate::config::assets_root().join("data").join("sketch.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The shader's uniform, `up` (0..1) of the way in.
    pub fn uniform(&self, up: f32) -> SketchView {
        let up = up.clamp(0.0, 1.0);
        SketchView {
            look: Vec4::new(
                self.strength.clamp(0.0, 1.0) * up * up * (3.0 - 2.0 * up),
                self.block_px.max(1.0),
                self.steps.max(2.0),
                self.colour,
            ),
            dark: Vec4::new(self.dark.0, self.dark.1, self.dark.2, self.edge.0),
            light: Vec4::new(self.light.0, self.light.1, self.light.2, self.edge.1),
            more: Vec4::new(self.edge_strength, self.body, PEN, 0.0),
        }
    }
}

/// Whether the page is wanted (the throw's drawing says so every frame), and how far it is in (0..1).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct SketchPage {
    pub want: bool,
    pub up: f32,
}

/// On the view camera while the page is up: the pass's uniform (see `sketch.wgsl` for the fields).
#[derive(Component, ExtractComponent, Clone, Copy, Debug, PartialEq, ShaderType, Default)]
pub struct SketchView {
    pub look: Vec4,
    pub dark: Vec4,
    pub light: Vec4,
    pub more: Vec4,
}

/// The sketch pass, for what draws over it (`scan_glow.rs`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SketchPass;

pub struct SketchPlugin;

impl Plugin for SketchPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SketchData::load())
            .init_resource::<SketchPage>()
            .add_plugins((
                ExtractComponentPlugin::<SketchView>::default(),
                UniformComponentPlugin::<SketchView>::default(),
            ))
            .add_systems(PostUpdate, sync_sketch)
            .add_systems(OnExit(AppState::InGame), |mut page: ResMut<SketchPage>| *page = default());

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
            .add_systems(
                Core3d,
                sketch_pass
                    .in_set(Core3dSystems::EarlyPostProcess)
                    .in_set(SketchPass)
                    .after(super::ink::InkPass)
                    .before(temporal_anti_alias),
            );
    }
}

/// The page comes in while it is wanted and goes out after; with it fully out the camera has no pass at all.
fn sync_sketch(
    time: Res<Time>,
    data: Res<SketchData>,
    mut page: ResMut<SketchPage>,
    mut cameras: Query<(Entity, Option<&mut SketchView>), With<ViewCamera>>,
    mut commands: Commands,
) {
    let step = time.delta_secs() / data.fade_s.max(1e-3);
    let up = (page.up + if page.want { step } else { -step }).clamp(0.0, 1.0);
    if up != page.up {
        page.up = up;
    }
    for (e, current) in &mut cameras {
        // Still there on the frame it is first wanted: the pen lines are drawn from that frame on.
        let on = page.want || up > 0.0;
        match current {
            Some(mut c) if on => *c = data.uniform(up),
            Some(_) => {
                commands.entity(e).remove::<SketchView>();
            }
            None if on => {
                commands.entity(e).insert(data.uniform(up));
            }
            None => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------- render world

#[derive(Resource)]
struct SketchPipeline {
    layout: BindGroupLayoutDescriptor,
    variants: Variants<RenderPipeline, SketchSpecializer>,
}

struct SketchSpecializer;

#[derive(PartialEq, Eq, Hash, Clone, Copy, SpecializerKey)]
struct SketchKey {
    target_format: TextureFormat,
}

impl Specializer<RenderPipeline> for SketchSpecializer {
    type Key = SketchKey;

    fn specialize(
        &self,
        key: SketchKey,
        descriptor: &mut RenderPipelineDescriptor,
    ) -> Result<Canonical<SketchKey>, BevyError> {
        let target = ColorTargetState { format: key.target_format, blend: None, write_mask: ColorWrites::ALL };
        descriptor.fragment_mut()?.set_target(0, target);
        Ok(key)
    }
}

fn init_pipeline(mut commands: Commands, assets: Res<AssetServer>, fullscreen_shader: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "sketch_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (texture_2d(TextureSampleType::Float { filterable: true }), uniform_buffer::<SketchView>(true)),
        ),
    );
    let desc = RenderPipelineDescriptor {
        label: Some("sketch_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: assets.load(SHADER),
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba16Float,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    };
    commands.insert_resource(SketchPipeline { layout, variants: Variants::new(SketchSpecializer, desc) });
}

#[derive(Component)]
struct SketchPipelineId(CachedRenderPipelineId);

/// Every camera's pipeline is made ready whether or not the page is up, so the first throw does not wait for it.
fn prepare_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<SketchPipeline>,
    views: Query<(Entity, &ExtractedView), With<ViewTarget>>,
) -> Result<(), BevyError> {
    for (entity, view) in &views {
        let id = pipeline.variants.specialize(&pipeline_cache, SketchKey { target_format: view.target_format })?;
        commands.entity(entity).insert(SketchPipelineId(id));
    }
    Ok(())
}

fn sketch_pass(
    view: ViewQuery<(&ViewTarget, &DynamicUniformIndex<SketchView>, &SketchPipelineId, &SketchView)>,
    pipeline: Res<SketchPipeline>,
    pipeline_cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<SketchView>>,
    render_device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let (target, index, id, _) = view.into_inner();
    let (Some(render_pipeline), Some(uniform)) =
        (pipeline_cache.get_render_pipeline(id.0), uniforms.uniforms().binding())
    else {
        return;
    };
    let post = target.post_process_write();
    let bind_group = render_device.create_bind_group(
        "sketch_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipeline.layout),
        &BindGroupEntries::sequential((post.source, uniform)),
    );
    let pass = RenderPassDescriptor {
        label: Some("sketch_pass"),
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
    fn the_data_file_parses_and_the_page_fades() {
        let d = SketchData::embedded();
        assert!(d.edge.0 < d.edge.1 && d.steps >= 2.0 && d.body >= 1.0, "players stay clear");
        assert_eq!(d.uniform(0.0).look.x, 0.0);
        assert_eq!(d.uniform(1.0).look.x, d.strength);
        assert!(d.uniform(0.5).look.x < d.strength);
    }

    /// The camera carries the pass only while the page is up.
    #[test]
    fn no_page_no_pass() {
        let mut app = App::new();
        app.insert_resource(SketchData::embedded())
            .insert_resource(SketchPage { want: true, up: 0.0 })
            .init_resource::<Time>()
            .add_systems(Update, sync_sketch);
        let cam = app.world_mut().spawn(ViewCamera).id();
        let run = |app: &mut App, s: f32| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(s));
            app.update();
        };
        run(&mut app, 0.0);
        assert!(app.world().get::<SketchView>(cam).is_some());
        run(&mut app, 1.0);
        assert_eq!(app.world().resource::<SketchPage>().up, 1.0);
        app.world_mut().resource_mut::<SketchPage>().want = false;
        run(&mut app, 1.0);
        assert!(app.world().get::<SketchView>(cam).is_none());
    }

    /// The shader compiles and validates (naga, as Bevy builds it), against a stand-in for the fullscreen vertex output.
    #[test]
    fn the_sketch_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderLanguage, ShaderType,
        };
        const STUB: &str = "#define_import_path bevy_core_pipeline::fullscreen_vertex_shader
            struct FullscreenVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }";
        let mut composer = Composer::default();
        composer
            .add_composable_module(ComposableModuleDescriptor {
                source: STUB,
                file_path: "stub.wgsl",
                language: ShaderLanguage::Wgsl,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("stub: {e:?}"));
        let module = composer
            .make_naga_module(NagaModuleDescriptor {
                source: include_str!("../../../../assets/shaders/sketch.wgsl"),
                file_path: "shaders/sketch.wgsl",
                shader_type: ShaderType::Wgsl,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
        let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
        v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    }
}
