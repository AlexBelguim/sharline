//! The render-world profile (DESIGN_DELTAS 99): what the headless CPU profile ([`super::profile`]) cannot see. The
//! whole game hosts a map with the real GPU and Bevy's pipelined renderer, but no window: the view camera draws into
//! an offscreen image of the window's size. Nothing is shown and no input is read. `#[ignore]`d: run on purpose, in
//! release, with the machine otherwise quiet (it holds the GPU while it runs):
//!
//! ```text
//! cargo test --release -p val_etf --bin val_etf frame_stats::render_profile -- --ignored --nocapture --test-threads 1
//! ```
//!
//! For each map it loads and settles the map (a battle royale, `extraction:br`, then runs its pick and drop and a few
//! seconds of the fight), then for each view (the host player's own, fixed cameras at eye height on a few of the
//! map's spawns looking the spawn's way, then turning on the spot and walking from the first) times
//! `VETF_RPROFILE_FRAMES` frames with real time: the frame (the main thread's update, which waits for the render
//! thread's last frame before it extracts), and the overlay's '+ CPU/GPU' clocks (the main thread's phases and
//! extract, the render thread's prepare and draw, the GPU's timestamps). With each view's numbers it counts what the
//! views draw (the camera's visible meshes, each shadow cascade's, each shadow-casting point light's faces), the draw
//! calls per render phase, and the meshes that moved in a frame.
//!
//! Env: `VETF_RPROFILE_MAPS` (default `extraction:br,wervik_town,showhome_v3,fjord_range`), `VETF_RPROFILE_FRAMES`
//! (300), `VETF_RPROFILE_VIEWS` (spawn views per map, 2), `VETF_RPROFILE_SIZE` (`2560x1440`),
//! `VETF_RPROFILE_SHADOWS` (`low`, `medium`, `high`: the SHADOWS setting; default the settings' default),
//! `VETF_RPROFILE_ULTRA=1` (TAA, high shadows, high bloom), `VETF_RPROFILE_BOTS` (the host's bots; 7 in a battle
//! royale), `VETF_RPROFILE_OUT` (append one JSON line per view), `VETF_RPROFILE_CENSUS=1` (what the map's mesh
//! entities are, by kind; the see-through meshes; the point lights), `VETF_RPROFILE_NOGPU=1` (no render world, for
//! a quick check of the setup). `VETF_MAP_MERGE` and `VETF_GPU_CULLING` switch the merges and the GPU culling as in
//! the game. With `--features bevy/trace` every system of both worlds is ranked (`VETF_RPROFILE_TOP`, 60), and
//! `VETF_PROFILE_ALL_SPANS=1` ranks every span (the render passes, wgpu's encoders and submit).

use super::*;
use crate::AppState;
use crate::app_tests::{free_port, state};
use crate::config::{self, Cli};
use bevy::camera::visibility::{CascadesVisibleEntities, CubemapVisibleEntities, VisibilityRange};
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::light::NotShadowCaster;
use bevy::render::render_resource::TextureFormat;
use bevy::time::TimeUpdateStrategy;
use bevy::window::ExitCondition;
use std::any::TypeId;
use std::collections::BTreeMap;

fn env_num<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// The offscreen image every window camera draws into.
#[derive(Resource, Clone)]
struct Offscreen(Handle<Image>);

