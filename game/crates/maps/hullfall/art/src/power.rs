//! The ship's own lamps ([`vetf_map_hullfall::power`]): dark until somebody throws a section's lever, then on one after
//! another away from it. Her lights carry a `pw_` kind; her dead tubes and signs are drawn in the scripts' "sleep" surface,
//! which glTF names [`SLEEP`]. The horn sounds when a section comes on.
use super::parts::PartArt;
use super::*;
use crate::harbour::{MapSound, RaidPresses};
use bevy::camera::primitives::MeshAabb;
use bevy::gltf::GltfMaterialName;
use vetf_map_hullfall::power::{self as sim_power, Power, Section};

/// The material of what glows once it has power.
const SLEEP: &str = "Ship_sleep";
/// A tube's glow with power on.
const GLOW: LinearRgba = LinearRgba::rgb(5.2, 4.3, 3.0);
/// No horn for a throw this long ago (s): whoever joins late has missed it.
const HORN_LATE_S: f32 = 3.0;

/// Something that burns only while its section has power.
#[derive(Component)]
pub struct Powered {
    section: usize,
    /// From the lever (m).
    far: f32,
    /// Its own number, for its stutter.
    lamp: u32,
    /// A light's strength with power on (lm).
    full: f32,
}

impl Powered {
    /// What is lit with `part`, at `at` in the part's own frame.
    pub fn new(part: Part, at: Vec3, full: f32) -> Option<Self> {
        let (section, s) = sim_power::section_of(part)?;
        let far = sim_power::from_lever(s, &vetf_map_hullfall::land::frame(part), at);
        Some(Powered { section, far, lamp: (at.x * 97.0) as i32 as u32 ^ ((at.y * 31.0) as i32 as u32) << 8, full })
    }
}

/// Capture's `power` state: every section as it says, whatever the raid.
#[derive(Resource, Default)]
pub struct Forced(pub Option<bool>);

fn power(s: &Section, raid: &RaidPresses, forced: &Forced) -> Power {
    match forced.0 {
        Some(true) => Power { lit: Some(raid.t - 1000.0), ..default() },
        Some(false) => Power::default(),
        None => s.power(&raid.log, raid.t),
    }
}

/// Gives each dead tube its own material, so it can light by itself.
pub fn find_tubes(
    new: Query<(Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>, &Mesh3d), Added<GltfMaterialName>>,
    parents: Query<&ChildOf>,
    parts: Query<&PartArt>,
    meshes: Res<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for (e, name, mat, mesh) in &new {
        if name.0 != SLEEP {
            continue;
        }
        let Some(part) = parents.iter_ancestors(e).find_map(|p| parts.get(p).ok()) else { continue };
        // the scripts leave each mesh in its part's frame, glTF's way up
        let mid = meshes.get(&mesh.0).and_then(|m| m.compute_aabb()).map_or(Vec3::ZERO, |b| Vec3::from(b.center));
        let Some(p) = Powered::new(part.0, Vec3::new(mid.x, -mid.z, mid.y), 0.0) else { continue };
        let Some(own) = mats.get(&mat.0).cloned() else { continue };
        commands.entity(e).insert((p, MeshMaterial3d(mats.add(own))));
    }
}

/// Burns the lamps as the levers say.
pub fn burn(
    raid: Res<RaidPresses>,
    forced: Res<Forced>,
    mut lights: Query<(&Powered, &mut PointLight, &mut Visibility)>,
    tubes: Query<(&Powered, &MeshMaterial3d<StandardMaterial>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let now: Vec<Power> = sim_power::data().sections.iter().map(|s| power(s, &raid, &forced)).collect();
    let level = |p: &Powered| now[p.section].lamp(raid.t, p.far, p.lamp);
    for (p, mut light, mut seen) in &mut lights {
        let l = level(p);
        let lm = p.full * l;
        if light.intensity != lm {
            light.intensity = lm;
        }
        seen.set_if_neq(if l > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (p, mat) in &tubes {
        let want = GLOW * level(p);
        if mats.get(&mat.0).is_some_and(|m| m.emissive != want)
            && let Some(mut m) = mats.get_mut(&mat.0)
        {
            m.emissive = want;
        }
    }
}

/// One long horn from the section that just got power, for everyone on the map.
pub fn horn(
    raid: Res<RaidPresses>,
    level: Option<Res<CurrentLevel>>,
    mut heard: Local<Vec<Option<f32>>>,
    mut out: MessageWriter<MapSound>,
) {
    if level.is_none_or(|l| l.name != vetf_map_hullfall::new_ground::MAP_ID) {
        heard.clear();
        return;
    }
    let d = sim_power::data();
    heard.resize(d.sections.len(), None);
    for (s, last) in d.sections.iter().zip(heard.iter_mut()) {
        let lit = s.power(&raid.log, raid.t).lit;
        if lit != *last && lit.is_some_and(|since| raid.t - since < HORN_LATE_S) {
            out.write(MapSound {
                id: d.horn.sound.clone(),
                at: to_bevy(s.handle().0),
                near: d.horn.near,
                far: d.horn.far,
                fades_over_m: d.horn.fades_over_m,
            });
        }
        *last = lit;
    }
}

/// Capture's `power` state.
pub fn capture_power(world: &mut World, state: &MapState) {
    let on = match state.get("power") {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    world.insert_resource(Forced(on));
}
