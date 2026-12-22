//! Pantalla 4, Conversiones: unidades de API MPMS 11.1-2004 §11.1.5.1 y paso de ITS-90 a
//! IPTS-68 (§11.1.5.3). Se escribe un valor y salen los demás, redondeados como pide
//! §11.1.5.4 y sin redondear. Cambia la unidad, no la temperatura: las densidades son en vacío
//! y a 60 °F. Fuera de los límites de §11.1.2.3 avisa sin bloquear.
//!
//! Queda lista para sumar más adelante las conversiones de API MPMS 11.5 (masa y volumen):
//! cada bloque es una tarjeta con su propio cálculo y sus textos.

use crate::form::{parse_num, url_decode};
use crate::i18n::{Lang, n};
use api_core::calculator::TempUnit;
use api_core::conversions::{self as cv, Alpha60, Density60, Pressure, Temperature};
use api_core::d1298::ReadingUnit;
use api_core::mpms11_1::{PressureUnit, round_increment};

/// Lo escrito en la pantalla. Cada bloque es independiente: uno vacío no muestra nada.
#[derive(Debug, Clone, PartialEq)]
pub struct ConvForm {
    pub t: String,
    /// `C` o `F`.
    pub t_unit: String,
    pub p: String,
    /// `psig`, `kpa` o `bar`.
    pub p_unit: String,
    pub d: String,
    /// `api`, `dr` o `kgm3`.
    pub d_unit: String,
    pub a: String,
    /// `F` (1/°F) o `C` (1/°C).
    pub a_unit: String,
}

impl Default for ConvForm {
    fn default() -> Self {
        Self {
            t: "60".into(),
            t_unit: "F".into(),
            p: String::new(),
            p_unit: "psig".into(),
            d: String::new(),
            d_unit: "api".into(),
            a: String::new(),
            a_unit: "F".into(),
        }
    }
}

/// Resultado de un bloque: vacío, el texto no es un número o la norma no lo define, o el valor.
#[derive(Debug, Clone, PartialEq)]
pub enum Out<T> {
    Empty,
    NotANumber(String),
    Invalid,
    Ok(T),
}

fn parse<T>(s: &str, f: impl FnOnce(f64) -> api_core::mpms11_1::Result<T>) -> Out<T> {
    if s.trim().is_empty() {
        return Out::Empty;
    }
    match parse_num(s) {
        None => Out::NotANumber(s.trim().to_string()),
        Some(x) => match f(x) {
            Ok(v) => Out::Ok(v),
            Err(_) => Out::Invalid,
        },
    }
}

impl ConvForm {
    pub fn temperature(&self) -> Out<Temperature> {
        let u = if self.t_unit == "C" {
            TempUnit::C
        } else {
            TempUnit::F
        };
        parse(&self.t, |x| cv::temperature(x, u))
    }

    pub fn pressure(&self) -> Out<Pressure> {
        let u = match self.p_unit.as_str() {
            "kpa" => PressureUnit::Kpa,
            "bar" => PressureUnit::Bar,
            _ => PressureUnit::Psig,
        };
        parse(&self.p, |x| cv::pressure(x, u))
    }

    pub fn density(&self) -> Out<Density60> {
        let u = match self.d_unit.as_str() {
            "dr" => ReadingUnit::RelativeDensity,
            "kgm3" => ReadingUnit::KgM3,
            _ => ReadingUnit::Api,
        };
        parse(&self.d, |x| cv::density60(x, u))
    }

    /// α60 escrito en unidades de 10⁻⁶ (como lo dan las tablas y la norma).
    pub fn alpha(&self) -> Out<Alpha60> {
        let per_c = self.a_unit == "C";
        parse(&self.a, |x| cv::alpha60(x * 1e-6, per_c))
    }
}

/// Un renglón de resultado: unidad, valor redondeado (§11.1.5.4) y sin redondear.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub unit: &'static str,
    pub rounded: String,
    pub raw: String,
}

fn row(lang: Lang, unit: &'static str, x: f64, inc: f64, dec: usize, raw_dec: usize) -> Row {
    Row {
        unit,
        rounded: n(lang, format!("{:.dec$}", round_increment(x, inc))),
        raw: n(lang, format!("{x:.raw_dec$}")),
    }
}

/// Temperatura en °C y °F, redondeada a 0,05 °C y 0,1 °F (§11.1.5.4).
pub fn temperature_rows(lang: Lang, t: &Temperature) -> Vec<Row> {
    vec![
        row(lang, "°C", t.c, 0.05, 2, 6),
        row(lang, "°F", t.f, 0.1, 1, 6),
    ]
}

