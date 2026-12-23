//! The body shield (DIRECTION_LOG 83): one shield round the whole body that burns liquid fuel. While there is fuel in
//! the forearm tank, a hit anywhere on the body burns fuel and health takes nothing; the hit that empties the tank
//! carries its leftover on. It never refills by itself: a vial does.
//!
//! Tanks and vials share four grades (pressures), 1 to 4. A vial fills the tank up to the vial's own capacity and only
//! fits a tank of its grade or better. Numbers in `shield.ron`. The host runs the damage; [`ShieldState::gauge`] is what
//! everyone sees on the arm.

use crate::combat::Absorb;
use crate::data::{AmmoSpec, WeightClass};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Tank and vial grades: 1 to this.
pub const GRADES: u8 = 4;

/// Shields a robot can carry: the main one and its spares. One is on at a time.
pub const CELLS: usize = 3;

/// `shield.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShieldFile {
    pub capacity: [f32; GRADES as usize],
    pub weight: [WeightClass; GRADES as usize],
    pub spare: SpareRules,
}

/// The spare shields: which ports fit as one, and the switch to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpareRules {
    /// The best grade that goes in a spare's place.
    pub max_grade: u8,
    pub switch_s: f32,
    pub cooldown_s: f32,
}

const EMBEDDED: &str = include_str!("../../../assets/data/shield.ron");

impl ShieldFile {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static ShieldFile {
        static DATA: OnceLock<ShieldFile> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/shield.ron is valid"))
    }

    /// Why the numbers cannot be used, if they cannot.
    pub fn check(&self) -> Result<(), String> {
        if self.capacity[0] <= 0.0 || self.capacity.windows(2).any(|w| w[1] <= w[0]) {
            return Err("shield: every grade must hold more than the one below it".into());
        }
        let s = &self.spare;
        if !(1..=GRADES).contains(&s.max_grade) || s.switch_s <= 0.0 || s.cooldown_s < 0.0 {
            return Err("shield: a spare needs a grade that exists, a switch time and a cooldown".into());
        }
        Ok(())
    }

    /// What a full tank of `grade` holds (0: no tank).
    pub fn capacity(&self, grade: u8) -> f32 {
        slot(grade).map_or(0.0, |i| self.capacity[i])
    }

    /// The weight class of carrying a tank of `grade`.
    pub fn weight(&self, grade: u8) -> WeightClass {
        slot(grade).map_or(WeightClass::None, |i| self.weight[i])
    }

    pub fn tank(&self, grade: u8) -> Tank {
        let grade = grade.min(GRADES);
        Tank { grade, capacity: self.capacity(grade) }
    }
}

fn slot(grade: u8) -> Option<usize> {
    grade.min(GRADES).checked_sub(1).map(usize::from)
}

/// The forearm tank a robot carries. Grade 0 is no tank, so no shield.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Tank {
    pub grade: u8,
    pub capacity: f32,
}

impl Tank {
    pub const NONE: Tank = Tank { grade: 0, capacity: 0.0 };
}

/// Why a vial cannot go in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VialRefused {
    NoTank,
    /// The vial is denser than the tank can hold.
    TooDense,
    /// The tank already holds as much as this vial can push in.
    Full,
}

/// The fuel in one shield.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Cell {
    pub fuel: f32,
    /// The grade of the last vial poured in: the liquid's colour. 0 when it is empty.
    pub grade: u8,
}

/// The fuel in the shield that is on, and in the others.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ShieldState {
    pub fuel: f32,
    /// The grade of the last vial poured in: the liquid's colour. 0 when the tank is empty.
    pub grade: u8,
    /// Which of the robot's tanks is on (0: the main one).
    pub on: u8,
    /// The fuel in the others, by tank (the one that is on keeps its own in `fuel` and `grade`; its place here is empty).
    pub off: [Cell; CELLS],
}

impl ShieldState {
    /// A tank filled with its own grade.
    pub fn full(tank: &Tank) -> Self {
        Self { fuel: tank.capacity, grade: tank.grade, ..Self::default() }
    }

    /// Every tank filled with its own grade, the main one on.
    pub fn full_set(tanks: &[Tank]) -> Self {
        let mut s = Self::full(tanks.first().unwrap_or(&Tank::NONE));
        for (i, t) in tanks.iter().enumerate().take(CELLS).skip(1) {
            s.off[i] = Cell { fuel: t.capacity, grade: t.grade };
        }
        s
    }

    /// What tank `i` holds, on or off.
    pub fn cell(&self, i: usize) -> Cell {
        if i == self.on as usize {
            Cell { fuel: self.fuel, grade: self.grade }
        } else {
            self.off.get(i).copied().unwrap_or_default()
        }
    }

