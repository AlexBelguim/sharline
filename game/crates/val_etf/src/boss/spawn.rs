//! Putting a crew in a match (host only). A raid from the menu on a crew's map rolls for it by itself
//! ([`raid_crew`]: `bosses.ron` `chance`, then a spot); a quest spawns who it needs with [`boss`] and [`docker`].
//!
//! For a playtest, `VETF_BOSS=<spot id>` (or `VETF_BOSS=1`) brings the crew in every raid, at once.

use super::Bosses;
use super::host::{Boss, BossCrew};
use crate::bots::{Bot, BotControl, BotGoal, Tuning, bot_id};
use crate::config::{CurrentLevel, Data};
use crate::server::{ServerPlayer, default_choice, fresh_vitals, is_hosting, loadout_within, new_player};
use crate::shared::SimSystems;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::boss::BossShow;
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::boss::{CrewSpec, MemberSpec, P3, SpotSpec};
use vetf_sim::bot::BotBrain;
use vetf_sim::level::{SpawnPoint, Team};
use vetf_sim::maps::design;
use vetf_sim::movement::collision::CollisionWorld;

/// Crews' bot numbers start here, past any lobby's (a number is only ever used for the player id).
const FIRST_NUMBER: u32 = 9000;
/// Nobody sees them come in: they wait until every player is this far away (m).
const UNSEEN_M: f32 = 25.0;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CrewNumbers>().init_resource::<RaidCrew>().add_systems(
        FixedUpdate,
        raid_crew.in_set(SimSystems::Resolve).before(super::host::run_bosses).run_if(is_hosting),
    );
}

/// The numbers given out so far.
#[derive(Resource, Default)]
pub struct CrewNumbers(u32);

/// What spawning one of a crew takes.
#[derive(SystemParam)]
pub struct Spawns<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub bosses: Res<'w, Bosses>,
    data: Res<'w, Data>,
    tuning: Res<'w, Tuning>,
    numbers: ResMut<'w, CrewNumbers>,
}

/// How a boss comes in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entrance {
    /// His place (feet, the game's axes) and the way he faces (radians).
    pub at: Vec3,
    pub yaw: f32,
    /// He comes down on his wire from this far above it (0: he stands there).
    pub from_above_m: f32,
    /// Where he goes with half his health gone (None: he stays).
    pub second: Option<Vec3>,
    /// A quest's boss who cannot be beaten: no part of him drops below `bosses.ron` `tutorial_floor`.
    pub unbeatable: bool,
}

/// THE STEVEDORE (crew `id` of `bosses.ron`) on `team`. Raids use `Team::C`, hostile to everyone; the campaign's enemies
/// are `Team::B`. None: no such crew.
pub fn boss(s: &mut Spawns, mode: MatchMode, id: &str, how: Entrance, team: Team) -> Option<Entity> {
    let bosses = s.bosses.clone();
    let (index, spec) = bosses.crews.iter().enumerate().find(|(_, (k, _))| *k == id).map(|(i, (_, c))| (i, c))?;
    let at = how.at + Vec3::Y * how.from_above_m.max(0.0);
    let e = member(s, mode, &spec.boss, at, how.yaw, team)?;
    let mut boss = Boss::new(id, how.at, how.second);
    boss.descending = how.from_above_m > 0.0;
    boss.swing_wait = spec.swing.map_or(0.0, |w| w.first_s);
    let floor = if how.unbeatable { spec.tutorial_floor } else { 0.0 };
    s.commands.entity(e).insert((boss, BossShow { crew: index as u8, ..default() }));
    s.commands.entity(e).entry::<Vitals>().and_modify(move |mut v| v.health.floor = floor);
    info!("{} is here, at {:?}", spec.boss.name, how.at);
    Some(e)
}

/// Docker number `i` (0 to 2) of crew `id`, with or without a boss.
pub fn docker(s: &mut Spawns, mode: MatchMode, id: &str, i: usize, at: Vec3, yaw: f32, team: Team) -> Option<Entity> {
    let bosses = s.bosses.clone();
    let spec = bosses.crews.get(id)?.dockers.get(i)?;
    member(s, mode, spec, at, yaw, team)
}

