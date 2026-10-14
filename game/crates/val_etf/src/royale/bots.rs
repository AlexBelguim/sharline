//! The battle royale's bots on the host (DIRECTION_LOG 40: "if its is easy to make the bots move and a bit smarter").
//! Their aim and trigger are the test bots' (`bots::drive_bots`); this gives them legs and sense:
//!
//! - **The grid**: when a battle royale's level is loaded, the host builds the map's walkable grid
//!   ([`vetf_sim::royale::nav::NavGrid`]) on a worker task, once per map (ready long before the pods land).
//! - **Roaming**: each bot's [`Roam`] picks its goal (into the circle; loot places; a wander) and walks the path; this
//!   system turns it into the bot's input: the move, the view turned the way it walks (when it is not aiming), SPRINT
//!   on long legs, JUMP when stuck.
//! - **Fights**: with a target in sight it keeps about `fight_range_m` from it and strafes, changing side every
//!   `strafe_s`, unless it stands outside the circle (then it walks in, shooting as it goes).
//! - **Loot**: at each loot place it takes `bots.finds` (bots never empty the players' boxes): a gun from `bots.ron`,
//!   a halo tier, heals. When it falls, what it found drops loose by its wreck.

use super::royale;
use crate::bots::{Bot, BotControl, Tuning};
use crate::config::{CurrentLevel, Data};
use crate::server::is_hosting;
use crate::shared::SimSystems;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use std::sync::Arc;
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::input::Buttons;
use vetf_sim::inventory::{Grant, ItemDef, UidGen};
use vetf_sim::royale::bot::{BotFind, Roam};
use vetf_sim::royale::nav::NavGrid;
use vetf_sim::weapon::{WeaponLoadout, WeaponState};

pub(super) fn build(app: &mut App) {
    app.init_resource::<RoyaleNav>().add_systems(Update, build_nav.run_if(is_hosting)).add_systems(
        FixedUpdate,
        (reset_bots, drive_royale_bots, drop_finds)
            .chain()
            .in_set(SimSystems::Simulate)
            .after(crate::bots::drive_bots)
            .before(crate::server::simulate_authoritative)
            .run_if(is_hosting),
    );
}

/// The walkable grid of the level the battle royale plays on (host).
#[derive(Resource, Default)]
pub struct RoyaleNav {
    /// The level it is for, and the grid once built.
    pub level: Option<String>,
    pub grid: Option<Arc<NavGrid>>,
    task: Option<Task<NavGrid>>,
}

/// Start the grid's build for a battle royale's level (once per level), and take it when done.
fn build_nav(
    matches: Query<&MatchState>,
    level: Option<Res<CurrentLevel>>,
    extraction: Option<Res<crate::extraction::CurrentExtraction>>,
    mut nav: ResMut<RoyaleNav>,
) {
    if let Some(task) = nav.task.as_mut() {
        if let Some(grid) = check_ready(task) {
            let (walkable, islands) = grid.stats();
            info!("battle royale bots: the walkable grid is ready ({walkable} cells, {islands} islands)");
            nav.grid = Some(Arc::new(grid));
            nav.task = None;
        }
        return;
    }
    let (Some(level), Some(m)) = (level, matches.iter().next()) else { return };
    if !m.mode.is_royale() || nav.level.as_deref() == Some(level.name.as_str()) {
        return;
    }
    nav.level = Some(level.name.clone());
    nav.grid = None;
    let area = super::host::match_area(&level, extraction.as_deref());
    let lvl = level.0.clone();
    let map = extraction.filter(|_| crate::extraction::is_extraction(&level.name)).map(|x| x.0.clone());
    let spec = royale().bots.nav;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 12);
    info!(
        "battle royale bots: building the walkable grid of {} ({:.0} x {:.0} m)",
        level.name,
        area.size().x,
        area.size().y
    );
    nav.task = Some(AsyncComputeTaskPool::get().spawn(async move {
        let started = std::time::Instant::now();
        let water = |p: Vec3| map.as_ref().is_some_and(|m| vetf_sim::royale::landing::river_at(m, p));
        let grid = NavGrid::build(&lvl.world, &area, &spec, &water, threads);
        bevy::log::info!("battle royale bots: grid built in {:.1} s", started.elapsed().as_secs_f32());
        grid
    }));
}

/// A battle royale bot's legs and what it found.
#[derive(Component)]
pub struct RoyaleBot {
    pub roam: Roam,
    /// Seconds until it changes strafe side, and the side (+1 right, -1 left).
    strafe_s: f32,
    side: f32,
    /// Loot places visited this life, and what it found there (dropped when it falls).
    visits: u32,
    found: Vec<ItemDef>,
}

impl RoyaleBot {
    fn new(seed: u64) -> Self {
        Self { roam: Roam::new(&royale().bots, seed), strafe_s: 0.0, side: 1.0, visits: 0, found: Vec::new() }
    }
}

