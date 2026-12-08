//! Ink surfaces (UI_STYLE 1-4, IMPLEMENTATION_PLAN 1.2): a rounded box with a flat fill, an ink line, a hard ink drop
//! (a `BoxShadow` with no blur) and the cel lip, all from the theme (`ui_theme.ron`).
//!
//! - [`InkBox`] marks such a box. The kit's panels, buttons and cards carry one; an element with a boxed look
//!   ([`LookId`]) or a [`Cut`](super::Cut) (the old cut corners) gets one by itself.
//! - [`SurfaceScope`] puts a subtree on one surface: the HUD's root is ink, everything else is paper.
//! - [`InkStyle`] holds the UI OUTLINE and HUD SURFACES settings; changing it restyles every box at once.
//! - Hover lifts a box by a pixel onto a deeper drop, pressing sinks it into the drop, a selected card lifts onto its
//!   hero drop.
//! - The text, fills and lines of the old dark screens are re-inked where they sit on paper ([`paper_text`]), so
//!   nothing pale is left on cream (UI_STYLE 1.6's transitional remap).

use super::look::{Active, Disabled, Looks};
use super::theme::{Edge, Surface, SurfaceSel, UiTheme, srgb_luma, theme};
use bevy::prelude::*;
use bevy::ui::{BoxShadow, ColorStop, LinearGradient, ShadowStyle};

/// The ink boxes' systems: after the screens' Update, before the looks paint them.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InkSystems;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<InkStyle>().add_systems(
        PostUpdate,
        (
            (adopt_cuts, adopt_looks, style_boxes).chain().in_set(InkSystems).before(super::look::LookSystems),
            (box_motion, re_ink_on_paper)
                .chain()
                .after(super::look::LookSystems)
                .before(super::text::thicken_dark_ink)
                .before(bevy::ui::UiSystems::Prepare),
        ),
    );
}

/// Everything under this entity sits on `0` (the HUD's root: [`Surface::Ink`]).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceScope(pub Surface);

/// The UI OUTLINE and HUD SURFACES settings (Settings > HUD & ACCESSIBILITY).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InkStyle {
    /// UI OUTLINE HEAVY: thicker lines, deeper drops.
    pub heavy: bool,
    /// HUD SURFACES SEE-THROUGH: ink slabs at the theme's see-through alpha.
    pub see_through: bool,
}

/// A rounded ink box. `line`, `drop` and `radius` are the standard outline's px; UI OUTLINE adds to them.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct InkBox {
    pub surface: SurfaceSel,
    pub line: f32,
    pub drop: f32,
    /// The drop while selected ([`Active`]), with a lift (a picked card).
    pub on_drop: Option<f32>,
    pub radius: f32,
    /// The box takes its surface's fill and line (panels). False: a look or the screen colours it.
    pub fill: bool,
    /// The cel lip: a shade band along the bottom inside paper, a lit band along the top inside ink.
    pub lip: bool,
    pub accent: Option<(Edge, Color, f32)>,
}

impl InkBox {
    /// A panel of the theme's `panels` table.
    pub fn panel(key: &str) -> InkBox {
        let t = theme();
        let def = t.panels.get(key);
        InkBox {
            surface: def.map_or(SurfaceSel::Auto, |d| d.surface),
            line: def.map_or(t.geometry.line, |d| d.line),
            drop: def.map_or(t.geometry.drop, |d| d.drop),
            on_drop: None,
            radius: t.geometry.radius,
            fill: true,
            lip: true,
            accent: def.and_then(|d| d.accent.as_ref()).map(|a| (a.edge, t.color(&a.color), a.width)),
        }
    }

    /// A box that a look paints (buttons, tiles, cards, segments).
    pub fn looked(line: f32, radius: f32, drop: f32, on_drop: Option<f32>) -> InkBox {
        InkBox { surface: SurfaceSel::Auto, line, drop, on_drop, radius, fill: false, lip: false, accent: None }
    }

    /// A flat box: line and radius, no drop (rows and cells inside a card).
    pub fn flat(surface: SurfaceSel) -> InkBox {
        let t = theme();
        InkBox {
            surface,
            line: t.geometry.line_thin,
            drop: 0.0,
            on_drop: None,
            radius: t.geometry.radius_small,
            fill: true,
            lip: false,
            accent: None,
        }
    }

