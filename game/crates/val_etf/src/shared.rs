//! Pieces used by both the host and clients: input marking, the predicted simulation, local shot events.

use crate::config::{CurrentLevel, Data};
use bevy::prelude::*;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use vetf_net::{PlayerId, PlayerInput, PlayerItems, PlayerLoadout, PlayerMove, PlayerWeapon, Vitals};
use vetf_sim::player::{self, PlayerEvents};
use vetf_sim::weapon::Shot;

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<LocalShot>()
            .add_message::<LocalPlayerEvents>()
            .add_observer(mark_controlled)
            .add_systems(Update, sync_variant_data)
            .add_systems(FixedUpdate, simulate_predicted.in_set(SimSystems::Simulate))
            .add_systems(FixedUpdate, pose_scripted_movers.before(SimSystems::Simulate))
            .configure_sets(FixedUpdate, (SimSystems::Simulate, SimSystems::Resolve).chain());
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimSystems {
    /// Advance players by one tick.
    Simulate,
    /// Host: validate shot claims and apply damage.
    Resolve,
}

/// A shot fired by the local player (outside rollback): drives hit detection, tracer and recoil.
#[derive(Message, Debug, Clone, Copy)]
pub struct LocalShot {
    pub shot: Shot,
    pub player: u64,
    pub origin: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

/// What one tick did to the local player (outside rollback), and the trigger after it: the sounds of your
/// own shots, dry fire, reloads, jumps and items (`sound.rs`).
#[derive(Message, Debug, Clone, Copy)]
pub struct LocalPlayerEvents {
    pub player: u64,
    pub events: PlayerEvents,
    pub trigger: crate::sound::TriggerTick,
}

/// The match's VARIANT (SKYSHOT: low gravity, no jetpack, no fall damage) changes how everyone moves: keep this
/// session's copy of the data on it, on the host and on every client alike, so prediction moves like the host.
/// Outside a deathmatch (and with no match) it is Standard.
pub fn sync_variant_data(matches: Query<&vetf_net::MatchState>, mut data: ResMut<Data>) {
    let want = matches
        .iter()
        .next()
        .filter(|m| m.mode.is_deathmatch())
        .map_or(vetf_sim::data::Variant::Standard, |m| m.settings.variant);
    if data.0.variant != want {
        info!("variant {}: movement data follows", want.label());
        data.0 = std::sync::Arc::new(data.0.with_variant(want));
    }
}

/// Poses the map's scripted movers (Harbour Yard's crane) for this tick before anyone moves, on the host and on
/// every client, replays included: they are a pure function of the tick and the replicated raid clock
/// ([`vetf_net::MatchClock`]: the raid's start tick and seed), so everyone collides with the same thing. It also stamps
/// the raid moment the map's environment (water, steam) is evaluated at. No match yet: a raid from tick 0. A campaign
/// mission drives the movers it calls (`vetf_net::CampaignState`'s runs) and adds its props' collision (the console,
/// the beam pad: `vetf_sim::campaign::props`).
fn pose_scripted_movers(
    level: Option<Res<CurrentLevel>>,
    timeline: Option<Res<LocalTimeline>>,
    time: Res<Time<Fixed>>,
    clocks: Query<&vetf_net::MatchClock>,
    campaigns: Query<&vetf_net::CampaignState>,
    mut props: Local<(String, Vec<vetf_sim::movement::collision::Brush>)>,
) {
    let (Some(level), Some(timeline)) = (level, timeline) else { return };
    let hz = (1.0 / time.timestep().as_secs_f32().max(1e-4)).round();
    let clock = clocks.iter().next().map(|c| c.0).unwrap_or_default();
    let raid = clock.at(timeline.tick().0, hz);
    match campaigns.iter().next().filter(|c| !c.run.mission.is_empty()) {
        Some(c) => {
            if props.0 != c.run.mission {
                let brushes = crate::campaign::data()
                    .mission(&c.run.mission)
                    .filter(|m| m.map == level.name.to_ascii_lowercase())
                    .map(vetf_sim::campaign::props::brushes)
                    .unwrap_or_default();
                *props = (c.run.mission.clone(), brushes);
            }
            level.pose_raid_runs(raid, &c.run.movers, &props.1);
        }
        None => level.pose_raid(raid),
    }
}

/// The local player's entity gets the input marker, so lightyear sends its inputs.
/// In host mode this is the host's authoritative player entity itself.
fn mark_controlled(trigger: On<Add, Controlled>, players: Query<(), With<PlayerId>>, mut commands: Commands) {
    if players.contains(trigger.entity) {
        commands.entity(trigger.entity).insert(InputMarker::<PlayerInput>::default());
    }
}

/// Remote client: predict our own player. (The host simulates authoritative players in `server.rs`;
/// `Without<Replicate>` keeps this from running a second time on the host's own entity.)
#[allow(clippy::type_complexity)]
fn simulate_predicted(
    editor: Option<Res<crate::build_editor::EditorActive>>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    rollback: Option<Res<Rollback>>,
    mut players: Query<
        (
            &PlayerId,
            Option<&ActionState<PlayerInput>>,
            &mut PlayerMove,
            &mut PlayerWeapon,
            &mut PlayerItems,
            &PlayerLoadout,
            Option<&Vitals>,
        ),
        (With<Predicted>, Without<Replicate>),
    >,
    mut shots: MessageWriter<LocalShot>,
    mut events: MessageWriter<LocalPlayerEvents>,
) {
    if editor.is_some_and(|e| e.0) {
        return;
    }
    let Some(level) = level else { return };
    for (id, input, mut mv, mut weapon, mut items, loadout, vitals) in &mut players {
        if vitals.is_some_and(|v| v.health.dead) {
            continue;
        }
        let frame = input.map(|a| a.0.frame()).unwrap_or_default();
        let mut wounds = vitals.map(|v| v.wounds).unwrap_or_default();
        let ev = player::step(&data, &level, &loadout.0, &mut mv.0, &mut weapon.0, &mut items.0, &mut wounds, &frame);
        if let (Some(shot), None) = (ev.weapon.shot, &rollback) {
            shots.write(LocalShot { shot, player: id.0, origin: mv.0.eye_pos(), yaw: frame.yaw, pitch: frame.pitch });
        }
        if rollback.is_none() {
            let trigger = crate::sound::TriggerTick::of(&weapon.0);
            events.write(LocalPlayerEvents { player: id.0, events: ev, trigger });
        }
    }
}
