//! The SCAN on the HUD (DIRECTION_LOG 42; the skill is `scan.rs`). Additive: nothing in `hud.rs` changes.
//!
//! - **The dwell ring**: dots round the crosshair light up as the host counts our dwell on an enemy, and run back
//!   down off them. It shows through a scope too (it sits over the scope picture).
//! - **The SCAN chip** right of the crosshair: SCAN while a dwell runs, the seconds of cooldown left after a scan,
//!   SCAN READY for a moment when it is back.
//! - **The readout**: for `show_s` after a scan, over the scanned enemy's head (beside the crosshair while they are
//!   off screen): their weight class, and per body part its tier (pips in the tier colour), cores and shield left.
//! - **SCANNED**: when someone scans us (and their scan warns), the word over the crosshair and a mark on the ring
//!   round it toward where the scan came from, for `warn_s`.

use super::scan::ScanHud;
use crate::AppState;
use crate::render::hit_fx::on_screen;
use crate::render::{PlayerVisual, ViewCamera, vfov_of};
use crate::screens::Screens;
use crate::ui_kit::{self as kit, Face, UiFonts, UiImages};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use lightyear::prelude::Controlled;
use vetf_net::{PlayerId, PlayerInfo, Vitals};
use vetf_sim::Zone;
use vetf_sim::scan::{DWELL_STEPS, ScanPart, ScanReadout};

pub struct ScanHudPlugin;

impl Plugin for ScanHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_scan_hud)
            // Switched off (`frames.ron` `scan.enabled`): the layer stays hidden as it was spawned.
            .add_systems(
                Update,
                (update_ring, update_readout, update_warning)
                    .run_if(in_state(AppState::InGame))
                    .run_if(super::scan::scan_on),
            );
    }
}

/// Over the scope picture (-10) and the hit markers (-5), under the rest of the HUD.
const SCAN_Z: i32 = -4;
/// The ring round the crosshair: its radius and its dots (px at 1080p).
const RING_R: f32 = 22.0;
const DOT: f32 = 4.0;
/// SCAN READY shows this long when the cooldown ends.
const READY_FLASH_S: f32 = 1.2;
/// The SCANNED mark's distance from the crosshair (px).
const WARN_R: f32 = 70.0;

#[derive(Component)]
struct ScanLayer;
#[derive(Component)]
struct RingDot(u8);
#[derive(Component)]
struct ScanChip;
#[derive(Component)]
struct ReadoutPanel;
#[derive(Component)]
struct WarnText;
#[derive(Component)]
struct WarnMark;

fn spawn_scan_hud(mut commands: Commands, fonts: Res<UiFonts>) {
    let layer = commands
        .spawn((
            Name::new("scan HUD"),
            ScanLayer,
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            GlobalZIndex(SCAN_Z),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // The crosshair's centre.
    let centre = commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: percent(50), top: percent(50), ..default() },
            Pickable::IGNORE,
            ChildOf(layer),
        ))
        .id();
    for i in 0..DWELL_STEPS {
        let (x, y) = ring_spot(i, RING_R);
        commands.spawn((
            RingDot(i),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - DOT * 0.5),
                top: px(y - DOT * 0.5),
                width: px(DOT),
                height: px(DOT),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(kit::W20),
            Visibility::Hidden,
            ChildOf(centre),
        ));
    }
    commands.spawn((
        ScanChip,
        Node { position_type: PositionType::Absolute, left: px(RING_R + 12.0), top: px(-9.0), ..default() },
        fonts.text("", Face::Display, 700, 14.0, kit::TEXT_MID, 0.14),
        Visibility::Hidden,
        ChildOf(centre),
    ));
    commands.spawn((
        WarnText,
        Node {
            position_type: PositionType::Absolute,
            left: px(-60.0),
            top: px(-WARN_R - 34.0),
            width: px(120.0),
            ..default()
        },
        fonts.text("SCANNED", Face::Display, 700, 18.0, kit::WARN, 0.2),
        TextLayout::justify(Justify::Center),
        Visibility::Hidden,
        ChildOf(centre),
    ));
    commands.spawn((
        WarnMark,
        Node { position_type: PositionType::Absolute, width: px(26.0), height: px(5.0), ..default() },
        BackgroundColor(kit::WARN),
        UiTransform::IDENTITY,
        Visibility::Hidden,
        ChildOf(centre),
    ));
    commands.spawn((
        ReadoutPanel,
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            padding: UiRect::axes(px(8), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(kit::translucent(kit::BG0, 0.72)),
        BorderColor::all(kit::STROKE_HI),
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(layer),
    ));
}

