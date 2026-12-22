//! Every client's view of the world's loot: the loose items (a slow turn and bob over a glow ring in their category's
//! colour, but lying still and unlit in a match with the loot scanner, [`settle_items`]; each as its item model from `item_visuals.ron`, dressed as it says: an ammo box's band colour and tier
//! pips, the nodes hidden on the ground; a box in its footprint where no model exists yet), the loot boxes the game
//! draws (their container prop), the wrecks, and the F prompt for loot ("Pick up AR-7 MAKO", "Open SUPPLY CRATE"),
//! which wins over a door's or a pick-up's when it is nearer.

use crate::AppState;
use crate::config::Data;

use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::inventory::world::{ContainerLook, LootTarget, loot_target};
use vetf_sim::inventory::{Category, Item, ItemKind};
use vetf_sim::item_visuals::ItemVisuals;

pub struct DrawLootPlugin;

impl Plugin for DrawLootPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                draw_items,
                dress_items,
                draw_containers,
                (settle_items, spin_items).chain(),
                loot_prompt.before(crate::interact::find_prompt),
            )
                .run_if(in_state(AppState::InGame)),
        )
        .init_resource::<LootPrompt>();
    }
}

/// The F prompt the loot would show, and how far its target is (`interact::find_prompt` shows it when it is nearer
/// than any door or pick-up).
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct LootPrompt(pub Option<(String, f32)>);

/// A loose item's drawn look, and the entity it draws.
#[derive(Component)]
struct ItemLook {
    of: Entity,
    base: Vec3,
    phase: f32,
}

/// Where a loose item lies, once its model is there and laid down ([`settle_items`]): what a loot scan lights.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ItemBox {
    pub of: Entity,
    pub at: super::cabinet::Turned,
}

/// An item model's scene still to dress once it has spawned (`item_visuals.ron`): the nodes to hide on the ground,
/// the tier pips past the tier, the material whose base colour is the ammo type's.
#[derive(Component, Debug, Clone, PartialEq)]
struct Dress {
    hide: Vec<String>,
    pips: Option<(String, u8)>,
    tint: Option<(String, Color)>,
}

/// A node named `<..><suffix><n>` with `n` over `tier`: a tier pip to hide.
fn pip_above(name: &str, suffix: &str, tier: u8) -> bool {
    name.rfind(suffix).and_then(|i| name[i + suffix.len()..].parse::<u8>().ok()).is_some_and(|n| n > tier)
}

/// A container's drawn look.
#[derive(Component)]
struct BoxLook(Entity);

/// A category's colour (the glow ring under a loose item, the screen's item tiles).
pub fn category_color(c: Category) -> Color {
    match c {
        Category::Guns => Color::srgb(0.95, 0.62, 0.20),
        Category::Parts => Color::srgb(0.55, 0.75, 0.95),
        Category::Mags => Color::srgb(0.85, 0.80, 0.45),
        Category::Rounds => Color::srgb(0.90, 0.72, 0.40),
        Category::Meds => Color::srgb(0.95, 0.35, 0.40),
        Category::Throw => Color::srgb(0.60, 0.85, 0.50),
        Category::Gear => Color::srgb(0.20, 0.86, 0.81),
        Category::Keys => Color::srgb(0.95, 0.42, 0.08),
        Category::Materials => Color::srgb(0.70, 0.58, 0.96),
    }
}

