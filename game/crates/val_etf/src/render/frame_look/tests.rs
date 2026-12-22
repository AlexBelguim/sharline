use super::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::image::{CompressedImageFormats, ImageType};
use std::collections::HashSet;

fn data() -> FrameLookData {
    FrameLookData::embedded()
}

/// Every robot frame's own body model (`frames.ron`; Rain, the placeholder and fallback, is not one).
fn robot_models() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for f in &vetf_sim::GameData::embedded().frames.frames {
        if f.model != super::super::rain::FALLBACK_MODEL && !out.contains(&f.model) {
            out.push(f.model.clone());
        }
    }
    out
}

/// The robot frames go flat; Rain (a placeholder kept as she is, DIRECTION_LOG 20 and 24) never does.
#[test]
fn the_robots_go_flat_and_rain_stays_as_she_is() {
    let d = data();
    let mut want = robot_models();
    want.sort();
    let mut have: Vec<String> = d.models.iter().chain(&d.painted).cloned().collect();
    have.sort();
    assert_eq!(have, want, "frame_look.ron `models` and `painted` list every robot frame's body between them, once");
    for model in &d.painted {
        assert!(!d.flat_model(TextureStyle::Flat, model) && !d.flat_model(TextureStyle::Vibrant, model));
    }
    let rain = super::super::rain::FALLBACK_MODEL;
    assert!(!d.flat_model(TextureStyle::Flat, rain) && !d.flat_model(TextureStyle::Vibrant, rain));
    assert!(d.flat_model(TextureStyle::Vibrant, "sc2") && !d.flat_model(TextureStyle::Original, "sc2"));
    for part in [Part::Body, Part::Arms] {
        let path = crate::config::assets_root().join(flat_path(rain, part));
        assert!(!path.exists(), "{} should not exist: Rain keeps her own look", path.display());
    }
}

/// The data file parses as the built-in copy, the flat look is the default style's, and ORIGINAL keeps the old one.
#[test]
fn the_data_file_parses_with_sane_numbers() {
    let path = crate::config::assets_root().join("data/frame_look.ron");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let d: FrameLookData = ron::from_str(&text).expect("frame_look.ron parses");
    assert_eq!(d, data());
    assert!(d.flat(TextureStyle::Vibrant) && d.flat(TextureStyle::Flat), "the default style shows the frames flat");
    assert!(!d.flat(TextureStyle::Original), "ORIGINAL keeps the baked textures");
    assert!((0.089..=1.0).contains(&d.roughness) && (0.0..=1.0).contains(&d.reflectance));
    assert!((0.0..=4.0).contains(&d.glow) && d.glow > 0.0, "the visors still glow");
    assert!((0.0..=1.0).contains(&d.band_strength) && d.band_strength > 0.0, "the bodies band like the maps");
    assert!((0.0..=1.0).contains(&d.shadow_lift));
}

/// The bodies band like the maps (same band width, tints and sun), with their own strength and lift and no darkening
/// toward the ground.
#[test]
fn the_bodies_band_like_the_maps() {
    let maps = HarbourArtData::embedded().cel.uniform();
    let d = data();
    let u = d.cel(&maps);
    assert_eq!(u.bands.x, maps.bands.x);
    assert_eq!((u.bands.z, u.bands.w), (d.band_strength, d.shadow_lift));
    assert_eq!((u.warm, u.cool), (maps.warm, maps.cool));
    assert_eq!(u.ground.x, 0.0, "no contact darkening on a body");
    assert_eq!(u.ground.w, maps.ground.w);
    assert_eq!(CelUniform::default().bands.z, 0.0, "the default uniform is plain lighting (ORIGINAL)");
}