/// Dot `i` of the ring (clockwise from the top), px off the centre (x right, y down).
pub fn ring_spot(i: u8, radius: f32) -> (f32, f32) {
    let a = std::f32::consts::TAU * i as f32 / DWELL_STEPS as f32;
    (a.sin() * radius, -a.cos() * radius)
}

/// What the SCAN chip says: SCAN while a dwell runs, the whole seconds of cooldown left, SCAN READY for a moment once
/// it is back; nothing when idle.
pub fn chip_text(dwell: u8, cooldown_s: f32, ready_flash_s: f32) -> Option<String> {
    if cooldown_s > 0.0 {
        Some(format!("SCAN {}", cooldown_s.ceil() as u32))
    } else if dwell > 0 {
        Some("SCAN".into())
    } else if ready_flash_s > 0.0 {
        Some("SCAN READY".into())
    } else {
        None
    }
}

/// The ring and the chip, from what the host told us (hidden dead and under a screen).
#[allow(clippy::type_complexity)]
fn update_ring(
    time: Res<Time>,
    hud: Res<ScanHud>,
    screens: Res<Screens>,
    me: Query<&Vitals, With<Controlled>>,
    mut layer: Query<&mut Visibility, (With<ScanLayer>, Without<RingDot>, Without<ScanChip>)>,
    mut dots: Query<(&RingDot, &mut BackgroundColor, &mut Visibility), Without<ScanLayer>>,
    mut chip: Query<
        (&mut Text, &mut TextColor, &mut Visibility),
        (With<ScanChip>, Without<RingDot>, Without<ScanLayer>),
    >,
    mut was_cooling: Local<bool>,
    mut ready_flash: Local<f32>,
) {
    let alive = me.iter().next().is_some_and(|v| !v.health.dead);
    let on = alive && screens.is_empty();
    for mut v in &mut layer {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
    let cooling = hud.cooldown_s > 0.0;
    *ready_flash = if *was_cooling && !cooling { READY_FLASH_S } else { (*ready_flash - time.delta_secs()).max(0.0) };
    *was_cooling = cooling;
    let dwell = if cooling { 0 } else { hud.progress.dwell };
    for (dot, mut bg, mut vis) in &mut dots {
        vis.set_if_neq(if dwell > 0 { Visibility::Inherited } else { Visibility::Hidden });
        bg.set_if_neq(BackgroundColor(if dot.0 < dwell { kit::TEAL } else { kit::W20 }));
    }
    for (mut text, mut color, mut vis) in &mut chip {
        let Some(words) = chip_text(dwell, hud.cooldown_s, *ready_flash) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        if text.0 != words {
            text.0 = words;
        }
        color.set_if_neq(TextColor(if cooling { kit::TEXT_MID } else { kit::TEAL }));
    }
}

/// A body part's line on the readout: its name, then its tier and cores and the shield left, or a dash with none.
pub fn part_line(zone: Zone, p: &ScanPart) -> String {
    let name = match zone {
        Zone::Head => "HEAD",
        Zone::Torso => "TORSO",
        Zone::Arms => "ARMS",
        Zone::Legs => "LEGS",
    };
    if p.tier == 0 {
        return format!("{name}  —");
    }
    let cores = match p.cores {
        0 => String::new(),
        1 => " · 1 CORE".to_string(),
        n => format!(" · {n} CORES"),
    };
    let left = if p.left_pct == 0 { "BROKEN".to_string() } else { format!("{}%", p.left_pct) };
    format!("{name}  T{}{cores} · {left}", p.tier)
}

/// The readout's header: SCAN, the name, and the weight class.
pub fn header_line(name: &str, r: &ScanReadout) -> String {
    format!("{} · {}", name.to_uppercase(), r.weight.label())
}

/// The readout: rebuilt when a new one comes in, placed over the target's head each frame (beside the crosshair while
/// they are off screen), hidden when it runs out.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_readout(
    mut commands: Commands,
    hud: Res<ScanHud>,
    screens: Res<Screens>,
    fonts: Res<UiFonts>,
    images: Res<UiImages>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<ViewCamera>>,
    players: Query<(&PlayerId, &PlayerInfo, Option<&Transform>, Has<PlayerVisual>, &Vitals)>,
    mut panel: Query<(Entity, &mut Node, &mut Visibility), With<ReadoutPanel>>,
    mut built: Local<Option<(u64, ScanReadout)>>,
) {
    let Some((panel_e, mut node, mut vis)) = panel.iter_mut().next() else { return };
    let Some((result, _)) = hud.result.as_ref().filter(|_| screens.is_empty()) else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let target = players.iter().find(|(id, ..)| id.0 == result.target);
    if *built != Some((result.target, result.readout)) {
        *built = Some((result.target, result.readout));
        let name = target.map_or("ENEMY".to_string(), |(_, info, ..)| info.name.clone());
        commands.entity(panel_e).despawn_children();
        commands.entity(panel_e).with_children(|p| {
            p.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|h| {
                h.spawn(fonts.text("SCAN", Face::Display, 700, 11.0, kit::TEAL, 0.16));
                h.spawn(fonts.text(header_line(&name, &result.readout), Face::Display, 700, 13.0, kit::TEXT_HI, 0.06));
                h.spawn(kit::weight_squares(kit::weight_lit(result.readout.weight)));
            });
            for zone in Zone::ALL {
                let part = result.readout.parts[zone];
                let ink = if part.tier == 0 { kit::TEXT_LOW } else { kit::tier_color(part.tier) };
                p.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    if part.tier > 0 {
                        r.spawn(kit::tier_pips(&images, part.tier));
                    }
                    r.spawn(fonts.text(part_line(zone, &part), Face::Display, 700, 12.0, ink, 0.06));
                });
            }
        });
    }
    // Over their head while they are on screen and alive, else beside the crosshair.
    let aspect = windows.iter().next().map_or(16.0 / 9.0, |w| w.width() / w.height().max(1.0));
    let over = camera.iter().next().zip(target).and_then(|((cam, projection), (.., t, visual, v))| {
        let t = t.filter(|_| visual && !v.health.dead)?;
        on_screen(cam, vfov_of(projection), aspect, t.translation + Vec3::Y * 2.0)
            .filter(|s| (0.02..0.98).contains(&s.x) && (0.05..0.95).contains(&s.y))
    });
    let (left, top) = match over {
        Some(s) => (percent(s.x * 100.0), percent(s.y * 100.0)),
        None => (percent(53), percent(42)),
    };
    if (node.left, node.top) != (left, top) {
        (node.left, node.top) = (left, top);
    }
    vis.set_if_neq(Visibility::Inherited);
}

