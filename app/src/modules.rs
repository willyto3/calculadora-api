//! Calculadoras sencillas descritas por datos: cada una es una lista de campos (número, lista o
//! elección) y una función que calcula bloques de renglones. Las usan las pantallas de MPMS
//! 12.2.4, 12.2.5, 4.9.4, 13.2, 13.3, 17.9, 17.4, 2.2A, 23.1, 16.2, 18.2, 19.1, 14.3 y 14.5, que comparten la misma forma: un modo, unos datos y unas
//! tablas de resultado. El cálculo está en `api_core`; aquí solo se leen los datos y se
//! presentan los resultados redondeados como pide cada norma.

use crate::conv::Row;
use crate::form::{Screen, build_query, parse_num, url_decode};
use crate::i18n::{Lang, n};
use api_core::norm::{Cite, NormError};
use std::collections::BTreeMap;

/// Texto en español, inglés y portugués.
pub type T3 = [&'static str; 3];

pub fn pick(lang: Lang, t: &T3) -> &'static str {
    match lang {
        Lang::Es => t[0],
        Lang::En => t[1],
        Lang::Pt => t[2],
    }
}

/// Lo escrito en una de estas pantallas, campo por campo.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModForm {
    pub vals: BTreeMap<String, String>,
}

impl ModForm {
    pub fn get(&self, k: &str) -> &str {
        self.vals.get(k).map(String::as_str).unwrap_or("")
    }

