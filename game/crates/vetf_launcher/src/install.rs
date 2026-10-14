//! The install folder (`%LOCALAPPDATA%\SHARDLINE`):
//!
//! ```text
//! versions/<version>/              a complete, verified release (the game exe + assets/)
//! versions/<version>/.shardline/   its signed manifest
//! versions/.staging-<version>/     a release being put together; never started
//! current.json                     {"current": "0.1.4", "previous": "0.1.3"}, replaced atomically
//! downloads/<hash>(.part)          files fetched from peers (a .part resumes where it stopped)
//! blobs/<hash>.exe                 launcher builds, for self-update and for sharing
//! ```
//!
//! A version folder only appears under its real name once every file matched its hash (the staging folder is
//! renamed in one step), and `current.json` only ever names such a folder, so PLAY never starts a
//! half-downloaded version. The previous version stays for rollback; older ones are deleted.

use crate::manifest::{FileEntry, META_DIR, Manifest, SignedManifest, VerifiedManifest, copy_with_hash, safe_rel_path};
use crate::version::Version;
use anyhow::{Context, Result, anyhow, bail};
use iroh::PublicKey;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct CurrentPointer {
    pub current: Option<String>,
    pub previous: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
}

const STAGING_PREFIX: &str = ".staging-";
const TRASH_PREFIX: &str = ".trash-";

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn versions_dir(&self) -> PathBuf {
        self.root.join("versions")
    }

    pub fn downloads_dir(&self) -> PathBuf {
        self.root.join("downloads")
    }

    pub fn blobs_dir(&self) -> PathBuf {
        self.root.join("blobs")
    }

    pub fn version_dir(&self, v: &Version) -> PathBuf {
        self.versions_dir().join(v.as_str())
    }

    pub fn staging_dir(&self, v: &Version) -> PathBuf {
        self.versions_dir().join(format!("{STAGING_PREFIX}{v}"))
    }

    pub fn manifest_file(version_dir: &Path) -> PathBuf {
        version_dir.join(META_DIR).join("manifest.json")
    }

    fn pointer_file(&self) -> PathBuf {
        self.root.join("current.json")
    }

    /// The current/previous pointer (empty if missing or unreadable).
    pub fn read_pointer(&self) -> CurrentPointer {
        std::fs::read_to_string(self.pointer_file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Replace the pointer atomically: write a temp file, then rename it over the old one.
    pub fn write_pointer(&self, pointer: &CurrentPointer) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let tmp = self.root.join("current.json.tmp");
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(serde_json::to_string_pretty(pointer)?.as_bytes())?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, self.pointer_file()).context("switching current.json")?;
        Ok(())
    }

    /// Committed versions on disk, oldest first.
    pub fn installed(&self) -> Vec<Version> {
        let mut out: Vec<Version> = std::fs::read_dir(self.versions_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let v = Version::parse(&name)?;
                (v.as_str() == name && Self::manifest_file(&e.path()).is_file()).then_some(v)
            })
            .collect();
        out.sort();
        out
    }

    fn is_installed(&self, v: &Version) -> bool {
        Self::manifest_file(&self.version_dir(v)).is_file()
    }

    /// The current version, if its folder is complete.
    pub fn current(&self) -> Option<Version> {
        let v = Version::parse(self.read_pointer().current.as_deref()?)?;
        self.is_installed(&v).then_some(v)
    }

    /// The previous version, if its folder is still there.
    pub fn previous(&self) -> Option<Version> {
        let v = Version::parse(self.read_pointer().previous.as_deref()?)?;
        self.is_installed(&v).then_some(v)
    }

    /// Read and verify an installed version's manifest.
    pub fn read_manifest(&self, v: &Version, key: &PublicKey) -> Result<VerifiedManifest> {
        let path = Self::manifest_file(&self.version_dir(v));
        let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let signed: SignedManifest = serde_json::from_str(&text)?;
        let verified = signed.verify(key)?;
        if verified.version != *v {
            bail!("the manifest in {} is for version {}", path.display(), verified.version);
        }
        Ok(verified)
    }

    /// An empty staging folder for `v` (an earlier unfinished one is thrown away; downloads are kept).
    pub fn begin_staging(&self, v: &Version) -> Result<PathBuf> {
        let dir = self.staging_dir(v);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).with_context(|| format!("clearing {}", dir.display()))?;
        }
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    /// Write the signed manifest into the staging folder and rename it to its version name (one step).
    pub fn commit(&self, v: &Version, signed: &SignedManifest) -> Result<PathBuf> {
        let staging = self.staging_dir(v);
        let meta = Self::manifest_file(&staging);
        std::fs::create_dir_all(meta.parent().expect("meta dir"))?;
        std::fs::write(&meta, serde_json::to_string_pretty(signed)?)?;
        let target = self.version_dir(v);
        if target.exists() {
            bail!("version {v} is already installed");
        }
        std::fs::rename(&staging, &target).with_context(|| format!("committing {}", target.display()))?;
        Ok(target)
    }

    /// Make `v` current; the old current becomes previous.
    pub fn switch_to(&self, v: &Version) -> Result<CurrentPointer> {
        if !self.is_installed(v) {
            bail!("version {v} is not installed");
        }
        let old = self.read_pointer();
        let previous = match old.current {
            Some(c) if Version::parse(&c).as_ref() != Some(v) => Some(c),
            _ => old.previous,
        };
        let pointer = CurrentPointer { current: Some(v.to_string()), previous };
        self.write_pointer(&pointer)?;
        Ok(pointer)
    }

    /// Swap current and previous (the user picked rollback). Returns the version now current.
    pub fn rollback(&self) -> Result<Version> {
        let previous = self.previous().ok_or_else(|| anyhow!("there is no previous version to go back to"))?;
        self.switch_to(&previous)?;
        Ok(previous)
    }

    /// Delete versions other than current and previous, leftover staging folders (except `keep_staging`)
    /// and half-deleted folders. Returns a line per problem (a version still in use stays until next time).
    pub fn cleanup(&self, keep_staging: Option<&Version>) -> Vec<String> {
        let pointer = self.read_pointer();
        let keep: HashSet<String> = [pointer.current, pointer.previous].into_iter().flatten().collect();
        let keep_staging = keep_staging.map(|v| format!("{STAGING_PREFIX}{v}"));
        let mut problems = Vec::new();
        for entry in std::fs::read_dir(self.versions_dir()).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let stale_version = Version::parse(&name).is_some() && !keep.contains(&name);
            let stale_staging = name.starts_with(STAGING_PREFIX) && Some(&name) != keep_staging.as_ref();
            if name.starts_with(TRASH_PREFIX) {
                if let Err(e) = std::fs::remove_dir_all(&path) {
                    problems.push(format!("could not delete {}: {e}", path.display()));
                }
            } else if stale_version || stale_staging {
                // Rename first so a half-deleted folder never looks like a complete version.
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let trash = self.versions_dir().join(format!("{TRASH_PREFIX}{name}-{nanos}"));
                match std::fs::rename(&path, &trash) {
                    Ok(()) => {
                        if let Err(e) = std::fs::remove_dir_all(&trash) {
                            problems.push(format!("could not delete {}: {e}", trash.display()));
                        }
                    }
                    Err(e) => problems.push(format!("could not remove old version {name} (in use?): {e}")),
                }
            }
        }
        problems
    }

    /// Files already on disk, by hash: installed versions (as their manifests list them) and finished downloads.
    pub fn local_index(&self, key: &PublicKey) -> LocalIndex {
        let mut index = LocalIndex::default();
        // Newest first, so reuse prefers the most recent copy.
        for v in self.installed().iter().rev() {
            let Ok(m) = self.read_manifest(v, key) else { continue };
            let dir = self.version_dir(v);
            for f in &m.manifest.files {
                if let Some(rel) = safe_rel_path(&f.path) {
                    index.add(&f.hash, f.size, dir.join(rel));
                }
            }
        }
        for entry in std::fs::read_dir(self.downloads_dir()).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if crate::manifest::is_hash(&name)
                && let Ok(meta) = entry.metadata()
            {
                index.add(&name, meta.len(), entry.path());
            }
        }
        index
    }

    /// Path of a finished download, and of one in progress.
    pub fn download_path(&self, hash: &str) -> PathBuf {
        self.downloads_dir().join(hash)
    }

    pub fn part_path(&self, hash: &str) -> PathBuf {
        self.downloads_dir().join(format!("{hash}.part"))
    }

    /// Remove all downloads (after an install, or when they are stale).
    pub fn clear_downloads(&self) {
        let _ = std::fs::remove_dir_all(self.downloads_dir());
    }
}

