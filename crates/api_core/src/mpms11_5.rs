//! API MPMS 11.5 (2009, reafirmada 2015): conversiones entre densidad, masa y volumen.
//!
//! - 11.5.1 parte de °API a 60 °F y 11.5.2 de la densidad relativa 60/60 °F: la densidad a
//!   15 °C sale con el VCF de 60 °F a 59 °F (15 °C) de MPMS 11.1, tablas 6A, 6B o 6D.
//! - 11.5.3 parte de la densidad a 15 °C: la densidad a 60 °F sale con el VCF de 15 °C a
//!   60 °F de MPMS 11.1, tablas 54A, 54B o 54D.
//!
//! Las masas pueden ser en vacío (masa verdadera, la que recomienda la norma) o en aire
//! (peso de báscula). Los volúmenes en barriles y galones son a 60 °F y usan la densidad a
//! 60 °F (11.5.1 y 11.5.2); los metros cúbicos y litros son a 15 °C y usan la densidad a
//! 15 °C (11.5.3). En vacío los dos caminos dan la misma masa. En aire depende de la densidad de
//! partida: desde °API o DR, 11.5.1 y 11.5.2 (Ec. 31 y 33) corrigen el empuje del aire a 60 °F y
//! llevan el resultado a 15 °C con el VCF, así que un volumen a 60 °F y su equivalente a 15 °C
//! pesan lo mismo; desde kg/m³ a 15 °C, 11.5.3 corrige con la densidad de cada base y difieren
//! muy poco, del orden de una parte por millón.
//!
//! El cálculo va sin redondear, como pide §5.2; solo el VCF sale redondeado a 5 decimales,
//! como lo da MPMS 11.1. [`round_half_up`] redondea al reportar (tabla 1 de la norma).
//! Las constantes son las de la norma (Anexo A) y las unidades exactas de NIST HB 44.

use crate::mpms11_1::{self as m, Group, OutOfRange, RangeError, Result, Subgroup};

/// Litros en un galón (231 in³, exacto).
pub const GAL_L: f64 = 3.785411784;
/// Litros en un barril (42 galones).
pub const BBL_L: f64 = 42.0 * GAL_L;
/// Kilogramos en una libra (exacto).
pub const LB_KG: f64 = 0.45359237;
/// Kilogramos en una tonelada corta (2000 lb), larga (2240 lb) y métrica.
pub const ST_KG: f64 = 2000.0 * LB_KG;
pub const LT_KG: f64 = 2240.0 * LB_KG;
pub const MT_KG: f64 = 1000.0;
/// Constantes de 10 cifras de 11.5.1 (Ec. 4, 12, 20 y 26): de g/mL a lb/gal y a toneladas
/// cortas, largas y métricas por barril. §5.1 las redondea a 10 cifras, y con ellas salen los
/// factores impresos hasta la última; con las unidades exactas algunos cambian en ella.
const F_LB_GAL: f64 = 8.345404452;
const F_ST_BBL: f64 = 0.1752534935;
const F_LT_BBL: f64 = 0.1564763335;
const F_MT_BBL: f64 = 0.1589872949;
/// Densidad en aire = `AIR_A`·densidad en vacío − `AIR_B` (kg/m³): aire de 1,199228 kg/m³ y
/// pesas de 8000 kg/m³ (11.5.3 §4.5).
pub const AIR_A: f64 = 1.000149926;
pub const AIR_B: f64 = 1.199407795;

/// Densidad de partida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DensityBasis {
    /// °API a 60 °F (11.5.1).
    Api60,
    /// Densidad relativa 60/60 °F (11.5.2).
    Rd60,
    /// kg/m³ a 15 °C (11.5.3).
    Kgm3At15,
}

