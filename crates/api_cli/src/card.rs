//! Tarjeta PNG del resultado, con los colores, la letra (Roboto) y el logo de la app. Todos los
//! números vienen de [`Output`]: aquí solo se dibujan, con coma decimal como la app en español.

use crate::output::Output;
use tiny_skia::{
    Color, FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke,
    Transform,
};
use ttf_parser::{Face, OutlineBuilder};

const REGULAR: &[u8] = include_bytes!("../assets/Roboto-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../assets/Roboto-Bold.ttf");
const LOGO: &[u8] = include_bytes!("../assets/logo-144.png");

/// Ancho en píxeles lógicos (un teléfono) y escala de la imagen.
const WIDTH: f32 = 420.0;
const SCALE: f32 = 3.0;
const MARGIN: f32 = 16.0;
const PAD: f32 = 16.0;

/// Tokens del tema claro de `app/assets/main.css`.
const BG: u32 = 0xf4f5f7;
const CARD: u32 = 0xffffff;
const TEXT: u32 = 0x1c1f24;
const MUTED: u32 = 0x5c6470;
const ACCENT: u32 = 0xb5581b;
const BORDER: u32 = 0xd9dde3;
const WARNING: u32 = 0x7a4f00;

fn color(c: u32) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}

fn paint(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color(c));
    p.anti_alias = true;
    p
}

struct Font {
    face: Face<'static>,
}

impl Font {
    fn new(data: &'static [u8]) -> Self {
        Self {
            face: Face::parse(data, 0).expect("fuente incluida en el programa"),
        }
    }

    /// Un carácter que la fuente no trae sale como espacio.
    fn glyphs<'a>(
        &'a self,
        s: &'a str,
        size: f32,
    ) -> impl Iterator<Item = (ttf_parser::GlyphId, f32)> + 'a {
        let k = size / f32::from(self.face.units_per_em());
        s.chars().filter_map(move |c| {
            let g = self
                .face
                .glyph_index(c)
                .or_else(|| self.face.glyph_index(' '))?;
            Some((
                g,
                f32::from(self.face.glyph_hor_advance(g).unwrap_or(0)) * k,
            ))
        })
    }

    fn width(&self, s: &str, size: f32) -> f32 {
        self.glyphs(s, size).map(|(_, w)| w).sum()
    }
}

/// Pasa el contorno de una letra a la ruta, con su escala y posición (la fuente crece hacia arriba).
struct Pen<'a> {
    path: &'a mut PathBuilder,
    x: f32,
    y: f32,
    k: f32,
}

impl OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x * self.k, self.y - y * self.k);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x * self.k, self.y - y * self.k);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (ox, oy, k) = (self.x, self.y, self.k);
        self.path
            .quad_to(ox + x1 * k, oy - y1 * k, ox + x * k, oy - y * k);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (ox, oy, k) = (self.x, self.y, self.k);
        self.path.cubic_to(
            ox + x1 * k,
            oy - y1 * k,
            ox + x2 * k,
            oy - y2 * k,
            ox + x * k,
            oy - y * k,
        );
    }
    fn close(&mut self) {
        self.path.close();
    }
}

