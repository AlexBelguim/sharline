//! The whole game app, headless: every game plugin as `main` adds them ([`add_game`]), on Bevy's own plugins with no
//! window, no event loop and no render backend. Hosting and joining go over real UDP on localhost.
//!
//! Playtest 2026-10-12: "stop hosting closes the game still". Leaving a game (ESC > STOP HOSTING or LEAVE MATCH >
//! confirm, which sends `NetRequest::Leave`) must land on the main menu with the app still running: no panic, no
//! `AppExit`. The same for a client leaving, for a host leaving from the lobby, and in `--hub` mode.

use super::*;
use crate::net::{NetRequest, Role, Session};
use crate::screens::{ConfirmKind, Screen, Screens};
use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::time::TimeUpdateStrategy;
use bevy::window::ExitCondition;

/// A port nothing else holds right now.
pub(crate) fn free_port() -> u16 {
    std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port()
}

/// The game, headless: no window, no winit, no GPU (`backends: None`), no log subscriber (tests share the process),
/// a fixed 1/60 s per update.
pub(crate) fn headless(cli: Cli) -> App {
    // The pools `main` makes: asset loading (mikktspace tangents) needs the big IO stack, in a debug build even
    // for the range's meshes.
    big_stack_task_pools(None);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(Box::new(WgpuSettings { backends: None, ..default() })),
                ..default()
            })
            .set(AssetPlugin { file_path: config::assets_root().to_string_lossy().into_owned(), ..default() }),
    );
    // With no backend the render plugin leaves out the render world, but the components it syncs keep their hooks:
    // this keeps their queue (nothing drains it here).
    app.add_plugins(bevy::render::sync_world::SyncWorldPlugin);
    // No sound out of a test: a sound file's player goes as it comes (a worktree may also hold Git LFS pointers in
    // place of the .ogg files, which the decoder would choke on).
    app.add_observer(|add: On<Add, AudioPlayer<AudioSource>>, mut commands: Commands| {
        commands.entity(add.entity).remove::<AudioPlayer<AudioSource>>();
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    add_game(&mut app, cli, vetf_sim::GameData::embedded());
    app.finish();
    app.cleanup();
    app
}

pub(crate) fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

fn role(app: &App) -> Role {
    app.world().resource::<Session>().role
}

/// Update `apps` in turn, up to `max` rounds, until `done`; none of them may ask to exit (a panic fails the test by
/// itself). True if `done` came.
pub(crate) fn run(apps: &mut [&mut App], max: usize, done: impl Fn(&[&mut App]) -> bool) -> bool {
    for _ in 0..max {
        for app in apps.iter_mut() {
            app.update();
            assert!(app.should_exit().is_none(), "the app asked to exit: {:?}", app.should_exit());
        }
        if done(apps) {
            return true;
        }
    }
    false
}

/// Run `frames` rounds of `apps` (none may ask to exit or panic).
fn settle(apps: &mut [&mut App], frames: usize) {
    run(apps, frames, |_| false);
}

/// What STOP HOSTING / LEAVE MATCH does: the ESC menu and its confirm are open, CONFIRM sends `NetRequest::Leave`.
fn confirm_leave(app: &mut App) {
    let kind = if role(app) == Role::Host { ConfirmKind::StopHosting } else { ConfirmKind::LeaveMatch };
    {
        let mut screens = app.world_mut().resource_mut::<Screens>();
        screens.push(Screen::Esc);
        screens.push(Screen::Confirm(kind));
    }
    app.update();
    app.update();
    app.world_mut().write_message(NetRequest::Leave { reason: None });
}

/// The app left its game: on the main menu, offline, still running (a few seconds of frames after it).
fn assert_back_on_the_menu(app: &mut App, what: &str) {
    assert!(run(&mut [&mut *app], 120, |a| state(a[0]) == AppState::MainMenu), "{what}: never reached the menu");
    settle(&mut [&mut *app], 180);
    assert_eq!((state(app), role(app)), (AppState::MainMenu, Role::Offline), "{what}");
    assert!(app.world().get_resource::<crate::config::CurrentLevel>().is_none(), "{what}: the level is gone");
}

/// Host `map` straight from the command line (`--host`), until the host's own player is in the game.
fn hosting(map: &str, live: bool, hub: bool) -> App {
    let cli = Cli { host: Some(map.into()), live, hub, port: Some(free_port()), ..Cli::default() };
    let mut app = headless(cli);
    let in_game = run(&mut [&mut app], 600, |a| state(a[0]) == AppState::InGame);
    assert!(in_game, "hosting {map} never got in game (state {:?}, role {:?})", state(&app), role(&app));
    app
}

/// One test (they share the config folder override and UDP ports): the host leaves the gun range and hosts again,
/// leaves a team deathmatch lobby, a client leaves a host's game while the host plays on, and `--hub` leaves too.
#[test]
fn leaving_a_game_returns_to_the_menu_and_keeps_the_app_running() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    // The gun range (live): STOP HOSTING, then host it again from the menu and stop again.
    let mut range = hosting("range", true, false);
    confirm_leave(&mut range);
    assert_back_on_the_menu(&mut range, "stop hosting the range");
    range.world_mut().write_message(NetRequest::Host { map: "range".into(), lobby: false });
    assert!(run(&mut [&mut range], 600, |a| state(a[0]) == AppState::InGame), "hosting again after a stop");
    confirm_leave(&mut range);
    assert_back_on_the_menu(&mut range, "stop hosting the range a second time");
    drop(range);

    // A team deathmatch lobby: STOP HOSTING from the lobby.
    let mut lobby = hosting("showhome", false, false);
    confirm_leave(&mut lobby);
    assert_back_on_the_menu(&mut lobby, "stop hosting from the lobby");
    drop(lobby);

    // A client joins a host's range and leaves (LEAVE MATCH); the host plays on.
    let port = free_port();
    let mut host = headless(Cli { host: Some("range".into()), live: true, port: Some(port), ..Cli::default() });
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    let joined = run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame);
    assert!(joined, "the client never got in game (state {:?}, role {:?})", state(&client), role(&client));
    confirm_leave(&mut client);
    assert!(
        run(&mut [&mut host, &mut client], 240, |a| state(a[1]) == AppState::MainMenu),
        "leave match: the client never reached the menu"
    );
    settle(&mut [&mut host, &mut client], 120);
    assert_eq!((state(&client), role(&client)), (AppState::MainMenu, Role::Offline), "the client left");
    assert_eq!((state(&host), role(&host)), (AppState::InGame, Role::Host), "the host plays on");
    confirm_leave(&mut host);
    assert_back_on_the_menu(&mut host, "the host stops after the client left");
    drop((host, client));

    // `--hub`: the ship is the menu.
    let mut hub = hosting("range", true, true);
    confirm_leave(&mut hub);
    assert_back_on_the_menu(&mut hub, "stop hosting with the hub on");
    drop(hub);

    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// Station requests sent as the station menu sends them: through the app's own client.
