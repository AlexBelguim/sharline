//! Release manifests: what a release contains (every file with its BLAKE3 hash and size), signed with the
//! release key (ed25519). A launcher installs a release only if its manifest verifies against the public key
//! built into it, and only after every file matches its hash.

use crate::version::Version;
use anyhow::{Context, Result, anyhow, bail, ensure};
use iroh::{PublicKey, SecretKey, Signature};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The manifest format this launcher writes and understands.
pub const MANIFEST_FORMAT: u32 = 1;
/// Signed together with the manifest bytes, so a signature can never be reused for anything else.
const SIGN_CONTEXT: &[u8] = b"SHARDLINE release manifest v1\n";
/// The folder inside an installed version that holds its signed manifest (never part of a release).
pub const META_DIR: &str = ".shardline";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    /// Relative path inside the version folder, `/`-separated.
    pub path: String,
    /// BLAKE3 hash, 64 lowercase hex characters.
    pub hash: String,
    pub size: u64,
}

/// The launcher exe that ships with a release (launchers update themselves from the newest release).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LauncherBlob {
    pub version: String,
    pub hash: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub format: u32,
    pub version: String,
    pub notes: String,
    pub git_commit: String,
    pub created_unix: u64,
    /// The game exe to start, one of `files`.
    pub exe: String,
    pub files: Vec<FileEntry>,
    /// Launchers older than this must update themselves before installing this release.
    pub min_launcher_version: String,
    #[serde(default)]
    pub launcher: Option<LauncherBlob>,
    /// The publisher's endpoint ids, so launchers can find the publisher even after its id changed.
    #[serde(default)]
    pub bootstrap: Vec<String>,
    /// Earlier releases' notes, newest first (NEWS shows every release). Added by launcher 1.1: older launchers
    /// ignore the field (no `deny_unknown_fields`, and the signature covers the signed JSON text, not the parsed
    /// struct), and manifests from before it have none. Left out of the JSON when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<ReleaseNote>,
}

/// One release's notes, as NEWS shows them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ReleaseNote {
    pub version: String,
    #[serde(default)]
    pub created_unix: u64,
    #[serde(default)]
    pub notes: String,
}

/// At most this many earlier releases ride along in a manifest.
pub const HISTORY_MAX: usize = 100;
/// A history entry's notes are cut to this many bytes (a manifest stays far below a protocol frame).
pub const HISTORY_NOTE_MAX: usize = 16 * 1024;

/// Every release's notes from these manifests and the histories they carry: one entry per version, newest first,
/// without `except`, at most `max`. A manifest's own notes win over a copy in another manifest's history, and a
/// copy with notes wins over one without. Entries whose version does not parse are dropped.
pub fn release_notes<'a>(
    manifests: impl IntoIterator<Item = &'a Manifest>,
    except: Option<&Version>,
    max: usize,
) -> Vec<ReleaseNote> {
    let mut best: std::collections::BTreeMap<Version, (u8, ReleaseNote)> = std::collections::BTreeMap::new();
    let mut offer = |note: ReleaseNote, rank: u8| {
        let Some(v) = Version::parse(&note.version) else { return };
        let rank = if note.notes.trim().is_empty() { 0 } else { rank };
        if best.get(&v).is_none_or(|(r, _)| rank > *r) {
            best.insert(v, (rank, ReleaseNote { version: note.version.trim().to_string(), ..note }));
        }
    };
    for m in manifests {
        offer(ReleaseNote { version: m.version.clone(), created_unix: m.created_unix, notes: m.notes.clone() }, 2);
        for h in &m.history {
            offer(h.clone(), 1);
        }
    }
    best.into_iter().rev().filter(|(v, _)| except.is_none_or(|e| v != e)).take(max).map(|(_, (_, note))| note).collect()
}

