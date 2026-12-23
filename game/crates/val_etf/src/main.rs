//! SHARD/LINE (working title, codename "val etf"): a host-and-join extraction-shooter prototype.
//!
//! One binary does everything: the main menu can host (listen server: server + local player in one app)
//! or join a friend's game. See `game/README.md` for controls and command-line options.

// Bevy systems take their dependencies as parameters and filter with tuple types.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod bots;
mod build_decals;
mod build_editor;
mod build_editor_ui;
mod build_gizmo;
mod build_hotbar;
mod build_layer;
mod build_pins;
mod build_rules;
mod build_notes;
mod capture;
mod campaign;
mod client;
mod config;
mod crossfade;
mod death;
mod demo_mode;
mod dev_reload;
mod esc_menu;
mod extraction;
mod film;
mod first_run;
mod fjord;
mod foliage;
mod frame_stats;
mod frames;
mod frontline;
mod glass;
mod ground_cover;
use vetf_art::harbour;
mod new_maps;
mod hub;
mod hud;
mod hud_pieces;
mod impacts;
mod interact;
mod invite;
mod iroh_transport;
mod layer_lights;
mod lighting;
mod loadout;
mod lobby;
mod boss;
mod machines;
mod map_materials;
mod map_perf;
mod menu;
mod minimap;
mod net;
mod new_names;
mod perf_probe;
mod radial;
mod quests;
mod raid;
mod range;
mod render;
mod royale;
mod scope_zoom;
mod scoreboard;
mod screens;
mod server;
mod settings;
mod shared;
mod showcase;
mod showhome_ground;
mod showhome_kit;
mod showhome_v3;
mod social;
mod sound;
mod stash;
mod streaks;
mod texture_style;
mod throwables;
mod ui_kit;
mod ui_sheet;
mod user_config;
mod world_loot;
mod video;
mod view_distance;
mod viewer;
mod weapon_models;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use config::Cli;
use std::time::Duration;

/// The app's state (menus, joining, in a match): `vetf_art`'s, which the maps' art plugins use too.
pub use vetf_art::AppState;

/// The stack each IO and async-compute thread gets (bytes).
const TASK_THREAD_STACK: usize = 64 << 20;

/// Bevy's IO and async-compute task pools, made before `TaskPoolPlugin` (it keeps pools that already exist) with
/// the same thread counts but a far bigger stack. Asset loading runs on the IO pool, and Bevy's glTF loader computes
/// missing tangents with mikktspace, whose grouping step recurses once per connected triangle. A large smooth
/// surface in the extraction kit overflowed the default 2 MiB stack ("IO Task Pool has overflowed its stack").
/// The stack is reserved address space; Windows commits it only as it is used.
fn big_stack_task_pools(env_threads: Option<&str>) {
    use bevy::tasks::{AsyncComputeTaskPool, IoTaskPool, TaskPoolBuilder};
    let total = env_threads
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| *n > 0)
        .map(|n| n.max(2))
        .unwrap_or_else(bevy::tasks::available_parallelism);
    // TaskPoolOptions' defaults: a quarter of the threads each, at least 1 and at most 4.
    let quarter = |n: usize| ((n as f32 * 0.25).round() as usize).clamp(1, 4);
    let io = quarter(total);
    let async_compute = quarter(total);
    IoTaskPool::get_or_init(|| {
        TaskPoolBuilder::new().num_threads(io).thread_name("IO Task Pool".into()).stack_size(TASK_THREAD_STACK).build()
    });
    AsyncComputeTaskPool::get_or_init(|| {
        TaskPoolBuilder::new()
            .num_threads(async_compute)
            .thread_name("Async Compute Task Pool".into())
            .stack_size(TASK_THREAD_STACK)
            .build()
    });
}