/// The game with the GPU and no window: as [`crate::app_tests::headless`], but the render world runs on the real
/// adapter, and a camera that would draw into the (missing) window draws into an offscreen image of `size`.
fn gpu_headless(cli: Cli, size: UVec2) -> App {
    crate::big_stack_task_pools(None);
    let mut app = App::new();
    let mut wgpu = bevy::render::settings::WgpuSettings::default();
    let no_gpu = std::env::var_os("VETF_RPROFILE_NOGPU").is_some();
    if no_gpu {
        wgpu.backends = None;
    }
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(bevy::render::RenderPlugin { render_creation: wgpu.into(), ..default() })
            .set(AssetPlugin { file_path: config::assets_root().to_string_lossy().into_owned(), ..default() }),
    );
    if no_gpu {
        app.add_plugins(bevy::render::sync_world::SyncWorldPlugin);
    }
    app.add_observer(|add: On<Add, AudioPlayer<AudioSource>>, mut commands: Commands| {
        commands.entity(add.entity).remove::<AudioPlayer<AudioSource>>();
    });
    // The simulation steps a sixtieth of a second an update while the map loads (as the headless tests); the timed
    // frames run on real time.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Offscreen(handle));
    app.add_observer(
        |insert: On<Insert, RenderTarget>,
         offscreen: Res<Offscreen>,
         targets: Query<&RenderTarget>,
         mut commands: Commands| {
            if matches!(targets.get(insert.entity), Ok(RenderTarget::Window(_))) {
                commands
                    .entity(insert.entity)
                    .insert(RenderTarget::Image(ImageRenderTarget { handle: offscreen.0.clone(), scale_factor: 1.0 }));
            }
        },
    );
    crate::add_game(&mut app, cli, vetf_sim::GameData::embedded());
    if std::env::var_os("VETF_RPROFILE_PASSES").is_some_and(|v| v != "0") {
        // The GPU's time per render pass (Bevy's timestamps around each pass).
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    let counts = DrawCounts::default();
    app.insert_resource(counts.clone());
    if let Some(render_app) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render_app.insert_resource(counts).add_systems(
            bevy::render::Render,
            count_draws
                .after(bevy::render::RenderSystems::PrepareResourcesFlush)
                .before(bevy::render::RenderSystems::Render)
                .run_if(render_on),
        );
    }
    app.finish();
    app.cleanup();
    app
}

/// The render world's draws, last frame: per phase, the views it has and the draw calls they make (multidraw batch
/// sets, other bins and unbatchable meshes, each one draw), and the sorted phase's items. Written by a render-world
/// system, read by the profile.
#[derive(Resource, Clone, Default)]
struct DrawCounts(Arc<Mutex<String>>);

fn count_binned<BPI: bevy::render::render_phase::BinnedPhaseItem>(
    name: &str,
    phases: &bevy::render::render_phase::ViewBinnedRenderPhases<BPI>,
) -> String {
    let (mut views, mut multi, mut bins, mut single) = (0, 0, 0, 0);
    for phase in phases.0.values() {
        views += 1;
        multi += phase.multidrawable_meshes.len();
        bins += phase.batchable_meshes.len();
        single += phase.unbatchable_meshes.values().map(|u| u.entities.len()).sum::<usize>();
    }
    format!(
        "{name}: {views} views, {multi} multidraws + {bins} bins + {single} single = {} draws",
        multi + bins + single
    )
}

fn count_draws(
    counts: Res<DrawCounts>,
    opaque: Res<bevy::render::render_phase::ViewBinnedRenderPhases<bevy::core_pipeline::core_3d::Opaque3d>>,
    mask: Res<bevy::render::render_phase::ViewBinnedRenderPhases<bevy::core_pipeline::core_3d::AlphaMask3d>>,
    prepass: Res<bevy::render::render_phase::ViewBinnedRenderPhases<bevy::core_pipeline::prepass::Opaque3dPrepass>>,
    mask_prepass: Res<
        bevy::render::render_phase::ViewBinnedRenderPhases<bevy::core_pipeline::prepass::AlphaMask3dPrepass>,
    >,
    shadow: Res<bevy::render::render_phase::ViewBinnedRenderPhases<bevy::pbr::Shadow>>,
    transparent: Res<bevy::render::render_phase::ViewSortedRenderPhases<bevy::core_pipeline::core_3d::Transparent3d>>,
) {
    use bevy::render::render_phase::PhaseItem;
    let sorted: usize = transparent.0.values().map(|p| p.items.len()).sum();
    let sorted_draws: usize =
        transparent.0.values().map(|p| p.items.values().filter(|i| !i.batch_range().is_empty()).count()).sum();
    let line = [
        count_binned("opaque", &opaque),
        count_binned("alpha mask", &mask),
        count_binned("prepass", &prepass),
        count_binned("mask prepass", &mask_prepass),
        count_binned("shadow", &shadow),
        format!("transparent: {sorted} sorted items in {sorted_draws} draws"),
    ]
    .join("\n    ");
    *counts.0.lock().unwrap_or_else(|e| e.into_inner()) = line;
}

