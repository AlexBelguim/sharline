//! The SCAN skill in the game (DIRECTION_LOG 42; the maths and the numbers are `vetf_sim::scan` and `frames.ron`
//! `scan`). No halo shows over players: this is how a player reads an enemy's shield.
//!
//! - **The client** says whether its scan may run ([`ScanArm`]: with SCAN: AUTO while it plays, with SCAN: HOLD KEY
//!   while the Scan key is held; never under a screen, paused or dead) and keeps what the host tells it for the HUD
//!   ([`ScanHud`]: the dwell and the cooldown, the readout of a completed scan, SCANNED warnings). The HUD is
//!   `scan_hud.rs`, outside `hud.rs`.
//! - **The host** runs every armed player's scan each tick ([`run_scans`]): the enemy within the cone round their aim
//!   with a real line of sight (the level's walls and doors, smoke), the dwell, its decay, the cooldown. When a scan
//!   completes it sends the target's shield readout ([`ScanResult`]) to the scanner alone, and the SCANNED warning
//!   ([`ScanWarn`]) to the target when the scanner's frame warns (`frames.ron` `scan_warns`). The scanner's HUD hears
//!   its progress in steps ([`ScanProgress`]). Nobody else hears any of it.
//! - **Shields stay private**: no player's halo is on the wire (`vetf_net` `PublicLoadout`, `PublicVitals`), so a
//!   client learns another's shield only by scanning them. The host sends each joined player their own
//!   ([`send_own_shields`]: [`OwnShield`], when it changes), and their client puts it back into its own loadout and
//!   vitals before anything reads them ([`restore_own_shield`]). The host's own client reads the host's world.

use crate::AppState;
use crate::client::{BindDevices, LocalControl};
use crate::config::{CurrentLevel, Data};
use crate::screens::Screens;
use crate::server::{ServerPlayer, hostile, is_hosting};
use crate::settings::{Action, ScanMode, Settings};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::*;
use vetf_net::{
    MatchPhase, MatchState, OwnShield, PlayerId, PlayerInfo, PlayerLoadout, PlayerLook, PlayerMove, ReliableChannel,
    ScanArm, ScanProgress, ScanResult, ScanWarn, Vitals,
};
use vetf_sim::GameData;
use vetf_sim::level::Team;
use vetf_sim::scan::{Candidate, ScanReadout, ScanState, pick_target, readout};

pub struct ScanPlugin;

impl Plugin for ScanPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScanHud>()
            .init_resource::<OwnShieldNow>()
            .add_systems(Update, (give_scans, receive_scan_arms).chain().run_if(is_hosting))
            .add_systems(FixedUpdate, (run_scans, send_own_shields).in_set(SimSystems::Resolve).run_if(is_hosting))
            // Before anything reads our own loadout and vitals: right after the replication puts them in (without the
            // halo), before the rollback re-simulates with them.
            .add_systems(
                PreUpdate,
                restore_own_shield
                    .after(ReplicationSystems::Receive)
                    .before(PredictionSystems::Rollback)
                    .run_if(not(is_hosting)),
            )
            .add_systems(Update, (arm_scan, receive_scan).chain().run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(AppState::InGame), reset_scan_hud)
            .add_systems(OnExit(AppState::InGame), reset_scan_hud);
    }
}

// ---------------------------------------------------------------------------------------------- host

/// Host only (never replicated): a player's scan, whether their client armed it, and the progress their HUD last
/// heard.
#[derive(Component, Debug, Default)]
pub struct ScanTrack {
    pub state: ScanState,
    pub armed: bool,
    sent: Option<vetf_sim::scan::ScanProgress>,
}

/// Host: every player gets a scan when they appear (bots too: theirs is never armed), and a record of the shield
/// their client last heard.
fn give_scans(mut commands: Commands, new: Query<Entity, (With<ServerPlayer>, Without<ScanTrack>)>) {
    for e in &new {
        commands.entity(e).insert((ScanTrack::default(), ShieldSent::default()));
    }
}

