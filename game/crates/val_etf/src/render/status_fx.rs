//! What the EMP and the corrosive gas do to our own view (throwables round; the rules are `vetf_sim::emp` and
//! `vetf_sim::gas`, the world's look `throw_fx`):
//!
//! - **EMP stun** (our replicated `Wounds::emp_s`, the host's): the HUD is scrambled. Static noise flickers over the
//!   screen, glitch bars tear across it and SYSTEMS JAMMED stutters at the top, all as strong as the stun and fading
//!   out over its last half second; a glitch sting plays as it hits. The view sways (`vetf_sim::emp::sway`, added to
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
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct StatusLook {
    /// The scramble at full strength: the static's opacity, how many glitch bars tear across, their opacity.
    pub emp_static: f32,
    pub emp_bars: u32,
    pub emp_bar_alpha: f32,
    /// The static and the bars change this many times a second.
    pub emp_flicker_hz: f32,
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
    grime: Handle<Image>,
    /// The sway last added to our look (yaw, pitch; radians).
    sway: (f32, f32),
    /// The stun was on last frame (the sting plays as it starts).
    jammed: bool,
    /// How far into the gas look we are (0..1).
    pub gas: f32,
    /// The view camera has the gas blur on.
    blurred: bool,
}

impl StatusState {
    fn reset(&mut self) {
        self.sway = (0.0, 0.0);
        self.jammed = false;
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
}

#[derive(Component)]
struct EmpStatic;

#[derive(Component)]
struct EmpBar(u32);

#[derive(Component)]
struct EmpText;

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
    commands.spawn((
        EmpText,
        Node { position_type: PositionType::Absolute, top: percent(12), width: percent(100), ..default() },
        fonts.text("SYSTEMS JAMMED", crate::ui_kit::Face::Display, 700, 28.0, Color::srgba(0.55, 0.9, 1.0, 0.0), 0.2),
        TextLayout::justify(Justify::Center),
        Visibility::Hidden,
        ChildOf(root),
    ));
}

/// How strong the scramble is (0..1) for a stun of `power` with `left_s` to go: as strong as the stun, fading out over
/// its last half second.
pub fn scramble(power: f32, left_s: f32) -> f32 {
    if left_s <= 0.0 {
        return 0.0;
    }
    power.clamp(0.0, 1.0) * (left_s / 0.5).min(1.0)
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
    )>,
) {
    let s = &fx.status;
    let v = me.iter().next().filter(|v| !v.health.dead);
    // The scramble.
    let k = v.map_or(0.0, |v| scramble(v.wounds.emp_power, v.wounds.emp_s));
    let jammed = k > 0.0;
    if jammed && !state.jammed {
        sfx.play(Play::new(cue::EMP_JAMMED));
    }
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
            let c = match bar.0 % 3 {
                0 => (0.2, 0.95, 1.0),
                1 => (1.0, 0.25, 0.85),
                _ => (0.9, 0.95, 1.0),
            };
            bg.0 = Color::srgba(c.0, c.1, c.2, s.emp_bar_alpha * k * (0.4 + 0.6 * hash(seed + 4)));
        }
    }
    for (mut color, mut node, mut vis) in &mut parts.p2() {
        let flick = hash(tick ^ 0xBEEF) < 0.8;
        *vis = shown(jammed && flick);
        color.0 = Color::srgba(0.55, 0.9, 1.0, 0.9 * k);
        node.left = percent((hash(tick ^ 0xF00D) - 0.5) * 1.5);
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
        assert_eq!(scramble(1.0, 0.0), 0.0);
        assert_eq!(scramble(1.0, 3.0), 1.0);
        assert_eq!(scramble(0.4, 3.0), 0.4);
        assert!((scramble(1.0, 0.25) - 0.5).abs() < 1e-6, "fading out");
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
