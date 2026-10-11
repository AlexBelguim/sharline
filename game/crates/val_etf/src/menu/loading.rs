//! The loading screen while the 3D hub is off (DIRECTION_LOG 27; with the hub on the drop-pod launch is the loading
//! screen, `hub::pod`). Leaving the menu for a match (HOST GAME, JOIN GAME, the range) covers the view with a plain
//! screen: LOADING, the map's name, what the connection says, and a thin progress mark. It goes once the match is up
//! and every scene it loads has arrived (the same test as the pod's), fading out over [`FADE_S`]; a failed session
//! back in the menu takes it at once. Scripted runs (`--screenshot`, `--demo-ui`, `--exit-after`) skip it.

use crate::AppState;
use crate::config::Cli;
use crate::hub::maps::MapRegistry;
use crate::net::{HostSettings, Role, Session};
use crate::ui_kit::*;
use bevy::prelude::*;

/// Over every screen, the CONNECTING one too (the name prompt is 200, popovers 130).
const LOADING_Z: i32 = 900;
/// The fade out once the map is in (seconds).
const FADE_S: f32 = 0.25;
/// Past this it gives up waiting for scenes that never arrive (seconds).
const GIVE_UP_S: f32 = 60.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnExit(AppState::MainMenu), start_loading)
        .add_systems(Update, run_loading.run_if(resource_exists::<Loading>));
}

/// The screen up: seconds since it came up, when its fade began.
#[derive(Resource, Debug)]
struct Loading {
    t: f32,
    leaving: Option<f32>,
    root: Entity,
}

#[derive(Component)]
struct LoadingFill;

#[derive(Component)]
struct LoadingStatus;

#[derive(Component)]
struct LoadingMap;

/// The map's name for the screen: the registry's, else its id.
pub fn map_name(reg: &MapRegistry, map: &str) -> String {
    reg.map(map).map_or_else(|| map.to_string(), |m| m.name.clone())
}

/// How opaque the screen is `t` seconds in: whole until the fade began at `leaving`, then gone over [`FADE_S`].
pub fn loading_alpha(t: f32, leaving: Option<f32>) -> f32 {
    leaving.map_or(1.0, |l| 1.0 - ((t - l) / FADE_S).clamp(0.0, 1.0))
}

fn start_loading(
    mut commands: Commands,
    cli: Res<Cli>,
    fonts: Res<UiFonts>,
    session: Res<Session>,
    host: Res<HostSettings>,
    reg: Res<MapRegistry>,
    existing: Option<Res<Loading>>,
) {
    if cli.automated() || existing.is_some() || session.role == Role::Offline {
        return;
    }
    // A host knows its map; a join learns it from the match (`run_loading`).
    let map = if session.role == Role::Host { map_name(&reg, &host.map) } else { String::new() };
    let root = commands
        .spawn((
            Name::new("loading screen"),
            GlobalZIndex(LOADING_Z),
            Interaction::None,
            bevy::ui::FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(BG0),
        ))
        .with_children(|c| {
            c.spawn(fonts.text("LOADING", Face::Display, 700, 28.0, TEXT_HI, 0.08));
            c.spawn((LoadingMap, fonts.text(map.to_uppercase(), Face::Display, 600, 16.0, TEXT_MID, 0.12)));
            c.spawn((Node { width: px(220), height: px(2), ..default() }, BackgroundColor(white(0.15)))).with_children(
                |b| {
                    b.spawn((
                        LoadingFill,
                        Node { width: percent(0), height: percent(100), ..default() },
                        BackgroundColor(TEXT_HI),
                    ));
                },
            );
            c.spawn((LoadingStatus, fonts.text(String::new(), Face::Display, 600, 13.0, TEXT_MID, 0.1)));
        })
        .id();
    commands.insert_resource(Loading { t: 0.0, leaving: None, root });
}

#[allow(clippy::too_many_arguments)]
fn run_loading(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    server: Res<AssetServer>,
    session: Res<Session>,
    reg: Res<MapRegistry>,
    scenes: Query<&WorldAssetRoot>,
    matches: Query<&vetf_net::MatchState>,
    mut loading: ResMut<Loading>,
    mut nodes: Query<&mut BackgroundColor>,
    mut fills: Query<&mut Node, With<LoadingFill>>,
    mut texts: ParamSet<(Query<&mut Text, With<LoadingStatus>>, Query<&mut Text, With<LoadingMap>>)>,
    mut colors: Query<&mut TextColor>,
    tree: Query<&Children>,
) {
    loading.t += time.delta_secs();
    let t = loading.t;
    // A failed join or host is back in the menu: at once.
    if *state.get() == AppState::MainMenu {
        commands.entity(loading.root).try_despawn();
        commands.remove_resource::<Loading>();
        return;
    }
    let (ready, progress) = crate::hub::pod::map_loaded(state.get(), &server, &scenes, &session);
    if loading.leaving.is_none() && (ready || t >= GIVE_UP_S) {
        loading.leaving = Some(t);
    }
    let alpha = loading_alpha(t, loading.leaving);
    if alpha <= 0.0 {
        commands.entity(loading.root).try_despawn();
        commands.remove_resource::<Loading>();
        return;
    }
    if let Ok(mut bg) = nodes.get_mut(loading.root) {
        bg.0 = BG0.with_alpha(alpha);
    }
    for e in tree.iter_descendants(loading.root) {
        if let Ok(mut c) = colors.get_mut(e) {
            c.0 = c.0.with_alpha(alpha);
        }
    }
    for mut n in &mut fills {
        n.width = percent(progress * 100.0);
    }
    let status = session.status.clone().unwrap_or_default().to_uppercase();
    for mut s in &mut texts.p0() {
        if s.0 != status {
            s.0.clone_from(&status);
        }
    }
    if let Some(m) = matches.iter().next() {
        let name = map_name(&reg, &m.map).to_uppercase();
        for mut s in &mut texts.p1() {
            if s.0 != name {
                s.0.clone_from(&name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screen stays whole until the map is in, then fades over a quarter second.
    #[test]
    fn the_loading_screen_fades_once_the_map_is_in() {
        assert_eq!(loading_alpha(5.0, None), 1.0);
        assert_eq!(loading_alpha(5.0, Some(5.0)), 1.0);
        assert!((loading_alpha(5.0 + FADE_S / 2.0, Some(5.0)) - 0.5).abs() < 1e-4);
        assert_eq!(loading_alpha(5.0 + FADE_S, Some(5.0)), 0.0);
    }

    /// The map's name is the registry's.
    #[test]
    fn the_loading_screen_names_the_map() {
        let reg = MapRegistry::embedded();
        assert_eq!(map_name(&reg, "showhome_v3"), reg.map("showhome_v3").unwrap().name);
        assert_eq!(map_name(&reg, "nowhere"), "nowhere");
    }
}
