//! The INVENTORY page (design/systems/INVENTORY.md, DIRECTION_LOG 29 and 30; DESIGN_DELTAS 79): the Loadout screen
//! laid out as an inventory, in three columns of the Night hangar look.
//!
//! - **The frame** (left): the FRAME row (CHANGE FRAME) and the frame's body on its stand with the gear ports around
//!   it: HALO, PRIMARY, PRIMARY 2, SIDEARM, KNIFE, RIG and BACKPACK. A weapon port shows its gun, the gun preset it is
//!   (or CUSTOM), its six part slots and its magazines; a click picks the slot the ARMORY fills, EDIT opens GUN EDIT
//!   (`gun_edit_view`).
//! - **On the frame** (middle): team deathmatch and free-for-all: the one ammo type, the six magazine pouches (the
//!   reload wheel), the MED and THROW rings (the heal ring and the throwable wheel) and the points; the gun range:
//!   the six ordered magazines with their own ammo, and the rings.
//! - **The armory** (right): the guns the picked slot takes, then the halo: ONE armor tier (deathmatch) or the
//!   custom halo (the range).
//!
//! The rig and the backpack belong to extraction (later rollout steps): here they say what the mode hands out.
//! Nothing here is new on the wire: the page edits the same [`super::Draft`] and sends the same `LoadoutChoice`.

use super::focus::Focusable;
use super::halo::{Centre, HaloLook, spawn_halo};
use super::inv_images::Pic;
use super::model::{Draft, parts_for};
use super::view::{Section, View, col_header, section};
use super::{Act, ScreenCtx, text};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};
use vetf_sim::GameData;
use vetf_sim::data::AttachmentCategory;
use vetf_sim::throwable::{ThrowKind, ThrowKit};
use vetf_sim::weapon::WeaponSlot;

/// Column geometry (1080p px): three 592-wide columns 24 apart between the page margins.
pub const COL_W: f32 = 592.0;
pub const LEFT_X: f32 = 48.0;
pub const MID_X: f32 = 664.0;
pub const RIGHT_X: f32 = 1280.0;
pub const TOP_Y: f32 = 108.0;
/// The gun range's magazine strip (page y of its cards' top): the ammo picker grows up from it.
pub const MAGS_TOP: f32 = TOP_Y + 24.0;
/// The frame stage under the FRAME row.
const STAGE_H: f32 = 772.0;

/// The page frame: background, the three columns of sections and the footer. Sections fill themselves in
/// `view::refresh`.
pub fn spawn_root(commands: &mut Commands, z: i32, simple: bool) {
    let bg = page_background(50.0, 35.0, [(0x18202B, 0.0), (0x0A0D12, 55.0), (0x06080B, 100.0)]);
    let column = |x: f32| Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(TOP_Y),
        width: px(COL_W),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let flow = |gap: f32| Node { flex_direction: FlexDirection::Column, margin: UiRect::top(px(gap)), ..default() };
    commands
        .spawn((
            crate::screens::ScreenRoot(crate::screens::Screen::Loadout),
            GlobalZIndex(z),
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            // ink and cel: the light sky under the page (text straight on the page is inked for it)
            BackgroundColor(SKY_4),
            FocusPolicy::Block,
            Interaction::default(),
        ))
        .with_children(|root| {
            root.spawn(bg);
            root.spawn((section(Section::TopBar), top_bar(84.0, 28.0)));
            root.spawn(column(LEFT_X)).with_children(|c| {
                c.spawn((section(Section::Frame), flow(0.0)));
                c.spawn((
                    section(Section::Ports),
                    Node { height: px(STAGE_H), margin: UiRect::top(px(12)), ..default() },
                ));
            });
            root.spawn(column(MID_X)).with_children(|c| {
                if simple {
                    c.spawn((section(Section::Ammo), flow(0.0)));
                    c.spawn((section(Section::Pouches), flow(18.0)));
                    c.spawn((section(Section::Rings), flow(18.0)));
                    c.spawn((section(Section::Result), flow(0.0)));
                } else {
                    c.spawn((section(Section::Mags), flow(0.0)));
                    c.spawn((section(Section::Rings), flow(18.0)));
                }
            });
            root.spawn(column(RIGHT_X)).with_children(|c| {
                c.spawn((section(Section::Armory), flow(0.0)));
                if simple {
                    c.spawn((section(Section::Armor), flow(18.0)));
                } else {
                    c.spawn((section(Section::Halo), flow(14.0)));
                }
            });
            root.spawn(super::view::footer_marker(super::Page::Inventory));
            root.spawn((
                section(Section::Popover),
                GlobalZIndex(z + 5),
                Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() },
            ));
            root.spawn((super::focus::ring(), GlobalZIndex(z + 4)));
            root.spawn((
                section(Section::Ghost),
                GlobalZIndex(z + 6),
                Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() },
            ));
        });
}