    /// The line and drop under the current UI OUTLINE.
    pub fn sized(&self, heavy: bool) -> (f32, f32) {
        let o = theme().outline(heavy);
        let drop = if self.drop > 0.0 { self.drop + o.drop_add } else { 0.0 };
        let line = if self.line > 0.0 { self.line + o.line_add } else { 0.0 };
        (line, drop)
    }
}

/// The surface an [`InkBox`] resolved to (from its own choice or its scope).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnSurface(pub Surface);

/// Which surface a scope chain gives `e` (paper without a [`SurfaceScope`] above it).
fn scope_of(e: Entity, parents: &Query<&ChildOf>, scopes: &Query<&SurfaceScope>) -> Surface {
    let mut cur = Some(e);
    while let Some(c) = cur {
        if let Ok(s) = scopes.get(c) {
            return s.0;
        }
        cur = parents.get(c).ok().map(|p| p.parent());
    }
    Surface::Paper
}

/// Resolve a box's surface choice.
pub fn resolve(sel: SurfaceSel, scope: Surface) -> Surface {
    match sel {
        SurfaceSel::Auto => scope,
        SurfaceSel::Paper => Surface::Paper,
        SurfaceSel::Ink => Surface::Ink,
    }
}

/// The old cut corners become ink boxes: a panel's colours from its surface, a looked element's from its look.
fn adopt_cuts(mut commands: Commands, cuts: Query<(Entity, Has<Looks>), (With<super::cut::Cut>, Without<InkBox>)>) {
    let t = theme();
    for (e, looked) in &cuts {
        let b = if looked {
            InkBox::looked(t.geometry.line, t.geometry.radius, t.geometry.drop_small, None)
        } else {
            InkBox::panel("base")
        };
        commands.entity(e).insert(b);
    }
}

/// An element with a boxed look (a button, tile, card, segment, chip, list row) is an ink box.
fn adopt_looks(mut commands: Commands, looks: Query<(Entity, &Looks), (Changed<Looks>, Without<InkBox>)>) {
    for (e, l) in &looks {
        let Some(def) = l.id.and_then(|id| theme().looks.get(id.key())) else { continue };
        if def.boxed {
            commands.entity(e).insert(InkBox::looked(def.line, def.radius, def.drop, def.on_drop));
        }
    }
}

/// A box's geometry and (for panels) colours: on spawn, and for every box when the style changes.
#[allow(clippy::type_complexity)]
fn style_boxes(
    mut commands: Commands,
    style: Res<InkStyle>,
    mut boxes: Query<(
        Entity,
        Ref<InkBox>,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
        Has<BoxShadow>,
        Has<BackgroundGradient>,
        Option<&OnSurface>,
    )>,
    parents: Query<&ChildOf>,
    scopes: Query<&SurfaceScope>,
) {
    let t = theme();
    let all = style.is_changed();
    for (e, b, mut node, mut bg, mut border, has_shadow, has_gradient, on) in &mut boxes {
        if !all && !b.is_changed() {
            continue;
        }
        let surface = resolve(b.surface, scope_of(e, &parents, &scopes));
        if on.is_none_or(|o| o.0 != surface) {
            commands.entity(e).insert(OnSurface(surface));
        }
        let (line, _) = b.sized(style.heavy);
        let mut rect = UiRect::all(px(line));
        if let Some((edge, _, w)) = b.accent {
            match edge {
                Edge::Top => rect.top = px(w),
                Edge::Left => rect.left = px(w),
            }
        }
        node.border = rect;
        node.border_radius = BorderRadius::all(px(b.radius));
        if b.fill {
            let s = t.surface(surface);
            let mut fill = t.color(&s.fill);
            if surface == Surface::Ink && style.see_through {
                fill = fill.with_alpha(t.hud.see_through_alpha);
            }
            bg.0 = fill;
            let mut c = BorderColor::all(t.color(&s.line));
            if let Some((edge, color, _)) = b.accent {
                match edge {
                    Edge::Top => c.top = color,
                    Edge::Left => c.left = color,
                }
            }
            *border = c;
            if b.lip && !has_gradient {
                commands.entity(e).insert(lip(t, surface));
            }
        }
        if !has_shadow {
            commands.entity(e).insert(BoxShadow(vec![]));
        }
    }
}

