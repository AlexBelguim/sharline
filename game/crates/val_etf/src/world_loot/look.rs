//! How the inventory screen looks (the mock `art/mocks/ui_premium_inventory/`): the robot behind its gear on the left,
//! what it carries in the middle (each piece of gear beside the space it gives), and the open container on the right,
//! straight on the dimmed game. Item tiles are coloured by the item's tier and say what it is worth (the drawing
//! `art/mocks/loot_tiers/`). `screen.rs` runs it.
//!
//! Every place is laid out here and listed as a [`Region`], which is all the mouse knows of the picture.
//!
//! **An unsearched item is never given away**: until a container is searched through, every cell of it that shows no
//! item is hatched, whether something lies there or not.

use super::draw::{class_label, item_name};
use super::screen::{Region, Spot};
use crate::hud_pieces::style::{INK, MID, PAPER, SIGNAL, sentence};
use crate::loadout::inv_images::{InvImages, Pic};
use crate::menu::Slant;
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::ui::{ColorStop, LinearGradient};
use vetf_net::*;
use vetf_sim::GameData;
use vetf_sim::inventory::raid::{Rules, mag_capacity, mag_class};
use vetf_sim::inventory::world::ContainerLook;
use vetf_sim::inventory::{Category, Grid, GridRef, Item, ItemKind, MagState, Place, Port, RaidInv, Uid, turned};
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::loot::boxes::Rarity;
use vetf_sim::loot::items::Worth;
use vetf_sim::throwable::ThrowKind;
use vetf_sim::weapon::MagEstimate;

// ---------------------------------------------------------------------------------------------- geometry (1080p px)

/// A grid cell's side.
pub(super) const C: f32 = 56.0;
/// From one single pocket to the next.
const STEP: f32 = 60.0;
const LEFT: f32 = 48.0;
/// The middle column: what the robot carries, and where the space beside a piece of gear starts.
const MID_X: f32 = 704.0;
const MID_W: f32 = 520.0;
const SPACE_X: f32 = MID_X + 136.0;
/// The open container.
pub(super) const RIGHT: f32 = 1264.0;
const TOP: f32 = 92.0;
const GEAR: f32 = 120.0;
/// A container's grid starts here and has to end by here.
const BOX_TOP: f32 = 208.0;
const BOX_END: f32 = 950.0;

pub(crate) const LINE: Color = Color::srgba(0.957, 0.941, 0.902, 0.2);
const HAIR: Color = Color::srgba(0.957, 0.941, 0.902, 0.12);
/// What a grid and a slot stand on.
pub(crate) const WELL: Color = Color::srgba(0.031, 0.055, 0.110, 0.9);
const PANEL: Color = Color::srgb(0.059, 0.102, 0.200);
pub(crate) const PICKED: Color = Color::srgb(0.141, 0.208, 0.416);

/// The search bar and the shield's fuel are this wide when full.
pub(super) const BAR_W: f32 = 224.0;
const FUEL_W: f32 = 140.0;
const SPARE_W: f32 = 100.0;

#[derive(Component)]
pub(super) struct SearchBar;

/// The stash's part of the screen: its first row shown, the picked filter, and how many things did not fit.
#[derive(Debug, Clone, Copy)]
pub(super) struct StashPage {
    pub top: u8,
    pub filter: u8,
    pub over: usize,
}

/// The stash's window: where its grid starts and how many rows show.
const STASH_TOP: f32 = 180.0;
const STASH_ROWS: u8 = 14;

/// The last row the stash scrolls to.
pub(super) fn last_top(g: &Grid) -> u8 {
    g.h.saturating_sub(STASH_ROWS)
}

/// The stash's filters, by name, and how wide the name is.
const FILTERS: [(&str, f32, &[Category]); 7] = [
    ("All", 20.0, &Category::ALL),
    ("Guns", 40.0, &[Category::Guns]),
    ("Parts", 43.0, &[Category::Parts]),
    ("Ammo", 51.0, &[Category::Mags, Category::Rounds]),
    ("Heals", 44.0, &[Category::Meds]),
    ("Gear", 37.0, &[Category::Gear, Category::Throw, Category::Keys]),
    ("Ship", 35.0, &[Category::Materials]),
];

#[derive(Component)]
pub(super) struct FuelBar(pub u8);