/// Las densidades en vacío a 60 °F y a 15 °C, y el VCF que las une.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Densities {
    pub api60: f64,
    pub rd60: f64,
    /// kg/m³ a 60 °F.
    pub kgm3_60: f64,
    /// kg/m³ a 15 °C.
    pub kgm3_15: f64,
    /// VCF redondeado a 5 decimales: de 60 °F a 15 °C si se partió de 60 °F (tabla 6), o de
    /// 15 °C a 60 °F si se partió de 15 °C (tabla 54).
    pub vcf: f64,
    /// `true` si el VCF es el de 15 °C a 60 °F (11.5.3, tabla 54).
    pub vcf_from_15: bool,
    pub subgroup: Subgroup,
}

/// Densidad en aire (kg/m³) para una densidad en vacío `d` (kg/m³).
pub fn air_density(d: f64) -> f64 {
    AIR_A * d - AIR_B
}

impl Densities {
    /// Densidad en aire a 60 °F, kg/m³.
    pub fn air_60(&self) -> f64 {
        air_density(self.kgm3_60)
    }

    /// Densidad en aire a 15 °C, kg/m³. Desde °API o DR es la de 60 °F por el VCF de 60 °F a
    /// 15 °C, como en las Ec. 31 y 33 de 11.5.1 y 11.5.2 (§4.17 y §4.18); desde kg/m³ a 15 °C,
    /// la de 11.5.3 §4.5.
    pub fn air_15(&self) -> f64 {
        if self.vcf_from_15 {
            air_density(self.kgm3_15)
        } else {
            self.air_60() * self.vcf
        }
    }

    /// Densidades para la masa a 60 °F y a 15 °C, en vacío o en aire.
    fn mass_densities(&self, in_air: bool) -> (f64, f64) {
        if in_air {
            (self.air_60(), self.air_15())
        } else {
            (self.kgm3_60, self.kgm3_15)
        }
    }
}

/// Densidad en vacío (kg/m³) para una densidad en aire `da` (kg/m³).
pub fn vacuum_density(da: f64) -> f64 {
    (da + AIR_B) / AIR_A
}

/// 15 °C en °F ITS-90.
const T15_F: f64 = 59.0;
/// 60 °F en °C.
const T60_C: f64 = 15.0 + 5.0 / 9.0;

/// Densidades a 60 °F y 15 °C a partir de una de ellas, con el VCF de MPMS 11.1 del grupo.
pub fn densities(value: f64, basis: DensityBasis, group: Group) -> Result<Densities> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if value <= 0.0 && basis != DensityBasis::Api60 || value <= -131.5 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    match basis {
        DensityBasis::Api60 | DensityBasis::Rd60 => {
            let kgm3_60 = match basis {
                DensityBasis::Api60 => m::api_to_kgm3(value),
                _ => m::dr_to_kgm3(value),
            };
            // 11.5.1 §4.3: D15 = D60 × VCF de 60 °F a 59 °F (tabla 6).
            let t = m::type1(kgm3_60, T15_F, 0.0, group, None)?;
            Ok(Densities {
                api60: m::kgm3_to_api(kgm3_60),
                rd60: m::kgm3_to_dr(kgm3_60),
                kgm3_60,
                kgm3_15: kgm3_60 * t.ctpl_rounded,
                vcf: t.ctpl_rounded,
                vcf_from_15: false,
                subgroup: t.subgroup,
            })
        }
        DensityBasis::Kgm3At15 => {
            // 11.5.3 §4.2: D60 = D15 × VCF de 15 °C a 60 °F (tabla 54).
            let t = m::type1m(value, 15.0, T60_C, 0.0, m::PressureUnit::Kpa, group, None)?;
            let kgm3_60 = value * t.ctpl_rounded;
            Ok(Densities {
                api60: m::kgm3_to_api(kgm3_60),
                rd60: m::kgm3_to_dr(kgm3_60),
                kgm3_60,
                kgm3_15: value,
                vcf: t.ctpl_rounded,
                vcf_from_15: true,
                subgroup: t.subgroup,
            })
        }
    }
}

