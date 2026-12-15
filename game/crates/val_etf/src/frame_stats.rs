//! Where the frame's time goes: Settings > Video > PERFORMANCE OVERLAY '+ CPU/GPU' (DESIGN_DELTAS 95).
//!
//! The frame has three workers that run side by side (Bevy's pipelined rendering): the **main thread** (the game,
//! the host's server, the network, Bevy's transform and visibility passes, then the extract into the render world),
//! the **render thread** (prepare and queue every mesh for every view and shadow cascade, encode the render graph,
//! submit, present) and the **GPU**. The slowest of the three sets the frame rate. This module clocks them:
//!
//! - the main thread per phase of Bevy's `Main` schedule (First and PreUpdate with the network's receive and a
//!   client's rollback, the fixed ticks: the host's server simulation and hit detection or a client's prediction,
//!   Update: the game, PostUpdate and Last: the network's send and the engine's passes), the host's snapshots
//!   (replicon collecting and serializing what changed, on the frames a snapshot goes out), and the extract, and how
//!   long the main thread waited for the render thread before it could extract;
//! - the render thread: prepare and queue, the render graph and present, and the wait for a swapchain image (long
//!   when the GPU is behind);
//! - the GPU: timestamp queries around the whole render graph ([`gpu`]), where the adapter has them.
//!
//! Then a plain verdict ([`verdict`]): CPU-BOUND (MAIN or RENDER THREAD), GPU-BOUND, or CAPPED (a frame limit or
//! V-sync holds the frame back).
//!
//! **Zero cost when off.** The clocks are marker schedules spliced into Bevy's schedule order only while the overlay
//! shows CPU/GPU, and a handful of marker systems behind one atomic switch. Off, the schedule order is Bevy's own
//! and nothing is timed. The profile tests ([`profile`], `#[ignore]`) turn the switch on in the headless game.

pub mod gpu;
#[cfg(test)]
mod profile;
#[cfg(test)]
mod tests;

use bevy::app::{FixedMainScheduleOrder, MainScheduleOrder, RunFixedMainLoop};
use bevy::ecs::intern::Interned;
use bevy::ecs::schedule::{InternedSystemSet, NodeId, ScheduleLabel, SingleThreadedExecutor, SystemWithAccess};
use bevy::ecs::system::{Adapt, AdapterSystem, RunSystemError, SystemIn};
use bevy::prelude::*;
use bevy::render::pipelined_rendering::RenderExtractApp;
use bevy::render::view::window::prepare_windows;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy_replicon::server::ServerSystems;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct FrameStatsPlugin;

/// The overlay's switch and what the render thread and the extract measured, shared by both worlds.
#[derive(Resource, Clone, Default)]
pub struct StatsShared(Arc<SharedInner>);

#[derive(Default)]
pub struct SharedInner {
    on: AtomicBool,
    render: Mutex<RenderSums>,
}

impl StatsShared {
    /// The clocks run (the overlay shows CPU/GPU).
    pub fn on(&self) -> bool {
        self.0.on.load(Ordering::Relaxed)
    }

    pub fn set(&self, on: bool) {
        self.0.on.store(on, Ordering::Relaxed);
    }

