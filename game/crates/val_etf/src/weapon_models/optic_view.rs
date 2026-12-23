//! What the eye sees in a sight (DIRECTION_LOG 84).
//!
//! A holographic sight's mark ([`ReticleMaterial`], `shaders/reticle.wgsl`) is collimated: the sight's `_Reticle` node
//! is a pane as large as its window, and the shader draws the mark on it at infinity along the gun's own axis. So it
//! stays on the target when the gun shifts under the eye, as a real one does, and its lines are a set number of
//! pixels wide at every resolution.
//!
//! Fully aimed through a magnified scope, one full-screen picture ([`ScopeMaterial`], `shaders/scope_view.wgsl`) goes
//! over the zoomed view: a clear window with a fine reticle, the eyepiece round it, and beyond that the world and the
//! gun out of focus. Those come from a small second camera ([`SurroundCamera`]) that looks the same way unzoomed; the
//! gun is on a layer only that camera sees while the scope is up. The thermal sight keeps its own screen
//! (`super::reticle`). Numbers in `weapon_models.ron` (`reticles`, `scope_view`).

use super::{Scope, WeaponModels, scoped};
use crate::AppState;
use crate::client::LocalControl;
use crate::render::{SmoothedAds, UpdateCameraSet, ViewCamera, Viewmodel, ViewmodelLens, ViewmodelRig};
use crate::settings::Settings;
use bevy::app::Propagate;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Exposure, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{Material, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::ColorGrading;
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;
use lightyear::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_net::{PlayerWeapon, Vitals};

/// The render layer the gun is on while a scope is up: only the surround camera sees it.
const SURROUND_LAYER: usize = 29;
/// The surround camera's near plane is the view camera's; it draws before every window camera.
const SURROUND_ORDER: isize = -20;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((MaterialPlugin::<ReticleMaterial>::default(), UiMaterialPlugin::<ScopeMaterial>::default()))
        .init_resource::<Reticles>()
        .add_systems(Update, dress_reticles)
        .add_systems(OnEnter(AppState::InGame), spawn_scope_picture)
        .add_systems(
            Update,
            (attach_surround, drive_scope_picture).chain().after(UpdateCameraSet).run_if(in_state(AppState::InGame)),
        );
}

// ---------------------------------------------------------------------------------------------- data

/// A collimated reticle (`weapon_models.ron` `reticles`), for the optic `part`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ReticleLook {
    pub part: String,
    /// Linear RGB, and how bright it glows (above 1 the bloom catches it).
    pub color: [f32; 3],
    pub brightness: f32,
    /// How much of the background the lines cover, so they read on a bright wall (0: light only).
    pub cover: f32,
    /// Sizes in the view, degrees across (`ring_deg` 0: a plain dot).
    pub ring_deg: f32,
    pub dot_deg: f32,
    pub tick_deg: f32,
    /// Least widths on screen, pixels.
    pub line_px: f32,
    pub dot_px: f32,
    /// A soft halo of light round the lines: its strength and reach.
    pub glow: f32,
    pub glow_deg: f32,
    /// How grainy the laser light is (0: even).
    pub speckle: f32,
}

/// The view through a magnified scope (`weapon_models.ron` `scope_view`). Sizes are shares of the screen's height.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScopeViewLook {
    /// Sights seen with their housing round the window, instead of the plain eyepiece.
    pub frames: Vec<ScopeFrame>,
    /// The clear window's and the eyepiece's diameters.
    pub window: f32,
    pub tube: f32,
    /// How soft the eyepiece's edges are, and the window's dark rim.
    pub soft: f32,
    pub vignette: f32,
    /// The blur's radius beyond the eyepiece.
    pub blur: f32,
    /// Seconds the picture takes to clear when the scope comes up.
    pub open_s: f32,
    /// Whether the second camera draws the world round the eyepiece, its picture's height in pixels, its zoom and
    /// its brightness.
    pub surround: bool,
    pub surround_px: u32,
    pub surround_zoom: f32,
    pub surround_dim: f32,
    /// One step of the reticle, its line width in pixels and the strength of the pale edge that lifts it off a dark
    /// background.
    pub pitch: f32,
    pub line_px: f32,
    pub halo: f32,
    /// The lit centre: linear RGB and strength.
    pub lit: [f32; 3],
    pub lit_strength: f32,
    /// How far the eyepiece lags a turn of the view (per radian a second), and at most.
    pub drift: f32,
    pub drift_max: f32,
}

