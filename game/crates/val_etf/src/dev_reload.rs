//! Live reload of data files, for development and capture sessions (`design/systems/CAPTURE_MODE.md`).
//!
//! Most data under `game/assets/data` is read once (when the game starts or when a match starts). A module opts a
//! file in with one line on the `App` ([`DataReloadAppExt`]); when the file changes, the registered action runs:
//!
//! ```ignore
//! app.reload_resource_on_change("data/lighting.ron", Lighting::load);     // replace a resource
//! app.on_data_change("data/interiors.ron", |world| { /* anything */ });  // run code
//! app.respawn_level_on_change("data/new_maps/");                         // rebuild the level (capture sessions)
//! ```
//!
//! A path is relative to the asset folder with `/` separators; one ending in `/` covers every file under it.
//!
//! With the `dev-reload` cargo feature (off by default) a watcher scans the data folder a few times a second and sends
//! [`DataFileChanged`] for each changed file, F5 sends it for every opted-in file, and Bevy's asset watcher reloads
//! shaders, textures and models (`bevy/file_watcher`). Without the feature nothing watches; the registry is still
//! built (so the opt-in lines compile in every build) and capture sessions use it to re-read data between jobs
//! ([`reload_all`]).
//!
//! Rebuilding the level only happens in a capture session ([`LevelRespawn::allowed`]); in a played match a changed
//! level file is logged and shows from the next match (gameplay data is never swapped mid-match). The data a picture
//! depends on is opted in by [`picture_data`].

pub mod picture_data;
pub mod scope;
pub mod watch;

use bevy::prelude::*;
use std::sync::Arc;

/// A data file changed (or F5 asked for every opted-in file again): its path relative to the asset folder with `/`
/// separators, e.g. `data/lighting.ron`.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct DataFileChanged(pub String);

/// What happens when an opted-in file changes.
#[derive(Clone)]
pub enum OnChange {
    /// Run this (replace a resource, update materials...).
    Run(Arc<dyn Fn(&mut World) + Send + Sync>),
    /// Rebuild the level (a file read when the level is spawned). Only a capture session does it.
    RespawnLevel,
}

/// One opt-in: a file (or a folder, ending in `/`) and what to do.
#[derive(Clone)]
pub struct Reload {
    pub path: String,
    pub action: OnChange,
}

/// Every opt-in, in registration order.
#[derive(Resource, Default, Clone)]
pub struct DataReloads(pub Vec<Reload>);

impl DataReloads {
    /// The opt-ins a changed file triggers.
    pub fn matching<'a>(&'a self, changed: &'a str) -> impl Iterator<Item = &'a Reload> + 'a {
        self.0.iter().filter(move |r| path_matches(&r.path, changed))
    }

    /// Every opted-in path once (what F5 sends).
    pub fn paths(&self) -> Vec<String> {
        let mut v: Vec<String> = self.0.iter().map(|r| r.path.clone()).collect();
        v.dedup();
        v.sort();
        v.dedup();
        v
    }
}

/// Whether a registered path covers a changed file: the same file, or a folder (ending in `/`) the file is under.
/// Both are relative to the asset folder; `\` counts as `/` and case is ignored (Windows paths).
pub fn path_matches(registered: &str, changed: &str) -> bool {
    let norm = |s: &str| s.trim().replace('\\', "/").trim_start_matches("./").to_ascii_lowercase();
    let (r, c) = (norm(registered), norm(changed));
    if r.is_empty() {
        return false;
    }
    if r.ends_with('/') { c.starts_with(&r) || c == r.trim_end_matches('/') } else { r == c }
}

/// Opting a data file in (see the module docs).
pub trait DataReloadAppExt {
    /// Replace resource `R` with `load()` when `path` changes.
    fn reload_resource_on_change<R: Resource>(&mut self, path: &str, load: fn() -> R) -> &mut Self;
    /// Run `run` when `path` changes.
    fn on_data_change(&mut self, path: &str, run: impl Fn(&mut World) + Send + Sync + 'static) -> &mut Self;
    /// Rebuild the level when `path` changes (capture sessions; a played match shows it from the next match).
    fn respawn_level_on_change(&mut self, path: &str) -> &mut Self;
}

impl DataReloadAppExt for App {
    fn reload_resource_on_change<R: Resource>(&mut self, path: &str, load: fn() -> R) -> &mut Self {
        self.on_data_change(path, move |world: &mut World| world.insert_resource(load()))
    }

