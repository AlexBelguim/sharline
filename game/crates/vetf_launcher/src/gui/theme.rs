//! The launcher's own look (DIRECTION_LOG 39; the user: the launcher does not reuse the game's art). Graphite
//! surfaces with soft rounded corners, one warm **ember** accent for PLAY and the main actions, the game's teal only
//! as a quiet echo for "online" and "ok", Windows' own Segoe UI (read from the system's font folder at start, never
//! shipped; egui's built-in font where it is missing), and a mark drawn in code: a shard cut by a line.

use eframe::egui::epaint::{Mesh, PathShape, Vertex};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Response, RichText,
    Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2, pos2, vec2,
};
use std::sync::Arc;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const BG: Color32 = rgb(0x0E, 0x10, 0x13);
/// The navigation rail, a shade darker than the page.
pub const RAIL: Color32 = rgb(0x0A, 0x0C, 0x0F);
pub const SURFACE: Color32 = rgb(0x16, 0x19, 0x1E);
pub const SURFACE_2: Color32 = rgb(0x1D, 0x21, 0x28);
pub const SURFACE_3: Color32 = rgb(0x27, 0x2C, 0x35);
pub const FIELD: Color32 = rgb(0x0B, 0x0D, 0x10);
pub const LINE: Color32 = rgb(0x24, 0x29, 0x31);
pub const LINE_STRONG: Color32 = rgb(0x35, 0x3C, 0x47);
pub const TEXT: Color32 = rgb(0xEC, 0xEE, 0xF1);
pub const TEXT_2: Color32 = rgb(0xA6, 0xAD, 0xB8);
pub const TEXT_3: Color32 = rgb(0x6E, 0x76, 0x82);
/// The launcher's accent: PLAY, the main action of a page, the mark.
pub const EMBER: Color32 = rgb(0xFF, 0x6A, 0x2B);
pub const EMBER_HI: Color32 = rgb(0xFF, 0x87, 0x52);
pub const EMBER_LO: Color32 = rgb(0xDB, 0x52, 0x18);
/// Text on ember.
pub const ON_EMBER: Color32 = rgb(0x1B, 0x0B, 0x04);
/// The game's teal, as a quiet echo: online, up to date, done.
pub const TEAL: Color32 = rgb(0x38, 0xD3, 0xC2);
pub const WARN: Color32 = rgb(0xF2, 0xB4, 0x3F);
pub const BAD: Color32 = rgb(0xFF, 0x5A, 0x6B);

pub const RADIUS: u8 = 10;

/// The font families beyond egui's two.
pub const SEMIBOLD: &str = "semibold";
pub const BOLD: &str = "bold";
pub const BLACK: &str = "black";

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn black(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BLACK.into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Text in a font and colour.
pub fn text(s: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(s).font(font).color(color)
}

/// A small spaced-out caption over a section ("RELEASE NOTES").
pub fn kicker(s: impl Into<String>) -> RichText {
    RichText::new(s.into().to_uppercase()).font(semibold(11.0)).color(TEXT_3).extra_letter_spacing(1.4)
}

/// Windows' Segoe UI from the system font folder (Semibold, Bold, Black for headings, Cascadia Mono or Consolas for
/// ids), each falling back to egui's own font when the file is not there (other systems).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into());
    let dir = dir.join("Fonts");
    let mut load = |name: &str, files: &[&str]| -> bool {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let has_body = load("segoe", &["segoeui.ttf"]);
    let has_semibold = load("segoe-semibold", &["seguisb.ttf", "segoeuib.ttf"]);
    let has_bold = load("segoe-bold", &["segoeuib.ttf"]);
    let has_black = load("segoe-black", &["seguibl.ttf", "segoeuib.ttf"]);
    let has_mono = load("mono", &["CascadiaMono.ttf", "consola.ttf"]);
    let base: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if has_body {
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    if has_mono {
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into());
    }
    for (family, font, has) in
        [(SEMIBOLD, "segoe-semibold", has_semibold), (BOLD, "segoe-bold", has_bold), (BLACK, "segoe-black", has_black)]
    {
        let mut list = base.clone();
        if has {
            list.insert(0, font.to_string());
        }
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }
    ctx.set_fonts(fonts);
}

/// Colours, spacing and text sizes for egui's own widgets (text fields, scroll bars, checkboxes).
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, body(20.0)),
            (TextStyle::Body, body(14.0)),
            (TextStyle::Button, body(14.0)),
            (TextStyle::Small, body(11.5)),
            (TextStyle::Monospace, mono(12.5)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.scroll.bar_width = 6.0;
        s.spacing.scroll.floating = true;
        let v = &mut s.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.window_stroke = Stroke::new(1.0, LINE_STRONG);
        v.extreme_bg_color = FIELD;
        v.faint_bg_color = SURFACE;
        v.code_bg_color = FIELD;
        v.hyperlink_color = TEAL;
        v.selection.bg_fill = EMBER.gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, EMBER);
        v.text_cursor.stroke = Stroke::new(2.0, EMBER);
        v.override_text_color = Some(TEXT);
        let r = CornerRadius::same(7);
        for (w, fill, stroke) in [
            (&mut v.widgets.noninteractive, SURFACE, LINE),
            (&mut v.widgets.inactive, SURFACE_2, LINE_STRONG),
            (&mut v.widgets.hovered, SURFACE_3, LINE_STRONG),
            (&mut v.widgets.active, SURFACE_3, EMBER),
            (&mut v.widgets.open, SURFACE_2, LINE_STRONG),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0, stroke);
            w.corner_radius = r;
            w.fg_stroke.color = TEXT;
        }
        v.widgets.noninteractive.fg_stroke.color = TEXT_2;
    });
}

