//! The inventory screen in a looting match (design/systems/INVENTORY.md sections 2, 4, 7 and 9; DIRECTION_LOG 40).
//!
//! - **Opening:** the Inventory key (I by default) toggles it; F on a container opens it with the container in the right
//!   column. I or Esc closes it (and closes the container). It does not pause the match: the player can still walk (at
//!   the WALK pace) but not aim or fire (`client::gather_input`).
//! - **Left:** the gear ports (PRIMARY, PRIMARY 2, SIDEARM with each gun's magazine estimate; RIG; BACKPACK) and the
//!   halo's four body parts with their core sockets, the tiers and the weight class others read.
//! - **Middle:** the rig: the magazine pouches (the reload wheel's slots 1-6: each magazine shows its ammo chip and its
//!   estimate words, never a count), the MED ring's sockets and the THROW ring's, then the rig's pouch grid, the bay,
//!   the link pocket and the backpack.
//! - **Right:** the open container (or wreck): its name and tier, the search (unsearched items are hidden; the empty
//!   cells show the scan pattern until it is done), TAKE ALL and CLOSE.
//! - **Controls:** LMB drag moves (R turns the item being dragged); the target lights teal where it goes, amber where
//!   it merges, swaps or fits onto a gun (a part or magazine onto a gun swaps the part, rounds onto a magazine load
//!   it), red where it cannot go; ALT+drag splits half a stack; SHIFT+click quick-moves; RMB unloads a magazine or
//!   drops anything else; dragging out of the panels drops it. A core dragged off a body part comes out one at a time
//!   (SHIFT: all). The host runs every move ([`vetf_net::InvRequest`]); a refusal flashes its reason.
//! - **No magazines** (the battle royale, `RaidInv::loose_rounds`; DESIGN_DELTAS 98): no pouches in the middle column, a
//!   gun port shows its gun's own magazine (its estimate), and rounds lie loose in the grids for the reloads.
//!
//! The screen only draws [`PlayerInventory`] (replicated to its owner only) and sends requests: the verdicts the
//! highlight shows are the same rules run on a copy (`RaidInv::apply`).

use super::draw::{category_color, item_name};
use crate::client::{BindDevices, LocalControl};
use crate::config::Data;
use crate::loadout::inv_images::{InvImages, Pic};
use crate::screens::{Screen, ScreenRoot, Screens};
use crate::settings::{Action, Settings};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::inventory::raid::{Open, mag_capacity, mag_class};
use vetf_sim::inventory::world::Search;
use vetf_sim::inventory::{Grid, GridRef, InvOp, Item, ItemKind, Place, Port, RaidInv, Uid, UidGen, turned};
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::weapon::MagEstimate;

pub struct InventoryScreenPlugin;

impl Plugin for InventoryScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InvUi>()
            .add_systems(Update, (toggle, build, drag, overlay).chain().run_if(in_state(crate::AppState::InGame)));
    }
}

// ---------------------------------------------------------------------------------------------- geometry (1080p px)

/// A grid cell's side.
const C: f32 = 44.0;
const LEFT_X: f32 = 48.0;
const LEFT_W: f32 = 480.0;
const MID_X: f32 = 560.0;
const MID_W: f32 = 640.0;
const RIGHT_X: f32 = 1232.0;
const RIGHT_W: f32 = 640.0;
const TOP: f32 = 84.0;
const BOTTOM: f32 = 1000.0;
const PORT_H: f32 = 96.0;
const POUCH_W: f32 = 98.0;
const POUCH_H: f32 = 64.0;
const SOCKET_W: f32 = 76.0;
const SOCKET_H: f32 = 56.0;
const PIP: f32 = 22.0;

/// The colours of a drag's target.
const FITS: Color = TEAL;
const SWAP: Color = WARN;
const NO: Color = BAD;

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
    /// A body part of the halo (its cores: a drag source and a target).
    Halo(Zone),
    TakeAll,
    CloseBox,
    /// Inside a panel, over nothing (a drop there is no move).
    Panel,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Region {
    rect: Rect,
    spot: Spot,
}

/// A drag under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    /// The item (none for cores off a body part).
    pub uid: Option<Uid>,
    /// A body part's cores.
    pub cores: Option<Zone>,
    /// Its footprint (cells, upright).
    pub size: (u8, u8),
    pub rotated: bool,
    /// The cell of the item the cursor took it by.
    pub grab: (u8, u8),
    /// ALT: half the stack.
    pub split: bool,
    /// SHIFT at the press (cores: all of the part's).
    pub all: bool,
}

#[derive(Resource, Default)]
struct InvUi {
    /// What the screen was built from: the inventory's rev and the container as it was seen.
    built: Option<(u32, Option<(u32, Grid, Vec<Uid>, Option<Uid>)>)>,
    regions: Vec<Region>,
    drag: Option<Drag>,
    /// The press, before it turns into a drag (where, what).
    press: Option<(Vec2, Spot)>,
    seq: u32,
    flash: Option<(String, f32)>,
    seen_refusal: u32,
    /// The container the screen opened for (F), and the one it closed.
    opened: Option<u32>,
    closed: Option<u32>,
}

#[derive(Component)]
struct Ghost;

#[derive(Component)]
struct Highlight;

#[derive(Component)]
struct FlashText;

#[derive(Component)]
struct SearchBar;

/// The body that holds everything (rebuilt when the inventory changes).
#[derive(Component)]
struct Body;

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
pub fn op_for(drag: &Drag, spot: Spot, over: Option<&Item>, dragged: Option<&Item>, inv: &RaidInv) -> Option<InvOp> {
    if let Some(z) = drag.cores {
        let count = if drag.all { inv.cores[z] } else { 1 };
        let to = match spot {
            Spot::Halo(t) if t != z => Place::Halo(t),
            Spot::Cell { grid, x, y } => Place::Cell { grid, x, y, rotated: false },
            Spot::Item { at: at @ Place::Cell { .. }, .. } => at,
            _ => return None,
        };
        return Some(InvOp::Unsocket { zone: z, count, to });
    }
    let uid = drag.uid?;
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
        Spot::Halo(z) => move_to(Place::Halo(z)),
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

fn rules_for<'a>(data: &'a GameData, frame: &str, mode: MatchMode) -> vetf_sim::inventory::raid::Rules<'a> {
    let slots = data.rules.weapon_slots.get(mode);
    vetf_sim::inventory::raid::Rules {
        data,
        frame: data.frame(frame),
        primary2: slots.primary2,
        sidearm: slots.sidearm,
        loose: false,
    }
}