/// What the views see now: the view camera's visible meshes, each sun cascade's, and every point and spot light's
/// shadow views (meshes summed over their faces).
#[derive(Debug, Clone, Default)]
struct ViewCounts {
    camera: usize,
    cascades: Vec<usize>,
    light_views: usize,
    light_meshes: usize,
}

fn view_counts(world: &mut World) -> ViewCounts {
    let mut c = ViewCounts::default();
    let mut cams =
        world.query_filtered::<&bevy::camera::visibility::VisibleEntities, With<crate::render::ViewCamera>>();
    for v in cams.iter(world) {
        c.camera += v.get(TypeId::of::<Mesh3d>()).len();
    }
    let mut suns = world.query::<&CascadesVisibleEntities>();
    for v in suns.iter(world) {
        for cascades in v.entities.values() {
            for (i, cascade) in cascades.iter().enumerate() {
                if c.cascades.len() <= i {
                    c.cascades.resize(i + 1, 0);
                }
                c.cascades[i] += cascade.entities.len();
            }
        }
    }
    let mut cubes = world.query::<(&CubemapVisibleEntities, &PointLight)>();
    for (v, l) in cubes.iter(world) {
        if l.shadow_maps_enabled {
            c.light_views += 6;
            c.light_meshes += v.iter().map(|f| f.entities.len()).sum::<usize>();
        }
    }
    let mut spots = world.query::<(&bevy::camera::visibility::VisibleMeshEntities, &SpotLight)>();
    for (v, l) in spots.iter(world) {
        if l.shadow_maps_enabled {
            c.light_views += 1;
            c.light_meshes += v.entities.len();
        }
    }
    c
}

