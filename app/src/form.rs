//! Lógica del formulario, sin Dioxus: convierte los textos de los campos en entradas del
//! núcleo y los resultados en textos listos para mostrar. Así se prueba sin navegador.

use api_core::calculator::{
    self, BaseDensities, ObservedInput, ReadingKind, TempUnit, Vcf, VcfInput, report,
};
use api_core::d1298::Base;
use api_core::{Group, OutOfRange, PressureUnit};

/// Error del formulario. El texto lo arma `i18n` en el idioma elegido.
#[derive(Debug, Clone, PartialEq)]
pub enum FormError {
    /// Falta la lectura observada.
    MissingReading,
    /// Falta la temperatura inicial.
    MissingInitialTemp,
    /// Falta la temperatura del líquido (sección VCF).
    MissingLiquidTemp,
    /// El texto escrito no es un número.
    NotANumber(String),
    /// La norma no define el cálculo con esos datos.
    Range(OutOfRange),
}

impl From<OutOfRange> for FormError {
    fn from(e: OutOfRange) -> Self {
        FormError::Range(e)
    }
}

/// Lee un número escrito por el usuario. Acepta coma o punto decimal ("33,2" o "33.2").
pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Lee un campo opcional: vacío cuenta como 0.
fn parse_opt(s: &str) -> Result<f64, FormError> {
    if s.trim().is_empty() {
        Ok(0.0)
    } else {
        parse_num(s).ok_or_else(|| FormError::NotANumber(s.trim().to_string()))
    }
}

pub fn kind_from_key(k: &str) -> ReadingKind {
    match k {
        "dr" => ReadingKind::RelativeDensity,
        "d15" => ReadingKind::Density15,
        "d20" => ReadingKind::Density20,
        _ => ReadingKind::Api,
    }
}

pub fn kind_key(k: ReadingKind) -> &'static str {
    match k {
        ReadingKind::Api => "api",
        ReadingKind::RelativeDensity => "dr",
        ReadingKind::Density15 => "d15",
        ReadingKind::Density20 => "d20",
    }
}

pub fn group_from_key(k: &str) -> Group {
    match k {
        "producto" => Group::Product,
        "lubricante" => Group::Lubricant,
        _ => Group::Crude,
    }
}

pub fn group_key(g: Group) -> &'static str {
    match g {
        Group::Crude => "crudo",
        Group::Product => "producto",
        Group::Lubricant => "lubricante",
    }
}

pub fn temp_unit_from_key(k: &str) -> TempUnit {
    if k == "C" { TempUnit::C } else { TempUnit::F }
}

pub fn pressure_unit_from_key(k: &str) -> PressureUnit {
    match k {
        "psig" => PressureUnit::Psig,
        "bar" => PressureUnit::Bar,
        _ => PressureUnit::Kpa,
    }
}

pub fn base_from_key(k: &str) -> Base {
    match k {
        "60F" => Base::F60,
        "20C" => Base::C20,
        _ => Base::C15,
    }
}

/// Textos de los campos de la sección "Lectura observada".
#[derive(Debug, Clone, PartialEq)]
pub struct ObservedForm {
    pub kind: String,
    pub value: String,
    /// Temperatura inicial (antes de leer el hidrómetro).
    pub t: String,
    /// Temperatura final (después de leer). Opcional: vacía usa solo la inicial.
    pub t2: String,
    pub t_unit: String,
    pub group: String,
    pub meniscus: String,
    /// Corrección del certificado del hidrómetro (unidad de la lectura).
    pub cert: String,
    /// Corrección del certificado del termómetro (unidad de la temperatura).
    pub therm: String,
    pub glass: bool,
}

impl Default for ObservedForm {
    /// Valores del ejemplo 1 de ASTM D1298-24 §10.4 (33.2 °API a 77 °F).
    fn default() -> Self {
        Self {
            kind: "api".into(),
            value: "33.2".into(),
            t: "77".into(),
            t2: String::new(),
            t_unit: "F".into(),
            group: "crudo".into(),
            meniscus: String::new(),
            cert: String::new(),
            therm: String::new(),
            glass: true,
        }
    }
}

