//! A builder site (design/systems/SHIP_WORKSHOP.md): a floor of squares with a main building in the middle and machines
//! round it, kept running by a balance of power. The ship is the first one (`ship.ron`); colonies are to use the same.
//!
//! - **Building is at once, making things takes time.** A machine works through its queue while the player is away, at most
//!   [`SiteFile::queue_h`] hours ahead ([`Site::pass`]; faster during a raid, [`SiteFile::raid_speed`]). What it makes
//!   waits in it to be collected. This module has no clock of its own: the caller says what time it is.
//! - **Fuel** burns only while something is being made. Out of fuel or power, a machine waits and keeps what it has done.
//! - **Three limits:** the materials raids bring home, power, and the floor, which grows with the main building's level.
//!   No machine is above that level.
//! - **Power:** a lit maker makes it. The others take it in the order they were built, each only if all it uses is left,
//!   so switching one off lets a later one run. Nothing is lost when power runs short.
//! - Squares count from the middle: the main building covers `-1..1` both ways, so a bigger floor moves nothing.

use crate::GameData;
use crate::data::{AmmoChoice, WeaponClass};
use crate::inventory::{Grant, ItemDef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

/// Materials (`inventory.ron` `materials`) and how many of each.
pub type Stock = BTreeMap<String, u32>;

const EMBEDDED: &str = include_str!("../../../assets/data/ship.ron");

/// The file name inside the data folder.
pub const FILE: &str = "ship.ron";

/// What can be built on a site, and what it costs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteFile {
    /// The main building's side, in squares (even: it stands on the middle).
    pub main_size: u8,
    /// How many hours of work a machine takes on at once.
    pub queue_h: u32,
    /// How many times faster the machines work while the player's robot is alive in a raid.
    pub raid_speed: u32,
    /// The main building's levels, 1 first.
    pub levels: Vec<MainLevel>,
    pub machines: Vec<MachineSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MainLevel {
    /// The floor's side, in squares (even).
    pub floor: u8,
    /// What going up to this level costs.
    #[serde(default)]
    pub needs: Stock,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MachineSpec {
    pub id: String,
    pub name: String,
    /// One line for the player.
    pub does: String,
    pub size: (u8, u8),
    /// The main building's level it can be built from.
    pub opens: u8,
    /// Its levels, 1 first.
    pub levels: Vec<MachineLevel>,
    /// What it can make.
    #[serde(default)]
    pub recipes: Vec<Recipe>,
}

/// Something a machine makes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    /// The machine's level it takes.
    pub level: u8,
    pub item: ItemDef,
    /// How many come out at once. Of rounds: how many full stacks.
    pub count: u32,
    /// Rounds: the guns it can be made for, picked by the player (`item`'s own class is only the first of them).
    #[serde(default)]
    pub classes: Vec<WeaponClass>,
    pub needs: Stock,
    /// Minutes of work.
    pub minutes: u32,
}

impl Recipe {
    /// The seconds of work one takes.
    pub fn work(&self) -> u32 {
        self.minutes * 60
    }

    /// The item it gives, for guns of `class`.
    pub fn item_for(&self, class: Option<WeaponClass>) -> ItemDef {
        match (&self.item, class) {
            (ItemDef::Rounds(_, kind, tier), Some(c)) => ItemDef::Rounds(c, *kind, *tier),
            (item, _) => item.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MachineLevel {
    /// The power it makes while it is lit.
    pub makes: u32,
    /// The power it uses.
    pub uses: u32,
    /// What building it (level 1) or going up to this level costs.
    pub needs: Stock,
    /// One load of fuel, and the hours of work it lasts.
    pub fuel: Stock,
    pub burn_h: u32,
}

/// Something queued in a machine, or finished in it: a [`Recipe`], for which guns, and how many times.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub recipe: String,
    #[serde(default)]
    pub class: Option<WeaponClass>,
    pub n: u32,
}

/// A site as it is saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    /// The main building's level, from 1.
    pub level: u8,
    pub machines: Vec<Machine>,
    /// The time the machines have worked up to, in seconds since 1970 (0: they have not yet).
    time: u64,
    /// The last number given to a machine.
    last: u32,
}

impl Default for Site {
    fn default() -> Self {
        Site { level: 1, machines: Vec::new(), time: 0, last: 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    /// Its own number on this site.
    pub id: u32,
    /// Its [`MachineSpec`].
    pub kind: String,
    pub level: u8,
    /// The square of its lowest x and y.
    pub at: (i8, i8),
    /// Turned a quarter: its width and depth swapped.
    #[serde(default)]
    pub turned: bool,
    /// Switched on by the player.
    pub on: bool,
    /// Its fuel is in (always true of what burns none).
    pub lit: bool,
    /// Seconds burned of the load that is in.
    #[serde(default)]
    pub burnt: u32,
    /// What it makes, in order. Paid for already.
    #[serde(default)]
    pub jobs: Vec<Job>,
    /// Seconds of work done on the first of them.
    #[serde(default)]
    pub done: u32,
    /// What it has made, waiting to be collected.
    #[serde(default)]
    pub ready: Vec<Job>,
}

/// Why something cannot be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum No {
    /// Off the floor, or on something else.
    Room,
    /// The main building has to be this level first.
    Level(u8),
    /// The machine has to be this level first.
    Machine(u8),
    /// Its queue is full.
    Full,
    /// Already as high as it goes.
    Top,
    /// These are missing.
    Short(Stock),
    /// There is no such machine.
    Unknown,
}

/// Something that can be built or raised on a site now ([`Site::steps`]), and what it costs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The kind of machine ([`MachineSpec::id`]; none: the main building).
    pub kind: Option<String>,
    /// The level it would be.
    pub level: u8,
    pub needs: Stock,
}

/// A site's power: what is made, and what the running machines use of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Power {
    pub made: u32,
    pub used: u32,
    /// What everything switched on would use.
    pub wanted: u32,
    /// The machines that run, by number.
    pub running: Vec<u32>,
}

/// What `stock` lacks of `needs`.
pub fn short(stock: &Stock, needs: &Stock) -> Stock {
    needs
        .iter()
        .filter_map(|(id, n)| {
            let lack = n.saturating_sub(stock.get(id).copied().unwrap_or(0));
            (lack > 0).then(|| (id.clone(), lack))
        })
        .collect()
}

/// Take all of `needs` out of `stock`, or nothing.
fn pay(stock: &mut Stock, needs: &Stock) -> Result<(), No> {
    let lack = short(stock, needs);
    if !lack.is_empty() {
        return Err(No::Short(lack));
    }
    for (id, n) in needs {
        if let Some(have) = stock.get_mut(id) {
            *have -= n;
        }
    }
    Ok(())
}

/// Put `n` more of the same into a list of jobs: onto its last one when that is the same thing.
fn add(jobs: &mut Vec<Job>, recipe: &str, class: Option<WeaponClass>, n: u32) {
    match jobs.last_mut().filter(|j| j.recipe == recipe && j.class == class) {
        Some(j) => j.n += n,
        None => jobs.push(Job { recipe: recipe.to_string(), class, n }),
    }
}

fn sum(a: &Stock, b: &Stock) -> Stock {
    let mut out = a.clone();
    for (id, n) in b {
        *out.entry(id.clone()).or_default() += n;
    }
    out
}

impl SiteFile {
    /// The ship's copy compiled into the binary.
    pub fn ship() -> &'static SiteFile {
        static DATA: OnceLock<SiteFile> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/ship.ron is valid"))
    }

    /// The ship's from a data folder (tuning without a rebuild), checked.
    pub fn load_dir(dir: &Path, data: &GameData) -> Result<SiteFile, String> {
        let path = dir.join(FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file: SiteFile = ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        file.validate(data)?;
        Ok(file)
    }

    pub fn machine(&self, id: &str) -> Option<&MachineSpec> {
        self.machines.iter().find(|m| m.id == id)
    }

    /// The numbers of a machine that stands (none: this build has no such machine or level).
    pub fn level_of(&self, m: &Machine) -> Option<&MachineLevel> {
        self.machine(&m.kind)?.levels.get((m.level as usize).checked_sub(1)?)
    }

    /// The recipe of a machine's job (none: this build has no such thing).
    pub fn recipe(&self, kind: &str, id: &str) -> Option<&Recipe> {
        self.machine(kind)?.recipes.iter().find(|r| r.id == id)
    }

    /// The seconds of work left in a machine's queue.
    pub fn work_left(&self, m: &Machine) -> u32 {
        let all: u32 = m.jobs.iter().filter_map(|j| Some(self.recipe(&m.kind, &j.recipe)?.work() * j.n)).sum();
        all.saturating_sub(m.done)
    }

    /// What finished or queued things are as items.
    pub fn grants(&self, data: &GameData, kind: &str, jobs: &[Job]) -> Vec<Grant> {
        let one = |j: &Job| {
            let r = self.recipe(kind, &j.recipe)?;
            let item = r.item_for(j.class);
            let stack = match item {
                ItemDef::Rounds(c, ..) => data.inventory.rounds_stack.get(&c).copied()? as u32,
                _ => 1,
            };
            Some(Grant { item, count: r.count * j.n * stack })
        };
        jobs.iter().filter_map(one).collect()
    }

    pub fn validate(&self, data: &GameData) -> Result<(), String> {
        let err = |s: String| Err(format!("ship.ron: {s}"));
        if self.main_size == 0 || !self.main_size.is_multiple_of(2) {
            return err("main_size must be even".into());
        }
        if self.queue_h == 0 || self.raid_speed == 0 {
            return err("queue_h and raid_speed must be above 0".into());
        }
        let Some(first) = self.levels.first() else { return err("no levels".into()) };
        if !first.needs.is_empty() || first.floor <= self.main_size {
            return err("level 1 is free and its floor bigger than the main building".into());
        }
        if self.levels.iter().any(|l| !l.floor.is_multiple_of(2) || l.floor > 100)
            || self.levels.windows(2).any(|p| p[1].floor < p[0].floor)
        {
            return err("floors must be even, at most 100, and never shrink".into());
        }
        let real = |s: &Stock| s.iter().all(|(id, n)| *n > 0 && data.inventory.material(id).is_some());
        if !self.levels.iter().all(|l| real(&l.needs)) {
            return err("a level needs something that is no material".into());
        }
        for (i, m) in self.machines.iter().enumerate() {
            if self.machines[..i].iter().any(|o| o.id == m.id) {
                return err(format!("two machines are called {}", m.id));
            }
            if m.size.0 == 0 || m.size.1 == 0 || m.name.trim().is_empty() || m.levels.is_empty() {
                return err(format!("{} needs a name, a size and a level", m.id));
            }
            if m.opens == 0 || m.opens as usize > self.levels.len() || m.levels.len() > self.levels.len() {
                return err(format!("{}: the main building has no such level", m.id));
            }
            for l in &m.levels {
                if !real(&l.needs) || !real(&l.fuel) {
                    return err(format!("{} needs or burns something that is no material", m.id));
                }
                if l.makes > 0 && l.uses > 0 {
                    return err(format!("{} both makes and uses power", m.id));
                }
                if l.fuel.is_empty() != (l.burn_h == 0) || (l.makes == 0 && !l.fuel.is_empty()) {
                    return err(format!("{}: fuel is for what makes power, and needs its burn_h", m.id));
                }
            }
            for (i, r) in m.recipes.iter().enumerate() {
                let bad = |why: &str| Err(format!("ship.ron: {} {}: {why}", m.id, r.id));
                if m.recipes[..i].iter().any(|o| o.id == r.id) {
                    return bad("there are two of it");
                }
                if r.level == 0 || r.level as usize > m.levels.len() || r.name.trim().is_empty() {
                    return bad("it needs a name and a level the machine has");
                }
                if r.minutes == 0 || r.minutes > self.queue_h * 60 {
                    return bad("it must take some time, and fit the queue");
                }
                if r.needs.is_empty() || !real(&r.needs) {
                    return bad("it is not made of materials");
                }
                if !data.inventory.grant_ok(&Grant { item: r.item.clone(), count: r.count }, data) {
                    return bad("it gives no real item");
                }
                match &r.item {
                    ItemDef::Rounds(first, kind, tier) => {
                        let can = |c: &WeaponClass| {
                            data.inventory.rounds_stack.contains_key(c)
                                && data.weapons.weapons.iter().any(|w| w.cls == *c)
                                && data.ammo.resolve(*c, AmmoChoice { kind: *kind, tier: *tier }).is_some()
                        };
                        if r.classes.first() != Some(first) || !r.classes.iter().all(can) {
                            return bad(
                                "classes must start with the item's own, and all have a gun and take these rounds",
                            );
                        }
                    }
                    _ if !r.classes.is_empty() => return bad("only rounds are made for a gun"),
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

impl Site {
    /// The floor's side now, in squares.
    pub fn floor(&self, file: &SiteFile) -> u8 {
        let i = (self.level.max(1) as usize).min(file.levels.len());
        file.levels[i - 1].floor
    }

    pub fn machine(&self, id: u32) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }

    /// The squares a machine of `kind` covers at `at`: (x0, y0, x1, y1), the far ends not included.
    fn covers(file: &SiteFile, kind: &str, at: (i8, i8), turned: bool) -> Option<(i32, i32, i32, i32)> {
        let (w, h) = file.machine(kind)?.size;
        let (w, h) = if turned { (h, w) } else { (w, h) };
        Some((at.0 as i32, at.1 as i32, at.0 as i32 + w as i32, at.1 as i32 + h as i32))
    }

    /// Whether a machine of `kind` fits at `at`: on the floor, clear of the main building and every machine but `skip`.
    pub fn fits(&self, file: &SiteFile, kind: &str, at: (i8, i8), turned: bool, skip: Option<u32>) -> bool {
        let Some(me) = Self::covers(file, kind, at, turned) else { return false };
        let half = self.floor(file) as i32 / 2;
        if me.0 < -half || me.1 < -half || me.2 > half || me.3 > half {
            return false;
        }
        let clear = |o: (i32, i32, i32, i32)| me.0 >= o.2 || o.0 >= me.2 || me.1 >= o.3 || o.1 >= me.3;
        let main = file.main_size as i32 / 2;
        clear((-main, -main, main, main))
            && self
                .machines
                .iter()
                .filter(|m| Some(m.id) != skip)
                .filter_map(|m| Self::covers(file, &m.kind, m.at, m.turned))
                .all(clear)
    }

    /// The machine on square (x, y).
    pub fn on_square(&self, file: &SiteFile, x: i8, y: i8) -> Option<&Machine> {
        let (x, y) = (x as i32, y as i32);
        self.machines.iter().find(|m| {
            Self::covers(file, &m.kind, m.at, m.turned)
                .is_some_and(|(x0, y0, x1, y1)| x >= x0 && x < x1 && y >= y0 && y < y1)
        })
    }

    /// Build a machine, its first fuel included. Its number.
    pub fn build(
        &mut self,
        file: &SiteFile,
        stock: &mut Stock,
        kind: &str,
        at: (i8, i8),
        turned: bool,
    ) -> Result<u32, No> {
        let spec = file.machine(kind).ok_or(No::Unknown)?;
        if self.level < spec.opens {
            return Err(No::Level(spec.opens));
        }
        if !self.fits(file, kind, at, turned, None) {
            return Err(No::Room);
        }
        pay(stock, &sum(&spec.levels[0].needs, &spec.levels[0].fuel))?;
        self.last += 1;
        self.machines.push(Machine {
            id: self.last,
            kind: kind.to_string(),
            level: 1,
            at,
            turned,
            on: true,
            lit: true,
            burnt: 0,
            jobs: Vec::new(),
            done: 0,
            ready: Vec::new(),
        });
        Ok(self.last)
    }

    /// What can be done next: the main building's next level, the next level of every machine it lets go up, and every
    /// kind it opens that does not stand here yet (its first fuel included).
    pub fn steps(&self, file: &SiteFile) -> Vec<Step> {
        let main = file.levels.get(self.level as usize).map(|l| (None, self.level + 1, l.needs.clone()));
        let up = self.machines.iter().filter(|m| m.level < self.level).filter_map(|m| {
            let l = file.machine(&m.kind)?.levels.get(m.level as usize)?;
            Some((Some(m.kind.clone()), m.level + 1, l.needs.clone()))
        });
        let new = file
            .machines
            .iter()
            .filter(|s| s.opens <= self.level && !self.machines.iter().any(|m| m.kind == s.id))
            .map(|s| (Some(s.id.clone()), 1, sum(&s.levels[0].needs, &s.levels[0].fuel)));
        main.into_iter().chain(up).chain(new).map(|(kind, level, needs)| Step { kind, level, needs }).collect()
    }

    /// How many of each material are still to be found for all of [`Site::steps`], past what is in `stock`.
    pub fn wants(&self, file: &SiteFile, stock: &Stock) -> Stock {
        short(stock, &self.steps(file).iter().fold(Stock::new(), |all, s| sum(&all, &s.needs)))
    }

    /// Put a machine somewhere else, for nothing.
    pub fn shift(&mut self, file: &SiteFile, id: u32, at: (i8, i8), turned: bool) -> Result<(), No> {
        let kind = self.machine(id).ok_or(No::Unknown)?.kind.clone();
        if !self.fits(file, &kind, at, turned, Some(id)) {
            return Err(No::Room);
        }
        let m = self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?;
        (m.at, m.turned) = (at, turned);
        Ok(())
    }

    /// Take a machine up a level.
    pub fn upgrade(&mut self, file: &SiteFile, stock: &mut Stock, id: u32) -> Result<(), No> {
        let main = self.level;
        let m = self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?;
        let next = file.machine(&m.kind).ok_or(No::Unknown)?.levels.get(m.level as usize).ok_or(No::Top)?;
        if m.level >= main {
            return Err(No::Level(m.level + 1));
        }
        pay(stock, &next.needs)?;
        m.level += 1;
        Ok(())
    }

    /// Take the main building up a level: more floor, and higher machines.
    pub fn upgrade_main(&mut self, file: &SiteFile, stock: &mut Stock) -> Result<(), No> {
        let next = file.levels.get(self.level as usize).ok_or(No::Top)?;
        pay(stock, &next.needs)?;
        self.level += 1;
        Ok(())
    }

    /// Take a machine down. Everything it cost to build and raise comes back, and what its queue was paid with, not what
    /// it burned, so a full floor or a wrong pick is never a mistake for good. [`Site::collect`] what it made first: that
    /// goes with it.
    pub fn take_down(&mut self, file: &SiteFile, stock: &mut Stock, id: u32) -> Result<(), No> {
        let i = self.machines.iter().position(|m| m.id == id).ok_or(No::Unknown)?;
        let spec = file.machine(&self.machines[i].kind).ok_or(No::Unknown)?;
        for l in spec.levels.iter().take(self.machines[i].level as usize) {
            *stock = sum(stock, &l.needs);
        }
        while self.cancel(file, stock, id).is_ok() {}
        self.machines.remove(i);
        Ok(())
    }

    /// Switch a machine on or off.
    pub fn switch(&mut self, id: u32, on: bool) -> Result<(), No> {
        self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?.on = on;
        Ok(())
    }

    /// Put fuel into a machine that went out.
    pub fn refuel(&mut self, file: &SiteFile, stock: &mut Stock, id: u32) -> Result<(), No> {
        let m = self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?;
        if m.lit {
            return Ok(());
        }
        pay(stock, &file.level_of(m).ok_or(No::Unknown)?.fuel)?;
        (m.lit, m.burnt) = (true, 0);
        Ok(())
    }

    /// Put one more of a recipe at the end of a machine's queue, and pay for it.
    pub fn queue(
        &mut self,
        file: &SiteFile,
        stock: &mut Stock,
        id: u32,
        recipe: &str,
        class: Option<WeaponClass>,
    ) -> Result<(), No> {
        let m = self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?;
        let r = file.recipe(&m.kind, recipe).ok_or(No::Unknown)?;
        if class.map_or(!r.classes.is_empty(), |c| !r.classes.contains(&c)) {
            return Err(No::Unknown);
        }
        if m.level < r.level {
            return Err(No::Machine(r.level));
        }
        if file.work_left(m) + r.work() > file.queue_h * 3600 {
            return Err(No::Full);
        }
        pay(stock, &r.needs)?;
        add(&mut m.jobs, recipe, class, 1);
        Ok(())
    }

    /// Take the last thing out of a machine's queue. What it was paid with comes back.
    pub fn cancel(&mut self, file: &SiteFile, stock: &mut Stock, id: u32) -> Result<(), No> {
        let m = self.machines.iter_mut().find(|m| m.id == id).ok_or(No::Unknown)?;
        let last = m.jobs.last_mut().ok_or(No::Unknown)?;
        if let Some(r) = file.recipe(&m.kind, &last.recipe) {
            *stock = sum(stock, &r.needs);
        }
        last.n = last.n.saturating_sub(1);
        if last.n == 0 {
            m.jobs.pop();
        }
        if m.jobs.is_empty() {
            m.done = 0;
        }
        Ok(())
    }

    /// Take out what a machine has made ([`SiteFile::grants`] says which items that is).
    pub fn collect(&mut self, id: u32) -> Vec<Job> {
        self.machines.iter_mut().find(|m| m.id == id).map_or(Vec::new(), |m| std::mem::take(&mut m.ready))
    }

    /// Whether a machine has something to make.
    pub fn busy(&self) -> bool {
        self.machines.iter().any(|m| m.on && !m.jobs.is_empty())
    }

    /// The machines that are making something now, by number: they have a job, and power.
    pub fn working(&self, file: &SiteFile) -> Vec<u32> {
        let running = self.power(file).running;
        let can = |m: &&Machine| {
            running.contains(&m.id) && m.jobs.first().is_some_and(|j| file.recipe(&m.kind, &j.recipe).is_some())
        };
        self.machines.iter().filter(can).map(|m| m.id).collect()
    }

    /// It is `now` (seconds since 1970): the machines have worked `speed` times as long as it was since the last time.
    /// A clock that was set back only starts from there. True: something was finished, or fuel was used up.
    pub fn pass(&mut self, file: &SiteFile, stock: &mut Stock, now: u64, speed: u32) -> bool {
        let gone = if self.time == 0 { 0 } else { now.saturating_sub(self.time) };
        self.time = now;
        self.work(file, stock, gone.saturating_mul(speed as u64))
    }

    /// Let the machines work for `secs` seconds. Fuel comes out of `stock`, load by load.
    fn work(&mut self, file: &SiteFile, stock: &mut Stock, mut secs: u64) -> bool {
        let mut news = false;
        if self.busy() {
            // what went out burns again once there is fuel
            for i in 0..self.machines.len() {
                if self.machines[i].on && !self.machines[i].lit {
                    news |= self.refuel(file, stock, self.machines[i].id).is_ok();
                }
            }
        }
        while secs > 0 {
            let working = self.working(file);
            if working.is_empty() {
                break;
            }
            let power = self.power(file).running;
            // up to the next thing that is finished, or the next load that is used up
            let left = |m: &Machine| {
                let l = file.level_of(m)?;
                if working.contains(&m.id) {
                    let r = file.recipe(&m.kind, &m.jobs.first()?.recipe)?;
                    Some(r.work().saturating_sub(m.done))
                } else {
                    let burns = power.contains(&m.id) && !l.fuel.is_empty();
                    burns.then(|| (l.burn_h * 3600).saturating_sub(m.burnt))
                }
            };
            let step = self.machines.iter().filter_map(left).min().unwrap_or(0).min(secs.min(u32::MAX as u64) as u32);
            secs -= step as u64;
            for m in &mut self.machines {
                let Some(l) = file.level_of(m) else { continue };
                if working.contains(&m.id) {
                    m.done += step;
                    let job = &mut m.jobs[0];
                    if file.recipe(&m.kind, &job.recipe).is_some_and(|r| m.done >= r.work()) {
                        (m.done, news) = (0, true);
                        add(&mut m.ready, &job.recipe, job.class, 1);
                        job.n = job.n.saturating_sub(1);
                        if job.n == 0 {
                            m.jobs.remove(0);
                        }
                    }
                } else if power.contains(&m.id) && !l.fuel.is_empty() {
                    m.burnt += step;
                    if m.burnt >= l.burn_h * 3600 {
                        (m.burnt, news) = (0, true);
                        m.lit = pay(stock, &l.fuel).is_ok();
                    }
                }
            }
        }
        news
    }

    pub fn power(&self, file: &SiteFile) -> Power {
        let mut p = Power::default();
        let on: Vec<_> =
            self.machines.iter().filter(|m| m.on).filter_map(|m| file.level_of(m).map(|l| (m, l))).collect();
        for (m, l) in on.iter().filter(|(m, l)| l.makes > 0 && m.lit) {
            p.made += l.makes;
            p.running.push(m.id);
        }
        for (m, l) in on.iter().filter(|(_, l)| l.makes == 0) {
            p.wanted += l.uses;
            if m.lit && p.used + l.uses <= p.made {
                p.used += l.uses;
                p.running.push(m.id);
            }
        }
        p
    }
}

#[cfg(test)]
#[path = "site_tests.rs"]
mod tests;
