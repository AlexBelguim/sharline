//! The Ship page of the menu's Extraction side (design/systems/SHIP_WORKSHOP.md): the inside of the player's ship seen
//! from above, the jar in the middle and the machines round it, built with what raids bring home (`stash`).
//!
//! The rules are `vetf_sim::site`'s and the pictures `assets/ship/build_ship.py`'s: the deck of each jar level, and one
//! picture for each machine and each way it can stand. The page places them: a square (x, y) runs x to the lower right
//! and y to the lower left, drawn [`Deck::tile`] px wide and half as high.

use super::front::{
    BODY_TEXT, FrontArt, GROUND, Half, MID_TEXT, PAPER_TEXT, SIDE, SlantMaterial, copy_text, cta, text_button, title,
};
use super::{Focus, FocusTarget, MenuAction, MenuState, NavItem, Page};
use crate::config::{Cli, Data};
use crate::screens::Screens;
use crate::stash::Stash;
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use vetf_sim::GameData;
use vetf_sim::site::{MachineSpec, No, Power, Site, SiteFile, Stock};

const TEAL: Color = Color::srgb(0.373, 0.89, 0.753);
const WARM: Color = Color::srgb(1.0, 0.62, 0.44);
const LABEL: Color = Color::srgba(0.047, 0.078, 0.141, 0.9);
const BAR: Color = Color::srgb(0.2, 0.271, 0.431);

/// The page the pictures are drawn for.
const STAGE: Vec2 = Vec2::new(1920.0, 1080.0);
/// The middle of the floor (`DECK_AT`).
const DECK_AT: Vec2 = Vec2::new(790.0, 600.0);
/// A machine's picture: its size, the middle of its footprint on it, and how wide a square is (`shoot`, `TILE`).
const PICTURE: Vec2 = Vec2::new(640.0, 720.0);
const PICTURE_AT: Vec2 = Vec2::new(320.0, 520.0);
const PICTURE_TILE: f32 = 160.0;
/// A square's width at each jar level (`DECKS`).
const TILES: [f32; 4] = [130.0, 118.0, 107.0, 98.0];
/// The part of the stage the pointer works the deck in, and where the words beside it start.
const DECK_W: f32 = 1490.0;
const WORDS: f32 = 1512.0;

/// The machines' pictures by id, and how high each stands in squares (the pointer finds them by it).
const LOOKS: [(&str, f32); 3] = [("furnace", 1.9), ("coil", 1.25), ("constructor", 2.4)];
const JAR_H: f32 = 3.0;

// ---------------------------------------------------------------------------------------------- the view

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Look,
    /// Picking what to build.
    Shop,
    /// Picking where the machine with this place in the file goes.
    Place(usize),
    /// Picking where this machine goes instead.
    Move(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pick {
    Jar,
    Machine(u32),
}

/// What the page is showing (part of [`MenuState`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct View {
    pub mode: Mode,
    pub picked: Option<Pick>,
    /// The square under the pointer, or the one the arrow keys are on.
    pub square: Option<(i8, i8)>,
    pub turned: bool,
    /// Why the last thing asked for was not done.
    note: String,
}

/// What a button or a click on the deck does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    Shop,
    Choose(usize),
    Pick(Option<Pick>),
    /// Put the machine being placed or moved on the square.
    Put,
    Turn,
    Upgrade,
    Refuel,
    Switch,
    Move,
    TakeDown,
    Back,
}

/// Whether the Ship page is up.
pub(super) fn open(state: &MenuState) -> bool {
    state.half == Half::Extraction && state.page == Page::Ship
}

impl View {
    /// The page's orange button, if it has one now.
    fn main(&self, file: &SiteFile, site: &Site) -> Option<Act> {
        match (self.mode, self.picked) {
            (Mode::Look, None) => Some(Act::Shop),
            (Mode::Look, Some(Pick::Jar)) => ((site.level as usize) < file.levels.len()).then_some(Act::Upgrade),
            (Mode::Look, Some(Pick::Machine(id))) => {
                let m = site.machine(id)?;
                let more = file.machine(&m.kind).is_some_and(|s| (m.level as usize) < s.levels.len());
                if !m.lit { Some(Act::Refuel) } else { more.then_some(Act::Upgrade) }
            }
            _ => None,
        }
    }

    /// The other buttons, in order.
    fn sides(&self, file: &SiteFile) -> Vec<Act> {
        match (self.mode, self.picked) {
            (Mode::Look, None) => vec![],
            (Mode::Look, Some(Pick::Jar)) => vec![Act::Back],
            (Mode::Look, Some(Pick::Machine(_))) => vec![Act::Switch, Act::Move, Act::TakeDown, Act::Back],
            (Mode::Shop, _) => (0..file.machines.len()).map(Act::Choose).chain([Act::Back]).collect(),
            (Mode::Place(_) | Mode::Move(_), _) => vec![Act::Turn, Act::Back],
        }
    }

    /// The machine in the player's hand: its kind, where it would stand, and the machine it is, when it is moved.
    fn held<'a>(&self, file: &'a SiteFile, site: &Site) -> Option<(&'a MachineSpec, (i8, i8), Option<u32>)> {
        let (spec, id) = match self.mode {
            Mode::Place(i) => (file.machines.get(i)?, None),
            Mode::Move(id) => (file.machine(&site.machine(id)?.kind)?, Some(id)),
            _ => return None,
        };
        let (w, h) = sides_of(spec.size, self.turned);
        let (x, y) = self.square?;
        Some((spec, (x - (w as i8 - 1) / 2, y - (h as i8 - 1) / 2), id))
    }
}

