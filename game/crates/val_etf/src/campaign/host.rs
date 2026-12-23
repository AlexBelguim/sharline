//! The campaign's mission on the host (CAMPAIGN.md 7.3). Every tick of a live campaign match it builds the mission
//! machine's inputs from the world and acts on what the machine says ([`MissionRun::tick`]):
//!
//! - **the drop**: the squad comes in by pod over the mission's drop zone; a frame that dies drops again near a living
//!   squad member after the difficulty's wait, while it has frames left; a player who joins mid-mission drops in too;
//!   a wipe brings the whole squad back by pod;
//! - **the enemies**: each spawn order is a seat bot on team B with its role's gun and health and a goal ([`BotGoal`]:
//!   its post for GUARD, the objective for ATTACK); the dead go after `corpse_s`;
//! - **the objectives' world side**: F presses and holds, hits, the carrier's slow (`Wounds::carry_speed`), beaming up;
//! - **the end**: the match ends with the mission (team A won, team B on a failure), the debrief shows for
//!   `debrief_s`, then everyone is back in the lobby.
//!
//! A mission may loot (`loot`: the tutorial quests): looting is on while it is picked, its boxes are laid when it starts,
//! and the squad may start with nothing but the frame. An enemy role may be a Caretakers' machine.
//!
//! What the clients see goes out on the match entity's [`CampaignState`]. The squad wears the mission's LOANER kit.

use crate::boss::host::{Boss, BossCrew, health_share};
use crate::boss::spawn::{Entrance, Spawns};
use crate::bots::{Bot, BotControl, BotGoal, Tuning, bot_id, next_bot_number};
use crate::config::{Cli, CurrentLevel, Data};
use crate::interact::InteractPressed;
use crate::machines::MachinesData;
use crate::machines::host::HostMachine;
use crate::machines::spawn::Spawner;
use crate::net::{NetRequest, Role, Session};
use crate::server::{ServerPlayer, fresh_vitals, is_hosting, loadout_from_choice, loadout_fuel, new_player};
use crate::shared::SimSystems;
use crate::world_loot::host::{Carries, HostLoot};
use crate::world_loot::{LootRules, LootStart, SpawnLoot, SpawnWhat};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use vetf_net::campaign::{FeedKind, LeadBar, PodDrop};
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::bot::BotBrain;
use vetf_sim::campaign::MissionFile;
use vetf_sim::campaign::file::{CrewRole, Ending};
use vetf_sim::campaign::{
    Behaviour, CampaignData, Deeds, EnemyFrame, EnemyOrder, LoanerKit, MissionEvent, MissionInputs, MissionRun,
    RoleSpec, SquadFrame,
};
use vetf_sim::input::{Buttons, view_dir};
use vetf_sim::inventory::UidGen;
use vetf_sim::items::ItemState;
use vetf_sim::level::{Level, SpawnPoint, Team};
use vetf_sim::machines::brain::Mind;
use vetf_sim::machines::{Kind, MachinesFile};
use vetf_sim::movement::{MoveMode, MoveState};
use vetf_sim::weapon::{WeaponAction, WeaponState};

pub(super) fn build(app: &mut App) {
    app.init_resource::<HostMission>()
        .init_resource::<DevAsk>()
        .init_resource::<QuestAsk>()
        .add_systems(Update, (pick_mission, dev_keys, quest_over).run_if(is_hosting))
        .add_systems(
            FixedUpdate,
            mission_looting.after(crate::raid::host::raid_looting).before(crate::server::respawn_players),
        )
        .add_systems(
            FixedUpdate,
            run_mission.in_set(SimSystems::Resolve).after(crate::server::stamp_raid_clock).run_if(is_hosting),
        );
}

/// A campaign enemy (host only): its role, its wave and tag, what it does, and where it spawned.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct CampaignEnemy {
    pub role: String,
    pub wave: String,
    pub tag: Option<String>,
    pub behaviour: Behaviour,
    pub home: Vec3,
    pub lead: bool,
}

/// The host's dev keys for playtests (CAMPAIGN_PLAYTEST_1.md): Ctrl+Shift+C calls the yard crane (the three stop
/// scripts in turn), Ctrl+Shift+K downs every enemy standing.
#[derive(Resource, Debug, Default)]
pub(crate) struct DevAsk {
    crane: bool,
    clear: bool,
    next_stop: usize,
}

fn dev_keys(keys: Option<Res<ButtonInput<KeyCode>>>, matches: Query<&MatchState>, mut ask: ResMut<DevAsk>) {
    let Some(keys) = keys else { return };
    if !matches.iter().next().is_some_and(|m| m.mode.is_campaign() && m.phase == MatchPhase::Live) {
        return;
    }
    let held = |a: KeyCode, b: KeyCode| keys.pressed(a) || keys.pressed(b);
    if !(held(KeyCode::ControlLeft, KeyCode::ControlRight) && held(KeyCode::ShiftLeft, KeyCode::ShiftRight)) {
        return;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        ask.crane = true;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        ask.clear = true;
    }
}

