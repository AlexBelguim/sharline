//! Every client's view of the world's loot: the loose items (a slow turn and bob over a glow ring in their category's
//! colour; a gun as its own model), the loot boxes the game draws (their container prop), the wrecks, and the F prompt
//! for loot ("Pick up AR-7 MAKO", "Open SUPPLY CRATE"), which wins over a door's or a pick-up's when it is nearer.

use crate::AppState;
use crate::config::Data;

use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::inventory::world::{ContainerLook, LootTarget, loot_target};
use vetf_sim::inventory::{Category, Item, ItemKind};

pub struct DrawLootPlugin;

impl Plugin for DrawLootPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (draw_items, draw_containers, spin_items, loot_prompt.before(crate::interact::find_prompt))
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
    }
}

/// An item's name for the prompt and the screen ("AR-7 MAKO", "30-RND STANAG", "GAUZE").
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
        ItemKind::Halo(id) => data.armor.preset(id).map_or(id.clone(), |p| p.name.clone()),
        ItemKind::Rig(id) => data.inventory.rig(id).map_or(id.clone(), |r| r.name.clone()),
        ItemKind::Bag { id, .. } => data.inventory.bag(id).map_or(id.clone(), |b| b.name.clone()),
        ItemKind::Key(id) => data.loot.keys.iter().find(|k| k.id == *id).map_or(id.clone(), |k| k.label.clone()),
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
        let gun_model = match &l.item.kind {
            ItemKind::Gun { weapon, .. } => crate::weapon_models::ModelData::embedded()
                .guns
                .iter()
                .find(|g| g.weapon == *weapon)
                .map(|g| g.base.clone()),
            _ => None,
        };
        let phase = (l.id % 97) as f32 * 0.37;
        let place = Transform::from_translation(base).with_rotation(Quat::from_rotation_y(l.yaw));
        match gun_model {
            Some(path) => {
                commands.spawn((
                    Name::new("Loot gun"),
                    ItemLook { of: e, base, phase },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    place,
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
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

/// Loose items turn slowly and bob, so they read as loot from afar.
fn spin_items(time: Res<Time>, mut looks: Query<(&ItemLook, &mut Transform)>) {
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

/// The F prompt for loot: the nearest loose item or container in reach.
#[allow(clippy::type_complexity)]
fn loot_prompt(
    data: Res<Data>,
    control: Res<crate::client::LocalControl>,
    me: Query<(&PlayerMove, Option<&Vitals>), With<Controlled>>,
    items: Query<&WorldItem>,
    containers: Query<&WorldContainer>,
    mut out: ResMut<LootPrompt>,
) {
    let want = (|| {
        let (mv, v) = me.iter().next()?;
        if v.is_some_and(|v| v.health.dead) || (items.is_empty() && containers.is_empty()) {
            return None;
        }
        let item_pts: Vec<(u32, Vec3)> = items.iter().map(|w| (w.0.id, w.0.pos)).collect();
        let cont_pts: Vec<(u32, Vec3)> = containers.iter().map(|c| (c.id, c.pos)).collect();
        let dir = vetf_sim::input::view_dir(control.yaw, control.pitch);
        let (t, d) = loot_target(&data.interact, &item_pts, &cont_pts, mv.0.eye_pos(), dir)?;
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