/// The cel lip as a gradient over the fill: a shade band at the bottom of paper, a lit band at the top of ink.
pub fn lip(t: &UiTheme, surface: Surface) -> BackgroundGradient {
    let s = t.surface(surface);
    let c = t.color(&s.lip);
    match surface {
        Surface::Paper => {
            let w = t.geometry.lip_paper;
            BackgroundGradient::from(LinearGradient::to_top(vec![
                ColorStop::new(c, px(0)),
                ColorStop::new(c, px(w)),
                ColorStop::new(Color::NONE, px(w)),
                ColorStop::new(Color::NONE, percent(100)),
            ]))
        }
        Surface::Ink => {
            let w = t.geometry.lip_ink;
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(c, px(0)),
                ColorStop::new(c, px(w)),
                ColorStop::new(Color::NONE, px(w)),
                ColorStop::new(Color::NONE, percent(100)),
            ]))
        }
    }
}

/// How a box sits for its state: its lift (px up) and its drop (px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub lift: f32,
    pub drop: f32,
}

/// The pose of a box in a state (UI_STYLE 7-8): hover lifts onto a deeper drop, pressed sinks into it, a selected
/// card lifts onto its hero drop, disabled has no drop.
pub fn pose(b: &InkBox, heavy: bool, hovered: bool, pressed: bool, on: bool, disabled: bool) -> Pose {
    let g = &theme().geometry;
    let (_, drop) = b.sized(heavy);
    if drop <= 0.0 || disabled {
        return Pose { lift: 0.0, drop: 0.0 };
    }
    if pressed {
        return Pose { lift: -g.press_sink, drop: g.press_drop };
    }
    let (mut lift, mut drop) = (0.0, drop);
    if on && let Some(d) = b.on_drop {
        let o = theme().outline(heavy);
        lift = g.on_lift;
        drop = d + o.drop_add;
    }
    if hovered {
        lift += g.hover_lift;
        drop += g.hover_drop_add;
    }
    Pose { lift, drop }
}

/// Drops and lifts follow the state (and the UI OUTLINE).
#[allow(clippy::type_complexity)]
fn box_motion(
    style: Res<InkStyle>,
    mut boxes: Query<(
        Ref<InkBox>,
        Option<Ref<Interaction>>,
        Option<Ref<Active>>,
        Has<Disabled>,
        Has<Looks>,
        &mut BoxShadow,
        &mut UiTransform,
    )>,
) {
    let t = theme();
    let all = style.is_changed();
    for (b, interaction, active, disabled, looked, mut shadow, mut tf) in &mut boxes {
        let changed = all
            || b.is_changed()
            || shadow.is_added()
            || interaction.as_ref().is_some_and(|i| i.is_changed())
            || active.as_ref().is_some_and(|a| a.is_changed());
        if !changed {
            continue;
        }
        let i = interaction.map(|i| *i);
        let (hovered, pressed) = if looked && !disabled {
            (matches!(i, Some(Interaction::Hovered)), matches!(i, Some(Interaction::Pressed)))
        } else {
            (false, false)
        };
        let on = active.is_some_and(|a| a.0);
        let p = pose(&b, style.heavy, hovered, pressed, on, disabled);
        let want = if p.drop > 0.0 {
            vec![ShadowStyle {
                color: t.color(&t.surfaces.paper.drop),
                x_offset: px(p.drop),
                y_offset: px(p.drop),
                spread_radius: px(0),
                blur_radius: px(0),
            }]
        } else {
            vec![]
        };
        let ty = px(-p.lift);
        if tf.translation.y != ty {
            tf.translation.y = ty;
        }
        if shadow.0 != want {
            shadow.0 = want;
        }
    }
}

// ---------------------------------------------------------------------------------------------- text on paper