/// What the host keeps of the mission between ticks.
#[derive(Resource, Default)]
pub(crate) struct HostMission {
    run: Option<MissionRun>,
    /// What the clients see (copied onto the match entity when it changes).
    shown: CampaignState,
    /// Squad frames in their pods: the raid tick they step out on, and where.
    falling: BTreeMap<u64, (u32, SpawnPoint)>,
    /// Squad frames waiting for a new pod: the raid tick it launches on.
    waiting: BTreeMap<u64, u32>,
    /// Squad frames out of frames (no new pod).
    out: BTreeSet<u64>,
    /// Squad frames seen in this mission (a new one drops in).
    known: BTreeSet<u64>,
    /// Each squad frame's health and shield last tick (a drop is a hit).
    felt: BTreeMap<u64, (f32, f32)>,
    /// Each dead enemy's tick of death.
    corpses: BTreeMap<u64, u32>,
    /// The tick the mission ended on (the debrief runs from it).
    ended: Option<u32>,
    /// Enemies spawned so far (their order, for the bots' `added`).
    spawned: u64,
}

/// The mission the hosted game was started for ([`NetRequest::Mission`]): picked instead of the map's first one, and the
/// game closes after it.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub(crate) struct QuestAsk(pub Option<String>);

/// A mission played alone from the menu goes back there after its debrief: there is no lobby to go back to.
fn quest_over(
    ask: Res<QuestAsk>,
    session: Res<Session>,
    matches: Query<&MatchState>,
    mut requests: MessageWriter<NetRequest>,
) {
    if ask.0.is_some() && session.alone() && matches.iter().any(|m| m.phase == MatchPhase::Lobby) {
        requests.write(NetRequest::Leave { reason: None });
    }
}

/// A mission with `loot` loots; afterwards looting is as the command line has it.
/// (Not only while hosting: a mission left halfway switches it off as well.)
fn mission_looting(
    session: Res<Session>,
    matches: Query<&MatchState>,
    cli: Res<Cli>,
    mut rules: ResMut<LootRules>,
    mut ours: Local<bool>,
) {
    let hosted = matches.iter().next().filter(|_| session.role == Role::Host);
    let loot = hosted.and_then(super::mission_of).and_then(|m| m.loot.as_ref());
    match loot {
        Some(l) => {
            let start = if l.empty_start { LootStart::Empty } else { LootStart::Loadout };
            let want = LootRules { enabled: true, start, ..default() };
            if *rules != want {
                *rules = want;
            }
            *ours = true;
        }
        None if *ours => {
            *rules = LootRules { enabled: cli.loot, ..default() };
            *ours = false;
        }
        None => {}
    }
}

/// The mission's boxes, with the same things in them every time.
fn lay_boxes(data: &GameData, m: &MissionFile) -> Vec<SpawnLoot> {
    let mut uids = UidGen::default();
    m.loot
        .iter()
        .flat_map(|l| &l.boxes)
        .map(|b| SpawnLoot {
            at: vetf_sim::campaign::file::bevy(b.at),
            yaw: b.yaw.to_radians(),
            what: SpawnWhat::Items {
                items: b.items.iter().flat_map(|g| data.inventory.grant_items(g, data, &mut uids)).collect(),
                container: Some(b.kind.clone()),
            },
            id: b.id.clone(),
        })
        .collect()
}

/// What a frame does this tick that a tutorial waits for.
fn deeds(mv: &MoveState, w: &WeaponState) -> Deeds {
    let mut d = Deeds::default();
    d.set(Deeds::JUMP, mv.mode == MoveMode::Air && mv.vel.y > 0.0 && mv.prev_buttons.0 & Buttons::JUMP != 0);
    d.set(Deeds::SPRINT, mv.sprinting && mv.mode == MoveMode::Ground);
    d.set(Deeds::SLIDE, mv.mode == MoveMode::Slide);
    d.set(Deeds::JET, mv.mode == MoveMode::Jetpack);
    // (with no gun there is one with no rounds: `vetf_sim::inventory::gear`)
    d.set(Deeds::ARM, w.rounds.get(w.loaded as usize).is_some_and(|r| *r > 0));
    d.set(Deeds::RELOAD, matches!(w.action, WeaponAction::Reloading { .. }));
    d.set(Deeds::MAG_CHECK, matches!(w.action, WeaponAction::MagChecking { .. }));
    d
}

/// Whether a frame looks at one of the mission's machines that has not noticed anyone.
fn watching(cd: &CampaignData, level: &Level, world: &MissionWorld, eye: Vec3, dir: Vec3) -> bool {
    world.machines.iter().filter(|(_, h, _)| h.m.alive() && h.m.mind == Mind::Idle).any(|(_, h, _)| {
        let at = h.m.centre(world.file.0.kind(h.m.kind));
        cd.objectives.watch.in_view(eye, dir, at) && level.world.line_of_sight(eye, at)
    })
}

/// `--mission` and `--difficulty` on the hosted lobby, once; and the pick kept to a mission on the match's map.
fn pick_mission(
    cli: Res<Cli>,
    ask: Res<QuestAsk>,
    mut matches: Query<(Entity, &mut MatchState)>,
    mut done: Local<Option<Entity>>,
) {
    let Some((e, mut m)) = matches.iter_mut().next() else {
        *done = None;
        return;
    };
    if !m.mode.is_campaign() {
        return;
    }
    let cd = super::data();
    if *done != Some(e) {
        *done = Some(e);
        let mut pick = m.settings.campaign;
        if let Some(id) = ask.0.as_ref().or(cli.mission.as_ref()) {
            match cd.index_of(id) {
                Some(i) => pick.mission = i,
                None => error!("mission {id}: no such mission in campaign.ron's chapters"),
            }
        }
        if let Some(d) = cli.difficulty {
            pick.difficulty = d;
        }
        if m.settings.campaign != pick {
            m.settings.campaign = pick;
        }
    }
    let on_map = cd.picked(m.settings.campaign).is_some_and(|mf| mf.map == m.map.trim().to_ascii_lowercase());
    if !on_map && let Some(i) = super::first_on(&m.map) {
        m.settings.campaign.mission = i;
    }
}

