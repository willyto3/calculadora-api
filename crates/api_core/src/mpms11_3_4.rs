//! API MPMS 11.3.4 (1.ª ed., 2019): densidades y factores de corrección de volumen de mezclas
//! de gasolina y etanol desnaturalizado (BGE).
//!
//! - Fracción ideal de etanol φ (Ec. 1) y % en volumen de la mezcla (Ec. 2).
//! - α en exceso (Ec. 3) y α60 de la mezcla (Ec. 4), con el α60 de la gasolina base (BOB)
//!   de MPMS 11.1-2004 §11.1.6.1 para productos refinados y 0,000603 1/°F para el etanol.
//! - Volumen en exceso (Ec. 5 y 6, Tabla 1). Con los parámetros de la Tabla 1 la Ec. 6 da
//!   el resultado en porcentaje; los Anexos B y C lo usan como fracción, así que aquí se
//!   divide entre 100.
//! - CTPL (§5.2.2): MPMS 11.1 con el α60 de la mezcla como aplicación especial y, para la
//!   presión, el Fs proporcional de la Ec. 8: φ·Fs etanol (Ec. 7) + (1 − φ)·Fs BOB (11.1).
//! - Otras bases (§5.3): CTPL(obs → 60 °F) / CTPL(base → 60 °F).
//! - Escenario 4 (§6.5): con el % nominal, la densidad a 60 °F del etanol y la de la mezcla,
//!   se halla por iteración la densidad de la gasolina base y con ella el CTPL. La norma lo da
//!   para verificar recibos, no para transferencia de custodia, y advierte que puede no
//!   converger por encima de 20 % de etanol.
//!
//! §5.4: los cálculos van sin redondear; el CTPL se reporta a 5 decimales como en MPMS 11.1.

use crate::calculator::TempUnit;
use crate::mpms11_1::{self as m, Group, OutOfRange, RangeError, Result};
use crate::mpms11_3_3;
use crate::norm::Norm;

/// Redondeo con la regla anotada para esta norma en [`Norm::rounding`] (la de 11.1).
fn round_norm(x: f64, inc: f64) -> f64 {
    Norm::Mpms11_3_4.round(x, inc)
}

/// Parámetros de la Ec. 6 (Tabla 1).
pub const EXCESS_A: f64 = 8.624_574;
pub const EXCESS_AHC: f64 = -0.010_160_136;
pub const EXCESS_B: f64 = -0.737_42;
pub const EXCESS_N: f64 = 5.411_871;
pub const EXCESS_Z: f64 = 2.008_55;
/// Coeficientes de la Ec. 3 (exponente del α en exceso).
pub const EXCESS_ALPHA: [f64; 4] = [-7.5308, -5.3886, 5.9914, -2.9577];
/// α60 del etanol desnaturalizado (§5.1.4.4, de MPMS 11.3.3), 1/°F.
pub const ALPHA60_ETHANOL: f64 = 0.000_603;
/// Coeficientes as1, as2 y as3 de la Ec. 7 tal como los imprime la norma (Fs del etanol en
/// 10⁻⁵/psi, t en °F). No se usan: ver [`fs_ethanol`].
pub const FS_ETHANOL_PRINTED: [f64; 3] = [3.980_02e-6, 1.922_84e-3, 0.563_134];
/// Criterio de convergencia del escenario 4 (§6.5.2 paso 7).
pub const SCENARIO4_TOL: f64 = 1e-7;
/// Tope de iteraciones del escenario 4 (propio, la norma no fija uno).
pub const SCENARIO4_MAX_ITER: usize = 100;

/// Ec. 3: α en exceso a 60 °F, 1/°F.
pub fn excess_alpha(phi: f64) -> f64 {
    let [c0, c1, c2, c3] = EXCESS_ALPHA;
    1.8 * phi * (1.0 - phi) * (c0 + phi * (c1 + phi * (c2 + phi * c3))).exp()
}

