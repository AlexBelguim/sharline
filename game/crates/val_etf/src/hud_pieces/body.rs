//! You, bottom left (the mock `art/mocks/ui_premium_hud/`): a line when the shield needs you, what you carry (what
//! fills the shield, what heals, what you throw, each with how many are left), the shield as a liquid in a tube with
//! no number on it, and the four regions' health as slanted bars. Sizes and the liquids' colours: `hud.ron` `body`.
//!
//! Items are counted here; rounds never are (no exact counters, DIRECTION_LOG 18): the under-barrel launcher only
//! says whether it can fire, unless MAG CHECK is on EXACT.

use super::style::{self, BarMaterial, BarUniform, Fluid, MID, PAPER, SIGNAL, TUBE_PAD, TubeMaterial, TubeUniform};
use super::{BodyData, hud_data};
use crate::config::Data;
use crate::hud::{HudSafeArea, STREAK_GOLD, current_mag_check};
use crate::render::port::{PortLook, ShieldReadout};
use crate::settings::{Action, Settings};
use crate::ui_kit::{self as kit, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::data::Ruleset;
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::items::{ItemScope, ItemState};
use vetf_sim::player::Loadout;
use vetf_sim::shield::CELLS;
use vetf_sim::throwable::ThrowKind;
use vetf_sim::{GameData, Zone};

/// The shield as the tube draws it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Tank {
    /// 0: no shield at all.
    pub grade: u8,
    /// Which liquid (1 to 4).
    pub fluid: u8,
    /// How full, 0..1.
    pub share: f32,
    /// How full once the vial being poured is in (`share` when none is).
    pub to: f32,
}

impl Tank {
    /// The shields as they are, the one that is on first, and what the vial going in has brought so far (the shield has
    /// that once the refuel is done).
    pub fn all(data: &GameData, v: &Vitals, lo: &Loadout, items: Option<&ItemState>) -> [Tank; CELLS] {
        ShieldReadout::all(data, PortLook::embedded(), lo, v, items).map(|r| {
            let part = |fuel: f32| if r.capacity > 0.0 { (fuel / r.capacity).clamp(0.0, 1.0) } else { 0.0 };
            Tank { grade: r.grade, fluid: r.shown_fluid(), share: part(r.fuel), to: part(r.shown(data)) }
        })
    }
}

/// One thing carried: its icon and what is written by it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Carried {
    pub icon: String,
    /// The key that readies it (throwables).
    pub key: Option<String>,
    /// How many are left; none for the launcher (its grenades are rounds).
    pub count: Option<u8>,
    pub tone: Tone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Ready,
    /// In hand, or being used.
    Active,
    /// None left, or loading.
    Out,
}

/// What a player carries, in the row's groups: what fills the shield, what heals, what is thrown. An empty group is
/// left out. `key` names an action's key; `exact` is MAG CHECK on EXACT.
pub(crate) fn carried(
    data: &vetf_sim::GameData,
    lo: &Loadout,
    items: &ItemState,
    key: &dyn Fn(Action) -> Option<String>,
    exact: bool,
) -> Vec<Vec<Carried>> {
    let looks = ItemVisuals::embedded();
    let (mut fuel, mut heals, mut throws) = (Vec::new(), Vec::new(), Vec::new());
    for (i, slot) in lo.kit.iter().enumerate() {
        let spec = data.items.spec(slot);
        let Some(look) = looks.heals.get(&spec.id) else { continue };
        let left = items.counts.get(i).copied().unwrap_or(0);
        let using = items.using.is_some_and(|u| u.slot as usize == i);
        let tone = match (using, left) {
            (true, _) => Tone::Active,
            (_, 0) => Tone::Out,
            _ => Tone::Ready,
        };
        let one = Carried { icon: look.icon.clone(), key: None, count: Some(left), tone };
        if spec.vial > 0 { fuel.push(one) } else { heals.push(one) }
    }
    for kind in ThrowKind::ALL {
        let left = items.throw.left.get(kind);
        if !crate::hud::throw_slot_shown(kind, &lo.throws, &items.throw.left) {
            continue;
        }
        let Some(look) = looks.throws.get(&kind) else { continue };
        // The EMP and the gas have no key of their own: the grenade wheel picks them.
        let action = match kind {
            ThrowKind::Smoke => Some(Action::ThrowSmoke),
            ThrowKind::Molotov => Some(Action::ThrowMolotov),
            ThrowKind::Grenade => Some(Action::ThrowGrenade),
            ThrowKind::Knife => Some(Action::ThrowKnife),
            ThrowKind::Emp | ThrowKind::Gas => None,
        };
        let tone = match (items.throw.selected == Some(kind), left) {
            (true, _) => Tone::Active,
            (_, 0) => Tone::Out,
            _ => Tone::Ready,
        };
        throws.push(Carried { icon: look.icon.clone(), key: action.and_then(key), count: Some(left), tone });
    }
    if lo.weapon.ugl_rounds > 0 {
        let ready = items.gl.ugl > 0 && items.gl.cooldown == 0;
        throws.push(Carried {
            icon: "ui/items/ugl_launcher.png".into(),
            key: key(Action::Underbarrel),
            count: exact.then_some(items.gl.ugl),
            tone: if ready { Tone::Ready } else { Tone::Out },
        });
    }
    [fuel, heals, throws].into_iter().filter(|g| !g.is_empty()).collect()
}

