//! The infill port on the left forearm (DIRECTION_LOG 83) and the refuel: a small fitting of the shield's grade that a
//! vial plugs into. How much fuel there is shows on the HUD alone.
//!
//! - **Which bodies:** the models of `port_look.ron` `ports`, in the world and in first person. The port is placed in the
//!   model's bind pose and rides the forearm bone.
//! - **The refuel** ([`RefillArms`], [`pose_refill`]): the gun goes away, the left forearm comes up with the port toward the
//!   eye, the right hand brings the vial from the hip, jabs it in with the thumb on top; it drains as the fuel goes in, then it
//!   comes off. The arms are posed over whatever the body does ([`super::fp_arms`], [`super::rain`]), so it needs no clip.
//!   The vial in use is on the wire, so every player sees it.

use super::PlayerVisual;
use super::claw::{ease, reach_turn};
use super::fp_arms::FpArms;
use super::rain::{RainBody, rig_key};
use super::rain_ik::{ArmChain, FingerPose, GripData, HandRig, grip_place, reach};
use crate::AppState;
use crate::config::Data;
use bevy::ecs::query::QueryFilter;
use bevy::light::NotShadowCaster;
use bevy::math::{Affine3A, Mat3};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use lightyear::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use vetf_net::{PlayerItems, PlayerLoadout, Vitals};
use vetf_sim::GameData;
use vetf_sim::items::ItemState;
use vetf_sim::player::Loadout;
use vetf_sim::shield::{CELLS, GRADES};

pub struct PortPlugin;

impl Plugin for PortPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PortLook::load()).init_resource::<RefillView>().init_resource::<FuelPaint>().add_systems(
            Update,
            ((fit_bodies, fit_fp_arms), step_refills, drive_vials)
                .chain()
                .before(super::update_camera)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

// ---------------------------------------------------------------------------------------------- the data

/// Where a model's port is on its left forearm.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PortSpot {
    pub along: f32,
    pub out: f32,
    pub tilt_deg: f32,
}

impl PortSpot {
    /// The place `d` metres further down the forearm, on the skin (it tapers).
    pub fn further(&self, d: f32) -> PortSpot {
        PortSpot { along: self.along + d, out: self.out - d * self.tilt_deg.to_radians().tan(), ..*self }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct VialLook {
    pub cap: f32,
    pub middle: f32,
    pub liquid: (f32, f32),
}

/// A refuel's keys, in shares of the vial's use time.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RefillKeys {
    pub fetch: f32,
    pub over: f32,
    pub jab: f32,
    pub plugged: f32,
    pub drained: f32,
    pub out: f32,
    pub lift_m: f32,
}

/// The right hand on the vial.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VialHold {
    pub from_end: f32,
    pub grip: GripData,
}

/// The arms in a refuel.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RefillReach {
    pub hand: (f32, f32, f32),
    pub pole: (f32, f32, f32),
    pub look_at: (f32, f32, f32),
    pub from: (f32, f32, f32),
    pub pole_r: (f32, f32, f32),
    /// Where the right and the left arm hang from meanwhile, for arms with no body to them (first person).
    #[serde(default)]
    pub shoulders: Option<[(f32, f32, f32); 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Sling {
    pub at: (f32, f32, f32),
    pub turn: (f32, f32, f32),
}

impl Sling {
    /// The gun hanging there, from the right shoulder.
    pub fn place(&self, shoulder: Vec3) -> (Vec3, Quat) {
        let (x, y, z) = self.turn;
        let turn = Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians());
        (shoulder + Vec3::from(self.at), turn)
    }
}

/// `game/assets/data/port_look.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct PortLook {
    pub ports: HashMap<String, PortSpot>,
    /// From one port to the next, down the forearm: the spare shields' own ports.
    pub spare_step: f32,
    pub lip: f32,
    pub vials: [VialLook; 4],
    pub refill: RefillKeys,
    pub in_s: f32,
    pub out_s: f32,
    pub glow: f32,
    pub hold: VialHold,
    pub first_person: RefillReach,
    pub third_person: RefillReach,
    pub sling: Sling,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/port_look.ron");

