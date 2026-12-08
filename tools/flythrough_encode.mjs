#!/usr/bin/env node
// Encodes a capture fly-through's frames into an MP4 that plays on a phone (design/systems/CAPTURE_MODE.md,
// "Fly-throughs"): H.264 (h264_nvenc if it works, else libx264 in two passes), yuv420p, BT.709, +faststart, at the
// frames' rate, sized to the manifest's target. The game writes the frames and the manifest
// (`<frames>/<name>.json`, numbers from game/assets/data/capture/settings.ron `flythrough.encode`); this reads it.
//
//   node tools/flythrough_encode.mjs <manifest.json | frame folder | map id> [--name flythrough] [--keep]
//
// Run it through the GPU slot:
//   node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "flythrough encode" -- \
//     node tools/flythrough_encode.mjs hullfall
//
// After a good encode the frames and the manifest are deleted (and the frame folder, if nothing else is in it);
// --keep leaves them. Exit codes: 0 written; 2 bad arguments or missing frames; 3 every encoder failed or the video
// came out of the size range.

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const FRAMES_ROOT = "C:/vetf-target/cap/frames";

function die(code, msg) {
  console.error(`flythrough_encode: ${msg}`);
  process.exit(code);
}

const args = process.argv.slice(2);
let target = null;
let name = "flythrough";
let keep = false;
for (let i = 0; i < args.length; i++) {
  const a = args[i];
  if (a === "--keep") keep = true;
  else if (a === "--name") name = args[++i];
  else if (a.startsWith("--")) die(2, `unknown argument ${a}`);
  else target = a;
}
if (!target) die(2, "give a manifest, a frame folder or a map id");

let manifestPath;
if (target.endsWith(".json")) manifestPath = target;
else if (fs.existsSync(target) && fs.statSync(target).isDirectory()) manifestPath = path.join(target, `${name}.json`);
else manifestPath = path.join(FRAMES_ROOT, target, `${name}.json`);
if (!fs.existsSync(manifestPath)) die(2, `${manifestPath}: no manifest (did the capture finish?)`);
const m = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
const enc = m.encode;

const frame = (k) => path.join(m.dir, m.pattern.replace("%05d", String(k).padStart(5, "0")));
const missing = [];
for (let k = 0; k < m.frames; k++) if (!fs.existsSync(frame(k))) missing.push(k);
if (missing.length) die(2, `${missing.length} of ${m.frames} frames are missing (first: ${frame(missing[0])})`);

const seconds = m.frames / m.fps;
const gop = Math.max(1, Math.round(enc.keyframe_s * m.fps));
const input = ["-framerate", String(m.fps), "-start_number", "0", "-i", path.join(m.dir, m.pattern)];
const output = [
  "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
  "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv",
  "-pix_fmt", "yuv420p", "-r", String(m.fps), "-g", String(gop), "-an", "-movflags", "+faststart",
];
const rate = (kbps) => [
  "-b:v", `${Math.round(kbps)}k`,
  "-maxrate", `${Math.round(kbps * enc.maxrate_x)}k`,
  "-bufsize", `${Math.round(kbps * enc.bufsize_s)}k`,
];

function ffmpeg(list) {
  const r = spawnSync(enc.ffmpeg, ["-y", "-hide_banner", "-loglevel", "error", ...list], { stdio: ["ignore", "inherit", "pipe"] });
  return { ok: r.status === 0, err: (r.stderr || "").toString().trim() };
}