/// What the map's mesh entities are: by kind (kit part, tree, terrain LOD, grass, foliage, other), with how many have
/// a visibility range and how many cast shadows; and the biggest groups by their nearest named ancestor.
fn mesh_census(world: &mut World) -> String {
    use crate::foliage::FoliageMaterial;
    use crate::foliage::grass::GrassMaterial;
    use crate::showhome_ground::ShowhomeGroundMaterial;
    use crate::showhome_kit::ShowhomeKitMesh;
    let mut kinds: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
    let mut q = world.query::<(
        Entity,
        &Mesh3d,
        Option<&ShowhomeKitMesh>,
        Has<crate::extraction::trees::TreePart>,
        Has<VisibilityRange>,
        Has<NotShadowCaster>,
        &InheritedVisibility,
        (
            Has<MeshMaterial3d<StandardMaterial>>,
            Has<MeshMaterial3d<ShowhomeGroundMaterial>>,
            Has<MeshMaterial3d<GrassMaterial>>,
            Has<MeshMaterial3d<FoliageMaterial>>,
        ),
    )>();
    let rows: Vec<_> = q
        .iter(world)
        .map(|(e, _, kit, tree, range, no_cast, vis, mats)| {
            (e, kit.map(|k| k.0), tree, range, no_cast, vis.get(), mats)
        })
        .collect();
    let mut by_root: BTreeMap<String, usize> = BTreeMap::new();
    for (e, kit, tree, range, no_cast, visible, (std, ground, grass, foliage)) in rows {
        let mat = if ground {
            "ground"
        } else if grass {
            "grass"
        } else if foliage {
            "foliage"
        } else if std {
            "standard"
        } else {
            "other"
        };
        let kind = match (kit, tree) {
            (Some(p), _) => format!("kit {p:?} {mat}"),
            (None, true) => format!("tree {mat}"),
            (None, false) => format!("other {mat}"),
        };
        let row = kinds.entry(kind).or_default();
        row.0 += 1;
        row.1 += range as usize;
        row.2 += !no_cast as usize;
        row.3 += visible as usize;
        // The first ancestor with a name, or the entity's own name.
        let mut name = world.get::<Name>(e).map(|n| n.as_str().to_string());
        let mut at = e;
        for _ in 0..3 {
            let Some(parent) = world.get::<ChildOf>(at).map(|c| c.parent()) else { break };
            at = parent;
            if let Some(n) = world.get::<Name>(at) {
                name = Some(n.as_str().to_string());
            }
        }
        let name: String = name.unwrap_or_else(|| "-".into()).chars().take(40).collect();
        *by_root.entry(name).or_default() += 1;
    }
    let mut out = String::from("  mesh entities by kind (count, with a visibility range, casting, visible):\n");
    for (k, (n, r, c, v)) in &kinds {
        out.push_str(&format!("    {k:<32} {n:>7} {r:>7} {c:>7} {v:>7}\n"));
    }
    let mut roots: Vec<_> = by_root.into_iter().collect();
    roots.sort_by_key(|r| std::cmp::Reverse(r.1));
    out.push_str("  the biggest groups by a named ancestor (up to 3 levels):\n");
    for (name, n) in roots.iter().take(30) {
        out.push_str(&format!("    {n:>7}  {name}\n"));
    }
    let mut blend = world.query::<(
        &MeshMaterial3d<StandardMaterial>,
        Option<&bevy::gltf::GltfMaterialName>,
        Option<&Name>,
        &InheritedVisibility,
        &GlobalTransform,
    )>();
    let blends: Vec<(String, Vec3)> = {
        let materials = world.resource::<Assets<StandardMaterial>>();
        blend
            .iter(world)
            .filter(|(m, ..)| {
                materials.get(&m.0).is_some_and(|m| !matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)))
            })
            .filter(|(.., v, _)| v.get())
            .map(|(_, mat, name, _, t)| {
                let n = mat.map(|m| m.0.clone()).or_else(|| name.map(|n| n.as_str().to_string())).unwrap_or_default();
                (n.chars().take(40).collect(), t.translation())
            })
            .collect()
    };
    let mut by_material: BTreeMap<String, usize> = BTreeMap::new();
    for (n, _) in &blends {
        *by_material.entry(n.clone()).or_default() += 1;
    }
    let mut mats: Vec<_> = by_material.into_iter().collect();
    mats.sort_by_key(|m| std::cmp::Reverse(m.1));
    out.push_str(&format!("  see-through standard meshes (drawn one by one, sorted): {}\n", blends.len()));
    for (name, n) in mats.iter().take(20) {
        out.push_str(&format!("    {n:>6}  {name}\n"));
    }
    let mut points = world.query::<(Entity, &PointLight)>();
    let lights: Vec<(Entity, f32, f32)> = points.iter(world).map(|(e, l)| (e, l.range, l.intensity)).collect();
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for (e, ..) in &lights {
        if let Some(t) = world.get::<GlobalTransform>(*e) {
            lo = lo.min(t.translation());
            hi = hi.max(t.translation());
        }
    }
    out.push_str(&format!("  point lights lie within {lo:.0} .. {hi:.0}\n"));
    let mut by_owner: BTreeMap<String, (usize, f32, f32)> = BTreeMap::new();
    for (e, range, intensity) in lights {
        let mut name = String::from("-");
        let mut at = e;
        for _ in 0..4 {
            if let Some(n) = world.get::<Name>(at) {
                name = n.as_str().chars().take(40).collect();
            }
            let Some(parent) = world.get::<ChildOf>(at).map(|c| c.parent()) else { break };
            at = parent;
        }
        let row = by_owner.entry(name).or_default();
        row.0 += 1;
        row.1 = row.1.max(range);
        row.2 = row.2.max(intensity);
    }
    let mut owners: Vec<_> = by_owner.into_iter().collect();
    owners.sort_by_key(|o| std::cmp::Reverse(o.1.0));
    out.push_str("  point lights by owner (count, largest range, largest intensity):\n");
    for (name, (n, range, intensity)) in owners.iter().take(15) {
        out.push_str(&format!("    {n:>5}  {range:>6.1} m {intensity:>10.0}  {name}\n"));
    }
    let mut points = world.query::<&PointLight>();
    let p: Vec<_> = points.iter(world).map(|l| l.shadow_maps_enabled).collect();
    let mut spots = world.query::<&SpotLight>();
    let s: Vec<_> = spots.iter(world).map(|l| l.shadow_maps_enabled).collect();
    out.push_str(&format!(
        "  lights: {} point ({} with shadows), {} spot ({} with shadows)\n",
        p.len(),
        p.iter().filter(|s| **s).count(),
        s.len(),
        s.iter().filter(|s| **s).count()
    ));
    out
}