impl PortLook {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static PortLook {
        static DATA: OnceLock<PortLook> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/port_look.ron is valid"))
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> PortLook {
        let path = crate::config::assets_root().join("data").join("port_look.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded().clone()
            }
            Err(_) => Self::embedded().clone(),
        }
    }

    fn vial(&self, grade: u8) -> &VialLook {
        &self.vials[(grade.clamp(1, GRADES) - 1) as usize]
    }
}

/// A grade's file: `port` or `vial`.
pub fn model_path(what: &str, grade: u8) -> String {
    let n = ["i", "ii", "iii", "iv"][(grade.clamp(1, GRADES) - 1) as usize];
    format!("models/items/shield/{what}_{n}.glb")
}

// ---------------------------------------------------------------------------------------------- the geometry

/// The port's place in the bind pose, from the elbow and the wrist there: +Y out of the arm's top (up, in the bind pose),
/// -Z down the forearm.
pub fn port_place(spot: &PortSpot, elbow: Vec3, wrist: Vec3) -> Option<Affine3A> {
    let axis = (wrist - elbow).try_normalize()?;
    let out = (Vec3::Y - axis * axis.y).try_normalize()?;
    let turn = Quat::from_mat3(&Mat3::from_cols(axis.cross(out), out, -axis));
    let turn = turn * Quat::from_rotation_x(-spot.tilt_deg.to_radians());
    Some(Affine3A::from_rotation_translation(turn, elbow + axis * spot.along + out * spot.out))
}

/// The vial's place in the port's space: cap down on its lip, `lift` metres out of it.
pub fn vial_place(look: &PortLook, grade: u8, lift: f32) -> Affine3A {
    let v = look.vial(grade);
    let rot = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X));
    let at = Vec3::Y * (look.lip + v.cap + lift) - rot * (Vec3::Y * v.middle);
    Affine3A::from_rotation_translation(rot, at)
}

/// One moment of a refuel.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RefillPose {
    /// The vial is in the hand (it is not before `fetch`).
    pub vial: bool,
    /// How far back at the hip it is (1), or over the port (0).
    pub away: f32,
    /// How far out of the port (1 at `lift_m`).
    pub lift: f32,
    /// How much of the vial has gone in.
    pub poured: f32,
}

/// The refuel `u` of the way through (0 to 1).
pub fn refill_pose(k: &RefillKeys, u: f32) -> RefillPose {
    let part = |from: f32, to: f32| ((u - from) / (to - from).max(1e-3)).clamp(0.0, 1.0);
    let smooth = |from: f32, to: f32| ease(part(from, to));
    RefillPose {
        vial: u >= k.fetch,
        away: (1.0 - smooth(k.fetch, k.over)).max(smooth(k.out, 1.0)),
        // A jab: it starts from rest and stops dead in the port.
        lift: (1.0 - part(k.jab, k.plugged).powi(2)).max(smooth(k.drained, k.out)),
        // Steady, as a pour is.
        poured: part(k.plugged, k.drained),
    }
}

/// The vial in use: (its grade, how far through its use time).
pub fn vial_in_use(data: &GameData, loadout: &Loadout, items: &ItemState) -> Option<(u8, f32)> {
    let using = items.using.as_ref()?;
    let vial = data.items.spec(loadout.kit.get(using.slot as usize)?).vial;
    (vial > 0).then(|| (vial, 1.0 - using.left as f32 / using.total.max(1) as f32))
}

/// Everything a HUD shows of one of our own shields, from the replicated state (`Vitals::shield`, `PlayerLoadout`, `PlayerItems`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShieldReadout {
    /// The shield's grade: the pressure it holds, 1 to 4 (0: no shield at all).
    pub grade: u8,
    /// Its capacity and the fuel in it now, in points (0: the shield is off).
    pub capacity: f32,
    pub fuel: f32,
    /// The fluid in it: the grade of the vial it came from, 1 to 4 (its colour, `kit::tier_color`).
    pub fluid: u8,
    /// A refuel under way: the vial's grade, and the share of it that has gone in (0 until it is plugged in, then to 1).
    pub refuel: Option<(u8, f32)>,
}

