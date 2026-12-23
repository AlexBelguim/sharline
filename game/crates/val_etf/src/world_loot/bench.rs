//! The gun parts page (the mock `art/mocks/ui_premium_inventory/14_gun_parts.png`): one of the player's guns in the
//! middle with a line to each of its slots, and at the right what goes in the picked slot, the player's own first. It
//! opens over the inventory (its Gun parts tab, or a gun's right-click menu), between raids and in one.
//!
//! - A click on a part they have fits it ([`InvOp::Fit`]); on Nothing takes the part off ([`InvOp::TakeOff`]). The part
//!   under the cursor is on the pictured gun at once, and its numbers and its recoil stand beside the gun's.
//! - **Saved builds** are the gun presets (`gun_presets.ron`): Save names the parts on the gun, Change lists the saved
//!   ones, and a click on one fits what the player has of it.
//!
//! `bench_look.rs` draws it. The moves run where the inventory's do: the host's in a raid, the stash's between raids.

use super::bench_look::{self as look, BenchBody, NameField};
use super::look::{fill_words, gun_name, nice};
use super::screen::{InvUi, Mover, Paint, Source, cursor, rules_for};
use crate::config::Data;
use crate::hud_pieces::style::sentence;
use crate::loadout::{BUILD_NAME_MAX, GunPresetsFile, LoadoutsFile, ShowGun, clean_build_name, normalize_parts};
use crate::screens::{EscPress, EscSystems, Screen, ScreenRoot, Screens, screen_on_top};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};
use bevy::window::PrimaryWindow;
use vetf_net::ContainerView;
use vetf_sim::GameData;
use vetf_sim::data::{AttachmentCategory, AttachmentSpec};
use vetf_sim::inventory::raid::mag_capacity;
use vetf_sim::inventory::{InvOp, Item, ItemKind, MagState, Port, RaidInv, Uid, extender};

pub struct BenchPlugin;

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bench>()
            .add_systems(
                Update,
                (enter, name_field, mouse, build)
                    .chain()
                    .run_if(in_state(crate::AppState::InGame).or_else(in_state(crate::AppState::MainMenu))),
            )
            .add_systems(Update, look::leads.after(build).after(crate::loadout::pose_preview))
            .add_systems(Update, esc.in_set(EscSystems::Top).run_if(screen_on_top(Screen::GunParts)));
    }
}

/// What a click on the page does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hit {
    Slot(AttachmentCategory),
    /// A part (or a saved build) at the right.
    Row(usize),
    Forget(usize),
    /// Another gun they carry.
    Gun(Uid),
    Builds,
    Save,
    /// Back to the inventory.
    Close,
}

/// What the page was built from.
type Built = (u32, usize, Uid, AttachmentCategory, (Option<usize>, usize), (bool, bool), usize);

#[derive(Resource)]
pub(crate) struct Bench {
    /// The gun on the page.
    pub gun: Uid,
    pub slot: AttachmentCategory,
    pub hover: Option<usize>,
    /// The first row shown.
    pub top: usize,
    /// The right side lists the saved builds, and a name is being typed for a new one.
    pub list: bool,
    pub naming: bool,
    presets: Option<GunPresetsFile>,
    /// Goes up when the saved builds change.
    saved: usize,
    built: Option<Built>,
    pub(super) regions: Vec<(Rect, Hit)>,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            gun: 0,
            slot: AttachmentCategory::Optic,
            hover: None,
            top: 0,
            list: false,
            naming: false,
            presets: None,
            saved: 0,
            built: None,
            regions: Vec::new(),
        }
    }
}

impl Bench {
    /// Open the page on `gun`.
    pub fn open(&mut self, gun: Uid, screens: &mut Screens) {
        *self = Self { gun, ..default() };
        screens.push(Screen::GunParts);
    }

    /// A saved build is getting its name: the keys are its.
    pub fn naming(&self) -> bool {
        self.naming
    }

    fn turn_to(&mut self, slot: AttachmentCategory) {
        (self.slot, self.list, self.naming, self.top, self.hover) = (slot, false, false, 0, None);
    }

