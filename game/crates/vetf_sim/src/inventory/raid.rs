//! A player's inventory in a looting match (design/systems/INVENTORY.md sections 3-5, 7, 9 and 15): the gear ports, the
//! rig's magazine pouches and MED and THROW sockets, the rig's pouch grid, the backpack, the bay and the link pocket; the
//! container the player has open; and every move between them.
//!
//! - **The host owns it.** A client asks for a move ([`InvOp`]); the host runs [`RaidInv::apply`] (the one rule
//!   function) and the result replicates back to the owner. Refusals say why ([`Refusal`]).
//! - **Ports** ([`Port`]): PRIMARY, PRIMARY 2 and SIDEARM take guns the frame can hold in that slot (and the mode
//!   carries), RIG a rig, BACKPACK a backpack, TANK a shield tank.
//! - **The shield tank** (DIRECTION_LOG 83) is worn in the TANK port. The fuel in it is the player's, not the item's: a
//!   swapped tank takes over what it can hold, a tank on the ground is empty.
//! - **Fitting** ([`InvOp::Fit`]): a part dropped on a gun goes on it (one per category); the part it replaces goes
//!   where the new one came from (the same container or grid cells), else the first free place the player has (the rig
//!   grid, the backpack, the bay), else the ground at their feet. A magazine dropped on a worn gun becomes its loaded
//!   magazine the same way. A gun in a port never holds a magazine itself: its magazine
//!   stays in the pouch it came from, marked loaded ([`RaidInv::loaded`]); a gun that comes in with a magazine puts it in
//!   a free pouch (else the first grid it fits). Taking the gun out takes its magazine with it.
//! - **The rig** sets how many pouches and sockets there are ([`RigSlots`]): the frame's hip kit without one. A rig comes
//!   off (or is swapped for a smaller one) only when the pouches and sockets it takes away, and its pouch grid, are
//!   empty.
//! - **Pouches** hold a magazine or a stack of shells; **MED** sockets a healing stack; **THROW** sockets a throwable
//!   stack.
//! - **Grids** hold anything that fits, except a backpack with something in it (one level of nesting); the link pocket
//!   takes small things only ([`Item::fits_link`]).
//! - **Stacks** merge when dropped on one another (the rest goes back where it came from); a move onto an occupied port
//!   or socket swaps the two when the other can go back to the source.
//! - **The open container** ([`GridRef::Container`]): only items the player has searched can be taken.
//! - **Loose rounds** ([`RaidInv::loose_rounds`], the battle royale: DESIGN_DELTAS 98): no magazines. A gun keeps its
//!   own magazine inside it (its default one: the capacity is the gun's), rounds lie loose in the grids, and a reload
//!   takes them from there (`inventory::gear`). The pouches take nothing, and magazines are neither loaded, fitted nor
//!   unloaded. A MAG EXTENDER fits onto a gun only here (`inventory::extender`): one per gun, the old one back like a
//!   replaced part, and the rounds past a smaller capacity back to loose rounds (else the ground).

use super::*;
use crate::data::AttachmentCategory;
use crate::frame::FrameSpec;
use crate::weapon::WeaponSlot;

// ---------------------------------------------------------------------------------------------- places

/// A gear port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Port {
    Primary,
    Primary2,
    Sidearm,
    Rig,
    Bag,
    Tank,
    /// The spare shields (`shield.ron` `spare`).
    Shield2,
    Shield3,
}

impl Port {
    pub const ALL: [Port; 8] =
        [Port::Primary, Port::Primary2, Port::Sidearm, Port::Rig, Port::Bag, Port::Tank, Port::Shield2, Port::Shield3];
    /// The shields, the main one first.
    pub const SHIELDS: [Port; 3] = [Port::Tank, Port::Shield2, Port::Shield3];
    pub const GUNS: [Port; 3] = [Port::Primary, Port::Primary2, Port::Sidearm];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The weapon slot of a gun port.
    pub fn weapon_slot(self) -> Option<WeaponSlot> {
        match self {
            Port::Primary => Some(WeaponSlot::Primary),
            Port::Primary2 => Some(WeaponSlot::Primary2),
            Port::Sidearm => Some(WeaponSlot::Sidearm),
            _ => None,
        }
    }

    pub fn of_slot(slot: WeaponSlot) -> Port {
        match slot {
            WeaponSlot::Primary => Port::Primary,
            WeaponSlot::Primary2 => Port::Primary2,
            WeaponSlot::Sidearm => Port::Sidearm,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Port::Primary => "PRIMARY",
            Port::Primary2 => "PRIMARY 2",
            Port::Sidearm => "SIDEARM",
            Port::Rig => "RIG",
            Port::Bag => "BACKPACK",
            Port::Tank => "SHIELD",
            Port::Shield2 => "SHIELD 2",
            Port::Shield3 => "SHIELD 3",
        }
    }
}

/// One of the player's grids, or the open container's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GridRef {
    Bay,
    Link,
    /// The backpack's grid (the BACKPACK port's bag).
    Bag,
    /// The rig's pouch grid.
    Rig,
    /// The container (or wreck) the player has open.
    Container,
}

/// Where an item is, or goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Place {
    Port(Port),
    Pouch(u8),
    Med(u8),
    Throw(u8),
    Cell { grid: GridRef, x: u8, y: u8, rotated: bool },
}

// ---------------------------------------------------------------------------------------------- the inventory

/// A player's inventory in a looting match. Replicated to its owner only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaidInv {
    /// Bumped by every change.
    pub rev: u32,
    /// By [`Port::index`]. A file from before the spare shields has fewer: the rest are empty.
    #[serde(deserialize_with = "read_ports")]
    pub ports: [Option<Item>; Port::ALL.len()],
    pub pouches: Vec<Option<Item>>,
    pub med: Vec<Option<Item>>,
    pub throws: Vec<Option<Item>>,
    /// The rig's pouch grid (0 × 0 without one, or with a rig that has none).
    pub rig_grid: Grid,
    pub bay: Grid,
    pub link: Grid,
    /// The pouch whose magazine is in each gun port (PRIMARY, PRIMARY 2, SIDEARM).
    pub loaded: [Option<u8>; 3],
    /// Loose rounds, no magazines (the battle royale; [`Rules::loose`] at the start): each gun holds its own magazine,
    /// the pouches stay empty, and reloads take loose rounds from the grids.
    #[serde(default)]
    pub loose_rounds: bool,
}

/// [`RaidInv::ports`], also from a file with fewer of them.
fn read_ports<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[Option<Item>; Port::ALL.len()], D::Error> {
    struct Ports;
    impl<'de> serde::de::Visitor<'de> for Ports {
        type Value = [Option<Item>; Port::ALL.len()];
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "the gear ports")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut s: A) -> Result<Self::Value, A::Error> {
            let mut out = Self::Value::default();
            for p in &mut out {
                let Some(i) = s.next_element()? else { break };
                *p = i;
            }
            Ok(out)
        }
    }
    d.deserialize_tuple(Port::ALL.len(), Ports)
}

/// What the host checks a move against: the data, the frame (which guns it holds where) and the weapon slots the mode
/// carries.
#[derive(Clone, Copy)]
pub struct Rules<'a> {
    pub data: &'a GameData,
    pub frame: &'a FrameSpec,
    pub primary2: bool,
    pub sidearm: bool,
    /// The mode has no magazines: loose rounds (the battle royale, `battle_royale.ron` `ammo`). An inventory made under
    /// these rules ([`RaidInv::from_loadout`], or the host's empty start) is a loose-rounds one.
    pub loose: bool,
}

