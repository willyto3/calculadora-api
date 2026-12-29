//! Pantalla 6, Agua y etanol: tres modos en una pantalla.
//!
//! - Agua (API MPMS 11.4.1-2018): densidad, CTL, CPL, CTPL y volumen a la base; o el CTDW
//!   de una calibración de probador con agua.
//! - Etanol combustible (API MPMS 11.3.3-2019): CTL con 11.1 como aplicación especial, CPL
//!   del Anexo E, CTPL, volumen y densidad.
//! - Mezcla gasolina-etanol (API MPMS 11.3.4-2019): escenario 4 (con la densidad de la
//!   mezcla) o la densidad de la gasolina base conocida; α y volumen en exceso, CTPL y
//!   volumen a la base. Los escenarios 1 a 3, para quien mezcla, están en `blending.rs`.

use crate::blending::{self, Mix};
use crate::conv::Row;
use crate::form::{build_query, parse_num, url_decode};
use crate::i18n::{Lang, n};
use crate::modules::T3;
use crate::steps::Step;
use api_core::calculator::TempUnit;
use api_core::mpms11_1::{OutOfRange, PressureUnit, RangeError};
use api_core::mpms11_3_3::{self as e33, Ethanol, EthanolBase, EthanolGrade, EthanolInput};
use api_core::mpms11_3_4::{self as e34, BlendFactors, BlendingError, Scenario4};
use api_core::mpms11_4_1::{
    self as w41, Ctdw, Water, WaterBase, WaterInput, WaterPressureUnit, WaterWarning,
};
use api_core::mpms11_5::round_half_up;

/// Lo escrito en la pantalla. La base, la temperatura, la presión y el volumen son comunes
/// a los tres modos.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FluidsForm {
    /// `agua`, `etanol` o `mezcla`.
    pub mode: String,
    /// `60F`, `15C` o `20C`.
    pub base: String,
    pub t: String,
    /// `C` o `F`.
    pub t_unit: String,
    /// Presión manométrica.
    pub p: String,
    /// `kpa`, `psi` o `bar`.
    pub p_unit: String,
    /// Volumen observado (cualquier unidad).
    pub v: String,
    /// Agua: `densidad` o `ctdw`.
    pub w_calc: String,
    /// Agua: presión barométrica (vacía = atmósfera estándar).
    pub baro: String,
    /// Agua, CTDW: temperatura en el probador y en la medida de prueba.
    pub t_prover: String,
    pub t_measure: String,
    /// Etanol: `99` (99+ %) o `95` (95 a 99 %).
    pub grade: String,
    /// Etanol: densidad y si es a la base (`base`) u observada a t y P (`obs`).
    pub d: String,
    pub d_kind: String,
    /// Mezcla: % de etanol nominal, densidad a 60 °F del etanol y de la mezcla o de la
    /// gasolina base, según `known` (`mezcla` o `bob`; `esc1` a `esc3` en los escenarios 1 a 3).
    pub pct: String,
    pub rho_e: String,
    pub rho_m: String,
    pub known: String,
    /// Mezcla, escenarios 1 a 3: volumen, temperatura y presión del etanol y de la gasolina base
    /// (los de la mezcla son `v`, `t` y `p`), densidad de la gasolina base a 60 °F y densidad de
    /// la mezcla a su t y P.
    pub v_e: String,
    pub t_e: String,
    pub p_e: String,
    pub v_b: String,
    pub t_b: String,
    pub p_b: String,
    pub rho_b: String,
    pub rho_obs: String,
}

impl Default for FluidsForm {
    fn default() -> Self {
        Self {
            mode: "agua".into(),
            base: "15C".into(),
            t: String::new(),
            t_unit: "C".into(),
            p: String::new(),
            p_unit: "kpa".into(),
            v: String::new(),
            w_calc: "densidad".into(),
            baro: String::new(),
            t_prover: String::new(),
            t_measure: String::new(),
            grade: "99".into(),
            d: String::new(),
            d_kind: "base".into(),
            pct: String::new(),
            rho_e: String::new(),
            rho_m: String::new(),
            known: "mezcla".into(),
            v_e: String::new(),
            t_e: String::new(),
            p_e: String::new(),
            v_b: String::new(),
            t_b: String::new(),
            p_b: String::new(),
            rho_b: String::new(),
            rho_obs: String::new(),
        }
    }
}

/// Por qué no hay resultado todavía.
#[derive(Debug, Clone, PartialEq)]
pub enum FluidsProblem {
    /// Falta un dato obligatorio (la clave del texto que lo nombra).
    Missing(&'static str),
    /// Falta un dato obligatorio de los escenarios 1 a 3 (su nombre en los tres idiomas).
    MissingName(T3),
    /// El texto no es un número.
    NotANumber(String),
    /// La norma no define el caso o la iteración no converge.
    Invalid,
    /// Valores negativos o fuera de sentido (presión negativa, % fuera de 0 a 100…).
    BadValues,
    /// Presión tan alta que el factor de presión sale cero o negativo.
    Pressure,
    /// Agua a más de diez veces la presión de §5 de MPMS 11.4.1.
    WaterPressure,
    /// Agua fuera de 0 a 100 °C.
    WaterTemperature,
    /// Un volumen o una densidad de los escenarios 1 a 3 es cero o negativo.
    NotPositive,
    /// Sin resultado en los escenarios 1 a 3 de la mezcla.
    Blending(BlendingError),
}

/// Avisos de la mezcla, que no detienen el cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendWarning {
    /// Fuera del alcance de §1.2: 0 a 95 % de etanol, gasolina base de 680 a 800 kg/m³,
    /// −40 a 122 °F y 0 a 1508 psig.
    OutOfScope,
    /// Escenario 4 con más de 20 % de etanol: puede no converger bien (§6.5.1).
    HighEthanol,
}

/// Resultado de la mezcla.
#[derive(Debug, Clone, PartialEq)]
pub struct Blend {
    pub phi: f64,
    /// Iteraciones del escenario 4 (`None` si se dio la densidad de la gasolina base).
    pub scenario: Option<Scenario4>,
    pub rho60_bob: f64,
    pub excess_volume: f64,
    /// % de etanol en volumen de la mezcla (Ec. 2).
    pub volume_percent: f64,
    /// Factores de t y P a 60 °F.
    pub obs: BlendFactors,
    /// CTPL de la base a 60 °F (1 con base 60 °F), §5.3.
    pub base_ctpl: f64,
    /// CTPL de t y P a la base, sin redondear y a 5 decimales.
    pub ctpl_raw: f64,
    pub ctpl: f64,
    pub volume_base: Option<f64>,
    pub warnings: Vec<BlendWarning>,
}

/// Resultado de la pantalla, según el modo.
#[derive(Debug, Clone, PartialEq)]
pub enum FluidsResult {
    Water(Water),
    Ctdw(Ctdw),
    Ethanol(Ethanol),
    Blend(Blend),
    Mix(Mix),
}

pub fn temp_unit_from_key(k: &str) -> TempUnit {
    if k == "F" { TempUnit::F } else { TempUnit::C }
}

pub fn temp_label(k: &str) -> &'static str {
    if k == "F" { "°F" } else { "°C" }
}

pub fn pressure_label(k: &str) -> &'static str {
    match k {
        "psi" => "psig",
        "bar" => "bar",
        _ => "kPa",
    }
}

/// Unidad de la presión barométrica, que es absoluta (psia en lugar de psig).
pub fn baro_label(k: &str) -> &'static str {
    match k {
        "psi" => "psia",
        "bar" => "bar",
        _ => "kPa",
    }
}

fn water_problem(e: OutOfRange) -> FluidsProblem {
    match e.0 {
        RangeError::Temperature { .. } => FluidsProblem::WaterTemperature,
        RangeError::Pressure { .. } => FluidsProblem::WaterPressure,
        _ => FluidsProblem::BadValues,
    }
}

fn water_pressure(k: &str) -> WaterPressureUnit {
    match k {
        "psi" => WaterPressureUnit::Psi,
        "bar" => WaterPressureUnit::Bar,
        _ => WaterPressureUnit::Kpa,
    }
}

pub fn pressure_unit(k: &str) -> PressureUnit {
    match k {
        "psi" => PressureUnit::Psig,
        "bar" => PressureUnit::Bar,
        _ => PressureUnit::Kpa,
    }
}

/// Temperatura de la base en °F (60, 59 o 68).
fn base_f(k: &str) -> f64 {
    match k {
        "15C" => 59.0,
        "20C" => 68.0,
        _ => 60.0,
    }
}

pub fn base_label(k: &str) -> &'static str {
    match k {
        "60F" => "60 °F",
        "20C" => "20 °C",
        _ => "15 °C",
    }
}

impl FluidsForm {
    /// Cambia °F/°C. Si cambia de verdad, borra las temperaturas escritas en esa unidad.
    pub fn set_t_unit(&mut self, key: String) {
        if self.t_unit != key {
            self.t_unit = key;
            self.t.clear();
            self.t_prover.clear();
            self.t_measure.clear();
            self.t_e.clear();
            self.t_b.clear();
        }
    }