/// The shield a crew member of `tier` wears.
fn shield(data: &GameData, tier: u8) -> vetf_sim::combat::HaloSpec {
    let rest = tier.saturating_sub(2);
    let tiers = vetf_sim::ZoneTable { head: rest, torso: tier, arms: rest, legs: rest };
    let choice = vetf_sim::gear::HaloChoice::of_tiers(tiers, &data.armor);
    vetf_sim::combat::HaloSpec::from_armor(&data.armor.resolve_halo(&choice))
}

/// What a crew member carries: its gun and shield, in its own (hidden) frame.
pub(super) fn loadout_of(data: &GameData, m: &MemberSpec, mode: MatchMode) -> Result<(LoadoutChoice, vetf_sim::player::Loadout), String> {
    let mut c = default_choice(data);
    c.frame = data.frames.offered_or_default(vetf_sim::frame::STANDARD).into();
    if c.weapon != m.weapon {
        c.weapon = m.weapon.clone();
        c.attachments.clear();
    }
    c.primary2 = None;
    c.sidearm = None;
    let mut l = loadout_within(data, &c, mode, None).map_err(|e| format!("{}: {e:?}", m.name))?;
    l.frame = m.frame.clone();
    l.halo = shield(data, m.shield);
    Ok((c, l))
}

fn member(s: &mut Spawns, mode: MatchMode, m: &MemberSpec, at: Vec3, yaw: f32, team: Team) -> Option<Entity> {
    let data = s.data.0.clone();
    let (choice, loadout) = match loadout_of(&data, m, mode) {
        Ok(l) => l,
        Err(e) => {
            error!("bosses.ron: no loadout for {e}");
            return None;
        }
    };
    s.numbers.0 += 1;
    let n = FIRST_NUMBER + s.numbers.0;
    let id = bot_id(n);
    let mut vitals = fresh_vitals(&data, &loadout, mode);
    vitals.health.max = vitals.health.max.map(|_, h| h * m.health_mult);
    vitals.health.hp = vitals.health.max;
    vitals.protected_s = 0.0;
    let e = s.commands.spawn_empty().id();
    let mut sp = ServerPlayer::new(e, PeerId::Entity(id));
    sp.choice = Some(choice);
    let info = PlayerInfo { name: m.name.clone(), team: Some(team), bot: true };
    let spawn = SpawnPoint { pos: at, yaw, team: Some(team) };
    s.commands.entity(e).insert((
        new_player(&data, mode, id, info, spawn, sp),
        Bot {
            n,
            added: 0,
            brain: BotBrain::new(yaw, 0.0, id).with_persona(s.tuning.0.deal_persona(id)),
            fresh: true,
        },
        BotControl::default(),
        BotGoal::default(),
        BossCrew { skill: m.skill, home: at, goal: None, leash_m: None, dead_s: 0.0 },
        Replicate::to_clients(NetworkTarget::All),
        InterpolationTarget::to_clients(NetworkTarget::All),
        DisableReplicateHierarchy,
    ));
    s.commands.entity(e).insert((vitals, PlayerLoadout(loadout)));
    Some(e)
}

/// The ground under `p` (design frame, a little above it), for a player to stand on.
pub(super) fn ground(world: &CollisionWorld, p: P3) -> Vec3 {
    let at = design(p.0, p.1, p.2);
    let half = Vec3::new(0.32, 0.9, 0.32);
    let from = at + Vec3::Y * (half.y + 0.8);
    let t = world.trace_box(from, from - Vec3::Y * 3.0, half);
    if t.start_solid || !t.hit() { at } else { t.end - Vec3::Y * half.y + Vec3::Y * 0.01 }
}

/// The raid's crew.
#[derive(Resource, Default)]
pub(super) struct RaidCrew {
    /// The raid it was rolled for (the raid clock's start tick), and the spot, until they are in.
    key: Option<u32>,
    due: Option<(String, usize)>,
    members: Vec<Entity>,
}

