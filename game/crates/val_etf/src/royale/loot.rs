//! The battle royale's loot in the game (DIRECTION_LOG 40), through the world loot API (`world_loot`): when the frames
//! step out of their pods the host switches looting on for the match ([`LootRules`]: no map spots, wrecks on) and lays
//! every spot of `br_landfall_loot.ron` ([`SpawnLoot`], a box type each, the spot's id as the key of its roll with
//! the match's seed). Containers are rolled when first opened, and only whoever has one open gets its contents; ground
//! spots lie loose, sent only to players near them. A dead robot's gear stays as its wreck. Back in the lobby (or in
//! another mode) looting goes back to what the command line says.

use super::royale;
use crate::world_loot::{LooseRounds, LootRules, SpawnLoot, SpawnWhat};
use bevy::prelude::*;
use std::sync::OnceLock;
use vetf_sim::royale::loot::{Spot, SpotsFile};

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

/// Switch looting on for the fight and lay the spots (from `host_flow` as the frames step out).
pub(crate) fn start(rules: &mut LootRules, out: &mut MessageWriter<SpawnLoot>) {
    *rules = royale_rules();
    let all = spawns(spots());
    info!("battle royale loot: {} spots", all.len());
    out.write_batch(all);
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
        // No magazines in the battle royale (DESIGN_DELTAS 98): the shipped data says so; extraction keeps them.
        let ammo = vetf_sim::royale::RoyaleFile::embedded().ammo;
        assert!(ammo.loose_rounds);
        assert_eq!(rules_for(&ammo).loose, Some(LooseRounds { gun_fill: ammo.looted_gun_fill }));
        let mags = vetf_sim::royale::RoyaleAmmo { loose_rounds: false, ..ammo };
        assert_eq!(rules_for(&mags).loose, None);
        assert_eq!(LootRules::default().loose, None, "extraction (and --loot) keep magazines");
    }
}