/// A card: a raised surface with a hairline and soft corners.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with(ui, SURFACE, LINE, add)
}

pub fn card_with<R>(ui: &mut Ui, fill: Color32, line: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, line))
        .corner_radius(CornerRadius::same(RADIUS + 2))
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Ragged-right text, also inside `columns` (whose justified layout would stretch paragraphs).
            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), add).inner
        })
        .inner
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Ember: the page's main action.
    Primary,
    Secondary,
    /// Red outline: deleting.
    Danger,
    /// Text only, for small actions in a row (COPY, OPEN, VIEW).
    Ghost,
}

/// A painted button. Disabled buttons are dimmed and do not react.
pub fn button(ui: &mut Ui, label: &str, kind: Kind, size: Vec2, enabled: bool) -> Response {
    button_font(ui, label, kind, size, enabled, semibold(13.5), 0.6)
}

pub fn button_font(
    ui: &mut Ui,
    label: &str,
    kind: Kind,
    size: Vec2,
    enabled: bool,
    font: FontId,
    spacing: f32,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let galley = {
        let mut job = egui::text::LayoutJob::default();
        let format = egui::TextFormat {
            font_id: font,
            extra_letter_spacing: spacing,
            color: Color32::PLACEHOLDER,
            ..Default::default()
        };
        job.append(label, 0.0, format);
        ui.ctx().fonts_mut(|f| f.layout_job(job))
    };
    let size = vec2(size.x.max(galley.size().x + 28.0), size.y);
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let down = resp.is_pointer_button_down_on();
        let hover = resp.hovered() && enabled;
        let (fill, stroke, ink) = match kind {
            Kind::Primary => {
                let fill = if down {
                    EMBER_LO
                } else if hover {
                    EMBER_HI
                } else {
                    EMBER
                };
                (fill, Stroke::NONE, ON_EMBER)
            }
            Kind::Secondary => {
                let fill = if down {
                    SURFACE_2
                } else if hover {
                    SURFACE_3
                } else {
                    SURFACE_2
                };
                (fill, Stroke::new(1.0, if hover { TEXT_3 } else { LINE_STRONG }), TEXT)
            }
            Kind::Danger => {
                let fill = if hover { BAD.gamma_multiply(0.18) } else { Color32::TRANSPARENT };
                (fill, Stroke::new(1.0, BAD), BAD)
            }
            Kind::Ghost => {
                let fill = if hover { SURFACE_3 } else { Color32::TRANSPARENT };
                (fill, Stroke::NONE, if hover { TEXT } else { TEXT_2 })
            }
        };
        let (fill, stroke, ink) = if enabled {
            (fill, stroke, ink)
        } else {
            (
                fill.gamma_multiply(0.35),
                Stroke::new(stroke.width, stroke.color.gamma_multiply(0.4)),
                ink.gamma_multiply(0.45),
            )
        };
        let p = ui.painter();
        p.rect(rect, CornerRadius::same(8), fill, stroke, StrokeKind::Inside);
        let pos = rect.center() - galley.size() / 2.0;
        p.galley(pos, galley, ink);
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    resp
}

