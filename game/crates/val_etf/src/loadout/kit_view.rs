//! The deathmatch picks (team deathmatch and free-for-all, DIRECTION_LOG 17) on the INVENTORY page: the SHIELD row
//! in the armory (ONE shield tank, grade I to IV, or none, each with what it holds and weighs), the AMMO row on the
//! frame (ONE type for all six magazines, priced once) and the RESULT: the weight class, the shield's figures and the
//! points used against the mode's total. The MAG part (GUN EDIT)
//! is the magazine type everyone carries six of. Every card shows its points, in red when picking it would go over
//! the total.

use super::Act;
use super::focus::Focusable;
use super::model::{Draft, pushes_over};
use super::text::{self, Tone};
use super::view::{View, col_header, price_color, tier_looks};
use crate::ui_kit::*;
use bevy::prelude::*;
use vetf_sim::data::AmmoKind;

/// A pick card: a flex cell of a row of picks, framed in `accent` when on.
fn pick_card(act: Act, on: bool, accent: Color, border: Color) -> impl Bundle {
    let looks = Looks::new(
        Look::new(W03, white_on(0.16, 0.03), TEXT_MID),
        Look::new(W06, white_on(0.32, 0.06), TEXT_MID),
        Look::new(translucent(accent, 0.08), border, TEXT_HI),
    );
    (
        Button,
        act,
        Focusable,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::all(px(if on { 2.0 } else { 1.0 })),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(if on { looks.on.bg } else { looks.idle.bg }),
        BorderColor::all(if on { border } else { looks.idle.border }),
        looks,
        Active(on),
    )
}

