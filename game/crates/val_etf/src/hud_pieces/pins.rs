//! World pins (mockup 02): the mode's objectives and the extraction map's extracts marked where they are, a diamond
//! in the mark's colour under an ink chip with its name and distance. A pin hides when you are on top of it, when it
//! is far away, behind you or off screen, and while a menu is open. Never another player. Sizes: `hud.ron` `pins`.

use super::{Mark, PinsData, ground_distance, hud_data, marks, metres};
use crate::AppState;
use crate::minimap::Snap;
use crate::render::ViewCamera;
use crate::screens::Screens;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;

/// A pin, by its mark's key.
#[derive(Component)]
pub(super) struct Pin(String);

#[derive(Component)]
pub(super) struct PinText;

#[derive(Component)]
pub(super) struct PinDot;

/// The pins' own full-screen layer (not the HUD canvas: a pin sits on its point at any HUD SCALE).
#[derive(Component)]
pub(super) struct PinLayer;

/// Which marks get a pin (by the data's switches and distances).
pub(crate) fn wants_pin(p: &PinsData, m: &Mark, distance: f32) -> bool {
    let kind = if m.extract { p.extracts } else { p.objectives };
    p.enabled && kind && distance >= p.min_m && distance <= p.max_m
}

/// A pin's top-left (UI px) for its point on screen (`at`, UI px) and its size, kept `edge` inside the screen.
pub fn place(at: Vec2, size: Vec2, screen: Vec2, edge: f32) -> Vec2 {
    let x = (at.x - size.x / 2.0).clamp(edge, (screen.x - edge - size.x).max(edge));
    let y = (at.y - size.y).clamp(edge, (screen.y - edge - size.y).max(edge));
    Vec2::new(x, y)
}

pub(super) fn attach(mut commands: Commands, have: Query<(), With<PinLayer>>) {
    if !hud_data().pins.enabled || !have.is_empty() {
        return;
    }
    commands.spawn((
        PinLayer,
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        // under the HUD (the canvas draws over the pins)
        GlobalZIndex(-5),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    mut commands: Commands,
    snap: Res<Snap>,
    screens: Res<Screens>,
    ui_scale: Res<UiScale>,
    fonts: Option<Res<UiFonts>>,
    camera: Query<(&Camera, &GlobalTransform), With<ViewCamera>>,
    layer: Query<(Entity, &ComputedNode), With<PinLayer>>,
    mut pins: Query<(Entity, &Pin, &mut Node, &mut Visibility, &ComputedNode, &Children)>,
    mut texts: Query<&mut Text, With<PinText>>,
    mut dots: Query<&mut BackgroundColor, With<PinDot>>,
    kids: Query<&Children>,
) {
    let p = &hud_data().pins;
    let Ok((layer, layer_node)) = layer.single() else { return };
    let m = marks(&snap);
    let list: Vec<&Mark> = match &m {
        Some(m) => m.list.iter().filter(|k| wants_pin(p, k, ground_distance(m.pos, k.at))).collect(),
        None => Vec::new(),
    };
    // pins for marks that went away go too; new marks get one (placed from the next frame)
    for (e, pin, ..) in &pins {
        if !list.iter().any(|k| k.key == pin.0) {
            commands.entity(e).despawn();
        }
    }
    if let Some(fonts) = fonts.as_deref() {
        for k in &list {
            if pins.iter().any(|(_, pin, ..)| pin.0 == k.key) {
                continue;
            }
            spawn_pin(&mut commands, fonts, layer, k);
        }
    }
    let Some(m) = m.as_ref() else { return };
    let cam = camera.iter().next();
    let s = ui_scale.0.max(1e-3);
    let screen = layer_node.size() * layer_node.inverse_scale_factor();
    for (_, pin, mut node, mut vis, computed, children) in &mut pins {
        let Some(k) = list.iter().find(|k| k.key == pin.0) else { continue };
        let shown = screens.is_empty()
            && cam.is_some_and(|(cam, tf)| {
                let at = k.at + Vec3::Y * p.lift_m;
                match cam.world_to_viewport(tf, at) {
                    Ok(v) => {
                        let size = computed.size() * computed.inverse_scale_factor();
                        let tl = place(v / s, size, screen, p.edge_px);
                        node.left = px(tl.x);
                        node.top = px(tl.y);
                        true
                    }
                    Err(_) => false,
                }
            });
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        // the label and the colour follow the mark (an extract opening, a post changing hands)
        let want = format!("{}  {}", k.label, metres(ground_distance(m.pos, k.at)));
        for c in children.iter() {
            for e in std::iter::once(c).chain(kids.get(c).map(|g| g.iter().collect::<Vec<_>>()).unwrap_or_default()) {
                if let Ok(mut t) = texts.get_mut(e)
                    && t.0 != want
                {
                    t.0.clone_from(&want);
                }
                if let Ok(mut bg) = dots.get_mut(e)
                    && bg.0 != k.color
                {
                    bg.0 = k.color;
                }
            }
        }
    }
}

fn spawn_pin(commands: &mut Commands, fonts: &UiFonts, layer: Entity, k: &Mark) {
    let g = &kit::theme().geometry;
    let size = hud_data().pins.size;
    commands.spawn((
        Pin(k.key.clone()),
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(layer),
        children![
            (
                Node {
                    padding: UiRect::axes(px(7), px(1)),
                    border: UiRect::all(px(g.line_thin)),
                    border_radius: BorderRadius::all(px(g.radius_small)),
                    ..default()
                },
                BackgroundColor(kit::INK_COLOR),
                BorderColor::all(kit::INK_COLOR),
                children![(
                    PinText,
                    fonts.text(k.label.clone(), Face::Display, 700, 14.0, kit::ON_INK, 0.1),
                    TextLayout::no_wrap()
                )],
            ),
            (
                PinDot,
                Node { width: px(size), height: px(size), border: UiRect::all(px(g.line)), ..default() },
                UiTransform::from_rotation(Rot2::degrees(45.0)),
                BackgroundColor(k.color),
                BorderColor::all(kit::INK_COLOR),
            ),
        ],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(extract: bool) -> Mark {
        Mark { key: "k".into(), label: "SAFE".into(), at: Vec3::ZERO, color: Color::WHITE, extract }
    }

    /// Pins show between their distances, and each kind follows its switch.
    #[test]
    fn pins_follow_their_switches_and_distances() {
        let p = hud_data().pins.clone();
        assert!(wants_pin(&p, &mark(false), 38.0));
        assert!(!wants_pin(&p, &mark(false), p.min_m - 0.1), "standing on it");
        assert!(!wants_pin(&p, &mark(false), p.max_m + 1.0), "too far");
        let off = PinsData { extracts: false, ..p.clone() };
        assert!(!wants_pin(&off, &mark(true), 38.0));
        assert!(wants_pin(&off, &mark(false), 38.0));
        assert!(!wants_pin(&PinsData { enabled: false, ..p }, &mark(false), 38.0));
    }

    /// A pin sits centred over its point, its foot on it, and stays inside the screen's edge.
    #[test]
    fn pins_sit_on_their_point_and_stay_on_screen() {
        let screen = Vec2::new(1920.0, 1080.0);
        let size = Vec2::new(100.0, 50.0);
        assert_eq!(place(Vec2::new(960.0, 540.0), size, screen, 40.0), Vec2::new(910.0, 490.0));
        assert_eq!(place(Vec2::new(0.0, 0.0), size, screen, 40.0), Vec2::new(40.0, 40.0));
        assert_eq!(place(Vec2::new(5000.0, 5000.0), size, screen, 40.0), Vec2::new(1780.0, 990.0));
    }
}
