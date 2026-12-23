//! Replicated components, inputs, messages and channels.

use bevy::ecs::entity::MapEntities;
use bevy::prelude::*;
use lightyear::prelude::input::InputConfig;
use lightyear::prelude::input::native::InputPlugin;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};
use vetf_sim::Zone;
use vetf_sim::combat::Health;
use vetf_sim::data::{AmmoChoice, DeathmatchLoadout, Ruleset, WeightClass};
use vetf_sim::gear::TankChoice;
use vetf_sim::hitbox::{HitClaim, PelletHit};
use vetf_sim::input::{Buttons, InputFrame};
use vetf_sim::interact::{DoorState, GroundItem};
use vetf_sim::items::ItemState;
use vetf_sim::level::Team;
use vetf_sim::movement::MoveState;
use vetf_sim::player::{Loadout, Wounds};
use vetf_sim::shield::{ShieldState, Tank};
use vetf_sim::throwable::{Launch, ThrowId, ThrowKind};
use vetf_sim::weapon::WeaponState;

/// Bumped whenever the protocol changes; part of the netcode protocol id, so old builds cannot connect.
pub const PROTOCOL_VERSION: u64 = 62;

/// netcode.io protocol id shared by host and clients.
pub fn protocol_id() -> u64 {
    0x5641_4c5f_4554_4600 ^ PROTOCOL_VERSION
}

/// netcode.io private key. Prototype only: a fixed key means anyone with the build can mint tokens.
pub const PRIVATE_KEY: [u8; 32] = [0; 32];

// ---------------------------------------------------------------------------------------------- tick rate

/// A joining client's netcode id: a random number with the client's tick rate in its low byte. The id is the one
/// thing a client tells the host in the netcode handshake, so the host knows the rate before it seats anyone: a
/// client at another rate gets no player, only [`TickRate`], and reconnects at the host's rate (a 60 and a 120 Hz
/// player never share a match). Never 0 (the host's own id).
pub fn client_id(tick_hz: u32, random: u64) -> u64 {
    (random << 8) | u64::from(tick_hz.clamp(1, 255) as u8)
}

/// The tick rate a joining client runs at, from its netcode id ([`client_id`]).
pub fn client_tick_hz(id: u64) -> u32 {
    (id & 0xFF) as u32
}

// ---------------------------------------------------------------------------------------------- components

/// Stable player id: the netcode client id (0 for the host).
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u64);

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerInfo {
    pub name: String,
    pub team: Option<Team>,
    /// A test bot the host runs (no client behind it): the lobby and the scoreboard mark it.
    pub bot: bool,
}

/// The player's persistent profile key (their friends identity: an Iroh public key, 32 bytes), as their client
/// told the host in [`ProfileHello`]. Everyone in the match sees it, so a player can be added as a friend from
/// the match or from match history. Test bots have none.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerKey(pub [u8; 32]);

/// Movement state. Predicted by the owner, interpolated for everyone else.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PlayerMove(pub MoveState);

/// Where the player looks (from their inputs). Drives remote bodies and the host's shot checks.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct PlayerLook {
    pub yaw: f32,
    pub pitch: f32,
}

/// Weapon state. Predicted by the owner.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerWeapon(pub WeaponState);

/// Healing items left and the item in use. Predicted by the owner.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct PlayerItems(pub ItemState);

/// Gun, ammo, attachments and shield tank for the current life. On the wire with only the tank's grade
/// ([`PublicLoadout`]): only its owner hears the rest ([`OwnShield`]).
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerLoadout(pub Loadout);

/// Host-authoritative health, shield fuel and wounds. On the wire without the fuel ([`PublicVitals`]): only its owner
/// hears theirs ([`OwnShield`], DIRECTION_LOG 83).
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub health: Health,
    pub shield: ShieldState,
    pub wounds: Wounds,
    /// Seconds until respawn while dead.
    pub respawn_s: f32,
    /// Seconds of spawn protection left.
    pub protected_s: f32,
    /// Dead from a death in a live match (not a reset): the player respawns when they ask
    /// ([`RespawnRequest`]) once `respawn_s` is out, or on their own `rules.ron` `auto_respawn_s` later. The
    /// death screen shows while it is set.
    pub awaiting_respawn: bool,
}

#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct Score {
    pub kills: u16,
    pub deaths: u16,
    /// Kills this player helped with (the host's assist rule, `rules.ron` `assist_min_damage` within
    /// `assist_window_s`).
    pub assists: u16,
    /// Kills in a row this life (`rules.ron` `streaks`; dying resets it, assists do not count). Everyone sees it:
    /// the HUD counter for its owner, the bounty aura on the streaker for the rest.
    pub streak: u16,
}

impl Score {
    /// (kills + assists) / deaths, deaths counted as at least 1.
    pub fn kda(&self) -> f32 {
        (self.kills as f32 + self.assists as f32) / self.deaths.max(1) as f32
    }
}

/// The player's connection as the host measures it, and their lobby state.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PlayerNet {
    /// Round-trip time to the host, in milliseconds (the host's own player: 0).
    pub ping_ms: u16,
    /// READY in the lobby (cleared when the match starts or the player switches team).
    pub ready: bool,
}

/// The agent this player plays, as the host says (an `agents.ron` id; cosmetic for now). Team deathmatch and
/// free-for-all have no agent pick (DIRECTION_LOG 17): the host deals one at random when the match starts and
/// it is kept until the match ends; `None` in the lobby. The gun range: the one picked on the Loadout screen.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct PlayerAgent(pub Option<String>);

/// The player's ultimate (frames, `vetf_sim::frame`): its charge, whether it runs, how often it fired. The host
/// charges it (time alive, damage dealt, kills) and fires it ([`UltimateRequest`]); everyone sees it (the HUD meter).
/// Every player has one; a frame without an ultimate keeps it empty.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct PlayerAbility(pub vetf_sim::frame::AbilityState);

/// A thing lying in the world to pick up (weapon slots round: a thrown knife), as the host has it. One replicated
/// entity each; it goes when someone takes it (F, or walking over it) or it ages out.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct WorldPickup(pub GroundItem);

/// A player's inventory in a looting match (`vetf_sim::inventory`), as the host owns it. One entity per player,
/// replicated to that player's client only (its `Replicate` names the one client): nobody else learns what anyone
/// carries. `player` is the owner's [`PlayerId`].
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerInventory {
    pub player: u64,
    pub inv: vetf_sim::inventory::RaidInv,
    /// The container (or wreck) the player has open, as they see it.
    pub open: Option<ContainerView>,
    /// The last move the host refused: its request number and why.
    pub refused: Option<(u32, vetf_sim::inventory::Refusal)>,
    /// The last request the host has run (the screen's pending moves up to it are done).
    pub done: u32,
    /// What the player's last raid brought home, once it is over for them (none during one). Their own game puts it in
    /// their stash.
    pub haul: Option<Haul>,
    /// The raid ([`Haul::id`]) they are in with their own gear ([`KitOffer`]): their game takes it out of the stash.
    pub own: Option<u64>,
}

/// Client -> host: the robot as the player packed it out of their stash, for the next raid (none: nothing on it, and they
/// go in with the free kit). The host checks it when the raid starts (`vetf_sim::inventory::kit`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KitOffer(pub Option<vetf_sim::inventory::RaidInv>);

/// What a raid brought home for one player (`vetf_sim::inventory::haul`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Haul {
    /// This raid of this player's (never the same twice): their game takes each once.
    pub id: u64,
    /// They got out (else: they fell or ran out of time, and it is the link pocket's).
    pub out: bool,
    pub items: Vec<vetf_sim::inventory::Item>,
    /// They went in with their own gear: the robot as it came home.
    pub kit: Option<vetf_sim::inventory::RaidInv>,
}

/// A container as the player who has it open sees it: its grid (the screen draws only what they searched; the rest
/// shows the scan pattern), the items they searched, and the search under way.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContainerView {
    pub id: u32,
    /// The [`WorldContainer`] it belongs to: a compartment past a cabinet's first has an id of its own.
    pub of: u32,
    pub name: String,
    pub tier: Option<vetf_sim::loot::Tier>,
    pub look: vetf_sim::inventory::world::ContainerLook,
    pub grid: vetf_sim::inventory::Grid,
    pub seen: Vec<vetf_sim::inventory::Uid>,
    pub search: vetf_sim::inventory::world::Search,
}

/// An item lying loose in the world (loot on the floor, a dropped item), as the host has it. One replicated entity
/// each, to everyone; it goes when someone picks it up (F).
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WorldItem(pub vetf_sim::inventory::world::LooseItem);

/// A container in the world (a loot spot's, a loot box, a wreck), as everyone sees it: where it is and what it is, not
/// what is in it (that goes only to who opens it, in their [`PlayerInventory`]).
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WorldContainer {
    pub id: u32,
    pub name: String,
    pub tier: Option<vetf_sim::loot::Tier>,
    pub look: vetf_sim::inventory::world::ContainerLook,
    /// The prop the game draws for it (`props/containers/<prop>/<prop>.glb`); none: a wreck, or the map draws it.
    pub prop: Option<String>,
    pub pos: Vec3,
    pub yaw: f32,
    /// Opened and emptied (a container nobody has opened is never empty: it is not rolled yet). Never said of the map's
    /// furniture in a match with the loot scanner: that would tell which drawers were in play.
    pub empty: bool,
    /// A container with moving parts (its prop a CONTAINERS id, DIRECTION_LOG 53): which parts stand open, bit k for
    /// part k. The host decides; every client swings, slides or swaps each part toward it.
    pub parts_open: u32,
    /// The map's own furniture (a desk's drawers): a box per part, which F aims at. Empty for every other container.
    pub boxes: Vec<vetf_sim::inventory::world::PartBox>,
}

/// One of the level's doors (`Level::doors[index]`), as the host runs it: where it is and where it is going. One
/// replicated entity each; every client poses the door's collision and its drawn leaf from it.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct LevelDoor {
    pub index: u16,
    pub state: DoorState,
}

/// The level's broken glass panes (DESIGN_DELTAS 106, breakable glass), as the host decided them: one replicated entity
/// per match, holding every pane broken so far, so a player who joins late gets them all. The host clears it for a new
/// match. Every client takes each pane's solid out of its collision and hides its glass; one that breaks while the
/// client is in the match also shatters (its shards fall).
#[derive(Component, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct BrokenPanes(pub Vec<BrokenPane>);

/// One broken pane: its id (the index of its static brush in the level's collision, which host and clients build alike;
/// a MAP_KIT part that is glass is its own solid, so its own brush and id), its brush's fingerprint
/// (`CollisionWorld::pane_print`: a client whose level differs leaves it alone), the host tick it broke on, and the
/// shot that broke it (where it struck and its direction: the shards fly that way).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct BrokenPane {
    pub pane: u32,
    pub print: u32,
    pub tick: u32,
    pub at: Vec3,
    pub dir: Vec3,
}

/// One range station of the map (`range_stations.ron`, DIRECTION_LOG 35) as the host runs it: who runs it, the setup,
/// the phase and clock, the tally and the best score. One replicated entity per station; every client's holo board and
/// the owner's HUD counter read it.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RangeStation(pub vetf_sim::drill::StationState);

/// A drill's target (a bot or an orb) or a grenade-yard dummy, as the host put it up. One replicated entity each,
/// changed only when it goes down, escapes or (a dummy) is hurt: every client poses it from its spawn tick and motion
/// (`vetf_sim::drill::Target::pose_at`), and a shot at it is an ordinary [`ShotClaim`] with its id as the victim.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DrillTarget(pub vetf_sim::drill::Target);

pub use vetf_sim::data::Mode as MatchMode;
pub use vetf_sim::data::{MatchSetting, MatchSettings};
pub use vetf_sim::weapon::MagCheckMode;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchPhase {
    /// Before a match: players pick loadouts, switch teams and ready up; the host starts it.
    Lobby,
    Live,
    Ended {
        /// Team deathmatch: the winning team (`None`: a draw, or a mode without teams).
        winner: Option<Team>,
        /// Free-for-all: the winning player's [`PlayerId`] (`None`: a draw, or a team mode).
        player: Option<u64>,
    },
}

/// One replicated entity per match.
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MatchState {
    /// Team deathmatch, free-for-all or the gun range. The host can change it in the lobby.
    pub mode: MatchMode,
    pub map: String,
    pub score_a: u32,
    pub score_b: u32,
    pub score_limit: u32,
    pub time_left_s: f32,
    pub phase: MatchPhase,
    /// The host's lobby name (HOST GAME), shown in the lobby.
    pub lobby_name: String,
    /// Players including the host (HOST GAME's MAX PLAYERS): half of it per team in team deathmatch.
    pub max_players: u32,
    /// What this mode switches on (status effects, regional items). Clients use it for the HUD and menus.
    pub rules: Ruleset,
    /// MAG CHECK, a match rule the host picks in the lobby (team deathmatch, free-for-all): the estimate (the
    /// default) or exact rounds, with a HUD counter. Everyone in the match plays with it. The gun range ignores
    /// it: there each player picks their own (Settings > Gameplay).
    pub mag_check: MagCheckMode,
    /// The host's simulation rate (HOST GAME's TICK RATE; every player in the match runs at it).
    pub tick_hz: u16,
    /// How many snapshots a second the host sends (its SNAPSHOT RATE, which it may change in the lobby).
    /// Clients draw other players [`vetf_sim::data::NetSpec::interpolation_delay_s`] behind them.
    pub snapshot_hz: u16,
    /// The host's lobby settings beside the score limit and MAX PLAYERS: the clock, the respawn timer, the
    /// kill refill and the loadout points (the mode's `rules.ron` values until the host changes them).
    pub settings: MatchSettings,
}

/// The raid clock ([`vetf_sim::raid_clock`]): when the running match (the raid) started and its seed. On the match
/// entity beside [`MatchState`], replicated with it (late joiners get it with the match). The host stamps it when the
/// match goes live (`server.rs` `stamp_raid_clock`); host and clients pose the map's scripted movers and evaluate its
/// environment at [`vetf_sim::raid_clock::RaidClock::at`] the current tick (`shared.rs`). Default: a raid that started
/// on tick 0 (the behaviour before the clock).
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MatchClock(pub vetf_sim::raid_clock::RaidClock);

impl MatchState {
    /// Players are split into two teams (team deathmatch).
    pub fn has_teams(&self) -> bool {
        self.mode.has_teams()
    }

    /// Whether the lobby offers `setting`: a raid has no score limit, no respawns and no kill refill.
    pub fn offers(&self, setting: MatchSetting) -> bool {
        let raid_has_none =
            matches!(setting, MatchSetting::ScoreLimit | MatchSetting::RespawnS | MatchSetting::KillRefillMags);
        setting.offered(self.mode) && !(self.settings.raid && raid_has_none)
    }