/// The fuel bar's width for `share` of shield `shield` (0: the main one).
pub(super) fn fuel_width(shield: u8, share: f32) -> f32 {
    let whole = if shield == 0 { FUEL_W } else { SPARE_W };
    whole * share.clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------------------------- words

/// "AR-7 MAKO" as the screen writes it: "AR-7 Mako". Grades (I to IV) and codes keep their capitals.
pub(super) fn nice(s: &str) -> String {
    let code = |w: &str| {
        w.chars().all(|c| "IVX".contains(c))
            || matches!(w, "EMP" | "SMG" | "DMR" | "AP" | "RIP" | "UGL")
            || w.contains('-')
                && w.chars().next().is_some_and(char::is_alphabetic)
                && w.chars().any(|c| c.is_ascii_digit())
    };
    let words = s.split_whitespace().enumerate();
    let after_code = s.split_whitespace().next().is_some_and(|w| code(w) && w.contains('-'));
    words
        .map(|(i, w)| match w {
            w if code(w) => w.to_string(),
            w if i == 0 || after_code => sentence(w),
            w => w.to_lowercase(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A gun by the name players call it ("Mako").
pub(super) fn gun_name(data: &GameData, weapon: &str) -> String {
    let name = data.weapon(weapon).map_or(weapon, |w| w.name.as_str());
    sentence(name.split_whitespace().last().unwrap_or(name))
}

/// The guns a part goes on, by name.
fn guns_for(data: &GameData, part: &str) -> Vec<String> {
    let Some(a) = data.attachment(part) else { return Vec::new() };
    let fits = |id: &str| a.fits.iter().any(|f| f == id || f == "*");
    data.weapons.weapons.iter().filter(|w| !w.hidden && fits(&w.id)).map(|w| gun_name(data, &w.id)).collect()
}

/// "Mako", "Mako and Hornet", "Mako, Hornet and Heron".
fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// A magazine's or a stack of rounds' fill on a tile: a short word, never a count.
fn fill_word(rounds: u16, capacity: u16) -> &'static str {
    match MagEstimate::from_rounds(rounds, capacity) {
        MagEstimate::Empty => "Empty",
        MagEstimate::AlmostEmpty => "Low",
        MagEstimate::LessThanHalf => "Some",
        MagEstimate::AboutHalf => "Half",
        MagEstimate::MoreThanHalf | MagEstimate::NearlyFull => "Most",
        MagEstimate::Full => "Full",
    }
}

/// The same in a gun's slot and in the note, where there is room ("About half").
pub(super) fn fill_words(rounds: u16, capacity: u16) -> String {
    sentence(MagEstimate::from_rounds(rounds, capacity).label())
}

/// What a magazine is loaded with: its name and colour, when it is not the standard round.
fn special_ammo(data: &GameData, m: &MagState) -> Option<(String, Color)> {
    let a = data.ammo.resolve(mag_class(data, &m.part)?, m.ammo)?;
    (a.choice.kind != vetf_sim::data::AmmoKind::Standard).then(|| (a.label.to_uppercase(), ammo_color(a.choice.kind)))
}

/// The tile's corner: how many, or for rounds and magazines how full.
pub(super) fn corner(data: &GameData, item: &Item) -> String {
    match &item.kind {
        ItemKind::Rounds { .. } => fill_word(item.count, item.stack_max(&data.inventory).max(1)).into(),
        ItemKind::Mag(m) => fill_word(m.rounds, mag_capacity(data, &m.part)).into(),
        ItemKind::Gun { mag: Some(m), .. } => fill_word(m.rounds, mag_capacity(data, &m.part)).into(),
        _ if item.count > 1 => item.count.to_string(),
        _ => String::new(),
    }
}

/// About how wide `s` is in the tiles' condensed face at `size`.
pub(crate) fn width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| {
            if "iIl. ".contains(c) {
                0.24
            } else if c.is_uppercase() {
                0.50
            } else {
                0.44
            }
        })
        .sum::<f32>()
        * size
}

/// An item's name on a tile with `room` px for it: a magazine by its gun, a gun without its code, and what is still too
/// long without its first words.
pub(super) fn tile_name(data: &GameData, item: &Item, room: f32) -> String {
    let full = match &item.kind {
        ItemKind::Gun { weapon, .. } => gun_name(data, weapon),
        ItemKind::Mag(m) => guns_for(data, &m.part).into_iter().next().unwrap_or_else(|| nice(&item_name(item, data))),
        ItemKind::Rounds { class, .. } => nice(class_label(*class)),
        ItemKind::Tank(g) => format!("Shield {}", crate::loadout::text::grade_numeral(*g)),
        ItemKind::Part(id) => {
            let a = data.attachment(id);
            let short = a.map(|a| a.short.as_str()).filter(|s| !s.is_empty());
            match short {
                Some("SUPP") if width("Suppressor", TILE_TEXT) <= room => "Suppressor".into(),
                short => nice(&short.map_or_else(|| item_name(item, data), str::to_uppercase)),
            }
        }
        _ => nice(&item_name(item, data)),
    };
    let mut words: Vec<&str> = full.split_whitespace().collect();
    while words.len() > 1 && width(&words.join(" "), TILE_TEXT) > room {
        words.remove(0);
    }
    let s = words.join(" ");
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// A stack's or a piece of gear's name and what there is to say about it.
pub(super) fn about(data: &GameData, inv: &RaidInv, item: &Item) -> (String, Vec<String>) {
    let mut say = Vec::new();
    let name = nice(&item_name(item, data));
    match &item.kind {
        ItemKind::Gun { parts, .. } => say.push(format!("{} parts on it", parts.len())),
        ItemKind::Part(id) => {
            if let Some(a) = data.attachment(id).filter(|a| !a.blurb.is_empty()) {
                say.push(a.blurb.clone());
            }
            say.push(fits_words(data, inv, id));
        }
        ItemKind::Mag(m) => {
            let ammo = mag_class(data, &m.part).and_then(|c| data.ammo.resolve(c, m.ammo));
            let kind = ammo.map_or(String::new(), |a| format!(", {}", a.label));
            say.push(format!("{}{kind}", fill_words(m.rounds, mag_capacity(data, &m.part))));
            say.push(fits_words(data, inv, &m.part));
        }
        ItemKind::Rounds { .. } => {
            let max = item.stack_max(&data.inventory).max(1);
            say.push(match MagEstimate::from_rounds(item.count, max) {
                MagEstimate::Full => "A full stack".into(),
                e => format!("{} of a stack", sentence(e.label())),
            });
            if !inv.loose_rounds {
                say.push("Drop it on a magazine to load it".into());
            }
        }
        ItemKind::Heal(id) => {
            if let Some(h) = data.items.items.iter().find(|h| h.id == *id) {
                if h.vial > 0 {
                    say.push("Fills your shield with fuel".into());
                }
                let all = h.scope == vetf_sim::items::ItemScope::Body;
                if h.heal_hp > 0.0 {
                    say.push(format!("Repairs {:.0} on {}", h.heal_hp, if all { "every part" } else { "one part" }));
                }
                if h.stop_bleed {
                    say.push(format!("Stops leaks on {}", if all { "every part" } else { "one part" }));
                }
                // (loose rounds: the battle royale, which has its own times and no wear)
                let raid = !inv.loose_rounds;
                say.push(format!("Takes {} s", h.seconds(raid)));
                if h.heal_hp > 0.0 && raid {
                    say.push("Lowers the most a part can hold a little".into());
                }
            }
        }
        ItemKind::Throw(k) => say.push(
            match k {
                ThrowKind::Smoke => "A cloud nobody sees through",
                ThrowKind::Molotov => "Sets the ground on fire",
                ThrowKind::Grenade => "Explodes a moment after you throw it",
                ThrowKind::Knife => "Throw it, then pick it up again",
                ThrowKind::Emp => "Burns fuel out of shields",
                ThrowKind::Gas => "A cloud that hurts to stand in",
            }
            .into(),
        ),
        ItemKind::Tank(g) => {
            say.push(format!("Holds {:.0} fuel", data.shield.capacity(*g)));
            say.push(format!("{} weight", sentence(data.shield.weight(*g).label())));
            if *g <= data.shield.spare.max_grade && !inv.loose_rounds {
                say.push("Fits as a spare shield too".into());
            }
        }
        ItemKind::Rig(id) => {
            if let Some(r) = data.inventory.rig(id) {
                if !inv.loose_rounds {
                    say.push(format!("{} magazine pockets", r.mags));
                }
                say.push(format!("{} heal pockets", r.med));
                say.push(format!("{} throwable pockets", r.throw));
                say.push(r.pouch.map_or("No storage".into(), |(w, h)| format!("{w} × {h} storage")));
            }
        }
        ItemKind::Bag { grid, .. } => say.push(format!("{} × {} inside", grid.w, grid.h)),
        ItemKind::Key(_) => say.push("Opens a lock somewhere".into()),
        ItemKind::Material(_) => say.push("Your ship builds with it".into()),
    }
    (name, say)
}

/// "Fits your Mako", or the guns it is for when the player has none of them.
fn fits_words(data: &GameData, inv: &RaidInv, part: &str) -> String {
    let all = guns_for(data, part);
    let mut mine: Vec<String> = Port::GUNS
        .into_iter()
        .filter_map(|p| match &inv.port(p)?.kind {
            ItemKind::Gun { weapon, .. } => Some(gun_name(data, weapon)),
            _ => None,
        })
        .filter(|g| all.contains(g))
        .collect();
    mine.dedup();
    if !mine.is_empty() {
        return format!("Fits your {}", list(&mine));
    }
    match all.len() {
        0 => "Fits none of the guns here".into(),
        1..=4 => format!("Fits the {}", list(&all)),
        n => format!("Fits {n} guns, none of yours"),
    }
}

// ---------------------------------------------------------------------------------------------- pieces

/// The smallest text on the screen.
const TILE_TEXT: f32 = 14.0;
/// A tile's bottom line: how many, and what it is worth.
const VALUE_TEXT: f32 = 16.0;

pub(crate) fn at(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(w), height: px(h), ..default() }
}

pub(crate) fn fill(x: f32, y: f32, w: f32, h: f32, color: Color) -> impl Bundle {
    (at(x, y, w, h), BackgroundColor(color), Pickable::IGNORE)
}

fn frame(x: f32, y: f32, w: f32, h: f32, color: Color, line: Color) -> impl Bundle {
    (
        Node { border: UiRect::all(px(1)), overflow: Overflow::clip(), ..at(x, y, w, h) },
        BackgroundColor(color),
        BorderColor::all(line),
        Pickable::IGNORE,
    )
}

/// Text from (x, y).
pub(crate) fn words(fonts: &UiFonts, x: f32, y: f32, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        fonts.text(s, Face::Body, if size > 17.5 { 500 } else { 600 }, size, color, 0.0),
        TextLayout::no_wrap(),
        abs(Some(x), None, Some(y), None),
        Pickable::IGNORE,
    )
}

/// Condensed text from (x, y).
pub(crate) fn big(fonts: &UiFonts, x: f32, y: f32, s: impl Into<String>, size: f32) -> impl Bundle {
    (
        fonts.text(s, Face::Display, 700, size, PAPER, 0.0),
        TextLayout::no_wrap(),
        abs(Some(x), None, Some(y), None),
        Pickable::IGNORE,
    )
}

/// Condensed text that ends `right` px from its box's right side, from the top or the bottom.
fn ends(
    fonts: &UiFonts,
    right: f32,
    top: Option<f32>,
    bottom: Option<f32>,
    s: String,
    size: f32,
    c: Color,
) -> impl Bundle {
    (
        fonts.text(s, Face::Display, if size > 15.0 { 700 } else { 600 }, size, c, 0.0),
        TextShadow { offset: Vec2::new(0.0, 1.0), color: INK },
        TextLayout::no_wrap(),
        abs(None, Some(right), top, bottom),
        Pickable::IGNORE,
    )
}

/// A tier's colours: a tile's at the top, at the bottom, and its edge. What has no tier (a key) is a plain dark blue.
pub(super) fn tier_colors(tier: Option<Rarity>) -> [Color; 3] {
    let [top, bottom, edge] = match tier {
        None => [0x1b2644, 0x26345a, 0x8c97b4],
        Some(Rarity::Common) => [0x2d323d, 0x3d434f, 0x7d8594],
        Some(Rarity::Uncommon) => [0x1c4527, 0x2b6637, 0x62be4b],
        Some(Rarity::Rare) => [0x163c6c, 0x1f5596, 0x4da6ff],
        Some(Rarity::Epic) => [0x432270, 0x6433a3, 0xb572f5],
        Some(Rarity::Legendary) => [0x6e4a08, 0xa87410, 0xffc83c],
    };
    [top, bottom, edge].map(|c: u32| Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8))
}

