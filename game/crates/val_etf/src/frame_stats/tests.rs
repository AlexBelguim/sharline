//! The overlay's '+ CPU/GPU' clocks: the verdict, the lines, and the marks spliced in only while they run.

use super::*;
use bevy::time::TimeUpdateStrategy;

#[test]
fn the_verdict_names_the_busiest_worker() {
    // 3.3 ms frames (300 fps).
    let f = 3.3;
    assert_eq!(verdict(f, 3.0, Some(2.0), Some(1.2), Some(0.0)), Limit::MainThread);
    assert_eq!(verdict(f, 2.0, Some(3.1), Some(1.2), Some(0.0)), Limit::RenderThread);
    assert_eq!(verdict(f, 1.5, Some(2.0), Some(3.2), Some(1.0)), Limit::Gpu);
    // The GPU close behind a busier CPU thread: still the CPU.
    assert_eq!(verdict(f, 3.2, Some(2.0), Some(3.0), Some(0.0)), Limit::MainThread);
    // No timestamps: a long wait for a swapchain image means the GPU is behind.
    assert_eq!(verdict(f, 2.0, Some(1.0), None, Some(1.0)), Limit::Gpu);
    assert_eq!(verdict(f, 3.0, Some(1.0), None, Some(0.1)), Limit::MainThread);
    // Nobody busy for most of a 16.7 ms frame: V-sync or a frame limit.
    assert_eq!(verdict(16.7, 3.0, Some(2.5), Some(2.0), Some(0.0)), Limit::Capped);
    // Headless (no render world, no GPU): the main thread alone.
    assert_eq!(verdict(2.0, 1.9, None, None, None), Limit::MainThread);
    for l in [Limit::Gpu, Limit::MainThread, Limit::RenderThread, Limit::Capped] {
        assert!(l.label().contains("BOUND") || l == Limit::Capped, "{l:?}");
    }
}

#[test]
fn the_breakdown_averages_the_sums_and_reads_as_lines() {
    let main = MainSums {
        frames: 4,
        frame_ms: 13.2,
        main_ms: 8.0,
        pre_ms: 1.6,
        tick_ms: 2.0,
        ticks: 2,
        rollback_ms: 0.4,
        rollback_ticks: 1,
        update_ms: 3.2,
        post_ms: 2.4,
        snapshot_ms: 0.8,
        host_frames: 4,
    };
    let render = RenderSums {
        frames: 2,
        render_ms: 6.0,
        prepare_ms: 3.0,
        draw_ms: 2.0,
        surface_wait_ms: 0.4,
        extract_frames: 4,
        extract_ms: 1.2,
        handoff_ms: 2.0,
        gpu_frames: 2,
        gpu_ms: 3.0,
        gpu_unsupported: false,
    };
    let b = Breakdown::from_sums(&main, &render).unwrap();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(close(b.frame_ms, 3.3) && close(b.main_ms, 2.0) && close(b.update_ms, 0.8));
    assert!(close(b.pre_ms, 0.3), "PreUpdate less the rollback: {}", b.pre_ms);
    assert!(close(b.tick_ms, 0.5) && close(b.ticks_per_frame, 0.5) && close(b.rollback_ms, 0.1));
    assert!(close(b.snapshot_ms, 0.2) && close(b.post_ms, 0.4), "PostUpdate less the snapshots");
    assert_eq!((b.extract_ms, b.render_ms, b.gpu_ms), (Some(0.3), Some(3.0), Some(1.5)));
    assert!(close(b.wait_ms.unwrap(), 0.2), "the hand-off less the extract");
    assert!(close(b.main_busy_ms(), 2.3) && close(b.render_busy_ms().unwrap(), 2.8));
    assert!(b.host);
    assert_eq!(b.limit(), Limit::RenderThread);
    let lines = overlay_lines(Some(&b));
    assert_eq!(lines.lines().count(), 3, "{lines}");
    assert!(
        lines.starts_with("CPU MAIN 2.30 MS  ·  SERVER 0.70 (SIM 0.50 + SNAPSHOTS 0.20)  ·  ROLLBACK 0.10"),
        "{lines}"
    );
    assert!(lines.contains("GAME 0.80  ·  NET+INPUT 0.30  ·  ENGINE 0.40"), "{lines}");
    assert!(lines.contains("CPU RENDER 2.80 MS  ·  EXTRACT 0.30  ·  PREPARE 1.50  ·  DRAW 1.00"), "{lines}");
    assert!(lines.ends_with("GPU 1.50 MS  ·  CPU-BOUND (RENDER THREAD)"), "{lines}");

    // A client: PREDICT and its ROLLBACK; headless (no render world, no GPU): dashes.
    let client =
        MainSums { host_frames: 0, rollback_ms: 0.0, rollback_ticks: 0, snapshot_ms: 0.0, main_ms: 12.0, ..main };
    let b = Breakdown::from_sums(&client, &RenderSums { gpu_unsupported: true, ..default() }).unwrap();
    let lines = overlay_lines(Some(&b));
    assert!(lines.contains("PREDICT 0.50  ·  ROLLBACK 0.00  ·  GAME 0.80"), "{lines}");
    assert!(!lines.contains("SERVER"), "{lines}");
    assert!(lines.contains("CPU RENDER — MS\nGPU — (NO TIMESTAMPS)"), "{lines}");
    assert!(lines.ends_with("CPU-BOUND (MAIN THREAD)"), "{lines}");
    assert!(Breakdown::from_sums(&MainSums::default(), &render).is_none());
    assert!(overlay_lines(None).contains("MEASURING"));
}