// ---------------------------------------------------------------------------------------------- words

/// A magazine's words: its ammo and its estimate ("STD · ABOUT HALF"). Never a count.
fn mag_words(data: &GameData, m: &vetf_sim::inventory::MagState) -> (String, Color, &'static str) {
    let cap = mag_capacity(data, &m.part);
    let est = MagEstimate::from_rounds(m.rounds, cap).label();
    let ammo = mag_class(data, &m.part).and_then(|c| data.ammo.resolve(c, m.ammo));
    match ammo {
        Some(a) => (a.label.to_uppercase(), ammo_color(a.choice.kind), est),
        None => ("—".into(), TEXT_MID, est),
    }
}

/// A stack's corner: a count for most stacks, an estimate for rounds (no exact ammo counts), the estimate for a
/// magazine.
fn corner(data: &GameData, item: &Item) -> String {
    match &item.kind {
        ItemKind::Rounds { .. } => {
            MagEstimate::from_rounds(item.count, item.stack_max(&data.inventory).max(1)).label().to_string()
        }
        ItemKind::Mag(m) => mag_words(data, m).2.to_string(),
        ItemKind::Gun { mag: Some(m), .. } => mag_words(data, m).2.to_string(),
        _ if item.count > 1 => format!("×{}", item.count),
        _ => String::new(),
    }
}

fn picture<'a>(images: &'a InvImages, item: &Item) -> Option<&'a Pic> {
    match &item.kind {
        ItemKind::Gun { weapon, .. } => images.gun(weapon),
        ItemKind::Part(id) => images.part(id),
        ItemKind::Mag(m) => images.part(&m.part),
        ItemKind::Heal(id) => images.item(id),
        ItemKind::Throw(k) => images.throw(*k),
        ItemKind::Rig(_) => images.gear("rig"),
        ItemKind::Bag { .. } => images.gear("backpack"),
        ItemKind::Material(id) => images.material(id),
        _ => None,
    }
}

fn zone_label(z: Zone) -> &'static str {
    match z {
        Zone::Head => "HEAD",
        Zone::Torso => "TORSO",
        Zone::Arms => "ARMS",
        Zone::Legs => "LEGS",
    }
}

// ---------------------------------------------------------------------------------------------- open and close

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
) {
    let mine = my_inventory(&me, &invs);
    let alive = me.iter().next().is_some_and(|(_, _, v)| !v.health.dead);
    let open_now = screens.contains(Screen::Inventory);
    if mine.is_none() || !alive {
        if open_now {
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
        } else if screens.is_empty() {
            screens.push(Screen::Inventory);
        }
    }
    // Closed (the key, Esc): the container closes too.
    if !screens.contains(Screen::Inventory) {
        ui.drag = None;
        ui.press = None;
        if let Some(id) = container
            && ui.closed != Some(id)
        {
            ui.closed = Some(id);
            send(&mut senders, &mut ui, InvOp::Close);
        }
    }
}

// ---------------------------------------------------------------------------------------------- building

/// Absolute node at (x, y), w × h.
fn at(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn boxed(x: f32, y: f32, w: f32, h: f32, fill: Color, line: Color) -> impl Bundle {
    let mut n = at(x, y, w, h);
    n.border = UiRect::all(px(1));
    n.border_radius = BorderRadius::all(px(2));
    (n, BackgroundColor(fill), BorderColor::all(line), Pickable::IGNORE)
}

/// An ink-and-cel box at (x, y): `fill` with an ink line, rounded corners and a hard ink drop (`drop` px). The screen
/// is an in-raid one, so its panels are ink slabs (the HUD's surface) and its buttons paper or crane.
fn slab(x: f32, y: f32, w: f32, h: f32, fill: Color, drop: f32) -> impl Bundle {
    let g = &theme().geometry;
    let mut n = at(x, y, w, h);
    n.border = UiRect::all(px(g.line));
    n.border_radius = BorderRadius::all(px(g.radius));
    (
        n,
        BackgroundColor(fill),
        BorderColor::all(INK_COLOR),
        bevy::ui::BoxShadow(vec![bevy::ui::ShadowStyle {
            color: INK_COLOR,
            x_offset: px(drop),
            y_offset: px(drop),
            spread_radius: px(0),
            blur_radius: px(0),
        }]),
        Pickable::IGNORE,
    )
}

fn label(fonts: &UiFonts, x: f32, y: f32, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    let mut n = abs(Some(x), None, Some(y), None);
    n.overflow = Overflow::clip();
    (fonts.text(s, Face::Display, 600, size, color, 0.04), n, Pickable::IGNORE)
}

/// An item icon (`cells` × 64 px upright) fitted into a `w` × `h` box and centred, turned a quarter when `rotated`
/// (a grown gun keeps its icon, centred in the bigger box).
fn icon_node(handle: Handle<Image>, cells: (u8, u8), w: f32, h: f32, rotated: bool) -> impl Bundle {
    let natural = Vec2::new(cells.0.max(1) as f32 * C, cells.1.max(1) as f32 * C);
    // The box in the icon's own (upright) frame.
    let frame = if rotated { Vec2::new(h, w) } else { Vec2::new(w, h) } - Vec2::splat(4.0);
    let k = (frame.x / natural.x).min(frame.y / natural.y).max(0.0);
    let size = natural * k;
    (
        ImageNode::new(handle),
        Node {
            position_type: PositionType::Absolute,
            left: px((w - size.x) / 2.0),
            top: px((h - size.y) / 2.0),
            width: px(size.x),
            height: px(size.y),
            ..default()
        },
        UiTransform { rotation: Rot2::degrees(if rotated { 90.0 } else { 0.0 }), ..default() },
        Pickable::IGNORE,
    )
}

/// Builds the screen into its body and lists the regions it hit-tests.
struct Builder<'a> {
    fonts: &'a UiFonts,
    images: Option<&'a InvImages>,
    server: Option<&'a AssetServer>,
    data: &'a GameData,
    regions: Vec<Region>,
}

