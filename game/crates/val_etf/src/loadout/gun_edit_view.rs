//! GUN EDIT (design/systems/INVENTORY.md section 11; DESIGN_DELTAS 79): one gun's parts, opened with EDIT on a weapon
//! port of the INVENTORY page and closed with BACK or Esc (the edits stay in the draft; the INVENTORY applies them as
//! it always has).
//!
//! - **Left:** the slot chips and the guns of the edited slot, the gun's real model with its part hotspots, the six
//!   part cards (a click opens the part list over the model) and the stats: the Loadout screen's weapon column.
//! - **Right:** the **gun presets** of this gun (`gun_presets.ron`: SAVE over the preset the build came from, SAVE AS
//!   a new name, LOAD, DELETE) and the **recoil shape**: the gun's own pattern (`recoil_patterns.ron`) for one
//!   magazine, the default build as a ghost and this build's scaled by its stocks (the climb) and grips (the sweep).

use super::focus::Focusable;
use super::gun_presets::NAME_MAX;
use super::model::{normalize_parts, weapon_stats};
use super::view::{Section, View, col_header, section};
use super::{Act, GunNameField};
use crate::ui_kit::*;
use bevy::prelude::*;
use bevy::text::{EditableText, LetterSpacing, TextCursorStyle};
use bevy::ui::{FocusPolicy, RelativeCursorPosition};
use vetf_sim::GameData;
use vetf_sim::data::{RecoilSpec, WeaponSpec};

/// The weapon column's left edge (the part list anchors to it) and the right column.
pub const WEAPON_LEFT: f32 = 48.0;
const RIGHT_X: f32 = 944.0;
const RIGHT_W: f32 = 928.0;

pub fn spawn_root(commands: &mut Commands, z: i32) {
    let bg = page_background(50.0, 35.0, [(0x18202B, 0.0), (0x0A0D12, 55.0), (0x06080B, 100.0)]);
    commands
        .spawn((
            crate::screens::ScreenRoot(crate::screens::Screen::GunEdit),
            GlobalZIndex(z),
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            // ink and cel: the light sky under the page (text straight on the page is inked for it)
            BackgroundColor(SKY_4),
            FocusPolicy::Block,
            Interaction::default(),
        ))
        .with_children(|root| {
            root.spawn(bg);
            root.spawn((section(Section::GunTopBar), top_bar(84.0, 28.0)));
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(WEAPON_LEFT),
                top: px(108),
                width: px(872),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|w| {
                w.spawn((section(Section::Tabs), Node { height: px(62), column_gap: px(6), ..default() }));
                let fill = || Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                };
                w.spawn((
                    Node {
                        height: px(430),
                        margin: UiRect::top(px(10)),
                        border: UiRect::all(px(1)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor::all(STROKE),
                    BackgroundColor(PREVIEW_BG),
                ))
                .with_children(|b| {
                    b.spawn((
                        super::gun_preview::PreviewViewport,
                        RelativeCursorPosition::default(),
                        FocusPolicy::Pass,
                        fill(),
                    ));
                    b.spawn((section(Section::Preview), fill()));
                });
                w.spawn((
                    section(Section::Slots),
                    Node { height: px(76), margin: UiRect::top(px(10)), column_gap: px(6), ..default() },
                ));
                w.spawn((section(Section::Stats), Node { margin: UiRect::top(px(10)), ..default() }));
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(RIGHT_X),
                top: px(108),
                width: px(RIGHT_W),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|c| {
                c.spawn((section(Section::GunPresets), Node { flex_direction: FlexDirection::Column, ..default() }));
                c.spawn((
                    section(Section::Recoil),
                    Node { flex_direction: FlexDirection::Column, margin: UiRect::top(px(18)), ..default() },
                ));
            });
            root.spawn(super::view::footer_marker(super::Page::GunEdit));
            root.spawn((
                section(Section::GunPopover),
                GlobalZIndex(z + 5),
                Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() },
            ));
            root.spawn((super::focus::ring(), GlobalZIndex(z + 4)));
        });
}

// ---------------------------------------------------------------------------------------------- recoil shape