/// Files already on this PC, by content hash.
#[derive(Default, Debug)]
pub struct LocalIndex {
    by_hash: HashMap<String, Vec<(u64, PathBuf)>>,
}

impl LocalIndex {
    pub fn add(&mut self, hash: &str, size: u64, path: PathBuf) {
        self.by_hash.entry(hash.to_string()).or_default().push((size, path));
    }

    /// A local copy of a file with this hash and size, if any.
    pub fn find(&self, hash: &str, size: u64) -> Option<&Path> {
        self.by_hash.get(hash)?.iter().find(|(s, p)| *s == size && p.is_file()).map(|(_, p)| p.as_path())
    }
}

/// What an update needs: files copied from what is already on disk, and files fetched from peers.
#[derive(Debug, Default)]
pub struct Plan {
    pub reuse: Vec<(FileEntry, PathBuf)>,
    /// One entry per distinct hash (identical files are fetched once).
    pub fetch: Vec<FileEntry>,
    pub reuse_bytes: u64,
    pub fetch_bytes: u64,
}

/// The delta: every file whose hash is already on disk is reused; only new content is fetched.
pub fn plan_delta(target: &Manifest, local: &LocalIndex) -> Plan {
    let mut plan = Plan::default();
    let mut fetching = HashSet::new();
    for f in &target.files {
        if let Some(src) = local.find(&f.hash, f.size) {
            plan.reuse_bytes += f.size;
            plan.reuse.push((f.clone(), src.to_path_buf()));
        } else if fetching.insert(f.hash.clone()) {
            plan.fetch_bytes += f.size;
            plan.fetch.push(f.clone());
        }
    }
    plan
}

