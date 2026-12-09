#!/usr/bin/env node
// Drop a capture job into the shared capture server's folder and wait for its pictures
// (design/systems/MAP_KIT.md 5.1, design/systems/CAPTURE_MODE.md).
//
//   node tools/capture_job.mjs --map rimewell --shots drill_road,top_station --agent rimewell-art
//   node tools/capture_job.mjs path/to/job.ron --agent rimewell-art
//   node tools/capture_job.mjs --map rimewell --shots drill_road --agent rimewell-art --rerun   (again on every change)
//   node tools/capture_job.mjs --map rimewell --pins open --agent rimewell-art                  (a picture per open pin)
//   node tools/capture_job.mjs --kit-sheet jersey_barrier,crates --agent kit                    (pieces alone on a bench)
//   node tools/capture_job.mjs --status        (what the server is doing, its queue, the kit revision)
//   node tools/capture_job.mjs --stop          (close the server)
//
// One server serves every agent: jobs queue up, a job for the map already loaded goes first, and pictures go to
// <out>/<agent>/ so two agents on one map do not overwrite each other. The folder is `serve.folder` in
// game/assets/data/capture/settings.ron. Start the server once (it takes the GPU slot):
//   cd game && node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "capture server" -- \
//     cargo run -p val_etf --features dev-reload -- --capture-serve
// Exit code: 0 the job's pictures are good, 3 some failed, 2 the job was refused or no server answered.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const settings = fs.readFileSync(path.join(repo, 'game/assets/data/capture/settings.ron'), 'utf8');
const folder = (settings.match(/serve:\s*\([^)]*folder:\s*"([^"]+)"/) || [])[1];
if (!folder) {
  console.error('capture_job: no serve.folder in game/assets/data/capture/settings.ron');
  process.exit(2);
}

const args = process.argv.slice(2);
const opt = { wait: true, timeout: 600 };
for (let i = 0; i < args.length; i++) {
  const a = args[i];
  const val = () => args[++i];
  if (a === '--map') opt.map = val();
  else if (a === '--shots') opt.shots = val();
  else if (a === '--agent') opt.agent = val();
  else if (a === '--pins') opt.pins = val();
  else if (a === '--kit-sheet') (opt.sheet = val()), (opt.map = 'kit_bench');
  else if (a === '--size') opt.size = val();
  else if (a === '--out') opt.out = val();
  else if (a === '--rerun') opt.rerun = true;
  else if (a === '--no-wait') opt.wait = false;
  else if (a === '--timeout') opt.timeout = Number(val());
  else if (a === '--status') opt.status = true;
  else if (a === '--stop') opt.stop = true;
  else if (a === '-h' || a === '--help') opt.help = true;
  else opt.file = a;
}

const statusPath = path.join(folder, 'status.json');
const readStatus = () => {
  try {
    return JSON.parse(fs.readFileSync(statusPath, 'utf8'));
  } catch {
    return null;
  }
};
const alive = (pid) => {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
};
const serverUp = () => {
  const s = readStatus();
  return !!s && s.state !== 'stopped' && alive(s.pid);
};

if (opt.help || (!opt.file && !opt.map && !opt.status && !opt.stop)) {
  console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 20).join('\n'));
  process.exit(opt.help ? 0 : 2);
}
if (opt.status) {
  console.log(JSON.stringify({ folder, running: serverUp(), ...(readStatus() || {}) }, null, 2));
  process.exit(0);
}
fs.mkdirSync(folder, { recursive: true });
if (opt.stop) {
  fs.writeFileSync(path.join(folder, 'stop'), '');
  console.log(`capture_job: asked the server in ${folder} to stop`);
  process.exit(0);
}

const quote = (s) => `"${String(s).replace(/["\\]/g, '')}"`;
let text;
if (opt.file) {
  text = fs.readFileSync(opt.file, 'utf8');
  // the agent and the re-run flag go into the job's first bracket unless the file has them
  const add = [];
  if (opt.agent && !/\bagent\s*:/.test(text)) add.push(`agent: Some(${quote(opt.agent)}),`);
  if (opt.rerun && !/\brerun_on_change\s*:/.test(text)) add.push('rerun_on_change: true,');
  if (add.length) text = text.replace('(', `(\n    ${add.join('\n    ')}`);
} else {
  const lines = [`map: ${quote(opt.map)},`];
  if (opt.agent) lines.push(`agent: Some(${quote(opt.agent)}),`);
  if (opt.shots) lines.push(`standard: Some([${opt.shots.split(',').map((s) => quote(s.trim())).join(', ')}]),`);
  else if (opt.pins) lines.push('standard: Some([]),');
  if (opt.pins) lines.push(`pins: Some(${quote(opt.pins)}),`);
  if (opt.sheet) lines.push(`kit_sheet: Some((ids: [${opt.sheet.split(',').map((s) => quote(s.trim())).join(', ')}])),`);
  if (opt.size && /^\d+x\d+$/i.test(opt.size)) lines.push(`size: Some((${opt.size.toLowerCase().replace('x', ', ')})),`);
  if (opt.out) lines.push(`out: Some(${quote(opt.out.replace(/\\/g, '/'))}),`);
  if (opt.rerun) lines.push('rerun_on_change: true,');
  text = `(\n    ${lines.join('\n    ')}\n)\n`;
}

const safe = (s) => String(s || '').toLowerCase().replace(/[^a-z0-9_-]+/g, '_').slice(0, 40);
const base = opt.file ? path.basename(opt.file).replace(/\.ron$/i, '') : opt.map;
const stem = [safe(opt.agent) || 'job', safe(base), Date.now().toString(36)].join('-');
const tmp = path.join(folder, `.${stem}.tmp`);
fs.writeFileSync(tmp, text);
fs.renameSync(tmp, path.join(folder, `${stem}.ron`));
if (!serverUp()) {
  console.error(
    `capture_job: no capture server is running on ${folder}. The job waits there. Start one:\n` +
      '  cd game && node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "capture server" -- cargo run -p val_etf --features dev-reload -- --capture-serve',
  );
  if (!opt.wait) process.exit(2);
}
if (!opt.wait) {
  console.log(JSON.stringify({ job: stem, folder, result: path.join(folder, 'done', `${stem}.result.json`) }));
  process.exit(0);
}

const resultPath = path.join(folder, 'done', `${stem}.result.json`);
const started = Date.now();
const timer = setInterval(() => {
  if (fs.existsSync(resultPath)) {
    let report;
    try {
      report = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
    } catch {
      return; // still being written
    }
    clearInterval(timer);
    const shots = (report.shots || []).map((s) => ({
      name: s.name,
      ok: s.ok,
      file: s.file ? path.join(report.out || '', s.file) : null,
      error: s.error || undefined,
      warning: s.warning || undefined,
    }));
    console.log(
      JSON.stringify(
        {
          job: stem,
          ok: report.ok,
          map: report.map,
          out: report.out,
          seconds: report.seconds,
          level_kept: report.level_kept,
          waited_s: (Date.now() - started) / 1000,
          warnings: report.warnings || [],
          errors: report.errors || [],
          shots,
        },
        null,
        2,
      ),
    );
    process.exit(report.ok ? 0 : report.exit_code || 3);
  }
  if ((Date.now() - started) / 1000 > opt.timeout) {
    clearInterval(timer);
    console.error(`capture_job: no result for ${stem} after ${opt.timeout} s (is the server running? --status)`);
    process.exit(2);
  }
}, 100);