/// The line above it all: an orange part, a key and what the key does.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Note {
    pub alert: String,
    pub key: String,
    pub text: String,
}

/// Where a switch to a spare shield is.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum Spare {
    /// No other shield with fuel in it.
    #[default]
    None,
    /// The key turns one on (its name).
    Ready(String),
    /// Cooling down from the last switch.
    Wait,
    Switching,
}

pub(crate) fn note(
    tank: Tank,
    filling: bool,
    spare: Spare,
    can_fill: bool,
    heal_key: Option<String>,
    protected: bool,
) -> Note {
    let say = |text: &str| Note { text: text.into(), ..default() };
    if filling {
        say("Refuelling")
    } else if spare == Spare::Switching {
        say("Switching shield")
    } else if tank.grade > 0 && tank.share <= 0.0 {
        match spare {
            Spare::Ready(key) => return Note { alert: "Shield empty".into(), key, text: "Next shield".into() },
            Spare::Wait => {
                return Note { alert: "Shield empty".into(), text: "Next shield almost ready".into(), ..default() };
            }
            _ => {}
        }
        let key = heal_key.filter(|_| can_fill).unwrap_or_default();
        let text = if key.is_empty() { String::new() } else { "Refuel".into() };
        Note { alert: "Shield empty".into(), key, text }
    } else if protected {
        say("Protected")
    } else {
        Note::default()
    }
}

/// What is wrong with a region, under its name.
pub(crate) fn region_state(bleeding: bool, broken: bool, healing: bool) -> &'static str {
    match (healing, bleeding, broken) {
        (true, ..) => "Healing",
        (_, true, true) => "Bleeding, broken",
        (_, true, _) => "Bleeding",
        (_, _, true) => "Broken",
        _ => "",
    }
}

pub(crate) fn region_name(z: Zone) -> &'static str {
    match z {
        Zone::Head => "Head",
        Zone::Torso => "Body",
        Zone::Arms => "Arms",
        Zone::Legs => "Legs",
    }
}

/// Recent damage per region: the health shown, the last seen, and seconds before it drains.
#[derive(Default)]
pub(crate) struct Ghost {
    pub shown: [f32; 4],
    last: [f32; 4],
    hold: [f32; 4],
}

