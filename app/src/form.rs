//! Lógica del formulario, sin Dioxus: convierte los textos de los campos en entradas del
//! núcleo y los resultados en textos listos para mostrar. Así se prueba sin navegador.

use api_core::calculator::{
    self, BaseDensities, BaseKind, LineInput, LineResult, MeterCondition, ObservedInput,
    ReadingKind, TempUnit, Vcf, VcfInput, report,
};
use api_core::d1298::{Base, ReadingUnit};
use api_core::{Group, OutOfRange, PressureUnit};

/// Error del formulario. El texto lo arma `i18n` en el idioma elegido.
#[derive(Debug, Clone, PartialEq)]
pub enum FormError {
    /// Falta la lectura observada.
    MissingReading,
    /// Falta la temperatura inicial.
    MissingInitialTemp,
    /// Falta la temperatura del líquido (pantalla VCF).
    MissingLiquidTemp,
    /// Falta la densidad base (pantalla VCF, sin resultado de Gravedad API que usar).
    MissingBaseDensity,
    /// Falta la densidad medida (pantalla de densidad en línea).
    MissingMeasuredDensity,
    /// Falta la temperatura de la medición (pantalla de densidad en línea).
    MissingMeasuredTemp,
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

/// Pantallas de la app, en el orden de la barra de navegación. Para sumar una calculadora
/// del capítulo 11: una variante aquí, en `ALL`, `key` y `from_key`, y su texto e ícono en
/// la interfaz. La clave es la que va en el enlace (`?pantalla=vcf`) y en el historial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Gravedad API: lectura observada (D1298 §10) y resultado a condiciones base.
    Api,
    /// Corrección de volumen (MPMS 11.1 Tipos 1 y 1M) a partir de una densidad base.
    Vcf,
    /// Densidad en línea o de densímetro digital (MPMS 11.1 Tipos 2 y 2M, con presión).
    Line,
}

impl Screen {
    pub const ALL: [Screen; 3] = [Screen::Api, Screen::Vcf, Screen::Line];

    pub fn key(self) -> &'static str {
        match self {
            Screen::Api => "api",
            Screen::Vcf => "vcf",
            Screen::Line => "linea",
        }
    }

    pub fn from_key(k: &str) -> Option<Screen> {
        Screen::ALL.into_iter().find(|s| s.key() == k)
    }
}

/// Letra de las tablas de MPMS 11.1 por grupo: A crudo, B productos, D lubricantes.
fn table_letter(g: Group) -> char {
    match g {
        Group::Crude => 'A',
        Group::Product => 'B',
        Group::Lubricant => 'D',
    }
}

/// Tabla histórica de MPMS 11.1-2004 (§11.1.3.7) para una lectura llevada a la base:
/// 5 (°API), 23 (DR), 53 (kg/m³ a 15 °C) o 59 (kg/m³ a 20 °C) (Tipos 2 y 2M).
pub fn table_api(kind: ReadingKind, g: Group) -> String {
    let n = match kind {
        ReadingKind::Api => 5,
        ReadingKind::RelativeDensity => 23,
        ReadingKind::Density15 => 53,
        ReadingKind::Density20 => 59,
    };
    format!("{n}{}", table_letter(g))
}

/// Tabla para el VCF desde una densidad base (Tipos 1 y 1M): 6 (°API a 60 °F), 24 (DR
/// 60/60 °F), 54 (15 °C) o 60 (20 °C), solo cuando la base del volumen es la misma de la
/// densidad. Otra combinación (p. ej. °API llevado a 15 °C) no tiene tabla: `None`.
pub fn table_vcf(kind_key: &str, base: Base, g: Group) -> Option<String> {
    let n = match (kind_key, base) {
        ("api", Base::F60) => 6,
        ("dr", Base::F60) => 24,
        ("d15", Base::C15) => 54,
        ("d20", Base::C20) => 60,
        _ => return None,
    };
    Some(format!("{n}{}", table_letter(g)))
}

