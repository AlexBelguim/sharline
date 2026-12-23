//! The host's side of looting: the world's loot (laid out from the level's loot spots and [`SpawnLoot`]), its
//! replicated entities ([`WorldItem`], only to players near it; [`WorldContainer`]), every player's inventory
//! ([`PlayerInventory`], one entity each, replicated to its owner only), F on loot, the containers' rolls (on first
//! open) and searches, the players' [`InvRequest`]s, and the wrecks.

use super::{LootRules, LootStart, SpawnLoot, SpawnWhat};
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::{ServerPlayer, is_hosting};
use crate::shared::SimSystems;
use bevy::prelude::*;
use lightyear::prelude::server::ClientOf;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::machines::{MachineMove, MachineWreck};
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::build_mode::{LootGroup, LootSpot};
use vetf_sim::inventory::gear::{GearMap, GunView, gun_view, loadout_of, read_loose, read_rounds, use_heal, use_throw};
use vetf_sim::inventory::haul::{Tally, bring_home};
use vetf_sim::inventory::kit::{checked, home};
use vetf_sim::inventory::raid::{Open, Port, Rules};
use vetf_sim::inventory::world::{
    Container, ContainerLook, LooseItem, LootSource, LootTarget, PartBox, Search, SpotPlan, cabinet_sources,
    loot_target, pack, plan_spot, roll_source, space_key, spot_in_play, spread,
};
use vetf_sim::inventory::{Grid, InvOp, Item, RaidInv, Refusal, Uid, UidGen};
use vetf_sim::loot::LootFile;

pub struct HostLootPlugin;

impl Plugin for HostLootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HostLoot>()
            .init_resource::<LootClaims>()
            .add_message::<SpawnLoot>()
            .add_systems(Startup, rules_from_cli)
            .add_systems(Update, receive_requests.run_if(is_hosting))
            .add_systems(
                FixedUpdate,
                // (the containers on movers move before F reaches for them: `crate::raid`)
                (
                    lay_out,
                    spill,
                    crate::raid::carry_containers,
                    run_players,
                    sync_gear,
                    relevance,
                    super::scanner::host_scans,
                )
                    .chain()
                    .after(crate::throwables::host_step)
                    .before(crate::interact::host_interact)
                    .in_set(SimSystems::Resolve)
                    .run_if(is_hosting),
            )
            .add_systems(OnExit(AppState::InGame), forget);
    }
}

/// `--loot` switches looting on for any match.
fn rules_from_cli(cli: Option<Res<crate::config::Cli>>, mut commands: Commands) {
    commands.insert_resource(cli.map_or_else(LootRules::default, |c| LootRules::from_cli(&c)));
}

/// A life's inventory as `start` says: from its loadout, or nothing but the frame's hip kit, the bay and the link
/// pocket.
fn starting_inv(
    start: LootStart,
    l: &vetf_sim::player::Loadout,
    rules: &Rules,
    uids: &mut UidGen,
    link: (u8, u8),
) -> RaidInv {
    match start {
        LootStart::Loadout => RaidInv::from_loadout(l, rules, uids, link),
        LootStart::Empty => RaidInv { loose_rounds: rules.loose, ..RaidInv::new(rules.inv(), link) },
    }
}

/// The F presses the loot took this tick (the doors and pick-ups leave them alone).
#[derive(Resource, Default, Debug)]
pub struct LootClaims(pub Vec<Entity>);

/// A player's inventory on the host.
struct Carrier {
    inv: RaidInv,
    entity: Entity,
    /// The container they have open, and their search in it.
    open: Option<u32>,
    search: Search,
    refused: Option<(u32, Refusal)>,
    done: u32,
    dead: bool,
    /// The gear changed: derive the life's loadout again ([`sync_gear`]).
    dirty: bool,
    /// The loadout the inventory last made (None: none yet): another loadout put on the player (a hello, the lobby, a
    /// respawn) starts the inventory again from it.
    seen: Option<vetf_sim::player::Loadout>,
    /// How the last loadout maps to the inventory, and each gun port's view the weapon runs with.
    map: GearMap,
    views: [Option<GunView>; 3],
    /// The raid they are in (none: not in one, or it is over for them).
    run: Option<Run>,
    /// What their last raid brought home.
    haul: Option<Haul>,
}

/// One player's raid, for what it brings home ([`vetf_sim::inventory::haul`]).
struct Run {
    /// This raid of theirs ([`Haul::id`]).
    id: u64,
    /// They went in with their own gear: all of it comes home, or none.
    own: bool,
    /// What they were handed at its start, less what they used up since.
    issued: Tally,
    /// What they hold, as counted at this `rev` of the inventory.
    held: (u32, Tally),
}

impl Run {
    fn start(id: u64, inv: &RaidInv, data: &GameData) -> Self {
        let issued = Tally::issued(inv, data);
        Self { id, own: false, held: (inv.rev, issued.clone()), issued }
    }

    /// Count what they hold, if it changed. What they held before, if so.
    fn recount(&mut self, inv: &RaidInv, data: &GameData) -> Option<Tally> {
        let now = (self.held.0 != inv.rev).then(|| (inv.rev, Tally::held(inv, data, &self.issued)))?;
        Some(std::mem::replace(&mut self.held, now).1)
    }

    /// The weapon, the heals and the throwables used something up since the last count.
    fn used(&mut self, inv: &RaidInv, data: &GameData) {
        if let Some(before) = self.recount(inv, data) {
            self.issued.spend(&before, &self.held.1);
        }
    }
}

impl Carrier {
    fn new(inv: RaidInv, entity: Entity, dead: bool) -> Self {
        Self {
            inv,
            entity,
            open: None,
            search: Search::default(),
            refused: None,
            done: 0,
            dead,
            dirty: true,
            seen: None,
            map: GearMap::default(),
            views: Default::default(),
            run: None,
            haul: None,
        }
    }

    /// A raid starts for them, with their own gear (`kit`) or what they were handed. The link pocket's things went home
    /// with the last one.
    fn start_run(&mut self, id: u64, kit: Option<RaidInv>, data: &GameData) {
        let (rev, own) = (self.inv.rev.wrapping_add(1), kit.is_some());
        if let Some(kit) = kit {
            // the guns and the pockets they had say nothing about these
            self.inv = kit;
            self.dirty = true;
            self.seen = None;
            self.map = GearMap::default();
            self.views = Default::default();
        } else {
            self.inv.link.items.clear();
        }
        self.inv.rev = rev;
        self.run = Some(Run { own, ..Run::start(id, &self.inv, data) });
        self.haul = None;
    }

    /// The raid they are in with their own gear.
    fn own(&self) -> Option<u64> {
        self.run.as_ref().filter(|r| r.own).map(|r| r.id)
    }

    /// Their raid is over (if they were in one): what it brings home, and the link pocket emptied into it.
    fn end_run(&mut self, out: bool, data: &GameData) {
        let Some(run) = self.run.take() else { return };
        self.haul = Some(if run.own {
            Haul { id: run.id, out, items: Vec::new(), kit: Some(home(&self.inv, out, data)) }
        } else {
            Haul { id: run.id, out, items: bring_home(&self.inv, &run.issued, out, data), kit: None }
        });
        self.inv.link.items.clear();
        self.inv.rev = self.inv.rev.wrapping_add(1);
    }
}

/// The host's loot: what lies in the world, the containers, everyone's inventories, and the requests waiting.
#[derive(Resource, Default)]
pub struct HostLoot {
    pub containers: Vec<Container>,
    pub loose: Vec<LooseItem>,
    entities: HashMap<Thing, Entity>,
    carriers: HashMap<u64, Carrier>,
    requests: Vec<(Entity, InvRequest)>,
    /// What each player (by link) packed for the next raid ([`KitOffer`]).
    offers: HashMap<Entity, RaidInv>,
    uids: UidGen,
    next_id: u32,
    /// The match's seed: every roll comes from it and the box's id.
    pub seed: u64,
    /// The level and match phase the loot belongs to: a new one lays it out again.
    key: Option<(String, Option<MatchPhase>, bool, bool)>,
    raids: u64,
    /// Which client links see which loose item (by id).
    seen_by: HashMap<(u32, Entity), bool>,
    ticks: u32,
    /// The match has no magazines ([`LootRules::loose`]): the looted guns' fill (and the data to loosen loot with).
    /// Loot laid or rolled then has none.
    no_mags: Option<((f32, f32), std::sync::Arc<GameData>)>,
    /// The loot spot each laid container (or cabinet) came from, by container id: the raid moves the ones on movers
    /// (`crate::raid`, `vetf_sim::raid::riders`).
    pub spot_of: HashMap<u32, String>,
    /// The match has the loot scanner ([`LootRules::scanner`]): what can be opened is a secret ([`Container::live`]).
    scanner: bool,
    /// (player, compartment): what each player knows to be empty, for having looked. It glows no more for them.
    emptied: std::collections::HashSet<(u64, u32)>,
    /// Containers F may not open now (a mover's pods before the car leaves: `crate::raid`).
    pub locked: std::collections::HashSet<u32>,
}