#[test]
fn the_marks_splice_in_around_each_phase_and_out_again() {
    let (mut main, mut fixed) = (MainScheduleOrder::default(), FixedMainScheduleOrder::default());
    let (main0, fixed0) = (main.labels.clone(), fixed.labels.clone());
    splice_marks(&mut main, &mut fixed, true);
    let once = (main.labels.clone(), fixed.labels.clone());
    splice_marks(&mut main, &mut fixed, true);
    assert_eq!((main.labels.clone(), fixed.labels.clone()), once, "idempotent");
    assert_eq!(main.labels.len(), main0.len() + MAIN_MARKS);
    let at = |l: Interned<dyn ScheduleLabel>| main.labels.iter().position(|x| *x == l).unwrap();
    assert_eq!(at(MainMark(0).intern()) + 1, at(First.intern()));
    assert_eq!(at(MainMark(2).intern()) + 1, at(RunFixedMainLoop.intern()));
    assert_eq!(at(MainMark(4).intern()) + 1, at(PostUpdate.intern()));
    assert_eq!(at(MainMark(6).intern()), main.labels.len() - 1, "after Last");
    assert_eq!(fixed.labels.first(), Some(&FixedMark::Begin.intern()));
    assert_eq!(fixed.labels.last(), Some(&FixedMark::End.intern()));
    splice_marks(&mut main, &mut fixed, false);
    assert_eq!((main.labels, fixed.labels), (main0, fixed0), "Bevy's own order again");
}

#[test]
fn gpu_times_come_from_ordered_timestamp_pairs() {
    assert_eq!(gpu::gpu_ms(1_000, 2_001_000, 1.0), Some(2.0));
    assert_eq!(gpu::gpu_ms(1_000, 1_001_000, 2.0), Some(2.0), "the timestamp period scales");
    assert_eq!(gpu::gpu_ms(5_000, 1_000, 1.0), None, "out of order");
    assert_eq!(gpu::gpu_ms(0, 1_000, 1.0), None, "never written");
    assert_eq!(gpu::gpu_ms(1, 2_000_000_000, 1.0), None, "longer than a second");
}

#[derive(Resource, Default)]
struct Ticks(u32);

/// The clocks in a bare app: nothing spliced or summed while off; on, every frame and fixed tick is counted; off
/// again, Bevy's schedule order is back as it was.
#[test]
fn the_clocks_run_only_while_switched_on() {
    // The pools `main` makes, once per process: whole games in this test binary load assets that need the big stack.
    crate::big_stack_task_pools(None);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_plugins(FrameStatsPlugin);
    app.init_resource::<Ticks>().add_systems(FixedUpdate, |mut t: ResMut<Ticks>| t.0 += 1);
    // Two fixed ticks per update.
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 30.0)));
    app.finish();
    app.cleanup();
    let order = app.world().resource::<MainScheduleOrder>().labels.clone();
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(app.world().resource::<MainScheduleOrder>().labels, order, "nothing spliced while off");
    assert_eq!(*app.world().resource::<MainSums>(), MainSums::default(), "nothing summed while off");

    app.world().resource::<StatsShared>().set(true);
    app.update(); // splices the marks in at the frame's end
    assert_eq!(app.world().resource::<MainScheduleOrder>().labels.len(), order.len() + MAIN_MARKS);
    let ticks_before = app.world().resource::<Ticks>().0;
    for _ in 0..10 {
        app.update();
    }
    let ticks = app.world().resource::<Ticks>().0 - ticks_before;
    let sums = app.world().resource::<MainSums>().clone();
    assert_eq!(sums.frames, 10, "{sums:?}");
    assert_eq!(sums.ticks, ticks, "every fixed tick counted: {sums:?}");
    assert!(ticks >= 18, "two a frame: {ticks}");
    assert!(sums.main_ms > 0.0 && sums.main_ms >= sums.tick_ms + sums.update_ms, "{sums:?}");
    assert_eq!((sums.rollback_ticks, sums.host_frames), (0, 0));
    let shared = app.world().resource::<StatsShared>().clone();
    let b = take_breakdown(&mut app.world_mut().resource_mut::<MainSums>(), &shared).unwrap();
    assert!((b.ticks_per_frame - ticks as f64 / 10.0).abs() < 1e-9);
    assert_eq!(app.world().resource::<MainSums>().frames, 0, "taken");

    app.world().resource::<StatsShared>().set(false);
    app.update();
    assert_eq!(app.world().resource::<MainScheduleOrder>().labels, order, "spliced out again");
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(app.world().resource::<MainSums>().frames, 0, "nothing summed once off");
}