/// Claves de la densidad base del VCF, con los mismos nombres que el programa de la skill
/// (`vcf --api | --dr | --d60 | --d15 | --d20`).
pub const BASE_KINDS: [(&str, BaseKind); 5] = [
    ("api", BaseKind::Api60),
    ("dr", BaseKind::Rd60),
    ("d60", BaseKind::D60),
    ("d15", BaseKind::D15),
    ("d20", BaseKind::D20),
];

pub fn base_kind_from_key(k: &str) -> BaseKind {
    BASE_KINDS
        .iter()
        .find(|(key, _)| *key == k)
        .map_or(BaseKind::D15, |(_, b)| *b)
}

/// Textos de los campos de la pantalla "Corrección de volumen".
#[derive(Debug, Clone, PartialEq)]
pub struct VcfForm {
    /// `true`: usa el resultado de Gravedad API (su ρ60 sin redondear y su grupo). Se apaga
    /// en cuanto se edita la densidad, su tipo o el grupo.
    pub linked: bool,
    /// Tipo de densidad base (`BASE_KINDS`) y su valor, cuando no está enlazado.
    pub kind: String,
    pub value: String,
    pub group: String,
    pub t: String,
    pub t_unit: String,
    pub p: String,
    pub p_unit: String,
    pub base: String,
}

impl Default for VcfForm {
    fn default() -> Self {
        Self {
            linked: true,
            kind: "d15".into(),
            value: String::new(),
            group: "crudo".into(),
            t: "30".into(),
            t_unit: "C".into(),
            p: "0".into(),
            p_unit: "kpa".into(),
            base: "15C".into(),
        }
    }
}

/// Densidad base tomada del resultado de Gravedad API.
#[derive(Debug, Clone, PartialEq)]
pub struct FromResult {
    /// Tipo de lectura de Gravedad API: decide en qué escala se muestra la densidad.
    pub reading: ReadingKind,
    pub r: BaseDensities,
    pub group: Group,
}

impl FromResult {
    /// Tipo, valor (redondeado como en el reporte) y grupo que muestran los campos.
    pub fn shown(&self) -> (&'static str, String, &'static str) {
        let (k, v) = match self.reading {
            ReadingKind::Api => ("api", fmt_api(self.r.api60)),
            ReadingKind::RelativeDensity => ("dr", fmt_dr(self.r.dr60)),
            ReadingKind::Density15 => ("d15", fmt_kgm3(self.r.rho15)),
            ReadingKind::Density20 => ("d20", fmt_kgm3(self.r.rho20)),
        };
        (k, v, group_key(self.group))
    }
}

/// Resultado de la pantalla VCF.
#[derive(Debug, Clone, PartialEq)]
pub struct VcfResult {
    pub vcf: Vcf,
    /// `false` si el paso de 15/20 °C a 60 °F no cumplió el criterio de convergencia.
    pub converged: bool,
}

impl VcfForm {
    /// Calcula el VCF. Enlazado y con resultado, usa la ρ60 sin redondear del resultado (como
    /// pide MPMS 11.1-2004 §11.1.5.4: las entradas no se redondean dentro del cálculo).
    pub fn compute(&self, from: Option<&FromResult>) -> Result<VcfResult, FormError> {
        let (rho60, group, converged) = match from.filter(|_| self.linked) {
            Some(f) => (f.r.rho60, f.group, f.r.converged),
            None => {
                let x = parse_num(&self.value).ok_or(FormError::MissingBaseDensity)?;
                let g = group_from_key(&self.group);
                let b = calculator::rho60_from_base(base_kind_from_key(&self.kind), x, g)?;
                (b.rho60, g, b.converged)
            }
        };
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
        Ok(VcfResult {
            vcf: calculator::volume_correction(&input)?,
            converged,
        })
    }

    /// Deja de usar el resultado: copia en los campos lo que se veía, para editar desde ahí.
    pub fn unlink(&mut self, from: Option<&FromResult>) {
        if self.linked {
            self.linked = false;
            if let Some(f) = from {
                let (k, v, g) = f.shown();
                self.kind = k.into();
                self.value = v;
                self.group = g.into();
            }
        }
    }
}

