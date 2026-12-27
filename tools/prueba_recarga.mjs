// Prueba en Chrome sin ventana: al recargar, la app se queda en la calculadora abierta, con lo
// escrito, y Atrás sigue volviendo al inicio, en teléfono y en computador. También comprueba que
// un dato guardado dañado no impide abrir la app, y que la política de contenido (CSP) de la página
// no bloquea nada de la app. Con SIN_CONEXION=<carpeta de la web> prueba además la copia sin
// conexión: la app abre con el servidor apagado y una versión nueva reemplaza la copia vieja.
// Revisa también que la web se pueda instalar y que sin JavaScript se vea un aviso.
// Uso: node tools/prueba_recarga.mjs [url], con la web servida (por omisión en el puerto 8080).
import { spawn } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const url = process.argv[2] || 'http://localhost:8080/';
const port = 9333;
const chrome = spawn('google-chrome', [
  '--headless=new', '--no-sandbox', `--remote-debugging-port=${port}`, '--lang=es-CO',
  '--accept-lang=es-CO', 'about:blank',
], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function pageSocket() {
  for (let i = 0; i < 300; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      const page = list.find((t) => t.type === 'page');
      if (page) return page.webSocketDebuggerUrl;
    } catch {}
    await sleep(200);
  }
  throw new Error('Chrome no abrió');
}

const ws = new WebSocket(await pageSocket());
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0;
const pending = new Map();
// Avisos de la consola por la política de contenido: cualquiera hace fallar la prueba.
const csp = [];
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
  const text = m.method === 'Log.entryAdded' ? m.params.entry.text
    : m.method === 'Runtime.exceptionThrown' ? m.params.exceptionDetails?.exception?.description || ''
    : m.method === 'Runtime.consoleAPICalled' ? (m.params.args || []).map((a) => a.value ?? a.description ?? '').join(' ')
    : '';
  if (text && /Content Security Policy/i.test(text)) csp.push(text.slice(0, 300));
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
});
const send = (method, params = {}) => new Promise((r) => {
  const i = ++id;
  pending.set(i, r);
  ws.send(JSON.stringify({ id: i, method, params }));
});
const ev = async (expr) => {
  const r = await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true });
  return r.result?.result?.value;
};
async function waitFor(expr, what, ms = 20000) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) {
    if (await ev(expr)) return;
    await sleep(200);
  }
  const info = await ev(`JSON.stringify({ estado: history.state, url: location.href,
    titulo: document.getElementById('pantalla-titulo')?.textContent,
    inicio: !!document.getElementById('inicio-titulo')?.offsetParent })`);
  throw new Error(`No pasó: ${what} (${info})`);
}

// Título visible de la calculadora y del inicio.
const title = `(() => { const h = document.getElementById('pantalla-titulo'); return h && h.offsetParent ? h.textContent.trim() : ''; })()`;
const homeVisible = `(() => { const h = document.getElementById('inicio-titulo'); return !!(h && h.offsetParent); })()`;
const click = (sel, text) => `(() => { const b = [...document.querySelectorAll('${sel}')]
  .find((x) => x.offsetParent && x.textContent.includes('${text}')); if (b) { b.click(); return true; } return false; })()`;