    /// Made-up saved builds, for the page's picture.
    pub fn sample_builds(&mut self, data: &GameData) {
        let mut f = GunPresetsFile::default();
        for (name, parts) in [
            ("LONG VIEW", ["optic_3x", "stock_tube_t3", "mag_30", "grip_t3"]),
            ("INDOORS", ["optic_reddot", "mako_stock_light", "mag_45", "grip_t1"]),
        ] {
            f.save_as(data, "ar7_mako", &parts.map(String::from), name);
        }
        self.presets = Some(f);
    }
}

// ---------------------------------------------------------------------------------------------- what goes on a gun

/// What a row does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pick {
    /// It is on the gun.
    On,
    /// The player has it: item `uid`.
    Have(Uid),
    /// Nothing in the slot.
    Off,
    /// They have none.
    Missing,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Row {
    pub part: Option<String>,
    pub name: String,
    pub say: String,
    /// Where it is, at the right.
    pub place: String,
    pub pick: Pick,
    /// What it looks like.
    pub item: Option<ItemKind>,
}

/// The gun on the page: its id, its parts (with its magazine's) and the magazine in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct OnGun {
    pub weapon: String,
    pub parts: Vec<String>,
    pub mag: Option<MagState>,
    pub loose: bool,
}

/// `T2 RAIL GRIP` as the page writes it: "Rail grip II". A calibre goes: it is on a gun that takes it.
pub(super) fn part_name(a: &AttachmentSpec) -> String {
    let name = a.display_name();
    let (tier, rest) = match name.split_once(' ') {
        Some(("T1", rest)) => (" I", rest),
        Some(("T2", rest)) => (" II", rest),
        Some(("T3", rest)) => (" III", rest),
        _ => ("", name),
    };
    let mut words: Vec<&str> = rest.split_whitespace().collect();
    let calibre = |w: &&str| w.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if words.len() > 1 && words.last().is_some_and(calibre) {
        words.pop();
    }
    let rest = words.join(" ").replace(" STANAG", "");
    let rest = match rest.strip_suffix("-RND") {
        Some(n) => format!("{n} rounds"),
        None => rest.replace("-RND", " round").replace("-SHELL", " shell"),
    };
    format!("{}{tier}", nice(&rest))
}

/// A slot by name, and where it is.
pub(super) fn slot_words(cat: AttachmentCategory) -> (&'static str, &'static str) {
    match cat {
        AttachmentCategory::Optic => ("Sight", "Goes on top."),
        AttachmentCategory::Stock => ("Stock", "Goes against the shoulder."),
        AttachmentCategory::Mag => ("Magazine", "Goes in the gun."),
        AttachmentCategory::Under => ("Grip", "Goes under the barrel."),
        AttachmentCategory::Side => ("Side rail", "Goes on the side."),
        AttachmentCategory::Muzzle => ("Muzzle", "Goes on the end of the barrel."),
    }
}

/// Gun `uid`, if the player has it.
pub(super) fn on_gun(data: &GameData, inv: &RaidInv, uid: Uid) -> Option<OnGun> {
    let ItemKind::Gun { weapon, parts, mag } = &inv.item(uid)?.kind else { return None };
    let port = Port::GUNS.iter().position(|p| inv.port(*p).is_some_and(|i| i.uid == uid));
    let pocket = port.and_then(|g| inv.pouches.get(inv.loaded[g]? as usize)?.as_ref());
    let mag = match pocket.map(|i| &i.kind) {
        Some(ItemKind::Mag(m)) if !inv.loose_rounds => Some(m.clone()),
        _ => mag.clone(),
    };
    let mut parts = parts.clone();
    let own = |p: &String| data.attachment(p).is_some_and(|a| a.cat == AttachmentCategory::Mag);
    if !parts.iter().any(own) {
        parts.extend(mag.as_ref().map(|m| m.part.clone()));
    }
    Some(OnGun { weapon: weapon.clone(), parts, mag, loose: inv.loose_rounds })
}