    fn on_data_change(&mut self, path: &str, run: impl Fn(&mut World) + Send + Sync + 'static) -> &mut Self {
        let reload = Reload { path: path.to_string(), action: OnChange::Run(Arc::new(run)) };
        self.world_mut().get_resource_or_init::<DataReloads>().0.push(reload);
        self
    }

    fn respawn_level_on_change(&mut self, path: &str) -> &mut Self {
        let reload = Reload { path: path.to_string(), action: OnChange::RespawnLevel };
        self.world_mut().get_resource_or_init::<DataReloads>().0.push(reload);
        self
    }
}

/// Whether a changed level file may rebuild the level now (`allowed`: a capture session sets it), and whether one
/// asked to (`requested`: the capture session takes it).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LevelRespawn {
    pub allowed: bool,
    pub requested: bool,
}

/// The changed files this frame (gathered from [`DataFileChanged`], run by [`run_reloads`]).
#[derive(Resource, Debug, Default)]
struct Pending(Vec<String>);

pub struct DevReloadPlugin;

impl Plugin for DevReloadPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DataFileChanged>()
            .init_resource::<DataReloads>()
            .init_resource::<LevelRespawn>()
            .init_resource::<Pending>()
            .add_systems(Last, (gather, run_reloads).chain());
        picture_data::opt_in(app);
        #[cfg(feature = "dev-reload")]
        {
            let s = crate::capture::job::CaptureSettings::load().reload;
            app.insert_resource(Watcher {
                debouncer: watch::Debouncer::new(s.debounce_s as f64),
                poll_s: s.poll_s,
                next: 0.0,
            })
            .add_systems(Update, (watch_data, reload_key));
            info!("dev reload on: data files (every {} s) and assets (Bevy's file watcher); F5 reloads all", s.poll_s);
        }
    }
}

fn gather(mut changes: MessageReader<DataFileChanged>, mut pending: ResMut<Pending>) {
    for c in changes.read() {
        if !pending.0.contains(&c.0) {
            pending.0.push(c.0.clone());
        }
    }
}

/// Runs every opt-in the changed files trigger (each action once per frame).
fn run_reloads(world: &mut World) {
    let changed = std::mem::take(&mut world.resource_mut::<Pending>().0);
    if changed.is_empty() {
        return;
    }
    let reloads = world.resource::<DataReloads>().clone();
    let mut ran: Vec<*const ()> = Vec::new();
    let mut respawn = false;
    let capture = world.resource::<LevelRespawn>().allowed;
    // a capture session puts a changed dressing (or the kit's catalog) on the level where it stands
    let mut dressing = false;
    for file in &changed {
        let what = scope::of(file);
        if let scope::Scope::MapData(map) = &what {
            vetf_sim::maps::data::invalidate(map);
        }
        // the viewer's own bookmarks: nothing on the level reads them
        let lower = file.to_ascii_lowercase().replace('\\', "/");
        if lower.ends_with("viewer_cameras.ron") {
            continue;
        }
        // a map's own lighting (docs/dev/MATERIALS.md): the lighting is read again and shows on the next frame
        if lower.starts_with("maps/") && lower.ends_with("/lighting.ron") {
            world.insert_resource(vetf_art::lighting::Lighting::load());
            info!("dev reload: {file} changed, the lighting is read again");
            continue;
        }
        if capture && matches!(what, scope::Scope::Dressing(_) | scope::Scope::Kit) {
            dressing = true;
            info!("dev reload: {file} changed, the layer is put on again");
            continue;
        }
        let mut any = false;
        for r in reloads.matching(file) {
            any = true;
            match &r.action {
                OnChange::Run(f) => {
                    let id = Arc::as_ptr(f) as *const ();
                    if !ran.contains(&id) {
                        ran.push(id);
                        f(world);
                    }
                }
                OnChange::RespawnLevel => respawn = true,
            }
        }
        if any {
            info!("dev reload: {file} reloaded");
        }
    }
    if dressing && !respawn {
        match crate::build_layer::reload_dressing(world) {
            Ok(true) => {}
            // no level with a layer on screen: the next level reads the files itself
            Ok(false) => {}
            Err(e) => {
                error!("dev reload: the dressing does not go on ({e}); the level is rebuilt");
                respawn = true;
            }
        }
    }
    if respawn {
        let mut r = world.resource_mut::<LevelRespawn>();
        if r.allowed {
            r.requested = true;
        } else {
            info!("dev reload: a level file changed; it shows from the next match");
        }
    }
}

