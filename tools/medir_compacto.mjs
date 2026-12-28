// Mide la vista en un teléfono de 390 × 759 (táctil): dónde terminan la lectura y el resultado
// en Gravedad API y VCF, con capturas, y la barra del resultado plegada y abierta. Además
// revisa que el texto elegido en cada desplegable quepa sin cortarse, en todas las pantallas,
// en los tres idiomas y en varios anchos (también con letra grande).
// Uso: node tools/medir_compacto.mjs [url] [carpeta de capturas], con la web servida.
import { spawn } from 'node:child_process';
import { writeFileSync, mkdirSync } from 'node:fs';

let url = process.argv[2] || 'http://localhost:8080/';
// Opcional: la web publicada, para medir el «antes» con la misma herramienta.
const baseline = process.argv[4];
const out = process.argv[3] || 'capturas-compacto';
mkdirSync(out, { recursive: true });
const port = 9334;
const chrome = spawn('google-chrome', [
  '--headless=new', '--no-sandbox', '--hide-scrollbars', `--remote-debugging-port=${port}`,
  '--lang=es-CO', '--accept-lang=es-CO', 'about:blank',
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
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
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
  throw new Error(`No pasó: ${what}`);
}
async function shot(name) {
  const r = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(`${out}/${name}.png`, Buffer.from(r.result.data, 'base64'));
}

// Teléfono táctil (puntero grueso, sin hover) o computador con mouse.
async function device(width, height, phone) {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: phone ? 2 : 1, mobile: phone });
  await send('Emulation.setTouchEmulationEnabled', { enabled: phone, maxTouchPoints: phone ? 5 : 0 });
  await send('Emulation.setEmulatedMedia', {
    features: phone
      ? [{ name: 'pointer', value: 'coarse' }, { name: 'hover', value: 'none' }]
      : [{ name: 'pointer', value: 'fine' }, { name: 'hover', value: 'hover' }],
  });
}
const ORDER = ['api', 'vcf', 'linea', 'conversiones', 'tanque', 'agua-etanol', 'medidor', 'probador', 'marina', 'estadistica', 'aforo', 'conciliacion', 'masa-presion', 'camion', 'evaporacion', 'orificio', 'gas-natural', 'medidor-maestro'];
const titleVisible = `(() => { const h = document.getElementById('pantalla-titulo'); return !!(h && h.offsetParent); })()`;
async function open(query, lang = 'es', zoom = 100) {
  await send('Page.navigate', { url });
  await waitFor(`document.readyState === 'complete'`, 'la página carga');
  await ev(`localStorage.setItem('lang', '${lang}'); sessionStorage.clear(); true`);
  await send('Page.navigate', { url: url + query });
  try {
    await waitFor(titleVisible, `abre ${query}`, 8000);
  } catch {
    // Si el enlace no abre la pantalla, se entra por la tarjeta del inicio o la pestaña.
    const i = ORDER.indexOf(new URLSearchParams(query).get('pantalla'));
    await send('Page.navigate', { url });
    await waitFor(`document.querySelectorAll('.home-card, .mod-tab').length > 0`, 'la app abre');
    await ev(`(() => { const b = [...document.querySelectorAll('.home-card, .mod-tab')].filter((x) => x.offsetParent); b[${i}]?.click(); return true; })()`);
    await waitFor(titleVisible, `abre ${query} desde el inicio`);
  }
  if (zoom !== 100) await ev(`document.documentElement.style.fontSize = '${zoom}%'; true`);
  await sleep(600);
}

// Borde inferior (px desde arriba de la ventana) de un elemento visible.
const bottom = (sel) => ev(`(() => { const e = [...document.querySelectorAll('${sel}')].find((x) => x.offsetParent); return e ? Math.round(e.getBoundingClientRect().bottom) : null; })()`);

const report = [];
const log = (s) => { console.log(s); report.push(s); };