/// Host: a client's [`ScanArm`] switches its player's scan on or off (the latest says).
fn receive_scan_arms(
    mut links: Query<(Entity, &mut MessageReceiver<ScanArm>), With<ClientOf>>,
    mut players: Query<(&ServerPlayer, &mut ScanTrack)>,
) {
    for (link, mut rx) in &mut links {
        let Some(last) = rx.receive().last() else { continue };
        for (sp, mut track) in &mut players {
            if sp.link == link {
                track.armed = last.armed;
            }
        }
    }
}

/// What the host's scan needs of each player this tick.
#[derive(Debug, Clone, Copy)]
pub struct Scanned {
    pub id: u64,
    pub team: Option<Team>,
    pub alive: bool,
    pub link: Entity,
    /// Their body for the cone and the line of sight.
    pub body: Candidate,
    /// Their shield as a scan reads it.
    pub readout: ScanReadout,
}

/// A player's body points for the scan: `frames.ron` `scan.body_points` of their height in their stance, up from the
/// feet, with the capsule's radius.
pub fn body_candidate(data: &GameData, id: u64, mv: &PlayerMove) -> Candidate {
    let h = vetf_sim::movement::body_height(&data.movement, mv.0.stance);
    let feet = mv.0.pos;
    Candidate {
        id,
        points: data.frames.scan.body_points.map(|k| feet + Vec3::Y * h * k),
        radius: data.movement.capsule.radius,
    }
}

/// One scanner's tick: the enemy in their cone and in sight (`sight`), the dwell, and on a completed scan the
/// target's readout. `active`: armed and alive, in a live match.
pub fn scan_tick(
    data: &GameData,
    state: &mut ScanState,
    me: (u64, Option<Team>, Vec3, Vec3),
    active: bool,
    players: &[Scanned],
    sight: impl Fn(Vec3, Vec3) -> bool,
) -> Option<Scanned> {
    let (id, team, eye, dir) = me;
    let spec = &data.frames.scan;
    let enemies: Vec<Candidate> =
        players.iter().filter(|p| p.id != id && p.alive && hostile(team, p.team)).map(|p| p.body).collect();
    let seen = if active && state.ready() { pick_target(eye, dir, spec.cone_deg, &enemies, sight) } else { None };
    let done = state.step(spec, active, seen, data.tick_dt())?;
    players.iter().find(|p| p.id == done).copied()
}

