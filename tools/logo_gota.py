#!/usr/bin/env python3
"""Genera el logo de solo la gota y todos los íconos que salen de él.

Parte de `app/assets/logo-original.png` (600 px, gota con el texto "API Gravity /
ASTM D 1298" debajo), recorta solo las tres gotas y arma:

- `app/assets/logo-gota.png`: cuadro blanco de 600 px con la gota (fuente del resto).
- `app/assets/logo.svg`: el logo del encabezado (PNG de 256 px en línea).
- `app/android/res/mipmap-*/ic_launcher.webp`: ícono clásico de Android.
- `app/android/res/mipmap-*/ic_launcher_foreground.webp`: frente del ícono adaptativo,
  con fondo transparente (el fondo blanco lo pone `ic_launcher_colors.xml`).
- `play/icono-512.png` y `play/grafico-destacado-1024x500.png`: imágenes de la ficha (el
  gráfico también en inglés y portugués, `-en` y `-pt`).

Uso, desde la raíz del repo: `python3 tools/logo_gota.py`. Necesita Pillow y numpy.
"""

import base64
import io
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "app/assets/logo-original.png"
SIDE = 600
# Recorte de las tres gotas con su sombra; el texto empieza en la fila 420.
CROP = (140, 60, 470, 418)
# Alto de la gota respecto al lado del cuadro.
TILE_FILL = 0.72
FG_FILL = 0.60
DENSITIES = {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}
FONTS = Path("/usr/share/fonts/truetype/dejavu")


def drop_on_white() -> Image.Image:
    """Las tres gotas sobre blanco, tal como están en el original."""
    src = Image.open(SRC).convert("RGBA")
    white = Image.new("RGBA", src.size, (255, 255, 255, 255))
    flat = Image.alpha_composite(white, src).convert("RGB")
    return flat.crop(CROP)


def white_to_alpha(img: Image.Image) -> Image.Image:
    """Quita el blanco: alfa según lo lejos que está cada píxel del blanco.

    El interior de las gotas queda opaco con su color original; solo el borde
    suavizado y la sombra quedan semitransparentes.
    """
    rgb = np.asarray(img.convert("RGB")).astype(float)
    alpha = (255.0 - rgb.min(axis=2)) / 255.0
    safe = np.where(alpha > 0, alpha, 1.0)[..., None]
    color = np.clip((rgb - 255.0 * (1.0 - alpha[..., None])) / safe, 0, 255)
    solid = Image.fromarray((rgb.min(axis=2) < 200).astype(np.uint8) * 255)
    solid = np.asarray(solid.filter(ImageFilter.MinFilter(5))) > 0
    color[solid] = rgb[solid]
    alpha[solid] = 1.0
    out = np.dstack([color, alpha * 255.0]).round().astype(np.uint8)
    return Image.fromarray(out, "RGBA")


def place(canvas: Image.Image, drop: Image.Image, fill: float) -> Image.Image:
    """Centra la gota en el lienzo con alto `fill` del lado."""
    h = round(canvas.height * fill)
    w = round(drop.width * h / drop.height)
    small = drop.resize((w, h), Image.LANCZOS)
    x = (canvas.width - w) // 2
    y = (canvas.height - h) // 2
    if small.mode == "RGBA":
        canvas.alpha_composite(small, (x, y))
    else:
        canvas.paste(small, (x, y))
    return canvas


def tile() -> Image.Image:
    """Cuadro blanco de 600 px con las esquinas del original y la gota al centro."""
    src = Image.open(SRC).convert("RGBA")
    corners = src.getchannel("A")
    white = Image.new("RGB", (SIDE, SIDE), (255, 255, 255))
    place(white, drop_on_white(), TILE_FILL)
    out = white.convert("RGBA")
    out.putalpha(corners)
    return out


def foreground(size: int) -> Image.Image:
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    return place(canvas, white_to_alpha(drop_on_white()), FG_FILL)


def write_svg(master: Image.Image) -> None:
    buf = io.BytesIO()
    master.resize((256, 256), Image.LANCZOS).save(buf, "PNG", optimize=True)
    data = base64.b64encode(buf.getvalue()).decode()
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="48" height="48"'
        ' role="img" aria-label="Logo Calculadora API">\n'
        "  <!-- Logo de la calculadora: la gota en PNG de 256 px en línea"
        " (generado por tools/logo_gota.py). -->\n"
        f'  <image width="256" height="256" href="data:image/png;base64,{data}"/>\n'
        "</svg>\n"
    )
    (ROOT / "app/assets/logo.svg").write_text(svg)


def _regular(size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS / "DejaVuSans.ttf"), size)


# Línea bajo el nombre en el gráfico destacado, por idioma de la ficha.
FEATURE_LINE = {
    "es": "Medición de hidrocarburos líquidos",
    "en": "Liquid hydrocarbon measurement",
    "pt": "Medição de hidrocarbonetos líquidos",
}


def feature_graphic(master: Image.Image, lang: str = "es") -> Image.Image:
    """Gráfico destacado de Play: tarjeta con la gota y el nombre a la derecha."""
    img = Image.new("RGB", (1024, 500), (21, 23, 26))
    card = Image.new("RGBA", (362, 362), (0, 0, 0, 0))
    mask = Image.new("L", card.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, 361, 361), radius=32, fill=255)
    white = Image.new("RGBA", card.size, (255, 255, 255, 255))
    card.paste(white, (0, 0), mask)
    place(card, white_to_alpha(drop_on_white()), 0.74)
    img.paste(card, (65, 69), card)
    draw = ImageDraw.Draw(img)
    bold = ImageFont.truetype(str(FONTS / "DejaVuSans-Bold.ttf"), 52)
    # Solo lo que está activo en Android (Gravedad API y VCF, decisión del 23 dic 2026).
    lines = (FEATURE_LINE[lang], "ASTM D1298 · API MPMS 11.1")
    # La letra más grande (hasta 25 px) con la que las dos líneas caben antes del borde.
    size = 25
    while max(draw.textlength(t, font=_regular(size)) for t in lines) > 1024 - 488 - 40:
        size -= 1
    regular = _regular(size)
    draw.text((488, 160), "Calculadora API", font=bold, fill=(236, 238, 241))
    draw.text((488, 242), lines[0], font=regular, fill=(232, 138, 74))
    draw.text((488, 282), lines[1], font=regular, fill=(162, 169, 179))
    return img


def main() -> None:
    master = tile()
    master.save(ROOT / "app/assets/logo-gota.png", optimize=True)
    write_svg(master)
    master.resize((512, 512), Image.LANCZOS).save(ROOT / "play/icono-512.png", optimize=True)
    feature_graphic(master).save(ROOT / "play/grafico-destacado-1024x500.png", optimize=True)
    for lang in ("en", "pt"):
        feature_graphic(master, lang).save(
            ROOT / f"play/grafico-destacado-1024x500-{lang}.png", optimize=True
        )
    res = ROOT / "app/android/res"
    for name, k in DENSITIES.items():
        legacy = master.resize((round(48 * k),) * 2, Image.LANCZOS)
        legacy.save(res / f"mipmap-{name}/ic_launcher.webp", lossless=True)
        foreground(round(108 * k)).save(
            res / f"mipmap-{name}/ic_launcher_foreground.webp", lossless=True
        )


if __name__ == "__main__":
    main()
