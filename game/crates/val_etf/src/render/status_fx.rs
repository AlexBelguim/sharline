//! What the EMP and the corrosive gas do to our own view (throwables round; the rules are `vetf_sim::emp` and
//! `vetf_sim::gas`, the world's look `throw_fx`):
//!
//! - **EMP stun** (our replicated `Wounds::emp_s`, the host's): the HUD is scrambled. The moment a pulse hits (or a
//!   stronger one refreshes the stun) a blue-white flash washes over the screen and is gone in a moment. Static noise
//!   flickers over the screen, the edges crackle with electric streaks, glitch bars tear across it and SYSTEMS JAMMED
//!   stutters at the top, all as strong as the stun and fading out over its last `emp_fade_s`; a glitch sting plays
//!   as it hits. Our own gun crackles with static too (`throw_fx`, `sync_hand_static`). The view sways (`vetf_sim::emp::sway`, added to
//!   our look angles, so the shots go where we look). The minimap is scrambled too (its own EMP hook,
//!   [`crate::minimap::HudScramble`]: the picture tears and fills with static, the markers jump and vanish).
//! - **In gas** ([`crate::throwables::ThrowView::in_gas`] at the eye): the view is impaired. A sickly green-yellow
//!   tint, grime blotched over the screen and a light blur (Bevy's depth of field on the view camera), easing in over
//!   `gas_in_s` and out over `gas_out_s`. The gas is no smoke (DIRECTION_LOG 32): the blur only softens the view, so
//!   a target stays readable from inside it.
//!
//! Numbers: `throwable_fx.ron` `status`.

use super::ViewCamera;
use crate::AppState;
use crate::config::Data;
use crate::sound::{Play, Sfx, cue};
use crate::throwables::ThrowView;
use bevy::asset::RenderAssetUsages;
use bevy::post_process::dof::{DepthOfField, DepthOfFieldMode};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use lightyear::prelude::Controlled;
use serde::Deserialize;
use vetf_net::Vitals;

/// `throwable_fx.ron` `status`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StatusLook {
    /// The scramble at full strength: the static's opacity, how many glitch bars tear across, their opacity and
    /// their colours (linear RGB, by turn).
    pub emp_static: f32,
    pub emp_bars: u32,
    pub emp_bar_alpha: f32,
    pub emp_bar_tints: Vec<(f32, f32, f32)>,
    /// The static and the bars change this many times a second.
    pub emp_flicker_hz: f32,
    /// The scramble fades out over the stun's last this long (s).
    pub emp_fade_s: f32,
    /// SYSTEMS JAMMED's colour (linear RGB).
    pub emp_text_tint: (f32, f32, f32),
    /// The hit: a flash of this colour (linear RGB) and opacity at full strength, gone after `emp_flash_s`.
    pub emp_flash_tint: (f32, f32, f32),
    pub emp_flash_alpha: f32,
    pub emp_flash_s: f32,
    /// The crackling edges: their colour (linear RGB) and opacity at full strength.
    pub emp_edge_tint: (f32, f32, f32),
    pub emp_edge_alpha: f32,
    /// In gas: the tint (linear RGB) and its opacity, the grime's opacity, the blur (a lens of this many f-stops,
    /// focused this far: smaller is blurrier), easing in and out over these times (s).
    pub gas_tint: (f32, f32, f32),
    pub gas_tint_alpha: f32,
    pub gas_grime_alpha: f32,
    pub gas_f_stops: f32,
    pub gas_focus_m: f32,
    pub gas_in_s: f32,
    pub gas_out_s: f32,
}

pub struct StatusFxPlugin;

impl Plugin for StatusFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StatusState>()
            .add_systems(Startup, make_images)
            .add_systems(OnEnter(AppState::InGame), spawn_overlay)
            .add_systems(OnExit(AppState::InGame), |mut s: ResMut<StatusState>| s.reset())
            .add_systems(
                Update,
                (emp_sway, update_overlay)
                    .after(crate::throwables::ThrowViewSystems)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

/// Static noise frames for the scramble.
const NOISE_FRAMES: usize = 4;

/// The overlay's images and what it remembers between frames.
#[derive(Resource, Default)]
pub struct StatusState {
    noise: Vec<Handle<Image>>,
    /// The crackling edges' frames.
    edges: Vec<Handle<Image>>,
    grime: Handle<Image>,
    /// The sway last added to our look (yaw, pitch; radians).
    sway: (f32, f32),
    /// The stun was on last frame (the sting plays as it starts).
    jammed: bool,
    /// The stun's time left last frame (a jump up is a new hit: the flash).
    emp_left: f32,
    /// The hit flash: how long ago (s) and how strong (None: none showing).
    flash: Option<(f32, f32)>,
    /// How far into the gas look we are (0..1).
    pub gas: f32,
    /// The view camera has the gas blur on.
    blurred: bool,
}

impl StatusState {
    fn reset(&mut self) {
        self.sway = (0.0, 0.0);
        self.jammed = false;
        self.emp_left = 0.0;
        self.flash = None;
        self.gas = 0.0;
        self.blurred = false;
    }
}

/// A little hash for the noise and the bars (deterministic).
fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
}