/// An item's name for the prompt and the screen ("AR-7 MAKO", "30-RND STANAG", "SEALANT").
pub fn item_name(item: &Item, data: &vetf_sim::GameData) -> String {
    let n = match &item.kind {
        ItemKind::Gun { weapon, .. } => data.weapon(weapon).map_or(weapon.clone(), |w| w.name.clone()),
        ItemKind::Part(id) => data.attachment(id).map_or(id.clone(), |a| a.display_name().to_string()),
        ItemKind::Mag(m) => data.attachment(&m.part).map_or(m.part.clone(), |a| a.display_name().to_string()),
        ItemKind::Rounds { class, ammo } => {
            let label = data
                .weapons
                .weapons
                .iter()
                .find(|w| w.cls == *class)
                .and_then(|w| data.ammo_for(w, *ammo))
                .map_or("ROUNDS".to_string(), |a| a.label);
            format!("{} {label}", class_label(*class))
        }
        ItemKind::Heal(id) => data.items.items.iter().find(|i| i.id == *id).map_or(id.clone(), |i| i.label.clone()),
        ItemKind::Throw(k) => format!("{k:?}"),
        ItemKind::Tank(g) => format!("SHIELD PORT {}", crate::loadout::text::grade_numeral(*g)),
        ItemKind::Rig(id) => data.inventory.rig(id).map_or(id.clone(), |r| r.name.clone()),
        ItemKind::Bag { id, .. } => data.inventory.bag(id).map_or(id.clone(), |b| b.name.clone()),
        ItemKind::Key(id) => data.loot.keys.iter().find(|k| k.id == *id).map_or(id.clone(), |k| k.label.clone()),
        ItemKind::Material(id) => data.inventory.material(id).map_or(id.clone(), |m| m.name.clone()),
    };
    n.to_uppercase()
}

/// A weapon class's rounds ("5.56", "9MM").
pub fn class_label(c: vetf_sim::data::WeaponClass) -> &'static str {
    use vetf_sim::data::WeaponClass::*;
    match c {
        Smg => "SMG",
        LightAssault | AssaultRifle | HeavyAssault => "RIFLE",
        Shotgun => "12G",
        Dmr => "DMR",
        BoltSniper => "SNIPER",
        Launcher => "40MM",
        Pistol => "PISTOL",
        HandCannon => ".50",
        Energy => "CELL",
    }
}