    pub fn is_ctdw(&self) -> bool {
        self.mode == "agua" && self.w_calc == "ctdw"
    }

    /// Los datos obligatorios están vacíos: la pantalla muestra la ayuda y no un error.
    pub fn is_empty(&self) -> bool {
        if let Some(sc) = blending::scenario(self) {
            return blending::is_empty(self, sc);
        }
        let fields: Vec<&String> = match self.mode.as_str() {
            "agua" if self.is_ctdw() => vec![&self.t_prover, &self.t_measure],
            "mezcla" => vec![&self.t, &self.pct, &self.rho_m],
            _ => vec![&self.t],
        };
        fields.iter().all(|s| s.trim().is_empty())
    }

    pub fn compute(&self) -> Result<FluidsResult, FluidsProblem> {
        if let Some(sc) = blending::scenario(self) {
            return blending::compute(self, sc).map(FluidsResult::Mix);
        }
        let num =
            |s: &str, key: &'static str, required: bool| -> Result<Option<f64>, FluidsProblem> {
                if s.trim().is_empty() {
                    return if required {
                        Err(FluidsProblem::Missing(key))
                    } else {
                        Ok(None)
                    };
                }
                parse_num(s)
                    .map(Some)
                    .ok_or_else(|| FluidsProblem::NotANumber(s.trim().to_string()))
            };
        let tu = temp_unit_from_key(&self.t_unit);
        if self.is_ctdw() {
            let tp = num(&self.t_prover, "t_prover", true)?.unwrap_or(0.0);
            let tm = num(&self.t_measure, "t_measure", true)?.unwrap_or(0.0);
            return w41::ctdw(tp, tm, tu)
                .map(FluidsResult::Ctdw)
                .map_err(water_problem);
        }
        let t = num(&self.t, "t", true)?.unwrap_or(0.0);
        let p = num(&self.p, "p", false)?.unwrap_or(0.0);
        let v = num(&self.v, "v", false)?;
        if p < 0.0 || v.is_some_and(|v| v < 0.0) {
            return Err(FluidsProblem::BadValues);
        }
        match self.mode.as_str() {
            "etanol" => {
                let d = num(&self.d, "d", false)?;
                if d.is_some_and(|d| d <= 0.0) {
                    return Err(FluidsProblem::BadValues);
                }
                let base = match self.base.as_str() {
                    "60F" => EthanolBase::F60,
                    "20C" => EthanolBase::C20,
                    _ => EthanolBase::C15,
                };
                let input = EthanolInput {
                    grade: if self.grade == "95" {
                        EthanolGrade::From95To99
                    } else {
                        EthanolGrade::Plus99
                    },
                    t,
                    t_unit: tu,
                    p,
                    p_unit: pressure_unit(&self.p_unit),
                    base,
                    volume: v,
                    density_base: d.filter(|_| self.d_kind != "obs"),
                    density_observed: d.filter(|_| self.d_kind == "obs"),
                };
                e33::ethanol(&input)
                    .map(FluidsResult::Ethanol)
                    .map_err(|e| match e {
                        OutOfRange(RangeError::Pressure { .. }) => FluidsProblem::Pressure,
                        _ => FluidsProblem::Invalid,
                    })
            }
            "mezcla" => self.blend(t, tu, p, v).map(FluidsResult::Blend),
            _ => {
                let baro = num(&self.baro, "baro", false)?;
                let base = match self.base.as_str() {
                    "60F" => WaterBase::F60,
                    "20C" => WaterBase::C20,
                    _ => WaterBase::C15,
                };
                let input = WaterInput {
                    t,
                    t_unit: tu,
                    p_gauge: p,
                    p_baro: baro,
                    p_unit: water_pressure(&self.p_unit),
                    base,
                    volume: v,
                };
                w41::water(&input)
                    .map(FluidsResult::Water)
                    .map_err(water_problem)
            }
        }
    }

    fn blend(&self, t: f64, tu: TempUnit, p: f64, v: Option<f64>) -> Result<Blend, FluidsProblem> {
        let num = |s: &str, key: &'static str| -> Result<f64, FluidsProblem> {
            if s.trim().is_empty() {
                return Err(FluidsProblem::Missing(key));
            }
            parse_num(s).ok_or_else(|| FluidsProblem::NotANumber(s.trim().to_string()))
        };
        let pct = num(&self.pct, "pct")?;
        let by_blend = self.known != "bob";
        let rho_m = num(&self.rho_m, if by_blend { "rho_m" } else { "rho_bob" })?;
        if !(0.0..100.0).contains(&pct) || rho_m <= 0.0 {
            return Err(FluidsProblem::BadValues);
        }
        let t_f = tu.to_f(t);
        let p_psig = pressure_unit(&self.p_unit).to_psig(p);
        let phi = pct / 100.0;
        let (scenario, rho_bob) = if by_blend {
            let rho_e = num(&self.rho_e, "rho_e")?;
            if rho_e <= 0.0 {
                return Err(FluidsProblem::BadValues);
            }
            let s = e34::scenario4(pct, rho_e, rho_m, t_f, p_psig)
                .map_err(|_| FluidsProblem::Invalid)?;
            let rho = s.rho60_bob;
            (Some(s), rho)
        } else {
            (None, rho_m)
        };
        let (obs, base_ctpl) = e34::ctpl_to_base(phi, rho_bob, t_f, p_psig, base_f(&self.base))
            .map_err(|_| FluidsProblem::Invalid)?;
        let ctpl_raw = obs.ctpl / base_ctpl;
        let ctpl = round_half_up(ctpl_raw, 1e-5);
        let excess_volume = e34::excess_volume(phi, rho_bob);
        let mut warnings = Vec::new();
        if pct > 95.0
            || !(680.0..=800.0).contains(&rho_bob)
            || !(-40.0..=122.0).contains(&t_f)
            || p_psig > 1508.0
        {
            warnings.push(BlendWarning::OutOfScope);
        }
        if by_blend && pct > 20.0 {
            warnings.push(BlendWarning::HighEthanol);
        }
        Ok(Blend {
            phi,
            scenario,
            rho60_bob: rho_bob,
            excess_volume,
            volume_percent: e34::blend_volume_percent(phi, excess_volume),
            obs,
            base_ctpl,
            ctpl_raw,
            ctpl,
            volume_base: v.map(|v| v * ctpl),
            warnings,
        })
    }
}

fn row(lang: Lang, unit: &str, x: f64, dec: usize, raw: f64, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{x:.dec$}")),
        raw: n(lang, format!("{raw:.raw_dec$}")),
    }
}

/// Valor que se reporta tal cual (sin columna sin redondear distinta).
fn plain(lang: Lang, unit: &str, x: f64, dec: usize) -> Row {
    row(lang, unit, x, dec, x, dec)
}

fn alpha_text(lang: Lang, a: f64) -> String {
    n(lang, format!("{a:.9}"))
}

/// Resultado del modo Agua (Tabla 2 de 11.4.1: factores a 6 decimales, densidades a 0,001).
pub fn water_rows(lang: Lang, f: &FluidsForm, r: &Water) -> Vec<Row> {
    let c = texts(lang);
    let tu = temp_unit_from_key(&f.t_unit);
    let t_raw = parse_num(&f.t).map(|t| tu.to_c(t)).unwrap_or(r.t_c);
    let mut v = vec![
        row(lang, &format!("{} (°C)", c.t_used), r.t_c, 2, t_raw, 6),
        row(
            lang,
            "Δp (kPa)",
            r.dp_kpa,
            0,
            r.p_abs_kpa - w41::P_STD_KPA,
            3,
        ),
        row(
            lang,
            &format!("{} (kg/m³)", c.rho_t),
            r.rho_t,
            3,
            r.rho_t_raw,
            6,
        ),
        plain(
            lang,
            &format!("{} {} (kg/m³)", c.rho_base, base_label(&f.base)),
            r.rho_base,
            3,
        ),
        row(lang, "CTL", r.ctl, 6, r.ctl_raw, 9),
        row(lang, "F (×10⁻⁷ 1/kPa)", r.f * 1e7, 5, r.f * 1e7, 8),
        row(lang, "CPL", r.cpl, 6, r.cpl_raw, 9),
        row(lang, "CTPL", r.ctpl, 6, r.ctpl_raw, 9),
        row(
            lang,
            &format!("{} (kg/m³)", c.rho_tp),
            r.rho_tp,
            3,
            r.rho_base * r.ctpl_raw,
            6,
        ),
    ];
    if let Some(vb) = r.volume_base {
        v.push(row(
            lang,
            &format!("{} {}", c.volume_base, base_label(&f.base)),
            round_half_up(vb, 0.001),
            3,
            vb,
            6,
        ));
    }
    v
}

pub fn ctdw_rows(lang: Lang, r: &Ctdw) -> Vec<Row> {
    let c = texts(lang);
    vec![
        plain(lang, &format!("{} (°C)", c.t_prover_used), r.t_prover_c, 2),
        plain(
            lang,
            &format!("{} (°C)", c.t_measure_used),
            r.t_measure_c,
            2,
        ),
        plain(lang, &format!("{} (kg/m³)", c.rho_prover), r.rho_prover, 3),
        plain(
            lang,
            &format!("{} (kg/m³)", c.rho_measure),
            r.rho_measure,
            3,
        ),
        row(lang, "CTDW", r.ctdw, 6, r.ctdw_raw, 9),
    ]
}