/// Do `act`. True: the stash changed.
fn act(act: Act, view: &mut View, stash: &mut Stash, data: &GameData, file: &SiteFile) -> bool {
    view.note.clear();
    let mut done: Option<Result<(), No>> = None;
    match act {
        Act::Shop => (view.mode, view.picked) = (Mode::Shop, None),
        Act::Choose(i) => (view.mode, view.turned) = (Mode::Place(i), false),
        Act::Pick(p) => view.picked = p,
        Act::Turn => view.turned = !view.turned,
        Act::Back => match view.mode {
            Mode::Look => view.picked = None,
            Mode::Place(_) => view.mode = Mode::Shop,
            Mode::Shop | Mode::Move(_) => view.mode = Mode::Look,
        },
        Act::Move => {
            if let Some(Pick::Machine(id)) = view.picked
                && let Some(m) = stash.ship().machine(id)
            {
                (view.turned, view.mode) = (m.turned, Mode::Move(id));
            }
        }
        Act::Put => {
            let turned = view.turned;
            let Some((spec, at, id)) = view.held(file, stash.ship()) else { return false };
            let put = match id {
                Some(id) => stash.work(data, |s, _| s.shift(file, id, at, turned)).map(|_| id),
                None => stash.work(data, |s, have| s.build(file, have, &spec.id, at, turned)),
            };
            if let Ok(id) = put {
                (view.mode, view.picked) = (Mode::Look, Some(Pick::Machine(id)));
            }
            done = Some(put.map(|_| ()));
        }
        Act::Upgrade | Act::Refuel | Act::Switch | Act::TakeDown => {
            done = match view.picked {
                Some(Pick::Jar) if act == Act::Upgrade => Some(stash.work(data, |s, have| s.upgrade_main(file, have))),
                Some(Pick::Machine(id)) => Some(stash.work(data, |s, have| match act {
                    Act::Upgrade => s.upgrade(file, have, id),
                    Act::Refuel => s.refuel(file, have, id),
                    Act::Switch => {
                        let on = s.machine(id).is_some_and(|m| m.on);
                        s.switch(id, !on)
                    }
                    _ => s.take_down(file, have, id),
                })),
                _ => None,
            };
            if act == Act::TakeDown && done == Some(Ok(())) {
                view.picked = None;
            }
        }
    }
    if let Some(Err(no)) = &done {
        view.note = why(no, data);
    }
    done == Some(Ok(()))
}

/// Why not, for the player.
fn why(no: &No, data: &GameData) -> String {
    match no {
        No::Room => "It does not fit there".into(),
        No::Level(n) => format!("The jar has to be level {n} first"),
        No::Top => "This is as high as it goes".into(),
        No::Short(s) => format!("You still need {}", list(s, data)),
        No::Unknown => "This cannot be done".into(),
    }
}

/// "6 scrap and 2 machine parts".
fn list(s: &Stock, data: &GameData) -> String {
    let words: Vec<String> = s.iter().map(|(id, n)| format!("{n} {}", named(id, *n, data))).collect();
    words.join(" and ")
}

/// A material's name in a sentence. Scrap is not counted in pieces.
fn named(id: &str, n: u32, data: &GameData) -> String {
    let name = data.inventory.material(id).map_or(id.to_string(), |m| m.name.to_lowercase());
    if n == 1 || id == "scrap" { name } else { name + "s" }
}

/// How many more raids the fuel lasts (the load in the machines counts). None: nothing running burns any.
fn raids_left(file: &SiteFile, site: &Site, stock: &Stock) -> Option<u32> {
    let running = site.power(file).running;
    let mut burn = Stock::new();
    for l in site.machines.iter().filter(|m| running.contains(&m.id)).filter_map(|m| file.level_of(m)) {
        for (id, n) in &l.fuel {
            *burn.entry(id.clone()).or_default() += n;
        }
    }
    burn.iter().map(|(id, n)| 1 + stock.get(id).copied().unwrap_or(0) / n).min()
}

// ---------------------------------------------------------------------------------------------- the deck

fn sides_of(size: (u8, u8), turned: bool) -> (u8, u8) {
    if turned { (size.1, size.0) } else { size }
}

/// Where the squares are on the stage.
#[derive(Debug, Clone, Copy)]
struct Deck {
    /// Squares a side.
    floor: u8,
    /// A square's width.
    tile: f32,
}

impl Deck {
    fn of(file: &SiteFile, site: &Site) -> Self {
        Self { floor: site.floor(file), tile: TILES[(site.level.max(1) as usize).min(TILES.len()) - 1] }
    }

    /// The point (x, y) of the floor, counted in squares from the middle.
    fn at(self, x: f32, y: f32) -> Vec2 {
        DECK_AT + Vec2::new((x - y) * 0.5, (x + y) * 0.25) * self.tile
    }

    /// The point of the floor under a point of the stage.
    fn under(self, p: Vec2) -> Vec2 {
        let d = (p - DECK_AT) / self.tile;
        Vec2::new(d.y * 2.0 + d.x, d.y * 2.0 - d.x)
    }

    /// The square under a point of the stage, if it is on the floor.
    fn square(self, p: Vec2) -> Option<(i8, i8)> {
        let f = self.under(p).floor();
        let half = self.floor as f32 / 2.0;
        (f.min_element() >= -half && f.max_element() < half).then_some((f.x as i8, f.y as i8))
    }

