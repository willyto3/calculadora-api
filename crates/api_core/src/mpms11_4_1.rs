//! API MPMS 11.4.1 (2.ª ed., 2018): densidad del agua y factores de corrección de volumen
//! para el agua (CTL, CPL, CTPL y CTDW).
//!
//! - Densidad a 101,325 kPa (§6.2, Ec. 1, Patterson y Morris): válida de 1 a 40 °C.
//! - Densidades de referencia a 60 °F, 15 °C y 20 °C (Tabla 1).
//! - CTL = ρt / ρw,ref (Ec. 4 a 6).
//! - CPL = 1 + F·Δp, con F = k0 + k1·t + k2·t² (Ec. 7, Tanaka): de 0 a 40 °C; por encima de
//!   unos 800 kPa se nota un sesgo frente a IAPWS (§6.4).
//! - CTPL = CTL × CPL sin redondear los dos factores (Ec. 11).
//! - ρtp = ρb × CTPL (§6.6) y CTDW = ρtm / ρp (Ec. 12).
//!
//! Discriminación (§7, Tabla 2) y redondeo con la mitad hacia arriba: la temperatura en °C a
//! 0,05 (en °F, 0,1), Δp a 1 kPa, las densidades a 0,001 kg/m³ y los factores a 6
//! decimales. Los ejemplos de §8 redondean así cada término antes del siguiente paso, y
//! este módulo hace lo mismo para dar sus mismos números. F no se redondea (la Tabla 2 solo
//! dice cómo reportarlo).

use crate::calculator::TempUnit;
use crate::mpms11_1::{OutOfRange, RangeError, Result};
use crate::mpms11_5::round_half_up;

/// Densidad a t0 (Ec. 1), kg/m³.
pub const RHO0: f64 = 999.973_58;
/// Temperatura del máximo de densidad (Ec. 1), °C.
pub const T0: f64 = 3.9818;
/// Coeficientes A a E de la Ec. 1 (°C⁻¹ a °C⁻⁵).
pub const COEF: [f64; 5] = [
    7.0134e-8,
    7.926_504e-6,
    -7.575_677e-8,
    7.314_894e-10,
    -3.596_458e-12,
];
/// Coeficientes k0, k1 y k2 de la Ec. 7, en kPa⁻¹, kPa⁻¹·°C⁻¹ y kPa⁻¹·°C⁻².
pub const K: [f64; 3] = [5.074e-7, -3.26e-9, 4.16e-11];
/// Presión estándar, kPa absolutos.
pub const P_STD_KPA: f64 = 101.325;
/// kPa por psi (Ec. 9).
pub const KPA_PER_PSI: f64 = 6.894_757;
/// Presión desde la que la Ec. 7 muestra sesgo frente a IAPWS (§6.4), kPa.
pub const CPL_BIAS_KPA: f64 = 800.0;
/// Límite de presión de la Ec. 7 (§5), kPa manométricos.
pub const CPL_MAX_KPA: f64 = 10_000.0;

/// Temperatura de referencia (Tabla 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterBase {
    F60,
    C15,
    C20,
}

impl WaterBase {
    pub const ALL: [WaterBase; 3] = [WaterBase::F60, WaterBase::C15, WaterBase::C20];

    /// Densidad de referencia de la Tabla 1, kg/m³.
    pub fn density(self) -> f64 {
        match self {
            WaterBase::F60 => 999.016,
            WaterBase::C15 => 999.102,
            WaterBase::C20 => 998.206,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WaterBase::F60 => "60 °F",
            WaterBase::C15 => "15 °C",
            WaterBase::C20 => "20 °C",
        }
    }
}

/// Unidad de presión para el agua: la manométrica y la barométrica van en la misma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterPressureUnit {
    Kpa,
    Psi,
    Bar,
}

impl WaterPressureUnit {
    pub fn to_kpa(self, p: f64) -> f64 {
        match self {
            WaterPressureUnit::Kpa => p,
            WaterPressureUnit::Psi => p * KPA_PER_PSI,
            WaterPressureUnit::Bar => p * 100.0,
        }
    }

    /// Presión atmosférica estándar en esta unidad (si no se da el barómetro).
    pub fn standard(self) -> f64 {
        match self {
            WaterPressureUnit::Kpa => P_STD_KPA,
            WaterPressureUnit::Psi => 14.696,
            WaterPressureUnit::Bar => 1.013_25,
        }
    }
}

