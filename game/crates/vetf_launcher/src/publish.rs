//! The publisher's tools (blocking; the GUI runs them on a worker thread): build the game and the launcher
//! with cargo, read the git commit, write the release identity files into the repo, and zip the friend
//! launcher.

use anyhow::{Context, Result, anyhow, bail};
use iroh::{EndpointId, PublicKey};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The launcher binary's cargo target name, and its name in a friend's folder.
pub const LAUNCHER_TARGET: &str = "shardline_launcher";
pub const LAUNCHER_FILE: &str = if cfg!(windows) { "SHARDLINE Launcher.exe" } else { "SHARDLINE Launcher" };

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window pops up for cargo or git (the launcher is a windowed app).
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// `<repo>/game`, checked.
pub fn workspace_dir(repo: &Path) -> Result<PathBuf> {
    let ws = repo.join("game");
    if !ws.join("Cargo.toml").is_file() || !ws.join("crates").join("val_etf").is_dir() {
        bail!("{} is not the game repository (no game/Cargo.toml with crates/val_etf)", repo.display());
    }
    Ok(ws)
}

/// `cargo build --release -p <packages>` in the repo's workspace, streaming cargo's output to `log`.
/// Returns the built executables by target name, as cargo reports them (so a custom target dir works).
pub fn cargo_build(repo: &Path, packages: &[&str], log: &(dyn Fn(String) + Sync)) -> Result<HashMap<String, PathBuf>> {
    let ws = workspace_dir(repo)?;
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "--release", "--message-format=json-render-diagnostics"]);
    for p in packages {
        cmd.args(["-p", p]);
    }
    cmd.current_dir(&ws).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    quiet(&mut cmd);
    log(format!("> cargo build --release -p {}  (in {})", packages.join(" -p "), ws.display()));
    let mut child = cmd.spawn().context("starting cargo (is Rust installed and on PATH?)")?;
    let stderr = child.stderr.take().expect("piped");
    let stdout = child.stdout.take().expect("piped");
    let exes = std::thread::scope(|s| {
        s.spawn(|| {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let line = line.trim_end();
                if !line.is_empty() {
                    log(line.to_string());
                }
            }
        });
        let mut exes = HashMap::new();
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
            if msg["reason"] == "compiler-artifact"
                && let (Some(name), Some(exe)) = (msg["target"]["name"].as_str(), msg["executable"].as_str())
            {
                exes.insert(name.to_string(), PathBuf::from(exe));
            }
        }
        exes
    });
    let status = child.wait()?;
    if !status.success() {
        bail!("cargo build failed ({status}); see the log above");
    }
    Ok(exes)
}