/// A player as the mission sees it.
type Frame = (
    Entity,
    &'static PlayerId,
    &'static PlayerInfo,
    &'static mut Vitals,
    &'static mut PlayerMove,
    &'static mut PlayerLook,
    &'static mut PlayerWeapon,
    &'static mut PlayerItems,
    &'static mut PlayerLoadout,
    &'static mut ServerPlayer,
    &'static mut PlayerNet,
    &'static mut Score,
    Option<&'static CampaignEnemy>,
    Option<&'static mut BotGoal>,
);

/// The squad: team A (every player and the lobby's bots).
fn squad(info: &PlayerInfo, enemy: Option<&CampaignEnemy>) -> bool {
    enemy.is_none() && info.team != Some(Team::B)
}

/// The machines and the loot, as the mission works them.
#[derive(SystemParam)]
struct MissionWorld<'w, 's> {
    machines: Query<'w, 's, (Entity, &'static HostMachine, &'static CampaignEnemy)>,
    spawner: ResMut<'w, Spawner>,
    file: Res<'w, MachinesData>,
    loot: Res<'w, HostLoot>,
    boxes: MessageWriter<'w, SpawnLoot>,
    /// Bosses and their dockers.
    crews: Spawns<'w, 's>,
    bosses: Query<'w, 's, &'static mut Boss>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run_mission(
    data: Res<Data>,
    tuning: Res<Tuning>,
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    mut presses: MessageReader<InteractPressed>,
    mut matches: Query<(Entity, &mut MatchState, &MatchClock, Option<&mut CampaignState>)>,
    mut players: Query<Frame>,
    bots: Query<&Bot>,
    mut host: ResMut<HostMission>,
    mut dev: ResMut<DevAsk>,
    ask: Res<QuestAsk>,
    mut world: MissionWorld,
    mut commands: Commands,
) {
    let pressed: Vec<Entity> = presses.read().map(|p| p.player).collect();
    let Some(level) = level else { return };
    let Some((match_e, mut m, clock, state)) = matches.iter_mut().next() else {
        *host = HostMission::default();
        return;
    };
    let hz = (1.0 / time.timestep().as_secs_f32().max(1e-4)).round();
    let now = clock.0.raid_tick(timeline.tick().0);
    let cd = super::data();
    let secs = |s: f32| (s.max(0.0) * hz).round() as u32;
    let mode = m.mode;
    // Out of a mission (another mode, the lobby, the host's BACK TO LOBBY): nothing of it stays.
    let mission = super::mission_of(&m).filter(|_| m.phase != MatchPhase::Lobby);
    let Some(mf) = mission else {
        if host.run.is_some() || state.is_some() {
            info!("the campaign mission is over: its enemies go");
            for p in &players {
                if p.12.is_some() {
                    commands.entity(p.0).despawn();
                }
            }
            for mut p in &mut players {
                p.3.wounds.carry_speed = 0.0;
            }
            commands.entity(match_e).remove::<CampaignState>();
            *host = HostMission::default();
        }
        return;
    };
    // The debrief, then back to the lobby.
    if let MatchPhase::Ended { .. } = m.phase {
        let ended = *host.ended.get_or_insert(now);
        if now >= ended + secs(cd.campaign.debrief_s) {
            info!("the debrief is over: back to the lobby");
            m.phase = MatchPhase::Lobby;
            m.time_left_s = m.settings.time_limit_s;
            for mut p in &mut players {
                if p.12.is_some() {
                    commands.entity(p.0).despawn();
                    continue;
                }
                *p.11 = Score::default();
                p.10.ready = false;
                p.3.wounds.carry_speed = 0.0;
                p.3.health.dead = true;
                p.3.respawn_s = 0.0;
                p.3.awaiting_respawn = false;
            }
            commands.entity(match_e).remove::<CampaignState>();
            *host = HostMission::default();
        }
        return;
    }
    // Which mission a quest is for is settled in the first frame ([`pick_mission`]).
    if host.run.is_none() && ask.0.as_ref().is_some_and(|id| *id != mf.id) {
        return;
    }
    let host = &mut *host;
    let fall_ticks = secs(cd.campaign.drop.fall_s);
    let pod = cd.campaign.drop.pod_spec();
    // The mission starts: everyone into a pod over the drop zone.
    if host.run.is_none() {
        let mut ids: Vec<u64> = players.iter().filter(|p| squad(p.2, p.12)).map(|p| p.1.0).collect();
        ids.sort_unstable();
        let d = m.settings.campaign.difficulty;
        info!("campaign: {} at {} for {} frame(s)", mf.id, d.label(), ids.len());
        let mut run = MissionRun::new(mf, d, now);
        run.set_scaling(cd, ids.len());
        *host = HostMission { shown: CampaignState { run: run.state.clone(), ..default() }, ..default() };
        host.run = Some(run);
        world.boxes.write_batch(lay_boxes(&data, mf));
        let points = mf.drop.points(ids.len(), cd.campaign.drop.spread_m);
        let yaw = design_yaw(mf.drop.yaw);
        for (id, at) in ids.iter().zip(points) {
            launch(host, &level.0, &pod, *id, ground(&level.0, at), yaw, now, fall_ticks);
            host.known.insert(*id);
        }
    }
    // Out of the resource for the tick (the rest of it is borrowed alongside); back at the end.
    let Some(mut owned) = host.run.take() else { return };
    let run = &mut owned;
    let beamed_before: Vec<u64> = run.state.beamed.clone();
    // The dev keys.
    if std::mem::take(&mut dev.crane) {
        use vetf_sim::maps::harbour_yard::crane::{MOVER_ID, STOP_SCRIPTS};
        let script = STOP_SCRIPTS[dev.next_stop % STOP_SCRIPTS.len()];
        dev.next_stop += 1;
        info!("dev: the yard crane runs {script}");
        run.state.movers.start(MOVER_ID, script, now);
    }
    if std::mem::take(&mut dev.clear) {
        info!("dev: every enemy goes down");
        for mut p in &mut players {
            if p.12.is_some() && !p.3.health.dead {
                p.3.health.dead = true;
            }
        }
    }

    // ------------------------------------------------------------------ the inputs
    let mut frames: Vec<SquadFrame> = Vec::new();
    let mut living: Vec<(u64, Vec3)> = Vec::new();
    let mut foes: Vec<(u64, Vec3, bool, String, Option<String>, f32)> = Vec::new();
    for (e, id, info, v, mv, look, w, _, lo, .., enemy, _) in &players {
        if let Some(en) = enemy {
            foes.push((id.0, mv.0.pos, !v.health.dead, en.wave.clone(), en.tag.clone(), health_share(v)));
            continue;
        }
        if !squad(info, None) {
            continue;
        }
        let alive = !v.health.dead && !host.falling.contains_key(&id.0);
        let felt = (v.health.hp.iter().map(|(_, h)| *h).sum::<f32>(), v.shield.total());
        let before = host.felt.insert(id.0, felt);
        let hurt = before.is_some_and(|(hp, sh)| felt.0 < hp - 0.01 || felt.1 < sh - 0.01);
        let (eye, dir) = (mv.0.eye_pos(), view_dir(look.yaw, look.pitch));
        let mut does = deeds(&mv.0, &w.0);
        does.set(Deeds::FILL_SHIELD, alive && (lo.0.tank.grade == 0 || v.shield.cell(0).fuel >= lo.0.tank.capacity));
        does.set(Deeds::WATCH, alive && watching(cd, &level.0, &world, eye, dir));
        frames.push(SquadFrame {
            id: id.0,
            feet: mv.0.pos,
            eye,
            dir,
            alive,
            hurt,
            pressed: pressed.contains(&e),
            held: w.0.prev_buttons.0 & Buttons::INTERACT != 0,
            deeds: does,
        });
        if alive && !run.state.beamed(id.0) {
            living.push((id.0, mv.0.pos));
        }
    }
    for (_, h, en) in &world.machines {
        // (no trigger asks how worn a machine is)
        foes.push((h.m.id, h.m.pose.pos, h.m.alive(), en.wave.clone(), en.tag.clone(), 1.0));
    }
    let enemies: Vec<EnemyFrame> = foes
        .iter()
        .map(|(id, feet, alive, wave, tag, health)| EnemyFrame {
            id: *id,
            feet: *feet,
            alive: *alive,
            health: *health,
            wave,
            tag: tag.as_deref(),
        })
        .collect();
    let standing = foes.iter().filter(|f| f.2).count();
    let room = (cd.campaign.max_alive as usize).saturating_sub(standing);
    let open = if mf.loot.is_some() { world.loot.open_spots() } else { Vec::new() };
    let pocketed: Vec<String> = frames.iter().flat_map(|f| world.loot.pocketed(f.id)).map(str::to_string).collect();
    let inputs = MissionInputs {
        tick: now,
        hz,
        squad: &frames,
        enemies: &enemies,
        open_boxes: &open,
        pocketed: &pocketed,
        spawn_room: room,
    };
    let events = run.tick(cd, &inputs);

    // ------------------------------------------------------------------ what it said
    let mut numbers: Vec<u32> = bots.iter().map(|b| b.n).collect();
    let mut gone: BTreeSet<u64> = BTreeSet::new();
    let mut restart = false;
    let face = living.first().map(|l| l.1);
    for ev in events {
        match ev {
            MissionEvent::Radio(id) => host.shown.tell(now, FeedKind::Radio(id)),
            MissionEvent::Banner(text) => host.shown.tell(now, FeedKind::Banner(text)),
            MissionEvent::Intel { id, by } => host.shown.tell(now, FeedKind::Intel(id, by)),
            MissionEvent::SpawnEnemy(order) if machine_of(cd, &order).is_some() => {
                spawn_machine(
                    &mut commands,
                    &mut world.spawner,
                    &world.file.0,
                    cd,
                    &order,
                    now,
                    living.first().copied(),
                );
            }
            MissionEvent::SpawnEnemy(order) if crew_of(cd, &order).is_some() => {
                spawn_crew(&mut world.crews, &data, cd, mode, &order, face);
            }
            MissionEvent::Finish(tag) => {
                // The nearest of the squad to him; their fall is the mission's to answer (`OnSquadDown`).
                for (e, .., enemy, _) in &players {
                    let him = enemy.filter(|en| en.wave == tag || en.tag.as_deref() == Some(tag.as_str()));
                    let (Some(_), Ok(mut boss)) = (him, world.bosses.get_mut(e)) else { continue };
                    let near = living.iter().min_by(|a, b| a.1.distance(boss.home).total_cmp(&b.1.distance(boss.home)));
                    if let Some((id, _)) = near {
                        info!("{tag} goes for {id:x}, to end it");
                        boss.finish(*id);
                    }
                }
            }
            MissionEvent::SpawnEnemy(order) => {
                let n = next_bot_number(&numbers);
                numbers.push(n);
                host.spawned += 1;
                let added = 1_000_000 + host.spawned;
                spawn_enemy(&mut commands, &data, &tuning, cd, mode, &order, n, added, face);
            }
            MissionEvent::Despawn(tag) => {
                for (_, id, _, _, _, _, _, .., enemy, _) in &players {
                    if enemy.is_some_and(|e| e.wave == tag || e.tag.as_deref() == Some(tag.as_str())) {
                        gone.insert(id.0);
                    }
                }
                for (e, _, en) in &world.machines {
                    if en.wave == tag || en.tag.as_deref() == Some(tag.as_str()) {
                        commands.entity(e).despawn();
                    }
                }
            }
            MissionEvent::DespawnAll => {
                for (e, ..) in &world.machines {
                    commands.entity(e).despawn();
                }
                for (_, id, .., enemy, _) in &players {
                    if enemy.is_some() {
                        gone.insert(id.0);
                    }
                }
            }
            MissionEvent::Restarted(stage) => {
                info!("the squad wiped: back to stage {stage}");
                restart = true;
            }
            MissionEvent::Checkpoint(n) => info!("checkpoint {n}"),
            MissionEvent::Ended(end) => {
                info!("the mission ends: {end:?}");
                let winner = if end == Ending::Won { Team::A } else { Team::B };
                m.phase = MatchPhase::Ended { winner: Some(winner), player: None };
                host.ended = Some(now);
            }
            MissionEvent::StageStarted(s) => info!("stage {s} starts"),
            MissionEvent::MoverStarted(mover, script) => info!("{mover} runs {script}"),
            MissionEvent::ObjectiveDone(i) => info!("objective {i} done"),
            MissionEvent::ObjectiveFailed(i) => info!("objective {i} failed"),
            MissionEvent::PickedUp { objective, by } => info!("{by:x} takes objective {objective}'s item"),
            MissionEvent::Dropped { objective, .. } => info!("objective {objective}'s item is dropped"),
            MissionEvent::Delivered { objective, .. } => info!("objective {objective}'s item is delivered"),
            MissionEvent::Beamed(id) => info!("{id:x} beams up"),
            MissionEvent::ObjectiveActive(_) => {}
        }
    }
    let run_state = run.state.clone();
    let respawn = cd.campaign.difficulty(run_state.difficulty).respawn_s;
    let move_mult = cd.objectives.carry.move_mult;

    // ------------------------------------------------------------------ the squad
    // Where a stage puts its frames down again, when the mission says.
    let stage = mf.stages.get(run_state.stage as usize).map(|s| s.id.as_str()).unwrap_or("");
    let stage_at = mf.places.get(&format!("respawn_{stage}")).map(|p| vetf_sim::campaign::file::bevy(*p));
    if restart {
        let mut ids: Vec<u64> = frames.iter().map(|f| f.id).filter(|id| !run_state.beamed(*id)).collect();
        ids.sort_unstable();
        host.waiting.clear();
        host.out.clear();
        let points = match stage_at {
            Some(c) => (0..ids.len()).map(|i| c + Vec3::X * (i as f32 * cd.campaign.drop.spread_m)).collect(),
            None => mf.drop.points(ids.len(), cd.campaign.drop.spread_m),
        };
        for (id, p) in ids.iter().zip(points) {
            launch(host, &level.0, &pod, *id, ground(&level.0, p), design_yaw(mf.drop.yaw), now, fall_ticks);
        }
    }
    // (a frame that starts with nothing wears what its inventory holds: `world_loot`)
    let empty = mf.loot.as_ref().is_some_and(|l| l.empty_start);
    let kit = cd.kit(mf).filter(|_| !empty).map(|k| loaner_choice(&data, k));
    for (_, id, info, mut v, mut mv, mut look, mut w, mut it, mut lo, mut sp, _, _, enemy, _) in &mut players {
        if !squad(info, enemy) {
            continue;
        }
        let id = id.0;
        // Beamed up: out of play, held high over the pad until the squad is out.
        if run_state.beamed(id) {
            if !beamed_before.contains(&id) || !v.health.dead {
                v.health.dead = true;
                v.awaiting_respawn = false;
                v.respawn_s = 0.0;
                v.wounds.carry_speed = 0.0;
                mv.0.pos.y += 400.0;
                mv.0.vel = Vec3::ZERO;
            }
            continue;
        }
        // Someone new mid-mission: they drop in next to the squad.
        if host.known.insert(id) && !host.falling.contains_key(&id) {
            let at = near_landing(&level.0, &living, cd.campaign.drop.near_m, id)
                .unwrap_or_else(|| ground(&level.0, mf.drop.points(1, 0.0)[0]));
            launch(host, &level.0, &pod, id, at, look.yaw, now, fall_ticks);
        }
        if let Some((land, spawn)) = host.falling.get(&id).copied() {
            if now >= land {
                host.falling.remove(&id);
                if let Some(choice) = &kit {
                    match loadout_from_choice(&data, choice, mode) {
                        Ok(l) => {
                            lo.0 = l;
                            sp.choice = Some(choice.clone());
                        }
                        Err(e) => warn!("the LOANER kit does not fit the campaign ({e:?})"),
                    }
                }
                *v = fresh_vitals(&data, &lo.0, mode);
                mv.0 = MoveState::spawn(spawn.pos, loadout_fuel(&data, &lo.0));
                *look = PlayerLook { yaw: spawn.yaw, pitch: 0.0 };
                w.0 = WeaponState::new(&data, &lo.0.weapon);
                it.0 = ItemState::for_loadout(&lo.0);
                sp.history.clear();
                sp.shots.clear();
                sp.last_attacker = None;
                sp.life.new_life();
                sp.death = None;
                sp.recap_due = false;
                sp.respawn_asked = false;
                host.out.remove(&id);
            } else if !v.health.dead {
                v.health.dead = true;
                v.awaiting_respawn = false;
                mv.0.vel = Vec3::ZERO;
            }
            continue;
        }
        if v.health.dead {
            // No death screen: the campaign's own line says when the next pod comes (`campaign::hud`).
            v.awaiting_respawn = false;
            v.wounds.carry_speed = 0.0;
            if let Some(launch_at) = host.waiting.get(&id).copied() {
                if now >= launch_at {
                    host.waiting.remove(&id);
                    let at = near_landing(&level.0, &living, cd.campaign.drop.near_m, id ^ now as u64)
                        .or(stage_at)
                        .unwrap_or_else(|| ground(&level.0, mf.drop.points(1, 0.0)[0]));
                    launch(host, &level.0, &pod, id, at, look.yaw, now, fall_ticks);
                }
            } else if !host.out.contains(&id) {
                match respawn.filter(|_| run.may_respawn(cd, id)) {
                    Some(wait) => {
                        host.waiting.insert(id, now + secs(wait));
                    }
                    None => {
                        info!("{} is out of frames", info.name);
                        host.out.insert(id);
                    }
                }
            }
            continue;
        }
        // The carrier: slow, no jetpack, sidearm in hand (`vetf_sim::player`).
        let carry = if run_state.carrying(mf, id).is_some() { move_mult.clamp(0.05, 1.0) } else { 0.0 };
        if v.wounds.carry_speed != carry {
            v.wounds.carry_speed = carry;
        }
    }

    // ------------------------------------------------------------------ the enemies
    let tagged = |t: &str| foes.iter().find(|f| f.2 && f.4.as_deref() == Some(t)).map(|f| f.1);
    let squad_at = |id: u64| living.iter().find(|l| l.0 == id).map(|l| l.1);
    let mut lead: Option<LeadBar> = None;
    for (e, id, _, v, _, _, _, _, _, _, _, _, enemy, goal) in &mut players {
        let Some(enemy) = enemy else { continue };
        if gone.contains(&id.0) {
            commands.entity(e).despawn();
            host.corpses.remove(&id.0);
            continue;
        }
        if v.health.dead {
            let died = *host.corpses.entry(id.0).or_insert(now);
            if now >= died + secs(cd.campaign.corpse_s) {
                commands.entity(e).despawn();
                host.corpses.remove(&id.0);
            }
            continue;
        }
        let want = BotGoal(run_state.enemy_goal(mf, &enemy.behaviour, enemy.home, &tagged, &squad_at));
        if let Some(mut g) = goal
            && *g != want
        {
            *g = want;
        }
        if enemy.lead && lead.is_none() {
            let (hp, max) =
                (v.health.hp.iter().map(|(_, h)| *h).sum::<f32>(), v.health.max.iter().map(|(_, h)| *h).sum::<f32>());
            let name = cd.campaign.roles.get(&enemy.role).map_or(enemy.role.to_uppercase(), |r| r.name.clone());
            lead = Some(LeadBar { name, health: ((hp / max.max(1e-3)).clamp(0.0, 1.0) * 255.0).round() as u8 });
        }
    }

    // ------------------------------------------------------------------ out to the clients
    host.shown.run = run_state;
    host.shown.lead = lead;
    let ids: Vec<u64> = frames.iter().map(|f| f.id).collect();
    host.shown.drops.retain(|d| ids.contains(&d.player));
    host.run = Some(owned);
    match state {
        Some(mut s) => {
            if *s != host.shown {
                *s = host.shown.clone();
            }
        }
        None => {
            commands.entity(match_e).insert(host.shown.clone());
        }
    }
}