impl ShieldReadout {
    /// The shield that is on, first (an empty one makes way for the one a vial is going into), then the others in the
    /// order a switch goes round them. A place without a port has grade 0.
    pub fn all(
        data: &GameData,
        look: &PortLook,
        lo: &Loadout,
        v: &Vitals,
        items: Option<&ItemState>,
    ) -> [Self; CELLS] {
        let tanks = lo.tanks();
        let refuel = items
            .filter(|_| !v.health.dead)
            .and_then(|i| vial_in_use(data, lo, i))
            .and_then(|(vial, u)| Some((v.shield.can_refill(&data.shield, &tanks, vial).ok()?, vial, u)))
            .map(|(cell, vial, u)| (cell, (vial, refill_pose(&look.refill, u).poured)));
        let first = refuel.filter(|_| !v.shield.is_up()).map_or(v.shield.on as usize, |r| r.0);
        std::array::from_fn(|k| {
            let i = (first + k) % CELLS;
            let c = v.shield.cell(i);
            ShieldReadout {
                grade: tanks[i].grade,
                capacity: tanks[i].capacity,
                fuel: c.fuel,
                fluid: c.grade.max(1),
                refuel: refuel.filter(|r| r.0 == i).map(|r| r.1),
            }
        })
    }

    /// The fuel to draw: what there is, rising to the vial's capacity as it pours. (The shield itself has it when the
    /// refuel is done; broken off, the level falls back.)
    pub fn shown(&self, data: &GameData) -> f32 {
        let Some((vial, poured)) = self.refuel else { return self.fuel };
        self.fuel + (data.shield.capacity(vial) - self.fuel).max(0.0) * poured
    }

    /// The fluid to draw: the vial's own from its first drop.
    pub fn shown_fluid(&self) -> u8 {
        self.refuel.filter(|r| r.1 > 0.0).map_or(self.fluid, |r| r.0)
    }
}

// ---------------------------------------------------------------------------------------------- the entities

/// The ports a body or a pair of arms has now (their grades, the main one first).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortFitted(pub [u8; CELLS]);

/// A spare shield's port on the forearm of `0` (the rig's root). The refuel uses the main one.
#[derive(Component, Debug)]
pub struct SparePort(pub Entity);

/// A port on a left forearm: whose (`body`: the rig's root), and the vial on its way in or out.
#[derive(Component, Debug)]
pub struct FuelPort {
    pub body: Entity,
    pub vial: Option<(u8, Entity)>,
}

/// A body's or a pair of arms' refuel: how far its arms are in the pose, and the vial's moment (its last one while the arms
/// go back).
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct RefillArms {
    t: f32,
    pub vial: u8,
    pub pose: RefillPose,
}

impl RefillArms {
    /// The arms' share of the pose, eased.
    pub fn amount(&self) -> f32 {
        ease(self.t)
    }
}

/// A vial's liquid, found when its scene is in the world.
#[derive(Component, Debug, Default)]
struct FuelNodes {
    liquid: Option<Entity>,
    paint: Vec<Entity>,
}

/// The fuel's colours, one material a grade.
#[derive(Resource, Default)]
struct FuelPaint([Option<Handle<StandardMaterial>>; 4]);

impl FuelPaint {
    fn of(&mut self, grade: u8, glow: f32, mats: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        let g = grade.clamp(1, GRADES);
        self.0[(g - 1) as usize]
            .get_or_insert_with(|| {
                let c = super::tier_color(g);
                mats.add(StandardMaterial {
                    base_color: Color::from(c),
                    emissive: c * glow,
                    perceptual_roughness: 0.12,
                    ..default()
                })
            })
            .clone()
    }
}

type RigParts<'a, 'w, 's> = (
    &'a Query<'w, 's, &'static Children>,
    &'a Query<'w, 's, &'static Name>,
    &'a Query<'w, 's, &'static SkinnedMesh>,
    &'a Query<'w, 's, (Entity, &'static FuelPort)>,
    &'a Query<'w, 's, (Entity, &'static SparePort)>,
);