/// The premium currency's.
const GOLD: Color = Color::srgb(1.0, 0.824, 0.290);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.878, 0.541);

/// 4955 as "4,955".
pub(super) fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What a tile has room for in `room` px: marks, and the premium currency (both, or only the premium one).
fn price_parts(w: Worth, room: f32) -> (Option<String>, Option<String>) {
    let marks = (w.marks > 0).then(|| thousands(w.marks));
    let premium = (w.premium > 0).then(|| thousands(w.premium));
    let long = |s: &Option<String>, more: f32| s.as_ref().map_or(0.0, |s| width(s, VALUE_TEXT) + more);
    if premium.is_some() && long(&marks, 6.0) + long(&premium, VALUE_TEXT * 0.75) > room {
        return (None, premium);
    }
    (marks, premium)
}

/// How wide [`price`] draws them.
fn price_width((marks, premium): &(Option<String>, Option<String>), size: f32) -> f32 {
    let gap = if marks.is_some() && premium.is_some() { 6.0 } else { 0.0 };
    marks.as_ref().map_or(0.0, |s| width(s, size))
        + premium.as_ref().map_or(0.0, |s| width(s, size) + size * 0.75)
        + gap
}

/// A price as a row: marks in white, then the premium currency in gold behind its diamond.
fn price(
    p: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    (marks, premium): (Option<String>, Option<String>),
    (face, size): (Face, f32),
    place: Node,
) {
    let say = |s: String, c: Color| {
        let weight = if face == Face::Display { 700 } else { 600 };
        let shadow = TextShadow { offset: Vec2::new(0.0, 1.0), color: INK };
        (fonts.text(s, face, weight, size, c, 0.0), shadow, TextLayout::no_wrap(), Pickable::IGNORE)
    };
    p.spawn((Node { align_items: AlignItems::Center, ..place }, Pickable::IGNORE)).with_children(|row| {
        let after = marks.is_some();
        if let Some(m) = marks {
            row.spawn(say(m, PAPER));
        }
        if let Some(n) = premium {
            let side = (size * 0.5).round();
            row.spawn((
                Node {
                    width: px(side),
                    height: px(side),
                    margin: UiRect { left: px(if after { 6.0 } else { 0.0 }), right: px(size * 0.25), ..default() },
                    ..default()
                },
                UiTransform { rotation: Rot2::degrees(45.0), ..default() },
                BackgroundColor(GOLD),
                Pickable::IGNORE,
            ));
            row.spawn(say(n, GOLD_TEXT));
        }
    });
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

/// An item's icon (its cells' shape, upright) as big as it gets in the box, turned a quarter when `rotated`.
fn icon(handle: Handle<Image>, cells: (u8, u8), (x, y, w, h): (f32, f32, f32, f32), rotated: bool) -> impl Bundle {
    let shape = Vec2::new(cells.0.max(1) as f32, cells.1.max(1) as f32);
    let room = if rotated { Vec2::new(h, w) } else { Vec2::new(w, h) };
    let size = shape * (room.x / shape.x).min(room.y / shape.y).max(0.0);
    (
        ImageNode::new(handle),
        at(x + (w - size.x) / 2.0, y + (h - size.y) / 2.0, size.x, size.y),
        UiTransform { rotation: Rot2::degrees(if rotated { 90.0 } else { 0.0 }), ..default() },
        Pickable::IGNORE,
    )
}

/// What the screen shows besides the inventory itself.
pub(super) struct Shown<'a> {
    pub inv: &'a RaidInv,
    pub open: Option<&'a ContainerView>,
    pub rules: &'a Rules<'a>,
    /// The robot's frame, for its picture.
    pub frame: &'a str,
    /// The keys of the heal ring and the throw ring.
    pub keys: [String; 2],
    /// The stash is open (between raids).
    pub stash: Option<StashPage>,
}

/// Builds the screen and lists the regions the mouse hits.
pub(super) struct Builder<'a> {
    pub fonts: &'a UiFonts,
    pub images: Option<&'a InvImages>,
    pub server: Option<&'a AssetServer>,
    pub slant: Option<Slant>,
    pub data: &'a GameData,
    /// Say what things are worth (extraction: nothing is sold in the other modes).
    pub worth: bool,
    pub regions: Vec<Region>,
}

