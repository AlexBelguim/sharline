//! Berth 1 finish study. The simulation owns the solids. Keep drawing
//! the original kit until the replacement scene and its textures are ready.
use super::*;
use bevy::world_serialization::WorldInstanceReady;
use vetf_sim::maps::harbour_yard::{HarbourArt, OpeningKind, Piece, Role};

pub(super) const SCENE: &str = "maps/harbour_front/berth_one.glb";

// West and south corner, width, length and height in the builder's frame.
// If someone moves any of these in the layout, keep the stock yard intact.
const SLOTS: [(Role, [f32; 5]); 9] = [
    (Role::Bollard, [5.7, 60.8, 0.6, 0.6, 0.6]),
    (Role::Forklift, [11.6, 55.35, 2.5, 1.3, 2.1]),
    (Role::ForkLoad, [14.1, 55.35, 1.2, 1.3, 1.35]),
    (Role::Bollard, [13.7, 60.8, 0.6, 0.6, 0.6]),
    (Role::Bollard, [21.7, 60.8, 0.6, 0.6, 0.6]),
    (Role::Bollard, [29.7, 60.8, 0.6, 0.6, 0.6]),
    (Role::Containers { along_x: false }, [16.0, 52.0, 2.44, 6.06, 2.6]),
    (Role::Barrier, [24.0, 57.0, 4.0, 0.6, 0.9]),
    (Role::Pallets, [30.0, 52.5, 2.0, 2.0, 1.4]),
];

pub(super) fn separate(yard: &mut HarbourArt) -> Option<ArtMesh> {
    // The thin cladding uses the existing shell, sill and door frame.
    // Refuse to cover an opening if the layout has been revised.
    for (kind, lo, hi) in [
        (OpeningKind::Door, [8.875, 54., 0.], [9.125, 55.5, 2.2]),
        (OpeningKind::Window, [4., 51.875, 1.], [7., 52.125, 2.1]),
    ] {
        let min = to_bevy(Vec3::new(lo[0], hi[1], lo[2]));
        let max = to_bevy(Vec3::new(hi[0], lo[1], hi[2]));
        if !yard
            .openings
            .iter()
            .any(|o| o.kind == kind && o.min.abs_diff_eq(min, 0.001) && o.max.abs_diff_eq(max, 0.001))
        {
            warn!("Berth 1 gatehouse changed. Keeping the original kit.");
            return None;
        }
    }
    let mut matched = Vec::new();
    for (role, [x, y, w, l, h]) in SLOTS {
        let fits = |p: &Piece| {
            p.role == role
                && p.min.abs_diff_eq(to_bevy(Vec3::new(x, y + l, 0.0)), 0.001)
                && p.max.abs_diff_eq(to_bevy(Vec3::new(x + w, y, h)), 0.001)
        };
        let Some(i) = yard.pieces.iter().position(fits) else {
            warn!("Berth 1 layout changed at {x},{y}. Keeping the original kit.");
            return None;
        };
        matched.push(i);
    }
    matched.sort_unstable();
    let mut fallback = ArtMesh::default();
    for i in matched.into_iter().rev() {
        kit::piece(&mut fallback, &yard.pieces.remove(i));
    }
    Some(fallback)
}

/// Retain the kit until the replacement mesh and all its textures are ready.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    cel: CelUniform,
    root: Entity,
    original: ArtMesh,
    scene: &'static str,
) {
    let fallback = commands
        .spawn((Name::new("Original harbour kit"), Transform::default(), Visibility::Inherited, ChildOf(root)))
        .id();
    for (paint, mesh) in original.into_meshes() {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material(paint, cel))),
            ChildOf(fallback),
        ));
    }
    commands
        .spawn((
            Name::new(scene),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(scene))),
            Transform::default(),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .observe(move |_: On<WorldInstanceReady>, mut commands: Commands| {
            commands.entity(fallback).try_despawn();
        });
}

pub(super) fn reflections(commands: &mut Commands, server: &AssetServer, root: Entity) {
    // The daylight capture is shared with the receiver. Keep the influence
    // inside this apron and fade to the ordinary sky at the perimeter.
    commands.spawn((
        Name::new("Berth 1 | reflected sky"),
        bevy::light::LightProbe { falloff: Vec3::splat(0.18) },
        EnvironmentMapLight {
            diffuse_map: server.load("models/house/quay_diffuse.ktx2"),
            specular_map: server.load("models/house/quay_specular.ktx2"),
            intensity: 1650.0,
            ..default()
        },
        bevy::light::ParallaxCorrection::None,
        Transform::from_xyz(18.75, 0.7, -56.5).with_scale(Vec3::new(37.5, 6.0, 13.0)),
        ChildOf(root),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn west_apron_only_replaces_the_matching_solids() {
        let (_, mut art) = vetf_map_harbour_front::build_art();
        let initial = art.yard.pieces.len();
        let mut changed = art.yard.clone();
        changed.openings.clear();
        assert!(separate(&mut changed).is_none());
        assert_eq!(changed.pieces, art.yard.pieces);
        let fallback = separate(&mut art.yard).expect("Berth 1 no longer fits the yard");
        assert!(fallback.triangles() > 0);
        assert_eq!(art.yard.pieces.len(), initial - SLOTS.len());
        let remaining = art.yard.pieces.clone();
        assert!(separate(&mut art.yard).is_none());
        assert_eq!(art.yard.pieces, remaining);
    }
}