/// Fits the ports of `grades` on the left forearm of a rig (0: none), once its skin's bind pose is loaded.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn fit(
    commands: &mut Commands,
    server: &AssetServer,
    look: &PortLook,
    (root, model, fitted): (Entity, &str, Option<&PortFitted>),
    grades: [u8; CELLS],
    rig: RigParts,
    binds: &Assets<SkinnedMeshInverseBindposes>,
) {
    if fitted.is_some_and(|f| f.0 == grades) {
        return;
    }
    let Some(spot) = look.ports.get(model) else { return };
    let (tree, names, skins, ports, spares) = rig;
    let mut skin = None;
    for e in tree.iter_descendants(root) {
        skin = skin.or(skins.get(e).ok());
    }
    let Some(skin) = skin else { return };
    let Some(ibms) = binds.get(&skin.inverse_bindposes) else { return };
    let bone = |name: &str| {
        skin.joints
            .iter()
            .zip(ibms.iter())
            .find(|(j, _)| names.get(**j).is_ok_and(|n| rig_key(n.as_str()) == name))
            .map(|(j, m)| (*j, Affine3A::from_mat4(m.inverse())))
    };
    for (e, t) in ports {
        if t.body == root {
            commands.entity(e).despawn();
        }
    }
    for (e, s) in spares {
        if s.0 == root {
            commands.entity(e).despawn();
        }
    }
    commands.entity(root).insert((PortFitted(grades), RefillArms::default()));
    if grades == [0; CELLS] {
        return;
    }
    let (Some((arm, bind)), Some((_, hand))) = (bone("lowerarm_l"), bone("hand_l")) else {
        warn_once!("the {model} body has no forearm bones for the infill port");
        return;
    };
    for (i, grade) in grades.into_iter().enumerate().filter(|(_, g)| *g > 0) {
        let spot = spot.further(look.spare_step * i as f32);
        let Some(place) = port_place(&spot, bind.translation.into(), hand.translation.into()) else { return };
        let (scale, rotation, translation) = (bind.inverse() * place).to_scale_rotation_translation();
        let mut port = commands.spawn((
            Name::new("Infill port"),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(model_path("port", grade)))),
            Transform { translation, rotation, scale },
            Visibility::Inherited,
            ChildOf(arm),
        ));
        if i == 0 {
            port.insert(FuelPort { body: root, vial: None });
        } else {
            port.insert(SparePort(root));
        }
    }
}

/// A vial's scene is in: find its liquid.
fn find_nodes(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    tree: Query<&Children>,
    names: Query<&Name>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let mut n = FuelNodes::default();
    for e in tree.iter_descendants(ready.entity) {
        if meshes.contains(e) {
            commands.entity(e).insert(NotShadowCaster);
        }
        // The node itself, not a mesh of the same name below it.
        if n.liquid.is_none() && names.get(e).is_ok_and(|n| n.as_str().ends_with("_Liquid")) {
            n.liquid = Some(e);
        }
    }
    if let Some(l) = n.liquid {
        n.paint = std::iter::once(l).chain(tree.iter_descendants(l)).filter(|e| meshes.contains(*e)).collect();
    }
    commands.entity(ready.entity).insert(n);
}

#[allow(clippy::type_complexity)]
fn fit_bodies(
    mut commands: Commands,
    server: Res<AssetServer>,
    look: Res<PortLook>,
    players: Query<(&PlayerLoadout, &Children), With<PlayerVisual>>,
    bodies: Query<(&RainBody, Option<&PortFitted>)>,
    rig: (Query<&Children>, Query<&Name>, Query<&SkinnedMesh>, Query<(Entity, &FuelPort)>, Query<(Entity, &SparePort)>),
    binds: Res<Assets<SkinnedMeshInverseBindposes>>,
) {
    for (loadout, children) in &players {
        for e in children.iter() {
            let Ok((body, fitted)) = bodies.get(e) else { continue };
            let what = (e, body.model.as_str(), fitted);
            let grades = loadout.0.tanks().map(|t| t.grade);
            fit(&mut commands, &server, &look, what, grades, (&rig.0, &rig.1, &rig.2, &rig.3, &rig.4), &binds);
        }
    }
}