    fn render(&self) -> std::sync::MutexGuard<'_, RenderSums> {
        self.0.render.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The render world's and the extract's sums since the overlay last read them (ms).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderSums {
    /// Render-thread frames summed below.
    pub frames: u32,
    /// The render thread's whole frame: from the extract handing it the world to its last system.
    pub render_ms: f64,
    /// Extract commands .. bind groups (prepare and queue every mesh for every view and cascade).
    pub prepare_ms: f64,
    /// The render graph's encoding, the submit and present.
    pub draw_ms: f64,
    /// Waiting for the window's next swapchain image (`prepare_windows`): long when the GPU is the bottleneck.
    pub surface_wait_ms: f64,
    /// Main-thread frames with an extract.
    pub extract_frames: u32,
    /// The extract itself (main thread, the main world copied into the render world).
    pub extract_ms: f64,
    /// The main thread's whole hand-off: waiting for the render thread, then the extract.
    pub handoff_ms: f64,
    /// GPU frames read back, and their time.
    pub gpu_frames: u32,
    pub gpu_ms: f64,
    /// The adapter has no timestamp queries inside encoders: no GPU time.
    pub gpu_unsupported: bool,
}

// ---------------------------------------------------------------------------------------------- main world

/// A marker schedule spliced into `Main`'s order while the clocks run: it notes the time it ran.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MainMark(usize);

/// The marks, in order: before First, PreUpdate, RunFixedMainLoop, Update, PostUpdate and Last, and after Last.
const MAIN_MARKS: usize = 7;

/// Marker schedules around each fixed tick (`FixedMain`, also when a client's rollback replays ticks).
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum FixedMark {
    Begin,
    End,
}

/// Where each main mark goes in `MainScheduleOrder`: before (`true`) or after a schedule.
fn main_mark_places() -> [(Interned<dyn ScheduleLabel>, bool); MAIN_MARKS] {
    [
        (First.intern(), true),
        (PreUpdate.intern(), true),
        (RunFixedMainLoop.intern(), true),
        (Update.intern(), true),
        (PostUpdate.intern(), true),
        (Last.intern(), true),
        (Last.intern(), false),
    ]
}

/// Splice the marks into (`on`) or out of the schedule orders. Idempotent. A schedule a mark goes next to that is
/// missing (another app layout) leaves that mark out.
pub fn splice_marks(main: &mut MainScheduleOrder, fixed: &mut FixedMainScheduleOrder, on: bool) {
    let mine: Vec<Interned<dyn ScheduleLabel>> = (0..MAIN_MARKS).map(|i| MainMark(i).intern()).collect();
    main.labels.retain(|l| !mine.contains(l));
    let fixed_mine = [FixedMark::Begin.intern(), FixedMark::End.intern()];
    fixed.labels.retain(|l| !fixed_mine.contains(l));
    if !on {
        return;
    }
    // Back to front, so each insert leaves the earlier positions where they were.
    for (i, (next_to, before)) in main_mark_places().into_iter().enumerate().rev() {
        if let Some(at) = main.labels.iter().position(|l| *l == next_to) {
            main.labels.insert(if before { at } else { at + 1 }, MainMark(i).intern());
        }
    }
    if let Some(at) = fixed.labels.iter().position(|l| *l == FixedLast.intern()) {
        fixed.labels.insert(at + 1, FixedMark::End.intern());
    }
    if let Some(at) = fixed.labels.iter().position(|l| *l == FixedFirst.intern()) {
        fixed.labels.insert(at, FixedMark::Begin.intern());
    }
}

/// This frame's marks and the tick clock.
#[derive(Resource, Default)]
struct MainClock {
    marks: [Option<Instant>; MAIN_MARKS],
    tick_begin: Option<Instant>,
    /// This frame's fixed ticks outside a rollback, and those a rollback replayed (ms, count).
    ticks: (f64, u32),
    rollback: (f64, u32),
    /// The marks are spliced in.
    spliced: bool,
}

/// The main world's sums since the overlay last read them (ms; the tick counts are ticks).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct MainSums {
    pub frames: u32,
    /// Real time between frames.
    pub frame_ms: f64,
    /// The main schedules, First .. Last.
    pub main_ms: f64,
    /// First, PreUpdate and the state transitions: input, the network's receive, a client's rollback.
    pub pre_ms: f64,
    /// The fixed ticks outside a rollback: the host's server simulation and hit detection, a client's prediction.
    pub tick_ms: f64,
    pub ticks: u32,
    /// A client's rollback: the ticks it replayed.
    pub rollback_ms: f64,
    pub rollback_ticks: u32,
    /// Update and the scene spawner: the game.
    pub update_ms: f64,
    /// PostUpdate and Last: the network's send, transforms, visibility, UI layout (the snapshots included).
    pub post_ms: f64,
    /// The host's snapshots: replicon collecting and serializing what changed for every client (in PostUpdate).
    pub snapshot_ms: f64,
    /// The frames counted while hosting.
    pub host_frames: u32,
}

