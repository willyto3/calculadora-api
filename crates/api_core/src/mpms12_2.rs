//! API MPMS 12.2 (2.ª ed., 2021): cantidades por medición dinámica. Tiquete de medición con el
//! método discreto (§4, §10 y §11) y repetibilidad de una prueba de medidor (§12.3).
//!
//! Tiquete (método discreto: un solo cálculo con los promedios ponderados por flujo del tiquete):
//!
//! - IV = MRc − MRo (Ec. 10), o el IV que da el computador de flujo.
//! - GSV = IV × MF × CTL × CPL (Ec. 13), con CTL y CPL de MPMS 11.1 por separado.
//! - CSW = 1 − %S&W/100 (Ec. 3); NSV = GSV × CSW (Ec. 17); SWV = GSV − NSV (Ec. 18).
//!
//! Redondeo (§6.2.2 y §7): en un solo paso, 5 o más sube. CTL y CPL a 6 decimales, CSW a 5, MF
//! a 4 y %S&W a 3 (Tabla 7); volúmenes del tiquete a 0,01 bbl o 0,001 m³ (Tabla 8). En el
//! método discreto cada factor entra redondeado y cada volumen se redondea antes del siguiente,
//! como en el ejemplo D.1 y la Tabla B.1. La densidad base ponderada (RHObWA) va sin redondear;
//! la de precio (0,1 kg/m³ o 0,1 °API) no entra en ningún cálculo (§8).
//!
//! El método continuo (cálculo en cada ciclo del computador de flujo) no está: su resultado
//! difiere del discreto dentro de la tolerancia de §4.3.

use crate::calculator::{self, BaseKind, LineInput, TempUnit, VcfInput};
use crate::d1298::{Base, ReadingUnit};
use crate::mpms11_1::{self, Group, OutOfRange, PressureUnit, RangeError, Result};
use crate::norm::{Cite, Cited, Norm};

/// Redondeo de MPMS 12.2 (§6.2.2): la mitad sube.
fn round_half_up(x: f64, inc: f64) -> f64 {
    Norm::Mpms12_2.round(x, inc)
}

/// De dónde sale la densidad del tiquete.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TicketDensity {
    /// Densidad a la base (RHObWA) ya calculada: °API o densidad relativa con 60 °F, kg/m³ a
    /// 15 o 20 °C con base métrica.
    Base { kind: BaseKind, value: f64 },
    /// Densidad observada en kg/m³ (densímetro, o hidrómetro ya corregido por el vidrio) a su
    /// temperatura y presión manométrica, en las unidades del tiquete. Se lleva a la base con
    /// MPMS 11.1 Tipo 2 o 2M (§9.2.1).
    Observed { value: f64, t: f64, p: f64 },
}

/// Datos de un tiquete de medición.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TicketInput {
    pub base: Base,
    /// Volumen indicado (IV), en bbl con 60 °F o en m³ con base métrica.
    pub iv: f64,
    /// Factor del medidor (MF); 1 si el K factor ya lo incluye.
    pub mf: f64,
    pub density: TicketDensity,
    pub group: Group,
    /// Temperatura promedio ponderada por flujo en el medidor (°F con 60 °F, °C con métrica).
    pub t: f64,
    /// Presión manométrica promedio ponderada por flujo en el medidor.
    pub p: f64,
    pub p_unit: PressureUnit,
    pub sw_percent: f64,
}

/// Resultado del tiquete. Los factores y volúmenes van redondeados como en la Tabla 7 y la
/// Tabla 8; los `_raw`, sin redondear.
#[derive(Debug, Clone, PartialEq)]
pub struct TicketResult {
    /// Densidad a la base (RHObWA), kg/m³, sin redondear.
    pub rho_base: f64,
    /// Densidad a 60 °F, kg/m³, sin redondear.
    pub rho60: f64,
    /// Densidad de precio a la base: 0,1 °API con 60 °F o 0,1 kg/m³ con base métrica.
    pub price_density: f64,
    pub ctl: f64,
    pub ctl_raw: f64,
    pub cpl: f64,
    pub cpl_raw: f64,
    pub mf: f64,
    pub csw: f64,
    pub iv: f64,
    /// Volumen bruto a condiciones del medidor, IV × MF (Ec. 12).
    pub gv: f64,
    /// Volumen estándar indicado, IV × CTL × CPL (Ec. 11).
    pub isv: f64,
    pub gsv: f64,
    pub nsv: f64,
    pub swv: f64,
    /// Factores de MPMS 11.1 sin redondear (CTPL, subgrupo, intermedios).
    pub vcf: calculator::Vcf,
}

impl TicketInput {
    fn temp_unit(&self) -> TempUnit {
        match self.base {
            Base::F60 => TempUnit::F,
            _ => TempUnit::C,
        }
    }
}

