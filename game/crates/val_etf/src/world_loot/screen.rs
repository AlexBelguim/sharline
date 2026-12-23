//! The inventory screen in a looting match (design/systems/INVENTORY.md sections 2, 4, 7 and 9; DIRECTION_LOG 40):
//! opening it, the mouse and the keys. `look.rs` draws it.
//!
//! - **Opening:** the Inventory key (I by default) toggles it; F on a container opens it with the container at the
//!   right. I or Esc closes it (and closes the container). It does not pause the match: the player can still walk (at
//!   the WALK pace) but not aim or fire (`client::gather_input`).
//! - **Left:** the robot with its shield and its guns (each with its magazine's estimate, never a count).
//! - **Middle:** the quick access upgrade (the rig port) with its magazines (the reload wheel), its storage, its heals
//!   (the heal ring) and its throwables (the throw ring); the robot's own pockets and the safe pocket; the backpack.
//! - **Right:** the open container (or wreck) and its search, or the ground to drop things on.
//! - **Controls:** drag moves (R turns the item being dragged); the target lights green where it goes, amber where it
//!   merges, swaps or fits onto a gun (a part or magazine onto a gun swaps the part, rounds onto a magazine load it),
//!   red where it cannot go. Ctrl+drag splits half a stack off, Ctrl+click moves an item across, Alt+click puts it on
//!   ([`equip_op`]), Delete drops the item under the cursor, and a right click opens a menu with what it can do. Resting
//!   on an item tells about it. The host runs every move ([`vetf_net::InvRequest`]); a refusal says why.
//! - **No magazines** (the battle royale, `RaidInv::loose_rounds`; DESIGN_DELTAS 98): no magazine pockets, a gun shows
//!   its own magazine's estimate, and rounds lie loose in the grids for the reloads.
//!
//! - **The stash** (the menu's Stash tab, and INVENTORY in a raid's lobby): the same screen with the stash as the open
//!   container ([`Packing`]). Its moves run at once, by the same rules, and are saved (`stash.rs`); the wheel scrolls it.
//!
//! The screen only draws [`PlayerInventory`] (replicated to its owner only) and sends requests: the verdicts the
//! highlight shows are the same rules run on a copy (`RaidInv::apply`).

use super::bench::Bench;
use super::look::{self, BAR_W, Builder, C, FuelBar, SearchBar, Shown, StashPage};
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::hud_pieces::style::sentence;
use crate::loadout::inv_images::InvImages;
use crate::menu::FrontArt;
use crate::screens::{Screen, ScreenRoot, Screens};
use crate::settings::{Action, Settings};
use crate::stash::Stash;
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::inventory::raid::Open;
use vetf_sim::inventory::world::Search;
use vetf_sim::inventory::{Grid, GridRef, InvOp, Item, ItemKind, Place, Port, RaidInv, Uid, UidGen, turned};

pub struct InventoryScreenPlugin;

impl Plugin for InventoryScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InvUi>().init_resource::<Packing>().add_systems(
            Update,
            (prepare, toggle.run_if(in_state(crate::AppState::InGame)), build, mouse, overlay, over)
                .chain()
                .run_if(in_state(crate::AppState::InGame).or_else(in_state(crate::AppState::MainMenu))),
        );
    }
}

/// How long the cursor rests on an item before it is told about.
const NOTE_S: f32 = 0.35;
/// How far a press moves before it is a drag.
const DRAG_PX: f32 = 6.0;

/// The colours of a drag's target.
const FITS: Color = Color::srgb(0.47, 0.86, 0.59);
const SWAP: Color = Color::srgb(1.0, 0.76, 0.30);
const NO: Color = Color::srgb(1.0, 0.36, 0.33);

// ---------------------------------------------------------------------------------------------- state

/// What the cursor is over: an item (a drag's source, or a target it merges into or fits onto), or a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    Item {
        uid: Uid,
        at: Place,
    },
    Cell {
        grid: GridRef,
        x: u8,
        y: u8,
    },
    Port(Port),
    Pouch(u8),
    Med(u8),
    Throw(u8),
    TakeAll,
    Close,
    /// The ground beside the player: a drop there lays the item down.
    Ground,
    /// Over nothing (a drop there is no move).
    Nothing,
    /// The Gun parts tab.
    Parts,
    /// The stash's filter (0: all of it), and its Tidy.
    Filter(u8),
    Tidy,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Region {
    pub rect: Rect,
    pub spot: Spot,
}

/// A drag under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    pub uid: Uid,
    /// Its footprint (cells, upright).
    pub size: (u8, u8),
    pub rotated: bool,
    /// The cell of the item the cursor took it by (upright).
    pub grab: (u8, u8),
    /// Ctrl: half the stack.
    pub split: bool,
}

/// The right-click menu: where it opened and what it offers.
#[derive(Debug, Clone, PartialEq)]
struct Menu {
    pos: Vec2,
    rows: Vec<(&'static str, Does)>,
}

/// What a row of the menu does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    Op(InvOp),
    /// Opens the gun parts page on this gun.
    Parts(Uid),
}

/// What lies over the screen; it is laid again when this changes.
#[derive(Debug, Clone, PartialEq, Default)]
enum Shows {
    #[default]
    Nothing,
    /// The dragged item (turned).
    Ghost(Uid, bool),
    Note(Uid),
    Menu(Menu, Option<usize>),
}

type Built = (u32, Option<(u32, Grid, Vec<Uid>, Option<Uid>)>, Option<(u8, u8)>);

#[derive(Resource, Default)]
pub(super) struct InvUi {
    /// What the screen was built from: the inventory's rev and the container as it was seen.
    built: Option<Built>,
    /// The stash's first row shown, and what is picked out of it.
    scroll: u8,
    filter: u8,
    regions: Vec<Region>,
    drag: Option<Drag>,
    /// The press, before it turns into a drag (where, what).
    press: Option<(Vec2, Spot)>,
    menu: Option<Menu>,
    /// The item the cursor rests on, and for how long.
    rest: Option<(Uid, f32)>,
    shows: Shows,
    seq: u32,
    pub flash: Option<(String, f32)>,
    pub seen_refusal: u32,
    /// The container the screen opened for (F), and the one it closed.
    opened: Option<u32>,
    closed: Option<u32>,
}

/// The dragged item, under the cursor.
#[derive(Component)]
struct Ghost;

#[derive(Component)]
struct Highlight;

#[derive(Component)]
struct FlashText;

/// What was built from the inventory (built again when that changes).
#[derive(Component)]
pub(super) struct Body;

/// What lies over it: the dragged item, the note, the menu.
#[derive(Component)]
pub(super) struct Over;

// ---------------------------------------------------------------------------------------------- the rules here

