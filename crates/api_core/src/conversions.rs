//! Conversiones de unidades de API MPMS 11.1-2004 §11.1.5.1 y paso de temperatura
//! ITS-90 → IPTS-68 (§11.1.5.3).
//!
//! Solo cambian la unidad: no llevan una densidad de una temperatura a otra. Las densidades
//! son en vacío y a 60 °F (agua a 60 °F: 999,016 kg/m³). Usan las funciones de
//! [`crate::mpms11_1`], sin repetir sus factores.

use crate::calculator::TempUnit;
use crate::d1298::ReadingUnit;
use crate::mpms11_1::{
    self as m, OutOfRange, PressureUnit, RangeError, Result, alpha_per_c_to_per_f,
    alpha_per_f_to_per_c, c_to_f, f_to_c, its90_to_ipts68_f,
};

/// Una temperatura ITS-90 en las dos unidades y su equivalente IPTS-68 (§11.1.5.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature {
    pub c: f64,
    pub f: f64,
    pub ipts68_f: f64,
    pub ipts68_c: f64,
    /// IPTS-68 − ITS-90, en °F.
    pub shift_f: f64,
    /// Dentro de −50 a 150 °C (§11.1.2.3).
    pub in_limits: bool,
}

pub fn temperature(value: f64, unit: TempUnit) -> Result<Temperature> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let f = unit.to_f(value);
    let ipts68_f = its90_to_ipts68_f(f);
    Ok(Temperature {
        c: f_to_c(f),
        f,
        ipts68_f,
        ipts68_c: f_to_c(ipts68_f),
        shift_f: ipts68_f - f,
        in_limits: (-58.0..=302.0).contains(&f),
    })
}

/// Una presión manométrica en las tres unidades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressure {
    pub psig: f64,
    pub kpa: f64,
    pub bar: f64,
    /// Dentro de 0 a 1500 psig (§11.1.2.3).
    pub in_limits: bool,
}

pub fn pressure(value: f64, unit: PressureUnit) -> Result<Pressure> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let psig = unit.to_psig(value);
    Ok(Pressure {
        psig,
        kpa: PressureUnit::Kpa.from_psig(psig),
        bar: PressureUnit::Bar.from_psig(psig),
        in_limits: (0.0..=1500.0).contains(&psig),
    })
}

/// Una densidad a 60 °F, en vacío, en las tres escalas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density60 {
    pub kgm3: f64,
    pub dr: f64,
    pub api: f64,
    /// Dentro de 610,6 a 1163,5 kg/m³ a 60 °F, el rango más amplio de §11.1.2.3 (crudo y
    /// productos; lubricantes desde 800,9).
    pub in_limits: bool,
}

pub fn density60(value: f64, unit: ReadingUnit) -> Result<Density60> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let kgm3 = match unit {
        ReadingUnit::Api if value <= -131.5 => {
            return Err(OutOfRange(RangeError::InvalidReading));
        }
        ReadingUnit::Api => m::api_to_kgm3(value),
        ReadingUnit::RelativeDensity => m::dr_to_kgm3(value),
        ReadingUnit::KgM3 => value,
    };
    if kgm3 <= 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    Ok(Density60 {
        kgm3,
        dr: m::kgm3_to_dr(kgm3),
        api: m::kgm3_to_api(kgm3),
        in_limits: (610.6..=1163.5).contains(&kgm3),
    })
}

/// El coeficiente de expansión térmica a 60 °F en 1/°F y en 1/°C.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alpha60 {
    pub per_f: f64,
    pub per_c: f64,
    /// Dentro de 230×10⁻⁶ a 930×10⁻⁶ 1/°F (§11.1.2.3).
    pub in_limits: bool,
}

/// `per_c`: el valor viene en 1/°C (si no, en 1/°F).
pub fn alpha60(value: f64, per_c: bool) -> Result<Alpha60> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let per_f = if per_c {
        alpha_per_c_to_per_f(value)
    } else {
        value
    };
    Ok(Alpha60 {
        per_f,
        per_c: alpha_per_f_to_per_c(per_f),
        in_limits: (230e-6..=930e-6).contains(&per_f),
    })
}

/// Celsius de un valor en °F; útil para mostrar.
pub fn to_c(f: f64) -> f64 {
    f_to_c(f)
}

/// Fahrenheit de un valor en °C; útil para mostrar.
pub fn to_f(c: f64) -> f64 {
    c_to_f(c)
}