/// A frame into a pod landing at `at`: it steps out after the drop's `fall_s` (`fall_ticks`), beside the pod.
#[allow(clippy::too_many_arguments)]
fn launch(
    host: &mut HostMission,
    level: &Level,
    pod: &vetf_sim::royale::DropSpec,
    id: u64,
    at: Vec3,
    yaw: f32,
    now: u32,
    fall_ticks: u32,
) {
    let probe =
        |p: Vec2| level.world.raycast(Vec3::new(p.x, at.y + 2.0, p.y), Vec3::NEG_Y, 6.0).map(|(d, _)| at.y + 2.0 - d);
    let (out, _) = vetf_sim::royale::landing::step_out(pod, at, &probe);
    host.falling.insert(id, (now + fall_ticks, SpawnPoint { pos: out, yaw, team: Some(Team::A) }));
    host.waiting.remove(&id);
    host.shown.drops.retain(|d| d.player != id);
    host.shown.drops.push(PodDrop { player: id, at: at.to_array(), yaw, start_tick: now });
}

/// The ground under `p` (from a little above it), else `p`.
pub fn ground(level: &Level, p: Vec3) -> Vec3 {
    match level.world.raycast(p + Vec3::Y * 3.0, Vec3::NEG_Y, 12.0) {
        Some((d, _)) => p + Vec3::Y * (3.0 - d),
        None => p,
    }
}

