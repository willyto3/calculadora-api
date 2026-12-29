//! Lógica del formulario, sin Dioxus: convierte los textos de los campos en entradas del
//! núcleo y los resultados en textos listos para mostrar. Así se prueba sin navegador.

use api_core::calculator::{
    self, BaseDensities, BaseKind, LineInput, LineResult, MeterCondition, ObservedInput,
    ReadingKind, TempUnit, Vcf, VcfInput, report,
};
use api_core::d1298::{Base, ReadingUnit};
use api_core::mpms11_1::f_to_c;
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
    /// Hay presión del medidor pero falta su temperatura (pantalla de densidad en línea).
    MissingMeterTemp,
    /// El texto escrito no es un número.
    NotANumber(String),
    /// Volumen negativo.
    NegativeVolume,
    /// La norma no define el cálculo con esos datos.
    Range(OutOfRange),
}

impl From<OutOfRange> for FormError {
    fn from(e: OutOfRange) -> Self {
        FormError::Range(e)
    }
}

/// Tope de lo que se acepta como dato. Ninguna medida de estas normas pasa de ahí (el módulo del
/// acero en Pa es 2×10¹¹), y con números como 1e300 las cuentas darían infinito.
const MAX_INPUT: f64 = 1e13;

/// Lee un número escrito por el usuario. Acepta coma o punto decimal ("33,2" o "33.2"). Lo que
/// pasa de 10¹³, o es menor que 10⁻¹³ sin ser cero, no es una medida: cuenta como ilegible.
pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>()
        .ok()
        .filter(|x| *x == 0.0 || (x.abs() <= MAX_INPUT && x.abs() >= 1.0 / MAX_INPUT))
}

/// ¿Se puede leer como separador de miles? Un solo separador (coma o punto) seguido de
/// exactamente tres cifras, con una parte entera de una a tres cifras que no empieza en 0:
/// «435,218» o «10.000». En una cantidad (volumen, peso, lectura de contador) eso puede ser
/// mil veces el valor: la app lo lee como decimal (README) y muestra al lado cómo lo leyó.
pub fn ambiguous_thousands(s: &str) -> bool {
    let t = s.trim().trim_start_matches(['-', '+']);
    let seps: Vec<usize> = t.match_indices([',', '.']).map(|(i, _)| i).collect();
    if seps.len() != 1 {
        return false;
    }
    let (int, frac) = (&t[..seps[0]], &t[seps[0] + 1..]);
    frac.len() == 3
        && frac.chars().all(|c| c.is_ascii_digit())
        && (1..=3).contains(&int.len())
        && int.chars().all(|c| c.is_ascii_digit())
        && !int.starts_with('0')
}

/// Lee un campo obligatorio: vacío da `missing`; con texto que no es número, `NotANumber`, para
/// no decir que falta un dato que sí se escribió.
fn parse_req(s: &str, missing: FormError) -> Result<f64, FormError> {
    if s.trim().is_empty() {
        Err(missing)
    } else {
        parse_num(s).ok_or_else(|| FormError::NotANumber(s.trim().to_string()))
    }
}

/// Qué campo causó el error, para marcarlo (aria-invalid) y ligarlo al mensaje. `fields` son
/// pares (clave, texto escrito); las claves «value» y «t» son la densidad o lectura y la
/// temperatura.
pub fn invalid_field(e: &FormError, fields: &[(&'static str, &str)]) -> Option<&'static str> {
    use FormError::*;
    match e {
        MissingReading | MissingBaseDensity | MissingMeasuredDensity => Some("value"),
        MissingInitialTemp | MissingLiquidTemp | MissingMeasuredTemp => Some("t"),
        MissingMeterTemp => Some("mt"),
        NotANumber(txt) => fields
            .iter()
            .find(|(_, v)| v.trim() == txt.trim())
            .map(|(k, _)| *k),
        _ => None,
    }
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
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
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
    /// Temperatura de referencia de la escala del hidrómetro (°C), si no es la de la base
    /// (D1298 §10.5, Ec. 10). Solo para lecturas en kg/m³.
    pub scale: String,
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
            scale: String::new(),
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
            self.scale.clear();
        }
    }

    /// Cambia °F/°C. Si cambia de verdad, borra las temperaturas y la corrección del
    /// termómetro, que van en esa unidad (77 °F no es 77 °C), como `set_kind` con la lectura.
    pub fn set_t_unit(&mut self, key: &str) {
        if self.t_unit != key {
            self.t_unit = key.to_string();
            self.t.clear();
            self.t2.clear();
            self.therm.clear();
        }
    }

    /// La lectura es de densidad en kg/m³ (escala de 15 o 20 °C): admite la Ec. 10.
    pub fn takes_scale(&self) -> bool {
        matches!(self.kind.as_str(), "d15" | "d20")
    }

    /// Referencia de escala que se sale de lo usual: a más de 1 °C de 15 °C, 60 °F y 20 °C, casi
    /// siempre es una temperatura en °F. El margen es criterio nuestro (D1298 no fija uno).
    pub fn unusual_scale(&self) -> Option<f64> {
        let x = parse_num(&self.scale).filter(|_| self.takes_scale())?;
        [15.0, f_to_c(60.0), 20.0]
            .iter()
            .all(|r| (x - r).abs() > 1.0)
            .then_some(x)
    }

    /// Menisco con el signo contrario al de la Tabla 1 de D1298 o de más de cinco veces su mayor
    /// valor. El margen es criterio nuestro: §9.2.12.2 deja determinar otro en el laboratorio.
    pub fn unusual_meniscus(&self) -> bool {
        // Mayor corrección de la Tabla 1, en la unidad de la lectura.
        let table = match kind_from_key(&self.kind) {
            ReadingKind::Api => -0.1,
            ReadingKind::RelativeDensity => 0.0014,
            ReadingKind::Density15 | ReadingKind::Density20 => 1.4,
        };
        parse_num(&self.meniscus).is_some_and(|x| x * table < 0.0 || x / table > 5.0 + 1e-9)
    }

    /// `true` mientras falte la lectura o la temperatura: no es un error, solo faltan datos.
    pub fn is_incomplete(&self) -> bool {
        self.value.trim().is_empty() || self.t.trim().is_empty()
    }

    pub fn compute(&self) -> Result<BaseDensities, FormError> {
        let value = parse_req(&self.value, FormError::MissingReading)?;
        let t = parse_req(&self.t, FormError::MissingInitialTemp)?;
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
            scale_ref: if self.takes_scale() && !self.scale.trim().is_empty() {
                Some(
                    parse_num(&self.scale)
                        .ok_or_else(|| FormError::NotANumber(self.scale.trim().to_string()))?,
                )
            } else {
                None
            },
        };
        Ok(calculator::observed_to_base(&input)?)
    }
}

