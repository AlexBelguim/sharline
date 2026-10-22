//! The headless CPU profile of the whole game (DESIGN_DELTAS 95). `#[ignore]`d: run on purpose, in release, with the
//! machine otherwise quiet:
//!
//! ```text
//! cargo test --release -p val_etf --bin val_etf frame_stats::profile -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Add `--features bevy/trace` for the per-system ranking (Bevy then opens a tracing span per system run; this
//! file's layer sums them; the spans themselves add some cost, so the totals come from a build without it).
//!
//! For each map and tick rate it hosts the map (headless: no window, no render world), lets it load and settle,
//! then times `VETF_PROFILE_FRAMES` updates at a simulated `VETF_PROFILE_FPS` (the fixed ticks per frame follow, as
//! in the game: 0.4 at 120 Hz and 300 fps): the host alone, then the host with a client that joined over UDP on
//! localhost, at each snapshot rate. The overlay's clocks ([`super`]) split each update into its phases.
//!
//! Env: `VETF_PROFILE_MAPS` (default `showhome_v3,showhome_v3_opt,extraction,fjord_range`), `VETF_PROFILE_TICKS`
//! (`120,60`), `VETF_PROFILE_SNAPS` (`60,30`), `VETF_PROFILE_FRAMES` (600), `VETF_PROFILE_FPS` (300),
//! `VETF_PROFILE_TOP` (systems ranked, 45), `VETF_PROFILE_OUT` (append one JSON line per run), `VETF_PROFILE_ORDER=1`
//! (print PreUpdate's and PostUpdate's system order), `VETF_PROFILE_BOTS` (the host's test bots, 0: a fuller server),
//! `VETF_PROFILE_CLIENT_BOT` (1: the client runs and shoots as `--bot` does, so it predicts, rolls back and the host
//! checks its shots; 0: it stands still).

use super::*;
use crate::AppState;
use crate::app_tests::{free_port, headless, state};
use crate::config::Cli;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::subscriber::Interest;
use bevy::log::tracing::{Metadata, Subscriber, span};
use bevy::log::tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use bevy::log::tracing_subscriber::registry::LookupSpan;
use bevy::time::TimeUpdateStrategy;
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;

fn env_list(name: &str, default: &str) -> Vec<String> {
    std::env::var(name)
        .unwrap_or_else(|_| default.into())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn env_num<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

// ---------------------------------------------------------------------------------------------- span times

/// Which app's spans are being summed: 0 none, else the index of the app being updated.
pub(super) static TARGET: AtomicUsize = AtomicUsize::new(0);
/// Per app (index - 1): span label -> (total ms, runs).
static SPANS: Mutex<Vec<HashMap<String, (f64, u64)>>> = Mutex::new(Vec::new());

struct Label(String);
struct Entered(Instant);

#[derive(Default)]
struct NameField(Option<String>);

impl Visit for NameField {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "name" {
            self.0 = Some(value.to_string());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "name" && self.0.is_none() {
            self.0 = Some(format!("{value:?}"));
        }
    }
}

/// Sums the time of Bevy's `system` and `schedule` spans (only present with `bevy/trace`); every other callsite is
/// switched off, so it costs nothing.
struct SpanTimes;

/// `VETF_PROFILE_ALL_SPANS=1` takes every span (the render graph's passes, the encoders, the submit) too.
fn wanted(meta: &Metadata<'_>) -> bool {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let all = *ALL.get_or_init(|| std::env::var_os("VETF_PROFILE_ALL_SPANS").is_some_and(|v| v != "0"));
    meta.is_span() && (all || matches!(meta.name(), "system" | "schedule"))
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for SpanTimes {
    fn register_callsite(&self, meta: &'static Metadata<'static>) -> Interest {
        if wanted(meta) { Interest::always() } else { Interest::never() }
    }

    fn enabled(&self, meta: &Metadata<'_>, _ctx: Context<'_, S>) -> bool {
        wanted(meta)
    }

    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let mut name = NameField::default();
        attrs.record(&mut name);
        let label = format!("{}: {}", attrs.metadata().name(), name.0.unwrap_or_default());
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().replace(Label(label));
        }
    }

    fn on_enter(&self, id: &span::Id, ctx: Context<'_, S>) {
        if TARGET.load(Ordering::Relaxed) == 0 {
            return;
        }
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().replace(Entered(Instant::now()));
        }
    }

    fn on_exit(&self, id: &span::Id, ctx: Context<'_, S>) {
        let target = TARGET.load(Ordering::Relaxed);
        let Some(span) = ctx.span(id) else { return };
        let mut ext = span.extensions_mut();
        let Some(Entered(t0)) = ext.remove::<Entered>() else { return };
        if target == 0 {
            return;
        }
        let Some(Label(label)) = ext.get_mut::<Label>() else { return };
        let mut all = SPANS.lock().unwrap_or_else(|e| e.into_inner());
        if all.len() < target {
            all.resize_with(target, HashMap::new);
        }
        let e = all[target - 1].entry(label.clone()).or_default();
        *e = (e.0 + ms(t0.elapsed()), e.1 + 1);
    }
}