/// Presión manométrica en psig, kPa y bar, redondeada a 1 psig, 5 kPa y 0,05 bar (§11.1.5.4).
pub fn pressure_rows(lang: Lang, p: &Pressure) -> Vec<Row> {
    vec![
        row(lang, "psig", p.psig, 1.0, 0, 6),
        row(lang, "kPa", p.kpa, 5.0, 0, 6),
        row(lang, "bar", p.bar, 0.05, 2, 6),
    ]
}

/// Densidad a 60 °F en °API, DR y kg/m³, redondeada a 0,1 °API, 0,0001 y 0,1 kg/m³.
pub fn density_rows(lang: Lang, d: &Density60, rd: &'static str) -> Vec<Row> {
    vec![
        row(lang, "°API", d.api, 0.1, 1, 6),
        row(lang, rd, d.dr, 0.0001, 4, 8),
        row(lang, "kg/m³", d.kgm3, 0.1, 1, 6),
    ]
}

/// α60 en 10⁻⁶/°F y 10⁻⁶/°C, redondeado a 0,1 y 0,2 (§11.1.5.4).
pub fn alpha_rows(lang: Lang, a: &Alpha60) -> Vec<Row> {
    vec![
        row(lang, "×10⁻⁶ 1/°F", a.per_f * 1e6, 0.1, 1, 6),
        row(lang, "×10⁻⁶ 1/°C", a.per_c * 1e6, 0.2, 1, 6),
    ]
}

/// IPTS-68 con 4 decimales, como §11.1.5.2.
pub fn ipts68_rows(lang: Lang, t: &Temperature) -> Vec<Row> {
    let f4 = |x: f64| n(lang, format!("{x:.4}"));
    vec![
        Row {
            unit: "°F",
            rounded: f4(t.ipts68_f),
            raw: n(lang, format!("{:.9}", t.ipts68_f)),
        },
        Row {
            unit: "°C",
            rounded: f4(t.ipts68_c),
            raw: n(lang, format!("{:.9}", t.ipts68_c)),
        },
        Row {
            unit: "Δ °F",
            rounded: f4(t.shift_f),
            raw: n(lang, format!("{:.9}", t.shift_f)),
        },
    ]
}

/// Textos de la pantalla.
pub struct ConvTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub temperature: &'static str,
    pub pressure: &'static str,
    pub pressure_hint: &'static str,
    pub density: &'static str,
    pub density_hint: &'static str,
    pub alpha: &'static str,
    pub alpha_hint: &'static str,
    pub value: &'static str,
    pub rounded: &'static str,
    pub raw: &'static str,
    pub ipts68: &'static str,
    pub ipts68_hint: &'static str,
    pub out_t: &'static str,
    pub out_p: &'static str,
    pub out_d: &'static str,
    pub out_a: &'static str,
    pub invalid: &'static str,
    pub cite: &'static str,
}

pub fn texts(lang: Lang) -> &'static ConvTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

static ES: ConvTexts = ConvTexts {
    title: "Conversiones",
    hint: "Escribe un valor y salen las demás unidades. Cambia la unidad, no la temperatura.",
    temperature: "Temperatura",
    pressure: "Presión manométrica",
    pressure_hint: "Presión manométrica: 0 es la presión atmosférica.",
    density: "Densidad a 60 °F",
    density_hint: "En vacío y a 60 °F (agua a 60 °F: 999,016 kg/m³). Para llevar una densidad a otra temperatura, usa Densidad en línea.",
    alpha: "Coeficiente de expansión térmica a 60 °F (α60)",
    alpha_hint: "En unidades de 10⁻⁶ por grado.",
    value: "Valor",
    rounded: "Redondeado (§11.1.5.4)",
    raw: "Sin redondear",
    ipts68: "En la escala IPTS-68",
    ipts68_hint: "Los cálculos de MPMS 11.1 hacen este paso por dentro (§11.1.5.3); aquí se muestra para comprobarlo. Δ es IPTS-68 menos ITS-90.",
    out_t: "Fuera de −50 a 150 °C (−58 a 302 °F), los límites de MPMS 11.1 (§11.1.2.3).",
    out_p: "Fuera de 0 a 1500 psig (0 a 103,4 bar), los límites de MPMS 11.1 (§11.1.2.3).",
    out_d: "Fuera de 610,6 a 1163,5 kg/m³ a 60 °F, los límites de MPMS 11.1 (§11.1.2.3; lubricantes desde 800,9).",
    out_a: "Fuera de 230 a 930 ×10⁻⁶ 1/°F (414 a 1674 ×10⁻⁶ 1/°C), los límites de MPMS 11.1 (§11.1.2.3).",
    invalid: "La norma no define esa densidad.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (unidades), §11.1.5.3 (IPTS-68) y §11.1.5.4 (redondeo).",
};