/// Where the SCANNED mark sits round the crosshair for a scan from `from` seen from `eye` facing `forward` (level):
/// (x, y) px off the centre and its turn (radians, clockwise from up).
pub fn warn_spot(eye: Vec3, forward: Vec3, from: Vec3, radius: f32) -> (f32, f32, f32) {
    let fwd = forward.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let right = fwd.cross(Vec3::Y);
    let d = (from - eye).with_y(0.0).normalize_or(fwd);
    let a = d.dot(right).atan2(d.dot(fwd));
    (a.sin() * radius, -a.cos() * radius, a)
}

/// SCANNED: the word over the crosshair and the mark toward the newest scan's source, while a warning lasts.
#[allow(clippy::type_complexity)]
fn update_warning(
    hud: Res<ScanHud>,
    camera: Query<&GlobalTransform, With<ViewCamera>>,
    mut text: Query<&mut Visibility, (With<WarnText>, Without<WarnMark>)>,
    mut mark: Query<(&mut Node, &mut UiTransform, &mut Visibility), (With<WarnMark>, Without<WarnText>)>,
) {
    let newest = hud.warns.last().map(|(from, _)| *from);
    for mut v in &mut text {
        v.set_if_neq(if newest.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(cam) = camera.iter().next() else { return };
    for (mut node, mut turn, mut v) in &mut mark {
        let Some(from) = newest else {
            v.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (x, y, a) = warn_spot(cam.translation(), cam.forward().as_vec3(), from, WARN_R);
        (node.left, node.top) = (px(x - 13.0), px(y - 2.5));
        turn.rotation = Rot2::radians(a);
        v.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::data::WeightClass;

    /// The ring's dots go clockwise from the top; the chip says SCAN while dwelling, the cooldown's whole seconds, then
    /// SCAN READY for a moment.
    #[test]
    fn the_ring_and_the_chip() {
        let (x, y) = ring_spot(0, 20.0);
        assert!(x.abs() < 1e-4 && (y + 20.0).abs() < 1e-4, "the first dot at the top");
        let (x, y) = ring_spot(DWELL_STEPS / 4, 20.0);
        assert!((x - 20.0).abs() < 1e-3 && y.abs() < 1e-3, "a quarter: to the right (clockwise)");
        assert_eq!(chip_text(0, 7.3, 0.0).as_deref(), Some("SCAN 8"));
        assert_eq!(chip_text(5, 0.0, 0.0).as_deref(), Some("SCAN"));
        assert_eq!(chip_text(0, 0.0, 0.5).as_deref(), Some("SCAN READY"));
        assert_eq!(chip_text(0, 0.0, 0.0), None, "idle: nothing");
    }

    /// The readout's lines: tier, cores (once the halo-core model fills them) and the shield left, a dash for a part
    /// without a shield, BROKEN for one at nothing; the header names the weight class.
    #[test]
    fn the_readout_lines() {
        let p = |tier, cores, left_pct| ScanPart { tier, cores, left_pct };
        assert_eq!(part_line(Zone::Head, &p(4, 0, 100)), "HEAD  T4 · 100%");
        assert_eq!(part_line(Zone::Torso, &p(3, 6, 25)), "TORSO  T3 · 6 CORES · 25%");
        assert_eq!(part_line(Zone::Arms, &p(0, 0, 0)), "ARMS  —");
        assert_eq!(part_line(Zone::Legs, &p(1, 1, 0)), "LEGS  T1 · 1 CORE · BROKEN");
        let r = ScanReadout { parts: vetf_sim::ZoneTable::splat(p(2, 0, 50)), weight: WeightClass::Heavy };
        assert_eq!(header_line("lark", &r), "LARK · HEAVY");
    }

    /// The SCANNED mark points where the scan came from: ahead at the top, behind at the bottom, right to the right.
    #[test]
    fn the_scanned_mark_points_to_the_scanner() {
        let eye = Vec3::ZERO;
        let fwd = Vec3::NEG_Z;
        let (x, y, _) = warn_spot(eye, fwd, Vec3::new(0.0, 3.0, -30.0), 70.0);
        assert!(x.abs() < 1e-3 && (y + 70.0).abs() < 1e-3, "ahead: above the crosshair");
        let (x, y, _) = warn_spot(eye, fwd, Vec3::new(0.0, 0.0, 30.0), 70.0);
        assert!(x.abs() < 1e-3 && (y - 70.0).abs() < 1e-3, "behind: below");
        let (x, y, a) = warn_spot(eye, fwd, Vec3::new(30.0, 0.0, 0.0), 70.0);
        assert!((x - 70.0).abs() < 1e-3 && y.abs() < 1e-3 && (a - std::f32::consts::FRAC_PI_2).abs() < 1e-4, "right");
    }
}
