//! Pantalla 7, Medidor: tiquete de medición con API MPMS 12.2 (2021), método discreto, y la
//! repetibilidad de una prueba de medidor por rango fijo (§12.3).

use crate::conv::Row;
use crate::form::{group_from_key, parse_num, url_decode};
use crate::i18n::{self, Lang, n};
use crate::steps::Step;
use api_core::PressureUnit;
use api_core::calculator::BaseKind;
use api_core::d1298::Base;
use api_core::mpms11_1::Group;
use api_core::mpms11_5::round_half_up;
use api_core::mpms12_2::{self as m12, Repeatability, TicketDensity, TicketInput, TicketResult};

/// Lo escrito en la pantalla.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MeterForm {
    /// `60F`, `15C` o `20C`.
    pub base: String,
    /// `iv` (volumen indicado escrito) o `lecturas` (apertura y cierre del medidor).
    pub iv_mode: String,
    pub iv: String,
    pub mro: String,
    pub mrc: String,
    pub mf: String,
    /// Densidad y su unidad: `api` o `dr` con 60 °F, `d15` o `d20` con base métrica, u `obs`
    /// (densidad observada en kg/m³ a su temperatura y presión).
    pub d: String,
    pub d_unit: String,
    pub d_t: String,
    pub d_p: String,
    /// `crudo`, `producto` o `lubricante`.
    pub group: String,
    /// Temperatura y presión promedio ponderadas por flujo en el medidor.
    pub t: String,
    pub p: String,
    /// `psi`, `kpa` o `bar`.
    pub p_unit: String,
    pub sw: String,
    /// Corridas de la prueba, separadas por espacios o punto y coma.
    pub runs: String,
    /// `imf` (factores intermedios) o `pulsos` (método de datos promedio).
    pub runs_kind: String,
}

impl Default for MeterForm {
    fn default() -> Self {
        Self {
            base: "60F".into(),
            iv_mode: "iv".into(),
            iv: String::new(),
            mro: String::new(),
            mrc: String::new(),
            mf: String::new(),
            d: String::new(),
            d_unit: "api".into(),
            d_t: String::new(),
            d_p: String::new(),
            group: "crudo".into(),
            t: String::new(),
            p: String::new(),
            p_unit: "psi".into(),
            sw: String::new(),
            runs: String::new(),
            runs_kind: "imf".into(),
        }
    }
}

/// Por qué no hay resultado todavía.
#[derive(Debug, Clone, PartialEq)]
pub enum MeterProblem {
    Missing(&'static str),
    NotANumber(String),
    /// La norma no define el caso (densidad fuera del grupo, temperatura fuera de rango…), con
    /// el límite que se pasó y su sección.
    Invalid(api_core::OutOfRange),
    /// Volumen negativo, cierre menor que la apertura, MF de 0 o menos, S&W de 100 % o más.
    BadValues,
}

pub fn base_from_key(k: &str) -> Base {
    match k {
        "15C" => Base::C15,
        "20C" => Base::C20,
        _ => Base::F60,
    }
}

/// Unidades de densidad que acepta cada base: la base misma u observada.
pub fn density_units(base: Base) -> &'static [&'static str] {
    match base {
        Base::F60 => &["api", "dr", "obs"],
        Base::C15 => &["d15", "obs"],
        Base::C20 => &["d20", "obs"],
    }
}

pub fn vol_unit(base: Base) -> &'static str {
    match base {
        Base::F60 => "bbl",
        _ => "m³",
    }
}

pub fn temp_unit(base: Base) -> &'static str {
    match base {
        Base::F60 => "°F",
        _ => "°C",
    }
}

pub fn p_unit_from_key(k: &str) -> PressureUnit {
    match k {
        "kpa" => PressureUnit::Kpa,
        "bar" => PressureUnit::Bar,
        _ => PressureUnit::Psig,
    }
}

pub fn p_label(k: &str) -> &'static str {
    match k {
        "kpa" => "kPa",
        "bar" => "bar",
        _ => "psig",
    }
}

/// Las corridas escritas: números separados por espacios, punto y coma o saltos de línea.
pub fn parse_runs(s: &str) -> Result<Vec<f64>, String> {
    s.split(|c: char| c.is_whitespace() || c == ';')
        .filter(|x| !x.is_empty())
        .map(|x| parse_num(x).ok_or_else(|| x.to_string()))
        .collect()
}

impl MeterForm {
    pub fn base(&self) -> Base {
        base_from_key(&self.base)
    }