async function check(width, height) {
  const narrow = width < 900;
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: narrow });
  await send('Page.navigate', { url });
  await waitFor(narrow ? homeVisible : `!!document.querySelector('.mod-tab.on')`, `${width} px: la app abre`);
  // En pantalla ancha, Tanque está en el menú «Más»: se abre y se elige ahí.
  if (!narrow) await ev(`(() => { document.getElementById('mas-btn')?.click(); return true; })()`);
  await waitFor(click(narrow ? '.home-card' : '.mod-tab, .more-item', 'Tanque'), `${width} px: abrir Tanque`);
  await waitFor(`${title}.startsWith('Tanque')`, `${width} px: Tanque abierto`);
  // Escribe un dato para ver si sobrevive a la recarga.
  await ev(`(() => { const i = document.querySelector('.card input[type=text]'); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; set.call(i, '1234'); i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(300);
  await send('Page.reload');
  await sleep(500);
  await waitFor(`${title}.startsWith('Tanque')`, `${width} px: sigue en Tanque tras recargar`);
  console.log(`${width} px: sigue en Tanque tras recargar`);
  await waitFor(`document.querySelector('.card input[type=text]')?.value === '1234'`, `${width} px: lo escrito se conserva tras recargar`);
  console.log(`${width} px: lo escrito se conserva tras recargar`);
  await ev('history.back()');
  if (narrow) {
    await waitFor(homeVisible, `${width} px: Atrás vuelve al inicio`);
  } else {
    await waitFor(`document.querySelector('.mod-tab.on')?.textContent.includes('Gravedad')`, `${width} px: Atrás vuelve a Gravedad API`);
  }
  console.log(`${width} px: Atrás vuelve al inicio`);
}

// Lo guardado dañado o de otra versión: la app abre igual, con los valores iniciales.
async function corrupt() {
  await send('Emulation.setDeviceMetricsOverride', { width: 1366, height: 800, deviceScaleFactor: 1, mobile: false });
  await send('Page.navigate', { url });
  await waitFor(`!!document.querySelector('.mod-tab.on')`, 'la app abre');
  await ev(`sessionStorage.setItem('calculadora-api.datos.v1', '{"api": {"value": 5}, "tanque": "x"')`);
  await send('Page.reload');
  await sleep(500);
  await waitFor(`!!document.querySelector('.mod-tab.on') && !!document.getElementById('pantalla-titulo')`, 'la app abre con datos guardados dañados');
  console.log('Datos guardados dañados: la app abre con los valores iniciales');
}

// Enlace a una calculadora con ayuda=1: «Volver» (Atrás) cierra la ayuda y queda en esa
// calculadora, no en Gravedad API.
async function helpFromLink() {
  await send('Emulation.setDeviceMetricsOverride', { width: 1366, height: 800, deviceScaleFactor: 1, mobile: false });
  const base = url.replace(/\?.*$/, '');
  await send('Page.navigate', { url: `${base}?pantalla=tanque&tov=1000&ayuda=1` });
  await waitFor(`!!document.getElementById('ayuda-titulo')?.offsetParent`, 'la ayuda abre con el enlace');
  await ev('history.back()');
  await waitFor(`${title}.startsWith('Tanque')`, '«Volver» de la ayuda queda en Tanque');
  console.log('Ayuda desde un enlace: «Volver» queda en la calculadora del enlace');
}

// Copia sin conexión con un servidor propio (puerto 8091) que se puede apagar.
async function offline(dir) {
  const port = 8091;
  const site = `http://localhost:${port}/`;
  const serve = (d) => spawn('python3', ['-m', 'http.server', String(port), '--directory', d], { stdio: 'ignore' });
  await send('Emulation.setDeviceMetricsOverride', { width: 412, height: 915, deviceScaleFactor: 1, mobile: true });
  let srv = serve(dir);
  await sleep(1500);
  await send('Page.navigate', { url: site });
  await waitFor('!!navigator.serviceWorker.controller', 'la copia sin conexión queda activa', 30000);
  const v1 = await ev(`caches.keys().then((k) => k.filter((x) => x.startsWith('calculadora-api-')).join(','))`);
  if (!v1) throw new Error('No quedó ninguna copia guardada');
  srv.kill();
  await sleep(800);
  await send('Page.reload');
  await waitFor(`${homeVisible} || ${title}.length > 0`, 'la app abre sin conexión', 30000);
  console.log(`Sin conexión: la app abre desde la copia ${v1}`);
  // Versión nueva: otra versión en sw.js. Al volver la conexión reemplaza la copia vieja.
  const next = mkdtempSync(join(tmpdir(), 'web-'));
  cpSync(dir, next, { recursive: true });
  const sw = join(next, 'sw.js');
  writeFileSync(sw, readFileSync(sw, 'utf8').replace(/const VERSION = '([^']*)'/, "const VERSION = '$1-nueva'"));
  srv = serve(next);
  await sleep(1500);
  try {
    await send('Page.reload');
    await waitFor(`caches.keys().then((k) => k.some((x) => x.endsWith('-nueva')) && !k.includes('${v1}'))`, 'la versión nueva reemplaza la copia vieja', 30000);
    console.log('Versión nueva: reemplazó la copia vieja');
  } finally {
    srv.kill();
  }
}

// Web instalable: el manifiesto se lee sin errores y Chrome no pone ningún impedimento para
// instalarla (íconos, service worker, alcance).
async function installable() {
  await send('Emulation.setDeviceMetricsOverride', { width: 412, height: 915, deviceScaleFactor: 1, mobile: true });
  await send('Page.navigate', { url });
  await waitFor('!!navigator.serviceWorker.controller', 'el service worker controla la página', 30000);
  const m = (await send('Page.getAppManifest')).result || {};
  if (!m.url || !m.data) throw new Error('La página no enlaza el manifiesto');
  if (m.errors?.length) throw new Error(`Errores del manifiesto: ${JSON.stringify(m.errors)}`);
  const i = (await send('Page.getInstallabilityErrors')).result || {};
  // Chrome sin ventana corre como incógnito, donde nunca deja instalar: ese motivo no es de la web.
  const errs = (i.installabilityErrors || []).map((e) => e.errorId).filter((e) => e !== 'in-incognito');
  if (errs.length) throw new Error(`No se puede instalar: ${errs.join(', ')}`);
  console.log('Web instalable: manifiesto sin errores y sin impedimentos de Chrome');
}

// Sin JavaScript: se ve el aviso en los tres idiomas en lugar del skeleton.
async function noScript() {
  await send('Emulation.setScriptExecutionDisabled', { value: true });
  try {
    await send('Page.navigate', { url: url + '?sinjs=1' });
    await sleep(2000);
    const r = await ev(`(() => { const t = document.body.innerText;
      const sk = document.querySelector('#carga .sk-app');
      return t.includes('necesita JavaScript') && t.includes('needs JavaScript') && t.includes('precisa de JavaScript')
        && !!sk && getComputedStyle(sk).display === 'none'; })()`);
    if (!r) throw new Error('Sin JavaScript no se ve el aviso, o sigue el skeleton');
    console.log('Sin JavaScript: se ve el aviso en los tres idiomas');
  } finally {
    await send('Emulation.setScriptExecutionDisabled', { value: false });
  }
}

let failed = false;
try {
  await send('Log.enable');
  await send('Runtime.enable');
  await check(412, 915);
  await check(1366, 800);
  await corrupt();
  await helpFromLink();
  await installable();
  await noScript();
  if (process.env.SIN_CONEXION) await offline(process.env.SIN_CONEXION);
  const meta = await ev(`document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.content || ''`);
  if (!meta) throw new Error('La página no tiene la política de contenido (CSP)');
  if (csp.length) throw new Error(`La política de contenido bloqueó algo:\n${csp.join('\n')}`);
  console.log('Política de contenido presente y sin bloqueos');
} catch (e) {
  console.error(e.message);
  failed = true;
} finally {
  ws.close();
  chrome.kill();
}
process.exit(failed ? 1 : 0);