/// Campos de la pantalla de densidad en línea o de densímetro digital. Las claves son las de
/// `linea` en el programa de la skill: tipo `api`, `dr` o `kgm3`.
#[derive(Debug, Clone, PartialEq)]
pub struct LineForm {
    pub kind: String,
    pub value: String,
    pub t: String,
    pub t_unit: String,
    pub p: String,
    pub p_unit: String,
    pub group: String,
    pub base: String,
    /// Condición del medidor (alterna), opcional, en las mismas unidades de la medición.
    /// Vacía: la pantalla calcula solo la base.
    pub mt: String,
    pub mp: String,
}

impl Default for LineForm {
    fn default() -> Self {
        Self {
            kind: "kgm3".into(),
            value: String::new(),
            t: String::new(),
            t_unit: "C".into(),
            p: "0".into(),
            p_unit: "kpa".into(),
            group: "crudo".into(),
            base: "15C".into(),
            mt: String::new(),
            mp: String::new(),
        }
    }
}

pub fn line_unit_from_key(k: &str) -> ReadingUnit {
    match k {
        "api" => ReadingUnit::Api,
        "dr" => ReadingUnit::RelativeDensity,
        _ => ReadingUnit::KgM3,
    }
}

impl LineForm {
    /// `true` mientras falte la densidad o la temperatura: solo faltan datos.
    pub fn is_incomplete(&self) -> bool {
        self.value.trim().is_empty() || self.t.trim().is_empty()
    }

    /// Presión escrita mayor que cero (con presión no hay tabla histórica).
    pub fn has_pressure(&self) -> bool {
        parse_num(&self.p).is_some_and(|p| p > 0.0)
    }

    /// `true` si se escribió la temperatura del medidor: se calcula también esa condición.
    pub fn has_meter(&self) -> bool {
        !self.mt.trim().is_empty()
    }

    pub fn compute(&self) -> Result<LineResult, FormError> {
        let value = parse_num(&self.value).ok_or(FormError::MissingMeasuredDensity)?;
        let t = parse_num(&self.t).ok_or(FormError::MissingMeasuredTemp)?;
        let meter = if self.has_meter() {
            let mt = parse_num(&self.mt)
                .ok_or_else(|| FormError::NotANumber(self.mt.trim().to_string()))?;
            Some(MeterCondition {
                t: mt,
                p: parse_opt(&self.mp)?,
            })
        } else {
            None
        };
        Ok(calculator::line_to_base(&LineInput {
            value,
            unit: line_unit_from_key(&self.kind),
            t,
            t_unit: temp_unit_from_key(&self.t_unit),
            p: parse_opt(&self.p)?,
            p_unit: pressure_unit_from_key(&self.p_unit),
            group: group_from_key(&self.group),
            base: base_from_key(&self.base),
            meter,
        })?)
    }
}

/// Tabla histórica de una densidad medida llevada a la base (Tipos 2 y 2M, §11.1.3.7): 5
/// (°API a 60 °F), 23 (DR a 60 °F), 53 (kg/m³ a 15 °C) o 59 (kg/m³ a 20 °C). Las tablas son
/// de temperatura: con presión, u otra combinación, no hay tabla (`None`).
pub fn table_line(kind_key: &str, base: Base, g: Group, with_pressure: bool) -> Option<String> {
    if with_pressure {
        return None;
    }
    let n = match (kind_key, base) {
        ("api", Base::F60) => 5,
        ("dr", Base::F60) => 23,
        ("kgm3", Base::C15) => 53,
        ("kgm3", Base::C20) => 59,
        _ => return None,
    };
    Some(format!("{n}{}", table_letter(g)))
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
            // La pantalla Gravedad API es D1298, solo hidrómetro de vidrio: sin-vidrio=1 se
            // reporta (y no se calcula) en lugar de calcular otra cosa sin avisar.
            ("sin-vidrio", Some(v)) => v == "0",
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

/// Pantalla que pide el enlace (`pantalla=api|vcf`). `Err` si el valor no es una pantalla.
pub fn screen_from_query(query: &str) -> Result<Option<Screen>, ()> {
    for pair in query.trim_start_matches('?').split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if url_decode(k).as_deref() == Some("pantalla") {
            let v = url_decode(v).unwrap_or_default().trim().to_lowercase();
            return Screen::from_key(&v).map(Some).ok_or(());
        }
    }
    Ok(None)
}