/// One static frame: grey noise in streaky scanlines (RGBA8, `w` x `h`).
pub fn static_frame(w: usize, h: usize, seed: u32) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let line = hash(seed ^ (y as u32 * 7919)) * 0.6 + 0.4;
        for x in 0..w {
            let v = (hash(seed.wrapping_add((y * w + x) as u32 * 2654)) * line).clamp(0.0, 1.0);
            let i = (y * w + x) * 4;
            let c = (v * 255.0) as u8;
            out[i..i + 4].copy_from_slice(&[c, c, c, (v * 200.0) as u8]);
        }
    }
    out
}

/// Grime: soft blotches thickest toward the edges, a dirty yellow-brown (RGBA8, `w` x `h`).
pub fn grime_image(w: usize, h: usize) -> Vec<u8> {
    let blobs: Vec<(f32, f32, f32)> =
        (0..48).map(|k| (hash(k * 3 + 1), hash(k * 3 + 2), 0.04 + 0.12 * hash(k * 3 + 3))).collect();
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let edge = ((u - 0.5).abs().max((v - 0.5).abs()) * 2.0).powf(2.5);
            let blot: f32 = blobs
                .iter()
                .map(|(bx, by, r)| {
                    let d = ((u - bx) * 1.6).hypot(v - by) / r;
                    (1.0 - d * d).max(0.0)
                })
                .sum();
            let speck = if hash((y * w + x) as u32 * 31 + 7) > 0.985 { 0.6 } else { 0.0 };
            let a = (0.55 * edge + 0.5 * blot.min(1.0) * (0.4 + edge) + speck * 0.5).clamp(0.0, 1.0);
            let i = (y * w + x) * 4;
            out[i..i + 4].copy_from_slice(&[96, 104, 40, (a * 255.0) as u8]);
        }
    }
    out
}

/// The crackling edges, one frame: jagged electric streaks running along the screen's edges and reaching in a little,
/// bright white (the overlay tints them), clear in the middle (RGBA8, `w` x `h`).
pub fn edge_frame(w: usize, h: usize, seed: u32) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    let mut put = |x: i32, y: i32, a: f32| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let i = (y as usize * w + x as usize) * 4;
            let v = (out[i + 3] as f32 / 255.0).max(a.clamp(0.0, 1.0));
            out[i..i + 4].copy_from_slice(&[255, 255, 255, (v * 255.0) as u8]);
        }
    };
    // A soft glow hugging the edges.
    let depth = (h as f32 * 0.08).max(2.0);
    for y in 0..h {
        for x in 0..w {
            let d = (x.min(w - 1 - x).min(y).min(h - 1 - y)) as f32;
            let g = (1.0 - d / depth).max(0.0);
            put(x as i32, y as i32, g * g * 0.35);
        }
    }
    // Streaks: random walks from a point on an edge, inward and along it, each a jagged bolt.
    let bolts = 22u32;
    for b in 0..bolts {
        let k = seed.wrapping_mul(7919).wrapping_add(b * 131);
        let side = (hash(k) * 4.0) as u32;
        let along = hash(k + 1);
        let (mut x, mut y, dx, dy) = match side {
            0 => (along * w as f32, 0.0, 0.0f32, 1.0f32),
            1 => (along * w as f32, h as f32 - 1.0, 0.0, -1.0),
            2 => (0.0, along * h as f32, 1.0, 0.0),
            _ => (w as f32 - 1.0, along * h as f32, -1.0, 0.0),
        };
        let steps = 10 + (hash(k + 2) * 30.0) as u32;
        let reach = depth * (1.0 + 2.5 * hash(k + 3));
        for s in 0..steps {
            let r = hash(k.wrapping_add(17 + s * 3));
            let r2 = hash(k.wrapping_add(18 + s * 3));
            // Mostly along the edge, sometimes in, never past `reach` from it.
            let inward = (r - 0.35) * 3.0;
            let sideways = (r2 - 0.5) * 6.0;
            x += dx * inward + dy.abs() * sideways;
            y += dy * inward + dx.abs() * sideways;
            let from_edge = if dx != 0.0 { if dx > 0.0 { x } else { w as f32 - 1.0 - x } } else if dy > 0.0 {
                y
            } else {
                h as f32 - 1.0 - y
            };
            if from_edge < 0.0 || from_edge > reach {
                break;
            }
            let a = 1.0 - (s as f32 / steps as f32) * 0.6;
            put(x as i32, y as i32, a);
            put(x as i32 + 1, y as i32, a * 0.5);
            put(x as i32, y as i32 + 1, a * 0.5);
        }
    }
    out
}