/// Unidades de cantidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QtyUnit {
    /// Barriles a 60 °F.
    Bbl60,
    /// Galones a 60 °F.
    Gal60,
    /// Metros cúbicos a 15 °C.
    M3At15,
    /// Litros a 15 °C.
    LAt15,
    /// Toneladas métricas.
    Mt,
    /// Toneladas largas.
    Lt,
    /// Toneladas cortas.
    St,
    Kg,
    Lb,
}

impl QtyUnit {
    pub const ALL: [QtyUnit; 9] = [
        QtyUnit::Bbl60,
        QtyUnit::Gal60,
        QtyUnit::M3At15,
        QtyUnit::LAt15,
        QtyUnit::Mt,
        QtyUnit::Lt,
        QtyUnit::St,
        QtyUnit::Kg,
        QtyUnit::Lb,
    ];

    /// Metros cúbicos (volúmenes) o kilogramos (masas) en una unidad.
    fn si(self) -> f64 {
        match self {
            QtyUnit::Bbl60 => BBL_L / 1000.0,
            QtyUnit::Gal60 => GAL_L / 1000.0,
            QtyUnit::M3At15 => 1.0,
            QtyUnit::LAt15 => 0.001,
            QtyUnit::Mt => MT_KG,
            QtyUnit::Lt => LT_KG,
            QtyUnit::St => ST_KG,
            QtyUnit::Kg => 1.0,
            QtyUnit::Lb => LB_KG,
        }
    }

    pub fn is_mass(self) -> bool {
        matches!(
            self,
            QtyUnit::Mt | QtyUnit::Lt | QtyUnit::St | QtyUnit::Kg | QtyUnit::Lb
        )
    }

    /// Incremento para cantidades a granel (11.5.1, tabla 1). El kilogramo no está en la
    /// tabla: se reporta a 0,1 kg, como la libra.
    pub fn increment(self) -> f64 {
        match self {
            QtyUnit::Bbl60 => 0.01,
            QtyUnit::Gal60 | QtyUnit::LAt15 | QtyUnit::Lb | QtyUnit::Kg => 0.1,
            QtyUnit::M3At15 => 0.001,
            QtyUnit::Mt | QtyUnit::Lt | QtyUnit::St => 0.0001,
        }
    }
}

/// Una cantidad expresada en todas las unidades, en el orden de [`QtyUnit::ALL`], sin
/// redondear.
pub fn convert(d: &Densities, value: f64, unit: QtyUnit, in_air: bool) -> Result<Vec<f64>> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if value < 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let (d60, d15) = d.mass_densities(in_air);
    let x = value * unit.si();
    // Volumen a 60 °F (m³), volumen a 15 °C (m³) y masa (kg). Entre volúmenes se pasa con
    // las densidades en vacío (la masa no cambia); la masa sale de la densidad de la base
    // del volumen escrito.
    let (v60, v15, mass) = match unit {
        QtyUnit::Bbl60 | QtyUnit::Gal60 => (x, x * d.kgm3_60 / d.kgm3_15, x * d60),
        QtyUnit::M3At15 | QtyUnit::LAt15 => (x * d.kgm3_15 / d.kgm3_60, x, x * d15),
        _ => (x / d60, x / d15, x),
    };
    Ok(QtyUnit::ALL
        .iter()
        .map(|u| match u {
            QtyUnit::Bbl60 | QtyUnit::Gal60 => v60 / u.si(),
            QtyUnit::M3At15 | QtyUnit::LAt15 => v15 / u.si(),
            _ => mass / u.si(),
        })
        .collect())
}

/// Factores de masa por volumen (11.5.1 §4.4 a §4.20 y 11.5.3), en vacío o en aire.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Factors {
    pub lb_per_gal: f64,
    pub gal_per_lb: f64,
    pub st_per_bbl: f64,
    pub lt_per_bbl: f64,
    pub mt_per_bbl: f64,
    pub bbl_per_mt: f64,
    /// Toneladas métricas por m³ a 15 °C.
    pub mt_per_m3: f64,
    /// m³ a 15 °C por tonelada métrica.
    pub m3_per_mt: f64,
    /// Litros a 15 °C por barril a 60 °F (no depende del aire).
    pub l15_per_bbl60: f64,
}

