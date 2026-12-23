//! What the Settings screen can change: every number, choice and switch by name, and how to read and write each in
//! [`Settings`]. `page.rs` puts them on the pages.

use super::model::*;
use crate::user_config::PlayerProfile;
use bevy::prelude::*;

/// A number the screen edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Num {
    Dpi,
    Cm,
    ImportSens,
    /// An ADS row (index into the data's optic rows).
    Optic(u8),
    FovH,
    ViewmodelFov,
    XhLength,
    XhGap,
    XhWidth,
    RenderScale,
    Brightness,
    /// Master, weapons, movement, abilities, hits, interface, music.
    Vol(u8),
    HudScale,
    SafeArea,
    ScreenShake,
    RadialHold,
    HostPort,
}

/// A choice the screen edits (segments and dropdowns).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ch {
    Jetpack,
    Slide,
    MagCard,
    RangeMagCheck,
    RadialPick,
    /// The SCAN skill: AUTO or HOLD KEY.
    Scan,
    ImportGame,
    AdsScaling,
    AdsInput,
    XhOutline,
    XhDot,
    HitMarkers,
    WindowMode,
    Resolution,
    FrameLimit,
    Vsync,
    Overlay,
    Preset,
    Aa,
    Shadows,
    Bloom,
    Particles,
    TextureStyle,
    LightingStyle,
    OutputDevice,
    Mix,
    LowMag,
    Ultrawide,
    HealthNumbers,
    Minimap,
    DamageNumbers,
    KillFeed,
    EnemyNames,
    TeamColours,
    EnemyOutline,
    DamageFlash,
    TextSize,
    HoldToggle,
    /// UI OUTLINE: STANDARD or HEAVY.
    UiOutline,
    /// HUD SURFACES: SOLID or SEE-THROUGH.
    HudSurfaces,
}

/// An on/off value (switches).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tg {
    AutoSprint,
    ThrowLine,
    NetGraph,
    InvertY,
    Outlines,
    ContactShadows,
    Ssr,
    MotionBlur,
    Vignette,
    ShieldHit,
    Headshot,
    PlayInBg,
    ReduceFlashing,
    ShowMinimap,
}

#[cfg(test)]
impl Num {
    /// Every number with a row of its own, but the volumes and the sights'.
    pub const PLAIN: [Num; 14] = [
        Num::Dpi,
        Num::Cm,
        Num::FovH,
        Num::ViewmodelFov,
        Num::XhLength,
        Num::XhGap,
        Num::XhWidth,
        Num::RenderScale,
        Num::Brightness,
        Num::HudScale,
        Num::SafeArea,
        Num::ScreenShake,
        Num::RadialHold,
        Num::HostPort,
    ];
}

#[cfg(test)]
impl Ch {
    pub const ALL: [Ch; 40] = [
        Ch::Jetpack,
        Ch::Slide,
        Ch::MagCard,
        Ch::RangeMagCheck,
        Ch::RadialPick,
        Ch::Scan,
        Ch::ImportGame,
        Ch::AdsScaling,
        Ch::AdsInput,
        Ch::XhOutline,
        Ch::XhDot,
        Ch::HitMarkers,
        Ch::WindowMode,
        Ch::Resolution,
        Ch::FrameLimit,
        Ch::Vsync,
        Ch::Overlay,
        Ch::Preset,
        Ch::Aa,
        Ch::Shadows,
        Ch::Bloom,
        Ch::Particles,
        Ch::TextureStyle,
        Ch::LightingStyle,
        Ch::OutputDevice,
        Ch::Mix,
        Ch::LowMag,
        Ch::Ultrawide,
        Ch::HealthNumbers,
        Ch::Minimap,
        Ch::DamageNumbers,
        Ch::KillFeed,
        Ch::EnemyNames,
        Ch::TeamColours,
        Ch::EnemyOutline,
        Ch::DamageFlash,
        Ch::TextSize,
        Ch::HoldToggle,
        Ch::UiOutline,
        Ch::HudSurfaces,
    ];
}

/// What a text field edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKind {
    Num(Num),
    PlayerName,
    CrosshairHex,
}

/// The monitor, as far as the window system tells us.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DisplayInfo {
    /// Distinct modes, largest first.
    pub modes: Vec<Resolution>,
    /// The monitor's current mode.
    pub native: Option<Resolution>,
    pub refresh_hz: Option<u32>,
}

