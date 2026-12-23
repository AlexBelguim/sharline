//! The LOOT SCANNER (DIRECTION_LOG 89; design/systems/LOOT_SPAWNS.md; the rules are `vetf_sim::loot::scanner`, the
//! numbers `loot_scanner.ron`). In a raid the furniture always stands, shut, and only the host knows what can be opened
//! this match ([`Container::live`](vetf_sim::inventory::world::Container::live)).
//!
//! - **The key** ([`press`]): the client starts its ring at once and asks the host ([`LootScanAsk`]).
//! - **The host** ([`host_scans`]) answers that player alone with what can be opened within `range_m`
//!   ([`LootScanFound`]), at most once in `cooldown_s`, from where *it* has them; tells the players in earshot
//!   ([`LootScanHeard`]) and the bots and machines ([`HostScans::noises`]). Without a scan it tells each player what
//!   can be opened within `near_m` ([`LootNear`]): the F prompt needs it. A client therefore never learns more than it
//!   scanned or could reach (the host's own player runs the server and has everything, a listen server's known limit).
//! - **What glows** ([`show`]): the found parts, the wrecks, and the loose loot the client already has within the range,
//!   from when the ring gets there. What a player emptied themself is not found again; what someone else emptied is.

use super::LootRules;
use super::cabinet::{Turned, part_boxes};
use super::draw::ItemBox;
use super::host::HostLoot;
use crate::AppState;
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::render::ViewCamera;
use crate::render::scan_glow::{Found, MOST, ScanGlow, ScanShows, screen_rect};
use crate::screens::Screens;
use crate::server::{ServerPlayer, is_hosting};
use crate::settings::{Action, Settings};
use crate::sound::{Play, Sfx, SoundBank};
use bevy::prelude::*;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::loot_scan::{LootNear, LootParts, LootScanAsk, LootScanFound, LootScanHeard};
use vetf_net::{MatchState, PlayerId, PlayerInfo, PlayerMove, ReliableChannel, Vitals, WorldContainer, WorldItem};
use vetf_sim::inventory::world::ContainerLook;
use vetf_sim::loot::scanner::{COOLDOWN_GRACE_S, Rest, ScannerFile};

/// The scan's sound (`sounds.ron`): our own plain, another player's from where they stand.
const SOUND: &str = "items/loot_scan";

pub struct ScannerPlugin;

impl Plugin for ScannerPlugin {
    fn build(&self, app: &mut App) {
        // (the host's step, [`host_scans`], runs in the loot's own chain: `host.rs`)
        app.init_resource::<LootScan>()
            .init_resource::<HostScans>()
            .add_systems(Update, receive_asks.run_if(is_hosting))
            .add_systems(
                Update,
                ((press, hear).run_if(resource_exists::<SoundBank>), receive)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(PostUpdate, show.after(TransformSystems::Propagate))
            .add_systems(OnEnter(AppState::InGame), forget)
            .add_systems(OnExit(AppState::InGame), forget);
    }
}

/// Whether a match has the loot scanner: a raid from the menu.
pub fn has_scanner(m: &MatchState) -> bool {
    m.settings.raid && !m.mode.is_royale()
}

/// Whether the match on screen has the loot scanner (or the picture being taken shows one: [`lay_for_picture`]).
#[derive(bevy::ecs::system::SystemParam)]
pub struct ScannerOn<'w, 's> {
    matches: Query<'w, 's, &'static MatchState>,
    still: Option<Res<'w, Still>>,
}

impl ScannerOn<'_, '_> {
    pub fn on(&self) -> bool {
        self.still.is_some() || self.matches.iter().any(has_scanner)
    }
}

/// A scan held still for a picture (`capture`).
#[derive(Resource, Default)]
pub struct Still(Option<Ping>);

/// Lay the level's loot for a picture as a raid with this seed does, and hold a scan (its eye, seconds after the key)
/// over it. `None` takes it away again.
pub fn lay_for_picture(world: &mut World, loot: Option<(u64, Option<(Vec3, f32)>)>) {
    if loot.is_none() && !world.contains_resource::<Still>() {
        return;
    }
    let seed = loot.map(|(seed, _)| seed);
    if let Err(e) = world.run_system_cached_with(super::host::lay_still, seed) {
        error!("the picture's loot: {e}");
        return;
    }
    let Some((_, scan)) = loot else {
        world.remove_resource::<Still>();
        return;
    };
    let range = world.resource::<Data>().scanner.range_m;
    let ping = scan.map(|(from, t)| {
        let found = world.resource::<HostLoot>().reached(0, from, range, false);
        info!("the picture's scan: {} containers", found.len());
        Ping { from, t, found }
    });
    world.insert_resource(Still(ping));
}

fn forget(mut scan: ResMut<LootScan>, mut host: ResMut<HostScans>) {
    *scan = LootScan::default();
    *host = HostScans::default();
}

// ---------------------------------------------------------------------------------------------- host

/// How long bots and machines may still hear a scan (s): each listens a few times a second.
const NOISE_S: f32 = 0.3;
/// The host looks what is near each player this often (ticks).
const NEAR_EVERY: u32 = 6;

/// A scan someone may hear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScanNoise {
    pub from: u64,
    pub at: Vec3,
    pub radius_m: f32,
    left_s: f32,
}

