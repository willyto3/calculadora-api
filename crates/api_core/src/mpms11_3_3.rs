//! API MPMS 11.3.3 (3.ª ed., 2019): densidad y factores de corrección de volumen del etanol
//! combustible desnaturalizado.
//!
//! - CTL (§4.1 y §4.2): MPMS 11.1-2004 como aplicación especial (antes Tabla 6C o 54C) con
//!   el α60 fijo de cada grado; no hace falta la densidad.
//! - CPL (§4.3 y Anexo E): CPL = 1 / [1 − F·(P − P0)], con el factor escalado
//!   Fs = a0 + t·(a1 + t·a2) y P0 = 0 manométrica (la presión de saturación del etanol es
//!   menor que la atmosférica). En unidades USC, t en °F y F = Fs × 10⁻⁵ 1/psi; en SI, t en
//!   °C y F = Fs × 10⁻⁶ 1/MPa. Aquí se usa la forma USC si la temperatura se dio en °F y la
//!   SI si se dio en °C, como en los ejemplos del Anexo E.
//! - CTPL = CTL × CPL.
//!
//! Redondeo (§5): la cadena va sin redondear y el CTPL se redondea a 5 decimales (VCF en la
//! Tabla 1), en un solo paso y con la mitad hacia arriba (§5.2). Los volúmenes y densidades se reportan con los
//! decimales de la Tabla 1, que decide la interfaz según la unidad.

use crate::calculator::TempUnit;
use crate::mpms11_1::{self as m, Group, OutOfRange, PressureUnit, RangeError, Result};
use crate::norm::Norm;

/// Redondeo con la regla anotada para esta norma en [`Norm::rounding`] (§5.2: la mitad sube).
fn round_norm(x: f64, inc: f64) -> f64 {
    Norm::Mpms11_3_3.round(x, inc)
}

/// Coeficientes del Anexo E.2 en unidades USC: Fs en 10⁻⁵/psi con t en °F.
pub const FS_USC: [f64; 3] = [0.562_134, 1.922_83e-3, 3.980_02e-6];
/// Coeficientes del Anexo E.2 en SI: Fs en 10⁻⁶/MPa con t en °C.
pub const FS_SI: [f64; 3] = [910.46, 5.6849, 1.8703e-2];
/// MPa por psi.
const MPA_PER_PSI: f64 = 6.894_757e-3;
/// Densidad de relleno para la vía de aplicación especial: con α60 dado, el CTL no depende
/// de la densidad.
const RHO_FILLER: f64 = 790.0;

/// Grado del etanol (§1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthanolGrade {
    /// 99+ %: menos de 1 % de desnaturalizante (§4.1).
    Plus99,
    /// 95 a 99 %: 1 a 5 % de gasolina natural o gasolina (§4.2).
    From95To99,
}

impl EthanolGrade {
    pub const ALL: [EthanolGrade; 2] = [EthanolGrade::Plus99, EthanolGrade::From95To99];

    /// α60 de la norma, 1/°F.
    pub fn alpha60(self) -> f64 {
        match self {
            EthanolGrade::Plus99 => 0.000_599,
            EthanolGrade::From95To99 => 0.000_603,
        }
    }

    /// α60 en 1/°C, como lo da la norma.
    pub fn alpha60_c(self) -> f64 {
        match self {
            EthanolGrade::Plus99 => 0.001_078,
            EthanolGrade::From95To99 => 0.001_085,
        }
    }

    pub fn section(self) -> &'static str {
        match self {
            EthanolGrade::Plus99 => "§4.1",
            EthanolGrade::From95To99 => "§4.2",
        }
    }
}

/// Base de la corrección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthanolBase {
    F60,
    C15,
    C20,
}

impl EthanolBase {
    pub const ALL: [EthanolBase; 3] = [EthanolBase::F60, EthanolBase::C15, EthanolBase::C20];

    pub fn label(self) -> &'static str {
        match self {
            EthanolBase::F60 => "60 °F",
            EthanolBase::C15 => "15 °C",
            EthanolBase::C20 => "20 °C",
        }
    }
}

/// Factor escalado Fs del Anexo E.2. Con `unit = F` va en 10⁻⁵/psi (t en °F); con `C`, en
/// 10⁻⁶/MPa (t en °C).
pub fn fs(t: f64, unit: TempUnit) -> f64 {
    let a = match unit {
        TempUnit::F => FS_USC,
        TempUnit::C => FS_SI,
    };
    a[0] + t * (a[1] + t * a[2])
}

/// CPL del Anexo E con la presión manométrica en psig.
pub fn cpl(t: f64, unit: TempUnit, p_psig: f64) -> f64 {
    let f = fs(t, unit);
    match unit {
        TempUnit::F => 1.0 / (1.0 - f * 1e-5 * p_psig),
        TempUnit::C => 1.0 / (1.0 - f * 1e-6 * p_psig * MPA_PER_PSI),
    }
}