/// The page's state that is not saved.
#[derive(Resource, Debug, Default)]
pub struct UiState {
    /// What stands behind the crosshair on its page.
    pub preview_bg: PreviewBg,
    /// Another game's sensitivity while it is set (none: the row shows the current equivalent).
    pub import_sens: Option<f32>,
    pub display: DisplayInfo,
    /// The picked item, and how far down the list is (px).
    pub sel: usize,
    pub scroll: f32,
    /// The value being typed, and what is typed so far.
    pub typing: Option<(FieldKind, String)>,
    /// The slider being dragged: its track's left end and width.
    pub drag: Option<(Num, f32, f32)>,
    /// Reset was clicked once.
    pub sure: bool,
    /// A word at the bottom (saving failed, a code copied), and how long it stays.
    pub note: Option<(String, f32)>,
    pub hits: Vec<(Rect, super::look::Hit)>,
    /// What the cursor is on.
    pub over: Option<super::look::Hit>,
}

// ---------------------------------------------------------------------------------------------- values

pub fn range(d: &SettingsData, k: Num) -> Range {
    let r = &d.ranges;
    match k {
        Num::Dpi => r.dpi,
        Num::Cm => r.cm_per_360,
        Num::ImportSens => r.import_sens,
        Num::Optic(_) => r.optic_mult,
        Num::FovH => r.fov_h,
        Num::ViewmodelFov => r.viewmodel_fov,
        Num::XhLength => r.xh_length,
        Num::XhGap => r.xh_gap,
        Num::XhWidth => r.xh_width,
        Num::RenderScale => r.render_scale,
        Num::Brightness => r.brightness,
        Num::Vol(_) => r.volume,
        Num::HudScale => r.hud_scale,
        Num::SafeArea => r.safe_area,
        Num::ScreenShake => r.screen_shake,
        Num::RadialHold => r.radial_hold_s,
        Num::HostPort => r.host_port,
    }
}

/// Decimals and unit suffix a field shows.
pub fn format(k: Num) -> (usize, &'static str) {
    match k {
        Num::Cm => (1, ""),
        Num::ImportSens => (3, ""),
        Num::Optic(_) => (2, ""),
        Num::FovH | Num::ViewmodelFov => (0, "°"),
        Num::RenderScale | Num::HudScale | Num::ScreenShake => (0, " %"),
        Num::SafeArea => (0, " px"),
        Num::RadialHold => (2, " s"),
        _ => (0, ""),
    }
}

pub fn num_text(k: Num, v: f32) -> String {
    let (d, unit) = format(k);
    format!("{}{unit}", fmt_num(v, d))
}

fn optic_ids(d: &SettingsData, row: u8) -> &[String] {
    d.optic_rows.get(row as usize).map_or(&[], |r| r.optics.as_slice())
}

pub fn get_num(s: &Settings, ui: &UiState, d: &SettingsData, k: Num) -> f32 {
    match k {
        Num::Dpi => s.mouse.dpi as f32,
        Num::Cm => s.mouse.cm_per_360,
        Num::ImportSens => ui
            .import_sens
            .unwrap_or_else(|| sens_for(s.mouse.cm_per_360, s.mouse.dpi, d.import_yaw.of(s.mouse.import_game))),
        Num::Optic(i) => optic_ids(d, i).first().map_or(1.0, |o| s.optic_mult(o)),
        Num::FovH => s.mouse.fov_h,
        Num::ViewmodelFov => s.mouse.viewmodel_fov,
        Num::XhLength => s.crosshair.length,
        Num::XhGap => s.crosshair.gap,
        Num::XhWidth => s.crosshair.width,
        Num::RenderScale => s.video.render_scale,
        Num::Brightness => s.video.brightness,
        Num::Vol(i) => *volume(&s.audio, i),
        Num::HudScale => s.hud.scale,
        Num::SafeArea => s.hud.safe_area,
        Num::ScreenShake => s.hud.screen_shake,
        Num::RadialHold => s.gameplay.radial_hold_s,
        Num::HostPort => s.network.host_port as f32,
    }
}

fn volume(a: &AudioSettings, i: u8) -> &f32 {
    match i {
        0 => &a.master,
        1 => &a.weapons,
        2 => &a.movement,
        3 => &a.abilities,
        4 => &a.hits,
        5 => &a.interface,
        _ => &a.music,
    }
}

