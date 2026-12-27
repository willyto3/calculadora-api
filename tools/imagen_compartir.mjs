// Dibuja en Chrome sin ventana las imágenes de «Compartir» con el mismo código que usa la app
// (lo deja `cargo test` con COMPARTIR_FIXTURES) y las guarda como PNG, para revisarlas con las
// capturas. En el teléfono la letra es Roboto; aquí, la sans-serif del runner.
// Uso: node tools/imagen_compartir.mjs <carpeta con api.js, vcf.js…> <carpeta de salida>
import { spawn } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

const [src, out] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const port = 9334;
const chrome = spawn('google-chrome', ['--headless=new', '--no-sandbox', `--remote-debugging-port=${port}`, 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let wsUrl;
for (let i = 0; i < 300 && !wsUrl; i++) {
  try {
    const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    wsUrl = list.find((t) => t.type === 'page')?.webSocketDebuggerUrl;
  } catch {}
  if (!wsUrl) await sleep(200);
}
if (!wsUrl) throw new Error('Chrome no abrió');
const ws = new WebSocket(wsUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0;
const pending = new Map();
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
});
const send = (method, params = {}) => new Promise((r) => {
  const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params }));
});
let failed = false;
try {
  for (const f of readdirSync(src).filter((n) => n.endsWith('.js')).sort()) {
    const code = readFileSync(join(src, f), 'utf8');
    const r = await send('Runtime.evaluate', { expression: `(async () => { ${code} })()`, awaitPromise: true, returnByValue: true });
    const b64 = r.result?.result?.value;
    if (!b64) throw new Error(`${f}: no salió imagen (${JSON.stringify(r.result?.exceptionDetails || r.error)})`);
    const png = join(out, `compartir-${f.replace(/\.js$/, '')}.png`);
    writeFileSync(png, Buffer.from(b64, 'base64'));
    console.log(`${png}: ${Buffer.from(b64, 'base64').length} bytes`);
  }
} catch (e) {
  console.error(e.message); failed = true;
} finally {
  ws.close(); chrome.kill();
}
process.exit(failed ? 1 : 0);