pub(super) fn install_span_times() {
    let subscriber = bevy::log::tracing_subscriber::registry().with(SpanTimes);
    let _ = bevy::log::tracing::subscriber::set_global_default(subscriber);
}

pub(super) fn take_spans(app: usize) -> HashMap<String, (f64, u64)> {
    let mut all = SPANS.lock().unwrap_or_else(|e| e.into_inner());
    if all.len() < app { HashMap::new() } else { std::mem::take(&mut all[app - 1]) }
}

// ---------------------------------------------------------------------------------------------- the runs

/// What one timed window measured for one app.
#[derive(Debug, Clone, Default)]
struct Window {
    label: String,
    frames: usize,
    update_ms: Vec<f64>,
    main: MainSums,
    entities: u32,
    spans: HashMap<String, (f64, u64)>,
}

fn pct(v: &[f64], p: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s.get(((s.len().max(1) - 1) as f64 * p).round() as usize).copied().unwrap_or(f64::NAN)
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
}

impl Window {
    fn report(&self, top: usize) -> String {
        let n = self.main.frames.max(1) as f64;
        let m = &self.main;
        let per_tick = |ms: f64, t: u32| if t > 0 { ms / t as f64 } else { 0.0 };
        let mut out = format!(
            "PROFILE {}: {} updates, update {:.3} ms mean (p50 {:.3}, p90 {:.3}); entities {}\n  main {:.3}: \
             pre {:.3} (rollback {:.3}, {:.2} ticks/frame, {:.3} ms/tick) | ticks {:.3} ({:.2}/frame, {:.3} ms/tick) \
             | update {:.3} | post+last {:.3} (snapshots {:.3})\n",
            self.label,
            self.frames,
            mean(&self.update_ms),
            pct(&self.update_ms, 0.5),
            pct(&self.update_ms, 0.9),
            self.entities,
            m.main_ms / n,
            (m.pre_ms - m.rollback_ms) / n,
            m.rollback_ms / n,
            m.rollback_ticks as f64 / n,
            per_tick(m.rollback_ms, m.rollback_ticks),
            m.tick_ms / n,
            m.ticks as f64 / n,
            per_tick(m.tick_ms, m.ticks),
            m.update_ms / n,
            m.post_ms / n,
            m.snapshot_ms / n,
        );
        if !self.spans.is_empty() {
            let frames = self.frames.max(1) as f64;
            let mut rows: Vec<_> = self.spans.iter().collect();
            rows.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
            for (label, (total, runs)) in rows.iter().filter(|(l, _)| l.starts_with("schedule")) {
                out.push_str(&format!(
                    "    {:>8.4} ms/frame {:>8.2} runs/frame  {label}\n",
                    total / frames,
                    *runs as f64 / frames
                ));
            }
            out.push_str("  systems:\n");
            for (label, (total, runs)) in rows.iter().filter(|(l, _)| l.starts_with("system")).take(top) {
                out.push_str(&format!(
                    "    {:>8.4} ms/frame {:>6.2} runs/frame {:>8.4} ms/run  {}\n",
                    total / frames,
                    *runs as f64 / frames,
                    total / (*runs).max(1) as f64,
                    label.trim_start_matches("system: ")
                ));
            }
        }
        out
    }