fn volume_mut(a: &mut AudioSettings, i: u8) -> &mut f32 {
    match i {
        0 => &mut a.master,
        1 => &mut a.weapons,
        2 => &mut a.movement,
        3 => &mut a.abilities,
        4 => &mut a.hits,
        5 => &mut a.interface,
        _ => &mut a.music,
    }
}

/// Set a number (snapped to its range) in a copy of the settings.
pub fn set_num(s: &mut Settings, ui: &mut UiState, d: &SettingsData, k: Num, v: f32) {
    let v = range(d, k).snap(v);
    match k {
        Num::Dpi => s.mouse.dpi = v.round() as u32,
        Num::Cm => s.mouse.cm_per_360 = v,
        // A sensitivity committed in the import box (Enter, or a click away such as DONE) sets the turn at
        // once: typed and left, it used to wait for APPLY and was lost when the screen closed.
        Num::ImportSens => {
            let cm = cm_from_sens(v, s.mouse.dpi, d.import_yaw.of(s.mouse.import_game));
            s.mouse.cm_per_360 = range(d, Num::Cm).snap(cm);
            ui.import_sens = None;
        }
        Num::Optic(i) => {
            for o in optic_ids(d, i) {
                s.mouse.optic_mult.insert(o.clone(), v);
            }
        }
        Num::FovH => s.mouse.fov_h = v,
        Num::ViewmodelFov => s.mouse.viewmodel_fov = v,
        Num::XhLength => s.crosshair.length = v,
        Num::XhGap => s.crosshair.gap = v,
        Num::XhWidth => s.crosshair.width = v,
        Num::RenderScale => s.video.render_scale = v,
        Num::Brightness => s.video.brightness = v,
        Num::Vol(i) => *volume_mut(&mut s.audio, i) = v,
        Num::HudScale => s.hud.scale = v,
        Num::SafeArea => s.hud.safe_area = v,
        Num::ScreenShake => s.hud.screen_shake = v,
        Num::RadialHold => s.gameplay.radial_hold_s = v,
        Num::HostPort => s.network.host_port = v.round() as u16,
    }
}

fn b2i(on: bool, first_is_on: bool) -> usize {
    if on == first_is_on { 0 } else { 1 }
}

pub fn get_choice(s: &Settings, ui: &UiState, d: &SettingsData, c: Ch) -> usize {
    let v = &s.video;
    let h = &s.hud;
    match c {
        Ch::Jetpack => s.gameplay.jetpack.index(),
        Ch::Slide => s.gameplay.slide.index(),
        Ch::MagCard => s.gameplay.mag_card.index(),
        Ch::RangeMagCheck => s.gameplay.range_mag_check.index(),
        Ch::RadialPick => s.gameplay.radial_pick.index(),
        Ch::Scan => s.gameplay.scan.index(),
        Ch::ImportGame => s.mouse.import_game.index(),
        Ch::AdsScaling => s.mouse.ads_scaling.index(),
        Ch::AdsInput => s.mouse.ads_input.index(),
        Ch::XhOutline => b2i(s.crosshair.outline, true),
        Ch::XhDot => b2i(s.crosshair.dot, true),
        Ch::HitMarkers => s.crosshair.hit_markers.index(),
        Ch::WindowMode => v.window_mode.index(),
        Ch::Resolution => match v.resolution {
            Some(r) => ui.display.modes.iter().position(|m| *m == r).map_or(0, |i| i + 1),
            None => 0,
        },
        Ch::FrameLimit => {
            let opts = frame_limit_options(&d.frame_limits, ui.display.refresh_hz);
            frame_limit_index(&opts, v.frame_limit, ui.display.refresh_hz)
        }
        Ch::Vsync => b2i(v.vsync, false),
        Ch::Overlay => v.overlay.index(),
        Ch::Preset => v.preset.index(),
        Ch::Aa => v.aa.index(),
        Ch::Shadows => v.shadows.index(),
        Ch::Bloom => v.bloom.index(),
        Ch::Particles => v.particles.index(),
        Ch::TextureStyle => v.texture_style.index(),
        Ch::LightingStyle => v.lighting_style.index(),
        Ch::OutputDevice => 0,
        Ch::Mix => s.audio.mix.index(),
        Ch::LowMag => b2i(s.audio.low_mag_cue, false),
        Ch::Ultrawide => h.ultrawide.index(),
        Ch::HealthNumbers => h.health_numbers.index(),
        Ch::Minimap => h.minimap.index(),
        Ch::DamageNumbers => b2i(h.damage_numbers, false),
        Ch::KillFeed => h.kill_feed.index(),
        Ch::EnemyNames => h.enemy_names.index(),
        Ch::TeamColours => h.team_colours.index(),
        Ch::EnemyOutline => h.enemy_outline.index(),
        Ch::DamageFlash => h.damage_flash.index(),
        Ch::TextSize => h.text_size.index(),
        Ch::HoldToggle => h.hold_toggle.index(),
        Ch::UiOutline => h.ui_outline.index(),
        Ch::HudSurfaces => h.hud_surfaces.index(),
    }
}