impl Ghost {
    pub fn step(&mut self, b: &BodyData, i: usize, hp: f32, dt: f32) {
        if hp < self.last[i] {
            self.hold[i] = b.trail_hold_s;
        }
        self.hold[i] -= dt;
        if self.hold[i] <= 0.0 {
            self.shown[i] -= b.trail_drain * dt;
        }
        self.shown[i] = self.shown[i].max(hp);
        self.last[i] = hp;
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Slot {
    Root,
    Note,
    NoteKey,
    Carry,
    /// The shield that is on (0), and the spares.
    Tube(u8),
    /// The spares' row.
    Spares,
    Streak,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SlotText {
    Alert,
    Key,
    Note,
    Name(Zone),
    State(Zone),
    Streak,
}

#[derive(Component, Clone, Copy)]
pub(crate) struct RegionBar(Zone);

pub(crate) fn attach(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<Slot>>,
    bars: Option<ResMut<Assets<BarMaterial>>>,
    tubes: Option<ResMut<Assets<TubeMaterial>>>,
) {
    if !have.is_empty() {
        return;
    }
    let (Some(fonts), Some(area), Some(mut bars), Some(mut tubes)) = (fonts, area.iter().next(), bars, tubes) else {
        return;
    };
    let b = &hud_data().body;
    let hidden = Node { display: Display::None, ..default() };
    let root = commands
        .spawn((
            Slot::Root,
            Node { flex_direction: FlexDirection::Column, ..kit::abs(Some(b.left), None, None, Some(b.bottom)) },
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    // the line above it all
    let note = commands
        .spawn((
            Slot::Note,
            Node {
                column_gap: px(12),
                align_items: AlignItems::Center,
                margin: UiRect::bottom(px(14)),
                ..hidden.clone()
            },
            ChildOf(root),
        ))
        .id();
    commands.spawn((SlotText::Alert, style::body(&fonts, "", 24.0, SIGNAL), ChildOf(note)));
    commands.spawn((
        Slot::NoteKey,
        MaterialNode(bars.add(BarMaterial { u: BarUniform::flat(PAPER) })),
        Node { padding: UiRect::axes(px(14), px(1)), ..hidden.clone() },
        ChildOf(note),
        children![(SlotText::Key, fonts.text("", kit::Face::Display, 700, 20.0, style::INK, 0.0))],
    ));
    commands.spawn((SlotText::Note, style::body(&fonts, "", 24.0, PAPER), ChildOf(note)));
    // what is carried
    commands.spawn((
        Slot::Carry,
        Node { align_items: AlignItems::Center, margin: UiRect::bottom(px(12)), min_height: px(46), ..default() },
        ChildOf(root),
    ));
    // the shield
    let size = Vec2::new(b.tube_width, b.tube_height);
    let mut tube = |slot: u8, size: Vec2, bottom: f32| {
        let node = style::tube_node(size);
        (
            Slot::Tube(slot),
            MaterialNode(tubes.add(TubeMaterial { u: TubeUniform::new(&b.fluids[0], size, 0.0, 0.0, 0) })),
            Node {
                width: px(node.x),
                height: px(node.y),
                margin: UiRect { bottom: px(bottom - TUBE_PAD), ..UiRect::all(px(-TUBE_PAD)) },
                ..hidden.clone()
            },
        )
    };
    commands.spawn((tube(0, size, 16.0), ChildOf(root)));
    let spares =
        commands.spawn((Slot::Spares, Node { column_gap: px(b.spare_gap), ..hidden.clone() }, ChildOf(root))).id();
    for i in 1..CELLS as u8 {
        commands.spawn((tube(i, Vec2::from(b.spare_tube), 16.0), ChildOf(spares)));
    }
    // health
    let row = commands.spawn((Node { column_gap: px(8), ..default() }, ChildOf(root))).id();
    for z in Zone::ALL {
        let w = b.bar_widths[z.index()];
        let col = commands
            .spawn((Node { width: px(w), flex_direction: FlexDirection::Column, ..default() }, ChildOf(row)))
            .id();
        commands.spawn((
            RegionBar(z),
            MaterialNode(bars.add(BarMaterial { u: BarUniform::default() })),
            Node { width: px(w), height: px(b.bar_height), ..default() },
            ChildOf(col),
        ));
        // what repairs wore off its end
        commands.spawn((
            WornLine(z),
            Node { height: px(b.bar_height), width: px(0), ..kit::abs(None, Some(0.0), Some(0.0), None) },
            BackgroundColor(style::INK.with_alpha(0.9)),
            children![(
                Node {
                    width: percent(100),
                    height: px(2),
                    ..kit::abs(Some(0.0), None, Some(b.bar_height / 2.0 - 1.0), None)
                },
                BackgroundColor(MID.with_alpha(0.6)),
            )],
            ChildOf(col),
        ));
        commands.spawn((
            SlotText::Name(z),
            style::body(&fonts, region_name(z), 17.0, MID),
            Node { margin: UiRect::top(px(5)), ..default() },
            ChildOf(col),
        ));
        // under the name, out of the flow: nothing moves when it shows
        commands.spawn((
            SlotText::State(z),
            style::title(&fonts, "", 16.0, SIGNAL),
            Node { ..kit::abs(Some(0.0), None, Some(b.bar_height + 26.0), None) },
            ChildOf(col),
        ));
    }
    // the kill streak, right of the bars
    commands.spawn((
        Slot::Streak,
        Node { column_gap: px(6), align_items: AlignItems::Baseline, margin: UiRect::left(px(24)), ..hidden },
        ChildOf(row),
        children![
            (SlotText::Streak, style::title(&fonts, "", 34.0, STREAK_GOLD)),
            style::body(&fonts, "streak", 17.0, MID),
        ],
    ));
}

/// The part of a region's bar its repairs in this raid have cost it.
#[derive(Component, Clone, Copy)]
pub(crate) struct WornLine(Zone);

/// The carry row's children, built again when what it shows changes.
fn build_row(
    commands: &mut Commands,
    server: Option<&AssetServer>,
    fonts: &UiFonts,
    row: Entity,
    want: &[Vec<Carried>],
) {
    commands.entity(row).despawn_related::<Children>();
    commands.entity(row).with_children(|r| {
        for (g, group) in want.iter().enumerate() {
            if g > 0 {
                // a thin line at the slash's angle
                r.spawn((
                    Node { width: px(2), height: px(28), margin: UiRect::horizontal(px(26)), ..default() },
                    UiTransform::from_rotation(Rot2::radians(style::LEAN.atan())),
                    BackgroundColor(PAPER.with_alpha(0.45)),
                ));
            }
            for (i, c) in group.iter().enumerate() {
                let color = match c.tone {
                    Tone::Ready => PAPER,
                    Tone::Active => SIGNAL,
                    Tone::Out => MID.with_alpha(0.45),
                };
                let margin = UiRect::left(px(if i > 0 { 16.0 } else { 0.0 }));
                r.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), margin, ..default() })
                    .with_children(|one| {
                        if let Some(key) = &c.key {
                            one.spawn((
                                style::body(fonts, key.clone(), 17.0, if c.tone == Tone::Out { color } else { MID }),
                                Node { align_self: AlignSelf::FlexStart, margin: UiRect::right(px(-2)), ..default() },
                            ));
                        }
                        if let Some(server) = server {
                            let faint = if c.tone == Tone::Out { 0.4 } else { 1.0 };
                            one.spawn((
                                ImageNode::new(server.load(&c.icon)).with_color(Color::WHITE.with_alpha(faint)),
                                Node { height: px(38), ..default() },
                            ));
                        }
                        if let Some(n) = c.count {
                            one.spawn(style::title(fonts, n.to_string(), 27.0, color));
                        }
                    });
            }
        }
    });
}

#[derive(Default)]
pub(crate) struct Drawn {
    row: Vec<Vec<Carried>>,
    ghost: Ghost,
    /// The levels the tubes show: they flow to the real ones.
    share: Option<[(f32, f32); CELLS]>,
}

/// `from` on its way to `to`: most of the way in `s` seconds, then there.
pub(crate) fn flow(from: f32, to: f32, s: f32, dt: f32) -> f32 {
    let at = to + (from - to) * (-3.0 * dt / s.max(1e-3)).exp();
    if (at - to).abs() < 0.002 { to } else { at }
}

fn show(node: &mut Mut<Node>, on: bool) {
    let display = if on { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// Everything written only when it changes (a write makes the UI lay it out again, DESIGN_DELTAS 95).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn update(
    mut commands: Commands,
    me: Query<(&Vitals, &PlayerLoadout, Option<&PlayerItems>, Option<&Score>), With<Controlled>>,
    matches: Query<&MatchState>,
    data: Option<Res<Data>>,
    (settings, time, fonts, server): (Option<Res<Settings>>, Res<Time>, Option<Res<UiFonts>>, Option<Res<AssetServer>>),
    (bars, tubes): (Option<ResMut<Assets<BarMaterial>>>, Option<ResMut<Assets<TubeMaterial>>>),
    mut nodes: Query<(Entity, &Slot, &mut Node)>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor)>,
    region_bars: Query<(&RegionBar, &MaterialNode<BarMaterial>)>,
    mut worn: Query<(&WornLine, &mut Node), Without<Slot>>,
    tube: Query<(&Slot, &MaterialNode<TubeMaterial>)>,
    mut drawn: Local<Drawn>,
) {
    let (Some(data), Some(settings), Some(fonts), Some(mut bars), Some(mut tubes)) =
        (data, settings, fonts, bars, tubes)
    else {
        return;
    };
    let Some((v, lo, items, score)) = me.iter().next() else { return };
    let b = &hud_data().body;
    let m = matches.iter().next();
    let rules = m.map_or(Ruleset::FULL, |m| m.rules);
    let dt = time.delta_secs();
    let alive = !v.health.dead;
    let items = items.map(|i| &i.0).filter(|_| alive);

    // --- the shield
    let tanks = Tank::all(&data, v, &lo.0, items);
    let tank = tanks[0];
    let from = drawn.share.unwrap_or(tanks.map(|t| (t.share, t.to)));
    let shown: [(f32, f32); CELLS] = std::array::from_fn(|i| {
        (flow(from[i].0, tanks[i].share, b.flow_s, dt), flow(from[i].1, tanks[i].to, b.flow_s, dt))
    });
    drawn.share = Some(shown);
    for (slot, node) in &tube {
        let Slot::Tube(i) = *slot else { continue };
        let (t, s) = (tanks[i as usize], shown[i as usize]);
        let fluid: &Fluid = &b.fluids[(t.fluid.clamp(1, 4) - 1) as usize];
        let size = if i == 0 { Vec2::new(b.tube_width, b.tube_height) } else { b.spare_tube.into() };
        let want = TubeUniform::new(fluid, size, s.0, s.1, t.grade);
        if tubes.get(&node.0).is_some_and(|m| m.u != want)
            && let Some(mut m) = tubes.get_mut(&node.0)
        {
            m.u = want;
        }
    }

    // --- what is carried, and the line above
    let using =
        items.and_then(|i| i.using).and_then(|u| Some((u.zone, data.items.spec(lo.0.kit.get(u.slot as usize)?))));
    let filling = using.is_some_and(|(_, spec)| spec.vial > 0);
    let healing = |z: Zone| {
        using.is_some_and(|(zone, spec)| spec.vial == 0 && zone.map_or(spec.scope == ItemScope::Body, |hz| hz == z))
    };
    let can_fill = items.is_some_and(|it| {
        lo.0.kit.iter().zip(&it.counts).any(|(slot, left)| {
            let vial = data.items.spec(slot).vial;
            *left > 0 && v.shield.can_refill(&data.shield, &lo.0.tanks(), vial).is_ok()
        })
    });
    let key = |a: Action| settings.keybinds.slot(a, 0).map(|b| b.label());
    let switch = items.map(|i| i.switch).unwrap_or_default();
    let spare = if switch.busy() {
        Spare::Switching
    } else if v.shield.next_on(&lo.0.tanks()).is_none() {
        Spare::None
    } else if switch.wait > 0 {
        Spare::Wait
    } else {
        Spare::Ready(key(Action::SwitchShield).unwrap_or_default())
    };
    let line = if alive {
        note(tank, filling, spare, can_fill, key(Action::Heal), v.protected_s > 0.0)
    } else {
        Note::default()
    };
    let exact = current_mag_check(&matches, &settings).is_exact();
    let row = items.map_or(Vec::new(), |i| carried(&data, &lo.0, i, &key, exact));
    let streak = score.map_or(0, |s| s.streak);
    let streak_on = m.is_some_and(|m| m.mode.is_deathmatch()) && data.rules.streaks.shows_counter(streak);
    for (e, slot, mut node) in &mut nodes {
        match slot {
            Slot::Root => {}
            Slot::Note => show(&mut node, line != Note::default()),
            Slot::NoteKey => show(&mut node, !line.key.is_empty()),
            Slot::Tube(i) => show(&mut node, tanks[*i as usize].grade > 0),
            Slot::Spares => show(&mut node, tanks[1..].iter().any(|t| t.grade > 0)),
            Slot::Streak => show(&mut node, streak_on),
            Slot::Carry => {
                if drawn.row != row {
                    build_row(&mut commands, server.as_deref(), &fonts, e, &row);
                    drawn.row.clone_from(&row);
                }
            }
        }
    }

    // --- health
    let mut low = [false; 4];
    for z in Zone::ALL {
        let (hp, max) = (v.health.hp[z].max(0.0), v.health.max[z].max(1.0));
        drawn.ghost.step(b, z.index(), hp, dt);
        low[z.index()] = hp / max < b.low_share;
    }
    for (bar, node) in &region_bars {
        let z = bar.0;
        let max = v.health.full[z].max(1.0);
        let fill = if low[z.index()] { SIGNAL } else { PAPER };
        let want = BarUniform::new(
            fill,
            SIGNAL.with_alpha(0.55),
            style::INK.with_alpha(0.72),
            v.health.hp[z] / max,
            drawn.ghost.shown[z.index()] / max,
        );
        if bars.get(&node.0).is_some_and(|m| m.u != want)
            && let Some(mut m) = bars.get_mut(&node.0)
        {
            m.u = want;
        }
    }
    for (line, mut node) in &mut worn {
        let z = line.0;
        let gone = 1.0 - v.health.max[z] / v.health.full[z].max(1.0);
        let want = px((b.bar_widths[z.index()] * gone.clamp(0.0, 1.0)).round());
        if node.width != want {
            node.width = want;
        }
    }
    for (slot, mut text, mut color) in &mut texts {
        let (want, tint) = match *slot {
            SlotText::Alert => (line.alert.clone(), SIGNAL),
            SlotText::Key => (line.key.clone(), style::INK),
            SlotText::Note => (line.text.clone(), PAPER),
            SlotText::Name(z) => (region_name(z).into(), if low[z.index()] { SIGNAL } else { MID }),
            SlotText::State(z) => {
                let bleeding = rules.bleeding && v.health.bleeding.active[z] > 0.0;
                let healing = healing(z);
                let state = region_state(bleeding, v.wounds.broken.contains(z), healing);
                (state.into(), if healing { PAPER } else { SIGNAL })
            }
            SlotText::Streak => (streak.to_string(), STREAK_GOLD),
        };
        if text.0 != want {
            text.0 = want;
        }
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kit(d: &GameData) -> (Loadout, ItemState) {
        let lo = Loadout::default_for(d, MatchMode::Tdm);
        let items = ItemState { counts: vec![2; lo.kit.len()], ..default() };
        (lo, items)
    }

    /// Every item of a deathmatch life shows once with its count, shield items apart from the heals, and a used-up one
    /// stays, dimmed.
    #[test]
    fn the_row_groups_what_is_carried() {
        let d = GameData::embedded();
        let (lo, mut items) = kit(&d);
        let none = |_: Action| None;
        let row = carried(&d, &lo, &items, &none, false);
        let kits: usize = row.iter().flatten().filter(|c| c.count == Some(2)).count();
        assert!(kits >= lo.kit.len(), "{row:?}");
        assert!(row.iter().all(|g| !g.is_empty()));
        items.counts[0] = 0;
        let row = carried(&d, &lo, &items, &none, false);
        assert!(row.iter().flatten().any(|c| c.count == Some(0) && c.tone == Tone::Out), "{row:?}");
    }

    /// Throwables carry their key; the launcher shows no count with the estimate (its grenades are rounds).
    #[test]
    fn throwables_have_keys_and_the_launcher_no_count() {
        let d = GameData::embedded();
        let (mut lo, mut items) = kit(&d);
        (lo.throws.smoke, items.throw.left.smoke) = (2, 1);
        lo.weapon.ugl_rounds = 2;
        items.gl.ugl = 2;
        let key = |a: Action| Some(format!("{a:?}"));
        let last = |exact| carried(&d, &lo, &items, &key, exact).pop().unwrap();
        let smoke = &last(false)[0];
        assert_eq!((smoke.key.as_deref(), smoke.count, smoke.tone), (Some("ThrowSmoke"), Some(1), Tone::Ready));
        assert_eq!(last(false).last().unwrap().count, None, "no counter");
        assert_eq!(last(true).last().unwrap().count, Some(2), "MAG CHECK on EXACT");
    }

    /// The tube shows the fuel; a vial going in raises only the paler part, in the vial's own liquid.
    #[test]
    fn the_tube_follows_the_fuel_and_the_vial_going_in() {
        let d = GameData::embedded();
        let (mut lo, mut items) = kit(&d);
        lo.tank = vetf_sim::shield::Tank { grade: 2, capacity: d.shield.capacity(2) };
        let slot = lo.kit.iter().position(|k| d.items.spec(k).vial > 0).expect("the kit has vials");
        let vial = d.items.spec(&lo.kit[slot]).vial;
        let mut v = Vitals {
            health: vetf_sim::combat::Health::new(d.armor.zone_hp),
            shield: vetf_sim::shield::ShieldState::full(&lo.tank),
            wounds: default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        assert_eq!(Tank::all(&d, &v, &lo, Some(&items))[0], Tank { grade: 2, fluid: 2, share: 1.0, to: 1.0 });
        v.shield.fuel = 0.0;
        items.using = Some(vetf_sim::items::ItemUse { slot: slot as u8, zone: None, left: 1, total: 240 });
        let t = Tank::all(&d, &v, &lo, Some(&items))[0];
        assert_eq!((t.share, t.fluid), (0.0, vial));
        assert!(t.to > 0.9 * d.shield.capacity(vial) / lo.tank.capacity, "{t:?}");
    }

    /// The big tube is the shield that is on and the short ones the spares; a vial on an empty robot shows in the big one.
    #[test]
    fn the_big_tube_is_the_shield_that_is_on() {
        let d = GameData::embedded();
        let (mut lo, mut items) = kit(&d);
        lo.tank = d.shield.tank(4);
        lo.spares = [d.shield.tank(2), d.shield.tank(1)];
        let mut v = Vitals {
            health: vetf_sim::combat::Health::new(d.armor.zone_hp),
            shield: vetf_sim::shield::ShieldState::full_set(&lo.tanks()),
            wounds: default(),
            respawn_s: 0.0,
            protected_s: 0.0,
            awaiting_respawn: false,
        };
        let grades = |v: &Vitals, items: &ItemState| Tank::all(&d, v, &lo, Some(items)).map(|t| t.grade);
        assert_eq!(grades(&v, &items), [4, 2, 1]);
        v.shield.burn(1000.0);
        v.shield.switch(&lo.tanks());
        assert_eq!(grades(&v, &items), [2, 1, 4]);
        v.shield.burn(1000.0);
        let slot = lo.kit.iter().position(|k| d.items.spec(k).vial > 0).expect("the kit has vials");
        items.using = Some(vetf_sim::items::ItemUse { slot: slot as u8, zone: None, left: 1, total: 240 });
        let t = Tank::all(&d, &v, &lo, Some(&items));
        assert!(t[0].grade == 4 && t[0].to > 0.0 && t[1].to == t[1].share, "the vial goes in the main one: {t:?}");
    }

    #[test]
    fn the_line_says_what_the_shield_needs() {
        let full = Tank { grade: 2, fluid: 2, share: 1.0, to: 1.0 };
        let empty = Tank { share: 0.0, to: 0.0, ..full };
        let h = || Some("H".to_string());
        assert_eq!(note(full, false, Spare::None, true, h(), false), Note::default());
        let n = note(empty, false, Spare::None, true, h(), false);
        assert_eq!((n.alert.as_str(), n.key.as_str(), n.text.as_str()), ("Shield empty", "H", "Refuel"));
        let n = note(empty, false, Spare::None, false, h(), false);
        assert_eq!(
            (n.alert.as_str(), n.key.as_str(), n.text.as_str()),
            ("Shield empty", "", ""),
            "nothing to refuel with"
        );
        assert_eq!(note(empty, true, Spare::None, true, h(), false).text, "Refuelling");
        let n = note(empty, false, Spare::Ready("CAPS".into()), true, h(), false);
        assert_eq!((n.key.as_str(), n.text.as_str()), ("CAPS", "Next shield"), "a spare comes before a vial");
        assert_eq!(note(empty, false, Spare::Wait, true, h(), false).key, "");
        assert_eq!(note(empty, false, Spare::Switching, true, h(), false).text, "Switching shield");
        assert_eq!(
            note(Tank::default(), false, Spare::None, true, h(), true).text,
            "Protected",
            "no tank: nothing to refuel"
        );
    }

    #[test]
    fn a_region_says_what_is_wrong_with_it() {
        assert_eq!(region_state(false, false, false), "");
        assert_eq!(region_state(true, true, false), "Bleeding, broken");
        assert_eq!(region_state(true, false, true), "Healing");
    }

    /// Damage stays visible for a moment, then drains to the health left, never below it.
    #[test]
    fn recent_damage_trails_then_drains() {
        let b = &hud_data().body;
        let mut g = Ghost::default();
        g.step(b, 0, 40.0, 0.01);
        assert_eq!(g.shown[0], 40.0);
        g.step(b, 0, 10.0, 0.01);
        assert_eq!(g.shown[0], 40.0, "held first");
        for _ in 0..400 {
            g.step(b, 0, 10.0, 0.01);
        }
        assert_eq!(g.shown[0], 10.0);
    }

    #[test]
    fn the_liquid_flows_to_its_level() {
        let mut x = 0.0;
        for _ in 0..200 {
            x = flow(x, 0.6, 0.25, 1.0 / 60.0);
        }
        assert_eq!(x, 0.6);
        let step = flow(0.0, 1.0, 0.25, 1.0 / 60.0);
        assert!(step > 0.0 && step < 0.5);
    }
}