    /// Whether a point of the stage is on something standing `high` squares over `at`..`at + size`.
    fn on(self, p: Vec2, at: (i8, i8), size: (u8, u8), high: f32) -> bool {
        // a height of one square is this much of its width, seen from 30 degrees up
        let rise = high * self.tile * 0.612;
        let lo = Vec2::new(at.0 as f32, at.1 as f32);
        let hi = lo + Vec2::new(size.0 as f32, size.1 as f32);
        (0..=24).any(|i| {
            let f = self.under(p + Vec2::Y * rise * i as f32 / 24.0);
            f.cmpge(lo).all() && f.cmplt(hi).all()
        })
    }
}

/// A thing on the deck, for drawing and picking.
struct Thing {
    pick: Pick,
    at: (i8, i8),
    size: (u8, u8),
    high: f32,
}

/// The jar and the machines, the furthest first.
fn things(file: &SiteFile, site: &Site) -> Vec<Thing> {
    let m = file.main_size;
    let far = -(m as i8 / 2);
    let mut left = vec![Thing { pick: Pick::Jar, at: (far, far), size: (m, m), high: JAR_H }];
    for m in &site.machines {
        let Some(spec) = file.machine(&m.kind) else { continue };
        let high = LOOKS.iter().find(|l| l.0 == m.kind).map_or(1.0, |l| l.1);
        left.push(Thing { pick: Pick::Machine(m.id), at: m.at, size: sides_of(spec.size, m.turned), high });
    }
    let mut out = Vec::with_capacity(left.len());
    while !left.is_empty() {
        // the next one is one that nothing left stands behind
        let free = |t: &Thing| !left.iter().any(|o| o.pick != t.pick && !behind(t, o) && behind(o, t));
        let i = left.iter().position(free).unwrap_or(0);
        out.push(left.remove(i));
    }
    out
}

/// Whether `a` can be drawn before `b`: all of it is further along one side.
fn behind(a: &Thing, b: &Thing) -> bool {
    a.at.0 + a.size.0 as i8 <= b.at.0 || a.at.1 + a.size.1 as i8 <= b.at.1
}

/// What stands under a point of the stage, the nearest first.
fn hit(file: &SiteFile, site: &Site, p: Vec2) -> Option<Pick> {
    let deck = Deck::of(file, site);
    things(file, site).iter().rev().find(|t| deck.on(p, t.at, t.size, t.high)).map(|t| t.pick)
}

// ---------------------------------------------------------------------------------------------- input

/// The keyboard on this page. False: the menu's own keys do it.
pub(super) fn keys(
    state: &mut MenuState,
    item: NavItem,
    (next, prev, right, left): (bool, bool, bool, bool),
    (enter, esc): (bool, bool),
    stash: &Stash,
    actions: &mut MessageWriter<MenuAction>,
) -> bool {
    if !open(state) || !matches!(item, NavItem::Deck | NavItem::Ship | NavItem::ShipSide(_) | NavItem::Tabs) {
        return false;
    }
    if esc && (state.ship.mode != Mode::Look || state.ship.picked.is_some()) {
        actions.write(MenuAction::Ship(Act::Back));
        return true;
    }
    let (file, site) = (SiteFile::ship(), stash.ship());
    let sides = state.ship.sides(file).len() as u8;
    match item {
        NavItem::Deck => {
            let half = site.floor(file) as i8 / 2;
            let Some((x, y)) = state.ship.square else {
                if next || prev {
                    return false;
                }
                state.ship.square = Some((0, 0));
                return true;
            };
            let (dx, dy) = (right as i8 - left as i8, next as i8 - prev as i8);
            if enter {
                let act = if matches!(state.ship.mode, Mode::Place(_) | Mode::Move(_)) {
                    Act::Put
                } else {
                    let jar = -(file.main_size as i8) / 2..file.main_size as i8 / 2;
                    let on = site.on_square(file, x, y).map(|m| Pick::Machine(m.id));
                    Act::Pick(on.or((jar.contains(&x) && jar.contains(&y)).then_some(Pick::Jar)))
                };
                actions.write(MenuAction::Ship(act));
                return true;
            }
            if y + dy < -half || y + dy >= half {
                return false;
            }
            if dx != 0 || dy != 0 {
                state.ship.square = Some(((x + dx).clamp(-half, half - 1), y + dy));
                return true;
            }
            false
        }
        // the shop's list and the small buttons
        NavItem::Ship if (right || (next && state.ship.mode == Mode::Shop)) && sides > 0 => {
            state.focus = Focus::Nav(NavItem::ShipSide(0));
            true
        }
        NavItem::Ship => right || left,
        NavItem::ShipSide(i) => {
            let list = state.ship.mode == Mode::Shop;
            let (on, back) = if list { (next, prev) } else { (right, left) };
            if on && i + 1 < sides {
                state.focus = Focus::Nav(NavItem::ShipSide(i + 1));
            } else if back && i > 0 {
                state.focus = Focus::Nav(NavItem::ShipSide(i - 1));
            } else if back && !list {
                state.focus = Focus::Nav(NavItem::Ship);
            } else {
                return right || left;
            }
            true
        }
        _ => false,
    }
}

/// The deck: the whole of it is one button, and the pointer's place on it says which square.
#[derive(Component)]
pub(super) struct DeckButton;

