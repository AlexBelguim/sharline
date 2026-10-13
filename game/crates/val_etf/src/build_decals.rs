//! Decals and ground paint (art/briefs/showhome_v3_handoff/04_BUILDER_UX.md, section 5). The textures and their
//! catalog are `game/assets/decals/` (`tools/make_decals.py`, local Krea2). A decal lies on the surface it was put
//! on (its normal), turned about it, sized and faded; a GROUND brush is a soft round stamp of a ground material
//! that a held click paints in a stroke. Both are `DecalInstance`s in the map's editable layer, drawn with Bevy's
//! forward-decal quad and shader (which need the camera's depth prepass, added while any decal is in the world) in
//! our own [`MapDecalMaterial`]: depth-tested, so a decal paints only what lies behind its quad (see
//! [`MapDecalExt`]).
use crate::build_editor::EditorState;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::decal::ForwardDecal;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupShaderType, CompareFunction, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy::render::texture::GpuImage;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_sim::build_mode::DecalInstance;

/// A map decal's material (playtest 2026-10-13, DIRECTION_LOG 32: "when i move to close they look like they
/// show/render on my gun and arms"). It is Bevy's forward decal with one change: the quad is depth-tested.
///
/// Bevy's `ForwardDecalMaterialExt` draws its quad with the depth test OFF (`CompareFunction::Always`) and fades it
/// only by how far, along the decal's normal, the surface seen through each pixel is from the quad
/// (`depth_fade_factor`, 0.6 m here). That projection reaches out of the wall as far as into it, so anything within
/// 0.6 m in front of a decal got painted too: the first-person gun and arms (the viewmodel has no camera of its own,
/// it is real geometry 0.1 to 0.9 m ahead of the eye, squeezed only across the view by `render::viewmodel_lens`)
/// as soon as the player came within about a metre of a wall decal, and likewise another player's body or a prop
/// standing at it.
///
/// Here the quad keeps the ordinary reverse-Z depth test (`GreaterEqual`, no depth write): a pixel is painted only
/// where the opaque scene there lies at or behind the quad. The quad floats [`DECAL_LIFT_M`] off its surface, so the
/// surface and its relief up to that height are still painted, faded and parallaxed by Bevy's shader as before, while
/// everything standing in front of the quad hides it, exactly like any other surface would: the viewmodel, players,
/// props. This holds for every decal on every map and every one placed in the build editor, since all of them are
/// drawn here, and it costs nothing (fragments behind the gun are dropped by the depth test before shading). The
/// only thing left within the decal's reach is a sliver of whatever is pushed into the wall itself, within
/// [`DECAL_LIFT_M`] of it.
pub type MapDecalMaterial = ExtendedMaterial<StandardMaterial, MapDecalExt>;

/// See [`MapDecalMaterial`]. Its uniform is laid out as Bevy's forward decal's, whose shader it runs.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
#[uniform(200, MapDecalUniform)]
pub struct MapDecalExt {
    /// How far (m) behind its quad, along its normal, a surface still takes the decal (fading out to there).
    pub depth_fade_factor: f32,
}

/// The shader's `inv_depth_fade_factor` (`bevy_pbr::decal::forward`).
#[derive(Clone, Default, ShaderType)]
pub struct MapDecalUniform {
    pub inv_depth_fade_factor: f32,
}

impl AsBindGroupShaderType<MapDecalUniform> for MapDecalExt {
    fn as_bind_group_shader_type(&self, _images: &RenderAssets<GpuImage>) -> MapDecalUniform {
        MapDecalUniform { inv_depth_fade_factor: 1.0 / self.depth_fade_factor.max(0.001) }
    }
}

impl MaterialExtension for MapDecalExt {
    fn alpha_mode() -> Option<AlphaMode> {
        Some(AlphaMode::Blend)
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        depth_tested_decal(descriptor);
        Ok(())
    }
}

/// The pipeline of a map decal: Bevy's forward-decal shader (`FORWARD_DECAL`), with the depth test kept on
/// (reverse-Z: the quad draws where it is at least as near as the scene) and no depth write.
pub fn depth_tested_decal(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.depth_compare = Some(CompareFunction::GreaterEqual);
        depth.depth_write_enabled = Some(false);
    }
    descriptor.vertex.shader_defs.push("FORWARD_DECAL".into());
    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment.shader_defs.push("FORWARD_DECAL".into());
    }
    if let Some(label) = descriptor.label.as_mut() {
        *label = format!("map_decal_{label}").into();
    }
}

