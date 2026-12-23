//! The raid on the host: who drops in where, the switches, the extracts and the key items (see the module doc).

use super::{RaidOut, raid_seconds, tick_hz};
use crate::config::{CurrentLevel, Data};
use crate::server::{ServerPlayer, is_hosting, loadout_fuel};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::input::native::ActionState;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::raid::{FrameUpgrades, RaidSeat, RaidState, SeatCountdown};
use vetf_net::*;
use vetf_sim::input::Buttons;
use vetf_sim::inventory::raid::Port;
use vetf_sim::items::ItemState;
use vetf_sim::movement::MoveState;
use vetf_sim::raid::switches::{Holder, Holds};
use vetf_sim::raid::{RaidEvent, RaidPlan, RaidPlayer, RaidRun, World, plan_for, seeded, to_design};

pub(super) fn build(app: &mut App) {
    app.init_resource::<RaidHost>()
        .add_systems(FixedUpdate, raid_looting.before(crate::server::respawn_players).run_if(is_hosting))
        .add_systems(FixedUpdate, fill_with_bots.run_if(is_hosting))
        .add_systems(FixedUpdate, mark_loadouts.after(crate::server::respawn_players).run_if(is_hosting));
    app.add_systems(
        FixedUpdate,
        host_raid.after(crate::server::respawn_players).in_set(SimSystems::Resolve).run_if(is_hosting),
    );
}

/// A raid from the menu loots, with the loot scanner ([`vetf_net::MatchSettings::raid`]); afterwards looting is as the command line has it.
pub(crate) fn raid_looting(
    matches: Query<&MatchState>,
    cli: Res<crate::config::Cli>,
    mut rules: ResMut<crate::world_loot::LootRules>,
    mut ours: Local<bool>,
) {
    let raid = matches.iter().next().is_some_and(crate::world_loot::scanner::has_scanner);
    if raid && !(rules.enabled && rules.scanner) {
        *rules = crate::world_loot::LootRules { enabled: true, scanner: true, ..default() };
        *ours = true;
    } else if !raid && *ours {
        *rules = crate::world_loot::LootRules::from_cli(&cli);
        *ours = false;
    }
}

/// Raids and the campaign have their own rules for vials, repairs and spare shields (DIRECTION_LOG 93): every loadout put on
/// there says so, and none elsewhere.
pub(crate) fn mark_loadouts(matches: Query<&MatchState>, mut players: Query<&mut PlayerLoadout>) {
    let Some(m) = matches.iter().next() else { return };
    let raid = crate::world_loot::scanner::has_scanner(m) || m.mode.is_campaign();
    for mut l in &mut players {
        if l.0.raid != raid {
            l.0.raid = raid;
        }
    }
}

/// A raid's lobby opens with `raid.ron` `setup.bots`, once the host is in; after that ADD BOT and REMOVE BOT are the
/// host's.
fn fill_with_bots(
    matches: Query<(Entity, &MatchState)>,
    humans: Query<(), (With<ServerPlayer>, Without<crate::bots::Bot>)>,
    mut requests: ResMut<crate::bots::BotRequests>,
    mut filled: Local<Option<Entity>>,
) {
    let Some((e, m)) = matches.iter().next() else { return };
    if !m.settings.raid || m.phase != MatchPhase::Lobby || *filled == Some(e) || humans.is_empty() {
        return;
    }
    *filled = Some(e);
    let bots = vetf_sim::raid::data::RaidData::get().setup.bots as usize;
    requests.0.extend(std::iter::repeat_n(crate::bots::BotRequest::Add, bots));
}

/// Whether everyone's raid is over: each player (bots aside) is out or dead for good.
fn all_done(players: impl Iterator<Item = (bool, bool)>) -> bool {
    let mut any = false;
    for (bot, done) in players {
        if !bot {
            any = true;
            if !done {
                return false;
            }
        }
    }
    any
}

/// What the host keeps of the raid.
#[derive(Resource, Default)]
pub(crate) struct RaidHost {
    /// The raid: the level's name and the raid clock's start tick (a RESTART MATCH is a new raid).
    key: Option<(String, u32)>,
    plan: Option<RaidPlan>,
    run: RaidRun,
    holds: Holds,
    /// Who was dead last tick (one alive now just (re)spawned: they drop in at the raid's spawns).
    was_dead: HashMap<u64, bool>,
    /// The pick-ups' layout the key items were laid in (`HostPickups` lays its own afresh on a new phase).
    keys_for: Option<u64>,
}