/// A respawn pod's landing: `near_m` from a living squad member (picked by `seed`), on open ground they can see.
pub fn near_landing(level: &Level, living: &[(u64, Vec3)], near_m: f32, seed: u64) -> Option<Vec3> {
    if living.is_empty() {
        return None;
    }
    let (_, feet) = living[(seed % living.len() as u64) as usize];
    let eye = feet + Vec3::Y * 1.4;
    (0..8).find_map(|k| {
        let a = (k as f32 + (seed % 7) as f32 * 0.37) / 8.0 * std::f32::consts::TAU;
        let p = feet + Vec3::new(a.cos(), 0.0, a.sin()) * near_m;
        let (d, n) = level.world.raycast(p + Vec3::Y * 3.0, Vec3::NEG_Y, 8.0)?;
        let g = p + Vec3::Y * (3.0 - d);
        // Open sky over it (the pod comes down), level enough, and in sight of the squad member.
        let open = level.world.raycast(g + Vec3::Y * 0.3, Vec3::Y, 30.0).is_none();
        (n.y > 0.8 && open && level.world.line_of_sight(eye, g + Vec3::Y * 1.4)).then_some(g)
    })
}

/// The sim's yaw (0 looks north, -z; growing turning left) for a design-frame bearing (0 east, 90 north).
pub fn design_yaw(deg: f32) -> f32 {
    (deg - 90.0).to_radians()
}