/// Host, each tick: every player's scan ([`scan_tick`]): in a live match (the range is always live) and armed by
/// their client, alive. A completed scan sends the readout to the scanner alone and, when the scanner's frame warns,
/// SCANNED to the target; the scanner hears their progress when it moves on a step.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn run_scans(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    throws: Option<Res<crate::throwables::HostThrows>>,
    matches: Query<&MatchState>,
    mut players: Query<(
        Entity,
        &PlayerId,
        &PlayerInfo,
        &PlayerMove,
        &PlayerLook,
        &PlayerLoadout,
        &Vitals,
        &ServerPlayer,
        &mut ScanTrack,
    )>,
    mut progress: Query<&mut MessageSender<ScanProgress>>,
    mut results: Query<&mut MessageSender<ScanResult>>,
    mut warns: Query<&mut MessageSender<ScanWarn>>,
) {
    let Some(level) = level else { return };
    // The skill is switched off (`frames.ron` `scan.enabled`): nothing scans, nobody hears anything.
    if !data.frames.scan.enabled {
        return;
    }
    let live = matches.iter().next().is_none_or(|m| m.phase == MatchPhase::Live);
    let dt = data.tick_dt();
    let snapshot: Vec<Scanned> = players
        .iter()
        .map(|(_, id, info, mv, _, lo, v, sp, _)| Scanned {
            id: id.0,
            team: info.team,
            alive: !v.health.dead,
            link: sp.link,
            body: body_candidate(&data, id.0, mv),
            readout: readout(&lo.0.halo_readout(&v.halo)),
        })
        .collect();
    let sight = |a: Vec3, b: Vec3| {
        level.world.line_of_sight(a, b) && !throws.as_ref().is_some_and(|t| t.sight_blocked(&data.throwables, dt, a, b))
    };
    for (_, id, info, mv, look, lo, v, sp, mut track) in &mut players {
        let alive = !v.health.dead;
        if !alive {
            track.state.drop_dwell();
        }
        let active = live && alive && track.armed;
        let eye = mv.0.eye_pos();
        let dir = vetf_sim::input::view_dir(look.yaw, look.pitch);
        let me = (id.0, info.team, eye, dir);
        if let Some(target) = scan_tick(&data, &mut track.state, me, active, &snapshot, sight) {
            info!("{} scanned {:x} ({})", info.name, target.id, target.readout.weight.label());
            if let Ok(mut s) = results.get_mut(sp.link) {
                s.send::<ReliableChannel>(ScanResult { target: target.id, readout: target.readout });
            }
            if data.frames.scan_warns(&lo.0.frame)
                && let Ok(mut s) = warns.get_mut(target.link)
            {
                s.send::<ReliableChannel>(ScanWarn { from: eye });
            }
        }
        let now = track.state.progress(&data.frames.scan);
        if track.sent != Some(now)
            && let Ok(mut s) = progress.get_mut(sp.link)
        {
            s.send::<ReliableChannel>(ScanProgress(now));
            track.sent = Some(now);
        }
    }
}

// ---------------------------------------------------------------------------------------------- shields stay private

/// Host only: the [`OwnShield`] a joined player's client last heard, and the ticks since.
#[derive(Component, Debug, Default)]
pub struct ShieldSent {
    last: Option<OwnShield>,
    ticks: u32,
}

/// Ticks between two updates of a shield that only regenerates (or whose regen wait only runs down); a drop, a new
/// wait or a new halo goes at once.
pub const SHIELD_EVERY_TICKS: u32 = 3;

/// Whether a player's client is due to hear their shield `now`: the first time, at once when it dropped (a hit), its
/// regen wait started over or the halo changed (a respawn, a new loadout), and every [`SHIELD_EVERY_TICKS`] while it
/// only regenerates. Never when nothing changed.
pub fn shield_due(last: Option<&OwnShield>, now: &OwnShield, ticks_since: u32) -> bool {
    let Some(last) = last else { return true };
    if last == now {
        return false;
    }
    let dropped = vetf_sim::Zone::ALL.iter().any(|z| now.state.shield[*z] < last.state.shield[*z]);
    let rewait = now.state.regen_wait_s > last.state.regen_wait_s;
    let halo = (now.halo, now.weight, &now.armor_id) != (last.halo, last.weight, &last.armor_id);
    dropped || rewait || halo || ticks_since >= SHIELD_EVERY_TICKS
}

/// Host, each tick: each joined player's own shield to their client alone, when it is due ([`shield_due`]). The host's
/// own player reads the host's world (and bots have no client).
fn send_own_shields(
    mut players: Query<(&PlayerLoadout, &Vitals, &ServerPlayer, &mut ShieldSent)>,
    mut senders: Query<&mut MessageSender<OwnShield>>,
) {
    for (lo, v, sp, mut sent) in &mut players {
        if sp.peer.is_local() {
            continue;
        }
        sent.ticks = sent.ticks.saturating_add(1);
        let now = OwnShield::of(&lo.0, v);
        if !shield_due(sent.last.as_ref(), &now, sent.ticks) {
            continue;
        }
        let Ok(mut s) = senders.get_mut(sp.link) else { continue };
        s.send::<ReliableChannel>(now.clone());
        sent.last = Some(now);
        sent.ticks = 0;
    }
}

