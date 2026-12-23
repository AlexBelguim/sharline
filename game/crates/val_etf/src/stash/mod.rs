//! The stash (design/systems/SHIP_WORKSHOP.md, build order step 1): what the player's raids brought home, kept in
//! `stash.ron` in the config folder. The host says what each raid brought ([`vetf_net::Haul`]); each player's own game
//! puts it away here, once.
//!
//! - Each item is a line of its own, so one that this build cannot read (made by another version) stays as it is and
//!   costs nothing else. A file that cannot be read at all is set aside, never written over.
//! - The ship's workshop ([`Site`]) is kept in the same file, so what a machine cost and the machine are saved together.
//! - What the player packs onto the robot ([`Stash::kit`]; INVENTORY.md section 10) goes into the next raid
//!   ([`KitOffer`]). It leaves the stash as the raid starts ([`Stash::out`], saved at once, so nothing is ever there
//!   twice) and comes back as it was carried out; a death brings only the link pocket's things back.
//! - With nothing on the robot they go in with the free kit, which stays behind.
//! - Someone who quits in the middle of a raid (or whose game stops) loses what they took, but for what was in the link
//!   pocket when they went in. What they found is gone.

use crate::AppState;
use crate::config::Data;
use bevy::prelude::*;
use lightyear::prelude::{Client, Controlled, MessageSender};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use vetf_net::{Haul, KitOffer, MatchPhase, MatchState, PlayerId, PlayerInventory, ReliableChannel};
use vetf_sim::GameData;
use vetf_sim::inventory::kit::{home, load_up, packed};
use vetf_sim::inventory::raid::{Open, Rules};
use vetf_sim::inventory::{Grid, InvOp, Item, ItemKind, Placed, RaidInv, Refusal, Uid, UidGen};
use vetf_sim::site::{Site, SiteFile, Stock};

/// The file's name in the config folder.
pub const FILE: &str = "stash.ron";

pub struct StashPlugin;

impl Plugin for StashPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Stash::load(&crate::user_config::config_dir()))
            .init_resource::<LastHaul>()
            .add_systems(Startup, open_stash)
            .add_systems(Update, (offer, take_out, put_away).chain().run_if(in_state(AppState::InGame)))
            .add_systems(Update, run_ship)
            .add_systems(OnExit(AppState::InGame), (|mut last: ResMut<LastHaul>| last.0 = None, left));
    }
}

/// How many items (a stack is one: no round counts) the raid just over brought home (none: no raid of theirs is over).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct LastHaul(pub Option<usize>);

#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stash {
    /// Raids they got out of (the link pocket and the stash grow with it: `inventory.ron`).
    pub extracts: u32,
    /// The last raid put away.
    last: u64,
    /// The last id given to an item.
    uids: Uid,
    /// The items, each in RON.
    items: Vec<String>,
    /// Where the items lie in the stash's grid: the cell, and whether they are turned. One that is not in here gets the
    /// first free place.
    at: BTreeMap<Uid, (u8, u8, bool)>,
    /// What is on the robot (a [`RaidInv`] in RON; empty: nothing).
    kit: String,
    /// The raid the robot is out on with the player's own gear, and what was on it.
    out: Option<(u64, String)>,
    /// They got the starter stash (`inventory.ron` `starter`).
    started: bool,
    /// The ship's workshop.
    ship: Site,
    /// There is a file that could neither be read nor set aside: leave it alone.
    #[serde(skip)]
    keep_file: bool,
}

