//! The battle royale on the host (DIRECTION_LOG 40). The host's START MATCH starts the drop:
//!
//! 1. **Pick** (`battle_royale.ron` `pick_s`): every robot is down (no body in the world) and picks a landing spot on
//!    the full map ([`LandingPick`]); bots pick their own at once.
//! 2. **Drop**: the picks become landings ([`vetf_sim::royale::landing::place_pods`]: open ground only, spread
//!    apart), on every [`RoyaleSeat`]; every pod falls at once, and the frames step out of their pods when the drop
//!    ends, with their frame and a pistol ([`royale_loadout`]).
//! 3. **Fight**: the circle runs ([`CirclePlan`], seeded by the match); outside it, damage ([`circle_damage`]). Robots
//!    that fall are placed ([`Roster`]); nobody respawns. Once one robot stands (or none), the match is over.
//! 4. **Over**: the end board for `end_s`, then everyone goes back to the lobby.
//!
//! The host keeps the lobby's bots at its BOTS setting ([`keep_bot_count`]).

use super::royale;
use crate::config::{CurrentLevel, Data};
use crate::server::{PlayerDied, ServerPlayer, fresh_vitals, is_hosting, loadout_fuel};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::data::AmmoChoice;
use vetf_sim::gear::HaloChoice;
use vetf_sim::items::ItemState;
use vetf_sim::level::Level;
use vetf_sim::movement::MoveState;
use vetf_sim::player::Loadout;
use vetf_sim::rng::SplitMix;
use vetf_sim::royale::circle::{Area, Circle, fitted_start};
use vetf_sim::royale::landing::{Pick, extraction_area, landing_at, place_pods, river_at, step_out};
use vetf_sim::royale::standings::{Entrant, Outcome, Roster};
use vetf_sim::royale::{CircleNow, CirclePlan, RoyaleFile};
use vetf_sim::weapon::{WeaponLoadout, WeaponState};

pub(super) fn build(app: &mut App) {
    app.init_resource::<RoyaleHost>()
        .add_systems(Update, (receive_picks, keep_bot_count.before(crate::bots::apply_bot_requests)).run_if(is_hosting))
        .add_systems(
            FixedUpdate,
            (
                circle_damage.before(crate::server::handle_deaths),
                host_flow.after(crate::server::handle_deaths).before(crate::server::respawn_players),
            )
                .in_set(SimSystems::Resolve)
                .run_if(is_hosting),
        );
}

/// What the host keeps of a battle royale match.
#[derive(Resource, Debug, Default)]
pub(crate) struct RoyaleHost {
    /// Everyone who dropped, and how each did.
    pub roster: Roster,
    /// The landing picks (player id -> map point) while the pick runs.
    pub picks: HashMap<u64, Vec2>,
    /// The match's circles (from the landing on).
    pub plan: Option<CirclePlan>,
    pub area: Option<Area>,
    /// The match's start circle, fitted to the robots in it (`battle_royale.ron` `circle.fit`): the picks, the
    /// landings and the loot keep to it.
    pub start: Option<Circle>,
    /// The match's seed (the landings and the circles).
    pub seed: u64,
    /// Seconds of circle damage gathered toward the next pulse.
    pub pulse_s: f32,
    /// The match phase and clock last tick (to see a new start or the host's RESTART MATCH).
    last_phase: Option<MatchPhase>,
    last_clock: f32,
    /// Seconds the end board has shown.
    over_s: f32,
}

/// A player as the flow sees them.
type FlowPlayer = (
    Entity,
    &'static PlayerId,
    &'static PlayerInfo,
    &'static mut Score,
    &'static mut Vitals,
    &'static mut PlayerMove,
    &'static mut PlayerLook,
    &'static mut PlayerWeapon,
    &'static mut PlayerItems,
    &'static mut PlayerLoadout,
    &'static mut ServerPlayer,
    &'static mut PlayerNet,
    Option<&'static mut RoyaleSeat>,
);

/// The playable area of a match on `level`: Landfall Valley's playable rect, else around the level's spawns.
pub(crate) fn match_area(level: &Level, extraction: Option<&crate::extraction::CurrentExtraction>) -> Area {
    if let Some(x) = extraction.filter(|_| crate::extraction::is_extraction(&level.name)) {
        return extraction_area(&x.0);
    }
    let (lo, hi) = level.spawns.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), s| {
        let p = Vec2::new(s.pos.x, s.pos.z);
        (lo.min(p), hi.max(p))
    });
    if lo.x > hi.x {
        return Area::new(Vec2::splat(-50.0), Vec2::splat(50.0));
    }
    Area::new(lo - Vec2::splat(30.0), hi + Vec2::splat(30.0))
}

