// Puente entre la app y el navegador: todo lo que la app hace en la página (historial,
// almacenamiento, foco, portapapeles, tema). En la web lo importa wasm-bindgen como módulo, así
// la política de contenido no necesita 'unsafe-eval'. En Android, `puente.rs` lo corre con
// document::eval (allí no hay esa política). Cada función se usa desde `app/src/puente.rs`.

const narrowQuery = '(max-width: 899px)';

// Historial: "1|vcf" = ayuda abierta sobre VCF; "0|tanque" = Tanque sin ayuda; vacío si no hay
// estado. Sobrevive a la recarga.
export function historyState() {
  const s = history.state;
  return (s && s.pantalla) ? ((s.ayuda ? '1' : '0') + '|' + s.pantalla) : '';
}

// Avisa cada vez que cambia el historial (Atrás, «Volver»), con el mismo formato.
export function listenBack(cb) {
  window.addEventListener('popstate', (e) => {
    const s = e.state;
    cb((s && s.ayuda ? '1' : '0') + '|' + ((s && s.pantalla) || ''));
  });
}

// Trae la pestaña activa a la vista (en el teléfono la barra se desliza).
export function tabIntoView() {
  setTimeout(() => document.querySelector('.mod-tab.on')
    ?.scrollIntoView({ block: 'nearest', inline: 'nearest' }), 50);
}

// Al cambiar de pantalla: arriba de todo y el foco en su título (lector de pantalla). El foco va
// al título del inicio si se ve (teléfono) y, si no, al de la calculadora.
export function screenTop() {
  setTimeout(() => {
    window.scrollTo(0, 0);
    document.querySelector('.mod-tab.on')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const h = document.getElementById('inicio-titulo');
    (h && h.offsetParent ? h : document.getElementById('pantalla-titulo'))?.focus({ preventScroll: true });
  }, 50);
}

// Pantalla angosta (teléfono o tableta vertical): el mismo corte de 900 px que usa el CSS.
export function narrow() {
  return matchMedia(narrowQuery).matches;
}

// «Volver» hace lo mismo que Atrás; si no hay historial, avisa igual.
export function closeHelp() {
  if (history.state && history.state.ayuda) { history.back(); }
  else { window.dispatchEvent(new PopStateEvent('popstate', { state: null })); }
}

// Abre la ayuda con una entrada en el historial, para que Atrás la cierre.
export function openHelp(key) {
  try { history.pushState({ ayuda: true, pantalla: key, pushed: true }, ''); } catch (e) {}
  setTimeout(() => { window.scrollTo(0, 0); document.getElementById('ayuda-titulo')?.focus(); }, 0);
}

// Cambia de pantalla en el historial: el inicio es la base; una calculadora queda encima (o
// reemplaza a otra), para que Atrás vuelva al inicio.
export function goTo(key) {
  const s = history.state;
  if (key === 'inicio') {
    if (s && s.pushed) { history.back(); }
    else { try { history.replaceState({ pantalla: 'inicio' }, ''); } catch (e) {} }
  } else {
    try {
      if (s && s.pushed) { history.replaceState({ pantalla: key, pushed: true }, ''); }
      else { history.pushState({ pantalla: key, pushed: true }, ''); }
    } catch (e) {}
  }
  screenTop();
}

// Abre la pantalla de un enlace. La dirección queda sin los datos del enlace (solo ayuda=1,
// pasos=1 y tabla=1): al recargar vuelve lo escrito después. En pantalla angosta queda encima del inicio.
export function openLinked(key, narrowScreen) {
  const q = location.search.replace(/^\?/, '').split('&')
    .filter((p) => p === 'ayuda=1' || p === 'pasos=1' || p === 'tabla=1');
  const u = location.pathname + (q.length ? '?' + q.join('&') : '') + location.hash;
  try {
    if (narrowScreen) {
      history.replaceState({ pantalla: 'inicio' }, '', u);
      history.pushState({ pantalla: key, pushed: true }, '', u);
    } else {
      history.replaceState({ pantalla: key }, '', u);
    }
  } catch (e) {}
  tabIntoView();
}

// Deja el historial en el inicio (sin pantalla guardada).
export function replaceHome() {
  try { history.replaceState({ pantalla: 'inicio' }, ''); } catch (e) {}
}

// Avisa si la cifra del resultado quedó fuera de la pantalla, o si hay un campo con foco
// (teclado abierto): en los dos casos la barra fija se oculta o se muestra.
export function watchResult(cb) {
  let last = null, el = null, inView = true, queued = false;
  const send = () => {
    const a = document.activeElement;
    const typing = a && (a.tagName === 'INPUT' || a.tagName === 'SELECT' || a.tagName === 'TEXTAREA');
    const hide = !!el && !inView && !typing;
    if (hide !== last) { last = hide; cb(hide); }
  };
  const io = new IntersectionObserver((es) => { for (const e of es) inView = e.isIntersecting; send(); });
  const attach = () => {
    const n = document.querySelector('#resultado .big');
    if (n !== el) { if (el) io.unobserve(el); el = n; inView = true; if (el) io.observe(el); else send(); }
  };
  new MutationObserver(() => {
    if (!queued) { queued = true; requestAnimationFrame(() => { queued = false; attach(); }); }
  }).observe(document.body, { childList: true, subtree: true });
  document.addEventListener('focusin', send);
  document.addEventListener('focusout', () => setTimeout(send, 0));
  attach();
  send();
}