fn request(app: &mut App, station: u16, action: vetf_sim::drill::run::StationAction) {
    use lightyear::prelude::{Client, MessageSender};
    let mut q = app.world_mut().query_filtered::<&mut MessageSender<vetf_net::StationRequest>, With<Client>>();
    for mut s in q.iter_mut(app.world_mut()) {
        s.send::<vetf_net::ReliableChannel>(vetf_net::StationRequest { station, action: action.clone() });
    }
}

/// A station's replicated state as `app` sees it.
fn station(app: &mut App, index: u16) -> Option<vetf_sim::drill::StationState> {
    let mut q = app.world_mut().query::<&vetf_net::RangeStation>();
    q.iter(app.world()).find(|s| s.0.index == index).map(|s| s.0.clone())
}

/// The drill targets `app` sees (their owners).
fn targets(app: &mut App) -> Vec<Option<u64>> {
    let mut q = app.world_mut().query::<&vetf_net::DrillTarget>();
    q.iter(app.world()).map(|t| t.0.owner).collect()
}

/// The range modes over the network (DESIGN_DELTAS 86): the host puts up The Yard's stations and a joined client sees
/// them; the host and the client each start a drill on their own station (as the menu sends it), both run at once and
/// both see every target; the client cannot stop the host's run; the host's STOP ends it and takes its bots down.
#[test]
fn the_range_runs_two_players_drills_at_once() {
    use vetf_sim::drill::run::StationAction;
    use vetf_sim::drill::{Phase, Setup};
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_range_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let mut host = headless(Cli { host: Some("range".into()), live: true, port: Some(port), ..Cli::default() });
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    let data = crate::range::RangeData::clone(host.world().resource());
    let defs = data.stations.for_map("range").to_vec();
    let (field, lane3) = (8u16, 2u16);
    assert_eq!((defs[field as usize].id.as_str(), defs[lane3 as usize].id.as_str()), ("field", "lane_3"));
    let mut seen = false;
    for _ in 0..300 {
        settle(&mut [&mut host, &mut client], 1);
        if station(&mut client, field).is_some() && station(&mut client, lane3).is_some() {
            seen = true;
            break;
        }
    }
    assert!(seen, "the client sees the host's stations");

    let setup = |i: u16| Setup::default_for(&data.modes, &defs[i as usize], &defs[i as usize].geo()).unwrap();
    request(&mut host, field, StationAction::Start(setup(field)));
    request(&mut client, lane3, StationAction::Start(setup(lane3)));
    // The countdown, then the runs.
    settle(&mut [&mut host, &mut client], 60 * 4);
    let (f, l) = (station(&mut host, field).unwrap(), station(&mut host, lane3).unwrap());
    assert_eq!(f.phase, Phase::Running, "{f:?}");
    assert_eq!(l.phase, Phase::Running, "{l:?}");
    assert_eq!(f.owner, Some(0), "the host's own run");
    let client_id = l.owner.expect("the client's run");
    assert_ne!(client_id, 0);
    let on_host = targets(&mut host);
    assert!(on_host.iter().filter(|o| **o == Some(0)).count() >= 2, "the round's two bots: {on_host:?}");
    assert!(on_host.contains(&Some(client_id)), "the lane's bot: {on_host:?}");
    let on_client = targets(&mut client);
    assert_eq!(on_client.len(), on_host.len(), "the client sees every target");
    assert_eq!(station(&mut client, lane3).unwrap().owner, Some(client_id));

    // Someone else's live run is not the client's to stop; the host's STOP ends it.
    request(&mut client, field, StationAction::Stop);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!(station(&mut host, field).unwrap().phase, Phase::Running, "the client cannot stop the host's run");
    request(&mut host, field, StationAction::Stop);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!(station(&mut host, field).unwrap().phase, Phase::Done { stopped: true });
    assert!(!targets(&mut host).contains(&Some(0)), "its bots went");
    assert_eq!(station(&mut client, field).unwrap().phase, Phase::Done { stopped: true }, "the client's board knows");
    assert_eq!(station(&mut host, lane3).unwrap().phase, Phase::Running, "the client's run goes on");

    confirm_leave(&mut client);
    settle(&mut [&mut host, &mut client], 120);
    confirm_leave(&mut host);
    assert_back_on_the_menu(&mut host, "stop hosting the range");
    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