/// A colour drawn for the old dark screens, re-inked for paper: a pale grey by how light it is, a named colour by
/// the theme's table. `None`: it already reads on paper (or is translucent).
pub fn paper_text(t: &UiTheme, c: Color) -> Option<Color> {
    let s = c.to_srgba();
    if s.alpha < 0.5 {
        return None;
    }
    let key = super::theme::rgba8(c);
    let o = &t.on_paper;
    for (from, to) in &o.colours {
        if super::theme::rgba8(t.color(from)) == key {
            return Some(t.color(to));
        }
    }
    let spread = s.red.max(s.green).max(s.blue) - s.red.min(s.green).min(s.blue);
    if spread >= o.grey_spread {
        return None;
    }
    let l = srgb_luma(c);
    if l >= o.light_luma {
        Some(t.color(&o.text))
    } else if l >= o.mid_luma {
        Some(t.color(&o.text_mid))
    } else if l >= o.low_luma {
        Some(t.color(&o.text_low))
    } else {
        None
    }
}

/// A faint fill (a white or dark wash under .5 alpha) on paper becomes a well.
pub fn paper_fill(t: &UiTheme, c: Color) -> Option<Color> {
    let s = c.to_srgba();
    if s.alpha <= 0.0 || s.alpha >= 0.5 {
        return None;
    }
    let l = srgb_luma(c);
    (l > 0.8 || l < 0.2).then(|| t.color(&t.on_paper.faint_fill))
}

/// A line drawn for the old dark screens, on paper: a faint white one becomes a paper rule; a solid pale one (the old
/// "selected" outline in near-white) becomes ink, or it would vanish on cream; a named colour that is too light for
/// paper takes its paper stand-in (`on_paper.colours`, the same table as text: the old teal's sky-3 becomes sky text).
pub fn paper_line(t: &UiTheme, c: Color) -> Option<Color> {
    let s = c.to_srgba();
    if s.alpha <= 0.0 {
        return None;
    }
    if s.alpha < 0.5 {
        return (srgb_luma(c) > 0.8).then(|| t.color(&t.on_paper.faint_line));
    }
    let key = super::theme::rgba8(c);
    for (from, to) in &t.on_paper.colours {
        if super::theme::rgba8(t.color(from)) == key {
            return Some(t.color(to));
        }
    }
    let spread = s.red.max(s.green).max(s.blue) - s.red.min(s.green).min(s.blue);
    (spread < t.on_paper.grey_spread && srgb_luma(c) >= t.on_paper.light_luma).then(|| t.color(&t.on_paper.pale_line))
}

/// What `e` sits on: the nearest ancestor with a mostly opaque fill (paper if it is light; a button's fill is its
/// look's) or else an ink box's surface. `None` when nothing under it is known (the page backdrop).
pub fn ground(
    e: Entity,
    parents: &Query<&ChildOf>,
    surfaces: &Query<&OnSurface>,
    fills: &Query<&BackgroundColor>,
) -> Option<Surface> {
    let mut cur = parents.get(e).ok().map(|p| p.parent());
    while let Some(c) = cur {
        if let Ok(bg) = fills.get(c)
            && bg.0.alpha() >= 0.5
        {
            return Some(if srgb_luma(bg.0) > 0.5 { Surface::Paper } else { Surface::Ink });
        }
        if let Ok(s) = surfaces.get(c) {
            return Some(s.0);
        }
        cur = parents.get(c).ok().map(|p| p.parent());
    }
    None
}

/// A text the kit re-inked for paper: the screen's own colour and the one the kit put in its place, so it can be put
/// back when the text no longer sits on paper (a tile that turned ink when picked).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Reinked {
    pub own: Color,
    pub inked: Color,
}

/// What a text should show: its own colour (as the screen set it) re-inked when it sits on paper.
pub fn text_on(t: &UiTheme, own: Color, ground: Option<Surface>) -> Color {
    match ground {
        Some(Surface::Paper) => paper_text(t, own).unwrap_or(own),
        _ => own,
    }
}