impl Builder<'_> {
    fn region(&mut self, x: f32, y: f32, w: f32, h: f32, spot: Spot) {
        self.regions.push(Region { rect: Rect::new(x, y, x + w, y + h), spot });
    }

    /// An item's tile filling (x, y, w, h): its icon (`item_visuals.ron`; turned a quarter when the item lies turned),
    /// else the older picture, its name and its corner.
    #[allow(clippy::too_many_arguments)]
    fn tile(&mut self, p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, item: &Item, at_place: Place) {
        let tint = category_color(item.category());
        let rotated = matches!(at_place, Place::Cell { rotated: true, .. });
        let icon = self.server.and_then(|server| {
            let look = ItemVisuals::embedded().look_kind(&item.kind)?;
            Some((server.load::<Image>(look.icon.to_string()), look.cells))
        });
        p.spawn(boxed(x + 1.0, y + 1.0, w - 2.0, h - 2.0, translucent(tint, 0.14), translucent(tint, 0.65)))
            .with_children(|t| {
                match icon {
                    Some((handle, cells)) => {
                        t.spawn(icon_node(handle, cells, w - 2.0, h - 2.0, rotated));
                    }
                    None => {
                        if let Some(pic) = self.images.and_then(|i| picture(i, item)) {
                            t.spawn(pic.placed(4.0, 12.0, w - 10.0, h - 26.0));
                        }
                    }
                }
                let name = item_name(item, self.data);
                let size = if w < 60.0 { 9.0 } else { 11.0 };
                t.spawn(label(self.fonts, 4.0, 2.0, name, size, TEXT_HI));
                if let ItemKind::Mag(m) = &item.kind {
                    let (ammo, col, _) = mag_words(self.data, m);
                    t.spawn(label(self.fonts, 4.0, h - 30.0, ammo, 10.0, col));
                }
                let c = corner(self.data, item);
                if !c.is_empty() {
                    let mut n = abs(None, Some(4.0), None, Some(2.0));
                    n.overflow = Overflow::clip();
                    t.spawn((self.fonts.text(c, Face::Display, 700, 10.0, TEXT, 0.04), n, Pickable::IGNORE));
                }
            });
        self.region(x, y, w, h, Spot::Item { uid: item.uid, at: at_place });
    }

    /// A grid at (x, y): its cells (targets), then its items (`seen`: only those are drawn; `dim`: the scan pattern).
    #[allow(clippy::too_many_arguments)]
    fn grid(
        &mut self,
        p: &mut ChildSpawnerCommands,
        x: f32,
        y: f32,
        g: &Grid,
        r: GridRef,
        seen: Option<&[Uid]>,
        link: bool,
    ) {
        let searching = seen.is_some_and(|s| g.items.iter().any(|i| !s.contains(&i.item.uid)));
        let (fill, line) = if link {
            (translucent(TEAL, 0.07), translucent(TEAL, 0.35))
        } else if searching {
            (W03, W06)
        } else {
            (W05, STROKE)
        };
        for cy in 0..g.h {
            for cx in 0..g.w {
                let (px_, py_) = (x + cx as f32 * C, y + cy as f32 * C);
                p.spawn(boxed(px_, py_, C - 2.0, C - 2.0, fill, line));
                if searching {
                    // The scan pattern: a thin line across each unsearched cell.
                    p.spawn(boxed(px_ + 6.0, py_ + C / 2.0 - 1.0, C - 14.0, 1.0, W08, W08));
                }
                self.region(px_, py_, C, C, Spot::Cell { grid: r, x: cx, y: cy });
            }
        }
        let inv = &self.data.inventory;
        for placed in &g.items {
            if seen.is_some_and(|s| !s.contains(&placed.item.uid)) {
                continue;
            }
            let (w, h) = turned(placed.item.size(inv, self.data), placed.rotated);
            let place = Place::Cell { grid: r, x: placed.x, y: placed.y, rotated: placed.rotated };
            self.tile(
                p,
                x + placed.x as f32 * C,
                y + placed.y as f32 * C,
                w as f32 * C - 2.0,
                h as f32 * C - 2.0,
                &placed.item,
                place,
            );
        }
    }

    /// A slot (a port, a pouch, a socket): its frame, its label, its item.
    #[allow(clippy::too_many_arguments)]
    fn slot(
        &mut self,
        p: &mut ChildSpawnerCommands,
        (x, y, w, h): (f32, f32, f32, f32),
        caption: &str,
        item: Option<&Item>,
        place: Place,
        spot: Spot,
        off: bool,
    ) {
        let line = if off { W04 } else { STROKE_MID };
        p.spawn(boxed(x, y, w, h, if off { W03 } else { W05 }, line));
        self.region(x, y, w, h, spot);
        match item {
            Some(i) => self.tile(p, x, y, w, h, i, place),
            None => {
                p.spawn(label(
                    self.fonts,
                    x + 6.0,
                    y + h / 2.0 - 8.0,
                    caption,
                    11.0,
                    if off { TEXT_LOW } else { TEXT_MID },
                ));
            }
        }
    }
}

