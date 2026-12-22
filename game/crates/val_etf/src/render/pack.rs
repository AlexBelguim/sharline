//! The pack on a player's back (DIRECTION_LOG 82): every robot frame has the same port on its back
//! (`<P>_SOCKET_Back`), and the backpack its player wears plugs into it as a model of its own, so a pack picked up or
//! dropped in a raid shows on everyone's screen. The host puts the worn backpack in the loadout
//! ([`vetf_sim::player::Loadout::pack`]); `game/assets/data/pack_look.ron` names each one's model.
//!
//! A body without the port (Rain, the dockers) wears none. In first person our own body, and so our pack, is not drawn.

use super::PlayerVisual;
use super::friend_foe::{AllyRim, BodyLook, BodyMaterial};
use super::rain::{RainBody, RainRig};
use crate::AppState;
use bevy::gltf::GltfAssetLabel;
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use serde::Deserialize;
use std::collections::HashMap;
use vetf_net::PlayerLoadout;
use vetf_sim::player::NO_PACK;

const EMBEDDED: &str = include_str!("../../../../assets/data/pack_look.ron");
/// The end of the socket node's name every pack hangs on.
const SOCKET: &str = "_SOCKET_Back";

pub struct PackPlugin;

impl Plugin for PackPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PackLook::load())
            .add_systems(Update, (wear_packs, keep_packs).chain().run_if(in_state(AppState::InGame)));
    }
}

/// `game/assets/data/pack_look.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct PackLook {
    pub packs: HashMap<String, PackSpec>,
    /// A body model's pack in the modes without backpacks.
    pub usual: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PackSpec {
    /// `characters/packs/<model>.glb`.
    pub model: String,
    #[serde(default = "one")]
    pub scale: f32,
}

fn one() -> f32 {
    1.0
}

impl PackLook {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("game/assets/data/pack_look.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data/pack_look.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The pack a body `model` shows for a loadout's `pack`: its id and look. None: a bare port.
    pub fn worn<'a>(&'a self, model: &str, pack: &'a str) -> Option<(&'a str, &'a PackSpec)> {
        let id = match pack {
            NO_PACK => return None,
            "" => self.usual.get(model)?.as_str(),
            id => id,
        };
        self.packs.get(id).map(|s| (id, s))
    }
}

/// On a body: the pack it wears now (`None`: a bare port) and its entity.
#[derive(Component, Debug)]
struct PackWorn {
    id: Option<String>,
    entity: Option<Entity>,
}

/// A pack's scene root.
#[derive(Component, Debug)]
struct Pack {
    /// The body that wears it.
    body: Entity,
    /// Its near and distant meshes' nodes, once its scene is in.
    lods: [Option<Entity>; 2],
    /// Its own material, with the wearer's ally glow.
    material: Option<Handle<BodyMaterial>>,
    far: bool,
}

/// Every rigged body wears the pack its player's loadout says.
#[allow(clippy::type_complexity)]
fn wear_packs(
    mut commands: Commands,
    server: Res<AssetServer>,
    look: Res<PackLook>,
    players: Query<&PlayerLoadout, With<PlayerVisual>>,
    bodies: Query<(Entity, &RainBody, &ChildOf, Option<&PackWorn>), With<RainRig>>,
    tree: Query<&Children>,
    names: Query<&Name>,
) {
    for (body, worn_body, child_of, worn) in &bodies {
        let Ok(loadout) = players.get(child_of.parent()) else { continue };
        let want = look.worn(&worn_body.model, &loadout.0.pack);
        if worn.is_some_and(|w| w.id.as_deref() == want.map(|(id, _)| id)) {
            continue;
        }
        if let Some(old) = worn.and_then(|w| w.entity) {
            commands.entity(old).despawn();
        }
        let socket = tree.iter_descendants(body).find(|e| names.get(*e).is_ok_and(|n| n.as_str().ends_with(SOCKET)));
        let entity = want.zip(socket).map(|((_, spec), socket)| {
            let path = format!("characters/packs/{}.glb", spec.model);
            commands
                .spawn((
                    Name::new("Pack"),
                    Pack { body, lods: [None, None], material: None, far: false },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_scale(Vec3::splat(spec.scale)),
                    Visibility::Inherited,
                    ChildOf(socket),
                ))
                .observe(pack_ready)
                .id()
        });
        commands.entity(body).insert(PackWorn { id: want.map(|(id, _)| id.to_string()), entity });
    }
}