/// A player as the raid sees them.
type RaidRow = (
    Entity,
    &'static PlayerId,
    &'static PlayerInfo,
    &'static mut Vitals,
    &'static mut PlayerMove,
    &'static mut PlayerLook,
    &'static mut PlayerItems,
    &'static PlayerLoadout,
    Option<&'static ActionState<PlayerInput>>,
    Option<&'static crate::bots::BotControl>,
    Option<&'static mut RaidSeat>,
    Option<&'static FrameUpgrades>,
    Option<&'static PlayerInventory>,
);

/// A raid's players are spread over its spawns within this much of the farthest from those already down (m).
const SPAWN_SLACK_M: f32 = 25.0;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn host_raid(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    loot: Res<crate::world_loot::LootRules>,
    mut host: ResMut<RaidHost>,
    mut out: ResMut<RaidOut>,
    mut matches: Query<(Entity, &mut MatchState, Option<&MatchClock>, Option<&mut RaidState>)>,
    // (a boss's crew is not in the raid: no seat, no spawn, no way out)
    mut players: Query<RaidRow, (With<ServerPlayer>, Without<crate::boss::host::BossCrew>)>,
    mut pickups: ResMut<crate::interact::HostPickups>,
    mut commands: Commands,
) {
    let Some(level) = level else { return };
    let Some((match_entity, mut m, clock, state)) = matches.iter_mut().next() else { return };
    let Some(mut state) = state else {
        commands.entity(match_entity).insert(RaidState::default());
        return;
    };
    for r in &players {
        if r.10.is_none() {
            commands.entity(r.0).insert(RaidSeat::default());
        }
        if r.11.is_none() {
            commands.entity(r.0).insert(FrameUpgrades::default());
        }
    }
    let clock = clock.map(|c| c.0).unwrap_or_default();
    let live = m.phase == MatchPhase::Live && loot.enabled && !m.mode.is_royale();
    let key = live.then(|| (level.name.clone(), clock.start_tick));
    let host = &mut *host;
    if host.key != key {
        // A new raid (or none): the plan, the counters, the log and the seats start over.
        host.plan = key.as_ref().and_then(|_| plan_for(&level.name, &level));
        if let Some(p) = &host.plan {
            info!(
                "raid on {}: {} spawns, {} extracts, {} switches, {} key items",
                p.map,
                p.spawns.len(),
                p.extracts.len(),
                p.switches.len(),
                p.keys.len()
            );
        }
        host.run = host.plan.as_ref().map(RaidRun::new).unwrap_or_default();
        host.holds = Holds::default();
        host.key = key;
        host.keys_for = None;
        out.0.clear();
        let fresh = RaidState {
            active: host.plan.is_some(),
            map: host.plan.as_ref().map(|p| p.map.clone()).unwrap_or_default(),
            used: host.run.used.clone(),
            fed: host.run.fed.clone(),
            last_use: host.run.last_use.clone(),
            ..default()
        };
        if *state != fresh {
            *state = fresh;
        }
        for r in &mut players {
            if let Some(mut seat) = r.10.filter(|s| **s != RaidSeat::default()) {
                *seat = RaidSeat::default();
            }
        }
    }
    let Some(plan) = host.plan.as_ref() else {
        host.was_dead.clear();
        return;
    };
    let data = &**data;
    let dt = data.tick_dt();
    let t = raid_seconds(&clock, timeline.tick().0, tick_hz(&time));
    let key_ids: Vec<&str> = data.loot.keys.iter().map(|k| k.id.as_str()).collect();

    // The key items, on their loot spots, once the pick-ups are laid out for this phase.
    if host.keys_for != Some(pickups.generation()) {
        host.keys_for = Some(pickups.generation());
        lay_keys(plan, &level, clock.seed, &key_ids, &mut pickups, &mut commands);
    }

    // Players who just (re)spawned drop in at the raid's spawns, away from those already down.
    let mut down: Vec<(u64, Vec3)> = players.iter().filter(|r| !r.3.health.dead).map(|r| (r.1.0, r.4.0.pos)).collect();
    let mut order: Vec<(u64, Entity)> = players.iter().map(|r| (r.1.0, r.0)).collect();
    order.sort();
    for (id, e) in order {
        let Ok((_, _, info, v, mut mv, mut look, _, lo, ..)) = players.get_mut(e) else { continue };
        let was = host.was_dead.insert(id, v.health.dead);
        // (alive now, and dead last tick or not seen before)
        if v.health.dead || was == Some(false) || host.run.is_out(id) {
            continue;
        }
        let others: Vec<Vec3> = down.iter().filter(|(o, _)| *o != id).map(|(_, p)| *p).collect();
        let roll = seeded(clock.seed ^ timeline.tick().0 as u64, &format!("spawn {id}"));
        let Some(s) = plan.pick_spawn(info.team, &others, roll, SPAWN_SLACK_M) else { continue };
        mv.0 = MoveState::spawn(s.pos, loadout_fuel(data, &lo.0));
        *look = PlayerLook { yaw: s.yaw, pitch: 0.0 };
        match down.iter_mut().find(|(o, _)| *o == id) {
            Some(d) => d.1 = s.pos,
            None => down.push((id, s.pos)),
        }
    }

    // The switches: F held at one for its hold time is a press, which the host takes into the log or refuses.
    let holders: Vec<Holder> = players
        .iter()
        .map(|r| {
            let frame = match r.9 {
                Some(b) => b.frame.sanitized(),
                None => r.8.map(|a| a.0.frame().sanitized()).unwrap_or_default(),
            };
            Holder {
                id: r.1.0,
                feet: to_design(r.4.0.pos),
                interact: frame.buttons.held(Buttons::INTERACT),
                alive: !r.3.health.dead && !host.run.is_out(r.1.0),
            }
        })
        .collect();
    let mut log = state.log.clone();
    for (who, switch) in host.holds.step(&plan.switches, &holders, dt) {
        let Some(def) = plan.switch(&switch) else { continue };
        let has_item = def
            .needs_item
            .as_deref()
            .is_some_and(|item| players.iter().any(|r| r.1.0 == who && holds_key(&r.6.0, &key_ids, item)));
        let rule = plan.accepts(def, t, &World { switches: &log, seed: clock.seed });
        match log.press(def, t, who, has_item, rule) {
            Ok(p) => {
                info!("raid: {who} pressed {} at {t:.1} s (on: {})", def.name, p.on);
                if def.uses_item
                    && let Some(item) = &def.needs_item
                    && let Some(mut r) = players.iter_mut().find(|r| r.1.0 == who)
                {
                    drop_key(&mut r.6.0, &key_ids, item);
                }
            }
            Err(why) => debug!("raid: {} refused {who}: {why:?}", def.name),
        }
    }
    if state.log != log {
        state.log = log;
    }

    // The extracts.
    let raid_players: Vec<RaidPlayer> = players
        .iter()
        .map(|r| RaidPlayer {
            id: r.1.0,
            feet: to_design(r.4.0.pos),
            side: r.2.team,
            alive: !r.3.health.dead,
            backpack: r.12.is_some_and(|inv| inv.inv.ports[Port::Bag.index()].is_some()),
            items: key_ids
                .iter()
                .enumerate()
                .filter(|(i, _)| r.6.0.holds_key(*i as u8))
                .map(|(_, k)| k.to_string())
                .collect(),
            upgrades: r.11.map(|u| u.0.clone()).unwrap_or_default(),
        })
        .collect();
    let world = World { switches: &state.log, seed: clock.seed };
    let events = host.run.step(plan, t, dt, &raid_players, &world);
    let mut needs: HashMap<u64, String> = HashMap::new();
    for ev in &events {
        match ev {
            RaidEvent::Fed { player, extract, item } => {
                info!("raid: {player} brought {item} to {}", plan.extracts[*extract].name);
                if let Some(mut r) = players.iter_mut().find(|r| r.1.0 == *player) {
                    drop_key(&mut r.6.0, &key_ids, item);
                }
            }
            RaidEvent::Extracted { player, extract, item } => {
                info!("raid: {player} extracted at {} ({t:.1} s)", plan.extracts[*extract].name);
                out.0.insert(*player);
                if let Some(mut r) = players.iter_mut().find(|r| r.1.0 == *player) {
                    if let Some(item) = item {
                        drop_key(&mut r.6.0, &key_ids, item);
                    }
                    // Their raid is over: out of the world (they took their kit: no wreck, `world_loot`), and no
                    // respawn until the next match.
                    r.3.health.dead = true;
                    r.3.awaiting_respawn = false;
                    r.3.respawn_s = f32::MAX;
                }
            }
            RaidEvent::NeedsUpgrade { player, upgrade, .. } => {
                needs.insert(*player, upgrade.clone());
            }
            _ => {}
        }
    }
    state.set_counters(&host.run);

    // Nobody left in it: the raid is over in a moment.
    if m.settings.raid {
        let done = all_done(players.iter().map(|r| {
            let fell = r.3.health.dead && r.3.awaiting_respawn;
            (r.9.is_some(), fell || host.run.is_out(r.1.0))
        }));
        let wait = vetf_sim::raid::data::RaidData::get().setup.all_out_s;
        if done && m.time_left_s > wait {
            m.time_left_s = wait;
        }
    }

    // The seats: out, the countdown, a full extract, a missing upgrade, a hold.
    for mut r in &mut players {
        let id = r.1.0;
        let Some(seat) = r.10.as_mut() else { continue };
        let need = match needs.remove(&id) {
            Some(u) => Some(u),
            None if host.run.refused.contains_key(&id) => seat.needs.clone(),
            None => None,
        };
        let next = RaidSeat {
            out: host.run.out.get(&id).map(|i| *i as u16),
            countdown: host
                .run
                .standing
                .get(&id)
                .map(|s| SeatCountdown { extract: s.extract as u16, stood_s: s.stood_s }),
            waiting: host.run.waiting.get(&id).map(|i| *i as u16),
            hold: host.holds.progress(id).map(|(s, f)| (s.to_string(), (f * 20.0).round() / 20.0)),
            needs: need,
        };
        if **seat != next {
            **seat = next;
        }
    }
}