/// Decimales de una densidad según la Tabla 1 de 11.3.3: 2 en kg/m³ y 5 en lb/gal, g/cm³ o DR.
/// El campo no pide la unidad, así que la dice el tamaño del número; entre 10 y 100 (lb/ft³, que
/// no está en la tabla) van las 6 cifras significativas de su nota a.
fn density_decimals(d: f64) -> usize {
    match d {
        d if d >= 100.0 => 2,
        d if d >= 10.0 => 4,
        _ => 5,
    }
}

fn density_row(lang: Lang, unit: &str, d: f64) -> Row {
    let dec = density_decimals(d);
    let x = round_half_up(d, 10f64.powi(-(dec as i32)));
    row(lang, unit, x, dec, d, dec.max(4) + 2)
}

/// Resultado del modo Etanol (§5: VCF a 5 decimales).
pub fn ethanol_rows(lang: Lang, f: &FluidsForm, r: &Ethanol) -> Vec<Row> {
    let c = texts(lang);
    let fs_unit = if f.t_unit == "F" {
        "10⁻⁵/psi"
    } else {
        "10⁻⁶/MPa"
    };
    let mut v = vec![
        Row {
            unit: "α60 (1/°F)".into(),
            rounded: alpha_text(lang, r.alpha60),
            raw: alpha_text(lang, r.alpha60),
        },
        row(lang, "CTL", r.ctl, 5, r.ctl_raw, 7),
        row(lang, &format!("Fs ({fs_unit})"), r.fs, 4, r.fs, 7),
        row(lang, "CPL", round_half_up(r.cpl_raw, 1e-5), 5, r.cpl_raw, 7),
        row(lang, "CTPL", r.ctpl, 5, r.ctpl_raw, 7),
    ];
    if let Some(vb) = r.volume_base {
        v.push(row(
            lang,
            &format!("{} {}", c.volume_base, base_label(&f.base)),
            round_half_up(vb, 0.001),
            3,
            vb,
            6,
        ));
    }
    if let Some(d) = r.density_tp {
        v.push(density_row(lang, c.density_tp, d));
    }
    if let Some(d) = r.density_base {
        v.push(density_row(
            lang,
            &format!("{} {}", c.density_at_base, base_label(&f.base)),
            d,
        ));
    }
    v
}

/// Resultado de la mezcla: propiedades de la mezcla y factores.
pub fn blend_rows(lang: Lang, f: &FluidsForm, r: &Blend) -> (Vec<Row>, Vec<Row>) {
    let c = texts(lang);
    let props = vec![
        plain(lang, c.phi, r.phi, 4),
        row(
            lang,
            &format!("{} (kg/m³)", c.rho_bob),
            round_half_up(r.rho60_bob, 0.001),
            3,
            r.rho60_bob,
            6,
        ),
        row(
            lang,
            c.excess_volume,
            round_half_up(r.excess_volume, 1e-6),
            6,
            r.excess_volume,
            9,
        ),
        row(
            lang,
            c.volume_percent,
            round_half_up(r.volume_percent, 0.01),
            2,
            r.volume_percent,
            6,
        ),
    ];
    let o = &r.obs;
    let mut fac = vec![
        Row {
            unit: format!("{} (1/°F)", c.alpha_bob),
            rounded: alpha_text(lang, o.alpha60_bob),
            raw: alpha_text(lang, o.alpha60_bob),
        },
        Row {
            unit: format!("{} (1/°F)", c.alpha_excess),
            rounded: alpha_text(lang, o.excess_alpha),
            raw: alpha_text(lang, o.excess_alpha),
        },
        Row {
            unit: format!("{} (1/°F)", c.alpha_bge),
            rounded: alpha_text(lang, o.alpha60_bge),
            raw: alpha_text(lang, o.alpha60_bge),
        },
        row(lang, "Fs (10⁻⁵/psi)", o.fs_bge, 4, o.fs_bge, 7),
        row(lang, "CTL", round_half_up(o.ctl, 1e-5), 5, o.ctl, 7),
        row(lang, "CPL", round_half_up(o.cpl, 1e-5), 5, o.cpl, 7),
    ];
    if f.base == "60F" {
        fac.push(row(lang, "CTPL", r.ctpl, 5, r.ctpl_raw, 7));
    } else {
        let b = base_label(&f.base);
        fac.push(row(
            lang,
            &format!("CTPL ({} → 60 °F)", c.observed),
            round_half_up(o.ctpl, 1e-5),
            5,
            o.ctpl,
            7,
        ));
        fac.push(row(
            lang,
            &format!("CTPL ({b} → 60 °F)"),
            round_half_up(r.base_ctpl, 1e-5),
            5,
            r.base_ctpl,
            7,
        ));
        fac.push(row(
            lang,
            &format!("CTPL ({} → {b})", c.observed),
            r.ctpl,
            5,
            r.ctpl_raw,
            7,
        ));
    }
    if let Some(vb) = r.volume_base {
        fac.push(row(
            lang,
            &format!("{} {}", c.volume_base, base_label(&f.base)),
            round_half_up(vb, 0.001),
            3,
            vb,
            6,
        ));
    }
    (props, fac)
}

fn step(what: &str, section: &str, data: String, value: f64, digits: usize, unit: &str) -> Step {
    Step {
        what: what.to_string(),
        section: section.to_string(),
        data,
        value,
        digits,
        unit: unit.to_string(),
    }
}

/// Los pasos se arman con las citas en español; en inglés y portugués se traducen las palabras
/// de las citas (Ec., Tabla, Anexo, y, paso) y de los datos.
fn localize(lang: Lang, mut v: Vec<Step>) -> Vec<Step> {
    let (eq, table, annex, and, step, steps, to, eth) = match lang {
        Lang::Es => return v,
        Lang::En => (
            "Eq.", "Table", "Annex", "and", "step", "steps", "to", "ethanol",
        ),
        Lang::Pt => (
            "Eq.", "Tabela", "Anexo", "e", "passo", "passos", "a", "etanol",
        ),
    };
    for s in &mut v {
        s.section = s
            .section
            .replace("Ec. 4 a 6", &format!("{eq} 4 {to} 6"))
            .replace("pasos 3 a 7", &format!("{steps} 3 {to} 7"))
            .replace("Ec.", eq)
            .replace("Tabla", table)
            .replace("Anexo", annex)
            .replace(" y ", &format!(" {and} "))
            .replace("paso", step);
        s.data = s
            .data
            .replace(
                "ρ ajustada",
                if lang == Lang::En {
                    "adjusted ρ"
                } else {
                    "ρ ajustada"
                },
            )
            .replace("α60 etanol", &format!("α60 {eth}"))
            .replace("Fs etanol", &format!("Fs {eth}"));
    }
    v
}

pub fn water_steps(lang: Lang, f: &FluidsForm, r: &Water) -> Vec<Step> {
    localize(lang, water_steps_raw(lang, f, r))
}

pub fn ctdw_steps(lang: Lang, f: &FluidsForm, r: &Ctdw) -> Vec<Step> {
    localize(lang, ctdw_steps_raw(lang, f, r))
}

pub fn ethanol_steps(lang: Lang, f: &FluidsForm, r: &Ethanol) -> Vec<Step> {
    localize(lang, ethanol_steps_raw(lang, f, r))
}

pub fn blend_steps(lang: Lang, f: &FluidsForm, r: &Blend) -> Vec<Step> {
    localize(lang, blend_steps_raw(lang, f, r))
}

/// Pasos del modo Agua.
fn water_steps_raw(lang: Lang, f: &FluidsForm, r: &Water) -> Vec<Step> {
    let c = texts(lang);
    let pu = pressure_label(&f.p_unit);
    let txt = |s: &str| {
        if s.trim().is_empty() {
            "0".to_string()
        } else {
            n(lang, s.trim())
        }
    };
    let baro = if f.baro.trim().is_empty() {
        c.standard_atm.to_string()
    } else {
        format!("{} {}", txt(&f.baro), baro_label(&f.p_unit))
    };
    vec![
        step(
            c.st_t,
            "MPMS 11.4.1 Ec. 2 y Tabla 2",
            format!("t = {} {}", txt(&f.t), temp_label(&f.t_unit)),
            r.t_c,
            2,
            "°C",
        ),
        step(
            c.st_dp,
            "MPMS 11.4.1 §6.4, Ec. 9 y Tabla 2",
            format!("P = {} {pu}; {} = {baro}", txt(&f.p), c.baro_short),
            r.dp_kpa,
            0,
            "kPa",
        ),
        step(
            c.st_rho_t,
            "MPMS 11.4.1 Ec. 1 (§6.2)",
            format!("t = {} °C", n(lang, format!("{:.2}", r.t_c))),
            r.rho_t_raw,
            6,
            "kg/m³",
        ),
        step(
            c.st_ctl,
            "MPMS 11.4.1 Ec. 4 a 6 y Tabla 1",
            format!(
                "ρt = {}; ρb = {}",
                n(lang, format!("{:.3}", r.rho_t)),
                n(lang, format!("{:.3}", r.rho_base))
            ),
            r.ctl_raw,
            9,
            "",
        ),
        step(
            c.st_f,
            "MPMS 11.4.1 Ec. 7 (§6.4)",
            format!("t = {} °C", n(lang, format!("{:.2}", r.t_c))),
            r.f * 1e7,
            8,
            "×10⁻⁷ 1/kPa",
        ),
        step(
            c.st_cpl,
            "MPMS 11.4.1 Ec. 7",
            format!("Δp = {} kPa", n(lang, format!("{:.0}", r.dp_kpa))),
            r.cpl_raw,
            9,
            "",
        ),
        step(
            c.st_ctpl,
            "MPMS 11.4.1 Ec. 11 (§6.5) y Tabla 2",
            String::new(),
            r.ctpl,
            6,
            "",
        ),
        step(
            c.st_rho_tp,
            "MPMS 11.4.1 §6.6",
            format!(
                "ρb × CTPL = {} × {}",
                n(lang, format!("{:.3}", r.rho_base)),
                n(lang, format!("{:.6}", r.ctpl))
            ),
            r.rho_tp,
            3,
            "kg/m³",
        ),
    ]
}