/// Ec. 5 y 6: volumen en exceso como fracción (Ec. 6 ÷ 100).
pub fn excess_volume(phi: f64, rho60_bob: f64) -> f64 {
    let y = phi * EXCESS_Z / (1.0 + phi * (EXCESS_Z - 1.0));
    let v = y * (1.0 - y) * (EXCESS_A + EXCESS_AHC * rho60_bob + EXCESS_B * y.powf(EXCESS_N));
    v.max(0.0) / 100.0
}

/// Ec. 2: % de etanol en volumen de la mezcla a partir de φ y del volumen en exceso.
pub fn blend_volume_percent(phi: f64, excess: f64) -> f64 {
    phi / (1.0 + excess) * 100.0
}

/// Ec. 7: Fs del etanol en 10⁻⁵/psi, con t en °F.
///
/// Usa los coeficientes de MPMS 11.3.3 Anexo E (0,562134 y 1,92283×10⁻³). La Ec. 7 de esta
/// norma imprime 0,563134 y 1,92284×10⁻³, pero los casos de la Tabla C.6 solo se reproducen
/// con los de 11.3.3: con los impresos, la diferencia crece con la presión y el % de etanol.
pub fn fs_ethanol(t_f: f64) -> f64 {
    mpms11_3_3::fs(t_f, TempUnit::F)
}

/// Factores de la mezcla a t y P (§5.1.4 y §5.2.2), base 60 °F.
#[derive(Debug, Clone, PartialEq)]
pub struct BlendFactors {
    /// α60 de la gasolina base (11.1, productos refinados), 1/°F.
    pub alpha60_bob: f64,
    /// α en exceso (Ec. 3), 1/°F.
    pub excess_alpha: f64,
    /// α60 de la mezcla (Ec. 4), 1/°F.
    pub alpha60_bge: f64,
    /// Fs en 10⁻⁵/psi: etanol (Ec. 7), gasolina base (11.1) y mezcla (Ec. 8).
    pub fs_ethanol: f64,
    pub fs_bob: f64,
    pub fs_bge: f64,
    pub ctl: f64,
    pub cpl: f64,
    pub ctpl: f64,
}

/// CTL, CPL y CTPL de la mezcla de `t_f` (°F) y `p_psig` a 60 °F y 0 psig.
pub fn blend_factors(phi: f64, rho60_bob: f64, t_f: f64, p_psig: f64) -> Result<BlendFactors> {
    let bob = m::type1(rho60_bob, t_f, p_psig, Group::Product, None)?;
    let alpha60_bob = m::type1(rho60_bob, 60.0, 0.0, Group::Product, None)?.alpha60;
    let excess = excess_alpha(phi);
    let alpha60_bge = (1.0 - phi) * alpha60_bob + phi * ALPHA60_ETHANOL + excess;
    let ctl = m::type1(rho60_bob, t_f, 0.0, Group::Product, Some(alpha60_bge))?.ctl;
    let fs_e = fs_ethanol(t_f);
    let fs_bge = phi * fs_e + (1.0 - phi) * bob.fp_psi;
    let cpl = 1.0 / (1.0 - 1e-5 * fs_bge * p_psig.max(0.0));
    Ok(BlendFactors {
        alpha60_bob,
        excess_alpha: excess,
        alpha60_bge,
        fs_ethanol: fs_e,
        fs_bob: bob.fp_psi,
        fs_bge,
        ctl,
        cpl,
        ctpl: ctl * cpl,
    })
}