/// A sight's housing as the eye sees it, drawn round the aimed view: a picture (3:2, as tall as the screen, clear in
/// the window; `build_optics2.py --frames`) and the window's share of its height.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScopeFrame {
    pub scope: Scope,
    pub picture: String,
    pub window: f32,
}

// ---------------------------------------------------------------------------------------------- the holo's mark

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq, Reflect)]
pub struct ReticleUniform {
    pub color: Vec4,
    pub shape: Vec4,
    pub look: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct ReticleMaterial {
    #[uniform(0)]
    pub u: ReticleUniform,
}

impl Material for ReticleMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/reticle.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// After the glass it sits behind.
    fn depth_bias(&self) -> f32 {
        1.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

impl ReticleLook {
    pub fn uniform(&self) -> ReticleUniform {
        let half = |deg: f32| (deg * 0.5).to_radians().tan();
        let c = Vec3::from(self.color) * self.brightness;
        ReticleUniform {
            color: c.extend(self.cover),
            shape: Vec4::new(
                half(self.ring_deg),
                half(self.dot_deg),
                half(self.tick_deg * 2.0),
                half(self.glow_deg * 2.0),
            ),
            look: Vec4::new(self.line_px, self.dot_px, self.glow, self.speckle),
        }
    }
}

/// A sight's reticle pane, waiting for its material (put on by `super::dress`).
#[derive(Component, Debug, Clone)]
pub(super) struct CollimatedReticle(pub ReticleLook);

/// The marks' materials by optic, shared by every instance.
#[derive(Resource, Default)]
struct Reticles(HashMap<String, Handle<ReticleMaterial>>);

fn dress_reticles(
    mut commands: Commands,
    panes: Query<(Entity, &CollimatedReticle)>,
    mut made: ResMut<Reticles>,
    mut materials: ResMut<Assets<ReticleMaterial>>,
) {
    for (e, CollimatedReticle(look)) in &panes {
        let material = made
            .0
            .entry(look.part.clone())
            .or_insert_with(|| materials.add(ReticleMaterial { u: look.uniform() }))
            .clone();
        commands
            .entity(e)
            .remove::<(CollimatedReticle, MeshMaterial3d<StandardMaterial>)>()
            .insert(MeshMaterial3d(material));
    }
}

// ---------------------------------------------------------------------------------------------- the scope picture

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq, Reflect)]
pub struct ScopeUniform {
    pub tube: Vec4,
    pub view: Vec4,
    pub reticle: Vec4,
    pub lit: Vec4,
    pub surround: Vec4,
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct ScopeMaterial {
    #[uniform(0)]
    pub u: ScopeUniform,
    #[texture(1)]
    #[sampler(2)]
    pub surround: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub digits: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub frame: Handle<Image>,
}

impl UiMaterial for ScopeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/scope_view.wgsl".into()
    }
}

impl ScopeViewLook {
    /// The picture's numbers for `scope`, `open` of the way clear (0..1) with the eyepiece `drift` off centre.
    pub fn uniform(&self, scope: Scope, open: f32, drift: Vec2) -> ScopeUniform {
        let kind = match scope {
            Scope::Rifle => 1.0,
            Scope::Variable => 2.0,
            Scope::Duplex => 3.0,
            Scope::Prism | Scope::Thermal => 0.0,
        };
        let frame = self.frame(scope).map_or(0.0, |f| f.window * 0.5);
        let [r, g, b] = self.lit;
        ScopeUniform {
            tube: Vec4::new(self.window * 0.5, self.tube * 0.5, self.soft, self.vignette),
            view: Vec4::new(drift.x, drift.y, self.blur, open.clamp(0.0, 1.0)),
            reticle: Vec4::new(kind, self.pitch, self.line_px, self.halo),
            lit: Vec4::new(r, g, b, self.lit_strength),
            surround: Vec4::new(if self.surround { self.surround_dim } else { 0.0 }, frame, 0.0, 0.0),
        }
    }

    pub fn frame(&self, scope: Scope) -> Option<&ScopeFrame> {
        self.frames.iter().find(|f| f.scope == scope)
    }

    /// Where the eyepiece goes for a view turning at `rate` (radians a second, right and up): it lags behind.
    pub fn lag(&self, rate: Vec2) -> Vec2 {
        (Vec2::new(-rate.x, rate.y) * self.drift).clamp_length_max(self.drift_max)
    }
}