// ---------------------------------------------------------------------------------------------- data

/// What a weapon port shows (engine-free, so it is tested on its own).
#[derive(Debug, Clone, PartialEq)]
pub struct PortSummary {
    /// The gun's id and name (None: the slot is empty).
    pub gun: Option<(String, String)>,
    /// The gun preset this build is (`gun_presets.ron`), or None: CUSTOM.
    pub preset: Option<String>,
    /// Per attachment category (`AttachmentCategory::ALL` order): a part fits the gun there, and one is on.
    pub fits: [bool; 6],
    pub filled: [bool; 6],
    /// The magazines it carries: `6 × 30-RND · AP I`, `3 × 20-RND`, `4 MAGS · MIXED`.
    pub mags: String,
    /// Team deathmatch and free-for-all: the points of the gun's priced parts (None in the gun range).
    pub points: Option<u32>,
}

/// The port of weapon slot `slot`.
pub fn port_summary(
    draft: &Draft,
    data: &GameData,
    presets: &super::gun_presets::GunPresetsFile,
    slot: WeaponSlot,
) -> PortSummary {
    let Some(gun) = draft.slot_gun(slot).filter(|g| !g.is_empty()) else {
        return PortSummary {
            gun: None,
            preset: None,
            fits: [false; 6],
            filled: [false; 6],
            mags: String::new(),
            points: None,
        };
    };
    let parts = draft.slot_parts(slot);
    let specs: Vec<_> = parts.iter().filter_map(|id| data.attachment(id)).collect();
    let mut fits = [false; 6];
    let mut filled = [false; 6];
    for (i, cat) in AttachmentCategory::ALL.iter().enumerate() {
        fits[i] = !parts_for(data, gun, *cat).is_empty();
        filled[i] = specs.iter().any(|a| a.cat == *cat);
    }
    let mag_name = specs
        .iter()
        .find(|a| a.cat == AttachmentCategory::Mag)
        .map(|a| a.short_name().to_uppercase())
        .unwrap_or_else(|| "MAGS".into());
    let rules = &data.rules.weapon_slots;
    let ammo = draft.ammo();
    let spec = data.weapon(gun);
    let ammo_label = spec.and_then(|s| data.ammo_for(s, ammo)).map(|a| a.label).unwrap_or_else(|| "STD".into());
    let mags = match (&draft.fixed, slot) {
        (Some(kit), WeaponSlot::Primary) => format!("{} × {mag_name} · {ammo_label}", kit.mags),
        (_, WeaponSlot::Primary2) => format!("{} × {mag_name}", rules.primary2_mags),
        (_, WeaponSlot::Sidearm) => format!("{} × {mag_name}", rules.sidearm_mags),
        (None, WeaponSlot::Primary) => {
            let mixed = draft.mags.iter().any(|m| *m != draft.mags[0]);
            let n = draft.mags.len();
            if mixed { format!("{n} × {mag_name} · MIXED") } else { format!("{n} × {mag_name} · {ammo_label}") }
        }
    };
    let points = draft
        .fixed
        .as_ref()
        .map(|_| parts.iter().map(|id| draft.part_points(data, Some(id)).unwrap_or(0)).sum::<u32>());
    PortSummary {
        gun: Some((gun.to_string(), data.weapon(gun).map_or(gun.to_uppercase(), |w| w.name.to_uppercase()))),
        preset: presets.matching(data, gun, &parts).map(|i| presets.presets[i].name.clone()),
        fits,
        filled,
        mags,
        points,
    }
}