/// Every opt-in's action once, now (a capture job that asks for fresh data). Returns whether a level file is opted in
/// (the caller rebuilds the level anyway).
pub fn reload_all(world: &mut World) {
    let reloads = world.get_resource::<DataReloads>().cloned().unwrap_or_default();
    let mut ran: Vec<*const ()> = Vec::new();
    for r in &reloads.0 {
        if let OnChange::Run(f) = &r.action {
            let id = Arc::as_ptr(f) as *const ();
            if !ran.contains(&id) {
                ran.push(id);
                f(world);
            }
        }
    }
}

#[cfg(feature = "dev-reload")]
#[derive(Resource)]
struct Watcher {
    debouncer: watch::Debouncer,
    poll_s: f32,
    next: f64,
}

/// Scans the data folder every `poll_s` and reports what changed.
#[cfg(feature = "dev-reload")]
fn watch_data(time: Option<Res<Time<Real>>>, mut watcher: ResMut<Watcher>, mut out: MessageWriter<DataFileChanged>) {
    let Some(time) = time else { return };
    let now = time.elapsed_secs_f64();
    if now < watcher.next {
        return;
    }
    watcher.next = now + watcher.poll_s.max(0.05) as f64;
    let files = watch::snapshot(crate::config::assets_root());
    for path in watcher.debouncer.step(now, files) {
        info!("dev reload: {path} changed");
        out.write(DataFileChanged(path));
    }
}