fn mark_system(i: usize) -> impl FnMut(ResMut<MainClock>) {
    move |mut clock: ResMut<MainClock>| clock.marks[i] = Some(Instant::now())
}

/// The snapshot clock: how long the systems of replicon's send set ran this frame, in nanoseconds. Each is wrapped in
/// its own clock ([`clock_systems`]). Timing from the set's start to the next set's start would not do: Bevy chains the
/// sets but runs any other system in between, and nearly all of PostUpdate (transforms, visibility, UI layout) was.
#[derive(Resource, Clone, Default)]
struct SnapshotClock(Arc<AtomicU64>);

/// Adds how long the system it wraps runs to the clock, while the switch is on. A system whose conditions say no (a
/// client's snapshots) does not run and adds nothing.
struct Clocked {
    shared: StatsShared,
    clock: SnapshotClock,
}

impl<S: System> Adapt<S> for Clocked {
    type In = S::In;
    type Out = S::Out;

    fn adapt(
        &mut self,
        input: <S::In as SystemInput>::Inner<'_>,
        run_system: impl FnOnce(SystemIn<'_, S>) -> Result<S::Out, RunSystemError>,
    ) -> Result<S::Out, RunSystemError> {
        if !self.shared.on() {
            return run_system(input);
        }
        let t0 = Instant::now();
        let out = run_system(input);
        self.clock.0.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        out
    }
}

/// Wrap every system in `set` (and in the sets inside it) in the clock, before the schedule first runs. Their order,
/// conditions and access stay as they were. How many there were.
fn clock_systems(
    schedule: &mut Schedule,
    set: InternedSystemSet,
    shared: &StatsShared,
    clock: &SnapshotClock,
) -> usize {
    let graph = schedule.graph_mut();
    let Some(root) = graph.system_sets.get_key(set) else { return 0 };
    let (mut open, mut seen, mut keys) = (vec![NodeId::Set(root)], HashSet::new(), Vec::new());
    while let Some(node) = open.pop() {
        if !seen.insert(node) {
            continue;
        }
        match node {
            NodeId::System(key) => keys.push(key),
            NodeId::Set(_) => open.extend(graph.hierarchy().graph().neighbors(node)),
        }
    }
    for key in &keys {
        let Some(slot) = graph.systems.get_mut(*key) else { continue };
        let blank = SystemWithAccess::new(Box::new(IntoSystem::into_system(|| {})));
        let system = std::mem::replace(slot, blank);
        let name = system.name();
        let clocked = Clocked { shared: shared.clone(), clock: clock.clone() };
        *slot = SystemWithAccess::new(Box::new(AdapterSystem::new(clocked, system, name)));
    }
    keys.len()
}

fn tick_begin(mut clock: ResMut<MainClock>) {
    clock.tick_begin = Some(Instant::now());
}

fn tick_end(mut clock: ResMut<MainClock>, rollback: Option<Res<lightyear::prelude::Rollback>>) {
    let Some(t0) = clock.tick_begin.take() else { return };
    let ms = ms(t0.elapsed());
    let slot = if rollback.is_some() { &mut clock.rollback } else { &mut clock.ticks };
    *slot = (slot.0 + ms, slot.1 + 1);
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn between(a: Option<Instant>, b: Option<Instant>) -> f64 {
    match (a, b) {
        (Some(a), Some(b)) => ms(b.saturating_duration_since(a)),
        _ => 0.0,
    }
}

/// End of the frame (after `Main::run_main`): splice the marks in or out as the switch says, and add the frame.
fn finish_frame(world: &mut World) {
    let on = world.resource::<StatsShared>().on();
    let spliced = world.resource::<MainClock>().spliced;
    if on != spliced {
        world.resource_scope(|world, mut main: Mut<MainScheduleOrder>| {
            let mut fixed = world.resource_mut::<FixedMainScheduleOrder>();
            splice_marks(&mut main, &mut fixed, on);
        });
        let mut clock = world.resource_mut::<MainClock>();
        *clock = MainClock { spliced: on, ..default() };
        // A fresh start: what was summed before the switch is stale.
        *world.resource_mut::<MainSums>() = MainSums::default();
        return;
    }
    if !on {
        return;
    }
    let delta = world.resource::<Time<Real>>().delta();
    let host = world.get_resource::<crate::net::Session>().is_some_and(|s| s.role == crate::net::Role::Host);
    let clock = std::mem::replace(&mut *world.resource_mut::<MainClock>(), MainClock { spliced: true, ..default() });
    let snapshot_ns = world.resource::<SnapshotClock>().0.swap(0, Ordering::Relaxed);
    let m = clock.marks;
    if m.iter().any(Option::is_none) {
        return; // the first frame after the splice
    }
    let mut sums = world.resource_mut::<MainSums>();
    sums.frames += 1;
    sums.frame_ms += ms(delta);
    sums.main_ms += between(m[0], m[6]);
    sums.pre_ms += between(m[0], m[2]);
    sums.tick_ms += clock.ticks.0;
    sums.ticks += clock.ticks.1;
    sums.rollback_ms += clock.rollback.0;
    sums.rollback_ticks += clock.rollback.1;
    sums.update_ms += between(m[3], m[4]);
    sums.post_ms += between(m[4], m[6]);
    sums.snapshot_ms += snapshot_ns as f64 / 1e6;
    // RunFixedMainLoop's own overhead (the fixed ticks are counted on their own) goes with the ticks.
    sums.tick_ms += (between(m[2], m[3]) - clock.ticks.0).max(0.0);
    sums.host_frames += host as u32;
}

// ---------------------------------------------------------------------------------------------- render world

#[derive(Resource, Default)]
struct RenderClock {
    /// When the extract handed the render world over (the render thread starts on it right after).
    begin: Option<Instant>,
    prepared: Option<Instant>,
    drawn: Option<Instant>,
    wait_begin: Option<Instant>,
    wait_ms: f64,
}

fn render_on(shared: Res<StatsShared>) -> bool {
    shared.on()
}

fn render_prepared(mut c: ResMut<RenderClock>) {
    c.prepared = Some(Instant::now());
}

fn render_drawn(mut c: ResMut<RenderClock>) {
    c.drawn = Some(Instant::now());
}

fn surface_wait_begin(mut c: ResMut<RenderClock>) {
    c.wait_begin = Some(Instant::now());
}

fn surface_wait_end(mut c: ResMut<RenderClock>) {
    if let Some(t0) = c.wait_begin.take() {
        c.wait_ms += ms(t0.elapsed());
    }
}

fn render_end(mut c: ResMut<RenderClock>, shared: Res<StatsShared>) {
    let c = std::mem::take(&mut *c);
    let (Some(begin), Some(prepared), Some(drawn)) = (c.begin, c.prepared, c.drawn) else { return };
    let now = Instant::now();
    let mut sums = shared.render();
    sums.frames += 1;
    sums.render_ms += ms(now.saturating_duration_since(begin));
    sums.prepare_ms += (ms(prepared.saturating_duration_since(begin)) - c.wait_ms).max(0.0);
    sums.draw_ms += ms(drawn.saturating_duration_since(prepared));
    sums.surface_wait_ms += c.wait_ms;
}

impl Plugin for FrameStatsPlugin {
    fn build(&self, app: &mut App) {
        let shared = StatsShared::default();
        app.insert_resource(shared.clone())
            .init_resource::<MainClock>()
            .init_resource::<MainSums>()
            .init_resource::<SnapshotClock>();
        for i in 0..MAIN_MARKS {
            add_marker_schedule(app, MainMark(i), mark_system(i));
        }
        add_marker_schedule(app, FixedMark::Begin, tick_begin);
        add_marker_schedule(app, FixedMark::End, tick_end);
        app.add_systems(Main, finish_frame.after(Main::run_main));
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.insert_resource(shared).init_resource::<RenderClock>().add_systems(
                Render,
                (
                    surface_wait_begin.in_set(RenderSystems::PrepareViews).before(prepare_windows),
                    surface_wait_end.in_set(RenderSystems::PrepareViews).after(prepare_windows),
                    render_prepared.after(RenderSystems::Prepare).before(RenderSystems::Render),
                    render_drawn.after(RenderSystems::Render).before(RenderSystems::Cleanup),
                    render_end.after(RenderSystems::PostCleanup),
                )
                    .run_if(render_on),
            );
        }
        app.add_plugins(gpu::GpuTimerPlugin);
    }

    /// The render world's extract: how long it takes on the main thread (`RenderApp` is still here: the pipelined
    /// renderer moves it to its thread in its `cleanup`).
    fn finish(&self, app: &mut App) {
        let shared = app.world().resource::<StatsShared>().clone();
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        let Some(mut extract) = render_app.take_extract() else { return };
        render_app.set_extract(move |main_world, render_world| {
            let t0 = Instant::now();
            extract(main_world, render_world);
            if shared.on() {
                let t1 = Instant::now();
                if let Some(mut c) = render_world.get_resource_mut::<RenderClock>() {
                    c.begin = Some(t1);
                }
                let mut sums = shared.render();
                sums.extract_frames += 1;
                sums.extract_ms += ms(t1 - t0);
            }
        });
    }

    /// The pipelined renderer's hand-off (`RenderExtractApp`, made in its `cleanup`, which ran before this one): the
    /// main thread waits for the render thread to finish the last frame, then extracts. Their difference is the
    /// wait. The snapshot clock goes on here too: every plugin has added its systems, and nothing has run yet.
    fn cleanup(&self, app: &mut App) {
        let shared = app.world().resource::<StatsShared>().clone();
        let clock = app.world().resource::<SnapshotClock>().clone();
        app.edit_schedule(PostUpdate, |s| {
            clock_systems(s, ServerSystems::Send.intern(), &shared, &clock);
        });
        let Some(sub_app) = app.get_sub_app_mut(RenderExtractApp) else { return };
        let Some(mut handoff) = sub_app.take_extract() else { return };
        sub_app.set_extract(move |main_world, world| {
            let t0 = Instant::now();
            handoff(main_world, world);
            if shared.on() {
                shared.render().handoff_ms += ms(t0.elapsed());
            }
        });
    }
}

/// A schedule of one marker system, on the single-threaded executor (the cheapest to run).
fn add_marker_schedule<M>(app: &mut App, label: impl ScheduleLabel + Clone, system: impl IntoSystem<(), (), M>) {
    let mut schedule = Schedule::new(label.clone());
    schedule.set_executor(SingleThreadedExecutor::new());
    app.add_schedule(schedule);
    app.add_systems(label, system);
}

// ---------------------------------------------------------------------------------------------- the breakdown

/// What limits the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// The GPU takes longer than either CPU thread.
    Gpu,
    /// The main thread: the game, the host's server, the network, the engine's main-world passes.
    MainThread,
    /// The render thread: preparing, queueing and encoding every mesh for every view and shadow cascade.
    RenderThread,
    /// Nothing is busy for most of the frame: a frame limit or V-sync holds it back.
    Capped,
}

