//! Fetching files from the swarm: several files at once from several peers, each file resumable (a `.part`
//! grows until it is complete) and checked against its hash before it counts. A peer that sends a file with
//! the wrong content is not asked for that file again; a peer that does not have a file is asked again a
//! little later (it may be downloading it itself).

use crate::manifest::{FileEntry, hash_file};
use crate::proto::{Envelope, Request, Response, read_frame, write_frame};
use anyhow::{Result, anyhow, bail};
use iroh::EndpointId;
use iroh::endpoint::{Connection, RecvStream};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio::task::JoinSet;

/// The peers a download can use (implemented by the launcher core; a test can fake it).
pub trait Swarm: Send + Sync + 'static {
    /// Connected peers worth asking, best first.
    fn candidates(&self) -> Vec<(EndpointId, Connection)>;
    fn swarm_id(&self) -> String;
    /// Bytes arrived from a peer (for the peer list).
    fn received(&self, peer: EndpointId, bytes: u64);
    /// A file is complete and checked: it can be served to others before the install finishes.
    fn completed(&self, hash: &str, path: &Path);
}

/// Live numbers for the UI.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub files_done: AtomicU64,
    pub files_total: AtomicU64,
    /// Bytes that came over the network in this download (resumed bytes don't count).
    pub fetched: AtomicU64,
    pub peers: Mutex<HashSet<EndpointId>>,
}

impl Progress {
    pub fn active_peers(&self) -> usize {
        self.peers.lock().map(|p| p.len()).unwrap_or(0)
    }
}

#[derive(Clone, Debug)]
pub struct FetchOptions {
    /// Files fetched at once from one peer, and in total.
    pub per_peer: usize,
    pub total: usize,
    /// Give up on a file when no peer delivered any of it for this long.
    pub stall_timeout: Duration,
    /// Drop a transfer when no bytes arrived for this long.
    pub idle_timeout: Duration,
    /// Ask a peer that lacked a file again after this long.
    pub retry_after: Duration,
}

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            per_peer: 3,
            total: 8,
            stall_timeout: Duration::from_secs(120),
            idle_timeout: Duration::from_secs(30),
            retry_after: Duration::from_secs(5),
        }
    }
}

#[derive(Debug, Default)]
pub struct FetchReport {
    /// Bytes received over the network, per peer.
    pub from_peers: HashMap<EndpointId, u64>,
}

impl FetchReport {
    pub fn total(&self) -> u64 {
        self.from_peers.values().sum()
    }
}

#[derive(Debug)]
enum FetchError {
    NotFound,
    Refused(String),
    /// The peer's bytes did not match the hash: never ask it for this file again.
    Mismatch,
    Other(anyhow::Error),
}

struct Job {
    entry: FileEntry,
    tried: HashMap<EndpointId, Instant>,
    bad: HashSet<EndpointId>,
    last_progress: Instant,
    last_error: Option<String>,
    in_flight: bool,
    done: bool,
}