    pub fn set(&mut self, k: &str, v: String) {
        self.vals.insert(k.to_string(), v);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Un número.
    Num,
    /// Varios números o renglones (un área de texto).
    Area,
    /// Varios renglones con un nombre delante de los números (un área de texto).
    Named,
    /// Una opción de la lista: clave y texto.
    Choice(&'static [(&'static str, T3)]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Field {
    pub key: &'static str,
    pub label: T3,
    pub kind: Kind,
    /// Vacío permitido (el cálculo pone su valor por defecto).
    pub optional: bool,
    pub hint: Option<T3>,
    /// Solo se ve con estos valores del campo `modo`.
    pub modes: &'static [&'static str],
    /// Solo se ve si otro campo de opciones tiene uno de estos valores.
    pub when: Option<(&'static str, &'static [&'static str])>,
    /// Media fila: dos campos cortos seguidos comparten renglón.
    pub half: bool,
    /// Puede ser negativo (temperaturas, correcciones): sin teclado decimal, que en el iPhone no
    /// trae el signo menos.
    pub signed: bool,
    /// Cantidad que se puede escribir con separador de miles: dice al lado cómo se leyó.
    pub qty: bool,
    /// Ese aviso solo con estos valores de otro campo (la unidad en que tres decimales son raros).
    pub qty_when: Option<(&'static str, &'static [&'static str])>,
}

impl Field {
    const fn new(
        key: &'static str,
        label: T3,
        kind: Kind,
        half: bool,
        modes: &'static [&'static str],
    ) -> Field {
        Field {
            key,
            label,
            kind,
            optional: false,
            hint: None,
            modes,
            when: None,
            half,
            signed: false,
            qty: false,
            qty_when: None,
        }
    }

    /// Un número obligatorio, a media fila.
    pub const fn num(key: &'static str, label: T3, modes: &'static [&'static str]) -> Field {
        Field::new(key, label, Kind::Num, true, modes)
    }

    /// Un número que puede quedar vacío, a media fila.
    pub const fn opt(key: &'static str, label: T3, modes: &'static [&'static str]) -> Field {
        let mut f = Field::num(key, label, modes);
        f.optional = true;
        f
    }

    /// Varios números o renglones.
    pub const fn area(key: &'static str, label: T3, modes: &'static [&'static str]) -> Field {
        Field::new(key, label, Kind::Area, false, modes)
    }

    /// Renglones con nombre y números, como los componentes de un gas.
    pub const fn named(key: &'static str, label: T3, modes: &'static [&'static str]) -> Field {
        Field::new(key, label, Kind::Named, false, modes)
    }

    /// Una opción de una lista.
    pub const fn choice(
        key: &'static str,
        label: T3,
        options: &'static [(&'static str, T3)],
        modes: &'static [&'static str],
    ) -> Field {
        Field::new(key, label, Kind::Choice(options), false, modes)
    }

    /// Puede quedar vacío.
    pub const fn optional(mut self) -> Field {
        self.optional = true;
        self
    }

    /// Con un texto de ayuda debajo.
    pub const fn hint(mut self, h: T3) -> Field {
        self.hint = Some(h);
        self
    }

    /// Visible solo con estos valores de otro campo.
    pub const fn when(mut self, key: &'static str, values: &'static [&'static str]) -> Field {
        self.when = Some((key, values));
        self
    }

    /// Admite valores negativos.
    pub const fn signed(mut self) -> Field {
        self.signed = true;
        self
    }

    /// Volumen, peso o lectura de contador.
    pub const fn qty(mut self) -> Field {
        self.qty = true;
        self
    }

    /// Cantidad solo con estos valores de otro campo.
    pub const fn qty_when(mut self, key: &'static str, values: &'static [&'static str]) -> Field {
        self.qty = true;
        self.qty_when = Some((key, values));
        self
    }

    /// Cómo se leyó lo escrito, si se puede confundir con miles.
    pub fn qty_hint(&self, lang: Lang, f: &ModForm) -> Option<String> {
        let on = self.qty && self.qty_when.is_none_or(|(k, v)| v.contains(&f.get(k)));
        on.then(|| crate::i18n::qty_hint_any(lang, f.get(self.key)))
            .flatten()
    }

    /// A lo ancho aunque sea un número.
    pub const fn wide(mut self) -> Field {
        self.half = false;
        self
    }

    /// A media fila aunque sea una lista.
    pub const fn narrow(mut self) -> Field {
        self.half = true;
        self
    }
}

/// Un bloque de resultados con su título.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub title: String,
    pub rows: Vec<Row>,
    pub notes: Vec<String>,
}

impl Block {
    /// Agrega una nota si se cumple la condición.
    pub fn with_note_if(mut self, cond: bool, note: &str) -> Self {
        if cond {
            self.notes.push(note.to_string());
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// Falta un dato: la clave del campo.
    Missing(&'static str),
    /// Un número que no se entiende: el texto escrito.
    NotANumber(String),
    /// Datos que no sirven: el mensaje.
    Bad(String),
    /// Un dato que debe ser mayor que cero: la clave del campo.
    NotPositive(&'static str),
    /// Un dato que no puede ser negativo: la clave del campo.
    Negative(&'static str),
    /// Un dato que debe ser un número entero entre dos límites: clave, mínimo y máximo.
    NotWhole(&'static str, u32, u32),
}

pub struct Spec {
    pub screen: Screen,
    pub title: T3,
    pub intro: T3,
    pub fields: &'static [Field],
    pub compute: fn(&ModForm, Lang) -> Result<Vec<Block>, Problem>,
    /// Norma y sección de lo calculado, según el modo.
    pub cite: fn(&ModForm, Lang) -> String,
    /// Valores iniciales (por ejemplo, el modo).
    pub defaults: &'static [(&'static str, &'static str)],
    /// Pasos del cálculo (qué se calcula, sección, datos y resultado sin redondear), sin
    /// ecuaciones. `None` si el modo no tiene resultado.
    pub steps: fn(&ModForm, Lang) -> Option<Vec<crate::steps::Step>>,
}

impl Spec {
    pub fn form(&self) -> ModForm {
        let mut f = ModForm::default();
        for (k, v) in self.defaults {
            f.set(k, v.to_string());
        }
        f
    }

    /// Campos visibles con el modo elegido.
    pub fn visible(&self, f: &ModForm) -> Vec<&'static Field> {
        let mode = f.get("modo");
        self.fields
            .iter()
            .filter(|x| x.modes.is_empty() || x.modes.contains(&mode))
            .filter(|x| x.when.is_none_or(|(k, vals)| vals.contains(&f.get(k))))
            .collect()
    }

    /// ¿Hay algo escrito en los campos de números del modo?
    pub fn is_empty(&self, f: &ModForm) -> bool {
        self.visible(f)
            .iter()
            .filter(|x| !matches!(x.kind, Kind::Choice(_)))
            .all(|x| f.get(x.key).trim().is_empty())
    }

    pub fn label(&self, lang: Lang, key: &str) -> &'static str {
        self.fields
            .iter()
            .find(|x| x.key == key)
            .map(|x| pick(lang, &x.label))
            .unwrap_or("")
    }

    /// Datos escritos del modo, para «Copiar pasos»: rótulo y texto con el separador del idioma.
    pub fn inputs(&self, lang: Lang, f: &ModForm) -> Vec<(String, String)> {
        self.visible(f)
            .into_iter()
            .filter(|x| !f.get(x.key).trim().is_empty())
            .map(|x| {
                let v = f.get(x.key);
                let shown = match x.kind {
                    Kind::Choice(opts) => opts
                        .iter()
                        .find(|(k, _)| *k == v)
                        .map(|(_, t)| pick(lang, t).to_string())
                        .unwrap_or_else(|| v.to_string()),
                    // Renglones de un área: separados con « / » para que quepan en una celda.
                    Kind::Area | Kind::Named => crate::i18n::n(
                        lang,
                        v.lines()
                            .map(str::trim)
                            .filter(|l| !l.is_empty())
                            .collect::<Vec<_>>()
                            .join(" / "),
                    ),
                    Kind::Num => crate::i18n::n(lang, v.trim()),
                };
                (pick(lang, &x.label).to_string(), shown)
            })
            .collect()
    }

    /// Lee el enlace (`?pantalla=…&campo=valor`). Devuelve el formulario y los nombres de los
    /// parámetros que no sirven.
    /// Datos borrados para escribir otro caso: quedan las opciones (modo, unidades).
    pub fn cleared(&self, f: &ModForm) -> ModForm {
        let mut out = f.clone();
        for x in self.fields {
            if !matches!(x.kind, Kind::Choice(_)) {
                out.set(x.key, String::new());
            }
        }
        out
    }

    /// Enlace con los datos de la pantalla (lo lee `parse_query`): cada campo por su clave.
    pub fn to_query(&self, f: &ModForm) -> String {
        let mut pairs: Vec<(&str, &str)> = vec![("pantalla", self.screen.key())];
        pairs.extend(self.fields.iter().map(|x| (x.key, f.get(x.key))));
        build_query(&pairs)
    }

    pub fn parse_query(&self, query: &str) -> (ModForm, Vec<&'static str>) {
        let mut f = self.form();
        let mut problems = Vec::new();
        for pair in query
            .trim_start_matches('?')
            .split('&')
            .filter(|p| !p.is_empty())
        {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let Some(key) = url_decode(k) else { continue };
            let Some(field) = self.fields.iter().find(|x| x.key == key) else {
                continue;
            };
            let v = url_decode(v)
                .map(|v| v.trim().to_string())
                .unwrap_or_default();
            let ok = match field.kind {
                Kind::Choice(opts) => opts.iter().any(|(k, _)| *k == v.to_lowercase()),
                Kind::Num => parse_num(&v).is_some(),
                Kind::Area => numbers(&v).is_ok(),
                Kind::Named => named_lines(&v).is_ok(),
            };
            if ok {
                let v = if matches!(field.kind, Kind::Choice(_)) {
                    v.to_lowercase()
                } else {
                    v
                };
                f.set(field.key, v);
            } else {
                problems.push(field.key);
            }
        }
        if !problems.is_empty() {
            // No se calcula con datos a medias (README, «Enlaces»): quedan solo las opciones.
            for x in self.fields {
                if !matches!(x.kind, Kind::Choice(_)) {
                    f.set(x.key, String::new());
                }
            }
        }
        (f, problems)
    }
}

/// Números separados por espacios, punto y coma o saltos de línea (la coma decimal vale).
pub fn numbers(s: &str) -> Result<Vec<f64>, Problem> {
    s.split(|c: char| c.is_whitespace() || c == ';')
        .filter(|t| !t.is_empty())
        .map(|t| parse_num(t).ok_or_else(|| Problem::NotANumber(t.to_string())))
        .collect()
}

/// Renglones de números (uno por línea).
pub fn lines(s: &str) -> Result<Vec<Vec<f64>>, Problem> {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(numbers)
        .collect()
}

/// Renglones con un nombre, que puede faltar, y sus números. El nombre termina en el primer
/// número: «n-hexano 60 4755,9 …».
pub fn named_lines(s: &str) -> Result<Vec<(String, Vec<f64>)>, Problem> {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut name = String::new();
            let mut xs = Vec::new();
            for t in l
                .split(|c: char| c.is_whitespace() || c == ';')
                .filter(|t| !t.is_empty())
            {
                match parse_num(t) {
                    Some(x) => xs.push(x),
                    None if xs.is_empty() => {
                        if !name.is_empty() {
                            name.push(' ');
                        }
                        name.push_str(t);
                    }
                    None => return Err(Problem::NotANumber(t.to_string())),
                }
            }
            if xs.is_empty() {
                Err(Problem::NotANumber(name))
            } else {
                Ok((name, xs))
            }
        })
        .collect()
}

/// Un número obligatorio u opcional (vacío = `None`).
pub fn num(f: &ModForm, key: &'static str, required: bool) -> Result<Option<f64>, Problem> {
    let s = f.get(key).trim();
    if s.is_empty() {
        return if required {
            Err(Problem::Missing(key))
        } else {
            Ok(None)
        };
    }
    parse_num(s)
        .map(Some)
        .ok_or_else(|| Problem::NotANumber(s.to_string()))
}

pub fn need(f: &ModForm, key: &'static str) -> Result<f64, Problem> {
    Ok(num(f, key, true)?.unwrap_or(0.0))
}

/// Un número obligatorio mayor que cero.
pub fn need_pos(f: &ModForm, key: &'static str) -> Result<f64, Problem> {
    let x = need(f, key)?;
    if x > 0.0 {
        Ok(x)
    } else {
        Err(Problem::NotPositive(key))
    }
}

/// Un número obligatorio que no puede ser negativo.
pub fn need_nonneg(f: &ModForm, key: &'static str) -> Result<f64, Problem> {
    let x = need(f, key)?;
    if x >= 0.0 {
        Ok(x)
    } else {
        Err(Problem::Negative(key))
    }
}

/// Un número opcional mayor que cero (vacío = `None`).
pub fn opt_pos(f: &ModForm, key: &'static str) -> Result<Option<f64>, Problem> {
    match num(f, key, false)? {
        Some(x) if x <= 0.0 => Err(Problem::NotPositive(key)),
        x => Ok(x),
    }
}

/// Un entero obligatorio entre `min` y `max` (no se corta: 5,9 no es 5).
pub fn need_count(f: &ModForm, key: &'static str, min: u32, max: u32) -> Result<usize, Problem> {
    let x = need(f, key)?;
    if x.fract() == 0.0 && x >= min as f64 && x <= max as f64 {
        Ok(x as usize)
    } else {
        Err(Problem::NotWhole(key, min, max))
    }
}

/// Texto del problema para la pantalla: el nombre del campo y lo que le falta.
pub fn problem_text(spec: &Spec, lang: Lang, p: &Problem) -> Option<String> {
    let l = |k: &str| spec.label(lang, k);
    Some(match p {
        Problem::NotPositive(k) => match lang {
            Lang::Es => format!("«{}» debe ser mayor que cero.", l(k)),
            Lang::En => format!("“{}” must be greater than zero.", l(k)),
            Lang::Pt => format!("«{}» deve ser maior que zero.", l(k)),
        },
        Problem::Negative(k) => match lang {
            Lang::Es => format!("«{}» no puede ser negativo.", l(k)),
            Lang::En => format!("“{}” cannot be negative.", l(k)),
            Lang::Pt => format!("«{}» não pode ser negativo.", l(k)),
        },
        Problem::NotWhole(k, a, b) => match lang {
            Lang::Es => format!("«{}» debe ser un número entero de {a} a {b}.", l(k)),
            Lang::En => format!("“{}” must be a whole number from {a} to {b}.", l(k)),
            Lang::Pt => format!("«{}» deve ser um número inteiro de {a} a {b}.", l(k)),
        },
        _ => return None,
    })
}

/// Aviso de un dato que calcula pero no parece una medida. Los topes de cada pantalla son criterio
/// nuestro (la norma no los fija), así que no cita ninguna.
pub fn odd(lang: Lang, what: &str) -> String {
    match lang {
        Lang::Es => format!("«{what}» parece un error: revisa el número y la unidad."),
        Lang::En => format!("“{what}” looks like a mistake: check the number and the unit."),
        Lang::Pt => format!("«{what}» parece um erro: confira o número e a unidade."),
    }
}

/// Temperatura de líquido, °F, fuera de lo que cubre MPMS 11.1-2004 (§11.1.6.1 paso 1).
pub fn odd_liquid(t_f: f64) -> bool {
    !(-58.0..=302.0).contains(&t_f)
}

/// Temperatura ambiente, °F, que no se da en la Tierra (−76 a 140 °F, o sea −60 a 60 °C).
pub fn odd_ambient(t_f: f64) -> bool {
    !(-76.0..=140.0).contains(&t_f)
}

/// Un renglón con el valor redondeado a `dec` decimales (ya redondeado por la norma) y el valor
/// sin redondear con `raw_dec`.
pub fn row(lang: Lang, unit: &str, x: f64, dec: usize, raw: f64, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{x:.dec$}")),
        raw: n(lang, format!("{raw:.raw_dec$}")),
    }
}

/// Decimales para mostrar `x` con cuatro cifras significativas, cuando la escala depende de los
/// datos.
pub fn four_figures(x: f64) -> usize {
    if x == 0.0 || !x.is_finite() {
        return 2;
    }
    (3 - x.abs().log10().floor() as i32).clamp(0, 14) as usize
}

/// Un renglón con cuatro cifras significativas.
pub fn figures_row(lang: Lang, label: &str, x: f64) -> Row {
    let d = four_figures(x);
    let rounded = api_core::mpms11_5::round_half_up(x, 10f64.powi(-(d as i32)));
    row(lang, label, rounded, d, x, d + 4)
}

/// Un renglón de un conteo o de un dato sin redondeo propio.
pub fn plain(unit: &str, text: String) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: text.clone(),
        raw: text,
    }
}

pub fn block(lang: Lang, title: &T3, rows: Vec<Row>) -> Block {
    Block {
        title: pick(lang, title).to_string(),
        rows,
        notes: Vec::new(),
    }
}

/// La cita de la norma en el idioma de la pantalla: las secciones y los números no cambian.
pub fn localize_cite(lang: Lang, s: &str) -> String {
    let pairs: &[(&str, &str)] = match lang {
        Lang::Es => return s.to_string(),
        Lang::En => &[
            (" y ", " and "),
            ("Anexo", "Annex"),
            ("Apéndice", "Appendix"),
            ("Tabla", "Table"),
            ("Ec.", "Eq."),
            (" a ", " to "),
            ("paso", "step"),
        ],
        Lang::Pt => &[
            (" y ", " e "),
            ("Apéndice", "Apêndice"),
            ("Tabla", "Tabela"),
            ("Ec.", "Eq."),
            ("paso", "passo"),
        ],
    };
    pairs
        .iter()
        .fold(s.to_string(), |acc, (a, b)| acc.replace(a, b))
}

/// Un error del núcleo como mensaje de la pantalla: el texto, en su idioma, y al final la norma y
/// la sección, salvo que el texto ya traiga una.
pub fn norm_problem(lang: Lang, e: &NormError, text: &str) -> Problem {
    Problem::Bad(match e.cite {
        Some(c) if !text.contains('§') => with_cite(lang, c, text),
        _ => text.to_string(),
    })
}

/// «Texto (MPMS 16.2 §6.1.1).»: la cita antes del punto final.
pub fn with_cite(lang: Lang, c: Cite, text: &str) -> String {
    let section = localize_cite(lang, c.section);
    let text = text.strip_suffix('.').unwrap_or(text);
    format!("{text} ({} {section}).", c.norm.short_name())
}

pub fn spec(s: Screen) -> Option<&'static Spec> {
    SPECS.iter().copied().find(|x| x.screen == s)
}

pub static SPECS: &[&Spec] = &[
    &crate::prover::SPEC,
    &crate::marine::SPEC,
    &crate::stats::SPEC,
    &crate::strapping::SPEC,
    &crate::recon::SPEC,
    &crate::htg::SPEC,
    &crate::truck::SPEC,
    &crate::evap::SPEC,
    &crate::orifice::SPEC,
    &crate::gas::SPEC,
    &crate::master::SPEC,
];

#[cfg(test)]
/// Enlaces con el ejemplo de cada norma y un valor que debe salir (para las pruebas y las
/// capturas del CI).
pub const EXAMPLES: &[(Screen, &str, Lang, &str)] = &[
    (Screen::Prover, crate::prover::EJ1, Lang::Es, "20869,8200"),
    (
        Screen::Prover,
        crate::prover::EJ2_BPV,
        Lang::En,
        "42389.1924",
    ),
    (Screen::Prover, crate::prover_gm::EX_C, Lang::Es, "39,9045"),
    (Screen::Prover, crate::prover_gm::EX_B, Lang::En, "0.151051"),
    (
        Screen::Prover,
        crate::prover_gm::EX_F,
        Lang::Pt,
        "151116,030",
    ),
    (Screen::Prover, crate::prover::EJ4, Lang::Es, "231127,1048"),
    (
        Screen::Prover,
        crate::prover::EJ4_BPV,
        Lang::En,
        "230931.6597",
    ),
    (Screen::Marine, crate::marine::ANEXO_A, Lang::Es, "0,9986"),
    (Screen::Marine, crate::marine::A31, Lang::Es, "132,12"),
    (Screen::Stats, crate::stats::B1, Lang::Es, "0,0339"),
    (Screen::Strapping, crate::strapping::A2, Lang::Es, "15 años"),
    (Screen::Strapping, crate::strapping::B, Lang::En, "210.2371"),
    (
        Screen::Strapping,
        crate::strapping::RINGS,
        Lang::Pt,
        "52,1801",
    ),
    (Screen::Recon, crate::recon::T12, Lang::Es, "0,444"),
    (Screen::Recon, crate::recon::A1, Lang::Pt, "0,023"),
    (Screen::Recon, crate::recon::A2, Lang::En, "0.99972"),
    (Screen::Recon, crate::recon::LINE_A2, Lang::Es, "-63,43"),
    (Screen::Htg, crate::htg::D2, Lang::Es, "1000000"),
    (Screen::Htg, crate::htg::D2_USC, Lang::En, "62.428"),
    (
        Screen::Truck,
        crate::truck::EX1,
        Lang::Es,
        "178,66 ±\u{a0}0,43",
    ),
    (
        Screen::Truck,
        crate::truck::EX2,
        Lang::En,
        "174.38 ±\u{a0}0.28",
    ),
    (Screen::Evap, crate::evap::EX5, Lang::Es, "1980"),
    (Screen::Evap, crate::evap::EX5, Lang::En, "21.04"),
    (Screen::Orifice, crate::orifice::ANEXO_C, Lang::Es, "608528"),
    (Screen::Orifice, crate::orifice::SI_EX1, Lang::En, "1899.78"),
    (Screen::Orifice, crate::orifice::LIQUID, Lang::Pt, "821,368"),
    (Screen::Orifice, crate::orifice::TABLE7, Lang::Es, "0,66"),
    (Screen::Gas, crate::gas::B3, Lang::Es, "1164,4"),
    (Screen::Gas, crate::gas::B6, Lang::En, "1162.2"),
    (Screen::Gas, crate::gas::B9, Lang::Pt, "43,498"),
    (Screen::Gas, crate::gas::B10, Lang::Es, "5129,2"),
    (Screen::Gas, crate::gas::C1, Lang::Es, "1033,0"),
    (Screen::Master, crate::master::EX1_MMF, Lang::Es, "1,00034"),
    (Screen::Master, crate::master::EX1_RUNS, Lang::En, "31.258"),
    (Screen::Master, crate::master::EX2_MMF, Lang::Pt, "1,00036"),
    (Screen::Master, crate::master::EX2_RUNS, Lang::Es, "125,09"),
    (Screen::Master, crate::master::EX3_MMF, Lang::Es, "0,999975"),
    (Screen::Master, crate::master::EX3_RUNS, Lang::Es, "31,2479"),
    (Screen::Master, crate::master::EX1_BPV, Lang::Es, "31,2583"),
];

/// Arma un formulario buscando cada campo por lo que dice su rótulo en español, no por su
/// clave: así una prueba con el ejemplo de la norma falla si un rótulo no corresponde a la
/// variable que el cálculo usa con esa clave.
#[cfg(test)]
pub fn by_labels(spec: &Spec, mode: &str, pairs: &[(&str, &str)]) -> ModForm {
    let mut f = spec.form();
    if !mode.is_empty() {
        f.set("modo", mode.to_string());
    }
    for (text, value) in pairs {
        let hits: Vec<&Field> = spec
            .visible(&f)
            .into_iter()
            .filter(|x| x.label[0].contains(text))
            .collect();
        assert_eq!(hits.len(), 1, "rótulo «{text}»: {} campos", hits.len());
        f.set(hits[0].key, value.to_string());
    }
    f
}

/// Un paso del cálculo de una pantalla por datos.
pub fn step(
    what: &str,
    section: &str,
    data: String,
    value: f64,
    digits: usize,
    unit: &str,
) -> crate::steps::Step {
    crate::steps::Step {
        what: what.to_string(),
        section: section.to_string(),
        data,
        value,
        digits,
        unit: unit.to_string(),
    }
}

/// Un número con `d` decimales y el separador del idioma, para los datos de un paso.
pub fn fx(lang: Lang, x: f64, d: usize) -> String {
    crate::i18n::n(lang, format!("{x:.d$}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_lines() {
        assert_eq!(numbers("1,5 2;3\n4").unwrap(), vec![1.5, 2.0, 3.0, 4.0]);
        assert_eq!(numbers("1 x"), Err(Problem::NotANumber("x".to_string())));
        assert_eq!(
            lines("1 2\n\n3 4").unwrap(),
            vec![vec![1.0, 2.0], vec![3.0, 4.0]]
        );
    }

    #[test]
    fn lines_with_a_name() {
        assert_eq!(
            named_lines("C1 83,02 1010\n\n iso butano; 0.83; 3251.9\n5 6").unwrap(),
            vec![
                ("C1".to_string(), vec![83.02, 1010.0]),
                ("iso butano".to_string(), vec![0.83, 3251.9]),
                (String::new(), vec![5.0, 6.0]),
            ]
        );
        assert!(named_lines("C1 83 x 1010").is_err());
        assert!(named_lines("metano").is_err());
    }

    /// Un caso por pantalla que el núcleo rechaza: el mensaje dice la sección en los tres idiomas,
    /// y en inglés y portugués no queda nada de la cita en español.
    #[test]
    fn core_errors_cite_their_section() {
        let cases = [
            (
                Screen::Prover,
                "?modo=bpv&volumenes=20869.82",
                "MPMS 12.2.4 §9.4",
            ),
            (
                Screen::Prover,
                "?modo=bpv&tipo=bi&volumenes=1%202%203",
                "MPMS 12.2.4 §9.2",
            ),
            (
                Screen::Marine,
                "?modo=alterno&relaciones=1%200",
                "MPMS 17.9 §F.3",
            ),
            (Screen::Marine, "?modo=primario&viajes=90%20100", "§3.18"),
            (
                Screen::Marine,
                "?modo=cuna&u=50&d=20&trim=5&lbp=200&s=0.2&l=30",
                "MPMS 17.4 §C.2.1",
            ),
            (
                Screen::Stats,
                "?modo=tipoa&valores=1",
                "MPMS 13.3 §5.5.5, Ec. 4",
            ),
            (Screen::Stats, "?modo=xmr&mf=1", "MPMS 13.2 §C.1.3"),
            (
                Screen::Strapping,
                "?modo=circunferencia&c=200&t=1000",
                "MPMS 2.2A §19.3 a §19.6",
            ),
            (
                Screen::Strapping,
                "?modo=intervalo&vl1=10&vh1=5&vl2=1&vh2=5",
                "MPMS 2.2A §A.2.5",
            ),
            (Screen::Recon, "?modo=limites&lg=0.1", "MPMS 23.1 §4.4.5"),
            (
                Screen::Recon,
                "?modo=tendencia&xy=1%202%0A1%203",
                "MPMS 23.1 §A.2",
            ),
            (
                Screen::Htg,
                "?dens=dato&d=850&techo=fijo&p1=80&p3=0.5&ht=5",
                "MPMS 16.2 §6.1.1 y §A.4",
            ),
            (
                Screen::Htg,
                "?dens=dato&d=0.85&techo=flotante&p1=80",
                "MPMS 16.2 §A.4",
            ),
            (
                Screen::Truck,
                "?modo=estatico&lo=10&lc=10&lt=20&api=40&t=60&sw=0",
                "MPMS 18.2 §13.2 y Anexo B",
            ),
            (
                Screen::Evap,
                "?techo=domo&dv=100&hs=40&hlx=41&hln=1&tmax=70&tmin=50&sol=1000&abs=0.2&pv=valor&pva=0.1&mv=130&q=1000",
                "MPMS 19.1 §4.2.2 y §4.2.3",
            ),
            (
                Screen::Orifice,
                "?modo=caudal&fluido=liq&d=9&dt=8&dp=50&p=370&t=65&rho=50&mu=1",
                "MPMS 14.3.4 §5.2.2.3",
            ),
            (
                Screen::Gas,
                "?modo=gas&u=usc&comp=C1%20100%201010%200.5539%200.0116&agua=mol&mol=100",
                "MPMS 14.5 §7.1",
            ),
            (
                Screen::Master,
                "?modo=corridas&liq=producto&api=57.2&nkf=2100&mi=1.000364&mf=1.000297&tipo=bi&gcp=18.6&wtp=0.375&ep=30000000&idp=29.25&rbi=131283%2052.4%20100%2052.2%2090%0A131365%2052.6%20100%2052.4%2090%0A131278%2052.6%20100%2052.4%2090%0A131367%2052.6%20100%2052.4%2090%0A131286%2052.5%20100%2052.2%2090",
                "MPMS 12.2.5 §12.1.4",
            ),
            (
                Screen::Prover,
                "?modo=gravimetrico&sis=usc&pg=externo&sent=bi&elev=1440&dpes=7.20&dref=7.84&gag=19.2&glg=6.2&idg=20.501&wtg=2.525&eg=28000000&gex=150698%2077%2077%2068%2034%2025%20345%0A150694%2077%2077%2068%2034%2026%20783%0A150690%2077%2077%2068%2034%2027%20302&bpvant=39.9029",
                "MPMS 4.9.4 §A.11.2",
            ),
        ];
        let screens: std::collections::BTreeSet<&str> = cases.iter().map(|c| c.0.key()).collect();
        assert_eq!(screens.len(), SPECS.len());
        for (screen, query, cite) in cases {
            let s = spec(screen).unwrap();
            let (f, bad) = s.parse_query(query);
            assert!(bad.is_empty(), "{query}: {bad:?}");
            for lang in [Lang::Es, Lang::En, Lang::Pt] {
                let m = match (s.compute)(&f, lang) {
                    Err(Problem::Bad(m)) => m,
                    x => panic!("{query}: {x:?}"),
                };
                let expected = localize_cite(lang, cite);
                assert!(m.contains(&expected), "{query}: {m}");
                assert_eq!(m.matches('§').count(), cite.matches('§').count(), "{m}");
                assert!(m.ends_with('.') && !m.contains(".."), "{m}");
                if lang != Lang::Es {
                    assert!(!m.contains("Ec.") && !m.contains(" y "), "{m}");
                    assert!(!m.contains("Tabla") && !m.contains("Apéndice"), "{m}");
                }
                if lang == Lang::En {
                    assert!(!m.contains("Anexo") && !m.contains(" a §"), "{m}");
                }
            }
        }
    }

    #[test]
    fn a_text_with_its_section_is_not_cited_twice() {
        let e = api_core::norm::Norm::Mpms16_2
            .at("§5.3 y §6.1.1")
            .error(api_core::norm::Reason::P2Uncovered);
        assert_eq!(
            norm_problem(Lang::En, &e, "Type the last one (§5.3)."),
            Problem::Bad("Type the last one (§5.3).".to_string())
        );
        assert_eq!(
            norm_problem(Lang::En, &e, "Type the last one."),
            Problem::Bad("Type the last one (MPMS 16.2 §5.3 and §6.1.1).".to_string())
        );
    }
}