/// The verdict a drop would get (the highlight's colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fits,
    /// It merges, swaps, loads or fits onto a gun.
    Swap,
    No,
}

/// The move a drop of `drag` on `spot` (over item `over`, if any) asks for (None: no move).
pub fn op_for(drag: &Drag, spot: Spot, over: Option<&Item>, dragged: Option<&Item>) -> Option<InvOp> {
    let uid = drag.uid;
    let item = dragged?;
    let move_to = |to: Place| {
        if drag.split && item.count >= 2 {
            InvOp::Split { uid, count: item.count / 2, to }
        } else {
            InvOp::Move { uid, to }
        }
    };
    // Onto another item: a part or magazine onto a gun fits it; rounds onto a magazine load it; a stack merges.
    if let Some(t) = over.filter(|t| t.uid != uid) {
        match (&item.kind, &t.kind) {
            (ItemKind::Part(_) | ItemKind::Mag(_), ItemKind::Gun { .. }) => {
                return Some(InvOp::Fit { part: uid, gun: t.uid });
            }
            (ItemKind::Rounds { .. }, ItemKind::Mag(_)) => return Some(InvOp::Load { rounds: uid, mag: t.uid }),
            _ => {}
        }
    }
    let rotated = drag.rotated;
    Some(match spot {
        Spot::Cell { grid, x, y } => {
            if over.is_some_and(|t| t.uid != uid && t.kind == item.kind) {
                // A stack: drop it on the cell (the merge).
                move_to(Place::Cell { grid, x, y, rotated })
            } else {
                let (gx, gy) = if rotated { (drag.grab.1, drag.grab.0) } else { drag.grab };
                move_to(Place::Cell { grid, x: x.saturating_sub(gx), y: y.saturating_sub(gy), rotated })
            }
        }
        Spot::Item { at, uid: t } if t != uid => match at {
            Place::Cell { grid, x, y, .. } => move_to(Place::Cell { grid, x, y, rotated }),
            other => move_to(other),
        },
        Spot::Port(p) => move_to(Place::Port(p)),
        Spot::Pouch(k) => move_to(Place::Pouch(k)),
        Spot::Med(k) => move_to(Place::Med(k)),
        Spot::Throw(k) => move_to(Place::Throw(k)),
        _ => return None,
    })
}

/// What the host would say to `op`, run on a copy: fits, swaps (a merge, a swap, a load, a part onto a gun) or no.
pub fn verdict(
    op: &InvOp,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
) -> Verdict {
    let mut sim = inv.clone();
    let mut uids = UidGen(u64::MAX / 2);
    let mut grid = open.map(|o| o.grid.clone());
    let seen: &[Uid] = open.map_or(&[], |o| o.seen.as_slice());
    let before_count = inv.items().len() + grid.as_ref().map_or(0, |g| g.items.len());
    let r = sim.apply(*op, rules, &mut uids, grid.as_mut().map(|g| Open { grid: g, seen }));
    match r {
        Err(_) => Verdict::No,
        Ok(out) => {
            let after_count = sim.items().len() + grid.as_ref().map_or(0, |g| g.items.len());
            let swapped = matches!(op, InvOp::Fit { .. } | InvOp::Load { .. })
                || !out.dropped.is_empty()
                || after_count < before_count
                || displaced(op, inv, &sim);
            if swapped { Verdict::Swap } else { Verdict::Fits }
        }
    }
}

/// Another item moved or changed too (a swap, a merge): an item that was at the target is somewhere else now, or holds
/// more.
fn displaced(op: &InvOp, before: &RaidInv, after: &RaidInv) -> bool {
    let (InvOp::Move { uid, .. } | InvOp::Split { uid, .. }) = op else { return false };
    let now = after.items();
    before
        .items()
        .into_iter()
        .filter(|(_, i)| i.uid != *uid)
        .any(|(p, i)| now.iter().find(|(_, j)| j.uid == i.uid).is_none_or(|(q, j)| *q != p || j.count != i.count))
}

/// `raid`: an extraction raid (its weapon slots are its own, whatever `mode` it is hosted in).
pub(super) fn rules_for<'a>(
    data: &'a GameData,
    frame: &str,
    mode: MatchMode,
    raid: bool,
) -> vetf_sim::inventory::raid::Rules<'a> {
    let slots = data.rules.weapon_slots.carried(mode, raid);
    vetf_sim::inventory::raid::Rules {
        data,
        frame: data.frame(frame),
        primary2: slots.primary2,
        sidearm: slots.sidearm,
        loose: false,
    }
}

/// The move that turns `item` where it lies: on the same corner, else on the nearest cell that keeps it over its old place.
/// With no room for that it is the plain turn, which the host refuses and says why. None for a square item, or one
/// that does not lie in a grid.
pub fn turn_op(
    item: &Item,
    at: Place,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
) -> Option<InvOp> {
    let Place::Cell { grid, x, y, rotated } = at else { return None };
    let (w, h) = turned(item.size(&rules.data.inventory, rules.data), rotated);
    if w == h {
        return None;
    }
    let to = |x: u8, y: u8| InvOp::Move { uid: item.uid, to: Place::Cell { grid, x, y, rotated: !rotated } };
    // (turned, it is h wide and w high)
    let mut near: Vec<(u8, u8)> = (0..h.min(x + 1)).flat_map(|l| (0..w.min(y + 1)).map(move |u| (l, u))).collect();
    near.sort_by_key(|(l, u)| l + u);
    let fits =
        near.into_iter().map(|(l, u)| to(x - l, y - u)).find(|op| verdict(op, inv, open, rules) == Verdict::Fits);
    Some(fits.unwrap_or(to(x, y)))
}

/// The move that puts `item` on: a gun, a shield, a quick access upgrade or a backpack to its port, a magazine, a heal or
/// a throwable to a pocket, a part onto a gun in hand. An empty place first, else one it swaps or merges with; none for
/// something already on, or with nowhere to go.
pub fn equip_op(
    item: &Item,
    at: Place,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
) -> Option<InvOp> {
    if !matches!(at, Place::Cell { .. }) {
        return None;
    }
    let uid = item.uid;
    let to = |p: Place| InvOp::Move { uid, to: p };
    let pockets = |n: usize, place: fn(u8) -> Place| (0..n as u8).map(|k| to(place(k))).collect::<Vec<_>>();
    let ops: Vec<InvOp> = match &item.kind {
        ItemKind::Gun { .. } => Port::GUNS.map(|p| to(Place::Port(p))).to_vec(),
        ItemKind::Rig(_) => vec![to(Place::Port(Port::Rig))],
        ItemKind::Bag { .. } => vec![to(Place::Port(Port::Bag))],
        ItemKind::Tank(_) => Port::SHIELDS.map(|p| to(Place::Port(p))).to_vec(),
        ItemKind::Mag(_) => pockets(inv.pouches.len(), Place::Pouch),
        ItemKind::Heal(_) => pockets(inv.med.len(), Place::Med),
        ItemKind::Throw(_) => pockets(inv.throws.len(), Place::Throw),
        ItemKind::Part(_) => {
            Port::GUNS.into_iter().filter_map(|p| Some(InvOp::Fit { part: uid, gun: inv.port(p)?.uid })).collect()
        }
        _ => Vec::new(),
    };
    let find = |want: Verdict| ops.iter().find(|op| verdict(op, inv, open, rules) == want).copied();
    find(Verdict::Fits).or_else(|| find(Verdict::Swap))
}