/// An on/off switch with its label to the right.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let galley = ui.ctx().fonts_mut(|f| f.layout_no_wrap(label.to_string(), body(13.5), TEXT));
    let size = vec2(36.0 + 10.0 + galley.size().x, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let track = Rect::from_min_size(pos2(rect.min.x, rect.center().y - 9.0), vec2(36.0, 18.0));
    let p = ui.painter();
    let fill = lerp_color(SURFACE_3, EMBER, t);
    p.rect(
        track,
        CornerRadius::same(9),
        fill,
        Stroke::new(1.0, if *on { EMBER } else { LINE_STRONG }),
        StrokeKind::Inside,
    );
    let x = egui::lerp((track.min.x + 9.0)..=(track.max.x - 9.0), t);
    p.circle_filled(pos2(x, track.center().y), 6.5, if *on { ON_EMBER } else { TEXT_2 });
    p.galley(pos2(track.max.x + 10.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// A slim progress bar: an ember fill on a dark track, with a moving sheen while it runs.
pub fn progress(ui: &mut Ui, fraction: f32, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    let r = CornerRadius::same((height / 2.0) as u8);
    p.rect_filled(rect, r, FIELD);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill = Rect::from_min_max(rect.min, pos2(rect.min.x + rect.width() * f, rect.max.y));
        gradient_rect(p, fill, EMBER_LO, EMBER_HI);
        let t = (ui.input(|i| i.time) * 0.6).fract() as f32;
        let x = fill.min.x + fill.width() * t;
        let sheen =
            Rect::from_min_max(pos2((x - 30.0).max(fill.min.x), fill.min.y), pos2(x.min(fill.max.x), fill.max.y));
        if sheen.width() > 0.0 {
            p.rect_filled(sheen, r, Color32::from_white_alpha(28));
        }
        ui.ctx().request_repaint();
    }
    resp
}

/// A rectangle with a left-to-right colour ramp.
pub fn gradient_rect(p: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut m = Mesh::default();
    let i = m.vertices.len() as u32;
    for (pos, c) in
        [(rect.left_top(), left), (rect.right_top(), right), (rect.right_bottom(), right), (rect.left_bottom(), left)]
    {
        m.vertices.push(Vertex { pos, uv: egui::epaint::WHITE_UV, color: c });
    }
    m.add_triangle(i, i + 1, i + 2);
    m.add_triangle(i, i + 2, i + 3);
    p.add(Shape::mesh(m));
}

/// A filled polygon with one colour per corner (a smooth ramp across it).
pub fn shaded_polygon(p: &egui::Painter, points: &[(Pos2, Color32)]) {
    if points.len() < 3 {
        return;
    }
    let mut m = Mesh::default();
    for (pos, color) in points {
        m.vertices.push(Vertex { pos: *pos, uv: egui::epaint::WHITE_UV, color: *color });
    }
    for k in 1..points.len() as u32 - 1 {
        m.add_triangle(0, k, k + 1);
    }
    p.add(Shape::mesh(m));
}

/// A small round status dot.
pub fn dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
    ui.painter().circle_stroke(rect.center(), 6.5, Stroke::new(1.0, color.gamma_multiply(0.3)));
}

/// A small painted check (`on`) or dash (Segoe UI has no check glyph).
pub fn check(ui: &mut Ui, on: bool, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
    let c = rect.center();
    let p = ui.painter();
    if on {
        let pts = vec![c + vec2(-4.5, 0.0), c + vec2(-1.5, 3.5), c + vec2(4.5, -3.5)];
        p.add(PathShape::line(pts, Stroke::new(1.8, color)));
    } else {
        p.line_segment([c + vec2(-3.5, 0.0), c + vec2(3.5, 0.0)], Stroke::new(1.5, TEXT_3));
    }
}

/// A rounded tag ("PUBLISHER", "GAME 0.1.5").
pub fn pill(ui: &mut Ui, label: &str, color: Color32) -> Response {
    let galley = ui.ctx().fonts_mut(|f| {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            label,
            0.0,
            egui::TextFormat { font_id: semibold(11.0), color, extra_letter_spacing: 1.0, ..Default::default() },
        );
        f.layout_job(job)
    });
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(18.0, 10.0), Sense::hover());
    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(11),
        color.gamma_multiply(0.1),
        Stroke::new(1.0, color.gamma_multiply(0.45)),
        StrokeKind::Inside,
    );
    p.galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// The icons of the navigation rail, drawn in code.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    News,
    Account,
    Network,
    Log,
    Publish,
}