fn draw_items(
    mut commands: Commands,
    server: Res<AssetServer>,
    data: Res<Data>,
    added: Query<(Entity, &WorldItem), Added<WorldItem>>,
    live: Query<(), With<WorldItem>>,
    looks: Query<(Entity, &ItemLook)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (e, w) in &added {
        let l = &w.0;
        let color = category_color(l.item.category());
        let base = l.pos + Vec3::Y * 0.22;
        let ring = materials.add(StandardMaterial {
            base_color: color.with_alpha(0.55),
            emissive: LinearRgba::from(color) * 2.0,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        commands.spawn((
            Name::new("Loot glow"),
            ItemLook { of: e, base: l.pos + Vec3::Y * 0.02, phase: -1.0 },
            Mesh3d(meshes.add(Annulus::new(0.18, 0.24))),
            MeshMaterial3d(ring),
            Transform::from_translation(l.pos + Vec3::Y * 0.02)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            DespawnOnExit(AppState::InGame),
        ));
        // The item's own model (item_visuals.ron), else a gun's base model (weapon_models.ron), else a box.
        let look = ItemVisuals::embedded().look_kind(&l.item.kind);
        let model = match look.as_ref().and_then(|v| v.model.map(|m| (m.to_string(), v.centre))) {
            Some(m) => Some(m),
            None => match &l.item.kind {
                ItemKind::Gun { weapon, .. } => crate::weapon_models::ModelData::embedded()
                    .guns
                    .iter()
                    .find(|g| g.weapon == *weapon)
                    .map(|g| (g.base.clone(), 0.0)),
                _ => None,
            },
        };
        let phase = (l.id % 97) as f32 * 0.37;
        let place = Transform::from_translation(base).with_rotation(Quat::from_rotation_y(l.yaw));
        match model {
            Some((path, centre)) => {
                // Turned about its middle: the scene sits `centre` below its parent.
                let base = l.pos + Vec3::Y * (0.12 + centre);
                let dress = look.as_ref().map(|v| Dress {
                    hide: v.ground_hide.to_vec(),
                    pips: v.pips.map(|(s, t)| (s.to_string(), t)),
                    tint: v.tint.map(|(m, (r, g, b))| (m.to_string(), Color::linear_rgb(r, g, b))),
                });
                let mut scene = commands.spawn((
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_xyz(0.0, -centre, 0.0),
                    Visibility::Inherited,
                ));
                if let Some(d) = dress.filter(|d| !d.hide.is_empty() || d.pips.is_some() || d.tint.is_some()) {
                    scene.insert(d);
                }
                let scene = scene.id();
                commands
                    .spawn((
                        Name::new("Loot item"),
                        ItemLook { of: e, base, phase },
                        Transform::from_translation(base).with_rotation(Quat::from_rotation_y(l.yaw)),
                        Visibility::Inherited,
                        DespawnOnExit(AppState::InGame),
                    ))
                    .add_child(scene);
            }
            None => {
                // A small case in the item's footprint (a tenth of a metre a cell), in its category's colour.
                let (w, h) = l.item.size(&data.inventory, &data);
                let size = Vec3::new(w as f32 * 0.1, 0.08 + 0.02 * h as f32, h as f32 * 0.1);
                let mat = materials.add(StandardMaterial {
                    base_color: color.mix(&Color::srgb(0.12, 0.13, 0.15), 0.55),
                    emissive: LinearRgba::from(color) * 0.25,
                    perceptual_roughness: 0.6,
                    ..default()
                });
                commands.spawn((
                    Name::new("Loot item"),
                    ItemLook { of: e, base, phase },
                    Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
                    MeshMaterial3d(mat),
                    place,
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
    }
    for (look, of) in &looks {
        if !live.contains(of.of) {
            commands.entity(look).despawn();
        }
    }
}

/// Dress an item model once its scene has spawned: hide the nodes it hides on the ground and the tier pips past its
/// tier, and give the band material the ammo type's colour (a copy of the material, so other boxes keep theirs).
fn dress_items(
    mut commands: Commands,
    dressing: Query<(Entity, &Dress)>,
    children: Query<&Children>,
    names: Query<&Name>,
    mats: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (root, d) in &dressing {
        let all: Vec<Entity> = children.iter_descendants(root).collect();
        if all.is_empty() {
            continue;
        }
        let mut tinted: Option<Handle<StandardMaterial>> = None;
        for e in all {
            if let Ok(n) = names.get(e) {
                let n = n.as_str();
                let pip = d.pips.as_ref().is_some_and(|(suffix, tier)| pip_above(n, suffix, *tier));
                if pip || d.hide.iter().any(|s| n.ends_with(s.as_str())) {
                    commands.entity(e).insert(Visibility::Hidden);
                }
            }
            if let Some((name, color)) = &d.tint
                && let Ok((m, handle)) = mats.get(e)
                && m.0 == *name
            {
                if tinted.is_none() {
                    tinted = materials.get(&handle.0).cloned().map(|mut mat| {
                        mat.base_color = *color;
                        materials.add(mat)
                    });
                }
                if let Some(h) = &tinted {
                    commands.entity(e).insert(MeshMaterial3d(h.clone()));
                }
            }
        }
        commands.entity(root).remove::<Dress>();
    }
}

/// How a thing with the bounds `lo..hi` (its own axes, about its root) comes to rest: the turn it is laid down with and
/// how far its root goes above the floor. A `long` one (a gun, modelled as it is held) goes on its side, turned about
/// its longest level axis; anything else stands on its base.
fn rest_pose(lo: Vec3, hi: Vec3, long: bool) -> (Quat, f32, Vec3, Vec3) {
    let turn = match long {
        true if hi.x - lo.x > hi.z - lo.z => Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        true => Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        false => Quat::IDENTITY,
    };
    let (a, b) = (turn * lo, turn * hi);
    let (a, b) = (a.min(b), a.max(b));
    (turn, -a.y, a, b)
}

/// With the loot scanner loose loot gives no sign of its own (DIRECTION_LOG 88): it lies still on the floor, with no
/// ring under it. Once an item's model is there it is laid down, and its box kept for the scan ([`ItemBox`]).
#[allow(clippy::type_complexity)]
fn settle_items(
    mut commands: Commands,
    matches: Query<&MatchState>,
    items: Query<&WorldItem>,
    mut looks: Query<(Entity, &ItemLook, &mut Transform, &mut Visibility), Without<ItemBox>>,
    dressing: Query<(), With<Dress>>,
    children: Query<&Children>,
    meshes: Query<(&GlobalTransform, Option<&bevy::camera::primitives::Aabb>, &InheritedVisibility), With<Mesh3d>>,
    roots: Query<&GlobalTransform>,
) {
    if !matches.iter().any(super::scanner::has_scanner) {
        return;
    }
    for (e, look, mut tf, mut vis) in &mut looks {
        if look.phase < 0.0 {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        let (Ok(item), Ok(root)) = (items.get(look.of), roots.get(e)) else { continue };
        let all: Vec<Entity> = std::iter::once(e).chain(children.iter_descendants(e)).collect();
        if all.iter().any(|x| dressing.contains(*x)) {
            continue;
        }
        let back = root.affine().inverse();
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let mut waiting = false;
        for (at, aabb, shown) in all.iter().filter_map(|x| meshes.get(*x).ok()) {
            let Some(b) = aabb else {
                waiting = true;
                break;
            };
            if !shown.get() {
                continue;
            }
            let to_root = back * at.affine();
            for c in crate::harbour::mesh::box_corners(b.min().into(), b.max().into()) {
                let p = to_root.transform_point3(c);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        // (its model is still loading)
        if waiting || lo.x > hi.x {
            continue;
        }
        let gun = matches!(item.0.item.kind, ItemKind::Gun { .. });
        let (turn, up, a, b) = rest_pose(lo, hi, gun);
        let yaw = Quat::from_rotation_y(item.0.yaw);
        *tf = Transform::from_translation(item.0.pos + Vec3::Y * up).with_rotation(yaw * turn);
        let at = super::cabinet::Turned {
            mid: tf.translation + yaw * ((a + b) * 0.5),
            axes: [yaw * Vec3::X, Vec3::Y, yaw * Vec3::Z],
            half: (b - a) * 0.5,
        };
        commands.entity(e).insert(ItemBox { of: look.of, at });
    }
}

/// Loose items turn slowly and bob, so they read as loot from afar (not with the loot scanner: [`settle_items`]).
fn spin_items(time: Res<Time>, matches: Query<&MatchState>, mut looks: Query<(&ItemLook, &mut Transform)>) {
    if matches.iter().any(super::scanner::has_scanner) {
        return;
    }
    let t = time.elapsed_secs();
    for (l, mut tf) in &mut looks {
        if l.phase < 0.0 {
            continue;
        }
        tf.translation = l.base + Vec3::Y * (0.04 * (t * 1.6 + l.phase).sin());
        tf.rotation = Quat::from_rotation_y(t * 0.6 + l.phase);
    }
}

fn draw_containers(
    mut commands: Commands,
    server: Res<AssetServer>,
    added: Query<(Entity, &WorldContainer), Added<WorldContainer>>,
    live: Query<(), With<WorldContainer>>,
    looks: Query<(Entity, &BoxLook)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (e, c) in &added {
        let place = Transform::from_translation(c.pos).with_rotation(Quat::from_rotation_y(c.yaw));
        match (&c.look, &c.prop) {
            (ContainerLook::Prop, _) => {}
            (ContainerLook::Wreck, _) | (_, None) => {
                // A wreck: a dark heap with an orange stripe (no model yet).
                let dark = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.10, 0.11, 0.12),
                    perceptual_roughness: 0.8,
                    ..default()
                });
                let stripe = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.95, 0.42, 0.08),
                    emissive: LinearRgba::rgb(0.9, 0.3, 0.04),
                    ..default()
                });
                commands
                    .spawn((
                        Name::new("Wreck"),
                        BoxLook(e),
                        place,
                        Visibility::Inherited,
                        DespawnOnExit(AppState::InGame),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.9, 0.35, 0.6))),
                            MeshMaterial3d(dark),
                            Transform::from_xyz(0.0, 0.175, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.92, 0.04, 0.62))),
                            MeshMaterial3d(stripe),
                            Transform::from_xyz(0.0, 0.3, 0.0),
                        ));
                    });
            }
            // a container built from the kit: `cabinet` draws it
            (ContainerLook::Crate, Some(prop)) if super::cabinet::art(prop).is_some() => {}
            (ContainerLook::Crate, Some(prop)) => {
                let path = format!("props/containers/{prop}/{prop}.glb");
                commands.spawn((
                    Name::new(format!("Loot box {}", c.name)),
                    BoxLook(e),
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    place,
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
    }
    for (look, of) in &looks {
        if !live.contains(of.0) {
            commands.entity(look).despawn();
        }
    }
}

/// The F prompt for loot: the nearest loose item or container in reach. With the loot scanner only what can be opened
/// this match prompts, as the host told us of what is near ([`super::scanner::LootScan::near`]).
#[allow(clippy::type_complexity)]
fn loot_prompt(
    data: Res<Data>,
    control: Res<crate::client::LocalControl>,
    me: Query<(&PlayerMove, Option<&Vitals>), With<Controlled>>,
    items: Query<&WorldItem>,
    containers: Query<&WorldContainer>,
    matches: Query<&MatchState>,
    scan: Res<super::scanner::LootScan>,
    mut out: ResMut<LootPrompt>,
) {
    let want = (|| {
        let (mv, v) = me.iter().next()?;
        if v.is_some_and(|v| v.health.dead) || (items.is_empty() && containers.is_empty()) {
            return None;
        }
        let item_pts: Vec<(u32, Vec3)> = items.iter().map(|w| (w.0.id, w.0.pos)).collect();
        let cabinet = |c: &WorldContainer| super::cabinet::cabinet_of(c).is_some();
        let scanner = matches.iter().any(super::scanner::has_scanner);
        let live = |id: u32, k: usize| !scanner || scan.near(id, k);
        let cont_pts: Vec<(u32, Vec3)> = containers
            .iter()
            .filter(|c| !cabinet(c) && c.boxes.is_empty() && (c.look == ContainerLook::Wreck || live(c.id, 0)))
            .map(|c| (c.id, c.pos))
            .collect();
        let dir = vetf_sim::input::view_dir(control.yaw, control.pitch);
        let eye = mv.0.eye_pos();
        // a cabinet's part (the same as the host's F)
        let reach = data.interact.reach_m + vetf_sim::inventory::world::CONTAINER_REACH_EXTRA_M;
        let cabs = containers
            .iter()
            .filter(|c| cabinet(c))
            .filter_map(|c| Some((c.id, c.prop.as_deref()?, c.pos, c.yaw, c.parts_open)));
        let fixed = containers.iter().filter(|c| !c.boxes.is_empty()).map(|c| (c.id, c.yaw, c.boxes.as_slice()));
        let part = super::cabinet::aimed_part(cabs, fixed, eye, dir, reach).filter(|(id, k, _)| live(*id, *k));
        let plain = loot_target(&data.interact, &item_pts, &cont_pts, eye, dir);
        if let Some((id, k, d)) = part
            && plain.is_none_or(|p| d < p.1)
        {
            let c = containers.iter().find(|c| c.id == id)?;
            if let Some(b) = c.boxes.get(k) {
                return Some((format!("Open {}", b.name), d));
            }
            let art = super::cabinet::cabinet_of(c)?;
            let open = k < 32 && c.parts_open & (1 << k) != 0;
            return Some((super::cabinet::prompt(art, &c.name, k, open, c.empty), d));
        }
        let (t, d) = plain?;
        prompt_text(t, &items, &containers, &data).map(|s| (s, d))
    })();
    if out.0 != want {
        out.0 = want;
    }
}

fn prompt_text(
    t: LootTarget,
    items: &Query<&WorldItem>,
    containers: &Query<&WorldContainer>,
    data: &vetf_sim::GameData,
) -> Option<String> {
    match t {
        LootTarget::Item(id) => {
            items.iter().find(|w| w.0.id == id).map(|w| format!("Pick up {}", item_name(&w.0.item, data)))
        }
        LootTarget::Container(id) => containers.iter().find(|c| c.id == id).map(|c| {
            let verb = if c.look == ContainerLook::Wreck { "Search" } else { "Open" };
            if c.empty { format!("{verb} {} (empty)", c.name) } else { format!("{verb} {}", c.name) }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::data::{AmmoChoice, AmmoKind, WeaponClass};
    use vetf_sim::throwable::ThrowKind;

    /// An ammo box shows as many pips as its tier: the ones past it are hidden.
    #[test]
    fn tier_pips_past_the_tier_are_hidden() {
        assert!(pip_above("AmmoBox_Pip_3", "_Pip_", 2));
        assert!(!pip_above("AmmoBox_Pip_2", "_Pip_", 2));
        assert!(!pip_above("AmmoBox_Pip_1", "_Pip_", 1));
        assert!(!pip_above("AmmoBox_Body", "_Pip_", 1));
    }

    /// With the loot scanner a gun lies on its side and the rest stand on their base, all of them on the floor.
    #[test]
    fn loose_loot_comes_to_rest_on_the_floor() {
        // a rifle along z, its grip below its origin
        let (turn, up, a, b) = rest_pose(Vec3::new(-0.03, -0.15, -0.5), Vec3::new(0.03, 0.1, 0.3), true);
        assert!((up + a.y).abs() < 1e-6, "its lowest point is on the floor");
        assert!((b.y - a.y - 0.06).abs() < 1e-5, "as high as it is thick: {}", b.y - a.y);
        assert!((turn * Vec3::Z).abs_diff_eq(Vec3::Z, 1e-6), "still along z");
        // the same along x
        let (_, _, a, b) = rest_pose(Vec3::new(-0.5, -0.15, -0.03), Vec3::new(0.3, 0.1, 0.03), true);
        assert!((b.y - a.y - 0.06).abs() < 1e-5 && (b.x - a.x - 0.8).abs() < 1e-5);
        // a box about its middle
        let (turn, up, ..) = rest_pose(Vec3::splat(-0.1), Vec3::splat(0.1), false);
        assert_eq!((turn, up), (Quat::IDENTITY, 0.1));
    }

    /// The loot finds its item models: a shield tank is the tank of its grade, loose rounds are their class's box with the type's
    /// band and the tier's pips, a molotov hides its lit rag on the ground; an item with no model yet falls back to a
    /// box (no look).
    #[test]
    fn loot_items_find_their_models_and_dressing() {
        let v = ItemVisuals::embedded();
        let tank = v.look_kind(&ItemKind::Tank(3)).expect("a shield tank has a look");
        assert!(tank.model.is_some_and(|m| m.contains("port_iii")), "{:?}", tank.model);
        let ap2 = AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 2 };
        let rounds = v.look_kind(&ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo: ap2 }).expect("rounds");
        assert_eq!(rounds.pips.map(|p| p.1), Some(2));
        assert!(rounds.tint.is_some_and(|(m, _)| m == "M_Item_AmmoBand"));
        let molotov = v.look_kind(&ItemKind::Throw(ThrowKind::Molotov)).expect("molotov");
        assert!(molotov.ground_hide.iter().any(|h| h == "_Flame"));
        for pending in &v.pending {
            if let Some(id) = pending.strip_prefix("rig:") {
                assert!(v.look_kind(&ItemKind::Rig(id.into())).is_none(), "{pending}: a box until it has a model");
            }
        }
    }
}