/// What the right-click menu offers for `item`.
fn menu_for(
    item: &Item,
    at: Place,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
    stash: bool,
) -> Vec<(&'static str, Does)> {
    let uid = item.uid;
    let theirs = matches!(at, Place::Cell { grid: GridRef::Container, .. });
    let mut rows = Vec::new();
    if let Some(op) = equip_op(item, at, inv, open, rules) {
        rows.push((if matches!(op, InvOp::Fit { .. }) { "Fit on your gun" } else { "Equip" }, Does::Op(op)));
    }
    if !theirs && matches!(item.kind, ItemKind::Gun { .. }) {
        rows.push(("Change parts", Does::Parts(uid)));
    }
    if theirs {
        rows.push(("Take", Does::Op(InvOp::Quick { uid })));
    } else if open.is_some() {
        rows.push((if stash { "Put in the stash" } else { "Move across" }, Does::Op(InvOp::Quick { uid })));
    }
    if matches!(&item.kind, ItemKind::Mag(m) if m.rounds > 0) && !theirs && !inv.loose_rounds {
        rows.push(("Take the rounds out", Does::Op(InvOp::Unload { mag: uid })));
    }
    if !theirs && !stash {
        rows.push(("Drop", Does::Op(InvOp::Drop { uid })));
    }
    rows
}

// ---------------------------------------------------------------------------------------------- open and close

/// The stash as the screen shows it, read again whenever it changes.
#[derive(Resource, Default)]
pub(super) struct Packing {
    /// The player is between raids (the menu, or a raid's lobby): the screen is the stash's.
    pub on: bool,
    pub kit: Option<PlayerInventory>,
    /// Things that do not fit in the stash's grid.
    pub over: usize,
    /// Goes up with every reading.
    rev: u32,
}

impl Packing {
    pub fn read(&mut self, stash: &Stash, data: &GameData) {
        let (grid, over) = stash.grid(data);
        self.rev = self.rev.wrapping_add(1);
        self.over = over.len();
        let seen = grid.items.iter().map(|p| p.item.uid).collect();
        let open = ContainerView {
            id: 0,
            of: 0,
            name: "Stash".into(),
            tier: None,
            look: vetf_sim::inventory::world::ContainerLook::Prop,
            grid,
            seen,
            search: Search::default(),
        };
        let inv = RaidInv { rev: self.rev, ..stash.kit(data) };
        self.kit =
            Some(PlayerInventory { player: 0, inv, open: Some(open), refused: None, done: 0, haul: None, own: None });
    }
}

/// Whether the screen is the stash's, and what is in it.
fn prepare(
    state: Res<State<crate::AppState>>,
    matches: Query<&MatchState>,
    stash: Res<Stash>,
    data: Res<Data>,
    mut screens: ResMut<Screens>,
    mut packing: ResMut<Packing>,
) {
    let on = match state.get() {
        crate::AppState::MainMenu => true,
        _ => matches.iter().next().is_some_and(|m| m.settings.raid && m.phase == MatchPhase::Lobby),
    };
    if packing.on != on {
        packing.on = on;
        // the raid starts: the stash is behind them
        if screens.contains(Screen::Inventory) {
            screens.close(Screen::Inventory);
        }
    }
    if on && screens.contains(Screen::Inventory) && (packing.kit.is_none() || stash.is_changed()) {
        packing.read(&stash, &data);
    }
}

/// What the screen is about: the player's inventory in the match, or the stash and the robot between raids.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Source<'w, 's> {
    me: Mine<'w, 's>,
    invs: Query<'w, 's, &'static PlayerInventory>,
    matches: Query<'w, 's, &'static MatchState>,
    pub packing: Res<'w, Packing>,
    active: Res<'w, crate::loadout::ActiveLoadout>,
}

impl Source<'_, '_> {
    pub fn inventory(&self) -> Option<&PlayerInventory> {
        if self.packing.on { self.packing.kit.as_ref() } else { my_inventory(&self.me, &self.invs) }
    }

    /// The frame the player is, the match's mode, and whether it is a raid.
    pub fn who(&self) -> (String, MatchMode, bool) {
        if self.packing.on {
            return (self.active.0.frame.clone(), MatchMode::Tdm, true);
        }
        let frame = self.me.iter().next().map(|(_, l, _)| l.0.frame.clone()).unwrap_or_default();
        let m = self.matches.iter().next();
        (frame, m.map_or(MatchMode::Ffa, |m| m.mode), m.is_some_and(|m| m.settings.raid))
    }

    /// How full shield `i` is (0: the main one).
    fn fuel(&self, i: usize) -> f32 {
        if self.packing.on {
            let worn = self.packing.kit.as_ref().is_some_and(|k| k.inv.port(Port::SHIELDS[i]).is_some());
            return worn as u8 as f32;
        }
        self.me.iter().next().map_or(0.0, |(_, l, v)| v.shield.cell(i).fuel / l.0.tanks()[i].capacity.max(1.0))
    }
}

/// Runs the moves: the host does in a match, the stash itself between raids.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Mover<'w, 's> {
    senders: Query<'w, 's, &'static mut MessageSender<InvRequest>, With<Client>>,
    stash: ResMut<'w, Stash>,
    pub cli: Res<'w, crate::config::Cli>,
}

impl Mover<'_, '_> {
    pub fn run(&mut self, ui: &mut InvUi, packing: bool, op: InvOp, rules: &vetf_sim::inventory::raid::Rules) {
        if !packing {
            send(&mut self.senders, ui, op);
            return;
        }
        match self.stash.apply(op, rules) {
            Ok(()) => self.stash.keep(&self.cli),
            Err(why) => ui.flash = Some((sentence(why.label()), 1.6)),
        }
    }
}