impl OnGun {
    pub fn part<'a>(&self, data: &'a GameData, cat: AttachmentCategory) -> Option<&'a AttachmentSpec> {
        self.parts.iter().filter_map(|p| data.attachment(p)).find(|a| a.cat == cat)
    }

    /// Everything that goes in slot `cat`.
    fn fits<'a>(&self, data: &'a GameData, cat: AttachmentCategory) -> Vec<&'a AttachmentSpec> {
        if cat == AttachmentCategory::Mag && self.loose {
            let all = data.attachments.attachments.iter().filter(|a| a.extender.is_some());
            return all.filter(|_| extender::takes(data, &self.weapon)).collect();
        }
        crate::loadout::parts_for(data, &self.weapon, cat)
    }

    /// The slots this gun has.
    pub fn slots(&self, data: &GameData) -> Vec<AttachmentCategory> {
        AttachmentCategory::ALL.into_iter().filter(|c| !self.fits(data, *c).is_empty()).collect()
    }

    /// The parts with `row`'s in slot `cat`.
    pub fn with(&self, data: &GameData, cat: AttachmentCategory, row: &Row) -> Vec<String> {
        let mut v: Vec<String> =
            self.parts.iter().filter(|p| data.attachment(p).is_none_or(|a| a.cat != cat)).cloned().collect();
        v.extend(row.part.clone());
        v
    }

    /// The parts as a saved build has them.
    pub fn build(&self, data: &GameData) -> Vec<String> {
        normalize_parts(data, &self.weapon, Some(&self.parts))
    }
}

/// The parts for slot `cat` of gun `uid`: the one on it, the player's own, then nothing, then the ones they have yet to
/// find. A magazine is told apart by how full it is, too (a word, never a count).
pub(super) fn rows(
    data: &GameData,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    stash: bool,
    uid: Uid,
    cat: AttachmentCategory,
) -> Vec<Row> {
    let Some(gun) = on_gun(data, inv, uid) else { return Vec::new() };
    let fits = gun.fits(data, cat);
    let say = |a: &AttachmentSpec, mag: Option<&MagState>| {
        let blurb = a.blurb.replace(['{', '}'], "");
        match mag {
            Some(m) => format!("{}. {blurb}", fill_words(m.rounds, mag_capacity(data, &m.part))),
            None => blurb,
        }
    };
    let mut out = Vec::new();
    let now = gun.part(data, cat);
    if let Some(a) = now {
        let mag = gun.mag.as_ref().filter(|m| m.part == a.id);
        out.push(Row {
            part: Some(a.id.clone()),
            name: part_name(a),
            say: say(a, mag),
            place: "On this gun".into(),
            pick: Pick::On,
            item: Some(mag.map_or_else(|| ItemKind::Part(a.id.clone()), |m| ItemKind::Mag(m.clone()))),
        });
    }
    // Their own: on them (not in another gun), and in the open box as far as it is searched.
    let taken: Vec<Uid> = (0..inv.pouches.len())
        .filter(|k| inv.loaded_in(*k as u8).is_some())
        .filter_map(|k| inv.pouches[k].as_ref().map(|i| i.uid))
        .collect();
    let mine = inv.items().into_iter().map(|(_, i)| (i, true)).filter(|(i, _)| !taken.contains(&i.uid));
    let theirs = open.into_iter().flat_map(|o| o.grid.items.iter().filter(|p| o.seen.contains(&p.item.uid)));
    let all: Vec<(&Item, bool)> = mine.chain(theirs.map(|p| (&p.item, false))).collect();
    for a in &fits {
        // (what is the same to the eye is one row)
        let mut found: Vec<(ItemKind, String, Uid, usize, usize)> = Vec::new();
        for (item, on_them) in &all {
            let words = match &item.kind {
                ItemKind::Part(id) if *id == a.id => say(a, None),
                ItemKind::Mag(m) if m.part == a.id && !gun.loose => say(a, Some(m)),
                _ => continue,
            };
            let ammo = |k: &ItemKind| if let ItemKind::Mag(m) = k { Some(m.ammo) } else { None };
            let k = found.iter().position(|f| f.1 == words && ammo(&f.0) == ammo(&item.kind)).unwrap_or_else(|| {
                found.push((item.kind.clone(), words, item.uid, 0, 0));
                found.len() - 1
            });
            *(if *on_them { &mut found[k].3 } else { &mut found[k].4 }) += 1;
        }
        for (kind, say, uid, on_them, there) in found {
            let there = (there > 0).then(|| format!("{there} in {}", if stash { "stash" } else { "the box" }));
            let on_them = (on_them > 0).then(|| format!("{on_them} on you"));
            out.push(Row {
                part: Some(a.id.clone()),
                name: part_name(a),
                say,
                place: on_them.into_iter().chain(there).collect::<Vec<_>>().join(", "),
                pick: Pick::Have(uid),
                item: Some(kind),
            });
        }
    }
    if cat != AttachmentCategory::Mag && data.part_optional(&gun.weapon, cat) {
        out.push(Row {
            part: None,
            name: "Nothing".into(),
            say: match cat {
                AttachmentCategory::Optic => "Aim with the sights on the gun.",
                AttachmentCategory::Muzzle => "Leave the barrel bare.",
                _ => "Leave the rail empty.",
            }
            .into(),
            place: if now.is_none() { "Now".into() } else { String::new() },
            pick: if now.is_none() { Pick::On } else { Pick::Off },
            item: None,
        });
    }
    for a in fits {
        if !out.iter().any(|r| r.part.as_deref() == Some(&a.id)) {
            out.push(Row {
                part: Some(a.id.clone()),
                name: part_name(a),
                say: say(a, None),
                place: "Not found yet".into(),
                pick: Pick::Missing,
                item: Some(ItemKind::Part(a.id.clone())),
            });
        }
    }
    out
}

