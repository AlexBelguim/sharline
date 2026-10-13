//! The circle in the world (DIRECTION_LOG 40: "a visible circle wall in the world"): a tall see-through cylinder at
//! the circle's edge, hazard bands drifting up it, fading out with height; and a red vignette on the screen while you
//! stand outside it. Cheap: one open cylinder mesh (unlit, alpha-blended, both faces), scaled to the circle every
//! frame, its bands tiled to keep their size as it shrinks.

use crate::AppState;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::{ColorStop, RadialGradient, RadialGradientShape, UiPosition};
use lightyear::prelude::Controlled;
use vetf_net::*;

pub(super) fn build(app: &mut App) {
    app.add_systems(OnEnter(AppState::InGame), (spawn_wall, spawn_tint))
        .add_systems(Update, (update_wall, update_tint).run_if(in_state(AppState::InGame)));
}

/// How tall the wall stands (m), from a little under the lowest ground.
const WALL_HEIGHT_M: f32 = 700.0;
const WALL_BASE_Y: f32 = -60.0;
/// One hazard band's size on the wall (m).
const BAND_M: f32 = 28.0;

#[derive(Component)]
struct CircleWall;

#[derive(Component)]
struct OutsideTint;

/// An open cylinder of radius 1 from y 0 to 1, `n` sides, its vertex colours fading out with height (the wall's
/// alpha), u around once and v up once.
pub fn wall_mesh(n: u32) -> Mesh {
    // Rings up the wall: (height share, alpha).
    let rings = [(0.0, 0.95), (0.03, 0.85), (0.12, 0.55), (0.4, 0.22), (1.0, 0.0)];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        for (h, alpha) in rings {
            positions.push([c, h, s]);
            normals.push([c, 0.0, s]);
            uvs.push([i as f32 / n as f32, 1.0 - h]);
            colors.push([1.0, 1.0, 1.0, alpha]);
        }
    }
    let per = rings.len() as u32;
    let mut indices = Vec::new();
    for i in 0..n {
        for k in 0..per - 1 {
            let a = i * per + k;
            let b = (i + 1) * per + k;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

/// The bands: diagonal stripes, bright and dim, tiling both ways.
fn band_image() -> Image {
    let size = 64u32;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let d = (x + y) % size;
            let band = d < size / 2;
            let edge = (d as i32 - (size / 2) as i32).abs() < 2 || d < 2;
            let (rgb, a) = if edge {
                ([255u8, 220, 200], 255u8)
            } else if band {
                ([255, 92, 70], 220)
            } else {
                ([200, 40, 40], 110)
            };
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

fn spawn_wall(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.55, 0.45, 0.9),
        base_color_texture: Some(images.add(band_image())),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Name::new("Circle wall"),
        CircleWall,
        Mesh3d(meshes.add(wall_mesh(192))),
        MeshMaterial3d(material),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
        DespawnOnExit(AppState::InGame),
    ));
}

/// The wall stands at the circle's edge from the drop on; its bands keep their size and drift up.
fn update_wall(
    time: Res<Time>,
    matches: Query<&MatchState>,
    states: Query<&RoyaleState>,
    mut walls: Query<(&mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), With<CircleWall>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let circle = matches
        .iter()
        .next()
        .filter(|m| m.mode.is_royale() && m.phase != MatchPhase::Lobby)
        .and(states.iter().next())
        .filter(|s| matches!(s.stage, RoyaleStage::Drop | RoyaleStage::Fight | RoyaleStage::Over))
        .map(|s| s.circle.now)
        .filter(|c| c.radius > 0.5);
    for (mut t, mut vis, mat) in &mut walls {
        let Some(c) = circle else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        t.translation = Vec3::new(c.centre.x, WALL_BASE_Y, c.centre.y);
        t.scale = Vec3::new(c.radius, WALL_HEIGHT_M, c.radius);
        if let Some(mut m) = materials.get_mut(&mat.0) {
            let around = (std::f32::consts::TAU * c.radius / BAND_M).round().max(1.0);
            let up = WALL_HEIGHT_M / BAND_M;
            m.uv_transform = Affine2::from_scale_angle_translation(
                Vec2::new(around, up),
                0.0,
                Vec2::new(0.0, (time.elapsed_secs() * 0.04).fract()),
            );
        }
    }
}

fn spawn_tint(mut commands: Commands) {
    let red = |a: f32| Color::srgba(0.85, 0.08, 0.06, a);
    commands.spawn((
        OutsideTint,
        DespawnOnExit(AppState::InGame),
        GlobalZIndex(4),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        BackgroundGradient::from(RadialGradient::new(
            UiPosition::CENTER,
            RadialGradientShape::FarthestCorner,
            vec![ColorStop::new(red(0.0), percent(45)), ColorStop::new(red(0.45), percent(100))],
        )),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

/// The red edge on the screen while you stand outside the circle.
fn update_tint(
    states: Query<&RoyaleState>,
    me: Query<(&PlayerMove, &Vitals), With<Controlled>>,
    mut tints: Query<&mut Visibility, With<OutsideTint>>,
) {
    let outside = states.iter().next().zip(me.iter().next()).is_some_and(|(s, (mv, v))| {
        !v.health.dead && super::hud::warning_text(s, Vec2::new(mv.0.pos.x, mv.0.pos.z)).is_some()
    });
    for mut vis in &mut tints {
        vis.set_if_neq(if outside { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wall is a closed ring of quads, solid at the foot and clear at the top.
    #[test]
    fn the_wall_mesh_rings_the_circle_and_fades_up() {
        let m = wall_mesh(32);
        let pos = m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        assert_eq!(pos.len(), 33 * 5);
        assert!(pos.iter().all(|p| ((p[0] * p[0] + p[2] * p[2]).sqrt() - 1.0).abs() < 1e-5), "radius 1");
        assert!(pos.iter().all(|p| (0.0..=1.0).contains(&p[1])));
        let Some(Indices::U32(idx)) = m.indices() else { panic!("u32 indices") };
        assert_eq!(idx.len(), 32 * 4 * 6);
        let first = pos[0];
        let last = pos[32 * 5];
        assert!((first[0] - last[0]).abs() < 1e-5 && (first[2] - last[2]).abs() < 1e-5, "closed");
    }
}
