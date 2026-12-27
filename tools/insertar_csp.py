"""Pone la política de contenido (CSP) en el index.html de la web, como etiqueta <meta>, porque
GitHub Pages no deja enviar cabeceras propias.

Uso: python3 tools/insertar_csp.py dist/web/public/index.html
Se corre después de insertar_carga.py: los scripts escritos dentro del HTML (tema y skeleton)
se permiten por su huella SHA-256, que se calcula aquí, así que cualquier cambio en ellos
la actualiza sola. Si se vuelve a correr, reemplaza la política anterior.

- script-src: los archivos del mismo sitio, el WASM ('wasm-unsafe-eval') y los scripts del HTML
  por su huella. Sin 'unsafe-eval': la app no usa document::eval ni document::Title de Dioxus
  en la web, que arman código con el constructor Function; lo que hace en la página pasa por
  app/src/puente.js, que wasm-bindgen importa como módulo.
- style-src 'unsafe-inline': el skeleton y Dioxus ponen estilos en atributos style.
- Nada se carga de otros sitios; no se permiten objetos, <base> ni formularios.
  frame-ancestors no va: en <meta> el navegador lo ignora y avisa en la consola.
"""
import base64
import hashlib
import pathlib
import re
import sys

idx = pathlib.Path(sys.argv[1])
html = idx.read_text(encoding="utf-8")
html = re.sub(r'\s*<meta http-equiv="Content-Security-Policy"[^>]*>', "", html)
inline = re.findall(r"<script(?![^>]*\ssrc=)[^>]*>(.*?)</script>", html, re.S)
if not inline:
    sys.exit("no encontré los scripts del skeleton: ¿se corrió insertar_carga.py?")
hashes = " ".join(
    "'sha256-" + base64.b64encode(hashlib.sha256(s.encode("utf-8")).digest()).decode() + "'"
    for s in inline
)
policy = "; ".join([
    "default-src 'self'",
    f"script-src 'self' 'wasm-unsafe-eval' {hashes}",
    "style-src 'self' 'unsafe-inline'",
    "img-src 'self' data:",
    "font-src 'self'",
    "connect-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'none'",
])
meta = f'<meta http-equiv="Content-Security-Policy" content="{policy}">'
charset = '<meta charset="UTF-8">'
if html.count(charset) != 1:
    sys.exit("index.html no tiene la forma esperada (<meta charset>)")
html = html.replace(charset, charset + "\n    " + meta, 1)
# La política tiene que ir antes de cualquier script.
if html.index(meta) > html.index("<script"):
    sys.exit("la política quedó después de un script")
idx.write_text(html, encoding="utf-8")
print(f"política de contenido con {len(inline)} scripts del HTML en {idx}")