/// The pointer on the deck, R to turn and the right button to go back.
pub(super) fn pointer(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    screens: Res<Screens>,
    stash: Res<Stash>,
    decks: Query<(&Interaction, &RelativeCursorPosition, Ref<Interaction>), With<DeckButton>>,
    mut state: ResMut<MenuState>,
    mut actions: MessageWriter<MenuAction>,
    mut last: Local<Option<Vec2>>,
) {
    if !open(&state) || state.open || !screens.is_empty() {
        return;
    }
    let holding = matches!(state.ship.mode, Mode::Place(_) | Mode::Move(_));
    if holding && keys.just_pressed(KeyCode::KeyR) {
        actions.write(MenuAction::Ship(Act::Turn));
    }
    if mouse.just_pressed(MouseButton::Right)
        && (holding || state.ship.mode == Mode::Shop || state.ship.picked.is_some())
    {
        actions.write(MenuAction::Ship(Act::Back));
        return;
    }
    let (file, site) = (SiteFile::ship(), stash.ship());
    for (on, at, changed) in &decks {
        let Some(p) = at.normalized.map(|n| (n + 0.5) * Vec2::new(DECK_W, STAGE.y)) else { continue };
        // a pointer that rests leaves the arrow keys their square
        if *last != Some(p) {
            *last = Some(p);
            let square = if *on == Interaction::None { None } else { Deck::of(file, site).square(p) };
            if state.ship.square != square {
                state.ship.square = square;
            }
        }
        if *on == Interaction::Pressed && changed.is_changed() {
            let act = if holding { Act::Put } else { Act::Pick(hit(file, site, p)) };
            if state.ship.mode != Mode::Shop {
                actions.write(MenuAction::Ship(act));
            }
        }
    }
}

pub(super) fn actions(
    mut actions: MessageReader<MenuAction>,
    mut state: ResMut<MenuState>,
    mut stash: ResMut<Stash>,
    data: Res<Data>,
    cli: Res<Cli>,
) {
    let file = SiteFile::ship();
    for a in actions.read() {
        let want = match *a {
            MenuAction::Ship(a) => Some(a),
            MenuAction::Nav(NavItem::Ship) if open(&state) => state.ship.main(file, stash.ship()),
            MenuAction::Nav(NavItem::ShipSide(i)) if open(&state) => state.ship.sides(file).get(i as usize).copied(),
            _ => None,
        };
        let Some(want) = want else { continue };
        let mut view = state.ship.clone();
        // the stash is only marked changed when it is
        let mut next = stash.clone();
        if act(want, &mut view, &mut next, &data, file) {
            *stash = next;
            stash.keep(&cli);
        }
        state.ship = view;
        state.focus = Focus::Nav(match state.ship.mode {
            Mode::Shop => NavItem::ShipSide(0),
            Mode::Place(_) | Mode::Move(_) => NavItem::Deck,
            Mode::Look if matches!(want, Act::Pick(_)) => NavItem::Deck,
            Mode::Look => NavItem::Ship,
        });
    }
}

// ---------------------------------------------------------------------------------------------- the page

#[derive(Resource)]
pub(super) struct ShipArt {
    decks: Vec<Handle<Image>>,
    jar: Handle<Image>,
    /// Each of [`LOOKS`], as it is and turned.
    machines: Vec<[Handle<Image>; 2]>,
    square: Handle<Image>,
    label: Handle<SlantMaterial>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut slants: ResMut<Assets<SlantMaterial>>) {
    let file = |n: String| server.load(format!("ui/ship/{n}"));
    commands.insert_resource(ShipArt {
        decks: (1..=TILES.len()).map(|i| file(format!("deck_{i}.jpg"))).collect(),
        jar: file("jar.png".into()),
        machines: LOOKS.iter().map(|(id, _)| [file(format!("{id}.png")), file(format!("{id}_turned.png"))]).collect(),
        square: file("square.png".into()),
        label: slants.add(SlantMaterial::new(LABEL)),
    });
}

impl ShipArt {
    fn machine(&self, kind: &str, turned: bool) -> Option<Handle<Image>> {
        let i = LOOKS.iter().position(|l| l.0 == kind)?;
        Some(self.machines[i][turned as usize].clone())
    }
}

/// The page's root.
#[derive(Component)]
pub(super) struct ShipPage;

/// The parts laid again on their own: what stands on the deck, the marked squares, and the words.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Layer {
    Deck,
    Marks,
    Words,
}