/// Rolls for the crew when a raid starts and brings it in; it goes with the raid.
#[allow(clippy::too_many_arguments)]
fn raid_crew(
    level: Option<Res<CurrentLevel>>,
    timeline: Res<LocalTimeline>,
    time: Res<Time<Fixed>>,
    matches: Query<(&MatchState, Option<&MatchClock>)>,
    players: Query<(&PlayerMove, &Vitals), (With<ServerPlayer>, Without<Bot>)>,
    alive: Query<(), With<BossCrew>>,
    mut raid: ResMut<RaidCrew>,
    mut s: Spawns,
) {
    let live = matches
        .iter()
        .next()
        .filter(|(m, _)| m.settings.raid && m.phase == MatchPhase::Live && !m.mode.is_royale() && !m.mode.is_campaign());
    let (Some((m, clock)), Some(level)) = (live, level) else {
        if raid.key.is_some() {
            for e in raid.members.drain(..) {
                if alive.contains(e) {
                    s.commands.entity(e).despawn();
                }
            }
            *raid = RaidCrew::default();
        }
        return;
    };
    let clock = clock.map(|c| c.0).unwrap_or_default();
    if raid.key != Some(clock.start_tick) {
        for e in raid.members.drain(..) {
            if alive.contains(e) {
                s.commands.entity(e).despawn();
            }
        }
        raid.key = Some(clock.start_tick);
        let forced = std::env::var("VETF_BOSS").ok();
        raid.due = s.bosses.on_map(&level.name.to_ascii_lowercase()).and_then(|(id, c)| {
            let spot = match forced.as_deref() {
                Some(want) => Some(c.spots.iter().position(|p| p.id == want).unwrap_or(0)),
                None => c.roll(clock.seed),
            }?;
            info!("{} is in this raid, at {}", c.boss.name, c.spots[spot].id);
            Some((id.to_string(), spot))
        });
    }
    let Some((id, spot)) = raid.due.clone() else { return };
    let bosses = s.bosses.clone();
    let (spec, spot): (&CrewSpec, &SpotSpec) = (&bosses.crews[&id], &bosses.crews[&id].spots[spot]);
    let secs = clock.raid_tick(timeline.tick().0) as f32 * time.timestep().as_secs_f32();
    if std::env::var("VETF_BOSS").is_err() && secs < spot.not_before_s {
        return;
    }
    // (the first seconds everyone is still being placed)
    let boss_at = ground(&level.world, spot.boss);
    let near = |at: Vec3| players.iter().any(|(mv, v)| !v.health.dead && mv.0.pos.distance(at) < UNSEEN_M);
    if secs < 1.0 || near(boss_at) {
        return;
    }
    raid.due = None;
    let mode = m.mode;
    let facing = |at: Vec3, to: Vec3| {
        let d = to - at;
        (-d.x).atan2(-d.z)
    };
    let places: Vec<Vec3> = spot.dockers.iter().map(|p| ground(&level.world, *p)).collect();
    let out = places.first().copied().unwrap_or(boss_at + Vec3::X);
    let how = Entrance {
        at: boss_at,
        yaw: facing(boss_at, out),
        from_above_m: spot.from_above_m,
        second: Some(ground(&level.world, spot.second)),
        unbeatable: false,
    };
    let Some(b) = boss(&mut s, mode, &id, how, Team::C) else { return };
    raid.members.push(b);
    let mut guards = Vec::new();
    for (i, at) in places.iter().take(spec.dockers.len()).enumerate() {
        // They look away from him.
        if let Some(e) = docker(&mut s, mode, &id, i, *at, facing(boss_at, *at), Team::C) {
            guards.push(e);
            s.commands.entity(e).entry::<BossCrew>().and_modify({
                let (goal, leash) = ((*at, spec.hold_m), spec.leash_m);
                move |mut c| {
                    c.goal = Some(goal);
                    c.leash_m = Some(leash);
                }
            });
        }
    }
    raid.members.extend(guards.iter().copied());
    s.commands.entity(b).entry::<Boss>().and_modify(move |mut x| x.dockers = guards);
}
