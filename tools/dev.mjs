#!/usr/bin/env node
/**
 * One entry point for the development loop (docs/dev/WORKFLOW.md). Every cargo command goes through the build queue
 * and the host agent's CPU slot; every game run that renders goes through the GPU slot.
 *
 *   node tools/dev.mjs build   [--profile dev|playtest|release] [--no-reload]   build the game (dev: with dev-reload)
 *   node tools/dev.mjs run     [game args...]                                     run the dev build (the menu)
 *   node tools/dev.mjs view    <map> [--sector s] [--camera c] [--watch] ...      the map viewer (windowed)
 *   node tools/dev.mjs capture <map> [--shots a,b] [capture flags...]             pictures of a map (no window)
 *   node tools/dev.mjs check   <map>|--all [--json f] [--md f] [--no-walk]         validate a map (no GPU, no game build)
 *   node tools/dev.mjs index   [--thumb-job f.ron]                                 the indexes (game/index/) and catalog.html
 *   node tools/dev.mjs test    [<package>] [<filter>] [--slow]                     targeted tests
 *   node tools/dev.mjs bench   [build_bench flags...]                              build-time benchmark
 *   node tools/dev.mjs where                                                       which exe and target folder are used
 *
 * Environment: VETF_TARGET (default C:/vetf-target/dev) is the cargo target folder; keep one per agent or worktree
 * so two builds never fight over a lock. VETF_NO_QUEUE=1 skips the queue and the slots (a machine without them).
 */
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import url from "node:url";

const repo = path.resolve(path.dirname(url.fileURLToPath(import.meta.url)), "..");
const game = path.join(repo, "game");
const target = (process.env.VETF_TARGET || "C:/vetf-target/dev").replace(/\\/g, "/");
const slotTool = "F:/git/host-agent/tools/with-slot.mjs";
const noQueue = process.env.VETF_NO_QUEUE === "1";
const [cmd, ...rest] = process.argv.slice(2);

const PROFILES = { dev: "debug", playtest: "playtest", release: "release" };

function run(argv, opts = {}) {
  const r = spawnSync(argv[0], argv.slice(1), { stdio: "inherit", shell: false, ...opts });
  if (r.error) {
    console.error(`${argv[0]}: ${r.error.message}`);
    return 2;
  }
  return r.status ?? 1;
}

/** cargo through the queue and the CPU slot. */
function cargo(label, args) {
  const env = { ...process.env, CARGO_TARGET_DIR: target };
  if (noQueue || !fs.existsSync(slotTool)) return run(["cargo", ...args], { cwd: game, env });
  return run(
    ["node", path.join(repo, "tools/build_queue.mjs"), "--label", label, "--",
      "node", slotTool, "--cpu", "--label", label, "--", "cargo", ...args],
    { cwd: game, env },
  );
}

/** A game exe run through the GPU slot. */
function game_run(label, exe, args, gpu = "--gpu-light") {
  if (!fs.existsSync(exe)) {
    console.error(`${exe} is not built yet: node tools/dev.mjs build`);
    return 2;
  }
  if (noQueue || !fs.existsSync(slotTool)) return run([exe, ...args], { cwd: game });
  return run(["node", slotTool, gpu, "--label", label, "--", exe, ...args], { cwd: game });
}

const exeOf = (profile = "dev") => `${target}/${PROFILES[profile] ?? profile}/val_etf.exe`;
const toolExe = (name) => `${target}/debug/${name}.exe`;

function opt(args, name) {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const v = args[i + 1];
  args.splice(i, 2);
  return v;
}

function flag(args, name) {
  const i = args.indexOf(name);
  if (i < 0) return false;
  args.splice(i, 1);
  return true;
}

/** The newest of the dev exe and its siblings: a viewer or capture should use what was built last. */
function devExe() {
  const candidates = ["dev", "playtest", "release"].map(exeOf).filter((p) => fs.existsSync(p));
  candidates.sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs);
  return candidates[0] ?? exeOf("dev");
}

const args = [...rest];
let code = 0;
switch (cmd) {
  case "build": {
    const profile = opt(args, "--profile") ?? "dev";
    const noReload = flag(args, "--no-reload");
    const cargoArgs = ["build", "-p", "val_etf"];
    if (profile === "release") cargoArgs.push("--release");
    else if (profile !== "dev") cargoArgs.push("--profile", profile);
    if (profile !== "release" && !noReload) cargoArgs.push("--features", "dev-reload");
    code = cargo(`val_etf ${profile} build`, [...cargoArgs, ...args]);
    if (code === 0) console.log(`built: ${exeOf(profile)}`);
    break;
  }
  case "run":
    code = game_run("val_etf dev run", devExe(), args, "--gpu-heavy");
    break;
  case "view": {
    const [map, ...more] = args;
    if (!map) {
      console.error("usage: node tools/dev.mjs view <map> [--sector s] [--camera c] [--validate] [--capture-all]");
      process.exit(2);
    }
    code = game_run(`viewer ${map}`, devExe(), ["--view", map, ...more], "--gpu-light");
    break;
  }
  case "capture": {
    const [map, ...more] = args;
    code = game_run(`capture ${map}`, devExe(), ["--capture-map", map, ...more], "--gpu-light");
    break;
  }
  case "check": {
    // map_check: the kit check and the scene checks (docs/dev/VALIDATION.md); no game build, no GPU
    if (!args.length) {
      console.error("usage: node tools/dev.mjs check <map>|--all [--json out.json] [--md out.md] [--no-walk] [--quiet]");
      process.exit(2);
    }
    code = cargo("map_check", ["run", "-q", "-p", "vetf_maps", "--bin", "map_check", "--", ...args]);
    break;
  }
  case "index":
    // dev_index: game/index/*.json and catalog.html (docs/dev/INDEX.md)
    code = cargo("dev_index", ["run", "-q", "-p", "vetf_maps", "--bin", "dev_index", "--", ...args]);
    if (code === 0) console.log(`catalog: ${path.join(game, "index", "catalog.html")}`);
    break;
  case "test": {
    const slow = flag(args, "--slow");
    const [pkg, filter] = args;
    const cargoArgs = ["test"];
    if (pkg) cargoArgs.push("-p", pkg);
    if (slow && pkg?.startsWith("vetf_map_")) cargoArgs.push("--features", "slow-tests");
    if (filter) cargoArgs.push("--", filter);
    code = cargo(`test ${pkg ?? "workspace"}`, cargoArgs);
    break;
  }
  case "bench":
    code = run(["node", path.join(repo, "tools/build_bench.mjs"), ...args], { cwd: repo });
    break;
  case "where":
    console.log(JSON.stringify({ target, exe: devExe(), tools: { kit_check: toolExe("kit_check"), map_check: toolExe("map_check"), dev_index: toolExe("dev_index") } }, null, 2));
    break;
  default:
    console.log(fs.readFileSync(url.fileURLToPath(import.meta.url), "utf8").split("*/")[0]);
    code = cmd ? 2 : 0;
}
process.exit(code);