fn ctdw_steps_raw(lang: Lang, f: &FluidsForm, r: &Ctdw) -> Vec<Step> {
    let c = texts(lang);
    let tl = temp_label(&f.t_unit);
    vec![
        step(
            c.st_rho_prover,
            "MPMS 11.4.1 Ec. 1 y Tabla 2",
            format!("t = {} {tl}", n(lang, f.t_prover.trim())),
            r.rho_prover,
            3,
            "kg/m³",
        ),
        step(
            c.st_rho_measure,
            "MPMS 11.4.1 Ec. 1 y Tabla 2",
            format!("t = {} {tl}", n(lang, f.t_measure.trim())),
            r.rho_measure,
            3,
            "kg/m³",
        ),
        step(
            c.st_ctdw,
            "MPMS 11.4.1 Ec. 12 (§6.7)",
            String::new(),
            r.ctdw_raw,
            9,
            "",
        ),
    ]
}

fn ethanol_steps_raw(lang: Lang, f: &FluidsForm, r: &Ethanol) -> Vec<Step> {
    let c = texts(lang);
    let grade = if f.grade == "95" {
        EthanolGrade::From95To99
    } else {
        EthanolGrade::Plus99
    };
    let tl = temp_label(&f.t_unit);
    let pu = pressure_label(&f.p_unit);
    let t = n(lang, f.t.trim());
    let p = if f.p.trim().is_empty() {
        "0".to_string()
    } else {
        n(lang, f.p.trim())
    };
    let ctl_sec = if f.base == "60F" {
        format!("MPMS 11.3.3 {} y MPMS 11.1 §11.1.6.1", grade.section())
    } else {
        format!("MPMS 11.3.3 {} y MPMS 11.1 §11.1.7.1", grade.section())
    };
    vec![
        step(
            c.st_ctl_ethanol,
            &ctl_sec,
            format!("t = {t} {tl}; α60 = {}", alpha_text(lang, r.alpha60)),
            r.ctl_raw,
            9,
            "",
        ),
        step(
            c.st_fs,
            "MPMS 11.3.3 Anexo E.2",
            format!("t = {t} {tl}"),
            r.fs,
            7,
            if f.t_unit == "F" {
                "10⁻⁵/psi"
            } else {
                "10⁻⁶/MPa"
            },
        ),
        step(
            c.st_cpl,
            "MPMS 11.3.3 Anexo E",
            format!("P = {p} {pu}; P0 = 0"),
            r.cpl_raw,
            9,
            "",
        ),
        step(
            c.st_ctpl,
            "MPMS 11.3.3 §4.3 y §5",
            String::new(),
            r.ctpl,
            5,
            "",
        ),
    ]
}

/// Pasos comunes a todas las mezclas: volumen en exceso, α60 de la gasolina base, en exceso y de
/// la mezcla, Fs, CTL y CPL.
pub fn factor_steps(
    lang: Lang,
    phi: f64,
    rho60_bob: f64,
    excess: f64,
    o: &BlendFactors,
) -> Vec<Step> {
    localize(lang, factor_steps_raw(lang, phi, rho60_bob, excess, o))
}

fn factor_steps_raw(
    lang: Lang,
    phi: f64,
    rho60_bob: f64,
    excess: f64,
    o: &BlendFactors,
) -> Vec<Step> {
    let c = texts(lang);
    let mut s = Vec::new();
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    s.push(step(
        c.st_excess_volume,
        "MPMS 11.3.4 Ec. 5 y 6, Tabla 1",
        format!("φ = {}; ρ60 BOB = {}", num(phi, 4), num(rho60_bob, 3)),
        excess,
        9,
        "",
    ));
    s.push(step(
        c.st_alpha_bob,
        "MPMS 11.3.4 §5.1.4.4 y MPMS 11.1 §11.1.6.1",
        format!("ρ60 BOB = {}", num(rho60_bob, 3)),
        o.alpha60_bob,
        9,
        "1/°F",
    ));
    s.push(step(
        c.st_alpha_excess,
        "MPMS 11.3.4 Ec. 3",
        format!("φ = {}", num(phi, 4)),
        o.excess_alpha,
        9,
        "1/°F",
    ));
    s.push(step(
        c.st_alpha_bge,
        "MPMS 11.3.4 Ec. 4",
        format!("α60 etanol = {}", alpha_text(lang, e34::ALPHA60_ETHANOL)),
        o.alpha60_bge,
        9,
        "1/°F",
    ));
    s.push(step(
        c.st_fs_blend,
        "MPMS 11.3.4 Ec. 7 y 8; MPMS 11.3.3 Anexo E.2",
        format!(
            "Fs etanol = {}; Fs BOB = {}",
            num(o.fs_ethanol, 7),
            num(o.fs_bob, 7)
        ),
        o.fs_bge,
        7,
        "10⁻⁵/psi",
    ));
    s.push(step(
        "CTL",
        "MPMS 11.3.4 §5.2.2 y MPMS 11.1 §11.1.6.1",
        format!("α60 = {}", alpha_text(lang, o.alpha60_bge)),
        o.ctl,
        9,
        "",
    ));
    s.push(step(
        "CPL",
        "MPMS 11.3.4 §5.2.2",
        String::new(),
        o.cpl,
        9,
        "",
    ));
    s
}

fn blend_steps_raw(lang: Lang, f: &FluidsForm, r: &Blend) -> Vec<Step> {
    let c = texts(lang);
    let mut s = Vec::new();
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    s.push(step(
        c.st_phi,
        "MPMS 11.3.4 §6.5.2 paso 2",
        format!("{} = {} %", c.pct_short, n(lang, f.pct.trim())),
        r.phi,
        4,
        "",
    ));
    if let Some(sc) = &r.scenario {
        for (i, it) in sc.steps.iter().enumerate() {
            s.push(step(
                &format!("{} {}", c.st_iteration, i + 1),
                "MPMS 11.3.4 §6.5.2 pasos 3 a 7",
                format!(
                    "ρ60 BOB = {}; Vε = {}; ρ ajustada = {}; {} = {}",
                    num(it.rho_bob_start, 3),
                    num(it.excess_volume, 6),
                    num(it.rho_bge_adjusted, 3),
                    c.convergence,
                    n(lang, format!("{:.2e}", it.convergence))
                ),
                it.rho_bob,
                6,
                "kg/m³",
            ));
        }
    }
    s.extend(factor_steps_raw(
        lang,
        r.phi,
        r.rho60_bob,
        r.excess_volume,
        &r.obs,
    ));
    let o = &r.obs;
    if f.base != "60F" {
        s.push(step(
            &format!("CTPL ({} → 60 °F)", c.observed),
            "MPMS 11.3.4 §5.3 paso 1",
            String::new(),
            o.ctpl,
            9,
            "",
        ));
        s.push(step(
            &format!("CTPL ({} → 60 °F)", base_label(&f.base)),
            "MPMS 11.3.4 §5.3 paso 2",
            String::new(),
            r.base_ctpl,
            9,
            "",
        ));
    }
    s.push(step(
        c.st_ctpl,
        "MPMS 11.3.4 §5.3 y §5.4; MPMS 11.1 §11.1.5.4",
        String::new(),
        r.ctpl,
        5,
        "",
    ));
    s
}