impl Builder<'_> {
    fn region(&mut self, x: f32, y: f32, w: f32, h: f32, spot: Spot) {
        self.regions.push(Region { rect: Rect::new(x, y, x + w, y + h), spot });
    }

    fn cap(&self, p: &mut ChildSpawnerCommands, x: f32, y: f32, s: &str, more: &str) {
        p.spawn((Node { column_gap: px(8), ..abs(Some(x), None, Some(y), None) }, Pickable::IGNORE)).with_children(
            |c| {
                for (s, w, color) in [(s, 600, PAPER), (more, 500, MID)] {
                    if !s.is_empty() {
                        let text = self.fonts.text(s, Face::Body, w, 17.0, color, 0.0);
                        c.spawn((text, TextLayout::no_wrap(), Pickable::IGNORE));
                    }
                }
            },
        );
    }

    /// The item's own icon (or the older picture of its kind) in a box.
    pub fn art(&self, p: &mut ChildSpawnerCommands, item: &Item, r: (f32, f32, f32, f32), rotated: bool) {
        let look = ItemVisuals::embedded().look_kind(&item.kind);
        if let (Some(server), Some(look)) = (self.server, look) {
            p.spawn(icon(server.load::<Image>(look.icon.to_string()), look.cells, r, rotated));
        } else if let Some(pic) = self.images.and_then(|i| picture(i, item)) {
            p.spawn(pic.placed(r.0, r.1, r.2, r.3));
        }
    }

    /// An item's tile: its tier's colour, its picture, its name at the top right, how many (or how full) at the bottom
    /// left and what it is worth at the bottom right.
    pub fn tile(&self, p: &mut ChildSpawnerCommands, (x, y, w, h): (f32, f32, f32, f32), item: &Item, rotated: bool) {
        let [top, bottom, edge] = tier_colors(self.data.item_tier(item));
        let shade =
            LinearGradient::to_bottom(vec![ColorStop::new(top, percent(0)), ColorStop::new(bottom, percent(100))]);
        p.spawn((frame(x, y, w, h, bottom, edge), BackgroundGradient::from(shade))).with_children(|t| {
            self.art(t, item, (3.0, 14.0, w - 8.0, h - 31.0), rotated);
            let name = tile_name(self.data, item, w - 8.0);
            t.spawn(ends(self.fonts, 3.0, Some(-1.0), None, name, TILE_TEXT, PAPER));
            if let ItemKind::Mag(m) = &item.kind
                && let Some((ammo, color)) = special_ammo(self.data, m)
            {
                t.spawn(fill(0.0, 0.0, 4.0, h, color));
                if h > C * 1.5 {
                    let tag = self.fonts.text(ammo, Face::Display, 600, TILE_TEXT, color, 0.0);
                    let plate = Node { padding: UiRect::axes(px(3), px(0)), ..abs(None, Some(2.0), None, Some(36.0)) };
                    t.spawn((plate, BackgroundColor(WELL), Pickable::IGNORE)).with_child((tag, TextLayout::no_wrap()));
                }
            }
            let worth = if self.worth { self.data.item_worth(item) } else { Worth::default() };
            let parts = price_parts(worth, w - 8.0);
            let c = corner(self.data, item);
            if !c.is_empty() {
                // (over the price where the two do not fit side by side)
                let beside = width(&c, VALUE_TEXT) + price_width(&parts, VALUE_TEXT) <= w - 6.0;
                t.spawn((
                    self.fonts.text(c, Face::Display, 600, VALUE_TEXT, MID, 0.0),
                    TextShadow { offset: Vec2::new(0.0, 1.0), color: INK },
                    TextLayout::no_wrap(),
                    abs(Some(4.0), None, None, Some(if beside { -2.0 } else { 14.0 })),
                    Pickable::IGNORE,
                ));
            }
            price(t, self.fonts, parts, (Face::Display, VALUE_TEXT), abs(None, Some(3.0), None, Some(-2.0)));
        });
    }

    /// A grid with `c` px cells: its cells (targets), then its items. `seen`: only those are drawn, and until that is all
    /// of them the rest is hatched.
    fn grid(
        &mut self,
        p: &mut ChildSpawnerCommands,
        (x, y): (f32, f32),
        c: f32,
        g: &Grid,
        r: GridRef,
        seen: Option<&[Uid]>,
    ) {
        let (w, h) = (g.w as f32 * c, g.h as f32 * c);
        let searching = seen.is_some_and(|s| g.items.iter().any(|i| !s.contains(&i.item.uid)));
        let mut well = p.spawn(fill(x, y, w, h, WELL));
        if searching {
            well.insert(hatch(w, h));
        }
        for i in 0..=g.w {
            p.spawn(fill(x + i as f32 * c, y, 1.0, h, if i == 0 || i == g.w { LINE } else { HAIR }));
        }
        for i in 0..=g.h {
            p.spawn(fill(x, y + i as f32 * c, w, 1.0, if i == 0 || i == g.h { LINE } else { HAIR }));
        }
        for cy in 0..g.h {
            for cx in 0..g.w {
                self.region(x + cx as f32 * c, y + cy as f32 * c, c, c, Spot::Cell { grid: r, x: cx, y: cy });
            }
        }
        for i in g.items.iter().filter(|i| seen.is_none_or(|s| s.contains(&i.item.uid))) {
            let (iw, ih) = turned(i.item.size(&self.data.inventory, self.data), i.rotated);
            let b = (x + i.x as f32 * c, y + i.y as f32 * c, iw as f32 * c + 1.0, ih as f32 * c + 1.0);
            self.tile(p, b, &i.item, i.rotated);
            let at = Place::Cell { grid: r, x: i.x, y: i.y, rotated: i.rotated };
            self.region(b.0, b.1, b.2 - 1.0, b.3 - 1.0, Spot::Item { uid: i.item.uid, at });
        }
    }

    /// A row of single pockets from `x`, each `tall` cells high.
    fn pockets(
        &mut self,
        p: &mut ChildSpawnerCommands,
        (x, y): (f32, f32),
        tall: f32,
        items: &[Option<Item>],
        place: fn(u8) -> (Place, Spot),
    ) {
        for (k, item) in items.iter().enumerate() {
            let (px_, h) = (x + k as f32 * STEP, C * tall + 1.0);
            let (at, spot) = place(k as u8);
            p.spawn(frame(px_, y, C + 1.0, h, WELL, LINE));
            self.region(px_, y, C, h, spot);
            if let Some(i) = item {
                self.tile(p, (px_, y, C + 1.0, h), i, false);
                self.region(px_, y, C, h, Spot::Item { uid: i.uid, at });
            }
        }
    }

    /// A slot for one piece of gear: its picture, with room kept at the top and the bottom for what is written on it.
    fn gear(&mut self, p: &mut ChildSpawnerCommands, x: f32, y: f32, side: f32, port: Port, inv: &RaidInv) {
        p.spawn(frame(x, y, side, side, WELL, LINE)).with_children(|s| {
            if let Some(i) = inv.port(port) {
                // (nothing is written on the backpack's)
                let (x, y) = if port == Port::Bag { (13.0, 13.0) } else { (12.0, 28.0) };
                self.art(s, i, (x, y, side - 2.0 * x - 2.0, side - 2.0 * y - 2.0), false);
            }
        });
        self.region(x, y, side, side, Spot::Port(port));
        if let Some(i) = inv.port(port) {
            self.region(x, y, side, side, Spot::Item { uid: i.uid, at: Place::Port(port) });
        }
    }

    /// A gun's slot: what it is for, the gun side on, its name and how full its magazine is.
    fn gun(
        &mut self,
        p: &mut ChildSpawnerCommands,
        (x, y, w, h): (f32, f32, f32, f32),
        name: &str,
        port: Port,
        s: &Shown,
    ) {
        let carried = s.rules.carries(port);
        let item = s.inv.port(port);
        p.spawn(frame(x, y, w, h, if carried { WELL } else { WELL.with_alpha(0.4) }, LINE)).with_children(|c| {
            c.spawn(words(self.fonts, 10.0, 5.0, name, 17.0, MID));
            let Some(item) = item else {
                let none = if carried { "Empty" } else { "Not in this mode" };
                c.spawn((
                    self.fonts.text(none, Face::Body, 500, 17.0, MID, 0.0),
                    abs(None, Some(10.0), None, Some(6.0)),
                    Pickable::IGNORE,
                ));
                return;
            };
            let ItemKind::Gun { weapon, mag, .. } = &item.kind else { return };
            let room = (20.0, 36.0, w - 42.0, h - 70.0);
            match self.images.and_then(|i| i.gun(weapon)) {
                Some(pic) => {
                    c.spawn(pic.placed(room.0, room.1, room.2, room.3));
                }
                None => self.art(c, item, room, false),
            }
            c.spawn(ends(self.fonts, 10.0, Some(2.0), None, gun_name(self.data, weapon), 23.0, PAPER));
            // The magazine in it (an estimate, never a count): its own with loose rounds, else the pocket it is from.
            let g = Port::GUNS.iter().position(|q| *q == port).unwrap_or(0);
            let from = s.inv.loaded[g].and_then(|k| s.inv.pouches.get(k as usize)?.as_ref());
            let loaded = match from.map(|i| &i.kind) {
                Some(ItemKind::Mag(m)) if !s.inv.loose_rounds => Some(m),
                _ => mag.as_ref(),
            };
            let full = loaded.map_or("No magazine".into(), |m| fill_words(m.rounds, mag_capacity(self.data, &m.part)));
            c.spawn((Node { column_gap: px(10), ..abs(None, Some(10.0), None, Some(6.0)) }, Pickable::IGNORE))
                .with_children(|l| {
                    if let Some((ammo, color)) = loaded.and_then(|m| special_ammo(self.data, m)) {
                        l.spawn(self.fonts.text(ammo, Face::Body, 600, 17.0, color, 0.0));
                    }
                    l.spawn((self.fonts.text(full, Face::Body, 500, 17.0, MID, 0.0), TextLayout::no_wrap()));
                });
        });
        self.region(x, y, w, h, Spot::Port(port));
        if let Some(i) = item {
            self.region(x, y, w, h, Spot::Item { uid: i.uid, at: Place::Port(port) });
        }
    }

    /// The whole screen.
    pub fn build(&mut self, p: &mut ChildSpawnerCommands, s: &Shown) {
        let fonts = self.fonts;
        p.spawn((
            Node {
                border: UiRect::bottom(px(3)),
                padding: UiRect::bottom(px(2)),
                ..abs(Some(LEFT), None, Some(26.0), None)
            },
            BorderColor { bottom: SIGNAL, ..BorderColor::all(Color::NONE) },
            Pickable::IGNORE,
            children![fonts.text("Inventory", Face::Body, 600, 21.0, PAPER, 0.0)],
        ));
        if !super::bench::guns(s.inv).is_empty() {
            p.spawn(words(fonts, LEFT + 119.0, 26.0, "Gun parts", 21.0, MID));
            self.region(LEFT + 109.0, 18.0, 110.0, 46.0, Spot::Parts);
        }
        p.spawn((Node { column_gap: px(10), ..abs(None, Some(64.0), Some(28.0), None) }, Pickable::IGNORE))
            .with_children(|c| {
                c.spawn(fonts.text(
                    if s.stash.is_some() { "Back" } else { "Close" },
                    Face::Body,
                    600,
                    19.0,
                    PAPER,
                    0.0,
                ));
                c.spawn(fonts.text("Esc", Face::Body, 500, 19.0, MID, 0.0));
            });
        self.region(1750.0, 18.0, 122.0, 46.0, Spot::Close);
        let keys: &[(&str, &str)] = if s.stash.is_some() { &STASH_KEYS } else { &KEYS };
        self.robot(p, s);
        self.carried(p, s);
        match (s.stash, s.open) {
            (Some(page), Some(o)) => self.stash(p, &o.grid, page, s.inv),
            _ => self.beside(p, s),
        }
        p.spawn((abs(Some(LEFT), None, Some(1042.0), None), Pickable::IGNORE)).with_children(|c| {
            for (key, what) in keys {
                c.spawn((fonts.text(*key, Face::Body, 600, 16.0, PAPER, 0.0), TextLayout::no_wrap()));
                c.spawn((
                    fonts.text(*what, Face::Body, 500, 16.0, MID, 0.0),
                    TextLayout::no_wrap(),
                    Node { margin: UiRect { left: px(6), right: px(26), ..default() }, ..default() },
                ));
            }
        });
    }

    /// The robot with its shield and its guns.
    fn robot(&mut self, p: &mut ChildSpawnerCommands, s: &Shown) {
        if let Some(pic) = self.images.and_then(|i| i.frame(s.frame)) {
            p.spawn(pic.placed(160.0, 84.0, 400.0, 800.0));
        }
        let side = FUEL_W;
        self.gear(p, LEFT, 96.0, side, Port::Tank, s.inv);
        p.spawn(words(self.fonts, LEFT + 10.0, 101.0, "Shield", 17.0, MID));
        let words_ = match s.inv.port(Port::Tank).map(|i| &i.kind) {
            Some(ItemKind::Tank(g)) => {
                p.spawn(at(LEFT, 96.0, side, side)).with_children(|c| {
                    let grade = crate::loadout::text::grade_numeral(*g).to_string();
                    c.spawn(ends(self.fonts, 10.0, Some(2.0), None, grade, 23.0, PAPER));
                });
                sentence(self.data.shield.weight(*g).label())
            }
            _ => "Empty".into(),
        };
        p.spawn(at(LEFT, 96.0, side, side)).with_children(|c| {
            c.spawn((
                self.fonts.text(words_, Face::Body, 500, 17.0, MID, 0.0),
                abs(None, Some(10.0), None, Some(6.0)),
                Pickable::IGNORE,
            ));
        });
        p.spawn(fill(LEFT, 242.0, side, 8.0, Color::srgb(0.141, 0.188, 0.310)));
        p.spawn((fill(LEFT, 242.0, 0.0, 8.0, Color::srgb(0.420, 0.706, 1.0)), FuelBar(0)));
        self.spares(p, s);
        self.gun(p, (LEFT, 612.0, 412.0, 176.0), "First gun", Port::Primary, s);
        self.gun(p, (476.0, 612.0, 164.0, 176.0), "Sidearm", Port::Sidearm, s);
        self.gun(p, (LEFT, 804.0, 592.0, 176.0), "Second gun", Port::Primary2, s);
    }

    /// The spare shields, under the one that is worn first.
    fn spares(&mut self, p: &mut ChildSpawnerCommands, s: &Shown) {
        let side = SPARE_W;
        for (i, port) in [Port::Shield2, Port::Shield3].into_iter().enumerate() {
            if !s.rules.carries(port) {
                continue;
            }
            let y = 266.0 + i as f32 * (side + 24.0);
            self.gear(p, LEFT, y, side, port, s.inv);
            let name = if i == 0 { "Spare" } else { "Spare 2" };
            p.spawn(words(self.fonts, LEFT + 8.0, y + 4.0, name, 16.0, MID));
            p.spawn(at(LEFT, y, side, side)).with_children(|c| {
                if let Some(ItemKind::Tank(g)) = s.inv.port(port).map(|i| &i.kind) {
                    let grade = crate::loadout::text::grade_numeral(*g).to_string();
                    c.spawn(ends(self.fonts, 8.0, Some(2.0), None, grade, 20.0, PAPER));
                } else {
                    c.spawn((
                        self.fonts.text("Empty", Face::Body, 500, 16.0, MID, 0.0),
                        abs(None, Some(8.0), None, Some(5.0)),
                        Pickable::IGNORE,
                    ));
                }
            });
            p.spawn(fill(LEFT, y + side + 5.0, side, 6.0, Color::srgb(0.141, 0.188, 0.310)));
            p.spawn((fill(LEFT, y + side + 5.0, 0.0, 6.0, Color::srgb(0.420, 0.706, 1.0)), FuelBar(i as u8 + 1)));
        }
    }

    /// What it carries: the quick access upgrade and its pockets, the robot's own pockets, and the backpack.
    fn carried(&mut self, p: &mut ChildSpawnerCommands, s: &Shown) {
        let (inv, data) = (s.inv, self.data);
        let named = |port: Port, none: &str| match inv.port(port) {
            Some(i) => nice(&item_name(i, data)),
            None => none.into(),
        };
        let hair = |p: &mut ChildSpawnerCommands, y: f32| {
            p.spawn(fill(MID_X, y, MID_W, 1.0, PAPER.with_alpha(0.14)));
        };
        // ---- quick access: the upgrade, its magazines and its storage
        let mut y = TOP;
        let name = named(Port::Rig, "");
        let name = name.split_whitespace().next().unwrap_or("Built in").to_string();
        self.cap(p, MID_X, y, "Quick access", "");
        self.gear(p, MID_X, y + 26.0, GEAR, Port::Rig, inv);
        p.spawn(at(MID_X, y + 26.0, GEAR, GEAR)).with_children(|c| {
            c.spawn(words(self.fonts, 9.0, GEAR - 28.0, name, 17.0, MID));
        });
        let mut x = SPACE_X;
        if !inv.loose_rounds {
            self.cap(p, x, y, "Magazines", "");
            self.pockets(p, (x, y + 26.0), 2.0, &inv.pouches, |k| (Place::Pouch(k), Spot::Pouch(k)));
            for (k, _) in inv.pouches.iter().enumerate() {
                if inv.loaded_in(k as u8).is_some() {
                    p.spawn(fill(x + k as f32 * STEP, y + 26.0 + C * 2.0 + 4.0, C, 4.0, PAPER));
                }
            }
            x += inv.pouches.len() as f32 * STEP + 16.0;
        }
        if inv.rig_grid.w > 0 {
            self.cap(p, x, y, if inv.rig_grid.w > 1 { "Storage" } else { "Store" }, "");
            self.grid(p, (x, y + 26.0), C, &inv.rig_grid, GridRef::Rig, None);
        }
        // ---- the rings
        y += 26.0 + GEAR + 16.0;
        self.cap(p, MID_X, y, "Heals", &s.keys[0]);
        self.pockets(p, (MID_X, y + 26.0), 1.0, &inv.med, |k| (Place::Med(k), Spot::Med(k)));
        let x = MID_X + (inv.med.len() as f32 * STEP).max(120.0) + 24.0;
        self.cap(p, x, y, "Throwables", &s.keys[1]);
        self.pockets(p, (x, y + 26.0), 1.0, &inv.throws, |k| (Place::Throw(k), Spot::Throw(k)));
        y += 26.0 + C + 16.0;
        hair(p, y);
        // ---- the robot's own pockets, and the one it keeps
        y += 14.0;
        self.cap(p, MID_X, y, "Pockets", "");
        self.grid(p, (MID_X, y + 26.0), C, &inv.bay, GridRef::Bay, None);
        let x = MID_X + inv.bay.w as f32 * C + 40.0;
        self.cap(p, x, y, "Safe pocket", "Kept if you die");
        self.grid(p, (x, y + 26.0), C, &inv.link, GridRef::Link, None);
        y += 26.0 + inv.bay.h.max(inv.link.h) as f32 * C + 16.0;
        hair(p, y);
        // ---- the backpack
        y += 14.0;
        self.cap(p, MID_X, y, "Backpack", &named(Port::Bag, "None"));
        self.gear(p, MID_X, y + 26.0, GEAR, Port::Bag, inv);
        if let Some(g) = inv.bag_grid() {
            self.grid(p, (SPACE_X, y + 26.0), C, g, GridRef::Bag, None);
            let all: Worth = g.items.iter().map(|i| data.item_worth(&i.item)).sum();
            if self.worth && all != Worth::default() {
                let marks = if all.marks > 0 { format!("Worth {}", thousands(all.marks)) } else { "Worth".into() };
                let premium = (all.premium > 0).then(|| thousands(all.premium));
                let right = REF_WIDTH - (SPACE_X + g.w as f32 * C);
                price(
                    p,
                    self.fonts,
                    (Some(marks), premium),
                    (Face::Display, 24.0),
                    abs(None, Some(right), Some(y - 6.0), None),
                );
            }
        }
    }

    /// The open container, or the ground.
    fn beside(&mut self, p: &mut ChildSpawnerCommands, s: &Shown) {
        let fonts = self.fonts;
        let Some(o) = s.open else {
            p.spawn(big(fonts, RIGHT, 82.0, "The ground", 40.0));
            p.spawn(words(fonts, RIGHT, 128.0, "Drop things here to leave them behind", 18.0, MID));
            p.spawn(frame(RIGHT, BOX_TOP, 8.0 * C, 5.0 * C, WELL.with_alpha(0.4), LINE));
            self.region(RIGHT, BOX_TOP, 8.0 * C, 5.0 * C, Spot::Ground);
            return;
        };
        let wreck = o.look == ContainerLook::Wreck;
        let name = if wreck { "Fallen robot".into() } else { nice(&o.name) };
        p.spawn(big(fonts, RIGHT, 82.0, name, 40.0));
        if wreck {
            p.spawn(words(fonts, RIGHT, 128.0, "Everything it was carrying", 18.0, MID));
        }
        let searching = o.grid.items.iter().any(|i| !o.seen.contains(&i.item.uid));
        self.cap(p, RIGHT, 166.0, if searching { "Searching" } else { "Searched" }, "");
        if searching {
            p.spawn(fill(RIGHT, 194.0, BAR_W, 3.0, LINE));
            p.spawn((fill(RIGHT, 194.0, 0.0, 3.0, PAPER), SearchBar));
        }
        // a big wreck's cells shrink until it fits
        let c = box_cell(&o.grid);
        self.grid(p, (RIGHT, BOX_TOP), c, &o.grid, GridRef::Container, Some(&o.seen));
        let y = BOX_TOP + o.grid.h as f32 * c + 24.0;
        self.button(p, y, "Take all", Spot::TakeAll);
    }

    /// The page's orange button, at the right column's left edge.
    fn button(&mut self, p: &mut ChildSpawnerCommands, y: f32, label: &str, spot: Spot) {
        let w = 142.0;
        let mut b = p.spawn((
            Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..at(RIGHT, y, w, 54.0) },
            children![(
                self.fonts.text(label, Face::Display, 700, 27.0, Color::srgb(0.098, 0.039, 0.008), 0.0),
                TextLayout::no_wrap()
            )],
        ));
        match &self.slant {
            Some(m) => b.insert(m.clone()),
            None => b.insert(BackgroundColor(SIGNAL)),
        };
        self.region(RIGHT, y, w, 54.0, spot);
    }

    /// The stash: its filters, the rows of its grid that show, and what taking the robot out would cost.
    fn stash(&mut self, p: &mut ChildSpawnerCommands, g: &Grid, page: StashPage, inv: &RaidInv) {
        let fonts = self.fonts;
        let top = page.top.min(last_top(g));
        let rows = STASH_ROWS.min(g.h);
        let (w, h) = (g.w as f32 * C, rows as f32 * C);
        p.spawn(big(fonts, RIGHT, 78.0, "Stash", 40.0));
        let mut x = RIGHT;
        for (k, (name, long, _)) in FILTERS.iter().enumerate() {
            let on = k == page.filter as usize;
            p.spawn(words(fonts, x, 138.0, *name, 18.0, if on { PAPER } else { MID }));
            if on {
                p.spawn(fill(x, 163.0, *long, 3.0, SIGNAL));
            }
            self.region(x - 10.0, 132.0, long + 20.0, 36.0, Spot::Filter(k as u8));
            x += long + 28.0;
        }
        p.spawn(words(fonts, RIGHT + w - 40.0, 138.0, "Tidy", 18.0, PAPER));
        self.region(RIGHT + w - 52.0, 132.0, 64.0, 36.0, Spot::Tidy);

        // The rows that show: the whole grid would be drawn over the page's edges.
        let y0 = STASH_TOP - top as f32 * C;
        p.spawn(fill(RIGHT, STASH_TOP, w, h, WELL));
        for i in 0..=g.w {
            p.spawn(fill(RIGHT + i as f32 * C, STASH_TOP, 1.0, h, if i == 0 || i == g.w { LINE } else { HAIR }));
        }
        for i in 0..=rows {
            p.spawn(fill(RIGHT, STASH_TOP + i as f32 * C, w, 1.0, if i == 0 || i == rows { LINE } else { HAIR }));
        }
        for cy in top..top + rows {
            for cx in 0..g.w {
                let spot = Spot::Cell { grid: GridRef::Container, x: cx, y: cy };
                self.region(RIGHT + cx as f32 * C, y0 + cy as f32 * C, C, C, spot);
            }
        }
        let kinds = FILTERS.get(page.filter as usize).map_or(FILTERS[0].2, |f| f.2);
        let mut tiles = Vec::new();
        for i in &g.items {
            let (iw, ih) = turned(i.item.size(&self.data.inventory, self.data), i.rotated);
            if i.y + ih <= top || i.y >= top + rows {
                continue;
            }
            tiles.push((i, iw as f32 * C + 1.0, ih as f32 * C + 1.0));
            // (only the part of it that shows takes the cursor)
            let (from, to) = (i.y.max(top), (i.y + ih).min(top + rows));
            let at = Place::Cell { grid: GridRef::Container, x: i.x, y: i.y, rotated: i.rotated };
            let spot = Spot::Item { uid: i.item.uid, at };
            self.region(RIGHT + i.x as f32 * C, y0 + from as f32 * C, iw as f32 * C, (to - from) as f32 * C, spot);
        }
        let clip = Node { overflow: Overflow::clip(), ..at(RIGHT, STASH_TOP, w + 1.0, h + 1.0) };
        p.spawn((clip, Pickable::IGNORE)).with_children(|c| {
            for (i, iw, ih) in tiles {
                let (x, y) = (i.x as f32 * C, (i.y as f32 - top as f32) * C);
                self.tile(c, (x, y, iw, ih), &i.item, i.rotated);
                if !kinds.contains(&i.item.category()) {
                    c.spawn(fill(x, y, iw, ih, WELL));
                }
            }
        });
        if g.h > rows {
            let long = h * rows as f32 / g.h as f32;
            let y = STASH_TOP + (h - long) * top as f32 / last_top(g).max(1) as f32;
            p.spawn(fill(RIGHT + w + 8.0, STASH_TOP, 5.0, h, HAIR));
            p.spawn(fill(RIGHT + w + 8.0, y, 5.0, long, MID));
        }

        let y = STASH_TOP + h + 22.0;
        self.button(p, y, "Done", Spot::Close);
        let own = vetf_sim::inventory::kit::packed(inv);
        let (first, second) = if own {
            ("Die in a raid and you lose what is on the robot.", "The safe pocket always comes home.")
        } else {
            ("With nothing on the robot you get the free kit.", "What you find with it is yours once you are out.")
        };
        p.spawn(words(fonts, RIGHT + 166.0, y + 2.0, first, 17.0, PAPER));
        p.spawn(words(fonts, RIGHT + 166.0, y + 27.0, second, 17.0, MID));
        if page.over > 0 {
            let say = if page.over == 1 {
                "One thing does not fit. Make room to see it.".to_string()
            } else {
                format!("{} things do not fit. Make room to see them.", page.over)
            };
            p.spawn(words(fonts, RIGHT + 120.0, 94.0, say, 17.0, SIGNAL));
        }
    }
}

