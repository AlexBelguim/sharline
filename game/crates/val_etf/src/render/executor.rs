//! Which schedules run on Bevy's single-threaded executor.
//!
//! The frame is CPU-bound below 4K: the render world (prepare, then the render graph) is the long pole, the main
//! world runs beside it. Their schedules are many tiny systems, mostly chained, and on a many-core CPU the
//! multi-threaded executor's hand-offs between worker threads cost more than the systems themselves. Measured on
//! Showhome at 1080p (perf probe, `VETF_PERF=1`): the render world's `Core3d`, `RenderGraph` and `Render`
//! schedules plus the main world's `First` .. `Last` on the single-threaded executor took the frame from about
//! 4.6 ms to 3.8 ms; the extract schedule stayed faster multi-threaded. Systems that fan out internally
//! (`par_iter`, Bevy's visibility and transform passes) still use the task pools.
//!
//! Since DESIGN_DELTAS 95 the fixed tick's schedules (`FixedFirst` .. `FixedLast`: the host's server simulation and
//! hit detection, a client's prediction, and every tick a client's rollback replays) and the two small schedules every
//! frame runs between the main ones (`StateTransition`, `SpawnScene`) are single-threaded too: a tick is a few dozen
//! small systems, mostly chained, a rollback replays up to 40 ticks in one frame, and the other two seldom have
//! anything to do, yet each run paid the multi-threaded executor's hand-offs.
//!
//! The executors only change how systems are dispatched, not their order: the same ordering constraints and
//! the same sync points apply. `VETF_EXECUTOR=multi` puts Bevy's default back everywhere, `before` the setup from
//! before DESIGN_DELTAS 95 (only the main five and the render world's three single-threaded), to compare.
//!
//! `VETF_THREADS=N` caps Bevy's task pools at N threads in all (default: Bevy's, about one per core). The
//! profiler measured 8 threads at 238 fps against 219 with the default (1080p, before the executor change); the
//! two were not measured together, so the cap is opt-in, for comparing on a given machine.

use bevy::app::TaskPoolOptions;
use bevy::core_pipeline::Core3d;
use bevy::ecs::intern::Interned;
use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::prelude::*;
use bevy::render::renderer::RenderGraph;
use bevy::render::{Render, RenderApp};
use bevy::state::state::StateTransition;

pub struct ExecutorPlugin;

/// Which schedules run single-threaded (`VETF_EXECUTOR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// Where it measured faster: the main world's per-frame and fixed-tick schedules, the render world's three.
    Single,
    /// As before DESIGN_DELTAS 95: the main five and the render world's three only (`before`).
    Before,
    /// Bevy's multi-threaded executor everywhere (`multi`).
    Multi,
}

/// The executor setup `VETF_EXECUTOR` asks for (default [`Setup::Single`]).
pub fn setup(env: Option<&str>) -> Setup {
    match env.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("multi") => Setup::Multi,
        Some("before") => Setup::Before,
        _ => Setup::Single,
    }
}

/// Bevy's task pools: its default, or `VETF_THREADS` threads in all (at least 2: the frame's par_iter systems
/// and asset loading share them).
pub fn task_pools(env: Option<&str>) -> TaskPoolPlugin {
    match env.and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| *n > 0) {
        Some(n) => TaskPoolPlugin { task_pool_options: TaskPoolOptions::with_num_threads(n.max(2)) },
        None => TaskPoolPlugin::default(),
    }
}

/// The main world's per-frame schedules that run single-threaded.
fn main_schedules() -> [Interned<dyn ScheduleLabel>; 5] {
    [First.intern(), PreUpdate.intern(), Update.intern(), PostUpdate.intern(), Last.intern()]
}

/// The schedules DESIGN_DELTAS 95 added: the fixed tick's (run by `FixedMain`, once per tick and once per replayed
/// tick), the state transitions and the scene spawner (every frame).
fn pass95_schedules() -> [Interned<dyn ScheduleLabel>; 7] {
    [
        FixedFirst.intern(),
        FixedPreUpdate.intern(),
        FixedUpdate.intern(),
        FixedPostUpdate.intern(),
        FixedLast.intern(),
        StateTransition.intern(),
        SpawnScene.intern(),
    ]
}

impl Plugin for ExecutorPlugin {
    fn build(&self, app: &mut App) {
        let setup = setup(std::env::var("VETF_EXECUTOR").ok().as_deref());
        if setup == Setup::Multi {
            info!("executor: Bevy's multi-threaded executor everywhere (VETF_EXECUTOR=multi)");
            return;
        }
        let single = |s: &mut Schedule| {
            s.set_executor(SingleThreadedExecutor::new());
        };
        for label in main_schedules() {
            app.edit_schedule(label, single);
        }
        if setup == Setup::Single {
            for label in pass95_schedules() {
                app.edit_schedule(label, single);
            }
        } else {
            info!("executor: the setup from before DESIGN_DELTAS 95 (VETF_EXECUTOR=before)");
        }
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.edit_schedule(Core3d, single).edit_schedule(RenderGraph, single).edit_schedule(Render, single);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_threaded_unless_asked_for_multi() {
        assert_eq!(setup(None), Setup::Single);
        assert_eq!(setup(Some("single")), Setup::Single);
        assert_eq!(setup(Some(" Multi ")), Setup::Multi);
        assert_eq!(setup(Some("BEFORE")), Setup::Before);
        assert_eq!(main_schedules().len(), 5);
        assert!(pass95_schedules().iter().all(|l| !main_schedules().contains(l)), "seven more, none twice");
    }

    /// Every schedule the default setup makes single-threaded runs its systems on the thread that runs the frame
    /// (the multi-threaded executor hands them to the task pool's workers).
    #[test]
    fn the_frame_and_tick_schedules_run_on_the_calling_thread() {
        use std::sync::{Arc, Mutex};
        let seen: Arc<Mutex<Vec<(String, std::thread::ThreadId)>>> = Arc::default();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin)).add_plugins(ExecutorPlugin);
        app.insert_resource(Time::<Fixed>::from_hz(60.0));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(0.05)));
        let labels: Vec<_> = main_schedules().into_iter().chain(pass95_schedules()).collect();
        for &label in &labels {
            let seen = seen.clone();
            app.add_systems(label, move || {
                seen.lock().unwrap().push((format!("{label:?}"), std::thread::current().id()));
            });
        }
        for _ in 0..3 {
            app.update();
        }
        let me = std::thread::current().id();
        let seen = seen.lock().unwrap();
        for label in labels {
            assert!(seen.iter().any(|(l, _)| *l == format!("{label:?}")), "{label:?} ran");
        }
        assert!(seen.iter().all(|(_, t)| *t == me), "{seen:?}");
    }

    #[test]
    fn threads_only_when_asked_for() {
        let threads = |env| task_pools(env).task_pool_options.max_total_threads;
        assert_eq!(threads(None), TaskPoolOptions::default().max_total_threads);
        assert_eq!(threads(Some("x")), TaskPoolOptions::default().max_total_threads);
        assert_eq!(threads(Some("0")), TaskPoolOptions::default().max_total_threads);
        assert_eq!(threads(Some(" 8 ")), 8);
        assert_eq!(threads(Some("1")), 2);
    }
}