/// Puts the files of one release into its staging folder.
pub struct Assembly {
    staging: PathBuf,
    placed: HashSet<String>,
}

impl Assembly {
    pub fn new(staging: PathBuf) -> Self {
        Self { staging, placed: HashSet::new() }
    }

    pub fn staging(&self) -> &Path {
        &self.staging
    }

    fn target(&self, entry: &FileEntry) -> Result<PathBuf> {
        let rel = safe_rel_path(&entry.path).ok_or_else(|| anyhow!("unsafe path {}", entry.path))?;
        Ok(self.staging.join(rel))
    }

    /// Copy `src` into place, hashing it. Returns false (and leaves nothing behind) if its content is not
    /// what the release expects, e.g. a local file that was edited since it was installed.
    pub fn copy_in(&mut self, entry: &FileEntry, src: &Path) -> Result<bool> {
        let dst = self.target(entry)?;
        let (hash, size) = copy_with_hash(src, &dst).with_context(|| format!("copying {}", entry.path))?;
        if hash != entry.hash || size != entry.size {
            let _ = std::fs::remove_file(&dst);
            return Ok(false);
        }
        self.placed.insert(entry.path.clone());
        Ok(true)
    }

    /// Move `src` into place (a finished download used by no other file). Checked by the final verification.
    pub fn move_in(&mut self, entry: &FileEntry, src: &Path) -> Result<()> {
        let dst = self.target(entry)?;
        std::fs::create_dir_all(dst.parent().expect("parent"))?;
        std::fs::rename(src, &dst).with_context(|| format!("moving {}", entry.path))?;
        self.placed.insert(entry.path.clone());
        Ok(())
    }

    /// The release's files that are not in place yet.
    pub fn missing<'a>(&self, manifest: &'a Manifest) -> Vec<&'a FileEntry> {
        manifest.files.iter().filter(|f| !self.placed.contains(&f.path)).collect()
    }
}

