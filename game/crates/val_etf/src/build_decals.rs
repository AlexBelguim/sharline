//! Decals and ground paint (art/briefs/showhome_v3_handoff/04_BUILDER_UX.md, section 5). The textures and their
//! catalog are `game/assets/decals/` (`tools/make_decals.py`, local Krea2). A decal lies on the surface it was put
//! on (its normal), turned about it, sized and faded; a GROUND brush is a soft round stamp of a ground material
//! that a held click paints in a stroke. Both are `DecalInstance`s in the map's editable layer, drawn with Bevy's
//! forward decals (which need the camera's depth prepass, added while any decal is in the world).
use crate::build_editor::EditorState;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::light::NotShadowCaster;
use bevy::pbr::decal::{ForwardDecal, ForwardDecalMaterial, ForwardDecalMaterialExt};
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_sim::build_mode::DecalInstance;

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
/// surface, but the drawn surface can be a few centimetres higher (paver bevels, kerb lips, relief), and a quad
/// below it is hidden by the depth test: the decal showed as cut-off slivers. The depth fade blends the gap away.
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
    mut materials: ResMut<Assets<ForwardDecalMaterial<StandardMaterial>>>,
    mut cache: Local<HashMap<(String, u8), Handle<ForwardDecalMaterial<StandardMaterial>>>>,
    mut drawn: Query<(Entity, &DecalId, &mut Transform)>,
    cameras: Query<(Entity, Has<DepthPrepass>), With<crate::render::ViewCamera>>,
) {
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
                materials.add(ForwardDecalMaterial {
                    base: StandardMaterial {
                        base_color: Color::srgba(1.0, 1.0, 1.0, alpha as f32 / 20.0),
                        base_color_texture: Some(server.load(texture_path(&d.decal_id))),
                        alpha_mode: AlphaMode::Blend,
                        perceptual_roughness: 0.9,
                        ..default()
                    },
                    extension: ForwardDecalMaterialExt { depth_fade_factor: 0.6 },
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