impl<'a> Rules<'a> {
    pub fn inv(&self) -> &'a InventoryFile {
        &self.data.inventory
    }

    /// The mode carries this gun port.
    pub fn carries(&self, port: Port) -> bool {
        match port {
            Port::Primary2 => self.primary2,
            Port::Sidearm => self.sidearm,
            // The battle royale has the one shield.
            Port::Shield2 | Port::Shield3 => !self.loose,
            _ => true,
        }
    }
}

/// A move a client asks for (`vetf_net::InvRequest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvOp {
    /// Move item `uid` (the player's, or a searched one of the open container) to `to`.
    Move { uid: Uid, to: Place },
    /// Move `count` of stack `uid` to `to` as a stack of its own (or onto a stack it merges with).
    Split { uid: Uid, count: u16, to: Place },
    /// To the best place on the other side: from the container into the inventory (a matching empty port, a socket, the
    /// rig grid, the backpack, the bay); from the inventory into the open container.
    Quick { uid: Uid },
    /// Lay it on the ground at the player's feet.
    Drop { uid: Uid },
    /// Load loose rounds into a magazine (as many as fit; one ammo type a magazine).
    Load { rounds: Uid, mag: Uid },
    /// Empty a magazine into a stack of loose rounds.
    Unload { mag: Uid },
    /// Everything searched in the open container that has room, in reading order.
    TakeAll,
    /// Fit part (or magazine) `part` onto gun `gun`: the part it replaces goes where `part` came from (else the first
    /// free place, else the ground).
    Fit { part: Uid, gun: Uid },
    /// Close the open container.
    Close,
    /// Take the part in slot `cat` off gun `gun` (a slot that may stay empty): into the open container (`away`), else the
    /// first free place the player has.
    TakeOff { gun: Uid, cat: AttachmentCategory, away: bool },
}

/// Why a move was refused (the screen shows it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// No such item (taken by someone else, or gone).
    Gone,
    /// It does not go there (the wrong kind of item for a port or socket, a gun the frame cannot hold, a slot the mode
    /// does not carry, a big item in the link pocket).
    WrongPlace,
    /// No room there (or anywhere, for a quick move).
    NoRoom,
    /// A backpack with something in it goes only in the BACKPACK port.
    Nested,
    /// The rig still holds things it would take away.
    RigNotEmpty,
    /// Not searched yet.
    Unsearched,
    /// Rounds that do not fit that magazine (another class, or another ammo type than the rounds in it).
    WrongRounds,
    /// No container is open.
    NothingOpen,
}

impl Refusal {
    pub fn label(self) -> &'static str {
        match self {
            Refusal::Gone => "IT IS GONE",
            Refusal::WrongPlace => "IT DOES NOT GO THERE",
            Refusal::NoRoom => "NO ROOM",
            Refusal::Nested => "EMPTY THE BACKPACK FIRST",
            Refusal::RigNotEmpty => "EMPTY THE RIG FIRST",
            Refusal::Unsearched => "NOT SEARCHED YET",
            Refusal::WrongRounds => "THOSE ROUNDS DO NOT FIT",
            Refusal::NothingOpen => "NOTHING OPEN",
        }
    }
}

/// What a move changed besides the inventory.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// Items to lay on the ground at the player's feet.
    pub dropped: Vec<Item>,
    /// A port, pouch or socket changed: the host derives the player's loadout again.
    pub gear: bool,
    /// The open container's contents changed.
    pub container: bool,
}

/// The open container as a move sees it: its grid and the items this player has searched.
pub struct Open<'a> {
    pub grid: &'a mut Grid,
    pub seen: &'a [Uid],
}

impl RaidInv {
    /// An empty inventory: no gear, the frame's hip kit, the bay and a link pocket of `link`.
    pub fn new(inv: &InventoryFile, link: Size) -> Self {
        let hip = inv.hip_kit;
        Self {
            rev: 0,
            ports: Default::default(),
            pouches: vec![None; hip.mags as usize],
            med: vec![None; hip.med as usize],
            throws: vec![None; hip.throw as usize],
            rig_grid: Grid::new(0, 0),
            bay: Grid::new(inv.bay.0, inv.bay.1),
            link: Grid::new(link.0, link.1),
            loaded: [None; 3],
            loose_rounds: false,
        }
    }

    pub fn port(&self, p: Port) -> Option<&Item> {
        self.ports[p.index()].as_ref()
    }

    /// The pouches and sockets the worn rig gives (the hip kit without one).
    pub fn slots(&self, inv: &InventoryFile) -> RigSlots {
        match self.port(Port::Rig).map(|r| &r.kind) {
            Some(ItemKind::Rig(id)) => {
                inv.rig(id).map_or(inv.hip_kit, |r| RigSlots { mags: r.mags, med: r.med, throw: r.throw })
            }
            _ => inv.hip_kit,
        }
    }

    /// The backpack's grid, if one is worn.
    pub fn bag_grid(&self) -> Option<&Grid> {
        match self.port(Port::Bag).map(|b| &b.kind) {
            Some(ItemKind::Bag { grid, .. }) => Some(grid),
            _ => None,
        }
    }

    fn bag_grid_mut(&mut self) -> Option<&mut Grid> {
        match self.ports[Port::Bag.index()].as_mut().map(|b| &mut b.kind) {
            Some(ItemKind::Bag { grid, .. }) => Some(grid),
            _ => None,
        }
    }

    /// The grids the player carries (the rig's, the backpack's, the bay, the link pocket), with their refs.
    pub fn grids(&self) -> Vec<(GridRef, &Grid)> {
        let mut v = vec![(GridRef::Rig, &self.rig_grid)];
        if let Some(g) = self.bag_grid() {
            v.push((GridRef::Bag, g));
        }
        v.push((GridRef::Bay, &self.bay));
        v.push((GridRef::Link, &self.link));
        v
    }

    fn grid_mut<'g>(&'g mut self, r: GridRef, open: Option<&'g mut Grid>) -> Option<&'g mut Grid> {
        match r {
            GridRef::Bay => Some(&mut self.bay),
            GridRef::Link => Some(&mut self.link),
            GridRef::Rig => Some(&mut self.rig_grid),
            GridRef::Bag => self.bag_grid_mut(),
            GridRef::Container => open,
        }
    }

    /// Every item the player carries, with where it is (the open container's are not included).
    pub fn items(&self) -> Vec<(Place, &Item)> {
        let mut v = Vec::new();
        for p in Port::ALL {
            if let Some(i) = self.port(p) {
                v.push((Place::Port(p), i));
            }
        }
        for (k, s) in self.pouches.iter().enumerate() {
            if let Some(i) = s {
                v.push((Place::Pouch(k as u8), i));
            }
        }
        for (k, s) in self.med.iter().enumerate() {
            if let Some(i) = s {
                v.push((Place::Med(k as u8), i));
            }
        }
        for (k, s) in self.throws.iter().enumerate() {
            if let Some(i) = s {
                v.push((Place::Throw(k as u8), i));
            }
        }
        for (r, g) in self.grids() {
            for p in &g.items {
                v.push((Place::Cell { grid: r, x: p.x, y: p.y, rotated: p.rotated }, &p.item));
            }
        }
        v
    }