type Mine<'w, 's> = Query<'w, 's, (&'static PlayerId, &'static PlayerLoadout, &'static Vitals), With<Controlled>>;

fn my_inventory<'a>(me: &Mine, invs: &'a Query<&PlayerInventory>) -> Option<&'a PlayerInventory> {
    let (id, ..) = me.iter().next()?;
    invs.iter().find(|i| i.player == id.0)
}

fn send(senders: &mut Query<&mut MessageSender<InvRequest>, With<Client>>, ui: &mut InvUi, op: InvOp) {
    ui.seq = ui.seq.wrapping_add(1);
    for mut s in senders.iter_mut() {
        s.send::<ReliableChannel>(InvRequest { seq: ui.seq, op });
    }
}

/// The Inventory key; F on a container opens the screen; closing it closes the container; a death closes it.
#[allow(clippy::too_many_arguments)]
fn toggle(
    mut devices: BindDevices,
    settings: Res<Settings>,
    control: Res<LocalControl>,
    me: Mine,
    invs: Query<&PlayerInventory>,
    mut screens: ResMut<Screens>,
    mut ui: ResMut<InvUi>,
    mut senders: Query<&mut MessageSender<InvRequest>, With<Client>>,
    (packing, bench): (Res<Packing>, Res<Bench>),
) {
    if packing.on {
        return;
    }
    let mine = my_inventory(&me, &invs);
    let alive = me.iter().next().is_some_and(|(_, _, v)| !v.health.dead);
    let open_now = screens.contains(Screen::Inventory);
    if mine.is_none() || !alive {
        if open_now {
            screens.remove(Screen::GunParts);
            screens.remove(Screen::Inventory);
        }
        ui.drag = None;
        return;
    }
    let Some(inv) = mine else { return };
    let container = inv.open.as_ref().map(|o| o.id);
    // F opened a container: the screen opens with it.
    if container.is_some() && container != ui.opened {
        ui.opened = container;
        ui.closed = None;
        if !open_now && screens.is_empty() {
            screens.push(Screen::Inventory);
        }
    }
    if container.is_none() {
        ui.opened = None;
    }
    let pressed = !control.paused && settings.keybinds.just_pressed(Action::Inventory, &devices.read());
    if pressed {
        if screens.top() == Some(Screen::Inventory) {
            screens.pop();
        } else if screens.top() == Some(Screen::GunParts) && !bench.naming {
            screens.close(Screen::Inventory);
        } else if screens.is_empty() {
            screens.push(Screen::Inventory);
        }
    }
    // Closed (the key, Esc): the container closes too.
    if !screens.contains(Screen::Inventory) {
        ui.drag = None;
        ui.press = None;
        ui.menu = None;
        if let Some(id) = container
            && ui.closed != Some(id)
        {
            ui.closed = Some(id);
            send(&mut senders, &mut ui, InvOp::Close);
        }
    }
}

// ---------------------------------------------------------------------------------------------- building

/// The screen's root: the dimmed game, and the 1920 x 1080 frame with what is built and what lies over it.
pub(super) fn root(commands: &mut Commands, z: i32) -> Entity {
    let full = || Node { width: px(REF_WIDTH), height: px(REF_HEIGHT), ..abs(Some(0.0), None, Some(0.0), None) };
    commands
        .spawn((
            ScreenRoot(Screen::Inventory),
            GlobalZIndex(z),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            look::scrim(),
            Pickable::IGNORE,
        ))
        .with_children(|r| {
            r.spawn((
                Node { width: px(REF_WIDTH), height: px(REF_HEIGHT), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|f| {
                f.spawn((full(), Body, Pickable::IGNORE));
                f.spawn((full(), Over, Pickable::IGNORE));
            });
        })
        .id()
}

/// What the screen is drawn with.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Paint<'w> {
    pub data: Res<'w, Data>,
    pub fonts: Option<Res<'w, UiFonts>>,
    images: Option<Res<'w, InvImages>>,
    server: Option<Res<'w, AssetServer>>,
    art: Option<Res<'w, FrontArt>>,
}

impl Paint<'_> {
    pub fn builder<'a>(&'a self, fonts: &'a UiFonts) -> Builder<'a> {
        Builder {
            fonts,
            images: self.images.as_deref(),
            server: self.server.as_deref(),
            slant: self.art.as_deref().map(FrontArt::orange),
            data: &self.data,
            worth: true,
            regions: Vec::new(),
        }
    }
}

/// Builds the screen when it opens and again whenever the inventory or the open container changes.
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    screens: Res<Screens>,
    paint: Paint,
    settings: Res<Settings>,
    from: Source,
    roots: Query<&ScreenRoot>,
    bodies: Query<Entity, With<Body>>,
    mut ui: ResMut<InvUi>,
) {
    let shown = roots.iter().any(|r| r.0 == Screen::Inventory);
    if screens.top() != Some(Screen::Inventory) {
        if !screens.contains(Screen::Inventory) && ui.built.is_some() {
            ui.built = None;
            (ui.drag, ui.press, ui.menu, ui.rest) = (None, None, None, None);
        }
        return;
    }
    let (Some(fonts), Some(inv)) = (paint.fonts.as_deref(), from.inventory()) else { return };
    let packing = from.packing.on;
    let page = packing.then_some((ui.scroll, ui.filter));
    let key = (inv.inv.rev, inv.open.as_ref().map(|o| (o.id, o.grid.clone(), o.seen.clone(), o.search.item)), page);
    if shown && ui.built.as_ref() == Some(&key) {
        return;
    }
    if !shown {
        // (over the lobby; in a match under what opens over it)
        root(&mut commands, if packing { 100 + 10 * screens.iter().count() as i32 } else { 40 });
    }
    let (frame, mode, raid) = from.who();
    let rules = rules_for(&paint.data, &frame, mode, raid);
    let bind = |a: Action| settings.keybinds.slot(a, 0).map(|b| b.label()).unwrap_or_default();
    let view = Shown {
        inv: &inv.inv,
        open: inv.open.as_ref(),
        rules: &rules,
        frame: &frame,
        keys: [bind(Action::Heal), bind(Action::ThrowWheel)],
        stash: page.map(|(top, filter)| StashPage { top, filter, over: from.packing.over }),
    };
    for e in &bodies {
        let mut b = Builder { worth: from.who().2, ..paint.builder(fonts) };
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            b.build(p, &view);
            p.spawn((
                Node { position_type: PositionType::Absolute, border: UiRect::all(px(2)), ..default() },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                Highlight,
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
            p.spawn((look::words(fonts, look::RIGHT, 1040.0, "", 20.0, NO), FlashText));
        });
        ui.regions = b.regions;
    }
    if !bodies.is_empty() {
        ui.built = Some(key);
        // An item that is gone is not told about, and its menu offers nothing any more.
        ui.menu = None;
        let gone = |uid: Uid| find_item(&inv.inv, inv.open.as_ref(), uid).is_none();
        if ui.rest.is_some_and(|(u, _)| gone(u)) {
            ui.rest = None;
        }
        if ui.drag.is_some_and(|d| gone(d.uid)) {
            ui.drag = None;
        }
    }
}

