//! Three headless launcher cores on localhost (no internet): a publisher, A and B.
//! A pulls from the publisher (resuming an interrupted download, then a delta update), B meets A through the
//! publisher, the publisher goes offline, and B installs the release from A alone, into the folder its player chose,
//! and then moves it.

use iroh::{EndpointAddr, SecretKey};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vetf_launcher::core::{Core, CoreConfig, NetworkMode, PublishRequest, Timing};
use vetf_launcher::download::FetchOptions;
use vetf_launcher::manifest::verify_dir;
use vetf_launcher::settings::{Paths, Settings, load_or_create_identity};
use vetf_launcher::testutil::{TempDir, noise, write};
use vetf_launcher::version::Version;

struct Build {
    exe: PathBuf,
    assets: PathBuf,
}

/// A fake game build: an exe, assets the game needs, and files a release must leave out.
fn fake_build(dir: &Path) -> Build {
    let exe = dir.join("target/release/val_etf.exe");
    write(&exe, &noise(1, 200_000));
    let assets = dir.join("assets");
    write(&assets.join("data/rules.ron"), b"(rules: ())");
    write(&assets.join("textures/big.png"), &noise(2, 3_000_000));
    write(&assets.join("audio/shot.ogg"), &noise(3, 120_000));
    write(&assets.join("maps/showhome/ground.glb"), &noise(4, 400_000));
    write(&assets.join("maps/showhome/copy_of_ground.glb"), &noise(4, 400_000));
    write(&assets.join("props/_tests/trellis_test.glb"), &noise(5, 1000));
    write(&assets.join("maps/showhome/test_props.ron"), b"local only");
    write(&assets.join("maps/showhome_v3/NOTES.md"), b"notes");
    Build { exe, assets }
}

fn config(dir: &Path, release: &SecretKey, publisher: bool, bootstrap: Vec<EndpointAddr>, auto: bool) -> CoreConfig {
    let paths = Paths {
        data_dir: dir.join("data"),
        install_dir: dir.join("install"),
        game_config: Some(dir.join("game")),
        profile: None,
    };
    let mut settings = Settings::load(&paths.settings_file());
    settings.auto_update = auto;
    settings.name = dir.file_name().unwrap().to_string_lossy().into_owned();
    settings.save(&paths.settings_file()).unwrap();
    CoreConfig {
        identity: load_or_create_identity(&paths.identity_file()).unwrap(),
        paths,
        release_pubkey: release.public(),
        release_secret: publisher.then(|| release.clone()),
        bootstrap,
        network: NetworkMode::Localhost,
        own_exe: None,
        timing: Timing {
            tick: Duration::from_millis(200),
            dial_timeout: Duration::from_secs(5),
            fetch: FetchOptions {
                stall_timeout: Duration::from_secs(8),
                idle_timeout: Duration::from_secs(8),
                retry_after: Duration::from_millis(300),
                ..FetchOptions::default()
            },
        },
    }
}