/// The movement input (x strafe right, y forward) that walks along `dir` (across, unit) for a view turned to `yaw`.
fn view_move(yaw: f32, dir: Vec3) -> Vec2 {
    crate::bots::view_move(yaw, dir)
}

/// The yaw that looks along `dir` (across).
fn yaw_of(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z).rem_euclid(std::f32::consts::TAU)
}

/// Turn `from` toward `to` (radians) by at most `step`.
fn turn(from: f32, to: f32, step: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    (from + d.clamp(-step, step)).rem_euclid(TAU)
}

/// Each tick after the aim: the legs of every standing bot in a battle royale's fight.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drive_royale_bots(
    data: Res<Data>,
    tuning: Res<Tuning>,
    nav: Res<RoyaleNav>,
    matches: Query<(&MatchState, &RoyaleState)>,
    mut bots: Query<(
        Entity,
        &PlayerId,
        &PlayerMove,
        &mut Bot,
        &mut BotControl,
        Option<&mut RoyaleBot>,
        Option<&RoyaleSeat>,
        &mut PlayerLoadout,
        &mut PlayerWeapon,
        &mut PlayerItems,
        &mut Vitals,
    )>,
    others: Query<(&PlayerId, &PlayerMove), Without<Bot>>,
    mut commands: Commands,
) {
    let Some((m, s)) = matches.iter().next().filter(|(m, s)| m.mode.is_royale() && s.stage == RoyaleStage::Fight)
    else {
        return;
    };
    let _ = m;
    let Some(grid) = nav.grid.as_deref() else { return };
    let r = royale();
    let spec = &r.bots;
    let dt = data.tick_dt();
    let loot: Vec<Vec3> = super::loot::spots().iter().map(|s| s.pos()).collect();
    let targets: Vec<(u64, Vec3)> = others.iter().map(|(id, mv)| (id.0, mv.0.pos)).collect();
    let bot_spots: Vec<(u64, Vec3)> = bots.iter().map(|b| (b.1.0, b.2.0.pos)).collect();
    for (e, id, mv, mut bot, mut ctl, rb, seat, lo, w, it, v) in &mut bots {
        if v.health.dead || !seat.is_some_and(|s| s.entrant) {
            continue;
        }
        let Some(mut rb) = rb else {
            commands.entity(e).insert(RoyaleBot::new(id.0));
            continue;
        };
        let pos = mv.0.pos;
        let steer = rb.roam.think(spec, grid, &loot, &s.circle, pos, dt);
        if steer.looted.is_some() {
            rb.visits += 1;
            if let Some(find) = spec.find(rb.visits) {
                let n = bot.n;
                take_find(&data, &tuning.0, n, find, (lo, w, it, v), &mut rb.found);
            }
        }
        let fighting =
            bot.brain.target.and_then(|t| targets.iter().chain(&bot_spots).find(|(i, _)| *i == t).map(|(_, p)| *p));
        let urgent = Roam::urgent(&s.circle, pos);
        let mut b = ctl.frame.buttons;
        match fighting.filter(|_| !urgent) {
            Some(at) => {
                // Keep about the fight range, strafing.
                rb.strafe_s -= dt;
                if rb.strafe_s <= 0.0 {
                    rb.strafe_s = spec.strafe_s;
                    rb.side = -rb.side;
                }
                let to = Vec3::new(at.x - pos.x, 0.0, at.z - pos.z);
                let dist = to.length();
                let fwd = to.normalize_or_zero();
                let side = Vec3::new(-fwd.z, 0.0, fwd.x) * rb.side;
                let closer = if dist > spec.fight_range_m * 1.3 {
                    1.0
                } else if dist < spec.fight_range_m * 0.5 {
                    -1.0
                } else {
                    0.0
                };
                let dir = (side + fwd * closer).normalize_or_zero();
                ctl.frame.movement = view_move(ctl.frame.yaw, dir);
            }
            None => {
                ctl.frame.movement = view_move(ctl.frame.yaw, steer.dir);
                // Not aiming at anyone: look the way it walks.
                if bot.brain.target.is_none() && steer.dir != Vec3::ZERO {
                    let step = tuning.0.turn_deg_per_s.to_radians() * dt;
                    bot.brain.yaw = turn(bot.brain.yaw, yaw_of(steer.dir), step);
                    bot.brain.pitch = 0.0;
                    ctl.frame.yaw = bot.brain.yaw;
                    ctl.frame.pitch = 0.0;
                    ctl.frame.movement = view_move(ctl.frame.yaw, steer.dir);
                }
                b.set(Buttons::SPRINT, steer.sprint && bot.brain.target.is_none());
            }
        }
        b.set(Buttons::JUMP, steer.jump);
        ctl.frame.buttons = b;
    }
}

