//! The battle royale's loot in the game (DIRECTION_LOG 40), through the world loot API (`world_loot`): when the frames
//! step out of their pods the host switches looting on for the match ([`LootRules`]: no map spots, wrecks on) and lays
//! every spot of `br_landfall_loot.ron` ([`SpawnLoot`], a box type each, the spot's id as the key of its roll with
//! the match's seed). Containers are rolled when first opened, and only whoever has one open gets its contents; ground
//! spots lie loose, sent only to players near them. A dead robot's gear stays as its wreck. Back in the lobby (or in
//! another mode) looting goes back to what the command line says.

//!
//! MAG EXTENDERS (design/systems/BR_MAG_UPGRADE.md; `battle_royale.ron` `extenders`): each spot laid has its box type's
//! chance to hold one ([`extender_drops`]). A ground spot's lies with its loot; a container's is put in it before anyone
//! opens it ([`PendingExtenders`], `Container::stock`) and comes out with its roll.

use super::royale;
use crate::world_loot::{LooseRounds, LootRules, SpawnLoot, SpawnWhat};
use bevy::prelude::*;
use std::sync::OnceLock;
use vetf_sim::GameData;
use vetf_sim::inventory::{Item, ItemKind};
use vetf_sim::loot::boxes::BoxKind;
use vetf_sim::royale::extenders::ExtenderDrops;
use vetf_sim::royale::loot::{Spot, SpotsFile};

pub(crate) fn build(app: &mut App) {
    app.init_resource::<PendingExtenders>()
        .add_systems(FixedUpdate, stock_extenders.before(crate::interact::host_interact));
}

/// MAG EXTENDERS waiting for their container to be laid (host): (the spot's id, the extender, ticks left to wait).
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct PendingExtenders(pub Vec<(String, String, u32)>);

/// Ticks an extender waits for its container before it is given up (the container was never laid).
const STOCK_WAIT_TICKS: u32 = 600;

/// What the spots hold of MAG EXTENDERS this match (`seed`): the loose ones to lay beside the ground spots' loot, and
/// (spot id, extender) for the containers.
pub fn extender_drops(
    spots: &[Spot],
    seed: u64,
    drops: &ExtenderDrops,
    data: &GameData,
) -> (Vec<SpawnLoot>, Vec<(String, String)>) {
    let mut loose = Vec::new();
    let mut boxed = Vec::new();
    for s in spots {
        let Some(part) = drops.roll(seed, &s.id, &s.kind) else { continue };
        match data.boxes.boxes.get(&s.kind).map(|b| b.kind) {
            Some(BoxKind::Container) => boxed.push((s.id.clone(), part.to_string())),
            Some(BoxKind::Ground) => {
                // A little to the side of the spot, where the first of its own items lies.
                let side = Vec3::new(s.yaw.cos(), 0.0, -s.yaw.sin()) * 0.45;
                let item = Item::new(0, ItemKind::Part(part.to_string()));
                loose.push(SpawnLoot {
                    at: s.pos() + side,
                    yaw: s.yaw,
                    what: SpawnWhat::Items { items: vec![item], container: None },
                    id: String::new(),
                });
            }
            None => {}
        }
    }
    (loose, boxed)
}

/// Put each waiting MAG EXTENDER in its container once the world loot has laid it (keyed by the spot's id, not opened
/// yet).
fn stock_extenders(mut pending: ResMut<PendingExtenders>, loot: Option<ResMut<crate::world_loot::host::HostLoot>>) {
    if pending.0.is_empty() {
        return;
    }
    let Some(mut loot) = loot else { return };
    let loot = &mut *loot;
    pending.0.retain_mut(|(spot, part, left)| {
        let unopened = loot.containers.iter_mut().find(|c| c.pending.as_ref().is_some_and(|(_, key)| *key == *spot));
        if let Some(c) = unopened {
            c.stock(Item::new(0, ItemKind::Part(part.clone())));
            return false;
        }
        *left = left.saturating_sub(1);
        *left > 0
    });
}

/// The battle royale's loot spots (`battle_royale.ron` `loot.spots_file` in the data folder; none if it is missing or
/// unreadable, said once).
pub fn spots() -> &'static [Spot] {
    static SPOTS: OnceLock<Vec<Spot>> = OnceLock::new();
    SPOTS.get_or_init(|| {
        let path = crate::config::assets_root().join("data").join(&royale().loot.spots_file);
        match std::fs::read_to_string(&path).map(|t| SpotsFile::parse(&t)) {
            Ok(Ok(f)) => f.spots,
            Ok(Err(e)) => {
                error!("{}: {e}", path.display());
                Vec::new()
            }
            Err(e) => {
                error!("{}: {e} (no battle royale loot)", path.display());
                Vec::new()
            }
        }
    })
}

