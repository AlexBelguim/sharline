//! How the gun parts page looks (the mock `art/mocks/ui_premium_inventory/gun_parts.html`). `bench.rs` runs it.
//!
//! The gun itself is the loadout's 3D preview (`loadout::gun_preview`) in a box of its own; the page's words and boxes
//! are built over it, and the lines from the slots to the gun follow it as it turns ([`leads`]).

use super::bench::{Bench, Hit, OnGun, Pick, Row, gun_place, guns, part_name, slot_words};
use super::look::{Builder, LINE, PICKED, WELL, at, big, fill, gun_name, width, words};
use crate::hud_pieces::style::{MID, PAPER, SIGNAL};
use crate::loadout::{GunPreview, PreviewViewport, WeaponStats, recoil_shape, weapon_stats};
use crate::screens::{Screen, ScreenRoot};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui::{ColorStop, LinearGradient, RelativeCursorPosition};
use vetf_sim::GameData;
use vetf_sim::data::{AttachmentCategory, AttachmentSpec};
use vetf_sim::inventory::{Item, ItemKind, RaidInv, Uid};

const LEFT: f32 = 48.0;
/// The parts at the right.
pub(super) const LIST_X: f32 = 1264.0;
const LIST_W: f32 = 608.0;
const LIST_TOP: f32 = 180.0;
const ROW_H: f32 = 104.0;
const ROW_STEP: f32 = 114.0;
/// The box the gun turns in.
const GUN: Rect = Rect { min: Vec2::new(24.0, 292.0), max: Vec2::new(1196.0, 768.0) };
/// The slots' boxes.
const SLOT: Vec2 = Vec2::new(224.0, 72.0);
const STATS_Y: f32 = 872.0;

const BETTER: Color = Color::srgb(0.561, 0.890, 0.675);
const WORSE: Color = Color::srgb(1.0, 0.690, 0.541);

/// How many rows show.
pub(super) fn shown(list: bool) -> usize {
    // (the name being typed takes the first row's place)
    if list { 6 } else { 7 }
}

/// Built again whenever what it shows changes.
#[derive(Component)]
pub(super) struct BenchBody;

/// The new build's name.
#[derive(Component)]
pub(super) struct NameField;

#[derive(Component)]
pub(super) struct Flash;

/// The line from a slot's box to the gun (`dot`: the point it ends in).
#[derive(Component)]
pub(super) struct Lead {
    slot: AttachmentCategory,
    from: Vec2,
    dot: bool,
}

pub(super) struct Build {
    pub name: String,
    pub on: bool,
    pub missing: usize,
    pub parts: Vec<String>,
}

pub(super) struct Page<'a> {
    pub data: &'a GameData,
    pub inv: &'a RaidInv,
    pub gun: &'a OnGun,
    pub uid: Uid,
    pub name: String,
    pub slot: AttachmentCategory,
    pub rows: Vec<Row>,
    pub hover: Option<usize>,
    pub top: usize,
    pub builds: Vec<Build>,
    pub list: bool,
    pub naming: bool,
    pub name_max: usize,
}

/// Where a slot's box is, and where its line leaves it.
fn slot_box(cat: AttachmentCategory) -> (Vec2, Vec2) {
    let (x, y) = match cat {
        AttachmentCategory::Stock => (48.0, 206.0),
        AttachmentCategory::Optic => (412.0, 206.0),
        AttachmentCategory::Side => (690.0, 206.0),
        AttachmentCategory::Muzzle => (948.0, 206.0),
        AttachmentCategory::Mag => (455.0, 780.0),
        AttachmentCategory::Under => (717.0, 780.0),
    };
    let from = Vec2::new(x + SLOT.x * 0.47, if y > 500.0 { y } else { y + SLOT.y });
    (Vec2::new(x, y), from)
}