async function phoneScreens(tag = '') {
  await device(390, 759, true);
  for (const [name, query, readSel, valueSel] of [
    ['api', '?pantalla=api', '.g-read input', '.results .big .value'],
    ['vcf', '?pantalla=vcf', '.vcf-in input[type=text]', '.results dd.strong'],
  ]) {
    await open(query);
    const read = await bottom(readSel);
    const value = await bottom(valueSel);
    const total = await ev('document.scrollingElement.scrollHeight');
    const seen = (v) => (v != null && v <= 759 ? 'se ve' : 'no se ve');
    log(`${tag}390 × 759 ${name}: lectura termina en ${read} px (${seen(read)}), cifra del resultado en ${value} px (${seen(value)}), alto total ${total} px`);
    await shot(`${tag}compacto-390-${name}`);
    await ev('window.scrollTo(0, document.scrollingElement.scrollHeight); true');
    await sleep(300);
    await shot(`${tag}compacto-390-${name}-abajo`);
  }
  // Barra del resultado: con las correcciones abiertas la cifra queda fuera de la vista.
  await open('?pantalla=api');
  await ev(`(() => { const d = document.querySelector('.card details'); if (d) d.open = true; window.dispatchEvent(new Event('scroll')); return true; })()`);
  await ev('window.scrollTo(0, 1); window.scrollTo(0, 0); true');
  await sleep(600);
  const bar = await ev(`!!document.querySelector('.result-bar')`);
  log(`${tag}Barra del resultado con correcciones abiertas: ${bar ? 'se ve' : 'no aparece'}`);
  await shot(`${tag}barra-plegada`);
  if (await ev(`(() => { const b = document.querySelector('.rb-toggle'); if (b) { b.click(); return true; } return false; })()`)) {
    await sleep(400);
    log(`Barra abierta: ${await ev(`document.querySelector('.result-bar')?.innerText.replace(/\\s+/g, ' ')`)}`);
    await shot(`${tag}barra-abierta`);
  }
}

// Ancho del texto elegido en cada desplegable visible contra el espacio que tiene.
const fitExpr = `(() => {
  const c = document.createElement('canvas').getContext('2d');
  const bad = [];
  for (const s of document.querySelectorAll('select')) {
    if (!s.offsetParent) continue;
    const cs = getComputedStyle(s);
    c.font = cs.font;
    const room = s.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight) - 20;
    for (const o of s.options) {
      const w = c.measureText(o.text).width;
      if (w > room) bad.push(o.text + ' (' + Math.round(w) + ' > ' + Math.round(room) + ')');
    }
  }
  return bad;
})()`;

const DATA_SCREENS = ['aforo', 'conciliacion', 'masa-presion', 'camion', 'evaporacion', 'orificio', 'gas-natural', 'medidor-maestro'];
async function selectsFit() {
  const screens = ['api', 'vcf', 'linea', 'conversiones', 'tanque', 'agua-etanol', 'medidor'];
  let fails = 0;
  for (const [w, h, phone, zoom] of [[320, 760, true, 100], [390, 759, true, 100], [390, 759, true, 130], [412, 915, true, 100], [768, 1024, true, 100], [1024, 768, false, 100], [1366, 650, false, 100], [1920, 1080, false, 100]]) {
    await device(w, h, phone);
    for (const lang of ['es', 'en', 'pt']) {
      // Las pantallas por datos solo en el teléfono: ahí las listas a media fila son más angostas.
      for (const s of w === 412 ? [...screens, ...DATA_SCREENS] : screens) {
        await open(`?pantalla=${s}`, lang, zoom);
        const bad = await ev(fitExpr);
        if (bad?.length) {
          fails += bad.length;
          log(`Corta ${w} px${zoom !== 100 ? ` letra ${zoom} %` : ''} ${lang} ${s}: ${bad.join('; ')}`);
        }
      }
    }
  }
  log(fails ? `Desplegables con texto cortado: ${fails}` : 'Desplegables: todo el texto cabe en todos los anchos e idiomas');
}