/// Fetch `files` into `dir` (as `<hash>`), with `<hash>.part` while in progress.
pub async fn fetch_all(
    swarm: Arc<dyn Swarm>,
    files: Vec<FileEntry>,
    dir: PathBuf,
    progress: Arc<Progress>,
    cancel: Arc<AtomicBool>,
    opts: FetchOptions,
) -> Result<FetchReport> {
    tokio::fs::create_dir_all(&dir).await?;
    let now = Instant::now();
    let mut jobs: Vec<Job> = Vec::new();
    let mut done_bytes = 0u64;
    for entry in files {
        let finished = dir.join(&entry.hash).is_file();
        let part_len = std::fs::metadata(dir.join(format!("{}.part", entry.hash))).map(|m| m.len()).unwrap_or(0);
        done_bytes += if finished { entry.size } else { part_len.min(entry.size) };
        jobs.push(Job {
            entry,
            tried: HashMap::new(),
            bad: HashSet::new(),
            last_progress: now,
            last_error: None,
            in_flight: false,
            done: finished,
        });
    }
    // Big files first, so they overlap with the many small ones.
    jobs.sort_by_key(|j| std::cmp::Reverse(j.entry.size));
    progress.total.store(jobs.iter().map(|j| j.entry.size).sum(), Ordering::Relaxed);
    progress.done.store(done_bytes, Ordering::Relaxed);
    progress.files_total.store(jobs.len() as u64, Ordering::Relaxed);
    progress.files_done.store(jobs.iter().filter(|j| j.done).count() as u64, Ordering::Relaxed);

    let mut report = FetchReport::default();
    let mut tasks: JoinSet<(usize, EndpointId, Result<u64, FetchError>)> = JoinSet::new();
    let mut busy: HashMap<EndpointId, usize> = HashMap::new();
    let swarm_id = swarm.swarm_id();

    loop {
        if jobs.iter().all(|j| j.done) {
            break;
        }
        if cancel.load(Ordering::Relaxed) {
            bail!("the download was cancelled");
        }
        // Hand out work.
        let candidates = swarm.candidates();
        let mut running = tasks.len();
        for (i, job) in jobs.iter_mut().enumerate() {
            if running >= opts.total {
                break;
            }
            if job.done || job.in_flight {
                continue;
            }
            let pick = candidates.iter().find(|(id, _)| {
                busy.get(id).copied().unwrap_or(0) < opts.per_peer
                    && !job.bad.contains(id)
                    && job.tried.get(id).is_none_or(|t| t.elapsed() >= opts.retry_after)
            });
            let Some((peer, conn)) = pick.cloned() else { continue };
            job.in_flight = true;
            *busy.entry(peer).or_default() += 1;
            running += 1;
            if let Ok(mut p) = progress.peers.lock() {
                p.insert(peer);
            }
            let (entry, dir, progress, swarm, swarm_id) =
                (job.entry.clone(), dir.clone(), progress.clone(), swarm.clone(), swarm_id.clone());
            let idle = opts.idle_timeout;
            tasks.spawn(async move {
                let result = fetch_one(&conn, &swarm_id, peer, &entry, &dir, &progress, &*swarm, idle).await;
                (i, peer, result)
            });
        }
        // Give up on files nobody can deliver.
        if let Some(stuck) =
            jobs.iter().find(|j| !j.done && !j.in_flight && j.last_progress.elapsed() >= opts.stall_timeout)
        {
            let why = stuck.last_error.clone().unwrap_or_else(|| "no launcher that has it is online".into());
            bail!("could not get {} from any peer: {why}", stuck.entry.path);
        }

        tokio::select! {
            Some(joined) = tasks.join_next() => {
                let (i, peer, result) = joined.map_err(|e| anyhow!("download task failed: {e}"))?;
                if let Some(n) = busy.get_mut(&peer) {
                    *n = n.saturating_sub(1);
                }
                if let Ok(mut p) = progress.peers.lock()
                    && busy.get(&peer).copied().unwrap_or(0) == 0
                {
                    p.remove(&peer);
                }
                let job = &mut jobs[i];
                job.in_flight = false;
                match result {
                    Ok(bytes) => {
                        *report.from_peers.entry(peer).or_default() += bytes;
                        job.done = true;
                        progress.files_done.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(e) => {
                        job.tried.insert(peer, Instant::now());
                        let short = peer.fmt_short();
                        job.last_error = Some(match e {
                            FetchError::NotFound => format!("{short} does not have it"),
                            FetchError::Refused(why) => format!("{short} refused: {why}"),
                            FetchError::Mismatch => {
                                job.bad.insert(peer);
                                job.last_progress = Instant::now();
                                format!("{short} sent data that does not match the release")
                            }
                            FetchError::Other(e) => {
                                job.last_progress = Instant::now();
                                format!("{short}: {e}")
                            }
                        });
                    }
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(200)) => {}
        }
    }
    Ok(report)
}

async fn open_request(conn: &Connection, swarm: &str, request: Request) -> Result<(Response, RecvStream)> {
    let (mut send, mut recv) = conn.open_bi().await?;
    write_frame(&mut send, &Envelope { swarm: swarm.to_string(), request }).await?;
    send.finish()?;
    let response = read_frame(&mut recv).await?;
    Ok((response, recv))
}

/// One request/response exchange with a peer (no trailing data).
pub async fn ask(conn: &Connection, swarm: &str, request: Request) -> Result<Response> {
    Ok(open_request(conn, swarm, request).await?.0)
}

#[allow(clippy::too_many_arguments)]
async fn fetch_one(
    conn: &Connection,
    swarm_id: &str,
    peer: EndpointId,
    entry: &FileEntry,
    dir: &Path,
    progress: &Progress,
    swarm: &dyn Swarm,
    idle: Duration,
) -> Result<u64, FetchError> {
    let finished = dir.join(&entry.hash);
    let part = dir.join(format!("{}.part", entry.hash));
    let mut offset = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    if offset > entry.size {
        progress.done.fetch_sub(entry.size, Ordering::Relaxed);
        let _ = tokio::fs::remove_file(&part).await;
        offset = 0;
    }
    let mut received = 0u64;
    if offset < entry.size {
        let request = Request::GetFile { hash: entry.hash.clone(), offset };
        let (response, mut recv) = tokio::time::timeout(idle, open_request(conn, swarm_id, request))
            .await
            .map_err(|_| FetchError::Other(anyhow!("no answer")))?
            .map_err(FetchError::Other)?;
        match response {
            Response::File { size } if size == entry.size => {}
            Response::File { .. } => return Err(FetchError::Mismatch),
            Response::NotFound => return Err(FetchError::NotFound),
            Response::Refused(why) => return Err(FetchError::Refused(why)),
            other => return Err(FetchError::Other(anyhow!("unexpected answer {other:?}"))),
        }
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&part)
            .await
            .map_err(|e| FetchError::Other(e.into()))?;
        loop {
            let chunk = tokio::time::timeout(idle, recv.read_chunk(256 * 1024))
                .await
                .map_err(|_| FetchError::Other(anyhow!("the transfer stalled")))?
                .map_err(|e| FetchError::Other(e.into()))?;
            let Some(chunk) = chunk else { break };
            let n = chunk.len() as u64;
            if offset + n > entry.size {
                return Err(FetchError::Mismatch);
            }
            file.write_all(&chunk).await.map_err(|e| FetchError::Other(e.into()))?;
            offset += n;
            received += n;
            progress.done.fetch_add(n, Ordering::Relaxed);
            progress.fetched.fetch_add(n, Ordering::Relaxed);
            swarm.received(peer, n);
        }
        file.flush().await.map_err(|e| FetchError::Other(e.into()))?;
        drop(file);
        if offset < entry.size {
            // Kept: the next attempt resumes from here.
            return Err(FetchError::Other(anyhow!("the transfer ended early")));
        }
    }
    let check = part.clone();
    let (hash, size) = tokio::task::spawn_blocking(move || hash_file(&check))
        .await
        .map_err(|e| FetchError::Other(e.into()))?
        .map_err(|e| FetchError::Other(e.into()))?;
    if hash != entry.hash || size != entry.size {
        let _ = tokio::fs::remove_file(&part).await;
        progress.done.fetch_sub(size.min(entry.size), Ordering::Relaxed);
        return Err(FetchError::Mismatch);
    }
    tokio::fs::rename(&part, &finished).await.map_err(|e| FetchError::Other(e.into()))?;
    swarm.completed(&entry.hash, &finished);
    Ok(received)
}