/// [`release_notes`] cut to size for a new manifest's `history` ([`HISTORY_MAX`] entries, [`HISTORY_NOTE_MAX`]
/// bytes of notes each).
pub fn history_for<'a>(manifests: impl IntoIterator<Item = &'a Manifest>, publishing: &Version) -> Vec<ReleaseNote> {
    let mut notes = release_notes(manifests, Some(publishing), HISTORY_MAX);
    for n in &mut notes {
        if n.notes.len() > HISTORY_NOTE_MAX {
            let mut cut = HISTORY_NOTE_MAX;
            while !n.notes.is_char_boundary(cut) {
                cut -= 1;
            }
            n.notes.truncate(cut);
        }
    }
    notes
}

/// A manifest as it travels and is stored: the exact JSON text that was signed, plus the signature.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SignedManifest {
    pub manifest: String,
    /// ed25519 signature over `SIGN_CONTEXT || manifest`, 128 hex characters.
    pub signature: String,
}

/// A manifest whose signature and contents checked out.
#[derive(Clone, Debug)]
pub struct VerifiedManifest {
    pub manifest: Manifest,
    pub signed: SignedManifest,
    pub version: Version,
}

impl VerifiedManifest {
    pub fn total_size(&self) -> u64 {
        self.manifest.files.iter().map(|f| f.size).sum()
    }
}

/// Sign a manifest with the release key.
pub fn sign(manifest: &Manifest, key: &SecretKey) -> Result<SignedManifest> {
    let text = serde_json::to_string_pretty(manifest)?;
    let mut message = SIGN_CONTEXT.to_vec();
    message.extend_from_slice(text.as_bytes());
    let signature = key.sign(&message);
    Ok(SignedManifest { manifest: text, signature: data_encoding::HEXLOWER.encode(&signature.to_bytes()) })
}

impl SignedManifest {
    /// Check the signature against the release public key, then parse and validate the manifest.
    pub fn verify(&self, release_key: &PublicKey) -> Result<VerifiedManifest> {
        let sig = data_encoding::HEXLOWER_PERMISSIVE
            .decode(self.signature.as_bytes())
            .ok()
            .and_then(|b| <[u8; Signature::LENGTH]>::try_from(b.as_slice()).ok())
            .ok_or_else(|| anyhow!("the manifest signature is malformed"))?;
        let mut message = SIGN_CONTEXT.to_vec();
        message.extend_from_slice(self.manifest.as_bytes());
        release_key
            .verify(&message, &Signature::from_bytes(&sig))
            .map_err(|_| anyhow!("the manifest is not signed by this game's release key"))?;
        let manifest: Manifest =
            serde_json::from_str(&self.manifest).context("the signed manifest is not valid JSON")?;
        let version = manifest.validate()?;
        Ok(VerifiedManifest { manifest, signed: self.clone(), version })
    }
}

pub fn is_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Manifest {
    /// Structural checks: known format, a valid version, safe and unique paths, well-formed hashes, and an
    /// exe that is one of the files.
    pub fn validate(&self) -> Result<Version> {
        ensure!(
            self.format <= MANIFEST_FORMAT,
            "this release needs a newer launcher (manifest format {})",
            self.format
        );
        let version = Version::parse(&self.version).ok_or_else(|| anyhow!("bad version {:?}", self.version))?;
        ensure!(Version::parse(&self.min_launcher_version).is_some(), "bad minimum launcher version");
        ensure!(!self.files.is_empty(), "the release has no files");
        let mut seen = HashSet::new();
        for f in &self.files {
            ensure!(safe_rel_path(&f.path).is_some(), "unsafe path {:?} in the manifest", f.path);
            ensure!(is_hash(&f.hash), "bad hash for {}", f.path);
            ensure!(seen.insert(f.path.to_lowercase()), "{} is listed twice", f.path);
        }
        ensure!(self.files.iter().any(|f| f.path == self.exe), "the game exe {} is not in the release", self.exe);
        if let Some(l) = &self.launcher {
            ensure!(is_hash(&l.hash), "bad launcher hash");
            ensure!(Version::parse(&l.version).is_some(), "bad launcher version");
        }
        Ok(version)
    }

    pub fn file(&self, path: &str) -> Option<&FileEntry> {
        self.files.iter().find(|f| f.path == path)
    }
}