/// Datos de la pantalla para el encabezado de los pasos copiados.
pub fn fluids_inputs(lang: Lang, f: &FluidsForm) -> Vec<(String, String)> {
    let c = texts(lang);
    let tl = temp_label(&f.t_unit);
    let pu = pressure_label(&f.p_unit);
    let txt = |s: &str| {
        if s.trim().is_empty() {
            "0".to_string()
        } else {
            n(lang, s.trim())
        }
    };
    let mut v = vec![(c.mode.to_string(), mode_label(lang, &f.mode).to_string())];
    if f.is_ctdw() {
        v.push((c.t_prover.into(), format!("{} {tl}", txt(&f.t_prover))));
        v.push((c.t_measure.into(), format!("{} {tl}", txt(&f.t_measure))));
        return v;
    }
    v.push((c.base.into(), base_label(&f.base).into()));
    v.push((c.t.into(), format!("{} {tl}", txt(&f.t))));
    v.push((c.p.into(), format!("{} {pu}", txt(&f.p))));
    match f.mode.as_str() {
        "etanol" => v.push((
            c.grade.into(),
            if f.grade == "95" {
                c.grade_95
            } else {
                c.grade_99
            }
            .into(),
        )),
        "mezcla" => {
            v.push((c.pct_short.into(), format!("{} %", txt(&f.pct))));
            if f.known != "bob" {
                v.push((c.rho_e.into(), format!("{} kg/m³", txt(&f.rho_e))));
                v.push((c.rho_m.into(), format!("{} kg/m³", txt(&f.rho_m))));
            } else {
                v.push((c.rho_bob_in.into(), format!("{} kg/m³", txt(&f.rho_m))));
            }
        }
        _ => {}
    }
    v
}

pub fn mode_label(lang: Lang, k: &str) -> &'static str {
    let c = texts(lang);
    match k {
        "etanol" => c.mode_ethanol,
        "mezcla" => c.mode_blend,
        _ => c.mode_water,
    }
}

pub fn water_warning_text(lang: Lang, w: WaterWarning) -> &'static str {
    let c = texts(lang);
    match w {
        WaterWarning::Temperature => c.w_temp,
        WaterWarning::PressureBias => c.w_bias,
        WaterWarning::PressureRange => c.w_prange,
    }
}

pub fn blend_warning_text(lang: Lang, w: BlendWarning) -> &'static str {
    let c = texts(lang);
    match w {
        BlendWarning::OutOfScope => c.b_scope,
        BlendWarning::HighEthanol => c.b_high,
    }
}

pub fn missing_name(lang: Lang, key: &str) -> &'static str {
    let c = texts(lang);
    match key {
        "t_prover" => c.t_prover,
        "t_measure" => c.t_measure,
        "pct" => c.pct,
        "rho_e" => c.rho_e,
        "rho_m" => c.rho_m,
        "rho_bob" => c.rho_bob_in,
        _ => c.t,
    }
}

/// Textos de la pantalla.
pub struct FluidsTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub mode: &'static str,
    pub mode_water: &'static str,
    pub mode_ethanol: &'static str,
    pub mode_blend: &'static str,
    pub cite_water: &'static str,
    pub cite_ethanol: &'static str,
    pub cite_blend: &'static str,
    pub calc: &'static str,
    pub calc_density: &'static str,
    pub calc_ctdw: &'static str,
    pub base: &'static str,
    pub t: &'static str,
    pub t_unit: &'static str,
    pub p: &'static str,
    pub baro: &'static str,
    pub baro_short: &'static str,
    pub baro_hint: &'static str,
    pub v: &'static str,
    pub v_hint: &'static str,
    pub t_prover: &'static str,
    pub t_measure: &'static str,
    pub grade: &'static str,
    pub grade_99: &'static str,
    pub grade_95: &'static str,
    pub density: &'static str,
    pub d_base: &'static str,
    pub d_obs: &'static str,
    pub d_hint: &'static str,
    pub pct: &'static str,
    pub pct_short: &'static str,
    pub known: &'static str,
    pub known_blend: &'static str,
    pub known_bob: &'static str,
    pub rho_e: &'static str,
    pub rho_m: &'static str,
    pub rho_bob_in: &'static str,
    pub scenario_hint: &'static str,
    pub results: &'static str,
    pub empty: &'static str,
    pub reported: &'static str,
    pub props_head: &'static str,
    pub factors_head: &'static str,
    pub t_used: &'static str,
    pub rho_t: &'static str,
    pub rho_base: &'static str,
    pub rho_tp: &'static str,
    pub volume_base: &'static str,
    pub t_prover_used: &'static str,
    pub t_measure_used: &'static str,
    pub rho_prover: &'static str,
    pub rho_measure: &'static str,
    pub density_tp: &'static str,
    pub density_at_base: &'static str,
    pub phi: &'static str,
    pub rho_bob: &'static str,
    pub excess_volume: &'static str,
    pub volume_percent: &'static str,
    pub alpha_bob: &'static str,
    pub alpha_excess: &'static str,
    pub alpha_bge: &'static str,
    pub observed: &'static str,
    pub standard_atm: &'static str,
    pub convergence: &'static str,
    pub missing: &'static str,
    pub bad_values: &'static str,
    pub invalid: &'static str,
    pub too_much_pressure: &'static str,
    pub not_positive: &'static str,
    pub water_temp: &'static str,
    pub water_pressure: &'static str,
    pub w_temp: &'static str,
    pub w_bias: &'static str,
    pub w_prange: &'static str,
    pub w_ctdw_range: &'static str,
    pub e_annex: &'static str,
    pub b_scope: &'static str,
    pub b_high: &'static str,
    pub b_custody: &'static str,
    pub steps_meta: &'static str,
    pub st_t: &'static str,
    pub st_dp: &'static str,
    pub st_rho_t: &'static str,
    pub st_ctl: &'static str,
    pub st_f: &'static str,
    pub st_cpl: &'static str,
    pub st_ctpl: &'static str,
    pub st_rho_tp: &'static str,
    pub st_rho_prover: &'static str,
    pub st_rho_measure: &'static str,
    pub st_ctdw: &'static str,
    pub st_ctl_ethanol: &'static str,
    pub st_fs: &'static str,
    pub st_phi: &'static str,
    pub st_iteration: &'static str,
    pub st_excess_volume: &'static str,
    pub st_alpha_bob: &'static str,
    pub st_alpha_excess: &'static str,
    pub st_alpha_bge: &'static str,
    pub st_fs_blend: &'static str,
}

pub fn texts(lang: Lang) -> &'static FluidsTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

static ES: FluidsTexts = FluidsTexts {
    title: "Agua y etanol",
    hint: "Elige el fluido. La base, la temperatura y la presión sirven para los tres.",
    mode: "Fluido",
    mode_water: "Agua",
    mode_ethanol: "Etanol",
    mode_blend: "Mezcla con gasolina",
    cite_water: "API MPMS 11.4.1-2018 §6 y Tabla 2",
    cite_ethanol: "API MPMS 11.3.3-2019 §4, §5 y Anexo E; MPMS 11.1-2004 (aplicación especial)",
    cite_blend: "API MPMS 11.3.4-2019 §5 y §6.5 (escenario 4); MPMS 11.1-2004",
    calc: "Cálculo",
    calc_density: "Densidad y CTPL",
    calc_ctdw: "CTDW de probador",
    base: "Base",
    t: "Temperatura",
    t_unit: "Unidad de temperatura",
    p: "Presión manométrica",
    baro: "Presión barométrica",
    baro_short: "barómetro",
    baro_hint: "Vacía, se toma la atmósfera estándar (101,325 kPa).",
    v: "Volumen observado",
    v_hint: "Opcional, en cualquier unidad: el resultado sale en la misma.",
    t_prover: "Temperatura en el probador",
    t_measure: "Temperatura en la medida de prueba",
    grade: "Grado",
    grade_99: "99+ % (desnaturalizante, menos de 1 %)",
    grade_95: "95 a 99 %",
    density: "Densidad (opcional)",
    d_base: "a la base",
    d_obs: "observada a t y P",
    d_hint: "En cualquier unidad: la otra sale en la misma.",
    pct: "Etanol nominal (% en volumen)",
    pct_short: "Etanol nominal",
    known: "Datos que tienes",
    known_blend: "Escenario 4: % nominal y ρ de mezcla",
    known_bob: "% nominal y ρ de la gasolina base",
    rho_e: "Etanol a 60 °F (kg/m³)",
    rho_m: "Mezcla a 60 °F (kg/m³)",
    rho_bob_in: "Gasolina base a 60 °F (kg/m³)",
    scenario_hint: "Con la densidad de la mezcla, la de la gasolina base sale por iteración (escenario 4).",
    results: "Resultados",
    empty: "Escribe los datos para ver el resultado.",
    reported: "Reportado",
    props_head: "Mezcla",
    factors_head: "Factores",
    t_used: "Temperatura",
    rho_t: "Densidad a t",
    rho_base: "Densidad a",
    rho_tp: "Densidad a t y P",
    volume_base: "Volumen a",
    t_prover_used: "En el probador",
    t_measure_used: "En la medida de prueba",
    rho_prover: "Densidad en el probador",
    rho_measure: "Densidad en la medida",
    density_tp: "Densidad a t y P",
    density_at_base: "Densidad a",
    phi: "Fracción ideal de etanol",
    rho_bob: "Gasolina base a 60 °F",
    excess_volume: "Volumen en exceso",
    volume_percent: "Etanol en la mezcla (% vol.)",
    alpha_bob: "α60 gasolina base",
    alpha_excess: "α en exceso",
    alpha_bge: "α60 de la mezcla",
    observed: "obs.",
    standard_atm: "atmósfera estándar",
    convergence: "convergencia",
    missing: "Falta",
    bad_values: "Revisa los datos: la presión, el volumen y las densidades no pueden ser negativos, y el % de etanol va de 0 a 100.",
    invalid: "La norma no define este caso: revisa la temperatura y las densidades.",
    too_much_pressure: "Con esta presión el factor de presión sale cero o negativo: revisa la presión (el Anexo E de MPMS 11.3.3 llega a 15 MPa).",
    not_positive: "Los volúmenes y las densidades tienen que ser mayores que cero.",
    water_temp: "El agua va de 0 a 100 °C: fuera de ahí no es líquida a presión atmosférica (MPMS 11.4.1, alcance en §5).",
    water_pressure: "Revisa la presión: pasa de diez veces los 10 000 kPa que admite la norma (MPMS 11.4.1 §5).",
    w_temp: "La ecuación de densidad del agua vale de 1 a 40 °C. Fuera de ese rango la norma recomienda IAPWS-95 (§5).",
    w_bias: "Por encima de unos 800 kPa, el CPL del agua empieza a desviarse frente a IAPWS (§6.4).",
    w_prange: "La corrección por presión del agua vale hasta 10 000 kPa manométricos (§5).",
    w_ctdw_range: "Alguna temperatura queda fuera de 1 a 40 °C, el rango de la ecuación (§5).",
    e_annex: "La compresibilidad del Anexo E vale de −40 a 60 °C y de 0 a 15 MPa (2200 psi).",
    b_scope: "Fuera del alcance de 11.3.4 (§1.2): 0 a 95 % de etanol, gasolina base de 680 a 800 kg/m³, −40 a 50 °C y hasta 10,34 MPa.",
    b_high: "Con más de 20 % de etanol, el escenario 4 puede no converger bien (§6.5.1).",
    b_custody: "El escenario 4 sirve para verificar un recibo, no para transferencia de custodia (§6.5.1).",
    steps_meta: "Pasos con las secciones de la norma; los valores intermedios van sin redondear, salvo donde la norma los redondea.",
    st_t: "Temperatura a 0,05 °C",
    st_dp: "Presión sobre la estándar",
    st_rho_t: "Densidad del agua a t",
    st_ctl: "CTL",
    st_f: "Factor de compresibilidad F",
    st_cpl: "CPL",
    st_ctpl: "CTPL redondeado",
    st_rho_tp: "Densidad a t y P",
    st_rho_prover: "Densidad en el probador",
    st_rho_measure: "Densidad en la medida de prueba",
    st_ctdw: "CTDW",
    st_ctl_ethanol: "CTL con el α60 del grado",
    st_fs: "Factor escalado Fs",
    st_phi: "Fracción ideal de etanol",
    st_iteration: "Iteración",
    st_excess_volume: "Volumen en exceso",
    st_alpha_bob: "α60 de la gasolina base",
    st_alpha_excess: "α en exceso",
    st_alpha_bge: "α60 de la mezcla",
    st_fs_blend: "Fs de la mezcla",
};

