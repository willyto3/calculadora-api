//! Cálculos de ASTM D1298-24 (API MPMS 9.1), §10: corrección de la lectura de un
//! hidrómetro de vidrio y paso a la temperatura base.
//!
//! Porte a Rust de la calculadora verificada `d1298_calc.py` del equipo:
//!
//! - lectura + corrección de menisco + corrección del certificado (§10, pasos previos);
//! - paso 1: lectura a kg/m³ (Ec. 2 o 3);
//! - paso 2: corrección por dilatación térmica del vidrio, HYC (Ec. 4, 5 o 6);
//! - paso 3: densidad corregida por vidrio (Ec. 7);
//! - paso 4a/4b/4c (base 60 °F): a DR (Ec. 8), MPMS 11.1-2004 §11.1.6.2 y a °API (Ec. 9);
//! - paso 5 (base 15/20 °C): MPMS 11.1-2004 §11.1.7.2.
//!
//! La presión se toma atmosférica (0 psig), como indica la norma. Los intermedios no se
//! redondean; el reporte (§11) redondea a 0.1 °API, 0.0001 de DR o 0.1 kg/m³.

use crate::mpms11_1::{self, Group, OutOfRange, PressureUnit, RangeError, Result};

/// Densidad del agua usada en las Ec. 2, 3 y 8, kg/m³.
pub const RHO_WATER: f64 = 999.016;

/// Escala del hidrómetro (unidad de la lectura).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingUnit {
    /// Gravedad API.
    Api,
    /// Densidad relativa 60/60 °F.
    RelativeDensity,
    /// Densidad en kg/m³.
    KgM3,
}

/// Temperatura de referencia del hidrómetro y de la base de cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    F60,
    C15,
    C20,
}

impl Base {
    pub fn label(self) -> &'static str {
        match self {
            Base::F60 => "60 °F",
            Base::C15 => "15 °C",
            Base::C20 => "20 °C",
        }
    }

    /// Temperatura base en °C (solo para bases métricas).
    pub fn celsius(self) -> Option<f64> {
        match self {
            Base::F60 => None,
            Base::C15 => Some(15.0),
            Base::C20 => Some(20.0),
        }
    }
}

/// Ec. 2: °API → kg/m³.
pub fn api_to_kgm3(api: f64) -> f64 {
    141.5 * RHO_WATER / (131.5 + api)
}

/// Ec. 3: DR → kg/m³.
pub fn dr_to_kgm3(dr: f64) -> f64 {
    dr * RHO_WATER
}

/// Ec. 8: kg/m³ → DR.
pub fn kgm3_to_dr(rho: f64) -> f64 {
    rho / RHO_WATER
}

/// Ec. 1 / Ec. 9: DR 60/60 °F → °API.
pub fn dr_to_api(dr: f64) -> f64 {
    141.5 / dr - 131.5
}

/// Ec. 4, 5 y 6: corrección por dilatación térmica del vidrio (HYC).
///
/// `t` es la temperatura observada en °F para base 60 °F y en °C para 15/20 °C.
pub fn hyc(t: f64, base: Base) -> f64 {
    match base {
        Base::F60 => {
            let d = t - 60.0;
            1.0 - 0.00001278 * d - 0.0000000062 * d * d
        }
        Base::C15 | Base::C20 => {
            let d = t - if base == Base::C15 { 15.0 } else { 20.0 };
            1.0 - 0.000023 * d - 0.00000002 * d * d
        }
    }
}

/// Ec. 10 (§10.5): lectura de un hidrómetro cuya escala tiene como referencia `t_cal` (°C),
/// llevada a la escala de referencia `r` (°C), la de la base. Se aplica a la lectura ya
/// corregida por menisco y certificado, antes del HYC. El término cuadrático va como en la
/// norma (restando dentro del corchete).
pub fn calibration_temperature_correction(rho_t: f64, t_cal: f64, r: f64) -> f64 {
    let d = t_cal - r;
    rho_t / (1.0 - (23e-6 * d - 2e-8 * d * d))
}

/// Entrada del cálculo de §10.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    /// Lectura observada del hidrómetro.
    pub reading: f64,
    pub unit: ReadingUnit,
    /// Temperatura observada promedio: °F si la base es 60 °F, °C si es 15/20 °C.
    pub t: f64,
    pub base: Base,
    /// Corrección de menisco (líquidos opacos), en la unidad de la lectura.
    pub meniscus: f64,
    /// Corrección del certificado de calibración, en la unidad de la lectura.
    pub cert_correction: f64,
    /// Grupo de MPMS 11.1 para el paso a base.
    pub group: Group,
    /// Temperatura de referencia de la escala del hidrómetro, °C, cuando no es la de la base
    /// (§10.5, Ec. 10). Solo para lecturas en kg/m³ con base de 15 o 20 °C. `None`: la escala
    /// es la de la base.
    pub scale_ref: Option<f64>,
}