    /// Where item `uid` is: the player's, or (with `open`) the open container's.
    pub fn locate(&self, uid: Uid, open: Option<&Grid>) -> Option<Place> {
        if let Some((p, _)) = self.items().into_iter().find(|(_, i)| i.uid == uid) {
            return Some(p);
        }
        open?.find(uid).map(|p| Place::Cell { grid: GridRef::Container, x: p.x, y: p.y, rotated: p.rotated })
    }

    pub fn item(&self, uid: Uid) -> Option<&Item> {
        self.items().into_iter().find(|(_, i)| i.uid == uid).map(|(_, i)| i)
    }

    /// The gun port a pouch's magazine is loaded in.
    pub fn loaded_in(&self, pouch: u8) -> Option<Port> {
        Port::GUNS.into_iter().zip(self.loaded).find(|(_, l)| *l == Some(pouch)).map(|(p, _)| p)
    }

    fn gun_index(p: Port) -> Option<usize> {
        Port::GUNS.iter().position(|g| *g == p)
    }

    // ------------------------------------------------------------------------------------------ taking and putting

    /// Take item `uid` from `place`, as a move does: a rig comes off only when what it gives is empty (the pouches and
    /// sockets go back to the hip kit).
    fn take(&mut self, place: Place, uid: Uid, open: Option<&mut Grid>, inv: &InventoryFile) -> Result<Item, Refusal> {
        if place == Place::Port(Port::Rig) {
            if !self.port(Port::Rig).is_some_and(|i| i.uid == uid) {
                return Err(Refusal::Gone);
            }
            self.resize(inv.hip_kit, (0, 0), |_| (1, 1))?;
        }
        self.take_raw(place, uid, open).ok_or(Refusal::Gone)
    }

    /// Take whatever is at `place` (if it is `uid`). A gun leaves with the magazine loaded in it; a loaded magazine
    /// leaves its gun empty. A rig leaves its pouches and sockets as they are (the caller resizes them).
    fn take_raw(&mut self, place: Place, uid: Uid, open: Option<&mut Grid>) -> Option<Item> {
        let slot = |v: &mut Vec<Option<Item>>, k: u8| -> Option<Item> {
            let s = v.get_mut(k as usize)?;
            if s.as_ref().is_some_and(|i| i.uid == uid) { s.take() } else { None }
        };
        match place {
            Place::Port(p) => {
                let s = &mut self.ports[p.index()];
                if !s.as_ref().is_some_and(|i| i.uid == uid) {
                    return None;
                }
                let mut item = s.take()?;
                if let Some(g) = Self::gun_index(p)
                    && let Some(k) = self.loaded[g].take()
                    && let Some(Item { kind: ItemKind::Mag(m), .. }) =
                        self.pouches.get_mut(k as usize).and_then(Option::take)
                    && let ItemKind::Gun { mag, .. } = &mut item.kind
                {
                    *mag = Some(m);
                }
                Some(item)
            }
            Place::Pouch(k) => {
                let item = slot(&mut self.pouches, k)?;
                for l in self.loaded.iter_mut() {
                    if *l == Some(k) {
                        *l = None;
                    }
                }
                Some(item)
            }
            Place::Med(k) => slot(&mut self.med, k),
            Place::Throw(k) => slot(&mut self.throws, k),
            Place::Cell { grid, .. } => self.grid_mut(grid, open)?.take(uid).map(|p| p.item),
        }
    }

    /// Whether `item` may go at `place` at all (the kind of item; not whether there is room).
    fn accepts(&self, place: Place, item: &Item, rules: &Rules) -> Result<(), Refusal> {
        let ok = match (place, &item.kind) {
            (Place::Port(p), ItemKind::Gun { weapon, .. }) if p.weapon_slot().is_some() => {
                let slot = p.weapon_slot().unwrap_or(WeaponSlot::Primary);
                rules.carries(p) && rules.data.offered_weapon(weapon).is_some_and(|w| rules.frame.fits(slot, w))
            }
            (Place::Port(Port::Rig), ItemKind::Rig(_)) => true,
            (Place::Port(Port::Bag), ItemKind::Bag { .. }) => true,
            (Place::Port(Port::Tank), ItemKind::Tank(_)) => true,
            (Place::Port(p @ (Port::Shield2 | Port::Shield3)), ItemKind::Tank(g)) => {
                rules.carries(p) && *g <= rules.data.shield.spare.max_grade
            }
            (Place::Port(_), _) => false,
            // Loose rounds: no magazines, so no pouches.
            (Place::Pouch(_), _) if self.loose_rounds => false,
            (Place::Pouch(_), ItemKind::Mag(_)) => true,
            (Place::Pouch(_), ItemKind::Rounds { class, .. }) => *class == WeaponClass::Shotgun,
            (Place::Pouch(_), _) => false,
            (Place::Med(_), ItemKind::Heal(_)) => true,
            (Place::Med(_), _) => false,
            (Place::Throw(_), ItemKind::Throw(_)) => true,
            (Place::Throw(_), _) => false,
            (Place::Cell { grid, .. }, _) => {
                if item.is_full_container() {
                    return Err(Refusal::Nested);
                }
                grid != GridRef::Link || item.fits_link()
            }
        };
        if ok { Ok(()) } else { Err(Refusal::WrongPlace) }
    }