static EN: FluidsTexts = FluidsTexts {
    title: "Water and ethanol",
    hint: "Pick the fluid. Base, temperature and pressure apply to all three.",
    mode: "Fluid",
    mode_water: "Water",
    mode_ethanol: "Ethanol",
    mode_blend: "Gasoline blend",
    cite_water: "API MPMS 11.4.1-2018 §6 and Table 2",
    cite_ethanol: "API MPMS 11.3.3-2019 §4, §5 and Annex E; MPMS 11.1-2004 (special application)",
    cite_blend: "API MPMS 11.3.4-2019 §5 and §6.5 (scenario 4); MPMS 11.1-2004",
    calc: "Calculation",
    calc_density: "Density and CTPL",
    calc_ctdw: "Prover CTDW",
    base: "Base",
    t: "Temperature",
    t_unit: "Temperature unit",
    p: "Gauge pressure",
    baro: "Barometric pressure",
    baro_short: "barometer",
    baro_hint: "Leave empty for the standard atmosphere (101.325 kPa).",
    v: "Observed volume",
    v_hint: "Optional, in any unit: the result comes out in the same one.",
    t_prover: "Prover temperature",
    t_measure: "Test measure temperature",
    grade: "Grade",
    grade_99: "99+ % (under 1 % denaturant)",
    grade_95: "95 to 99 %",
    density: "Density (optional)",
    d_base: "at base",
    d_obs: "observed at t and P",
    d_hint: "In any unit: the other one comes out in the same.",
    pct: "Nominal ethanol (% by volume)",
    pct_short: "Nominal ethanol",
    known: "Data you have",
    known_blend: "Scenario 4: nominal % and blend ρ",
    known_bob: "Nominal % and gasoline base ρ",
    rho_e: "Ethanol at 60 °F (kg/m³)",
    rho_m: "Blend at 60 °F (kg/m³)",
    rho_bob_in: "Gasoline base at 60 °F (kg/m³)",
    scenario_hint: "With the blend density, the gasoline base density is found by iteration (scenario 4).",
    results: "Results",
    empty: "Enter the data to see the result.",
    reported: "Reported",
    props_head: "Blend",
    factors_head: "Factors",
    t_used: "Temperature",
    rho_t: "Density at t",
    rho_base: "Density at",
    rho_tp: "Density at t and P",
    volume_base: "Volume at",
    t_prover_used: "In the prover",
    t_measure_used: "In the test measure",
    rho_prover: "Prover density",
    rho_measure: "Test measure density",
    density_tp: "Density at t and P",
    density_at_base: "Density at",
    phi: "Ideal ethanol fraction",
    rho_bob: "Gasoline base at 60 °F",
    excess_volume: "Excess volume",
    volume_percent: "Ethanol in the blend (vol. %)",
    alpha_bob: "Gasoline base α60",
    alpha_excess: "Excess α",
    alpha_bge: "Blend α60",
    observed: "obs.",
    standard_atm: "standard atmosphere",
    convergence: "convergence",
    missing: "Missing",
    bad_values: "Check the data: pressure, volume and densities cannot be negative, and ethanol % goes from 0 to 100.",
    invalid: "The standard does not define this case: check the temperature and densities.",
    too_much_pressure: "At this pressure the pressure factor is zero or negative: check the pressure (MPMS 11.3.3 Annex E goes up to 15 MPa).",
    not_positive: "Volumes and densities must be greater than zero.",
    water_temp: "Water goes from 0 to 100 °C: outside that it is not liquid at atmospheric pressure (MPMS 11.4.1, scope in §5).",
    water_pressure: "Check the pressure: it is over ten times the 10 000 kPa the standard allows (MPMS 11.4.1 §5).",
    w_temp: "The water density equation holds from 1 to 40 °C. Outside that range the standard recommends IAPWS-95 (§5).",
    w_bias: "Above about 800 kPa, the water CPL starts to drift from IAPWS (§6.4).",
    w_prange: "The water pressure correction holds up to 10 000 kPa gauge (§5).",
    w_ctdw_range: "A temperature is outside 1 to 40 °C, the equation's range (§5).",
    e_annex: "The Annex E compressibility holds from −40 to 60 °C and 0 to 15 MPa (2200 psi).",
    b_scope: "Outside the scope of 11.3.4 (§1.2): 0 to 95 % ethanol, gasoline base of 680 to 800 kg/m³, −40 to 50 °C and up to 10.34 MPa.",
    b_high: "Above 20 % ethanol, scenario 4 may not converge well (§6.5.1).",
    b_custody: "Scenario 4 is for checking a receipt, not for custody transfer (§6.5.1).",
    steps_meta: "Steps with the standard's sections; intermediate values are unrounded, except where the standard rounds them.",
    st_t: "Temperature to 0.05 °C",
    st_dp: "Pressure over standard",
    st_rho_t: "Water density at t",
    st_ctl: "CTL",
    st_f: "Compressibility factor F",
    st_cpl: "CPL",
    st_ctpl: "Rounded CTPL",
    st_rho_tp: "Density at t and P",
    st_rho_prover: "Prover density",
    st_rho_measure: "Test measure density",
    st_ctdw: "CTDW",
    st_ctl_ethanol: "CTL with the grade's α60",
    st_fs: "Scaled factor Fs",
    st_phi: "Ideal ethanol fraction",
    st_iteration: "Iteration",
    st_excess_volume: "Excess volume",
    st_alpha_bob: "Gasoline base α60",
    st_alpha_excess: "Excess α",
    st_alpha_bge: "Blend α60",
    st_fs_blend: "Blend Fs",
};