impl ObservedForm {
    /// Cambia el tipo de lectura. Si cambia de verdad, borra la lectura, la temperatura y
    /// las correcciones que van en la unidad de la lectura (menisco y certificado del
    /// hidrómetro), porque dejarían de tener sentido en la nueva escala.
    pub fn set_kind(&mut self, key: &str) {
        if self.kind != key {
            self.kind = key.to_string();
            self.value.clear();
            self.t.clear();
            self.t2.clear();
            self.meniscus.clear();
            self.cert.clear();
        }
    }

    /// `true` mientras falte la lectura o la temperatura: no es un error, solo faltan datos.
    pub fn is_incomplete(&self) -> bool {
        self.value.trim().is_empty() || self.t.trim().is_empty()
    }

    pub fn compute(&self) -> Result<BaseDensities, FormError> {
        let value = parse_num(&self.value).ok_or(FormError::MissingReading)?;
        let t = parse_num(&self.t).ok_or(FormError::MissingInitialTemp)?;
        let t_final = if self.t2.trim().is_empty() {
            None
        } else {
            Some(
                parse_num(&self.t2)
                    .ok_or_else(|| FormError::NotANumber(self.t2.trim().to_string()))?,
            )
        };
        let input = ObservedInput {
            kind: kind_from_key(&self.kind),
            value,
            t,
            t_final,
            t_unit: temp_unit_from_key(&self.t_unit),
            group: group_from_key(&self.group),
            meniscus: parse_opt(&self.meniscus)?,
            cert_correction: parse_opt(&self.cert)?,
            thermometer_correction: parse_opt(&self.therm)?,
            glass_hydrometer: self.glass,
        };
        Ok(calculator::observed_to_base(&input)?)
    }
}

/// Textos de los campos de la sección "Corrección de volumen".
#[derive(Debug, Clone, PartialEq)]
pub struct VcfForm {
    pub t: String,
    pub t_unit: String,
    pub p: String,
    pub p_unit: String,
    pub base: String,
}

impl Default for VcfForm {
    fn default() -> Self {
        Self {
            t: "30".into(),
            t_unit: "C".into(),
            p: "0".into(),
            p_unit: "kpa".into(),
            base: "15C".into(),
        }
    }
}

impl VcfForm {
    pub fn compute(&self, rho60: f64, group: Group) -> Result<Vcf, FormError> {
        let t = parse_num(&self.t).ok_or(FormError::MissingLiquidTemp)?;
        let input = VcfInput {
            rho60,
            group,
            t,
            t_unit: temp_unit_from_key(&self.t_unit),
            p: parse_opt(&self.p)?,
            p_unit: pressure_unit_from_key(&self.p_unit),
            base: base_from_key(&self.base),
        };
        Ok(calculator::volume_correction(&input)?)
    }
}

/// Formatos de reporte (redondeo mitad al par, ver `api_core::calculator::report`).
pub fn fmt_api(x: f64) -> String {
    format!("{:.1}", report::api(x))
}

pub fn fmt_dr(x: f64) -> String {
    format!("{:.4}", report::dr(x))
}

pub fn fmt_kgm3(x: f64) -> String {
    format!("{:.1}", report::kgm3(x))
}

pub fn fmt_factor(x: f64) -> String {
    format!("{:.5}", report::factor(x))
}

/// Unidad de la temperatura usada en el cálculo según la base de la escala.
pub fn base_temp_unit(base: Base) -> &'static str {
    match base {
        Base::F60 => "°F",
        Base::C15 | Base::C20 => "°C",
    }
}

/// Intermedios sin redondear (para la vista de pasos).
pub fn fmt_raw(x: f64) -> String {
    format!("{x:.9}")
}

/// Datos de un enlace con parámetros (`?tipo=api&valor=40&t=100&ut=F&grupo=crudo`).
///
/// Los nombres son los mismos que usa el programa de la skill. Cada valor se valida como si lo
/// escribiera una persona; los parámetros desconocidos se ignoran. Si alguno no sirve, su
/// nombre va en `problems` y la lectura queda vacía, para no calcular algo distinto de lo
/// que pide el enlace.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkData {
    pub form: ObservedForm,
    /// Nombres de los parámetros que no se pudieron usar.
    pub problems: Vec<&'static str>,
}