    pub fn density_unit(&self) -> &'static str {
        let units = density_units(self.base());
        units
            .iter()
            .copied()
            .find(|u| *u == self.d_unit)
            .unwrap_or(units[0])
    }

    pub fn group(&self) -> Group {
        group_from_key(&self.group)
    }

    pub fn uses_readings(&self) -> bool {
        self.iv_mode == "lecturas"
    }

    pub fn observed(&self) -> bool {
        self.density_unit() == "obs"
    }

    /// Los datos obligatorios del tiquete están vacíos.
    pub fn is_empty(&self) -> bool {
        let vol = if self.uses_readings() {
            self.mrc.trim().is_empty()
        } else {
            self.iv.trim().is_empty()
        };
        vol && self.d.trim().is_empty() && self.t.trim().is_empty()
    }

    /// Volumen indicado: el escrito o MRc − MRo (Ec. 10).
    pub fn indicated(&self) -> Result<f64, MeterProblem> {
        if self.uses_readings() {
            let o = num(&self.mro, "mro", true)?.unwrap_or(0.0);
            let c = num(&self.mrc, "mrc", true)?.unwrap_or(0.0);
            if c < o {
                return Err(MeterProblem::BadValues);
            }
            Ok(c - o)
        } else {
            Ok(num(&self.iv, "iv", true)?.unwrap_or(0.0))
        }
    }

    pub fn compute(&self) -> Result<TicketResult, MeterProblem> {
        let iv = self.indicated()?;
        let mf = num(&self.mf, "mf", false)?.unwrap_or(1.0);
        let d = num(&self.d, "d", true)?.unwrap_or(0.0);
        let t = num(&self.t, "t", true)?.unwrap_or(0.0);
        let p = num(&self.p, "p", false)?.unwrap_or(0.0);
        let sw = num(&self.sw, "sw", false)?.unwrap_or(0.0);
        let density = match self.density_unit() {
            "obs" => TicketDensity::Observed {
                value: d,
                t: num(&self.d_t, "d_t", true)?.unwrap_or(0.0),
                p: num(&self.d_p, "d_p", false)?.unwrap_or(0.0),
            },
            k => TicketDensity::Base {
                kind: match k {
                    "dr" => BaseKind::Rd60,
                    "d15" => BaseKind::D15,
                    "d20" => BaseKind::D20,
                    _ => BaseKind::Api60,
                },
                value: d,
            },
        };
        if iv < 0.0 || mf <= 0.0 || !(0.0..100.0).contains(&sw) {
            return Err(MeterProblem::BadValues);
        }
        m12::ticket(&TicketInput {
            base: self.base(),
            iv,
            mf,
            density,
            group: self.group(),
            t,
            p,
            p_unit: p_unit_from_key(&self.p_unit),
            sw_percent: sw,
        })
        .map_err(MeterProblem::Invalid)
    }

    /// Repetibilidad de las corridas escritas (`None` sin corridas).
    pub fn repeatability(&self) -> Option<Result<Repeatability, MeterProblem>> {
        if self.runs.trim().is_empty() {
            return None;
        }
        Some(match parse_runs(&self.runs) {
            Err(s) => Err(MeterProblem::NotANumber(s)),
            Ok(v) if v.len() < 2 => Err(MeterProblem::Missing("runs")),
            Ok(v) => m12::repeatability(&v).map_err(|_| MeterProblem::BadValues),
        })
    }
}

fn num(s: &str, key: &'static str, required: bool) -> Result<Option<f64>, MeterProblem> {
    if s.trim().is_empty() {
        return if required {
            Err(MeterProblem::Missing(key))
        } else {
            Ok(None)
        };
    }
    parse_num(s)
        .map(Some)
        .ok_or_else(|| MeterProblem::NotANumber(s.trim().to_string()))
}

fn fixed(lang: Lang, unit: &str, x: f64, dec: usize, raw: f64, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{x:.dec$}")),
        raw: n(lang, format!("{raw:.raw_dec$}")),
    }
}

fn vol_dec(base: Base) -> usize {
    match base {
        Base::F60 => 2,
        _ => 3,
    }
}

/// Factores del tiquete: CTL y CPL a 6 decimales, MF a 4 y CSW a 5 (Tabla 7).
pub fn factor_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let mf_raw = parse_num(&f.mf).unwrap_or(1.0);
    vec![
        fixed(lang, "CTL", r.ctl, 6, r.ctl_raw, 9),
        fixed(lang, "CPL", r.cpl, 6, r.cpl_raw, 9),
        fixed(lang, "MF", r.mf, 4, mf_raw, 6),
        fixed(
            lang,
            "CSW",
            r.csw,
            5,
            m12::csw(parse_num(&f.sw).unwrap_or(0.0)),
            7,
        ),
    ]
}