const STASH_KEYS: [(&str, &str); 7] = [
    ("Drag", "move"),
    ("R", "turn"),
    ("Ctrl + click", "move across"),
    ("Alt + click", "equip"),
    ("Ctrl + drag", "split"),
    ("Wheel", "scroll"),
    ("Right click", "more"),
];

/// The cells of an open container's grid.
pub(super) fn box_cell(g: &Grid) -> f32 {
    ((BOX_END - BOX_TOP) / g.h.max(1) as f32).floor().min(C)
}

/// The slanted lines over what is not searched yet.
fn hatch(w: f32, h: f32) -> BackgroundGradient {
    const LEAN: f32 = 115.0;
    let (sin, cos) = LEAN.to_radians().sin_cos();
    let long = (w * sin).abs() + (h * cos).abs();
    let (on, off) = (PAPER.with_alpha(0.14), WELL);
    let mut stops: Vec<ColorStop> = Vec::new();
    let mut x = 0.0;
    while x < long {
        for (c, at) in [(on, x), (on, x + 2.0), (off, x + 2.0), (off, x + 9.0)] {
            stops.push(ColorStop::new(c, px(at)));
        }
        x += 9.0;
    }
    BackgroundGradient::from(LinearGradient::degrees(LEAN, stops))
}

const KEYS: [(&str, &str); 7] = [
    ("Drag", "move"),
    ("R", "turn"),
    ("Ctrl + click", "move across"),
    ("Alt + click", "equip"),
    ("Ctrl + drag", "split"),
    ("Delete", "drop"),
    ("Right click", "more"),
];