    /// The fuel in every tank together.
    pub fn total(&self) -> f32 {
        (0..CELLS).map(|i| self.cell(i).fuel).sum()
    }

    fn set_cell(&mut self, i: usize, c: Cell) {
        if i == self.on as usize {
            (self.fuel, self.grade) = (c.fuel, c.grade);
        } else if let Some(at) = self.off.get_mut(i) {
            *at = c;
        }
    }

    /// The tank that is on, of the ones the robot carries.
    pub fn tank_on(&self, tanks: &[Tank]) -> Tank {
        tanks.get(self.on as usize).copied().unwrap_or(Tank::NONE)
    }

    fn turn_on(&mut self, i: usize) {
        if i != self.on as usize && i < CELLS {
            let (was, c) = (self.on as usize, self.cell(i));
            self.off[was] = self.cell(was);
            self.off[i] = Cell::default();
            (self.on, self.fuel, self.grade) = (i as u8, c.fuel, c.grade);
        }
    }

    /// The tank a switch turns on: the next one round with fuel in it.
    pub fn next_on(&self, tanks: &[Tank]) -> Option<usize> {
        let n = tanks.len().min(CELLS);
        (1..n).map(|k| (self.on as usize + k) % n).find(|i| tanks[*i].grade > 0 && self.cell(*i).fuel > 0.0)
    }

    /// Switch to the next tank with fuel in it. Whether there was one.
    pub fn switch(&mut self, tanks: &[Tank]) -> bool {
        let next = self.next_on(tanks);
        if let Some(i) = next {
            self.turn_on(i);
        }
        next.is_some()
    }

    pub fn is_up(&self) -> bool {
        self.fuel > 0.0
    }