/// Whether a player's items hold key item `item` (a `loot.ron` key id).
fn holds_key(items: &ItemState, key_ids: &[&str], item: &str) -> bool {
    key_ids.iter().position(|k| *k == item).is_some_and(|i| items.holds_key(i as u8))
}

/// A key item used up (fed to an extract or a switch, or taken out through an extract that wants one each).
fn drop_key(items: &mut ItemState, key_ids: &[&str], item: &str) {
    if let Some(i) = key_ids.iter().position(|k| *k == item) {
        items.keys &= !(1u64 << i);
    }
}

/// Lays the plan's key items (`raid.ron` `keys`) on their loot spots, each on one of its spots picked by the raid's
/// seed, in its share of raids.
fn lay_keys(
    plan: &RaidPlan,
    level: &vetf_sim::level::Level,
    seed: u64,
    key_ids: &[&str],
    pickups: &mut crate::interact::HostPickups,
    commands: &mut Commands,
) {
    if plan.keys.is_empty() {
        return;
    }
    let Some(spots) = crate::world_loot::spawn_file::load(&plan.map) else { return };
    for k in &plan.keys {
        let Some(index) = key_ids.iter().position(|id| *id == k.key) else {
            warn!("raid.ron {}: key {} is not a loot.ron key", plan.map, k.key);
            continue;
        };
        if k.spots.is_empty() || seeded(seed, &format!("key {}", k.key)) >= k.chance {
            continue;
        }
        let pick = (seeded(seed, &format!("spot {}", k.key)) * k.spots.len() as f32) as usize;
        let spot = &k.spots[pick.min(k.spots.len() - 1)];
        let Some(s) = spots.loot_spots.iter().find(|s| &s.id == spot) else {
            warn!("raid.ron {}: key {} on a spot the map's loot.ron lacks: {spot}", plan.map, k.key);
            continue;
        };
        let b = vetf_sim::build_mode::collision::design_to_bevy(s.position, spots.origin);
        let at = vetf_sim::loot::LootFile::rest_point(&level.world, Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32));
        info!("raid: {} on {spot}", k.key);
        pickups.lay_key(commands, index as u8, at, index as f32 * 1.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_raid_is_over_when_every_player_is_out() {
        assert!(!all_done([].into_iter()), "nobody in it yet");
        assert!(!all_done([(true, true)].into_iter()), "bots do not end it");
        assert!(!all_done([(false, true), (false, false)].into_iter()));
        assert!(all_done([(false, true), (true, false)].into_iter()), "bots left behind");
    }

    #[test]
    fn a_raid_loots_and_the_next_match_does_not() {
        let d = vetf_sim::GameData::embedded();
        let mut app = App::new();
        app.init_resource::<crate::config::Cli>().init_resource::<crate::world_loot::LootRules>();
        app.add_systems(Update, raid_looting);
        let mut settings = d.rules.tdm.settings();
        vetf_sim::raid::data::RaidData::get().setup.apply(&mut settings);
        let e = app
            .world_mut()
            .spawn(MatchState {
                mode: MatchMode::Tdm,
                map: "harbour_front".into(),
                score_a: 0,
                score_b: 0,
                score_limit: 1,
                time_left_s: settings.time_limit_s,
                phase: MatchPhase::Lobby,
                lobby_name: String::new(),
                max_players: 12,
                rules: d.rules.rulesets.get(MatchMode::Tdm),
                mag_check: Default::default(),
                tick_hz: 60,
                snapshot_hz: 60,
                settings,
            })
            .id();
        app.update();
        let rules = app.world().resource::<crate::world_loot::LootRules>();
        assert!(rules.enabled && rules.scanner, "a raid has the loot scanner");
        app.world_mut().get_mut::<MatchState>(e).unwrap().settings.raid = false;
        app.update();
        let rules = app.world().resource::<crate::world_loot::LootRules>();
        assert!(!rules.enabled && !rules.scanner);
    }
}