/// F5: every opted-in file again.
#[cfg(feature = "dev-reload")]
fn reload_key(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    reloads: Res<DataReloads>,
    mut out: MessageWriter<DataFileChanged>,
) {
    if keys.is_some_and(|k| k.just_pressed(KeyCode::F5)) {
        info!("dev reload: F5, reloading every opted-in data file");
        for p in reloads.paths() {
            out.write(DataFileChanged(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::watch::{Debouncer, Stamp, watched};
    use super::*;
    use std::time::{Duration, SystemTime};

    fn stamp(secs: u64, len: u64) -> Stamp {
        Stamp { modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(secs)), len }
    }

    #[test]
    fn only_data_ron_files_are_watched() {
        assert!(watched("data/lighting.ron"));
        assert!(watched("data/new_maps/rimewell.ron"));
        assert!(watched("data\\capture\\harbour_yard.ron"));
        assert!(!watched("shaders/cel.wgsl"), "shaders are Bevy's asset watcher's");
        assert!(!watched("data/lighting.ron~"));
        assert!(!watched("data/.lighting.ron.swp"));
        assert!(!watched("data/lighting.ron.tmp"));
        assert!(!watched("data/~lighting.ron"));
        // the builder's layer files (DIRECTION_LOG 55)
        assert!(watched("maps/harbour_yard/placements.ron"));
        assert!(watched("maps/harbour_yard/placements.proposal.ron"));
        assert!(watched("maps\\showhome_v3\\placements.editor.ron"));
        assert!(!watched("maps/harbour_yard/loot.ron"));
        assert!(!watched("maps/harbour_yard/placements.ron.tmp"));
        assert!(!watched("maps/placements.ron"));
        assert!(!watched("data/notes.txt"));
        assert!(!watched("maps/data/x.ron"));
    }

    #[test]
    fn a_change_is_reported_once_after_it_settles() {
        let mut d = Debouncer::new(0.3);
        let a = |s| vec![("data/a.ron".to_string(), s)];
        assert!(d.step(0.0, a(stamp(1, 10))).is_empty(), "the first scan only learns");
        assert!(d.step(0.5, a(stamp(1, 10))).is_empty(), "nothing changed");
        // an editor writes in two steps
        assert!(d.step(1.0, a(stamp(2, 5))).is_empty(), "too fresh");
        assert!(d.step(1.1, a(stamp(2, 12))).is_empty(), "still being written");
        assert!(d.step(1.3, a(stamp(2, 12))).is_empty(), "0.2 s since the last write");
        assert_eq!(d.step(1.45, a(stamp(2, 12))), vec!["data/a.ron".to_string()], "settled");
        assert!(d.step(2.0, a(stamp(2, 12))).is_empty(), "reported once");
    }

    #[test]
    fn new_files_count_deleted_ones_are_forgotten_and_zero_debounce_is_immediate() {
        let mut d = Debouncer::new(0.0);
        d.step(0.0, vec![("data/a.ron".to_string(), stamp(1, 1))]);
        let both = vec![("data/a.ron".to_string(), stamp(1, 1)), ("data/b.ron".to_string(), stamp(1, 1))];
        assert_eq!(d.step(0.1, both), vec!["data/b.ron".to_string()]);
        assert!(d.step(0.2, vec![("data/b.ron".to_string(), stamp(1, 1))]).is_empty(), "a deletion is no change");
        assert_eq!(d.step(0.3, vec![("data/a.ron".to_string(), stamp(1, 1))]).len(), 1, "back again: new");
        // a write that goes back to the old stamp before it settles reports nothing
        let mut d = Debouncer::new(1.0);
        d.step(0.0, vec![("data/a.ron".to_string(), stamp(1, 1))]);
        assert!(d.step(0.1, vec![("data/a.ron".to_string(), stamp(2, 1))]).is_empty());
        assert!(d.step(0.2, vec![("data/a.ron".to_string(), stamp(1, 1))]).is_empty());
        assert!(d.step(5.0, vec![("data/a.ron".to_string(), stamp(1, 1))]).is_empty());
    }

    #[test]
    fn registered_paths_match_files_and_folders() {
        assert!(path_matches("data/lighting.ron", "data/lighting.ron"));
        assert!(path_matches("data/lighting.ron", "DATA\\Lighting.ron"));
        assert!(!path_matches("data/lighting.ron", "data/lighting.ron.bak"));
        assert!(path_matches("data/new_maps/", "data/new_maps/rimewell.ron"));
        assert!(!path_matches("data/new_maps/", "data/new_maps.ron"));
        assert!(!path_matches("", "data/a.ron"));
    }

    #[derive(Resource, Debug, PartialEq)]
    struct Probe(u32);

    #[test]
    fn opted_in_files_run_their_action_and_level_files_only_rebuild_in_capture() {
        let mut app = App::new();
        app.add_message::<DataFileChanged>()
            .init_resource::<DataReloads>()
            .init_resource::<LevelRespawn>()
            .init_resource::<Pending>()
            .add_systems(Last, (gather, run_reloads).chain());
        app.insert_resource(Probe(0));
        app.on_data_change("data/a.ron", |w: &mut World| w.resource_mut::<Probe>().0 += 1);
        app.respawn_level_on_change("data/maps/");
        app.reload_resource_on_change("data/b.ron", || Probe(100));
        assert_eq!(app.world().resource::<DataReloads>().paths(), vec!["data/a.ron", "data/b.ron", "data/maps/"]);

        app.world_mut().write_message(DataFileChanged("data/a.ron".into()));
        app.world_mut().write_message(DataFileChanged("data/a.ron".into()));
        app.update();
        assert_eq!(app.world().resource::<Probe>().0, 1, "once per frame");
        app.world_mut().write_message(DataFileChanged("data/maps/x.ron".into()));
        app.update();
        assert!(!app.world().resource::<LevelRespawn>().requested, "a played match never rebuilds");
        app.world_mut().resource_mut::<LevelRespawn>().allowed = true;
        app.world_mut().write_message(DataFileChanged("data/maps/x.ron".into()));
        app.update();
        assert!(app.world().resource::<LevelRespawn>().requested);
        app.world_mut().write_message(DataFileChanged("data/b.ron".into()));
        app.update();
        assert_eq!(app.world().resource::<Probe>().0, 100, "a resource reloads");
        reload_all(app.world_mut());
        assert_eq!(app.world().resource::<Probe>().0, 100, "every action once: the last one wins");
    }
}