/// The moves that put the saved build `parts` on gun `uid`, and the parts of it the player does not have.
pub(super) fn dress(
    data: &GameData,
    inv: &RaidInv,
    open: Option<&ContainerView>,
    stash: bool,
    uid: Uid,
    parts: &[String],
) -> (Vec<InvOp>, Vec<String>) {
    let (mut ops, mut missing) = (Vec::new(), Vec::new());
    let Some(gun) = on_gun(data, inv, uid) else { return (ops, missing) };
    for cat in gun.slots(data) {
        let want = parts.iter().filter_map(|p| data.attachment(p)).find(|a| a.cat == cat);
        let rows = rows(data, inv, open, stash, uid, cat);
        let same: Vec<&Row> = rows.iter().filter(|r| r.part.as_deref() == want.map(|a| a.id.as_str())).collect();
        if same.iter().any(|r| r.pick == Pick::On) {
            continue;
        }
        match (want, same.iter().find(|r| r.pick != Pick::Missing).map(|r| r.pick)) {
            (_, Some(Pick::Have(part))) => ops.push(InvOp::Fit { part, gun: uid }),
            (None, Some(Pick::Off)) => ops.push(InvOp::TakeOff { gun: uid, cat, away: stash }),
            // (with loose rounds a build's magazine is no part)
            (Some(_), None) if same.is_empty() => {}
            (Some(a), _) => missing.push(part_name(a)),
            _ => {}
        }
    }
    (ops, missing)
}

/// "First gun", "Sidearm", or where else the gun is.
pub(super) fn gun_place(inv: &RaidInv, uid: Uid) -> &'static str {
    match Port::GUNS.into_iter().find(|p| inv.port(*p).is_some_and(|i| i.uid == uid)) {
        Some(Port::Primary) => "First gun",
        Some(Port::Primary2) => "Second gun",
        Some(_) => "Sidearm",
        None => "Packed away",
    }
}

/// The guns the player has on them, in their slots first.
pub(super) fn guns(inv: &RaidInv) -> Vec<Uid> {
    inv.items().iter().filter(|(_, i)| matches!(i.kind, ItemKind::Gun { .. })).map(|(_, i)| i.uid).collect()
}

// ---------------------------------------------------------------------------------------------- the page

