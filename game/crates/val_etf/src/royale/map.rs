//! The battle royale on the map (DIRECTION_LOG 40):
//! - the circles on the minimap and the full map ([`zone_uniforms`], drawn by `minimap.wgsl`): outside the circle
//!   red, its edge a red line, the next circle a white one;
//! - the landing pick ([`Screen::RoyalePick`]): while the pick runs, the whole map fills the screen with the clock;
//!   a click picks the landing spot (sent to the host as a [`LandingPick`]; the last click counts) and marks it.

use crate::AppState;
use crate::minimap::{MapMaterial, MapState, MapUniform};
use crate::screens::{EscPress, EscSystems, Screen, ScreenRoot, Screens, screen_on_top};
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use lightyear::prelude::*;
use vetf_net::*;
use vetf_sim::minimap::{MinimapBounds, WidgetFrame};
use vetf_sim::royale::Circle;

pub(super) fn build(app: &mut App) {
    app.init_resource::<LocalPick>()
        .add_systems(OnEnter(AppState::InGame), |mut pick: ResMut<LocalPick>| *pick = LocalPick::default())
        .add_systems(
            Update,
            (
                follow_pick,
                keep_esc.in_set(EscSystems::Top).run_if(screen_on_top(Screen::RoyalePick)),
                spawn_pick_root,
                click_pick,
                update_pick,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
}

/// A circle as the minimap shader takes it: its centre in image uv and its radius along u and v.
pub fn zone_uv(bounds: &MinimapBounds, c: &Circle) -> Vec4 {
    let uv = bounds.uv(c.centre);
    let ext = bounds.extent();
    Vec4::new(uv.x, uv.y, c.radius / ext.x.max(1e-3), c.radius / ext.y.max(1e-3))
}

/// The minimap's circle uniforms (now, next, flags) for a battle royale's state (none: nothing drawn). The circle
/// shows from the drop on (the start circle rings the map); the next one while it is known; outside is tinted once
/// the fight is on.
pub fn zone_uniforms(bounds: &MinimapBounds, s: Option<&RoyaleState>) -> (Vec4, Vec4, Vec4) {
    let Some(s) = s.filter(|s| s.stage != RoyaleStage::Waiting) else {
        return (Vec4::ZERO, Vec4::ZERO, Vec4::ZERO);
    };
    let now = zone_uv(bounds, &s.circle.now);
    let next = s.circle.next.map(|c| zone_uv(bounds, &c));
    let tint = if matches!(s.stage, RoyaleStage::Fight | RoyaleStage::Over) { 0.35 } else { 0.0 };
    let fx = Vec4::new(1.0, if next.is_some() { 1.0 } else { 0.0 }, tint, 0.0);
    (now, next.unwrap_or(Vec4::ZERO), fx)
}

/// This client's landing pick (for its marker) and the match it was made in.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct LocalPick {
    pub at: Option<Vec2>,
}

#[derive(Component)]
struct PickMap;
#[derive(Component)]
struct PickMarker;
#[derive(Component)]
struct PickClock;
#[derive(Component)]
struct PickNote;

/// How tall the map shows on the pick screen (px at 1080p), and the most it may be wide.
const PICK_H: f32 = 860.0;
const PICK_MAX_W: f32 = 1500.0;

/// The pick screen opens while the pick runs for a robot in the drop, and closes with it.
fn follow_pick(
    states: Query<&RoyaleState>,
    me: Query<&RoyaleSeat, With<Controlled>>,
    mut screens: ResMut<Screens>,
    mut pick: ResMut<LocalPick>,
) {
    let picking = states.iter().next().is_some_and(|s| s.stage == RoyaleStage::Pick)
        && me.iter().next().is_some_and(|s| s.entrant);
    if picking && !screens.contains(Screen::RoyalePick) {
        // A new pick: no spot yet.
        *pick = LocalPick::default();
        screens.insert_base(Screen::RoyalePick);
    } else if !picking && screens.contains(Screen::RoyalePick) {
        screens.remove(Screen::RoyalePick);
    }
}

/// Esc over the pick opens the ESC menu; it never closes the pick.
fn keep_esc(mut esc: ResMut<EscPress>, mut screens: ResMut<Screens>) {
    if esc.take() {
        screens.push(Screen::Esc);
    }
}

fn spawn_pick_root(
    screens: Res<Screens>,
    roots: Query<&ScreenRoot>,
    fonts: Res<UiFonts>,
    state: Res<MapState>,
    mut materials: ResMut<Assets<MapMaterial>>,
    mut commands: Commands,
) {
    if !screens.contains(Screen::RoyalePick) || roots.iter().any(|r| r.0 == Screen::RoyalePick) {
        return;
    }
    let material = materials.add(MapMaterial { u: MapUniform::default(), map: state.image.clone() });
    commands
        .spawn((
            ScreenRoot(Screen::RoyalePick),
            GlobalZIndex(92),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(kit::BG0.with_alpha(0.94)),
        ))
        .with_children(|r| {
            r.spawn(Node { column_gap: px(18), align_items: AlignItems::Baseline, ..default() }).with_children(|t| {
                t.spawn(fonts.text("PICK YOUR LANDING", Face::Display, 700, 30.0, kit::TEXT_HI, 0.06));
                t.spawn((PickClock, fonts.text("", Face::Display, 700, 30.0, kit::WARN, 0.06)));
            });
            r.spawn((
                PickNote,
                fonts.text(
                    "CLICK THE MAP. THE POD LANDS ON OPEN GROUND NEAREST YOUR SPOT, APART FROM THE OTHERS.",
                    Face::Display,
                    600,
                    13.0,
                    kit::TEXT_MID,
                    0.16,
                ),
            ));
            r.spawn((
                PickMap,
                MaterialNode(material),
                Node { width: px(PICK_H), height: px(PICK_H), ..default() },
                Button,
                Interaction::default(),
                RelativeCursorPosition::default(),
            ))
            .with_children(|m| {
                m.spawn((
                    PickMarker,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(22),
                        height: px(22),
                        margin: UiRect::all(px(-11)),
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(percent(50)),
                        ..default()
                    },
                    BorderColor::all(kit::WARN),
                    BackgroundColor(kit::WARN.with_alpha(0.35)),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
            });
        });
}

/// A click on the map picks the landing spot there (the host clamps it to the playable area and finds open ground).
fn click_pick(
    maps: Query<(&Interaction, &RelativeCursorPosition), (Changed<Interaction>, With<PickMap>)>,
    state: Res<MapState>,
    screens: Res<Screens>,
    mut pick: ResMut<LocalPick>,
    mut senders: Query<&mut MessageSender<LandingPick>, With<Client>>,
) {
    if screens.top() != Some(Screen::RoyalePick) {
        return;
    }
    let Some(bounds) = state.bounds.as_ref() else { return };
    for (i, rel) in &maps {
        let (Interaction::Pressed, Some(n)) = (*i, rel.normalized) else { continue };
        let at = bounds.world(n + Vec2::splat(0.5));
        pick.at = Some(at);
        info!("landing pick at {at}");
        for mut s in &mut senders {
            s.send::<ReliableChannel>(LandingPick { at });
        }
    }
}

/// The pick screen follows the map's picture, the clock, the start circle and the marker.
#[allow(clippy::type_complexity)]
fn update_pick(
    time: Res<Time>,
    state: Res<MapState>,
    pick: Res<LocalPick>,
    states: Query<&RoyaleState>,
    mut maps: Query<(&MaterialNode<MapMaterial>, &mut Node), (With<PickMap>, Without<PickMarker>)>,
    mut markers: Query<(&mut Node, &mut Visibility), (With<PickMarker>, Without<PickMap>)>,
    mut clocks: Query<&mut Text, With<PickClock>>,
    mut materials: ResMut<Assets<MapMaterial>>,
) {
    let (Some(bounds), Some(s)) = (state.bounds.as_ref(), states.iter().next()) else { return };
    let aspect = bounds.size[0] as f32 / bounds.size[1].max(1) as f32;
    let (mut w, mut h) = (PICK_H * aspect, PICK_H);
    if w > PICK_MAX_W {
        (w, h) = (PICK_MAX_W, PICK_MAX_W / aspect);
    }
    let zones = zone_uniforms(bounds, Some(s));
    for (node, mut n) in &mut maps {
        if n.width != px(w) || n.height != px(h) {
            n.width = px(w);
            n.height = px(h);
        }
        if let Some(mut m) = materials.get_mut(&node.0) {
            let f = WidgetFrame::whole();
            m.u = MapUniform {
                centre: f.centre_uv.extend(0.0).extend(0.0),
                axes: Vec4::new(f.axis_x.x, f.axis_x.y, f.axis_y.x, f.axis_y.y),
                shape: Vec4::new(1.0, 0.012, 0.004, 0.003),
                fx: Vec4::new(0.0, time.elapsed_secs(), 1.0, 0.0),
                outside: lin(kit::PANEL).with_w(1.0),
                border: lin(kit::STROKE_HI),
                zone_now: zones.0,
                zone_next: zones.1,
                zone_fx: zones.2,
            };
            if m.map != state.image {
                m.map = state.image.clone();
            }
        }
    }
    for (mut n, mut vis) in &mut markers {
        match pick.at {
            Some(at) => {
                let uv = bounds.uv(at);
                n.left = percent(uv.x * 100.0);
                n.top = percent(uv.y * 100.0);
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for mut t in &mut clocks {
        let want = vetf_sim::royale::circle::clock(s.stage_left_s);
        if t.0 != want {
            t.0 = want;
        }
    }
}

fn lin(c: Color) -> Vec4 {
    let l = c.to_linear();
    Vec4::new(l.red, l.green, l.blue, l.alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::royale::CircleNow;

    fn bounds() -> MinimapBounds {
        MinimapBounds::parse(include_str!("../../../../assets/maps/extraction/minimap.ron")).unwrap()
    }

    /// A circle maps to the minimap's uv: its centre where the bounds put it, its radius in uv along each axis.
    #[test]
    fn circles_land_on_the_map_picture() {
        let b = bounds();
        let c = Circle::new(Vec2::new(650.0, -550.0), 138.0);
        let z = zone_uv(&b, &c);
        let uv = b.uv(c.centre);
        assert!((z.x - uv.x).abs() < 1e-6 && (z.y - uv.y).abs() < 1e-6);
        assert!((z.z * b.extent().x - 138.0).abs() < 1e-2 && (z.w * b.extent().y - 138.0).abs() < 1e-2);
        // A point on the circle's east edge is one radius from the centre in uv.
        let edge = b.uv(c.centre + Vec2::new(138.0, 0.0));
        assert!(((edge.x - z.x) / z.z - 1.0).abs() < 1e-4);
    }

    /// Nothing outside a battle royale; the circle from the drop on; the next one while known; the tint once the fight
    /// is on.
    #[test]
    fn the_map_shows_the_circles_of_the_match() {
        let b = bounds();
        assert_eq!(zone_uniforms(&b, None).2, Vec4::ZERO);
        let waiting = RoyaleState::default();
        assert_eq!(zone_uniforms(&b, Some(&waiting)).2, Vec4::ZERO);
        let pick = RoyaleState {
            stage: RoyaleStage::Pick,
            circle: CircleNow { now: Circle::new(Vec2::new(650.0, -550.0), 860.0), ..Default::default() },
            ..Default::default()
        };
        let (_, _, fx) = zone_uniforms(&b, Some(&pick));
        assert_eq!((fx.x, fx.y, fx.z), (1.0, 0.0, 0.0), "the start circle, no next yet, no tint");
        let fight = RoyaleState {
            stage: RoyaleStage::Fight,
            circle: CircleNow { next: Some(Circle::new(Vec2::new(600.0, -500.0), 300.0)), ..pick.circle },
            ..pick
        };
        let (_, next, fx) = zone_uniforms(&b, Some(&fight));
        assert_eq!((fx.x, fx.y), (1.0, 1.0));
        assert!(fx.z > 0.0 && next.z > 0.0);
    }
}