/// Densidad del agua a `t_c` (°C) y 101,325 kPa, sin redondear (Ec. 1), kg/m³.
pub fn density(t_c: f64) -> f64 {
    let dt = t_c - T0;
    let mut sum = 0.0;
    let mut pow = 1.0;
    for c in COEF {
        pow *= dt;
        sum += c * pow;
    }
    RHO0 * (1.0 - sum)
}

/// Factor de compresibilidad F a `t_c` (°C), kPa⁻¹ (Ec. 7).
pub fn compressibility(t_c: f64) -> f64 {
    K[0] + K[1] * t_c + K[2] * t_c * t_c
}

/// Temperatura en °C con la discriminación de la Tabla 2 (0,05 °C); si se leyó en °F, se
/// pasa a °C con la Ec. 2 y se redondea en un solo paso, como en §8.1 y §8.2.
pub fn temperature_c(t: f64, unit: TempUnit) -> f64 {
    round_half_up(unit.to_c(t) * 2.0, 0.1) / 2.0
}

/// Avisos que no detienen el cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterWarning {
    /// Temperatura fuera de 1 a 40 °C (§5): la norma recomienda Wagner y Pruss (IAPWS-95).
    Temperature,
    /// Presión mayor que unos 800 kPa sobre la estándar (Δp, la que entra en la Ec. 7): empieza
    /// a mostrar sesgo (§6.4).
    PressureBias,
    /// Presión manométrica mayor que 10 000 kPa, fuera del alcance de la Ec. 7 (§5).
    PressureRange,
}

/// Datos del modo Agua.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterInput {
    pub t: f64,
    pub t_unit: TempUnit,
    /// Presión manométrica.
    pub p_gauge: f64,
    /// Presión barométrica, en la misma unidad; `None` = atmósfera estándar.
    pub p_baro: Option<f64>,
    pub p_unit: WaterPressureUnit,
    pub base: WaterBase,
    /// Volumen observado a t y P (cualquier unidad); `None` si no se calcula.
    pub volume: Option<f64>,
}

/// Resultado del modo Agua, con los valores redondeados como en §8 y los crudos para seguir.
#[derive(Debug, Clone, PartialEq)]
pub struct Water {
    /// Temperatura usada, °C (a 0,05).
    pub t_c: f64,
    /// Presión absoluta, kPa, sin redondear.
    pub p_abs_kpa: f64,
    /// Δp = p − 101,325 kPa, redondeado a 1 kPa.
    pub dp_kpa: f64,
    /// ρt a 101,325 kPa: sin redondear y a 0,001 kg/m³.
    pub rho_t_raw: f64,
    pub rho_t: f64,
    /// ρ de referencia de la Tabla 1, kg/m³.
    pub rho_base: f64,
    pub ctl_raw: f64,
    pub ctl: f64,
    /// F en kPa⁻¹, sin redondear.
    pub f: f64,
    pub cpl_raw: f64,
    pub cpl: f64,
    pub ctpl_raw: f64,
    pub ctpl: f64,
    /// ρ a t y P = ρb × CTPL (Ec. 10 de §6.6), a 0,001 kg/m³.
    pub rho_tp: f64,
    /// Volumen a la base = volumen observado × CTPL, sin redondear.
    pub volume_base: Option<f64>,
    pub warnings: Vec<WaterWarning>,
}

fn finite(x: f64) -> Result<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(OutOfRange(RangeError::MissingValue))
    }
}

/// Temperatura del agua en °C (a 0,05), entre 0 y 100. Fuera de ahí el agua no es líquida a
/// presión atmosférica y la Ec. 1 (pensada para 1 a 40 °C, §5) ya no describe nada: error, no
/// solo el aviso de temperatura.
fn liquid_t_c(t: f64, unit: TempUnit) -> Result<f64> {
    let t_c = temperature_c(finite(t)?, unit);
    if (0.0..=100.0).contains(&t_c) {
        Ok(t_c)
    } else {
        Err(OutOfRange(RangeError::Temperature {
            t_f: t_c * 1.8 + 32.0,
        }))
    }
}