pub fn set_choice(s: &mut Settings, ui: &mut UiState, d: &SettingsData, c: Ch, i: usize) {
    let v = &mut s.video;
    let h = &mut s.hud;
    match c {
        Ch::Jetpack => s.gameplay.jetpack = Jetpack::from_index(i),
        Ch::Slide => s.gameplay.slide = Slide::from_index(i),
        Ch::MagCard => s.gameplay.mag_card = MagCard::from_index(i),
        Ch::RangeMagCheck => s.gameplay.range_mag_check = RangeMagCheck::from_index(i),
        Ch::RadialPick => s.gameplay.radial_pick = RadialPick::from_index(i),
        Ch::Scan => s.gameplay.scan = super::model::ScanMode::from_index(i),
        Ch::ImportGame => {
            s.mouse.import_game = ImportGame::from_index(i);
            ui.import_sens = None;
        }
        Ch::AdsScaling => s.mouse.ads_scaling = AdsScaling::from_index(i),
        Ch::AdsInput => s.mouse.ads_input = HoldToggle::from_index(i),
        Ch::XhOutline => s.crosshair.outline = i == 0,
        Ch::XhDot => s.crosshair.dot = i == 0,
        Ch::HitMarkers => s.crosshair.hit_markers = HitMarkers::from_index(i),
        Ch::WindowMode => v.window_mode = WindowModeChoice::from_index(i),
        Ch::Resolution => v.resolution = if i == 0 { None } else { ui.display.modes.get(i - 1).copied() },
        Ch::FrameLimit => {
            let opts = frame_limit_options(&d.frame_limits, ui.display.refresh_hz);
            if let Some(o) = opts.get(i) {
                v.frame_limit = match (*o, ui.display.refresh_hz) {
                    (FrameLimit::Fps(n), Some(hz)) if n == hz => FrameLimit::Monitor,
                    (o, _) => o,
                };
            }
        }
        Ch::Vsync => v.vsync = i == 1,
        Ch::Overlay => v.overlay = Overlay::from_index(i),
        Ch::Preset => s.apply_preset(Preset::from_index(i), &d.presets),
        Ch::Aa => v.aa = Aa::from_index(i),
        Ch::Shadows => v.shadows = Shadows::from_index(i),
        Ch::Bloom => v.bloom = Bloom::from_index(i),
        Ch::Particles => v.particles = Particles::from_index(i),
        Ch::TextureStyle => v.texture_style = TextureStyle::from_index(i),
        Ch::LightingStyle => v.lighting_style = LightingStyle::from_index(i),
        Ch::OutputDevice => {}
        Ch::Mix => s.audio.mix = super::model::Mix::from_index(i),
        Ch::LowMag => s.audio.low_mag_cue = i == 1,
        Ch::Ultrawide => h.ultrawide = Ultrawide::from_index(i),
        Ch::HealthNumbers => h.health_numbers = HealthNumbers::from_index(i),
        Ch::Minimap => h.minimap = Minimap::from_index(i),
        Ch::DamageNumbers => h.damage_numbers = i == 1,
        Ch::KillFeed => h.kill_feed = KillFeed::from_index(i),
        Ch::EnemyNames => h.enemy_names = EnemyNames::from_index(i),
        Ch::TeamColours => h.team_colours = TeamColours::from_index(i),
        Ch::EnemyOutline => h.enemy_outline = EnemyOutline::from_index(i),
        Ch::DamageFlash => h.damage_flash = DamageFlash::from_index(i),
        Ch::TextSize => h.text_size = TextSize::from_index(i),
        Ch::HoldToggle => h.hold_toggle = HoldToggle::from_index(i),
        Ch::UiOutline => h.ui_outline = UiOutline::from_index(i),
        Ch::HudSurfaces => h.hud_surfaces = HudSurfaces::from_index(i),
    }
}