/// Our own shield as the host last told us (a joined client; the host reads its world).
#[derive(Resource, Debug, Default)]
pub struct OwnShieldNow(pub Option<OwnShield>);

/// A joined client: our own halo and its state back into our loadout and vitals, which the wire leaves without them.
/// Only what differs is written.
fn restore_own_shield(
    mut rx: Query<&mut MessageReceiver<OwnShield>, With<Client>>,
    mut own: ResMut<OwnShieldNow>,
    mut me: Query<(&mut PlayerLoadout, &mut Vitals), With<Controlled>>,
) {
    for mut r in &mut rx {
        if let Some(s) = r.receive().last() {
            own.0 = Some(s);
        }
    }
    let Some(s) = own.0.as_ref() else { return };
    for (mut lo, mut v) in &mut me {
        let (loadout, vitals) = s.differs(&lo.0, &v);
        if loadout {
            (lo.0.halo, lo.0.weight, lo.0.armor_id) = (s.halo, s.weight, s.armor_id.clone());
        }
        if vitals {
            v.halo = s.state;
        }
    }
}

// ---------------------------------------------------------------------------------------------- client

/// What our HUD knows of the scan, from the host (`scan_hud.rs` draws it).
#[derive(Resource, Debug, Default)]
pub struct ScanHud {
    /// Our scan's progress: the dwell (the ring) and the whole seconds of cooldown left.
    pub progress: vetf_sim::scan::ScanProgress,
    /// Seconds of cooldown left, counting down between the host's whole-second steps.
    pub cooldown_s: f32,
    /// The last scan's readout and the seconds it still shows.
    pub result: Option<(ScanResult, f32)>,
    /// SCANNED warnings on us: where the scan came from, seconds left.
    pub warns: Vec<(Vec3, f32)>,
    /// What we last told the host (`None`: nothing yet this match).
    armed_sent: Option<bool>,
}

impl ScanHud {
    /// The readout showing for player `id`, if any (the death screen's killer card).
    pub fn readout_of(&self, id: u64) -> Option<&ScanReadout> {
        self.result.as_ref().filter(|(r, left)| r.target == id && *left > 0.0).map(|(r, _)| &r.readout)
    }
}

fn reset_scan_hud(mut hud: ResMut<ScanHud>, mut own: ResMut<OwnShieldNow>) {
    *hud = ScanHud::default();
    own.0 = None;
}

/// Run condition: the SCAN skill is switched on (`frames.ron` `scan.enabled`; on when no data is loaded yet).
pub fn scan_on(data: Option<Res<Data>>) -> bool {
    data.is_none_or(|d| d.frames.scan.enabled)
}

/// Whether our scan may run now: alive, playing (no screen over the match, not paused, not in the build editor), and
/// with SCAN: AUTO always, with SCAN: HOLD KEY while the Scan key is held.
pub fn scan_armed(mode: ScanMode, key_held: bool, alive: bool, playing: bool) -> bool {
    alive && playing && (mode == ScanMode::Auto || key_held)
}

/// Tell the host when our scan may run or not ([`scan_armed`]), once each time it changes. Never while the skill is
/// switched off (`frames.ron` `scan.enabled`).
#[allow(clippy::too_many_arguments)]
fn arm_scan(
    data: Res<Data>,
    mut devices: BindDevices,
    settings: Res<Settings>,
    screens: Res<Screens>,
    control: Res<LocalControl>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    me: Query<&Vitals, With<Controlled>>,
    mut senders: Query<&mut MessageSender<ScanArm>, With<Client>>,
    mut hud: ResMut<ScanHud>,
) {
    if !data.frames.scan.enabled {
        return;
    }
    let alive = me.iter().next().is_some_and(|v| !v.health.dead);
    let playing = screens.is_empty() && !control.paused && !editor.is_some_and(|e| e.0);
    let held = settings.keybinds.pressed(Action::Scan, &devices.read());
    let armed = scan_armed(settings.gameplay.scan, held, alive, playing);
    if hud.armed_sent == Some(armed) {
        return;
    }
    let mut sent = false;
    for mut s in &mut senders {
        s.send::<ReliableChannel>(ScanArm { armed });
        sent = true;
    }
    if sent {
        hud.armed_sent = Some(armed);
    }
}