    /// Put `item` at `place`: into an empty spot, or merged onto a stack it joins (what does not fit comes back as
    /// `Ok(Some(rest))`). An occupied spot it does not merge with gives the item back (`Err`).
    fn put(
        &mut self,
        mut item: Item,
        place: Place,
        rules: &Rules,
        uids: &mut UidGen,
        mut open: Option<&mut Grid>,
    ) -> Result<Option<Item>, (Item, Refusal)> {
        if let Err(r) = self.accepts(place, &item, rules) {
            return Err((item, r));
        }
        let inv = rules.inv();
        let data = rules.data;
        let merge_into = |slot: &mut Option<Item>, item: Item| -> Result<Option<Item>, (Item, Refusal)> {
            match slot {
                None => {
                    *slot = Some(item);
                    Ok(None)
                }
                Some(s) if s.stacks_with(&item, inv) => {
                    let mut item = item;
                    let moved = s.stack_max(inv).saturating_sub(s.count).min(item.count);
                    if moved == 0 {
                        return Err((item, Refusal::NoRoom));
                    }
                    s.count += moved;
                    item.count -= moved;
                    Ok((item.count > 0).then_some(item))
                }
                Some(_) => Err((item, Refusal::NoRoom)),
            }
        };
        match place {
            Place::Port(p) => {
                if self.ports[p.index()].is_some() {
                    return Err((item, Refusal::NoRoom));
                }
                match p {
                    Port::Rig => {
                        let ItemKind::Rig(id) = &item.kind else { return Err((item, Refusal::WrongPlace)) };
                        let Some(spec) = inv.rig(id) else { return Err((item, Refusal::WrongPlace)) };
                        let (slots, pouch) =
                            (RigSlots { mags: spec.mags, med: spec.med, throw: spec.throw }, spec.pouch);
                        if let Err(r) = self.resize(slots, pouch.unwrap_or((0, 0)), |i| i.size(inv, data)) {
                            return Err((item, r));
                        }
                    }
                    // Loose rounds: the gun keeps its own magazine in it.
                    Port::Primary | Port::Primary2 | Port::Sidearm if self.loose_rounds => {}
                    Port::Primary | Port::Primary2 | Port::Sidearm => {
                        // Its magazine goes to a free pouch (loaded), else the first grid it fits.
                        if let ItemKind::Gun { mag, .. } = &mut item.kind
                            && let Some(m) = mag.take()
                        {
                            let mag_item = Item::new(uids.fresh(), ItemKind::Mag(m));
                            if let Some(k) = self.pouches.iter().position(Option::is_none) {
                                self.pouches[k] = Some(mag_item);
                                self.loaded[Self::gun_index(p).unwrap_or(0)] = Some(k as u8);
                            } else if let Err(back) = self.stow_grids(mag_item, rules, uids) {
                                // Nowhere: the gun keeps it and stays out.
                                if let (ItemKind::Gun { mag, .. }, ItemKind::Mag(m)) = (&mut item.kind, back.kind) {
                                    *mag = Some(m);
                                }
                                return Err((item, Refusal::NoRoom));
                            }
                        }
                    }
                    _ => {}
                }
                self.ports[p.index()] = Some(item);
                Ok(None)
            }
            Place::Pouch(k) => match self.pouches.get_mut(k as usize) {
                Some(s) => merge_into(s, item),
                None => Err((item, Refusal::WrongPlace)),
            },
            Place::Med(k) => match self.med.get_mut(k as usize) {
                Some(s) => merge_into(s, item),
                None => Err((item, Refusal::WrongPlace)),
            },
            Place::Throw(k) => match self.throws.get_mut(k as usize) {
                Some(s) => merge_into(s, item),
                None => Err((item, Refusal::WrongPlace)),
            },
            Place::Cell { grid, x, y, rotated } => {
                let Some(g) = self.grid_mut(grid, open.take()) else { return Err((item, Refusal::WrongPlace)) };
                // Onto a stack it joins: merge.
                if let Some(target) = g.at(x, y, inv, data).map(|p| p.item.uid)
                    && g.find(target).is_some_and(|t| t.item.stacks_with(&item, inv))
                {
                    let before = item.count;
                    return match g.merge(target, item, inv) {
                        Some(rest) if rest.count == before => Err((rest, Refusal::NoRoom)),
                        rest => Ok(rest),
                    };
                }
                g.place(item, x, y, rotated, inv, data).map(|_| None).map_err(|i| (i, Refusal::NoRoom))
            }
        }
    }

    /// Lay `item` at an empty `place`, whole. False: it does not go there.
    pub(super) fn lay(&mut self, item: Item, place: Place, rules: &Rules, uids: &mut UidGen) -> bool {
        let n = self.items().len();
        matches!(self.put(item, place, rules, uids, None), Ok(None)) && self.items().len() == n + 1
    }

    /// Give every item an id of `uids`.
    pub fn renumber(&mut self, uids: &mut UidGen) {
        let bag = self.ports[Port::Bag.index()].as_mut().map(|b| &mut b.kind);
        let bag = match bag {
            Some(ItemKind::Bag { grid, .. }) => Some(&mut grid.items),
            _ => None,
        };
        let grids = [Some(&mut self.rig_grid.items), Some(&mut self.bay.items), Some(&mut self.link.items), bag];
        for p in grids.into_iter().flatten().flatten() {
            p.item.uid = uids.fresh();
        }
        let slots = self.ports.iter_mut().chain(&mut self.pouches).chain(&mut self.med).chain(&mut self.throws);
        for i in slots.flatten() {
            i.uid = uids.fresh();
        }
    }

    /// Change the pouches and sockets to `slots` and the rig grid to `pouch`: only when what they would lose is empty.
    /// What lies in the grid stays where it is, so the new one has to reach it (`size`: an item's size).
    fn resize(&mut self, slots: RigSlots, pouch: Size, size: impl Fn(&Item) -> Size) -> Result<(), Refusal> {
        let tail_empty = |v: &Vec<Option<Item>>, n: u8| v.iter().skip(n as usize).all(Option::is_none);
        let grid_ok = self.rig_grid.items.iter().all(|p| {
            let (w, h) = turned(size(&p.item), p.rotated);
            p.x + w <= pouch.0 && p.y + h <= pouch.1
        });
        if !tail_empty(&self.pouches, slots.mags)
            || !tail_empty(&self.med, slots.med)
            || !tail_empty(&self.throws, slots.throw)
            || !grid_ok
        {
            return Err(Refusal::RigNotEmpty);
        }
        self.pouches.resize(slots.mags as usize, None);
        self.med.resize(slots.med as usize, None);
        self.throws.resize(slots.throw as usize, None);
        for l in self.loaded.iter_mut() {
            if l.is_some_and(|k| k >= slots.mags) {
                *l = None;
            }
        }
        if (self.rig_grid.w, self.rig_grid.h) != pouch {
            let items = std::mem::take(&mut self.rig_grid.items);
            self.rig_grid = Grid { items, ..Grid::new(pouch.0, pouch.1) };
        }
        Ok(())
    }

    /// Put `item` back where it was taken from (it always fits: the spot was just emptied).
    fn restore(&mut self, item: Item, place: Place, rules: &Rules, uids: &mut UidGen, open: Option<&mut Grid>) {
        let inv = rules.inv();
        match place {
            Place::Port(p) => {
                // A gun takes its magazine back to a pouch, as it had it.
                let _ = self.put(item, Place::Port(p), rules, uids, open);
            }
            Place::Pouch(k) => {
                if let Some(s) = self.pouches.get_mut(k as usize) {
                    *s = Some(item);
                }
            }
            Place::Med(k) => {
                if let Some(s) = self.med.get_mut(k as usize) {
                    *s = Some(item);
                }
            }
            Place::Throw(k) => {
                if let Some(s) = self.throws.get_mut(k as usize) {
                    *s = Some(item);
                }
            }
            Place::Cell { grid, x, y, rotated } => {
                if let Some(g) = self.grid_mut(grid, open) {
                    g.items.push(Placed { x, y, rotated, item });
                }
            }
        }
        let _ = inv;
    }

    /// Into the grids, in order: the rig's, the backpack's, the bay (merging into stacks first). Gives it back if it
    /// fits nowhere.
    fn stow_grids(&mut self, item: Item, rules: &Rules, _uids: &mut UidGen) -> Result<(), Item> {
        let (inv, data) = (rules.inv(), rules.data);
        if item.is_full_container() {
            return Err(item);
        }
        let mut item = item;
        for r in [GridRef::Rig, GridRef::Bag, GridRef::Bay] {
            let Some(g) = self.grid_mut(r, None) else { continue };
            match g.add(item, inv, data) {
                Ok(()) => return Ok(()),
                Err(back) => item = back,
            }
        }
        Err(item)
    }