/// What a frame drops with (DIRECTION_LOG 40: "players choose frame and pistol"): its frame (an offered one; the
/// default otherwise) and the pistol picked as its SIDEARM (or a pistol picked as its main gun; else
/// `battle_royale.ron`'s), on its picked parts, with `start_mags` magazines of standard rounds. No halo, no healing
/// items, no throwables: those are loot. SCRAP CLAW (melee only) carries the pistol stowed and never draws it: its
/// claw is its weapon.
pub(crate) fn royale_loadout(data: &GameData, file: &RoyaleFile, choice: Option<&LoadoutChoice>) -> Loadout {
    let frame = choice.and_then(|c| vetf_sim::frame::check_pick(&data.frames, &c.frame).ok()).unwrap_or("");
    let pistol_ok = |id: &str| data.weapon(id).is_some_and(|w| w.is_sidearm() && !w.hidden);
    let picked: Option<(String, Vec<String>)> = choice.and_then(|c| {
        c.sidearm
            .as_ref()
            .filter(|g| pistol_ok(&g.weapon))
            .map(|g| (g.weapon.clone(), g.attachments.clone()))
            .or_else(|| pistol_ok(&c.weapon).then(|| (c.weapon.clone(), c.attachments.clone())))
    });
    let (pistol, parts) = picked.unwrap_or_else(|| (file.start.sidearm.clone(), Vec::new()));
    let mags = vec![AmmoChoice::STANDARD; file.start.start_mags.max(1) as usize];
    // Parts that do not fit fall back to the gun's defaults.
    let weapon = WeaponLoadout::resolve(data, &pistol, &mags, &parts)
        .or_else(|| WeaponLoadout::resolve(data, &pistol, &mags, &[]))
        .or_else(|| WeaponLoadout::resolve(data, &file.start.sidearm, &mags, &[]))
        .unwrap_or_else(|| WeaponLoadout::default_for(data));
    let armor = data.armor.resolve_halo(&HaloChoice::default());
    // A melee-only frame keeps its body (it never draws the pistol); any other holds the pistol.
    let body = if data.frame(frame).melee_only() { frame } else { data.frames.holding(frame, data.weapon(&pistol)) };
    Loadout::new(weapon, &armor, data.items.kit(MatchMode::Br))
        .with_throws(data.rules.throw_kit(MatchMode::Br))
        .with_frame(body.to_string())
}

/// A bot's landing pick: near a random loot spot of the start circle (a few metres off it), else a random spot of it;
/// always inside the area and the start circle.
fn bot_pick(area: &Area, start: &Circle, margin: f32, seed: u64, id: u64, spots: &[Vec2]) -> Vec2 {
    let mut rng = SplitMix::from_parts(&[seed, id, 0x0042_4f54_5049_434b]);
    let at = if spots.is_empty() {
        random_in(start, &mut rng)
    } else {
        let s = spots[(rng.next_u64() % spots.len() as u64) as usize];
        s + Vec2::new(rng.next_signed(), rng.next_signed()) * royale().bots.land_near_loot_m
    };
    start.clamp(area.inset(margin).clamp(at), margin)
}

/// A uniform random point of a circle.
fn random_in(c: &Circle, rng: &mut SplitMix) -> Vec2 {
    let d = c.radius * rng.next_f32().sqrt();
    let turn = rng.next_f32() * std::f32::consts::TAU;
    c.centre + Vec2::new(turn.cos(), turn.sin()) * d
}

/// A landing pick as the host keeps it: inside the area and inside the match's start circle.
pub(crate) fn kept_pick(area: &Area, start: Option<&Circle>, margin: f32, at: Vec2) -> Vec2 {
    let at = area.clamp(at);
    start.map_or(at, |c| area.clamp(c.clamp(at, margin)))
}

/// Landing picks from the clients, kept while the pick runs (the last one counts).
fn receive_picks(
    mut links: Query<(Entity, &mut MessageReceiver<LandingPick>), With<ClientOf>>,
    players: Query<(&PlayerId, &ServerPlayer)>,
    states: Query<&RoyaleState>,
    mut host: ResMut<RoyaleHost>,
) {
    let picking = states.iter().next().is_some_and(|s| s.stage == RoyaleStage::Pick);
    for (link, mut rx) in &mut links {
        for pick in rx.receive() {
            let (Some(area), true) = (host.area, picking) else { continue };
            if !(pick.at.x.is_finite() && pick.at.y.is_finite()) {
                continue;
            }
            if let Some((id, _)) = players.iter().find(|(_, sp)| sp.link == link) {
                let at = kept_pick(&area, host.start.as_ref(), royale().landing.edge_margin_m, pick.at);
                host.picks.insert(id.0, at);
            }
        }
    }
}