/// Pantallas de la app, en el orden de la barra de navegación. Para sumar una calculadora
/// del capítulo 11: una variante aquí, en `ALL`, `key` y `from_key`, y su texto e ícono en
/// la interfaz. La clave es la que va en el enlace (`?pantalla=vcf`) y en el historial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Pantalla de inicio del teléfono: una tarjeta por calculadora. En pantalla ancha no
    /// existe como tal: se ve Gravedad API con las pestañas arriba.
    Home,
    /// Gravedad API: lectura observada (D1298 §10) y resultado a condiciones base.
    Api,
    /// Corrección de volumen (MPMS 11.1 Tipos 1 y 1M) a partir de una densidad base.
    Vcf,
    /// Densidad en línea o de densímetro digital (MPMS 11.1 Tipos 2 y 2M, con presión).
    Line,
    /// Conversiones de unidades (MPMS 11.1 §11.1.5.1) y paso a IPTS-68 (§11.1.5.3).
    Conv,
    /// Cantidades estáticas en un tanque en tierra (MPMS 12.1.1).
    Tank,
    /// Agua (MPMS 11.4.1), etanol combustible (11.3.3) y mezclas gasolina-etanol (11.3.4).
    Fluids,
    /// Tiquete de medidor y repetibilidad de la prueba (MPMS 12.2).
    Meter,
    /// Volumen base del probador por extracción de agua (MPMS 12.2.4) o pesándola (4.9.4).
    Prover,
    /// Límites de control de factores de medidor (MPMS 13.2) e incertidumbre (MPMS 13.3).
    Stats,
    /// Factor de experiencia del buque (MPMS 17.9) y fórmula de cuña (MPMS 17.4).
    Marine,
    /// Aforo de tanques verticales: recalibración, circunferencias y anillos (MPMS 2.2A).
    Strapping,
    /// Conciliación de oleoductos: pérdida o ganancia y control (MPMS 23.1).
    Recon,
    /// Masa de un tanque por presión hidrostática, HTG (MPMS 16.2).
    Htg,
    /// Crudo de tanque a camión y su incertidumbre (MPMS 18.2).
    Truck,
    /// Pérdidas por evaporación en techo fijo (MPMS 19.1).
    Evap,
    /// Caudal por una placa de orificio (MPMS 14.3, AGA 3).
    Orifice,
    /// Propiedades del gas natural por su composición (MPMS 14.5, GPA 2172).
    Gas,
    /// Volumen base de un probador con medidor maestro (MPMS 12.2.5).
    Master,
}

/// Calculadoras activas en la app de Android. Para activar otra, basta con agregarla aquí; las
/// demás se ven como «Próximamente» y no se pueden abrir por ningún camino. La web tiene todas
/// (decisión de Willy, 23 dic 2026).
pub const ANDROID_ACTIVE: &[Screen] = &[Screen::Api, Screen::Vcf];

impl Screen {
    /// ¿Se puede abrir en esta plataforma? El inicio siempre.
    pub fn active_on(self, android: bool) -> bool {
        self == Screen::Home || !android || ANDROID_ACTIVE.contains(&self)
    }

    /// Pestañas que siempre se ven en pantalla ancha (decisión de Willy, 24 dic). Las demás van en
    /// el menú «Más», salvo la que esté abierta, que se ve como pestaña después de estas.
    pub const FIXED: [Screen; 3] = [Screen::Api, Screen::Vcf, Screen::Line];

    /// Pestañas a la vista y calculadoras del menú «Más», en el orden de `ALL`.
    pub fn tabs(current: Screen) -> (Vec<Screen>, Vec<Screen>) {
        let current = if current == Screen::Home {
            Screen::Api
        } else {
            current
        };
        let mut shown: Vec<Screen> = Self::FIXED.to_vec();
        if !shown.contains(&current) {
            shown.push(current);
        }
        let more = Self::ALL
            .iter()
            .copied()
            .filter(|s| !shown.contains(s))
            .collect();
        (shown, more)
    }

    /// Las calculadoras, en el orden de las pestañas y de las tarjetas del inicio.
    pub const ALL: [Screen; 18] = [
        Screen::Api,
        Screen::Vcf,
        Screen::Line,
        Screen::Conv,
        Screen::Tank,
        Screen::Fluids,
        Screen::Meter,
        Screen::Prover,
        Screen::Stats,
        Screen::Marine,
        Screen::Strapping,
        Screen::Recon,
        Screen::Htg,
        Screen::Truck,
        Screen::Evap,
        Screen::Orifice,
        Screen::Gas,
        Screen::Master,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Screen::Home => "inicio",
            Screen::Api => "api",
            Screen::Vcf => "vcf",
            Screen::Line => "linea",
            Screen::Conv => "conversiones",
            Screen::Tank => "tanque",
            Screen::Fluids => "agua-etanol",
            Screen::Meter => "medidor",
            Screen::Prover => "probador",
            Screen::Marine => "marina",
            Screen::Stats => "estadistica",
            Screen::Strapping => "aforo",
            Screen::Recon => "conciliacion",
            Screen::Htg => "masa-presion",
            Screen::Truck => "camion",
            Screen::Evap => "evaporacion",
            Screen::Orifice => "orificio",
            Screen::Gas => "gas-natural",
            Screen::Master => "medidor-maestro",
        }
    }

    pub fn from_key(k: &str) -> Option<Screen> {
        if k == Screen::Home.key() {
            return Some(Screen::Home);
        }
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

/// Base del volumen que va con cada densidad base: así sale la tabla exacta de MPMS 11.1
/// (6, 24, 54 o 60).
pub fn base_for_kind(kind_key: &str) -> &'static str {
    match kind_key {
        "d15" => "15C",
        "d20" => "20C",
        _ => "60F",
    }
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
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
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
    /// `true` si la base del volumen se eligió a mano (o vino en el enlace); si no, sigue a la
    /// densidad base: 60 °F para °API, DR y kg/m³ a 60 °F; 15 °C o 20 °C para las métricas.
    pub base_manual: bool,
    /// Volumen medido a t y P, opcional (§11.1.6.1 y §11.1.7.1, paso 9).
    pub vol: String,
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
            base_manual: false,
            vol: String::new(),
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
    pub group: Group,
    pub rho60: f64,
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
                let x = parse_req(&self.value, FormError::MissingBaseDensity)?;
                let g = group_from_key(&self.group);
                let b = calculator::rho60_from_base(base_kind_from_key(&self.kind), x, g)?;
                (b.rho60, g, b.converged)
            }
        };
        let t = parse_req(&self.t, FormError::MissingLiquidTemp)?;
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
            group,
            rho60,
            converged,
        })
    }

    /// Los campos con la base del volumen resuelta: si no se eligió a mano, la de la densidad
    /// que se ve (la escrita o la del resultado de Gravedad API).
    pub fn effective(&self, from: Option<&FromResult>) -> VcfForm {
        let mut f = self.clone();
        if !f.base_manual {
            let kind = match from.filter(|_| f.linked) {
                Some(r) => r.shown().0,
                None => f.kind.as_str(),
            };
            f.base = base_for_kind(kind).into();
        }
        f
    }

    /// Volumen a la base del volumen escrito: V · CTPL sin redondear. `None` sin volumen.
    pub fn volume(&self, v: &Vcf) -> Option<Result<f64, FormError>> {
        parse_volume(&self.vol).map(|r| r.and_then(|x| Ok(calculator::volume_at_base(x, v.ctpl)?)))
    }

    /// Deja de usar el resultado: copia en los campos lo que se veía (con el separador decimal
    /// del idioma, como en pantalla), para editar desde ahí.
    pub fn unlink(&mut self, from: Option<&FromResult>, lang: crate::i18n::Lang) {
        if self.linked {
            self.linked = false;
            if let Some(f) = from {
                let (k, v, g) = f.shown();
                self.kind = k.into();
                self.value = crate::i18n::n(lang, v);
                self.group = g.into();
            }
        }
    }
}