impl View<'_> {
    /// Would this change take the loadout over the points total (or further over it)? A cheaper pick that
    /// still leaves it over is not marked: it is not what pushes the loadout over.
    fn over_with(&self, f: impl FnOnce(&mut Draft)) -> bool {
        let d = &self.edit.draft;
        pushes_over(self.ctx.budget, d.gear(self.data).total(), d.gear_with(self.data, f).total())
    }

    /// A card's points, always on show: `FREE` (muted), `2 PTS`; red when picking it would go over the total.
    fn price(&self, b: &mut ChildSpawnerCommands, pts: u32, over: bool) {
        b.spawn((
            self.fonts.role_color(TextRole::Micro, text::points(pts), price_color(pts, over)),
            TextLayout::no_wrap(),
        ));
    }

    /// SHIELD: ONE row of tanks, from none to grade IV, in their fuel's colours.
    pub(super) fn armor(&self, p: &mut ChildSpawnerCommands) {
        let f = self.fonts;
        let d = &self.edit.draft;
        // A variant's own loadout (SKYSHOT): what everyone carries besides the picks, and no points.
        if let Some((v, own)) = self.ctx.variant.zip(self.ctx.variant_loadout(self.data)) {
            let throws = self.data.rules.variant(v).map_or(0, |r| r.throwables.total());
            let shield = if own.shield { "SHIELD" } else { "NO SHIELD" };
            let throws = if throws == 0 { " · NO THROWABLES" } else { "" };
            p.spawn(col_header(f, "THE VARIANT'S OWN", v.label(), TextRole::H2, 10.0));
            p.spawn(f.role(TextRole::Desc, format!("{shield} · STANDARD AMMO{throws}")));
            p.spawn(f.role(TextRole::Micro, "THE SAME FOR EVERYONE · NO POINTS"));
            return;
        }
        let current = d.tank.grade;
        // No tank has no colour of its own: a quiet grey that still reads on the dark panel
        let pick_color = |t: u8| if t == 0 { TEXT_MID } else { tier_color(t) };
        p.spawn(col_header(f, "SHIELD", "BURNS LIQUID FUEL · VIALS REFILL IT", TextRole::H2, 10.0));
        p.spawn(Node { height: px(104), column_gap: px(6), ..default() }).with_children(|row| {
            row.spawn(Node { flex_grow: 1.0, height: percent(100), column_gap: px(6), ..default() }).with_children(
                |cards| {
                    for t in 0..=vetf_sim::shield::GRADES {
                        let on = current == t;
                        let c = pick_color(t);
                        let weight = self.data.shield.weight(t);
                        let points = d.fixed.as_ref().map_or(0, |k| k.tank_points(t));
                        let over = !on && self.over_with(|x| _ = x.set_tank(t));
                        let mut card = cards.spawn(pick_card(Act::Tank(t), on, c, c));
                        card.insert(tier_looks(c)).insert(BackgroundColor(if on {
                            tier_looks(c).on.bg
                        } else {
                            Color::NONE
                        }));
                        card.with_children(|b| {
                            b.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() })
                                .with_children(|l| {
                                    l.spawn((
                                        Node { width: px(12), height: px(12), ..default() },
                                        BackgroundColor(c),
                                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                                    ));
                                    l.spawn(f.role_color(TextRole::TierBox, if t == 0 { "NONE" } else { text::grade_numeral(t) }, c));
                                    l.spawn(spacer());
                                    self.price(l, points, over);
                                });
                            b.spawn((
                                f.role_color(TextRole::Chip, weight.label(), if on { TEXT_HI } else { TEXT_MID }),
                                Node { margin: UiRect::top(px(10)), ..default() },
                            ));
                            b.spawn((
                                f.role(
                                    TextRole::Micro,
                                    if t == 0 { "NO SHIELD".into() } else { format!("HOLDS {}", self.data.shield.capacity(t)) },
                                ),
                                TextLayout::no_wrap(),
                                Node { margin: UiRect::top(px(4)), ..default() },
                            ));
                        });
                    }
                },
            );
        });
    }

    /// AMMO: every round this gun loads, one pick for all six magazines (priced once); then what it does.
    pub(super) fn ammo(&self, p: &mut ChildSpawnerCommands) {
        if self.ctx.variant.is_some() {
            return; // the variant's own: standard (said under THE VARIANT'S OWN)
        }
        let f = self.fonts;
        let d = &self.edit.draft;
        let spec = d.spec(self.data);
        let current = d.ammo();
        let flashing = self.st.flash[0] > 0.0;
        let micro = format!("ONE TYPE IN ALL {} MAGAZINES · PRICED ONCE", d.mags.len());
        p.spawn(col_header(f, "AMMO", &micro, TextRole::H2, 10.0));
        p.spawn(Node { height: px(64), column_gap: px(6), ..default() }).with_children(|row| {
            for c in d.ammo_options(self.data) {
                let on = c == current;
                let accent = ammo_color(c.kind);
                let cost = self.data.ammo_for(spec, c).map_or(0, |a| a.gear_cost);
                let over = !on && self.over_with(|x| _ = x.set_ammo(c, self.data));
                let border = if on && flashing { WARN } else { accent };
                row.spawn(pick_card(Act::Ammo(c), on, accent, border)).with_children(|b| {
                    b.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(
                        |n| {
                            n.spawn((
                                f.role_color(TextRole::SlotValue, text::ammo_name(self.data, c), accent),
                                TextLayout::no_wrap(),
                            ));
                            if c.kind != AmmoKind::Standard {
                                let tiers = self.data.ammo.types.get(&c.kind).map_or(1, |t| t.tiers.len() as u8);
                                n.spawn(ammo_pips(self.images, c.kind, c.tier, tiers));
                            }
                        },
                    );
                    b.spawn(Node { margin: UiRect::top(px(4)), ..default() })
                        .with_children(|l| self.price(l, cost, over));
                });
            }
        });
        // What the picked round does: its blurb and its two biggest effects.
        let blurb = self.data.ammo.types.get(&current.kind).map(|t| t.blurb.clone()).unwrap_or_default();
        p.spawn(Node { margin: UiRect::top(px(8)), column_gap: px(14), align_items: AlignItems::Center, ..default() })
            .with_children(|l| {
                if flashing {
                    l.spawn(f.role_color(TextRole::Micro, "THIS GUN CANNOT LOAD THE LAST PICK: STANDARD", WARN));
                } else if !blurb.is_empty() {
                    l.spawn(f.role(TextRole::Desc, blurb));
                }
                for delta in text::ammo_deltas(self.data, current) {
                    let color = match delta.tone {
                        Tone::Good => GOOD,
                        Tone::Bad => BAD,
                        Tone::Neutral => TEXT_MID,
                    };
                    l.spawn(f.role_color(TextRole::Micro, delta.text, color));
                }
            });
    }

    /// RESULT: the weight class, the shield's figures and the points used against the mode's total.
    pub(super) fn kit_result(&self, p: &mut ChildSpawnerCommands) {
        if self.ctx.variant.is_some() {
            return; // no shield and no points to show
        }
        self.result(p);
    }
}