#[allow(clippy::type_complexity)]
fn fit_fp_arms(
    mut commands: Commands,
    server: Res<AssetServer>,
    look: Res<PortLook>,
    me: Query<&PlayerLoadout, With<Controlled>>,
    arms: Query<(Entity, &FpArms, Option<&PortFitted>)>,
    rig: (Query<&Children>, Query<&Name>, Query<&SkinnedMesh>, Query<(Entity, &FuelPort)>, Query<(Entity, &SparePort)>),
    binds: Res<Assets<SkinnedMeshInverseBindposes>>,
) {
    let grades = me.iter().next().map_or([0; CELLS], |l| l.0.tanks().map(|t| t.grade));
    for (e, a, fitted) in &arms {
        let what = (e, a.model.as_str(), fitted);
        fit(&mut commands, &server, &look, what, grades, (&rig.0, &rig.1, &rig.2, &rig.3, &rig.4), &binds);
    }
}

// ---------------------------------------------------------------------------------------------- each frame

/// How far our own arms are in the refuel in first person (0 to 1): the gun is away for it ([`super::holster`]).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct RefillView(pub f32);

type Owner = (&'static PlayerLoadout, Option<&'static PlayerItems>, Option<&'static Vitals>, Has<Controlled>);

/// Every body's and our own arms' refuel, as the vial in its owner's use has it (dead: over at once).
fn step_refills(
    time: Res<Time>,
    data: Res<Data>,
    look: Res<PortLook>,
    players: Query<Owner>,
    mut roots: Query<(&mut RefillArms, Option<&ChildOf>, Has<FpArms>)>,
    mut view: ResMut<RefillView>,
) {
    let dt = time.delta_secs();
    let mut ours = 0.0;
    for (mut arms, parent, fp) in &mut roots {
        let owner =
            if fp { players.iter().find(|p| p.3) } else { parent.and_then(|p| players.get(p.parent()).ok()) };
        let mut next = *arms;
        match owner {
            Some((lo, Some(items), v, _)) if v.is_none_or(|v| !v.health.dead) => {
                if let Some((vial, u)) = vial_in_use(&data, &lo.0, &items.0) {
                    let t = (arms.t + dt / look.in_s.max(1e-3)).min(1.0);
                    next = RefillArms { t, vial, pose: refill_pose(&look.refill, u) };
                } else {
                    next.t = (arms.t - dt / look.out_s.max(1e-3)).max(0.0);
                    next.pose.vial = false;
                }
            }
            _ => next = RefillArms::default(),
        }
        if fp {
            ours = next.amount();
        }
        arms.set_if_neq(next);
    }
    view.set_if_neq(RefillView(ours));
}

/// The vial of every refuel: there while it is in the hand, its liquid as long as what is left in it. (Its place comes with
/// the arms, [`pose_refill`].)
#[allow(clippy::too_many_arguments)]
fn drive_vials(
    mut commands: Commands,
    server: Res<AssetServer>,
    look: Res<PortLook>,
    arms: Query<&RefillArms>,
    mut ports: Query<(Entity, &mut FuelPort)>,
    nodes: Query<&FuelNodes>,
    mut transforms: Query<&mut Transform>,
    mut worn: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut paint: ResMut<FuelPaint>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    for (e, mut port) in &mut ports {
        let want = arms.get(port.body).ok().filter(|a| a.pose.vial && a.t > 0.0);
        if let Some((g, old)) = port.vial
            && want.is_none_or(|a| a.vial != g)
        {
            commands.entity(old).despawn();
            port.vial = None;
        }
        let Some(a) = want else { continue };
        let Some((g, v)) = port.vial else {
            let (_, rotation, translation) =
                vial_place(&look, a.vial, look.refill.lift_m).to_scale_rotation_translation();
            let v = commands
                .spawn((
                    Name::new("Fuel vial"),
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(model_path("vial", a.vial)))),
                    Transform { translation, rotation, ..default() },
                    Visibility::Inherited,
                    ChildOf(e),
                ))
                .observe(find_nodes)
                .id();
            port.vial = Some((a.vial, v));
            continue;
        };
        let Ok(n) = nodes.get(v) else { continue };
        // It drains out of the cap: what is left stands on it.
        if let Some(mut t) = n.liquid.and_then(|l| transforms.get_mut(l).ok()) {
            let (from, len) = look.vial(g).liquid;
            t.scale.x = (1.0 - a.pose.poured).max(1e-3);
            t.translation.x = from + len * a.pose.poured;
        }
        let color = paint.of(g, look.glow, &mut mats);
        for m in &n.paint {
            if let Ok(mut m) = worn.get_mut(*m)
                && m.0 != color
            {
                m.0 = color.clone();
            }
        }
    }
}