// ---------------------------------------------------------------------------------------------- over it

/// The dimmed game behind the screen: dark where the text is, open at the right.
/// (Blended in linear light, so what is behind shows more than these numbers say.)
pub(super) fn scrim() -> BackgroundGradient {
    let (a, b) = (Color::srgb(0.055, 0.094, 0.188), Color::srgb(0.047, 0.078, 0.141));
    let stop = |c: Color, alpha: f32, at: f32| ColorStop::new(c.with_alpha(alpha), percent(at));
    BackgroundGradient::from(LinearGradient::to_right(vec![
        stop(a, 0.985, 0.0),
        stop(a, 0.98, 58.0),
        stop(b, 0.95, 72.0),
        stop(b, 0.9, 100.0),
    ]))
}

/// Beside a dragged item: the key that turns it.
pub(super) fn turn_tag(p: &mut ChildSpawnerCommands, fonts: &UiFonts, x: f32, y: f32) {
    p.spawn((Node { width: px(72), height: px(28), ..abs(Some(x), None, Some(y), None) }, BackgroundColor(PAPER)))
        .with_children(|t| {
            t.spawn(words(fonts, 10.0, 3.0, "R", 17.0, INK));
            t.spawn(words(fonts, 27.0, 3.0, "turn", 17.0, INK));
        });
}