/// The mission's LOANER kit as a loadout choice: its gun, parts, sidearm and shield tank, the default frame.
pub fn loaner_choice(data: &GameData, kit: &LoanerKit) -> LoadoutChoice {
    let mut c = crate::server::default_choice(data);
    c.weapon = kit.weapon.clone();
    c.attachments = kit.attachments.clone();
    c.sidearm = kit.sidearm.as_deref().map(GunChoice::new);
    c.tank = vetf_sim::gear::TankChoice::new(kit.tank);
    c
}

/// An enemy role's loadout choice: its gun (and sidearm), the baseline frame.
pub fn enemy_choice(data: &GameData, role: &RoleSpec) -> LoadoutChoice {
    let mut c = crate::server::default_choice(data);
    c.frame = data.frames.offered_or_default(vetf_sim::frame::STANDARD).into();
    if c.weapon != role.weapon {
        c.weapon = role.weapon.clone();
        c.attachments.clear();
    }
    if let Some(s) = &role.sidearm {
        c.sidearm = Some(GunChoice::new(s));
    }
    c
}

/// The machine an order's role is, if it is one.
fn machine_of(cd: &CampaignData, order: &EnemyOrder) -> Option<Kind> {
    cd.campaign.roles.get(&order.role)?.machine
}

/// A Caretakers' machine from the mission, with its role's share of its kind's health. One that attacks comes looking
/// for `prey` at once; a guard goes about its patrol until it notices someone.
fn spawn_machine(
    commands: &mut Commands,
    spawner: &mut Spawner,
    file: &MachinesFile,
    cd: &CampaignData,
    order: &EnemyOrder,
    now: u32,
    prey: Option<(u64, Vec3)>,
) {
    let Some((role, kind)) = cd.campaign.roles.get(&order.role).and_then(|r| Some((r, r.machine?))) else { return };
    let yaw = (now % 628) as f32 / 100.0;
    let e = crate::machines::spawn::spawn_one(commands, spawner, file, kind, role.health_mult, order.at, yaw);
    commands.entity(e).insert(CampaignEnemy {
        role: order.role.clone(),
        wave: order.wave.clone(),
        tag: order.tag.clone(),
        behaviour: order.behaviour.clone(),
        home: order.at,
        lead: role.lead,
    });
    if let (Behaviour::Attack(_), Some((id, at))) = (&order.behaviour, prey) {
        commands.entity(e).entry::<HostMachine>().and_modify(move |mut h| h.m.hear_call(Some(id), at));
    }
}