    /// The best place for `item` coming in: an empty port it goes in, a socket it merges into or fills, then the grids.
    /// Gives it back if it fits nowhere.
    pub fn stow(&mut self, item: Item, rules: &Rules, uids: &mut UidGen) -> Result<(), Item> {
        let mut item = item;
        // An empty port.
        for p in Port::ALL {
            if self.ports[p.index()].is_none() && self.accepts(Place::Port(p), &item, rules).is_ok() {
                match self.put(item, Place::Port(p), rules, uids, None) {
                    Ok(_) => return Ok(()),
                    Err((back, _)) => item = back,
                }
            }
        }
        // Sockets: merge into stacks first, then an empty one.
        let sockets = |s: &Self| -> Vec<Place> {
            let mut v: Vec<Place> = (0..s.pouches.len() as u8).map(Place::Pouch).collect();
            v.extend((0..s.med.len() as u8).map(Place::Med));
            v.extend((0..s.throws.len() as u8).map(Place::Throw));
            v
        };
        let places = sockets(self);
        let occupied = |s: &Self, p: Place| match p {
            Place::Pouch(k) => s.pouches[k as usize].is_some(),
            Place::Med(k) => s.med[k as usize].is_some(),
            Place::Throw(k) => s.throws[k as usize].is_some(),
            _ => true,
        };
        for want_occupied in [true, false] {
            for &p in &places {
                if occupied(self, p) != want_occupied || self.accepts(p, &item, rules).is_err() {
                    continue;
                }
                match self.put(item, p, rules, uids, None) {
                    Ok(None) => return Ok(()),
                    Ok(Some(rest)) => item = rest,
                    Err((back, _)) => item = back,
                }
            }
        }
        self.stow_grids(item, rules, uids)
    }

    // ------------------------------------------------------------------------------------------ moves

    /// Run a move. `open` is the container the player has open (its grid and what they searched); `uids` hands out ids
    /// for new stacks (splits, unloads). The inventory is left as it was when the move is refused.
    pub fn apply(
        &mut self,
        op: InvOp,
        rules: &Rules,
        uids: &mut UidGen,
        mut open: Option<Open>,
    ) -> Result<Outcome, Refusal> {
        let before = self.clone();
        let open_grid_before = open.as_ref().map(|o| o.grid.clone());
        let r = self.run(op, rules, uids, &mut open);
        match r {
            Ok(out) => {
                self.rev = self.rev.wrapping_add(1);
                Ok(out)
            }
            Err(e) => {
                *self = before;
                if let (Some(o), Some(g)) = (open, open_grid_before) {
                    *o.grid = g;
                }
                Err(e)
            }
        }
    }

    fn run(
        &mut self,
        op: InvOp,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
    ) -> Result<Outcome, Refusal> {
        let (inv, data) = (rules.inv(), rules.data);
        let seen = open.as_ref().map(|o| o.seen.to_vec()).unwrap_or_default();
        let gear_place = |p: Place| !matches!(p, Place::Cell { .. });
        let mut out = Outcome::default();
        // Loose rounds: no magazine is loaded or unloaded by hand (the reload takes the rounds).
        if self.loose_rounds && matches!(op, InvOp::Load { .. } | InvOp::Unload { .. }) {
            return Err(Refusal::WrongPlace);
        }
        match op {
            InvOp::Move { uid, to } | InvOp::Split { uid, to, .. } => {
                let from = self.locate(uid, open.as_ref().map(|o| &*o.grid)).ok_or(Refusal::Gone)?;
                let from_container = matches!(from, Place::Cell { grid: GridRef::Container, .. });
                if from_container && !seen.contains(&uid) {
                    return Err(Refusal::Unsearched);
                }
                let to_container = matches!(to, Place::Cell { grid: GridRef::Container, .. });
                if to_container && open.is_none() {
                    return Err(Refusal::NothingOpen);
                }
                let mut item = self.take(from, uid, open.as_mut().map(|o| &mut *o.grid), inv)?;
                // A split leaves the rest where it was.
                let mut left: Option<Item> = None;
                if let InvOp::Split { count, .. } = op {
                    if count == 0 || count >= item.count {
                        self.restore(item, from, rules, uids, open.as_mut().map(|o| &mut *o.grid));
                        return Err(Refusal::WrongPlace);
                    }
                    let rest = Item { uid: item.uid, kind: item.kind.clone(), count: item.count - count };
                    item = Item { uid: uids.fresh(), kind: item.kind, count };
                    left = Some(rest);
                }
                if let Some(rest) = left.take() {
                    self.restore(rest, from, rules, uids, open.as_mut().map(|o| &mut *o.grid));
                }
                match self.put(item, to, rules, uids, open.as_mut().map(|o| &mut *o.grid)) {
                    Ok(None) => {}
                    Ok(Some(rest)) => {
                        // What did not merge goes back (onto the rest of a split, or where it was).
                        if let Err(back) = self.put_back(rest, from, rules, uids, open) {
                            out.dropped.push(back);
                        }
                    }
                    Err((back, why)) => {
                        // A swap: the item there goes to where this one came from, if it can.
                        if let Some(done) = self.try_swap(back.clone(), from, to, rules, uids, open)? {
                            out = done;
                        } else {
                            self.put_back(back, from, rules, uids, open).map_err(|_| why)?;
                            return Err(why);
                        }
                    }
                }
                out.gear |= gear_place(from) || gear_place(to);
                out.container |= from_container || to_container;
            }
            InvOp::Quick { uid } => {
                let from = self.locate(uid, open.as_ref().map(|o| &*o.grid)).ok_or(Refusal::Gone)?;
                if matches!(from, Place::Cell { grid: GridRef::Container, .. }) {
                    if !seen.contains(&uid) {
                        return Err(Refusal::Unsearched);
                    }
                    let item = self.take(from, uid, open.as_mut().map(|o| &mut *o.grid), inv)?;
                    self.stow(item, rules, uids).map_err(|_| Refusal::NoRoom)?;
                    out.gear = true;
                    out.container = true;
                } else {
                    let o = open.as_mut().ok_or(Refusal::NothingOpen)?;
                    let item = self.take(from, uid, Some(&mut *o.grid), inv)?;
                    if item.is_full_container() {
                        return Err(Refusal::Nested);
                    }
                    o.grid.add(item, inv, data).map_err(|_| Refusal::NoRoom)?;
                    out.gear = gear_place(from);
                    out.container = true;
                }
            }
            InvOp::Drop { uid } => {
                let from = self.locate(uid, None).ok_or(Refusal::Gone)?;
                let item = self.take(from, uid, None, inv)?;
                out.gear = gear_place(from);
                out.dropped.push(item);
            }
            InvOp::TakeAll => {
                let o = open.as_mut().ok_or(Refusal::NothingOpen)?;
                let mut order: Vec<(u8, u8, Uid)> = o
                    .grid
                    .items
                    .iter()
                    .filter(|p| seen.contains(&p.item.uid))
                    .map(|p| (p.y, p.x, p.item.uid))
                    .collect();
                order.sort();
                let mut moved = false;
                for (_, _, uid) in order {
                    let Some(p) = o.grid.take(uid) else { continue };
                    match self.stow(p.item, rules, uids) {
                        Ok(()) => moved = true,
                        Err(back) => o.grid.items.push(Placed { item: back, ..p }),
                    }
                }
                if !moved {
                    return Err(Refusal::NoRoom);
                }
                out.gear = true;
                out.container = true;
            }
            InvOp::Load { rounds, mag } => {
                let mag_place = self.locate(mag, None).ok_or(Refusal::Gone)?;
                let r_place = self.locate(rounds, None).ok_or(Refusal::Gone)?;
                let (class, ammo, count) = match self.item(rounds).map(|i| (&i.kind, i.count)) {
                    Some((ItemKind::Rounds { class, ammo }, n)) => (*class, *ammo, n),
                    _ => return Err(Refusal::WrongRounds),
                };
                let Some(ItemKind::Mag(m)) = self.item(mag).map(|i| i.kind.clone()) else {
                    return Err(Refusal::WrongRounds);
                };
                let cap = mag_capacity(data, &m.part);
                if mag_class(data, &m.part) != Some(class) || (m.rounds > 0 && m.ammo != ammo) || m.rounds >= cap {
                    return Err(Refusal::WrongRounds);
                }
                let n = (cap - m.rounds).min(count);
                self.edit(mag_place, mag, |i| {
                    if let ItemKind::Mag(m) = &mut i.kind {
                        m.rounds += n;
                        m.ammo = ammo;
                    }
                });
                if n >= count {
                    self.take_raw(r_place, rounds, None);
                } else {
                    self.edit(r_place, rounds, |i| i.count -= n);
                }
                out.gear = gear_place(mag_place) || gear_place(r_place);
            }
            InvOp::Unload { mag } => {
                let place = self.locate(mag, None).ok_or(Refusal::Gone)?;
                let Some(ItemKind::Mag(m)) = self.item(mag).map(|i| i.kind.clone()) else {
                    return Err(Refusal::WrongPlace);
                };
                let class = mag_class(data, &m.part).ok_or(Refusal::WrongPlace)?;
                if m.rounds == 0 {
                    return Err(Refusal::Gone);
                }
                let mut left = m.rounds;
                let max = inv.rounds_stack.get(&class).copied().unwrap_or(30).max(1);
                while left > 0 {
                    let n = left.min(max);
                    let stack = Item { uid: uids.fresh(), kind: ItemKind::Rounds { class, ammo: m.ammo }, count: n };
                    self.stow_grids(stack, rules, uids).map_err(|_| Refusal::NoRoom)?;
                    left -= n;
                }
                self.edit(place, mag, |i| {
                    if let ItemKind::Mag(m) = &mut i.kind {
                        m.rounds = 0;
                    }
                });
                out.gear = gear_place(place);
            }
            InvOp::Fit { part, gun } => {
                let fitted = self.fit(part, gun, rules, uids, open)?;
                out = fitted;
            }
            InvOp::TakeOff { gun, cat, away } => {
                out.gear = true;
                out.container = self.take_off(gun, cat, away, rules, uids, open)?;
            }
            InvOp::Close => return Err(Refusal::NothingOpen),
        }
        Ok(out)
    }

