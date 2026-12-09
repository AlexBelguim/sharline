//! Worn armor (DIRECTION_LOG 51): each part of a player's halo drawn on their body as plates, in the cel-and-ink look.
//! A part's tier (from its HALO CORES) picks its plates and how big they are ([`shape::pieces_for`], `armor_look.ron`
//! `unlock` and `tiers`), and a strip on each plate glows in the tier's colour (art/HALO_SHIELD_SPEC.md).
//!
//! - **On every frame:** the plates are built in each body model's bind pose ([`shape`]) round the UE5 mannequin bones,
//!   sized to that model's measured body (`armor_look.ron` `fits`), and baked into each bone's own space, so they move
//!   with the bones exactly as the skin does. Built once per model, part and tier, and shared.
//! - **Everyone sees them:** a player's tiers go on the wire (`vetf_net` `PublicLoadout` keeps `HaloSpec::tiers`; the
//!   cores, capacity and shields left stay private), so the plates follow gear changes for every player: a new
//!   loadout, a socketed or dropped core in a raid, a new body.
//! - **In first person** our own body is not drawn, so our helmet never blocks the view; our arms show only their
//!   forearm plates ([`Piece::in_first_person`]).

pub mod shape;
#[cfg(test)]
mod tests;

use super::PlayerVisual;
use super::fp_arms::FpArms;
use super::rain::{RainBody, rig_key};
use crate::AppState;
use crate::harbour::{Cel, CelMaterial, HarbourArtData};
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::Deserialize;
use shape::{Build, Fit, Paint, Piece, Skeleton, TierLook, pieces_for};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;
use vetf_net::PlayerLoadout;
use vetf_sim::ZoneTable;
use vetf_sim::zone::Zone;

pub struct ArmorPlugin;

impl Plugin for ArmorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ArmorLook::load())
            .init_resource::<ArmorCache>()
            .add_systems(Update, (dress_bodies, dress_fp_arms).run_if(in_state(AppState::InGame)));
    }
}

// ---------------------------------------------------------------------------------------------- the data

/// `game/assets/data/armor_look.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct ArmorLook {
    /// The plate's colour, sRGB 0..1.
    pub shell: (f32, f32, f32),
    /// The tier strip's light: the tier colour times this.
    pub accent_glow: f32,
    pub gap: f32,
    /// Tiers I to IV (a test keeps it four).
    pub tiers: Vec<TierLook>,
    pub unlock: BTreeMap<Piece, u8>,
    pub default_fit: String,
    pub fits: HashMap<String, Fit>,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/armor_look.ron");

impl ArmorLook {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static ArmorLook {
        static DATA: OnceLock<ArmorLook> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/armor_look.ron is valid"))
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> ArmorLook {
        let path = crate::config::assets_root().join("data").join("armor_look.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded().clone()
            }
            Err(_) => Self::embedded().clone(),
        }
    }

    /// A body model's measure, else the default model's.
    pub fn fit(&self, model: &str) -> Option<&Fit> {
        self.fits.get(model).or_else(|| self.fits.get(&self.default_fit))
    }

    /// Tier `tier`'s look (1-4; above 4 is IV's).
    pub fn tier(&self, tier: u8) -> &TierLook {
        let i = (tier.clamp(1, 4) - 1) as usize;
        &self.tiers[i.min(self.tiers.len().saturating_sub(1))]
    }
}

/// The tiers a loadout's halo shows, 0-4 per part.
pub fn worn_tiers(loadout: &PlayerLoadout) -> ZoneTable<u8> {
    loadout.0.halo.tiers.map(|_, t| (*t).min(4))
}

// ---------------------------------------------------------------------------------------------- building

/// Where a set of plates is worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rig {
    /// A player's body in the world.
    Body,
    /// Our own first-person arms.
    FirstPerson,
}