fn wrap(font: &Font, s: &str, size: f32, max: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split(' ').filter(|w| !w.is_empty()) {
        let last = lines.last_mut().expect("siempre hay una línea");
        let joined = if last.is_empty() {
            word.to_string()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || font.width(&joined, size) <= max {
            *last = joined;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

/// Comienzo de las unidades que pueden seguir a un número en un texto corrido.
const UNITS: [&str; 6] = ["°", "kg/m³", "psig", "kPa", "bar", "×10"];

/// Coma decimal en un texto corrido, solo en los números que llevan unidad: «0.05 °C» cambia,
/// «§9.2.13» y «11.1-2004» no. El espacio queda fijo para no separar el número de su unidad.
fn comma_before_units(s: &str) -> String {
    let words: Vec<&str> = s.split(' ').collect();
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        let unit = words
            .get(i + 1)
            .is_some_and(|n| UNITS.iter().any(|u| n.starts_with(u)));
        if unit && w.trim_start_matches('-').parse::<f64>().is_ok() {
            out += &comma(w);
            out.push('\u{a0}');
        } else {
            out += w;
            out.push(' ');
        }
    }
    out.pop();
    out
}

/// Punto decimal → coma, solo entre cifras ("865.2" sí, "MPMS 11.1" no pasa por aquí).
fn comma(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    (0..c.len())
        .map(|i| {
            let digits = i > 0
                && c[i - 1].is_ascii_digit()
                && c.get(i + 1).is_some_and(char::is_ascii_digit);
            if c[i] == '.' && digits { ',' } else { c[i] }
        })
        .collect()
}

/// Lo que se dibuja. Se arma una vez sin lienzo para medir el alto y otra para pintar.
struct Canvas {
    pixmap: Option<Pixmap>,
    regular: Font,
    bold: Font,
}

impl Canvas {
    fn text(&mut self, s: &str, x: f32, baseline: f32, size: f32, bold: bool, c: u32) {
        let Some(pixmap) = self.pixmap.as_mut() else {
            return;
        };
        let font = if bold { &self.bold } else { &self.regular };
        let k = size / f32::from(font.face.units_per_em());
        let mut path = PathBuilder::new();
        let mut pen_x = x;
        for (g, w) in font.glyphs(s, size) {
            font.face.outline_glyph(
                g,
                &mut Pen {
                    path: &mut path,
                    x: pen_x,
                    y: baseline,
                    k,
                },
            );
            pen_x += w;
        }
        if let Some(p) = path.finish() {
            pixmap.fill_path(
                &p,
                &paint(c),
                FillRule::Winding,
                Transform::from_scale(SCALE, SCALE),
                None,
            );
        }
    }

    /// Tarjeta con esquinas de 12 px y borde de 1 px.
    fn panel(&mut self, y: f32, h: f32) {
        let Some(pixmap) = self.pixmap.as_mut() else {
            return;
        };
        let (l, t, r, b, q) = (MARGIN, y, WIDTH - MARGIN, y + h, 12.0);
        let mut p = PathBuilder::new();
        p.move_to(l + q, t);
        p.line_to(r - q, t);
        p.quad_to(r, t, r, t + q);
        p.line_to(r, b - q);
        p.quad_to(r, b, r - q, b);
        p.line_to(l + q, b);
        p.quad_to(l, b, l, b - q);
        p.line_to(l, t + q);
        p.quad_to(l, t, l + q, t);
        p.close();
        if let Some(p) = p.finish() {
            let tr = Transform::from_scale(SCALE, SCALE);
            pixmap.fill_path(&p, &paint(CARD), FillRule::Winding, tr, None);
            pixmap.stroke_path(&p, &paint(BORDER), &Stroke::default(), tr, None);
        }
    }

    fn logo(&mut self, x: f32, y: f32) {
        let Some(pixmap) = self.pixmap.as_mut() else {
            return;
        };
        if let Ok(img) = Pixmap::decode_png(LOGO) {
            // El PNG mide 144 px: 48 px lógicos a escala 3, sin remuestrear.
            let pp = PixmapPaint {
                quality: FilterQuality::Nearest,
                ..PixmapPaint::default()
            };
            pixmap.draw_pixmap(
                (x * SCALE) as i32,
                (y * SCALE) as i32,
                img.as_ref(),
                &pp,
                Transform::identity(),
                None,
            );
        }
    }

    /// Párrafo; devuelve la altura usada.
    fn paragraph(&mut self, s: &str, y: f32, size: f32, bold: bool, c: u32) -> f32 {
        let lh = size * 1.45;
        let max = WIDTH - 2.0 * (MARGIN + PAD);
        let lines = wrap(
            if bold { &self.bold } else { &self.regular },
            &comma_before_units(s),
            size,
            max,
        );
        for (i, l) in lines.iter().enumerate() {
            self.text(l, MARGIN + PAD, y + lh * i as f32 + size, size, bold, c);
        }
        lh * lines.len() as f32
    }

    /// Fila «etiqueta ... valor»; la etiqueta se parte si no cabe.
    fn row(&mut self, label: &str, value: &str, y: f32) -> f32 {
        let inner = WIDTH - 2.0 * (MARGIN + PAD);
        let vw = self.regular.width(value, 16.0);
        let lines = wrap(&self.regular, label, 14.0, (inner - vw - 12.0).max(120.0));
        for (i, l) in lines.iter().enumerate() {
            self.text(
                l,
                MARGIN + PAD,
                y + 17.0 + 19.0 * i as f32,
                14.0,
                false,
                MUTED,
            );
        }
        self.text(
            value,
            WIDTH - MARGIN - PAD - vw,
            y + 17.0,
            16.0,
            false,
            TEXT,
        );
        (19.0 * lines.len() as f32).max(22.0) + 7.0
    }

    /// Dibuja todo y devuelve el alto en píxeles lógicos.
    fn draw(&mut self, o: &Output, panels: &[(f32, f32)]) -> (f32, Vec<(f32, f32)>) {
        for &(y, h) in panels {
            self.panel(y, h);
        }
        let mut found = Vec::new();
        self.logo(MARGIN, 16.0);
        self.text("Calculadora API", MARGIN + 60.0, 38.0, 22.0, true, TEXT);
        let (first, rest) = match o.norms {
            ("", _) => ("API MPMS 11.1", ""),
            n => n,
        };
        self.text(first, MARGIN + 60.0, 57.0, 14.0, true, TEXT);
        let w = self.bold.width(first, 14.0);
        self.text(rest, MARGIN + 60.0 + w, 57.0, 14.0, false, MUTED);

        let mut y = 80.0;
        let top = y;
        y += PAD;
        y += self.paragraph("Datos", y, 18.0, true, TEXT) + 6.0;
        for (l, v) in &o.inputs {
            y += self.row(l, &comma(v), y);
        }
        y += PAD - 7.0;
        found.push((top, y - top));

        y += 16.0;
        let top = y;
        y += PAD;
        let m = o.main_row();
        y += self.paragraph(&m.label, y, 18.0, true, TEXT) + 4.0;
        let big = comma(&m.shown());
        self.text(&big, MARGIN + PAD, y + 38.0, 42.0, true, ACCENT);
        let bw = self.bold.width(&big, 42.0);
        self.text(
            m.unit,
            MARGIN + PAD + bw + 8.0,
            y + 38.0,
            20.0,
            false,
            MUTED,
        );
        y += 54.0;
        let key = m.key;
        for r in o.rows.iter().filter(|r| !r.is_raw() && r.key != key) {
            let v = format!("{} {}", comma(&r.shown()), r.unit);
            y += self.row(&r.label, v.trim_end(), y);
        }
        y += 4.0;
        if let Some(s) = o.assumptions_line() {
            y += self.paragraph(&format!("Supuestos: {s}."), y, 13.0, false, MUTED) + 6.0;
        }
        for s in &o.warnings {
            y += self.paragraph(&format!("Aviso: {s}."), y, 13.0, true, WARNING) + 6.0;
        }
        y += self.paragraph(&format!("Norma: {}.", o.standard), y, 13.0, false, MUTED);
        y += PAD;
        found.push((top, y - top));

        y += 12.0;
        self.text(
            &format!("Black Dog Solutions · {}", crate::version()),
            MARGIN,
            y + 11.0,
            11.0,
            false,
            MUTED,
        );
        (y + 11.0 + MARGIN, found)
    }
}

/// PNG de la tarjeta.
pub fn png(o: &Output) -> Result<Vec<u8>, String> {
    let mut c = Canvas {
        pixmap: None,
        regular: Font::new(REGULAR),
        bold: Font::new(BOLD),
    };
    let (height, panels) = c.draw(o, &[]);
    let (w, h) = ((WIDTH * SCALE) as u32, (height * SCALE).ceil() as u32);
    let mut pixmap = Pixmap::new(w, h).ok_or("tamaño de imagen no válido")?;
    let full = Rect::from_xywh(0.0, 0.0, w as f32, h as f32).ok_or("tamaño de imagen no válido")?;
    pixmap.fill_rect(full, &paint(BG), Transform::identity(), None);
    c.pixmap = Some(pixmap);
    c.draw(o, &panels);
    c.pixmap
        .ok_or("sin lienzo")?
        .encode_png()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands;

    #[test]
    fn comma_only_between_digits() {
        assert_eq!(comma("865.2 kg/m³"), "865,2 kg/m³");
        assert_eq!(comma("crudo. 5"), "crudo. 5");
        assert_eq!(
            comma_before_units("difieren 0.20 °C, más de 0.05 °C: D1298-24 §9.2.13"),
            "difieren 0,20\u{a0}°C, más de 0,05\u{a0}°C: D1298-24 §9.2.13"
        );
        assert_eq!(
            comma_before_units("sin redondear, 72.518872 psig; a 0.2 ×10⁻⁶ 1/°C"),
            "sin redondear, 72,518872\u{a0}psig; a 0,2\u{a0}×10⁻⁶ 1/°C"
        );
    }

    #[test]
    fn embedded_fonts_cover_every_character_shown() {
        let (r, b) = (Font::new(REGULAR), Font::new(BOLD));
        for line in crate::selftest::commands_for_tests() {
            let argv: Vec<String> = line.split_whitespace().map(String::from).collect();
            let o = commands::run(&argv).unwrap();
            let mut s = format!("{}{}", o.standard, o.assumptions.join(""));
            s.extend(o.warnings.iter().map(String::as_str));
            s.extend(o.inputs.iter().flat_map(|(a, b)| [a.as_str(), b.as_str()]));
            for row in o.rows.iter().filter(|r| !r.is_raw()) {
                s += &format!("{}{}{}", row.label, row.shown(), row.unit);
            }
            for c in s.chars() {
                assert!(
                    r.face.glyph_index(c).is_some() && b.face.glyph_index(c).is_some(),
                    "falta «{c}»"
                );
            }
        }
    }

    #[test]
    fn card_is_a_png_and_grows_with_its_content() {
        let size = |line: &str| {
            let argv: Vec<String> = line.split_whitespace().map(String::from).collect();
            let img = Pixmap::decode_png(&png(&commands::run(&argv).unwrap()).unwrap()).unwrap();
            (img.width(), img.height())
        };
        let short = size("vcf --api 32 --t 95 --ut F");
        let long = size("lectura --tipo d15 --valor 858.3 --t 25 --t2 25.2 --ut C --menisco 0.7");
        assert_eq!(short.0, 1260);
        assert!(long.1 > short.1);
    }
}