/// Turn a manifest path into a relative filesystem path, or `None` if it could escape the version folder or
/// misbehave on Windows (drive letters, `..`, device names, trailing dots, alternate data streams).
pub fn safe_rel_path(path: &str) -> Option<PathBuf> {
    if path.is_empty() || path.len() > 400 || path.starts_with('/') {
        return None;
    }
    let mut out = PathBuf::new();
    for (i, part) in path.split('/').enumerate() {
        let bad_char = |c: char| c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|');
        if part.is_empty() || part == "." || part == ".." || part.chars().any(bad_char) {
            return None;
        }
        if part.ends_with('.') || part.ends_with(' ') || part.starts_with(' ') {
            return None;
        }
        if i == 0 && part.eq_ignore_ascii_case(META_DIR) {
            return None;
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
            || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.len() == 4
                && stem.as_bytes()[3].is_ascii_digit());
        if reserved {
            return None;
        }
        out.push(part);
    }
    Some(out)
}

/// BLAKE3 hash (hex) and size of a file.
pub fn hash_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut size = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        size += n as u64;
    }
    Ok((hasher.finalize().to_hex().to_string(), size))
}

/// Copy a file and hash the bytes on the way (one read of the source).
pub fn copy_with_hash(src: &Path, dst: &Path) -> std::io::Result<(String, u64)> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut input = std::fs::File::open(src)?;
    let mut output = std::fs::File::create(dst)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut size = 0u64;
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n])?;
        size += n as u64;
    }
    output.flush()?;
    Ok((hasher.finalize().to_hex().to_string(), size))
}