/// The options of a choice, as the control shows them.
pub fn choice_labels(ui: &UiState, d: &SettingsData, c: Ch, s: &Settings) -> Vec<String> {
    fn l(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }
    match c {
        Ch::Jetpack => l(Jetpack::LABELS),
        Ch::Slide => l(Slide::LABELS),
        Ch::MagCard => l(MagCard::LABELS),
        Ch::RangeMagCheck => l(RangeMagCheck::LABELS),
        Ch::RadialPick => l(RadialPick::LABELS),
        Ch::Scan => l(super::model::ScanMode::LABELS),
        Ch::ImportGame => l(ImportGame::LABELS),
        Ch::AdsScaling => l(AdsScaling::LABELS),
        Ch::AdsInput | Ch::HoldToggle => l(HoldToggle::LABELS),
        Ch::XhOutline => l(&["OUTLINE 1 PX", "OFF"]),
        Ch::XhDot => l(&["DOT", "NO DOT"]),
        Ch::HitMarkers => l(HitMarkers::LABELS),
        Ch::WindowMode => l(WindowModeChoice::LABELS),
        Ch::Resolution => {
            let native = ui.display.native.map_or("Native".to_string(), |n| n.label());
            std::iter::once(native).chain(ui.display.modes.iter().map(|m| m.label())).collect()
        }
        Ch::FrameLimit => frame_limit_options(&d.frame_limits, ui.display.refresh_hz)
            .into_iter()
            .map(|o| match o {
                FrameLimit::Fps(n) => n.to_string(),
                _ => "OFF".into(),
            })
            .collect(),
        Ch::Vsync => l(&["OFF (AutoNoVsync)", "ON (AutoVsync)"]),
        Ch::Overlay => l(Overlay::LABELS),
        Ch::Preset => l(Preset::LABELS),
        Ch::Aa => l(Aa::LABELS),
        Ch::Shadows => l(Shadows::LABELS),
        Ch::Bloom => l(Bloom::LABELS),
        Ch::Particles => l(Particles::LABELS),
        Ch::TextureStyle => l(TextureStyle::LABELS),
        Ch::LightingStyle => l(LightingStyle::LABELS),
        Ch::OutputDevice => vec![s.audio.output_device.clone()],
        Ch::Mix => l(super::model::Mix::LABELS),
        Ch::LowMag | Ch::DamageNumbers => l(&["OFF", "ON"]),
        Ch::Ultrawide => l(Ultrawide::LABELS),
        Ch::HealthNumbers => l(HealthNumbers::LABELS),
        Ch::Minimap => l(Minimap::LABELS),
        Ch::KillFeed => l(KillFeed::LABELS),
        Ch::EnemyNames => l(EnemyNames::LABELS),
        Ch::TeamColours => l(TeamColours::LABELS),
        Ch::EnemyOutline => l(EnemyOutline::LABELS),
        Ch::DamageFlash => l(DamageFlash::LABELS),
        Ch::TextSize => l(TextSize::LABELS),
        Ch::UiOutline => l(UiOutline::LABELS),
        Ch::HudSurfaces => l(HudSurfaces::LABELS),
    }
}

pub fn get_toggle(s: &Settings, t: Tg) -> bool {
    let v = &s.video;
    match t {
        Tg::AutoSprint => s.gameplay.auto_sprint,
        Tg::ThrowLine => s.gameplay.throw_line,
        Tg::NetGraph => v.overlay.shows_network(),
        Tg::InvertY => s.mouse.invert_y,
        Tg::Outlines => v.outlines,
        Tg::ContactShadows => v.contact_shadows,
        Tg::Ssr => v.ssr,
        Tg::MotionBlur => v.motion_blur,
        Tg::Vignette => v.vignette,
        Tg::ShieldHit => s.audio.shield_hit,
        Tg::Headshot => s.audio.headshot,
        Tg::PlayInBg => s.audio.play_in_background,
        Tg::ReduceFlashing => s.hud.reduce_flashing,
        Tg::ShowMinimap => s.hud.show_minimap,
    }
}