/// The snapshot clock times the send set's own systems: not a system Bevy runs between two of them, not one whose
/// condition says no, and nothing while the switch is off.
#[test]
fn the_snapshot_clock_counts_only_the_send_sets_systems() {
    use std::time::Duration;
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    struct Send;
    #[derive(Resource, Default)]
    struct Ran(Vec<u8>);
    let nap = |n: u8, ms: u64| {
        move |mut ran: ResMut<Ran>| {
            std::thread::sleep(Duration::from_millis(ms));
            ran.0.push(n);
        }
    };
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    enum Step {
        First,
        Last,
    }
    let mut world = World::new();
    world.init_resource::<Ran>();
    let mut s = Schedule::new(PostUpdate);
    s.set_executor(SingleThreadedExecutor::new());
    s.configure_sets((Step::First, Step::Last).chain().in_set(Send));
    s.add_systems((
        nap(1, 5).in_set(Step::First),
        nap(2, 100).after(Step::First).before(Step::Last),
        nap(3, 5).in_set(Step::Last),
        nap(4, 100).in_set(Send).run_if(|| false),
    ));
    let (shared, clock) = (StatsShared::default(), SnapshotClock::default());
    assert_eq!(clock_systems(&mut s, Send.intern(), &shared, &clock), 3, "the set's systems, its inner sets' too");
    let ns = || clock.0.swap(0, Ordering::Relaxed) as f64 / 1e6;
    s.run(&mut world);
    assert_eq!(ns(), 0.0, "off: nothing is timed");
    shared.set(true);
    s.run(&mut world);
    let t = ns();
    assert!((10.0..100.0).contains(&t), "the two naps of 5 ms, not the one of 100 between them: {t} ms");
    assert_eq!(world.resource::<Ran>().0, [1, 2, 3, 1, 2, 3], "the order as it was");
}

/// In the whole game (headless, real UDP on localhost): a host's clocks see its server ticks and its snapshots going
/// out to a joined client; the client's see its prediction and no snapshots. Off again, both apps' schedule orders
/// are Bevy's own.
#[test]
fn the_clocks_split_a_hosted_game_and_a_joined_one() {
    use crate::app_tests::{free_port, headless, run, state};
    use crate::config::Cli;
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_frame_stats_tests_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let mut host = headless(Cli { host: Some("range".into()), live: true, port: Some(port), ..Cli::default() });
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == crate::AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    let joined = run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == crate::AppState::InGame);
    assert!(joined, "the client never joined");
    let orders: Vec<_> =
        [&host, &client].iter().map(|a| a.world().resource::<MainScheduleOrder>().labels.clone()).collect();
    for app in [&mut host, &mut client] {
        app.world().resource::<StatsShared>().set(true);
    }
    run(&mut [&mut host, &mut client], 240, |_| false);
    let h = app_sums(&host);
    let c = app_sums(&client);
    assert!(h.frames >= 200 && c.frames >= 200, "{h:?} {c:?}");
    assert_eq!((h.host_frames, c.host_frames), (h.frames, 0), "who hosts");
    assert!(h.ticks > 0 && c.ticks > 0, "both tick: {h:?} {c:?}");
    assert!(h.snapshot_ms > 0.0, "the host's snapshots go out to the client: {h:?}");
    // A client sends none: its send systems never run.
    assert_eq!(c.snapshot_ms, 0.0, "{c:?} {h:?}");
    for s in [&h, &c] {
        let phases = s.pre_ms + s.tick_ms + s.update_ms + s.post_ms;
        assert!(phases <= s.main_ms + 1e-6 && phases > 0.5 * s.main_ms, "the phases within the frame: {s:?}");
    }
    let shared = host.world().resource::<StatsShared>().clone();
    let b = take_breakdown(&mut host.world_mut().resource_mut::<MainSums>(), &shared).unwrap();
    assert!(b.host && overlay_lines(Some(&b)).contains("SERVER"), "{b:?}");
    let shared = client.world().resource::<StatsShared>().clone();
    let b = take_breakdown(&mut client.world_mut().resource_mut::<MainSums>(), &shared).unwrap();
    assert!(!b.host && overlay_lines(Some(&b)).contains("PREDICT"), "{b:?}");

    for app in [&mut host, &mut client] {
        app.world().resource::<StatsShared>().set(false);
    }
    run(&mut [&mut host, &mut client], 3, |_| false);
    for (app, order) in [&host, &client].into_iter().zip(&orders) {
        assert_eq!(&app.world().resource::<MainScheduleOrder>().labels, order, "spliced out again");
    }
    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

fn app_sums(app: &App) -> MainSums {
    app.world().resource::<MainSums>().clone()
}