/// The hit flash's opacity (0..1 of its full) `since_s` after the hit: full at once, gone by `flash_s`.
pub fn hit_flash(since_s: f32, flash_s: f32) -> f32 {
    let k = 1.0 - since_s / flash_s.max(1e-3);
    if k <= 0.0 { 0.0 } else { k * k }
}

/// Whether this frame's stun is a new hit: it started, or a pulse refreshed it (its time left jumped up).
pub fn new_hit(left_before: f32, left_now: f32) -> bool {
    left_now > 0.0 && left_now > left_before + 0.05
}

fn rgba_image(data: Vec<u8>, w: usize, h: usize) -> Image {
    Image::new(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn make_images(mut state: ResMut<StatusState>, mut images: ResMut<Assets<Image>>) {
    state.noise = (0..NOISE_FRAMES)
        .map(|k| images.add(rgba_image(static_frame(320, 180, k as u32 * 977 + 13), 320, 180)))
        .collect();
    state.grime = images.add(rgba_image(grime_image(320, 180), 320, 180));
    state.edges = (0..NOISE_FRAMES)
        .map(|k| images.add(rgba_image(edge_frame(320, 180, k as u32 * 613 + 5), 320, 180)))
        .collect();
}

#[derive(Component)]
struct EmpStatic;

#[derive(Component)]
struct EmpBar(u32);

#[derive(Component)]
struct EmpText;

#[derive(Component)]
struct EmpEdges;

#[derive(Component)]
struct EmpFlash;

#[derive(Component)]
struct GasTint;

#[derive(Component)]
struct GasGrime;

/// Over the HUD, under the death screen and the menus.
const STATUS_Z: i32 = 60;

fn spawn_overlay(
    mut commands: Commands,
    state: Res<StatusState>,
    data: Res<crate::render::throw_fx::ThrowFxData>,
    fonts: Res<crate::ui_kit::UiFonts>,
) {
    let s = &data.status;
    let full =
        || Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let root = commands
        .spawn((
            Name::new("Status overlay"),
            full(),
            GlobalZIndex(STATUS_Z),
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let (r, g, b) = s.gas_tint;
    commands.spawn((
        GasTint,
        full(),
        BackgroundColor(Color::linear_rgba(r, g, b, 0.0)),
        Visibility::Hidden,
        ChildOf(root),
    ));
    commands.spawn((
        GasGrime,
        full(),
        ImageNode::new(state.grime.clone()).with_color(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        Visibility::Hidden,
        ChildOf(root),
    ));
    if let Some(n) = state.edges.first() {
        commands.spawn((
            EmpEdges,
            full(),
            ImageNode::new(n.clone()).with_color(Color::srgba(1.0, 1.0, 1.0, 0.0)),
            Visibility::Hidden,
            ChildOf(root),
        ));
    }
    if let Some(n) = state.noise.first() {
        commands.spawn((
            EmpStatic,
            full(),
            ImageNode::new(n.clone()).with_color(Color::srgba(1.0, 1.0, 1.0, 0.0)),
            Visibility::Hidden,
            ChildOf(root),
        ));
    }
    for k in 0..s.emp_bars {
        commands.spawn((
            EmpBar(k),
            Node { position_type: PositionType::Absolute, left: percent(0), width: percent(100), ..default() },
            BackgroundColor(Color::NONE),
            Visibility::Hidden,
            ChildOf(root),
        ));
    }
    let (r, g, b) = s.emp_text_tint;
    commands.spawn((
        EmpText,
        Node { position_type: PositionType::Absolute, top: percent(12), width: percent(100), ..default() },
        fonts.text("SYSTEMS JAMMED", crate::ui_kit::Face::Display, 700, 28.0, Color::linear_rgba(r, g, b, 0.0), 0.2),
        TextLayout::justify(Justify::Center),
        Visibility::Hidden,
        ChildOf(root),
    ));
    // The hit flash over everything else.
    let (r, g, b) = s.emp_flash_tint;
    commands.spawn((
        EmpFlash,
        full(),
        BackgroundColor(Color::linear_rgba(r, g, b, 0.0)),
        Visibility::Hidden,
        ChildOf(root),
    ));
}

/// How strong the scramble is (0..1) for a stun of `power` with `left_s` to go: as strong as the stun, fading out over
/// its last `fade_s`.
pub fn scramble(power: f32, left_s: f32, fade_s: f32) -> f32 {
    if left_s <= 0.0 {
        return 0.0;
    }
    power.clamp(0.0, 1.0) * (left_s / fade_s.max(1e-3)).min(1.0)
}

/// The gas look's next level (0..1): toward 1 in gas over `in_s`, toward 0 out of it over `out_s`.
pub fn gas_level(now: f32, inside: bool, dt: f32, in_s: f32, out_s: f32) -> f32 {
    if inside { (now + dt / in_s.max(1e-3)).min(1.0) } else { (now - dt / out_s.max(1e-3)).max(0.0) }
}

/// The view sways while stunned: the change of the sway since last frame goes onto our look angles.
fn emp_sway(
    data: Res<Data>,
    time: Res<Time>,
    me: Query<&Vitals, With<Controlled>>,
    mut control: ResMut<crate::client::LocalControl>,
    mut state: ResMut<StatusState>,
) {
    let (power, left) = me.iter().next().map_or((0.0, 0.0), |v| (v.wounds.emp_power, v.wounds.emp_s));
    let now = vetf_sim::emp::sway(&data.throwables.emp, power, left, time.elapsed_secs());
    let (dy, dp) = (now.0 - state.sway.0, now.1 - state.sway.1);
    if dy != 0.0 || dp != 0.0 {
        control.yaw = (control.yaw + dy).rem_euclid(std::f32::consts::TAU);
        control.pitch = (control.pitch + dp).clamp(-vetf_sim::input::MAX_PITCH, vetf_sim::input::MAX_PITCH);
    }
    state.sway = now;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_overlay(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<crate::render::throw_fx::ThrowFxData>,
    time: Res<Time>,
    view: Res<ThrowView>,
    me: Query<&Vitals, With<Controlled>>,
    camera: Query<(Entity, &GlobalTransform), With<ViewCamera>>,
    mut state: ResMut<StatusState>,
    mut sfx: Sfx,
    mut minimap: Option<ResMut<crate::minimap::HudScramble>>,
    mut parts: ParamSet<(
        Query<(&mut ImageNode, &mut Visibility), With<EmpStatic>>,
        Query<(&EmpBar, &mut Node, &mut BackgroundColor, &mut Visibility)>,
        Query<(&mut TextColor, &mut Node, &mut Visibility), With<EmpText>>,
        Query<(&mut BackgroundColor, &mut Visibility), With<GasTint>>,
        Query<(&mut ImageNode, &mut Visibility), With<GasGrime>>,
        Query<(&mut ImageNode, &mut Visibility), With<EmpEdges>>,
        Query<(&mut BackgroundColor, &mut Visibility), With<EmpFlash>>,
    )>,
) {
    let s = &fx.status;
    let v = me.iter().next().filter(|v| !v.health.dead);
    // The scramble.
    let k = v.map_or(0.0, |v| scramble(v.wounds.emp_power, v.wounds.emp_s, s.emp_fade_s));
    let jammed = k > 0.0;
    if jammed && !state.jammed {
        sfx.play(Play::new(cue::EMP_JAMMED));
    }
    // The hit flash: on a new hit (or a stronger pulse refreshing the stun), as strong as the pulse.
    let left = v.map_or(0.0, |v| v.wounds.emp_s);
    if let Some(v) = v.filter(|_| new_hit(state.emp_left, left)) {
        state.flash = Some((0.0, v.wounds.emp_power.clamp(0.0, 1.0)));
    }
    state.emp_left = left;
    let flash = match state.flash {
        Some((since, power)) => {
            let f = hit_flash(since, s.emp_flash_s) * power;
            state.flash = (f > 0.0).then_some((since + time.delta_secs(), power));
            f
        }
        None => 0.0,
    };
    // The minimap's own scramble, kept as strong and as long as the stun.
    if let (Some(v), Some(m)) = (v.filter(|_| jammed), minimap.as_mut()) {
        m.hit(v.wounds.emp_power, v.wounds.emp_s);
    }
    state.jammed = jammed;
    let tick = (time.elapsed_secs() * s.emp_flicker_hz.max(1.0)) as u32;
    let shown = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    for (mut img, mut vis) in &mut parts.p0() {
        *vis = shown(jammed);
        if jammed {
            if let Some(n) = state.noise.get(tick as usize % NOISE_FRAMES.max(1)) {
                img.image = n.clone();
            }
            img.color = Color::srgba(0.8, 0.95, 1.0, s.emp_static * k * (0.7 + 0.3 * hash(tick)));
        }
    }
    for (bar, mut node, mut bg, mut vis) in &mut parts.p1() {
        let seed = tick.wrapping_mul(131).wrapping_add(bar.0 * 17);
        let on = jammed && hash(seed) < 0.75;
        *vis = shown(on);
        if on {
            node.top = percent(hash(seed + 1) * 100.0);
            node.height = percent(0.4 + hash(seed + 2) * 3.5);
            node.left = percent((hash(seed + 3) - 0.5) * 8.0);
            let c = s.emp_bar_tints.get(bar.0 as usize % s.emp_bar_tints.len().max(1)).copied().unwrap_or((1.0, 1.0, 1.0));
            bg.0 = Color::linear_rgba(c.0, c.1, c.2, s.emp_bar_alpha * k * (0.4 + 0.6 * hash(seed + 4)));
        }
    }
    for (mut color, mut node, mut vis) in &mut parts.p2() {
        let flick = hash(tick ^ 0xBEEF) < 0.8;
        *vis = shown(jammed && flick);
        let (r, g, b) = s.emp_text_tint;
        color.0 = Color::linear_rgba(r, g, b, 0.9 * k);
        node.left = percent((hash(tick ^ 0xF00D) - 0.5) * 1.5);
    }
    // The crackling edges: a new frame with the static, flaring as the stun hits.
    for (mut img, mut vis) in &mut parts.p5() {
        *vis = shown(jammed);
        if jammed {
            if let Some(n) = state.edges.get((tick as usize).wrapping_mul(3) % NOISE_FRAMES.max(1)) {
                img.image = n.clone();
            }
            let (r, g, b) = s.emp_edge_tint;
            let a = (s.emp_edge_alpha * k * (0.65 + 0.35 * hash(tick ^ 0x5EED)) + flash).min(1.0);
            img.color = Color::linear_rgba(r, g, b, a);
        }
    }
    for (mut bg, mut vis) in &mut parts.p6() {
        *vis = shown(flash > 0.0);
        let (r, g, b) = s.emp_flash_tint;
        bg.0 = Color::linear_rgba(r, g, b, s.emp_flash_alpha * flash);
    }
    // In gas.
    let eye = camera.iter().next().map(|(_, t)| t.translation());
    let inside = v.is_some() && eye.is_some_and(|e| view.in_gas(&data.throwables, data.tick_dt(), e));
    state.gas = gas_level(state.gas, inside, time.delta_secs(), s.gas_in_s, s.gas_out_s);
    let g = state.gas;
    for (mut bg, mut vis) in &mut parts.p3() {
        *vis = shown(g > 0.0);
        let (r, gg, b) = s.gas_tint;
        bg.0 = Color::linear_rgba(r, gg, b, s.gas_tint_alpha * g);
    }
    for (mut img, mut vis) in &mut parts.p4() {
        *vis = shown(g > 0.0);
        img.color = Color::srgba(1.0, 1.0, 1.0, s.gas_grime_alpha * g);
    }
    // The blur: a lens focused a little past arm's length, opening up with the gas look (`gas_f_stops` at full).
    for (cam, _) in &camera {
        if g > 0.0 {
            state.blurred = true;
            commands.entity(cam).insert(DepthOfField {
                mode: DepthOfFieldMode::Gaussian,
                focal_distance: s.gas_focus_m,
                aperture_f_stops: s.gas_f_stops / g.max(0.05),
                max_circle_of_confusion_diameter: 48.0,
                max_depth: 200.0,
                ..default()
            });
        } else if state.blurred {
            commands.entity(cam).remove::<DepthOfField>();
        }
    }
    if g <= 0.0 {
        state.blurred = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scramble follows the stun: none without one, as strong as it, fading out over its last half second.
    #[test]
    fn the_scramble_follows_the_stun() {
        assert_eq!(scramble(1.0, 0.0, 0.5), 0.0);
        assert_eq!(scramble(1.0, 3.0, 0.5), 1.0);
        assert_eq!(scramble(0.4, 3.0, 0.5), 0.4);
        assert!((scramble(1.0, 0.25, 0.5) - 0.5).abs() < 1e-6, "fading out");
    }

    /// The hit: a pulse that starts or refreshes the stun is a new hit (the stun merely running down is not); its
    /// flash is full at once and gone after `flash_s`. The data's flash is short and the screen still shows.
    #[test]
    fn a_hit_flashes_the_screen_briefly() {
        assert!(new_hit(0.0, 4.0), "the stun starts");
        assert!(new_hit(1.0, 4.5), "a pulse refreshes it");
        assert!(!new_hit(4.0, 3.98), "running down");
        assert!(!new_hit(0.0, 0.0));
        assert_eq!(hit_flash(0.0, 0.3), 1.0);
        assert_eq!(hit_flash(0.3, 0.3), 0.0);
        assert!(hit_flash(0.1, 0.3) < 1.0 && hit_flash(0.1, 0.3) > hit_flash(0.2, 0.3));
        let s = crate::render::throw_fx::ThrowFxData::embedded().status;
        assert!(s.emp_flash_s > 0.0 && s.emp_flash_s <= 0.5, "a flash, not a blackout");
        assert!(s.emp_flash_alpha < 1.0, "never fully white");
        assert!(!s.emp_bar_tints.is_empty());
    }

    /// The gas look eases in while the view is in gas and out once it is not, within 0..1.
    #[test]
    fn the_gas_look_eases_in_and_out() {
        let (in_s, out_s, dt) = (0.4, 0.8, 0.1);
        let mut g = 0.0;
        for _ in 0..3 {
            g = gas_level(g, true, dt, in_s, out_s);
        }
        assert!((g - 0.75).abs() < 1e-5, "{g}");
        g = gas_level(g, true, dt, in_s, out_s);
        g = gas_level(g, true, dt, in_s, out_s);
        assert_eq!(g, 1.0);
        for _ in 0..4 {
            g = gas_level(g, false, dt, in_s, out_s);
        }
        assert!((g - 0.5).abs() < 1e-5, "{g}");
        for _ in 0..10 {
            g = gas_level(g, false, dt, in_s, out_s);
        }
        assert_eq!(g, 0.0);
    }

    /// The crackling edges: streaks along the edges, the middle of the screen clear; each frame different.
    #[test]
    fn the_edges_crackle_and_the_middle_stays_clear() {
        let (w, h) = (160, 90);
        let a = edge_frame(w, h, 1);
        assert_eq!(a.len(), w * h * 4);
        assert_ne!(a, edge_frame(w, h, 2));
        let alpha = |x: usize, y: usize| a[(y * w + x) * 4 + 3];
        let mut middle = 0u32;
        for y in h / 3..2 * h / 3 {
            for x in w / 3..2 * w / 3 {
                middle += alpha(x, y) as u32;
            }
        }
        assert_eq!(middle, 0, "the middle of the screen stays clear");
        let rim: u32 = (0..w).map(|x| alpha(x, 0) as u32 + alpha(x, h - 1) as u32).sum();
        assert!(rim > 0, "the edges glow");
    }

    /// The images: static noise differs frame to frame; grime is thickest toward the edges.
    #[test]
    fn the_static_and_the_grime_are_drawn() {
        let (w, h) = (64, 36);
        let a = static_frame(w, h, 1);
        let b = static_frame(w, h, 2);
        assert_eq!(a.len(), w * h * 4);
        assert_ne!(a, b);
        let g = grime_image(w, h);
        let alpha = |x: usize, y: usize| g[(y * w + x) * 4 + 3] as f32;
        let corner = (alpha(0, 0) + alpha(w - 1, 0) + alpha(0, h - 1) + alpha(w - 1, h - 1)) / 4.0;
        assert!(corner > alpha(w / 2, h / 2) * 0.9, "edges dirtier: {corner} vs {}", alpha(w / 2, h / 2));
    }
}