/// The commit the release is built from: `git rev-parse --short=12 HEAD`, plus `-dirty` with uncommitted
/// changes to tracked files.
pub fn git_commit(repo: &Path) -> String {
    let run = |args: &[&str]| -> Option<String> {
        let mut cmd = Command::new("git");
        cmd.args(args).current_dir(repo).stdin(Stdio::null()).stderr(Stdio::null());
        quiet(&mut cmd);
        let out = cmd.output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    match run(&["rev-parse", "--short=12", "HEAD"]) {
        Some(head) => {
            let dirty = run(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
            if dirty { format!("{head}-dirty") } else { head }
        }
        None => "unknown".to_string(),
    }
}

/// Where the committed release identity lives in the repo.
pub fn identity_dir(repo: &Path) -> PathBuf {
    repo.join("game").join("crates").join("vetf_launcher").join("release")
}

/// Write `release_pubkey` and `bootstrap_peers` (this publisher's endpoint id first) into the repo, so the
/// next launcher build embeds them. Returns the files that changed.
pub fn write_identity(repo: &Path, release_key: &PublicKey, publisher: EndpointId) -> Result<Vec<PathBuf>> {
    let dir = identity_dir(repo);
    std::fs::create_dir_all(&dir)?;
    let mut changed = Vec::new();
    let key_file = dir.join("release_pubkey");
    let key_text = format!("{release_key}\n");
    if std::fs::read_to_string(&key_file).ok().as_deref() != Some(key_text.as_str()) {
        std::fs::write(&key_file, &key_text)?;
        changed.push(key_file);
    }
    let peers_file = dir.join("bootstrap_peers");
    let old = std::fs::read_to_string(&peers_file).unwrap_or_default();
    let me = publisher.to_string();
    let mut ids: Vec<String> = vec![me.clone()];
    for line in old.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if line != me && ids.len() < 4 {
            ids.push(line.to_string());
        }
    }
    let text = format!(
        "# Endpoint ids a new launcher dials first (the publisher's launcher). Written by the launcher.\n{}\n",
        ids.join("\n")
    );
    if old != text {
        std::fs::write(&peers_file, text)?;
        changed.push(peers_file);
    }
    Ok(changed)
}

/// The text file that goes into the friend zip.
pub fn friend_readme(publisher_name: &str) -> String {
    format!(
        "SHARD/LINE launcher\r\n\
         ===================\r\n\
         \r\n\
         1. Unzip this folder anywhere (Downloads is fine).\r\n\
         2. Start \"{LAUNCHER_FILE}\".\r\n\
            Windows SmartScreen may say \"Windows protected your PC\" because the app is not code-signed:\r\n\
            click \"More info\", then \"Run anyway\". You only need to do this once.\r\n\
         3. The launcher offers to INSTALL itself: it copies itself to %LOCALAPPDATA%\\SHARDLINE\\launcher and\r\n\
            adds SHARD/LINE to your Start Menu (and Desktop, if you leave that ticked). From then on start it\r\n\
            from the shortcut; you can delete this folder. PLAY > This PC has UNINSTALL.\r\n\
            The same window asks where the game goes (Game folder > CHANGE): pick another drive if your main\r\n\
            drive is short on space. The download waits until you have chosen.\r\n\
         4. If Windows Firewall asks, allow it (private networks are enough). It lets your launcher share\r\n\
            the game with friends.\r\n\
         5. The launcher downloads the game from {publisher_name} or from any friend whose launcher is open,\r\n\
            checks every file, and keeps it up to date. Then press PLAY.\r\n\
         \r\n\
         Leave the launcher open while you play: with sharing on (PLAY > This PC), friends can update\r\n\
         from you too. The game goes to %LOCALAPPDATA%\\SHARDLINE unless you chose another folder;\r\n\
         PLAY > This PC > MOVE moves it later.\r\n\
         Only releases signed by {publisher_name}'s release key are ever installed.\r\n"
    )
}

/// Zip the launcher and the README for a friend: `SHARDLINE/<launcher>` and `SHARDLINE/README.txt`.
pub fn friend_zip(launcher_exe: &Path, out_zip: &Path, publisher_name: &str) -> Result<()> {
    use zip::write::SimpleFileOptions;
    let exe = std::fs::read(launcher_exe).with_context(|| format!("reading {}", launcher_exe.display()))?;
    if let Some(dir) = out_zip.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = out_zip.with_extension("zip.tmp");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&tmp)?);
    let opts =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).unix_permissions(0o755);
    zip.start_file(format!("SHARDLINE/{LAUNCHER_FILE}"), opts)?;
    zip.write_all(&exe)?;
    zip.start_file("SHARDLINE/README.txt", opts.unix_permissions(0o644))?;
    zip.write_all(friend_readme(publisher_name).as_bytes())?;
    zip.finish()?;
    std::fs::rename(&tmp, out_zip).with_context(|| format!("writing {}", out_zip.display()))?;
    Ok(())
}

/// Show a folder in the file manager.
pub fn open_folder(path: &Path) -> Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(path).spawn().map(|_| ()).map_err(|e| anyhow!("opening {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};
    use std::io::Read;

    #[test]
    fn identity_files_are_written_and_kept_stable() {
        let dir = TempDir::new("identity");
        let key = iroh::SecretKey::from_bytes(&[1; 32]).public();
        let me = iroh::SecretKey::from_bytes(&[2; 32]).public();
        let changed = write_identity(dir.path(), &key, me).unwrap();
        assert_eq!(changed.len(), 2);
        assert!(write_identity(dir.path(), &key, me).unwrap().is_empty(), "no change the second time");
        let text = std::fs::read_to_string(identity_dir(dir.path()).join("bootstrap_peers")).unwrap();
        assert!(text.lines().any(|l| l == me.to_string()));
        // A new publisher id goes first; the old one is kept after it.
        let me2 = iroh::SecretKey::from_bytes(&[3; 32]).public();
        write_identity(dir.path(), &key, me2).unwrap();
        let text = std::fs::read_to_string(identity_dir(dir.path()).join("bootstrap_peers")).unwrap();
        let ids: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(ids, [me2.to_string(), me.to_string()]);
    }

    #[test]
    fn friend_zip_holds_launcher_and_readme() {
        let dir = TempDir::new("zip");
        let exe = dir.path().join("built.exe");
        write(&exe, &crate::testutil::noise(1, 100_000));
        let out = dir.path().join("dist/SHARDLINE-Launcher.zip");
        friend_zip(&exe, &out, "Sam").unwrap();
        let mut archive = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let mut bytes = Vec::new();
        archive.by_name(&format!("SHARDLINE/{LAUNCHER_FILE}")).unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, std::fs::read(&exe).unwrap());
        let mut readme = String::new();
        archive.by_name("SHARDLINE/README.txt").unwrap().read_to_string(&mut readme).unwrap();
        assert!(readme.contains("Run anyway"));
        assert!(readme.contains("another drive"), "the game's folder can be chosen");
    }

    #[test]
    fn workspace_check() {
        let dir = TempDir::new("ws");
        assert!(workspace_dir(dir.path()).is_err());
        assert!(workspace_dir(&crate::settings::built_from_repo()).is_ok());
    }
}
