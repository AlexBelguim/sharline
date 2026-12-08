//! A fly-through's run-time pieces: the frame folder, the PNG writer threads (a picture comes back from the GPU, a
//! thread writes it while the next frame renders), the eye's clearance from walls and terrain along the path, and the
//! `flythrough.json` the encoder (`tools/flythrough_encode.mjs`) reads. The frame loop itself is in `run.rs`.

use super::flypath::Pose;
use super::job::{EncodeSettings, Plan, PlannedFly};
use super::view::{self, View};
use bevy::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The camera for a pose of the path, on a picture `aspect` wide.
pub fn pose_view(pose: &Pose, aspect: f32) -> View {
    let (eye, target) = (view::design_to_bevy(pose.eye), view::design_to_bevy(pose.look));
    View {
        transform: view::look(eye, target),
        vfov: view::vertical_fov(pose.fov, aspect),
        far: 0.0,
        eye: pose.eye,
        target: pose.look,
        ortho: None,
    }
}

/// Make the frame folder and take away this fly-through's old frames (a shorter run must not leave stale ones at
/// the end of the sequence) and its old `flythrough.json`.
pub fn prepare_dir(fly: &PlannedFly) -> Result<(), String> {
    std::fs::create_dir_all(&fly.dir).map_err(|e| format!("{}: {e}", fly.dir.display()))?;
    let prefix = format!("{}_", fly.name);
    let entries = std::fs::read_dir(&fly.dir).map_err(|e| format!("{}: {e}", fly.dir.display()))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let frame = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".png"))
            .is_some_and(|n| n.len() == 5 && n.bytes().all(|b| b.is_ascii_digit()));
        if frame {
            std::fs::remove_file(entry.path()).map_err(|e| format!("{}: {e}", entry.path().display()))?;
        }
    }
    let _ = std::fs::remove_file(manifest_path(fly));
    Ok(())
}

pub fn manifest_path(fly: &PlannedFly) -> PathBuf {
    fly.dir.join(format!("{}.json", fly.name))
}