pub(super) fn root(commands: &mut Commands, fonts: &UiFonts, z: i32) {
    let (a, b) = (Color::srgb(0.082, 0.141, 0.278), Color::srgb(0.047, 0.078, 0.141));
    let shade = LinearGradient::to_bottom(vec![
        ColorStop::new(a.with_alpha(0.985), percent(0)),
        ColorStop::new(b.with_alpha(0.99), percent(100)),
    ]);
    let full = || at(0.0, 0.0, REF_WIDTH, REF_HEIGHT);
    commands
        .spawn((
            ScreenRoot(Screen::GunParts),
            GlobalZIndex(z),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundGradient::from(shade),
            Pickable::IGNORE,
        ))
        .with_children(|r| {
            r.spawn((
                Node { width: px(REF_WIDTH), height: px(REF_HEIGHT), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|f| {
                let size = GUN.size();
                f.spawn((
                    PreviewViewport,
                    RelativeCursorPosition::default(),
                    at(GUN.min.x, GUN.min.y, size.x, size.y),
                    Pickable::IGNORE,
                ));
                f.spawn((full(), Pickable::IGNORE)).with_children(|l| {
                    for slot in AttachmentCategory::ALL {
                        let from = slot_box(slot).1;
                        for dot in [false, true] {
                            l.spawn((
                                Lead { slot, from, dot },
                                Node {
                                    border_radius: if dot { BorderRadius::MAX } else { BorderRadius::ZERO },
                                    ..at(0.0, 0.0, 0.0, 0.0)
                                },
                                BackgroundColor(PAPER),
                                UiTransform::default(),
                                Visibility::Hidden,
                                Pickable::IGNORE,
                            ));
                        }
                    }
                });
                f.spawn((full(), BenchBody, Pickable::IGNORE));
                f.spawn((words(fonts, LIST_X + 168.0, 1002.0, "", 19.0, SIGNAL), Flash));
            });
        });
}

/// A stretch from `a` to `b`, `thick` px wide.
fn stretch(a: Vec2, b: Vec2, thick: f32) -> (Node, UiTransform) {
    let (mid, d) = ((a + b) / 2.0, b - a);
    let long = d.length();
    let node = at(mid.x - long / 2.0, mid.y - thick / 2.0, long, thick);
    (node, UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x))))
}

/// Keeps the lines on the gun as it turns.
pub(super) fn leads(
    bench: Res<Bench>,
    preview: Option<Res<GunPreview>>,
    mut q: Query<(&Lead, &mut Node, &mut UiTransform, &mut Visibility, &mut BackgroundColor)>,
) {
    for (lead, mut node, mut turn, mut vis, mut color) in &mut q {
        let has = bench.regions.iter().any(|(_, h)| *h == Hit::Slot(lead.slot));
        let to = preview.as_ref().filter(|p| has && p.live()).and_then(|p| p.spot(lead.slot));
        let Some(to) = to.map(|s| GUN.min + s) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let on = !bench.list && bench.slot == lead.slot;
        let (n, t) = if lead.dot {
            let d = if on { 12.0 } else { 8.0 };
            let round = BorderRadius::MAX;
            (Node { border_radius: round, ..at(to.x - d / 2.0, to.y - d / 2.0, d, d) }, UiTransform::default())
        } else {
            stretch(lead.from, to, if on { 2.0 } else { 1.5 })
        };
        node.set_if_neq(n);
        turn.set_if_neq(t);
        color.set_if_neq(BackgroundColor(if on || lead.dot { PAPER } else { PAPER.with_alpha(0.5) }));
        vis.set_if_neq(Visibility::Inherited);
    }
}

// ---------------------------------------------------------------------------------------------- numbers

/// What a build does to the gun, in words: the change in percent and which way it goes.
pub(super) fn change(ratio: f32, less: &str, more: &str) -> String {
    let p = ((ratio - 1.0) * 100.0).round() as i32;
    match p {
        0 => "The same".into(),
        p if p < 0 => format!("{}% {less}", -p),
        p => format!("{p}% {more}"),
    }
}

/// The page's four numbers of a build against the plain gun (less is better in all of them).
fn numbers(s: &WeaponStats, plain: &WeaponStats) -> [f32; 4] {
    let r = |a: f32, b: f32| if b > 0.0 { a / b } else { 1.0 };
    [
        r(s.recoil_v, plain.recoil_v),
        r(s.recoil_h, plain.recoil_h),
        r(s.ads_s, plain.ads_s),
        r(s.hip_spread, plain.hip_spread),
    ]
}