/// What the mode hands out every life (the MED and THROW rings, and the KNIFE port): the healing items in heal-ring
/// order and the throwables with a count, in the throwable wheel's order (the knife is its own port).
pub fn mode_kit(data: &GameData, ctx: &ScreenCtx) -> (Vec<(String, u8)>, Vec<(ThrowKind, u8)>, u8) {
    let heals = data.items.kit(ctx.mode).iter().map(|s| (data.items.spec(s).id.clone(), s.count)).collect();
    let throws: ThrowKit = match ctx.variant.and_then(|v| data.rules.variant(v)) {
        Some(v) => v.throwables,
        None => data.rules.throw_kit(ctx.mode),
    };
    let wheel = ThrowKind::ALL
        .into_iter()
        .filter(|k| *k != ThrowKind::Knife)
        .map(|k| (k, throws.get(k)))
        .filter(|(_, n)| *n > 0)
        .collect();
    (heals, wheel, throws.get(ThrowKind::Knife))
}

/// A throwable's short name on its socket.
pub fn throw_label(k: ThrowKind) -> &'static str {
    match k {
        ThrowKind::Smoke => "SMOKE",
        ThrowKind::Molotov => "MOLOTOV",
        ThrowKind::Grenade => "FRAG",
        ThrowKind::Knife => "LINK SPIKE",
        ThrowKind::Emp => "EMP",
        ThrowKind::Gas => "GAS",
    }
}

// ---------------------------------------------------------------------------------------------- looks

/// A port: slate glass with cut corners; the picked weapon slot in the optic teal.
const PORT: Looks = Looks::new(
    Look::new(hexa(0x090D11, 0.84), white_on(0.16, 0.06), TEXT_HI),
    Look::new(hexa(0x0E141A, 0.92), white_on(0.32, 0.10), TEXT_HI),
    Look::new(hexa(0x4284E0, 0.14), TEAL, TEXT_HI),
);

/// The ports' and sockets' small labels (`PRIMARY`, `HALO`).
fn port_label(f: &UiFonts, s: &str) -> impl Bundle {
    (f.text(s.to_string(), Face::Display, 700, 12.0, TEXT_MID, 0.18), TextLayout::no_wrap())
}

fn abs_node(left: f32, top: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    }
}