impl Stash {
    /// The saved stash. A file that cannot be read is renamed, so saving does not lose it.
    fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                warn!("{}: {e}", path.display());
                String::new()
            }
        };
        ron::from_str(&text).unwrap_or_else(|e| {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let aside = dir.join(format!("stash.unread-{now}.ron"));
            warn!("{}: {e}; set aside as {}", path.display(), aside.display());
            let moved = std::fs::rename(&path, &aside);
            if let Err(e) = &moved {
                warn!("{}: {e}; nothing is saved this time", path.display());
            }
            Self { keep_file: moved.is_err(), ..default() }
        })
    }

    /// Written beside the old file and then put in its place, so a crash leaves one or the other.
    fn save(&self, dir: &Path) -> Result<(), String> {
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).map_err(|e| e.to_string())?;
        let (path, new) = (dir.join(FILE), dir.join("stash.ron.new"));
        std::fs::create_dir_all(dir)
            .and_then(|_| std::fs::write(&new, text))
            .and_then(|_| std::fs::rename(&new, &path))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The items this build can read.
    pub fn items(&self) -> Vec<Item> {
        self.items.iter().filter_map(|t| ron::from_str(t).ok()).collect()
    }

    pub fn ship(&self) -> &Site {
        &self.ship
    }

    /// The ship materials in here.
    pub fn stock(&self) -> Stock {
        let mut out = Stock::new();
        for i in self.items() {
            if let ItemKind::Material(id) = i.kind {
                *out.entry(id).or_default() += i.count as u32;
            }
        }
        out
    }

    /// What the ship still needs, and how many of each, past what is in here: for the mark on an item. It does not know
    /// what the robot carries in a raid.
    #[allow(dead_code)] // the inventory draws it next
    pub fn ship_wants(&self) -> Stock {
        self.ship.wants(SiteFile::ship(), &self.stock())
    }

    /// Work on the ship (`f`), paying with the materials in here. What `f` takes out of the stock leaves the stash, and
    /// what it puts in comes into it.
    pub fn work<R>(&mut self, data: &GameData, f: impl FnOnce(&mut Site, &mut Stock) -> R) -> R {
        let before = self.stock();
        let mut after = before.clone();
        let out = f(&mut self.ship, &mut after);
        for (id, now) in after {
            let was = before.get(&id).copied().unwrap_or(0);
            self.spend(&id, was.saturating_sub(now));
            let mut more = now.saturating_sub(was);
            let mut item = Item { uid: 0, kind: ItemKind::Material(id), count: 1 };
            let max = item.stack_max(&data.inventory).max(1) as u32;
            while more > 0 {
                let n = more.min(max);
                item.count = n as u16;
                self.put(&item, data);
                more -= n;
            }
        }
        out
    }

    /// It is `now` ([`now`]): the ship's machines have worked since the last time. True: something was finished or burned.
    pub fn pass(&mut self, data: &GameData, now: u64, speed: u32) -> bool {
        self.work(data, |ship, stock| ship.pass(SiteFile::ship(), stock, now, speed))
    }

    /// Put away what a machine has made.
    pub fn collect(&mut self, data: &GameData, id: u32) {
        let Some(kind) = self.ship.machine(id).map(|m| m.kind.clone()) else { return };
        let made = self.ship.collect(id);
        for g in SiteFile::ship().grants(data, &kind, &made) {
            for item in data.inventory.grant_items(&g, data, &mut UidGen::default()) {
                self.put(&item, data);
            }
        }
    }

    /// Take `n` of a material out, from the smallest stacks first.
    fn spend(&mut self, id: &str, mut n: u32) {
        let mut stacks: Vec<(usize, Item)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, t)| Some((i, ron::from_str::<Item>(t).ok()?)))
            .filter(|(_, i)| i.kind == ItemKind::Material(id.to_string()))
            .collect();
        stacks.sort_by_key(|(_, i)| i.count);
        let mut gone = Vec::new();
        for (at, mut item) in stacks {
            let k = n.min(item.count as u32);
            n -= k;
            item.count -= k as u16;
            if item.count == 0 {
                gone.push(at);
            } else {
                self.items[at] = line(&item);
            }
        }
        gone.sort_unstable();
        for at in gone.into_iter().rev() {
            self.items.remove(at);
        }
    }

    /// Put `haul` away, onto the stacks there are. False: it is in here already.
    pub fn take(&mut self, haul: &Haul, data: &GameData) -> bool {
        if haul.id == self.last {
            return false;
        }
        self.last = haul.id;
        self.extracts += haul.out as u32;
        if let Some(kit) = &haul.kit {
            self.out = None;
            self.set_kit(kit.clone(), true);
        }
        for item in &haul.items {
            self.put(item, data);
        }
        true
    }

    /// Put one item (or stack) in, onto the stacks there are.
    fn put(&mut self, item: &Item, data: &GameData) {
        let max = item.stack_max(&data.inventory);
        let mut left = item.count;
        for text in &mut self.items {
            let Some(mut h) = ron::from_str::<Item>(text)
                .ok()
                .filter(|h| left > 0 && h.stacks_with(item, &data.inventory) && h.count < max)
            else {
                continue;
            };
            let n = left.min(max - h.count);
            h.count += n;
            left -= n;
            *text = line(&h);
        }
        if left > 0 {
            self.uids += 1;
            self.items.push(line(&Item { uid: self.uids, kind: item.kind.clone(), count: left }));
        }
    }

    /// The starter stash, once.
    fn start(&mut self, data: &GameData) -> bool {
        if self.started {
            return false;
        }
        self.started = true;
        for item in data.inventory.starter_items(data, &mut UidGen::default()) {
            self.put(&item, data);
        }
        true
    }

    // ------------------------------------------------------------------------------------------ the robot

    /// What is on the robot, with the link pocket as big as it is by now.
    pub fn kit(&self, data: &GameData) -> RaidInv {
        self.read_kit(&self.kit, data)
    }

    fn read_kit(&self, text: &str, data: &GameData) -> RaidInv {
        let (w, h) = data.inventory.link_pocket(self.extracts, 0);
        let mut kit = ron::from_str::<RaidInv>(text).unwrap_or_else(|_| RaidInv::new(&data.inventory, (w, h)));
        if kit.link.w <= w && kit.link.h <= h {
            (kit.link.w, kit.link.h) = (w, h);
        }
        kit
    }

    /// `fresh`: it comes from a raid, with the host's ids.
    fn set_kit(&mut self, mut kit: RaidInv, fresh: bool) {
        if fresh {
            let mut uids = UidGen(self.uids);
            kit.renumber(&mut uids);
            self.uids = uids.0;
        }
        // One this build cannot read (another version's) is kept as a line of the stash.
        if !self.kit.is_empty() && ron::from_str::<RaidInv>(&self.kit).is_err() {
            self.items.push(std::mem::take(&mut self.kit));
        }
        self.kit = ron::to_string(&kit).expect("a kit is plain data");
    }

    /// The robot goes out on raid `id` with what is on it.
    fn go(&mut self, id: u64) {
        self.out = Some((id, std::mem::take(&mut self.kit)));
    }

    /// The raid it was out on is over and nothing came back from it: only what they put in the link pocket is kept.
    fn settle(&mut self, data: &GameData) -> bool {
        let Some((_, text)) = self.out.take() else { return false };
        let left = home(&self.read_kit(&text, data), false, data);
        // (something new on the robot already: the pocket's things go into the stash)
        if packed(&self.kit(data)) || !self.kit(data).link.is_empty() {
            for p in left.link.items {
                self.put(&p.item, data);
            }
        } else {
            self.set_kit(left, true);
        }
        true
    }

    // ------------------------------------------------------------------------------------------ the grid

    /// The stash as a grid, and what does not fit in it any more (it stays in the stash all the same).
    pub fn grid(&self, data: &GameData) -> (Grid, Vec<Item>) {
        let inv = &data.inventory;
        let mut g = Grid::new(inv.stash.cols, inv.stash_rows(self.extracts));
        let mut loose = Vec::new();
        for item in self.items() {
            match self.at.get(&item.uid) {
                Some((x, y, turned)) => {
                    loose.extend(g.place(item, *x, *y, *turned, inv, data).err());
                }
                None => loose.push(item),
            }
        }
        let mut over = Vec::new();
        for item in loose {
            match g.first_fit(item.size(inv, data), inv, data) {
                Some((x, y, rotated)) => g.items.push(Placed { x, y, rotated, item }),
                None => over.push(item),
            }
        }
        (g, over)
    }

    /// The stash's items are `grid`'s and `over` now (what this build cannot read stays).
    fn set_grid(&mut self, grid: Grid, over: Vec<Item>) {
        self.items.retain(|t| ron::from_str::<Item>(t).is_err());
        self.at = grid.items.iter().map(|p| (p.item.uid, (p.x, p.y, p.rotated))).collect();
        self.items.extend(grid.items.iter().map(|p| line(&p.item)));
        self.items.extend(over.iter().map(line));
    }

    /// A move between the robot and the stash, by the raid's own rules (the stash is the open container, and all of it is
    /// searched). A refused one changes nothing.
    pub fn apply(&mut self, op: InvOp, rules: &Rules) -> Result<(), Refusal> {
        let data = rules.data;
        let (mut kit, (mut grid, over)) = (self.kit(data), self.grid(data));
        let seen: Vec<Uid> = grid.items.iter().map(|p| p.item.uid).collect();
        let mut uids = UidGen(self.uids);
        let done = kit.apply(op, rules, &mut uids, Some(Open { grid: &mut grid, seen: &seen }))?;
        load_up(&mut kit, rules, &mut uids);
        self.uids = uids.0;
        self.set_grid(grid, over);
        self.set_kit(kit, false);
        // (nothing is ever thrown away here: what a move pushed out goes back into the stash)
        for item in done.dropped {
            self.put(&item, data);
        }
        Ok(())
    }

    /// Stacks joined up and everything laid out by kind.
    pub fn tidy(&mut self, data: &GameData) {
        let (mut grid, over) = self.grid(data);
        if grid.tidy(&data.inventory, data) {
            self.set_grid(grid, over);
        }
    }

    /// Write the stash to its file. Scripted runs (screenshots, tests on the desktop) leave the player's alone.
    pub fn keep(&self, cli: &crate::config::Cli) {
        if !cli.automated()
            && !self.keep_file
            && let Err(e) = self.save(&crate::user_config::config_dir())
        {
            warn!("cannot save the stash: {e}");
        }
    }
}