/// The recoil shape of one magazine (engine-free, tested): the cumulative view kicks after each shot, as
/// (sweep right, climb up) in degrees, `shots` long (the first point is the aim before the first shot). `climb` and
/// `sweep` are the build's multipliers on the pattern's pitch and yaw (1.0 = the stock pattern; stocks scale the
/// climb, grips the sweep). A gun with one fixed kick a shot (the bolt rifles) climbs by it every shot.
pub fn recoil_shape(data: &GameData, spec: &WeaponSpec, climb: f32, sweep: f32, shots: u32) -> Vec<Vec2> {
    let mut at = Vec2::ZERO;
    let mut out = vec![at];
    for shot in 1..shots.max(1) {
        let (pitch, yaw) = match &spec.recoil {
            RecoilSpec::Pattern(p) => data.recoil_patterns.get(&p.pattern).map_or((0.0, 0.0), |pat| pat.kick(shot)),
            RecoilSpec::Kick(k) => (k.kick_pitch_deg, k.kick_yaw_deg),
        };
        at += Vec2::new(yaw * sweep, pitch * climb);
        out.push(at);
    }
    out
}

impl View<'_> {
    /// GUN EDIT's top bar: the title, where it was opened from, the points (deathmatch) and BACK.
    pub(super) fn gun_top_bar(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        p.spawn(f.role(TextRole::ScreenTitle, "GUN EDIT"));
        let gun = d.gun_spec(self.data).map_or("EMPTY".to_string(), |w| w.name.to_uppercase());
        p.spawn((
            f.text(format!("INVENTORY / {} / {gun}", d.editing.label()), Face::Display, 700, 16.0, TEAL, 0.14),
            TextLayout::no_wrap(),
        ));
        p.spawn(spacer());
        if self.ctx.simple()
            && let Some(budget) = self.ctx.budget
        {
            let used = d.gear(self.data).total();
            p.spawn((
                f.text(
                    super::text::points_total(used, budget),
                    Face::Display,
                    700,
                    16.0,
                    if used > budget { BAD } else { TEXT_HI },
                    0.0,
                ),
                TextLayout::no_wrap(),
            ));
        }
        p.spawn((
            f.role(TextRole::Hint, "Changes go into the loadout; CONFIRM on the inventory applies them"),
            TextLayout::no_wrap(),
        ));
        p.spawn((Act::CloseGunEdit, Focusable, button_with_key(f, "BACK", "ESC", BtnKind::Normal, BtnSize::M)));
    }

    /// The gun's presets: this build's name (or CUSTOM), SAVE / SAVE AS, and every preset of this gun with LOAD and
    /// DELETE (in a deathmatch, with its points).
    pub(super) fn gun_presets(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let gun = d.gun().to_string();
        let name = self.data.weapon(&gun).map_or("EMPTY SLOT".to_string(), |w| w.name.to_uppercase());
        p.spawn(col_header(f, "GUN PRESETS", &format!("{name} · SAVED IN GUN_PRESETS.RON"), TextRole::H2, 10.0));
        if gun.is_empty() || d.locked.is_some() {
            let why =
                if gun.is_empty() { "PICK A GUN FOR THIS SLOT FIRST" } else { "THE VARIANT'S OWN GUN: NO PRESETS" };
            p.spawn(f.role(TextRole::Desc, why));
            return;
        }
        let guns = &self.edit.guns;
        let parts = d.gun_parts();
        let current = guns.matching(self.data, &gun, &parts);
        let last = self.st.gun_preset.filter(|i| guns.presets.get(*i).is_some_and(|g| g.weapon == gun));
        // This build: its preset's name, or CUSTOM; SAVE writes over the preset it came from.
        p.spawn(panel(Node {
            padding: UiRect::axes(px(16), px(12)),
            column_gap: px(12),
            align_items: AlignItems::Center,
            ..default()
        }))
        .with_children(|r| {
            r.spawn(f.role(TextRole::Lbl, "THIS BUILD"));
            let (label, ink) = match current {
                Some(i) => (guns.presets[i].name.clone(), TEAL_INK),
                None => ("CUSTOM".to_string(), TEXT_MID),
            };
            r.spawn((f.text(label, Face::Display, 700, 22.0, ink, 0.04), TextLayout::no_wrap()));
            r.spawn(spacer());
            if self.st.gun_name {
                r.spawn((
                    GunNameField,
                    Node {
                        width: px(220),
                        height: px(36),
                        padding: UiRect::horizontal(px(10)),
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BorderColor::all(TEAL),
                    BackgroundColor(K45),
                    EditableText { allow_newlines: false, max_characters: Some(NAME_MAX), ..default() },
                    f.role_font(TextRole::Chip),
                    TextColor(TEXT_HI),
                    LetterSpacing::Px(TextRole::Chip.spacing_px()),
                    TextCursorStyle { color: TEAL, ..default() },
                ));
                r.spawn(f.role(TextRole::Micro, "ENTER SAVES · ESC CANCELS"));
            } else {
                let save_target = last.filter(|i| Some(*i) != current);
                let mut save = r.spawn((Act::GunPresetSave, Focusable, button(f, "SAVE", BtnKind::Normal, BtnSize::S)));
                if save_target.is_none() {
                    save.insert(Disabled);
                }
                r.spawn((Act::GunPresetSaveAs, Focusable, button(f, "SAVE AS…", BtnKind::Primary, BtnSize::S)));
            }
        });
        let list: Vec<_> = guns.for_gun(&gun).collect();
        if list.is_empty() {
            p.spawn((
                f.role(TextRole::Desc, "No presets for this gun yet: SAVE AS names this build."),
                Node { margin: UiRect::top(px(10)), ..default() },
            ));
        }
        for (i, preset) in list {
            let on = current == Some(i);
            let mut probe = d.clone();
            probe.apply_gun_preset(&preset.weapon, &preset.parts, self.data);
            let pts = self.ctx.budget.map(|b| (probe.gear(self.data).total(), b));
            p.spawn((
                Node {
                    margin: UiRect::top(px(8)),
                    padding: UiRect::axes(px(14), px(10)),
                    column_gap: px(12),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(if on { translucent(TEAL, 0.08) } else { W03 }),
                BorderColor::all(if on { TEAL } else { STROKE_MID }),
            ))
            .with_children(|row| {
                row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_grow: 1.0, ..default() })
                    .with_children(|c| {
                        c.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() })
                            .with_children(|t| {
                                t.spawn((
                                    f.text(preset.name.clone(), Face::Display, 700, 20.0, TEXT_HI, 0.04),
                                    TextLayout::no_wrap(),
                                ));
                                if on {
                                    t.spawn(tag(f, "EQUIPPED", TEAL, true));
                                }
                                if Some(i) == last && !on {
                                    t.spawn(tag(f, "EDITED", WARN, true));
                                }
                            });
                        let names: Vec<String> =
                            normalize_parts(self.data, &preset.weapon, Some(preset.parts.as_slice()))
                                .iter()
                                .filter_map(|id| self.data.attachment(id))
                                .map(|a| a.short_name().to_uppercase())
                                .collect();
                        c.spawn(f.text(names.join(" · "), Face::Display, 600, 12.0, TEXT_MID, 0.06));
                    });
                if let Some((used, budget)) = pts {
                    row.spawn((
                        f.role_color(
                            TextRole::Micro,
                            format!("{used} / {budget} PTS"),
                            if used > budget { BAD } else { TEXT_MID },
                        ),
                        TextLayout::no_wrap(),
                    ));
                }
                let mut load =
                    row.spawn((Act::GunPreset(i), Focusable, button(f, "LOAD", BtnKind::Normal, BtnSize::Xs)));
                if on {
                    load.insert(Disabled);
                }
                row.spawn((Act::GunPresetDelete(i), Focusable, button(f, "DELETE", BtnKind::Danger, BtnSize::Xs)));
            });
        }
    }

    /// The recoil shape: the default build as a ghost, this build in the optic teal.
    pub(super) fn recoil(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        let Some(spec) = d.gun_spec(self.data) else { return };
        let stats = weapon_stats(self.data, spec, &d.equipped_all(self.data));
        let base_parts: Vec<_> =
            normalize_parts(self.data, &spec.id, None).iter().filter_map(|id| self.data.attachment(id)).collect();
        let base = weapon_stats(self.data, spec, &base_parts);
        let shots = u32::from(stats.mag.clamp(1, 60));
        let ghost = recoil_shape(self.data, spec, base.recoil_v / 100.0, base.recoil_h / 100.0, shots);
        let now = recoil_shape(self.data, spec, stats.recoil_v / 100.0, stats.recoil_h / 100.0, shots);
        let micro = format!(
            "ONE MAGAZINE · CLIMB {:.0} % · SWEEP {:.0} % OF THE DEFAULT BUILD",
            stats.recoil_v / base.recoil_v.max(1e-3) * 100.0,
            stats.recoil_h / base.recoil_h.max(1e-3) * 100.0
        );
        p.spawn(col_header(f, "RECOIL SHAPE", &micro, TextRole::H2, 10.0));
        const W: f32 = 928.0;
        const H: f32 = 300.0;
        // Fit both shapes: degrees to px, the first shot at the bottom centre.
        let all = ghost.iter().chain(now.iter());
        let (mut max_x, mut max_y) = (0.5f32, 0.5f32);
        for v in all {
            max_x = max_x.max(v.x.abs());
            max_y = max_y.max(v.y);
        }
        let scale = ((W / 2.0 - 30.0) / max_x).min((H - 40.0) / max_y).min(24.0);
        let to = |v: &Vec2| Vec2::new(W / 2.0 + v.x * scale, H - 20.0 - v.y * scale);
        p.spawn(panel(Node { width: px(W), height: px(H), ..default() })).with_children(|b| {
            b.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(W / 2.0),
                    top: px(10),
                    bottom: px(10),
                    width: px(1),
                    ..default()
                },
                BackgroundColor(W06),
            ));
            for (pts, color, size) in [(&ghost, TEXT_LOW, 5.0), (&now, TEAL, 7.0)] {
                for v in pts {
                    let at = to(v);
                    b.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(at.x - size / 2.0),
                            top: px(at.y - size / 2.0),
                            width: px(size),
                            height: px(size),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(color),
                        Pickable::IGNORE,
                    ));
                }
            }
            b.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(16),
                    bottom: px(12),
                    column_gap: px(16),
                    ..default()
                },
                children![
                    f.role_color(TextRole::Micro, "● THIS BUILD", TEAL),
                    f.role_color(TextRole::Micro, "● DEFAULT PARTS", TEXT_LOW),
                    f.role(TextRole::Micro, "STOCKS SHORTEN THE CLIMB · GRIPS NARROW THE SWEEP"),
                ],
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Mako's T (DIRECTION_LOG 18): a stem straight up for its first fifteen rounds, then a sweep right and left;
    /// a stock shortens the stem, a grip narrows the bar, and the shape is never mirrored or shuffled.
    #[test]
    fn the_recoil_shape_is_the_patterns_t_scaled_by_the_parts() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let t = recoil_shape(&d, mako, 1.0, 1.0, 30);
        assert_eq!(t.len(), 30);
        assert_eq!(t[0], Vec2::ZERO);
        assert!(t[..15].iter().all(|v| v.x.abs() < 1e-6), "the stem climbs straight up");
        assert!(t[14].y > 12.0, "and far: {}", t[14].y);
        assert!(t[20].x > 3.0, "then sweeps right");
        assert!(t[28].x < 0.0, "and back across to the left");
        let gripped = recoil_shape(&d, mako, 1.0, 0.5, 30);
        let stocked = recoil_shape(&d, mako, 0.5, 1.0, 30);
        for i in 0..30 {
            assert!((gripped[i].x - t[i].x * 0.5).abs() < 1e-4 && (gripped[i].y - t[i].y).abs() < 1e-4);
            assert!((stocked[i].y - t[i].y * 0.5).abs() < 1e-4 && (stocked[i].x - t[i].x).abs() < 1e-4);
        }
        // the Warden: one fixed kick a shot
        let warden = d.weapon("vk50_warden").unwrap();
        let w = recoil_shape(&d, warden, 1.0, 1.0, 5);
        assert!(w.windows(2).all(|p| p[1].y > p[0].y), "every shot climbs");
    }
}