const NUMBERS: [(&str, &str, &str); 4] = [
    ("Climb", "less", "more"),
    ("Sweep", "less", "more"),
    ("Raising the sight", "faster", "slower"),
    ("Spread from the hip", "less", "more"),
];

fn stats(data: &GameData, weapon: &str, parts: &[String]) -> Option<WeaponStats> {
    let parts: Vec<&AttachmentSpec> = parts.iter().filter_map(|p| data.attachment(p)).collect();
    Some(weapon_stats(data, data.weapon(weapon)?, &parts))
}

// ---------------------------------------------------------------------------------------------- the page

/// Text that wraps in `w` px, two lines of it.
fn para(fonts: &UiFonts, x: f32, y: f32, w: f32, s: &str, color: Color) -> impl Bundle {
    (
        fonts.text_line(s, Face::Body, 500, 17.0, color, 0.0, bevy::text::LineHeight::Px(23.0)),
        Node { overflow: Overflow::clip(), ..at(x, y, w, 47.0) },
        Pickable::IGNORE,
    )
}

/// Text that ends at `x`.
fn upto(fonts: &UiFonts, x: f32, y: f32, s: &str, size: f32, color: Color) -> impl Bundle {
    (
        Node { justify_content: JustifyContent::End, ..at(x - 700.0, y, 700.0, size * 1.5) },
        Pickable::IGNORE,
        children![(fonts.text(s, Face::Body, 600, size, color, 0.0), TextLayout::no_wrap(), Pickable::IGNORE)],
    )
}

fn boxed(x: f32, y: f32, w: f32, h: f32, color: Color, on: bool) -> impl Bundle {
    let (line, thick) = if on { (PAPER, 2.0) } else { (LINE, 1.0) };
    (
        Node { border: UiRect::all(px(thick)), ..at(x, y, w, h) },
        BackgroundColor(color),
        BorderColor::all(line),
        Pickable::IGNORE,
    )
}

/// A part's picture in a box, faint when they do not have it.
fn art(p: &mut ChildSpawnerCommands, b: &Builder, kind: &ItemKind, r: (f32, f32, f32, f32), faint: Option<Color>) {
    b.art(p, &Item::new(0, kind.clone()), r, false);
    if let Some(over) = faint {
        p.spawn(fill(r.0, r.1, r.2, r.3, over.with_alpha(0.65)));
    }
}