#[derive(Default)]
struct Track {
    rest: Rest,
    /// What their client was last told is near.
    near: Option<LootNear>,
}

/// The host's side: who asked, each player's rest, and the noise the scans make.
#[derive(Resource, Default)]
pub struct HostScans {
    asked: Vec<Entity>,
    by: HashMap<u64, Track>,
    pub noises: Vec<ScanNoise>,
    ticks: u32,
}

fn receive_asks(
    mut links: Query<(Entity, &mut MessageReceiver<LootScanAsk>), With<ClientOf>>,
    mut scans: ResMut<HostScans>,
) {
    for (link, mut rx) in &mut links {
        if rx.receive().count() > 0 {
            scans.asked.push(link);
        }
    }
}

/// Host, each tick: the scans asked for, their noise, and what is near each player.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn host_scans(
    data: Res<Data>,
    rules: Res<LootRules>,
    loot: Res<HostLoot>,
    mut scans: ResMut<HostScans>,
    players: Query<(&PlayerId, &PlayerInfo, &PlayerMove, &Vitals, &ServerPlayer)>,
    mut found: Query<&mut MessageSender<LootScanFound>>,
    mut near: Query<&mut MessageSender<LootNear>>,
    mut heard: Query<&mut MessageSender<LootScanHeard>>,
) {
    let scans = &mut *scans;
    let asked = std::mem::take(&mut scans.asked);
    if !rules.enabled || !rules.scanner {
        scans.noises.clear();
        scans.by.clear();
        return;
    }
    let spec = &data.scanner;
    let dt = data.tick_dt();
    scans.noises.retain_mut(|n| {
        n.left_s -= dt;
        n.left_s > 0.0
    });
    scans.ticks = scans.ticks.wrapping_add(1);
    let look = scans.ticks.is_multiple_of(NEAR_EVERY);
    scans.by.retain(|id, _| players.iter().any(|p| p.0.0 == *id));
    for (id, info, mv, v, sp) in &players {
        if info.bot {
            continue;
        }
        let track = scans.by.entry(id.0).or_default();
        track.rest.step(dt);
        let (alive, eye) = (!v.health.dead, mv.0.eye_pos());
        if asked.contains(&sp.link) && alive && track.rest.press(spec.cooldown_s, COOLDOWN_GRACE_S) {
            if let Ok(mut s) = found.get_mut(sp.link) {
                s.send::<ReliableChannel>(LootScanFound(loot.reached(id.0, eye, spec.range_m, false)));
            }
            scans.noises.push(ScanNoise { from: id.0, at: eye, radius_m: spec.heard_m, left_s: NOISE_S });
            for (other, _, omv, _, osp) in &players {
                if other.0 != id.0
                    && omv.0.eye_pos().distance(eye) <= spec.heard_m
                    && let Ok(mut s) = heard.get_mut(osp.link)
                {
                    s.send::<ReliableChannel>(LootScanHeard { at: eye });
                }
            }
        }
        if !look {
            continue;
        }
        let now = LootNear(if alive { loot.reached(id.0, eye, spec.near_m, true) } else { Vec::new() });
        if track.near.as_ref() != Some(&now)
            && let Ok(mut s) = near.get_mut(sp.link)
        {
            s.send::<ReliableChannel>(now.clone());
            track.near = Some(now);
        }
    }
}