/// Volúmenes del tiquete (Tabla 8): bbl a 0,01 y m³ a 0,001. Cada uno se redondea antes del
/// siguiente (método discreto); el valor «en la cadena» es el producto sin redondear.
pub fn volume_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let base = f.base();
    let u = vol_unit(base);
    let d = vol_dec(base);
    let v = |name: &str, x: f64, raw: f64| fixed(lang, &format!("{name} ({u})"), x, d, raw, 6);
    vec![
        v("IV", r.iv, f.indicated().unwrap_or(r.iv)),
        v("GV", r.gv, r.iv * r.mf),
        v("ISV", r.isv, r.iv * r.ctl * r.cpl),
        v("GSV", r.gsv, r.iv * r.mf * r.ctl * r.cpl),
        v("NSV", r.nsv, r.gsv * r.csw),
        v("SWV", r.swv, r.gsv - r.nsv),
    ]
}

/// Densidad base ponderada (sin redondear, se reporta a 0,001 kg/m³) y la de precio.
pub fn density_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let bl = base.label();
    let mut rows = vec![fixed(
        lang,
        &format!("RHObWA (kg/m³ @ {bl})"),
        round_half_up(r.rho_base, 0.001),
        3,
        r.rho_base,
        6,
    )];
    match base {
        Base::F60 => rows.push(fixed(
            lang,
            &format!("{} (°API @ 60 °F)", c.price),
            r.price_density,
            1,
            api_core::mpms11_1::kgm3_to_api(r.rho_base),
            6,
        )),
        _ => rows.push(fixed(
            lang,
            &format!("{} (kg/m³ @ {bl})", c.price),
            r.price_density,
            1,
            r.rho_base,
            6,
        )),
    }
    rows
}

/// Repetibilidad: rango en % (a 3 decimales) y, con IMF, el MF promedio a 4 decimales.
pub fn repeat_rows(lang: Lang, f: &MeterForm, r: &Repeatability) -> Vec<Row> {
    let c = texts(lang);
    let dec = if f.runs_kind == "pulsos" { 0 } else { 5 };
    let mut rows = vec![
        fixed(lang, c.runs_count, r.runs as f64, 0, r.runs as f64, 0),
        fixed(lang, c.max, r.max, dec, r.max, 6),
        fixed(lang, c.min, r.min, dec, r.min, 6),
        fixed(
            lang,
            "R (%)",
            round_half_up(r.range_percent, 0.001),
            3,
            r.range_percent,
            6,
        ),
    ];
    if f.runs_kind != "pulsos" {
        rows.push(fixed(
            lang,
            c.mf_mean,
            round_half_up(r.mean, 1e-4),
            4,
            r.mean,
            7,
        ));
    }
    rows
}

/// Con 5 corridas, el rango de ejemplo de §12.3 es 0,05 %. Para otro número de corridas la
/// norma remite a la Tabla A.3 de MPMS 13.2, que no está en la app.
pub fn five_runs_ok(r: &Repeatability) -> Option<bool> {
    (r.runs == 5).then(|| round_half_up(r.range_percent, 0.001) <= 0.05)
}