/// One arm for [`pose_refill`]: its upper arm's parent, its nodes, where it hangs from (first person moves it there), its
/// shoulder now, and its fingers.
pub struct RefillLimb<'a> {
    pub parent: Affine3A,
    pub arm: &'a ArmChain,
    pub hang: Option<Vec3>,
    pub shoulder: Vec3,
    pub fingers: Option<&'a HandRig>,
}

/// Poses both arms for a refuel over the pose they have, and the vial with them. `show` is in the arms' space: the left
/// hand goes to its `hand`, the forearm rolls the port toward its `look_at`, and the right hand has the vial, between its
/// `from` and the port. The fingers: the left hand `relaxed`, the right one in a `wrap`.
pub fn pose_refill<F: QueryFilter>(
    transforms: &mut Query<&mut Transform, F>,
    look: &PortLook,
    show: &RefillReach,
    arms: &RefillArms,
    (port, vial): (Entity, Option<Entity>),
    (left, right): (RefillLimb, RefillLimb),
    (relaxed, wrap): (Option<&FingerPose>, Option<&FingerPose>),
) -> Option<()> {
    let w = arms.amount();
    if w <= 0.0 {
        return None;
    }
    // The left arm across, its hand in line with the forearm.
    let hand = Vec3::from(show.hand);
    let pole = left.shoulder + Vec3::from(show.pole);
    let (socket, bone) = hand_now(transforms, left.parent, left.arm)?;
    let turn = reach_turn(socket, bone, hand - pole);
    let at = Affine3A::from_rotation_translation(turn, hand);
    reach(transforms, left.parent, left.arm, at, pole, w, left.hang);
    // The port toward the eye.
    let upper = left.parent * transforms.get(left.arm.upper).ok()?.compute_affine();
    let mut lower_t = *transforms.get(left.arm.lower).ok()?;
    let along = transforms.get(left.arm.hand).ok()?.translation.try_normalize()?;
    let port_t = *transforms.get(port).ok()?;
    let lower = upper * lower_t.compute_affine();
    let eye = lower.inverse().transform_point3(show.look_at.into()) - port_t.translation;
    lower_t.rotation *= Quat::from_axis_angle(along, roll_about(along, port_t.rotation * Vec3::Y, eye) * w);
    *transforms.get_mut(left.arm.lower).ok()? = lower_t;
    if let (Some(f), Some(p)) = (left.fingers, relaxed) {
        f.apply(transforms, p, w);
    }
    // The vial: over the port along its axis, or on its way from the hip, upright all the way.
    let port_at = upper * lower_t.compute_affine() * port_t.compute_affine();
    let (_, port_rot, _) = port_at.to_scale_rotation_translation();
    let p = &arms.pose;
    let k = &look.refill;
    let place = port_at * vial_place(look, arms.vial, p.lift * k.lift_m);
    let v = look.vial(arms.vial);
    let fist = Vec3::new(look.hold.from_end, v.middle, 0.0);
    let there = place.transform_point3(fist);
    let shift = (Vec3::from(show.from) - there) * p.away;
    if let Some(mut t) = vial.and_then(|e| transforms.get_mut(e).ok()) {
        let moved = Affine3A::from_translation(shift) * place;
        let (_, rotation, translation) = (port_at.inverse() * moved).to_scale_rotation_translation();
        t.rotation = rotation;
        t.translation = translation;
    }
    // The right hand round it, as round a gun's grip: up along the vial, away from the shoulder.
    let fist = there + shift;
    let up = port_rot * Vec3::Y;
    let ahead = (fist - right.shoulder).reject_from(up);
    let ahead = ahead.try_normalize()?;
    let grip = Quat::from_mat3(&Mat3::from_cols(up.cross(ahead), up, ahead));
    let target = Affine3A::from_rotation_translation(grip, fist) * grip_place(&look.hold.grip);
    let pole = right.shoulder + Vec3::from(show.pole_r);
    reach(transforms, right.parent, right.arm, target, pole, w, right.hang);
    if let (Some(f), Some(p)) = (right.fingers, wrap) {
        f.apply(transforms, p, w);
    }
    Some(())
}