/// Nombres de parámetro que se aceptan, en el orden en que se reportan.
pub const LINK_PARAMS: [&str; 10] = [
    "tipo",
    "valor",
    "t",
    "t2",
    "ut",
    "grupo",
    "menisco",
    "cert-hidrometro",
    "cert-termometro",
    "sin-vidrio",
];

/// Decodifica `%XX` y `+` de un componente de la dirección. Devuelve `None` si queda texto
/// que no es UTF-8 válido.
fn url_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 2;
            }
            b'%' => return None,
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8(out).ok()
}

/// Lee la parte `?…` de la dirección. `None` si no trae ningún parámetro conocido.
pub fn from_query(query: &str) -> Option<LinkData> {
    let q = query.trim_start_matches('?');
    let mut form = ObservedForm {
        kind: "api".into(),
        value: String::new(),
        t: String::new(),
        t2: String::new(),
        t_unit: "F".into(),
        group: "crudo".into(),
        meniscus: String::new(),
        cert: String::new(),
        therm: String::new(),
        glass: true,
    };
    let mut problems: Vec<&'static str> = Vec::new();
    let mut seen = false;
    for pair in q.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = LINK_PARAMS.iter().copied().find(|n| *n == key) else {
            continue; // desconocido: se ignora
        };
        seen = true;
        let val = url_decode(v).map(|v| v.trim().to_string());
        let ok = match (name, val) {
            (_, None) => false,
            ("tipo", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "api" | "dr" | "d15" | "d20");
                if ok {
                    form.kind = v;
                }
                ok
            }
            ("grupo", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "crudo" | "producto" | "lubricante");
                if ok {
                    form.group = v;
                }
                ok
            }
            ("ut", Some(v)) => {
                let v = v.to_uppercase();
                let ok = v == "F" || v == "C";
                if ok {
                    form.t_unit = v;
                }
                ok
            }
            ("sin-vidrio", Some(v)) => match v.as_str() {
                "1" => {
                    form.glass = false;
                    true
                }
                "0" => true,
                _ => false,
            },
            (field, Some(v)) => {
                // Números: se aceptan como los escribiría una persona (coma o punto).
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    let slot = match field {
                        "valor" => &mut form.value,
                        "t" => &mut form.t,
                        "t2" => &mut form.t2,
                        "menisco" => &mut form.meniscus,
                        "cert-hidrometro" => &mut form.cert,
                        _ => &mut form.therm,
                    };
                    *slot = v;
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    if !seen {
        return None;
    }
    if !problems.is_empty() {
        // No se calcula con datos a medias: la lectura queda vacía y se avisa.
        form.value.clear();
    }
    problems.sort_by_key(|p| LINK_PARAMS.iter().position(|n| n == p));
    Some(LinkData { form, problems })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comma_and_dot() {
        assert_eq!(parse_num("33,2"), Some(33.2));
        assert_eq!(parse_num(" 33.2 "), Some(33.2));
        assert_eq!(parse_num(""), None);
        assert_eq!(parse_num("abc"), None);
    }

    #[test]
    fn default_form_reproduces_d1298_example_1() {
        let r = ObservedForm::default().compute().unwrap();
        assert_eq!(fmt_api(r.api60), "32.0");
        assert_eq!(fmt_dr(r.dr60), "0.8657");
    }

    #[test]
    fn d1298_example_2_from_form() {
        let f = ObservedForm {
            kind: "d15".into(),
            value: "858,29".into(),
            t: "25".into(),
            t_unit: "C".into(),
            ..ObservedForm::default()
        };
        let r = f.compute().unwrap();
        assert_eq!(fmt_kgm3(r.rho15), "865.2");
    }

    #[test]
    fn errors_are_spanish_messages() {
        let f = ObservedForm {
            value: String::new(),
            ..ObservedForm::default()
        };
        assert_eq!(f.compute().unwrap_err(), FormError::MissingReading);
        let f = ObservedForm {
            t: "400".into(),
            ..ObservedForm::default()
        };
        assert!(matches!(f.compute().unwrap_err(), FormError::Range(_)));
    }

    #[test]
    fn changing_kind_clears_reading_and_temperature() {
        let mut f = ObservedForm {
            meniscus: "0.1".into(),
            cert: "-0.1".into(),
            therm: "0.2".into(),
            ..ObservedForm::default()
        };
        f.set_kind("api");
        assert_eq!(f.value, "33.2", "mismo tipo: no borra");
        f.set_kind("d15");
        assert_eq!(f.kind, "d15");
        assert!(f.value.is_empty() && f.t.is_empty());
        assert!(f.meniscus.is_empty() && f.cert.is_empty());
        assert_eq!(
            f.therm, "0.2",
            "la del termómetro no depende del tipo de lectura"
        );
        assert!(f.is_incomplete());
    }

    #[test]
    fn thermometer_and_hydrometer_certificates() {
        // 33.1 °API (+0.1 del hidrómetro) a 77.4 °F (−0.4 del termómetro) = ejemplo 1.
        let f = ObservedForm {
            value: "33.1".into(),
            t: "77.4".into(),
            cert: "0.1".into(),
            therm: "-0,4".into(),
            ..ObservedForm::default()
        };
        let r = f.compute().unwrap();
        assert_eq!(fmt_api(r.api60), "32.0");
        assert_eq!(format!("{:.1}", r.t_used), "77.0");
    }

    #[test]
    fn final_temperature_is_optional_and_averaged() {
        let f = ObservedForm {
            t: "76,8".into(),
            t2: "77.2".into(),
            ..ObservedForm::default()
        };
        let r = f.compute().unwrap();
        assert_eq!(format!("{:.2}", r.t_used), "77.00");
        assert_eq!(fmt_api(r.api60), "32.0");
        let bad = ObservedForm {
            t2: "x".into(),
            ..ObservedForm::default()
        };
        assert!(bad.compute().is_err());
    }

    #[test]
    fn vcf_form_default() {
        let r = ObservedForm::default().compute().unwrap();
        let v = VcfForm::default().compute(r.rho60, Group::Crude).unwrap();
        assert!(v.ctpl < 1.0 && v.cpl == 1.0);
    }

    #[test]
    fn link_loads_reading_and_computes() {
        let d = from_query("?tipo=api&valor=40&t=100&ut=F&grupo=crudo").unwrap();
        assert!(d.problems.is_empty());
        let r = d.form.compute().unwrap();
        assert_eq!(fmt_api(r.api60), "36.8");
    }

    #[test]
    fn link_accepts_all_names_and_ignores_unknown() {
        let d = from_query(
            "tipo=d15&valor=858%2C29&t=25&t2=25.2&ut=c&grupo=producto&menisco=0&cert-hidrometro=0.1\
             &cert-termometro=-0.05&sin-vidrio=1&otro=<b>x</b>",
        )
        .unwrap();
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        let f = &d.form;
        assert_eq!(
            (f.kind.as_str(), f.value.as_str(), f.t_unit.as_str()),
            ("d15", "858,29", "C")
        );
        assert_eq!(
            (f.t2.as_str(), f.group.as_str(), f.glass),
            ("25.2", "producto", false)
        );
        assert_eq!((f.cert.as_str(), f.therm.as_str()), ("0.1", "-0.05"));
    }

    #[test]
    fn link_with_bad_values_reports_them_and_does_not_compute() {
        let d = from_query("?tipo=xyz&valor=40&t=abc&grupo=crudo&sin-vidrio=si").unwrap();
        assert_eq!(d.problems, vec!["tipo", "t", "sin-vidrio"]);
        assert!(d.form.value.is_empty());
        assert!(d.form.is_incomplete());
        assert!(from_query("?utm_source=x").is_none());
        assert!(from_query("").is_none());
        // Un % mal formado cuenta como valor inválido, no rompe la lectura.
        assert_eq!(from_query("?valor=4%G0").unwrap().problems, vec!["valor"]);
    }
}