/// Pasos del cálculo del tiquete.
pub fn meter_steps(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Step> {
    let c = texts(lang);
    let base = f.base();
    let tu = temp_unit(base);
    let vu = vol_unit(base);
    let pl = p_label(&f.p_unit);
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let txt = |s: &str| {
        if s.trim().is_empty() {
            "0".to_string()
        } else {
            n(lang, s.trim())
        }
    };
    let step =
        |what: &str, section: &str, data: String, value: f64, digits: usize, unit: &str| Step {
            what: what.to_string(),
            section: section.to_string(),
            data,
            value,
            digits,
            unit: unit.to_string(),
        };
    let vd = vol_dec(base);
    let mut s = Vec::new();
    if f.uses_readings() {
        s.push(step(
            c.st_iv,
            "MPMS 12.2 Ec. 10 (§10.2)",
            format!("MRc = {} {vu}; MRo = {} {vu}", txt(&f.mrc), txt(&f.mro)),
            r.iv,
            vd,
            vu,
        ));
    }
    let bl = base.label();
    if f.observed() {
        s.push(step(
            c.st_rhob,
            "MPMS 12.2 §9.2.1; MPMS 11.1",
            format!(
                "{} = {} kg/m³; t = {} {tu}; P = {} {pl}",
                c.d_obs_short,
                txt(&f.d),
                txt(&f.d_t),
                txt(&f.d_p)
            ),
            r.rho_base,
            6,
            &format!("kg/m³ @ {bl}"),
        ));
    }
    let tp = format!("t = {} {tu}; P = {} {pl}", txt(&f.t), txt(&f.p));
    s.push(step(
        c.st_ctl,
        "MPMS 12.2 §9.2.2 y Tabla 7; MPMS 11.1",
        tp.clone(),
        r.ctl,
        6,
        "",
    ));
    s.push(step(
        c.st_cpl,
        "MPMS 12.2 §9.2.3 y Tabla 7; MPMS 11.1",
        tp,
        r.cpl,
        6,
        "",
    ));
    s.push(step(
        c.st_gsv,
        "MPMS 12.2 Ec. 13 (§10.5) y Tabla 8",
        format!(
            "IV = {} {vu}; MF = {}; CTL = {}; CPL = {}",
            num(r.iv, vd),
            num(r.mf, 4),
            num(r.ctl, 6),
            num(r.cpl, 6)
        ),
        r.gsv,
        vd,
        vu,
    ));
    s.push(step(
        c.st_csw,
        "MPMS 12.2 Ec. 3 y Tabla 7",
        format!("S&W = {} %", txt(&f.sw)),
        r.csw,
        5,
        "",
    ));
    s.push(step(
        c.st_nsv,
        "MPMS 12.2 Ec. 17 (§10.6)",
        format!("GSV = {} {vu}; CSW = {}", num(r.gsv, vd), num(r.csw, 5)),
        r.nsv,
        vd,
        vu,
    ));
    s.push(step(
        c.st_swv,
        "MPMS 12.2 Ec. 18 (§10.7)",
        format!("GSV − NSV = {} − {}", num(r.gsv, vd), num(r.nsv, vd)),
        r.swv,
        vd,
        vu,
    ));
    s
}

/// Datos escritos, para el encabezado del texto que se copia.
pub fn meter_inputs(lang: Lang, f: &MeterForm) -> Vec<(String, String)> {
    let c = texts(lang);
    let base = f.base();
    let vu = vol_unit(base);
    let tu = temp_unit(base);
    let pl = p_label(&f.p_unit);
    let mut v = vec![(c.base.to_string(), base.label().to_string())];
    if f.uses_readings() {
        v.push(("MRo".into(), format!("{} {vu}", n(lang, f.mro.trim()))));
        v.push(("MRc".into(), format!("{} {vu}", n(lang, f.mrc.trim()))));
    } else {
        v.push(("IV".into(), format!("{} {vu}", n(lang, f.iv.trim()))));
    }
    v.push(("MF".into(), n(lang, f.mf.trim())));
    v.push((
        c.density.to_string(),
        format!(
            "{} {}",
            n(lang, f.d.trim()),
            density_label(lang, f.density_unit(), base)
        ),
    ));
    if f.observed() {
        v.push((
            c.d_t.to_string(),
            format!(
                "{} {tu}; {} {pl}",
                n(lang, f.d_t.trim()),
                n(lang, f.d_p.trim())
            ),
        ));
    }
    v.push((
        c.group.to_string(),
        i18n::group_label(lang, f.group()).to_string(),
    ));
    v.push((
        c.t_short.to_string(),
        format!("{} {tu}", n(lang, f.t.trim())),
    ));
    v.push((
        c.p_short.to_string(),
        format!("{} {pl}", n(lang, f.p.trim())),
    ));
    v.push(("S&W".into(), format!("{} %", n(lang, f.sw.trim()))));
    v
}

pub fn density_label(lang: Lang, k: &str, base: Base) -> String {
    match k {
        "dr" => format!("{} 60/60 °F", lang.tr().rd),
        "d15" => "kg/m³ @ 15 °C".into(),
        "d20" => "kg/m³ @ 20 °C".into(),
        "obs" => format!("{} (kg/m³)", texts(lang).d_obs_option),
        _ => {
            let _ = base;
            "°API @ 60 °F".into()
        }
    }
}

/// Textos de la pantalla.
pub struct MeterTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub cite: &'static str,
    pub base: &'static str,
    pub group: &'static str,
    pub volume_head: &'static str,
    pub iv_mode: &'static str,
    pub iv_direct: &'static str,
    pub iv_readings: &'static str,
    pub iv: &'static str,
    pub mro: &'static str,
    pub mrc: &'static str,
    pub mf: &'static str,
    pub mf_hint: &'static str,
    pub liquid_head: &'static str,
    pub density: &'static str,
    pub d_obs_option: &'static str,
    pub d_obs_short: &'static str,
    pub d_t: &'static str,
    pub d_p: &'static str,
    pub obs_hint: &'static str,
    pub t: &'static str,
    pub t_short: &'static str,
    pub p: &'static str,
    pub p_short: &'static str,
    pub avg_hint: &'static str,
    pub sw: &'static str,
    pub results: &'static str,
    pub empty: &'static str,
    pub factors_head: &'static str,
    pub volumes_head: &'static str,
    pub density_head: &'static str,
    pub price: &'static str,
    pub reported: &'static str,
    pub chain_note: &'static str,
    pub missing: &'static str,
    pub bad_values: &'static str,
    pub invalid: &'static str,
    pub steps_meta: &'static str,
    pub proving_head: &'static str,
    pub proving_hint: &'static str,
    pub runs_kind: &'static str,
    pub runs_imf: &'static str,
    pub runs_pulses: &'static str,
    pub runs: &'static str,
    pub runs_count: &'static str,
    pub max: &'static str,
    pub min: &'static str,
    pub mf_mean: &'static str,
    pub five_ok: &'static str,
    pub five_bad: &'static str,
    pub other_runs: &'static str,
    pub cite_proving: &'static str,
    pub st_iv: &'static str,
    pub st_rhob: &'static str,
    pub st_ctl: &'static str,
    pub st_cpl: &'static str,
    pub st_gsv: &'static str,
    pub st_csw: &'static str,
    pub st_nsv: &'static str,
    pub st_swv: &'static str,
}