/// A made-up stash for the pages' pictures (`ui_sheet.rs`): the starter one, and after a few raids with the robot packed.
pub fn sample(data: &GameData, played: bool) -> Stash {
    let mut s = Stash::default();
    s.start(data);
    if !played {
        return s;
    }
    let gun = |id: &str| {
        let parts = vetf_sim::inventory::default_parts(data, id);
        ItemKind::Gun { weapon: id.into(), parts, mag: None }
    };
    let (part, scrap) = (|id: &str| ItemKind::Part(id.into()), |id: &str| ItemKind::Material(id.into()));
    let found = [
        (gun("dm4_heron"), 1),
        (gun("wr8_walrus"), 1),
        (gun("hc50_mastiff"), 1),
        (part("optic_holo"), 1),
        (part("optic_4x"), 1),
        (part("optic_reddot"), 1),
        (part("supp_556"), 1),
        (part("optic_thermal"), 1),
        (scrap("beam_coil"), 1),
        (scrap("control_core"), 1),
        (scrap("machine_part"), 2),
        (scrap("scrap"), 17),
        (ItemKind::Heal("trauma_kit".into()), 1),
        (ItemKind::Heal("vial_3".into()), 2),
        (ItemKind::Tank(3), 1),
        (ItemKind::Rig("rig_medic".into()), 1),
        (ItemKind::Rig("rig_courier".into()), 1),
    ];
    for (kind, count) in found {
        s.put(&Item { uid: 0, kind, count }, data);
    }
    s.tidy(data);
    let slots = data.rules.weapon_slots.extraction;
    let rules =
        Rules { data, frame: data.frame("android"), primary2: slots.primary2, sidearm: slots.sidearm, loose: false };
    let mut pack = |f: &dyn Fn(&ItemKind) -> bool| {
        if let Some(uid) = s.items().iter().find(|i| f(&i.kind)).map(|i| i.uid) {
            let _ = s.apply(InvOp::Quick { uid }, &rules);
        }
    };
    pack(&|k| *k == ItemKind::Rig("rig_sling".into()));
    pack(&|k| matches!(k, ItemKind::Bag { .. }));
    pack(&|k| matches!(k, ItemKind::Tank(1)));
    pack(&|k| matches!(k, ItemKind::Gun { weapon, .. } if weapon == "ar7_mako"));
    pack(&|k| matches!(k, ItemKind::Gun { weapon, .. } if weapon == "fp57_wren"));
    for m in ["mag_30", "mag_30", "wren_mag_20"] {
        pack(&|k| matches!(k, ItemKind::Mag(s) if s.part == m));
    }
    pack(&|k| *k == ItemKind::Heal("gauze".into()));
    pack(&|k| *k == ItemKind::Heal("vial_1".into()));
    pack(&|k| *k == ItemKind::Throw(vetf_sim::throwable::ThrowKind::Smoke));
    s
}