/// CTL de MPMS 11.1-2004 como aplicación especial con el α60 del grado.
///
/// Con base 60 °F usa el α en 1/°F (§11.1.6.1); con base 15 o 20 °C, el α en 1/°C de la
/// norma pasado a 1/°F (§11.1.7.1), como en los ejemplos de §4.1 y §4.2. Los dos valores de
/// la norma no son exactamente iguales (0,001078 / 1,8 = 0,00059889).
pub fn ctl(grade: EthanolGrade, t: f64, unit: TempUnit, base: EthanolBase) -> Result<f64> {
    let t_f = unit.to_f(t);
    m::check_t_p(t_f, 0.0)?;
    match base {
        EthanolBase::F60 => {
            let alpha = Some(grade.alpha60());
            Ok(m::type1(RHO_FILLER, t_f, 0.0, Group::Product, alpha)?.ctl)
        }
        EthanolBase::C15 | EthanolBase::C20 => {
            let alpha = Some(grade.alpha60_c() / 1.8);
            let base_c = if base == EthanolBase::C15 { 15.0 } else { 20.0 };
            let r = m::type1m(
                RHO_FILLER,
                base_c,
                unit.to_c(t),
                0.0,
                PressureUnit::Psig,
                Group::Product,
                alpha,
            )?;
            Ok(r.ctl)
        }
    }
}

/// Datos del modo Etanol.
#[derive(Debug, Clone, PartialEq)]
pub struct EthanolInput {
    pub grade: EthanolGrade,
    pub t: f64,
    pub t_unit: TempUnit,
    /// Presión manométrica.
    pub p: f64,
    pub p_unit: PressureUnit,
    pub base: EthanolBase,
    /// Volumen observado a t y P (GOV); `None` si no se calcula.
    pub volume: Option<f64>,
    /// Densidad a la base, para llevarla a t y P; `None` si no se da.
    pub density_base: Option<f64>,
    /// Densidad observada a t y P, para llevarla a la base; `None` si no se da.
    pub density_observed: Option<f64>,
}

/// Resultado del modo Etanol.
#[derive(Debug, Clone, PartialEq)]
pub struct Ethanol {
    /// α60 usado, 1/°F.
    pub alpha60: f64,
    pub ctl_raw: f64,
    pub ctl: f64,
    /// Fs del Anexo E (10⁻⁵/psi o 10⁻⁶/MPa, según la unidad de temperatura).
    pub fs: f64,
    pub cpl_raw: f64,
    pub ctpl_raw: f64,
    /// CTPL a 5 decimales.
    pub ctpl: f64,
    /// GSV = GOV × CTPL (redondeado a 5), sin redondear el volumen.
    pub volume_base: Option<f64>,
    /// Densidad a t y P = densidad base × CTPL.
    pub density_tp: Option<f64>,
    /// Densidad a la base = densidad observada / CTPL.
    pub density_base: Option<f64>,
    /// Con presión, la temperatura o la presión quedan fuera del Anexo E (−40 a 60 °C, 0 a
    /// 15 MPa o 2200 psi). Sin presión el CPL es 1 y §1.2 admite cualquier temperatura.
    pub outside_annex_e: bool,
}

/// Cero o más (un volumen de 0 da 0).
fn non_negative(x: Option<f64>) -> Result<Option<f64>> {
    match x {
        Some(v) if v.is_finite() && v >= 0.0 => Ok(Some(v)),
        Some(_) => Err(OutOfRange(RangeError::InvalidReading)),
        None => Ok(None),
    }
}

fn positive(x: Option<f64>) -> Result<Option<f64>> {
    match x {
        Some(v) if v.is_finite() && v > 0.0 => Ok(Some(v)),
        Some(_) => Err(OutOfRange(RangeError::InvalidReading)),
        None => Ok(None),
    }
}

/// CTL, CPL y CTPL del etanol combustible (§4 y Anexo E).
pub fn ethanol(input: &EthanolInput) -> Result<Ethanol> {
    if !input.t.is_finite() || !input.p.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if input.p < 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let p_psig = input.p_unit.to_psig(input.p);
    let ctl_raw = ctl(input.grade, input.t, input.t_unit, input.base)?;
    let fs = fs(input.t, input.t_unit);
    let cpl_raw = cpl(input.t, input.t_unit, p_psig);
    let ctpl_raw = ctl_raw * cpl_raw;
    // Con una presión enorme el CPL deja de tener sentido (cero o negativo): no hay resultado.
    if cpl_raw.is_nan() || cpl_raw <= 0.0 {
        return Err(OutOfRange(RangeError::Pressure { p_psig }));
    }
    let ctpl = round_norm(ctpl_raw, 1e-5);
    let t_c = input.t_unit.to_c(input.t);
    // §1.2 da el tope en las dos unidades y no son iguales (15 MPa son 2176 psi): vale el mayor.
    let over = p_psig > 2200.0 + 1e-9;
    let outside_annex_e = p_psig > 0.0 && (!(-40.0..=60.0).contains(&t_c) || over);
    Ok(Ethanol {
        alpha60: match input.base {
            EthanolBase::F60 => input.grade.alpha60(),
            _ => input.grade.alpha60_c() / 1.8,
        },
        ctl_raw,
        ctl: round_norm(ctl_raw, 1e-5),
        fs,
        cpl_raw,
        ctpl_raw,
        ctpl,
        volume_base: non_negative(input.volume)?.map(|v| v * ctpl),
        density_tp: positive(input.density_base)?.map(|d| d * ctpl),
        density_base: positive(input.density_observed)?.map(|d| d / ctpl),
        outside_annex_e,
    })
}