// ---------------------------------------------------------------------------------------------- input

/// The cursor in the screen's 1920 × 1080 frame.
pub(crate) fn cursor(windows: &Query<&Window, With<PrimaryWindow>>, scale: f32) -> Option<Vec2> {
    let w = windows.iter().next()?;
    let c = w.cursor_position()? / scale.max(1e-3);
    let size = Vec2::new(w.width(), w.height()) / scale.max(1e-3);
    Some(c - (size - Vec2::new(REF_WIDTH, REF_HEIGHT)) / 2.0)
}

fn hit(regions: &[Region], pos: Vec2, items: bool) -> Option<Spot> {
    regions
        .iter()
        .rev()
        .filter(|r| r.rect.contains(pos))
        .map(|r| r.spot)
        .find(|s| items == matches!(s, Spot::Item { .. }))
}

/// The target under the cursor: an item tile over the place under it (a cell, a port, a pouch, a socket, a body part).
fn target(regions: &[Region], pos: Vec2) -> (Spot, Option<Uid>) {
    let item = hit(regions, pos, true);
    let place = hit(regions, pos, false);
    let over = match item {
        Some(Spot::Item { uid, .. }) => Some(uid),
        _ => None,
    };
    let spot = match (place, item) {
        (Some(s @ Spot::Cell { .. }), _) => s,
        (Some(s), _) if !matches!(s, Spot::Nothing) => s,
        (_, Some(i)) => i,
        _ => Spot::Nothing,
    };
    (spot, over)
}

fn find_item<'a>(inv: &'a RaidInv, open: Option<&'a ContainerView>, uid: Uid) -> Option<&'a Item> {
    inv.item(uid).or_else(|| open.and_then(|o| o.grid.find(uid)).map(|p| &p.item))
}

/// The item a press at `start` takes along: `at` is where it lies, `rect` its tile. It hangs from the cursor by the cell it
/// was taken by.
fn drag_from(item: &Item, at: Place, rect: Rect, start: Vec2, data: &GameData, split: bool) -> Drag {
    let rotated = matches!(at, Place::Cell { rotated: true, .. });
    let size = item.size(&data.inventory, data);
    let (w, h) = turned(size, rotated);
    let share = (start - rect.min) / rect.size().max(Vec2::ONE);
    let cell = |s: f32, n: u8| ((s * n as f32).max(0.0) as u8).min(n.saturating_sub(1));
    let (x, y) = (cell(share.x, w), cell(share.y, h));
    let grab = if rotated { (y, x) } else { (x, y) };
    Drag { uid: item.uid, size, rotated, grab, split: split && item.count >= 2 }
}

