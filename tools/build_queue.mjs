#!/usr/bin/env node
/**
 * Build queue: lets two cargo builds or test runs go at once on this PC, and up to four while the RAM has room.
 * Each one holds a lock file in C:/vetf-target/queue while it runs; the others wait their turn.
 *
 *   node tools/build_queue.mjs --label "hullfall build" -- <command> [args...]
 *
 * Wrap the whole host-agent command with it, so the job shows on the agent's page only once it builds:
 *   node tools/build_queue.mjs --label "x" -- node F:/git/host-agent/tools/with-slot.mjs --cpu --label "x" -- cargo build ...
 *
 * Why: each val_etf rustc takes 3 GB or more, and this PC has 32 GB; seven builds at once page to disk
 * and every one of them crawls. The exit code is the command's. A lock whose process is gone is freed.
 *
 * Dev and test builds run without cargo's incremental cache: it grew to 10-28 GB per target folder and filled C:
 * (2026-12-23). The playtest profile keeps its own. To build with it: CARGO_INCREMENTAL=1 (or
 * CARGO_PROFILE_DEV_INCREMENTAL=true) in the environment; to drop the default, remove `env` below.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const args = process.argv.slice(2);
const sep = args.indexOf("--");
if (sep < 0 || sep === args.length - 1) {
  console.error('usage: node tools/build_queue.mjs [--label "..."] -- <command> [args...]');
  process.exit(2);
}
const opts = args.slice(0, sep);
const cmd = args.slice(sep + 1);
const li = opts.indexOf("--label");
const label = li >= 0 ? opts[li + 1] : cmd.join(" ").slice(0, 80);
// Up to VETF_BUILD_SLOTS (default 4) at once, but only the first VETF_BUILD_BASE_SLOTS (default 2) are always
// open: a slot past them is taken only while at least VETF_BUILD_MIN_FREE_GB (default 6) of RAM is free, so a
// third or fourth build never pushes the PC into paging.
const slots = Math.max(1, Number(process.env.VETF_BUILD_SLOTS) || 4);
const baseSlots = Math.min(slots, Math.max(1, Number(process.env.VETF_BUILD_BASE_SLOTS) || 2));
const minFreeGb = Number(process.env.VETF_BUILD_MIN_FREE_GB) || 6;
const dir = process.env.VETF_BUILD_QUEUE || "C:/vetf-target/queue";
fs.mkdirSync(dir, { recursive: true });
const freeGb = () => os.freemem() / 1024 ** 3;

function alive(pid) {
  try { process.kill(pid, 0); return true; } catch (e) { return e.code === "EPERM"; }
}

/** Try every slot once; returns the lock path taken, or null. */
function tryTake() {
  for (let i = 0; i < slots; i++) {
    if (i >= baseSlots && freeGb() < minFreeGb) break; // extra slots only while the RAM has room
    const p = path.join(dir, `slot-${i}.lock`);
    try {
      fs.writeFileSync(p, JSON.stringify({ pid: process.pid, label, since: new Date().toISOString() }), { flag: "wx" });
      return p;
    } catch (e) {
      if (e.code !== "EEXIST") throw e;
      try {
        const held = JSON.parse(fs.readFileSync(p, "utf8"));
        if (!alive(held.pid)) fs.rmSync(p, { force: true }); // stale: its process is gone; taken next round
      } catch { /* being written or removed right now */ }
    }
  }
  return null;
}

function holders() {
  return fs.readdirSync(dir).filter((f) => f.endsWith(".lock")).map((f) => {
    try { return JSON.parse(fs.readFileSync(path.join(dir, f), "utf8")).label; } catch { return "?"; }
  });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let lock = tryTake();
if (!lock) {
  console.error(`[build_queue] ${holders().length} builds already running (${freeGb().toFixed(1)} GB RAM free) (${holders().join("; ")}); "${label}" waits its turn`);
  const start = Date.now();
  while (!(lock = tryTake())) await sleep(3000 + Math.random() * 2000);
  console.error(`[build_queue] "${label}" starts after ${Math.round((Date.now() - start) / 1000)} s in the queue`);
}

const release = () => { try { fs.rmSync(lock, { force: true }); } catch {} };
process.on("exit", release);
// The caller's own setting wins; cargo puts CARGO_INCREMENTAL above the profile's.
const env = { CARGO_PROFILE_DEV_INCREMENTAL: "false", ...process.env };
const child = spawn(cmd[0], cmd.slice(1), { stdio: "inherit", shell: false, windowsHide: true, env });
for (const sig of ["SIGINT", "SIGTERM", "SIGBREAK"]) process.on(sig, () => { child.kill(sig); });
child.on("error", (e) => { console.error(`[build_queue] could not start ${cmd[0]}: ${e.message}`); release(); process.exit(127); });
child.on("exit", (code, signal) => { release(); process.exit(code ?? (signal ? 1 : 0)); });