pub fn texts(lang: Lang) -> &'static MeterTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

pub fn missing_name(lang: Lang, key: &str) -> &'static str {
    let c = texts(lang);
    match key {
        "iv" => "IV",
        "mro" => c.mro,
        "mrc" => c.mrc,
        "d" => c.density,
        "d_t" => c.d_t,
        "runs" => c.runs,
        _ => c.t,
    }
}

static ES: MeterTexts = MeterTexts {
    title: "Tiquete de medidor",
    hint: "Lleva el volumen indicado por un medidor al volumen bruto y neto a la base, con el método discreto: un solo cálculo con los promedios del tiquete.",
    cite: "API MPMS 12.2 (2021), método discreto, con el CTL y el CPL de API MPMS 11.1-2004.",
    base: "Base",
    group: "Grupo de producto",
    volume_head: "Medidor",
    iv_mode: "Volumen indicado",
    iv_direct: "Escribir el IV",
    iv_readings: "Lecturas de apertura y cierre",
    iv: "Volumen indicado (IV)",
    mro: "Lectura de apertura (MRo)",
    mrc: "Lectura de cierre (MRc)",
    mf: "Factor del medidor (MF, opcional)",
    mf_hint: "Vacío: 1,0000, para cuando el factor K ya corrige el medidor (§9.6.3).",
    liquid_head: "Líquido",
    density: "Densidad",
    d_obs_option: "Observada",
    d_obs_short: "Densidad observada",
    d_t: "Temperatura de la densidad",
    d_p: "Presión de la densidad (opcional)",
    obs_hint: "La de un densímetro, o la de un hidrómetro ya corregida por el vidrio en Gravedad API (§9.2.1). Se lleva a la base con MPMS 11.1.",
    t: "Temperatura promedio en el medidor",
    t_short: "Temperatura",
    p: "Presión promedio en el medidor (opcional)",
    p_short: "Presión",
    avg_hint: "Promedios ponderados por flujo del tiquete, no por tiempo (§6.3).",
    sw: "Sedimentos y agua, % (opcional)",
    results: "Resultado",
    empty: "Escribe el volumen indicado, la densidad y la temperatura.",
    factors_head: "Factores",
    volumes_head: "Volúmenes",
    density_head: "Densidad",
    price: "Densidad de precio",
    reported: "Reportado",
    chain_note: "Cada factor entra redondeado (Tabla 7) y cada volumen se redondea antes del siguiente (Tabla 8), como en el ejemplo D.1. La segunda columna es el valor sin redondear.",
    missing: "Falta",
    bad_values: "Revisa los datos: el IV no puede ser negativo, el cierre debe ser mayor que la apertura, el MF mayor que 0 y el S&W menor de 100 %.",
    invalid: "La norma no define este caso: revisa la densidad, el grupo y la temperatura.",
    steps_meta: "Del volumen indicado al NSV",
    proving_head: "Prueba del medidor: repetibilidad",
    proving_hint: "Escribe las corridas separadas por espacios o punto y coma. R = (máx − mín) / mín × 100 (§12.3).",
    runs_kind: "Qué se escribe",
    runs_imf: "Factores intermedios (IMF)",
    runs_pulses: "Pulsos (datos promedio)",
    runs: "Corridas",
    runs_count: "Corridas",
    max: "Máximo",
    min: "Mínimo",
    mf_mean: "MF, promedio de los IMF",
    five_ok: "Con 5 corridas el rango queda dentro del 0,05 % del ejemplo de §12.3.",
    five_bad: "Con 5 corridas el rango pasa del 0,05 % del ejemplo de §12.3.",
    other_runs: "Para otro número de corridas, el rango permitido está en la Tabla A.3 de MPMS 13.2, que la app no trae.",
    cite_proving: "API MPMS 12.2 (2021) §12.2 y §12.3, Ec. 20 y 26 a 28.",
    st_iv: "Volumen indicado, cierre menos apertura",
    st_rhob: "Densidad a la base (RHObWA)",
    st_ctl: "CTL a 6 decimales",
    st_cpl: "CPL a 6 decimales",
    st_gsv: "Volumen bruto estándar (GSV)",
    st_csw: "Corrección por sedimentos y agua (CSW)",
    st_nsv: "Volumen neto estándar (NSV)",
    st_swv: "Volumen de sedimentos y agua (SWV)",
};