fn main() -> AppExit {
    // The maps in their own crates (`vetf_maps`), registered with the simulation before anything builds a map.
    vetf_maps::register();
    // Maps written only as data (`assets/maps/<id>/map.ron` + sector files, docs/dev/MAP_DATA.md), after the code maps.
    vetf_sim::maps::data_map::register_all(&config::assets_root());
    // Capture mode (pictures of a map for agents, hidden and silent): its own start-up (`capture.rs`).
    let args: Vec<String> = std::env::args().skip(1).collect();
    if capture::requested(&args) {
        return capture::main(&args);
    }
    // Pictures of the menus (`--ui-sheet <folder>`, ui_sheet.rs).
    if ui_sheet::requested(&args) {
        return ui_sheet::main(&args);
    }
    // The map viewer (`--view <map>`, docs/dev/VIEWER.md): a window on one map, no menu, no match.
    if viewer::requested(&args) {
        return viewer::main(&args);
    }
    let cli = Cli::parse();
    let mut data = config::load_game_data();
    // The frames players see for now (showcase.ron).
    showcase::Showcase::load().apply_frames(&mut data);

    // Screenshot and demo runs ignore the desktop's display scale, so W x H is the image size in pixels
    // (on a 200 % Windows display a 1920x1080 request would otherwise make a 3840x2160 window).
    let mut resolution = WindowResolution::new(cli.width, cli.height);
    if cli.demo_mode() {
        resolution = resolution.with_scale_factor_override(1.0);
    }
    big_stack_task_pools(std::env::var("VETF_THREADS").ok().as_deref());
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            // Bevy's task pools, or VETF_THREADS threads (render/executor.rs).
            .set(render::executor::task_pools(std::env::var("VETF_THREADS").ok().as_deref()))
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "SHARD/LINE (prototype)".into(),
                    resolution,
                    present_mode: PresentMode::AutoNoVsync,
                    // Scripted runs start hidden and are moved off the primary monitor first
                    // (`place_window`), so tests do not flash over the user's main screen.
                    visible: !(cli.automated() || cli.monitor.is_some()),
                    // A test run must not take the keyboard from whatever the user is typing in.
                    focused: !cli.ignores_desktop_input(),
                    ..default()
                }),
                ..default()
            })
            // An absolute path, so the game finds its assets wherever the exe was built or copied to.
            .set(AssetPlugin { file_path: config::assets_root().to_string_lossy().into_owned(), ..default() })
            .set(bevy::log::LogPlugin {
                filter: "info,wgpu=error,naga=warn,lightyear=warn,bevy_replicon=warn".into(),
                ..default()
            }),
    );
    add_game(&mut app, cli, data);
    app.run()
}

