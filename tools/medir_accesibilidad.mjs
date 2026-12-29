// Mide accesibilidad y velocidad de la versión web, de la compilada y de la publicada (el «antes»).
// - Lighthouse (rendimiento, accesibilidad, buenas prácticas y SEO), móvil y escritorio, con la
//   compilada servida con gzip como la sirve GitHub Pages.
// - axe-core en todas las pantallas, en claro y en oscuro, con el menú «Más» y la Ayuda abiertos.
// - Teclado: recorre la página con Tab y anota los elementos sin foco visible o escondidos.
// - Zoom al 200 % (1366 × 650 queda en 683 × 325) y 320 px de ancho: desplazamiento horizontal.
// - Movimiento reducido: animaciones y transiciones que siguen con prefers-reduced-motion.
// Informativo, no falla. Escribe accesibilidad.txt y accesibilidad.json en la carpeta dada.
// Uso: node tools/medir_accesibilidad.mjs [carpeta web] [carpeta de salida] [url publicada]
import { spawn, execFile, execFileSync } from 'node:child_process';
import { promisify } from 'node:util';
const execFileP = promisify(execFile);
import { createServer } from 'node:http';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, extname } from 'node:path';
import { gzipSync } from 'node:zlib';

const dir = process.argv[2] || 'dist/web/public';
const out = process.argv[3] || 'capturas-accesibilidad';
const published = process.argv[4];
mkdirSync(out, { recursive: true });

// Servidor con gzip, como GitHub Pages.
const tipos = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.ico': 'image/x-icon', '.json': 'application/json' };
const server = createServer((req, res) => {
  let p = decodeURIComponent(req.url.split('?')[0]);
  if (p.endsWith('/')) p += 'index.html';
  try {
    const body = gzipSync(readFileSync(join(dir, p)), { level: 9 });
    res.writeHead(200, { 'Content-Type': tipos[extname(p)] || 'application/octet-stream', 'Content-Encoding': 'gzip' });
    res.end(body);
  } catch { res.writeHead(404); res.end(); }
});
await new Promise((r) => server.listen(8092, r));
const local = 'http://localhost:8092/';

