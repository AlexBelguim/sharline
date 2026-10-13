//! The fjord range's night (DIRECTION_LOG 35, 36; `design/maps/range/FJORD_RANGE.md` section 4): its lamps and its
//! animated aurora, from `assets/data/fjord_range.ron`. The rest of its look is the shared systems': the art kit
//! (`showhome_kit`, from `vetf_sim::maps::fjord_range::preview`), the painted night sky and the deep polar night
//! (`lighting.ron`), the lit interiors (`interiors.ron`).
//!
//! - **Lamps**: unshadowed point and spot lights (the planet glow is the only shadow caster). Each is given as the
//!   illuminance it makes at a distance straight ahead; [`Lamp::lumens`] turns that into Bevy's lumens, which spread a
//!   spot's power like a point light's (I = lm / 4π).
//! - **Aurora**: a few curtain bands on a sphere round the camera (following it, so they hang at the sky's distance
//!   inside the far plane, behind every cliff and mountain), additive, unlit and without fog. Their curtain texture
//!   slides along each band and their brightness breathes: two material changes a band each frame, no extra pass.
//! - **Far plane**: the art kit's mountains stand up to 2 km out (DIRECTION_LOG 37), so on this map the view camera
//!   culls at `camera_far_m` instead of the default 1 km (Bevy's projection is reverse-Z and infinite: the far plane
//!   only culls), and puts it back on other maps.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use serde::Deserialize;

pub struct FjordPlugin;

impl Plugin for FjordPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FjordData::load())
            .add_systems(OnEnter(AppState::InGame), spawn_night)
            .add_systems(Update, (follow_camera, animate_aurora, view_far).run_if(in_state(AppState::InGame)));
    }
}

// ---------------------------------------------------------------------------------------------- data

/// `assets/data/fjord_range.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FjordData {
    /// The view camera's far plane on this map (m): past the far mountains.
    pub camera_far_m: f32,
    pub lamps: Vec<Lamp>,
    pub aurora: AuroraSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum LampKind {
    Point,
    Spot,
}

/// One lamp, in the design frame (metres, x east, y north, z up).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamp {
    pub kind: LampKind,
    pub pos: (f32, f32, f32),
    /// Where a spot points (ignored for a point light).
    pub aim: (f32, f32, f32),
    /// It lights `lux` at `at_m` metres straight ahead.
    pub lux: f32,
    pub at_m: f32,
    /// Linear RGB.
    pub color: (f32, f32, f32),
    pub range_m: f32,
    pub outer_deg: f32,
    pub inner_deg: f32,
}

impl Lamp {
    /// Bevy's luminous power for the lamp: its intensity (lux times distance squared, in candela) over the sphere.
    pub fn lumens(&self) -> f32 {
        self.lux * self.at_m * self.at_m * 4.0 * std::f32::consts::PI
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuroraSpec {
    pub radius_m: f32,
    pub texture: String,
    pub bands: Vec<AuroraBand>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuroraBand {
    /// From and to, clockwise from north (degrees; the second may pass 360).
    pub azimuth_deg: (f32, f32),
    pub foot_deg: f32,
    pub height_deg: f32,
    pub wave_deg: f32,
    pub waves: f32,
    pub repeats: f32,
    pub scroll_per_s: f32,
    pub brightness: f32,
    pub color: (f32, f32, f32),
    pub pulse: f32,
    pub pulse_s: f32,
}

const EMBEDDED: &str = include_str!("../../../assets/data/fjord_range.ron");

impl FjordData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        d.problem().map_or(Ok(d), Err)
    }

    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/fjord_range.ron is valid")
    }