pub fn factors(d: &Densities, in_air: bool) -> Factors {
    let (d60, d15) = d.mass_densities(in_air);
    // Densidad a 60 °F en g/mL, como la usan las ecuaciones de la norma.
    let g60 = d60 / 1000.0;
    Factors {
        lb_per_gal: g60 * F_LB_GAL,
        gal_per_lb: 1.0 / (g60 * F_LB_GAL),
        st_per_bbl: g60 * F_ST_BBL,
        lt_per_bbl: g60 * F_LT_BBL,
        mt_per_bbl: g60 * F_MT_BBL,
        bbl_per_mt: 1.0 / (g60 * F_MT_BBL),
        mt_per_m3: d15 / MT_KG,
        m3_per_mt: MT_KG / d15,
        l15_per_bbl60: BBL_L * d.kgm3_60 / d.kgm3_15,
    }
}

/// Redondea `x` al múltiplo de `inc` más cercano, con la mitad hacia arriba (11.5.1 §5.2).
/// Conserva el signo.
pub fn round_half_up(x: f64, inc: f64) -> f64 {
    // El incremento es una potencia de 10: se trabaja con enteros de decimales.
    let decimals = (-inc.log10()).round().max(0.0) as i32;
    let scale = 10f64.powi(decimals);
    // Corrige el error de representación (p. ej. 2.675 guardado como 2.67499999…). La holgura
    // crece con el número: con 145311.705 a 0.01 el error ya pasa de 1e-9.
    let y = x.abs() * scale;
    let whole = y.floor();
    let tol = (y * 1e-15).max(5e-10);
    let up = if y - whole >= 0.5 - tol { 1.0 } else { 0.0 };
    // `+ 0.0` quita el signo del cero (-0,001 a 2 decimales da 0,00 y no «-0,00»).
    ((whole + up) / scale).copysign(x) + 0.0
}

/// Formato con `sig` cifras significativas (para los factores: la norma los da con 10).
pub fn significant(x: f64, sig: usize) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let mag = x.abs().log10().floor() as i32;
    let dec = (sig as i32 - 1 - mag).max(0) as usize;
    format!("{x:.dec$}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_half_up() {
        assert_eq!(round_half_up(2.675, 0.01), 2.68);
        assert_eq!(round_half_up(0.125, 0.01), 0.13);
        assert_eq!(round_half_up(-1.25, 0.1), -1.3);
        assert_eq!(round_half_up(744.0791611, 0.01), 744.08);
        // La mitad exacta también sube con números grandes (12.2 §6.2.2) y nada más sube.
        assert_eq!(round_half_up(145311.705, 0.01), 145311.71);
        assert_eq!(
            round_half_up((20000.3697 + 20001.8416) / 2.0, 1e-4),
            20001.1057
        );
        for k in (0..2_000_000u32).step_by(997) {
            let half = (f64::from(k) * 2.0 + 1.0) / 200.0 + 140_000.0;
            let want = (half * 100.0 + 0.4).round() / 100.0;
            assert_eq!(round_half_up(half, 0.01), want, "{half}");
            assert!(round_half_up(half - 1e-6, 0.01) < half, "{half}");
        }
        assert_eq!(round_half_up(2.999999999999, 0.01), 3.0);
        assert_eq!(significant(0.130313859, 10), "0.1303138590");
        assert_eq!(significant(158.879257, 10), "158.8792570");
    }

    #[test]
    fn negative_and_missing_values() {
        let d = densities(58.61, DensityBasis::Api60, Group::Product).unwrap();
        assert!(convert(&d, -1.0, QtyUnit::Bbl60, false).is_err());
        assert!(convert(&d, f64::NAN, QtyUnit::Bbl60, false).is_err());
        assert!(densities(-5.0, DensityBasis::Kgm3At15, Group::Crude).is_err());
        assert!(densities(-140.0, DensityBasis::Api60, Group::Crude).is_err());
    }
}