const report = [];
const json = {};
const log = (s) => { console.log(s); report.push(s); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------- Lighthouse ----------
// Asíncrono: con execFileSync se bloquea este mismo proceso y el servidor de la compilada no
// responde (por eso la primera medida de la compilada no corrió).
async function lighthouse(url, preset) {
  const file = join(out, `lh-${preset}-${url === local ? 'local' : 'publicada'}.json`);
  const args = ['--yes', 'lighthouse@12', url, '--quiet', '--output=json', `--output-path=${file}`,
    '--only-categories=performance,accessibility,best-practices,seo',
    '--chrome-flags=--headless=new --no-sandbox'];
  if (preset === 'escritorio') args.push('--preset=desktop');
  try {
    await execFileP('npx', args, { timeout: 300000, env: { ...process.env, CHROME_PATH: process.env.CHROME_PATH || 'google-chrome' } });
  } catch (e) { return { error: String(e.message).slice(0, 200) }; }
  const lh = JSON.parse(readFileSync(file, 'utf8'));
  const cat = Object.fromEntries(Object.entries(lh.categories).map(([k, v]) => [k, Math.round(v.score * 100)]));
  const a = lh.audits;
  const metric = (k) => a[k]?.displayValue;
  const failing = [];
  for (const c of ['accessibility', 'best-practices', 'seo']) {
    for (const ref of lh.categories[c].auditRefs) {
      const au = a[ref.id];
      if (ref.weight > 0 && au.score !== null && au.score < 1) failing.push(`${c}: ${ref.id} (${au.title})`);
    }
  }
  const opportunities = Object.values(a)
    .filter((x) => x.details?.type === 'opportunity' && x.score !== null && x.score < 0.9)
    .map((x) => `${x.id}${x.displayValue ? ` (${x.displayValue})` : ''}`);
  return {
    cat,
    metricas: { FCP: metric('first-contentful-paint'), LCP: metric('largest-contentful-paint'), TBT: metric('total-blocking-time'), CLS: metric('cumulative-layout-shift'), SI: metric('speed-index') },
    peso: metric('total-byte-weight'),
    failing, opportunities,
  };
}

// La primera vez npx baja Lighthouse: se hace aparte para que no cuente en el tiempo de cada medida.
try { execFileSync('npx', ['--yes', 'lighthouse@12', '--version'], { stdio: 'ignore', timeout: 600000 }); } catch {}
json.lighthouse = {};
for (const [name, url] of [['compilada', local], ...(published ? [['publicada', published]] : [])]) {
  for (const preset of ['movil', 'escritorio']) {
    const r = await lighthouse(url, preset);
    json.lighthouse[`${name}-${preset}`] = r;
    if (r.error) { log(`Lighthouse ${name} ${preset}: no corrió (${r.error})`); continue; }
    log(`Lighthouse ${name} ${preset}: rendimiento ${r.cat.performance}, accesibilidad ${r.cat.accessibility}, buenas prácticas ${r.cat['best-practices']}, SEO ${r.cat.seo}`);
    log(`  FCP ${r.metricas.FCP}, LCP ${r.metricas.LCP}, TBT ${r.metricas.TBT}, CLS ${r.metricas.CLS}, SI ${r.metricas.SI}, peso ${r.peso}`);
    for (const f of r.failing) log(`  falla ${f}`);
    if (r.opportunities.length) log(`  oportunidades: ${r.opportunities.join(', ')}`);
  }
}

// ---------- Chrome por CDP ----------
const port = 9335;
const chrome = spawn('google-chrome', ['--headless=new', '--no-sandbox', '--hide-scrollbars', `--remote-debugging-port=${port}`, '--lang=es-CO', 'about:blank'], { stdio: 'ignore' });
let wsUrl;
for (let i = 0; i < 300 && !wsUrl; i++) {
  try { wsUrl = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page')?.webSocketDebuggerUrl; } catch {}
  if (!wsUrl) await sleep(200);
}
const ws = new WebSocket(wsUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0;
const pending = new Map();
ws.addEventListener('message', (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => (await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true })).result?.result?.value;
async function waitFor(expr, ms = 20000) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) { if (await ev(expr)) return true; await sleep(200); }
  return false;
}
const axeSrc = await (await fetch('https://cdn.jsdelivr.net/npm/axe-core@4.10/axe.min.js')).text();

async function view(width, height, { phone = false, dark = false, reduce = false } = {}) {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: phone });
  await send('Emulation.setTouchEmulationEnabled', { enabled: phone, maxTouchPoints: phone ? 5 : 0 });
  await send('Emulation.setEmulatedMedia', { features: [
    { name: 'prefers-color-scheme', value: dark ? 'dark' : 'light' },
    { name: 'prefers-reduced-motion', value: reduce ? 'reduce' : 'no-preference' },
    { name: 'pointer', value: phone ? 'coarse' : 'fine' },
    { name: 'hover', value: phone ? 'none' : 'hover' },
  ] });
}
async function open(base, query = '') {
  await send('Page.navigate', { url: base });
  await waitFor(`document.readyState === 'complete'`);
  await ev(`localStorage.clear(); sessionStorage.clear(); localStorage.setItem('lang', 'es'); true`);
  await send('Page.navigate', { url: base + query });
  await waitFor(`(document.getElementById('main')?.children.length || 0) > 0 && !!document.querySelector('.app')`);
  await sleep(700);
}
async function axe(label) {
  await ev(`window.axe ? true : (eval(${JSON.stringify(axeSrc)}), true)`);
  const r = await ev(`axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa','best-practice'] } }).then((r) => r.violations.map((v) => ({ id: v.id, impact: v.impact, help: v.help, n: v.nodes.length, ej: v.nodes.slice(0, 3).map((x) => x.target.join(' ') + ' :: ' + (x.failureSummary || '').split('\\n').slice(1, 2).join('').trim()) })))`);
  return { label, violations: r || [] };
}