/// How far behind its quad (m, along its normal) a decal still paints: its fade (`depth_fade_factor`).
pub const DECAL_FADE_M: f32 = 0.6;

/// How much of decal `decal` (its [`decal_transform`]) shows on the opaque surface point `scene`, seen from `eye`
/// (0..1, before its texture): the CPU mirror of the GPU rule. Nothing where the pixel's ray misses the quad;
/// nothing where `scene` is nearer the eye than the quad (the depth test: the gun, a player); else Bevy's fade by
/// how far behind the quad `scene` lies along the decal's normal. (The GPU needs no copy of it: the tests do.)
#[cfg(test)]
pub fn decal_coverage(eye: Vec3, decal: &Transform, scene: Vec3) -> f32 {
    let normal = decal.rotation * Vec3::Y;
    let ray = scene - eye;
    let across = ray.dot(normal);
    if across.abs() < 1e-6 {
        return 0.0;
    }
    // Where this pixel's ray crosses the quad's plane, as a share of the way to `scene`.
    let t = (decal.translation - eye).dot(normal) / across;
    if t <= 0.0 {
        return 0.0;
    }
    let local = decal.rotation.inverse() * (eye + ray * t - decal.translation);
    let on_quad = (local.x / decal.scale.x).abs() <= 0.5 && (local.z / decal.scale.z).abs() <= 0.5;
    // The depth test: the quad must be at least as near as the scene (`t` at most the whole way).
    if !on_quad || t > 1.0 + 1e-5 {
        return 0.0;
    }
    let behind = (decal.translation - scene).dot(normal).abs();
    (1.0 - behind / DECAL_FADE_M).clamp(0.0, 1.0)
}

/// One entry of `decals/decals.ron`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DecalSpec {
    pub id: String,
    pub name: String,
    /// "decal" (placed one at a time) or "ground" (a paint brush).
    pub kind: String,
    /// The ground material a brush stands for (`map_materials` names).
    #[serde(default)]
    pub phys: Option<String>,
    /// The default width (metres).
    pub size_m: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct DecalCatalog {
    pub decals: Vec<DecalSpec>,
}