/// A part's plates on one model at one tier: per bone and paint, in that bone's own space.
pub type Baked = Vec<(&'static str, Paint, shape::Geo)>;

/// Builds a part's plates for a model whose bind pose is `skel`, baked into each bone's space. None: the skeleton
/// lacks a bone the plates need, or no measure fits.
pub fn bake(look: &ArmorLook, model: &str, skel: &Skeleton, zone: Zone, tier: u8, rig: Rig) -> Option<Baked> {
    let frame = skel.frame()?;
    let fit = look.fit(model)?;
    let mut pieces = pieces_for(zone, tier, &look.unlock);
    if rig == Rig::FirstPerson {
        pieces.retain(|p| p.in_first_person());
    }
    let plates = Build { skel, frame, fit, gap: look.gap }.plates(&pieces, look.tier(tier));
    plates
        .parts
        .into_iter()
        .filter(|(_, g)| !g.indices.is_empty())
        .map(|((bone, paint), geo)| Some((bone, paint, geo.moved(skel.to_bone(bone)?))))
        .collect()
}

/// The plates and materials made so far.
#[derive(Resource, Default)]
pub struct ArmorCache {
    meshes: HashMap<(String, Rig, Zone, u8), Vec<(&'static str, Paint, Handle<Mesh>)>>,
    shell: Option<Handle<CelMaterial>>,
    accents: [Option<Handle<CelMaterial>>; 4],
}

impl ArmorCache {
    fn material(
        &mut self,
        paint: Paint,
        tier: u8,
        look: &ArmorLook,
        mats: &mut Assets<CelMaterial>,
    ) -> Handle<CelMaterial> {
        let cel = {
            static CEL: OnceLock<crate::harbour::CelUniform> = OnceLock::new();
            *CEL.get_or_init(|| {
                let mut u = HarbourArtData::load().cel.uniform();
                // no darkening toward the ground: the shins are near it wherever the player stands
                u.ground.x = 0.0;
                u
            })
        };
        let make = |base_color: Color, emissive: LinearRgba| ExtendedMaterial {
            base: StandardMaterial { base_color, emissive, perceptual_roughness: 0.55, reflectance: 0.3, ..default() },
            extension: Cel { cel, ..default() },
        };
        match paint {
            Paint::Shell => {
                let (r, g, b) = look.shell;
                self.shell.get_or_insert_with(|| mats.add(make(Color::srgb(r, g, b), LinearRgba::BLACK))).clone()
            }
            Paint::Accent => {
                let t = tier.clamp(1, 4);
                let c = super::tier_color(t);
                self.accents[(t - 1) as usize]
                    .get_or_insert_with(|| mats.add(make(Color::from(c), c * look.accent_glow)))
                    .clone()
            }
        }
    }
}

/// The armor a body or a pair of arms wears now.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmorWorn(pub ZoneTable<u8>);

/// A plate on a bone.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmorPlate {
    pub zone: Zone,
    pub tier: u8,
}

/// A rig's bones by name, and its bind pose (None until its skin's bind matrices are loaded).
fn rig_bones(
    root: Entity,
    tree: &Query<&Children>,
    names: &Query<&Name>,
    skins: &Query<&SkinnedMesh>,
    binds: &Assets<SkinnedMeshInverseBindposes>,
) -> Option<(HashMap<String, Entity>, Skeleton)> {
    let mut bones = HashMap::new();
    let mut skin = None;
    for e in tree.iter_descendants(root) {
        if let Ok(n) = names.get(e) {
            bones.insert(rig_key(n.as_str()).to_string(), e);
        }
        if skin.is_none() {
            skin = skins.get(e).ok();
        }
    }
    let skin = skin?;
    let ibms = binds.get(&skin.inverse_bindposes)?;
    let skel = Skeleton::from_inverse_binds(
        skin.joints.iter().zip(ibms.iter()).filter_map(|(j, m)| names.get(*j).ok().map(|n| (rig_key(n.as_str()), *m))),
    );
    Some((bones, skel))
}

/// Dresses a rig in `want`: the plates of every part that changed go, the new ones go on their bones.
#[allow(clippy::too_many_arguments)]
fn dress(
    commands: &mut Commands,
    root: Entity,
    model: &str,
    rig: Rig,
    want: ZoneTable<u8>,
    worn: Option<&ArmorWorn>,
    rig_parts: (&Query<&Children>, &Query<&Name>, &Query<&SkinnedMesh>, &Query<&ArmorPlate>),
    binds: &Assets<SkinnedMeshInverseBindposes>,
    look: &ArmorLook,
    cache: &mut ArmorCache,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<CelMaterial>,
) {
    if worn.is_some_and(|w| w.0 == want) {
        return;
    }
    let (tree, names, skins, plates) = rig_parts;
    let Some((bones, skel)) = rig_bones(root, tree, names, skins, binds) else { return };
    let had = worn.map_or(ZoneTable::splat(0), |w| w.0);
    for e in tree.iter_descendants(root) {
        if let Ok(p) = plates.get(e)
            && had[p.zone] != want[p.zone]
        {
            commands.entity(e).despawn();
        }
    }
    for zone in Zone::ALL {
        let tier = want[zone];
        if tier == 0 || had[zone] == tier {
            continue;
        }
        let key = (model.to_string(), rig, zone, tier);
        if !cache.meshes.contains_key(&key) {
            let Some(baked) = bake(look, model, &skel, zone, tier, rig) else {
                warn_once!("the {model} body cannot wear armor (a bone the plates need is missing)");
                continue;
            };
            let built = baked.into_iter().map(|(bone, paint, geo)| (bone, paint, meshes.add(geo.mesh()))).collect();
            cache.meshes.insert(key.clone(), built);
        }
        let parts = cache.meshes[&key].clone();
        for (bone, paint, mesh) in parts {
            let Some(at) = bones.get(bone) else { continue };
            let material = cache.material(paint, tier, look, mats);
            let mut plate = commands.spawn((
                ArmorPlate { zone, tier },
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                ChildOf(*at),
            ));
            if rig == Rig::FirstPerson {
                plate.insert(NotShadowCaster);
            }
        }
    }
    commands.entity(root).insert(ArmorWorn(want));
}

/// Every other player's body wears their halo's tiers as plates.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn dress_bodies(
    mut commands: Commands,
    players: Query<(&PlayerLoadout, &Children), With<PlayerVisual>>,
    bodies: Query<(&RainBody, Option<&ArmorWorn>)>,
    tree: Query<&Children>,
    names: Query<&Name>,
    skins: Query<&SkinnedMesh>,
    plates: Query<&ArmorPlate>,
    binds: Res<Assets<SkinnedMeshInverseBindposes>>,
    look: Res<ArmorLook>,
    mut cache: ResMut<ArmorCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<CelMaterial>>,
) {
    for (loadout, children) in &players {
        let want = worn_tiers(loadout);
        for body in children.iter() {
            let Ok((worn_body, worn)) = bodies.get(body) else { continue };
            dress(
                &mut commands,
                body,
                &worn_body.model,
                Rig::Body,
                want,
                worn,
                (&tree, &names, &skins, &plates),
                &binds,
                &look,
                &mut cache,
                &mut meshes,
                &mut mats,
            );
        }
    }
}

/// Our own first-person arms wear our ARMS tier's forearm plates.
#[allow(clippy::too_many_arguments)]
fn dress_fp_arms(
    mut commands: Commands,
    me: Query<&PlayerLoadout, With<Controlled>>,
    arms: Query<(Entity, &FpArms, Option<&ArmorWorn>)>,
    tree: Query<&Children>,
    names: Query<&Name>,
    skins: Query<&SkinnedMesh>,
    plates: Query<&ArmorPlate>,
    binds: Res<Assets<SkinnedMeshInverseBindposes>>,
    look: Res<ArmorLook>,
    mut cache: ResMut<ArmorCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<CelMaterial>>,
) {
    let arms_tier = me.iter().next().map_or(0, |l| worn_tiers(l).arms);
    let want = ZoneTable { head: 0, torso: 0, arms: arms_tier, legs: 0 };
    for (root, fp, worn) in &arms {
        dress(
            &mut commands,
            root,
            &fp.model,
            Rig::FirstPerson,
            want,
            worn,
            (&tree, &names, &skins, &plates),
            &binds,
            &look,
            &mut cache,
            &mut meshes,
            &mut mats,
        );
    }
}