    /// The loadout points this match allows (none in the gun range): the Loadout screen and the host's check.
    pub fn gear_budget(&self) -> Option<u32> {
        self.mode.is_deathmatch().then_some(self.settings.gear_budget)
    }

    /// A lobby setting's value in its stepper's units (whole minutes, whole seconds).
    pub fn setting(&self, s: MatchSetting) -> u32 {
        match s {
            MatchSetting::ScoreLimit => self.score_limit,
            MatchSetting::TimeLimitMin => (self.settings.time_limit_s / 60.0).round() as u32,
            MatchSetting::MaxPlayers => self.max_players,
            MatchSetting::RespawnS => self.settings.respawn_s.round() as u32,
            MatchSetting::KillRefillMags => self.settings.kill_refill_mags as u32,
            MatchSetting::GearBudget => self.settings.gear_budget,
            MatchSetting::Bots => self.settings.bots as u32,
            MatchSetting::Machines => self.settings.machines as u32,
        }
    }
}

/// What a player does in the lobby. The host checks each one: only in the lobby, a team switch only to a
/// team with a free slot (and only in a mode with teams), and only the host's own player can start the
/// match or change its mode.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LobbyAction {
    Ready(bool),
    SwitchTeam,
    Start,
    /// The host's match settings: team deathmatch or free-for-all (the gun range stays the range).
    SetMode(MatchMode),
    /// The host adds a test bot (if a seat is free; in team deathmatch to the team with fewer players), or
    /// removes the last one added.
    AddBot,
    RemoveBot,
    /// The host's MAG CHECK match setting (team deathmatch and free-for-all).
    SetMagCheck(MagCheckMode),
    /// The host's SNAPSHOT RATE (snapshots a second; one `net.ron` offers at the match's tick rate).
    SetSnapshotHz(u16),
    /// The host's lobby stepper: a setting and its new value in the stepper's units. The host clamps it to
    /// `rules.ron` `lobby_settings` (MAX PLAYERS: to the mode's seats and HOST GAME's slots).
    SetSetting(MatchSetting, u32),
    /// The host's VARIANT (team deathmatch and free-for-all): Standard, SKYSHOT or LAUNCHERS. Everyone respawns for
    /// it.
    SetVariant(vetf_sim::data::Variant),
    /// The host's CIRCLE SPEED (the battle royale).
    SetCircleSpeed(vetf_sim::royale::CircleSpeed),
    /// The host's BOT SKILL (every mode with bots; ENEMIES A5): RECRUIT, REGULAR, VETERAN or ELITE.
    SetBotSkill(vetf_sim::ai::BotSkill),
    /// The campaign: the host's mission (its place in campaign order, `vetf_sim::campaign::CampaignData::in_order`).
    SetMission(u8),
    /// The campaign: the host's difficulty.
    SetDifficulty(vetf_sim::campaign::Difficulty),
}

// ---------------------------------------------------------------------------------------------- input

/// One tick of input, as sent on the wire (see [`vetf_sim::input::InputFrame`]).
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Clone, Copy, Reflect)]
pub struct PlayerInput {
    pub move_x: f32,
    pub move_y: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub buttons: u16,
    /// Reload radial pick: 1..=6, or 0.
    pub reload_slot: u8,
    /// Heal ring pick: kit slot 1..=8 and region 1..=4 (0 = none / whole body).
    pub use_item: u8,
    pub use_zone: u8,
    /// Weapon slot pick (1/2/3, the wheel, the weapon wheel): 1..=3, or 0.
    pub slot: u8,
    /// Throwable pick on a wheel (kind + 1, with the quick-throw flag), or 0.
    pub throw_pick: u8,
    /// The Melee key, pressed this tick (SCRAP CLAW's swipe).
    pub melee: bool,
    /// The frame's ability key, held (SCRAP CLAW's speed burst).
    pub ability: bool,
    /// The Switch shield key, pressed this tick.
    pub switch_shield: bool,
}

impl MapEntities for PlayerInput {
    fn map_entities<M: EntityMapper>(&mut self, _mapper: &mut M) {}
}

impl PlayerInput {
    pub fn frame(&self) -> InputFrame {
        InputFrame {
            movement: Vec2::new(self.move_x, self.move_y),
            yaw: self.yaw,
            pitch: self.pitch,
            buttons: Buttons(self.buttons),
            reload_slot: self.reload_slot,
            use_item: self.use_item,
            use_zone: self.use_zone,
            slot: self.slot,
            throw_pick: self.throw_pick,
            melee: self.melee,
            ability: self.ability,
            switch_shield: self.switch_shield,
        }
    }

    pub fn from_frame(f: &InputFrame) -> Self {
        Self {
            move_x: f.movement.x,
            move_y: f.movement.y,
            yaw: f.yaw,
            pitch: f.pitch,
            buttons: f.buttons.0,
            reload_slot: f.reload_slot,
            use_item: f.use_item,
            use_zone: f.use_zone,
            slot: f.slot,
            throw_pick: f.throw_pick,
            melee: f.melee,
            ability: f.ability,
            switch_shield: f.switch_shield,
        }
    }
}

// ---------------------------------------------------------------------------------------------- messages

/// What a player wants to spawn with (applied at the next spawn).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LoadoutChoice {
    pub weapon: String,
    /// Magazines in slot order: one to six, no gaps, each with its own ammo. Slot 1 starts in the gun, and
    /// a slot's index is its position on the reload wheel. Team deathmatch and free-for-all load the mode's
    /// count of them with slot 1's ammo ([`LoadoutChoice::shaped`]).
    pub mags: Vec<AmmoChoice>,
    /// Attachment ids, at most one per category (the magazine type among them); categories left out use the
    /// weapon's defaults.
    pub attachments: Vec<String>,
    /// The shield tank (`shield.ron`; grade 0: none). A loadout saved before the tanks brings its shield, which reads as
    /// the nearest tank.
    #[serde(default, alias = "halo")]
    pub tank: TankChoice,
    /// Agent id, picked in the gun range (cosmetic for now: agents have no abilities in this build). Team
    /// deathmatch and free-for-all have no agent pick: the host deals agents ([`PlayerAgent`]).
    pub agent: String,
    /// A second main gun (PRIMARY 2, weapon slots round), where the mode allows one (`rules.ron` `weapon_slots`).
    #[serde(default)]
    pub primary2: Option<GunChoice>,
    /// The SIDEARM (`None`: none). A loadout saved before sidearms gets the default one.
    #[serde(default = "default_sidearm")]
    pub sidearm: Option<GunChoice>,
    /// The frame: the body, with its passive and ultimate (`frames.ron` id; DIRECTION_LOG 24). Empty: the default
    /// frame (a loadout saved before frames). The host refuses an unknown or hidden one.
    #[serde(default)]
    pub frame: String,
}

/// An extra gun of a loadout (PRIMARY 2, the SIDEARM): which, and its parts (categories left out take its defaults).
/// Its magazines are the mode's count for the slot, with the loadout's ammo where the gun can load it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct GunChoice {
    pub weapon: String,
    #[serde(default)]
    pub attachments: Vec<String>,
}

impl GunChoice {
    pub fn new(weapon: &str) -> Self {
        Self { weapon: weapon.into(), attachments: Vec::new() }
    }
}

/// The sidearm a new loadout carries (`rules.ron` `default_loadout.sidearm`; a test keeps the two the same).
pub const DEFAULT_SIDEARM: &str = "fp57_wren";

/// The sidearm of a loadout saved before sidearms: the default one.
pub fn default_sidearm() -> Option<GunChoice> {
    Some(GunChoice::new(DEFAULT_SIDEARM))
}

impl LoadoutChoice {
    /// The ammo of slot 1 (the magazine that starts in the gun): a deathmatch loadout's one ammo type.
    pub fn ammo(&self) -> AmmoChoice {
        self.mags.first().copied().unwrap_or(AmmoChoice::STANDARD)
    }

    /// This loadout as team deathmatch and free-for-all take it (`rules.ron` `deathmatch_loadout`, see
    /// [`vetf_sim::data::RulesFile::fixed_loadout`]): the mode's count of magazines, all with slot 1's ammo, and a tank
    /// of a grade there is. Without such rules it is taken as it is. The host and the Loadout screen both shape a
    /// loadout this way, so a client never gets more than the picks it pays for (a mix of ammo, extra magazines).
    pub fn shaped(&self, fixed: Option<&DeathmatchLoadout>) -> LoadoutChoice {
        let Some(kit) = fixed else { return self.clone() };
        LoadoutChoice {
            mags: vec![self.ammo(); kit.mags as usize],
            tank: TankChoice::new(self.tank.grade),
            ..self.clone()
        }
    }

    /// This loadout as `mode` takes it (see [`LoadoutChoice::shaped`]), with only the weapon slots the mode carries
    /// (`rules.ron` `weapon_slots`: team deathmatch and free-for-all no PRIMARY 2).
    pub fn for_mode(&self, data: &vetf_sim::GameData, mode: MatchMode) -> LoadoutChoice {
        let mut c = self.shaped(data.rules.fixed_loadout(mode));
        let slots = data.rules.weapon_slots.get(mode);
        if !slots.primary2 {
            c.primary2 = None;
        }
        if !slots.sidearm {
            c.sidearm = None;
        }
        c
    }

    /// The extra gun of `slot` (PRIMARY 2 or the SIDEARM; `None` for the PRIMARY, which is `weapon`).
    pub fn arm(&self, slot: vetf_sim::weapon::WeaponSlot) -> Option<&GunChoice> {
        match slot {
            vetf_sim::weapon::WeaponSlot::Primary => None,
            vetf_sim::weapon::WeaponSlot::Primary2 => self.primary2.as_ref(),
            vetf_sim::weapon::WeaponSlot::Sidearm => self.sidearm.as_ref(),
        }
    }
}

/// Client -> host: a new loadout from the Loadout screen during a match, applied at the next spawn.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LoadoutUpdate {
    pub loadout: LoadoutChoice,
}

/// Client -> host, after connecting.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Hello {
    pub name: String,
    pub loadout: LoadoutChoice,
    /// [`vetf_sim::GameData::fingerprint`]: host and client must run the same gameplay numbers.
    pub data_fingerprint: u64,
}

/// Friends in the host's ship (the lobby): where a player walks or sits there, in the ship's frame (Bevy: the nose
/// down +Z, the deck at y = 0). Each client sends its own ([`ShipPoseUpdate`]); the host puts it on that player and
/// everyone draws the others walking the ship. Only meaningful while the match is in its lobby.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct ShipPose {
    /// The feet.
    pub pos: Vec3,
    /// Facing (the sim's yaw: 0 looks down -Z).
    pub yaw: f32,
    /// The seat sat in (a station of the hub's `hub.ron`), or none: standing or walking.
    pub seat: Option<u8>,
    /// Holding the practice lane's gun (one shooter at a time: the host gives it to the first who takes it).
    pub gun: bool,
}

/// Client -> host, a few times a second while the lobby is in the ship: this player's [`ShipPose`].
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ShipPoseUpdate(pub ShipPose);

/// Client -> host, after connecting (next to [`Hello`]): the player's persistent profile key. The host puts it
/// on their player as [`PlayerKey`]. Only the players of the match learn it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileHello {
    pub key: [u8; 32],
}

/// Host -> a joining client, as it connects: the rate the host simulates at. A client running at another rate
/// (it has no player: see [`client_id`]) reconnects at this one.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickRate {
    pub hz: u16,
}

/// Client -> host: one of my shots hit a player.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ShotClaim {
    /// The shooter's shot number (`WeaponState::shot_seq`).
    pub seq: u32,
    pub victim: u64,
    /// A bullet: where it hit. A shotgun shot (round 5): the shot's own direction (before the pellets' offsets,
    /// which the host derives from the shot's seed) and the first pellet's zone and point.
    pub hit: HitClaim,
    /// A shotgun shot's pellets that hit this victim, each with its zone and point; empty for a bullet. One claim
    /// per shot and victim, at most `MAX_PELLETS` pellets (one shot every ~1.2 s: about 150 bytes).
    pub pellets: Vec<PelletHit>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    Shield,
    Health,
    Kill,
}

/// Host -> shooter: a claim was accepted (hit marker, drawn on the victim where the shot hit).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct HitConfirm {
    pub victim: u64,
    pub zone: Zone,
    pub kind: HitKind,
    pub shield_broke: bool,
    /// The claim's shot number ([`ShotClaim::seq`]): the shooter finds where on the victim its shot landed.
    pub seq: u32,
    /// Where the shot hit, in the world, as the shooter claimed it ([`HitClaim::point`]).
    pub point: Vec3,
    /// How many of the shot's pellets landed on this victim, all in this one confirm (round 5); 1 for a bullet
    /// or a blast. The marker grows with it.
    pub pellets: u8,
    /// The grade of the fuel that took some of the hit ([`HitConfirm::shield_tier`]; 0: none did). The shooter's shield
    /// flash shows in its colour (how much fuel is left is not on the wire).
    pub tier: u8,
}

impl HitConfirm {
    /// The grade a confirm carries for a hit on a shield of `tier` fuel that took `absorbed` of it: the grade when the
    /// shield took some, else 0.
    pub fn shield_tier(tier: u8, absorbed: f32) -> u8 {
        if absorbed > 0.0 { tier } else { 0 }
    }
}

/// Host -> victim: you were hit (damage direction indicator).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct DamageTaken {
    pub from: Vec3,
    pub zone: Zone,
    pub shield: bool,
}

/// What killed a player: a player's shot, or something that is no player (the level, a wound). Any cause but
/// [`DeathCause::Shot`] is environmental: those who hurt the victim recently still get their assists, and the
/// kill feed names the cause ("HELPER + FALL > VICTIM").
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DeathCause {
    /// A player's shot (the killer's, or a suicide).
    #[default]
    Shot,
    /// Fall damage.
    Fall,
    /// Bled out (the last attacker still gets the kill).
    Bleed,
    /// Fell off the map.
    OutOfBounds,
    /// Fire (molotovs, later): burning is a non-player source like the rest.
    Fire,
    /// A 40 mm grenade's blast (the shooter keeps the kill of an enemy; their own or a teammate's is nobody's).
    Blast,
    /// A thrown knife or a knife slash (weapon slots round): the thrower's kill of an enemy.
    Knife,
    /// Corrosive gas (throwables round): the thrower's kill of an enemy in it, like fire.
    Gas,
    /// SCRAP CLAW's claw swipe (DIRECTION_LOG 30): the swiper's kill of an enemy.
    Claw,
    /// Caught outside the battle royale's circle (DIRECTION_LOG 40): whoever hurt them last keeps the kill.
    Circle,
    /// The link failed outside FRONTLINE's active area (DIRECTION_LOG 50), like the circle.
    LinkLost,
    /// A machine (DIRECTION_LOG 52): a HOUND's rounds or lunge, a SKITTER's discharge, a battery's burst.
    Machine,
    /// The map's environment (`vetf_sim::map_env`): steam, a surge, water over the head, a frame's seal shorting in
    /// deep water (DIRECTION_LOG 60).
    Hazard,
    /// A boss's hook, or his fist (`vetf_sim::boss`).
    Hook,
    /// The yard crane's hook, swung by a boss.
    Crane,
}

