//! The thermal sight (round 5, `optic_thermal`; design/systems/ROUND5_GUNS.md "Thermal sight", DESIGN_DELTAS.md
//! section 59). Fully aimed through it (its scope picture showing), the world turns a cold, dark blue-grey
//! monochrome (the view camera's colour grading: it loses its colour, shadows and midtones dim, the white balance
//! goes blue) and every living player glows white-hot: each mesh under a player's [`PlayerVisual`] root wears
//! one hot, unlit material, whatever the model is (the stand-in capsule, Rain), keyed on the root, not on named
//! meshes. The gun in their hands and a dead player stay cold. A shield's flash on a hit keeps its own look (it sits
//! over the body part for a moment and never hides it). Smoke shows at `smoke_opacity` of its density in the thermal picture
//! (`throw_fx`), so heat reads through a cloud; the simulation's smoke still blocks bots' sight, and a bullet's
//! path through smoke is unchanged: only the picture changes. Everything is put back the moment the sight comes
//! down. Numbers in `feel.ron` `thermal` ([`ThermalFeel`]).

use super::feel::FeelData;
use super::friend_foe::BodyMaterial;
use super::hit_fx::ShieldShell;
use super::{HeldGun, PlayerVisual, ViewCamera, ViewmodelRig};
use crate::AppState;
use crate::weapon_models::{Scope, scoped};
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, ColorGradingSection};
use lightyear::prelude::*;
use serde::Deserialize;
use vetf_net::{PlayerWeapon, Vitals};

/// The thermal picture (`feel.ron` `thermal`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ThermalFeel {
    /// The cold world: the colour left in it (0: grey) and its shadows' and midtones' gain (below 1: darker).
    pub world_saturation: f32,
    pub world_gain: f32,
    /// The gain of its bright parts, the sky and sunlit walls. The hot bodies are bright enough to stay white under it.
    pub world_highlight_gain: f32,
    /// The white balance's shift (negative: bluer).
    pub temperature: f32,
    /// A living body's heat: linear RGB, above 1 so it glows through the bloom.
    pub hot: [f32; 3],
    /// What is not alive or not warm (a dead body, the gun in the hands): linear RGB.
    pub cold: [f32; 3],
    /// Smoke's density in the thermal picture, a share of its usual.
    pub smoke_opacity: f32,
}

/// Whether the thermal picture is on.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThermalView {
    pub on: bool,
}

/// The thermal picture shows when the scope view does and the scope is a thermal's.
pub fn thermal_on(rig: &ViewmodelRig, ads: f32) -> bool {
    rig.scope == Some(Scope::Thermal) && scoped(rig, ads)
}

/// The view camera's colour grading with the picture on or off. Exposure belongs to the video settings and stays.
pub fn graded(mut g: ColorGrading, f: &ThermalFeel, on: bool) -> ColorGrading {
    if on {
        let cold = ColorGradingSection { saturation: f.world_saturation, gain: f.world_gain, ..default() };
        (g.shadows, g.midtones, g.highlights) =
            (cold, cold, ColorGradingSection { gain: f.world_highlight_gain, ..cold });
        g.global.temperature = f.temperature;
    } else {
        (g.shadows, g.midtones, g.highlights) = Default::default();
        g.global.temperature = 0.0;
    }
    g
}

/// A mesh under a player wearing the thermal picture's material: its own, to put back.
#[derive(Component)]
pub struct ThermalSwap(Handle<StandardMaterial>);

/// A body mesh (the ally-rim material) wearing the thermal picture's material: its own, to put back.
#[derive(Component)]
pub struct ThermalSwapBody(Handle<BodyMaterial>);

/// The hot and the cold materials (made once).
#[derive(Resource)]
struct HeatMaterials {
    hot: Handle<StandardMaterial>,
    cold: Handle<StandardMaterial>,
}

pub struct ThermalPlugin;

