#!/usr/bin/env node
/**
 * Build-time benchmark: how long the edit-build loop takes for the kinds of change agents make.
 *
 *   node tools/build_bench.mjs --label baseline-dev [--profile dev|release|playtest] [--target C:/vetf-target/bench-dev]
 *       [--package val_etf] [--features dev-reload] [--clean] [--only noop,code,map_art,lighting,dressing]
 *
 * Run it inside ONE build-queue slot so every scenario is timed without waiting in the queue:
 *   node tools/build_queue.mjs --label "build bench" -- node F:/git/host-agent/tools/with-slot.mjs --cpu \
 *     --label "build bench" -- node tools/build_bench.mjs --label baseline-dev --clean
 *
 * Scenarios (each "touches" a file: only its modified time changes, never its content, so nobody's work is touched):
 *   clean     a fresh target folder (only with --clean; the folder must be under C:/vetf-target/bench-*)
 *   noop      nothing changed
 *   code      a small Rust change in the game crate (val_etf/src/scoreboard.rs)
 *   map_art   a map's geometry code (maps/rimewell/art/src/lib.rs)
 *   sim       a change in the deterministic sim (vetf_sim/src/streak.rs): rebuilds every crate above it
 *   lighting  assets/data/lighting.ron (embedded as a fallback by vetf_art, so cargo tracks it)
 *   gamedata  assets/data/movement.ron (one of the data files vetf_sim::data embeds)
 *   dressing  a dressing sector (assets/maps/rimewell/dressing/camp.ron): read at run time, should cost nothing
 *
 * Results: tools/build_bench/<label>.json and a line per scenario on stdout. Seconds are wall-clock.
 */
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import url from "node:url";

const repo = path.resolve(path.dirname(url.fileURLToPath(import.meta.url)), "..");
const game = path.join(repo, "game");
const argv = process.argv.slice(2);
const opt = (name, dflt) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 ? argv[i + 1] : dflt;
};
const flag = (name) => argv.includes(`--${name}`);

const label = opt("label", "bench");
const profile = opt("profile", "dev");
const target = opt("target", `C:/vetf-target/bench-${profile}`);
const pkg = opt("package", "val_etf");
const features = opt("features", "");
const only = opt("only", "");
const clean = flag("clean");

const SCENARIOS = {
  noop: null,
  code: "game/crates/val_etf/src/scoreboard.rs",
  map_art: "game/crates/maps/rimewell/art/src/lib.rs",
  sim: "game/crates/vetf_sim/src/streak.rs",
  lighting: "game/assets/data/lighting.ron",
  gamedata: "game/assets/data/movement.ron",
  dressing: "game/assets/maps/rimewell/dressing/camp.ron",
};
const order = only ? only.split(",") : Object.keys(SCENARIOS);

function cargo() {
  const args = ["build", "-p", pkg];
  if (profile === "release") args.push("--release");
  else if (profile !== "dev") args.push("--profile", profile);
  if (features) args.push("--features", features);
  const t0 = Date.now();
  const r = spawnSync("cargo", args, {
    cwd: game,
    env: { ...process.env, CARGO_TARGET_DIR: target, CARGO_TERM_COLOR: "never" },
    encoding: "utf8",
    shell: false,
    maxBuffer: 64 * 1024 * 1024,
  });
  const secs = (Date.now() - t0) / 1000;
  const out = `${r.stdout || ""}${r.stderr || ""}`;
  const compiled = [...out.matchAll(/^\s*Compiling (\S+)/gm)].map((m) => m[1]);
  if (r.status !== 0) {
    console.error(out.slice(-4000));
    throw new Error(`cargo failed (${r.status})`);
  }
  return { secs, compiled };
}

function touch(rel) {
  const p = path.join(repo, rel);
  const now = new Date();
  fs.utimesSync(p, now, now);
}

const results = { label, profile, target, package: pkg, features, when: new Date().toISOString(), scenarios: [] };
if (clean) {
  if (!/^C:\/vetf-target\/bench-/i.test(target.replace(/\\/g, "/"))) {
    console.error("--clean only deletes a target under C:/vetf-target/bench-*");
    process.exit(2);
  }
  fs.rmSync(target, { recursive: true, force: true });
  const r = cargo();
  results.scenarios.push({ name: "clean", ...r, crates: r.compiled.length });
  console.log(`clean     ${r.secs.toFixed(1)} s  (${r.compiled.length} crates)`);
} else {
  cargo(); // warm: bring the folder up to date first, untimed
}
for (const name of order) {
  if (!(name in SCENARIOS)) {
    console.error(`unknown scenario ${name}`);
    process.exit(2);
  }
  if (SCENARIOS[name]) touch(SCENARIOS[name]);
  const r = cargo();
  results.scenarios.push({ name, file: SCENARIOS[name], secs: r.secs, crates: r.compiled.length, compiled: r.compiled });
  console.log(`${name.padEnd(9)} ${r.secs.toFixed(1)} s  (${r.compiled.join(", ") || "nothing rebuilt"})`);
}
const outDir = path.join(repo, "tools", "build_bench");
fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(path.join(outDir, `${label}.json`), JSON.stringify(results, null, 2));
console.log(`results: tools/build_bench/${label}.json`);