fn crew_of<'a>(cd: &'a CampaignData, order: &EnemyOrder) -> Option<(&'a RoleSpec, &'a CrewRole)> {
    let role = cd.campaign.roles.get(&order.role)?;
    role.crew.as_ref().map(|c| (role, c))
}

/// A boss or a docker from the mission, on the campaign's enemy side, with what its role changes: its skill, and what
/// its wreck holds.
fn spawn_crew(
    crews: &mut Spawns,
    data: &GameData,
    cd: &CampaignData,
    mode: MatchMode,
    order: &EnemyOrder,
    face: Option<Vec3>,
) {
    let Some((role, crew)) = crew_of(cd, order) else { return };
    let yaw = face.map_or(0.0, |f| {
        let d = f - order.at;
        (-d.x).atan2(-d.z)
    });
    let e = match crew {
        CrewRole::Boss { crew, from_above_m, unbeatable } => {
            let how =
                Entrance { at: order.at, yaw, from_above_m: *from_above_m, second: None, unbeatable: *unbeatable };
            crate::boss::spawn::boss(crews, mode, crew, how, Team::B)
        }
        CrewRole::Docker { crew, n } => {
            crate::boss::spawn::docker(crews, mode, crew, *n as usize, order.at, yaw, Team::B)
        }
    };
    let Some(e) = e else {
        warn!("enemy role {}: bosses.ron has nobody like that", order.role);
        return;
    };
    let mut uids = UidGen::default();
    let carries = role.carries.iter().flat_map(|g| data.inventory.grant_items(g, data, &mut uids)).collect();
    // On the crew's own commands: the ones that put him together run first.
    let mut e = crews.commands.entity(e);
    e.insert((
        CampaignEnemy {
            role: order.role.clone(),
            wave: order.wave.clone(),
            tag: order.tag.clone(),
            behaviour: order.behaviour.clone(),
            home: order.at,
            lead: role.lead,
        },
        Carries(carries),
    ));
    if let Some(skill) = role.skill {
        e.entry::<BossCrew>().and_modify(move |mut c| c.skill = skill);
    }
    // He has no guards to lose here: he hunts from the start.
    e.entry::<Boss>().and_modify(|mut b| b.hunting = true);
}