/// Presses, drags, drops, the menu and the keys.
#[allow(clippy::too_many_arguments)]
fn mouse(
    mut screens: ResMut<Screens>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<Data>,
    from: Source,
    (mut ui, mut bench): (ResMut<InvUi>, ResMut<Bench>),
    mut mover: Mover,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
) {
    let turned_by: f32 = wheel.read().map(|w| w.y).sum();
    if screens.top() != Some(Screen::Inventory) {
        ui.menu = None;
        return;
    }
    let Some(mine) = from.inventory() else { return };
    let Some(pos) = cursor(&windows, scale.0) else { return };
    let packing = from.packing.on;
    let data = &**data;
    let (inv, open) = (&mine.inv, mine.open.as_ref());
    let (frame, mode, raid) = from.who();
    let rules = rules_for(data, &frame, mode, raid);
    if packing
        && turned_by != 0.0
        && let Some(o) = open
    {
        let to = (ui.scroll as i32 - turned_by.signum() as i32 * 2).clamp(0, look::last_top(&o.grid) as i32) as u8;
        if ui.scroll != to {
            ui.scroll = to;
            ui.menu = None;
        }
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let under = match hit(&ui.regions, pos, true) {
        Some(Spot::Item { uid, at }) => find_item(inv, open, uid).map(|i| (i, at)),
        _ => None,
    };
    if keys.just_pressed(KeyCode::KeyR) {
        if let Some(d) = ui.drag.as_mut() {
            d.rotated = !d.rotated;
        } else if ui.press.is_none()
            && ui.menu.is_none()
            && let Some(op) = under.and_then(|(item, at)| turn_op(item, at, inv, open, &rules))
        {
            mover.run(&mut ui, packing, op, &rules);
            return;
        }
    }
    if keys.just_pressed(KeyCode::Delete)
        && !packing
        && ui.drag.is_none()
        && let Some((item, _)) = under
        && inv.item(item.uid).is_some()
    {
        mover.run(&mut ui, packing, InvOp::Drop { uid: item.uid }, &rules);
        return;
    }
    if buttons.just_pressed(MouseButton::Right) && ui.drag.is_none() {
        ui.press = None;
        ui.menu = under
            .map(|(item, at)| Menu { pos, rows: menu_for(item, at, inv, open, &rules, packing) })
            .filter(|m| !m.rows.is_empty());
        return;
    }
    if buttons.just_pressed(MouseButton::Left) {
        // The menu takes the click, wherever it lands.
        if let Some(m) = ui.menu.take() {
            let row = look::menu_rows(m.pos, m.rows.len()).iter().position(|r| r.contains(pos));
            match row.and_then(|i| m.rows.get(i)).map(|r| r.1) {
                Some(Does::Op(op)) => mover.run(&mut ui, packing, op, &rules),
                Some(Does::Parts(gun)) => bench.open(gun, &mut screens),
                None => {}
            }
            return;
        }
        match (under, hit(&ui.regions, pos, false)) {
            (Some((item, at)), _) => ui.press = Some((pos, Spot::Item { uid: item.uid, at })),
            (None, Some(Spot::TakeAll)) => mover.run(&mut ui, packing, InvOp::TakeAll, &rules),
            (None, Some(Spot::Close)) => {
                screens.pop();
            }
            (None, Some(Spot::Parts)) => {
                if let Some(gun) = super::bench::guns(inv).first() {
                    bench.open(*gun, &mut screens);
                }
            }
            (None, Some(Spot::Filter(k))) => ui.filter = k,
            (None, Some(Spot::Tidy)) => {
                mover.stash.tidy(data);
                mover.stash.keep(&mover.cli);
            }
            _ => {}
        }
        return;
    }
    // A press that moves becomes a drag.
    if buttons.pressed(MouseButton::Left)
        && ui.drag.is_none()
        && let Some((start, Spot::Item { uid, at })) = ui.press
        && start.distance(pos) > DRAG_PX
    {
        ui.press = None;
        let rect = ui.regions.iter().find(|r| r.spot == Spot::Item { uid, at }).map(|r| r.rect);
        ui.drag = find_item(inv, open, uid).zip(rect).map(|(i, r)| drag_from(i, at, r, start, data, ctrl));
    }
    if buttons.just_released(MouseButton::Left) {
        let press = ui.press.take();
        let Some(d) = ui.drag.take() else {
            // A click: Alt puts it on, Ctrl moves it across.
            if let Some((_, Spot::Item { uid, at })) = press {
                let op = match find_item(inv, open, uid) {
                    Some(i) if alt => equip_op(i, at, inv, open, &rules),
                    Some(_) if ctrl => Some(InvOp::Quick { uid }),
                    _ => None,
                };
                if let Some(op) = op {
                    mover.run(&mut ui, packing, op, &rules);
                }
            }
            return;
        };
        let (spot, over) = target(&ui.regions, pos);
        let op = if spot == Spot::Ground {
            inv.item(d.uid).is_some().then_some(InvOp::Drop { uid: d.uid })
        } else {
            op_for(&d, spot, over.and_then(|u| find_item(inv, open, u)), find_item(inv, open, d.uid))
        };
        if let Some(op) = op {
            mover.run(&mut ui, packing, op, &rules);
        }
    }
}

/// The side of the cells under the cursor (a big wreck's are smaller).
fn cell_at(regions: &[Region], pos: Vec2) -> f32 {
    let cell = |r: &&Region| matches!(r.spot, Spot::Cell { .. }) && r.rect.contains(pos);
    regions.iter().rev().find(cell).map_or(C, |r| r.rect.width())
}

/// Where a drag's drop would land and what the host would say to it.
fn landing(
    ui: &InvUi,
    pos: Vec2,
    d: &Drag,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
) -> Option<(Verdict, Rect)> {
    let (spot, over) = target(&ui.regions, pos);
    let rect_of = |s: Spot| ui.regions.iter().find(|r| r.spot == s).map(|r| r.rect);
    if spot == Spot::Ground {
        return rect_of(spot).filter(|_| inv.item(d.uid).is_some()).map(|r| (Verdict::Fits, r));
    }
    let over_item = over.and_then(|u| find_item(inv, open, u));
    let op = op_for(d, spot, over_item, find_item(inv, open, d.uid))?;
    let to_cell = match op {
        InvOp::Move { to: Place::Cell { x, y, .. }, .. } | InvOp::Split { to: Place::Cell { x, y, .. }, .. }
            if !matches!(spot, Spot::Item { .. }) || over_item.is_none() =>
        {
            // The footprint at the cell it would take.
            let (w, h) = turned(d.size, d.rotated);
            rect_of(Spot::Cell { grid: grid_of(spot), x, y })
                .map(|r| Rect::from_corners(r.min, r.min + r.width() * Vec2::new(w as f32, h as f32)))
        }
        _ => None,
    };
    let item = |r: &&Region| matches!(r.spot, Spot::Item { uid, .. } if Some(uid) == over);
    let rect = to_cell.or_else(|| ui.regions.iter().find(item).map(|r| r.rect)).or_else(|| rect_of(spot))?;
    Some((verdict(&op, inv, open, rules), rect))
}

/// The drag's target, the search and fuel bars and the refusal, every frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn overlay(
    screens: Res<Screens>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    data: Res<Data>,
    from: Source,
    mut ui: ResMut<InvUi>,
    mut light: Query<(&mut Node, &mut Visibility, &mut BackgroundColor, &mut BorderColor), With<Highlight>>,
    mut bars: Query<(&mut Node, Option<&FuelBar>), (Or<(With<SearchBar>, With<FuelBar>)>, Without<Highlight>)>,
    mut flash: Query<&mut Text, With<FlashText>>,
) {
    if screens.top() != Some(Screen::Inventory) {
        return;
    }
    let Some(mine) = from.inventory() else { return };
    let data = &**data;
    // A refusal says why.
    if let Some((seq, why)) = mine.refused
        && seq != ui.seen_refusal
    {
        ui.seen_refusal = seq;
        ui.flash = Some((sentence(why.label()), 1.6));
    }
    if let Some((_, t)) = ui.flash.as_mut() {
        *t -= time.delta_secs();
    }
    if ui.flash.as_ref().is_some_and(|(_, t)| *t <= 0.0) {
        ui.flash = None;
    }
    let text = ui.flash.as_ref().map_or("", |(s, _)| s.as_str());
    for mut t in &mut flash {
        if t.0 != text {
            t.0 = text.to_string();
        }
    }
    let search = mine.open.as_ref().map_or(0.0, |o| {
        let Search { item, t, total } = o.search;
        if item.is_some() && total > 0.0 { (t / total).clamp(0.0, 1.0) } else { 0.0 }
    });
    for (mut n, fuel) in &mut bars {
        let want = px(fuel.map_or(BAR_W * search, |f| look::fuel_width(f.0, from.fuel(f.0 as usize))));
        if n.width != want {
            n.width = want;
        }
    }
    let (frame, mode, raid) = from.who();
    let rules = rules_for(data, &frame, mode, raid);
    let shown = ui
        .drag
        .zip(cursor(&windows, scale.0))
        .and_then(|(d, pos)| landing(&ui, pos, &d, &mine.inv, mine.open.as_ref(), &rules));
    for (mut n, mut vis, mut bg, mut border) in &mut light {
        let Some((v, r)) = shown else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let c = match v {
            Verdict::Fits => FITS,
            Verdict::Swap => SWAP,
            Verdict::No => NO,
        };
        (n.left, n.top) = (px(r.min.x), px(r.min.y));
        (n.width, n.height) = (px(r.width() + 1.0), px(r.height() + 1.0));
        *bg = BackgroundColor(c.with_alpha(0.32));
        *border = BorderColor::all(c);
        *vis = Visibility::Visible;
    }
}