const SCREENS = ['api', 'vcf', 'linea', 'conversiones', 'tanque', 'agua-etanol', 'medidor', 'probador', 'marina', 'estadistica', 'aforo', 'conciliacion', 'masa-presion', 'camion', 'evaporacion', 'orificio', 'gas-natural', 'medidor-maestro'];
const BASES = [['compilada', local], ...(published ? [['publicada', published]] : [])];
json.axe = {};
for (const [name, base] of BASES) {
  const all = [];
  for (const dark of [false, true]) {
    await view(1366, 650, { dark });
    for (const s of SCREENS) { await open(base, `?pantalla=${s}`); all.push(await axe(`${s} ${dark ? 'oscuro' : 'claro'}`)); }
    await open(base, '?pantalla=estadistica');
    if (await ev(`(() => { const b = document.getElementById('mas-btn'); if (b) { b.click(); return true; } return false; })()`)) { await sleep(300); all.push(await axe(`menú «Más» ${dark ? 'oscuro' : 'claro'}`)); }
    await open(base, '?pantalla=api');
    if (await ev(`(() => { const b = document.querySelector('.help-btn'); if (b) { b.click(); return true; } return false; })()`)) { await sleep(500); all.push(await axe(`Ayuda ${dark ? 'oscuro' : 'claro'}`)); }
    await view(412, 915, { phone: true, dark });
    await open(base, '');
    all.push(await axe(`inicio del teléfono ${dark ? 'oscuro' : 'claro'}`));
  }
  json.axe[name] = all;
  // Resumen por regla: en qué vistas falla y cuántos elementos.
  const byRule = new Map();
  for (const v of all) for (const x of v.violations) {
    const r = byRule.get(x.id) || { impact: x.impact, help: x.help, vistas: [], n: 0, ej: x.ej };
    r.vistas.push(v.label); r.n += x.n; byRule.set(x.id, r);
  }
  log(`axe ${name}: ${byRule.size} reglas con fallas en ${all.length} vistas`);
  for (const [rule, r] of byRule) {
    log(`  ${rule} [${r.impact}] ${r.help}: ${r.n} elementos en ${r.vistas.length} vistas (${r.vistas.slice(0, 4).join(', ')}${r.vistas.length > 4 ? ', …' : ''})`);
    for (const e of r.ej) log(`    ${e}`);
  }
}

// ---------- Teclado ----------
const focusInfo = `(() => {
  const e = document.activeElement;
  if (!e || e === document.body) return null;
  const s = getComputedStyle(e);
  const ring = (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || (s.boxShadow && s.boxShadow !== 'none');
  const r = e.getBoundingClientRect();
  const name = (e.getAttribute('aria-label') || e.innerText || e.value || e.id || e.className || '').toString().trim().split('\\n')[0].slice(0, 40);
  return { tag: e.tagName.toLowerCase(), name, ring, visible: !!(e.offsetParent || s.position === 'fixed') && r.width > 0 && r.height > 0 };
})()`;
async function tab(shift = false) {
  const p = { key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: shift ? 8 : 0 };
  await send('Input.dispatchKeyEvent', { type: 'keyDown', ...p });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...p });
  await sleep(60);
}
json.teclado = {};
for (const [name, base] of BASES) {
  const res = {};
  for (const [label, w, h, phone, q] of [['escritorio api', 1366, 650, false, '?pantalla=api'], ['escritorio probador', 1366, 650, false, '?pantalla=probador'], ['teléfono inicio', 412, 915, true, '']]) {
    await view(w, h, { phone });
    await open(base, q);
    await ev('document.activeElement?.blur(); window.focus(); true');
    const seen = [];
    for (let i = 0; i < 60; i++) {
      await tab();
      const f = await ev(focusInfo);
      if (!f) continue;
      const key = `${f.tag}:${f.name}`;
      if (seen.length && seen[0].key === key) break;
      seen.push({ key, ...f });
    }
    const noRing = seen.filter((f) => !f.ring).map((f) => f.key);
    const hidden = seen.filter((f) => !f.visible).map((f) => f.key);
    res[label] = { paradas: seen.length, sinFoco: noRing, escondidos: hidden };
    log(`Teclado ${name} ${label}: ${seen.length} paradas; sin foco visible: ${noRing.length ? noRing.join(' | ') : 'ninguna'}; escondidos: ${hidden.length ? hidden.join(' | ') : 'ninguno'}`);
  }
  json.teclado[name] = res;
}