// ---------------------------------------------------------------------------------------------- client

/// A scan of ours under way.
#[derive(Debug, Clone, PartialEq)]
struct Ping {
    from: Vec3,
    t: f32,
    /// What the host says can be opened (once it answered).
    found: Vec<LootParts>,
}

/// What this client knows of the loot round it.
#[derive(Resource, Debug, Default)]
pub struct LootScan {
    rest: Rest,
    ping: Option<Ping>,
    near: HashMap<u32, u32>,
}

impl LootScan {
    /// Whether F can open part `k` of container `id`, as the host told us of what is near.
    pub fn near(&self, id: u32, k: usize) -> bool {
        k < 32 && self.near.get(&id).is_some_and(|m| m & (1 << k) != 0)
    }
}

/// The Loot scanner key: a scan starts where we stand, unless we are still resting from the last.
#[allow(clippy::too_many_arguments)]
fn press(
    time: Res<Time>,
    data: Res<Data>,
    mut devices: BindDevices,
    settings: Res<Settings>,
    screens: Res<Screens>,
    control: Res<LocalControl>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    matches: Query<&MatchState>,
    me: Query<(&PlayerMove, &Vitals), With<Controlled>>,
    mut senders: Query<&mut MessageSender<LootScanAsk>, With<Client>>,
    mut scan: ResMut<LootScan>,
    mut sfx: Sfx,
) {
    scan.rest.step(time.delta_secs());
    let playing = screens.is_empty() && !control.paused && !editor.is_some_and(|e| e.0);
    if !playing || !matches.iter().any(has_scanner) {
        return;
    }
    if !settings.keybinds.just_pressed(Action::LootScan, &devices.read()) {
        return;
    }
    let Some((mv, _)) = me.iter().next().filter(|(_, v)| !v.health.dead) else { return };
    if !scan.rest.press(data.scanner.cooldown_s, 0.0) {
        return;
    }
    for mut s in &mut senders {
        s.send::<ReliableChannel>(LootScanAsk);
    }
    scan.ping = Some(Ping { from: mv.0.eye_pos(), t: 0.0, found: Vec::new() });
    sfx.play(Play::new(SOUND));
}

/// The host's answers, and the scan's clock. Each receiver its own query (lightyear inserts a `MessageReceiver<M>` only
/// once the first `M` arrives).
fn receive(
    time: Res<Time>,
    data: Res<Data>,
    mut found: Query<&mut MessageReceiver<LootScanFound>, With<Client>>,
    mut near: Query<&mut MessageReceiver<LootNear>, With<Client>>,
    mut scan: ResMut<LootScan>,
) {
    if let Some(p) = scan.ping.as_mut() {
        p.t += time.delta_secs();
    }
    if scan.ping.as_ref().is_some_and(|p| p.t > data.scanner.ends_s()) {
        scan.ping = None;
    }
    for mut rx in &mut found {
        for f in rx.receive() {
            if let Some(p) = scan.ping.as_mut() {
                p.found = f.0;
            }
        }
    }
    for mut rx in &mut near {
        if let Some(n) = rx.receive().last() {
            scan.near = n.0.into_iter().map(|p| (p.id, p.parts)).collect();
        }
    }
}

/// Another player's scan, from where they stand.
fn hear(mut heard: Query<&mut MessageReceiver<LootScanHeard>, With<Client>>, mut sfx: Sfx) {
    for mut rx in &mut heard {
        for h in rx.receive() {
            sfx.play(Play::new(SOUND).at(Some(h.at)));
        }
    }
}

/// One thing to light: where it is, whether it is loose loot, and how strongly it glows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lit {
    at: Turned,
    loose: bool,
    glow: f32,
}