fn build_body(
    p: &mut ChildSpawnerCommands,
    b: &mut Builder,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    rules: &vetf_sim::inventory::raid::Rules,
) {
    let data = b.data;
    let fonts = b.fonts;
    // ---- the panels (a drop over a panel's empty space is no move; outside every panel it drops)
    for (x, w) in [(LEFT_X, LEFT_W), (MID_X, MID_W), (RIGHT_X, RIGHT_W)] {
        p.spawn(slab(x - 12.0, TOP - 8.0, w + 24.0, BOTTOM - TOP + 8.0, INK_2, theme().geometry.drop));
    }
    p.spawn(label(fonts, LEFT_X, 22.0, "INVENTORY", 30.0, TEXT_HI));
    p.spawn(label(fonts, LEFT_X + 200.0, 34.0, "IN RAID", 14.0, TEAL));

    // ---- left: the gear ports
    p.spawn(label(fonts, LEFT_X, TOP, "GEAR", 13.0, TEXT_MID));
    let mut y = TOP + 22.0;
    for port in Port::GUNS {
        let carried = rules.carries(port);
        let item = inv.port(port);
        let caption = if carried { port.label().to_string() } else { format!("{} · NOT IN THIS MODE", port.label()) };
        b.slot(p, (LEFT_X, y, LEFT_W, PORT_H), &caption, item, Place::Port(port), Spot::Port(port), !carried);
        if let Some(Item { kind: ItemKind::Gun { parts, .. }, .. }) = item {
            p.spawn(label(fonts, LEFT_X + LEFT_W - 150.0, y + 4.0, port.label(), 10.0, TEXT_LOW));
            p.spawn(label(fonts, LEFT_X + LEFT_W - 150.0, y + 20.0, format!("{} PARTS", parts.len()), 10.0, TEXT_MID));
            // The magazine in it: its pouch and its estimate (the gun port shows the estimate, never a count).
            let g = Port::GUNS.iter().position(|q| *q == port).unwrap_or(0);
            let own = match item.map(|i| &i.kind) {
                Some(ItemKind::Gun { mag, .. }) => mag.as_ref(),
                _ => None,
            };
            let words = match inv.loaded[g].and_then(|k| inv.pouches.get(k as usize).cloned().flatten().map(|i| (k, i)))
            {
                // Loose rounds: the gun's own magazine (an estimate, never a count).
                _ if inv.loose_rounds => match own {
                    Some(m) => {
                        let (ammo, _, est) = mag_words(data, m);
                        format!("MAG · {ammo} · {est}")
                    }
                    None => "EMPTY".into(),
                },
                Some((k, Item { kind: ItemKind::Mag(m), .. })) => {
                    let (ammo, _, est) = mag_words(data, &m);
                    format!("MAG {} · {ammo} · {est}", k + 1)
                }
                _ => "NO MAGAZINE".into(),
            };
            p.spawn(label(fonts, LEFT_X + LEFT_W - 150.0, y + 36.0, words, 10.0, TEXT));
        }
        y += PORT_H + 8.0;
    }
    let half = (LEFT_W - 8.0) / 2.0;
    for (i, port) in [Port::Rig, Port::Bag].into_iter().enumerate() {
        let x = LEFT_X + i as f32 * (half + 8.0);
        b.slot(p, (x, y, half, 84.0), port.label(), inv.port(port), Place::Port(port), Spot::Port(port), false);
    }
    y += 84.0 + 18.0;
    // ---- left: the halo's body parts (cores in sockets)
    let armor = data.armor.resolve(&inv.cores);
    p.spawn(label(fonts, LEFT_X, y, "HALO · CORES", 13.0, TEXT_MID));
    p.spawn(label(
        fonts,
        LEFT_X + 200.0,
        y,
        format!("WEIGHT · {} · {:.0} SHIELD", armor.weight_class.label(), armor.capacity),
        13.0,
        TEXT_HI,
    ));
    y += 22.0;
    for z in Zone::ALL {
        let sockets = data.armor.sockets[z];
        let cores = inv.cores[z];
        let tier = data.armor.tier_of(z, cores);
        p.spawn(boxed(LEFT_X, y, LEFT_W, 44.0, W05, STROKE_MID));
        p.spawn(label(fonts, LEFT_X + 10.0, y + 13.0, zone_label(z), 13.0, TEXT_HI));
        let glyphs = ItemVisuals::embedded().core_sockets.as_ref().zip(b.server);
        for s in 0..sockets {
            let lit = s < cores;
            let (sx, sy) = (LEFT_X + 90.0 + s as f32 * (PIP + 6.0), y + 11.0);
            match glyphs {
                // The core socket glyphs (empty / full), a full one in its part's tier colour.
                Some((g, server)) => {
                    let path = if lit { g.full.clone() } else { g.empty.clone() };
                    let color = if lit { TIERS[tier.clamp(1, 4) as usize] } else { Color::WHITE };
                    p.spawn((
                        ImageNode::new(server.load::<Image>(path)).with_color(color),
                        at(sx, sy, PIP, PIP),
                        Pickable::IGNORE,
                    ));
                }
                None => {
                    let c = if lit { TIERS[tier.min(4) as usize] } else { W06 };
                    p.spawn(boxed(sx, sy, PIP, PIP, c, if lit { TEXT_HI } else { STROKE_MID }));
                }
            }
        }
        let t = if tier == 0 { "—".to_string() } else { format!("T{tier}") };
        p.spawn(label(
            fonts,
            LEFT_X + LEFT_W - 56.0,
            y + 11.0,
            t,
            16.0,
            if tier == 0 { TEXT_LOW } else { TIERS[tier.min(4) as usize] },
        ));
        b.region(LEFT_X, y, LEFT_W, 44.0, Spot::Halo(z));
        y += 50.0;
    }

    // ---- middle: the rig
    let rig_name = match inv.port(Port::Rig).map(|i| &i.kind) {
        Some(ItemKind::Rig(id)) => data.inventory.rig(id).map_or(id.clone(), |r| r.name.clone()),
        _ => "HIP KIT".into(),
    };
    p.spawn(label(fonts, MID_X, TOP, format!("RIG · {rig_name}"), 13.0, TEXT_MID));
    // Loose rounds (the battle royale): no magazines, so no pouches; reloads take the rounds from the grids.
    let pouches: &[Option<Item>] = if inv.loose_rounds { &[] } else { &inv.pouches };
    let heading = if inv.loose_rounds {
        "NO MAGAZINES · RELOADS TAKE LOOSE ROUNDS FROM YOUR GRIDS"
    } else {
        "MAG POUCHES · RELOAD WHEEL"
    };
    p.spawn(label(fonts, MID_X, TOP + 20.0, heading, 10.0, TEXT_LOW));
    let mut y = TOP + 36.0;
    if inv.loose_rounds {
        y -= POUCH_H;
    }
    for (k, s) in pouches.iter().enumerate() {
        let x = MID_X + k as f32 * (POUCH_W + 8.0);
        b.slot(
            p,
            (x, y, POUCH_W, POUCH_H),
            &format!("{}", k + 1),
            s.as_ref(),
            Place::Pouch(k as u8),
            Spot::Pouch(k as u8),
            false,
        );
        p.spawn(label(fonts, x + POUCH_W - 14.0, y + POUCH_H - 16.0, format!("{}", k + 1), 11.0, TEXT_LOW));
        if let Some(gun) = inv.loaded_in(k as u8) {
            p.spawn(boxed(x, y + POUCH_H + 2.0, POUCH_W, 14.0, translucent(TEXT_HI, 0.12), TEXT_HI));
            p.spawn(label(fonts, x + 4.0, y + POUCH_H + 2.0, format!("IN {}", gun.label()), 9.0, TEXT_HI));
        }
    }
    y += POUCH_H + 28.0;
    p.spawn(label(fonts, MID_X, y, "MED RING", 10.0, TEXT_LOW));
    for (k, s) in inv.med.iter().enumerate() {
        let x = MID_X + k as f32 * (SOCKET_W + 6.0);
        b.slot(p, (x, y + 16.0, SOCKET_W, SOCKET_H), "MED", s.as_ref(), Place::Med(k as u8), Spot::Med(k as u8), false);
    }
    y += SOCKET_H + 24.0;
    p.spawn(label(fonts, MID_X, y, "THROW RING", 10.0, TEXT_LOW));
    for (k, s) in inv.throws.iter().enumerate() {
        let x = MID_X + k as f32 * (SOCKET_W + 6.0);
        b.slot(
            p,
            (x, y + 16.0, SOCKET_W, SOCKET_H),
            "THROW",
            s.as_ref(),
            Place::Throw(k as u8),
            Spot::Throw(k as u8),
            false,
        );
    }
    y += SOCKET_H + 30.0;
    // the rig's pouch grid, the bay and the link pocket side by side
    let mut x = MID_X;
    let mut band = 0.0f32;
    let link_title = format!("LINK POCKET · {} × {}", inv.link.w, inv.link.h);
    let small = [
        ("RIG POUCH".to_string(), &inv.rig_grid, GridRef::Rig, false),
        ("BAY".to_string(), &inv.bay, GridRef::Bay, false),
        (link_title, &inv.link, GridRef::Link, true),
    ];
    for (title, g, r, link) in small {
        if g.w == 0 || g.h == 0 {
            continue;
        }
        p.spawn(label(fonts, x, y, title, 10.0, if link { TEAL } else { TEXT_LOW }));
        b.grid(p, x, y + 16.0, g, r, None, link);
        x += g.w as f32 * C + 24.0;
        band = band.max(g.h as f32 * C + 16.0);
    }
    y += band + 16.0;
    match inv.bag_grid() {
        Some(g) => {
            let name = inv.port(Port::Bag).map(|i| item_name(i, data)).unwrap_or_default();
            p.spawn(label(fonts, MID_X, y, format!("BACKPACK · {name}"), 10.0, TEXT_LOW));
            b.grid(p, MID_X, y + 16.0, g, GridRef::Bag, None, false);
        }
        None => {
            p.spawn(label(fonts, MID_X, y, "NO BACKPACK", 10.0, TEXT_LOW));
        }
    }

    // ---- right: the open container
    match open {
        Some(o) => {
            let tier = o.tier.map(|t| format!(" · {t:?}")).unwrap_or_default();
            p.spawn(label(fonts, RIGHT_X, TOP, format!("{}{tier}", o.name), 18.0, TEXT_HI));
            let unsearched = o.grid.items.iter().filter(|i| !o.seen.contains(&i.item.uid)).count();
            let status = if unsearched > 0 { "SEARCHING" } else { "SEARCHED" };
            p.spawn(label(fonts, RIGHT_X, TOP + 26.0, status, 11.0, if unsearched > 0 { TEAL } else { TEXT_MID }));
            p.spawn((boxed(RIGHT_X + 90.0, TOP + 31.0, 0.0, 4.0, TEAL, TEAL), SearchBar));
            let gy = TOP + 50.0;
            b.grid(p, RIGHT_X, gy, &o.grid, GridRef::Container, Some(&o.seen), false);
            let by = gy + o.grid.h as f32 * C + 14.0;
            // TAKE ALL is the screen's call to action: crane yellow with ink text; CLOSE is a paper button.
            p.spawn(slab(RIGHT_X, by, 150.0, 36.0, CRANE, theme().geometry.drop_small));
            p.spawn(label(fonts, RIGHT_X + 34.0, by + 8.0, "TAKE ALL", 15.0, INK_COLOR));
            b.region(RIGHT_X, by, 150.0, 36.0, Spot::TakeAll);
            p.spawn(slab(RIGHT_X + 162.0, by, 120.0, 36.0, PAPER, theme().geometry.drop_small));
            p.spawn(label(fonts, RIGHT_X + 196.0, by + 8.0, "CLOSE", 15.0, INK_COLOR));
            b.region(RIGHT_X + 162.0, by, 120.0, 36.0, Spot::CloseBox);
        }
        None => {
            p.spawn(label(fonts, RIGHT_X, TOP, "NOTHING OPEN", 18.0, TEXT_MID));
            p.spawn(label(fonts, RIGHT_X, TOP + 28.0, "F on a container or a wreck opens it here", 12.0, TEXT_LOW));
        }
    }

    // ---- the hints
    p.spawn(label(
        fonts,
        LEFT_X,
        BOTTOM + 22.0,
        "LMB DRAG move   R turn   SHIFT+CLICK quick move   ALT+DRAG split   RMB unload / drop   DRAG OUT drop   I / ESC close",
        12.0,
        TEXT_MID,
    ));
}