/// The flat material drops the baked maps, keeps the glow (and how exposure treats it) and the model's sidedness.
#[test]
fn the_flat_material_drops_the_baked_maps_and_keeps_the_glow() {
    let mut images = Assets::<Image>::default();
    let (baked_img, flat) = (images.add(Image::default()), images.add(Image::default()));
    let baked = StandardMaterial {
        base_color_texture: Some(baked_img.clone()),
        normal_map_texture: Some(baked_img.clone()),
        metallic_roughness_texture: Some(baked_img.clone()),
        occlusion_texture: Some(baked_img.clone()),
        emissive_texture: Some(baked_img.clone()),
        emissive: LinearRgba::new(2.5, 2.5, 2.5, 0.25),
        metallic: 0.45,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let d = FrameLookData { glow: 2.0, ..data() };
    let m = d.flat_material(&baked, flat.clone());
    assert_eq!(m.base_color_texture, Some(flat));
    assert!(m.normal_map_texture.is_none() && m.metallic_roughness_texture.is_none() && m.occlusion_texture.is_none());
    assert_eq!(m.emissive_texture, Some(baked_img), "the visor's glow map stays");
    assert_eq!(m.emissive, LinearRgba::new(5.0, 5.0, 5.0, 0.25));
    assert_eq!((m.metallic, m.perceptual_roughness, m.reflectance), (0.0, d.roughness, d.reflectance));
    assert!(m.double_sided && m.cull_mode.is_none());
}

/// Each flat model has its flat textures (body and first-person arms): square, a power of two, a handful of flat
/// colours (a palette, not a painting) and none of them black (DIRECTION_LOG 46).
#[test]
fn every_model_has_flat_textures_in_a_few_colours_and_no_black() {
    for model in data().models {
        for part in [Part::Body, Part::Arms] {
            let rel = flat_path(&model, part);
            let path = crate::config::assets_root().join(&rel);
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e} (tools/frames_flat/make_flat.py)", path.display()));
            let img = Image::from_buffer(
                &bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::Default,
                RenderAssetUsages::default(),
            )
            .unwrap_or_else(|e| panic!("{rel}: {e}"));
            let (w, h) = (img.width(), img.height());
            assert!(w == h && w.is_power_of_two() && (256..=2048).contains(&w), "{rel}: {w} x {h}");
            assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb, "{rel}");
            let px = img.data.as_ref().expect("pixels");
            let colours: HashSet<[u8; 3]> = px.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect();
            assert!((2..=16).contains(&colours.len()), "{rel}: {} colours", colours.len());
            for c in &colours {
                assert!(c.iter().copied().max().unwrap() >= 34, "{rel}: {c:?} is close to black");
            }
        }
    }
}

/// The arms swap to the flat body material while the style wants it, and back to their own glTF material with
/// ORIGINAL; the gun in the hand (not skinned) is left alone.
#[test]
fn the_arms_go_flat_and_back() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<BodyMaterial>>()
        .init_resource::<Assets<Image>>()
        .insert_resource(FrameLook { data: data(), cel: data().cel(&HarbourArtData::embedded().cel.uniform()) })
        .insert_resource(Settings::default());
    let flat = app.world_mut().resource_mut::<Assets<Image>>().add(Image::default());
    let mut textures = FlatTextures::default();
    textures.0.insert(flat_path("sc2", Part::Arms), Flat::Ready(flat.clone()));
    textures.0.insert(flat_path("rain", Part::Arms), Flat::Ready(flat.clone()));
    app.insert_resource(textures);
    let baked = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
    let root = app.world_mut().spawn(FpArms { model: "sc2".into() }).id();
    let arm = app.world_mut().spawn((SkinnedMesh::default(), MeshMaterial3d(baked.clone()), ChildOf(root))).id();
    let gun = app.world_mut().spawn((MeshMaterial3d(baked.clone()), ChildOf(root))).id();
    // Rain's arms keep their own material even with a flat texture at hand
    let rain_root = app.world_mut().spawn(FpArms { model: "rain".into() }).id();
    let rain_arm = app.world_mut().spawn((SkinnedMesh::default(), MeshMaterial3d(baked.clone()), ChildOf(rain_root))).id();

    app.world_mut().run_system_once(dress_fp_arms).unwrap();
    let w = app.world();
    assert!(w.get::<MeshMaterial3d<StandardMaterial>>(arm).is_none(), "the arm wears the flat material");
    let body = w.get::<MeshMaterial3d<BodyMaterial>>(arm).expect("a body material").0.clone();
    let m = w.resource::<Assets<BodyMaterial>>().get(&body).unwrap();
    assert_eq!(m.base.base_color_texture, Some(flat));
    assert!(m.extension.cel.bands.z > 0.0, "banded");
    assert_eq!(m.extension.rim.color.w, 0.0, "no ally glow on our own arms");
    assert_eq!(w.get::<MeshMaterial3d<StandardMaterial>>(gun).map(|m| m.0.clone()), Some(baked.clone()));
    assert_eq!(w.get::<MeshMaterial3d<StandardMaterial>>(rain_arm).map(|m| m.0.clone()), Some(baked.clone()));

    app.world_mut().resource_mut::<Settings>().video.texture_style = TextureStyle::Original;
    app.world_mut().run_system_once(dress_fp_arms).unwrap();
    let w = app.world();
    assert!(w.get::<MeshMaterial3d<BodyMaterial>>(arm).is_none());
    assert_eq!(w.get::<MeshMaterial3d<StandardMaterial>>(arm).map(|m| m.0.clone()), Some(baked), "its own back");
    // and flat again, on the same material
    app.world_mut().resource_mut::<Settings>().video.texture_style = TextureStyle::Flat;
    app.world_mut().run_system_once(dress_fp_arms).unwrap();
    assert_eq!(app.world().get::<MeshMaterial3d<BodyMaterial>>(arm).map(|m| m.0.clone()), Some(body));
}