/// What glows `t` seconds after a scan from `from`: of `things` (box, loose), what the ring has got to, the nearest
/// first, at most what the shader takes.
fn lit(spec: &ScannerFile, from: Vec3, t: f32, things: impl IntoIterator<Item = (Turned, bool)>) -> Vec<Lit> {
    let mut out: Vec<(f32, Lit)> = things
        .into_iter()
        .filter_map(|(at, loose)| {
            let d = at.mid.distance(from);
            let glow = spec.glow_at(d, t);
            (glow > 0.0).then_some((d, Lit { at, loose, glow }))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().take(MOST).map(|(_, l)| l).collect()
}

/// The scan's uniform for a camera.
fn uniform(spec: &ScannerFile, ping: &Ping, lights: &[Lit], cam: &GlobalTransform, clip_from_view: Mat4) -> ScanGlow {
    let look = &spec.look;
    let world_from_view = cam.to_matrix();
    let clip_from_world = clip_from_view * world_from_view.inverse();
    let rgb = |(r, g, b): (f32, f32, f32), w: f32| Vec4::new(r, g, b, w);
    let ring = spec.ring_at(ping.t);
    // the ring thins out over the last third of its way, and its tail after it
    let left = spec.range_m + look.ring_tail_m - ping.t * look.ring_mps;
    let strength = look.ring_strength * (left / (spec.range_m * 0.33)).clamp(0.0, 1.0);
    // the world comes back as the glows go out
    let back = ((spec.ends_s() - ping.t) / look.fade_out_s.max(0.01)).clamp(0.0, 1.0);
    let mut out = ScanGlow {
        world_from_clip: world_from_view * clip_from_view.inverse(),
        eye: cam.translation().extend(lights.len() as f32),
        from: ping.from.extend(ring),
        ring: rgb(look.ring, strength),
        shape: Vec4::new(look.ring_width_m, look.ring_tail_m, look.dim * back, spec.range_m),
        look: Vec4::new(look.fill, look.rim, look.hidden, look.rim_px),
        ..default()
    };
    for (slot, l) in out.found.iter_mut().zip(lights) {
        let [x, y, z] = l.at.axes;
        let h = l.at.half;
        let corners = std::array::from_fn(|i| {
            let s = |b: usize| if i & b != 0 { 1.0 } else { -1.0 };
            l.at.mid + x * (h.x * s(1)) + y * (h.y * s(2)) + z * (h.z * s(4))
        });
        *slot = Found {
            mid: l.at.mid.extend(l.glow),
            x: x.extend(h.x),
            y: y.extend(h.y),
            z: z.extend(h.z),
            colour: rgb(if l.loose { look.loose } else { look.openable }, look.rim_glow),
            rect: screen_rect(clip_from_world, corners),
        };
    }
    out
}

/// Every frame: what the scan shows, on the view camera ([`ScanGlow`], there all through a match with the scanner).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    data: Option<Res<Data>>,
    scan: Res<LootScan>,
    scanner: ScannerOn,
    containers: Query<&WorldContainer>,
    items: Query<&ItemBox>,
    live: Query<(), With<WorldItem>>,
    mut cameras: Query<
        (Entity, &GlobalTransform, &Camera, Option<&mut ScanGlow>, Option<&mut ScanShows>),
        With<ViewCamera>,
    >,
) {
    let on = scanner.on();
    let Some(data) = data else { return };
    let ping = scanner.still.as_ref().and_then(|s| s.0.as_ref()).or(scan.ping.as_ref()).filter(|_| on);
    let lights = ping.map(|p| {
        let part = |f: &LootParts| {
            let c = containers.iter().find(|c| c.id == f.id)?;
            let boxes = part_boxes(c.prop.as_deref(), &c.boxes, c.pos, c.yaw);
            // (one that stands open needs no pointing out)
            let mask = f.parts & !c.parts_open;
            Some(boxes.into_iter().enumerate().filter(move |(k, _)| *k < 32 && mask & (1 << k) != 0).map(|(_, b)| b))
        };
        let wrecks = containers
            .iter()
            .filter(|c| c.look == ContainerLook::Wreck && !c.empty)
            .flat_map(|c| part_boxes(None, &[], c.pos, c.yaw));
        let open = p.found.iter().filter_map(part).flatten().chain(wrecks).map(|b| (b, false));
        let loose = items.iter().filter(|i| live.contains(i.of)).map(|i| (i.at, true));
        lit(&data.scanner, p.from, p.t, open.chain(loose))
    });
    for (e, at, camera, glow, shows) in &mut cameras {
        let (Some(mut glow), Some(mut shows)) = (glow, shows) else {
            if on {
                commands.entity(e).insert((ScanGlow::default(), ScanShows::default()));
            }
            continue;
        };
        if !on {
            commands.entity(e).remove::<(ScanGlow, ScanShows)>();
            continue;
        }
        shows.set_if_neq(ScanShows(ping.is_some()));
        if let (Some(p), Some(lights)) = (ping, &lights) {
            *glow = uniform(&data.scanner, p, lights, at, camera.clip_from_view());
        }
    }
}

/// Tests: a scan as the key starts it, from `from`, and what the host has answered so far.
#[cfg(test)]
pub(super) fn ask_for_test(world: &mut World, from: Vec3) {
    let mut senders = world.query_filtered::<&mut MessageSender<LootScanAsk>, With<Client>>();
    for mut s in senders.iter_mut(world) {
        s.send::<ReliableChannel>(LootScanAsk);
    }
    world.resource_mut::<LootScan>().ping = Some(Ping { from, t: 0.0, found: Vec::new() });
}

#[cfg(test)]
pub(super) fn found_for_test(world: &World) -> Vec<LootParts> {
    world.resource::<LootScan>().ping.as_ref().map(|p| p.found.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32) -> Turned {
        Turned { mid: Vec3::new(x, 0.0, 0.0), axes: [Vec3::X, Vec3::Y, Vec3::Z], half: Vec3::splat(0.1) }
    }

    /// Things light up as the ring gets to them, nothing past the range does, and a crowded place keeps the nearest.
    #[test]
    fn things_light_up_as_the_ring_gets_to_them() {
        let d = vetf_sim::GameData::embedded();
        let s = &d.scanner;
        let things = [(at(12.0), false), (at(3.0), true), (at(s.range_m + 1.0), false)];
        let t = 5.0 / s.look.ring_mps + s.look.fade_in_s;
        let early = lit(s, Vec3::ZERO, t, things);
        assert_eq!(early.len(), 1);
        assert!(early[0].loose && early[0].at.mid.x == 3.0);
        let later = lit(s, Vec3::ZERO, 2.0, things);
        assert_eq!(later.iter().map(|l| l.at.mid.x).collect::<Vec<_>>(), [3.0, 12.0], "the nearest first");
        assert!(lit(s, Vec3::ZERO, s.ends_s() + 0.1, things).is_empty());
        let crowd = (0..100).rev().map(|i| (at(1.0 + i as f32 * 0.1), false));
        let kept = lit(s, Vec3::ZERO, 2.0, crowd);
        assert_eq!(kept.len(), MOST);
        assert!(kept.last().unwrap().at.mid.x < 1.0 + MOST as f32 * 0.1);
    }

    /// The uniform puts a pixel back where it was in the world, and says where each box is on the screen.
    #[test]
    fn the_uniform_finds_the_world_from_the_screen() {
        let d = vetf_sim::GameData::embedded();
        let cam =
            GlobalTransform::from(Transform::from_xyz(4.0, 1.6, 2.0).looking_at(Vec3::new(0.0, 1.0, -3.0), Vec3::Y));
        let clip = Mat4::perspective_infinite_reverse_rh(1.2, 16.0 / 9.0, 0.05);
        let ping = Ping { from: Vec3::ZERO, t: 1.0, found: vec![] };
        let thing = Lit { at: Turned { mid: Vec3::new(0.0, 1.0, -3.0), ..at(0.0) }, loose: false, glow: 0.5 };
        let u = uniform(&d.scanner, &ping, &[thing], &cam, clip);
        let p = Vec3::new(0.3, 0.7, -2.0);
        let c = clip * cam.to_matrix().inverse() * p.extend(1.0);
        let back = u.world_from_clip * (c / c.w);
        assert!((back.truncate() / back.w).abs_diff_eq(p, 1e-3), "{back}");
        assert_eq!((u.eye.w, u.found[0].mid.w), (1.0, 0.5));
        let r = u.found[0].rect;
        assert!(r.x < 0.5 && r.z > 0.5 && r.z - r.x < 0.2, "in the middle of the view: {r}");
        assert!((u.from.w - d.scanner.range_m.min(d.scanner.look.ring_mps)).abs() < 1e-4);
    }

    #[test]
    fn only_what_the_host_says_is_near_can_be_opened() {
        let scan = LootScan { near: HashMap::from([(5, 0b10)]), ..default() };
        assert!(scan.near(5, 1) && !scan.near(5, 0) && !scan.near(6, 1) && !scan.near(5, 40));
    }
}