// ---------- Zoom 200 % y 320 px ----------
const overflow = `(() => {
  const W = document.documentElement.clientWidth;
  const sw = document.scrollingElement.scrollWidth;
  const wide = [...document.querySelectorAll('body *')].filter((e) => e.offsetParent && e.getBoundingClientRect().right > W + 1)
    .filter((e) => !e.closest('table, pre, .table-wrap, [style*=overflow]'))
    .slice(0, 5).map((e) => e.tagName.toLowerCase() + (e.className ? '.' + String(e.className).split(' ')[0] : '') + ' (' + Math.round(e.getBoundingClientRect().right) + ' px)');
  return { W, sw, wide };
})()`;
json.reflujo = {};
for (const [name, base] of BASES) {
  const res = [];
  for (const [w, h, label] of [[683, 325, 'zoom 200 % de 1366 × 650'], [320, 640, '320 px']]) {
    await view(w, h, { phone: true });
    for (const q of ['', ...SCREENS.map((s) => `?pantalla=${s}`)]) {
      await open(base, q);
      const o = await ev(overflow);
      if (o && o.sw > o.W + 1) res.push(`${label} ${q || 'inicio'}: ancho ${o.sw} px para ${o.W} px (${o.wide.join(', ')})`);
    }
  }
  json.reflujo[name] = res;
  log(`Reflujo ${name}: ${res.length ? '' : 'sin desplazamiento horizontal en zoom 200 % ni en 320 px'}`);
  for (const r of res) log(`  ${r}`);
}

// ---------- Movimiento reducido ----------
const motion = `(() => {
  const moving = [];
  for (const e of document.querySelectorAll('*')) {
    const s = getComputedStyle(e);
    const anim = s.animationName !== 'none' && s.animationDuration.split(',').some((d) => parseFloat(d) > 0.01);
    const tr = s.transitionDuration.split(',').some((d) => parseFloat(d) > 0.01) && s.transitionProperty !== 'none';
    if (anim || tr) moving.push(e.tagName.toLowerCase() + (e.className ? '.' + String(e.className).split(' ')[0] : '') + (anim ? ' anim ' + s.animationName : ' trans ' + s.transitionProperty.slice(0, 30)));
  }
  let rule = false;
  for (const sh of document.styleSheets) { try { for (const r of sh.cssRules) if (r.media && /reduced-motion/.test(r.media.mediaText)) rule = true; } catch {} }
  return { moving: [...new Set(moving)].slice(0, 12), n: moving.length, rule };
})()`;
json.movimiento = {};
for (const [name, base] of BASES) {
  await view(1366, 650, { reduce: true });
  await send('Page.navigate', { url: base + '?pantalla=api' });
  await sleep(150);
  const early = await ev(motion);
  await open(base, '?pantalla=api');
  const late = await ev(motion);
  json.movimiento[name] = { carga: early, abierta: late };
  log(`Movimiento reducido ${name}: regla @media en la hoja: ${late?.rule ? 'sí' : 'no'}; durante la carga ${early?.n ?? '?'} elementos con animación o transición, ya abierta ${late?.n ?? '?'}`);
  for (const m of [...new Set([...(early?.moving || []), ...(late?.moving || [])])].slice(0, 12)) log(`  ${m}`);
}

writeFileSync(join(out, 'accesibilidad.txt'), report.join('\n') + '\n');
writeFileSync(join(out, 'accesibilidad.json'), JSON.stringify(json, null, 1));
chrome.kill();
server.close();
process.exit(0);
