//! The stash (design/systems/SHIP_WORKSHOP.md, build order step 1): what the player's raids brought home, kept in
//! `stash.ron` in the config folder. The host says what each raid brought ([`vetf_net::Haul`]); each player's own game
//! puts it away here, once.
//!
//! - Each item is a line of its own, so one that this build cannot read (made by another version) stays as it is and
//!   costs nothing else. A file that cannot be read at all is set aside, never written over.
//! - The ship's workshop ([`Site`]) is kept in the same file, so what a machine cost and the machine are saved together.
//! - Someone who quits in the middle of a raid brings nothing home, the link pocket included: the host drops them.

use crate::AppState;
use crate::config::Data;
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use serde::{Deserialize, Serialize};
use std::path::Path;
use vetf_net::{Haul, PlayerId, PlayerInventory};
use vetf_sim::GameData;
use vetf_sim::inventory::{Item, ItemKind, Uid};
use vetf_sim::site::{Site, SiteFile, Stock};

/// The file's name in the config folder.
pub const FILE: &str = "stash.ron";

pub struct StashPlugin;

impl Plugin for StashPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Stash::load(&crate::user_config::config_dir()))
            .init_resource::<LastHaul>()
            .add_systems(Update, put_away.run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), |mut last: ResMut<LastHaul>| last.0 = None);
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

fn line(i: &Item) -> String {
    ron::to_string(i).expect("an item is plain data")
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
    last.set_if_neq(LastHaul(inv.haul.as_ref().map(|h| h.items.len())));
    let Some(haul) = inv.haul.as_ref().filter(|h| h.id != stash.last) else { return };
    stash.take(haul, &data);
    // The raid's fuel is burned, and the next load comes out of what is in the stash now.
    let out = stash.work(&data, |ship, stock| ship.raid_over(SiteFile::ship(), stock));
    if !out.is_empty() {
        info!("ship: {} machines ran out of fuel", out.len());
    }
    info!("stash: {} stacks brought home ({})", haul.items.len(), if haul.out { "out" } else { "the link pocket" });
    stash.keep(&cli);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::inventory::ItemKind;

    fn gauze(count: u16) -> Item {
        Item { uid: 1, kind: ItemKind::Heal("gauze".into()), count }
    }

    fn haul(id: u64, out: bool, items: Vec<Item>) -> Haul {
        Haul { id, out, items }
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
        // a stash saved before there was a ship
        let old: Stash = ron::from_str("(extracts: 2, last: 5, uids: 0, items: [])").unwrap();
        assert_eq!(old.ship(), &Site::default());
    }
}