impl DeathCause {
    /// Not a player's shot: the kill feed names it.
    pub fn is_environmental(self) -> bool {
        self != DeathCause::Shot
    }

    /// The kill feed's word for it (empty for a shot).
    pub fn label(self) -> &'static str {
        match self {
            DeathCause::Shot => "",
            DeathCause::Fall => "FALL",
            DeathCause::Bleed => "BLEED",
            DeathCause::OutOfBounds => "OUT OF BOUNDS",
            DeathCause::Fire => "FIRE",
            DeathCause::Blast => "GRENADE",
            DeathCause::Knife => "LINK SPIKE",
            DeathCause::Gas => "GAS",
            DeathCause::Claw => "CLAW",
            DeathCause::Circle => "CIRCLE",
            DeathCause::LinkLost => "LINK LOST",
            DeathCause::Machine => "MACHINE",
            DeathCause::Hazard => "HAZARD",
            DeathCause::Hook => "HOOK",
            DeathCause::Crane => "CRANE",
        }
    }
}

/// Host -> everyone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KillFeed {
    /// `None` for suicides and environmental deaths without a killer (falls, the level).
    pub killer: Option<u64>,
    pub victim: u64,
    pub zone: Option<Zone>,
    /// The players credited with an assist on this kill (never the killer), the most damage first.
    pub assists: Vec<u64>,
    /// What killed them.
    pub cause: DeathCause,
    /// The killing shot came through a wall (bullet penetration, DESIGN_DELTAS 69): the line's THROUGH WALL tag.
    pub through: bool,
}

impl KillFeed {
    /// Did `me` help with this kill (an assist, not the kill itself)? Their ASSIST popup and sound.
    pub fn assisted_by(&self, me: u64) -> bool {
        self.killer != Some(me) && self.victim != me && self.assists.contains(&me)
    }
}

/// Host -> everyone: kill streak news for the kill feed, and for an announced tier the map-wide banner and
/// stinger (`rules.ron` `streaks`). Host and clients run the same data (its fingerprint is checked on join), so
/// a client finds the tier (its banner title, sounds and rewards) from the kill count.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreakNews {
    /// `player` reached a tier of `kills` in a row ("WREN: 3 STREAK", "WREN is on a 5 STREAK").
    Reached { player: u64, kills: u16 },
    /// `player`'s streak of `kills` ended: killed by `by` (`None`: no player, e.g. a fall, see `cause`).
    Ended { player: u64, by: Option<u64>, kills: u16, cause: DeathCause },
}

/// Client -> host: a range station's console menu (START with a setup, STOP, RESET; the grenade yard's dummies). The
/// host checks it: a live run is its owner's (or the host's) to stop, and a setup must fit the station.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StationRequest {
    /// The station's index in the map's list ([`RangeStation`]'s).
    pub station: u16,
    pub action: vetf_sim::drill::run::StationAction,
}

/// Client -> host: a move in the player's inventory (looting matches, `vetf_sim::inventory`). The host runs it with the
/// one rule function ([`vetf_sim::inventory::RaidInv::apply`]) and the result reaches the owner through their
/// [`PlayerInventory`]; a refusal comes back there with this `seq`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct InvRequest {
    pub seq: u32,
    pub op: vetf_sim::inventory::InvOp,
}

/// Client -> host: respawn me now (the death screen's RESPAWN, once the respawn timer is out).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RespawnRequest;

/// Client -> host: fire my ultimate (the Ultimate key, X by default). The host fires it if this life's frame has one
/// and it is fully charged ([`PlayerAbility`]); otherwise nothing happens.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UltimateRequest;

/// Host -> everyone (the host's own client draws its own): SCRAP CLAW's raised guard blocked a bullet (DIRECTION_LOG
/// 34): sparks off the claw at `at`, flying back toward `from` (where the shot came from), and a metal clang.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct GuardSpark {
    /// The player whose guard blocked it.
    pub victim: u64,
    pub at: Vec3,
    pub from: Vec3,
}

/// Host -> everyone but the shooter: draw a tracer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ShotFx {
    pub shooter: u64,
    pub origin: Vec3,
    pub end: Vec3,
    /// A shotgun shot's other pellets' ends (round 5; `end` is its first pellet's); empty for a bullet.
    pub pellets: Vec<Vec3>,
}

/// Host -> everyone (the host's own client too): smoke grenades and molotovs (item 10b). Each client flies the
/// grenades itself from the launch (the same deterministic arc as the host's; the thrower's own is in the air
/// already, predicted) and keeps the areas from the bursts, until they end on their own clocks or the host puts
/// one out.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ThrowNews {
    /// A grenade left `id.owner`'s hand.
    Thrown { id: ThrowId, launch: Launch },
    /// It went off: a smoke cloud or a fire grows from the ground point `at`.
    Burst { id: ThrowId, kind: ThrowKind, at: Vec3, team: Option<Team> },
    /// Smoke put this fire out.
    Doused { id: ThrowId },
    /// Every grenade, cloud and fire is gone (a new match).
    Clear,
    /// A thrown link spike met `victim` at `at` (its hit sound). It stands in them for `stuck_s`, while their link is
    /// cut (0: the shield stopped it), then drops and lies where it comes to rest: a [`WorldPickup`].
    KnifeHit { id: ThrowId, victim: u64, at: Vec3, stuck_s: f32 },
    /// A corrosive gas canister popped at `at` (throwables round): the cells its gas fills, as the host filled them
    /// with the level and its doors as they were then, so every client has the same gas.
    Gas { id: ThrowId, at: Vec3, team: Option<Team>, cells: vetf_sim::gas::GasCells },
}

// ---------------------------------------------------------------------------------------------- shields stay private

/// [`PlayerLoadout`] as it goes on the wire, to everyone: the tank's grade (its body shows while the hatch is open, at a
/// refill) and nothing more of it: no capacity, no weight class. How much fuel is left stays private (DIRECTION_LOG
/// 83): the owner hears their own ([`OwnShield`]). The host's own client reads the host's world, never the wire.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PublicLoadout(pub Loadout);

impl From<PlayerLoadout> for PublicLoadout {
    fn from(l: PlayerLoadout) -> Self {
        let tank = Tank { grade: l.0.tank.grade, ..Tank::NONE };
        let spares = l.0.spares.map(|t| Tank { grade: t.grade, ..Tank::NONE });
        PublicLoadout(Loadout { tank, spares, weight: WeightClass::None, ..l.0 })
    }
}

impl From<PublicLoadout> for PlayerLoadout {
    fn from(l: PublicLoadout) -> Self {
        PlayerLoadout(l.0)
    }
}

/// [`Vitals`] as they go on the wire, to everyone: health, wounds and the respawn clocks, without the shield's fuel
/// (see [`PublicLoadout`]).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PublicVitals(pub Vitals);

impl From<Vitals> for PublicVitals {
    fn from(v: Vitals) -> Self {
        PublicVitals(Vitals { shield: ShieldState::default(), ..v })
    }
}

impl From<PublicVitals> for Vitals {
    fn from(v: PublicVitals) -> Self {
        v.0
    }
}

/// Host -> its owner alone: their own tank and its fuel, which the wire leaves out of [`PlayerLoadout`] and
/// [`Vitals`] ([`PublicLoadout`], [`PublicVitals`]). Sent when it changes; the owner's client puts it back into its
/// own loadout and vitals ([`OwnShield::restore`]) before anything reads them (the HUD, the heal ring, its
/// prediction).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct OwnShield {
    pub tank: Tank,
    pub spares: [Tank; vetf_sim::shield::CELLS - 1],
    pub weight: WeightClass,
    pub state: ShieldState,
}

impl OwnShield {
    /// A player's own shield, from the host's loadout and vitals.
    pub fn of(l: &Loadout, v: &Vitals) -> Self {
        OwnShield { tank: l.tank, spares: l.spares, weight: l.weight, state: v.shield }
    }

    /// Whether the owner's loadout and vitals (as the wire left them, or already put back) differ from it.
    pub fn differs(&self, l: &Loadout, v: &Vitals) -> (bool, bool) {
        (l.tank != self.tank || l.spares != self.spares || l.weight != self.weight, v.shield != self.state)
    }

    /// Put it back into the owner's loadout and vitals. Only what differs is written; whether each one changed.
    pub fn restore(&self, l: &mut Loadout, v: &mut Vitals) -> (bool, bool) {
        let (loadout, vitals) = self.differs(l, v);
        if loadout {
            (l.tank, l.spares, l.weight) = (self.tank, self.spares, self.weight);
        }
        if vitals {
            v.shield = self.state;
        }
        (loadout, vitals)
    }
}

// ---------------------------------------------------------------------------------------------- the SCAN

/// Client -> host: whether my SCAN may run now (DIRECTION_LOG 42): with SCAN: AUTO (the default) while I play, with
/// SCAN: HOLD KEY while the Scan key is held; never under a screen or paused. Sent when it changes. The host runs the
/// dwell, the cone and the line of sight (`vetf_sim::scan`) and decides when a scan completes.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanArm {
    pub armed: bool,
}

/// Host -> the scanner alone: their scan's progress for the HUD (the ring filling round the crosshair, the cooldown),
/// sent when it moves on a step ([`vetf_sim::scan::ScanState::progress`]).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanProgress(pub vetf_sim::scan::ScanProgress);

/// Host -> the scanner alone: a scan completed on player `target`: their shield tank, its fuel and weight class, shown
/// for `frames.ron` `scan.show_s`. Nobody else gets it: no client learns another's shield unless it scanned them.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ScanResult {
    pub target: u64,
    pub readout: vetf_sim::scan::ScanReadout,
}

/// Host -> the player scanned (when the scanner's scan warns, `frames.ron` `scan_warns`): SCANNED, from `from` (the
/// scanner's eye), shown for `scan.warn_s`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ScanWarn {
    pub from: Vec3,
}

// ---------------------------------------------------------------------------------------------- channels

/// Reliable, ordered: hello, kill feed, hit confirms, respawn requests, life recaps and the scan's messages.
pub struct ReliableChannel;
/// Reliable, unordered: shot claims (each one matters, order does not).
pub struct ClaimChannel;
/// Unreliable: cosmetic effects.
pub struct FxChannel;
/// Unreliable, newest only: the players' poses in the host's ship.
pub struct PoseChannel;

// ---------------------------------------------------------------------------------------------- rollback / interpolation

fn move_should_rollback(confirmed: &PlayerMove, predicted: &PlayerMove) -> bool {
    !confirmed.0.approx_eq(&predicted.0)
}

/// Every weapon field that decides when the next shot goes off, or where it can go: the raise from a sprint and a
/// trigger pull waiting on it decide whether a shot fires at all, and the bloom sets its random cone. All of them
/// follow from inputs and movement, so they agree unless an input differed.
fn weapon_should_rollback(confirmed: &PlayerWeapon, predicted: &PlayerWeapon) -> bool {
    let (a, b) = (&confirmed.0, &predicted.0);
    a.rounds != b.rounds
        || a.loaded != b.loaded
        || a.action != b.action
        || a.fire_mode != b.fire_mode
        || a.shot_seq != b.shot_seq
        || a.cooldown != b.cooldown
        || a.sprint_lock != b.sprint_lock
        || a.fire_queued != b.fire_queued
        || a.laser_on != b.laser_on
        || a.sway_tick != b.sway_tick
        || a.slot != b.slot
        || a.last_slot != b.last_slot
        || a.stowed != b.stowed
        || (a.ads - b.ads).abs() > 0.05
        || (a.bloom_deg - b.bloom_deg).abs() > 0.05
}

fn items_should_rollback(confirmed: &PlayerItems, predicted: &PlayerItems) -> bool {
    confirmed != predicted
}

fn lerp_move(start: PlayerMove, end: PlayerMove, t: f32) -> PlayerMove {
    let mut m = if t < 0.5 { start.0 } else { end.0 };
    m.pos = start.0.pos.lerp(end.0.pos, t);
    m.vel = start.0.vel.lerp(end.0.vel, t);
    m.eye = start.0.eye + (end.0.eye - start.0.eye) * t;
    PlayerMove(m)
}

fn lerp_look(start: PlayerLook, end: PlayerLook, t: f32) -> PlayerLook {
    use std::f32::consts::{PI, TAU};
    let d = (end.yaw - start.yaw + PI).rem_euclid(TAU) - PI;
    PlayerLook { yaw: start.yaw + d * t, pitch: start.pitch + (end.pitch - start.pitch) * t }
}

// ---------------------------------------------------------------------------------------------- plugin

