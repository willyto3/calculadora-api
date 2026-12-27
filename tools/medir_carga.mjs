// Mide la carga de la versión web con una conexión lenta, como la sirve GitHub Pages (gzip).
// Sirve dist/web/public con gzip, limita la red en Chrome sin ventana y anota cuándo se ve el
// skeleton (primer pintado) y cuándo la app ya dibujó su pantalla.
// Uso: node tools/medir_carga.mjs [carpeta]   (por omisión dist/web/public)
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, extname } from 'node:path';
import { gzipSync } from 'node:zlib';

const dir = process.argv[2] || 'dist/web/public';
const tipos = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css' };
const server = createServer((req, res) => {
  let p = decodeURIComponent(req.url.split('?')[0]);
  if (p.endsWith('/')) p += 'index.html';
  try {
    const body = gzipSync(readFileSync(join(dir, p)), { level: 9 });
    res.writeHead(200, { 'Content-Type': tipos[extname(p)] || 'application/octet-stream', 'Content-Encoding': 'gzip' });
    res.end(body);
  } catch { res.writeHead(404); res.end(); }
});
await new Promise((r) => server.listen(8091, r));

// Tamaños: sin comprimir y con gzip -9 (lo que viaja).
for (const f of readdirSync(join(dir, 'assets'))) {
  const b = readFileSync(join(dir, 'assets', f));
  console.log(`${f}: ${(b.length / 1024).toFixed(0)} KiB, gzip ${(gzipSync(b, { level: 9 }).length / 1024).toFixed(0)} KiB`);
}

const port = 9334;
const chrome = spawn('google-chrome', ['--headless=new', '--no-sandbox', `--remote-debugging-port=${port}`, 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let wsUrl;
for (let i = 0; i < 300 && !wsUrl; i++) {
  try { wsUrl = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page')?.webSocketDebuggerUrl; } catch {}
  if (!wsUrl) await sleep(200);
}
const ws = new WebSocket(wsUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0; const pending = new Map();
ws.addEventListener('message', (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => (await send('Runtime.evaluate', { expression: expr, returnByValue: true })).result?.result?.value;

// Perfiles de red (los de Lighthouse y DevTools): «4G lento» y «3G».
const perfiles = [
  ['4G lento (1,6 Mbps, 150 ms)', 1.6e6 / 8, 150],
  ['3G (0,4 Mbps, 400 ms)', 0.4e6 / 8, 400],
];
// Marca, desde dentro de la página, cuándo la app dibuja algo en #main.
await send('Page.enable');
await send('Page.addScriptToEvaluateOnNewDocument', { source: `
  new MutationObserver((_, o) => { const m = document.getElementById('main');
    if (m && m.childElementCount) { window.__appListo = performance.now(); o.disconnect(); } })
    .observe(document, { childList: true, subtree: true });` });
await send('Network.enable');
await send('Network.setCacheDisabled', { cacheDisabled: true });
await send('Emulation.setDeviceMetricsOverride', { width: 412, height: 915, deviceScaleFactor: 1, mobile: true });
for (const [nombre, bps, lat] of perfiles) {
  await send('Network.emulateNetworkConditions', { offline: false, latency: lat, downloadThroughput: bps, uploadThroughput: bps });
  await send('Page.navigate', { url: 'about:blank' });
  await sleep(300);
  const t0 = Date.now();
  await send('Page.navigate', { url: 'http://localhost:8091/' });
  let app = null;
  while (Date.now() - t0 < 60000 && app === null) {
    app = (await ev('window.__appListo || null')) ?? null;
    await sleep(100);
  }
  const fcp = await ev(`(performance.getEntriesByName('first-paint')[0] || {}).startTime || null`);
  const s = (ms) => (ms === null || ms === undefined ? 'no llegó' : `${(ms / 1000).toFixed(1)} s`);
  console.log(`${nombre}: primer pintado (skeleton) ${s(fcp)}, app lista ${s(app)}`);
}
ws.close(); chrome.kill(); server.close();