/// Builds the screen when it opens and again whenever the inventory or the open container changes.
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    screens: Res<Screens>,
    data: Res<Data>,
    fonts: Option<Res<UiFonts>>,
    images: Option<Res<InvImages>>,
    server: Option<Res<AssetServer>>,
    me: Mine,
    invs: Query<&PlayerInventory>,
    matches: Query<&MatchState>,
    roots: Query<Entity, With<ScreenRoot>>,
    root_of: Query<&ScreenRoot>,
    bodies: Query<Entity, With<Body>>,
    mut ui: ResMut<InvUi>,
) {
    let shown = roots.iter().any(|e| root_of.get(e).is_ok_and(|r| r.0 == Screen::Inventory));
    if screens.top() != Some(Screen::Inventory) {
        if !screens.contains(Screen::Inventory) {
            ui.built = None;
        }
        return;
    }
    let (Some(fonts), Some(inv)) = (fonts, my_inventory(&me, &invs)) else { return };
    let key = (inv.inv.rev, inv.open.as_ref().map(|o| (o.id, o.grid.clone(), o.seen.clone(), o.search.item)));
    if shown && ui.built.as_ref() == Some(&key) {
        return;
    }
    let data = &**data;
    let frame = me.iter().next().map(|(_, l, _)| l.0.frame.clone()).unwrap_or_default();
    let mode = matches.iter().next().map_or(MatchMode::Ffa, |m| m.mode);
    let rules = rules_for(data, &frame, mode);
    let root = match roots.iter().find(|e| root_of.get(*e).is_ok_and(|r| r.0 == Screen::Inventory)) {
        Some(r) => r,
        None => commands
            .spawn((
                ScreenRoot(Screen::Inventory),
                GlobalZIndex(40),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                // ink and cel: an ink scrim over the match
                BackgroundColor(INK_COLOR.with_alpha(0.6)),
                Pickable::IGNORE,
            ))
            .with_children(|r| {
                r.spawn((Node { width: px(REF_WIDTH), height: px(REF_HEIGHT), ..default() }, Body, Pickable::IGNORE));
            })
            .id(),
    };
    let _ = root;
    for e in &bodies {
        commands.entity(e).despawn_related::<Children>();
        let mut b =
            Builder { fonts: &fonts, images: images.as_deref(), server: server.as_deref(), data, regions: Vec::new() };
        commands.entity(e).with_children(|p| {
            build_body(p, &mut b, &inv.inv, inv.open.as_ref(), &rules);
            p.spawn((boxed(0.0, 0.0, 0.0, 0.0, Color::NONE, Color::NONE), Highlight, Visibility::Hidden));
            p.spawn((boxed(0.0, 0.0, 0.0, 0.0, W10, STROKE_HI), Ghost, Visibility::Hidden));
            p.spawn((label(&fonts, 760.0, 30.0, "", 18.0, BAD), FlashText));
        });
        ui.regions = b.regions;
    }
    if !bodies.is_empty() {
        ui.built = Some(key);
    }
}