static EN: ConvTexts = ConvTexts {
    title: "Conversions",
    hint: "Type a value and get the other units. This changes the unit, not the temperature.",
    temperature: "Temperature",
    pressure: "Gauge pressure",
    pressure_hint: "Gauge pressure: 0 is atmospheric pressure.",
    density: "Density at 60 °F",
    density_hint: "In vacuo and at 60 °F (water at 60 °F: 999.016 kg/m³). To take a density to another temperature, use Line density.",
    alpha: "Thermal expansion coefficient at 60 °F (α60)",
    alpha_hint: "In units of 10⁻⁶ per degree.",
    value: "Value",
    rounded: "Rounded (§11.1.5.4)",
    raw: "Unrounded",
    ipts68: "On the IPTS-68 scale",
    ipts68_hint: "MPMS 11.1 calculations do this step internally (§11.1.5.3); it is shown here so you can check it. Δ is IPTS-68 minus ITS-90.",
    out_t: "Outside −50 to 150 °C (−58 to 302 °F), the MPMS 11.1 limits (§11.1.2.3).",
    out_p: "Outside 0 to 1500 psig (0 to 103.4 bar), the MPMS 11.1 limits (§11.1.2.3).",
    out_d: "Outside 610.6 to 1163.5 kg/m³ at 60 °F, the MPMS 11.1 limits (§11.1.2.3; lube oils from 800.9).",
    out_a: "Outside 230 to 930 ×10⁻⁶ 1/°F (414 to 1674 ×10⁻⁶ 1/°C), the MPMS 11.1 limits (§11.1.2.3).",
    invalid: "The standard does not define that density.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (units), §11.1.5.3 (IPTS-68) and §11.1.5.4 (rounding).",
};

static PT: ConvTexts = ConvTexts {
    title: "Conversões",
    hint: "Digite um valor e saem as outras unidades. Muda a unidade, não a temperatura.",
    temperature: "Temperatura",
    pressure: "Pressão manométrica",
    pressure_hint: "Pressão manométrica: 0 é a pressão atmosférica.",
    density: "Densidade a 60 °F",
    density_hint: "No vácuo e a 60 °F (água a 60 °F: 999,016 kg/m³). Para levar uma densidade a outra temperatura, use Densidade em linha.",
    alpha: "Coeficiente de expansão térmica a 60 °F (α60)",
    alpha_hint: "Em unidades de 10⁻⁶ por grau.",
    value: "Valor",
    rounded: "Arredondado (§11.1.5.4)",
    raw: "Sem arredondar",
    ipts68: "Na escala IPTS-68",
    ipts68_hint: "Os cálculos da MPMS 11.1 fazem este passo internamente (§11.1.5.3); aqui ele é mostrado para conferência. Δ é IPTS-68 menos ITS-90.",
    out_t: "Fora de −50 a 150 °C (−58 a 302 °F), os limites da MPMS 11.1 (§11.1.2.3).",
    out_p: "Fora de 0 a 1500 psig (0 a 103,4 bar), os limites da MPMS 11.1 (§11.1.2.3).",
    out_d: "Fora de 610,6 a 1163,5 kg/m³ a 60 °F, os limites da MPMS 11.1 (§11.1.2.3; lubrificantes desde 800,9).",
    out_a: "Fora de 230 a 930 ×10⁻⁶ 1/°F (414 a 1674 ×10⁻⁶ 1/°C), os limites da MPMS 11.1 (§11.1.2.3).",
    invalid: "A norma não define essa densidade.",
    cite: "API MPMS 11.1-2004 §11.1.5.1 (unidades), §11.1.5.3 (IPTS-68) e §11.1.5.4 (arredondamento).",
};

/// Parámetros del enlace: `t`, `ut`, `p`, `up`, `d`, `ud`, `a` y `ua`. Ejemplo:
/// `?pantalla=conversiones&t=14.9&ut=C&d=32&ud=api`. Un valor que no sirve se ignora y se
/// reporta por su nombre.
pub const CONV_LINK_PARAMS: [&str; 8] = ["t", "ut", "p", "up", "d", "ud", "a", "ua"];