impl DecalCatalog {
    pub fn load() -> Self {
        std::fs::read_to_string(crate::config::assets_root().join("decals/decals.ron"))
            .ok()
            .and_then(|t| ron::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn get(&self, id: &str) -> Option<&DecalSpec> {
        self.decals.iter().find(|d| d.id == id)
    }

    /// A ground brush paints in strokes; a decal is placed once.
    pub fn is_ground(&self, id: &str) -> bool {
        self.get(id).is_some_and(|d| d.kind == "ground")
    }
}

/// The texture of decal `id` under the assets folder.
pub fn texture_path(id: &str) -> String {
    format!("decals/{id}.png")
}

/// How far a decal's quad sits off its surface (metres, along the normal). The click lands on the collision
/// surface, but the drawn surface can be a few centimetres higher (paver bevels, kerb lips, relief), and the quad is
/// depth-tested ([`MapDecalMaterial`]): relief in front of it would hide it. The depth fade blends the gap away. It
/// is also all a decal can reach out of its surface: nothing standing farther off it is ever painted.
pub const DECAL_LIFT_M: f32 = 0.04;

/// Where a decal goes in Bevy: its quad (1 x 1 in local xz, facing local +y) just off the surface, its +y along
/// the surface normal, turned `yaw_deg` about it, `size_m` wide and long and as deep as it is wide (the projection).
pub fn decal_transform(d: &DecalInstance, origin: [f64; 3]) -> Transform {
    let pos = vetf_sim::build_mode::collision::design_to_bevy(d.position, origin).map(|v| v as f32);
    let n = Vec3::new(d.normal[0] as f32, d.normal[2] as f32, -d.normal[1] as f32).normalize_or(Vec3::Y);
    let align = Quat::from_rotation_arc(Vec3::Y, n);
    let depth = (d.size_m[0].min(d.size_m[1]) as f32 * 0.5).clamp(0.2, 1.0);
    Transform::from_translation(Vec3::from_array(pos) + n * DECAL_LIFT_M)
        .with_rotation(align * Quat::from_rotation_y(d.yaw_deg.to_radians() as f32))
        .with_scale(Vec3::new(d.size_m[0] as f32, depth, d.size_m[1] as f32))
}

/// A decal entity drawn for the editable layer, by instance id.
#[derive(Component)]
pub struct DecalId(pub String);

/// Draw the map's decals: from the editor's document while it has one, else from the map as it loaded.
#[allow(clippy::too_many_arguments)]
pub fn render_decals(
    mut commands: Commands,
    server: Res<AssetServer>,
    state: Res<EditorState>,
    preview: Option<Res<crate::showhome_v3::CurrentV3Preview>>,
    mut materials: ResMut<Assets<MapDecalMaterial>>,
    mut cache: Local<HashMap<(String, u8), Handle<MapDecalMaterial>>>,
    mut drawn: Query<(Entity, &DecalId, &mut Transform)>,
    cameras: Query<(Entity, Has<DepthPrepass>), With<crate::render::ViewCamera>>,
    (level, perf): (Option<Res<crate::config::CurrentLevel>>, Option<Res<crate::map_perf::MapPerfData>>),
) {
    // `map_perf` settled scans: with no editor document the decals only change with the map's snapshot, so once
    // every one is drawn there is nothing to redo (only a new camera still needs the depth prepass).
    let settled = crate::map_perf::profile(perf.as_deref(), level.as_deref()).settled_scans;
    if settled
        && state.document().is_none()
        && let Some(p) = preview.as_ref().filter(|p| !p.is_changed())
        && !p.0.placements.decals.is_empty()
        && drawn.iter().count() == p.0.placements.decals.len()
    {
        for (cam, has) in &cameras {
            if !has {
                commands.entity(cam).insert(DepthPrepass);
            }
        }
        return;
    }
    let (decals, origin) = match (state.document(), preview.as_deref()) {
        (Some(doc), _) => (doc.decals.clone(), doc.origin),
        (None, Some(p)) => (p.0.placements.decals.clone(), p.0.origin),
        _ => (vec![], [0.0; 3]),
    };
    let rows: HashMap<&str, &DecalInstance> = decals.iter().map(|d| (d.id.as_str(), d)).collect();
    let mut seen = std::collections::HashSet::new();
    for (e, id, mut t) in &mut drawn {
        match rows.get(id.0.as_str()) {
            Some(d) => {
                let want = decal_transform(d, origin);
                if *t != want {
                    *t = want;
                }
                seen.insert(id.0.clone());
            }
            None => commands.entity(e).despawn(),
        }
    }
    for d in decals.iter().filter(|d| !seen.contains(&d.id)) {
        let alpha = (d.opacity.clamp(0.0, 1.0) * 20.0).round() as u8;
        let material = cache
            .entry((d.decal_id.clone(), alpha))
            .or_insert_with(|| {
                materials.add(MapDecalMaterial {
                    base: StandardMaterial {
                        base_color: Color::srgba(1.0, 1.0, 1.0, alpha as f32 / 20.0),
                        base_color_texture: Some(server.load(texture_path(&d.decal_id))),
                        alpha_mode: AlphaMode::Blend,
                        perceptual_roughness: 0.9,
                        ..default()
                    },
                    extension: MapDecalExt { depth_fade_factor: DECAL_FADE_M },
                })
            })
            .clone();
        commands.spawn((
            ForwardDecal,
            // A decal is paint on a surface: its quad must not cast a shadow (it drew a dark rim).
            NotShadowCaster,
            MeshMaterial3d(material),
            decal_transform(d, origin),
            DecalId(d.id.clone()),
            DespawnOnExit(crate::AppState::InGame),
        ));
    }
    // Forward decals read the depth prepass: keep it on while any decal is in the world.
    if !decals.is_empty() {
        for (cam, has) in &cameras {
            if !has {
                commands.entity(cam).insert(DepthPrepass);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decal(normal: [f64; 3], yaw: f64) -> DecalInstance {
        DecalInstance {
            id: "d".into(),
            decal_id: "oil_stain".into(),
            position: [10.0, 20.0, 1.0],
            yaw_deg: yaw,
            size_m: [2.0, 1.0],
            opacity: 1.0,
            normal,
            mode: "all".into(),
            locked: false,
        }
    }

    #[test]
    fn a_decal_lies_on_its_surface() {
        // On the ground: its quad faces up, at its place, two metres by one.
        let t = decal_transform(&decal([0.0, 0.0, 1.0], 0.0), [0.0; 3]);
        assert!((t.rotation * Vec3::Y).distance(Vec3::Y) < 1e-5);
        assert!(t.translation.distance(Vec3::new(10.0, 1.0 + DECAL_LIFT_M, -20.0)) < 1e-5, "just above it");
        assert_eq!((t.scale.x, t.scale.z), (2.0, 1.0));
        // On a wall facing east: its quad faces east.
        let t = decal_transform(&decal([1.0, 0.0, 0.0], 0.0), [0.0; 3]);
        assert!((t.rotation * Vec3::Y).distance(Vec3::X) < 1e-5);
        assert!((t.translation.x - (10.0 + DECAL_LIFT_M)).abs() < 1e-5, "off the wall, not in it");
        // On a wall facing north (design +y is Bevy -z).
        let t = decal_transform(&decal([0.0, 1.0, 0.0], 30.0), [0.0; 3]);
        assert!((t.rotation * Vec3::Y).distance(Vec3::NEG_Z) < 1e-5, "turning keeps it on the wall");
    }

    /// The pipeline keeps the depth test (reverse-Z) and runs Bevy's forward-decal shader; Bevy's own turns the test
    /// off (`Always`), which is what painted the gun and arms.
    #[test]
    fn a_map_decal_is_depth_tested() {
        use bevy::render::render_resource::{DepthStencilState, FragmentState, TextureFormat};
        let mut d = RenderPipelineDescriptor {
            label: Some("pbr".into()),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Always),
                stencil: default(),
                bias: default(),
            }),
            fragment: Some(FragmentState::default()),
            ..default()
        };
        depth_tested_decal(&mut d);
        let depth = d.depth_stencil.as_ref().unwrap();
        assert_eq!(depth.depth_compare, Some(CompareFunction::GreaterEqual), "nearer wins: the gun hides it");
        assert_eq!(depth.depth_write_enabled, Some(false), "paint writes no depth");
        let def = |defs: &[bevy::shader::ShaderDefVal]| defs.iter().any(|s| *s == "FORWARD_DECAL".into());
        assert!(def(&d.vertex.shader_defs) && def(&d.fragment.as_ref().unwrap().shader_defs));
    }

    /// The playtest case (DIRECTION_LOG 32): walking up to a wall decal on a garage with the gun out. Through every
    /// distance from as close as the capsule lets the eye get, looking at the decal straight and at an angle, from the
    /// hip and aimed, no point of the gun or arms (the viewmodel's reach in view space, through its lens) standing
    /// more than [`DECAL_LIFT_M`] off the wall takes the decal, though Bevy's own decal (depth test off, a 0.6 m reach
    /// both ways) would have painted them; the wall behind it still does.
    #[test]
    fn a_wall_decal_never_paints_the_viewmodel() {
        // A 1.2 m rust streak on a wall facing east (+x) at x = 10.
        let wall = DecalInstance {
            id: "rust".into(),
            decal_id: "rust_streak".into(),
            position: [10.0, 20.0, 1.5],
            yaw_deg: 0.0,
            size_m: [1.2, 1.2],
            opacity: 1.0,
            normal: [1.0, 0.0, 0.0],
            mode: "all".into(),
            locked: false,
        };
        let quad = decal_transform(&wall, [0.0; 3]);
        let on_wall = |p: Vec3| p.x - 10.0;
        let rig = crate::render::ViewmodelRig::default();
        let lens = crate::render::viewmodel_lens(70.0, 60.0);
        // The viewmodel's reach in view space (+X right, +Y up, -Z ahead): the gun's box in gun space through its
        // pose, and the arms from the shoulders to it.
        let gun: Vec<Vec3> = (0..=6)
            .flat_map(|i| (0..=4).flat_map(move |j| (0..=12).map(move |k| (i, j, k))))
            .map(|(i, j, k)| Vec3::new(-0.06 + 0.02 * i as f32, -0.2 + 0.075 * j as f32, -0.9 + 0.1 * k as f32))
            .collect();
        let shoulders = [Vec3::new(0.2, -0.33, 0.06), Vec3::new(-0.14, -0.36, -0.02)];
        let mut painted_before = 0;
        for dist in [0.32, 0.4, 0.6, 0.9, 1.3] {
            for yaw in [0.0f32, 25.0, -40.0] {
                for ads in [0.0, 1.0] {
                    // Facing the wall (-x), turned `yaw`, the eye `dist` off it in front of the decal.
                    let eye = Vec3::new(10.0 + dist, 1.5, -20.0);
                    let view = Transform::from_translation(eye)
                        .with_rotation(Quat::from_rotation_y((90.0 + yaw).to_radians()));
                    let pose = rig.pose(ads);
                    let squeeze = |p: Vec3| Vec3::new(p.x * lens, p.y * lens, p.z);
                    let mut points: Vec<Vec3> = gun.iter().map(|p| squeeze(pose.transform_point(*p))).collect();
                    for s in shoulders {
                        let hand = squeeze(pose.translation);
                        points.extend((0..=8).map(|i| squeeze(s).lerp(hand, i as f32 / 8.0)));
                    }
                    for p in points.into_iter().map(|p| view.transform_point(p)) {
                        let off = on_wall(p);
                        if off <= DECAL_LIFT_M {
                            continue; // inside the wall (hidden by it), or touching it
                        }
                        // Bevy's decal: no depth test, a reach of the fade on either side of the quad.
                        if (off - DECAL_LIFT_M) < DECAL_FADE_M && covers_screen(eye, &quad, p) {
                            painted_before += 1;
                        }
                        assert_eq!(decal_coverage(eye, &quad, p), 0.0, "{dist} m off, yaw {yaw}, ads {ads}: {p}");
                    }
                }
            }
        }
        assert!(painted_before > 50, "the old decal painted the gun here ({painted_before} points)");
        // The wall behind the decal still takes it, near and far.
        for dist in [0.32, 3.0, 20.0] {
            let eye = Vec3::new(10.0 + dist, 1.5, -20.0);
            assert!(decal_coverage(eye, &quad, Vec3::new(10.0, 1.6, -20.1)) > 0.9, "{dist} m off");
        }
        // Wall relief up to the lift too; beyond it nothing.
        let eye = Vec3::new(12.0, 1.5, -20.0);
        assert!(decal_coverage(eye, &quad, Vec3::new(10.03, 1.6, -20.1)) > 0.9);
        assert_eq!(decal_coverage(eye, &quad, Vec3::new(10.1, 1.6, -20.1)), 0.0);
    }

    /// A ground decal under another player: their legs and body stand in front of it and are never painted; the
    /// ground around and under them is.
    #[test]
    fn a_ground_decal_never_paints_a_player() {
        let mut oil = decal([0.0, 0.0, 1.0], 0.0);
        oil.size_m = [3.0, 3.0];
        let quad = decal_transform(&oil, [0.0; 3]);
        let eye = Vec3::new(13.0, 2.6, -20.0);
        // A player standing on it: points round their capsule (radius 0.32) from the shins up.
        for h in [0.1, 0.3, 0.6, 1.0, 1.5] {
            for a in 0..8 {
                let a = a as f32 * std::f32::consts::FRAC_PI_4;
                let p = Vec3::new(10.3 + 0.32 * a.cos(), 1.0 + h, -20.0 + 0.32 * a.sin());
                assert_eq!(decal_coverage(eye, &quad, p), 0.0, "{h} m up");
            }
        }
        assert!(decal_coverage(eye, &quad, Vec3::new(10.5, 1.0, -20.4)) > 0.9, "the ground");
    }

    /// Whether `scene` is seen through the quad of `decal` from `eye` (the decal's footprint on screen).
    fn covers_screen(eye: Vec3, decal: &Transform, scene: Vec3) -> bool {
        let normal = decal.rotation * Vec3::Y;
        let ray = scene - eye;
        let t = (decal.translation - eye).dot(normal) / ray.dot(normal);
        let local = decal.rotation.inverse() * (eye + ray * t - decal.translation);
        t > 0.0 && (local.x / decal.scale.x).abs() <= 0.5 && (local.z / decal.scale.z).abs() <= 0.5
    }

    #[test]
    fn the_catalog_reads_and_knows_its_brushes() {
        let text = r#"(decals: [(id: "oil_stain", name: "OIL STAIN", kind: "decal", phys: None, size_m: 1.6),
            (id: "g_mud", name: "MUD", kind: "ground", phys: Some("dirt"), size_m: 3.0)])"#;
        let c: DecalCatalog = ron::from_str(text).unwrap();
        assert!(c.is_ground("g_mud") && !c.is_ground("oil_stain") && !c.is_ground("nope"));
        assert_eq!(c.get("g_mud").and_then(|d| d.phys.as_deref()), Some("dirt"));
        assert_eq!(texture_path("g_mud"), "decals/g_mud.png");
    }
}
