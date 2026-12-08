// Renders the frames' before/after turnarounds (preview.html) with headless Chrome and writes the PNGs.
// From the repo root:  node tools/frames_flat/preview.mjs [out dir] [models]
//   (default out dir art/mocks/frames_flat; models r6,c3,sc2; a third argument `lod=1` draws the far meshes).
//   Run make_flat.py first.
//   With PLATES_DIR=<dir> holding <model>.json (the worn armor's plates, `ARMOR_PREVIEW_MODEL=<model>
//   ARMOR_PREVIEW_OUT=<dir>/<model>.json cargo test -p val_etf armor_preview -- --ignored`), it also draws
//   frames_with_armor.png.
import http from 'http';
import fs from 'fs';
import path from 'path';
import { spawn } from 'child_process';

const [outDir = 'art/mocks/frames_flat', models = 'r6,c3,sc2', extra = ''] = process.argv.slice(2);
const root = process.cwd();
fs.mkdirSync(outDir, { recursive: true });
const types = { '.html': 'text/html', '.png': 'image/png', '.glb': 'model/gltf-binary', '.js': 'text/javascript' };
let chrome;
const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x');
  if (req.method === 'POST') {
    let body = '';
    req.on('data', (d) => (body += d));
    req.on('end', () => {
      res.writeHead(200).end('ok');
      if (url.pathname === '/save') {
        const name = path.basename(url.searchParams.get('name'));
        fs.writeFileSync(path.join(outDir, name), Buffer.from(body.split(',')[1], 'base64'));
        console.log('wrote', path.join(outDir, name));
      } else if (url.pathname === '/done') {
        chrome.kill();
        server.close();
        process.exit(0);
      }
    });
    return;
  }
  const plates = process.env.PLATES_DIR;
  const file = url.pathname.startsWith('/plates/')
    ? (plates ? path.join(path.resolve(plates), path.basename(url.pathname)) : '/nonexistent')
    : path.join(root, decodeURIComponent(url.pathname));
  if (url.pathname.startsWith('/plates/')) return fs.readFile(file, (err, data) => (err ? res.writeHead(404).end() : res.writeHead(200, { 'Content-Type': 'application/json' }).end(data)));
  if (!file.startsWith(root)) return res.writeHead(403).end();
  fs.readFile(file, (err, data) => {
    if (err) return res.writeHead(404).end();
    res.writeHead(200, { 'Content-Type': types[path.extname(file)] || 'application/octet-stream' }).end(data);
  });
});
server.listen(0, '127.0.0.1', () => {
  const port = server.address().port;
  const exe = process.env.CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe';
  const profile = path.join(process.env.TEMP || '.', 'frames_flat_chrome');
  chrome = spawn(exe, ['--headless=new', `--user-data-dir=${profile}`, '--use-angle=d3d11', '--enable-gpu',
    '--ignore-gpu-blocklist', '--window-size=800,600', '--remote-debugging-port=0',
    `http://127.0.0.1:${port}/tools/frames_flat/preview.html?models=${models}${extra ? '&' + extra : ''}`], { stdio: 'ignore' });
  setTimeout(() => { console.error('timed out'); chrome.kill(); process.exit(1); }, 300000);
});