/// Campos de la pantalla de densidad en línea o de densímetro digital. Las claves son las de
/// `linea` en el programa de la skill: tipo `api`, `dr` o `kgm3`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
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
    /// Volumen opcional y dónde se midió: `"densidad"` (con la densidad) o `"medidor"`.
    pub vol: String,
    pub vol_at: String,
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
            vol: String::new(),
            vol_at: "densidad".into(),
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

    /// `true` si se escribió la temperatura o la presión del medidor: se calcula también esa
    /// condición (sin temperatura del medidor, `compute` lo dice en vez de ignorar la presión).
    pub fn has_meter(&self) -> bool {
        !self.mt.trim().is_empty() || !self.mp.trim().is_empty()
    }

    /// Volúmenes del volumen escrito (§11.1.6.3 y §11.1.7.3, paso 3). Sin medidor, el volumen
    /// es siempre el medido con la densidad. `None` sin volumen.
    pub fn volumes(&self, r: &LineResult) -> Option<Result<LineVolumes, FormError>> {
        let at_meter = self.vol_at == "medidor" && r.meter.is_some();
        parse_volume(&self.vol).map(|v| {
            let v = v?;
            Ok(match (&r.meter, at_meter) {
                (Some(m), true) => {
                    let b = calculator::volume_at_base(v, m.ctpl)?;
                    LineVolumes {
                        at_meter,
                        at_base: b,
                        other: Some(calculator::volume_from_base(b, r.ctpl)?),
                    }
                }
                (m, _) => {
                    let b = calculator::volume_at_base(v, r.ctpl)?;
                    let other = match m {
                        Some(m) => Some(calculator::volume_from_base(b, m.ctpl)?),
                        None => None,
                    };
                    LineVolumes {
                        at_meter,
                        at_base: b,
                        other,
                    }
                }
            })
        })
    }

    pub fn compute(&self) -> Result<LineResult, FormError> {
        let value = parse_req(&self.value, FormError::MissingMeasuredDensity)?;
        let t = parse_req(&self.t, FormError::MissingMeasuredTemp)?;
        let meter = if self.has_meter() {
            let mt = parse_req(&self.mt, FormError::MissingMeterTemp)?;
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

/// Lee un volumen opcional: vacío es `None`; texto que no es número o negativo, error.
pub fn parse_volume(s: &str) -> Option<Result<f64, FormError>> {
    if s.trim().is_empty() {
        return None;
    }
    Some(match parse_num(s) {
        None => Err(FormError::NotANumber(s.trim().to_string())),
        Some(x) if x < 0.0 => Err(FormError::NegativeVolume),
        Some(x) => Ok(x),
    })
}

/// Volúmenes de Densidad en línea: el escrito llevado a la base y a la otra condición.
#[derive(Debug, Clone, PartialEq)]
pub struct LineVolumes {
    /// `true` si el volumen escrito se midió en el medidor; `false`, con la densidad.
    pub at_meter: bool,
    pub at_base: f64,
    /// En la otra condición (el medidor o la de la densidad); `None` sin medidor.
    pub other: Option<f64>,
}

/// Volumen: hasta 3 decimales, sin redondeo de norma (MPMS 11.1 no lo fija).
pub fn fmt_volume(x: f64) -> String {
    format!("{x:.3}")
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

/// Cuatro cifras significativas, mitad hacia arriba: el reporte de densidad y densidad relativa
/// de ASTM D4052 §14 (865,207 → 865,2; 1002,46 → 1002; 0,865678 → 0,8657).
pub fn fmt_sig4(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let mag = x.abs().log10().floor() as i32;
    let y = api_core::mpms11_5::round_half_up(x, 10f64.powi(mag - 3));
    // El redondeo puede subir una cifra (999,96 → 1000).
    let mag = y.abs().log10().floor() as i32;
    let dec = (3 - mag).max(0) as usize;
    format!("{y:.dec$}")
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
pub const LINK_PARAMS: [&str; 11] = [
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
    "escala",
];

/// Codifica un valor para la dirección: deja letras, cifras y `-._~` y pasa lo demás a `%XX`
/// (espacios, saltos de línea, comas, `&`, `=`), para que `url_decode` lo lea igual.
pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Arma la parte `?…` de un enlace con los pares que tienen valor (los vacíos no van).
pub fn build_query(pairs: &[(&str, &str)]) -> String {
    let parts: Vec<String> = pairs
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| format!("{k}={}", url_encode(v.trim())))
        .collect();
    format!("?{}", parts.join("&"))
}

impl ObservedForm {
    /// Datos borrados para escribir otro caso: quedan el tipo de lectura, la unidad y el grupo.
    pub fn cleared(&self) -> Self {
        Self {
            value: String::new(),
            t: String::new(),
            t2: String::new(),
            meniscus: String::new(),
            cert: String::new(),
            therm: String::new(),
            scale: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Gravedad API (lo lee `from_query`).
    pub fn to_query(&self) -> String {
        build_query(&[
            ("tipo", &self.kind),
            ("valor", &self.value),
            ("t", &self.t),
            ("t2", &self.t2),
            ("ut", &self.t_unit),
            ("grupo", &self.group),
            ("menisco", &self.meniscus),
            ("cert-hidrometro", &self.cert),
            ("cert-termometro", &self.therm),
            ("escala", &self.scale),
        ])
    }
}

impl VcfForm {
    /// Datos borrados para escribir otro caso: quedan las unidades, el grupo y la base; la
    /// densidad deja de venir de Gravedad API.
    pub fn cleared(&self) -> Self {
        Self {
            linked: false,
            value: String::new(),
            t: String::new(),
            p: String::new(),
            vol: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de VCF (lo lee `vcf_from_query`). Si la densidad viene de
    /// Gravedad API, `linked` lleva la de ese resultado (tipo, valor y grupo), que el enlace no
    /// puede traer de otro modo.
    pub fn to_query(&self, linked: Option<(&str, String, &str)>) -> String {
        let (kind, value, group) = match (self.linked, linked) {
            (true, Some((k, v, g))) => (k.to_string(), v, g.to_string()),
            (true, None) => (String::new(), String::new(), self.group.clone()),
            (false, _) => (self.kind.clone(), self.value.clone(), self.group.clone()),
        };
        let base = if self.base_manual {
            self.base.as_str()
        } else {
            ""
        };
        let mut pairs: Vec<(&str, &str)> = vec![("pantalla", "vcf")];
        if !kind.is_empty() {
            pairs.push((kind.as_str(), value.as_str()));
        }
        pairs.extend([
            ("grupo", group.as_str()),
            ("t", &self.t),
            ("ut", &self.t_unit),
            ("p", &self.p),
            ("up", &self.p_unit),
            ("base", base),
            ("v", &self.vol),
        ]);
        build_query(&pairs)
    }
}

impl LineForm {
    /// Datos borrados para escribir otro caso: quedan las unidades, el grupo y la base.
    pub fn cleared(&self) -> Self {
        Self {
            value: String::new(),
            t: String::new(),
            p: String::new(),
            mt: String::new(),
            mp: String::new(),
            vol: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Densidad en línea (lo lee `line_from_query`).
    pub fn to_query(&self) -> String {
        build_query(&[
            ("pantalla", "linea"),
            ("tipo", &self.kind),
            ("valor", &self.value),
            ("t", &self.t),
            ("ut", &self.t_unit),
            ("p", &self.p),
            ("up", &self.p_unit),
            ("grupo", &self.group),
            ("base", &self.base),
            ("tm", &self.mt),
            ("pm", &self.mp),
            ("v", &self.vol),
            ("ven", &self.vol_at),
        ])
    }
}

/// Decodifica `%XX` y `+` de un componente de la dirección. Devuelve `None` si queda texto
/// que no es UTF-8 válido.
pub fn url_decode(s: &str) -> Option<String> {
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

/// Unidad de temperatura de un enlace sin `ut`: la de la base de su densidad (°F para °API,
/// densidad relativa y d60; °C para d15 y d20). La misma regla en Gravedad API y VCF.
fn default_t_unit(kind: &str) -> &'static str {
    match kind {
        "d15" | "d20" => "C",
        _ => "F",
    }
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
        scale: String::new(),
    };
    let mut problems: Vec<&'static str> = Vec::new();
    let mut seen = false;
    let mut ut_seen = false;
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
                ut_seen = true;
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
                        "escala" => &mut form.scale,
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
    if !ut_seen {
        form.t_unit = default_t_unit(&form.kind).into();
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

/// Pantalla guardada en el historial ("0|tanque", "1|vcf"), para volver a ella al recargar.
/// `None` si no hay estado, si es el inicio sin ayuda o si la clave no es de una pantalla.
pub fn screen_from_history(state: &str) -> Option<Screen> {
    let (help, key) = state.split_once('|')?;
    let s = Screen::from_key(key)?;
    (s != Screen::Home || help == "1").then_some(s)
}

/// Parámetros del enlace a la pantalla VCF, con los nombres de `vcf` en el programa de la
/// skill: una densidad (`api`, `dr`, `d60`, `d15` o `d20`), `grupo`, `t`, `ut`, `p`, `up` y
/// `base`. Ejemplo: `?pantalla=vcf&d15=865.2&t=40&ut=C&p=500&up=kpa&grupo=crudo&base=15C`.
pub const VCF_LINK_PARAMS: [&str; 12] = [
    "api", "dr", "d60", "d15", "d20", "grupo", "t", "ut", "p", "up", "base", "v",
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
    let mut ut_seen = false;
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
                ut_seen = true;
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
                    form.base_manual = true;
                }
                ok
            }
            (field, Some(v)) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "t" => form.t = v,
                        "p" => form.p = v,
                        "v" => form.vol = v,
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
    if !ut_seen && densities == 1 {
        form.t_unit = default_t_unit(&form.kind).into();
    }
    if densities > 1 {
        // Dos densidades distintas: no se elige una a escondidas.
        problems.push("api, dr, d60, d15, d20");
    }
    if !problems.is_empty() {
        // Ni con la densidad del enlace ni con la de Gravedad API: no se calcula con datos a
        // medias (antes un `t=abc` dejaba calcular con 30 °C y el resultado de Gravedad API).
        form.linked = false;
        form.value.clear();
    }
    VcfLinkData { form, problems }
}

/// Parámetros del enlace a la pantalla de densidad en línea, con los nombres de `linea` en el
/// programa de la skill. Ejemplo:
/// `?pantalla=linea&tipo=kgm3&valor=823.7&t=26.8&ut=C&p=0&up=kpa&grupo=crudo&base=15C`.
pub const LINE_LINK_PARAMS: [&str; 12] = [
    "tipo", "valor", "t", "ut", "p", "up", "grupo", "base", "tm", "pm", "v", "ven",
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
            ("ven", Some(v)) => {
                let v = v.to_lowercase();
                let ok = matches!(v.as_str(), "densidad" | "medidor");
                if ok {
                    form.vol_at = v;
                }
                ok
            }
            (field, Some(v)) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match field {
                        "valor" => form.value = v,
                        "v" => form.vol = v,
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
#[allow(clippy::excessive_precision)]
mod tests {
    #[test]
    fn tabs_keep_three_fixed_and_the_open_one() {
        let (shown, more) = Screen::tabs(Screen::Home);
        assert_eq!(shown, Screen::FIXED.to_vec());
        assert_eq!(shown.len() + more.len(), Screen::ALL.len());
        let (shown, more) = Screen::tabs(Screen::Meter);
        assert_eq!(shown.last(), Some(&Screen::Meter));
        assert!(!more.contains(&Screen::Meter) && more.contains(&Screen::Tank));
        let (shown, _) = Screen::tabs(Screen::Vcf);
        assert_eq!(shown, Screen::FIXED.to_vec());
    }

    /// El enlace de cada pantalla vuelve a dar los mismos datos (botón «Copiar enlace»).
    #[test]
    fn link_round_trip_on_every_screen() {
        let o = ObservedForm::default();
        assert_eq!(from_query(&o.to_query()).unwrap().form, o);
        let o = ObservedForm {
            kind: "d15".into(),
            value: "858,3".into(),
            t: "25".into(),
            t2: "25.2".into(),
            t_unit: "C".into(),
            meniscus: "0.7".into(),
            therm: "-0.1".into(),
            scale: "20".into(),
            ..ObservedForm::default()
        };
        let d = from_query(&o.to_query()).unwrap();
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        assert_eq!(d.form, o);

        let v = VcfForm::default();
        assert_eq!(vcf_from_query(&v.to_query(None)).form, v);
        let v = VcfForm {
            linked: false,
            kind: "api".into(),
            value: "32".into(),
            base: "15C".into(),
            base_manual: true,
            vol: "1000".into(),
            ..VcfForm::default()
        };
        assert_eq!(vcf_from_query(&v.to_query(None)).form, v);
        // Con la densidad de Gravedad API, el enlace lleva ese valor.
        let q = VcfForm::default().to_query(Some(("api", "32.0".into(), "producto")));
        let d = vcf_from_query(&q);
        assert!(!d.form.linked && d.form.kind == "api" && d.form.value == "32.0");
        assert_eq!(d.form.group, "producto");

        let l = LineForm::default();
        assert_eq!(line_from_query(&l.to_query()).form, l);
        let l = LineForm {
            value: "823.7".into(),
            t: "26.8".into(),
            mt: "30".into(),
            mp: "200".into(),
            vol: "50".into(),
            vol_at: "medidor".into(),
            ..LineForm::default()
        };
        assert_eq!(line_from_query(&l.to_query()).form, l);

        let c = crate::conv::ConvForm::default();
        assert_eq!(crate::conv::conv_from_query(&c.to_query()).0, c);
        let t = crate::tank::TankForm::default();
        assert_eq!(crate::tank::tank_from_query(&t.to_query()).0, t);
        let f = crate::fluids::FluidsForm::default();
        assert_eq!(crate::fluids::fluids_from_query(&f.to_query()).0, f);
        let m = crate::meter::MeterForm::default();
        assert_eq!(crate::meter::meter_from_query(&m.to_query()).0, m);
        let m = crate::meter::MeterForm {
            iv_mode: "lecturas".into(),
            mro: "1000".into(),
            mrc: "1500".into(),
            ..crate::meter::MeterForm::default()
        };
        assert_eq!(crate::meter::meter_from_query(&m.to_query()).0, m);
        // Con la vuelta del contador.
        let m = crate::meter::MeterForm {
            iv_mode: "lecturas".into(),
            mro: "999000".into(),
            mrc: "14892.594".into(),
            roll: "1000000".into(),
            ..crate::meter::MeterForm::default()
        };
        assert_eq!(crate::meter::meter_from_query(&m.to_query()).0, m);
        assert!(m.cleared().roll.is_empty());
        for (screen, link, _, _) in crate::modules::EXAMPLES {
            let spec = crate::modules::spec(*screen).unwrap();
            let (f, problems) = spec.parse_query(link);
            assert!(problems.is_empty(), "{link}: {problems:?}");
            let q = spec.to_query(&f);
            assert_eq!(screen_from_query(&q), Ok(Some(*screen)));
            assert_eq!(spec.parse_query(&q).0, f, "{q}");
        }
    }

    #[test]
    fn url_encode_keeps_values_readable() {
        for v in ["865,2", "1 2 3\n4;5", "a&b=c", "°API", "-0.1"] {
            assert_eq!(url_decode(&url_encode(v)).as_deref(), Some(v));
        }
        assert_eq!(
            build_query(&[("a", "1"), ("b", " "), ("c", "x y")]),
            "?a=1&c=x%20y"
        );
    }

    #[test]
    fn four_significant_figures() {
        use super::fmt_sig4;
        assert_eq!(fmt_sig4(865.207470082), "865.2");
        assert_eq!(fmt_sig4(823.75), "823.8");
        assert_eq!(fmt_sig4(1002.46), "1002");
        assert_eq!(fmt_sig4(999.96), "1000");
        assert_eq!(fmt_sig4(0.865678279), "0.8657");
        assert_eq!(fmt_sig4(0.82365), "0.8237");
    }

    use super::*;

    /// Barra del resultado: plegada, el °API a 60 °F; abierta, también la DR 60/60 °F. Con
    /// los datos iniciales (ejemplo 1 de ASTM D1298-24 §10.4: 33,2 °API a 77 °F) la norma da
    /// 32,0 °API (paso 4c) y DR60 0,865678 (paso 4b), que se reporta 0,8657.
    #[test]
    fn result_bar_values_match_d1298_example_1() {
        let r = ObservedForm::default().compute().unwrap();
        assert_eq!(fmt_api(r.api60), "32.0");
        assert_eq!(fmt_dr(r.dr60), "0.8657");
        assert!((r.dr60 - 0.865678279).abs() < 2e-9, "DR60 {}", r.dr60);
    }

    #[test]
    fn android_has_only_api_and_vcf() {
        for s in Screen::ALL {
            assert!(s.active_on(false), "en la web todas: {s:?}");
        }
        let on: Vec<Screen> = Screen::ALL
            .into_iter()
            .filter(|s| s.active_on(true))
            .collect();
        assert_eq!(on, vec![Screen::Api, Screen::Vcf]);
        assert!(Screen::Home.active_on(true));
    }

    #[test]
    fn screen_from_history_on_reload() {
        assert_eq!(screen_from_history("0|tanque"), Some(Screen::Tank));
        assert_eq!(screen_from_history("0|vcf"), Some(Screen::Vcf));
        assert_eq!(screen_from_history("1|conversiones"), Some(Screen::Conv));
        // El inicio solo cuenta si la ayuda estaba abierta encima.
        assert_eq!(screen_from_history("0|inicio"), None);
        assert_eq!(screen_from_history("1|inicio"), Some(Screen::Home));
        assert_eq!(screen_from_history(""), None);
        assert_eq!(screen_from_history("0|otra"), None);
    }

    /// Ejemplos de MPMS 11.1-2004 (valores de la Adenda 2) escritos en los formularios, como
    /// los escribiría una persona: VCF (§11.1.6.1 y §11.1.7.1) y Densidad en línea (§11.1.6.2,
    /// §11.1.7.2, §11.1.6.3 y §11.1.7.3, con el volumen en cada condición). Los de α60 dado
    /// quedan solo en el núcleo: la pantalla no lo pide.
    fn near(what: &str, got: f64, want: f64) {
        let tol = 5e-9 * want.abs().max(1.0);
        assert!((got - want).abs() <= tol, "{what}: {got} ≠ {want}");
    }

    #[test]
    fn vcf_form_norm_examples_volume_and_density() {
        #[allow(clippy::type_complexity)]
        let cases: &[(
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            f64,
            f64,
        )] = &[
            (
                "6.1 ej1",
                "crudo",
                "api",
                "17.785",
                "-27.7",
                "F",
                "0.0",
                "psig",
                "60F",
                "987.99",
                1020.605122738520,
                978.178034364001,
            ),
            (
                "6.1 ej2",
                "crudo",
                "api",
                "-10.0",
                "301.93",
                "F",
                "1500.0",
                "psig",
                "60F",
                "285.5",
                269.543897945183,
                1098.439135588250,
            ),
            (
                "6.1 ej3",
                "producto",
                "api",
                "19.4",
                "48.04",
                "F",
                "-7.3",
                "psig",
                "60F",
                "12002.0",
                12060.306544023900,
                941.335350192585,
            ),
            (
                "6.1 ej4",
                "producto",
                "dr",
                "0.7943",
                "85.0",
                "F",
                "247.3",
                "psig",
                "60F",
                "1000.0",
                988.457250925006,
                784.359024920833,
            ),
            (
                "6.1 ej5",
                "producto",
                "api",
                "48.0015",
                "55.9",
                "F",
                "350.0",
                "psig",
                "60F",
                "10000.0",
                10043.2031139630,
                790.920892135717,
            ),
            (
                "6.1 ej6",
                "producto",
                "d60",
                "657.3",
                "27.3",
                "F",
                "1234.5",
                "psig",
                "60F",
                "14.72",
                15.297347711445,
                683.080614859578,
            ),
            (
                "6.1 ej8",
                "lubricante",
                "api",
                "42.9",
                "129.3",
                "F",
                "138.8",
                "psig",
                "60F",
                "99.98",
                97.071544792923,
                786.975499147299,
            ),
            (
                "6.1 ej15",
                "crudo",
                "api",
                "100.0",
                "200.0",
                "F",
                "0.0",
                "psig",
                "60F",
                "1000.0",
                868.288296906632,
                530.202578932960,
            ),
            (
                "7.1 ej1",
                "crudo",
                "d15",
                "772.3",
                "-32.8",
                "C",
                "24.6",
                "bar",
                "15C",
                "9885.0",
                10380.7584211291,
                811.032850646233,
            ),
            (
                "7.1 ej2",
                "crudo",
                "d20",
                "772.3",
                "-32.8",
                "C",
                "24.65",
                "bar",
                "20C",
                "397498.0",
                419374.335003641,
                814.80359378742,
            ),
            (
                "7.1 ej3",
                "producto",
                "d15",
                "865.6",
                "87.32",
                "C",
                "75.0",
                "kpa",
                "15C",
                "48.75",
                45.848935043908,
                814.088988184753,
            ),
            (
                "7.1 ej4",
                "producto",
                "d15",
                "793.5",
                "27.37",
                "C",
                "17.05",
                "bar",
                "15C",
                "200.2",
                198.174129078352,
                785.470386731631,
            ),
            (
                "7.1 ej5",
                "producto",
                "d20",
                "772.3",
                "-36.0",
                "C",
                "8.6",
                "bar",
                "20C",
                "1502.3",
                1593.53956665203,
                819.204291636398,
            ),
            (
                "7.1 ej6",
                "producto",
                "d15",
                "657.3",
                "27.35",
                "C",
                "1235.0",
                "kpa",
                "15C",
                "1000.0",
                984.119864783435,
                646.861987122152,
            ),
        ];
        for &(ex, g, kind, value, t, tu, p, pu, base, v, vb, rho) in cases {
            let f = VcfForm {
                linked: false,
                kind: kind.into(),
                value: value.into(),
                group: g.into(),
                t: t.into(),
                t_unit: tu.into(),
                p: p.into(),
                p_unit: pu.into(),
                base: base.into(),
                base_manual: true,
                vol: v.into(),
            };
            let r = f.compute(None).unwrap();
            near(
                &format!("{ex} V base"),
                f.volume(&r.vcf).unwrap().unwrap(),
                vb,
            );
            near(&format!("{ex} ρ a t y P"), r.vcf.rho_tp, rho);
        }
    }

    #[test]
    fn line_form_norm_examples_volumes() {
        #[allow(clippy::type_complexity)]
        let cases: &[(
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
            f64,
            Option<f64>,
        )] = &[
            (
                "6.2 ej1",
                "crudo",
                "kgm3",
                "823.7",
                "80.3",
                "F",
                "-5.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "1000.0",
                989.966310837071,
                None,
            ),
            (
                "6.2 ej2",
                "crudo",
                "dr",
                "0.72332",
                "-57.95",
                "F",
                "113.5",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "637483.0",
                694331.004655808,
                None,
            ),
            (
                "6.2 ej3",
                "producto",
                "dr",
                "0.8665",
                "68.0",
                "F",
                "11.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "28.45",
                28.349285764593,
                None,
            ),
            (
                "6.2 ej4",
                "producto",
                "api",
                "41.4",
                "72.0",
                "F",
                "375.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "200.5",
                199.746592435773,
                None,
            ),
            (
                "6.2 ej5",
                "producto",
                "kgm3",
                "803.141",
                "25.3",
                "F",
                "267.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "9998.7",
                10197.1874770065,
                None,
            ),
            (
                "6.2 ej6",
                "producto",
                "dr",
                "0.7322",
                "139.0",
                "F",
                "100.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "1000.0",
                949.542039808338,
                None,
            ),
            (
                "6.2 ej8",
                "lubricante",
                "api",
                "23.6",
                "78.7",
                "F",
                "128.0",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "2500.0",
                2483.58068028317,
                None,
            ),
            (
                "6.2 ej9",
                "lubricante",
                "api",
                "62.0",
                "302.0",
                "F",
                "1499.97",
                "psig",
                "60F",
                "",
                "",
                "densidad",
                "989.4",
                902.306662720965,
                None,
            ),
            (
                "7.2 ej1",
                "producto",
                "kgm3",
                "721.1",
                "82.35",
                "C",
                "10005.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "10000.0",
                9354.69615495167,
                None,
            ),
            (
                "7.2 ej2",
                "crudo",
                "kgm3",
                "823.7",
                "26.8",
                "C",
                "-5.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "1000.0",
                989.507855127724,
                None,
            ),
            (
                "7.2 ej3",
                "crudo",
                "kgm3",
                "722.6",
                "-50.0",
                "C",
                "115.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "145902.0",
                158686.597577785,
                None,
            ),
            (
                "7.2 ej4",
                "producto",
                "kgm3",
                "865.6",
                "20.0",
                "C",
                "11.25",
                "bar",
                "15C",
                "",
                "",
                "densidad",
                "99873.0",
                99548.0050864555,
                None,
            ),
            (
                "7.2 ej5",
                "producto",
                "kgm3",
                "817.59",
                "22.25",
                "C",
                "2587.3",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "400.15",
                398.441894541839,
                None,
            ),
            (
                "7.2 ej6",
                "producto",
                "kgm3",
                "798.9",
                "1.85",
                "C",
                "1835.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "1998.7",
                2026.85124325365,
                None,
            ),
            (
                "7.2 ej7",
                "producto",
                "kgm3",
                "779.6",
                "5.47",
                "C",
                "1710.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "89987.0",
                91113.0086949391,
                None,
            ),
            (
                "7.2 ej9",
                "lubricante",
                "kgm3",
                "1204.6",
                "-49.97",
                "C",
                "31.1",
                "bar",
                "15C",
                "",
                "",
                "densidad",
                "100.0",
                103.569988613388,
                None,
            ),
            (
                "7.2 ej10",
                "lubricante",
                "kgm3",
                "734.3",
                "150.0",
                "C",
                "100.0",
                "kpa",
                "15C",
                "",
                "",
                "densidad",
                "987.37",
                883.123317595915,
                None,
            ),
            (
                "6.3 ej1 densidad",
                "crudo",
                "kgm3",
                "823.7",
                "80.25",
                "F",
                "-5.0",
                "psig",
                "60F",
                "-57.9",
                "0.0",
                "densidad",
                "1000.0",
                989.990602512848,
                Some(936.634084363292),
            ),
            (
                "6.3 ej1 medidor",
                "crudo",
                "kgm3",
                "823.7",
                "80.25",
                "F",
                "-5.0",
                "psig",
                "60F",
                "-57.9",
                "0.0",
                "medidor",
                "936.634084363292",
                989.990602512848,
                Some(1000.0),
            ),
            (
                "6.3 ej2 densidad",
                "crudo",
                "dr",
                "0.7233",
                "-57.95",
                "F",
                "113.5",
                "psig",
                "60F",
                "301.95",
                "1342.0",
                "densidad",
                "9988.7",
                10879.5060165477,
                Some(12729.4544055576),
            ),
            (
                "6.3 ej2 medidor",
                "crudo",
                "dr",
                "0.7233",
                "-57.95",
                "F",
                "113.5",
                "psig",
                "60F",
                "301.95",
                "1342.0",
                "medidor",
                "12729.4544055576",
                10879.5060165477,
                Some(9988.7),
            ),
            (
                "6.3 ej3 densidad",
                "producto",
                "dr",
                "0.8665",
                "68.02",
                "F",
                "11.0",
                "psig",
                "60F",
                "150.3",
                "534.0",
                "densidad",
                "285.45",
                284.436940266107,
                Some(295.586050990898),
            ),
            (
                "6.3 ej3 medidor",
                "producto",
                "dr",
                "0.8665",
                "68.02",
                "F",
                "11.0",
                "psig",
                "60F",
                "150.3",
                "534.0",
                "medidor",
                "295.586050990898",
                284.436940266107,
                Some(285.45),
            ),
            (
                "6.3 ej4 densidad",
                "producto",
                "api",
                "41.4",
                "72.04",
                "F",
                "375.0",
                "psig",
                "60F",
                "-58.0",
                "47.75",
                "densidad",
                "14.95",
                14.893534494788,
                Some(14.091278574412),
            ),
            (
                "6.3 ej4 medidor",
                "producto",
                "api",
                "41.4",
                "72.04",
                "F",
                "375.0",
                "psig",
                "60F",
                "-58.0",
                "47.75",
                "medidor",
                "14.091278574412",
                14.893534494788,
                Some(14.95),
            ),
            (
                "6.3 ej5 densidad",
                "producto",
                "kgm3",
                "790.53",
                "35.34",
                "F",
                "38.4",
                "psig",
                "60F",
                "127.98",
                "121.8",
                "densidad",
                "99998.0",
                101455.297101008,
                Some(105593.062530991),
            ),
            (
                "6.3 ej5 medidor",
                "producto",
                "kgm3",
                "790.53",
                "35.34",
                "F",
                "38.4",
                "psig",
                "60F",
                "127.98",
                "121.8",
                "medidor",
                "105593.062530991",
                101455.297101008,
                Some(99998.0),
            ),
            (
                "6.3 ej6 densidad",
                "producto",
                "kgm3",
                "602.6",
                "74.33",
                "F",
                "2.0",
                "psig",
                "60F",
                "-50.0",
                "-2.33",
                "densidad",
                "501.7",
                495.109922341430,
                Some(451.319834324387),
            ),
            (
                "6.3 ej6 medidor",
                "producto",
                "kgm3",
                "602.6",
                "74.33",
                "F",
                "2.0",
                "psig",
                "60F",
                "-50.0",
                "-2.33",
                "medidor",
                "451.319834324387",
                495.109922341430,
                Some(501.7),
            ),
            (
                "6.3 ej8 densidad",
                "lubricante",
                "api",
                "-14.1",
                "-57.9",
                "F",
                "233.0",
                "psig",
                "60F",
                "60.0",
                "245.0",
                "densidad",
                "251.2",
                260.117009046524,
                Some(259.942678128494),
            ),
            (
                "6.3 ej8 medidor",
                "lubricante",
                "api",
                "-14.1",
                "-57.9",
                "F",
                "233.0",
                "psig",
                "60F",
                "60.0",
                "245.0",
                "medidor",
                "259.942678128494",
                260.117009046524,
                Some(251.2),
            ),
            (
                "6.3 ej9 densidad",
                "lubricante",
                "api",
                "36.43",
                "302.0",
                "F",
                "1499.97",
                "psig",
                "60F",
                "98.65",
                "568.33",
                "densidad",
                "999.6",
                917.103113370660,
                Some(928.381502424912),
            ),
            (
                "6.3 ej9 medidor",
                "lubricante",
                "api",
                "36.43",
                "302.0",
                "F",
                "1499.97",
                "psig",
                "60F",
                "98.65",
                "568.33",
                "medidor",
                "928.381502424912",
                917.103113370660,
                Some(999.6),
            ),
            (
                "6.3 ej12 densidad",
                "crudo",
                "api",
                "-9.1",
                "89.08",
                "F",
                "0.43",
                "psig",
                "60F",
                "97.06",
                "27.75",
                "densidad",
                "1000.0",
                992.655673734276,
                Some(1001.96012648983),
            ),
            (
                "6.3 ej12 medidor",
                "crudo",
                "api",
                "-9.1",
                "89.08",
                "F",
                "0.43",
                "psig",
                "60F",
                "97.06",
                "27.75",
                "medidor",
                "1001.96012648983",
                992.655673734276,
                Some(1000.0),
            ),
            (
                "6.3 ej13 densidad",
                "crudo",
                "api",
                "105.3",
                "87.9",
                "F",
                "172.34",
                "psig",
                "60F",
                "237.8",
                "0.0",
                "densidad",
                "1000.0",
                977.659505441647,
                Some(1175.02276434999),
            ),
            (
                "6.3 ej13 medidor",
                "crudo",
                "api",
                "105.3",
                "87.9",
                "F",
                "172.34",
                "psig",
                "60F",
                "237.8",
                "0.0",
                "medidor",
                "1175.02276434999",
                977.659505441647,
                Some(1000.0),
            ),
            (
                "6.3 ej18 densidad",
                "lubricante",
                "api",
                "-14.15",
                "-57.95",
                "F",
                "233.7",
                "psig",
                "60F",
                "60.0",
                "245.66",
                "densidad",
                "1000.0",
                1035.49894579718,
                Some(1034.80349068147),
            ),
            (
                "6.3 ej18 medidor",
                "lubricante",
                "api",
                "-14.15",
                "-57.95",
                "F",
                "233.7",
                "psig",
                "60F",
                "60.0",
                "245.66",
                "medidor",
                "1034.80349068147",
                1035.49894579718,
                Some(1000.0),
            ),
            (
                "7.3 ej1 densidad",
                "crudo",
                "kgm3",
                "823.687",
                "26.82",
                "C",
                "-5.0",
                "kpa",
                "15C",
                "90.0",
                "0.0",
                "densidad",
                "1247.65",
                1234.53727908176,
                Some(1324.08293887418),
            ),
            (
                "7.3 ej1 medidor",
                "crudo",
                "kgm3",
                "823.687",
                "26.82",
                "C",
                "-5.0",
                "kpa",
                "15C",
                "90.0",
                "0.0",
                "medidor",
                "1324.08293887418",
                1234.53727908176,
                Some(1247.65),
            ),
            (
                "7.3 ej2 densidad",
                "crudo",
                "kgm3",
                "758.7",
                "-40.0",
                "C",
                "2.15",
                "bar",
                "15C",
                "90.0",
                "24.35",
                "densidad",
                "1000.0",
                1065.25481274655,
                Some(1167.51092161033),
            ),
            (
                "7.3 ej2 medidor",
                "crudo",
                "kgm3",
                "758.7",
                "-40.0",
                "C",
                "2.15",
                "bar",
                "15C",
                "90.0",
                "24.35",
                "medidor",
                "1167.51092161033",
                1065.25481274655,
                Some(1000.0),
            ),
            (
                "7.3 ej3 densidad",
                "crudo",
                "kgm3",
                "823.687",
                "26.82",
                "C",
                "-5.0",
                "kpa",
                "20C",
                "68.45",
                "0.0",
                "densidad",
                "243.85",
                242.362757386791,
                Some(253.449951373001),
            ),
            (
                "7.3 ej3 medidor",
                "crudo",
                "kgm3",
                "823.687",
                "26.82",
                "C",
                "-5.0",
                "kpa",
                "20C",
                "68.45",
                "0.0",
                "medidor",
                "253.449951373001",
                242.362757386791,
                Some(243.85),
            ),
            (
                "7.3 ej4 densidad",
                "producto",
                "kgm3",
                "817.55",
                "22.25",
                "C",
                "2585.0",
                "kpa",
                "15C",
                "102.35",
                "3505.0",
                "densidad",
                "9987.5",
                9944.84454329600,
                Some(10740.1454288640),
            ),
            (
                "7.3 ej4 medidor",
                "producto",
                "kgm3",
                "817.55",
                "22.25",
                "C",
                "2585.0",
                "kpa",
                "15C",
                "102.35",
                "3505.0",
                "medidor",
                "10740.1454288640",
                9944.84454329600,
                Some(9987.5),
            ),
            (
                "7.3 ej5 densidad",
                "producto",
                "kgm3",
                "799.0",
                "1.85",
                "C",
                "1835.0",
                "kpa",
                "20C",
                "45.95",
                "10342.0",
                "densidad",
                "15.85",
                16.150478106258,
                Some(16.378581579726),
            ),
            (
                "7.3 ej5 medidor",
                "producto",
                "kgm3",
                "799.0",
                "1.85",
                "C",
                "1835.0",
                "kpa",
                "20C",
                "45.95",
                "10342.0",
                "medidor",
                "16.378581579726",
                16.150478106258,
                Some(15.85),
            ),
            (
                "7.3 ej6 densidad",
                "producto",
                "kgm3",
                "779.6",
                "5.45",
                "C",
                "1708.0",
                "kpa",
                "15C",
                "-44.95",
                "348.0",
                "densidad",
                "201.5",
                204.025679340181,
                Some(191.073619112863),
            ),
            (
                "7.3 ej6 medidor",
                "producto",
                "kgm3",
                "779.6",
                "5.45",
                "C",
                "1708.0",
                "kpa",
                "15C",
                "-44.95",
                "348.0",
                "medidor",
                "191.073619112863",
                204.025679340181,
                Some(201.5),
            ),
            (
                "7.3 ej8 densidad",
                "lubricante",
                "kgm3",
                "1204.65",
                "-49.95",
                "C",
                "31.1",
                "bar",
                "15C",
                "67.65",
                "13.65",
                "densidad",
                "200.04",
                207.178930937679,
                Some(213.151916988322),
            ),
            (
                "7.3 ej8 medidor",
                "lubricante",
                "kgm3",
                "1204.65",
                "-49.95",
                "C",
                "31.1",
                "bar",
                "15C",
                "67.65",
                "13.65",
                "medidor",
                "213.151916988322",
                207.178930937679,
                Some(200.04),
            ),
        ];
        for &(ex, g, kind, value, t, tu, p, pu, base, mt, mp, at, v, vb, other) in cases {
            let f = LineForm {
                kind: kind.into(),
                value: value.into(),
                t: t.into(),
                t_unit: tu.into(),
                p: p.into(),
                p_unit: pu.into(),
                group: g.into(),
                base: base.into(),
                mt: mt.into(),
                mp: mp.into(),
                vol: v.into(),
                vol_at: at.into(),
            };
            let r = f.compute().unwrap();
            let vols = f.volumes(&r).unwrap().unwrap();
            near(&format!("{ex} V base"), vols.at_base, vb);
            match (other, vols.other) {
                (Some(w), Some(g)) => near(&format!("{ex} V otra condición"), g, w),
                (None, None) => {}
                (w, g) => panic!("{ex}: otra condición {g:?}, se esperaba {w:?}"),
            }
        }
    }

    #[test]
    fn volume_errors() {
        let f = VcfForm {
            linked: false,
            value: "865.2".into(),
            vol: "-1".into(),
            ..VcfForm::default()
        };
        let r = f.compute(None).unwrap();
        assert_eq!(f.volume(&r.vcf), Some(Err(FormError::NegativeVolume)));
        let f = VcfForm {
            vol: "abc".into(),
            ..f
        };
        assert!(matches!(
            f.volume(&r.vcf),
            Some(Err(FormError::NotANumber(_)))
        ));
        let f = VcfForm {
            vol: "  ".into(),
            ..f
        };
        assert_eq!(f.volume(&r.vcf), None);
        let f = VcfForm {
            vol: "0".into(),
            ..f
        };
        assert_eq!(f.volume(&r.vcf), Some(Ok(0.0)));
        // Sin medidor, "en el medidor" no aplica: el volumen es el de la densidad.
        let l = LineForm {
            value: "823.7".into(),
            t: "26.8".into(),
            p: "-5".into(),
            vol: "1000".into(),
            vol_at: "medidor".into(),
            ..LineForm::default()
        };
        let r = l.compute().unwrap();
        let v = l.volumes(&r).unwrap().unwrap();
        assert!(!v.at_meter && v.other.is_none());
        near("7.2 ej2 V15", v.at_base, 989.507855127724);
    }

    #[test]
    fn volume_link_params() {
        let d = vcf_from_query("?d15=865.2&t=40&ut=C&v=1000");
        assert!(d.problems.is_empty());
        assert_eq!(d.form.vol, "1000");
        let d =
            line_from_query("?valor=758.7&t=-40&p=2.15&up=bar&tm=90&pm=24.35&v=1167.5&ven=medidor");
        assert!(d.problems.is_empty());
        assert_eq!(
            (d.form.vol.as_str(), d.form.vol_at.as_str()),
            ("1167.5", "medidor")
        );
        assert_eq!(
            line_from_query("?valor=1&t=1&ven=tanque").problems,
            vec!["ven"]
        );
    }

    #[test]
    fn parses_comma_and_dot() {
        assert_eq!(parse_num("33,2"), Some(33.2));
        assert_eq!(parse_num(" 33.2 "), Some(33.2));
        assert_eq!(parse_num(""), None);
        assert_eq!(parse_num("abc"), None);
        // Números que no son una medida: darían infinito o NaN en las cuentas.
        for huge in ["1e300", "-1e14", "1e-300", "inf", "NaN"] {
            assert_eq!(parse_num(huge), None, "{huge}");
        }
        assert_eq!(parse_num("206800000000"), Some(2.068e11));
        assert_eq!(parse_num("0"), Some(0.0));
        // Cantidades: «435,218» o «10.000» pueden ser miles; se leen como decimal y la
        // pantalla dice al lado cómo se leyeron.
        for amb in ["435,218", "10.000", "1,234", "-10,000"] {
            assert!(ambiguous_thousands(amb), "{amb}");
        }
        for ok in [
            "0,125",
            "435218",
            "435,2180",
            "435218,32",
            "1234,567",
            "33,2",
            "1,5",
            "1.000.000",
        ] {
            assert!(!ambiguous_thousands(ok), "{ok}");
        }
        assert_eq!(
            crate::i18n::qty_hint(crate::i18n::Lang::Es, "435218,32"),
            None
        );
        let many = crate::i18n::qty_hint_any(crate::i18n::Lang::Es, "100 0,1\n100.000 0,15");
        assert!(many.unwrap().starts_with("«100.000»: Se lee como 100"));
        assert_eq!(
            crate::i18n::qty_hint_any(crate::i18n::Lang::Es, "100 0,1; 120 0,15"),
            None
        );
        assert_eq!(
            crate::i18n::qty_hint(crate::i18n::Lang::Es, "435,218").unwrap(),
            "Se lee como 435,218, con decimales. Si son miles, escríbelo sin separador."
        );
        assert!(
            crate::i18n::qty_hint(crate::i18n::Lang::En, "10,000")
                .unwrap()
                .starts_with("Read as 10, with")
        );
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
        // Texto que no es número: no se dice que falta, sino que no se entiende.
        let f = ObservedForm {
            value: "abc".into(),
            ..ObservedForm::default()
        };
        assert_eq!(
            f.compute().unwrap_err(),
            FormError::NotANumber("abc".into())
        );
        assert_eq!(
            invalid_field(&f.compute().unwrap_err(), &[("value", "abc"), ("t", "77")]),
            Some("value")
        );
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
        f.unlink(Some(&from), crate::i18n::Lang::En);
        assert_eq!(
            (f.kind.as_str(), f.value.as_str(), f.linked),
            ("api", "32.0", false)
        );
        // En español queda con coma, como se veía en pantalla.
        let mut es = VcfForm::default();
        es.unlink(Some(&from), crate::i18n::Lang::Es);
        assert_eq!(es.value, "32,0");
        assert_eq!(
            es.compute(None).unwrap().rho60,
            f.compute(None).unwrap().rho60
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
        // El inicio tiene su clave, pero no es una calculadora (no lleva pestaña ni tarjeta).
        assert_eq!(Screen::from_key("inicio"), Some(Screen::Home));
        assert_eq!(
            screen_from_query("?pantalla=inicio"),
            Ok(Some(Screen::Home))
        );
        assert!(!Screen::ALL.contains(&Screen::Home));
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
        // Sin temperatura ni presión del medidor no hay condición del medidor.
        let mut f = d.form.clone();
        f.mt.clear();
        f.mp.clear();
        assert!(f.compute().unwrap().meter.is_none());
        // Con presión del medidor y sin su temperatura: se pide la temperatura, no se ignora.
        f.mp = "24,35".into();
        assert_eq!(f.compute().unwrap_err(), FormError::MissingMeterTemp);
        assert_eq!(invalid_field(&FormError::MissingMeterTemp, &[]), Some("mt"));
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
        // Sin `ut`: la unidad de la base de la densidad, igual que en Gravedad API.
        assert_eq!(vcf_from_query("?pantalla=vcf&api=32&t=95").form.t_unit, "F");
        assert_eq!(
            vcf_from_query("?pantalla=vcf&d15=865.2&t=40").form.t_unit,
            "C"
        );
        assert_eq!(
            from_query("?tipo=d15&valor=858.3&t=25")
                .unwrap()
                .form
                .t_unit,
            "C"
        );
        assert_eq!(
            from_query("?tipo=api&valor=33.2&t=77").unwrap().form.t_unit,
            "F"
        );
        let bad = vcf_from_query("?pantalla=vcf&d15=865&api=32&t=x");
        assert_eq!(bad.problems, vec!["t", "api, dr, d60, d15, d20"]);
        assert!(bad.form.value.is_empty());
        // Sin densidad en el enlace y con un dato malo tampoco toma la de Gravedad API.
        let bad = vcf_from_query("?pantalla=vcf&t=abc&p=500&up=kpa");
        assert_eq!(bad.problems, vec!["t"]);
        assert!(!bad.form.linked && bad.form.value.is_empty());
    }

    /// La base del volumen sigue a la densidad (tabla exacta: 6, 24, 54 o 60), salvo que se
    /// elija a mano o venga en el enlace.
    #[test]
    fn volume_base_follows_the_density() {
        let g = Group::Crude;
        for (kind, base, table) in [
            ("api", "60F", Some("6A")),
            ("dr", "60F", Some("24A")),
            ("d60", "60F", None),
            ("d15", "15C", Some("54A")),
            ("d20", "20C", Some("60A")),
        ] {
            let f = VcfForm {
                linked: false,
                kind: kind.into(),
                ..VcfForm::default()
            }
            .effective(None);
            assert_eq!(f.base, base, "{kind}");
            assert_eq!(
                table_vcf(kind, base_from_key(&f.base), g).as_deref(),
                table,
                "{kind}"
            );
        }
        // Elegida a mano: se respeta (°API llevado a 15 °C no tiene tabla).
        let f = VcfForm {
            linked: false,
            kind: "api".into(),
            base: "15C".into(),
            base_manual: true,
            ..VcfForm::default()
        }
        .effective(None);
        assert_eq!(f.base, "15C");
        // Enlazada al resultado de Gravedad API: sigue a la escala de la lectura (°API).
        let r = ObservedForm::default().compute().unwrap();
        let fr = FromResult {
            reading: ReadingKind::Api,
            r,
            group: g,
        };
        let f = VcfForm::default().effective(Some(&fr));
        assert_eq!(f.base, "60F");
        assert!(f.compute(Some(&fr)).unwrap().vcf.ctpl_rounded > 0.0);
        // Un enlace con base la deja fija; sin base, sigue a la densidad.
        let d = vcf_from_query("?pantalla=vcf&api=32&t=90&ut=F&base=15C");
        assert_eq!(d.form.effective(None).base, "15C");
        let d = vcf_from_query("?pantalla=vcf&api=32&t=90&ut=F");
        assert_eq!(d.form.effective(None).base, "60F");
        let d = vcf_from_query("?pantalla=vcf&d20=865&t=30&ut=C");
        assert_eq!(d.form.effective(None).base, "20C");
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