/// Check that every file of a release is present under `dir` with the right hash and size.
pub fn verify_dir(dir: &Path, manifest: &Manifest) -> Result<()> {
    for f in &manifest.files {
        let rel = safe_rel_path(&f.path).ok_or_else(|| anyhow!("unsafe path {}", f.path))?;
        let (hash, size) = hash_file(&dir.join(rel)).with_context(|| format!("reading {}", f.path))?;
        if size != f.size || hash != f.hash {
            bail!("{} does not match the release (hash or size differs)", f.path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Manifest {
        Manifest {
            format: MANIFEST_FORMAT,
            version: "0.2.0".into(),
            notes: "Fixes".into(),
            git_commit: "abc123".into(),
            created_unix: 1,
            exe: "SHARDLINE.exe".into(),
            files: vec![
                FileEntry { path: "SHARDLINE.exe".into(), hash: "a".repeat(64), size: 10 },
                FileEntry { path: "assets/data/rules.ron".into(), hash: "b".repeat(64), size: 5 },
            ],
            min_launcher_version: "1.0.0".into(),
            launcher: Some(LauncherBlob { version: "1.0.0".into(), hash: "c".repeat(64), size: 3 }),
            bootstrap: vec![],
            history: vec![],
        }
    }

    fn note(v: &str, notes: &str) -> ReleaseNote {
        ReleaseNote { version: v.into(), created_unix: 7, notes: notes.into() }
    }

    /// The manifest as launchers 1.0 and 1.1 read it (the fields they know, no `deny_unknown_fields`, as their
    /// `manifest.rs` had it).
    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct OldManifest {
        format: u32,
        version: String,
        notes: String,
        git_commit: String,
        created_unix: u64,
        exe: String,
        files: Vec<FileEntry>,
        min_launcher_version: String,
        #[serde(default)]
        launcher: Option<LauncherBlob>,
        #[serde(default)]
        bootstrap: Vec<String>,
    }

    /// Old launchers and new manifests: the signature is over the signed JSON text, which they check before
    /// parsing (the same `verify` as theirs), and their parser skips `history`. The format number stays 1.
    #[test]
    fn old_launchers_read_manifests_with_history() {
        let key = SecretKey::from_bytes(&[4; 32]);
        let m = Manifest { history: vec![note("0.1.9", "- older fixes"), note("0.1.8", "")], ..sample() };
        let signed = sign(&m, &key).unwrap();
        assert!(signed.manifest.contains("\"history\""));
        assert_eq!(m.format, 1, "a new format number would make old launchers refuse the release");
        // The old launcher's check: the signature over the text...
        let mut message = SIGN_CONTEXT.to_vec();
        message.extend_from_slice(signed.manifest.as_bytes());
        let sig = data_encoding::HEXLOWER.decode(signed.signature.as_bytes()).unwrap();
        key.public().verify(&message, &Signature::from_bytes(&sig.try_into().unwrap())).unwrap();
        // ...then its parser, which ignores the new field.
        let old: OldManifest = serde_json::from_str(&signed.manifest).unwrap();
        assert_eq!((old.version.as_str(), old.files.len(), old.notes.as_str()), ("0.2.0", 2, "Fixes"));
        // And the new launcher gets the history.
        assert_eq!(signed.verify(&key.public()).unwrap().manifest.history, m.history);
    }

    /// New launchers and old manifests: no `history` (signed by launcher 1.0 or 1.1) parses as an empty one, and a
    /// manifest without history is written exactly as before (no `history` key).
    #[test]
    fn new_launchers_read_manifests_without_history() {
        let key = SecretKey::from_bytes(&[5; 32]);
        let old_text = r#"{
  "format": 1,
  "version": "0.1.5",
  "notes": "0.1.5 - the fjord range, dressed",
  "git_commit": "abc",
  "created_unix": 1791914506,
  "exe": "SHARDLINE.exe",
  "files": [{"path": "SHARDLINE.exe", "hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "size": 3}],
  "min_launcher_version": "1.0.0",
  "launcher": null,
  "bootstrap": []
}"#;
        let mut message = SIGN_CONTEXT.to_vec();
        message.extend_from_slice(old_text.as_bytes());
        let signature = data_encoding::HEXLOWER.encode(&key.sign(&message).to_bytes());
        let signed = SignedManifest { manifest: old_text.into(), signature };
        let v = signed.verify(&key.public()).unwrap();
        assert!(v.manifest.history.is_empty());
        assert_eq!(
            release_notes([&v.manifest], None, 10),
            vec![ReleaseNote {
                version: "0.1.5".into(),
                created_unix: 1791914506,
                notes: "0.1.5 - the fjord range, dressed".into()
            }]
        );
        assert!(!sign(&sample(), &key).unwrap().manifest.contains("history"), "unchanged when empty");
    }

    /// NEWS's list: one entry per version, newest first; a manifest's own notes beat a copy, and notes beat none.
    #[test]
    fn every_release_once_newest_first() {
        let a = Manifest {
            version: "0.1.6".into(),
            notes: "six".into(),
            history: vec![note("0.1.5", "five (copy)"), note("0.1.4", ""), note("bad", "x"), note("0.1.2", "two")],
            ..sample()
        };
        let b = Manifest {
            version: "0.1.5".into(),
            notes: "five".into(),
            history: vec![note("0.1.4", "four")],
            ..sample()
        };
        let all = release_notes([&a, &b], None, 10);
        let got: Vec<(&str, &str)> = all.iter().map(|n| (n.version.as_str(), n.notes.as_str())).collect();
        assert_eq!(got, [("0.1.6", "six"), ("0.1.5", "five"), ("0.1.4", "four"), ("0.1.2", "two")]);
        let v7 = Version::parse("0.1.6").unwrap();
        assert_eq!(release_notes([&a, &b], Some(&v7), 2).len(), 2, "capped, without the excluded one");
        assert_eq!(release_notes([&a, &b], Some(&v7), 10)[0].version, "0.1.5");
        // A new manifest's history is capped in count and note size.
        let many: Vec<Manifest> =
            (0..150).map(|i| Manifest { version: format!("0.0.{i}"), notes: "x".repeat(20_000), ..sample() }).collect();
        let h = history_for(&many, &Version::parse("1.0").unwrap());
        assert_eq!(h.len(), HISTORY_MAX);
        assert!(h.iter().all(|n| n.notes.len() == HISTORY_NOTE_MAX));
        assert_eq!(h[0].version, "0.0.149");
    }

    #[test]
    fn signed_manifest_verifies() {
        let key = SecretKey::from_bytes(&[1; 32]);
        let signed = sign(&sample(), &key).unwrap();
        let ok = signed.verify(&key.public()).unwrap();
        assert_eq!(ok.manifest, sample());
        assert_eq!(ok.version.as_str(), "0.2.0");
        assert_eq!(ok.total_size(), 15);
    }

    #[test]
    fn wrong_key_is_rejected() {
        let key = SecretKey::from_bytes(&[1; 32]);
        let other = SecretKey::from_bytes(&[2; 32]);
        let signed = sign(&sample(), &other).unwrap();
        assert!(signed.verify(&key.public()).is_err());
    }

    #[test]
    fn tampered_manifest_or_signature_is_rejected() {
        let key = SecretKey::from_bytes(&[1; 32]);
        let signed = sign(&sample(), &key).unwrap();

        // One changed hash (a peer trying to slip in a different file).
        let mut forged = signed.clone();
        forged.manifest = forged.manifest.replacen(&"b".repeat(64), &"d".repeat(64), 1);
        assert_ne!(forged.manifest, signed.manifest);
        assert!(forged.verify(&key.public()).is_err());

        // Whitespace only: still not the signed bytes.
        let mut spaced = signed.clone();
        spaced.manifest.push(' ');
        assert!(spaced.verify(&key.public()).is_err());

        // A flipped signature bit, and a malformed one.
        let mut flipped = signed.clone();
        let first = if flipped.signature.starts_with('0') { "1" } else { "0" };
        flipped.signature.replace_range(0..1, first);
        assert!(flipped.verify(&key.public()).is_err());
        let mut short = signed.clone();
        short.signature.truncate(10);
        assert!(short.verify(&key.public()).is_err());
    }

    #[test]
    fn signed_but_invalid_manifests_are_rejected() {
        let key = SecretKey::from_bytes(&[1; 32]);
        let mut bad_path = sample();
        bad_path.files[1].path = "../evil.exe".into();
        assert!(sign(&bad_path, &key).unwrap().verify(&key.public()).is_err());

        let mut no_exe = sample();
        no_exe.exe = "missing.exe".into();
        assert!(sign(&no_exe, &key).unwrap().verify(&key.public()).is_err());

        let mut dup = sample();
        dup.files[1].path = "shardline.EXE".into();
        assert!(sign(&dup, &key).unwrap().verify(&key.public()).is_err());

        let mut future = sample();
        future.format = MANIFEST_FORMAT + 1;
        assert!(sign(&future, &key).unwrap().verify(&key.public()).is_err());
    }

    #[test]
    fn path_safety() {
        for ok in ["SHARDLINE.exe", "assets/data/rules.ron", "assets/ui/a b.png", ".hidden/x"] {
            assert!(safe_rel_path(ok).is_some(), "{ok} rejected");
        }
        for bad in [
            "",
            "/abs",
            "a/../b",
            "./a",
            "a//b",
            "C:/x",
            "a\\b",
            "a/b.",
            "a/b ",
            "CON",
            "assets/nul.txt",
            "com1.ron",
            "x:stream",
            ".shardline/manifest.json",
        ] {
            assert!(safe_rel_path(bad).is_none(), "{bad:?} accepted");
        }
        assert!(safe_rel_path("console.ron").is_some());
        assert!(safe_rel_path("com10.ron").is_some());
    }

    #[test]
    fn hashing_copies_and_verifies_dirs() {
        let dir = crate::testutil::TempDir::new("manifest-hash");
        let src = dir.path().join("src.bin");
        std::fs::write(&src, b"hello shardline").unwrap();
        let (hash, size) = hash_file(&src).unwrap();
        assert_eq!(hash, blake3::hash(b"hello shardline").to_hex().to_string());
        assert_eq!(size, 15);
        let dst = dir.path().join("out/sub/dst.bin");
        assert_eq!(copy_with_hash(&src, &dst).unwrap(), (hash.clone(), 15));

        let manifest = Manifest {
            exe: "out/sub/dst.bin".into(),
            files: vec![FileEntry { path: "out/sub/dst.bin".into(), hash, size: 15 }],
            ..sample()
        };
        verify_dir(dir.path(), &manifest).unwrap();
        std::fs::write(&dst, b"hello SHARDLINE").unwrap();
        assert!(verify_dir(dir.path(), &manifest).is_err(), "a changed file must fail verification");
    }
}