/// What a player's F reaches: loot, or a cabinet's part (cabinet id, part).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Loot(LootTarget),
    Part(u32, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Thing {
    Item(u32),
    Container(u32),
}

impl HostLoot {
    fn id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.next_id
    }

    /// Lay `item` loose at `pos` (on the floor). Its entity reaches only players near it ([`relevance`]).
    pub fn lay_item(&mut self, commands: &mut Commands, mut item: Item, pos: Vec3, yaw: f32) -> u32 {
        if let Some((fill, data)) = &self.no_mags {
            vetf_sim::inventory::loose::loosen_all([&mut item], data, *fill, self.seed);
        }
        let id = self.id();
        let loose = LooseItem { id, item, pos, yaw };
        let e = commands
            .spawn((
                Name::new(format!("Loot {id}")),
                WorldItem(loose.clone()),
                Replicate::to_clients(NetworkTarget::All),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        self.entities.insert(Thing::Item(id), e);
        self.loose.push(loose);
        id
    }

    /// Put a container in the world (everyone sees the box; its contents go only to who opens it).
    pub fn add_container(&mut self, commands: &mut Commands, mut c: Container) -> u32 {
        c.id = self.id();
        let e = commands
            .spawn((
                Name::new(format!("Container {} {}", c.id, c.name)),
                info(&c, self.scanner),
                Replicate::to_clients(NetworkTarget::All),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        self.entities.insert(Thing::Container(c.id), e);
        let id = c.id;
        self.containers.push(c);
        id
    }

    /// Player `player` opens container `cid`: the first opener rolls it (with their luck: none in the game yet), and
    /// from now on its contents go to this player's inventory view while it stays open.
    pub(crate) fn open_container(&mut self, data: &GameData, player: u64, cid: u32) {
        let HostLoot { carriers, containers, uids, seed, no_mags, .. } = self;
        if let Some(cont) = containers.iter_mut().find(|x| x.id == cid) {
            cont.open_roll(data, *seed, 0.0, uids);
            // No magazines in this match: the roll's magazines become rounds, its guns come part-filled.
            if let Some((fill, _)) = no_mags {
                let items = cont.grid.items.iter_mut().map(|p| &mut p.item);
                vetf_sim::inventory::loose::loosen_all(items, data, *fill, *seed);
            }
        }
        if let Some(c) = carriers.get_mut(&player)
            && c.open != Some(cid)
        {
            c.open = Some(cid);
            c.search = Search::default();
        }
    }

    /// Put a cabinet in the world (a container built from the kit, [`super::cabinet`]): `c` is its first compartment
    /// and what everyone sees; each further compartment is a container of its own that only its openers see. The
    /// box's tickets are dealt among them now (each empty at `empty_chance`, one always holding them), and each is
    /// rolled when first opened. No `source`: it is not in play this match (only with the loot scanner, which also
    /// leaves every compartment without a ticket shut).
    #[allow(clippy::too_many_arguments)]
    pub fn add_cabinet(
        &mut self,
        commands: &mut Commands,
        data: &GameData,
        art: &super::cabinet::Art,
        mut c: Container,
        source: Option<LootSource>,
        key: &str,
        empty_chance: f32,
    ) -> u32 {
        let parts = super::cabinet::part_spaces(data, art);
        let n = parts.iter().map(|s| *s as usize + 1).max().unwrap_or(1);
        let sources = self.compartments(data, source, key, n, empty_chance);
        let has: Vec<bool> = sources.iter().map(Option::is_some).collect();
        let mut sources = sources.into_iter();
        let (name, look, pos, yaw, size, tier) = (c.name.clone(), c.look, c.pos, c.yaw, (c.grid.w, c.grid.h), c.tier);
        c.pending = sources.next().flatten().map(|s| (s, key.to_string()));
        c.parts = parts.clone();
        c.open_parts = 0;
        if self.scanner {
            c.keep_live(&has);
        }
        let id = self.add_container(commands, c);
        let mut spaces = vec![id];
        for (i, src) in sources.enumerate().map(|(i, s)| (i + 1, s)) {
            let space_name = super::cabinet::space_name(art, &parts, &name, i as u8);
            let mut s = Container::new(self.id(), space_name, look, pos, yaw, Grid::new(size.0, size.1));
            s.tier = tier;
            s.part_of = Some(id);
            s.pending = src.map(|x| (x, space_key(key, i)));
            spaces.push(s.id);
            self.containers.push(s);
        }
        if let Some(p) = self.containers.iter_mut().find(|x| x.id == id) {
            p.spaces = spaces;
        }
        id
    }

    /// What each of a container's `n` compartments holds (`source` dealt among them; without one, nothing).
    fn compartments(
        &self,
        data: &GameData,
        source: Option<LootSource>,
        key: &str,
        n: usize,
        empty_chance: f32,
    ) -> Vec<Option<LootSource>> {
        source.map_or_else(|| vec![None; n], |s| cabinet_sources(data, &s, self.seed, key, n, empty_chance))
    }

    /// Put loot in the map's own furniture ([`vetf_sim::build_mode::Fixture`]): `boxes` are its parts in the level's
    /// frame, each a compartment of its own. `c` gives the name, the grid and the way it faces. Otherwise as
    /// [`HostLoot::add_cabinet`].
    #[allow(clippy::too_many_arguments)]
    fn add_fixture(
        &mut self,
        commands: &mut Commands,
        data: &GameData,
        mut c: Container,
        boxes: Vec<PartBox>,
        source: Option<LootSource>,
        key: &str,
        empty_chance: f32,
    ) -> u32 {
        let sources = self.compartments(data, source, key, boxes.len(), empty_chance);
        let has: Vec<bool> = sources.iter().map(Option::is_some).collect();
        let (whole, yaw, size, tier) = (c.name.clone(), c.yaw, (c.grid.w, c.grid.h), c.tier);
        let mut spaces = Vec::new();
        let mut rest = Vec::new();
        for (i, (b, src)) in boxes.iter().zip(sources).enumerate().skip(1) {
            let name = format!("{whole} · {}", b.name.to_uppercase());
            let mut s =
                Container::new(self.id(), name, ContainerLook::Prop, b.middle(), yaw, Grid::new(size.0, size.1));
            s.tier = tier;
            s.pending = src.map(|x| (x, space_key(key, i)));
            spaces.push(s.id);
            rest.push(s);
        }
        let first = &boxes[0];
        c.look = ContainerLook::Prop;
        c.prop = None;
        c.name = format!("{whole} · {}", first.name.to_uppercase());
        c.pos = first.middle();
        c.parts = (0..boxes.len() as u8).collect();
        c.boxes = boxes;
        if self.scanner {
            c.keep_live(&has);
        }
        let id = self.add_container(commands, c);
        spaces.insert(0, id);
        for s in &mut rest {
            s.part_of = Some(id);
        }
        self.containers.extend(rest);
        if let Some(p) = self.containers.iter_mut().find(|x| x.id == id) {
            p.spaces = spaces;
        }
        id
    }

    /// Whether F may work part `k` of container `cid`: always without the loot scanner, else only what is in play.
    fn may_open(&self, cid: u32, k: usize) -> bool {
        self.containers.iter().find(|c| c.id == cid).is_some_and(|c| c.part_live(k))
    }

    /// The parts a scan from `from` reaches within `range` (or, with `known_empty`, all that F could open there): what
    /// is in play, but what `player` knows to be empty.
    pub(super) fn reached(
        &self,
        player: u64,
        from: Vec3,
        range: f32,
        known_empty: bool,
    ) -> Vec<vetf_net::loot_scan::LootParts> {
        let mut out = Vec::new();
        let world = |c: &&Container| c.part_of.is_none() && c.look != ContainerLook::Wreck && c.live != 0;
        for c in self.containers.iter().filter(world).filter(|c| !self.locked.contains(&c.id)) {
            // (no container is longer than a few metres)
            if c.boxes.is_empty() && c.pos.distance_squared(from) > (range + 4.0).powi(2) {
                continue;
            }
            let space = |k: usize| {
                let s = c.parts.get(k).copied().unwrap_or(0) as usize;
                c.spaces.get(s).copied().unwrap_or(c.id)
            };
            let boxes = super::cabinet::part_boxes(c.prop.as_deref(), &c.boxes, c.pos, c.yaw);
            let counts = |k: usize| c.part_live(k) && (known_empty || !self.emptied.contains(&(player, space(k))));
            let parts = boxes.iter().enumerate().map(|(k, b)| (b.mid, counts(k)));
            let mask = vetf_sim::loot::scanner::reached(parts, from, range);
            if mask != 0 {
                out.push(vetf_net::loot_scan::LootParts { id: c.id, parts: mask });
            }
        }
        out
    }

    /// Player `player` works part `k` of cabinet `cid` (F): a shut part opens, and with it the compartment behind it
    /// for them (rolled if nobody has opened it yet); an open part shuts, whoever opened it, and a compartment left
    /// with no part open closes for everyone looking into it.
    pub(crate) fn work_part(&mut self, data: &GameData, player: u64, cid: u32, k: usize) {
        let Some(c) = self.containers.iter_mut().find(|x| x.id == cid) else { return };
        // The map's own furniture does not move: F only looks inside.
        if !c.boxes.is_empty() {
            let space = c.parts.get(k).and_then(|s| c.spaces.get(*s as usize)).copied();
            if let Some(space) = space {
                self.open_container(data, player, space);
            }
            return;
        }
        let open = !c.part_open(k);
        let Some(space) = c.set_part(k, open) else { return };
        let space_id = c.spaces.get(space as usize).copied().unwrap_or(cid);
        let still = c.space_open(space);
        if open {
            self.open_container(data, player, space_id);
        } else if !still {
            for carrier in self.carriers.values_mut().filter(|x| x.open == Some(space_id)) {
                carrier.open = None;
                carrier.search = Search::default();
            }
        }
    }

    /// The spots (or [`SpawnLoot::id`]s) of the containers players have open now.
    pub fn open_spots(&self) -> Vec<String> {
        let whole = |id: u32| self.containers.iter().find(|c| c.id == id).and_then(|c| c.part_of).unwrap_or(id);
        self.carriers.values().filter_map(|c| self.spot_of.get(&whole(c.open?)).cloned()).collect()
    }

    fn take_loose(&mut self, commands: &mut Commands, id: u32) -> Option<LooseItem> {
        let i = self.loose.iter().position(|l| l.id == id)?;
        if let Some(e) = self.entities.remove(&Thing::Item(id)) {
            commands.entity(e).try_despawn();
        }
        self.seen_by.retain(|(item, _), _| *item != id);
        Some(self.loose.remove(i))
    }

    /// Fresh ids for items that come from outside (a [`SpawnWhat::Items`]).
    fn renumber(&mut self, mut items: Vec<Item>) -> Vec<Item> {
        for i in &mut items {
            i.uid = self.uids.fresh();
        }
        items
    }

    /// The key items in `player`'s link pocket.
    pub fn pocketed(&self, player: u64) -> impl Iterator<Item = &str> {
        self.carriers.get(&player).into_iter().flat_map(|c| &c.inv.link.items).filter_map(|p| match &p.item.kind {
            vetf_sim::inventory::ItemKind::Key(id) => Some(id.as_str()),
            _ => None,
        })
    }

    /// Two finds for `player`: a key in the link pocket and one in the bay.
    #[cfg(test)]
    pub fn give_for_test(&mut self, player: u64) {
        let c = self.carriers.get_mut(&player).expect("a carrier");
        c.inv.bay.items.clear();
        for (id, grid) in [("pocket", &mut c.inv.link), ("bay", &mut c.inv.bay)] {
            let item = Item::new(self.uids.fresh(), vetf_sim::inventory::ItemKind::Key(id.into()));
            grid.items.push(vetf_sim::inventory::Placed { x: 0, y: 0, rotated: false, item });
        }
        c.inv.rev = c.inv.rev.wrapping_add(1);
    }

    /// How many times the level's loot was laid out: a new layout has new containers.
    pub fn generation(&self) -> u64 {
        self.raids
    }

    /// Move container `cid` (and a cabinet's further compartments) to `pos`, where everyone sees it.
    pub fn move_container(&mut self, cid: u32, pos: Vec3, shown: &mut Query<&mut WorldContainer>) {
        let Some(c) = self.containers.iter_mut().find(|c| c.id == cid) else { return };
        if c.pos == pos {
            return;
        }
        c.pos = pos;
        let spaces = c.spaces.clone();
        for s in self.containers.iter_mut().filter(|c| spaces.contains(&c.id)) {
            s.pos = pos;
        }
        if let Some(e) = self.entities.get(&Thing::Container(cid))
            && let Ok(mut w) = shown.get_mut(*e)
        {
            w.pos = pos;
        }
    }

    fn clear(&mut self, commands: &mut Commands) {
        for e in self.entities.values() {
            commands.entity(*e).try_despawn();
        }
        self.entities.clear();
        self.spot_of.clear();
        self.locked.clear();
        self.emptied.clear();
        self.containers.clear();
        self.loose.clear();
        self.seen_by.clear();
        for c in self.carriers.values_mut() {
            c.open = None;
        }
    }
}

/// A cabinet (its parts' state everyone sees), not one of its further compartments.
fn is_cabinet(c: &Container) -> bool {
    !c.parts.is_empty() && c.part_of.is_none()
}

/// Whether everyone is told that a container is empty: with the loot scanner a wreck only, or an empty mark would tell
/// which furniture had been in play.
fn tells_empty(c: &Container, scanner: bool) -> bool {
    !scanner || c.look == ContainerLook::Wreck
}

/// A container as everyone sees it (`scanner`: the match has the loot scanner).
fn info(c: &Container, scanner: bool) -> WorldContainer {
    WorldContainer {
        id: c.id,
        name: c.name.clone(),
        tier: c.tier,
        look: c.look,
        prop: c.prop.clone(),
        pos: c.pos,
        yaw: c.yaw,
        empty: tells_empty(c, scanner) && c.pending.is_none() && c.grid.items.is_empty(),
        parts_open: c.open_parts,
        boxes: c.boxes.clone(),
    }
}

fn forget(mut loot: ResMut<HostLoot>) {
    *loot = HostLoot::default();
}

fn receive_requests(
    mut links: Query<(Entity, &mut MessageReceiver<InvRequest>), With<ClientOf>>,
    mut kits: Query<(Entity, &mut MessageReceiver<KitOffer>), With<ClientOf>>,
    mut loot: ResMut<HostLoot>,
) {
    for (link, mut rx) in &mut kits {
        for KitOffer(kit) in rx.receive() {
            match kit {
                Some(kit) => loot.offers.insert(link, kit),
                None => loot.offers.remove(&link),
            };
        }
    }
    for (link, mut rx) in &mut links {
        for r in rx.receive() {
            loot.requests.push((link, r));
        }
    }
}

/// A level's loot spots: the spots and groups, their frame's origin and the map's prop instance ids.
struct LevelSpots {
    spots: Vec<LootSpot>,
    groups: Vec<LootGroup>,
    origin: [f64; 3],
    props: Vec<String>,
}

/// The level's loot spots: the extraction map's placements, or a code-built map's `maps/<id>/loot.ron`
/// (design/systems/LOOT_SPAWNS.md).
fn level_spots(level: &str, extraction: Option<&crate::extraction::CurrentExtraction>) -> Option<LevelSpots> {
    if let Some(map) = extraction.filter(|_| crate::extraction::is_extraction(level)) {
        let p = &map.0.placements;
        let props = p.instances.iter().map(|i| i.id.clone()).collect();
        return Some(LevelSpots {
            spots: p.loot_spots.clone(),
            groups: p.loot_groups.clone(),
            origin: p.origin,
            props,
        });
    }
    let p = super::spawn_file::load(level)?;
    // (with the spots the map's movers carry: SKYFOOT's climber pods)
    let mut spots = p.loot_spots;
    spots.extend(vetf_sim::raid::riders::extra_spots(level));
    Some(LevelSpots { spots, groups: p.loot_groups, origin: p.origin, props: Vec::new() })
}

/// A point dropped onto the floor (or whatever is under it).
fn on_floor(level: &vetf_sim::level::Level, at: Vec3) -> Vec3 {
    LootFile::rest_point(&level.world, at + Vec3::Y * 0.2)
}

/// Lay out the level's loot whenever the level, the phase or the rules change; then any [`SpawnLoot`].
#[allow(clippy::too_many_arguments)]
fn lay_out(
    data: Res<Data>,
    rules: Res<LootRules>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    extraction: Option<Res<crate::extraction::CurrentExtraction>>,
    mut spawns: MessageReader<SpawnLoot>,
    mut loot: ResMut<HostLoot>,
    mut commands: Commands,
) {
    let Some(level) = level else {
        spawns.clear();
        return;
    };
    // No magazines in this match (the battle royale): what is laid or rolled from now on has none.
    let want = rules.loose.map(|l| l.gun_fill);
    if loot.no_mags.as_ref().map(|(f, _)| *f) != want {
        loot.no_mags = want.map(|f| (f, data.0.clone()));
    }
    let key = (level.name.clone(), matches.iter().next().map(|m| m.phase), rules.enabled, rules.scanner);
    if loot.key.as_ref() != Some(&key) {
        loot.clear(&mut commands);
        loot.key = Some(key);
        loot.scanner = rules.scanner;
        loot.raids = loot.raids.wrapping_add(1);
        loot.seed = match_seed(loot.raids);
        if rules.enabled
            && let Some(at) = level_spots(&level.name, extraction.as_deref())
        {
            let modes: Vec<&str> = rules.spot_modes.iter().map(String::as_str).collect();
            let n = lay_spots(&data, &level, &at, &modes, &mut loot, &mut commands);
            info!(
                "loot: {} containers and {} loose items from {n} spots (seed {})",
                loot.containers.len(),
                loot.loose.len(),
                loot.seed
            );
        }
    }
    if !rules.enabled {
        spawns.clear();
        return;
    }
    for s in spawns.read() {
        spawn(&data, &level, s, &mut loot, &mut commands);
    }
}

/// For a picture (`capture`, nobody hosts): the level's loot as a raid with this seed lays it, or none.
pub(super) fn lay_still(
    In(seed): In<Option<u64>>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    extraction: Option<Res<crate::extraction::CurrentExtraction>>,
    mut loot: ResMut<HostLoot>,
    mut commands: Commands,
) {
    loot.clear(&mut commands);
    let (Some(seed), Some(level)) = (seed, level) else { return };
    loot.scanner = true;
    loot.seed = seed;
    if let Some(at) = level_spots(&level.name, extraction.as_deref()) {
        let rules = LootRules::default();
        let modes: Vec<&str> = rules.spot_modes.iter().map(String::as_str).collect();
        lay_spots(&data, &level, &at, &modes, &mut loot, &mut commands);
    }
}

/// A match's seed: the clock and the match number, so matches differ.
fn match_seed(n: u64) -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    now ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// A spot's yaw (radians): its `yaw_deg` (0 = its front to the east, 90 = north), else one from its id.
pub fn spot_yaw(spot: &LootSpot) -> f32 {
    match spot.yaw_deg {
        Some(d) => (d as f32).to_radians(),
        None => (spot.id.len() as f32 * 1.37).rem_euclid(std::f32::consts::TAU),
    }
}

/// Roll the level's spots for the match ([`vetf_sim::loot::spawns::roll_spots`]), plan each that is there and lay
/// it: containers and cabinets (not rolled yet) and ground loot. With the loot scanner every container stands, and
/// what is not in play holds nothing and cannot be opened. Returns how many spots the match's modes have.
fn lay_spots(
    data: &GameData,
    level: &vetf_sim::level::Level,
    at: &LevelSpots,
    modes: &[&str],
    loot: &mut HostLoot,
    commands: &mut Commands,
) -> usize {
    let n = at.spots.iter().filter(|s| spot_in_play(s, modes)).count();
    let laid: Vec<(LootSpot, bool)> = if loot.scanner {
        let stands = |s: &LootSpot| match data.boxes.boxes.get(&s.loot_table) {
            Some(b) => b.kind == vetf_sim::loot::boxes::BoxKind::Container,
            None => s.container_id.is_some(),
        };
        vetf_sim::loot::spawns::roll_standing(&at.spots, &at.groups, modes, loot.seed, stands)
    } else {
        let there = vetf_sim::loot::spawns::roll_spots(&at.spots, &at.groups, modes, loot.seed);
        there.into_iter().map(|s| (s, true)).collect()
    };
    for (spot, in_play) in &laid {
        let p = vetf_sim::build_mode::collision::design_to_bevy(spot.position, at.origin);
        let p = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let yaw = spot_yaw(spot);
        match plan_spot(data, spot, loot.seed, &mut loot.uids) {
            SpotPlan::Nothing => {}
            SpotPlan::Container { name, grid, tier, prop, source } => {
                let placed = spot.container_id.as_ref().is_some_and(|id| at.props.contains(id));
                let (look, pos, prop) = if placed {
                    (ContainerLook::Prop, p, None)
                } else {
                    (ContainerLook::Crate, on_floor(level, p), prop)
                };
                let mut c = Container::new(0, name, look, pos, yaw, Grid::new(grid.0, grid.1));
                c.tier = tier;
                let source = in_play.then_some(source);
                let empty = spot.part_empty_chance.map_or(data.boxes.cabinets.part_empty_chance, |e| e as f32);
                if let Some(f) = &spot.fixture {
                    c.name = f.name.clone();
                    let cid = loot.add_fixture(commands, data, c, fixture_boxes(f, at.origin), source, &spot.id, empty);
                    loot.spot_of.insert(cid, spot.id.clone());
                    continue;
                }
                c.prop = prop.clone();
                match prop.as_deref().and_then(super::cabinet::art) {
                    Some(art) => {
                        let cid = loot.add_cabinet(commands, data, art, c, source, &spot.id, empty);
                        loot.spot_of.insert(cid, spot.id.clone());
                    }
                    None => {
                        if loot.scanner {
                            c.keep_live(&[source.is_some()]);
                        }
                        c.pending = source.map(|s| (s, spot.id.clone()));
                        let cid = loot.add_container(commands, c);
                        loot.spot_of.insert(cid, spot.id.clone());
                    }
                }
            }
            SpotPlan::Ground { items } => {
                let r = spot.spread_m.map_or(LOOSE_SPREAD_M, |r| r as f32);
                lay_loose(level, loot, commands, items, p, yaw, r);
            }
        }
    }
    n
}

/// A fixture's parts in the level's frame.
fn fixture_boxes(f: &vetf_sim::build_mode::Fixture, origin: [f64; 3]) -> Vec<PartBox> {
    let at = |p: [f64; 3]| {
        let p = vetf_sim::build_mode::collision::design_to_bevy(p, origin);
        Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
    };
    f.parts
        .iter()
        .map(|p| {
            let (a, b) = (at(p.lo), at(p.hi));
            PartBox { name: p.name.clone(), lo: a.min(b), hi: a.max(b) }
        })
        .collect()
}

/// How far loose loot spreads round its point unless its spot says.
const LOOSE_SPREAD_M: f32 = 0.5;

fn lay_loose(
    level: &vetf_sim::level::Level,
    loot: &mut HostLoot,
    commands: &mut Commands,
    items: Vec<Item>,
    at: Vec3,
    yaw: f32,
    radius: f32,
) {
    let pts = spread(at, items.len(), radius);
    for (i, (item, p)) in items.into_iter().zip(pts).enumerate() {
        loot.lay_item(commands, item, on_floor(level, p), yaw + i as f32 * 0.9);
    }
}

/// Whether this is a raid from the menu, under way: only that brings things home.
fn raiding(matches: &Query<&MatchState>) -> bool {
    matches.iter().next().is_some_and(|m| m.settings.raid && m.phase == MatchPhase::Live)
}

/// How far beside a machine's wreck its scrap lies.
const SPILL_M: f32 = 0.7;

/// Beside something at `at`, on the first side of it with nothing in the way (none: on it).
fn beside(world: &vetf_sim::movement::collision::CollisionWorld, at: Vec3, yaw: f32) -> Vec3 {
    let from = at + Vec3::Y * 0.4;
    (0..4)
        .map(|k| Quat::from_rotation_y(yaw + k as f32 * std::f32::consts::FRAC_PI_2) * Vec3::X)
        .find(|d| world.raycast(from, *d, SPILL_M + 0.2).is_none())
        .map_or(at, |d| at + d * SPILL_M)
}

/// The machine drops that are things to carry (scrap; salvage that no material is called after is not), in stacks.
fn drop_items(drops: &[vetf_sim::machines::drops::Drop], data: &GameData, uids: &mut UidGen) -> Vec<Item> {
    use vetf_sim::inventory::{Grant, ItemDef};
    drops
        .iter()
        .filter(|d| data.inventory.material(&d.item).is_some())
        .map(|d| Grant { item: ItemDef::Material(d.item.clone()), count: d.count as u32 })
        .flat_map(|g| data.inventory.grant_items(&g, data, uids))
        .collect()
}

/// In a raid, what a destroyed machine leaves lies beside it.
fn spill(
    data: Res<Data>,
    rules: Res<LootRules>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    wrecks: Query<(&MachineMove, &MachineWreck), Added<MachineWreck>>,
    mut loot: ResMut<HostLoot>,
    mut commands: Commands,
) {
    let Some(level) = level.filter(|_| rules.enabled && raiding(&matches)) else { return };
    for (at, wreck) in &wrecks {
        let items = drop_items(&wreck.0, &data, &mut loot.uids);
        let p = beside(&level.world, at.pos, at.yaw);
        lay_loose(&level, &mut loot, &mut commands, items, p, at.yaw, LOOSE_SPREAD_M);
    }
}

/// One [`SpawnLoot`].
fn spawn(data: &GameData, level: &vetf_sim::level::Level, s: &SpawnLoot, loot: &mut HostLoot, commands: &mut Commands) {
    let key = if s.id.is_empty() { format!("spawn_{}", loot.next_id) } else { s.id.clone() };
    let at = on_floor(level, s.at);
    let container = |loot: &mut HostLoot, commands: &mut Commands, kind: &str, source: Option<LootSource>, items| {
        let spec = data.inventory.container_spec(kind);
        let mut c = Container::new(0, spec.name.clone(), ContainerLook::Crate, at, s.yaw, pack(spec.grid, items, data));
        c.prop = Some("metal_crate".into());
        // A box with a lid of its own, when all its lids open the one space.
        if let Some(art) = super::cabinet::art(kind) {
            let parts = super::cabinet::part_spaces(data, art);
            if parts.iter().all(|p| *p == 0) {
                c.prop = Some(kind.into());
                c.parts = parts;
            }
        }
        c.pending = source.map(|src| (src, key.clone()));
        let id = loot.add_container(commands, c);
        if let Some(c) = loot.containers.iter_mut().find(|c| c.id == id) {
            c.spaces = vec![id];
        }
        loot.spot_of.insert(id, key.clone());
    };
    match &s.what {
        SpawnWhat::Box(kind) => {
            let Some(bt) = data.boxes.boxes.get(kind) else {
                warn!("SpawnLoot: no box type {kind}");
                return;
            };
            let source = LootSource::Box { kind: kind.clone() };
            match bt.kind {
                vetf_sim::loot::boxes::BoxKind::Ground => {
                    let items = roll_source(data, &source, loot.seed, &key, 0.0, &mut loot.uids);
                    lay_loose(level, loot, commands, items, s.at, s.yaw, LOOSE_SPREAD_M);
                }
                vetf_sim::loot::boxes::BoxKind::Container => {
                    let mut c = Container::new(
                        0,
                        bt.name.clone(),
                        ContainerLook::Crate,
                        at,
                        s.yaw,
                        Grid::new(bt.grid.0, bt.grid.1),
                    );
                    c.prop = (!bt.prop.is_empty()).then(|| bt.prop.clone());
                    match super::cabinet::art(&bt.prop) {
                        Some(art) => {
                            let empty = data.boxes.cabinets.part_empty_chance;
                            loot.add_cabinet(commands, data, art, c, Some(source), &key, empty);
                        }
                        None => {
                            c.pending = Some((source, key));
                            loot.add_container(commands, c);
                        }
                    }
                }
            }
        }
        SpawnWhat::Table { table, tier, container: kind } => {
            if data.loot.table(table).is_none() {
                warn!("SpawnLoot: no loot table {table}");
                return;
            }
            let source = LootSource::Table { table: table.clone(), tier: *tier };
            match kind {
                Some(kind) => container(loot, commands, kind, Some(source), Vec::new()),
                None => {
                    let items = roll_source(data, &source, loot.seed, &key, 0.0, &mut loot.uids);
                    lay_loose(level, loot, commands, items, s.at, s.yaw, LOOSE_SPREAD_M);
                }
            }
        }
        SpawnWhat::Items { items, container: kind } => {
            let items = loot.renumber(items.clone());
            match kind {
                Some(kind) => container(loot, commands, kind, None, items),
                None => lay_loose(level, loot, commands, items, s.at, s.yaw, LOOSE_SPREAD_M),
            }
        }
    }
}

type PlayerRow<'a> = (
    Entity,
    &'a PlayerId,
    &'a PlayerInfo,
    &'a PlayerMove,
    &'a PlayerLook,
    &'a Vitals,
    &'a PlayerLoadout,
    &'a PlayerItems,
    Option<&'a ServerPlayer>,
    Option<&'a Carries>,
);

/// What someone carries besides their loadout, for whoever searches their wreck (a quest's docker and his chip).
#[derive(Component, Debug, Clone, Default)]
pub struct Carries(pub Vec<Item>);

/// On a dead player: the container (`WorldContainer::id`) their wreck is.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftWreck(pub u32);

/// Every player's inventory, F on loot, the requests, the searches and the wrecks.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run_players(
    data: Res<Data>,
    rules: Res<LootRules>,
    level: Option<Res<CurrentLevel>>,
    matches: Query<&MatchState>,
    players: Query<PlayerRow>,
    mut presses: MessageReader<crate::interact::InteractPressed>,
    doors: Query<&LevelDoor>,
    pickups: Res<crate::interact::HostPickups>,
    mut inventories: Query<&mut PlayerInventory>,
    mut containers_q: Query<&mut WorldContainer>,
    mut claims: ResMut<LootClaims>,
    mut loot: ResMut<HostLoot>,
    mut commands: Commands,
    raid_out: Option<Res<crate::raid::RaidOut>>,
) {
    claims.0.clear();
    let Some(level) = level.filter(|_| rules.enabled) else {
        presses.clear();
        loot.requests.clear();
        // Looting off: no inventories.
        for (_, c) in loot.carriers.drain() {
            commands.entity(c.entity).try_despawn();
        }
        return;
    };
    let data = &**data;
    let dt = data.tick_dt();
    let mode = matches.iter().next().map_or(MatchMode::Ffa, |m| m.mode);
    let raid = matches.iter().next().is_some_and(|m| m.settings.raid);
    let slots = data.rules.weapon_slots.carried(mode, raid);
    let rules_for = |l: &PlayerLoadout| Rules {
        data,
        frame: data.frame(&l.0.frame),
        primary2: slots.primary2,
        sidearm: slots.sidearm,
        loose: rules.loose.is_some(),
    };
    let loot = &mut *loot;
    // Inventories: one per player, started from the life's loadout; a death leaves a wreck.
    let live: Vec<u64> = players.iter().map(|p| p.1.0).collect();
    loot.carriers.retain(|id, c| {
        let keep = live.contains(id);
        if !keep {
            commands.entity(c.entity).try_despawn();
        }
        keep
    });
    let raiding = raiding(&matches);
    let mut wrecks: Vec<(Entity, Container)> = Vec::new();
    for (body, id, info, mv, look, v, l, _, sp, carries) in &players {
        let dead = v.health.dead;
        let link = data.inventory.link_pocket(0, 0);
        match loot.carriers.get_mut(&id.0) {
            None => {
                let inv = starting_inv(rules.start, &l.0, &rules_for(l), &mut loot.uids, link);
                let entity = spawn_inventory(&mut commands, id.0, sp, &inv);
                loot.carriers.insert(id.0, Carrier::new(inv, entity, dead));
            }
            Some(c) if dead && !c.dead => {
                // The wreck: everything but the link pocket stays where they fell. (A player who extracted took
                // their kit out: no wreck.)
                c.dead = true;
                c.open = None;
                let out = raid_out.as_ref().is_some_and(|o| o.0.contains(&id.0));
                c.end_run(out, data);
                let mut items = c.inv.strip(&data.inventory);
                for mut i in carries.map(|c| c.0.clone()).unwrap_or_default() {
                    i.uid = loot.uids.fresh();
                    items.push(i);
                }
                if raiding {
                    // and the robot itself is worth some scrap
                    let source = LootSource::Tickets { tickets: data.inventory.wreck_salvage.clone() };
                    let key = format!("wreck_{}_{}", id.0, loot.next_id);
                    items.extend(roll_source(data, &source, loot.seed, &key, 0.0, &mut loot.uids));
                }
                if rules.wrecks && !items.is_empty() && !out {
                    let grid = pack((data.inventory.wreck_cols, 1), items, data);
                    let name = format!("WRECK · {}", info.name.to_uppercase());
                    let at = on_floor(&level, mv.0.pos + Vec3::Y * 0.3);
                    wrecks.push((body, Container::new(0, name, ContainerLook::Wreck, at, look.yaw, grid)));
                }
            }
            Some(c) if !dead && c.dead => {
                // A new life: its loadout's kit, and the link pocket as it was.
                let link_grid = std::mem::replace(&mut c.inv.link, Grid::new(0, 0));
                let mut inv = starting_inv(rules.start, &l.0, &rules_for(l), &mut loot.uids, link);
                if (link_grid.w, link_grid.h) == (inv.link.w, inv.link.h) {
                    inv.link = link_grid;
                }
                inv.rev = c.inv.rev.wrapping_add(1);
                c.inv = inv;
                c.dead = false;
                c.dirty = true;
                c.seen = None;
            }
            Some(_) => {}
        }
        let HostLoot { carriers, offers, uids, .. } = &mut *loot;
        if let Some(c) = carriers.get_mut(&id.0) {
            if !raiding {
                // Time ran out with them still in there.
                c.end_run(false, data);
            } else if !c.dead && c.run.is_none() {
                let kit = sp.and_then(|sp| offers.remove(&sp.link));
                let own = kit.as_ref().and_then(|k| checked(k, &rules_for(l), uids));
                if kit.is_some() && own.is_none() {
                    warn!("{}: their own gear is not allowed; they go in with the free kit", info.name);
                }
                c.start_run(match_seed(id.0), own, data);
            }
        }
    }
    for (body, w) in wrecks {
        let id = loot.add_container(&mut commands, w);
        commands.entity(body).try_insert(LeftWreck(id));
    }
    // F: the nearest of the loot and the doors and pick-ups wins.
    let item_pts: Vec<(u32, Vec3)> = loot.loose.iter().map(|l| (l.id, l.pos)).collect();
    // (a cabinet's parts are aimed at one by one; its further compartments are not in the world)
    let cont_pts: Vec<(u32, Vec3)> = loot
        .containers
        .iter()
        .filter(|c| c.parts.is_empty() && c.part_of.is_none() && c.part_live(0) && !loot.locked.contains(&c.id))
        .map(|c| (c.id, c.pos))
        .collect();
    let cabinets: Vec<(u32, String, Vec3, f32, u32)> = loot
        .containers
        .iter()
        .filter(|c| is_cabinet(c) && !loot.locked.contains(&c.id))
        .filter_map(|c| Some((c.id, c.prop.clone()?, c.pos, c.yaw, c.open_parts)))
        .collect();
    let fixtures: Vec<(u32, f32, Vec<PartBox>)> = loot
        .containers
        .iter()
        .filter(|c| !c.boxes.is_empty() && !loot.locked.contains(&c.id))
        .map(|c| (c.id, c.yaw, c.boxes.clone()))
        .collect();
    let cabinet_reach = data.interact.reach_m + vetf_sim::inventory::world::CONTAINER_REACH_EXTRA_M;
    let all_doors: Vec<LevelDoor> = doors.iter().copied().collect();
    let mut pressed: Vec<Entity> = Vec::new();
    for p in presses.read() {
        let Ok((e, id, _, mv, look, v, l, items, _, _)) = players.get(p.player) else { continue };
        if v.health.dead || pressed.contains(&e) {
            continue;
        }
        pressed.push(e);
        let (eye, dir) = (mv.0.eye_pos(), vetf_sim::input::view_dir(look.yaw, look.pitch));
        let plain = loot_target(&data.interact, &item_pts, &cont_pts, eye, dir).map(|(t, d)| (Hit::Loot(t), d));
        let cabs = cabinets.iter().map(|(id, prop, pos, yaw, open)| (*id, prop.as_str(), *pos, *yaw, *open));
        let fixed = fixtures.iter().map(|(id, yaw, boxes)| (*id, *yaw, boxes.as_slice()));
        // (a drawer that is not in play this match is only furniture: no F, and nothing to say it was tried)
        let part = super::cabinet::aimed_part(cabs, fixed, eye, dir, cabinet_reach)
            .filter(|(id, k, _)| loot.may_open(*id, *k))
            .map(|(id, k, d)| (Hit::Part(id, k), d));
        let Some((t, d)) = (match (plain, part) {
            (Some(a), Some(b)) => Some(if b.1 < a.1 { b } else { a }),
            (a, b) => a.or(b),
        }) else {
            continue;
        };
        let other = crate::interact::door_or_pickup_reach(data, &level, &all_doors, &pickups.items, items, eye, dir);
        if other.is_some_and(|o| o < d) {
            continue;
        }
        claims.0.push(e);
        let rules = rules_for(l);
        match t {
            Hit::Part(cid, k) => loot.work_part(data, id.0, cid, k),
            Hit::Loot(LootTarget::Item(item_id)) => {
                let Some(l) = loot.loose.iter().find(|x| x.id == item_id).cloned() else { continue };
                let Some(c) = loot.carriers.get_mut(&id.0) else { continue };
                let mut inv = c.inv.clone();
                match inv.stow(l.item, &rules, &mut loot.uids) {
                    Ok(()) => {
                        inv.rev = inv.rev.wrapping_add(1);
                        c.inv = inv;
                        c.dirty = true;
                        loot.take_loose(&mut commands, item_id);
                    }
                    Err(_) => c.refused = Some((0, Refusal::NoRoom)),
                }
            }
            Hit::Loot(LootTarget::Container(cid)) => loot.open_container(data, id.0, cid),
        }
    }
    // The requests, in the order they came in.
    let by_link: HashMap<Entity, (u64, Entity)> =
        players.iter().filter_map(|p| p.8.map(|sp| (sp.link, (p.1.0, p.0)))).collect();
    let mut dropped: Vec<(u64, Item)> = Vec::new();
    for (link, req) in std::mem::take(&mut loot.requests) {
        let Some((pid, pe)) = by_link.get(&link).copied() else { continue };
        let Ok((_, _, _, _, _, v, l, _, _, _)) = players.get(pe) else { continue };
        let rules = rules_for(l);
        let HostLoot { carriers, containers, uids, .. } = &mut *loot;
        let Some(c) = carriers.get_mut(&pid) else { continue };
        c.done = req.seq;
        if v.health.dead {
            c.refused = Some((req.seq, Refusal::Gone));
            continue;
        }
        if req.op == InvOp::Close {
            c.open = None;
            c.search = Search::default();
            continue;
        }
        let open = c.open.and_then(|id| containers.iter_mut().find(|x| x.id == id));
        let result = match open {
            Some(cont) => {
                let seen = cont.seen(pid).to_vec();
                let had: Vec<Uid> = cont.grid.items.iter().map(|p| p.item.uid).collect();
                let r = c.inv.apply(req.op, &rules, uids, Some(Open { grid: &mut cont.grid, seen: &seen }));
                // What the player put in (a part off their gun too), they have searched.
                let put: Vec<Uid> = cont.grid.items.iter().map(|p| p.item.uid).filter(|u| !had.contains(u)).collect();
                for u in put {
                    cont.see(pid, u);
                }
                cont.forget_gone();
                r
            }
            None => c.inv.apply(req.op, &rules, uids, None),
        };
        match result {
            Ok(out) => {
                c.refused = None;
                c.dirty |= out.gear;
                dropped.extend(out.dropped.into_iter().map(|i| (pid, i)));
            }
            Err(r) => c.refused = Some((req.seq, r)),
        }
    }
    for (pid, item) in dropped {
        let Some((_, _, _, mv, look, ..)) = players.iter().find(|p| p.1.0 == pid) else { continue };
        let fwd = Quat::from_rotation_y(look.yaw) * Vec3::new(0.0, 0.0, -0.6);
        let at = on_floor(&level, mv.0.pos + fwd + Vec3::Y * 0.3);
        loot.lay_item(&mut commands, item, at, look.yaw);
    }
    // Searches, and containers out of reach close.
    let reach = data.interact.reach_m + vetf_sim::inventory::world::CONTAINER_REACH_EXTRA_M + 1.0;
    for (_, id, _, mv, _, v, l, _, _, _) in &players {
        let HostLoot { carriers, containers, emptied, .. } = &mut *loot;
        let Some(c) = carriers.get_mut(&id.0) else { continue };
        let Some(cid) = c.open else { continue };
        let Some(cont) = containers.iter_mut().find(|x| x.id == cid) else {
            c.open = None;
            continue;
        };
        if v.health.dead || cont.pos.distance(mv.0.eye_pos()) > reach {
            c.open = None;
            c.search = Search::default();
            continue;
        }
        // They are looking into it: they know whether it is empty.
        if cont.grid.items.is_empty() {
            emptied.insert((id.0, cid));
        } else {
            emptied.remove(&(id.0, cid));
        }
        cont.step_search(id.0, &mut c.search, dt, &data.inventory, data, data.frame(&l.0.frame));
    }
    // Replicate: the inventories (and the container each has open) to their owners, the boxes' emptiness to everyone.
    for (pid, c) in &loot.carriers {
        let view = c.open.and_then(|id| loot.containers.iter().find(|x| x.id == id)).map(|x| view_of(x, c, *pid));
        let Ok(mut pi) = inventories.get_mut(c.entity) else { continue };
        if pi.inv != c.inv
            || pi.open != view
            || pi.refused != c.refused
            || pi.done != c.done
            || pi.haul != c.haul
            || pi.own != c.own()
        {
            pi.inv = c.inv.clone();
            pi.open = view;
            pi.refused = c.refused;
            pi.done = c.done;
            pi.haul = c.haul.clone();
            pi.own = c.own();
        }
    }
    // (a cabinet is empty once every compartment is)
    let bare: HashMap<u32, bool> =
        loot.containers.iter().map(|c| (c.id, c.pending.is_none() && c.grid.items.is_empty())).collect();
    for c in &loot.containers {
        if let Some(e) = loot.entities.get(&Thing::Container(c.id))
            && let Ok(mut w) = containers_q.get_mut(*e)
        {
            let empty = if c.spaces.is_empty() {
                bare.get(&c.id).copied().unwrap_or(true)
            } else {
                c.spaces.iter().all(|s| bare.get(s).copied().unwrap_or(true))
            };
            let empty = empty && tells_empty(c, loot.scanner);
            if w.empty != empty {
                w.empty = empty;
            }
            if w.parts_open != c.open_parts {
                w.parts_open = c.open_parts;
            }
        }
    }
}

type GearRow<'a> = (&'a PlayerId, &'a mut PlayerLoadout, &'a mut PlayerWeapon, &'a mut PlayerItems, &'a mut Vitals);

/// The inventory is the gear (DIRECTION_LOG 40; INVENTORY.md sections 4 and 15): what the weapon fired and reloaded and
/// the heals and throwables used come back into the items; a gear change (a port, a pouch, a socket, the shield
/// tank) derives the life's loadout again and puts it on in place (the guns' rounds from their magazines, the fuel
/// kept as far as the new tank holds it). Another loadout put on the player (a hello, the lobby, a respawn) starts the
/// inventory again from it.
#[allow(clippy::type_complexity)]
fn sync_gear(
    data: Res<Data>,
    rules: Res<LootRules>,
    matches: Query<&MatchState>,
    mut players: Query<GearRow>,
    mut loot: ResMut<HostLoot>,
) {
    if !rules.enabled {
        return;
    }
    let data = &**data;
    let link = data.inventory.link_pocket(0, 0);
    let mode = matches.iter().next().map_or(MatchMode::Ffa, |m| m.mode);
    let raid = matches.iter().next().is_some_and(|m| m.settings.raid);
    let slots = data.rules.weapon_slots.carried(mode, raid);
    let HostLoot { carriers, uids, .. } = &mut *loot;
    for (id, mut lo, mut w, mut it, mut v) in &mut players {
        let Some(c) = carriers.get_mut(&id.0) else { continue };
        if v.health.dead || c.dead {
            continue;
        }
        // The raid's rules came or went (`crate::raid`): the same loadout, derived again (the spare shields).
        if let Some(s) = c.seen.as_mut().filter(|s| s.raid != lo.0.raid) {
            s.raid = lo.0.raid;
            c.dirty = true;
        }
        // Another loadout was put on: start again from it (the link pocket stays).
        // (An empty start and their own gear keep the inventory: the loadout is put back on from it below.)
        let own = c.own().is_some();
        let rebuilt = !own && rules.start == LootStart::Loadout && c.seen.as_ref().is_some_and(|s| *s != lo.0);
        if rebuilt {
            let frame = data.frame(&lo.0.frame);
            let r =
                Rules { data, frame, primary2: slots.primary2, sidearm: slots.sidearm, loose: rules.loose.is_some() };
            let keep = std::mem::replace(&mut c.inv.link, vetf_sim::inventory::Grid::new(0, 0));
            let mut inv = RaidInv::from_loadout(&lo.0, &r, uids, link);
            // (in a raid: handed out afresh, whatever the pocket keeps still found)
            if let Some(run) = &c.run {
                c.run = Some(Run::start(run.id, &inv, data));
            }
            if (keep.w, keep.h) == (inv.link.w, inv.link.h) {
                inv.link = keep;
            }
            inv.rev = c.inv.rev.wrapping_add(1);
            c.inv = inv;
            c.dirty = true;
            c.views = Default::default();
        }
        // A loadout put on that the inventory did not make: put the inventory's back on.
        c.dirty |= c.seen.as_ref().is_some_and(|s| *s != lo.0);
        // What the weapon did comes back into the magazines.
        if c.seen.is_some() && !rebuilt && c.seen.as_ref() == Some(&lo.0) {
            if let Some(run) = &mut c.run {
                run.recount(&c.inv, data);
            }
            let mut moved = false;
            let held = w.0.slot;
            let mut states: Vec<(vetf_sim::weapon::WeaponSlot, Vec<u16>, u8)> =
                vec![(held, w.0.rounds.clone(), w.0.loaded)];
            states.extend(w.0.stowed.iter().map(|s| (s.slot, s.rounds.clone(), s.loaded)));
            for (slot, rounds, loaded) in states {
                let Some(port) = c.map.port_of(slot) else { continue };
                if c.inv.loose_rounds {
                    // Loose rounds: the gun's magazine back into it, the rounds its reloads took out of the grids.
                    let Some(view) = c.views[gun_index(port)].as_mut() else { continue };
                    read_loose(&mut c.inv, port, view, &rounds, data);
                    continue;
                }
                let Some(view) = c.views[gun_index(port)].as_ref() else { continue };
                let before = c.inv.loaded;
                if read_rounds(&mut c.inv, port, view, &rounds, loaded) {
                    moved |= c.inv.loaded != before;
                }
            }
            c.dirty |= moved;
            // Loose rounds: rounds picked up, moved or dropped (or a magazine run dry, taking up another ammo) change
            // what the guns can reload: put the loadout on again when a gun's view is no longer what the weapon has.
            if c.inv.loose_rounds && !c.dirty {
                c.dirty = Port::GUNS.map(|p| gun_view(&c.inv, p, data)) != c.views;
            }
            // Heals and throwables used come off their stacks.
            let derived = &lo.0;
            for (i, k) in derived.kit.iter().enumerate() {
                let now = it.0.counts.get(i).copied().unwrap_or(k.count);
                if now < k.count && use_heal(&mut c.inv, &c.map, i as u8, (k.count - now) as u16) {
                    c.dirty = true;
                }
            }
            for k in
                vetf_sim::throwable::ThrowKind::ALL.into_iter().filter(|k| *k != vetf_sim::throwable::ThrowKind::Knife)
            {
                let (had, now) = (derived.throws.get(k), it.0.throw.left.get(k));
                if now < had && use_throw(&mut c.inv, k, (had - now) as u16) {
                    c.dirty = true;
                }
            }
            if let Some(run) = &mut c.run {
                run.used(&c.inv, data);
            }
        }
        if !c.dirty {
            continue;
        }
        c.dirty = false;
        let (l, map) = loadout_of(&c.inv, &lo.0, data);
        let views = Port::GUNS.map(|p| gun_view(&c.inv, p, data));
        put_on(data, &l, &map, &views, &mut w.0, &mut it.0, &mut v);
        // A raid's life starts with every shield worn full; one put on later comes empty.
        if l.raid && (rebuilt || c.seen.is_none()) {
            v.shield = vetf_sim::shield::ShieldState::full_set(&l.tanks());
        }
        if lo.0 != l {
            lo.0 = l.clone();
        }
        c.seen = Some(l);
        c.map = map;
        c.views = views;
    }
}

fn gun_index(p: Port) -> usize {
    Port::GUNS.iter().position(|g| *g == p).unwrap_or(0)
}

/// Put a derived loadout on a living player in place: each gun's rounds and loaded magazine from its view (the gun in
/// hand stays in hand when it is still worn, else the PRIMARY comes out), the heal ring's counts, the throwables (the
/// knives as they are), the shield within the new capacity.
fn put_on(
    data: &GameData,
    l: &vetf_sim::player::Loadout,
    map: &GearMap,
    views: &[Option<GunView>; 3],
    w: &mut vetf_sim::weapon::WeaponState,
    it: &mut vetf_sim::items::ItemState,
    v: &mut Vitals,
) {
    use vetf_sim::weapon::{StowedGun, WeaponState};
    let view_of = |slot| map.port_of(slot).and_then(|p| views[gun_index(p)].as_ref());
    let held = if l.gun(w.slot).is_some() { w.slot } else { vetf_sim::weapon::WeaponSlot::Primary };
    let gun = l.gun(held).unwrap_or(&l.weapon);
    let same = held == w.slot && w.rounds.len() == gun.mags.len();
    if !same {
        let fresh = WeaponState::new(data, gun);
        *w = WeaponState {
            shot_seq: w.shot_seq,
            prev_buttons: w.prev_buttons,
            sway_tick: w.sway_tick,
            slot: held,
            last_slot: held,
            stowed: std::mem::take(&mut w.stowed),
            ..fresh
        };
    }
    match view_of(held) {
        Some(view) => {
            w.rounds = view.rounds.clone();
            w.loaded = view.loaded;
        }
        // No gun at all: nothing to fire.
        None => {
            w.rounds = vec![0; gun.mags.len()];
            w.loaded = 0;
        }
    }
    let old = std::mem::take(&mut w.stowed);
    w.stowed = l
        .slots()
        .filter(|s| *s != held)
        .filter_map(|s| {
            let view = view_of(s)?;
            let prev = old.iter().find(|o| o.slot == s);
            let gun = l.gun(s)?;
            Some(StowedGun {
                slot: s,
                rounds: view.rounds.clone(),
                loaded: view.loaded,
                fire_mode: prev.map_or_else(
                    || gun.spec(data).fire_modes.first().copied().unwrap_or(vetf_sim::data::FireMode::Semi),
                    |p| p.fire_mode,
                ),
                laser_on: prev.is_none_or(|p| p.laser_on),
            })
        })
        .collect();
    // The heal ring and the throwables.
    let counts: Vec<u8> = l.kit.iter().map(|k| k.count).collect();
    if it.counts != counts {
        if it.using.is_some_and(|u| it.counts.get(u.slot as usize) != counts.get(u.slot as usize)) {
            it.using = None;
        }
        it.counts = counts;
    }
    let knives = it.throw.left.knife;
    it.throw.left = vetf_sim::throwable::ThrowKit { knife: knives, ..l.throws };
    // The fuel moves over to the new tank, as much as it holds.
    v.shield.refit(&l.tanks());
}

/// The view of container `c` for its opener `player`.
fn view_of(c: &Container, carrier: &Carrier, player: u64) -> ContainerView {
    // a cabinet's first compartment is named for its part, as the others are
    let art = c.prop.as_deref().and_then(super::cabinet::art).filter(|_| is_cabinet(c));
    let name = art.map_or_else(|| c.name.clone(), |a| super::cabinet::space_name(a, &c.parts, &c.name, 0));
    ContainerView {
        id: c.id,
        of: c.part_of.unwrap_or(c.id),
        name,
        tier: c.tier,
        look: c.look,
        grid: c.grid.clone(),
        seen: c.seen(player).to_vec(),
        search: carrier.search,
    }
}

/// A player's inventory entity: replicated to that player's client only (a bot's stays on the host).
fn spawn_inventory(commands: &mut Commands, player: u64, sp: Option<&ServerPlayer>, inv: &RaidInv) -> Entity {
    let mut e = commands.spawn((
        Name::new(format!("Inventory of {player}")),
        PlayerInventory { player, inv: inv.clone(), open: None, refused: None, done: 0, haul: None, own: None },
        DespawnOnExit(AppState::InGame),
    ));
    if let Some(sp) = sp {
        e.insert(Replicate::to_clients(NetworkTarget::Single(sp.peer)));
    }
    e.id()
}

/// How often (ticks) the loose loot's relevance is checked.
const RELEVANCE_EVERY: u32 = 6;

/// Whether a loose item at `item` is relevant to a player at `player` (within `range` m).
pub fn relevant(item: Vec3, player: Vec3, range: f32) -> bool {
    item.distance_squared(player) <= range * range
}

/// Anti-ESP: each loose item's entity reaches only the remote players within `loot_relevance_m` of it (the host's own
/// player shares the host's world).
fn relevance(
    data: Res<Data>,
    rules: Res<LootRules>,
    players: Query<(&PlayerMove, &ServerPlayer)>,
    mut loot: ResMut<HostLoot>,
    mut commands: Commands,
) {
    if !rules.enabled {
        return;
    }
    let loot = &mut *loot;
    loot.ticks = loot.ticks.wrapping_add(1);
    let fresh = loot.loose.iter().any(|l| !loot.seen_by.keys().any(|(id, _)| *id == l.id));
    if !fresh && !loot.ticks.is_multiple_of(RELEVANCE_EVERY) {
        return;
    }
    let range = data.inventory.loot_relevance_m;
    let remote: Vec<(Entity, Vec3)> =
        players.iter().filter(|(_, sp)| !sp.peer.is_local()).map(|(mv, sp)| (sp.link, mv.0.pos)).collect();
    for l in &loot.loose {
        let Some(e) = loot.entities.get(&Thing::Item(l.id)).copied() else { continue };
        for (link, pos) in &remote {
            let want = relevant(l.pos, *pos, range);
            let had = loot.seen_by.insert((l.id, *link), want);
            if had == Some(want) {
                continue;
            }
            if want {
                commands.gain_visibility(e, *link);
            } else {
                commands.lose_visibility(e, *link);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_loot_is_relevant_only_near_it() {
        let item = Vec3::new(10.0, 0.0, 10.0);
        assert!(relevant(item, Vec3::new(10.0, 0.0, 60.0), 80.0));
        assert!(!relevant(item, Vec3::new(10.0, 0.0, 100.0), 80.0));
        assert!(relevant(item, item, 0.0));
    }

    /// A machine's scrap comes out as an item, in whole stacks; its salvage is nothing to carry yet.
    #[test]
    fn a_machine_drops_what_can_be_carried() {
        use vetf_sim::inventory::ItemKind;
        let d = GameData::embedded();
        let drop = |item: &str, count| vetf_sim::machines::drops::Drop { item: item.into(), count, salvage: false };
        let max = d.inventory.material("scrap").unwrap().stack;
        let got = drop_items(&[drop("no_such_thing", 1), drop("scrap", max as u8 + 1)], &d, &mut UidGen(1));
        assert!(got.iter().all(|i| i.kind == ItemKind::Material("scrap".into())), "{got:?}");
        assert_eq!(got.iter().map(|i| i.count).collect::<Vec<_>>(), [max, 1]);
        // every machine leaves some
        let f = vetf_sim::machines::MachinesFile::embedded();
        for k in [vetf_sim::machines::Kind::Hound, vetf_sim::machines::Kind::Skitter] {
            let left = vetf_sim::machines::drops::drops(f.kind(k), 0, 7);
            assert!(!drop_items(&left, &d, &mut UidGen(1)).is_empty(), "{k:?}");
        }
    }

    /// A life starts from its loadout, or (a battle royale) with nothing but the frame: no gun, no tank, the hip kit's
    /// pouches and sockets empty, the bay and the link pocket.
    #[test]
    fn a_life_starts_from_its_loadout_or_empty() {
        let d = GameData::embedded();
        let r = Rules { data: &d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false };
        let l = vetf_sim::player::Loadout::default_for(&d, vetf_sim::data::Mode::Range);
        let full = starting_inv(LootStart::Loadout, &l, &r, &mut UidGen(1), (1, 2));
        assert!(full.port(Port::Primary).is_some());
        assert_eq!(
            full.port(Port::Tank).map(|i| i.kind.clone()),
            Some(vetf_sim::inventory::ItemKind::Tank(l.tank.grade))
        );
        let empty = starting_inv(LootStart::Empty, &l, &r, &mut UidGen(1), (1, 2));
        assert!(Port::ALL.iter().all(|p| empty.port(*p).is_none()));
        assert!(empty.pouches.iter().chain(&empty.med).chain(&empty.throws).all(Option::is_none));
        assert_eq!(empty.pouches.len(), d.inventory.hip_kit.mags as usize);
        assert_eq!((empty.link.w, empty.link.h), (1, 2));
        let (derived, map) = loadout_of(&empty, &l, &d);
        assert!(!map.armed, "unarmed until a gun is looted");
        assert_eq!(derived.tank.grade, 0, "no shield until a tank is looted");
    }

    /// No magazines (the battle royale, DESIGN_DELTAS 98): the drop's inventory is a loose-rounds one, and put on, the
    /// weapon holds the gun's own magazine (loaded, full) and the loose rounds the inventory carries; firing and a
    /// reload come back into the gun and the stacks. An empty start is a loose-rounds inventory too.
    #[test]
    fn without_magazines_the_weapon_reloads_from_the_inventory() {
        use vetf_sim::combat::Health;
        use vetf_sim::shield::ShieldState;
        use vetf_sim::weapon::{WeaponState, loose_reload};
        let d = GameData::embedded();
        let r = Rules { data: &d, frame: d.frame("standard"), primary2: false, sidearm: true, loose: true };
        let f = vetf_sim::royale::RoyaleFile::embedded();
        let l = crate::royale::host::royale_loadout(&d, &f, None);
        let mut inv = starting_inv(LootStart::Loadout, &l, &r, &mut UidGen(1), (1, 2));
        assert!(inv.loose_rounds && inv.pouches.iter().all(Option::is_none));
        assert!(starting_inv(LootStart::Empty, &l, &r, &mut UidGen(1), (1, 2)).loose_rounds);
        let (derived, map) = loadout_of(&inv, &l, &d);
        assert!(map.armed, "the drop's pistol is worn");
        let mut views = Port::GUNS.map(|p| gun_view(&inv, p, &d));
        let mut w = WeaponState::new(&d, &derived.weapon);
        let mut it = vetf_sim::items::ItemState::default();
        let mut v = Vitals {
            health: Health::new(vetf_sim::ZoneTable::splat(100.0)),
            shield: ShieldState::full(&derived.tank),
            wounds: Default::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        put_on(&d, &derived, &map, &views, &mut w, &mut it, &mut v);
        let cap = derived.weapon.mag_capacity;
        let loose = cap * (f.start.start_mags as u16 - 1);
        assert_eq!((w.rounds.clone(), w.loaded), (vec![cap, loose], 0), "a full pistol and the rest loose");
        // Fire 7, reload: the stacks give what the magazine lacks.
        w.rounds[0] -= 7;
        loose_reload(&mut w.rounds, 0, 1, cap);
        let port = map.port_of(w.slot).unwrap();
        let view = views[gun_index(port)].as_mut().unwrap();
        assert!(read_loose(&mut inv, port, view, &w.rounds, &d));
        let fresh = gun_view(&inv, port, &d).unwrap();
        assert_eq!(fresh.rounds, vec![cap, loose - 7], "the inventory agrees with the weapon");
        assert_eq!(Some(&fresh), views[gun_index(port)].as_ref(), "nothing to put on again");
    }

    /// A gear change puts the derived loadout on in place: the gun in hand stays in hand, the weapon runs on the
    /// pouches' magazines (their rounds, the loaded one), a gun put away keeps its own, the heal ring's counts follow
    /// the MED sockets, the knives stay, and the fuel stays within the new tank.
    #[test]
    fn the_inventory_is_put_on_in_place() {
        use vetf_sim::combat::Health;
        use vetf_sim::data::AmmoChoice;
        use vetf_sim::inventory::{ItemKind, MagState, default_parts};
        use vetf_sim::weapon::{WeaponSlot, WeaponState};
        let d = GameData::embedded();
        let r = Rules { data: &d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false };
        let mut uids = UidGen(1);
        let base = vetf_sim::player::Loadout::default_for(&d, vetf_sim::data::Mode::Range);
        let gun = |u: &mut UidGen, w: &str| {
            Item::new(u.fresh(), ItemKind::Gun { weapon: w.into(), parts: default_parts(&d, w), mag: None })
        };
        let mag = |u: &mut UidGen, part: &str, n: u16| {
            Item::new(u.fresh(), ItemKind::Mag(MagState { part: part.into(), ammo: AmmoChoice::STANDARD, rounds: n }))
        };
        let mut inv = RaidInv::new(&d.inventory, (1, 2));
        let mako = gun(&mut uids, "ar7_mako");
        inv.stow(mako, &r, &mut uids).unwrap();
        let m30 = mag(&mut uids, "mag_30", 21);
        inv.stow(m30, &r, &mut uids).unwrap();
        inv.loaded[0] = Some(0);
        inv.ports[Port::Tank.index()] = Some(Item::new(uids.fresh(), ItemKind::Tank(2)));
        let (l, map) = loadout_of(&inv, &base, &d);
        let views = Port::GUNS.map(|p| gun_view(&inv, p, &d));
        let mut w = WeaponState::new(&d, &l.weapon);
        let mut it = vetf_sim::items::ItemState { counts: vec![9; 4], ..Default::default() };
        it.throw.left.knife = 2;
        let mut v = Vitals {
            health: Health::new(vetf_sim::ZoneTable::splat(100.0)),
            shield: vetf_sim::shield::ShieldState { fuel: 500.0, grade: 4, ..Default::default() },
            wounds: Default::default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        put_on(&d, &l, &map, &views, &mut w, &mut it, &mut v);
        let pv = views[0].as_ref().unwrap();
        assert_eq!((w.slot, &w.rounds, w.loaded), (WeaponSlot::Primary, &pv.rounds, pv.loaded));
        assert_eq!(w.rounds[w.loaded as usize], 21, "the loaded magazine's rounds");
        assert_eq!(it.counts, l.kit.iter().map(|k| k.count).collect::<Vec<_>>(), "the heal ring = the MED sockets");
        assert_eq!(it.throw.left.knife, 2, "the knives stay");
        assert_eq!(v.shield.fuel, d.shield.capacity(2), "no more fuel than the new tank holds");
        // a pistol and its magazine: the gun in hand stays the Mako, the pistol is put away with its own rounds
        let wren = gun(&mut uids, "fp57_wren");
        inv.stow(wren, &r, &mut uids).unwrap();
        let w20 = mag(&mut uids, "wren_mag_20", 9);
        inv.stow(w20, &r, &mut uids).unwrap();
        let (l2, map2) = loadout_of(&inv, &base, &d);
        let views2 = Port::GUNS.map(|p| gun_view(&inv, p, &d));
        put_on(&d, &l2, &map2, &views2, &mut w, &mut it, &mut v);
        assert_eq!(w.slot, WeaponSlot::Primary);
        assert_eq!(w.rounds[w.loaded as usize], 21);
        let side = w.stowed.iter().find(|s| s.slot == WeaponSlot::Sidearm).expect("the pistol is put away");
        assert_eq!(side.rounds, views2[2].as_ref().unwrap().rounds);
        assert!(side.rounds.contains(&9));
    }
}