pub fn conv_from_query(query: &str) -> (ConvForm, Vec<&'static str>) {
    let mut f = ConvForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = CONV_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let ok = match name {
            "ut" | "ua" => {
                let u = v.to_uppercase();
                let ok = u == "C" || u == "F";
                if ok {
                    if name == "ut" {
                        f.t_unit = u
                    } else {
                        f.a_unit = u
                    }
                }
                ok
            }
            "up" => {
                let u = v.to_lowercase();
                let ok = matches!(u.as_str(), "psig" | "kpa" | "bar");
                if ok {
                    f.p_unit = u;
                }
                ok
            }
            "ud" => {
                let u = v.to_lowercase();
                let ok = matches!(u.as_str(), "api" | "dr" | "kgm3");
                if ok {
                    f.d_unit = u;
                }
                ok
            }
            field => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "t" => f.t = v,
                        "p" => f.p = v,
                        "d" => f.d = v,
                        _ => f.a = v,
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    (f, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(f: impl FnOnce(&mut ConvForm)) -> ConvForm {
        let mut c = ConvForm::default();
        f(&mut c);
        c
    }

    #[test]
    fn temperature_block_with_ipts68() {
        // §11.1.5.2: 14,9 °C = 58,82 °F → 58,8266 °F en IPTS-68.
        let f = form(|c| {
            c.t = "14,9".into();
            c.t_unit = "C".into();
        });
        let Out::Ok(t) = f.temperature() else {
            panic!()
        };
        let rows = temperature_rows(Lang::Es, &t);
        assert_eq!(
            (rows[0].rounded.as_str(), rows[1].rounded.as_str()),
            ("14,90", "58,8")
        );
        assert_eq!(ipts68_rows(Lang::Es, &t)[0].rounded, "58,8266");
        // 60 °F → 60,0069 °F con 4 decimales.
        let Out::Ok(t) = ConvForm::default().temperature() else {
            panic!()
        };
        assert_eq!(ipts68_rows(Lang::En, &t)[0].rounded, "60.0069");
        assert_eq!(ipts68_rows(Lang::En, &t)[2].rounded, "0.0069");
    }

    #[test]
    fn rounding_of_11_1_5_4() {
        let f = form(|c| {
            c.p = "356.792849987316".into();
            c.d = "17.785".into();
            c.a = "500".into();
        });
        let Out::Ok(p) = f.pressure() else { panic!() };
        let r = pressure_rows(Lang::En, &p);
        assert_eq!(r[0].rounded, "357");
        assert_eq!(r[1].rounded, "2460"); // 2459,99 kPa → a 5 kPa
        assert_eq!(r[2].rounded, "24.60"); // 24,6 bar (§11.1.7.1 ej. 1)
        let Out::Ok(d) = f.density() else { panic!() };
        let r = density_rows(Lang::En, &d, "RD");
        assert_eq!(r[0].rounded, "17.8");
        assert_eq!(r[2].rounded, "946.9"); // 946,918739 kg/m³ (§11.1.6.1 ej. 1)
        let Out::Ok(a) = f.alpha() else { panic!() };
        let r = alpha_rows(Lang::En, &a);
        assert_eq!(r[0].rounded, "500.0");
        assert_eq!(r[1].rounded, "900.0");
    }

    #[test]
    fn empty_bad_and_limits() {
        let f = form(|c| {
            c.p = "abc".into();
            c.d = "-200".into();
            c.t = "200".into();
            c.t_unit = "C".into();
        });
        assert_eq!(f.pressure(), Out::NotANumber("abc".into()));
        assert_eq!(f.density(), Out::Invalid);
        assert!(matches!(f.temperature(), Out::Ok(t) if !t.in_limits));
        assert_eq!(f.alpha(), Out::Empty);
    }

    #[test]
    fn link_params() {
        let (f, p) = conv_from_query(
            "?pantalla=conversiones&t=14.9&ut=C&p=24.6&up=bar&d=32&ud=api&a=500&ua=F",
        );
        assert!(p.is_empty());
        assert_eq!(
            (
                f.t.as_str(),
                f.t_unit.as_str(),
                f.p_unit.as_str(),
                f.d.as_str()
            ),
            ("14.9", "C", "bar", "32")
        );
        let (_, p) = conv_from_query("?ud=litros&t=x");
        assert_eq!(p, vec!["ud", "t"]);
    }
}