impl Plugin for ThermalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ThermalView>().add_systems(
            Update,
            (update_thermal_view, (grade_view, heat_players)).chain().run_if(in_state(AppState::InGame)),
        );
        app.add_systems(OnExit(AppState::InGame), |mut view: ResMut<ThermalView>| view.on = false);
    }
}

/// On with our gun fully aimed through a thermal sight, while we live.
fn update_thermal_view(
    rig: Res<ViewmodelRig>,
    me: Query<(&PlayerWeapon, &Vitals), With<Controlled>>,
    mut view: ResMut<ThermalView>,
) {
    let on = me.iter().next().is_some_and(|(w, v)| !v.health.dead && thermal_on(&rig, w.0.ads));
    view.set_if_neq(ThermalView { on });
}

/// The view camera's grading follows the picture (and a camera that comes later gets it too).
fn grade_view(view: Res<ThermalView>, feel: Res<FeelData>, mut cameras: Query<&mut ColorGrading, With<ViewCamera>>) {
    for mut g in &mut cameras {
        if view.is_changed() || g.is_added() {
            *g = graded(g.clone(), &feel.thermal, view.on);
        }
    }
}

/// Every mesh under a player's root, but a shield flash's shell, each with whether it belongs to the gun in their
/// hands.
fn player_meshes(
    root: Entity,
    in_gun: bool,
    tree: (&Query<&Children>, &Query<(), With<ShieldShell>>, &Query<(), With<HeldGun>>),
    out: &mut Vec<(Entity, bool)>,
) {
    let (children, shells, guns) = tree;
    let Ok(kids) = children.get(root) else { return };
    for kid in kids.iter() {
        if shells.contains(kid) {
            continue;
        }
        let gun = in_gun || guns.contains(kid);
        out.push((kid, gun));
        player_meshes(kid, gun, tree, out);
    }
}

