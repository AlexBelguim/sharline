//! The headless launcher: an iroh endpoint that finds the other launchers of the same release, serves the
//! release to them, learns about new releases from them, and installs releases. The GUI only reads
//! [`Snapshot`]s and calls the methods here; the integration tests drive several cores without a GUI.
//!
//! Discovery: every launcher dials the bootstrap peers (the publisher's endpoint id, built in) and the peers it
//! met before (`peers.json`), and pings each connected peer every few seconds. A ping carries the launcher's
//! status and its known peers (peer exchange), so meeting one launcher of the swarm is enough to meet all of
//! them, and the cache lets a launcher find friends again when the publisher is offline.

use crate::download::{self, FetchOptions, Progress, Swarm};
use crate::embedded;
use crate::gamedir;
use crate::install::{Assembly, Store, place_downloads, plan_delta};
use crate::manifest::{
    FileEntry, LauncherBlob, MANIFEST_FORMAT, Manifest, VerifiedManifest, hash_file, safe_rel_path, sign, verify_dir,
};
use crate::proto::{ALPN, Downloading, Envelope, Hello, Request, Response, read_frame, swarm_id, write_frame};
use crate::rates::{self, RateMeter};
use crate::settings::{Paths, Settings};
use crate::stage;
use crate::version::Version;
use anyhow::{Context, Result, anyhow, bail, ensure};
use iroh::endpoint::{Connection, presets};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, EndpointId, PublicKey, SecretKey, TransportAddr};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

/// The oldest launcher that understands the releases this launcher publishes. Raise it when the manifest
/// or install rules change in a way older launchers would get wrong.
pub const MIN_LAUNCHER_FOR_RELEASES: &str = "1.0.0";
const MAX_PEERS: usize = 64;
const LOG_LINES: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkMode {
    /// The real thing: n0 relays and address lookup, NAT traversal (same as the game).
    Internet,
    /// Loopback only, no relays or lookups (tests).
    Localhost,
}

#[derive(Clone, Debug)]
pub struct Timing {
    pub tick: Duration,
    pub dial_timeout: Duration,
    pub fetch: FetchOptions,
}

impl Default for Timing {
    fn default() -> Self {
        Self { tick: Duration::from_secs(3), dial_timeout: Duration::from_secs(20), fetch: FetchOptions::default() }
    }
}

pub struct CoreConfig {
    pub paths: Paths,
    pub identity: SecretKey,
    pub release_pubkey: PublicKey,
    /// Present only on the publisher's PC.
    pub release_secret: Option<SecretKey>,
    pub bootstrap: Vec<EndpointAddr>,
    pub network: NetworkMode,
    /// The running launcher exe (served to others; replaced by self-update). `None` in tests.
    pub own_exe: Option<PathBuf>,
    pub timing: Timing,
}

/// What the launcher is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Idle,
    Downloading(String),
    Installing(String),
    Publishing(String),
    /// Moving the game to another folder ([`Core::set_game_dir`]); PLAY waits for it.
    Moving(String),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelfUpdate {
    None,
    Downloading(String),
    /// The new launcher is in place; it runs from the next start.
    Ready(String),
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub git_commit: String,
    pub created_unix: u64,
    pub size: u64,
    pub files: usize,
}