/// The full-screen scope picture.
#[derive(Component)]
struct ScopePicture {
    /// The housings' pictures (`ScopeViewLook::frames`), kept loaded.
    frames: Vec<Handle<Image>>,
}

/// The camera that draws what is round the eyepiece, a child of the view camera.
#[derive(Component)]
struct SurroundCamera;

/// The gun while the scope's surround shows it.
#[derive(Component)]
struct OnSurround;

/// How far the picture has cleared, where the eyepiece is, and the last frame's view angles.
#[derive(Default)]
struct ScopeMotion {
    open: f32,
    drift: Vec2,
    view: Option<Vec2>,
}

fn surround_size(look: &ScopeViewLook, window: Option<&Window>) -> UVec2 {
    let aspect = window.map_or(16.0 / 9.0, |w| w.width() / w.height().max(1.0)).clamp(0.5, 4.0);
    let h = look.surround_px.clamp(64, 1080);
    UVec2::new((h as f32 * aspect).round() as u32, h)
}

fn surround_image(size: UVec2) -> Image {
    let mut image = Image::new_fill(
        bevy::render::render_resource::Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image
}

fn spawn_scope_picture(
    mut commands: Commands,
    models: Res<WeaponModels>,
    server: Res<AssetServer>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ScopeMaterial>>,
) {
    let look = &models.data.scope_view;
    let surround = images.add(surround_image(surround_size(look, window.iter().next())));
    let frames: Vec<Handle<Image>> = look.frames.iter().map(|f| server.load(f.picture.clone())).collect();
    commands.spawn((
        ScopePicture { frames: frames.clone() },
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        MaterialNode(materials.add(ScopeMaterial {
            u: look.uniform(Scope::Rifle, 0.0, Vec2::ZERO),
            surround,
            digits: server.load("ui/optics/digits.png"),
            frame: frames.first().cloned().unwrap_or_default(),
        })),
        Visibility::Hidden,
        GlobalZIndex(-10),
        DespawnOnExit(AppState::InGame),
        Pickable::IGNORE,
    ));
}

/// Gives a new view camera its surround camera, and keeps that one's picture the same as the view's: fog, exposure,
/// tone and grading follow the map and the settings.
#[allow(clippy::type_complexity)]
fn attach_surround(
    mut commands: Commands,
    models: Res<WeaponModels>,
    pictures: Query<&MaterialNode<ScopeMaterial>, With<ScopePicture>>,
    materials: Res<Assets<ScopeMaterial>>,
    views: Query<
        (
            Entity,
            &Camera,
            &Projection,
            Option<Ref<DistanceFog>>,
            Option<Ref<Exposure>>,
            Option<Ref<Tonemapping>>,
            Option<Ref<ColorGrading>>,
        ),
        With<ViewCamera>,
    >,
    surrounds: Query<(Entity, &ChildOf), With<SurroundCamera>>,
) {
    if !models.data.scope_view.surround {
        return;
    }
    let Some(image) = pictures.iter().next().and_then(|m| materials.get(&m.0)).map(|m| m.surround.clone()) else {
        return;
    };
    for (view, camera, projection, fog, exposure, tone, grading) in &views {
        let own = surrounds.iter().find(|(_, p)| p.parent() == view).map(|(e, _)| e);
        let new = own.is_none();
        let e = own.unwrap_or_else(|| {
            commands
                .spawn((
                    Name::new("scope surround camera"),
                    SurroundCamera,
                    Camera3d::default(),
                    Camera { order: SURROUND_ORDER, is_active: false, clear_color: camera.clear_color, ..default() },
                    RenderTarget::Image(image.clone().into()),
                    projection.clone(),
                    Msaa::Off,
                    RenderLayers::from_layers(&[0, SURROUND_LAYER]),
                    Transform::default(),
                    ChildOf(view),
                ))
                .id()
        });
        let mut c = commands.entity(e);
        if let Some(v) = fog.filter(|v| new || v.is_changed()) {
            c.insert((*v).clone());
        }
        if let Some(v) = exposure.filter(|v| new || v.is_changed()) {
            c.insert(*v);
        }
        if let Some(v) = tone.filter(|v| new || v.is_changed()) {
            c.insert(*v);
        }
        if let Some(v) = grading.filter(|v| new || v.is_changed()) {
            c.insert((*v).clone());
        }
    }
}

/// Shows the scope picture while a magnified scope is up, and what is round it: the surround camera on, unzoomed, and
/// the gun back in view on its layer (`render::update_camera` hides it from the zoomed view).
#[allow(clippy::type_complexity)]
fn drive_scope_picture(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    ads: Res<SmoothedAds>,
    rig: Res<ViewmodelRig>,
    models: Res<WeaponModels>,
    control: Res<LocalControl>,
    settings: Res<Settings>,
    mode: (
        Res<crate::config::Cli>,
        Option<Res<crate::build_editor::EditorActive>>,
        Option<Res<crate::royale::RoyaleCam>>,
    ),
    me: Query<(&PlayerWeapon, &Vitals), With<Controlled>>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ScopeMaterial>>,
    mut picture: Query<(&MaterialNode<ScopeMaterial>, &ScopePicture, &mut Visibility), Without<Viewmodel>>,
    mut cameras: Query<(&mut Camera, &mut Projection), With<SurroundCamera>>,
    mut lens: Query<&mut Transform, With<ViewmodelLens>>,
    mut guns: Query<(Entity, &mut Visibility, Has<OnSurround>), With<Viewmodel>>,
    mut motion: Local<ScopeMotion>,
) {
    let look = &models.data.scope_view;
    let (cli, editor, royale) = mode;
    let own_view = cli.camera.is_none() && !editor.is_some_and(|e| e.0) && !royale.is_some_and(|r| r.0.is_some());
    let up = own_view
        && me.iter().next().is_some_and(|(_, v)| !v.health.dead)
        && scoped(&rig, ads.at(fixed.overstep_fraction()));
    let scope = rig.scope.filter(|s| up && *s != Scope::Thermal);

    let dt = time.delta_secs();
    let view = Vec2::new(control.yaw, control.pitch);
    let turned = motion.view.map_or(Vec2::ZERO, |last| view - last);
    motion.view = Some(view);
    match scope {
        Some(_) => {
            motion.open = (motion.open + dt / look.open_s.max(1e-3)).min(1.0);
            // yaw grows to the left
            let rate = if dt > 0.0 { Vec2::new(-turned.x, turned.y) / dt } else { Vec2::ZERO };
            let k = 1.0 - (-dt * 14.0).exp();
            motion.drift = motion.drift.lerp(look.lag(rate), k);
        }
        None => (motion.open, motion.drift) = (0.0, Vec2::ZERO),
    }

    for (node, pictures, mut vis) in &mut picture {
        vis.set_if_neq(if scope.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(scope) = scope {
            let u = look.uniform(scope, motion.open, motion.drift);
            // the housing's picture, when this scope has one
            let frame = look.frames.iter().position(|f| f.scope == scope).and_then(|i| pictures.frames.get(i));
            if materials.get(&node.0).is_some_and(|m| m.u != u || frame.is_some_and(|f| *f != m.frame))
                && let Some(mut m) = materials.get_mut(&node.0)
            {
                m.u = u;
                if let Some(f) = frame {
                    m.frame = f.clone();
                }
            }
        }
    }

    let surround = scope.is_some() && look.surround;
    let fov = crate::render::camera_fov(&settings.mouse, look.surround_zoom, 1.0);
    for (mut camera, mut projection) in &mut cameras {
        if camera.is_active != surround {
            camera.is_active = surround;
        }
        if surround && let Projection::Perspective(p) = &mut *projection {
            p.fov = fov.to_radians();
        }
    }
    for (gun, mut vis, on) in &mut guns {
        if surround {
            *vis = Visibility::Inherited;
        }
        if surround && !on {
            commands.entity(gun).insert((OnSurround, Propagate(RenderLayers::layer(SURROUND_LAYER))));
        } else if !surround && on {
            commands.entity(gun).remove::<(OnSurround, Propagate<RenderLayers>)>();
        }
    }
    if surround {
        for mut t in &mut lens {
            let k = crate::render::viewmodel_lens(fov, settings.mouse.viewmodel_fov);
            t.scale = Vec3::new(k, k, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ModelData;
    use super::*;

    /// A holographic sight's mark: a small ring with a dot much smaller than it, in lines a pixel or two wide, the
    /// dot never wide enough to cover a head at the range it is used at.
    #[test]
    fn the_holo_mark_is_fine() {
        let m = ModelData::embedded();
        let r = m.reticles.iter().find(|r| r.part == "optic_holo").expect("the holo has a collimated mark");
        assert!((0.5..=2.0).contains(&r.line_px), "{}", r.line_px);
        assert!(r.dot_px <= 4.0 && r.dot_px > r.line_px);
        assert!(r.ring_deg > 10.0 * r.dot_deg);
        for dot in ["optic_reddot", "optic_pistol_dot"] {
            let d = m.reticles.iter().find(|r| r.part == dot).expect("the dots are collimated too");
            assert!(d.ring_deg == 0.0 && d.dot_px <= 5.0 && d.dot_deg <= 0.2, "{dot}: a plain small dot");
        }
        let u = r.uniform();
        assert!((u.shape.x - (r.ring_deg * 0.5).to_radians().tan()).abs() < 1e-6);
        for r in &m.reticles {
            assert!(m.part(&r.part).is_some(), "{} is no optic", r.part);
        }
    }

    #[test]
    fn the_scope_picture_fits_the_screen() {
        let v = ModelData::embedded().scope_view.clone();
        assert!(v.window < v.tube && v.tube < 1.0, "the world shows round the eyepiece");
        assert!(v.line_px <= 1.5, "fine lines");
        assert!(v.pitch * 10.0 < v.window * 0.5, "ten steps fit in the window");
        let (rifle, prism) = (v.uniform(Scope::Rifle, 1.0, Vec2::ZERO), v.uniform(Scope::Prism, 2.0, Vec2::ZERO));
        assert_eq!((rifle.reticle.x, prism.reticle.x, prism.view.w), (1.0, 0.0, 1.0));
        assert!(v.lag(Vec2::splat(100.0)).length() <= v.drift_max + 1e-6);
        for f in &v.frames {
            assert!(f.window < 0.8 && v.pitch * 10.0 < f.window * 0.5 + 0.05, "{:?}", f.scope);
            assert_eq!(v.uniform(f.scope, 1.0, Vec2::ZERO).surround.y, f.window * 0.5);
            let path = format!("{}/../../assets/{}", env!("CARGO_MANIFEST_DIR"), f.picture);
            assert!(std::path::Path::new(&path).exists(), "{path}");
        }
        assert_eq!(rifle.surround.y, 0.0, "the rifle scopes keep the plain eyepiece");
        assert_eq!(surround_size(&v, None).y, v.surround_px);
        assert_eq!(ScopeViewLook { surround: false, ..v.clone() }.uniform(Scope::Rifle, 1.0, Vec2::ZERO).surround.x, 0.0);
    }

    /// Both shaders compile and validate (naga, as Bevy builds them), with Bevy's imports stood in for by stubs.
    #[test]
    fn the_sight_shaders_compile() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        let stubs = [
            "#define_import_path bevy_pbr::forward_io
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) @interpolate(flat) instance_index: u32,
            };",
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { world_position: vec3<f32> };
            @group(0) @binding(0) var<uniform> view: View;",
            "#define_import_path bevy_pbr::mesh_functions
            fn get_world_from_local(i: u32) -> mat4x4<f32> { return mat4x4<f32>(vec4<f32>(1.0), vec4<f32>(1.0), vec4<f32>(1.0), vec4<f32>(f32(i))); }",
            "#define_import_path bevy_ui::ui_vertex_output
            struct UiVertexOutput {
                @location(0) uv: vec2<f32>,
                @location(1) border_widths: vec4<f32>,
                @location(2) border_radius: vec4<f32>,
                @location(3) @interpolate(flat) size: vec2<f32>,
                @builtin(position) position: vec4<f32>,
            };",
        ];
        for file in ["reticle.wgsl", "scope_view.wgsl"] {
            let mut composer = Composer::default();
            for source in stubs {
                let added = composer.add_composable_module(ComposableModuleDescriptor {
                    source,
                    file_path: "stub.wgsl",
                    language: ShaderLanguage::Wgsl,
                    ..Default::default()
                });
                if let Err(e) = added {
                    panic!("{}", e.emit_to_string(&composer));
                }
            }
            let path = format!("{}/../../assets/shaders/{file}", env!("CARGO_MANIFEST_DIR"));
            let source = std::fs::read_to_string(&path).expect(file);
            let module = composer
                .make_naga_module(NagaModuleDescriptor {
                    source: &source,
                    file_path: file,
                    shader_type: ShaderType::Wgsl,
                    shader_defs: [("MATERIAL_BIND_GROUP".to_string(), ShaderDefValue::UInt(3))].into(),
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("{file}: {}", e.emit_to_string(&composer)));
            let mut v =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        }
    }
}