pub fn paint_icon(p: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) / 2.0;
    let stroke = Stroke::new(1.6, color);
    match icon {
        Icon::Play => {
            let pts = vec![c + vec2(-s * 0.55, -s * 0.75), c + vec2(s * 0.8, 0.0), c + vec2(-s * 0.55, s * 0.75)];
            p.add(PathShape::convex_polygon(pts, Color32::TRANSPARENT, stroke));
        }
        Icon::News => {
            let r = Rect::from_center_size(c, vec2(s * 1.6, s * 1.7));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Middle);
            for k in 0..3 {
                let y = r.min.y + s * (0.5 + 0.42 * k as f32);
                p.line_segment([pos2(r.min.x + s * 0.35, y), pos2(r.max.x - s * 0.35, y)], stroke);
            }
        }
        Icon::Account => {
            p.circle_stroke(c + vec2(0.0, -s * 0.38), s * 0.42, stroke);
            let mut pts = Vec::new();
            for k in 0..=12 {
                let a = std::f32::consts::PI * (1.0 + k as f32 / 12.0);
                pts.push(c + vec2(a.cos() * s * 0.8, s * 0.95 + a.sin() * s * 0.6));
            }
            p.add(PathShape::line(pts, stroke));
        }
        Icon::Network => {
            let nodes = [c + vec2(-s * 0.7, s * 0.45), c + vec2(0.0, -s * 0.65), c + vec2(s * 0.7, s * 0.45)];
            p.line_segment([nodes[0], nodes[1]], stroke);
            p.line_segment([nodes[1], nodes[2]], stroke);
            p.line_segment([nodes[0], nodes[2]], stroke);
            for n in nodes {
                p.circle_filled(n, s * 0.24, color);
            }
        }
        Icon::Log => {
            for k in 0..4 {
                let y = c.y - s * 0.75 + s * 0.5 * k as f32;
                let w = if k % 2 == 0 { s * 1.5 } else { s * 1.0 };
                p.line_segment([pos2(c.x - s * 0.75, y), pos2(c.x - s * 0.75 + w, y)], stroke);
            }
        }
        Icon::Publish => {
            p.line_segment([c + vec2(0.0, s * 0.5), c + vec2(0.0, -s * 0.8)], stroke);
            p.line_segment([c + vec2(-s * 0.5, -s * 0.3), c + vec2(0.0, -s * 0.8)], stroke);
            p.line_segment([c + vec2(s * 0.5, -s * 0.3), c + vec2(0.0, -s * 0.8)], stroke);
            p.line_segment([c + vec2(-s * 0.8, s * 0.85), c + vec2(s * 0.8, s * 0.85)], stroke);
        }
    }
}

/// A navigation rail entry: icon, label, an optional note on the right; the open page gets an ember bar.
pub fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool, note: Option<(&str, Color32)>) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let p = ui.painter();
    let hover = resp.hovered();
    if selected {
        p.rect_filled(rect, CornerRadius::same(8), SURFACE_2);
        p.rect_filled(
            Rect::from_min_size(pos2(rect.min.x, rect.min.y + 9.0), vec2(3.0, rect.height() - 18.0)),
            CornerRadius::same(2),
            EMBER,
        );
    } else if hover {
        p.rect_filled(rect, CornerRadius::same(8), SURFACE);
    }
    let ink = if selected || hover { TEXT } else { TEXT_2 };
    let icon_rect = Rect::from_center_size(pos2(rect.min.x + 26.0, rect.center().y), vec2(16.0, 16.0));
    paint_icon(p, icon, icon_rect, if selected { EMBER } else { ink });
    p.text(pos2(rect.min.x + 46.0, rect.center().y), Align2::LEFT_CENTER, label, semibold(13.5), ink);
    if let Some((note, color)) = note {
        p.text(pos2(rect.max.x - 12.0, rect.center().y), Align2::RIGHT_CENTER, note, semibold(11.0), color);
    }
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// The mark: a leaning shard cut through by a line (SHARD/LINE), in an ember ramp.
pub fn paint_mark(p: &egui::Painter, rect: Rect) {
    let w = rect.width();
    let h = rect.height();
    let at = |[x, y]: [f32; 2]| pos2(rect.min.x + x * w, rect.min.y + y * h);
    // The shard's outline (a tall leaning quad), split along a cut from upper right to lower left; the same
    // geometry as the icon (`vetf_launcher::icon`).
    let upper = vetf_launcher::icon::MARK_UPPER.map(at);
    let lower = vetf_launcher::icon::MARK_LOWER.map(at);
    shaded_polygon(p, &[(upper[0], EMBER_HI), (upper[1], EMBER_HI), (upper[2], EMBER), (upper[3], EMBER)]);
    shaded_polygon(p, &[(lower[0], EMBER), (lower[1], EMBER), (lower[2], EMBER_LO), (lower[3], EMBER_LO)]);
}