/// An enemy from the mission: a seat bot on team B with its role's gun and health, facing `face` (the squad).
#[allow(clippy::too_many_arguments)]
fn spawn_enemy(
    commands: &mut Commands,
    data: &GameData,
    tuning: &Tuning,
    cd: &CampaignData,
    mode: MatchMode,
    order: &EnemyOrder,
    n: u32,
    added: u64,
    face: Option<Vec3>,
) {
    let Some(role) = cd.campaign.roles.get(&order.role) else {
        warn!("no enemy role {}", order.role);
        return;
    };
    let choice = enemy_choice(data, role);
    let loadout = match loadout_from_choice(data, &choice, mode) {
        Ok(l) => l,
        Err(e) => {
            warn!("enemy role {} has a loadout the campaign refuses ({e:?})", order.role);
            return;
        }
    };
    let id = bot_id(n);
    let yaw = face.map_or(0.0, |f| {
        let d = f - order.at;
        (-d.x).atan2(-d.z)
    });
    let spawn = SpawnPoint { pos: order.at, yaw, team: Some(Team::B) };
    let mut vitals = fresh_vitals(data, &loadout, mode);
    let mult = role.health_mult.max(0.1);
    vitals.health.max = vitals.health.max.map(|_, h| h * mult);
    (vitals.health.hp, vitals.health.full) = (vitals.health.max, vitals.health.max);
    vitals.protected_s = 0.0;
    let e = commands.spawn_empty().id();
    let mut sp = ServerPlayer::new(e, PeerId::Entity(id));
    sp.choice = Some(choice);
    let info = PlayerInfo { name: role.name.clone(), team: Some(Team::B), bot: true };
    commands.entity(e).insert((
        new_player(data, mode, id, info, spawn, sp),
        Bot { n, added, brain: BotBrain::new(yaw, 0.0, id).with_persona(tuning.0.deal_persona(id)), fresh: true },
        BotControl::default(),
        CampaignEnemy {
            role: order.role.clone(),
            wave: order.wave.clone(),
            tag: order.tag.clone(),
            behaviour: order.behaviour.clone(),
            home: order.at,
            lead: role.lead,
        },
        BotGoal::default(),
        Replicate::to_clients(NetworkTarget::All),
        InterpolationTarget::to_clients(NetworkTarget::All),
        DisableReplicateHierarchy,
    ));
    // Its role's health (the lead's is more).
    commands.entity(e).insert(vitals);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loaner_kit_and_the_enemy_guns_fit_the_campaign() {
        let data = GameData::embedded();
        let cd = super::super::data();
        let m = cd.mission("c1_night_shift").unwrap();
        let kit = loaner_choice(&data, cd.kit(m).unwrap());
        let l = loadout_from_choice(&data, &kit, MatchMode::Campaign).expect("the LOANER kit is a campaign loadout");
        assert!(l.sidearm.is_some(), "the kit's sidearm (a carrier holds it)");
        for (id, role) in &cd.campaign.roles {
            if role.machine.is_some() || role.crew.is_some() {
                continue;
            }
            let c = enemy_choice(&data, role);
            let l = loadout_from_choice(&data, &c, MatchMode::Campaign);
            assert!(l.is_ok(), "role {id}: {l:?}");
        }
    }

    #[test]
    fn a_design_bearing_turns_into_the_sims_yaw() {
        let dir = |deg: f32| view_dir(design_yaw(deg), 0.0);
        assert!(dir(90.0).distance(Vec3::NEG_Z) < 1e-4, "north");
        assert!(dir(0.0).distance(Vec3::X) < 1e-4, "east");
        assert!(dir(180.0).distance(Vec3::NEG_X) < 1e-4, "west");
    }

    #[test]
    fn the_mission_systems_run_without_clashes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<InteractPressed>()
            .init_resource::<HostMission>()
            .init_resource::<DevAsk>()
            .init_resource::<QuestAsk>()
            .init_resource::<Spawner>()
            .init_resource::<HostLoot>()
            .add_message::<SpawnLoot>()
            .insert_resource(MachinesData(std::sync::Arc::new(MachinesFile::embedded())))
            .insert_resource(Tuning(vetf_sim::bot::BotTuning::embedded()))
            .insert_resource(Data(std::sync::Arc::new(GameData::embedded())))
            .insert_resource(Cli::default())
            .insert_resource(LocalTimeline::default())
            .insert_resource(crate::boss::Bosses(std::sync::Arc::new(vetf_sim::boss::BossesFile::embedded())))
            .init_resource::<crate::boss::spawn::CrewNumbers>()
            .add_systems(Update, (pick_mission, run_mission));
        app.update();
        app.update();
    }
}
