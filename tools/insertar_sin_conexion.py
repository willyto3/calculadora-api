"""Deja la web lista para usarse sin conexión: escribe sw.js (service worker) con la lista de
archivos y una versión, y agrega al index.html el script que lo registra.

Uso: python3 tools/insertar_sin_conexion.py dist/web/public
Se corre después de insertar_carga.py y antes de insertar_csp.py, para que la política de
contenido incluya la huella del script de registro.

- La versión es la huella SHA-256 de todos los archivos: cualquier cambio de la app da una
  versión nueva, y el service worker nuevo borra las copias de la anterior (app/web/sw.js).
- Las rutas van relativas («./assets/…»), así sirven en GitHub Pages (/calculadora-api/) y en
  un servidor local.
- Solo se registra en https o en localhost (el navegador no deja otra cosa). La app de
  Android no usa este index.html.
"""
import hashlib
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
idx = root / "index.html"
html = idx.read_text(encoding="utf-8")
template = (pathlib.Path(__file__).resolve().parent.parent / "app" / "web" / "sw.js").read_text(encoding="utf-8")

files = sorted(
    p for p in root.rglob("*")
    if p.is_file() and p.name != "sw.js" and not p.name.startswith(".")
)
if not any(p.suffix == ".wasm" for p in files):
    sys.exit("no encontré el .wasm: ¿se compiló la web?")
digest = hashlib.sha256()
urls = ["./"]
for p in files:
    rel = p.relative_to(root).as_posix()
    digest.update(rel.encode() + b"\0" + p.read_bytes())
    if rel != "index.html":
        urls.append("./" + rel)
version = digest.hexdigest()[:16]
sw = template.replace("__VERSION__", version).replace("__FILES__", json.dumps(urls, ensure_ascii=False))
(root / "sw.js").write_text(sw, encoding="utf-8")

register = (
    "<script>if ('serviceWorker' in navigator && (location.protocol === 'https:' || "
    "location.hostname === 'localhost')) { navigator.serviceWorker.register('./sw.js', "
    "{ scope: './', updateViaCache: 'none' }).catch(function () {}); }</script>"
)
if register not in html:
    if html.count("</body>") != 1:
        sys.exit("index.html no tiene la forma esperada (</body>)")
    html = html.replace("</body>", register + "\n</body>", 1)
    idx.write_text(html, encoding="utf-8")
print(f"sin conexión: versión {version}, {len(urls)} direcciones en la copia")