/// The page's state follows the stack, and the preview shows this gun while it is up. Under it the inventory hides.
#[allow(clippy::too_many_arguments)]
fn enter(
    cli: Option<Res<crate::config::Cli>>,
    data: Res<Data>,
    from: Source,
    mut screens: ResMut<Screens>,
    mut bench: ResMut<Bench>,
    mut show: ResMut<ShowGun>,
    mut roots: Query<(&ScreenRoot, &mut Node)>,
) {
    let up = screens.contains(Screen::GunParts);
    // It lives over the inventory, and on a gun they have.
    let gun = from.inventory().and_then(|i| on_gun(&data, &i.inv, bench.gun));
    if up && (!screens.contains(Screen::Inventory) || gun.is_none()) {
        screens.remove(Screen::GunParts);
    }
    let up = up && screens.contains(Screen::GunParts);
    for (r, mut n) in &mut roots {
        if r.0 == Screen::Inventory {
            let d = if up { Display::None } else { Display::Flex };
            if n.display != d {
                n.display = d;
            }
        }
    }
    let Some(gun) = gun.filter(|_| up) else {
        if bench.built.is_some() {
            bench.built = None;
        }
        if show.0.is_some() {
            show.0 = None;
        }
        return;
    };
    if bench.presets.is_none() {
        let automated = cli.is_some_and(|c| c.automated());
        bench.presets = Some(if automated {
            GunPresetsFile::default()
        } else {
            GunPresetsFile::load(&data, &LoadoutsFile::load(&data, crate::config::DEFAULT_AGENT))
        });
    }
    let slots = gun.slots(&data);
    if !slots.contains(&bench.slot)
        && let Some(first) = slots.first()
    {
        bench.turn_to(*first);
    }
    let parts = match (from.inventory(), bench.hover) {
        (Some(i), Some(k)) if !bench.list => {
            rows(&data, &i.inv, i.open.as_ref(), from.packing.on, bench.gun, bench.slot)
                .get(k)
                .map_or_else(|| gun.parts.clone(), |r| gun.with(&data, bench.slot, r))
        }
        (_, Some(k)) => {
            let builds = bench.presets.as_ref().and_then(|f| f.for_gun(&gun.weapon).nth(k));
            builds.map_or_else(|| gun.parts.clone(), |(_, b)| b.parts.clone())
        }
        _ => gun.parts.clone(),
    };
    let want = Some((gun.weapon, parts));
    if show.0 != want {
        show.0 = want;
    }
}

/// The name being typed for a new build: Enter saves it.
fn name_field(
    mut fields: Query<(Entity, &mut EditableText), With<NameField>>,
    mut focus: ResMut<InputFocus>,
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<Data>,
    from: Source,
    cli: Option<Res<crate::config::Cli>>,
    mut bench: ResMut<Bench>,
    mut filled: Local<Option<Entity>>,
) {
    let Some((e, mut field)) = fields.iter_mut().next() else {
        if filled.take().is_some_and(|e| focus.get() == Some(e)) {
            focus.clear();
        }
        return;
    };
    let Some(gun) = from.inventory().and_then(|i| on_gun(&data, &i.inv, bench.gun)) else { return };
    if focus.get() != Some(e) {
        focus.set(e, FocusCause::Navigated);
    }
    if *filled != Some(e) {
        *filled = Some(e);
        let name = bench.presets.as_ref().map_or_else(String::new, |f| f.next_name(&gun.weapon));
        field.editor_mut().set_text(&sentence(&name));
        field.queue_edit(TextEdit::TextEnd(false));
    }
    if keys.just_pressed(KeyCode::Enter) {
        let name = clean_build_name(&field.value().to_string());
        let parts = gun.build(&data);
        if let Some(f) = bench.presets.as_mut()
            && f.save_as(&data, &gun.weapon, &parts, &name).is_some()
        {
            keep(f, cli.as_deref());
            bench.saved += 1;
        }
        (bench.naming, bench.list) = (false, true);
    }
}

fn keep(f: &GunPresetsFile, cli: Option<&crate::config::Cli>) {
    if !cli.is_some_and(|c| c.automated())
        && let Err(e) = f.save()
    {
        warn!("cannot save the gun builds: {e}");
    }
}

/// Esc leaves the name, then the saved builds, then the page.
fn esc(mut press: ResMut<EscPress>, mut bench: ResMut<Bench>) {
    if (bench.naming || bench.list) && press.take() {
        if !std::mem::take(&mut bench.naming) {
            bench.list = false;
        }
        (bench.top, bench.hover) = (0, None);
    }
}