pub(super) fn spawn(r: &mut ChildSpawnerCommands) {
    let layer = |l| {
        (
            l,
            Pickable::IGNORE,
            Node { width: percent(100), height: percent(100), ..abs(Some(0.0), None, Some(0.0), None) },
        )
    };
    r.spawn((
        ShipPage,
        Pickable::IGNORE,
        BackgroundColor(GROUND),
        Node {
            display: Display::None,
            width: percent(100),
            height: percent(100),
            ..abs(Some(0.0), None, Some(0.0), None)
        },
    ))
    .with_children(|p| {
        // the pictures are one size, in the middle of a wider or higher window
        p.spawn((
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(STAGE.x),
                height: px(STAGE.y),
                margin: UiRect { left: px(-STAGE.x / 2.0), top: px(-STAGE.y / 2.0), ..default() },
                ..default()
            },
        ))
        .with_children(|s| {
            s.spawn(layer(Layer::Deck));
            s.spawn(layer(Layer::Marks));
            s.spawn((
                DeckButton,
                Button,
                RelativeCursorPosition::default(),
                FocusTarget(Focus::Nav(NavItem::Deck)),
                Node { width: px(DECK_W), height: percent(100), ..abs(Some(0.0), None, Some(0.0), None) },
            ));
            s.spawn(layer(Layer::Words));
        });
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    state: Res<MenuState>,
    stash: Res<Stash>,
    data: Res<Data>,
    fonts: Res<UiFonts>,
    (front, art): (Option<Res<FrontArt>>, Option<Res<ShipArt>>),
    mut pages: Query<&mut Node, With<ShipPage>>,
    layers: Query<(Entity, Ref<Layer>)>,
    mut laid: Local<Option<View>>,
    mut commands: Commands,
) {
    let (Some(front), Some(art)) = (front, art) else { return };
    let up = open(&state);
    for mut node in &mut pages {
        let want = if up { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    let new = stash.is_changed() || layers.iter().any(|(_, l)| l.is_added());
    if !up {
        // laid afresh when it is opened
        *laid = None;
        return;
    }
    if !new && laid.as_ref() == Some(&state.ship) {
        return;
    }
    // the pointer crossing squares only lays the marks again: buttons laid anew would lose a press
    let same = |v: &View| View { square: state.ship.square, ..v.clone() } == state.ship;
    let marks_only = !new && laid.as_ref().is_some_and(same);
    *laid = Some(state.ship.clone());
    let page = Lay {
        file: SiteFile::ship(),
        site: stash.ship(),
        stock: stash.stock(),
        view: &state.ship,
        data: &data,
        fonts: &fonts,
        art: &art,
        front: &front,
    };
    for (e, layer) in &layers {
        if marks_only && *layer != Layer::Marks {
            continue;
        }
        commands.entity(e).despawn_children().with_children(|p| match *layer {
            Layer::Deck => page.deck(p),
            Layer::Marks => page.marks(p),
            Layer::Words => page.words(p),
        });
    }
}

/// What laying the page needs.
struct Lay<'a> {
    file: &'static SiteFile,
    site: &'a Site,
    stock: Stock,
    view: &'a View,
    data: &'a GameData,
    fonts: &'a UiFonts,
    art: &'a ShipArt,
    front: &'a FrontArt,
}

impl Lay<'_> {
    /// A picture standing on the squares `at`..`at + size`.
    fn picture(&self, image: Handle<Image>, at: (i8, i8), size: (u8, u8), tint: Color) -> impl Bundle {
        let deck = Deck::of(self.file, self.site);
        let k = deck.tile / PICTURE_TILE;
        let mid = deck.at(at.0 as f32 + size.0 as f32 / 2.0, at.1 as f32 + size.1 as f32 / 2.0);
        let corner = mid - PICTURE_AT * k;
        (
            Pickable::IGNORE,
            ImageNode::new(image).with_color(tint),
            Node {
                width: px(PICTURE.x * k),
                height: px(PICTURE.y * k),
                ..abs(Some(corner.x), None, Some(corner.y), None)
            },
        )
    }

    fn mark(&self, p: &mut ChildSpawnerCommands, (x, y): (i8, i8), tint: Color) {
        let deck = Deck::of(self.file, self.site);
        let at = deck.at(x as f32, y as f32) - Vec2::X * deck.tile / 2.0;
        p.spawn((
            Pickable::IGNORE,
            ImageNode::new(self.art.square.clone()).with_color(tint),
            Node { width: px(deck.tile), height: px(deck.tile / 2.0), ..abs(Some(at.x), None, Some(at.y), None) },
        ));
    }

    fn deck(&self, p: &mut ChildSpawnerCommands) {
        let i = (self.site.level.max(1) as usize).min(self.art.decks.len()) - 1;
        p.spawn((
            Pickable::IGNORE,
            ImageNode::new(self.art.decks[i].clone()),
            Node { width: px(STAGE.x), height: px(STAGE.y), ..abs(Some(0.0), None, Some(0.0), None) },
        ));
        let all = things(self.file, self.site);
        // what is picked stands on lit squares
        for t in all.iter().filter(|t| Some(t.pick) == self.view.picked) {
            for x in 0..t.size.0 as i8 {
                for y in 0..t.size.1 as i8 {
                    self.mark(p, (t.at.0 + x, t.at.1 + y), TEAL);
                }
            }
        }
        let power = self.site.power(self.file);
        let mut labels = Vec::new();
        for t in &all {
            let Pick::Machine(id) = t.pick else {
                p.spawn(self.picture(self.art.jar.clone(), t.at, t.size, Color::WHITE));
                continue;
            };
            let Some(m) = self.site.machine(id) else { continue };
            let held = self.view.mode == Mode::Move(id);
            let runs = power.running.contains(&id);
            let tint = match (held, runs) {
                (true, _) => Color::srgba(1.0, 1.0, 1.0, 0.35),
                (_, true) => Color::WHITE,
                _ => Color::srgb(0.5, 0.52, 0.6),
            };
            if let Some(image) = self.art.machine(&m.kind, m.turned) {
                p.spawn(self.picture(image, t.at, t.size, tint));
            }
            if !held {
                labels.push((t, self.badge(id, &power)));
            }
        }
        let deck = Deck::of(self.file, self.site);
        for (t, (text, color)) in labels {
            // at the foot of the machine, over its nearest corner
            let foot = deck.at((t.at.0 + t.size.0 as i8) as f32, (t.at.1 + t.size.1 as i8) as f32);
            p.spawn((
                Pickable::IGNORE,
                Node {
                    width: px(200),
                    justify_content: JustifyContent::Center,
                    ..abs(Some(foot.x - 100.0), None, Some(foot.y - 34.0), None)
                },
            ))
            .with_children(|c| {
                c.spawn((
                    Pickable::IGNORE,
                    MaterialNode(self.art.label.clone()),
                    Node {
                        height: px(32),
                        padding: UiRect::horizontal(px(16)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![(
                        self.fonts.text(text, Face::Display, 700, 25.0, color, 0.0),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE
                    )],
                ));
            });
        }
    }

    /// What a machine makes or uses, or why it stands still.
    fn badge(&self, id: u32, power: &Power) -> (String, Color) {
        let Some(m) = self.site.machine(id) else { return default() };
        let Some(l) = self.file.level_of(m) else { return ("Unknown".into(), MID_TEXT) };
        match () {
            _ if !m.on => ("Off".into(), MID_TEXT),
            _ if !m.lit => ("Out of fuel".into(), WARM),
            _ if !power.running.contains(&id) => ("No power".into(), WARM),
            _ if l.makes > 0 => (format!("+{}", l.makes), TEAL),
            _ => (format!("\u{2212}{}", l.uses), WARM),
        }
    }

    fn marks(&self, p: &mut ChildSpawnerCommands) {
        let Some((spec, at, id)) = self.view.held(self.file, self.site) else {
            if let Some(s) = self.view.square.filter(|_| self.view.mode == Mode::Look) {
                self.mark(p, s, PAPER_TEXT.with_alpha(0.55));
            }
            return;
        };
        let size = sides_of(spec.size, self.view.turned);
        let fits = self.site.fits(self.file, &spec.id, at, self.view.turned, id);
        let tint = if fits { TEAL } else { Color::srgb(1.0, 0.25, 0.2) };
        for x in 0..size.0 as i8 {
            for y in 0..size.1 as i8 {
                self.mark(p, (at.0 + x, at.1 + y), tint);
            }
        }
        if let Some(image) = self.art.machine(&spec.id, self.view.turned) {
            let tint = if fits { Color::srgba(1.0, 1.0, 1.0, 0.85) } else { Color::srgba(1.0, 0.55, 0.5, 0.6) };
            p.spawn(self.picture(image, at, size, tint));
        }
    }

    // ---------------------------------------------------------------------------------- the words

    fn line(&self, p: &mut ChildSpawnerCommands, left: &str, right: &str, color: Color) {
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(px(6)), ..default() })
            .with_children(|l| {
                l.spawn((self.fonts.text(left, Face::Body, 500, 22.0, BODY_TEXT, 0.0), TextLayout::no_wrap()));
                l.spawn((self.fonts.text(right, Face::Body, 600, 22.0, color, 0.0), TextLayout::no_wrap()));
            });
    }

    fn head(&self, p: &mut ChildSpawnerCommands, text: &str) {
        p.spawn((
            self.fonts.text(text, Face::Body, 600, 20.0, MID_TEXT, 0.0),
            Node { margin: UiRect::top(px(24)), ..default() },
        ));
    }

    /// A price: each part it takes, with what there is of it when that is too little.
    fn price(&self, p: &mut ChildSpawnerCommands, needs: &Stock) {
        for (id, n) in needs {
            let have = self.stock.get(id).copied().unwrap_or(0);
            let (text, color) = if have >= *n { (n.to_string(), TEAL) } else { (format!("{have} of {n}"), WARM) };
            self.line(p, &sentence(&named(id, *n, self.data)), &text, color);
        }
    }

    fn words(&self, p: &mut ChildSpawnerCommands) {
        // what there is to build with
        p.spawn((
            Pickable::IGNORE,
            Node { flex_direction: FlexDirection::Column, width: px(250), ..abs(Some(SIDE), None, Some(206.0), None) },
        ))
        .with_children(|c| {
            for m in &self.data.inventory.materials {
                let n = self.stock.get(&m.id).copied().unwrap_or(0);
                let color = if n > 0 { PAPER_TEXT } else { MID_TEXT };
                self.line(c, &sentence(&named(&m.id, 2, self.data)), &n.to_string(), color);
            }
        });
        self.power(p);
        p.spawn((
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                width: px(STAGE.x - SIDE - WORDS),
                ..abs(Some(WORDS), None, Some(206.0), None)
            },
        ))
        .with_children(|c| {
            match (self.view.mode, self.view.picked) {
                (Mode::Shop, _) => self.shop(c),
                (Mode::Place(_) | Mode::Move(_), _) => self.placing(c),
                (Mode::Look, Some(Pick::Machine(id))) => self.machine(c, id),
                (Mode::Look, Some(Pick::Jar)) => self.jar(c),
                (Mode::Look, None) => self.ship(c),
            }
            if !self.view.note.is_empty() {
                c.spawn(copy_text(self.fonts, &self.view.note, 21.0, WARM, 336.0, false, 20.0));
            }
        });
    }

    fn power(&self, p: &mut ChildSpawnerCommands) {
        let power = self.site.power(self.file);
        p.spawn((
            Pickable::IGNORE,
            Node { flex_direction: FlexDirection::Column, width: px(330), ..abs(Some(SIDE), None, None, Some(104.0)) },
        ))
        .with_children(|c| {
            self.line(c, "Power", &format!("{} used of {}", power.used, power.made), PAPER_TEXT);
            let full = if power.made > 0 { 100.0 * power.used as f32 / power.made as f32 } else { 0.0 };
            c.spawn((BackgroundColor(BAR), Node { height: px(12), margin: UiRect::top(px(10)), ..default() }))
                .with_children(|b| {
                    b.spawn((BackgroundColor(TEAL), Node { width: percent(full), height: percent(100), ..default() }));
                });
            if power.wanted > power.used {
                let more =
                    format!("{} more would run everything", (power.wanted - power.made.min(power.wanted)).max(1));
                c.spawn(copy_text(self.fonts, &more, 19.0, WARM, 330.0, false, 8.0));
            }
        });
    }

    /// The orange button, dead when it cannot be paid or the jar is too low.
    fn main_button(&self, p: &mut ChildSpawnerCommands, label: &str, can: bool) {
        p.spawn(Node { margin: UiRect::top(px(28)), ..default() }).with_children(|b| {
            let (action, focus) = (MenuAction::Nav(NavItem::Ship), Focus::Nav(NavItem::Ship));
            if can {
                cta(b, self.fonts, self.front, label, action, focus, ());
            } else {
                cta(b, self.fonts, self.front, label, action, focus, Disabled);
            }
        });
    }

    fn side_buttons(&self, p: &mut ChildSpawnerCommands, label: impl Fn(Act) -> &'static str) {
        p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(26), margin: UiRect::top(px(20)), ..default() })
            .with_children(|r| {
                for (i, a) in self.view.sides(self.file).into_iter().enumerate() {
                    let focus = Focus::Nav(NavItem::ShipSide(i as u8));
                    r.spawn(text_button(self.fonts, label(a), 22.0, MID_TEXT, MenuAction::Ship(a), focus));
                }
            });
    }

    fn ship(&self, p: &mut ChildSpawnerCommands) {
        p.spawn(title(self.fonts, "Your ship", 64.0, 1.0, 0.0, PAPER_TEXT));
        let line = "What you bring out of raids is built into machines here. Click one to see it.";
        p.spawn(copy_text(self.fonts, line, 22.0, BODY_TEXT, 336.0, false, 10.0));
        if let Some(n) = raids_left(self.file, self.site, &self.stock) {
            let fuel = if n == 1 { "Fuel for 1 more raid".into() } else { format!("Fuel for {n} more raids") };
            p.spawn(copy_text(self.fonts, &fuel, 22.0, PAPER_TEXT, 336.0, false, 18.0));
        }
        self.main_button(p, "Build a machine", true);
    }

    fn jar(&self, p: &mut ChildSpawnerCommands) {
        p.spawn(title(self.fonts, "The jar", 64.0, 1.0, 0.0, PAPER_TEXT));
        p.spawn(copy_text(self.fonts, &format!("Level {}", self.site.level), 22.0, MID_TEXT, 336.0, false, 4.0));
        let line = "This is you. Everything else on the ship is built around it.";
        p.spawn(copy_text(self.fonts, line, 22.0, BODY_TEXT, 336.0, false, 10.0));
        if let Some(next) = self.file.levels.get(self.site.level as usize) {
            self.head(p, &format!("Level {} opens", self.site.level + 1));
            self.line(p, "Floor", &format!("{0} by {0}", next.floor), PAPER_TEXT);
            self.line(p, "Machines up to", &format!("level {}", self.site.level + 1), PAPER_TEXT);
            self.head(p, "It takes");
            self.price(p, &next.needs);
            self.main_button(p, "Upgrade", vetf_sim::site::short(&self.stock, &next.needs).is_empty());
        }
        self.side_buttons(p, |_| "Done");
    }

    fn machine(&self, p: &mut ChildSpawnerCommands, id: u32) {
        let Some(m) = self.site.machine(id) else { return };
        let (Some(spec), Some(now)) = (self.file.machine(&m.kind), self.file.level_of(m)) else { return };
        // a long name gets a smaller size, so it stays on one line
        let size = if spec.name.chars().count() > 12 { 46.0 } else { 64.0 };
        p.spawn(title(self.fonts, &spec.name, size, 1.0, 0.0, PAPER_TEXT));
        p.spawn(copy_text(self.fonts, &format!("Level {}", m.level), 22.0, MID_TEXT, 336.0, false, 4.0));
        p.spawn(copy_text(self.fonts, &spec.does, 22.0, BODY_TEXT, 336.0, false, 10.0));
        self.head(p, "Now");
        let state = match self.badge(id, &self.site.power(self.file)) {
            (t, c) if t.starts_with(['+', '\u{2212}']) => {
                ("Running".to_string(), if c == TEAL { c } else { PAPER_TEXT })
            }
            other => other,
        };
        self.line(p, "State", &state.0, state.1);
        let (word, n) = if now.makes > 0 { ("Makes power", now.makes) } else { ("Uses power", now.uses) };
        self.line(p, word, &n.to_string(), PAPER_TEXT);
        if !now.fuel.is_empty() {
            self.line(p, "Burns each raid", &list(&now.fuel, self.data), PAPER_TEXT);
        }
        let can = |needs: &Stock| vetf_sim::site::short(&self.stock, needs).is_empty();
        if !m.lit {
            self.head(p, "Fuel takes");
            self.price(p, &now.fuel);
            self.main_button(p, "Put fuel in", can(&now.fuel));
        } else if let Some(next) = spec.levels.get(m.level as usize) {
            self.head(p, &format!("Level {}", m.level + 1));
            let (word, n) = if next.makes > 0 { ("Makes power", next.makes) } else { ("Uses power", next.uses) };
            self.line(p, word, &n.to_string(), PAPER_TEXT);
            self.price(p, &next.needs);
            let high = m.level < self.site.level;
            if !high {
                let line = why(&No::Level(m.level + 1), self.data);
                p.spawn(copy_text(self.fonts, &line, 21.0, WARM, 336.0, false, 10.0));
            }
            self.main_button(p, "Upgrade", high && can(&next.needs));
        }
        let on = m.on;
        self.side_buttons(p, |a| match a {
            Act::Switch if on => "Switch off",
            Act::Switch => "Switch on",
            Act::Move => "Move",
            Act::TakeDown => "Take down",
            _ => "Done",
        });
    }

    fn shop(&self, p: &mut ChildSpawnerCommands) {
        p.spawn(title(self.fonts, "Build", 64.0, 1.0, 0.0, PAPER_TEXT));
        for (i, spec) in self.file.machines.iter().enumerate() {
            let l = &spec.levels[0];
            let focus = Focus::Nav(NavItem::ShipSide(i as u8));
            p.spawn(Node { flex_direction: FlexDirection::Column, margin: UiRect::top(px(16)), ..default() })
                .with_children(|c| {
                    c.spawn(text_button(
                        self.fonts,
                        &spec.name,
                        28.0,
                        PAPER_TEXT,
                        MenuAction::Ship(Act::Choose(i)),
                        focus,
                    ));
                    if self.site.level < spec.opens {
                        c.spawn(copy_text(
                            self.fonts,
                            &why(&No::Level(spec.opens), self.data),
                            20.0,
                            WARM,
                            336.0,
                            false,
                            2.0,
                        ));
                        return;
                    }
                    c.spawn(copy_text(self.fonts, &spec.does, 20.0, MID_TEXT, 336.0, false, 2.0));
                    let (word, n) = if l.makes > 0 { ("Makes power", l.makes) } else { ("Uses power", l.uses) };
                    self.line(c, word, &n.to_string(), PAPER_TEXT);
                    self.price(c, &first_price(spec));
                });
        }
        let back = self.file.machines.len() as u8;
        p.spawn(Node { margin: UiRect::top(px(20)), ..default() }).with_children(|b| {
            let focus = Focus::Nav(NavItem::ShipSide(back));
            b.spawn(text_button(self.fonts, "Back", 22.0, MID_TEXT, MenuAction::Ship(Act::Back), focus));
        });
    }

    fn placing(&self, p: &mut ChildSpawnerCommands) {
        let name = match self.view.mode {
            Mode::Place(i) => self.file.machines.get(i).map(|m| m.name.as_str()),
            Mode::Move(id) => self.site.machine(id).and_then(|m| self.file.machine(&m.kind)).map(|m| m.name.as_str()),
            _ => None,
        }
        .unwrap_or_default();
        let size = if name.chars().count() > 12 { 46.0 } else { 64.0 };
        p.spawn(title(self.fonts, name, size, 1.0, 0.0, PAPER_TEXT));
        let line = "Click the floor to put it there. R turns it, and the right mouse button goes back.";
        p.spawn(copy_text(self.fonts, line, 22.0, BODY_TEXT, 336.0, false, 10.0));
        if let Mode::Place(i) = self.view.mode
            && let Some(spec) = self.file.machines.get(i)
        {
            self.head(p, "It takes");
            self.price(p, &first_price(spec));
        }
        self.side_buttons(p, |a| if a == Act::Turn { "Turn" } else { "Back" });
    }
}