impl View<'_> {
    // ------------------------------------------------------------------------------------------ the frame

    /// The frame's body on its stand, with the ports around it.
    pub(super) fn ports(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let frame_id = self.data.frames.offered_or_default(&d.frame).to_string();
        p.spawn(panel(Node { width: percent(100), height: percent(100), ..default() })).with_children(|stage| {
            // The stand's glow, then the body.
            stage.spawn((
                abs_node(146.0, 330.0, 300.0, 70.0),
                BackgroundGradient::from(bevy::ui::RadialGradient::new(
                    bevy::ui::UiPosition::CENTER,
                    bevy::ui::RadialGradientShape::FarthestSide,
                    vec![
                        bevy::ui::ColorStop::new(hexa(0x4284E0, 0.22), percent(0)),
                        bevy::ui::ColorStop::new(hexa(0x4284E0, 0.0), percent(100)),
                    ],
                )),
                Pickable::IGNORE,
            ));
            if let Some(pic) = self.inv.frame(&frame_id) {
                stage.spawn(pic.placed(146.0, 16.0, 300.0, 370.0));
            }
            let name = self.data.frames.offered(&frame_id).map_or(frame_id.to_uppercase(), |s| s.name.clone());
            stage.spawn((
                Node { position_type: PositionType::Absolute, left: px(16), top: px(12), ..default() },
                children![
                    port_label(f, "FRAME"),
                    (f.text(name, Face::Display, 700, 30.0, TEXT_HI, 0.02), TextLayout::no_wrap()),
                ],
            ));
            self.halo_port(stage);
            self.small_port(stage, (16.0, 250.0, 168.0), "SPIKE", self.inv.throw(ThrowKind::Knife), "LINK SPIKE", {
                let (_, _, knives) = mode_kit(self.data, &self.ctx);
                format!("× {knives} · SLASH AND THROW")
            });
            self.small_port(
                stage,
                (408.0, 140.0, 168.0),
                "RIG",
                self.inv.gear("rig"),
                "MODE KIT",
                "THE MODE HANDS IT OUT".into(),
            );
            self.small_port(
                stage,
                (408.0, 240.0, 168.0),
                "BACKPACK",
                self.inv.gear("backpack"),
                "—",
                "EXTRACTION ONLY".into(),
            );
            for (i, slot) in WeaponSlot::ALL.into_iter().enumerate() {
                self.weapon_port(stage, slot, 404.0 + i as f32 * 122.0);
            }
        });
    }

    fn halo_port(&self, stage: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let halo = d.halo;
        let armor = self.data.armor.resolve_halo(&halo);
        let (name, sub) = match d.armor_tier() {
            Some(0) => ("NO HALO".to_string(), "NO SHIELD · NOTHING TO READ".to_string()),
            Some(t) => (format!("TIER {t}"), text::armor_pick_arcs(&armor.tiers).to_uppercase()),
            None => (text::halo_name(&halo, &self.data.armor), text::arcs_line(&armor.tiers).to_uppercase()),
        };
        let top = halo.tier_range(&self.data.armor).map_or(0, |(_, hi)| hi);
        stage
            .spawn((
                abs_node(408.0, 12.0, 168.0, 118.0),
                BackgroundColor(Color::NONE),
                Cut::colors(CutSize::M, hexa(0x090D11, 0.84), white_on(0.16, 0.06)),
            ))
            .with_children(|b| {
                b.spawn((
                    Node { position_type: PositionType::Absolute, left: px(10), top: px(8), ..default() },
                    children![port_label(f, "HALO")],
                ));
                b.spawn(Node { position_type: PositionType::Absolute, left: px(8), top: px(28), ..default() })
                    .with_children(|w| {
                        let look = HaloLook {
                            tiers: armor.tiers,
                            colors: armor.tiers.map(|_, t| tier_color(*t)),
                            weight: armor.weight_class,
                            cells: armor.power_cells,
                            accent: tier_color(top),
                            centre: Centre::Nothing,
                            letters: false,
                            selected: None,
                        };
                        spawn_halo(w, self.halo, f, &look, 56.0);
                    });
                b.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(70),
                    top: px(30),
                    right: px(8),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|t| {
                    t.spawn((f.text(name, Face::Display, 700, 19.0, TEXT_HI, 0.02), TextLayout::no_wrap()));
                    t.spawn(f.text(sub, Face::Display, 600, 11.0, TEXT_MID, 0.06));
                });
                b.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(10),
                        bottom: px(8),
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        f.text("OTHERS SEE", Face::Display, 600, 11.0, TEXT_LOW, 0.12),
                        f.text(
                            armor.weight_class.label().to_uppercase(),
                            Face::Display,
                            700,
                            13.0,
                            if top == 0 { TEXT_MID } else { tier_color(top) },
                            0.08
                        ),
                        weight_squares(weight_lit(armor.weight_class)),
                    ],
                ));
            });
    }

    /// A small port: a picture, a name and a line (KNIFE, RIG, BACKPACK).
    fn small_port(
        &self,
        stage: &mut ChildSpawnerCommands,
        (left, top, width): (f32, f32, f32),
        label: &str,
        img: Option<&Pic>,
        name: &str,
        sub: String,
    ) {
        let f = self.fonts;
        stage
            .spawn((
                abs_node(left, top, width, 92.0),
                Cut::colors(CutSize::M, hexa(0x090D11, 0.84), white_on(0.16, 0.06)),
            ))
            .with_children(|b| {
                b.spawn((
                    Node { position_type: PositionType::Absolute, left: px(10), top: px(8), ..default() },
                    children![port_label(f, label)],
                ));
                if let Some(pic) = img {
                    b.spawn(pic.placed(8.0, 28.0, 54.0, 54.0));
                }
                b.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(68),
                    top: px(32),
                    right: px(6),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|t| {
                    t.spawn((f.text(name.to_string(), Face::Display, 700, 18.0, TEXT_HI, 0.02), TextLayout::no_wrap()));
                    t.spawn(f.text(sub, Face::Display, 600, 10.5, TEXT_MID, 0.06));
                });
            });
    }

    /// A weapon port: the gun, its preset, its part slots, its magazines, its points and EDIT.
    fn weapon_port(&self, stage: &mut ChildSpawnerCommands, slot: WeaponSlot, top: f32) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let node = abs_node(16.0, top, COL_W - 32.0, 112.0);
        let label = format!("{} {}", slot.label(), slot.number());
        if !d.carries(slot) {
            stage.spawn((node, Cut::colors(CutSize::M, hexa(0x090D11, 0.5), white_on(0.10, 0.03)))).with_children(
                |b| {
                    b.spawn((
                        Node { position_type: PositionType::Absolute, left: px(12), top: px(10), ..default() },
                        children![port_label(f, &label)],
                    ));
                    b.spawn((
                        Node { position_type: PositionType::Absolute, left: px(12), top: px(44), ..default() },
                        children![f.text("NOT IN THIS MODE", Face::Display, 600, 18.0, TEXT_LOW, 0.06)],
                    ));
                },
            );
            return;
        }
        let s = port_summary(d, self.data, &self.edit.guns, slot);
        let on = d.editing == slot;
        let mut port = stage.spawn((
            Button,
            Act::EditSlot(slot),
            Focusable,
            node,
            PORT,
            Active(on),
            Cut::looks(CutSize::M),
            RelativeCursorPosition::default(),
        ));
        port.with_children(|b| {
            b.spawn((
                Node { position_type: PositionType::Absolute, left: px(12), top: px(9), ..default() },
                children![port_label(f, &label)],
            ));
            let Some((gun, name)) = &s.gun else {
                b.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(12),
                        top: px(40),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    children![
                        f.text("EMPTY", Face::Display, 700, 22.0, TEXT_MID, 0.04),
                        f.text("PICK A GUN IN THE ARMORY", Face::Display, 600, 12.0, TEXT_LOW, 0.1),
                    ],
                ));
                return;
            };
            if let Some(pic) = self.inv.gun(gun) {
                b.spawn(pic.placed(10.0, 28.0, 196.0, 76.0));
            } else if let Some(icon_id) = super::view::silhouette(gun) {
                b.spawn((
                    ImageNode::new(self.images.icon(icon_id)).with_color(BONE),
                    abs_node(10.0, 40.0, 190.0, 50.0),
                ));
            }
            b.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(218),
                top: px(10),
                right: px(110),
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            })
            .with_children(|c| {
                c.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn((f.text(name.clone(), Face::Display, 700, 22.0, TEXT_HI, 0.02), TextLayout::no_wrap()));
                    if let Some(pts) = s.points {
                        r.spawn((
                            f.role_color(TextRole::Micro, text::points(pts), super::view::price_color(pts, false)),
                            TextLayout::no_wrap(),
                        ));
                    }
                });
                let preset = s.preset.clone().map_or("CUSTOM".to_string(), |n| format!("PRESET {n}"));
                c.spawn((
                    Node {
                        padding: UiRect::axes(px(6), px(1)),
                        border: UiRect::all(px(1)),
                        align_self: AlignSelf::FlexStart,
                        ..default()
                    },
                    BorderColor::all(if s.preset.is_some() { TEAL } else { STROKE_MID }),
                    BackgroundColor(if s.preset.is_some() { TEAL_GLASS } else { Color::NONE }),
                    children![(
                        f.text(
                            preset,
                            Face::Display,
                            700,
                            12.0,
                            if s.preset.is_some() { TEAL_INK } else { TEXT_MID },
                            0.08
                        ),
                        TextLayout::no_wrap()
                    )],
                ));
                c.spawn(Node { column_gap: px(3), ..default() }).with_children(|chips| {
                    for (i, cat) in AttachmentCategory::ALL.iter().enumerate() {
                        let lit = s.filled[i];
                        let ink = if !s.fits[i] {
                            W18
                        } else if lit {
                            TEAL_INK
                        } else {
                            TEXT_LOW
                        };
                        chips.spawn((
                            Node {
                                width: px(38),
                                height: px(18),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(if lit { translucent(TEAL, 0.55) } else { STROKE_MID }),
                            BackgroundColor(if lit { translucent(TEAL, 0.10) } else { Color::NONE }),
                            children![f.text(part_abbr(*cat), Face::Display, 700, 10.0, ink, 0.06)],
                        ));
                    }
                });
            });
            b.spawn((
                Node { position_type: PositionType::Absolute, right: px(110), bottom: px(10), ..default() },
                children![(
                    f.text(s.mags.clone(), Face::Display, 700, 12.0, AMMO_STANDARD_INK, 0.06),
                    TextLayout::no_wrap()
                )],
            ));
            b.spawn((
                Button,
                Act::OpenGunEdit(slot),
                Focusable,
                BTN_PRIMARY,
                Cut::looks(CutSize::S),
                Node { position_type: PositionType::Absolute, right: px(12), top: px(38), ..button_node(BtnSize::S) },
                children![(f.role_color(TextRole::BtnS, "EDIT ▸", BTN_PRIMARY.idle.ink), Ink)],
            ));
        });
    }

    // ------------------------------------------------------------------------------------------ on the frame

    /// The deathmatch's six magazine pouches: the reload wheel's slots, each with the magazine type and the one ammo.
    pub(super) fn pouches(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let Some(kit) = &d.fixed else { return };
        let mag = d
            .slot_parts(WeaponSlot::Primary)
            .iter()
            .filter_map(|id| self.data.attachment(id))
            .find(|a| a.cat == AttachmentCategory::Mag)
            .cloned();
        let ammo = d.ammo();
        let label = self.data.ammo_for(d.spec(self.data), ammo).map(|a| a.label).unwrap_or_else(|| "STD".into());
        p.spawn(col_header(f, "MAGAZINE POUCHES", "THE RELOAD WHEEL · THE MODE'S COUNT", TextRole::H2, 10.0));
        p.spawn(Node { column_gap: px(6), ..default() }).with_children(|row| {
            for i in 0..kit.mags as usize {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        height: px(104),
                        border: UiRect::all(px(1)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(4), px(6)),
                        ..default()
                    },
                    BackgroundColor(W03),
                    BorderColor::all(STROKE_MID),
                ))
                .with_children(|c| {
                    c.spawn((
                        Node { align_self: AlignSelf::FlexStart, ..default() },
                        children![f.text(format!("{}", i + 1), Face::Display, 700, 13.0, TEXT_MID, 0.0)],
                    ));
                    match mag.as_ref().and_then(|m| self.inv.part(&m.id)) {
                        Some(pic) => {
                            c.spawn(pic.node(40.0, 46.0));
                        }
                        None => {
                            c.spawn(icon(self.images, Icon::Mag, 36.0, BONE));
                        }
                    }
                    c.spawn((
                        f.text(label.clone(), Face::Display, 700, 12.0, ammo_color(ammo.kind), 0.06),
                        TextLayout::no_wrap(),
                    ));
                });
            }
        });
        let mag_name = mag.map_or("MAGAZINE".to_string(), |m| m.display_name().to_uppercase());
        p.spawn((
            f.role(TextRole::Micro, format!("{mag_name} · FULL AT SPAWN · NO COUNT SHOWN: MAG CHECK FOR AN ESTIMATE")),
            Node { margin: UiRect::top(px(6)), ..default() },
        ));
    }

    /// The MED ring (the heal ring, B) and the THROW ring (the throwable wheel, 4): what the mode hands out.
    pub(super) fn rings(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let (heals, throws, _) = mode_kit(self.data, &self.ctx);
        p.spawn(col_header(f, "QUICK RINGS", "THE HEAL RING (B) AND THE THROWABLE WHEEL (4)", TextRole::H2, 6.0));
        p.spawn(Node { column_gap: px(24), justify_content: JustifyContent::Center, ..default() }).with_children(
            |row| {
                let heal_items: Vec<(Option<Pic>, String, u8)> = heals
                    .iter()
                    .map(|(id, n)| {
                        let label = self
                            .data
                            .items
                            .items
                            .iter()
                            .find(|i| i.id == *id)
                            .map_or(id.to_uppercase(), |i| i.label.clone());
                        (self.inv.item(id).cloned(), label, *n)
                    })
                    .collect();
                self.ring(row, "MED", "B", &heal_items);
                let throw_items: Vec<(Option<Pic>, String, u8)> = throws
                    .iter()
                    .map(|(k, n)| (self.inv.throw(*k).cloned(), throw_label(*k).to_string(), *n))
                    .collect();
                self.ring(row, "THROW", "4", &throw_items);
            },
        );
    }

    /// One ring: its sockets clockwise from the top, the key and the title in the middle.
    fn ring(&self, row: &mut ChildSpawnerCommands, title: &str, key: &str, items: &[(Option<Pic>, String, u8)]) {
        let f = self.fonts;
        const SIZE: f32 = 220.0;
        const R: f32 = 78.0;
        const SOCK: f32 = 56.0;
        let n = items.len().max(4);
        row.spawn(Node { width: px(SIZE), height: px(SIZE), ..default() }).with_children(|w| {
            w.spawn((
                BorderColor::all(white_on(0.14, 0.0)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(SIZE / 2.0 - R),
                    top: px(SIZE / 2.0 - R),
                    width: px(R * 2.0),
                    height: px(R * 2.0),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
            ));
            w.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(SIZE / 2.0 - 40.0),
                    top: px(SIZE / 2.0 - 30.0),
                    width: px(80),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![
                    keycap(f, key, KeyStyle::Ghost, 20.0),
                    f.text(title.to_string(), Face::Display, 700, 15.0, TEXT_HI, 0.12)
                ],
            ));
            for i in 0..n {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / n as f32;
                let (x, y) = (SIZE / 2.0 + R * a.cos() - SOCK / 2.0, SIZE / 2.0 + R * a.sin() - SOCK / 2.0);
                let item = items.get(i);
                w.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(x),
                        top: px(y),
                        width: px(SOCK),
                        height: px(SOCK),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::MAX,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(if item.is_some() { hex(0x18222A) } else { Color::NONE }),
                    BorderColor::all(if item.is_some() { white_on(0.22, 0.0) } else { white_on(0.10, 0.0) }),
                ))
                .with_children(|s| {
                    let Some((img, label, count)) = item else { return };
                    match img {
                        Some(pic) => {
                            s.spawn(pic.node(36.0, 36.0));
                        }
                        None => {
                            s.spawn(f.text(
                                label.chars().take(4).collect::<String>(),
                                Face::Display,
                                700,
                                12.0,
                                TEXT_HI,
                                0.04,
                            ));
                        }
                    }
                    s.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(-6),
                            bottom: px(-4),
                            padding: UiRect::horizontal(px(4)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(7)),
                            ..default()
                        },
                        BackgroundColor(BG0),
                        BorderColor::all(white_on(0.25, 0.0)),
                        children![f.text(format!("{count}"), Face::Display, 700, 12.0, TEXT_HI, 0.0)],
                    ));
                });
            }
        });
    }

    // ------------------------------------------------------------------------------------------ the armory

    /// The guns the picked weapon slot takes (and NONE for PRIMARY 2 and the SIDEARM): a click puts one in the slot.
    pub(super) fn armory(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let locked = d.locked.is_some();
        let micro = format!("{} · {} · NOTHING AT RISK", d.editing.label(), self.ctx.note);
        p.spawn(col_header(f, "ARMORY", &micro, TextRole::H2, 10.0));
        let none = d.editing != WeaponSlot::Primary && !locked;
        p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(6), ..default() }).with_children(
            |g| {
                // The guns the frame takes in this slot (a melee-only frame: none).
                for (i, w) in d.tab_guns(self.data).into_iter().filter(|(_, w)| !locked || w.id == d.weapon) {
                    let on = w.id == d.gun();
                    let mut tile = g.spawn((
                        Button,
                        Act::Weapon(i),
                        Focusable,
                        Node { width: px(193), height: px(92), border: UiRect::all(px(1)), ..default() },
                        CARD,
                        Active(on),
                        Cut::looks(CutSize::S),
                    ));
                    tile.with_children(|t| {
                        if let Some(pic) = self.inv.gun(&w.id) {
                            t.spawn(pic.placed(8.0, 6.0, 177.0, 58.0));
                        }
                        t.spawn((
                            Node { position_type: PositionType::Absolute, left: px(8), bottom: px(6), ..default() },
                            children![(
                                f.text(w.name.to_uppercase(), Face::Display, 700, 14.0, TEXT_HI, 0.04),
                                TextLayout::no_wrap()
                            )],
                        ));
                    });
                }
                if none {
                    let on = d.gun().is_empty();
                    g.spawn((
                        Button,
                        Act::NoGun,
                        Focusable,
                        Node {
                            width: px(193),
                            height: px(92),
                            border: UiRect::all(px(1)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::horizontal(px(12)),
                            ..default()
                        },
                        CARD,
                        Active(on),
                        Cut::looks(CutSize::S),
                        children![
                            f.text("NONE", Face::Display, 700, 18.0, TEXT_MID, 0.04),
                            f.text("LEAVE THE SLOT EMPTY", Face::Display, 600, 10.0, TEXT_LOW, 0.1),
                        ],
                    ));
                }
            },
        );
    }
}