pub(super) fn build(p: &mut ChildSpawnerCommands, b: &Builder, page: &Page, regions: &mut Vec<(Rect, Hit)>) {
    let fonts = b.fonts;
    let mut hit = |x: f32, y: f32, w: f32, h: f32, what: Hit| regions.push((Rect::new(x, y, x + w, y + h), what));

    // ---- the top: the tabs, the gun, its saved builds
    p.spawn(words(fonts, LEFT, 26.0, "Inventory", 21.0, MID));
    hit(LEFT - 10.0, 18.0, 110.0, 46.0, Hit::Close);
    p.spawn((
        Node {
            border: UiRect::bottom(px(3)),
            padding: UiRect::bottom(px(2)),
            ..abs(Some(LEFT + 119.0), None, Some(26.0), None)
        },
        BorderColor { bottom: SIGNAL, ..BorderColor::all(Color::NONE) },
        Pickable::IGNORE,
        children![fonts.text("Gun parts", Face::Body, 600, 21.0, PAPER, 0.0)],
    ));
    p.spawn(upto(fonts, 1816.0, 28.0, "Back", 19.0, PAPER));
    p.spawn(upto(fonts, 1856.0, 28.0, "Esc", 19.0, MID));
    hit(1750.0, 18.0, 122.0, 46.0, Hit::Close);

    p.spawn(big(fonts, LEFT, 80.0, page.name.clone(), 72.0));
    let mut x = LEFT + width(&page.name, 72.0) + 22.0;
    let place = gun_place(page.inv, page.uid);
    p.spawn(words(fonts, x, 122.0, place, 20.0, MID));
    x += place.len() as f32 * 10.0 + 36.0;
    for g in guns(page.inv).into_iter().filter(|g| *g != page.uid) {
        let Some(ItemKind::Gun { weapon, .. }) = page.inv.item(g).map(|i| &i.kind) else { continue };
        let name = gun_name(page.data, weapon);
        let w = name.len() as f32 * 10.5;
        if x + w > 700.0 {
            break;
        }
        p.spawn(words(fonts, x, 122.0, name, 20.0, PAPER));
        hit(x - 8.0, 114.0, w + 16.0, 44.0, Hit::Gun(g));
        x += w + 28.0;
    }
    let on = page.builds.iter().find(|s| s.on);
    p.spawn(upto(fonts, 1172.0, 104.0, "Save", 19.0, if on.is_none() { PAPER } else { MID }));
    if on.is_none() {
        hit(1122.0, 96.0, 60.0, 44.0, Hit::Save);
    }
    let many = !page.builds.is_empty();
    p.spawn(upto(fonts, 1105.0, 104.0, "Change", 19.0, if many { PAPER } else { MID }));
    if many {
        hit(1032.0, 96.0, 82.0, 44.0, Hit::Builds);
    }
    p.spawn((
        Node { justify_content: JustifyContent::End, column_gap: px(8), ..at(617.0, 104.0, 400.0, 28.0) },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let said = if on.is_some() { "Saved as" } else { "Not saved" };
        c.spawn((fonts.text(said, Face::Body, 500, 19.0, MID, 0.0), TextLayout::no_wrap()));
        if let Some(s) = on {
            c.spawn((fonts.text(s.name.clone(), Face::Body, 600, 19.0, PAPER, 0.0), TextLayout::no_wrap()));
        }
    });

    // ---- the slots round the gun
    for cat in page.gun.slots(page.data) {
        let (Vec2 { x, y }, _) = slot_box(cat);
        let picked = !page.list && cat == page.slot;
        p.spawn(boxed(x, y, SLOT.x, SLOT.y, WELL, picked)).with_children(|c| {
            let part = page.gun.part(page.data, cat);
            let name = part.map_or("Empty".into(), part_name);
            if let Some(a) = part {
                let mag = page.gun.mag.as_ref().filter(|m| m.part == a.id);
                let kind = mag.map_or_else(|| ItemKind::Part(a.id.clone()), |m| ItemKind::Mag(m.clone()));
                art(c, b, &kind, (8.0, 7.0, 64.0, 56.0), None);
            }
            c.spawn(words(fonts, 84.0, 9.0, slot_words(cat).0, 16.0, MID));
            let size = (134.0 / width(&name, 1.0)).min(23.0);
            c.spawn(big(fonts, 84.0, 30.0 + (23.0 - size) / 2.0, name, size));
        });
        hit(x, y, SLOT.x, SLOT.y, Hit::Slot(cat));
    }

    numbers_and_recoil(p, fonts, page);
    right(p, b, page, &mut hit);

    // ---- the bottom
    let mut button = p.spawn((
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..at(LIST_X, 986.0, 142.0, 54.0)
        },
        children![(
            fonts.text("Done", Face::Display, 700, 27.0, Color::srgb(0.098, 0.039, 0.008), 0.0),
            TextLayout::no_wrap()
        )],
    ));
    match &b.slant {
        Some(m) => button.insert(m.clone()),
        None => button.insert(BackgroundColor(SIGNAL)),
    };
    hit(LIST_X, 986.0, 142.0, 54.0, Hit::Close);
    p.spawn((abs(Some(LEFT), None, Some(1042.0), None), Pickable::IGNORE)).with_children(|c| {
        for (key, what) in [("Click", "fit a part"), ("Drag", "turn the gun"), ("Wheel", "closer")] {
            c.spawn((fonts.text(key, Face::Body, 600, 16.0, PAPER, 0.0), TextLayout::no_wrap()));
            c.spawn((
                fonts.text(what, Face::Body, 500, 16.0, MID, 0.0),
                TextLayout::no_wrap(),
                Node { margin: UiRect { left: px(6), right: px(26), ..default() }, ..default() },
            ));
        }
    });
}

