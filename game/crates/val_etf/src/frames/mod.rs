//! Frames in the game (DIRECTION_LOG 24; the data, the hitbox profiles and the charge maths are `vetf_sim::frame`).
//!
//! - The host gives every player their ultimate's state ([`PlayerAbility`], replicated), charges it each tick from
//!   time alive, damage dealt and kills ([`charge_ultimates`]), and fires it when the player asks and it is full
//!   ([`receive_ultimate_requests`]). A fired ultimate is announced on the host as [`UltimateFired`]: an ultimate's
//!   own module reads that and does its thing (the placeholder does nothing).
//! - The Ultimate key (X by default, Settings > Controls) asks the host ([`request_ultimate`]).
//! - The HUD's ultimate meter (`ult_hud.rs`), outside `hud.rs`. (REARVIEW's rear-view mirror is gone, DIRECTION_LOG
//!   42: its frame card says VISION SKILL: LATER, `frames.ron` `skill_note`.)
//! - The FRAME row (`picker.rs`): a loadout row any screen can host (the Loadout screen; the ship console's LOADOUT
//!   tab).
//! - SCRAP CLAW's claw swipe (`swipe.rs`): the host's lag-compensated hit and the claw's sounds.
//! - The SCAN skill every frame has (DIRECTION_LOG 42, `scan.rs`, its HUD `scan_hud.rs`): hold the crosshair on an
//!   enemy to read their shield; the host runs it and tells the scanner alone.
//!
//! A new frame is a `frames.ron` entry. A new passive or ultimate gimmick adds a variant in `vetf_sim::frame` and one
//! module: here for what only its player sees, or a host system reading [`UltimateFired`].

pub mod claw_fx;
mod claw_hud;
pub mod picker;
pub mod scan;
mod scan_hud;
pub mod swipe;
mod ult_hud;

use crate::AppState;
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::screens::Screens;
use crate::server::{ServerPlayer, is_hosting};
use crate::settings::{Action, Settings};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::*;
use vetf_net::{
    Encounter, LifeLog, MatchPhase, MatchState, PlayerAbility, PlayerInfo, PlayerLoadout, ReliableChannel,
    UltimateRequest, Vitals,
};
use vetf_sim::frame::{LifeTotals, UltimateKind, UltimateTracker};

pub struct FramesPlugin;

/// Each frame's portrait for the menus (`ui/frames/<frame id>.png`: REARVIEW, WORKFRAME and SCRAP CLAW rendered from
/// their models by `assets/characters/robots/render_hold.py` `portrait`, the others from the concept art until they
/// are modelled); a frame without one shows STANDARD's. A portrait is a square, opaque 160 x 160 px PNG of the robot's
/// head and shoulders, three-quarter front, on a plain light grey ground (the lobby's player rows show it at 48 px).
#[derive(Resource, Debug, Default, Clone)]
pub struct FramePortraits(std::collections::HashMap<String, Handle<Image>>);

impl FramePortraits {
    pub fn get(&self, frame: &str) -> Handle<Image> {
        self.0.get(frame).or_else(|| self.0.get("standard")).cloned().unwrap_or_default()
    }
}

/// The portraits there are files for.
pub fn portrait_paths(data: &vetf_sim::GameData, exists: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    data.frames
        .frames
        .iter()
        .map(|f| (f.id.clone(), format!("ui/frames/{}.png", f.id)))
        .filter(|(_, path)| exists(path))
        .collect()
}

fn load_portraits(mut commands: Commands, server: Res<AssetServer>, data: Res<Data>) {
    let root = crate::config::assets_root();
    let paths = portrait_paths(&data, |p| root.join(p).exists());
    commands.insert_resource(FramePortraits(paths.into_iter().map(|(id, p)| (id, server.load(p))).collect()));
}

impl Plugin for FramesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FramePortraits>()
            .add_systems(Startup, load_portraits.run_if(resource_exists::<AssetServer>));
        app.add_message::<UltimateFired>()
            .add_systems(Update, (give_abilities, receive_ultimate_requests).chain().run_if(is_hosting))
            .add_systems(FixedUpdate, charge_ultimates.in_set(SimSystems::Resolve).run_if(is_hosting))
            .add_systems(Update, request_ultimate.run_if(in_state(AppState::InGame)))
            .add_plugins((ult_hud::UltHudPlugin, swipe::SwipePlugin, claw_fx::ClawFxPlugin, claw_hud::ClawHudPlugin))
            .add_plugins((scan::ScanPlugin, scan_hud::ScanHudPlugin));
    }
}

/// Host: a player's ultimate fired (its kind's module acts on it; the placeholder does nothing).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct UltimateFired {
    pub player: Entity,
    pub kind: UltimateKind,
}

/// Host only (never replicated): the exact ultimate state and what the host last saw of the player's life.
#[derive(Component, Default)]
pub struct UltimateTrack(pub UltimateTracker);

/// Host: every player gets an ultimate state when they appear (a frame without an ultimate keeps it empty).
fn give_abilities(mut commands: Commands, new: Query<Entity, (With<ServerPlayer>, Without<PlayerAbility>)>) {
    for e in &new {
        commands.entity(e).insert((PlayerAbility::default(), UltimateTrack::default()));
    }
}