/// A part category's three letters on a port.
pub fn part_abbr(cat: AttachmentCategory) -> &'static str {
    match cat {
        AttachmentCategory::Optic => "OPT",
        AttachmentCategory::Stock => "STK",
        AttachmentCategory::Mag => "MAG",
        AttachmentCategory::Under => "UND",
        AttachmentCategory::Side => "SID",
        AttachmentCategory::Muzzle => "MZL",
    }
}

/// The STD ammo's ink on a port line (ammo colours are per type; the line names the loadout's).
const AMMO_STANDARD_INK: Color = TEXT_MID;

#[cfg(test)]
mod tests {
    use super::super::gun_presets::GunPresetsFile;
    use super::*;
    use std::collections::BTreeMap;

    fn deathmatch(d: &GameData) -> Draft {
        let c = crate::config::loadout_choice(&crate::loadout::tests::plain_cli(), d);
        Draft::from_choice(&c, &BTreeMap::new(), d, d.rules.fixed_loadout(vetf_net::MatchMode::Tdm).cloned())
            .for_mode(d, vetf_net::MatchMode::Tdm)
    }

    /// A weapon port: the gun, the preset it is (or CUSTOM), its six slots (lit where a part is on, dim where no part
    /// fits) and the magazines the mode gives it; the parts' points in a deathmatch.
    #[test]
    fn a_weapon_port_sums_up_its_gun() {
        let d = GameData::embedded();
        let mut dr = deathmatch(&d);
        let mut presets = GunPresetsFile::default();
        let p = port_summary(&dr, &d, &presets, WeaponSlot::Primary);
        assert_eq!(p.gun, Some(("ar7_mako".into(), "AR-7 MAKO".into())));
        assert_eq!(p.preset, None, "CUSTOM: no preset saved yet");
        assert_eq!(p.fits, [true; 6], "every slot takes a part on the Mako");
        assert_eq!(p.filled, [true, true, true, false, false, false], "holo, stock, magazine");
        assert_eq!(p.mags, "6 × 30-RND · STD");
        assert_eq!(p.points, Some(0));
        presets.save_as(&d, "ar7_mako", &dr.slot_parts(WeaponSlot::Primary), "plain");
        assert_eq!(port_summary(&dr, &d, &presets, WeaponSlot::Primary).preset.as_deref(), Some("PLAIN"));
        // a T2 grip costs a point and lights the under rail
        dr.set_part(AttachmentCategory::Under, Some("grip_t2"), &d);
        let p = port_summary(&dr, &d, &presets, WeaponSlot::Primary);
        assert_eq!((p.filled[3], p.points, p.preset), (true, Some(1), None));
        // the sidearm: three magazines; no PRIMARY 2 in team deathmatch
        let s = port_summary(&dr, &d, &presets, WeaponSlot::Sidearm);
        assert_eq!(s.mags, "3 × 20-RND");
        assert!(!s.fits[1], "a pistol takes no stock");
        assert!(!dr.carries(WeaponSlot::Primary2));
        assert_eq!(port_summary(&dr, &d, &presets, WeaponSlot::Primary2).gun, None);
    }

    /// The rings show what the mode hands out: team deathmatch's two trauma kits and three halo cells, and its
    /// throwables (the knife has its own port); the gun range's five healing items.
    #[test]
    fn the_rings_are_the_modes_kit() {
        let d = GameData::embedded();
        let tdm = ScreenCtx::for_mode(&d, true, Some(vetf_net::MatchMode::Tdm));
        let (heals, throws, knives) = mode_kit(&d, &tdm);
        assert_eq!(heals, [("trauma_kit".to_string(), 2), ("halo_cell".to_string(), 3)]);
        assert!(throws.iter().all(|(k, n)| *k != ThrowKind::Knife && *n > 0));
        assert_eq!(
            throws.iter().find(|(k, _)| *k == ThrowKind::Smoke).map(|t| t.1),
            Some(d.rules.tdm.throwables.smoke)
        );
        assert_eq!(knives, d.rules.tdm.throwables.knife);
        let range = ScreenCtx::for_mode(&d, true, Some(vetf_net::MatchMode::Range));
        assert_eq!(mode_kit(&d, &range).0.len(), 5);
    }
}