/// The battle royale lobby keeps the host's BOTS: bots join or leave until there are that many, within the seats
/// players leave free.
fn keep_bot_count(
    matches: Query<&MatchState>,
    bots: Query<(), With<crate::bots::Bot>>,
    humans: Query<(), (With<ServerPlayer>, Without<crate::bots::Bot>)>,
    mut requests: ResMut<crate::bots::BotRequests>,
) {
    let Some(m) = matches.iter().next() else { return };
    if !m.mode.is_royale() || m.phase != MatchPhase::Lobby || !requests.0.is_empty() || humans.is_empty() {
        return;
    }
    let (want, have) = bots_wanted(m.settings.bots, m.max_players, humans.iter().count(), bots.iter().count());
    if want > have {
        requests.0.extend(std::iter::repeat_n(crate::bots::BotRequest::Add, want - have));
    } else if have > want {
        requests.0.extend(std::iter::repeat_n(crate::bots::BotRequest::Remove, have - want));
    }
}

/// (bots wanted, bots there): the setting, within the seats the players leave free.
pub(crate) fn bots_wanted(setting: u8, max_players: u32, humans: usize, bots: usize) -> (usize, usize) {
    let room = (max_players as usize).saturating_sub(humans);
    ((setting as usize).min(room), bots)
}

/// The circle's damage, in pulses (`circle.tick_s`), on every standing robot outside it: straight to the torso's
/// health (`circle.bypass_halo`: the halo takes none of it). A robot it kills falls to the circle
/// ([`DeathCause::Circle`]; those who hurt it recently still assist).
#[allow(clippy::type_complexity)]
pub(crate) fn circle_damage(
    data: Res<Data>,
    mut host: ResMut<RoyaleHost>,
    matches: Query<(&MatchState, &RoyaleState)>,
    mut players: Query<(Entity, &PlayerMove, &mut Vitals, Option<&RoyaleSeat>)>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    let r = royale();
    let fighting = matches
        .iter()
        .next()
        .filter(|(m, s)| m.mode.is_royale() && m.phase == MatchPhase::Live && s.stage == RoyaleStage::Fight);
    let Some((m, state)) = fighting else {
        host.pulse_s = 0.0;
        return;
    };
    host.pulse_s += data.tick_dt();
    if host.pulse_s < r.circle.tick_s {
        return;
    }
    let pulse = std::mem::take(&mut host.pulse_s);
    for (e, mv, mut v, seat) in &mut players {
        if v.health.dead || !seat.is_some_and(|s| s.entrant) {
            continue;
        }
        let dmg = pulse_damage(&state.circle, Vec2::new(mv.0.pos.x, mv.0.pos.z), pulse);
        if dmg <= 0.0 {
            continue;
        }
        let Vitals { health, halo, wounds, .. } = &mut *v;
        let mut left = dmg;
        if !r.circle.bypass_halo {
            let soaked = halo.shield.torso.clamp(0.0, left);
            halo.shield.torso -= soaked;
            left -= soaked;
        }
        let out = health.apply(Zone::Torso, left, &data.weapons.spill_to_torso);
        wounds.sync(health, &m.rules);
        if out.died {
            deaths.write(PlayerDied { victim: e, killer: None, zone: Some(Zone::Torso), cause: DeathCause::Circle });
        }
    }
}

/// The circle's damage over `pulse_s` seconds at `p` (0 inside it).
pub(crate) fn pulse_damage(circle: &CircleNow, p: Vec2, pulse_s: f32) -> f32 {
    circle.damage_at(p) * pulse_s.max(0.0)
}