/// The looting rules of a battle royale: loot from code (its spots), not the map's spots; wrecks on; each life's
/// inventory starts from its loadout (the drop's: the frame and the pistol, nothing else), so a bot's finds (put on its
/// loadout) land in its inventory too; no magazines, loose rounds (`battle_royale.ron` `ammo`, DESIGN_DELTAS 98).
pub fn royale_rules() -> LootRules {
    rules_for(&royale().ammo)
}

/// [`royale_rules`] for these ammo rules.
pub fn rules_for(ammo: &vetf_sim::royale::RoyaleAmmo) -> LootRules {
    let loose = ammo.loose_rounds.then_some(LooseRounds { gun_fill: ammo.looted_gun_fill });
    LootRules { enabled: true, spot_modes: vec!["br".into()], wrecks: true, loose, ..default() }
}

/// The loot to lay for the spots: one box of its type at each, keyed by its id.
pub fn spawns(spots: &[Spot]) -> Vec<SpawnLoot> {
    spots
        .iter()
        .map(|s| SpawnLoot { at: s.pos(), yaw: s.yaw, what: SpawnWhat::Box(s.kind.clone()), id: s.id.clone() })
        .collect()
}

/// The spots a match lays: all of them, or those inside `within` (the start circle and a little past it: a match
/// fitted to a small lobby never reaches the rest of the map).
pub fn spots_within(spots: &[Spot], within: Option<&vetf_sim::royale::circle::Circle>) -> Vec<Spot> {
    spots.iter().filter(|s| within.is_none_or(|c| c.contains(Vec2::new(s.at[0], s.at[2])))).cloned().collect()
}

/// Switch looting on for the fight and lay the spots, with the match's MAG EXTENDERS (`seed`), from `host_flow` as the
/// frames step out.
pub(crate) fn start(
    rules: &mut LootRules,
    out: &mut MessageWriter<SpawnLoot>,
    within: Option<&vetf_sim::royale::circle::Circle>,
    (data, seed, pending): (&GameData, u64, &mut PendingExtenders),
) {
    *rules = royale_rules();
    let laid = spots_within(spots(), within);
    let all = spawns(&laid);
    let (loose, boxed) = if royale().ammo.loose_rounds {
        extender_drops(&laid, seed, &royale().extenders, data)
    } else {
        Default::default()
    };
    info!("battle royale loot: {} of {} spots; {} MAG EXTENDERS", all.len(), spots().len(), loose.len() + boxed.len());
    out.write_batch(all);
    out.write_batch(loose);
    pending.0 = boxed.into_iter().map(|(spot, part)| (spot, part, STOCK_WAIT_TICKS)).collect();
}