pub fn set_toggle(s: &mut Settings, t: Tg, on: bool) {
    let v = &mut s.video;
    match t {
        Tg::AutoSprint => s.gameplay.auto_sprint = on,
        Tg::ThrowLine => s.gameplay.throw_line = on,
        // The same value as Video ▸ Performance overlay '+ NETWORK'.
        Tg::NetGraph => {
            v.overlay = match (on, v.overlay) {
                // '+ CPU/GPU' shows the network too.
                (true, Overlay::Cpu) => Overlay::Cpu,
                (true, _) => Overlay::Network,
                (false, Overlay::Network | Overlay::Cpu) => Overlay::Fps,
                (false, o) => o,
            }
        }
        Tg::InvertY => s.mouse.invert_y = on,
        Tg::Outlines => v.outlines = on,
        Tg::ContactShadows => v.contact_shadows = on,
        Tg::Ssr => v.ssr = on,
        Tg::MotionBlur => v.motion_blur = on,
        Tg::Vignette => v.vignette = on,
        Tg::ShieldHit => s.audio.shield_hit = on,
        Tg::Headshot => s.audio.headshot = on,
        Tg::PlayInBg => s.audio.play_in_background = on,
        Tg::ReduceFlashing => s.hud.reduce_flashing = on,
        Tg::ShowMinimap => s.hud.show_minimap = on,
    }
}

/// Change the settings through a copy, so change detection fires only for real changes.
pub fn edit(settings: &mut ResMut<Settings>, f: impl FnOnce(&mut Settings)) {
    let mut next = (**settings).clone();
    f(&mut next);
    if next != **settings {
        **settings = next;
    }
}

// ---------------------------------------------------------------------------------------------- typing

pub fn field_text(kind: FieldKind, s: &Settings, ui: &UiState, d: &SettingsData, profile: &PlayerProfile) -> String {
    match kind {
        FieldKind::Num(n) => num_text(n, get_num(s, ui, d, n)),
        FieldKind::PlayerName => profile.name.clone(),
        FieldKind::CrosshairHex => hex_string(s.crosshair_rgb()),
    }
}

/// Is a typed value acceptable?
pub fn field_valid(kind: FieldKind, text: &str, d: &SettingsData) -> bool {
    match kind {
        FieldKind::Num(n) => {
            let r = range(d, n);
            parse_num(text).is_some_and(|v| v >= r.min - 1e-6 && v <= r.max + 1e-6)
        }
        // The first-launch prompt's rules (3-16 letters, digits, space, - _ .).
        FieldKind::PlayerName => PlayerProfile::clean_name(text).is_some(),
        FieldKind::CrosshairHex => parse_hex(text).is_some(),
    }
}