/// Everything of the game on top of Bevy's own plugins: the net stack, the session, every game plugin and the menu
/// (the 2D menu, or the ship with `--hub`). `main` runs it in a window; the app tests (`app_tests.rs`) headless.
fn add_game(app: &mut App, cli: Cli, data: vetf_sim::GameData) {
    let tick = Duration::from_secs_f64(1.0 / data.net.tick_hz as f64);
    // The frame's schedules on the executor that measured faster (render/executor.rs).
    app.add_plugins(render::executor::ExecutorPlugin);
    // Both lightyear plugin groups, always: the same binary hosts or joins (same tick on both). They start at
    // `net.ron`'s default rate; each session sets its own before it connects (`net::apply_tick_rate`).
    app.add_plugins((
        lightyear::prelude::server::ServerPlugins { tick_duration: tick },
        lightyear::prelude::client::ClientPlugins { tick_duration: tick },
    ));
    app.add_plugins(vetf_net::ProtocolPlugin { input_redundancy: data.net.input_redundancy_ticks() });
    app.insert_resource(config::Data(std::sync::Arc::new(data)));
    // The name saved from the main menu, unless --name overrides it for this run.
    let profile = user_config::PlayerProfile::load();
    let local_name = first_run::starting_name(&cli, &profile);
    let mut session = net::Session::default();
    session.local_name = local_name;
    app.insert_resource(session);
    app.insert_resource(profile);
    if cli.ignores_desktop_input() {
        // The window opens without the keyboard focus; it must still run at full speed.
        app.insert_resource(bevy::winit::WinitSettings {
            focused_mode: bevy::winit::UpdateMode::Continuous,
            unfocused_mode: bevy::winit::UpdateMode::Continuous,
        });
    }
    // DIRECTION_LOG 27: the 3D ship hub is on hold. The old 2D menu is the menu unless `hub.ron` `enabled` or `--hub`.
    let hub_on = hub::enabled(&cli);
    app.insert_resource(cli);
    app.init_state::<AppState>();
    app.add_plugins((
        shared::SharedPlugin,
        net::NetPlugin,
        invite::InvitePlugin,
        server::ServerPlugin,
        client::ClientPlugin,
        render::RenderPlugin,
        hud::HudPlugin,
        radial::RadialPlugin,
        ui_kit::UiKitPlugin,
        map_materials::MapMaterialsPlugin,
        scoreboard::ScoreboardPlugin,
        lobby::LobbyPlugin,
        video::VideoPlugin,
        weapon_models::WeaponModelsPlugin,
    ));
    // Test bots the host runs (after the host's systems it orders itself around).
    app.add_plugins(bots::BotsPlugin);
    // The battle royale (DIRECTION_LOG 40): the drop, the circle, its HUD.
    app.add_plugins(royale::RoyalePlugin);
    // FRONTLINE (DIRECTION_LOG 50): the tug of war over posts, its HUD.
    app.add_plugins(frontline::FrontlinePlugin);
    // The campaign (DIRECTION_LOG 58, CAMPAIGN.md): the co-op missions, their drop, enemies, HUD and save.
    app.add_plugins(campaign::CampaignPlugin);
    // Extraction raids on the code-built maps (DIRECTION_LOG 58-61): spawns, extracts, switches, key items.
    app.add_plugins(raid::RaidPlugin);
    app.add_plugins(quests::QuestPlugin);
    // The HUD's newer pieces (ink and cel): the compass, the objective tracker, the countdown slab, the world pins.
    app.add_plugins(hud_pieces::HudPiecesPlugin);
    // Smoke grenades and molotovs: each client's view of them (the host's side runs in the server's chain).
    app.add_plugins(throwables::ThrowablesPlugin);
    // F to interact: doors and pick-ups (the host decides; every client draws them and the prompt).
    app.add_plugins(interact::InteractPlugin);
    // Breakable glass (DESIGN_DELTAS 106).
    app.add_plugins(glass::GlassPlugin);
    // 3D ground cover near the camera: grass blades, tufts, stones (DESIGN_DELTAS 108). Art only.
    app.add_plugins(ground_cover::GroundCoverPlugin);
    // Looting (DIRECTION_LOG 40): the world's loot, loot boxes, everyone's inventory and the inventory screen.
    app.add_plugins(world_loot::WorldLootPlugin);
    // What the raids brought home (SHIP_WORKSHOP.md).
    app.add_plugins(stash::StashPlugin);
    // The gun range's modes: stations, drills and target bots, the grenade yard, the holo boards (DIRECTION_LOG 35).
    app.add_plugins(range::RangePlugin);
    // The Caretakers' machines (DIRECTION_LOG 52): HOUND and SKITTER, run by the host, drawn by everyone.
    app.add_plugins(machines::MachinesPlugin);
    app.add_plugins(boss::BossPlugin);
    // Frames (the body a player picks): the host's ultimates, the Ultimate key, the HUD meter.
    app.add_plugins(frames::FramesPlugin);
    // Showhome's hedges and lawn grass (after the map materials it reads).
    app.add_plugins(foliage::FoliagePlugin);
    // The art exports are already in Bevy's design frame; the ground interprets their RGBA blend masks.
    app.add_plugins((showhome_kit::ShowhomeKitPlugin, showhome_ground::ShowhomeGroundPlugin));
    // Per-map performance profiles (map_perf.ron, DESIGN_DELTAS 84): Showhome v3 (optimized) merges its static meshes.
    app.add_plugins(map_perf::MapPerfPlugin);
    // The fjord range's lamps and animated aurora (fjord_range.ron, DIRECTION_LOG 35, 36).
    app.add_plugins(fjord::FjordPlugin);
    // Settings > Video > TEXTURE STYLE: the maps' vibrant texture set or the originals (look.ron, DIRECTION_LOG 31).
    app.add_plugins(texture_style::TextureStylePlugin);
    // Every map's sun, sky light, fog, sky and grade per Settings > Video > LIGHTING STYLE (lighting.ron,
    // DIRECTION_LOG 32).
    app.add_plugins(lighting::LightingPlugin);
    // Lamps written as data in a map's layer (`lights:` of its dressing, DESIGN_DELTAS; docs/dev/MAP_DATA.md).
    app.add_plugins(layer_lights::LayerLightsPlugin);
    app.add_plugins(build_editor::BuildEditorPlugin);
    // The extraction map's terrain, static kit and trees (only while it is the level); LOD fades, LOD that
    // follows a scope's zoom, per-map fog (every map).
    app.add_plugins((extraction::ExtractionPlugin, view_distance::ViewDistancePlugin));
    // The LOD crossfade dither in the prepass too (a depth-only prepass left pale blue ghosts of fading LODs).
    app.add_plugins(crossfade::CrossfadePlugin);
    // Hub screens over the menu or the match.
    app.add_plugins((
        screens::ScreensPlugin,
        demo_mode::DemoModePlugin,
        loadout::LoadoutScreenPlugin,
        settings::SettingsScreenPlugin,
        esc_menu::EscMenuPlugin,
        death::DeathScreenPlugin,
        sound::SoundPlugin,
        impacts::ImpactsPlugin,
    ));
    if hub_on {
        // The menu is Rain's ship: the console, the hub scene, the sky, walking, stations, the drop-pod launch (`hub`).
        app.add_plugins((hub::console::ConsolePlugin, hub::HubPlugin));
    } else {
        // The 2D main menu, HOST GAME and JOIN GAME (`menu`); nothing of the ship loads.
        app.add_plugins(menu::MenuPlugin);
    }
    // Films over the menu (the intro, DESIGN_DELTAS 124): `PlayFilm` starts one, `FilmEnded` answers.
    app.add_plugins(film::FilmPlugin);
    // The minimap (top left of the HUD) and the full map on the Map key.
    app.add_plugins(minimap::MinimapPlugin);
    // Friends, the player profile and match history (COMMS, F7).
    app.add_plugins(social::SocialPlugin);
    app.add_systems(Update, place_window);
    // Frame statistics for measuring changes; nothing of it is added unless VETF_PERF=1 (perf_probe.rs).
    app.add_plugins(perf_probe::PerfProbePlugin);
    // The overlay's '+ CPU/GPU' clocks: what limits the frame (frame_stats.rs); nothing runs while it is off.
    app.add_plugins(frame_stats::FrameStatsPlugin);
    // The systems that tag newly named nodes run only when a name was added (new_names.rs).
    app.add_plugins(new_names::NewNamesPlugin);
    app.add_systems(Startup, || info!("assets from {}", config::assets_root().display()));
    // First launch on this machine: ask for a callsign over the main menu.
    app.add_plugins(first_run::FirstRunPlugin);
    // Data files opted into live reload; the watcher and F5 only with the `dev-reload` feature (dev_reload.rs).
    app.add_plugins(dev_reload::DevReloadPlugin);
}

