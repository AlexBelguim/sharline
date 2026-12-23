//! A builder site (design/systems/SHIP_WORKSHOP.md): a floor of squares with a main building in the middle and machines
//! round it, kept running by a balance of power. The ship is the first one (`ship.ron`); colonies are to use the same.
//!
//! - **No clock.** Building is at once. What burns fuel burns it per raid ([`Site::raid_over`]).
//! - **Three limits:** the materials raids bring home, power, and the floor, which grows with the main building's level.
//!   No machine is above that level.
//! - **Power:** a lit maker makes it. The others take it in the order they were built, each only if all it uses is left,
//!   so switching one off lets a later one run. Nothing is lost when power runs short.
//! - Squares count from the middle: the main building covers `-1..1` both ways, so a bigger floor moves nothing.

use crate::GameData;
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
    /// What it burns per raid.
    pub fuel: Stock,
}

/// A site as it is saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    /// The main building's level, from 1.
    pub level: u8,
    pub machines: Vec<Machine>,
    /// The last number given to a machine.
    last: u32,
}

impl Default for Site {
    fn default() -> Self {
        Site { level: 1, machines: Vec::new(), last: 0 }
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
}

/// Why something cannot be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum No {
    /// Off the floor, or on something else.
    Room,
    /// The main building has to be this level first.
    Level(u8),
    /// Already as high as it goes.
    Top,
    /// These are missing.
    Short(Stock),
    /// There is no such machine.
    Unknown,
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

    pub fn validate(&self, data: &GameData) -> Result<(), String> {
        let err = |s: String| Err(format!("ship.ron: {s}"));
        if self.main_size == 0 || !self.main_size.is_multiple_of(2) {
            return err("main_size must be even".into());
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
        });
        Ok(self.last)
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

    /// Take a machine down. Everything it cost to build and raise comes back, not what it burned, so a full floor or a
    /// wrong pick is never a mistake for good.
    pub fn take_down(&mut self, file: &SiteFile, stock: &mut Stock, id: u32) -> Result<(), No> {
        let i = self.machines.iter().position(|m| m.id == id).ok_or(No::Unknown)?;
        let spec = file.machine(&self.machines[i].kind).ok_or(No::Unknown)?;
        for l in spec.levels.iter().take(self.machines[i].level as usize) {
            *stock = sum(stock, &l.needs);
        }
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
        m.lit = true;
        Ok(())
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

    /// A raid is over: every running machine has burned its fuel, and takes the next load out of `stock`. One that finds
    /// none goes out. The machines that went out, by number.
    pub fn raid_over(&mut self, file: &SiteFile, stock: &mut Stock) -> Vec<u32> {
        let running = self.power(file).running;
        let mut out = Vec::new();
        for m in self.machines.iter_mut().filter(|m| running.contains(&m.id)) {
            let Some(l) = file.level_of(m) else { continue };
            if pay(stock, &l.fuel).is_err() {
                m.lit = false;
                out.push(m.id);
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "site_tests.rs"]
mod tests;