/// Incremento de los volúmenes del tiquete (Tabla 8).
pub fn volume_increment(base: Base) -> f64 {
    match base {
        Base::F60 => 0.01,
        _ => 0.001,
    }
}

/// CSW (Ec. 3) sin redondear, con el %S&W a 3 decimales.
pub fn csw(sw_percent: f64) -> f64 {
    1.0 - round_half_up(sw_percent, 0.001) / 100.0
}

/// Tiquete de medición por el método discreto (§10 y §11).
pub fn ticket(input: &TicketInput) -> Result<TicketResult> {
    let finite = [input.iv, input.mf, input.t, input.p, input.sw_percent];
    if finite.iter().any(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if input.iv < 0.0 || input.mf <= 0.0 || !(0.0..100.0).contains(&input.sw_percent) {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let t_unit = input.temp_unit();
    let (rho60, rho_base) = match input.density {
        TicketDensity::Base { kind, value } => {
            let r = calculator::rho60_from_base(kind, value, input.group)?;
            let base = match kind {
                BaseKind::Api60 => mpms11_1::api_to_kgm3(value),
                BaseKind::Rd60 => mpms11_1::dr_to_kgm3(value),
                _ => value,
            };
            (r.rho60, base)
        }
        TicketDensity::Observed { value, t, p } => {
            let r = calculator::line_to_base(&LineInput {
                value,
                unit: ReadingUnit::KgM3,
                t,
                t_unit,
                p,
                p_unit: input.p_unit,
                group: input.group,
                base: input.base,
                meter: None,
            })?;
            (r.rho60, r.rho_base)
        }
    };
    // §9.2: CTL y CPL de MPMS 11.1 por separado, de las condiciones del medidor a la base.
    let vcf = calculator::volume_correction(&VcfInput {
        rho60,
        group: input.group,
        t: input.t,
        t_unit,
        p: input.p,
        p_unit: input.p_unit,
        base: input.base,
    })?;
    let ctl = round_half_up(vcf.ctl, 1e-6);
    let cpl = round_half_up(vcf.cpl, 1e-6);
    let mf = round_half_up(input.mf, 1e-4);
    let csw_raw = csw(input.sw_percent);
    let csw = round_half_up(csw_raw, 1e-5);
    let inc = volume_increment(input.base);
    let iv = round_half_up(input.iv, inc);
    let gsv = round_half_up(iv * mf * ctl * cpl, inc);
    let nsv = round_half_up(gsv * csw, inc);
    let price_density = match input.base {
        Base::F60 => round_half_up(mpms11_1::kgm3_to_api(rho_base), 0.1),
        _ => round_half_up(rho_base, 0.1),
    };
    Ok(TicketResult {
        rho_base,
        rho60,
        price_density,
        ctl,
        ctl_raw: vcf.ctl,
        cpl,
        cpl_raw: vcf.cpl,
        mf,
        csw,
        iv,
        gv: round_half_up(iv * mf, inc),
        isv: round_half_up(iv * ctl * cpl, inc),
        gsv,
        nsv,
        swv: round_half_up(gsv - nsv, inc),
        vcf,
    })
}

/// Repetibilidad por rango fijo (§12.3, Ec. 26 a 28): (máx − mín) / mín × 100, sobre los IMF
/// o, con el método de datos promedio, sobre los pulsos de cada corrida.
#[derive(Debug, Clone, PartialEq)]
pub struct Repeatability {
    pub runs: usize,
    pub max: f64,
    pub min: f64,
    /// Rango en %, sin redondear.
    pub range_percent: f64,
    /// Promedio de las corridas, sin redondear.
    pub mean: f64,
}

pub fn repeatability(values: &[f64]) -> Result<Repeatability> {
    if values.len() < 2 || values.iter().any(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if values.iter().any(|x| *x <= 0.0) {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let max = values.iter().copied().fold(f64::MIN, f64::max);
    let min = values.iter().copied().fold(f64::MAX, f64::min);
    Ok(Repeatability {
        runs: values.len(),
        max,
        min,
        range_percent: (max - min) / min * 100.0,
        mean: values.iter().sum::<f64>() / values.len() as f64,
    })
}

/// MF por el método del factor intermedio: promedio de los IMF de las corridas (Ec. 20), a 4
/// decimales (Tabla 7).
pub fn meter_factor_from_imf(imf: &[f64]) -> Result<f64> {
    Ok(round_half_up(repeatability(imf)?.mean, 1e-4))
}

impl Cited for TicketResult {
    fn cite(&self) -> Cite {
        Norm::Mpms12_2.at("§10, Ec. 13 y 17")
    }
}

impl Cited for Repeatability {
    fn cite(&self) -> Cite {
        Norm::Mpms12_2.at("§12.3")
    }
}