static EN: MeterTexts = MeterTexts {
    title: "Meter ticket",
    hint: "Takes a meter's indicated volume to gross and net standard volume, with the discrete method: a single calculation with the ticket averages.",
    cite: "API MPMS 12.2 (2021), discrete method, with the CTL and CPL from API MPMS 11.1-2004.",
    base: "Base",
    group: "Product group",
    volume_head: "Meter",
    iv_mode: "Indicated volume",
    iv_direct: "Type the IV",
    iv_readings: "Opening and closing readings",
    iv: "Indicated volume (IV)",
    mro: "Opening reading (MRo)",
    mrc: "Closing reading (MRc)",
    mf: "Meter factor (MF, optional)",
    mf_hint: "Empty: 1.0000, for when the K factor already corrects the meter (§9.6.3).",
    liquid_head: "Liquid",
    density: "Density",
    d_obs_option: "Observed",
    d_obs_short: "Observed density",
    d_t: "Density temperature",
    d_p: "Density pressure (optional)",
    obs_hint: "From a density meter, or a hydrometer reading already corrected for the glass in API gravity (§9.2.1). It is taken to base with MPMS 11.1.",
    t: "Average temperature at the meter",
    t_short: "Temperature",
    p: "Average pressure at the meter (optional)",
    p_short: "Pressure",
    avg_hint: "Flow-weighted ticket averages, not time-weighted (§6.3).",
    sw: "Sediment and water, % (optional)",
    results: "Result",
    empty: "Type the indicated volume, the density and the temperature.",
    factors_head: "Factors",
    volumes_head: "Volumes",
    density_head: "Density",
    price: "Price density",
    reported: "Reported",
    chain_note: "Each factor enters rounded (Table 7) and each volume is rounded before the next one (Table 8), as in example D.1. The second column is the unrounded value.",
    missing: "Missing",
    bad_values: "Check the data: the IV cannot be negative, the closing reading must exceed the opening one, the MF must be above 0 and S&W under 100 %.",
    invalid: "The standard does not define this case: check the density, the group and the temperature.",
    steps_meta: "From indicated volume to NSV",
    proving_head: "Meter proving: repeatability",
    proving_hint: "Type the runs separated by spaces or semicolons. R = (max − min) / min × 100 (§12.3).",
    runs_kind: "What is typed",
    runs_imf: "Intermediate meter factors (IMF)",
    runs_pulses: "Pulses (average data)",
    runs: "Runs",
    runs_count: "Runs",
    max: "Maximum",
    min: "Minimum",
    mf_mean: "MF, average of the IMFs",
    five_ok: "With 5 runs the range is within the 0.05 % of the §12.3 example.",
    five_bad: "With 5 runs the range exceeds the 0.05 % of the §12.3 example.",
    other_runs: "For another number of runs, the allowed range is in MPMS 13.2 Table A.3, which the app does not include.",
    cite_proving: "API MPMS 12.2 (2021) §12.2 and §12.3, Eq. 20 and 26 to 28.",
    st_iv: "Indicated volume, closing minus opening",
    st_rhob: "Density at base (RHObWA)",
    st_ctl: "CTL to 6 decimals",
    st_cpl: "CPL to 6 decimals",
    st_gsv: "Gross standard volume (GSV)",
    st_csw: "Sediment and water correction (CSW)",
    st_nsv: "Net standard volume (NSV)",
    st_swv: "Sediment and water volume (SWV)",
};