impl Limit {
    pub fn label(self) -> &'static str {
        match self {
            Limit::Gpu => "GPU-BOUND",
            Limit::MainThread => "CPU-BOUND (MAIN THREAD)",
            Limit::RenderThread => "CPU-BOUND (RENDER THREAD)",
            Limit::Capped => "CAPPED (FRAME LIMIT / V-SYNC)",
        }
    }
}

/// Averages per frame over the overlay's last refresh (ms).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Breakdown {
    pub frame_ms: f64,
    /// The main thread's schedules, and the extract it runs after them.
    pub main_ms: f64,
    pub extract_ms: Option<f64>,
    /// How long the main thread waited for the render thread before it could extract.
    pub wait_ms: Option<f64>,
    /// First and PreUpdate (input, the network's receive, a client's rollback), less the rollback.
    pub pre_ms: f64,
    /// The fixed ticks: the host's server simulation and hit detection (`host`), else a client's prediction.
    pub tick_ms: f64,
    pub ticks_per_frame: f64,
    pub rollback_ms: f64,
    pub rollback_ticks_per_frame: f64,
    /// Update: the game.
    pub update_ms: f64,
    /// PostUpdate and Last: the network's send, transforms, visibility, UI layout (less the snapshots).
    pub post_ms: f64,
    /// The host's snapshots: collecting and serializing what changed for every client.
    pub snapshot_ms: f64,
    /// The render thread's frame, its prepare and queue, its draw (graph, submit, present), the swapchain wait.
    pub render_ms: Option<f64>,
    pub prepare_ms: Option<f64>,
    pub draw_ms: Option<f64>,
    pub surface_wait_ms: Option<f64>,
    pub gpu_ms: Option<f64>,
    /// The adapter has no timestamp queries inside encoders.
    pub gpu_unsupported: bool,
    pub host: bool,
}