/// Place the remaining files from finished downloads: copy while another file still needs the same blob,
/// move it for the last one.
pub fn place_downloads(asm: &mut Assembly, manifest: &Manifest, store: &Store) -> Result<()> {
    let missing: Vec<FileEntry> = asm.missing(manifest).into_iter().cloned().collect();
    let mut uses: HashMap<&str, usize> = HashMap::new();
    for f in &missing {
        *uses.entry(f.hash.as_str()).or_default() += 1;
    }
    for f in &missing {
        let src = store.download_path(&f.hash);
        if !src.is_file() {
            bail!("{} was not downloaded", f.path);
        }
        let left = uses.get_mut(f.hash.as_str()).expect("counted");
        *left -= 1;
        if *left == 0 {
            asm.move_in(f, &src)?;
        } else if !asm.copy_in(f, &src)? {
            let _ = std::fs::remove_file(&src);
            bail!("the download of {} is corrupt", f.path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{MANIFEST_FORMAT, hash_file, sign, verify_dir};
    use crate::testutil::{TempDir, noise, write};
    use iroh::SecretKey;

    /// Build a release from (path, bytes) pairs into a staging folder and commit it, like a publish.
    fn install(store: &Store, key: &SecretKey, version: &str, files: &[(&str, Vec<u8>)]) -> VerifiedManifest {
        let v = Version::parse(version).unwrap();
        let staging = store.begin_staging(&v).unwrap();
        let mut entries = Vec::new();
        for (path, bytes) in files {
            write(&staging.join(path), bytes);
            let (hash, size) = hash_file(&staging.join(path)).unwrap();
            entries.push(FileEntry { path: path.to_string(), hash, size });
        }
        let m = manifest(version, entries);
        let signed = sign(&m, key).unwrap();
        store.commit(&v, &signed).unwrap();
        store.switch_to(&v).unwrap();
        signed.verify(&key.public()).unwrap()
    }

    fn manifest(version: &str, files: Vec<FileEntry>) -> Manifest {
        Manifest {
            format: MANIFEST_FORMAT,
            version: version.into(),
            notes: String::new(),
            git_commit: String::new(),
            created_unix: 0,
            exe: files[0].path.clone(),
            files,
            min_launcher_version: "1.0.0".into(),
            launcher: None,
            bootstrap: vec![],
            history: vec![],
        }
    }

    fn entry(path: &str, bytes: &[u8]) -> FileEntry {
        FileEntry { path: path.into(), hash: blake3::hash(bytes).to_hex().to_string(), size: bytes.len() as u64 }
    }

    #[test]
    fn pointer_switch_is_atomic_and_tracks_previous() {
        let dir = TempDir::new("pointer");
        let store = Store::new(dir.path());
        let key = SecretKey::from_bytes(&[3; 32]);
        assert_eq!(store.current(), None);
        install(&store, &key, "0.1.0", &[("game.exe", noise(1, 100))]);
        assert_eq!(store.current().unwrap().as_str(), "0.1.0");
        assert_eq!(store.previous(), None);
        install(&store, &key, "0.1.1", &[("game.exe", noise(2, 100))]);
        assert_eq!(store.read_pointer().current.as_deref(), Some("0.1.1"));
        assert_eq!(store.read_pointer().previous.as_deref(), Some("0.1.0"));
        assert!(!dir.path().join("current.json.tmp").exists(), "the temp pointer is renamed away");
        // Switching to the current version keeps previous as it was.
        store.switch_to(&Version::parse("0.1.1").unwrap()).unwrap();
        assert_eq!(store.read_pointer().previous.as_deref(), Some("0.1.0"));
        // A version that is not installed can't become current.
        assert!(store.switch_to(&Version::parse("9.9.9").unwrap()).is_err());
        assert_eq!(store.current().unwrap().as_str(), "0.1.1");
    }

    #[test]
    fn staging_is_never_current_and_commit_is_one_rename() {
        let dir = TempDir::new("staging");
        let store = Store::new(dir.path());
        let key = SecretKey::from_bytes(&[3; 32]);
        let v = Version::parse("0.2.0").unwrap();
        let staging = store.begin_staging(&v).unwrap();
        write(&staging.join("game.exe"), b"half");
        // Half-built: not listed, cannot be made current.
        assert!(store.installed().is_empty());
        assert!(store.switch_to(&v).is_err());
        let m = manifest("0.2.0", vec![entry("game.exe", b"half")]);
        store.commit(&v, &sign(&m, &key).unwrap()).unwrap();
        assert!(!staging.exists());
        assert_eq!(store.installed(), vec![v.clone()]);
        assert_eq!(store.read_manifest(&v, &key.public()).unwrap().manifest, m);
        // A manifest signed by someone else is refused even when it sits in the install folder.
        let other = SecretKey::from_bytes(&[4; 32]);
        assert!(store.read_manifest(&v, &other.public()).is_err());
    }

    #[test]
    fn rollback_swaps_and_cleanup_keeps_two() {
        let dir = TempDir::new("rollback");
        let store = Store::new(dir.path());
        let key = SecretKey::from_bytes(&[3; 32]);
        for (i, v) in ["0.1.0", "0.1.1", "0.1.2"].iter().enumerate() {
            install(&store, &key, v, &[("game.exe", noise(i as u64, 50))]);
        }
        assert!(store.cleanup(None).is_empty());
        let left: Vec<String> = store.installed().iter().map(|v| v.to_string()).collect();
        assert_eq!(left, ["0.1.1", "0.1.2"]);

        assert_eq!(store.rollback().unwrap().as_str(), "0.1.1");
        assert_eq!(store.current().unwrap().as_str(), "0.1.1");
        assert_eq!(store.previous().unwrap().as_str(), "0.1.2");
        // Rolling back again returns to the newer one; both stay on disk.
        assert_eq!(store.rollback().unwrap().as_str(), "0.1.2");
        store.cleanup(None);
        assert_eq!(store.installed().len(), 2);

        // Leftover staging and trash folders are removed (the kept staging folder stays).
        let v9 = Version::parse("0.9.0").unwrap();
        store.begin_staging(&v9).unwrap();
        std::fs::create_dir_all(store.versions_dir().join(".trash-x")).unwrap();
        store.cleanup(Some(&v9));
        assert!(store.staging_dir(&v9).exists());
        assert!(!store.versions_dir().join(".trash-x").exists());
        store.cleanup(None);
        assert!(!store.staging_dir(&v9).exists());
    }

    #[test]
    fn rollback_needs_a_previous_version() {
        let dir = TempDir::new("rollback-none");
        let store = Store::new(dir.path());
        assert!(store.rollback().is_err());
    }

    #[test]
    fn delta_reuses_unchanged_files_and_fetches_each_new_hash_once() {
        let dir = TempDir::new("delta");
        let store = Store::new(dir.path());
        let key = SecretKey::from_bytes(&[3; 32]);
        let exe = noise(1, 1000);
        let tex = noise(2, 5000);
        install(&store, &key, "0.1.0", &[("game.exe", exe.clone()), ("assets/tex.png", tex.clone())]);

        let new_exe = noise(3, 1200);
        let shared = noise(4, 300);
        let target = manifest(
            "0.1.1",
            vec![
                entry("game.exe", &new_exe),
                entry("assets/tex.png", &tex),
                entry("assets/copy_of_tex.png", &tex),
                entry("assets/a.ron", &shared),
                entry("assets/b.ron", &shared),
            ],
        );
        let plan = plan_delta(&target, &store.local_index(&key.public()));
        let reused: Vec<&str> = plan.reuse.iter().map(|(f, _)| f.path.as_str()).collect();
        assert_eq!(reused, ["assets/tex.png", "assets/copy_of_tex.png"]);
        let fetched: Vec<&str> = plan.fetch.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(fetched, ["game.exe", "assets/a.ron"], "identical files are fetched once");
        assert_eq!(plan.fetch_bytes, 1200 + 300);
        assert_eq!(plan.reuse_bytes, 10_000);

        // Finished downloads count as local too.
        write(&store.download_path(&target.files[0].hash), &new_exe);
        let plan = plan_delta(&target, &store.local_index(&key.public()));
        assert_eq!(plan.fetch.len(), 1);
    }

    #[test]
    fn assembly_rejects_edited_local_files_and_places_downloads() {
        let dir = TempDir::new("assembly");
        let store = Store::new(dir.path());
        let key = SecretKey::from_bytes(&[3; 32]);
        let tex = noise(2, 5000);
        let installed = install(&store, &key, "0.1.0", &[("game.exe", noise(1, 10)), ("assets/tex.png", tex.clone())]);
        // The player (or the game's editor) changed an installed file after it was installed.
        let installed_tex = store.version_dir(&installed.version).join("assets/tex.png");
        std::fs::write(&installed_tex, noise(9, 5000)).unwrap();

        let exe = noise(5, 64);
        let target =
            manifest("0.1.1", vec![entry("game.exe", &exe), entry("assets/tex.png", &tex), entry("x.bin", &exe)]);
        let plan = plan_delta(&target, &store.local_index(&key.public()));
        let v = Version::parse("0.1.1").unwrap();
        let mut asm = Assembly::new(store.begin_staging(&v).unwrap());
        let mut stale = Vec::new();
        for (f, src) in &plan.reuse {
            if !asm.copy_in(f, src).unwrap() {
                stale.push(f.path.clone());
            }
        }
        assert_eq!(stale, ["assets/tex.png"], "the edited file must be fetched again, not reused");

        // "Download" the missing blobs, then place them (the exe blob serves two paths).
        write(&store.download_path(&target.files[0].hash), &exe);
        write(&store.download_path(&target.files[1].hash), &tex);
        place_downloads(&mut asm, &target, &store).unwrap();
        assert!(asm.missing(&target).is_empty());
        verify_dir(asm.staging(), &target).unwrap();
        store.commit(&v, &sign(&target, &key).unwrap()).unwrap();
        assert_eq!(std::fs::read(store.version_dir(&v).join("x.bin")).unwrap(), exe);
    }
}