    /// The data folder's copy (tunable without a rebuild), else the built-in one.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("fjord_range.ron");
        match std::fs::read_to_string(&path).map(|t| Self::parse(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    fn problem(&self) -> Option<String> {
        let finite = |v: (f32, f32, f32)| v.0.is_finite() && v.1.is_finite() && v.2.is_finite();
        for (i, l) in self.lamps.iter().enumerate() {
            let ok = finite(l.pos)
                && finite(l.aim)
                && l.lux > 0.0
                && l.at_m > 0.0
                && l.range_m > 0.0
                && [l.color.0, l.color.1, l.color.2].iter().all(|c| (0.0..=1.0).contains(c))
                && (l.kind == LampKind::Point
                    || (0.0 < l.inner_deg && l.inner_deg <= l.outer_deg && l.outer_deg < 90.0 && l.pos != l.aim));
            if !ok {
                return Some(format!("lamp {i} is out of range: {l:?}"));
            }
        }
        if !(1000.0..=5000.0).contains(&self.camera_far_m) {
            return Some(format!("camera_far_m {} is out of range (1000..5000)", self.camera_far_m));
        }
        let a = &self.aurora;
        if !(100.0..self.camera_far_m - 10.0).contains(&a.radius_m) {
            return Some("the aurora must sit inside the camera's far plane".into());
        }
        for b in &a.bands {
            let ok = b.azimuth_deg.1 > b.azimuth_deg.0
                && b.foot_deg - b.wave_deg > 5.0
                && b.foot_deg + b.height_deg + b.wave_deg < 85.0
                && b.repeats > 0.0
                && b.pulse_s > 0.0
                && (0.0..1.0).contains(&b.pulse)
                && b.brightness >= 0.0;
            if !ok {
                return Some(format!("aurora band out of range: {b:?}"));
            }
        }
        None
    }
}

/// A design point (x east, y north, z up) in Bevy's frame.
fn design(p: (f32, f32, f32)) -> Vec3 {
    Vec3::new(p.0, p.2, -p.1)
}

/// A sky direction (azimuth clockwise from north, elevation above the horizon, degrees) in Bevy's frame.
pub fn sky_dir(azimuth_deg: f32, elevation_deg: f32) -> Vec3 {
    let (a, e) = (azimuth_deg.to_radians(), elevation_deg.to_radians());
    Vec3::new(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos())
}

// ---------------------------------------------------------------------------------------------- spawning

/// The aurora's root: it follows the view camera.
#[derive(Component)]
struct AuroraRoot;

/// A band's animation: its material and spec.
#[derive(Component)]
struct AuroraBandAnim {
    material: Handle<StandardMaterial>,
    band: AuroraBand,
}

/// A fjord lamp (for tests and the census).
#[derive(Component)]
pub struct FjordLamp;

fn spawn_night(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    data: Res<FjordData>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !crate::showhome_v3::is_fjord(&level.name) {
        return;
    }
    for lamp in &data.lamps {
        let color = Color::linear_rgb(lamp.color.0, lamp.color.1, lamp.color.2);
        let pos = design(lamp.pos);
        let mut e = commands.spawn((FjordLamp, Name::new("fjord lamp"), DespawnOnExit(AppState::InGame)));
        match lamp.kind {
            LampKind::Point => {
                e.insert((
                    PointLight {
                        color,
                        intensity: lamp.lumens(),
                        range: lamp.range_m,
                        radius: 0.1,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(pos),
                ));
            }
            LampKind::Spot => {
                e.insert((
                    SpotLight {
                        color,
                        intensity: lamp.lumens(),
                        range: lamp.range_m,
                        radius: 0.1,
                        shadow_maps_enabled: false,
                        outer_angle: lamp.outer_deg.to_radians(),
                        inner_angle: lamp.inner_deg.to_radians(),
                        ..default()
                    },
                    Transform::from_translation(pos).looking_at(design(lamp.aim), Vec3::Y),
                ));
            }
        }
    }
    let a = &data.aurora;
    let texture: Handle<Image> = server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.is_srgb = true;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::ClampToEdge,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(a.texture.clone());
    let root = commands
        .spawn((
            AuroraRoot,
            Name::new("fjord aurora"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    for band in &a.bands {
        let material = materials.add(StandardMaterial {
            base_color: band_color(band, 0.0),
            base_color_texture: Some(texture.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            fog_enabled: false,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(band_mesh(band, a.radius_m))),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            NotShadowCaster,
            NotShadowReceiver,
            AuroraBandAnim { material, band: band.clone() },
            ChildOf(root),
        ));
    }
    info!("fjord range: {} lamps, {} aurora bands", data.lamps.len(), a.bands.len());
}

/// A band's colour at `t` seconds: its colour times its brightness, breathing by `pulse` over `pulse_s`.
fn band_color(b: &AuroraBand, t: f32) -> Color {
    let k = b.brightness * (1.0 + b.pulse * (std::f32::consts::TAU * t / b.pulse_s).sin());
    Color::linear_rgb(b.color.0 * k, b.color.1 * k, b.color.2 * k)
}

/// A band as a strip on the sky sphere: the foot (texture bottom, v = 1) waving round its azimuth range, the top
/// (v = 0) `height_deg` above it; u runs `repeats` texture widths along it. Its faces look inward, at the camera.
pub fn band_mesh(b: &AuroraBand, radius: f32) -> Mesh {
    let n = 64;
    let mut positions = Vec::with_capacity((n + 1) * 2);
    let mut normals = Vec::with_capacity((n + 1) * 2);
    let mut uvs = Vec::with_capacity((n + 1) * 2);
    for i in 0..=n {
        let s = i as f32 / n as f32;
        let az = b.azimuth_deg.0 + (b.azimuth_deg.1 - b.azimuth_deg.0) * s;
        let foot = b.foot_deg + b.wave_deg * (std::f32::consts::TAU * b.waves * s).sin();
        for (el, v) in [(foot, 1.0), (foot + b.height_deg, 0.0)] {
            let d = sky_dir(az, el);
            positions.push((d * radius).to_array());
            normals.push((-d).to_array());
            uvs.push([s * b.repeats, v]);
        }
    }
    let mut indices = Vec::with_capacity(n * 6);
    for i in 0..n as u32 {
        let (a, b0, c, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        indices.extend_from_slice(&[a, c, b0, b0, c, d]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// Bevy's default far plane, restored when the camera leaves the fjord.
const DEFAULT_FAR_M: f32 = 1000.0;

/// The view camera culls at the fjord's far plane while the fjord is the level (its far mountains), else at the
/// default.
fn view_far(level: Res<CurrentLevel>, data: Res<FjordData>, mut cameras: Query<&mut Projection, With<ViewCamera>>) {
    let want = if crate::showhome_v3::is_fjord(&level.name) { data.camera_far_m } else { DEFAULT_FAR_M };
    for mut projection in &mut cameras {
        if let Projection::Perspective(p) = &*projection {
            // only the fjord's own value is ever undone: another map's far plane (the extraction map's) stays
            if p.far == want || (want == DEFAULT_FAR_M && p.far != data.camera_far_m) {
                continue;
            }
        } else {
            continue;
        }
        if let Projection::Perspective(p) = &mut *projection {
            p.far = want;
        }
    }
}

fn follow_camera(cams: Query<&GlobalTransform, With<ViewCamera>>, mut roots: Query<&mut Transform, With<AuroraRoot>>) {
    let Some(cam) = cams.iter().next() else { return };
    for mut t in &mut roots {
        t.translation = cam.translation();
    }
}

fn animate_aurora(time: Res<Time>, bands: Query<&AuroraBandAnim>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let t = time.elapsed_secs();
    for anim in &bands {
        if let Some(mut m) = materials.get_mut(&anim.material) {
            m.uv_transform = Affine2::from_translation(Vec2::new((t * anim.band.scroll_per_s).rem_euclid(1.0), 0.0));
            m.base_color = band_color(&anim.band, t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The deployed data parses and matches the built-in copy; the lamps light their places (the field's floods pool
    /// on the field, the tunnel's on its target lines) and stay within the plan's budget (about 50, none shadowed);
    /// the aurora sits inside the far plane, up in the sky.
    #[test]
    fn the_night_data_parses_and_fits_the_plan() {
        let text = std::fs::read_to_string(crate::config::assets_root().join("data/fjord_range.ron")).unwrap();
        let d = FjordData::parse(&text).unwrap();
        assert_eq!(d, FjordData::embedded());
        assert!((40..=60).contains(&d.lamps.len()), "{} lamps", d.lamps.len());
        let floods: Vec<_> = d.lamps.iter().filter(|l| l.kind == LampKind::Spot && l.pos.2 > 12.0).collect();
        assert_eq!(floods.len(), 12, "a flood on each berm mast");
        assert!(floods.iter().all(|l| l.aim.0.abs() < 16.0 && l.aim.2 == 0.0), "pooling on the field");
        for line in [400.0, 500.0] {
            assert!(d.lamps.iter().filter(|l| (l.aim.1 - line).abs() < 2.0).count() >= 2, "{line} m line lit");
        }
        assert!(d.aurora.texture.starts_with("maps/fjord_range/") && !d.aurora.bands.is_empty());
        assert!(crate::config::assets_root().join(&d.aurora.texture).is_file());
        // A refused value is reported, not drawn.
        assert!(d.aurora.radius_m < d.camera_far_m && d.camera_far_m >= 2000.0, "the aurora behind the mountains");
        assert!(FjordData::parse(&text.replacen("radius_m: 2300.0", "radius_m: 2600.0", 1)).is_err());
        assert!(FjordData::parse(&text.replacen("camera_far_m: 2500.0", "camera_far_m: 400.0", 1)).is_err());
        assert!(FjordData::parse(&text.replacen("lux: 2600.0", "lux: -1.0", 1)).is_err());
    }

    /// Lux at a distance becomes Bevy lumens: 2600 lux at 29 m is about 27.5 M lm (I = 2.19 M cd).
    #[test]
    fn lamps_are_lux_at_a_distance() {
        let l = Lamp {
            kind: LampKind::Spot,
            pos: (0.0, 0.0, 10.0),
            aim: (0.0, 10.0, 0.0),
            lux: 2600.0,
            at_m: 29.0,
            color: (1.0, 1.0, 1.0),
            range_m: 90.0,
            outer_deg: 38.0,
            inner_deg: 20.0,
        };
        let candela = l.lumens() / (4.0 * std::f32::consts::PI);
        assert!((candela / (29.0 * 29.0) - 2600.0).abs() < 0.5);
        assert!((l.lumens() / 1e6 - 27.48).abs() < 0.05, "{}", l.lumens());
    }

    /// Hosting the fjord range (headless, as `--host fjord_range`): it plays the gun range's mode with no lobby, loads
    /// its own level drawn by its art kit, and lights its night (every lamp, the aurora's bands).
    #[test]
    fn hosting_the_fjord_range_lights_its_night() {
        use crate::app_tests::{free_port, headless, run, state};
        use crate::config::Cli;
        let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("vetf_fjord_tests_{}", std::process::id()));
        // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
        unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
        let map = vetf_sim::maps::fjord_range::MAP_ID;
        let mut app = headless(Cli { host: Some(map.into()), live: true, port: Some(free_port()), ..Cli::default() });
        assert!(run(&mut [&mut app], 600, |a| state(a[0]) == AppState::InGame), "hosting the fjord range");
        run(&mut [&mut app], 30, |_| false);
        assert_eq!(crate::server::mode_for_map(map, vetf_net::MatchMode::Tdm), vetf_net::MatchMode::Range);
        let world = app.world_mut();
        assert_eq!(world.resource::<CurrentLevel>().name, map);
        let preview = world.resource::<crate::showhome_v3::CurrentV3Preview>();
        assert_eq!(preview.0.kit_scenes, vetf_sim::maps::fjord_range::KIT_SCENES.map(String::from));
        let lamps = world.query_filtered::<(), With<FjordLamp>>().iter(world).count();
        assert_eq!(lamps, FjordData::embedded().lamps.len());
        let bands = world.query::<&AuroraBandAnim>().iter(world).count();
        assert_eq!(bands, FjordData::embedded().aurora.bands.len());
        let far: Vec<f32> = world
            .query_filtered::<&Projection, With<ViewCamera>>()
            .iter(world)
            .filter_map(|p| if let Projection::Perspective(p) = p { Some(p.far) } else { None })
            .collect();
        assert!(!far.is_empty() && far.iter().all(|f| *f == FjordData::embedded().camera_far_m), "{far:?}");
        drop(app);
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: as above.
        unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
    }

    /// Snow and ice are their own surfaces (DIRECTION_LOG 36): the field underfoot is snow; bullets stop in snow and
    /// ice and mark them as their own kinds (powder, pale chips); footsteps crunch on snow and click on ice, from the
    /// processed files.
    #[test]
    fn snow_and_ice_are_their_own_surfaces() {
        use crate::impacts::{ImpactData, SurfaceKind};
        use crate::sound::{Surface, look_under, surface_of};
        use vetf_sim::movement::collision::Look;
        use vetf_sim::penetration::Phys;
        let level = vetf_sim::maps::fjord_range();
        let feet = Vec3::new(0.0, 0.0, -50.0);
        assert_eq!(look_under(&level.world, feet), Some(Look::Snow), "the field is snow");
        // design (150, -20): the shore ice along the course's water side
        assert_eq!(look_under(&level.world, Vec3::new(150.0, 0.0, 20.0)), Some(Look::Ice), "walkable shore ice");
        assert_eq!(surface_of(Look::Snow), Surface::Snow);
        assert_eq!(surface_of(Look::Ice), Surface::Ice);
        assert_eq!((Phys::for_look(Look::Snow), Phys::for_look(Look::Ice)), (Phys::Snow, Phys::Ice));
        assert_eq!((Phys::from_id("snow"), Phys::from_id("ice")), (Some(Phys::Snow), Some(Phys::Ice)));
        let impacts = ImpactData::embedded();
        assert_eq!(impacts.kind(Look::Snow), Some(SurfaceKind::Snow));
        assert_eq!(impacts.kind(Look::Ice), Some(SurfaceKind::Ice));
        let sounds = crate::sound::SoundData::embedded();
        let audio = crate::config::assets_root().join("audio");
        for s in [Surface::Snow, Surface::Ice] {
            let id = sounds.step(s);
            let spec = sounds.sounds.get(id).unwrap_or_else(|| panic!("{id} is a sound"));
            for f in &spec.files {
                let bytes = std::fs::read(audio.join(f)).unwrap();
                assert!(bytes.starts_with(b"OggS"), "{f} is an Ogg file (not an LFS pointer)");
            }
        }
    }

    /// A band's strip lies on the sky sphere, its foot below its top, all above the horizon, facing the camera.
    #[test]
    fn aurora_bands_hang_in_the_sky() {
        let d = FjordData::embedded();
        for b in &d.aurora.bands {
            let mesh = band_mesh(b, d.aurora.radius_m);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("positions")
            };
            for v in p {
                let v = Vec3::from_array(*v);
                assert!((v.length() - d.aurora.radius_m).abs() < 0.01);
                assert!(v.y > d.aurora.radius_m * 0.08, "above the horizon: {v}");
            }
            assert!(p.chunks(2).all(|pair| pair[1][1] > pair[0][1]), "the top above the foot");
        }
        // North, east, up: the design's compass in Bevy's frame.
        assert!(sky_dir(0.0, 0.0).abs_diff_eq(Vec3::NEG_Z, 1e-6) && sky_dir(90.0, 0.0).abs_diff_eq(Vec3::X, 1e-6));
        assert!(sky_dir(0.0, 90.0).abs_diff_eq(Vec3::Y, 1e-6));
    }
}