impl Breakdown {
    /// Averages from the sums (`None` without a main-world frame).
    pub fn from_sums(main: &MainSums, render: &RenderSums) -> Option<Self> {
        if main.frames == 0 {
            return None;
        }
        let n = main.frames as f64;
        let per = |ms: f64, frames: u32| (frames > 0).then(|| ms / frames as f64);
        let extract = per(render.extract_ms, render.extract_frames);
        let handoff = per(render.handoff_ms, render.extract_frames);
        Some(Breakdown {
            frame_ms: main.frame_ms / n,
            main_ms: main.main_ms / n,
            extract_ms: extract,
            wait_ms: handoff.zip(extract).map(|(h, e)| (h - e).max(0.0)),
            pre_ms: ((main.pre_ms - main.rollback_ms) / n).max(0.0),
            tick_ms: main.tick_ms / n,
            ticks_per_frame: main.ticks as f64 / n,
            rollback_ms: main.rollback_ms / n,
            rollback_ticks_per_frame: main.rollback_ticks as f64 / n,
            update_ms: main.update_ms / n,
            post_ms: ((main.post_ms - main.snapshot_ms) / n).max(0.0),
            snapshot_ms: main.snapshot_ms / n,
            render_ms: per(render.render_ms, render.frames),
            prepare_ms: per(render.prepare_ms, render.frames),
            draw_ms: per(render.draw_ms, render.frames),
            surface_wait_ms: per(render.surface_wait_ms, render.frames),
            gpu_ms: per(render.gpu_ms, render.gpu_frames),
            gpu_unsupported: render.gpu_unsupported,
            host: main.host_frames * 2 > main.frames,
        })
    }