/// The match's stages (see the module doc).
#[allow(clippy::too_many_arguments)]
pub(crate) fn host_flow(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    extraction: Option<Res<crate::extraction::CurrentExtraction>>,
    timeline: Res<LocalTimeline>,
    mut host: ResMut<RoyaleHost>,
    mut matches: Query<(Entity, &mut MatchState, Option<&mut RoyaleState>)>,
    mut players: Query<FlowPlayer>,
    mut commands: Commands,
    (cli, mut loot_rules, mut loot_out, mut extenders): (
        Res<crate::config::Cli>,
        ResMut<crate::world_loot::LootRules>,
        MessageWriter<crate::world_loot::SpawnLoot>,
        ResMut<super::loot::PendingExtenders>,
    ),
) {
    let Some(level) = level else { return };
    let Some((match_entity, mut m, state)) = matches.iter_mut().next() else { return };
    if !m.mode.is_royale() {
        // Looting goes back to the command line's once a battle royale is over.
        if *loot_rules == super::loot::royale_rules() {
            super::loot::release(&mut loot_rules, cli.loot);
        }
        if state.is_some() {
            commands.entity(match_entity).remove::<RoyaleState>();
        }
        if host.last_phase.is_some() {
            *host = RoyaleHost::default();
        }
        return;
    }
    let Some(mut state) = state else {
        commands.entity(match_entity).insert(RoyaleState::default());
        return;
    };
    for p in &players {
        if p.12.is_none() {
            commands.entity(p.0).insert(RoyaleSeat::default());
        }
    }
    let r = royale();
    let dt = data.tick_dt();
    let phase = m.phase;
    let live = phase == MatchPhase::Live;
    // RESTART MATCH (the ESC menu) puts the clock back up in a live match: a new drop.
    let restarted = live && host.last_phase == Some(MatchPhase::Live) && m.time_left_s > host.last_clock + 0.5;
    let started = live && (host.last_phase != Some(MatchPhase::Live) || restarted);
    host.last_phase = Some(phase);
    match phase {
        MatchPhase::Lobby => {
            super::loot::release(&mut loot_rules, cli.loot);
            if *state != RoyaleState::default() {
                *state = RoyaleState::default();
            }
            for (.., seat) in &mut players {
                if let Some(mut seat) = seat.filter(|s| **s != RoyaleSeat::default()) {
                    *seat = RoyaleSeat::default();
                }
            }
            host.roster = Roster::default();
            host.over_s = 0.0;
            return;
        }
        MatchPhase::Ended { .. } => {
            host.over_s += dt;
            if host.over_s >= r.end_s {
                info!("battle royale: back to the lobby");
                host.over_s = 0.0;
                crate::server::reset_match(
                    &mut m,
                    Some(MatchPhase::Lobby),
                    players.iter_mut().map(|(_, _, _, s, v, _, _, _, _, _, _, n, _)| (n, v, s)),
                );
            }
            return;
        }
        MatchPhase::Live => {}
    }
    let area = match_area(&level, extraction.as_deref());
    if started {
        host.area = Some(area);
        host.seed = SplitMix::from_parts(&[timeline.tick().0 as u64, 0x4252_4f59_414c]).next_u64();
        host.picks.clear();
        host.plan = None;
        host.pulse_s = 0.0;
        host.over_s = 0.0;
        // The start circle fits the lobby: a few robots start in one part of the map, around some of its loot.
        let all_spots: Vec<Vec2> = super::loot::spots().iter().map(|s| Vec2::new(s.at[0], s.at[2])).collect();
        let dry = |c: Vec2| {
            let y = level.world.terrain.as_ref().and_then(|t| t.height_at(Vec3::new(c.x, 0.0, c.y))).unwrap_or(0.0);
            !extraction.as_ref().is_some_and(|x| river_at(&x.0, Vec3::new(c.x, y, c.y)))
        };
        let start = fitted_start(&area, &r.circle, players.iter().count(), host.seed, &all_spots, &dry);
        host.start = Some(start);
        let near_spots: Vec<Vec2> = all_spots.iter().copied().filter(|p| start.contains(*p)).collect();
        let mut entrants = Vec::new();
        for (e, id, info, _, mut v, .., seat) in &mut players {
            entrants.push(Entrant::new(id.0, info.name.clone(), info.bot));
            v.health.dead = true;
            v.respawn_s = 0.0;
            v.awaiting_respawn = false;
            let fresh = RoyaleSeat { entrant: true, ..default() };
            match seat {
                Some(mut s) => *s = fresh,
                None => {
                    commands.entity(e).insert(fresh);
                }
            }
            if info.bot {
                let at = bot_pick(&area, &start, r.landing.edge_margin_m, host.seed, id.0, &near_spots);
                host.picks.insert(id.0, at);
            }
        }
        entrants.sort_by_key(|e| e.id);
        let n = entrants.len() as u16;
        host.roster = Roster::new(entrants);
        *state = RoyaleState {
            stage: RoyaleStage::Pick,
            stage_left_s: r.pick_s,
            fight_s: 0.0,
            circle: CircleNow { now: start, ..default() },
            alive: n,
            entrants: n,
            winner: None,
        };
        info!(
            "battle royale: {n} robots pick their landing ({} s); the start circle is {:.0} m round {:.0}, {:.0}",
            r.pick_s, start.radius, start.centre.x, start.centre.y
        );
    }
    m.time_left_s = (m.time_left_s - dt).max(0.0);
    host.last_clock = m.time_left_s;
    // A player who joined during the match watches: no body until the next one.
    for (_, _, _, _, mut v, .., seat) in &mut players {
        if seat.is_some_and(|s| !s.entrant) && !v.health.dead {
            v.health.dead = true;
            v.awaiting_respawn = false;
        }
    }
    let water = |p: Vec3| extraction.as_ref().is_some_and(|x| river_at(&x.0, p));
    match state.stage {
        RoyaleStage::Pick => {
            state.stage_left_s -= dt;
            if state.stage_left_s > 0.0 {
                return;
            }
            let rules = r.landing;
            let land = |q: Vec2| landing_at(&level.world, &water, &rules, q);
            let roster = &host.roster;
            // Whoever picked nothing lands at a random spot of the start circle.
            let start = host.start;
            let unpicked = |id: u64| {
                start.map(|c| {
                    let mut rng = SplitMix::from_parts(&[host.seed, id, 0x0000_4e4f_5049_434b]);
                    kept_pick(&area, Some(&c), rules.edge_margin_m, random_in(&c, &mut rng))
                })
            };
            let mut picks: Vec<Pick> = roster
                .standing()
                .map(|e| Pick { id: e.id, at: host.picks.get(&e.id).copied().or_else(|| unpicked(e.id)) })
                .collect();
            // Players first (their picks are theirs), then the bots.
            picks.sort_by_key(|p| (roster.get(p.id).is_some_and(|e| e.bot), p.id));
            let placed = place_pods(&picks, &area, &rules, host.seed, &land);
            for (_, id, _, _, _, _, _, _, _, _, _, _, seat) in &mut players {
                let Some(mut seat) = seat.filter(|s| s.entrant) else { continue };
                let landing = placed.iter().find(|(p, _)| *p == id.0).map(|(_, g)| *g).unwrap_or_else(|| {
                    // Nowhere open (a map without terrain): one of the level's spawns.
                    let roll = crate::server::spawn_roll(id.0, 0, host.seed);
                    crate::server::pick_ffa_spawn(&level, &[], 0.0, roll).pos
                });
                seat.landing = Some(landing);
            }
            state.stage = RoyaleStage::Drop;
            state.stage_left_s = r.drop.total_s();
            info!("battle royale: {} pods drop", placed.len());
        }
        RoyaleStage::Drop => {
            state.stage_left_s -= dt;
            if state.stage_left_s > 0.0 {
                return;
            }
            let ground = |q: Vec2| level.world.terrain.as_ref().and_then(|t| t.height_at(Vec3::new(q.x, 0.0, q.y)));
            for (_, id, _, _, mut v, mut mv, mut look, mut w, mut it, mut lo, mut sp, _, seat) in &mut players {
                let Some(landing) = seat.filter(|s| s.entrant).and_then(|s| s.landing) else { continue };
                if !host.roster.get(id.0).is_some_and(Entrant::standing) {
                    continue;
                }
                let (at, yaw) = step_out(&r.drop, landing, &ground);
                let loadout = royale_loadout(&data, r, sp.choice.as_ref());
                *v = fresh_vitals(&data, &loadout, MatchMode::Br);
                mv.0 = MoveState::spawn(at + Vec3::Y * 0.05, loadout_fuel(&data, &loadout));
                *look = PlayerLook { yaw, pitch: 0.0 };
                w.0 = WeaponState::new(&data, &loadout.weapon);
                it.0 = ItemState::for_loadout(&loadout);
                lo.0 = loadout;
                sp.history.clear();
                sp.shots.clear();
                sp.last_attacker = None;
                sp.life.new_life();
                sp.death = None;
                sp.recap_due = false;
                sp.respawn_asked = false;
            }
            let land_ok = |c: Vec2| !water(Vec3::new(c.x, ground(c).unwrap_or(0.0), c.y));
            let speed = r.circle.time_mult(m.settings.circle_speed);
            let plan = match host.start {
                Some(start) => CirclePlan::from_start(&r.circle, &area, start, speed, host.seed, &land_ok),
                None => CirclePlan::new(&r.circle, &area, speed, host.seed, &land_ok),
            };
            state.circle = plan.at(0.0);
            // The loot: on for the fight, every spot of the start circle (and a little past it) laid out.
            let reach =
                r.circle.fit.map(|f| Circle::new(plan.circles[0].centre, plan.circles[0].radius + f.loot_margin_m));
            host.plan = Some(plan);
            super::loot::start(
                &mut loot_rules,
                &mut loot_out,
                reach.as_ref(),
                (data.0.as_ref(), host.seed, &mut extenders),
            );
            state.stage = RoyaleStage::Fight;
            state.stage_left_s = 0.0;
            state.fight_s = 0.0;
            info!(
                "battle royale: the frames step out; the circle runs ({:.0} s)",
                host.plan.as_ref().map_or(0.0, |p| p.total_s())
            );
        }
        RoyaleStage::Fight => {
            state.fight_s += dt;
            if let Some(plan) = &host.plan {
                state.circle = plan.at(state.fight_s);
            }
            let fight_s = state.fight_s;
            // Who fell this tick: a standing entrant who is down, or gone (left the match).
            let present: HashMap<u64, bool> = players.iter().map(|p| (p.1.0, p.4.health.dead)).collect();
            let falling: Vec<u64> =
                host.roster.standing().filter(|e| present.get(&e.id).is_none_or(|dead| *dead)).map(|e| e.id).collect();
            if !falling.is_empty() {
                let place = host.roster.eliminate(&falling, fight_s);
                info!(
                    "battle royale: {} robot(s) out at #{place}, {} left",
                    falling.len(),
                    host.roster.standing_count()
                );
            }
            let outcome = host.roster.outcome();
            if let Some(o) = outcome {
                host.roster.finish(o, fight_s);
            }
            for (_, id, _, score, _, _, _, _, _, _, _, _, seat) in &mut players {
                let Some(e) = host.roster.get_mut(id.0) else { continue };
                e.kills = score.kills;
                if let Some(mut seat) = seat {
                    let (placement, survived_s) = (e.placement, e.survived_s);
                    if seat.placement != placement || seat.survived_s != survived_s {
                        seat.placement = placement;
                        seat.survived_s = survived_s;
                    }
                }
            }
            // The winner stands (it holds #1 now, so the roster no longer counts it as standing).
            state.alive = match outcome {
                Some(Outcome::Winner(_)) => 1,
                Some(Outcome::Draw) => 0,
                None => host.roster.standing_count() as u16,
            };
            state.entrants = host.roster.entrants.len() as u16;
            if let Some(o) = outcome {
                let winner = match o {
                    Outcome::Winner(id) => Some(id),
                    Outcome::Draw => None,
                };
                m.phase = MatchPhase::Ended { winner: None, player: winner };
                state.stage = RoyaleStage::Over;
                state.winner = winner;
                host.over_s = 0.0;
                info!("battle royale over: {winner:?} after {fight_s:.0} s");
            }
        }
        RoyaleStage::Waiting | RoyaleStage::Over => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A host with a battle royale match (live, just started) on a flat 300 x 300 m map, and `n` robots in it.
    fn host(n: u64) -> (App, Vec<Entity>) {
        use vetf_sim::level::{Level, SpawnPoint};
        use vetf_sim::movement::collision::{CollisionWorld, Heightfield, TerrainRef};
        let d = GameData::embedded();
        let size = 301;
        let hf = Heightfield::new([0.0, 0.0], 1.0, size, size, vec![0.0; size * size], |_| false).unwrap();
        let mut world = CollisionWorld::default();
        world.terrain = Some(TerrainRef(std::sync::Arc::new(hf)));
        world.build_index();
        let spawns = [(40.0, -40.0), (260.0, -40.0), (40.0, -260.0), (260.0, -260.0)]
            .map(|(x, z)| SpawnPoint { pos: Vec3::new(x, 0.0, z), yaw: 0.0, team: None })
            .to_vec();
        let level = Level { name: "flat".into(), world, spawns, kill_y: -50.0, ..Default::default() };
        let mut app = App::new();
        app.add_message::<PlayerDied>().add_message::<crate::world_loot::SpawnLoot>();
        app.insert_resource(crate::config::Data(std::sync::Arc::new(d.clone())))
            .insert_resource(CurrentLevel(std::sync::Arc::new(level)))
            .insert_resource(crate::config::Cli::default())
            .init_resource::<crate::world_loot::LootRules>()
            .init_resource::<super::super::loot::PendingExtenders>()
            .init_resource::<LocalTimeline>()
            .init_resource::<RoyaleHost>()
            .add_systems(Update, (circle_damage, host_flow).chain());
        let rules = d.rules.deathmatch(MatchMode::Br);
        app.world_mut().spawn(MatchState {
            mode: MatchMode::Br,
            map: "flat".into(),
            score_a: 0,
            score_b: 0,
            score_limit: rules.score_limit,
            time_left_s: rules.time_limit_s,
            phase: MatchPhase::Lobby,
            lobby_name: String::new(),
            max_players: 24,
            rules: d.rules.rulesets.get(MatchMode::Br),
            mag_check: Default::default(),
            tick_hz: 60,
            snapshot_hz: 30,
            settings: super::super::mode_settings(&d, MatchMode::Br),
        });
        let players = (1..=n)
            .map(|id| {
                let l = vetf_sim::player::Loadout::default_for(&d, MatchMode::Br);
                app.world_mut()
                    .spawn((
                        PlayerId(id),
                        PlayerInfo { name: format!("R{id}"), team: None, bot: false },
                        Score::default(),
                        crate::server::fresh_vitals(&d, &l, MatchMode::Br),
                        PlayerMove(MoveState::spawn(Vec3::new(150.0, 0.0, -150.0), 1.0)),
                        PlayerLook::default(),
                        PlayerWeapon(WeaponState::new(&d, &l.weapon)),
                        PlayerItems(ItemState::for_loadout(&l)),
                        PlayerLoadout(l),
                        ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Netcode(id)),
                        PlayerNet::default(),
                    ))
                    .id()
            })
            .collect();
        (app, players)
    }

    fn state(app: &mut App) -> RoyaleState {
        app.world_mut().query::<&RoyaleState>().single(app.world()).unwrap().clone()
    }

    fn phase(app: &mut App) -> MatchPhase {
        app.world_mut().query::<&MatchState>().single(app.world()).unwrap().phase
    }

    fn set_phase(app: &mut App, phase: MatchPhase) {
        let mut q = app.world_mut().query::<&mut MatchState>();
        q.single_mut(app.world_mut()).unwrap().phase = phase;
    }

    /// Run updates until `done` holds (at most `max`).
    fn run_until(app: &mut App, max: u32, done: impl Fn(&mut App) -> bool) -> u32 {
        for k in 0..max {
            if done(app) {
                return k;
            }
            app.update();
        }
        panic!("not done after {max} updates");
    }

    /// The whole match on the host: START picks, the picks land spread on open ground, the frames step out with the
    /// pistol, the circle runs, robots that fall are placed, the last one standing wins, the end board, the lobby.
    #[test]
    fn a_match_runs_from_the_pick_to_the_last_robot_standing() {
        let r = royale();
        let (mut app, robots) = host(3);
        app.update();
        app.update();
        assert_eq!(state(&mut app).stage, RoyaleStage::Waiting, "the lobby");
        // START: the match goes live (the server's reset puts everyone down).
        set_phase(&mut app, MatchPhase::Live);
        app.update();
        let s = state(&mut app);
        assert_eq!((s.stage, s.entrants, s.alive), (RoyaleStage::Pick, 3, 3));
        // Two pick the same spot; the third picks nothing.
        for id in [1, 2] {
            app.world_mut().resource_mut::<RoyaleHost>().picks.insert(id, Vec2::new(100.0, -100.0));
        }
        let ticks = run_until(&mut app, 100_000, |a| state(a).stage == RoyaleStage::Drop);
        let dt = GameData::embedded().tick_dt();
        assert!((ticks as f32 * dt - r.pick_s).abs() < 0.5, "the pick lasts pick_s: {} s", ticks as f32 * dt);
        let landings: Vec<Vec3> =
            robots.iter().map(|e| app.world().get::<RoyaleSeat>(*e).unwrap().landing.expect("a landing")).collect();
        for (i, a) in landings.iter().enumerate() {
            for b in &landings[i + 1..] {
                assert!(Vec2::new(a.x, a.z).distance(Vec2::new(b.x, b.z)) >= r.landing.min_spacing_m - 1e-3);
            }
        }
        assert!(
            Vec2::new(landings[0].x, landings[0].z).distance(Vec2::new(100.0, -100.0)) < 1.0,
            "the first pick holds"
        );
        assert!(robots.iter().all(|e| app.world().get::<Vitals>(*e).unwrap().health.dead), "in their pods: no bodies");
        // The drop: then they step out, alive, by their pods, with the pistol.
        run_until(&mut app, 100_000, |a| state(a).stage == RoyaleStage::Fight);
        for (e, landing) in robots.iter().zip(&landings) {
            let w = app.world();
            assert!(!w.get::<Vitals>(*e).unwrap().health.dead);
            let pos = w.get::<PlayerMove>(*e).unwrap().0.pos;
            assert!(Vec2::new(pos.x, pos.z).distance(Vec2::new(landing.x, landing.z)) < r.drop.step_out_m + 0.1);
            let l = &w.get::<PlayerLoadout>(*e).unwrap().0;
            assert!(l.weapon.spec(&GameData::embedded()).is_sidearm() && l.kit.is_empty());
        }
        assert!(app.world().resource::<crate::world_loot::LootRules>().enabled, "looting on for the fight");
        // One falls: #3; another: #2, and the last one standing wins.
        app.world_mut().get_mut::<Vitals>(robots[0]).unwrap().health.dead = true;
        app.update();
        assert_eq!(app.world().get::<RoyaleSeat>(robots[0]).unwrap().placement, 3);
        assert_eq!(state(&mut app).alive, 2);
        app.world_mut().get_mut::<Vitals>(robots[2]).unwrap().health.dead = true;
        app.update();
        assert_eq!(phase(&mut app), MatchPhase::Ended { winner: None, player: Some(2) });
        let s = state(&mut app);
        assert_eq!((s.stage, s.winner, s.alive), (RoyaleStage::Over, Some(2), 1));
        assert_eq!(app.world().get::<RoyaleSeat>(robots[1]).unwrap().placement, 1);
        assert_eq!(app.world().get::<RoyaleSeat>(robots[2]).unwrap().placement, 2);
        // The end board, then the lobby; looting goes back off.
        run_until(&mut app, 100_000, |a| phase(a) == MatchPhase::Lobby);
        app.update();
        assert_eq!(state(&mut app).stage, RoyaleStage::Waiting);
        assert!(!app.world().resource::<crate::world_loot::LootRules>().enabled);
    }

    /// Outside the circle robots lose health, through no halo, until they fall to it; inside they do not.
    #[test]
    fn the_circle_kills_those_outside_it() {
        let (mut app, robots) = host(2);
        app.update();
        set_phase(&mut app, MatchPhase::Live);
        app.update();
        run_until(&mut app, 100_000, |a| state(a).stage == RoyaleStage::Fight);
        // A circle around the first robot only, closing at 25 per second.
        let at = app.world().get::<PlayerMove>(robots[0]).unwrap().0.pos;
        let plan = CirclePlan {
            circles: vec![vetf_sim::royale::Circle::new(Vec2::new(at.x, at.z), 5.0); 2],
            phases: vec![vetf_sim::royale::PhaseSpec {
                wait_s: 1000.0,
                shrink_s: 1.0,
                radius_m: 5.0,
                damage_per_s: 25.0,
            }],
            first_phase: 0,
        };
        app.world_mut().resource_mut::<RoyaleHost>().plan = Some(plan);
        app.world_mut().get_mut::<PlayerMove>(robots[1]).unwrap().0.pos = at + Vec3::new(50.0, 0.0, 0.0);
        let torso = |a: &App, e: Entity| a.world().get::<Vitals>(e).unwrap().health.hp.torso;
        let before = torso(&app, robots[1]);
        app.update();
        app.update();
        let dt = GameData::embedded().tick_dt();
        let ticks = run_until(&mut app, 100_000, |a| a.world().get::<Vitals>(robots[1]).unwrap().health.dead);
        let secs = ticks as f32 * dt;
        assert!((secs - before / 25.0).abs() < 1.0, "falls in about {} s: {secs}", before / 25.0);
        assert_eq!(torso(&app, robots[0]), before, "inside: untouched");
    }

    /// The drop's kit: the frame and the pistol picked (its sidearm, or a pistol main gun), standard rounds in the
    /// start magazines, no halo, no heals, no throwables; the default pistol when none was picked; SCRAP CLAW keeps its
    /// claw.
    #[test]
    fn players_drop_with_their_frame_and_a_pistol() {
        let d = GameData::embedded();
        let f = RoyaleFile::embedded();
        let mut c = crate::server::default_choice(&d);
        c.frame = "rearview".into();
        c.sidearm = Some(GunChoice::new("hc50_mastiff"));
        let l = royale_loadout(&d, &f, Some(&c));
        assert_eq!(l.weapon.spec(&d).id, "hc50_mastiff", "the picked pistol");
        assert!(l.weapon.spec(&d).is_sidearm());
        assert_eq!(l.weapon.mags.len(), f.start.start_mags as usize);
        assert!(l.weapon.mags.iter().all(|m| m.choice == AmmoChoice::STANDARD));
        assert_eq!((l.primary2.is_none(), l.sidearm.is_none()), (true, true), "nothing else");
        assert_eq!(l.halo.cores, vetf_sim::ZoneTable::splat(0), "no halo cores");
        assert!(l.kit.is_empty(), "no healing items");
        assert_eq!(l.throws, vetf_sim::throwable::ThrowKit::default(), "no throwables");
        assert_eq!(l.frame, "rearview", "the frame picked");
        // No sidearm picked: the default pistol; a rifle is never taken.
        c.sidearm = None;
        assert_eq!(royale_loadout(&d, &f, Some(&c)).weapon.spec(&d).id, f.start.sidearm);
        assert_eq!(royale_loadout(&d, &f, None).weapon.spec(&d).id, f.start.sidearm);
        // A pistol as the main gun (a one-handed frame's pick) counts.
        c.weapon = "hc50_mastiff".into();
        c.attachments.clear();
        assert_eq!(royale_loadout(&d, &f, Some(&c)).weapon.spec(&d).id, "hc50_mastiff");
        // SCRAP CLAW: melee only, its claw is its weapon.
        c.frame = "scrap_claw".into();
        let claw = royale_loadout(&d, &f, Some(&c));
        assert!(claw.frame(&d).melee_only());
        // A frame that does not exist: the default.
        c.frame = "no_such_frame".into();
        assert_eq!(royale_loadout(&d, &f, Some(&c)).frame(&d).id, d.frames.default);
    }

    /// The lobby's BOTS fill only the seats players leave free.
    #[test]
    fn the_bot_count_fits_the_free_seats() {
        assert_eq!(bots_wanted(7, 16, 1, 0), (7, 0));
        assert_eq!(bots_wanted(7, 16, 1, 9), (7, 9), "too many: some leave");
        assert_eq!(bots_wanted(20, 16, 2, 3), (14, 3), "within the free seats");
        assert_eq!(bots_wanted(5, 4, 4, 2), (0, 2), "no free seat: no bot");
    }

    /// Outside the circle the damage is the phase's per second; inside none.
    #[test]
    fn the_circle_hurts_only_outside() {
        let c = CircleNow {
            phase: 1,
            now: vetf_sim::royale::Circle::new(Vec2::ZERO, 50.0),
            damage_per_s: 5.0,
            ..default()
        };
        assert_eq!(pulse_damage(&c, Vec2::new(10.0, 10.0), 0.5), 0.0);
        assert!((pulse_damage(&c, Vec2::new(60.0, 0.0), 0.5) - 2.5).abs() < 1e-5);
    }
}