/// Parámetros del enlace a la pantalla VCF, con los nombres de `vcf` en el programa de la
/// skill: una densidad (`api`, `dr`, `d60`, `d15` o `d20`), `grupo`, `t`, `ut`, `p`, `up` y
/// `base`. Ejemplo: `?pantalla=vcf&d15=865.2&t=40&ut=C&p=500&up=kpa&grupo=crudo&base=15C`.
pub const VCF_LINK_PARAMS: [&str; 11] = [
    "api", "dr", "d60", "d15", "d20", "grupo", "t", "ut", "p", "up", "base",
];

/// Datos de un enlace a la pantalla VCF.
#[derive(Debug, Clone, PartialEq)]
pub struct VcfLinkData {
    pub form: VcfForm,
    pub problems: Vec<&'static str>,
}

/// Lee la parte `?…` de un enlace a la pantalla VCF. Si trae una densidad, la pantalla deja
/// de usar el resultado de Gravedad API. Como en `from_query`, un valor que no sirve se
/// reporta por su nombre y deja la densidad vacía.
pub fn vcf_from_query(query: &str) -> VcfLinkData {
    let mut form = VcfForm::default();
    let mut problems: Vec<&'static str> = Vec::new();
    let mut densities = 0;
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = VCF_LINK_PARAMS.iter().copied().find(|n| *n == key) else {
            continue;
        };
        let val = url_decode(v).map(|v| v.trim().to_string());
        let ok = match (name, val) {
            (_, None) => false,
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
            ("up", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "kpa" | "psig" | "bar");
                if ok {
                    form.p_unit = v;
                }
                ok
            }
            ("base", Some(v)) => {
                let v = v.to_uppercase();
                let ok = matches!(v.as_str(), "15C" | "20C" | "60F");
                if ok {
                    form.base = v;
                }
                ok
            }
            (field, Some(v)) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "t" => form.t = v,
                        "p" => form.p = v,
                        k => {
                            densities += 1;
                            form.linked = false;
                            form.kind = k.into();
                            form.value = v;
                        }
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    if densities > 1 {
        // Dos densidades distintas: no se elige una a escondidas.
        problems.push("api, dr, d60, d15, d20");
    }
    if !problems.is_empty() && !form.linked {
        form.value.clear();
    }
    VcfLinkData { form, problems }
}

/// Parámetros del enlace a la pantalla de densidad en línea, con los nombres de `linea` en el
/// programa de la skill. Ejemplo:
/// `?pantalla=linea&tipo=kgm3&valor=823.7&t=26.8&ut=C&p=0&up=kpa&grupo=crudo&base=15C`.
pub const LINE_LINK_PARAMS: [&str; 10] = [
    "tipo", "valor", "t", "ut", "p", "up", "grupo", "base", "tm", "pm",
];

/// Datos de un enlace a la pantalla de densidad en línea.
#[derive(Debug, Clone, PartialEq)]
pub struct LineLinkData {
    pub form: LineForm,
    pub problems: Vec<&'static str>,
}