/// What the build does against the plain gun, and with the part under the cursor.
fn numbers_and_recoil(p: &mut ChildSpawnerCommands, fonts: &UiFonts, page: &Page) {
    let (data, weapon) = (page.data, page.gun.weapon.as_str());
    let plain = crate::loadout::normalize_parts(data, weapon, None);
    let (Some(plain), Some(now)) = (stats(data, weapon, &plain), stats(data, weapon, &page.gun.parts)) else { return };
    // The part (or the build) under the cursor.
    let tried = page.hover.and_then(|k| {
        let (name, parts) = if page.list {
            let s = page.builds.get(k).filter(|s| !s.on)?;
            (s.name.clone(), s.parts.clone())
        } else {
            let r = page.rows.get(k).filter(|r| r.pick != Pick::On)?;
            (r.name.clone(), page.gun.with(data, page.slot, r))
        };
        Some((name, stats(data, weapon, &parts)?))
    });
    p.spawn(words(fonts, LEFT, STATS_Y - 2.0, format!("Against the plain {}", page.name), 19.0, PAPER));
    let (a, t) = (numbers(&now, &plain), tried.as_ref().map(|t| numbers(&t.1, &plain)));
    if let Some((name, _)) = &tried {
        let said = if name == "Nothing" { "With nothing there".into() } else { format!("With {}", lower(name)) };
        p.spawn(words(fonts, 344.0, STATS_Y - 1.0, said, 18.0, BETTER));
    }
    const BAR_X: f32 = 500.0;
    const BAR_W: f32 = 170.0;
    let bar_at = |q: f32| BAR_X + BAR_W / 2.0 + (q.clamp(0.4, 1.6) - 1.0) * BAR_W / 1.2;
    let bar = |p: &mut ChildSpawnerCommands, from: f32, to: f32, y: f32, c: Color| {
        let (l, r) = (bar_at(from).min(bar_at(to)), bar_at(from).max(bar_at(to)));
        p.spawn(fill(l, y, r - l, 8.0, c));
    };
    for (i, (name, less, more)) in NUMBERS.iter().enumerate() {
        let y = STATS_Y + 34.0 + i as f32 * 28.0;
        p.spawn(words(fonts, LEFT, y, *name, 18.0, MID));
        p.spawn(words(fonts, 234.0, y, change(a[i], less, more), 18.0, PAPER));
        p.spawn(fill(BAR_X, y + 8.0, BAR_W, 8.0, PAPER.with_alpha(0.1)));
        bar(p, 1.0, a[i], y + 8.0, PAPER);
        if let Some(t) = t.filter(|t| (t[i] - a[i]).abs() >= 0.005) {
            let c = if t[i] < a[i] { BETTER } else { WORSE };
            p.spawn(words(fonts, 344.0, y, change(t[i], less, more), 18.0, c));
            bar(p, a[i], t[i], y + 8.0, c);
        }
        p.spawn(fill(bar_at(1.0), y + 4.0, 2.0, 16.0, MID));
    }

    // ---- one magazine's kicks, all to one scale
    let Some(spec) = data.weapon(weapon) else { return };
    let shape = |s: &WeaponStats| {
        let shots = u32::from(plain.mag.clamp(2, 30));
        recoil_shape(data, spec, s.recoil_v / 100.0, s.recoil_h / 100.0, shots)
    };
    let mut shapes =
        vec![("Plain".to_string(), shape(&plain), MID.with_alpha(0.7)), ("Now".into(), shape(&now), PAPER)];
    if let Some((name, s)) = tried
        && ((s.recoil_v - now.recoil_v).abs() > 0.5 || (s.recoil_h - now.recoil_h).abs() > 0.5)
    {
        let c = if s.recoil_v + s.recoil_h < now.recoil_v + now.recoil_h { BETTER } else { WORSE };
        shapes.push((name, shape(&s), c));
    }
    p.spawn((Node { column_gap: px(8), ..abs(Some(760.0), None, Some(STATS_Y - 2.0), None) }, Pickable::IGNORE))
        .with_children(|c| {
            c.spawn((fonts.text("Recoil", Face::Body, 600, 19.0, PAPER, 0.0), TextLayout::no_wrap()));
            c.spawn((fonts.text("one magazine", Face::Body, 500, 19.0, MID, 0.0), TextLayout::no_wrap()));
        });
    let most = shapes.iter().flat_map(|s| &s.1).fold(Vec2::splat(0.5), |m, v| m.max(v.abs()));
    let scale = (116.0 / most.y).min(62.0 / most.x);
    for (i, (name, pts, c)) in shapes.into_iter().enumerate() {
        let x = 806.0 + i as f32 * 150.0;
        let to = |v: Vec2| Vec2::new(x + v.x * scale, 1026.0 - v.y * scale);
        for w in pts.windows(2) {
            let (node, turn) = stretch(to(w[0]), to(w[1]), 4.0);
            p.spawn((node, turn, BackgroundColor(c), Pickable::IGNORE));
            // (the bends closed)
            let dot = Node { border_radius: BorderRadius::MAX, ..at(to(w[1]).x - 2.0, to(w[1]).y - 2.0, 4.0, 4.0) };
            p.spawn((dot, BackgroundColor(c), Pickable::IGNORE));
        }
        p.spawn((
            Node { justify_content: JustifyContent::Center, ..at(x - 75.0, 1034.0, 150.0, 26.0) },
            Pickable::IGNORE,
            children![(
                fonts.text(name, Face::Body, 500, 17.0, if i == 0 { MID } else { c }, 0.0),
                TextLayout::no_wrap()
            )],
        ));
    }
}