// Resumen corto para el lector de pantalla: una línea (el error, la cifra principal o los
// valores destacados), un momento después de que se deja de escribir.
export function liveSummary() {
  const box = document.getElementById('resumen-vivo');
  if (!box) return;
  let tm = null, prev = '';
  // Sin lo que el lector no lee (aria-hidden): «@» va con un «a» solo para él.
  const txt = (e) => {
    if (!e) return '';
    const c = e.cloneNode(true);
    c.querySelectorAll('[aria-hidden="true"]').forEach((x) => x.remove());
    return c.textContent.replace(/\s+/g, ' ').trim();
  };
  const update = () => {
    tm = null;
    let out = '';
    for (const c of document.querySelectorAll('main.app .col.res')) {
      if (!c.offsetParent) continue;
      const err = c.querySelector('.error'); if (err) { out = txt(err); break; }
      const big = c.querySelector('.big'); if (big) { out = txt(big); break; }
      const st = [...c.querySelectorAll('dd.strong')].slice(0, 3)
        .map((d) => txt(d.previousElementSibling) + ': ' + txt(d));
      if (st.length) { out = st.join('; '); break; }
      const row = c.querySelector('tbody tr'); if (row) { out = txt(row); break; }
    }
    if (out !== prev) { prev = out; box.textContent = out; }
  };
  new MutationObserver((ms) => {
    if (ms.every((m) => box.contains(m.target))) return;
    clearTimeout(tm);
    tm = setTimeout(update, 800);
  }).observe(document.body, { childList: true, subtree: true, characterData: true });
  // Al abrir se espera igual: antes de leer el enlace y el idioma se ve un instante el ejemplo inicial.
  tm = setTimeout(update, 800);
}

// Lleva al resultado completo y le pasa el foco (lector de pantalla).
export function goResult() {
  const el = document.getElementById('resultado');
  if (el) {
    const reduce = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
    el.scrollIntoView({ behavior: reduce ? 'auto' : 'smooth', block: 'start' });
    el.focus({ preventScroll: true });
  }
}

// Foco en un elemento por su id; con `later`, en el siguiente ciclo.
export function focusId(id, later) {
  const f = () => document.getElementById(id)?.focus();
  if (later) setTimeout(f, 0); else f();
}

// Al cerrar la ayuda, el foco vuelve al botón que la abrió.
export function focusHelpBtn() {
  setTimeout(() => document.querySelector('.help-btn')?.focus(), 0);
}

// Tema guardado: "light", "dark" o "system".
export function getTheme() {
  let t = null; try { t = localStorage.getItem('theme'); } catch (e) {}
  return t || 'system';
}

// Pone el tema en <html> (data-theme) y, con `save`, lo guarda. "system" quita el atributo.
export function applyTheme(theme, save) {
  if (theme === 'light' || theme === 'dark') document.documentElement.dataset.theme = theme;
  else delete document.documentElement.dataset.theme;
  if (save) { try { localStorage.setItem('theme', theme); } catch (e) {} }
}

// Idioma guardado o, si no hay, el del equipo.
export function getLang() {
  let l = null; try { l = localStorage.getItem('lang'); } catch (e) {}
  return l || navigator.language || 'es';
}

export function saveLang(key) {
  try { localStorage.setItem('lang', key); } catch (e) {}
}

// Idioma del documento (lectores de pantalla y traducción del navegador).
export function setDocLang(key) {
  document.documentElement.lang = key;
}

export function setTitle(title) {
  document.title = title;
}

export function search() {
  return location.search || '';
}

// Lo escrito en la pestaña (sessionStorage).
export function storeRead(key) {
  let s = null; try { s = sessionStorage.getItem(key); } catch (e) {}
  return s || '';
}

export function storeWrite(key, value) {
  try { sessionStorage.setItem(key, value); } catch (e) {}
}

export function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

// Copia el texto al portapapeles; devuelve si se pudo (con execCommand de respaldo).
export async function copyText(t) {
  try { await navigator.clipboard.writeText(t); return true; } catch (e) {
    const a = document.createElement('textarea');
    a.value = t; a.setAttribute('readonly', '');
    a.style.position = 'fixed'; a.style.opacity = '0';
    document.body.appendChild(a); a.select();
    let ok = false; try { ok = document.execCommand('copy'); } catch (e2) {}
    a.remove();
    return ok;
  }
}

// Dirección donde está abierta la web (GitHub Pages o un servidor propio), sin la parte «?…».
export function pageAddress() {
  return location.origin + location.pathname;
}