/// Looting as the command line has it (off unless `--loot`): the lobby, or a mode that does not loot.
pub(crate) fn release(rules: &mut LootRules, cli_loot: bool) {
    let want = LootRules { enabled: cli_loot, ..default() };
    if *rules != want {
        *rules = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;
    use vetf_sim::loot::boxes::BoxKind;

    /// Every spot of the shipped file names a box type of `loot_boxes.ron`; the hot zone has the most; the map has
    /// containers and ground spots, and a few high-tier cases at the hot zone and the sites only.
    #[test]
    fn the_spots_name_real_boxes_and_crowd_the_hot_zone() {
        let d = GameData::embedded();
        let all = spots();
        assert!(all.len() > 200, "{} spots", all.len());
        for s in all {
            assert!(d.boxes.boxes.contains_key(&s.kind), "{}: no box type {}", s.id, s.kind);
        }
        let ground = all.iter().filter(|s| d.boxes.boxes[&s.kind].kind == BoxKind::Ground).count();
        assert!(ground > 50 && ground < all.len() - 50, "{ground} ground spots of {}", all.len());
        let count = |place: &str| all.iter().filter(|s| s.place == place).count();
        let hot = count("SHOWHOME") + count("WORKSITE");
        let site = count("CONTAINER PARK");
        let small = count("SLUICE HOUSE");
        assert!(hot > site * 2 && site > small, "hot {hot}, a site {site}, a small place {small}");
        let caches: Vec<&Spot> = all.iter().filter(|s| s.kind == "br_cache").collect();
        assert!((4..=16).contains(&caches.len()), "{} high-tier cases", caches.len());
        let ids: std::collections::HashSet<&str> = all.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids.len(), all.len(), "ids are unique (they key the rolls)");
        // Laid out as boxes keyed by their ids.
        let out = spawns(all);
        assert_eq!(out.len(), all.len());
        assert!(matches!(&out[0].what, SpawnWhat::Box(k) if *k == all[0].kind) && out[0].id == all[0].id);
        assert_eq!(royale_rules().spot_modes, vec!["br".to_string()]);
        assert!(royale_rules().enabled && royale_rules().wrecks);
        // A match fitted to a small lobby lays only the spots its start circle reaches; without one, all of them.
        assert_eq!(spots_within(all, None).len(), all.len());
        let estate = vetf_sim::royale::circle::Circle::new(Vec2::new(350.0, -650.0), 300.0);
        let near = spots_within(all, Some(&estate));
        assert!(near.len() > 40 && near.len() < all.len() / 2, "{} of {} spots", near.len(), all.len());
        assert!(near.iter().all(|s| estate.contains(Vec2::new(s.at[0], s.at[2]))));
        // No magazines in the battle royale (DESIGN_DELTAS 98): the shipped data says so; extraction keeps them.
        let ammo = vetf_sim::royale::RoyaleFile::embedded().ammo;
        assert!(ammo.loose_rounds);
        assert_eq!(rules_for(&ammo).loose, Some(LooseRounds { gun_fill: ammo.looted_gun_fill }));
        let mags = vetf_sim::royale::RoyaleAmmo { loose_rounds: false, ..ammo };
        assert_eq!(rules_for(&mags).loose, None);
        assert_eq!(LootRules::default().loose, None, "extraction (and --loot) keep magazines");
    }

    /// MAG EXTENDERS on the shipped spots (design/systems/BR_MAG_UPGRADE.md): a few dozen over the map, a ground spot's
    /// laid loose beside it, a container's kept for its contents; never in a MEDICAL BOX; the same match lays the same.
    #[test]
    fn the_spots_hold_a_few_dozen_mag_extenders() {
        let d = GameData::embedded();
        let all = spots();
        let drops = &royale().extenders;
        let (loose, boxed) = extender_drops(all, 77, drops, &d);
        let n = loose.len() + boxed.len();
        assert!((15..=55).contains(&n), "{n} extenders over the map");
        assert!(!loose.is_empty() && !boxed.is_empty());
        let kind_of = |id: &str| all.iter().find(|s| s.id == id).map(|s| s.kind.as_str()).unwrap();
        for (spot, part) in &boxed {
            assert_eq!(d.boxes.boxes[kind_of(spot)].kind, BoxKind::Container);
            assert_ne!(kind_of(spot), "br_medical");
            assert!(vetf_sim::inventory::extender::is_extender(&d, part));
        }
        for l in &loose {
            let SpawnWhat::Items { items, container: None } = &l.what else { panic!("laid loose: {l:?}") };
            assert!(matches!(&items[..], [Item { kind: ItemKind::Part(p), .. }] if p.starts_with("mag_ext_")));
            let near = all.iter().filter(|s| s.pos().distance(l.at) < 0.5).collect::<Vec<_>>();
            assert!(near.iter().any(|s| d.boxes.boxes[&s.kind].kind == BoxKind::Ground), "beside a ground spot");
        }
        assert_eq!(extender_drops(all, 77, drops, &d), (loose, boxed), "the same match, the same extenders");
        assert_eq!(extender_drops(all, 77, &ExtenderDrops::default(), &d).0.len(), 0, "omitted: none");
    }

    /// The host puts a waiting extender in its container once the world loot has laid it (still unopened), and gives up
    /// on one whose container never comes.
    #[test]
    fn a_waiting_extender_goes_into_its_container() {
        use crate::world_loot::host::HostLoot;
        use vetf_sim::inventory::Grid;
        use vetf_sim::inventory::world::{Container, ContainerLook, LootSource};
        let mut app = App::new();
        app.init_resource::<HostLoot>().add_systems(Update, stock_extenders);
        app.insert_resource(PendingExtenders(vec![
            ("case_1".into(), "mag_ext_3".into(), 3),
            ("never".into(), "mag_ext_1".into(), 2),
        ]));
        app.update();
        assert_eq!(app.world().resource::<PendingExtenders>().0.len(), 2, "nothing laid yet: they wait");
        let mut c = Container::new(5, "HIGH-TIER CASE", ContainerLook::Crate, Vec3::ZERO, 0.0, Grid::new(7, 4));
        c.pending = Some((LootSource::Box { kind: "br_cache".into() }, "case_1".into()));
        app.world_mut().resource_mut::<HostLoot>().containers.push(c);
        app.update();
        let loot = app.world().resource::<HostLoot>();
        assert!(matches!(&loot.containers[0].grid.items[..], [p] if p.item.kind == ItemKind::Part("mag_ext_3".into())));
        assert!(app.world().resource::<PendingExtenders>().0.is_empty(), "stocked, and the other given up");
    }
}