/// The note about an item, at (x, y) (kept on the screen).
pub(super) fn note(b: &Builder, p: &mut ChildSpawnerCommands, inv: &RaidInv, item: &Item, pos: Vec2) {
    let fonts = b.fonts;
    let (title, say) = about(b.data, inv, item);
    let tier = b.data.item_tier(item);
    let worth = if b.worth { b.data.item_worth(item) } else { Worth::default() };
    const W: f32 = 320.0;
    // a long line wraps
    let lines: f32 = say.iter().map(|s| (s.chars().count() as f32 * 8.6 / (W - 36.0)).ceil().max(1.0)).sum();
    let more = tier.is_some() as u8 + (worth != Worth::default()) as u8;
    let h = 66.0 + (lines + more as f32) * 25.0;
    let x = (pos.x + 24.0).min(REF_WIDTH - W - 16.0);
    let y = (pos.y + 20.0).min(REF_HEIGHT - h - 16.0);
    p.spawn((
        Node {
            width: px(W),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(18), px(12)),
            border: UiRect::all(px(1)),
            row_gap: px(3),
            ..abs(Some(x), None, Some(y), None)
        },
        BackgroundColor(PANEL),
        BorderColor::all(PAPER.with_alpha(0.4)),
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        if let Some(t) = tier {
            let edge = tier_colors(tier)[2];
            c.spawn((fonts.text(sentence(t.label()), Face::Body, 600, 17.0, edge, 0.0), Pickable::IGNORE));
        }
        c.spawn((fonts.text(title, Face::Display, 700, 26.0, PAPER, 0.0), Pickable::IGNORE));
        for s in say {
            c.spawn((fonts.text(s, Face::Body, 500, 18.0, MID, 0.0), Pickable::IGNORE));
        }
        if worth != Worth::default() {
            let marks =
                if worth.marks > 0 { format!("Worth {} marks", thousands(worth.marks)) } else { "Worth".into() };
            let premium = (worth.premium > 0).then(|| thousands(worth.premium));
            price(c, fonts, (Some(marks), premium), (Face::Body, 18.0), Node::default());
        }
    });
}