/// One timed view: the frame and the overlay's breakdown, and what the views drew.
struct Timed {
    label: String,
    frames: usize,
    frame_ms: Vec<f64>,
    breakdown: Option<Breakdown>,
    counts: ViewCounts,
    entities: u32,
    meshes: usize,
    /// With `--features bevy/trace`: every system's time (both worlds, the render thread's too), summed.
    spans: std::collections::HashMap<String, (f64, u64)>,
    /// The render world's draw calls per phase (last frame).
    draws: String,
    /// Mesh entities that moved, a frame (and the biggest groups by their topmost named ancestor).
    moved: String,
}

fn pct(v: &[f64], p: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s.get(((s.len().max(1) - 1) as f64 * p).round() as usize).copied().unwrap_or(f64::NAN)
}

impl Timed {
    fn report(&self) -> String {
        let mean = self.frame_ms.iter().sum::<f64>() / self.frame_ms.len().max(1) as f64;
        let mut out = format!(
            "RPROFILE {}: {} frames, frame {:.2} ms mean (p50 {:.2}, p90 {:.2}) = {:.0} fps; {} entities, {} mesh \
             entities\n  views: camera {} meshes, cascades {:?}, light shadow views {} with {} meshes\n",
            self.label,
            self.frames,
            mean,
            pct(&self.frame_ms, 0.5),
            pct(&self.frame_ms, 0.9),
            1000.0 / mean,
            self.entities,
            self.meshes,
            self.counts.camera,
            self.counts.cascades,
            self.counts.light_views,
            self.counts.light_meshes,
        );
        out.push_str(&format!("  moved meshes a frame: {}\n  draws:\n    {}\n", self.moved, self.draws));
        if let Some(b) = &self.breakdown {
            out.push_str(&format!(
                "  main {:.2} (ticks {:.2}, game {:.2}, net+input {:.2}, engine {:.2}, extract {:.2}, wait {:.2}) | \
                 render {:.2} (prepare {:.2}, draw {:.2}) | gpu {} | {}\n  overlay:\n    {}\n",
                b.main_busy_ms(),
                b.tick_ms + b.snapshot_ms,
                b.update_ms,
                b.pre_ms,
                b.post_ms,
                b.extract_ms.unwrap_or(f64::NAN),
                b.wait_ms.unwrap_or(f64::NAN),
                b.render_busy_ms().unwrap_or(f64::NAN),
                b.prepare_ms.unwrap_or(f64::NAN),
                b.draw_ms.unwrap_or(f64::NAN),
                b.gpu_ms.map_or("—".into(), |g| format!("{g:.2}")),
                b.limit().label(),
                overlay_lines(Some(b)).replace('\n', "\n    "),
            ));
        }
        if !self.spans.is_empty() {
            let top = env_num("VETF_RPROFILE_TOP", 60usize);
            let n = self.frames.max(1) as f64;
            let all = std::env::var_os("VETF_PROFILE_ALL_SPANS").is_some_and(|v| v != "0");
            let mut rows: Vec<_> = self.spans.iter().filter(|(l, _)| all || l.starts_with("system")).collect();
            rows.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
            out.push_str("  systems (ms a frame, both worlds; with bevy/trace):\n");
            for (label, (total, runs)) in rows.into_iter().take(top) {
                out.push_str(&format!(
                    "    {:>8.4} {:>6.2}/frame  {}\n",
                    total / n,
                    *runs as f64 / n,
                    label.trim_start_matches("system: ")
                ));
            }
        }
        out
    }

