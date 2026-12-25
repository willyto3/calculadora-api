"""Inserta el skeleton de carga (app/web/carga-*.html) y el ícono en el index.html que arma dx.

Uso: python3 tools/insertar_carga.py dist/web/public/index.html
La cabeza va antes de </head> y el cuerpo justo después de <div id="main"></div>, para que
la regla «#main:not(:empty) ~ #carga» lo esconda cuando la app dibuja.
"""
import pathlib
import shutil
import sys

raiz = pathlib.Path(__file__).resolve().parent.parent / "app" / "web"
idx = pathlib.Path(sys.argv[1])
html = idx.read_text(encoding="utf-8")
if 'id="carga"' in html:
    sys.exit("el index.html ya tiene el skeleton")
cabeza = (raiz / "carga-head.html").read_text(encoding="utf-8")
cuerpo = (raiz / "carga-body.html").read_text(encoding="utf-8")
main = '<div id="main"></div>'
if html.count("</head>") != 1 or html.count(main) != 1:
    sys.exit("index.html no tiene la forma esperada (</head> y <div id=\"main\"></div>)")
# Ícono de la pestaña: la gota del encabezado. Sin él el navegador pide /favicon.ico en la
# raíz del dominio y deja un 404 en la consola.
shutil.copyfile(raiz.parent / "assets" / "logo.svg", idx.parent / "favicon.svg")
icono = '<link rel="icon" type="image/svg+xml" href="favicon.svg">\n'
html = html.replace("</head>", icono + cabeza + "</head>").replace(main, main + "\n" + cuerpo)
idx.write_text(html, encoding="utf-8")
print(f"skeleton insertado en {idx}")