const MENU_W: f32 = 200.0;
const MENU_ROW: f32 = 38.0;

/// Where the right-click menu's rows are, opened at `pos`.
pub(super) fn menu_rows(pos: Vec2, n: usize) -> Vec<Rect> {
    let x = pos.x.min(REF_WIDTH - MENU_W - 16.0);
    let y = pos.y.min(REF_HEIGHT - n as f32 * MENU_ROW - 16.0);
    (0..n).map(|i| Rect::new(x, y + i as f32 * MENU_ROW, x + MENU_W, y + (i + 1) as f32 * MENU_ROW)).collect()
}

/// The right-click menu; `on`: the row under the cursor.
pub(super) fn menu(p: &mut ChildSpawnerCommands, fonts: &UiFonts, pos: Vec2, rows: &[&str], on: Option<usize>) {
    let rects = menu_rows(pos, rows.len());
    let Some(first) = rects.first() else { return };
    let h = rows.len() as f32 * MENU_ROW + 2.0;
    p.spawn(frame(first.min.x - 1.0, first.min.y - 1.0, MENU_W + 2.0, h, PANEL, PAPER.with_alpha(0.4)));
    for (i, (r, s)) in rects.iter().zip(rows).enumerate() {
        if on == Some(i) {
            p.spawn(fill(r.min.x, r.min.y, MENU_W, MENU_ROW, PICKED));
        }
        p.spawn(words(fonts, r.min.x + 18.0, r.min.y + 7.0, *s, 18.0, PAPER));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_as_words_and_keep_their_codes() {
        for (s, want) in [
            ("AR-7 MAKO", "AR-7 Mako"),
            ("VIAL III", "Vial III"),
            ("REPAIR PATCH", "Repair patch"),
            ("30-RND STANAG", "30-rnd stanag"),
            ("EMP", "EMP"),
        ] {
            assert_eq!(nice(s), want);
        }
    }

    /// Every item's name fits its tile in the smallest text there is, or is one word that cannot get shorter.
    #[test]
    fn tile_names_fit_their_tiles() {
        let d = GameData::embedded();
        let inv = &d.inventory;
        let mut kinds: Vec<ItemKind> = d.items.items.iter().map(|h| ItemKind::Heal(h.id.clone())).collect();
        kinds.extend(inv.rigs.iter().map(|r| ItemKind::Rig(r.id.clone())));
        kinds.extend(inv.materials.iter().map(|m| ItemKind::Material(m.id.clone())));
        kinds.extend(ThrowKind::ALL.map(ItemKind::Throw));
        for k in kinds {
            let item = Item::new(1, k);
            let room = item.size(inv, &d).0 as f32 * C - 8.0;
            let name = tile_name(&d, &item, room);
            assert!(!name.is_empty());
            assert!(width(&name, TILE_TEXT) <= room + 6.0, "{name} in {room} px");
        }
    }

    /// A price has its thousands apart, and a tile too narrow for both currencies keeps the premium one.
    #[test]
    fn prices_read_and_fit() {
        assert_eq!([0, 85, 4955, 1204955].map(thousands), ["0", "85", "4,955", "1,204,955"]);
        let both = Worth { marks: 1300, premium: 2 };
        assert_eq!(price_parts(both, 4.0 * C), (Some("1,300".into()), Some("2".into())));
        assert_eq!(price_parts(both, 40.0), (None, Some("2".into())));
        assert_eq!(price_parts(Worth { marks: 1300, premium: 0 }, 40.0), (Some("1,300".into()), None));
        assert_eq!(price_parts(Worth::default(), 40.0), (None, None));
        // every single thing's price fits its own tile
        let d = GameData::embedded();
        for row in &d.loot_items.items {
            let w = if row.tier >= Rarity::Epic {
                Worth { marks: 0, premium: row.value }
            } else {
                Worth { marks: row.value, premium: 0 }
            };
            assert!(price_width(&price_parts(w, C), VALUE_TEXT) <= C, "{:?}", row.item);
        }
    }

    /// The tallest container there can be still ends on the screen.
    #[test]
    fn a_big_wreck_fits_the_screen() {
        for h in 1..=30 {
            let c = box_cell(&Grid::new(8, h));
            assert!(BOX_TOP + c * h as f32 <= BOX_END + 0.5 && c <= C);
        }
    }

    /// With the biggest gear and pockets there are, the middle column ends above the keys at the foot.
    #[test]
    fn the_biggest_kit_fits_the_middle_column() {
        let inv = &GameData::embedded().inventory;
        let bag = inv.bags.iter().map(|b| b.grid.1).max().unwrap_or(0) as f32;
        let safe = inv.link_levels.iter().map(|l| l.pocket.1).max().unwrap_or(0).max(inv.bay.1) as f32;
        let end = TOP + (26.0 + GEAR + 16.0) + (26.0 + C + 30.0) + (26.0 + safe * C + 30.0) + 26.0 + bag * C;
        assert!(end <= 1040.0, "{end}");
        for r in &inv.rigs {
            let rings = (r.med as f32 * STEP).max(120.0) + 24.0 + r.throw as f32 * STEP;
            assert!(rings <= MID_W + 16.0, "{}: {rings}", r.id);
            let store = r.pouch.map_or(0.0, |s| s.0 as f32 * C + 16.0);
            assert!(SPACE_X + r.mags as f32 * STEP + store <= RIGHT - 16.0, "{}", r.id);
        }
    }
}