/// ally_rim.wgsl compiles and validates (naga, as Bevy builds it), with Bevy's PBR imports stood in for by stubs of
/// the same names and shapes.
#[test]
fn the_body_shader_compiles() {
    use naga_oil::compose::{
        ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
    };
    let stubs = [
        (
            "forward_io.wgsl",
            "#define_import_path bevy_pbr::forward_io
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) world_normal: vec3<f32>,
            };
            struct FragmentOutput { @location(0) color: vec4<f32> };",
        ),
        (
            "mesh_view_bindings.wgsl",
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { exposure: f32 };
            @group(0) @binding(0) var<uniform> view: View;",
        ),
        (
            "pbr_types.wgsl",
            "#define_import_path bevy_pbr::pbr_types
            struct StandardMaterial { base_color: vec4<f32>, emissive: vec4<f32> };
            struct PbrInput { material: StandardMaterial, N: vec3<f32>, V: vec3<f32> };",
        ),
        (
            "pbr_fragment.wgsl",
            "#define_import_path bevy_pbr::pbr_fragment
            #import bevy_pbr::{pbr_types::{PbrInput, StandardMaterial}, forward_io::VertexOutput}
            fn pbr_input_from_standard_material(in: VertexOutput, is_front: bool) -> PbrInput {
                return PbrInput(StandardMaterial(vec4<f32>(1.0), vec4<f32>(0.0)), in.world_normal, vec3<f32>(0.0, 0.0, 1.0));
            }",
        ),
        (
            "pbr_functions.wgsl",
            "#define_import_path bevy_pbr::pbr_functions
            #import bevy_pbr::pbr_types::{PbrInput, StandardMaterial}
            fn alpha_discard(m: StandardMaterial, c: vec4<f32>) -> vec4<f32> { return c; }
            fn apply_pbr_lighting(p: PbrInput) -> vec4<f32> { return p.material.base_color + p.material.emissive; }
            fn main_pass_post_lighting_processing(p: PbrInput, c: vec4<f32>) -> vec4<f32> { return c; }",
        ),
    ];
    let mut composer = Composer::default();
    for (path, source) in stubs {
        let added = composer.add_composable_module(ComposableModuleDescriptor {
            source,
            file_path: path,
            language: ShaderLanguage::Wgsl,
            ..Default::default()
        });
        if let Err(e) = added {
            panic!("{path}: {}", e.emit_to_string(&composer));
        }
    }
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/ally_rim.wgsl"))
        .expect("ally_rim.wgsl");
    let module = composer
        .make_naga_module(NagaModuleDescriptor {
            source: &source,
            file_path: "shaders/ally_rim.wgsl",
            shader_type: ShaderType::Wgsl,
            shader_defs: [("MATERIAL_BIND_GROUP".to_string(), ShaderDefValue::UInt(2))].into(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
    let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(module.entry_points.iter().any(|e| e.name == "fragment"));
}