#[allow(clippy::type_complexity)]
fn re_ink_on_paper(
    mut commands: Commands,
    mut texts: Query<(Entity, &mut TextColor, Option<&Reinked>), Changed<TextColor>>,
    mut fills: ParamSet<(
        Query<(Entity, &mut BackgroundColor), (Changed<BackgroundColor>, Without<InkBox>)>,
        Query<&BackgroundColor>,
    )>,
    mut lines: Query<(Entity, &mut BorderColor), (Changed<BorderColor>, Without<InkBox>)>,
    parents: Query<&ChildOf>,
    surfaces: Query<&OnSurface>,
) {
    let t = theme();
    // Decide first (reading every fill), then write.
    let mut text_writes = Vec::new();
    let mut fill_writes = Vec::new();
    let mut line_writes = Vec::new();
    {
        let all_fills = fills.p1();
        for (e, c, reinked) in &texts {
            // The screen's own colour: the one under the kit's ink if the kit's ink is still there.
            let own = match reinked {
                Some(r) if r.inked == c.0 => r.own,
                _ => c.0,
            };
            let want = text_on(t, own, ground(e, &parents, &surfaces, &all_fills));
            if want != c.0 {
                text_writes.push((e, want));
            }
            if want != own {
                if reinked.is_none_or(|r| r.own != own || r.inked != want) {
                    commands.entity(e).insert(Reinked { own, inked: want });
                }
            } else if reinked.is_some() {
                commands.entity(e).remove::<Reinked>();
            }
        }
        for (e, b) in &lines {
            let sides = [b.top, b.right, b.bottom, b.left];
            if sides.iter().any(|c| paper_line(t, *c).is_some())
                && ground(e, &parents, &surfaces, &all_fills) == Some(Surface::Paper)
            {
                line_writes.push(e);
            }
        }
    }
    {
        let changed: Vec<(Entity, Color)> = fills.p0().iter().map(|(e, c)| (e, c.0)).collect();
        let all_fills = fills.p1();
        for (e, c) in changed {
            if let Some(to) = paper_fill(t, c)
                && ground(e, &parents, &surfaces, &all_fills) == Some(Surface::Paper)
            {
                fill_writes.push((e, to));
            }
        }
    }
    for (e, to) in text_writes {
        if let Ok((_, mut c, _)) = texts.get_mut(e) {
            c.0 = to;
        }
    }
    for (e, to) in fill_writes {
        if let Ok((_, mut c)) = fills.p0().get_mut(e) {
            c.0 = to;
        }
    }
    for e in line_writes {
        if let Ok((_, mut b)) = lines.get_mut(e) {
            let b = &mut *b;
            for side in [&mut b.top, &mut b.right, &mut b.bottom, &mut b.left] {
                if let Some(to) = paper_line(t, *side) {
                    *side = to;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    /// Lines drawn for the dark screens read on paper: faint white becomes a paper rule, the old near-white selected
    /// outline becomes ink, the old teal (sky 3) becomes sky text; lines that already read are left alone.
    #[test]
    fn old_lines_read_on_paper() {
        let t = theme();
        assert_eq!(paper_line(t, STROKE_MID), Some(PAPER_3));
        assert_eq!(paper_line(t, TEXT_HI), Some(INK_COLOR));
        assert_eq!(paper_line(t, TEAL), Some(SKY_TEXT));
        assert_eq!(paper_line(t, INK_COLOR), None);
        assert_eq!(paper_line(t, ENEMY_TEXT), None);
        assert_eq!(paper_line(t, Color::NONE), None);
    }

    /// The pose maths: hover lifts, pressed sinks onto a short drop, on rides the hero drop, disabled lies flat.
    #[test]
    fn boxes_lift_sink_and_lie_flat() {
        let b = InkBox::looked(3.0, 6.0, 4.0, Some(7.0));
        let rest = pose(&b, false, false, false, false, false);
        let hover = pose(&b, false, true, false, false, false);
        let pressed = pose(&b, false, true, true, false, false);
        let on = pose(&b, false, false, false, true, false);
        let off = pose(&b, false, true, false, false, true);
        assert!(hover.lift > rest.lift && hover.drop > rest.drop, "{hover:?} {rest:?}");
        assert!(pressed.lift < rest.lift && pressed.drop < rest.drop, "{pressed:?}");
        assert!(on.drop >= 7.0, "{on:?}");
        assert_eq!(off.drop, 0.0, "disabled: no drop");
    }
}