    fn json(&self) -> String {
        let n = self.main.frames.max(1) as f64;
        let m = &self.main;
        let mut spans: Vec<_> = self.spans.iter().collect();
        spans.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        let spans: Vec<String> = spans
            .iter()
            .take(200)
            .map(|(k, (t, r))| {
                format!(
                    "{}:[{:.5},{:.3}]",
                    serde_json::to_string(k).unwrap(),
                    t / self.frames.max(1) as f64,
                    *r as f64 / self.frames.max(1) as f64
                )
            })
            .collect();
        format!(
            "{{\"label\":{},\"frames\":{},\"update_mean\":{:.4},\"update_p50\":{:.4},\"update_p90\":{:.4},\"entities\":{},\
             \"main\":{:.4},\"pre\":{:.4},\"rollback\":{:.4},\"rollback_ticks\":{:.3},\"ticks_ms\":{:.4},\"ticks\":{:.3},\
             \"update\":{:.4},\"post\":{:.4},\"snapshot\":{:.4},\"spans\":{{{}}}}}",
            serde_json::to_string(&self.label).unwrap(),
            self.frames,
            mean(&self.update_ms),
            pct(&self.update_ms, 0.5),
            pct(&self.update_ms, 0.9),
            self.entities,
            m.main_ms / n,
            (m.pre_ms - m.rollback_ms) / n,
            m.rollback_ms / n,
            m.rollback_ticks as f64 / n,
            m.tick_ms / n,
            m.ticks as f64 / n,
            m.update_ms / n,
            m.post_ms / n,
            m.snapshot_ms / n,
            spans.join(",")
        )
    }
}

/// The clocks on (as the overlay's '+ CPU/GPU' turns them on).
fn clocks_on(app: &mut App) {
    app.world().resource::<StatsShared>().set(true);
}

/// What still changes while a map loads: its meshes, images and materials (not the entity count: a playing client
/// keeps spawning tracers and marks).
fn load_signature(world: &World) -> [usize; 3] {
    [
        world.resource::<Assets<Mesh>>().len(),
        world.resource::<Assets<Image>>().len(),
        world.resource::<Assets<StandardMaterial>>().len(),
    ]
}

/// A Showhome v3 map's kit has settled (as `map_perf`'s tests wait for it): every kit scene in, meshes, materials,
/// the ground blend, normal strengths, parallax heights and texture-style images; on a map that merges, the merge.
fn kit_settled(app: &mut App) -> bool {
    use bevy::ecs::system::RunSystemOnce;
    let world = app.world_mut();
    let Some(map) = world.get_resource::<crate::config::CurrentLevel>().map(|l| l.name.clone()) else { return false };
    let perf = world.resource::<crate::map_perf::MapPerfData>();
    if perf.for_map(&map).merges().is_some() && world.resource::<crate::map_perf::KitMerge>().report().is_none() {
        return false;
    }
    if !crate::showhome_v3::is_v3(&map) {
        return true;
    }
    let Ok(settle) = world.run_system_once(crate::map_perf::settle_system) else { return false };
    let depth = world.resource::<crate::showhome_kit::KitDepthState>();
    let restyle = world.resource::<crate::texture_style::Restyle>();
    settle.ready() && depth.pending_heights() == 0 && depth.unshown_targets() == 0 && restyle.pending() == 0
}

/// Update until the maps have loaded: nothing new for `quiet` updates (meshes, images, materials) and a
/// Showhome v3 kit settled, at least `min_s` real seconds. At most `max` updates.
pub(super) fn settle(apps: &mut [&mut App], quiet: usize, min_s: f64, max: usize) {
    let t0 = Instant::now();
    let mut last: Vec<[usize; 3]> = vec![[0; 3]; apps.len()];
    let mut still = 0;
    for i in 0..max {
        let mut same = true;
        for (k, app) in apps.iter_mut().enumerate() {
            app.update();
            assert!(app.should_exit().is_none(), "the app asked to exit");
            let sig = load_signature(app.world());
            same &= sig == last[k];
            last[k] = sig;
            // The kit check runs a one-off system: every 30 updates is enough.
            if same && i % 30 == 0 {
                same &= kit_settled(app);
            }
        }
        still = if same { still + 1 } else { 0 };
        if still >= quiet && t0.elapsed().as_secs_f64() >= min_s {
            return;
        }
    }
    println!("PROFILE note: still changing after {max} updates; timing anyway");
}