/// The dragged item under the cursor, the note about the item it rests on, and the right-click menu.
#[allow(clippy::too_many_arguments)]
fn over(
    mut commands: Commands,
    screens: Res<Screens>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    paint: Paint,
    from: Source,
    mut ui: ResMut<InvUi>,
    layer: Query<Entity, With<Over>>,
    mut ghosts: Query<&mut Node, With<Ghost>>,
) {
    let pos = cursor(&windows, scale.0).filter(|_| screens.top() == Some(Screen::Inventory));
    let (Some(pos), Some(mine), Some(fonts)) = (pos, from.inventory(), paint.fonts.as_deref()) else {
        ui.rest = None;
        ui.shows = Shows::Nothing;
        return;
    };
    let (inv, open) = (&mine.inv, mine.open.as_ref());
    // Resting on an item.
    let on = match hit(&ui.regions, pos, true) {
        Some(Spot::Item { uid, .. }) if ui.drag.is_none() && ui.press.is_none() && ui.menu.is_none() => Some(uid),
        _ => None,
    };
    let rested = ui.rest.filter(|(u, _)| Some(*u) == on).map_or(0.0, |(_, t)| t);
    ui.rest = on.map(|u| (u, rested + time.delta_secs()));

    let want = match (&ui.drag, &ui.menu, ui.rest) {
        (Some(d), ..) => Shows::Ghost(d.uid, d.rotated),
        (None, Some(m), _) => {
            Shows::Menu(m.clone(), look::menu_rows(m.pos, m.rows.len()).iter().position(|r| r.contains(pos)))
        }
        (None, None, Some((u, t))) if t >= NOTE_S => Shows::Note(u),
        _ => Shows::Nothing,
    };
    let Ok(layer) = layer.single() else { return };
    // Where the ghost hangs: under the cursor by the cell it was taken by.
    let c = cell_at(&ui.regions, pos);
    let hang = ui.drag.map(|d| {
        let ((w, h), (gx, gy)) = (turned(d.size, d.rotated), turned(d.grab, d.rotated));
        let min = pos - c * (Vec2::new(gx as f32, gy as f32) + 0.5);
        Rect::from_corners(min, min + c * Vec2::new(w as f32, h as f32))
    });
    if ui.shows != want {
        commands.entity(layer).despawn_related::<Children>().with_children(|p| match &want {
            Shows::Nothing => {}
            Shows::Ghost(uid, rotated) => {
                let (Some(item), Some(r)) = (find_item(inv, open, *uid), hang) else { return };
                p.spawn((
                    Ghost,
                    Node { width: px(0), height: px(0), ..abs(Some(r.min.x), None, Some(r.min.y), None) },
                    Pickable::IGNORE,
                ))
                .with_children(|g| {
                    let b = Builder { worth: from.who().2, ..paint.builder(fonts) };
                    b.tile(g, (0.0, 0.0, r.width() + 1.0, r.height() + 1.0), item, *rotated);
                    if r.width() != r.height() {
                        look::turn_tag(g, fonts, r.width() + 10.0, r.height() - 28.0);
                    }
                });
            }
            Shows::Note(uid) => {
                if let Some(item) = find_item(inv, open, *uid) {
                    let b = Builder { worth: from.who().2, ..paint.builder(fonts) };
                    look::note(&b, p, inv, item, pos);
                }
            }
            Shows::Menu(m, on) => {
                let rows: Vec<&str> = m.rows.iter().map(|r| r.0).collect();
                look::menu(p, fonts, m.pos, &rows, *on);
            }
        });
        ui.shows = want;
    } else if let Some(r) = hang {
        for mut n in &mut ghosts {
            (n.left, n.top) = (px(r.min.x), px(r.min.y));
        }
    }
}

