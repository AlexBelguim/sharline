// An offline picture of the worn armor per tier on one frame (DIRECTION_LOG 51): serves the repo and a plates file
// to `preview.html` and screenshots it with headless Chrome (software WebGL, no GPU). From the repo root:
//   1. ARMOR_PREVIEW_MODEL=r6 ARMOR_PREVIEW_OUT=<plates.json> cargo test -p val_etf armor_preview -- --ignored
//      (from game/)
//   2. node tools/armor_fit/preview.mjs r6 <plates.json> <out.png>
import http from 'http';
import fs from 'fs';
import path from 'path';
import { spawn } from 'child_process';

const [model = 'r6', plates, out] = process.argv.slice(2);
if (!plates || !out) {
  console.error('usage: node tools/armor_fit/preview.mjs <model> <plates.json> <out.png>');
  process.exit(2);
}
const root = process.cwd();
const types = { '.html': 'text/html', '.json': 'application/json', '.glb': 'model/gltf-binary' };
const server = http.createServer((req, res) => {
  const url = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  const file = url === '/plates.json' ? path.resolve(plates) : path.join(root, url);
  if (!file.startsWith(root) && file !== path.resolve(plates)) return res.writeHead(403).end();
  fs.readFile(file, (err, data) => {
    if (err) return res.writeHead(404).end();
    res.writeHead(200, { 'Content-Type': types[path.extname(file)] || 'application/octet-stream' }).end(data);
  });
});
server.listen(0, '127.0.0.1', () => {
  const port = server.address().port;
  const chrome = process.env.CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe';
  const args = [
    '--headless=new',
    '--disable-gpu',
    '--use-angle=swiftshader',
    '--enable-unsafe-swiftshader',
    '--hide-scrollbars',
    '--window-size=1600,960',
    '--virtual-time-budget=60000',
    `--screenshot=${path.resolve(out)}`,
    `http://127.0.0.1:${port}/tools/armor_fit/preview.html?model=${model}&plates=/plates.json`,
  ];
  const c = spawn(chrome, args, { stdio: 'inherit' });
  c.on('exit', (code) => {
    server.close();
    console.log(code === 0 ? `wrote ${out}` : `chrome exited ${code}`);
    process.exit(code ?? 1);
  });
});