/// Lee la parte `?…` de un enlace a la pantalla de densidad en línea. Un valor que no sirve se
/// reporta por su nombre y deja la densidad vacía, para no calcular otra cosa.
pub fn line_from_query(query: &str) -> LineLinkData {
    let mut form = LineForm::default();
    let mut problems: Vec<&'static str> = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = LINE_LINK_PARAMS.iter().copied().find(|n| *n == key) else {
            continue;
        };
        let val = url_decode(v).map(|v| v.trim().to_string());
        let ok = match (name, val) {
            (_, None) => false,
            ("tipo", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "api" | "dr" | "kgm3");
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
            ("up", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "kpa" | "psig" | "bar");
                if ok {
                    form.p_unit = v;
                }
                ok
            }
            ("base", Some(v)) => {
                let v = v.to_uppercase();
                let ok = matches!(v.as_str(), "15C" | "20C" | "60F");
                if ok {
                    form.base = v;
                }
                ok
            }
            (field, Some(v)) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "valor" => form.value = v,
                        "t" => form.t = v,
                        "tm" => form.mt = v,
                        "pm" => form.mp = v,
                        _ => form.p = v,
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    if !problems.is_empty() {
        form.value.clear();
    }
    LineLinkData { form, problems }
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
        let from = FromResult {
            reading: ReadingKind::Api,
            r: r.clone(),
            group: Group::Crude,
        };
        let v = VcfForm::default().compute(Some(&from)).unwrap().vcf;
        assert!(v.ctpl < 1.0 && v.cpl == 1.0);
    }

    /// Separar la pantalla no cambia los valores: enlazada al resultado, la pantalla VCF da
    /// lo mismo que antes (ρ60 sin redondear). Escribiendo la densidad reportada a 15 °C,
    /// el CTPL a 5 decimales es el mismo.
    #[test]
    fn vcf_screen_linked_and_typed_agree() {
        let r = ObservedForm::default().compute().unwrap();
        let from = FromResult {
            reading: ReadingKind::Api,
            r: r.clone(),
            group: Group::Crude,
        };
        let linked = VcfForm::default().compute(Some(&from)).unwrap();
        let direct = calculator::volume_correction(&VcfInput {
            rho60: r.rho60,
            group: Group::Crude,
            t: 30.0,
            t_unit: TempUnit::C,
            p: 0.0,
            p_unit: PressureUnit::Kpa,
            base: Base::C15,
        })
        .unwrap();
        assert_eq!(linked.vcf, direct);
        let mut f = VcfForm::default();
        f.unlink(Some(&from));
        assert_eq!(
            (f.kind.as_str(), f.value.as_str(), f.linked),
            ("api", "32.0", false)
        );
        f.kind = "d15".into();
        f.value = fmt_kgm3(r.rho15);
        let typed = f.compute(Some(&from)).unwrap();
        assert_eq!(
            fmt_factor(typed.vcf.ctpl_rounded),
            fmt_factor(direct.ctpl_rounded)
        );
        // Sin resultado y sin densidad escrita, pide la densidad.
        assert_eq!(
            VcfForm::default().compute(None),
            Err(FormError::MissingBaseDensity)
        );
    }

    /// Tablas históricas de MPMS 11.1-2004 §11.1.3.7 por cálculo y grupo.
    #[test]
    fn mpms_table_names() {
        assert_eq!(table_api(ReadingKind::Api, Group::Crude), "5A");
        assert_eq!(table_api(ReadingKind::Density15, Group::Product), "53B");
        assert_eq!(table_api(ReadingKind::Density20, Group::Lubricant), "59D");
        assert_eq!(table_api(ReadingKind::RelativeDensity, Group::Crude), "23A");
        assert_eq!(
            table_vcf("api", Base::F60, Group::Crude).as_deref(),
            Some("6A")
        );
        assert_eq!(
            table_vcf("dr", Base::F60, Group::Product).as_deref(),
            Some("24B")
        );
        assert_eq!(
            table_vcf("d15", Base::C15, Group::Crude).as_deref(),
            Some("54A")
        );
        assert_eq!(
            table_vcf("d20", Base::C20, Group::Lubricant).as_deref(),
            Some("60D")
        );
        assert_eq!(table_vcf("api", Base::C15, Group::Crude), None);
        assert_eq!(table_vcf("d60", Base::F60, Group::Crude), None);
    }

    /// Pantalla de densidad en línea: el ejemplo 2 de §11.1.7.2 desde el formulario y desde un
    /// enlace, y la tabla 53A solo sin presión.
    #[test]
    fn line_screen_form_and_link() {
        let q = "?pantalla=linea&tipo=kgm3&valor=823,7&t=26.8&ut=C&p=0&up=kpa&grupo=crudo&base=15c";
        assert_eq!(screen_from_query(q), Ok(Some(Screen::Line)));
        let d = line_from_query(q);
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        let r = d.form.compute().unwrap();
        assert_eq!(fmt_factor(r.ctpl_rounded), "0.98951");
        assert_eq!(fmt_kgm3(r.rho_base), "832.4");
        assert_eq!(
            table_line("kgm3", Base::C15, Group::Crude, false).as_deref(),
            Some("53A")
        );
        assert_eq!(table_line("kgm3", Base::C15, Group::Crude, true), None);
        assert_eq!(
            table_line("api", Base::F60, Group::Product, false).as_deref(),
            Some("5B")
        );
        assert_eq!(table_line("kgm3", Base::F60, Group::Crude, false), None);
        assert!(LineForm::default().is_incomplete());
        let bad = line_from_query("?pantalla=linea&tipo=x&valor=823.7&t=26.8");
        assert_eq!(bad.problems, vec!["tipo"]);
        assert!(bad.form.value.is_empty());
    }

    #[test]
    fn line_link_with_meter_condition() {
        // §11.1.7.3 ej. 2: 758.7 kg/m³ a −40 °C y 2.15 bar; medidor a 90 °C y 24.35 bar.
        let q = "?pantalla=linea&tipo=kgm3&valor=758,7&t=-40&ut=C&p=2.15&up=bar&grupo=crudo&base=15C&tm=90&pm=24,35";
        let d = line_from_query(q);
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        assert!(d.form.has_meter());
        let m = d.form.compute().unwrap().meter.unwrap();
        assert_eq!(fmt_factor(m.ctpl_rounded), "0.91242");
        assert_eq!(fmt_kgm3(m.rho), "649.8");
        // Sin temperatura del medidor no hay condición del medidor.
        let mut f = d.form.clone();
        f.mt.clear();
        assert!(f.compute().unwrap().meter.is_none());
        // Medidor fuera de los límites de §11.1.2.3: error, no se calcula.
        f.mt = "150.1".into();
        assert!(f.compute().is_err());
        let bad = line_from_query("?pantalla=linea&valor=823.7&t=26.8&tm=x");
        assert_eq!(bad.problems, vec!["tm"]);
    }

    #[test]
    fn vcf_link_opens_the_vcf_screen() {
        let q = "?pantalla=vcf&d15=865.2&t=40&ut=C&p=500&up=kpa&grupo=crudo&base=15c";
        assert_eq!(screen_from_query(q), Ok(Some(Screen::Vcf)));
        assert_eq!(screen_from_query("?tipo=api&valor=40"), Ok(None));
        assert_eq!(screen_from_query("?pantalla=otra"), Err(()));
        let d = vcf_from_query(q);
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        assert!(!d.form.linked);
        let v = d.form.compute(None).unwrap();
        assert!(v.vcf.ctl < 1.0 && v.vcf.cpl > 1.0);
        let bad = vcf_from_query("?pantalla=vcf&d15=865&api=32&t=x");
        assert_eq!(bad.problems, vec!["t", "api, dr, d60, d15, d20"]);
        assert!(bad.form.value.is_empty());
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
             &cert-termometro=-0.05&sin-vidrio=0&otro=<b>x</b>",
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
            ("25.2", "producto", true)
        );
        assert_eq!((f.cert.as_str(), f.therm.as_str()), ("0.1", "-0.05"));
    }

    /// sin-vidrio=1 ya no calcula en Gravedad API (solo D1298, vidrio): se reporta.
    #[test]
    fn link_without_glass_is_reported_not_computed() {
        let d = from_query("?tipo=api&valor=40&t=100&ut=F&grupo=crudo&sin-vidrio=1").unwrap();
        assert_eq!(d.problems, vec!["sin-vidrio"]);
        assert!(d.form.glass && d.form.is_incomplete());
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