// Ayuda con las Novedades a la vista, en teléfono y computador.
async function newsShots() {
  for (const [w, h, phone, name] of [[390, 759, true, 'novedades-390'], [1366, 650, false, 'novedades-1366']]) {
    await device(w, h, phone);
    await open('?pantalla=api');
    await ev(`(() => { const b = document.querySelector('.help-btn'); b && b.click(); return true; })()`);
    await waitFor(`!!document.querySelector('.news')`, 'la Ayuda muestra Novedades');
    await ev(`document.querySelector('.news').scrollIntoView({ block: 'start' }); window.scrollBy(0, -16); true`);
    await sleep(400);
    log(`${name}: ${await ev(`document.querySelectorAll('.news-list li').length`)} novedades`);
    await shot(name);
  }
}

// Pestañas de pantalla ancha: las fijas y la abierta deben verse completas en una fila (sin
// deslizar) desde 1024 px, en los tres idiomas, y cada pestaña en una sola línea. El menú «Más»
// se abre, queda dentro de la ventana, lista las demás y se cierra con Escape devolviendo el
// foco al botón.
async function tabsFit() {
  let fails = 0;
  for (const [w, h] of [[1024, 768], [1366, 650], [1536, 730], [1920, 1080]]) {
    await device(w, h, false);
    for (const lang of ['es', 'en', 'pt']) {
      for (const s of ['api', 'medidor']) {
        await open(`?pantalla=${s}`, lang);
        const m = await ev(`(() => {
          const n = document.querySelector('.modules');
          const tabs = [...n.querySelectorAll('.mod-tab')];
          const hs = tabs.map((t) => t.getBoundingClientRect().height);
          const right = Math.max(...tabs.map((t) => t.getBoundingClientRect().right));
          return { right: Math.round(right), client: Math.round(n.getBoundingClientRect().right), tabs: tabs.length, maxH: Math.max(...hs), minH: Math.min(...hs) };
        })()`);
        let ok = m.right <= m.client && m.maxH === m.minH;
        let menu = '';
        if (s === 'medidor' || lang === 'es') {
          await ev(`(() => { document.getElementById('mas-btn')?.click(); return true; })()`);
          await sleep(300);
          const k = await ev(`(() => {
            const menu = document.getElementById('mas-menu');
            if (!menu) return null;
            const r = menu.getBoundingClientRect();
            return { items: menu.querySelectorAll('.more-item').length, inside: r.right <= innerWidth && r.bottom <= innerHeight };
          })()`);
          if (!k || !k.inside) ok = false;
          menu = k ? `, menú con ${k.items}${k.inside ? '' : ' FUERA de la ventana'}` : ', el menú NO abre';
          await shot(`mas-${w}-${lang}-${s}`);
          // Escape cierra y el foco vuelve al botón.
          const esc = await ev(`(() => {
            document.querySelector('#mas-menu .more-item')?.focus();
            document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
            return new Promise((r) => setTimeout(() => r({ closed: !document.getElementById('mas-menu'), focus: document.activeElement?.id }), 300));
          })()`);
          if (!esc.closed || esc.focus !== 'mas-btn') ok = false;
          menu += esc.closed ? (esc.focus === 'mas-btn' ? ', Escape cierra' : ', Escape cierra sin devolver el foco') : ', Escape NO cierra';
        }
        if (!ok) fails++;
        log(`Pestañas ${w} px ${lang} ${s}: ${m.tabs} pestañas, borde ${m.right} de ${m.client}${ok ? ', caben' : ', NO caben'}${menu}`);
        if (s === 'medidor' || lang === 'es') await shot(`pestanas-${w}-${lang}-${s}`);
      }
    }
  }
  log(fails ? `Pestañas o menú «Más» con fallas: ${fails}` : 'Pestañas: caben desde 1024 px en los tres idiomas y el menú «Más» abre y cierra con Escape');
}

let failed = false;
try {
  if (baseline) {
    const here = url;
    url = baseline;
    await phoneScreens('antes-').catch((e) => log(`antes: ${e.message}`));
    url = here;
  }
  await phoneScreens();
  await newsShots().catch((e) => log(`novedades: ${e.message}`));
  await tabsFit().catch((e) => log(`pestañas: ${e.message}`));
  await selectsFit();
} catch (e) {
  console.error(e.message);
  failed = true;
} finally {
  writeFileSync(`${out}/medidas.txt`, report.join('\n') + '\n');
  ws.close();
  chrome.kill();
}
process.exit(failed ? 1 : 0);