static PT: FluidsTexts = FluidsTexts {
    title: "Água e etanol",
    hint: "Escolha o fluido. A base, a temperatura e a pressão valem para os três.",
    mode: "Fluido",
    mode_water: "Água",
    mode_ethanol: "Etanol",
    mode_blend: "Mistura com gasolina",
    cite_water: "API MPMS 11.4.1-2018 §6 e Tabela 2",
    cite_ethanol: "API MPMS 11.3.3-2019 §4, §5 e Anexo E; MPMS 11.1-2004 (aplicação especial)",
    cite_blend: "API MPMS 11.3.4-2019 §5 e §6.5 (cenário 4); MPMS 11.1-2004",
    calc: "Cálculo",
    calc_density: "Densidade e CTPL",
    calc_ctdw: "CTDW do provador",
    base: "Base",
    t: "Temperatura",
    t_unit: "Unidade de temperatura",
    p: "Pressão manométrica",
    baro: "Pressão barométrica",
    baro_short: "barômetro",
    baro_hint: "Vazia, usa-se a atmosfera padrão (101,325 kPa).",
    v: "Volume observado",
    v_hint: "Opcional, em qualquer unidade: o resultado sai na mesma.",
    t_prover: "Temperatura no provador",
    t_measure: "Temperatura na medida de prova",
    grade: "Grau",
    grade_99: "99+ % (desnaturante, menos de 1 %)",
    grade_95: "95 a 99 %",
    density: "Densidade (opcional)",
    d_base: "na base",
    d_obs: "observada a t e P",
    d_hint: "Em qualquer unidade: a outra sai na mesma.",
    pct: "Etanol nominal (% em volume)",
    pct_short: "Etanol nominal",
    known: "Dados que você tem",
    known_blend: "Cenário 4: % nominal e ρ da mistura",
    known_bob: "% nominal e ρ da gasolina base",
    rho_e: "Etanol a 60 °F (kg/m³)",
    rho_m: "Mistura a 60 °F (kg/m³)",
    rho_bob_in: "Gasolina base a 60 °F (kg/m³)",
    scenario_hint: "Com a densidade da mistura, a da gasolina base sai por iteração (cenário 4).",
    results: "Resultados",
    empty: "Digite os dados para ver o resultado.",
    reported: "Reportado",
    props_head: "Mistura",
    factors_head: "Fatores",
    t_used: "Temperatura",
    rho_t: "Densidade a t",
    rho_base: "Densidade a",
    rho_tp: "Densidade a t e P",
    volume_base: "Volume a",
    t_prover_used: "No provador",
    t_measure_used: "Na medida de prova",
    rho_prover: "Densidade no provador",
    rho_measure: "Densidade na medida",
    density_tp: "Densidade a t e P",
    density_at_base: "Densidade a",
    phi: "Fração ideal de etanol",
    rho_bob: "Gasolina base a 60 °F",
    excess_volume: "Volume em excesso",
    volume_percent: "Etanol na mistura (% vol.)",
    alpha_bob: "α60 da gasolina base",
    alpha_excess: "α em excesso",
    alpha_bge: "α60 da mistura",
    observed: "obs.",
    standard_atm: "atmosfera padrão",
    convergence: "convergência",
    missing: "Falta",
    bad_values: "Revise os dados: a pressão, o volume e as densidades não podem ser negativos, e o % de etanol vai de 0 a 100.",
    invalid: "A norma não define este caso: revise a temperatura e as densidades.",
    too_much_pressure: "Com esta pressão o fator de pressão sai zero ou negativo: revise a pressão (o Anexo E da MPMS 11.3.3 vai até 15 MPa).",
    not_positive: "Os volumes e as densidades têm que ser maiores que zero.",
    water_temp: "A água vai de 0 a 100 °C: fora disso não é líquida à pressão atmosférica (MPMS 11.4.1, alcance no §5).",
    water_pressure: "Confira a pressão: passa de dez vezes os 10 000 kPa que a norma admite (MPMS 11.4.1 §5).",
    w_temp: "A equação de densidade da água vale de 1 a 40 °C. Fora dessa faixa a norma recomenda IAPWS-95 (§5).",
    w_bias: "Acima de uns 800 kPa, o CPL da água começa a se desviar da IAPWS (§6.4).",
    w_prange: "A correção de pressão da água vale até 10 000 kPa manométricos (§5).",
    w_ctdw_range: "Alguma temperatura fica fora de 1 a 40 °C, a faixa da equação (§5).",
    e_annex: "A compressibilidade do Anexo E vale de −40 a 60 °C e de 0 a 15 MPa (2200 psi).",
    b_scope: "Fora do escopo da 11.3.4 (§1.2): 0 a 95 % de etanol, gasolina base de 680 a 800 kg/m³, −40 a 50 °C e até 10,34 MPa.",
    b_high: "Com mais de 20 % de etanol, o cenário 4 pode não convergir bem (§6.5.1).",
    b_custody: "O cenário 4 serve para verificar um recebimento, não para transferência de custódia (§6.5.1).",
    steps_meta: "Passos com as seções da norma; os valores intermediários vão sem arredondar, salvo onde a norma os arredonda.",
    st_t: "Temperatura a 0,05 °C",
    st_dp: "Pressão acima da padrão",
    st_rho_t: "Densidade da água a t",
    st_ctl: "CTL",
    st_f: "Fator de compressibilidade F",
    st_cpl: "CPL",
    st_ctpl: "CTPL arredondado",
    st_rho_tp: "Densidade a t e P",
    st_rho_prover: "Densidade no provador",
    st_rho_measure: "Densidade na medida de prova",
    st_ctdw: "CTDW",
    st_ctl_ethanol: "CTL com o α60 do grau",
    st_fs: "Fator escalado Fs",
    st_phi: "Fração ideal de etanol",
    st_iteration: "Iteração",
    st_excess_volume: "Volume em excesso",
    st_alpha_bob: "α60 da gasolina base",
    st_alpha_excess: "α em excesso",
    st_alpha_bge: "α60 da mistura",
    st_fs_blend: "Fs da mistura",
};

/// Parámetros del enlace (`?pantalla=agua-etanol&…`): `modo` (`agua`, `etanol`, `mezcla`),
/// `base` (`60F`, `15C`, `20C`), `t`, `ut` (`C`, `F`), `p`, `up` (`kpa`, `psi`, `bar`), `v`,
/// `calc` (`densidad`, `ctdw`), `baro`, `tp`, `tm`, `grado` (`99`, `95`), `d`, `td`
/// (`base`, `obs`), `pct`, `de`, `dm` y `conocida` (`mezcla`, `bob`, `esc1`, `esc2`, `esc3`). Los
/// escenarios 1 a 3 suman `ve`, `te` y `pe` (etanol), `vb`, `tb`, `pb` y `db` (gasolina base) y
/// `dobs` (densidad de la mezcla a t y P). Un valor que no sirve se ignora y se reporta por su
/// nombre.
pub const FLUIDS_LINK_PARAMS: [&str; 26] = [
    "modo", "base", "t", "ut", "p", "up", "v", "calc", "baro", "tp", "tm", "grado", "d", "td",
    "pct", "de", "dm", "conocida", "ve", "te", "pe", "vb", "tb", "pb", "db", "dobs",
];