/// Out of a battle royale's fight (the lobby, the pick, the drop, another mode): no legs left over from the last match.
fn reset_bots(states: Query<&RoyaleState>, bots: Query<Entity, With<RoyaleBot>>, mut commands: Commands) {
    let fight = states.iter().next().is_some_and(|s| matches!(s.stage, RoyaleStage::Fight | RoyaleStage::Over));
    if !fight {
        for e in &bots {
            commands.entity(e).remove::<RoyaleBot>();
        }
    }
}

/// A bot's find at a loot place: a gun (its `bots.ron` gun as the PRIMARY, its pistol as the SIDEARM), a halo tier,
/// heals. Its health stays; a new halo comes charged.
fn take_find(
    data: &GameData,
    t: &vetf_sim::bot::BotTuning,
    n: u32,
    find: &BotFind,
    gear: (Mut<PlayerLoadout>, Mut<PlayerWeapon>, Mut<PlayerItems>, Mut<Vitals>),
    found: &mut Vec<ItemDef>,
) {
    let (mut lo, mut w, mut it, mut v) = gear;
    let mut l = lo.0.clone();
    if find.gun_mags > 0
        && let Some(gun) = t.gun(n)
        && let Some(primary) = WeaponLoadout::resolve(
            data,
            &gun.weapon,
            &vec![vetf_sim::data::AmmoChoice::STANDARD; find.gun_mags as usize],
            &[],
        )
    {
        // The pistol it dropped with becomes its sidearm.
        if l.weapon.spec(data).is_sidearm() && l.sidearm.is_none() {
            l.sidearm = Some(l.weapon.clone());
        }
        l.weapon = primary;
        found.push(ItemDef::Gun(gun.weapon.clone()));
    }
    let mut halo_changed = false;
    if find.halo_tier > 0 {
        let kit = &data.rules.deathmatch_loadout;
        let now = kit.tier_for(l.halo.tiers);
        if find.halo_tier > now {
            let choice = vetf_sim::gear::HaloChoice::of_tier(kit, find.halo_tier);
            let armor = data.armor.resolve_halo(&choice);
            l.halo = vetf_sim::combat::HaloSpec::from_armor(&armor);
            l.armor_id = armor.id.clone();
            l.weight = armor.weight_class;
            halo_changed = true;
        }
    }
    for (heal, count) in &find.heals {
        if let Some(slot) = l.kit.iter_mut().find(|k| data.items.spec(k).id == *heal) {
            slot.count = slot.count.saturating_add(*count);
        } else if let Some(i) = data.items.index(heal) {
            l.kit.push(vetf_sim::items::KitSlot { item: i as u8, count: *count });
        }
        found.push(ItemDef::Heal(heal.clone()));
    }
    if find.gun_mags > 0 {
        w.0 = WeaponState::new(data, &l.weapon);
    }
    it.0 = vetf_sim::items::ItemState::for_loadout(&l);
    if halo_changed {
        v.halo = vetf_sim::combat::HaloState::full(&l.halo);
    }
    lo.0 = l;
}

/// A bot that fell drops what it found by its wreck (loose).
fn drop_finds(
    data: Res<Data>,
    mut bots: Query<(&PlayerMove, &Vitals, &mut RoyaleBot), With<Bot>>,
    mut out: MessageWriter<crate::world_loot::SpawnLoot>,
) {
    for (mv, v, mut rb) in &mut bots {
        if !v.health.dead || rb.found.is_empty() {
            continue;
        }
        let mut uids = UidGen(0);
        let items = std::mem::take(&mut rb.found)
            .into_iter()
            .flat_map(|item| data.inventory.grant_items(&Grant { item, count: 1 }, &data, &mut uids))
            .collect();
        out.write(crate::world_loot::SpawnLoot {
            at: mv.0.pos + Vec3::new(0.8, 0.3, 0.0),
            yaw: 0.0,
            what: crate::world_loot::SpawnWhat::Items { items, container: None },
            id: String::new(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bot turns its view toward where it walks, no faster than its turn rate, the short way round.
    #[test]
    fn a_bot_looks_where_it_walks() {
        assert!((yaw_of(Vec3::NEG_Z) - 0.0).abs() < 1e-5, "north is yaw 0");
        assert!(
            (turn(0.1, 6.2, 0.5) - (0.1_f32 - 0.183_185_3).rem_euclid(std::f32::consts::TAU)).abs() < 1e-3,
            "the short way"
        );
        assert!((turn(0.0, 1.0, 0.25) - 0.25).abs() < 1e-6);
        let m = view_move(yaw_of(Vec3::X), Vec3::X);
        assert!((m - Vec2::new(0.0, 1.0)).length() < 1e-4, "forward along its view: {m}");
    }
}