#[cfg(test)]
mod app_tests;

/// Scripted runs (and `--monitor N`) start hidden. Once the monitors are known, move the window to the
/// requested monitor, or by default to the first one that is not primary, then show it. With a single
/// monitor it simply appears where the OS puts it.
fn place_window(
    cli: Res<Cli>,
    mut done: Local<bool>,
    mut frames: Local<u32>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
    monitors: Query<(Entity, &bevy::window::Monitor, Has<bevy::window::PrimaryMonitor>)>,
) {
    if *done {
        return;
    }
    if !(cli.automated() || cli.monitor.is_some()) {
        *done = true;
        return;
    }
    let Ok(mut window) = windows.single_mut() else { return };
    *frames += 1;
    let mut list: Vec<_> = monitors.iter().map(|(e, m, primary)| (e, m.physical_position.x, primary)).collect();
    if list.is_empty() && *frames < 30 {
        return; // monitors are spawned by winit during the first frames
    }
    list.sort_by_key(|&(_, x, _)| x);
    let target = match cli.monitor {
        Some(n) => list.get(n).map(|&(e, _, _)| e),
        None => list.iter().find(|&&(_, _, primary)| !primary).map(|&(e, _, _)| e),
    };
    if let Some(monitor) = target {
        if let Ok((_, m, primary)) = monitors.get(monitor) {
            info!(
                "window on monitor at {:?} ({}x{}{})",
                m.physical_position,
                m.physical_width,
                m.physical_height,
                if primary { ", primary" } else { "" }
            );
        }
        window.position = bevy::window::WindowPosition::Centered(bevy::window::MonitorSelection::Entity(monitor));
    }
    window.visible = true;
    *done = true;
}