    fn json(&self) -> String {
        let mean = self.frame_ms.iter().sum::<f64>() / self.frame_ms.len().max(1) as f64;
        let b = self.breakdown.unwrap_or_default();
        format!(
            "{{\"label\":{},\"frames\":{},\"frame_mean\":{mean:.3},\"frame_p50\":{:.3},\"frame_p90\":{:.3},\
             \"main\":{:.3},\"extract\":{:.3},\"render\":{:.3},\"prepare\":{:.3},\"draw\":{:.3},\"gpu\":{:.3},\
             \"camera\":{},\"cascades\":{:?},\"entities\":{},\"meshes\":{}}}",
            serde_json::to_string(&self.label).unwrap(),
            self.frames,
            pct(&self.frame_ms, 0.5),
            pct(&self.frame_ms, 0.9),
            b.main_busy_ms(),
            b.extract_ms.unwrap_or(f64::NAN),
            b.render_busy_ms().unwrap_or(f64::NAN),
            b.prepare_ms.unwrap_or(f64::NAN),
            b.draw_ms.unwrap_or(f64::NAN),
            b.gpu_ms.unwrap_or(f64::NAN),
            self.counts.camera,
            self.counts.cascades,
            self.entities,
            self.meshes,
        )
    }
}

/// Run `frames` frames with real time and the clocks on; the overlay's breakdown over them.
/// A camera path: where the fixed camera is (eye, target) `t` seconds into the timed frames.
type Path = Box<dyn Fn(f32) -> (Vec3, Vec3)>;

fn time(app: &mut App, label: String, frames: usize, path: Option<Path>) -> Timed {
    let t_start = Instant::now();
    let step = |app: &mut App| {
        if let Some(path) = &path {
            app.world_mut().resource_mut::<Cli>().camera = Some(path(t_start.elapsed().as_secs_f32()));
        }
        app.update();
    };
    // Warm up: the views' visible lists and the render world's bins for this view.
    for _ in 0..60 {
        step(app);
    }
    let shared = app.world().resource::<StatsShared>().clone();
    let _ = take_breakdown(&mut app.world_mut().resource_mut::<MainSums>(), &shared);
    let mut frame_ms = Vec::with_capacity(frames);
    super::profile::take_spans(1);
    super::profile::TARGET.store(1, Ordering::Relaxed);
    for _ in 0..frames {
        let t0 = Instant::now();
        step(app);
        frame_ms.push(ms(t0.elapsed()));
    }
    super::profile::TARGET.store(0, Ordering::Relaxed);
    let spans = super::profile::take_spans(1);
    let breakdown = take_breakdown(&mut app.world_mut().resource_mut::<MainSums>(), &shared);
    // What moves: mesh entities whose transform changed, a frame (each one is extracted and uploaded again).
    let mut moved =
        bevy::ecs::system::SystemState::<Query<Entity, (With<Mesh3d>, Changed<GlobalTransform>)>>::new(app.world_mut());
    let mut moved_sum = 0;
    let mut last: Vec<Entity> = Vec::new();
    // The first read sees every mesh as changed (the state is new): read once before counting.
    let _ = moved.get(app.world()).expect("the moved meshes' query").iter().count();
    for _ in 0..30 {
        step(app);
        last = moved.get(app.world()).expect("the moved meshes' query").iter().collect();
        moved_sum += last.len();
    }
    let mut movers: BTreeMap<String, usize> = BTreeMap::new();
    for e in last {
        let world = app.world();
        let mut name = String::from("-");
        let mut at = e;
        for _ in 0..12 {
            if let Some(n) = world.get::<Name>(at) {
                name = n.as_str().chars().take(32).collect();
            }
            let Some(parent) = world.get::<ChildOf>(at).map(|c| c.parent()) else { break };
            at = parent;
        }
        *movers.entry(name).or_default() += 1;
    }
    let mut movers: Vec<_> = movers.into_iter().collect();
    movers.sort_by_key(|m| std::cmp::Reverse(m.1));
    let movers: Vec<String> = movers.iter().take(8).map(|(n, c)| format!("{c} {n}")).collect();
    let movers = movers.join(", ");
    let world = app.world_mut();
    let counts = view_counts(world);
    let mut draws = world.resource::<DrawCounts>().0.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(store) = world.get_resource::<bevy::diagnostic::DiagnosticsStore>() {
        let mut passes: Vec<(String, f64)> = store
            .iter()
            .filter(|d| d.path().as_str().starts_with("render/") && d.path().as_str().ends_with("/elapsed_gpu"))
            .filter_map(|d| Some((d.path().as_str().to_string(), d.average()?)))
            .collect();
        passes.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (path, ms) in passes.iter().take(16) {
            draws.push_str(&format!("\n    gpu {ms:.3} ms  {path}"));
        }
    }
    let meshes = world.query::<&Mesh3d>().iter(world).count();
    Timed {
        label,
        frames,
        frame_ms,
        breakdown,
        counts,
        entities: world.entities().count_spawned(),
        meshes,
        spans,
        draws,
        moved: format!("{} ({movers})", moved_sum / 30),
    }
}

