//! Muzzle flashes (round 5): every shot's brief flash at the muzzle, a hot star stretched along the shot with a
//! short light, sized by the gun's parts ([`vetf_sim::data::ShotSignature::flash`]: none behind a suppressor, bigger
//! off a T3 compensator). Our own leaves the viewmodel's muzzle (none through a magnified scope, where the gun is
//! hidden); another player's sits a little ahead of their eye along their shot. New flashes arrive in
//! [`Feedback::flashes`] (our shots from `client::fire_claims`, others' from the host's shot fx). Visual only.
//! Numbers in `feel.ron` `muzzle_flash` ([`MuzzleFlashFeel`]).

use super::feel::{FeelData, MuzzleFlashFeel};
use crate::AppState;
use crate::client::Feedback;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

/// A new flash: along which shot direction, its size (the parts' `flash`, 1 for a plain muzzle), and where: our own
/// at our viewmodel's muzzle (`at`), another player's `ahead_m` along the shot from their eye (`at`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuzzleFlash {
    pub at: Vec3,
    pub dir: Vec3,
    pub size: f32,
    pub own: bool,
}

impl MuzzleFlash {
    /// Another player's flash: their shot from their eye `origin` toward `end`.
    pub fn of_other(origin: Vec3, end: Vec3, size: f32) -> MuzzleFlash {
        MuzzleFlash { at: origin, dir: (end - origin).normalize_or(Vec3::NEG_Z), size, own: false }
    }

    /// Where it shows.
    pub fn place(&self, f: &MuzzleFlashFeel) -> Vec3 {
        if self.own { self.at } else { self.at + self.dir * f.ahead_m }
    }
}

/// A flash in the world: its age, life, size at the start (metres) and its light's start.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Flash {
    age: f32,
    life: f32,
    size_m: f32,
    light_lm: f32,
}

impl Flash {
    /// Its look `age` seconds in: (size in metres, light in lumens); `None` once it is over.
    pub fn look(&self, age: f32) -> Option<(f32, f32)> {
        if age >= self.life {
            return None;
        }
        let k = 1.0 - age / self.life.max(1e-4);
        Some((self.size_m * (0.5 + 0.5 * k), self.light_lm * k * k))
    }
}

/// The flash's mesh and its glowing, additive material (made once).
#[derive(Resource)]
struct FlashAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

/// The star's length along the shot, as a share of its size across.
const STRETCH: f32 = 1.8;

pub struct MuzzleFlashPlugin;

impl Plugin for MuzzleFlashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_flashes, age_flashes).chain().run_if(in_state(AppState::InGame)));
    }
}

fn spawn_flashes(
    mut commands: Commands,
    feel: Res<FeelData>,
    mut feedback: ResMut<Feedback>,
    assets: Option<Res<FlashAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if feedback.flashes.is_empty() {
        return;
    }
    let f = &feel.muzzle_flash;
    let (mesh, material) = match assets {
        Some(a) => (a.mesh.clone(), a.material.clone()),
        None => {
            let [r, g, b] = f.color;
            let a = FlashAssets {
                mesh: meshes.add(Sphere::new(0.5).mesh().ico(1).expect("a small icosphere")),
                material: materials.add(StandardMaterial {
                    base_color: Color::linear_rgb(r, g, b),
                    unlit: true,
                    alpha_mode: AlphaMode::Add,
                    ..default()
                }),
            };
            let out = (a.mesh.clone(), a.material.clone());
            commands.insert_resource(a);
            out
        }
    };
    let [r, g, b] = f.color;
    let light_color = Color::linear_rgb(r, g, b);
    for flash in feedback.flashes.drain(..) {
        if flash.size <= 0.0 {
            continue;
        }
        let state =
            Flash { age: 0.0, life: f.life_s, size_m: f.size_m * flash.size, light_lm: f.light_lm * flash.size };
        let (size, lm) = state.look(0.0).unwrap_or_default();
        let dir = flash.dir.normalize_or(Vec3::NEG_Z);
        let up = if dir.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
        commands.spawn((
            Name::new("muzzle flash"),
            state,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(flash.place(f)).looking_to(dir, up).with_scale(Vec3::new(
                size,
                size,
                size * STRETCH,
            )),
            PointLight { color: light_color, intensity: lm, range: f.light_range_m, ..default() },
            NotShadowCaster,
            NotShadowReceiver,
            DespawnOnExit(AppState::InGame),
        ));
    }
}

fn age_flashes(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut Flash, &mut Transform, &mut PointLight)>,
) {
    let dt = time.delta_secs();
    for (e, mut flash, mut t, mut light) in &mut flashes {
        flash.age += dt;
        match flash.look(flash.age) {
            Some((size, lm)) => {
                t.scale = Vec3::new(size, size, size * STRETCH);
                light.intensity = lm;
            }
            None => commands.entity(e).despawn(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feel() -> MuzzleFlashFeel {
        FeelData::embedded().muzzle_flash
    }

    /// A flash shrinks and dims over its life, then is gone; a bigger muzzle (the parts' `flash`) flashes bigger.
    #[test]
    fn a_flash_shrinks_dims_and_ends() {
        let f = feel();
        assert!(f.life_s > 0.0 && f.life_s <= 0.1, "a flash, not a fire");
        let flash = Flash { age: 0.0, life: f.life_s, size_m: f.size_m, light_lm: f.light_lm };
        let (s0, l0) = flash.look(0.0).unwrap();
        let (s1, l1) = flash.look(f.life_s * 0.5).unwrap();
        assert!((s0 - f.size_m).abs() < 1e-6 && s1 < s0 && l1 < l0 && l1 > 0.0);
        assert_eq!(flash.look(f.life_s), None);
        let other = MuzzleFlash::of_other(Vec3::Y, Vec3::Y + Vec3::NEG_Z * 30.0, 1.0);
        assert!(other.place(&f).abs_diff_eq(Vec3::Y + Vec3::NEG_Z * f.ahead_m, 1e-5) && other.dir == Vec3::NEG_Z);
        let own = MuzzleFlash { own: true, ..other };
        assert_eq!(own.place(&f), Vec3::Y, "our own sits on the viewmodel's muzzle");
    }

    /// The flashes in `Feedback` come into the world (none for a suppressed shot) and go once they are over.
    #[test]
    fn flashes_come_and_go() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        // Each frame moves the clock by 0.6 of a flash's life.
        let step = std::time::Duration::from_secs_f32(feel().life_s * 0.6);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
        app.insert_state(AppState::InGame);
        app.insert_resource(FeelData::embedded().clone());
        app.init_resource::<Feedback>();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_plugins(MuzzleFlashPlugin);
        let shot = |size| MuzzleFlash { at: Vec3::ZERO, dir: Vec3::NEG_Z, size, own: true };
        app.world_mut().resource_mut::<Feedback>().flashes.extend([shot(1.0), shot(0.0), shot(1.7)]);
        app.update();
        let mut q = app.world_mut().query::<(&Flash, &PointLight)>();
        let lit: Vec<f32> = q.iter(app.world()).map(|(f, _)| f.size_m).collect();
        assert_eq!(lit.len(), 2, "the suppressed shot (size 0) makes none");
        assert!(lit.iter().any(|s| (*s - feel().size_m * 1.7).abs() < 1e-5), "the T3 compensator's is bigger");
        // Past their life.
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(q.iter(app.world()).count(), 0, "gone");
    }
}