/// This life's totals from the host's recap log (what the death screen shows): damage dealt to enemies and kills.
pub fn life_totals(life: &LifeLog, alive: bool) -> LifeTotals {
    LifeTotals {
        life: life.number,
        dealt: life.dealt.iter().map(Encounter::total).sum(),
        kills: life.kills.len() as u32,
        alive,
    }
}

/// Host, each tick: charge every player's ultimate (in a live match; the range is always live) and publish a coarse
/// copy for everyone.
#[allow(clippy::type_complexity)]
fn charge_ultimates(
    data: Res<Data>,
    matches: Query<&MatchState>,
    mut players: Query<(&ServerPlayer, &PlayerLoadout, &Vitals, &mut PlayerAbility, &mut UltimateTrack)>,
) {
    let charging = matches.iter().next().is_none_or(|m| m.phase == MatchPhase::Live);
    let dt = data.tick_dt();
    for (sp, lo, v, mut ability, mut track) in &mut players {
        let frame = lo.0.frame(&data);
        track.0.step(frame, life_totals(&sp.life, !v.health.dead), charging, dt);
        ability.set_if_neq(PlayerAbility(track.0.published(frame)));
    }
}

/// Whether the host hears a player's Ultimate key: alive, in a live match, and not while an EMP stun jams them
/// (throwables round, `vetf_sim::emp`).
pub fn ultimate_allowed(v: &Vitals, live: bool) -> bool {
    !v.health.dead && live && !v.wounds.jammed()
}

/// Host: the Ultimate key. It fires for a living player whose frame has an ultimate, fully charged, in a live match,
/// and not while an EMP stun jams them.
#[allow(clippy::type_complexity)]
fn receive_ultimate_requests(
    data: Res<Data>,
    matches: Query<&MatchState>,
    mut links: Query<(Entity, &mut MessageReceiver<UltimateRequest>), With<ClientOf>>,
    mut players: Query<(
        Entity,
        &PlayerInfo,
        &ServerPlayer,
        &PlayerLoadout,
        &Vitals,
        &mut PlayerAbility,
        &mut UltimateTrack,
    )>,
    mut fired: MessageWriter<UltimateFired>,
) {
    let live = matches.iter().next().is_none_or(|m| m.phase == MatchPhase::Live);
    for (link, mut rx) in &mut links {
        if rx.receive().count() == 0 {
            continue;
        }
        for (e, info, sp, lo, v, mut ability, mut track) in &mut players {
            if sp.link != link || !ultimate_allowed(v, live) {
                continue;
            }
            let frame = lo.0.frame(&data);
            if let Some(kind) = track.0.fire(frame) {
                info!("{}: {} fires its ultimate ({})", info.name, frame.name, kind.id());
                ability.set_if_neq(PlayerAbility(track.0.published(frame)));
                fired.write(UltimateFired { player: e, kind });
            }
        }
    }
}

