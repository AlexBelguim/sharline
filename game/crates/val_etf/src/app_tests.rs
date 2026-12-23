//! The whole game app, headless: every game plugin as `main` adds them ([`add_game`]), on Bevy's own plugins with no
//! window, no event loop and no render backend. Hosting and joining go over real UDP on localhost.
//!
//! Playtest 2026-10-12: "stop hosting closes the game still". Leaving a game (ESC > STOP HOSTING or LEAVE MATCH >
//! confirm, which sends `NetRequest::Leave`) must land on the main menu with the app still running: no panic, no
//! `AppExit`. The same for a client leaving, for a host leaving from the lobby, and in `--hub` mode.

mod light_models;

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
/// a fixed 1/60 s per update, and one pixel for each picture inside a model ([`light_models`]).
pub(crate) fn headless(cli: Cli) -> App {
    // The pools `main` makes: asset loading (mikktspace tangents) needs the big IO stack, in a debug build even
    // for the range's meshes.
    big_stack_task_pools(None);
    let mut app = App::new();
    light_models::install(&mut app, config::assets_root());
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

/// The big files (guns, bodies, arms, the kit) `app` is still loading.
fn loading(app: &App) -> usize {
    let world = app.world();
    let server = world.resource::<AssetServer>();
    world.get_resource::<crate::weapon_models::WeaponModels>().map_or(0, |m| m.loading(server))
        + world.get_resource::<crate::render::rain::BodyModels>().map_or(0, |m| m.loading(server))
        + world.get_resource::<crate::render::fp_arms::FpArmsModel>().map_or(0, |m| m.loading(server))
        + world.get_resource::<crate::showhome_kit::ShowhomeKitAssets>().map_or(0, |m| m.loading(server))
}

/// Drop `apps` once what they load is in. A dropped app's loads run on in the process's shared task pool, their
/// results kept for an app that is gone: the next app would load its own few gigabytes on top of them.
fn close<const N: usize>(mut apps: [App; N]) {
    let start = std::time::Instant::now();
    while apps.iter().map(loading).sum::<usize>() > 0 {
        assert!(start.elapsed() < Duration::from_secs(180), "still loading: {:?}", apps.each_ref().map(loading));
        apps.iter_mut().for_each(App::update);
        std::thread::sleep(Duration::from_millis(5));
    }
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
pub(crate) fn settle(apps: &mut [&mut App], frames: usize) {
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
    close([range]);

    // A team deathmatch lobby: STOP HOSTING from the lobby.
    let mut lobby = hosting("showhome", false, false);
    confirm_leave(&mut lobby);
    assert_back_on_the_menu(&mut lobby, "stop hosting from the lobby");
    close([lobby]);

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
    close([host, client]);

    // `--hub`: the ship is the menu.
    let mut hub = hosting("range", true, true);
    confirm_leave(&mut hub);
    assert_back_on_the_menu(&mut hub, "stop hosting with the hub on");
    close([hub]);

    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// `--host range --live --offline`: the game runs with no invite, no LAN address and no seat for anyone, on this
/// machine's own address only, even while something else holds the hosting port. The ESC menu pauses it, however
/// long, and it plays on and leaves cleanly. WHO CAN JOIN is as it was for the next game.
#[test]
fn a_game_played_alone_needs_no_network_and_pauses() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_alone_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let taken = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let mut app =
        headless(Cli { host: Some("range".into()), live: true, offline: true, port: Some(port), ..Cli::default() });
    let access = app.world().resource::<crate::net::HostSettings>().access;
    assert!(run(&mut [&mut app], 600, |a| state(a[0]) == AppState::InGame), "never got in game");
    settle(&mut [&mut app], 60);
    let session = app.world().resource::<Session>();
    assert!(session.alone());
    assert_eq!((session.lan_addr, session.join_code.clone()), (None, None));
    let server = session.server.unwrap();
    let addr = app.world().get::<lightyear::prelude::LocalAddr>(server).unwrap().0;
    assert!(addr.ip().is_loopback(), "{addr}");
    assert_eq!(app.world().resource::<crate::server::Seats>().free(), 0, "no seat for anyone");

    let ticked = |app: &App| app.world().resource::<Time<Fixed>>().elapsed();
    app.world_mut().resource_mut::<Screens>().push(Screen::Esc);
    settle(&mut [&mut app], 2);
    let at = ticked(&app);
    settle(&mut [&mut app], 60 * 30);
    assert_eq!(ticked(&app), at, "paused under the ESC menu");
    assert_eq!((state(&app), role(&app)), (AppState::InGame, Role::Host), "half a minute's pause drops nobody");
    app.world_mut().resource_mut::<Screens>().pop();
    settle(&mut [&mut app], 120);
    assert!(ticked(&app) > at + Duration::from_secs(1), "plays on");
    assert_eq!((state(&app), role(&app)), (AppState::InGame, Role::Host));

    confirm_leave(&mut app);
    assert_back_on_the_menu(&mut app, "leaving a game played alone");
    assert!(!app.world().resource::<Time<Virtual>>().is_paused(), "the menu's time runs");
    assert_eq!(app.world().resource::<crate::net::HostSettings>().access, access, "WHO CAN JOIN stays");
    close([app]);

    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// QUEST 1 from the menu ([`NetRequest::Mission`]): alone and offline, straight into the mission with looting on, the
/// player down with an empty gun and the mission's own boxes in the houses; and back to the menu once the match returns
/// to the lobby. HOST GAME's mode and raid switch stay.
#[test]
fn a_quest_starts_from_the_menu_and_goes_back_there() {
    use vetf_net::{MatchMode, MatchPhase, MatchState, PlayerWeapon, Vitals, WorldContainer};
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_quest_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
    vetf_maps::register();

    let mut app = headless(Cli::default());
    let raid = {
        let mut host = app.world_mut().resource_mut::<crate::net::HostSettings>();
        host.raid = true;
        (host.mode, host.raid)
    };
    settle(&mut [&mut app], 10);
    app.world_mut().write_message(NetRequest::Mission { id: "q1_nobody_home".into() });
    assert!(run(&mut [&mut app], 1200, |a| state(a[0]) == AppState::InGame), "never got in game");
    // the pod's fall and a second more
    settle(&mut [&mut app], 60 * 7);
    assert!(app.world().resource::<Session>().alone());
    let world = app.world_mut();
    let m = world.query::<&MatchState>().single(world).unwrap().clone();
    assert_eq!((m.mode, m.phase, m.settings.raid), (MatchMode::Campaign, MatchPhase::Live, false));
    assert_eq!(crate::campaign::mission_of(&m).map(|m| m.id.as_str()), Some("q1_nobody_home"));
    let (v, w) = world.query::<(&Vitals, &PlayerWeapon)>().single(world).expect("one player");
    assert!(!v.health.dead, "down from the pod");
    assert!(w.0.rounds.iter().all(|r| *r == 0), "with nothing to shoot: {:?}", w.0.rounds);
    let props: Vec<String> = world.query::<&WorldContainer>().iter(world).filter_map(|c| c.prop.clone()).collect();
    assert!(props.iter().any(|p| p == "ammo_box") && props.iter().any(|p| p == "duffel"), "{props:?}");

    world.query::<&mut MatchState>().single_mut(world).unwrap().phase = MatchPhase::Lobby;
    assert_back_on_the_menu(&mut app, "a quest's end");
    let host = app.world().resource::<crate::net::HostSettings>();
    assert_eq!((host.mode, host.raid), raid, "HOST GAME stays as it was");
    assert!(!app.world().resource::<crate::world_loot::LootRules>().enabled, "looting is off again");
    close([app]);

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

/// The range modes over the network on the fjord range (DESIGN_DELTAS 86, 88): the host puts up its stations and a
/// joined client sees them. The main range is ONE station (DIRECTION_LOG 37) and runs one player's drill at a time:
/// the host starts it; the client can neither start it, change its options nor stop it while the host's run is on,
/// and runs a drill of its own at the nest beside it; once the host stops, the client sets the main range up and
/// takes it over (its own nest run ends: one run per player). Requests go as the console and the menu send them.
#[test]
fn the_main_range_runs_one_players_drill_at_a_time() {
    use vetf_sim::drill::console::{ConsoleRow, step};
    use vetf_sim::drill::run::StationAction;
    use vetf_sim::drill::{Phase, Setup};
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_range_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let map = vetf_sim::maps::fjord_range::MAP_ID;
    let mut host = headless(Cli { host: Some(map.into()), live: true, port: Some(port), ..Cli::default() });
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    let data = crate::range::RangeData::clone(host.world().resource());
    let defs = data.stations.for_map(map).to_vec();
    let index = |id: &str| defs.iter().position(|s| s.id == id).unwrap() as u16;
    let (main, nest) = (index("main"), index("nest"));
    let mut seen = false;
    for _ in 0..300 {
        settle(&mut [&mut host, &mut client], 1);
        if station(&mut client, main).is_some() && station(&mut client, nest).is_some() {
            seen = true;
            break;
        }
    }
    assert!(seen, "the client sees the host's stations");
    // The client's player walks up to the nest (moved there on the host: its runs end when it is far off).
    let client_id = {
        let world = client.world_mut();
        let mut me = world.query_filtered::<&vetf_net::PlayerId, With<lightyear::prelude::Controlled>>();
        me.iter(world).next().expect("the client's player").0
    };
    {
        let at = defs[nest as usize].geo().stand;
        let world = host.world_mut();
        let mut q = world.query::<(&vetf_net::PlayerId, &mut vetf_net::PlayerMove)>();
        for (id, mut mv) in q.iter_mut(world) {
            if id.0 == client_id {
                mv.0.pos = at;
            }
        }
    }
    let setup = |i: u16| Setup::default_for(&data.modes, &defs[i as usize], &defs[i as usize].geo()).unwrap();
    request(&mut host, main, StationAction::Start(setup(main)));
    settle(&mut [&mut host, &mut client], 30);
    // The main range is the host's now: the client's START, option and STOP are refused.
    let other =
        step(&data.modes, &defs[main as usize], &defs[main as usize].geo(), &setup(main), ConsoleRow::Difficulty, 1);
    request(&mut client, main, StationAction::Start(setup(main)));
    request(&mut client, main, StationAction::Configure(other.clone()));
    request(&mut client, main, StationAction::Stop);
    request(&mut client, nest, StationAction::Start(setup(nest)));
    // The countdown, then the runs.
    settle(&mut [&mut host, &mut client], 60 * 4);
    let (m, n) = (station(&mut host, main).unwrap(), station(&mut host, nest).unwrap());
    assert_eq!((m.phase, m.owner, m.setup.as_ref()), (Phase::Running, Some(0), Some(&setup(main))), "the host's run");
    assert_eq!((n.phase, n.owner), (Phase::Running, Some(client_id)), "the client's run at the nest");
    let on_host = targets(&mut host);
    assert!(on_host.contains(&Some(0)) && on_host.contains(&Some(client_id)), "both runs' targets: {on_host:?}");
    assert_eq!(targets(&mut client).len(), on_host.len(), "the client sees every target");
    assert_eq!(station(&mut client, main).unwrap().owner, Some(0), "the client's console says IN USE");

    // The host's STOP frees it; the client sets it up and takes it over, which ends its nest run.
    request(&mut host, main, StationAction::Stop);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!(station(&mut host, main).unwrap().phase, Phase::Done { stopped: true });
    assert!(!targets(&mut host).contains(&Some(0)), "its bots went");
    request(&mut client, main, StationAction::Configure(other.clone()));
    settle(&mut [&mut host, &mut client], 30);
    let m = station(&mut client, main).unwrap();
    assert_eq!((m.phase, m.setup.as_ref()), (Phase::Idle, Some(&other)), "set up for everyone to see");
    request(&mut client, main, StationAction::Start(other.clone()));
    settle(&mut [&mut host, &mut client], 30);
    let (m, n) = (station(&mut host, main).unwrap(), station(&mut host, nest).unwrap());
    assert_eq!((m.phase, m.owner), (Phase::Countdown, Some(client_id)), "the client's run now");
    assert_eq!(n.phase, Phase::Done { stopped: true }, "one run per player");

    confirm_leave(&mut client);
    settle(&mut [&mut host, &mut client], 120);
    confirm_leave(&mut host);
    assert_back_on_the_menu(&mut host, "stop hosting the range");
    close([host, client]);
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// One game on the range holds little picture data: the models come without theirs, and the loose files the headless
/// game still decodes stay few. Every networked test runs two such games at once.
#[test]
fn a_headless_game_decodes_few_pictures() {
    let mut app = hosting("range", true, false);
    let start = std::time::Instant::now();
    while loading(&app) > 0 {
        assert!(start.elapsed() < Duration::from_secs(180), "still loading: {}", loading(&app));
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    settle(&mut [&mut app], 60);
    let server = app.world().resource::<AssetServer>();
    let mut held: Vec<(f32, String)> = (app.world().resource::<Assets<Image>>().iter())
        .filter_map(|(id, i)| {
            let name = server.get_path(id).map_or_else(|| "made by the game".into(), |p| p.to_string());
            Some((i.data.as_ref()?.len() as f32 / 1048576.0, format!("{name} {:?}", i.size())))
        })
        .collect();
    held.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total: f32 = held.iter().map(|h| h.0).sum();
    println!("{total:.0} MiB of pictures in {} images; the biggest: {:#?}", held.len(), &held[..held.len().min(25)]);
    assert!(total < 600.0, "{total:.0} MiB: {:#?}", &held[..held.len().min(10)]);
    close([app]);
}