static PT: MeterTexts = MeterTexts {
    title: "Tíquete de medidor",
    hint: "Leva o volume indicado por um medidor ao volume bruto e líquido na base, com o método discreto: um só cálculo com as médias do tíquete.",
    cite: "API MPMS 12.2 (2021), método discreto, com o CTL e o CPL da API MPMS 11.1-2004.",
    base: "Base",
    group: "Grupo de produto",
    volume_head: "Medidor",
    iv_mode: "Volume indicado",
    iv_direct: "Escrever o IV",
    iv_readings: "Leituras de abertura e fechamento",
    iv: "Volume indicado (IV)",
    mro: "Leitura de abertura (MRo)",
    mrc: "Leitura de fechamento (MRc)",
    mf: "Fator do medidor (MF, opcional)",
    mf_hint: "Vazio: 1,0000, para quando o fator K já corrige o medidor (§9.6.3).",
    liquid_head: "Líquido",
    density: "Densidade",
    d_obs_option: "Observada",
    d_obs_short: "Densidade observada",
    d_t: "Temperatura da densidade",
    d_p: "Pressão da densidade (opcional)",
    obs_hint: "A de um densímetro digital, ou a de um densímetro de vidro já corrigida pelo vidro em Gravidade API (§9.2.1). Leva-se à base com a MPMS 11.1.",
    t: "Temperatura média no medidor",
    t_short: "Temperatura",
    p: "Pressão média no medidor (opcional)",
    p_short: "Pressão",
    avg_hint: "Médias do tíquete ponderadas pela vazão, não pelo tempo (§6.3).",
    sw: "Sedimentos e água, % (opcional)",
    results: "Resultado",
    empty: "Escreva o volume indicado, a densidade e a temperatura.",
    factors_head: "Fatores",
    volumes_head: "Volumes",
    density_head: "Densidade",
    price: "Densidade de preço",
    reported: "Reportado",
    chain_note: "Cada fator entra arredondado (Tabela 7) e cada volume é arredondado antes do seguinte (Tabela 8), como no exemplo D.1. A segunda coluna é o valor sem arredondar.",
    missing: "Falta",
    bad_values: "Revise os dados: o IV não pode ser negativo, o fechamento deve ser maior que a abertura, o MF maior que 0 e o S&W menor que 100 %.",
    invalid: "A norma não define este caso: revise a densidade, o grupo e a temperatura.",
    steps_meta: "Do volume indicado ao NSV",
    proving_head: "Prova do medidor: repetibilidade",
    proving_hint: "Escreva as corridas separadas por espaços ou ponto e vírgula. R = (máx − mín) / mín × 100 (§12.3).",
    runs_kind: "O que se escreve",
    runs_imf: "Fatores intermediários (IMF)",
    runs_pulses: "Pulsos (dados médios)",
    runs: "Corridas",
    runs_count: "Corridas",
    max: "Máximo",
    min: "Mínimo",
    mf_mean: "MF, média dos IMF",
    five_ok: "Com 5 corridas a faixa fica dentro dos 0,05 % do exemplo de §12.3.",
    five_bad: "Com 5 corridas a faixa passa dos 0,05 % do exemplo de §12.3.",
    other_runs: "Para outro número de corridas, a faixa permitida está na Tabela A.3 da MPMS 13.2, que o app não traz.",
    cite_proving: "API MPMS 12.2 (2021) §12.2 e §12.3, Eq. 20 e 26 a 28.",
    st_iv: "Volume indicado, fechamento menos abertura",
    st_rhob: "Densidade na base (RHObWA)",
    st_ctl: "CTL com 6 decimais",
    st_cpl: "CPL com 6 decimais",
    st_gsv: "Volume bruto padrão (GSV)",
    st_csw: "Correção de sedimentos e água (CSW)",
    st_nsv: "Volume líquido padrão (NSV)",
    st_swv: "Volume de sedimentos e água (SWV)",
};

/// Parámetros del enlace (`?pantalla=medidor&…`): `base` (`60F`, `15C`, `20C`), `iv` o `mro` y
/// `mrc` (lecturas), `mf`, `d`, `ud` (`api`, `dr`, `d15`, `d20`, `obs`), `td` y `pd` (de la
/// densidad observada), `grupo`, `t`, `p`, `up` (`psi`, `kpa`, `bar`), `sw`, `corridas` y
/// `tipo` (`imf`, `pulsos`). Un valor que no sirve se ignora y se reporta por su nombre.
pub const METER_LINK_PARAMS: [&str; 16] = [
    "base", "iv", "mro", "mrc", "mf", "d", "ud", "td", "pd", "grupo", "t", "p", "up", "sw",
    "corridas", "tipo",
];