impl FluidsForm {
    /// Datos borrados para escribir otro caso; quedan el modo, las unidades y las opciones.
    pub fn cleared(&self) -> Self {
        Self {
            t: String::new(),
            p: String::new(),
            v: String::new(),
            baro: String::new(),
            t_prover: String::new(),
            t_measure: String::new(),
            d: String::new(),
            pct: String::new(),
            rho_e: String::new(),
            rho_m: String::new(),
            v_e: String::new(),
            t_e: String::new(),
            p_e: String::new(),
            v_b: String::new(),
            t_b: String::new(),
            p_b: String::new(),
            rho_b: String::new(),
            rho_obs: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Agua y etanol (lo lee `fluids_from_query`).
    pub fn to_query(&self) -> String {
        build_query(&[
            ("pantalla", "agua-etanol"),
            ("modo", &self.mode),
            ("base", &self.base),
            ("t", &self.t),
            ("ut", &self.t_unit),
            ("p", &self.p),
            ("up", &self.p_unit),
            ("v", &self.v),
            ("calc", &self.w_calc),
            ("baro", &self.baro),
            ("tp", &self.t_prover),
            ("tm", &self.t_measure),
            ("grado", &self.grade),
            ("d", &self.d),
            ("td", &self.d_kind),
            ("pct", &self.pct),
            ("de", &self.rho_e),
            ("dm", &self.rho_m),
            ("conocida", &self.known),
            ("ve", &self.v_e),
            ("te", &self.t_e),
            ("pe", &self.p_e),
            ("vb", &self.v_b),
            ("tb", &self.t_b),
            ("pb", &self.p_b),
            ("db", &self.rho_b),
            ("dobs", &self.rho_obs),
        ])
    }
}

pub fn fluids_from_query(query: &str) -> (FluidsForm, Vec<&'static str>) {
    let mut f = FluidsForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = FLUIDS_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let choice: Option<&[&str]> = match name {
            "modo" => Some(&["agua", "etanol", "mezcla"]),
            "base" => Some(&["60F", "15C", "20C"]),
            "ut" => Some(&["C", "F"]),
            "up" => Some(&["kpa", "psi", "bar"]),
            "calc" => Some(&["densidad", "ctdw"]),
            "grado" => Some(&["99", "95"]),
            "td" => Some(&["base", "obs"]),
            "conocida" => Some(&["mezcla", "bob", "esc1", "esc2", "esc3"]),
            _ => None,
        };
        let ok = match choice {
            Some(allowed) => {
                let u = if matches!(name, "base" | "ut") {
                    v.to_uppercase()
                } else {
                    v.to_lowercase()
                };
                let ok = allowed.contains(&u.as_str());
                if ok {
                    match name {
                        "modo" => f.mode = u,
                        "base" => f.base = u,
                        "ut" => f.t_unit = u,
                        "up" => f.p_unit = u,
                        "calc" => f.w_calc = u,
                        "grado" => f.grade = u,
                        "td" => f.d_kind = u,
                        _ => f.known = u,
                    }
                }
                ok
            }
            None => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match name {
                        "t" => f.t = v,
                        "p" => f.p = v,
                        "v" => f.v = v,
                        "baro" => f.baro = v,
                        "tp" => f.t_prover = v,
                        "tm" => f.t_measure = v,
                        "d" => f.d = v,
                        "pct" => f.pct = v,
                        "de" => f.rho_e = v,
                        "ve" => f.v_e = v,
                        "te" => f.t_e = v,
                        "pe" => f.p_e = v,
                        "vb" => f.v_b = v,
                        "tb" => f.t_b = v,
                        "pb" => f.p_b = v,
                        "db" => f.rho_b = v,
                        "dobs" => f.rho_obs = v,
                        _ => f.rho_m = v,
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
        // No se calcula con datos a medias (README, «Enlaces»).
        f.t.clear();
        f.t_prover.clear();
        f.t_measure.clear();
        f.t_e.clear();
    }
    (f, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(rows: &[Row], unit: &str) -> Row {
        rows.iter()
            .find(|r| r.unit.starts_with(unit))
            .unwrap_or_else(|| panic!("sin {unit}"))
            .clone()
    }

    #[test]
    fn water_example_8_1_from_link() {
        let (f, p) =
            fluids_from_query("?modo=agua&base=60F&t=78&ut=F&p=284&up=psi&baro=13.696&v=100");
        assert!(p.is_empty(), "{p:?}");
        let Ok(FluidsResult::Water(r)) = f.compute() else {
            panic!("sin resultado")
        };
        let rows = water_rows(Lang::Es, &f, &r);
        assert_eq!(get(&rows, "Temperatura").rounded, "25,55");
        assert_eq!(get(&rows, "Δp").rounded, "1951");
        assert_eq!(get(&rows, "Densidad a t (").rounded, "996,903");
        assert_eq!(get(&rows, "CTL").rounded, "0,997885");
        assert_eq!(get(&rows, "CPL").rounded, "1,000880");
        assert_eq!(get(&rows, "CTPL").rounded, "0,998763");
        assert_eq!(get(&rows, "Densidad a t y P").rounded, "997,780");
        assert_eq!(get(&rows, "Volumen a 60 °F").rounded, "99,876");
        assert_eq!(water_steps(Lang::En, &f, &r).len(), 8);
    }

    #[test]
    fn ctdw_example_8_4() {
        let (f, _) = fluids_from_query("?modo=agua&calc=ctdw&tp=19&tm=18.4");
        let Ok(FluidsResult::Ctdw(r)) = f.compute() else {
            panic!("sin resultado")
        };
        assert_eq!(get(&ctdw_rows(Lang::En, &r), "CTDW").rounded, "1.000116");
    }

    #[test]
    fn ethanol_annex_e_from_link() {
        let (f, p) =
            fluids_from_query("?modo=etanol&base=60F&t=85&ut=F&p=1500&up=psi&v=10000&grado=99");
        assert!(p.is_empty(), "{p:?}");
        let Ok(FluidsResult::Ethanol(r)) = f.compute() else {
            panic!("sin resultado")
        };
        let rows = ethanol_rows(Lang::Es, &f, &r);
        assert_eq!(get(&rows, "CTL").rounded, "0,98496");
        assert_eq!(get(&rows, "CPL").raw, "1,0114444");
        assert_eq!(get(&rows, "CTPL").rounded, "0,99623");
        assert_eq!(get(&rows, "Volumen").rounded, "9962,300");
        assert_eq!(ethanol_steps(Lang::Pt, &f, &r).len(), 4);
    }

    /// Decimales de la densidad según la Tabla 1 de 11.3.3: 5 en lb/gal y g/cm³, 2 en kg/m³.
    #[test]
    fn ethanol_density_decimals_follow_table_1() {
        for (q, unit, want) in [
            (
                "base=60F&t=85&ut=F&d=6.6322&td=base",
                "Densidad a t y P",
                "6,53245",
            ),
            (
                "base=15C&t=30&ut=C&d=0.79351&td=base",
                "Densidad a t y P",
                "0,78063",
            ),
            (
                "base=15C&t=30&ut=C&d=793.51&td=base",
                "Densidad a t y P",
                "780,63",
            ),
            (
                "base=60F&t=85&ut=F&d=6.5325&td=obs",
                "Densidad a 60 °F",
                "6,63225",
            ),
        ] {
            let (f, p) = fluids_from_query(&format!("?modo=etanol&{q}"));
            assert!(p.is_empty(), "{p:?}");
            let Ok(FluidsResult::Ethanol(r)) = f.compute() else {
                panic!("sin resultado")
            };
            assert_eq!(
                get(&ethanol_rows(Lang::Es, &f, &r), unit).rounded,
                want,
                "{q}"
            );
        }
    }

    #[test]
    fn water_limits_say_which_one() {
        let run = |q: &str| fluids_from_query(q).0.compute();
        assert_eq!(
            run("?modo=agua&calc=ctdw&tp=-50&tm=200"),
            Err(FluidsProblem::WaterTemperature)
        );
        assert_eq!(
            run("?modo=agua&t=20&p=1000000000000"),
            Err(FluidsProblem::WaterPressure)
        );
        assert_eq!(run("?modo=agua&t=20&p=-1"), Err(FluidsProblem::BadValues));
    }

    #[test]
    fn blend_scenario_4_from_link() {
        let (f, p) = fluids_from_query(
            "?modo=mezcla&base=60F&t=53&ut=F&p=75&up=psi&v=99.613&pct=10&de=788&dm=753",
        );
        assert!(p.is_empty(), "{p:?}");
        let Ok(FluidsResult::Blend(r)) = f.compute() else {
            panic!("sin resultado")
        };
        let (props, fac) = blend_rows(Lang::En, &f, &r);
        assert_eq!(get(&props, "Gasoline base").rounded, "750.360");
        assert_eq!(get(&fac, "CTPL").raw, "1.0055169");
        assert_eq!(get(&fac, "Volume at").rounded, "100.163");
        assert!(r.warnings.is_empty());
        let st = blend_steps(Lang::Es, &f, &r);
        assert!(st.iter().any(|s| s.what == "Iteración 1"));
    }

    #[test]
    fn blend_known_base_and_other_base() {
        // §5.3: φ 0,492, BOB 781, 57 °F, 30 psig, base 20 °C → 99,926 m³ pasan a 100,652.
        let (f, _) = fluids_from_query(
            "?modo=mezcla&base=20C&t=57&ut=F&p=30&up=psi&v=99.926&pct=49.2&dm=781&conocida=bob",
        );
        let Ok(FluidsResult::Blend(r)) = f.compute() else {
            panic!("sin resultado")
        };
        assert!(r.scenario.is_none());
        assert!((r.volume_base.unwrap() - 100.652).abs() < 2e-3);
    }

    #[test]
    fn problems() {
        assert!(FluidsForm::default().is_empty());
        assert_eq!(
            FluidsForm::default().compute(),
            Err(FluidsProblem::Missing("t"))
        );
        let (f, _) = fluids_from_query("?modo=mezcla&t=20&pct=10&dm=750");
        assert_eq!(f.compute(), Err(FluidsProblem::Missing("rho_e")));
        let (f, _) = fluids_from_query("?modo=agua&t=20&p=-5");
        assert_eq!(f.compute(), Err(FluidsProblem::BadValues));
        let (_, p) = fluids_from_query("?modo=aceite&base=10C&t=abc");
        assert_eq!(p, vec!["modo", "base", "t"]);
    }

    /// Los pasos en inglés y portugués no llevan palabras en español en las citas ni en los datos.
    #[test]
    fn steps_have_no_spanish_words_in_english_or_portuguese() {
        let (f, _) =
            fluids_from_query("?modo=agua&base=60F&t=78&ut=F&p=284&up=psi&baro=13.696&v=100");
        let Ok(FluidsResult::Water(r)) = f.compute() else {
            panic!("sin resultado")
        };
        let (e, _) = fluids_from_query("?modo=etanol&base=60F&t=85&ut=F&p=1500&up=psi&v=10000");
        let Ok(FluidsResult::Ethanol(er)) = e.compute() else {
            panic!("sin resultado")
        };
        for lang in [Lang::En, Lang::Pt] {
            let all = water_steps(lang, &f, &r)
                .into_iter()
                .chain(ethanol_steps(lang, &e, &er));
            for st in all {
                for w in [" y ", "Ec.", "Tabla", "paso"] {
                    assert!(!st.section.contains(w), "{lang:?}: «{w}» en {}", st.section);
                }
            }
        }
    }
}