function encode(codec, kbps, out) {
  if (codec === "h264_nvenc") {
    return ffmpeg([...input, "-c:v", "h264_nvenc", "-preset", "p7", "-tune", "hq", "-profile:v", "high",
      "-rc", "vbr", "-multipass", "fullres", "-rc-lookahead", "32", "-spatial-aq", "1", "-temporal-aq", "1",
      "-bf", "3", ...rate(kbps), ...output, out]);
  }
  if (codec === "libx264") {
    const log = path.join(os.tmpdir(), `vetf_x264_${process.pid}`);
    const common = [...input, "-c:v", "libx264", "-preset", "slow", "-profile:v", "high", ...rate(kbps), ...output];
    const p1 = ffmpeg([...common.filter((a) => a !== "+faststart" && a !== "-movflags"), "-pass", "1", "-passlogfile", log, "-f", "mp4", os.platform() === "win32" ? "NUL" : "/dev/null"]);
    if (!p1.ok) return p1;
    const p2 = ffmpeg([...common, "-pass", "2", "-passlogfile", log, out]);
    for (const f of fs.readdirSync(os.tmpdir()).filter((f) => f.startsWith(path.basename(log)))) {
      fs.rmSync(path.join(os.tmpdir(), f), { force: true });
    }
    return p2;
  }
  return { ok: false, err: `unknown encoder ${codec}` };
}

fs.mkdirSync(path.dirname(m.video), { recursive: true });
const part = m.video.replace(/\.mp4$/i, "") + ".part.mp4";
const MB = 1e6;
let kbps = (enc.target_mb * MB * 8) / 1000 / seconds * 0.97;
let used = null;
let size = 0;
for (const codec of enc.codecs) {
  let r = encode(codec, kbps, part);
  if (!r.ok) {
    console.error(`flythrough_encode: ${codec} failed${r.err ? `: ${r.err.split("\n").slice(-3).join(" / ")}` : ""}`);
    continue;
  }
  size = fs.statSync(part).size / MB;
  if (size < enc.min_mb || size > enc.max_mb) {
    // one more go at a rate corrected by how far off this one was
    kbps *= enc.target_mb / Math.max(size, 0.1);
    console.error(`flythrough_encode: ${codec} gave ${size.toFixed(1)} MB; again at ${Math.round(kbps)} kb/s`);
    r = encode(codec, kbps, part);
    if (!r.ok) continue;
    size = fs.statSync(part).size / MB;
  }
  used = codec;
  break;
}
if (!used) die(3, "no encoder worked");
if (size < enc.min_mb || size > enc.max_mb) {
  console.error(`flythrough_encode: ${size.toFixed(1)} MB is outside ${enc.min_mb}..${enc.max_mb} MB (kept anyway)`);
}
fs.renameSync(part, m.video);

// check what came out
const probe = spawnSync(path.join(path.dirname(enc.ffmpeg), "ffprobe.exe"), [
  "-v", "error", "-select_streams", "v:0", "-count_packets",
  "-show_entries", "stream=codec_name,width,height,pix_fmt,nb_read_packets:format=duration",
  "-of", "json", m.video,
]);
let info = {};
try {
  const j = JSON.parse(probe.stdout.toString());
  info = { ...j.streams?.[0], duration: Number(j.format?.duration) };
} catch {
  info = {};
}
if (info.nb_read_packets && Number(info.nb_read_packets) !== m.frames) {
  die(3, `the video has ${info.nb_read_packets} frames, the capture ${m.frames}: frames kept`);
}

if (!keep) {
  for (let k = 0; k < m.frames; k++) fs.rmSync(frame(k), { force: true });
  fs.rmSync(manifestPath, { force: true });
  for (const sidecar of ["capture.json", "capture.md"]) fs.rmSync(path.join(m.dir, sidecar), { force: true });
  try {
    if (fs.readdirSync(m.dir).length === 0) fs.rmdirSync(m.dir);
  } catch {
    // the folder is not empty or already gone
  }
}
console.log(JSON.stringify({
  video: m.video, encoder: used, mb: Number(size.toFixed(2)), seconds: Number(seconds.toFixed(2)),
  frames: m.frames, fps: m.fps, size: m.size, codec: info.codec_name, pix_fmt: info.pix_fmt,
  frames_deleted: !keep,
}));