    /// How full the tank is, 0 to 1.
    pub fn level(&self, tank: &Tank) -> f32 {
        if tank.capacity > 0.0 { (self.fuel / tank.capacity).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// [`level`](Self::level) in a byte, for everyone who can see the arm: 0 only when empty, 255 only when full.
    pub fn gauge(&self, tank: &Tank) -> u8 {
        let level = self.level(tank);
        if level <= 0.0 {
            0
        } else if level >= 1.0 {
            255
        } else {
            ((level * 255.0).round() as u8).clamp(1, 254)
        }
    }

    /// The tank a vial of `vial` grade goes into now: the first one that takes it, the main one first. None takes it:
    /// why the main one does not.
    pub fn can_refill(&self, file: &ShieldFile, tanks: &[Tank], vial: u8) -> Result<usize, VialRefused> {
        let takes = |i: usize, tank: &Tank| {
            if tank.grade == 0 || vial == 0 {
                Err(VialRefused::NoTank)
            } else if vial > tank.grade {
                Err(VialRefused::TooDense)
            } else if self.cell(i).fuel >= file.capacity(vial) {
                Err(VialRefused::Full)
            } else {
                Ok(i)
            }
        };
        let mut why = Err(VialRefused::NoTank);
        for (i, t) in tanks.iter().enumerate().take(CELLS) {
            match takes(i, t) {
                Ok(i) => return Ok(i),
                no if i == 0 => why = no,
                _ => {}
            }
        }
        why
    }

    /// Pour a vial in: the tank it goes into rises to the vial's own capacity, and comes on when the one that was on is
    /// empty.
    pub fn refill(&mut self, file: &ShieldFile, tanks: &[Tank], vial: u8) -> Result<(), VialRefused> {
        let i = self.can_refill(file, tanks, vial)?;
        self.set_cell(i, Cell { fuel: file.capacity(vial).min(tanks[i].capacity), grade: vial });
        if !self.is_up() {
            self.turn_on(i);
        }
        Ok(())
    }

    /// The tanks were swapped for `tanks`: the fuel stays in its place, as much as each new one holds. The main one comes
    /// on when the one that was on is gone.
    pub fn refit(&mut self, tanks: &[Tank]) {
        for i in 0..CELLS {
            let (c, t) = (self.cell(i), tanks.get(i).copied().unwrap_or(Tank::NONE));
            self.set_cell(i, Cell { fuel: c.fuel.min(t.capacity), grade: c.grade.min(t.grade) });
        }
        if self.tank_on(tanks).grade == 0 {
            self.turn_on(0);
        }
    }

    /// Burn up to `amount` of fuel; returns what was burned and whether that emptied the tank.
    pub fn burn(&mut self, amount: f32) -> (f32, bool) {
        if self.fuel <= 0.0 || amount <= 0.0 {
            return (0.0, false);
        }
        let burned = self.fuel.min(amount);
        self.fuel -= burned;
        if self.fuel > 1e-4 {
            return (burned, false);
        }
        (self.fuel, self.grade) = (0.0, 0);
        (burned, true)
    }

    /// A bullet of `damage` (falloff, zone and ammo damage multipliers applied). While the shield is up it burns
    /// `damage x pen` of fuel (the ammo against this tank's grade) and health takes nothing; the bullet that empties
    /// the tank carries its leftover on. `bypass_roll` in [0, 1) lets a round with a bypass chance slip past.
    pub fn absorb(&mut self, tank: &Tank, damage: f32, ammo: &AmmoSpec, bypass_roll: f32) -> Absorb {
        if !self.is_up() {
            return Absorb { to_hp: damage * ammo.flesh_mult, ..Default::default() };
        }
        if bypass_roll < ammo.bypass_chance {
            return Absorb { to_hp: damage * ammo.flesh_mult, bypassed: true, ..Default::default() };
        }
        let pen = ammo.pen_for_tier(tank.grade);
        let wanted = damage * pen;
        let (absorbed, broke) = self.burn(wanted);
        let leftover = if broke && pen > 0.0 { (wanted - absorbed) / pen } else { 0.0 };
        Absorb { to_hp: leftover * ammo.flesh_mult, absorbed, broke, bypassed: false }
    }

    /// Damage that is no bullet (a blast, fire, a claw, a knife): the shield takes the `soak` share of it one for one.
    pub fn absorb_plain(&mut self, damage: f32, soak: f32) -> Absorb {
        let (absorbed, broke) = self.burn(damage * soak);
        Absorb { to_hp: damage - absorbed, absorbed, broke, bypassed: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{AmmoChoice, AmmoKind, GameData};

    fn file() -> &'static ShieldFile {
        ShieldFile::embedded()
    }

    fn standard() -> AmmoSpec {
        let d = GameData::embedded();
        d.ammo_for(d.weapon("ar7_mako").unwrap(), AmmoChoice { kind: AmmoKind::Standard, tier: 1 }).unwrap()
    }

    #[test]
    fn the_shipped_numbers_are_usable() {
        file().check().unwrap();
        assert_eq!(file().capacity(0), 0.0);
        assert_eq!(file().capacity(9), file().capacity(GRADES), "never past the best grade");
        assert_eq!(file().weight(0), WeightClass::None);
    }

    #[test]
    fn health_is_safe_until_the_tank_is_empty_and_the_leftover_carries() {
        let tank = file().tank(2);
        let mut s = ShieldState::full(&tank);
        let ammo = standard();
        let pen = ammo.pen_for_tier(2);
        let hit = (tank.capacity - 5.0) / pen;
        let a = s.absorb(&tank, hit, &ammo, 1.0);
        assert!(a.to_hp == 0.0 && !a.broke && s.is_up());
        let a = s.absorb(&tank, 15.0 / pen, &ammo, 1.0);
        assert!(a.broke && (a.absorbed - 5.0).abs() < 1e-3);
        assert!((a.to_hp - 10.0 / pen * ammo.flesh_mult).abs() < 1e-3, "{}", a.to_hp);
        assert_eq!((s.is_up(), s.gauge(&tank)), (false, 0));
        let a = s.absorb(&tank, 20.0, &ammo, 1.0);
        assert!(a.absorbed == 0.0 && !a.broke, "an empty tank stops nothing and breaks once");
        assert!((a.to_hp - 20.0 * ammo.flesh_mult).abs() < 1e-4);
    }

    #[test]
    fn no_tank_no_shield() {
        let tank = file().tank(0);
        let mut s = ShieldState::full(&tank);
        assert_eq!(tank, Tank::NONE);
        assert!(!s.is_up());
        assert_eq!(s.absorb_plain(30.0, 1.0).to_hp, 30.0);
        assert_eq!(s.refill(file(), &[tank], 1), Err(VialRefused::NoTank));
    }

    /// Three shields: a broken one leaves the robot bare until it switches, a switch goes round the ones with fuel, and
    /// what is left in each stays in it.
    #[test]
    fn a_switch_turns_on_the_next_shield_with_fuel() {
        let f = file();
        let tanks = [f.tank(4), f.tank(2), f.tank(1)];
        let mut s = ShieldState::full_set(&tanks);
        s.burn(1000.0);
        assert!(!s.is_up(), "no spare comes on by itself");
        assert!(s.switch(&tanks));
        assert_eq!((s.on, s.fuel, s.tank_on(&tanks).grade), (1, f.capacity(2), 2));
        s.burn(10.0);
        assert!(s.switch(&tanks));
        assert_eq!((s.on, s.fuel), (2, f.capacity(1)));
        assert!(s.switch(&tanks), "past the empty main one");
        assert_eq!((s.on, s.fuel), (1, f.capacity(2) - 10.0));
        s.burn(1000.0);
        s.switch(&tanks);
        s.burn(1000.0);
        assert!(!s.switch(&tanks), "all empty");
        assert!(!ShieldState::full(&tanks[0]).switch(&tanks[..1]), "one shield: nothing to switch to");
    }

    #[test]
    fn a_vial_goes_in_the_main_shield_first_and_an_empty_robot_gets_what_it_filled() {
        let f = file();
        let tanks = [f.tank(4), f.tank(2), Tank::NONE];
        let mut s = ShieldState { on: 1, ..Default::default() };
        s.refill(f, &tanks, 2).unwrap();
        assert_eq!((s.on, s.fuel), (0, f.capacity(2)), "the main one, and it is on");
        s.refill(f, &tanks, 2).unwrap();
        assert_eq!((s.on, s.cell(1).fuel), (0, f.capacity(2)), "then the spare, which stays off");
        assert_eq!(s.refill(f, &tanks, 2), Err(VialRefused::Full));
        s.refill(f, &tanks, 4).unwrap();
        assert_eq!((s.fuel, s.can_refill(f, &tanks, 4)), (f.capacity(4), Err(VialRefused::Full)));
    }

    #[test]
    fn a_shield_taken_off_takes_its_fuel_along() {
        let f = file();
        let tanks = [f.tank(3), f.tank(2), f.tank(2)];
        let mut s = ShieldState::full_set(&tanks);
        s.switch(&tanks);
        s.refit(&[f.tank(3), Tank::NONE, f.tank(1)]);
        assert_eq!((s.on, s.fuel), (0, f.capacity(3)), "the one that was on is gone: the main one");
        assert_eq!((s.cell(1).fuel, s.cell(2).fuel), (0.0, f.capacity(1)));
    }

    #[test]
    fn a_vial_fills_to_its_own_pressure_and_needs_a_tank_that_holds_it() {
        let f = file();
        let tank = f.tank(3);
        let mut s = ShieldState::default();
        assert_eq!(s.refill(f, &[tank], 4), Err(VialRefused::TooDense));
        s.refill(f, &[tank], 1).unwrap();
        assert_eq!((s.fuel, s.grade), (f.capacity(1), 1));
        assert!((s.level(&tank) - f.capacity(1) / f.capacity(3)).abs() < 1e-6, "a thin vial fills it part of the way");
        assert_eq!(s.refill(f, &[tank], 1), Err(VialRefused::Full));
        s.refill(f, &[tank], 3).unwrap();
        assert_eq!((s.gauge(&tank), s.grade), (255, 3));
        s.burn(1.0);
        assert_eq!(s.refill(f, &[tank], 2), Err(VialRefused::Full), "a thinner vial never lowers it");
        assert!(s.fuel > f.capacity(2));
    }

    #[test]
    fn a_swapped_tank_takes_what_fuel_it_can_hold() {
        let f = file();
        let mut s = ShieldState::full(&f.tank(3));
        s.refit(&[f.tank(4)]);
        assert_eq!((s.fuel, s.grade), (f.capacity(3), 3), "a bigger tank comes with no fuel of its own");
        s.refit(&[f.tank(1)]);
        assert_eq!((s.fuel, s.grade), (f.capacity(1), 1));
        s.refit(&[Tank::NONE]);
        assert_eq!(s, ShieldState::default());
    }

    #[test]
    fn the_gauge_follows_the_fuel() {
        let tank = file().tank(4);
        let mut s = ShieldState::full(&tank);
        let mut last = s.gauge(&tank);
        assert_eq!(last, 255);
        while s.is_up() {
            s.burn(0.25);
            let now = s.gauge(&tank);
            assert!(now <= last);
            assert_eq!(now == 0, !s.is_up(), "empty shows only when it is empty");
            assert!((now as f32 / 255.0 - s.level(&tank)).abs() < 0.005);
            last = now;
        }
        s.fuel = tank.capacity - 0.01;
        assert_eq!(s.gauge(&tank), 254, "full shows only when it is full");
    }

    #[test]
    fn plain_damage_takes_its_soak_share() {
        let tank = file().tank(4);
        let mut s = ShieldState::full(&tank);
        let a = s.absorb_plain(40.0, 0.5);
        assert_eq!((a.absorbed, a.to_hp), (20.0, 20.0));
        assert_eq!(s.fuel, tank.capacity - 20.0);
    }
}