impl Stash {
    /// More parts in a made-up stash.
    pub fn more(&mut self, parts: &[&str], data: &GameData) {
        for id in parts {
            self.put(&Item { uid: 0, kind: ItemKind::Part((*id).into()), count: 1 }, data);
        }
    }
}

fn line(i: &Item) -> String {
    ron::to_string(i).expect("an item is plain data")
}

/// The first time: the starter stash. A raid the game stopped in the middle of is over.
fn open_stash(cli: Res<crate::config::Cli>, data: Res<Data>, mut stash: ResMut<Stash>) {
    let settled = stash.settle(&data);
    if stash.start(&data) || settled {
        stash.keep(&cli);
    }
}

/// They left the match: a raid they were still in is over.
fn left(cli: Res<crate::config::Cli>, data: Res<Data>, mut stash: ResMut<Stash>) {
    if stash.out.is_some() && stash.settle(&data) {
        stash.keep(&cli);
    }
}

/// Before a raid the host hears what is on the robot, and again whenever that changes.
fn offer(
    data: Res<Data>,
    stash: Res<Stash>,
    me: Query<&PlayerId, With<Controlled>>,
    matches: Query<(Entity, &MatchState)>,
    mut senders: Query<&mut MessageSender<KitOffer>, With<Client>>,
    mut told: Local<Option<(Entity, MatchPhase, String)>>,
) {
    let Some((e, m)) = matches.iter().next().filter(|(_, m)| m.settings.raid && !me.is_empty()) else {
        *told = None;
        return;
    };
    if told.as_ref().is_some_and(|(o, p, t)| *o == e && *p == m.phase && *t == stash.kit) {
        return;
    }
    *told = Some((e, m.phase, stash.kit.clone()));
    let kit = Some(stash.kit(&data)).filter(packed);
    for mut s in &mut senders {
        s.send::<ReliableChannel>(KitOffer(kit.clone()));
    }
}