// ---------------------------------------------------------------------------------------------- input

/// The cursor in the screen's 1920 × 1080 frame.
fn cursor(windows: &Query<&Window, With<PrimaryWindow>>, scale: f32) -> Option<Vec2> {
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

fn in_panel(pos: Vec2) -> bool {
    [(LEFT_X, LEFT_W), (MID_X, MID_W), (RIGHT_X, RIGHT_W)]
        .into_iter()
        .any(|(x, w)| pos.x >= x - 12.0 && pos.x <= x + w + 12.0 && pos.y >= TOP - 8.0 && pos.y <= BOTTOM)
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
        (Some(s), _) if !matches!(s, Spot::Panel) => s,
        (_, Some(i)) => i,
        _ => Spot::Panel,
    };
    (spot, over)
}

fn find_item<'a>(inv: &'a RaidInv, open: Option<&'a ContainerView>, uid: Uid) -> Option<&'a Item> {
    inv.item(uid).or_else(|| open.and_then(|o| o.grid.find(uid)).map(|p| &p.item))
}

/// Presses, drags and drops.
#[allow(clippy::too_many_arguments)]
fn drag(
    screens: Res<Screens>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<Data>,
    me: Mine,
    invs: Query<&PlayerInventory>,
    mut ui: ResMut<InvUi>,
    mut senders: Query<&mut MessageSender<InvRequest>, With<Client>>,
) {
    if screens.top() != Some(Screen::Inventory) {
        return;
    }
    let Some(mine) = my_inventory(&me, &invs) else { return };
    let Some(pos) = cursor(&windows, scale.0) else { return };
    let data = &**data;
    let (inv, open) = (&mine.inv, mine.open.as_ref());
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if keys.just_pressed(KeyCode::KeyR)
        && let Some(d) = ui.drag.as_mut()
    {
        d.rotated = !d.rotated;
    }
    // RMB: unload a magazine, drop anything else.
    if mouse.just_pressed(MouseButton::Right) && ui.drag.is_none() {
        if let Some(Spot::Item { uid, at }) = hit(&ui.regions, pos, true) {
            let from_box = matches!(at, Place::Cell { grid: GridRef::Container, .. });
            let op = match find_item(inv, open, uid).map(|i| &i.kind) {
                Some(ItemKind::Mag(m)) if m.rounds > 0 && !from_box => Some(InvOp::Unload { mag: uid }),
                _ if !from_box => Some(InvOp::Drop { uid }),
                _ => None,
            };
            if let Some(op) = op {
                send(&mut senders, &mut ui, op);
            }
        }
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        let spot = hit(&ui.regions, pos, true).or_else(|| hit(&ui.regions, pos, false));
        match spot {
            Some(Spot::TakeAll) => send(&mut senders, &mut ui, InvOp::TakeAll),
            Some(Spot::CloseBox) => send(&mut senders, &mut ui, InvOp::Close),
            Some(Spot::Item { uid, .. }) if shift => send(&mut senders, &mut ui, InvOp::Quick { uid }),
            Some(s @ (Spot::Item { .. } | Spot::Halo(_))) => ui.press = Some((pos, s)),
            _ => {}
        }
        return;
    }
    // A press that moves becomes a drag.
    if mouse.pressed(MouseButton::Left)
        && ui.drag.is_none()
        && let Some((start, spot)) = ui.press
        && start.distance(pos) > 6.0
    {
        ui.press = None;
        let regions = &ui.regions;
        let next = match spot {
            Spot::Item { uid, at } => find_item(inv, open, uid).map(|item| {
                let rotated = matches!(at, Place::Cell { rotated: true, .. });
                let size = item.size(&data.inventory, data);
                // The cell it was taken by.
                let grab = match regions.iter().find(|r| r.spot == spot) {
                    Some(r) => {
                        let d = (start - r.rect.min) / C;
                        (d.x.max(0.0) as u8, d.y.max(0.0) as u8)
                    }
                    None => (0, 0),
                };
                let grab = if rotated { (grab.1, grab.0) } else { grab };
                Drag { uid: Some(uid), cores: None, size, rotated, grab, split: alt, all: shift }
            }),
            Spot::Halo(z) if inv.cores[z] > 0 => Some(Drag {
                uid: None,
                cores: Some(z),
                size: (1, 1),
                rotated: false,
                grab: (0, 0),
                split: false,
                all: shift,
            }),
            _ => None,
        };
        ui.drag = next;
    }
    if mouse.just_released(MouseButton::Left) {
        ui.press = None;
        let Some(d) = ui.drag.take() else { return };
        let (spot, over) = target(&ui.regions, pos);
        let over_item = over.and_then(|u| find_item(inv, open, u));
        let dragged = d.uid.and_then(|u| find_item(inv, open, u));
        let op = if spot == Spot::Panel && !in_panel(pos) {
            // Out of the panels: on the ground (not straight out of a container).
            match d.uid {
                Some(uid) if inv.item(uid).is_some() => Some(InvOp::Drop { uid }),
                _ => None,
            }
        } else {
            op_for(&d, spot, over_item, dragged, inv)
        };
        if let Some(op) = op {
            send(&mut senders, &mut ui, op);
        }
    }
}