/// Resultado paso a paso de §10 (sin redondear).
#[derive(Debug, Clone, PartialEq)]
pub struct Steps {
    pub corrected_reading: f64,
    /// Con otra temperatura de referencia de la escala: la lectura llevada a la de la base
    /// (Ec. 10), en kg/m³.
    pub scale_corrected: Option<f64>,
    /// Paso 1: lectura en kg/m³.
    pub step1_kgm3: f64,
    /// Paso 2: HYC.
    pub step2_hyc: f64,
    /// Paso 3: kg/m³ corregidos por vidrio.
    pub step3_kgm3_hyc: f64,
    /// Paso 4a (solo base 60 °F): DR que entra a MPMS 11.1.
    pub step4a_dr: Option<f64>,
    /// Paso 4b (solo base 60 °F): DR 60/60 °F.
    pub step4b_dr60: Option<f64>,
    /// Paso 4c (solo base 60 °F y lectura en °API): °API.
    pub step4c_api60: Option<f64>,
    /// Paso 5 (solo base métrica): kg/m³ a la base.
    pub step5_kgm3_base: Option<f64>,
    /// Densidad a 60 °F, kg/m³ (de MPMS 11.1; existe en las dos vías).
    pub rho60: f64,
    /// VCF (CTPL) de la condición observada a la base, redondeado a 5 decimales.
    pub vcf_rounded: f64,
    pub subgroup: mpms11_1::Subgroup,
    pub converged: bool,
}

/// Aplica §10.2–10.4 con el paso a base de MPMS 11.1-2004.
pub fn calculate(input: &Input) -> Result<Steps> {
    let lect = input.reading + input.meniscus + input.cert_correction;
    if !lect.is_finite() || (input.unit == ReadingUnit::Api && lect <= -131.5) {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let scale_corrected = match (input.scale_ref, input.unit, input.base.celsius()) {
        (None, _, _) => None,
        (Some(t_scale), ReadingUnit::KgM3, Some(base_c)) if t_scale.is_finite() => {
            Some(calibration_temperature_correction(lect, t_scale, base_c))
        }
        _ => return Err(OutOfRange(RangeError::InvalidReading)),
    };
    let rho = match input.unit {
        ReadingUnit::Api => api_to_kgm3(lect),
        ReadingUnit::RelativeDensity => dr_to_kgm3(lect),
        ReadingUnit::KgM3 => scale_corrected.unwrap_or(lect),
    };
    let h = hyc(input.t, input.base);
    let rho_h = rho * h;
    let mut steps = Steps {
        corrected_reading: lect,
        scale_corrected,
        step1_kgm3: rho,
        step2_hyc: h,
        step3_kgm3_hyc: rho_h,
        step4a_dr: None,
        step4b_dr60: None,
        step4c_api60: None,
        step5_kgm3_base: None,
        rho60: f64::NAN,
        vcf_rounded: f64::NAN,
        subgroup: mpms11_1::Subgroup::Crude,
        converged: true,
    };
    match input.base.celsius() {
        None => {
            // Pasos 4a–4c: MPMS 11.1-2004 §11.1.6.2 con DR y °F.
            steps.step4a_dr = Some(kgm3_to_dr(rho_h));
            let r = mpms11_1::type2(rho_h, input.t, 0.0, input.group, None)?;
            let dr60 = mpms11_1::kgm3_to_dr(r.rho60);
            steps.step4b_dr60 = Some(dr60);
            if input.unit == ReadingUnit::Api {
                steps.step4c_api60 = Some(dr_to_api(dr60));
            }
            steps.rho60 = r.rho60;
            steps.vcf_rounded = r.factors.ctpl_rounded;
            steps.subgroup = r.factors.subgroup;
            steps.converged = r.converged;
        }
        Some(base_c) => {
            // Paso 5: MPMS 11.1-2004 §11.1.7.2 con kg/m³ y °C.
            let r = mpms11_1::type2m(
                rho_h,
                input.t,
                base_c,
                0.0,
                PressureUnit::Kpa,
                input.group,
                None,
            )?;
            steps.step5_kgm3_base = Some(r.rho_base);
            steps.rho60 = r.rho60;
            steps.vcf_rounded = r.ctpl_rounded;
            steps.subgroup = r.subgroup;
            steps.converged = r.converged;
        }
    }
    Ok(steps)
}