/// While the picture is on, each mesh under a living player wears the hot material (the gun and a dead player the
/// cold one); when it goes off, each gets its own back. A mesh can be gone by the time its swap applies (a body loading or
/// respawning), hence the `try_` commands.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn heat_players(
    mut commands: Commands,
    view: Res<ThermalView>,
    feel: Res<FeelData>,
    heat: Option<Res<HeatMaterials>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    roots: Query<(Entity, &Vitals), With<PlayerVisual>>,
    tree: (Query<&Children>, Query<(), With<ShieldShell>>, Query<(), With<HeldGun>>),
    mut standard: Query<&mut MeshMaterial3d<StandardMaterial>>,
    body: Query<&MeshMaterial3d<BodyMaterial>>,
    swapped: Query<(Entity, &ThermalSwap)>,
    swapped_body: Query<(Entity, &ThermalSwapBody)>,
) {
    if !view.on {
        for (e, ThermalSwap(own)) in &swapped {
            if let Ok(mut m) = standard.get_mut(e) {
                m.0 = own.clone();
            }
            commands.entity(e).try_remove::<ThermalSwap>();
        }
        for (e, ThermalSwapBody(own)) in &swapped_body {
            commands
                .entity(e)
                .try_remove::<(ThermalSwapBody, MeshMaterial3d<StandardMaterial>)>()
                .try_insert(MeshMaterial3d(own.clone()));
        }
        return;
    }
    let (hot, cold) = match heat {
        Some(h) => (h.hot.clone(), h.cold.clone()),
        None => {
            let f = &feel.thermal;
            let unlit = |[r, g, b]: [f32; 3]| StandardMaterial {
                base_color: Color::linear_rgb(r, g, b),
                unlit: true,
                ..default()
            };
            let h = HeatMaterials { hot: materials.add(unlit(f.hot)), cold: materials.add(unlit(f.cold)) };
            let out = (h.hot.clone(), h.cold.clone());
            commands.insert_resource(h);
            out
        }
    };
    let tree = (&tree.0, &tree.1, &tree.2);
    let mut meshes = Vec::new();
    for (root, vitals) in &roots {
        meshes.clear();
        player_meshes(root, false, tree, &mut meshes);
        for &(e, gun) in &meshes {
            let mat = if gun || vitals.health.dead { &cold } else { &hot };
            if let Ok(mut m) = standard.get_mut(e) {
                if !swapped.contains(e) && !swapped_body.contains(e) {
                    commands.entity(e).try_insert(ThermalSwap(m.0.clone()));
                }
                if m.0 != *mat {
                    m.0 = mat.clone();
                }
            } else if let Ok(b) = body.get(e) {
                commands
                    .entity(e)
                    .try_remove::<MeshMaterial3d<BodyMaterial>>()
                    .try_insert((ThermalSwapBody(b.0.clone()), MeshMaterial3d(mat.clone())));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn feel() -> ThermalFeel {
        FeelData::embedded().thermal
    }

    /// The picture is on only fully aimed through a thermal sight: not from the hip, not through another scope.
    #[test]
    fn the_thermal_picture_needs_the_thermal_sight_fully_aimed() {
        let mut rig = ViewmodelRig::default();
        assert!(!thermal_on(&rig, 1.0), "no scope");
        rig.scope = Some(Scope::Rifle);
        assert!(!thermal_on(&rig, 1.0), "another scope");
        rig.scope = Some(Scope::Thermal);
        assert!(thermal_on(&rig, 1.0) && !thermal_on(&rig, 0.5), "aimed, not raising");
    }

    /// On: the world goes grey, its shadows and midtones darker, the balance blue; a sunlit wall is grey
    /// and dim too, and a hot body stays white under that. Off: all back, and the video settings' exposure is never touched.
    #[test]
    fn the_world_goes_cold_and_comes_back() {
        let f = feel();
        assert!(f.world_saturation < 0.3 && f.world_gain < 1.0 && f.temperature < 0.0, "{f:?}");
        assert!(f.hot.iter().all(|c| c * f.world_highlight_gain > 3.0), "the heat stays white under the dimming");
        assert!(f.world_highlight_gain < 0.7, "a sunlit wall is dimmer than a body");
        assert!(f.smoke_opacity > 0.0 && f.smoke_opacity < 1.0);
        let mut base = ColorGrading::default();
        base.global.exposure = 0.7;
        let on = graded(base.clone(), &f, true);
        assert_eq!((on.shadows.saturation, on.midtones.saturation), (f.world_saturation, f.world_saturation));
        assert_eq!((on.highlights.saturation, on.highlights.gain), (f.world_saturation, f.world_highlight_gain));
        assert_eq!((on.global.temperature, on.global.exposure), (f.temperature, 0.7));
        let off = graded(on, &f, false);
        let sections = |g: &ColorGrading| [g.shadows, g.midtones, g.highlights];
        assert_eq!(sections(&off), sections(&base), "off: as it was");
        assert_eq!((off.global.temperature, off.global.exposure), (0.0, 0.7));
    }

    /// A body taken away in the very frame it is heated does not stop the game.
    #[test]
    fn a_body_gone_in_the_same_frame_is_no_error() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(FeelData::embedded().clone());
        app.init_resource::<Assets<StandardMaterial>>().init_resource::<Assets<BodyMaterial>>();
        app.insert_resource(ThermalView { on: true });
        let vitals = Vitals {
            health: vetf_sim::combat::Health::new(vetf_sim::GameData::embedded().armor.zone_hp),
            shield: Default::default(),
            wounds: Default::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        let root = app.world_mut().spawn((PlayerVisual, vitals)).id();
        app.world_mut().spawn((MeshMaterial3d::<StandardMaterial>::default(), ChildOf(root)));
        app.world_mut().spawn((MeshMaterial3d::<BodyMaterial>::default(), ChildOf(root)));
        let gone = move |mut commands: Commands| commands.entity(root).despawn();
        app.add_systems(Update, (gone, heat_players).chain_ignore_deferred());
        app.update();
        assert!(app.world().get_entity(root).is_err());
    }

    /// Bodies glow while the picture is on (whatever material they wear), a shield flash and the gun do not, a dead
    /// body is cold; off, every mesh has its own material back.
    #[test]
    fn players_glow_hot_and_get_their_own_look_back() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.insert_state(AppState::InGame);
        app.insert_resource(FeelData::embedded().clone());
        app.init_resource::<Assets<StandardMaterial>>().init_resource::<Assets<BodyMaterial>>();
        app.insert_resource(ViewmodelRig::default());
        app.add_plugins(ThermalPlugin);
        let own = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        let rim = app.world_mut().resource_mut::<Assets<BodyMaterial>>().add(BodyMaterial::default());
        let vitals = |dead: bool| {
            let d = vetf_sim::GameData::embedded();
            let mut v = Vitals {
                health: vetf_sim::combat::Health::new(d.armor.zone_hp),
                shield: Default::default(),
                wounds: Default::default(),
                respawn_s: 0.0,
                protected_s: 0.0,
                awaiting_respawn: false,
            };
            v.health.dead = dead;
            v
        };
        let world = app.world_mut();
        let player = world.spawn((PlayerVisual, vitals(false))).id();
        let skin = world.spawn((MeshMaterial3d(rim.clone()), ChildOf(player))).id();
        let capsule = world.spawn((MeshMaterial3d(own.clone()), ChildOf(player))).id();
        let arc_glow = world.spawn((ShieldShell::default(), MeshMaterial3d(own.clone()), ChildOf(player))).id();
        let gun = world.spawn((HeldGun { look: None, hand: Vec3::ZERO, inspect: 0.0 }, ChildOf(player))).id();
        let gun_part = world.spawn((MeshMaterial3d(own.clone()), ChildOf(gun))).id();
        let corpse = world.spawn((PlayerVisual, vitals(true))).id();
        let corpse_skin = world.spawn((MeshMaterial3d(own.clone()), ChildOf(corpse))).id();
        let std_of = |app: &App, e| app.world().get::<MeshMaterial3d<StandardMaterial>>(e).map(|m| m.0.clone());
        app.update();
        assert_eq!(std_of(&app, capsule), Some(own.clone()), "off: as it is");

        // On by hand (`update_thermal_view` would turn it off again with no player of ours), the system run alone.
        app.world_mut().resource_mut::<ThermalView>().on = true;
        let heat = |app: &mut App| {
            app.world_mut().run_system_once(heat_players).unwrap();
            app.world_mut().flush();
        };
        heat(&mut app);
        heat(&mut app);
        let (hot, cold) = {
            let h = app.world().resource::<HeatMaterials>();
            (h.hot.clone(), h.cold.clone())
        };
        assert_eq!(std_of(&app, capsule), Some(hot.clone()), "a standard mesh glows");
        assert_eq!(std_of(&app, skin), Some(hot.clone()), "the body material too");
        assert!(app.world().get::<MeshMaterial3d<BodyMaterial>>(skin).is_none());
        assert_eq!(std_of(&app, arc_glow), Some(own.clone()), "a shield flash keeps its look");
        assert_eq!(std_of(&app, gun_part), Some(cold.clone()), "the gun is cold");
        assert_eq!(std_of(&app, corpse_skin), Some(cold), "the dead are cold");

        app.world_mut().resource_mut::<ThermalView>().on = false;
        heat(&mut app);
        for e in [capsule, gun_part, corpse_skin, arc_glow] {
            assert_eq!(std_of(&app, e), Some(own.clone()), "its own back");
        }
        assert_eq!(app.world().get::<MeshMaterial3d<BodyMaterial>>(skin).map(|m| m.0.clone()), Some(rim));
        assert_eq!(std_of(&app, skin), None);
        assert!(app.world_mut().query::<&ThermalSwap>().iter(app.world()).next().is_none());
    }
}