/// Densidad, CTL, CPL y CTPL del agua (§6.2 a §6.6).
pub fn water(input: &WaterInput) -> Result<Water> {
    let t_c = liquid_t_c(input.t, input.t_unit)?;
    let unit = input.p_unit;
    let gauge = finite(input.p_gauge)?;
    let baro = match input.p_baro {
        Some(b) => finite(b)?,
        None => unit.standard(),
    };
    if gauge < 0.0 || baro <= 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let p_abs_kpa = unit.to_kpa(gauge) + unit.to_kpa(baro);
    let dp_kpa = round_half_up(p_abs_kpa - P_STD_KPA, 1.0);
    // Más de diez veces el alcance de §5 no es una presión de este cálculo (criterio nuestro):
    // la recta de la Ec. 7 daría CPL sin sentido.
    if dp_kpa > 10.0 * CPL_MAX_KPA {
        return Err(OutOfRange(RangeError::Pressure {
            p_psig: gauge / KPA_PER_PSI,
        }));
    }
    let rho_t_raw = density(t_c);
    let rho_t = round_half_up(rho_t_raw, 0.001);
    let rho_base = input.base.density();
    let ctl_raw = rho_t / rho_base;
    let f = compressibility(t_c);
    let cpl_raw = 1.0 + f * dp_kpa;
    let ctpl_raw = ctl_raw * cpl_raw;
    let ctpl = round_half_up(ctpl_raw, 1e-6);
    let volume_base = match input.volume {
        Some(v) if v.is_finite() && v >= 0.0 => Some(v * ctpl),
        Some(_) => return Err(OutOfRange(RangeError::InvalidReading)),
        None => None,
    };
    let mut warnings = Vec::new();
    if !(1.0..=40.0).contains(&t_c) {
        warnings.push(WaterWarning::Temperature);
    }
    // El alcance de §5 es de presión manométrica; el sesgo de §6.4 se mira en Δp, que incluye el
    // barómetro (un barómetro en mbar escrito en kPa ya pasa de 800).
    if unit.to_kpa(gauge) > CPL_MAX_KPA {
        warnings.push(WaterWarning::PressureRange);
    } else if dp_kpa > CPL_BIAS_KPA {
        warnings.push(WaterWarning::PressureBias);
    }
    Ok(Water {
        t_c,
        p_abs_kpa,
        dp_kpa,
        rho_t_raw,
        rho_t,
        rho_base,
        ctl_raw,
        ctl: round_half_up(ctl_raw, 1e-6),
        f,
        cpl_raw,
        cpl: round_half_up(cpl_raw, 1e-6),
        ctpl_raw,
        ctpl,
        rho_tp: round_half_up(rho_base * ctpl, 0.001),
        volume_base,
        warnings,
    })
}

/// Resultado del CTDW (§6.7).
#[derive(Debug, Clone, PartialEq)]
pub struct Ctdw {
    /// Temperaturas usadas, °C (a 0,05).
    pub t_prover_c: f64,
    pub t_measure_c: f64,
    /// Densidades a 101,325 kPa, a 0,001 kg/m³.
    pub rho_prover: f64,
    pub rho_measure: f64,
    pub ctdw_raw: f64,
    pub ctdw: f64,
    /// Alguna temperatura queda fuera de 1 a 40 °C.
    pub out_of_range: bool,
}

/// CTDW = ρtm / ρp (Ec. 12): agua en la medida de prueba sobre agua en el probador. Fuera de 0 a
/// 100 °C es error, como en [`water`].
pub fn ctdw(t_prover: f64, t_measure: f64, unit: TempUnit) -> Result<Ctdw> {
    let tp = liquid_t_c(t_prover, unit)?;
    let tm = liquid_t_c(t_measure, unit)?;
    let rho_prover = round_half_up(density(tp), 0.001);
    let rho_measure = round_half_up(density(tm), 0.001);
    let ctdw_raw = rho_measure / rho_prover;
    Ok(Ctdw {
        t_prover_c: tp,
        t_measure_c: tm,
        rho_prover,
        rho_measure,
        ctdw_raw,
        ctdw: round_half_up(ctdw_raw, 1e-6),
        out_of_range: !(1.0..=40.0).contains(&tp) || !(1.0..=40.0).contains(&tm),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_discrimination() {
        // 78,0 °F = 25,555… °C → 25,55 °C (§8.1); 80,7 °F → 27,05 °C (§8.2).
        assert_eq!(temperature_c(78.0, TempUnit::F), 25.55);
        assert_eq!(temperature_c(80.7, TempUnit::F), 27.05);
        assert_eq!(temperature_c(83.0, TempUnit::F), 28.35);
        assert_eq!(temperature_c(12.0, TempUnit::C), 12.0);
        assert_eq!(temperature_c(12.03, TempUnit::C), 12.05);
    }
}