#[allow(clippy::too_many_arguments)]
fn mouse(
    mut screens: ResMut<Screens>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    buttons: Res<ButtonInput<MouseButton>>,
    data: Res<Data>,
    from: Source,
    mut ui: ResMut<InvUi>,
    mut bench: ResMut<Bench>,
    mut mover: Mover,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
) {
    let turned: f32 = wheel.read().map(|w| w.y).sum();
    if screens.top() != Some(Screen::GunParts) {
        return;
    }
    let (Some(mine), Some(pos)) = (from.inventory(), cursor(&windows, scale.0)) else { return };
    let (inv, open, stash) = (&mine.inv, mine.open.as_ref(), from.packing.on);
    let Some(gun) = on_gun(&data, inv, bench.gun) else { return };
    let hit = bench.regions.iter().rev().find(|(r, _)| r.contains(pos)).map(|(_, h)| *h);
    let builds: Vec<(usize, Vec<String>)> = bench
        .presets
        .as_ref()
        .map_or_else(Vec::new, |f| f.for_gun(&gun.weapon).map(|(i, b)| (i, b.parts.clone())).collect());
    let rows = if bench.list { Vec::new() } else { rows(&data, inv, open, stash, bench.gun, bench.slot) };
    let count = if bench.list { builds.len() } else { rows.len() };
    if turned != 0.0 && pos.x >= look::LIST_X && !bench.naming {
        let last = count.saturating_sub(look::shown(bench.list));
        bench.top = if turned > 0.0 { bench.top.saturating_sub(1) } else { (bench.top + 1).min(last) };
    }
    let hover = match hit {
        Some(Hit::Row(k) | Hit::Forget(k)) if !bench.naming => Some(k),
        _ => None,
    };
    if bench.hover != hover {
        bench.hover = hover;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let (frame, mode, raid) = from.who();
    let rules = rules_for(&data, &frame, mode, raid);
    match hit {
        Some(Hit::Slot(s)) => bench.turn_to(s),
        Some(Hit::Gun(g)) => {
            bench.gun = g;
            let slot = bench.slot;
            bench.turn_to(slot);
        }
        Some(Hit::Close) => {
            screens.remove(Screen::GunParts);
        }
        Some(Hit::Builds) => {
            (bench.list, bench.naming, bench.top, bench.hover) = (!bench.list, false, 0, None);
        }
        Some(Hit::Save) => (bench.list, bench.naming, bench.top, bench.hover) = (true, true, 0, None),
        Some(Hit::Forget(k)) => {
            if let (Some((i, _)), Some(f)) = (builds.get(k), bench.presets.as_mut()) {
                f.delete(*i);
                keep(f, Some(&mover.cli));
                bench.saved += 1;
                bench.top = 0;
            }
        }
        Some(Hit::Row(k)) if bench.list => {
            let Some((_, parts)) = builds.get(k) else { return };
            let (ops, missing) = dress(&data, inv, open, stash, bench.gun, parts);
            for op in ops {
                mover.run(&mut ui, stash, op, &rules);
            }
            if let Some(first) = missing.first() {
                let more = if missing.len() > 1 { format!(" and {} more", missing.len() - 1) } else { String::new() };
                ui.flash = Some((format!("You do not have: {first}{more}"), 3.0));
            }
        }
        Some(Hit::Row(k)) => {
            let op = match rows.get(k).map(|r| r.pick) {
                Some(Pick::Have(part)) => InvOp::Fit { part, gun: bench.gun },
                Some(Pick::Off) => InvOp::TakeOff { gun: bench.gun, cat: bench.slot, away: stash },
                _ => return,
            };
            mover.run(&mut ui, stash, op, &rules);
        }
        None => {}
    }
}

/// Builds the page when it opens and again whenever what it shows changes.
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    time: Res<Time>,
    screens: Res<Screens>,
    paint: Paint,
    from: Source,
    roots: Query<&ScreenRoot>,
    bodies: Query<Entity, With<BenchBody>>,
    mut flash: Query<&mut Text, With<look::Flash>>,
    mut ui: ResMut<InvUi>,
    mut bench: ResMut<Bench>,
) {
    if screens.top() != Some(Screen::GunParts) {
        return;
    }
    let (Some(fonts), Some(mine)) = (paint.fonts.as_deref(), from.inventory()) else { return };
    if !roots.iter().any(|r| r.0 == Screen::GunParts) {
        look::root(&mut commands, fonts, if from.packing.on { 105 + 10 * screens.iter().count() as i32 } else { 45 });
        bench.built = None;
        return;
    }
    // What the host (or the stash) said to the last move.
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
    let seen = mine.open.as_ref().map_or(0, |o| o.seen.len() + 1000 * o.grid.items.len());
    let key: Built =
        (mine.inv.rev, seen, bench.gun, bench.slot, (bench.hover, bench.top), (bench.list, bench.naming), bench.saved);
    if bench.built == Some(key) {
        return;
    }
    let Some(gun) = on_gun(&paint.data, &mine.inv, bench.gun) else { return };
    let own = GunPresetsFile::default();
    let presets = bench.presets.as_ref().unwrap_or(&own);
    let stash = from.packing.on;
    let open = mine.open.as_ref();
    let builds: Vec<look::Build> = presets
        .for_gun(&gun.weapon)
        .map(|(i, b)| look::Build {
            name: sentence(&b.name),
            on: presets.matching(&paint.data, &gun.weapon, &gun.parts) == Some(i),
            missing: dress(&paint.data, &mine.inv, open, stash, bench.gun, &b.parts).1.len(),
            parts: b.parts.clone(),
        })
        .collect();
    let view = look::Page {
        data: &paint.data,
        inv: &mine.inv,
        gun: &gun,
        uid: bench.gun,
        name: gun_name(&paint.data, &gun.weapon),
        slot: bench.slot,
        rows: rows(&paint.data, &mine.inv, open, stash, bench.gun, bench.slot),
        hover: bench.hover,
        top: bench.top,
        builds,
        list: bench.list,
        naming: bench.naming,
        name_max: BUILD_NAME_MAX,
    };
    for e in &bodies {
        let mut regions = Vec::new();
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            look::build(p, &paint.builder(fonts), &view, &mut regions);
        });
        bench.regions = regions;
        bench.built = Some(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::inventory::UidGen;

    /// A made-up robot between raids: the Mako in hand, a few parts in the stash.
    fn packed() -> (GameData, crate::stash::Stash) {
        let d = GameData::embedded();
        let s = crate::stash::sample(&d, true);
        (d, s)
    }

    fn view(d: &GameData, s: &crate::stash::Stash) -> (RaidInv, ContainerView) {
        let mut p = super::super::screen::Packing::default();
        p.read(s, d);
        let k = p.kit.unwrap();
        (k.inv, k.open.unwrap())
    }

    fn row<'a>(rows: &'a [Row], part: &str) -> &'a Row {
        rows.iter().find(|r| r.part.as_deref() == Some(part)).unwrap_or_else(|| panic!("no {part}: {rows:?}"))
    }

    #[test]
    fn parts_read_as_words() {
        let d = GameData::embedded();
        let name = |id: &str| part_name(d.attachment(id).unwrap());
        for (id, want) in [
            ("grip_t2", "Rail grip II"),
            ("comp_556_t3", "Compensator III"),
            ("supp_556", "Suppressor"),
            ("mag_30", "30 rounds"),
            ("mag_drum60", "60 round drum"),
            ("bison_tube_6", "6 shell tube"),
            ("optic_3x", "3× scope"),
            ("optic_holo", "Holo"),
        ] {
            assert_eq!(name(id), want);
        }
    }

    /// What is on the gun first, then the player's own, then nothing, then what they have yet to find; a click on their
    /// own fits it and the old part goes to the stash, and nothing is lost or made.
    #[test]
    fn the_players_own_parts_come_first_and_fit() {
        use AttachmentCategory::{Mag, Muzzle, Optic};
        let (d, mut s) = packed();
        let slots = d.rules.weapon_slots.extraction;
        let rules = vetf_sim::inventory::raid::Rules {
            data: &d,
            frame: d.frame("android"),
            primary2: slots.primary2,
            sidearm: slots.sidearm,
            loose: false,
        };
        let (inv, open) = view(&d, &s);
        let gun = inv.port(Port::Primary).unwrap().uid;
        let optics = rows(&d, &inv, Some(&open), true, gun, Optic);
        assert_eq!((optics[0].part.as_deref(), optics[0].pick), (Some("optic_holo"), Pick::On));
        let rank = |r: &Row| match r.pick {
            Pick::On => 0,
            Pick::Have(_) => 1,
            Pick::Off => 2,
            Pick::Missing => 3,
        };
        assert!(optics.windows(2).all(|w| rank(&w[0]) <= rank(&w[1])), "{optics:?}");
        assert!(optics.iter().all(|r| r.pick != Pick::Off), "the Mako always has a sight");
        let red = row(&optics, "optic_reddot");
        assert!(red.place.contains("in stash"), "{red:?}");
        assert_eq!(row(&optics, "optic_3x").pick, Pick::Missing);
        let Pick::Have(part) = red.pick else { panic!("{red:?}") };
        s.apply(InvOp::Fit { part, gun }, &rules).unwrap();
        let supp = rows(&d, &inv, Some(&open), true, gun, Muzzle);
        let Pick::Have(part) = row(&supp, "supp_556").pick else { panic!("{supp:?}") };
        s.apply(InvOp::Fit { part, gun }, &rules).unwrap();
        let (inv, open) = view(&d, &s);
        let on = on_gun(&d, &inv, gun).unwrap();
        assert!(on.part(&d, Optic).unwrap().id == "optic_reddot" && on.part(&d, Muzzle).unwrap().id == "supp_556");
        assert!(on.part(&d, Mag).unwrap().id == "mag_30", "the loaded magazine's: {on:?}");
        // The saved build puts the holo back and takes the suppressor off; a scope they never found is told.
        let want = ["optic_holo", "mako_stock_standard", "mag_30"].map(String::from);
        let (ops, missing) = dress(&d, &inv, Some(&open), true, gun, &want);
        assert_eq!((ops.len(), missing.len()), (2, 0), "{ops:?} {missing:?}");
        for op in ops {
            s.apply(op, &rules).unwrap();
        }
        let (inv, open) = view(&d, &s);
        let on = on_gun(&d, &inv, gun).unwrap();
        assert_eq!(on.build(&d), normalize_parts(&d, "ar7_mako", Some(&want)));
        assert!(row(&rows(&d, &inv, Some(&open), true, gun, Muzzle), "supp_556").place.contains("in stash"));
        let (ops, missing) = dress(&d, &inv, Some(&open), true, gun, &["optic_3x", "mag_30"].map(String::from));
        assert_eq!((ops.len(), missing), (0, vec!["3× scope".to_string()]));
    }

    /// An unsearched part in a box is not given away.
    #[test]
    fn a_box_shows_only_what_is_searched() {
        let d = GameData::embedded();
        let mut uids = UidGen(1);
        let mut inv = RaidInv::new(&d.inventory, (1, 2));
        let parts = vetf_sim::inventory::default_parts(&d, "ar7_mako");
        let kind = ItemKind::Gun { weapon: "ar7_mako".into(), parts, mag: None };
        inv.ports[Port::Primary.index()] = Some(Item::new(uids.fresh(), kind));
        let gun = inv.port(Port::Primary).unwrap().uid;
        let (_, mut open) = view(&d, &crate::stash::sample(&d, true));
        let find = |open: &ContainerView| {
            row(&rows(&d, &inv, Some(open), false, gun, AttachmentCategory::Optic), "optic_reddot").pick
        };
        assert!(matches!(find(&open), Pick::Have(_)));
        open.seen.clear();
        assert_eq!(find(&open), Pick::Missing);
    }

    /// No words on the page count rounds left.
    #[test]
    fn magazines_read_as_estimates() {
        let (d, s) = packed();
        let (inv, open) = view(&d, &s);
        let gun = inv.port(Port::Primary).unwrap().uid;
        for r in rows(&d, &inv, Some(&open), true, gun, AttachmentCategory::Mag) {
            let said = r.say.split('.').next().unwrap();
            assert!(r.pick == Pick::Missing || !said.chars().any(|c| c.is_ascii_digit()), "{r:?}");
        }
    }
}
