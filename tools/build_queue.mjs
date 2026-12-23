#!/usr/bin/env node
/**
 * Build queue: lets two cargo builds or test runs go at once on this PC, and up to four while the RAM has room.
 * Each one holds a lock file in C:/vetf-target/queue while it runs; the others wait in line, longest waiting first.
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
 *
 * Test programs run two tests at a time (RUST_TEST_THREADS=2, unless the caller set it): many val_etf tests load the
 * whole game data, and one per CPU thread took 27 GB (2026-12-23). `--test-threads` on the command line still wins.
 *
 * The first in line also waits while less than VETF_BUILD_START_FREE_GB (default 8; 0: never) of RAM is free, though
 * no longer than VETF_BUILD_RAM_WAIT_S (default 600) after a slot came free for it: then it starts anyway.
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
const setting = (name, fallback) => {
  const n = Number.parseFloat(process.env[name]);
  return n >= 0 ? n : fallback;
};
const startFreeGb = setting("VETF_BUILD_START_FREE_GB", 8);
const ramWaitMs = setting("VETF_BUILD_RAM_WAIT_S", 600) * 1000;
const dir = process.env.VETF_BUILD_QUEUE || "C:/vetf-target/queue";
fs.mkdirSync(dir, { recursive: true });
const freeGb = () => os.freemem() / 1024 ** 3;

function alive(pid) {
  try { process.kill(pid, 0); return true; } catch (e) { return e.code === "EPERM"; }
}

// The waiting line: each waiter keeps a `<start ms>-<pid>.ticket` file and touches it while it waits. Only the
// oldest live ticket may take a slot. A ticket counts for nothing once its process is gone, it holds a slot, or it
// was not touched for STALE_MS (its pid may belong to another program by now). Copies of this script from before
// the line (2026-12-23) keep no ticket: the slot locks still hold them to the limit, but one can take a free slot out of turn.
const STALE_MS = 60_000;
const queuedAt = Date.now();
const ticket = path.join(dir, `${queuedAt}-${process.pid}.ticket`);
const dropTicket = () => { try { fs.rmSync(ticket, { force: true }); } catch {} };

function touchTicket() {
  const now = new Date();
  try { fs.utimesSync(ticket, now, now); } catch { try { fs.writeFileSync(ticket, label); } catch { /* next round */ } }
}

/** The pids that hold a slot. */
function holderPids() {
  return fs.readdirSync(dir).filter((f) => f.endsWith(".lock")).map((f) => {
    try { return JSON.parse(fs.readFileSync(path.join(dir, f), "utf8")).pid; } catch { return 0; }
  });
}

/** How many live waiters came before this one. */
function ahead() {
  const older = [];
  for (const f of fs.readdirSync(dir)) {
    const m = /^(\d+)-(\d+)\.ticket$/.exec(f);
    if (!m) continue;
    const at = Number(m[1]), pid = Number(m[2]);
    if (pid === process.pid || at > queuedAt || (at === queuedAt && pid > process.pid)) continue;
    const p = path.join(dir, f);
    try {
      if (!alive(pid)) fs.rmSync(p, { force: true });
      else if (Date.now() - fs.statSync(p).mtimeMs < STALE_MS) older.push(pid);
    } catch { /* it left the line right now */ }
  }
  if (!older.length) return 0;
  const holding = holderPids();
  return older.filter((pid) => !holding.includes(pid)).length;
}

/** Whether a slot is free to take (or its process is gone). */
function slotOpen() {
  for (let i = 0; i < slots; i++) {
    if (i >= baseSlots && freeGb() < minFreeGb) return false;
    try {
      if (!alive(JSON.parse(fs.readFileSync(path.join(dir, `slot-${i}.lock`), "utf8")).pid)) return true;
    } catch (e) {
      if (e.code === "ENOENT") return true; // (else it is being written or removed right now)
    }
  }
  return false;
}

/** When this one first could have started but for the RAM (ms), and whether it said that it no longer waits for it. */
let shortSince = 0;
let gaveUp = false;

/** Whether to hold the start back until more RAM is free. It keeps its place at the front meanwhile. */
function waitForRam() {
  const free = freeGb();
  if (free >= startFreeGb || !slotOpen()) return false;
  if (!shortSince) {
    shortSince = Date.now();
    if (ramWaitMs > 0) {
      console.error(`[build_queue] "${label}" is next, but only ${free.toFixed(1)} GB RAM is free: it waits for ${startFreeGb} GB, at most ${Math.round(ramWaitMs / 1000)} s`);
    }
  }
  if (Date.now() - shortSince < ramWaitMs) return true;
  if (!gaveUp) console.error(`[build_queue] "${label}" starts with ${free.toFixed(1)} GB RAM free: it has waited long enough`);
  gaveUp = true;
  return false;
}

/** Take a slot if it is this one's turn and the RAM has room for it. */
function tryTurn() {
  touchTicket();
  return ahead() || waitForRam() ? null : tryTake();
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
      if (["EPERM", "EACCES", "EBUSY"].includes(e.code)) continue; // Windows: it is being removed right now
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
process.on("exit", dropTicket);
let lock = tryTurn();
if (!lock) {
  if (!shortSince) console.error(`[build_queue] ${holders().length} builds already running (${freeGb().toFixed(1)} GB RAM free) (${holders().join("; ")}); "${label}" waits its turn (${ahead()} ahead)`);
  // Once a second: quicker than the 3 to 5 s of the older copies, so those slip in less often.
  while (!(lock = tryTurn())) await sleep(1000);
  console.error(`[build_queue] "${label}" starts after ${Math.round((Date.now() - queuedAt) / 1000)} s in the queue`);
}
dropTicket();

const release = () => { try { fs.rmSync(lock, { force: true }); } catch {} };
process.on("exit", release);
// The caller's own setting wins; cargo puts CARGO_INCREMENTAL above the profile's.
const env = { CARGO_PROFILE_DEV_INCREMENTAL: "false", RUST_TEST_THREADS: "2", ...process.env };
const child = spawn(cmd[0], cmd.slice(1), { stdio: "inherit", shell: false, windowsHide: true, env });
for (const sig of ["SIGINT", "SIGTERM", "SIGBREAK"]) process.on(sig, () => { child.kill(sig); });
child.on("error", (e) => { console.error(`[build_queue] could not start ${cmd[0]}: ${e.message}`); release(); process.exit(127); });
child.on("exit", (code, signal) => { release(); process.exit(code ?? (signal ? 1 : 0)); });