/// The raid started with their own gear: it is out of the stash from here on, whatever happens to the game.
fn take_out(
    cli: Res<crate::config::Cli>,
    me: Query<&PlayerId, With<Controlled>>,
    inventories: Query<&PlayerInventory>,
    mut stash: ResMut<Stash>,
) {
    let Some(me) = me.iter().next() else { return };
    let Some(id) = inventories.iter().find(|i| i.player == me.0).and_then(|i| i.own) else { return };
    if id != stash.last && stash.out.as_ref().is_none_or(|(o, _)| *o != id) {
        stash.go(id);
        stash.keep(&cli);
    }
}

/// The player's own raid is over: what it brought goes into the stash.
fn put_away(
    cli: Res<crate::config::Cli>,
    data: Res<Data>,
    me: Query<&PlayerId, With<Controlled>>,
    inventories: Query<&PlayerInventory>,
    mut stash: ResMut<Stash>,
    mut last: ResMut<LastHaul>,
) {
    let Some(me) = me.iter().next() else { return };
    let Some(inv) = inventories.iter().find(|i| i.player == me.0) else { return };
    let brought = |h: &Haul| h.items.len() + h.kit.as_ref().map_or(0, |k| k.items().len());
    last.set_if_neq(LastHaul(inv.haul.as_ref().map(brought)));
    let Some(haul) = inv.haul.as_ref().filter(|h| h.id != stash.last) else { return };
    stash.take(haul, &data);
    info!("stash: {} things brought home ({})", brought(haul), if haul.out { "out" } else { "the link pocket" });
    stash.keep(&cli);
}