/// Time `frames` rounds of `apps` (each app's update on its own clock and span sums).
fn time(apps: &mut [&mut App], labels: &[String], frames: usize) -> Vec<Window> {
    // The window's sums start clean.
    for app in apps.iter_mut() {
        app.update();
        *app.world_mut().resource_mut::<MainSums>() = MainSums::default();
    }
    for i in 0..apps.len() {
        take_spans(i + 1);
    }
    let mut out: Vec<Window> = labels.iter().map(|l| Window { label: l.clone(), ..default() }).collect();
    for _ in 0..frames {
        for (i, app) in apps.iter_mut().enumerate() {
            TARGET.store(i + 1, Ordering::Relaxed);
            let t0 = Instant::now();
            app.update();
            out[i].update_ms.push(ms(t0.elapsed()));
            TARGET.store(0, Ordering::Relaxed);
        }
    }
    for (i, app) in apps.iter_mut().enumerate() {
        out[i].frames = frames;
        out[i].main = std::mem::take(&mut *app.world_mut().resource_mut::<MainSums>());
        out[i].entities = app.world().entities().count_spawned();
        out[i].spans = take_spans(i + 1);
    }
    out
}

fn emit(windows: &[Window]) {
    let top = env_num("VETF_PROFILE_TOP", 45usize);
    for w in windows {
        println!("{}", w.report(top));
        if let Ok(path) = std::env::var("VETF_PROFILE_OUT") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                let _ = writeln!(f, "{}", w.json());
            }
        }
    }
}

/// What one update changes, as change detection sees it (work for the systems that react to changes): transforms,
/// visibility, UI nodes and texts, mesh materials, and material assets modified. Counted over `updates` updates.
fn churn(app: &mut App, updates: usize) -> String {
    use bevy::ecs::system::SystemState;
    #[allow(clippy::type_complexity)]
    let mut state: SystemState<(
        Query<(), Changed<Transform>>,
        Query<(), Changed<Visibility>>,
        Query<(), Changed<Node>>,
        Query<(), Changed<Text>>,
        Query<(), Changed<MeshMaterial3d<StandardMaterial>>>,
        Query<(), Changed<ViewVisibility>>,
        MessageReader<AssetEvent<StandardMaterial>>,
        MessageReader<AssetEvent<Mesh>>,
        MessageReader<AssetEvent<Image>>,
    )> = SystemState::new(app.world_mut());
    {
        // Start counting from now.
        let (_, _, _, _, _, _, mut a, mut b, mut c) =
            state.get_mut(app.world_mut()).expect("the churn census's params");
        a.clear();
        b.clear();
        c.clear();
    }
    state.apply(app.world_mut());
    let mut sums = [0usize; 9];
    for _ in 0..updates {
        app.update();
        let (t, v, n, x, m, vv, mut ma, mut me, mut im) =
            state.get_mut(app.world_mut()).expect("the churn census's params");
        let modified = |e: &AssetEvent<_>| matches!(e, AssetEvent::Modified { .. });
        let counts = [
            t.iter().count(),
            v.iter().count(),
            n.iter().count(),
            x.iter().count(),
            m.iter().count(),
            vv.iter().count(),
            ma.read().filter(|e| modified(e)).count(),
            me.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count(),
            im.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count(),
        ];
        for (s, c) in sums.iter_mut().zip(counts) {
            *s += c;
        }
        state.apply(app.world_mut());
    }
    let world = app.world_mut();
    let nodes = world.query::<&Node>().iter(world).count();
    let texts = world.query::<&Text>().iter(world).count();
    let f = |i: usize| sums[i] as f64 / updates.max(1) as f64;
    format!(
        "churn per update: transforms {:.0}, visibility {:.0}, ui nodes {:.0} (of {nodes}), texts {:.0} (of {texts}), \
         mesh materials {:.0}, view visibility {:.0}; assets modified: standard materials {:.1}, meshes {:.1}, images {:.1}",
        f(0),
        f(1),
        f(2),
        f(3),
        f(4),
        f(5),
        f(6),
        f(7),
        f(8)
    )
}

fn set_fps(app: &mut App, fps: f64) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / fps)));
}

fn set_snapshot_rate(host: &mut App, hz: u16) {
    let world = host.world_mut();
    let mut q = world.query::<&mut vetf_net::MatchState>();
    for mut m in q.iter_mut(world) {
        m.snapshot_hz = hz;
    }
}

/// PreUpdate's and PostUpdate's systems in the order the single-threaded executor runs them.
fn print_order(app: &App) {
    let schedules = app.world().resource::<Schedules>();
    for label in [PreUpdate.intern(), PostUpdate.intern()] {
        let Some(s) = schedules.get(label) else { continue };
        let Ok(systems) = s.systems() else { continue };
        println!("ORDER {label:?}:");
        for (i, (_, sys)) in systems.enumerate() {
            println!("  {i:>4} {}", sys.name());
        }
    }
}