/// The drag's ghost and target highlight, the search sweep and the refusal flash, every frame.
#[allow(clippy::too_many_arguments)]
fn overlay(
    screens: Res<Screens>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    data: Res<Data>,
    me: Mine,
    invs: Query<&PlayerInventory>,
    matches: Query<&MatchState>,
    mut ui: ResMut<InvUi>,
    mut ghost: Query<
        (&mut Node, &mut Visibility, &mut BorderColor),
        (With<Ghost>, Without<Highlight>, Without<SearchBar>),
    >,
    mut light: Query<
        (&mut Node, &mut Visibility, &mut BackgroundColor, &mut BorderColor),
        (With<Highlight>, Without<Ghost>, Without<SearchBar>),
    >,
    mut bar: Query<&mut Node, (With<SearchBar>, Without<Ghost>, Without<Highlight>)>,
    mut flash: Query<&mut Text, With<FlashText>>,
) {
    if screens.top() != Some(Screen::Inventory) {
        return;
    }
    let Some(mine) = my_inventory(&me, &invs) else { return };
    let data = &**data;
    // A refusal flashes its reason.
    if let Some((seq, why)) = mine.refused
        && seq != ui.seen_refusal
    {
        ui.seen_refusal = seq;
        ui.flash = Some((why.label().to_string(), 1.6));
    }
    let dt = time.delta_secs();
    let text = match ui.flash.as_mut() {
        Some((s, t)) => {
            *t -= dt;
            if *t <= 0.0 { String::new() } else { s.clone() }
        }
        None => String::new(),
    };
    if ui.flash.as_ref().is_some_and(|(_, t)| *t <= 0.0) {
        ui.flash = None;
    }
    for mut t in &mut flash {
        if t.0 != text {
            t.0 = text.clone();
        }
    }
    // The search sweep.
    if let Some(o) = mine.open.as_ref() {
        let Search { item, t, total } = o.search;
        let frac = if item.is_some() && total > 0.0 { (t / total).clamp(0.0, 1.0) } else { 0.0 };
        for mut n in &mut bar {
            n.width = px(200.0 * frac);
        }
    }
    let pos = cursor(&windows, scale.0);
    let (Some(d), Some(pos)) = (ui.drag, pos) else {
        for (_, mut v, _) in &mut ghost {
            *v = Visibility::Hidden;
        }
        for (_, mut v, _, _) in &mut light {
            *v = Visibility::Hidden;
        }
        return;
    };
    let (w, h) = turned(d.size, d.rotated);
    let (gx, gy) = if d.rotated { (d.grab.1, d.grab.0) } else { d.grab };
    for (mut n, mut v, mut b) in &mut ghost {
        n.left = px(pos.x - gx as f32 * C - C / 2.0);
        n.top = px(pos.y - gy as f32 * C - C / 2.0);
        n.width = px(w as f32 * C - 2.0);
        n.height = px(h as f32 * C - 2.0);
        *b = BorderColor::all(STROKE_HI);
        *v = Visibility::Visible;
    }
    // The target and its verdict.
    let (inv, open) = (&mine.inv, mine.open.as_ref());
    let (spot, over) = target(&ui.regions, pos);
    let over_item = over.and_then(|u| find_item(inv, open, u));
    let dragged = d.uid.and_then(|u| find_item(inv, open, u));
    let frame = me.iter().next().map(|(_, l, _)| l.0.frame.clone()).unwrap_or_default();
    let mode = matches.iter().next().map_or(MatchMode::Ffa, |m| m.mode);
    let rules = rules_for(data, &frame, mode);
    let shown = op_for(&d, spot, over_item, dragged, inv).map(|op| {
        let v = verdict(&op, inv, open, &rules);
        let rect = match op {
            InvOp::Move { to: Place::Cell { x, y, .. }, .. } | InvOp::Split { to: Place::Cell { x, y, .. }, .. }
                if !matches!(spot, Spot::Item { .. }) || over_item.is_none() =>
            {
                // The footprint at the cell it would take.
                let r =
                    ui.regions.iter().find(|r| r.spot == Spot::Cell { grid: grid_of(spot), x, y }).map(|r| r.rect.min);
                r.map(|m| Rect::new(m.x, m.y, m.x + w as f32 * C, m.y + h as f32 * C))
            }
            _ => None,
        }
        .or_else(|| {
            let s = over.and_then(|u| ui.regions.iter().find(|r| matches!(r.spot, Spot::Item { uid, .. } if uid == u)));
            s.or_else(|| ui.regions.iter().find(|r| r.spot == spot)).map(|r| r.rect)
        });
        (v, rect)
    });
    for (mut n, mut vis, mut bg, mut border) in &mut light {
        match shown {
            Some((v, Some(r))) => {
                let c = match v {
                    Verdict::Fits => FITS,
                    Verdict::Swap => SWAP,
                    Verdict::No => NO,
                };
                n.left = px(r.min.x);
                n.top = px(r.min.y);
                n.width = px(r.width() - 2.0);
                n.height = px(r.height() - 2.0);
                n.border = UiRect::all(px(2));
                *bg = BackgroundColor(translucent(c, 0.18));
                *border = BorderColor::all(c);
                *vis = Visibility::Visible;
            }
            _ => *vis = Visibility::Hidden,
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
        Drag { uid: Some(uid), cores: None, size: (1, 1), rotated: false, grab: (0, 0), split: false, all: false }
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
        let op = op_for(&drag_of(g), Spot::Cell { grid: GridRef::Bay, x: 3, y: 1 }, None, inv.item(g), &inv).unwrap();
        assert_eq!(op, InvOp::Move { uid: g, to: Place::Cell { grid: GridRef::Bay, x: 3, y: 1, rotated: false } });
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Fits);
        // a THROW socket: red
        let op = op_for(&drag_of(g), Spot::Throw(0), None, inv.item(g), &inv).unwrap();
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::No);
        // onto another gauze stack: amber (a merge)
        let more = Item { uid: u.fresh(), kind: ItemKind::Heal("gauze".into()), count: 1 };
        let m = more.uid;
        inv.bay.place(more, 5, 1, false, &d.inventory, &d).unwrap_or_else(|_| panic!());
        let spot = Spot::Cell { grid: GridRef::Bay, x: 5, y: 1 };
        let op = op_for(&drag_of(g), spot, inv.item(m), inv.item(g), &inv).unwrap();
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
        let op = op_for(&drag_of(rid), Spot::Pouch(0), inv.item(mag_uid), inv.item(rid), &inv).unwrap();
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
        let op = op_for(&drag_of(rd), Spot::Port(Port::Primary), inv.item(gun_uid), inv.item(rd), &inv).unwrap();
        assert_eq!(op, InvOp::Fit { part: rd, gun: gun_uid });
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Swap);
    }

    /// Cores off a body part come out one at a time (SHIFT: all of them), onto a cell or another part.
    #[test]
    fn cores_drag_off_a_body_part() {
        let (d, mut inv, _) = setup();
        let r = rules(&d);
        inv.cores.head = 3;
        let mut drag = Drag {
            uid: None,
            cores: Some(Zone::Head),
            size: (1, 1),
            rotated: false,
            grab: (0, 0),
            split: false,
            all: false,
        };
        let op = op_for(&drag, Spot::Cell { grid: GridRef::Bay, x: 0, y: 0 }, None, None, &inv).unwrap();
        assert_eq!(
            op,
            InvOp::Unsocket {
                zone: Zone::Head,
                count: 1,
                to: Place::Cell { grid: GridRef::Bay, x: 0, y: 0, rotated: false }
            }
        );
        assert_eq!(verdict(&op, &inv, None, &r), Verdict::Fits);
        drag.all = true;
        let op = op_for(&drag, Spot::Halo(Zone::Legs), None, None, &inv).unwrap();
        assert_eq!(op, InvOp::Unsocket { zone: Zone::Head, count: 3, to: Place::Halo(Zone::Legs) });
        assert_eq!(op_for(&drag, Spot::Halo(Zone::Head), None, None, &inv), None, "onto itself: nothing");
    }

    /// No ammo counts on the screen: a magazine and loose rounds read as estimate words.
    #[test]
    fn magazines_and_rounds_read_as_estimates() {
        let d = GameData::embedded();
        let m = MagState { part: "mag_30".into(), ammo: vetf_sim::data::AmmoChoice::STANDARD, rounds: 15 };
        let (ammo, _, est) = mag_words(&d, &m);
        assert_eq!(est, "ABOUT HALF");
        assert!(!ammo.is_empty());
        let rounds = Item {
            uid: 1,
            kind: ItemKind::Rounds {
                class: vetf_sim::data::WeaponClass::AssaultRifle,
                ammo: vetf_sim::data::AmmoChoice::STANDARD,
            },
            count: 7,
        };
        let c = corner(&d, &rounds);
        assert!(!c.chars().any(|c| c.is_ascii_digit()), "no count: {c}");
        let mag = Item::new(2, ItemKind::Mag(m));
        assert_eq!(corner(&d, &mag), "ABOUT HALF");
        let gauze = Item { uid: 3, kind: ItemKind::Heal("gauze".into()), count: 3 };
        assert_eq!(corner(&d, &gauze), "×3", "other stacks show their count");
    }
}