/// The turn about `axis` that brings `from` round to face `to` (radians, the short way).
pub fn roll_about(axis: Vec3, from: Vec3, to: Vec3) -> f32 {
    let flat = |v: Vec3| v - axis * v.dot(axis);
    let (a, b) = (flat(from), flat(to));
    a.cross(b).dot(axis).atan2(a.dot(b))
}

/// A hand's socket's turn and the hand bone's direction now, in the space of the arm's `parent`.
fn hand_now<F: QueryFilter>(
    transforms: &Query<&mut Transform, F>,
    parent: Affine3A,
    arm: &ArmChain,
) -> Option<(Quat, Vec3)> {
    let at = |e: Entity| transforms.get(e).ok().map(|t| t.compute_affine());
    let hand = parent * at(arm.upper)? * at(arm.lower)? * at(arm.hand)?;
    let socket = hand * at(arm.socket)?;
    let turn = |a: Affine3A| a.to_scale_rotation_translation().1;
    Some((turn(socket), turn(hand) * Vec3::Y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glb(rel: &str) -> Option<serde_json::Value> {
        let bytes = std::fs::read(crate::config::assets_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        if super::super::rain::is_lfs_pointer(&bytes) {
            eprintln!("{rel} is a Git LFS pointer; skipped");
            return None;
        }
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        Some(serde_json::from_slice(&bytes[20..20 + len]).unwrap())
    }

    /// The node ending in `suffix`: (its place, its mesh's bounds).
    fn node(j: &serde_json::Value, suffix: &str) -> (Vec3, Vec3, Vec3) {
        let n = j["nodes"].as_array().unwrap().iter().find(|n| n["name"].as_str().unwrap().ends_with(suffix));
        let n = n.unwrap_or_else(|| panic!("no {suffix}"));
        let v = |a: &serde_json::Value| {
            a.as_array().map_or(Vec3::ZERO, |a| {
                Vec3::new(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32)
            })
        };
        let prim = &j["meshes"][n["mesh"].as_u64().unwrap() as usize]["primitives"][0];
        let acc = &j["accessors"][prim["attributes"]["POSITION"].as_u64().unwrap() as usize];
        (v(&n["translation"]), v(&acc["min"]), v(&acc["max"]))
    }

    /// The data says what the models are: the port's lip, each vial's length, middle and liquid.
    #[test]
    fn the_numbers_match_the_models() {
        let look = PortLook::embedded();
        for g in 1..=GRADES {
            let (Some(port), Some(vial)) = (glb(&model_path("port", g)), glb(&model_path("vial", g))) else { return };
            let (_, min, max) = node(&port, "_Body");
            assert!((max.y - look.lip).abs() < 1e-3, "port {g}: its lip {}", max.y);
            assert!(min.y < -0.01 && max.x < 0.02, "port {g}: small, its regulator in the arm");
            let v = look.vial(g);
            let (at, _, max) = node(&vial, "_Liquid");
            assert!((at.x - v.liquid.0).abs() < 1e-4 && (max.x - v.liquid.1).abs() < 1e-3, "vial {g}: {at} {max}");
            let (_, _, body) = node(&vial, "_Body");
            assert!((body.y * 0.5 - v.middle).abs() < 1e-3, "vial {g}: its middle {}", body.y * 0.5);
            assert!(body.x > v.cap + 0.004, "vial {g}: its nozzle past the cap");
        }
    }

    /// The port looks out of the top of the forearm, and leans with the skin.
    #[test]
    fn the_port_stands_on_the_forearm() {
        let spot = PortLook::embedded().ports["a1"];
        let (elbow, wrist) = (Vec3::new(0.3998, 1.3195, -0.0326), Vec3::new(0.6456, 1.3085, -0.0018));
        let (scale, turn, pos) = port_place(&spot, elbow, wrist).unwrap().to_scale_rotation_translation();
        assert!(scale.abs_diff_eq(Vec3::ONE, 1e-4), "no mirror: {scale}");
        let axis = (wrist - elbow).normalize();
        assert!((turn * Vec3::Y).y > 0.99, "out of the top");
        assert!((turn * Vec3::NEG_Z).dot(axis) > 0.99, "-Z down the arm");
        assert!((turn * Vec3::Y).dot(axis) > 0.0, "the skin falls toward the wrist, so it leans that way");
        assert!(pos.y > elbow.y + 0.04, "at the skin");
    }

    /// A plugged vial stands cap down on the lip, its round end out of the arm; lifted, it moves straight out.
    #[test]
    fn a_vial_plugs_in_cap_first() {
        let look = PortLook::embedded();
        for g in 1..=GRADES {
            let v = look.vial(g);
            let t = vial_place(look, g, 0.0);
            let cap = t.transform_point3(Vec3::new(v.cap, v.middle, 0.0));
            let round = t.transform_point3(Vec3::new(0.0, v.middle, 0.0));
            assert!(cap.abs_diff_eq(Vec3::Y * look.lip, 1e-4), "{g}: {cap}");
            assert!(round.abs_diff_eq(Vec3::Y * (look.lip + v.cap), 1e-4), "{g}: {round}");
            let (a, b) = (vial_place(look, g, 0.0), vial_place(look, g, 0.05));
            assert!(Vec3::from(b.translation - a.translation).abs_diff_eq(Vec3::Y * 0.05, 1e-5));
        }
    }

    /// A refuel in order: the vial comes, is jabbed in, drains, comes out and goes. It only pours while it is plugged in.
    #[test]
    fn a_refuel_plugs_pours_and_leaves() {
        let k = PortLook::embedded().refill;
        let keys = [0.0, k.fetch, k.over, k.jab, k.plugged, k.drained, k.out, 1.0];
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}");
        let start = refill_pose(&k, 0.0);
        assert!(!start.vial && start.away == 1.0 && start.poured == 0.0);
        let p = refill_pose(&k, k.jab);
        assert_eq!((p.vial, p.away, p.lift, p.poured), (true, 0.0, 1.0, 0.0));
        let p = refill_pose(&k, k.plugged);
        assert_eq!((p.away, p.lift, p.poured), (0.0, 0.0, 0.0));
        let p = refill_pose(&k, k.drained);
        assert_eq!((p.lift, p.poured), (0.0, 1.0));
        let p = refill_pose(&k, 1.0);
        assert_eq!((p.away, p.lift, p.poured), (1.0, 1.0, 1.0));
        let mut last = 0.0;
        for i in 0..=200 {
            let p = refill_pose(&k, i as f32 / 200.0);
            assert!(p.poured >= last, "it only pours in");
            assert!(p.poured == last || p.lift < 1e-3, "it pours while it is plugged in");
            assert!(p.away == 0.0 || p.lift == 1.0, "it moves sideways only out of the port");
            last = p.poured;
        }
    }

    /// The level that rises during the pour ends at what the refuel gives: the vial's capacity, never less than there was.
    #[test]
    fn the_level_rises_to_the_vials_capacity() {
        let d = GameData::embedded();
        let at = |fuel, refuel| ShieldReadout { grade: 4, capacity: 100.0, fuel, fluid: 1, refuel };
        assert_eq!(at(10.0, None).shown(&d), 10.0);
        assert_eq!(at(10.0, Some((2, 0.0))).shown(&d), 10.0);
        assert_eq!(at(10.0, Some((2, 1.0))).shown(&d), d.shield.capacity(2));
        assert!((at(0.0, Some((4, 0.5))).shown(&d) - d.shield.capacity(4) * 0.5).abs() < 1e-4);
        assert_eq!(at(90.0, Some((1, 1.0))).shown(&d), 90.0);
        assert_eq!((at(5.0, Some((3, 0.0))).shown_fluid(), at(5.0, Some((3, 0.1))).shown_fluid()), (1, 3));
    }

    #[test]
    fn a_roll_brings_one_side_round_to_the_other() {
        let a = roll_about(Vec3::X, Vec3::Y, Vec3::Z);
        assert!((Quat::from_axis_angle(Vec3::X, a) * Vec3::Y).abs_diff_eq(Vec3::Z, 1e-5));
        assert!(roll_about(Vec3::X, Vec3::Y, Vec3::new(5.0, 2.0, 0.0)).abs() < 1e-6, "along the axis does not count");
    }
}