impl ReleaseInfo {
    fn of(m: &VerifiedManifest) -> Self {
        Self {
            version: m.version.to_string(),
            notes: m.manifest.notes.clone(),
            git_commit: m.manifest.git_commit.clone(),
            created_unix: m.manifest.created_unix,
            size: m.total_size(),
            files: m.manifest.files.len(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProgressView {
    pub version: String,
    pub done: u64,
    pub total: u64,
    pub files_done: u64,
    pub files_total: u64,
    /// Peers sending to us right now.
    pub sources: usize,
    /// Smoothed download rate (bytes/s).
    pub bytes_per_sec: f64,
    pub eta: Option<Duration>,
}

/// Swarm traffic, smoothed over [`rates::WINDOW`].
#[derive(Clone, Debug, Default)]
pub struct Traffic {
    pub down_rate: f64,
    pub up_rate: f64,
    /// Bytes downloaded and uploaded this session.
    pub downloaded: u64,
    pub uploaded: u64,
    /// The release seeds and peers are counted for: the one downloading, else the newest known.
    pub target: Option<String>,
    /// Connected launchers that have the whole target release.
    pub seeds: usize,
    /// Connected launchers still downloading it.
    pub peers: usize,
    /// Connected launchers in all.
    pub online: usize,
}

#[derive(Clone, Debug)]
pub struct PeerView {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub current: Option<String>,
    pub has: Option<String>,
    pub downloading: Option<Downloading>,
    pub sharing: bool,
    pub publisher: bool,
    pub last_seen_unix: u64,
    /// Bytes from and to this peer this session, and the smoothed rates.
    pub received: u64,
    pub sent: u64,
    pub down_rate: f64,
    pub up_rate: f64,
    /// How much of the target release it has (1.0 = seed), if known.
    pub progress: Option<f32>,
}

/// Everything the UI shows, copied out in one go.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub id: String,
    pub publisher: bool,
    pub current: Option<ReleaseInfo>,
    pub previous: Option<String>,
    pub installed: Vec<String>,
    pub latest: Option<ReleaseInfo>,
    pub update_available: bool,
    pub launcher_too_old: bool,
    pub job: Job,
    pub progress: Option<ProgressView>,
    pub traffic: Traffic,
    pub peers: Vec<PeerView>,
    pub log: Vec<String>,
    pub settings: Settings,
    pub self_update: SelfUpdate,
    /// Where the game is kept ([`Core::set_game_dir`]).
    pub game_dir: PathBuf,
    /// Every release's notes this launcher knows (its manifests and the histories they carry), newest first.
    pub news: Vec<crate::manifest::ReleaseNote>,
}

/// The result of an install.
#[derive(Debug, Clone)]
pub struct UpdateReport {
    pub version: Version,
    pub reused_files: usize,
    pub fetched_files: usize,
    /// Bytes that came over the network, per peer.
    pub from_peers: HashMap<EndpointId, u64>,
}

impl UpdateReport {
    pub fn fetched_bytes(&self) -> u64 {
        self.from_peers.values().sum()
    }
}

/// What the publisher hands over for a release (the GUI builds the game first; tests use fake files).
#[derive(Debug, Clone)]
pub struct PublishRequest {
    pub version: String,
    pub notes: String,
    pub git_commit: String,
    pub game_exe: PathBuf,
    pub assets_dir: PathBuf,
    /// The launcher built from the same repo, shipped for self-update (checked for the right release key).
    pub launcher_exe: Option<PathBuf>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct CachedPeer {
    addr: EndpointAddr,
    name: String,
    last_seen: u64,
}

struct Peer {
    addr: EndpointAddr,
    conn: Option<Connection>,
    hello: Option<Hello>,
    last_seen: u64,
    fails: u32,
    next_dial: Instant,
    dialing: bool,
    pinging: bool,
    received: u64,
    sent: u64,
    down: RateMeter,
    up: RateMeter,
}

impl Peer {
    fn new(addr: EndpointAddr, last_seen: u64) -> Self {
        Self {
            addr,
            conn: None,
            hello: None,
            last_seen,
            fails: 0,
            next_dial: Instant::now(),
            dialing: false,
            pinging: false,
            received: 0,
            sent: 0,
            down: RateMeter::default(),
            up: RateMeter::default(),
        }
    }

    fn live_conn(&self) -> Option<&Connection> {
        self.conn.as_ref().filter(|c| c.close_reason().is_none())
    }
}

struct State {
    job: Job,
    log: VecDeque<String>,
    downloading: Option<(String, Arc<Progress>)>,
    down_meter: RateMeter,
    up_meter: RateMeter,
    self_update: SelfUpdate,
    failed_auto: Option<(Version, Instant)>,
}

struct Inner {
    cfg: CoreConfig,
    rt: tokio::runtime::Handle,
    /// The game's folder (swapped by [`Core::set_game_dir`]).
    store: RwLock<Store>,
    swarm: String,
    endpoint: Endpoint,
    router: Mutex<Option<Router>>,
    state: Mutex<State>,
    peers: Mutex<HashMap<EndpointId, Peer>>,
    manifests: Mutex<BTreeMap<Version, VerifiedManifest>>,
    /// Files this launcher can serve, by hash.
    index: RwLock<HashMap<String, PathBuf>>,
    settings: Mutex<Settings>,
    busy: tokio::sync::Mutex<()>,
    fetching_manifests: Mutex<HashSet<String>>,
    own_exe_hash: Option<String>,
    downloaded: AtomicU64,
    uploaded: AtomicU64,
    cancel: Arc<AtomicBool>,
    shutdown: tokio::sync::watch::Sender<bool>,
    log_file: Mutex<Option<std::fs::File>>,
    /// "Delete my data" ran: nothing more is written to the data folder (settings, peers, log).
    no_save: AtomicBool,
}

/// The launcher core. Cheap to clone; all clones share one endpoint.
#[derive(Clone)]
pub struct Core {
    inner: Arc<Inner>,
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

async fn bind_endpoint(cfg: &CoreConfig) -> Result<Endpoint> {
    let ep = match cfg.network {
        NetworkMode::Internet => {
            let mut b = Endpoint::builder(presets::N0).secret_key(cfg.identity.clone()).alpns(vec![ALPN.to_vec()]);
            // The same diagnostic overrides as the game's iroh transport.
            if let Ok(url) = std::env::var("VETF_IROH_RELAY_URL") {
                b = b.relay_mode(iroh::RelayMode::Custom(iroh::RelayMap::try_from_iter([url.as_str()])?));
            }
            b.bind().await?
        }
        NetworkMode::Localhost => {
            Endpoint::builder(presets::Minimal)
                .secret_key(cfg.identity.clone())
                .alpns(vec![ALPN.to_vec()])
                .clear_ip_transports()
                .bind_addr("127.0.0.1:0")?
                .bind()
                .await?
        }
    };
    Ok(ep)
}

impl Core {
    /// Start the core: bind the endpoint, load the install folder and the peer cache, begin meeting peers.
    pub async fn start(cfg: CoreConfig) -> Result<Core> {
        std::fs::create_dir_all(&cfg.paths.data_dir)?;
        std::fs::create_dir_all(&cfg.paths.install_dir)?;
        if let Some(secret) = &cfg.release_secret {
            ensure!(
                secret.public() == cfg.release_pubkey,
                "the release key on this PC does not match the public key the launcher uses"
            );
        }
        let endpoint = bind_endpoint(&cfg).await.context("starting the network")?;
        let settings = Settings::load(&cfg.paths.settings_file());
        let store = RwLock::new(Store::new(cfg.paths.game_dir(&settings)));
        let own_exe_hash = match &cfg.own_exe {
            Some(exe) => {
                let exe = exe.clone();
                tokio::task::spawn_blocking(move || hash_file(&exe).ok().map(|(h, _)| h)).await?
            }
            None => None,
        };
        let log_file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(cfg.paths.log_file())
            .ok()
            .filter(|f| f.metadata().map(|m| m.len() < 2_000_000).unwrap_or(true))
            .or_else(|| std::fs::File::create(cfg.paths.log_file()).ok());
        let (shutdown, _) = tokio::sync::watch::channel(false);
        let inner = Arc::new(Inner {
            rt: tokio::runtime::Handle::current(),
            swarm: swarm_id(&cfg.release_pubkey),
            store,
            endpoint: endpoint.clone(),
            router: Mutex::new(None),
            state: Mutex::new(State {
                job: Job::Idle,
                log: VecDeque::new(),
                downloading: None,
                down_meter: RateMeter::default(),
                up_meter: RateMeter::default(),
                self_update: SelfUpdate::None,
                failed_auto: None,
            }),
            peers: Mutex::new(HashMap::new()),
            manifests: Mutex::new(BTreeMap::new()),
            index: RwLock::new(HashMap::new()),
            settings: Mutex::new(settings),
            busy: tokio::sync::Mutex::new(()),
            fetching_manifests: Mutex::new(HashSet::new()),
            own_exe_hash,
            downloaded: AtomicU64::new(0),
            uploaded: AtomicU64::new(0),
            cancel: Arc::new(AtomicBool::new(false)),
            shutdown,
            log_file: Mutex::new(log_file),
            no_save: AtomicBool::new(false),
            cfg,
        });
        let router = Router::builder(endpoint).accept(ALPN, Handler(Arc::downgrade(&inner))).spawn();
        *lock(&inner.router) = Some(router);

        inner.log(format!(
            "Launcher {} started as {} ({}).",
            embedded::this_launcher().version,
            inner.endpoint.id().fmt_short(),
            if inner.is_publisher() { "publisher" } else { "player" }
        ));
        inner.load_installed().await;
        inner.load_peer_cache();
        inner.consider_self_update();
        let core = Core { inner: inner.clone() };
        tokio::spawn(rate_loop(inner.clone()));
        tokio::spawn(peer_loop(inner));
        Ok(core)
    }

    pub fn id(&self) -> EndpointId {
        self.inner.endpoint.id()
    }

    /// This launcher's address (with loopback addresses in localhost mode).
    pub fn addr(&self) -> EndpointAddr {
        self.inner.self_addr()
    }

    /// The game's folder.
    pub fn store(&self) -> Store {
        self.inner.store()
    }

    pub fn is_publisher(&self) -> bool {
        self.inner.is_publisher()
    }

    pub fn snapshot(&self) -> Snapshot {
        self.inner.snapshot()
    }

    pub fn log(&self, line: impl Into<String>) {
        self.inner.log(line.into());
    }

    pub fn settings(&self) -> Settings {
        lock(&self.inner.settings).clone()
    }

    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) {
        let before = self.settings();
        let after = {
            let mut s = lock(&self.inner.settings);
            f(&mut s);
            s.clone()
        };
        if after != before {
            if self.inner.no_save.load(Ordering::Relaxed) {
                // Deleted data stays deleted until the launcher starts again.
            } else if let Err(e) = after.save(&self.inner.cfg.paths.settings_file()) {
                self.inner.log(format!("Could not save settings: {e}"));
            }
            let confirmed = after.game_dir_confirmed && !before.game_dir_confirmed;
            if (after.auto_update && !before.auto_update) || confirmed {
                self.inner.consider_auto_update();
            }
        }
    }

    /// The newest verified release known to this launcher.
    pub fn latest(&self) -> Option<VerifiedManifest> {
        self.inner.latest()
    }

    /// Install the newest known release (the UPDATE button). Clears a rollback pin, and is the player's go-ahead
    /// for the game's folder too.
    pub async fn update_to_latest(&self) -> Result<UpdateReport> {
        self.update_settings(|s| {
            s.pinned = false;
            s.game_dir_confirmed = true;
        });
        let target = self.latest().ok_or_else(|| anyhow!("no release is known yet (no peers seen)"))?;
        self.inner.clone().install(target, false).await
    }

    /// Install a release this launcher knows (a manifest it verified). Older than the current version only
    /// with `explicit` (the player picked it).
    pub async fn install_known(&self, v: &Version, explicit: bool) -> Result<UpdateReport> {
        let target = lock(&self.inner.manifests).get(v).cloned().ok_or_else(|| anyhow!("release {v} is not known"))?;
        self.inner.clone().install(target, explicit).await
    }

    /// Bytes downloaded from a peer during this session.
    pub fn received_from(&self, id: EndpointId) -> u64 {
        lock(&self.inner.peers).get(&id).map_or(0, |p| p.received)
    }

    /// Start [`Self::update_to_latest`] in the background (for the GUI).
    pub fn spawn_update(&self) {
        let core = self.clone();
        self.inner.rt.spawn(async move {
            if let Err(e) = core.update_to_latest().await {
                core.inner.fail(format!("Update failed: {e:#}"));
            }
        });
    }

    /// Keep the game in `to` from now on (DIRECTION_LOG 44: INSTALL's dialog, PLAY's folder card, This PC > MOVE;
    /// the first download still waits for [`Settings::game_dir_confirmed`]). The game files here move along ([`gamedir::move_game`]: a rename on the
    /// same drive, else a copy, the switch, and then the old copy is deleted). A folder that already holds a
    /// SHARD/LINE game is used as it is, and the copy here stays. Refused while a download or install runs.
    pub async fn set_game_dir(&self, to: PathBuf) -> Result<()> {
        let inner = self.inner.clone();
        let _busy = inner
            .busy
            .try_lock()
            .map_err(|_| anyhow!("the launcher is busy; try again when the download is done (or cancel it)"))?;
        let from = inner.store().root().to_path_buf();
        if gamedir::same_folder(&from, &to) {
            return Ok(());
        }
        if let Some(why) = gamedir::refuse(&from, &to) {
            bail!(why);
        }
        let adopt = gamedir::inspect(&to) == gamedir::Found::Game;
        let moved = if adopt {
            None
        } else {
            inner.set_job(Job::Moving("Moving the game".into()));
            let (f, t, me) = (from.clone(), to.clone(), inner.clone());
            let result = tokio::task::spawn_blocking(move || {
                let mut shown = 0u64;
                gamedir::move_game(&f, &t, &mut |done, total| {
                    if done >= shown + (64 << 20) || done == total {
                        shown = done;
                        let line =
                            format!("Moving the game: {} of {}", rates::format_bytes(done), rates::format_bytes(total));
                        me.set_job(Job::Moving(line));
                    }
                })
            })
            .await;
            match result {
                Ok(Ok(m)) => Some(m),
                Ok(Err(e)) => {
                    inner.set_job(Job::Idle);
                    return Err(e.context("the game stays where it is"));
                }
                Err(e) => {
                    inner.set_job(Job::Idle);
                    bail!("moving the game stopped: {e}");
                }
            }
        };
        *inner.store.write().unwrap_or_else(|e| e.into_inner()) = Store::new(&to);
        // The install folder is the default, not a choice to remember.
        let chosen = (!gamedir::same_folder(&to, &inner.cfg.paths.install_dir)).then(|| to.clone());
        self.update_settings(|s| s.game_dir = chosen);
        match moved {
            Some(m) => {
                let (bytes, old) = (m.bytes, from.clone());
                let left =
                    tokio::task::spawn_blocking(move || gamedir::remove_sources(&m, &old)).await.unwrap_or_default();
                for l in left {
                    inner.log(l);
                }
                inner.log(format!("Moved the game ({}) to {}.", rates::format_bytes(bytes), to.display()));
            }
            None => {
                inner.log(format!("Using the game already in {} (the copy in {} stays).", to.display(), from.display()))
            }
        }
        inner.load_installed().await;
        inner.set_job(Job::Idle);
        Ok(())
    }

    /// Stop a running download (it resumes on the next update).
    pub fn cancel(&self) {
        self.inner.cancel.store(true, Ordering::Relaxed);
    }

    /// Go back to the previous version on disk (explicit, so allowed although it is older). Pins it:
    /// automatic updates wait until the player presses UPDATE.
    pub async fn rollback(&self) -> Result<Version> {
        let _busy = self.inner.busy.try_lock().map_err(|_| anyhow!("busy, try again when the update is done"))?;
        let v = self.inner.store().rollback()?;
        self.update_settings(|s| s.pinned = true);
        self.inner.log(format!("Rolled back to {v}. Automatic updates are paused until you press UPDATE."));
        Ok(v)
    }

    /// Start the current version of the game, with its folder as working directory.
    pub fn play(&self) -> Result<std::process::Child> {
        let store = self.inner.store();
        let v = store.current().ok_or_else(|| anyhow!("the game is not installed yet"))?;
        let m = store.read_manifest(&v, &self.inner.cfg.release_pubkey)?;
        let dir = store.version_dir(&v);
        let rel = safe_rel_path(&m.manifest.exe).ok_or_else(|| anyhow!("bad exe path"))?;
        let exe = dir.join(rel);
        ensure!(exe.is_file(), "{} is missing; press UPDATE to repair", exe.display());
        let mut cmd = std::process::Command::new(&exe);
        cmd.current_dir(&dir).stdin(std::process::Stdio::null());
        if dir.join("assets").join("data").join("rules.ron").is_file() {
            cmd.env("VETF_ASSETS", dir.join("assets"));
        }
        // The game's version line shows this release (releases from before `version.txt` too).
        cmd.env(stage::VERSION_ENV, v.as_str());
        // A `--profile` launcher keeps its own game config (account, friends, settings), like a second PC.
        if let Some(dir) = &self.inner.cfg.paths.game_config {
            cmd.env("VETF_CONFIG_DIR", dir);
        }
        // The game's console output goes to game.log (handy for crash reports) instead of a console window.
        if let Ok(log) = std::fs::File::create(store.root().join("game.log"))
            && let Ok(err) = log.try_clone()
        {
            cmd.stdout(log).stderr(err);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
        }
        let child = cmd.spawn().with_context(|| format!("starting {}", exe.display()))?;
        self.inner.log(format!("Started the game ({v})."));
        Ok(child)
    }

    /// Publisher: stage, hash, sign and commit a release, then seed it.
    pub async fn publish(&self, req: PublishRequest) -> Result<VerifiedManifest> {
        self.inner.clone().publish(req).await
    }

    /// "Delete my data": from now on nothing is written to the launcher's data folder (settings, the peer cache,
    /// the log file is closed), so the wipe that follows stays complete until the launcher closes.
    pub fn forget_local_data(&self) {
        self.inner.no_save.store(true, Ordering::Relaxed);
        *lock(&self.inner.log_file) = None;
    }

    /// The game's config folder for this launcher (a `--profile` has its own).
    pub fn game_config_dir(&self) -> PathBuf {
        self.inner.cfg.paths.game_config_dir()
    }

    /// The internet endpoint (for the account beacon's TLS and DNS setup).
    pub fn endpoint(&self) -> &Endpoint {
        &self.inner.endpoint
    }

    pub fn network(&self) -> NetworkMode {
        self.inner.cfg.network
    }

    /// Stop the network (sends close frames so peers notice at once) and save the peer cache.
    pub async fn shutdown(&self) {
        let _ = self.inner.shutdown.send(true);
        self.inner.cancel.store(true, Ordering::Relaxed);
        self.inner.save_peer_cache();
        let router = lock(&self.inner.router).take();
        if let Some(router) = router {
            let _ = router.shutdown().await;
        }
        self.inner.endpoint.close().await;
    }

    /// Whether a peer with this id is connected right now.
    pub fn is_connected(&self, id: EndpointId) -> bool {
        lock(&self.inner.peers).get(&id).is_some_and(|p| p.live_conn().is_some() && p.hello.is_some())
    }
}

impl Inner {
    fn store(&self) -> Store {
        self.store.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn is_publisher(&self) -> bool {
        self.cfg.release_secret.is_some()
    }

    fn log(&self, line: String) {
        let stamp = {
            let s = now_unix() % 86_400;
            format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
        };
        let line = format!("[{stamp} UTC] {line}");
        if let Some(f) = lock(&self.log_file).as_mut() {
            use std::io::Write;
            let _ = writeln!(f, "{line}");
        }
        let mut st = lock(&self.state);
        st.log.push_back(line);
        while st.log.len() > LOG_LINES {
            st.log.pop_front();
        }
    }

    fn set_job(&self, job: Job) {
        lock(&self.state).job = job;
    }

    /// Report a failed task. While another task is running, only log it (the job line is that task's).
    fn fail(&self, msg: String) {
        self.log(msg.clone());
        let mut st = lock(&self.state);
        if !matches!(st.job, Job::Downloading(_) | Job::Installing(_) | Job::Publishing(_) | Job::Moving(_)) {
            st.job = Job::Failed(msg);
        }
    }

    fn self_addr(&self) -> EndpointAddr {
        match self.cfg.network {
            NetworkMode::Internet => self.endpoint.addr(),
            NetworkMode::Localhost => EndpointAddr::from_parts(
                self.endpoint.id(),
                self.endpoint.bound_sockets().into_iter().map(TransportAddr::Ip),
            ),
        }
    }

    fn latest(&self) -> Option<VerifiedManifest> {
        lock(&self.manifests).values().next_back().cloned()
    }

    fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    fn hello(&self) -> Hello {
        let installed = self.store().installed();
        let downloading = lock(&self.state).downloading.as_ref().map(|(v, p)| Downloading {
            version: v.clone(),
            done: p.done.load(Ordering::Relaxed),
            total: p.total.load(Ordering::Relaxed),
        });
        Hello {
            launcher_version: embedded::this_launcher().version,
            name: self.settings().name,
            addr: self.self_addr(),
            has: installed.last().map(Version::to_string),
            knows: self.latest().map(|m| m.version.to_string()),
            current: self.store().current().map(|v| v.to_string()),
            downloading,
            sharing: self.settings().keep_sharing,
            publisher: self.is_publisher(),
        }
    }

    /// Read the installed versions' manifests (the newest becomes "latest" until peers know better) and
    /// build the serving index.
    async fn load_installed(self: &Arc<Self>) {
        let store = self.store();
        let key = self.cfg.release_pubkey;
        let found = tokio::task::spawn_blocking(move || {
            store.installed().iter().filter_map(|v| store.read_manifest(v, &key).ok()).collect::<Vec<_>>()
        })
        .await
        .unwrap_or_default();
        for m in found {
            lock(&self.manifests).insert(m.version.clone(), m);
        }
        for p in self.store().cleanup(None) {
            self.log(p);
        }
        self.refresh_index().await;
        let current = self.store().current();
        self.log(match current {
            Some(v) => format!("Installed: {v}."),
            None => "The game is not installed yet.".to_string(),
        });
    }

    async fn refresh_index(&self) {
        let store = self.store();
        let key = self.cfg.release_pubkey;
        let own = self.cfg.own_exe.clone().zip(self.own_exe_hash.clone());
        let index = tokio::task::spawn_blocking(move || build_index(&store, &key, own)).await.unwrap_or_default();
        *self.index.write().unwrap_or_else(|e| e.into_inner()) = index;
    }

    // ----- peers -------------------------------------------------------------------------------------

    fn load_peer_cache(&self) {
        let mut peers = lock(&self.peers);
        let me = self.endpoint.id();
        for addr in &self.cfg.bootstrap {
            if addr.id != me {
                peers.entry(addr.id).or_insert_with(|| Peer::new(addr.clone(), 0));
            }
        }
        let cached: Vec<CachedPeer> = std::fs::read_to_string(self.cfg.paths.peers_file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let n = cached.len();
        for c in cached {
            if c.addr.id == me || peers.len() >= MAX_PEERS {
                continue;
            }
            let p = peers.entry(c.addr.id).or_insert_with(|| Peer::new(c.addr.clone(), c.last_seen));
            if p.addr.is_empty() {
                p.addr = c.addr;
            }
            p.last_seen = p.last_seen.max(c.last_seen);
        }
        drop(peers);
        if n > 0 {
            self.log(format!("Remembered {n} launchers from earlier sessions."));
        }
    }

    fn save_peer_cache(&self) {
        if self.no_save.load(Ordering::Relaxed) {
            return;
        }
        let mut list: Vec<CachedPeer> = lock(&self.peers)
            .values()
            .filter(|p| p.last_seen > 0)
            .map(|p| CachedPeer {
                addr: p.addr.clone(),
                name: p.hello.as_ref().map(|h| h.name.clone()).unwrap_or_default(),
                last_seen: p.last_seen,
            })
            .collect();
        list.sort_by_key(|p| std::cmp::Reverse(p.last_seen));
        list.truncate(32);
        if let Ok(text) = serde_json::to_string_pretty(&list) {
            let _ = crate::settings::write_atomic(&self.cfg.paths.peers_file(), text.as_bytes());
        }
    }

    /// Adopt a connection for a peer if it has no live one (incoming or outgoing, whichever came first).
    fn adopt(&self, id: EndpointId, conn: &Connection) -> bool {
        let mut peers = lock(&self.peers);
        if !peers.contains_key(&id) && peers.len() >= MAX_PEERS {
            return false;
        }
        let p = peers.entry(id).or_insert_with(|| Peer::new(EndpointAddr::new(id), 0));
        if p.live_conn().is_none() {
            p.conn = Some(conn.clone());
            p.fails = 0;
            return true;
        }
        false
    }

    fn on_hello(self: &Arc<Self>, from: EndpointId, hello: Hello) {
        let knows = hello.knows.clone();
        {
            let mut peers = lock(&self.peers);
            let Some(p) = peers.get_mut(&from) else { return };
            // Only trust an address for the peer it came from.
            if hello.addr.id == from && !hello.addr.is_empty() {
                p.addr = hello.addr.clone();
            }
            p.last_seen = now_unix();
            p.hello = Some(hello);
        }
        if let Some(v) = knows.as_deref().and_then(Version::parse) {
            let newer = self.latest().is_none_or(|m| v > m.version);
            if newer && lock(&self.fetching_manifests).insert(v.to_string()) {
                self.rt.spawn(fetch_manifest(self.clone(), from, v));
            }
        }
    }

    fn merge_peers(&self, list: Vec<EndpointAddr>) {
        let me = self.endpoint.id();
        let mut peers = lock(&self.peers);
        for addr in list.into_iter().take(MAX_PEERS) {
            if addr.id == me || peers.len() >= MAX_PEERS {
                continue;
            }
            let p = peers.entry(addr.id).or_insert_with(|| Peer::new(addr.clone(), 0));
            if p.addr.is_empty() {
                p.addr = addr;
            }
        }
    }

    /// Peers worth telling others about: ones we actually talked to recently.
    fn shareable_peers(&self, except: EndpointId) -> Vec<EndpointAddr> {
        let cutoff = now_unix().saturating_sub(24 * 3600);
        lock(&self.peers)
            .iter()
            .filter(|(id, p)| **id != except && p.hello.is_some() && p.last_seen >= cutoff && !p.addr.is_empty())
            .map(|(_, p)| p.addr.clone())
            .take(32)
            .collect()
    }

    // ----- releases ----------------------------------------------------------------------------------

    fn add_manifest(self: &Arc<Self>, m: VerifiedManifest, from: &str) {
        let v = m.version.clone();
        {
            let mut all = lock(&self.manifests);
            if all.contains_key(&v) {
                return;
            }
            all.insert(v.clone(), m.clone());
            // Keep the installed ones and the newest few.
            let installed: HashSet<Version> = self.store().installed().into_iter().collect();
            while all.len() > installed.len() + 3 {
                let Some(oldest) = all.keys().find(|k| !installed.contains(*k)).cloned() else { break };
                all.remove(&oldest);
            }
        }
        for b in &m.manifest.bootstrap {
            if let Ok(id) = b.parse::<EndpointId>() {
                self.merge_peers(vec![EndpointAddr::new(id)]);
            }
        }
        self.log(format!("Found release {v} ({from})."));
        self.consider_self_update();
        self.consider_auto_update();
    }

    fn consider_auto_update(self: &Arc<Self>) {
        let s = self.settings();
        if !s.auto_update || s.pinned || self.is_publisher() {
            return;
        }
        // The first download waits until the player has seen where the game goes (DIRECTION_LOG 44).
        if !s.game_dir_confirmed && self.store().current().is_none() {
            return;
        }
        let Some(latest) = self.latest() else { return };
        if self.store().current().is_some_and(|c| c >= latest.version) {
            return;
        }
        if let Some((v, at)) = &lock(&self.state).failed_auto
            && *v == latest.version
            && at.elapsed() < Duration::from_secs(60)
        {
            return;
        }
        // Only start when some connected launcher has the whole release (no pointless waiting).
        let seeded = lock(&self.peers).values().any(|p| {
            p.live_conn().is_some()
                && p.hello.as_ref().is_some_and(|h| {
                    h.sharing && h.has.as_deref().and_then(Version::parse).is_some_and(|v| v >= latest.version)
                })
        });
        if !seeded || self.busy.try_lock().is_err() || !launcher_ok(&latest) {
            return;
        }
        let me = self.clone();
        self.rt.spawn(async move {
            let v = latest.version.clone();
            if let Err(e) = me.clone().install(latest, false).await {
                lock(&me.state).failed_auto = Some((v, Instant::now()));
                me.fail(format!("Automatic update failed: {e:#}"));
            }
        });
    }

    fn consider_self_update(self: &Arc<Self>) {
        if self.is_publisher() {
            return;
        }
        let (Some(exe), Some(own)) = (self.cfg.own_exe.clone(), self.own_exe_hash.clone()) else { return };
        let Some(blob) = self.latest().and_then(|m| m.manifest.launcher) else { return };
        let mine = Version::parse(&embedded::this_launcher().version);
        if blob.hash == own || Version::parse(&blob.version) < mine {
            return;
        }
        if crate::selfupdate::is_dev_build(&exe) {
            return;
        }
        {
            let mut st = lock(&self.state);
            if matches!(&st.self_update, SelfUpdate::Downloading(h) | SelfUpdate::Ready(h) if *h == blob.hash) {
                return;
            }
            st.self_update = SelfUpdate::Downloading(blob.hash.clone());
        }
        let me = self.clone();
        self.rt.spawn(async move {
            let (state, line) = match me.self_update(&exe, &blob).await {
                Ok(()) => (
                    SelfUpdate::Ready(blob.hash.clone()),
                    format!("Launcher {} downloaded; it starts the next time you open the launcher.", blob.version),
                ),
                Err(e) => (SelfUpdate::Failed(format!("{e:#}")), format!("Launcher update failed: {e:#}")),
            };
            lock(&me.state).self_update = state;
            me.log(line);
        });
    }

    async fn self_update(self: &Arc<Self>, exe: &Path, blob: &LauncherBlob) -> Result<()> {
        self.log(format!("Downloading launcher {}...", blob.version));
        let entry = FileEntry { path: "launcher".into(), hash: blob.hash.clone(), size: blob.size };
        let dir = self.store().blobs_dir();
        download::fetch_all(
            self.clone(),
            vec![entry],
            dir.clone(),
            Arc::new(Progress::default()),
            Arc::new(AtomicBool::new(false)),
            self.cfg.timing.fetch.clone(),
        )
        .await?;
        let (exe, new, hash) = (exe.to_path_buf(), dir.join(&blob.hash), blob.hash.clone());
        tokio::task::spawn_blocking(move || crate::selfupdate::swap_in(&exe, &new, &hash)).await??;
        self.refresh_index().await;
        Ok(())
    }

    /// Install a verified release: reuse what is on disk, fetch the rest from peers, verify everything,
    /// then switch `current` in one step.
    async fn install(self: Arc<Self>, target: VerifiedManifest, explicit: bool) -> Result<UpdateReport> {
        // A refusal here leaves the job alone: it belongs to the update or publish that is running.
        let _busy = self.busy.try_lock().map_err(|_| anyhow!("another update or publish is running"))?;
        let result = self.clone().install_locked(target, explicit).await;
        if result.is_err() {
            self.set_job(Job::Idle);
        }
        result
    }

    async fn install_locked(self: Arc<Self>, target: VerifiedManifest, explicit: bool) -> Result<UpdateReport> {
        let v = target.version.clone();
        if let Some(cur) = self.store().current()
            && target.version <= cur
            && !explicit
        {
            bail!("{v} is not newer than the installed {cur}; pick it explicitly to roll back");
        }
        if !launcher_ok(&target) {
            bail!(
                "release {v} needs launcher {} or newer; the launcher updates itself, then restart it",
                target.manifest.min_launcher_version
            );
        }
        self.cancel.store(false, Ordering::Relaxed);
        if self.store().installed().contains(&v) {
            self.store().switch_to(&v)?;
            self.log(format!("Switched to {v} (already on disk)."));
            self.set_job(Job::Idle);
            return Ok(UpdateReport { version: v, reused_files: 0, fetched_files: 0, from_peers: HashMap::new() });
        }

        self.log(format!("Updating to {v}..."));
        self.set_job(Job::Installing(format!("Preparing {v}")));
        // Copy what is already here (checking every byte), and list what must come from peers.
        let (store, key, m) = (self.store(), self.cfg.release_pubkey, target.manifest.clone());
        let (asm, fetch, reused) = tokio::task::spawn_blocking(move || -> Result<_> {
            let plan = plan_delta(&m, &store.local_index(&key));
            let mut asm = Assembly::new(store.begin_staging(&Version::parse(&m.version).expect("validated"))?);
            let mut fetch = plan.fetch;
            let mut reused = 0;
            for (entry, src) in &plan.reuse {
                if asm.copy_in(entry, src)? {
                    reused += 1;
                } else if !fetch.iter().any(|f| f.hash == entry.hash) {
                    fetch.push(entry.clone());
                }
            }
            Ok((asm, fetch, reused))
        })
        .await??;
        let fetch_bytes: u64 = fetch.iter().map(|f| f.size).sum();
        self.log(format!(
            "{reused} files reused, {} files ({:.1} MB) to download.",
            fetch.len(),
            fetch_bytes as f64 / 1e6
        ));

        let progress = Arc::new(Progress::default());
        lock(&self.state).downloading = Some((v.to_string(), progress.clone()));
        self.set_job(Job::Downloading(v.to_string()));
        let fetched_files = fetch.len();
        let result = download::fetch_all(
            self.clone(),
            fetch,
            self.store().downloads_dir(),
            progress,
            self.cancel.clone(),
            self.cfg.timing.fetch.clone(),
        )
        .await;
        lock(&self.state).downloading = None;
        let report = match result {
            Ok(r) => r,
            Err(e) => {
                // Downloads stay for the next try; the staging copy is cheap to redo.
                let _ = std::fs::remove_dir_all(self.store().staging_dir(&v));
                self.refresh_index().await;
                self.set_job(Job::Idle);
                return Err(e);
            }
        };

        self.set_job(Job::Installing(format!("Verifying {v}")));
        let (store, signed, m) = (self.store(), target.signed.clone(), target.manifest.clone());
        let vv = v.clone();
        let problems = tokio::task::spawn_blocking(move || -> Result<Vec<String>> {
            let mut asm = asm;
            place_downloads(&mut asm, &m, &store)?;
            verify_dir(asm.staging(), &m).context("final check")?;
            store.commit(&vv, &signed)?;
            store.switch_to(&vv)?;
            store.clear_downloads();
            Ok(store.cleanup(None))
        })
        .await?;
        let problems = match problems {
            Ok(p) => p,
            Err(e) => {
                let _ = std::fs::remove_dir_all(self.store().staging_dir(&v));
                self.refresh_index().await;
                return Err(e);
            }
        };
        for p in problems {
            self.log(p);
        }
        self.refresh_index().await;
        let from: Vec<String> = report
            .from_peers
            .iter()
            .map(|(id, b)| format!("{} {:.1} MB", self.peer_name(*id), *b as f64 / 1e6))
            .collect();
        self.log(format!(
            "Installed {v}.{}",
            if from.is_empty() { String::new() } else { format!(" Downloaded from: {}.", from.join(", ")) }
        ));
        self.set_job(Job::Idle);
        Ok(UpdateReport { version: v, reused_files: reused, fetched_files, from_peers: report.from_peers })
    }

    fn peer_name(&self, id: EndpointId) -> String {
        lock(&self.peers)
            .get(&id)
            .and_then(|p| p.hello.as_ref().map(|h| h.name.clone()))
            .unwrap_or_else(|| id.fmt_short().to_string())
    }

    async fn publish(self: Arc<Self>, req: PublishRequest) -> Result<VerifiedManifest> {
        let secret = self.cfg.release_secret.clone().ok_or_else(|| anyhow!("this PC has no release key"))?;
        let _busy = self.busy.try_lock().map_err(|_| anyhow!("an update or publish is already running"))?;
        let v = Version::parse(&req.version).ok_or_else(|| anyhow!("{:?} is not a version", req.version))?;
        let newest = self.store().installed().into_iter().chain(self.latest().map(|m| m.version)).max();
        if let Some(n) = newest
            && v <= n
        {
            bail!("version {v} must be newer than {n}");
        }
        self.set_job(Job::Publishing(format!("Staging {v}")));
        let me = self.clone();
        let known: Vec<VerifiedManifest> = lock(&self.manifests).values().cloned().collect();
        let result = tokio::task::spawn_blocking(move || -> Result<VerifiedManifest> {
            let store = me.store();
            let staging = store.begin_staging(&v)?;
            let log = |line: String| me.log(line);
            let files = stage::stage_release(&req.game_exe, &req.assets_dir, &staging, v.as_str(), &log)?;
            let launcher = match &req.launcher_exe {
                Some(exe) => me.stage_launcher(exe, &secret)?,
                None => None,
            };
            let manifest = Manifest {
                format: MANIFEST_FORMAT,
                version: v.to_string(),
                notes: req.notes.trim().to_string(),
                git_commit: req.git_commit.clone(),
                created_unix: now_unix(),
                exe: stage::GAME_EXE.to_string(),
                files,
                min_launcher_version: MIN_LAUNCHER_FOR_RELEASES.to_string(),
                launcher,
                bootstrap: vec![me.endpoint.id().to_string()],
                // Every earlier release this PC knows (installed, or heard of), with the histories they carry.
                history: crate::manifest::history_for(known.iter().map(|m| &m.manifest), &v),
            };
            let signed = sign(&manifest, &secret)?;
            // Check it the way every launcher will.
            let verified = signed.verify(&me.cfg.release_pubkey)?;
            verify_dir(&staging, &manifest)?;
            store.commit(&v, &signed)?;
            store.switch_to(&v)?;
            for p in store.cleanup(None) {
                me.log(p);
            }
            Ok(verified)
        })
        .await?;
        let verified = match result {
            Ok(m) => m,
            Err(e) => {
                self.set_job(Job::Idle);
                return Err(e);
            }
        };
        self.refresh_index().await;
        self.add_manifest(verified.clone(), "published here");
        let peers = lock(&self.peers).values().filter(|p| p.live_conn().is_some()).count();
        self.log(format!(
            "Published {} ({} files, {:.1} MB). Sharing it with {peers} connected launchers.",
            verified.version,
            verified.manifest.files.len(),
            verified.total_size() as f64 / 1e6
        ));
        self.set_job(Job::Idle);
        Ok(verified)
    }

    /// Copy the launcher build into `blobs/` for sharing, after checking it trusts this release key.
    fn stage_launcher(&self, exe: &Path, secret: &SecretKey) -> Result<Option<LauncherBlob>> {
        let bytes = std::fs::read(exe).with_context(|| format!("reading {}", exe.display()))?;
        let Some(id) = embedded::find_marker(&bytes) else {
            self.log("The built launcher has no identity marker; it is not shipped with this release.".into());
            return Ok(None);
        };
        if id.release_pubkey != Some(secret.public()) {
            self.log(
                "The built launcher does not embed this release key (commit release/release_pubkey and rebuild); \
                 it is not shipped with this release."
                    .into(),
            );
            return Ok(None);
        }
        let hash = blake3::hash(&bytes).to_hex().to_string();
        let dir = self.store().blobs_dir();
        std::fs::create_dir_all(&dir)?;
        // Only the newest launcher build is kept.
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy() != hash {
                let _ = std::fs::remove_file(e.path());
            }
        }
        std::fs::write(dir.join(&hash), &bytes)?;
        self.log(format!("Shipping launcher {} with this release.", id.version));
        Ok(Some(LauncherBlob { version: id.version, hash, size: bytes.len() as u64 }))
    }

    // ----- snapshot ----------------------------------------------------------------------------------

    fn snapshot(&self) -> Snapshot {
        let current_v = self.store().current();
        let manifests = lock(&self.manifests).clone();
        let current = current_v.as_ref().and_then(|v| manifests.get(v)).map(ReleaseInfo::of);
        let latest_m = manifests.values().next_back();
        let latest = latest_m.map(ReleaseInfo::of);
        let news = crate::manifest::release_notes(manifests.values().map(|m| &m.manifest), None, 500);
        let update_available = latest_m.is_some_and(|m| current_v.as_ref().is_none_or(|c| m.version > *c));
        let launcher_too_old = latest_m.is_some_and(|m| !launcher_ok(m));
        let settings = self.settings();
        let st = lock(&self.state);
        let down_rate = st.down_meter.rate();
        let up_rate = st.up_meter.rate();
        let progress = st.downloading.as_ref().map(|(v, p)| {
            let (done, total) = (p.done.load(Ordering::Relaxed), p.total.load(Ordering::Relaxed));
            ProgressView {
                version: v.clone(),
                done,
                total,
                files_done: p.files_done.load(Ordering::Relaxed),
                files_total: p.files_total.load(Ordering::Relaxed),
                sources: p.active_peers(),
                bytes_per_sec: down_rate,
                eta: rates::eta(total.saturating_sub(done), down_rate),
            }
        });
        let job = st.job.clone();
        let log = st.log.iter().cloned().collect();
        let self_update = st.self_update.clone();
        drop(st);
        let target =
            progress.as_ref().and_then(|p| Version::parse(&p.version)).or_else(|| latest_m.map(|m| m.version.clone()));
        let mut traffic = Traffic {
            down_rate,
            up_rate,
            downloaded: self.downloaded.load(Ordering::Relaxed),
            uploaded: self.uploaded.load(Ordering::Relaxed),
            target: target.as_ref().map(Version::to_string),
            ..Traffic::default()
        };
        let mut peers: Vec<PeerView> = lock(&self.peers)
            .iter()
            .map(|(id, p)| {
                let hello = p.hello.as_ref();
                let connected = p.live_conn().is_some() && hello.is_some();
                let progress = hello.and_then(|h| peer_progress(h, target.as_ref()));
                if connected {
                    traffic.online += 1;
                    match progress {
                        Some(f) if f >= 1.0 => traffic.seeds += 1,
                        Some(_) => traffic.peers += 1,
                        None => {}
                    }
                }
                PeerView {
                    id: id.fmt_short().to_string(),
                    name: hello.map(|h| h.name.clone()).unwrap_or_default(),
                    connected,
                    current: hello.and_then(|h| h.current.clone()),
                    has: hello.and_then(|h| h.has.clone()),
                    downloading: hello.and_then(|h| h.downloading.clone()),
                    sharing: hello.is_some_and(|h| h.sharing),
                    publisher: hello.is_some_and(|h| h.publisher),
                    last_seen_unix: p.last_seen,
                    received: p.received,
                    sent: p.sent,
                    down_rate: p.down.rate(),
                    up_rate: p.up.rate(),
                    progress,
                }
            })
            .collect();
        peers.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.last_seen_unix.cmp(&a.last_seen_unix)));
        Snapshot {
            id: self.endpoint.id().to_string(),
            publisher: self.is_publisher(),
            current,
            previous: self.store().previous().map(|v| v.to_string()),
            installed: self.store().installed().iter().map(Version::to_string).collect(),
            latest,
            update_available,
            launcher_too_old,
            job,
            progress,
            traffic,
            peers,
            log,
            settings,
            self_update,
            game_dir: self.store().root().to_path_buf(),
            news,
        }
    }
}

/// How much of `target` a peer has: 1.0 when it has the whole release, its download share while it is
/// fetching that release, `None` otherwise (an older or unrelated launcher).
fn peer_progress(hello: &Hello, target: Option<&Version>) -> Option<f32> {
    let target = target?;
    if hello.has.as_deref().and_then(Version::parse).is_some_and(|h| h >= *target) {
        return Some(1.0);
    }
    let d = hello.downloading.as_ref()?;
    (Version::parse(&d.version).as_ref() == Some(target)).then(|| rates::fraction(d.done, d.total).min(0.999))
}

fn launcher_ok(m: &VerifiedManifest) -> bool {
    match (Version::parse(&embedded::this_launcher().version), Version::parse(&m.manifest.min_launcher_version)) {
        (Some(mine), Some(min)) => mine >= min,
        _ => false,
    }
}

fn build_index(store: &Store, key: &PublicKey, own: Option<(PathBuf, String)>) -> HashMap<String, PathBuf> {
    let mut index = HashMap::new();
    for v in store.installed() {
        let Ok(m) = store.read_manifest(&v, key) else { continue };
        let dir = store.version_dir(&v);
        for f in &m.manifest.files {
            if let Some(rel) = safe_rel_path(&f.path) {
                index.insert(f.hash.clone(), dir.join(rel));
            }
        }
    }
    for d in [store.downloads_dir(), store.blobs_dir()] {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if crate::manifest::is_hash(&name) {
                index.insert(name, e.path());
            }
        }
    }
    if let Some((path, hash)) = own {
        index.entry(hash).or_insert(path);
    }
    index
}

impl Swarm for Inner {
    fn candidates(&self) -> Vec<(EndpointId, Connection)> {
        let latest = self.latest().map(|m| m.version);
        let mut list: Vec<(bool, EndpointId, Connection)> = lock(&self.peers)
            .iter()
            .filter_map(|(id, p)| {
                let hello = p.hello.as_ref()?;
                if !hello.sharing {
                    return None;
                }
                let conn = p.live_conn()?.clone();
                let has_latest = match (&latest, hello.has.as_deref().and_then(Version::parse)) {
                    (Some(l), Some(h)) => h >= *l,
                    _ => false,
                };
                Some((has_latest, *id, conn))
            })
            .collect();
        // Peers that have the whole release first.
        list.sort_by_key(|p| !p.0);
        list.into_iter().map(|(_, id, c)| (id, c)).collect()
    }

    fn swarm_id(&self) -> String {
        self.swarm.clone()
    }

    fn received(&self, peer: EndpointId, bytes: u64) {
        if let Some(p) = lock(&self.peers).get_mut(&peer) {
            p.received += bytes;
        }
        self.downloaded.fetch_add(bytes, Ordering::Relaxed);
    }

    fn completed(&self, hash: &str, path: &Path) {
        self.index.write().unwrap_or_else(|e| e.into_inner()).insert(hash.to_string(), path.to_path_buf());
    }
}

// ----- background tasks ------------------------------------------------------------------------------

/// Sample the byte counters twice a second for the smoothed rates.
async fn rate_loop(inner: Arc<Inner>) {
    let mut stop = inner.shutdown.subscribe();
    loop {
        tokio::select! {
            _ = stop.changed() => return,
            _ = tokio::time::sleep(Duration::from_millis(500)) => {}
        }
        let now = Instant::now();
        {
            let mut st = lock(&inner.state);
            st.down_meter.record(now, inner.downloaded.load(Ordering::Relaxed));
            st.up_meter.record(now, inner.uploaded.load(Ordering::Relaxed));
        }
        for p in lock(&inner.peers).values_mut() {
            p.down.record(now, p.received);
            p.up.record(now, p.sent);
        }
    }
}

async fn peer_loop(inner: Arc<Inner>) {
    let mut stop = inner.shutdown.subscribe();
    let mut ticks: u64 = 0;
    loop {
        tokio::select! {
            _ = stop.changed() => return,
            _ = tokio::time::sleep(if ticks == 0 { Duration::ZERO } else { inner.cfg.timing.tick }) => {}
        }
        ticks += 1;
        let now = Instant::now();
        let mut dial = Vec::new();
        let mut ping = Vec::new();
        {
            let mut peers = lock(&inner.peers);
            for (id, p) in peers.iter_mut() {
                if p.conn.as_ref().is_some_and(|c| c.close_reason().is_some()) {
                    p.conn = None;
                    p.next_dial = now;
                }
                if p.conn.is_none() && !p.dialing && now >= p.next_dial && !p.addr.is_empty() {
                    p.dialing = true;
                    dial.push(p.addr.clone());
                } else if p.conn.is_none()
                    && !p.dialing
                    && now >= p.next_dial
                    && inner.cfg.network == NetworkMode::Internet
                {
                    // An id alone is enough on the internet (address lookup finds the rest).
                    p.dialing = true;
                    dial.push(EndpointAddr::new(*id));
                }
                if !p.pinging
                    && let Some(c) = p.live_conn().cloned()
                {
                    p.pinging = true;
                    ping.push((*id, c));
                }
            }
        }
        for addr in dial {
            tokio::spawn(dial_peer(inner.clone(), addr));
        }
        for (id, conn) in ping {
            tokio::spawn(ping_peer(inner.clone(), id, conn));
        }
        if ticks.is_multiple_of(10) {
            inner.save_peer_cache();
        }
        // Catches a release that arrived during an update, and retries a failed automatic update.
        inner.consider_auto_update();
    }
}

async fn dial_peer(inner: Arc<Inner>, addr: EndpointAddr) {
    let id = addr.id;
    let result = tokio::time::timeout(inner.cfg.timing.dial_timeout, inner.endpoint.connect(addr, ALPN)).await;
    let conn = match result {
        Ok(Ok(conn)) => Some(conn),
        _ => None,
    };
    let adopted = conn.as_ref().is_some_and(|c| inner.adopt(id, c));
    {
        let mut peers = lock(&inner.peers);
        if let Some(p) = peers.get_mut(&id) {
            p.dialing = false;
            if conn.is_none() {
                p.fails += 1;
                let backoff = 2u64.saturating_pow(p.fails.min(5)).min(30);
                p.next_dial = Instant::now() + inner.cfg.timing.tick.max(Duration::from_secs(backoff));
            }
        }
    }
    if let Some(conn) = conn {
        if adopted {
            tokio::spawn(serve_connection(inner.clone(), conn.clone()));
            ping_peer(inner, id, conn).await;
        } else {
            // A connection already exists (the peer dialled us first); keep that one.
            tokio::spawn(serve_connection(inner, conn));
        }
    }
}

async fn ping_peer(inner: Arc<Inner>, id: EndpointId, conn: Connection) {
    let hello = inner.hello();
    let result =
        tokio::time::timeout(Duration::from_secs(15), download::ask(&conn, &inner.swarm, Request::Ping(hello))).await;
    match result {
        Ok(Ok(Response::Pong { hello, peers })) => {
            inner.on_hello(id, hello);
            inner.merge_peers(peers);
        }
        Ok(Ok(Response::Refused(why))) => {
            inner.log(format!("{} refused us: {why}", id.fmt_short()));
            conn.close(1u32.into(), b"refused");
        }
        _ => {}
    }
    if let Some(p) = lock(&inner.peers).get_mut(&id) {
        p.pinging = false;
    }
}

async fn fetch_manifest(inner: Arc<Inner>, from: EndpointId, v: Version) {
    let conn = lock(&inner.peers).get(&from).and_then(|p| p.live_conn().cloned());
    if let Some(conn) = conn {
        let req = Request::GetManifest { version: Some(v.to_string()) };
        let answer = tokio::time::timeout(Duration::from_secs(30), download::ask(&conn, &inner.swarm, req)).await;
        if let Ok(Ok(Response::Manifest(Some(signed)))) = answer {
            match signed.verify(&inner.cfg.release_pubkey) {
                Ok(m) if m.version == v => {
                    let name = inner.peer_name(from);
                    inner.add_manifest(m, &format!("from {name}"));
                }
                Ok(_) => inner.log(format!("{} sent the wrong manifest; ignored.", from.fmt_short())),
                Err(e) => inner.log(format!("Rejected a manifest from {}: {e}", from.fmt_short())),
            }
        }
    }
    lock(&inner.fetching_manifests).remove(v.as_str());
}

#[derive(Debug, Clone)]
struct Handler(std::sync::Weak<Inner>);

impl ProtocolHandler for Handler {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let Some(inner) = self.0.upgrade() else { return Ok(()) };
        inner.adopt(conn.remote_id(), &conn);
        serve_connection(inner, conn).await;
        Ok(())
    }
}

/// Answer the requests a peer makes on one connection until it closes.
async fn serve_connection(inner: Arc<Inner>, conn: Connection) {
    let remote = conn.remote_id();
    loop {
        let Ok((send, recv)) = conn.accept_bi().await else { return };
        let inner = inner.clone();
        let conn2 = conn.clone();
        tokio::spawn(async move {
            let _ = handle_request(&inner, remote, &conn2, send, recv).await;
        });
    }
}

async fn handle_request(
    inner: &Arc<Inner>,
    remote: EndpointId,
    conn: &Connection,
    mut send: iroh::endpoint::SendStream,
    mut recv: iroh::endpoint::RecvStream,
) -> Result<()> {
    let env: Envelope = tokio::time::timeout(Duration::from_secs(15), read_frame(&mut recv)).await??;
    if env.swarm != inner.swarm {
        write_frame(&mut send, &Response::Refused("a different game release".into())).await?;
        send.finish()?;
        return Ok(());
    }
    match env.request {
        Request::Ping(hello) => {
            inner.adopt(remote, conn);
            inner.on_hello(remote, hello);
            let reply = Response::Pong { hello: inner.hello(), peers: inner.shareable_peers(remote) };
            write_frame(&mut send, &reply).await?;
            send.finish()?;
        }
        Request::GetManifest { version } => {
            let all = lock(&inner.manifests).clone();
            let found = match version.as_deref().map(Version::parse) {
                Some(Some(v)) => all.get(&v).cloned(),
                Some(None) => None,
                None => all.values().next_back().cloned(),
            };
            write_frame(&mut send, &Response::Manifest(found.map(|m| m.signed))).await?;
            send.finish()?;
        }
        Request::GetFile { hash, offset } => {
            if !inner.settings().keep_sharing {
                write_frame(&mut send, &Response::Refused("not sharing right now".into())).await?;
                send.finish()?;
                return Ok(());
            }
            let path = inner.index.read().unwrap_or_else(|e| e.into_inner()).get(&hash).cloned();
            let file = match path {
                Some(p) => tokio::fs::File::open(&p).await.ok(),
                None => None,
            };
            let Some(mut file) = file else {
                write_frame(&mut send, &Response::NotFound).await?;
                send.finish()?;
                return Ok(());
            };
            let size = file.metadata().await?.len();
            if offset > size {
                write_frame(&mut send, &Response::Refused("bad offset".into())).await?;
                send.finish()?;
                return Ok(());
            }
            write_frame(&mut send, &Response::File { size }).await?;
            file.seek(std::io::SeekFrom::Start(offset)).await?;
            let mut buf = vec![0u8; 256 * 1024];
            let mut left = size - offset;
            while left > 0 {
                let n = file.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                let n = n.min(left as usize);
                send.write_all(&buf[..n]).await?;
                left -= n as u64;
                if let Some(p) = lock(&inner.peers).get_mut(&remote) {
                    p.sent += n as u64;
                }
                inner.uploaded.fetch_add(n as u64, Ordering::Relaxed);
            }
            send.finish()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(has: Option<&str>, downloading: Option<(&str, u64, u64)>) -> Hello {
        Hello {
            launcher_version: "1.0.0".into(),
            name: "x".into(),
            addr: EndpointAddr::new(SecretKey::from_bytes(&[1; 32]).public()),
            has: has.map(Into::into),
            knows: None,
            current: has.map(Into::into),
            downloading: downloading.map(|(v, done, total)| Downloading { version: v.into(), done, total }),
            sharing: true,
            publisher: false,
        }
    }

    #[test]
    fn seeds_and_peers_are_counted_for_the_target_release() {
        let t = Version::parse("0.2.0").unwrap();
        // Seeds: the whole target (or newer) on disk.
        assert_eq!(peer_progress(&hello(Some("0.2.0"), None), Some(&t)), Some(1.0));
        assert_eq!(peer_progress(&hello(Some("0.3.0"), None), Some(&t)), Some(1.0));
        // Peers: downloading the target; a finished but not yet installed download is still a peer.
        assert_eq!(peer_progress(&hello(Some("0.1.0"), Some(("0.2.0", 25, 100))), Some(&t)), Some(0.25));
        assert_eq!(peer_progress(&hello(None, Some(("0.2.0", 100, 100))), Some(&t)), Some(0.999));
        // Neither: idle on an older version, or fetching something else.
        assert_eq!(peer_progress(&hello(Some("0.1.0"), None), Some(&t)), None);
        assert_eq!(peer_progress(&hello(None, Some(("0.1.5", 1, 2))), Some(&t)), None);
        assert_eq!(peer_progress(&hello(Some("0.2.0"), None), None), None);
    }
}