    /// The main thread's own work (its schedules and the extract, not its wait).
    pub fn main_busy_ms(&self) -> f64 {
        self.main_ms + self.extract_ms.unwrap_or(0.0)
    }

    /// The render thread's own work (not its wait for a swapchain image).
    pub fn render_busy_ms(&self) -> Option<f64> {
        self.render_ms.map(|r| (r - self.surface_wait_ms.unwrap_or(0.0)).max(0.0))
    }

    pub fn limit(&self) -> Limit {
        verdict(self.frame_ms, self.main_busy_ms(), self.render_busy_ms(), self.gpu_ms, self.surface_wait_ms)
    }
}

/// The share of the frame a worker must fill to be the one that limits it (the rest is hand-offs and noise).
const BUSY_SHARE: f64 = 0.75;
/// Without GPU timestamps: the render thread waiting this share of the frame for a swapchain image means the GPU is
/// behind.
const SURFACE_WAIT_SHARE: f64 = 0.2;

/// What limits a frame of `frame_ms`, from each worker's busy time (ms per frame). The three run side by side, so the
/// busiest sets the frame; when none fills most of it, something holds the frame back on purpose.
pub fn verdict(
    frame_ms: f64,
    main_busy: f64,
    render_busy: Option<f64>,
    gpu: Option<f64>,
    surface_wait: Option<f64>,
) -> Limit {
    let render = render_busy.unwrap_or(0.0);
    let cpu = main_busy.max(render);
    match gpu {
        Some(g) if g >= cpu && g >= BUSY_SHARE * frame_ms => return Limit::Gpu,
        None if surface_wait.is_some_and(|w| w >= SURFACE_WAIT_SHARE * frame_ms) => return Limit::Gpu,
        _ => {}
    }
    if cpu.max(gpu.unwrap_or(0.0)) < BUSY_SHARE * frame_ms {
        return Limit::Capped;
    }
    if main_busy >= render { Limit::MainThread } else { Limit::RenderThread }
}

