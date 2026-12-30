// Calculadora API: copia de la web para usarla sin conexión (service worker).
// tools/insertar_sin_conexion.py pone la versión y la lista de archivos al compilar.
//
// - La página va primero por la red: con conexión siempre llega la versión publicada, y sin
//   conexión se usa la copia guardada.
// - Los demás archivos (WASM, JS, CSS) van primero de la copia: sus nombres cambian con cada
//   versión, así que una versión nueva trae archivos nuevos.
// - Al activarse una versión nueva se borran las copias de las anteriores.
const VERSION = '9d29c95de5466b38';
const PREFIX = 'calculadora-api-';
const CACHE = PREFIX + VERSION;
const FILES = ["./", "./assets/calculadora-api-dxh4c27cdb432b19bc4.js", "./assets/calculadora-api_bg-dxh7e185d22ea2eba8.wasm", "./favicon.svg", "./icono-192.png", "./icono-512-mascara.png", "./icono-512.png", "./manifest.webmanifest"];

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener('activate', (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys.filter((k) => k.startsWith(PREFIX) && k !== CACHE).map((k) => caches.delete(k)),
      ))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (e) => {
  const req = e.request;
  if (req.method !== 'GET' || new URL(req.url).origin !== self.location.origin) return;
  if (req.mode === 'navigate') {
    e.respondWith(
      fetch(req)
        .then((res) => {
          if (res.ok) {
            const copy = res.clone();
            caches.open(CACHE).then((c) => c.put('./', copy));
          }
          return res;
        })
        .catch(() => caches.open(CACHE).then((c) => c.match('./'))),
    );
    return;
  }
  e.respondWith(
    caches.open(CACHE).then((c) => c.match(req, { ignoreSearch: true })).then((r) => r || fetch(req)),
  );
});