    /// [`InvOp::TakeOff`]: whether the part went into the container. With no room for it, it stays on the gun.
    fn take_off(
        &mut self,
        gun: Uid,
        cat: AttachmentCategory,
        away: bool,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
    ) -> Result<bool, Refusal> {
        let (inv, data) = (rules.inv(), rules.data);
        let at = self.locate(gun, None).ok_or(Refusal::Gone)?;
        let Some(ItemKind::Gun { weapon, parts, .. }) = self.item(gun).map(|i| &i.kind) else {
            return Err(Refusal::WrongPlace);
        };
        if cat == AttachmentCategory::Mag || !data.part_optional(weapon, cat) {
            return Err(Refusal::WrongPlace);
        }
        let of = |p: &String| data.attachment(p).is_some_and(|a| a.cat == cat);
        let id = parts.iter().find(|p| of(p)).cloned().ok_or(Refusal::Gone)?;
        let item = Item::new(uids.fresh(), ItemKind::Part(id));
        let left = match open.as_mut().filter(|_| away) {
            Some(o) => o.grid.add(item, inv, data).err(),
            None => Some(item),
        };
        let put_away = left.is_none();
        if let Some(item) = left {
            self.stow_grids(item, rules, uids).map_err(|_| Refusal::NoRoom)?;
        }
        if let Some(Item { kind: ItemKind::Gun { parts, .. }, .. }) = self.gun_mut(at, gun) {
            parts.retain(|p| !of(p));
        }
        Ok(put_away)
    }

    /// [`InvOp::Fit`]: part (or magazine) `part` onto gun `gun` (the player's: in a port or one of their grids).
    fn fit(
        &mut self,
        part: Uid,
        gun: Uid,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
    ) -> Result<Outcome, Refusal> {
        let (inv, data) = (rules.inv(), rules.data);
        let seen = open.as_ref().map(|o| o.seen.to_vec()).unwrap_or_default();
        let from = self.locate(part, open.as_ref().map(|o| &*o.grid)).ok_or(Refusal::Gone)?;
        let gun_at = self.locate(gun, None).ok_or(Refusal::Gone)?;
        if matches!(from, Place::Cell { grid: GridRef::Container, .. }) && !seen.contains(&part) {
            return Err(Refusal::Unsearched);
        }
        let weapon = match self.item(gun).map(|i| &i.kind) {
            Some(ItemKind::Gun { weapon, .. }) => weapon.clone(),
            _ => return Err(Refusal::WrongPlace),
        };
        let item = match from {
            Place::Cell { grid: GridRef::Container, .. } => {
                open.as_ref().and_then(|o| o.grid.find(part)).map(|p| p.item.clone()).ok_or(Refusal::Gone)?
            }
            _ => self.item(part).cloned().ok_or(Refusal::Gone)?,
        };
        let id = match &item.kind {
            ItemKind::Part(id) => id.clone(),
            // Loose rounds: a gun's magazine is its own.
            ItemKind::Mag(_) if self.loose_rounds => return Err(Refusal::WrongPlace),
            ItemKind::Mag(m) => m.part.clone(),
            _ => return Err(Refusal::WrongPlace),
        };
        let spec = data.attachment(&id).ok_or(Refusal::WrongPlace)?;
        // A MAG EXTENDER (design/systems/BR_MAG_UPGRADE.md): only with loose rounds, onto a gun that takes one.
        if spec.extender.is_some() {
            if !self.loose_rounds || !super::extender::takes(data, &weapon) {
                return Err(Refusal::WrongPlace);
            }
            // The part item becomes the gun's part (its id in the gun's parts).
            self.take(from, part, open.as_mut().map(|o| &mut *o.grid), inv)?;
            let mut out = Outcome { gear: true, ..Default::default() };
            out.container = matches!(from, Place::Cell { grid: GridRef::Container, .. });
            let swap = {
                let gun_item = self.gun_mut(gun_at, gun).ok_or(Refusal::Gone)?;
                super::extender::swap(data, gun_item, Some(&id)).ok_or(Refusal::WrongPlace)?
            };
            if let Some(old) = swap.old {
                let old = Item::new(uids.fresh(), ItemKind::Part(old));
                self.replaced(old, from, rules, uids, open, &mut out);
            }
            // A smaller one: the rounds past the gun's new capacity back to loose rounds (else the ground).
            for mut r in swap.spill {
                r.uid = uids.fresh();
                if let Err(back) = self.stow(r, rules, uids) {
                    out.dropped.push(back);
                }
            }
            return Ok(out);
        }
        if !spec.fits.contains(&weapon) {
            return Err(Refusal::WrongPlace);
        }
        let mut out = Outcome { gear: true, ..Default::default() };
        out.container = matches!(from, Place::Cell { grid: GridRef::Container, .. });
        // A magazine onto a worn gun: it becomes the loaded one.
        if let (ItemKind::Mag(_), Place::Port(port)) = (&item.kind, gun_at) {
            let g = Self::gun_index(port).ok_or(Refusal::WrongPlace)?;
            if let Place::Pouch(k) = from {
                // Already in a pouch: load that pouch (unless another gun has it loaded).
                if self.loaded_in(k).is_some_and(|p| p != port) {
                    return Err(Refusal::WrongPlace);
                }
                self.loaded[g] = Some(k);
                return Ok(out);
            }
            let item = self.take(from, part, open.as_mut().map(|o| &mut *o.grid), inv)?;
            let pouch = match self.loaded[g] {
                Some(k) => k,
                None => self.pouches.iter().position(Option::is_none).ok_or(Refusal::NoRoom)? as u8,
            };
            let old = self.pouches[pouch as usize].replace(item);
            self.loaded[g] = Some(pouch);
            if let Some(old) = old {
                self.replaced(old, from, rules, uids, open, &mut out);
            }
            return Ok(out);
        }
        // A part (or a magazine onto a gun lying in a grid): onto the gun, the old one back to the source.
        let item = self.take(from, part, open.as_mut().map(|o| &mut *o.grid), inv)?;
        let old: Option<Item> = {
            let gun_item = self.gun_mut(gun_at, gun).ok_or(Refusal::Gone)?;
            let ItemKind::Gun { parts, mag, .. } = &mut gun_item.kind else { return Err(Refusal::WrongPlace) };
            match item.kind {
                ItemKind::Mag(m) => mag.replace(m).map(|old| Item::new(0, ItemKind::Mag(old))),
                _ => {
                    let cat = spec.cat;
                    let before = parts.iter().position(|p| data.attachment(p).is_some_and(|a| a.cat == cat));
                    let old = before.map(|i| parts.remove(i));
                    parts.push(id.clone());
                    old.map(|p| Item::new(0, ItemKind::Part(p)))
                }
            }
        };
        if let Some(mut old) = old {
            old.uid = uids.fresh();
            self.replaced(old, from, rules, uids, open, &mut out);
        }
        Ok(out)
    }