/// Where along the path the eye comes within `clearance` of something solid (walls, glass, terrain) or passes
/// through it between two frames: one line per stretch, with its times and where it starts.
pub fn clearance(
    world: &vetf_sim::movement::collision::CollisionWorld,
    fly: &PlannedFly,
    clearance: f32,
) -> Vec<String> {
    let n = fly.frames();
    let mut out = Vec::new();
    let mut open: Option<(f32, Vec3, &'static str)> = None;
    let mut last_t = 0.0;
    let mut prev: Option<Vec3> = None;
    let offsets = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
    let close = |open: &mut Option<(f32, Vec3, &'static str)>, end: f32, out: &mut Vec<String>| {
        if let Some((t0, at, what)) = open.take() {
            out.push(format!("{t0:.1}-{end:.1} s: the eye {what} (from design {:.1}, {:.1}, {:.1})", at.x, at.y, at.z));
        }
    };
    for k in 0..n {
        let t = fly.time(k);
        let pose = fly.path.at(t);
        let eye = view::design_to_bevy(pose.eye);
        let what = if world.solid_at(eye) {
            Some("is inside geometry")
        } else if prev.is_some_and(|p| !world.line_of_sight(p, eye)) {
            Some("passes through a wall or the ground")
        } else if offsets[1..].iter().any(|o| world.solid_at(eye + *o * clearance)) {
            Some("comes too close to geometry")
        } else {
            None
        };
        let same = matches!((what, open), (Some(w), Some((_, _, cur))) if cur == w);
        if !same {
            close(&mut open, last_t, &mut out);
            if let Some(w) = what {
                open = Some((t, pose.eye, w));
            }
        }
        last_t = t;
        prev = Some(eye);
    }
    close(&mut open, last_t, &mut out);
    out
}

/// The PNG writers: pictures go in with their frame number, threads write them as `<name>_<k>.png`.
pub struct Writers {
    tx: Option<SyncSender<(u32, Image)>>,
    threads: Vec<JoinHandle<()>>,
    /// Pictures asked of the GPU, pictures back from it, and pictures written.
    pub asked: u32,
    pub received: Arc<AtomicU32>,
    pub written: Arc<AtomicU32>,
    pub errors: Arc<Mutex<Vec<String>>>,
}

impl Writers {
    pub fn start(fly: &PlannedFly, threads: u32, queue: u32) -> Writers {
        let (tx, rx) = sync_channel::<(u32, Image)>(queue.max(1) as usize);
        let rx: Arc<Mutex<Receiver<(u32, Image)>>> = Arc::new(Mutex::new(rx));
        let written = Arc::new(AtomicU32::new(0));
        let errors = Arc::new(Mutex::new(Vec::new()));
        let handles = (0..threads.max(1))
            .map(|_| {
                let (rx, written, errors) = (rx.clone(), written.clone(), errors.clone());
                let (dir, fly) = (fly.dir.clone(), fly.clone());
                std::thread::spawn(move || {
                    loop {
                        let next = rx.lock().map(|r| r.recv());
                        let Ok(Ok((k, image))) = next else { break };
                        let path = dir.join(fly.frame_file(k));
                        match write_png(&image, &path) {
                            Ok(()) => {
                                written.fetch_add(1, Ordering::Relaxed);
                            }
                            Err(e) => {
                                if let Ok(mut errs) = errors.lock() {
                                    errs.push(format!("frame {k}: {e}"));
                                }
                            }
                        }
                    }
                })
            })
            .collect();
        Writers { tx: Some(tx), threads: handles, asked: 0, received: Arc::new(AtomicU32::new(0)), written, errors }
    }

    /// Hand a picture to the writers (waits while the queue is full).
    pub fn send(&self, k: u32, image: Image) {
        self.received.fetch_add(1, Ordering::Relaxed);
        if let Some(tx) = &self.tx
            && tx.send((k, image)).is_err()
            && let Ok(mut errs) = self.errors.lock()
        {
            errs.push(format!("frame {k}: the writers stopped"));
        }
    }

    pub fn received(&self) -> u32 {
        self.received.load(Ordering::Relaxed)
    }

    pub fn written(&self) -> u32 {
        self.written.load(Ordering::Relaxed)
    }

    pub fn failed(&self) -> usize {
        self.errors.lock().map_or(0, |e| e.len())
    }

    /// Every picture asked for is back and written (or failed).
    pub fn drained(&self) -> bool {
        self.received() >= self.asked && self.written() as usize + self.failed() >= self.asked as usize
    }

    /// Close the queue and wait for the threads; the errors.
    pub fn finish(mut self) -> Vec<String> {
        self.tx = None;
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
        self.errors.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

/// Write `image` as an RGB PNG.
fn write_png(image: &Image, path: &Path) -> Result<(), String> {
    let rgb = image.clone().try_into_dynamic().map_err(|e| format!("unreadable picture: {e:?}"))?.to_rgb8();
    rgb.save(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The fly-through's run, while it renders.
#[derive(Resource, Default)]
pub struct FlyOut {
    pub writers: Option<Writers>,
    /// When the first frame was asked for (wall clock), and the game clock's instant for the video's 0 s.
    pub started: Option<std::time::Instant>,
    pub base: Option<bevy::platform::time::Instant>,
    /// Where the eye is too close to or inside geometry (from the clearance check).
    pub clip_warnings: Vec<String>,
    /// Steps that waited for a pipeline or an asset, and the longest wait (s).
    pub waited_steps: u32,
    pub longest_wait_s: f32,
    pub error: Option<String>,
}

/// `flythrough.json` (named after the fly-through) in the frame folder: what the encoder needs.
#[derive(Debug, Clone, Serialize)]
pub struct Manifest {
    pub map: String,
    pub name: String,
    pub fps: f32,
    pub frames: u32,
    pub seconds: f32,
    pub size: [u32; 2],
    /// The frames' file pattern in `dir` (`<name>_%05d.png`, from 0).
    pub pattern: String,
    pub dir: String,
    /// The MP4 to write (absolute).
    pub video: String,
    pub tick_from: u32,
    pub tick_to: u32,
    pub clip_warnings: Vec<String>,
    pub encode: EncodeSettings,
}

impl Manifest {
    pub fn of(plan: &Plan, fly: &PlannedFly, hz: f32, encode: &EncodeSettings, clip: &[String]) -> Manifest {
        let frames = fly.frames();
        Manifest {
            map: plan.map.clone(),
            name: fly.name.clone(),
            fps: fly.fps,
            frames,
            seconds: frames as f32 / fly.fps,
            size: [plan.size.0, plan.size.1],
            pattern: fly.pattern(),
            dir: fly.dir.display().to_string(),
            video: fly.video.display().to_string(),
            tick_from: fly.tick,
            tick_to: fly.tick_at(fly.path.seconds(), hz),
            clip_warnings: clip.to_vec(),
            encode: encode.clone(),
        }
    }

    pub fn write(&self, fly: &PlannedFly) -> Result<(), String> {
        let path = manifest_path(fly);
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }
}