/// CTPL de la mezcla de t y P a otra base (§5.3, Ec. 9): CTPL(obs → 60 °F) dividido entre
/// CTPL(base → 60 °F). `base_f` es la temperatura de la base en °F (60, 59 o 68).
pub fn ctpl_to_base(
    phi: f64,
    rho60_bob: f64,
    t_f: f64,
    p_psig: f64,
    base_f: f64,
) -> Result<(BlendFactors, f64)> {
    let obs = blend_factors(phi, rho60_bob, t_f, p_psig)?;
    if (base_f - 60.0).abs() < 1e-9 {
        return Ok((obs, 1.0));
    }
    let base = blend_factors(phi, rho60_bob, base_f, 0.0)?;
    Ok((obs, base.ctpl))
}

/// Una vuelta del escenario 4 (Tabla 9).
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario4Step {
    /// ρ60 BOB al empezar la vuelta (paso 3), kg/m³.
    pub rho_bob_start: f64,
    /// Volumen en exceso (paso 4).
    pub excess_volume: f64,
    /// Densidad de la mezcla sin el volumen en exceso (paso 5), kg/m³.
    pub rho_bge_adjusted: f64,
    /// ρ60 BOB calculada (paso 6), kg/m³.
    pub rho_bob: f64,
    /// Criterio de convergencia (paso 7).
    pub convergence: f64,
}

/// Resultado del escenario 4.
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario4 {
    /// Fracción ideal de etanol = % nominal / 100 (paso 2).
    pub phi: f64,
    pub steps: Vec<Scenario4Step>,
    /// ρ60 BOB final, kg/m³.
    pub rho60_bob: f64,
    pub factors: BlendFactors,
}

/// Escenario 4 (§6.5.2): `nominal_pct` de etanol, ρ60 del etanol y de la mezcla (kg/m³),
/// temperatura (°F) y presión (psig) observadas.
pub fn scenario4(
    nominal_pct: f64,
    rho60_ethanol: f64,
    rho60_bge: f64,
    t_f: f64,
    p_psig: f64,
) -> Result<Scenario4> {
    let all = [nominal_pct, rho60_ethanol, rho60_bge, t_f, p_psig];
    if all.iter().any(|x| !x.is_finite()) {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    if !(0.0..100.0).contains(&nominal_pct) || rho60_ethanol <= 0.0 || rho60_bge <= 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let phi = nominal_pct / 100.0;
    let mut rho_bob = rho60_bge;
    let mut steps = Vec::new();
    for _ in 0..SCENARIO4_MAX_ITER {
        let start = rho_bob;
        let ve = excess_volume(phi, start);
        let adjusted = rho60_bge * (1.0 + ve);
        let next = (adjusted - phi * rho60_ethanol) / (1.0 - phi);
        let convergence = ((start - next) / next).abs();
        steps.push(Scenario4Step {
            rho_bob_start: start,
            excess_volume: ve,
            rho_bge_adjusted: adjusted,
            rho_bob: next,
            convergence,
        });
        rho_bob = next;
        if !next.is_finite() || next <= 0.0 {
            return Err(OutOfRange(RangeError::Rho60 { rho: next }));
        }
        if convergence < SCENARIO4_TOL {
            let factors = blend_factors(phi, rho_bob, t_f, p_psig)?;
            return Ok(Scenario4 {
                phi,
                steps,
                rho60_bob: rho_bob,
                factors,
            });
        }
    }
    Err(OutOfRange(RangeError::Rho60 { rho: rho_bob }))
}

/// CTPL redondeado a 5 decimales (§5.4 y MPMS 11.1 §11.1.5.4).
pub fn ctpl_rounded(ctpl: f64) -> f64 {
    round_norm(ctpl, 1e-5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excess_volume_samples_annex_b() {
        // Algunas filas de la Tabla B.1 (φ, ρ60 BOB, Vε).
        for (phi, rho, ve) in [
            (0.6362, 782.0, 0.000_844_0),
            (0.5255, 700.0, 0.003_024_4),
            (0.0932, 706.0, 0.002_058_7),
            (0.9670, 798.0, 0.0),
        ] {
            assert!((excess_volume(phi, rho) - ve).abs() < 5e-8, "{phi} {rho}");
        }
    }
}