/// A pack's scene is in: its two meshes, and its material as a body's (so it glows with an ally).
fn pack_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut packs: Query<&mut Pack>,
    tree: Query<&Children>,
    names: Query<&Name>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    standard: Res<Assets<StandardMaterial>>,
    mut bodies: ResMut<Assets<BodyMaterial>>,
) {
    let Ok(mut pack) = packs.get_mut(ready.entity) else { return };
    for e in tree.iter_descendants(ready.entity) {
        for (k, end) in super::rain::LODS.iter().enumerate() {
            // The node itself, not a mesh of the same name below it.
            if pack.lods[k].is_none() && names.get(e).is_ok_and(|n| n.as_str().ends_with(end)) {
                pack.lods[k] = Some(e);
            }
        }
        let Some(base) = meshes.get(e).ok().and_then(|m| standard.get(&m.0)) else { continue };
        let material = pack
            .material
            .get_or_insert_with(|| bodies.add(ExtendedMaterial { base: base.clone(), extension: AllyRim::default() }))
            .clone();
        commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(material));
    }
    if let Some(far) = pack.lods[1] {
        commands.entity(far).insert(Visibility::Hidden);
    }
}

/// Every pack goes to its distant mesh with its wearer, and glows as they do.
fn keep_packs(
    mut packs: Query<&mut Pack>,
    bodies: Query<(&RainRig, &ChildOf)>,
    looks: Query<&BodyLook>,
    mut vis: Query<&mut Visibility>,
    mut mats: ResMut<Assets<BodyMaterial>>,
) {
    for mut pack in &mut packs {
        let Ok((rig, player)) = bodies.get(pack.body) else { continue };
        let [Some(near), Some(far)] = pack.lods else { continue };
        if pack.far != rig.far() {
            pack.far = rig.far();
            for (e, shown) in [(near, !pack.far), (far, pack.far)] {
                if let Ok(mut v) = vis.get_mut(e) {
                    *v = if shown { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
        }
        let (Some(h), Ok(look)) = (&pack.material, looks.get(player.parent())) else { continue };
        let Some(rim) = mats.get(&look.body).map(|m| m.extension.rim) else { continue };
        if mats.get(h).is_some_and(|m| m.extension.rim != rim)
            && let Some(mut m) = mats.get_mut(h)
        {
            m.extension.rim = rim;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;

    /// Every backpack has a look, every look a model file, and every body with a usual pack the port to hold it.
    #[test]
    fn every_backpack_has_a_model() {
        let look = PackLook::embedded();
        for b in &GameData::embedded().inventory.bags {
            assert!(look.worn("a1", &b.id).is_some(), "{} has no look", b.id);
        }
        let root = crate::config::assets_root();
        for (id, s) in &look.packs {
            let file = root.join(format!("characters/packs/{}.glb", s.model));
            assert!(file.exists(), "{id}: {} is missing", file.display());
            assert!((0.5..=1.3).contains(&s.scale), "{id}: {}", s.scale);
        }
        for (model, id) in &look.usual {
            assert!(look.packs.contains_key(id), "{model}'s usual pack {id}");
            let glb = std::fs::read(root.join(format!("characters/{model}/{model}.glb"))).expect("the body");
            if !super::super::rain::is_lfs_pointer(&glb) {
                let socket = SOCKET.as_bytes();
                assert!(glb.windows(socket.len()).any(|w| w == socket), "{model} has no port");
            }
        }
    }

    /// A raid's empty port stays bare; a mode without backpacks shows the frame's usual pack; other bodies wear none.
    #[test]
    fn a_body_shows_the_pack_its_player_wears() {
        let look = PackLook::embedded();
        let id = |model: &str, pack: &str| look.worn(model, pack).map(|(id, _)| id.to_string());
        assert_eq!(id("a1", NO_PACK), None);
        assert_eq!(id("a1", ""), Some("field".to_string()));
        assert_eq!(id("a1", "bag_hauler"), Some("bag_hauler".to_string()));
        assert_eq!(id("rain", ""), None);
        assert_eq!(id("a1", "no such pack"), None);
    }
}