    /// A gun item at `place` (a port, or one of the player's grids).
    fn gun_mut(&mut self, place: Place, uid: Uid) -> Option<&mut Item> {
        match place {
            Place::Port(p) => self.ports[p.index()].as_mut().filter(|i| i.uid == uid),
            Place::Cell { grid, .. } => self.grid_mut(grid, None).and_then(|g| g.find_mut(uid)).map(|p| &mut p.item),
            _ => None,
        }
    }

    /// A part a fit replaced: where the new one came from (the same cells), else the first free place the player has,
    /// else the ground (`out.dropped`).
    fn replaced(
        &mut self,
        old: Item,
        from: Place,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
        out: &mut Outcome,
    ) {
        let (inv, data) = (rules.inv(), rules.data);
        let back = match from {
            Place::Cell { grid, x, y, .. } => {
                let size = old.size(inv, data);
                let fits = |g: &Grid, r: bool| g.fits(x, y, turned(size, r), None, inv, data);
                let target = match grid {
                    GridRef::Container => open.as_mut().map(|o| &mut *o.grid),
                    g => self.grid_mut(g, None),
                };
                match target {
                    Some(g) => match [false, true].into_iter().find(|r| fits(g, *r)) {
                        Some(r) => g.place(old, x, y, r, inv, data).err(),
                        None => Some(old),
                    },
                    None => Some(old),
                }
            }
            p => match self.put(old, p, rules, uids, None) {
                Ok(None) => None,
                Ok(Some(rest)) | Err((rest, _)) => Some(rest),
            },
        };
        if let Some(old) = back
            && let Err(old) = self.stow_grids(old, rules, uids)
        {
            out.dropped.push(old);
        }
    }

    /// Put `item` where it came from (merging onto what is there now, a split's rest), else anywhere it fits.
    fn put_back(
        &mut self,
        item: Item,
        from: Place,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
    ) -> Result<(), Item> {
        match self.put(item, from, rules, uids, open.as_mut().map(|o| &mut *o.grid)) {
            Ok(None) => Ok(()),
            Ok(Some(rest)) | Err((rest, _)) => {
                if matches!(from, Place::Cell { grid: GridRef::Container, .. })
                    && let Some(o) = open.as_mut()
                {
                    return o.grid.add(rest, rules.inv(), rules.data);
                }
                self.stow(rest, rules, uids)
            }
        }
    }

    /// A move onto an occupied port or socket: the item there goes where the moved one came from. `None` when there is
    /// nothing to swap with (or it cannot go back).
    fn try_swap(
        &mut self,
        moving: Item,
        from: Place,
        to: Place,
        rules: &Rules,
        uids: &mut UidGen,
        open: &mut Option<Open>,
    ) -> Result<Option<Outcome>, Refusal> {
        if matches!(to, Place::Cell { .. }) {
            return Ok(None);
        }
        let there = match to {
            Place::Port(p) => self.port(p).map(|i| i.uid),
            Place::Pouch(k) => self.pouches.get(k as usize).and_then(|s| s.as_ref().map(|i| i.uid)),
            Place::Med(k) => self.med.get(k as usize).and_then(|s| s.as_ref().map(|i| i.uid)),
            Place::Throw(k) => self.throws.get(k as usize).and_then(|s| s.as_ref().map(|i| i.uid)),
            Place::Cell { .. } => None,
        };
        let Some(there) = there else { return Ok(None) };
        let snapshot = self.clone();
        let Some(other) = self.take_raw(to, there, None) else { return Ok(None) };
        // The source spot for the other item: the same cell (any rotation that fits) or the same port or socket.
        let back_to = match from {
            Place::Cell { grid, x, y, .. } => Place::Cell { grid, x, y, rotated: false },
            p => p,
        };
        let swapped = self.put(moving, to, rules, uids, None).map_err(|(_, r)| r).and_then(|_| {
            self.put(other, back_to, rules, uids, open.as_mut().map(|o| &mut *o.grid)).map_err(|(_, r)| r)
        });
        match swapped {
            Ok(_) => Ok(Some(Outcome {
                gear: true,
                container: matches!(from, Place::Cell { grid: GridRef::Container, .. }),
                ..Default::default()
            })),
            Err(_) => {
                *self = snapshot;
                Ok(None)
            }
        }
    }

    /// Change the item `uid` at `place` in place.
    fn edit(&mut self, place: Place, uid: Uid, f: impl FnOnce(&mut Item)) {
        let item: Option<&mut Item> = match place {
            Place::Port(p) => self.ports[p.index()].as_mut(),
            Place::Pouch(k) => self.pouches.get_mut(k as usize).and_then(Option::as_mut),
            Place::Med(k) => self.med.get_mut(k as usize).and_then(Option::as_mut),
            Place::Throw(k) => self.throws.get_mut(k as usize).and_then(Option::as_mut),
            Place::Cell { grid, .. } => self.grid_mut(grid, None).and_then(|g| g.find_mut(uid)).map(|p| &mut p.item),
        };
        if let Some(i) = item.filter(|i| i.uid == uid) {
            f(i);
        }
    }

