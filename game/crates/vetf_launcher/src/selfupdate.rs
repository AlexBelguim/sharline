//! Launcher self-update: a running exe cannot be overwritten on Windows, but it can be renamed. So the new
//! launcher (already downloaded and hash-checked) is swapped in by renaming the running exe to
//! `<name>.old.exe` and copying the new one to the original name. The next start runs the new launcher and
//! deletes the `.old.exe`.

use crate::manifest::hash_file;
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

/// Where the running exe is moved aside to.
pub fn old_exe_path(exe: &Path) -> PathBuf {
    let stem = exe.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    match exe.extension() {
        Some(ext) => exe.with_file_name(format!("{stem}.old.{}", ext.to_string_lossy())),
        None => exe.with_file_name(format!("{stem}.old")),
    }
}

/// Delete the exe a previous self-update moved aside (best effort: it may still be running).
pub fn cleanup_old(exe: &Path) {
    let old = old_exe_path(exe);
    if old.exists() {
        let _ = std::fs::remove_file(old);
    }
}

/// A launcher started from a cargo `target` folder (a developer build): never replaced by a download.
pub fn is_dev_build(exe: &Path) -> bool {
    exe.ancestors().any(|a| {
        a.file_name().is_some_and(|n| n == "target") && a.parent().is_some_and(|p| p.join("Cargo.toml").is_file())
    })
}

/// Replace `exe` with `new` (which must hash to `expected_hash`). The running process keeps going from the
/// renamed file; the new launcher starts next time.
pub fn swap_in(exe: &Path, new: &Path, expected_hash: &str) -> Result<()> {
    let (hash, _) = hash_file(new).context("reading the downloaded launcher")?;
    if hash != expected_hash {
        bail!("the downloaded launcher does not match the release");
    }
    let old = old_exe_path(exe);
    if old.exists() {
        std::fs::remove_file(&old).with_context(|| format!("removing {}", old.display()))?;
    }
    std::fs::rename(exe, &old).with_context(|| format!("moving {} aside", exe.display()))?;
    if let Err(e) = std::fs::copy(new, exe) {
        // Put the running launcher back so the next start still works.
        let _ = std::fs::rename(&old, exe);
        return Err(e).with_context(|| format!("writing {}", exe.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};

    #[test]
    fn swap_moves_old_aside_and_cleanup_removes_it() {
        let dir = TempDir::new("selfupdate");
        let exe = dir.path().join("SHARDLINE Launcher.exe");
        let new = dir.path().join("blob");
        write(&exe, b"old launcher");
        write(&new, b"new launcher");
        assert_eq!(old_exe_path(&exe), dir.path().join("SHARDLINE Launcher.old.exe"));

        let wrong = blake3::hash(b"something else").to_hex().to_string();
        assert!(swap_in(&exe, &new, &wrong).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"old launcher", "a bad download changes nothing");

        let right = blake3::hash(b"new launcher").to_hex().to_string();
        swap_in(&exe, &new, &right).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new launcher");
        assert_eq!(std::fs::read(old_exe_path(&exe)).unwrap(), b"old launcher");
        cleanup_old(&exe);
        assert!(!old_exe_path(&exe).exists());
    }

    #[test]
    fn dev_builds_are_recognised() {
        let dir = TempDir::new("devbuild");
        write(&dir.path().join("Cargo.toml"), b"[workspace]");
        assert!(is_dev_build(&dir.path().join("target/release/shardline_launcher.exe")));
        assert!(!is_dev_build(&dir.path().join("Games/SHARDLINE/SHARDLINE Launcher.exe")));
    }
}