/// What building a machine takes: its price and its first fuel.
fn first_price(spec: &MachineSpec) -> Stock {
    let mut all = spec.levels[0].needs.clone();
    for (id, n) in &spec.levels[0].fuel {
        *all.entry(id.clone()).or_default() += n;
    }
    all
}

/// With a capital.
fn sentence(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------- pictures

/// A ship with something on it, for `--ui-sheet` (which has its own settings folder).
pub(super) fn sample(world: &mut World, mode: Mode, picked: Option<usize>) {
    let data = world.resource::<Data>().0.clone();
    let file = SiteFile::ship();
    let mut stash = Stash::default();
    let ids = stash.work(&data, |s, have| {
        for (id, n) in [("scrap", 200), ("machine_part", 6), ("control_core", 1)] {
            have.insert(id.into(), n);
        }
        let mut put = |kind: &str, at, turned| s.build(file, have, kind, at, turned).expect("the sample ship fits");
        let ids = [
            put("furnace", (1, -4), false),
            put("constructor", (1, 1), false),
            put("coil", (-1, -4), false),
            put("coil", (3, -1), true),
            put("furnace", (-4, 1), true),
            put("constructor", (-4, -3), true),
        ];
        let _ = s.switch(ids[4], false);
        have.insert("scrap".into(), 14);
        ids
    });
    world.insert_resource(stash);
    let mut s = world.resource_mut::<MenuState>();
    (s.half, s.open, s.page) = (Half::Extraction, false, Page::Ship);
    s.ship = View {
        mode,
        picked: picked.map(|i| ids.get(i).map_or(Pick::Jar, |id| Pick::Machine(*id))),
        square: Some((-1, 2)),
        ..default()
    };
    s.focus = Focus::Nav(NavItem::Ship);
}

#[cfg(test)]
#[path = "ship_tests.rs"]
mod tests;