/// A name inside a sentence: "rail grip III".
fn lower(name: &str) -> String {
    let mut c = name.chars();
    let first = c.next().map_or(String::new(), |f| f.to_lowercase().collect());
    let rest = c.as_str();
    // (a name in capitals keeps them)
    if rest.starts_with(|c: char| c.is_uppercase() || c == '-') { name.to_string() } else { first + rest }
}

/// The parts for the picked slot, or the saved builds.
fn right(p: &mut ChildSpawnerCommands, b: &Builder, page: &Page, hit: &mut impl FnMut(f32, f32, f32, f32, Hit)) {
    let fonts = b.fonts;
    let (title, say) = if page.list {
        ("Saved builds", format!("For the {}. A click fits what you have.", page.name))
    } else {
        let (title, place) = slot_words(page.slot);
        (title, format!("{place} Yours first."))
    };
    p.spawn(big(fonts, LIST_X, 78.0, title, 40.0));
    p.spawn(words(fonts, LIST_X, 128.0, say, 18.0, MID));
    let mut y = LIST_TOP;
    if page.naming {
        p.spawn(boxed(LIST_X, y, LIST_W, ROW_H, PICKED, true)).with_children(|c| {
            c.spawn(words(fonts, 18.0, 12.0, "Name", 17.0, MID));
            c.spawn(words(fonts, 420.0, 12.0, "Enter saves it", 17.0, PAPER));
            c.spawn((
                NameField,
                at(18.0, 42.0, 400.0, 40.0),
                EditableText { allow_newlines: false, max_characters: Some(page.name_max), ..default() },
                TextFont { font_size: FontSize::Px(30.0), ..fonts.role_font(TextRole::ScreenTitle) },
                TextColor(PAPER),
                TextCursorStyle { color: SIGNAL, ..default() },
            ));
        });
        y += ROW_STEP;
    }
    let count = if page.list { page.builds.len() } else { page.rows.len() };
    let n = shown(page.list);
    let top = page.top.min(count.saturating_sub(n));
    for k in top..count.min(top + n) {
        let over = page.hover == Some(k);
        if page.list {
            let s = &page.builds[k];
            p.spawn(boxed(LIST_X, y, LIST_W, ROW_H, if over { PICKED } else { WELL }, over)).with_children(|c| {
                c.spawn(big(fonts, 18.0, 11.0, s.name.clone(), 26.0));
                let names: Vec<String> =
                    s.parts.iter().filter_map(|i| page.data.attachment(i)).map(part_name).collect();
                c.spawn(para(fonts, 18.0, 46.0, 450.0, &names.join(", "), MID));
                let place = match s.missing {
                    _ if s.on => "On this gun".to_string(),
                    0 => "You have it all".into(),
                    1 => "1 part missing".into(),
                    m => format!("{m} parts missing"),
                };
                c.spawn(upto(fonts, LIST_W - 18.0, 16.0, &place, 17.0, if s.missing == 0 { PAPER } else { MID }));
                c.spawn(upto(fonts, LIST_W - 18.0, 66.0, "Delete", 17.0, MID));
            });
            hit(LIST_X, y, LIST_W, ROW_H, Hit::Row(k));
            hit(LIST_X + LIST_W - 90.0, y + 56.0, 90.0, 48.0, Hit::Forget(k));
        } else {
            let r = &page.rows[k];
            let missing = r.pick == Pick::Missing;
            let ink = if missing { MID } else { PAPER };
            let ground = if over && !missing { PICKED } else { WELL };
            p.spawn(boxed(LIST_X, y, LIST_W, ROW_H, ground, over && !missing)).with_children(|c| {
                if let Some(kind) = &r.item {
                    art(c, b, kind, (14.0, 9.0, 84.0, 84.0), missing.then_some(ground));
                }
                c.spawn((
                    fonts.text(r.name.clone(), Face::Display, 700, 26.0, ink, 0.0),
                    TextLayout::no_wrap(),
                    abs(Some(116.0), None, Some(11.0), None),
                    Pickable::IGNORE,
                ));
                c.spawn(para(fonts, 116.0, 46.0, 470.0, &r.say, MID));
                c.spawn(upto(fonts, LIST_W - 18.0, 16.0, &r.place, 17.0, ink));
            });
            hit(LIST_X, y, LIST_W, ROW_H, Hit::Row(k));
        }
        y += ROW_STEP;
    }
    if count > n {
        let (y0, h) = (if page.naming { LIST_TOP + ROW_STEP } else { LIST_TOP }, n as f32 * ROW_STEP - 10.0);
        let long = h * n as f32 / count as f32;
        let from = y0 + (h - long) * top as f32 / (count - n).max(1) as f32;
        p.spawn(fill(LIST_X + LIST_W + 10.0, y0, 5.0, h, LINE));
        p.spawn(fill(LIST_X + LIST_W + 10.0, from, 5.0, long, MID));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_reads_as_words() {
        assert_eq!(change(0.684, "less", "more"), "32% less");
        assert_eq!(change(1.1, "faster", "slower"), "10% slower");
        assert_eq!(change(1.001, "less", "more"), "The same");
        assert_eq!(lower("Rail grip III"), "rail grip III");
        assert_eq!(lower("UGL-40 launcher"), "UGL-40 launcher");
    }

    /// The numbers are the parts' own: a grade III grip halves the sweep and takes longer to raise.
    #[test]
    fn the_numbers_are_against_the_plain_gun() {
        let d = GameData::embedded();
        let plain = crate::loadout::normalize_parts(&d, "ar7_mako", None);
        let p = stats(&d, "ar7_mako", &plain).unwrap();
        assert_eq!(numbers(&p, &p), [1.0; 4]);
        let mut with = plain.clone();
        with.push("grip_t3".into());
        let n = numbers(&stats(&d, "ar7_mako", &with).unwrap(), &p);
        assert!(n[1] < 0.7 && n[2] > 1.0 && n[0] == 1.0, "{n:?}");
    }

    /// Every slot's box is on the page and clear of the others and of the gun.
    #[test]
    fn the_slots_stand_clear() {
        let boxes: Vec<Rect> = AttachmentCategory::ALL
            .map(|c| slot_box(c).0)
            .into_iter()
            .map(|a| Rect::from_corners(a, a + SLOT))
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            assert!(a.intersect(GUN).is_empty() && a.max.x < LIST_X);
            assert!(boxes[i + 1..].iter().all(|b| a.intersect(*b).is_empty()));
        }
    }
}