/// The time the ship goes by: seconds since 1970.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The ship's machines work on, in the menu and in a match, and faster while the player's robot is alive in a raid.
/// What they did while the game was off comes with the first go.
fn run_ship(
    (time, mut next, mut kept): (Res<Time<Real>>, Local<f32>, Local<f32>),
    (cli, data): (Res<crate::config::Cli>, Res<Data>),
    me: Query<&PlayerId, With<Controlled>>,
    matches: Query<&MatchState>,
    inventories: Query<&PlayerInventory>,
    mut stash: ResMut<Stash>,
) {
    let t = time.elapsed_secs();
    if t < *next {
        return;
    }
    *next = t + 1.0;
    let raid = matches.iter().any(|m| m.settings.raid && m.phase == MatchPhase::Live);
    let alive = |me: &PlayerId| inventories.iter().any(|i| i.player == me.0 && i.haul.is_none());
    let fast = raid && me.iter().any(alive);
    let speed = if fast { SiteFile::ship().raid_speed } else { 1 };
    // only news lays the pages again
    let s = stash.bypass_change_detection();
    let news = s.pass(&data, now(), speed);
    // the time off is counted from the last save, at the slow speed: a crash in a raid costs a minute of the fast one
    if news || (fast && s.ship.busy() && t > *kept + 60.0) {
        *kept = t;
        s.keep(&cli);
    }
    if news {
        stash.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::inventory::{GridRef, ItemKind, Place};

    fn gauze(count: u16) -> Item {
        Item { uid: 1, kind: ItemKind::Heal("gauze".into()), count }
    }

    fn haul(id: u64, out: bool, items: Vec<Item>) -> Haul {
        Haul { id, out, items, kit: None }
    }

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vetf_stash_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_haul_is_put_away_once_and_stacks_up() {
        let d = GameData::embedded();
        let max = gauze(1).stack_max(&d.inventory);
        assert!(max > 1);
        let mut s = Stash::default();
        assert!(s.take(&haul(7, true, vec![gauze(max - 1)]), &d));
        assert!(!s.take(&haul(7, true, vec![gauze(max - 1)]), &d), "the same raid again");
        assert!(s.take(&haul(8, false, vec![gauze(2)]), &d));
        assert_eq!(s.items().iter().map(|i| i.count).collect::<Vec<_>>(), [max, 1]);
        assert_eq!(s.extracts, 1, "the second was a death");
        let ids: Vec<_> = s.items().iter().map(|i| i.uid).collect();
        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn the_stash_is_saved_and_an_item_nobody_knows_stays() {
        let (d, at) = (GameData::embedded(), dir("saved"));
        let mut s = Stash::load(&at);
        assert_eq!(s, Stash::default());
        s.items.push("(uid:1,kind:Moonstone(3),count:1)".into());
        s.take(&haul(7, true, vec![gauze(1)]), &d);
        s.save(&at).unwrap();
        s.save(&at).unwrap();
        let back = Stash::load(&at);
        assert_eq!(back, s);
        assert_eq!((back.items.len(), back.items().len()), (2, 1));
        let _ = std::fs::remove_dir_all(&at);
    }

    fn rules(d: &GameData) -> Rules<'_> {
        Rules { data: d, frame: d.frame("android"), primary2: true, sidearm: true, loose: false }
    }

    /// Everything there is, on the robot and in the stash, stacks added up.
    fn all(s: &Stash, d: &GameData) -> BTreeMap<String, u32> {
        let mut out = BTreeMap::new();
        let kit = s.kit(d);
        for i in s.items().iter().chain(kit.items().into_iter().map(|(_, i)| i)) {
            let kind = match &i.kind {
                ItemKind::Gun { weapon, .. } => weapon.clone(),
                ItemKind::Bag { id, .. } => id.clone(),
                k => format!("{k:?}"),
            };
            *out.entry(kind).or_default() += i.count as u32;
        }
        out
    }

    /// The starter stash, with a gun, its magazine, an upgrade, a backpack, a heal and a full safe pocket on the robot.
    fn packed_robot(d: &GameData) -> Stash {
        let mut s = Stash::default();
        assert!(s.start(d) && !s.start(d), "once");
        let had = all(&s, d);
        let r = rules(d);
        let quick = |s: &mut Stash, f: &dyn Fn(&ItemKind) -> bool| {
            let uid = s.items().iter().find(|i| f(&i.kind)).expect("the starter has one").uid;
            s.apply(InvOp::Quick { uid }, &r).unwrap();
        };
        quick(&mut s, &|k| matches!(k, ItemKind::Rig(_)));
        quick(&mut s, &|k| matches!(k, ItemKind::Bag { .. }));
        quick(&mut s, &|k| matches!(k, ItemKind::Gun { weapon, .. } if weapon == "ar7_mako"));
        quick(&mut s, &|k| matches!(k, ItemKind::Mag(m) if m.part == "mag_30"));
        quick(&mut s, &|k| *k == ItemKind::Heal("field_dressing".into()));
        let vial = s.items().iter().find(|i| i.kind == ItemKind::Heal("vial_1".into())).unwrap().uid;
        let to = Place::Cell { grid: GridRef::Link, x: 0, y: 0, rotated: false };
        s.apply(InvOp::Move { uid: vial, to }, &r).unwrap();
        assert_eq!(all(&s, d), had, "nothing made, nothing lost");
        s
    }

    #[test]
    fn packing_the_robot_moves_things_and_makes_none() {
        let d = GameData::embedded();
        let mut s = packed_robot(&d);
        let kit = s.kit(&d);
        assert!(packed(&kit) && kit.bag_grid().is_some() && !kit.link.is_empty());
        assert_eq!(kit.loaded[0], Some(0), "the gun has its magazine in");
        // ids are never the same twice, and every item has its place
        let mut ids: Vec<Uid> = s.items().iter().map(|i| i.uid).chain(kit.items().iter().map(|(_, i)| i.uid)).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
        let (g, over) = s.grid(&d);
        assert_eq!((g.items.len(), over.len()), (s.items().len(), 0));
        // what was put somewhere stays there; a refused move changes nothing
        let p = g.items.iter().find(|p| matches!(p.item.kind, ItemKind::Tank(_))).unwrap();
        let far = Place::Cell { grid: GridRef::Container, x: 9, y: 39, rotated: false };
        let before = all(&s, &d);
        s.apply(InvOp::Move { uid: p.item.uid, to: far }, &rules(&d)).unwrap();
        let at = s.grid(&d).0.find(p.item.uid).map(|p| (p.x, p.y));
        assert_eq!(at, Some((9, 39)));
        let was = s.clone();
        let no = Place::Cell { grid: GridRef::Container, x: 200, y: 39, rotated: false };
        s.apply(InvOp::Move { uid: p.item.uid, to: no }, &rules(&d)).unwrap_err();
        assert_eq!(s, was);
        s.tidy(&d);
        assert_eq!(all(&s, &d), before);
        // and it is read back as it was
        let back: Stash = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert_eq!((all(&back, &d), back.kit(&d)), (before, s.kit(&d)));
    }

    /// Out: what is on the robot is not in the stash while it is away. Home: it is on the robot again, with what it found.
    #[test]
    fn own_gear_goes_out_and_comes_home() {
        let d = GameData::embedded();
        let mut s = packed_robot(&d);
        let had = all(&s, &d);
        let kit = s.kit(&d);
        s.go(7);
        assert!(!packed(&s.kit(&d)), "it is out");
        assert!(all(&s, &d).values().sum::<u32>() < had.values().sum::<u32>());
        let back = Haul { id: 7, out: true, items: vec![], kit: Some(home(&kit, true, &d)) };
        assert!(s.take(&back, &d));
        assert_eq!(all(&s, &d), had);
        assert!(!s.take(&back, &d) && !s.settle(&d), "once");
        assert_eq!(s.extracts, 1);
    }

    #[test]
    fn a_death_or_a_crash_keeps_only_the_safe_pocket() {
        let d = GameData::embedded();
        let left = |s: &Stash| {
            let kit = s.kit(&d);
            (packed(&kit), kit.link.items.iter().map(|p| p.item.kind.clone()).collect::<Vec<_>>())
        };
        let vial = (false, vec![ItemKind::Heal("vial_1".into())]);
        let mut s = packed_robot(&d);
        let (kit, stays) = (s.kit(&d), s.items());
        s.go(7);
        let mut crashed = s.clone();
        s.take(&Haul { id: 7, out: false, items: vec![], kit: Some(home(&kit, false, &d)) }, &d);
        assert_eq!(left(&s), vial);
        assert_eq!(s.items(), stays, "what stayed at home is untouched");
        assert!(crashed.settle(&d) && !crashed.settle(&d));
        assert_eq!(left(&crashed), vial);
        assert_eq!(crashed.items(), stays);
    }

    /// More than the stash holds: it is all still there, and comes in as room is made.
    #[test]
    fn a_full_stash_loses_nothing() {
        let d = GameData::embedded();
        let mut s = Stash::default();
        let gun = || ItemKind::Gun { weapon: "ar7_mako".into(), parts: vec![], mag: None };
        for _ in 0..45 {
            s.put(&Item::new(0, gun()), &d);
        }
        let (g, over) = s.grid(&d);
        assert_eq!((g.items.len(), over.len()), (40, 5));
        let uid = g.items[0].item.uid;
        s.apply(InvOp::Quick { uid }, &rules(&d)).unwrap();
        let (g, over) = s.grid(&d);
        assert_eq!((g.items.len(), over.len()), (40, 4), "one went onto the robot");
        assert_eq!(s.items().len(), 44);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_set_aside() {
        let at = dir("broken");
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join(FILE), "(extracts: 4, items: [").unwrap();
        assert_eq!(Stash::load(&at), Stash::default());
        let left: Vec<_> = std::fs::read_dir(&at).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(left.len(), 1);
        assert_eq!(std::fs::read_to_string(&left[0]).unwrap(), "(extracts: 4, items: [");
        let _ = std::fs::remove_dir_all(&at);
    }

    /// Building on the ship takes its price out of the stash, and both are saved and read back together.
    #[test]
    fn the_ship_is_paid_out_of_the_stash() {
        let data = GameData::embedded();
        let f = SiteFile::ship();
        let scrap = |count| Item { uid: 1, kind: ItemKind::Material("scrap".into()), count };
        let mut s = Stash::default();
        s.take(&haul(1, true, vec![scrap(10), scrap(4), Item::new(2, ItemKind::Tank(1))]), &data);
        assert_eq!(s.stock()["scrap"], 14);
        let l = &f.machine("furnace").unwrap().levels[0];
        let price = l.needs["scrap"] + l.fuel["scrap"];
        let id = s.work(&data, |ship, stock| ship.build(f, stock, "furnace", (1, 1), false)).unwrap();
        assert_eq!(s.stock()["scrap"], 14 - price);
        assert_eq!(s.items().iter().filter(|i| i.kind == ItemKind::Tank(1)).count(), 1, "nothing else is spent");
        // one they cannot pay for takes nothing
        s.work(&data, |ship, stock| ship.build(f, stock, "constructor", (-4, -4), false)).unwrap_err();
        assert_eq!(s.stock()["scrap"], 14 - price);
        let back: Stash = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.ship().machines.len(), 1);
        // taking it down brings the scrap back, onto the stack that is left
        s.work(&data, |ship, stock| ship.take_down(f, stock, id)).unwrap();
        assert_eq!(s.stock()["scrap"], 14 - l.fuel["scrap"]);
        // what a still makes is put away with the rest, once
        let still = s.work(&data, |ship, stock| {
            stock.insert("scrap".into(), 20);
            ship.build(f, stock, "furnace", (1, 1), false).unwrap();
            let still = ship.build(f, stock, "vial_still", (-4, -4), false).unwrap();
            ship.queue(f, stock, still, "vial_1", None).unwrap();
            still
        });
        assert!(!s.pass(&data, 1000, 1) && s.pass(&data, 1000 + 3600, 1));
        s.collect(&data, still);
        s.collect(&data, still);
        let vials =
            s.items().iter().filter(|i| i.kind == ItemKind::Heal("vial_1".into())).map(|i| i.count).sum::<u16>();
        assert_eq!(vials, 2);
        // a stash saved before there was a ship
        let old: Stash = ron::from_str("(extracts: 2, last: 5, uids: 0, items: [])").unwrap();
        assert_eq!(old.ship(), &Site::default());
    }
}