pub fn meter_from_query(query: &str) -> (MeterForm, Vec<&'static str>) {
    let mut f = MeterForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = METER_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let choice: Option<&[&str]> = match name {
            "base" => Some(&["60F", "15C", "20C"]),
            "ud" => Some(&["api", "dr", "d15", "d20", "obs"]),
            "grupo" => Some(&["crudo", "producto", "lubricante"]),
            "up" => Some(&["psi", "kpa", "bar"]),
            "tipo" => Some(&["imf", "pulsos"]),
            _ => None,
        };
        let ok = match (name, choice) {
            (_, Some(allowed)) => {
                let u = if name == "base" {
                    v.to_uppercase()
                } else {
                    v.to_lowercase()
                };
                let ok = allowed.contains(&u.as_str());
                if ok {
                    match name {
                        "base" => f.base = u,
                        "ud" => f.d_unit = u,
                        "grupo" => f.group = u,
                        "up" => f.p_unit = u,
                        _ => f.runs_kind = u,
                    }
                }
                ok
            }
            ("corridas", None) => {
                let ok = v.chars().count() <= 400 && parse_runs(&v).is_ok();
                if ok {
                    f.runs = v;
                }
                ok
            }
            (_, None) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match name {
                        "iv" => f.iv = v,
                        "mro" => {
                            f.mro = v;
                            f.iv_mode = "lecturas".into();
                        }
                        "mrc" => {
                            f.mrc = v;
                            f.iv_mode = "lecturas".into();
                        }
                        "mf" => f.mf = v,
                        "d" => f.d = v,
                        "td" => f.d_t = v,
                        "pd" => f.d_p = v,
                        "t" => f.t = v,
                        "p" => f.p = v,
                        _ => f.sw = v,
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
pub mod tests {
    use super::*;

    /// Ejemplo D.1 de MPMS 12.2 por enlace (tablas de productos, sin corrección del vidrio).
    pub const D1: &str = "?pantalla=medidor&base=15C&iv=15892.594&mf=0.9989&d=844.15&ud=obs&td=22.05&grupo=producto&t=22.125&p=1034.21&up=kpa&sw=0.2";

    #[test]
    fn example_d1_from_link() {
        let (f, p) = meter_from_query(D1);
        assert!(p.is_empty(), "{p:?}");
        let r = f.compute().unwrap();
        let fac = factor_rows(Lang::Es, &f, &r);
        assert_eq!(fac[0].rounded, "0,994062");
        assert_eq!(fac[1].rounded, "1,000783");
        assert_eq!(fac[2].rounded, "0,9989");
        assert_eq!(fac[3].rounded, "0,99800");
        let vol = volume_rows(Lang::En, &f, &r);
        let get = |u: &str| {
            vol.iter()
                .find(|x| x.unit.starts_with(u))
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("GSV"), "15793.202");
        assert_eq!(get("NSV"), "15761.616");
        assert_eq!(get("SWV"), "31.586");
        let d = density_rows(Lang::En, &f, &r);
        assert_eq!(d[0].rounded, "849.139");
        assert_eq!(d[1].rounded, "849.1");
        let st = meter_steps(Lang::Pt, &f, &r);
        assert_eq!(st.last().unwrap().value, 31.586);
        assert!(st.iter().any(|s| s.section.starts_with("MPMS 12.2 Ec. 13")));
    }

    #[test]
    fn readings_and_repeatability() {
        // Las lecturas dan el mismo IV de D.1.
        let (f, p) = meter_from_query(&format!(
            "{}&mro=100000&mrc=115892.594",
            D1.replace("&iv=15892.594", "")
        ));
        assert!(p.is_empty(), "{p:?}");
        assert!(f.uses_readings());
        assert_eq!(f.compute().unwrap().gsv, 15_793.202);
        let (f, _) = meter_from_query("?mro=10&mrc=5&d=30&t=60");
        assert_eq!(f.compute(), Err(MeterProblem::BadValues));
        // Tablas F.2 (IMF) y F.1 (pulsos).
        let (f, _) = meter_from_query("?corridas=0.99321;0.99330;0.99337;0.99343;0.99319");
        let r = f.repeatability().unwrap().unwrap();
        let rows = repeat_rows(Lang::Es, &f, &r);
        assert_eq!(rows[3].rounded, "0,024");
        assert_eq!(rows[4].rounded, "0,9933");
        assert_eq!(five_runs_ok(&r), Some(true));
        let (f, _) =
            meter_from_query("?tipo=pulsos&corridas=12234%2012232%2012237%2012237%2012233");
        let r = f.repeatability().unwrap().unwrap();
        let rows = repeat_rows(Lang::En, &f, &r);
        assert_eq!(rows[3].rounded, "0.041");
        assert_eq!(rows.len(), 4);
        let (f, _) = meter_from_query("?corridas=1.0");
        assert_eq!(f.repeatability(), Some(Err(MeterProblem::Missing("runs"))));
    }

    #[test]
    fn out_of_range_names_its_section() {
        let (f, _) = meter_from_query("?iv=100&d=30&t=400");
        let Err(MeterProblem::Invalid(e)) = f.compute() else {
            panic!("debía salir de rango");
        };
        let txt = i18n::error_text(Lang::Es, &crate::form::FormError::Range(e));
        assert!(txt.contains("§11.1.6.1 paso 1"), "{txt}");
        // Densidad fuera del grupo: la sección la agrega el núcleo.
        let (f, _) = meter_from_query("?base=15C&ud=d15&iv=100&d=400&t=20");
        let Err(MeterProblem::Invalid(e)) = f.compute() else {
            panic!("debía salir de rango");
        };
        let txt = i18n::error_text(Lang::En, &crate::form::FormError::Range(e));
        assert!(txt.contains("§11.1"), "{txt}");
    }

    #[test]
    fn link_problems() {
        let (f, p) = meter_from_query("?base=10C&ud=x&iv=abc&up=atm");
        assert_eq!(p, vec!["base", "ud", "iv", "up"]);
        assert_eq!(f, MeterForm::default());
        let (f, _) = meter_from_query("?base=15C&ud=api");
        // El °API no es unidad de la base de 15 °C: se usa la primera de esa base.
        assert_eq!(f.density_unit(), "d15");
    }
}
