//! The ink-and-cel theme (`game/assets/data/ui_theme.ron`, `design/ui/ink_cel/UI_STYLE.md`): the palette, lines, drops,
//! radii and interaction looks of the shared kit, as data.
//!
//! It is read once at start-up ([`init`]: the data folder's copy, else the one compiled in) and is global
//! ([`theme`]), because the kit's widgets are plain bundle functions with no world to read a resource from.

use bevy::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const EMBEDDED: &str = include_str!("../../../../assets/data/ui_theme.ron");

static THEME: OnceLock<UiTheme> = OnceLock::new();

/// The theme in use: the one [`init`] loaded, else the copy compiled in.
pub fn theme() -> &'static UiTheme {
    THEME.get_or_init(UiTheme::embedded)
}

/// Load the theme from the data folder (so it can be tuned without a rebuild), falling back to the built-in copy.
/// Only the first call (or [`theme`]) decides.
pub fn init() {
    let _ = THEME.get_or_init(UiTheme::load);
}

/// Which of the two surfaces something sits on (UI_STYLE 1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Default)]
pub enum Surface {
    /// Cream paper, ink text: menus and every screen read slowly.
    #[default]
    Paper,
    /// A navy slab, paper text: the HUD and anything on the live match.
    Ink,
}

/// A panel's surface: fixed, or the scope's ([`super::SurfaceScope`], paper without one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
pub enum SurfaceSel {
    #[default]
    Auto,
    Paper,
    Ink,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Geometry {
    pub line: f32,
    pub line_thin: f32,
    pub drop: f32,
    pub drop_small: f32,
    pub drop_hero: f32,
    pub radius: f32,
    pub radius_small: f32,
    pub lip_paper: f32,
    pub lip_ink: f32,
    pub hover_lift: f32,
    pub hover_drop_add: f32,
    pub press_sink: f32,
    pub press_drop: f32,
    pub on_lift: f32,
    pub tab_head_height: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct OutlineStyle {
    pub line_add: f32,
    pub drop_add: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OutlineStyles {
    pub standard: OutlineStyle,
    pub heavy: OutlineStyle,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SurfaceDef {
    pub fill: String,
    pub line: String,
    pub drop: String,
    pub lip: String,
    pub text: String,
    pub text_mid: String,
    pub text_low: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Surfaces {
    pub paper: SurfaceDef,
    pub ink: SurfaceDef,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HudTheme {
    pub solid_alpha: f32,
    pub see_through_alpha: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scrims {
    pub ink: (String, f32),
    pub modal: (String, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Edge {
    Top,
    Left,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Accent {
    pub edge: Edge,
    pub color: String,
    pub width: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PanelDef {
    pub surface: SurfaceSel,
    pub line: f32,
    pub drop: f32,
    #[serde(default)]
    pub accent: Option<Accent>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StateDef {
    pub bg: String,
    pub border: String,
    pub ink: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LookDef {
    #[serde(default)]
    pub cta: bool,
    #[serde(default)]
    pub boxed: bool,
    #[serde(default)]
    pub line: f32,
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub drop: f32,
    #[serde(default)]
    pub on_drop: Option<f32>,
    pub idle: StateDef,
    pub hover: StateDef,
    #[serde(default)]
    pub pressed: Option<StateDef>,
    pub on: StateDef,
    #[serde(default)]
    pub disabled: Option<StateDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OnPaper {
    pub light_luma: f32,
    pub mid_luma: f32,
    pub low_luma: f32,
    pub grey_spread: f32,
    pub text: String,
    pub text_mid: String,
    pub text_low: String,
    pub colours: Vec<(String, String)>,
    pub faint_fill: String,
    pub faint_line: String,
    /// A solid pale line (near-white) on paper becomes this.
    pub pale_line: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PageTheme {
    pub bands: Vec<(String, f32)>,
    pub top_bar: String,
    pub top_rule: String,
    pub top_rule_width: f32,
    pub bottom_bar: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeycapTheme {
    pub fill: String,
    pub line: String,
    pub ink: String,
    pub drop: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SwitchTheme {
    pub on: String,
    pub off: String,
    pub knob: String,
    pub line: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SliderTheme {
    pub track: String,
    pub fill: String,
    pub line: String,
}

/// `ui_theme.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct UiTheme {
    pub palette: BTreeMap<String, String>,
    pub geometry: Geometry,
    pub outline: OutlineStyles,
    pub surfaces: Surfaces,
    pub hud: HudTheme,
    pub scrims: Scrims,
    pub panels: BTreeMap<String, PanelDef>,
    pub looks: BTreeMap<String, LookDef>,
    pub on_paper: OnPaper,
    pub page: PageTheme,
    pub keycap: KeycapTheme,
    pub switch: SwitchTheme,
    pub slider: SliderTheme,
}

/// "#RRGGBB" as an opaque sRGB colour.
pub fn parse_hex(s: &str) -> Option<Color> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(super::tokens::hex(v))
}

impl UiTheme {
    pub fn parse(text: &str) -> Result<UiTheme, String> {
        let t: UiTheme = ron::from_str(text).map_err(|e| e.to_string())?;
        let problems = t.problems();
        if problems.is_empty() { Ok(t) } else { Err(problems.join("; ")) }
    }

    /// The copy compiled into the binary.
    pub fn embedded() -> UiTheme {
        UiTheme::parse(EMBEDDED).expect("game/assets/data/ui_theme.ron is valid")
    }

    /// From the data folder, else the built-in copy.
    pub fn load() -> UiTheme {
        let path = crate::config::assets_root().join("data").join("ui_theme.ron");
        match std::fs::read_to_string(&path).map(|text| UiTheme::parse(&text)) {
            Ok(Ok(t)) => t,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                UiTheme::embedded()
            }
            Err(_) => UiTheme::embedded(),
        }
    }

    /// A colour by palette name or "#RRGGBB" ("none" is clear). Unknown names are magenta, so they show (and
    /// [`UiTheme::problems`] lists them).
    pub fn color(&self, name: &str) -> Color {
        self.try_color(name).unwrap_or(Color::srgb(1.0, 0.0, 1.0))
    }

    pub fn try_color(&self, name: &str) -> Option<Color> {
        if name == "none" {
            return Some(Color::NONE);
        }
        if name.starts_with('#') {
            return parse_hex(name);
        }
        self.palette.get(name).and_then(|h| parse_hex(h))
    }

    /// Every colour reference in the file with where it is (`looks.seg.on.ink`), for the checks and tests.
    pub fn colour_refs(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut push = |path: String, name: &str| out.push((path, name.to_string()));
        for (k, s) in [("paper", &self.surfaces.paper), ("ink", &self.surfaces.ink)] {
            for (f, v) in [
                ("fill", &s.fill),
                ("line", &s.line),
                ("drop", &s.drop),
                ("lip", &s.lip),
                ("text", &s.text),
                ("text_mid", &s.text_mid),
                ("text_low", &s.text_low),
            ] {
                push(format!("surfaces.{k}.{f}"), v);
            }
        }
        push("scrims.ink".into(), &self.scrims.ink.0);
        push("scrims.modal".into(), &self.scrims.modal.0);
        for (k, p) in &self.panels {
            if let Some(a) = &p.accent {
                push(format!("panels.{k}.accent"), &a.color);
            }
        }
        for (k, l) in &self.looks {
            let mut state = |st: &str, s: &StateDef| {
                push(format!("looks.{k}.{st}.bg"), &s.bg);
                push(format!("looks.{k}.{st}.border"), &s.border);
                push(format!("looks.{k}.{st}.ink"), &s.ink);
            };
            state("idle", &l.idle);
            state("hover", &l.hover);
            state("on", &l.on);
            if let Some(p) = &l.pressed {
                state("pressed", p);
            }
            if let Some(d) = &l.disabled {
                state("disabled", d);
            }
        }
        let o = &self.on_paper;
        for (f, v) in [("text", &o.text), ("text_mid", &o.text_mid), ("text_low", &o.text_low)] {
            push(format!("on_paper.{f}"), v);
        }
        push("on_paper.faint_fill".into(), &o.faint_fill);
        push("on_paper.faint_line".into(), &o.faint_line);
        push("on_paper.pale_line".into(), &o.pale_line);
        for (i, (from, to)) in o.colours.iter().enumerate() {
            push(format!("on_paper.colours.{i}.from"), from);
            push(format!("on_paper.colours.{i}.to"), to);
        }
        for (i, (c, _)) in self.page.bands.iter().enumerate() {
            push(format!("page.bands.{i}"), c);
        }
        push("page.top_bar".into(), &self.page.top_bar);
        push("page.top_rule".into(), &self.page.top_rule);
        push("page.bottom_bar".into(), &self.page.bottom_bar);
        for (f, v) in [("fill", &self.keycap.fill), ("line", &self.keycap.line), ("ink", &self.keycap.ink)] {
            push(format!("keycap.{f}"), v);
        }
        for (f, v) in [
            ("on", &self.switch.on),
            ("off", &self.switch.off),
            ("knob", &self.switch.knob),
            ("line", &self.switch.line),
        ] {
            push(format!("switch.{f}"), v);
        }
        for (f, v) in [("track", &self.slider.track), ("fill", &self.slider.fill), ("line", &self.slider.line)] {
            push(format!("slider.{f}"), v);
        }
        out
    }

    /// What is wrong with the file: bad palette hex, unknown colour names, missing looks or panels.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (k, v) in &self.palette {
            if parse_hex(v).is_none() {
                out.push(format!("palette.{k}: '{v}' is not #RRGGBB"));
            }
        }
        for (path, name) in self.colour_refs() {
            if self.try_color(&name).is_none() {
                out.push(format!("{path}: unknown colour '{name}'"));
            }
        }
        for id in super::LookId::ALL {
            if !self.looks.contains_key(id.key()) {
                out.push(format!("looks: '{}' is missing", id.key()));
            }
        }
        for kind in super::PanelKind::ALL {
            if !self.panels.contains_key(super::panel_key(kind)) {
                out.push(format!("panels: '{}' is missing", super::panel_key(kind)));
            }
        }
        if self.page.bands.is_empty() {
            out.push("page.bands is empty".into());
        }
        out
    }

    pub fn surface(&self, s: Surface) -> &SurfaceDef {
        match s {
            Surface::Paper => &self.surfaces.paper,
            Surface::Ink => &self.surfaces.ink,
        }
    }

    pub fn outline(&self, heavy: bool) -> OutlineStyle {
        if heavy { self.outline.heavy } else { self.outline.standard }
    }
}

// ---------------------------------------------------------------------------------------------- colour maths

/// WCAG relative luminance of an sRGB colour.
pub fn rel_luminance(c: Color) -> f32 {
    let l = c.to_linear();
    0.2126 * l.red + 0.7152 * l.green + 0.0722 * l.blue
}

/// WCAG contrast ratio (1..21) between two opaque colours.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (rel_luminance(a), rel_luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// sRGB luma (0..1) as the old screens' greys are classified.
pub fn srgb_luma(c: Color) -> f32 {
    let s = c.to_srgba();
    0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue
}

/// How far apart two colours' sRGB channels are (0..255 per channel, Euclidean).
pub fn srgb_distance(a: Color, b: Color) -> f32 {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    let d = |x: f32, y: f32| (x - y) * 255.0;
    (d(a.red, b.red).powi(2) + d(a.green, b.green).powi(2) + d(a.blue, b.blue).powi(2)).sqrt()
}

/// The colour as 8-bit sRGB and alpha, for exact comparisons.
pub fn rgba8(c: Color) -> [u8; 4] {
    let s = c.to_srgba();
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [q(s.red), q(s.green), q(s.blue), q(s.alpha)]
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRANE: [&str; 3] = ["crane", "crane_hi", "crane_deep"];

    fn t() -> UiTheme {
        UiTheme::embedded()
    }

    #[test]
    fn the_theme_file_parses_and_every_name_resolves() {
        let t = t();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(rgba8(t.color("ink")), [0x1B, 0x1B, 0x2F, 255], "the world's ink line (ink.ron)");
        assert_eq!(rgba8(t.color("paper")), [0xF6, 0xF2, 0xE8, 255]);
        assert_eq!(rgba8(t.color("sky")), [0x42, 0x84, 0xE0, 255]);
        assert_eq!(rgba8(t.color("crane")), [0xFA, 0xC0, 0x2C, 255]);
        assert_eq!(t.color("none"), Color::NONE);
        assert_eq!(t.color("#102030"), crate::ui_kit::hex(0x102030));
        // the file on disk is the one compiled in
        let disk = std::fs::read_to_string(crate::config::assets_root().join("data").join("ui_theme.ron")).unwrap();
        assert!(UiTheme::parse(&disk).is_ok());
    }

    #[test]
    fn a_broken_theme_is_refused_with_its_problems() {
        let bad = EMBEDDED.replacen("\"ink\": \"#1B1B2F\"", "\"ink\": \"#1B1B2\"", 1);
        let err = UiTheme::parse(&bad).unwrap_err();
        assert!(err.contains("palette.ink"), "{err}");
        let bad = EMBEDDED.replacen("ink: \"crane\")", "ink: \"cranez\")", 1);
        assert!(UiTheme::parse(&bad).unwrap_err().contains("unknown colour 'cranez'"));
    }

    /// Body and label text is 4.5:1 or better on paper and on ink (UI_STYLE 9).
    #[test]
    fn text_on_paper_and_on_ink_is_at_least_4_5_to_1() {
        let t = t();
        let paper = t.color(&t.surfaces.paper.fill);
        let ink = t.color(&t.surfaces.ink.fill);
        for name in [&t.surfaces.paper.text, &t.surfaces.paper.text_mid, &t.surfaces.paper.text_low] {
            let r = contrast(t.color(name), paper);
            assert!(r >= 4.5, "{name} on paper: {r:.2}");
        }
        for name in [&t.surfaces.ink.text, &t.surfaces.ink.text_mid, "on_ink_body"] {
            let r = contrast(t.color(name), ink);
            assert!(r >= 4.5, "{name} on ink: {r:.2}");
        }
        // the re-inked colours of the old screens, on paper
        for (_, to) in &t.on_paper.colours {
            let r = contrast(t.color(to), paper);
            assert!(r >= 4.5, "{to} on paper: {r:.2}");
        }
        // ON_INK_LOW is for large or decorative text only, and is said to be
        assert!(contrast(t.color(&t.surfaces.ink.text_low), ink) < 4.5);
    }

    /// Every look's text on its own fill, in every state but disabled; text-only looks on the ink slab (and,
    /// re-inked, on paper).
    #[test]
    fn every_look_reads_on_its_own_fill() {
        let t = t();
        let paper = t.color(&t.surfaces.paper.fill);
        let ink = t.color(&t.surfaces.ink.fill);
        for (k, l) in &t.looks {
            let mut states = vec![("idle", &l.idle), ("hover", &l.hover), ("on", &l.on)];
            if let Some(p) = &l.pressed {
                states.push(("pressed", p));
            }
            for (st, s) in states {
                let text = t.color(&s.ink);
                let bg = t.color(&s.bg);
                if bg.alpha() > 0.5 {
                    let r = contrast(text, bg);
                    assert!(r >= 4.5, "looks.{k}.{st}: {} on {}: {r:.2}", s.ink, s.bg);
                } else {
                    // a text-only look: drawn for whichever surface it sits on
                    let on_ink = contrast(text, ink);
                    let on_paper = contrast(super::super::ink::paper_text(&t, text).unwrap_or(text), paper);
                    let best = if srgb_luma(text) > 0.5 { on_ink } else { on_paper };
                    assert!(best >= 4.5, "looks.{k}.{st}: {}: {on_ink:.2} on ink, {on_paper:.2} on paper", s.ink);
                    if srgb_luma(text) > 0.5 {
                        assert!(on_paper >= 4.5, "looks.{k}.{st} re-inked on paper: {on_paper:.2}");
                    }
                }
            }
        }
    }

    /// Crane yellow is the one call-to-action colour (UI_STYLE 1.6, CANON 62): only CTA looks, the text of a
    /// selected look (the active tab, a picked segment) and the active tab's rule under the top bar use it.
    #[test]
    fn crane_yellow_is_only_on_call_to_action_styles() {
        let t = t();
        let crane: Vec<Color> = CRANE.iter().map(|c| t.color(c)).collect();
        let is_crane = |name: &str| crane.iter().any(|c| rgba8(*c) == rgba8(t.color(name)));
        let mut seen = 0;
        for (path, name) in t.colour_refs() {
            if !is_crane(&name) {
                continue;
            }
            seen += 1;
            let parts: Vec<&str> = path.split('.').collect();
            let ok = match parts.as_slice() {
                ["looks", look, ..] if t.looks[*look].cta => true,
                ["looks", _, "on", "ink"] => true,
                ["page", "top_rule"] => true,
                _ => false,
            };
            assert!(ok, "{path} uses crane yellow ({name}) outside a call to action");
        }
        assert!(seen > 0);
        // exactly one look is the primary button
        let ctas: Vec<_> = t.looks.iter().filter(|(_, l)| l.cta).map(|(k, _)| k.as_str()).collect();
        assert_eq!(ctas, ["btn_primary"]);
        // no other palette entry is a crane in disguise
        for (k, v) in &t.palette {
            if CRANE.contains(&k.as_str()) {
                continue;
            }
            let c = parse_hex(v).unwrap();
            let d = crane.iter().map(|y| srgb_distance(*y, c)).fold(f32::MAX, f32::min);
            assert!(d > 30.0, "palette.{k} {v} is too close to crane yellow ({d:.0})");
        }
    }

    /// Tier IV gold is moved off crane yellow (CANON 62): further than the old #FFCE50 was.
    #[test]
    fn tier_four_gold_is_clear_of_crane_yellow() {
        let t = t();
        let crane = t.color("crane");
        let old = srgb_distance(crane, crate::ui_kit::hex(0xFFCE50));
        let new = srgb_distance(crane, t.color("t4"));
        assert!(new > 2.0 * old && new > 80.0, "old {old:.0}, new {new:.0}");
    }

    #[test]
    fn heavy_outline_is_thicker_with_deeper_drops() {
        let t = t();
        let (s, h) = (t.outline(false), t.outline(true));
        assert_eq!(t.geometry.line + h.line_add, 4.0, "UI OUTLINE HEAVY: 4 px lines");
        assert!(h.drop_add > s.drop_add);
        assert_eq!((s.line_add, s.drop_add), (0.0, 0.0));
        assert!(t.hud.see_through_alpha < t.hud.solid_alpha && t.hud.solid_alpha == 1.0);
    }

    #[test]
    fn contrast_maths_matches_wcag() {
        assert!((contrast(Color::WHITE, Color::BLACK) - 21.0).abs() < 0.01);
        assert!((contrast(Color::WHITE, Color::WHITE) - 1.0).abs() < 1e-6);
        // UI_STYLE 2's table: ink on paper 15.1 (rounded)
        let t = t();
        let r = contrast(t.color("ink"), t.color("paper"));
        assert!((r - 15.1).abs() < 0.3, "{r}");
    }
}