fn grid_of(spot: Spot) -> GridRef {
    match spot {
        Spot::Cell { grid, .. } => grid,
        Spot::Item { at: Place::Cell { grid, .. }, .. } => grid,
        _ => GridRef::Bay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::inventory::MagState;
    use vetf_sim::inventory::raid::Rules;

    fn setup() -> (GameData, RaidInv, UidGen) {
        let d = GameData::embedded();
        let mut inv = RaidInv::new(&d.inventory, (1, 2));
        inv.bay = Grid::new(6, 2);
        (d, inv, UidGen(100))
    }

    fn rules(d: &GameData) -> Rules<'_> {
        Rules { data: d, frame: d.frame("standard"), primary2: true, sidearm: true, loose: false }
    }

    fn drag_of(uid: Uid) -> Drag {
        Drag { uid, size: (1, 1), rotated: false, grab: (0, 0), split: false }
    }

    /// The highlight: teal where it goes, amber where it merges, swaps, loads or fits onto a gun, red where it cannot.
    #[test]
    fn the_drag_highlight_follows_the_hosts_rules() {
        let (d, mut inv, mut u) = setup();
        let r = rules(&d);
        let gauze = Item::new(u.fresh(), ItemKind::Heal("gauze".into()));
        let g = gauze.uid;
        inv.bay.place(gauze, 0, 0, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
        // an empty cell: teal
        let op = op_for(&drag_of(g), Spot::Cell { grid: GridRef::Bay, x: 3, y: 1 }, None, inv.item(g)).unwrap();
        assert_eq!(op, InvOp::Move { uid: g, to: Place::Cell { grid: GridRef::Bay, x: 3, y: 1, rotated: false } });
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Fits);
        // a THROW socket: red
        let op = op_for(&drag_of(g), Spot::Throw(0), None, inv.item(g)).unwrap();
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::No);
        // onto another gauze stack: amber (a merge)
        let more = Item { uid: u.fresh(), kind: ItemKind::Heal("gauze".into()), count: 1 };
        let m = more.uid;
        inv.bay.place(more, 5, 1, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
        let spot = Spot::Cell { grid: GridRef::Bay, x: 5, y: 1 };
        let op = op_for(&drag_of(g), spot, inv.item(m), inv.item(g)).unwrap();
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Swap);
        // rounds onto a magazine: a load (amber); a part onto a gun: a fit (amber)
        let mag = Item::new(
            u.fresh(),
            ItemKind::Mag(MagState { part: "mag_30".into(), ammo: vetf_sim::data::AmmoChoice::STANDARD, rounds: 0 }),
        );
        let mag_uid = mag.uid;
        inv.pouches[0] = Some(mag);
        let rounds = Item {
            uid: u.fresh(),
            kind: ItemKind::Rounds {
                class: vetf_sim::data::WeaponClass::AssaultRifle,
                ammo: vetf_sim::data::AmmoChoice::STANDARD,
            },
            count: 20,
        };
        let rid = rounds.uid;
        inv.bay.place(rounds, 1, 0, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
        let op = op_for(&drag_of(rid), Spot::Pouch(0), inv.item(mag_uid), inv.item(rid)).unwrap();
        assert_eq!(op, InvOp::Load { rounds: rid, mag: mag_uid });
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Swap);
        let gun = Item::new(
            u.fresh(),
            ItemKind::Gun {
                weapon: "ar7_mako".into(),
                parts: vetf_sim::inventory::default_parts(&d, "ar7_mako"),
                mag: None,
            },
        );
        let gun_uid = gun.uid;
        inv.stow(gun, &r, &mut u).unwrap();
        let red_dot = Item::new(u.fresh(), ItemKind::Part("optic_reddot".into()));
        let rd = red_dot.uid;
        inv.bay.place(red_dot, 2, 0, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
        let op = op_for(&drag_of(rd), Spot::Port(Port::Primary), inv.item(gun_uid), inv.item(rd)).unwrap();
        assert_eq!(op, InvOp::Fit { part: rd, gun: gun_uid });
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Swap);
    }

    /// Alt+click: an empty pocket first, then a swap; a part goes onto a gun; what is on already stays.
    #[test]
    fn equipping_finds_the_place() {
        let (d, mut inv, mut u) = setup();
        let r = rules(&d);
        let mut put = |inv: &mut RaidInv, kind: ItemKind, x: u8| {
            let i = Item::new(u.fresh(), kind);
            inv.bay.place(i.clone(), x, 0, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
            (i, Place::Cell { grid: GridRef::Bay, x, y: 0, rotated: false })
        };
        let (gauze, at) = put(&mut inv, ItemKind::Heal("gauze".into()), 0);
        let to_med = |k| Some(InvOp::Move { uid: gauze.uid, to: Place::Med(k) });
        assert_eq!(equip_op(&gauze, at, &inv, None, &r), to_med(0));
        for k in 0..inv.med.len() {
            inv.med[k] = Some(Item::new(500 + k as u64, ItemKind::Heal("vial_1".into())));
        }
        assert_eq!(equip_op(&gauze, at, &inv, None, &r), to_med(0), "it swaps");
        assert_eq!(equip_op(&gauze, Place::Med(0), &inv, None, &r), None, "on already");
        let (dot, at) = put(&mut inv, ItemKind::Part("optic_reddot".into()), 1);
        assert_eq!(equip_op(&dot, at, &inv, None, &r), None, "no gun");
        let (scrap, at) = put(&mut inv, ItemKind::Material("scrap".into()), 2);
        assert_eq!(equip_op(&scrap, at, &inv, None, &r), None);
        let rows = menu_for(&scrap, at, &inv, None, &r, false);
        assert_eq!(rows, [("Drop", Does::Op(InvOp::Drop { uid: scrap.uid }))]);
    }

    /// R on an item that lies in a grid: on the same corner, else moved over just enough, else the host refuses it.
    #[test]
    fn an_item_turns_where_it_lies() {
        let (d, inv, mut u) = setup();
        let r = rules(&d);
        let gun = Item::new(u.fresh(), ItemKind::Gun { weapon: "ar7_mako".into(), parts: Vec::new(), mag: None });
        let gauze = Item::new(u.fresh(), ItemKind::Heal("gauze".into()));
        let (w, h) = gun.size(&d.inventory, &d);
        assert!(w > h, "a long gun: {w} x {h}");
        // A box `tall` rows high with the gun at (0, `y`), and a gauze under its left end when `full`.
        let turn = |tall: u8, y: u8, full: bool| {
            let mut grid = Grid::new(w, tall);
            let mut lay = |i: &Item, x, y| assert!(grid.place(i.clone(), x, y, false, &d.inventory, &d).is_ok());
            lay(&gun, 0, y);
            if full {
                lay(&gauze, 0, h);
            }
            let open = ContainerView {
                id: 1,
                of: 1,
                name: String::new(),
                tier: None,
                look: vetf_sim::inventory::world::ContainerLook::Prop,
                grid,
                seen: vec![gun.uid, gauze.uid],
                search: Search::default(),
            };
            let at = Place::Cell { grid: GridRef::Container, x: 0, y, rotated: false };
            let op = turn_op(&gun, at, &inv, Some(&open), &r).expect("it is not square");
            (op, verdict(&op, &inv, Some(&open), &r))
        };
        let to = |x, y| InvOp::Move { uid: gun.uid, to: Place::Cell { grid: GridRef::Container, x, y, rotated: true } };
        assert_eq!(turn(w, 0, false), (to(0, 0), Verdict::Fits), "on its corner");
        assert_eq!(turn(w, w - h, false), (to(0, 0), Verdict::Fits), "up, off the bottom");
        assert_eq!(turn(h, 0, false), (to(0, 0), Verdict::No), "no room to stand");
        let (_, said) = turn(w, 0, true);
        assert_eq!(said, Verdict::No, "never a swap with what is beside it");
        let at = Place::Cell { grid: GridRef::Bay, x: 0, y: 0, rotated: false };
        assert_eq!(turn_op(&gauze, at, &inv, None, &r), None, "a square item");
    }

    /// A long gun taken by its far end hangs from there, lying or turned.
    #[test]
    fn a_drag_hangs_from_the_cell_it_was_taken_by() {
        let d = GameData::embedded();
        let gun = Item::new(1, ItemKind::Gun { weapon: "ar7_mako".into(), parts: Vec::new(), mag: None });
        let (w, h) = gun.size(&d.inventory, &d);
        let cell = |rotated| Place::Cell { grid: GridRef::Bag, x: 0, y: 0, rotated };
        let lying = Rect::new(0.0, 0.0, w as f32 * C, h as f32 * C);
        let g = drag_from(&gun, cell(false), lying, lying.max - 5.0, &d, false);
        assert_eq!(g.grab, (w - 1, h - 1));
        let stood = Rect::new(0.0, 0.0, h as f32 * C, w as f32 * C);
        let g = drag_from(&gun, cell(true), stood, Vec2::new(5.0, stood.max.y - 5.0), &d, true);
        assert_eq!((g.grab, g.rotated, g.split), ((w - 1, 0), true, false), "one gun does not split");
    }

    /// No ammo counts on the screen: a magazine and loose rounds read as estimate words.
    #[test]
    fn magazines_and_rounds_read_as_estimates() {
        let d = GameData::embedded();
        let m = MagState { part: "mag_30".into(), ammo: vetf_sim::data::AmmoChoice::STANDARD, rounds: 15 };
        let rounds = Item {
            uid: 1,
            kind: ItemKind::Rounds {
                class: vetf_sim::data::WeaponClass::AssaultRifle,
                ammo: vetf_sim::data::AmmoChoice::STANDARD,
            },
            count: 7,
        };
        let c = look::corner(&d, &rounds);
        assert!(!c.chars().any(|c| c.is_ascii_digit()), "no count: {c}");
        let mag = Item::new(2, ItemKind::Mag(m));
        assert_eq!(look::corner(&d, &mag), "Half");
        let gauze = Item { uid: 3, kind: ItemKind::Heal("gauze".into()), count: 3 };
        assert_eq!(look::corner(&d, &gauze), "3", "other stacks show their count");
    }
}