    /// Everything the player carries but the link pocket, taken out (a wreck's contents), each item with its gun's
    /// magazine back in it.
    pub fn strip(&mut self, inv: &InventoryFile) -> Vec<Item> {
        let mut out = Vec::new();
        // The guns first (each takes its magazine), then the pouches, sockets and grids, then the rest of the gear.
        for p in Port::GUNS.into_iter().chain(Port::SHIELDS).chain([Port::Bag, Port::Rig]) {
            if p == Port::Rig {
                for v in [&mut self.pouches, &mut self.med, &mut self.throws] {
                    out.extend(v.iter_mut().filter_map(Option::take));
                }
                for g in [&mut self.rig_grid, &mut self.bay] {
                    out.extend(g.items.drain(..).map(|p| p.item));
                }
            }
            if let Some(uid) = self.port(p).map(|i| i.uid)
                && let Some(i) = self.take_raw(Place::Port(p), uid, None)
            {
                out.push(i);
            }
        }
        let _ = self.resize(inv.hip_kit, (0, 0), |_| (1, 1));
        self.loaded = [None; 3];
        self.rev = self.rev.wrapping_add(1);
        out
    }
}

impl RaidInv {
    /// The inventory a life starts with, from its loadout: each gun in its port (one the frame cannot hold there goes to
    /// another gun port that takes it, else the bay) with its magazines in the pouches (each gun's first one loaded), the healing kit in the MED sockets, the
    /// throwables (but the knives, which stay the KNIFE's) in the THROW sockets and the shield tank in its port. What finds no
    /// pouch or socket goes to the bay; what does not fit there either is not carried.
    ///
    /// With loose rounds ([`Rules::loose`]) a gun keeps its first magazine's worth in its own (default) magazine and the
    /// rest of its magazines come as loose rounds of its calibre (a magazine's capacity each, of that magazine's ammo),
    /// in the grids.
    pub fn from_loadout(loadout: &crate::player::Loadout, rules: &Rules, uids: &mut UidGen, link: Size) -> RaidInv {
        let (data, inv) = (rules.data, rules.inv());
        let mut r = RaidInv::new(inv, link);
        r.loose_rounds = rules.loose;
        let mut spare: Vec<Item> = Vec::new();
        let mut loaded: Vec<(Port, Item)> = Vec::new();
        let mut more: Vec<Item> = Vec::new();
        for slot in WeaponSlot::ALL {
            let Some(g) = loadout.gun(slot) else { continue };
            let spec = g.spec(data);
            let is_mag = |id: &String| data.attachment(id).is_some_and(|a| a.cat == AttachmentCategory::Mag);
            let mag_part =
                g.attachments.iter().find(|a| is_mag(a)).cloned().unwrap_or_else(|| spec.mag_default.clone());
            let parts: Vec<String> = g.attachments.iter().filter(|a| !is_mag(a)).cloned().collect();
            // Its own slot's port, else another gun port that takes it (the battle royale's pistol, the loadout's
            // PRIMARY, goes in the SIDEARM port), else the bay.
            let takes = |r: &RaidInv, p: Port| {
                rules.carries(p)
                    && p.weapon_slot().is_some_and(|s| rules.frame.fits(s, spec))
                    && r.ports[p.index()].is_none()
            };
            let own = Port::of_slot(slot);
            let wear = if takes(&r, own) { Some(own) } else { Port::GUNS.into_iter().find(|p| takes(&r, *p)) };
            let port = wear.unwrap_or(own);
            if rules.loose {
                // The gun's own magazine (its default one, full of the first magazine's ammo); the rest loose.
                let own = full_mag(data, &spec.mag_default, g.mags.first().map_or(AmmoChoice::STANDARD, |a| a.choice));
                let gun = ItemKind::Gun { weapon: spec.id.clone(), parts, mag: Some(own.clone()) };
                let gun = Item::new(uids.fresh(), gun);
                if wear.is_some() {
                    r.ports[port.index()] = Some(gun);
                } else {
                    spare.push(gun);
                }
                for a in g.mags.iter().skip(1) {
                    let grant = Grant {
                        item: ItemDef::Rounds(spec.cls, a.choice.kind, a.choice.tier),
                        count: own.rounds as u32,
                    };
                    spare.extend(inv.grant_items(&grant, data, uids));
                }
                continue;
            }
            let gun = Item::new(uids.fresh(), ItemKind::Gun { weapon: spec.id.clone(), parts, mag: None });
            let worn = wear.is_some();
            if worn {
                r.ports[port.index()] = Some(gun);
            } else {
                spare.push(gun);
            }
            for (i, a) in g.mags.iter().enumerate() {
                let m = MagState { part: mag_part.clone(), ammo: a.choice, rounds: g.mag_capacity };
                let item = Item::new(uids.fresh(), ItemKind::Mag(m));
                if i == 0 && worn {
                    loaded.push((port, item));
                } else {
                    more.push(item);
                }
            }
        }
        for (port, item) in loaded {
            if let Some(k) = r.pouches.iter().position(Option::is_none) {
                r.pouches[k] = Some(item);
                r.loaded[Self::gun_index(port).unwrap_or(0)] = Some(k as u8);
            } else {
                more.push(item);
            }
        }
        for item in more {
            match r.pouches.iter().position(Option::is_none) {
                Some(k) => r.pouches[k] = Some(item),
                None => spare.push(item),
            }
        }
        for slot in &loadout.kit {
            let Some(spec) = data.items.items.get(slot.item as usize) else { continue };
            let g = Grant { item: ItemDef::Heal(spec.id.clone()), count: slot.count as u32 };
            for item in inv.grant_items(&g, data, uids) {
                match r.med.iter().position(Option::is_none) {
                    Some(k) => r.med[k] = Some(item),
                    None => spare.push(item),
                }
            }
        }
        for k in ThrowKind::ALL.into_iter().filter(|k| *k != ThrowKind::Knife) {
            let n = loadout.throws.get(k);
            if n == 0 {
                continue;
            }
            for item in inv.grant_items(&Grant { item: ItemDef::Throw(k), count: n as u32 }, data, uids) {
                match r.throws.iter().position(Option::is_none) {
                    Some(s) => r.throws[s] = Some(item),
                    None => spare.push(item),
                }
            }
        }
        if loadout.tank.grade > 0 {
            r.ports[Port::Tank.index()] = Some(Item::new(uids.fresh(), ItemKind::Tank(loadout.tank.grade)));
        }
        for (p, t) in [Port::Shield2, Port::Shield3].into_iter().zip(&loadout.spares) {
            if t.grade > 0 && rules.carries(p) {
                r.ports[p.index()] = Some(Item::new(uids.fresh(), ItemKind::Tank(t.grade)));
            }
        }
        for item in spare {
            let _ = r.stow_grids(item, rules, uids);
        }
        r
    }
}

/// A magazine part's capacity.
pub fn mag_capacity(data: &GameData, part: &str) -> u16 {
    data.attachment(part).and_then(|a| a.capacity).unwrap_or(0)
}

/// The weapon class whose rounds a magazine part takes (its first gun's).
pub fn mag_class(data: &GameData, part: &str) -> Option<WeaponClass> {
    let a = data.attachment(part)?;
    a.fits.iter().find_map(|w| data.weapon(w)).map(|w| w.cls)
}

#[cfg(test)]
#[path = "raid_tests.rs"]
mod tests;