async fn wait_for(what: &str, secs: u64, mut ok: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while !ok() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn v(s: &str) -> Version {
    Version::parse(s).unwrap()
}

fn publish(version: &str, build: &Build) -> PublishRequest {
    PublishRequest {
        version: version.into(),
        notes: format!("Release {version}"),
        git_commit: "test".into(),
        game_exe: build.exe.clone(),
        assets_dir: build.assets.clone(),
        launcher_exe: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn publisher_to_a_then_a_to_b_with_the_publisher_offline() {
    let root = TempDir::new("swarm");
    let release = SecretKey::generate();
    let build = fake_build(&root.path().join("repo"));

    // The publisher stages, signs and seeds 0.1.0.
    let p = Core::start(config(&root.path().join("publisher"), &release, true, vec![], false)).await.unwrap();
    let v1 = p.publish(publish("0.1.0", &build)).await.unwrap();
    let paths: Vec<&str> = v1.manifest.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"SHARDLINE.exe") || paths.contains(&"SHARDLINE"));
    assert!(paths.contains(&"assets/data/rules.ron"));
    assert!(paths.contains(&"version.txt"), "the game reads its release version from it");
    assert!(!paths.iter().any(|p| p.contains("_tests") || p.ends_with("test_props.ron") || p.ends_with(".md")));
    assert_eq!(p.store().current(), Some(v("0.1.0")));

    // A knows only the publisher, learns the release from it, and has half of the big texture from an
    // earlier, interrupted download.
    let a = Core::start(config(&root.path().join("a"), &release, false, vec![p.addr()], false)).await.unwrap();
    wait_for("A to learn 0.1.0", 20, || a.latest().is_some_and(|m| m.version == v("0.1.0"))).await;
    let big = v1.manifest.file("assets/textures/big.png").unwrap().clone();
    let big_bytes = std::fs::read(build.assets.join("textures/big.png")).unwrap();
    write(&a.store().part_path(&big.hash), &big_bytes[..1_000_000]);
    let report = a.update_to_latest().await.unwrap();
    let ground = 400_000; // two identical files, fetched once
    assert_eq!(report.fetched_bytes(), v1.total_size() - 1_000_000 - ground, "resumed, and duplicates fetched once");
    assert_eq!(report.from_peers.keys().copied().collect::<Vec<_>>(), vec![p.id()]);
    assert_eq!(a.store().current(), Some(v("0.1.0")));
    verify_dir(&a.store().version_dir(&v("0.1.0")), &v1.manifest).unwrap();

    // Delta: one changed asset; A downloads only that file (and the new release's 6-byte `version.txt`).
    write(&build.assets.join("audio/shot.ogg"), &noise(33, 150_000));
    let v2 = p.publish(publish("0.1.1", &build)).await.unwrap();
    wait_for("A to learn 0.1.1", 20, || a.latest().is_some_and(|m| m.version == v("0.1.1"))).await;
    // The new release carries the earlier one's notes (NEWS shows every release), and A lists both, newest first.
    let history: Vec<&str> = v2.manifest.history.iter().map(|h| h.version.as_str()).collect();
    assert_eq!(history, ["0.1.0"]);
    assert_eq!(v2.manifest.history[0].notes, "Release 0.1.0");
    let news: Vec<String> = a.snapshot().news.iter().map(|n| n.version.clone()).collect();
    assert_eq!(news, ["0.1.1", "0.1.0"]);
    let report = a.update_to_latest().await.unwrap();
    assert_eq!(report.fetched_files, 2);
    assert_eq!(report.fetched_bytes(), 150_000 + "0.1.1\n".len() as u64);
    assert_eq!(a.store().current(), Some(v("0.1.1")));
    assert_eq!(a.store().previous(), Some(v("0.1.0")));
    verify_dir(&a.store().version_dir(&v("0.1.1")), &v2.manifest).unwrap();

    // Downgrades need an explicit pick; a rollback is one.
    assert!(a.install_known(&v("0.1.0"), false).await.is_err());
    assert_eq!(a.rollback().await.unwrap(), v("0.1.0"));
    assert!(a.settings().pinned, "a rollback pauses automatic updates");
    assert_eq!(a.rollback().await.unwrap(), v("0.1.1"));

    // B meets A through the publisher (peer exchange) without downloading yet, then closes.
    let b_dir = root.path().join("b");
    let b = Core::start(config(&b_dir, &release, false, vec![p.addr()], false)).await.unwrap();
    wait_for("B to meet A", 20, || b.is_connected(a.id())).await;
    b.shutdown().await;

    // The publisher goes offline.
    p.shutdown().await;
    wait_for("A to notice", 20, || !a.is_connected(p.id())).await;

    // B starts again with automatic updates on: its only bootstrap peer is offline, but it remembers A. Nothing is
    // installed yet, so the first download waits until the player has chosen where the game goes (DIRECTION_LOG 44).
    let b = Core::start(config(&b_dir, &release, false, vec![p.addr()], true)).await.unwrap();
    wait_for("B to learn 0.1.1 from A", 20, || b.latest().is_some_and(|m| m.version == v("0.1.1"))).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        b.snapshot().progress.is_none() && b.store().current().is_none(),
        "no download before the folder is chosen"
    );

    // The player picks a folder on another drive (their main drive is full) and confirms it.
    let d_drive = root.path().join("D/Games/SHARDLINE");
    b.set_game_dir(d_drive.clone()).await.unwrap();
    assert_eq!(b.settings().game_dir.as_deref(), Some(d_drive.as_path()), "remembered for the next start");
    b.update_settings(|s| s.game_dir_confirmed = true);
    wait_for("B to install 0.1.1 from A", 60, || b.store().current() == Some(v("0.1.1"))).await;
    assert_eq!(b.store().root(), d_drive.as_path(), "into the chosen folder");
    verify_dir(&b.store().version_dir(&v("0.1.1")), &v2.manifest).unwrap();
    assert!(!b_dir.join("install/versions").exists(), "nothing in the default folder");
    let from_a = b.received_from(a.id());
    let ground_copies = 400_000;
    assert_eq!(from_a, v2.total_size() - ground_copies, "everything came from A");
    assert_eq!(b.received_from(p.id()), 0);

    // MOVE: the installed game goes to another folder, stays current and still verifies there.
    let e_drive = root.path().join("E/SHARDLINE");
    b.set_game_dir(e_drive.clone()).await.unwrap();
    assert_eq!(b.store().root(), e_drive.as_path());
    assert_eq!(b.store().current(), Some(v("0.1.1")));
    verify_dir(&b.store().version_dir(&v("0.1.1")), &v2.manifest).unwrap();
    assert!(!d_drive.join("versions").exists(), "the old copy is gone");
    assert!(b.set_game_dir(e_drive.join("versions/inside")).await.is_err(), "never into itself");

    a.shutdown().await;
    b.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_peer_with_corrupt_files_cannot_get_them_installed() {
    let root = TempDir::new("tamper");
    let release = SecretKey::generate();
    let build = fake_build(&root.path().join("repo"));
    let p = Core::start(config(&root.path().join("publisher"), &release, true, vec![], false)).await.unwrap();
    let v1 = p.publish(publish("0.1.0", &build)).await.unwrap();

    // The seeding copy of one file gets changed (same size, different bytes).
    let installed = p.store().version_dir(&v("0.1.0")).join("assets/audio/shot.ogg");
    std::fs::write(&installed, noise(99, 120_000)).unwrap();

    let a = Core::start(config(&root.path().join("a"), &release, false, vec![p.addr()], false)).await.unwrap();
    wait_for("A to learn 0.1.0", 20, || a.latest().is_some_and(|m| m.version == v1.version)).await;
    let err = a.update_to_latest().await.unwrap_err().to_string();
    assert!(err.contains("does not match"), "{err}");
    assert_eq!(a.store().current(), None, "nothing half-checked is ever made current");
    assert!(a.store().installed().is_empty());
    assert!(!a.store().staging_dir(&v("0.1.0")).exists());

    // A launcher of another release (another key) is refused outright.
    let other = SecretKey::generate();
    let stranger =
        Core::start(config(&root.path().join("stranger"), &other, false, vec![p.addr()], false)).await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(stranger.latest().is_none());
    assert!(!stranger.is_connected(p.id()));

    stranger.shutdown().await;
    a.shutdown().await;
    p.shutdown().await;
}

/// Opt-in (`cargo test -p vetf_launcher -- --ignored`): the same over the internet, with the n0 relays and
/// address lookup, dialling the publisher by its id alone as a friend's launcher does.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs the internet (n0 relays and DNS)"]
async fn over_the_internet_by_endpoint_id() {
    let root = TempDir::new("internet");
    let release = SecretKey::generate();
    let build = fake_build(&root.path().join("repo"));
    let mut cfg = config(&root.path().join("publisher"), &release, true, vec![], false);
    cfg.network = NetworkMode::Internet;
    cfg.timing.dial_timeout = Duration::from_secs(30);
    let p = Core::start(cfg).await.unwrap();
    let v1 = p.publish(publish("0.1.0", &build)).await.unwrap();

    let mut cfg = config(&root.path().join("a"), &release, false, vec![EndpointAddr::new(p.id())], false);
    cfg.network = NetworkMode::Internet;
    cfg.timing.dial_timeout = Duration::from_secs(30);
    let a = Core::start(cfg).await.unwrap();
    wait_for("A to learn 0.1.0 over the internet", 120, || a.latest().is_some_and(|m| m.version == v1.version)).await;
    let report = a.update_to_latest().await.unwrap();
    assert_eq!(report.from_peers.keys().copied().collect::<Vec<_>>(), vec![p.id()]);
    verify_dir(&a.store().version_dir(&v("0.1.0")), &v1.manifest).unwrap();
    a.shutdown().await;
    p.shutdown().await;
}