/// The overlay's CPU/GPU lines under its first line (`video::overlay_line`): the main thread, the render thread,
/// the GPU and the verdict. `None` (no measurement yet) shows dashes.
pub fn overlay_lines(b: Option<&Breakdown>) -> String {
    let Some(b) = b else {
        return "CPU MAIN — MS\nCPU RENDER — MS\nGPU — MS  ·  MEASURING".into();
    };
    let f = |v: f64| format!("{v:.2}");
    let opt = |v: Option<f64>| v.map_or("—".into(), f);
    let mut main = vec![format!("CPU MAIN {} MS", f(b.main_busy_ms()))];
    if b.host {
        main.push(format!(
            "SERVER {} (SIM {} + SNAPSHOTS {})",
            f(b.tick_ms + b.snapshot_ms),
            f(b.tick_ms),
            f(b.snapshot_ms)
        ));
    } else {
        main.push(format!("PREDICT {}", f(b.tick_ms)));
    }
    if !b.host || b.rollback_ms > 0.0 {
        main.push(format!("ROLLBACK {}", f(b.rollback_ms)));
    }
    main.push(format!("GAME {}", f(b.update_ms)));
    main.push(format!("NET+INPUT {}", f(b.pre_ms)));
    main.push(format!("ENGINE {}", f(b.post_ms)));
    let mut render = vec![format!("CPU RENDER {} MS", opt(b.render_busy_ms()))];
    if b.render_ms.is_some() {
        render.push(format!("EXTRACT {}", opt(b.extract_ms)));
        render.push(format!("PREPARE {}", opt(b.prepare_ms)));
        render.push(format!("DRAW {}", opt(b.draw_ms)));
    }
    let gpu = match b.gpu_ms {
        Some(g) => format!("GPU {} MS", f(g)),
        None if b.gpu_unsupported => "GPU — (NO TIMESTAMPS)".into(),
        None => "GPU — MS".into(),
    };
    format!("{}\n{}\n{gpu}  ·  {}", main.join("  ·  "), render.join("  ·  "), b.limit().label())
}

/// Take the averages since the last call, and start new sums.
pub fn take_breakdown(main: &mut MainSums, shared: &StatsShared) -> Option<Breakdown> {
    let render = std::mem::take(&mut *shared.render());
    let gpu_unsupported = render.gpu_unsupported;
    let out = Breakdown::from_sums(main, &render);
    *main = MainSums::default();
    shared.render().gpu_unsupported = gpu_unsupported;
    out
}