/// One map at one tick rate: the host alone, then with a client at each snapshot rate.
fn profile_map(map: &str, tick_hz: u32, snaps: &[u16], frames: usize, fps: f64) {
    let port = free_port();
    let bots = env_num("VETF_PROFILE_BOTS", 0u32);
    let mut host = headless(Cli { host: Some(map.into()), live: true, port: Some(port), bots, ..Cli::default() });
    {
        let mut hs = host.world_mut().resource_mut::<crate::net::HostSettings>();
        hs.tick_hz = tick_hz;
        hs.snapshot_hz = snaps.first().copied().unwrap_or(60) as u32;
    }
    let t0 = Instant::now();
    let mut in_game = false;
    for _ in 0..3000 {
        host.update();
        if state(&host) == AppState::InGame {
            in_game = true;
            break;
        }
    }
    assert!(in_game, "hosting {map} never got in game");
    settle(&mut [&mut host], 300, 10.0, 40_000);
    println!("PROFILE {map} at {tick_hz} Hz: loaded and settled in {:.1} s", t0.elapsed().as_secs_f64());
    {
        let world = host.world_mut();
        let meshes = world.query::<&Mesh3d>().iter(world).count();
        let merge = world.resource::<crate::map_perf::KitMerge>().report().cloned();
        println!("PROFILE {map}: {meshes} mesh entities; kit merge {merge:?}");
    }
    if std::env::var_os("VETF_PROFILE_ORDER").is_some() {
        print_order(&host);
    }
    clocks_on(&mut host);
    set_fps(&mut host, fps);
    settle(&mut [&mut host], 30, 0.0, 300);
    let tag = |role: &str, snap: Option<u16>| {
        let snap = snap.map_or("solo".into(), |s| format!("snap {s}"));
        let bots = if bots > 0 { format!(" +{bots} bots") } else { String::new() };
        format!("{map} tick {tick_hz} {snap} {role}{bots} @{fps:.0}fps")
    };
    let w = time(&mut [&mut host], &[tag("host", None)], frames);
    emit(&w);
    println!("PROFILE {map} host {}", churn(&mut host, 60));

    // A client joins over UDP on localhost; both apps step the same simulated time per update while it loads (its
    // clock syncs to the host's), then both go to the measured frame rate.
    set_fps(&mut host, 60.0);
    let bot = env_num("VETF_PROFILE_CLIENT_BOT", 1u32) > 0;
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), bot, ..Cli::default() });
    let mut joined = false;
    for _ in 0..6000 {
        host.update();
        client.update();
        if state(&client) == AppState::InGame {
            joined = true;
            break;
        }
    }
    assert!(joined, "the client never joined {map}");
    settle(&mut [&mut host, &mut client], 300, 10.0, 40_000);
    clocks_on(&mut client);
    set_fps(&mut host, fps);
    set_fps(&mut client, fps);
    settle(&mut [&mut host, &mut client], 120, 2.0, 1200);
    for &snap in snaps {
        set_snapshot_rate(&mut host, snap);
        settle(&mut [&mut host, &mut client], 30, 0.0, 600);
        let labels = [tag("host+1", Some(snap)), tag("client", Some(snap))];
        let w = time(&mut [&mut host, &mut client], &labels, frames);
        emit(&w);
    }
}

/// The profile itself (see the module docs).
#[test]
#[ignore = "a CPU profile: run on purpose, in release, on a quiet machine"]
fn profile_maps() {
    install_span_times();
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_profile_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
    let maps = env_list("VETF_PROFILE_MAPS", "showhome_v3,showhome_v3_opt,extraction,fjord_range");
    let ticks: Vec<u32> = env_list("VETF_PROFILE_TICKS", "120,60").iter().filter_map(|t| t.parse().ok()).collect();
    let snaps: Vec<u16> = env_list("VETF_PROFILE_SNAPS", "60,30").iter().filter_map(|t| t.parse().ok()).collect();
    let frames = env_num("VETF_PROFILE_FRAMES", 600usize);
    let fps = env_num("VETF_PROFILE_FPS", 300.0f64);
    for map in &maps {
        for &tick in &ticks {
            profile_map(map, tick, &snaps, frames, fps);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
