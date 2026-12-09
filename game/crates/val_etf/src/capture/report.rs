//! The sidecar a capture writes next to its pictures: `capture.json` (for tools and agents) and `capture.md` (for a
//! person), listing what was captured, in which state and from where, and anything that went wrong.

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Default)]
pub struct ShotReport {
    pub name: String,
    /// The picture's file name in the out folder (none when it failed).
    pub file: Option<String>,
    pub ok: bool,
    pub error: Option<String>,
    /// A warning that did not stop the shot (e.g. the picture is one flat colour).
    pub warning: Option<String>,
    pub standard: bool,
    pub note: String,
    pub tick: u32,
    pub states: BTreeMap<String, String>,
    /// Design frame (x east, y north, z up).
    pub eye: [f32; 3],
    pub look_at: [f32; 3],
    /// Horizontal field of view, degrees.
    pub fov: f32,
    /// An orthographic view's width in metres (then `fov` means nothing).
    pub ortho_m: Option<f32>,
    /// The fog over the map's own: `off`, `x3` (none: the map's).
    pub fog: Option<String>,
    /// Frames rendered from placing the camera to taking the picture, and how long that took (s).
    pub frames: u32,
    pub secs: f32,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Report {
    pub map: String,
    /// The job file, or how the job was given.
    pub source: String,
    /// Seconds since 1970 (UTC).
    pub started_at: u64,
    pub finished_at: u64,
    /// How many times a serve session has run this job (re-runs after a data change count up).
    pub run: u32,
    pub ok: bool,
    pub exit_code: u8,
    pub size: [u32; 2],
    pub lighting: Option<String>,
    pub quality: Option<String>,
    pub shadows: Option<String>,
    pub out: String,
    pub shots: Vec<ShotReport>,
    pub errors: Vec<String>,
    /// Who asked for the job (`agent` in the job).
    pub agent: Option<String>,
    /// What the picture shows but should not: a kit id the kit does not have yet (drawn as its fallback or the
    /// striped request box), a setting out of range, a dressing file that did not load.
    pub warnings: Vec<String>,
    /// Whether the level on screen was kept (a dressing or kit change: only the changed chunks were rebuilt).
    pub level_kept: bool,
    /// From the job's start to its last picture (s).
    pub seconds: f32,
    /// The job's fly-through, if it rendered one.
    pub flythrough: Option<FlyReport>,
}

/// A fly-through's frames.
#[derive(Debug, Clone, Serialize, Default)]
pub struct FlyReport {
    pub name: String,
    pub ok: bool,
    pub error: Option<String>,
    /// The frame folder, the frames' pattern in it, how many were written of how many.
    pub dir: String,
    pub pattern: String,
    pub frames: u32,
    pub written: u32,
    pub fps: f32,
    pub seconds: f32,
    /// The MP4 `tools/flythrough_encode.mjs` writes from the frames.
    pub video: String,
    pub tick_from: u32,
    pub tick_to: u32,
    pub note: String,
    /// Where the eye comes too close to, or goes into, walls and terrain.
    pub clip_warnings: Vec<String>,
    /// Steps that had to wait for a shader or an asset, the longest wait, and the whole render (s).
    pub waited_steps: u32,
    pub longest_wait_s: f32,
    pub render_s: f32,
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Report {
    pub fn markdown(&self) -> String {
        let mut s = format!("# Capture: {}\n\n", self.map);
        s += &format!(
            "- result: **{}** (exit code {})\n- source: `{}`\n- size: {} x {}\n- lighting: {}, quality: {}, shadows: {}\n- run: {}\n\n",
            if self.ok { "ok" } else { "FAILED" },
            self.exit_code,
            self.source,
            self.size[0],
            self.size[1],
            self.lighting.as_deref().unwrap_or("default"),
            self.quality.as_deref().unwrap_or("default"),
            self.shadows.as_deref().unwrap_or("default"),
            self.run,
        );
        for e in &self.errors {
            s += &format!("**Error:** {e}\n\n");
        }
        s += "| shot | picture | tick | states | eye (x, y, z) | looking at | fov | note |\n";
        s += "|---|---|---|---|---|---|---|---|\n";
        for r in &self.shots {
            let states: Vec<String> = r.states.iter().map(|(k, v)| format!("{k}={v}")).collect();
            let pic = match (&r.file, &r.error) {
                (Some(f), _) => format!("[{f}]({f})"),
                (None, Some(e)) => format!("failed: {e}"),
                (None, None) => "failed".into(),
            };
            let note = match &r.warning {
                Some(w) => format!("{} (warning: {w})", r.note),
                None => r.note.clone(),
            };
            let mut view = match r.ortho_m {
                Some(w) => format!("ortho {w:.0} m"),
                None => format!("{:.0}", r.fov),
            };
            if let Some(f) = &r.fog {
                view += &format!(", fog {f}");
            }
            s += &format!(
                "| {} | {} | {} | {} | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1} | {} | {} |\n",
                r.name,
                pic,
                r.tick,
                states.join(" "),
                r.eye[0],
                r.eye[1],
                r.eye[2],
                r.look_at[0],
                r.look_at[1],
                r.look_at[2],
                view,
                note.replace('|', "/"),
            );
        }
        if let Some(f) = &self.flythrough {
            s += &format!(
                "\n## Fly-through {}\n\n- result: **{}**{}\n- frames: {} of {} at {} fps ({:.1} s), `{}` in `{}`\n\
                 - video (after `node tools/flythrough_encode.mjs`): `{}`\n- ticks {} to {}\n\
                 - steps that waited for a shader or an asset: {} (longest {:.1} s); render {:.0} s\n",
                f.name,
                if f.ok { "ok" } else { "FAILED" },
                f.error.as_ref().map(|e| format!(": {e}")).unwrap_or_default(),
                f.written,
                f.frames,
                f.fps,
                f.seconds,
                f.pattern,
                f.dir,
                f.video,
                f.tick_from,
                f.tick_to,
                f.waited_steps,
                f.longest_wait_s,
                f.render_s,
            );
            if !f.note.is_empty() {
                s += &format!("- {}\n", f.note);
            }
            if !f.clip_warnings.is_empty() {
                s += "\n**The eye near or in geometry:**\n\n";
                for w in &f.clip_warnings {
                    s += &format!("- {w}\n");
                }
            }
        }
        s
    }

    /// `capture.json` and `capture.md` in `dir`.
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        self.write_json(&dir.join("capture.json"))?;
        let md = dir.join("capture.md");
        std::fs::write(&md, self.markdown()).map_err(|e| format!("{}: {e}", md.display()))
    }

    pub fn write_json(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    }
}