/// The shared protocol. Add after lightyear's `ClientPlugins` / `ServerPlugins`.
pub struct ProtocolPlugin {
    pub input_redundancy: u16,
}

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputPlugin::<PlayerInput> {
            config: InputConfig { lag_compensation: true, packet_redundancy: self.input_redundancy, ..default() },
        });

        app.component::<PlayerId>().replicate();
        app.component::<PlayerInfo>().replicate();
        app.component::<PlayerMove>()
            .replicate()
            .predict()
            .with_rollback_condition(move_should_rollback)
            .add_interpolation_with(lerp_move);
        app.component::<PlayerLook>().replicate().add_interpolation_with(lerp_look);
        app.component::<PlayerWeapon>().replicate().predict().with_rollback_condition(weapon_should_rollback);
        app.component::<PlayerItems>().replicate().predict().with_rollback_condition(items_should_rollback);
        // Without the shield fuel on the wire (DIRECTION_LOG 83): only the owner hears theirs ([`OwnShield`]).
        app.component::<PlayerLoadout>().replicate_as::<PublicLoadout>();
        app.component::<Vitals>().replicate_as::<PublicVitals>();
        app.component::<Score>().replicate();
        app.component::<PlayerNet>().replicate();
        app.component::<PlayerAgent>().replicate();
        app.component::<PlayerAbility>().replicate();
        app.component::<MatchState>().replicate();
        app.component::<MatchClock>().replicate();
        app.component::<PlayerKey>().replicate();
        app.component::<WorldPickup>().replicate();
        app.component::<LevelDoor>().replicate();
        app.component::<BrokenPanes>().replicate();
        app.component::<ShipPose>().replicate();
        app.component::<RangeStation>().replicate();
        app.component::<DrillTarget>().replicate();
        app.component::<PlayerInventory>().replicate();
        app.component::<WorldItem>().replicate();
        app.component::<WorldContainer>().replicate();
        app.component::<crate::royale::RoyaleState>().replicate();
        app.component::<crate::royale::RoyaleSeat>().replicate();
        app.component::<crate::frontline::FrontlineState>().replicate();
        app.component::<crate::campaign::CampaignState>().replicate();

        app.add_channel::<ReliableChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.add_channel::<ClaimChannel>(ChannelSettings {
            mode: ChannelMode::UnorderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::ClientToServer);
        app.add_channel::<FxChannel>(ChannelSettings { mode: ChannelMode::UnorderedUnreliable, ..default() })
            .add_direction(NetworkDirection::ServerToClient);
        app.add_channel::<PoseChannel>(ChannelSettings { mode: ChannelMode::SequencedUnreliable, ..default() })
            .add_direction(NetworkDirection::ClientToServer);

        // One direction per message type (in host mode both ends share one receiver per type).
        app.register_message::<Hello>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<LoadoutUpdate>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<KitOffer>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<LobbyAction>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<ShotClaim>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<RespawnRequest>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<UltimateRequest>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<TickRate>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<HitConfirm>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<DamageTaken>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<KillFeed>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<StreakNews>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<ShotFx>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<GuardSpark>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<ThrowNews>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<crate::recap::LifeRecap>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<ProfileHello>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<ShipPoseUpdate>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<StationRequest>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<InvRequest>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<ScanArm>().add_direction(NetworkDirection::ClientToServer);
        app.register_message::<ScanProgress>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<ScanResult>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<ScanWarn>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<OwnShield>().add_direction(NetworkDirection::ServerToClient);
        app.register_message::<crate::royale::LandingPick>().add_direction(NetworkDirection::ClientToServer);
        // The machines (DIRECTION_LOG 52: HOUND and SKITTER), their components and news: `machines.rs`.
        crate::machines::register(app);
        crate::boss::register(app);
        // The loot scanner (DIRECTION_LOG 89): `loot_scan.rs`.
        crate::loot_scan::register(app);
        // What bots say (AI_REWORK 6): `bots.rs`.
        crate::bots::register(app);
        // Extraction raids on the code-built maps (the switch log, the extracts' counters, the seats): `raid.rs`.
        crate::raid::register(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::GameData;

    /// Wire types must survive lightyear's serializer: postcard (lightyear_serde), which unlike RON is not
    /// self-describing, so a `skip_serializing_if` reachable from a networked type fails here as it would on
    /// the wire. Returns the bytes.
    fn roundtrip<T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug>(v: &T) -> Vec<u8> {
        let bytes = postcard::to_allocvec(v).unwrap();
        let back: T = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(&back, v);
        bytes
    }

    /// The raid clock goes over the wire as it is: late joiners pose the map as everyone else.
    #[test]
    fn the_raid_clock_survives_the_wire() {
        for c in [MatchClock::default(), MatchClock(vetf_sim::raid_clock::RaidClock::start(123_456, 0xfeed))] {
            roundtrip(&c);
        }
    }

    /// The seal (the map environment's per-player state) rides in the replicated move; a hazard death in the feed.
    #[test]
    fn the_seal_and_a_hazard_death_survive_the_wire() {
        let mut m = MoveState::spawn(Vec3::new(1.0, 2.0, 3.0), 1.5);
        m.seal_spent_s = 6.25;
        let bytes = postcard::to_allocvec(&PlayerMove(m)).unwrap();
        let back: PlayerMove = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back.0.seal_spent_s, 6.25);
        assert_eq!(back.0, m);
        roundtrip(&DeathCause::Hazard);
        assert_eq!(DeathCause::Hazard.label(), "HAZARD");
        assert!(DeathCause::Hazard.is_environmental());
    }

    /// The round trip above catches what RON lets through: an optional field skipped when empty decodes in
    /// RON, but not from postcard's bytes.
    #[test]
    fn the_wire_format_is_not_self_describing() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Skips {
            a: u8,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            b: Option<u8>,
            c: u8,
        }
        let v = Skips { a: 1, b: None, c: 2 };
        assert_eq!(ron::from_str::<Skips>(&ron::to_string(&v).unwrap()).unwrap(), v, "RON hides the hazard");
        let bytes = postcard::to_allocvec(&v).unwrap();
        assert_ne!(postcard::from_bytes::<Skips>(&bytes).ok(), Some(v), "postcard does not");
    }

    /// The ship's poses survive the wire: walking (no seat) and seated, and the update that carries one.
    #[test]
    fn ship_poses_roundtrip() {
        let walking = ShipPose { pos: Vec3::new(0.5, 0.0, -20.6), yaw: 3.1, seat: None, gun: false };
        let seated = ShipPose { pos: Vec3::new(0.0, 0.0, -2.55), yaw: 0.0, seat: Some(0), gun: false };
        roundtrip(&walking);
        roundtrip(&seated);
        let bytes = roundtrip(&ShipPoseUpdate(seated));
        assert!(bytes.len() <= 20, "a pose is small: {} bytes", bytes.len());
        assert_ne!(roundtrip(&walking), roundtrip(&ShipPose { seat: Some(0), ..walking }), "the seat is on the wire");
        assert_ne!(roundtrip(&walking), roundtrip(&ShipPose { gun: true, ..walking }), "the lane's shooter too");
        assert_eq!((ShipPose::default().seat, ShipPose::default().gun), (None, false));
    }

    #[test]
    fn components_and_messages_roundtrip() {
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Range);
        let ws = WeaponState::new(&d, &loadout.weapon);
        let ms = MoveState::spawn(Vec3::new(1.0, 2.0, 3.0), 1.6);
        roundtrip(&PlayerMove(ms));
        // a gun coming up from a sprint with a trigger pull waiting
        roundtrip(&PlayerWeapon(WeaponState { sprint_lock: 9, fire_queued: true, ..ws.clone() }));
        // the laser switched off (D2): everyone sees it is off
        let off = PlayerWeapon(WeaponState { laser_on: false, ..ws.clone() });
        roundtrip(&off);
        assert!(ws.laser_on, "the laser starts on");
        roundtrip(&PlayerWeapon(ws));
        roundtrip(&PlayerItems(ItemState::new(&loadout.kit)));
        roundtrip(&PlayerLoadout(loadout.clone()));
        roundtrip(&Vitals {
            health: Health::new(d.armor.zone_hp),
            shield: ShieldState::full(&loadout.tank),
            wounds: Wounds::default(),
            respawn_s: 0.0,
            protected_s: 1.5,
            awaiting_respawn: false,
        });
        roundtrip(&Vitals {
            health: Health::new(d.armor.zone_hp),
            shield: ShieldState::full(&loadout.tank),
            wounds: Wounds::default(),
            respawn_s: -2.5,
            protected_s: 0.0,
            awaiting_respawn: true,
        });
        roundtrip(&RespawnRequest);
        roundtrip(&ShotClaim {
            seq: 7,
            victim: 42,
            hit: HitClaim {
                origin: Vec3::ONE,
                dir: Vec3::NEG_Z,
                view_tick: 120.5,
                zone: Zone::Head,
                point: Vec3::new(0.0, 1.6, -10.0),
            },
            pellets: vec![],
        });
        // A shotgun's claim: the shot's own direction and each pellet that hit (round 5).
        let pellets: Vec<PelletHit> = (0..vetf_sim::data::MAX_PELLETS)
            .map(|i| PelletHit { pellet: i, zone: Zone::ALL[i as usize % 4], point: Vec3::new(i as f32, 1.2, -6.5) })
            .collect();
        let claim = ShotClaim {
            seq: 9,
            victim: 42,
            hit: HitClaim {
                origin: Vec3::ONE,
                dir: Vec3::NEG_Z,
                view_tick: 120.5,
                zone: Zone::Torso,
                point: Vec3::new(0.0, 1.2, -6.5),
            },
            pellets,
        };
        let bytes = roundtrip(&claim).len();
        assert!(bytes < 400, "a full shotgun claim stays small: {bytes} bytes");
        roundtrip(&ShotFx { shooter: 7, origin: Vec3::ONE, end: Vec3::NEG_Z, pellets: vec![] });
        roundtrip(&ShotFx {
            shooter: 7,
            origin: Vec3::ONE,
            end: Vec3::NEG_Z,
            pellets: vec![Vec3::X, Vec3::Y, Vec3::Z],
        });
        let choice = LoadoutChoice {
            weapon: "ar7_mako".into(),
            mags: vec![AmmoChoice::STANDARD, AmmoChoice { kind: vetf_sim::data::AmmoKind::ArmorPiercing, tier: 2 }],
            attachments: vec!["optic_holo".into()],
            tank: TankChoice::new(d.rules.default_loadout.tank),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: "rearview".into(),
        };
        roundtrip(&Hello { name: "KESTREL_YOU".into(), loadout: choice.clone(), data_fingerprint: d.fingerprint });
        roundtrip(&LoadoutUpdate { loadout: choice });
        roundtrip(&KillFeed {
            killer: Some(1),
            victim: 2,
            zone: Some(Zone::Head),
            assists: vec![3, 9],
            cause: DeathCause::Shot,
            through: true,
        });
        roundtrip(&KillFeed {
            killer: None,
            victim: 2,
            zone: None,
            assists: vec![],
            cause: DeathCause::OutOfBounds,
            through: false,
        });
        roundtrip(&KillFeed {
            killer: None,
            victim: 2,
            zone: Some(Zone::Legs),
            assists: vec![4],
            cause: DeathCause::Fall,
            through: false,
        });
        roundtrip(&KillFeed {
            killer: Some(5),
            victim: 2,
            zone: None,
            assists: vec![],
            cause: DeathCause::Bleed,
            through: false,
        });
        roundtrip(&KillFeed {
            killer: None,
            victim: 2,
            zone: None,
            assists: vec![6],
            cause: DeathCause::Fire,
            through: false,
        });
        roundtrip(&Score { kills: 7, deaths: 2, assists: 4, streak: 5 });
        roundtrip(&StreakNews::Reached { player: 3, kills: 5 });
        roundtrip(&StreakNews::Ended { player: 3, by: Some(9), kills: 7, cause: DeathCause::Shot });
        roundtrip(&StreakNews::Ended { player: 3, by: None, kills: 4, cause: DeathCause::Fall });
        // A hit confirm carries the shot number and where it hit, for the marker on the victim.
        for kind in [HitKind::Shield, HitKind::Health, HitKind::Kill] {
            roundtrip(&HitConfirm {
                victim: 42,
                zone: Zone::Arms,
                kind,
                shield_broke: kind == HitKind::Shield,
                seq: 7,
                point: Vec3::new(-3.5, 1.42, -18.25),
                pellets: if kind == HitKind::Kill { 6 } else { 1 },
                tier: if kind == HitKind::Health { 0 } else { 3 },
            });
        }
        // The shield flash's tier: the part's, only when its shield took some of the hit.
        assert_eq!((HitConfirm::shield_tier(3, 12.0), HitConfirm::shield_tier(3, 0.0)), (3, 0));
        roundtrip(&MatchState {
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            score_a: 3,
            score_b: 4,
            score_limit: 50,
            time_left_s: 12.5,
            phase: MatchPhase::Ended { winner: None, player: None },
            lobby_name: "ASH'S GAME".into(),
            max_players: 10,
            rules: d.rules.rulesets.tdm,
            mag_check: Default::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: d.rules.tdm.settings(),
        });
        roundtrip(&TickRate { hz: 120 });
        // The lobby: its phase, READY and the actions players send.
        roundtrip(&MatchPhase::Lobby);
        roundtrip(&PlayerNet { ping_ms: 48, ready: true });
        for action in [
            LobbyAction::Ready(true),
            LobbyAction::Ready(false),
            LobbyAction::SwitchTeam,
            LobbyAction::Start,
            LobbyAction::SetMode(MatchMode::Ffa),
            LobbyAction::SetMode(MatchMode::Tdm),
            LobbyAction::AddBot,
            LobbyAction::RemoveBot,
            LobbyAction::SetMagCheck(MagCheckMode::Exact),
            LobbyAction::SetVariant(vetf_sim::data::Variant::Skyshot),
            LobbyAction::SetVariant(vetf_sim::data::Variant::Launchers),
            LobbyAction::SetMagCheck(MagCheckMode::Estimate),
            LobbyAction::SetSnapshotHz(120),
            LobbyAction::SetBotSkill(vetf_sim::ai::BotSkill::Recruit),
            LobbyAction::SetBotSkill(vetf_sim::ai::BotSkill::Elite),
            LobbyAction::SetMission(0),
            LobbyAction::SetDifficulty(vetf_sim::campaign::Difficulty::Iron),
        ] {
            roundtrip(&action);
        }
    }

    /// Item C: the host's lobby settings ride on the match state to every player, and each stepper's request
    /// survives the wire; a match the host has not touched carries the mode's `rules.ron` values.
    #[test]
    fn the_lobby_match_settings_roundtrip() {
        let d = GameData::embedded();
        let base = MatchState {
            mode: MatchMode::Ffa,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: d.rules.ffa.score_limit,
            time_left_s: d.rules.ffa.time_limit_s,
            phase: MatchPhase::Lobby,
            lobby_name: "ASH'S GAME".into(),
            max_players: 8,
            rules: d.rules.rulesets.ffa,
            mag_check: MagCheckMode::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: d.rules.ffa.settings(),
        };
        assert_eq!(
            (base.settings.time_limit_s, base.settings.respawn_s, base.settings.kill_refill_mags),
            (d.rules.ffa.time_limit_s, d.rules.ffa.respawn_s, d.rules.ffa.kill_refill_mags)
        );
        assert_eq!(base.gear_budget(), Some(d.rules.ffa.gear_budget));
        let edited = MatchState {
            score_limit: 40,
            max_players: 6,
            settings: MatchSettings {
                time_limit_s: 900.0,
                respawn_s: 7.0,
                kill_refill_mags: 2,
                gear_budget: 12,
                variant: vetf_sim::data::Variant::Skyshot,
                circle_speed: vetf_sim::royale::CircleSpeed::Fast,
                bots: 5,
                bot_skill: vetf_sim::ai::BotSkill::Veteran,
                machines: 3,
                campaign: vetf_sim::campaign::CampaignPick {
                    mission: 2,
                    difficulty: vetf_sim::campaign::Difficulty::Hard,
                },
                raid: true,
            },
            ..base.clone()
        };
        let bytes = roundtrip(&edited);
        let back: MatchState = postcard::from_bytes(&bytes).unwrap();
        let read = MatchSetting::ALL.map(|s| back.setting(s));
        assert_eq!(
            read,
            [40, 15, 6, 7, 2, 12, 5, 3],
            "score, minutes, players, seconds, magazines, points, bots, machines"
        );
        assert!(back.settings.raid && !base.settings.raid);
        assert_eq!(back.settings.circle_speed, vetf_sim::royale::CircleSpeed::Fast);
        assert_eq!(back.settings.bot_skill, vetf_sim::ai::BotSkill::Veteran);
        assert_eq!(base.settings.bot_skill, vetf_sim::ai::BotSkill::Regular, "REGULAR unless the host picks another");
        assert_ne!(bytes, roundtrip(&base));
        assert_eq!(MatchState { mode: MatchMode::Range, ..edited }.gear_budget(), None, "the range has no points");
        for s in MatchSetting::ALL {
            roundtrip(&s);
            roundtrip(&LobbyAction::SetSetting(s, 12));
        }
        assert_ne!(
            roundtrip(&LobbyAction::SetSetting(MatchSetting::ScoreLimit, 5)),
            roundtrip(&LobbyAction::SetSetting(MatchSetting::GearBudget, 5))
        );
    }

    /// Free-for-all: the mode, its rules and limits, and a winning player survive the wire.
    #[test]
    fn free_for_all_match_state_roundtrips() {
        let d = GameData::embedded();
        let ffa = MatchState {
            mode: MatchMode::Ffa,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: d.rules.ffa.score_limit,
            time_left_s: d.rules.ffa.time_limit_s,
            phase: MatchPhase::Ended { winner: None, player: Some(0x5eed_0001) },
            lobby_name: "ASH'S GAME".into(),
            max_players: d.rules.ffa.max_players,
            rules: d.rules.rulesets.ffa,
            mag_check: MagCheckMode::Exact,
            tick_hz: 60,
            snapshot_hz: 30,
            settings: d.rules.ffa.settings(),
        };
        roundtrip(&ffa);
        assert!(!ffa.has_teams());
        for mode in MatchMode::ALL {
            roundtrip(&mode);
            roundtrip(&MatchState { mode, phase: MatchPhase::Live, ..ffa.clone() });
        }
        roundtrip(&MatchPhase::Ended { winner: Some(Team::B), player: None });
        // A player without a team (free-for-all and the range) roundtrips too.
        roundtrip(&PlayerInfo { name: "LARK".into(), team: None, bot: false });
        // A test bot is marked as one.
        roundtrip(&PlayerInfo { name: "BOT 1".into(), team: Some(Team::B), bot: true });
        // The bytes the wire carries: the mode is its own variant, so a free-for-all never decodes as team
        // deathmatch.
        assert_ne!(roundtrip(&MatchMode::Ffa), roundtrip(&MatchMode::Tdm));
    }

    /// MAG CHECK is a match rule: it rides on the match state to every player, and the host's change survives the
    /// wire. A match the host has not touched plays with the estimate.
    #[test]
    fn the_mag_check_match_setting_roundtrips() {
        let d = GameData::embedded();
        let base = MatchState {
            mode: MatchMode::Tdm,
            map: "showhome".into(),
            score_a: 0,
            score_b: 0,
            score_limit: 50,
            time_left_s: 600.0,
            phase: MatchPhase::Lobby,
            lobby_name: "ASH'S GAME".into(),
            max_players: 10,
            rules: d.rules.rulesets.tdm,
            mag_check: MagCheckMode::default(),
            tick_hz: 120,
            snapshot_hz: 60,
            settings: d.rules.tdm.settings(),
        };
        assert_eq!(base.mag_check, MagCheckMode::Estimate, "the estimate is the default");
        for mode in [MatchMode::Tdm, MatchMode::Ffa] {
            for mag_check in MagCheckMode::ALL {
                let m = MatchState { mode, mag_check, ..base.clone() };
                let bytes = roundtrip(&m);
                let back: MatchState = postcard::from_bytes(&bytes).unwrap();
                assert_eq!(back.mag_check, mag_check, "{mode:?}");
                roundtrip(&LobbyAction::SetMagCheck(mag_check));
            }
        }
        assert_ne!(
            roundtrip(&MatchState { mag_check: MagCheckMode::Exact, ..base.clone() }),
            roundtrip(&base),
            "EXACT never decodes as ESTIMATE"
        );
    }

    /// The Loadout screen's output: six ordered magazines with mixed ammo, a tank and
    /// the agent survive the wire (postcard, as lightyear sends them).
    #[test]
    fn loadout_choice_with_six_mags_and_a_tank_roundtrips() {
        use vetf_sim::data::AmmoKind;
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let choice = LoadoutChoice {
            weapon: "sk9_skink".into(),
            mags: vec![ap(2), AmmoChoice::STANDARD, AmmoChoice { kind: AmmoKind::Rip, tier: 3 }, ap(1), ap(3), ap(2)],
            attachments: vec!["optic_reddot".into(), "skink_mag_60".into(), "laser".into()],
            tank: TankChoice::new(3),
            agent: "solace".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        roundtrip(&LoadoutUpdate { loadout: choice.clone() });
        let bytes = roundtrip(&choice);
        let back: LoadoutChoice = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back.mags.len(), 6);
        assert_eq!(back.mags[2], AmmoChoice { kind: AmmoKind::Rip, tier: 3 }, "slot order is kept");
        assert_eq!(back.tank.grade, 3, "the tank, as picked");
        assert_eq!(protocol_id() ^ 0x5641_4c5f_4554_4600, PROTOCOL_VERSION);
    }

    /// Every mode (team deathmatch, free-for-all and, since 2026-10-12, the gun range): whatever a client asks for
    /// (a tank past the best, a mix of ammo, fewer magazines) is shaped to the picks it pays for: one of the four
    /// tanks, and the mode's count of magazines with slot 1's ammo.
    #[test]
    fn deathmatch_loadouts_keep_one_tank_and_one_ammo_type() {
        use vetf_sim::data::AmmoKind;
        let d = GameData::embedded();
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let rich = LoadoutChoice {
            weapon: "sk9_skink".into(),
            mags: vec![ap(3), AmmoChoice::STANDARD, AmmoChoice { kind: AmmoKind::Rip, tier: 1 }, ap(1), ap(2), ap(2)],
            attachments: vec!["optic_reddot".into(), "skink_mag_60".into()],
            tank: TankChoice::new(3),
            agent: "solace".into(),
            primary2: None,
            sidearm: None,
            frame: "rearview".into(),
        };
        for mode in MatchMode::ALL {
            let kit = d.rules.fixed_loadout(mode).unwrap();
            let s = rich.for_mode(&d, mode);
            assert_eq!(s.mags, vec![ap(3); kit.mags as usize], "{mode:?}: slot 1's ammo in all six magazines");
            assert_eq!(s.mags.len(), 6);
            assert_eq!(s.tank, TankChoice::new(3), "{mode:?}: the tank it picked");
            let past = LoadoutChoice { tank: TankChoice { grade: 9 }, ..rich.clone() };
            assert_eq!(past.for_mode(&d, mode).tank.grade, vetf_sim::shield::GRADES, "{mode:?}: no tank past the best");
            assert_eq!((&s.weapon, &s.attachments), (&rich.weapon, &rich.attachments), "the gun stays free");
            assert_eq!(s.frame, rich.frame, "{mode:?}: the frame is the player's own pick");
            assert_eq!(s.for_mode(&d, mode), s, "shaping twice changes nothing");
            roundtrip(&LoadoutUpdate { loadout: s });
        }
        let none = LoadoutChoice { mags: vec![], ..rich.clone() };
        assert_eq!(none.ammo(), AmmoChoice::STANDARD);
        assert!(none.for_mode(&d, MatchMode::Tdm).mags.iter().all(|m| *m == AmmoChoice::STANDARD));
    }

    /// The host deals agents: an id, or none in the lobby.
    #[test]
    fn the_dealt_agent_roundtrips() {
        roundtrip(&PlayerAgent(Some("solace".into())));
        roundtrip(&PlayerAgent(None));
        assert_eq!(PlayerAgent::default(), PlayerAgent(None));
        assert_eq!(
            PROTOCOL_VERSION, 62,
            "agent + deathmatch picks 6, no ADS MOVE 7, death screen 8, test bots (bot mark, ADD/REMOVE BOT) 9,              recap per opponent life + kills, assists 10, MAG CHECK match setting 11, kill feed cause 12,              kill streaks (Score::streak, StreakNews) 13, smoke and molotovs (ThrowNews, throw keys, the hand) 14,              tick and snapshot rates as host settings (TickRate, MatchState rates, SetSnapshotHz, rate in the id) 15,              lobby match settings (MatchState::settings, SetSetting) 16,              streak bounty speed (Wounds::bounty_speed) 17,              laser on / off (WeaponState::laser_on, WeaponLoadout laser, Buttons::LASER) 18,              Warden hip sway (WeaponState::sway_tick) 20,              SKYSHOT variant (MatchSettings::variant, LobbyAction::SetVariant) 21,              40 mm grenades and the UGL (ItemState::gl, WeaponLoadout::ugl_rounds, ThrowKind::Grenade,              ThrowStyle::Launched, Buttons::UGL, DeathCause::Blast) 22,              LAUNCHERS variant (Variant::Launchers) 23,              the streak's hand grenade (ThrowKit::grenade, Buttons::THROW_GRENADE) 24,              round 5 guns (ModTotals::cone, pellet claims, the pump and the shell reload) 25,              profile keys for friends (ProfileHello, PlayerKey) 26,              weapon slots, the knife and F to interact (Loadout primary2 / sidearm, WeaponState slot / stowed /              Holstering, InputFrame slot / throw_pick, ThrowKind::Knife, ThrowKit::knife, LoadoutChoice arms,              WorldPickup, LevelDoor, ThrowNews::KnifeHit, DeathCause::Knife) 27,              the kill feed's through-wall tag (KillFeed::through) 28,              frames (LoadoutChoice::frame, Loadout::frame, PlayerAbility, UltimateRequest) 29,              the EMP and the corrosive gas (ThrowKind::Emp / Gas, ThrowKit::emp / gas, Wounds::emp_s / emp_power,              ThrowNews::Gas, DeathCause::Gas) 30,              friends walking the host's ship (ShipPose, ShipPoseUpdate, PoseChannel) 31,              keys and locked roll-up doors (PickupKind::Key, ItemState::keys) 32,              the ship's practice lane (ShipPose::gun) 33,              SCRAP CLAW's claw (ItemState::claw, InputFrame / PlayerInput melee, DeathCause::Claw) 34,              SCRAP CLAW melee only: energy, burst and guard (ClawState spent / refill_wait / burst / guard /              guard_rest / blocks / spent_out, InputFrame / PlayerInput ability, GuardSpark) 35,              the range modes (RangeStation, DrillTarget, StationRequest) 36,              the range consoles (StationAction::Configure) 37,              the inventory and world loot (PlayerInventory, WorldItem, WorldContainer, InvRequest) 38,              no halo above players: the shield flash's tier (HitConfirm::tier), and the SCAN (ScanArm, ScanProgress,              ScanResult, ScanWarn), no shields on the wire (PublicLoadout, PublicVitals, OwnShield) 39,              halo cores and in-raid gear (HaloSpec::cores, no core type; HaloChoice cores; InvOp Unsocket / Fit;              Port without HALO; RaidInv::cores; LootItem::Core) 40,              the battle royale (Mode::Br, RoyaleState, RoyaleSeat, LandingPick, DeathCause::Circle,              MatchSettings circle_speed / bots, MatchSetting::Bots, LobbyAction::SetCircleSpeed) 41,              no magazines in the battle royale: loose rounds (WeaponLoadout::loose_rounds, RaidInv::loose_rounds) 42,              FRONTLINE (Mode::Frontline, FrontlineState, DeathCause::LinkLost) 43,              BOT SKILL (MatchSettings::bot_skill, LobbyAction::SetBotSkill) and the machines (MatchSettings::machines,              MatchSetting::Machines, DeathCause::Machine) 44;              44 also carries the containers' moving parts (WorldContainer::parts_open), shipped in the same              build, and what bots say (bots::BotCallout, server to clients in earshot);              45 the raid clock (MatchClock), 46 the map environment (DeathCause::Hazard, MoveState::seal_spent_s),              47 extraction raids (raid::RaidState, RaidSeat, FrameUpgrades),              48 breakable glass (BrokenPanes),              49 the campaign (Mode::Campaign, CampaignState, MatchSettings::campaign, LobbyAction::SetMission /              SetDifficulty, Wounds::carry_speed),              50 raids from the menu (MatchSettings::raid),              51 what a raid brings home (PlayerInventory::haul), \
             52 ship materials (ItemKind::Material), 53 the liquid shield (Vitals::shield, LoadoutChoice::tank, tank items, no halo sockets), \
             54 the harbour boss and his crew (Team::C, BossShow, causes Hook and Crane), \
             55 the link spike (ThrowNews::KnifeHit stuck_s, GroundItem::tip), \
             56 the worn backpack everyone sees (Loadout::pack), \
             57 the loot scanner (loot_scan: LootScanAsk, LootScanFound, LootNear, LootScanHeard; WorldContainer::boxes, \
             ContainerView::of), \
             58 the player's own gear in a raid (KitOffer, PlayerInventory::own, Haul::kit), \
             59 parts off a gun (InvOp::TakeOff), \
             62 spare shields and raid repairs (Loadout spares / raid / durability, ShieldState on / off, \
             OwnShield::spares, Health::full, ItemState::switch, InputFrame / PlayerInput switch_shield, Port::Shield2 / \
             Shield3)"
        );
    }

    /// A container with moving parts (DIRECTION_LOG 53) survives the wire with every part's state, and its parts cost
    /// next to nothing: a few bytes in a container's one replicated component, sent when a part opens or shuts.
    #[test]
    fn the_containers_parts_roundtrip_and_are_small() {
        use vetf_sim::inventory::world::ContainerLook;
        let locker = |parts_open| WorldContainer {
            id: 41,
            name: "LOCKER".into(),
            tier: None,
            look: ContainerLook::Crate,
            prop: Some("filing_cabinet".into()),
            pos: Vec3::new(30.0, 3.3, -4.7),
            yaw: 1.57,
            empty: false,
            parts_open,
            boxes: vec![],
        };
        let shut = roundtrip(&locker(0)).len();
        let mut widest = 0;
        for open in [0b1, 0b1010, 0xFFFF_FFFF, 1 << 31] {
            let n = roundtrip(&locker(open)).len();
            widest = widest.max(n);
        }
        assert!(widest - shut <= 4, "the parts' state is a varint: {shut} shut, {widest} at most");
        assert!(widest < 64, "a container is small on the wire: {widest} bytes");
        // a map's worth of containers (a hundred), every part of every one moved once a second, at 10 players
        let per_s = 100.0 * widest as f64 * 10.0;
        assert!(per_s * 8.0 / 1e6 < 0.5, "{per_s} B/s");
    }

    /// The inventory and the world's loot (DIRECTION_LOG 40): a player's inventory with a container open, a loose item, a
    /// container as everyone sees it and every inventory move survive the wire; an inventory is small (no `skip_*`).
    #[test]
    fn the_inventory_and_world_loot_roundtrip() {
        use vetf_sim::inventory::world::{ContainerLook, LooseItem, LootSource, Search, roll_source};
        use vetf_sim::inventory::{GridRef, InvOp, Item, ItemKind, Place, Port, RaidInv, Refusal, UidGen, raid::Rules};
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Range);
        let rules = Rules { data: &d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false };
        let mut uids = UidGen::default();
        let inv = RaidInv::from_loadout(&loadout, &rules, &mut uids, (1, 2));
        let source = LootSource::Box { kind: "secure_box".into() };
        let items = roll_source(&d, &source, 5, "br_1", 0.0, &mut uids);
        let grid = vetf_sim::inventory::world::pack((3, 3), items, &d);
        let (name, tier) = ("SECURE BOX".to_string(), vetf_sim::loot::Tier::L3);
        let seen = grid.items.iter().take(1).map(|p| p.item.uid).collect();
        let view = ContainerView {
            id: 3,
            of: 3,
            name,
            tier: Some(tier),
            look: ContainerLook::Crate,
            grid,
            seen,
            search: Search { item: Some(9), t: 0.2, total: 0.7 },
        };
        let bytes = roundtrip(&PlayerInventory {
            player: 7,
            inv: inv.clone(),
            open: Some(view),
            refused: Some((4, Refusal::NoRoom)),
            done: 4,
            haul: None,
            own: Some(9),
        });
        assert!(bytes.len() < 2048, "an inventory is small: {} bytes", bytes.len());
        let haul =
            Haul { id: 9, out: true, items: inv.items().into_iter().map(|(_, i)| i.clone()).collect(), kit: None };
        let haul = Haul { kit: Some(inv.clone()), ..haul };
        roundtrip(&KitOffer(Some(inv.clone())));
        roundtrip(&KitOffer(None));
        roundtrip(&PlayerInventory { player: 0, inv, open: None, refused: None, done: 0, haul: Some(haul), own: None });
        let gauze = Item::new(5, ItemKind::Heal("gauze".into()));
        roundtrip(&WorldItem(LooseItem { id: 1, item: gauze, pos: Vec3::new(1.0, 2.0, 3.0), yaw: 0.5 }));
        roundtrip(&WorldContainer {
            id: 2,
            name: "WRECK · KESSLER".into(),
            tier: None,
            look: ContainerLook::Wreck,
            prop: Some("metal_crate".into()),
            pos: Vec3::ONE,
            yaw: 1.0,
            empty: false,
            parts_open: 0,
            boxes: vec![vetf_sim::inventory::world::PartBox { name: "drawer 1".into(), lo: Vec3::ZERO, hi: Vec3::ONE }],
        });
        let cell = Place::Cell { grid: GridRef::Container, x: 2, y: 1, rotated: true };
        for op in [
            InvOp::Move { uid: 3, to: Place::Port(Port::Rig) },
            InvOp::Move { uid: 3, to: Place::Port(Port::Tank) },
            InvOp::Fit { part: 4, gun: 5 },
            InvOp::TakeOff { gun: 5, cat: vetf_sim::data::AttachmentCategory::Under, away: true },
            InvOp::Move { uid: 3, to: cell },
            InvOp::Split { uid: 3, count: 10, to: Place::Pouch(2) },
            InvOp::Quick { uid: 1 },
            InvOp::Drop { uid: 1 },
            InvOp::Load { rounds: 1, mag: 2 },
            InvOp::Unload { mag: 2 },
            InvOp::TakeAll,
            InvOp::Close,
        ] {
            roundtrip(&InvRequest { seq: 9, op });
        }
    }

    /// No player's fuel is on the wire (DIRECTION_LOG 83): a loadout and vitals go out with the tank's grade and nothing
    /// more of the shield; the rest intact. The owner's own comes in [`OwnShield`] and goes back in whole.
    #[test]
    fn shield_fuel_stays_off_the_wire_but_reaches_its_owner() {
        let d = GameData::embedded();
        let mut loadout = Loadout::default_for(&d, MatchMode::Range);
        let shield = vetf_sim::shield::ShieldFile::embedded();
        (loadout.tank, loadout.weight) = (shield.tank(4), shield.weight(4));
        loadout.spares = [shield.tank(2), shield.tank(1)];
        let mut vitals = Vitals {
            health: Health::new(d.armor.zone_hp),
            shield: ShieldState::full_set(&loadout.tanks()),
            wounds: Wounds::default(),
            respawn_s: 0.0,
            protected_s: 1.0,
            awaiting_respawn: false,
        };
        vitals.shield.fuel = 7.5;
        let public = PublicLoadout::from(PlayerLoadout(loadout.clone()));
        let back: PublicLoadout = postcard::from_bytes(&roundtrip(&public)).unwrap();
        let seen = PlayerLoadout::from(back).0;
        assert_eq!((seen.tank.grade, seen.tank.capacity), (4, 0.0), "the grade alone");
        assert_eq!(seen.spares.map(|t| (t.grade, t.capacity)), [(2, 0.0), (1, 0.0)], "and the spares'");
        assert_eq!(seen.weight, WeightClass::None);
        assert_eq!((&seen.weapon, &seen.kit, &seen.frame), (&loadout.weapon, &loadout.kit, &loadout.frame), "the rest");
        let pv: PublicVitals = postcard::from_bytes(&roundtrip(&PublicVitals::from(vitals))).unwrap();
        let seen_v = Vitals::from(pv);
        assert_eq!(seen_v.shield, ShieldState::default(), "no fuel left on the wire");
        assert_eq!((seen_v.health, seen_v.protected_s), (vitals.health, vitals.protected_s), "health stays");
        // The owner's own.
        let own = OwnShield::of(&loadout, &vitals);
        let own: OwnShield = postcard::from_bytes(&roundtrip(&own)).unwrap();
        let (mut l, mut v) = (seen, seen_v);
        assert_eq!(own.restore(&mut l, &mut v), (true, true));
        assert_eq!((&l, v), (&loadout, vitals), "whole again");
        assert_eq!(own.restore(&mut l, &mut v), (false, false), "nothing to write twice");
    }

    /// The SCAN's messages (DIRECTION_LOG 42) survive the wire: the arm switch, the progress, the readout (the tank's
    /// grade, its fuel and the weight class) and the warning with where it came from.
    #[test]
    fn the_scan_messages_roundtrip() {
        use vetf_sim::scan::ScanReadout;
        roundtrip(&ScanArm { armed: true });
        roundtrip(&ScanArm { armed: false });
        let p = vetf_sim::scan::ScanProgress { target: Some(0x0700_0100), dwell: 13, cooldown_s: 0 };
        let bytes = roundtrip(&ScanProgress(p));
        assert!(bytes.len() <= 12, "a progress step is small: {} bytes", bytes.len());
        roundtrip(&ScanProgress(vetf_sim::scan::ScanProgress { target: None, dwell: 0, cooldown_s: 9 }));
        let readout = ScanReadout { grade: 3, left_pct: 25, weight: vetf_sim::data::WeightClass::Heavy };
        let back: ScanResult = postcard::from_bytes(&roundtrip(&ScanResult { target: 42, readout })).unwrap();
        assert_eq!(back.readout, readout);
        roundtrip(&ScanWarn { from: Vec3::new(12.5, 1.6, -40.25) });
    }

    /// The EMP and the corrosive gas (throwables round): their kinds and counts, the stun on a player's wounds, the
    /// gas's cells (a room's worth is small: runs along x) and its kill feed cause all round-trip.
    #[test]
    fn the_emp_and_the_gas_roundtrip() {
        use vetf_sim::gas::{GasCells, cell_centre, flood_fill};
        use vetf_sim::movement::collision::{Brush, BrushKind, CollisionWorld};
        use vetf_sim::throwable::ThrowKit;
        let d = vetf_sim::GameData::embedded();
        let kit = ThrowKit { emp: 2, gas: 1, ..Default::default() };
        roundtrip(&kit);
        for kind in [ThrowKind::Emp, ThrowKind::Gas] {
            roundtrip(&kind);
        }
        let wounds = Wounds { emp_s: 3.5, emp_power: 0.75, ..Default::default() };
        roundtrip(&wounds);
        // A 6 x 5 x 2.5 m room with an open doorway: the gas's message stays small.
        let mut w = CollisionWorld::default();
        let mut solid = |min: Vec3, max: Vec3| w.push(Brush::cuboid(min, max, BrushKind::Solid));
        solid(Vec3::new(-30.0, -1.0, -30.0), Vec3::new(30.0, 0.0, 30.0));
        solid(Vec3::new(-3.2, 0.0, -2.7), Vec3::new(-3.0, 2.5, 2.7));
        solid(Vec3::new(3.0, 0.0, -2.7), Vec3::new(3.2, 2.5, -0.5));
        solid(Vec3::new(3.0, 0.0, 0.5), Vec3::new(3.2, 2.5, 2.7));
        solid(Vec3::new(-3.2, 0.0, -2.7), Vec3::new(3.2, 2.5, -2.5));
        solid(Vec3::new(-3.2, 0.0, 2.5), Vec3::new(3.2, 2.5, 2.7));
        solid(Vec3::new(-3.2, 2.5, -2.7), Vec3::new(3.2, 2.7, 2.7));
        let at = Vec3::new(-1.0, 0.0, 0.0);
        let filled = flood_fill(&d.throwables.gas, &w, at);
        assert!(filled.iter().any(|c| cell_centre(at, d.throwables.gas.cell_m, *c).x > 3.2), "out of the doorway");
        let cells = GasCells::encode(&filled);
        let id = ThrowId { owner: 5, seq: 3 };
        let bytes = roundtrip(&ThrowNews::Gas { id, at, team: Some(Team::A), cells: cells.clone() });
        assert!(bytes.len() < 4 * filled.len(), "{} bytes for {} cells", bytes.len(), filled.len());
        assert_eq!(cells.decode(), filled);
        roundtrip(&ThrowNews::Burst { id, kind: ThrowKind::Emp, at, team: None });
        let kill = KillFeed {
            killer: Some(3),
            victim: 4,
            zone: Some(Zone::Torso),
            assists: vec![],
            cause: DeathCause::Gas,
            through: false,
        };
        roundtrip(&kill);
        assert_eq!(DeathCause::Gas.label(), "GAS");
    }

    /// Frames (DIRECTION_LOG 24): the picked frame rides in the loadout choice and the life's loadout, the ultimate's
    /// state on every player, and the Ultimate key's request survive the wire. A loadout saved before frames opens on
    /// the default frame (an empty id).
    #[test]
    fn frames_roundtrip() {
        use vetf_sim::frame::AbilityState;
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Tdm).with_frame("rearview");
        roundtrip(&PlayerLoadout(loadout.clone()));
        let bytes = postcard::to_allocvec(&PlayerLoadout(loadout)).unwrap();
        let back: PlayerLoadout = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back.0.frame, "rearview");
        roundtrip(&PlayerAbility::default());
        roundtrip(&PlayerAbility(AbilityState { charge: 62.5, active_s: 1.25, fired: 3 }));
        assert_eq!(roundtrip(&UltimateRequest).len(), 0, "a unit message: no payload");
        let old = "(weapon: \"ar7_mako\", mags: [(kind: Standard, tier: 1)], attachments: [], \
                   halo: (core: Mender, tiers: (head: 2, torso: 2, arms: 0, legs: 0)), agent: \"kestrel\")";
        let c: LoadoutChoice = ron::from_str(old).unwrap();
        assert_eq!(c.tank.grade, 2, "a halo from before the tanks: the tank of its best tier (DIRECTION_LOG 83)");
        assert_eq!(c.frame, "", "a loadout from before frames: the default frame");
        assert_eq!(d.frame(&c.frame).id, "standard");
        let picked = LoadoutChoice { frame: "rearview".into(), ..c };
        roundtrip(&LoadoutUpdate { loadout: picked.clone() });
        let text = ron::to_string(&picked).unwrap();
        assert_eq!(ron::from_str::<LoadoutChoice>(&text).unwrap().frame, "rearview", "a saved preset keeps it");
        assert_eq!(picked.for_mode(&d, MatchMode::Tdm).frame, "rearview", "every mode keeps the pick");
    }

    /// Friends (DIRECTION_LOG 22): a client tells the host its profile key, and every player's key rides on their
    /// player to everyone in the match, so they can be added as friends. A bot has none (no component).
    #[test]
    fn profile_keys_roundtrip() {
        let key: [u8; 32] = std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(5));
        let bytes = roundtrip(&ProfileHello { key });
        assert_eq!(bytes.len(), 32, "a fixed-size array: the 32 bytes and nothing else");
        roundtrip(&PlayerKey(key));
        roundtrip(&PlayerKey([0; 32]));
        assert_ne!(roundtrip(&PlayerKey([1; 32])), roundtrip(&PlayerKey([2; 32])));
        assert!((protocol_id() ^ 0x5641_4c5f_4554_4600) >= 26, "the profile keys bumped the protocol to 26");
    }

    /// The death screen's recap: damage taken, encounters per opponent life, kills; or none of it (a fall).
    #[test]
    fn the_life_recap_roundtrips() {
        use crate::recap::{Hit, LifeLog};
        let mut log = LifeLog::default();
        let h = |shooter, victim, victim_life, zone, shield, health| Hit {
            shooter,
            victim,
            victim_life,
            weapon: "ar7_mako",
            zone,
            shield,
            health,
            range_m: 21.5,
            from: Vec3::new(-4.0, 1.6, 12.25),
            at_s: 812.25,
        };
        log.took(&h(7, 1, 0, Zone::Head, 30.0, 35.0));
        log.took(&h(8, 1, 0, Zone::Legs, 0.0, 22.0));
        log.dealt(&h(1, 7, 3, Zone::Torso, 42.0, 0.0));
        log.dealt(&h(1, 7, 4, Zone::Head, 10.0, 60.0));
        log.killed(7, 4, Some(Zone::Head));
        log.killed(9, 1, None);
        log.died(813.0);
        roundtrip(&log.recap(Some(7), Some(Zone::Head)));
        roundtrip(&log.recap(None, None));
        roundtrip(&LifeLog::default().recap(None, None));
    }

    /// The ASSIST popup goes to the helpers only: never the killer, the victim or anyone who did not help.
    #[test]
    fn only_helpers_get_the_assist_popup() {
        let k = KillFeed {
            killer: Some(1),
            victim: 2,
            zone: None,
            assists: vec![3, 4],
            cause: DeathCause::Shot,
            through: false,
        };
        assert!(k.assisted_by(3) && k.assisted_by(4));
        assert!(!k.assisted_by(1), "the killer gets the kill, not an assist");
        assert!(!k.assisted_by(2), "nor the victim");
        assert!(!k.assisted_by(5), "nothing for a player who did not help");
        let fall =
            KillFeed { killer: None, victim: 2, zone: None, assists: vec![3], cause: DeathCause::Fall, through: false };
        assert!(fall.assisted_by(3) && !fall.assisted_by(5));
    }

    /// Every cause but a shot is environmental and has a feed word.
    #[test]
    fn environmental_causes_have_a_feed_word() {
        assert!(!DeathCause::Shot.is_environmental() && DeathCause::Shot.label().is_empty());
        for c in [DeathCause::Fall, DeathCause::Bleed, DeathCause::OutOfBounds, DeathCause::Fire, DeathCause::Blast] {
            assert!(c.is_environmental() && !c.label().is_empty(), "{c:?}");
        }
    }

    /// KDA: (kills + assists) / deaths, with no deaths counted as one.
    #[test]
    fn kda_counts_assists_and_never_divides_by_zero() {
        assert_eq!(Score { kills: 10, deaths: 4, assists: 2, streak: 0 }.kda(), 3.0);
        assert_eq!(Score { kills: 3, deaths: 0, assists: 1, streak: 0 }.kda(), 4.0, "no deaths: as one");
        assert_eq!(Score::default().kda(), 0.0);
        assert_eq!(Score { kills: 0, deaths: 3, assists: 1, streak: 0 }.kda(), 1.0 / 3.0);
    }

    /// Throwables on the wire: the hand in the predicted items (counts, a wind-up, the throw number), the
    /// loadout's per-life share, and every piece of throw news.
    #[test]
    fn throwables_roundtrip() {
        use vetf_sim::throwable::{ThrowHand, ThrowKit, Windup};
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Tdm);
        assert_eq!(loadout.throws, ThrowKit { smoke: 10, molotov: 10, grenade: 0, knife: 2, emp: 5, gas: 5 });
        roundtrip(&PlayerLoadout(loadout.clone()));
        let mut items = ItemState::for_loadout(&loadout);
        items.throw.selected = Some(ThrowKind::Smoke);
        items.throw.charge_ticks = 30;
        roundtrip(&PlayerItems(items.clone()));
        items.throw = ThrowHand {
            left: ThrowKit { smoke: 0, molotov: 1, grenade: 0, knife: 0, ..Default::default() },
            windup: Some(Windup { kind: ThrowKind::Smoke, left: 7, style: Default::default(), charge: 12345 }),
            recover: 3,
            seq: 65535,
            keys: Buttons::THROW_SMOKE,
            ..Default::default()
        };
        roundtrip(&PlayerItems(items));
        let id = ThrowId { owner: 0x5eed_0001, seq: 3 };
        let launch = Launch {
            kind: ThrowKind::Molotov,
            seq: 3,
            origin: Vec3::new(1.0, 1.5, -2.0),
            vel: Vec3::new(0.5, 4.0, -14.0),
            style: vetf_sim::throwable::ThrowStyle::Underhand,
            charge: 0,
            team: Some(Team::B),
        };
        for news in [
            ThrowNews::Thrown { id, launch },
            ThrowNews::Burst { id, kind: ThrowKind::Smoke, at: Vec3::new(3.0, 0.0, -9.5), team: None },
            ThrowNews::Doused { id },
            ThrowNews::Clear,
        ] {
            roundtrip(&news);
        }
        let throw =
            InputFrame { buttons: Buttons(Buttons::THROW_SMOKE | Buttons::THROW_MOLOTOV), ..Default::default() };
        assert_eq!(PlayerInput::from_frame(&throw).frame(), throw, "the throw keys ride in the buttons");
    }

    /// 40 mm grenades on the wire: a Mako with the UGL (its rounds in the loadout), the launcher's state in the
    /// predicted items (rounds, loading, a waiting press, the own blasts to come), a launched grenade's news, the
    /// UGL key and a blast kill in the feed.
    #[test]
    fn grenades_roundtrip() {
        use vetf_sim::grenade::{Launcher, PendingBlast};
        use vetf_sim::weapon::WeaponLoadout;
        let d = GameData::embedded();
        let weapon = WeaponLoadout::resolve(
            &d,
            "ar7_mako",
            &[vetf_sim::data::AmmoChoice::STANDARD],
            &["ugl_launcher".to_string()],
        )
        .unwrap();
        assert!(weapon.ugl_rounds > 0);
        let loadout = Loadout { weapon, ..Loadout::default_for(&d, MatchMode::Tdm) };
        roundtrip(&PlayerLoadout(loadout.clone()));
        let mut items = ItemState::for_loadout(&loadout);
        assert_eq!(items.gl.ugl, loadout.weapon.ugl_rounds);
        items.gl = Launcher {
            ugl: 1,
            cooldown: 88,
            key: true,
            queued: true,
            pending: vec![PendingBlast { seq: 4, ticks: 9, at: Vec3::new(2.0, 0.05, -30.0) }],
        };
        roundtrip(&PlayerItems(items));
        let id = ThrowId { owner: 0x5eed_0002, seq: 4 };
        let launch = Launch {
            kind: ThrowKind::Grenade,
            seq: 4,
            origin: Vec3::new(1.0, 1.5, -2.0),
            vel: Vec3::new(0.5, 2.0, -45.0),
            style: vetf_sim::throwable::ThrowStyle::Launched,
            charge: 0,
            team: Some(Team::A),
        };
        roundtrip(&ThrowNews::Thrown { id, launch });
        roundtrip(&ThrowNews::Burst { id, kind: ThrowKind::Grenade, at: Vec3::new(2.0, 0.05, -30.0), team: None });
        roundtrip(&KillFeed {
            killer: Some(1),
            victim: 2,
            zone: Some(Zone::Torso),
            assists: vec![],
            cause: DeathCause::Blast,
            through: false,
        });
        let ugl = InputFrame { buttons: Buttons(Buttons::UGL), ..Default::default() };
        assert_eq!(PlayerInput::from_frame(&ugl).frame(), ugl, "the UGL key rides in the buttons");
        // The streak's hand grenade: in the hand's kit, and its key.
        let mut items = ItemState::for_loadout(&loadout);
        items.throw.left =
            vetf_sim::throwable::ThrowKit { smoke: 1, molotov: 0, grenade: 2, knife: 0, ..Default::default() };
        roundtrip(&PlayerItems(items));
        let all = Buttons::UGL | Buttons::THROW_GRENADE | Buttons::THROW_SMOKE;
        let keys = InputFrame { buttons: Buttons(all), ..Default::default() };
        assert_eq!(PlayerInput::from_frame(&keys).frame(), keys, "every bit of the buttons rides");
    }

    /// A client's netcode id carries its tick rate, so the host knows it before seating them; the random part
    /// keeps ids apart, and no id is the host's 0.
    #[test]
    fn the_client_id_carries_the_tick_rate() {
        for hz in [60, 120] {
            for random in [0, 1, 0x00ab_cdef_1234_5678, u64::MAX >> 8] {
                let id = client_id(hz, random);
                assert_eq!(client_tick_hz(id), hz);
                assert_ne!(id, 0);
                assert_eq!(id >> 8, random, "the random part survives");
            }
        }
        assert_ne!(client_id(60, 7), client_id(120, 7));
        assert_eq!(client_tick_hz(client_id(1000, 3)), 255, "out-of-range rates are clamped, never wrap");
    }

    /// `net.ron`'s upload estimate counts at least what a moving player's snapshot carries: its movement, look
    /// and weapon on the wire (postcard, as lightyear sends them), plus a few bytes of entity and component ids
    /// each.
    #[test]
    fn the_upload_estimate_covers_a_moving_players_state() {
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Tdm);
        let mut ms = MoveState::spawn(Vec3::new(31.25, 2.5, -48.75), 1.6);
        ms.vel = Vec3::new(4.8, -1.25, 3.5);
        let mut ws = WeaponState::new(&d, &loadout.weapon);
        (ws.cooldown, ws.since_shot, ws.shot_seq, ws.bloom_deg, ws.ads) = (7, 3, 41, 1.25, 0.5);
        let state = [
            roundtrip(&PlayerMove(ms)).len(),
            roundtrip(&PlayerLook { yaw: 2.75, pitch: -0.25 }).len(),
            roundtrip(&PlayerWeapon(ws)).len(),
        ];
        let ids = 4 * state.len();
        let carried = state.iter().sum::<usize>() + ids;
        let u = d.net.upload;
        assert!(u.player_bytes as usize >= carried, "player_bytes {} < {carried} ({state:?})", u.player_bytes);
        assert!((u.player_bytes as usize) < 2 * carried, "and not wildly more: {carried}");
        // 10 players (9 over the network) at 60 snapshots a second: about 5 Mbit/s up, the warning line.
        let up = |hz| d.net.host_upload_mbit(hz, 10, 9);
        assert!((4.0..6.0).contains(&up(60)), "{}", up(60));
        assert!((up(120) / up(60) - 2.0).abs() < 1e-4 && (up(60) / up(30) - 2.0).abs() < 1e-4);
        assert!(d.net.upload_is_high(up(120)) && !d.net.upload_is_high(up(30)));
        assert_eq!(d.net.host_upload_mbit(60, 4, 0), 0.0, "alone with bots: nothing goes out");
    }

    #[test]
    fn input_frame_roundtrip() {
        let f = InputFrame {
            movement: Vec2::new(0.5, -1.0),
            yaw: 1.0,
            pitch: -0.2,
            buttons: Buttons(0b1011),
            reload_slot: 3,
            use_item: 2,
            use_zone: 4,
            slot: 3,
            throw_pick: 4 | vetf_sim::input::THROW_QUICK,
            melee: true,
            ability: true,
            switch_shield: true,
        };
        assert_eq!(PlayerInput::from_frame(&f).frame(), f);
        roundtrip(&PlayerInput::from_frame(&f));
    }

    /// Weapon slots, the knife and F to interact on the wire (protocol 26): a loadout with a second main gun and a
    /// sidearm, a weapon state mid-swap with a gun put away, the hand with knives and a slash, the loadout choice's extra
    /// guns, a pick-up, a door, the knife's news and a knife kill in the feed.
    #[test]
    fn weapon_slots_knives_and_doors_roundtrip() {
        use vetf_sim::interact::{DoorState, GroundItem, PickupKind};
        use vetf_sim::weapon::{StowedGun, WeaponAction, WeaponSlot};
        let d = GameData::embedded();
        let mut loadout = Loadout::default_for(&d, MatchMode::Range);
        loadout.primary2 = vetf_sim::player::extra_gun(&d, "vk50_warden", &[], &[AmmoChoice::STANDARD], 4);
        assert!(loadout.sidearm.is_some() && loadout.primary2.is_some());
        roundtrip(&PlayerLoadout(loadout.clone()));
        let mut ws = WeaponState::new(&d, &loadout.weapon);
        ws.action = WeaponAction::Holstering { left: 9, to: WeaponSlot::Sidearm };
        ws.slot = WeaponSlot::Primary2;
        ws.last_slot = WeaponSlot::Primary;
        ws.stowed = vec![StowedGun {
            slot: WeaponSlot::Primary,
            rounds: vec![30, 12, 0],
            loaded: 1,
            fire_mode: vetf_sim::data::FireMode::Semi,
            laser_on: false,
        }];
        roundtrip(&PlayerWeapon(ws.clone()));
        let mut items = ItemState::for_loadout(&loadout);
        items.throw.left.knife = 2;
        items.throw.selected = Some(ThrowKind::Knife);
        items.throw.slash = 11;
        roundtrip(&PlayerItems(items));
        let choice = LoadoutChoice {
            weapon: "ar7_mako".into(),
            mags: vec![AmmoChoice::STANDARD],
            attachments: vec![],
            tank: TankChoice::default(),
            agent: "kestrel".into(),
            primary2: Some(GunChoice { weapon: "vk50_warden".into(), attachments: vec!["optic_sniper".into()] }),
            sidearm: Some(GunChoice { weapon: "hc50_mastiff".into(), attachments: vec!["supp_50".into()] }),
            frame: "standard".into(),
        };
        roundtrip(&LoadoutUpdate { loadout: choice.clone() });
        roundtrip(&LoadoutUpdate { loadout: LoadoutChoice { sidearm: None, primary2: None, ..choice.clone() } });
        roundtrip(&Hello { name: "WREN".into(), loadout: choice, data_fingerprint: 7 });
        roundtrip(&WorldPickup(GroundItem {
            id: 42,
            kind: PickupKind::Knife,
            pos: Vec3::new(3.0, 0.0, -4.5),
            yaw: 1.25,
            tip: Vec3::new(0.0, -0.6, -0.8),
            age_s: 7.5,
        }));
        roundtrip(&LevelDoor { index: 3, state: DoorState { angle_deg: -48.5, target_deg: -110.0 } });
        // Keys and roll-up doors (DESIGN_DELTAS 76): a key lying on its container, a player holding two, a roll-up
        // door half raised (its state in percent).
        roundtrip(&WorldPickup(GroundItem {
            id: 43,
            kind: PickupKind::Key(3),
            pos: Vec3::new(1123.6, 5.2, -768.7),
            yaw: 0.5,
            tip: Vec3::ZERO,
            age_s: 600.0,
        }));
        let mut held = vetf_sim::items::ItemState::default();
        held.give_key(0);
        held.give_key(3);
        roundtrip(&PlayerItems(held.clone()));
        assert!(held.holds_key(3) && !held.holds_key(1));
        roundtrip(&LevelDoor { index: 0, state: DoorState { angle_deg: 50.0, target_deg: 100.0 } });
        // Breakable glass (DESIGN_DELTAS 106): none broken yet, then two panes with the shots that broke them.
        roundtrip(&BrokenPanes::default());
        let pane = BrokenPane {
            pane: 1207,
            print: 0x9e37_79b9,
            tick: 48_211,
            at: Vec3::new(12.5, 1.4, -3.02),
            dir: Vec3::NEG_Z,
        };
        roundtrip(&BrokenPanes(vec![
            pane,
            BrokenPane { pane: 3, tick: 48_300, dir: Vec3::new(0.6, -0.1, 0.79), ..pane },
        ]));
        let id = ThrowId { owner: 0x5eed_0003, seq: 9 };
        roundtrip(&ThrowNews::KnifeHit { id, victim: 77, at: Vec3::new(1.0, 1.5, -6.0), stuck_s: 1.5 });
        roundtrip(&ThrowNews::Burst { id, kind: ThrowKind::Knife, at: Vec3::new(1.0, 0.0, -6.5), team: None });
        let launch =
            Launch { kind: ThrowKind::Knife, seq: 9, origin: Vec3::ONE, vel: Vec3::NEG_Z * 26.0, ..Default::default() };
        roundtrip(&ThrowNews::Thrown { id, launch });
        let kill = KillFeed {
            killer: Some(3),
            victim: 4,
            zone: Some(Zone::Head),
            assists: vec![],
            cause: DeathCause::Knife,
            through: false,
        };
        roundtrip(&kill);
        assert_eq!(DeathCause::Knife.label(), "LINK SPIKE");
        assert!(DeathCause::Knife.is_environmental(), "the feed names it");
        // A swap, a gun put away and the last slot roll the prediction back.
        let base = WeaponState::new(&d, &loadout.weapon);
        let differs = |f: fn(&mut WeaponState)| {
            let mut other = base.clone();
            f(&mut other);
            weapon_should_rollback(&PlayerWeapon(base.clone()), &PlayerWeapon(other))
        };
        assert!(differs(|w| w.slot = WeaponSlot::Sidearm));
        assert!(differs(|w| w.last_slot = WeaponSlot::Sidearm));
        assert!(differs(|w| w.stowed.push(StowedGun {
            slot: WeaponSlot::Sidearm,
            rounds: vec![1],
            loaded: 0,
            fire_mode: vetf_sim::data::FireMode::Semi,
            laser_on: true,
        })));
        assert!(differs(|w| w.action = WeaponAction::Holstering { left: 3, to: WeaponSlot::Sidearm }));
    }

    /// A loadout saved before sidearms (no `sidearm` field) opens with the default one, which is `rules.ron`'s; an
    /// explicit NONE stays none. A mode without a slot drops its gun.
    #[test]
    fn old_loadouts_get_the_default_sidearm_and_modes_keep_their_slots() {
        let d = GameData::embedded();
        assert_eq!(d.rules.default_loadout.sidearm.as_deref(), Some(DEFAULT_SIDEARM));
        let old = "(weapon: \"ar7_mako\", mags: [(kind: Standard, tier: 1)], attachments: [], \
                   halo: (core: Mender, tiers: (head: 2, torso: 2, arms: 0, legs: 0)), agent: \"kestrel\")";
        let c: LoadoutChoice = ron::from_str(old).unwrap();
        assert_eq!(c.sidearm, default_sidearm());
        assert_eq!(c.primary2, None);
        let none = LoadoutChoice { sidearm: None, ..c.clone() };
        let text = ron::to_string(&none).unwrap();
        assert_eq!(ron::from_str::<LoadoutChoice>(&text).unwrap().sidearm, None, "NONE is kept");
        let both = LoadoutChoice { primary2: Some(GunChoice::new("vk50_warden")), ..c.clone() };
        let tdm = both.for_mode(&d, MatchMode::Tdm);
        assert_eq!((tdm.primary2, tdm.sidearm.is_some()), (None, true), "team deathmatch: no second main gun");
        let range = both.for_mode(&d, MatchMode::Range);
        assert!(range.primary2.is_some() && range.sidearm.is_some(), "the range carries both");
    }

    /// Which weapon fields send the predicting client back to the host's state: everything that decides when the
    /// next shot fires (a sprint raise or a waiting trigger pull included) or where it can go (the bloom). A client
    /// whose sprint tap the host missed must not fire the queued shot on its own.
    #[test]
    fn weapon_rollback_covers_every_field_that_decides_a_shot() {
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Range);
        let base = WeaponState::new(&d, &loadout.weapon);
        type Change = fn(&mut WeaponState);
        let differs = |f: Change| {
            let mut other = base.clone();
            f(&mut other);
            weapon_should_rollback(&PlayerWeapon(base.clone()), &PlayerWeapon(other))
        };
        assert!(!differs(|_| {}), "the same state");
        let rollback: [(&str, Change); 10] = [
            ("rounds", |w| w.rounds[0] -= 1),
            ("loaded", |w| w.loaded = 1),
            ("action", |w| w.action = vetf_sim::weapon::WeaponAction::Ready),
            ("fire mode", |w| w.fire_mode = vetf_sim::data::FireMode::Semi),
            ("shot seq", |w| w.shot_seq += 1),
            ("cooldown", |w| w.cooldown += 1),
            ("sprint lock", |w| w.sprint_lock += 1),
            ("queued pull", |w| w.fire_queued = true),
            ("ads", |w| w.ads += 0.1),
            ("bloom", |w| w.bloom_deg += 0.1),
        ];
        for (name, f) in rollback {
            assert!(differs(f), "{name} must roll back");
        }
        // Float noise does not.
        assert!(!differs(|w| w.ads += 0.01), "ads noise");
        assert!(!differs(|w| w.bloom_deg += 0.01), "bloom noise");
    }

    #[test]
    fn interpolation_takes_the_short_way_round() {
        let a = PlayerLook { yaw: 6.2, pitch: 0.0 };
        let b = PlayerLook { yaw: 0.1, pitch: 0.2 };
        let m = lerp_look(a, b, 0.5);
        let half = (0.1 + std::f32::consts::TAU - 6.2) / 2.0;
        assert!((m.yaw - (6.2 + half)).abs() < 1e-4, "{}", m.yaw);
    }

    /// SCRAP CLAW's energy on the wire (DIRECTION_LOG 34, protocol 35): the pool spent, the refill's pause, a burst and
    /// a guard in progress, the guard's rest, the blocks and the spent-out keys survive in the replicated items; a
    /// state from before opens full and at rest; a mispredicted guard rolls back; the ability key rides on the input
    /// (held); a guard's spark survives.
    #[test]
    fn scrap_claw_energy_and_guard_roundtrip() {
        use vetf_sim::claw::ClawState;
        let d = GameData::embedded();
        let loadout = Loadout::default_for(&d, MatchMode::Range).with_frame("scrap_claw");
        let mut items = ItemState::for_loadout(&loadout);
        let full = ClawState::default();
        assert_eq!(full.spent, 0.0, "a life starts with a full pool");
        for claw in [
            ClawState { spent: 37.25, refill_wait: 12, burst: Some(40), ..Default::default() },
            ClawState { spent: 100.0, guard: Some(3), blocks: u16::MAX, spent_out: 2, ..Default::default() },
            ClawState { guard_rest: 29, swipe: Some(1), count: 9, ..Default::default() },
        ] {
            items.claw = claw;
            roundtrip(&PlayerItems(items.clone()));
        }
        let down = PlayerItems(ItemState { claw: full, ..items.clone() });
        let up = PlayerItems(ItemState { claw: ClawState { guard: Some(0), ..full }, ..items.clone() });
        assert!(items_should_rollback(&down, &up), "a mispredicted guard rolls back");
        let held = InputFrame { ability: true, buttons: Buttons(Buttons::ADS), ..Default::default() };
        let input = PlayerInput::from_frame(&held);
        assert!(input.ability);
        roundtrip(&input);
        assert_eq!(input.frame(), held);
        assert!(!PlayerInput::default().frame().ability);
        roundtrip(&GuardSpark { victim: 7, at: Vec3::new(1.0, 1.4, -2.0), from: Vec3::new(0.0, 1.6, 9.0) });
    }

    /// SCRAP CLAW on the wire (DIRECTION_LOG 30): its loadout (a hand cannon as the PRIMARY on the claw frame) and the
    /// claw's state in the replicated items (a swipe in progress, a cooldown, the swipe count) survive it; a state
    /// saved before the claw opens with none, and a swipe in progress is a change the owner's prediction rolls back.
    #[test]
    fn scrap_claw_roundtrips() {
        use vetf_sim::claw::ClawState;
        let d = GameData::embedded();
        let mut loadout = Loadout::default_for(&d, MatchMode::Range).with_frame("scrap_claw");
        loadout.weapon =
            vetf_sim::weapon::WeaponLoadout::resolve(&d, "hc50_mastiff", &[AmmoChoice::STANDARD; 4], &[]).unwrap();
        roundtrip(&PlayerLoadout(loadout.clone()));
        let choice = LoadoutChoice {
            weapon: "hc50_mastiff".into(),
            mags: vec![AmmoChoice::STANDARD; 6],
            attachments: vec![],
            tank: TankChoice::default(),
            agent: String::new(),
            primary2: None,
            sidearm: Some(GunChoice::new("fp57_wren")),
            frame: "scrap_claw".into(),
        };
        roundtrip(&LoadoutUpdate { loadout: choice });
        let mut items = ItemState::for_loadout(&loadout);
        assert_eq!(items.claw, ClawState::default(), "a life starts with the claw at rest");
        for claw in [
            ClawState { swipe: Some(7), cooldown: 0, count: 3, ..Default::default() },
            ClawState { swipe: None, cooldown: 41, count: u16::MAX, ..Default::default() },
            ClawState::default(),
        ] {
            items.claw = claw;
            roundtrip(&PlayerItems(items.clone()));
        }
        let rest = PlayerItems(ItemState { claw: ClawState::default(), ..items.clone() });
        let swiping = PlayerItems(ItemState {
            claw: ClawState { swipe: Some(2), cooldown: 0, count: 1, ..Default::default() },
            ..items
        });
        assert!(items_should_rollback(&rest, &swiping), "a mispredicted swipe rolls back");
        // The Melee key rides on the input (one tick), and a claw kill names its cause in the feed.
        let press = InputFrame { melee: true, yaw: 1.0, ..Default::default() };
        let input = PlayerInput::from_frame(&press);
        assert!(input.melee);
        roundtrip(&input);
        assert_eq!(input.frame(), press);
        assert!(!PlayerInput::default().frame().melee);
        let feed = KillFeed {
            killer: Some(3),
            victim: 4,
            zone: Some(Zone::Arms),
            assists: vec![],
            cause: DeathCause::Claw,
            through: false,
        };
        roundtrip(&feed);
        assert_eq!(DeathCause::Claw.label(), "CLAW");
        assert!(DeathCause::Claw.is_environmental(), "the feed names it");
    }

    /// The range modes on the wire (DIRECTION_LOG 35): a station's state through every phase, a target of each shape
    /// and motion (a dummy with its readout), and every request survive the wire's serializer; a target's pose comes
    /// out the same on both ends.
    #[test]
    fn range_modes_roundtrip() {
        use vetf_sim::drill::run::StationAction;
        use vetf_sim::drill::target::{ReadoutLine, Source};
        use vetf_sim::drill::*;
        let modes = RangeModesFile::embedded();
        let stations = StationsFile::embedded();
        let def = stations.for_map("range").iter().find(|s| s.id == "field").unwrap();
        let geo = def.geo();
        let setup = Setup::default_for(&modes, def, &geo).unwrap();
        let mut st = StationState::new(8, &def.id);
        roundtrip(&RangeStation(st.clone()));
        st.owner = Some(0xABCD_0001);
        st.owner_name = "WREN".into();
        st.setup = Some(setup.clone());
        st.tally = Tally { total: 30, spawned: 12, shots: 90, hits: 40, head_hits: 22, kills: 11, ..Tally::default() };
        st.best = Some(2450);
        for phase in [Phase::Idle, Phase::Countdown, Phase::Running, Phase::Done { stopped: true }] {
            st.phase = phase;
            st.clock_s = 12.3;
            roundtrip(&RangeStation(st.clone()));
        }
        let custom = Setup { band: BandPick::Custom { min_m: 35.0, max_m: 120.0 }, ..setup.clone() };
        for action in [
            StationAction::Start(setup),
            StationAction::Start(custom.clone()),
            StationAction::Configure(custom),
            StationAction::Stop,
            StationAction::Reset,
            StationAction::YardArmor(3),
            StationAction::ResetDummies,
        ] {
            roundtrip(&StationRequest { station: 8, action });
        }
        let motions = [
            Motion::Static,
            Motion::Strafe { speed: 5.0, leg: (0.8, 3.0), pause: (0.05, 0.35), room: (-3.0, 2.5), seed: 9 },
            Motion::Peek { out: 0.9, hide: 0.5, speed: 4.5, hold: (0.5, 1.1), wait: (0.6, 1.4), side: -1.0, seed: 3 },
            Motion::Popup { rise: 0.25, hold: (0.8, 1.6), wait: (0.6, 1.4), sink: 2.0, seed: 4 },
            Motion::Track { speed: 2.4, half: (2.2, 0.9), seed: 5 },
        ];
        for (i, motion) in motions.into_iter().enumerate() {
            let t = Target {
                id: target_id(8, i as u32),
                station: 8,
                owner: if i == 0 { None } else { Some(0) },
                shape: if i == 4 { Shape::Orb { radius: 0.28 } } else { Shape::Body },
                base: Vec3::new(1.5, 0.0, -40.0),
                yaw: 0.3,
                across: Vec3::X,
                motion,
                spawn_tick: 1234,
                state: [
                    TargetState::Up,
                    TargetState::Down { tick: 1300, head: true },
                    TargetState::Escaped { tick: 1400 },
                ][i % 3],
                armor: 2,
                cover: if i == 2 { (1.3, 2.0) } else { (0.0, 0.0) },
                readout: (i == 0).then(|| Readout {
                    lines: vec![ReadoutLine { source: Source::Blast, zone: Zone::Torso, shield: 22.0, hp: 18.5 }],
                    shield: 40.0,
                    hp: 300.0,
                    flags: Readout::IN_SMOKE | Readout::BURNING,
                }),
            };
            roundtrip(&DrillTarget(t.clone()));
            let bytes = postcard::to_allocvec(&DrillTarget(t.clone())).unwrap();
            let back: DrillTarget = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(back.0.pose_at(1300.5, 60), t.pose_at(1300.5, 60), "both ends pose it alike");
        }
        assert!(vetf_sim::drill::is_target_id(target_id(8, 1)));
    }
}