/// The Ultimate key (X): ask the host to fire this frame's ultimate, when it has one and our copy reads full. Not
/// while a screen covers the match, the game is paused or we are dead.
#[allow(clippy::too_many_arguments)]
fn request_ultimate(
    mut devices: BindDevices,
    settings: Res<Settings>,
    screens: Res<Screens>,
    control: Res<LocalControl>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    data: Res<Data>,
    me: Query<(&PlayerLoadout, &Vitals, Option<&PlayerAbility>), With<Controlled>>,
    mut senders: Query<&mut MessageSender<UltimateRequest>, With<Client>>,
) {
    if !settings.keybinds.just_pressed(Action::Ultimate, &devices.read()) {
        return;
    }
    if !screens.is_empty() || control.paused || editor.is_some_and(|e| e.0) {
        return;
    }
    let Some((lo, v, ability)) = me.iter().next() else { return };
    let Some(ult) = lo.0.frame(&data).ultimate else { return };
    if v.health.dead || ability.is_some_and(|a| !a.0.ready(&ult.charge)) {
        return;
    }
    for mut s in &mut senders {
        s.send::<ReliableChannel>(UltimateRequest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_net::{Hit, LifeLog};
    use vetf_sim::Zone;

    /// Frames whose portrait is still to be rendered: they show STANDARD's until `ui/frames/<id>.png` exists.
    const PORTRAIT_PENDING: [&str; 0] = [];

    /// Every frame has its portrait for the menus (`ui/frames/<id>.png`), but one still to be rendered (none now),
    /// which shows STANDARD's meanwhile (a boss's crew is in no menu); every portrait there is is a square (160 px so far) of at least 96 px.
    #[test]
    fn every_frame_has_a_portrait() {
        let data = vetf_sim::GameData::embedded();
        let root = crate::config::assets_root();
        let found = portrait_paths(&data, |p| root.join(p).exists());
        let crews = vetf_sim::boss::BossesFile::embedded();
        let crew = |id: &str| crews.crews.values().any(|c| c.boss.frame == id || c.dockers.iter().any(|d| d.frame == id));
        for f in data.frames.frames.iter().filter(|f| !crew(&f.id)) {
            let has = found.iter().any(|(id, _)| *id == f.id);
            assert!(has || PORTRAIT_PENDING.contains(&f.id.as_str()), "ui/frames/{}.png", f.id);
        }
        for (_, path) in &found {
            let bytes = std::fs::read(root.join(path)).unwrap();
            let be = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
            let (w, h) = (be(16), be(20));
            assert!(w == h && w >= 96, "{path}: a square of at least 96 px, not {w} x {h} (the PNG header)");
        }
        let mut p = FramePortraits::default();
        p.0.insert("standard".into(), Handle::default());
        assert_eq!(p.get("unknown"), Handle::default(), "falls back to STANDARD's");
        assert_eq!(p.get("scrap_claw"), Handle::default(), "so does a portrait still to be rendered");
    }

    /// The life's totals come from the host's recap log: shield and health damage dealt, and kills.
    #[test]
    fn life_totals_read_the_recap_log() {
        let mut life = LifeLog::default();
        life.number = 3;
        let hit = |victim, shield, health| Hit {
            shooter: 1,
            victim,
            victim_life: 0,
            weapon: "ar7_mako",
            zone: Zone::Torso,
            shield,
            health,
            range_m: 10.0,
            from: Vec3::ZERO,
            at_s: 1.0,
        };
        life.dealt(&hit(7, 20.0, 15.0));
        life.dealt(&hit(8, 0.0, 30.0));
        life.killed(8, 0, Some(Zone::Head));
        let t = life_totals(&life, true);
        assert_eq!((t.life, t.dealt, t.kills, t.alive), (3, 65.0, 1, true));
    }

    /// The host's systems: every player gets an ultimate state; a REARVIEW player's kills charge it to READY on the
    /// replicated copy, firing spends it; a STANDARD player's stays empty.
    #[test]
    fn the_host_charges_a_players_ultimate_from_their_kills() {
        use bevy::ecs::system::RunSystemOnce;
        use vetf_sim::combat::Health;
        use vetf_sim::shield::ShieldState;
        use vetf_sim::player::{Loadout, Wounds};
        let d = vetf_sim::GameData::embedded();
        let mut world = World::new();
        world.insert_resource(Data(std::sync::Arc::new(d.clone())));
        let player = |world: &mut World, frame: &str| {
            let l = Loadout::default_for(&d, vetf_net::MatchMode::Tdm).with_frame(frame);
            let v = Vitals {
                health: Health::new(d.frame_zone_hp(frame)),
                shield: ShieldState::full(&l.tank),
                wounds: Wounds::default(),
                respawn_s: 0.0,
                protected_s: 0.0,
                awaiting_respawn: false,
            };
            world.spawn((ServerPlayer::new(Entity::PLACEHOLDER, PeerId::Local(0)), PlayerLoadout(l), v)).id()
        };
        let (rear, plain) = (player(&mut world, "rearview"), player(&mut world, "standard"));
        world.run_system_once(give_abilities).unwrap();
        world.run_system_once(charge_ultimates).unwrap();
        assert_eq!(world.get::<PlayerAbility>(rear), Some(&PlayerAbility::default()));
        for e in [rear, plain] {
            let mut sp = world.get_mut::<ServerPlayer>(e).unwrap();
            for victim in 0..7 {
                sp.life.killed(victim, 0, Some(Zone::Torso));
            }
        }
        world.run_system_once(charge_ultimates).unwrap();
        let c = d.frame("rearview").ultimate.unwrap().charge;
        let a = world.get::<PlayerAbility>(rear).unwrap().0;
        assert!(a.ready(&c), "seven kills fill REARVIEW's placeholder: {a:?}");
        assert_eq!(world.get::<PlayerAbility>(plain).unwrap().0, Default::default(), "STANDARD has none");
        let frame = d.frame("rearview");
        let mut track = world.get_mut::<UltimateTrack>(rear).unwrap();
        assert_eq!(track.0.fire(frame), Some(UltimateKind::Placeholder));
        world.run_system_once(charge_ultimates).unwrap();
        let a = world.get::<PlayerAbility>(rear).unwrap().0;
        assert_eq!((a.charge, a.fired), (0.0, 1), "spent, and everyone sees it fired");
    }

    /// An EMP stun jams the ultimate (throwables round): the key is not heard while it lasts, and is again after.
    #[test]
    fn an_emp_stun_jams_the_ultimate() {
        let d = vetf_sim::GameData::embedded();
        let mut v = Vitals {
            health: vetf_sim::combat::Health::new(d.armor.zone_hp),
            shield: vetf_sim::shield::ShieldState::full(
                &vetf_sim::player::Loadout::default_for(&d, vetf_sim::data::Mode::Tdm).tank,
            ),
            wounds: Default::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        assert!(ultimate_allowed(&v, true));
        assert!(!ultimate_allowed(&v, false), "not in the lobby");
        v.wounds.jam(1.0, 4.0);
        assert!(!ultimate_allowed(&v, true), "jammed");
        v.wounds.emp_s = 0.0;
        assert!(ultimate_allowed(&v, true), "the stun is over");
    }
}