/// Write a typed value (if valid) into the settings or the player profile.
#[allow(clippy::too_many_arguments)]
pub fn commit_text(
    kind: FieldKind,
    typed: &str,
    settings: &mut ResMut<Settings>,
    ui: &mut UiState,
    data: &SettingsData,
    profile: &mut PlayerProfile,
    session: &mut crate::net::Session,
) {
    if !field_valid(kind, typed, data) {
        return;
    }
    match kind {
        FieldKind::Num(n) => {
            let v = parse_num(typed).unwrap_or_default();
            let mut next = (**settings).clone();
            set_num(&mut next, ui, data, n, v);
            if next != **settings {
                **settings = next;
            }
        }
        FieldKind::PlayerName => {
            let Some(name) = PlayerProfile::clean_name(typed) else { return };
            if profile.name != name {
                profile.name = name.clone();
                session.local_name = name;
                if let Err(err) = crate::user_config::save(PlayerProfile::FILE, &*profile) {
                    warn!("could not save the player name: {err}");
                }
            }
        }
        FieldKind::CrosshairHex => {
            let hex = parse_hex(typed).map(hex_string).unwrap_or_default();
            edit(settings, |s| s.crosshair.color = hex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_round_trip_through_their_controls() {
        let d = embedded();
        let mut s = d.defaults.clone();
        let mut ui = UiState::default();
        for (k, v) in [
            (Num::Dpi, 1600.0),
            (Num::Cm, 33.3),
            (Num::FovH, 90.0),
            (Num::Vol(3), 55.0),
            (Num::RadialHold, 0.35),
            (Num::HostPort, 50000.0),
            (Num::Optic(0), 0.92),
        ] {
            set_num(&mut s, &mut ui, d, k, v);
            assert!((get_num(&s, &ui, d, k) - v).abs() < 1e-4, "{k:?}");
        }
        assert_eq!(s.optic_mult("optic_reddot"), 0.92, "one ADS row covers holo and red dot");
        set_num(&mut s, &mut ui, d, Num::Dpi, 99999.0);
        assert_eq!(s.mouse.dpi, 32000, "typed values clamp");
        for c in [Ch::Aa, Ch::KillFeed, Ch::XhDot, Ch::Vsync, Ch::TeamColours, Ch::HoldToggle] {
            let n = choice_labels(&ui, d, c, &s).len();
            for i in 0..n {
                set_choice(&mut s, &mut ui, d, c, i);
                assert_eq!(get_choice(&s, &ui, d, c), i, "{c:?} {i}");
            }
        }
        // the net graph switch and the overlay segment are one value
        set_toggle(&mut s, Tg::NetGraph, true);
        assert_eq!(s.video.overlay, Overlay::Network);
        set_toggle(&mut s, Tg::NetGraph, false);
        assert_eq!(s.video.overlay, Overlay::Fps);
        // '+ CPU/GPU' includes the network: the switch reads on, stays on it when switched on, drops to FPS when off
        s.video.overlay = Overlay::Cpu;
        assert!(get_toggle(&s, Tg::NetGraph));
        set_toggle(&mut s, Tg::NetGraph, true);
        assert_eq!(s.video.overlay, Overlay::Cpu);
        set_toggle(&mut s, Tg::NetGraph, false);
        assert_eq!(s.video.overlay, Overlay::Fps);
        // the import box shows the current equivalent until something is typed
        let mut s = d.defaults.clone();
        assert!((get_num(&s, &ui, d, Num::ImportSens) - 0.4).abs() < 0.001);
        set_choice(&mut s, &mut ui, d, Ch::ImportGame, ImportGame::Cs2.index());
        assert!((get_num(&s, &ui, d, Num::ImportSens) - 1.273).abs() < 0.001);
    }

    /// Typing another game's sensitivity sets the turn at once, and the look in a match follows it.
    #[test]
    fn a_typed_import_sensitivity_sets_the_turn() {
        let d = embedded();
        let (mut s, mut ui) = (d.defaults.clone(), UiState::default());
        let hip = crate::client::look_per_count(&s, None, 1.0, 0.0);
        // Valorant 0.2 at the default 800 DPI: twice the default 40.8 cm
        set_num(&mut s, &mut ui, d, Num::ImportSens, 0.2);
        assert!((s.mouse.cm_per_360 - 81.6).abs() < 0.05, "{}", s.mouse.cm_per_360);
        assert_eq!(ui.import_sens, None, "the row shows the new turn's equivalent");
        let now = crate::client::look_per_count(&s, None, 1.0, 0.0);
        assert!((now / hip - 0.5).abs() < 1e-3, "half as fast: {}", now / hip);
        // CS2 / Apex 1.0 at 1600 DPI = 25.98 cm
        let mut s = d.defaults.clone();
        s.mouse.dpi = 1600;
        s.mouse.import_game = ImportGame::Apex;
        set_num(&mut s, &mut ui, d, Num::ImportSens, 1.0);
        assert!((s.mouse.cm_per_360 - 26.0).abs() < 0.05, "{}", s.mouse.cm_per_360);
        // a tiny sensitivity stops at the longest turn
        set_num(&mut s, &mut ui, d, Num::ImportSens, 0.001);
        assert_eq!(s.mouse.cm_per_360, d.ranges.cm_per_360.max);
    }

    #[test]
    fn number_text_and_validation() {
        let d = embedded();
        assert_eq!(num_text(Num::FovH, 103.0), "103°");
        assert_eq!(num_text(Num::RenderScale, 100.0), "100 %");
        assert_eq!(num_text(Num::SafeArea, 32.0), "32 px");
        assert_eq!(num_text(Num::Cm, 40.8), "40.8");
        assert_eq!(num_text(Num::RadialHold, 0.2), "0.20 s");
        assert!(field_valid(FieldKind::Num(Num::FovH), "95", d));
        assert!(!field_valid(FieldKind::Num(Num::FovH), "200", d), "out of range warns");
        assert!(!field_valid(FieldKind::Num(Num::Dpi), "abc", d));
        assert!(field_valid(FieldKind::CrosshairHex, "#52E5A5", d));
        assert!(!field_valid(FieldKind::CrosshairHex, "#52E5", d));
        assert!(field_valid(FieldKind::PlayerName, "kestrel_you", d));
        assert!(!field_valid(FieldKind::PlayerName, "!!", d));
    }
}