/// The wordmark: SHARD / LINE, the slash in ember.
pub fn wordmark(ui: &mut Ui, size: f32) {
    let mut job = egui::text::LayoutJob::default();
    let fmt = |c: Color32| egui::TextFormat {
        font_id: black(size),
        color: c,
        extra_letter_spacing: size * 0.12,
        ..Default::default()
    };
    job.append("SHARD", 0.0, fmt(TEXT));
    job.append("/", 0.0, fmt(EMBER));
    job.append("LINE", 0.0, fmt(TEXT));
    ui.label(job);
}

/// The PLAY page's backdrop, drawn in code (no game art): a few large translucent shards and fine lines, brightest
/// toward the right edge.
pub fn paint_hero(p: &egui::Painter, rect: Rect) {
    let w = rect.width();
    let h = rect.height();
    let at = |x: f32, y: f32| pos2(rect.min.x + x * w, rect.min.y + y * h);
    let ember = |a: u8| Color32::from_rgba_unmultiplied(0xFF, 0x6A, 0x2B, a);
    let teal = |a: u8| Color32::from_rgba_unmultiplied(0x38, 0xD3, 0xC2, a);
    let clear = Color32::TRANSPARENT;
    // A soft ramp from nothing on the left into a faint warm glow on the right.
    let mut m = Mesh::default();
    for (pos, c) in [
        (rect.left_top(), clear),
        (rect.right_top(), ember(26)),
        (rect.right_bottom(), ember(10)),
        (rect.left_bottom(), clear),
    ] {
        m.vertices.push(Vertex { pos, uv: egui::epaint::WHITE_UV, color: c });
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
    // Shards.
    shaded_polygon(
        p,
        &[(at(0.62, -0.05), clear), (at(0.92, -0.05), ember(70)), (at(0.80, 0.55), ember(40)), (at(0.55, 0.70), clear)],
    );
    shaded_polygon(
        p,
        &[
            (at(0.78, 0.60), ember(55)),
            (at(1.02, 0.30), ember(80)),
            (at(1.02, 1.05), ember(20)),
            (at(0.70, 1.05), clear),
        ],
    );
    shaded_polygon(p, &[(at(0.86, -0.05), clear), (at(1.02, -0.05), teal(40)), (at(1.02, 0.22), teal(18))]);
    shaded_polygon(p, &[(at(0.50, 1.05), clear), (at(0.66, 0.78), ember(30)), (at(0.74, 1.05), ember(18))]);
    // The line: one bright cut through the shards, and two faint ones.
    p.line_segment([at(0.48, 1.05), at(1.02, -0.02)], Stroke::new(1.5, ember(150)));
    p.line_segment([at(0.60, 1.05), at(1.02, 0.25)], Stroke::new(1.0, Color32::from_white_alpha(18)));
    p.line_segment([at(0.40, 1.05), at(0.85, -0.05)], Stroke::new(1.0, Color32::from_white_alpha(10)));
}

/// A line of text in a status colour with a dot in front.
pub fn status_line(ui: &mut Ui, line: &str, color: Color32) {
    ui.horizontal(|ui| {
        dot(ui, color);
        ui.label(text(line, body(13.5), if color == TEXT_3 { TEXT_2 } else { color }));
    });
}