/// Fixed eye-height cameras on `n` of the level's spawns spread over the list, each looking its spawn's way.
fn spawn_views(app: &App, n: usize) -> Vec<(Vec3, Vec3)> {
    let Some(level) = app.world().get_resource::<crate::config::CurrentLevel>() else { return Vec::new() };
    let spawns = &level.spawns;
    if spawns.is_empty() || n == 0 {
        return Vec::new();
    }
    (0..n)
        .map(|i| {
            let s = &spawns[i * spawns.len() / n];
            let eye = s.pos + Vec3::Y * 1.6;
            // yaw 0 looks north (-Z), 90 west (-X).
            let dir = Vec3::new(-s.yaw.sin(), -0.05, -s.yaw.cos());
            (eye, eye + dir * 50.0)
        })
        .collect()
}

/// The battle royale's stage on the host, if it runs one.
fn royale_stage(app: &mut App) -> Option<vetf_net::RoyaleStage> {
    let world = app.world_mut();
    world.query::<&vetf_net::RoyaleState>().iter(world).next().map(|s| s.stage)
}

/// `map` or `map:mode` (`extraction:br`: the battle royale with `VETF_RPROFILE_BOTS` bots, 7 by default as the
/// lobby's BOTS; timed once the drop is over and the fight is on, the host's frame standing where its pod landed).
fn profile_map(spec: &str, size: UVec2, frames: usize, views: usize, out: Option<&str>) {
    let (map, mode) = match spec.split_once(':') {
        Some((m, mode)) => (m, config::parse_mode(mode)),
        None => (spec, None),
    };
    let br = mode == Some(vetf_net::MatchMode::Br);
    let bots = if br { env_num("VETF_RPROFILE_BOTS", 7u32) } else { env_num("VETF_RPROFILE_BOTS", 0u32) };
    let cli = Cli { host: Some(map.into()), live: true, mode, bots, port: Some(free_port()), ..Cli::default() };
    let mut app = gpu_headless(cli, size);
    // HOST GAME's map is the hosted one, so its mode check (`menu::host`, at start-up) keeps `--mode`.
    app.world_mut().resource_mut::<crate::net::HostSettings>().map = map.to_string();
    if let Ok(level) = std::env::var("VETF_RPROFILE_SHADOWS") {
        let shadows = match level.trim() {
            "low" => Some(crate::settings::Shadows::Low),
            "medium" => Some(crate::settings::Shadows::Medium),
            "high" => Some(crate::settings::Shadows::High),
            _ => None,
        };
        if let Some(s) = shadows {
            app.world_mut().resource_mut::<crate::settings::Settings>().video.shadows = s;
        }
    }
    if std::env::var_os("VETF_RPROFILE_ULTRA").is_some_and(|v| v != "0") {
        // The ULTRA preset's look (settings.ron): TAA, high shadows, high bloom.
        let mut settings = app.world_mut().resource_mut::<crate::settings::Settings>();
        settings.video.aa = crate::settings::Aa::Taa;
        settings.video.shadows = crate::settings::Shadows::High;
        settings.video.bloom = crate::settings::Bloom::High;
    }
    let t0 = Instant::now();
    let mut in_game = false;
    let mut frames_n = 0u64;
    let mut said = 0;
    while t0.elapsed().as_secs() < 300 {
        app.update();
        frames_n += 1;
        if t0.elapsed().as_secs() / 10 > said {
            said = t0.elapsed().as_secs() / 10;
            let role =
                app.world().get_resource::<crate::net::Session>().map(|s| format!("{:?} {:?}", s.role, s.status));
            println!("RPROFILE {spec}: {:?} after {frames_n} updates, {role:?}", state(&app));
        }
        if state(&app) == AppState::InGame {
            in_game = true;
            break;
        }
    }
    assert!(in_game, "hosting {map} never got in game ({:?})", state(&app));
    // Load and settle with the simulation all but stopped (a battle royale would otherwise drop, fight and end
    // while the map's last assets come in).
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(1)));
    super::profile::settle(&mut [&mut app], 300, 15.0, 40_000);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    if br {
        // The pick and the drop (simulated time: a sixtieth of a second an update), then a few seconds of the
        // fight: the bots out of their pods and moving, the loot spawned, the circle running.
        let mut fight = false;
        for _ in 0..20_000 {
            app.update();
            if royale_stage(&mut app) == Some(vetf_net::RoyaleStage::Fight) {
                fight = true;
                break;
            }
        }
        let world = app.world_mut();
        let m: Vec<String> = world
            .query::<&vetf_net::MatchState>()
            .iter(world)
            .map(|m| format!("{:?} {:?} {}", m.mode, m.phase, m.map))
            .collect();
        assert!(fight, "the battle royale on {map} never got to the fight ({:?}, {m:?})", royale_stage(&mut app));
        for _ in 0..600 {
            app.update();
        }
    }
    let merge = app.world().resource::<crate::map_perf::KitMerge>().report().cloned();
    println!(
        "RPROFILE {spec}: loaded and settled in {:.1} s ({bots} bots); kit merge {merge:?}",
        t0.elapsed().as_secs_f64()
    );
    let label = spec.to_string();
    let map = label.as_str();
    if std::env::var_os("VETF_RPROFILE_CENSUS").is_some_and(|v| v != "0") {
        println!("RPROFILE {map} census:\n{}", mesh_census(app.world_mut()));
    }
    app.world().resource::<StatsShared>().set(true);
    app.insert_resource(TimeUpdateStrategy::Automatic);
    let mut runs = vec![time(&mut app, format!("{map} player"), frames, None)];
    let spawns = spawn_views(&app, views.max(1));
    for (i, (at, target)) in spawns.iter().copied().take(views).enumerate() {
        app.world_mut().resource_mut::<Cli>().camera = Some((at, target));
        runs.push(time(&mut app, format!("{map} spawn view {i} at {at:.0}"), frames, None));
    }
    // On the move, as in play: turning on the spot (90 degrees a second), then walking (6 m/s at eye height, a slow
    // turn), from the first spawn view. The views' visible sets change every frame.
    if let Some(&(at, target)) = spawns.first() {
        let ahead = (target - at).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let turn = move |t: f32| {
            let dir = Quat::from_rotation_y(t * std::f32::consts::FRAC_PI_2) * ahead;
            (at, at + dir * 50.0 + Vec3::Y * -2.5)
        };
        runs.push(time(&mut app, format!("{map} turning at {at:.0}"), frames, Some(Box::new(turn))));
        let walk = move |t: f32| {
            let dir = Quat::from_rotation_y(t * 0.15) * ahead;
            let eye = at + ahead * 6.0 * t;
            (eye, eye + dir * 50.0 + Vec3::Y * -2.5)
        };
        runs.push(time(&mut app, format!("{map} walking from {at:.0}"), frames, Some(Box::new(walk))));
    }
    println!("RPROFILE {spec}: the battle royale's stage at the end: {:?}", royale_stage(&mut app));
    for r in &runs {
        println!("{}", r.report());
        if let Some(path) = out {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(f, "{}", r.json());
            }
        }
    }
}

/// The profile itself (see the module docs).
#[test]
#[ignore = "a render profile on the real GPU: run on purpose, in release, on a quiet machine"]
fn render_profile_maps() {
    super::profile::install_span_times();
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_rprofile_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
    let maps: Vec<String> = std::env::var("VETF_RPROFILE_MAPS")
        .unwrap_or_else(|_| "extraction:br,wervik_town,showhome_v3,fjord_range".into())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let size = std::env::var("VETF_RPROFILE_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.trim().split_once('x')?;
            Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or(UVec2::new(2560, 1440));
    let frames = env_num("VETF_RPROFILE_FRAMES", 300usize);
    let views = env_num("VETF_RPROFILE_VIEWS", 2usize);
    let out = std::env::var("VETF_RPROFILE_OUT").ok();
    for map in &maps {
        profile_map(map, size, frames, views, out.as_deref());
    }
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