/// The host's scan messages for us: progress, a completed scan's readout, SCANNED warnings; and their clocks. Each
/// receiver its own query (lightyear inserts a `MessageReceiver<M>` only once the first `M` arrives).
fn receive_scan(
    time: Res<Time>,
    data: Res<Data>,
    mut progress: Query<&mut MessageReceiver<ScanProgress>, With<Client>>,
    mut results: Query<&mut MessageReceiver<ScanResult>, With<Client>>,
    mut warns: Query<&mut MessageReceiver<ScanWarn>, With<Client>>,
    mut hud: ResMut<ScanHud>,
) {
    let spec = &data.frames.scan;
    let dt = time.delta_secs();
    hud.cooldown_s = (hud.cooldown_s - dt).max(0.0);
    if let Some((_, left)) = hud.result.as_mut() {
        *left -= dt;
    }
    hud.result = hud.result.take().filter(|(_, left)| *left > 0.0);
    for (_, left) in hud.warns.iter_mut() {
        *left -= dt;
    }
    hud.warns.retain(|(_, left)| *left > 0.0);
    for mut rx in &mut progress {
        for p in rx.receive() {
            hud.progress = p.0;
            hud.cooldown_s = p.0.cooldown_s as f32;
        }
    }
    for mut rx in &mut results {
        for r in rx.receive() {
            hud.result = Some((r, spec.show_s));
        }
    }
    for mut rx in &mut warns {
        for w in rx.receive() {
            hud.warns.push((w.from, spec.warn_s));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::combat::HaloState;
    use vetf_sim::movement::MoveState;
    use vetf_sim::player::Loadout;

    fn player(d: &GameData, id: u64, team: Option<Team>, at: Vec3, tiers: u8) -> Scanned {
        let mut l = Loadout::default_for(d, vetf_sim::data::Mode::Tdm);
        l.halo.tiers = vetf_sim::ZoneTable::splat(tiers);
        let mv = PlayerMove(MoveState::spawn(at, 1.0));
        Scanned {
            id,
            team,
            alive: true,
            link: Entity::PLACEHOLDER,
            body: body_candidate(d, id, &mv),
            readout: readout(&l.halo_readout(&HaloState::full(&l.halo))),
        }
    }

    /// The host's tick: a scanner holding an enemy 60 m out in the cone, in sight, completes a scan in `dwell_s` and
    /// gets that enemy's readout; a teammate in the cone is never scanned; behind a wall nobody is; not armed (or not
    /// in a live match) nothing adds up.
    #[test]
    fn the_host_scans_an_enemy_in_the_cone_and_in_sight() {
        let d = GameData::embedded();
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let at = |z: f32| Vec3::new(0.0, 0.0, z);
        let a = Some(Team::A);
        let enemy = player(&d, 2, Some(Team::B), at(-60.0), 3);
        let mate = player(&d, 3, a, at(-60.0), 2);
        let dir = (enemy.body.points[2] - eye).normalize();
        let me = (1, a, eye, dir);
        let ticks = (d.frames.scan.dwell_s / d.tick_dt()).round() as u32;
        let run = |players: &[Scanned], active: bool, sight: &dyn Fn(Vec3, Vec3) -> bool| {
            let mut st = ScanState::default();
            (0..ticks + 1).find_map(|_| scan_tick(&d, &mut st, me, active, players, sight)).map(|s| s.id)
        };
        let clear = |_: Vec3, _: Vec3| true;
        let wall = |_: Vec3, _: Vec3| false;
        assert_eq!(run(&[mate, enemy], true, &clear), Some(2), "the enemy, not the teammate");
        let done = {
            let mut st = ScanState::default();
            (0..ticks + 1).find_map(|_| scan_tick(&d, &mut st, me, true, &[enemy], clear)).unwrap()
        };
        assert_eq!(done.readout.parts.torso.tier, 3, "the target's own shield");
        assert_eq!(run(&[mate], true, &clear), None, "a teammate is never scanned");
        assert_eq!(run(&[enemy], true, &wall), None, "no line of sight");
        assert_eq!(run(&[enemy], false, &clear), None, "not armed");
        let dead = Scanned { alive: false, ..enemy };
        assert_eq!(run(&[dead], true, &clear), None, "a dead enemy");
    }

    /// A listen server in one app, as when hosting (as `server.rs`'s routing tests build it): lightyear's server and
    /// client plugins, the protocol, the host's own client connected through it, and two joined players' links
    /// (peers 7 and 8; not linked to a socket, so what is queued for them stays in their transports to be counted).
    fn listen_server() -> (App, Entity, [Entity; 2]) {
        use lightyear::prelude::client::ClientPlugins;
        use lightyear::prelude::server::*;
        let tick = std::time::Duration::from_secs_f64(1.0 / GameData::embedded().net.tick_hz as f64);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.add_plugins((ServerPlugins { tick_duration: tick }, ClientPlugins { tick_duration: tick }));
        app.add_plugins(vetf_net::ProtocolPlugin { input_redundancy: 1 });
        app.finish();
        app.cleanup();
        let server = app.world_mut().spawn((Name::new("Server"), Server::default(), Linked, Started)).id();
        let host = app.world_mut().spawn((Client, LinkOf { server })).id();
        app.world_mut().trigger(Connect { entity: host });
        let joined = [7, 8].map(|id| {
            app.world_mut().spawn((LinkOf { server }, ClientOf, Connected, RemoteId(PeerId::Netcode(id)))).id()
        });
        app.update();
        (app, host, joined)
    }

    /// Reliable messages queued in a joined link's transport (and taken out, to count the next ones).
    fn queued(app: &App, link: Entity) -> usize {
        let transport = app.world().get::<Transport>(link).unwrap();
        let reliable = std::any::TypeId::of::<ReliableChannel>();
        transport.recv_channel.try_iter().filter(|(kind, ..)| kind.0 == reliable).count()
    }

    /// The host sends a scan's readout to the scanner alone (here the host's own player: its client hears it, with
    /// the target's shield), the SCANNED warning to the target alone, and nothing to a player standing by; a silent
    /// scan (`warns: false`) warns nobody. Only the scanner hears its progress.
    #[test]
    fn a_scan_reaches_the_scanner_alone() {
        use bevy::ecs::system::RunSystemOnce;
        use std::sync::Arc;
        use vetf_net::{PlayerId, PlayerInfo};
        use vetf_sim::level::Level;
        for warns in [true, false] {
            let (mut app, host, [target_link, bystander_link]) = listen_server();
            let mut d = GameData::embedded();
            // The skill on (the shipped data has it off for now).
            d.frames.scan.enabled = true;
            d.frames.scan.warns = warns;
            app.insert_resource(Data(Arc::new(d.clone())));
            app.insert_resource(CurrentLevel(Arc::new(Level::default())));
            let spawn = |app: &mut App, id: u64, team, link, peer, at: Vec3, tier: u8, armed: bool| {
                let mut l = Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
                l.halo.tiers = vetf_sim::ZoneTable::splat(tier);
                let v = Vitals {
                    health: vetf_sim::combat::Health::new(d.armor.zone_hp),
                    halo: HaloState::full(&l.halo),
                    wounds: Default::default(),
                    respawn_s: 0.0,
                    protected_s: 0.0,
                    awaiting_respawn: false,
                };
                // Everyone faces down -Z (the scanner at the target, 60 m out).
                let look = PlayerLook { yaw: 0.0, pitch: -0.005 };
                let state = ScanState::default();
                let track = ScanTrack { state, armed, sent: Some(state.progress(&d.frames.scan)) };
                let info = PlayerInfo { name: format!("P{id}"), team, bot: false };
                let sp = ServerPlayer::new(link, peer);
                let mv = PlayerMove(MoveState::spawn(at, 1.0));
                app.world_mut().spawn((PlayerId(id), info, mv, look, PlayerLoadout(l), v, sp, track)).id()
            };
            spawn(&mut app, 0, Some(Team::A), host, PeerId::Local(0), Vec3::ZERO, 2, true);
            spawn(&mut app, 7, Some(Team::B), target_link, PeerId::Netcode(7), Vec3::new(0.0, 0.0, -60.0), 3, false);
            spawn(&mut app, 8, Some(Team::A), bystander_link, PeerId::Netcode(8), Vec3::new(8.0, 0.0, 0.0), 1, false);
            let ticks = (d.frames.scan.dwell_s / d.tick_dt()).round() as u32 + 2;
            for _ in 0..ticks {
                app.world_mut().run_system_once(run_scans).unwrap();
            }
            app.update();
            let world = app.world_mut();
            let got: Vec<ScanResult> = world
                .get_mut::<MessageReceiver<ScanResult>>(host)
                .map(|mut r| r.receive().collect())
                .unwrap_or_default();
            assert_eq!(got.len(), 1, "the scanner hears its scan once");
            assert_eq!(got[0].target, 7);
            assert_eq!(got[0].readout.parts.torso.tier, 3, "the target's own shield");
            let warned: Vec<ScanWarn> =
                world.get_mut::<MessageReceiver<ScanWarn>>(host).map(|mut r| r.receive().collect()).unwrap_or_default();
            assert!(warned.is_empty(), "the scanner is not warned");
            let heard: Vec<ScanProgress> = world
                .get_mut::<MessageReceiver<ScanProgress>>(host)
                .map(|mut r| r.receive().collect())
                .unwrap_or_default();
            assert!(heard.len() > 10, "the ring fills in steps: {}", heard.len());
            assert!(heard.last().is_some_and(|p| p.0.cooldown_s > 0), "then the cooldown");
            assert_eq!(queued(&app, target_link), usize::from(warns), "the target: the warning alone, if it warns");
            assert_eq!(queued(&app, bystander_link), 0, "a player standing by hears nothing");
        }
    }

    /// With the skill switched off (`frames.ron` `scan.enabled: false`) the same scene completes no scan: the scanner
    /// hears no progress and no readout, the target no SCANNED, a bystander nothing.
    #[test]
    fn a_switched_off_scan_runs_nowhere() {
        use bevy::ecs::system::RunSystemOnce;
        use std::sync::Arc;
        use vetf_net::{PlayerId, PlayerInfo};
        use vetf_sim::level::Level;
        let (mut app, host, [target_link, bystander_link]) = listen_server();
        let mut d = GameData::embedded();
        d.frames.scan.enabled = false;
        app.insert_resource(Data(Arc::new(d.clone())));
        app.insert_resource(CurrentLevel(Arc::new(Level::default())));
        let spawn = |app: &mut App, id: u64, team, link, peer, at: Vec3, armed: bool| {
            let l = Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
            let v = Vitals {
                health: vetf_sim::combat::Health::new(d.armor.zone_hp),
                halo: HaloState::full(&l.halo),
                wounds: Default::default(),
                respawn_s: 0.0,
                protected_s: 0.0,
                awaiting_respawn: false,
            };
            let look = PlayerLook { yaw: 0.0, pitch: -0.005 };
            let track = ScanTrack { state: ScanState::default(), armed, sent: None };
            let info = PlayerInfo { name: format!("P{id}"), team, bot: false };
            let mv = PlayerMove(MoveState::spawn(at, 1.0));
            let sp = ServerPlayer::new(link, peer);
            app.world_mut().spawn((PlayerId(id), info, mv, look, PlayerLoadout(l), v, sp, track));
        };
        spawn(&mut app, 0, Some(Team::A), host, PeerId::Local(0), Vec3::ZERO, true);
        spawn(&mut app, 7, Some(Team::B), target_link, PeerId::Netcode(7), Vec3::new(0.0, 0.0, -60.0), true);
        spawn(&mut app, 8, Some(Team::A), bystander_link, PeerId::Netcode(8), Vec3::new(8.0, 0.0, 0.0), true);
        let ticks = (d.frames.scan.dwell_s / d.tick_dt()).round() as u32 + 2;
        for _ in 0..ticks * 3 {
            app.world_mut().run_system_once(run_scans).unwrap();
        }
        app.update();
        let world = app.world_mut();
        let got = world.get_mut::<MessageReceiver<ScanResult>>(host).map_or(0, |mut r| r.receive().count());
        let heard = world.get_mut::<MessageReceiver<ScanProgress>>(host).map_or(0, |mut r| r.receive().count());
        assert_eq!((got, heard), (0, 0), "no readout, no ring");
        assert_eq!(queued(&app, target_link), 0, "no SCANNED");
        assert_eq!(queued(&app, bystander_link), 0);
        // The shipped data has it off for now; the numbers stay for when it comes back.
        let shipped = GameData::embedded();
        assert!(!shipped.frames.scan.enabled, "frames.ron: scan.enabled false (DESIGN_DELTAS 98)");
        assert!(shipped.frames.scan.dwell_s > 0.0 && shipped.frames.scan.cooldown_s > 0.0);
    }

    /// A joined player hears their own shield when it changes: at once on a hit, a new regen wait or a new halo, every
    /// few ticks while it only regenerates, never when nothing changed.
    #[test]
    fn the_owner_hears_their_shield_when_it_changes() {
        let d = GameData::embedded();
        let l = Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
        let v = Vitals {
            health: vetf_sim::combat::Health::new(d.armor.zone_hp),
            halo: HaloState::full(&l.halo),
            wounds: Default::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        let full = OwnShield::of(&l, &v);
        assert!(shield_due(None, &full, 0), "the first time");
        assert!(!shield_due(Some(&full), &full, 99), "nothing changed");
        let mut hit = full.clone();
        hit.state.shield.torso -= 5.0;
        hit.state.regen_wait_s = 3.0;
        assert!(shield_due(Some(&full), &hit, 0), "a hit goes at once");
        let mut regen = hit.clone();
        regen.state.shield.torso += 0.2;
        regen.state.regen_wait_s = 0.0;
        assert!(!shield_due(Some(&hit), &regen, 1), "regen waits a few ticks");
        assert!(shield_due(Some(&hit), &regen, SHIELD_EVERY_TICKS), "then goes");
        let mut new_halo = full.clone();
        new_halo.weight = vetf_sim::data::WeightClass::Heavy;
        assert!(shield_due(Some(&full), &new_halo, 0), "a new halo goes at once");
    }

    /// AUTO scans whenever we play, alive; HOLD KEY only while the key is held; never dead, under a screen or paused.
    #[test]
    fn auto_or_hold_key_arms_the_scan() {
        assert!(scan_armed(ScanMode::Auto, false, true, true), "passive by default");
        assert!(!scan_armed(ScanMode::HoldKey, false, true, true));
        assert!(scan_armed(ScanMode::HoldKey, true, true, true));
        assert!(!scan_armed(ScanMode::Auto, true, false, true), "dead");
        assert!(!scan_armed(ScanMode::Auto, true, true, false), "under a screen");
    }
}
